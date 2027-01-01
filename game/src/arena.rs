//! The Roar (Jacob, Dec 31, 2026: "Make one of the islands a giant stadium where they have like battles and stuff like that. Just make the whole
//! island just a big old stadium"): an isle of the West Sea that's nothing but an arena. Seats in fifty rows round a floor of sand, open to the
//! south where the gate is; three fights at a time down on the sand, one after another all day. (Nobody can hurt the captain yet, nor the
//! captain them: they're to be watched.)

use crate::body::{self, Doing, Figure, Fight};
use crate::isles::ISLES;
use crate::land::{fbm, hash, smooth, Land};
use crate::place::Place;
use crate::settle::{barrel, crate_box, facing, grow, rocks, set};
use crate::sky::{glow, lathe, lump, rope, stand, tube};
use crate::south::floats;
use crate::towns::{bunting, flags, lamp, pole, seat, stall};
use glam::{Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const ROAR: usize = 44;
/// The middle of the sand, how high it is, and how far across from it: the wall round it, the walk over that, the last row, the outer wall.
pub const MID: Vec2 = Vec2::new(0.0, 44.0);
pub const FLOOR: f32 = 3.6;
const RING: f32 = 58.0;
const WALK: f32 = 62.0;
const ROWS: i32 = 50;
/// Each row's rise and its run.
const UP: f32 = 0.9;
const RUN: f32 = 1.5;
/// How high the walk over the ring is, and the gap in the south (half of it).
pub const FIRST: f32 = FLOOR + 5.0;
const GAP: f32 = 9.0;
const TOP: f32 = WALK + ROWS as f32 * RUN;
const WALL: f32 = TOP + 9.0;
/// How high the last row is, and the wall behind it.
pub const LAST: f32 = FIRST + ROWS as f32 * UP;
const RIM: f32 = LAST + 9.0;
/// The stairs up the seats: how many, and how wide.
const STAIRS: i32 = 12;

pub fn shore(p: Vec2) -> f32 {
    let a = p.y.atan2(p.x);
    let free = smooth(-0.92, -0.55, a.sin());
    236.0 * (1.0 + free * (0.03 * (2.0 * a + 1.0).sin() + 0.03 * (5.0 * a).sin())) + (fbm(p / 25.0, 6000) - 0.5) * (16.0 * free + 6.0) - p.length() + 6.0 * free
}

pub fn height(p: Vec2, d: f32) -> f32 {
    let beach = if d < 0.0 { (d * 0.16).max(-22.0) } else { 3.0 * (1.0 - (-d / 17.0).exp()) };
    beach + smooth(10.0, 50.0, d) * 1.6 * fbm(p / 30.0, 6001)
}

pub fn colour(p: Vec2, c: Vec3, fine: f32, grain: f32) -> Vec3 {
    let v = Vec3::new;
    let r = p.distance(MID);
    // the sand raked in rings, the sun of the place drawn in red and white in the middle of it
    let rake = (r * 5.0 + fine * 2.0).sin() * 0.5 + 0.5;
    let sand = v(0.90, 0.68, 0.42).lerp(v(0.98, 0.82, 0.58), rake * 0.6 + grain * 0.4);
    let a = (p - MID).to_angle();
    let sun = (r < 7.0) as i32 as f32 * 0.9 + ((10.0..22.0).contains(&r) && (a * 8.0).sin() > 0.35 + (r - 10.0) / 14.0) as i32 as f32 * 0.8 + ((26.0..27.4).contains(&r)) as i32 as f32 * 0.8;
    let sand = sand.lerp(v(0.62, 0.16, 0.10), sun * (0.6 + 0.3 * fine));
    // flags all round outside
    let i = (p / 2.2).floor();
    let e = (p / 2.2 - i - 0.5).abs().max_element();
    let laid = v(0.84, 0.72, 0.54) * (0.82 + 0.22 * hash(i.x as i32, i.y as i32, 6002)) * (1.0 - 0.28 * smooth(0.43, 0.49, e));
    c.lerp(laid, smooth(174.0, 168.0, r).max(smooth(7.0, 5.0, p.x.abs()) * (p.y < -90.0) as i32 as f32)).lerp(sand, smooth(RING + 1.5, RING, r).max(smooth(GAP + 1.0, GAP, p.x.abs()) * (p.y < 0.0 && p.y > -100.0) as i32 as f32))
}

/// A line of (how far out, how high) carried round from one side of the gap to the other.
fn round(b: &mut Builder, s: Surface, line: &[(f32, f32)], n: usize) {
    crate::far::sheet(b.mesh(s), line.len(), n + 1, true, |i, j| {
        let (r, z) = line[i];
        let off = (GAP / r).asin();
        let a = -FRAC_PI_2 + off + (TAU - 2.0 * off) * j as f32 / n as f32;
        (MID + Vec2::from_angle(a) * r).extend(z)
    });
}

/// How high the seats are, so far out.
fn seats(r: f32) -> f32 {
    if r < WALK { FIRST } else { FIRST + UP * ((r - WALK) / RUN).floor().min(ROWS as f32 - 1.0) }
}

/// Which way each stair runs (the gap's own way, south, has none).
fn stairs() -> impl Iterator<Item = f32> {
    (0..STAIRS).map(|i| -FRAC_PI_2 + (i as f32 + 0.5) / STAIRS as f32 * TAU)
}

const DYES: [[f32; 3]; 6] = [[0.80, 0.16, 0.10], [0.92, 0.84, 0.66], [0.10, 0.42, 0.48], [0.90, 0.56, 0.10], [0.28, 0.40, 0.14], [0.42, 0.18, 0.46]];

pub fn build(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let st = crate::west::stone(crate::isles::Kind::Arena);
    let low = crate::low();
    let n = if low { 72 } else { 120 };
    let c = MID.extend(0.0);
    let way = |a: f32| Vec3::new(a.cos(), a.sin(), 0.0);
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let clear = |a: f32, r: f32, wide: f32| (a.cos() * r).abs() > GAP + wide || a.sin() > 0.0;
    // the ring's wall, its parapet, the walk; then the rows, a seat and a step each; the wall behind
    let mut line = vec![(RING, FLOOR - 1.5), (RING, FIRST + 1.05), (RING + 0.7, FIRST + 1.05), (RING + 0.7, FIRST), (WALK, FIRST)];
    for i in 0..ROWS { let (r, z) = (WALK + RUN * i as f32, FIRST + UP * i as f32); line.extend([(r + 0.9, z), (r + 0.9, z + 0.45), (r + RUN, z + 0.45), (r + RUN, z + UP)]) }
    round(&mut b, Surface::PaleStone, &line, n);
    round(&mut b, Surface::Stone, &[(TOP, LAST), (TOP + 4.0, LAST), (TOP + 4.0, RIM), (WALL + 1.0, RIM), (WALL + 1.0, RIM - 1.2), (WALL, RIM - 1.2), (WALL - 5.5, RIM - 1.2), (WALL - 5.5, FLOOR - 2.0)], n);
    // the sides of the gap
    for s in [-1.0f32, 1.0] {
        let rs: Vec<f32> = std::iter::once(RING).chain((0..=ROWS).map(|i| WALK + RUN * i as f32)).chain([TOP + 4.0, WALL]).collect();
        let m = b.mesh(Surface::PaleStone);
        let base = m.vertices.len();
        crate::far::sheet(m, rs.len(), 5, true, |i, j| {
            let r = rs[i];
            let top = if r > TOP + 1.0 { RIM } else { seats(r - 0.1) + if r < WALK { 1.05 } else { 0.0 } };
            Vec3::new(s * GAP, MID.y - (r * r - GAP * GAP).sqrt(), FLOOR - 1.5 + (top - FLOOR + 1.5) * j as f32 / 4.0)
        });
        for v in &mut m.vertices[base..] { v.uv = [v.pos[1] * 0.4, v.pos[2] * 0.4] }
        // stairs up from the sand to the walk, against the wall
        let steps = 17;
        for i in 0..steps { let y = MID.y - 80.0 + i as f32 * 0.95; let z = FLOOR + 5.0 * (i + 1) as f32 / steps as f32; b.boxa(Surface::Stone, Vec3::new((s * 5.4).min(s * GAP), y, FLOOR - 1.0), Vec3::new((s * 5.4).max(s * GAP), y + 0.97, z)) }
        b.boxa(Surface::Stone, Vec3::new((s * 5.4).min(s * (GAP + 0.3)), MID.y - 80.0 + 17.0 * 0.95, FLOOR - 1.0), Vec3::new((s * 5.4).max(s * (GAP + 0.3)), MID.y - 57.4, FIRST));
        b.boxa(Surface::PaleStone, Vec3::new((s * 5.0).min(s * 5.4), MID.y - 64.0, FLOOR - 1.0), Vec3::new((s * 5.0).max(s * 5.4), MID.y - 57.4, FIRST + 1.05));
    }
    // (a low wall across the end of each landing, over the sand)
    for s in [-1.0f32, 1.0] { b.boxa(Surface::PaleStone, Vec3::new((s * 5.0).min(s * GAP), MID.y - 57.8, FLOOR - 1.0), Vec3::new((s * 5.0).max(s * GAP), MID.y - 57.3, FIRST + 1.05)) }
    // the stairs up through the rows
    for a in stairs() {
        let (d, q) = (way(a), Quat::from_rotation_z(a));
        for i in 0..ROWS {
            let (r, z) = (WALK + RUN * i as f32, FIRST + UP * i as f32);
            // (three steps to a row: a third, two thirds, and the next row's own floor)
            b.boxr(Surface::Stone, c + d * (r + 0.75) + Vec3::Z * (z + 0.15 - 0.1), Vec3::new(0.52, 2.2, 0.5), q);
            b.boxr(Surface::Stone, c + d * (r + 1.25) + Vec3::Z * (z + 0.30), Vec3::new(0.52, 2.2, 0.6), q);
        }
    }
    // the outside: seventy-two bays, four storeys of arches, and a wall set back behind them
    let bays = 72;
    let high = (RIM - 1.4 - FLOOR) / 4.0;
    for k in 0..bays {
        let a = -FRAC_PI_2 + (k as f32 + 0.5) / bays as f32 * TAU;
        let (d, q) = (way(a), Quat::from_rotation_z(a + FRAC_PI_2));
        let wide = WALL * TAU / bays as f32;
        for f in 0..4 {
            let z = FLOOR + high * f as f32;
            // a pillar at its left, a half column on the front of that
            let e = a - PI / bays as f32;
            if clear(e, WALL, 7.0) {
                let (o, t) = (c + way(e) * (WALL - 1.6), Quat::from_rotation_z(e + FRAC_PI_2));
                b.boxr(Surface::PaleStone, o + Vec3::Z * (z + high / 2.0 - if f == 0 { 1.0 } else { 0.0 }), Vec3::new(3.4, 3.4, high + if f == 0 { 2.0 } else { 0.0 }), t);
                if f < 3 { p.prop("column", c + way(e) * (WALL + 0.5) + Vec3::Z * z, e, high / 2.02, st) } else { b.boxr(Surface::Stone, c + way(e) * (WALL + 0.3) + Vec3::Z * (z + high / 2.0), Vec3::new(1.4, 0.7, high), t) }
            }
            if !clear(a, WALL, 11.0) { continue }
            // the arch between
            let r = (wide - 3.4) / 2.0;
            let spring = high - 1.5 - r;
            let m = if low { 5 } else { 8 };
            for i in 0..m { let t = PI * (i as f32 + 0.5) / m as f32; b.boxr(Surface::PaleStone, c + d * (WALL - 1.4) + q * Vec3::new(t.cos() * (r + 0.55), 0.0, 0.0) + Vec3::Z * (z + spring.max(1.0) + t.sin() * (r + 0.55)), Vec3::new(PI * (r + 1.1) / m as f32, 2.6, 1.3), q * Quat::from_rotation_y(FRAC_PI_2 - t)) }
            b.boxr(Surface::Stone, c + d * (WALL - 0.9) + Vec3::Z * (z + high - 0.5), Vec3::new(wide + 0.3, 4.0, 1.0), q);
            if f == 0 { if k % 3 == 1 { small.boxr(Surface::Snow, c + d * (WALL - 5.2) + Vec3::Z * (z + 4.2), Vec3::new(3.4, 0.08, 7.0), q); crate::doom::sun(&mut small, c + d * (WALL - 5.1) + Vec3::Z * (z + 5.0), d, 1.2) } }
            else if (k + f) % 2 == 0 { glow(&mut small, c + d * (WALL - 3.0) + Vec3::Z * (z + 2.6), Vec3::splat(0.34)) }
            else if f == 1 { p.prop(if k % 4 == 0 { "king" } else { "bearer" }, c + d * (WALL - 2.2) + Vec3::Z * z, a + FRAC_PI_2, 3.0, st) }
        }
    }
    // masts round the rim, sails of red and white strung in over the top rows, ropes between
    let masts = 36;
    for k in 0..masts {
        let (a, e) = (-FRAC_PI_2 + (k as f32 + 0.5) / masts as f32 * TAU, -FRAC_PI_2 + (k as f32 + 1.5) / masts as f32 * TAU);
        if !clear(a, TOP, 3.0) { continue }
        let foot = c + way(a) * (WALL - 2.6) + Vec3::Z * (RIM - 1.0);
        b.cyl(Surface::Timber, foot, 0.34, 11.0, 7, true);
        lump(small.mesh(Surface::Gold), foot + Vec3::Z * 11.2, Vec3::splat(0.5), Quat::IDENTITY, 6, |_| 1.0);
        tube(b.mesh(Surface::Timber), &[foot + Vec3::Z * 7.6, c + way(a) * (TOP - 30.0) + Vec3::Z * (RIM + 1.2)], |t| 0.26 - 0.14 * t, 6);
        if !clear(e, TOP, 3.0) { continue }
        let at = |a: f32, r: f32, z: f32| c + way(a) * r + Vec3::Z * z;
        crate::far::sheet(small.mesh(if k % 2 == 0 { Surface::Snow } else { Surface::Frame }), 6, 7, true, |i, j| { let (t, u) = (i as f32 / 5.0, j as f32 / 6.0); let (l, r) = (at(a, WALL - 4.0 - (WALL - 4.0 - TOP + 30.0) * t, RIM + 6.4 - 5.2 * t), at(e, WALL - 4.0 - (WALL - 4.0 - TOP + 30.0) * t, RIM + 6.4 - 5.2 * t)); l.lerp(r, u) - Vec3::Z * 1.5 * (u * PI).sin() * (0.5 + 0.5 * t) });
    }
    // round the sand: four doors for the fighters, banners, fire bowls, racks of arms
    for k in 0..28 {
        let a = -FRAC_PI_2 + (k as f32 + 0.5) / 28.0 * TAU;
        if !clear(a, RING, 4.0) { continue }
        let (d, q) = (way(a), Quat::from_rotation_z(a - FRAC_PI_2));
        let o = c + d * (RING - 0.05) + Vec3::Z * FLOOR;
        match k % 7 {
            3 => p.prop("portal", c + d * (RING - 0.4) + Vec3::Z * FLOOR, a - FRAC_PI_2, 2.0, st),
            1 | 5 => { small.boxr(Surface::Gold, o + Vec3::Z * 4.5, Vec3::new(2.5, 0.16, 0.16), q); small.boxr(Surface::Snow, o + Vec3::Z * 2.7, Vec3::new(2.1, 0.07, 3.6), q); crate::doom::sun(&mut small, o - d * 0.1 + Vec3::Z * 3.1, -d, 0.8) }
            0 => { lathe(b.mesh(Surface::Iron), glam::Mat4::from_translation(c + d * (RING + 1.0) + Vec3::Z * (FIRST + 1.0)), &[(0.3, 0.0), (0.2, 0.4), (0.9, 0.9), (0.8, 0.92), (0.001, 0.7)], 10, false); glow(&mut small, c + d * (RING + 1.0) + Vec3::Z * (FIRST + 2.3), Vec3::new(0.55, 0.55, 0.7)) }
            _ => { for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, o - d * 0.8 + q * Vec3::X * e * 1.3 + Vec3::Z * 0.8, Vec3::new(0.14, 0.14, 1.8), q) } for z in [0.7f32, 1.4] { b.boxr(Surface::Timber, o - d * 0.8 + Vec3::Z * z, Vec3::new(2.8, 0.12, 0.12), q) } for e in 0..5 { small.boxr(Surface::Iron, o - d * 0.95 + q * Vec3::X * (e as f32 - 2.0) * 0.5 + Vec3::Z * 1.0, Vec3::new(0.09, 0.05, 1.7), q); small.boxr(Surface::Gold, o - d * 0.98 + q * Vec3::X * (e as f32 - 2.0) * 0.5 + Vec3::Z * 1.5, Vec3::new(0.34, 0.07, 0.08), q) } }
        }
    }
    // the box over the far side: whoever pays for it all sits there
    let o = c + Vec3::new(0.0, WALK + 1.0, FIRST);
    b.boxa(Surface::PaleStone, o + Vec3::new(-9.0, -3.4, -4.0), o + Vec3::new(9.0, 7.0, 1.3));
    for (x, y) in [(-8.0f32, -2.6f32), (8.0, -2.6), (-8.0, 6.0), (8.0, 6.0)] { p.prop("column", o + Vec3::new(x, y, 1.3), 0.0, 3.0, st) }
    b.boxa(Surface::Stone, o + Vec3::new(-9.4, -3.8, 7.3), o + Vec3::new(9.4, 7.4, 8.3));
    p.prop("dome", o + Vec3::new(0.0, 1.8, 8.3), 0.0, 4.4, [0.74, 0.44, 0.07]);
    b.boxa(Surface::Gold, o + Vec3::new(-1.0, 3.0, 1.3), o + Vec3::new(1.0, 4.6, 2.2));
    b.boxa(Surface::Gold, o + Vec3::new(-1.0, 4.3, 2.2), o + Vec3::new(1.0, 4.7, 4.6));
    small.boxa(Surface::Snow, o + Vec3::new(-8.0, -3.48, -3.6), o + Vec3::new(8.0, -3.42, 1.1));
    crate::doom::sun(&mut small, o + Vec3::new(0.0, -3.52, -1.2), Vec3::NEG_Y, 1.7);
    for s in [-1.0f32, 1.0] { p.prop("lion", o + Vec3::new(s * 5.4, 0.4, 1.3), 0.0, 1.5, st) }
    // the crowd
    let (every, most) = if low { (0.30, 1700) } else { (0.56, 3800) };
    let mut many = 0;
    for i in 0..ROWS {
        let (r, z) = (WALK + RUN * i as f32 + 1.06, FIRST + UP * i as f32);
        let m = (r * TAU / 3.3) as i32;
        for k in 0..m {
            let a = -FRAC_PI_2 + (k as f32 + 0.5) / m as f32 * TAU;
            // (thick in some places, thin in others; and the good seats go first)
            let full = every * (0.45 + 1.2 * fbm(Vec2::from_angle(a) * 2.4 + Vec2::splat(i as f32 * 0.08), 6010)) * (1.25 - 0.65 * i as f32 / ROWS as f32);
            if many >= most || hash(k, i, 6011) > full || !clear(a, r, 2.4) || stairs().any(|s| ((a - s + PI).rem_euclid(TAU) - PI).abs() * r < 3.0) || i < 7 && a.sin() > 0.0 && (a.cos() * r).abs() < 12.0 { continue }
            many += 1;
            let h = hash(k, i, 6012);
            p.prop(["crowd0", "crowd1", "crowd2"][(h * 29.0) as usize % 3], c + way(a) * r + Vec3::Z * z, a - FRAC_PI_2, 1.0, DYES[(h * 97.0) as usize % 6]);
        }
    }
    // the gate: two towers, an arch a ship could go through, giants in stone holding up the lintel
    let y = MID.y - (WALL * WALL - 400.0).sqrt();
    for s in [-1.0f32, 1.0] {
        crate::doom::tower(&mut b, &mut small, Vec3::new(s * 21.0, y - 1.0, FLOOR), 16.0, RIM + 6.0, 0.0, true);
        crate::doom::royal(&mut small, Vec3::new(s * 21.0, y - 9.2, 52.0), 7.0, 30.0);
        p.prop("bearer", Vec3::new(s * 9.6, y - 11.0, FLOOR - 0.1), 0.0, 9.0, st);
        p.prop("king", on(s * 26.0, -142.0), 0.0, 6.0, st);
        p.prop("lion", on(s * 13.0, -152.0), 0.0, 3.4, st);
        for i in 0..3 { p.prop("obelisk", on(s * 12.0, -166.0 - 17.0 * i as f32), 0.0, 3.4, st) }
    }
    b.boxa(Surface::PaleStone, Vec3::new(-15.0, y - 15.0, FLOOR + 19.6), Vec3::new(15.0, y - 6.0, FLOOR + 23.0));
    b.boxa(Surface::Stone, Vec3::new(-15.6, y - 15.6, FLOOR + 23.0), Vec3::new(15.6, y - 6.0, FLOOR + 24.0));
    crate::doom::arch(&mut b, set(Vec3::new(0.0, y, FLOOR - 0.5), 0.0), 20.0, 40.0, 9.0, 5.0, 70);
    b.boxa(Surface::PaleStone, Vec3::new(-14.0, y - 4.0, FLOOR + 43.0), Vec3::new(14.0, y + 4.0, RIM + 1.0));
    crate::doom::teeth(&mut b, Vec3::new(-14.0, y - 3.6, RIM + 1.0), Vec3::new(14.0, y - 3.6, RIM + 1.0), 1.6);
    crate::doom::sun(&mut small, Vec3::new(0.0, y - 4.2, FLOOR + 50.0), Vec3::NEG_Y, 5.0);
    for i in 0..9 { b.boxa(Surface::Iron, Vec3::new(-9.0 + 2.2 * i as f32, y - 1.0, FLOOR + 24.0), Vec3::new(-8.6 + 2.2 * i as f32, y - 0.6, FLOOR + 41.0)) }
    // before it: stalls down both sides of the way in, the fighters' tents, a yard with straw men to hit
    for i in 0..5 { for s in [-1.0f32, 1.0] { let (x, yy) = (s * 32.0 + s * 9.0 * i as f32 * 0.4, -158.0 - 9.0 * i as f32 * 0.9); let o = on(x, yy); if o.z < 2.4 || land.road(Vec2::new(x, yy)).0 < 6.0 { continue } stall(&mut b, set(o, if s > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 }), (i + (s > 0.0) as usize) % 6, [Surface::Snow, Surface::Awning, Surface::Frame, Surface::Shutter][i % 4]); p.prop(["spices", "jars", "rugs"][i % 3], on(x + s * 3.4, yy + 2.0), i as f32, 1.4, [1.0; 3]) } }
    for (i, (x, yy, r)) in [(-62.0f32, -150.0f32, 6.4f32), (-80.0, -138.0, 5.0), (-98.0, -128.0, 5.4), (-76.0, -162.0, 4.6), (100.0, -128.0, 5.6), (116.0, -112.0, 4.8)].into_iter().enumerate() { let o = on(x, yy); if o.z < 2.4 { continue } crate::doom::tent(&mut b, &mut small, o, r, r * 1.1, 0.6, i as i32) }
    for i in 0..6 { let o = on(62.0 + 7.0 * (i % 3) as f32, -152.0 + 9.0 * (i / 3) as f32); if o.z < 2.4 { continue } b.boxr(Surface::Timber, o + Vec3::Z * 1.0, Vec3::new(0.18, 0.18, 2.4), Quat::IDENTITY); b.boxr(Surface::Timber, o + Vec3::Z * 1.5, Vec3::new(1.5, 0.12, 0.12), Quat::from_rotation_z(0.3 * i as f32)); lump(b.mesh(Surface::Thatch), o + Vec3::Z * 1.35, Vec3::new(0.34, 0.28, 0.5), Quat::IDENTITY, 8, |_| 1.0); lump(b.mesh(Surface::Thatch), o + Vec3::Z * 2.1, Vec3::splat(0.24), Quat::IDENTITY, 7, |_| 1.0) }
    for (i, (x, yy)) in [(-54.0f32, -164.0f32), (-50.0, -160.0), (56.0, -164.0)].into_iter().enumerate() { let o = on(x, yy); if o.z > 2.4 { p.prop(if i == 1 { "camel" } else { "camel_rest" }, o, i as f32, 1.14, [1.0; 3]) } }
    let posts: Vec<Vec3> = [(-10.0f32, -214.0f32), (10.0, -214.0), (-16.0, -186.0), (16.0, -186.0), (-18.0, -160.0), (18.0, -160.0)].map(|(x, y)| pole(&mut b, on(x, y), 7.0)).to_vec();
    for i in [0, 2, 4] { bunting(&mut small, posts[i], posts[i + 1], &[Surface::Snow, Surface::Frame, Surface::Gold]) }
    for (x, yy) in [(5.0f32, -206.0f32), (-5.0, -180.0), (5.0, -158.0), (-5.0, -136.0)] { lamp(&mut b, on(x, yy), 3.0) }
    for (x, yy) in [(-9.0f32, -196.0f32), (-9.8, -195.2), (-9.4, -194.4)] { barrel(&mut b, on(x, yy)) }
    crate_box(&mut b, on(9.0, -196.0) + Vec3::Z * 0.45, 0.9, 0.3);
    seat(&mut small, on(7.0, -172.0), facing(Vec2::new(7.0, -172.0), Vec2::new(0.0, -172.0)));
    flags(&mut small, land, Vec2::new(0.0, -150.0), 12.0, 97);
    rope(&mut small, &[on(-5.0, -136.0) + Vec3::Z * 3.0, on(-5.0, -136.0) + Vec3::Z * 2.6], 0.02);
    p.clear.extend([(MID, WALL + 12.0), (Vec2::new(0.0, -150.0), 40.0), (Vec2::new(-80.0, -146.0), 34.0), (Vec2::new(76.0, -146.0), 26.0), (Vec2::new(108.0, -120.0), 16.0), (Vec2::new(0.0, -200.0), 24.0)]);
    stand(p, b);
    p.seen();
    p.add(small.finish(), glam::Mat4::IDENTITY, false);
    floats(p, land);
    crate::west::wilderness(p, land, false, &[]);
    grow(p, land, 1600, 0.6, 0.0, 12.0);
    rocks(p, land, Surface::Rock, 260, 1.0);
}

