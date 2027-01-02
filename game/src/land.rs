//! The ground of each isle: its heights, what it looks like, and the Great Wall's cliffs. Where they are and their shapes are in isles.rs.
//! Metres. +x is east, +y is north, z is up, and the sea is at z = 0.

use crate::isles::{wall_height, wall_line, Isle, Kind, ISLES};
use glam::{Vec2, Vec3};
use hearth_render::{MeshData, Vertex};


pub const VILLAGE: Vec2 = Vec2::new(0.0, -92.0);
pub const FORT: Vec2 = Vec2::new(-84.0, -8.0);
pub const PASS: Vec2 = Vec2::new(0.0, 62.0);

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn hash(x: i32, y: i32, k: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ k.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFF_FFFF) as f32 / 0xFF_FFFF as f32
}

/// Soft random bumps, 0 to 1.
pub fn noise(p: Vec2, k: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    mix(mix(hash(x, y, k), hash(x + 1, y, k), u.x), mix(hash(x, y + 1, k), hash(x + 1, y + 1, k), u.x), u.y)
}

pub fn fbm(p: Vec2, k: u32) -> f32 {
    noise(p, k) * 0.53 + noise(p * 2.03, k + 1) * 0.27 + noise(p * 4.1, k + 2) * 0.13 + noise(p * 8.3, k + 3) * 0.07
}

/// An isle's ground, measured from the isle's own middle.
#[derive(Clone)]
pub struct Land {
    pub isle: &'static Isle,
    pub heights: Vec<f32>,
}

impl Land {
    /// The ground of isle `n` (0 is Driftwood).
    pub fn new(n: usize) -> Land {
        let isle = &ISLES[n];
        let mut land = Land { isle, heights: Vec::with_capacity(isle.grid() * isle.grid()) };
        let (n, span, mid) = (isle.grid(), isle.span(), isle.mid());
        for y in 0..n {
            for x in 0..n {
                let p = Vec2::new(x as f32, y as f32) / (n - 1) as f32 * span - span / 2.0 + mid;
                land.heights.push(isle.height(p));
            }
        }
        land
    }

    pub fn inland(&self, p: Vec2) -> f32 {
        self.isle.inland(p)
    }
    pub fn road(&self, p: Vec2) -> (f32, f32) {
        self.isle.road(p)
    }
    pub fn plot(&self, p: Vec2) -> f32 {
        self.isle.plot(p)
    }

    /// The height of the ground as it's really drawn and walked on.
    pub fn at(&self, p: Vec2) -> f32 {
        let (size, n) = (self.isle.span(), self.isle.grid());
        let g = ((p - self.isle.mid() + size / 2.0) / size * (n - 1) as f32).clamp(Vec2::ZERO, Vec2::splat(n as f32 - 1.001));
        let (x, y) = (g.x as usize, g.y as usize);
        let (u, v) = (g.x.fract(), g.y.fract());
        let h = |x: usize, y: usize| self.heights[y * n + x];
        mix(mix(h(x, y), h(x + 1, y), u), mix(h(x, y + 1), h(x + 1, y + 1), u), v)
    }

    pub fn slope(&self, p: Vec2) -> Vec2 {
        let e = 0.9;
        Vec2::new(self.at(p + Vec2::X * e) - self.at(p - Vec2::X * e), self.at(p + Vec2::Y * e) - self.at(p - Vec2::Y * e)) / (2.0 * e)
    }

    pub fn on(&self, p: Vec2) -> Vec3 {
        p.extend(self.at(p))
    }

    /// The ground to draw, `points` each way, and apart from it the Great Wall's cliffs (their picture is laid on up and along
    /// them). `bare`: the flat sea floor far out is left off (nobody sees it).
    pub fn mesh(&self, points: usize, bare: bool) -> (MeshData, MeshData) {
        let (size, mid) = (self.isle.span(), self.isle.mid());
        let mut m = MeshData::default();
        for y in 0..points {
            for x in 0..points {
                let uv = Vec2::new(x as f32, y as f32) / (points - 1) as f32;
                let p = uv * size - size / 2.0 + mid;
                let s = self.slope(p);
                m.vertices.push(Vertex { pos: p.extend(self.at(p)).into(), normal: Vec3::new(-s.x, -s.y, 1.0).normalize().into(), uv: uv.into() });
            }
        }
        let floor = if self.isle.kind == Kind::Driftwood { -7.5 } else { -20.0 };
        let mut cliffs = MeshData::default();
        for y in 0..points as u32 - 1 {
            for x in 0..points as u32 - 1 {
                let i = y * points as u32 + x;
                let r = points as u32;
                let four = [i, i + 1, i + r, i + r + 1].map(|k| m.vertices[k as usize].pos[2]);
                if bare && four.iter().all(|z| *z < floor) {
                    continue;
                }
                let q = [i, i + 1, i + r + 1, i, i + r + 1, i + r];
                let drop = four.iter().fold(f32::MIN, |a, b| a.max(*b)) - four.iter().fold(f32::MAX, |a, b| a.min(*b));
                if matches!(self.isle.kind, Kind::Concord | Kind::Peaks | Kind::Kites | Kind::Thunder | Kind::Spires | Kind::Loft) && drop > size / points as f32 * 1.2 && (self.isle.wild().is_none() || self.isle.core(Vec3::from(m.vertices[i as usize].pos).truncate()) > -25.0) { cliffs.indices.extend(q) } else { m.indices.extend(q) }
            }
        }
        if !cliffs.indices.is_empty() {
            let at = self.isle.at();
            cliffs.vertices = m.vertices.iter().map(|v| Vertex { uv: if self.isle.kind != Kind::Concord { crate::sky::cliff_uv(v.pos.into(), self.isle.kind) } else { cliff_uv(Vec3::from(v.pos) + at.extend(0.0)) }, ..*v }).collect();
        }
        (m, cliffs)
    }

