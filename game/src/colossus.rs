//! Old Boro: an elephant as big as an isle, with a town on his back, who walks round and round the West Sea. (Jacob, Jan 1, 2027: "make a
//! island that is a giant elephant with like people and houses on it", "That moves around, obviously".) He isn't in `ISLES`. Heave to near
//! him and he comes over, picks you up in his trunk and sets you down on his head; he goes on walking while you're up there, and carries you.
//! The model's from `blender/elephant.py`. Everything here is in his own space: metres, +y the way he's facing, the sea at 0.
//!
//! How anybody can walk about on something that's walking itself: physics only has still things solid. So what's solid of his town stands still
//! at the `STAGE`, where nobody can see it, and the captain's there too while the engine takes a step; the rest of the time they're put where
//! that is on him (`come_in`, and the end of `system`).

use crate::land::{fbm, hash, smooth};
use crate::place::Place;
use crate::play::{heading, Play};
use crate::ship::{Lies, Ship};
use crate::sky::{glow, hanging, lathe, lump, rope_bridge, stand, tube};
use crate::story::{Local, Who, LOCALS};
use crate::towns::{bunting, house, lamp, pole, seat, stall, well, Style};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use hearth_game::{Hidden, Model, Orbit, Walker};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_render::{Material, MeshData, Renderer};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How much higher he stands than he was modelled.
const RAISE: f32 = 28.0;
/// Which isle his people are put down as belonging to (the West Sea's first), and how high up somebody has to be to be his.
pub const ISLE: usize = crate::doom::DOOM;

const fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// His round of the West Sea: never within half a kilometre of a shore.
pub const WAY: [Vec2; 11] = [
    v2(-26000.0, 5600.0), v2(-30400.0, 5200.0), v2(-33200.0, 1400.0), v2(-35200.0, -3000.0), v2(-33200.0, -7000.0), v2(-28800.0, -6000.0), v2(-24400.0, -8200.0), v2(-23600.0, -7600.0), v2(-22600.0, -3200.0), v2(-24000.0, 1200.0), v2(-25800.0, 5400.0),
];
const FIRST: f32 = 1500.0;
/// How fast he goes, and how fast when he's coming for somebody.
const PACE: f32 = 8.0;
const HURRY: f32 = 18.0;
/// From how far off he'll see somebody who's stopped.
pub const SEES: f32 = 620.0;
/// Where what's solid of him stands.
pub const STAGE: Vec3 = Vec3::new(0.0, 0.0, 3000.0);

/// The middle of the town, and half its width and length.
const MID: Vec2 = v2(0.0, -27.0);
const HALF: Vec2 = v2(60.0, 88.0);
/// The look-out on his head: its middle, how wide it is, how high. And where the trunk puts you down on it.
pub const DECK: (Vec2, f32, f32) = (v2(0.0, 152.0), 12.0, 197.6);
pub const LANDING: Vec2 = v2(0.0, 159.0);
pub const BELL: Vec2 = v2(-7.2, 150.0);
/// Where his trunk starts, and where its end hangs.
const ROOT: Vec3 = Vec3::new(0.0, 197.0, 127.0);
const REST: Vec3 = Vec3::new(0.0, 264.0, 7.0);
/// The stair down from it, from the top of the town.
const STAIR: [Vec2; 4] = [v2(53.0, back(0.0, 53.0)), v2(78.0, 168.6), v2(112.0, 178.6), v2(141.0, 197.6)];

/// How high his back is.
pub const fn back(x: f32, y: f32) -> f32 {
    // (flatter towards his neck, where the road goes on)
    let (a, b) = (x / HALF.x, (y - MID.y) / HALF.y * if y > MID.y { 0.72 } else { 1.0 });
    let r = (a * a + b * b - 0.2) / 0.8;
    if r <= 0.0 { 161.0 } else { 161.0 - 9.0 * r * r }
}

/// Whether somebody lives on him.
pub fn rides(l: &Local) -> bool {
    l.isle == ISLE && l.z.is_some_and(|z| z > 140.0) && l.at[0].abs() < 90.0 && l.at[1].abs() < 180.0
}

pub fn long() -> f32 {
    (0..WAY.len()).map(|k| WAY[k].distance(WAY[(k + 1) % WAY.len()])).sum()
}

pub fn along(s: f32) -> Vec2 {
    let mut s = s.rem_euclid(long());
    for k in 0..WAY.len() {
        let (a, b) = (WAY[k], WAY[(k + 1) % WAY.len()]);
        let d = a.distance(b);
        if s <= d { return a.lerp(b, s / d) }
        s -= d;
    }
    WAY[0]
}

/// What he's doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    Walking,
    Standing,
    /// Going over to whoever's hove to.
    Coming,
    /// Picking them up, or putting them down: for how long, and from where.
    Lifting(f32, Vec3),
    Lowering(f32),
}

pub struct Boro {
    pub at: Vec2,
    pub yaw: f32,
    /// How far along his round he's got.
    pub s: f32,
    pub doing: Doing,
    pub seen: Option<Vec2>,
    /// Whether the captain's on him.
    pub up: bool,
    /// What's asked of him (by `play.rs`): 0 to be put down, 1 the bell.
    pub asked: Option<u8>,
    pub halted: bool,
    speed: f32,
    stride: f32,
    tip: Vec3,
    clock: f32,
    hove: f32,
    /// (he's not to pick up somebody he's only just put down)
    shy: f32,
    sighted: bool,
    /// Whether their ship's being looked after.
    tows: bool,
    /// Where the captain is at the stage, while they're there.
    staged: bool,
    /// Where they were there, and where that was put.
    stood: Option<(Vec3, Vec3)>,
    /// Whether the camera's following the marker.
    follows: bool,
    solid: std::sync::Arc<Vec<Solid>>,
    built: bool,
    marker: Entity,
    town: Vec<Entity>,
    /// Near and far: each part's own things, and which part.
    parts: [Vec<(Entity, usize)>; 2],
    foam: Vec<Entity>,
}

type Solid = (Vec<Vec3>, Vec<[u32; 3]>);

impl Boro {
    pub fn place(&self) -> Mat4 {
        Mat4::from_rotation_translation(Quat::from_rotation_z(self.yaw), self.at.extend(0.0))
    }
    /// A place on him, in the world; and the other way.
    pub fn out(&self, p: Vec3) -> Vec3 {
        self.place().transform_point3(p)
    }
    pub fn on(&self, p: Vec3) -> Vec3 {
        Quat::from_rotation_z(-self.yaw) * (p - self.at.extend(0.0))
    }
    /// What there is to do up there, and where.
    pub fn spots(&self) -> Vec<(Who, Vec3)> {
        if !self.up || !matches!(self.doing, Doing::Walking | Doing::Standing) { return Vec::new() }
        vec![(Who::Boro(0), self.out((LANDING + v2(0.0, 2.6)).extend(DECK.2))), (Who::Boro(1), self.out(BELL.extend(DECK.2)))]
    }
    /// Where each leg goes into the sea.
    fn feet(&self) -> [Vec2; 4] {
        [(-1.0f32, 84.0f32), (1.0, 84.0), (-1.0, -90.0), (1.0, -90.0)].map(|(s, y)| self.out(Vec3::new(s * 46.0, y, 0.0)).truncate())
    }
}

