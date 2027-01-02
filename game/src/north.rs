//! The North Sea's isles round Frostbite (Jacob, Jan 1, 2027: "work on the next sea", "Make the same amount of islands as the rest of them, too",
//! "put them through Blender and make them look nice"): sixteen under snow, every one known for something else. They're laid out as the West
//! Sea's are (`west.rs` hands over to here for all of them); Frostbite's own shape and villages are in `frost.rs`. What stands about on them is
//! from Blender (`blender/frost.py`).

use crate::isles::Kind as K;
use crate::land::{fbm, hash, noise, smooth, Land};
use crate::place::Place;
use crate::settle::{facing, set};
use crate::sky::{glow, lathe, lump, plate, rope, rope_bridge, tube};
use crate::south::{hill, TOWN};
use crate::towns::{house, lamp, pole, seat, stall, Style};
use crate::west::{beds, rock};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use hearth_render::Vertex;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const ONE: [f32; 3] = [1.0; 3];
/// The middle of what each is known for.
pub const HALL: Vec2 = Vec2::new(0.0, 84.0);
pub const LAKE: (Vec2, f32) = (Vec2::new(0.0, 92.0), 46.0);

pub fn mine(k: K) -> bool {
    k == K::Frost || matches!(k, K::Hearth | K::Glimmer | K::Tusk | K::Kettle | K::Wake | K::Lamps | K::Aurora | K::Anvil | K::Skate | K::Rime | K::Falls | K::Tallow | K::Globe | K::Fjord | K::Sledge | K::Stones)
}

pub fn wide(k: K) -> f32 {
    match k { K::Hearth => 274.0, K::Glimmer => 258.0, K::Tusk => 286.0, K::Kettle => 262.0, K::Wake => 256.0, K::Lamps => 280.0, K::Aurora => 266.0, K::Anvil => 290.0, K::Skate => 276.0, K::Rime => 250.0, K::Falls => 278.0, K::Tallow => 254.0, K::Globe => 260.0, K::Fjord => 290.0, K::Sledge => 282.0, _ => 264.0 }
}

/// What's on top of the beach.
pub fn height(k: K, p: Vec2, d: f32, way: f32) -> f32 {
    let inside = |a: f32, b: f32| smooth(a, b, d);
    let v = Vec2::new;
    let soft = smooth(8.0, 40.0, way);
    let drift = fbm(p / 40.0, 7000 + k as u32);
    match k {
        K::Hearth => inside(12.0, 70.0) * (4.0 + 4.0 * drift + 15.0 * hill(p, v(-140.0, 130.0), 84.0) + 12.0 * hill(p, v(136.0, 150.0), 80.0)),
        K::Glimmer => { let e = (p.distance(v(0.0, 92.0)) - 44.0).min(way - 10.0) + (fbm(p / 24.0, 7011) - 0.5) * 12.0; inside(12.0, 60.0) * (4.0 + 3.0 * drift) + inside(34.0, 80.0) * smooth(-40.0, 10.0, p.y) * beds(e, &[(0.0, 9.0), (9.0, 11.0)]) }
        K::Tusk => inside(14.0, 80.0) * (4.0 + 5.0 * drift + soft * 3.0 * crate::west::dunes(p, 60.0, 7020)),
        K::Kettle => { let e = p.y - 30.0 + (fbm(p / 34.0, 7031) - 0.5) * 40.0; inside(12.0, 60.0) * (3.0 + 2.0 * drift + beds(e, &[(0.0, 3.0), (18.0, 3.2), (36.0, 3.4), (62.0, 9.0), (78.0, 11.0)]) * smooth(210.0, 120.0, p.x.abs())) }
        K::Wake => inside(8.0, 50.0) * (0.8 + 1.4 * drift + 10.0 * hill(p, v(-150.0, 120.0), 60.0) + 9.0 * hill(p, v(150.0, 70.0), 56.0)),
        K::Lamps => inside(12.0, 70.0) * (5.0 + 6.0 * drift + 12.0 * hill(p, v(-120.0, 90.0), 80.0) + 14.0 * hill(p, v(124.0, 150.0), 80.0)),
        K::Aurora => inside(12.0, 60.0) * (4.0 + 3.0 * drift + 26.0 * hill(p, v(0.0, 96.0), 74.0)),
        K::Anvil => { let q = p.distance(v(0.0, 172.0)) + (fbm(p / 26.0, 7071) - 0.5) * 18.0; inside(12.0, 70.0) * (4.0 + 4.0 * drift) + inside(0.0, 40.0) * (96.0 * (1.0 - q / 128.0).max(0.0).powf(1.5) - 34.0 * smooth(24.0, 8.0, q)) }
        K::Skate => { let q = p.distance(LAKE.0) + (fbm(p / 22.0, 7081) - 0.5) * 12.0; inside(12.0, 70.0) * (5.0 + 4.0 * drift + 13.0 * smooth(54.0, 110.0, q) * smooth(-40.0, 60.0, p.y)) }
        K::Rime => inside(8.0, 60.0) * (1.6 + 3.0 * drift + 5.0 * hill(p, v(-90.0, 130.0), 70.0)),
        K::Falls => { let e = p.y - 66.0 + 0.14 * p.x.abs() + (fbm(p / 30.0, 7101) - 0.5) * 22.0; inside(12.0, 60.0) * (4.0 + 3.0 * drift + beds(e, &[(0.0, 15.0), (26.0, 17.0), (54.0, 20.0)]) * smooth(220.0, 150.0, p.x.abs())) }
        K::Tallow => inside(12.0, 70.0) * (4.0 + 5.0 * drift + 9.0 * hill(p, v(-116.0, 80.0), 70.0)),
        K::Globe => inside(12.0, 70.0) * (4.0 + 4.0 * drift + 10.0 * hill(p, v(-140.0, 160.0), 80.0) + 11.0 * hill(p, v(140.0, 120.0), 76.0)),
        K::Fjord => { let e = (way - 15.0).min(p.distance(HALL) - 46.0) + (fbm(p / 24.0, 7141) - 0.5) * 10.0; inside(12.0, 60.0) * (2.0 + 2.0 * drift) + inside(30.0, 70.0) * smooth(-112.0, -92.0, p.y) * beds(e, &[(0.0, 15.0), (7.0, 16.0), (15.0, 17.0)]) }
        K::Sledge => inside(12.0, 60.0) * (4.0 + 3.0 * drift + 50.0 * hill(p, v(0.0, 176.0), 78.0)),
        _ => inside(12.0, 70.0) * (4.0 + 4.0 * drift + 9.0 * hill(p, HALL, 90.0)),
    }
}

/// The land behind: snowfields, and mountains sharper than the other seas'.
pub fn relief(k: K, p: Vec2, d: f32, rolling: f32, peaks: f32) -> f32 {
    let high = match k { K::Wake | K::Rime => 0.5, K::Tusk => 0.7, K::Anvil | K::Fjord | K::Falls => 1.5, _ => 1.15 };
    let edge = 1.0 - (fbm(p / 44.0, 7180 + k as u32) * 2.0 - 1.0).abs();
    rolling * 0.8 * smooth(6.0, 90.0, d) + peaks * high * (0.72 + 0.5 * edge)
}

pub fn grounds(k: K) -> ([Vec3; 2], [Vec3; 2], [Vec3; 2]) {
    let v = Vec3::new;
    let shingle = if k == K::Anvil { [v(0.20, 0.21, 0.24), v(0.34, 0.35, 0.39)] } else { [v(0.60, 0.63, 0.67), v(0.76, 0.79, 0.83)] };
    (shingle, [v(0.84, 0.89, 0.95), v(0.95, 0.98, 1.0)], match k { K::Anvil => [v(0.13, 0.13, 0.16), v(0.27, 0.26, 0.30)], K::Glimmer => [v(0.34, 0.52, 0.64), v(0.58, 0.76, 0.86)], K::Falls | K::Fjord => [v(0.30, 0.34, 0.41), v(0.52, 0.56, 0.63)], _ => [v(0.36, 0.38, 0.43), v(0.58, 0.60, 0.65)] })
}

pub fn colour(k: K, p: Vec2, h: f32, steep: f32, c: Vec3, broad: f32, fine: f32, grain: f32) -> Vec3 {
    let v = Vec3::new;
    let g = grounds(k);
    let rocky = smooth(0.72, 1.10, steep + (fine - 0.5) * 0.5 + (broad - 0.5) * 0.3);
    // wind-packed snow: blue in its hollows, a ripple over it
    let ripple = ((p.x * 0.5 + p.y * 0.8) * 1.7 + fbm(p / 6.0, 7190) * 8.0).sin() * 0.5 + 0.5;
    let snow = g.1[0].lerp(g.1[1], (0.25 + 0.5 * broad + 0.25 * ripple).min(1.0)) * (0.97 + 0.04 * grain);
    let stone = g.2[0].lerp(g.2[1], noise(Vec2::new(h * 0.5 + broad * 1.6, 0.5), 7191) * 0.5 + 0.5 * fine);
    let mut c = c.lerp(snow, smooth(1.7, 3.0, h + (broad - 0.5) * 1.4)).lerp(stone, rocky * smooth(1.0, 2.4, h));
    // tussocks and heather coming through where the wind's thinned it
    let bare = smooth(0.60, 0.74, fbm(p / 17.0, 7192)) * smooth(2.4, 3.4, h) * smooth(46.0, 22.0, h) * (1.0 - rocky);
    c = c.lerp(v(0.46, 0.42, 0.30).lerp(v(0.40, 0.30, 0.34), grain), bare * smooth(0.45, 0.72, fine) * 0.7);
    let laid = |p: Vec2, size: f32, c: Vec3| { let i = (p / size).floor(); let e = (p / size - i - 0.5).abs().max_element(); c * (0.82 + 0.24 * hash(i.x as i32, i.y as i32, 7193)) * (1.0 - 0.28 * smooth(0.43, 0.49, e)) * (0.94 + 0.1 * fine) };
    let ice = |q: f32| { let crack = (fbm(p / 9.0, 7194) - 0.5).abs().min((fbm(p / 15.0 + 40.0, 7195) - 0.5).abs()); v(0.40, 0.66, 0.78).lerp(v(0.62, 0.84, 0.92), broad) * (0.95 + 0.07 * fine) + v(0.34, 0.24, 0.18) * smooth(0.016, 0.004, crack) + v(0.3, 0.2, 0.15) * smooth(0.56, 0.72, fbm(p / 11.0, 7196)) * q };
    match k {
        K::Skate => c.lerp(ice(0.4), smooth(1.0, -1.0, p.distance(LAKE.0) + (fbm(p / 12.0, 7082) - 0.5) * 5.0 - LAKE.1)),
        K::Wake => c.lerp(ice(0.6), smooth(-4.0, 6.0, 78.0 - p.distance(HALL) + (broad - 0.5) * 16.0) * 0.92),
        K::Glimmer => c.lerp(ice(0.8), smooth(0.0, 6.0, 36.0 - p.distance(Vec2::new(0.0, 92.0)) + (broad - 0.5) * 12.0) * 0.8),
        K::Kettle => {
            // mineral stains round the pools, bare warm ground
            let near = POOLS.iter().map(|(q, r)| p.distance(*q) - r).fold(f32::MAX, f32::min) + (fine - 0.5) * 2.0;
            let c = c.lerp(v(0.52, 0.44, 0.36) * (0.9 + 0.2 * grain), smooth(13.0, 5.0, near + (broad - 0.5) * 8.0));
            let ring = if near < 1.2 { v(0.90, 0.50, 0.16) } else if near < 2.6 { v(0.94, 0.78, 0.36) } else { v(0.86, 0.84, 0.76) };
            c.lerp(ring, smooth(4.2, 2.4, near))
        }
        K::Anvil => c.lerp(stone, smooth(0.34, 0.56, fbm(p / 24.0, 7072) + 0.5 * smooth(120.0, 40.0, p.distance(Vec2::new(0.0, 172.0)))) * smooth(2.0, 4.0, h) * 0.85).lerp(v(0.95, 0.30, 0.05), smooth(13.0, 7.0, p.distance(Vec2::new(0.0, 172.0)))),
        K::Globe => c.lerp(v(0.24, 0.42, 0.13).lerp(v(0.44, 0.60, 0.22), fine), smooth(-0.5, 0.5, 27.5 - p.distance(HALL))),
        K::Aurora => c.lerp(laid(p, 1.8, v(0.62, 0.66, 0.74)), smooth(-0.6, 0.8, 19.0 - p.distance(Vec2::new(0.0, 96.0)))),
        K::Fjord => c.lerp(laid(p, 2.2, v(0.52, 0.55, 0.61)), smooth(-0.6, 0.8, 40.0 - p.distance(HALL))),
        K::Stones => c.lerp(v(0.50, 0.50, 0.36) * (0.8 + 0.3 * grain), smooth(0.44, 0.60, broad * 0.6 + fine * 0.4) * smooth(40.0, 30.0, p.distance(HALL)) * 0.8),
        _ => c,
    }
}

/// Kettle's hot pools: where, and how far across.
pub const POOLS: [(Vec2, f32); 7] = [(Vec2::new(-15.0, 74.0), 8.0), (Vec2::new(14.0, 70.0), 6.5), (Vec2::new(3.0, 92.0), 9.0), (Vec2::new(-26.0, 98.0), 5.5), (Vec2::new(27.0, 92.0), 6.0), (Vec2::new(-70.0, 46.0), 7.0), (Vec2::new(66.0, 40.0), 7.5)];

