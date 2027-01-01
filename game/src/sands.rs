//! The second eight of the isles round Doom Island (Jacob, Jan 1, 2027: "make the same amount of islands that you have in the other two"):
//! Halfburied, a city up to its roofs in sand; Whitepan, a salt flat where pirates sail ships on wheels; Gildvein, a gold mine; Spikebloom,
//! a wood of cactus with people living in it; Nightsand, black dunes round a mirror of black glass; Echo Gap, a gorge with the Skyborn's
//! houses hung on its walls; Noonstone, a sundial as big as a square; and Manyhue, where all the sea's cloth is dyed. They go the way of the
//! first eight (`west.rs`), which hands over to here; what stands about on them is from Blender (`blender/sands.py`).

use crate::isles::Kind as K;
use crate::land::{fbm, hash, noise, smooth, Land};
use crate::place::Place;
use crate::settle::{facing, set};
use crate::sky::{glow, lathe, lump, plate, rope, rope_bridge, tube};
use crate::south::{hill, TOWN};
use crate::towns::{pole, seat, stall, Style};
use crate::west::{beds, dunes, mud_tower, rock, stone};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The middle of what each is known for.
const HALL: Vec2 = Vec2::new(0.0, 100.0);
const DOCK: Vec2 = Vec2::new(0.0, 84.0);
const YARD: Vec2 = Vec2::new(0.0, 66.0);
const GLADE: Vec2 = Vec2::new(0.0, 84.0);
const MIRROR: Vec2 = Vec2::new(0.0, 92.0);
const BASIN: Vec2 = Vec2::new(0.0, 112.0);
pub const DIAL: Vec2 = Vec2::new(0.0, 84.0);
const WATCH: Vec2 = Vec2::new(92.0, 150.0);
const COURT: Vec2 = Vec2::new(0.0, 76.0);

pub fn mine(k: K) -> bool {
    matches!(k, K::Sunk | K::Salt | K::Gild | K::Spikes | K::Night | K::Split | K::Noon | K::Dyes)
}

pub fn wide(k: K) -> f32 {
    match k { K::Sunk => 262.0, K::Salt => 280.0, K::Gild => 276.0, K::Spikes => 254.0, K::Night => 258.0, K::Split => 268.0, K::Noon => 276.0, _ => 252.0 }
}

/// What's on top of the beach.
pub fn height(k: K, p: Vec2, d: f32, way: f32) -> f32 {
    let inside = |a: f32, b: f32| smooth(a, b, d);
    let soft = smooth(8.0, 40.0, way);
    match k {
        K::Sunk => {
            let q = p.distance(HALL);
            inside(16.0, 90.0) * (soft * 13.0 * dunes(p, 58.0, 5410) * smooth(40.0, 90.0, q) + soft * 9.0 * smooth(36.0, 62.0, q) * smooth(120.0, 70.0, q) + 2.0)
        }
        K::Salt => inside(8.0, 50.0) * (0.9 + 0.5 * fbm(p / 60.0, 5420)),
        K::Gild => {
            let e = p.y - 112.0 + (fbm(p / 30.0, 5430) - 0.5) * 30.0;
            inside(12.0, 60.0) * (5.0 + 4.0 * fbm(p / 40.0, 5431) + beds(e, &[(0.0, 15.0), (9.0, 13.0), (20.0, 13.0)]) * smooth(200.0, 130.0, p.x.abs()))
        }
        K::Spikes => inside(12.0, 70.0) * (4.0 + fbm(p / 40.0, 5440) * 6.0 + 7.0 * hill(p, Vec2::new(-120.0, 100.0), 80.0) + 8.0 * hill(p, Vec2::new(126.0, 130.0), 80.0)),
        K::Night => {
            let q = p.distance(MIRROR) + (fbm(p / 18.0, 5450) - 0.5) * 9.0;
            inside(14.0, 80.0) * (soft * 11.0 * dunes(p, 50.0, 5451) * smooth(70.0, 110.0, q) + 2.0 + soft * 13.0 * smooth(36.0, 54.0, q) * smooth(92.0, 62.0, q))
        }
        K::Split => {
            // high ground, and the way through it
            let e = (way - 12.0).min(p.distance(BASIN) - 38.0) + (fbm(p / 22.0, 5460) - 0.5) * 9.0;
            inside(12.0, 60.0) * (2.0 + 2.0 * fbm(p / 40.0, 5461)) + inside(40.0, 84.0) * smooth(-106.0, -88.0, p.y) * beds(e, &[(0.0, 14.0), (5.5, 11.0), (11.0, 9.0)])
        }
        K::Noon => inside(12.0, 70.0) * (1.5 + 7.5 * smooth(-90.0, 30.0, p.y) + 3.0 * fbm(p / 44.0, 5470) + 12.0 * hill(p, WATCH, 52.0)),
        _ => inside(12.0, 70.0) * (4.0 + 5.0 * fbm(p / 42.0, 5480) + 10.0 * hill(p, Vec2::new(-130.0, 120.0), 84.0) + 9.0 * hill(p, Vec2::new(128.0, 90.0), 76.0)),
    }
}

/// The land behind: how deep its dunes are, and whether its hills are cut in steps.
pub fn lie(k: K) -> (f32, bool) {
    match k { K::Salt => (1.5, false), K::Sunk => (15.0, false), K::Night => (12.0, false), K::Gild | K::Split => (4.0, true), K::Spikes => (5.0, true), _ => (4.0, false) }
}

pub fn grounds(k: K) -> ([Vec3; 2], [Vec3; 2], [Vec3; 2]) {
    let v = Vec3::new;
    match k {
        K::Sunk => ([v(0.90, 0.70, 0.40), v(0.99, 0.84, 0.55)], [v(0.88, 0.67, 0.37), v(0.98, 0.81, 0.52)], [v(0.70, 0.50, 0.30), v(0.87, 0.69, 0.45)]),
        K::Salt => ([v(0.90, 0.86, 0.80), v(0.98, 0.95, 0.91)], [v(0.90, 0.86, 0.82), v(0.99, 0.97, 0.95)], [v(0.66, 0.56, 0.50), v(0.86, 0.78, 0.72)]),
        K::Gild => ([v(0.82, 0.62, 0.34), v(0.93, 0.77, 0.50)], [v(0.72, 0.50, 0.25), v(0.86, 0.66, 0.38)], [v(0.46, 0.27, 0.13), v(0.78, 0.53, 0.26)]),
        K::Spikes => ([v(0.89, 0.66, 0.44), v(0.97, 0.80, 0.60)], [v(0.66, 0.56, 0.28), v(0.84, 0.70, 0.42)], [v(0.62, 0.34, 0.22), v(0.84, 0.56, 0.38)]),
        K::Night => ([v(0.17, 0.16, 0.18), v(0.30, 0.28, 0.32)], [v(0.15, 0.14, 0.16), v(0.28, 0.26, 0.30)], [v(0.07, 0.06, 0.09), v(0.20, 0.17, 0.24)]),
        K::Split => ([v(0.89, 0.58, 0.46), v(0.97, 0.74, 0.62)], [v(0.84, 0.50, 0.37), v(0.93, 0.66, 0.52)], [v(0.56, 0.22, 0.17), v(0.88, 0.52, 0.42)]),
        K::Noon => ([v(0.90, 0.80, 0.60), v(0.98, 0.91, 0.75)], [v(0.68, 0.62, 0.36), v(0.85, 0.77, 0.52)], [v(0.68, 0.60, 0.48), v(0.88, 0.81, 0.68)]),
        _ => ([v(0.88, 0.70, 0.47), v(0.96, 0.82, 0.61)], [v(0.68, 0.55, 0.29), v(0.84, 0.69, 0.42)], [v(0.56, 0.35, 0.25), v(0.79, 0.56, 0.40)]),
    }
}

