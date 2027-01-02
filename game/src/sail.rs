//! Sailing the captain's ship: the wind, the wheel, the shallows that turn her aside, and coming alongside a pier. While she's
//! being steered nothing about her is solid and the captain is carried at the wheel; let go of it and she's at anchor, with solid
//! decks to walk about on.

use crate::isles::{nearest, ISLES};
use crate::place::Here;
use crate::play::{heading, Play};
use crate::ship::{plan, Lies, Ship};
use crate::story::Class;
use glam::{Quat, Vec2, Vec3};
use hearth_game::{Environment, Hidden, Model, Orbit};
use hearth_physics::Physics;
use hearth_render::{Material, Renderer};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{PI, TAU};

/// (Jacob, Dec 29, 2026: the smaller boats go faster.)
/// Metres a second with every sail set and the wind behind, for each hull, and how quickly each comes round (radians a second).
const TOP: [f32; 3] = [22.0, 18.0, 14.5];
const COMES_ROUND: [f32; 3] = [0.42, 0.28, 0.19];
/// How hard the worst sea turns her off her heading (radians a second).
const SHOVE: f32 = 0.085;
/// How near her berth she has to be to be brought alongside.
pub const ALONGSIDE: f32 = 75.0;
/// The part of the sea there's a chart of: its middle, and how far it goes each way.
/// Whether a place is on the map at all.
#[cfg(test)]
pub fn inside(p: Vec2) -> bool {
    past(p).is_none()
}

/// (the North Sea, the East and the South, one under the other; and the West, beside the East)
const EDGE: [(Vec2, Vec2); 2] = [(Vec2::new(-600.0, 2000.0), Vec2::new(11600.0, 35700.0)), (Vec2::new(-24900.0, -2100.0), Vec2::new(13900.0, 10300.0))];

/// Off the edge of the map: which way is back.
fn past(p: Vec2) -> Option<Vec2> {
    let off = |(mid, far): (Vec2, Vec2)| ((p - mid).abs() - far).max(Vec2::ZERO).length();
    let e = EDGE.into_iter().min_by(|a, b| off(*a).total_cmp(&off(*b)))?;
    (off(e) > 0.0).then(|| (p.clamp(e.0 - e.1 + 200.0, e.0 + e.1 - 200.0) - p).normalize_or_zero())
}

/// At the wheel.
#[derive(Clone, Debug)]
pub struct Helm {
    pub at: Vec2,
    pub yaw: f32,
    pub speed: f32,
    pub rudder: f32,
    /// How much sail: none, the mainsail, all of it.
    pub set: u8,
    /// The isle she could be brought alongside at.
    pub offer: Option<usize>,
    /// Seconds since something was in the way.
    clear: f32,
    /// Which way she's turning from it.
    aside: f32,
    /// Till it's thought about again.
    think: f32,
    /// She's touched: the clear water she's being eased to.
    free: Option<(Vec2, f32)>,
    /// The isle last spoken of.
    seen: usize,
}

/// The way the wind blows just now (a heading), and how hard (0 to 1). It shifts slowly.
pub fn wind(t: f32) -> (f32, f32) {
    (-1.2 + 0.75 * (t * 0.011).sin() + 0.35 * (t * 0.027 + 1.0).sin(), 0.72 + 0.28 * (t * 0.019 + 2.0).sin())
}

/// The wind where somebody is: none in the Calm Belt.
pub fn wind_at(p: Vec2, t: f32) -> (f32, f32) {
    let (blows, hard) = wind(t);
    let k = crate::weather::wild(p);
    if k > 0.5 {
        let n = crate::weather::at(p, t);
        return (n.blows, n.hard * k);
    }
    (blows, hard * (1.0 - crate::sea::belt(p)))
}

fn ahead(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), yaw.cos())
}

