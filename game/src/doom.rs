//! Doom Island, the West Sea's starter isle (Jacob, Dec 31, 2026: "Go ahead and start working on the West Blue"). The layout, the people and the quest are his own:
//! `art/Doom-016.png`, `art/Miniature island of castles, canyons, and harbors.png`, `art/Frostfang and Doom Island Cast.png` and the browser version (`west` in
//! `browser/index.html`). The king's castle on its ridge in the north-west, Ashen Heights and its quarry under it, where the half-giants live,
//! the oasis and its ruins in the south, the white harbour in the east with the Marines' outpost over it, the raiders in the red canyons to the
//! north, and the great arch in the middle. Measured from its own middle; +y is north.

use crate::camps::{fire, lookout, loot, palisade, ridge, stakes};
use crate::isles::ISLES;
use crate::land::{fbm, hash, noise, smooth, Land};
use crate::place::Place;
use crate::settle::{barrel, boats, crate_box, facing, grow, rocks, set};
use crate::sky::{glow, lathe, lump, rope, stand, tube};
use crate::towns::{flags, lamp, seat, some, stall, well};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use hearth_world::{Entity, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const DOOM: usize = 35;
pub const HARBOR: Vec2 = Vec2::new(300.0, -190.0);
pub const CASTLE: Vec2 = Vec2::new(-190.0, 222.0);
pub const QUARRY: Vec2 = Vec2::new(-330.0, -58.0);
pub const RAIDERS: Vec2 = Vec2::new(160.0, 262.0);
pub const ARCH: Vec2 = Vec2::new(24.0, 36.0);
/// The oasis: its pool, how wide, and the spring in the rocks over it.
pub const POOL: (Vec2, f32) = (Vec2::new(-30.0, -176.0), 33.0);
pub const SPRING: Vec2 = Vec2::new(-30.0, -126.0);
/// Where the sluice's spindle stands, by the pool, and the king's order by his gate.
pub const SPINDLE: Vec2 = Vec2::new(-30.0, -226.0);
pub const ORDER: Vec2 = Vec2::new(-180.5, 156.0);
/// How high the castle's ridge is, and its great hall's floor over that.
pub const RIDGE: f32 = 70.0;
pub const FLOOR: f32 = 0.9;
pub const DAIS: f32 = 0.9;
/// The two aqueducts: from the spring to the harbour's cistern and to Ashen Heights (x, y, how high the water runs).
pub const RUNS: [[Vec3; 4]; 2] = [
    [Vec3::new(-20.0, -124.0, 19.0), Vec3::new(90.0, -112.0, 17.6), Vec3::new(200.0, -132.0, 14.6), Vec3::new(262.0, -160.0, 11.6)],
    [Vec3::new(-40.0, -124.0, 19.6), Vec3::new(-130.0, -104.0, 19.0), Vec3::new(-230.0, -66.0, 18.4), Vec3::new(-292.0, -44.0, 18.0)],
];

fn bump(p: Vec2, c: Vec2, out: f32, into: f32, k: u32) -> f32 {
    smooth(out, into, p.distance(c) + (fbm(p / 26.0, k) - 0.5) * 46.0 + (noise(p / 8.0, k + 7) - 0.5) * 7.0)
}

pub fn shore(p: Vec2) -> f32 {
    let q = p / Vec2::new(478.0, 436.0);
    let a = q.y.atan2(q.x);
    let d = (1.0 + 0.045 * (3.0 * a + 0.7).sin() + 0.03 * (5.0 * a + 2.1).sin() - q.length()) * 440.0 + (fbm(p / 64.0, 4100) - 0.5) * 56.0 + (fbm(p / 19.0, 4110) - 0.5) * 15.0;
    // (the harbour's bay: its quay has deep water before it)
    d.min(p.distance(Vec2::new(455.0, -200.0)) - 66.0 + (fbm(p / 17.0, 4120) - 0.5) * 10.0)
}

/// How far into the red canyons a place is.
pub fn red(p: Vec2) -> f32 {
    smooth(96.0, 176.0, p.y + 0.10 * p.x + (fbm(p / 40.0, 4130) - 0.5) * 60.0) * smooth(112.0, 164.0, p.distance(CASTLE)) * smooth(70.0, 130.0, p.distance(CASTLE + Vec2::new(-96.0, 26.0)))
}

pub fn height(p: Vec2, d: f32, way: f32) -> f32 {
    let shore = if d < 0.0 { (d * 0.16).max(-22.0) } else { 3.0 * (1.0 - (-d / 17.0).exp()) };
    let inner = smooth(14.0, 90.0, d);
    // dunes, highest in the middle of the isle
    let mut h = shore + inner * (5.0 * smooth(-260.0, 40.0, p.y) + 9.0 * crate::far::dunes(p * 0.8) * smooth(10.0, 46.0, way) * smooth(60.0, 110.0, p.distance(POOL.0)) + 3.0 * fbm(p / 50.0, 4140));
    // the castle's ridge, rough-sided, running off to the west
    let crag = 1.0 - (fbm(p / 21.0, 4150) * 2.0 - 1.0).abs();
    let over = |h: f32, v: f32| if v > 0.01 { h.max(v) } else { h };
    h = over(h, RIDGE * bump(p, CASTLE, 156.0, 86.0, 4160) * (0.90 + 0.10 * crag) * smooth(0.0, 44.0, d));
    h = over(h, 40.0 * bump(p, CASTLE + Vec2::new(-96.0, 26.0), 120.0, 50.0, 4170) * (0.8 + 0.3 * crag) * smooth(0.0, 40.0, d));
    // the quarry: cut back into the ridge's foot in steps
    let q = p - QUARRY;
    let cut = smooth(92.0, 74.0, q.x.abs() + (noise(p / 12.0, 4180) - 0.5) * 8.0) * smooth(40.0, 48.0, q.y) * smooth(150.0, 134.0, q.y);
    if cut > 0.0 {
        let s = ((q.y - 50.0) / 15.0).max(0.0);
        let step = 15.0 + 7.0 * (s.floor() + smooth(0.0, 0.10, s.fract())).min(5.0);
        h += (step - h) * cut;
    }
    // the outpost's bluff
    h = over(h, 33.0 * bump(p, Vec2::new(345.0, 84.0), 104.0, 50.0, 4190) * (0.9 + 0.12 * crag) * smooth(0.0, 34.0, d));
    // the canyons: flat-topped, in layers, with sand between
    let open = red(p).min(smooth(50.0, 92.0, p.distance(RAIDERS))).min(smooth(14.0, 52.0, way)).min(smooth(4.0, 70.0, d));
    let broad = noise(p / 88.0, 4200) * 0.80 + noise(p / 47.0, 4205) * 0.16 - 0.62 * (1.0 - open);
    let m = broad + 0.05 * fbm(p / 17.0, 4210);
    // (each layer sheer, a ledge at its top)
    let layer = |at: f32, high: f32| high * (smooth(at, at + 0.022, m) * 0.86 + smooth(at + 0.022, at + 0.09, m) * 0.14);
    let top = layer(0.42, 26.0) + layer(0.50, 24.0) + layer(0.57, 20.0);
    h += top * smooth(0.0, 0.3, open) + 1.6 * smooth(0.40, 0.43, m) * fbm(p / 9.0, 4215);
    // the spring's rocks, and the pool under them
    h = over(h, 20.0 * bump(p, SPRING + Vec2::new(0.0, 12.0), 34.0, 13.0, 4220));
    let w = p.distance(POOL.0) + (fbm(p / 15.0, 4230) - 0.5) * 11.0;
    h += (3.3 - h) * smooth(64.0, 50.0, w) * smooth(-132.0, -146.0, p.y);
    h + (-2.6 - h) * smooth(POOL.1 + 5.0, POOL.1 - 6.0, w)
}

/// What the ground looks like: how much of it is red rock, pale cut stone, green by the water, or paved.
pub fn colour(p: Vec2, h: f32, steep: f32, c: Vec3, broad: f32, fine: f32, grain: f32) -> Vec3 {
    let v = Vec3::new;
    // the wind's ripples
    let ripple = ((p.x * 0.35 + p.y) * 2.3 + fbm(p / 5.0, 4240) * 9.0).sin() * 0.5 + 0.5;
    let mut c = c * (0.93 + 0.09 * ripple);
    let rocky = smooth(0.55, 0.95, steep + (fine - 0.5) * 0.3);
    let bands = noise(Vec2::new(h * 0.42 + broad * 1.3, 0.5), 4250) * 0.65 + 0.35 * fine;
    let rust = v(0.52, 0.22, 0.12).lerp(v(0.84, 0.45, 0.26), bands);
    let r = red(p);
    c = c.lerp(rust, r * rocky.max(smooth(28.0, 36.0, h) * 0.85)).lerp(v(0.90, 0.60, 0.38) * (0.9 + 0.15 * grain), r * (1.0 - rocky) * 0.45 * smooth(28.0, 20.0, h));
    // the quarry: white where it's been cut
    let q = p - QUARRY;
    let cut = smooth(90.0, 78.0, q.x.abs()) * smooth(-34.0, -20.0, q.y) * smooth(152.0, 138.0, q.y);
    let block = ((h / 1.75).fract() < 0.10) as i32 as f32 * smooth(0.5, 1.0, steep);
    c = c.lerp(v(0.84, 0.77, 0.65).lerp(v(0.95, 0.90, 0.80), fine) * (0.92 + 0.10 * grain) * (1.0 - 0.28 * block), cut * 0.85);
    // green round the pool, thinning out; dark under the water
    let w = p.distance(POOL.0) + (fbm(p / 15.0, 4230) - 0.5) * 11.0;
    c = c.lerp(v(0.26, 0.40, 0.14).lerp(v(0.48, 0.55, 0.22), fine) * (0.78 + 0.35 * grain), smooth(66.0, 40.0, w + (broad - 0.5) * 30.0) * 0.95).lerp(v(0.15, 0.36, 0.33), smooth(0.4, -1.2, h) * smooth(44.0, 36.0, w));
    // scrub in the hollows
    c = c.lerp(v(0.50, 0.48, 0.26) * (0.8 + 0.3 * grain), smooth(0.64, 0.74, fbm(p / 16.0, 4260)) * 0.5 * smooth(2.4, 3.4, h) * (1.0 - rocky));
    // flags in the market and in the castle's court
    let i = (p / 1.7).floor();
    let e = (p / 1.7 - i - 0.5).abs().max_element();
    let laid = v(0.80, 0.70, 0.54) * (0.82 + 0.24 * hash(i.x as i32, i.y as i32, 4270)) * (1.0 - 0.28 * smooth(0.43, 0.49, e)) * (0.94 + 0.1 * fine);
    let court = (47.0 - (p - CASTLE).abs().max_element()).max((31.0 - p.distance(HARBOR - Vec2::X * 4.0)) + (broad - 0.5) * 8.0).max((p.x - 322.0).min(372.0 - p.x).min(20.0 - (p.y + 190.0).abs()));
    c.lerp(laid, smooth(-0.5, 1.5, court))
}

// ---- Building ----

const SAND: Surface = Surface::PaleStone;
const RED: Surface = Surface::Snow;

/// Teeth along the top of a wall, from one place to another.
pub fn teeth(b: &mut Builder, a: Vec3, c: Vec3, big: f32) {
    let (d, long) = ((c - a).normalize_or_zero(), a.distance(c));
    let q = Quat::from_rotation_z(d.y.atan2(d.x));
    let n = (long / (big * 1.9)).round().max(1.0) as i32;
    b.boxr(SAND, (a + c) / 2.0 + Vec3::Z * big * 0.2, Vec3::new(long, big * 0.55, big * 0.4), q);
    for i in 0..n { b.boxr(SAND, a + d * (i as f32 + 0.5) / n as f32 * long + Vec3::Z * big * 0.85, Vec3::new(big, big * 0.55, big), q) }
}

/// A square tower of cut stone: a battered foot, slits, a jutting top with teeth, and (`flag`) the king's colours over it.
pub fn tower(b: &mut Builder, small: &mut Builder, c: Vec3, w: f32, h: f32, turn: f32, flag: bool) {
    let q = Quat::from_rotation_z(turn);
    for (k, grow) in [(0.0f32, 1.18f32), (1.6, 1.12), (3.4, 1.06)] { b.boxr(SAND, c + Vec3::Z * (k - 0.6), Vec3::new(w * grow, w * grow, 3.4), q) }
    b.boxr(SAND, c + Vec3::Z * h / 2.0, Vec3::new(w, w, h), q);
    for z in [h * 0.52, h * 0.80] { b.boxr(Surface::Stone, c + Vec3::Z * z, Vec3::new(w + 0.3, w + 0.3, 0.35), q) }
    b.boxr(SAND, c + Vec3::Z * (h + 0.2), Vec3::new(w * 1.16, w * 1.16, 1.5), q);
    for k in 0..4 {
        let t = q * Quat::from_rotation_z(k as f32 * FRAC_PI_2);
        let e = w * 0.58 - 0.3;
        teeth(b, c + t * Vec3::new(-e, -e, h + 0.9), c + t * Vec3::new(e, -e, h + 0.9), 0.95);
        for i in 0..4 { let x = (i as f32 - 1.5) * w * 0.28; b.boxr(SAND, c + t * Vec3::new(x, -w * 0.54, h - 1.0), Vec3::new(0.45, 0.7, 1.1), t) }
        for z in [h * 0.36, h * 0.66] { b.boxr(Surface::Iron, c + t * Vec3::new(0.0, -w / 2.0 - 0.02, z), Vec3::new(0.34, 0.12, 1.9), t); b.boxr(Surface::Stone, c + t * Vec3::new(0.0, -w / 2.0 - 0.06, z - 1.15), Vec3::new(0.9, 0.25, 0.25), t) }
    }
    if flag { pennant(b, small, c + Vec3::Z * (h + 0.9), 7.0, 0.55) }
}

/// A long swallow-tailed flag in the king's crimson.
fn pennant(b: &mut Builder, small: &mut Builder, c: Vec3, h: f32, to: f32) {
    b.cyl(Surface::Timber, c - Vec3::Z * 0.3, 0.13, h + 0.3, 7, true);
    lump(small.mesh(Surface::Gold), c + Vec3::Z * (h + 0.15), Vec3::splat(0.24), Quat::IDENTITY, 6, |_| 1.0);
    let (d, side) = (Vec3::new(to.cos(), to.sin(), 0.0), Vec3::new(-to.sin(), to.cos(), 0.0));
    let (w, t) = (h * 0.62, h * 0.26);
    crate::far::sheet(small.mesh(RED), 5, 11, true, |i, j| {
        let (u, k) = (j as f32 / 10.0, i as f32 / 4.0);
        let tail = 1.0 - 0.30 * u.powi(3) * (1.0 - (k * 2.0 - 1.0).abs());
        c + Vec3::Z * (h - 0.2 - (k - 0.5) * t * (1.0 - 0.45 * u) - t * 0.5 - 0.08 * w * u * u) + d * (0.12 + u * w * tail) + side * (u * 6.0 + k).sin() * 0.10 * w * u
    });
}

/// One of the king's banners on a wall facing -y: crimson, edged in gold, his sun on it, cut to a point. `c`: the middle of its top.
pub fn royal(small: &mut Builder, c: Vec3, w: f32, h: f32) {
    small.boxr(Surface::Gold, c + Vec3::Z * 0.1, Vec3::new(w + 0.7, 0.16, 0.16), Quat::IDENTITY);
    small.boxr(Surface::Gold, c + Vec3::new(0.0, 0.02, -h * 0.43), Vec3::new(w + 0.3, 0.05, h * 0.86), Quat::IDENTITY);
    small.boxr(RED, c + Vec3::new(0.0, -0.02, -h * 0.425), Vec3::new(w, 0.07, h * 0.85), Quat::IDENTITY);
    for (k, s, y) in [(1.0f32, Surface::Gold, 0.0f32), (0.86, RED, -0.05)] {
        let (e, z) = (w / 2.0 * k + if k == 1.0 { 0.15 } else { 0.0 }, -h * 0.855);
        small.tri(s, c + Vec3::new(-e, y, z), c + Vec3::new(e, y, z), c + Vec3::new(0.0, y, z - h * 0.145 * k), Vec3::NEG_Y);
    }
    sun(small, c + Vec3::new(0.0, -0.10, -h * 0.36), Vec3::NEG_Y, w * 0.40);
}

/// The sun of the king's house: a gilt disc and its rays, flat against a wall facing `out`.
pub fn sun(b: &mut Builder, c: Vec3, out: Vec3, r: f32) {
    let q = Quat::from_rotation_arc(Vec3::Z, out);
    lump(b.mesh(Surface::Gold), c, (q * Vec3::new(r * 0.42, r * 0.42, 0.0)).abs() + out.abs() * 0.12, Quat::IDENTITY, 9, |_| 1.0);
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; let d = q * Vec3::new(a.cos(), a.sin(), 0.0); b.boxr(Surface::Gold, c + d * r * 0.72, Vec3::new(r * 0.42, 0.14 * r, 0.10), Quat::from_mat3(&glam::Mat3::from_cols(d, out.cross(d), out))) }
}

