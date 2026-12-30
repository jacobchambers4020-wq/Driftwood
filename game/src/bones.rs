//! What the dead giants left: the bones of Ribhaven, and the skull over Cutlass Cay. (Jacob, Dec 30, 2026: "make a little more detail for
//! any island with bones on it.")

use crate::far::{glow, lump, rope, sheet, tube};
use crate::land::{hash, smooth, Land};
use glam::{Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const BONE: Surface = Surface::Snow;

fn fine(n: usize, low: usize) -> usize {
    if crate::low() { low } else { n }
}

/// Soft noise that comes round again at the picture's edges.
fn round(u: f32, v: f32, cells: (i32, i32), seed: i32) -> f32 {
    let (x, y) = (u * cells.0 as f32, v * cells.1 as f32);
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b) = (s(x - x.floor()), s(y - y.floor()));
    let h = |i: i32, j: i32| hash(i.rem_euclid(cells.0), j.rem_euclid(cells.1), seed as u32);
    let mix = |p: f32, q: f32, t: f32| p + (q - p) * t;
    mix(mix(h(i, j), h(i + 1, j), a), mix(h(i, j + 1), h(i + 1, j + 1), a), b)
}

/// Old bone: its colours, and its lie (a normal map).
pub fn picture(n: usize) -> (Vec<u8>, Vec<u8>) {
    let at = |x: usize, y: usize| {
        let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
        let warp = round(u, v, (5, 5), 951) * 0.10;
        // grain along it, pits, and cracks that run with the grain
        let grain = round(u, v, (90, 7), 952) * 0.6 + round(u, v, (180, 16), 953) * 0.4;
        let pit = smooth(0.70, 0.86, round(u, v, (60, 60), 954)) * smooth(0.45, 0.70, round(u, v, (6, 6), 955));
        let line = |cells: (i32, i32), seed: i32, wide: f32| smooth(wide, 0.0, (round(u + warp, v, cells, seed) - 0.5).abs());
        let crack = (line((7, 2), 956, 0.022) * smooth(0.42, 0.62, round(u, v, (4, 5), 957))).max(line((15, 4), 958, 0.026) * smooth(0.55, 0.72, round(u, v, (6, 7), 959)) * 0.7);
        let stain = round(u, v, (3, 4), 960) * 0.35 + round(u, v, (9, 8), 961) * 0.25 + round(u, v, (24, 20), 963) * 0.25 + round(u, v, (50, 12), 964) * 0.15;
        (grain * 0.22 - pit * 0.55 - crack * 1.0 + round(u, v, (22, 14), 962) * 0.35, stain, crack.max(pit * 0.8), grain)
    };
    let all: Vec<_> = (0..n * n).map(|i| at(i % n, i / n)).collect();
    let (mut color, mut lie) = (Vec::with_capacity(n * n * 4), Vec::with_capacity(n * n * 4));
    for y in 0..n {
        for x in 0..n {
            let (_, stain, dark, grain) = all[y * n + x];
            let c = Vec3::new(0.93, 0.87, 0.74).lerp(Vec3::new(0.72, 0.60, 0.44), smooth(0.36, 0.72, stain) * 0.75) * (0.90 + 0.16 * grain);
            let c = c.lerp(Vec3::new(0.22, 0.15, 0.10), dark * 0.82).clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
            color.extend([c.x as u8, c.y as u8, c.z as u8, 255]);
            let h = |x: usize, y: usize| all[(y % n) * n + x % n].0;
            let k = 2.4 * n as f32 / 1024.0;
            let d = Vec3::new((h(x + n - 1, y) - h(x + 1, y)) * k, (h(x, y + n - 1) - h(x, y + 1)) * k, 1.0).normalize() * 127.0 + 128.0;
            lie.extend([d.x as u8, d.y as u8, d.z as u8, 255]);
        }
    }
    (color, lie)
}