/// The top of whatever's there: ground, pier, rock or another ship.
fn top(w: &World, p: Vec2) -> f32 {
    let n = nearest(p);
    let (i, q) = (&ISLES[n], p - ISLES[n].at());
    let mut z = crate::isles::wall_height(p);
    if i.within(q) {
        if let Some(h) = w.resource::<Here>().and_then(|h| h.lands.get(n)) {
            z = z.max(h.at(q));
        }
    }
    if crate::colossus::leg(w, p) || crate::meridian::hull(w, p) || crate::ice::under(w, p) { return 5.0 }
    let solid = !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER);
    // (but not the captain, who's stood at the wheel)
    let captain = w.resource::<Ship>().and_then(|s| s.captain);
    if let Some(h) = w.resource::<Physics>().and_then(|f| f.ray_hit(p.extend(9.0), -Vec3::Z, 11.0, captain.as_slice(), solid)) {
        z = z.max(9.0 - h.distance);
    }
    z
}

/// Whether she'd touch at a place, and if so which way is off it. `look`: how far ahead of her bow to look as well.
pub fn touches(w: &World, at: Vec2, yaw: f32, hull: usize, look: f32) -> Option<Vec2> {
    let p = plan(hull);
    let (on, side, half) = (ahead(yaw), Vec2::new(yaw.cos(), yaw.sin()), p.long * 0.5);
    let mut off = Vec2::ZERO;
    let mut any = false;
    // (close enough together that a pier's three metres can't slip between)
    let beam = |a: f32| p.side() * (1.0 - (a / half).max(0.0).powi(3)).max(0.0);
    let (mut points, mut a) = (Vec::new(), -half - 1.0);
    while a < half + 5.0 + look {
        let b = if a > half { p.side() * ((a - half) * 0.12).min(1.4) } else { beam(a) };
        points.extend([(a, b), (a, -b)]);
        if b > 1.6 { points.push((a, 0.0)) }
        a += if a > half + 5.0 { 3.6 } else { 2.4 };
    }
    for (a, s) in points {
        let d = on * a + side * s;
        if top(w, at + d) > -1.1 {
            any = true;
            off -= d.normalize_or_zero();
        }
    }
    any.then(|| off.normalize_or(-on))
}

/// Whether a navigator has the wheel.
fn sails(w: &World) -> bool {
    w.resource::<Ship>().is_some_and(|s| s.navigated)
}

/// How she sits: on her heading, up and down and over with the sea under her.
pub fn pose(w: &World, hull: usize, at: Vec2, yaw: f32, speed: f32, rudder: f32, set: u8) -> Transform {
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    let p = plan(hull);
    let (on, side, half) = (ahead(yaw), Vec2::new(yaw.cos(), yaw.sin()), p.long * 0.42);
    let k = 17.0 / p.long;
    let fast = speed / TOP[hull];
    let high = (crate::sea::swell(w) / crate::sea::MILD).clamp(0.25, 3.6);
    let (mut up, mut pitch, mut roll) = ((t * 0.8).sin() * 0.16 * k * high, (t * 0.8 + 1.0).sin() * 0.016 * k * high + 0.012 * fast, (t * 0.62).sin() * 0.030 * k * high);
    if w.resource::<crate::sea::Sea>().is_some() {
        let z = |d: Vec2| crate::sea::rise(w, at + d);
        let (b, s, l, r) = (z(on * half), z(-on * half), z(side * p.side()), z(-side * p.side()));
        up = up * 0.4 + (b + s + l + r) * 0.25 * 0.8;
        pitch += ((b - s) / (half * 2.0)).clamp(-0.12, 0.12) * 0.8;
        roll += ((l - r) / (p.side() * 2.0)).clamp(-0.12, 0.12) * 0.35;
    }
    if let Some(s) = w.resource::<Ship>() {
        roll += s.shake * s.shake * 0.17 * (t * 13.0).sin();
        pitch += s.shake * s.shake * 0.05 * (t * 17.0).sin() + s.held * 0.03 * (t * 2.3).sin();
    }
    // over away from the wind, and out of a turn
    let (blows, hard) = wind_at(at, t);
    if sails(w) {
        // (a navigator takes every wave the right way)
        (up, pitch, roll) = (up * 0.7, pitch * 0.40, roll * 0.40);
    }
    roll += 0.055 * (set as f32 / 2.0) * hard.min(1.4) * (yaw - blows).sin() + 0.075 * rudder * fast;
    Transform { translation: at.extend(up), rotation: Quat::from_rotation_z(yaw) * Quat::from_rotation_y(roll) * Quat::from_rotation_x(pitch), ..Transform::default() }
}

