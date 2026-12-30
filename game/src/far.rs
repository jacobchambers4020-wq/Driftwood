//! The outer isles of the East Sea: Pearl Hollow, where the fish folk build in shell and stone; Bellspire, a town of bell-founders
//! on three pillars of rock; Brinefield's salt pans; and Ribhaven, a market street under the ribs of something enormous.

use crate::land::{fbm, hash, Land};
use crate::place::{Place, DECK};
use crate::settle::{barrel, boats, crate_box, facing, grow, on, rocks, set, village};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{self, Builder, Surface};
use hearth_game::landmarks;
use hearth_render::{MeshData, Vertex};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ---- shapes ----

/// A sheet of points, `rows` by `cols`, seen from the side where `cols` runs anticlockwise and `rows` upward (or from both).
pub fn sheet(m: &mut MeshData, rows: usize, cols: usize, both: bool, f: impl Fn(usize, usize) -> Vec3) {
    let at: Vec<Vec3> = (0..rows * cols).map(|k| f(k / cols, k % cols)).collect();
    let p = |i: usize, j: usize| at[i * cols + j];
    // (round things meet themselves: the two edges share a slope)
    let closed = (0..rows).all(|i| p(i, 0).distance(p(i, cols - 1)) < 1e-3);
    let normal = |i: usize, j: usize| {
        let (l, r) = if closed && (j == 0 || j == cols - 1) { (p(i, cols - 2), p(i, 1)) } else { (p(i, j.saturating_sub(1)), p(i, (j + 1).min(cols - 1))) };
        let up = p((i + 1).min(rows - 1), j) - p(i.saturating_sub(1), j);
        (r - l).cross(up).normalize_or(Vec3::Z)
    };
    for side in 0..if both { 2 } else { 1 } {
        let base = m.vertices.len() as u32;
        let mut long = 0.0;
        for i in 0..rows {
            if i > 0 { long += p(i, 0).distance(p(i - 1, 0)) }
            let mut round = 0.0;
            for j in 0..cols {
                if j > 0 { round += p(i, j).distance(p(i, j - 1)) }
                m.vertices.push(Vertex { pos: p(i, j).into(), normal: (normal(i, j) * if side == 0 { 1.0 } else { -1.0 }).into(), uv: [round * 0.4, long * 0.4] });
            }
        }
        for i in 0..rows as u32 - 1 {
            for j in 0..cols as u32 - 1 {
                let (a, b, c, d) = (base + i * cols as u32 + j, base + i * cols as u32 + j + 1, base + (i + 1) * cols as u32 + j + 1, base + (i + 1) * cols as u32 + j);
                m.indices.extend(if side == 0 { [a, b, c, a, c, d] } else { [a, c, b, a, d, c] });
            }
        }
    }
}

/// A round thing turned on a lathe: how wide it is at each height.
pub fn lathe(m: &mut MeshData, at: Mat4, line: &[(f32, f32)], n: usize, both: bool) {
    sheet(m, line.len(), n + 1, both, |i, j| {
        let a = j as f32 / n as f32 * TAU;
        at.transform_point3(Vec3::new(a.cos() * line[i].0, a.sin() * line[i].0, line[i].1))
    });
}

/// A round limb along a line of points, as thick as `r` says at each.
pub fn tube(m: &mut MeshData, line: &[Vec3], r: impl Fn(f32) -> f32, n: usize) {
    let last = line.len() - 1;
    let ways: Vec<Vec3> = (0..=last).map(|i| (line[(i + 1).min(last)] - line[i.saturating_sub(1)]).normalize_or(Vec3::Z)).collect();
    let mut x = ways[0].any_orthonormal_vector();
    let frames: Vec<(Vec3, Vec3)> = ways.iter().map(|d| { x = (x - *d * x.dot(*d)).normalize_or(d.any_orthonormal_vector()); (x, d.cross(x)) }).collect();
    sheet(m, line.len(), n + 1, false, |i, j| {
        let a = j as f32 / n as f32 * TAU;
        line[i] + (frames[i].0 * a.cos() + frames[i].1 * a.sin()) * r(i as f32 / last as f32)
    });
}

/// A ball, stretched, its surface pushed in and out by `dent` (a direction in, a scale out).
pub fn lump(m: &mut MeshData, c: Vec3, size: Vec3, turn: Quat, rows: usize, dent: impl Fn(Vec3) -> f32) {
    sheet(m, rows, rows * 2 + 1, false, |i, j| {
        let (up, a) = ((i as f32 / (rows - 1) as f32 - 0.5) * PI, j as f32 / (rows * 2) as f32 * TAU);
        let d = Vec3::new(up.cos() * a.cos(), up.cos() * a.sin(), up.sin());
        c + turn * (d * size * dent(d))
    });
}

/// A rope along a line.
pub fn rope(b: &mut Builder, line: &[Vec3], r: f32) {
    let m = b.mesh(Surface::Thatch);
    let from = m.vertices.len();
    tube(m, line, |_| r, 6);
    m.vertices[from..].iter_mut().for_each(|v| v.uv = [v.uv[1], v.uv[0]]);
}

/// A lamp's globe.
pub fn glow(b: &mut Builder, c: Vec3, size: Vec3) {
    let m = b.mesh(Surface::LitGlass);
    let from = m.vertices.len();
    lump(m, c, size, Quat::IDENTITY, 9, |d| 1.0 + 0.04 * (d.y.atan2(d.x) * 9.0).cos());
    // (from the middle of one pane, so there's no lead across it)
    m.vertices[from..].iter_mut().for_each(|v| v.uv = [0.676 + 0.01 * (v.uv[0] - 0.3), 0.082 + 0.01 * (v.uv[1] - 0.3)]);
}

/// A round pane or plate standing upright, facing along `turn`'s -y.
pub fn plate(b: &mut Builder, s: Surface, c: Vec3, r: f32, turn: Quat, thick: f32) {
    let at = Mat4::from_rotation_translation(turn * Quat::from_rotation_x(FRAC_PI_2), c);
    lathe(b.mesh(s), at, &[(r, 0.0), (r, thick), (0.001, thick)], 18, false);
}

/// A bell, `h` tall, hanging from `top`.
fn bell(b: &mut Builder, top: Vec3, h: f32) {
    let line = [(0.50, -1.0), (0.525, -0.97), (0.50, -0.92), (0.42, -0.78), (0.345, -0.58), (0.305, -0.38), (0.285, -0.22), (0.24, -0.12), (0.13, -0.05), (0.001, -0.03)].map(|(r, z)| (r * h, z * h));
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(top), &line, 24, true);
    b.boxa(Surface::Iron, top + Vec3::new(-0.05, -0.05, -0.08) * h, top + Vec3::new(0.05, 0.05, 0.06) * h);
    b.cyl(Surface::Iron, top - Vec3::Z * h * 1.06, 0.035 * h, 0.9 * h, 6, true);
    lump(b.mesh(Surface::Iron), top - Vec3::Z * h * 1.02, Vec3::splat(0.075 * h), Quat::IDENTITY, 6, |_| 1.0);
}

/// Planks from place to place, their posts standing in the water; `lamp` every other pair.
fn boardwalk(b: &mut Builder, a: Vec2, c: Vec2, half: f32, lamp: bool) {
    let (d, long) = ((c - a).normalize(), a.distance(c));
    let q = Quat::from_rotation_z(d.y.atan2(d.x) - FRAC_PI_2);
    for k in 0..(long / 0.45) as i32 + 1 {
        let j = hash(k, (a.x + a.y) as i32, 5);
        b.boxr(Surface::Timber, (a + d * k as f32 * 0.45).extend(DECK - 0.065 - 0.01 * j), Vec3::new(half * 2.0 + j * 0.2, 0.43, 0.12), q);
    }
    // (nothing stands across the way onto another walk)
    let across = |q: Vec2| HOLLOW_WALKS.iter().any(|w| {
        let (s, e) = (Vec2::new(w[0], w[1]), Vec2::new(w[2], w[3]));
        let t = ((q - s).dot(e - s) / (e - s).length_squared()).clamp(0.0, 1.0);
        c.distance(e) > 0.1 && q.distance(s + (e - s) * t) < 2.1
    });
    let side = Vec2::new(d.y, -d.x);
    for k in 0..(long / 4.5) as i32 + 1 {
        for s in [-1.0f32, 1.0] {
            let at = a + d * (k as f32 * 4.5).min(long) + side * half * s;
            if across(at) { continue }
            b.cyl(Surface::Timber, at.extend(-5.0), 0.13, 5.0 + DECK + 0.85, 8, true);
            lump(b.mesh(Surface::Timber), at.extend(DECK + 0.9), Vec3::splat(0.17), Quat::IDENTITY, 5, |_| 1.0);
            if lamp && (k + (s > 0.0) as i32) % 4 == 0 { shell_lamp(b, at.extend(DECK), -side * s) }
        }
        // (rope from post to post)
        if (k + 1) as f32 * 4.5 < long {
            for s in [-1.0f32, 1.0] {
                let p = |t: f32| (a + d * (k as f32 + t) * 4.5 + side * half * s).extend(DECK + 0.78 - 0.9 * t * (1.0 - t));
                let line: Vec<Vec3> = (0..=5).map(|i| p(i as f32 / 5.0)).collect();
                if line.iter().any(|q| across(q.truncate())) { continue }
                rope(b, &line, 0.035);
            }
        }
    }
}

