//! Four more isles of the East Sea (Jacob, Dec 29, 2026: "Go ahead and start putting more islands"): Cutlass Cay, a pirates' town roofed
//! with their old ships; Old Shellback, where fish folk live on something that was once a turtle; Petalmere's terraced gardens and its
//! tall pagoda; and Capstead, a village in giant mushrooms.

use crate::far::{coral, glow, lathe, lump, plate, rope, shell, shell_house, shell_lamp, sheet, tube};
use crate::land::{fbm, hash, smooth, Land};
use crate::place::Place;
use crate::settle::{barrel, boats, crate_box, facing, grow, gun, on, rocks, set, village};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::landmarks;
use hearth_game::town::{Builder, Surface};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Fewer points for a small card.
fn fine(n: usize, low: usize) -> usize {
    if crate::low() { low } else { n }
}

/// Whether something's to be got at there: a bench, a pile, a bottle, somebody stood about.
pub fn wanted(land: &Land, q: Vec2, r: f32) -> bool {
    use crate::{bench, isles::ISLES, story};
    let Some(n) = ISLES.iter().position(|i| i.kind == land.isle.kind) else { return false };
    let near = |p: [f32; 2]| Vec2::from(p).distance(q) < r;
    near(bench::BENCHES[n]) || bench::PILES.iter().any(|p| p.1 == n && near(p.2)) || story::THINGS.iter().any(|t| t.isle == n && near(t.at)) || story::LOCALS.iter().any(|l| l.isle == n && near(l.at))
}

// ---- Cutlass Cay ----

/// A flag on a pole, a skull and crossed bones on it, blown along `to`.
pub fn black_flag(b: &mut Builder, c: Vec3, h: f32, to: f32) {
    b.cyl(Surface::Timber, c - Vec3::Z * 0.3, 0.09 + h * 0.006, h + 0.3, 7, true);
    lump(b.mesh(Surface::Gold), c + Vec3::Z * (h + 0.1), Vec3::splat(0.16), Quat::IDENTITY, 5, |_| 1.0);
    let d = Vec3::new(to.cos(), to.sin(), 0.0);
    let side = Vec3::new(-d.y, d.x, 0.0);
    let (w, t) = (h * 0.32, h * 0.21);
    let at = |u: f32, v: f32| c + Vec3::Z * (h * 0.97 - v * t - 0.16 * w * u * u * 0.6) + d * (0.1 + u * w) + side * (u * 7.0 + v).sin() * 0.10 * w * u;
    sheet(b.mesh(Surface::Slate), 6, 11, true, |i, j| at(j as f32 / 10.0, i as f32 / 5.0));
    for s in [-1.0f32, 1.0] {
        let m = |u: f32, v: f32| at(0.5 + u, 0.46 + v * w / t) + side * s * 0.03;
        lump(b.mesh(Surface::PaleStone), m(0.0, -0.05), Vec3::new(0.105 * w, 0.03, 0.105 * w), Quat::from_rotation_z(to), 7, |_| 1.0);
        b.boxr(Surface::PaleStone, m(0.0, 0.045), Vec3::new(0.10 * w, 0.05, 0.07 * w), Quat::from_rotation_z(to));
        for k in [-1.0f32, 1.0] { tube(b.mesh(Surface::PaleStone), &[m(-0.17, 0.06 - 0.09 * k), m(0.17, 0.06 + 0.09 * k)], |_| 0.018 * w, 5) }
    }
}

/// A house with an old ship's hull for a roof, keel up. Its front (the gable, with a stern window in it) is -y.
pub fn hull_house(b: &mut Builder, at: Mat4, w: f32, d: f32, k: u32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let p = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let tall = 2.7 + 0.5 * hash(k as i32, 1, 860);
    let h = |n: i32| hash(k as i32, n, 861);
    b.boxr(Surface::Stone, p(0.0, 0.0, -0.9), Vec3::new(w + 0.3, d + 0.3, 2.0), q);
    b.boxr(Surface::Door, p(0.0, 0.0, tall / 2.0), Vec3::new(w, d, tall), q);
    for x in [-1.0f32, 1.0] {
        for y in [-1.0f32, 0.0, 1.0] { b.boxr(Surface::Timber, p(x * w / 2.0, y * d / 2.0, tall / 2.0), Vec3::new(0.26, 0.26, tall + 0.1), q) }
    }
    // the hull: full in the middle, her stern square to the front, her stem running out behind
    let (rows, long, high) = (fine(15, 9), d + 3.6, w * 0.62);
    let line = |v: f32| (1.0 - (v * 1.12 - 0.12).max(0.0).powf(2.6)).max(0.0).sqrt();
    let hull = |u: f32, v: f32, out: f32| {
        let a = u * PI;
        let half = (w / 2.0 + 0.55) * line(v) * out;
        // (planks lap: each strake a hair proud of the last)
        let lap = 0.05 * (u * 14.0).fract();
        p(-a.cos().signum() * a.cos().abs().powf(0.72) * (half + lap), -d / 2.0 - 0.9 + v * long, tall - 0.05 + (a.sin().max(0.0).powf(0.62) * high * (0.80 + 0.20 * line(v)) + 0.7 * smooth(0.6, 1.0, v)) * out)
    };
    let cols = fine(29, 15);
    sheet(b.mesh(Surface::Timber), rows, cols, true, |i, j| hull(j as f32 / (cols - 1) as f32, i as f32 / (rows - 1) as f32, 1.0));
    // the keel along the top, and wales down the sides
    let keel: Vec<Vec3> = (0..=10).map(|i| hull(0.5, i as f32 / 10.0, 1.0) + Vec3::Z * 0.10).collect();
    tube(b.mesh(Surface::Door), &keel, |_| 0.20, 6);
    for u in [0.12f32, 0.88] {
        let l: Vec<Vec3> = (0..=10).map(|i| hull(u, i as f32 / 10.0 * 0.96, 1.02)).collect();
        tube(b.mesh(Surface::Shutter), &l, |_| 0.13, 6);
    }
    // the front: her transom, with its windows
    let front = -d / 2.0 - 0.55;
    let gable: Vec<Vec3> = (0..=16).map(|j| { let a = j as f32 / 16.0 * PI; p(-a.cos().signum() * a.cos().abs().powf(0.72) * w / 2.0, front, tall + a.sin().max(0.0).powf(0.62) * high * 0.96) }).collect();
    let (mid, n) = (p(0.0, front, tall), q * Vec3::NEG_Y);
    for s in gable.windows(2) { b.tri(Surface::Shutter, mid, s[1], s[0], n) }
    let win = |b: &mut Builder, x: f32, z: f32, ww: f32, hh: f32, y: f32| {
        b.boxr(Surface::LitGlass, p(x, y - 0.05, z), Vec3::new(ww, 0.06, hh), q);
        for (o, s) in [(Vec3::X * ww * 0.54, Vec3::new(0.1, 0.14, hh + 0.2)), (Vec3::Z * hh * 0.54, Vec3::new(ww + 0.2, 0.14, 0.1))] {
            for e in [-1.0f32, 1.0] { b.boxr(Surface::Gold, p(x, y - 0.08, z) + q * o * e, s, q) }
        }
        b.boxr(Surface::Timber, p(x, y - 0.1, z), Vec3::new(0.05, 0.05, hh), q);
        b.boxr(Surface::Timber, p(x, y - 0.1, z), Vec3::new(ww, 0.05, 0.05), q);
    };
    for x in [-1.0f32, 0.0, 1.0] { win(b, x * w * 0.24, tall + high * 0.36, w * 0.17, high * 0.38, front) }
    b.boxr(Surface::Door, p(0.0, -d / 2.0 - 0.08, 1.05), Vec3::new(1.2, 0.2, 2.1), q);
    b.boxr(Surface::Iron, p(0.0, -d / 2.0 - 0.20, 1.5), Vec3::new(1.2, 0.05, 0.08), q);
    b.boxr(Surface::Stone, p(0.0, -d / 2.0 - 0.7, 0.05), Vec3::new(1.9, 1.2, 0.22), q);
    for s in [-1.0f32, 1.0] { win(b, s * w * 0.32, 1.6, 0.8, 0.95, -d / 2.0) }
    // a lantern on a boom, and what's lying about
    let l = p(1.0, -d / 2.0 - 1.0, 2.5);
    b.boxr(Surface::Timber, p(1.0, -d / 2.0 - 0.5, 2.66), Vec3::new(0.09, 1.2, 0.09), q);
    b.boxr(Surface::Iron, l + Vec3::Z * 0.02, Vec3::new(0.30, 0.30, 0.05), q);
    b.boxr(Surface::LitGlass, l - Vec3::Z * 0.18, Vec3::new(0.22, 0.22, 0.34), q);
    if h(3) < 0.6 { barrel(b, p(-w / 2.0 + 0.5, -d / 2.0 - 0.7, 0.0)) }
    if h(4) < 0.5 { crate_box(b, p(w / 2.0 - 0.4, -d / 2.0 - 0.8, 0.35), 0.75, h(5)) }
    if h(6) < 0.45 { black_flag(b, p(0.0, d / 2.0 - 0.6, tall + high - 0.2), 3.4, h(7) * TAU) }
}