/// What's asked of her this frame.
pub struct Asked {
    pub sail: i32,
    pub rudder: f32,
    pub back: bool,
    pub act: bool,
    pub rescue: bool,
}

/// Takes the wheel. From a pier she's cast off into open water first; from anchor she carries on where she lies.
pub fn take(p: &mut Play, w: &mut World) {
    let Some((lies, hull, berth)) = w.resource::<Ship>().filter(|s| s.owned).map(|s| (s.lies, s.design.hull(), match s.lies { Lies::Pier(n) => Some((n, s.berth(n, s.design.hull()))), _ => None })) else { return };
    if let Some(s) = w.resource_mut::<Ship>() {
        s.captain = Some(p.captain);
        s.navigated = p.story.class == Some(Class::Navigator);
    }
    let (at, yaw) = match (lies, berth) {
        (Lies::Sea { at, yaw }, _) => (at, yaw),
        (_, Some((n, b))) => {
            let way = ISLES[n].pier.1;
            let side = Vec2::new(way.y, -way.x);
            // the nearest open water off the end of the pier, with room ahead: straight out, or a little to one side
            let from = b.at.truncate();
            let tries = (0..16).flat_map(|k| [0.0f32, 14.0, 28.0, 42.0, -40.0, 60.0].map(|s| (k as f32 * 9.0 + 12.0, s))).flat_map(|(a, s)| [0.0f32, 0.45, -0.45].map(|t| (from + way * a + side * s, heading(way) + t)));
            tries.into_iter().find(|(q, t)| touches(w, *q, *t, hull, 85.0).is_none()).unwrap_or((from + way * 150.0, heading(way)))
        }
        _ => return,
    };
    let seen = nearest(at);
    let moored = berth.is_some();
    if let Some(s) = w.resource_mut::<Ship>() {
        s.lies = Lies::Sea { at, yaw };
        s.helm = Some(Helm { at, yaw, speed: if moored { 3.0 } else { 0.0 }, rudder: 0.0, set: moored as u8, offer: None, clear: 9.0, aside: 0.0, think: 0.0, free: None, seen });
        p.story.news = Some((if moored { format!("The {} casts off", s.design.name()) } else { "Anchor up".into() }, 0.0));
    }
    if moored {
        p.dark = 1.0;
    }
    let long = plan(hull).long;
    if let Some(o) = w.get_mut::<Orbit>(p.camera) {
        (o.target, o.look_at, o.keep_clear) = ("My ship".into(), Vec3::Z * long * 0.30, false);
        (o.min_distance, o.max_distance, o.distance) = (long * 0.55, long * 2.8, long * 1.45);
        (o.yaw, o.pitch) = (yaw.to_degrees(), 13.0);
    }
    carry(p, w);
}

/// Puts her where her helm says, and the captain at the wheel.
fn carry(p: &mut Play, w: &mut World) {
    let Some((h, hull, root)) = w.resource::<Ship>().and_then(|s| Some((s.helm.clone()?, s.design.hull(), s.root))) else { return };
    let now = pose(w, hull, h.at, h.yaw, h.speed, h.rudder, h.set);
    let q = plan(hull).helm;
    let feet = now.translation + now.rotation * Vec3::new(0.0, q.x, q.y);
    if let Some(t) = w.get_mut::<Transform>(root) {
        *t = now;
    }
    if let Some(t) = w.get_mut::<Transform>(p.captain) {
        t.translation = feet + Vec3::Z * crate::play::MIDDLE;
    }
    if let Some(t) = w.get_mut::<Transform>(p.figure) {
        (t.translation, t.rotation) = (feet, now.rotation);
    }
    p.at_wheel(feet.z, h.yaw);
}