pub fn tinted(k: K, s: Surface) -> Option<[f32; 4]> {
    let cloth = match k { K::Hearth => [0.52, 0.06, 0.05], K::Glimmer => [0.10, 0.34, 0.62], K::Tusk => [0.60, 0.26, 0.05], K::Kettle => [0.05, 0.38, 0.40], K::Wake => [0.10, 0.10, 0.13], K::Lamps => [0.62, 0.36, 0.05], K::Aurora => [0.14, 0.12, 0.46], K::Anvil => [0.60, 0.13, 0.03], K::Skate => [0.66, 0.08, 0.16], K::Rime => [0.03, 0.36, 0.52], K::Falls => [0.06, 0.22, 0.46], K::Tallow => [0.56, 0.20, 0.30], K::Globe => [0.16, 0.42, 0.12], K::Fjord => [0.05, 0.12, 0.34], K::Sledge => [0.64, 0.16, 0.04], K::Stones => [0.34, 0.12, 0.30], _ => [0.08, 0.20, 0.46] };
    Some(match s {
        // (snow's snow here; cloth's the awnings' and the shutters')
        Surface::Snow => [0.90, 0.95, 1.02, 0.9],
        Surface::Awning => [cloth[0] * 1.5, cloth[1] * 1.5, cloth[2] * 1.5, 0.95],
        Surface::Shutter => [cloth[0] * 0.9, cloth[1] * 0.9, cloth[2] * 0.9, 0.85],
        Surface::Glass => [0.50, 0.74, 0.86, 0.08],
        Surface::PaleStone => if k == K::Anvil { [0.30, 0.29, 0.33, 0.9] } else if k == K::Fjord { [0.56, 0.60, 0.68, 0.95] } else { [0.76, 0.80, 0.86, 0.95] },
        Surface::Stone => if k == K::Anvil { [0.34, 0.33, 0.37, 0.9] } else { [0.72, 0.76, 0.84, 0.95] },
        Surface::Slate => if k == K::Anvil { [0.24, 0.22, 0.26, 0.5] } else { [0.52, 0.62, 0.86, 0.6] },
        Surface::Rock => { let r = wild_rock(k); [r[0] * 1.5, r[1] * 1.5, r[2] * 1.5, 0.95] }
        Surface::Plaster if k == K::Tallow => [1.08, 0.94, 0.70, 0.5],
        Surface::Plaster if k == K::Skate => [0.94, 0.56, 0.30, 0.9],
        // (and plaster, where there isn't any, is ice)
        Surface::Plaster => [0.50, 0.80, 0.95, 0.12],
        Surface::Door => [0.74, 0.62, 0.52, 0.9],
        _ => return None,
    })
}

pub fn cut(k: K) -> [f32; 3] { if k == K::Anvil { [0.30, 0.29, 0.33] } else { [0.72, 0.76, 0.82] } }
pub fn wild_rock(k: K) -> [f32; 3] { match k { K::Anvil => [0.17, 0.16, 0.19], K::Glimmer => [0.44, 0.60, 0.70], _ => [0.42, 0.45, 0.51] } }

// ---- Houses ----

/// Three-sided pieces: each with its own face.
fn face(b: &mut Builder, s: Surface, q: [Vec3; 3]) {
    let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Z);
    let m = b.mesh(s);
    for (q, n) in [(q, n), ([q[0], q[2], q[1]], -n)] {
        let from = m.vertices.len() as u32;
        let (u, w) = (if n.x.abs() > 0.7 { Vec3::Y } else { Vec3::X }, Vec3::Z);
        for p in q { m.vertices.push(Vertex { pos: p.into(), normal: n.into(), uv: [p.dot(u) * 0.5, -p.dot(w) * 0.5] }) }
        m.indices.extend([from, from + 1, from + 2]);
    }
}

/// Snow lying on something flat or sloped: from `a` along to `c`, as wide as `side`, soft at its edges.
pub fn blanket(b: &mut Builder, a: Vec3, along: Vec3, side: Vec3, deep: f32, k: i32) {
    let (n, m) = if crate::low() { (4usize, 4usize) } else { (11, 8) };
    let up = along.cross(side).normalize_or(Vec3::Z);
    let up = if up.z < 0.0 { -up } else { up };
    crate::far::sheet(b.mesh(Surface::Snow), n, m, true, |i, j| {
        let (u, v) = (i as f32 / (n - 1) as f32, j as f32 / (m - 1) as f32);
        let edge = (u.min(1.0 - u) * 2.0).min(v.min(1.0 - v) * 2.0);
        let full = smooth(0.0, 0.34, edge);
        a + along * u + side * v + up * (deep * (0.10 + 0.90 * full) * (0.78 + 0.44 * hash(i as i32 + k * 31, j as i32, 7200)))
    });
}

/// What a house is like: what it's built of, how steep its roof, how high its walls.
pub struct Cabin {
    pub wall: Surface,
    pub trim: Surface,
    pub steep: f32,
    pub tall: f32,
    pub stone: f32,
}
pub const LODGE: Cabin = Cabin { wall: Surface::Timber, trim: Surface::Door, steep: 0.95, tall: 2.9, stone: 1.0 };

/// A house for the cold: a stone foot, log walls, its gable to the front (-y), a steep roof a foot deep in snow, icicles at the eaves, the
/// windows lit, a chimney smoking.
pub fn cabin(b: &mut Builder, small: &mut Builder, at: Mat4, w: f32, d: f32, c: &Cabin, n: i32) {
    let (_, q, o) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| o + q * Vec3::new(x, y, z);
    let low = crate::low();
    let (hw, hd) = (w / 2.0, d / 2.0);
    let (eave, top) = (c.stone * 0.6 + c.tall, c.stone * 0.6 + c.tall + hw * c.steep);
    b.boxr(Surface::Stone, v(0.0, 0.0, c.stone * 0.3 - 0.7), Vec3::new(w + 0.34, d + 0.34, c.stone * 0.6 + 1.4), q);
    b.boxr(c.wall, v(0.0, 0.0, c.stone * 0.6 + c.tall / 2.0), Vec3::new(w, d, c.tall), q);
    if !low {
        // the logs, crossed at the corners
        let rows = (c.tall / 0.36) as i32;
        for i in 0..rows {
            let z = c.stone * 0.6 + 0.18 + 0.36 * i as f32;
            for s in [-1.0f32, 1.0] {
                tube(small.mesh(c.wall), &[v(-hw - 0.32, s * hd, z), v(hw + 0.32, s * hd, z)], |_| 0.17, 6);
                tube(small.mesh(c.wall), &[v(s * hw, -hd - 0.32, z + 0.18), v(s * hw, hd + 0.32, z + 0.18)], |_| 0.17, 6);
            }
        }
    } else { for s in [-1.0f32, 1.0] { for e in [-1.0f32, 1.0] { b.boxr(c.trim, v(s * hw, e * hd, c.stone * 0.6 + c.tall / 2.0), Vec3::new(0.34, 0.34, c.tall), q) } } }
    for s in [-1.0f32, 1.0] { face(b, c.trim, [v(-hw, s * hd, eave), v(hw, s * hd, eave), v(0.0, s * hd, top)]) }
    // the roof: boards, and what's lying on them
    let (over, out) = (0.72, 0.85);
    let slope = Vec3::new(hw + over, 0.0, -(hw + over) * c.steep);
    for s in [-1.0f32, 1.0] {
        let run = q * Vec3::new(slope.x * s, 0.0, slope.z);
        let mid = v(0.0, 0.0, top + 0.10) + run * 0.5;
        b.boxr(Surface::Door, mid, Vec3::new(slope.length(), d + out * 2.0, 0.16), q * Quat::from_rotation_y(s * c.steep.atan()));
        blanket(b, v(0.0, -hd - out - 0.06, top + 0.17), run * 1.03, q * Vec3::Y * (d + out * 2.0 + 0.12), 0.36, n * 2 + s as i32);
        for e in [-1.0f32, 1.0] { let a = v(0.0, e * (hd + out), top + 0.02); b.boxr(c.trim, a + run * 0.5, Vec3::new(slope.length() + 0.1, 0.12, 0.34), q * Quat::from_rotation_y(s * c.steep.atan())); }
        if !low { for i in 0..9 { let h = hash(n * 9 + i, s as i32 + 2, 7210); if h < 0.25 { continue } let p = v(0.0, -hd - out + 0.2 + (d + out * 2.0 - 0.4) * i as f32 / 8.0, top) + run; lathe(small.mesh(Surface::Snow), Mat4::from_translation(p), &[(0.005, -0.25 - 0.55 * h), (0.06, 0.0)], 5, false) } }
    }
    lump(b.mesh(Surface::Snow), v(0.0, 0.0, top + 0.28), Vec3::new(0.42, hd + out, 0.24), q, 8, |_| 1.0);
    // the front: a door under a hood, a window each side of it and one in the gable
    let f = c.stone * 0.6;
    b.boxr(c.trim, v(0.0, -hd - 0.16, f + 1.12), Vec3::new(1.5, 0.22, 2.35), q);
    b.boxr(Surface::Shutter, v(0.0, -hd - 0.24, f + 1.05), Vec3::new(1.08, 0.20, 2.1), q);
    b.boxr(Surface::Stone, v(0.0, -hd - 0.9, f - 0.18), Vec3::new(1.9, 1.3, 0.34), q);
    if f > 0.5 { b.boxr(Surface::Stone, v(0.0, -hd - 1.75, f * 0.5 - 0.22), Vec3::new(1.7, 0.7, 0.34), q) }
    b.boxr(Surface::Door, v(0.0, -hd - 0.72, f + 2.55), Vec3::new(2.1, 1.3, 0.14), q * Quat::from_rotation_x(0.16));
    lump(b.mesh(Surface::Snow), v(0.0, -hd - 0.72, f + 2.68), Vec3::new(1.05, 0.66, 0.15), q, 6, |_| 1.0);
    let window = |b: &mut Builder, c: Vec3, t: Quat, w: f32, h: f32| {
        b.boxr(Surface::Frame, c, Vec3::new(w + 0.26, 0.24, h + 0.26), t);
        b.boxr(Surface::LitGlass, c + t * Vec3::new(0.0, -0.08, 0.0), Vec3::new(w, 0.20, h), t);
        b.boxr(Surface::Frame, c + t * Vec3::new(0.0, -0.13, 0.0), Vec3::new(0.06, 0.18, h), t);
        b.boxr(Surface::Snow, c + t * Vec3::new(0.0, -0.18, -h / 2.0 - 0.10), Vec3::new(w + 0.30, 0.26, 0.10), t);
    };
    for s in [-1.0f32, 1.0] { if w > 5.6 { window(b, v(s * (hw * 0.60), -hd - 0.12, f + 1.5), q, 0.86, 1.0) } }
    window(b, v(0.0, -hd - 0.06, eave + hw * c.steep * 0.34), q, 0.9, 0.9);
    for s in [-1.0f32, 1.0] { let t = q * Quat::from_rotation_z(s * FRAC_PI_2); for y in if d > 7.0 { vec![-d * 0.22, d * 0.22] } else { vec![0.0] } { window(b, v(s * (hw + 0.12), y, f + 1.5), t, 0.86, 1.0) } }
    glow(small, v(0.95, -hd - 0.5, f + 2.0), Vec3::new(0.22, 0.22, 0.32));
    // the chimney
    let e = if n % 2 == 0 { 1.0 } else { -1.0 };
    b.boxr(Surface::Stone, v(e * hw * 0.52, hd * 0.35, top - 0.2), Vec3::new(1.0, 1.0, 3.4), q);
    b.boxr(Surface::Stone, v(e * hw * 0.52, hd * 0.35, top + 1.55), Vec3::new(1.24, 1.24, 0.24), q);
    lump(b.mesh(Surface::Snow), v(e * hw * 0.52 - 0.3, hd * 0.35, top + 1.70), Vec3::new(0.42, 0.62, 0.12), q, 5, |_| 1.0);
    if !low || n % 3 == 0 { smoke(small, v(e * hw * 0.52, hd * 0.35, top + 1.9), 0.42, 4, n) }
    // a woodpile down one side
    if n % 2 == 1 && !low { for i in 0..3 { for j in 0..(6 - i) { let p = v(-e * (hw + 0.55), -1.2 + 0.36 * j as f32 + 0.18 * i as f32, 0.2 + 0.31 * i as f32); tube(small.mesh(Surface::Timber), &[p - q * Vec3::X * 0.36, p + q * Vec3::X * 0.36], |_| 0.17, 6) } } }
}

/// Puffs of it, going up and off with the wind.
pub fn smoke(b: &mut Builder, c: Vec3, r: f32, n: i32, k: i32) {
    for i in 0..n {
        let u = i as f32;
        let s = r * (0.8 + 0.5 * u);
        lump(b.mesh(Surface::Snow), c + Vec3::new(0.30 * u * u * r + hash(i, k, 7220) * 0.3, 0.12 * u * u * r, 1.5 * u * r + 0.2), Vec3::new(s * 1.1, s, s * 0.8), Quat::from_rotation_z(u), 6, |_| 1.0);
    }
}