/// A skull as big as a hill, looking out over the town with fires in its eyes. `r`: half its width.
pub fn skull(b: &mut Builder, c: Vec3, r: f32) {
    let rows = fine(41, 25);
    let eye = |s: f32| Vec3::new(s * 0.40, -0.84, 0.10).normalize();
    let dent = |d: Vec3, to: Vec3, wide: f32| (-(d - to).length_squared() / (wide * wide)).exp();
    lump(b.mesh(Surface::Snow), c + Vec3::Z * r * 0.95, Vec3::new(r, r * 1.12, r * 0.98), Quat::IDENTITY, rows, |d| {
        let mut k = 1.0 + 0.03 * (fbm(Vec2::new(d.x * 3.0 + 7.0, d.z * 3.0 + d.y), 871) - 0.5);
        for s in [-1.0f32, 1.0] {
            k -= 0.62 * dent(d, eye(s), 0.27);
            // brow and cheekbone
            k += 0.13 * dent(d, Vec3::new(s * 0.40, -0.80, 0.50).normalize(), 0.20) + 0.10 * dent(d, Vec3::new(s * 0.62, -0.70, -0.26).normalize(), 0.18);
            k -= 0.12 * dent(d, Vec3::new(s * 0.95, -0.25, -0.05).normalize(), 0.34);
        }
        k - 0.34 * dent(d, Vec3::new(0.0, -0.95, -0.24).normalize(), 0.13) - 0.16 * smooth(-0.35, -0.8, d.z)
    });
    // the upper jaw and its teeth
    lump(b.mesh(Surface::Snow), c + Vec3::new(0.0, -r * 0.62, r * 0.36), Vec3::new(r * 0.52, r * 0.50, r * 0.30), Quat::IDENTITY, fine(15, 9), |_| 1.0);
    // the black hole of the nose, the seams over its temples, and the jaw hanging under it all, teeth and hinge
    for s in [-1.0f32, 1.0] {
        lump(b.mesh(Surface::Iron), c + Vec3::new(s * r * 0.075, -r * 1.06, r * 0.70), Vec3::new(r * 0.065, r * 0.09, r * 0.13), Quat::from_rotation_y(s * 0.28), fine(9, 6), |_| 1.0);
        let l: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; c + Vec3::new(s * r * (0.70 - 0.30 * t * t), r * (0.06 - 1.02 * t), r * (0.30 - 0.42 * (t * 1.35).min(1.0))) }).collect();
        tube(b.mesh(Surface::Snow), &l, |t| r * (0.12 + 0.03 * (t * 3.0).sin()), fine(10, 7));
        tube(b.mesh(Surface::Snow), &[l[0], l[0] + Vec3::new(s * r * 0.05, r * 0.05, r * 0.30), c + Vec3::new(s * r * 0.78, -r * 0.05, r * 0.85)], |_| r * 0.09, fine(9, 6));
        tube(b.mesh(Surface::Snow), &[c + Vec3::new(s * r * 0.90, -r * 0.10, r * 0.78), c + Vec3::new(s * r * 0.86, -r * 0.55, r * 0.66), c + Vec3::new(s * r * 0.55, -r * 0.92, r * 0.58)], |_| r * 0.085, fine(9, 6));
    }
    tube(b.mesh(Surface::Snow), &(0..=6).map(|i| { let a = -0.9 + 0.3 * i as f32; c + Vec3::new(a.sin() * r * 0.50, -r * 0.58 - a.cos() * r * 0.40, -r * 0.13) }).collect::<Vec<_>>(), |_| r * 0.13, fine(10, 7));
    for i in 0..8 { let a = -0.80 + i as f32 * 0.229; lump(b.mesh(Surface::PaleStone), c + Vec3::new(a.sin() * r * 0.49, -r * 0.60 - a.cos() * r * 0.42, r * 0.01), Vec3::new(r * 0.05, r * 0.04, r * if i == 2 { 0.04 } else { 0.10 }), Quat::from_rotation_z(a), 6, |_| 1.0) }
    // crossed bones behind it, cracks down its brow, a chipped cheek
    crate::bones::crossed(b, c + Vec3::new(0.0, r * 1.05, r * 0.10), r * 1.75);
    for k in 0..6i32 {
        let mut a = -1.1 + 0.42 * k as f32;
        let line: Vec<Vec3> = (0..9).map(|j| { let t = 1.25 - 0.10 * j as f32; a += 0.10 * (hash(k, j, 896) - 0.5); c + Vec3::Z * r * 0.95 + Vec3::new(a.sin() * t.cos(), -a.cos() * t.cos(), t.sin()) * Vec3::new(r, r * 1.12, r * 0.98) * 1.012 }).collect();
        crate::bones::crack(b, &line, r * 0.013);
    }
    for i in 0..9 {
        let a = -0.95 + i as f32 * 0.2375;
        let t = c + Vec3::new(a.sin() * r * 0.50, -r * 0.62 - a.cos() * r * 0.48, r * 0.12);
        lump(b.mesh(Surface::PaleStone), t, Vec3::new(r * 0.055, r * 0.045, r * if i == 6 { 0.06 } else { 0.13 }), Quat::from_rotation_z(a), 7, |_| 1.0);
    }
    for s in [-1.0f32, 1.0] {
        let e = c + Vec3::Z * r * 0.95 + eye(s) * Vec3::new(r, r * 1.12, r * 0.98) * 0.74;
        glow(b, e, Vec3::splat(r * 0.075));
        // (the sockets are black inside)
        lump(b.mesh(Surface::Iron), c + Vec3::Z * r * 0.95 + eye(s) * Vec3::new(r, r * 1.12, r * 0.98) * 0.45, Vec3::splat(r * 0.31), Quat::IDENTITY, 13, |_| 1.0);
    }
}

