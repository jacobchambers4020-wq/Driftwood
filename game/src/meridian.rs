//! The Meridian: a ship so big she's an isle, and cleverer than anything else afloat. (Jacob, Jan 1, 2027: "Make one of the islands like a super tech
//! island, and it's the only way you can get into the middle of the calm belt", "make the tech island a movable ship, but like so big it's
//! basically an island".) She isn't in `ISLES`. An ordinary ship's thrown back from the edge of the Wild Water (`barred`); heave to there and the
//! Meridian backs up to you, stern doors open. You sail in, go up on deck, and tell her captain where to: another sea, or the middle of the
//! Wild Water itself, where you can be let out in your own ship. The models are from `blender/meridian.py`.
//!
//! You walk about on her the way you do on Old Boro (`colossus.rs`): what's solid of her stands still at a `STAGE` of her own.

use crate::land::{hash, smooth};
use crate::place::Place;
use crate::play::{heading, Play};
use crate::ship::{Lies, Ship};
use crate::sky::{lathe, lump, stand, tube};
use crate::story::{Local, Who, LOCALS};
use crate::towns::seat;
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use hearth_game::{Hidden, Model, Orbit, Walker};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_render::{Material, MeshData, Renderer};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Which isle her people are put down as belonging to (theirs are the places a kilometre north of it).
pub const ISLE: usize = crate::frost::FROST + 5;
pub const OFF: f32 = 1000.0;
/// (as near the middle of things as there.s room for: far out, a walker catches on joints)
pub const STAGE: Vec3 = Vec3::new(700.0, 0.0, 2000.0);

const fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Where she calls: what it's called, and where.
pub const STOPS: [(&str, Vec2); 5] = [("The East Sea", v2(-3400.0, 9200.0)), ("The South Sea", v2(-4600.0, -15700.0)), ("The West Sea", v2(-19300.0, 4100.0)), ("The North Sea", v2(-8600.0, 17200.0)), ("The Wild Water", v2(-15200.0, -4200.0))];
/// The Wild Water's middle, all the way round: every way she goes is along it. (The first and last are its ends.)
const RING: [Vec2; 4] = [v2(9000.0, 13000.0), v2(-15200.0, 13000.0), v2(-15200.0, -11400.0), v2(9000.0, -11400.0)];
const TOP: f32 = 210.0;
const PUSH: f32 = 7.0;
/// Her quay, inside her, and the lifts from it to the deck: where you stand.
pub const QUAY: f32 = 3.2;
pub const LANDING: Vec2 = v2(27.5, -226.0);
pub const LIFT: [Vec2; 2] = [v2(27.5, -156.0), v2(27.5, -132.0)];
pub const HELM: Vec2 = v2(0.0, -27.0);

/// Half her width on deck (as in `meridian.py`), and how high the deck is.
pub fn half(y: f32) -> f32 {
    let y = y / 100.0;
    let t = ((y + 0.55) / 3.15).clamp(0.0, 1.2);
    let s = ((-y - 0.55) / 2.05).clamp(0.0, 1.2);
    94.0 * if y > -0.55 { (1.0 - t.powf(2.3)).max(0.0) } else { 1.0 - 0.16 * s.powf(2.2) }
}
pub const fn level(x: f32, y: f32) -> f32 {
    const fn least(a: f32, b: f32) -> f32 { if a < b { a } else { b } }
    const fn tier(x: f32, y: f32, w: f32, a: f32, b: f32) -> f32 {
        let t = least((w - if x < 0.0 { -x } else { x }) / 0.4, least((y - a) / 26.0, (b - y) / 26.0));
        8.0 * if t < 0.0 { 0.0 } else if t > 1.0 { 1.0 } else { t }
    }
    26.0 + tier(x, y, 52.0, -116.0, 120.0) + tier(x, y, 34.0, -66.0, 72.0)
}

pub fn rides(l: &Local) -> bool {
    l.isle == ISLE && l.at[1] > 700.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// Lying at one of her stops (for so long).
    Lying(f32),
    /// Under way: how far along.
    Going(f32),
    /// Backing up to somebody, and how far there is to go.
    Backing(f32),
}

pub struct Meridian {
    pub at: Vec2,
    pub yaw: f32,
    pub stop: usize,
    pub doing: Doing,
    way: Vec<Vec2>,
    speed: f32,
    /// Whether the captain's aboard, and whether their ship is.
    pub up: bool,
    pub stowed: bool,
    /// What's asked of her (by `play.rs`): 0 and 1 the lifts, 3 to be let out, 10 on, to go somewhere.
    pub asked: Option<u8>,
    pub seen: Option<Vec2>,
    /// Whether the captain's own ship is rightly in the Wild Water.
    pub inside: bool,
    clock: f32,
    shy: f32,
    sighted: bool,
    staged: bool,
    stood: Option<(Vec3, Vec3)>,
    follows: bool,
    solid: std::sync::Arc<Vec<(Vec<Vec3>, Vec<[u32; 3]>)>>,
    built: bool,
    marker: Entity,
    town: Vec<Entity>,
    parts: [Vec<(Entity, usize)>; 2],
    foam: Vec<Entity>,
}

impl Meridian {
    pub fn place(&self) -> Mat4 {
        Mat4::from_rotation_translation(Quat::from_rotation_z(self.yaw), self.at.extend(0.0))
    }
    pub fn out(&self, p: Vec3) -> Vec3 {
        self.place().transform_point3(p)
    }
    pub fn on(&self, p: Vec3) -> Vec3 {
        Quat::from_rotation_z(-self.yaw) * (p - self.at.extend(0.0))
    }
    pub fn spots(&self) -> Vec<(Who, Vec3)> {
        if !self.up { return Vec::new() }
        let deck = |p: Vec2| p.extend(level(p.x, p.y));
        vec![(Who::Tech(0), self.out(LIFT[0].extend(QUAY))), (Who::Tech(1), self.out(deck(LIFT[1]))), (Who::Tech(2), self.out(deck(HELM))), (Who::Tech(3), self.out((LANDING + v2(0.0, -14.0)).extend(QUAY)))]
    }
    fn lying(&self) -> bool {
        matches!(self.doing, Doing::Lying(_))
    }
}

/// Whether her side's in a ship's way somewhere (the harbour inside her isn't).
pub fn hull(w: &World, p: Vec2) -> bool {
    w.resource::<Meridian>().is_some_and(|m| m.at.distance(p) < 300.0 && { let q = m.on(p.extend(0.0)); q.y.abs() < 262.0 && q.x.abs() < half(q.y) * 0.92 && !(q.x.abs() < 20.5 && q.y < -160.0) })
}

/// An ordinary ship at the edge of the Wild Water: which way it throws her.
pub fn barred(w: &World, at: Vec2) -> Option<Vec2> {
    let wild = crate::weather::wild;
    if wild(at) < 0.06 || w.resource::<Meridian>().is_none_or(|m| m.inside || m.up) { return None }
    let g = Vec2::new(wild(at + Vec2::X * 40.0) - wild(at - Vec2::X * 40.0), wild(at + Vec2::Y * 40.0) - wild(at - Vec2::Y * 40.0));
    Some(-g.normalize_or(Vec2::Y))
}

/// The line she takes from where she is to one of her stops: out to the Wild Water, along it, and in again, its corners rounded off.
fn route(from: Vec2, to: Vec2) -> Vec<Vec2> {
    // (how far along the ring the nearest place on it is, and where)
    let near = |p: Vec2| { let mut best = (f32::MAX, 0.0, p); let mut s = 0.0; for k in RING.windows(2) { let d = k[1] - k[0]; let t = ((p - k[0]).dot(d) / d.length_squared()).clamp(0.0, 1.0); let q = k[0] + d * t; if q.distance(p) < best.0 { best = (q.distance(p), s + d.length() * t, q) } s += d.length() } best };
    let (a, b) = (near(from), near(to));
    let mut line = vec![from];
    if a.0 > 300.0 { line.push(a.2) }
    let mut s = 0.0;
    let mut turns: Vec<(f32, Vec2)> = RING.windows(2).map(|k| { s += k[0].distance(k[1]); (s, k[1]) }).filter(|t| t.0 > a.1.min(b.1) + 1.0 && t.0 < a.1.max(b.1) - 1.0).collect();
    if b.1 < a.1 { turns.reverse() }
    line.extend(turns.into_iter().map(|t| t.1));
    if b.0 > 300.0 { line.push(b.2) }
    line.push(to);
    line.dedup_by(|a, b| a.distance(*b) < 10.0);
    // (round each corner over a kilometre or so)
    let mut out = vec![line[0]];
    for k in line.windows(3) {
        let (p, q, r) = (k[0], k[1], k[2]);
        let w = (p.distance(q) * 0.45).min(q.distance(r) * 0.45).min(1500.0);
        let (a, c) = (q + (p - q).normalize_or_zero() * w, q + (r - q).normalize_or_zero() * w);
        for i in 0..=16 { let t = i as f32 / 16.0; out.push(a.lerp(q, t).lerp(q.lerp(c, t), t)) }
    }
    out.push(line[line.len() - 1]);
    out
}
fn long(l: &[Vec2]) -> f32 {
    l.windows(2).map(|k| k[0].distance(k[1])).sum()
}
fn along(l: &[Vec2], mut s: f32) -> Vec2 {
    for k in l.windows(2) { let d = k[0].distance(k[1]); if s <= d { return k[0].lerp(k[1], (s / d.max(1e-3)).max(0.0)) } s -= d }
    l[l.len() - 1]
}

