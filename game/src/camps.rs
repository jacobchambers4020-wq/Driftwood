//! What's been put up on the isles since they were settled (Jacob, Dec 30, 2026: "don't make all the islands set up the same", "put bigger
//! military bases on some, even the ones back in the East Sea", "make bandit camps on them, not on all of them, just on some", "make two or
//! three of the islands in the East Sea and South Sea just pirate islands", and "make one of the pirate islands just out of floating ships ...
//! broken down ships, kind of like in an island shape, and it stays still": that's Flotsam). `SPOTS` says where the bases and camps are: the
//! ground's levelled for each, and nothing else is put there.

use crate::land::{hash, smooth, Land};
use crate::more::{black_flag, hull_house, skull};
use crate::place::{Place, DECK};
use crate::settle::{barrel, crate_box, facing, gun, set};
use crate::sky::{glow, lathe, lump, plume, rope, stand, tube};
use crate::south::boards;
use crate::towns::{lamp, some};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::landmarks::hip_roof;
use hearth_game::town::{Builder, Surface};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    /// A fort with five points.
    Star,
    /// High walls, round towers, a great hall.
    Keep,
    /// Logs, tents and watchtowers.
    Stockade,
    Bandits,
    /// A pirates' den.
    Den,
}

pub struct Spot {
    pub isle: usize,
    pub what: What,
    pub at: Vec2,
    /// How high its ground is, how far out it goes, and which way its gate looks (a turn: 0 is south).
    pub z: f32,
    pub r: f32,
    pub turn: f32,
    /// Where its track leaves the road, and how high that is.
    pub from: Vec3,
}

include!("spots.rs");

fn of(isle: usize) -> impl Iterator<Item = &'static Spot> {
    SPOTS.iter().filter(move |s| s.isle == isle)
}

fn number(i: &crate::isles::Isle) -> usize {
    crate::isles::ISLES.iter().position(|o| o.kind == i.kind).unwrap_or(0)
}

/// How far a place is from the edge of the nearest of them.
pub fn clear(i: &crate::isles::Isle, p: Vec2) -> f32 {
    let shop = |s: &(usize, f32, f32, f32, usize)| Vec2::new(s.1, s.2).distance(p) - 3.6;
    if !SPOTS.iter().any(|s| s.at.distance(p) < s.r + 60.0) && !STANDS.iter().any(|s| shop(s) < 40.0) { return f32::MAX }
    let n = number(i);
    of(n).map(|s| s.at.distance(p) - s.r).chain(STANDS.iter().filter(|s| s.0 == n).map(shop)).fold(f32::MAX, f32::min)
}

/// The ground levelled for them, and their tracks.
pub fn level(i: &crate::isles::Isle, p: Vec2, mut h: f32) -> f32 {
    if !SPOTS.iter().any(|s| s.at.distance(p) < s.r + 90.0) { return h }
    for s in of(number(i)) {
        let (a, c) = track(s);
        let t = ((p - a.truncate()).dot((c - a).truncate()) / (c - a).truncate().length_squared()).clamp(0.0, 1.0);
        let q = a + (c - a) * t;
        h = q.z + (h - q.z) * smooth(2.4, 13.0, p.distance(q.truncate()));
        h = s.z + (h - s.z) * smooth(s.r, s.r + 16.0, p.distance(s.at));
    }
    h
}

/// How far a place is from one of their tracks.
pub fn trodden(i: &crate::isles::Isle, p: Vec2) -> f32 {
    if !SPOTS.iter().any(|s| s.at.distance(p) < s.r + 90.0) { return f32::MAX }
    of(number(i)).map(|s| { let (a, c) = track(s); let t = ((p - a.truncate()).dot((c - a).truncate()) / (c - a).truncate().length_squared()).clamp(0.0, 1.0); p.distance((a + (c - a) * t).truncate()) }).fold(f32::MAX, f32::min)
}

/// How worn the ground is there: camps to bare earth, a base's court nearly so.
pub fn worn(i: &crate::isles::Isle, p: Vec2) -> f32 {
    if !SPOTS.iter().any(|s| s.at.distance(p) < s.r) { return 0.0 }
    of(number(i)).map(|s| match s.what { What::Bandits | What::Den => smooth(s.r * 0.95, s.r * 0.55, p.distance(s.at)) * 0.85, _ => smooth(s.r * 0.66, s.r * 0.56, p.distance(s.at)) * 0.75 }).fold(0.0, f32::max)
}

fn track(s: &Spot) -> (Vec3, Vec3) {
    let gate = s.at + Vec2::from_angle(s.turn - FRAC_PI_2) * (s.r - 3.0);
    (s.from, gate.extend(s.z))
}

/// Everything there is of these on an isle.
pub fn build(p: &mut Place, land: &Land) {
    let n = number(&land.isle);
    if !SPOTS.iter().any(|s| s.isle == n) && !STANDS.iter().any(|s| s.0 == n) { return }
    p.bony = true;
    let (mut b, mut small) = (Builder::new(), Builder::new());
    for (k, s) in of(n).enumerate() {
        let at = set(s.at.extend(s.z), s.turn);
        match s.what {
            What::Star => star(&mut b, &mut small, at, s.r),
            What::Keep => keep(&mut b, &mut small, at, s.r),
            What::Stockade => stockade(&mut b, &mut small, at, s.r),
            What::Bandits => bandits(&mut b, &mut small, at, s.r, n as i32 * 7 + k as i32),
            What::Den => den(&mut b, &mut small, at, s.r, n as i32),
        }
    }
    shops(&mut b, &mut small, land, n);
    if of(n).any(|s| matches!(s.what, What::Star | What::Keep | What::Stockade)) { p.seen_too(&b) }
    stand(p, b);
    p.add(small.finish(), Mat4::IDENTITY, false);
}

// ---- The navy's ----

/// A pole with the navy's colours: white, a blue cross, a gull.
fn colours(b: &mut Builder, small: &mut Builder, c: Vec3, h: f32, to: f32) {
    b.cyl(Surface::Timber, c - Vec3::Z * 0.4, 0.10 + h * 0.006, h + 0.4, 8, true);
    lump(small.mesh(Surface::Gold), c + Vec3::Z * (h + 0.15), Vec3::splat(0.2), Quat::IDENTITY, 6, |_| 1.0);
    let (d, w, t) = (Vec3::new(to.cos(), to.sin(), 0.0), h * 0.34, h * 0.21);
    let side = Vec3::new(-d.y, d.x, 0.0);
    let at = |u: f32, v: f32| c + Vec3::Z * (h * 0.98 - v * t - 0.12 * w * u * u) + d * (0.1 + u * w) + side * (u * 6.5 + v).sin() * 0.09 * w * u;
    crate::far::sheet(small.mesh(Surface::Frame), 5, 11, true, |i, j| at(j as f32 / 10.0, i as f32 / 4.0));
    for s in [-1.0f32, 1.0] {
        crate::far::sheet(small.mesh(Surface::Shutter), 2, 11, true, |i, j| at(j as f32 / 10.0, 0.41 + 0.18 * i as f32) + side * s * 0.03);
        crate::far::sheet(small.mesh(Surface::Shutter), 5, 2, true, |i, j| at(0.30 + 0.12 * j as f32, i as f32 / 4.0) + side * s * 0.03);
        for e in [-1.0f32, 1.0] { plume(small, Surface::Frame, at(0.36, 0.5) + side * s * 0.06, (d * e * 0.9 + Vec3::Z * 0.45).normalize(), Vec3::Z, h * 0.055, h * 0.012, 0.0) }
    }
}

/// A length of rampart from one place to another, `h` high: sloped foot, white wall, a walk behind the parapet.
fn rampart(b: &mut Builder, a: Vec3, c: Vec3, h: f32, thick: f32) {
    let (d, long) = ((c - a).normalize(), a.distance(c));
    let q = Quat::from_rotation_z(d.y.atan2(d.x));
    let out = Vec3::new(d.y, -d.x, 0.0);
    let m = (a + c) / 2.0;
    b.boxr(Surface::Plaster, m + Vec3::Z * (h / 2.0 - 0.8), Vec3::new(long + thick * 0.7, thick, h + 1.6), q);
    b.boxr(Surface::Stone, m + out * (thick * 0.5 + 0.35) + Vec3::Z * 0.7, Vec3::new(long + thick * 0.8, 1.7, 2.8), q * Quat::from_rotation_x(0.42));
    b.boxr(Surface::Stone, m + out * (thick * 0.5 + 0.03) + Vec3::Z * (h - 0.4), Vec3::new(long + thick * 0.7, 0.24, 0.36), q);
    // merlons
    let n = (long / 2.3).max(1.0) as i32;
    for i in 0..n { b.boxr(Surface::Plaster, a + d * (i as f32 + 0.5) * long / n as f32 + out * (thick * 0.5 - 0.35) + Vec3::Z * (h + 0.45), Vec3::new(long / n as f32 * 0.58, 0.6, 0.95), q) }
}

/// A gatehouse across a gap: its front is -y.
fn gatehouse(b: &mut Builder, small: &mut Builder, at: Mat4, h: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    for s in [-1.0f32, 1.0] {
        b.boxr(Surface::Plaster, v(s * 4.6, 0.0, h / 2.0 - 0.6), Vec3::new(3.6, 4.6, h + 1.2), q);
        b.boxr(Surface::Stone, v(s * 4.6, 0.0, 0.5), Vec3::new(4.1, 5.1, 2.6), q);
        b.cone(Surface::Slate, v(s * 4.6, 0.0, h + 0.4), 3.2, 3.0, 4);
        b.boxr(Surface::Door, v(s * 2.75, -2.6, 2.0), Vec3::new(0.24, 2.7, 4.0), q * Quat::from_rotation_z(s * 0.35));
        glow(small, v(s * 3.0, -2.6, 3.6), Vec3::new(0.22, 0.22, 0.3));
        b.boxr(Surface::LitGlass, v(s * 4.6, -2.33, h * 0.68), Vec3::new(0.5, 0.1, 1.3), q);
    }
    b.boxr(Surface::Plaster, v(0.0, 0.0, h * 0.5 + 2.1), Vec3::new(5.8, 3.4, h - 4.2), q);
    b.boxr(Surface::Shutter, v(0.0, -1.78, h * 0.5 + 2.1), Vec3::new(4.6, 0.12, (h - 4.2) * 0.62), q);
    for e in [-1.0f32, 1.0] { plume(small, Surface::Frame, v(0.0, -1.92, h * 0.5 + 1.9), q * Vec3::new(e, 0.0, 0.42).normalize(), Vec3::Z, 1.9, 0.30, 0.0) }
    for i in 0..5 { b.boxr(Surface::Iron, v(-1.8 + 0.9 * i as f32, -0.4, 4.0), Vec3::new(0.12, 0.12, 0.9), q) }
}

/// A long low house for a lot of sailors: windows, chimneys, a door in the middle. Front -y.
fn barracks(b: &mut Builder, at: Mat4, w: f32, d: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    b.boxr(Surface::Stone, v(0.0, 0.0, -0.1), Vec3::new(w + 0.5, d + 0.5, 1.2), q);
    b.boxr(Surface::Plaster, v(0.0, 0.0, 2.1), Vec3::new(w, d, 3.6), q);
    let n = (w / 2.4) as i32;
    for i in 0..n {
        let x = -w / 2.0 + (i as f32 + 0.5) * w / n as f32;
        if i == n / 2 { b.boxr(Surface::Shutter, v(x, -d / 2.0 - 0.04, 1.6), Vec3::new(1.3, 0.16, 2.3), q); continue }
        b.boxr(Surface::LitGlass, v(x, -d / 2.0 - 0.03, 2.3), Vec3::new(0.8, 0.1, 1.2), q);
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Shutter, v(x + s * 0.62, -d / 2.0 - 0.06, 2.3), Vec3::new(0.36, 0.1, 1.3), q) }
    }
    let mut roof = Builder::new();
    hip_roof(&mut roof, Vec3::ZERO, w + 0.4, d + 0.4, 3.9, 2.4, 0.7, Surface::Slate);
    crate::towns::put(b, roof, Mat4::from_rotation_translation(q, c));
    for s in [-1.0f32, 1.0] { b.boxr(Surface::Brick, v(s * w * 0.28, 0.6, 5.6), Vec3::new(0.8, 0.8, 2.6), q) }
}

