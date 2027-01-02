//! Frostbite Island, the North Sea's starter isle (Jacob's own drawings, `art/Three Villages Amid Turquoise Sea Ice.png` and `art/Frostfang
//! Island - Three Coastal Villages.png`, and his browser version): a diamond of snow in a sea of floes. Peaks in the north-west, a pinewood in
//! the middle, and a werebear village at each of the other corners: Rimehook on the west dock, Ember Bay on the south, and Bear Hollow up
//! the north-east mountain, its houses on ledges either side of a timber stair. Iron-bowed ferries break a way through the ice between them.

use crate::isles::ISLES;
use crate::land::{fbm, hash, noise, smooth, Land};
use crate::north::{cabin, floes, scatter, smoke, woods, Cabin, LODGE};
use crate::place::{Place, DECK};
use crate::settle::{barrel, crate_box, facing, set};
use crate::sky::{glow, lathe, lump, stand, tube};
use crate::towns::{lamp, seat, stall};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use hearth_render::{Material, Renderer};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const FROST: usize = 52;
const ONE: [f32; 3] = [1.0; 3];

const fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The fires Ember Bay and Rimehook sit round.
const EMBER: Vec2 = v2(-6.0, -172.0);
const RIME: Vec2 = v2(-214.0, 27.0);
/// The stair up to Bear Hollow's lodge, and the houses either side of it.
pub const STAIR: [Vec3; 6] = [Vec3::new(286.0, 58.0, 4.0), Vec3::new(238.0, 86.0, 20.0), Vec3::new(262.0, 128.0, 33.0), Vec3::new(214.0, 160.0, 48.0), Vec3::new(228.0, 204.0, 60.0), Vec3::new(190.0, 232.0, 70.0)];
pub const LODGE_AT: Vec2 = v2(166.0, 248.0);
/// Where the two docks that aren't the pier start, which way they run, and how long they are.
const DOCKS: [(Vec2, Vec2, f32); 2] = [(v2(-303.0, 44.0), v2(-1.0, 0.0), 66.0), (v2(316.0, 44.0), v2(1.0, 0.0), 66.0)];
/// The ferries' way: from the west dock, round by the south one, to the east.
const WAY: [Vec2; 9] = [v2(-384.0, 32.0), v2(-372.0, -60.0), v2(-292.0, -190.0), v2(-150.0, -292.0), v2(16.0, -322.0), v2(170.0, -296.0), v2(310.0, -196.0), v2(388.0, -60.0), v2(396.0, 32.0)];
/// What there is at each dock: its name, where the ferry's bell hangs, and the beacon (by the same numbers).
pub const STOPS: [(&str, Vec2); 3] = [("Ember Bay", v2(1.3, -281.0)), ("Rimehook", v2(-352.0, 45.3)), ("Bear Hollow", v2(366.0, 45.3))];
pub const BEACONS: [Vec2; 3] = [v2(13.0, -205.0), v2(-290.0, 58.0), v2(304.0, 60.0)];

pub fn shore(p: Vec2) -> f32 {
    let q = p - v2(4.0, 40.0);
    let (x, y) = (q.x.abs() / 318.0, q.y.abs() / if q.y < 0.0 { 278.0 } else { 262.0 });
    let t = (x.powf(1.28) + y.powf(1.28)).powf(1.0 / 1.28);
    (1.0 - t) * 236.0 + (fbm(p / 26.0, 7400) - 0.5) * 22.0 * smooth(0.0, 0.25, x.min(1.2 - x).abs()) + 7.0 * (q.y.atan2(q.x) * 9.0).sin() * smooth(0.1, 0.3, x)
}