/// How they build there.
pub fn home(p: &mut Place, b: &mut Builder, small: &mut Builder, k: K, at: Mat4, w: f32, d: f32, n: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let yaw = q.to_euler(glam::EulerRot::ZYX).0;
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    match k {
        K::Hearth => {
            // longhouses, their gable-beams crossed and carved, shields along the eaves
            cabin(b, small, at, w * 0.92, d * 1.25, &Cabin { steep: 1.25, tall: 2.2, ..LODGE }, n);
            let (hw, top) = (w * 0.46, 2.8 + w * 0.46 * 1.25);
            for e in [-1.0f32, 1.0] { for s in [-1.0f32, 1.0] { let o = v(0.0, e * (d * 0.625 + 0.9), top); tube(b.mesh(Surface::Timber), &[o + q * Vec3::new(-s * 0.6, 0.0, -0.6), o + q * Vec3::new(s * 0.9, 0.0, 1.0), o + q * Vec3::new(s * 1.5, 0.0, 1.35)], |t| 0.16 - 0.10 * t, 6) } }
            for i in 0..3 { for s in [-1.0f32, 1.0] { plate(small, [Surface::Awning, Surface::Gold, Surface::Shutter][(i + n as usize) % 3], v(s * (hw + 0.35), -d * 0.4 + d * 0.4 * i as f32 + 0.9, 2.3), 0.42, q * Quat::from_rotation_z(s * FRAC_PI_2), 0.1) } }
        }
        K::Tusk => {
            // a round tent of hides on poles, tusks either side of the door
            let r = w * 0.56;
            lathe(b.mesh(Surface::Thatch), Mat4::from_rotation_translation(q, c), &[(r + 0.1, -0.4), (r, 0.5), (r * 0.62, r * 0.9), (r * 0.16, r * 1.62)], if crate::low() { 9 } else { 15 }, true);
            for z in [0.35f32, 0.62] { let e = r * (1.02 - 0.55 * z); lathe(small.mesh(if z < 0.5 { Surface::Awning } else { Surface::Shutter }), Mat4::from_rotation_translation(q, c), &[(e + 0.05, r * z * 1.2), (e - 0.03, r * z * 1.2 + 0.42)], 15, true) }
            for i in 0..7 { let a = i as f32 * 0.9; tube(b.mesh(Surface::Timber), &[v(a.cos() * r * 0.5, a.sin() * r * 0.5, r * 1.05), v(-a.cos() * r * 0.16, -a.sin() * r * 0.16, r * 2.05)], |_| 0.07, 5) }
            b.boxr(Surface::Door, v(0.0, -r * 0.86, 1.0), Vec3::new(1.5, 0.9, 2.3), q * Quat::from_rotation_x(-0.34));
            for s in [-1.0f32, 1.0] { tube(b.mesh(Surface::Frame), &[v(s * 1.5, -r - 0.3, -0.2), v(s * 1.75, -r - 0.5, 1.4), v(s * 1.1, -r - 0.6, 2.7), v(s * 0.15, -r - 0.6, 3.1)], |t| 0.20 - 0.15 * t, 7) }
            for i in 0..5 { let a = 0.6 + i as f32 * 0.9; lump(b.mesh(Surface::Snow), v(a.cos() * r * 1.05, a.sin() * r * 1.05, 0.1), Vec3::new(0.9, 0.7, 0.5), q, 5, |_| 1.0) }
            smoke(small, v(0.0, 0.0, r * 2.0), 0.4, 3, n);
        }
        K::Wake => {
            // the bow half of somebody's ship, turned over, with a door let into it
            let (r, l) = (w * 0.50, d * 1.15);
            let m = if crate::low() { (6usize, 9usize) } else { (12, 17) };
            crate::far::sheet(b.mesh(Surface::Timber), m.0, m.1, true, |i, j| { let (u, a) = (i as f32 / (m.0 - 1) as f32, j as f32 / (m.1 - 1) as f32 * PI); let s = (1.0 - u.powi(3) * 0.97) * (1.0 - 0.1 * (1.0 - u)); v(-a.cos() * r * s, -l * 0.5 + l * u, a.sin().powf(0.7) * r * 1.15 * (0.55 + 0.45 * s) - 0.1) });
            b.boxr(Surface::Door, v(0.0, -l * 0.5 + 0.15, 1.5), Vec3::new(r * 1.5, 0.2, 3.1), q);
            b.boxr(Surface::Shutter, v(0.0, -l * 0.5 - 0.02, 1.05), Vec3::new(1.1, 0.16, 2.1), q);
            for s in [-1.0f32, 1.0] { b.boxr(Surface::LitGlass, v(s * r * 0.5, -l * 0.5 - 0.0, 1.5), Vec3::new(0.7, 0.14, 0.7), q) }
            tube(b.mesh(Surface::Timber), &[v(0.0, -l * 0.5, r * 1.15), v(0.0, l * 0.2, r * 1.2), v(0.0, l * 0.5, r * 0.6), v(0.0, l * 0.5, -0.2)], |_| 0.17, 6);
            blanket(b, v(-r * 0.5, -l * 0.45, r * 1.10), q * Vec3::Y * l * 0.75, q * Vec3::X * r, 0.34, n);
            tube(b.mesh(Surface::Iron), &[v(r * 0.4, 0.6, r * 0.9), v(r * 0.4, 0.6, r * 1.9)], |_| 0.16, 7);
            smoke(small, v(r * 0.4, 0.6, r * 1.95), 0.36, 3, n);
        }
        K::Lamps => {
            // up on posts out of the drifts, lanterns hung all round
            let up = 2.3;
            for x in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(x * w * 0.40, y * d * 0.40, up * 0.5 - 0.4), Vec3::new(0.42, 0.42, up + 1.0), q) } }
            b.boxr(Surface::Door, v(0.0, -0.5, up - 0.1), Vec3::new(w + 1.2, d + 2.4, 0.22), q);
            cabin(b, small, at * Mat4::from_translation(Vec3::new(0.0, 0.3, up)), w * 0.88, d * 0.88, &Cabin { stone: 0.0, ..LODGE }, n * 2);
            for i in 0..7 { b.boxr(Surface::Timber, v(0.0, -d * 0.5 - 1.9 - 0.42 * i as f32, up - 0.35 - 0.32 * i as f32), Vec3::new(1.5, 0.46, 0.12), q) }
            for i in 0..8 { let (x, y) = [(-1.0f32, -1.0f32), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0)][i]; if x == 0.0 && y < 0.0 { continue } glow(small, v(x * (w * 0.5 + 0.5), y * (d * 0.5 + 0.6), up + 2.1), Vec3::new(0.26, 0.26, 0.38)) }
        }
        K::Aurora => {
            // a round stone house under a tall blue cone
            let r = w * 0.48;
            lathe(b.mesh(Surface::Stone), Mat4::from_rotation_translation(q, c), &[(r + 0.25, -1.0), (r + 0.2, 0.5), (r, 0.6), (r, 3.6), (r + 0.3, 3.8)], if crate::low() { 11 } else { 20 }, false);
            lathe(b.mesh(Surface::Slate), Mat4::from_rotation_translation(q, c), &[(r + 0.7, 3.5), (r * 0.5, 5.9), (0.12, 8.2), (0.001, 8.9)], if crate::low() { 11 } else { 20 }, true);
            lathe(b.mesh(Surface::Snow), Mat4::from_rotation_translation(q, c), &[(r + 0.76, 3.52), (r + 0.5, 3.92), (r * 0.72, 5.15), (r * 0.62, 5.2)], if crate::low() { 11 } else { 20 }, true);
            lump(small.mesh(Surface::Gold), v(0.0, 0.0, 9.0), Vec3::splat(0.22), q, 7, |_| 1.0);
            for i in 0..5 { let a = (i as f32 - 2.0) * 0.95; let t = q * Quat::from_rotation_z(a); if i == 2 { b.boxr(Surface::Shutter, c + t * Vec3::new(0.0, -r, 1.1), Vec3::new(1.15, 0.3, 2.2), t) } else { b.boxr(Surface::Frame, c + t * Vec3::new(0.0, -r, 2.0), Vec3::new(1.0, 0.24, 1.3), t); b.boxr(Surface::LitGlass, c + t * Vec3::new(0.0, -r - 0.05, 2.0), Vec3::new(0.72, 0.2, 1.0), t) } }
            if n % 2 == 0 { p.prop("telescope", v(r + 1.6, -0.6, 0.0), yaw + 0.5, 0.62, ONE) }
        }
        K::Anvil => {
            // black blocks, low and thick, a fire in every one
            b.boxr(Surface::PaleStone, v(0.0, 0.0, 1.5), Vec3::new(w, d, 4.0), q);
            b.boxr(Surface::Stone, v(0.0, 0.0, 3.6), Vec3::new(w + 0.7, d + 0.7, 0.5), q);
            b.boxr(Surface::PaleStone, v(0.0, 0.4, 4.3), Vec3::new(w * 0.62, d * 0.62, 1.2), q);
            blanket(b, v(-w * 0.5, -d * 0.5, 3.84), q * Vec3::Y * d, q * Vec3::X * w, 0.24, n);
            b.boxr(Surface::Shutter, v(0.0, -d / 2.0 - 0.05, 1.2), Vec3::new(1.5, 0.3, 2.6), q);
            b.boxr(Surface::Stone, v(0.0, -d / 2.0 - 0.1, 2.75), Vec3::new(2.4, 0.5, 0.5), q);
            for s in [-1.0f32, 1.0] { b.boxr(Surface::LitGlass, v(s * w * 0.33, -d / 2.0 - 0.03, 1.9), Vec3::new(1.0, 0.16, 0.55), q); b.boxr(Surface::LitGlass, v(s * w * 0.5, 0.0, 1.9), Vec3::new(0.16, 1.6, 0.5), q) }
            for s in [-1.0f32, 1.0] { if s < 0.0 && n % 2 == 0 { continue } b.boxr(Surface::Brick, v(s * w * 0.32, d * 0.3, 5.0), Vec3::new(1.2, 1.2, 4.6), q); smoke(small, v(s * w * 0.32, d * 0.3, 7.5), 0.55, 4, n) }
        }
        K::Rime => {
            p.prop("igloo", v(0.0, 0.4, -0.1), yaw, w * 0.50, ONE);
            glow(small, v(0.0, -w * 0.72, 0.9), Vec3::new(0.3, 0.1, 0.3));
            let o = v(w * 0.62, -w * 0.3, 0.0);
            for s in [-1.0f32, 1.0] { tube(b.mesh(Surface::Timber), &[o + q * Vec3::new(s * 0.9, 0.0, -0.2), o + q * Vec3::new(s * 0.9, 0.0, 1.9)], |_| 0.07, 5) }
            tube(b.mesh(Surface::Timber), &[o + q * Vec3::new(-1.1, 0.0, 1.8), o + q * Vec3::new(1.1, 0.0, 1.8)], |_| 0.06, 5);
            for i in 0..5 { lump(small.mesh(if i % 2 == 0 { Surface::Plaster } else { Surface::Awning }), o + q * Vec3::new(-0.7 + 0.35 * i as f32, 0.0, 1.35), Vec3::new(0.10, 0.05, 0.36), q, 5, |_| 1.0) }
        }
        K::Falls => cabin(b, small, at, w * 0.74, d * 0.86, &Cabin { tall: 4.6 + 1.3 * (n % 3) as f32, steep: 1.35, ..LODGE }, n),
        K::Tallow => {
            // a round cottage run over with wax, and its own candle up on the roof
            let r = w * 0.50;
            lathe(b.mesh(Surface::Plaster), Mat4::from_rotation_translation(q, c), &[(r + 0.5, -0.8), (r + 0.25, 0.3), (r, 1.0), (r * 0.98, 2.6), (r * 1.12, 3.0), (r * 0.96, 3.6), (r * 0.5, 4.5), (0.9, 4.9), (0.001, 4.95)], if crate::low() { 13 } else { 24 }, false);
            for i in 0..11 { let a = i as f32 * 0.571 + 0.3; if (a - 3.0 * FRAC_PI_2).abs() < 0.5 { continue } let l = 0.5 + 1.5 * hash(i, n, 7230); tube(b.mesh(Surface::Plaster), &[v(a.cos() * r * 1.05, a.sin() * r * 1.05, 3.3), v(a.cos() * r * 1.10, a.sin() * r * 1.10, 2.7), v(a.cos() * r * 1.03, a.sin() * r * 1.03, 2.9 - l)], |t| 0.17 + 0.07 * t, 6) }
            p.prop("candle", v(r * 0.3, 0.3, 4.3), yaw + n as f32, 0.9 + 0.25 * (n % 3) as f32, WAX[n as usize % WAX.len()]);
            glow(small, v(r * 0.3, 0.3, 4.4 + 2.95 * (0.9 + 0.25 * (n % 3) as f32)), Vec3::new(0.3, 0.3, 0.6));
            b.boxr(Surface::Shutter, v(0.0, -r - 0.02, 1.1), Vec3::new(1.15, 0.4, 2.2), q);
            for a in [-0.85f32, 0.85] { let t = q * Quat::from_rotation_z(a); plate(small, Surface::LitGlass, c + t * Vec3::new(0.0, -r - 0.02, 1.9), 0.48, t, 0.12) }
        }
        K::Fjord => house(b, at, w, d, 7100 + n as u32 * 13, Style { wall: Surface::Stone, roof: [Surface::Slate, Surface::Snow][n as usize % 2], framed: false }),
        K::Sledge => {
            // all roof
            cabin(b, small, at, w * 0.98, d, &Cabin { tall: 0.9, steep: 1.75, stone: 0.6, ..LODGE }, n);
            if n % 2 == 0 { p.prop("sled", v(w * 0.5 + 1.6, -d * 0.3, 0.0), yaw + 0.4, 1.3, ONE) }
        }
        K::Stones => {
            // for half-giants: slabs on end, one more across the top of each pair, snow over all of it
            let (w, d) = (w * 1.12, d * 1.12);
            b.boxr(Surface::Stone, v(0.0, 0.3, 2.2), Vec3::new(w - 0.8, d - 0.6, 5.4), q);
            for s in [-1.0f32, 1.0] { for i in 0..3 { b.boxr(Surface::PaleStone, v(s * (w * 0.5 - 0.1), -d * 0.36 + d * 0.36 * i as f32, 2.3), Vec3::new(0.9, d * 0.30, 5.4), q * Quat::from_rotation_y(s * 0.05)) } b.boxr(Surface::PaleStone, v(s * 1.75, -d * 0.5 - 0.1, 1.9), Vec3::new(0.9, 0.9, 4.8), q) }
            b.boxr(Surface::PaleStone, v(0.0, -d * 0.5 - 0.1, 4.5), Vec3::new(5.4, 1.2, 0.9), q);
            b.boxr(Surface::Shutter, v(0.0, -d * 0.5 + 0.2, 1.6), Vec3::new(2.3, 0.3, 3.8), q);
            b.boxr(Surface::PaleStone, v(0.0, 0.2, 5.2), Vec3::new(w + 0.9, d + 0.8, 0.7), q);
            blanket(b, v(-w * 0.5 - 0.4, -d * 0.5 - 0.2, 5.56), q * Vec3::Y * (d + 0.7), q * Vec3::X * (w + 0.8), 0.55, n);
            for s in [-1.0f32, 1.0] { b.boxr(Surface::LitGlass, v(s * w * 0.36, -d * 0.5 + 0.24, 2.7), Vec3::new(0.9, 0.3, 1.3), q) }
            smoke(small, v(w * 0.2, d * 0.2, 5.9), 0.6, 4, n);
        }
        K::Skate => cabin(b, small, at, w * 0.9, d * 0.9, &Cabin { wall: [Surface::Plaster, Surface::Shutter, Surface::Timber, Surface::Awning][n as usize % 4], trim: Surface::Frame, ..LODGE }, n),
        K::Glimmer => { cabin(b, small, at, w * 0.9, d * 0.95, &LODGE, n); p.prop("icespire", v(-w * 0.5 - 1.7, d * 0.3, -0.1), n as f32, 1.5 + 0.5 * (n % 3) as f32, ONE) }
        K::Globe => {
            cabin(b, small, at, w * 0.9, d * 0.9, &LODGE, n);
            if n % 2 == 0 { let o = v(-w * 0.5 - 2.2, -0.4, 0.0); glasshouse(b, small, o, 1.9, n) }
        }
        _ => cabin(b, small, at, w * 0.9, d * 0.95, &LODGE, n),
    }
}