/// A long bone through some points, a knuckle at each end. `r`: how thick in the middle.
fn long_bone(b: &mut Builder, line: &[Vec3], r: f32, knob: (f32, f32), k: i32) {
    let n = line.len();
    tube(b.mesh(BONE), line, |v| r * (1.0 + 0.55 * (1.0 - smooth(0.0, 0.16, v)) + 0.55 * smooth(0.84, 1.0, v) + 0.05 * (v * 23.0 + k as f32).sin()), fine(14, 8));
    for (end, on, big) in [(line[0], line[1], knob.0), (line[n - 1], line[n - 2], knob.1)] {
        if big <= 0.0 { continue }
        let d = (end - on).normalize_or(Vec3::Z);
        let side = d.cross(Vec3::Z).normalize_or(Vec3::X);
        for s in [-1.0f32, 1.0] {
            lump(b.mesh(BONE), end + side * s * r * 0.75 * big - d * r * 0.2, Vec3::splat(r * 1.12 * big), Quat::IDENTITY, fine(11, 6), |q| 1.0 + 0.07 * (q.x * 5.0 + q.z * 4.0 + k as f32).sin());
        }
    }
}

/// A rib, from the spine down to its foot, with what people have bound round it.
pub fn rib(b: &mut Builder, line: &[Vec3], thick: f32, k: i32) {
    // (more points than it's given, so it bends smoothly)
    let n = line.len() - 1;
    let at = |t: f32| { let x = (t * n as f32).min(n as f32 - 0.001); let i = x as usize; line[i].lerp(line[i + 1], x - i as f32) };
    let steps = fine(30, 14);
    let l: Vec<Vec3> = (0..=steps).map(|i| at(i as f32 / steps as f32)).collect();
    let r = |v: f32| (0.62 + 0.25 * (v * PI).sin()) * thick * (1.05 - 0.45 * v * v) * (1.0 + 0.045 * (v * 31.0 + k as f32 * 1.7).sin() + 0.5 * (1.0 - smooth(0.0, 0.07, v)));
    tube(b.mesh(BONE), &l, r, fine(15, 9));
    // its two heads, where it sat against the back
    for d in [0.0f32, 0.055] { lump(b.mesh(BONE), at(d), Vec3::splat(thick * 0.98), Quat::from_rotation_z(k as f32), fine(11, 7), |q| 0.95 + 0.10 * (q.x * 4.0 + q.y * 3.0).sin()) }
    // rope and gold wound about it, at a height to reach
    for (v, s, w) in [(0.80f32, Surface::Thatch, 5), (0.71, Surface::Gold, 1), (0.88, Surface::Terracotta, 2)] {
        if (k + w) % 3 == 0 { continue }
        for j in 0..w {
            let v = v + j as f32 * 0.008;
            let (c, d) = (at(v), (at(v + 0.01) - at(v - 0.01)).normalize());
            let q = Quat::from_rotation_arc(Vec3::Z, d);
            let ring: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; c + q * Vec3::new(a.cos(), a.sin(), 0.0) * (r(v) + 0.05) }).collect();
            tube(b.mesh(s), &ring, |_| if w == 1 { 0.16 } else { 0.09 }, 5);
        }
    }
}

/// One bone of the back, its axis along its own y. `big`: its size.
pub fn vertebra(b: &mut Builder, c: Vec3, q: Quat, big: f32, k: i32) {
    let p = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z) * big;
    // the drum, waisted, with a rim at both ends
    let l: Vec<Vec3> = (0..=8).map(|i| p(0.0, -1.7 + 3.4 * i as f32 / 8.0, 0.0)).collect();
    tube(b.mesh(BONE), &l, |v| big * (0.88 + 0.44 * (2.0 * v - 1.0).abs().powi(3)), fine(18, 10));
    for y in [-1.72f32, 1.72] { lump(b.mesh(BONE), p(0.0, y, 0.0), Vec3::new(1.26, 0.22, 1.26) * big, q, fine(11, 7), |_| 1.0) }
    // the arch over the cord, and the spur, leaning back
    for s in [-1.0f32, 1.0] {
        tube(b.mesh(BONE), &[p(s * 0.75, 0.2, 0.7), p(s * 0.78, 0.0, 1.35), p(0.0, -0.3, 1.95)], |_| big * 0.32, fine(9, 6));
        // wings to the sides, knobbed, and the small hooks that lock it to the next
        tube(b.mesh(BONE), &[p(s * 0.8, 0.1, 0.4), p(s * 1.7, -0.1, 0.65), p(s * 2.6, -0.7, 0.45)], |v| big * (0.44 - 0.16 * v), fine(10, 6));
        lump(b.mesh(BONE), p(s * 2.65, -0.72, 0.45), Vec3::splat(0.36 * big), q, fine(9, 6), |_| 1.0);
        tube(b.mesh(BONE), &[p(s * 0.6, 0.4, 1.35), p(s * 0.72, 1.5, 1.5), p(s * 0.62, 2.2, 1.25)], |v| big * (0.26 - 0.12 * v), 7);
    }
    let tall = 1.0 + 0.18 * (k as f32 * 1.3).sin();
    tube(b.mesh(BONE), &[p(0.0, -0.2, 1.7), p(0.0, -0.7, 1.7 + 1.0 * tall), p(0.0, -1.4, 1.7 + 1.9 * tall), p(0.0, -1.9, 1.7 + 2.4 * tall)], |v| big * (0.50 - 0.20 * v), fine(11, 6));
    lump(b.mesh(BONE), p(0.0, -1.95, 1.7 + 2.45 * tall), Vec3::new(0.34, 0.62, 0.36) * big, q, fine(9, 6), |_| 1.0);
}