// ---- The fights ----

/// One who fights: who they're (`play.rs`'s `fighter` has how they look), how tall, what they hold (0 a blade, 1 a trident, 2 a hammer) and whether there's a shield.
pub struct Fighter {
    pub root: Entity,
    pub kind: usize,
}

/// How tall each is, what they hold, and whether they've a shield.
pub const CAST: [(f32, usize, bool); 6] = [(1.06, 0, true), (1.24, 1, false), (1.74, 2, false), (1.10, 0, true), (1.0, 1, true), (1.18, 0, false)];

pub struct Bouts {
    pub all: Vec<Fighter>,
    /// Who's won how many, for the board.
    pub won: [u32; 6],
}

/// How long one fight takes, from the doors to the doors.
pub const LONG: f32 = 34.0;

pub fn begin(w: &mut World) {
    let all = (0..6).map(|k| {
        let root = w.spawn_named("Fighter", Transform { translation: (ISLES[ROAR].home + MID).extend(FLOOR), scale: Vec3::splat(CAST[k].0), ..Transform::default() });
        body::joints(w, root, k as f32 * 1.7);
        Fighter { root, kind: k }
    }).collect();
    w.insert_resource(Bouts { all, won: [0; 6] });
}

/// Where one of a pair is, `t` seconds into it all: where (from the middle of the sand), which way they look, how fast they're going, and what they're about.
pub fn now(pair: usize, side: usize, t: f32) -> (Vec2, f32, f32, Fight) {
    let t = t + pair as f32 * 11.0;
    let (n, t) = ((t / LONG).floor() as i32, t.rem_euclid(LONG));
    let s = if side == 0 { 1.0f32 } else { -1.0 };
    // (each fight's in its own part of the ring)
    let mid = [Vec2::new(0.0, -6.0), Vec2::new(-27.0, 20.0), Vec2::new(26.0, 23.0)][pair];
    let near = [1.9f32, 1.75, 2.3][pair.min(2)] * if pair == 1 { 1.25 } else { 1.0 };
    let a0 = pair as f32 * 1.3 + hash(n, pair as i32, 6020) * 2.0;
    let turning = |t: f32| a0 + 0.34 * (t - 5.0).clamp(0.0, 17.0);
    let won = (hash(n, pair as i32, 6021) > 0.5) as usize;
    let out = |t: f32| near + 13.0 * smooth(5.0, 0.0, t) + 13.0 * smooth(27.0, 33.0, t);
    let place = |t: f32| mid + Vec2::from_angle(turning(t)) * s * out(t);
    let mut f = Fight { guard: smooth(3.0, 5.0, t) * smooth(27.0, 25.5, t), ..Fight::default() };
    let mut at = place(t);
    // blows turn about, one every second and a half or so
    if (5.5..22.4).contains(&t) {
        let k = ((t - 5.5) / 1.3).floor();
        let u = (t - 5.5) / 1.3 - k;
        let mine = (hash(k as i32 + n * 31, pair as i32, 6022) > 0.5) as usize == side;
        let lunge = smooth(0.25, 0.55, u) * smooth(0.95, 0.65, u);
        if mine { f.blow = u.max(0.001); at -= Vec2::from_angle(turning(t)) * s * 0.55 * lunge } else { f.block = smooth(0.15, 0.4, u) * smooth(0.95, 0.7, u); at += Vec2::from_angle(turning(t)) * s * 0.35 * lunge }
    }
    // the last of it: one's down on a knee, the other's blade is up
    let end = smooth(22.4, 23.1, t) * smooth(27.6, 26.8, t);
    if side == won { f.cheer = end } else { f.kneel = end }
    let pace = (place(t + 0.05) - place(t - 0.05)).length() / 0.1;
    let look = if t > 27.0 { (place(t + 0.1) - place(t)).to_angle() } else { (-Vec2::from_angle(turning(t)) * s).to_angle() };
    (at, look - FRAC_PI_2, pace, f)
}