const FIRST: usize = 3;
fn start(stop: usize) -> (Vec2, f32) {
    // (lying with her stern to the Wild Water)
    let at = STOPS[stop].1;
    let way = route(STOPS[4].1, at);
    (at, if stop == 4 { PI } else { heading(at - along(&way, long(&way) - 200.0)) })
}

pub fn first_of(l: &Local) -> (Vec3, f32) {
    let (at, yaw) = start(FIRST);
    (Mat4::from_rotation_translation(Quat::from_rotation_z(yaw), at.extend(0.0)).transform_point3(foot(l)), l.yaw + yaw)
}
fn foot(l: &Local) -> Vec3 {
    let p = Vec2::from(l.at) - Vec2::Y * OFF;
    p.extend(l.z.unwrap_or(level(p.x, p.y)))
}
pub fn stage_of(l: &Local) -> Vec3 {
    STAGE + foot(l)
}

pub fn ready(w: &mut World) {
    let (mut p, ground, _) = town();
    p.stone(&ground);
    for m in shells() { p.stone(&m) }
    let solid = crate::place::lots(&p.solid_parts(), 2500);
    if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("The Meridian's decks: {} thousand triangles, {} solid", p.triangles() / 1000, p.solids() / 1000) }
    let marker = w.spawn_named("Meridian's guest", Transform::default());
    let (at, yaw) = start(FIRST);
    w.insert_resource(Meridian { at, yaw, stop: FIRST, doing: Doing::Lying(0.0), way: Vec::new(), speed: 0.0, up: false, stowed: false, asked: None, seen: None, inside: false, clock: 0.0, shy: 0.0, sighted: false, staged: false, stood: None, follows: false, solid: std::sync::Arc::new(solid), built: false, marker, town: Vec::new(), parts: [Vec::new(), Vec::new()], foam: Vec::new() });
}

/// Puts her at one of her stops, and everybody on her.
pub fn put(w: &mut World, stop: usize) {
    let (Some(mut m), Some(mut p)) = (w.remove_resource::<Meridian>(), w.remove_resource::<Play>()) else { return };
    let was = m.yaw;
    m.stop = stop % STOPS.len();
    (m.at, m.yaw) = start(m.stop);
    (m.doing, m.speed) = (Doing::Lying(0.0), 0.0);
    carry(&m, &mut p, w, was);
    w.insert_resource(p);
    w.insert_resource(m);
}

/// The captain, set down on her quay.
pub fn land(w: &mut World, p: &mut Play) {
    let Some(m) = w.resource_mut::<Meridian>() else { return };
    m.up = true;
    let (at, yaw) = (m.out(LANDING.extend(QUAY + 0.06)), m.yaw);
    p.go(w, at, yaw);
    p.steady = 8;
}

fn carry(m: &Meridian, p: &mut Play, w: &mut World, was: f32) {
    let (turn, a) = (Quat::from_rotation_z(m.yaw - was), m.yaw - was);
    for q in p.people.iter_mut() {
        let Who::Local(n) = q.who else { continue };
        let l = &LOCALS[n as usize];
        if !rides(l) { continue }
        q.at = m.out(foot(l));
        q.yaw += a;
        q.home = m.yaw + l.yaw;
        if let Some(t) = w.get_mut::<Transform>(q.root) { t.translation = q.at; t.rotation = turn * t.rotation }
    }
}

/// Where the captain is, whether or not they're at her stage just now.
pub fn captain(w: &World, c: Entity) -> Option<Vec3> {
    let m = w.resource::<Meridian>().filter(|m| m.staged)?;
    Some(m.out(w.get::<Transform>(c)?.translation - STAGE))
}

/// For pictures: the captain somewhere on her (or by her, with `up` left off), and how fast she's going.
pub fn pose(w: &mut World, at: Vec3, going: bool) {
    let (Some(mut m), Some(c)) = (w.remove_resource::<Meridian>(), w.resource::<Play>().map(|p| p.captain)) else { return };
    (m.staged, m.stood, m.shy) = (false, None, 900.0);
    m.up = at.z > 2.0;
    if going { m.way = vec![m.at, m.at + Vec2::from_angle(m.yaw + FRAC_PI_2) * 30_000.0]; (m.doing, m.speed) = (Doing::Going(2000.0), 120.0) }
    let to = m.out(at);
    if let Some(t) = w.get_mut::<Transform>(c) { t.translation = to }
    w.insert_resource(m);
}
/// (where she is when a game begins)
pub fn lies() -> Mat4 {
    let (at, yaw) = start(FIRST);
    Mat4::from_rotation_translation(Quat::from_rotation_z(yaw), at.extend(0.0))
}

#[cfg(test)]
pub fn moved_to(w: &mut World, at: Vec3) {
    let Some(mut m) = w.remove_resource::<Meridian>() else { return };
    let q = m.on(at);
    m.stood = None;
    (m.staged, m.up) = (false, q.z > 1.0 && q.z < 60.0 && q.truncate().length() < 280.0 && q.x.abs() < half(q.y));
    w.insert_resource(m);
}

pub fn come_in(w: &mut World) {
    let Some(mut m) = w.remove_resource::<Meridian>() else { return };
    if m.staged {
        m.staged = false;
        if let Some(c) = w.resource::<Play>().map(|p| p.captain) {
            if let Some(t) = w.get_mut::<Transform>(c) { let q = t.translation - STAGE; t.translation = m.out(q); m.stood = Some((q, t.translation)) }
            if let Some(k) = w.get_mut::<Walker>(c) { k.wish = Quat::from_rotation_z(m.yaw) * k.wish }
        }
    }
    w.insert_resource(m);
}

fn hide(w: &mut World, e: Entity, gone: bool) {
    if w.has::<Hidden>(e) != gone {
        if gone { w.insert(e, Hidden) } else { w.remove::<Hidden>(e); }
    }
}

