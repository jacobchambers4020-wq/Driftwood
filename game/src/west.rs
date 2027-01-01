//! The isles round Doom Island (Jacob, Dec 31, 2026: "start working on islands around it. Make them similar but not the exact same. Make them
//! all a little bit different, spread out", "put them through the blender too"): eight desert isles in a wide ring. Camelback, a caravan
//! town under two great dunes; High Mesa, a town cut in the side of a table of red rock and another on top; the Needles, a forest of wind-cut
//! pillars; Old Paw, a stone beast half out of the sand and the people digging for the rest; Dategrove, all palms and water channels and
//! tall mud houses; Bluedome, a white port under blue domes; Potsherd, where half-giants live in their own pots; and Kingsrow, a
//! road of kings to a stepped tomb. What stands about on them is from Blender (`props.rs`).

use crate::isles::Kind as K;
use crate::land::{fbm, hash, noise, smooth, Land};
use crate::place::Place;
use crate::settle::{barrel, crate_box, facing, grow, rocks, set};
use crate::sky::{glow, lathe, lump, plume, rope, stand, tube};
use crate::south::{country, floats, hill, lots, square, TOWN};
use crate::towns::{bunting, flags, lamp, pole, seat, some, stall, well, Style};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The tree-shaded pond, the mesa's middle, the lion's, the tomb's.
const POND: Vec2 = Vec2::new(0.0, 60.0);
const TABLE: Vec2 = Vec2::new(0.0, 104.0);
pub const LION: (Vec2, f32) = (Vec2::new(0.0, 92.0), 30.0);
const TOMB: Vec2 = Vec2::new(0.0, 128.0);
const YARD: Vec2 = Vec2::new(0.0, 52.0);

pub fn ours(k: K) -> bool {
    matches!(k, K::Humps | K::Mesa | K::Needles | K::Paw | K::Grove | K::Azure | K::Pots | K::Kings | K::Arena) || crate::sands::mine(k)
}

/// How far out each one's coast is.
fn wide(k: K) -> f32 {
    if crate::sands::mine(k) { return crate::sands::wide(k) }
    match k { K::Humps => 262.0, K::Mesa => 284.0, K::Needles => 256.0, K::Paw => 268.0, K::Grove => 250.0, K::Azure => 272.0, K::Pots => 250.0, _ => 290.0 }
}

pub fn shore(k: K, p: Vec2) -> f32 {
    let r = wide(k);
    let q = p - Vec2::new(0.0, r - 236.0);
    let a = q.y.atan2(q.x);
    let s = 5000 + k as u32 * 10;
    let t = s as f32 * 0.7;
    let free = smooth(-0.92, -0.55, a.sin());
    r * (1.0 + free * (0.06 * (2.0 * a + t).sin() + 0.05 * (3.0 * a + t * 1.7).sin() + 0.02 * (7.0 * a + t).sin())) + (fbm(p / 25.0, s) - 0.5) * (20.0 * free + 6.0) - q.length()
}

/// Long dunes, their steep side to the north-east: 0 to 1.
pub fn dunes(p: Vec2, wide: f32, k: u32) -> f32 {
    let g = p.x * 0.72 + p.y * 0.69 + 26.0 * fbm(p / 74.0, k);
    let w = (g / wide).rem_euclid(1.0);
    (if w < 0.74 { smooth(0.0, 0.74, w) } else { 1.0 - smooth(0.74, 1.0, w) }) * (0.5 + 0.9 * fbm(p / 90.0, k + 1))
}

/// Rock that goes up in sheer beds: so far in from its edge `e` (metres), so high.
pub fn beds(e: f32, steps: &[(f32, f32)]) -> f32 {
    steps.iter().map(|(at, h)| h * (0.84 * smooth(*at, at + 4.5, e) + 0.16 * smooth(at + 4.5, at + 13.0, e))).sum()
}

pub fn height(k: K, p: Vec2, d: f32, way: f32) -> f32 {
    let beach = if d < 0.0 { (d * 0.16).max(-22.0) } else { 3.0 * (1.0 - (-d / 17.0).exp()) };
    let inside = |a: f32, b: f32| smooth(a, b, d);
    let v = Vec2::new;
    let soft = smooth(8.0, 40.0, way);
    if crate::sands::mine(k) { return beach + crate::sands::height(k, p, d, way) }
    beach + match k {
        K::Humps => {
            // two dunes as high as hills, a saddle between
            let hump = |c: Vec2, r: f32| { let q = (p - c) / v(r, r * 1.25); let e = (1.0 - q.length()).max(0.0); let lee = smooth(-0.1, 0.5, q.x); e.powf(1.15 - 0.3 * lee) };
            inside(16.0, 90.0) * (46.0 * hump(v(-112.0, 64.0), 104.0) + 40.0 * hump(v(114.0, 92.0), 98.0) + soft * 6.0 * dunes(p, 54.0, 5010))
        }
        K::Mesa => {
            let e = 92.0 - p.distance(TABLE) + (fbm(p / 34.0, 5020) - 0.5) * 30.0;
            let far = 40.0 - p.distance(v(-176.0, 60.0)) + (fbm(p / 24.0, 5021) - 0.5) * 30.0;
            inside(10.0, 60.0) * (beds(e, &[(0.0, 24.0), (9.0, 20.0), (18.0, 17.0)]) + beds(far, &[(0.0, 18.0), (8.0, 15.0)]) + soft * (5.0 * dunes(p, 48.0, 5022) + 3.0 * fbm(p / 40.0, 5023)))
        }
        K::Needles => {
            let e = (noise(p / 62.0, 5030) - 0.60) * 190.0 * smooth(24.0, 60.0, way) * smooth(60.0, 110.0, p.distance(TOWN));
            inside(12.0, 70.0) * (fbm(p / 44.0, 5031) * 8.0 + 9.0 * hill(p, v(0.0, 90.0), 110.0) + beds(e, &[(0.0, 9.0), (8.0, 7.0)]))
        }
        K::Paw => inside(16.0, 90.0) * (soft * 15.0 * dunes(p, 62.0, 5040) * smooth(44.0, 90.0, p.distance(LION.0)) + 6.0 * hill(p, v(0.0, 190.0), 110.0) + 9.0 * smooth(20.0, 74.0, p.distance(LION.0)) * hill(p, LION.0, 120.0)),
        K::Grove => {
            let h = inside(10.0, 70.0) * (fbm(p / 46.0, 5050) * 5.0 + 9.0 * hill(p, v(-130.0, 130.0), 80.0) + 8.0 * hill(p, v(136.0, 110.0), 80.0));
            let q = p.distance(POND) + (fbm(p / 15.0, 5051) - 0.5) * 8.0;
            let wet = (-1.9 - beach) + (h + beach + 1.9) * smooth(26.0, 44.0, q);
            // (and channels off it, either way)
            let ditch = canal(p);
            let s = if ditch < 90.0 { smooth(1.5, 4.2, ditch) } else { 1.0 };
            wet.min(h) * s + (1.4 - beach) * (1.0 - s) * (q > 30.0) as i32 as f32 + wet.min(h) * (1.0 - s) * (q <= 30.0) as i32 as f32
        }
        K::Azure => {
            // the town goes up in broad steps
            let up = 26.0 * smooth(-70.0, 150.0, p.y + 0.12 * p.x.abs() + (fbm(p / 40.0, 5060) - 0.5) * 30.0);
            let s = up / 5.2;
            inside(10.0, 60.0) * (5.2 * (s.floor() + smooth(0.55, 0.95, s.fract())) + 1.5 * fbm(p / 30.0, 5061))
        }
        K::Pots => {
            // clay pits, dug square
            let g = v(p.x + 0.2 * p.y, p.y - 0.2 * p.x) / 34.0;
            let pit = (hash(g.x.floor() as i32, g.y.floor() as i32, 5070) > 0.70) as i32 as f32 * smooth(0.50, 0.42, (g - g.floor() - 0.5).abs().max_element()) * smooth(22.0, 40.0, way) * smooth(50.0, 70.0, p.distance(TOWN)) * smooth(50.0, 64.0, p.distance(YARD)) * inside(50.0, 70.0);
            inside(12.0, 70.0) * (7.0 + fbm(p / 42.0, 5071) * 7.0 - 5.0 * pit)
        }
        _ => inside(14.0, 90.0) * (soft * 9.0 * dunes(p, 58.0, 5080) * smooth(70.0, 110.0, p.distance(TOMB)) * smooth(24.0, 50.0, p.x.abs()) + 5.0),
    }
}

/// The land behind: dunes lying in rows, and where it's rocky the hills are tables, cut in steps.
pub fn relief(k: K, p: Vec2, d: f32, rolling: f32, peaks: f32) -> f32 {
    let other = crate::sands::mine(k).then(|| crate::sands::lie(k));
    let sandy = if let Some((deep, _)) = other { deep } else { match k { K::Grove | K::Azure => 4.0, K::Mesa | K::Needles | K::Pots => 6.0, _ => 13.0 } };
    let low = rolling * 0.6 * smooth(6.0, 90.0, d) + sandy * dunes(p, 72.0, 5090 + k as u32) * smooth(20.0, 90.0, d) * smooth(26.0, 8.0, peaks);
    let step = 17.0;
    let s = (peaks + 5.0 * (fbm(p / 30.0, 5095) - 0.5)).max(0.0) / step;
    low + if other.map_or(matches!(k, K::Mesa | K::Needles | K::Pots), |o| o.1) { step * (s.floor() + smooth(0.68, 0.94, s.fract())) } else { peaks * 0.9 }
}

/// How far a place is from Dategrove's water channels.
fn canal(p: Vec2) -> f32 {
    if !(-40.0..190.0).contains(&p.y) || p.x.abs() > 150.0 { return 1e3 }
    let q = p - POND;
    q.y.abs().min((q.x.abs() - 70.0).abs()).min((q.x.abs() - 118.0).abs()).max(q.x.abs() - 140.0).max(q.y.abs() - 74.0)
}

/// The colours of the ground: sand, what grass there is, rock (two of each).
pub fn grounds(k: K) -> ([Vec3; 2], [Vec3; 2], [Vec3; 2]) {
    let v = Vec3::new;
    if crate::sands::mine(k) { return crate::sands::grounds(k) }
    match k {
        K::Humps => ([v(0.93, 0.73, 0.43), v(0.99, 0.85, 0.57)], [v(0.91, 0.70, 0.40), v(0.98, 0.82, 0.54)], [v(0.72, 0.52, 0.32), v(0.88, 0.70, 0.46)]),
        K::Mesa => ([v(0.86, 0.60, 0.40), v(0.94, 0.74, 0.54)], [v(0.80, 0.50, 0.30), v(0.90, 0.64, 0.42)], [v(0.54, 0.24, 0.14), v(0.82, 0.46, 0.28)]),
        K::Needles => ([v(0.90, 0.68, 0.54), v(0.97, 0.80, 0.68)], [v(0.84, 0.58, 0.44), v(0.93, 0.72, 0.58)], [v(0.66, 0.38, 0.30), v(0.90, 0.66, 0.52)]),
        K::Paw => ([v(0.88, 0.74, 0.52), v(0.97, 0.87, 0.67)], [v(0.86, 0.71, 0.48), v(0.95, 0.83, 0.62)], [v(0.60, 0.48, 0.34), v(0.82, 0.70, 0.52)]),
        K::Grove => ([v(0.86, 0.72, 0.48), v(0.95, 0.84, 0.62)], [v(0.34, 0.44, 0.16), v(0.56, 0.58, 0.26)], [v(0.58, 0.44, 0.30), v(0.78, 0.62, 0.44)]),
        K::Azure => ([v(0.92, 0.83, 0.64), v(0.99, 0.93, 0.79)], [v(0.72, 0.66, 0.42), v(0.86, 0.78, 0.54)], [v(0.74, 0.66, 0.54), v(0.92, 0.86, 0.74)]),
        K::Pots => ([v(0.80, 0.52, 0.34), v(0.90, 0.66, 0.46)], [v(0.66, 0.38, 0.22), v(0.80, 0.52, 0.32)], [v(0.52, 0.26, 0.16), v(0.74, 0.44, 0.28)]),
        _ => ([v(0.90, 0.72, 0.44), v(0.98, 0.85, 0.60)], [v(0.88, 0.69, 0.41), v(0.97, 0.82, 0.56)], [v(0.62, 0.46, 0.28), v(0.84, 0.66, 0.44)]),
    }
}

