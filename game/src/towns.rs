//! The detail of Sky Peak Island's towns and castle (Jacob, Dec 30, 2026: "add more detail to the castle and the towns"): houses no two
//! of them alike, paving, flowers, washing, and whatever the people of each peak have to do.

use crate::far::sheet;
use crate::land::{fbm, hash, Land};
use crate::place::Place;
use crate::settle::{barrel, crate_box};
use crate::sky::{glow, hanging, lathe, lump, plate, plume, rope, tube, tower, wing, CROWN, FLOOR, PEAKS};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::landmarks::{gable_roof, hip_roof};
use hearth_game::town::{Builder, Surface};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How much of the small stuff there is: less on a laptop.
pub fn some(n: i32) -> i32 {
    if crate::low() { (n + 2) / 3 } else { n }
}

/// Blossom: `kind` is red, rose, gold or violet.
pub fn blossom(b: &mut Builder, c: Vec3, r: f32, kind: usize) {
    let m = b.mesh(Surface::Bloom);
    let from = m.vertices.len();
    lump(m, c, Vec3::new(r, r, r * 0.7), Quat::IDENTITY, 5, |_| 1.0);
    m.vertices[from..].iter_mut().for_each(|v| v.uv = [(kind % 4) as f32 * 0.25 + 0.03 + (v.uv[0] * 2.0).fract() * 0.19, v.uv[1] * 2.0]);
}

/// A bed of flowers from one place to another, `wide` across, low stones round it.
pub fn bed(b: &mut Builder, a: Vec3, c: Vec3, wide: f32, k: i32) {
    let (way, long) = ((c - a).normalize(), a.distance(c));
    let side = Vec3::new(-way.y, way.x, 0.0);
    let q = Quat::from_rotation_z(way.y.atan2(way.x));
    b.boxr(Surface::Door, (a + c) / 2.0 + Vec3::Z * 0.02, Vec3::new(long, wide, 0.24), q);
    for s in [-1.0f32, 1.0] {
        let n = some((long / 0.5) as i32).max(2);
        for i in 0..=n { let j = hash(i, k, 1900); lump(b.mesh(Surface::Stone), a + way * long * i as f32 / n as f32 + side * s * wide * 0.52 + Vec3::Z * 0.10, Vec3::new(0.27, 0.20, 0.17) * (0.8 + 0.5 * j), Quat::from_rotation_z(j * 6.0), 5, |_| 1.0) }
    }
    for i in 0..some((long * wide * 6.0) as i32) {
        let (x, y, h) = (hash(i, k, 1901), hash(i, k + 1, 1901) - 0.5, hash(i, k + 2, 1901));
        let at = a + way * long * (0.04 + 0.92 * x) + side * y * wide * 0.82;
        lump(b.mesh(Surface::Leaf), at + Vec3::Z * 0.22, Vec3::new(0.20, 0.20, 0.17), Quat::from_rotation_z(h * 6.0), 5, |_| 1.0);
        blossom(b, at + Vec3::Z * (0.38 + 0.16 * h), 0.085 + 0.05 * h, (x * 3.0) as usize + k as usize);
    }
}

/// Flagstones over a round of ground, each its own shape, grass between.
pub fn flags(b: &mut Builder, land: &Land, c: Vec2, r: f32, k: i32) {
    let step = if crate::low() { 1.9 } else { 1.25 };
    let n = (r / step) as i32 + 1;
    for y in -n..=n {
        for x in -n..=n {
            let j = |s: i32| hash(x + 40 * k, y, 1910 + s as u32);
            let q = c + Vec2::new(x as f32 + 0.5 * (y & 1) as f32 + 0.25 * (j(1) - 0.5), y as f32 * 0.92 + 0.25 * (j(2) - 0.5)) * step;
            // (thinning out at the edge)
            if q.distance(c) > r * (0.80 + 0.22 * j(3)) || j(4) < 0.06 { continue }
            slab(b, land.on(q), step * (0.50 + 0.07 * j(5)), (j(6) * 90.0) as i32, if j(7) < 0.45 { Surface::Rock } else { Surface::Stone });
        }
    }
}

/// One flat stone of five to seven sides, just proud of the ground.
pub fn slab(b: &mut Builder, c: Vec3, r: f32, k: i32, s: Surface) {
    let n = 5 + k.rem_euclid(3) as usize;
    // (a stone's own picture from the middle of one block of the wall's, so no joint runs across it)
    let block = [(0.238f32, 0.30f32), (0.44, 0.50), (0.335, 0.70), (0.66, 0.70), (0.62, 0.095)][k.rem_euclid(5) as usize];
    // (one flat face, its picture laid straight across it; a worn edge falling away all round)
    let m = b.mesh(s);
    let base = m.vertices.len() as u32;
    let low = crate::low();
    let rims: &[(f32, f32)] = if low { &[(0.92, 0.055), (1.02, -0.10)] } else { &[(0.88, 0.055), (1.0, 0.03), (1.03, -0.14)] };
    for &(wide, z) in rims {
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU + 0.35 * hash(k, i as i32, 1920);
            let d = r * (0.88 + 0.24 * hash(k, i as i32, 1921)) * wide;
            let q = c + Vec3::new(a.cos() * d, a.sin() * d, z);
            let normal = if z > 0.05 { Vec3::Z } else { Vec3::new(a.cos(), a.sin(), if z > 0.0 { 1.4 } else { 0.2 }).normalize() };
            m.vertices.push(hearth_render::Vertex { pos: q.into(), normal: normal.into(), uv: if s == Surface::Stone { [block.0 + a.cos() * d / r * 0.066, block.1 + a.sin() * d / r * 0.066] } else { [q.x * 0.16 + k as f32 * 0.37, q.y * 0.16 + k as f32 * 0.61] } });
        }
    }
    let n = n as u32;
    for i in 1..n - 1 { m.indices.extend([base, base + i, base + i + 1]) }
    for row in 0..rims.len() as u32 - 1 { for i in 0..n { let (a, e) = (base + row * n + i, base + row * n + (i + 1) % n); m.indices.extend([a, a + n, e + n, a, e + n, e]) } }
}

/// A path of flagstones along a line.
pub fn path(b: &mut Builder, land: &Land, line: &[Vec2], wide: f32, k: i32) {
    for w in line.windows(2) {
        let (d, long) = ((w[1] - w[0]).normalize(), w[0].distance(w[1]));
        let step = if crate::low() { 1.15 } else { 0.85 };
        for i in 0..(long / step) as i32 {
            for e in 0..(wide / step).ceil() as i32 {
                let j = |s: u32| hash(i * 7 + e, k, 1930 + s);
                let q = w[0] + d * (i as f32 + 0.5 * (e & 1) as f32) * step + d.perp() * ((e as f32 + 0.5) * step - wide / 2.0 + 0.2 * (j(0) - 0.5));
                slab(b, land.on(q), step * 0.53, (j(1) * 90.0) as i32, if j(2) < 0.45 { Surface::Rock } else { Surface::Stone });
            }
        }
    }
}

/// Flags on a cord, sagging from one place to another.
pub fn bunting(b: &mut Builder, a: Vec3, c: Vec3, colours: &[Surface]) {
    let long = a.distance(c);
    let at = |t: f32| a.lerp(c, t) - Vec3::Z * long * 0.34 * t * (1.0 - t);
    rope(b, &(0..=14).map(|i| at(i as f32 / 14.0)).collect::<Vec<_>>(), 0.022);
    let n = some((long / 0.62) as i32).max(3);
    for i in 1..n {
        let t = i as f32 / n as f32;
        let (p, q) = (at(t - 0.22 / long), at(t + 0.22 / long));
        let tip = at(t) - Vec3::Z * 0.52;
        let face = (q - p).cross(Vec3::Z).normalize_or(Vec3::Y);
        for f in [face, -face] { b.tri(colours[i as usize % colours.len()], p, q, tip, f) }
    }
}

/// A pole for the cords.
pub fn pole(b: &mut Builder, c: Vec3, h: f32) -> Vec3 {
    b.cyl(Surface::Timber, c - Vec3::Z * 0.3, 0.10, h + 0.3, 8, true);
    lump(b.mesh(Surface::Gold), c + Vec3::Z * (h + 0.1), Vec3::splat(0.17), Quat::IDENTITY, 7, |_| 1.0);
    c + Vec3::Z * (h - 0.1)
}

pub fn seat(b: &mut Builder, c: Vec3, turn: f32) {
    let q = Quat::from_rotation_z(turn);
    for y in [-0.16f32, 0.06] { b.boxr(Surface::Door, c + q * Vec3::new(0.0, y, 0.48), Vec3::new(1.9, 0.19, 0.07), q) }
    b.boxr(Surface::Door, c + q * Vec3::new(0.0, 0.24, 0.84), Vec3::new(1.9, 0.06, 0.28), q);
    for x in [-0.78f32, 0.78] { b.boxr(Surface::Iron, c + q * Vec3::new(x, 0.02, 0.24), Vec3::new(0.08, 0.46, 0.48), q); b.boxr(Surface::Iron, c + q * Vec3::new(x, 0.25, 0.7), Vec3::new(0.07, 0.06, 0.7), q) }
}

/// A shop's sign on an iron arm, a gilt something on it. Hangs out from `c` along `out`.
pub fn sign(b: &mut Builder, c: Vec3, out: Vec3, what: u32) {
    let q = Quat::from_rotation_arc(Vec3::X, out);
    b.boxr(Surface::Iron, c + out * 0.55, Vec3::new(1.1, 0.05, 0.05), q);
    tube(b.mesh(Surface::Iron), &(0..=8).map(|i| { let a = i as f32 / 8.0 * FRAC_PI_2; c + out * 0.75 * a.sin() - Vec3::Z * 0.55 * a.cos() }).collect::<Vec<_>>(), |_| 0.025, 5);
    let m = c + out * 0.72 - Vec3::Z * 0.52;
    b.boxr(Surface::Door, m, Vec3::new(0.82, 0.07, 0.66), q);
    for z in [-0.33f32, 0.33] { b.boxr(Surface::Gold, m + Vec3::Z * z, Vec3::new(0.88, 0.10, 0.05), q) }
    let side = q * Vec3::Y;
    for s in [-1.0f32, 1.0] {
        let f = m + side * s * 0.05;
        match what % 5 {
            0 => { lump(b.mesh(Surface::Gold), f, Vec3::new(0.24, 0.05, 0.12), q, 8, |_| 1.0); b.boxr(Surface::Gold, f + out * 0.27, Vec3::new(0.13, 0.05, 0.18), q) }
            1 => { b.boxr(Surface::Gold, f - Vec3::Z * 0.02, Vec3::new(0.08, 0.05, 0.40), q); b.boxr(Surface::Gold, f + Vec3::Z * 0.14, Vec3::new(0.34, 0.07, 0.15), q) }
            2 => plume(b, Surface::Gold, f - Vec3::Z * 0.24, Vec3::Z, out, 0.5, 0.11, 0.0),
            3 => { lathe(b.mesh(Surface::Gold), Mat4::from_translation(f - Vec3::Z * 0.2), &[(0.07, 0.0), (0.10, 0.08), (0.05, 0.22), (0.12, 0.38)], 8, true) }
            _ => for i in 0..5 { let a = i as f32 / 5.0 * TAU; lump(b.mesh(Surface::Gold), f + out * a.cos() * 0.15 + Vec3::Z * a.sin() * 0.15, Vec3::splat(0.085), Quat::IDENTITY, 5, |_| 1.0) },
        }
    }
}