/// Whether there's one of his legs somewhere (for ships to go round).
pub fn leg(w: &World, p: Vec2) -> bool {
    w.resource::<Boro>().is_some_and(|b| b.at.distance(p) < 150.0 && b.feet().iter().any(|f| f.distance(p) < 27.0))
}

pub fn first() -> Mat4 {
    let (a, b) = (along(FIRST), along(FIRST + 150.0));
    Mat4::from_rotation_translation(Quat::from_rotation_z(heading(b - a)), a.extend(0.0))
}

/// Where somebody who lives on him starts, and which way they face; and where they are at the stage.
pub fn first_of(l: &Local) -> (Vec3, f32) {
    let m = first();
    (m.transform_point3(Vec2::from(l.at).extend(l.z.unwrap_or(0.0))), l.yaw + m.to_scale_rotation_translation().1.to_euler(glam::EulerRot::ZYX).0)
}
pub fn stage_of(l: &Local) -> Vec3 {
    STAGE + Vec2::from(l.at).extend(l.z.unwrap_or(0.0))
}

/// Where the captain is, whether or not they're at the stage just now.
pub fn captain(w: &World, c: Entity) -> Vec3 {
    if let Some(q) = crate::meridian::captain(w, c) { return q }
    let at = w.get::<Transform>(c).map_or(Vec3::ZERO, |t| t.translation);
    w.resource::<Boro>().filter(|b| b.staged).map_or(at, |b| b.out(at - STAGE))
}

pub fn ready(w: &mut World) {
    let (p, ground, _) = town();
    let mut p = p;
    p.stone(&ground);
    let solid = crate::place::lots(&p.solid_parts(), 2500);
    if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("Old Boro's town: {} thousand triangles, {} solid", p.triangles() / 1000, p.solids() / 1000) }
    let marker = w.spawn_named("Boro's rider", Transform::default());
    let (at, yaw) = (along(FIRST), heading(along(FIRST + 150.0) - along(FIRST)));
    w.insert_resource(Boro { at, yaw, s: FIRST, doing: Doing::Walking, seen: None, up: false, asked: None, halted: false, speed: 0.0, stride: 0.0, tip: REST, clock: 0.0, hove: 0.0, shy: 0.0, sighted: false, tows: false, staged: false, stood: None, follows: false, solid: std::sync::Arc::new(solid), built: false, marker, town: Vec::new(), parts: [Vec::new(), Vec::new()], foam: Vec::new() });
}

/// A new game: he could be anywhere on his round.
pub fn anywhere(w: &mut World) {
    let n = crate::weather::SEED.get().copied().unwrap_or(0);
    put(w, hash(n, 7, 890) * long());
}

/// Puts him somewhere else on his round, and everybody on him.
pub fn put(w: &mut World, s: f32) {
    let (Some(mut b), Some(mut p)) = (w.remove_resource::<Boro>(), w.remove_resource::<Play>()) else { return };
    let was = b.yaw;
    b.s = s.rem_euclid(long());
    // (that's what he's making for, a little ahead of him)
    (b.at, b.yaw) = (along(b.s - 174.0), heading(along(b.s) - along(b.s - 174.0)));
    (b.doing, b.tip, b.hove) = (Doing::Walking, REST, 0.0);
    carry(&b, &mut p, w, was);
    w.insert_resource(p);
    w.insert_resource(b);
}

/// The captain's been put somewhere in the world: on him, or not.
#[cfg(test)]
pub fn moved_to(w: &mut World, at: Vec3) {
    crate::meridian::moved_to(w, at);
    let (Some(mut b), Some(c)) = (w.remove_resource::<Boro>(), w.resource::<Play>().map(|p| p.captain)) else { return };
    let q = b.on(at);
    b.stood = None;
    (b.staged, b.up) = (false, q.z > 146.0 && q.truncate().length() < 200.0);
    if let Some(t) = w.get_mut::<Transform>(c) { t.translation = at }
    w.insert_resource(b);
}

/// For pictures: the captain somewhere on him (or in the sea by him), and his trunk so far through picking them up.
pub fn pose(w: &mut World, at: Vec3, lifting: Option<f32>) {
    let (Some(mut b), Some(c)) = (w.remove_resource::<Boro>(), w.resource::<Play>().map(|p| p.captain)) else { return };
    b.staged = false;
    b.stood = None;
    b.up = at.z > 140.0;
    b.shy = 900.0;
    b.doing = lifting.map_or(Doing::Walking, |t| Doing::Lifting(REACH + CARRY * t, Vec3::new(14.0, 284.0, 0.4)));
    if let Some(t) = w.get_mut::<Transform>(c) { t.translation = b.out(at) }
    w.insert_resource(b);
}

/// The captain, set down on the look-out.
pub fn land(w: &mut World, p: &mut Play) {
    let Some(b) = w.resource_mut::<Boro>() else { return };
    b.up = true;
    let (at, yaw) = (b.out(LANDING.extend(DECK.2 + 0.06)), b.yaw);
    p.go(w, at, yaw + PI);
    p.steady = 8;
}

/// He's moved (and was facing `was`), and his people with him. (From where each of them is on him, not from where they were: out here a
/// place in the sea's only good to two millimetres, and that adds up.)
fn carry(b: &Boro, p: &mut Play, w: &mut World, was: f32) {
    let (turn, a) = (Quat::from_rotation_z(b.yaw - was), b.yaw - was);
    for q in p.people.iter_mut() {
        let Who::Local(n) = q.who else { continue };
        let l = &LOCALS[n as usize];
        if !rides(l) { continue }
        q.at = b.out(Vec2::from(l.at).extend(l.z.unwrap_or(0.0)));
        q.yaw += a;
        q.home = b.yaw + l.yaw;
        if let Some(t) = w.get_mut::<Transform>(q.root) { t.translation = q.at; t.rotation = turn * t.rotation }
    }
}

/// First thing each frame: the captain back from the stage, where the engine's just walked them, to where that is on him.
pub fn come_in(w: &mut World) {
    let Some(mut b) = w.remove_resource::<Boro>() else { return };
    if b.staged {
        b.staged = false;
        if let Some(c) = w.resource::<Play>().map(|p| p.captain) {
            if let Some(t) = w.get_mut::<Transform>(c) { let q = t.translation - STAGE; t.translation = b.out(q); b.stood = Some((q, t.translation)) }
            if let Some(k) = w.get_mut::<Walker>(c) { k.wish = Quat::from_rotation_z(b.yaw) * k.wish }
        }
    }
    w.insert_resource(b);
}

fn hide(w: &mut World, e: Entity, gone: bool) {
    if w.has::<Hidden>(e) != gone {
        if gone { w.insert(e, Hidden) } else { w.remove::<Hidden>(e); }
    }
}