/// What each colour of wax is.
const WAX: [[f32; 3]; 6] = [[0.92, 0.80, 0.52], [0.86, 0.30, 0.22], [0.94, 0.90, 0.80], [0.34, 0.52, 0.70], [0.80, 0.52, 0.16], [0.56, 0.34, 0.56]];

/// A little dome of glass with something green in it.
fn glasshouse(b: &mut Builder, small: &mut Builder, c: Vec3, r: f32, k: i32) {
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(r + 0.2, -0.5), (r + 0.2, 0.3), (r - 0.1, 0.35)], 14, false);
    ribs(small, c + Vec3::Z * 0.3, r, r, 8, 3, 0.05);
    for i in 0..5 { let a = i as f32 * 1.3 + k as f32; lump(small.mesh(Surface::Leaf), c + Vec3::new(a.cos() * r * 0.5, a.sin() * r * 0.5, 0.5), Vec3::new(0.5, 0.5, 0.55), Quat::IDENTITY, 6, |_| 1.0); lump(small.mesh(Surface::Gold), c + Vec3::new(a.cos() * r * 0.5, a.sin() * r * 0.5, 1.05), Vec3::splat(0.12), Quat::IDENTITY, 5, |_| 1.0) }
}

/// The bars of a dome of glass.
fn ribs(b: &mut Builder, c: Vec3, r: f32, h: f32, n: usize, rows: usize, w: f32) {
    let at = |a: f32, e: f32| c + Vec3::new(a.cos() * r * e.cos(), a.sin() * r * e.cos(), h * e.sin());
    let m = if crate::low() { 7 } else { 14 };
    for i in 0..n { let a = i as f32 / n as f32 * TAU; let l: Vec<Vec3> = (0..=m).map(|j| at(a, j as f32 / m as f32 * FRAC_PI_2)).collect(); tube(b.mesh(Surface::Frame), &l, |_| w, 5) }
    for j in 0..rows { let e = (j as f32 + 0.0) / rows as f32 * FRAC_PI_2; let l: Vec<Vec3> = (0..=n * 2).map(|i| at(i as f32 / (n * 2) as f32 * TAU, e)).collect(); tube(b.mesh(Surface::Frame), &l, |_| w, 5) }
}

/// Something low by a door.
pub fn by_door(p: &mut Place, k: K, at: Vec3, yaw: f32, n: usize) {
    match (k, n % 4) {
        (_, 0) => p.prop("sled", at, yaw + 0.5, 1.15, ONE),
        (K::Anvil | K::Rime, 2) => {}
        (_, 2) => p.prop("snowman", at, yaw, 1.05 + 0.1 * (n % 3) as f32, ONE),
        _ => p.prop("snowrock", at, yaw * 3.0, 1.2, ONE),
    }
}

/// What's left of something older, out there: a ring of stones, and a bear or a great one in the middle.
pub fn ruin(p: &mut Place, c: Vec3, n: usize) {
    for i in 0..9 { let a = i as f32 / 9.0 * TAU + 0.2; p.prop_as("menhir", Mat4::from_scale_rotation_translation(Vec3::splat(1.3 + 0.5 * hash(i, n as i32, 7240)), Quat::from_rotation_z(a - FRAC_PI_2) * Quat::from_rotation_x(0.12 * (hash(i, n as i32, 7241) - 0.5)), c + Vec3::new(a.cos() * 9.0, a.sin() * 9.0, -0.3)), ONE) }
    p.prop(if n % 2 == 0 { "bearpost" } else { "menhir" }, c - Vec3::Z * 0.2, n as f32, if n % 2 == 0 { 2.2 } else { 2.8 }, ONE);
}

// ---- What's wild ----

/// What's wild there, how much of each: crag, boulder, ice, standing stone; and how thick its woods are.
fn odds(k: K) -> ([f32; 4], f32) {
    match k {
        K::Glimmer => ([0.5, 1.0, 3.4, 0.0], 0.35), K::Wake => ([0.3, 1.0, 1.6, 0.0], 0.12), K::Rime => ([0.3, 1.2, 1.2, 0.0], 0.10), K::Anvil => ([1.6, 2.2, 0.0, 0.0], 0.20), K::Tusk => ([0.4, 1.6, 0.2, 0.1], 0.22),
        K::Lamps => ([0.5, 1.4, 0.0, 0.1], 1.0), K::Stones => ([0.5, 1.4, 0.1, 1.2], 0.4), K::Fjord | K::Falls => ([1.8, 1.8, 0.6, 0.0], 0.55), K::Kettle => ([0.6, 1.8, 0.1, 0.0], 0.3), K::Frost => ([1.0, 1.8, 0.2, 0.05], 0.8), _ => ([0.8, 1.6, 0.25, 0.1], 0.6),
    }
}

/// Crags, boulders and ice over the first part of an isle (or its back country).
pub fn scatter(p: &mut Place, land: &Land, back: bool) {
    let k = land.isle.kind;
    let (span, mid) = if back { (land.isle.span(), land.isle.mid()) } else { (land.isle.size * 0.96, Vec2::ZERO) };
    let most = ((if crate::low() { 110.0 } else { 230.0 }) * (span / 700.0).powi(2)) as usize;
    let (odds, _) = odds(k);
    let sum: f32 = odds.iter().sum();
    let mut put: Vec<(Vec2, f32)> = Vec::new();
    for t in 0..12_000 {
        if put.len() >= most { break }
        let h = |s: i32| hash(t, s, 7250 + back as u32);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * span + mid;
        if back && land.isle.core(q) > -14.0 { continue }
        let mut left = h(3) * sum;
        let i = odds.iter().position(|o| { left -= o; left < 0.0 }).unwrap_or(1);
        let size = match i { 0 => 4.0 + 9.0 * h(4).powi(2), 1 => 1.2 + 4.2 * h(4).powi(3), 2 => 1.0 + 5.5 * h(4).powi(3), _ => 1.0 + 0.8 * h(4) };
        let r = size * [0.66, 0.6, 0.85, 0.6][i];
        let (d, steep) = (land.inland(q), land.slope(q).length());
        if d < 9.0 + r || land.road(q).0 < 4.0 + r || land.plot(q) < 1.5 + r || steep > if i == 0 { 1.7 } else { 0.8 } { continue }
        if i == 0 && steep < 0.35 && h(5) > 0.35 { continue }
        if !free(land, p, q, r, back) || put.iter().any(|(c, s)| c.distance(q) < r + s) { continue }
        put.push((q, r));
        let foot = (0..8).map(|e| land.at(q + Vec2::from_angle(e as f32 * TAU / 8.0) * r * 0.75)).fold(land.at(q), f32::min);
        let tall = if i == 0 { 1.0 + 0.6 * h(7) } else { 1.0 };
        p.prop_as(["snowcrag", "snowrock", "icespire", "menhir"][i], Mat4::from_scale_rotation_translation(Vec3::new(size, size, size * tall), Quat::from_rotation_z(h(8) * TAU), q.extend(foot - 0.05 * size)), ONE);
    }
}

fn free(land: &Land, p: &Place, q: Vec2, r: f32, back: bool) -> bool {
    if back { if crate::wilds::clear(land.isle, q) < 2.0 + r || crate::wilds::trodden(land.isle, q) < 3.6 + r { return false } } else if crate::more::wanted(land, q, r + 1.0) || crate::south::laid(land.isle, q) < r { return false }
    let pier = land.isle.pier;
    !p.clear.iter().any(|(c, s)| c.distance(q) < r + s) && !((q - pier.0).dot(pier.1) > -10.0 && (q - pier.0).perp_dot(pier.1).abs() < 20.0)
}

/// The woods: firs under snow, thick in some places and none in others.
pub fn woods(p: &mut Place, land: &Land, back: bool) {
    let i = land.isle;
    let (_, thick) = odds(i.kind);
    let (span, mid) = if back { (i.span(), i.mid()) } else { (i.size * 0.94, Vec2::ZERO) };
    let share = (span / 700.0).powi(2);
    let most = ((if crate::low() { 150.0 } else { 300.0 }) * share * (0.3 + 0.9 * thick) * if i.kind == K::Frost { 1.5 } else { 1.0 }) as usize;
    let mut put: Vec<(Vec2, f32)> = Vec::new();
    for t in 0..(9000.0 * share) as i32 {
        if put.len() >= most { break }
        let h = |s: i32| hash(t, s, 7260 + back as u32);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * span + mid;
        if back && i.core(q) > -14.0 { continue }
        let wood = smooth(0.40, 0.60, fbm(q / 70.0, 7262 + i.kind as u32));
        if h(3) > 0.03 + (0.25 + 0.75 * wood) * (0.35 + 0.65 * thick) * (0.15 + 0.85 * wood) { continue }
        let size = (1.3 + 1.9 * h(4)) * if i.kind == K::Lamps { 1.45 } else { 1.0 };
        let r = size * 0.75;
        if land.inland(q) < 12.0 || land.at(q) > 62.0 || land.road(q).0 < 3.0 + r || land.plot(q) < 1.0 + r || land.slope(q).length() > 0.85 || !free(land, p, q, r, back) || put.iter().any(|(c, s)| c.distance(q) < (r + s) * 0.85) { continue }
        put.push((q, r));
        p.prop_as("snowpine", Mat4::from_scale_rotation_translation(Vec3::new(size, size, size * (0.95 + 0.35 * h(5))), Quat::from_rotation_z(h(6) * TAU), land.on(q) - Vec3::Z * 0.2), ONE);
    }
}

/// Ice on the sea about an isle, in floes, with open water between: none in its pier's way. `reach`: how far out (beyond the shore).
pub fn floes(p: &mut Place, land: &Land, most: usize, reach: f32, lanes: &[(Vec2, Vec2, f32)]) {
    let i = land.isle;
    let pier = (i.pier.0, i.pier.0 + i.pier.1 * (i.pier.2 + 420.0), 34.0);
    let mut put: Vec<(Vec2, f32)> = Vec::new();
    let all = if crate::low() { most * 2 / 3 } else { most };
    for t in 0..40_000 {
        if put.len() >= all { break }
        let h = |s: i32| hash(t, s, 7270 + i.kind as u32);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * (i.size + 2.0 * reach);
        // (the great ones first, and the small ones in between)
        let u = put.len() as f32 / all as f32;
        let size = if u < 0.14 { 24.0 + 22.0 * h(3) } else if u < 0.44 { 9.0 + 9.0 * h(3) } else { 2.2 + 5.0 * h(3) };
        let d = i.inland(q);
        if d > -14.0 - size * 1.3 || d < -reach || land.at(q) > -2.5 { continue }
        if lanes.iter().chain([&pier]).any(|(a, b, w)| { let l = *b - *a; q.distance(*a + l * ((q - *a).dot(l) / l.length_squared()).clamp(0.0, 1.0)) < w + size }) { continue }
        if put.iter().any(|(c, s)| c.distance(q) < (size + s) * 0.94 + 1.0 + 2.0 * h(4)) { continue }
        put.push((q, size));
        p.prop_as(if t % 2 == 0 { "floe" } else { "floe2" }, Mat4::from_scale_rotation_translation(Vec3::new(size, size * (0.8 + 0.3 * h(5)), (3.0 + 0.5 * size).min(13.0)), Quat::from_rotation_z(h(6) * TAU), q.extend(-0.06)), ONE);
    }
}

// ---- What each is known for ----