pub fn height(p: Vec2, d: f32, way: f32) -> f32 {
    // (a low bank of rock all round, and deep water soon after it)
    let bank = if d < 0.0 { (d * 0.34).max(-22.0) } else { 2.9 * (1.0 - (-d / 9.0).exp()) };
    let inside = |a: f32, b: f32| smooth(a, b, d);
    let ridge = 1.0 - (fbm(p / 46.0, 7401) * 2.0 - 1.0).abs();
    let crag = 1.0 - (fbm(p / 17.0, 7402) * 2.0 - 1.0).abs();
    let peak = |c: Vec2, r: f32, h: f32| { let t = (1.0 - p.distance(c) / r * (0.84 + 0.34 * ridge)).max(0.0); h * (t.powf(1.35) + 0.16 * t * (crag - 0.4)) };
    let peaks = peak(v2(-26.0, 196.0), 150.0, 168.0).max(peak(v2(-112.0, 164.0), 108.0, 104.0)).max(peak(v2(40.0, 142.0), 92.0, 84.0)).max(peak(v2(-172.0, 150.0), 76.0, 62.0)).max(peak(v2(-58.0, 106.0), 84.0, 66.0)).max(peak(v2(64.0, 218.0), 84.0, 92.0));
    // the mountain Bear Hollow's on goes up in ledges
    let q = p.distance(v2(196.0, 216.0)) + (fbm(p / 30.0, 7403) - 0.5) * 26.0;
    let hollow = crate::west::beds(112.0 - q, &[(0.0, 12.0), (20.0, 11.0), (38.0, 13.0), (58.0, 12.0), (78.0, 14.0)]);
    let low = 4.0 * fbm(p / 50.0, 7404) * smooth(4.0, 30.0, way) + 6.0 * smooth(-150.0, 40.0, p.y);
    bank + inside(8.0, 50.0) * low + inside(4.0, 34.0) * peaks.max(hollow)
}

pub fn colour(p: Vec2, c: Vec3, fine: f32, grain: f32) -> Vec3 {
    let v = Vec3::new;
    // trodden snow round the fires, flags about them
    let near = p.distance(EMBER).min(p.distance(RIME));
    let c = c.lerp(v(0.72, 0.70, 0.68) * (0.92 + 0.12 * grain), smooth(24.0, 10.0, near + (fine - 0.5) * 8.0) * 0.6);
    let i = (p / 1.4).floor();
    let e = (p / 1.4 - i - 0.5).abs().max_element();
    c.lerp(v(0.52, 0.53, 0.56) * (0.80 + 0.26 * hash(i.x as i32, i.y as i32, 7405)) * (1.0 - 0.3 * smooth(0.42, 0.49, e)), smooth(0.5, -0.5, near - 6.6))
}

/// A dock: boards on piles, rails of rope, and a lantern on every other post.
fn dock(p: &mut Place, small: &mut Builder, land: &Land, from: Vec2, way: Vec2, long: f32) {
    let start = (0..120).map(|k| k as f32 * 0.5 - 20.0).find(|d| land.at(from + way * *d) < DECK - 0.12).unwrap_or(0.0) - 2.0;
    let (a, c) = ((from + way * start).extend(DECK), (from + way * (start + long)).extend(DECK));
    let mut b = Builder::new();
    let side = Vec3::new(-way.y, way.x, 0.0);
    let q = Quat::from_rotation_z(way.y.atan2(way.x));
    for i in 0..(long / 0.5) as i32 { let j = hash(i, way.x as i32, 7410); b.boxr(Surface::Timber, a + way.extend(0.0) * (0.25 + 0.5 * i as f32) - Vec3::Z * (0.07 + 0.01 * j), Vec3::new(0.47, 4.2 + 0.3 * j, 0.13), q) }
    b.boxr(Surface::Timber, c - Vec3::Z * 0.07 - way.extend(0.0) * 3.5, Vec3::new(7.0, 9.0, 0.14), q);
    for i in 0..=(long / 5.0) as i32 {
        for s in [-1.0f32, 1.0] {
            let o = a + way.extend(0.0) * 5.0 * i as f32 + side * s * 2.15;
            b.cyl(Surface::Timber, o - Vec3::Z * 11.0, 0.2, 11.0 + 1.15, 8, true);
            lump(small.mesh(Surface::Snow), o + Vec3::Z * 1.18, Vec3::new(0.26, 0.26, 0.14), Quat::IDENTITY, 6, |_| 1.0);
            if i < (long / 5.0) as i32 { tube(small.mesh(Surface::Thatch), &(0..=5).map(|k| { let t = k as f32 / 5.0; o + way.extend(0.0) * 5.0 * t + Vec3::Z * (0.95 - 0.7 * t * (1.0 - t)) }).collect::<Vec<_>>(), |_| 0.045, 4) }
            if i % 3 == 2 { b.boxr(Surface::Timber, o + Vec3::Z * 1.7, Vec3::new(0.14, 0.14, 1.6), q); glow(small, o + Vec3::Z * 2.6, Vec3::new(0.34, 0.34, 0.5)) }
        }
    }
    for s in [-1.0f32, 1.0] { let o = c - way.extend(0.0) * 1.2 + side * s * 3.6; b.cyl(Surface::Timber, o - Vec3::Z * 11.0, 0.26, 12.6, 8, true) }
    let o = c - way.extend(0.0) * 5.0 + side * 3.0;
    crate_box(&mut b, o + Vec3::Z * 0.4, 0.8, 0.3);
    barrel(&mut b, o + way.extend(0.0) * 1.3);
    p.add(b.finish(), Mat4::IDENTITY, true);
}