    /// The ground's picture, `n` pixels square: sand, grass, trodden roads and rock, in the isle's own colours.
    pub fn picture(&self, n: usize) -> Vec<u8> {
        let mut out = vec![0u8; n * n * 4];
        let threads = std::thread::available_parallelism().map_or(2, |c| c.get()).min(8);
        let rows = n.div_ceil(threads);
        std::thread::scope(|s| {
            for (k, part) in out.chunks_mut(rows * n * 4).enumerate() {
                s.spawn(move || {
                    for (i, px) in part.chunks_exact_mut(4).enumerate() {
                        let (x, y) = (i % n, i / n + k * rows);
                        let c = self.colour(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / n as f32 * self.isle.span() - self.isle.span() / 2.0 + self.isle.mid());
                        px.copy_from_slice(&[(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]);
                    }
                });
            }
        });
        out
    }

    fn colour(&self, p: Vec2) -> Vec3 {
        let kind = self.isle.kind;
        let v = Vec3::new;
        let h = self.at(p);
        let steep = self.slope(p).length();
        let (broad, fine) = (fbm(p / 9.0, 60), fbm(p * 1.6, 64));
        let grain = noise(p * 6.5, 9);
        // each: from this colour to that, patch by patch
        let (sands, greens, rocks) = match kind {
            Kind::Cinder => ([v(0.17, 0.15, 0.15), v(0.27, 0.24, 0.23)], [v(0.25, 0.29, 0.13), v(0.36, 0.36, 0.18)], [v(0.15, 0.12, 0.12), v(0.34, 0.22, 0.18)]),
            Kind::Lantern => ([v(0.93, 0.85, 0.69), v(0.98, 0.93, 0.82)], [v(0.30, 0.44, 0.17), v(0.55, 0.60, 0.28)], [v(0.62, 0.56, 0.47), v(0.80, 0.74, 0.63)]),
            Kind::Greenmantle => ([v(0.80, 0.70, 0.50), v(0.89, 0.80, 0.61)], [v(0.15, 0.31, 0.10), v(0.33, 0.47, 0.17)], [v(0.30, 0.30, 0.26), v(0.52, 0.50, 0.42)]),
            Kind::Gullrest => ([v(0.86, 0.77, 0.59), v(0.94, 0.87, 0.71)], [v(0.36, 0.46, 0.20), v(0.60, 0.62, 0.32)], [v(0.46, 0.42, 0.38), v(0.66, 0.62, 0.55)]),
            Kind::Concord => ([v(0.66, 0.60, 0.50), v(0.78, 0.71, 0.60)], [v(0.33, 0.40, 0.20), v(0.50, 0.52, 0.31)], [v(0.44, 0.38, 0.36), v(0.62, 0.55, 0.50)]),
            Kind::Halcyon => ([v(0.84, 0.75, 0.57), v(0.92, 0.85, 0.68)], [v(0.27, 0.42, 0.15), v(0.48, 0.56, 0.24)], [v(0.48, 0.43, 0.38), v(0.70, 0.65, 0.57)]),
            Kind::Downs => ([v(0.86, 0.78, 0.60), v(0.94, 0.88, 0.72)], [v(0.33, 0.48, 0.16), v(0.55, 0.62, 0.26)], [v(0.72, 0.70, 0.64), v(0.88, 0.86, 0.80)]),
            Kind::Sawtooth => ([v(0.44, 0.41, 0.38), v(0.60, 0.56, 0.51)], [v(0.28, 0.33, 0.19), v(0.42, 0.44, 0.28)], [v(0.19, 0.19, 0.21), v(0.38, 0.37, 0.38)]),
            Kind::Tangle => ([v(0.36, 0.29, 0.20), v(0.50, 0.42, 0.30)], [v(0.20, 0.29, 0.12), v(0.34, 0.41, 0.18)], [v(0.30, 0.28, 0.24), v(0.44, 0.41, 0.34)]),
            Kind::Hollow => ([v(0.90, 0.82, 0.68), v(0.97, 0.92, 0.82)], [v(0.18, 0.40, 0.22), v(0.36, 0.54, 0.28)], [v(0.34, 0.41, 0.45), v(0.56, 0.61, 0.62)]),
            Kind::Bells => ([v(0.74, 0.68, 0.56), v(0.85, 0.79, 0.67)], [v(0.26, 0.42, 0.18), v(0.46, 0.54, 0.26)], [v(0.44, 0.42, 0.40), v(0.72, 0.68, 0.62)]),
            Kind::Brine => ([v(0.86, 0.80, 0.72), v(0.96, 0.92, 0.86)], [v(0.46, 0.46, 0.26), v(0.66, 0.50, 0.36)], [v(0.70, 0.66, 0.62), v(0.88, 0.85, 0.80)]),
            Kind::Ribs => ([v(0.88, 0.70, 0.46), v(0.96, 0.82, 0.60)], [v(0.85, 0.66, 0.42), v(0.95, 0.80, 0.56)], [v(0.62, 0.44, 0.30), v(0.80, 0.62, 0.44)]),
            Kind::Cutlass => ([v(0.80, 0.62, 0.44), v(0.90, 0.74, 0.56)], [v(0.34, 0.38, 0.17), v(0.54, 0.50, 0.26)], [v(0.40, 0.20, 0.15), v(0.64, 0.38, 0.28)]),
            Kind::Shellback => ([v(0.86, 0.79, 0.62), v(0.94, 0.89, 0.75)], [v(0.22, 0.38, 0.22), v(0.40, 0.50, 0.28)], [v(0.36, 0.42, 0.34), v(0.54, 0.58, 0.46)]),
            Kind::Petal => ([v(0.88, 0.80, 0.66), v(0.95, 0.90, 0.78)], [v(0.28, 0.46, 0.18), v(0.46, 0.60, 0.26)], [v(0.52, 0.48, 0.44), v(0.72, 0.68, 0.62)]),
            Kind::Caps => ([v(0.62, 0.56, 0.52), v(0.76, 0.70, 0.64)], [v(0.13, 0.29, 0.22), v(0.28, 0.40, 0.25)], [v(0.30, 0.27, 0.33), v(0.48, 0.44, 0.50)]),
            Kind::Kites => ([v(0.86, 0.77, 0.59), v(0.94, 0.87, 0.71)], [v(0.30, 0.48, 0.18), v(0.52, 0.62, 0.28)], [v(0.46, 0.41, 0.34), v(0.72, 0.64, 0.53)]),
            Kind::Nests => ([v(0.80, 0.71, 0.52), v(0.90, 0.82, 0.64)], [v(0.17, 0.34, 0.11), v(0.34, 0.46, 0.17)], [v(0.34, 0.33, 0.27), v(0.54, 0.50, 0.40)]),
            Kind::Copper => ([v(0.86, 0.66, 0.46), v(0.94, 0.78, 0.58)], [v(0.40, 0.42, 0.20), v(0.60, 0.54, 0.30)], [v(0.66, 0.34, 0.20), v(0.86, 0.56, 0.34)]),
            Kind::Drums => ([v(0.96, 0.89, 0.76), v(1.0, 0.95, 0.86)], [v(0.30, 0.50, 0.20), v(0.52, 0.64, 0.30)], [v(0.66, 0.58, 0.52), v(0.84, 0.76, 0.68)]),
            Kind::Thistle => ([v(0.88, 0.81, 0.66), v(0.95, 0.91, 0.79)], [v(0.36, 0.54, 0.22), v(0.58, 0.68, 0.34)], [v(0.56, 0.52, 0.46), v(0.76, 0.72, 0.64)]),
            Kind::Thunder => ([v(0.24, 0.23, 0.25), v(0.38, 0.36, 0.37)], [v(0.20, 0.29, 0.21), v(0.34, 0.40, 0.29)], [v(0.13, 0.13, 0.16), v(0.29, 0.28, 0.33)]),
            Kind::Spires => ([v(0.85, 0.76, 0.6), v(0.93, 0.86, 0.72)], [v(0.28, 0.46, 0.2), v(0.5, 0.6, 0.32)], [v(0.5, 0.45, 0.4), v(0.74, 0.67, 0.58)]),
            Kind::Glass => ([v(0.93, 0.8, 0.6), v(0.98, 0.89, 0.74)], [v(0.93, 0.78, 0.56), v(0.98, 0.88, 0.7)], [v(0.84, 0.66, 0.48), v(0.94, 0.8, 0.62)]),
            Kind::Steam => ([v(0.93, 0.88, 0.78), v(0.98, 0.95, 0.88)], [v(0.34, 0.52, 0.28), v(0.56, 0.66, 0.4)], [v(0.9, 0.84, 0.74), v(0.98, 0.94, 0.86)]),
            Kind::Cane => ([v(0.84, 0.77, 0.6), v(0.92, 0.87, 0.72)], [v(0.2, 0.38, 0.16), v(0.4, 0.54, 0.26)], [v(0.38, 0.4, 0.34), v(0.58, 0.58, 0.48)]),
            Kind::Statue => ([v(0.82, 0.76, 0.62), v(0.91, 0.86, 0.74)], [v(0.3, 0.44, 0.2), v(0.5, 0.58, 0.32)], [v(0.56, 0.54, 0.48), v(0.76, 0.73, 0.65)]),
            Kind::Honey => ([v(0.92, 0.8, 0.54), v(0.97, 0.89, 0.68)], [v(0.4, 0.52, 0.16), v(0.66, 0.68, 0.28)], [v(0.72, 0.5, 0.22), v(0.9, 0.68, 0.34)]),
            Kind::Loft => ([v(0.86, 0.78, 0.6), v(0.94, 0.88, 0.72)], [v(0.34, 0.5, 0.2), v(0.58, 0.64, 0.3)], [v(0.5, 0.42, 0.34), v(0.76, 0.66, 0.52)]),
            Kind::Autumn => ([v(0.8, 0.7, 0.54), v(0.9, 0.82, 0.66)], [v(0.46, 0.4, 0.16), v(0.7, 0.52, 0.22)], [v(0.42, 0.34, 0.28), v(0.62, 0.52, 0.42)]),
            Kind::Magpie => ([v(0.78, 0.72, 0.64), v(0.88, 0.83, 0.75)], [v(0.26, 0.38, 0.24), v(0.46, 0.52, 0.34)], [v(0.28, 0.27, 0.3), v(0.5, 0.48, 0.5)]),
            Kind::Doom => ([v(0.89, 0.71, 0.46), v(0.97, 0.83, 0.60)], [v(0.87, 0.68, 0.43), v(0.96, 0.81, 0.57)], [v(0.58, 0.43, 0.30), v(0.82, 0.65, 0.47)]),
            Kind::Wrecks => ([v(0.20, 0.17, 0.13), v(0.28, 0.23, 0.17)], [v(0.18, 0.18, 0.12), v(0.26, 0.24, 0.15)], [v(0.16, 0.14, 0.11), v(0.24, 0.20, 0.15)]),
            Kind::Peaks => ([v(0.84, 0.74, 0.56), v(0.93, 0.85, 0.68)], [v(0.26, 0.44, 0.15), v(0.47, 0.58, 0.24)], [v(0.46, 0.41, 0.34), v(0.72, 0.64, 0.53)]),
            Kind::Driftwood => ([v(0.86, 0.75, 0.55), v(0.93, 0.85, 0.68)], [v(0.27, 0.40, 0.15), v(0.50, 0.56, 0.24)], [v(0.40, 0.25, 0.19), v(0.66, 0.46, 0.35)]),
            k => crate::west::grounds(k),
        };
        let sand = sands[0].lerp(sands[1], broad) * (0.90 + 0.08 * fine + 0.08 * grain);
        let grass = greens[0].lerp(greens[1], smooth(0.25, 0.8, broad * 0.6 + fine * 0.4)) * (0.74 + 0.40 * grain);
        let band = noise(Vec2::new(h * 0.9 + broad * 3.0, 0.5), 70) * 0.7 + fbm(p / 3.0, 72) * 0.3;
        let rock = rocks[0].lerp(rocks[1], band * 0.6 + fine * 0.4);
        let dirt = v(0.60, 0.46, 0.31).lerp(v(0.71, 0.58, 0.41), fine) * (0.84 + 0.26 * grain) * if kind == Kind::Night { 0.42 } else if kind == Kind::Cinder { 0.62 } else { 1.0 };
        let wobble = (fine - 0.5) * 1.6 + (broad - 0.5) * 1.4;
        // above this height it's bare rock
        let bare = match kind { Kind::Driftwood => (24.0, 34.0), Kind::Cinder => (16.0, 46.0), Kind::Sawtooth => (6.0, 16.0), Kind::Cutlass => (15.0, 27.0), _ => (5000.0, 6000.0) };
        let mut c = sand.lerp(grass, smooth(1.7, 2.7, h + wobble));
        c = c.lerp(rock, smooth(0.62, 0.95, steep + (fine - 0.5) * 0.35).max(smooth(bare.0, bare.1, h + wobble * 3.0) * if kind == Kind::Cinder { 1.0 } else { 0.8 }));
        c = c.lerp(dirt, 1.0 - smooth(1.5, 3.0, self.road(p).0 + wobble));
        match kind {
            // the village square is trodden bare
            Kind::Driftwood => c = c.lerp(dirt, 1.0 - smooth(9.0, 15.0, p.distance(VILLAGE) + wobble * 3.0)),
            Kind::Concord => {
                // inside the citadel's walls and on the quay it's all laid stone
                let inside = (p.x + 372.0).min(382.0 - p.x).min(382.0 - p.y.abs()).max((p.x + 432.0).min(-352.0 - p.x).min(30.0 - p.y.abs()));
                let quay = (-558.0 - p.x).min(p.x + 648.0).min(112.0 - p.y.abs());
                let i = (p / 4.0).floor();
                let slab = 0.86 + 0.16 * hash(i.x as i32, i.y as i32, 81);
                let edge = (p / 4.0 - i - 0.5).abs().max_element();
                let laid = v(0.72, 0.69, 0.63) * slab * (1.0 - 0.28 * smooth(0.43, 0.49, edge)) * (0.92 + 0.12 * fine);
                c = c.lerp(laid, smooth(0.0, 2.0, inside.max(quay)));
            }
            Kind::Halcyon => {
                // the town, the docks and the hilltop are cobbled
                let i = (p / 1.6).floor();
                let laid = v(0.60, 0.57, 0.52) * (0.80 + 0.26 * hash(i.x as i32, i.y as i32, 82)) * (0.90 + 0.16 * fine);
                let town = (77.0 - p.distance(self.isle.plots[0].0)).max(46.0 - p.distance(self.isle.plots[1].0)).max((92.0 - p.x.abs()).min(-214.0 - p.y).min(h * 12.0 - 14.0)).max(15.0 - p.distance(self.isle.plots[2].0));
                c = c.lerp(laid, smooth(-0.5, 2.0, town));
            }
            Kind::Downs => {
                // ploughed strips and standing barley, each field its own way, hedges between
                let (g, turn) = (Vec2::new(p.x * 0.96 + p.y * 0.28, p.y * 0.96 - p.x * 0.28), 0);
                let i = (g / Vec2::new(58.0, 44.0)).floor();
                let f = g / Vec2::new(58.0, 44.0) - i;
                let which = hash(i.x as i32, i.y as i32, 83 + turn);
                if (5.0..40.0).contains(&h) && steep < 0.42 && which > 0.36 && self.plot(p) > 3.0 && self.road(p).0 > 5.0 {
                    let row = ((if which > 0.7 { g.x } else { g.y }) * 2.6).sin() * 0.5 + 0.5;
                    let crop = if which > 0.74 { v(0.80, 0.64, 0.28).lerp(v(0.90, 0.76, 0.40), row) } else if which > 0.54 { v(0.40, 0.29, 0.18).lerp(v(0.54, 0.41, 0.27), row) } else { v(0.30, 0.46, 0.14).lerp(v(0.46, 0.42, 0.26), row * 0.7) };
                    let edge = (f - 0.5).abs().max_element();
                    c = c.lerp(crop * (0.88 + 0.2 * grain), smooth(0.48, 0.455, edge));
                }
                c = c.lerp(dirt, 1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0));
            }
            Kind::Bells => {
                // paved on the tops
                let i = (p / 1.9).floor();
                let laid = v(0.62, 0.59, 0.54) * (0.82 + 0.24 * hash(i.x as i32, i.y as i32, 84)) * (0.90 + 0.16 * fine);
                let on = [30.0f32, 17.0, 15.0].iter().zip(crate::far::SPIRES).map(|(r, s)| r - p.distance(s.0)).fold(f32::MIN, f32::max);
                c = c.lerp(laid, smooth(-1.0, 2.5, on + wobble * 2.0)).lerp(dirt, 1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0));
            }
            Kind::Copper => {
                // cut rock: raw orange, with bands gone green
                let r = p.distance(Vec2::new(0.0, 52.0));
                let cut = smooth(126.0, 112.0, r) * smooth(5.0, 9.0, self.inland(p) * 0.2);
                let band = noise(Vec2::new(h * 0.62 + broad * 1.6, r * 0.02), 2140);
                let bed = v(0.80, 0.45, 0.25).lerp(v(0.93, 0.66, 0.42), fine).lerp(v(0.35, 0.62, 0.52), smooth(0.60, 0.74, band) * 0.85).lerp(v(0.52, 0.25, 0.18), smooth(0.34, 0.22, band) * 0.7);
                c = c.lerp(bed * (0.84 + 0.24 * grain), cut).lerp(dirt, (1.0 - smooth(1.5, 3.0, self.road(p).0 + wobble)) * 0.8);
                c = c.lerp(v(0.30, 0.66, 0.58), smooth(0.6, -0.8, h) * smooth(60.0, 50.0, r)).lerp(dirt, 1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0));
            }
            Kind::Glass => {
                // ripples in the sand, and slag trodden in round the kiln
                let g = p.x * 0.8 + p.y * 0.6 + 14.0 * fbm(p / 60.0, 2721);
                c *= 0.93 + 0.10 * (g * 4.2 + fine * 2.0).sin();
                c = c.lerp(v(0.50, 0.42, 0.38), smooth(21.0, 12.0, p.distance(Vec2::new(0.0, 52.0)) + wobble * 3.0) * 0.7).lerp(dirt * 1.05, (1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0)) * 0.7);
            }
            Kind::Steam => {
                // white stone, stained: gold and rust where the water's run
                let r = p.distance(Vec2::new(0.0, 66.0));
                let on = smooth(158.0, 128.0, r + wobble * 8.0);
                let run = noise(Vec2::new(h * 0.55, broad * 6.0), 2736);
                let white = v(0.93, 0.90, 0.83).lerp(v(0.99, 0.97, 0.93), fine).lerp(v(0.90, 0.72, 0.44), smooth(0.62, 0.84, run) * 0.55).lerp(v(0.55, 0.78, 0.74), smooth(0.30, 0.16, run) * 0.3).lerp(v(0.80, 0.50, 0.32), smooth(0.5, 1.1, steep) * 0.35);
                c = c.lerp(white * (0.90 + 0.13 * grain), on).lerp(dirt * 1.12, (1.0 - smooth(1.5, 3.0, self.road(p).0 + wobble)) * 0.55);
                c = c.lerp(dirt * 1.05, 1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0));
            }
            Kind::Cane | Kind::Statue | Kind::Honey | Kind::Autumn | Kind::Magpie => {
                let wear = |c: Vec3, q: Vec2, r: f32, k: f32| c.lerp(dirt * k, 1.0 - smooth(r, r + 6.0, p.distance(q) + wobble * 3.0));
                c = wear(c, self.isle.plots[0].0, 9.0, 1.0);
                match kind {
                    Kind::Cane => c = c.lerp(v(0.16, 0.24, 0.16), smooth(1.4, 0.0, h) * smooth(60.0, 50.0, p.distance(Vec2::new(0.0, 46.0)))),
                    Kind::Honey => c = wear(c, Vec2::new(0.0, 66.0), 20.0, 1.1),
                    Kind::Magpie => c = wear(c, Vec2::new(0.0, 36.0), 34.0, 0.9),
                    // (fallen leaves under everything)
                    Kind::Autumn => c = c.lerp(v(0.72, 0.30, 0.10).lerp(v(0.86, 0.56, 0.16), grain), smooth(0.44, 0.62, fbm(p / 15.0, 2776)) * smooth(2.2, 3.4, h) * 0.75),
                    _ => {}
                }
            }
            Kind::Kites | Kind::Thunder | Kind::Spires | Kind::Loft => {
                for q in crate::sky::peaks_of(kind) { let r = p.distance(q.at); if r < q.top { c = c.lerp(dirt * if kind == Kind::Thunder { 0.62 } else { 1.05 }, smooth(q.top - 13.0, q.top - 19.0, r + wobble * 3.0)) } }
                c = c.lerp(dirt * if kind == Kind::Thunder { 0.62 } else { 1.0 }, 1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0));
            }
            Kind::Peaks => {
                // trodden earth in each village, paving in the castle's court, grass round the edges
                for (k, q) in crate::sky::PEAKS.iter().enumerate() {
                    let r = p.distance(q.at);
                    if r > q.top { continue }
                    if k == crate::sky::CROWN {
                        // (laid in rings about the fountain)
                        let o = p - Vec2::new(0.0, -17.0);
                        let ring = (o.length() / 1.9).floor();
                        let across = ((o.y.atan2(o.x) / std::f32::consts::TAU + 0.5) * (ring * 3.0 + 6.0).floor() + 0.5 * (ring % 2.0)).fract();
                        let which = ((o.y.atan2(o.x) / std::f32::consts::TAU + 0.5) * (ring * 3.0 + 6.0).floor() + 0.5 * (ring % 2.0)).floor();
                        let joint = smooth(0.44, 0.49, (o.length() / 1.9 - ring - 0.5).abs()).max(smooth(0.46, 0.495, (across - 0.5).abs()));
                        let band = if ring as i32 % 5 == 0 { v(0.50, 0.55, 0.52) } else { v(0.72, 0.65, 0.52) };
                        let laid = band * (0.80 + 0.28 * hash(ring as i32, which as i32, 85)) * (0.92 + 0.12 * fine) * (1.0 - 0.42 * joint);
                        c = c.lerp(laid, smooth(q.top - 6.0, q.top - 7.5, r));
                    } else {
                        c = c.lerp(dirt * 1.08, smooth(q.top - 17.0, q.top - 23.0, r + wobble * 3.0)).lerp(dirt, smooth(3.4, 2.2, (p.x - q.at.x).abs() + wobble * 0.4) * smooth(q.at.y, q.at.y - 4.0, p.y) * smooth(q.top - 3.0, q.top - 5.0, r));
                    }
                }
                for k in 0..crate::sky::PEAKS.len() { let s = crate::sky::shelf(k); c = c.lerp(dirt, smooth(s.1 + 1.0, s.1 - 3.0, p.distance(s.0) + wobble * 2.0) * 0.8) }
            }
            Kind::Brine => {
                // clay between the pans, white with old salt
                let near = 1.0 - smooth(0.0, 16.0, (p.x.abs() - 156.0).max((p.y - 6.0).abs() - 74.0));
                let clay = v(0.70, 0.60, 0.50).lerp(v(0.97, 0.95, 0.92), smooth(0.35, 0.65, fine * 0.6 + broad * 0.5));
                let yard = smooth(-84.0, -90.0, p.y) * smooth(-120.0, -112.0, p.y) * smooth(136.0, 120.0, p.x.abs());
                c = c.lerp(clay * (0.88 + 0.16 * grain), near.max(yard) * smooth(1.6, 2.4, h)).lerp(dirt, 1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0));
            }
            Kind::Ribs => {
                // the wind's ripples over the dunes, and scrub in the hollows
                let ripple = ((p.x * 0.35 + p.y) * 2.4 + fbm(p / 5.0, 86) * 9.0).sin() * 0.5 + 0.5;
                c *= 0.92 + 0.10 * ripple;
                c = c.lerp(v(0.52, 0.50, 0.28) * (0.8 + 0.3 * grain), smooth(0.62, 0.72, fbm(p / 15.0, 87)) * 0.6 * smooth(2.4, 3.4, h));
            }
            Kind::Frost => c = crate::frost::colour(p, crate::north::colour(Kind::Frost, p, h, steep, c, broad, fine, grain), fine, grain).lerp(Vec3::new(0.66, 0.64, 0.63), (1.0 - smooth(1.4, 3.2, self.road(p).0 + wobble)) * 0.6),
            k if crate::north::mine(k) => c = crate::north::colour(k, p, h, steep, c, broad, fine, grain).lerp(Vec3::new(0.68, 0.66, 0.65), (1.0 - smooth(1.4, 3.2, self.road(p).0 + wobble)) * 0.62),
            k if crate::west::ours(k) => c = crate::west::colour(k, p, h, steep, c, broad, fine, grain).lerp(dirt * 1.16, ((1.0 - smooth(1.5, 3.0, self.road(p).0 + wobble)) * if k == Kind::Kings || k == Kind::Azure { 0.2 } else if k == Kind::Night || k == Kind::Salt { 0.3 } else { 0.7 }).max((1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0)) * if k == Kind::Azure || k == Kind::Mesa || k == Kind::Noon || k == Kind::Salt || k == Kind::Night { 0.0 } else { 0.6 })),
            Kind::Doom => {
                c = crate::doom::colour(p, h, steep, c, broad, fine, grain).lerp(dirt * 1.16, (1.0 - smooth(1.5, 3.0, self.road(p).0 + wobble)) * smooth(28.0, 34.0, p.distance(crate::doom::HARBOR)) * 0.75);
            }
            Kind::Shellback => {
                // the plates: tortoiseshell, each its own, rings of growth round it, moss in the grooves
                let t = crate::more::dome(p);
                let (e, n) = crate::more::scute(p);
                let k = hash(n, 3, 88);
                let ring = ((e + broad * 3.0) * 1.15).sin() * 0.5 + 0.5;
                let horn = v(0.42, 0.31, 0.18).lerp(v(0.74, 0.58, 0.32), smooth(3.0, 21.0, e) * 0.75 + 0.25 * k) * (0.80 + 0.20 * ring) * (0.86 + 0.2 * grain);
                let moss = v(0.17, 0.30, 0.13).lerp(v(0.33, 0.43, 0.20), fine);
                let plate = horn.lerp(moss, smooth(2.6, 0.6, e).max(smooth(0.60, 0.76, fbm(p / 24.0, 89)) * 0.75));
                let paved = c;
                c = c.lerp(plate, smooth(0.0, 0.03, t)).lerp(paved, 1.0 - smooth(1.5, 3.0, self.road(p).0 + wobble)).lerp(dirt, 1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0));
            }
            Kind::Petal => {
                // fallen petals, drifts of them
                let drift = smooth(0.52, 0.74, fbm(p / 11.0, 90)) * smooth(0.45, 0.8, fbm(p * 2.2, 91) * 0.6 + grain * 0.5) * smooth(3.0, 5.0, h);
                c = c.lerp(v(0.93, 0.66, 0.72), drift * 0.72 * smooth(0.6, 0.35, steep));
                c = c.lerp(dirt, 1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0));
            }
            _ => c = c.lerp(dirt, (1.0 - smooth(9.0, 15.0, p.distance(self.isle.plots[0].0) + wobble * 3.0)) * if kind == Kind::Lantern { 0.4 } else { 1.0 }),
        }
        c = c.lerp(dirt * (0.86 + 0.24 * grain), crate::camps::worn(self.isle, p));
        // wet sand at the water's edge, and dark water plants below
        c *= 1.0 - 0.32 * (1.0 - smooth(0.1, 0.55, h));
        let deep = if kind == Kind::Lantern && p.length() < 160.0 || kind == Kind::Hollow && p.length() < 90.0 || kind == Kind::Doom && p.distance(crate::doom::POOL.0) < 60.0 || kind == Kind::Grove && p.y > -60.0 && p.y < 160.0 { 0.0 } else if kind == Kind::Tangle { 0.5 * smooth(0.0, -1.5, h) } else { smooth(-1.5, -7.0, h) * 0.7 };
        c.lerp(v(0.20, 0.36, 0.30), deep).clamp(Vec3::ZERO, Vec3::ONE)
    }
}