/// An arch of cut blocks, `w` across inside and `h` to its crown, `deep` through and `thick` round, standing at `at` and looking along its -y.
pub fn arch(b: &mut Builder, at: Mat4, w: f32, h: f32, deep: f32, thick: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let r = w / 2.0 + thick / 2.0;
    let post = h - w / 2.0;
    let n = ((post / (thick * 0.62)).ceil() as i32).max(1);
    let j = |i: i32, s: u32| hash(i, k, 4300 + s) - 0.5;
    for s in [-1.0f32, 1.0] { for i in 0..n {
        let t = post / n as f32;
        let m = i * 2 + (s > 0.0) as i32;
        b.boxr(SAND, c + q * Vec3::new(s * r + 0.10 * thick * j(m, 1), 0.10 * thick * j(m, 2), (i as f32 + 0.5) * t - 0.3), Vec3::new(thick * (1.04 + 0.14 * j(m, 3)), deep * (1.0 + 0.10 * j(m, 4)), t + 0.05), q * Quat::from_rotation_z(0.06 * j(m, 5)));
    } }
    let m = 11;
    for i in 0..m {
        let a = PI * (i as f32 + 0.5) / m as f32;
        let o = Vec3::new(a.cos() * r, 0.08 * thick * j(i, 6), post - 0.3 + a.sin() * r);
        let wide = PI * (r + thick / 2.0) / m as f32;
        b.boxr(SAND, c + q * o, Vec3::new(wide * 1.02, deep * (1.0 + 0.12 * j(i, 7)), thick * if i == m / 2 { 1.25 } else { 1.0 + 0.1 * j(i, 8) }), q * Quat::from_rotation_y(-(a - FRAC_PI_2)));
    }
}

/// A flat-roofed house of white mud and plaster: one or two boxes, a stair up the side, beams' ends, an awning. Its front is -y.
pub fn white_house(b: &mut Builder, small: &mut Builder, at: Mat4, w: f32, d: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let j = |n: i32| hash(k, n, 4320);
    let h = 3.4 + 0.5 * j(1);
    let two = j(2) > 0.38;
    b.boxr(Surface::Stone, v(0.0, 0.0, -0.5), Vec3::new(w + 0.35, d + 0.35, 1.7), q);
    let mut boxes = vec![(0.0f32, 0.0f32, w, d, 0.2f32, h)];
    if two { let (ww, dd) = (w * (0.50 + 0.14 * j(3)), d * (0.66 + 0.2 * j(4))); boxes.push(((w - ww) * 0.5 * if j(5) > 0.5 { 1.0 } else { -1.0 }, (d - dd) * 0.5, ww, dd, h + 0.1, 2.9)) }
    for (n, &(x, y, w, d, z, h)) in boxes.iter().enumerate() {
        b.boxr(Surface::Plaster, v(x, y, z + h / 2.0), Vec3::new(w, d, h), q);
        // a parapet all round, a little higher at its corners
        for s in [-1.0f32, 1.0] {
            b.boxr(Surface::Plaster, v(x + s * (w / 2.0 - 0.16), y, z + h + 0.26), Vec3::new(0.36, d + 0.02, 0.62), q);
            b.boxr(Surface::Plaster, v(x, y + s * (d / 2.0 - 0.16), z + h + 0.26), Vec3::new(w + 0.02, 0.36, 0.62), q);
            for e in [-1.0f32, 1.0] { b.boxr(Surface::Plaster, v(x + s * (w / 2.0 - 0.2), y + e * (d / 2.0 - 0.2), z + h + 0.42), Vec3::new(0.56, 0.56, 1.0), q) }
        }
        // beams' ends
        let m = (w / 1.05) as i32;
        for i in 0..m { small.boxr(Surface::Timber, v(x + (i as f32 + 0.5) / m as f32 * w - w / 2.0, y - d / 2.0 - 0.14, z + h - 0.40), Vec3::new(0.17, 0.5, 0.17), q) }
        // windows: small, deep, shuttered, a grille in some
        for (turn, out, wide) in [(0.0f32, d / 2.0, w), (FRAC_PI_2, w / 2.0, d), (-FRAC_PI_2, w / 2.0, d), (PI, d / 2.0, w)] {
            let t = q * Quat::from_rotation_z(turn);
            let mid = v(x, y, 0.0);
            for (i, u) in [-0.27f32, 0.27].into_iter().enumerate() {
                if turn == 0.0 && n == 0 && i == (j(6) > 0.5) as usize || wide < 2.6 { continue }
                let o = |dx: f32, dy: f32, dz: f32| mid + t * Vec3::new(u * wide + dx, -out - dy, z + h * 0.55 + dz);
                b.boxr(Surface::Frame, o(0.0, 0.03, 0.0), Vec3::new(1.05, 0.12, 1.35), t);
                b.boxr(Surface::LitGlass, o(0.0, 0.07, 0.0), Vec3::new(0.72, 0.10, 1.02), t);
                if j(7 + i as i32) > 0.5 { for g in 0..3 { small.boxr(Surface::Timber, o((g as f32 - 1.0) * 0.24, 0.14, 0.0), Vec3::new(0.06, 0.06, 1.02), t) } for g in 0..2 { small.boxr(Surface::Timber, o(0.0, 0.15, g as f32 * 0.4 - 0.2), Vec3::new(0.74, 0.05, 0.05), t) } }
                else { for s in [-1.0f32, 1.0] { b.boxr(Surface::Shutter, o(s * 0.78, 0.07, 0.0), Vec3::new(0.46, 0.08, 1.16), t) } }
            }
        }
    }
    // the door, in an arch of its own
    let x = if j(6) > 0.5 { w * 0.27 } else { -w * 0.27 };
    b.boxr(Surface::Frame, v(x, -d / 2.0 - 0.05, 1.45), Vec3::new(1.5, 0.18, 2.5), q);
    b.boxr(Surface::Door, v(x, -d / 2.0 - 0.10, 1.32), Vec3::new(1.12, 0.18, 2.2), q);
    b.boxr(Surface::Stone, v(x, -d / 2.0 - 0.55, 0.14), Vec3::new(1.9, 0.9, 0.3), q);
    // cloth over it
    if j(9) > 0.25 {
        let cloth = [Surface::Awning, RED, Surface::Shutter, Surface::Awning][(j(10) * 4.0) as usize % 4];
        crate::far::sheet(small.mesh(cloth), 4, 9, true, |i, e| { let (t, u) = (i as f32 / 3.0, e as f32 / 4.0 - 1.0); v(x + u * 1.7, -d / 2.0 - 2.1 * t, 3.05 - 0.75 * t - 0.12 * (u * PI * 1.5).cos().abs() * t - 0.10 * (t * PI).sin()) });
        for s in [-1.0f32, 1.0] { small.boxr(Surface::Timber, v(x + s * 1.6, -d / 2.0 - 2.0, 1.1), Vec3::new(0.09, 0.09, 2.5), q) }
    }
    if two {
        // the stair up to the roof
        let s = if boxes[1].0 > 0.0 { -1.0f32 } else { 1.0 };
        let n = 10;
        for i in 0..n { let f = (i as f32 + 0.5) / n as f32; b.boxr(Surface::Plaster, v(s * (w / 2.0 + 0.5), -d * 0.42 + d * 0.84 * f, (h + 0.1) * f / 2.0 + 0.05), Vec3::new(1.0, d * 0.84 / n as f32 + 0.02, (h + 0.1) * f + 0.1), q) }
        // what's up there: a line of washing, pots, rugs over the edge
        let (a, e) = (v(-s * w * 0.0 + s * (w / 2.0 - 0.5), -d / 2.0 + 0.5, h + 2.0), v(s * (w / 2.0 - 0.5), d / 2.0 - 0.5, h + 2.0));
        for p in [a, e] { small.boxr(Surface::Timber, p - Vec3::Z * 0.8, Vec3::new(0.08, 0.08, 1.9), q) }
        for i in 0..4 { let p = a.lerp(e, (i as f32 + 0.6) / 4.4); small.boxr([Surface::Frame, RED, Surface::Awning, Surface::Shutter][(i + k).rem_euclid(4) as usize], p - Vec3::Z * 0.45, Vec3::new(0.04, 0.85, 1.0), q) }
    }
    small.boxr(if k % 2 == 0 { RED } else { Surface::Awning }, v(-x, -d / 2.0 - 0.06, h - 0.25), Vec3::new(1.3, 0.06, 1.7), q);
    for i in 0..3 { let o = v(-x * 1.25 + i as f32 * 0.62, -d / 2.0 - 0.5, 0.0); lathe(small.mesh(Surface::Terracotta), Mat4::from_translation(o), &[(0.14, 0.0), (0.27, 0.22), (0.28, 0.42), (0.13, 0.62), (0.17, 0.70), (0.001, 0.68)], 9, false) }
}