/// Lets go of the wheel: at a pier if she's brought alongside, else at anchor where she is.
pub fn leave(p: &mut Play, w: &mut World, alongside: Option<usize>) {
    let Some(s) = w.resource_mut::<Ship>() else { return };
    let Some(h) = s.helm.take() else { return };
    if alongside.is_some() {
        s.hurt = 0.0; // (they see to her at the pier)
    }
    (s.held, s.shake) = (0.0, 0.0);
    s.lies = alongside.map_or(Lies::Sea { at: h.at, yaw: h.yaw }, Lies::Pier);
    let hull = s.design.hull();
    let (at, yaw) = match alongside { Some(n) => { let b = s.berth(n, hull); (b.at.truncate(), b.yaw) } None => (h.at, h.yaw) };
    let q = plan(hull).helm;
    let feet = at.extend(0.0) + Quat::from_rotation_z(yaw) * Vec3::new(0.0, q.x, q.y + 0.03);
    p.go(w, feet, yaw);
    p.steady = 6;
    if alongside.is_none() {
        p.dark = 0.0;
    }
    p.story.news = Some((alongside.map_or("At anchor".into(), |n| format!("Moored at {}. The plank's out", ISLES[n].name)), 0.0));
    p.camera_behind(w, yaw);
}

/// The wheel, to bring her round to an isle's pier: round the outside of any isle that's in the way, and in along the pier.
fn holds(h: &Helm, to: usize) -> f32 {
    let i = &ISLES[to];
    let (way, long) = (i.pier.1, if i.kind == crate::isles::Kind::Driftwood { 62.0 } else { i.pier.2 });
    let end = i.at() + i.pier.0 + way * (long + 60.0);
    // (from outside, first to a spot well off the pier's end; then in)
    let off = h.at - end;
    let lined = off.dot(way) > 0.0 && off.perp_dot(way).abs() < 45.0 + off.dot(way) * 0.35;
    let mut aim = if lined { end - way * long * 0.5 } else { end + way * 90.0 };
    let mut nearest_in_way = f32::MAX;
    let d = aim - h.at;
    for (n, o) in ISLES.iter().enumerate() {
        let m = o.middle() - h.at;
        let r = o.span() * if n == to { 0.42 } else { 0.52 };
        let on = d.normalize_or_zero();
        let along = m.dot(on);
        let beside = m - on * along;
        if !lined && along > 0.0 && along < d.length() && beside.length() < r && m.length() > 30.0 && along < nearest_in_way {
            nearest_in_way = along;
            aim = o.middle() - beside.normalize_or(Vec2::Y) * (r + 60.0);
        }
    }
    // (and round any berg)
    for b in crate::ice::bergs(h.at, 900.0) {
        let (m, r, on) = (b.at - h.at, b.wide() + 50.0, d.normalize_or_zero());
        let along = m.dot(on);
        let beside = m - on * along;
        if along > 0.0 && along < d.length() && beside.length() < r && along < nearest_in_way { nearest_in_way = along; aim = b.at - beside.normalize_or(Vec2::Y) * (r + 30.0) }
    }
    let turn = (heading(aim - h.at) - h.yaw + PI).rem_euclid(TAU) - PI;
    (turn * 2.2).clamp(-1.0, 1.0)
}