/// What each colour of dye is: the vats', the cloth's.
const HUES: [[f32; 3]; 8] = [[0.78, 0.05, 0.06], [0.95, 0.48, 0.03], [0.04, 0.16, 0.66], [0.42, 0.04, 0.44], [0.03, 0.46, 0.34], [0.92, 0.72, 0.08], [0.86, 0.14, 0.38], [0.04, 0.42, 0.62]];

pub fn colour(k: K, p: Vec2, h: f32, c: Vec3, rocky: f32, broad: f32, fine: f32, grain: f32) -> Vec3 {
    let v = Vec3::new;
    let laid = |p: Vec2, size: f32, c: Vec3| { let i = (p / size).floor(); let e = (p / size - i - 0.5).abs().max_element(); c * (0.82 + 0.24 * hash(i.x as i32, i.y as i32, 5403)) * (1.0 - 0.28 * smooth(0.43, 0.49, e)) * (0.94 + 0.1 * fine) };
    let bands = |a: Vec3, b: Vec3| a.lerp(b, noise(Vec2::new(h * 0.45 + broad * 1.3, 0.5), 5401) * 0.65 + 0.35 * fine);
    match k {
        K::Salt => {
            // the salt dries in six-sided plates with a rim round each
            let q = p / 5.2 + Vec2::new(fbm(p / 7.0, 5421), fbm(p / 7.0, 5422)) * 0.5;
            let (mut near, mut next) = (9.0f32, 9.0f32);
            for i in -1..=1 { for j in -1..=1 {
                let g = q.floor() + Vec2::new(i as f32, j as f32);
                let o = g + Vec2::new(0.5 * (g.y.rem_euclid(2.0)) + 0.25 * hash(g.x as i32, g.y as i32, 5423), 0.5 + 0.2 * hash(g.x as i32, g.y as i32, 5424));
                let d = o.distance(q);
                if d < near { next = near; near = d } else { next = next.min(d) }
            } }
            let flat = smooth(2.9, 3.6, h) * (1.0 - rocky);
            let c = c.lerp(v(0.97, 0.95, 0.93) * (0.94 + 0.08 * fine), flat * 0.85);
            c * (1.0 - 0.16 * flat * smooth(0.16, 0.02, next - near)) + v(0.02, 0.0, 0.01) * broad
        }
        K::Gild => {
            let c = c.lerp(bands(v(0.42, 0.22, 0.10), v(0.90, 0.64, 0.30)), rocky.max(smooth(20.0, 28.0, h) * 0.5));
            // (trodden and oily round the workings)
            c.lerp(v(0.40, 0.30, 0.20).lerp(v(0.55, 0.42, 0.27), grain), smooth(44.0, 30.0, p.distance(YARD)) * 0.7)
        }
        K::Split => c.lerp(bands(v(0.50, 0.17, 0.14), v(0.94, 0.58, 0.46)), rocky.max(smooth(16.0, 26.0, h) * 0.5)),
        K::Spikes => c.lerp(bands(v(0.58, 0.28, 0.18), v(0.90, 0.60, 0.40)), rocky).lerp(v(0.44, 0.46, 0.20) * (0.8 + 0.3 * grain), smooth(0.50, 0.66, fbm(p / 13.0, 5441)) * 0.55 * smooth(2.4, 3.6, h) * (1.0 - rocky)),
        K::Night => {
            // (something in it glints)
            let c = c * (0.86 + 0.28 * ((p.x * 0.35 + p.y) * 2.3 + fbm(p / 5.0, 5100) * 9.0).sin().max(0.0));
            c + v(0.20, 0.17, 0.27) * smooth(0.80, 0.90, grain) * 0.5
        }
        K::Noon => {
            let q = p - DIAL;
            let (r, a) = (q.length(), q.y.atan2(q.x));
            let mut s = laid(p, 2.2, v(0.88, 0.82, 0.68));
            // rings, and a line for every hour
            for ring in [22.0f32, 40.0, 54.0] { s = s.lerp(v(0.52, 0.34, 0.14), smooth(0.7, 0.4, (r - ring).abs())) }
            let hour = ((a / TAU * 24.0).rem_euclid(1.0) - 0.5).abs();
            s = s.lerp(v(0.24, 0.26, 0.34), smooth(0.45, 0.25, (0.5 - hour) * TAU / 24.0 * r) * smooth(22.0, 23.0, r) * smooth(54.0, 53.0, r));
            c.lerp(s, smooth(-0.6, 0.8, 57.0 - r)).lerp(laid(p, 1.9, v(0.84, 0.78, 0.64)), smooth(-1.0, 1.0, (25.0 - p.distance(TOWN)).max(20.0 - p.distance(WATCH))))
        }
        K::Dyes => {
            // the ground's been spilt on for three hundred years
            let c = c.lerp(laid(p, 1.6, v(0.76, 0.60, 0.44)), smooth(-1.0, 2.0, 42.0 - p.distance(COURT)));
            let i = (noise(p / 7.0, 5481) * 7.99) as usize;
            c.lerp(Vec3::from(HUES[i]) * 0.9, smooth(0.52, 0.70, fbm(p / 4.0, 5482)) * 0.5 * smooth(50.0, 30.0, p.distance(COURT)))
        }
        _ => c,
    }
}

pub fn tinted(k: K, s: Surface) -> Option<[f32; 4]> {
    Some(match (k, s) {
        (K::Sunk, Surface::Plaster) => [0.98, 0.78, 0.54, 0.95],
        (K::Salt, Surface::Plaster) => [1.14, 1.10, 1.06, 0.8],
        (K::Gild, Surface::Plaster) => [0.90, 0.66, 0.40, 0.95],
        (K::Spikes, Surface::Plaster) => [0.96, 0.64, 0.44, 0.95],
        (K::Night, Surface::Plaster) => [0.30, 0.27, 0.36, 0.7],
        (K::Split, Surface::Plaster) => [0.96, 0.56, 0.44, 0.95],
        (K::Noon, Surface::Plaster) => [1.12, 1.06, 0.92, 0.9],
        (K::Dyes, Surface::Plaster) => [0.90, 0.60, 0.38, 0.95],
        (K::Sunk, Surface::Snow) => [0.05, 0.26, 0.34, 0.95],
        (K::Salt, Surface::Snow) => [0.50, 0.02, 0.03, 0.95],
        (K::Gild, Surface::Iron) => [0.075, 0.065, 0.06, 0.6],
        (K::Gild, Surface::Snow) => [0.58, 0.36, 0.03, 0.95],
        (K::Spikes, Surface::Snow) => [0.66, 0.06, 0.22, 0.95],
        (K::Night, Surface::Snow) => [0.26, 0.05, 0.50, 0.95],
        (K::Split, Surface::Snow) => [0.04, 0.34, 0.42, 0.95],
        (K::Noon, Surface::Snow) => [0.05, 0.10, 0.36, 0.95],
        (K::Dyes, Surface::Snow) => [0.56, 0.03, 0.30, 0.95],
        (K::Night, Surface::Slate) => [0.16, 0.10, 0.30, 0.3],
        (K::Night, Surface::Frame) => [0.66, 0.60, 0.80, 0.8],
        (K::Night, Surface::Glass) => [0.012, 0.010, 0.020, 0.03],
        (K::Night, Surface::Thatch) => [0.42, 0.36, 0.44, 0.95],
        (K::Noon, Surface::Slate) => [0.72, 0.44, 0.12, 0.35],
        (K::Salt, Surface::Frame) => [1.1, 1.08, 1.06, 0.7],
        _ => return None,
    })
}