pub fn system(w: &mut World) {
    let Some(b) = w.remove_resource::<Bouts>() else { return };
    let (dt, t) = w.resource::<Time>().map_or((0.0, 0.0), |t| (t.delta.clamp(0.0, 0.1), t.elapsed as f32));
    let mid = ISLES[ROAR].home + MID;
    let off = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.captain)).map_or(f32::MAX, |t| t.translation.truncate().distance(mid));
    for (k, f) in b.all.iter().enumerate() {
        // (nobody's there to see)
        let gone = off > 420.0;
        let parts = w.get::<Figure>(f.root).map(|f| f.parts.clone()).unwrap_or_default();
        if parts.first().is_some_and(|&e| w.has::<hearth_game::Hidden>(e) != gone) { for e in parts { crate::south::show(w, e, !gone) } }
        if gone { continue }
        let (at, yaw, pace, fight) = now(k / 2, k % 2, t);
        if let Some(x) = w.get_mut::<Transform>(f.root) {
            x.translation = (mid + at).extend(FLOOR + 0.02 - 0.43 * fight.kneel * CAST[f.kind].0);
            x.rotation = Quat::from_rotation_z(yaw);
        }
        if let Some(x) = w.get_mut::<Figure>(f.root) { x.fight = fight }
        body::step(w, f.root, Doing { speed: pace / CAST[f.kind].0, ..Doing::default() }, dt);
    }
    w.insert_resource(b);
}