/// A great pole tent: its cloth in panels, sagging from peak to eave, a frill round it. `r` across, `h` high.
pub fn tent(b: &mut Builder, small: &mut Builder, c: Vec3, r: f32, h: f32, turn: f32, k: i32) {
    let n = if r > 6.0 { 14 } else { 9 };
    let eave = h * 0.30;
    let door = |a: f32| ((a - turn + PI).rem_euclid(TAU) - PI).abs() < TAU / n as f32 * 0.9;
    let rows = 7;
    crate::far::sheet(small.mesh(RED), rows, n * 2 + 1, true, |i, j| {
        let (t, a) = (i as f32 / (rows - 1) as f32, j as f32 / (n * 2) as f32 * TAU);
        let out = r * (0.05 + 0.95 * t) * if j % 2 == 1 { 0.96 } else { 1.0 };
        c + Vec3::new(a.cos() * out, a.sin() * out, eave + (h - eave) * (1.0 - t).powf(1.45) - if j % 2 == 1 { 0.20 * t } else { 0.0 })
    });
    for j in 0..n {
        let (a, e) = (j as f32 / n as f32 * TAU, (j + 1) as f32 / n as f32 * TAU);
        let p = |a: f32, z: f32, out: f32| c + Vec3::new(a.cos() * r * out, a.sin() * r * out, z);
        let m = (a + e) / 2.0;
        small.boxr(if j % 2 == 0 { Surface::Gold } else { RED }, p(m, eave - 0.22, 1.0), Vec3::new(0.05, r * TAU / n as f32, 0.5), Quat::from_rotation_z(m));
        b.boxr(Surface::Timber, p(a, eave / 2.0 - 0.2, 0.98), Vec3::new(0.16, 0.16, eave + 0.3), Quat::IDENTITY);
        if !door(m) { b.boxr(Surface::Door, p(m, eave * 0.45, 0.93), Vec3::new(0.10, r * TAU / n as f32, eave * 0.92), Quat::from_rotation_z(m)); small.boxr(RED, p(m, eave * 0.46, 0.96), Vec3::new(0.06, r * TAU / n as f32, eave * 0.94), Quat::from_rotation_z(m)) }
        rope(small, &[p(a, eave, 1.0), p(a, 0.0, 1.0 + 1.7 / r.max(3.0))], 0.035);
    }
    b.cyl(Surface::Timber, c - Vec3::Z * 0.4, 0.16 + r * 0.01, h + 1.6, 8, true);
    if k % 2 == 0 { pennant(b, small, c + Vec3::Z * (h - 0.4), 3.4 + r * 0.2, 0.55) }
}

fn skull_sign(small: &mut Builder, c: Vec3, out: Vec3, r: f32) {
    // the raiders' mark: two crossed blades in bone white
    let side = Vec3::new(-out.y, out.x, 0.0);
    for s in [-1.0f32, 1.0] { small.boxr(Surface::Frame, c, Vec3::new(r * 2.0, 0.05, r * 0.24), Quat::from_rotation_arc(Vec3::NEG_Y, out) * Quat::from_rotation_y(s * 0.78)); let _ = side; }
    lump(small.mesh(Surface::Frame), c + out * 0.06, Vec3::splat(r * 0.34), Quat::IDENTITY, 7, |_| 1.0);
}

/// A crane for blocks as big as a cart: a slewing mast of whole trunks. Its jib reaches along `turn`'s +x.
fn derrick(b: &mut Builder, small: &mut Builder, c: Vec3, turn: f32, big: f32, load: f32) {
    let q = Quat::from_rotation_z(turn);
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z) * big;
    for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(s * 0.0, s * 1.5, 0.2), Vec3::new(6.0, 0.6, 0.6) * big, q); b.boxr(Surface::Timber, v(s * 2.4, 0.0, 0.5), Vec3::new(0.6, 4.2, 0.5) * big, q) }
    for s in [-1.0f32, 1.0] { tube(b.mesh(Surface::Timber), &[v(-1.6, s * 1.5, 0.3), v(0.0, s * 0.5, 6.4)], |_| 0.24 * big, 7); tube(b.mesh(Surface::Timber), &[v(1.6, s * 1.5, 0.3), v(0.0, s * 0.5, 6.4)], |_| 0.24 * big, 7) }
    let tip = v(7.6, 0.0, 10.2);
    for s in [-1.0f32, 1.0] { tube(b.mesh(Surface::Timber), &[v(-3.4, s * 0.45, 4.3), v(0.0, s * 0.4, 6.5), tip + q * Vec3::Y * s * 0.2 * big], |t| (0.28 - 0.08 * t) * big, 7) }
    for i in 1..6 { b.boxr(Surface::Timber, v(-3.4, 0.0, 4.3).lerp(tip, i as f32 / 6.0), Vec3::new(0.16, 0.9, 0.16) * big, q) }
    b.boxr(Surface::Stone, v(-3.4, 0.0, 3.5), Vec3::new(1.7, 1.7, 1.6) * big, q);
    // the drum it's wound on
    let hub = Mat4::from_rotation_translation(q * Quat::from_rotation_x(FRAC_PI_2), v(-0.6, 0.0, 2.2));
    lathe(b.mesh(Surface::Timber), hub, &[(0.001, -1.0 * big), (0.55 * big, -1.0 * big), (0.55 * big, 1.0 * big), (0.001, 1.0 * big)], 12, true);
    for i in 0..4 { b.boxr(Surface::Timber, v(-0.6, -1.3, 2.2), Vec3::new(3.0, 0.16, 0.16) * big, q * Quat::from_rotation_y(i as f32 * 0.785)) }
    rope(small, &[v(-0.6, 0.3, 2.7), v(0.0, 0.0, 6.6), tip], 0.07 * big);
    rope(small, &[tip, tip - Vec3::Z * load], 0.07 * big);
    let o = tip - Vec3::Z * (load + 1.3 * big);
    b.boxr(SAND, o, Vec3::new(2.6, 1.7, 1.6) * big, q * Quat::from_rotation_z(0.3));
    for s in [-1.0f32, 1.0] { rope(small, &[tip - Vec3::Z * load, o + q * Quat::from_rotation_z(0.3) * Vec3::new(s * 1.0, 0.0, 0.8) * big], 0.06 * big); small.boxr(Surface::Thatch, o, Vec3::new(0.14, 1.76, 1.66) * big, q * Quat::from_rotation_z(0.3)) }
}

/// Two waves, one over the other: the old mark of the two channels. On a face looking along `out`, `w` across.
pub fn waves(b: &mut Builder, c: Vec3, out: Vec3, w: f32) {
    let side = Vec3::Z.cross(out).normalize_or(Vec3::X);
    for z in [-0.18f32, 0.18] {
        let line: Vec<Vec3> = (0..=16).map(|i| { let u = i as f32 / 8.0 - 1.0; c + side * u * w / 2.0 + Vec3::Z * (z * w + 0.10 * w * (u * PI * 2.0).sin()) }).collect();
        crate::far::tube(b.mesh(Surface::Gold), &line, |_| 0.045 * w, 5);
    }
}

pub fn along(run: &[Vec3; 4], t: f32) -> (Vec3, Vec3) {
    let long: f32 = run.windows(2).map(|s| s[0].distance(s[1])).sum();
    let mut left = t * long;
    for s in run.windows(2) {
        let l = s[0].distance(s[1]);
        if left <= l { return (s[0].lerp(s[1], left / l), (s[1] - s[0]).normalize()) }
        left -= l;
    }
    (run[3], (run[3] - run[2]).normalize())
}