pub fn cut(k: K) -> [f32; 3] {
    match k { K::Sunk => [0.84, 0.64, 0.40], K::Salt => [0.95, 0.90, 0.85], K::Gild => [0.72, 0.52, 0.30], K::Spikes => [0.80, 0.52, 0.36], K::Night => [0.17, 0.15, 0.22], K::Split => [0.84, 0.46, 0.36], K::Noon => [0.92, 0.84, 0.68], _ => [0.80, 0.56, 0.38] }
}
pub fn wild_rock(k: K) -> [f32; 3] {
    match k { K::Sunk => [0.76, 0.56, 0.34], K::Salt => [0.80, 0.70, 0.64], K::Gild => [0.68, 0.45, 0.22], K::Spikes => [0.78, 0.44, 0.29], K::Night => [0.13, 0.11, 0.17], K::Split => [0.80, 0.37, 0.28], K::Noon => [0.80, 0.72, 0.58], _ => [0.72, 0.46, 0.32] }
}

/// What's wild there, how much of each: crag, hoodoo, boulder, cactus, aloe, dead tree, barrel cactus, prickly pear, black glass.
pub fn odds(k: K) -> [f32; 9] {
    match k {
        K::Sunk => [0.2, 0.0, 0.5, 0.6, 0.6, 1.4, 0.5, 0.6, 0.0],
        K::Salt => [0.2, 0.3, 0.6, 0.0, 0.1, 0.4, 0.0, 0.1, 0.0],
        K::Gild => [1.4, 0.3, 2.2, 0.8, 0.6, 1.2, 0.6, 0.8, 0.0],
        K::Spikes => [0.2, 0.2, 0.8, 4.0, 1.4, 0.2, 2.6, 2.8, 0.0],
        K::Night => [0.6, 0.2, 1.0, 0.0, 0.0, 1.2, 0.0, 0.0, 3.4],
        K::Split => [1.6, 1.2, 1.6, 0.8, 0.8, 0.8, 0.6, 0.8, 0.0],
        K::Noon => [0.3, 0.0, 1.0, 0.8, 2.2, 0.2, 0.8, 1.4, 0.0],
        _ => [0.5, 0.1, 1.2, 1.0, 1.4, 0.5, 0.8, 1.6, 0.0],
    }
}

// ---- Houses ----

/// How they build there.
pub fn home(p: &mut Place, b: &mut Builder, small: &mut Builder, k: K, at: Mat4, w: f32, d: f32, n: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let yaw = q.to_euler(glam::EulerRot::ZYX).0;
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    match k {
        K::Gild => crate::towns::house(b, at, w, d, 5430 + n as u32 * 13, Style { wall: Surface::Timber, roof: [Surface::Thatch, Surface::Slate][n as usize % 2], framed: true }),
        K::Spikes => {
            // a round cactus, hollowed
            let r = w * 0.55;
            p.prop("barrel", v(0.0, 0.3, -0.2), yaw + n as f32 * 0.3, r * 1.9, [1.0; 3]);
            p.prop("portal", v(0.0, -r * 0.98, 0.0), yaw, 1.36, stone(k));
            b.boxr(Surface::Plaster, v(0.0, -r * 0.72, 1.3), Vec3::new(2.5, 1.5, 3.2), q);
            for s in [-1.0f32, 1.0] { let t = q * Quat::from_rotation_z(s * 0.72); plate(small, Surface::LitGlass, c + t * Vec3::new(0.0, -r * 1.0, r * 0.95), 0.44, t, 0.14); let ring: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; c + t * Vec3::new(a.cos() * 0.52, -r * 1.01, r * 0.95 + a.sin() * 0.52) }).collect(); tube(b.mesh(Surface::Timber), &ring, |_| 0.09, 5) }
            tube(b.mesh(Surface::Iron), &[v(r * 0.45, 0.4, r * 1.3), v(r * 0.5, 0.4, r * 2.1), v(r * 0.62, 0.4, r * 2.3)], |_| 0.16, 7);
        }
        K::Salt => {
            // cut salt to the eaves, a sail for a roof, a mast with her colours on it
            b.boxr(Surface::Plaster, v(0.0, 0.0, 1.3), Vec3::new(w, d, 3.6), q);
            for z in [0.2f32, 1.25, 2.3] { b.boxr(Surface::PaleStone, v(0.0, 0.0, z), Vec3::new(w + 0.10, d + 0.10, 0.10), q) }
            b.boxr(Surface::Door, v(0.0, -d / 2.0 - 0.04, 1.15), Vec3::new(1.2, 0.16, 2.3), q);
            for s in [-1.0f32, 1.0] { b.boxr(Surface::Frame, v(s * w * 0.33, -d / 2.0 - 0.02, 1.7), Vec3::new(1.1, 0.14, 1.1), q); b.boxr(Surface::LitGlass, v(s * w * 0.33, -d / 2.0 - 0.07, 1.7), Vec3::new(0.8, 0.12, 0.8), q) }
            let (n0, n1) = (8usize, 6usize);
            let cloth = [Surface::Snow, Surface::Awning, Surface::Frame][n as usize % 3];
            crate::far::sheet(b.mesh(cloth), n0, n1, true, |i, j| { let (x, y) = (i as f32 / (n0 - 1) as f32 * 2.0 - 1.0, j as f32 / (n1 - 1) as f32 * 2.0 - 1.0); v(x * (w * 0.5 + 0.7), y * (d * 0.5 + 0.8), 3.25 + 1.9 * (1.0 - x.abs()).powf(0.8) - 0.35 * (1.0 - y * y) * (1.0 - x * x)) });
            b.boxr(Surface::Timber, v(0.0, 0.0, 4.95), Vec3::new(0.16, d + 1.8, 0.16), q);
            tube(b.mesh(Surface::Timber), &[v(w * 0.5 + 0.3, d * 0.3, 0.0), v(w * 0.5 + 0.3, d * 0.3, 8.2)], |_| 0.12, 7);
            small.boxr(cloth, v(w * 0.5 + 1.2, d * 0.3, 7.6), Vec3::new(1.7, 0.05, 0.9), q);
        }
        K::Night => {
            // a low black dome with its windows lit
            let r = w * 0.52;
            lathe(b.mesh(Surface::Plaster), Mat4::from_rotation_translation(q, c), &[(r + 0.3, -1.0), (r + 0.3, 0.6), (r, 0.7), (r * 1.02, 1.8), (r * 0.94, 3.0), (r * 0.70, 4.1), (r * 0.34, 4.8), (0.001, 5.0)], if crate::low() { 14 } else { 26 }, false);
            for (z, e) in [(0.75f32, 1.02f32), (2.3, 1.02)] { lathe(small.mesh(Surface::Frame), Mat4::from_rotation_translation(q, c), &[(r * e, z - 0.08), (r * e + 0.05, z), (r * e, z + 0.08)], 20, false) }
            p.prop("portal", v(0.0, -r - 0.05, 0.0), yaw, 1.3, stone(k));
            for i in 0..5 { let a = -FRAC_PI_2 + (i as f32 - 2.0) * 1.05 + if i == 2 { 3.0 } else { 0.0 }; let t = q * Quat::from_rotation_z(a + FRAC_PI_2); b.boxr(Surface::LitGlass, c + t * Vec3::new(0.0, -r * 1.0, 1.75), Vec3::new(0.5, 0.24, 1.0), t) }
            plate(small, Surface::Gold, v(0.0, 0.0, 5.35), 0.34, q, 0.08);
        }
        K::Split => mud_tower(b, small, at, w * 0.82, d * 0.86, 2 + (n * 5) % 3, n),
        K::Dyes => {
            mud_tower(b, small, at, w, d, 1 + n % 2, n);
            let top = 0.5 + 3.1 * (1 + n % 2) as f32;
            p.prop("drying", v(0.0, 0.0, top), yaw + 0.2, 1.15 + 0.02 * w, HUES[(n * 3) as usize % 8]);
        }
        K::Noon => {
            crate::doom::white_house(b, small, at, w, d, n * 3 + 1);
            if n % 2 == 0 { p.prop("dome", v(0.0, 0.0, 3.6), yaw, w * 0.33, [0.74, 0.42, 0.06]) }
        }
        _ => {
            crate::doom::white_house(b, small, at, w, d, n * 5 + 2);
            if n % 3 == 1 { p.prop("dome", v(0.0, 0.0, 3.6), yaw, w * 0.33, [0.06, 0.40, 0.42]) }
        }
    }
}