pub fn lamp(b: &mut Builder, c: Vec3, h: f32) {
    lathe(b.mesh(Surface::Iron), Mat4::from_translation(c), &[(0.22, -0.2), (0.20, 0.18), (0.08, 0.40), (0.06, h - 0.3), (0.15, h - 0.1), (0.15, h)], 9, false);
    glow(b, c + Vec3::Z * (h + 0.24), Vec3::new(0.17, 0.17, 0.24));
    b.cone(Surface::Iron, c + Vec3::Z * (h + 0.44), 0.26, 0.24, 8);
}

/// Creeper up a wall: from `c`, `w` along `side` and `h` high, on a wall facing `out`.
pub fn creeper(b: &mut Builder, c: Vec3, side: Vec3, out: Vec3, w: f32, h: f32, k: i32) {
    for i in 0..some((w * h * 5.0) as i32) {
        let (u, v) = (hash(i, k, 1940), hash(i, k + 1, 1940));
        if fbm(Vec2::new(u * w, v * h) / 1.3 + k as f32, 1941) < 0.34 + 0.34 * v { continue }
        let r = 0.16 + 0.15 * hash(i, k + 2, 1940);
        let at = c + side * (u - 0.5) * w + Vec3::Z * v * h + out * 0.05;
        lump(b.mesh(Surface::Leaf), at, Vec3::splat(r) * (Vec3::ONE - out.abs() * 0.5), Quat::IDENTITY, 5, |_| 1.0);
        if i % 9 == 0 { blossom(b, at + out * r * 0.6, 0.075, k as usize) }
    }
}

/// How a peak builds: walls, frame, roof.
#[derive(Clone, Copy)]
pub struct Style {
    pub wall: Surface,
    pub roof: Surface,
    /// Dark timbers let into the walls.
    pub framed: bool,
}

/// A house: its front -y. Everything about it (storeys, roof, porch, balcony, chimney, boxes of flowers) comes from `k`.
pub fn house(b: &mut Builder, at: Mat4, w: f32, d: f32, k: u32, s: Style) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let j = |n: i32| hash(k as i32, n, 1950);
    let two = j(1) > 0.42;
    let (h1, h2) = (2.9 + 0.3 * j(2), 2.5 + 0.3 * j(3));
    let over = if two { 0.38 } else { 0.0 };
    b.boxr(Surface::Stone, v(0.0, 0.0, -0.45), Vec3::new(w + 0.45, d + 0.45, 1.75), q);
    b.boxr(if j(4) < 0.4 { Surface::Stone } else { s.wall }, v(0.0, 0.0, 0.42 + h1 / 2.0), Vec3::new(w, d, h1), q);
    let top = 0.42 + h1 + if two { h2 } else { 0.0 };
    let (uw, ud) = (w + over * 2.0, d + over * 2.0);
    if two {
        b.boxr(s.wall, v(0.0, 0.0, 0.42 + h1 + h2 / 2.0), Vec3::new(uw, ud, h2), q);
        b.boxr(Surface::Timber, v(0.0, 0.0, 0.42 + h1 + 0.02), Vec3::new(uw + 0.12, ud + 0.12, 0.26), q);
        for x in 0..6 { for y in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v((x as f32 / 5.0 - 0.5) * (w - 0.3), y * (d / 2.0 + 0.18), 0.42 + h1 - 0.22), Vec3::new(0.20, 0.55, 0.26), q) } }
    }
    // corner posts, and a frame of dark timbers with braces
    for x in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] {
        b.boxr(if s.framed { Surface::Timber } else { Surface::PaleStone }, v(x * w / 2.0, y * d / 2.0, 0.42 + h1 / 2.0), Vec3::new(0.34, 0.34, h1), q);
        if two { b.boxr(Surface::Timber, v(x * uw / 2.0, y * ud / 2.0, 0.42 + h1 + h2 / 2.0), Vec3::new(0.28, 0.28, h2), q) }
    } }
    if s.framed {
        let (z0, z1, fw, fd) = if two { (0.42 + h1, top, uw, ud) } else { (0.42, top, w, d) };
        for y in [-1.0f32, 1.0] {
            for e in [-1.0f32, 1.0] {
                let (a, e2) = (v(e * fw * 0.48, y * (fd / 2.0 + 0.02), z0 + 0.2), v(e * fw * 0.30, y * (fd / 2.0 + 0.02), z1 - 0.1));
                b.boxr(Surface::Timber, (a + e2) / 2.0, Vec3::new(a.distance(e2), 0.09, 0.17), q * Quat::from_rotation_y(-((e2 - a).z).atan2(-e * fw * 0.18)));
                b.boxr(Surface::Timber, v(e * fw * 0.27, y * (fd / 2.0 + 0.02), (z0 + z1) / 2.0), Vec3::new(0.17, 0.09, z1 - z0), q);
            }
            b.boxr(Surface::Timber, v(0.0, y * (fd / 2.0 + 0.02), z1 - 0.12), Vec3::new(fw, 0.10, 0.20), q);
        }
    }
    // windows, each with shutters, and flowers under some
    let window = |b: &mut Builder, x: f32, z: f32, turn: f32, out: f32, wide: f32, box_: bool, kind: usize| {
        let t = q * Quat::from_rotation_z(turn);
        let p = |x: f32, y: f32, z: f32| c + t * Vec3::new(x, y, z);
        b.boxr(Surface::Frame, p(x, -out - 0.03, z), Vec3::new(wide + 0.24, 0.14, 1.36), t);
        b.boxr(Surface::LitGlass, p(x, -out - 0.06, z), Vec3::new(wide, 0.14, 1.12), t);
        b.boxr(Surface::Frame, p(x, -out - 0.10, z), Vec3::new(0.07, 0.12, 1.12), t);
        b.boxr(Surface::Frame, p(x, -out - 0.10, z + 0.1), Vec3::new(wide, 0.12, 0.06), t);
        for e in [-1.0f32, 1.0] {
            b.boxr(if kind % 2 == 0 { Surface::Shutter } else { Surface::Slate }, p(x + e * (wide * 0.5 + 0.36), -out - 0.08, z), Vec3::new(0.46, 0.07, 1.26), t);
            b.boxr(Surface::Frame, p(x + e * (wide * 0.5 + 0.36), -out - 0.12, z), Vec3::new(0.40, 0.04, 0.08), t);
        }
        b.boxr(Surface::PaleStone, p(x, -out - 0.12, z - 0.74), Vec3::new(wide + 0.4, 0.34, 0.11), t);
        if box_ {
            b.boxr(Surface::Door, p(x, -out - 0.27, z - 0.62), Vec3::new(wide + 0.2, 0.30, 0.24), t);
            for i in 0..5 { let u = (i as f32 / 4.0 - 0.5) * wide; lump(b.mesh(Surface::Leaf), p(x + u, -out - 0.29, z - 0.47), Vec3::splat(0.15), t, 5, |_| 1.0); blossom(b, p(x + u + 0.05, -out - 0.37, z - 0.38), 0.085, kind + i % 2) }
        }
    };
    let door = (j(5) - 0.5) * w * 0.36;
    let kind = (j(6) * 4.0) as usize;
    let front = d / 2.0;
    for x in [-w * 0.32, w * 0.32] { if (x - door).abs() > 1.55 { window(b, x, 1.95, 0.0, front, 0.95, true, kind) } }
    for (turn, out, wide) in [(FRAC_PI_2, w / 2.0, d), (-FRAC_PI_2, w / 2.0, d), (PI, front, w)] {
        for x in [-wide * 0.22, wide * 0.24] { window(b, x, 1.95, turn, out, 0.85, j((turn * 10.0 + x) as i32) > 0.55, kind + 1) }
        if two { window(b, 0.0, 0.42 + h1 + h2 * 0.52, turn, out + over, 0.95, true, kind) }
    }
    // the door: a stone step, a lamp, a hood or a porch over it
    b.boxr(Surface::Frame, v(door, -front - 0.04, 1.52), Vec3::new(1.36, 0.16, 2.3), q);
    b.boxr(Surface::Door, v(door, -front - 0.08, 1.45), Vec3::new(1.06, 0.16, 2.08), q);
    for z in [0.85f32, 2.05] { b.boxr(Surface::Iron, v(door - 0.18, -front - 0.17, z), Vec3::new(0.66, 0.03, 0.07), q) }
    lump(b.mesh(Surface::Gold), v(door + 0.38, -front - 0.2, 1.42), Vec3::splat(0.05), Quat::IDENTITY, 5, |_| 1.0);
    for i in 0..2 { b.boxr(Surface::PaleStone, v(door, -front - 0.35 - 0.33 * i as f32, 0.27 - 0.17 * i as f32), Vec3::new(1.7 + 0.3 * i as f32, 0.45, 0.2), q) }
    glow(b, v(door + 0.95, -front - 0.26, 2.15), Vec3::new(0.12, 0.12, 0.17));
    b.boxr(Surface::Iron, v(door + 0.95, -front - 0.14, 2.36), Vec3::new(0.05, 0.3, 0.05), q);
    match (j(7) * 3.0) as i32 {
        0 => {
            // a little tiled hood on brackets
            for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(door + e * 0.8, -front - 0.4, 2.62), Vec3::new(0.12, 1.0, 0.12), q * Quat::from_rotation_x(0.5)) }
            b.boxr(s.roof, v(door, -front - 0.55, 2.98), Vec3::new(2.1, 1.35, 0.11), q * Quat::from_rotation_x(0.42));
        }
        1 => {
            // a striped awning
            b.boxr(Surface::Awning, v(door, -front - 0.85, 2.86), Vec3::new(2.8, 1.9, 0.05), q * Quat::from_rotation_x(0.30));
            for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(door + e * 1.3, -front - 1.65, 1.25), Vec3::new(0.09, 0.09, 2.7), q) }
        }
        _ => {
            // an arch of roses
            let line: Vec<Vec3> = (0..=14).map(|i| { let a = PI * i as f32 / 14.0; v(door - a.cos() * 1.05, -front - 1.05, if i < 3 || i > 11 { 0.8 * (i.min(14 - i)) as f32 } else { 1.9 + a.sin() * 0.95 }) }).collect();
            tube(b.mesh(Surface::Timber), &line, |_| 0.05, 5);
            for (i, p) in line.iter().enumerate() { lump(b.mesh(Surface::Leaf), *p, Vec3::splat(0.24), Quat::from_rotation_z(i as f32), 5, |_| 1.0); blossom(b, *p + q * Vec3::new(0.08, -0.19, 0.06), 0.10, kind) }
        }
    }
    if two && j(8) > 0.35 {
        // a balcony over the door
        let (y, z) = (-front - over, 0.42 + h1 + 0.12);
        b.boxr(Surface::Door, v(0.0, y - 0.62, z), Vec3::new(w * 0.62, 1.25, 0.12), q);
        for i in 0..=8 { let x = (i as f32 / 8.0 - 0.5) * w * 0.60; b.boxr(Surface::Frame, v(x, y - 1.2, z + 0.48), Vec3::new(0.07, 0.07, 0.9), q) }
        for z2 in [0.12f32, 0.94] { b.boxr(Surface::Frame, v(0.0, y - 1.2, z + z2), Vec3::new(w * 0.62, 0.10, 0.09), q) }
        for e in [-1.0f32, 1.0] { b.boxr(Surface::Frame, v(e * w * 0.30, y - 0.6, z + 0.94), Vec3::new(0.09, 1.2, 0.09), q); b.boxr(Surface::Timber, v(e * w * 0.27, y - 0.45, z - 0.5), Vec3::new(0.12, 1.2, 0.12), q * Quat::from_rotation_x(0.8)) }
        b.boxr(Surface::Door, v(0.0, y - 0.05, z + 1.08), Vec3::new(1.0, 0.12, 2.0), q);
        for i in 0..5 { blossom(b, v((i as f32 / 4.0 - 0.5) * w * 0.5, y - 1.28, z + 1.02), 0.12, kind + 1) }
    } else if two {
        for x in [-w * 0.26, w * 0.26] { window(b, x, 0.42 + h1 + h2 * 0.52, 0.0, front + over, 0.95, true, kind) }
    }
    // the roof
    let rise = 1.9 + 0.32 * w * (0.6 + 0.5 * j(9));
    let hipped = j(10) < 0.4;
    if hipped {
        hip_roof(b, c, 0.0, 0.0, 0.0, 0.0, 0.0, s.roof);
        let mut r = Builder::new();
        hip_roof(&mut r, Vec3::ZERO, uw, ud, top, rise * 0.8, 0.65, s.roof);
        put(b, r, at);
        lathe(b.mesh(Surface::Gold), Mat4::from_translation(v(0.0, 0.0, top + rise * 0.8)), &[(0.12, -0.2), (0.16, 0.1), (0.05, 0.3), (0.09, 0.45), (0.001, 0.8)], 8, false);
    } else {
        let mut r = Builder::new();
        gable_roof(&mut r, Vec3::ZERO, uw, ud, top, rise, 0.6, s.roof, s.wall);
        put(b, r, at);
    }
    if !hipped && j(11) > 0.4 {
        // a dormer
        let e = if j(12) > 0.5 { 1.0 } else { -1.0 };
        let mut r = Builder::new();
        let m = Vec3::new(0.0, e * ud * 0.27, top + rise * 0.30);
        r.boxa(s.wall, m + Vec3::new(-0.8, -0.8, -0.5), m + Vec3::new(0.8, 0.8, 1.15));
        r.boxa(Surface::LitGlass, m + Vec3::new(-0.45, -0.84, 0.05), m + Vec3::new(0.45, 0.84, 0.90));
        gable_roof(&mut r, m, 1.6, 1.6, 1.15, 0.8, 0.25, s.roof, s.wall);
        put(b, r, at);
    }
    // a chimney, its pots
    let (cx, cy) = ((j(13) - 0.5) * uw * 0.5, ud * if j(14) > 0.5 { 0.30 } else { -0.28 });
    b.boxr(Surface::Brick, v(cx, cy, top + rise * 0.55), Vec3::new(0.95, 0.75, rise + 1.5), q);
    b.boxr(Surface::Stone, v(cx, cy, top + rise * 1.05 + 0.72), Vec3::new(1.15, 0.95, 0.18), q);
    for e in [-0.22f32, 0.22] { b.cyl(Surface::Terracotta, v(cx + e, cy, top + rise * 1.05 + 0.75), 0.14, 0.42, 8, true) }
    // something against the wall: wood, barrels, pots, a creeper
    let side = if j(15) > 0.5 { 1.0f32 } else { -1.0 };
    if j(16) > 0.35 { creeper(b, v(side * (w / 2.0), d * 0.1, 0.3), q * Vec3::Y, q * Vec3::X * side, d * 0.7, h1 + 0.4, k as i32) }
    if j(17) > 0.5 { for i in 0..some(18) { let (r, n) = (i / 6, i % 6); b.boxr(Surface::Timber, v(-side * (w / 2.0 + 0.4), -d * 0.3 + n as f32 * 0.24 + 0.12 * (r % 2) as f32, 0.14 + r as f32 * 0.22), Vec3::new(0.75, 0.21, 0.21), q * Quat::from_rotation_x(n as f32)) } }
    else { barrel(b, v(-side * (w / 2.0 + 0.6), -d * 0.32, 0.0)); crate_box(b, v(-side * (w / 2.0 + 0.6), -d * 0.32 + 1.0, 0.33), 0.66, j(18)) }
    for e in [-1.0f32, 1.0] {
        let x = door + e * 1.15;
        lathe(b.mesh(Surface::Terracotta), Mat4::from_translation(v(x, -front - 0.75, 0.0)), &[(0.20, -0.1), (0.24, 0.05), (0.32, 0.45), (0.36, 0.5), (0.30, 0.5), (0.001, 0.44)], 10, false);
        lump(b.mesh(Surface::Leaf), v(x, -front - 0.75, 0.68), Vec3::new(0.30, 0.30, 0.28), q, 6, |_| 1.0);
        for i in 0..4 { let a = i as f32 * 1.6; blossom(b, v(x + a.cos() * 0.2, -front - 0.75 + a.sin() * 0.2, 0.86), 0.085, kind + 2) }
    }
}