/// Shot in a heap, and what they drill with: straw men on posts, muskets stacked, targets.
fn drill(b: &mut Builder, small: &mut Builder, at: Mat4, wide: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    for i in 0..5 {
        let x = (i as f32 / 4.0 - 0.5) * wide;
        b.boxr(Surface::Timber, v(x, 0.0, 0.9), Vec3::new(0.12, 0.12, 2.0), q);
        b.boxr(Surface::Timber, v(x, 0.0, 1.45), Vec3::new(1.2, 0.09, 0.09), q);
        lump(small.mesh(Surface::Thatch), v(x, 0.0, 1.2), Vec3::new(0.30, 0.24, 0.46), q, 7, |_| 1.0);
        lump(small.mesh(Surface::Thatch), v(x, 0.0, 1.9), Vec3::splat(0.2), q, 6, |_| 1.0);
        small.boxr(Surface::Terracotta, v(x, -0.22, 1.25), Vec3::new(0.34, 0.06, 0.1), q);
    }
    for i in 0..3 {
        let o = v((i as f32 - 1.0) * wide * 0.36, 3.6, 0.0);
        for k in 0..5 { let a = k as f32 * 1.26; small.boxr(Surface::Timber, o + Vec3::new(a.cos() * 0.2, a.sin() * 0.2, 0.72), Vec3::new(0.05, 0.05, 1.5), Quat::from_rotation_z(a) * Quat::from_rotation_y(-0.26)) }
    }
}

fn shot(b: &mut Builder, c: Vec3) {
    for (n, z) in [(3, 0.16f32), (2, 0.42), (1, 0.66)] { for i in 0..n { for j in 0..n { lump(b.mesh(Surface::Iron), c + Vec3::new((i as f32 - (n - 1) as f32 / 2.0) * 0.33, (j as f32 - (n - 1) as f32 / 2.0) * 0.33, z), Vec3::splat(0.17), Quat::IDENTITY, 6, |_| 1.0) } } }
}

fn star(b: &mut Builder, small: &mut Builder, at: Mat4, r: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let h = 5.6;
    let pt = |k: i32| { let a = -FRAC_PI_2 + k as f32 * PI / 5.0; let w = if k.rem_euclid(2) == 0 { r * 0.70 } else { r * 0.98 }; Vec2::from_angle(a) * w };
    for k in 0..10 {
        let (mut a, mut e) = (pt(k), pt(k + 1));
        // (the gate's in the south, between two points)
        if k == 0 { a += (e - a).normalize() * 6.8 }
        if k == 9 { e += (a - e).normalize() * 6.8 }
        rampart(b, v(a.x, a.y, 0.0), v(e.x, e.y, 0.0), h, 2.4);
    }
    gatehouse(b, small, Mat4::from_rotation_translation(q, v(0.0, -r * 0.70 - 1.2, 0.0)), 8.4);
    // in each point a platform, steps up to it, a gun looking out
    for k in [1, 3, 5, 7, 9] {
        let a = -FRAC_PI_2 + k as f32 * PI / 5.0;
        let d = Vec2::from_angle(a);
        let m = d * r * 0.74;
        let t = q * Quat::from_rotation_z(a + FRAC_PI_2);
        b.boxr(Surface::Stone, v(m.x, m.y, 1.9), Vec3::new(8.0, 8.4, 4.2), t);
        for i in 0..9 { let s = d * (r * 0.74 - 4.4 - 0.62 * i as f32); b.boxr(Surface::Stone, v(s.x, s.y, 1.72 - 0.22 * i as f32), Vec3::new(2.8, 0.66, 4.2 - 0.44 * i as f32), t) }
        for s in [-1.9f32, 1.9] { let o = t * Vec3::new(s, -1.0, 0.0); gun(b, Mat4::from_rotation_translation(t, v(m.x, m.y, 4.0) + o)) }
        shot(small, v(m.x, m.y, 4.0) + t * Vec3::new(0.0, 1.4, 0.0));
    }
    // the tower in the middle
    let w = r * 0.15;
    b.boxr(Surface::Stone, v(0.0, r * 0.12, 0.8), Vec3::new(w * 2.0 + 1.6, w * 2.0 + 1.6, 3.4), q);
    b.boxr(Surface::Plaster, v(0.0, r * 0.12, 7.5), Vec3::new(w * 2.0, w * 2.0, 15.0), q);
    for f in 0..3 { for s in 0..4 { let t = q * Quat::from_rotation_z(s as f32 * FRAC_PI_2); for x in [-0.45f32, 0.45] { b.boxr(Surface::LitGlass, v(0.0, r * 0.12, 5.2 + 3.8 * f as f32) + t * Vec3::new(x * w, -w - 0.03, 0.0), Vec3::new(0.8, 0.12, 1.5), t); b.boxr(Surface::Stone, v(0.0, r * 0.12, 4.3 + 3.8 * f as f32) + t * Vec3::new(x * w, -w - 0.1, 0.0), Vec3::new(1.2, 0.3, 0.2), t) } } }
    b.boxr(Surface::Shutter, v(0.0, r * 0.12 - w - 0.9, 2.5 + 1.0), Vec3::new(1.8, 0.2, 2.9), q);
    for i in 0..5 { b.boxr(Surface::Stone, v(0.0, r * 0.12 - w - 1.3 - 0.5 * i as f32, 1.0 - 0.25 * i as f32), Vec3::new(3.0, 0.6, 2.2 - 0.5 * i as f32), q) }
    b.boxr(Surface::Stone, v(0.0, r * 0.12, 15.2), Vec3::new(w * 2.0 + 1.2, w * 2.0 + 1.2, 0.6), q);
    for i in 0..4 { let t = q * Quat::from_rotation_z(i as f32 * FRAC_PI_2); for x in [-0.8f32, 0.0, 0.8] { b.boxr(Surface::Plaster, v(0.0, r * 0.12, 16.0) + t * Vec3::new(x * w, -w - 0.3, 0.0), Vec3::new(1.4, 0.5, 1.1), t) } }
    colours(b, small, v(0.0, r * 0.12, 15.4), 11.0, 0.7);
    for s in [-1.0f32, 1.0] { barracks(b, Mat4::from_rotation_translation(q * Quat::from_rotation_z(s * FRAC_PI_2), v(s * r * 0.44, r * 0.06, 0.0)), r * 0.46, 6.0); lamp(b, v(s * 3.6, -r * 0.42, 0.0), 2.9); colours(b, small, v(s * 7.5, -r * 0.36, 0.0), 7.0, 0.7) }
    drill(b, small, Mat4::from_rotation_translation(q, v(0.0, r * 0.46, 0.0)), r * 0.34);
    for (x, y) in [(-5.0f32, -12.0f32), (-6.0, -12.6), (6.0, -11.0)] { crate_box(b, v(x, y, 0.45), 0.9, x) }
}

fn keep(b: &mut Builder, small: &mut Builder, at: Mat4, r: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let (s, h) = (r * 0.70, 7.4);
    for (a, e) in [((-s, -s), (-6.4, -s)), ((6.4, -s), (s, -s)), ((s, -s), (s, s)), ((s, s), (-s, s)), ((-s, s), (-s, -s))] { rampart(b, v(a.0, a.1, 0.0), v(e.0, e.1, 0.0), h, 2.8) }
    gatehouse(b, small, Mat4::from_rotation_translation(q, v(0.0, -s, 0.0)), 10.4);
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        // round towers at the corners, guns on them
        let o = v(x * s, y * s, 0.0);
        let n = if crate::low() { 14 } else { 26 };
        lathe(b.mesh(Surface::Stone), Mat4::from_translation(o), &[(5.4, -1.6), (4.8, 2.0), (4.4, 2.2)], n, false);
        lathe(b.mesh(Surface::Plaster), Mat4::from_translation(o), &[(4.4, 2.0), (4.2, h + 1.6), (4.9, h + 2.6), (4.9, h + 4.0), (4.3, h + 4.0), (4.3, h + 2.9), (0.001, h + 2.9)], n, false);
        lathe(b.mesh(Surface::Stone), Mat4::from_translation(o), &[(4.25, h * 0.6), (4.5, h * 0.62), (4.25, h * 0.66)], n, false);
        let t = q * Quat::from_rotation_z((y).atan2(x) + FRAC_PI_2);
        gun(b, Mat4::from_rotation_translation(t, o + Vec3::Z * (h + 2.9) + t * Vec3::new(0.0, -1.6, 0.0)));
        colours(b, small, o + Vec3::Z * (h + 2.9) + t * Vec3::new(0.0, 2.4, 0.0), 6.5, 0.7);
    }
    // the great hall across the back
    let (w, d) = (s * 1.18, s * 0.42);
    let y = s * 0.52;
    b.boxr(Surface::Stone, v(0.0, y, 0.4), Vec3::new(w + 1.4, d + 1.4, 2.6), q);
    b.boxr(Surface::Plaster, v(0.0, y, 6.2), Vec3::new(w, d, 10.6), q);
    let mut roof = Builder::new();
    hip_roof(&mut roof, Vec3::ZERO, w + 0.8, d + 0.8, 11.5, 5.4, 1.0, Surface::Slate);
    crate::towns::put(b, roof, Mat4::from_rotation_translation(q, v(0.0, y, 0.0)));
    let n = 9;
    for f in 0..3 { for i in 0..n { let x = (i as f32 - (n - 1) as f32 / 2.0) * w / n as f32; if f == 0 && i == n / 2 { continue } let z = 3.4 + 3.2 * f as f32; b.boxr(Surface::LitGlass, v(x, y - d / 2.0 - 0.03, z), Vec3::new(0.9, 0.12, 1.7), q); b.boxr(Surface::Shutter, v(x - 0.72, y - d / 2.0 - 0.06, z), Vec3::new(0.42, 0.10, 1.8), q); b.boxr(Surface::Shutter, v(x + 0.72, y - d / 2.0 - 0.06, z), Vec3::new(0.42, 0.10, 1.8), q) } }
    for i in 0..6 { let x = (i as f32 - 2.5) * 2.3; b.cyl(Surface::PaleStone, v(x, y - d / 2.0 - 3.0, 1.6), 0.42, 6.0, 12, true) }
    b.boxr(Surface::PaleStone, v(0.0, y - d / 2.0 - 1.8, 8.0), Vec3::new(14.0, 4.0, 0.9), q);
    b.boxr(Surface::Stone, v(0.0, y - d / 2.0 - 1.9, 0.8), Vec3::new(14.4, 4.4, 1.7), q);
    for i in 0..5 { b.boxr(Surface::Stone, v(0.0, y - d / 2.0 - 4.4 - 0.55 * i as f32, 0.55 - 0.32 * i as f32), Vec3::new(9.0, 0.6, 1.7 - 0.1 * i as f32), q) }
    b.boxr(Surface::Door, v(0.0, y - d / 2.0 - 0.06, 3.3), Vec3::new(2.6, 0.2, 3.3), q);
    colours(b, small, v(0.0, y, 16.2), 9.0, 0.7);
    // a look-out in the court's corner, as high as a mast
    let t = v(-s * 0.62, -s * 0.30, 0.0);
    b.boxr(Surface::Stone, t + Vec3::Z * 0.6, Vec3::new(6.2, 6.2, 3.2), q);
    b.boxr(Surface::Plaster, t + Vec3::Z * 11.0, Vec3::new(4.8, 4.8, 22.0), q);
    b.boxr(Surface::Stone, t + Vec3::Z * 22.2, Vec3::new(6.4, 6.4, 0.7), q);
    for i in 0..4 { let e = q * Quat::from_rotation_z(i as f32 * FRAC_PI_2 + PI / 4.0); b.boxr(Surface::Timber, t + e * Vec3::X * 3.6 + Vec3::Z * 24.0, Vec3::new(0.4, 0.4, 3.4), q) }
    glow(small, t + Vec3::Z * 23.6, Vec3::new(1.3, 1.3, 1.6));
    b.cone(Surface::Slate, t + Vec3::Z * 25.6, 4.9, 4.2, 4);
    for z in [6.0f32, 11.0, 16.0] { for i in 0..4 { let e = q * Quat::from_rotation_z(i as f32 * FRAC_PI_2); b.boxr(Surface::LitGlass, t + e * Vec3::Y * -2.43 + Vec3::Z * z, Vec3::new(0.5, 0.1, 1.5), e) } }
    barracks(b, Mat4::from_rotation_translation(q * Quat::from_rotation_z(-FRAC_PI_2), v(s * 0.70, -s * 0.30, 0.0)), s * 0.86, 5.6);
    drill(b, small, Mat4::from_rotation_translation(q, v(0.0, -s * 0.10, 0.0)), s * 0.5);
    for (x, y) in [(-4.4f32, -0.78f32), (4.4, -0.78), (-4.4, -0.45), (4.4, -0.45)] { lamp(b, v(x, y * s, 0.0), 3.0) }
    for (x, y) in [(-8.0f32, -0.66f32), (-9.4, -0.66), (-8.6, -0.60)] { shot(small, v(x, y * s, 0.0)) }
}