/// Its shoulder blade and its arm on one side (`s`), flung out over the sand, the hand spread.
pub fn arm(b: &mut Builder, land: &Land, from: Vec3, s: f32) {
    // the blade: a leaning fan with a ridge down it
    let q = Quat::from_rotation_z(s * 0.15) * Quat::from_rotation_y(s * 0.42);
    let c = from + Vec3::new(0.0, 0.0, -1.5);
    let (rows, cols) = (fine(13, 8), fine(17, 9));
    for face in [-1.0f32, 1.0] {
        sheet(b.mesh(BONE), rows, cols, true, |i, j| {
            let (v, u) = (i as f32 / (rows - 1) as f32, j as f32 / (cols - 1) as f32 * 2.0 - 1.0);
            let wide = 1.5 + 6.2 * v.powf(0.75);
            let edge = 1.0 - u.abs().powi(4);
            c + q * Vec3::new(face * (0.16 + 0.34 * edge * (1.0 - 0.5 * v)) + 0.8 * u * u * v, u * wide - 1.5 * v, 11.0 * v - 7.0 - 1.4 * u * u * v)
        });
    }
    tube(b.mesh(BONE), &[c + q * Vec3::new(s * 0.4, 0.0, -7.0), c + q * Vec3::new(s * 1.3, 0.3, -2.0), c + q * Vec3::new(s * 0.7, 1.8, 4.2)], |v| 0.75 - 0.4 * v, fine(10, 6));
    let g = |x: f32, y: f32, up: f32| Vec2::new(x, y).extend(land.at(Vec2::new(x, y)) + up);
    let shoulder = c + q * Vec3::new(s * 0.8, 0.0, -7.6);
    let (elbow, wrist) = (g(s * 62.0, 92.0, 2.0), g(s * 86.0, 54.0, 1.3));
    let bow = |a: Vec3, z: Vec3, up: f32| -> Vec<Vec3> { (0..=8).map(|i| { let t = i as f32 / 8.0; a.lerp(z, t) + Vec3::Z * up * (t * PI).sin() }).collect() };
    long_bone(b, &bow(shoulder, elbow, 2.2), 1.45, (1.25, 1.2), 1);
    long_bone(b, &bow(elbow + Vec3::new(0.0, 1.0, 0.0), wrist + Vec3::new(s * 1.3, 0.0, 0.0), 1.4), 0.92, (1.1, 1.1), 2);
    long_bone(b, &bow(elbow - Vec3::new(s * 1.6, 1.0, 0.0), wrist - Vec3::new(s * 1.3, 0.0, 0.0), 0.7), 0.74, (1.1, 1.1), 3);
    // the wrist's cobbles, then five fingers, three joints and a claw each
    for i in 0..7 { let a = i as f32 * 0.9; lump(b.mesh(BONE), wrist + Vec3::new(a.cos() * 1.9, a.sin() * 1.1 - 1.8, 0.2), Vec3::new(1.05, 0.9, 0.8), Quat::from_rotation_z(a), fine(9, 6), |d| 1.0 + 0.10 * (d.x * 5.0 + a).sin()) }
    for f in 0..5 {
        let way = Vec2::from_angle(-FRAC_PI_2 + s * (f as f32 - 1.6) * 0.30);
        let mut at = wrist.truncate() + way * 3.0 + Vec2::new(s * (f as f32 - 2.0) * 0.7, 0.0);
        let mut z = land.at(at) + 0.9;
        let mut r = if f == 0 { 0.62 } else { 0.70 };
        for j in 0..if f == 0 { 3 } else { 4 } {
            let len = [6.4f32, 4.6, 3.4, 2.6][j] * if f == 2 { 1.12 } else { 1.0 };
            let next = at + way * len;
            let end = land.at(next) + [1.7f32, 1.5, 0.8, 0.3][j];
            let (p0, p1) = (at.extend(z), next.extend(end));
            let last = j == if f == 0 { 2 } else { 3 };
            if last {
                // the claw, hooked into the sand
                let m = (p0 + p1) / 2.0 + Vec3::Z * 1.3;
                tube(b.mesh(Surface::Iron), &[p0, p0.lerp(m, 0.6), m, p1, p1 + way.extend(-1.3) * 0.7], |v| r * (1.25 - 1.15 * v), fine(10, 6));
            } else {
                long_bone(b, &bow(p0, p1, 0.35), r, (1.0, 0.95), f * 7 + j as i32);
            }
            (at, z, r) = (next, end, r * 0.88);
        }
    }
}