/// Puts what's been built about the middle where it goes.
pub fn put(b: &mut Builder, r: Builder, at: Mat4) {
    let (k, q, c) = at.to_scale_rotation_translation();
    for (s, m) in &r.finish().parts {
        let to = b.mesh(*s);
        let base = to.vertices.len() as u32;
        to.vertices.extend(m.vertices.iter().map(|v| hearth_render::Vertex { pos: (c + q * (k * Vec3::from(v.pos))).into(), normal: (q * Vec3::from(v.normal)).into(), uv: [v.uv[0] * k.x, v.uv[1] * k.x] }));
        to.indices.extend(m.indices.iter().map(|i| base + i));
    }
}

/// A market stall: a frame, a striped or plain cloth, a counter, and one of six kinds of goods.
pub fn stall(b: &mut Builder, at: Mat4, goods: usize, cloth: Surface) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    for (x, y, h) in [(-1.5f32, -1.0f32, 2.2f32), (1.5, -1.0, 2.2), (-1.5, 0.9, 2.8), (1.5, 0.9, 2.8)] { b.boxr(Surface::Timber, v(x, y, h / 2.0 - 0.1), Vec3::new(0.11, 0.11, h + 0.2), q) }
    // the cloth, scalloped along its front
    sheet(b.mesh(cloth), 6, 13, true, |i, j| { let (t, u) = (i as f32 / 5.0, j as f32 / 6.0 - 1.0); v(u * 1.85, 1.15 - 2.6 * t, 2.95 - 0.72 * t - 0.10 * (u * PI * 1.5).cos().abs() * t) });
    sheet(b.mesh(cloth), 2, 25, true, |i, j| { let u = j as f32 / 12.0 - 1.0; v(u * 1.85, -1.45, 2.23 - i as f32 * (0.18 + 0.20 * (u * PI * 4.0).sin().abs())) });
    b.boxr(Surface::Door, v(0.0, -0.55, 0.90), Vec3::new(3.1, 1.05, 0.08), q);
    for i in 0..7 { b.boxr(Surface::Door, v(-1.32 + i as f32 * 0.44, -1.03, 0.44), Vec3::new(0.41, 0.06, 0.86), q) }
    match goods % 6 {
        // fruit, heaped in baskets
        0 => for i in 0..5 {
            let m = v(-1.2 + i as f32 * 0.6, -0.55, 0.94);
            lathe(b.mesh(Surface::Thatch), Mat4::from_translation(m), &[(0.20, 0.0), (0.27, 0.16), (0.28, 0.18), (0.24, 0.18), (0.001, 0.12)], 10, false);
            for j in 0..some(12) { let (a, r) = (j as f32 * 2.4, 0.19 * (j as f32 / 12.0).sqrt()); lump(b.mesh([Surface::Terracotta, Surface::Gold, Surface::Leaf, Surface::Terracotta, Surface::Gold][i as usize]), m + Vec3::new(a.cos() * r, a.sin() * r, 0.28 - r * 0.45), Vec3::splat(0.075), Quat::IDENTITY, 5, |_| 1.0) }
        },
        // fish on wet leaves
        1 => for i in 0..some(9) { let (x, y) = (-1.25 + (i % 5) as f32 * 0.6, -0.80 + (i / 5) as f32 * 0.45); b.boxr(Surface::Leaf, v(x, y, 0.95), Vec3::new(0.5, 0.34, 0.03), q); let t = q * Quat::from_rotation_z(0.2 * i as f32); lump(b.mesh(Surface::Frame), v(x, y, 1.0), Vec3::new(0.21, 0.07, 0.05), t, 7, |_| 1.0); b.boxr(Surface::Frame, v(x, y, 1.0) + t * Vec3::X * 0.22, Vec3::new(0.09, 0.03, 0.14), t) },
        // bolts of cloth
        2 => for i in 0..some(10) { let (x, z) = (-1.2 + (i % 5) as f32 * 0.6, 1.05 + (i / 5) as f32 * 0.20); b.boxr([Surface::Snow, Surface::Terracotta, Surface::Shutter, Surface::Gold, Surface::Frame][(i as usize + i as usize / 5) % 5], v(x, -0.55, z), Vec3::new(0.54, 0.84, 0.18), q) },
        // pots and jars
        3 => for i in 0..some(12) { let (x, y) = (-1.3 + (i % 6) as f32 * 0.52, -0.80 + (i / 6) as f32 * 0.5); let r = 0.11 + 0.07 * hash(i, 1, 1960); lathe(b.mesh([Surface::Terracotta, Surface::Snow, Surface::Plaster][i as usize % 3]), Mat4::from_translation(v(x, y, 0.94)), &[(r * 0.6, 0.0), (r, r), (r * 0.9, r * 1.9), (r * 0.45, r * 2.5), (r * 0.62, r * 2.9)], 10, true) },
        // bread and cheese
        4 => for i in 0..some(11) { let (x, y) = (-1.3 + (i % 6) as f32 * 0.52, -0.80 + (i / 6) as f32 * 0.5); if i % 3 == 0 { b.cyl(Surface::Gold, v(x, y, 0.94), 0.19, 0.15, 14, true) } else { lump(b.mesh(Surface::Thatch), v(x, y, 1.02), Vec3::new(0.24, 0.13, 0.11), q * Quat::from_rotation_z(i as f32), 7, |_| 1.0) } },
        // feathers and charms, hung up
        _ => { for i in 0..9 { let x = -1.35 + i as f32 * 0.34; rope(b, &[v(x, -0.9, 2.2), v(x, -0.9, 1.9)], 0.012); plume(b, [Surface::Frame, Surface::Gold, Surface::Snow][i as usize % 3], v(x, -0.9, 1.9), -Vec3::Z, q * Vec3::X, 0.5, 0.09, 0.0) } for i in 0..6 { glow(b, v(-1.2 + i as f32 * 0.48, -0.55, 1.06), Vec3::new(0.09, 0.09, 0.12)) } }
    }
    crate_box(b, v(-0.9, 0.55, 0.35), 0.7, 0.2);
    barrel(b, v(0.8, 0.5, 0.0));
}

/// A handcart with something in it.
pub fn cart(b: &mut Builder, c: Vec3, turn: f32, what: usize) {
    let q = Quat::from_rotation_z(turn);
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    b.boxr(Surface::Door, v(0.0, 0.0, 0.72), Vec3::new(1.9, 1.1, 0.08), q);
    for s in [-1.0f32, 1.0] {
        b.boxr(Surface::Door, v(0.0, s * 0.55, 0.95), Vec3::new(1.9, 0.06, 0.42), q);
        b.boxr(Surface::Timber, v(1.5, s * 0.42, 0.80), Vec3::new(1.4, 0.07, 0.07), q * Quat::from_rotation_y(-0.12));
        let hub = Mat4::from_rotation_translation(q * Quat::from_rotation_x(FRAC_PI_2), v(-0.1, s * 0.70, 0.52));
        lathe(b.mesh(Surface::Timber), hub, &[(0.52, -0.05), (0.52, 0.05), (0.44, 0.05), (0.44, -0.05), (0.52, -0.05)], 20, true);
        lathe(b.mesh(Surface::Iron), hub, &[(0.10, -0.08), (0.10, 0.08), (0.001, 0.09)], 8, true);
        for i in 0..4 { b.boxr(Surface::Timber, v(-0.1, s * 0.70, 0.52), Vec3::new(0.90, 0.05, 0.05), q * Quat::from_rotation_y(i as f32 * PI / 4.0)) }
    }
    b.boxr(Surface::Door, v(-0.95, 0.0, 0.95), Vec3::new(0.06, 1.1, 0.42), q);
    for i in 0..some(16) {
        let p = v(-0.75 + 0.36 * (i % 5) as f32, -0.33 + 0.33 * ((i / 5) % 3) as f32, 0.90 + 0.16 * (i / 9) as f32);
        match what % 4 { 0 => blossom(b, p + Vec3::Z * 0.15, 0.17, i as usize), 1 => lump(b.mesh(Surface::Iron), p, Vec3::splat(0.2), Quat::from_rotation_z(i as f32), 5, |_| 1.0), 2 => lump(b.mesh(Surface::Terracotta), p, Vec3::splat(0.15), Quat::IDENTITY, 6, |_| 1.0), _ => b.boxr(Surface::Thatch, p, Vec3::new(0.42, 0.32, 0.26), q) }
    }
}