fn aqueduct(b: &mut Builder, land: &Land, run: &[Vec3; 4], k: i32) {
    for s in run.windows(2) {
        let (d, long) = ((s[1] - s[0]).normalize(), s[0].distance(s[1]));
        let q = Quat::from_rotation_z(d.y.atan2(d.x)) * Quat::from_rotation_y(-d.z.asin());
        let m = (s[0] + s[1]) / 2.0;
        // the trough
        b.boxr(SAND, m - Vec3::Z * 0.62, Vec3::new(long + 1.2, 2.5, 0.7), q);
        for e in [-1.0f32, 1.0] { b.boxr(SAND, m + q * Vec3::new(0.0, e * 1.0, 0.05), Vec3::new(long + 1.2, 0.5, 0.95), q); b.boxr(Surface::Stone, m + q * Vec3::new(0.0, e * 1.3, -0.75), Vec3::new(long + 1.2, 0.2, 0.3), q) }
    }
    let long: f32 = run.windows(2).map(|s| s[0].distance(s[1])).sum();
    let n = (long / 9.0) as i32;
    let mut was: Option<Vec3> = None;
    for i in 0..=n {
        let (c, d) = along(run, i as f32 / n as f32);
        let ground = land.at(c.truncate());
        // (none in the road, or under the spring's rocks)
        if land.road(c.truncate()).0 < 4.6 || ground > c.z - 2.2 { was = None; continue }
        let q = Quat::from_rotation_z(d.y.atan2(d.x));
        let h = c.z - 1.0 - ground;
        b.boxr(SAND, c.truncate().extend(ground + h / 2.0 - 0.6), Vec3::new(1.5, 2.0, h + 1.2), q);
        b.boxr(Surface::Stone, c.truncate().extend(ground + 0.3), Vec3::new(2.3, 2.8, 1.6), q);
        b.boxr(Surface::Stone, c.truncate().extend(c.z - 1.55), Vec3::new(2.1, 2.4, 0.35), q);
        // the arch back to the one before
        if let Some(a) = was {
            let (w, mid) = ((c - a).truncate().length() - 1.5, (a + c) / 2.0);
            let m = 7;
            for e in 0..m {
                let t = PI * (e as f32 + 0.5) / m as f32;
                let r = w / 2.0;
                let o = Vec3::new(-t.cos() * r, 0.0, t.sin() * r * 0.62 - r * 0.62);
                b.boxr(SAND, mid + q * o - Vec3::Z * 1.3, Vec3::new(PI * r / m as f32 * 1.02, 1.8, 0.75), q * Quat::from_rotation_y(-(FRAC_PI_2 - t) * 0.72));
            }
        }
        was = Some(c);
    }
    let _ = k;
}

/// Where each aqueduct lets its water down, and how big across the cistern under it is.
pub fn cisterns(land: &Land) -> [(Vec3, f32); 2] {
    [0, 1].map(|k| { let (c, d) = along(&RUNS[k], 1.0); let p = c.truncate() + d.truncate().normalize() * 3.6; (p.extend(land.at(p)), 3.4) })
}

// ---- The places ----

fn castle(p: &mut Place, b: &mut Builder, small: &mut Builder) {
    let c = CASTLE.extend(RIDGE);
    let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
    let (s, h) = (48.0f32, 11.0f32);
    // the curtain wall: open at the gate
    for (a, e) in [((-s, -s), (-8.0, -s)), ((8.0, -s), (s, -s)), ((s, -s), (s, s)), ((s, s), (-s, s)), ((-s, s), (-s, -s))] {
        let (a, e) = (v(a.0, a.1, 0.0), v(e.0, e.1, 0.0));
        let (d, long) = ((e - a).normalize(), a.distance(e));
        let q = Quat::from_rotation_z(d.y.atan2(d.x));
        let out = Vec3::new(d.y, -d.x, 0.0);
        b.boxr(SAND, (a + e) / 2.0 + Vec3::Z * (h / 2.0 - 2.0), Vec3::new(long, 3.0, h + 4.0), q);
        b.boxr(SAND, (a + e) / 2.0 + out * 0.5 + Vec3::Z * 0.2, Vec3::new(long, 3.2, 5.0), q);
        b.boxr(Surface::Stone, (a + e) / 2.0 + Vec3::Z * (h - 1.0), Vec3::new(long, 3.3, 0.4), q);
        teeth(b, a + out * 1.2 + Vec3::Z * h, e + out * 1.2 + Vec3::Z * h, 1.0);
        for i in 0..(long / 13.0) as i32 { let o = a + d * (i as f32 + 0.5) * 13.0; b.boxr(Surface::Iron, o + out * 1.56 + Vec3::Z * 6.0, Vec3::new(0.34, 0.12, 1.8), q) }
    }
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { tower(b, small, v(x * s, y * s, 0.0), 11.0, 19.0, 0.0, true) }
    for (x, y) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, 1.0)] { tower(b, small, v(x * s, y * s, 0.0), 8.0, 15.0, 0.0, false) }
    // the gate: two towers, an arch between, the portcullis up, the king's banners
    for x in [-1.0f32, 1.0] { tower(b, small, v(x * 8.4, -s, 0.0), 8.0, 17.5, 0.0, true); royal(small, v(x * 8.4, -s - 4.15, 14.6), 3.0, 8.4) }
    arch(b, set(v(0.0, -s, 0.0), 0.0), 6.4, 8.0, 5.4, 1.5, 1);
    b.boxa(SAND, v(-4.6, -s - 2.4, 9.4), v(4.6, -s + 2.4, 13.4));
    teeth(b, v(-4.6, -s - 2.2, 13.4), v(4.6, -s - 2.2, 13.4), 0.95);
    for i in 0..7 { b.boxa(Surface::Iron, v(-3.0 + i as f32 - 0.07, -s - 1.3, 5.6), v(-3.0 + i as f32 + 0.07, -s - 1.16, 8.4)) }
    sun(small, v(0.0, -s - 2.5, 11.4), Vec3::NEG_Y, 1.6);
    // the keep, in three steps back and up, and its great hall: walls to walk in between
    let (w, d, y, t) = (21.0f32, 15.0f32, 20.0f32, 2.0f32);
    let hall = 12.0;
    b.boxa(SAND, v(-w - 0.8, y - d - 0.8, -1.5), v(w + 0.8, y + d + 0.8, FLOOR));
    for i in 0..3 { b.boxa(Surface::Stone, v(-5.5, y - d - 1.6 - 0.8 * i as f32, -1.0), v(5.5, y - d - 0.7, FLOOR - 0.28 * (i + 1) as f32)) }
    for x in [-1.0f32, 1.0] {
        b.boxa(SAND, v((x * w).min(x * (w - t)), y - d, FLOOR), v((x * w).max(x * (w - t)), y + d, FLOOR + hall));
        b.boxa(SAND, v((x * 2.6).min(x * w), y - d, FLOOR), v((x * 2.6).max(x * w), y - d + t, FLOOR + hall));
    }
    b.boxa(SAND, v(-w, y + d - t, FLOOR), v(w, y + d, FLOOR + hall));
    b.boxa(SAND, v(-2.6, y - d, FLOOR + 5.4), v(2.6, y - d + t, FLOOR + hall));
    b.boxa(SAND, v(-w - 0.5, y - d - 0.5, FLOOR + hall), v(w + 0.5, y + d + 0.5, FLOOR + hall + 1.6));
    for (a, e) in [((-w, -d), (w, -d)), ((w, -d), (w, d)), ((w, d), (-w, d)), ((-w, d), (-w, -d))] { teeth(b, v(a.0, y + a.1, FLOOR + hall + 1.6), v(e.0, y + e.1, FLOOR + hall + 1.6), 1.05) }
    for (x, e) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { tower(b, small, v(x * w, y + e * d, 0.0), 7.4, 22.0, 0.0, false) }
    let up = FLOOR + hall + 1.6;
    b.boxa(SAND, v(-13.0, y - 8.0, up), v(13.0, y + 11.0, up + 10.0));
    for (a, e) in [((-13.0, -8.0), (13.0, -8.0)), ((13.0, -8.0), (13.0, 11.0)), ((13.0, 11.0), (-13.0, 11.0)), ((-13.0, 11.0), (-13.0, -8.0))] { teeth(b, v(a.0, y + a.1, up + 10.0), v(e.0, y + e.1, up + 10.0), 1.0) }
    tower(b, small, v(0.0, y + 3.0, up + 2.0), 11.0, 21.0, 0.0, true);
    for i in 0..5 { let x = (i as f32 - 2.0) * 4.6; b.boxa(Surface::LitGlass, v(x - 0.6, y - 8.08, up + 3.4), v(x + 0.6, y - 7.9, up + 6.8)); b.boxa(Surface::Stone, v(x - 0.95, y - 8.2, up + 2.9), v(x + 0.95, y - 7.9, up + 3.3)) }
    for x in [-15.0f32, -9.5, 9.5, 15.0] { b.boxa(Surface::LitGlass, v(x - 0.6, y - d - 0.06, 5.0), v(x + 0.6, y - d + 0.1, 9.4)); b.boxa(Surface::Stone, v(x - 1.0, y - d - 0.25, 4.5), v(x + 1.0, y - d + 0.1, 4.9)) }
    for x in [-5.9f32, 5.9] { royal(small, v(x, y - d - 0.14, 12.4), 3.2, 9.0) }
    sun(small, v(0.0, y - d - 0.1, 9.9), Vec3::NEG_Y, 1.9);
    for x in [-1.0f32, 1.0] { b.boxr(Surface::Door, v(x * 3.5, y - d - 1.2, FLOOR + 2.6), Vec3::new(2.4, 0.22, 5.2), Quat::from_rotation_z(x * 1.25)) }
    // inside: pillars, a red carpet, fire bowls, and the throne
    for x in [-1.0f32, 1.0] { for i in 0..4 {
        let o = v(x * 8.0, y - 9.0 + i as f32 * 6.4, FLOOR);
        lathe(b.mesh(Surface::Stone), Mat4::from_translation(o), &[(1.15, 0.0), (1.15, 0.6), (0.80, 0.9), (0.74, 9.6), (1.25, 10.6), (1.3, 12.1)], if crate::low() { 10 } else { 18 }, false);
        small.boxr(RED, o + Vec3::new(-x * 0.84, 0.0, 6.2), Vec3::new(0.06, 1.1, 4.6), Quat::IDENTITY);
        let f = o + Vec3::new(x * 4.6, 2.4, 0.0);
        lathe(b.mesh(Surface::Iron), Mat4::from_translation(f), &[(0.5, 0.0), (0.12, 0.3), (0.12, 1.3), (0.7, 1.7), (0.62, 1.72), (0.001, 1.5)], 9, false);
        glow(small, f + Vec3::Z * 2.0, Vec3::new(0.42, 0.42, 0.5));
    } }
    small.boxa(RED, v(-1.8, y - d - 0.4, FLOOR), v(1.8, y + 7.6, FLOOR + 0.04));
    for e in [-1.0f32, 1.0] { small.boxa(Surface::Gold, v(e * 1.8 - 0.12, y - d - 0.4, FLOOR), v(e * 1.8 + 0.12, y + 7.6, FLOOR + 0.05)) }
    for i in 0..3 { b.boxa(Surface::Stone, v(-6.0 + 0.5 * i as f32, y + 6.8 + 0.5 * i as f32, FLOOR), v(6.0 - 0.5 * i as f32, y + d - t, FLOOR + DAIS * (i + 1) as f32 / 3.0)) }
    let th = v(0.0, y + 10.9, FLOOR + DAIS);
    b.boxa(Surface::Stone, th + Vec3::new(-1.3, -0.5, 0.0), th + Vec3::new(1.3, 1.0, 0.75));
    b.boxa(Surface::Stone, th + Vec3::new(-1.3, 0.7, 0.75), th + Vec3::new(1.3, 1.1, 3.9));
    for e in [-1.0f32, 1.0] { b.boxa(Surface::Gold, th + Vec3::new(e * 1.15 - 0.2, -0.6, 0.75), th + Vec3::new(e * 1.15 + 0.2, 0.8, 1.25)); lump(small.mesh(Surface::Gold), th + Vec3::new(e * 1.15, 0.9, 4.1), Vec3::splat(0.3), Quat::IDENTITY, 8, |_| 1.0) }
    small.boxa(RED, th + Vec3::new(-0.9, -0.45, 0.75), th + Vec3::new(0.9, 0.7, 0.92));
    small.boxa(RED, th + Vec3::new(-0.9, 0.6, 0.9), th + Vec3::new(0.9, 0.71, 3.3));
    sun(small, th + Vec3::new(0.0, 0.55, 4.9), Vec3::NEG_Y, 1.3);
    // the court: the king's own water, running, barrels and barrels of it; stables, a smithy's awning, guards' racks
    let f = v(-24.0, -14.0, 0.0);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(f), &[(5.0, -0.4), (5.0, 0.95), (4.4, 0.95), (4.4, 0.3), (0.001, 0.3)], 20, false);
    lathe(b.mesh(Surface::Glass), Mat4::from_translation(f), &[(4.42, 0.72), (0.001, 0.72)], 20, false);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(f), &[(0.9, 0.2), (0.4, 0.8), (0.34, 2.2), (1.7, 2.7), (1.6, 2.95), (0.3, 2.8), (0.25, 3.7), (0.8, 4.0), (0.001, 4.0)], 14, false);
    lathe(small.mesh(Surface::Glass), Mat4::from_translation(f), &[(1.62, 2.9), (1.9, 2.3), (2.1, 0.7)], 14, true);
    for i in 0..14 { let (r, n) = (i / 5, i % 5); barrel(b, v(-40.0 + n as f32 * 0.85 + 0.4 * (r % 2) as f32, -30.0 + 0.8 * r as f32, 0.0)) }
    for i in 0..6 { barrel(b, v(-39.6 + i as f32 * 0.85, -29.2, 0.93)) }
    for (x, yy, turn) in [(31.0f32, -24.0f32, -FRAC_PI_2), (31.0, 6.0, -FRAC_PI_2), (-35.0, 12.0, FRAC_PI_2)] {
        let q = Quat::from_rotation_z(turn);
        let o = |a: f32, e: f32, z: f32| v(x, yy, 0.0) + q * Vec3::new(a, e, z);
        b.boxr(SAND, o(0.0, 2.6, 2.2), Vec3::new(17.0, 5.0, 5.0), q);
        teeth(b, o(-8.5, 0.3, 4.7), o(8.5, 0.3, 4.7), 0.6);
        for i in 0..4 { let a = (i as f32 - 1.5) * 4.2; b.boxr(Surface::Door, o(a, 0.05, 1.3), Vec3::new(1.5, 0.2, 2.6), q); small.boxr(Surface::LitGlass, o(a + 2.0, 0.05, 2.4), Vec3::new(0.7, 0.12, 0.9), q); small.boxr(Surface::Timber, o(a, -0.25, 2.95), Vec3::new(2.0, 0.6, 0.16), q) }
    }
    for i in 0..5 { let o = v(14.0 + i as f32 * 1.5, -40.0, 0.0); b.boxr(Surface::Timber, o + Vec3::Z * 0.9, Vec3::new(0.14, 0.14, 1.9), Quat::IDENTITY); lump(b.mesh(Surface::Thatch), o + Vec3::Z * 1.35, Vec3::new(0.36, 0.26, 0.55), Quat::IDENTITY, 7, |_| 1.0); b.boxr(Surface::Timber, o + Vec3::Z * 1.5, Vec3::new(1.2, 0.1, 0.1), Quat::IDENTITY) }
    for (x, y) in [(-5.4f32, -34.0f32), (5.4, -34.0), (-5.4, -16.0), (5.4, -16.0), (-5.4, 1.0), (5.4, 1.0)] { lamp(b, v(x, y, 0.0), 3.0) }
    for (x, y) in [(-15.0f32, -24.0f32), (15.0, -12.0), (-16.0, -3.0), (16.0, -28.0)] { p.palms[(x as i32).rem_euclid(3) as usize].push(Mat4::from_scale_rotation_translation(Vec3::splat(8.5), Quat::from_rotation_z(x), v(x, y, -0.2))); p.post(v(x, y, -0.3), 0.24, 3.5) }
}