/// A smaller beast, half under the sand, on its side. `size`: about how long.
pub fn lesser(b: &mut Builder, land: &Land, at: Vec2, yaw: f32, size: f32, k: i32) {
    let (d, e) = (Vec2::from_angle(yaw), Vec2::from_angle(yaw + FRAC_PI_2));
    let on = |x: f32, y: f32, up: f32| { let q = at + d * x * size + e * y * size; q.extend(land.at(q) + up * size) };
    let n = 13;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let bend = 0.10 * (t * 3.0 + k as f32).sin();
        let big = size * (0.012 + 0.016 * (t * PI).sin());
        let c = on(t * 0.8 - 0.4, bend, 0.03);
        lump(b.mesh(BONE), c, Vec3::new(1.5, 1.2, 1.2) * big, Quat::from_rotation_z(yaw), fine(9, 6), |q| 0.85 + 0.25 * q.x.abs().powi(3));
        tube(b.mesh(BONE), &[c, c + Vec3::Z * big * 1.8 + (d * -big).extend(0.0)], |v| big * (0.45 - 0.3 * v), 6);
        if (2..11).contains(&i) {
            let long = 0.21 * ((t - 0.1) * PI * 1.1).sin().max(0.2);
            for s in [-1.0f32, 1.0] {
                if hash(k, i * 2 + (s > 0.0) as i32, 890) < 0.18 { continue }
                let l: Vec<Vec3> = (0..=7).map(|j| { let a = j as f32 / 7.0 * 2.3; on(t * 0.8 - 0.4 - 0.02 * a, bend + s * long * a.sin(), 0.03 + long * 0.62 * (1.0 - a.cos()) * if s > 0.0 { 1.0 } else { 0.55 }) }).collect();
                tube(b.mesh(BONE), &l, |v| size * (0.0085 - 0.0055 * v), fine(8, 5));
            }
        }
    }
    // its head: a long beaked skull, an eye looking at the sky
    let h = on(0.50, 0.10 * (3.0 + k as f32).sin(), 0.035);
    let q = Quat::from_rotation_z(yaw) * Quat::from_rotation_x(0.35);
    let r = size * 0.085;
    lump(b.mesh(BONE), h, Vec3::new(1.25, 0.80, 0.72) * r, q, fine(21, 11), |v| { let eye = |s: f32| (-(v - Vec3::new(0.35, s * 0.72, 0.52).normalize()).length_squared() / 0.075).exp(); 1.0 - 0.45 * (eye(1.0) + eye(-1.0)) });
    tube(b.mesh(BONE), &[h + q * Vec3::new(0.7, 0.0, 0.0) * r, h + q * Vec3::new(1.7, 0.0, -0.05) * r, h + q * Vec3::new(2.7, 0.0, -0.35) * r], |v| r * (0.55 - 0.48 * v), fine(11, 7));
    for s in [-1.0f32, 1.0] { tube(b.mesh(BONE), &[h + q * Vec3::new(-0.5, s * 0.6, 0.4) * r, h + q * Vec3::new(-1.4, s * 1.0, 0.7) * r, h + q * Vec3::new(-2.1, s * 0.8, 1.1) * r], |v| r * (0.24 - 0.22 * v), 7) }
}