pub fn well(b: &mut Builder, c: Vec3, roof: Surface) {
    let at = Mat4::from_translation(c);
    lathe(b.mesh(Surface::Stone), at, &[(1.35, -0.4), (1.35, 0.75), (1.45, 0.80), (1.45, 0.95), (1.05, 0.95), (1.0, 0.3)], 18, false);
    lathe(b.mesh(Surface::Glass), at, &[(1.02, 0.45), (0.001, 0.46)], 18, false);
    for s in [-1.0f32, 1.0] { b.boxa(Surface::Timber, c + Vec3::new(s * 1.25 - 0.11, -0.11, 0.8), c + Vec3::new(s * 1.25 + 0.11, 0.11, 3.0)) }
    b.boxa(Surface::Timber, c + Vec3::new(-1.5, -0.09, 2.2), c + Vec3::new(1.5, 0.09, 2.38));
    tube(b.mesh(Surface::Thatch), &[c + Vec3::new(-0.45, 0.0, 2.29), c + Vec3::new(0.45, 0.0, 2.29)], |_| 0.19, 10);
    rope(b, &[c + Vec3::new(0.1, -0.16, 2.2), c + Vec3::new(0.1, -0.16, 1.35)], 0.025);
    lathe(b.mesh(Surface::Door), Mat4::from_translation(c + Vec3::new(0.1, -0.16, 1.0)), &[(0.15, 0.0), (0.19, 0.32), (0.16, 0.32), (0.001, 0.05)], 10, false);
    gable_roof(b, c, 2.6, 1.7, 2.9, 1.0, 0.4, roof, Surface::Door);
}

/// A great bird of stone on a plinth, wings half open.
pub fn guardian(b: &mut Builder, c: Vec3, turn: f32, big: f32) {
    let q = Quat::from_rotation_z(turn);
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z) * big;
    b.boxr(Surface::Stone, v(0.0, 0.0, 0.1), Vec3::new(1.9, 1.9, 0.8) * big, q);
    b.boxr(Surface::PaleStone, v(0.0, 0.0, 1.05), Vec3::new(1.45, 1.45, 1.3) * big, q);
    b.boxr(Surface::Gold, v(0.0, -0.74, 1.05), Vec3::new(0.8, 0.05, 0.55) * big, q);
    b.boxr(Surface::PaleStone, v(0.0, 0.0, 1.76), Vec3::new(1.75, 1.75, 0.2) * big, q);
    let s = Surface::Stone;
    lump(b.mesh(s), v(0.0, 0.05, 2.75), Vec3::new(0.50, 0.55, 0.92) * big, q * Quat::from_rotation_x(-0.25), 14, |d| 1.0 + 0.04 * (d.z * 22.0).sin());
    lump(b.mesh(s), v(0.0, -0.22, 3.72), Vec3::new(0.33, 0.38, 0.36) * big, q, 12, |_| 1.0);
    for e in [-1.0f32, 1.0] { lump(b.mesh(s), v(e * 0.17, -0.42, 3.85), Vec3::new(0.17, 0.16, 0.07) * big, q * Quat::from_rotation_y(e * 0.4), 7, |_| 1.0); lump(b.mesh(Surface::Gold), v(e * 0.20, -0.52, 3.76), Vec3::splat(0.055) * big, q, 5, |_| 1.0) }
    tube(b.mesh(Surface::Gold), &[v(0.0, -0.50, 3.72), v(0.0, -0.76, 3.68), v(0.0, -0.84, 3.48)], |t| big * (0.13 - 0.12 * t), 8);
    for e in [-1.0f32, 1.0] {
        wing(b, s, v(e * 0.35, 0.12, 2.95), q * Vec3::X * e, q * -Vec3::Y, big * 1.75);
        b.boxr(Surface::Gold, v(e * 0.24, -0.35, 1.92), Vec3::new(0.16, 0.42, 0.14) * big, q);
    }
}

/// A row of round arches on slim pillars under a tiled roof, along the way from `a` to `c`; open on both sides.
fn arcade(b: &mut Builder, a: Vec3, c: Vec3, bays: i32) {
    let (way, long) = ((c - a).normalize(), a.distance(c));
    let side = Vec3::new(-way.y, way.x, 0.0);
    let q = Quat::from_rotation_z(way.y.atan2(way.x));
    let bay = long / bays as f32;
    let r = bay * 0.5 - 0.28;
    for s in [-1.4f32, 1.4] {
        for i in 0..=bays {
            let p = a + way * bay * i as f32 + side * s;
            lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(p), &[(0.48, -0.4), (0.48, 0.3), (0.30, 0.5), (0.25, 0.7), (0.22, 2.7), (0.34, 2.95), (0.46, 3.1), (0.46, 3.3)], 12, false);
        }
        for i in 0..bays {
            let m = a + way * bay * (i as f32 + 0.5) + side * s + Vec3::Z * 3.3;
            for k in 0..8 { let t = (k as f32 + 0.5) / 8.0 * PI; b.boxr(Surface::PaleStone, m + way * t.cos() * (r + 0.18) + Vec3::Z * t.sin() * (r + 0.18), Vec3::new((r + 0.2) * PI / 8.0 + 0.06, 0.5, 0.36), q * Quat::from_rotation_y(FRAC_PI_2 - t)) }
            // (the wall over the arch, in strips)
            for k in 0..8 { let x = (k as f32 + 0.5) / 8.0 * 2.0 - 1.0; let z = r * (1.0 - x * x).max(0.0).sqrt() + 0.22; let h = r + 0.75; b.boxr(Surface::PaleStone, m + way * x * bay / 2.0 + Vec3::Z * (z + h) / 2.0, Vec3::new(bay / 8.0 + 0.02, 0.42, (h - z).max(0.1)), q) }
            lump(b.mesh(Surface::Gold), m + Vec3::Z * (r + 0.42), Vec3::new(0.17, 0.30, 0.17), q, 6, |_| 1.0);
            glow(b, m - side * s + Vec3::Z * (r - 0.5), Vec3::new(0.16, 0.16, 0.22));
            rope(b, &[m - side * s + Vec3::Z * (r - 0.3), m - side * s + Vec3::Z * (r + 0.75)], 0.02);
        }
    }
    let m = (a + c) / 2.0;
    b.boxr(Surface::Timber, m + Vec3::Z * (3.3 + r + 0.78), Vec3::new(long + 0.4, 3.3, 0.14), q);
    let mut roof = Builder::new();
    hip_roof(&mut roof, Vec3::ZERO, long + 0.4, 3.3, 3.3 + r + 0.85, 1.3, 0.35, Surface::Slate);
    put(b, roof, Mat4::from_rotation_translation(q, m));
    for i in 0..(long / 1.3) as i32 { slab(b, a + way * (0.65 + i as f32 * 1.3) + side * 0.5 * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.8, i * 3, Surface::PaleStone) }
}