// ---- Pearl Hollow ----

/// The three colours of shell they roof with.
const SHELLS: [Surface; 3] = [Surface::Plaster, Surface::Snow, Surface::Frame];

/// A ribbed shell laid over like a hat, `r` across its rim from the middle, its point curled over.
pub fn shell(b: &mut Builder, s: Surface, c: Vec3, r: f32, h: f32, ribs: usize, turn: f32) {
    let (rows, per) = (14usize, 6usize);
    let cols = ribs * per + 1;
    sheet(b.mesh(s), rows, cols, true, |i, j| {
        let v = i as f32 / (rows - 1) as f32;
        let a = j as f32 / (cols - 1) as f32 * TAU;
        let rib = (j % per) as f32 / per as f32;
        let rib = (rib * PI).sin().powf(0.7);
        let t = 1.0 - v;
        let wide = r * (1.0 - v.powf(1.7)).max(0.0).powf(0.62) * (0.90 + 0.10 * rib + 0.03 * (a * 2.0 + turn).sin() * t);
        let z = h * v.powf(0.80) + 0.10 * r * rib * t.sqrt() * (1.0 - t * 0.4) - 0.09 * r * t.powi(4) * (1.0 - rib);
        c + Quat::from_rotation_z(turn) * Vec3::new(a.cos() * wide, a.sin() * wide, z)
    });
    // the curl
    let line: Vec<Vec3> = (0..=22).map(|i| {
        let t = i as f32 / 22.0;
        let a = -0.4 + t * 7.4;
        let k = 0.21 * r * (1.0 - t * 0.80);
        c + Quat::from_rotation_z(turn) * Vec3::new(0.12 * r - a.cos() * k - 0.02 * r, 0.0, h * 0.95 + 0.16 * r + a.sin() * k * 0.9)
    }).collect();
    tube(b.mesh(s), &line, |t| r * (0.13 - 0.105 * t), 9);
}

/// A pearl lamp under a scallop, on a crooked post; it leans the way of `to`.
pub fn shell_lamp(b: &mut Builder, c: Vec3, to: Vec2) {
    let to = to.extend(0.0);
    let line: Vec<Vec3> = (0..=9).map(|i| { let t = i as f32 / 9.0; c + Vec3::Z * (2.9 * (t * 1.35).min(1.0) + 0.28 * (t * PI).sin() * (t > 0.6) as i32 as f32) + to * 0.75 * crate::land::smooth(0.55, 1.0, t) }).collect();
    tube(b.mesh(Surface::Timber), &line, |t| 0.095 - 0.035 * t, 7);
    let l = c + to * 0.75 + Vec3::Z * 2.45;
    glow(b, l, Vec3::new(0.24, 0.24, 0.27));
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(l + Vec3::Z * 0.24), &[(0.14, 0.0), (0.10, 0.10), (0.03, 0.17), (0.001, 0.2)], 9, true);
}

/// One of their houses: a round drum of stone, a door and round windows, a shell over it. Its front is -y; `r` metres to the wall.
pub fn shell_house(b: &mut Builder, at: Mat4, r: f32, k: u32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let p = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let tall = 2.75 + 0.5 * hash(k as i32, 1, 700);
    // courses of stone, each a little out or in of the last
    let mut line = vec![(r + 0.45, -2.6), (r + 0.45, 0.16), (r + 0.05, 0.18)];
    for i in 0..6 {
        let (z, out) = (0.18 + tall * i as f32 / 6.0, r - 0.05 * i as f32 + 0.05 * hash(k as i32, i, 701));
        line.extend([(out, z + 0.02), (out, z + tall / 6.0 - 0.03), (out - 0.05, z + tall / 6.0)]);
    }
    lathe(b.mesh(Surface::Stone), Mat4::from_rotation_translation(q, c), &line, 26, false);
    lathe(b.mesh(Surface::Timber), Mat4::from_rotation_translation(q, c), &[(r - 0.2, tall), (r + 0.10, tall), (r + 0.14, tall + 0.26), (r - 0.2, tall + 0.30)], 26, false);
    shell(b, SHELLS[k as usize % 3], c + Vec3::Z * (tall + 0.10), r * 1.46, r * 0.92, 13 + (k % 3) as usize * 2, k as f32 * 1.9);
    // the door: planks under a round stone arch, two steps
    let front = -r - 0.02;
    b.boxr(Surface::Door, p(0.0, front + 0.05, 1.05), Vec3::new(1.25, 0.30, 1.95), q);
    plate(b, Surface::Door, p(0.0, front - 0.04, 1.98), 0.62, q, 0.06);
    let arch: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; if t < 0.28 { p(-0.78, front - 0.02, t / 0.28 * 1.95) } else if t > 0.72 { p(0.78, front - 0.02, (1.0 - t) / 0.28 * 1.95) } else { let a = PI - (t - 0.28) / 0.44 * PI; p(a.cos() * 0.78, front - 0.02, 1.98 + a.sin() * 0.78) } }).collect();
    tube(b.mesh(Surface::PaleStone), &arch, |_| 0.17, 7);
    lump(b.mesh(Surface::Gold), p(0.40, front - 0.14, 1.05), Vec3::splat(0.06), Quat::IDENTITY, 5, |_| 1.0);
    b.boxr(Surface::PaleStone, p(0.0, front - 0.55, 0.05), Vec3::new(2.0, 1.1, 0.24), q);
    // round windows, lit
    for a in [-0.95f32, 0.95, 2.3, -2.3] {
        let t = q * Quat::from_rotation_z(a);
        let w = |x: f32, y: f32, z: f32| c + t * Vec3::new(x, y, z);
        plate(b, Surface::LitGlass, w(0.0, -r + 0.02, 1.75), 0.50, t, 0.05);
        let ring: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; w(a.cos() * 0.54, -r - 0.05, 1.75 + a.sin() * 0.54) }).collect();
        tube(b.mesh(Surface::Timber), &ring, |_| 0.085, 6);
        b.boxr(Surface::Timber, w(0.0, -r - 0.05, 1.75), Vec3::new(0.06, 0.07, 1.0), t);
        b.boxr(Surface::Timber, w(0.0, -r - 0.05, 1.75), Vec3::new(1.0, 0.07, 0.06), t);
    }
    // a lamp by the door, and a net hung up to dry
    shell_lamp(b, p(1.55, front - 0.35, 0.0), (q * -Vec3::X).truncate());
    if k % 2 == 0 {
        let t = q * Quat::from_rotation_z(1.6);
        for i in 0..7 {
            let x = -0.9 + i as f32 * 0.3;
            for s in [0.5f32, -0.5] {
                b.boxr(Surface::Thatch, c + t * Vec3::new(x, -r - 0.16, 1.5), Vec3::new(0.03, 0.03, 1.7), t * Quat::from_rotation_y(s));
            }
        }
        b.boxr(Surface::Timber, c + t * Vec3::new(0.0, -r - 0.16, 2.35), Vec3::new(2.3, 0.09, 0.09), t);
    }
}

/// Sea-green crystals growing out of the rock.
fn crystals(b: &mut Builder, c: Vec3, big: f32, k: i32) {
    for i in 0..6 {
        let (a, lean) = (i as f32 * 1.1 + k as f32, if i == 0 { 0.06 } else { 0.25 + 0.35 * hash(k, i, 705) });
        let (long, r) = (big * if i == 0 { 1.0 } else { 0.35 + 0.4 * hash(k, i, 706) }, big * (0.10 + 0.05 * hash(k, i, 707)));
        let at = Mat4::from_rotation_translation(Quat::from_rotation_z(a) * Quat::from_rotation_y(lean), c - Vec3::Z * 0.2 * big);
        // (flat faces: each side its own)
        for j in 0..6 {
            let (p, q) = (j as f32 / 6.0 * TAU, (j + 1) as f32 / 6.0 * TAU);
            let v = |a: f32, w: f32, z: f32| at.transform_point3(Vec3::new(a.cos() * r * w, a.sin() * r * w, z * long));
            let n = at.transform_vector3(Vec3::new(((p + q) / 2.0).cos(), ((p + q) / 2.0).sin(), 0.1)).normalize();
            b.tri(Surface::Glass, v(p, 0.8, 0.0), v(q, 0.8, 0.0), v(q, 1.0, 0.78), n);
            b.tri(Surface::Glass, v(p, 0.8, 0.0), v(q, 1.0, 0.78), v(p, 1.0, 0.78), n);
            b.tri(Surface::Glass, v(p, 1.0, 0.78), v(q, 1.0, 0.78), v(0.0, 0.0, 1.0), (n + at.transform_vector3(Vec3::Z) * 0.7).normalize());
        }
    }
}