pub fn cutlass(p: &mut Place, land: &Land) {
    let mid = Vec2::new(0.0, -128.0);
    let mut b = Builder::new();
    for (i, (x, y, w, d)) in [(-20.0f32, -142.0f32, 7.6f32, 9.0f32), (-24.0, -121.0, 8.8, 10.5), (21.0, -144.0, 8.0, 9.5), (25.0, -122.0, 7.4, 9.0), (-11.0, -103.0, 8.2, 9.5), (12.0, -101.0, 7.2, 8.5), (-46.0, -150.0, 7.0, 8.0), (48.0, -146.0, 7.6, 9.0)].into_iter().enumerate() {
        let c = Vec2::new(x, y);
        hull_house(&mut b, on(land, x, y, facing(c, mid)), w, d, i as u32 + 3);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    // the old fort they took, the skull over it
    p.add(landmarks::island_fort(17, 0.44), on(land, 0.0, 84.0, 0.0), true);
    let mut b = Builder::new();
    skull(&mut b, land.on(Vec2::new(0.0, 146.0)) - Vec3::Z * 15.0, 27.0);
    p.add(b.finish(), Mat4::IDENTITY, true);
    for (x, y, h) in [(-62.0f32, -96.0f32, 12.0f32), (58.0, -74.0, 14.0)] { p.add(landmarks::timber_tower(x.abs() as u64, h), on(land, x, y, 0.0), true) }
    p.seen();
    let mut b = Builder::new();
    let fort = land.on(Vec2::new(0.0, 84.0));
    for (x, y) in [(-27.0f32, -27.0f32), (27.0, -27.0), (-27.0, 27.0), (27.0, 27.0)] { black_flag(&mut b, fort + Vec3::new(x, y, 4.0), 9.0, 0.7 + x * 0.01) }
    for (x, y) in [(-62.0f32, -96.0f32), (58.0, -74.0)] { black_flag(&mut b, land.on(Vec2::new(x + 3.4, y)), 15.0, 0.9) }
    // guns looking out to sea on both sides of the landing
    for (x, y, t) in [(-34.0f32, -176.0f32, 0.35f32), (-24.0, -180.0, 0.2), (26.0, -181.0, -0.2), (36.0, -177.0, -0.35), (47.0, -170.0, -0.5)] {
        gun(&mut b, on(land, x, y, t));
        let q = land.on(Vec2::new(x - 1.6, y + 2.0));
        for (dx, dy, z) in [(0.0f32, 0.0f32, 0.15f32), (0.32, 0.0, 0.15), (0.16, 0.28, 0.15), (0.16, 0.10, 0.42)] { lump(b.mesh(Surface::Iron), q + Vec3::new(dx, dy, z), Vec3::splat(0.17), Quat::IDENTITY, 6, |_| 1.0) }
    }
    // a fire in the square with logs to sit on, and the treasure they've got to showing off
    let c = land.on(Vec2::new(-5.5, -128.0));
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(1.7, -0.2), (1.7, 0.35), (1.25, 0.4), (1.2, 0.1), (0.001, 0.1)], 14, false);
    for k in 0..6 { let a = k as f32 * 1.05; b.boxr(Surface::Timber, c + Vec3::new(a.cos() * 0.35, a.sin() * 0.35, 0.6), Vec3::new(0.16, 0.16, 1.2), Quat::from_rotation_z(a) * Quat::from_rotation_y(-0.6)) }
    lump(b.mesh(Surface::LitGlass), c + Vec3::Z * 0.75, Vec3::new(0.45, 0.45, 0.85), Quat::IDENTITY, 7, |d| 1.0 - 0.3 * d.z.max(0.0));
    for k in 0..4 { let a = k as f32 * FRAC_PI_2 + 0.5; let o = c + Vec3::new(a.cos(), a.sin(), 0.0) * 3.4; let s = Vec3::new(-a.sin(), a.cos(), 0.0); tube(b.mesh(Surface::Timber), &[o - s * 1.2 + Vec3::Z * 0.25, o + s * 1.2 + Vec3::Z * 0.25], |_| 0.28, 8) }
    for k in 0..7 {
        let q = land.on(mid + Vec2::new(8.5 + hash(k, 1, 862) * 3.0, 4.0 + hash(k, 2, 862) * 3.0));
        crate_box(&mut b, q + Vec3::Z * 0.4, 0.8, k as f32);
        if k % 2 == 0 { for j in 0..6 { lump(b.mesh(Surface::Gold), q + Vec3::new(hash(j, k, 863) - 0.5, hash(j, k, 864) - 0.5, 0.9), Vec3::new(0.16, 0.16, 0.08), Quat::IDENTITY, 5, |_| 1.0) } }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.add(landmarks::wreck(23, 24.0), set(land.on(Vec2::new(-120.0, -166.0)).truncate().extend(0.4), 0.5), true);
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (27.0, -5.2, 3.0, 7.5), (38.0, 5.5, 0.0, 6.0)]);
    rocks(p, land, Surface::Rock, 900, 1.5);
    grow(p, land, 1500, 0.34, 0.02, 22.0);
}

// ---- Old Shellback ----

/// The shell's middle, and how far out it goes each way.
pub const SHELL: (Vec2, Vec2) = (Vec2::new(0.0, 24.0), Vec2::new(170.0, 196.0));

/// How far into the shell a place is: 1 at its top, 0 at its rim.
pub fn dome(p: Vec2) -> f32 {
    1.0 - ((p - SHELL.0) / SHELL.1).length_squared()
}

/// The plates of the shell: how far in from a plate's edge (metres), and which plate it is.
pub fn scute(p: Vec2) -> (f32, i32) {
    const W: f32 = 46.0;
    let q = p - SHELL.0 + (Vec2::new(fbm(p / 60.0, 1441), fbm(p / 60.0, 1442)) - 0.5) * 16.0;
    // (six-sided: the nearest of two grids, and how much nearer than the next)
    let (sx, sy) = (W, W * 3f32.sqrt());
    let near = |o: Vec2| { let g = ((q - o) / Vec2::new(sx, sy)).round(); (g * Vec2::new(sx, sy) + o, g) };
    let (a, b) = (near(Vec2::ZERO), near(Vec2::new(sx, sy) / 2.0));
    let (c, n) = if q.distance(a.0) < q.distance(b.0) { (a.0, a.1.x as i32 * 31 + a.1.y as i32 * 7) } else { (b.0, b.1.x as i32 * 31 + b.1.y as i32 * 7 + 1000) };
    let d = q - c;
    let off = (0..6).map(|k| d.dot(Vec2::from_angle(k as f32 * PI / 3.0))).fold(f32::MIN, f32::max);
    (W / 2.0 - off, n)
}