/// What's added to the castle: carving, statues, arcades, gardens, and the hall's furniture.
fn castle(b: &mut Builder, small: &mut Builder) {
    let z = PEAKS[CROWN].high;
    let v = |x: f32, y: f32, h: f32| Vec3::new(x, y, z + h);
    let (x0, y0, y1, tall) = (13.0f32, 8.0f32, 40.0f32, 19.0f32);
    // buttresses up the hall, a carved band, and merlons along every wall top
    for s in [-1.0f32, 1.0] {
        for (x, w) in [(5.4f32, 0.9f32), (11.0, 0.9)] {
            b.boxa(Surface::PaleStone, v(s * x - w / 2.0, y0 - 0.75, 0.0), v(s * x + w / 2.0, y0 + 0.2, 13.0));
            b.boxa(Surface::PaleStone, v(s * x - w / 2.0 - 0.2, y0 - 1.0, 0.0), v(s * x + w / 2.0 + 0.2, y0, 2.0));
            b.boxa(Surface::Gold, v(s * x - w / 2.0 - 0.05, y0 - 0.8, 12.6), v(s * x + w / 2.0 + 0.05, y0, 12.85));
            b.cone(Surface::PaleStone, v(s * x, y0 - 0.3, 13.0), 0.72, 2.6, 4);
            plume(b, Surface::Gold, v(s * x, y0 - 0.3, 15.3), Vec3::Z, Vec3::X, 1.0, 0.18, 0.0);
        }
        for k in 0..5 { let y = 17.0 + k as f32 * 4.0; b.boxa(Surface::PaleStone, v(s * 32.0 - 0.5, y - 0.45, 0.0), v(s * 32.0 + 0.5, y + 0.45, 9.0)) }
        for k in 0..9 {
            let x = s * (15.2 + k as f32 * 2.0);
            b.boxa(Surface::PaleStone, v(x - 0.6, 15.5, 11.3), v(x + 0.6, 16.1, 12.4));
            b.boxa(Surface::PaleStone, v(x - 0.6, 34.9, 11.3), v(x + 0.6, 35.5, 12.4));
        }
        for k in 0..16 { let y = y0 + 0.4 + k as f32 * 2.05; b.boxa(Surface::PaleStone, v(s * (x0 + 0.6) - 0.3, y - 0.6, tall + 0.7), v(s * (x0 + 0.6) + 0.3, y + 0.6, tall + 1.9)) }
    }
    for k in 0..13 { let x = -12.6 + k as f32 * 2.1; for y in [y0 - 0.6, y1 + 0.6] { b.boxa(Surface::PaleStone, v(x - 0.6, y - 0.3, tall + 0.7), v(x + 0.6, y + 0.3, tall + 1.9)) } }
    for k in 0..26 { let x = -12.5 + k as f32; lump(small.mesh(Surface::Gold), v(x, y0 - 0.1, 17.9), Vec3::new(0.24, 0.16, 0.24), Quat::IDENTITY, 6, |_| 1.0) }
    b.boxa(Surface::PaleStone, v(-x0 - 0.15, y0 - 0.22, 17.4), v(x0 + 0.15, y0, 17.62));
    // balconies: over the side halls' windows, and round the great tower
    let m = v(0.0, 27.0, 0.0);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(m), &[(6.9, 36.2), (8.3, 36.9), (8.5, 37.1), (8.5, 37.4), (6.8, 37.4)], 36, false);
    for k in 0..36 { let a = k as f32 / 36.0 * TAU; lathe(small.mesh(Surface::PaleStone), Mat4::from_translation(m + Vec3::new(a.cos() * 8.25, a.sin() * 8.25, 0.0)), &[(0.11, 37.4), (0.17, 37.7), (0.09, 38.1), (0.14, 38.3)], 6, false) }
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(m), &[(8.05, 38.3), (8.45, 38.3), (8.45, 38.5), (8.05, 38.5)], 36, true);
    // stone birds: two by the steps, four along the way in, and small ones at the hall's corners
    guardian(b, v(-8.6, 3.2, 0.0), 0.0, 1.35);
    guardian(b, v(8.6, 3.2, 0.0), 0.0, 1.35);
    for (x, y, t) in [(-5.6f32, -33.0f32, FRAC_PI_2), (5.6, -33.0, -FRAC_PI_2), (-5.6, -44.0, FRAC_PI_2), (5.6, -44.0, -FRAC_PI_2)] { guardian(b, v(x * 1.25, y, 0.0), t, 0.85) }
    for s in [-1.0f32, 1.0] { guardian(b, v(s * 23.0, 25.5, 14.6), 0.0, 0.9) }
    // arcades either side of the court, and the garden behind each
    for s in [-1.0f32, 1.0] {
        arcade(b, v(s * 26.0, -29.0, 0.0), v(s * 35.0, 7.0, 0.0), 9);
        for (i, (x, y, x2, y2)) in [(12.5f32, -8.0f32, 19.5f32, 0.5f32), (11.0, -26.0, 19.0, -21.0), (21.5, -17.0, 24.5, -6.0)].into_iter().enumerate() { bed(small, v(s * x, y, 0.0), v(s * x2, y2, 0.0), 1.7, 7 + i as i32) }
        for (i, (x, y)) in [(41.0f32, -14.0f32), (45.0, -2.0), (43.0, 10.0), (41.0, 24.0), (36.0, 43.0), (22.0, 47.0)].into_iter().enumerate() {
            // clipped trees: balls and spirals
            let c = v(s * x, y, 0.0);
            b.boxa(Surface::PaleStone, c + Vec3::new(-0.7, -0.7, -0.2), c + Vec3::new(0.7, 0.7, 0.75));
            b.cyl(Surface::Timber, c, 0.12, 2.0, 7, true);
            if i % 2 == 0 { for (h, r) in [(1.9f32, 0.95f32), (3.2, 0.68), (4.1, 0.42)] { lump(b.mesh(Surface::Leaf), c + Vec3::Z * h, Vec3::splat(r), Quat::IDENTITY, 9, |d| 0.94 + 0.10 * fbm(Vec2::new(d.x * 6.0 + d.z * 3.0, d.y * 6.0), 1970)) } }
            else { tube(b.mesh(Surface::Leaf), &(0..=30).map(|i| { let t = i as f32 / 30.0; c + Vec3::new((t * 15.0).cos() * 0.62 * (1.0 - t * 0.85), (t * 15.0).sin() * 0.62 * (1.0 - t * 0.85), 1.0 + 3.5 * t) }).collect::<Vec<_>>(), |t| 0.42 - 0.28 * t, 7) }
        }
        bed(small, v(s * 38.5, -20.0, 0.0), v(s * 47.0, 8.0, 0.0), 2.0, 13);
        bed(small, v(s * 37.5, 20.0, 0.0), v(s * 36.5, 36.0, 0.0), 1.6, 14);
        for (x, y, t) in [(9.0f32, -10.5f32, 0.9f32), (9.6, -23.0, 2.2), (22.0, -1.5, -0.4), (40.0, 2.0, FRAC_PI_2)] { seat(small, v(s * x, y, 0.0), if s > 0.0 { PI + t } else { PI - t }) }
        for (x, y) in [(5.4f32, -8.6f32), (5.4, -25.6), (12.5, -17.0), (23.8, 9.5)] { lamp(b, v(s * x, y, 0.0), 3.2) }
        creeper(small, v(s * 23.0, 15.95, 0.3), Vec3::X, -Vec3::Y, 15.0, 5.5, 21 + s as i32);
        creeper(small, v(s * 32.55, 26.0, 0.3), Vec3::Y, Vec3::X * s, 15.0, 7.0, 25 + s as i32);
        // two small towers on the way in, a chain of pennants between them and the hall
        tower(b, v(s * 14.0, -47.5, 0.0), 2.4, 8.0, 5.0);
        bunting(small, v(s * 14.0, -45.2, 9.0), v(s * 14.4, 5.7, 17.0), &[Surface::Snow, Surface::Gold, Surface::Frame]);
        for i in 0..5 { hanging(small, v(s * (16.4 + i as f32 * 3.4), 15.85, 10.2), -Vec3::Y, 0.95, 3.2) }
    }
    // the way in, paved from the belt to the steps, star-shaped round the fountain
    for k in 0..32 {
        let a = k as f32 / 32.0 * TAU;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let c = v(0.0, -17.0, 0.02);
        let (s, r) = (Vec3::new(-d.y, d.x, 0.0), if k % 4 == 0 { 12.4 } else if k % 2 == 0 { 11.4 } else { 10.6 });
        b.tri(if k % 4 == 0 { Surface::Slate } else { Surface::PaleStone }, c + d * r + Vec3::Z * 0.03, c + d * 9.6 + s * 0.62 + Vec3::Z * 0.03, c + d * 9.6 - s * 0.62 + Vec3::Z * 0.03, Vec3::Z);
    }
    for i in 0..66 {
        for x in -2..=2 {
            let y = -55.0 + i as f32 * 0.88;
            if (-24.2..-10.0).contains(&y) || y > 3.0 { continue }
            slab(small, v(x as f32 * 1.02 + 0.45 * (i % 2) as f32 - 0.2, y, 0.0), 0.56, i * 7 + x + 9, if (i + x) % 3 == 0 { Surface::Stone } else { Surface::Rock });
        }
    }
    // in the hall: lamps on wheels, long tables, a mosaic, arms on the walls, and two candle trees by the throne
    for k in 0..3 {
        let c = v(0.0, y0 + 7.0 + k as f32 * 7.5, FLOOR + 8.2);
        lathe(b.mesh(Surface::Gold), Mat4::from_translation(c), &[(1.9, -0.08), (2.0, 0.0), (1.9, 0.08), (1.8, 0.0), (1.9, -0.08)], 24, true);
        for i in 0..3 { let a = i as f32 / 3.0 * PI; b.boxr(Surface::Gold, c, Vec3::new(3.8, 0.10, 0.10), Quat::from_rotation_z(a)) }
        rope(b, &[c, c + Vec3::Z * 4.0], 0.05);
        for i in 0..8 { let a = i as f32 / 8.0 * TAU; glow(b, c + Vec3::new(a.cos() * 1.9, a.sin() * 1.9, 0.30), Vec3::new(0.12, 0.12, 0.19)) }
    }
    for s in [-1.0f32, 1.0] {
        let c = v(s * 9.9, 20.0, FLOOR);
        b.boxa(Surface::Door, c + Vec3::new(-0.75, -6.5, 0.86), c + Vec3::new(0.75, 6.5, 0.98));
        for y in [-5.6f32, 0.0, 5.6] { b.boxa(Surface::Timber, c + Vec3::new(-0.6, y - 0.12, 0.0), c + Vec3::new(0.6, y + 0.12, 0.86)) }
        for e in [-1.0f32, 1.0] { b.boxa(Surface::Door, c + Vec3::new(e * 1.25 - 0.22, -6.2, 0.42), c + Vec3::new(e * 1.25 + 0.22, 6.2, 0.5)); for y in [-5.4f32, 5.4] { b.boxa(Surface::Timber, c + Vec3::new(e * 1.25 - 0.15, y - 0.1, 0.0), c + Vec3::new(e * 1.25 + 0.15, y + 0.1, 0.42)) } }
        b.boxa(Surface::Snow, c + Vec3::new(-0.35, -6.6, 0.98), c + Vec3::new(0.35, 6.6, 1.0));
        for i in 0..some(14) {
            let p = c + Vec3::new(if i % 2 == 0 { -0.5 } else { 0.5 }, -6.0 + i as f32 * 12.0 / some(14) as f32, 0.98);
            b.cyl(Surface::Gold, p, 0.17, 0.03, 12, true);
            lathe(b.mesh(Surface::Gold), Mat4::from_translation(p + Vec3::new(0.0, 0.32, 0.0)), &[(0.07, 0.0), (0.02, 0.04), (0.02, 0.10), (0.07, 0.16), (0.075, 0.24)], 8, true);
            if i % 3 == 0 { for j in 0..5 { lump(b.mesh(Surface::Terracotta), p + Vec3::new(0.06 * (j as f32 - 2.0), 0.05 * (j % 2) as f32, 0.09), Vec3::splat(0.07), Quat::IDENTITY, 5, |_| 1.0) } }
        }
        let c = v(s * 4.4, y1 - 8.2, FLOOR);
        lathe(b.mesh(Surface::Gold), Mat4::from_translation(c), &[(0.45, 0.0), (0.40, 0.08), (0.10, 0.25), (0.07, 1.9)], 10, false);
        for i in 0..5 { let a = (i as f32 / 4.0 - 0.5) * 2.2; let p = c + Vec3::new(a.sin() * 0.7, 0.0, 1.6 + a.cos() * 0.75); tube(b.mesh(Surface::Gold), &[c + Vec3::Z * 1.4, c + Vec3::new(a.sin() * 0.72, 0.0, 1.45 + a.cos() * 0.3), p], |_| 0.03, 5); glow(b, p + Vec3::Z * 0.15, Vec3::new(0.08, 0.08, 0.15)) }
        for k in 0..4 {
            // shields and crossed spears between the windows
            let c = v(s * (x0 - 1.25), y0 + 4.5 + k as f32 * 5.6, FLOOR + 8.6);
            let t = Quat::from_rotation_z(-s * FRAC_PI_2);
            plate(b, Surface::Snow, c, 0.7, t, 0.12);
            plate(b, Surface::Gold, c - Vec3::X * s * 0.1, 0.24, t, 0.1);
            for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c, Vec3::new(0.07, 0.07, 3.0), Quat::from_rotation_x(e * 0.6)); plume(b, Surface::Iron, c + Quat::from_rotation_x(e * 0.6) * Vec3::Z * 1.5, Quat::from_rotation_x(e * 0.6) * Vec3::Z, Vec3::Y, 0.45, 0.09, 0.0) }
        }
    }
    let c = v(0.0, 11.5, FLOOR + 0.075);
    for k in 0..16 { let a = k as f32 / 16.0 * TAU; let d = Vec3::new(a.cos(), a.sin(), 0.0); let s = Vec3::new(-d.y, d.x, 0.0); b.tri([Surface::Gold, Surface::Slate][k % 2], c + d * if k % 2 == 0 { 2.6 } else { 1.9 }, c + d * 0.4 + s * 0.42, c + d * 0.4 - s * 0.42, Vec3::Z) }
}