/// One frame at the wheel.
pub fn steer(p: &mut Play, w: &mut World, a: &Asked, dt: f32) {
    let Some((mut h, hull)) = w.resource::<Ship>().and_then(|s| Some((s.helm.clone()?, s.design.hull()))) else { return };
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    if a.rescue {
        // back to the pier, ship and all
        let n = nearest(h.at);
        leave(p, w, Some(n));
        let (dock, yaw) = p.docks[n];
        p.go(w, dock, yaw);
        p.isle = n;
        p.story.news = Some((format!("Back at {}", ISLES[n].name), 0.0));
        return;
    }
    if a.act {
        leave(p, w, h.offer);
        return;
    }
    h.set = (h.set as i32 + a.sail).clamp(0, 2) as u8;
    let (blows, hard) = wind_at(h.at, t);
    let navigator = p.story.class == Some(Class::Navigator);
    // no wind in the Calm Belt: only the sweeps, and what a navigator can find of its currents
    let still = crate::sea::belt(h.at);
    let way = (1.0 - still * if navigator { 0.30 } else { 0.58 }) * if navigator { 1.22 } else { 1.0 };
    // the wind's a help from behind and a hindrance ahead, and never stops her
    let help = 0.80 + 0.20 * (h.yaw - blows).cos() * (0.6 + 0.4 * hard) * (1.0 - still);
    let mut want = TOP[hull] * way * [0.0, 0.5, 1.0][h.set as usize] * help;
    if h.set == 0 && a.back && h.speed < 1.5 {
        want = -2.6;
    }
    if w.resource::<Ship>().is_some_and(|s| s.held > 0.0) {
        want = 0.0;
    }
    // a course laid at the chart table: with a navigator and nobody's hand on the wheel, she holds it by herself
    let mut asked = a.rudder.clamp(-1.0, 1.0);
    let course = w.resource::<Ship>().and_then(|s| s.course);
    if let (true, Some(to), true) = (navigator, course, asked.abs() < 0.1) {
        if h.offer == Some(to) {
            h.set = 0;
            p.story.news = Some((format!("{}. Bring her in", ISLES[to].name), 0.0));
            if let Some(s) = w.resource_mut::<Ship>() {
                s.course = None;
            }
        } else {
            asked = holds(&h, to);
        }
    }
    h.rudder += (asked - h.rudder) * (1.0 - (-dt * 1.7).exp());

    // what's in the way: she slows and comes round before it, and is set off it if she touches
    let look = (h.speed.max(0.0) * 2.4).max(20.0);
    let near = touches(w, h.at, h.yaw, hull, 0.0);
    let soon = near.or_else(|| touches(w, h.at, h.yaw, hull, look));
    h.clear += dt;
    let mut turn = h.rudder * COMES_ROUND[hull] * (0.34 + 0.66 * (h.speed.abs() / TOP[hull]).min(1.0));
    // a rough sea shoves her about, first one way and then the other
    turn += crate::sea::rough(w) * SHOVE * if navigator { 0.2 } else { 1.0 } * ((t * 0.31).sin() + 0.6 * (t * 0.83 + 1.3).sin()) * (h.speed.abs() / TOP[hull]).min(1.0);
    let out = past(h.at).or_else(|| crate::meridian::barred(w, h.at));
    h.think -= dt;
    if let Some(off) = soon.or(out) {
        if h.clear > 4.0 || h.think < 0.0 {
            // whichever way takes the least turning to open water (and once she's begun one way she'd sooner keep to it)
            let s = ahead(h.yaw).perp_dot(off);
            let first = if h.clear < 4.0 { h.aside } else if h.rudder.abs() > 0.2 { h.rudder.signum() } else if s < 0.0 { -1.0 } else { 1.0 };
            let open = |yaw: f32| if soon.is_some() { touches(w, h.at, yaw, hull, look.max(45.0)).is_none() } else { ahead(yaw).dot(off) > 0.5 };
            h.aside = (1..8).flat_map(|k| [(first, k), (-first, k)]).find(|(s, k)| open(h.yaw + s * *k as f32 * 0.4)).map_or(first, |x| x.0);
            h.think = 0.6;
        }
        if h.clear > 4.0 {
            p.story.news = Some((if soon.is_some() && crate::ice::by(w, h.at) { "Ice! She comes round" } else if soon.is_some() { "Shallows! She comes round" } else { "The current turns you back" }.into(), 0.0));
        }
        h.clear = 0.0;
        turn = if soon.is_some() || ahead(h.yaw).dot(off) < 0.5 { h.aside * COMES_ROUND[hull] * 0.95 } else { turn };
        if soon.is_some() {
            want = want.min(3.5);
            h.speed += (want - h.speed) * (1.0 - (-dt * 1.6).exp());
        }
    }
    if near.is_some() && h.free.is_none() {
        // she's touched: eased off to the nearest clear water, so nothing can ever hold her
        h.free = (1..40).flat_map(|k| (0..12).map(move |a| (k as f32 * 4.0, a as f32 * TAU / 12.0))).flat_map(|(far, a)| [0.0f32, 0.6, -0.6, 1.4, -1.4].map(|t| (h.at + ahead(h.yaw + a) * far, h.yaw + t))).find(|(q, yaw)| touches(w, *q, *yaw, hull, 24.0).is_none());
    }
    if let Some((to, yaw)) = h.free {
        let d = to - h.at;
        want = 0.0;
        h.speed = h.speed.min(0.5);
        turn = (yaw - h.yaw).clamp(-0.3, 0.3);
        h.at += d.clamp_length_max(dt * 5.0);
        if d.length() < 0.5 && (yaw - h.yaw).abs() < 0.1 {
            h.free = None;
        }
    }
    h.speed += (want - h.speed) * (1.0 - (-dt / if want > h.speed { 3.2 } else { 2.4 }).exp());
    let was = h.yaw;
    h.yaw += turn * dt;
    h.at += ahead(h.yaw) * h.speed * dt;

    let n = nearest(h.at);
    let from = h.at.distance(w.resource::<Ship>().map_or(Vec2::ZERO, |s| s.berth(n, hull).at.truncate()));
    h.offer = (from < ALONGSIDE).then_some(n);
    if n != h.seen && h.at.distance(ISLES[n].middle()) < ISLES[n].span() * 0.5 + 260.0 {
        h.seen = n;
        p.story.news = Some((ISLES[n].name.into(), 0.0));
    }
    if let Some(o) = w.get_mut::<Orbit>(p.camera) {
        // (the view comes round with her)
        o.yaw += (h.yaw - was).to_degrees();
    }
    if let Some(s) = w.resource_mut::<Ship>() {
        s.lies = Lies::Sea { at: h.at, yaw: h.yaw };
        s.helm = Some(h);
    }
    carry(p, w);
}