/// The king's order, nailed up by his gate for everybody to read.
fn order(b: &mut Builder, small: &mut Builder, land: &Land) {
    let c = land.on(ORDER) ;
    for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c + Vec3::new(s * 0.95, 0.5, 1.2), Vec3::new(0.16, 0.16, 2.9), Quat::IDENTITY) }
    b.boxr(Surface::Door, c + Vec3::new(0.0, 0.5, 1.7), Vec3::new(2.1, 0.10, 1.4), Quat::IDENTITY);
    small.boxr(Surface::Frame, c + Vec3::new(0.0, 0.43, 1.72), Vec3::new(1.05, 0.03, 1.15), Quat::IDENTITY);
    for i in 0..6 { small.boxr(Surface::Timber, c + Vec3::new(-0.04 * (i % 3) as f32, 0.41, 2.08 - 0.13 * i as f32), Vec3::new(0.72 - 0.08 * (i % 3) as f32, 0.02, 0.035), Quat::IDENTITY) }
    lump(small.mesh(RED), c + Vec3::new(0.3, 0.40, 1.28), Vec3::new(0.11, 0.03, 0.11), Quat::IDENTITY, 6, |_| 1.0);
}

fn heights(b: &mut Builder, small: &mut Builder, land: &Land) {
    let on = |x: f32, y: f32| land.on(QUARRY + Vec2::new(x, y));
    // doors cut in the quarry's face, as high as the people who go in by them
    for (i, x) in [-54.0f32, -18.0, 20.0, 56.0].into_iter().enumerate() {
        let c = on(x, 30.0).truncate().extend(15.0);
        let v = |dx: f32, dy: f32, z: f32| c + Vec3::new(dx, dy, z);
        let (w, h) = if i % 2 == 0 { (8.4f32, 11.0f32) } else { (7.0, 9.0) };
        // (a front of great blocks, a step back at the top)
        for s in [-1.0f32, 1.0] { b.boxa(SAND, v((s * w / 2.0).min(s * 15.0), 6.0, -1.5), v((s * w / 2.0).max(s * 15.0), 19.0, h + 2.0)); b.boxa(SAND, v((s * (w / 2.0 + 0.4)).min(s * 13.0), 8.0, h + 1.8), v((s * (w / 2.0 + 0.4)).max(s * 13.0), 20.0, h + 5.4)); b.boxa(Surface::Stone, v((s * w / 2.0).min(s * 15.3), 5.7, h + 1.5), v((s * w / 2.0).max(s * 15.3), 19.0, h + 2.1)) }
        b.boxa(SAND, v(-w / 2.0, 6.0, h - 0.2), v(w / 2.0, 19.0, h + 5.0));
        b.boxa(SAND, v(-w / 2.0, 12.6, -1.0), v(w / 2.0, 19.0, h));
        arch(b, set(v(0.0, 6.0, 0.0), 0.0), w, h, 2.4, 1.7, 20 + i as i32);
        if i != 1 {
            // doors of whole planks, one ajar
            for s in [-1.0f32, 1.0] { let q = Quat::from_rotation_z(if s > 0.0 && i == 0 { 0.95 } else { 0.0 }); let o = v(s * w / 4.0, 8.0, h * 0.40) + if i == 0 && s > 0.0 { Vec3::new(1.0, -1.6, 0.0) } else { Vec3::ZERO }; b.boxr(Surface::Door, o, Vec3::new(w / 2.0 - 0.05, 0.5, h * 0.80), q); for z in [-0.28f32, 0.05, 0.34] { b.boxr(Surface::Iron, o + Vec3::new(0.0, 0.0, z * h * 0.8) - q * Vec3::Y * 0.27, Vec3::new(w / 2.0 - 0.3, 0.08, 0.4), q) } }
        } else {
            glow(small, v(0.0, 11.6, 4.6), Vec3::new(0.7, 0.7, 0.9));
            b.cyl(Surface::Iron, v(0.0, 11.6, 0.0), 0.16, 4.0, 8, true);
        }
        for s in [-1.0f32, 1.0] {
            small.boxa(RED, v(s * (w / 2.0 + 3.6) - 1.1, 5.9, h * 0.30), v(s * (w / 2.0 + 3.6) + 1.1, 5.98, h * 0.98));
            // (a lozenge in a lozenge: the quarrymen's mark)
            for (r, q) in [(0.95f32, Surface::Gold), (0.62, RED), (0.30, Surface::Gold)] { small.boxr(q, v(s * (w / 2.0 + 3.6), 5.86 - 0.03 * (1.0 - r), h * 0.66), Vec3::new(r * 1.1, 0.04, r * 1.1), Quat::from_rotation_y(FRAC_PI_2 / 2.0)) }
            let f = v(s * (w / 2.0 + 1.6), 3.6, 0.0);
            lathe(b.mesh(Surface::Stone), Mat4::from_translation(f), &[(0.9, -0.5), (0.6, 0.3), (0.5, 2.6), (1.1, 3.3), (1.0, 3.4), (0.001, 3.1)], 10, false);
            glow(small, f + Vec3::Z * 3.9, Vec3::new(0.6, 0.6, 0.75));
        }
    }
    waves(small, on(20.0, 30.0).truncate().extend(15.0) + Vec3::new(0.0, 5.6, 13.0), Vec3::NEG_Y, 3.6);
    // cranes on the steps, blocks cut and waiting, blocks on rollers
    derrick(b, small, on(-46.0, 74.0), -1.1, 1.35, 5.0);
    derrick(b, small, on(44.0, 88.0), -2.2, 1.5, 6.5);
    derrick(b, small, on(-20.0, 8.0), 0.5, 1.1, 5.4);
    for i in 0..some(60) + 16 {
        let q = Vec2::new((hash(i, 1, 4360) - 0.5) * 150.0, 46.0 + 92.0 * hash(i, 2, 4360));
        let o = on(q.x, q.y);
        if land.slope(o.truncate()).length() > 0.35 { continue }
        let s = 1.2 + 1.6 * hash(i, 3, 4360);
        b.boxr(SAND, o + Vec3::Z * s * 0.36, Vec3::new(s * 1.7, s, s * 0.9), Quat::from_rotation_z(0.25 * (hash(i, 4, 4360) - 0.5)));
    }
    for (x, y, n) in [(36.0f32, 12.0f32, 3), (-36.0, 12.0, 2), (60.0, -26.0, 2)] { for i in 0..n { for e in 0..n - i { b.boxr(SAND, on(x + e as f32 * 3.1 + i as f32 * 1.5, y) + Vec3::Z * (0.9 + 1.75 * i as f32), Vec3::new(2.9, 2.0, 1.7), Quat::from_rotation_z(0.05 * (e - i) as f32)) } } }
    let o = on(16.0, -14.0);
    for i in 0..6 { tube(b.mesh(Surface::Timber), &[o + Vec3::new(-3.4 + i as f32 * 1.4, -1.7, 0.22), o + Vec3::new(-3.4 + i as f32 * 1.4, 1.7, 0.22)], |_| 0.22, 8) }
    b.boxr(SAND, o + Vec3::Z * 1.7, Vec3::new(6.0, 2.6, 2.5), Quat::IDENTITY);
    for e in [-0.8f32, 0.8] { rope(small, &[o + Vec3::new(3.0, e, 1.5), o + Vec3::new(6.0, e * 1.2, 1.0), o + Vec3::new(9.5, e * 1.4, 0.1)], 0.07) }
    // Tharan's forge: a hearth under a roof of slabs, an anvil as big as a table
    let f = on(-38.0, -34.0);
    for (x, y) in [(-4.0f32, -3.0f32), (4.0, -3.0), (4.0, 3.0), (-4.0, 3.0)] { b.boxr(SAND, f + Vec3::new(x, y, 2.6), Vec3::new(1.3, 1.3, 6.4), Quat::IDENTITY) }
    b.boxr(Surface::Slate, f + Vec3::Z * 6.1, Vec3::new(10.4, 8.4, 0.5), Quat::IDENTITY);
    b.boxr(Surface::Stone, f + Vec3::new(0.0, 1.9, 1.0), Vec3::new(4.0, 2.4, 2.6), Quat::IDENTITY);
    b.boxr(Surface::LitGlass, f + Vec3::new(0.0, 1.2, 2.33), Vec3::new(2.8, 1.0, 0.12), Quat::IDENTITY);
    b.boxr(SAND, f + Vec3::new(0.0, 2.7, 5.6), Vec3::new(2.6, 1.5, 7.6), Quat::IDENTITY);
    b.boxr(Surface::Timber, f + Vec3::new(1.0, -1.2, 0.5), Vec3::new(1.2, 1.2, 1.2), Quat::IDENTITY);
    b.boxr(Surface::Iron, f + Vec3::new(1.0, -1.2, 1.32), Vec3::new(2.3, 0.75, 0.55), Quat::IDENTITY);
    b.cone(Surface::Iron, f + Vec3::new(2.1, -1.2, 1.35), 0.3, 0.2, 7);
    for i in 0..4 { b.boxr(Surface::Timber, f + Vec3::new(-3.3 + 0.5 * i as f32, 2.3, 1.5), Vec3::new(0.12, 0.12, 3.2), Quat::from_rotation_y(0.1)); b.boxr(Surface::Iron, f + Vec3::new(-3.1 + 0.5 * i as f32, 2.3, 3.1), Vec3::new(0.34, 0.5, 0.34), Quat::IDENTITY) }
    // their stalls, table and benches: everything half as big again
    for (i, (x, y)) in [(36.0f32, -22.0f32), (46.0, -4.0), (-60.0, 2.0)].into_iter().enumerate() {
        let mut s = Builder::new();
        stall(&mut s, Mat4::IDENTITY, i + 2, [Surface::Awning, RED, Surface::Awning][i]);
        let m = s.finish();
        let at = on(x, y);
        let q = Quat::from_rotation_z(facing(Vec2::new(x, y), Vec2::new(0.0, -10.0)));
        for (k, m) in m.parts { let to = b.mesh(k); let base = to.vertices.len() as u32; to.vertices.extend(m.vertices.iter().map(|e| hearth_render::Vertex { pos: (at + q * (Vec3::from(e.pos) * 1.55)).into(), normal: (q * Vec3::from(e.normal)).into(), uv: e.uv })); to.indices.extend(m.indices.iter().map(|i| base + i)) }
    }
    let t = on(10.0, -28.0);
    let _ = t;
    fire(b, small, on(-8.0, -22.0), true, 5);
    for (x, y) in [(-16.0f32, -44.0f32), (28.0, -42.0), (-56.0, -16.0)] { lamp(b, on(x, y), 5.0) }
}