/// Branching coral, taller than a person.
pub fn coral(b: &mut Builder, c: Vec3, big: f32, k: i32) {
    for i in 0..7 {
        let a = i as f32 * 0.9 + k as f32;
        let out = Vec3::new(a.cos(), a.sin(), 0.0) * (0.25 + 0.4 * hash(k, i, 708));
        let line: Vec<Vec3> = (0..=6).map(|j| { let t = j as f32 / 6.0; c + (out * t.powf(0.8) + Vec3::Z * t * (0.6 + 0.5 * hash(k, i, 709)) + Vec3::new((t * 5.0 + a).sin(), (t * 4.0).cos(), 0.0) * 0.05) * big }).collect();
        tube(b.mesh(Surface::Terracotta), &line, |t| big * (0.085 - 0.03 * t), 7);
        lump(b.mesh(Surface::Terracotta), line[6], Vec3::splat(big * 0.065), Quat::IDENTITY, 5, |_| 1.0);
        for s in [-1.0f32, 1.0] {
            let from = line[3 + (i as usize % 2)];
            let side = Vec3::new(-a.sin(), a.cos(), 0.0) * s;
            tube(b.mesh(Surface::Terracotta), &[from, from + (side * 0.13 + Vec3::Z * 0.10) * big, from + (side * 0.19 + Vec3::Z * 0.30) * big], |t| big * (0.05 - 0.02 * t), 6);
        }
    }
}

/// Where the cove's walks go: also what the tests follow.
pub const HOLLOW_WALKS: [[f32; 4]; 4] = [[0.0, -70.0, 0.0, 26.0], [-38.0, -18.0, 38.0, -18.0], [-40.0, 14.0, 0.0, 14.0], [0.0, 14.0, 38.0, 24.0]];

