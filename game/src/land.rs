//! The shape of Driftwood Isle: how high the ground is, where the roads and level building plots are, and its colours.
//! Metres. +x is east, +y is north, z is up, and the sea is at z = 0.

use glam::{Vec2, Vec3};
use hearth_render::{MeshData, Vertex};

/// The planet's radius: Earth's own, so everything's at 1 to 1. A bigger world is a bigger number here.
pub const PLANET: f32 = 6_371_000.0;

/// How far across the square of ground is, and how many points it has each way.
pub const SIZE: f32 = 440.0;
pub const POINTS: usize = 294;

pub const VILLAGE: Vec2 = Vec2::new(0.0, -92.0);
pub const FORT: Vec2 = Vec2::new(-84.0, -8.0);
pub const PASS: Vec2 = Vec2::new(0.0, 62.0);

/// Level ground to build on: middle, radius, height.
const PLOTS: [(Vec2, f32, f32); 3] = [(VILLAGE, 33.0, 2.8), (FORT, 38.0, 8.0), (PASS, 8.0, 17.0)];

/// The roads: each a line of points (x, y, height).
pub const ROADS: [&[Vec3]; 3] = [
    &[Vec3::new(0.0, -140.0, 1.7), Vec3::new(0.0, -122.0, 2.6), Vec3::new(0.0, -92.0, 2.8), Vec3::new(3.0, -58.0, 3.2)],
    &[Vec3::new(3.0, -58.0, 3.2), Vec3::new(-30.0, -54.0, 5.0), Vec3::new(-62.0, -50.0, 7.4), Vec3::new(-84.0, -44.0, 8.0)],
    &[Vec3::new(3.0, -58.0, 3.2), Vec3::new(14.0, -24.0, 6.0), Vec3::new(4.0, 10.0, 9.5), Vec3::new(-6.0, 38.0, 14.0), Vec3::new(0.0, 62.0, 17.0), Vec3::new(4.0, 92.0, 12.0)],
];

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

/// Metres inland from the shoreline (below 0: out at sea).
pub fn inland(p: Vec2) -> f32 {
    let a = p.y.atan2(p.x);
    148.0 + 13.0 * (3.0 * a + 0.6).sin() + 8.0 * (5.0 * a + 2.3).sin() + (fbm(p / 26.0, 40) - 0.5) * 18.0 - p.length()
}

/// How far off the nearest road is, and the road's height there.
pub fn road(p: Vec2) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    for line in ROADS {
        for s in line.windows(2) {
            let (a, b) = (s[0].truncate(), s[1].truncate());
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            let d = p.distance(a + (b - a) * t);
            if d < best.0 {
                best = (d, mix(s[0].z, s[1].z, t));
            }
        }
    }
    best
}

/// Metres outside the nearest building plot (below 0: on it).
pub fn plot(p: Vec2) -> f32 {
    PLOTS.iter().map(|(c, r, _)| p.distance(*c) - r).fold(f32::MAX, f32::min)
}

pub fn height(p: Vec2) -> f32 {
    let d = inland(p);
    let mut h = if d < 0.0 { (d * 0.13).max(-9.0) } else { 3.0 * (1.0 - (-d / 17.0).exp()) + smooth(18.0, 60.0, d) * fbm(p / 40.0, 7) * 6.5 };
    // two mountains, with Red Pass between them
    let hill = |c: Vec2, w: f32| (-(p - c).length_squared() / (w * w)).exp();
    let peaks = 50.0 * hill(Vec2::new(-46.0, 74.0), 34.0) + 40.0 * hill(Vec2::new(46.0, 72.0), 31.0);
    let ridges = 1.0 - (fbm(p / 24.0, 21) * 2.0 - 1.0).abs();
    let crease = 1.0 - (noise(p / 9.0, 25) * 2.0 - 1.0).abs();
    h += smooth(6.0, 45.0, d) * peaks * (0.45 + 0.55 * ridges + 0.16 * crease);
    for (c, r, z) in PLOTS {
        h = mix(z, h, smooth(r, r + 16.0, p.distance(c)));
    }
    let (off, z) = road(p);
    mix(z, h, smooth(2.6, 12.0, off))
}

pub struct Land {
    pub heights: Vec<f32>,
}

impl Land {
    pub fn new() -> Land {
        let mut heights = Vec::with_capacity(POINTS * POINTS);
        for y in 0..POINTS {
            for x in 0..POINTS {
                heights.push(height(Land::point(x, y)));
            }
        }
        Land { heights }
    }

    fn point(x: usize, y: usize) -> Vec2 {
        Vec2::new(x as f32, y as f32) / (POINTS - 1) as f32 * SIZE - SIZE / 2.0
    }