fn oasis(p: &mut Place, b: &mut Builder, small: &mut Builder, land: &Land) {
    let (c, r) = POOL;
    // ruins about the water: columns whole and broken, arches, a fallen shaft, steps down
    for (i, (a, out, rr, h, whole)) in [(2.55f32, 13.0f32, 1.35f32, 11.0f32, true), (2.95, 11.0, 0.9, 4.2, false), (3.45, 12.0, 1.1, 7.0, false), (3.85, 11.0, 0.9, 5.0, false), (-0.35, 13.0, 1.0, 6.4, false), (0.12, 12.0, 1.1, 8.6, true), (-0.85, 15.0, 0.9, 3.4, false)].into_iter().enumerate() {
        let q = c + Vec2::from_angle(a) * (r + out);
        p.prop(if whole { "column" } else { "stump" }, land.on(q) - Vec3::Z * 0.3, i as f32 * 1.3, if whole { h / 2.0 } else { rr * 4.6 }, CUT);
    }
    let q = c + Vec2::from_angle(0.75) * (r + 13.0);
    arch(b, set(land.on(q) - Vec3::Z * 0.2, 0.5), 4.6, 8.6, 2.4, 1.7, 31);
    let q = c + Vec2::from_angle(-1.02) * (r + 16.0);
    arch(b, set(land.on(q) - Vec3::Z * 0.2, -0.5), 5.6, 6.4, 2.6, 1.9, 32);
    let q = land.on(c + Vec2::from_angle(-0.62) * (r + 20.0));
    for i in 0..4 { lathe(b.mesh(SAND), Mat4::from_rotation_translation(Quat::from_rotation_z(0.4 + 0.05 * i as f32) * Quat::from_rotation_y(FRAC_PI_2), q + Vec3::new(2.3 * i as f32, 0.9 * i as f32, 0.8)), &[(0.001, 0.0), (1.0, 0.0), (1.05, 0.1), (1.05, 1.9), (1.0, 2.0), (0.001, 2.0)], 12, false) }
    for i in 0..some(50) + 14 {
        let a = hash(i, 1, 4380) * TAU;
        let q = c + Vec2::from_angle(a) * (r + 4.0 + 22.0 * hash(i, 2, 4380));
        if land.road(q).0 < 4.0 || q.y > -140.0 || q.distance(SPINDLE) < 6.0 { continue }
        let s = 0.5 + 0.9 * hash(i, 3, 4380);
        b.boxr(SAND, land.on(q) + Vec3::Z * s * 0.2, Vec3::new(s * 1.5, s, s * 0.8), Quat::from_rotation_z(a * 3.0) * Quat::from_rotation_x(0.3 * (hash(i, 4, 4380) - 0.5)));
    }
    // the sluice: a stone box, the two waves cut in it, a bronze spindle standing up out of the top
    let s = land.on(SPINDLE);
    b.boxr(SAND, s + Vec3::new(0.0, 1.4, 0.4), Vec3::new(2.8, 1.9, 1.9), Quat::IDENTITY);
    b.boxr(Surface::Stone, s + Vec3::new(0.0, 1.4, 1.4), Vec3::new(3.1, 2.2, 0.24), Quat::IDENTITY);
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(s + Vec3::new(0.0, 1.4, 1.5)), &[(0.34, 0.0), (0.12, 0.10), (0.11, 0.62), (0.17, 0.66), (0.001, 0.72)], 10, false);
    waves(small, s + Vec3::new(0.0, 0.42, 0.62), Vec3::NEG_Y, 1.3);
    for s2 in [-1.0f32, 1.0] { p.prop(if s2 > 0.0 { "column" } else { "stump" }, s + Vec3::new(s2 * 3.6, 2.0, -0.2), 0.0, 2.3, CUT) }
    // the spring's rocks, and lilies under the fall
    let mut seed = 4390u64;
    for (x, y, big) in [(-7.5f32, -11.0f32, 4.4f32), (7.5, -11.5, 4.6), (-14.0, -8.0, 3.8), (14.5, -8.0, 4.0), (-3.6, 4.0, 4.2), (5.0, 5.0, 3.8), (-20.0, -14.0, 2.8), (21.0, -14.0, 2.6)] { let q = SPRING + Vec2::new(x, y); hearth_game::crag::crag(b, Surface::Rock, &mut seed, q.extend(land.at(q) + big * 0.2), Vec3::new(big, big * 0.8, big * 0.9)) }
    for i in 0..some(70) + 12 {
        let a = hash(i, 1, 4400) * TAU;
        let q = c + Vec2::from_angle(a) * r * 0.82 * hash(i, 2, 4400).sqrt();
        if land.at(q) > -0.6 || q.y > c.y + 20.0 { continue }
        let s = 0.45 + 0.5 * hash(i, 3, 4400);
        lathe(small.mesh(Surface::Leaf), Mat4::from_translation(q.extend(0.05)), &[(s, 0.02), (s * 0.97, 0.05), (0.001, 0.03)], 9, false);
        if i % 4 == 0 { crate::towns::blossom(small, q.extend(0.14), 0.19, 1) }
    }
    // palms: thick about it
    for i in 0..420 {
        let a = hash(i, 1, 4410) * TAU;
        let q = c + Vec2::from_angle(a) * (r + 3.0 + 42.0 * hash(i, 2, 4410).powf(1.4));
        let at = land.on(q);
        if land.road(q).0 < 4.0 || at.z < 1.0 || at.z > 17.0 || q.distance(SPINDLE) < 7.0 || land.slope(q).length() > 0.7 || hash(i, 3, 4410) > 0.36 { continue }
        if i % 3 == 0 { p.bushes.push(Mat4::from_scale_rotation_translation(Vec3::splat(0.9 + 0.9 * hash(i, 4, 4410)), Quat::from_rotation_z(a * 5.0), at - Vec3::Z * 0.1)); continue }
        p.palms[i as usize % 3].push(Mat4::from_scale_rotation_translation(Vec3::splat(7.5 + 4.5 * hash(i, 4, 4410)), Quat::from_rotation_z(a * 7.0), at - Vec3::Z * 0.2));
        p.post(at - Vec3::Z * 0.3, 0.24, 3.5);
    }
}