pub fn system(w: &mut World) {
    let dt = w.resource::<Time>().map_or(0.0, |t| t.delta).clamp(0.0, 0.1);
    let (Some(mut m), Some(mut p)) = (w.remove_resource::<Meridian>(), w.remove_resource::<Play>()) else { return };
    let dt = if p.paused { 0.0 } else { dt };
    m.clock += dt;
    m.shy = (m.shy - dt).max(0.0);
    let me = w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation);
    let here = m.stood.take().map_or_else(|| m.on(me), |(q, at)| q + Quat::from_rotation_z(-m.yaw) * (me - at));
    let was = m.yaw;
    let off = m.at.distance(me.truncate());
    let (sailing, slow) = w.resource::<Ship>().map_or((false, false), |s| (s.helm.is_some(), s.helm.as_ref().is_some_and(|h| h.speed.abs() < 3.5)));
    let mut moved: Option<Vec3> = None;

    if !m.built && off < 2600.0 {
        m.built = true;
        for (vertices, triangles) in m.solid.iter().cloned() {
            let e = w.spawn_named("The Meridian, solid", Transform::at(STAGE));
            w.insert(e, Body::Fixed);
            w.insert(e, Shape::new(ShapeKind::Mesh { vertices, triangles }));
        }
        if m.up { p.steady = p.steady.max(4) }
    }
    if m.up && (here.z < -3.0 || here.truncate().length() > 320.0) { m.up = false }
    if off < 2400.0 {
        if !m.sighted && !m.up { p.story.news = Some((if p.story.has("mer_up") { "The Meridian" } else { "A ship, and she's the size of an island. There are TOWERS on her" }.into(), 0.0)) }
        m.sighted = true;
        m.seen = Some(m.at);
    } else if off > 3200.0 { m.sighted = false }

    // the Wild Water's rules: an ordinary ship's turned back, and the Meridian comes for her
    if let Some(at) = w.resource::<Ship>().and_then(|s| s.helm.as_ref()).map(|h| h.at) {
        if m.inside && crate::weather::wild(at) < 0.02 { m.inside = false }
        if !m.inside && crate::weather::belt(at).max(crate::weather::wild(at)) > 0.4 && m.shy <= 0.0 && !m.up && off > 1500.0 {
            // in from the middle of it, stern first
            let (from, k) = (0..36).map(|i| Vec2::from_angle(i as f32 / 36.0 * TAU)).map(|d| (d, crate::weather::wild(at + d * 1500.0) + crate::weather::wild(at + d * 900.0))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((Vec2::Y, 0.0));
            if k > 0.9 {
                m.at = at + from * 1900.0;
                m.yaw = heading(from);
                m.stop = [0usize, 1, 2, 3][crate::isles::sea_of(at)];
                (m.doing, m.shy, m.sighted) = (Doing::Backing(1900.0 - 420.0), 60.0, true);
                p.story.news = Some(("Nothing gets through there by sail. But something's answering: heave to".into(), 0.0));
            }
        }
    }

    // in through her stern, by ship; or hauled out of the water
    let bay = here.x.abs() < 24.0 && (-330.0..-200.0).contains(&here.y);
    if !m.up && bay && sailing && m.speed.abs() < 40.0 && m.shy < 58.0 {
        crate::sail::leave(&mut p, w, None);
        if let Some(s) = w.resource_mut::<Ship>() { s.lies = Lies::Sea { at: v2(0.0, -60_000.0), yaw: 0.0 } }
        (m.stowed, m.inside) = (true, false);
        m.up = true;
        m.doing = Doing::Lying(0.0);
        m.speed = 0.0;
        moved = Some(LANDING.extend(QUAY + 0.06));
        p.story.news = Some(("The doors close behind you, and the water's as flat as a table".into(), 0.0));
        if !p.story.has("mer_up") { p.story.note("crossing"); p.story.note("mer_up") }
    } else if !m.up && p.swimming && here.x.abs() < 60.0 && (-320.0..-140.0).contains(&here.y) && here.z < 4.0 {
        m.up = true;
        moved = Some(LANDING.extend(QUAY + 0.06));
        p.story.news = Some(("A hand, and then a towel. They've clearly done this before".into(), 0.0));
        if !p.story.has("mer_up") { p.story.note("crossing"); p.story.note("mer_up") }
    }

    match m.asked.take().filter(|_| m.up) {
        Some(k @ (0 | 1)) => {
            let to = LIFT[1 - k as usize] + v2(-3.2, 0.0);
            moved = Some(to.extend(if k == 0 { level(to.x, to.y) } else { QUAY } + 0.06));
            p.story.news = Some((if k == 0 { "The deck" } else { "The harbour" }.into(), 0.0));
        }
        Some(3) if !m.lying() => p.story.news = Some(("Not while she's under way. The doors won't open".into(), 0.0)),
        Some(3) => {
            m.up = false;
            m.shy = 90.0;
            if m.stowed {
                m.stowed = false;
                let (at, yaw) = (m.out(Vec3::new(0.0, -380.0, 0.0)).truncate(), m.yaw + PI);
                m.inside = crate::weather::wild(at) > 0.02;
                if let Some(s) = w.resource_mut::<Ship>() { s.lies = Lies::Sea { at, yaw } }
                crate::sail::take(&mut p, w);
                p.dark = 1.0;
                p.story.news = Some((format!("Out through the stern doors, into {}", STOPS[m.stop].0.replace("The", "the")), 0.0));
            } else {
                let sea = m.stop.min(3);
                let n = (0..crate::isles::ISLES.len()).filter(|n| crate::isles::sea_of(crate::isles::ISLES[*n].at()) == sea && *n != crate::roam::TURTLE).min_by(|x, y| crate::isles::ISLES[*x].at().distance(m.at).total_cmp(&crate::isles::ISLES[*y].at().distance(m.at))).unwrap_or(0);
                let (dock, yaw) = p.docks[n];
                p.go(w, dock, yaw);
                p.isle = n;
                p.story.news = Some((format!("Her tender puts you ashore at {}", crate::isles::ISLES[n].name), 0.0));
            }
        }
        Some(k @ 10..) => {
            let to = (k - 10) as usize % STOPS.len();
            if matches!(m.doing, Doing::Going(_)) { p.story.news = Some(("She's under way already".into(), 0.0)) } else if to == m.stop && m.at.distance(STOPS[to].1) < 3000.0 { p.story.news = Some(("You're there now".into(), 0.0)) } else {
                m.way = route(m.at, STOPS[to].1);
                // (she turns where she lies: begin the way she's pointing)
                let ahead = m.at + Vec2::from_angle(m.yaw + FRAC_PI_2) * 500.0;
                if (ahead - m.at).normalize().dot((along(&m.way, 400.0) - m.at).normalize_or_zero()) < 0.8 { let side = (along(&m.way, 1200.0) - m.at).perp_dot(Vec2::from_angle(m.yaw + FRAC_PI_2)).signum(); let r = Vec2::from_angle(m.yaw) * side; let far = along(&m.way, 1500.0); let (a, b, c) = (m.at, ahead + r * 200.0, ahead + r * 1100.0); let mut l: Vec<Vec2> = (0..=20).map(|i| { let t = i as f32 / 20.0; let (p, q, s) = (a.lerp(ahead, t), ahead.lerp(b.lerp(c, 0.5), t), b.lerp(c, 0.5).lerp(far, t)); p.lerp(q, t).lerp(q.lerp(s, t), t) }).collect(); let whole = long(&m.way); let mut s = 1560.0; while s < whole { l.push(along(&m.way, s)); s += 60.0 } l.push(STOPS[to].1); m.way = l }
                m.stop = to;
                m.doing = Doing::Going(0.0);
                let time = long(&m.way) / TOP + TOP / PUSH;
                p.story.news = Some((format!("For {}. {} and a half minutes, she says, and hold on to something", STOPS[to].0.replace("The", "the"), (time / 60.0) as i32), 0.0));
            }
        }
        _ => {}
    }

    // where she goes
    match m.doing {
        Doing::Lying(t) => { m.doing = Doing::Lying(t + dt); m.speed = 0.0; if t > 420.0 && !m.up && off > 7000.0 { let n = (m.stop + 1) % 4; m.way = route(m.at, STOPS[n].1); m.stop = n; m.doing = Doing::Going(0.0) } }
        Doing::Backing(left) => {
            // (easing off as she gets there; and not over anybody)
            let v = (left * 0.16).clamp(4.0, 46.0);
            let v = if off < 380.0 { 0.0 } else { v };
            m.speed += (-v - m.speed).clamp(-14.0 * dt, 14.0 * dt);
            m.at += Vec2::from_angle(m.yaw + FRAC_PI_2) * m.speed * dt;
            let left = left + m.speed * dt;
            m.doing = if left < 1.0 || off < 380.0 && m.speed.abs() < 0.5 { p.story.news = Some(("Her stern doors are open. Sail in".into(), 0.0)); Doing::Lying(0.0) } else { Doing::Backing(left) };
            if slow { m.shy = m.shy.max(30.0) }
        }
        Doing::Going(s) => {
            let whole = long(&m.way);
            let want = TOP.min((2.0 * PUSH * (whole - s).max(0.0)).sqrt().max(2.0));
            m.speed += (want - m.speed).clamp(-PUSH * 1.6 * dt, PUSH * dt);
            let s = (s + m.speed * dt).min(whole);
            m.at = along(&m.way, s);
            let d = along(&m.way, s + 130.0) - along(&m.way, (s - 130.0).max(0.0));
            if s + 130.0 < whole && d.length() > 20.0 { let to = heading(d); let e = (to - m.yaw + PI).rem_euclid(TAU) - PI; m.yaw += e.clamp(-0.30 * dt, 0.30 * dt) }
            m.doing = Doing::Going(s);
            if whole - s < 0.6 {
                m.doing = Doing::Lying(0.0);
                m.speed = 0.0;
                if m.up { p.story.news = Some((STOPS[m.stop].0.into(), 0.0)); p.story.note("mer_done") }
            }
        }
    }

    carry(&m, &mut p, w, was);
    if let Some(to) = moved {
        let (at, yaw) = (m.out(to), m.yaw + if to.y > -140.0 { PI } else { 0.0 });
        p.go(w, at, yaw);
        p.steady = 6;
        m.follows = false;
    }
    let here = moved.map_or(here, |q| q + Vec3::Z * crate::play::MIDDLE);
    let me = if moved.is_some() { w.get::<Transform>(p.captain).map_or(me, |t| t.translation) } else { me };
    if m.up {
        let now = m.out(here);
        if let Some(t) = w.get_mut::<Transform>(p.captain) { t.translation = now }
        if let Some(t) = w.get_mut::<Transform>(p.figure) { t.translation += now - me }
        let from = if m.follows { w.get::<Transform>(m.marker).map_or(me, |t| t.translation) } else { me };
        if let Some(t) = w.get_mut::<Transform>(p.camera) { t.translation += now - from }
        look_round(&m, w, &p, now);
    }
    let after = w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation);
    if let Some(t) = w.get_mut::<Transform>(m.marker) { t.translation = after }
    if m.up || m.follows {
        let follows = if m.up { "Meridian's guest" } else { "Captain" };
        if let Some(o) = w.get_mut::<Orbit>(p.camera) { if o.target != follows && (m.up || o.target == "Meridian's guest") { o.target = follows.into() } }
    }
    m.follows = m.up;
    if m.up && m.built {
        m.staged = true;
        if let Some(t) = w.get_mut::<Transform>(p.captain) { t.translation = STAGE + here }
        if let Some(k) = w.get_mut::<Walker>(p.captain) { k.wish = Quat::from_rotation_z(-m.yaw) * k.wish }
    }
    show(&m, w, after.truncate());
    w.insert_resource(p);
    w.insert_resource(m);
}