/// Logs side by side, sharpened, from one place to another.
pub fn palisade(b: &mut Builder, a: Vec3, c: Vec3, h: f32, k: i32) {
    let n = (a.distance(c) / 0.62) as i32;
    for i in 0..n {
        let p = a.lerp(c, (i as f32 + 0.5) / n as f32);
        let t = h * (0.92 + 0.14 * hash(i, k, 2800));
        b.cyl(Surface::Timber, p - Vec3::Z * 0.8, 0.31, t + 0.8, 6, false);
        b.cone(Surface::Timber, p + Vec3::Z * t, 0.31, 0.7, 6);
    }
    let d = (c - a).normalize();
    for z in [0.35f32, 0.75] { b.boxr(Surface::Timber, (a + c) / 2.0 + Vec3::new(-d.y, d.x, 0.0) * 0.36 + Vec3::Z * h * z, Vec3::new(a.distance(c), 0.16, 0.24), Quat::from_rotation_z(d.y.atan2(d.x))) }
}

fn ring(b: &mut Builder, at: Mat4, r: f32, h: f32, gap: f32, sides: i32) {
    for k in 0..sides {
        let f = |k: f32| { let a = -FRAC_PI_2 + gap / r + (TAU - 2.0 * gap / r) * k / sides as f32; at.transform_point3(Vec3::new(a.cos() * r, a.sin() * r, 0.0)) };
        palisade(b, f(k as f32), f(k as f32 + 1.0), h, k);
    }
}

/// A ridge tent, its mouth to -y.
pub fn ridge(b: &mut Builder, small: &mut Builder, at: Mat4, w: f32, l: f32, cloth: Surface, patch: bool) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let h = w * 0.72;
    for s in [-1.0f32, 1.0] { crate::far::sheet(small.mesh(cloth), 5, 6, true, |i, j| { let (t, u) = (i as f32 / 4.0, j as f32 / 5.0); v(s * w / 2.0 * (1.0 - t), (u - 0.5) * l, h * t - 0.10 * (t * PI).sin() - 0.06 * (u * PI).sin()) }) }
    for y in [-0.5f32, 0.5] { b.boxr(Surface::Timber, v(0.0, y * l, h / 2.0), Vec3::new(0.10, 0.10, h + 0.5), q) }
    small.tri(cloth, v(-w / 2.0, l / 2.0, 0.0), v(w / 2.0, l / 2.0, 0.0), v(0.0, l / 2.0, h), q * Vec3::Y);
    small.tri(cloth, v(w / 2.0, l / 2.0, 0.0), v(-w / 2.0, l / 2.0, 0.0), v(0.0, l / 2.0, h), q * -Vec3::Y);
    small.boxr(Surface::Thatch, v(0.0, 0.2, 0.12), Vec3::new(w * 0.5, l * 0.7, 0.2), q);
    if patch { for (s, u, z) in [(-1.0f32, 0.2f32, 0.4f32), (1.0, -0.2, 0.6)] { small.boxr(Surface::Terracotta, v(s * w / 2.0 * (1.0 - z) + s * 0.05, u * l, h * z), Vec3::new(0.05, 0.6, 0.5), q * Quat::from_rotation_y(-s * 0.6)) } }
}

fn stockade(b: &mut Builder, small: &mut Builder, at: Mat4, r: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    ring(b, at, r * 0.94, 4.6, 5.0, 22);
    gatehouse(b, small, Mat4::from_rotation_translation(q, v(0.0, -r * 0.95, 0.0)), 7.6);
    for (i, a) in [0.6f32, 2.54, 4.0, 5.42].into_iter().enumerate() {
        // watchtowers of logs, a ladder up each
        let o = v(a.cos() * r * 0.80, a.sin() * r * 0.80, 0.0);
        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { tube(b.mesh(Surface::Timber), &[o + q * Vec3::new(x * 2.0, y * 2.0, -0.5), o + q * Vec3::new(x * 1.5, y * 1.5, 9.6)], |_| 0.24, 7) }
        for z in [3.0f32, 6.2] { for k in 0..4 { let t = q * Quat::from_rotation_z(k as f32 * FRAC_PI_2); let w = 2.0 - 0.052 * z; b.boxr(Surface::Timber, o + t * Vec3::new(0.0, -w, z), Vec3::new(w * 2.0, 0.18, 0.2), t); b.boxr(Surface::Timber, o + t * Vec3::new(0.0, -w, z - 1.5), Vec3::new(w * 2.5, 0.12, 0.14), t * Quat::from_rotation_y(0.68)) } }
        b.boxr(Surface::Door, o + Vec3::Z * 7.4, Vec3::new(4.2, 4.2, 0.2), q);
        for k in 0..4 { let t = q * Quat::from_rotation_z(k as f32 * FRAC_PI_2); b.boxr(Surface::Door, o + t * Vec3::new(0.0, -2.0, 8.0), Vec3::new(4.1, 0.14, 1.0), t) }
        b.cone(Surface::Slate, o + Vec3::Z * 9.5, 3.3, 2.4, 4);
        glow(small, o + Vec3::Z * 9.0, Vec3::new(0.3, 0.3, 0.36));
        if i % 2 == 0 { colours(b, small, o + Vec3::Z * 11.6, 5.0, 0.7) }
        let d = -Vec3::new(a.cos(), a.sin(), 0.0);
        let (lo, hi) = (o + q * d * 3.8, o + q * d * 2.1 + Vec3::Z * 7.5);
        let side = q * Vec3::new(-a.sin(), a.cos(), 0.0);
        for e in [-0.35f32, 0.35] { tube(b.mesh(Surface::Timber), &[lo + side * e, hi + side * e], |_| 0.06, 5) }
        for k in 0..16 { small.boxr(Surface::Timber, lo.lerp(hi, (k as f32 + 0.5) / 16.0), Vec3::new(0.06, 0.7, 0.06), q * Quat::from_rotation_z(a)) }
    }
    // the commander's house, tents in rows, a drill yard, a gun park
    let mut hall = Builder::new();
    hip_roof(&mut hall, Vec3::ZERO, 13.6, 8.6, 5.2, 3.8, 1.0, Surface::Slate);
    crate::towns::put(b, hall, Mat4::from_rotation_translation(q, v(0.0, r * 0.52, 0.0)));
    for i in 0..13 { b.boxr(Surface::Timber, v(0.0, r * 0.52, 0.2 + 0.4 * i as f32), Vec3::new(13.0 + 0.5 * (i % 2) as f32, 8.0, 0.38), q) }
    b.boxr(Surface::Door, v(0.0, r * 0.52 - 4.1, 1.5), Vec3::new(1.6, 0.2, 2.6), q);
    for x in [-4.2f32, 4.2] { b.boxr(Surface::LitGlass, v(x, r * 0.52 - 4.3, 2.4), Vec3::new(1.4, 0.2, 1.4), q); b.boxr(Surface::Frame, v(x, r * 0.52 - 4.36, 2.4), Vec3::new(0.1, 0.2, 1.4), q) }
    for s in [-1.0f32, 1.0] { for j in 0..2 { for i in 0..4 { ridge(b, small, Mat4::from_rotation_translation(q * Quat::from_rotation_z(-s * FRAC_PI_2), v(s * r * (0.38 + 0.24 * j as f32), -r * 0.30 + 4.6 * i as f32, 0.0)), 3.2, 4.4, Surface::Frame, false) } } }
    drill(b, small, Mat4::from_rotation_translation(q, v(0.0, r * 0.02, 0.0)), r * 0.36);
    colours(b, small, v(0.0, -r * 0.22, 0.0), 12.0, 0.7);
    for i in 0..4 { gun(b, Mat4::from_rotation_translation(q, v(-5.4 + 3.6 * i as f32, -r * 0.52, 0.0))) }
    for x in [-9.0f32, 9.0] { shot(small, v(x, -r * 0.52, 0.0)); lamp(b, v(x * 0.45, -r * 0.72, 0.0), 2.9) }
}

// ---- Everybody else's ----

/// A cooking fire: stones, logs, a pot or a beast on a spit, somewhere to sit.
pub fn fire(b: &mut Builder, small: &mut Builder, c: Vec3, spit: bool, k: i32) {
    for i in 0..10 { let a = i as f32 / 10.0 * TAU; lump(b.mesh(Surface::Stone), c + Vec3::new(a.cos() * 1.05, a.sin() * 1.05, 0.12), Vec3::splat(0.27), Quat::from_rotation_z(a), 6, |_| 1.0) }
    for i in 0..5 { small.boxr(Surface::Timber, c + Vec3::Z * 0.3, Vec3::new(0.15, 0.15, 1.3), Quat::from_rotation_z(i as f32 * 1.26) * Quat::from_rotation_x(0.9)) }
    lump(small.mesh(Surface::LitGlass), c + Vec3::Z * 0.55, Vec3::new(0.42, 0.42, 0.75), Quat::IDENTITY, 7, |d| 1.0 - 0.35 * d.z.max(0.0));
    if spit {
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c + Vec3::new(s * 1.6, 0.0, 0.8), Vec3::new(0.12, 0.12, 1.8), Quat::IDENTITY) }
        b.boxr(Surface::Iron, c + Vec3::Z * 1.62, Vec3::new(3.6, 0.07, 0.07), Quat::IDENTITY);
        lump(small.mesh(Surface::Terracotta), c + Vec3::Z * 1.6, Vec3::new(0.75, 0.32, 0.34), Quat::IDENTITY, 9, |_| 1.0);
    } else {
        for i in 0..3 { let a = i as f32 * TAU / 3.0; b.boxr(Surface::Timber, c + Vec3::new(a.cos() * 0.6, a.sin() * 0.6, 1.1), Vec3::new(0.08, 0.08, 2.7), Quat::from_rotation_z(a) * Quat::from_rotation_y(-0.46)) }
        lump(small.mesh(Surface::Iron), c + Vec3::Z * 1.3, Vec3::new(0.42, 0.42, 0.36), Quat::IDENTITY, 9, |_| 1.0);
    }
    for i in 0..3 { let a = i as f32 * 2.1 + k as f32; let o = c + Vec3::new(a.cos(), a.sin(), 0.0) * 3.0; let s = Vec3::new(-a.sin(), a.cos(), 0.0); tube(b.mesh(Surface::Timber), &[o - s * 1.2 + Vec3::Z * 0.22, o + s * 1.2 + Vec3::Z * 0.22], |_| 0.27, 8) }
}

/// What they've taken: a chest open on its coins, sacks, crates, a barrel, somebody's best chair.
pub fn loot(b: &mut Builder, small: &mut Builder, c: Vec3, k: i32) {
    let q = Quat::from_rotation_z(k as f32);
    b.boxr(Surface::Door, c + Vec3::Z * 0.32, Vec3::new(1.2, 0.8, 0.64), q);
    for x in [-0.5f32, 0.0, 0.5] { b.boxr(Surface::Iron, c + q * Vec3::X * x + Vec3::Z * 0.33, Vec3::new(0.08, 0.84, 0.68), q) }
    b.boxr(Surface::Door, c + q * Vec3::Y * 0.52 + Vec3::Z * 0.95, Vec3::new(1.2, 0.14, 0.7), q * Quat::from_rotation_x(-0.25));
    for i in 0..some(34) { let (x, y) = (hash(i, k, 2801) - 0.5, hash(i, k + 1, 2801) - 0.5); lump(small.mesh(Surface::Gold), c + q * Vec3::new(x * 1.05, y * 0.65, 0.68 + 0.16 * hash(i, k + 2, 2801)), Vec3::new(0.09, 0.09, 0.04), Quat::IDENTITY, 5, |_| 1.0) }
    for i in 0..some(14) { let a = i as f32 * 2.4; lump(small.mesh(Surface::Gold), c + Vec3::new(a.cos(), a.sin(), 0.0) * (0.9 + 0.5 * hash(i, 3, 2801)) + Vec3::Z * 0.03, Vec3::new(0.09, 0.09, 0.03), Quat::IDENTITY, 5, |_| 1.0) }
    for i in 0..3 { crate_box(b, c + q * Vec3::new(1.7 + 0.5 * (i % 2) as f32, -0.5 + 0.9 * i as f32, 0.42), 0.8, i as f32 * 0.7) }
    for i in 0..3 { lump(small.mesh(Surface::Thatch), c + q * Vec3::new(-1.5, -0.6 + 0.7 * i as f32, 0.3), Vec3::new(0.34, 0.34, 0.42), Quat::IDENTITY, 7, |d| 1.0 - 0.3 * d.z.max(0.0)) }
    barrel(b, c + q * Vec3::new(0.4, 1.5, 0.0));
}