fn turned(from: f32, to: f32, most: f32) -> f32 {
    let d = (to - from + PI).rem_euclid(TAU) - PI;
    from + d.clamp(-most, most)
}

/// The way his trunk takes somebody, from the water (`from`) to his head (0 to 1).
fn lift(from: Vec3, t: f32) -> Vec3 {
    let k = [from, Vec3::new(from.x * 0.7, from.y.max(262.0) + 14.0, 96.0), Vec3::new(from.x * 0.2, 262.0, 212.0), Vec3::new(0.0, 196.0, 236.0), LANDING.extend(DECK.2 + 1.05)];
    let u = smooth(0.0, 1.0, t) * 4.0;
    let i = (u as usize).min(3);
    let (f, p) = (u - i as f32, |j: isize| k[j.clamp(0, 4) as usize]);
    let (a, b, c, d) = (p(i as isize - 1), k[i], k[i + 1], p(i as isize + 2));
    0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f)
}
/// How long each part of it takes: reaching out, carrying, letting go.
const REACH: f32 = 2.6;
const CARRY: f32 = 7.0;

/// Last thing each frame.
pub fn system(w: &mut World) {
    let dt = w.resource::<Time>().map_or(0.0, |t| t.delta).clamp(0.0, 0.1);
    let (Some(mut b), Some(mut p)) = (w.remove_resource::<Boro>(), w.remove_resource::<Play>()) else { return };
    let paused = p.paused;
    let dt = if paused { 0.0 } else { dt };
    b.clock += dt;
    b.shy = (b.shy - dt).max(0.0);
    let me = w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation);
    // (to a hair, if it's only the engine that's walked them)
    let here = b.stood.take().map_or_else(|| b.on(me), |(q, at)| q + Quat::from_rotation_z(-b.yaw) * (me - at));
    let was = b.yaw;
    let off = b.at.distance(me.truncate());
    let sailing = w.resource::<Ship>().is_some_and(|s| s.helm.is_some());
    let aboard = w.resource::<Ship>().is_some_and(|s| s.aboard(me));
    let busy = p.riding.is_some() || p.story.talking() || p.yard.is_some() || p.ferry || p.choosing.is_some() || p.starting.is_some();

    // what's solid of him, the first time he's met
    if !b.built && off < 1600.0 {
        b.built = true;
        for (vertices, triangles) in b.solid.iter().cloned() {
            let e = w.spawn_named("Old Boro's town, solid", Transform::at(STAGE));
            w.insert(e, Body::Fixed);
            w.insert(e, Shape::new(ShapeKind::Mesh { vertices, triangles }));
        }
        carry(&b, &mut p, w, was);
        if b.up { p.steady = p.steady.max(4) }
    }
    // over the edge: it's a long way down, and only water
    if b.up && (here.z < 146.0 || here.truncate().length() > 260.0) && !matches!(b.doing, Doing::Lowering(_)) { b.up = false; b.shy = 20.0; b.tows = false }

    // sighted
    if off < 1300.0 {
        if !b.sighted && !b.up { p.story.news = Some((if p.story.has("boro_up") { "Old Boro, out for his walk" } else { "That isn't an island. It's got LEGS" }.into(), 0.0)) }
        b.sighted = true;
        b.seen = Some(b.at);
    } else if off > 1900.0 { b.sighted = false }

    // somebody hove to, or swimming, where he can see them
    let moving = w.resource::<Ship>().and_then(|s| s.helm.as_ref().map(|h| h.speed.abs())).unwrap_or(0.0);
    let waits = !b.up && b.shy <= 0.0 && off < SEES && me.z < 20.0 && !busy && p.riding.is_none() && (sailing && moving < 2.2 || aboard && !sailing || p.swimming);
    b.hove = if waits { b.hove + dt } else { (b.hove - dt * 2.0).max(0.0) };
    match b.doing {
        Doing::Walking | Doing::Standing => {
            if b.hove > 2.5 {
                b.doing = Doing::Coming;
                p.story.news = Some(("He's seen you. Stay where you are, he's coming over".into(), 0.0));
            } else { b.doing = if b.halted { Doing::Standing } else { Doing::Walking } }
        }
        Doing::Coming => if b.hove <= 0.0 { b.doing = Doing::Walking },
        _ => {}
    }
    match b.asked.take() {
        Some(1) if b.up => {
            b.halted = !b.halted;
            p.story.news = Some((if b.halted { "The bell rings once. Old Boro stops, and thinks about it" } else { "The bell rings twice. Off he goes" }.into(), 0.0));
        }
        Some(0) if b.up && matches!(b.doing, Doing::Walking | Doing::Standing) => b.doing = Doing::Lowering(0.0),
        _ => {}
    }

    // where he goes
    let mut want = 0.0;
    match b.doing {
        Doing::Walking => {
            // (the place on his round he's making for's always a little ahead of him)
            let mut n = 0;
            while along(b.s).distance(b.at) < 170.0 && n < 60 { b.s = (b.s + 8.0).rem_euclid(long()); n += 1 }
            b.yaw = turned(b.yaw, heading(along(b.s) - b.at), 0.075 * dt);
            want = PACE;
        }
        Doing::Coming => {
            // straight at them, till they're in front of his trunk
            let to = heading(me.truncate() - b.at);
            let wide = ((to - b.yaw + PI).rem_euclid(TAU) - PI).abs();
            b.yaw = turned(b.yaw, to, 0.20 * dt);
            want = if wide > 0.5 { 0.0 } else if off > 296.0 { HURRY.min((off - 284.0) * 0.5) } else if off < 246.0 { -7.0 } else { 0.0 };
            if (246.0..300.0).contains(&off) && wide < 0.10 {
                b.doing = Doing::Lifting(0.0, here);
                b.speed = 0.0;
                want = 0.0;
                b.tows = w.resource::<Ship>().is_some_and(|s| s.owned && (sailing || matches!(s.lies, Lies::Sea { at, .. } if at.distance(b.at) < SEES)));
                if sailing { crate::sail::leave(&mut p, w, None) }
                p.dark = 0.0;
                (p.map, p.ferry, p.journal) = (0, false, false);
                p.story.news = Some(("Hold on to your hat!".into(), 0.0));
            }
        }
        _ => {}
    }
    b.speed += (want - b.speed).clamp(-5.0 * dt, 5.0 * dt);
    b.at += Vec2::from_angle(b.yaw + FRAC_PI_2) * b.speed * dt;
    b.stride += b.speed * dt / 96.0 * TAU;

    // his trunk, and whoever's in it
    let sway = REST + Vec3::new(9.0 * (b.clock * 0.43).sin(), 6.0 * (b.clock * 0.31).cos(), 4.0 * (b.clock * 0.53).sin() + 4.0);
    let mut goes = sway;
    let mut held: Option<Vec3> = None;
    match b.doing {
        Doing::Lifting(t, from) => {
            let t = t + dt;
            b.doing = Doing::Lifting(t, from);
            if t < REACH {
                goes = from;
                b.tip = b.tip.lerp(from, smooth(0.2, REACH, t).powi(2).min(1.0));
                held = Some(from);
            } else {
                let u = ((t - REACH) / CARRY).min(1.0);
                b.tip = lift(from, u);
                goes = b.tip;
                held = Some(b.tip);
                if u >= 1.0 {
                    b.doing = if b.halted { Doing::Standing } else { Doing::Walking };
                    b.up = true;
                    if !p.story.has("boro_up") { p.story.note("walks"); p.story.note("boro_up") }
                    p.story.news = Some(("Old Boro's head. Mind the step".into(), 0.0));
                    p.lifted = false;
                }
            }
        }
        Doing::Lowering(t) => {
            let t = t + dt;
            b.doing = Doing::Lowering(t);
            let (top, water) = (LANDING.extend(DECK.2 + 1.05), Vec3::new(0.0, 292.0, 0.2));
            if t < dt * 1.5 && b.tows {
                // (her ship's been kept by him: she's brought round to where they'll be put down)
                let (at, yaw) = (b.out(water).truncate(), b.yaw - FRAC_PI_2);
                if let Some(s) = w.resource_mut::<Ship>() { s.lies = Lies::Sea { at, yaw } }
            }
            if t < REACH {
                goes = top;
                let k = smooth(0.0, 1.0, t / REACH);
                b.tip = lift(REST, k);
                held = Some(here);
            } else {
                let u = ((t - REACH) / CARRY).min(1.0);
                b.up = false;
                b.tip = lift(water, 1.0 - u);
                goes = b.tip;
                held = Some(b.tip);
                if u >= 1.0 {
                    (b.doing, b.shy, b.hove) = (Doing::Walking, 90.0, 0.0);
                    p.lifted = false;
                    let her = b.tows && w.resource::<Ship>().is_some_and(|s| s.owned);
                    b.tows = false;
                    held = None;
                    b.halted = false;
                    if her {
                        crate::sail::take(&mut p, w);
                        p.story.news = Some(("Down you go, and there's your ship".into(), 0.0));
                    } else {
                        // (nobody's left in the water with no ship: he's put them down by the nearest pier)
                        let n = (0..crate::isles::ISLES.len()).filter(|n| crate::isles::sea_of(crate::isles::ISLES[*n].at()) == 2).min_by(|x, y| crate::isles::ISLES[*x].at().distance(b.at).total_cmp(&crate::isles::ISLES[*y].at().distance(b.at))).unwrap_or(ISLE);
                        let (dock, yaw) = p.docks[n];
                        p.go(w, dock, yaw);
                        p.isle = n;
                        p.story.news = Some((format!("He wades over and puts you down at {}", crate::isles::ISLES[n].name), 0.0));
                    }
                }
            }
        }
        _ => {
            let d = goes - b.tip;
            b.tip += d * (1.0 - (-dt * 1.1).exp());
        }
    }
    let _ = goes;

    // everybody on him goes with him
    carry(&b, &mut p, w, was);
    let old = me;
    let now = if let Some(h) = held { Some(b.out(h)) } else if b.up { Some(b.out(here)) } else { None };
    if let Some(now) = now {
        if let Some(t) = w.get_mut::<Transform>(p.captain) { t.translation = now }
        if let Some(t) = w.get_mut::<Transform>(p.figure) { t.translation += now - old }
        if held.is_some() {
            if let Some(k) = w.get_mut::<Walker>(p.captain) { (k.wish, k.gravity, k.fall, k.jump) = (Vec3::ZERO, 0.0, 0.0, false) }
            (p.steady, p.lifted, p.swimming, p.diving) = (4, true, false, false);
            (p.stamina, p.breath) = (100.0, 100.0);
        }
        // (the camera followed where they were before he moved)
        let from = if b.follows { w.get::<Transform>(b.marker).map_or(old, |t| t.translation) } else { old };
        if let Some(t) = w.get_mut::<Transform>(p.camera) { t.translation += now - from }
        if b.up && held.is_none() { look_round(&b, w, &p, now) }
    }
    let after = w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation);
    if let Some(t) = w.get_mut::<Transform>(b.marker) { t.translation = after }
    // (and not while they're the Meridian's guest)
    let follows = if b.up { "Boro's rider" } else { "Captain" };
    b.follows = b.up;
    if let Some(o) = w.get_mut::<Orbit>(p.camera) { if o.target != follows && (b.up || o.target == "Boro's rider") { o.target = follows.into() } }
    // off to the stage, for the engine to walk them about there
    if b.up && b.built && !matches!(b.doing, Doing::Lowering(_)) {
        b.staged = true;
        let there = STAGE + held.unwrap_or(here);
        if let Some(t) = w.get_mut::<Transform>(p.captain) { t.translation = there }
        if let Some(k) = w.get_mut::<Walker>(p.captain) { k.wish = Quat::from_rotation_z(-b.yaw) * k.wish }
    }
    show(&b, w, me.truncate());
    w.insert_resource(p);
    w.insert_resource(b);
}