/// The ground's own marks: the wind's ripples, beds in the rock, scrub, fields, paving.
pub fn colour(k: K, p: Vec2, h: f32, steep: f32, c: Vec3, broad: f32, fine: f32, grain: f32) -> Vec3 {
    let v = Vec3::new;
    let rocky = smooth(0.55, 0.95, steep + (fine - 0.5) * 0.3);
    let ripple = ((p.x * 0.35 + p.y) * 2.3 + fbm(p / 5.0, 5100) * 9.0).sin() * 0.5 + 0.5;
    let mut c = c * (1.0 - (0.07 - 0.09 * ripple) * (1.0 - rocky) * if k == K::Grove || k == K::Salt { 0.0 } else { 1.0 });
    if matches!(k, K::Mesa | K::Needles) {
        let bands = noise(Vec2::new(h * 0.42 + broad * 1.3, 0.5), 5101) * 0.65 + 0.35 * fine;
        let (a, b) = if k == K::Mesa { (v(0.50, 0.20, 0.11), v(0.86, 0.46, 0.27)) } else { (v(0.66, 0.36, 0.28), v(0.95, 0.76, 0.60)) };
        c = c.lerp(a.lerp(b, bands), rocky.max(smooth(20.0, 30.0, h) * 0.6));
    }
    // scrub in the hollows
    c = c.lerp(v(0.50, 0.48, 0.26) * (0.8 + 0.3 * grain), smooth(0.64, 0.74, fbm(p / 16.0, 5102)) * 0.5 * smooth(2.4, 3.4, h) * (1.0 - rocky));
    if crate::sands::mine(k) { return crate::sands::colour(k, p, h, c, rocky, broad, fine, grain) }
    let mid = TOWN;
    let laid = |p: Vec2, size: f32, c: Vec3| { let i = (p / size).floor(); let e = (p / size - i - 0.5).abs().max_element(); c * (0.82 + 0.24 * hash(i.x as i32, i.y as i32, 5103)) * (1.0 - 0.28 * smooth(0.43, 0.49, e)) * (0.94 + 0.1 * fine) };
    match k {
        K::Grove => {
            // beds of green, earth between them, dark water
            let g = (p.y * 0.9).sin() * 0.5 + 0.5;
            let field = smooth(66.0, 46.0, (p - POND).y.abs()) * smooth(146.0, 134.0, p.x.abs()) * smooth(36.0, 44.0, p.distance(POND));
            c = c.lerp(v(0.24, 0.36, 0.11).lerp(v(0.44, 0.30, 0.17), g) * (0.85 + 0.25 * grain), field * 0.85 * (1.0 - rocky));
            c.lerp(v(0.14, 0.34, 0.30), smooth(0.9, -0.6, h) * smooth(60.0, 50.0, p.distance(POND)))
        }
        K::Arena => crate::arena::colour(p, c, fine, grain),
        K::Azure => c.lerp(laid(p, 1.7, v(0.88, 0.84, 0.76)), smooth(-1.0, 1.5, (27.0 - p.distance(mid)).max(40.0 - p.distance(Vec2::new(0.0, 96.0))).max(5.0 - p.x.abs().max(-(p.y + 150.0)).max(p.y - 70.0)))),
        K::Kings => c.lerp(laid(p, 2.6, v(0.84, 0.70, 0.48)), smooth(-1.0, 1.0, (9.5 - p.x.abs()).min(p.y + 108.0).min(64.0 - p.y)) * 0.9),
        K::Mesa => c.lerp(laid(p, 1.9, v(0.80, 0.56, 0.38)), smooth(-1.0, 2.0, (24.0 - p.distance(mid)).max(28.0 - p.distance(TABLE)))),
        K::Pots => c.lerp(v(0.56, 0.24, 0.13).lerp(v(0.74, 0.38, 0.22), fine), smooth(44.0, 30.0, p.distance(YARD)) * 0.7),
        _ => c,
    }
}

/// How each dyes its stone, plaster and cloth (and how rough they are).
pub fn tinted(k: K, s: Surface) -> Option<[f32; 4]> {
    let st = stone(k);
    if let Some(t) = crate::sands::tinted(k, s) { return Some(t) }
    Some(match (k, s) {
        (_, Surface::PaleStone) => [st[0] * 0.94, st[1] * 0.90, st[2] * 0.88, 0.95],
        (_, Surface::Stone) => [st[0] * 1.1, st[1] * 1.08, st[2] * 1.1, 0.95],
        (K::Mesa, Surface::Plaster) => [0.86, 0.52, 0.34, 0.95],
        (K::Grove, Surface::Plaster) => [0.80, 0.54, 0.34, 0.95],
        (K::Humps | K::Needles, Surface::Plaster) => [0.94, 0.72, 0.52, 0.95],
        (K::Pots, Surface::Plaster) => [0.72, 0.30, 0.15, 0.8],
        (K::Azure, Surface::Plaster) => [1.14, 1.12, 1.06, 0.9],
        (_, Surface::Plaster) => [1.02, 0.86, 0.64, 0.95],
        // cloth
        (K::Humps, Surface::Snow) => [0.72, 0.28, 0.03, 0.95],
        (K::Mesa, Surface::Snow) => [0.05, 0.28, 0.30, 0.95],
        (K::Needles, Surface::Snow) => [0.30, 0.06, 0.26, 0.95],
        (K::Paw, Surface::Snow) => [0.62, 0.50, 0.30, 0.95],
        (K::Grove, Surface::Snow) => [0.10, 0.30, 0.10, 0.95],
        (K::Arena, Surface::Snow) => [0.56, 0.035, 0.03, 0.95],
        (K::Arena, Surface::Frame) => [1.0, 0.90, 0.74, 0.95],
        (K::Azure, Surface::Snow) => [0.04, 0.16, 0.44, 0.95],
        (K::Pots, Surface::Snow) => [0.66, 0.34, 0.05, 0.95],
        (_, Surface::Snow) => [0.34, 0.03, 0.10, 0.95],
        (_, Surface::Awning) => [1.15, 0.72, 0.46, 0.95],
        // glazed tiles
        (K::Azure, Surface::Slate) => [0.10, 0.44, 1.10, 0.35],
        (K::Kings, Surface::Slate) => [0.95, 0.66, 0.16, 0.45],
        (_, Surface::Slate) => [0.14, 0.62, 0.66, 0.45],
        (_, Surface::Terracotta) => [1.05, 0.72, 0.56, 0.85],
        (_, Surface::Shutter) => [0.12, 0.32, 0.50, 0.8],
        (_, Surface::Rock) => { let r = rock(k); [r[0] * 1.5, r[1] * 1.4, r[2] * 1.35, 0.95] }
        (_, Surface::Glass) => [0.14, 0.62, 0.66, 0.06],
        _ => return None,
    })
}

/// What its cut stone's dyed, and its wild rock.
pub fn stone(k: K) -> [f32; 3] {
    if crate::sands::mine(k) { return crate::sands::cut(k) }
    match k { K::Mesa => [0.70, 0.36, 0.20], K::Needles => [0.80, 0.52, 0.38], K::Paw => [0.78, 0.62, 0.42], K::Azure => [0.92, 0.88, 0.78], K::Pots => [0.66, 0.36, 0.22], K::Grove => [0.74, 0.56, 0.38], K::Kings => [0.82, 0.62, 0.36], _ => [0.74, 0.50, 0.29] }
}
pub fn rock(k: K) -> [f32; 3] {
    if crate::sands::mine(k) { return crate::sands::wild_rock(k) }
    match k { K::Mesa | K::Doom => [0.74, 0.32, 0.17], K::Needles => [0.84, 0.50, 0.36], K::Pots => [0.62, 0.30, 0.18], K::Azure => [0.84, 0.76, 0.62], K::Paw => [0.72, 0.56, 0.38], _ => [0.76, 0.54, 0.34] }
}

// ---- Houses ----

/// A tall house of mud brick, leaning in as it goes up, white lines round its windows and a toothed top. Its front is -y.
pub fn mud_tower(b: &mut Builder, small: &mut Builder, at: Mat4, w: f32, d: f32, floors: i32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    b.boxr(Surface::Stone, v(0.0, 0.0, -0.3), Vec3::new(w + 0.5, d + 0.5, 2.0), q);
    let h = 3.1;
    let size = |f: i32| (w * (1.0 - 0.045 * f as f32), d * (1.0 - 0.045 * f as f32));
    for f in 0..floors {
        let ((w, d), z) = (size(f), 0.5 + h * f as f32);
        b.boxr(Surface::Plaster, v(0.0, 0.0, z + h / 2.0), Vec3::new(w, d, h), q);
        // a white course between the floors, zigzag under it on the top ones
        b.boxr(Surface::Frame, v(0.0, 0.0, z + h - 0.10), Vec3::new(w + 0.08, d + 0.08, 0.16), q);
        for (turn, out, wide) in [(0.0f32, d / 2.0, w), (FRAC_PI_2, w / 2.0, d), (-FRAC_PI_2, w / 2.0, d), (PI, d / 2.0, w)] {
            let t = q * Quat::from_rotation_z(turn);
            let o = |x: f32, e: f32, z: f32| c + t * Vec3::new(x, -out - e, z);
            if f > 1 { let n = (wide / 0.62) as i32; for i in 0..n { for s in [-1.0f32, 1.0] { small.boxr(Surface::Frame, o(((i as f32 + 0.5) / n as f32 - 0.5) * wide + s * 0.14, 0.03, z + h - 0.46), Vec3::new(0.40, 0.05, 0.08), t * Quat::from_rotation_y(s * 0.8)) } } }
            for i in 0..2 {
                if f == 0 && turn == 0.0 { continue }
                let x = (i as f32 - 0.5) * wide * 0.5;
                let zz = z + h * 0.48;
                b.boxr(Surface::Frame, o(x, 0.02, zz), Vec3::new(1.06, 0.10, 1.5), t);
                b.boxr(if hash(i + f * 2, k, 5110) > 0.45 { Surface::LitGlass } else { Surface::Shutter }, o(x, 0.06, zz - 0.06), Vec3::new(0.70, 0.10, 1.12), t);
                for g in 0..2 { small.boxr(Surface::Timber, o(x + (g as f32 - 0.5) * 0.26, 0.12, zz - 0.06), Vec3::new(0.05, 0.05, 1.12), t) }
            }
        }
        // beams' ends
        for i in 0..(w / 1.2) as i32 { small.boxr(Surface::Timber, v((i as f32 + 0.5) * 1.2 - w / 2.0, -d / 2.0 - 0.18, z + h - 0.75), Vec3::new(0.16, 0.5, 0.16), q) }
    }
    let ((w, d), z) = (size(floors - 1), 0.5 + h * floors as f32);
    for s in 0..4 {
        let (l, e) = if s % 2 == 0 { (w, d) } else { (d, w) };
        let t = q * Quat::from_rotation_z(s as f32 * FRAC_PI_2);
        b.boxr(Surface::Plaster, c + t * Vec3::new(0.0, -e / 2.0 + 0.15, z + 0.3), Vec3::new(l, 0.32, 0.7), t);
        let n = (l / 1.1) as i32;
        for i in 0..n { let x = (i as f32 + 0.5) / n as f32 * l - l / 2.0; b.boxr(Surface::Plaster, c + t * Vec3::new(x, -e / 2.0 + 0.15, z + 0.85), Vec3::new(0.5, 0.32, 0.5), t); small.boxr(Surface::Frame, c + t * Vec3::new(x, -e / 2.0 + 0.15, z + 1.14), Vec3::new(0.56, 0.38, 0.08), t) }
    }
    let _ = k;
}