/// A beacon: an iron basket on three legs, and the steps up to it.
fn beacon(b: &mut Builder, c: Vec3) {
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(2.1, -0.8), (2.1, 0.5), (1.8, 0.6), (0.01, 0.6)], 16, false);
    for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.5; tube(b.mesh(Surface::Iron), &[c + Vec3::new(a.cos() * 1.4, a.sin() * 1.4, 0.5), c + Vec3::new(a.cos() * 0.5, a.sin() * 0.5, 3.0), c + Vec3::new(a.cos() * 0.95, a.sin() * 0.95, 4.3)], |_| 0.10, 7) }
    for (z, r) in [(3.05f32, 0.55f32), (3.65, 0.80), (4.25, 1.0)] { let l: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; c + Vec3::new(a.cos() * r, a.sin() * r, z) }).collect(); tube(b.mesh(Surface::Iron), &l, |_| 0.07, 5) }
    for i in 0..9 { let a = i as f32 * 0.7; tube(b.mesh(Surface::Timber), &[c + Vec3::new(a.cos() * 0.5, a.sin() * 0.5, 3.1), c + Vec3::new(-a.cos() * 0.3, -a.sin() * 0.3, 4.4)], |_| 0.11, 5) }
}

pub fn build(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let low = crate::low();
    let mut keep: Vec<(Vec2, f32)> = vec![(EMBER, 9.0), (RIME, 9.0)];
    for (from, way, long) in DOCKS { dock(p, &mut small, land, from, way, long) }

    // Ember Bay, seven houses; Rimehook, eight; each about its fire
    let ember = [(-28.0f32, -178.0f32, 8.0f32, 7.6f32), (31.0, -176.0, 8.0, 7.6), (-16.0, -138.0, 10.4, 9.4), (-42.0, -122.0, 7.6, 7.2), (22.0, -122.0, 7.8, 7.4), (-50.0, -152.0, 7.4, 7.2), (46.0, -150.0, 7.6, 7.2)];
    let rime = [(-246.0f32, 14.0f32, 7.8f32, 7.4f32), (-182.0, 12.0, 7.8, 7.4), (-214.0, 70.0, 10.0, 9.2), (-248.0, 68.0, 7.6, 7.2), (-180.0, 66.0, 7.8, 7.4), (-264.0, 92.0, 7.2, 7.0), (-230.0, 98.0, 7.6, 7.2), (-194.0, 96.0, 7.4, 7.0)];
    let mut n = 0;
    for (list, fire) in [(&ember[..], EMBER), (&rime[..], RIME)] {
        for (x, y, w, d) in list.iter().copied() {
            let q = v2(x, y);
            // (facing the fire, but never so far round that the dock doesn't see its windows)
            let turn = facing(q, fire.lerp(q - Vec2::Y * 30.0, 0.35));
            let c = Cabin { tall: if w > 9.0 { 5.0 } else { 3.3 }, steep: 1.02, ..LODGE };
            let (w, d) = (w * 1.24, d * 1.24);
            cabin(&mut b, &mut small, set(land.on(q), turn), w, d, &c, n);
            keep.push((q, w * 0.8 + 1.5));
            let t = Quat::from_rotation_z(turn);
            let o = land.on(q) + t * Vec3::new(w * 0.5 + 1.3, -d * 0.5 - 0.5, 0.0);
            match n % 4 { 0 => p.prop("sled", o, turn + 0.4, 1.25, ONE), 1 => { barrel(&mut b, o); barrel(&mut b, o + t * Vec3::new(0.9, 0.3, 0.0)) } 2 => p.prop("snowman", o, turn, 1.1, ONE), _ => crate_box(&mut b, o + Vec3::Z * 0.45, 0.9, turn) }
            n += 1;
        }
        let f = land.on(fire);
        lathe(b.mesh(Surface::Stone), Mat4::from_translation(f), &[(2.7, -0.4), (2.7, 0.45), (2.1, 0.52), (2.0, 0.12), (0.01, 0.12)], 18, false);
        for i in 0..7 { let a = i as f32 * 0.9; tube(b.mesh(Surface::Timber), &[f + Vec3::new(a.cos() * 1.5, a.sin() * 1.5, 0.1), f + Vec3::new(a.cos() * 0.2, a.sin() * 0.2, 1.6)], |_| 0.15, 6) }
        for i in 0..6 { let a = i as f32 * 1.1; let s = 0.75 - 0.09 * i as f32; glow(&mut small, f + Vec3::new(a.cos() * 0.5, a.sin() * 0.5, 0.5 + 0.28 * i as f32), Vec3::new(s, s, 0.9)) }
        smoke(&mut small, f + Vec3::Z * 2.8, 0.55, 4, n);
        for i in 0..6 { let a = i as f32 * 1.05 + 0.3; seat(&mut b, f + Vec3::new(a.cos() * 5.0, a.sin() * 5.0, 0.0), a + FRAC_PI_2) }
    }
    for (x, y) in [(5.0f32, -214.0f32), (14.0, -190.0), (-18.0, -192.0), (30.0, -158.0), (-32.0, -160.0), (-196.0, 50.0), (-234.0, 50.0), (-262.0, 50.0), (-284.0, 38.0), (-200.0, 8.0), (296.0, 50.0), (276.0, 32.0)] { if land.road(v2(x, y)).0 > 1.6 { lamp(&mut b, on(x, y), 2.9) } }
    for (i, (x, y, t)) in [(-20.0f32, -196.0f32, 0.6f32), (26.0, -198.0, -0.6), (-238.0, 34.0, 1.2), (-190.0, 34.0, -1.2)].into_iter().enumerate() { stall(&mut b, set(on(x, y), t), i + 1, [Surface::Awning, Surface::Shutter][i % 2]); keep.push((v2(x, y), 3.5)) }
    for (x, y, t) in [(-9.5f32, -214.0f32, 0.0f32), (-292.0, 33.0, -FRAC_PI_2), (303.0, 31.0, FRAC_PI_2)] { p.prop("bearpost", on(x, y), t, 2.1, ONE); keep.push((v2(x, y), 2.5)) }
    for c in BEACONS { beacon(&mut b, land.on(c)); keep.push((c, 4.0)) }

    // Bear Hollow: the stair, a railed landing at every turn, and the houses on their ledges
    let mut line = STAIR.to_vec();
    line.push(Vec3::new(172.0, 236.0, 71.0));
    for (k, s) in line.windows(2).enumerate() {
        let (a, c) = (s[0], s[1]);
        let d = (c - a).truncate();
        let (long, d) = (d.length(), d.normalize());
        let q = Quat::from_rotation_z(d.y.atan2(d.x) - FRAC_PI_2);
        let side = Vec3::new(d.y, -d.x, 0.0);
        let step = if low { 1.1 } else { 0.62 };
        for i in 0..(long / step) as i32 { let t = (i as f32 + 0.5) * step; let g = a.truncate() + d * t; let z = land.at(g).max(a.z + (c.z - a.z) * (t / long) - 0.35); b.boxr(if i % 2 == 0 { Surface::Timber } else { Surface::Door }, g.extend(z + 0.03), Vec3::new(4.0, step * 0.94, 0.20), q) }
        // (a rail never runs across the next flight, or the last: whether a place is on another of them)
        let across = |g: Vec2| line.windows(2).enumerate().any(|(j, o)| j != k && { let (p, q) = (o[0].truncate(), o[1].truncate()); let u = ((g - p).dot(q - p) / (q - p).length_squared()).clamp(0.0, 1.0); g.distance(p.lerp(q, u)) < 2.15 });
        for i in 0..=(long / 3.6) as i32 {
            let t = (i as f32 * 3.6).min(long);
            for e in [-1.0f32, 1.0] {
                let g = a.truncate() + d * t + side.truncate() * e * 2.2;
                if across(g) { continue }
                let z = a.z + (c.z - a.z) * (t / long);
                b.boxr(Surface::Timber, g.extend(z - 0.6), Vec3::new(0.22, 0.22, 3.6), q);
                lump(small.mesh(Surface::Snow), g.extend(z + 1.24), Vec3::new(0.2, 0.2, 0.1), q, 5, |_| 1.0);
                if t + 3.6 <= long && !across(g + d * 3.6) && !across(g + d * 1.8) { let n = (a.truncate() + d * (t + 3.6) + side.truncate() * e * 2.2).extend(a.z + (c.z - a.z) * ((t + 3.6) / long)); for h in [0.55f32, 1.05] { let (x, y) = (g.extend(z + h), n + Vec3::Z * h); b.boxr(Surface::Timber, (x + y) / 2.0, Vec3::new((y - x).length(), 0.12, 0.14), Quat::from_rotation_arc(Vec3::X, (y - x).normalize())) } }
                if (i + k as i32) % 4 == 1 { glow(&mut small, g.extend(z + 1.55), Vec3::new(0.3, 0.3, 0.44)) }
            }
        }
    }
    for (i, (x, y)) in HOLLOW.into_iter().enumerate() {
        let q = v2(x, y);
        let turn = facing(q, q + v2(if x > 240.0 { 4.0 } else { 9.0 }, -30.0));
        keep.push((q, 9.0));
        // (its footing, out over the drop)
        b.boxr(Surface::Stone, land.on(q) - Vec3::Z * 2.2, Vec3::new(9.4, 9.4, 4.4), Quat::from_rotation_z(turn));
        cabin(&mut b, &mut small, set(land.on(q), turn), 8.8, 8.4, &Cabin { steep: 1.02, tall: 3.2, ..LODGE }, n + i as i32);
    }
    // the smithy's forge, out in front of it under a lean-to
    let c = land.on(SMITHY + v2(11.0, -4.0));
    b.boxr(Surface::Stone, c + Vec3::Z * 0.7, Vec3::new(2.6, 2.0, 2.4), Quat::IDENTITY); glow(&mut small, c + Vec3::new(0.0, -0.9, 1.3), Vec3::new(1.5, 0.5, 0.7));
    b.boxr(Surface::Brick, c + Vec3::new(0.0, 0.5, 3.6), Vec3::new(1.1, 0.9, 4.6), Quat::IDENTITY); smoke(&mut small, c + Vec3::new(0.0, 0.5, 6.1), 0.5, 5, 3);
    let o = c + Vec3::new(-2.6, -2.2, 0.0);
    b.cyl(Surface::Timber, o - Vec3::Z * 0.2, 0.42, 0.9, 10, true); b.boxr(Surface::Iron, o + Vec3::Z * 0.95, Vec3::new(1.1, 0.42, 0.34), Quat::IDENTITY); lathe(b.mesh(Surface::Iron), Mat4::from_rotation_translation(Quat::from_rotation_y(FRAC_PI_2), o + Vec3::new(0.5, 0.0, 0.98)), &[(0.17, 0.0), (0.02, 0.62)], 8, false);
    // the lodge on top, and the iron water-tank beside it that lights up when the beacon's lit
    let c = land.on(LODGE_AT);
    keep.push((LODGE_AT, 15.0));
    cabin(&mut b, &mut small, set(c, 0.12), 15.0, 13.0, &Cabin { tall: 5.0, steep: 1.05, stone: 1.5, ..LODGE }, 2);
    for s in [-1.0f32, 1.0] { p.prop("bearpost", c + Vec3::new(s * 5.4, -8.6, 0.0), 0.0, 1.9, ONE) }
    let c = land.on(TANK);
    keep.push((TANK, 6.0));
    for i in 0..6 { let a = i as f32 / 6.0 * TAU; tube(b.mesh(Surface::Iron), &[c + Vec3::new(a.cos() * 3.4, a.sin() * 3.4, -2.0), c + Vec3::new(a.cos() * 2.7, a.sin() * 2.7, 7.0)], |_| 0.20, 7); let e = a + TAU / 6.0; tube(b.mesh(Surface::Iron), &[c + Vec3::new(a.cos() * 3.2, a.sin() * 3.2, 1.0), c + Vec3::new(e.cos() * 2.8, e.sin() * 2.8, 5.8)], |_| 0.07, 5) }
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c + Vec3::Z * 6.8), &[(0.01, 0.0), (3.3, 0.1), (3.5, 0.4), (3.5, 1.0), (3.2, 1.1), (3.2, 4.4), (3.5, 4.5), (3.5, 4.9), (3.1, 5.3), (1.9, 6.6), (0.01, 7.1)], 26, false);
    lathe(b.mesh(Surface::Snow), Mat4::from_translation(c + Vec3::Z * 6.9), &[(3.15, 5.35), (2.0, 6.75), (0.01, 7.3)], 20, false);

    p.clear = keep.clone();
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    woods(p, land, false);
    scatter(p, land, false);
    let mut lanes: Vec<(Vec2, Vec2, f32)> = WAY.windows(2).map(|s| (s[0], s[1], 13.0)).collect();
    for (from, way, long) in DOCKS { lanes.push((from, from + way * (long + 60.0), 20.0)); lanes.push((from + way * long, from + way * (long + 420.0), 16.0)) }
    floes(p, land, if low { 1350 } else { 1500 }, 330.0, &lanes);
}