/// Stakes lashed crosswise, points out.
pub fn stakes(b: &mut Builder, c: Vec3, turn: f32, w: f32) {
    let q = Quat::from_rotation_z(turn);
    b.boxr(Surface::Timber, c + Vec3::Z * 0.8, Vec3::new(w, 0.16, 0.16), q);
    let n = (w / 0.55) as i32;
    for i in 0..n { let x = (i as f32 + 0.5) / n as f32 * w - w / 2.0; let s = if i % 2 == 0 { 1.0 } else { -1.0 }; b.boxr(Surface::Timber, c + q * Vec3::X * x + Vec3::Z * 0.8, Vec3::new(0.11, 0.11, 2.4), q * Quat::from_rotation_x(s * 0.72)) }
}

pub fn lookout(b: &mut Builder, small: &mut Builder, c: Vec3, q: Quat, h: f32) {
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { tube(b.mesh(Surface::Timber), &[c + q * Vec3::new(x * 1.7, y * 1.7, -0.5), c + q * Vec3::new(x * 1.1, y * 1.1, h + 2.6)], |t| 0.17 - 0.05 * t, 6) }
    b.boxr(Surface::Door, c + Vec3::Z * h, Vec3::new(3.0, 3.0, 0.16), q * Quat::from_rotation_z(0.05));
    for k in 0..4 { let t = q * Quat::from_rotation_z(k as f32 * FRAC_PI_2); b.boxr(Surface::Timber, c + t * Vec3::new(0.0, -1.35, h + 0.9), Vec3::new(2.9, 0.1, 0.12), t); b.boxr(Surface::Timber, c + t * Vec3::new(0.0, -1.5, h * 0.45), Vec3::new(3.3, 0.12, 0.13), t * Quat::from_rotation_y(0.6)) }
    crate::far::sheet(small.mesh(Surface::Thatch), 4, 6, true, |i, j| c + q * Vec3::new((j as f32 / 5.0 - 0.5) * 3.8, (i as f32 / 3.0 - 0.5) * 3.8, h + 2.6 + 0.9 * (1.0 - (i as f32 / 1.5 - 1.0).abs())));
    let (lo, hi) = (c + q * Vec3::new(0.0, 2.7, 0.0), c + q * Vec3::new(0.0, 1.6, h + 0.1));
    for e in [-0.3f32, 0.3] { tube(b.mesh(Surface::Timber), &[lo + q * Vec3::X * e, hi + q * Vec3::X * e], |_| 0.05, 5) }
    for k in 0..(h * 2.0) as i32 { small.boxr(Surface::Timber, lo.lerp(hi, (k as f32 + 0.5) / (h * 2.0)), Vec3::new(0.62, 0.06, 0.06), q) }
}

fn bandits(b: &mut Builder, small: &mut Builder, at: Mat4, r: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    // tents every which way, all but where you come in
    let cloths = [Surface::Thatch, Surface::Terracotta, Surface::Awning, Surface::Frame];
    for i in 0..5 {
        let a = 0.15 + i as f32 * 0.72 + 0.2 * hash(i, k, 2802);
        let o = Vec2::from_angle(a) * r * (0.60 + 0.08 * hash(i, k + 1, 2802));
        ridge(b, small, Mat4::from_rotation_translation(q * Quat::from_rotation_z(a - FRAC_PI_2 + 0.3 * (hash(i, k + 2, 2802) - 0.5)), v(o.x, o.y, 0.0)), 3.0 + hash(i, k + 3, 2802), 4.0, cloths[(i + k) as usize % 4], true);
    }
    fire(b, small, v(0.0, 0.0, 0.0), k % 2 == 0, k);
    loot(b, small, v(-r * 0.40, -r * 0.20, 0.0), k);
    loot(b, small, v(r * 0.12, r * 0.42, 0.0), k + 3);
    bone_heap(b, v(-r * 0.70, r * 0.10, 0.0), 1.0, k);
    lookout(b, small, v(r * 0.66, -r * 0.44, 0.0), q, 5.6);
    for (i, a) in [-2.5f32, -2.1, -1.02, -0.55].into_iter().enumerate() { let o = Vec2::from_angle(a) * r * 0.92; stakes(b, v(o.x, o.y, 0.0), q.to_scaled_axis().z + a + FRAC_PI_2, 3.4 + 0.5 * i as f32) }
    // a stolen cart with a wheel off, a line of washing, boards with faces on them
    b.boxr(Surface::Door, v(-r * 0.62, -r * 0.52, 0.7), Vec3::new(2.8, 1.5, 0.14), q * Quat::from_rotation_z(0.5) * Quat::from_rotation_x(0.26));
    for (x, y) in [(-1.1f32, 0.9f32), (1.1, 0.9), (0.0, -1.7)] { let o = v(-r * 0.62, -r * 0.52, 0.55) + q * Quat::from_rotation_z(0.5) * Vec3::new(x, y, if y < 0.0 { -0.5 } else { 0.0 }); let w: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; o + q * Quat::from_rotation_z(0.5) * if y < 0.0 { Vec3::new(a.cos() * 0.55, a.sin() * 0.55, 0.05) } else { Vec3::new(a.cos() * 0.55, 0.0, a.sin() * 0.55) } }).collect(); tube(b.mesh(Surface::Timber), &w, |_| 0.07, 6) }
    for s in [-1.0f32, 1.0] {
        let o = v(s * 3.4, -r * 0.95, 0.0);
        b.boxr(Surface::Timber, o + Vec3::Z * 1.4, Vec3::new(0.16, 0.16, 3.2), q);
        let mut head = Builder::new();
        skull(&mut head, Vec3::ZERO, 0.27);
        let mut own = Builder::new();
        crate::towns::put(&mut own, head, Mat4::from_rotation_translation(q, o + Vec3::Z * 3.0));
        bony(small, |b| crate::towns::put(b, own, Mat4::IDENTITY));
        plume(small, Surface::Terracotta, o + Vec3::Z * 2.7, (q * Vec3::new(s * 0.7, -0.2, -0.7)).normalize(), Vec3::Z, 1.1, 0.24, 0.1);
        b.boxr(Surface::Door, o + Vec3::Z * 1.6 - q * Vec3::Y * 0.12, Vec3::new(0.9, 0.08, 1.1), q * Quat::from_rotation_y(0.08 * s));
        small.boxr(Surface::Frame, o + Vec3::Z * 1.62 - q * Vec3::Y * 0.18, Vec3::new(0.62, 0.03, 0.8), q * Quat::from_rotation_y(0.05 * s));
        small.boxr(Surface::Timber, o + Vec3::Z * 1.72 - q * Vec3::Y * 0.20, Vec3::new(0.26, 0.03, 0.34), q);
    }
}

fn den(b: &mut Builder, small: &mut Builder, at: Mat4, r: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    for (i, (x, y, w, d)) in [(-0.52f32, 0.20f32, 6.4f32, 7.0f32), (0.54, 0.16, 6.0, 6.4), (0.0, 0.62, 7.4, 8.0)].into_iter().enumerate() { let o = Vec2::new(x, y) * r; hull_house(b, Mat4::from_rotation_translation(q * Quat::from_rotation_z(facing(o, Vec2::new(0.0, -0.2 * r))), v(o.x, o.y, 0.0)), w, d, (k + i as i32 * 3) as u32) }
    fire(b, small, v(0.0, -r * 0.10, 0.0), true, k);
    loot(b, small, v(-r * 0.36, -r * 0.42, 0.0), k);
    lookout(b, small, v(r * 0.60, -r * 0.42, 0.0), q, 7.5);
    bone_heap(b, v(-r * 0.72, -r * 0.16, 0.0), 1.2, k);
    black_flag(b, v(-4.0, -r * 0.86, 0.0), 9.0, 0.7);
    black_flag(b, v(4.0, -r * 0.86, 0.0), 9.0, 0.7);
    for s in [-1.0f32, 1.0] { stakes(b, v(s * r * 0.62, -r * 0.74, 0.0), q.to_scaled_axis().z + s * 0.6, 4.4); gun(b, Mat4::from_rotation_translation(q, v(s * 6.6, -r * 0.80, 0.0))) }
}

/// A pirates' town in place of a village by the harbour: hulls for houses, guns on the water, black flags, a fire.
pub fn haven(b: &mut Builder, small: &mut Builder, land: &Land, k: i32) {
    let t = crate::south::TOWN;
    let on = |x: f32, y: f32| land.on(t + Vec2::new(x, y));
    for (i, (x, y, w, d)) in [(-19.0f32, -14.0f32, 7.0f32, 8.6f32), (-24.0, 3.0, 8.8, 10.0), (-13.0, 20.0, 7.2, 8.4), (20.0, -12.0, 7.6, 9.0), (24.5, 6.0, 7.0, 8.0), (12.5, 21.5, 9.0, 10.4)].into_iter().enumerate() { hull_house(b, set(on(x, y), facing(Vec2::new(x, y), Vec2::ZERO)), w, d, (k + i as i32 * 5) as u32) }
    fire(b, small, on(-3.6, 1.0), true, k);
    loot(b, small, on(8.6, 3.4), k);
    loot(b, small, on(-9.6, -6.0), k + 2);
    lookout(b, small, on(-31.0, -20.0), Quat::IDENTITY, 9.0);
    lookout(b, small, on(33.0, -16.0), Quat::from_rotation_z(0.3), 7.0);
    for (i, x) in [-46.0f32, -37.0, 25.0, 34.0, 43.0].into_iter().enumerate() { gun(b, set(on(x, -44.0 + 2.0 * (i % 2) as f32), 0.0)); shot(small, on(x + 1.9, -41.5)) }
    for s in [-1.0f32, 1.0] {
        black_flag(b, on(s * 5.6, -30.0), 11.0, 0.8);
        // skulls either side of the way in, as big as a cart
        let o = on(s * 7.4, -36.0);
        b.boxr(Surface::Stone, o + Vec3::Z * 0.3, Vec3::new(3.0, 3.0, 1.6), Quat::IDENTITY);
        bone(b, o + Vec3::Z * 0.8, 1.35);
        for y in [-20.0f32, -10.0] { let o = on(s * 4.6, y); b.boxr(Surface::Timber, o + Vec3::Z * 1.2, Vec3::new(0.18, 0.18, 2.8), Quat::from_rotation_x(0.06 * s)); glow(small, o + Vec3::Z * 2.8, Vec3::new(0.24, 0.24, 0.34)); }
        palisade(b, on(s * 9.6, -31.0), on(s * 24.0, -27.0), 3.6, k + s as i32);
    }
    jaws(b, small, on(-4.4, -33.0), on(4.4, -33.0), 8.2);
    bone_heap(b, on(-12.5, -30.0), 1.5, k);
    bone_heap(b, on(29.5, -4.0), 1.7, k + 1);
    // a ring for settling arguments in, barrels to sit on
    let o = on(4.0, 11.0);
    let l: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; o + Vec3::new(a.cos() * 3.0, a.sin() * 3.0, 0.75) }).collect();
    rope(small, &l, 0.05);
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; b.boxr(Surface::Timber, o + Vec3::new(a.cos() * 3.0, a.sin() * 3.0, 0.4), Vec3::new(0.14, 0.14, 1.1), Quat::IDENTITY); if i % 2 == 0 { barrel(b, o + Vec3::new(a.cos() * 4.3, a.sin() * 4.3, 0.0)) } }
}

/// Bone the colour of bone, whatever the isle's own white is.
fn bony(b: &mut Builder, make: impl FnOnce(&mut Builder)) {
    let mut own = Builder::new();
    make(&mut own);
    for (s, _) in &mut own.parts { if matches!(s, Surface::Snow | Surface::PaleStone) { *s = Surface::Banner } }
    crate::towns::put(b, own, Mat4::IDENTITY);
}

fn bone(b: &mut Builder, c: Vec3, r: f32) {
    bony(b, |b| skull(b, c, r));
}

/// Two great ribs meeting over the way in, a skull hung where they cross.
fn jaws(b: &mut Builder, small: &mut Builder, l: Vec3, r: Vec3, tall: f32) {
    bony(b, |b| for (k, (a, o)) in [(l, r), (r, l)].into_iter().enumerate() {
        let mid = (a + o) / 2.0;
        // (from the top down)
        let line: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; let u = 1.0 - t; mid + (a - mid) * ((1.0 - u * u).max(0.0).sqrt() * 1.12 - 0.12 * t) + Vec3::Z * (tall * (u * FRAC_PI_2).sin().powf(0.8) - 0.6 * t) - (a - mid) * 0.10 * u }).collect();
        crate::bones::rib(b, &line, 0.62, k as i32 * 3 + 1);
    });
    let c = (l + r) / 2.0 + Vec3::Z * (tall - 1.9);
    for s in [-0.3f32, 0.3] { rope(small, &[c + Vec3::new(s, 0.0, 0.9), c + Vec3::new(s, 0.0, 2.0)], 0.04) }
    bony(b, |b| skull(b, c - Vec3::Z * 0.4, 0.62));
}