/// The camera kept out of his houses: physics only knows of them at the stage.
fn look_round(b: &Boro, w: &mut World, p: &Play, now: Vec3) {
    let Some(cam) = w.get::<Transform>(p.camera).map(|t| t.translation) else { return };
    let (from, to) = (STAGE + b.on(now) + Vec3::Z * 0.6, STAGE + b.on(cam));
    let (d, long) = ((to - from).normalize_or(Vec3::Y), to.distance(from));
    let solid = !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER);
    let hit = w.resource::<hearth_physics::Physics>().and_then(|k| k.ray_hit(from, d, long + 0.3, &[p.captain], solid)).map(|h| h.distance);
    if let (Some(h), Some(t)) = (hit, w.get_mut::<Transform>(p.camera)) { t.translation = b.out(from + d * (h - 0.3).max(0.4) - STAGE) }
}

/// Each part of him, where it is just now.
fn show(b: &Boro, w: &mut World, eye: Vec2) {
    let off = b.at.distance(eye);
    let far = off > if crate::low() { 4200.0 } else { 8000.0 };
    let all = b.place();
    for &e in &b.town {
        hide(w, e, far);
        if let Some(t) = w.get_mut::<Transform>(e) { (t.translation, t.rotation) = (b.at.extend(0.0), Quat::from_rotation_z(b.yaw)) }
    }
    let fine = usize::from(crate::low() || off > 900.0);
    let size = Mat4::from_scale(Vec3::splat(100.0));
    let fix = Mat4::from_quat(hearth_assets::ModelFile::UP_FIX);
    let up = Mat4::from_translation(Vec3::Z * RAISE);
    let go = (b.speed / PACE).clamp(-1.0, 1.3);
    let swing = |k: f32| 0.17 * go * (b.stride + k * TAU).sin();
    let ear = 0.16 * (b.clock * 0.7).sin() + 0.10 * (b.clock * 1.9).sin() * (b.clock * 0.23).sin().max(0.0);
    let at = |x: f32, y: f32, z: f32| Mat4::from_translation(Vec3::new(x, y, z) * 100.0);
    let flip = |s: f32| Mat4::from_scale(Vec3::new(s, 1.0, 1.0));
    // the trunk: a curve from his face to wherever its end is
    let t = b.tip;
    let high = smooth(60.0, 190.0, t.z);
    let bow = [ROOT, ROOT + Vec3::new(0.0, 34.0 + 30.0 * high, -40.0 + 120.0 * high), t + Vec3::new(0.0, -26.0 + 70.0 * high, 42.0 + 14.0 * high), t];
    let line = |u: f32| { let v = 1.0 - u; bow[0] * v * v * v + bow[1] * 3.0 * v * v * u + bow[2] * 3.0 * v * u * u + bow[3] * u * u * u };
    let ring = |i: usize| {
        let (a, c) = (line(i as f32 / RINGS as f32), line((i + 1) as f32 / RINGS as f32));
        let u = i as f32 / RINGS as f32;
        let r = 19.0 * (1.0 - u) + 5.6 * u;
        let d = c - a;
        // (kept from twisting: its top's always the side away from his chest)
        let z = d.normalize_or(Vec3::NEG_Z);
        let y = (Vec3::Y * z.z.abs().max(0.2) + Vec3::Z * z.y).reject_from(z).normalize_or(Vec3::Y);
        Mat4::from_cols((y.cross(z) * r).extend(0.0), (y * r).extend(0.0), (z * if i + 1 == RINGS { r * 1.2 } else { d.length() }).extend(0.0), a.extend(1.0))
    };
    let pose = |k: usize| -> Mat4 {
        match k {
            0 => all * up * size,
            1 | 2 => { let s = k as f32 * 2.0 - 3.0; all * up * at(0.46 * s, 0.84, 0.70) * Mat4::from_rotation_x(swing(if s < 0.0 { 0.25 } else { 0.75 })) * size }
            3 | 4 => { let s = k as f32 * 2.0 - 7.0; all * up * at(0.46 * s, -0.90, 0.70) * Mat4::from_rotation_x(swing(if s < 0.0 { 0.0 } else { 0.5 })) * size }
            5 | 6 => { let s = k as f32 * 2.0 - 11.0; all * up * at(0.345 * s, 1.60, 1.24) * flip(s) * Mat4::from_rotation_z(-0.10 - ear) * size }
            7 => all * up * at(0.0, -1.36, 1.02) * Mat4::from_rotation_y(0.16 * (b.clock * 0.8).sin()) * Mat4::from_rotation_x(-0.06 + 0.05 * (b.clock * 0.5).cos()) * size,
            k => all * ring(k - 8),
        }
    };
    for (lod, list) in b.parts.iter().enumerate() {
        let seen = !far && lod == fine;
        for &(e, k) in list {
            hide(w, e, !seen);
            if !seen { continue }
            let (scale, rotation, translation) = (pose(k) * fix).to_scale_rotation_translation();
            if let Some(t) = w.get_mut::<Transform>(e) { *t = Transform { translation, rotation, scale } }
        }
    }
    // white water where his legs go in
    for (i, &e) in b.foam.iter().enumerate() {
        let on = off < 2200.0;
        hide(w, e, !on);
        if !on { continue }
        let (s, y, k) = [(-1.0f32, 84.0f32, 0.25f32), (1.0, 84.0, 0.75), (-1.0, -90.0, 0.0), (1.0, -90.0, 0.5)][i];
        let a = swing(k);
        let q = b.out(Vec3::new(46.0 * s, y + 98.0 * a.sin(), 0.0));
        let fuss = 1.0 + 0.10 * (b.clock * 1.7 + i as f32).sin() + 0.16 * go.abs();
        if let Some(t) = w.get_mut::<Transform>(e) { *t = Transform { translation: q.with_z(-0.3 + 0.2 * (b.clock * 2.1 + i as f32).sin()), rotation: Quat::from_rotation_z(b.clock * 0.12 + i as f32), scale: Vec3::new(fuss, fuss, 0.6 + 0.5 * go.abs()) } }
    }
}