/// Two great tusks crossed over the way up from the pier, a lantern where they meet and the town's name under it.
pub fn gate(b: &mut Builder, c: Vec3) {
    for s in [-1.0f32, 1.0] {
        let l: Vec<Vec3> = (0..=fine(22, 12)).map(|i| { let t = i as f32 / fine(22, 12) as f32; let a = t * 1.95; c + Vec3::new(s * (7.4 * a.cos() + 0.9 * (a * 1.6).sin()), s * 0.45, 9.6 * a.sin().max(0.0).powf(0.9) - 1.2 * (1.0 - t)) }).collect();
        tube(b.mesh(BONE), &l, |v| 0.78 * (1.0 - v).powf(0.55) + 0.07, fine(15, 8));
        for i in 0..8 { lump(b.mesh(Surface::Rock), c + Vec3::new(s * 7.4 + (i as f32 * 0.8).cos() * 1.2, (i as f32 * 0.8).sin() * 1.2, 0.1), Vec3::new(0.55, 0.45, 0.38), Quat::from_rotation_z(i as f32), 6, |d| 1.0 + 0.1 * (d.x * 5.0).sin()) }
        for z in [0.09f32, 0.12, 0.15] {
            let i = (z * fine(22, 12) as f32) as usize;
            let ring: Vec<Vec3> = (0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; l[i.max(1)] + Vec3::new(a.cos() * 0.86, a.sin() * 0.86, (z - 0.12) * 14.0) }).collect();
            tube(b.mesh(Surface::Gold), &ring, |_| 0.10, 5);
        }
    }
    let top = c + Vec3::Z * 9.0;
    rope(b, &[top, top - Vec3::Z * 1.5], 0.04);
    glow(b, top - Vec3::Z * 1.95, Vec3::new(0.42, 0.42, 0.55));
    for s in [-1.0f32, 1.0] { rope(b, &[c + Vec3::new(s * 2.0, 0.0, 7.6), c + Vec3::new(s * 1.7, 0.0, 5.7)], 0.03) }
    b.boxa(Surface::Timber, c + Vec3::new(-2.2, -0.09, 4.9), c + Vec3::new(2.2, 0.09, 5.7));
    // small bones strung up to knock together in the wind
    for i in 0..9 {
        let x = -2.0 + i as f32 * 0.5;
        let long = 0.5 + 0.4 * hash(i, 3, 891);
        rope(b, &[c + Vec3::new(x, 0.0, 4.9), c + Vec3::new(x, 0.0, 4.55)], 0.015);
        tube(b.mesh(BONE), &[c + Vec3::new(x, 0.0, 4.55), c + Vec3::new(x + 0.02, 0.0, 4.55 - long)], |v| 0.06 + 0.05 * (2.0 * v - 1.0).abs().powi(4), 6);
    }
}

/// A pair of horns curling out of a skull, ringed. `c`: between them; `r`: how far apart; they face -y.
pub fn horns(b: &mut Builder, c: Vec3, r: f32, long: f32, thick: f32) {
    for s in [-1.0f32, 1.0] {
        let n = fine(34, 16);
        let l: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * 3.6; let k = long * (0.42 - 0.14 * t); c + Vec3::new(s * (r + k * 0.9 * a.sin().max(-0.4) + long * 0.20 * t), k * (1.0 - a.cos()) * 0.9 * 0.55 - long * 0.75 * t * t, k * (1.0 - a.cos()) * 0.62 + long * 0.10 * t) }).collect();
        tube(b.mesh(Surface::Slate), &l, |v| thick * (1.0 - v).powf(0.7) * (1.0 + 0.10 * (v * 95.0).sin().max(0.0)) + 0.05, fine(14, 8));
    }
}

/// A crack across a skull: along points on it.
pub fn crack(b: &mut Builder, line: &[Vec3], wide: f32) {
    tube(b.mesh(Surface::Iron), line, |v| wide * (1.0 - v).max(0.12), 5);
}

/// Two long bones crossed behind something, standing up out of the ground. `r`: about how far each reaches.
pub fn crossed(b: &mut Builder, c: Vec3, r: f32) {
    for s in [-1.0f32, 1.0] {
        let l: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 6.0 - 1.0; c + Vec3::new(s * t * r, s * r * 0.05, t * r * 0.62 + r * 0.22 + 0.02 * r * (t * 3.0).cos()) }).collect();
        long_bone(b, &l, r * 0.075, (1.55, 1.55), s as i32 + 4);
    }
}