pub fn shellback(p: &mut Place, land: &Land) {
    let mid = Vec2::new(0.0, -200.0);
    let mut b = Builder::new();
    for (i, (x, y, r)) in [(-20.0f32, -212.0f32, 3.9f32), (-24.0, -192.0, 4.3), (21.0, -213.0, 4.1), (25.0, -192.0, 3.7), (-8.0, -180.0, 3.6), (44.0, -204.0, 3.5), (-44.0, -205.0, 3.8)].into_iter().enumerate() {
        shell_house(&mut b, on(land, x, y, facing(Vec2::new(x, y), mid)), r, i as u32 + 60);
    }
    // more up the shell, each on the flat of a plate by the road
    for (i, (x, y, r)) in [(132.0f32, -52.0f32, 3.4f32), (88.0, -34.0, 3.6), (92.0, 64.0, 3.5), (-22.0, 52.0, 3.7), (26.0, -2.0, 3.4)].into_iter().enumerate() {
        shell_house(&mut b, on(land, x, y, facing(Vec2::new(x, y), Vec2::new(108.0 - 20.0 * i as f32, 4.0 * i as f32))), r, i as u32 + 80);
    }
    // the shrine at the very top: a great shell on columns, a light under it
    let c = land.on(SHELL.0);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(9.6, -1.6), (9.6, 0.12), (8.7, 0.14), (8.6, 0.34), (0.001, 0.36)], 32, false);
    for k in 0..8 {
        let a = (k as f32 + 0.5) / 8.0 * TAU;
        let q = c + Vec3::new(a.cos() * 7.4, a.sin() * 7.4, 0.34);
        lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(q), &[(0.62, 0.0), (0.62, 0.3), (0.42, 0.45), (0.36, 2.6), (0.42, 5.0), (0.66, 5.3), (0.66, 5.6)], 12, false);
    }
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(6.6, 5.9), (8.3, 5.9), (8.4, 6.5), (6.6, 6.5)], 32, false);
    shell(&mut b, Surface::Frame, c + Vec3::Z * 6.4, 10.6, 7.4, 21, 0.5);
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(c + Vec3::Z * 0.34), &[(1.1, 0.0), (0.8, 0.5), (0.5, 0.9), (1.0, 1.25), (1.1, 1.4)], 16, true);
    glow(&mut b, c + Vec3::Z * 2.35, Vec3::splat(0.95));
    p.add(b.finish(), Mat4::IDENTITY, true);
    // what it was: its head up out of the sea, its flippers under it, its tail
    let mut b = Builder::new();
    let n = fine(27, 15);
    let skin = |d: Vec3, k: u32| 1.0 + 0.05 * (fbm(Vec2::new(d.x * 5.0 + 9.0, d.y * 5.0 + d.z * 4.0), k) - 0.5);
    let neck: Vec<Vec3> = [(98.0f32, -100.0f32, -3.0f32), (122.0, -126.0, -3.0), (144.0, -150.0, 0.0), (163.0, -172.0, 6.0), (179.0, -191.0, 13.0), (194.0, -210.0, 20.0), (206.0, -226.0, 24.5), (213.0, -235.0, 26.0)].map(|(x, y, z)| Vec3::new(x, y, z)).to_vec();
    tube(b.mesh(Surface::Rock), &neck, |t| 19.0 - 6.5 * t - 2.5 * smooth(0.8, 1.0, t), fine(24, 12));
    let q = Quat::from_rotation_z(-2.42);
    let h = Vec3::new(219.0, -243.0, 27.0);
    let at = |x: f32, y: f32, z: f32| h + q * Vec3::new(x, y, z);
    // (looking along its own +y)
    let brow = |d: Vec3, s: f32, to: Vec3, w: f32| { let v = Vec3::new(s * to.x, to.y, to.z).normalize(); (-(d - v).length_squared() / (w * w)).exp() };
    lump(b.mesh(Surface::Rock), h, Vec3::new(20.0, 28.0, 16.5), q, n, |d| {
        let mut k = skin(d, 1451) - 0.20 * smooth(0.45, 1.0, d.y) * smooth(-0.1, 0.5, d.x.abs());
        for s in [-1.0f32, 1.0] { k += 0.16 * brow(d, s, Vec3::new(0.62, 0.42, 0.62), 0.24) - 0.17 * brow(d, s, Vec3::new(0.80, 0.50, 0.22), 0.17) }
        // the line of its beak
        k - 0.10 * (-((d.z + 0.22 + 0.10 * d.y) / 0.055).powi(2)).exp() * smooth(-0.1, 0.3, d.y)
    });
    for s in [-1.0f32, 1.0] {
        lump(b.mesh(Surface::Gold), at(s * 14.0, 12.0, 4.1), Vec3::new(2.1, 2.8, 2.5), q, 9, |_| 1.0);
        lump(b.mesh(Surface::Iron), at(s * 15.5, 12.8, 4.1), Vec3::new(0.9, 1.05, 1.8), q, 7, |_| 1.0);
    }
    for (x, y, z, a, long, wide) in [(-168.0f32, -96.0f32, -1.0f32, 0.62f32, 58.0f32, 24.0f32), (176.0, 36.0, -2.5, 2.9, 50.0, 20.0), (-150.0, 150.0, -1.5, -0.8, 44.0, 20.0), (142.0, 168.0, -1.5, -2.4, 44.0, 20.0), (0.0, 236.0, -1.0, -1.57, 26.0, 8.0)] {
        lump(b.mesh(Surface::Rock), Vec3::new(x, y, z), Vec3::new(long, wide, 5.5), Quat::from_rotation_z(a), fine(21, 11), |d| (skin(d, 1461) - 0.10 * (d.x * 9.0).sin().max(0.0) * d.y.abs()) * (1.0 - 0.25 * d.x.max(0.0) * d.y.abs()));
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.seen();
    village(p, land, mid, 13.0);
    let mut b = Builder::new();
    let road = land.isle.roads[0];
    for s in road.windows(2).skip(2) {
        let d = (s[1] - s[0]).truncate().normalize_or_zero();
        let side = Vec2::new(-d.y, d.x);
        for k in 0..((s[1] - s[0]).length() / 21.0) as i32 {
            let e = if k % 2 == 0 { 1.0 } else { -1.0 };
            shell_lamp(&mut b, land.on((s[0] + (s[1] - s[0]) * ((k as f32 + 0.5) * 21.0 / (s[1] - s[0]).length())).truncate() + side * 4.0 * e), -side * e);
        }
    }
    for k in 0..fine(46, 22) as i32 {
        // coral and weed left on it from when it swam
        let q = SHELL.0 + (Vec2::new(hash(k, 1, 865), hash(k, 2, 865)) - 0.5) * 330.0;
        if dome(q) < 0.06 || land.road(q).0 < 7.0 || land.plot(q) < 3.0 || scute(q).0 > 5.0 { continue }
        coral(&mut b, land.on(q) - Vec3::Z * 0.2, 1.6 + 2.0 * hash(k, 3, 865), k);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (27.0, -5.2, 3.0, 6.5)]);
    rocks(p, land, Surface::Rock, 300, 0.9);
    grow(p, land, 1300, 0.16, 0.0, 9.0);
}