fn market(b: &mut Builder, small: &mut Builder, land: &Land) {
    let on = |x: f32, y: f32| land.on(HARBOR + Vec2::new(x, y));
    // white houses on three sides of the square, stepping up the hill behind
    for (i, (x, y, w, d)) in [(-24.0f32, 20.0f32, 9.0f32, 8.0f32), (-10.0, 26.0, 8.0, 7.5), (4.0, 27.0, 9.5, 8.0), (30.0, 27.0, 8.5, 7.5), (44.0, 22.0, 8.0, 7.0), (-36.0, -12.0, 8.5, 8.0), (-32.0, -27.0, 9.0, 7.5), (-16.0, -33.0, 8.5, 8.0), (2.0, -35.0, 9.5, 8.5), (18.0, -33.0, 8.0, 7.5), (33.0, -28.0, 8.5, 8.0), (-4.0, 42.0, 8.0, 7.0), (-20.0, 38.0, 9.0, 8.0), (34.0, 42.0, 8.0, 7.5), (-46.0, -28.0, 8.0, 7.0), (-8.0, -50.0, 8.0, 7.5), (12.0, -49.0, 8.5, 7.0)].into_iter().enumerate() {
        let q = Vec2::new(x, y);
        if land.road(HARBOR + q).0 < 7.0 { continue }
        white_house(b, small, set(on(x, y), facing(q, Vec2::new(4.0, 0.0))), w, d, i as i32 * 3 + 1);
    }
    let sq = Vec2::new(-4.0, 0.0);
    well(b, on(-4.0, 7.0), Surface::Thatch);
    for (i, (x, y)) in [(-20.0f32, 9.0f32), (-22.0, -8.0), (-10.0, -14.0), (4.0, -16.0), (12.0, 13.0), (24.0, 12.0), (20.0, -14.0), (34.0, -13.0), (38.0, 11.0)].into_iter().enumerate() { stall(b, set(on(x, y), facing(Vec2::new(x, y), Vec2::new(x * 0.8, 0.0))), i, [Surface::Awning, RED, Surface::Awning, Surface::Shutter][i % 4]) }
    let _ = sq;
    for (x, y) in [(-12.0f32, 4.6f32), (8.0, -4.8), (28.0, 4.8), (46.0, -4.8), (-28.0, 4.4)] { lamp(b, on(x, y), 3.0) }
    for (x, y, t) in [(-14.0f32, 14.0f32, PI), (14.0, -22.0, 0.0)] { seat(b, on(x, y), t) }
    // lines of little flags over it all
    let tops: Vec<Vec3> = [(-16.0f32, 13.0f32), (16.0, 17.0), (40.0, 15.0), (38.0, -18.0), (12.0, -21.0), (-18.0, -18.0)].map(|(x, y)| crate::towns::pole(b, on(x, y), 6.2)).to_vec();
    for i in 0..tops.len() { crate::towns::bunting(small, tops[i], tops[(i + 1) % tops.len()], &[RED, Surface::Frame, Surface::Gold, Surface::Shutter]) }
    // the quay: stone, steps, bollards, cargo, racks of fish drying
    for s in [-1.0f32, 1.0] {
        let (a, e) = (on(64.0, s * 3.4), on(64.0, s * 34.0));
        let z = 3.3;
        b.boxa(SAND, Vec3::new(a.x - 3.0, a.y.min(e.y), -5.0), Vec3::new(a.x + 4.0, a.y.max(e.y), z));
        b.boxa(Surface::Stone, Vec3::new(a.x + 3.6, a.y.min(e.y) - 0.2, z - 0.5), Vec3::new(a.x + 4.4, a.y.max(e.y) + 0.2, z + 0.12));
        for i in 0..5 { b.cyl(Surface::Iron, Vec3::new(a.x + 3.2, a.y + (e.y - a.y) * (i as f32 + 0.5) / 5.0, z), 0.24, 0.7, 9, true) }
        for i in 0..8 { let q = Vec3::new(a.x - 1.6 + 2.2 * hash(i, s as i32, 4420), a.y + (e.y - a.y) * hash(i, s as i32 + 3, 4420), z); if i % 3 == 0 { barrel(b, q) } else { crate_box(b, q + Vec3::Z * 0.42, 0.84, i as f32) } }
    }
    for i in 0..5 {
        let o = on(14.0 + 7.0 * i as f32, -60.0);
        if land.inland(o.truncate()) < 4.0 { continue }
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, o + Vec3::new(s * 2.4, 0.0, 1.1), Vec3::new(0.14, 0.14, 2.6), Quat::IDENTITY); b.boxr(Surface::Timber, o + Vec3::new(s * 2.4, 0.0, 1.0), Vec3::new(0.10, 1.5, 0.10), Quat::from_rotation_x(0.9)) }
        b.boxr(Surface::Timber, o + Vec3::Z * 2.3, Vec3::new(5.2, 0.1, 0.1), Quat::IDENTITY);
        for e in 0..some(12).max(6) { let x = (e as f32 + 0.5) / some(12).max(6) as f32 * 4.6 - 2.3; lump(small.mesh(Surface::Frame), o + Vec3::new(x, 0.0, 1.78), Vec3::new(0.10, 0.05, 0.42), Quat::IDENTITY, 6, |d| 1.0 - 0.3 * d.z.min(0.0).abs()) }
    }
    flags(small, land, HARBOR + Vec2::new(-30.0, 34.0), 5.0, 91);
}

fn raiders(b: &mut Builder, small: &mut Builder, land: &Land) {
    let on = |x: f32, y: f32| land.on(RAIDERS + Vec2::new(x, y));
    tent(b, small, on(4.0, 16.0), 12.5, 11.5, -FRAC_PI_2, 0);
    for (r, y) in [(2.0f32, 0.0f32)] { skull_sign(small, on(4.0, 16.0) + Vec3::new(0.0, -7.6 - y, 7.0), Vec3::new(0.0, -0.8, 0.6).normalize(), r) }
    for (i, (x, y, r)) in [(-20.0f32, 22.0f32, 5.0f32), (-30.0, 6.0, 4.4), (-27.0, -12.0, 4.6), (26.0, 24.0, 5.2), (32.0, 6.0, 4.6), (27.0, -14.0, 4.4), (-10.0, 36.0, 4.4), (15.0, 37.0, 4.6)].into_iter().enumerate() { let q = Vec2::new(x, y); let d = -q.normalize(); tent(b, small, on(x, y), r, r * 1.05, d.y.atan2(d.x), i as i32 + 1) }
    for (x, y) in [(-14.0f32, -26.0f32), (17.0, -25.0)] { lookout(b, small, on(x, y), Quat::IDENTITY, 11.0); pennant(b, small, on(x, y) + Vec3::Z * 14.4, 5.0, 0.55) }
    fire(b, small, on(-5.0, -6.0), true, 2);
    fire(b, small, on(14.0, -6.0), false, 3);
    for (x, y, k) in [(-14.0f32, 6.0f32, 1), (22.0, -2.0, 4), (-9.0, 27.0, 7)] { loot(b, small, on(x, y), k) }
    ridge(b, small, set(on(-38.0, 20.0), 0.9), 3.4, 4.4, Surface::Thatch, true);
    // sharpened logs across the canyon's mouth, open where the track comes in
    for s in [-1.0f32, 1.0] { for i in 0..4 { let f = |i: f32| { let a = -FRAC_PI_2 + s * (0.13 + 0.26 * i); on(a.cos() * 46.0, a.sin() * 46.0) }; palisade(b, f(i as f32), f(i as f32 + 1.0), 4.6, i * 2 + (s > 0.0) as i32) } }
    for (x, t) in [(-8.5f32, 0.4f32), (8.5, -0.4)] { stakes(b, on(x, -51.0), t, 4.0) }
    for (x, y) in [(-5.0f32, -45.0f32), (5.0, -45.0)] { let o = on(x, y); b.boxr(Surface::Timber, o + Vec3::Z * 3.0, Vec3::new(0.5, 0.5, 7.0), Quat::IDENTITY); glow(small, o + Vec3::Z * 6.9, Vec3::new(0.5, 0.5, 0.6)) }
    b.boxr(Surface::Timber, on(0.0, -45.0) + Vec3::Z * 6.0, Vec3::new(11.0, 0.4, 0.5), Quat::IDENTITY);
    small.boxr(RED, on(0.0, -45.0) + Vec3::new(0.0, -0.1, 4.9), Vec3::new(4.4, 0.06, 1.8), Quat::IDENTITY);
    skull_sign(small, on(0.0, -45.0) + Vec3::new(0.0, -0.2, 4.9), Vec3::NEG_Y, 0.7);
}

pub fn build(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    castle(p, &mut b, &mut small);
    heights(&mut b, &mut small, land);
    // the great arch: one piece of wind-cut rock as big as a street
    p.prop_as("rockarch", Mat4::from_scale_rotation_translation(Vec3::new(21.0, 21.0, 30.0), Quat::from_rotation_z(0.72), land.on(ARCH) - Vec3::Z * 1.6), [0.80, 0.50, 0.30]);
    for run in &RUNS { aqueduct(&mut b, land, run, 0) }
    for (k, (c, r)) in cisterns(land).into_iter().enumerate() {
        let n = if crate::low() { 14 } else { 26 };
        lathe(b.mesh(SAND), Mat4::from_translation(c), &[(r + 0.7, -0.8), (r + 0.5, 1.3), (r, 1.3), (r, 0.35), (0.001, 0.35)], n, false);
        waves(&mut small, c + Vec3::new(0.0, -r - 0.62, 0.55), Vec3::NEG_Y, 1.1);
        // the last pillar, that the water comes down from
        let (e, _) = along(&RUNS[k], 1.0);
        b.boxr(SAND, e.truncate().extend((e.z + c.z) / 2.0 - 0.7), Vec3::new(2.4, 2.4, e.z - c.z), Quat::IDENTITY);
    }
    market(&mut b, &mut small, land);
    raiders(&mut b, &mut small, land);
    p.seen_too(&b);
    oasis(p, &mut b, &mut small, land);
    order(&mut b, &mut small, land);
    // two waves on the arch, pointing west
    let o = land.on(ARCH + Vec2::from_angle(0.72 - FRAC_PI_2) * 4.9 + Vec2::from_angle(0.72 + PI) * 13.2);
    waves(&mut small, o + Vec3::Z * 3.0, Vec3::new((0.72f32 - FRAC_PI_2).cos(), (0.72f32 - FRAC_PI_2).sin(), 0.0), 2.2);
    dressed(p, land);
    stand(p, b);
    p.add(small.finish(), Mat4::IDENTITY, false);
    boats(p, land, &[(16.0, 7.0, 0.1, 7.5), (34.0, 8.0, 3.0, 8.0), (50.0, 7.0, 0.05, 7.0)]);
    for (x, y, t, l) in [(412.0f32, -152.0f32, 1.4f32, 8.0f32), (414.0, -232.0, 1.8, 7.2), (428.0, -168.0, 0.4, 7.8)] { p.float(crate::craft::Craft::Smack(x as usize % 7), set(Vec3::new(x, y, 0.0), t), l) }
    p.clear.extend([(POOL.0, 74.0), (ARCH, 34.0), (RAIDERS, 62.0), (ORDER, 5.0)]);
    crate::west::wilderness(p, land, false, &[]);
    p.clear.clear();
    rocks(p, land, Surface::Rock, 700, 1.3);
    grow(p, land, 2600, 0.30, 0.0, 30.0);
    // palms in twos and threes among the dunes, and dry bushes
    for i in 0..900 {
        let q = (Vec2::new(hash(i, 1, 4430), hash(i, 2, 4430)) - 0.5) * 900.0;
        if fbm(q / 44.0, 4440) < 0.56 || land.inland(q) < 30.0 || land.road(q).0 < 5.0 || land.plot(q) < 2.0 || land.slope(q).length() > 0.5 || land.at(q) > 24.0 || q.distance(POOL.0) < 80.0 || under(q) { continue }
        let at = land.on(q);
        if i % 3 > 0 { p.bushes.push(Mat4::from_scale_rotation_translation(Vec3::splat(0.6 + 0.8 * hash(i, 4, 4430)), Quat::from_rotation_z(i as f32), at - Vec3::Z * 0.1)); continue }
        p.palms[i as usize % 3].push(Mat4::from_scale_rotation_translation(Vec3::splat(6.5 + 4.0 * hash(i, 4, 4430)), Quat::from_rotation_z(i as f32), at - Vec3::Z * 0.2));
        p.post(at - Vec3::Z * 0.3, 0.24, 3.5);
    }
    let clear = |m: &Mat4| !under(m.w_axis.truncate().truncate());
    p.palms.iter_mut().for_each(|l| l.retain(clear));
}

/// What its cut stone's dyed (the Blender models: `props.rs`).
const CUT: [f32; 3] = [0.74, 0.50, 0.29];

