//! Old Shellback doesn't stay put. (Jacob, Dec 29, 2026: "make that move around so you can find it in different spots.") It swims a long
//! way round the East Sea and back, slowly, and lies still for anybody who comes near. Everything that's on it goes with it. The ferry can't
//! find it and it isn't on the chart, only where it was last seen.

use crate::isles::ISLES;
use crate::place::Here;
use crate::play::Play;
use crate::ship::{Lies, Ship};
use glam::{Vec2, Vec3};
use hearth_physics::Body;
use hearth_world::{Entity, Parent, Time, Transform, World};
use std::sync::atomic::{AtomicU64, Ordering};

/// Which isle it is.
pub const TURTLE: usize = 15;

const fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The way it swims: along the Calm Belt, up the outside of the isles, in among the western ones, and over the top. (Well clear of every isle
/// and pier.)
pub const WAY: [Vec2; 16] = [
    v2(1500.0, -2840.0), v2(300.0, -2840.0), v2(-900.0, -2840.0), v2(-2000.0, -2600.0), v2(-2950.0, -1950.0), v2(-3080.0, -700.0), v2(-2950.0, 300.0), v2(-2420.0, 820.0),
    v2(-1780.0, 1320.0), v2(-2150.0, 2150.0), v2(-1720.0, 2900.0), v2(-700.0, 3400.0), v2(150.0, 3480.0), v2(950.0, 3150.0), v2(1500.0, 2720.0), v2(1880.0, 2420.0),
];
/// Metres a second.
const PACE: f32 = 9.0;
/// How near a ship can come before it stops for her.
const SHY: f32 = 900.0;
/// Where it is when nobody's said otherwise (metres along its way).
const FIRST: f32 = 8200.0;

/// How long its way is.
pub fn long() -> f32 {
    WAY.windows(2).map(|s| s[0].distance(s[1])).sum()
}

/// A place along its way.
pub fn along(mut s: f32) -> Vec2 {
    for w in WAY.windows(2) {
        let d = w[0].distance(w[1]);
        if s <= d { return w[0].lerp(w[1], (s / d).clamp(0.0, 1.0)) }
        s -= d;
    }
    WAY[WAY.len() - 1]
}

/// Where it is now: both numbers in one, so nobody ever reads half of a move.
#[cfg(not(test))]
static NOW: AtomicU64 = AtomicU64::new(0);
// (tests run side by side, each with a turtle of its own)
#[cfg(test)]
thread_local!(static NOW: AtomicU64 = const { AtomicU64::new(0) });

#[cfg(not(test))]
fn cell<T>(f: impl FnOnce(&AtomicU64) -> T) -> T {
    f(&NOW)
}
#[cfg(test)]
fn cell<T>(f: impl FnOnce(&AtomicU64) -> T) -> T {
    NOW.with(f)
}

pub fn now() -> Vec2 {
    let n = cell(|c| c.load(Ordering::Relaxed));
    if n == 0 { along(FIRST) } else { Vec2::new(f32::from_bits((n >> 32) as u32), f32::from_bits(n as u32)) }
}

fn set(p: Vec2) {
    let n = (p.x.to_bits() as u64) << 32 | p.y.to_bits() as u64;
    cell(|c| c.store(n, Ordering::Relaxed));
}

pub struct Roams {
    /// How far along its way it is, and which way it's going (1 or -1).
    pub s: f32,
    pub way: f32,
    /// Where it was when last seen.
    pub seen: Option<Vec2>,
    /// Whether it's in sight now, and lying still.
    near: bool,
    pub still: bool,
    /// What goes with it (found again each time it sets off).
    with: Vec<Entity>,
    /// What of that's solid. It isn't while it's moving: the physics keeps fixed things where they were first put, so they're taken out of it
    /// when it sets off and put back when it stops, a few frames later (so it's seen them gone).
    loose: Vec<Entity>,
    settle: u8,
}

/// Before anything's put on it: where it starts from.
pub fn begin() {
    set(along(FIRST));
}

pub fn ready(w: &mut World) {
    w.insert_resource(Roams { s: FIRST, way: 1.0, seen: None, near: false, still: true, with: Vec::new(), loose: Vec::new(), settle: 0 });
}

/// A new game: somewhere along its way, going one way or the other.
pub fn anywhere(w: &mut World) {
    let n = crate::weather::SEED.get().copied().unwrap_or(0);
    put(w, crate::land::hash(n, 5, 890) * long());
    if let Some(r) = w.resource_mut::<Roams>() {
        r.way = if n % 2 == 1 { -1.0 } else { 1.0 };
    }
}

/// Puts it somewhere else along its way, and everything on it.
pub fn put(w: &mut World, s: f32) {
    let Some(mut r) = w.remove_resource::<Roams>() else { return };
    gather(&mut r, w);
    r.s = s.clamp(0.0, long());
    carry(&r, w, along(r.s) - now());
    r.still = true;
    w.insert_resource(r);
}

/// Everything that stands on it.
fn gather(r: &mut Roams, w: &mut World) {
    let (at, half) = (now(), ISLES[TURTLE].size * 0.5 + 40.0);
    let camera = w.resource::<Play>().map(|p| [p.captain, p.figure, p.camera]);
    let ship = w.resource::<Ship>().map(|s| s.root);
    r.with = w.query::<Transform>().filter(|(e, t)| w.get::<Parent>(*e).is_none() && (t.translation.truncate() - at).abs().max_element() < half && camera.is_none_or(|c| !c.contains(e)) && ship != Some(*e)).map(|(e, _)| e).collect();
    for &e in &r.with {
        if w.get::<Body>(e) == Some(&Body::Fixed) {
            w.remove::<Body>(e);
            r.loose.push(e);
        }
    }
    r.settle = 3;
}

fn carry(r: &Roams, w: &mut World, d: Vec2) {
    let d3 = d.extend(0.0);
    for &e in &r.with {
        if let Some(t) = w.get_mut::<Transform>(e) {
            t.translation += d3;
        }
    }
    if let Some(p) = w.resource_mut::<Play>() {
        p.carry(TURTLE, d3);
    }
    if let Some(s) = w.resource_mut::<crate::place::Sights>() {
        s.carry(TURTLE, d);
    }
    set(now() + d);
}

pub fn system(w: &mut World) {
    let dt = w.resource::<Time>().map_or(0.0, |t| t.delta).clamp(0.0, 0.1);
    let Some(p) = w.resource::<Play>() else { return };
    let (isle, paused) = (p.isle, p.paused);
    let me = w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation).truncate();
    let off = me.distance(now()) - ISLES[TURTLE].size * 0.5;
    let there = isle == TURTLE || w.resource::<Here>().is_some_and(|h| h.is(TURTLE));
    let ship = w.resource::<Ship>().filter(|s| s.owned);
    let moored = ship.is_some_and(|s| s.lies == Lies::Pier(TURTLE) || matches!(s.lies, Lies::Sea { at, .. } if at.distance(now()) < SHY));
    let Some(mut r) = w.remove_resource::<Roams>() else { return };
    let still = there || moored || off < SHY;
    if !still && !paused {
        if r.still {
            gather(&mut r, w);
        }
        r.s += r.way * PACE * dt;
        if r.s <= 0.0 || r.s >= long() {
            (r.s, r.way) = (r.s.clamp(0.0, long()), -r.way);
        }
        carry(&r, w, along(r.s) - now());
    }
    r.still = still;
    if still && !r.loose.is_empty() {
        r.settle = r.settle.saturating_sub(1);
        if r.settle == 0 {
            for e in r.loose.drain(..) {
                w.insert(e, Body::Fixed);
            }
        }
    }
    // sighted, and marked on the chart
    let near = off < if r.near { 1500.0 } else { 850.0 };
    if near {
        if !r.near {
            if let Some(p) = w.resource_mut::<Play>() {
                p.story.news = Some((if r.seen.is_some() { "Old Shellback again! It's swum" } else { "That island's swimming! Old Shellback" }.into(), 0.0));
            }
        }
        r.seen = Some(now());
    }
    r.near = near;
    w.insert_resource(r);
}