fn look_round(m: &Meridian, w: &mut World, p: &Play, now: Vec3) {
    let Some(cam) = w.get::<Transform>(p.camera).map(|t| t.translation) else { return };
    let (from, to) = (STAGE + m.on(now) + Vec3::Z * 0.6, STAGE + m.on(cam));
    let (d, far) = ((to - from).normalize_or(Vec3::Y), to.distance(from));
    let solid = !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER);
    let hit = w.resource::<hearth_physics::Physics>().and_then(|k| k.ray_hit(from, d, far + 0.3, &[p.captain], solid)).map(|h| h.distance);
    if let (Some(h), Some(t)) = (hit, w.get_mut::<Transform>(p.camera)) { t.translation = m.out(from + d * (h - 0.3).max(0.4) - STAGE) }
}

// ---- What she's made of ----

/// Her pieces: which model, where it goes on her, how big, and whether (and how fast) it turns.
fn pieces() -> Vec<(&'static str, Vec3, f32, f32, f32)> {
    let mut o = vec![("hull", Vec3::ZERO, 0.0, 100.0, 0.0), ("spire", Vec3::new(0.0, 3.0, 42.0), 0.0, 100.0, 0.0), ("halo", Vec3::new(0.0, 3.0, 92.0), 0.0, 33.0, 0.16), ("halo", Vec3::new(0.0, 3.0, 138.0), 0.0, 17.0, -0.34)];
    for s in [-1.0f32, 1.0] {
        for (i, y) in [-62.0f32, -20.0, 24.0, 68.0].into_iter().enumerate() { o.push(("tower", Vec3::new(s * 43.2, y, 34.0), if s > 0.0 { 0.0 } else { PI } + 0.5 * i as f32, 54.0 + [0.0f32, 22.0, 30.0, 8.0][i], 0.0)) }
        for (i, (x, y)) in BLOCKS.into_iter().enumerate() { o.push(("block", Vec3::new(s * x, y, 26.0), 1.3 * i as f32 * s + 0.4, 80.0 - 5.0 * (i % 3) as f32, 0.0)) }
        for (x, y, z, k) in [(100.0f32, -196.0f32, 22.0f32, 52.0f32), (103.0, -96.0, 24.0, 40.0)] { o.push(("nacelle", Vec3::new(s * x, y, z), 0.0, k, 0.0)); o.push(("fan", Vec3::new(s * x, y + 0.24 * k, z), 0.0, k, 9.0)) }
        o.push(("dish", Vec3::new(s * 58.0, -206.0, 26.0), s * 0.7, 20.0, 0.05 * s));
        // (a size under nothing's a mirror of it: the wings lean out either side)
        o.push(("sail", Vec3::new(s * 78.0, -152.0, 26.0), 0.0, 95.0 * s, 0.0));
        o.push(("sail", Vec3::new(s * 70.0, -226.0, 26.0), 0.0, 62.0 * s, 0.0));
    }
    o.push(("works", Vec3::ZERO, 0.0, 100.0, 0.0));
    for (x, y, k) in DOMES { o.push(("dome", Vec3::new(x, y, level(x, y)), 0.0, k, 0.0)) }
    o.push(("globe", Vec3::new(0.0, 62.0, 57.0), 0.0, 7.5, 0.22));
    o.push(("flyer", Vec3::new(-44.0, -168.0, 26.05), 0.5, 21.0, 0.0));
    o.push(("flyer", Vec3::new(0.0, -196.0, 26.05), -0.3, 17.0, 0.0));
    // and what's about: trams on their line, and things flying round her (how big, and where in its round each is)
    for i in 0..4 { o.push(("tram", Vec3::ZERO, 0.0, 12.0, i as f32 * 0.25)) }
    for i in 0..3 { o.push(("flyer", Vec3::new(0.0, 0.0, 120.0 + 26.0 * i as f32), 1.0, 15.0, i as f32 * 0.37 + 0.1)) }
    for i in 0..if crate::low() { 12 } else { 26 } { o.push(("drone", Vec3::ZERO, 0.0, 2.3, i as f32)) }
    o
}
/// Gardens under glass: where, and how far across (half).
const DOMES: [(f32, f32, f32); 2] = [(45.0, -168.0, 15.5), (0.0, 216.0, 11.0)];
/// The tram's line (as `loop` in `meridian.py`): half its width, its ends, how high, how round its corners; and its pillars.
const RAIL: (f32, f32, f32, f32, f32) = (57.0, -128.0, 98.0, 47.0, 16.0);
const PILLARS: [(f32, f32); 8] = [(57.0, -110.0), (57.0, -72.0), (57.0, -32.0), (57.0, 9.0), (57.0, 49.0), (57.0, 80.0), (22.0, 98.0), (14.0, -128.0)];

/// How far along the tram's line is where, and which way it's facing there.
fn rail(s: f32) -> (Vec3, f32) {
    let (w, a, b, z, r) = RAIL;
    let (up, over, bend) = (b - a - 2.0 * r, 2.0 * (w - r), FRAC_PI_2 * r);
    let mut s = s.rem_euclid(2.0 * (up + over) + 4.0 * bend);
    for (k, long) in [up, over, up, over].into_iter().enumerate() {
        let turn = Quat::from_rotation_z(k as f32 * FRAC_PI_2);
        let (half, out) = if k % 2 == 0 { ((b - a) / 2.0, w) } else { (w, (b - a) / 2.0) };
        let mid = Vec3::new(0.0, (a + b) / 2.0, z);
        if s < long { return (mid + turn * Vec3::new(out, s - half + r, 0.0), k as f32 * FRAC_PI_2) }
        s -= long;
        if s < bend { let t = s / r; return (mid + turn * Vec3::new(out - r + r * t.cos(), half - r + r * t.sin(), 0.0), k as f32 * FRAC_PI_2 + t) }
        s -= bend;
    }
    unreachable!()
}

/// Something that gets about: where it is at a time, and how it's turned.
fn about(name: &str, at: Vec3, yaw: f32, k: f32, clock: f32) -> Option<(Vec3, Quat)> {
    let v = Vec3::new;
    match name {
        "tram" => {
            // (they wait at every stop a while: two to a round)
            let round = 2.0 * (226.0 - 32.0 + 114.0 - 32.0) + TAU * 16.0;
            let u = clock / 16.0 + k * 4.0;
            let s = (u.floor() + smooth(0.30, 1.0, u.fract())) * round / 4.0 + 80.0;
            let (p, a) = rail(s);
            Some((p + Vec3::Z * 0.7, Quat::from_rotation_z(a)))
        }
        "flyer" if yaw == 1.0 => {
            let (dir, a) = (if k > 0.4 && k < 0.6 { -1.0f32 } else { 1.0 }, k * TAU);
            let p = |t: f32| { let a = a + dir * t * 0.11; v(a.cos() * (150.0 + 30.0 * (t * 0.07 + k).sin()), a.sin() * 250.0, at.z + 12.0 * (t * 0.13 + k * 9.0).sin()) };
            let d = p(clock + 0.2) - p(clock);
            Some((p(clock), Quat::from_rotation_z(heading(d.truncate())) * Quat::from_rotation_y(-dir * 0.35)))
        }
        "drone" => {
            let i = k as i32;
            let h = |n: i32| hash(i, n, 7650);
            // (each has a tower to go round, up and down it; a few keep to the gardens)
            let c = if i % 4 == 3 { v(0.0, 150.0, 40.0) } else { v(43.2 * if i % 2 == 0 { 1.0 } else { -1.0 }, [-62.0f32, -20.0, 24.0, 68.0][(h(1) * 3.99) as usize], 74.0) };
            let (r, w) = (if i % 4 == 3 { 12.0 + 12.0 * h(2) } else { 15.0 + 7.0 * h(2) }, (0.16 + 0.22 * h(3)) * if h(4) < 0.5 { 1.0 } else { -1.0 });
            let a = clock * w + h(5) * TAU;
            Some((c + v(a.cos() * r, a.sin() * r, (if i % 4 == 3 { 4.0 } else { 20.0 }) * (clock * 0.11 + h(6) * TAU).sin()), Quat::from_rotation_z(a + if w < 0.0 { PI } else { 0.0 }) * Quat::from_rotation_x(-0.12)))
        }
        _ => None,
    }
}
const BLOCKS: [(f32, f32); 5] = [(71.0, -128.0), (73.0, -92.0), (73.5, -52.0), (71.5, -12.0), (66.0, 30.0)];