// ---- foam and wind, drawn as patches of lace lying on the water ----

struct Puff {
    e: Entity,
    at: Vec3,
    yaw: f32,
    age: f32,
    lasts: f32,
    from: Vec2,
    to: Vec2,
    drift: Vec2,
    strong: f32,
}

/// The patches there are to use, and when the next is due.
pub struct Wake {
    puffs: Vec<Puff>,
    next: usize,
    due: f32,
    gust: f32,
}

impl Wake {
    pub fn begin(w: &mut World, r: &mut Renderer) -> Result<(), String> {
        let n = 128usize;
        let soft: Vec<u8> = (0..n * n).flat_map(|i| {
            // (what's cut away as it dies is the thin of it first, so it breaks up like lace)
            let d = Vec2::new((i % n) as f32 - 63.5, (i / n) as f32 - 63.5) / 63.5;
            let lace = 1.0 - (crate::land::fbm(d * 7.0 + 7.0, 31) * 1.3).abs().min(1.0);
            [255, 255, 255, (crate::land::smooth(1.0, 0.5, d.length()) * (0.55 + 0.45 * lace) * 255.0) as u8]
        }).collect();
        let texture = Some(r.add_texture(&soft, n as u32, n as u32)?);
        let mesh = r.add_mesh(&hearth_render::shapes::plane(1.0))?;
        let puffs = (0..if crate::low() { 48 } else { 80 }).map(|_| {
            let e = w.spawn();
            w.insert(e, Transform::default());
            w.insert(e, Model { mesh, material: Material { color: [0.86, 0.95, 0.98, 1.0], roughness: 1.0, texture, no_shadow: true, alpha_cutoff: 1.0, ..Material::default() } });
            w.insert(e, Hidden);
            Puff { e, at: Vec3::ZERO, yaw: 0.0, age: 1.0, lasts: 1.0, from: Vec2::ONE, to: Vec2::ONE, drift: Vec2::ZERO, strong: 0.0 }
        }).collect();
        w.insert_resource(Wake { puffs, next: 0, due: 0.0, gust: 0.0 });
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, at: Vec3, yaw: f32, lasts: f32, from: Vec2, to: Vec2, drift: Vec2, strong: f32) {
        let n = self.next;
        self.next = (n + 1) % self.puffs.len();
        let e = self.puffs[n].e;
        self.puffs[n] = Puff { e, at, yaw, age: 0.0, lasts, from, to, drift, strong };
    }
}