/// Old bones in a heap: ribs, knuckles, a skull or two on top.
fn bone_heap(b: &mut Builder, c: Vec3, r: f32, k: i32) {
    bony(b, |b| {
        for i in 0..some(16) {
            let (a, o) = (i as f32 * 2.4, r * (0.2 + 0.8 * hash(i, k, 2840)));
            let m = c + Vec3::new(a.cos() * o, a.sin() * o, 0.10 + 0.45 * (1.0 - o / r));
            let d = Vec3::new((a * 1.7).cos(), (a * 1.7).sin(), 0.25 * (hash(i, k + 1, 2840) - 0.4)) * (0.35 + 0.4 * hash(i, k + 2, 2840));
            tube(b.mesh(Surface::Snow), &[m - d, m + Vec3::Z * 0.08, m + d], |_| 0.055, 6);
            for e in [-1.0f32, 1.0] { for w in [-1.0f32, 1.0] { lump(b.mesh(Surface::Snow), m + d * e + Vec3::new(-d.y, d.x, 0.0).normalize() * w * 0.05, Vec3::splat(0.075), Quat::IDENTITY, 5, |_| 1.0) } }
        }
        for i in 0..4 { let a = i as f32 * 0.7 + k as f32 + 0.4; let m = c + Vec3::new(a.cos() * r * 0.5, a.sin() * r * 0.5, 0.05); tube(b.mesh(Surface::Snow), &[m, m + Vec3::new(a.cos() * 0.5, a.sin() * 0.5, 0.9), m + Vec3::new(a.cos() * 0.1, a.sin() * 0.1, 1.6)], |t| 0.08 - 0.05 * t, 6) }
        skull(b, c + Vec3::Z * 0.42, 0.26);
    });
}

// ---- Shops ----

/// What they sell: rum, blades, guns, charts, hats, curiosities, ink (tattoos), rope and tar.
pub const SHOPS: usize = 8;

/// A pirate's shop: a shack knocked up out of ship's timber, its front open over a counter (front -y), and what it sells laid out.
fn shop(b: &mut Builder, small: &mut Builder, at: Mat4, what: usize) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let k = what as i32;
    let (w, d) = (4.6f32, 3.2f32);
    // floor, back and sides in odd planks, posts, a plank roof with a patch of sail
    b.boxr(Surface::Timber, v(0.0, 0.0, -0.45), Vec3::new(w + 0.3, d + 0.3, 1.1), q);
    for i in 0..9 { let x = (i as f32 - 4.0) * 0.51; b.boxr(if (i + k) % 4 == 0 { Surface::Timber } else { Surface::Door }, v(x, d / 2.0, 1.45 + 0.10 * hash(i, k, 2841)), Vec3::new(0.48, 0.08, 2.9), q * Quat::from_rotation_y(0.03 * (hash(i, k + 1, 2841) - 0.5))) }
    for s in [-1.0f32, 1.0] {
        for i in 0..5 { let y = -0.55 + 0.51 * i as f32; b.boxr(if (i + k) % 3 == 0 { Surface::Timber } else { Surface::Door }, v(s * w / 2.0, y, 1.4), Vec3::new(0.08, 0.48, 2.8), q) }
        for (y, h) in [(-d / 2.0, 3.0f32), (d / 2.0, 3.5)] { b.boxr(Surface::Timber, v(s * w / 2.0, y, h / 2.0 - 0.2), Vec3::new(0.2, 0.2, h + 0.3), q * Quat::from_rotation_y(0.03 * s)) }
        glow(small, v(s * 1.9, -d / 2.0 - 0.15, 2.3), Vec3::new(0.12, 0.12, 0.17));
    }
    let slope = Quat::from_rotation_x(0.15);
    for i in 0..10 { let x = (i as f32 - 4.5) * 0.54; b.boxr(if (i * 3 + k) % 4 == 0 { Surface::Timber } else { Surface::Door }, v(x, -0.25, 3.22 + 0.03 * (i % 2) as f32), Vec3::new(0.52, d + 1.5 + 0.4 * hash(i, k, 2842), 0.07), q * slope) }
    let cloth = [Surface::Terracotta, Surface::Frame, Surface::Awning, Surface::Shutter][what % 4];
    crate::far::sheet(small.mesh(cloth), 5, 13, true, |i, j| { let (t, u) = (i as f32 / 4.0, j as f32 / 12.0 - 0.5); v(u * 4.9, -d / 2.0 - 0.3 - 1.5 * t, 2.85 - 0.75 * t - 0.14 * (u * PI * 5.0).cos().abs() * t) });
    for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(s * 2.3, -d / 2.0 - 1.7, 1.0), Vec3::new(0.1, 0.1, 2.4), q) }
    // the counter
    b.boxr(Surface::Door, v(-0.5, -d / 2.0 + 0.1, 0.98), Vec3::new(3.4, 0.8, 0.1), q);
    for i in 0..7 { b.boxr(if i % 3 == 1 { Surface::Timber } else { Surface::Door }, v(-1.95 + 0.485 * i as f32, -d / 2.0 - 0.2, 0.48), Vec3::new(0.46, 0.07, 0.95), q) }
    // a board over it all, with what they sell cut out and painted
    b.boxr(Surface::Timber, v(0.0, -d / 2.0 - 0.75, 3.75), Vec3::new(2.7, 0.12, 1.15), q * Quat::from_rotation_y(0.04 * (hash(k, 5, 2841) - 0.5)));
    for z in [3.2f32, 4.3] { b.boxr(Surface::Gold, v(0.0, -d / 2.0 - 0.78, z), Vec3::new(2.8, 0.14, 0.07), q) }
    let o = |x: f32, z: f32| v(x, -d / 2.0 - 0.86, 3.75 + z);
    let g = |x: f32, y: f32| v(-0.5 + x, -d / 2.0 + 0.1 + y, 1.03);
    let shelf = |b: &mut Builder, z: f32| b.boxr(Surface::Timber, v(0.0, d / 2.0 - 0.25, z), Vec3::new(4.2, 0.42, 0.06), q);
    let barrel_on = |b: &mut Builder, p: Vec3, r: f32| lathe(b.mesh(Surface::Door), Mat4::from_rotation_translation(q * Quat::from_rotation_x(FRAC_PI_2), p), &[(0.001, -r * 1.3), (r * 0.8, -r * 1.3), (r, 0.0), (r * 0.8, r * 1.3), (0.001, r * 1.3)], 10, false);
    match what % SHOPS {
        0 => {
            // rum: a mug on the board; casks racked at the back, bottles, mugs
            small.boxr(Surface::Gold, o(-0.05, 0.0), Vec3::new(0.5, 0.06, 0.6), q); small.boxr(Surface::Frame, o(-0.05, 0.34), Vec3::new(0.56, 0.08, 0.16), q); small.boxr(Surface::Gold, o(0.34, 0.0), Vec3::new(0.09, 0.05, 0.4), q);
            for (x, z) in [(-1.4f32, 0.45f32), (-0.5, 0.45), (0.4, 0.45), (1.3, 0.45), (-0.95, 1.2), (-0.05, 1.2), (0.85, 1.2), (-0.5, 1.95), (0.4, 1.95)] { barrel_on(b, v(x, d / 2.0 - 0.7, z), 0.42); small.boxr(Surface::Gold, v(x, d / 2.0 - 1.3, z - 0.2), Vec3::new(0.06, 0.16, 0.06), q) }
            for i in 0..some(9) { let p = g(-1.4 + 0.34 * i as f32, 0.12 * (i % 2) as f32); lathe(small.mesh([Surface::Leaf, Surface::Terracotta, Surface::Glass][i as usize % 3]), Mat4::from_translation(p), &[(0.07, 0.0), (0.07, 0.2), (0.025, 0.28), (0.025, 0.38)], 8, true) }
        }
        1 => {
            // blades: crossed swords; a rack of cutlasses, an anvil, a forge going
            for s in [-1.0f32, 1.0] { small.boxr(Surface::Iron, o(0.0, 0.02), Vec3::new(0.09, 0.05, 1.0), q * Quat::from_rotation_y(s * 0.8)); small.boxr(Surface::Gold, o(-s * 0.27, -0.26), Vec3::new(0.3, 0.07, 0.07), q * Quat::from_rotation_y(s * 0.8)) }
            for i in 0..8 { let x = -1.7 + 0.42 * i as f32; small.boxr(Surface::Iron, v(x, d / 2.0 - 0.12, 1.75), Vec3::new(0.07, 0.03, 1.0), q * Quat::from_rotation_y(0.12)); small.boxr(Surface::Gold, v(x - 0.07, d / 2.0 - 0.14, 1.24), Vec3::new(0.22, 0.09, 0.06), q); small.boxr(Surface::Timber, v(x - 0.08, d / 2.0 - 0.14, 1.12), Vec3::new(0.05, 0.05, 0.2), q) }
            b.boxr(Surface::Stone, v(1.5, 0.5, 0.5), Vec3::new(1.2, 1.2, 1.1), q); glow(small, v(1.5, 0.3, 1.12), Vec3::new(0.4, 0.4, 0.14)); b.boxr(Surface::Brick, v(1.5, 1.0, 2.6), Vec3::new(0.8, 0.6, 3.4), q);
            b.boxr(Surface::Timber, v(0.0, 0.1, 0.3), Vec3::new(0.5, 0.5, 0.7), q); b.boxr(Surface::Iron, v(0.0, 0.1, 0.76), Vec3::new(0.8, 0.26, 0.2), q); b.cone(Surface::Iron, v(-0.5, 0.1, 0.7), 0.12, 0.2, 6);
            for i in 0..5 { small.boxr(Surface::Iron, g(-1.3 + 0.6 * i as f32, 0.0) + Vec3::Z * 0.03, Vec3::new(0.5, 0.07, 0.03), q * Quat::from_rotation_z(0.5)) }
        }
        2 => {
            // guns: a pistol; muskets on the wall, kegs, shot in trays
            small.boxr(Surface::Iron, o(-0.1, 0.12), Vec3::new(0.9, 0.06, 0.13), q); small.boxr(Surface::Gold, o(0.38, -0.08), Vec3::new(0.2, 0.08, 0.5), q * Quat::from_rotation_y(-0.4));
            for i in 0..5 { let z = 1.2 + 0.34 * i as f32; small.boxr(Surface::Iron, v(-0.35, d / 2.0 - 0.12, z), Vec3::new(1.9, 0.05, 0.05), q); small.boxr(Surface::Timber, v(0.75, d / 2.0 - 0.12, z - 0.04), Vec3::new(0.8, 0.07, 0.13), q * Quat::from_rotation_y(0.08)) }
            for (x, z) in [(-1.7f32, 0.0f32), (-1.0, 0.0), (-1.35, 0.62), (1.6, 0.0)] { b.cyl(Surface::Door, v(x, d / 2.0 - 0.65, z), 0.3, 0.6, 10, true); for h in [0.12f32, 0.46] { b.cyl(Surface::Iron, v(x, d / 2.0 - 0.65, z + h), 0.315, 0.05, 10, false) } }
            for i in 0..some(24) { lump(small.mesh(Surface::Iron), g(-1.4 + 0.16 * (i % 8) as f32, -0.18 + 0.17 * (i / 8) as f32) + Vec3::Z * 0.06, Vec3::splat(0.07), Quat::IDENTITY, 5, |_| 1.0) }
            for i in 0..3 { small.boxr(Surface::Timber, g(0.5 + 0.4 * i as f32, 0.0) + Vec3::Z * 0.05, Vec3::new(0.12, 0.3, 0.07), q * Quat::from_rotation_z(0.4)); small.boxr(Surface::Iron, g(0.45 + 0.4 * i as f32, 0.18) + Vec3::Z * 0.06, Vec3::new(0.05, 0.3, 0.05), q * Quat::from_rotation_z(0.2)) }
        }
        3 => {
            // charts: a compass star; rolls in pigeonholes, one spread out, a globe
            for s in 0..4 { small.boxr(if s % 2 == 0 { Surface::Gold } else { Surface::Frame }, o(0.0, 0.0), Vec3::new(if s % 2 == 0 { 1.0 } else { 0.6 }, 0.06, 0.09), q * Quat::from_rotation_y(s as f32 * PI / 4.0)) }
            for z in [0.7f32, 1.3, 1.9] { shelf(b, z); for i in 0..some(10) { small.boxr(Surface::Frame, v(-1.8 + 0.4 * i as f32, d / 2.0 - 0.3, z + 0.12 + 0.1 * (i % 2) as f32), Vec3::new(0.13, 0.5, 0.13), q * Quat::from_rotation_y(0.6)) } }
            small.boxr(Surface::Frame, g(-0.7, 0.0) + Vec3::Z * 0.015, Vec3::new(1.2, 0.66, 0.02), q * Quat::from_rotation_z(0.06));
            for i in 0..5 { small.boxr(Surface::Terracotta, g(-1.1 + 0.2 * i as f32, 0.15 * (i as f32 * 1.9).sin()) + Vec3::Z * 0.035, Vec3::new(0.11, 0.03, 0.02), q * Quat::from_rotation_z(0.5)) }
            lump(small.mesh(Surface::Shutter), g(0.9, 0.0) + Vec3::Z * 0.42, Vec3::splat(0.27), Quat::IDENTITY, 11, |_| 1.0); small.boxr(Surface::Gold, g(0.9, 0.0) + Vec3::Z * 0.08, Vec3::new(0.3, 0.3, 0.12), q);
        }
        4 => {
            // hats: tricorns on pegs and heads, scarves
            let hat = |s: &mut Builder, p: Vec3, r: f32, c: Surface| { lump(s.mesh(c), p + Vec3::Z * r * 0.45, Vec3::new(r * 0.55, r * 0.55, r * 0.5), q, 7, |_| 1.0); lump(s.mesh(c), p + Vec3::Z * r * 0.12, Vec3::new(r, r, r * 0.16), q, 9, |d| 1.0 - 0.22 * ((d.y.atan2(d.x) * 1.5).cos().abs())); plume(s, Surface::Snow, p + q * Vec3::X * r * 0.5 + Vec3::Z * r * 0.4, (q * Vec3::new(0.7, 0.3, 0.9)).normalize(), Vec3::Z, r * 1.4, r * 0.25, 0.1) };
            hat(small, o(0.0, -0.22), 0.62, Surface::Iron);
            for z in [1.05f32, 1.75] { shelf(b, z); for i in 0..6 { hat(small, v(-1.7 + 0.68 * i as f32, d / 2.0 - 0.3, z + 0.04), 0.27, [Surface::Iron, Surface::Terracotta, Surface::Shutter, Surface::Door][(i as usize + (z > 1.5) as usize) % 4]) } }
            for i in 0..4 { let p = g(-1.2 + 0.75 * i as f32, 0.0); lump(small.mesh(Surface::Timber), p + Vec3::Z * 0.2, Vec3::new(0.13, 0.13, 0.2), q, 7, |_| 1.0); hat(small, p + Vec3::Z * 0.32, 0.26, [Surface::Terracotta, Surface::Iron, Surface::Gold, Surface::Shutter][i]) }
        }
        5 => {
            // curiosities: a skull; jars, bones, shells, a shark's jaw on the wall
            bony(small, |s| skull(s, o(0.0, -0.4), 0.30));
            for z in [0.85f32, 1.45] { shelf(b, z); for i in 0..some(8) { let r = 0.09 + 0.05 * hash(i, k, 2843); lathe(small.mesh([Surface::Glass, Surface::Terracotta, Surface::Leaf, Surface::Gold][i as usize % 4]), Mat4::from_translation(v(-1.75 + 0.5 * i as f32, d / 2.0 - 0.28, z + 0.03)), &[(r, 0.0), (r * 1.1, r * 1.6), (r * 0.5, r * 2.3), (r * 0.6, r * 2.7)], 9, true) } }
            let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; v(a.cos() * 0.75, d / 2.0 - 0.2, 2.35 + a.sin() * 0.42) }).collect();
            bony(small, |s| { tube(s.mesh(Surface::Snow), &ring, |_| 0.07, 6); for i in 0..16 { let a = i as f32 / 16.0 * TAU; s.cone(Surface::Snow, v(a.cos() * 0.62, d / 2.0 - 0.26, 2.35 + a.sin() * 0.30 - 0.05), 0.05, 0.16, 4) } });
            for i in 0..5 { lump(small.mesh([Surface::Gold, Surface::Frame, Surface::Terracotta][i % 3]), g(-1.3 + 0.62 * i as f32, 0.0) + Vec3::Z * 0.1, Vec3::new(0.17, 0.12, 0.1), q, 7, |d| 1.0 + 0.2 * (d.x * 9.0).sin()) }
        }
        6 => {
            // ink: an anchor; pictures to choose from, a chair, pots of colour
            small.boxr(Surface::Frame, o(0.0, 0.0), Vec3::new(0.09, 0.06, 0.8), q); small.boxr(Surface::Frame, o(0.0, 0.24), Vec3::new(0.44, 0.07, 0.08), q); for s in [-1.0f32, 1.0] { small.boxr(Surface::Frame, o(s * 0.2, -0.28), Vec3::new(0.46, 0.06, 0.09), q * Quat::from_rotation_y(-s * 0.7)) }
            for i in 0..10 { let (x, z) = (-1.7 + 0.8 * (i % 5) as f32, 1.35 + 0.75 * (i / 5) as f32); small.boxr(Surface::Frame, v(x, d / 2.0 - 0.1, z), Vec3::new(0.56, 0.04, 0.62), q * Quat::from_rotation_y(0.08 * (hash(i, 2, 2844) - 0.5))); lump(small.mesh([Surface::Iron, Surface::Terracotta, Surface::Shutter][i as usize % 3]), v(x, d / 2.0 - 0.14, z), Vec3::new(0.17, 0.03, 0.2), q, 7, |d| 1.0 + 0.35 * (d.z.atan2(d.x) * (3 + i % 3) as f32).sin()) }
            b.boxr(Surface::Door, v(0.9, 0.3, 0.5), Vec3::new(0.7, 0.7, 0.12), q); b.boxr(Surface::Door, v(0.9, 0.68, 0.95), Vec3::new(0.7, 0.1, 1.0), q); for (x, y) in [(0.6f32, 0.0f32), (1.2, 0.0), (0.6, 0.6), (1.2, 0.6)] { b.boxr(Surface::Timber, v(x, y, 0.25), Vec3::new(0.09, 0.09, 0.5), q) }
            for i in 0..7 { b.cyl([Surface::Terracotta, Surface::Shutter, Surface::Gold, Surface::Iron][i % 4], g(-1.3 + 0.4 * i as f32, 0.05), 0.08, 0.14, 8, true) }
        }
        _ => {
            // rope and tar: a coil; more coils, blocks, oars, pots
            for (r, n) in [(0.36f32, 14), (0.24, 12), (0.12, 9)] { rope(small, &(0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; o(a.cos() * r, a.sin() * r) }).collect::<Vec<_>>(), 0.05) }
            for i in 0..5 { let p = v(-1.7 + 0.8 * i as f32, d / 2.0 - 0.25, 1.9); for t in 0..3 { let r = 0.30 - 0.05 * t as f32; rope(small, &(0..=12).map(|j| { let a = j as f32 / 12.0 * TAU; p + q * Vec3::new(a.cos() * r * 0.75, -0.07 * t as f32, a.sin() * r * 1.3 - 0.2) }).collect::<Vec<_>>(), 0.045) } }
            for i in 0..4 { b.boxr(Surface::Timber, v(1.5 + 0.16 * i as f32, d / 2.0 - 0.5, 1.3), Vec3::new(0.07, 0.07, 2.6), q * Quat::from_rotation_x(-0.1)); b.boxr(Surface::Door, v(1.5 + 0.16 * i as f32, d / 2.0 - 0.38, 2.5), Vec3::new(0.05, 0.2, 0.7), q * Quat::from_rotation_x(-0.1)) }
            for i in 0..3 { lathe(b.mesh(Surface::Iron), Mat4::from_translation(v(-1.6 + 0.7 * i as f32, 0.7, 0.1)), &[(0.2, 0.0), (0.3, 0.2), (0.24, 0.42), (0.28, 0.46), (0.001, 0.4)], 10, false) }
            for i in 0..5 { lump(small.mesh(Surface::Timber), g(-1.2 + 0.6 * i as f32, 0.0) + Vec3::Z * 0.12, Vec3::new(0.16, 0.09, 0.13), q, 7, |_| 1.0); small.boxr(Surface::Iron, g(-1.2 + 0.6 * i as f32, 0.0) + Vec3::Z * 0.12, Vec3::new(0.05, 0.22, 0.05), q) }
        }
    }
    // something by the door
    barrel(b, v(1.75, -d / 2.0 - 0.8, 0.0));
    crate_box(b, v(-2.0, -d / 2.0 - 0.9, 0.36), 0.7, 0.3);
}