/// A round hut of stacked stone, like a beehive.
fn hive(b: &mut Builder, small: &mut Builder, at: Mat4, r: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let n = if crate::low() { 14 } else { 24 };
    let mut line = vec![(r + 0.3, -1.0), (r + 0.3, 0.5)];
    for i in 0..9 { let t = i as f32 / 9.0; let w = r * (1.0 - t * t * 0.92); line.push((w, 0.5 + t * r * 1.5)); line.push((w, 0.5 + (t + 0.09) * r * 1.5)) }
    line.push((0.5, 0.5 + r * 1.52)); line.push((0.001, 0.5 + r * 1.6));
    lathe(b.mesh(Surface::Stone), Mat4::from_rotation_translation(q, c), &line, n, false);
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    for s in [-1.0f32, 1.0] { b.boxr(Surface::PaleStone, v(s * 0.95, -r - 0.05, 1.1), Vec3::new(0.5, 1.3, 2.6), q) }
    b.boxr(Surface::PaleStone, v(0.0, -r - 0.05, 2.6), Vec3::new(2.8, 1.5, 0.45), q);
    b.boxr(Surface::Snow, v(0.15, -r - 0.35, 1.2), Vec3::new(1.3, 0.06, 2.3), q);
    for i in 0..3 { let a = k as f32 + i as f32 * 1.9; if a.sin() < -0.3 { continue } let o = Vec3::new(a.cos(), a.sin(), 0.0) * r * 0.93; small.boxr(Surface::LitGlass, c + o + Vec3::Z * (r * 0.62), Vec3::new(0.3, 0.6, 0.6), Quat::from_rotation_z(a)) }
}

/// A house that's a pot, on its side or standing, big enough for half-giants.
fn pot_house(p: &mut Place, b: &mut Builder, small: &mut Builder, at: Mat4, r: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let n = if crate::low() { 18 } else { 34 };
    let h = r * 2.0;
    let body: Vec<(f32, f32)> = [(0.72f32, -0.12f32), (0.80, 0.02), (1.0, 0.30), (1.02, 0.52), (0.90, 0.74), (0.60, 0.92), (0.46, 0.98), (0.44, 1.06), (0.60, 1.14), (0.60, 1.18), (0.40, 1.14), (0.36, 1.0)].iter().map(|(a, z)| (a * r, z * h)).collect();
    let m = Mat4::from_rotation_translation(q, c);
    lathe(b.mesh(Surface::Plaster), m, &body, n, false);
    // painted bands, a lid pushed a little aside with smoke's way out
    for (z, w) in [(0.36f32, 1.022f32), (0.60, 1.0)] { lathe(small.mesh(Surface::Frame), m, &[(w * r, z * h - 0.16), (w * r + 0.05, z * h), (w * r, z * h + 0.16)], n, false) }
    for i in 0..n as i32 { let a = i as f32 / n as f32 * TAU; small.boxr(Surface::Iron, c + q * Vec3::new(a.cos() * r * 1.03, a.sin() * r * 1.03, h * 0.48), Vec3::new(0.06, 0.62, 0.16), q * Quat::from_rotation_z(a) * Quat::from_rotation_x(if i % 2 == 0 { 0.7 } else { -0.7 })) }
    lathe(b.mesh(Surface::Plaster), Mat4::from_rotation_translation(q * Quat::from_rotation_x(0.10), c + Vec3::Z * h * 1.2), &[(r * 0.66, 0.0), (r * 0.62, 0.14), (r * 0.2, r * 0.22), (r * 0.10, r * 0.34), (r * 0.16, r * 0.46), (0.001, r * 0.48)], n, true);
    let size = r * 0.50;
    p.prop("portal", c + q * Vec3::new(0.0, -r * 0.93, -0.1), q.to_euler(glam::EulerRot::ZYX).0, size, stone(K::Pots));
    for s in [-1.0f32, 1.0] { let t = q * Quat::from_rotation_z(s * 0.95); crate::sky::plate(small, Surface::LitGlass, c + t * Vec3::new(0.0, -r * 1.02, h * 0.5 + 0.2), r * 0.15, t, 0.12); let ring: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; c + t * Vec3::new(a.cos() * r * 0.17, -r * 1.04, h * 0.5 + 0.2 + a.sin() * r * 0.17) }).collect(); tube(b.mesh(Surface::Plaster), &ring, |_| 0.12, 6) }
    let _ = k;
}

/// How much bigger one of a village's houses is made: all of them where only half-giants live, every third where they live with people.
fn roomy(k: K, n: i32) -> f32 {
    match k { K::Mesa | K::Kings => 1.42, K::Humps | K::Paw | K::Grove if n % 3 == 1 => 1.42, _ => 1.0 }
}

/// Something built at the middle of things, then put where it goes, so many times the size.
fn grown(b: &mut Builder, small: &mut Builder, at: Mat4, size: f32, make: impl Fn(&mut Builder, &mut Builder)) {
    let (mut c, mut d) = (Builder::new(), Builder::new());
    make(&mut c, &mut d);
    let m = at * Mat4::from_scale(Vec3::splat(size));
    crate::towns::put(b, c, m);
    crate::towns::put(small, d, m);
}

/// The village by the pier, its houses as they build them there.
fn town(p: &mut Place, b: &mut Builder, small: &mut Builder, land: &Land, colours: &[Surface], k: u32, goods: [usize; 2]) {
    let kind = land.isle.kind;
    for (i, (at, w, d)) in lots(land).into_iter().enumerate() {
        let n = i as i32;
        let (_, q, c) = at.to_scale_rotation_translation();
        let yaw = q.to_euler(glam::EulerRot::ZYX).0;
        match kind {
            k if crate::sands::mine(k) => crate::sands::home(p, b, small, k, at, w, d, n),
            K::Humps => { let front = q * Vec3::NEG_Y; let f = (roomy(kind, n) + 0.3) / 1.3; crate::doom::tent(b, small, c, w * 0.58 * f, w * 0.72 * f * f, front.y.atan2(front.x), n) }
            K::Grove => { let f = roomy(kind, n); grown(b, small, at, f, |b, s| mud_tower(b, s, Mat4::IDENTITY, w / f * 1.1, d / f * 1.1, if f > 1.0 { 2 } else { 2 + (n * 7) % 3 }, n)) }
            K::Needles => hive(b, small, at, w * 0.52, n),
            K::Pots => pot_house(p, b, small, at, w * 0.60, n),
            K::Azure => {
                crate::doom::white_house(b, small, at, w, d, n * 3 + 1);
                if i % 2 == 0 { p.prop("dome", c + Vec3::Z * 3.6, yaw, w * 0.34, TILE) }
            }
            K::Mesa | K::Kings => {
                // stone to the roof, a carved door, all of it a half-giant's size
                let f = roomy(kind, n);
                let (ww, dd) = (w / f * 1.16, d / f * 1.16);
                grown(b, small, at, f, |b, small| {
                    let v = Vec3::new;
                    b.boxr(Surface::PaleStone, v(0.0, 0.0, 2.2), v(ww, dd, 5.2), Quat::IDENTITY);
                    b.boxr(Surface::Stone, v(0.0, 0.0, 4.7), v(ww + 0.6, dd + 0.6, 0.5), Quat::IDENTITY);
                    b.boxr(Surface::PaleStone, v(0.0, 0.5, 6.0), v(ww * 0.62, dd * 0.6, 2.4), Quat::IDENTITY);
                    b.boxr(Surface::Stone, v(0.0, 0.5, 7.2), v(ww * 0.70, dd * 0.68, 0.4), Quat::IDENTITY);
                    for s in [-1.0f32, 1.0] { b.boxr(Surface::Frame, v(s * ww * 0.38, -dd / 2.0 - 0.02, 2.7), v(0.72, 0.14, 1.4), Quat::IDENTITY); b.boxr(Surface::LitGlass, v(s * ww * 0.38, -dd / 2.0 - 0.07, 2.7), v(0.46, 0.12, 1.06), Quat::IDENTITY); b.boxr(Surface::LitGlass, v(s * ww * 0.16, 0.5 - dd * 0.3 - 0.04, 6.1), v(0.5, 0.12, 0.9), Quat::IDENTITY) }
                    small.boxr(Surface::Snow, v(ww * 0.38, -dd / 2.0 - 0.12, 4.0), v(0.9, 0.06, 0.9), Quat::IDENTITY);
                });
                p.prop("portal", c + q * Vec3::new(0.0, -d * 0.58, 0.0), yaw, 2.15, stone(kind));
            }
            K::Paw => { let f = roomy(kind, n); grown(b, small, at, f, |b, s| crate::doom::white_house(b, s, Mat4::IDENTITY, w / f * 1.1, d / f * 1.1, n * 5 + 2)) }
            _ => crate::doom::white_house(b, small, at, w, d, n * 5 + 2),
        }
        // something by every door
        let by = c + q * Vec3::new(w * 0.5 + 0.9, -d * 0.5 - 0.3, 0.0);
        let by = land.on(by.truncate());
        if land.road(by.truncate()).0 > 1.5 { p.prop(["jars", "rugs", "jars", "spices"][i % 4], by, yaw + 0.5, 1.5, [1.0; 3]) }
    }
    square(b, small, land, Surface::Thatch, colours, k, goods);
    let on = |x: f32, y: f32| land.on(TOWN + Vec2::new(x, y));
    for (i, (x, y, t)) in [(8.6f32, -6.2f32, -1.2f32), (-9.2, -6.6, 1.1), (10.6, 1.4, -1.6)].into_iter().enumerate() { p.prop(["spices", "jars", "rugs"][i], on(x, y), t, 1.35, [1.0; 3]) }
    for (i, (x, y, t)) in [(12.0f32, -19.0f32, 2.2f32), (15.5, -20.5, 1.9), (-9.0, -19.5, -2.3)].into_iter().enumerate() {
        if land.road(TOWN + Vec2::new(x, y)).0 < 2.4 || kind == K::Azure && i > 0 { continue }
        p.prop(if i == 1 { "camel" } else { "camel_rest" }, on(x, y), t, 1.12, [1.0; 3]);
    }
}