pub fn system(w: &mut World) {
    let (dt, t) = w.resource::<Time>().map_or((0.0, 0.0), |t| (t.delta, t.elapsed as f32));
    let here = w.resource::<Play>().and_then(|p| w.get::<Transform>(p.captain)).map_or(Vec2::ZERO, |t| t.translation.truncate());
    let (blows, hard) = wind_at(here, t);
    let still = crate::sea::belt(here);
    let way = ahead(blows);
    if let Some(e) = w.resource_mut::<Environment>() {

        e.wind = (way * (1.6 + 1.2 * hard) * (1.0 - 0.85 * still)).extend(0.0).into();
    }
    let Some(mut k) = w.remove_resource::<Wake>() else { return };
    let helm = w.resource::<Ship>().and_then(|s| Some((s.helm.clone()?, s.design.hull())));
    let paused = w.resource::<Play>().is_some_and(|p| p.paused || p.map > 0 || p.journal);
    if let (Some((h, hull)), false) = (helm, paused) {
        let p = plan(hull);
        let (on, side) = (ahead(h.yaw), Vec2::new(h.yaw.cos(), h.yaw.sin()));
        k.due -= dt * h.speed.abs();
        if k.due < 0.0 && h.speed > 1.5 {
            // a patch every few metres: churned water astern, and a wave rolling out from each side of the bow
            k.due = p.long * if crate::low() { 0.26 } else { 0.17 };
            let fast = (h.speed / TOP[hull]).min(1.0);
            let long = p.long * 0.20;
            k.put((h.at - on * p.long * 0.47).extend(0.05), h.yaw, 7.0, Vec2::new(p.side() * 1.7, long * 1.5), Vec2::new(p.side() * 3.4, long * 2.2), Vec2::ZERO, 0.30 + 0.32 * fast);
            for s in [-1.0f32, 1.0] {
                k.put((h.at + on * p.long * 0.33 + side * s * p.side() * 0.95).extend(0.06), h.yaw + s * 0.30, 3.6, Vec2::new(p.side() * 0.55, long * 1.2), Vec2::new(p.side() * 1.1, long * 2.0), side * s * 2.2 + on * 0.6, 0.28 + 0.32 * fast);
            }
        }
        // the wind's lines running over the water
        k.gust -= dt;
        if k.gust < 0.0 && still < 0.6 {
            k.gust = 0.55;
            let r = |n: i32| crate::land::hash((t * 60.0) as i32, n, 5) - 0.5;
            let spot = h.at + Vec2::new(r(1), r(2)) * 150.0 + on * 25.0;
            k.put(spot.extend(0.10), blows, 3.0, Vec2::new(0.35, 9.0), Vec2::new(0.45, 26.0), way * (9.0 + 7.0 * hard), 0.55);
        }
    }
    let waves = w.resource::<crate::sea::Sea>().is_some();
    for q in &mut k.puffs {
        if q.age >= q.lasts {
            if !w.has::<Hidden>(q.e) {
                w.insert(q.e, Hidden);
            }
            continue;
        }
        if !paused {
            q.age += dt;
            q.at += (q.drift * dt).extend(0.0);
        }
        let a = (q.age / q.lasts).min(1.0);
        let up = if waves { crate::sea::rise(w, q.at.truncate()) + 0.10 } else { 0.0 };
        if let Some(t) = w.get_mut::<Transform>(q.e) {
            *t = Transform { translation: q.at + Vec3::Z * up, rotation: Quat::from_rotation_z(q.yaw), scale: q.from.lerp(q.to, a.sqrt()).extend(1.0) };
        }
        if let Some(m) = w.get_mut::<Model>(q.e) {
            m.material.alpha_cutoff = 1.0 - q.strong * (1.0 - a) * (a * 8.0).min(1.0) * 0.74;
        }
        if w.has::<Hidden>(q.e) {
            w.remove::<Hidden>(q.e);
        }
    }
    w.insert_resource(k);
}

/// What a heading's called.
pub fn point(yaw: f32) -> &'static str {
    ["N", "NW", "W", "SW", "S", "SE", "E", "NE"][((yaw.rem_euclid(TAU) / (PI / 4.0)).round() as usize) % 8]
}

/// Open water off the end of an isle's pier.
#[cfg(test)]
pub fn off_pier(n: usize) -> Vec2 {
    let i = &ISLES[n];
    let long = if i.kind == crate::isles::Kind::Driftwood { 62.0 } else { i.pier.2 };
    i.at() + i.pier.0 + i.pier.1 * (long + 60.0)
}