/// Where the shops are: isle, place, which way they look (a turn: 0 is south), what they sell.
pub const STANDS: [(usize, f32, f32, f32, usize); 27] = [
    // Cutlass Cay, Sawtooth, Tanglefoot
    (14, -9.6, -151.5, FRAC_PI_2, 0), (14, -9.6, -160.5, FRAC_PI_2, 1), (14, 9.8, -157.0, -FRAC_PI_2, 4), (14, -9.6, -168.5, FRAC_PI_2, 6),
    (8, -9.8, -130.0, FRAC_PI_2, 7), (8, 9.8, -131.0, -FRAC_PI_2, 2),
    (9, -9.4, -184.0, FRAC_PI_2, 5), (9, 9.4, -183.0, -FRAC_PI_2, 0), (9, -9.4, -193.0, FRAC_PI_2, 3),
    // Loftmoor
    (31, -10.8, -165.0, FRAC_PI_2, 3), (31, 10.8, -165.5, -FRAC_PI_2, 0), (31, -10.8, -158.0, FRAC_PI_2, 7), (31, 10.8, -158.0, -FRAC_PI_2, 2), (31, 14.6, -133.0, -FRAC_PI_2, 4),
    // Magpie Cross
    (33, -10.8, -165.0, FRAC_PI_2, 5), (33, 10.8, -165.5, -FRAC_PI_2, 1), (33, -10.8, -158.0, FRAC_PI_2, 4), (33, 10.8, -158.0, -FRAC_PI_2, 6), (33, 14.6, -133.0, -FRAC_PI_2, 0),
    // Flotsam
    (34, -9.8, -79.0, FRAC_PI_2, 0), (34, 9.8, -78.0, -FRAC_PI_2, 1), (34, -9.8, -66.0, FRAC_PI_2, 4), (34, 9.8, -65.0, -FRAC_PI_2, 2), (34, -9.8, -42.0, FRAC_PI_2, 6), (34, 9.8, -42.0, -FRAC_PI_2, 5), (34, -9.8, -33.0, FRAC_PI_2, 3), (34, 9.8, -33.0, -FRAC_PI_2, 7),
];

fn shops(b: &mut Builder, small: &mut Builder, land: &Land, n: usize) {
    for (_, x, y, turn, what) in STANDS.into_iter().filter(|s| s.0 == n) { shop(b, small, set(land.on(Vec2::new(x, y)) + Vec3::Z * 0.12, turn), what) }
}

// ---- Flotsam ----

/// How far out the raft goes, and how high it is.
const RAFT: f32 = 122.0;
const FLOOR: f32 = 1.72;
/// Where there's no raft: holes with the sea in them, to fish through.
const HOLES: [(Vec2, f32); 5] = [(Vec2::new(-32.0, -14.0), 5.0), (Vec2::new(30.0, -6.0), 5.0), (Vec2::new(-74.0, 48.0), 4.5), (Vec2::new(77.0, -45.0), 4.5), (Vec2::new(-76.0, -44.0), 4.5)];
/// The ships it's made of: where (from the middle), which way her bow lies, how long and broad, and what's left of her (from the bow back).
const HULKS: [(f32, f32, f32, f32, f32, f32); 18] = [
    (0.00, 34.00, 1.45, 70.00, 17.00, 1.00),
    (48.36, -90.94, -0.98, 54.00, 14.00, 0.75),
    (90.50, -52.25, -0.64, 56.00, 14.00, 1.00),
    (106.00, 0.00, 0.05, 52.00, 13.00, 0.62),
    (89.20, 51.50, 0.46, 58.00, 14.50, 1.00),
    (53.82, 89.57, 1.13, 54.00, 13.50, 0.80),
    (0.00, 106.00, 1.45, 60.00, 15.00, 1.00),
    (-53.05, 88.29, 2.16, 54.00, 13.50, 0.60),
    (-90.50, 52.25, 2.56, 58.00, 14.00, 1.00),
    (-106.00, 0.00, 3.24, 54.00, 14.00, 0.75),
    (-89.20, -51.50, 3.55, 56.00, 14.50, 1.00),
    (-49.06, -92.27, 4.27, 54.00, 13.50, 1.00),
    (57.10, -26.62, -0.28, 34.00, 10.00, 0.62),
    (59.20, 21.55, 0.25, 38.00, 11.00, 1.00),
    (26.62, 57.10, 1.13, 36.00, 10.50, 0.70),
    (-26.62, 57.10, 2.17, 36.00, 10.50, 1.00),
    (-59.20, 21.55, 2.69, 36.00, 10.50, 0.58),
    (-57.10, -26.62, 3.58, 34.00, 10.00, 1.00),
];
/// Their decks' height (the great one's is higher).
const TOPS: f32 = 4.6;
pub const GREAT: f32 = 5.6;