/// Bear Hollow's houses (the smithy's the first), and the tank.
pub const HOLLOW: [(f32, f32); 7] = [(SMITHY.x, SMITHY.y), (294.0, 96.0), (296.0, 142.0), (262.0, 196.0), (168.0, 106.0), (212.0, 120.0), (172.0, 176.0)];
pub const SMITHY: Vec2 = v2(194.0, 76.0);
pub const TANK: Vec2 = v2(194.0, 262.0);

// ---- The ferries, and the beacons' fires ----

pub struct Ice {
    boats: Vec<Vec<(Entity, Mat4)>>,
    /// Each beacon's fire (and the lamp up on the tank, when all three are lit).
    fires: Vec<Vec<Entity>>,
}

pub fn dress(w: &mut World, r: &mut Renderer, land: &Land) -> Result<(), String> {
    let home = ISLES[FROST].home.extend(0.0);
    let (up, notes) = hearth_game::models::upload(r, hearth_assets::load(&crate::body::data("icebreaker.glb"))?);
    for n in notes { eprintln!("icebreaker: {n}") }
    let how = if crate::low() { "icebreaker_low" } else { "icebreaker_near" };
    let mut boats = vec![];
    for _ in 0..2 {
        let mut all = vec![];
        for (m, at, n) in up.parts_with_nodes() {
            if up.file.nodes[n].name != how { continue }
            let e = w.spawn_named("Ice-breaking ferry", Transform::default());
            w.insert(e, m);
            all.push((e, at));
        }
        boats.push(all);
    }
    if boats[0].is_empty() { return Err("icebreaker.glb has no boat in it".into()) }
    let mut fires = vec![];
    for i in 0..4 {
        let c = if i < 3 { land.on(BEACONS[i]) + Vec3::Z * 3.4 } else { land.on(TANK) + Vec3::Z * 15.0 };
        let s = if i < 3 { 1.0 } else { 1.7 };
        let mut all = vec![];
        for (k, (colour, lit)) in [([1.0f32, 0.34, 0.04, 1.0], [5.0f32, 1.3, 0.12]), ([1.0, 0.72, 0.22, 1.0], [7.0, 4.0, 0.9])].into_iter().enumerate() {
            let mut b = Builder::new();
            for j in 0..7 { let a = j as f32 * 0.9 + k as f32; let t = 1.0 - 0.32 * k as f32; lump(b.mesh(Surface::Snow), Vec3::new(a.cos() * 0.42, a.sin() * 0.42, 0.5 + 0.34 * j as f32) * s * t, Vec3::new(0.62 - 0.06 * j as f32, 0.62 - 0.06 * j as f32, 0.95) * s * t, Quat::from_rotation_z(a), 6, |_| 1.0) }
            let e = w.spawn_named("Beacon's fire", Transform::at(home + c));
            w.insert(e, hearth_game::Model { mesh: r.add_mesh(&b.finish().parts.remove(0).1)?, material: Material { color: colour, emissive: lit, no_shadow: true, roughness: 1.0, ..Material::default() } });
            w.insert(e, hearth_game::Hidden);
            all.push(e);
        }
        fires.push(all);
    }
    w.insert_resource(Ice { boats, fires });
    Ok(())
}