/// Everything small, on every peak.
pub fn detail(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    castle(&mut b, &mut small);
    let on = |k: usize, x: f32, y: f32| (PEAKS[k].at + Vec2::new(x, y)).extend(PEAKS[k].high);
    let face = |k: usize, x: f32, y: f32| { let d = -Vec2::new(x, y); Mat4::from_rotation_translation(Quat::from_rotation_z(d.y.atan2(d.x) + FRAC_PI_2), on(k, x, y)) };
    let red = Style { wall: Surface::Plaster, roof: Surface::Terracotta, framed: false };
    let beams = Style { framed: true, ..red };
    let blue = Style { roof: Surface::Shutter, ..red };
    let stone = Style { wall: Surface::Stone, roof: Surface::Terracotta, framed: true };
    // -- the human village: seven houses, a well, a rope swing, gardens
    for (i, (x, y, w, d, s)) in [(-19.5f32, -9.0f32, 7.0f32, 6.2f32, red), (-21.0, 5.5, 6.4, 6.6, beams), (-11.5, 19.5, 7.6, 6.0, red), (9.5, -20.0, 6.2, 5.8, beams), (20.5, -8.0, 6.6, 6.4, red), (-9.5, -22.0, 5.8, 5.6, stone)].into_iter().enumerate() { house(&mut b, face(0, x, y), w, d, 31 + i as u32 * 17, s) }
    flags(&mut small, land, PEAKS[0].at, 9.0, 1);
    path(&mut small, land, &[PEAKS[0].at - Vec2::Y * 29.0, PEAKS[0].at - Vec2::Y * 8.0], 2.6, 1);
    well(&mut b, on(0, -3.5, 1.5), Surface::Terracotta);
    let poles = [(8.5f32, 8.0f32), (-8.5, 9.0), (-10.0, -7.0), (9.0, -9.0)].map(|(x, y)| pole(&mut b, on(0, x, y), 5.2));
    for i in 0..4 { bunting(&mut small, poles[i], poles[(i + 1) % 4], &[Surface::Terracotta, Surface::Frame, Surface::Gold]) }
    for (i, (x, y, u, w)) in [(-14.0f32, -15.5f32, -9.0f32, -13.5f32), (13.5, 2.0, 17.0, 7.0), (-17.5, 12.0, -14.5, 14.5), (3.5, 15.0, 9.0, 14.0)].into_iter().enumerate() { bed(&mut small, on(0, x, y), on(0, u, w), 1.3, 30 + i as i32) }
    for (x, y, t) in [(6.0f32, 5.0f32, 2.4f32), (-7.0, -4.0, -1.0)] { seat(&mut small, on(0, x, y), t + PI) }
    cart(&mut b, on(0, 6.8, -12.0), 0.7, 0);
    stall(&mut b, face(0, 0.5, 11.5), 4, Surface::Awning);
    stall(&mut b, face(0, 12.0, -3.0), 0, Surface::Terracotta);
    for (k, (x, y)) in [(-6.0f32, 8.0f32), (6.0, -7.0), (11.0, 4.0), (-12.0, 0.0)].into_iter().enumerate() { lamp(&mut b, on(0, x, y), 2.7 + 0.1 * k as f32) }
    // -- the trading village: a ring of six stalls round a compass, shops with signs
    for (i, (x, y, w, d, s)) in [(-23.0f32, -8.0f32, 7.0f32, 6.4f32, beams), (22.5, -9.0, 7.2, 6.4, blue), (-14.0, -23.0, 6.4, 6.0, red), (14.5, -22.5, 6.6, 6.0, stone), (25.0, 5.0, 6.0, 5.6, beams)].into_iter().enumerate() {
        let at = face(1, x, y);
        house(&mut b, at, w, d, 211 + i as u32 * 13, s);
        let (_, q, c) = at.to_scale_rotation_translation();
        sign(&mut b, c + q * Vec3::new(w * 0.5 - 0.3, -d / 2.0 - 0.15, 2.95), q * -Vec3::Y, i as u32);
    }
    flags(&mut small, land, PEAKS[1].at - Vec2::Y * 3.0, 13.0, 2);
    path(&mut small, land, &[PEAKS[1].at - Vec2::Y * 33.0, PEAKS[1].at - Vec2::Y * 14.0], 3.0, 2);
    let cloths = [Surface::Awning, Surface::Snow, Surface::Terracotta, Surface::Shutter, Surface::Gold, Surface::Frame];
    for (i, a) in [3.55f32, 4.25, 5.17, 5.87, 2.86, 0.26].into_iter().enumerate() { let q = Vec2::from_angle(a) * 10.8; stall(&mut b, Mat4::from_rotation_translation(Quat::from_rotation_z(a - FRAC_PI_2), on(1, q.x, q.y - 3.0)), i, cloths[i]) }
    // (the compass, let into the ground)
    for k in 0..16 { let a = k as f32 / 16.0 * TAU; let (d, c) = (Vec3::new(a.cos(), a.sin(), 0.0), on(1, 0.0, -3.0) + Vec3::Z * 0.09); let s = Vec3::new(-d.y, d.x, 0.0); let r = [4.2f32, 1.8, 3.0, 1.8][k % 4]; small.tri([Surface::Gold, Surface::Stone, Surface::Shutter, Surface::Stone][k % 4], c + d * r, c + s * 0.5, c - s * 0.5, Vec3::Z) }
    let poles = [(13.0f32, 6.0f32), (-4.0, 9.5), (-14.5, -13.0), (13.0, -14.0)].map(|(x, y)| pole(&mut b, on(1, x, y), 6.0));
    for i in 0..4 { bunting(&mut small, poles[i], poles[(i + 1) % 4], &[Surface::Shutter, Surface::Frame, Surface::Terracotta, Surface::Gold]) }
    cart(&mut b, on(1, 17.0, 1.0), 2.0, 2);
    cart(&mut b, on(1, -18.0, 2.5), -0.6, 3);
    for (x, y) in [(-10.0f32, 9.0f32), (12.5, 11.8), (-7.0, 11.8), (7.0, -25.0)] { lamp(&mut b, on(1, x, y), 2.9) }
    // (a gun at the outpost, and its pile of shot)
    let c = on(1, 15.0, 15.0);
    b.boxa(Surface::Timber, c + Vec3::new(-0.5, -0.9, 0.15), c + Vec3::new(0.5, 0.9, 0.6));
    lathe(b.mesh(Surface::Iron), Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2 - 0.12), c + Vec3::new(0.0, 1.0, 0.75)), &[(0.001, -0.35), (0.12, -0.3), (0.10, -0.18), (0.30, 0.0), (0.26, 0.9), (0.20, 2.3), (0.26, 2.45), (0.12, 2.45), (0.12, 2.0)], 14, false);
    for i in 0..10 { let (r, x, y) = if i < 6 { (0, (i % 3) as f32 * 0.26, (i / 3) as f32 * 0.26) } else if i < 9 { (1, 0.13 + (i - 6) as f32 % 2.0 * 0.26, 0.10) } else { (2, 0.26, 0.12) }; lump(b.mesh(Surface::Iron), c + Vec3::new(1.2 + x, y, 0.13 + r as f32 * 0.21), Vec3::splat(0.13), Quat::IDENTITY, 7, |_| 1.0) }
    // -- Forge Peak: the great works, rails and ore trucks, racks, a slag pit
    let hall = Mat4::from_translation(on(3, -4.0, 18.0));
    {
        let v = |x: f32, y: f32, z: f32| hall.transform_point3(Vec3::new(x, y, z));
        b.boxa(Surface::Stone, v(-9.5, -4.8, -1.0), v(9.5, 4.8, 1.0));
        b.boxa(Surface::Brick, v(-9.0, -4.4, 1.0), v(9.0, 4.4, 5.4));
        for i in 0..7 { for y in [-4.5f32, 4.5] { b.boxa(Surface::Timber, v(-9.0 + i as f32 * 3.0 - 0.2, y - 0.16, 0.6), v(-9.0 + i as f32 * 3.0 + 0.2, y + 0.16, 5.6)) } }
        gable_roof(&mut b, v(0.0, 0.0, 0.0), 18.4, 9.4, 5.4, 3.6, 0.8, Surface::Terracotta, Surface::Brick);
        gable_roof(&mut b, v(0.0, 0.0, 3.2), 12.0, 3.0, 5.8, 1.2, 0.5, Surface::Terracotta, Surface::Timber);
        b.boxa(Surface::LitGlass, v(-5.8, -1.45, 8.2), v(5.8, 1.45, 8.95));
        for x in [-6.0f32, 0.0, 6.0] {
            // (its arches, open to the fire)
            b.boxa(Surface::LitGlass, v(x - 1.1, -4.56, 0.9), v(x + 1.1, -4.38, 2.9));
            plate(&mut b, Surface::LitGlass, v(x, -4.46, 2.9), 1.1, Quat::IDENTITY, 0.1);
            for i in 0..9 { let a = (i as f32 + 0.5) / 9.0 * PI; b.boxr(Surface::Stone, v(x + a.cos() * 1.32, -4.6, 2.9 + a.sin() * 1.32), Vec3::new(0.48, 0.42, 0.42), Quat::from_rotation_y(FRAC_PI_2 - a)) }
            for e in [-1.0f32, 1.0] { b.boxa(Surface::Stone, v(x + e * 1.32 - 0.22, -4.8, 0.4), v(x + e * 1.32 + 0.22, -4.4, 2.95)) }
            for i in 0..5 { b.boxa(Surface::Iron, v(x - 0.88 + i as f32 * 0.44, -4.64, 0.9), v(x - 0.82 + i as f32 * 0.44, -4.58, 3.6)) }
        }
        // a wheel turning the bellows, on the gable
        let c = v(9.8, 0.0, 3.0);
        for s in [-0.4f32, 0.4] { lathe(b.mesh(Surface::Timber), Mat4::from_rotation_translation(Quat::from_rotation_y(FRAC_PI_2), c + Vec3::X * s), &[(2.6, -0.1), (2.6, 0.1), (2.3, 0.1), (2.3, -0.1), (2.6, -0.1)], 24, true) }
        for i in 0..12 { let q = Quat::from_rotation_x(i as f32 / 12.0 * TAU); b.boxr(Surface::Door, c + q * Vec3::Z * 2.45, Vec3::new(1.0, 0.06, 0.6), q); if i % 3 == 0 { b.boxr(Surface::Timber, c, Vec3::new(0.7, 0.12, 4.8), q) } }
    }
    for (i, (x, y, w, d, s)) in [(-22.0f32, -6.0f32, 6.6f32, 6.0f32, stone), (-14.0, -20.0, 6.2, 5.8, stone), (14.0, -21.0, 6.4, 5.8, beams)].into_iter().enumerate() { house(&mut b, face(3, x, y), w, d, 311 + i as u32 * 19, s) }
    flags(&mut small, land, PEAKS[3].at + Vec2::new(0.0, 1.0), 9.5, 3);
    path(&mut small, land, &[PEAKS[3].at - Vec2::Y * 29.0, PEAKS[3].at - Vec2::Y * 8.0], 2.6, 3);
    for s in [-0.45f32, 0.45] { b.boxr(Surface::Iron, on(3, -11.0, 7.5 + s) + Vec3::Z * 0.17, Vec3::new(20.0, 0.09, 0.10), Quat::IDENTITY) }
    for i in 0..some(24) { b.boxr(Surface::Timber, on(3, -20.6 + i as f32 * 19.4 / some(24) as f32, 7.5) + Vec3::Z * 0.07, Vec3::new(0.24, 1.5, 0.12), Quat::IDENTITY) }
    for (x, what) in [(-16.0f32, Surface::Iron), (-13.4, Surface::Gold), (-5.0, Surface::Iron)] {
        let c = on(3, x, 7.5);
        b.boxa(Surface::Iron, c + Vec3::new(-0.95, -0.6, 0.45), c + Vec3::new(0.95, 0.6, 0.55));
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Door, c + Vec3::new(0.0, s * 0.66, 0.90), Vec3::new(1.95, 0.08, 0.80), Quat::from_rotation_x(s * -0.14)); b.boxa(Surface::Door, c + Vec3::new(s * 0.93 - 0.05, -0.6, 0.5), c + Vec3::new(s * 0.93 + 0.05, 0.6, 1.3)); for e in [-0.6f32, 0.6] { lathe(b.mesh(Surface::Iron), Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), c + Vec3::new(e, s * 0.45, 0.36)), &[(0.24, -0.06), (0.24, 0.06), (0.001, 0.07)], 12, true) } }
        for i in 0..some(18) { lump(b.mesh(what), c + Vec3::new(hash(i, 1, 1980) * 1.5 - 0.75, hash(i, 2, 1980) - 0.5, 1.15 + 0.3 * hash(i, 3, 1980)), Vec3::splat(0.2), Quat::from_rotation_z(i as f32), 5, |d| 0.8 + 0.4 * fbm(Vec2::new(d.x * 3.0, d.y * 3.0 + d.z), 1981)) }
    }
    for (x, y) in [(9.0f32, -3.0f32), (-9.0, -6.0)] {
        // racks of finished blades and tools
        let c = on(3, x, y);
        for s in [-1.0f32, 1.0] { b.boxa(Surface::Timber, c + Vec3::new(s * 1.2 - 0.08, -0.3, 0.0), c + Vec3::new(s * 1.2 + 0.08, 0.3, 1.5)) }
        for z in [0.5f32, 1.35] { b.boxa(Surface::Timber, c + Vec3::new(-1.3, -0.07, z), c + Vec3::new(1.3, 0.07, z + 0.1)) }
        for i in 0..8 { let x = -1.0 + i as f32 * 0.285; let t = Quat::from_rotation_x(0.2); if i % 3 == 2 { b.boxr(Surface::Timber, c + Vec3::new(x, -0.12, 0.8), Vec3::new(0.05, 0.05, 1.5), t); b.boxr(Surface::Iron, c + Vec3::new(x, -0.28, 1.55), Vec3::new(0.14, 0.30, 0.14), t) } else { plume(&mut b, Surface::Iron, c + Vec3::new(x, -0.05, 0.45), Vec3::new(0.0, -0.15, 1.0).normalize(), Vec3::X, 1.25, 0.05, 0.0); b.boxr(Surface::Gold, c + Vec3::new(x, -0.05, 0.42), Vec3::new(0.22, 0.05, 0.05), t) } }
    }
    cart(&mut b, on(3, 4.5, -12.0), 1.2, 1);
    for (x, y) in [(6.5f32, 8.5f32), (-9.5, 4.8), (4.5, -7.0)] { lamp(&mut b, on(3, x, y), 2.7) }
    // -- Windwatch: perches, a ring for spear practice, targets, wind-chimes, a shrine
    flags(&mut small, land, PEAKS[4].at, 8.5, 4);
    path(&mut small, land, &[PEAKS[4].at - Vec2::Y * 31.0, PEAKS[4].at - Vec2::Y * 7.0], 2.6, 4);
    let c = on(4, 0.0, 0.0);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(6.0, 0.0), (6.0, 0.10), (5.6, 0.10), (5.6, 0.0)], 40, false);
    for k in 0..12 { let a = k as f32 / 12.0 * TAU; if (a - 1.5 * PI).abs() < 0.4 { continue } let p = c + Vec3::new(a.cos(), a.sin(), 0.0) * 6.6; b.cyl(Surface::Timber, p, 0.10, 1.1, 7, true); plume(&mut small, [Surface::Frame, Surface::Gold][k % 2], p + Vec3::Z, Vec3::Z, Vec3::new(-a.sin(), a.cos(), 0.0), 0.75, 0.12, 0.0) }
    for (x, y, h) in [(-13.0f32, 3.0f32, 7.5f32), (-24.0, -2.0, 9.0), (10.0, -9.5, 6.5), (25.0, 7.0, 8.5)] {
        // a dead tree made into a perch: arms, a nest of straw, ribbons
        let c = on(4, x, y);
        tube(b.mesh(Surface::Timber), &(0..=6).map(|i| { let t = i as f32 / 6.0; c + Vec3::new(0.3 * (t * 4.0 + x).sin(), 0.3 * (t * 3.0 + y).cos(), h * t - 0.3) }).collect::<Vec<_>>(), |t| 0.34 - 0.17 * t, 9);
        for i in 0..4 {
            let (a, z) = (i as f32 * 1.7 + x, h * (0.42 + 0.15 * i as f32));
            let d = Vec3::new(a.cos(), a.sin(), 0.0);
            tube(b.mesh(Surface::Timber), &[c + Vec3::Z * z, c + d * 0.9 + Vec3::Z * (z + 0.25), c + d * 1.9 + Vec3::Z * (z + 0.3)], |t| 0.13 - 0.05 * t, 7);
            sheet(small.mesh([Surface::Snow, Surface::Gold, Surface::Terracotta, Surface::Frame][i]), 7, 2, true, |r, s| { let t = r as f32 / 6.0; c + d * (1.6 + 0.1 * s as f32) + Vec3::new(0.25 * (t * 4.0 + a).sin() * t, 0.12 * s as f32, z + 0.25 - 1.6 * t) });
        }
        lathe(b.mesh(Surface::Thatch), Mat4::from_translation(c + Vec3::Z * (h - 0.5)), &[(0.5, 0.0), (0.95, 0.3), (1.15, 0.62), (0.95, 0.66), (0.4, 0.35), (0.001, 0.3)], 16, false);
        for i in 0..some(16) { let a = i as f32 * 0.8; b.boxr(Surface::Thatch, c + Vec3::new(a.cos() * 1.0, a.sin() * 1.0, h - 0.05), Vec3::new(0.9, 0.05, 0.05), Quat::from_rotation_z(a + 1.3) * Quat::from_rotation_y(0.4 * (i % 3) as f32 - 0.4)) }
    }
    for (x, y) in [(-14.0f32, -21.0f32), (-8.0, -24.5), (-20.5, -17.0)] {
        // straw targets on legs, with somebody's arrows in them
        let (c, d) = (on(4, x, y), Vec2::new(-x, -y).normalize());
        let q = Quat::from_rotation_z(d.y.atan2(d.x) + FRAC_PI_2);
        for (r, s, t) in [(0.75f32, Surface::Thatch, 0.22f32), (0.62, Surface::Frame, 0.25), (0.42, Surface::Terracotta, 0.27), (0.18, Surface::Gold, 0.29)] { plate(&mut b, s, c + Vec3::Z * 1.3 + q * Vec3::Y * 0.1, r, q, t) }
        for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c + q * Vec3::new(e * 0.5, 0.25, 0.7), Vec3::new(0.09, 0.09, 1.7), q * Quat::from_rotation_x(-0.2)) }
        for i in 0..4 { let p = c + q * Vec3::new(0.35 * (i as f32 * 2.1).sin(), -0.45, 1.3 + 0.3 * (i as f32 * 1.7).cos()); b.boxr(Surface::Timber, p, Vec3::new(0.025, 0.7, 0.025), q); b.boxr(Surface::Frame, p + q * Vec3::Y * -0.3, Vec3::new(0.12, 0.16, 0.012), q) }
    }
    for i in 0..4 { let a = on(4, -5.0 + i as f32 * 3.3, 15.1); rope(&mut small, &[a + Vec3::Z * 3.5, a + Vec3::Z * 2.8], 0.015); for j in 0..5 { let t = j as f32 / 5.0 * TAU; small.cyl(Surface::Gold, a + Vec3::new(t.cos() * 0.14, t.sin() * 0.14, 2.1 + 0.08 * j as f32), 0.03, 0.65, 6, true) } }
    let poles = [(-8.0f32, 8.0f32), (8.0, 8.0), (13.0, -8.0), (-12.0, -8.0)].map(|(x, y)| on(4, x, y) + Vec3::Z * 6.0);
    for p in &poles[2..] { pole(&mut b, *p - Vec3::Z * 6.0, 6.1); }
    for i in 0..4 { bunting(&mut small, poles[i], poles[(i + 1) % 4], &[Surface::Snow, Surface::Frame, Surface::Gold]) }
    guardian(&mut b, on(4, -7.5, 14.0), 0.0, 1.0);
    guardian(&mut b, on(4, 7.5, 14.0), 0.0, 1.0);
    // -- Garden Peak: rows of greens, hives, hay, a scarecrow, a duck pond
    for (i, (x, y, w, d, s)) in [(-20.5f32, 15.0f32, 7.6f32, 6.8f32, beams), (-26.0, 0.5, 6.6, 6.0, red)].into_iter().enumerate() { house(&mut b, face(5, x, y), w, d, 411 + i as u32 * 11, s) }
    path(&mut small, land, &[PEAKS[5].at - Vec2::Y * 35.0, PEAKS[5].at + Vec2::new(0.0, -4.0), PEAKS[5].at + Vec2::new(-12.0, 9.0)], 2.4, 5);
    for r in 0..5 {
        for i in 0..some(16) {
            let c = on(5, -14.0 + i as f32 * 11.5 / some(16) as f32, -7.6 + r as f32 * 1.35);
            if i == 0 { b.boxa(Surface::Door, c + Vec3::new(-0.4, -0.38, -0.05), c + Vec3::new(11.6, 0.38, 0.12)) }
            match r { 0 => { lump(b.mesh(Surface::Leaf), c + Vec3::Z * 0.26, Vec3::new(0.29, 0.29, 0.22), Quat::from_rotation_z(i as f32), 6, |d| 0.85 + 0.2 * (d.x * 9.0).sin()) } 1 => { lump(b.mesh(Surface::Gold), c + Vec3::Z * 0.28, Vec3::new(0.27, 0.27, 0.22), Quat::from_rotation_z(i as f32), 7, |d| 0.92 + 0.09 * (d.y.atan2(d.x) * 8.0).cos()); lump(b.mesh(Surface::Leaf), c + Vec3::new(0.25, 0.1, 0.2), Vec3::new(0.2, 0.2, 0.08), Quat::IDENTITY, 5, |_| 1.0) } 2 => { for j in 0..3 { let a = j as f32 * 2.1; plume(&mut b, Surface::Leaf, c + Vec3::Z * 0.1, Vec3::new(a.cos() * 0.4, a.sin() * 0.4, 1.0).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), 0.62, 0.08, 0.2) } } _ => { b.cyl(Surface::Timber, c, 0.03, 1.5, 5, true); for j in 0..3 { lump(b.mesh(Surface::Leaf), c + Vec3::Z * (0.4 + 0.42 * j as f32), Vec3::new(0.19, 0.19, 0.22), Quat::IDENTITY, 5, |_| 1.0); lump(b.mesh(Surface::Terracotta), c + Vec3::new(0.15, -0.1, 0.45 + 0.40 * j as f32), Vec3::splat(0.075), Quat::IDENTITY, 5, |_| 1.0) } } }
        }
    }
    for (x, y) in [(29.0f32, 4.0f32), (30.0, 7.0), (28.5, 10.0)] { let c = on(5, x, y); b.boxa(Surface::Door, c + Vec3::new(-0.6, -0.6, 0.35), c + Vec3::new(0.6, 0.6, 0.45)); for (e, f) in [(-0.45f32, -0.45f32), (0.45, -0.45), (-0.45, 0.45), (0.45, 0.45)] { b.boxa(Surface::Timber, c + Vec3::new(e - 0.05, f - 0.05, 0.0), c + Vec3::new(e + 0.05, f + 0.05, 0.4)) } lathe(b.mesh(Surface::Thatch), Mat4::from_translation(c), &(0..=9).map(|i| { let t = i as f32 / 9.0; (0.52 * (1.0 - t * t).max(0.0).sqrt() + 0.03 * (t * 40.0).sin() + 0.001, 0.45 + t * 0.95) }).collect::<Vec<_>>(), 14, false); b.boxa(Surface::Iron, c + Vec3::new(-0.13, -0.54, 0.48), c + Vec3::new(0.13, -0.40, 0.60)) }
    for (x, y, t) in [(12.0f32, 6.0f32, 0.3f32), (13.6, 7.2, 1.0), (12.6, 8.8, 2.0)] { lathe(b.mesh(Surface::Thatch), Mat4::from_rotation_translation(Quat::from_rotation_z(t) * Quat::from_rotation_x(FRAC_PI_2), on(5, x, y) + Vec3::Z * 0.75), &[(0.001, -0.6), (0.72, -0.6), (0.78, -0.4), (0.78, 0.4), (0.72, 0.6), (0.001, 0.6)], 18, false) }
    let c = on(5, -13.0, -17.0);
    b.boxa(Surface::Timber, c + Vec3::new(-0.05, -0.05, 0.0), c + Vec3::new(0.05, 0.05, 2.4));
    b.boxa(Surface::Timber, c + Vec3::new(-0.9, -0.05, 1.6), c + Vec3::new(0.9, 0.05, 1.7));
    lump(b.mesh(Surface::Snow), c + Vec3::Z * 1.35, Vec3::new(0.40, 0.22, 0.52), Quat::IDENTITY, 8, |_| 1.0);
    lump(b.mesh(Surface::Thatch), c + Vec3::Z * 2.2, Vec3::splat(0.24), Quat::IDENTITY, 8, |_| 1.0);
    b.cone(Surface::Door, c + Vec3::Z * 2.35, 0.48, 0.55, 10);
    let c = on(5, 7.0, 23.0);
    lathe(b.mesh(Surface::Glass), Mat4::from_translation(c), &[(3.3, 0.08), (0.001, 0.09)], 26, false);
    for i in 0..18 { let a = i as f32 / 18.0 * TAU; lump(b.mesh(Surface::Stone), c + Vec3::new(a.cos() * 3.45, a.sin() * 3.45, 0.06), Vec3::new(0.45, 0.45, 0.25) * (0.8 + 0.5 * hash(i, 1, 1985)), Quat::from_rotation_z(a), 6, |_| 1.0); if i % 3 == 0 { for j in 0..4 { plume(&mut b, Surface::Leaf, c + Vec3::new(a.cos() * 3.1, a.sin() * 3.1, 0.0), Vec3::new((j as f32).sin() * 0.25, (j as f32).cos() * 0.25, 1.0).normalize(), Vec3::X, 1.1, 0.06, 0.1) } } }
    for (x, y) in [(0.6f32, 0.4f32), (-0.7, 1.0), (0.1, -1.1)] { let p = c + Vec3::new(x, y, 0.15); lump(b.mesh(Surface::Plaster), p, Vec3::new(0.27, 0.17, 0.15), Quat::from_rotation_z(x * 3.0), 8, |_| 1.0); let q = Quat::from_rotation_z(x * 3.0); lump(b.mesh(Surface::Plaster), p + q * Vec3::new(0.24, 0.0, 0.24), Vec3::splat(0.09), q, 6, |_| 1.0); b.boxr(Surface::Gold, p + q * Vec3::new(0.35, 0.0, 0.23), Vec3::new(0.10, 0.06, 0.03), q) }
    cart(&mut b, on(5, 3.0, -9.0), 2.6, 3);
    for (i, (x, y, u, w)) in [(-17.5f32, 8.5f32, -13.5f32, 9.5f32), (-20.0, -3.5, -18.0, 3.0)].into_iter().enumerate() { bed(&mut small, on(5, x, y), on(5, u, w), 1.3, 60 + i as i32) }
    // -- Harbor Bluff: fish drying, pots, a smokehouse, a boat upside down
    for (i, (x, y, w, d, s)) in [(20.0f32, 19.0f32, 6.0f32, 5.6f32, blue), (-22.0, -3.0, 6.2, 5.6, blue)].into_iter().enumerate() { house(&mut b, face(6, x, y), w, d, 511 + i as u32 * 29, s) }
    flags(&mut small, land, PEAKS[6].at + Vec2::new(0.0, -2.0), 8.5, 6);
    path(&mut small, land, &[PEAKS[6].at - Vec2::Y * 31.0, PEAKS[6].at - Vec2::Y * 9.0], 2.6, 6);
    for (x, y, t) in [(9.0f32, -18.0f32, 0.2f32), (-20.0, -14.0, 0.9)] {
        let (c, q) = (on(6, x, y), Quat::from_rotation_z(t));
        for e in [-1.0f32, 1.0] { for f in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c + q * Vec3::new(e * 2.2, f * 0.45, 1.0), Vec3::new(0.10, 0.10, 2.3), q * Quat::from_rotation_x(f * 0.38)) } }
        for z in [1.0f32, 1.9] { let y = 0.45 * (2.1 - z) / 1.1; for f in if z > 1.5 { vec![0.0f32] } else { vec![-y, y] } { b.boxr(Surface::Timber, c + q * Vec3::new(0.0, f, z), Vec3::new(4.8, 0.06, 0.06), q); for i in 0..some(10) { let p = c + q * Vec3::new(-2.0 + i as f32 * 4.2 / some(10) as f32, f, z - 0.24); lump(b.mesh(Surface::Frame), p, Vec3::new(0.05, 0.09, 0.22), q, 6, |_| 1.0); b.boxr(Surface::Frame, p - Vec3::Z * 0.25, Vec3::new(0.02, 0.16, 0.12), q) } } }
    }
    for i in 0..9 { let c = on(6, 13.5 + (i % 3) as f32 * 1.0, -17.5 + (i / 6) as f32 * 0.4 + (i / 3 % 2) as f32 * 0.9) + Vec3::Z * if i >= 6 { 0.62 } else { 0.0 }; for t in 0..4 { let x = -0.35 + t as f32 * 0.233; tube(b.mesh(Surface::Thatch), &(0..=6).map(|k| { let a = k as f32 / 6.0 * PI; c + Vec3::new(x, a.cos() * 0.30, a.sin() * 0.45 + 0.05) }).collect::<Vec<_>>(), |_| 0.025, 4) } for k in 0..5 { let a = k as f32 / 4.0 * PI; b.boxr(Surface::Timber, c + Vec3::new(0.0, a.cos() * 0.31, a.sin() * 0.46 + 0.05), Vec3::new(0.78, 0.05, 0.03), Quat::IDENTITY) } }
    let c = on(6, -10.0, 24.0);
    b.boxa(Surface::Door, c + Vec3::new(-1.4, -1.4, -0.2), c + Vec3::new(1.4, 1.4, 3.4));
    hip_roof(&mut b, c, 2.8, 2.8, 3.4, 1.8, 0.4, Surface::Shutter);
    for z in [1.2f32, 2.0, 2.8] { b.boxa(Surface::LitGlass, c + Vec3::new(-0.5, -1.45, z), c + Vec3::new(0.5, -1.38, z + 0.06)) }
    lathe(b.mesh(Surface::Iron), Mat4::from_translation(c), &[(0.24, 4.2), (0.24, 6.0), (0.36, 6.0), (0.001, 6.4)], 10, false);
    let c = on(6, 5.0, -9.5);
    sheet(b.mesh(Surface::Shutter), 9, 13, true, |i, j| { let (t, u) = (i as f32 / 8.0 * 2.0 - 1.0, j as f32 / 12.0 * PI); let w = (1.0 - t.powi(4)).max(0.0).sqrt(); c + Vec3::new(t * 2.6, u.cos() * 0.95 * w, u.sin() * 0.85 * w.max(0.4) + 0.25) });
    b.boxa(Surface::Timber, c + Vec3::new(-2.6, -0.06, 0.62), c + Vec3::new(2.6, 0.06, 1.18));
    for x in [-1.5f32, 1.5] { b.boxa(Surface::Timber, c + Vec3::new(x - 0.1, -1.2, 0.0), c + Vec3::new(x + 0.1, 1.2, 0.28)) }
    let poles = [(8.0f32, 6.0f32), (-9.0, 6.0), (-11.0, -8.0), (11.0, -6.0)].map(|(x, y)| pole(&mut b, on(6, x, y), 5.0));
    for i in 0..4 { bunting(&mut small, poles[i], poles[(i + 1) % 4], &[Surface::Shutter, Surface::Frame, Surface::Snow]) }
    stall(&mut b, face(6, -9.5, 9.5), 1, Surface::Shutter);
    // -- Lantern Bluff: the expedition's fire and map table, strings of lanterns
    house(&mut b, face(7, -22.0, 14.0), 6.6, 6.0, 611, stone);
    flags(&mut small, land, PEAKS[7].at + Vec2::new(2.0, 2.0), 10.0, 7);
    path(&mut small, land, &[PEAKS[7].at - Vec2::Y * 35.0, PEAKS[7].at - Vec2::Y * 7.0], 2.8, 7);
    let c = on(7, -14.0, -4.0);
    for i in 0..10 { let a = i as f32 / 10.0 * TAU; lump(b.mesh(Surface::Stone), c + Vec3::new(a.cos() * 0.8, a.sin() * 0.8, 0.1), Vec3::splat(0.22), Quat::from_rotation_z(a), 6, |_| 1.0) }
    for i in 0..5 { let a = i as f32 * 1.26; b.boxr(Surface::Timber, c + Vec3::new(a.cos() * 0.25, a.sin() * 0.25, 0.3), Vec3::new(0.12, 0.12, 0.95), Quat::from_rotation_z(a) * Quat::from_rotation_y(-0.7)) }
    b.cone(Surface::LitGlass, c + Vec3::Z * 0.1, 0.38, 0.95, 9);
    for (x, y, t) in [(-1.9f32, 0.3f32, 1.5f32), (0.4, -2.0, 0.1), (1.6, 1.3, 2.4)] { tube(b.mesh(Surface::Timber), &[c + Vec3::new(x - t.cos() * 0.8, y - t.sin() * 0.8, 0.26), c + Vec3::new(x + t.cos() * 0.8, y + t.sin() * 0.8, 0.26)], |_| 0.24, 9) }
    let c = on(7, -9.0, -14.0);
    b.boxa(Surface::Door, c + Vec3::new(-1.5, -0.9, 0.86), c + Vec3::new(1.5, 0.9, 0.95));
    for (x, y) in [(-1.3f32, -0.7f32), (1.3, -0.7), (-1.3, 0.7), (1.3, 0.7)] { b.boxa(Surface::Timber, c + Vec3::new(x - 0.07, y - 0.07, 0.0), c + Vec3::new(x + 0.07, y + 0.07, 0.88)) }
    b.boxr(Surface::Frame, c + Vec3::Z * 0.97, Vec3::new(1.9, 1.3, 0.02), Quat::from_rotation_z(0.08));
    for i in 0..5 { lump(b.mesh([Surface::Leaf, Surface::Terracotta][i % 2]), c + Vec3::new(-0.6 + 0.3 * i as f32, 0.25 * (i as f32 * 2.0).sin(), 0.99), Vec3::new(0.15, 0.11, 0.015), Quat::from_rotation_z(i as f32), 6, |_| 1.0) }
    glow(&mut b, c + Vec3::new(1.2, 0.6, 1.12), Vec3::new(0.11, 0.11, 0.16));
    for i in 0..3 { tube(b.mesh(Surface::Frame), &[c + Vec3::new(-1.2, -0.6 + 0.14 * i as f32, 1.02), c + Vec3::new(-0.5, -0.55 + 0.14 * i as f32, 1.02)], |_| 0.055, 7) }
    let poles = [(12.0f32, 6.5f32), (-8.0, 7.5), (-16.0, -10.0), (-4.5, -21.0), (14.0, -12.0)].map(|(x, y)| pole(&mut b, on(7, x, y), 5.0));
    for i in 0..5 {
        let (a, c) = (poles[i], poles[(i + 1) % 5]);
        let at = |t: f32| a.lerp(c, t) - Vec3::Z * a.distance(c) * 0.30 * t * (1.0 - t);
        rope(&mut small, &(0..=12).map(|i| at(i as f32 / 12.0)).collect::<Vec<_>>(), 0.022);
        for j in 1..7 { let p = at(j as f32 / 7.0) - Vec3::Z * 0.28; glow(&mut small, p, Vec3::new(0.17, 0.17, 0.20)); small.cyl(Surface::Iron, p + Vec3::Z * 0.17, 0.09, 0.07, 7, true) }
    }
    cart(&mut b, on(7, 9.0, 4.0), 0.2, 1);
    crate::sky::stand(p, b);
    p.add(small.finish(), Mat4::IDENTITY, false);
}