pub fn raft(p: Vec2) -> f32 {
    let a = p.y.atan2(p.x);
    // (square where the pier comes in; elsewhere it's the ships that make the edge)
    let out = RAFT + (-15.0 + 5.0 * (a * 3.0 + 1.0).sin() + 4.0 * (a * 7.0).sin()) * smooth(-0.95, -0.7, a.sin());
    HOLES.iter().map(|(c, r)| p.distance(*c) - r).fold(out - p.length(), f32::min)
}

pub fn raft_height(p: Vec2) -> f32 {
    FLOOR + (raft(p) * 2.4).clamp(-11.5, 0.0)
}

/// How wide a hull is from its middle at `u` (-1 her stern, 1 her stem), and how high her side is there.
fn beam_at(u: f32, beam: f32) -> f32 {
    beam / 2.0 * if u > 0.0 { (1.0 - u.powf(2.5)).max(0.0) } else { 1.0 - 0.26 * u * u }
}

/// One of the ships: hull, deck, what's left of her masts, a cabin with lights in it, a plank up to her side.
fn hulk(b: &mut Builder, small: &mut Builder, at: Mat4, long: f32, beam: f32, left: f32, deck: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    // (all there from the stem back to here)
    let back = 1.0 - 2.0 * left;
    // (planks go down on the middle's side)
    let side_in = -1.0f32;
    let gate = if left < 0.9 { 0.35 } else { 0.05 } * long / 2.0;
    let sheer = |u: f32| deck + 1.05 + long * 0.045 * u * u * u.abs();
    let n = (long * left / if crate::low() { 1.7 } else { 0.9 }) as usize;
    let rows = if crate::low() { 7 } else { 12 };
    for s in [-1.0f32, 1.0] {
        crate::far::sheet(b.mesh(Surface::Timber), rows, n + 1, true, |i, j| {
            let (t, u) = (i as f32 / (rows - 1) as f32, back + (1.0 - back) * j as f32 / n as f32);
            let y = u * long / 2.0;
            let top = if s == side_in && (y - gate).abs() < 2.2 { deck + 0.02 } else { sheer(u) };
            let lap = 0.05 * (t * (rows - 1) as f32 * 0.5).fract();
            v(s * (beam_at(u, beam) * (t * FRAC_PI_2).sin().powf(0.62) + lap), y + 0.05 * long * u.max(0.0).powi(3) * t, -2.4 + (top + 2.4) * (1.0 - (t * FRAC_PI_2).cos()).powf(0.9))
        });
        // the rail along the top, a wale below it
        for (z, w) in [(0.05f32, 0.17f32), (-1.3, 0.14)] {
            for (a, e) in [(back, gate * 2.0 / long - 0.075), (gate * 2.0 / long + 0.075, 0.985)] {
                let (a, e) = if s == side_in { (a, e) } else if a == back { (back, 0.985) } else { continue };
                if e <= a { continue }
                tube(b.mesh(Surface::Door), &(0..=12).map(|i| { let u = a + (e - a) * i as f32 / 12.0; v(s * (beam_at(u, beam) + 0.08), u * long / 2.0 + 0.05 * long * u.max(0.0).powi(3), sheer(u) + z) }).collect::<Vec<_>>(), |_| w, 6);
            }
        }
    }
    // planks across her deck
    let step = if crate::low() { 1.1 } else { 0.55 };
    let m = (long * left / step) as i32;
    for i in 0..m {
        let u = back + (i as f32 + 0.5) * step * 2.0 / long;
        let w = beam_at(u, beam) * 0.97;
        if w < 0.4 { continue }
        b.boxr(if (i + k) % 7 == 0 { Surface::Door } else { Surface::Timber }, v(0.0, u * long / 2.0, deck - 0.08), Vec3::new(w * 2.0, step - 0.03, 0.16), q);
    }
    // her stem, and a spar out over it
    tube(b.mesh(Surface::Timber), &[v(0.0, long * 0.50, -1.6), v(0.0, long * 0.545, deck * 0.6), v(0.0, long * 0.55, deck + 2.2 + long * 0.03)], |_| 0.32, 7);
    tube(b.mesh(Surface::Timber), &[v(0.0, long * 0.44, deck + 0.9), v(0.0, long * (0.62 + 0.1 * hash(k, 1, 2810)), deck + 3.4)], |t| 0.28 - 0.14 * t, 7);
    if left < 0.95 {
        // broken off: her ribs stand out where the rest of her was
        for i in 0..6 {
            let u = back - 0.05 * (i as f32 + 0.6);
            for s in [-1.0f32, 1.0] {
                let tall = 0.35 + 0.65 * hash(i, k + s as i32, 2811);
                tube(b.mesh(Surface::Timber), &(0..=6).map(|j| { let t = tall * j as f32 / 6.0; v(s * beam_at(u.max(-1.0), beam) * (t * FRAC_PI_2).sin().powf(0.62), u * long / 2.0, -2.4 + (deck + 3.4) * (1.0 - (t * FRAC_PI_2).cos()).powf(0.9)) }).collect::<Vec<_>>(), |t| 0.24 - 0.10 * t, 6);
            }
        }
        b.boxr(Surface::Timber, v(0.0, (back - 0.16) * long / 2.0, -0.2), Vec3::new(0.5, long * 0.18, 0.5), q);
    } else {
        // her stern: a cabin under a quarterdeck, windows across the back of it, lanterns
        let (y0, y1) = (-long * 0.5, -long * 0.27);
        let w = beam_at(-0.8, beam) * 1.80;
        let mid = (y0 + y1) / 2.0;
        b.boxr(Surface::Door, v(0.0, mid, deck + 1.35), Vec3::new(w, y1 - y0, 2.7), q);
        b.boxr(Surface::Timber, v(0.0, mid, deck + 2.8), Vec3::new(w + 0.7, y1 - y0 + 0.7, 0.22), q);
        b.boxr(Surface::Shutter, v(0.0, y1 + 0.05, deck + 1.1), Vec3::new(1.2, 0.16, 2.1), q);
        for x in [-0.3f32, 0.3] { b.boxr(Surface::LitGlass, v(x * w, y1 + 0.05, deck + 1.5), Vec3::new(0.9, 0.12, 0.9), q) }
        for i in 0..5 { let x = (i as f32 - 2.0) * w * 0.19; b.boxr(Surface::LitGlass, v(x, y0 - 0.06, deck + 1.5), Vec3::new(w * 0.13, 0.12, 1.2), q); b.boxr(Surface::Gold, v(x, y0 - 0.09, deck + 0.8), Vec3::new(w * 0.17, 0.14, 0.12), q) }
        for s in [-1.0f32, 1.0] { glow(small, v(s * w * 0.42, y0 - 0.3, deck + 3.9), Vec3::new(0.28, 0.28, 0.4)); b.boxr(Surface::Iron, v(s * w * 0.42, y0 - 0.3, deck + 3.2), Vec3::new(0.08, 0.08, 1.0), q); tube(b.mesh(Surface::Timber), &[v(s * w * 0.5, y0, deck + 3.7), v(s * w * 0.5, y1, deck + 3.7)], |_| 0.08, 5); for i in 0..5 { b.boxr(Surface::Timber, v(s * w * 0.5, y0 + (y1 - y0) * i as f32 / 4.0, deck + 3.3), Vec3::new(0.12, 0.12, 0.9), q) } }
    }
    // masts: snapped off short, a yard hanging, rags of sail
    let up = |u: f32, h: f32, lean: f32, i: i32| (v(0.0, u * long / 2.0, deck - 0.3), v(lean, u * long / 2.0 + lean * 0.6, deck + h), i);
    let mut masts = vec![up(0.42, long * (0.20 + 0.16 * hash(k, 2, 2812)), 0.7, 0)];
    if left > 0.6 { masts.push(up(0.0 - 0.12, long * (0.26 + 0.24 * hash(k, 3, 2812)), -0.9, 1)) }
    for (foot, head, i) in masts {
        tube(b.mesh(Surface::Timber), &[foot, (foot + head) / 2.0, head], |t| long * (0.0095 - 0.003 * t), 9);
        for j in 0..4 { let a = j as f32 * 1.57 + 0.4; b.cone(Surface::Timber, head + Vec3::new(a.cos(), a.sin(), 0.0) * 0.12 - Vec3::Z * 0.1, 0.11, 0.7 + 0.5 * hash(j, k, 2813), 4) }
        let y = foot.lerp(head, 0.74);
        let dir = q * Quat::from_rotation_z(0.3 * (hash(k, i, 2814) - 0.5)) * Quat::from_rotation_y(0.34 * (hash(k, i + 3, 2814) - 0.4));
        let half = beam * 0.62;
        tube(b.mesh(Surface::Timber), &[y - dir * Vec3::X * half, y + dir * Vec3::X * half], |_| 0.17, 7);
        let drop = foot.distance(head) * 0.52;
        for s in 0..4 {
            // (torn in strips)
            if hash(s, k * 3 + i, 2815) < 0.28 { continue }
            let (x0, x1) = (-0.9 + 0.46 * s as f32, -0.9 + 0.46 * s as f32 + 0.40);
            let l = drop * (0.45 + 0.55 * hash(s, k + i, 2816));
            crate::far::sheet(small.mesh([Surface::Frame, Surface::Thatch, Surface::Terracotta][(k + i) as usize % 3]), 7, 4, true, |r, j| { let (t, u) = (r as f32 / 6.0, j as f32 / 3.0); let x = x0 + (x1 - x0) * (u + 0.35 * t * t * (u - 0.5) * -1.0); y + dir * Vec3::new(x * half, 0.7 * (t * 2.6).sin() + 0.2 * (u * 5.0 + t * 4.0).sin(), 0.0) - Vec3::Z * l * t * if j == 1 { 1.0 } else { 0.86 } });
        }
        if i == 1 && k % 3 == 0 { black_flag(b, head - Vec3::Z * 0.4, 6.0, 0.8) }
        for s in [-1.0f32, 1.0] { rope(small, &[head - Vec3::Z, foot + q * Vec3::new(s * beam * 0.42, -1.0, 1.1)], 0.04) }
    }
    // up to her deck: a plank from the raft
    let w = beam_at(gate * 2.0 / long, beam);
    let run = (deck - DECK) * 3.2;
    boards(b, v(side_in * (w + run + 0.5), gate, DECK - 0.10), v(side_in * (w - 0.3), gate, deck + 0.02), 1.9, 0.6);
    // guns still at her ports, stores on her deck
    for i in 0..(long / 13.0) as i32 { let y = (0.5 - 0.22 * i as f32) * long / 2.0; if y * 2.0 / long < back + 0.12 || (y - gate).abs() < 3.4 || y < -long * 0.22 { continue } let w = beam_at(y * 2.0 / long, beam); gun(b, Mat4::from_rotation_translation(q * Quat::from_rotation_z(-side_in * FRAC_PI_2), v(-side_in * (w - 1.7), y, deck))) }
    if left > 0.6 { barrel(b, v(-side_in * 1.4, long * 0.12, deck)); crate_box(b, v(-side_in * 0.4, long * 0.13, deck + 0.4), 0.8, 0.3) }
}

/// Something of where a hulk's deck can be stood on, and how high it is.
#[cfg(test)]
pub fn decks() -> Vec<(Vec2, Vec2, Vec2, f32)> {
    HULKS.iter().enumerate().map(|(k, h)| {
        let (long, beam, left, deck) = (h.3, h.4, h.5, if k == 0 { GREAT } else { TOPS });
        let s = -1.0f32;
        let gate = if left < 0.9 { 0.35 } else { 0.05 } * long / 2.0;
        let w = beam_at(gate * 2.0 / long, beam);
        let p = |x: f32, y: f32| Vec2::new(h.0, h.1) + Vec2::from_angle(h.2).rotate(Vec2::new(x, y));
        (p(s * (w + (deck - DECK) * 3.2 + 0.8), gate), p(s * (w - 0.6), gate), p(s * 1.0, gate), deck)
    }).collect()
}