/// What's solid of the big pieces.
fn shells() -> Vec<MeshData> {
    let mut out = vec![];
    for (name, at, _, s, _) in pieces() {
        let line: Vec<(f32, f32)> = match name { "spire" => vec![(20.0, 0.0), (14.0, 12.0), (14.0, 40.0)], "tower" => vec![(0.150 * s, 0.0), (0.14 * s, s * 0.6), (0.01, s * 0.6)], "block" => vec![(0.170 * s, 0.0), (0.170 * s, 0.14 * s), (0.01, 0.14 * s)], "dish" => vec![(0.2 * s, 0.0), (0.1 * s, 0.5 * s)], "dome" => vec![(1.05 * s, -0.5), (1.02 * s, 0.1 * s), (0.9 * s, 0.4 * s), (0.5 * s, 0.75 * s)], "sail" => vec![(0.075 * s.abs(), 0.0), (0.05 * s.abs(), 0.2 * s.abs())], "flyer" if at.z < 30.0 => vec![(0.16 * s, 0.0), (0.16 * s, 0.25 * s), (0.01, 0.25 * s)], _ => continue };
        let mut m = MeshData::default();
        lathe(&mut m, Mat4::from_translation(at), &line, 14, true);
        out.push(m);
    }
    for (x, y) in PILLARS { for s in [-1.0f32, 1.0] { let mut m = MeshData::default(); lathe(&mut m, Mat4::from_translation(Vec3::new(s * x, y, level(x, y) - 0.5)), &[(1.5, 0.0), (1.5, 2.0), (0.7, 3.5), (0.7, 12.0)], 10, true); out.push(m) } }
    out
}

/// Each part of her, where it is just now.
fn show(m: &Meridian, w: &mut World, eye: Vec2) {
    let off = m.at.distance(eye);
    let far = off > if crate::low() { 5200.0 } else { 9000.0 };
    let all = m.place() * Mat4::from_rotation_x(0.010 * (m.clock * 0.3).sin()) * Mat4::from_rotation_y(0.006 * (m.clock * 0.23).cos());
    let all = if m.up { m.place() } else { all };
    let (_, q, t) = all.to_scale_rotation_translation();
    for &e in &m.town { hide(w, e, far || off > 2600.0); if let Some(x) = w.get_mut::<Transform>(e) { (x.translation, x.rotation) = (t, q) } }
    let fine = usize::from(crate::low() || off > 700.0);
    let fix = Mat4::from_quat(hearth_assets::ModelFile::UP_FIX);
    let list = pieces();
    for (lod, parts) in m.parts.iter().enumerate() {
        let seen = !far && lod == fine;
        for &(e, k) in parts {
            hide(w, e, !seen);
            if !seen { continue }
            let (name, at, yaw, size, turns) = list[k];
            let spin = if name == "fan" { Quat::from_rotation_y(m.clock * (2.0 + turns * (m.speed.abs() / TOP))) } else { Quat::from_rotation_z(yaw + turns * m.clock) };
            let (at, spin) = about(name, at, yaw, turns, m.clock).unwrap_or((at, spin));
            let lift = if name == "halo" { 1.4 * (m.clock * 0.5 + size).sin() } else { 0.0 };
            let (scale, rotation, translation) = (all * Mat4::from_translation(at + Vec3::Z * lift) * Mat4::from_quat(spin) * Mat4::from_scale(Vec3::new(size, size.abs(), size.abs())) * fix).to_scale_rotation_translation();
            if let Some(x) = w.get_mut::<Transform>(e) { *x = Transform { translation, rotation, scale } }
        }
    }
    for &e in &m.foam {
        let on = off < 4200.0 && m.speed.abs() > 1.0;
        hide(w, e, !on);
        if !on { continue }
        let k = (m.speed.abs() / 60.0).min(1.0);
        if let Some(x) = w.get_mut::<Transform>(e) { *x = Transform { translation: m.at.extend(-1.0 + 0.5 * (m.clock * 3.0).sin()), rotation: Quat::from_rotation_z(m.yaw + if m.speed < 0.0 { PI } else { 0.0 }), scale: Vec3::new(1.0 + 0.02 * (m.clock * 5.0).sin(), 1.0, 0.3 + 1.1 * k) } }
    }
}