pub fn hollow(p: &mut Place, land: &Land) {
    let mut b = Builder::new();
    let start = (0..90).map(|k| -92.0 + k as f32 * 0.5).find(|&y| land.at(Vec2::new(0.0, y)) < DECK - 0.12).unwrap_or(-70.0) - 1.6;
    for (k, [x, y, u, v]) in HOLLOW_WALKS.into_iter().enumerate() {
        boardwalk(&mut b, Vec2::new(x, if k == 0 { start } else { y }), Vec2::new(u, v), if k == 0 { 1.8 } else { 1.4 }, true);
    }
    // the moot: a round floor under the biggest shell there is, open all round
    let c = Vec3::new(0.0, 34.0, DECK);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(9.2, -5.0), (9.2, -0.02), (0.001, -0.02)], 40, false);
    for k in 0..9 {
        let a = -FRAC_PI_2 + (k as f32 + 0.5) / 9.0 * TAU;
        let at = c + Vec3::new(a.cos() * 7.9, a.sin() * 7.9, 0.0);
        lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(at), &[(0.55, -0.1), (0.55, 0.3), (0.36, 0.45), (0.30, 2.2), (0.34, 3.7), (0.56, 4.0), (0.56, 4.25)], 14, false);
        glow(&mut b, at + Vec3::Z * 3.3 - Vec3::new(a.cos(), a.sin(), 0.0) * 0.55, Vec3::splat(0.22));
    }
    shell(&mut b, Surface::Plaster, c + Vec3::Z * 4.15, 11.6, 7.4, 21, 0.6);
    lump(b.mesh(Surface::Snow), c + Vec3::Z * 1.35, Vec3::splat(0.75), Quat::IDENTITY, 14, |_| 1.0);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(1.5, -0.1), (1.4, 0.25), (0.7, 0.5), (0.6, 0.85), (0.001, 0.86)], 18, false);
    p.add(b.finish(), Mat4::IDENTITY, true);
    // houses on their own footings along the walks, and on the ledges round the hollow
    let mut b = Builder::new();
    let mut k = 0;
    for (x, y, tx, ty, r) in [(-15.0f32, -45.0f32, 0.0f32, -45.0f32, 3.5f32), (15.5, -52.0, 0.0, -52.0, 3.3), (-26.0, -25.6, -26.0, -18.0, 3.4), (22.0, -26.0, 22.0, -18.0, 3.6), (-24.0, 6.4, -24.0, 14.0, 3.3), (-46.0, 14.0, -40.0, 14.0, 3.7), (44.5, 26.0, 38.0, 24.0, 3.7), (28.0, 13.0, 26.0, 21.0, 3.2)] {
        shell_house(&mut b, set(Vec3::new(x, y, DECK - 0.12), facing(Vec2::new(x, y), Vec2::new(tx, ty))), r, k);
        let (f, t) = (Vec2::new(x, y), Vec2::new(tx, ty));
        if f.distance(t) > r + 3.0 { boardwalk(&mut b, f + (t - f).normalize() * (r + 0.5), t, 1.0, false) }
        k += 1;
    }
    for (x, y, tx, ty, r) in [(-19.0f32, -122.0f32, 0.0f32, -118.0f32, 3.8f32), (19.0, -125.0, 0.0, -120.0, 3.6), (-31.0, -104.0, 0.0, -112.0, 3.6), (21.0, -100.0, 0.0, -106.0, 3.9), (-97.0, 32.0, -84.0, 36.0, 3.8), (-94.0, 49.0, -84.0, 40.0, 3.4), (-13.0, 116.0, 0.0, 104.0, 3.9), (13.0, 115.0, 0.0, 104.0, 3.5), (94.0, 38.0, 84.0, 44.0, 3.8), (92.0, 55.0, 84.0, 46.0, 3.3)] {
        shell_house(&mut b, on(land, x, y, facing(Vec2::new(x, y), Vec2::new(tx, ty))), r, k);
        k += 1;
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.seen();
    // the fall: out of the cliff over the high ledge, into a round pool
    let mut b = Builder::new();
    let foot = land.on(Vec2::new(0.0, 119.0));
    let lip = (0..120).map(|i| Vec2::new(0.0, 122.0 + i as f32 * 0.5)).find(|q| land.at(*q) > foot.z + 24.0).unwrap_or(Vec2::new(0.0, 140.0));
    let lip = land.on(lip);
    for k in 0..15 {
        let (j, m) = (hash(k, 1, 711), hash(k, 2, 711));
        let x = -1.9 + k as f32 * 0.27;
        let (top, end) = (lip + Vec3::new(x * 0.75, -1.6 - j * 0.5, 0.15), foot + Vec3::new(x * 1.25, 0.5 + j * 1.2, 0.35));
        // (it leaps clear of the rock: each strand its own arc)
        let strand: Vec<Vec3> = (0..=24).map(|i| { let t = i as f32 / 24.0; Vec3::new(top.x + (end.x - top.x) * t + 0.10 * (t * 9.0 + k as f32 * 2.0).sin(), top.y + (end.y - top.y) * t.powf(0.45), top.z + (end.z - top.z) * t.powf(1.5)) }).collect();
        sheet(b.mesh(if k % 3 == 1 { Surface::Glass } else { Surface::Frame }), 25, 2, true, |i, s| strand[i] + Vec3::X * if s == 0 { -1.0 } else { 1.0 } * (0.10 + 0.13 * m));
    }
    // (a spout of rock, worn hollow)
    lump(b.mesh(Surface::Rock), lip + Vec3::new(0.0, 1.6, -2.3), Vec3::new(4.2, 4.4, 2.5), Quat::IDENTITY, 12, |d| 0.9 + 0.22 * fbm(Vec2::new(d.x * 2.0 + 7.0, d.y * 2.0 + d.z * 3.0), 712));
    for s in [-1.0f32, 1.0] { lump(b.mesh(Surface::Rock), lip + Vec3::new(s * 3.0, -0.2, 0.0), Vec3::new(1.5, 2.6, 1.6), Quat::from_rotation_z(s), 9, |d| 0.85 + 0.3 * fbm(Vec2::new(d.x * 2.0 + s, d.y * 2.0 + d.z * 3.0), 713)) }
    b.boxa(Surface::Glass, lip + Vec3::new(-1.6, -1.9, 0.12), lip + Vec3::new(1.6, 2.6, 0.2));
    lathe(b.mesh(Surface::Glass), Mat4::from_translation(foot), &[(4.4, 0.28), (0.001, 0.30)], 26, false);
    for k in 0..22 {
        let a = k as f32 / 22.0 * TAU;
        let r = 0.5 + 0.35 * hash(k, 3, 711);
        lump(b.mesh(Surface::Stone), foot + Vec3::new(a.cos() * 4.6, a.sin() * 4.6, 0.12), Vec3::new(r, r, r * 0.7), Quat::IDENTITY, 6, |_| 1.0);
    }
    for k in 0..9 { lump(b.mesh(Surface::Frame), foot + Vec3::new(-2.2 + k as f32 * 0.55, 1.0 + hash(k, 4, 711), 0.3), Vec3::new(0.55, 0.5, 0.28), Quat::IDENTITY, 6, |_| 1.0) }
    p.add(b.finish(), Mat4::IDENTITY, false);
    let mut b = Builder::new();
    // crystals out of the walls, coral along the water
    for i in 0..220 {
        let a = hash(i, 1, 710) * TAU;
        let q = Vec2::from_angle(a) * (60.0 + 64.0 * hash(i, 2, 710));
        let z = land.at(q);
        if land.road(q).0 < 6.0 || land.plot(q) < 1.0 { continue }
        if land.slope(q).length() > 0.7 && z > 4.0 && i % 3 == 0 { crystals(&mut b, q.extend(z), 1.8 + 3.0 * hash(i, 3, 710), i) }
        else if (-1.6..0.7).contains(&z) && i % 2 == 0 { coral(&mut b, q.extend(z - 0.2), 1.2 + 1.3 * hash(i, 4, 710), i) }
    }
    for (i, (x, y)) in [(-5.0f32, -112.0f32), (-6.2, -111.0), (5.6, -111.0), (-80.0, 47.0), (80.0, 52.0)].into_iter().enumerate() {
        let c = land.on(Vec2::new(x, y));
        if i % 2 == 0 { barrel(&mut b, c) } else { crate_box(&mut b, c + Vec3::Z * 0.4, 0.8, i as f32) }
    }
    for (x, y, to) in [(-4.0f32, -150.0f32, 1.0f32), (4.0, -138.0, -1.0), (-4.0, -124.0, 1.0), (4.0, -108.0, -1.0), (-4.0, -94.0, 1.0)] {
        shell_lamp(&mut b, land.on(Vec2::new(x, y)), Vec2::X * to);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    for (k, (x, y, turn)) in [(8.0f32, -34.0f32, 0.4f32), (-12.0, 0.0, 2.0), (14.0, 4.0, 1.0)].into_iter().enumerate() {
        p.float(crate::craft::Craft::Dory(k), set(Vec3::new(x, y, 0.0), turn), 5.0);
    }
    boats(p, land, &[(13.0, 5.0, 0.1, 6.5), (27.0, -5.2, 3.0, 7.0)]);
    rocks(p, land, Surface::Rock, 900, 1.2);
    grow(p, land, 2600, 0.34, 0.22, 70.0);
}

// ---- Bellspire ----

/// The tops of the three pillars: middle, how far across from it, height.
pub const SPIRES: [(Vec2, f32, f32); 3] = [(Vec2::new(0.0, -36.0), 44.0, 34.0), (Vec2::new(-104.0, 66.0), 36.0, 46.0), (Vec2::new(78.0, 104.0), 40.0, 58.0)];

/// The ends of the bridge from one pillar to the next, on their tops.
pub fn span(a: usize, c: usize) -> (Vec3, Vec3) {
    let ((p, r, z), (q, s, h)) = (SPIRES[a], SPIRES[c]);
    let d = (q - p).normalize();
    ((p + d * (r - 5.0)).extend(z), (q - d * (s - 5.0)).extend(h))
}

/// A frame with a bell in it.
fn hung(b: &mut Builder, at: Mat4, h: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    for s in [-1.0f32, 1.0] {
        for e in [-1.0f32, 1.0] {
            b.boxr(Surface::Timber, c + q * Vec3::new(s * h * 0.75, e * h * 0.22, h * 0.72), Vec3::new(0.16, 0.16, h * 1.62), q * Quat::from_rotation_x(e * 0.26));
        }
    }
    b.boxr(Surface::Timber, c + q * Vec3::Z * h * 1.48, Vec3::new(h * 1.9, 0.24, 0.24), q);
    bell(b, c + Vec3::Z * h * 1.40, h);
}

pub fn bells(p: &mut Place, land: &Land) {
    let low = Vec2::new(0.0, -130.0);
    // the landing, at the foot
    for (i, (x, y)) in [(-19.0f32, -139.0f32), (-21.0, -121.0), (20.0, -140.0)].into_iter().enumerate() {
        p.add(landmarks::cottage(61 + i as u64 * 7), on(land, x, y, facing(Vec2::new(x, y), low)), true);
    }
    // the town, up on the first
    let mid = SPIRES[0].0;
    let mut n = 0u64;
    for k in 0..11 {
        let a = -FRAC_PI_2 + (k as f32 + 0.5) / 11.0 * TAU;
        let q = mid + Vec2::from_angle(a) * 30.0;
        n += 1;
        let (from, _) = span(0, 1);
        if land.road(q).0 < 7.0 || q.distance(from.truncate()) < 15.0 { continue }
        let mut spec = town::HouseSpec::random(n * 131 + 9);
        (spec.width, spec.depth) = (spec.width.min(8.6), spec.depth.min(8.8));
        (spec.shop, spec.slate) = (n % 3 == 0, true);
        p.add(town::house(&spec), on(land, q.x, q.y, facing(q, mid)), true);
    }
    // the foundry on the second: a long hall with a chimney at each end
    let f = SPIRES[1].0;
    p.add(landmarks::longhouse(21.0, 10.0, 12), on(land, f.x - 9.0, f.y + 17.0, 0.25), true);
    p.add(landmarks::cottage(77), on(land, f.x - 22.0, f.y - 8.0, facing(f + Vec2::new(-22.0, -8.0), f)), true);
    let mut b = Builder::new();
    for (x, y, h) in [(-24.0f32, 12.0f32, 13.0f32), (7.0, 24.0, 10.0)] {
        let c = land.on(f + Vec2::new(x, y));
        lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(2.1, -1.0), (2.0, 0.5), (1.5, 3.0), (1.05, h - 0.8), (1.35, h - 0.5), (1.35, h), (0.9, h)], 16, true);
        b.cyl(Surface::LitGlass, c + Vec3::Z * (h - 0.5), 0.85, 0.2, 12, true);
    }
    // the Great Bell on the third, in a tower open at the top
    let g = land.on(SPIRES[2].0);
    b.boxa(Surface::Stone, g + Vec3::new(-9.0, -9.0, -1.0), g + Vec3::new(9.0, 9.0, 0.30));
    b.boxa(Surface::Stone, g + Vec3::new(-7.6, -7.6, 0.0), g + Vec3::new(7.6, 7.6, 0.62));
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        // four legs, leaning in, with bands
        for i in 0..13 {
            let (z, off) = (0.6 + i as f32 * 2.0, 5.4 - i as f32 * 0.11);
            let half = 1.45 - i as f32 * 0.035;
            b.boxa(if i % 4 == 3 { Surface::PaleStone } else { Surface::Stone }, g + Vec3::new(x * off - half, y * off - half, z), g + Vec3::new(x * off + half, y * off + half, z + 2.0));
        }
    }
    for q in [0.0f32, FRAC_PI_2, PI, -FRAC_PI_2].map(Quat::from_rotation_z) {
        // round arches between the legs, low and high
        for (z, r) in [(6.5f32, 3.6f32), (21.0, 3.1)] {
            for i in 0..9 {
                let a = (i as f32 + 0.5) / 9.0 * PI;
                b.boxr(Surface::PaleStone, g + q * Vec3::new(a.cos() * (r + 0.4), -5.0, z + a.sin() * (r + 0.4)), Vec3::new(1.5, 1.5, 0.95), q * Quat::from_rotation_y(FRAC_PI_2 - a));
            }
            b.boxr(Surface::Stone, g + q * Vec3::new(0.0, -5.0, z + r + 1.8), Vec3::new(9.0, 1.7, 1.4), q);
        }
        b.boxr(Surface::Frame, g + q * Vec3::new(0.0, -5.6, 27.0), Vec3::new(12.6, 1.6, 0.8), q);
        for i in 0..7 {
            b.boxr(Surface::PaleStone, g + q * Vec3::new(-5.4 + i as f32 * 1.8, -6.0, 27.9), Vec3::new(0.9, 0.7, 1.1), q);
        }
    }
    b.boxa(Surface::Timber, g + Vec3::new(-5.4, -0.5, 24.6), g + Vec3::new(5.4, 0.5, 25.6));
    bell(&mut b, g + Vec3::Z * 24.6, 8.4);
    landmarks::hip_roof(&mut b, g, 11.5, 11.5, 27.4, 8.5, 1.3, Surface::Slate);
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(g + Vec3::Z * 35.4), &[(0.35, 0.0), (0.15, 0.6), (0.55, 1.2), (0.15, 1.9), (0.05, 3.6), (0.001, 3.8)], 12, false);
    // the stone bridge, from the town up to the foundry
    let (a, c) = span(0, 1);
    let (d, long) = ((c - a).normalize(), a.distance(c));
    let q = Quat::from_rotation_arc(Vec3::X, Vec3::new(d.x, d.y, 0.0).normalize()) * Quat::from_rotation_y(-d.z.asin());
    let at = |t: f32| a + (c - a) * t;
    b.boxr(Surface::Stone, at(0.5) - Vec3::Z * 0.52, Vec3::new(long + 1.6, 4.6, 1.1), q);
    for s in [-1.0f32, 1.0] {
        b.boxr(Surface::PaleStone, at(0.5) + q * Vec3::new(0.0, s * 2.15, 0.55), Vec3::new(long - 0.4, 0.42, 1.0), q);
        for i in 0..=8 {
            let l = at(i as f32 / 8.0) + q * Vec3::new(0.0, s * 2.15, 1.05);
            b.boxr(Surface::Stone, l, Vec3::new(0.7, 0.62, 1.0), Quat::from_rotation_z(d.y.atan2(d.x)));
            if i % 2 == 1 { b.boxr(Surface::LitGlass, l + Vec3::Z * 0.75, Vec3::splat(0.36), q); b.cone(Surface::Iron, l + Vec3::Z * 0.93, 0.34, 0.3, 4) }
        }
    }
    // (its three arches, standing in the sea)
    let flat = Quat::from_rotation_z(d.y.atan2(d.x));
    for k in 0..3 {
        let (t0, t1) = (0.13 + k as f32 * 0.247, 0.13 + (k + 1) as f32 * 0.247);
        let r = (t1 - t0) * long * 0.5 - 1.0;
        let m = at((t0 + t1) / 2.0);
        let spring = m.z - 2.0 - r;
        for i in 0..14 {
            let x = -r + (i as f32 + 0.5) * r / 7.0;
            let under = spring + (r * r - x * x).max(0.0).sqrt();
            let over = at((t0 + t1) / 2.0 + x / long).z - 0.9;
            b.boxr(Surface::Stone, Vec3::new(m.x, m.y, (under + over) / 2.0) + flat * Vec3::X * x, Vec3::new(r / 7.0 + 0.02, 4.0, over - under), flat);
        }
    }
    for k in 0..=3 {
        let m = at(0.13 + k as f32 * 0.247);
        let foot = land.at(m.truncate()).max(-14.0) - 2.0;
        b.boxr(Surface::Stone, Vec3::new(m.x, m.y, (m.z - 0.9 + foot) / 2.0), Vec3::new(2.4, 4.0, m.z - 0.9 - foot), flat);
        b.boxr(Surface::PaleStone, Vec3::new(m.x, m.y, m.z - 1.2 - (m.z - foot) * 0.28), Vec3::new(2.9, 4.5, 0.6), flat);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.seen();
    // the rope bridge, from the foundry to the Great Bell
    let (a, c) = span(1, 2);
    // (from the very edges, or it would run into the ground on the way down)
    let edge = |from: Vec3, to: Vec3| {
        let d = (to - from).truncate().normalize();
        let far = (0..80).map(|k| k as f32 * 0.25).find(|k| land.at(from.truncate() + d * *k) < from.z - 0.35).unwrap_or(0.0);
        (from.truncate() + d * (far - 0.4)).extend(from.z)
    };
    let (a, c) = (edge(a, c), edge(c, a));
    let (d, long) = ((c - a).truncate().normalize(), a.truncate().distance(c.truncate()));
    let turn = Quat::from_rotation_z(d.y.atan2(d.x));
    let side = Vec3::new(-d.y, d.x, 0.0);
    let hang = |t: f32| a + (c - a) * t - Vec3::Z * 22.0 * t * (1.0 - t) + Vec3::Z * 0.03;
    let mut b = Builder::new();
    let planks = (long / 0.55) as i32;
    for i in 0..=planks {
        let t = i as f32 / planks as f32;
        let lean = (hang((t + 0.01).min(1.0)) - hang((t - 0.01).max(0.0))).normalize();
        b.boxr(Surface::Door, hang(t) - Vec3::Z * 0.06, Vec3::new(0.50, 2.5 + 0.2 * hash(i, 1, 720), 0.11), turn * Quat::from_rotation_y(-lean.z.asin()));
    }
    for (e, w) in [(a, -1.0f32), (c, 1.0)] {
        for s in [-1.0f32, 1.0] {
            let at = e + side * s * 2.0 + d.extend(0.0) * w * 0.6;
            b.boxr(Surface::Stone, at + Vec3::Z * 0.2, Vec3::new(1.1, 1.1, 1.4), turn);
            b.cyl(Surface::Timber, at - Vec3::Z * 0.5, 0.27, 4.9, 10, true);
        }
        b.boxr(Surface::Timber, e + d.extend(0.0) * w * 0.6 + Vec3::Z * 4.1, Vec3::new(0.35, 4.6, 0.35), turn);
        bell(&mut b, e + d.extend(0.0) * w * 0.6 + Vec3::Z * 3.95, 0.75);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    let mut b = Builder::new();
    for s in [-1.0f32, 1.0] {
        let line = |t: f32| hang(t) + side * s * 1.35 + Vec3::Z * (1.05 + 3.2 * (2.0 * t - 1.0).powi(8));
        rope(&mut b, &(0..=60).map(|i| line(i as f32 / 60.0)).collect::<Vec<_>>(), 0.06);
        rope(&mut b, &(0..=60).map(|i| hang(i as f32 / 60.0) + side * s * 1.25 - Vec3::Z * 0.1).collect::<Vec<_>>(), 0.05);
        for i in 1..56 {
            let t = i as f32 / 56.0;
            b.boxr(Surface::Thatch, (line(t) + hang(t) + side * s * 1.25) / 2.0, Vec3::new(0.04, 0.04, line(t).z - hang(t).z), turn);
            // little flags, all the way over
            let f = line(t) + side * s * 0.03 - Vec3::Z * 0.28;
            b.boxr([Surface::Awning, Surface::Shutter, Surface::Terracotta, Surface::Gold][i as usize % 4], f, Vec3::new(0.5, 0.02, 0.42), turn * Quat::from_rotation_y(0.12 * (i as f32 * 2.1).sin()));
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, false);
    // bells waiting to be sent out, in rows; and flags strung over the town
    let mut b = Builder::new();
    for (i, (x, y, h)) in [(6.0f32, -4.0f32, 1.5f32), (9.0, -8.0, 1.2), (4.0, 5.0, 1.9), (10.0, 12.0, 1.0), (-8.0, -14.0, 1.4), (-3.0, -19.0, 1.1)].into_iter().enumerate() {
        hung(&mut b, on(land, f.x + x, f.y + y, i as f32 * 0.7), h);
    }
    for (x, y, h) in [(-7.0f32, -122.0f32, 1.3f32), (7.5, -118.0, 1.0)] {
        hung(&mut b, on(land, x, y, 0.4), h);
    }
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU;
        let (s, e) = (mid.extend(SPIRES[0].2 + 7.5), (mid + Vec2::from_angle(a) * 23.0).extend(SPIRES[0].2 + 5.4));
        let line: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; s + (e - s) * t - Vec3::Z * 5.0 * t * (1.0 - t) }).collect();
        rope(&mut b, &line, 0.03);
        for (i, q) in line.iter().enumerate().skip(1).take(15) {
            b.boxr([Surface::Awning, Surface::Shutter, Surface::Terracotta, Surface::Gold][(i + k) % 4], *q - Vec3::Z * 0.28, Vec3::new(0.55, 0.02, 0.5), Quat::from_rotation_z(a));
        }
        b.cyl(Surface::Timber, land.on(e.truncate()) - Vec3::Z * 0.3, 0.13, 5.8, 8, true);
    }
    // the town's own bell, on a stone in the middle
    let c = land.on(mid);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(3.4, -0.4), (3.4, 0.28), (2.6, 0.30), (2.6, 0.58), (0.001, 0.6)], 8, false);
    b.cyl(Surface::Timber, c, 0.2, 7.8, 10, true);
    hung(&mut b, Mat4::from_translation(c + Vec3::new(0.0, -1.2, 0.58)), 1.7);
    p.add(b.finish(), Mat4::IDENTITY, true);
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (26.0, -5.2, 3.0, 6.5), (37.0, 5.4, 0.1, 7.5)]);
    rocks(p, land, Surface::Rock, 1500, 1.6);
    grow(p, land, 1500, 0.10, 0.10, 70.0);
    for i in 0..900 {
        let q = (Vec2::new(hash(i, 1, 721), hash(i, 2, 721)) - 0.5) * 400.0;
        if land.at(q) > 12.0 && land.slope(q).length() < 0.5 && land.plot(q) > -7.0 && land.road(q).0 > 6.0 && [span(0, 1).0, span(0, 1).1, span(1, 2).0, span(1, 2).1].iter().all(|e| e.truncate().distance(q) > 9.0) && i % 3 == 0 {
            p.pines.push(set(land.on(q) - Vec3::Z * 0.3, i as f32) * Mat4::from_scale(Vec3::splat(6.0 + 5.0 * hash(i, 3, 721))));
            p.post(land.on(q), 0.25, 3.0);
        }
    }
}