pub fn flotsam(p: &mut Place, land: &Land) {
    p.bony = true;
    let (mut b, mut small) = (Builder::new(), Builder::new());
    // the raft: decks, doors, hatch covers and hull sides, laid anyhow and lashed
    let cell = 6.0f32;
    let n = (RAFT * 1.12 / cell) as i32;
    for i in -n..=n { for j in -n..=n {
        let c = Vec2::new(i as f32, j as f32) * cell + Vec2::new(hash(i, j, 2820) - 0.5, hash(i, j, 2821) - 0.5) * 0.8;
        if raft(c) < 0.8 { continue }
        let k = i * 41 + j;
        let q = Quat::from_rotation_z(if hash(i, j, 2822) < 0.5 { 0.0 } else { FRAC_PI_2 } + (hash(i, j, 2823) - 0.5) * 0.14);
        let s = match hash(i, j, 2824) { h if h < 0.07 => Surface::Shutter, h if h < 0.12 => Surface::Timber, _ => Surface::Door };
        let planks = if crate::low() { 3 } else { 7 };
        let z = DECK - 0.09 + 0.05 * hash(i, j, 2825);
        for l in 0..planks { let x = ((l as f32 + 0.5) / planks as f32 - 0.5) * (cell + 0.5); b.boxr(if hash(k, l, 2826) < 0.12 { Surface::Timber } else { s }, c.extend(z + 0.012 * hash(k, l, 2827)) + q * Vec3::X * x, Vec3::new((cell + 0.5) / planks as f32 - 0.05, cell + 0.5, 0.15), q) }
        if hash(i, j, 2828) < 0.16 && land.road(c).0 > 4.0 { let r: Vec<Vec3> = (0..=8).map(|e| { let a = e as f32 / 8.0 * TAU; c.extend(z + 0.12) + Vec3::new(a.cos() * 0.45, a.sin() * 0.45, 0.02 * e as f32) }).collect(); rope(&mut small, &r, 0.06) }
    } }
    // the edge: casks, spars and broken masts lashed round it, and what's come loose
    for i in 0..some(230) {
        let a = i as f32 / some(230) as f32 * TAU;
        let d = Vec2::from_angle(a);
        let r = (0..70).map(|k| 92.0 + 0.5 * k as f32).find(|r| raft(d * *r) < 0.0).unwrap_or(RAFT);
        if d.y < -0.94 { continue }
        let q = (d * (r + 0.4 + 1.6 * hash(i, 1, 2830))).extend(0.15);
        let t = Quat::from_rotation_z(a + FRAC_PI_2 + 0.5 * (hash(i, 2, 2830) - 0.5));
        match i % 5 {
            0 | 2 => lathe(b.mesh(Surface::Door), Mat4::from_rotation_translation(t * Quat::from_rotation_y(FRAC_PI_2), q), &[(0.001, -0.65), (0.42, -0.65), (0.54, 0.0), (0.42, 0.65), (0.001, 0.65)], 10, false),
            1 => tube(b.mesh(Surface::Timber), &[q - t * Vec3::X * 3.6, q + t * Vec3::X * 3.6 + Vec3::Z * 0.3], |_| 0.26, 7),
            3 => b.boxr(Surface::Door, q + Vec3::Z * 0.1, Vec3::new(2.6, 1.6, 0.16), t * Quat::from_rotation_x(0.2)),
            _ => crate_box(&mut b, q, 0.9, a),
        }
    }
    for (k, h) in HULKS.iter().enumerate() {
        let list = if k == 0 { 0.0 } else { 0.05 * (hash(k as i32, 1, 2831) - 0.5) };
        hulk(&mut b, &mut small, Mat4::from_rotation_translation(Quat::from_rotation_z(h.2) * Quat::from_rotation_y(list), Vec3::new(h.0, h.1, 0.0)), h.3, h.4, h.5, if k == 0 { GREAT } else { TOPS }, k as i32);
    }
    // what keeps it where it is: four chains as thick as a man, down to anchors nobody's ever seen
    for i in 0..4 {
        let a = FRAC_PI_2 * i as f32 + 0.8;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let from = d * 109.0 + Vec3::Z * 2.4;
        for l in 0..11 { let q = from + d * 1.25 * l as f32 - Vec3::Z * (0.9 * l as f32 + 0.02 * (l * l) as f32); let t = Quat::from_rotation_z(a) * Quat::from_rotation_y(0.62) * Quat::from_rotation_x(if l % 2 == 0 { 0.0 } else { FRAC_PI_2 }); let ring: Vec<Vec3> = (0..=10).map(|e| { let w = e as f32 / 10.0 * TAU; q + t * Vec3::new(w.cos() * 1.05, w.sin() * 0.55, 0.0) }).collect(); tube(b.mesh(Surface::Iron), &ring, |_| 0.19, 6) }
        lathe(b.mesh(Surface::Iron), Mat4::from_translation((d * 106.5).with_z(DECK)), &[(0.9, 0.0), (0.7, 0.3), (0.5, 0.9), (0.8, 1.2), (0.001, 1.3)], 12, false);
    }
    // a town on it, under hulls turned over
    for (i, (x, y, w, d)) in [(-17.0f32, -74.0f32, 7.4f32, 9.0f32), (18.0, -72.0, 7.0, 8.4), (-22.0, -52.0, 8.2, 10.0), (22.0, -50.0, 7.2, 8.6), (0.0, 64.0, 7.6, 9.0), (-13.0, 82.0, 7.0, 8.0), (13.0, 81.0, 7.0, 8.2), (-39.0, -50.0, 7.0, 8.4), (38.0, -48.0, 6.8, 8.0)].into_iter().enumerate() { let c = Vec2::new(x, y); let to = if y > 0.0 { Vec2::new(0.0, 34.0) } else { Vec2::new(0.0, y - 4.0) }; hull_house(&mut b, set(c.extend(DECK), facing(c, to)), w, d, 40 + i as u32 * 3) }
    let on = |x: f32, y: f32| Vec3::new(x, y, DECK);
    fire(&mut b, &mut small, on(-5.6, -58.0), true, 3);
    loot(&mut b, &mut small, on(9.0, -54.0), 1);
    loot(&mut b, &mut small, on(-29.0, 14.0), 4);
    loot(&mut b, &mut small, on(26.0, 13.0), 2);
    lookout(&mut b, &mut small, on(13.0, -88.0), Quat::from_rotation_z(0.2), 8.0);
    lookout(&mut b, &mut small, on(-22.0, -33.0), Quat::from_rotation_z(0.8), 11.0);
    for s in [-1.0f32, 1.0] { black_flag(&mut b, on(s * 4.6, -104.0), 11.0, 0.8); let o = on(s * 7.0, -92.0); b.boxr(Surface::Door, o + Vec3::Z * 0.5, Vec3::new(2.8, 2.8, 1.0), Quat::IDENTITY); bone(&mut b, o + Vec3::Z * 1.0, 1.3); for y in [-84.0f32, -70.0, -46.0, -30.0] { let o = on(s * 4.4, y); b.boxr(Surface::Timber, o + Vec3::Z * 1.3, Vec3::new(0.18, 0.18, 2.7), Quat::IDENTITY); glow(&mut small, o + Vec3::Z * 2.8, Vec3::new(0.24, 0.24, 0.34)) } }
    // heaps of what came off the ships: spars, ribs, hull sides, a boat keel up
    let clear = |q: Vec2, r: f32| raft(q) > r + 1.0 && q.x.abs() > 8.0 + r && !HULKS.iter().any(|h| { let d = Vec2::from_angle(-h.2).rotate(q - Vec2::new(h.0, h.1)); d.x > -h.4 / 2.0 - 14.5 - r && d.x < h.4 / 2.0 + 1.5 + r && d.y.abs() < h.3 * 0.62 + r }) && HOLES.iter().all(|(c, e)| c.distance(q) > e + r + 3.0);
    let mut heaps: Vec<Vec2> = vec![Vec2::new(17.0, -72.0), Vec2::new(-17.0, -74.0), Vec2::new(22.0, -50.0), Vec2::new(-22.0, -52.0), Vec2::new(-39.0, -50.0), Vec2::new(38.0, -48.0), Vec2::new(-29.0, 14.0), Vec2::new(26.0, 13.0), Vec2::new(13.0, -88.0), Vec2::new(-22.0, -33.0), Vec2::new(30.0, -14.0), Vec2::new(0.0, 64.0), Vec2::new(0.0, 82.0), Vec2::new(-10.0, -79.0), Vec2::new(10.0, -78.0), Vec2::new(-10.0, -66.0), Vec2::new(10.0, -65.0), Vec2::new(-10.0, -42.0), Vec2::new(10.0, -42.0), Vec2::new(-10.0, -33.0), Vec2::new(10.0, -33.0), Vec2::new(9.0, -54.0), Vec2::new(-5.6, -58.0)];
    let kept = heaps.len();
    for i in 0..900 {
        let q = Vec2::new(hash(i, 1, 2834) - 0.5, hash(i, 2, 2834) - 0.5) * 200.0;
        if heaps.len() >= kept + 16 || !clear(q, 3.4) || heaps.iter().any(|h| h.distance(q) < 11.0) { continue }
        heaps.push(q);
        let t = Quat::from_rotation_z(i as f32);
        let c = on(q.x, q.y);
        for j in 0..7 { let a = j as f32 * 0.9 + 0.5 * hash(j, i, 2835); let l = 3.0 + 3.0 * hash(j, i + 1, 2835); let d = t * Vec3::new(a.cos(), a.sin(), 0.0); tube(b.mesh(Surface::Timber), &[c + d * 2.6 - Vec3::Z * 0.2, c - d * (l - 2.6).max(0.4) * 0.5 + Vec3::Z * l * 0.62], |_| 0.17, 6) }
        for j in 0..5 { let a = j as f32 * 1.3 + 0.7; b.boxr(if j % 2 == 0 { Surface::Door } else { Surface::Timber }, c + t * Vec3::new(a.cos() * 1.5, a.sin() * 1.5, 0.7), Vec3::new(2.8, 1.5, 0.14), t * Quat::from_rotation_z(a) * Quat::from_rotation_y(0.7)) }
        if i % 2 == 0 { crate::far::sheet(b.mesh(Surface::Timber), 7, 9, true, |r, k| { let (a, u) = (r as f32 / 6.0 * PI, k as f32 / 4.0 - 1.0); let w = 1.5 * (1.0 - u * u * u * u * 0.9); c + t * Vec3::new(a.cos() * w, u * 3.2, a.sin() * w * 0.95 + 1.1) }) }
        if i % 3 == 0 { crate::far::sheet(small.mesh(Surface::Frame), 5, 6, true, |r, k| { let (u, w) = (r as f32 / 4.0 - 0.5, k as f32 / 5.0 - 0.5); c + t * Vec3::new(u * 4.4, w * 3.4, 1.9 - 2.4 * (u * u + w * w) + 0.16 * (u * 9.0 + w * 7.0).sin()) }) }
    }
    jaws(&mut b, &mut small, on(-5.2, -107.5), on(5.2, -107.5), 8.6);
    for (i, (x, y)) in [(-14.0f32, -98.0f32), (15.0, 58.0), (-30.0, 0.0), (36.0, 8.0)].into_iter().enumerate() { bone_heap(&mut b, on(x, y), 1.7, i as i32 + 9) }
    // rails and rods at the holes in it
    for (c, r) in HOLES { for i in 0..12 { let a = i as f32 / 12.0 * TAU; let q = c + Vec2::from_angle(a) * (r + 1.3); if i % 4 == 1 { tube(small.mesh(Surface::Timber), &[on(q.x, q.y) + Vec3::Z * 0.3, (c + Vec2::from_angle(a) * (r * 0.5)).extend(3.6)], |t| 0.05 - 0.03 * t, 5); barrel(&mut b, on(q.x + a.cos() * 0.8, q.y + a.sin() * 0.8)) } b.boxr(Surface::Timber, on(q.x, q.y) + Vec3::Z * 0.4, Vec3::new(0.14, 0.14, 1.1), Quat::IDENTITY) } }
    for i in 0..some(60) { let q = Vec2::new(hash(i, 1, 2833) - 0.5, hash(i, 2, 2833) - 0.5) * 190.0; if raft(q) < 5.0 || q.x.abs() < 7.0 || HULKS.iter().any(|h| { let d = Vec2::from_angle(-h.2).rotate(q - Vec2::new(h.0, h.1)); d.x.abs() < h.4 / 2.0 + 14.0 && d.y.abs() < h.3 * 0.62 }) { continue } if i % 3 == 0 { barrel(&mut b, on(q.x, q.y)) } else { crate_box(&mut b, on(q.x, q.y) + Vec3::Z * 0.42, 0.85, i as f32) } }
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
}