pub fn dress(w: &mut World, r: &mut Renderer) -> Result<(), String> {
    let low = crate::low();
    let (place, ground, bloom) = town();
    let mut town = crate::place::hang(w, r, &place, crate::isles::Kind::Gone)?;
    // her deck: pale tiles, lit lanes, lawns round the houses, rings round the spire, two pads
    let n = if low { 1024usize } else { 2048 };
    let picture: Vec<u8> = (0..n * n).flat_map(|i| {
        let p = v2((i % n) as f32 / n as f32 * 200.0 - 100.0, (i / n) as f32 / n as f32 * 530.0 - 265.0);
        let v = Vec3::new;
        let (fine, grain) = (crate::land::fbm(p / 3.0, 7600), hash(i as i32, 1, 7601));
        let tile = |s: f32| { let g = (p / s).floor(); let e = (p / s - g - 0.5).abs().max_element(); (hash(g.x as i32, g.y as i32, 7602), smooth(0.44, 0.49, e)) };
        let (a, e) = tile(4.0);
        let mut c = v(0.70, 0.75, 0.78) * (0.90 + 0.12 * a) * (1.0 - 0.30 * e);
        // (broad bands of darker plate across her, teal at their edges; a field of six-sided tiles aft, and chevrons where things land and lift)
        let band = ((p.y + 265.0) / 46.0).fract();
        c = c.lerp(v(0.46, 0.53, 0.58) * (0.9 + 0.12 * a) * (1.0 - 0.3 * e), smooth(0.02, 0.03, band) * smooth(0.25, 0.24, band) * smooth(7.5, 8.0, p.x.abs()));
        c = c.lerp(v(0.10, 0.50, 0.55), if (band - 0.27).abs() < 0.006 && p.x.abs() > 8.0 { 1.0 } else { 0.0 });
        if p.y < -140.0 {
            let (w, h) = (7.0f32, 7.0 * 1.732);
            let near = |o: Vec2| { let q = ((p - o) / v2(w, h)).round() * v2(w, h) + o; (p - q, q) };
            let ((d0, q0), (d1, q1)) = (near(Vec2::ZERO), near(v2(w / 2.0, h / 2.0)));
            let (d, q) = if d0.length() < d1.length() { (d0, q0) } else { (d1, q1) };
            let r = d.x.abs().max(d.x.abs() * 0.5 + d.y.abs() * 0.866) / (w / 2.0);
            let k = hash(q.x as i32, q.y as i32, 7603);
            c = (if k < 0.10 { v(0.12, 0.44, 0.48) } else if k < 0.3 { v(0.40, 0.46, 0.51) } else { v(0.64, 0.69, 0.73) * (0.9 + 0.15 * k) }) * (1.0 - 0.45 * smooth(0.90, 0.97, r)) * (0.96 + 0.06 * fine);
        }
        let edge = half(p.y) - p.x.abs();
        if (2.2..3.6).contains(&edge) && p.y.abs() < 240.0 { c = if ((p.y + p.x.abs()) / 2.4).rem_euclid(2.0) < 1.0 { v(0.92, 0.64, 0.16) } else { v(0.15, 0.17, 0.20) } }
        let lawn = BLOCKS.iter().map(|b| (p - v2(p.x.signum() * b.0, b.1)).length()).fold(f32::MAX, f32::min);
        let grass = v(0.24, 0.42, 0.14).lerp(v(0.42, 0.58, 0.22), fine) * (0.9 + 0.2 * grain);
        c = c.lerp(grass, smooth(0.5, -0.5, lawn - 19.5) * smooth(53.0, 54.0, p.x.abs()));
        // (the garden in her bows)
        let bow = ((p.x / 46.0).powi(2) + ((p.y - 176.0) / 42.0).powi(2)).sqrt();
        c = c.lerp(grass, smooth(1.02, 0.98, bow) * smooth(2.4, 3.0, p.x.abs()) * smooth(0.02, 0.06, (bow - 0.52).abs()));
        let lane = (p.x.abs() - 2.6).abs().min((p.x.abs() - 57.5).abs() + if (-150.0..52.0).contains(&p.y) { 0.0 } else { 9.0 });
        c = c.lerp(v(0.20, 0.86, 0.92), smooth(0.34, 0.14, lane) * if p.y.abs() < 228.0 { 1.0 } else { 0.0 });
        let q = (p - v2(0.0, 3.0)).length();
        if (21.0..36.0).contains(&q) {
            let t = (p.y - 3.0).atan2(p.x);
            let spoke = ((t / TAU * 16.0 + 0.5).rem_euclid(1.0) - 0.5).abs() * TAU / 16.0 * q;
            let wide = if (t / TAU * 16.0).round() as i32 % 2 == 0 { 2.2 } else { 1.1 } * (1.0 - (q - 21.0) / 15.0);
            c = c.lerp(v(0.62, 0.34, 0.18), if spoke < wide { 1.0 } else { 0.0 });
        }
        for ring in [24.0f32, 30.0] { c = c.lerp(v(0.20, 0.86, 0.92), smooth(0.5, 0.25, (q - ring).abs())) }
        for o in [v2(0.0, -196.0), v2(-44.0, -168.0)] { let d = (p - o).length(); c = c.lerp(v(0.20, 0.23, 0.27), smooth(17.3, 17.0, d)).lerp(v(0.95, 0.66, 0.20), smooth(0.6, 0.3, (d - 15.4).abs()).max(if d < 8.0 && ((p.x - o.x).abs() - 3.4).abs() < 0.7 && (p.y - o.y).abs() < 5.5 || (p.y - o.y).abs() < 0.7 && (p.x - o.x).abs() < 3.4 { 1.0 } else { 0.0 })) }
        [(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]
    }).collect();
    let picture = r.add_texture(&picture, n as u32, n as u32)?;
    let e = w.spawn_named("The Meridian's deck", Transform::default());
    w.insert(e, Model { mesh: r.add_mesh(&ground)?, material: Material { color: if low { [0.78, 0.80, 0.80, 1.0] } else { [0.72, 0.75, 0.76, 1.0] }, texture: Some(picture), roughness: 0.7, double_sided: true, ..Material::default() } });
    town.push(e);
    let e = w.spawn_named("The Meridian's trees", Transform::default());
    w.insert(e, Model { mesh: r.add_mesh(&bloom)?, material: Material { color: [0.30, 0.56, 0.24, 1.0], roughness: 1.0, double_sided: true, ..Material::default() } });
    town.push(e);
    let (up, notes) = hearth_game::models::upload(r, hearth_assets::load(&crate::body::data(if low { "meridian_low.glb" } else { "meridian.glb" }))?);
    for n in notes { eprintln!("meridian: {n}") }
    let parts = up.parts_with_nodes();
    let mut lists = [Vec::new(), Vec::new()];
    for (lod, how) in ["near", "far"].into_iter().enumerate() {
        if low && lod == 0 { continue }
        for (k, (name, ..)) in pieces().into_iter().enumerate() {
            let mut any = false;
            let node = format!("{name}_{how}");
            for (j, (m, _, n)) in parts.iter().filter(|(.., n)| up.file.nodes[*n].name == node).enumerate() {
                any = true;
                let c = m.material.color;
                let called = up.file.nodes[*n].mesh.and_then(|x| up.file.meshes[x].parts.get(j)).and_then(|x| x.1).map(|x| up.file.materials[x].name.clone()).unwrap_or_default();
                let material = if called.ends_with("light") { Material { color: [0.55, 0.98, 1.0, 1.0], emissive: [0.9, 3.2, 3.8], no_shadow: true, ..Material::default() } } else if called.ends_with("amber") { Material { color: [1.0, 0.72, 0.36, 1.0], emissive: [1.3, 0.75, 0.28], ..Material::default() } } else if called.ends_with("green") { Material { color: [0.20, 0.34, 0.11, 1.0], roughness: 1.0, double_sided: true, ..Material::default() } } else { Material { color: if low { [c[0] * 0.86, c[1] * 0.90, c[2] * 0.94, 1.0] } else { c }, double_sided: name == "fan", ..m.material } };
                let e = w.spawn_named("The Meridian", Transform::default());
                w.insert(e, Model { mesh: m.mesh, material });
                lists[lod].push((e, k));
            }
            if !any { return Err(format!("meridian.glb has no {node}")) }
        }
    }
    // white water down her sides
    let mut b = Builder::new();
    for i in 0..if low { 60 } else { 150 } { let u = i as f32 / if low { 60.0 } else { 150.0 }; let y = 250.0 - 540.0 * u; for s in [-1.0f32, 1.0] { let h = |k: i32| hash(i, k + s as i32 * 5, 7610); let x = half(y.max(-255.0)) * 0.86 + 6.0 * h(1) + 30.0 * u * u * h(2); lump(b.mesh(Surface::Snow), Vec3::new(s * x, y, 0.0), Vec3::new(2.4 + 3.0 * h(3), 5.0 + 5.0 * h(4), 2.0 + 5.0 * (1.0 - u).powi(4) + h(5)), Quat::from_rotation_z(0.2 * s), 6, |_| 1.0) } }
    let mesh = r.add_mesh(&b.finish().parts.remove(0).1)?;
    let e = w.spawn_named("The Meridian's wash", Transform::default());
    w.insert(e, Model { mesh, material: Material { color: [0.94, 0.98, 1.0, 1.0], roughness: 0.7, no_shadow: true, emissive: [0.10, 0.12, 0.13], ..Material::default() } });
    if let Some(mut m) = w.remove_resource::<Meridian>() { (m.town, m.parts, m.foam) = (town, lists, vec![e]); show(&m, w, m.at); w.insert_resource(m) }
    Ok(())
}

/// What the deck's walked on.
fn ground() -> MeshData {
    let mut m = MeshData::default();
    let (rows, cols) = (150usize, 53usize);
    // (a row either side of every ramp's end and a column either side of every step)
    let mut xs: Vec<f32> = (0..cols - 8).map(|j| j as f32 / (cols - 9) as f32 * 2.0 - 1.0).collect();
    xs.sort_by(f32::total_cmp);
    let y = |i: usize| -257.5 + 511.0 * i as f32 / (rows - 1) as f32;
    let lines = [34.0f32, 33.55, 52.0, 51.55];
    crate::far::sheet(&mut m, rows, cols, false, |i, j| {
        let y = y(i);
        let w = half(y).max(0.3) - 0.2;
        let mut all: Vec<f32> = xs.iter().map(|x| x * w).collect();
        for l in lines { for s in [-1.0f32, 1.0] { all.push((s * l).clamp(-w, w)) } }
        all.sort_by(f32::total_cmp);
        let x = all[j];
        Vec3::new(x, y, level(x, y) + 0.05)
    });
    for q in &mut m.vertices { q.uv = [(q.pos[0] + 100.0) / 200.0, (q.pos[1] + 265.0) / 530.0] }
    m
}

/// Everything small: rails, lamps, trees, benches, the lifts, the helm, and the harbour's quays.
pub fn town() -> (Place, MeshData, MeshData) {
    let mut p = Place::default();
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let v = Vec3::new;
    let on = |x: f32, y: f32| v(x, y, level(x, y) + 0.05);
    let (white, dark, lit, gold) = (Surface::Frame, Surface::Iron, Surface::Snow, Surface::Gold);
    // a rail of glass all round her, and along the terraces
    let run = |b: &mut Builder, small: &mut Builder, line: &[Vec3]| for k in line.windows(2) {
        let (a, c) = (k[0], k[1]);
        let d = c - a;
        if d.length() < 0.3 { continue }
        let q = Quat::from_rotation_arc(Vec3::X, d.normalize());
        b.boxr(Surface::Glass, (a + c) / 2.0 + Vec3::Z * 0.55, v(d.length(), 0.06, 0.95), q);
        b.boxr(white, (a + c) / 2.0 + Vec3::Z * 1.10, v(d.length() + 0.05, 0.16, 0.10), q);
        b.boxr(white, a + Vec3::Z * 0.55, v(0.14, 0.14, 1.2), q);
        small.boxr(lit, (a + c) / 2.0 + Vec3::Z * 0.10, v(d.length(), 0.10, 0.06), q);
    };
    for s in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=72).map(|i| { let y = -256.0 + 505.0 * i as f32 / 72.0; on(s * (half(y) - 1.0).max(0.2), y) }).collect();
        run(&mut b, &mut small, &edge);
        for (x, y0, y1) in [(51.2f32, -90.0f32, 94.0f32), (33.2, -40.0, 46.0)] { let l: Vec<Vec3> = (0..=14).map(|i| on(s * x, y0 + (y1 - y0) * i as f32 / 14.0)).collect(); run(&mut b, &mut small, &l) }
    }
    let stern: Vec<Vec3> = (0..=18).map(|i| on((half(-256.0) - 1.0) * (i as f32 / 9.0 - 1.0), -256.0)).collect();
    run(&mut b, &mut small, &stern);
    // lamps: a stem that bends over, a bar of light in it
    for s in [-1.0f32, 1.0] { for i in 0..15 { let y = -222.0 + 28.0 * i as f32; let x = if y.abs() < 120.0 { 5.0 } else { 6.5 }; if (y - 3.0).abs() < 34.0 { continue } let o = on(s * x, y); tube(b.mesh(white), &[o, o + v(0.0, 0.0, 3.0), o + v(-s * 0.5, 0.0, 4.2), o + v(-s * 1.6, 0.0, 4.6)], |t| 0.13 - 0.05 * t, 7); small.boxr(lit, o + v(-s * 1.2, 0.0, 4.42), v(0.9, 0.18, 0.08), Quat::IDENTITY) } }
    // trees in the bows, round a fountain of light; benches
    let mut bloom = MeshData::default();
    for i in 0..18 { let a = i as f32 / 18.0 * TAU + 0.17; let (x, y) = (a.cos() * 34.0, 176.0 + a.sin() * 31.0); if x.abs() < 5.0 || x.abs() > half(y) - 6.0 { continue } crate::drift::tree(&mut b, &mut bloom, on(x, y) - Vec3::Z * 0.2, 6.0 + 2.0 * hash(i, 1, 7620), i + 40) }
    let c = on(0.0, 176.0);
    lathe(b.mesh(white), Mat4::from_translation(c), &[(7.0, -0.2), (7.0, 0.7), (6.3, 0.75), (6.2, 0.3)], 30, false);
    lathe(b.mesh(Surface::Glass), Mat4::from_translation(c + Vec3::Z * 0.45), &[(6.3, 0.0), (0.01, 0.0)], 30, true);
    for i in 0..5 { let u = i as f32; lathe(small.mesh(lit), Mat4::from_rotation_translation(Quat::from_rotation_x(0.3 * (u * 1.3).sin()) * Quat::from_rotation_y(0.3 * (u * 1.7).cos()), c + Vec3::Z * (1.6 + 1.5 * u)), &[(3.4 - 0.6 * u, -0.10), (3.55 - 0.6 * u, 0.0), (3.4 - 0.6 * u, 0.10), (3.25 - 0.6 * u, 0.0), (3.4 - 0.6 * u, -0.10)], 34, true) }
    for i in 0..6 { let a = i as f32 / 6.0 * TAU + 0.52; seat(&mut b, c + v(a.cos() * 10.0, a.sin() * 10.0, 0.0), a + FRAC_PI_2) }
    for (i, (x, y)) in [(17.0f32, 62.0f32), (-17.0, 62.0), (17.0, -56.0), (-17.0, -56.0)].into_iter().enumerate() { let o = on(x, y); lathe(b.mesh(white), Mat4::from_translation(o), &[(2.2, 0.0), (2.5, 0.9), (2.2, 1.0), (2.1, 0.7), (0.01, 0.7)], 16, false); crate::drift::tree(&mut b, &mut bloom, o + Vec3::Z * 0.5, 5.0, i as i32 + 70) }
    // little carts that run along the lanes, parked: round, white, a band of light
    for (x, y, a) in [(57.5f32, -108.0f32, 0.0f32), (57.5, -34.0, 0.0), (-57.5, 10.0, PI), (-57.5, -72.0, PI), (9.0, -150.0, 1.2), (-9.5, 128.0, 0.3)] { let o = on(x, y); let q = Quat::from_rotation_z(a); lump(b.mesh(white), o + Vec3::Z * 1.25, v(1.15, 2.1, 0.95), q, 11, |_| 1.0); lump(b.mesh(Surface::Glass), o + Vec3::Z * 1.55 + q * v(0.0, 0.5, 0.0), v(1.0, 1.5, 0.85), q, 11, |_| 1.0); small.boxr(lit, o + Vec3::Z * 0.55, v(1.9, 3.4, 0.10), q); for s in [-1.0f32, 1.0] { b.boxr(dark, o + q * v(s * 0.8, 0.0, 0.3), v(0.3, 2.6, 0.3), q) } }
    // pictures of light, standing in the air: where things are
    for (x, y, h) in [(9.0f32, -112.0f32, 3.4f32), (-9.0, 100.0, 3.4), (12.0, -28.0, 4.0), (-12.0, -28.0, 4.0)] { let o = on(x, y); b.cyl(white, o, 0.6, 0.35, 14, true); small.boxr(Surface::Glass, o + Vec3::Z * (1.0 + h / 2.0), v(h * 1.1, 0.04, h), Quat::from_rotation_z(-x.signum() * 0.35)); for i in 0..4 { small.boxr(lit, o + Vec3::Z * (1.5 + h * 0.2 * i as f32), v(h * (0.85 - 0.17 * i as f32), 0.08, 0.14), Quat::from_rotation_z(-x.signum() * 0.35)) } }
    // the helm: a half ring of desks with the sea drawn in light over it
    let o = on(HELM.x, HELM.y + 4.2);
    for i in 0..9 { let a = -PI + (i as f32 + 0.5) / 9.0 * PI; let t = Quat::from_rotation_z(a + FRAC_PI_2); let e = o + v(a.cos() * 3.4, a.sin() * 3.4 + 0.9, 0.0); if i == 4 { continue } b.boxr(white, e + Vec3::Z * 0.5, v(1.3, 0.8, 1.0), t); b.boxr(lit, e + Vec3::Z * 1.04 + t * v(0.0, 0.0, 0.0), v(1.1, 0.6, 0.06), t * Quat::from_rotation_x(0.3)) }
    lathe(b.mesh(white), Mat4::from_translation(o + v(0.0, 1.2, 0.0)), &[(1.5, 0.0), (1.2, 0.9), (1.4, 1.0), (0.01, 1.0)], 20, false);
    for (z, r) in [(1.9f32, 1.3f32), (2.3, 1.55), (2.7, 1.3)] { lathe(small.mesh(lit), Mat4::from_translation(o + v(0.0, 1.2, z)), &[(r, -0.03), (r + 0.05, 0.0), (r, 0.03)], 30, true) }
    for i in 0..9 { let a = i as f32 * 2.4; lump(small.mesh(gold), o + v(a.cos() * 0.9, 1.2 + a.sin() * 0.9, 2.1 + 0.08 * i as f32), Vec3::splat(0.10), Quat::IDENTITY, 5, |_| 1.0) }
    // engines' arms
    for s in [-1.0f32, 1.0] { for (y, z) in [(-196.0f32, 22.0f32), (-96.0, 24.0)] { b.boxr(white, v(s * 88.0, y, z - 1.0), v(16.0, 12.0, 3.6), Quat::from_rotation_y(-s * 0.1)); b.boxr(lit, v(s * 88.0, y, z + 0.95), v(14.0, 0.6, 0.12), Quat::from_rotation_y(-s * 0.1)) } }
    // the lifts: a round car in a tube of light, at the quay and on deck
    for (q, z) in [(LIFT[0], QUAY), (LIFT[1], level(LIFT[1].x, LIFT[1].y))] { let o = q.extend(z); lathe(b.mesh(white), Mat4::from_translation(o), &[(2.5, -0.3), (2.5, 0.08), (0.01, 0.08)], 24, false); for a in 0..8 { let a = a as f32 / 8.0 * TAU + 0.39; if a.cos() < -0.8 { continue } b.boxr(white, o + v(a.cos() * 2.35, a.sin() * 2.35, 1.7), v(0.16, 0.16, 3.4), Quat::IDENTITY) } lathe(b.mesh(white), Mat4::from_translation(o), &[(2.6, 3.4), (2.6, 3.8), (1.2, 4.3), (0.01, 4.4)], 24, true); lathe(small.mesh(lit), Mat4::from_translation(o), &[(2.52, 3.3), (2.62, 3.36), (2.52, 3.42)], 24, true); small.boxr(lit, o + Vec3::Z * 3.2, v(1.4, 1.4, 0.1), Quat::IDENTITY) }
    // the harbour: quays either side, lights in the roof, cranes, crates, the doors standing open
    for s in [-1.0f32, 1.0] {
        // (in lengths: a walker catches on a face as long as all of it)
        for i in 0..26 { let y = -251.0 + 3.96 * i as f32; b.boxa(Surface::PaleStone, v((s * 21.4).min(s * 33.5), y, QUAY - 1.2), v((s * 21.4).max(s * 33.5), y + 3.96, QUAY)) }
        b.boxa(white, v((s * 33.4).min(s * 34.4), -252.0, QUAY), v((s * 33.4).max(s * 34.4), -148.0, 21.8));
        for i in 0..10 { let y = -246.0 + 10.6 * i as f32; small.boxr(lit, v(s * 33.3, y, 9.0), v(0.14, 5.0, 0.3), Quat::IDENTITY); b.boxr(white, v(s * 32.8, y + 5.0, 10.0), v(1.0, 0.8, 16.0), Quat::IDENTITY); b.cyl(gold, v(s * 22.3, y, QUAY), 0.24, 0.6, 9, true) }
        for i in 0..4 { let y = -240.0 + 19.0 * i as f32; let o = v(s * 31.0, y, QUAY); let k = 1.4 + 0.5 * hash(i, 2, 7630); b.boxr([Surface::Shutter, white, Surface::Awning][i as usize % 3], o + Vec3::Z * k / 2.0, v(k, k * 1.4, k), Quat::from_rotation_z(0.1 * i as f32)); small.boxr(lit, o + v(-s * k * 0.51, 0.0, k * 0.5), v(0.06, k * 0.5, 0.12), Quat::from_rotation_z(0.1 * i as f32)) }
        b.boxr(white, v(s * 27.0, -258.0, 11.0), v(11.0, 1.6, 20.0), Quat::from_rotation_z(s * 0.9));
    }
    // (and its works: pipes along the walls, a teal band, shelves of stores, a crane on rails over the water with a boat on its hook, a great
    // ring on the far wall with a compass in it, boats of their own tied up)
    for s in [-1.0f32, 1.0] {
        for (z, r, m) in [(12.6f32, 0.42f32, Surface::Terracotta), (13.7, 0.26, Surface::Shutter), (6.9, 0.16, dark)] { tube(b.mesh(m), &[v(s * 32.7, -249.0, z), v(s * 32.7, -149.5, z)], |_| r, 9); for i in 0..12 { let y = -246.0 + 8.4 * i as f32; lathe(small.mesh(white), Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), v(s * 32.7, y, z)), &[(r + 0.14, -0.25), (r + 0.14, 0.25)], 10, true) } }
        b.boxr(Surface::Shutter, v(s * 33.2, -200.0, 5.0), v(0.2, 98.0, 1.1), Quat::IDENTITY);
        for i in 0..3 {
            let o = v(s * 31.4, -216.0 + 24.0 * i as f32 + if s > 0.0 { 9.0 } else { 0.0 }, QUAY);
            for z in [0.1f32, 1.5, 2.9, 4.3] { b.boxr(white, o + Vec3::Z * z, v(2.4, 8.0, 0.16), Quat::IDENTITY) }
            for y in [-3.9f32, 0.0, 3.9] { b.boxr(white, o + v(0.0, y, 2.2), v(2.4, 0.16, 4.4), Quat::IDENTITY) }
            for k in 0..15 { let h = hash(k, i * 2 + (s > 0.0) as i32, 7670); if h < 0.15 { continue } let c = 0.6 + 0.5 * h; small.boxr([Surface::Shutter, Surface::Awning, white, gold, dark][(h * 97.0) as usize % 5], o + v(0.0, -3.2 + 1.6 * (k % 5) as f32, 0.18 + 1.4 * (k / 5) as f32 + c / 2.0), v(1.5, 1.2 * c, c), Quat::IDENTITY) }
        }
        b.boxr(dark, v(s * 21.0, -200.0, 17.4), v(0.9, 98.0, 0.9), Quat::IDENTITY);
        // their own boats: long, white, glass over the front, a line of light
        for y in [-196.0f32, -172.0] { let o = v(s * 18.2, y, 0.3); lump(b.mesh(white), o, v(1.9, 7.2, 1.3), Quat::IDENTITY, 14, |_| 1.0); lump(b.mesh(Surface::Glass), o + v(0.0, 1.4, 0.9), v(1.2, 3.0, 1.0), Quat::IDENTITY, 12, |_| 1.0); small.boxr(lit, o + v(-s * 1.86, 0.0, 0.3), v(0.12, 7.0, 0.14), Quat::IDENTITY); small.boxr(Surface::Shutter, o + v(0.0, -5.2, 1.3), v(0.14, 2.2, 1.6), Quat::from_rotation_x(0.3)) }
    }
    b.boxr(Surface::Awning, v(0.0, -188.0, 18.3), v(43.0, 2.2, 1.2), Quat::IDENTITY);
    b.boxr(white, v(-6.0, -188.0, 17.2), v(4.0, 3.6, 1.6), Quat::IDENTITY);
    for e in [-1.0f32, 1.0] { tube(small.mesh(dark), &[v(-6.0, -188.0, 16.6), v(-6.0, -188.0 + e * 2.6, 12.6)], |_| 0.07, 5) }
    lump(b.mesh(Surface::Shutter), v(-6.0, -188.0, 12.0), v(1.1, 4.2, 0.8), Quat::IDENTITY, 12, |_| 1.0);
    for (r, w, m) in [(6.6f32, 0.5f32, Surface::Terracotta), (5.2, 0.16, lit)] { let l: Vec<Vec3> = (0..=40).map(|i| { let a = i as f32 / 40.0 * TAU; v(a.cos() * r, -149.5, 11.5 + a.sin() * r) }).collect(); tube(small.mesh(m), &l, |_| w, 7) }
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; let r = if i % 2 == 0 { 4.9 } else { 3.1 }; tube(small.mesh(if i % 2 == 0 { gold } else { white }), &[v(0.0, -149.5, 11.5), v(a.cos() * r * 0.25, -149.6, 11.5 + a.sin() * r * 0.25), v(a.cos() * r, -149.5, 11.5 + a.sin() * r)], |t| 0.55 * (1.0 - t) + 0.02, 6) }
    b.boxa(Surface::PaleStone, v(-34.0, -149.0, -6.0), v(34.0, -146.0, 21.8));
    b.boxa(white, v(-34.4, -252.0, 21.4), v(34.4, -146.0, 22.2));
    for i in 0..7 { let y = -244.0 + 15.0 * i as f32; small.boxr(lit, v(0.0, y, 21.3), v(26.0, 0.8, 0.14), Quat::IDENTITY); b.boxr(dark, v(0.0, y + 7.0, 20.9), v(66.0, 0.7, 0.9), Quat::IDENTITY) }
    for s in [-1.0f32, 1.0] { for z in [7.0f32, 11.5, 16.0] { small.boxr(lit, v(s * 15.5, -149.3, z), v(12.0, 0.2, 0.4), Quat::IDENTITY) } }
    // what her engines drink, let go again over her side
    for s in [-1.0f32, 1.0] { for (y, wide) in [(112.0f32, 3.2f32), (-172.0, 2.4)] {
        let x = half(y);
        b.boxr(white, v(s * (x - 1.0), y, 25.4), v(7.0, wide * 2.0 + 1.4, 1.0), Quat::IDENTITY);
        for e in [-1.0f32, 1.0] { b.boxr(dark, v(s * (x + 0.4), y + e * (wide + 0.5), 26.3), v(5.0, 0.5, 1.2), Quat::IDENTITY) }
        let line: Vec<Vec3> = (0..=18).map(|i| { let t = i as f32 / 18.0; if t < 0.15 { v(s * (x - 2.5 + 5.0 * t / 0.15), y, 26.2) } else { let u = (t - 0.15) / 0.85; v(s * (x + 2.5 + 5.0 * u.sqrt()), y, 26.2 - 26.4 * u * u.sqrt()) } }).collect();
        crate::colossus::spill(&mut p, &line, Vec3::Y, wide, 7660 + (y + 300.0) as u32);
    } }
    // stalls of light along the main way, beds of flowers in white tubs, and machines that sweep and carry
    for s in [-1.0f32, 1.0] {
        for (i, y) in [-100.0f32, 84.0, 106.0].into_iter().enumerate() {
            let o = on(s * 20.0, y);
            lathe(b.mesh(white), Mat4::from_translation(o), &[(2.4, 0.0), (2.5, 1.0), (2.1, 1.05), (2.0, 0.1)], 18, false);
            for a in 0..5 { let a = a as f32 / 5.0 * TAU; tube(b.mesh(white), &[o + v(a.cos() * 2.3, a.sin() * 2.3, 1.0), o + v(a.cos() * 2.0, a.sin() * 2.0, 2.4), o + v(a.cos() * 0.6, a.sin() * 0.6, 3.7)], |_| 0.08, 6) }
            lathe(b.mesh([Surface::Awning, Surface::Shutter, Surface::Awning][i]), Mat4::from_translation(o + Vec3::Z * 2.7), &[(3.3, -0.3), (2.8, 0.25), (1.6, 0.8), (0.3, 1.1), (0.01, 1.3)], 20, true);
            lathe(small.mesh(lit), Mat4::from_translation(o + Vec3::Z * 2.42), &[(3.3, -0.05), (3.38, 0.0), (3.3, 0.05)], 24, true);
            for k in 0..8 { let a = k as f32 * 0.78; lump(small.mesh([gold, Surface::Awning, Surface::Leaf][k % 3]), o + v(a.cos() * 2.25, a.sin() * 2.25, 1.2), Vec3::splat(0.17), Quat::IDENTITY, 6, |_| 1.0) }
        }
        for i in 0..12 { let y = -214.0 + 37.0 * i as f32; if (y - 3.0).abs() < 40.0 || y > 130.0 { continue } let o = on(s * 10.5, y); b.boxr(white, o + Vec3::Z * 0.35, v(1.5, 5.0, 0.8), Quat::IDENTITY); small.boxr(lit, o + v(-s * 0.77, 0.0, 0.2), v(0.05, 4.6, 0.10), Quat::IDENTITY); for k in 0..7 { let h = hash(i, k, 7640 + s as i32 as u32); lump(small.mesh(if h < 0.55 { Surface::Leaf } else if h < 0.8 { Surface::Awning } else { gold }), o + v((h - 0.5) * 0.8, -2.0 + 0.66 * k as f32, 0.95), v(0.42, 0.42, 0.34 + 0.3 * h), Quat::IDENTITY, 6, |_| 1.0) } }
        for (x, y, a) in [(28.0f32, -84.0f32, 0.4f32), (16.0, 30.0, 2.0), (62.0, 62.0, 1.1), (24.0, -182.0, 2.6), (46.0, -36.0, 0.0)] {
            let (o, q) = (on(s * x, y), Quat::from_rotation_z(a * s));
            lathe(b.mesh(white), Mat4::from_translation(o), &[(0.50, 0.05), (0.56, 0.3), (0.44, 0.8), (0.30, 1.0), (0.01, 1.02)], 14, false);
            lump(b.mesh(white), o + Vec3::Z * 1.22, v(0.34, 0.34, 0.28), q, 8, |_| 1.0);
            small.boxr(lit, o + Vec3::Z * 1.25 + q * v(0.0, 0.30, 0.0), v(0.36, 0.12, 0.10), q);
            for e in [-1.0f32, 1.0] { tube(small.mesh(dark), &[o + q * v(e * 0.42, 0.0, 0.8), o + q * v(e * 0.60, 0.25, 0.6), o + q * v(e * 0.50, 0.55, 0.65)], |_| 0.05, 5) }
        }
    }
    stand(&mut p, b);
    p.add(small.finish(), Mat4::IDENTITY, false);
    (p, ground(), bloom)
}