// ---- What each is known for ----

/// Each isle's own sights. (What it leaves in `keep` is ground nothing else is to be put on.)
pub fn sights(p: &mut Place, b: &mut Builder, small: &mut Builder, land: &Land, keep: &mut Vec<(Vec2, f32)>) {
    let k = land.isle.kind;
    let st = stone(k);
    let (red, gold) = (Surface::Snow, Surface::Gold);
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let clear = |q: Vec2, r: f32, keep: &[(Vec2, f32)]| land.road(q).0 > r + 3.0 && land.inland(q) > 18.0 + r && land.plot(q) > r && !crate::more::wanted(land, q, r + 2.0) && crate::south::laid(land.isle, q) > r && keep.iter().all(|(c, e)| c.distance(q) > r + e);
    match k {
        K::Sunk => {
            // the great hall, sand to the sills of its dome, its four towers leaning every way
            let c = on(HALL.x, HALL.y);
            keep.push((HALL, 36.0));
            p.prop("dome", c - Vec3::Z * 3.0, 0.0, 15.0, [0.05, 0.36, 0.40]);
            for (x, y, s, sink, a, e) in [(-23.0f32, -13.0f32, 3.9f32, 1.0f32, 0.10f32, -0.06f32), (23.0, -11.0, 3.9, 4.5, -0.06, 0.13), (-21.0, 22.0, 3.9, 6.5, -0.16, -0.10), (22.0, 23.0, 3.9, 2.5, 0.05, 0.05)] {
                p.prop_as("minaret", Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_x(a) * Quat::from_rotation_y(e), c + Vec3::new(x, y, -sink)), st);
            }
            // what they've dug out: the door, a stair of boards down to it, walls of wattle to keep the sand off
            p.prop("portal", c + Vec3::new(0.0, -13.9, -0.2), 0.0, 3.1, st);
            b.boxr(Surface::PaleStone, c + Vec3::new(0.0, -12.4, 3.0), Vec3::new(6.6, 3.4, 8.0), Quat::IDENTITY);
            for s in [-1.0f32, 1.0] { for i in 0..9 { let q = HALL + Vec2::new(s * (5.0 + 0.35 * i as f32), -16.0 - 2.1 * i as f32); let o = land.on(q); b.boxr(Surface::Timber, o + Vec3::Z * 0.8, Vec3::new(0.14, 0.14, 2.4), Quat::IDENTITY); small.boxr(Surface::Thatch, o + Vec3::new(0.0, 1.0, 0.8), Vec3::new(0.12, 2.1, 1.7), Quat::IDENTITY) } p.prop("lion", land.on(HALL + Vec2::new(s * 9.5, -27.0)) - Vec3::Z * 0.9, 0.0, 3.2, st) }
            // the rest of the city: only roofs, upper rooms and the tops of domes, every one at its own slant
            let mut roofs: Vec<Vec3> = vec![];
            for i in 0..900 {
                if roofs.len() >= 26 { break }
                let h = |s: i32| hash(i, s, 5411);
                let q = Vec2::new((h(1) - 0.5) * 320.0, -70.0 + 290.0 * h(2));
                if !clear(q, 7.5, keep) { continue }
                keep.push((q, 7.5));
                let o = land.on(q);
                let lean = Quat::from_rotation_z(h(3) * TAU) * Quat::from_rotation_x((h(4) - 0.5) * 0.34) * Quat::from_rotation_y((h(5) - 0.5) * 0.30);
                let n = roofs.len() as i32;
                match n % 5 {
                    0 => p.prop_as("dome", Mat4::from_scale_rotation_translation(Vec3::splat(4.6 + 2.0 * h(6)), lean, o - Vec3::Z * 3.4), if n % 2 == 0 { [0.05, 0.36, 0.40] } else { [0.62, 0.22, 0.10] }),
                    3 => p.prop_as("minaret", Mat4::from_scale_rotation_translation(Vec3::splat(2.8), lean, o - Vec3::Z * (1.5 + 4.0 * h(6))), st),
                    _ => crate::doom::white_house(b, small, Mat4::from_rotation_translation(lean, o - Vec3::Z * (1.4 + 1.8 * h(6))), 8.0 + 2.0 * h(7), 7.0, n * 7 + 3),
                }
                roofs.push(o);
            }
            for i in 0..10 { let a = i as f32 * 0.63; let q = HALL + Vec2::from_angle(a) * 33.0; if land.road(q).0 > 4.0 { p.prop("column", land.on(q) - Vec3::Z * (1.0 + 3.0 * hash(i, 1, 5412)), a, 3.4, st) } }
            for (x, y) in [(-12.0f32, 52.0f32), (13.0, 46.0)] { let o = on(x, y); if land.road(o.truncate()).0 > 4.0 { stall(b, set(o, if x < 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 }), 2, red); p.prop("camel_rest", o + Vec3::new(x * 0.4, 5.0, 0.0), x, 1.12, [1.0; 3]) } }
        }
        K::Salt => {
            // the Salt Queen, as tall as a church, up on the pan for good; her daughters drawn up round her, ready to race
            keep.push((DOCK, 46.0));
            let c = on(DOCK.x, DOCK.y + 8.0);
            p.prop("landship", c, 0.16, 8.4, [0.62, 0.03, 0.04]);
            for i in 0..7 {
                let a = -2.6 + 0.50 * i as f32 + if i > 2 { 0.42 } else { 0.0 };
                let q = DOCK + Vec2::new(a.cos() * 35.0, a.sin() * 35.0 + 6.0);
                if land.road(q).0 < 6.0 { continue }
                p.prop("landship", land.on(q), a + FRAC_PI_2 + PI, 2.5, HUES[i]);
            }
            // a course round the pan, marked with pennants, and three of them out on it
            for i in 0..44 { let a = i as f32 / 44.0 * TAU; let q = Vec2::new(a.cos() * 128.0, 60.0 + a.sin() * 104.0); if land.road(q).0 < 5.0 || land.inland(q) < 10.0 || land.plot(q) < 2.0 { continue } let o = land.on(q); b.boxr(Surface::Timber, o + Vec3::Z * 1.3, Vec3::new(0.14, 0.14, 3.0), Quat::IDENTITY); small.boxr([red, gold, Surface::Shutter][i % 3], o + Vec3::new(0.7, 0.0, 2.4), Vec3::new(1.3, 0.05, 0.7), Quat::from_rotation_z(0.2)) }
            for (i, a) in [0.5f32, 0.72, 1.9, 2.9].into_iter().enumerate() { let q = Vec2::new(a.cos() * 114.0, 60.0 + a.sin() * 92.0); if clear(q, 7.0, keep) { keep.push((q, 7.0)); p.prop("landship", land.on(q), a + PI, 2.9, HUES[i * 2 + 1]) } }
            // salt raked up in cones, and blocks cut and stacked to go
            for i in 0..400 {
                if keep.len() > 44 { break }
                let h = |s: i32| hash(i, s, 5425);
                let q = Vec2::new((h(1) - 0.5) * 340.0, -90.0 + 300.0 * h(2));
                let r = 1.8 + 1.8 * h(3);
                if !clear(q, r, keep) { continue }
                keep.push((q, r + 3.0));
                let o = land.on(q);
                if i % 3 == 0 { for j in 0..6 { b.boxr(Surface::Plaster, o + Vec3::new((j % 3) as f32 * 1.25 - 1.2, 0.0, 0.45 + 0.95 * (j / 3) as f32), Vec3::new(1.15, 1.5, 0.9), Quat::from_rotation_z(0.06 * h(4 + j))) } } else { b.cone(Surface::Plaster, o - Vec3::Z * 0.1, r, r * 1.15, 18) }
            }
            for i in 0..5 { let o = on(-20.0 + 10.0 * i as f32, DOCK.y + 38.0); stall(b, set(o, 0.0), i % 5, [red, Surface::Awning, Surface::Shutter][i % 3]) }
            crate::camps::fire(b, small, on(-14.0, DOCK.y - 22.0), true, 3);
            for i in 0..5 { let a = i as f32 * 1.26; seat(b, on(-14.0 + a.cos() * 4.0, DOCK.y - 22.0 + a.sin() * 4.0), a + FRAC_PI_2) }
        }
        K::Gild => {
            keep.push((YARD, 44.0));
            // three shafts
            for (i, (x, y, s)) in [(-22.0f32, 6.0f32, 3.3f32), (22.0, 12.0, 3.9), (0.0, 30.0, 2.7)].into_iter().enumerate() {
                p.prop("headframe", land.on(YARD + Vec2::new(x, y)), [0.5, -0.4, 0.0][i], s, [1.0; 3]);
            }
            // ways in under the cliff, timbered, with lamps
            for x in [-74.0f32, -48.0, -24.0, 26.0, 52.0, 78.0] {
                let Some(y) = (0..90).map(|i| 84.0 + i as f32 * 0.5).find(|y| land.at(Vec2::new(x, y + 3.0)) > land.at(Vec2::new(x, *y)) + 4.2) else { continue };
                let o = on(x, y);
                keep.push((o.truncate(), 6.0));
                for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, o + Vec3::new(s * 1.9, 0.0, 1.8), Vec3::new(0.5, 0.6, 4.2), Quat::IDENTITY); glow(small, o + Vec3::new(s * 2.5, -0.5, 2.7), Vec3::new(0.24, 0.24, 0.34)) }
                b.boxr(Surface::Timber, o + Vec3::Z * 3.9, Vec3::new(5.2, 0.7, 0.55), Quat::IDENTITY);
                b.boxr(Surface::Iron, o + Vec3::new(0.0, 0.7, 1.8), Vec3::new(3.5, 1.2, 4.0), Quat::IDENTITY);
            }
            // rails from the workings to the top of the village, tubs on them
            let line = [Vec2::new(13.0, 92.0), Vec2::new(12.0, 60.0), Vec2::new(11.0, 20.0), Vec2::new(12.5, -20.0), Vec2::new(12.0, -58.0), Vec2::new(12.0, -100.0)];
            let mut far = 0.0f32;
            for w in line.windows(2) {
                let (a, c) = (w[0], w[1]);
                let n = (a.distance(c) / 0.9) as i32;
                let yaw = (c - a).y.atan2((c - a).x) + FRAC_PI_2;
                for i in 0..n {
                    let (q, e) = (a.lerp(c, i as f32 / n as f32), a.lerp(c, (i + 1) as f32 / n as f32));
                    let (o, u) = (land.on(q), land.on(e));
                    let t = Quat::from_rotation_arc(Vec3::NEG_Y, (u - o).normalize());
                    b.boxr(Surface::Timber, o + Vec3::Z * 0.04, Vec3::new(1.9, 0.34, 0.16), t);
                    for s in [-1.0f32, 1.0] { small.boxr(Surface::Iron, (o + u) * 0.5 + t * Vec3::X * s * 0.60 + Vec3::Z * 0.18, Vec3::new(0.10, o.distance(u) + 0.04, 0.13), t) }
                    far += 0.9;
                    if far > 17.0 { far = 0.0; p.prop_as("minecart", Mat4::from_scale_rotation_translation(Vec3::splat(2.1), t, o + Vec3::Z * 0.22), [1.0; 3]) }
                    keep.push((q, 1.6));
                }
                let _ = yaw;
            }
            // heaps of what came up, gold in some of it; a trough to wash it in
            for i in 0..16 {
                let h = |s: i32| hash(i, s, 5433);
                let q = YARD + Vec2::from_angle(h(1) * TAU) * (26.0 + 15.0 * h(2));
                if land.road(q).0 < 7.0 || (q.x - 12.0).abs() < 5.0 { continue }
                let (o, r) = (land.on(q), 1.6 + 1.9 * h(3));
                lump(b.mesh(Surface::Rock), o, Vec3::new(r * 1.2, r, r * 0.85), Quat::from_rotation_z(h(4) * 6.0), 10, |d| 1.0 + 0.16 * (d.x * 9.0 + d.y * 7.0).sin() * (d.z * 8.0).cos());
                for j in 0..9 { let a = j as f32 * 2.4; let e = 0.35 + 0.06 * j as f32; lump(small.mesh(gold), o + Vec3::new(a.cos() * r * e * 1.1, a.sin() * r * e * 0.95, r * 0.86 * (1.0 - e * e).max(0.0).sqrt()), Vec3::splat(0.13 + 0.08 * h(5 + j)), Quat::from_rotation_z(a), 5, |_| 1.0) }
            }
            let o = on(-34.0, 54.0);
            for i in 0..5 { let c = o + Vec3::new(0.0, -5.0 * i as f32, 2.6 - 0.42 * i as f32); b.boxr(Surface::Timber, c, Vec3::new(1.5, 5.1, 0.14), Quat::from_rotation_x(0.084)); for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c + Vec3::new(s * 0.72, 0.0, 0.25), Vec3::new(0.12, 5.1, 0.5), Quat::from_rotation_x(0.084)); b.boxr(Surface::Timber, Vec3::new(c.x + s * 0.66, c.y, (c.z + o.z) / 2.0 - 0.4), Vec3::new(0.18, 0.18, c.z - o.z + 0.8), Quat::IDENTITY) } small.boxr(Surface::Glass, c + Vec3::Z * 0.2, Vec3::new(1.3, 5.1, 0.05), Quat::from_rotation_x(0.084)) }
        }
        K::Spikes => {
            // a ring of the oldest, as high as masts: rooms on platforms round their trunks, bridges from one to the next
            keep.push((GLADE, 35.0));
            let n = 8;
            let deck = |i: usize| 7.4 + 1.1 * (i % 3) as f32;
            let place = |i: usize| { let a = -FRAC_PI_2 + (i as f32 + 0.5) / n as f32 * TAU; land.on(GLADE + Vec2::from_angle(a) * 25.0) };
            for i in 0..n {
                let o = place(i);
                let s = 9.2 + 1.6 * hash(i as i32, 1, 5442);
                p.prop("cactus", o, i as f32 * 1.1, s, [1.0; 3]);
                let d = (GLADE - o.truncate()).normalize();
                let (t, yaw) = (o + Vec3::Z * deck(i), d.y.atan2(d.x) + FRAC_PI_2);
                // (round the side away from its arms)
                b.cyl(Surface::Timber, t, 3.7, 0.28, 18, true);
                for j in 0..8 { let a = j as f32 / 8.0 * TAU; let e = Vec3::new(a.cos(), a.sin(), 0.0); tube(b.mesh(Surface::Timber), &[t + e * 3.3, t + e * 1.5 - Vec3::Z * 2.6], |_| 0.12, 5); b.boxr(Surface::Timber, t + e * 3.5 + Vec3::Z * 0.7, Vec3::new(0.12, 0.12, 1.2), Quat::IDENTITY) }
                let q = Quat::from_rotation_z(yaw);
                lathe(b.mesh(Surface::Plaster), Mat4::from_translation(t), &[(2.5, 0.1), (2.55, 2.4)], 16, false);
                lathe(b.mesh(Surface::Thatch), Mat4::from_translation(t), &[(3.5, 2.1), (3.5, 2.3), (1.6, 3.8), (1.5, 3.9)], 16, true);
                b.boxr(Surface::Door, t + q * Vec3::new(0.0, -2.5, 1.1), Vec3::new(1.0, 0.2, 2.0), q);
                for s in [-1.0f32, 1.0] { b.boxr(Surface::LitGlass, t + q * Quat::from_rotation_z(s * 0.8) * Vec3::new(0.0, -2.5, 1.4), Vec3::new(0.6, 0.2, 0.7), q * Quat::from_rotation_z(s * 0.8)) }
                // a ladder down
                let l = d.extend(0.0) * 3.9;
                for s in [-0.3f32, 0.3] { b.boxr(Surface::Timber, o + l + q * Vec3::X * s + Vec3::Z * deck(i) * 0.5, Vec3::new(0.09, 0.09, deck(i) + 0.8), Quat::IDENTITY) }
                for j in 0..(deck(i) / 0.42) as i32 { small.boxr(Surface::Timber, o + l + Vec3::Z * (0.3 + 0.42 * j as f32), Vec3::new(0.62, 0.07, 0.07), q) }
                if i + 1 < n {
                    let (o2, t2) = (place(i + 1), place(i + 1) + Vec3::Z * deck(i + 1));
                    let e = (o2 - o).with_z(0.0).normalize();
                    rope_bridge(p, t + e * 3.7 + Vec3::Z * 0.15, t2 - e * 3.7 + Vec3::Z * 0.15, 0.30);
                }
            }
            crate::camps::fire(b, small, on(GLADE.x, GLADE.y + 2.0), true, 5);
            for i in 0..7 { let a = i as f32 / 7.0 * TAU + 0.5; let q = GLADE + Vec2::new(a.cos() * 6.0, 2.0 + a.sin() * 6.0); if land.road(q).0 > 2.0 { seat(b, land.on(q), a + FRAC_PI_2) } }
            // and the wood round about
            let mut m = 0;
            for i in 0..3000 {
                if m >= if crate::low() { 74 } else { 130 } { break }
                let h = |s: i32| hash(i, s, 5443);
                let q = Vec2::new((h(1) - 0.5) * 400.0, -120.0 + 370.0 * h(2));
                let s = 3.0 + 6.5 * h(3).powi(2);
                if !clear(q, s * 0.24, keep) { continue }
                keep.push((q, s * 0.24));
                m += 1;
                p.prop(if h(4) < 0.72 { "cactus" } else { "barrel" }, land.on(q) - Vec3::Z * 0.1, h(5) * TAU, if h(4) < 0.72 { s } else { 1.6 + s * 0.3 }, [1.0; 3]);
            }
        }
        K::Night => {
            // a mirror of black glass, blades of it standing all round, and a temple looking at itself
            keep.push((MIRROR, 50.0));
            let c = on(MIRROR.x, MIRROR.y);
            lathe(b.mesh(Surface::Glass), Mat4::from_translation(c), &[(27.5, -0.3), (27.0, 0.07), (0.001, 0.08)], 64, false);
            lathe(small.mesh(Surface::Frame), Mat4::from_translation(c), &[(28.6, -0.2), (28.5, 0.16), (27.4, 0.16), (27.3, 0.05)], 64, false);
            for i in 0..30 {
                let a = i as f32 / 30.0 * TAU + 0.05;
                let r = 35.0 + 7.0 * hash(i, 1, 5452);
                let q = MIRROR + Vec2::from_angle(a) * r;
                if land.road(q).0 < 6.0 || (a - FRAC_PI_2).abs() < 0.50 { continue }
                let s = 2.2 + 5.2 * hash(i, 2, 5452).powi(2);
                p.prop("shard", land.on(q) - Vec3::Z * 0.3 * s, a * 3.0, s, [1.0; 3]);
            }
            let t = on(MIRROR.x, MIRROR.y + 41.0);
            let base = t.z.min(c.z + 4.0);
            let v = |x: f32, y: f32, z: f32| Vec3::new(t.x + x, t.y + y, base + z);
            for i in 0..4 { let s = 15.0 - 2.4 * i as f32; b.boxa(Surface::PaleStone, v(-s, -s * 0.72, if i == 0 { -7.0 } else { 1.1 * i as f32 - 0.4 }), v(s, s * 0.72 + 2.0, 1.1 * (i + 1) as f32)) }
            for i in 0..6 { p.prop("column", v(-6.0 + 2.4 * i as f32, -4.6, 4.4), 0.0, 2.9, st) }
            b.boxa(Surface::PaleStone, v(-5.6, -2.4, 4.4), v(5.6, 6.0, 10.0));
            b.boxa(Surface::Stone, v(-7.4, -5.6, 10.0), v(7.4, 7.0, 11.2));
            p.prop("portal", v(0.0, -2.5, 4.4), 0.0, 2.1, st);
            p.prop("dome", v(0.0, 0.8, 11.6), 0.0, 4.6, [0.20, 0.06, 0.42]);
            for s in [-1.0f32, 1.0] { p.prop("obelisk", v(s * 12.5, -12.6, 0.0) - Vec3::Z * 1.0, 0.0, 5.4, st); p.prop("lion", v(s * 7.4, -12.2, -0.6), 0.0, 3.2, st); crate::doom::royal(small, v(s * 3.9, -2.5, 9.2), 1.5, 4.0); glow(small, v(s * 8.6, -9.4, 2.6), Vec3::splat(0.5)) }
            for i in 0..10 { let y = -96.0 + 14.0 * i as f32; for s in [-1.0f32, 1.0] { let q = Vec2::new(s * 6.4 + land.isle.roads[0].iter().min_by(|a, b| (a.y - y).abs().total_cmp(&(b.y - y).abs())).map_or(0.0, |r| r.x), y); if clear(q, 0.4, keep) { p.prop("shard", land.on(q) - Vec3::Z * 0.2, y * s, 1.3, [1.0; 3]) } } }
        }
        K::Split => {
            keep.push((BASIN, 40.0));
            // houses hung on the gorge's walls, one over another, and bridges over
            let road = land.isle.roads[0];
            let mut hung: Vec<(Vec3, Vec3)> = vec![];
            let (mut run, mut n) = (0.0f32, 0i32);
            for w in road.windows(2).skip(3) {
                let (a, c) = (w[0].truncate(), w[1].truncate());
                let (long, d) = (a.distance(c), (c - a).normalize());
                while run < long {
                    let q = a + d * run;
                    let z = land.at(q);
                    let mut pair: [Option<Vec3>; 2] = [None, None];
                    for (e, s) in [-1.0f32, 1.0].into_iter().enumerate() {
                        let out = Vec2::new(d.y, -d.x) * s;
                        for (row, up) in [(0, 9.5f32), (1, 19.5)] {
                            if (n + row + e as i32) % 3 == 2 { continue }
                            let Some(r) = (0..70).map(|i| 6.0 + i as f32 * 0.5).find(|r| land.at(q + out * *r) > z + up + 1.5) else { continue };
                            if r > 32.0 { continue }
                            let o = (q + out * (r - 1.2)).extend(z + up);
                            let t = Quat::from_rotation_z((-out.y).atan2(-out.x) + FRAC_PI_2);
                            let (wd, dp, h) = (4.4 + 1.6 * hash(n, row + 3, 5462), 4.0, 3.6);
                            let v = |x: f32, y: f32, z: f32| o + t * Vec3::new(x, y, z);
                            b.boxr(Surface::Plaster, v(0.0, 0.0, h / 2.0), Vec3::new(wd, dp, h), t);
                            b.boxr(Surface::Timber, v(0.0, -0.9, -0.16), Vec3::new(wd + 1.2, dp + 1.8, 0.3), t);
                            lathe(b.mesh(Surface::Thatch), Mat4::from_rotation_translation(t, v(0.0, 0.0, h)), &[(wd * 0.72, -0.2), (wd * 0.70, 0.1), (wd * 0.30, 1.9), (0.001, 2.7)], 12, true);
                            b.boxr(Surface::Door, v(-wd * 0.18, -dp / 2.0 - 0.04, 1.1), Vec3::new(1.0, 0.16, 2.1), t);
                            b.boxr(Surface::LitGlass, v(wd * 0.25, -dp / 2.0 - 0.04, 1.8), Vec3::new(1.0, 0.14, 1.0), t);
                            b.boxr(Surface::Frame, v(wd * 0.25, -dp / 2.0 - 0.01, 1.8), Vec3::new(1.3, 0.12, 1.3), t);
                            for x in [-1.0f32, 0.0, 1.0] { tube(b.mesh(Surface::Timber), &[v(x * wd * 0.45, -dp * 0.5 - 0.7, -0.3), v(x * wd * 0.45, dp * 0.5, -3.6)], |_| 0.17, 6); b.boxr(Surface::Timber, v(x * (wd * 0.5 + 0.5), -dp * 0.5 - 1.1, 0.6), Vec3::new(0.12, 0.12, 1.2), t) }
                            small.boxr(Surface::Timber, v(0.0, -dp * 0.5 - 1.1, 1.15), Vec3::new(wd + 1.1, 0.09, 0.09), t);
                            small.boxr([red, gold, Surface::Awning][(n + row) as usize % 3], v(0.9, -dp * 0.5 - 1.18, 0.5), Vec3::new(1.3, 0.05, 1.2), t);
                            // (a perch out over the drop)
                            tube(b.mesh(Surface::Timber), &[v(-wd * 0.4, -dp * 0.5 - 1.0, 0.0), v(-wd * 0.4, -dp * 0.5 - 3.2, 0.5)], |u| 0.13 - 0.05 * u, 6);
                            if row == 0 { pair[e] = Some(v(0.0, -dp * 0.5 - 1.7, 0.05)) }
                        }
                    }
                    if let [Some(a), Some(c)] = pair { hung.push((a, c)) }
                    n += 1;
                    run += 9.5;
                }
                run -= long;
            }
            for (i, (a, c)) in hung.iter().enumerate() {
                if i % 2 == 0 && a.distance(*c) > 4.0 { rope_bridge(p, *a, *c, 0.28) } else {
                    // wind-bells on a line across
                    let line: Vec<Vec3> = (0..=8).map(|j| { let u = j as f32 / 8.0; a.lerp(*c, u) + Vec3::Z * (1.6 - 1.4 * (1.0 - (2.0 * u - 1.0).powi(2))) }).collect();
                    rope(small, &line, 0.03);
                    for q in &line[1..8] { lathe(small.mesh(gold), Mat4::from_translation(*q - Vec3::Z * 0.75), &[(0.34, 0.0), (0.26, 0.14), (0.20, 0.44), (0.08, 0.60), (0.04, 0.74)], 9, true) }
                }
            }
            // the round where it all comes back to you: a natural arch, stones to sit on, a great horn
            p.prop_as("rockarch", Mat4::from_scale_rotation_translation(Vec3::new(15.0, 15.0, 17.0), Quat::from_rotation_z(0.25), on(0.0, BASIN.y + 15.0) - Vec3::Z * 0.8), rock(k));
            for i in 0..11 { let a = -0.55 + i as f32 * 0.385; let q = BASIN + Vec2::from_angle(a) * 23.0; if land.road(q).0 > 4.0 && (q.y < BASIN.y + 4.0 || q.x.abs() > 19.0) { p.prop("stump", land.on(q) - Vec3::Z * 0.4, a * 5.0, 2.5, st) } }
            let o = on(-13.0, BASIN.y - 8.0);
            let way = Quat::from_rotation_z(-0.5);
            let line: Vec<Vec3> = (0..=10).map(|i| { let u = i as f32 / 10.0; o + way * Vec3::new(0.0, 6.5 * u - 3.0, 1.3 + 2.2 * u * u) }).collect();
            tube(b.mesh(gold), &line, |u| 0.12 + 1.05 * u.powi(3), 14);
            for (y, z) in [(-1.6f32, 1.25f32), (1.6, 2.1)] { for s in [-1.0f32, 1.0] { tube(b.mesh(Surface::Timber), &[o + way * Vec3::new(s * 0.9, y, 0.0), o + way * Vec3::new(0.0, y, z)], |_| 0.10, 6) } }
        }
        K::Noon => {
            keep.push((DIAL, 60.0));
            let c = on(DIAL.x, DIAL.y);
            let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
            // the pointer: a wedge of white stone that's a stair as well, gilt along its edges
            let (long, tall, n) = (38.0f32, 31.0f32, 96);
            for i in 0..n { let (y0, y1) = (-long / 2.0 + long * i as f32 / n as f32, -long / 2.0 + long * (i + 1) as f32 / n as f32); let top = tall * (i + 1) as f32 / n as f32; b.boxa(Surface::PaleStone, v(-2.1, y0, (top - 9.0).max(-1.0)), v(2.1, y1 + 0.02, top)) }
            // (what's under the stair: its back and its legs)
            b.boxa(Surface::PaleStone, v(-2.1, long / 2.0 - 1.6, -1.0), v(2.1, long / 2.0, tall - 1.7));
            for (y, h) in [(0.0f32, 12.0f32), (8.0, 18.0)] { b.boxa(Surface::PaleStone, v(-2.1, y - 1.4, -1.0), v(2.1, y + 1.4, h)) }
            let t = Quat::from_rotation_x(tall.atan2(long));
            for s in [-1.0f32, 1.0] { b.boxr(Surface::Stone, v(s * 2.4, 0.0, tall / 2.0 - 0.9), Vec3::new(0.7, (long * long + tall * tall).sqrt() + 0.6, 2.6), t); small.boxr(gold, v(s * 2.4, 0.0, tall / 2.0) + t * Vec3::Z * 0.44, Vec3::new(0.76, (long * long + tall * tall).sqrt() + 0.6, 0.14), t) }
            b.boxa(Surface::PaleStone, v(-3.0, long / 2.0 - 0.1, tall - 1.2), v(3.0, long / 2.0 + 5.0, tall));
            for (x, y) in [(-2.8f32, long / 2.0 + 2.4), (2.8, long / 2.0 + 2.4)] { b.boxr(Surface::Stone, v(x, y, tall + 0.55), Vec3::new(0.4, 5.0, 1.1), Quat::IDENTITY) }
            b.boxr(Surface::Stone, v(0.0, long / 2.0 + 4.8, tall + 0.55), Vec3::new(6.0, 0.4, 1.1), Quat::IDENTITY);
            b.boxa(Surface::PaleStone, v(-2.6, long / 2.0 + 2.0, -1.0), v(2.6, long / 2.0 + 4.6, tall - 1.0));
            // a stone for every hour of the day, the noon one the tallest
            for i in 0..13 {
                let a = PI * i as f32 / 12.0;
                let r = 49.0;
                p.prop("obelisk", v(a.cos() * r, a.sin() * r, -0.2), a, 4.0 + 2.4 * (i == 6) as i32 as f32, st);
                for j in 0..=(i % 4) { small.boxr(gold, v(a.cos() * (r - 4.0) + (j as f32 - 1.5) * 0.7 * -a.sin(), a.sin() * (r - 4.0) + (j as f32 - 1.5) * 0.7 * a.cos(), 0.08), Vec3::new(1.8, 0.34, 0.10), Quat::from_rotation_z(a)) }
            }
            for s in [-1.0f32, 1.0] { p.prop("orrery", v(s * 21.0, -33.0, 0.0), s, 3.9, st); p.prop("lion", v(s * 7.5, -47.0, 0.0), 0.0, 3.0, st); for i in 0..3 { seat(b, v(s * (30.0 + 5.0 * i as f32), -22.0 + 8.0 * i as f32, 0.0), s * 1.2) } }
            // the watch-house: a round white room, its dome open down one side, a great brass glass looking out of it
            let o = on(WATCH.x, WATCH.y);
            keep.push((WATCH, 22.0));
            lathe(b.mesh(Surface::Plaster), Mat4::from_translation(o), &[(10.6, -2.0), (10.6, 0.8), (10.0, 0.9), (10.0, 8.2)], 36, false);
            lathe(b.mesh(Surface::Stone), Mat4::from_translation(o), &[(10.1, 7.8), (10.8, 8.2), (10.8, 8.9), (9.6, 8.9)], 36, false);
            let rows = 11;
            crate::far::sheet(b.mesh(Surface::Slate), 40, rows, true, |i, j| { let a = FRAC_PI_2 + 2.2 + 0.30 + (TAU - 0.60) * i as f32 / 39.0; let e = j as f32 / (rows - 1) as f32 * (FRAC_PI_2 - 0.10); o + Vec3::new(a.cos() * e.cos() * 9.7, a.sin() * e.cos() * 9.7, 8.9 + 9.7 * e.sin()) });
            for i in 0..12 { let a = i as f32 / 12.0 * TAU + 0.26; let q = Quat::from_rotation_z(a + FRAC_PI_2); let e = Vec3::new(a.cos(), a.sin(), 0.0); if (a + FRAC_PI_2).sin().abs() < 0.3 && a > PI { continue } b.boxr(Surface::Frame, o + e * 10.0 + Vec3::Z * 4.4, Vec3::new(1.8, 0.24, 3.8), q); b.boxr(Surface::LitGlass, o + e * 10.06 + Vec3::Z * 4.4, Vec3::new(1.3, 0.24, 3.3), q) }
            let look = { let a = FRAC_PI_2 + 2.2; Vec3::new(a.cos() * 0.74, a.sin() * 0.74, 0.67) };
            tube(b.mesh(gold), &[o + Vec3::Z * 9.0 - look * 2.0, o + Vec3::Z * 9.0 + look * 7.0, o + Vec3::Z * 9.0 + look * 7.05, o + Vec3::Z * 9.0 + look * 14.5], |u| if u < 0.5 { 0.75 } else { 1.05 }, 18);
            p.prop("portal", o + Vec3::new(-7.3, -7.3, 0.0), -FRAC_PI_2 / 2.0, 2.3, st);
        }
        _ => {
            // the vats, set as close as cells in a comb, every colour there is
            keep.push((COURT, 44.0));
            for j in -5i32..=5 { for i in -6i32..=6 {
                let q = COURT + Vec2::new((i as f32 + 0.5 * (j.rem_euclid(2)) as f32) * 5.3, j as f32 * 4.6 + 4.0);
                if q.distance(COURT + Vec2::Y * 3.0) > 27.5 || land.road(q).0 < 4.4 { continue }
                let n = (noise(q / 11.0, 5483) * 7.99 + 0.35 * hash(i, j, 5484)) as usize % 8;
                p.prop("vat", land.on(q), hash(i, j, 5485) * TAU, 2.15, HUES[n]);
            } }
            // racks of it drying, both sides of the way and all about the court
            for (row, x) in [(0, -9.5f32), (1, 9.5), (2, -17.0), (3, 17.0)] { for i in 0..8 {
                let y = -98.0 + 15.0 * i as f32 + 5.0 * (row / 2) as f32;
                let near = land.isle.roads[0].windows(2).find(|w| (w[0].y..=w[1].y).contains(&y)).map_or(0.0, |w| w[0].x + (w[1].x - w[0].x) * (y - w[0].y) / (w[1].y - w[0].y));
                let q = Vec2::new(near + x, y);
                if !clear(q, 3.4, keep) { continue }
                keep.push((q, 3.6));
                p.prop("drying", land.on(q), FRAC_PI_2 + 0.16 * (i as f32 + x).sin(), 2.1, HUES[(i * 3 + row) % 8]);
            } }
            for i in 0..13 { let a = -0.9 + i as f32 * 0.38; let q = COURT + Vec2::from_angle(a) * 36.5; if land.road(q).0 > 6.0 { p.prop("drying", land.on(q), a + FRAC_PI_2, 2.3, HUES[(i * 5 + 2) % 8]) } }
            // the dye-house at the head of it, with lengths hung down its front; poles with long cloths over the way
            let o = on(0.0, 138.0);
            keep.push((o.truncate(), 15.0));
            mud_tower(b, small, set(o, 0.0), 17.0, 11.0, 5, 77);
            for (i, x) in [-6.6f32, -4.0, -1.6, 1.6, 4.0, 6.6].into_iter().enumerate() {
                let h = HUES[(i * 3 + 1) % 8];
                // (each half as wide as it's high: the same rack, stood on the sill of the third floor)
                p.prop_as("drying", Mat4::from_scale_rotation_translation(Vec3::new(0.72, 0.9, 3.0), Quat::IDENTITY, o + Vec3::new(x, -6.1, 3.2)), h);
            }
            for y in [-70.0f32, -40.0, -10.0] { let g = [-7.0f32, 7.0].map(|x| pole(b, on(x, y), 8.4)); let m = 11; for i in 0..m { let u = (i as f32 + 0.5) / m as f32; let c = g[0].lerp(g[1], u) - Vec3::Z * (0.7 + 1.2 * (1.0 - (2.0 * u - 1.0).powi(2))); small.boxr([red, gold, Surface::Shutter, Surface::Awning, Surface::Leaf][(i + y.abs() as usize) % 5], c, Vec3::new(1.15, 0.05, 1.5), Quat::IDENTITY) } }
            for (i, (x, y)) in [(-30.0f32, 118.0f32), (31.0, 116.0)].into_iter().enumerate() { let q = Vec2::new(x, y); keep.push((q, 8.0)); mud_tower(b, small, set(land.on(q), facing(q, COURT)), 9.0, 8.0, 3 + i as i32, i as i32 + 60) }
        }
    }
}