pub fn sights(p: &mut Place, b: &mut Builder, small: &mut Builder, land: &Land, keep: &mut Vec<(Vec2, f32)>) {
    let k = land.isle.kind;
    let (cloth, gold) = (Surface::Awning, Surface::Gold);
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let low = crate::low();
    match k {
        K::Hearth => {
            // the great hall, long as a ship, and the fire in front of it that's never been let go out
            keep.push((HALL, 42.0));
            let c = on(0.0, 100.0);
            let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
            cabin(b, small, set(c, 0.0), 19.0, 34.0, &Cabin { tall: 5.4, steep: 1.3, stone: 1.6, wall: Surface::Timber, trim: Surface::Door }, 7);
            for y in [-18.2f32, 17.8] { for s in [-1.0f32, 1.0] { tube(b.mesh(Surface::Timber), &[v(-s * 1.8, y, 17.0), v(s * 2.0, y, 20.4), v(s * 3.4, y, 22.4), v(s * 3.0, y - 0.4, 23.8)], |t| 0.42 - 0.22 * t, 8); lump(b.mesh(gold), v(s * 2.9, y - 0.5, 24.0), Vec3::new(0.5, 0.8, 0.42), Quat::IDENTITY, 8, |_| 1.0) } }
            for i in 0..7 { for s in [-1.0f32, 1.0] { let y = -14.0 + 4.7 * i as f32; b.boxr(Surface::Timber, v(s * 10.6, y, 3.4), Vec3::new(0.7, 0.7, 7.4), Quat::from_rotation_y(s * 0.14)); plate(small, [cloth, gold, Surface::Shutter][i % 3], v(s * 9.8, y + 2.3, 5.0), 0.95, Quat::from_rotation_z(s * FRAC_PI_2), 0.16) } }
            for s in [-1.0f32, 1.0] { p.prop("bearpost", v(s * 5.0, -21.5, -0.1), 0.0, 2.5, ONE); crate::sky::hanging(small, v(s * 6.8, -17.6, 8.0), Vec3::NEG_Y, 2.4, 6.0) }
            let f = on(0.0, 66.0);
            lathe(b.mesh(Surface::Stone), Mat4::from_translation(f), &[(5.2, -0.4), (5.2, 0.7), (4.3, 0.8), (4.2, 0.2), (0.01, 0.2)], 22, false);
            for i in 0..9 { let a = i as f32 * 0.7; tube(b.mesh(Surface::Timber), &[f + Vec3::new(a.cos() * 3.2, a.sin() * 3.2, 0.2), f + Vec3::new(a.cos() * 0.4, a.sin() * 0.4, 3.6)], |_| 0.30, 6) }
            for i in 0..8 { let a = i as f32 * 0.8; glow(small, f + Vec3::new(a.cos() * 1.1, a.sin() * 1.1, 1.0 + 0.45 * i as f32), Vec3::new(1.5 - 0.15 * i as f32, 1.5 - 0.15 * i as f32, 1.6)) }
            smoke(small, f + Vec3::Z * 6.0, 1.2, 5, 1);
            for i in 0..10 { let a = i as f32 / 10.0 * TAU + 0.3; if a.sin() < -0.85 { continue } seat(b, f + Vec3::new(a.cos() * 8.4, a.sin() * 8.4, 0.0), a + FRAC_PI_2) }
            for (i, (x, y)) in [(-20.0f32, 62.0f32), (20.0, 60.0), (-24.0, 74.0), (24.0, 74.0)].into_iter().enumerate() { stall(b, set(on(x, y), if x < 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 }), i + 1, [cloth, Surface::Shutter][i % 2]) }
        }
        K::Glimmer => {
            // a ring of blue spires as high as towers, a stair of ice up to a seat in the midst of them
            let m = Vec2::new(0.0, 92.0);
            keep.push((m, 40.0));
            for i in 0..15 { let a = i as f32 / 15.0 * TAU + 0.2; if (a - 3.0 * FRAC_PI_2).abs() < 0.34 { continue } let r = 31.0 + 4.0 * hash(i, 1, 7280); let s = 5.0 + 6.5 * hash(i, 2, 7280); let q = m + Vec2::from_angle(a) * r; p.prop_as("icespire", Mat4::from_scale_rotation_translation(Vec3::new(s * 0.8, s * 0.8, s), Quat::from_rotation_z(a * 3.0), land.on(q) - Vec3::Z * 0.5), ONE) }
            for (x, s) in [(-7.5f32, 8.0f32), (7.5, 8.6)] { p.prop("icespire", on(x, 58.0), x, s * 0.62, ONE) }
            let c = land.on(m);
            for i in 0..5 { let r = 9.0 - 1.5 * i as f32; lathe(b.mesh(if i % 2 == 0 { Surface::Plaster } else { Surface::Snow }), Mat4::from_translation(c + Vec3::Z * 0.34 * i as f32), &[(r, -0.3), (r, 0.30), (r - 0.1, 0.36), (0.01, 0.36)], 26, false) }
            p.prop("icespire", c + Vec3::new(0.0, 1.9, 1.5), 0.6, 2.3, ONE);
            b.boxr(Surface::Plaster, c + Vec3::new(0.0, 0.0, 2.2), Vec3::new(1.5, 1.3, 1.0), Quat::IDENTITY);
            for s in [-1.0f32, 1.0] { b.boxr(Surface::Plaster, c + Vec3::new(s * 0.9, 0.0, 2.6), Vec3::new(0.3, 1.3, 1.6), Quat::IDENTITY) }
            b.boxr(cloth, c + Vec3::new(0.0, -0.05, 2.75), Vec3::new(1.4, 1.1, 0.1), Quat::IDENTITY);
            for i in 0..12 { let a = i as f32 / 12.0 * TAU; glow(small, c + Vec3::new(a.cos() * 9.5, a.sin() * 9.5, 0.5), Vec3::new(0.3, 0.3, 0.5)) }
        }
        K::Tusk => {
            // the herd, in a ring of snow-walls and tusk fences; a big one under a howdah with bells on
            keep.push((HALL, 46.0));
            let c = on(0.0, 84.0);
            for i in 0..40 { let a = i as f32 / 40.0 * TAU; if (a - 3.0 * FRAC_PI_2).abs() < 0.16 { continue } let q = HALL + Vec2::from_angle(a) * 39.0; let o = land.on(q); let t = Quat::from_rotation_z(a); tube(b.mesh(Surface::Frame), &[o - Vec3::Z * 0.3, o + t * Vec3::new(0.5, 0.0, 1.3), o + t * Vec3::new(0.2, 0.0, 2.6), o + t * Vec3::new(-0.7, 0.0, 3.3)], |t| 0.19 - 0.15 * t, 6); let n = land.on(HALL + Vec2::from_angle(a + TAU / 40.0) * 39.0); if i % 40 != 29 { rope(small, &[o + Vec3::Z * 1.3, (o + n) / 2.0 + Vec3::Z * 1.1, n + Vec3::Z * 1.3], 0.05) } }
            for (i, (x, y, a, s)) in [(-16.0f32, 8.0f32, 0.6f32, 1.5f32), (-8.0, 20.0, -0.3, 1.35), (14.0, 14.0, -1.0, 1.55), (20.0, -6.0, -2.0, 1.3), (-22.0, -10.0, 1.8, 1.4), (2.0, 26.0, 0.1, 1.2), (-12.0, -2.0, 1.1, 0.75), (18.0, 4.0, -1.4, 0.7)].into_iter().enumerate() { let o = on(HALL.x + x, HALL.y + y); p.prop("mammoth", o, a, s, ONE); if i < 2 { lump(b.mesh(Surface::Thatch), o + Vec3::new(a.sin() * -5.0, -a.cos() * 5.0, 0.2), Vec3::new(1.6, 1.3, 0.8), Quat::IDENTITY, 7, |d| 1.0 + 0.1 * (d.x * 9.0).sin()) } }
            p.prop("mammoth", c + Vec3::new(3.0, -4.0, 0.0), 0.15, 2.1, ONE);
            let t = Quat::from_rotation_z(0.15);
            let o = c + Vec3::new(3.0, -4.0, 0.0) + t * Vec3::new(0.0, 0.3, 4.6);
            b.boxr(cloth, o + Vec3::Z * 0.1, Vec3::new(3.1, 2.6, 0.2), t);
            for x in [-1.0f32, 1.0] { b.boxr(cloth, o + t * Vec3::new(x * 1.5, 0.0, -0.9), Vec3::new(0.12, 2.4, 2.0), t); for y in [-1.0f32, 1.0] { b.boxr(Surface::Timber, o + t * Vec3::new(x * 1.1, y * 0.9, 1.3), Vec3::new(0.14, 0.14, 2.4), t) } for i in 0..4 { lump(small.mesh(gold), o + t * Vec3::new(x * 1.56, -0.9 + 0.6 * i as f32, -1.95), Vec3::splat(0.14), t, 6, |_| 1.0) } }
            b.cone(Surface::Shutter, o + Vec3::Z * 2.4, 2.0, 1.6, 4);
            crate::camps::fire(b, small, on(-3.0, 62.0), true, 3);
            for i in 0..4 { p.prop("sled", on(-24.0 + 5.0 * i as f32, 50.0), 0.3 * i as f32, 1.5, ONE) }
        }
        K::Kettle => {
            keep.push((HALL, 40.0));
            keep.extend(POOLS[5..].iter().map(|(q, r)| (*q, r + 5.0)));
            for (i, (q, r)) in POOLS.into_iter().enumerate() {
                let o = land.on(q);
                lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(o), &[(r + 1.3, -0.7), (r + 1.0, 0.30), (r + 0.2, 0.48), (r - 0.1, 0.22)], 24, false);
                lathe(b.mesh(Surface::Plaster), Mat4::from_translation(o + Vec3::Z * 0.30), &[(r + 0.1, 0.0), (0.01, 0.0)], 24, true);
                for j in 0..if low { 2 } else { 5 } { let a = j as f32 * 1.3 + i as f32; smoke(small, o + Vec3::new(a.cos() * r * 0.5, a.sin() * r * 0.5, 0.5), 0.5 + 0.1 * j as f32, 3, j + i as i32 * 7) }
            }
            // the big one, going off: a column of water as high as a mast
            let g = on(2.0, 116.0);
            keep.push((Vec2::new(2.0, 116.0), 9.0));
            lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(g), &[(6.0, -1.0), (4.2, 0.9), (2.6, 2.2), (1.7, 2.7), (1.2, 2.0), (0.01, 1.6)], 20, false);
            for i in 0..11 { let u = i as f32 / 10.0; lump(small.mesh(if i % 2 == 0 { Surface::Snow } else { Surface::Plaster }), g + Vec3::new(0.2 * (i as f32 * 2.0).sin(), 0.2 * (i as f32 * 1.7).cos(), 3.0 + 15.0 * u), Vec3::new(0.7 + 1.7 * u * u, 0.7 + 1.7 * u * u, 1.3 + 0.8 * u), Quat::IDENTITY, 7, |_| 1.0) }
            smoke(small, g + Vec3::Z * 18.0, 2.2, 4, 3);
            // the bath-house, its feet in the water
            let c = on(0.0, 52.0);
            for s in [-1.0f32, 1.0] { cabin(b, small, set(c + Vec3::new(s * 15.0, 0.0, 0.0), -s * FRAC_PI_2), 8.0, 11.0, &LODGE, 3 + s as i32); for i in 0..3 { stall(b, set(on(s * 30.0, 62.0 + 7.0 * i as f32), -s * FRAC_PI_2), i, [cloth, Surface::Shutter, cloth][i]) } }
        }
        K::Wake => {
            // the fleet that was caught here: a dozen ships held fast in the ice, lamps in their stern windows, planks from one to the next
            keep.push((HALL, 66.0));
            let c = on(0.0, 84.0);
            let fleet = [(0.0f32, 14.0f32, 0.2f32, 30.0f32, 0.10f32), (-27.0, -4.0, 0.9, 22.0, -0.14), (26.0, 2.0, -0.7, 24.0, 0.16), (-36.0, 24.0, 2.0, 20.0, 0.22), (36.0, 32.0, -1.9, 21.0, -0.20), (-14.0, 42.0, 1.4, 18.0, 0.12), (15.0, 44.0, -1.2, 19.0, -0.1), (44.0, -14.0, 0.3, 16.0, 0.3), (-46.0, -12.0, -0.3, 17.0, -0.26)];
            for (i, (x, y, a, l, lean)) in fleet.into_iter().enumerate() { locked(b, small, set(on(HALL.x + x, HALL.y + y), a) * Mat4::from_quat(Quat::from_rotation_y(lean) * Quat::from_rotation_x(0.05 * (i as f32).sin())), l, i as i32) }
            for i in 0..46 { let a = i as f32 * 2.4; let r = 10.0 + 54.0 * (i as f32 / 46.0).sqrt(); let q = HALL + Vec2::from_angle(a) * r; if land.road(q).0 < 4.0 || fleet.iter().any(|f| (HALL + Vec2::new(f.0, f.1)).distance(q) < f.3 * 0.55) { continue } let s = 1.0 + 1.6 * hash(i, 1, 7290); p.prop_as("floe2", Mat4::from_scale_rotation_translation(Vec3::new(s, s, s * 2.0), Quat::from_rotation_z(a) * Quat::from_rotation_x(0.5 + 0.6 * hash(i, 2, 7290)), land.on(q)), ONE) }
            crate::camps::fire(b, small, c + Vec3::new(-6.0, -24.0, 0.0), true, 5);
            for (i, x) in [-16.0f32, 10.0, 18.0].into_iter().enumerate() { stall(b, set(on(x, 56.0), 0.0), i + 2, [cloth, Surface::Shutter, cloth][i]) }
        }
        K::Lamps => {
            // three firs as old as the isle, a house round each of them, bridges from one to the next, and a lamp wherever there's a place for one
            keep.push((HALL, 42.0));
            let trees = [(-18.0f32, -6.0f32, 11.0f32, 9.0f32), (17.0, -2.0, 12.5, 11.0), (0.0, 22.0, 14.0, 13.5)];
            let mut decks = vec![];
            for (i, (x, y, s, up)) in trees.into_iter().enumerate() {
                let o = on(HALL.x + x, HALL.y + y);
                p.prop_as("snowpine", Mat4::from_scale_rotation_translation(Vec3::new(s * 0.72, s * 0.72, s * 1.25), Quat::from_rotation_z(i as f32), o + Vec3::Z * (up - 1.0)), ONE);
                tube(b.mesh(Surface::Timber), &[o - Vec3::Z * 1.0, o + Vec3::Z * up * 0.5, o + Vec3::Z * (up + 6.0)], |t| 1.9 - 0.9 * t, 11);
                let d = o + Vec3::Z * up;
                for j in 0..12 { let a = j as f32 / 12.0 * TAU; let t = Quat::from_rotation_z(a); b.boxr(Surface::Door, d + t * Vec3::new(3.6, 0.0, -0.1), Vec3::new(4.2, 2.5, 0.24), t); b.boxr(Surface::Timber, d + t * Vec3::new(5.5, 0.0, 0.5), Vec3::new(0.16, 0.16, 1.2), t); glow(small, d + t * Vec3::new(5.5, 0.0, 1.35), Vec3::new(0.26, 0.26, 0.4)); if j % 2 == 0 { tube(b.mesh(Surface::Timber), &[d + t * Vec3::new(5.0, 0.0, -0.2), d + t * Vec3::new(1.3, 0.0, -3.6)], |_| 0.18, 5) } }
                cabin(b, small, set(d + Vec3::new(0.0, 0.0, 0.05), [2.3, -2.3, 0.0][i]) * Mat4::from_translation(Vec3::new(0.0, 0.6, 0.0)), 4.8, 4.8, &Cabin { stone: 0.0, tall: 2.4, steep: 1.3, ..LODGE }, i as i32 * 2);
                for j in 0..(up / 0.42) as i32 { b.boxr(Surface::Timber, o + Vec3::new(0.0, -2.3, 0.3 + 0.42 * j as f32), Vec3::new(1.1, 0.12, 0.1), Quat::IDENTITY) }
                decks.push(d);
            }
            for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] { let (a, c) = (decks[i], decks[j]); let d = (c - a).truncate().normalize().extend(0.0); rope_bridge(p, a + d * 5.3, c - d * 5.3, 0.14) }
            for i in 0..if low { 24 } else { 60 } { let a = i as f32 * 2.4; let r = 8.0 + 30.0 * (i as f32 / 60.0).sqrt(); let q = HALL + Vec2::from_angle(a) * r; if land.road(q).0 < 3.0 { continue } glow(small, land.on(q) + Vec3::Z * (0.5 + 7.0 * hash(i, 1, 7300)), Vec3::new(0.24, 0.24, 0.36)) }
            crate::camps::fire(b, small, on(0.0, 76.0), false, 4);
        }
        K::Aurora => {
            // the observatory: a round hall, its dome split open to the north and a telescope as long as a ship looking out of it
            let c = on(0.0, 96.0);
            keep.push((Vec2::new(0.0, 96.0), 26.0));
            let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
            lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(14.0, -2.0), (14.0, 0.5), (12.6, 0.6), (12.6, 7.4), (13.3, 7.7), (13.3, 8.5), (12.2, 8.6), (11.6, 8.6)], 40, false);
            for i in 0..16 { let a = i as f32 / 16.0 * TAU; let t = Quat::from_rotation_z(a + FRAC_PI_2); let o = c + Vec3::new(a.cos() * 12.7, a.sin() * 12.7, 0.0); b.boxr(Surface::PaleStone, o + Vec3::Z * 4.0, Vec3::new(0.9, 0.7, 7.0), t); if i % 2 == 1 { continue } let e = c + Vec3::new((a + 0.196).cos() * 12.6, (a + 0.196).sin() * 12.6, 4.2); let t = Quat::from_rotation_z(a + 0.196 + FRAC_PI_2); b.boxr(Surface::Frame, e, Vec3::new(1.9, 0.3, 3.8), t); b.boxr(Surface::LitGlass, e, Vec3::new(1.5, 0.42, 3.4), t) }
            let (n, m) = if low { (9usize, 25usize) } else { (16, 49) };
            crate::far::sheet(b.mesh(Surface::Slate), n, m, true, |i, j| { let (e, a) = (i as f32 / (n - 1) as f32 * 1.5, 3.0 * FRAC_PI_2 + 0.26 + j as f32 / (m - 1) as f32 * (TAU - 0.52)); v(a.cos() * 12.0 * e.cos(), a.sin() * 12.0 * e.cos(), 8.5 + 11.5 * e.sin()) });
            for s in [-1.0f32, 1.0] { let l: Vec<Vec3> = (0..=12).map(|i| { let (e, a) = (i as f32 / 12.0 * 1.5, 3.0 * FRAC_PI_2 + s * 0.26); v(a.cos() * 12.1 * e.cos(), a.sin() * 12.1 * e.cos(), 8.5 + 11.6 * e.sin()) }).collect(); tube(b.mesh(gold), &l, |_| 0.24, 7) }
            for i in 0..4 { let a = 0.6 + i as f32 * 0.9; blanket(b, v(a.cos() * 3.0, a.sin() * 3.0, 19.4), Vec3::new(a.cos() * 5.5, a.sin() * 5.5, -3.8), Vec3::new(-a.sin() * 5.0, a.cos() * 5.0, 0.0), 0.4, i) }
            p.prop("telescope", v(0.0, 2.0, 7.4), 0.0, 5.2, ONE);
            b.boxr(Surface::Shutter, v(0.0, -12.8, 2.0), Vec3::new(2.6, 0.6, 4.0), Quat::IDENTITY);
            for i in 0..4 { b.boxr(Surface::Stone, v(0.0, -14.4 - 0.6 * i as f32, 0.45 - 0.25 * i as f32), Vec3::new(5.0, 0.7, 0.5), Quat::IDENTITY) }
            // the heavens in brass, out on the terrace
            p.prop("orrery", v(-15.5, -9.0, 0.0), 0.3, 1.5, [0.72, 0.76, 0.82]);
            p.prop("telescope", v(16.0, -8.0, 0.0), -0.5, 1.2, ONE);
            for i in 0..14 { let a = i as f32 / 14.0 * TAU; if (a - 3.0 * FRAC_PI_2).abs() < 0.3 { continue } let q = Vec2::new(0.0, 96.0) + Vec2::from_angle(a) * 19.0; lamp(b, land.on(q), 2.8) }
        }
        K::Anvil => {
            // the forge at the mountain's foot: an anvil as big as a house, chimneys, a river of slag down from the top
            let c = on(0.0, 62.0);
            keep.push((Vec2::new(0.0, 62.0), 34.0));
            let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
            b.boxr(Surface::Stone, v(0.0, 2.0, 1.0), Vec3::new(13.0, 9.0, 3.0), Quat::IDENTITY);
            b.boxr(Surface::Iron, v(0.0, 2.0, 3.2), Vec3::new(8.4, 5.4, 1.8), Quat::IDENTITY);
            b.boxr(Surface::Iron, v(0.0, 2.0, 5.0), Vec3::new(5.0, 3.6, 2.4), Quat::IDENTITY);
            b.boxr(Surface::Iron, v(0.4, 2.0, 7.4), Vec3::new(11.0, 5.0, 2.6), Quat::IDENTITY);
            lathe(b.mesh(Surface::Iron), Mat4::from_rotation_translation(Quat::from_rotation_y(-FRAC_PI_2), v(-4.8, 2.0, 7.7)), &[(1.9, 0.0), (1.5, 2.2), (0.8, 4.4), (0.1, 5.8)], 16, false);
            b.boxr(Surface::LitGlass, v(1.5, 2.0, 8.8), Vec3::new(4.4, 1.1, 0.5), Quat::from_rotation_z(0.2));
            // the hammer over it, in its frame
            for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(s * 7.8, 2.0, 9.0), Vec3::new(1.2, 1.4, 20.0), Quat::from_rotation_y(-s * 0.05)); tube(b.mesh(Surface::Timber), &[v(s * 12.0, 2.0, 0.0), v(s * 7.6, 2.0, 11.0)], |_| 0.5, 6) }
            b.boxr(Surface::Timber, v(0.0, 2.0, 18.6), Vec3::new(18.0, 1.8, 1.4), Quat::IDENTITY);
            b.boxr(Surface::Timber, v(1.5, 2.0, 15.6), Vec3::new(1.0, 1.0, 6.0), Quat::IDENTITY);
            b.boxr(Surface::Iron, v(1.5, 2.0, 12.6), Vec3::new(5.0, 3.6, 3.2), Quat::IDENTITY);
            b.boxr(gold, v(1.5, 2.0, 12.6), Vec3::new(5.1, 3.7, 0.5), Quat::IDENTITY);
            for (i, (x, y, h)) in [(-20.0f32, 14.0f32, 15.0f32), (-14.0, 20.0, 19.0), (20.0, 15.0, 17.0), (14.0, 21.0, 13.0)].into_iter().enumerate() { let o = on(x, 62.0 + y); lathe(b.mesh(Surface::Brick), Mat4::from_translation(o), &[(2.6, -1.0), (2.2, 2.0), (1.5, h), (1.8, h + 0.3), (1.8, h + 1.0), (1.2, h + 1.0)], 14, false); glow(small, o + Vec3::new(0.0, -2.2, 1.2), Vec3::new(1.5, 0.5, 1.4)); smoke(small, o + Vec3::Z * (h + 1.6), 1.1, 5, i as i32) }
            for s in [-1.0f32, 1.0] { p.prop("bearpost", v(s * 9.5, -14.0, 0.0), -s * 0.3, 2.3, ONE); for i in 0..3 { p.prop("minecart", on(s * (17.0 + 2.4 * i as f32), 50.0 - 2.0 * i as f32), 0.5 * i as f32, 1.5, ONE) } }
            // slag
            let mut line = vec![];
            for i in 0..26 { let y = 166.0 - 3.3 * i as f32; let x = 7.0 * (y * 0.09).sin() + 3.0 * (y * 0.031).cos(); line.push(land.on(Vec2::new(x, y)) + Vec3::Z * 0.12) }
            tube(b.mesh(Surface::LitGlass), &line, |t| 1.3 - 0.5 * t, 7);
            for (i, q) in line.iter().enumerate() { keep.push((q.truncate(), 4.0)); for s in [-1.0f32, 1.0] { lump(b.mesh(Surface::Iron), *q + Vec3::new(s * 1.7, 0.0, 0.0), Vec3::new(0.9, 2.2, 0.6), Quat::from_rotation_z(i as f32), 5, |_| 1.0) } }
            smoke(small, on(0.0, 172.0) + Vec3::Z * 8.0, 5.0, 6, 2);
        }
        K::Skate => {
            // the lake: fishing huts over holes, a ring swept for skating with flags round it, a slide cut in the bank
            keep.push((LAKE.0, 58.0));
            let m = LAKE.0;
            for i in 0..26 { let a = i as f32 / 26.0 * TAU; let o = land.on(m + Vec2::from_angle(a) * 25.0); b.boxr(Surface::Timber, o + Vec3::Z * 0.9, Vec3::new(0.12, 0.12, 2.2), Quat::IDENTITY); small.boxr([cloth, gold, Surface::Shutter, Surface::Frame][i % 4], o + Vec3::new(0.45, 0.0, 1.75), Vec3::new(0.9, 0.05, 0.5), Quat::IDENTITY); if i % 3 == 0 { glow(small, o + Vec3::Z * 2.2, Vec3::new(0.28, 0.28, 0.4)) } }
            for (i, a) in [0.3f32, 0.75, 1.3, 1.9, 2.5, 2.95, 3.5].into_iter().enumerate() {
                let q = m + Vec2::from_angle(a) * 36.0;
                let at = set(land.on(q), facing(q, m));
                cabin(b, small, at, 3.1, 3.1, &Cabin { stone: 0.0, tall: 2.1, steep: 0.9, wall: [Surface::Shutter, Surface::Awning, Surface::Plaster][i % 3], trim: Surface::Frame }, i as i32 * 2);
                let o = at.transform_point3(Vec3::new(3.2, -1.5, 0.0));
                lathe(b.mesh(Surface::Snow), Mat4::from_translation(o), &[(1.0, -0.1), (0.8, 0.22), (0.55, 0.05)], 12, false); lathe(b.mesh(Surface::Iron), Mat4::from_translation(o), &[(0.58, 0.04), (0.01, 0.04)], 12, true);
                tube(b.mesh(Surface::Timber), &[o + Vec3::new(1.1, 0.0, 0.0), o + Vec3::new(0.6, 0.0, 1.3), o + Vec3::new(-0.1, 0.0, 1.7)], |_| 0.04, 4);
            }
            for i in 0..5 { let a = i as f32 * 1.3; p.prop("snowman", land.on(m + Vec2::from_angle(a + 0.4) * (8.0 + i as f32)), a, 1.2 + 0.3 * (i % 2) as f32, ONE) }
            let c = land.on(m);
            p.prop("icespire", c, 0.0, 1.6, ONE);
            lathe(b.mesh(Surface::Snow), Mat4::from_translation(c), &[(2.6, -0.1), (2.4, 0.4), (1.6, 0.5)], 18, false);
            for (i, x) in [-19.0f32, -12.0, 12.0, 19.0].into_iter().enumerate() { stall(b, set(on(x, 40.0), 0.0), i, [cloth, Surface::Shutter][i % 2]) }
            for i in 0..4 { p.prop("sled", on(-27.0, 42.0 + 3.0 * i as f32), 1.2, 1.3, ONE) }
        }
        K::Rime => {
            // the meeting-house: an igloo you could turn a ship round in, with five more grown onto it
            keep.push((HALL, 36.0));
            let c = on(0.0, 88.0);
            p.prop("igloo", c, 0.0, 12.5, ONE);
            for (i, a) in [0.35f32, 1.1, 2.04, 2.8].into_iter().enumerate() { let q = Vec2::new(0.0, 88.0) + Vec2::from_angle(a) * 18.5; p.prop("igloo", land.on(q), a + FRAC_PI_2, 5.4 + 0.8 * (i % 2) as f32, ONE) }
            for s in [-1.0f32, 1.0] { let o = c + Vec3::new(s * 7.4, -17.0, 0.0); tube(b.mesh(Surface::Frame), &[o - Vec3::Z * 0.5, o + Vec3::new(s * 0.8, 0.0, 3.6), o + Vec3::new(-s * 1.4, 0.0, 8.0), o + Vec3::new(-s * 6.6, 0.0, 10.4)], |t| 0.66 - 0.40 * t, 10); glow(small, o + Vec3::new(-s * 2.0, 0.0, 7.0), Vec3::new(0.4, 0.4, 0.6)) }
            // kayaks on racks, fish drying, an ice-slide down to the beach
            for i in 0..6 { let o = on(-30.0 + 2.2 * (i % 3) as f32, 58.0 + 9.0 * (i / 3) as f32); lump(b.mesh([cloth, Surface::Shutter, Surface::Frame][i % 3]), o + Vec3::Z * 1.1, Vec3::new(0.42, 3.0, 0.28), Quat::IDENTITY, 9, |_| 1.0); for y in [-1.4f32, 1.4] { b.boxr(Surface::Timber, o + Vec3::new(0.0, y, 0.4), Vec3::new(1.4, 0.14, 1.2), Quat::IDENTITY) } }
            for i in 0..5 { let o = on(24.0 + 3.4 * (i % 2) as f32, 54.0 + 4.0 * i as f32); for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, o + Vec3::new(s * 1.3, 0.0, 1.0), Vec3::new(0.12, 0.12, 2.4), Quat::IDENTITY) } for j in 0..6 { lump(small.mesh(Surface::Plaster), o + Vec3::new(-1.1 + 0.44 * j as f32, 0.0, 1.6), Vec3::new(0.10, 0.05, 0.38), Quat::IDENTITY, 5, |_| 1.0) } b.boxr(Surface::Timber, o + Vec3::Z * 2.05, Vec3::new(2.9, 0.1, 0.1), Quat::IDENTITY) }
            for (i, a) in [3.9f32, 4.4, 5.1, 5.5].into_iter().enumerate() { let q = HALL + Vec2::from_angle(a) * 27.0; if land.road(q).0 > 4.0 { p.prop("icespire", land.on(q), a, 1.6 + 0.5 * (i % 2) as f32, ONE) } }
        }
        K::Falls => {
            // the fall, frozen as it fell: three drops of blue ice, a stair beside it, houses on the shelves
            keep.push((Vec2::new(0.0, 100.0), 30.0));
            let x0 = 0.0f32;
            let n = if low { 26 } else { 60 };
            for i in 0..n {
                let h = |s: i32| hash(i, s, 7310);
                let x = x0 + (h(1) - 0.5) * 22.0;
                let mut y = 52.0;
                // (each rope of ice down the face of every step it comes to)
                while y < 140.0 { let (a, c) = (land.at(Vec2::new(x, y)), land.at(Vec2::new(x, y + 5.0))); if c - a > 6.0 { let top = land.at(Vec2::new(x, y + 7.0)) + 0.4; let w = 0.5 + 0.9 * h(2); tube(b.mesh(Surface::Plaster), &[Vec3::new(x, y + 7.0, top), Vec3::new(x, y + 3.0 - h(3), top - 0.5), Vec3::new(x, y + 0.4 - h(3), (top + a) * 0.5), Vec3::new(x, y - 0.6 - h(3), a - 0.4)], |t| w * (0.7 + 0.7 * t), 7); y += 12.0 } else { y += 1.0 } }
            }
            for i in 0..9 { let o = on(x0 - 11.0 + 2.7 * i as f32, 54.0 - 2.0 * (i as f32 * 1.7).sin()); p.prop("icespire", o, i as f32, 1.6 + 1.3 * hash(i, 4, 7310), ONE) }
            lathe(b.mesh(Surface::Plaster), Mat4::from_translation(on(0.0, 42.0) + Vec3::Z * 0.1), &[(12.0, 0.0), (0.01, 0.0)], 26, true);
            for (i, (x, y)) in [(-26.0f32, 84.0f32), (-38.0, 86.0), (27.0, 84.0), (39.0, 87.0), (-27.0, 112.0), (28.0, 112.0), (41.0, 114.0), (-40.0, 113.0)].into_iter().enumerate() { let round = |q: Vec2| (0..8).map(|e| land.at(q + Vec2::from_angle(e as f32 * 0.785) * 4.6)).fold((f32::MAX, f32::MIN), |a, h| (a.0.min(h), a.1.max(h))); let q = (0..24).map(|j| Vec2::new(x, y - 12.0 + j as f32)).min_by(|a, b| { let (a, b) = (round(*a), round(*b)); (a.1 - a.0).total_cmp(&(b.1 - b.0)) }).unwrap_or(Vec2::new(x, y)); let o = round(q).1; keep.push((q, 7.0)); b.boxr(Surface::Stone, q.extend(o - 4.0), Vec3::new(8.4, 8.6, 8.4), Quat::IDENTITY); cabin(b, small, set(q.extend(o + 0.2), 0.0), 6.4, 6.6, &Cabin { tall: 3.6, steep: 1.3, ..LODGE }, i as i32); glow(small, q.extend(o + 1.8) + Vec3::new(2.6, -4.4, 0.0), Vec3::new(0.3, 0.3, 0.5)) }
            for s in [-1.0f32, 1.0] { lamp(b, on(s * 13.5, 40.0), 3.2); seat(b, on(s * 10.0, 30.0), 0.0) }
        }
        K::Tallow => {
            // the candles: nobody remembers who lit them
            keep.push((HALL, 38.0));
            for i in 0..26 {
                let a = i as f32 * 2.4; let r = 5.0 + 31.0 * (i as f32 / 26.0).sqrt();
                let q = HALL + Vec2::from_angle(a) * if i == 0 { 0.0 } else { r };
                if land.road(q).0 < 4.5 { continue }
                let s = if i == 0 { 9.0 } else { 2.0 + 4.6 * hash(i, 1, 7320) };
                let fat = 0.7 + 0.5 * hash(i, 2, 7320);
                p.prop_as("candle", Mat4::from_scale_rotation_translation(Vec3::new(s * fat, s * fat, s), Quat::from_rotation_z(a), land.on(q) - Vec3::Z * 0.1), WAX[i as usize % WAX.len()]);
                let top = land.on(q) + Vec3::Z * (s * 3.05);
                for (j, (z, w)) in [(0.10f32, 0.10f32), (0.24, 0.13), (0.42, 0.08), (0.56, 0.04)].into_iter().enumerate() { glow(small, top + Vec3::Z * z * s + Vec3::X * 0.04 * s * j as f32 * 0.3, Vec3::new(w * 2.0 * s, w * 2.0 * s, 0.2 * s)) }
            }
            // ladders and a walk round the great one, for whoever trims it
            let c = on(0.0, 84.0);
            for j in 0..12 { let a = j as f32 / 12.0 * TAU; let t = Quat::from_rotation_z(a); b.boxr(Surface::Door, c + t * Vec3::new(5.6, 0.0, 17.0), Vec3::new(2.2, 3.1, 0.2), t); b.boxr(Surface::Timber, c + t * Vec3::new(6.6, 0.0, 17.7), Vec3::new(0.14, 0.14, 1.5), t); tube(b.mesh(Surface::Timber), &[c + t * Vec3::new(6.2, 0.0, 16.9), c + t * Vec3::new(4.4, 0.0, 14.4)], |_| 0.14, 5) }
            for j in 0..40 { b.boxr(Surface::Timber, c + Vec3::new(0.0, -6.0, 0.4 + 0.42 * j as f32), Vec3::new(1.0, 0.12, 0.1), Quat::IDENTITY) }
            for s in [-1.0f32, 1.0] { tube(b.mesh(Surface::Timber), &[c + Vec3::new(s * 0.55, -6.0, 0.0), c + Vec3::new(s * 0.55, -6.0, 18.0)], |_| 0.08, 5) }
            for (i, x) in [-17.0f32, 17.0].into_iter().enumerate() { stall(b, set(on(x, 42.0), 0.0), i + 3, [cloth, Surface::Shutter][i]) }
        }
        K::Globe => {
            // a dome of glass over a garden where it's always June
            keep.push((HALL, 36.0));
            let c = on(0.0, 84.0);
            lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(29.6, -1.2), (29.6, 1.0), (28.2, 1.15), (28.0, 0.0)], 56, false);
            ribs(b, c + Vec3::Z * 1.0, 28.6, 25.0, if low { 14 } else { 24 }, 6, 0.16);
            crate::far::sheet(small.mesh(Surface::Snow), if low { 4 } else { 7 }, if low { 15 } else { 31 }, true, |i, j| { let (e, a) = (1.18 + i as f32 / if low { 3.0 } else { 6.0 } * 0.39, j as f32 / if low { 14.0 } else { 30.0 } * TAU); let e = if i == 0 { e + 0.12 * (a * 5.0).sin() } else { e }; c + Vec3::new(a.cos() * 28.8 * e.cos(), a.sin() * 28.8 * e.cos(), 1.0 + 25.3 * e.sin()) });
            lump(small.mesh(gold), c + Vec3::Z * 27.2, Vec3::new(0.9, 0.9, 1.5), Quat::IDENTITY, 9, |_| 1.0);
            // (steps up over the kerb at the door, and down again inside)
            for i in 0..4 { let z = 1.16 - 0.27 * i as f32; b.boxa(Surface::PaleStone, c + Vec3::new(-2.0, -30.0 - 0.45 * i as f32, z - 2.2), c + Vec3::new(2.0, -27.6 + 0.45 * i as f32, z)) }
            // the door through it, and inside: trees in leaf, beds of flowers, a pool, a white summer-house
            for s in [-1.0f32, 1.0] { b.boxr(Surface::PaleStone, c + Vec3::new(s * 2.6, -28.9, 2.6), Vec3::new(1.2, 2.6, 5.6), Quat::IDENTITY) }
            b.boxr(Surface::PaleStone, c + Vec3::new(0.0, -28.9, 5.6), Vec3::new(7.2, 2.8, 0.9), Quat::IDENTITY);
            for i in 0..11 { let a = i as f32 * 2.4 + 0.5; let r = 12.0 + 10.0 * hash(i, 1, 7330); let q = HALL + Vec2::from_angle(a) * r; if q.x.abs() < 3.5 && q.y < 84.0 { continue } let o = land.on(q); let t = 5.0 + 3.0 * hash(i, 2, 7330); p.trees.push(Mat4::from_scale_rotation_translation(Vec3::new(t * 1.3, t * 1.3, t), Quat::from_rotation_z(a), o - Vec3::Z * 0.3)); p.stem(o - Vec3::Z * 0.3, 0.3, 3.0) }
            for i in 0..14 { let a = i as f32 / 14.0 * TAU + 0.2; let o = c + Vec3::new(a.cos() * 9.5, a.sin() * 9.5, 0.0); if o.y < c.y && (o.x - c.x).abs() < 2.5 { continue } for j in 0..5 { let e = a + 0.05 * j as f32; let z = o + Vec3::new(e.cos() * 0.7 * (j % 3) as f32, e.sin() * 0.7 * (j % 3) as f32, 0.25); lump(small.mesh(Surface::Leaf), z, Vec3::new(0.55, 0.55, 0.4), Quat::IDENTITY, 5, |_| 1.0); lump(small.mesh([cloth, gold, Surface::Frame, Surface::Shutter][(i + j) % 4]), z + Vec3::Z * 0.42, Vec3::splat(0.17), Quat::IDENTITY, 5, |_| 1.0) } }
            lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(6.0, -0.4), (6.0, 0.5), (5.3, 0.55), (5.2, 0.2)], 28, false);
            lathe(b.mesh(Surface::Plaster), Mat4::from_translation(c + Vec3::Z * 0.36), &[(5.3, 0.0), (0.01, 0.0)], 28, true);
            for i in 0..6 { let a = i as f32 / 6.0 * TAU; b.cyl(Surface::Frame, c + Vec3::new(a.cos() * 2.4, a.sin() * 2.4, 0.2), 0.16, 3.4, 9, true) }
            lathe(b.mesh(Surface::Shutter), Mat4::from_translation(c + Vec3::Z * 3.6), &[(3.0, 0.0), (2.3, 0.9), (1.0, 1.9), (0.001, 2.4)], 20, true);
            for s in [-1.0f32, 1.0] { seat(b, c + Vec3::new(s * 7.6, 0.0, 0.0), s * FRAC_PI_2); p.prop("snowman", c + Vec3::new(s * 6.0, -33.0, 0.0), 0.0, 1.5, ONE) }
        }
        K::Fjord => {
            // the iron gate across the way in, chains as thick as a man from wall to wall, and the harbour of the Navy's northern guns behind it
            keep.push((HALL, 44.0));
            let c = on(0.0, 84.0);
            for s in [-1.0f32, 1.0] { let o = on(s * 12.5, 32.0); b.boxr(Surface::Stone, o + Vec3::Z * 7.0, Vec3::new(8.0, 8.0, 17.0), Quat::IDENTITY); crate::doom::teeth(b, o + Vec3::new(-4.0, -4.0, 15.4), o + Vec3::new(4.0, -4.0, 15.4), 1.0); b.cone(Surface::Slate, o + Vec3::Z * 15.6, 4.6, 7.0, 4); blanket(b, o + Vec3::new(-3.0, -2.8, 17.4), Vec3::Y * 5.6, Vec3::X * 6.0, 0.4, 3); crate::sky::hanging(small, o + Vec3::new(0.0, -4.1, 12.5), Vec3::NEG_Y, 3.0, 7.0); glow(small, o + Vec3::new(-s * 4.3, -2.0, 5.0), Vec3::new(0.5, 0.5, 0.8)) }
            for z in [9.5f32, 12.5] { for i in 0..14 { let u = (i as f32 + 0.5) / 14.0; let o = on(0.0, 32.0).with_x(-8.5 + 17.0 * u) + Vec3::Z * (z - 2.4 * 4.0 * u * (1.0 - u)); lump(b.mesh(Surface::Iron), o, Vec3::new(0.85, if i % 2 == 0 { 0.5 } else { 0.18 }, if i % 2 == 0 { 0.18 } else { 0.5 }), Quat::IDENTITY, 7, |_| 1.0) } }
            b.boxr(Surface::Iron, on(0.0, 32.0) + Vec3::Z * 15.0, Vec3::new(18.0, 1.6, 1.2), Quat::IDENTITY);
            // the keep, and guns on a terrace either side of it
            b.boxr(Surface::Stone, c + Vec3::new(0.0, 16.0, 6.0), Vec3::new(30.0, 14.0, 16.0), Quat::IDENTITY);
            crate::doom::teeth(b, c + Vec3::new(-15.0, 9.0, 14.0), c + Vec3::new(15.0, 9.0, 14.0), 1.0);
            b.boxr(Surface::Stone, c + Vec3::new(0.0, 18.0, 17.0), Vec3::new(13.0, 9.0, 12.0), Quat::IDENTITY);
            b.cone(Surface::Slate, c + Vec3::new(0.0, 18.0, 23.0), 9.4, 10.0, 4);
            for s in [-1.0f32, 1.0] { blanket(b, c + Vec3::new(if s < 0.0 { -14.6 } else { 7.0 }, 9.4, 14.05), Vec3::Y * 12.6, Vec3::X * 7.6, 0.5, 2 + s as i32); for i in 0..3 { let g = on(s * 31.0, 66.0 + 12.0 * i as f32); b.boxr(Surface::PaleStone, g + Vec3::Z * 0.5, Vec3::new(5.0, 5.0, 2.0), Quat::IDENTITY); crate::settle::gun(b, Mat4::from_rotation_translation(Quat::from_rotation_z(PI), g + Vec3::Z * 1.5)) } }
            for i in 0..5 { for z in [4.5f32, 9.5] { let x = -11.0 + 5.5 * i as f32; if i == 2 && z < 5.0 { continue } b.boxr(Surface::Frame, c + Vec3::new(x, 8.98, z), Vec3::new(1.5, 0.2, 2.2), Quat::IDENTITY); b.boxr(Surface::LitGlass, c + Vec3::new(x, 8.92, z), Vec3::new(1.1, 0.2, 1.8), Quat::IDENTITY) } }
            b.boxr(Surface::Shutter, c + Vec3::new(0.0, 8.9, 2.6), Vec3::new(4.2, 0.5, 5.2), Quat::IDENTITY);
            crate::sky::hanging(small, c + Vec3::new(-6.0, 8.8, 13.0), Vec3::NEG_Y, 2.6, 7.0); crate::sky::hanging(small, c + Vec3::new(6.0, 8.8, 13.0), Vec3::NEG_Y, 2.6, 7.0);
            for s in [-1.0f32, 1.0] { for i in 0..3 { lamp(b, on(s * 9.0, 52.0 + 11.0 * i as f32), 3.0) } }
        }
        K::Sledge => {
            // the run: a trough of ice from the top of the hill, twice round and out over the village, and the den at the top of it
            let path: Vec<Vec3> = (0..72).map(|i| { let u = i as f32 / 71.0; let a = FRAC_PI_2 + u * TAU * 1.55; let r = 12.0 + 62.0 * u; let q = Vec2::new(0.0, 158.0) + Vec2::new(a.cos() * r, a.sin() * r * 0.82); land.on(q) + Vec3::Z * (1.0 + 2.4 * (u * 22.0).sin().max(0.0)) }).collect();
            let at = |i: usize| { let d = (path[(i + 1).min(71)] - path[i.saturating_sub(1)]).truncate().normalize_or(Vec2::Y); Vec3::new(d.y, -d.x, 0.0) };
            crate::far::sheet(b.mesh(Surface::Plaster), 72, 7, true, |i, j| { let e = j as f32 / 3.0 - 1.0; path[i] + at(i) * e * 1.9 + Vec3::Z * (1.15 * e.abs().powi(2) - 0.1) });
            for i in (0..72).step_by(if low { 4 } else { 2 }) { let q = path[i]; if i % 4 == 0 { keep.push((q.truncate(), 3.4)) } let g = land.on(q.truncate()); for s in [-1.0f32, 1.0] { let o = q + at(i) * s * 1.9; b.boxr(Surface::Timber, (o + g.with_x(o.x).with_y(o.y)) / 2.0 + Vec3::Z * 0.5, Vec3::new(0.18, 0.18, (o.z - g.z).abs() + 1.8), Quat::IDENTITY); if i % 8 == 0 { small.boxr([cloth, gold, Surface::Shutter][i / 8 % 3], o + Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.08, 0.9, 0.55), Quat::from_rotation_z(at(i).y.atan2(at(i).x))) } } }
            for i in [6usize, 21, 38, 55] { let d = Vec3::new(-at(i).y, at(i).x, 0.0); p.prop("sled", path[i] + Vec3::Z * 0.1, d.y.atan2(d.x) + FRAC_PI_2, 1.2, ONE) }
            let c = on(0.0, 176.0);
            keep.push((Vec2::new(0.0, 176.0), 9.0));
            cabin(b, small, set(c, 0.0), 8.0, 8.0, &Cabin { tall: 3.0, steep: 1.5, ..LODGE }, 4);
            tube(b.mesh(Surface::Timber), &[c + Vec3::new(5.0, 4.0, 0.0), c + Vec3::new(5.0, 4.0, 15.0)], |_| 0.2, 7); small.boxr(cloth, c + Vec3::new(7.2, 4.0, 13.0), Vec3::new(4.0, 0.08, 2.6), Quat::IDENTITY); lump(small.mesh(Surface::Frame), c + Vec3::new(7.2, 3.9, 13.1), Vec3::new(0.6, 0.12, 0.7), Quat::IDENTITY, 7, |_| 1.0);
            // the kennels and the start of the long race
            keep.push((Vec2::new(0.0, 50.0), 24.0));
            for i in 0..9 { let (x, y) = (-18.0 + 9.0 * (i % 5) as f32, 54.0 + 9.0 * (i / 5) as f32); let o = on(x, y); if land.road(o.truncate()).0 < 3.0 { continue } if i % 2 == 0 { p.prop("sled", o, 0.0, 1.5, ONE) } else { b.boxr(Surface::Timber, o + Vec3::Z * 0.6, Vec3::new(1.6, 2.0, 1.4), Quat::IDENTITY); b.boxr(Surface::Snow, o + Vec3::Z * 1.38, Vec3::new(1.9, 2.3, 0.3), Quat::IDENTITY); b.boxr(Surface::Iron, o + Vec3::new(0.0, -1.02, 0.5), Vec3::new(0.8, 0.06, 1.0), Quat::IDENTITY) } }
            let g = [-7.0f32, 7.0].map(|x| pole(b, on(x, 36.0), 7.0)); crate::towns::bunting(small, g[0], g[1], &[cloth, gold, Surface::Shutter, Surface::Frame]);
        }
        _ => {
            // the ring: twenty stones three times a giant's height, lintels on some of them still, and the one in the middle
            keep.push((HALL, 40.0));
            let tall = 4.6f32;
            for i in 0..20 {
                let a = (i as f32 + 0.5) / 20.0 * TAU;
                let q = HALL + Vec2::from_angle(a) * 30.0;
                let fallen = matches!(i, 3 | 11);
                let t = Quat::from_rotation_z(a - FRAC_PI_2) * Quat::from_rotation_x(if fallen { 1.4 } else { 0.05 * (i as f32 * 2.0).sin() });
                p.prop_as("menhir", Mat4::from_scale_rotation_translation(Vec3::new(4.2, 4.2, tall), t, land.on(q) + Vec3::Z * if fallen { 0.8 } else { -0.6 }), ONE);
                if matches!(i, 0 | 1 | 6 | 7 | 8 | 14 | 15) { let e = (i as f32 + 1.0) / 20.0 * TAU; let o = land.on(HALL + Vec2::from_angle(e) * 30.0); let w = Quat::from_rotation_z(e + FRAC_PI_2); b.boxr(Surface::PaleStone, o + Vec3::Z * (tall * 2.42 - 0.9), Vec3::new(10.6, 2.6, 2.0), w); blanket(b, o + Vec3::Z * (tall * 2.42 + 0.12) - w * Vec3::new(5.2, 1.2, 0.0), w * Vec3::X * 10.4, w * Vec3::Y * 2.4, 0.5, i) }
            }
            for i in 0..7 { let a = i as f32 / 7.0 * TAU + 0.2; if (a - 3.0 * FRAC_PI_2).abs() < 0.3 { continue } p.prop("menhir", land.on(HALL + Vec2::from_angle(a) * 15.0) - Vec3::Z * 0.4, a - FRAC_PI_2, 2.4, ONE) }
            let c = on(0.0, 84.0);
            p.prop_as("menhir", Mat4::from_scale_rotation_translation(Vec3::new(6.0, 6.0, 7.2), Quat::IDENTITY, c - Vec3::Z * 0.8), ONE);
            b.boxr(Surface::PaleStone, c + Vec3::new(0.0, -5.5, 0.5), Vec3::new(5.0, 2.6, 1.6), Quat::IDENTITY);
            for i in 0..5 { glow(small, c + Vec3::new(-1.8 + 0.9 * i as f32, -5.5, 1.5), Vec3::new(0.24, 0.24, 0.5)) }
            for s in [-1.0f32, 1.0] { p.prop("bearpost", on(s * 7.0, 48.0), 0.0, 2.6, ONE) }
            crate::camps::fire(b, small, on(-12.0, 66.0), true, 6);
        }
    }
    let _ = (TOWN, rock(k));
    // and on a few isles, a thing or two come ashore from the Meridian, or made at home after seeing her: no more than that
    // (Jacob: "You can add a little bit tech on some of the islands, but don't overdo them")
    for &(name, want, size) in gear(k) {
        let want = Vec2::from(want);
        // (the nearest place to where it's wanted that's off the road, out of everybody's yard, and near enough level)
        let found = (0..260).map(|i| want + Vec2::from_angle(i as f32 * 2.4) * 1.9 * (i as f32).sqrt()).find(|q| {
            let r = 1.5 * size;
            land.road(*q).0 > 2.6 + r && land.plot(*q) > 1.0 + r && land.inland(*q) > 10.0 && land.slope(*q).length() < 0.30 && !keep.iter().any(|(c, s)| c.distance(*q) < s + r) && !crate::more::wanted(land, *q, r + 0.6) && free(land, p, *q, r, false)
        });
        let Some(q) = found else { continue };
        let o = land.on(q);
        keep.push((q, 1.8 * size));
        p.prop(name, o - Vec3::Z * 0.05, if name == "stove" { 0.0 } else { 0.35 * (q.x * 0.1).sin() }, size, ONE);
        if name == "stove" { glow(small, o + Vec3::Z * 1.05 * size, Vec3::new(0.30, 0.30, 0.9) * size) }
    }
}