/// Where a ferry is at any moment, and which way she's heading: dock to dock and back, a while at each.
pub fn ferry(t: f32, k: usize) -> (Vec2, f32) {
    let legs: Vec<f32> = WAY.windows(2).map(|s| s[0].distance(s[1])).collect();
    let half: [f32; 2] = [legs[..4].iter().sum(), legs[4..].iter().sum()];
    let (speed, rest) = (6.5f32, 16.0f32);
    let whole = 2.0 * (half[0] + half[1]) / speed + 4.0 * rest;
    let mut t = (t + k as f32 * whole * 0.5).rem_euclid(whole);
    // (the four runs: west to south, south to east, and back)
    for run in 0..4 {
        let (from, to) = [(0usize, 4usize), (4, 8), (8, 4), (4, 0)][run];
        let long = half[usize::from(run == 1 || run == 2)];
        let line: Vec<Vec2> = if from < to { WAY[from..=to].to_vec() } else { WAY[to..=from].iter().rev().copied().collect() };
        let along = |mut s: f32| { for e in line.windows(2) { let l = e[0].distance(e[1]); if s <= l { return e[0].lerp(e[1], s / l) } s -= l } line[line.len() - 1] };
        let take = long / speed;
        if t < take + rest {
            let u = smooth(0.0, 1.0, (t / take).min(1.0));
            let s = long * (0.35 * u + 0.65 * (t / take).min(1.0));
            let (a, c) = (along((s - 9.0).max(0.0)), along((s + 9.0).min(long)));
            return (along(s), crate::play::heading(c - a));
        }
        t -= take + rest;
    }
    (WAY[0], 0.0)
}