// ---- Petalmere ----

/// How the gardens step down from the pagoda: a level every `STEP` metres.
pub const STEP: f32 = 5.0;
pub fn terrace(h: f32) -> f32 {
    let k = h / STEP;
    STEP * (k.floor() + smooth(0.70, 0.98, k - k.floor()))
}

/// A round gate to walk through. It faces along -y; `r`: the opening.
fn moon_gate(b: &mut Builder, at: Mat4, r: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let p = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let ring: Vec<Vec3> = (0..=28).map(|i| { let a = -0.95 + i as f32 / 28.0 * (PI + 1.9); p(a.cos() * (r + 0.3), 0.0, r * 0.80 + a.sin() * (r + 0.3)) }).collect();
    tube(b.mesh(Surface::Terracotta), &ring, |_| 0.42, 8);
    for s in [-1.0f32, 1.0] {
        b.boxr(Surface::PaleStone, p(s * (r + 2.1), 0.0, r * 0.7), Vec3::new(3.0, 0.7, r * 1.7), q);
        b.boxr(Surface::Slate, p(s * (r + 2.1), 0.0, r * 1.6), Vec3::new(3.6, 1.3, 0.24), q);
        glow(b, p(s * (r + 0.9), -0.9, r * 1.15), Vec3::new(0.26, 0.26, 0.32));
    }
}

/// The pagoda: `n` storeys, each smaller than the one under it, with a deep curling roof.
fn pagoda(b: &mut Builder, c: Vec3, n: usize) {
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(13.4, -2.0), (13.4, 0.5), (12.6, 0.52), (12.6, 1.0), (0.001, 1.02)], 8, false);
    for k in 0..4 { b.boxa(Surface::PaleStone, c + Vec3::new(-2.6, -14.8 + k as f32 * 0.55, -0.6), c + Vec3::new(2.6, -11.0, 0.22 + k as f32 * 0.26)) }
    let mut z = 1.0;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (r, tall) = (8.6 * (1.0 - 0.60 * t), 5.0 - 1.4 * t);
        let at = |a: f32, r: f32, h: f32| c + Vec3::new(a.cos() * r, a.sin() * r, z + h);
        // eight sides: lit screens between red posts
        for k in 0..8 {
            let (a, d) = ((k as f32 + 0.5) / 8.0 * TAU, (k as f32 + 1.0) / 8.0 * TAU);
            b.cyl(Surface::Terracotta, at(a, r, 0.0), 0.30 - 0.12 * t, tall, 9, false);
            let (w, q) = (2.0 * r * (PI / 8.0).sin(), Quat::from_rotation_z(d + FRAC_PI_2));
            let face = r * (PI / 8.0).cos();
            let door = i == 0 && k == 5;
            b.boxr(if door { Surface::Door } else { Surface::Plaster }, at(d, face - 0.12, tall * 0.5), Vec3::new(w, 0.16, tall), q);
            if !door {
                b.boxr(Surface::LitGlass, at(d, face, tall * 0.55), Vec3::new(w * 0.62, 0.10, tall * 0.50), q);
                for e in -2..=2 { b.boxr(Surface::Timber, at(d, face + 0.06, tall * 0.55) + q * Vec3::X * w * 0.31 * e as f32 / 2.0, Vec3::new(0.08, 0.08, tall * 0.52), q) }
                for e in -1..=1 { b.boxr(Surface::Timber, at(d, face + 0.06, tall * (0.55 + 0.25 * e as f32)), Vec3::new(w * 0.64, 0.08, 0.08), q) }
            }
            b.boxr(Surface::Terracotta, at(d, face + 0.02, tall - 0.2), Vec3::new(w, 0.24, 0.36), q);
            if i > 0 { b.boxr(Surface::Terracotta, at(d, face + 0.75, 0.85), Vec3::new(w * 1.12, 0.09, 0.09), q); }
        }
        // the roof: eight ribs, sagging between, turned up at the corners
        let (out, up) = (r + 3.6 - 1.2 * t, 2.7 - 0.5 * t);
        let (rows, cols) = (fine(9, 6), 8 * fine(6, 3) + 1);
        sheet(b.mesh(Surface::Slate), rows, cols, true, |a_, j| {
            let (v, u) = (a_ as f32 / (rows - 1) as f32, j as f32 / (cols - 1) as f32 * 8.0);
            let corner = ((u - 0.5).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let side = (PI / 8.0).cos() / ((u.fract() - 0.5) * PI / 4.0).cos();
            let reach = r * 0.50 + (out - r * 0.50) * (1.0 - v);
            at((u + 0.5) / 8.0 * TAU, reach * side * (1.0 + 0.05 * corner.powi(4) * (1.0 - v)), tall - 0.15 + up * v.powf(1.5) + 0.95 * (corner.powi(5)) * (1.0 - v).powi(3))
        });
        for k in 0..8 {
            let a = (k as f32 + 0.5) / 8.0 * TAU;
            let l = at(a, out * 0.95, tall - 0.75);
            rope(b, &[l + Vec3::Z * 0.8, l], 0.03);
            glow(b, l - Vec3::Z * 0.32, Vec3::new(0.26, 0.26, 0.34) * (1.0 - 0.3 * t));
        }
        z += tall + up * 0.62;
    }
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(c + Vec3::Z * z), &[(1.3, 0.0), (0.9, 0.6), (0.35, 1.0), (0.7, 1.5), (0.3, 2.0), (0.55, 2.5), (0.22, 3.0), (0.36, 3.5), (0.06, 5.2), (0.001, 6.6)], 14, false);
}

/// A bridge that goes up and over, red, `long` metres, along x.
fn arch_bridge(b: &mut Builder, at: Mat4, long: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let n = 18;
    let p = |t: f32, y: f32, z: f32| c + q * Vec3::new((t - 0.5) * long, y, 0.16 * long * (1.0 - (2.0 * t - 1.0).powi(2)) + z);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let slope = -(0.16 * 4.0 * (2.0 * t - 1.0)).atan();
        b.boxr(Surface::Door, p(t, 0.0, 0.0), Vec3::new(long / n as f32 * 1.15, 2.6, 0.14), q * Quat::from_rotation_y(-slope));
    }
    for s in [-1.0f32, 1.0] {
        for h in [0.55f32, 1.05] { let l: Vec<Vec3> = (0..=14).map(|i| p(i as f32 / 14.0, s * 1.3, h)).collect(); tube(b.mesh(Surface::Terracotta), &l, |_| 0.075, 6) }
        for i in 0..=7 { b.boxr(Surface::Terracotta, p(i as f32 / 7.0, s * 1.3, 0.55), Vec3::new(0.13, 0.13, 1.3), q) }
    }
}