/// What there is of that on each: what, about where, how big. (Ten of the sixteen have none.)
fn gear(k: K) -> &'static [(&'static str, [f32; 2], f32)] {
    match k {
        K::Aurora => &[("eardish", [-34.0, 74.0], 1.7), ("eardish", [36.0, 78.0], 1.2)],
        K::Falls => &[("dynamo", [17.0, 46.0], 1.3), ("windmast", [-20.0, 30.0], 1.1)],
        K::Anvil => &[("dynamo", [-36.0, 48.0], 1.5)],
        K::Fjord => &[("eardish", [46.0, 110.0], 1.4)],
        K::Hearth => &[("stove", [-14.0, -40.0], 1.1), ("stove", [14.0, 10.0], 1.1)],
        K::Sledge => &[("windmast", [30.0, 30.0], 1.2), ("stove", [-20.0, 20.0], 1.0)],
        _ => &[],
    }
}

/// A ship held fast in the ice: her hull, two or three masts with what's left of their yards, lamps in her stern.
fn locked(b: &mut Builder, small: &mut Builder, at: Mat4, long: f32, k: i32) {
    let v = |x: f32, y: f32, z: f32| at.transform_point3(Vec3::new(x, y, z));
    let (_, q, _) = at.to_scale_rotation_translation();
    let (w, h) = (long * 0.15, long * 0.17);
    let (n, m) = if crate::low() { (9usize, 7usize) } else { (17, 11) };
    let wide = |u: f32| (1.0 - (2.0 * u - 0.75).max(0.0).powi(3) * 0.70 - (0.35 - u).max(0.0) * 0.6).max(0.02);
    // (bow to +y)
    for (s, e, lift) in [(Surface::Timber, 1.0f32, 0.0f32), (Surface::Door, 1.03, 0.62)] {
        crate::far::sheet(b.mesh(s), n, m, true, |i, j| { let u = i as f32 / (n - 1) as f32; let a = (j as f32 / (m - 1) as f32 * 2.0 - 1.0) * if lift > 0.0 { 1.0 } else { 1.0 }; let t = a.abs(); let z = if lift > 0.0 { h * (lift + 0.38 * t) } else { h * (t.powf(1.4)) - h * 0.35 }; let x = a.signum() * w * wide(u) * e * if lift > 0.0 { 0.96 + 0.06 * t } else { t.powf(0.45) }; if lift > 0.0 && t < 0.05 { v(0.0, long * (u - 0.5), h * 0.64) } else { v(x, long * (u - 0.5), z + h * 0.5 * (u - 0.6).max(0.0).powi(2) * 4.0) } });
    }
    for i in 0..if crate::low() { 6 } else { 14 } { let u = (i as f32 + 0.5) / 14.0 * if crate::low() { 2.2 } else { 1.0 }; for s in [-1.0f32, 1.0] { let o = v(s * w * wide(u) * 1.02, long * (u - 0.5), h * 1.06); b.boxr(Surface::Timber, o + Vec3::Z * 0.3, Vec3::new(0.16, 0.16, 1.0), q) } }
    blanket(b, v(-w * 0.72, -long * 0.38, h * 0.70), (v(0.0, long * 0.3, 0.0) - v(0.0, -long * 0.38, 0.0)) * 1.0, v(w * 1.44, 0.0, 0.0) - v(0.0, 0.0, 0.0), 0.4, k);
    // the cabin aft, lit
    b.boxr(Surface::Timber, v(0.0, -long * 0.40, h * 1.15), Vec3::new(w * 1.55, long * 0.18, h * 1.0), q);
    b.boxr(Surface::Snow, v(0.0, -long * 0.40, h * 1.68), Vec3::new(w * 1.7, long * 0.20, 0.35), q);
    for i in 0..3 { b.boxr(Surface::LitGlass, v((i as f32 - 1.0) * w * 0.48, -long * 0.495, h * 1.15), Vec3::new(w * 0.32, 0.2, h * 0.42), q) }
    for (i, (y, t)) in [(-0.14f32, 0.95f32), (0.16, 0.80), (0.34, 0.5)].into_iter().enumerate() {
        if i == 2 && long < 21.0 || i == 1 && k % 4 == 3 { continue }
        let top = long * t;
        tube(b.mesh(Surface::Timber), &[v(0.0, long * y, 0.0), v(0.0, long * y, top)], |u| long * 0.016 * (1.0 - 0.6 * u), 7);
        for (z, s) in [(0.48f32, 1.0f32), (0.76, 0.66)] { let (a, c) = (v(-w * 2.0 * s, long * y, top * z), v(w * 2.0 * s, long * y, top * (z + 0.03))); tube(b.mesh(Surface::Timber), &[a, c], |_| long * 0.008, 5); let l = c - a; for j in 0..6 { let e = a + l * (j as f32 + 0.5) / 6.0; lathe(small.mesh(Surface::Plaster), Mat4::from_translation(e), &[(0.004, -0.4 - 1.1 * hash(j, k, 7340)), (0.07, 0.0)], 4, false) } small.boxr(Surface::Snow, (a + c) / 2.0 + Vec3::Z * long * 0.012, Vec3::new(l.length() * 0.96, 0.24, 0.16), Quat::from_rotation_arc(Vec3::X, l.normalize())) }
        if k % 3 != 1 { for s in [-1.0f32, 1.0] { rope(small, &[v(0.0, long * y, top * 0.92), v(s * w * 0.95, long * (y - 0.07), h * 1.1)], 0.04) } }
    }
    for i in 0..9 { let a = i as f32 / 9.0 * TAU; lump(b.mesh(Surface::Snow), v(a.cos() * w * 1.15, a.sin() * long * 0.52, 0.0), Vec3::new(1.5, 1.9, 0.9 + 0.5 * hash(i, k, 7341)), q, 6, |_| 1.0) }
}