pub const TILE: [f32; 3] = [0.03, 0.17, 0.52];

// ---- What's wild ----

/// Cactus, aloe, dead trees, boulders, and crags at the feet of cliffs, over the first part of an isle (or its back country).
pub fn wilderness(p: &mut Place, land: &Land, back: bool, keep: &[(Vec2, f32)]) {
    let k = land.isle.kind;
    let (span, mid) = if back { (land.isle.span(), land.isle.mid()) } else { (land.isle.size * 0.96, Vec2::ZERO) };
    let low = crate::low();
    let share = (span / 700.0).powi(2);
    let most = ((if low { 120.0 } else { 260.0 }) * share) as usize;
    // (how many of each: crag, hoodoo, boulder, cactus, aloe, dead tree)
    let more = if crate::sands::mine(k) { crate::sands::odds(k) } else { [0.0; 9] };
    let odds: [f32; 6] = match k { K::Mesa => [2.2, 0.8, 2.0, 2.2, 1.2, 0.8], K::Needles => [0.8, 2.6, 1.6, 1.2, 1.0, 1.2], K::Grove => [0.3, 0.0, 1.0, 0.6, 2.0, 0.2], K::Azure => [0.5, 0.0, 1.4, 1.2, 2.6, 0.2], K::Humps => [0.2, 0.0, 0.5, 1.2, 0.8, 1.6], K::Pots => [0.8, 0.3, 1.4, 1.6, 1.4, 1.2], K::Doom => [1.0, 0.8, 1.6, 1.6, 1.0, 1.2], _ => [0.5, 0.3, 1.2, 1.2, 0.8, 1.4] };
    let odds: Vec<f32> = if more[0] > 0.0 { more.to_vec() } else { odds.to_vec() };
    let sum: f32 = odds.iter().sum();
    let mut put: Vec<(Vec2, f32)> = Vec::new();
    for t in 0..14_000 {
        if put.len() >= most { break }
        let h = |s: i32| hash(t, s, 5120 + back as u32);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * span + mid;
        if back && land.isle.core(q) > -14.0 { continue }
        let mut left = h(3) * sum;
        let i = odds.iter().position(|o| { left -= o; left < 0.0 }).unwrap_or(2);
        let name = ["crag", "hoodoo", "boulder", "cactus", "aloe", "thorntree", "barrel", "pear", "shard"][i];
        let size = match i { 0 => 5.0 + 9.0 * h(4).powi(2), 1 => 3.0 + 5.0 * h(4).powi(2), 2 => 1.4 + 4.0 * h(4).powi(3), 3 => 1.4 + 1.3 * h(4), 4 => 0.9 + 0.8 * h(4), 5 => 1.7 + 1.5 * h(4), 6 => 0.8 + 1.5 * h(4).powi(2), 7 => 1.1 + 0.9 * h(4), _ => 1.0 + 4.0 * h(4).powi(3) };
        let r = size * [0.62, 0.5, 0.6, 0.5, 0.5, 0.6, 0.7, 0.7, 0.6][i];
        let (d, steep) = (land.inland(q), land.slope(q).length());
        let shoal = i == 2 && (-18.0..-3.0).contains(&d);
        if d < 9.0 + r && !shoal || land.road(q).0 < 4.0 + r || land.plot(q) < 1.5 + r || i > 2 && steep > 0.6 || i < 2 && steep > 1.6 { continue }
        // (big rocks where there's rock already, or out on their own now and then)
        if i < 2 && steep < 0.35 && h(5) > 0.30 { continue }
        if back && (crate::wilds::clear(land.isle, q) < 2.0 + r || crate::wilds::trodden(land.isle, q) < 3.6 + r) || !back && (crate::more::wanted(land, q, r + 1.0) || crate::south::laid(land.isle, q) < r) { continue }
        if keep.iter().chain(p.clear.iter()).chain(put.iter()).any(|(c, s)| c.distance(q) < r + s) { continue }
        let pier = land.isle.pier;
        if (q - pier.0).dot(pier.1) > -10.0 && (q - pier.0).perp_dot(pier.1).abs() < 26.0 { continue }
        put.push((q, r));
        // (down to the lowest ground under it)
        let foot = (0..8).map(|e| land.at(q + Vec2::from_angle(e as f32 * TAU / 8.0) * r * 0.75)).fold(land.at(q), f32::min);
        let c = rock(k);
        let c = if i < 3 { let w = 0.90 + 0.05 * (h(6) * 5.0).floor(); [c[0] * w, c[1] * w, c[2] * w] } else { [1.0; 3] };
        let tall = if i == 0 { 1.0 + 0.5 * h(7) } else { 1.0 };
        p.prop_as(name, Mat4::from_scale_rotation_translation(Vec3::new(size, size, size * tall), Quat::from_rotation_z(h(8) * TAU), q.extend(foot - if i < 3 { 0.05 * size } else { 0.0 })), c);
    }
}

/// Flat-topped thorn trees (and palms, and bushes) in the back country.
pub fn shade(p: &mut Place, land: &Land) {
    let i = land.isle;
    let k = i.kind;
    let (most, tries) = if crate::low() { (900, 22_000) } else { (1900, 44_000) };
    let lush = match k { K::Grove => 1.0, K::Azure => 0.6, K::Salt | K::Night => 0.06, K::Spikes | K::Noon | K::Dyes => 0.5, _ => 0.34 };
    let mut n = 0;
    for t in 0..tries {
        if n >= most { break }
        let h = |s: i32| hash(t, s, 5130);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * i.span() + i.mid();
        if i.core(q) > -14.0 { continue }
        let d = land.inland(q);
        let wood = smooth(0.44, 0.66, fbm(q / 90.0, 5131));
        let near = smooth(46.0, 16.0, d);
        if d < 7.0 || h(4) > (0.04 + 0.9 * wood) * lush + 0.35 * near { continue }
        let at = land.on(q);
        if at.z < 1.8 || land.slope(q).length() > 0.7 || land.road(q).0 < 5.0 || crate::wilds::clear(i, q) < 2.0 { continue }
        n += 1;
        plant(p, at, h(5) < 0.42 + 0.5 * near + if k == K::Grove { 0.3 } else { 0.0 }, h(6), h(7));
    }
}

fn plant(p: &mut Place, at: Vec3, palm: bool, a: f32, e: f32) {
    let turn = Quat::from_rotation_z(a * 97.0);
    if palm {
        p.palms[(a * 30.0) as usize % 3].push(Mat4::from_scale_rotation_translation(Vec3::splat(6.5 + 5.0 * e), turn, at - Vec3::Z * 0.2));
        p.stem(at - Vec3::Z * 0.3, 0.2, 3.5);
    } else if a < 0.62 {
        let tall = 6.0 + 4.5 * e;
        p.trees.push(Mat4::from_scale_rotation_translation(Vec3::new(tall * 1.75, tall * 1.75, tall * 0.86), turn, at - Vec3::Z * 0.4));
        p.stem(at - Vec3::Z * 0.4, 0.34, 3.6);
    } else { p.bushes.push(Mat4::from_scale_rotation_translation(Vec3::splat(0.6 + 0.9 * e), turn, at - Vec3::Z * 0.1)) }
}

/// A hamlet in the back country: a well under palms, their own sort of house about it.
#[allow(clippy::too_many_arguments)]
pub fn hamlet(p: &mut Place, b: &mut Builder, small: &mut Builder, land: &Land, c: Vec3, n: usize, far: bool) {
    let (kind, mid) = (land.isle.kind, c.truncate());
    let on = |x: f32, y: f32| land.on(mid + Vec2::new(x, y));
    let turn = hash(n as i32, 1, 5140) * TAU;
    let many = 5 + n % 3;
    for i in 0..many {
        let a = turn + (i as f32 + 0.25 * hash(i as i32, n as i32, 5141)) / many as f32 * TAU;
        let q = Vec2::from_angle(a) * (17.0 + 2.0 * hash(i as i32, n as i32, 5142));
        if land.road(mid + q).0 < 6.0 { continue }
        let at = set(on(q.x, q.y), facing(q, Vec2::ZERO));
        let (w, d, j) = (6.2 + 1.8 * hash(i as i32, n as i32, 5143), 6.0, (n * 40 + i) as i32);
        match kind {
            k if crate::sands::mine(k) => crate::sands::home(p, b, small, k, at, w, d, j),
            K::Grove | K::Mesa => { let f = roomy(kind, i as i32); grown(b, small, at, f, |b, s| mud_tower(b, s, Mat4::IDENTITY, w / f * 1.15, d / f * 1.15, if f > 1.0 { 1 + j % 2 } else { 2 + j % 2 }, j)) }
            K::Needles | K::Paw => hive(b, small, at, w * 0.5, j),
            K::Pots => pot_house(p, b, small, at, 4.0, j),
            K::Humps => { let f = -q; crate::doom::tent(b, small, on(q.x, q.y), w * 0.56, w * 0.66, f.y.atan2(f.x), j) }
            _ => { let f = roomy(kind, i as i32); grown(b, small, at, f, |b, s| crate::doom::white_house(b, s, Mat4::IDENTITY, w / f * 1.15, d / f * 1.15, j)) }
        }
        if far { continue }
        let e = on(q.x * 0.72 + q.y * 0.20, q.y * 0.72 - q.x * 0.20);
        if land.road(e.truncate()).0 > 2.0 { p.prop(["jars", "spices", "rugs"][i % 3], e, a, 1.4, [1.0; 3]) }
    }
    if far { return }
    well(b, on(0.0, 1.0), Surface::Thatch);
    for i in 0..4 { let a = turn + i as f32 * 1.57 + 0.4; let o = on(a.cos() * 6.0, a.sin() * 6.0); if land.road(o.truncate()).0 > 2.0 { plant(p, o, true, hash(i, n as i32, 5144), 0.4) } }
    for (i, r) in [(0, 9.0f32), (1, 10.0), (2, 11.0)] { let a = turn + 2.6 + i as f32 * 0.5; let o = on(a.cos() * r, a.sin() * r); if land.road(o.truncate()).0 > 2.5 { p.prop(if i == 1 { "camel" } else { "camel_rest" }, o, a * 2.0, 1.12, [1.0; 3]) } }
    for (x, y) in [(8.5f32, 7.5f32), (-9.0, 6.5), (7.5, -8.5)] { if land.road(mid + Vec2::new(x, y)).0 > 1.5 { lamp(b, on(x, y), 2.8) } }
    flags(small, land, mid, 4.0, n as i32);
    seat(small, on(-3.5, 9.0), turn);
}