/// The ponds: where, how wide, how high.
pub const PONDS: [(Vec2, f32, f32); 3] = [(Vec2::new(-74.0, -52.0), 13.0, 16.0), (Vec2::new(84.0, -20.0), 14.0, 21.0), (Vec2::new(-86.0, 66.0), 12.0, 26.0)];

pub fn petalmere(p: &mut Place, land: &Land) {
    let mid = Vec2::new(0.0, -158.0);
    for (i, (x, y)) in [(-20.0f32, -170.0f32), (-23.0, -148.0), (21.0, -171.0), (24.0, -149.0), (-46.0, -172.0), (47.0, -170.0)].into_iter().enumerate() {
        p.add(landmarks::cottage(211 + i as u64 * 17), on(land, x, y, facing(Vec2::new(x, y), mid)) * Mat4::from_scale(Vec3::splat(0.82)), true);
    }
    let mut b = Builder::new();
    pagoda(&mut b, land.on(Vec2::new(0.0, 84.0)), 6);
    p.add(b.finish(), Mat4::IDENTITY, true);
    // the trees: along the terraces, thick by the road (`place.rs` draws this isle's in blossom)
    for i in 0..1700 {
        let q = (Vec2::new(hash(i, 1, 875), hash(i, 2, 875)) - 0.5) * 520.0;
        let near = land.road(q).0;
        if land.inland(q) < 26.0 || near < 4.6 || land.plot(q) < 2.0 || land.slope(q).length() > 0.45 || hash(i, 3, 875) > (0.13 + 0.40 * (1.0 - smooth(6.0, 26.0, near))) || wanted(land, q, 4.0) { continue }
        let c = land.on(q);
        let tall = 7.0 + 5.5 * hash(i, 4, 875);
        p.trees.push(Mat4::from_scale_rotation_translation(Vec3::new(tall * 1.25, tall * 1.25, tall), Quat::from_rotation_z(i as f32), c - Vec3::Z * 0.3));
        p.post(c - Vec3::Z * 0.3, 0.36, 3.5);
    }
    p.seen();
    let mut b = Builder::new();
    // ponds with stones round them, lilies on them, and a bridge over each
    for (n, (c, r, z)) in PONDS.into_iter().enumerate() {
        let at = c.extend(z);
        lathe(b.mesh(Surface::Shutter), Mat4::from_translation(at), &[(r - 2.4, -0.1), (r - 2.4, 0.14), (0.001, 0.15)], 30, false);
        for i in 0..34 {
            let a = i as f32 / 34.0 * TAU;
            let s = 0.5 + 0.35 * hash(i, n as i32, 876);
            lump(b.mesh(Surface::Stone), at + Vec3::new(a.cos() * (r - 2.2), a.sin() * (r - 2.2), 0.12), Vec3::new(s, s * 0.8, s * 0.6), Quat::from_rotation_z(a), 6, |d| 1.0 + 0.15 * (d.x * 5.0 + i as f32).sin());
        }
        for i in 0..14 {
            let q = Vec2::from_angle(i as f32 * 2.4) * (r - 4.0) * (0.35 + 0.6 * hash(i, 5, 877));
            lathe(b.mesh(Surface::Leaf), Mat4::from_translation(at + q.extend(0.17)), &[(0.55, 0.0), (0.001, 0.02)], 9, false);
            if i % 3 == 0 { let m = b.mesh(Surface::Bloom); let from = m.vertices.len(); lump(m, at + q.extend(0.30), Vec3::new(0.22, 0.22, 0.18), Quat::IDENTITY, 5, |_| 1.0); m.vertices[from..].iter_mut().for_each(|v| v.uv = [0.35, 0.4]) }
        }
        arch_bridge(&mut b, set(at + Vec3::Z * 0.15, n as f32 * 1.1 + 0.3), 2.0 * r - 1.0);
    }
    // moon gates over the road, and lanterns all the way up
    let road = land.isle.roads[0];
    for i in [2usize, 5, 7] {
        let (a, c) = (road[i], road[i + 1]);
        let q = (a + (c - a) * if i == 2 { 0.75 } else { 0.5 }).truncate();
        moon_gate(&mut b, on(land, q.x, q.y, facing(c.truncate(), a.truncate())), 3.1);
    }
    for s in road.windows(2).skip(3) {
        let d = (s[1] - s[0]).truncate();
        let side = Vec2::new(-d.y, d.x).normalize_or_zero();
        for k in 0..(d.length() / 15.0) as i32 {
            for e in [-1.0f32, 1.0] {
                let c = land.on((s[0].truncate() + d * ((k as f32 + 0.5) * 15.0 / d.length())) + side * 3.7 * e);
                lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(0.42, -0.4), (0.42, 0.12), (0.16, 0.2), (0.14, 0.95), (0.34, 1.05), (0.34, 1.15)], 8, false);
                b.boxa(Surface::LitGlass, c + Vec3::new(-0.2, -0.2, 1.15), c + Vec3::new(0.2, 0.2, 1.5));
                lathe(b.mesh(Surface::Stone), Mat4::from_translation(c + Vec3::Z * 1.5), &[(0.52, 0.0), (0.30, 0.2), (0.07, 0.36), (0.001, 0.5)], 8, true);
            }
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    village(p, land, mid, 12.0);
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (27.0, -5.2, 3.0, 7.5)]);
    rocks(p, land, Surface::PaleStone, 400, 0.9);
    grow(p, land, 900, 0.14, 0.05, 40.0);
}

// ---- Capstead ----

const CAPS: [Surface; 4] = [Surface::Terracotta, Surface::Shutter, Surface::Gold, Surface::Slate];