/// Puts their arms in their hands.
pub fn dress(w: &mut World, r: &mut hearth_render::Renderer) -> Result<(), String> {
    let Some(b) = w.remove_resource::<Bouts>() else { return Ok(()) };
    let steel = hearth_render::Material { color: if crate::low() { [0.22, 0.24, 0.28, 1.0] } else { [0.62, 0.64, 0.68, 1.0] }, metallic: 0.7, roughness: 0.3, ..Default::default() };
    let brass = hearth_render::Material { color: if crate::low() { [0.34, 0.18, 0.04, 1.0] } else { [0.72, 0.46, 0.14, 1.0] }, metallic: 0.5, roughness: 0.4, ..Default::default() };
    let wood = hearth_render::Material { color: [0.20, 0.10, 0.05, 1.0], roughness: 0.8, ..Default::default() };
    let v = Vec3::new;
    for f in &b.all {
        let Some([left, right]) = w.get::<Figure>(f.root).map(|f| f.fores()) else { continue };
        let (_, arm, shield) = CAST[f.kind];
        // (in the hand: along +y from it)
        let (mut a, mut c, mut d) = (Builder::new(), Builder::new(), Builder::new());
        match arm {
            0 => { a.boxr(Surface::Iron, v(0.0, 0.52, 0.0), v(0.035, 0.80, 0.075), Quat::IDENTITY); a.cone(Surface::Iron, v(0.0, 0.92, 0.0), 0.001, 0.001, 3); c.boxr(Surface::Iron, v(0.0, 0.11, 0.0), v(0.05, 0.05, 0.26), Quat::IDENTITY); d.boxr(Surface::Iron, v(0.0, 0.0, 0.0), v(0.045, 0.20, 0.045), Quat::IDENTITY) }
            1 => { tube(d.mesh(Surface::Iron), &[v(0.0, -0.85, 0.0), v(0.0, 1.05, 0.0)], |_| 0.022, 7); for s in [-1.0f32, 0.0, 1.0] { tube(a.mesh(Surface::Iron), &[v(0.0, 1.05, 0.0), v(0.0, 1.14, s * 0.13), v(0.0, 1.46 - 0.05 * s.abs(), s * 0.14)], |t| 0.020 * (1.1 - t), 6) } c.boxr(Surface::Iron, v(0.0, 1.06, 0.0), v(0.06, 0.07, 0.12), Quat::IDENTITY) }
            _ => { tube(d.mesh(Surface::Iron), &[v(0.0, -0.35, 0.0), v(0.0, 0.86, 0.0)], |_| 0.030, 7); a.boxr(Surface::Iron, v(0.0, 0.86, 0.0), v(0.20, 0.20, 0.44), Quat::IDENTITY); for s in [-1.0f32, 1.0] { c.boxr(Surface::Iron, v(0.0, 0.86, s * 0.20), v(0.23, 0.23, 0.06), Quat::IDENTITY) } }
        }
        let mut hold = |w: &mut World, to: Entity, at: Vec3, b: Builder, m: hearth_render::Material| -> Result<(), String> {
            for (_, mesh) in b.finish().parts {
                if mesh.indices.is_empty() { continue }
                let e = w.spawn();
                w.insert(e, Transform::at(at));
                w.set_parent(e, Some(to))?;
                w.insert(e, hearth_game::Model { mesh: r.add_mesh(&mesh)?, material: m });
                if let Some(x) = w.get_mut::<Figure>(f.root) { x.parts.push(e) }
            }
            Ok(())
        };
        let hand = Vec3::Z * -0.30;
        hold(w, right, hand, a, steel)?;
        hold(w, right, hand, c, brass)?;
        hold(w, right, hand, d, wood)?;
        if shield {
            // round, its face outward from the forearm
            let (mut a, mut c) = (Builder::new(), Builder::new());
            let m = glam::Mat4::from_rotation_translation(Quat::from_rotation_y(-FRAC_PI_2), v(-0.06, 0.0, 0.0));
            lathe(a.mesh(Surface::Iron), m, &[(0.34, 0.0), (0.33, 0.03), (0.20, 0.07), (0.001, 0.09)], 20, true);
            lathe(c.mesh(Surface::Iron), m, &[(0.35, -0.01), (0.36, 0.03), (0.32, 0.05), (0.31, 0.03)], 20, true);
            lathe(c.mesh(Surface::Iron), m, &[(0.10, 0.07), (0.07, 0.13), (0.001, 0.14)], 12, true);
            let dye = hearth_render::Material { color: if f.kind == 0 { [0.42, 0.03, 0.03, 1.0] } else { [0.03, 0.16, 0.24, 1.0] }, roughness: 0.6, ..Default::default() };
            hold(w, left, Vec3::Z * -0.16, a, dye)?;
            hold(w, left, Vec3::Z * -0.16, c, brass)?;
        }
    }
    w.insert_resource(b);
    Ok(())
}