// ---- Brinefield ----

/// The pans: how big one is, and how many there are each way from the road (across, along).
pub const PAN: Vec2 = Vec2::new(30.0, 24.0);
const PANS: Vec2 = Vec2::new(150.0, 72.0);

/// Which pan a place is in, and how far in from its bank (nothing outside the pans).
pub fn pan(p: Vec2) -> Option<((i32, i32), f32)> {
    let q = p - Vec2::new(0.0, 6.0);
    if q.x.abs() > PANS.x + 5.0 || q.x.abs() < 5.0 || q.y.abs() > PANS.y {
        return None;
    }
    let g = Vec2::new((q.x.abs() - 5.0) / PAN.x, (q.y + PANS.y) / PAN.y);
    let i = g.floor();
    let e = ((g - i - 0.5).abs() * -1.0 + 0.5) * PAN;
    Some(((i.x as i32 * q.x.signum() as i32 + if q.x < 0.0 { -1 } else { 0 }, i.y as i32), e.min_element()))
}

/// How high the pans stand: each row a hand higher than the last, so the brine runs down them.
pub fn pan_height(row: i32) -> f32 {
    2.7 + row as f32 * 0.42
}

/// What's in a pan: 0 fresh from the sea, 1 turning green, 2 pink, 3 nearly dry, 4 all salt.
pub fn brine(i: (i32, i32)) -> usize {
    ((5 - i.1).max(0) as f32 * 0.72 + hash(i.0, i.1, 730) * 1.5) as usize % 5
}