pub fn system(w: &mut World) {
    let Some(a) = w.remove_resource::<Ice>() else { return };
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    let home = ISLES[FROST].home;
    let (near, lit) = w.resource::<crate::play::Play>().map_or((false, [false; 4]), |p| {
        let lit = [p.story.has("light_ember"), p.story.has("light_rime"), p.story.has("light_hollow")];
        (w.get::<Transform>(p.captain).is_some_and(|t| t.translation.truncate().distance(home) < 2200.0), [lit[0], lit[1], lit[2], lit[0] && lit[1] && lit[2]])
    });
    for (k, boat) in a.boats.iter().enumerate() {
        let (at, yaw) = ferry(t, k);
        // (the model's bow is to -y; she rides up on the ice and drops)
        let m = Mat4::from_scale_rotation_translation(Vec3::splat(5.2), Quat::from_rotation_z(yaw + std::f32::consts::PI) * Quat::from_rotation_x(0.03 * (t * 0.9 + k as f32).sin()) * Quat::from_rotation_y(0.025 * (t * 0.7).cos()), (home + at).extend(0.25 + 0.16 * (t * 1.1 + k as f32).sin()));
        for &(e, own) in boat {
            crate::south::show(w, e, near);
            if near { let (scale, rotation, translation) = (m * own).to_scale_rotation_translation(); if let Some(x) = w.get_mut::<Transform>(e) { *x = Transform { translation, rotation, scale } } }
        }
    }
    for (i, all) in a.fires.iter().enumerate() {
        for (j, &e) in all.iter().enumerate() {
            crate::south::show(w, e, near && lit[i]);
            if let Some(x) = w.get_mut::<Transform>(e) { let f = noise(Vec2::new(t * 3.1 + i as f32 * 9.0, j as f32), 7420); x.scale = Vec3::new(0.9 + 0.2 * f, 0.9 + 0.2 * f, 0.8 + 0.5 * f); x.rotation = Quat::from_rotation_z(t * 0.7 * (1.0 - 2.0 * j as f32)) }
        }
    }
    w.insert_resource(a);
}

/// (what its docks are called, for the ferry's list)
pub fn stops() -> impl Iterator<Item = &'static str> {
    STOPS.iter().map(|s| s.0)
}