/// A mushroom `h` tall: its stem `r` at the foot, its cap `wide` from the middle. `home`: which way its door is, if somebody lives in it.
/// Mushrooms over all the land behind Capstead, some as high as a house, some up to the knee.
pub fn caps(p: &mut Place, land: &Land) {
    let mut b = Builder::new();
    let i = land.isle;
    let mut n = 0;
    for t in 0..9000 {
        if n >= 130 { break }
        let h = |k: i32| hash(t, k, 1690);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * i.span() + i.mid();
        if i.core(q) > -20.0 || land.inland(q) < 14.0 || land.at(q) < 2.6 || land.road(q).0 < 9.0 || land.plot(q) < 8.0 || land.slope(q).length() > 0.5 { continue }
        n += 1;
        let tall = 2.0 + 11.0 * h(3).powi(3);
        mushroom(&mut b, land.on(q), tall, tall * 0.10 + 0.12, tall * (0.42 + 0.2 * h(4)), None, t);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
}

fn mushroom(b: &mut Builder, c: Vec3, h: f32, r: f32, wide: f32, home: Option<f32>, k: i32) {
    let v = |n: i32| hash(k, n, 880);
    let lean = if home.is_some() || r > 5.0 { Vec2::ZERO } else { Vec2::from_angle(v(1) * TAU) * h * 0.10 };
    let up = |t: f32| c + (lean * t * t).extend(h * t);
    let (n, m) = (fine(26, 12), fine(12, 7));
    // the stem, fatter at the foot, with a torn skirt under the cap
    let line: Vec<Vec3> = (0..=m).map(|i| up(i as f32 / m as f32 * 0.93) - Vec3::Z * if i == 0 { 1.2 } else { 0.0 }).collect();
    tube(b.mesh(Surface::Plaster), &line, |t| r * (1.0 + 0.32 * (1.0 - t).powi(4) - 0.22 * smooth(0.1, 0.8, t)), n);
    let top = up(0.93);
    sheet(b.mesh(Surface::Frame), 5, n + 1, true, |i, j| {
        let (t, a) = (i as f32 / 4.0, j as f32 / n as f32 * TAU);
        let w = r * (0.80 + 0.75 * (1.0 - t)) * (1.0 + 0.07 * (a * 7.0 + k as f32).sin() * (1.0 - t));
        top + Vec3::new(a.cos() * w, a.sin() * w, -h * 0.10 - h * 0.055 * (1.0 - t) - 0.03 * h * (a * 5.0).sin() * (1.0 - t))
    });
    // gills, pleated, and the cap over them
    let high = wide * (0.50 + 0.22 * v(2));
    let tilt = Quat::from_rotation_z(v(3) * TAU) * Quat::from_rotation_x(if home.is_some() { 0.04 } else { 0.12 * v(4) });
    let at = Mat4::from_rotation_translation(tilt, top);
    let pleats = fine(120, 48);
    sheet(b.mesh(Surface::Frame), 3, pleats + 1, true, |i, j| {
        let (t, a) = (i as f32 / 2.0, j as f32 / pleats as f32 * TAU);
        let w = r * 0.6 + (wide * 0.955 - r * 0.6) * t;
        at.transform_point3(Vec3::new(a.cos() * w, a.sin() * w, 0.02 * wide - 0.13 * wide * t * t + if j % 2 == 0 { 0.035 * wide * (1.0 - t * 0.6) } else { 0.0 }))
    });
    let cap = CAPS[(v(5) * 3.99) as usize];
    let edge = |a: f32| 1.0 + 0.030 * (a * 5.0 + k as f32).sin() + 0.02 * (a * 11.0).sin();
    let rows = fine(13, 8);
    let over = |t: f32, a: f32| {
        // (from its curled rim up over the crown)
        let s = t * FRAC_PI_2 * 1.10 - 0.157;
        at.transform_point3(Vec3::new(a.cos() * wide * s.cos().max(0.0).powf(0.8) * edge(a), a.sin() * wide * s.cos().max(0.0).powf(0.8) * edge(a), -0.10 * wide + high * s.sin().max(-0.12) + 0.10 * wide * smooth(0.0, 0.35, t)))
    };
    sheet(b.mesh(cap), rows, n + 1, false, |i, j| over(i as f32 / (rows - 1) as f32, (j % n) as f32 / n as f32 * TAU));
    // pale warts on it
    for i in 0..fine(20, 9) as i32 {
        let (t, a) = (0.20 + 0.72 * v(20 + i).sqrt(), v(50 + i) * TAU + i as f32);
        let q = over(t, a);
        let n = (q - (top - Vec3::Z * wide * 0.7)).normalize_or(Vec3::Z);
        let s = wide * (0.07 + 0.07 * v(80 + i));
        lump(b.mesh(Surface::Snow), q, Vec3::new(s, s, s * 0.42), Quat::from_rotation_arc(Vec3::Z, n), 6, |d| 1.0 + 0.10 * (d.x * 6.0 + i as f32).sin());
    }
    let Some(turn) = home else { return };
    // a door with a little cap of its own, round windows, a chimney
    let q = Quat::from_rotation_z(turn);
    let wall = |z: f32| { let t = z / (h * 0.93); r * (1.0 + 0.32 * (1.0 - t).powi(4) - 0.22 * smooth(0.1, 0.8, t)) };
    let p = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let f = -wall(1.0);
    b.boxr(Surface::Door, p(0.0, f + 0.05, 1.0), Vec3::new(1.3, 0.7, 2.1), q);
    plate(b, Surface::Door, p(0.0, f - 0.30, 2.0), 0.65, q, 0.06);
    let arch: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; if t < 0.3 { p(-0.80, f - 0.28, t / 0.3 * 2.0) } else if t > 0.7 { p(0.80, f - 0.28, (1.0 - t) / 0.3 * 2.0) } else { let a = PI - (t - 0.3) / 0.4 * PI; p(a.cos() * 0.80, f - 0.28, 2.0 + a.sin() * 0.80) } }).collect();
    tube(b.mesh(Surface::Timber), &arch, |_| 0.14, 7);
    lathe(b.mesh(cap), Mat4::from_translation(p(0.0, f - 0.5, 2.95)), &[(1.7, -0.12), (1.62, 0.05), (1.2, 0.36), (0.6, 0.56), (0.001, 0.62)], 16, true);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(p(0.0, f - 0.9, -0.2)), &[(1.25, 0.0), (1.25, 0.32), (0.001, 0.34)], 14, false);
    glow(b, p(1.25, f - 0.25, 2.0), Vec3::new(0.20, 0.20, 0.26));
    let floors = ((h * 0.72 - 1.0) / 3.2) as i32;
    for i in 0..floors.max(1) {
        for (j, a) in [0.95f32, -0.95, 2.4, -2.4].into_iter().enumerate() {
            let z = 1.9 + i as f32 * 3.2 + 0.3 * j as f32;
            let t = q * Quat::from_rotation_z(a + 0.35 * i as f32);
            let w = |x: f32, y: f32, z: f32| c + t * Vec3::new(x, y, z);
            let o = -wall(z);
            plate(b, Surface::LitGlass, w(0.0, o + 0.05, z), 0.50, t, 0.10);
            let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; w(a.cos() * 0.54, o - 0.06, z + a.sin() * 0.54) }).collect();
            tube(b.mesh(Surface::Timber), &ring, |_| 0.09, 6);
            b.boxr(Surface::Timber, w(0.0, o - 0.08, z), Vec3::new(0.06, 0.07, 1.0), t);
            b.boxr(Surface::Timber, w(0.0, o - 0.08, z), Vec3::new(1.0, 0.07, 0.06), t);
        }
    }
    let s = over(0.55, turn + 0.6);
    tube(b.mesh(Surface::Stone), &[s - Vec3::Z * 0.6, s + Vec3::new(0.1, 0.0, 1.0), s + Vec3::new(0.0, 0.1, 1.9)], |_| 0.30, 8);
}

/// A clump of small ones that shine.
fn shiners(b: &mut Builder, c: Vec3, k: i32, land: &Land) {
    for i in 0..3 + (hash(k, 1, 885) * 4.0) as i32 {
        let q = land.on(c.truncate() + Vec2::from_angle(i as f32 * 2.2 + k as f32) * (0.3 + 0.8 * hash(k, i + 2, 885)));
        let h = 0.35 + 0.8 * hash(k, i + 9, 885);
        tube(b.mesh(Surface::Plaster), &[q - Vec3::Z * 0.1, q + Vec3::Z * h], |t| 0.07 - 0.02 * t, 5);
        glow(b, q + Vec3::Z * h, Vec3::new(0.24, 0.24, 0.15) * (0.7 + h * 0.7));
    }
}