/// How many metres of cliff one repeat of its picture covers.
const CLIFF: f32 = 230.0;

fn cliff_uv(p: Vec3) -> [f32; 2] {
    [p.y / CLIFF + 0.13 * (p.z / 90.0).sin(), p.z / CLIFF + (p.x - ISLES[5].at().x).abs() * 0.35 / CLIFF]
}

/// The Great Wall's cliffs: beds of rock, cracks down them, stains; `n` pixels square, and it repeats.
pub fn cliff_picture(n: usize) -> Vec<u8> {
    // noise that comes round again every `every` squares
    let round = |p: Vec2, every: i32, k: u32| {
        let i = p.floor();
        let f = p - i;
        let u = f * f * (Vec2::splat(3.0) - 2.0 * f);
        let at = |x: i32, y: i32| hash((i.x as i32 + x).rem_euclid(every), (i.y as i32 + y).rem_euclid(every), k);
        mix(mix(at(0, 0), at(1, 0), u.x), mix(at(0, 1), at(1, 1), u.x), u.y)
    };
    let mut out = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let p = Vec2::new(x as f32, y as f32) / n as f32;
            let warp = round(p * 6.0, 6, 1) * 0.6 + round(p * 17.0, 17, 2) * 0.25;
            let beds = round(Vec2::new(3.0 * p.x, 26.0 * p.y + warp * 2.0), 26, 3) * 0.6 + round(Vec2::new(7.0 * p.x, 84.0 * p.y + warp * 6.0), 84, 4) * 0.4;
            // cracks down the face, here and there
            let cracks = (1.0 - (round(Vec2::new(52.0 * p.x + warp * 0.7, 6.0 * p.y), 52, 5) * 2.0 - 1.0).abs()).powi(14) * smooth(0.45, 0.75, round(p * 13.0, 13, 9));
            let fine = round(p * 190.0, 190, 6) * 0.5 + round(p * 71.0, 71, 7) * 0.5;
            let mut c = Vec3::new(0.40, 0.33, 0.31).lerp(Vec3::new(0.70, 0.60, 0.53), beds) * (0.80 + 0.34 * fine) * (1.0 - 0.34 * cracks);
            // moss on the ledges
            let moss = smooth(0.60, 0.78, round(p * 9.0, 9, 8)) * smooth(0.45, 0.7, beds) * 0.55;
            c = c.lerp(Vec3::new(0.30, 0.36, 0.20) * (0.8 + 0.4 * fine), moss);
            out.extend([(c.x.min(1.0) * 255.0) as u8, (c.y.min(1.0) * 255.0) as u8, (c.z.min(1.0) * 255.0) as u8, 255]);
        }
    }
    out
}