    /// The height of the ground as it's really drawn and walked on.
    pub fn at(&self, p: Vec2) -> f32 {
        let g = ((p + SIZE / 2.0) / SIZE * (POINTS - 1) as f32).clamp(Vec2::ZERO, Vec2::splat(POINTS as f32 - 1.001));
        let (x, y) = (g.x as usize, g.y as usize);
        let (u, v) = (g.x.fract(), g.y.fract());
        let h = |x: usize, y: usize| self.heights[y * POINTS + x];
        mix(mix(h(x, y), h(x + 1, y), u), mix(h(x, y + 1), h(x + 1, y + 1), u), v)
    }

    pub fn slope(&self, p: Vec2) -> Vec2 {
        let e = 0.9;
        Vec2::new(self.at(p + Vec2::X * e) - self.at(p - Vec2::X * e), self.at(p + Vec2::Y * e) - self.at(p - Vec2::Y * e)) / (2.0 * e)
    }

    pub fn on(&self, p: Vec2) -> Vec3 {
        p.extend(self.at(p))
    }

    /// The ground to draw, `points` each way. `bare`: the flat sea floor far out is left off (nobody sees it).
    pub fn mesh(&self, points: usize, bare: bool) -> MeshData {
        let mut m = MeshData::default();
        for y in 0..points {
            for x in 0..points {
                let uv = Vec2::new(x as f32, y as f32) / (points - 1) as f32;
                let p = uv * SIZE - SIZE / 2.0;
                let s = self.slope(p);
                m.vertices.push(Vertex { pos: p.extend(self.at(p)).into(), normal: Vec3::new(-s.x, -s.y, 1.0).normalize().into(), uv: uv.into() });
            }
        }
        for y in 0..points as u32 - 1 {
            for x in 0..points as u32 - 1 {
                let i = y * points as u32 + x;
                let r = points as u32;
                if bare && [i, i + 1, i + r, i + r + 1].iter().all(|&k| m.vertices[k as usize].pos[2] < -7.5) {
                    continue;
                }
                m.indices.extend([i, i + 1, i + r + 1, i, i + r + 1, i + r]);
            }
        }
        m
    }

    /// The ground's picture, `n` pixels square: sand, grass, trodden roads and the red rock of the mountains.
    pub fn picture(&self, n: usize) -> Vec<u8> {
        let mut out = vec![0u8; n * n * 4];
        let threads = std::thread::available_parallelism().map_or(2, |c| c.get()).min(8);
        let rows = n.div_ceil(threads);
        std::thread::scope(|s| {
            for (k, part) in out.chunks_mut(rows * n * 4).enumerate() {
                s.spawn(move || {
                    for (i, px) in part.chunks_exact_mut(4).enumerate() {
                        let (x, y) = (i % n, i / n + k * rows);
                        let c = self.colour(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / n as f32 * SIZE - SIZE / 2.0);
                        px.copy_from_slice(&[(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]);
                    }
                });
            }
        });
        out
    }

    fn colour(&self, p: Vec2) -> Vec3 {
        let h = self.at(p);
        let steep = self.slope(p).length();
        let (broad, fine) = (fbm(p / 9.0, 60), fbm(p * 1.6, 64));
        let grain = noise(p * 6.5, 9);
        let sand = Vec3::new(0.86, 0.75, 0.55).lerp(Vec3::new(0.93, 0.85, 0.68), broad) * (0.90 + 0.08 * fine + 0.08 * grain);
        let grass = Vec3::new(0.27, 0.40, 0.15).lerp(Vec3::new(0.50, 0.56, 0.24), smooth(0.25, 0.8, broad * 0.6 + fine * 0.4)) * (0.74 + 0.40 * grain);
        let band = noise(Vec2::new(h * 0.9 + broad * 3.0, 0.5), 70) * 0.7 + fbm(p / 3.0, 72) * 0.3;
        let rock = Vec3::new(0.40, 0.25, 0.19).lerp(Vec3::new(0.66, 0.46, 0.35), band * 0.6 + fine * 0.4);
        let dirt = Vec3::new(0.60, 0.46, 0.31).lerp(Vec3::new(0.71, 0.58, 0.41), fine) * (0.84 + 0.26 * grain);
        let wobble = (fine - 0.5) * 1.6 + (broad - 0.5) * 1.4;
        let mut c = sand.lerp(grass, smooth(1.7, 2.7, h + wobble));
        c = c.lerp(rock, smooth(0.62, 0.95, steep + (fine - 0.5) * 0.35).max(smooth(24.0, 34.0, h + wobble * 3.0) * 0.8));
        c = c.lerp(dirt, 1.0 - smooth(1.5, 3.0, road(p).0 + wobble));
        // the village square is trodden bare
        c = c.lerp(dirt, 1.0 - smooth(9.0, 15.0, p.distance(VILLAGE) + wobble * 3.0));
        // wet sand at the water's edge, and dark water plants below
        c *= 1.0 - 0.32 * (1.0 - smooth(0.1, 0.55, h));
        c.lerp(Vec3::new(0.20, 0.36, 0.30), smooth(-1.5, -7.0, h) * 0.7).clamp(Vec3::ZERO, Vec3::ONE)
    }
}