/// The biggest: its middle, its stem, and the walk round it (how high, and how far round the stair goes to get there).
pub const OLD_CAP: (Vec2, f32) = (Vec2::new(0.0, 62.0), 6.4);
pub const GALLERY: f32 = 17.0;
const RISE: f32 = 0.26;
const ROUND: f32 = 0.125;
/// Where the stair starts (an angle; it's walked anticlockwise).
pub const FOOT: f32 = -FRAC_PI_2 + 0.5;

/// A place on the stair, `t` of the way up.
pub fn stair(t: f32) -> Vec3 {
    let a = FOOT + GALLERY / RISE * ROUND * t;
    (OLD_CAP.0 + Vec2::from_angle(a) * (OLD_CAP.1 * 1.05 + 1.7)).extend(GALLERY * t)
}

pub fn capstead(p: &mut Place, land: &Land) {
    let mid = Vec2::new(0.0, -144.0);
    let mut b = Builder::new();
    for (i, (x, y, h, r, w)) in [(-20.0f32, -158.0f32, 11.0f32, 3.3f32, 7.0f32), (-25.0, -137.0, 14.0, 3.7, 8.4), (22.0, -159.0, 9.5, 3.1, 6.6), (26.0, -137.0, 12.5, 3.5, 7.8), (-10.0, -119.0, 10.0, 3.0, 6.4), (13.0, -117.0, 16.0, 3.9, 9.0), (-48.0, -152.0, 9.0, 3.0, 6.2), (49.0, -150.0, 11.0, 3.3, 7.2), (-34.0, 40.0, 13.0, 3.6, 8.0), (36.0, 46.0, 11.0, 3.3, 7.2)].into_iter().enumerate() {
        let c = Vec2::new(x, y);
        mushroom(&mut b, land.on(c), h, r, w, Some(facing(c, if y > 0.0 { OLD_CAP.0 - Vec2::Y * 14.0 } else { mid })), i as i32 + 1);
    }
    // Old Cap, and the way up to its gallery
    let foot = land.on(OLD_CAP.0);
    mushroom(&mut b, foot, 33.0, OLD_CAP.1, 21.0, Some(0.0), 90);
    let n = (GALLERY / RISE) as i32;
    for k in 0..n {
        let t = k as f32 / n as f32;
        let c = stair(t) + Vec3::Z * foot.z;
        let a = FOOT + GALLERY / RISE * ROUND * t;
        let q = Quat::from_rotation_z(a);
        b.boxr(Surface::Door, c + Vec3::Z * 0.05, Vec3::new(3.2, 1.35, 0.16), q);
        if k % 3 == 0 { b.boxr(Surface::Timber, c + q * Vec3::X * 1.5 + Vec3::Z * 0.6, Vec3::new(0.12, 0.12, 1.2), q); b.boxr(Surface::Timber, c - q * Vec3::X * 0.4 - Vec3::Z * 0.5, Vec3::new(2.4, 0.18, 0.18), q * Quat::from_rotation_y(-0.35)) }
    }
    let rail: Vec<Vec3> = (0..=n).map(|k| { let t = k as f32 / n as f32; let a = FOOT + GALLERY / RISE * ROUND * t; stair(t) + Vec3::Z * (foot.z + 1.15) + Vec3::new(a.cos(), a.sin(), 0.0) * 1.5 }).collect();
    tube(b.mesh(Surface::Timber), &rail, |_| 0.06, 6);
    let end = FOOT + GALLERY / RISE * ROUND;
    // (the gallery's open where the stair comes up through it)
    let segs = 40;
    for k in 0..segs {
        let a = end + (k as f32 + 0.5) / segs as f32 * TAU;
        if k as f32 / segs as f32 * TAU > TAU - 10.5 * ROUND { continue }
        let q = Quat::from_rotation_z(a);
        let c = foot + Vec3::new(a.cos(), a.sin(), 0.0) * (OLD_CAP.1 + 2.0) + Vec3::Z * GALLERY;
        b.boxr(Surface::Door, c - Vec3::Z * 0.04, Vec3::new(4.8, 1.72, 0.16), q);
        b.boxr(Surface::Timber, c + q * Vec3::X * 2.3 + Vec3::Z * 0.55, Vec3::new(0.12, 0.12, 1.2), q);
        for h in [0.6f32, 1.12] { b.boxr(Surface::Timber, c + q * Vec3::X * 2.3 + Vec3::Z * h, Vec3::new(0.08, 1.76, 0.08), q) }
        if k % 4 == 0 { b.boxr(Surface::Timber, c - Vec3::Z * 1.0, Vec3::new(4.6, 0.24, 0.24), q * Quat::from_rotation_y(-0.42)) }
        if k % 5 == 2 { glow(&mut b, c + q * Vec3::X * 2.3 + Vec3::Z * 1.42, Vec3::new(0.2, 0.2, 0.26)) }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    // the wild ones, all over the isle
    let mut b = Builder::new();
    let mut n = 0;
    let mut put: Vec<(Vec2, f32)> = Vec::new();
    for i in 0..1400 {
        let q = (Vec2::new(hash(i, 1, 881), hash(i, 2, 881)) - 0.5) * 480.0;
        let big = hash(i, 3, 881).powi(2);
        let (h, w) = (4.0 + 20.0 * big, 1.9 + 9.5 * big);
        if land.inland(q) < 12.0 + w || land.road(q).0 < 3.6 + w * 0.32 || land.plot(q) < w * 0.75 || wanted(land, q, 3.5 + big * 3.0) || put.iter().any(|(o, r)| o.distance(q) < (r + w) * 0.86) { continue }
        n += 1;
        if n > fine(74, 34) { break }
        put.push((q, w));
        mushroom(&mut b, land.on(q), h, 0.55 + 1.7 * big, w, None, i);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.seen();
    let mut b = Builder::new();
    for i in 0..fine(150, 60) as i32 {
        let q = (Vec2::new(hash(i, 1, 882), hash(i, 2, 882)) - 0.5) * 440.0;
        if land.inland(q) < 10.0 || land.road(q).0 < 3.4 || land.plot(q) < -8.0 { continue }
        shiners(&mut b, land.on(q), i, land);
    }
    for s in land.isle.roads[0].windows(2).skip(2) {
        let d = (s[1] - s[0]).truncate();
        let side = Vec2::new(-d.y, d.x).normalize_or_zero();
        for k in 0..(d.length() / 13.0) as i32 { let e = if k % 2 == 0 { 3.8 } else { -3.8 }; shiners(&mut b, land.on(s[0].truncate() + d * ((k as f32 + 0.5) * 13.0 / d.length()) + side * e), k + 900 + s[0].y as i32, land) }
    }
    p.add(b.finish(), Mat4::IDENTITY, false);
    village(p, land, mid, 12.5);
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (27.0, -5.2, 3.0, 7.5)]);
    rocks(p, land, Surface::Rock, 350, 0.9);
    grow(p, land, 700, 0.08, 0.0, 30.0);
}