const RINGS: usize = 30;

pub fn dress(w: &mut World, r: &mut Renderer) -> Result<(), String> {
    let low = crate::low();
    let (place, ground, bloom) = town();
    let mut town = crate::place::hang(w, r, &place, crate::isles::Kind::Arena)?;
    // his back: moss and turf, trodden paths, flags in the square, and his own hide at the edges
    let n = if low { 512usize } else { 1024 };
    let picture: Vec<u8> = (0..n * n).flat_map(|i| {
        let p = MID + v2((i % n) as f32 / n as f32 * 2.4 - 1.2, (i / n) as f32 / n as f32 * 2.4 - 1.2) * HALF;
        let v = Vec3::new;
        let (broad, fine, grain) = (fbm(p / 13.0, 6000), fbm(p / 2.6, 6001), hash(i as i32, 1, 6002));
        let mut c = v(0.25, 0.37, 0.12).lerp(v(0.56, 0.62, 0.26), smooth(0.25, 0.75, 0.6 * broad + 0.4 * fine)) * (0.86 + 0.22 * grain);
        let near = trodden(p) + (fine - 0.5) * 2.4;
        c = c.lerp(v(0.56, 0.42, 0.28).lerp(v(0.68, 0.54, 0.38), fine) * (0.88 + 0.16 * grain), smooth(2.9, 1.5, near));
        let q = p - SQUARE;
        let i = (q / 1.5).floor();
        let e = (q / 1.5 - i - 0.5).abs().max_element();
        let flag = v(0.66, 0.56, 0.46) * (0.80 + 0.26 * hash(i.x as i32, i.y as i32, 6003)) * (1.0 - 0.34 * smooth(0.42, 0.49, e));
        c = c.lerp(flag, smooth(0.6, -0.6, q.length() - 14.0 + (fine - 0.5) * 2.0));
        let edge = ((p - MID) / HALF).length() + (broad - 0.5) * 0.10;
        c = c.lerp(v(0.52, 0.44, 0.39) * (0.84 + 0.24 * fine), smooth(0.92, 1.03, edge));
        [(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]
    }).collect();
    let picture = r.add_texture(&picture, n as u32, n as u32)?;
    for (m, material) in [(ground, Material { color: if low { [0.72, 0.74, 0.70, 1.0] } else { [0.62, 0.66, 0.60, 1.0] }, texture: Some(picture), roughness: 1.0, double_sided: true, ..Material::default() }), (bloom, Material { color: [0.92, 0.46, 0.30, 1.0], roughness: 1.0, double_sided: true, ..Material::default() })] {
        let e = w.spawn_named("Old Boro's back", Transform::default());
        w.insert(e, Model { mesh: r.add_mesh(&m)?, material });
        town.push(e);
    }
    let (up, notes) = hearth_game::models::upload(r, hearth_assets::load(&crate::body::data(if low { "elephant_low.glb" } else { "elephant.glb" }))?);
    for n in notes { eprintln!("elephant: {n}") }
    let parts = up.parts_with_nodes();
    let mut lists = [Vec::new(), Vec::new()];
    for (lod, how) in ["near", "far"].into_iter().enumerate() {
        if low && lod == 0 { continue }
        for k in 0..8 + RINGS {
            let name = match k { 0 => "body", 1 | 2 => "fore", 3 | 4 => "hind", 5 | 6 => "ear", 7 => "tail", k if k + 1 == 8 + RINGS => "snout", _ => "trunk" };
            let mut any = false;
            for (m, ..) in parts.iter().filter(|(.., n)| up.file.nodes[*n].name == format!("{name}_{how}")) {
                any = true;
                let c = m.material.color;
                // (a laptop's plainer light is brighter)
                let g = |x: f32| if low { x.powf(1.25) * 0.72 } else { x };
                let e = w.spawn_named("Old Boro", Transform::default());
                w.insert(e, Model { mesh: m.mesh, material: Material { color: { let k = if k == 5 || k == 6 { 1.5 } else { 1.0 }; [g(c[0]) * k, g(c[1]) * k, g(c[2]) * k, 1.0] }, double_sided: true, ..m.material } });
                lists[lod].push((e, k));
            }
            if !any { return Err(format!("elephant.glb has no {name}_{how}")) }
        }
    }
    let mut ring = Builder::new();
    for k in 0..if low { 34 } else { 90 } {
        let (a, u) = (k as f32 * 2.4, hash(k, 1, 6010));
        let s = 1.6 + 2.8 * hash(k, 2, 6010);
        lump(ring.mesh(Surface::Snow), Vec3::new(a.cos(), a.sin(), 0.0) * (19.0 + 9.0 * u * u), Vec3::new(s * 1.3, s, s * 0.45), Quat::from_rotation_z(a), 7, |_| 1.0);
    }
    let ring = r.add_mesh(&ring.finish().parts.remove(0).1)?;
    let white = Material { color: [0.94, 0.98, 1.0, 1.0], roughness: 0.7, no_shadow: true, emissive: [0.10, 0.12, 0.13], ..Material::default() };
    let foam = (0..4).map(|_| { let e = w.spawn_named("White water", Transform::default()); w.insert(e, Model { mesh: ring, material: white }); e }).collect();
    if let Some(b) = w.resource_mut::<Boro>() { (b.town, b.parts, b.foam) = (town, lists, foam) }
    if let Some(b) = w.remove_resource::<Boro>() { show(&b, w, b.at); w.insert_resource(b) }
    Ok(())
}

// ---- His town ----

/// The square, and the town's ways: up the middle of his back, and across it twice.
const SQUARE: Vec2 = v2(0.0, -24.0);
const WAYS: [(Vec2, Vec2); 4] = [(v2(0.0, -96.0), v2(0.0, 56.0)), (v2(-44.0, -24.0), v2(44.0, -24.0)), (v2(-36.0, 18.0), v2(36.0, 18.0)), (v2(-34.0, -64.0), v2(34.0, -64.0))];

fn trodden(p: Vec2) -> f32 {
    WAYS.iter().map(|(a, b)| { let d = *b - *a; p.distance(*a + d * ((p - *a).dot(d) / d.length_squared()).clamp(0.0, 1.0)) }).fold(f32::MAX, f32::min)
}

/// The top of his back, a little over his hide, and down into it at the edges.
fn ground() -> MeshData {
    let mut m = MeshData::default();
    let (rows, n) = if crate::low() { (16usize, 56usize) } else { (26, 110) };
    crate::far::sheet(&mut m, rows, n + 1, false, |i, j| {
        let (t, a) = (1.16 * (1.0 - i as f32 / (rows - 1) as f32), j as f32 / n as f32 * TAU);
        let p = MID + v2(a.cos(), a.sin()) * HALF * t;
        let bumps = 0.30 * (fbm(p / 7.0, 6020) - 0.5) * smooth(1.6, 4.0, trodden(p)) * smooth(14.0, 20.0, p.distance(SQUARE));
        p.extend(back(p.x, p.y) + bumps - 15.0 * smooth(1.0, 1.16, t).powf(1.3))
    });
    for q in &mut m.vertices { q.uv = [((q.pos[0] - MID.x) / HALF.x + 1.2) / 2.4, ((q.pos[1] - MID.y) / HALF.y + 1.2) / 2.4] }
    m
}

/// All of it: what's built, the ground it's on, and the blossom on its trees.
pub fn town() -> (Place, MeshData, MeshData) {
    let mut p = Place::default();
    let mut bloom = MeshData::default();
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let v = Vec3::new;
    let on = |x: f32, y: f32| v(x, y, back(x, y));
    let (red, gold) = (Surface::Snow, Surface::Gold);
    let facing = |x: f32, y: f32, to: Vec2| Mat4::from_rotation_translation(Quat::from_rotation_z(heading(to - v2(x, y)) + PI), on(x, y) + Vec3::Z * 0.1);

    // houses: along the middle way, along those across, and a few with the view
    let homes: [(f32, f32, f32, f32, f32, f32); 20] = [
        (-11.5, 36.0, 7.4, 6.6, 0.0, 36.0), (11.5, 38.0, 7.0, 6.6, 0.0, 38.0), (-21.0, 28.5, 7.4, 6.4, -21.0, 18.0), (24.0, 28.5, 8.0, 6.6, 24.0, 18.0), (-34.0, 8.0, 7.2, 6.4, -30.0, 18.0), (22.0, 7.0, 7.6, 6.6, 22.0, 18.0), (36.5, 7.0, 7.0, 6.2, 34.0, 18.0), (-13.5, 5.5, 7.4, 6.6, 0.0, 5.5),
        (-30.0, -12.5, 8.0, 6.8, -30.0, -24.0), (29.0, -12.5, 7.6, 6.8, 29.0, -24.0), (-28.0, -36.0, 7.4, 6.8, -28.0, -24.0), (30.0, -36.5, 8.2, 7.0, 30.0, -24.0), (-43.5, -38.0, 7.0, 6.4, -40.0, -24.0), (44.5, -12.0, 7.0, 6.2, 42.0, -24.0),
        (-12.5, -50.0, 7.4, 6.8, 0.0, -50.0), (12.5, -52.0, 7.8, 6.8, 0.0, -52.0), (-25.0, -75.0, 7.6, 6.6, -25.0, -64.0), (22.0, -75.5, 7.6, 6.6, 22.0, -64.0), (-10.5, -86.0, 7.0, 6.2, 0.0, -86.0), (11.0, -89.0, 7.0, 6.2, 0.0, -89.0),
    ];
    for (i, (x, y, w, d, tx, ty)) in homes.into_iter().enumerate() {
        let at = facing(x, y, v2(tx, ty));
        // (a footing, for where his back falls away)
        b.boxr(Surface::Stone, on(x, y) - Vec3::Z * 0.9, v(w + 0.7, d + 0.7, 2.1), at.to_scale_rotation_translation().1);
        house(&mut b, at, w, d, 6100 + i as u32 * 17, Style { wall: [Surface::Plaster, Surface::Timber, Surface::Plaster][i % 3], roof: [Surface::Thatch, Surface::Slate, red][(i * 2 + i / 5) % 3], framed: i % 3 != 1 });
        if i % 2 == 0 { glow(&mut small, at.transform_point3(v(w * 0.30, -d / 2.0 - 0.9, 2.4)), v(0.24, 0.24, 0.34)) }
    }

    // the square: a great old tree in blossom with a bench about it, the well, stalls, strings of flags
    let c = on(SQUARE.x, SQUARE.y);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(3.6, -0.5), (3.6, 0.55), (3.0, 0.62), (2.9, 0.40), (0.001, 0.40)], 20, false);
    crate::drift::tree(&mut b, &mut bloom, c + Vec3::Z * 0.3, 15.0, 2);
    well(&mut b, on(8.6, -32.0), red);
    for (i, (x, y)) in [(-9.5f32, -16.5f32), (9.5, -15.5), (-9.5, -32.0)].into_iter().enumerate() { stall(&mut b, facing(x, y, SQUARE), i + 1, [red, Surface::Awning, Surface::Shutter][i]) }
    let posts: Vec<Vec3> = (0..8).map(|i| { let a = i as f32 / 8.0 * TAU + 0.39; pole(&mut b, on(SQUARE.x + 14.6 * a.cos(), SQUARE.y + 14.6 * a.sin()), 6.6) }).collect();
    for i in 0..8 { bunting(&mut small, posts[i], posts[(i + 1) % 8], &[red, gold, Surface::Awning, Surface::Shutter, Surface::Leaf]) }
    for (x, y, a) in [(-5.4f32, -24.0f32, FRAC_PI_2), (5.4, -24.0, -FRAC_PI_2), (0.0, -18.4, 0.0)] { seat(&mut b, on(x, y), a) }
    for (x, y) in [(3.4f32, 50.0f32), (-3.4, 26.0), (3.4, 10.0), (-3.4, -4.0), (3.4, -44.0), (-3.4, -58.0), (3.4, -74.0), (-3.4, -93.0), (-38.0, -20.8), (38.0, -27.2), (30.0, 21.0), (-29.0, 15.0)] { lamp(&mut b, on(x, y), 2.9) }

    // gardens in beds, a mill, trees
    for (x, y, w, d) in [(40.0f32, -50.0f32, 12.0f32, 9.0f32), (-40.0, -56.0, 11.0, 8.0), (-46.0, -6.0, 8.0, 11.0), (-22.0, 43.0, 9.0, 5.0)] {
        let o = on(x, y);
        for i in 0..(d / 1.5) as i32 { let yy = y - d / 2.0 + 0.8 + 1.5 * i as f32; b.boxr(Surface::Door, v(x, yy, o.z - 0.05), v(w, 0.8, 0.5), Quat::IDENTITY); for j in 0..(w / 0.9) as i32 { let q = v(x - w / 2.0 + 0.5 + 0.9 * j as f32, yy, o.z + 0.34); let s = 0.26 + 0.14 * hash(i, j, 6130); lump(small.mesh(Surface::Leaf), q, v(s, s, s * 1.1), Quat::IDENTITY, 6, |_| 1.0); if (i + j) % 3 == 0 { lump(small.mesh([red, gold][i as usize % 2]), q + Vec3::Z * s, Vec3::splat(0.12), Quat::IDENTITY, 5, |_| 1.0) } } }
    }
    for (i, (x, y, h)) in [(-20.0f32, -4.0f32, 9.0f32), (16.5, -2.0, 8.0), (41.0, 20.0, 8.5), (-43.0, 20.0, 9.5), (20.0, 42.0, 7.5), (50.0, -30.0, 9.0), (-52.0, -24.0, 8.5), (32.0, -88.0, 8.5), (-34.0, -86.0, 8.0), (-1.0, -103.0, 9.5), (38.0, -66.0, 7.5), (-38.0, -70.0, 7.0), (-15.5, -66.5 + 3.0, 7.0)].into_iter().enumerate() { if trodden(v2(x, y)) > 3.0 { crate::drift::tree(&mut b, &mut bloom, on(x, y) - Vec3::Z * 0.2, h, i as i32 + 3) } }
    p.add(hearth_game::landmarks::windmill(5), Mat4::from_rotation_translation(Quat::from_rotation_z(2.3), on(49.0, -4.0) - Vec3::Z * 0.3) * Mat4::from_scale(Vec3::splat(0.8)), true);

    // a rail all round the edge
    let n = 84;
    let rim = |i: usize, z: f32| { let a = i as f32 / n as f32 * TAU; let q = MID + v2(a.cos(), a.sin()) * HALF * 0.985; on(q.x, q.y) + Vec3::Z * z };
    for i in 0..n {
        let (a, c) = (rim(i, 0.0), rim(i + 1, 0.0));
        if a.x.abs() < 3.6 && a.y > 0.0 || c.x.abs() < 3.6 && c.y > 0.0 { continue }
        b.boxr(Surface::Timber, a + Vec3::Z * 0.45, v(0.2, 0.2, 1.5), Quat::IDENTITY);
        for z in [0.55f32, 1.05] { let (m, d) = ((a + c) / 2.0 + Vec3::Z * z, c - a); b.boxr(Surface::Timber, m, v(d.length() + 0.05, 0.10, 0.12), Quat::from_rotation_arc(Vec3::X, d.normalize())) }
        if i % 6 == 0 { glow(&mut small, a + Vec3::Z * 1.45, v(0.26, 0.26, 0.34)) }
    }

    // the stair up his neck, railed, with a landing at each turn
    for (k, s) in STAIR.windows(2).enumerate() {
        let (a, c) = (s[0], s[1]);
        let m = ((c.y - a.y) / 0.34).ceil() as i32;
        for i in 0..m {
            let (u0, u1) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
            let (y0, y1, z) = (a.x + (c.x - a.x) * u0, a.x + (c.x - a.x) * u1, a.y + (c.y - a.y) * u1);
            b.boxa(if i % 9 == 0 { Surface::Timber } else { Surface::Door }, v(-1.9, y0 - 0.06, z - 0.42), v(1.9, y1 + 0.04, z));
        }
        for e in [-1.0f32, 1.0] {
            let (f, t) = (v(e * 2.0, a.x, a.y), v(e * 2.0, c.x, c.y));
            let d = t - f;
            b.boxr(Surface::Timber, (f + t) / 2.0 - Vec3::Z * 0.55, v(d.length() + 0.4, 0.26, 0.8), Quat::from_rotation_arc(Vec3::X, d.normalize()));
            b.boxr(if k % 2 == 0 { red } else { Surface::Awning }, (f + t) / 2.0 + Vec3::Z * 1.1, v(d.length(), 0.09, 0.14), Quat::from_rotation_arc(Vec3::X, d.normalize()));
            let posts = (d.length() / 3.0) as i32;
            for i in 0..=posts { let q = f.lerp(t, i as f32 / posts as f32); b.boxr(Surface::Timber, q + Vec3::Z * 0.4, v(0.16, 0.16, 1.5), Quat::IDENTITY); b.boxr(Surface::Timber, q - Vec3::Z * 3.0, v(0.34, 0.34, 6.0), Quat::IDENTITY); if i % 4 == 2 { glow(&mut small, q + Vec3::Z * 1.3, v(0.24, 0.24, 0.32)) } }
        }
    }

    // the look-out on his head: a round of boards with a rail, a gilt-domed howdah at the back of it, the bell
    let (m, r, z) = DECK;
    let c = m.extend(z);
    lathe(b.mesh(Surface::Timber), Mat4::from_translation(c), &[(r - 1.0, -2.4), (r + 0.5, -1.2), (r + 0.5, -0.12)], 30, false);
    for i in -12i32..12 { let y = i as f32 + 0.5; let w = ((r + 0.4).powi(2) - y * y).max(0.5).sqrt(); b.boxr(if i % 4 == 0 { Surface::Timber } else { Surface::Door }, c + v(0.0, y, -0.12), v(w * 2.0, 1.0, 0.24), Quat::IDENTITY) }
    let n = 26;
    for i in 0..n {
        let (a, e) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
        let q = |a: f32, z: f32| c + v(a.cos() * r, a.sin() * r, z);
        // (open where the stair comes up, and at the front, where his trunk comes over)
        let gap = |a: f32| { let q = v2(a.cos(), a.sin()) * r; q.x.abs() < 2.6 && q.y < 0.0 || q.x.abs() < 3.0 && q.y > 0.0 };
        if gap(a) { continue }
        b.boxr(Surface::Timber, q(a, 0.6), v(0.22, 0.22, 1.5), Quat::from_rotation_z(a));
        lump(small.mesh(gold), q(a, 1.42), Vec3::splat(0.17), Quat::IDENTITY, 6, |_| 1.0);
        if !gap(e) { for z in [0.5f32, 1.05] { b.boxr(if z > 1.0 { red } else { Surface::Timber }, (q(a, z) + q(e, z)) / 2.0, v(0.12, q(a, z).distance(q(e, z)), 0.12), Quat::from_rotation_z((a + e) / 2.0)) } }
    }
    let o = c + v(5.6, -3.4, 0.0);
    for i in 0..6 { let a = i as f32 / 6.0 * TAU; let q = o + v(a.cos() * 3.1, a.sin() * 3.1, 0.0); tube(b.mesh(gold), &[q, q + Vec3::Z * 3.4], |_| 0.13, 8); let e = (i + 1) as f32 / 6.0 * TAU; let t = o + v(e.cos() * 3.1, e.sin() * 3.1, 0.0); let line: Vec<Vec3> = (0..=6).map(|k| { let u = k as f32 / 6.0; (q + Vec3::Z * 3.3).lerp(t + Vec3::Z * 3.3, u) - Vec3::Z * 1.3 * u * (1.0 - u) }).collect(); tube(small.mesh(red), &line, |_| 0.14, 5) }
    lathe(b.mesh(red), Mat4::from_translation(o + Vec3::Z * 3.3), &[(3.9, -0.3), (3.9, 0.0), (3.3, 0.25)], 24, true);
    lathe(b.mesh(gold), Mat4::from_translation(o + Vec3::Z * 3.3), &[(3.3, 0.2), (3.5, 0.9), (3.1, 1.9), (2.0, 2.9), (0.8, 3.6), (0.3, 4.1), (0.35, 4.4), (0.08, 4.8), (0.001, 6.0)], 24, false);
    for i in 0..5 { let a = i as f32 * 1.26; lump(small.mesh([red, Surface::Awning, Surface::Shutter][i % 3]), o + v(a.cos() * 1.7, a.sin() * 1.7, 0.18), v(0.7, 0.7, 0.26), Quat::IDENTITY, 8, |_| 1.0) }
    let q = BELL.extend(z);
    for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, q + v(e * 1.1, 0.0, 1.5), v(0.24, 0.24, 3.1), Quat::from_rotation_y(-e * 0.06)) }
    b.boxr(Surface::Timber, q + Vec3::Z * 3.0, v(3.0, 0.28, 0.26), Quat::IDENTITY);
    lathe(b.mesh(gold), Mat4::from_translation(q + Vec3::Z * 1.6), &[(0.78, 0.0), (0.72, 0.12), (0.56, 0.5), (0.48, 0.9), (0.26, 1.14), (0.10, 1.2), (0.08, 1.4)], 18, true);
    tube(small.mesh(Surface::Frame), &[q + Vec3::Z * 1.7, q + v(0.0, 0.1, 0.7)], |_| 0.05, 5);

    // his flanks: banners, and the poorer half of town hung off ropes and brackets, with bridges along
    for s in [-1.0f32, 1.0] {
        let mut last: Option<Vec3> = None;
        for (i, y) in [-88.0f32, -66.0, -22.0, 0.0, 22.0].into_iter().enumerate() {
            let drop = 19.0 + 3.0 * (i % 2) as f32;
            let o = v(s * 77.0, y, 150.0 - drop);
            let q = Quat::from_rotation_z(s * FRAC_PI_2);
            let t = |x: f32, yy: f32, zz: f32| o + q * v(x, yy, zz);
            b.boxr(Surface::Timber, t(0.0, 0.0, -0.2), v(11.0, 9.0, 0.5), q);
            for x in [-4.6f32, 0.0, 4.6] { tube(b.mesh(Surface::Timber), &[t(x, -4.0, -0.3), t(x, 4.6, -7.5)], |_| 0.34, 6) }
            for x in [-5.2f32, 5.2] { tube(small.mesh(Surface::Frame), &[t(x, -4.2, 0.0), t(x, 4.0, 12.0), v(s * 57.0, y + x, back(57.0, y) + 0.4)], |_| 0.16, 5) }
            house(&mut b, Mat4::from_rotation_translation(q, t(0.0, 1.0, 0.05)), 7.0, 5.6, 6200 + i as u32 * 13 + (s > 0.0) as u32 * 7, Style { wall: Surface::Timber, roof: [Surface::Thatch, red][i % 2], framed: false });
            glow(&mut small, t(3.9, -3.4, 2.2), v(0.3, 0.3, 0.4));
            let here = t(0.0, -3.8, 0.0);
            if let Some(l) = last { if l.distance(here) < 30.0 { rope_bridge(&mut p, l + Vec3::Y * 5.5, here - Vec3::Y * 5.5, 0.16) } }
            last = Some(here);
        }
        hanging(&mut small, v(s * 81.5, -44.0, 138.0), v(s, 0.0, 0.0), 16.0, 44.0);
        // lamps in strings under the girths' lower edge
        for y in [56.0f32, -50.0] { for i in 0..9 { let a = -0.9 + 0.2 * i as f32; glow(&mut small, v(s * (81.0 - 7.0 * a * a), y + 9.5, 106.0 + 30.0 * a), v(0.5, 0.5, 0.7)) } }
    }
    stand(&mut p, b);
    p.add(small.finish(), Mat4::IDENTITY, false);
    (p, ground(), bloom)
}