/// What's left of something older, out there: columns in a ring, a king or a beast in the middle.
pub fn ruin(p: &mut Place, c: Vec3, k: K, n: usize) {
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.2;
        p.prop(if (i * 5 + n) % 3 == 0 { "column" } else { "stump" }, c + Vec3::new(a.cos() * 8.6, a.sin() * 8.6, -0.25), a * 3.0, 3.4, stone(k));
    }
    p.prop(["king", "lion", "obelisk"][n % 3], c - Vec3::Z * 0.2, n as f32, [3.4, 3.4, 4.0][n % 3], stone(k));
}

// ---- The isles ----

pub fn build(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let k = land.isle.kind;
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let plain = Style { wall: Surface::Plaster, roof: Surface::Thatch, framed: false };
    let st = stone(k);
    let (gold, red) = (Surface::Gold, Surface::Snow);
    // (where nothing's to be put: each isle adds its own)
    let mut keep: Vec<(Vec2, f32)> = Vec::new();
    town(p, &mut b, &mut small, land, &[red, Surface::Frame, gold, Surface::Shutter], 5200 + k as u32 * 7, [k as usize % 5, (k as usize + 2) % 5]);
    match k {
        k if crate::sands::mine(k) => crate::sands::sights(p, &mut b, &mut small, land, &mut keep),
        K::Humps => {
            // the caravanserai: four walls round a yard, an arched walk inside them, a tower at each corner
            let c = on(0.0, 36.0);
            keep.push((Vec2::new(0.0, 36.0), 34.0));
            let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
            let s = 21.0;
            for e in 0..4 {
                let t = Quat::from_rotation_z(e as f32 * FRAC_PI_2);
                let o = |x: f32, y: f32, z: f32| c + t * Vec3::new(x, y, z);
                let gate = e == 0;
                for (x0, x1) in if gate { vec![(-s, -3.4), (3.4, s)] } else { vec![(-s, s)] } {
                    b.boxr(Surface::PaleStone, o((x0 + x1) / 2.0, -s, 2.4), Vec3::new(x1 - x0, 1.4, 7.4), t);
                    crate::doom::teeth(&mut b, o(x0, -s, 6.1), o(x1, -s, 6.1), 0.8);
                    // the walk inside: pillars, a roof of beams and cloth
                    let m = ((x1 - x0) / 4.2) as i32;
                    for i in 0..=m { let x = x0 + (x1 - x0) * i as f32 / m as f32; if x.abs() > s - 2.0 { continue } let q = o(x, -s + 4.6, 0.0); p.prop("column", q, 0.0, 1.9, st) }
                    b.boxr(Surface::Timber, o((x0 + x1) / 2.0, -s + 4.6, 4.0), Vec3::new(x1 - x0, 0.4, 0.4), t);
                    b.boxr(Surface::Thatch, o((x0 + x1) / 2.0, -s + 2.8, 4.35), Vec3::new(x1 - x0, 4.6, 0.3), t);
                }
                crate::doom::tower(&mut b, &mut small, o(-s, -s, 0.0), 5.6, 11.0, 0.0, true);
            }
            crate::doom::arch(&mut b, set(v(0.0, -s, 0.0), 0.0), 5.4, 6.4, 2.4, 1.3, 51);
            crate::doom::royal(&mut small, v(-6.0, -s - 0.75, 5.4), 1.8, 4.6);
            crate::doom::royal(&mut small, v(6.0, -s - 0.75, 5.4), 1.8, 4.6);
            well(&mut b, v(0.0, 0.0, 0.0), Surface::Slate);
            for i in 0..11 { let a = i as f32 / 11.0 * TAU; let r = 9.5 + 1.5 * (i % 2) as f32; if a.sin() < -0.8 { continue } p.prop(if i % 3 == 0 { "camel" } else { "camel_rest" }, v(a.cos() * r, a.sin() * r, 0.0), a + 1.2, 1.14, [1.0; 3]) }
            for (i, (x, y)) in [(-15.5f32, 12.0f32), (-15.5, 4.0), (-15.5, -5.0), (15.5, 11.0), (15.5, 3.0), (15.5, -6.0), (-6.0, 15.5), (5.0, 15.5)].into_iter().enumerate() { p.prop(["rugs", "spices", "jars"][i % 3], v(x, y, 0.0), i as f32, 1.5, [1.0; 3]) }
            // the racing ground over the saddle: posts with pennants all round, a stand in the shade
            let mid = Vec2::new(0.0, 142.0);
            keep.push((mid, 62.0));
            for i in 0..26 { let a = i as f32 / 26.0 * TAU; for r in [1.0f32, 0.70] { let q = mid + Vec2::new(a.cos() * 50.0, a.sin() * 34.0) * r; let o = land.on(q); if land.road(q).0 < 3.0 { continue } b.boxr(Surface::Timber, o + Vec3::Z * 0.9, Vec3::new(0.14, 0.14, 2.2), Quat::IDENTITY); if r == 1.0 { small.boxr([red, gold, Surface::Frame][i % 3], o + Vec3::new(0.5, 0.0, 1.7), Vec3::new(0.9, 0.05, 0.5), Quat::IDENTITY) } } }
            for i in 0..5 { let a = 0.3 + i as f32 * 0.16; let q = mid + Vec2::new(a.cos() * 42.0, a.sin() * 29.0); p.prop("camel", land.on(q), a + PI + 0.2, 1.16, [1.0; 3]) }
            for i in 0..3 { let o = land.on(mid + Vec2::new(-16.0 + 16.0 * i as f32, 42.0)); stall(&mut b, set(o, 0.0), i, [red, Surface::Awning, Surface::Shutter][i]) }
        }
        K::Mesa => {
            // doors and windows cut in the south face, galleries and ladders between them
            keep.push((TABLE, 60.0));
            let face = |a: f32, z: f32| { // (out from the middle until the rock's lower than that)
                let d = Vec2::from_angle(a);
                let r = (0..140).map(|i| 50.0 + i as f32 * 0.5).find(|r| land.at(TABLE + d * *r) < z + 1.0).unwrap_or(92.0);
                (TABLE + d * (r + 0.4)).extend(z)
            };
            for (row, z) in [(0, 7.0f32), (1, 28.0), (2, 48.0)] {
                for i in 0..9 {
                    let a = -FRAC_PI_2 + (i as f32 - 4.0 + 0.3 * (row % 2) as f32) * 0.185;
                    let mut c = face(a, z);
                    if row == 0 { c.z = land.at(c.truncate() + Vec2::from_angle(a) * 3.0) }
                    if land.road(c.truncate()).0 < 9.0 { continue }
                    let yaw = a + FRAC_PI_2;
                    let (q, out) = (Quat::from_rotation_z(yaw), Vec3::new(a.cos(), a.sin(), 0.0));
                    // a front of dressed stone let into the cliff
                    let (w, h) = if (i + row) % 3 == 0 { (9.0f32, 11.0f32) } else { (6.4, 8.0) };
                    b.boxr(Surface::PaleStone, c - out * 2.2 + Vec3::Z * (h / 2.0 - 1.0), Vec3::new(w, 7.0, h + 2.0), q);
                    b.boxr(Surface::Stone, c - out * 2.0 + Vec3::Z * (h + 0.2), Vec3::new(w + 0.8, 7.4, 0.6), q);
                    p.prop("portal", c + out * 1.3, yaw, if w > 8.0 { 2.6 } else { 2.0 }, st);
                    for s in [-1.0f32, 1.0] { b.boxr(Surface::LitGlass, c + out * 1.32 + q * Vec3::X * s * w * 0.40 + Vec3::Z * h * 0.72, Vec3::new(0.7, 0.14, 1.3), q); b.boxr(Surface::Stone, c + out * 1.4 + q * Vec3::X * s * w * 0.40 + Vec3::Z * (h * 0.72 - 0.85), Vec3::new(1.1, 0.4, 0.22), q) }
                    if row > 0 {
                        // its gallery, on beams, and a ladder up from the one below
                        b.boxr(Surface::Timber, c + out * 3.0 - Vec3::Z * 0.15, Vec3::new(w + 3.0, 3.6, 0.3), q);
                        for s in [-1.0f32, 0.0, 1.0] { tube(b.mesh(Surface::Timber), &[c + out * 4.4 + q * Vec3::X * s * w * 0.45 - Vec3::Z * 0.3, c + out * 0.6 + q * Vec3::X * s * w * 0.45 - Vec3::Z * 3.6], |_| 0.16, 6); b.boxr(Surface::Timber, c + out * 4.7 + q * Vec3::X * s * (w * 0.5 + 1.4) + Vec3::Z * 0.5, Vec3::new(0.14, 0.14, 1.3), q) }
                        small.boxr(Surface::Timber, c + out * 4.7 + Vec3::Z * 1.0, Vec3::new(w + 3.0, 0.1, 0.1), q);
                        small.boxr([red, gold, Surface::Awning][i as usize % 3], c + out * 4.8 + q * Vec3::X * 1.2 + Vec3::Z * 0.3, Vec3::new(1.4, 0.06, 1.3), q);
                    }
                }
            }
            // on top: giants in stone carry a roof, the council's fire under it, a court about it
            let c = on(TABLE.x, TABLE.y + 6.0);
            for i in 0..8 { let a = i as f32 / 8.0 * TAU + PI / 8.0; p.prop("bearer", c + Vec3::new(a.cos() * 11.5, a.sin() * 11.5, 0.0), a + FRAC_PI_2, 3.6, st) }
            lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(15.6, -1.0), (15.6, 0.02), (0.001, 0.05)], 40, false);
            lathe(b.mesh(Surface::Stone), Mat4::from_translation(c + Vec3::Z * 7.7), &[(8.6, 0.0), (14.4, 0.0), (14.4, 1.4), (13.6, 1.5), (13.6, 2.1), (8.8, 2.1), (8.6, 0.0)], 40, true);
            crate::camps::fire(&mut b, &mut small, c, true, 7);
            for i in 0..7 { let a = i as f32 / 7.0 * TAU + 0.5; seat(&mut b, c + Vec3::new(a.cos() * 6.0, a.sin() * 6.0, 0.0), a + FRAC_PI_2) }
            for (i, (x, y)) in [(-30.0f32, 4.0f32), (-22.0, 26.0), (30.0, 8.0), (20.0, 30.0), (-26.0, -18.0), (27.0, -16.0)].into_iter().enumerate() { let q = Vec2::new(x, y); if land.road(TABLE + q).0 > 7.0 { grown(&mut b, &mut small, set(land.on(TABLE + q), facing(q, Vec2::ZERO)), 1.42, |b, s| mud_tower(b, s, Mat4::IDENTITY, 6.0, 5.4, 1 + i as i32 % 2, i as i32 + 20)) } }
            for (x, y) in [(-9.0f32, -24.0f32), (9.0, -24.0)] { p.prop("lion", land.on(TABLE + Vec2::new(x, y)), 0.0, 3.0, st) }
        }
        K::Needles => {
            // the pillars, thick either side of the way; arches over it; a market under the biggest
            let mut n = 0;
            for i in 0..5000 {
                if n >= if crate::low() { 62 } else { 110 } { break }
                let h = |s: i32| hash(i, s, 5300);
                let q = Vec2::new((h(1) - 0.5) * 430.0, -60.0 + 330.0 * h(2));
                let s = 5.0 + 11.0 * h(3).powi(2);
                let r = s * 0.46;
                if land.inland(q) < 20.0 + r || land.road(q).0 < 5.0 + r || land.plot(q) < r + 2.0 || crate::more::wanted(land, q, r + 3.0) || crate::south::laid(land.isle, q) < r + 1.0 || keep.iter().any(|(c, e)| c.distance(q) < r + e + 1.5) { continue }
                keep.push((q, r));
                n += 1;
                let foot = (0..8).map(|e| land.at(q + Vec2::from_angle(e as f32 * 0.785) * r)).fold(land.at(q), f32::min);
                let w = 0.88 + 0.05 * (h(4) * 5.0).floor();
                let c = rock(k).map(|c| c * w);
                p.prop_as("hoodoo", Mat4::from_scale_rotation_translation(Vec3::new(s, s, s * (0.85 + 0.5 * h(5))), Quat::from_rotation_z(h(6) * TAU), q.extend(foot - 0.3)), c);
            }
            for (i, s) in [(3usize, 11.0f32), (5, 13.0)] { let r = land.isle.roads[0]; let (a, c) = (r[i].truncate(), r[i - 1].truncate()); let d = a - c; p.prop_as("rockarch", Mat4::from_scale_rotation_translation(Vec3::new(s, s, s * 1.7), Quat::from_rotation_z(d.y.atan2(d.x) - FRAC_PI_2), land.on(a) - Vec3::Z * 0.8), rock(k)) }
            // the Old Man: one pillar with a lamp room built on his hat, steps pegged round him
            let c = on(0.0, 96.0) + Vec3::Y * 8.0;
            p.prop_as("hoodoo", Mat4::from_scale_rotation_translation(Vec3::new(20.0, 20.0, 19.0), Quat::IDENTITY, c - Vec3::Z * 0.6), rock(k));
            keep.push((c.truncate(), 12.0));
            let t = c + Vec3::Z * 36.6;
            b.cyl(Surface::Timber, t, 4.2, 0.4, 16, true);
            for i in 0..8 { let a = i as f32 / 8.0 * TAU; b.boxr(Surface::Timber, t + Vec3::new(a.cos() * 3.4, a.sin() * 3.4, 1.7), Vec3::new(0.22, 0.22, 3.2), Quat::IDENTITY); b.boxr(Surface::Timber, t + Vec3::new(a.cos() * 4.0, a.sin() * 4.0, 0.8), Vec3::new(0.14, 0.14, 1.2), Quat::IDENTITY) }
            b.cone(Surface::Thatch, t + Vec3::Z * 3.2, 4.8, 3.0, 16);
            glow(&mut small, t + Vec3::Z * 1.8, Vec3::splat(0.8));
            for i in 0..64 { let (a, z) = (i as f32 * 0.42, 1.0 + i as f32 * 0.50); let r = 20.0 * if z < 6.0 { 0.40 - 0.02 * z } else { 0.27 - 0.0032 * (z - 6.0) } + 0.6; b.boxr(Surface::Timber, c + Vec3::new(a.cos() * r, a.sin() * r, z), Vec3::new(1.5, 0.34, 0.12), Quat::from_rotation_z(a)) }
            for i in 0..5 { let a = -2.5 + i as f32 * 0.46; let q = Vec2::new(0.0, 104.0) + Vec2::from_angle(a) * 19.0; if land.road(q).0 > 4.0 { stall(&mut b, set(land.on(q), facing(q, Vec2::new(0.0, 104.0))), i % 5, [red, Surface::Awning, Surface::Shutter][i % 3]); p.prop(["spices", "jars", "rugs"][i % 3], land.on(q + Vec2::from_angle(a + 1.6) * 3.2), a, 1.4, [1.0; 3]) } }
        }
        K::Paw => {
            // the beast: twenty times as long as a man, sand to its elbows, people all over it
            let (c, s) = LION;
            keep.push((c, 42.0));
            let z = land.at(Vec2::new(c.x, c.y - 30.0));
            p.prop("lion", c.extend(z - s * 0.17 - 1.2), 0.0, s, st);
            let v = |x: f32, y: f32, h: f32| c.extend(z) + Vec3::new(x, y, h);
            // a door between its paws
            p.prop("portal", v(0.0, -11.4, 0.0), 0.0, 3.0, st);
            b.boxr(Surface::PaleStone, v(0.0, -9.4, 3.2), Vec3::new(7.4, 4.4, 8.4), Quat::IDENTITY);
            for x in [-1.0f32, 1.0] { p.prop("obelisk", v(x * 13.5, -36.0, -0.2), 0.0, 5.0, st) }
            // scaffolding up its shoulder and its face
            for (x, y, w, tall) in [(13.2f32, -2.0f32, 9.0f32, 19.0f32), (-13.2, 6.0, 12.0, 14.0)] {
                for i in 0..3 { for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(x + e * 1.3, y + (i as f32 - 1.0) * w / 2.0, tall / 2.0 - 0.5), Vec3::new(0.2, 0.2, tall + 1.0), Quat::IDENTITY) } }
                let floors = (tall / 3.6) as i32;
                for f in 1..=floors { let h = f as f32 * 3.6; b.boxr(Surface::Timber, v(x, y, h), Vec3::new(3.0, w + 0.8, 0.14), Quat::IDENTITY); small.boxr(Surface::Timber, v(x + 1.3 * x.signum(), y, h + 1.0), Vec3::new(0.08, w, 0.08), Quat::IDENTITY); b.boxr(Surface::Timber, v(x + 0.5, y + (f % 2) as f32 * 2.0 - 1.0, h - 1.8), Vec3::new(0.5, 0.12, 3.9), Quat::from_rotation_x(0.25)) }
            }
            // the dig: string and pegs, a trench with steps of sand, finds laid out on cloth, spoil heaps, barrows, a shade
            for (i, (x, y)) in [(-34.0f32, -40.0f32), (34.0, -44.0), (-40.0, -66.0)].into_iter().enumerate() {
                let q = Vec2::new(c.x + x, c.y + y);
                if land.road(q).0 < 9.0 { continue }
                keep.push((q, 9.0));
                let o = |x: f32, y: f32| land.on(q + Vec2::new(x, y));
                for e in 0..4 { let (a, r) = (e as f32 * FRAC_PI_2 + 0.785, 7.5); let (a0, a1) = (o(a.cos() * r, a.sin() * r), o((a + FRAC_PI_2).cos() * r, (a + FRAC_PI_2).sin() * r)); b.boxr(Surface::Timber, a0 + Vec3::Z * 0.4, Vec3::new(0.1, 0.1, 1.0), Quat::IDENTITY); rope(&mut small, &[a0 + Vec3::Z * 0.7, a1 + Vec3::Z * 0.7], 0.02) }
                for j in 0..4 { p.prop(["stump", "jars", "column", "boulder"][(i + j) % 4], o(-3.0 + 2.2 * j as f32, 2.0 - 1.6 * (j % 2) as f32) - Vec3::Z * if (i + j) % 4 == 2 { 3.2 } else { 0.5 }, j as f32, 1.9, st) }
                small.boxr(red, o(0.0, -3.6) + Vec3::Z * 0.05, Vec3::new(4.0, 1.8, 0.05), Quat::from_rotation_z(0.2));
                for j in 0..6 { lathe(small.mesh(Surface::Terracotta), Mat4::from_translation(o(-1.5 + 0.6 * j as f32, -3.6 + 0.12 * j as f32) + Vec3::Z * 0.08), &[(0.06, 0.0), (0.14, 0.10), (0.12, 0.22), (0.05, 0.28), (0.08, 0.34)], 8, true) }
                crate_box(&mut b, o(4.6, -3.0) + Vec3::Z * 0.4, 0.8, 0.3);
            }
            for (x, y) in [(20.0f32, -60.0f32), (-22.0, -52.0), (24.0, -34.0)] { let o = land.on(c + Vec2::new(x, y)); p.prop("camel_rest", o, x, 1.14, [1.0; 3]); lump(b.mesh(Surface::Thatch), o + Vec3::new(5.0, 3.0, 0.0), Vec3::new(2.6, 2.2, 1.3), Quat::IDENTITY, 9, |_| 1.0) }
            for (x, y, r) in [(44.0f32, -22.0f32, 4.6f32), (50.0, -38.0, 4.0), (-50.0, -46.0, 4.2)] { let q = c + Vec2::new(x, y); keep.push((q, r + 2.0)); let d = c - q; crate::doom::tent(&mut b, &mut small, land.on(q), r, r * 1.05, d.y.atan2(d.x), x as i32) }
        }
        K::Grove => {
            keep.push((POND, 42.0));
            // date palms in rows along every channel
            for i in -11..=11 { for j in -7..=7 {
                let q = POND + Vec2::new(i as f32 * 12.0, j as f32 * 10.5) + Vec2::new(hash(i, j, 5310) - 0.5, hash(i, j, 5311) - 0.5) * 2.4;
                if canal(q) < 3.2 || q.distance(POND) < 37.0 || land.road(q).0 < 4.4 || land.plot(q) < 1.0 || land.slope(q).length() > 0.5 || land.inland(q) < 12.0 || q.x.abs() > 138.0 || (q.y - POND.y).abs() > 72.0 || crate::south::laid(land.isle, q) < 2.0 { continue }
                let at = land.on(q);
                p.palms[(i + j).rem_euclid(3) as usize].push(Mat4::from_scale_rotation_translation(Vec3::splat(8.0 + 3.5 * hash(i, j, 5312)), Quat::from_rotation_z(i as f32 * 1.7 + j as f32), at - Vec3::Z * 0.2));
                p.post(at - Vec3::Z * 0.3, 0.24, 3.5);
                // (and something low between them)
                let e = at + Vec3::new(5.0, 0.0, 0.0);
                if canal(e.truncate()) > 2.4 && land.road(e.truncate()).0 > 3.0 { for a in 0..5 { let t = a as f32 * 1.26 + i as f32; plume(&mut small, Surface::Leaf, land.on(e.truncate()), Vec3::new(t.cos() * 0.6, t.sin() * 0.6, 0.9).normalize(), Vec3::new(-t.sin(), t.cos(), 0.0), 1.1, 0.24, 0.2) } if (i + j) % 3 == 0 { for a in 0..4 { lump(small.mesh(gold), land.on(e.truncate()) + Vec3::new((a as f32 * 1.6).cos() * 0.7, (a as f32 * 1.6).sin() * 0.7, 0.2), Vec3::splat(0.24), Quat::IDENTITY, 6, |_| 1.0) } } }
            } }
            keep.push((POND - Vec2::X * 92.0, 52.0)); keep.push((POND + Vec2::X * 92.0, 52.0));
            // the great wheel that lifts the water, and its trough
            let c = on(POND.x - 31.0, POND.y + 2.0).with_z(0.6);
            let ring = |r: f32, x: f32| (0..=28).map(|i| { let a = i as f32 / 28.0 * TAU; c + Vec3::new(x, a.cos() * r, 7.0 + a.sin() * r) }).collect::<Vec<Vec3>>();
            for x in [-0.8f32, 0.8] { for r in [7.0f32, 5.4] { tube(b.mesh(Surface::Timber), &ring(r, x), |_| 0.17, 6) } for i in 0..8 { b.boxr(Surface::Timber, c + Vec3::new(x, 0.0, 7.0), Vec3::new(0.16, 14.0, 0.2), Quat::from_rotation_x(i as f32 * PI / 8.0)) } for s in [-1.0f32, 1.0] { tube(b.mesh(Surface::Timber), &[c + Vec3::new(x * 2.4, s * 3.6, -2.0), c + Vec3::new(x * 2.0, 0.0, 7.2)], |_| 0.24, 7) } }
            b.boxr(Surface::Timber, c + Vec3::Z * 7.0, Vec3::new(4.8, 0.5, 0.5), Quat::IDENTITY);
            for i in 0..14 { let a = i as f32 / 14.0 * TAU; lathe(b.mesh(Surface::Terracotta), Mat4::from_translation(c + Vec3::new(0.0, a.cos() * 7.0, 6.7 + a.sin() * 7.0)), &[(0.22, -0.4), (0.42, 0.0), (0.30, 0.34), (0.38, 0.44)], 9, true) }
            b.boxr(Surface::PaleStone, c + Vec3::new(-14.0, 0.0, 9.4), Vec3::new(26.0, 1.9, 0.5), Quat::IDENTITY);
            for s in [-1.0f32, 1.0] { b.boxr(Surface::PaleStone, c + Vec3::new(-14.0, s * 0.85, 9.9), Vec3::new(26.0, 0.3, 0.7), Quat::IDENTITY) }
            for i in 0..4 { let o = c + Vec3::new(-4.0 - 7.0 * i as f32, 0.0, 0.0); let g = land.at(o.truncate()).min(0.0); b.boxr(Surface::PaleStone, o.truncate().extend((g + 9.6) / 2.0 - 0.4), Vec3::new(1.5, 1.7, 9.6 - g), Quat::IDENTITY) }
            // steps down to the water, lilies, and the elders' tower over it
            for i in 0..5 { b.boxr(Surface::PaleStone, on(0.0, POND.y - 38.0).with_z(2.3 - 0.45 * i as f32) + Vec3::Y * i as f32 * 1.5, Vec3::new(12.0, 1.7, 0.6), Quat::IDENTITY) }
            for i in 0..some(60) + 16 { let (a, r) = (i as f32 * 2.4, 25.0 * hash(i, 3, 5313).sqrt()); let q = POND + Vec2::from_angle(a) * r; if land.at(q) > -0.5 { continue } let s = 0.45 + 0.5 * hash(i, 4, 5313); lathe(small.mesh(Surface::Leaf), Mat4::from_translation(q.extend(0.05)), &[(s, 0.02), (s * 0.97, 0.05), (0.001, 0.03)], 9, false); if i % 4 == 0 { crate::towns::blossom(&mut small, q.extend(0.14), 0.19, 1) } }
            for (i, (x, y)) in [(-20.0f32, 138.0f32), (22.0, 142.0), (2.0, 150.0), (-60.0, 142.0), (62.0, 140.0)].into_iter().enumerate() { let q = Vec2::new(x, y); keep.push((q, 9.0)); mud_tower(&mut b, &mut small, set(land.on(q), facing(q, POND)), 9.0 - 0.4 * i as f32, 8.4, [5, 4, 6, 4, 3][i], i as i32 + 40) }
        }
        K::Azure => {
            // the Hall of Tides: one great dome on a white drum, four lesser round it, a colonnade in front, towers with lamps at the corners
            let c = on(0.0, 104.0);
            keep.push((Vec2::new(0.0, 100.0), 52.0));
            let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
            b.boxa(Surface::PaleStone, v(-25.0, -21.0, -4.0), v(25.0, 23.0, 1.1));
            for i in 0..4 { b.boxa(Surface::PaleStone, v(-9.0 - 0.5 * i as f32, -21.0 - 0.7 * (i + 1) as f32, -4.0), v(9.0 + 0.5 * i as f32, -20.9, 0.9 - 0.26 * i as f32)) }
            b.boxa(Surface::Plaster, v(-20.0, -13.0, 1.0), v(20.0, 20.0, 11.0));
            b.boxa(Surface::Slate, v(-20.3, -13.3, 9.4), v(20.3, 20.3, 10.0));
            b.boxa(Surface::Frame, v(-20.6, -13.6, 11.0), v(20.6, 20.6, 11.8));
            lathe(b.mesh(Surface::Plaster), Mat4::from_translation(v(0.0, 3.5, 11.0)), &[(12.6, 0.0), (12.6, 3.2), (11.4, 3.4), (11.4, 4.2)], if crate::low() { 24 } else { 44 }, false);
            p.prop("dome", v(0.0, 3.5, 14.6), 0.0, 11.4, TILE);
            for (x, y) in [(-15.5f32, -8.5f32), (15.5, -8.5), (-15.5, 15.5), (15.5, 15.5)] { p.prop("dome", v(x, y, 11.6), 0.4, 3.6, TILE) }
            p.prop("portal", v(0.0, -13.1, 1.1), 0.0, 3.5, st);
            for i in 0..8 { let x = (i as f32 - 3.5) * 5.4; if x.abs() < 3.0 { continue } p.prop("column", v(x, -18.4, 1.1), 0.0, 3.4, st); b.boxr(Surface::LitGlass, v(x * 0.92, -13.06, 5.6), Vec3::new(1.3, 0.14, 3.2), Quat::IDENTITY); b.boxr(Surface::Slate, v(x * 0.92, -13.02, 5.6), Vec3::new(2.0, 0.12, 4.0), Quat::IDENTITY) }
            b.boxa(Surface::Frame, v(-20.6, -20.0, 7.8), v(20.6, -12.8, 8.6));
            for (x, y, tall) in [(-28.0f32, -18.0f32, 30.0f32), (28.0, -18.0, 30.0), (-28.0, 24.0, 36.0), (28.0, 24.0, 36.0)] {
                // a light tower: eight-sided, two galleries, a lamp under a little dome
                let o = land.on(c.truncate() + Vec2::new(x, y));
                lathe(b.mesh(Surface::Plaster), Mat4::from_translation(o), &[(3.0, -2.0), (3.0, 2.0), (2.5, 2.4), (1.9, tall * 0.6), (1.9, tall)], 8, false);
                for z in [tall * 0.55, tall] { lathe(b.mesh(Surface::Frame), Mat4::from_translation(o + Vec3::Z * z), &[(1.9, -0.9), (3.1, 0.0), (3.1, 0.3), (1.5, 0.3)], 16, false); for i in 0..12 { let a = i as f32 / 12.0 * TAU; small.boxr(Surface::Frame, o + Vec3::new(a.cos() * 2.9, a.sin() * 2.9, z + 0.8), Vec3::new(0.12, 0.12, 1.0), Quat::from_rotation_z(a)) } let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; o + Vec3::new(a.cos() * 2.9, a.sin() * 2.9, z + 1.3) }).collect(); tube(small.mesh(Surface::Frame), &ring, |_| 0.07, 5) }
                for (z, t) in [(tall * 0.22, Surface::Slate), (tall * 0.42, Surface::Slate), (tall * 0.84, Surface::Slate)] { let r = 2.5 - 0.6 * (z / (tall * 0.6)).min(1.0); lathe(small.mesh(t), Mat4::from_translation(o + Vec3::Z * z), &[(r + 0.02, -0.5), (r + 0.10, 0.0), (r + 0.0, 0.5)], 8, false) }
                for i in 0..6 { let a = i as f32 / 6.0 * TAU; b.boxr(Surface::Frame, o + Vec3::new(a.cos() * 1.3, a.sin() * 1.3, tall + 1.5), Vec3::new(0.24, 0.24, 2.6), Quat::IDENTITY) }
                glow(&mut small, o + Vec3::Z * (tall + 1.4), Vec3::splat(0.6));
                p.prop("dome", o + Vec3::Z * (tall + 2.0), 0.0, 1.9, TILE);
            }
            // the fountain court, and houses up the steps either side of the way
            let f = on(0.0, 58.0);
            keep.push((f.truncate(), 8.0));
            lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(f + Vec3::new(9.5, 0.0, 0.0)), &[(4.4, -0.8), (4.4, 0.9), (3.9, 0.9), (3.9, 0.3), (0.001, 0.3)], 8, false);
            lathe(b.mesh(Surface::Glass), Mat4::from_translation(f + Vec3::new(9.5, 0.0, 0.0)), &[(3.92, 0.7), (0.001, 0.7)], 8, false);
            p.prop("lion", f + Vec3::new(9.5, 0.0, 0.3), 0.0, 1.5, st);
            let mut n = 0;
            for j in 0..7 { for s in [-1.0f32, 1.0] { for row in 0..3 {
                let q = Vec2::new(s * (17.0 + 15.0 * row as f32) + 2.0 * (hash(j, row, 5320) - 0.5), -88.0 + 20.0 * j as f32 + 6.0 * (row % 2) as f32);
                if land.road(q).0 < 8.5 || land.inland(q) < 24.0 || land.plot(q) < 7.0 || crate::more::wanted(land, q, 8.0) || crate::south::laid(land.isle, q) < 7.0 || keep.iter().any(|(c, r)| c.distance(q) < r + 6.5) || land.slope(q).length() > 0.7 { continue }
                keep.push((q, 6.0));
                n += 1;
                let low = (0..8).map(|e| land.at(q + Vec2::from_angle(e as f32 * 0.785) * 4.8)).fold(f32::MAX, f32::min);
                let (w, d) = (8.4 + hash(j, row + 7, 5320), 7.4);
                let yaw = if s > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
                let at = q.extend(land.at(q).max(low + 0.3));
                b.boxr(Surface::PaleStone, q.extend(at.z - 2.4), Vec3::new(w + 0.8, d + 0.8, 5.0), Quat::from_rotation_z(yaw));
                crate::doom::white_house(&mut b, &mut small, set(at, yaw), w, d, n * 3 + 11);
                if n % 3 == 0 { p.prop("dome", at + Vec3::Z * 3.7, 0.0, w * 0.36, TILE) }
            } } }
        }
        K::Pots => {
            // the kilns, as high as houses, their fires in; racks of what's drying; pots a giant could bathe in
            keep.push((YARD, 40.0));
            for (i, (x, y)) in [(-20.0f32, 10.0f32), (4.0, 22.0), (24.0, 4.0)].into_iter().enumerate() {
                let o = land.on(YARD + Vec2::new(x, y));
                lathe(b.mesh(Surface::Brick), Mat4::from_translation(o), &[(6.4, -1.5), (6.4, 0.6), (5.8, 0.8), (6.0, 4.0), (5.2, 7.6), (3.2, 11.0), (1.9, 14.0), (1.9, 16.0), (2.3, 16.3), (2.3, 17.0), (1.3, 17.0)], if crate::low() { 18 } else { 30 }, true);
                for (r, z) in [(6.1f32, 3.8f32), (5.4, 7.2)] { lathe(b.mesh(Surface::Iron), Mat4::from_translation(o), &[(r, z - 0.2), (r + 0.2, z), (r, z + 0.2)], 24, false) }
                let d = -Vec2::new(x, y - 2.0).normalize();
                let q = Quat::from_rotation_z(d.y.atan2(d.x) + FRAC_PI_2);
                let m = o + d.extend(0.0) * 5.7;
                b.boxr(Surface::LitGlass, m + Vec3::Z * 1.3, Vec3::new(1.9, 0.7, 2.4), q);
                crate::doom::arch(&mut b, set(m + d.extend(0.0) * 0.5, d.y.atan2(d.x) + FRAC_PI_2), 2.2, 3.0, 1.2, 0.9, 60 + i as i32);
                glow(&mut small, o + Vec3::Z * 17.0, Vec3::new(0.9, 0.9, 0.5));
                for j in 0..3 { p.prop("jars", o + q * Vec3::new(-4.0 - 1.6 * j as f32, -7.0, 0.0), j as f32, 2.2, [1.0; 3]) }
            }
            for i in 0..7 {
                let q = YARD + Vec2::new(-26.0 + 8.5 * i as f32, -22.0 + 3.0 * (i % 2) as f32);
                if land.road(q).0 < 5.5 { continue }
                let o = land.on(q);
                for z in 0..3 { b.boxr(Surface::Timber, o + Vec3::Z * (0.7 + 1.3 * z as f32), Vec3::new(5.6, 1.5, 0.14), Quat::IDENTITY); for j in 0..5 { lathe(small.mesh(Surface::Plaster), Mat4::from_translation(o + Vec3::new(-2.1 + 1.05 * j as f32, 0.0, 0.77 + 1.3 * z as f32)), [&[(0.16f32, 0.0f32), (0.36, 0.26), (0.30, 0.56), (0.14, 0.68), (0.20, 0.80)][..], &[(0.24, 0.0), (0.40, 0.16), (0.42, 0.34)], &[(0.12, 0.0), (0.26, 0.20), (0.10, 0.50), (0.09, 0.78), (0.15, 0.84)]][(i + j + z as usize) % 3], if crate::low() { 8 } else { 14 }, true) } }
                for s in [-1.0f32, 1.0] { for e in [-0.6f32, 0.6] { b.boxr(Surface::Timber, o + Vec3::new(s * 2.7, e, 1.9), Vec3::new(0.16, 0.16, 4.2), Quat::IDENTITY) } }
            }
            // the biggest pot ever thrown, cracked, with a tree growing out of it
            let o = on(-62.0, 104.0);
            keep.push((o.truncate(), 13.0));
            let r = 10.0;
            lathe(b.mesh(Surface::Plaster), Mat4::from_rotation_translation(Quat::from_rotation_x(0.20) * Quat::from_rotation_y(-0.14), o - Vec3::Z * 2.0), &[(r * 0.6, -0.5), (r * 0.95, 5.0), (r, 10.0), (r * 0.85, 15.0), (r * 0.52, 18.0), (r * 0.48, 19.6), (r * 0.66, 21.0), (r * 0.66, 21.8), (r * 0.44, 21.2), (r * 0.42, 18.0)], if crate::low() { 24 } else { 44 }, true);
            for (z, w) in [(8.0f32, 0.995f32), (12.0, 0.965)] { lathe(small.mesh(Surface::Frame), Mat4::from_rotation_translation(Quat::from_rotation_x(0.20) * Quat::from_rotation_y(-0.14), o - Vec3::Z * 2.0), &[(w * r, z - 0.4), (w * r + 0.12, z), (w * r, z + 0.4)], 40, false) }
            p.trees.push(Mat4::from_scale_rotation_translation(Vec3::new(20.0, 20.0, 12.0), Quat::IDENTITY, o + Vec3::new(3.0, -3.6, 15.5)));
            // and those that broke: shards standing in the sand
            for i in 0..some(60) + 20 { let h = |s: i32| hash(i, s, 5330); let q = (Vec2::new(h(1), h(2)) - 0.5) * 440.0; if land.inland(q) < 20.0 || land.road(q).0 < 6.0 || land.plot(q) < 4.0 || keep.iter().any(|(c, r)| c.distance(q) < r + 3.0) || crate::more::wanted(land, q, 4.0) { continue } let (s, a) = (1.0 + 3.0 * h(3) * h(3), h(4) * TAU); let c = land.on(q); crate::far::sheet(b.mesh(Surface::Plaster), 4, 5, true, |u, e| { let (u, e) = (u as f32 / 3.0, e as f32 / 4.0 - 0.5); let w = a + e * (1.5 - 0.8 * u); c + Vec3::new(w.cos(), w.sin(), 0.0) * s * (1.0 - 0.2 * u * u) - Vec3::new(a.cos(), a.sin(), 0.0) * s + Vec3::Z * (u * s * (1.5 - 1.2 * (e * 2.0 + 0.3 * h(5)).abs()) - 0.3) }) }
        }
        _ => {
            // the road of kings: statues and stones either side, all looking at whoever comes
            for i in 0..5 {
                let y = -88.0 + 30.0 * i as f32;
                for s in [-1.0f32, 1.0] {
                    p.prop("king", land.on(Vec2::new(s * 16.0, y)) - Vec3::Z * 0.2, -s * FRAC_PI_2, 6.4, st);
                    if i < 4 { p.prop("obelisk", land.on(Vec2::new(s * 14.5, y + 15.0)) - Vec3::Z * 0.2, 0.0, 4.4, st) }
                }
            }
            keep.push((Vec2::new(0.0, -30.0), 24.0)); keep.push((Vec2::new(0.0, 20.0), 24.0)); keep.push((Vec2::new(0.0, -74.0), 24.0));
            // the tomb: six steps of stone as high as houses, a stair straight up, a temple on top
            let c = on(TOMB.x, TOMB.y);
            keep.push((TOMB, 66.0));
            let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
            let (n, t) = (6, 5.0f32);
            for i in 0..n {
                let (s, z) = (45.0 - 6.4 * i as f32, t * i as f32);
                b.boxa(Surface::PaleStone, v(-s, -s, z - if i == 0 { 6.0 } else { 0.5 }), v(s, s, z + t));
                b.boxa(Surface::Stone, v(-s - 0.35, -s - 0.35, z + t - 0.7), v(s + 0.35, s + 0.35, z + t - 0.1));
                // carved: a row of doors nobody goes in by, and suns
                for e in 0..4 { let q = Quat::from_rotation_z(e as f32 * FRAC_PI_2); let m = (s / 4.2) as i32; for j in -m..=m { let x = j as f32 * 4.0; if e == 0 && x.abs() < 6.4 { continue } b.boxr(Surface::Stone, c + q * Vec3::new(x, -s - 0.04, z + 1.9), Vec3::new(1.9, 0.2, 3.0), q); b.boxr(if (i + j) % 2 == 0 { Surface::Slate } else { Surface::PaleStone }, c + q * Vec3::new(x, -s - 0.10, z + 1.8), Vec3::new(1.2, 0.2, 2.4), q) } }
            }
            let (top, low, high) = (t * n as f32, 45.0 + 20.0, 45.0 - 6.4 * (n - 1) as f32);
            let steps = (top / 0.30) as i32;
            for i in 0..steps { let f = (i as f32 + 0.5) / steps as f32; let y = -low + (low - high) * f; b.boxa(Surface::PaleStone, v(-4.2, y - (low - high) / steps as f32 * 0.55, (top * f - 7.0).max(-2.0)), v(4.2, y + (low - high) / steps as f32 * 0.55, top * (i + 1) as f32 / steps as f32)) }
            for s in [-1.0f32, 1.0] {
                let q = Quat::from_rotation_x(top.atan2(low - high));
                b.boxr(Surface::Stone, v(s * 4.9, -(low + high) / 2.0, top / 2.0 - 0.6), Vec3::new(1.4, ((low - high).powi(2) + top * top).sqrt() + 1.0, 3.4), q);
                p.prop("lion", v(s * 8.6, -low + 1.0, 0.0), 0.0, 3.6, st);
                for i in 0..3 { let f = 0.25 + 0.3 * i as f32; glow(&mut small, v(s * 4.9, -low + (low - high) * f, top * f + 1.7), Vec3::splat(0.42)) }
            }
            // the temple
            let w = 10.0;
            for x in [-1.0f32, -0.34, 0.34, 1.0] { for y in [-1.0f32, 1.0] { p.prop("column", v(x * w * 0.92, y * 8.6, top), 0.0, 3.3, st) } }
            b.boxa(Surface::PaleStone, v(-w * 0.72, -3.0, top), v(w * 0.72, 7.4, top + 6.6));
            b.boxa(Surface::Stone, v(-w - 0.8, -10.0, top + 6.6), v(w + 0.8, 10.0, top + 8.0));
            b.boxa(Surface::Slate, v(-w - 0.5, -9.7, top + 8.0), v(w + 0.5, 9.7, top + 8.5));
            p.prop("portal", v(0.0, -3.1, top), 0.0, 2.6, st);
            p.prop("dome", v(0.0, 1.6, top + 8.4), 0.0, 5.0, [0.80, 0.46, 0.06]);
            for s in [-1.0f32, 1.0] { crate::doom::royal(&mut small, v(s * 5.2, -3.1, top + 6.0), 1.9, 5.0) }
        }
    }
    let farms = country(&mut b, &mut small, land, plain, [Surface::Leaf, Surface::Gold], &keep, if k == K::Grove { 5 } else { 2 }, 5200 + k as i32);
    keep.extend(farms.iter().copied());
    // a line of lamps up from the village, strings of flags over the way in
    for (i, q) in land.isle.roads[0].iter().enumerate().skip(3) { if k == K::Kings { break } let o = land.on(q.truncate() + Vec2::new(if i % 2 == 0 { 3.6 } else { -3.6 }, 0.0)); if !keep.iter().any(|(c, r)| c.distance(o.truncate()) < r - 2.0) { lamp(&mut b, o, 2.9) } }
    let gate = [-5.0f32, 5.0].map(|x| pole(&mut b, land.on(TOWN + Vec2::new(x, -31.0)), 5.6));
    bunting(&mut small, gate[0], gate[1], &[red, Surface::Frame, gold]);
    for i in 0..5 { barrel(&mut b, land.on(TOWN + Vec2::new(-7.4 - 0.9 * (i % 3) as f32, -44.0 + 0.9 * (i / 3) as f32))) }
    p.clear = keep.clone();
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    floats(p, land);
    wilderness(p, land, false, &[]);
    grow(p, land, if k == K::Grove { 1500 } else if matches!(k, K::Salt | K::Night) { 160 } else { 1100 }, if k == K::Grove { 0.5 } else { 0.34 }, 0.0, 16.0);
    rocks(p, land, Surface::Rock, 160, 0.9);
    // shade trees about the open ground
    for i in 0..700 {
        let h = |s: i32| hash(i, s, 5340);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * land.isle.size * 0.9;
        if fbm(q / 40.0, 5341) < if k == K::Grove { 0.46 } else if matches!(k, K::Salt | K::Night) { 0.72 } else { 0.57 } || land.inland(q) < 26.0 || land.road(q).0 < 5.0 || land.plot(q) < 3.0 || land.slope(q).length() > 0.5 || land.at(q) > 34.0 || p.clear.iter().any(|(c, r)| c.distance(q) < *r + 1.0) || crate::more::wanted(land, q, 3.0) || crate::south::laid(land.isle, q) < 2.0 { continue }
        plant(p, land.on(q), h(3) < 0.3, h(4), h(5));
    }
}