/// The statues, doors, beasts and goods about the isle, from Blender.
fn dressed(p: &mut Place, land: &Land) {
    let c = CASTLE.extend(RIDGE);
    let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
    // the king's own likeness, twice, before his gate; beasts at his steps; a dome over the keep
    for s in [-1.0f32, 1.0] {
        p.prop("king", v(s * 17.5, -54.0, -0.4), 0.0, 6.6, CUT);
        p.prop("lion", v(s * 9.0, -2.4, 0.0), 0.0, 3.0, CUT);
        p.prop("obelisk", v(s * 15.0, -30.0, 0.0), 0.0, 3.4, CUT);
        p.prop("dome", v(s * 21.0, 5.0, 23.4), 0.0, 3.4, [0.74, 0.44, 0.07]);
        p.prop("dome", v(s * 21.0, 35.0, 23.4), 0.0, 3.4, [0.74, 0.44, 0.07]);
    }
    for (x, y, t) in [(-33.0f32, -38.0f32, 0.7f32), (-28.0, -40.0, 0.2), (36.0, -38.0, -0.9)] { p.prop("camel", v(x, y, 0.0), t, 1.14, [1.0; 3]) }
    for (i, (x, y)) in [(-38.0f32, -24.0f32), (28.0, -35.0), (37.0, -8.0), (-28.0, 6.0)].into_iter().enumerate() { p.prop(["jars", "spices", "rugs", "jars"][i], v(x, y, 0.0), i as f32, 1.7, [1.0; 3]) }
    // giants in stone hold up the quarry's fronts
    let on = |m: Vec2, x: f32, y: f32| land.on(m + Vec2::new(x, y));
    for (i, x) in [-54.0f32, -18.0, 20.0, 56.0].into_iter().enumerate() {
        let (w, h) = if i % 2 == 0 { (8.4f32, 11.0f32) } else { (7.0, 9.0) };
        for s in [-1.0f32, 1.0] { p.prop("bearer", on(QUARRY, x + s * (w / 2.0 + 7.6), 34.4).truncate().extend(14.9), 0.0, (h + 1.6) / 2.2, CUT) }
    }
    for (i, (x, y)) in [(-26.0f32, -30.0f32), (30.0, -30.0), (-52.0, -12.0), (52.0, -14.0)].into_iter().enumerate() { p.prop(if i % 2 == 0 { "jars" } else { "spices" }, on(QUARRY, x, y), i as f32, 2.6, [1.0; 3]) }
    for (x, y, t) in [(44.0f32, -40.0f32, 1.0f32), (50.0, -42.0, 1.4)] { p.prop("camel", on(QUARRY, x, y), t, 1.16, [1.0; 3]) }
    // the market: what it sells, and what carried it there
    for (i, (x, y)) in [(-17.0f32, 6.0f32), (-19.0, -5.0), (-7.0, -12.0), (7.0, -13.4), (9.0, 11.0), (21.0, 9.6), (23.4, -12.0), (31.0, -11.0), (35.0, 9.0), (-24.0, 6.0), (-13.0, -17.0), (27.6, 14.0)].into_iter().enumerate() {
        let q = on(HARBOR, x, y);
        if land.road(q.truncate()).0 > 1.8 { p.prop(["spices", "rugs", "jars"][i % 3], q, i as f32 * 1.7, 1.4, [1.0; 3]) }
    }
    for (i, (x, y, t)) in [(-30.0f32, 8.0f32, 1.9f32), (-31.0, 13.0, 1.5), (-27.0, -18.0, 0.6), (26.0, 19.0, 2.9), (48.0, 9.0, -1.7), (47.0, 14.0, -1.3)].into_iter().enumerate() { let q = on(HARBOR, x, y); if land.road(q.truncate()).0 > 2.6 { p.prop(if i % 3 == 1 { "camel" } else { "camel_rest" }, q, t, 1.14, [1.0; 3]) } }
    p.prop("king", on(HARBOR, 9.0, 4.8), -FRAC_PI_2, 2.2, CUT);
    // the raiders' string, and what was on it
    for (i, (x, y, t)) in [(-20.0f32, -4.0f32, 1.2f32), (-22.0, 2.0, 1.7), (20.0, 14.0, -1.4), (21.0, -8.0, -2.0)].into_iter().enumerate() { p.prop(if i == 1 { "camel" } else { "camel_rest" }, on(RAIDERS, x, y), t, 1.14, [1.0; 3]) }
    for (i, (x, y)) in [(-8.0f32, 6.0f32), (12.0, 3.0), (-16.0, 16.0), (17.0, 22.0)].into_iter().enumerate() { p.prop(["rugs", "jars", "spices", "rugs"][i], on(RAIDERS, x, y), i as f32 * 2.0, 1.5, [1.0; 3]) }
    // the old beast that lies by the oasis, and its column-row
    let q = POOL.0 + Vec2::from_angle(-2.25) * (POOL.1 + 17.0);
    if land.road(q).0 > 7.0 { p.prop("lion", land.on(q) - Vec3::Z * 0.5, 2.25 + FRAC_PI_2 * 0.3, 5.0, CUT) }
    for i in 0..4 { let q = POOL.0 + Vec2::from_angle(0.25 + 0.17 * i as f32) * (POOL.1 + 19.0); if land.road(q).0 > 4.0 { p.prop(if i == 2 { "stump" } else { "column" }, land.on(q) - Vec3::Z * 0.3, 0.3, 4.0, CUT) } }
}

/// Whether a place is under an aqueduct.
fn under(q: Vec2) -> bool {
    RUNS.iter().any(|r| r.windows(2).any(|s| { let (a, e) = (s[0].truncate(), s[1].truncate()); let t = ((q - a).dot(e - a) / (e - a).length_squared()).clamp(0.0, 1.0); q.distance(a + (e - a) * t) < 5.0 }))
}

// ---- The water ----

/// What the water that the king's shut off is drawn with: there once both channels are open. And the wheel on its spindle.
pub struct Water {
    runs: Vec<Entity>,
    wheel: Vec<Entity>,
    spring: Vec<Entity>,
}

pub fn dress(w: &mut World, r: &mut hearth_render::Renderer, land: &Land) -> Result<(), String> {
    let home = ISLES[DOOM].home.extend(0.0);
    let n = if crate::low() { 256 } else { 1024 };
    let falling = r.add_texture(&crate::sky::water_picture(n), n as u32, n as u32)?;
    let blue = hearth_render::Material { color: [0.10, 0.52, 0.56, 1.0], roughness: 0.08, ..Default::default() };
    let white = hearth_render::Material { roughness: 0.35, texture: Some(falling), alpha_cutoff: 0.5, double_sided: true, no_shadow: true, emissive: [0.03, 0.05, 0.06], ..Default::default() };
    let mut make = |w: &mut World, name: &str, m: &hearth_render::MeshData, material: hearth_render::Material| -> Result<Entity, String> {
        let e = w.spawn_named(name, Transform::at(home));
        w.insert(e, hearth_game::Model { mesh: r.add_mesh(m)?, material });
        w.insert(e, hearth_game::Hidden);
        Ok(e)
    };
    // water over a lip and down: from `a`, out along `d`, to `low`
    let fall = |a: Vec3, d: Vec3, out: f32, low: f32, wide: f32| {
        let side = Vec3::new(-d.y, d.x, 0.0);
        let mut m = hearth_render::MeshData::default();
        for s in 0..3 {
            let base = m.vertices.len();
            crate::far::sheet(&mut m, 12, 5, true, |i, j| { let (t, u) = (i as f32 / 11.0, j as f32 / 2.0 - 1.0); let k = s as f32; a + d * (out * t.sqrt() * (0.8 + 0.2 * k)) + side * (u * wide * (0.9 - 0.22 * k) * (1.0 + 0.3 * t) + 0.2 * (k - 1.0)) + Vec3::Z * ((low - a.z) * t * t) });
            for (x, v) in m.vertices[base..].iter_mut().enumerate() { v.uv = [(x % 5) as f32 / 4.0 * wide / 1.7 + s as f32 * 0.37, (x / 5 % 12) as f32 / 11.0 * (a.z - low) / 9.0 + s as f32 * 0.61] }
        }
        m
    };
    let mut runs = Vec::new();
    for (k, (c, rad)) in cisterns(land).into_iter().enumerate() {
        let mut m = hearth_render::MeshData::default();
        let long = 40;
        crate::far::sheet(&mut m, long + 1, 2, true, |i, j| { let (p, d) = along(&RUNS[k], i as f32 / long as f32); p + Vec3::new(-d.y, d.x, 0.0).normalize() * (j as f32 * 2.0 - 1.0) * 0.76 + Vec3::Z * 0.22 });
        runs.push(make(w, "Water in the channel", &m, blue)?);
        let (e, d) = along(&RUNS[k], 1.0);
        let d = d.truncate().normalize().extend(0.0);
        runs.push(make(w, "Water coming down", &fall(e + d * 0.6 + Vec3::Z * 0.25, d, 3.0, c.z + 1.0, 0.8), white)?);
        let mut m = hearth_render::MeshData::default();
        lathe(&mut m, Mat4::from_translation(c), &[(rad + 0.02, 1.02), (0.001, 1.02)], 20, false);
        runs.push(make(w, "Water in the cistern", &m, blue)?);
    }
    // the spring's own fall into the pool (it always runs)
    let lip = SPRING + Vec2::new(0.0, -2.0);
    let top = land.at(lip).max(17.0) + 0.5;
    let foot = (0..60).map(|i| lip.y - i as f32 * 0.5).find(|y| land.at(Vec2::new(lip.x, *y)) < 0.3).unwrap_or(lip.y - 16.0);
    let spring = vec![make(w, "The spring", &fall(lip.extend(top), Vec3::NEG_Y, lip.y - foot + 2.0, 0.0, 2.6), white)?];
    // the wheel, with the two waves on it
    let s = land.on(SPINDLE) + Vec3::new(0.0, 1.4, 2.1);
    let mut b = Builder::new();
    let ring: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; s + Vec3::new(a.cos() * 0.72, a.sin() * 0.72, 0.0) }).collect();
    crate::far::tube(b.mesh(Surface::Gold), &ring, |_| 0.07, 7);
    for i in 0..3 { b.boxr(Surface::Gold, s, Vec3::new(1.9, 0.09, 0.09), Quat::from_rotation_z(i as f32 * PI / 3.0)) }
    lump(b.mesh(Surface::Gold), s, Vec3::splat(0.17), Quat::IDENTITY, 7, |_| 1.0);
    let brass = hearth_render::Material { color: [0.80, 0.52, 0.16, 1.0], metallic: 0.5, roughness: 0.35, ..Default::default() };
    let wheel = b.finish().parts.iter().map(|(_, m)| make(w, "The brass wheel", m, brass)).collect::<Result<Vec<_>, _>>()?;
    w.insert_resource(Water { runs, wheel, spring });
    Ok(())
}

pub fn system(w: &mut World) {
    let Some(a) = w.remove_resource::<Water>() else { return };
    let (near, open) = w.resource::<crate::play::Play>().map_or((false, false), |p| (p.isle == DOOM, p.story.has("channels")));
    let far = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.captain)).is_none_or(|t| t.translation.truncate().distance(ISLES[DOOM].home) > 1500.0);
    let near = near && !far;
    for &e in &a.runs { crate::south::show(w, e, near && open) }
    for &e in &a.wheel { crate::south::show(w, e, near && open) }
    for &e in &a.spring { crate::south::show(w, e, near) }
    w.insert_resource(a);
}