/// The rest of the Great Wall, both ways from the citadel to beyond where anyone can see: its cliffs, and its top.
pub fn great_wall() -> (MeshData, MeshData) {
    let mid = ISLES[5].at().y;
    let edge = ISLES[5].size * 0.5;
    let across: Vec<f32> = (-52i32..=52).filter(|k| k.abs() > 24 || k % 8 == 0).map(|k| k as f32 * 13.0).collect();
    let (mut cliffs, mut top) = (MeshData::default(), MeshData::default());
    for side in [-1.0f32, 1.0] {
        let mut along = vec![edge - 4.0];
        while let Some(&y) = along.last().filter(|y| **y < 36_000.0) {
            along.push(y + (18.0 + (y - edge) * 0.022).min(170.0));
        }
        let mut m = MeshData::default();
        for y in &along {
            let y = mid + side * y;
            for a in &across {
                let p = Vec2::new(wall_line(y) + a, y);
                let e = 5.0;
                let s = Vec2::new(wall_height(p + Vec2::X * e) - wall_height(p - Vec2::X * e), wall_height(p + Vec2::Y * e) - wall_height(p - Vec2::Y * e)) / (2.0 * e);
                let at = p.extend(wall_height(p));
                m.vertices.push(Vertex { pos: at.into(), normal: Vec3::new(-s.x, -s.y, 1.0).normalize().into(), uv: cliff_uv(at) });
            }
        }
        let r = across.len() as u32;
        let mut parts = [Vec::new(), Vec::new()];
        for y in 0..along.len() as u32 - 1 {
            for x in 0..r - 1 {
                let i = y * r + x;
                let four = [i, i + 1, i + r, i + r + 1].map(|k| m.vertices[k as usize].pos[2]);
                if four.iter().all(|z| *z < -20.0) {
                    continue;
                }
                let q = if side > 0.0 { [i, i + 1, i + r + 1, i, i + r + 1, i + r] } else { [i, i + r + 1, i + 1, i, i + r, i + r + 1] };
                let flat = [i, i + 1, i + r, i + r + 1].iter().all(|&k| m.vertices[k as usize].normal[2] > 0.80);
                parts[flat as usize].extend(q);
            }
        }
        for (to, tris) in [&mut cliffs, &mut top].into_iter().zip(parts) {
            let base = to.vertices.len() as u32;
            to.vertices.extend(m.vertices.iter().copied());
            to.indices.extend(tris.iter().map(|k| k + base));
        }
    }
    (cliffs, top)
}