pub fn brinefield(p: &mut Place, land: &Land) {
    let mid = Vec2::new(0.0, -166.0);
    for (i, (x, y)) in [(-19.0f32, -178.0f32), (-22.0, -158.0), (20.0, -179.0), (23.0, -157.0), (-14.0, -141.0), (15.0, -140.0)].into_iter().enumerate() {
        let c = Vec2::new(x, y);
        // (houses side by side with the fish folk's)
        if i % 2 == 0 {
            p.add(landmarks::island_house(8.0, 7.4, 131 + i as u64 * 11), on(land, x, y, facing(c, mid)), true);
        } else {
            let mut b = Builder::new();
            shell_house(&mut b, on(land, x, y, facing(c, mid)), 3.9, 40 + i as u32);
            p.add(b.finish(), Mat4::IDENTITY, true);
        }
    }
    // the White Hall, on its hill
    p.add(landmarks::domed_temple(8, 1.0), on(land, 0.0, 156.0, 0.0), true);
    for (x, y, t) in [(-172.0f32, -34.0f32, 0.4f32), (172.0, 10.0, -0.4), (-170.0, 66.0, 0.9), (170.0, 84.0, 0.2)] {
        p.add(landmarks::windmill((x + y) as i64 as u64 % 9 + 2), on(land, x, y, t) * Mat4::from_scale(Vec3::splat(0.72)), true);
    }
    let mut b = Builder::new();
    let salt = |b: &mut Builder, c: Vec3, r: f32, k: i32| {
        let h = r * 0.72;
        let line: Vec<(f32, f32)> = (0..9).map(|i| { let t = i as f32 / 8.0; (r * (1.0 - t).powf(0.92) + 0.001, h * t.powf(0.95) - 0.12) }).collect();
        sheet(b.mesh(Surface::Snow), 9, 25, false, |i, j| {
            let a = (j % 24) as f32 / 24.0 * TAU;
            let w = 1.0 + 0.10 * (hash(k, j as i32 % 24, 731) - 0.5) + 0.05 * (a * 3.0 + k as f32).sin();
            c + Vec3::new(a.cos() * line[i].0 * w, a.sin() * line[i].0 * w, line[i].1)
        });
    };
    // the great heaps on the drying ground
    for (i, (x, y, r)) in [(-38.0f32, -92.0f32, 8.5f32), (-60.0, -96.0, 10.5), (-84.0, -90.0, 7.5), (42.0, -94.0, 9.5), (66.0, -90.0, 11.5), (92.0, -94.0, 8.0), (-106.0, -98.0, 9.0), (114.0, -90.0, 7.0)].into_iter().enumerate() {
        let c = land.on(Vec2::new(x, y));
        salt(&mut b, c - Vec3::Z * 0.2, r, i as i32);
        // a plank up it, a barrow at its foot
        let h = r * 0.72;
        let q = Quat::from_rotation_z(-FRAC_PI_2) * Quat::from_rotation_y((h / r).atan() * -1.0);
        b.boxr(Surface::Door, c + Vec3::new(0.0, -r * 0.55, h * 0.47), Vec3::new(r * 1.18, 0.7, 0.08), q * Quat::from_rotation_z(PI));
        let w = c + Vec3::new(2.4, -r - 1.2, 0.0);
        b.boxr(Surface::Door, w + Vec3::Z * 0.62, Vec3::new(0.95, 1.4, 0.45), Quat::from_rotation_z(i as f32 * 0.4));
        salt(&mut b, w + Vec3::Z * 0.86, 0.48, i as i32 + 20);
        plate(&mut b, Surface::Timber, w + Vec3::new(0.0, -0.75, 0.32), 0.32, Quat::from_rotation_z(FRAC_PI_2), 0.08);
        for s in [-0.35f32, 0.35] { b.boxr(Surface::Timber, w + Vec3::new(s, 1.0, 0.5), Vec3::new(0.06, 1.3, 0.06), Quat::IDENTITY) }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.seen();
    // the pans themselves
    let (mut b, mut banks) = (Builder::new(), Builder::new());
    let looks = [Surface::Shutter, Surface::Gold, Surface::Plaster, Surface::Plaster, Surface::Snow];
    for s in [-1.0f32, 1.0] {
        for x in 0..5 {
            for y in 0..6 {
                let i = (if s > 0.0 { x } else { -x - 1 }, y);
                let c = Vec2::new(s * (5.0 + (x as f32 + 0.5) * PAN.x), 6.0 - PANS.y + (y as f32 + 0.5) * PAN.y);
                let z = pan_height(y);
                let what = brine(i);
                let (hw, hd) = (PAN.x / 2.0 - 1.5, PAN.y / 2.0 - 1.5);
                b.boxa(looks[what], Vec3::new(c.x - hw, c.y - hd, z - 0.3), Vec3::new(c.x + hw, c.y + hd, z + 0.06 + 0.02 * (what == 4) as i32 as f32));
                // clay banks, white along the edge with dried salt
                for (o, size) in [(Vec2::new(0.0, hd + 0.4), Vec2::new(PAN.x, 0.8)), (Vec2::new(0.0, -hd - 0.4), Vec2::new(PAN.x, 0.8)), (Vec2::new(hw + 0.4, 0.0), Vec2::new(0.8, PAN.y)), (Vec2::new(-hw - 0.4, 0.0), Vec2::new(0.8, PAN.y))] {
                    banks.boxa(Surface::Stone, (c + o - size / 2.0).extend(z - 0.5), (c + o + size / 2.0).extend(z + 0.24));
                    let k = size * 0.5 - Vec2::splat(0.12);
                    b.boxa(Surface::Snow, (c + o - k).extend(z), (c + o + k).extend(z + 0.27));
                }
                // raked into little cones, or a sluice, or a rake left standing
                if what >= 3 {
                    for k in 0..if what == 4 { 9 } else { 4 } {
                        let q = c + (Vec2::new(hash(k, x * 7 + y, 732), hash(k, x * 7 + y + 50 * (s > 0.0) as i32, 733)) - 0.5) * Vec2::new(hw, hd) * 1.7;
                        salt(&mut banks, q.extend(z + 0.10), 0.8 + 0.7 * hash(k, y, 734), k);
                    }
                }
                if y < 5 {
                    let g = c + Vec2::new(hw * 0.5 * if y % 2 == 0 { 1.0 } else { -1.0 }, hd + 1.5);
                    for e in [-0.7f32, 0.7] { banks.boxa(Surface::Timber, g.extend(z - 0.2) + Vec3::new(e - 0.09, -0.09, 0.0), g.extend(z + 1.5) + Vec3::new(e + 0.09, 0.09, 0.0)) }
                    banks.boxa(Surface::Door, g.extend(z) + Vec3::new(-0.65, -0.05, 0.1), g.extend(z) + Vec3::new(0.65, 0.05, 0.95));
                    banks.boxa(Surface::Timber, g.extend(z + 1.4) + Vec3::new(-0.95, -0.1, 0.0), g.extend(z + 1.55) + Vec3::new(0.95, 0.1, 0.0));
                }
                if (x + y) % 3 == 0 {
                    let q = c + Vec2::new(-hw + 0.2, hd * 0.3);
                    banks.boxr(Surface::Timber, q.extend(z + 0.95), Vec3::new(0.06, 0.06, 2.1), Quat::from_rotation_y(0.25));
                    banks.boxr(Surface::Timber, q.extend(z + 1.95) + Vec3::X * 0.26, Vec3::new(0.10, 1.1, 0.10), Quat::IDENTITY);
                }
            }
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, false);
    p.add(banks.finish(), Mat4::IDENTITY, true);
    village(p, land, mid, 12.0);
    // lamps up to the hall, and blocks of salt cut and stacked
    let mut b = Builder::new();
    for k in 0..11 {
        let y = -112.0 + k as f32 * 24.0;
        if (-70.0..80.0).contains(&y) { continue }
        for s in [-1.0f32, 1.0] { shell_lamp(&mut b, land.on(Vec2::new(s * 4.6, y)), Vec2::X * -s) }
    }
    for k in 0..26 {
        let q = Vec2::new((hash(k, 1, 735) - 0.5) * 120.0, -112.0 - hash(k, 2, 735) * 10.0);
        if q.x.abs() < 10.0 || land.plot(q) < 6.0 { continue }
        let c = land.on(q);
        for j in 0..3 { b.boxr(Surface::Snow, c + Vec3::new((j % 2) as f32 * 1.3 - 0.4, 0.0, 0.35 + (j / 2) as f32 * 0.72), Vec3::new(1.15, 0.8, 0.7), Quat::from_rotation_z(k as f32)) }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (27.0, -5.2, 3.0, 7.5), (38.0, 5.5, 0.0, 6.0)]);
    rocks(p, land, Surface::PaleStone, 500, 1.0);
    grow(p, land, 1500, 0.18, 0.05, 30.0);
}

// ---- Ribhaven ----

/// The great beast's back: how high its spine is over the street, how far out its ribs stand, going up the street.
fn cage(t: f32) -> (f32, f32) {
    let k = (t * PI * 0.92 + 0.22).sin().max(0.0).powf(0.7);
    (9.0 + 15.0 * k, 8.0 + 14.0 * k)
}

const BACK: (f32, f32) = (-150.0, 92.0);

pub fn ribhaven(p: &mut Place, land: &Land) {
    let mut b = Builder::new();
    let n = 19;
    let spine = |t: f32| { let y = BACK.0 + (BACK.1 - BACK.0) * t; let q = Vec2::new(land.isle.street(y), y); q.extend(land.at(q) + cage(t).0) };
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let c = spine(t);
        let (tall, wide) = cage(t);
        let broken = matches!(k, 3 | 11 | 16);
        for s in [-1.0f32, 1.0] {
            // out from the spine, round and down, to a point in the sand
            let foot = Vec2::new(c.x + s * wide, c.y - 1.5);
            let floor = land.at(foot) - 1.6;
            let cut = if broken && (s > 0.0) == (k % 2 == 1) { 0.62 } else { 1.0 };
            let line: Vec<Vec3> = (0..=16).map(|i| {
                let a = i as f32 / 16.0 * cut * FRAC_PI_2 * 1.12;
                Vec3::new(c.x + s * wide * 1.06 * a.sin().max(0.0).powf(0.85) - s * wide * 0.10 * crate::land::smooth(1.3, 1.76, a), c.y - 2.4 * (i as f32 / 16.0), floor + (c.z - floor) * a.cos().max(0.0).powf(0.75) - 0.02 * tall * i as f32 / 16.0)
            }).collect();
            crate::bones::rib(&mut b, &line, 0.55 + tall / 40.0, k * 2 + (s > 0.0) as i32);
        }
        // the bones of the back, each with its spur
        let ahead = (spine((t + 0.02).min(1.0)) - spine((t - 0.02).max(0.0))).normalize();
        let q = Quat::from_rotation_arc(Vec3::Y, ahead);
        let big = 0.75 + tall / 24.0;
        crate::bones::vertebra(&mut b, c, q, big, k);
    }
    // the tail, dropping away into the shallows
    let mut at = spine(0.0);
    for k in 0..16 {
        let next = at + Vec3::new(1.2 * (k as f32 * 0.5).sin() + 1.3, -3.7 + 0.08 * k as f32, 0.0);
        let z = (land.at(next.truncate()).max(-2.4) + 0.5).max(at.z - 1.9);
        let next = next.truncate().extend(z);
        let big = 1.05 - k as f32 * 0.05;
        crate::bones::vertebra(&mut b, (at + next) / 2.0, Quat::from_rotation_arc(Vec3::NEG_Y, (next - at).normalize()), big * 0.62, k);
        at = next;
    }
    // the skull at the head of the street, its jaws open: you walk in between the teeth
    let c = land.on(Vec2::new(land.isle.street(140.0), 140.0));
    let up = Quat::from_rotation_x(0.10);
    // (the roof of it, from its back down over the brow to the nose, hollow underneath)
    let dome = |out: f32| move |i: usize, j: usize| {
        let (v, a) = (i as f32 / 20.0, j as f32 / 30.0 * PI);
        // along it: the back of the head at +y, the snout at -y
        let y = 25.0 - 56.0 * v;
        let wide = (12.5 * (1.0 - (v * 1.08 - 0.32).powi(2) * 1.25).max(0.02).powf(0.5) - 3.2 * crate::land::smooth(0.45, 0.75, v)).max(0.3) * out;
        let high = (13.0 * (1.0 - (v * 1.15 - 0.30).powi(2) * 1.35).max(0.02).powf(0.55) - 3.0 * crate::land::smooth(0.42, 0.7, v)).max(0.4) * out;
        let (x, z) = (a.cos() * wide, a.sin().max(0.0).powf(0.85) * high);
        // the eyes, and the holes of the nose
        let dent = |c: Vec2, r: f32| (-(Vec2::new(v, a.min(PI - a)) - c).length_squared() / (r * r)).exp();
        let k = 1.0 - 0.52 * dent(Vec2::new(0.50, 0.62), 0.085) + 0.13 * dent(Vec2::new(0.42, 0.95), 0.10) - 0.30 * dent(Vec2::new(0.86, 1.12), 0.05);
        c + up * Vec3::new(x * k, y, 7.0 + z * k)
    };
    sheet(b.mesh(Surface::Snow), 21, 31, false, |i, j| dome(1.0)(20 - i, j));
    sheet(b.mesh(Surface::Snow), 21, 31, false, |i, j| dome(0.93)(i, j));
    for s in [-1.0f32, 1.0] {
        // cheekbones down to the hinge, and the lower jaw lying in the sand
        let e = |x: f32, y: f32, z: f32| c + Vec3::new(s * x, y, z);
        tube(b.mesh(Surface::Snow), &[e(12.0, 14.0, 11.0), e(13.6, 17.0, 6.0), e(13.2, 19.0, 1.0), e(12.6, 19.5, -1.5)], |v| 2.0 - 0.5 * v, 10);
        tube(b.mesh(Surface::Snow), &[e(12.8, 20.0, 0.0), e(13.0, 8.0, 0.5), e(11.8, -6.0, 0.6), e(8.8, -20.0, 0.7), e(5.0, -29.0, 0.8)], |v| 1.7 - 0.5 * v, 10);
        tube(b.mesh(Surface::Snow), &[e(11.2, 2.0, 11.6), e(13.8, 6.0, 9.4), e(13.4, 14.0, 8.5)], |_| 0.95, 8);
        for k in 0..8 {
            let v = k as f32 / 7.0;
            // teeth above and below
            let q = Vec3::new(8.9 - 3.6 * v * v, 0.0 - 26.0 * v, 0.0);
            let long = 2.2 + 1.6 * (v * 2.6).sin().abs() + if k == 6 { 2.4 } else { 0.0 };
            let root = c + up * Vec3::new(s * q.x, q.y, 7.3);
            tube(b.mesh(Surface::Snow), &[root, root - Vec3::Z * long * 0.5 + Vec3::new(s * 0.2, 0.1, 0.0), root + Vec3::new(0.0, 0.5, -long)], |t| 0.72 * (1.0 - t) + 0.05, 8);
            if k % 2 == 1 {
                let l = e(12.2 - 5.5 * v * v, 2.0 - 27.0 * v, 1.2);
                tube(b.mesh(Surface::Snow), &[l, l + Vec3::Z * 1.2, l + Vec3::new(-s * 0.25, 0.4, 2.5)], |t| 0.6 * (1.0 - t) + 0.05, 7);
            }
        }
    }
    // its horns, cracks in its brow, and lamps deep in its eyes
    crate::bones::horns(&mut b, c + up * Vec3::new(0.0, 9.0, 16.5), 7.5, 30.0, 2.3);
    for k in 0..7i32 {
        let (mut v, mut a) = (0.10 + 0.13 * k as f32, 0.7 + 1.7 * hash(k, 1, 892));
        let line: Vec<Vec3> = (0..9).map(|j| { let w = v * 1.0; v = (v + 0.030 * (hash(k, j + 2, 893) - 0.25)).min(0.97); a += 0.13 * (hash(k, j + 2, 894) - 0.42); let (i, l) = (w * 20.0, a / PI * 30.0); dome(1.004)(i as usize, l as usize).lerp(dome(1.004)(i as usize + 1, l as usize + 1), i.fract() * 0.5 + l.fract() * 0.5) }).collect();
        crate::bones::crack(&mut b, &line, 0.13);
    }
    for s in [-1.0f32, 1.0] { glow(&mut b, c + up * Vec3::new(s * 5.2, -3.0, 12.5), Vec3::splat(0.75)) }
    for s in [-1.0f32, 1.0] { crate::bones::arm(&mut b, land, spine(0.92) + Vec3::new(s * (cage(0.92).1 + 5.0), 0.0, -4.0), s) }
    for (k, (x, y, a, size)) in [(-104.0f32, -96.0f32, 0.7f32, 34.0f32), (112.0, -62.0, 2.3, 42.0), (-128.0, 10.0, -0.5, 26.0), (98.0, 150.0, 0.4, 30.0), (-96.0, 132.0, 2.6, 36.0), (62.0, -150.0, 1.2, 18.0)].into_iter().enumerate() { crate::bones::lesser(&mut b, land, Vec2::new(x, y), a, size, k as i32) }
    crate::bones::gate(&mut b, land.on(Vec2::new(0.0, -176.0)));
    p.add(b.finish(), Mat4::IDENTITY, true);
    // houses down both sides, under the ribs
    let mut k = 0u64;
    for i in 0..8 {
        let y = -128.0 + i as f32 * 27.0;
        let x = land.isle.street(y);
        let t = (y - BACK.0) / (BACK.1 - BACK.0);
        for s in [-1.0f32, 1.0] {
            k += 1;
            let q = Vec2::new(x + s * (cage(t).1 + 7.5), y + s * 3.0);
            let turn = if s > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
            if land.inland(q) < 10.0 { continue }
            if k % 5 == 3 { p.add(landmarks::yurt(4.2, k), on(land, q.x, q.y, turn), true) } else { p.add(landmarks::desert_house(8.0 + (k % 3) as f32, 7.6, k * 13 + 2), on(land, q.x, q.y, turn), true) }
        }
    }
    p.seen();
    let mut b = Builder::new();
    for i in 0..15 {
        let y = -136.0 + i as f32 * 14.0;
        let x = land.isle.street(y);
        let t = ((y - BACK.0) / (BACK.1 - BACK.0)).clamp(0.0, 1.0);
        let c = land.on(Vec2::new(x, y));
        // cloth slung between the ribs for shade, lanterns under the spine
        if i % 2 == 0 && t < 0.96 {
            let (w, z) = (cage(t).1 * 0.72, cage(t).0 * 0.62);
            let s = [Surface::Awning, Surface::Shutter, Surface::Terracotta][i as usize / 2 % 3];
            sheet(b.mesh(s), 7, 9, true, |r, q| {
                let (u, v) = (q as f32 / 8.0 * 2.0 - 1.0, r as f32 / 6.0);
                c + Vec3::new(u * w, (v - 0.5) * 6.2 * (0.72 + 0.28 * u * u), z - 1.9 * (1.0 - u * u) + 0.25 * (v * 9.0 + u * 3.0).sin())
            });
        }
        let top = c.z + cage(t).0 - 0.8;
        let drop = 3.0 + 1.6 * hash(i, 1, 740);
        b.boxa(Surface::Thatch, Vec3::new(x - 0.03, y - 0.03, top - drop), Vec3::new(x + 0.03, y + 0.03, top));
        glow(&mut b, Vec3::new(x, y, top - drop - 0.35), Vec3::new(0.42, 0.42, 0.5));
        // stalls and goods by the feet of the ribs
        for s in [-1.0f32, 1.0] {
            let q = Vec2::new(x + s * (cage(t).1 - 3.2), y + 6.0);
            let g = land.on(q);
            match (i + (s > 0.0) as i32) % 4 {
                0 => { for (dx, dy) in [(-1.0f32, -1.6f32), (1.0, -1.6), (-1.0, 1.6), (1.0, 1.6)] { b.boxa(Surface::Timber, g + Vec3::new(dx - 0.06, dy - 0.06, -0.3), g + Vec3::new(dx + 0.06, dy + 0.06, 2.3)) }
                    b.boxr(Surface::Awning, g + Vec3::Z * 2.45, Vec3::new(2.9, 4.0, 0.05), Quat::from_rotation_y(s * 0.2));
                    b.boxa(Surface::Door, g + Vec3::new(-0.6, -1.5, 0.0), g + Vec3::new(0.6, 1.5, 0.88));
                    for j in 0..5 { b.boxr([Surface::Gold, Surface::Terracotta, Surface::Shutter][j % 3], g + Vec3::new(0.1, -1.2 + j as f32 * 0.6, 1.03), Vec3::new(0.7, 0.42, 0.3), Quat::from_rotation_z(j as f32 * 0.3)) } }
                1 => { barrel(&mut b, g); barrel(&mut b, land.on(q + Vec2::new(0.9, 0.3))) }
                2 => { crate_box(&mut b, g + Vec3::Z * 0.45, 0.9, i as f32); crate_box(&mut b, g + Vec3::new(0.1, 0.2, 1.2), 0.65, 1.0) }
                _ => { for j in 0..3 { let o = land.on(q + Vec2::from_angle(j as f32 * 2.1) * 0.7); lathe(b.mesh(Surface::Terracotta), Mat4::from_translation(o), &[(0.2, 0.0), (0.42, 0.3), (0.40, 0.6), (0.18, 0.85), (0.24, 0.95)], 12, true) } }
            }
        }
    }
    // the lamp in the skull that never goes out
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(2.2, -0.4), (2.2, 0.3), (1.2, 0.35), (0.7, 1.1), (1.1, 1.35), (1.1, 1.5), (0.001, 1.5)], 16, false);
    b.cyl(Surface::LitGlass, c + Vec3::Z * 1.5, 0.75, 0.55, 12, true);
    p.add(b.finish(), Mat4::IDENTITY, true);
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (26.0, -5.4, 3.0, 7.5)]);
    rocks(p, land, Surface::Rock, 500, 1.0);
    grow(p, land, 1700, 0.26, 0.0, 24.0);
}

/// How the ground of Ribhaven rolls: dunes, long ones across the wind.
pub fn dunes(p: Vec2) -> f32 {
    let w = (p.x * 0.35 + p.y) / 46.0 + (fbm(p / 60.0, 1207) - 0.5) * 2.2;
    let k = w - w.floor();
    if k < 0.72 { crate::land::smooth(0.0, 0.72, k) } else { crate::land::smooth(1.0, 0.72, k) }
}
