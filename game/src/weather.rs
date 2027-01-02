//! The weather. Over the isles it's fair. Between the East Sea and the South Sea lie two bands of dead water, the Calm Belt's two sides, and between them the
//! Wild Water, where it turns in seconds: squalls, storms with lightning, banks of fog, and back to sunshine as if nothing had been.
//! (Jacob, Dec 29, 2026: "make two sides of it, the top and the bottom, the calm belt, and the middle of it just a crazy sea ...
//! weather can go sideways in an instant.")

use crate::land::{hash, smooth};
use glam::{Quat, Vec2, Vec3};
use hearth_game::{Environment, Hidden, Model, SunLight};
use hearth_render::{Material, MeshData, Renderer, Vertex};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// How far down the map: a little wavy, so the bands have no ruled edges.
fn down(p: Vec2) -> f32 {
    p.y + 60.0 * (p.x / 310.0).sin()
}

/// How far to the west, the same way; and how much a place is west of the East Sea, not south of it.
fn west(p: Vec2) -> (f32, f32) {
    (p.x + 60.0 * (p.y / 310.0).sin(), smooth(-12300.0, -12500.0, p.x))
}

/// How far into the Calm Belt a place is, either side of it (0 out of it, 1 well in): no wind blows there.
pub fn belt(p: Vec2) -> f32 {
    let (y, (x, w)) = (down(p), west(p));
    let south = (smooth(-8600.0, -8880.0, y) * smooth(-10040.0, -9760.0, y)).max(smooth(-12760.0, -13040.0, y) * smooth(-14480.0, -14200.0, y));
    // (and the same again between the East Sea and the North)
    let n = -y + 120.0 * (p.x / 310.0).sin();
    let south = south.max(smooth(-10000.0, -10280.0, n) * smooth(-11440.0, -11160.0, n)).max(smooth(-14360.0, -14640.0, n) * smooth(-16080.0, -15800.0, n));
    // (between the East Sea and the West it runs north and south)
    let side = (smooth(-12400.0, -12680.0, x) * smooth(-13840.0, -13560.0, x)).max(smooth(-16560.0, -16840.0, x) * smooth(-18280.0, -18000.0, x));
    south * (1.0 - w) + side * w
}

/// How far into the Wild Water, between the two.
pub fn wild(p: Vec2) -> f32 {
    let (y, (x, w)) = (down(p), west(p));
    let n = -y + 120.0 * (p.x / 310.0).sin();
    (smooth(-9760.0, -10040.0, y) * smooth(-13040.0, -12760.0, y)).max(smooth(-11160.0, -11440.0, n) * smooth(-14640.0, -14360.0, n)) * (1.0 - w) + smooth(-13560.0, -13840.0, x) * smooth(-16840.0, -16560.0, x) * w
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Fair,
    Squall,
    Storm,
    Fog,
    Lull,
}

impl Kind {
    pub fn name(self) -> &'static str {
        ["The Wild Water: clear, for now", "Squall!", "Storm!", "Fog bank", "Not a breath. Something's coming"][self as usize]
    }

    /// How much rain, how dark, how much fog, how high the waves stand (metres), and how hard it blows.
    fn is(self) -> [f32; 5] {
        match self {
            Kind::Fair => [0.0, 0.0, 0.0, 1.3, 0.8],
            Kind::Squall => [0.6, 0.50, 0.25, 2.2, 1.25],
            Kind::Storm => [1.0, 0.86, 0.35, 3.1, 1.6],
            Kind::Fog => [0.0, 0.25, 1.0, 0.7, 0.35],
            Kind::Lull => [0.0, 0.10, 0.10, 0.35, 0.05],
        }
    }
}

/// How long it stays one thing (seconds), and how long it takes to turn.
const STAYS: f32 = 24.0;
const TURNS: f32 = 2.6;

/// (Not the same every time it's played. The tests and the pictures always start at 0.)
pub static SEED: OnceLock<i32> = OnceLock::new();

/// What it is in the Wild Water at a time, and how far it's turned to that from the one before.
pub fn turned(t: f32) -> (Kind, Kind, f32) {
    let k = (t / STAYS).floor();
    let one = |k: i32| {
        let s = SEED.get().copied().unwrap_or(0);
        // (quiet, then foul, then quiet: so it always turns)
        let n = (hash(k + s, 3, 811) * 100.0) as i32;
        if (k + s) % 2 == 0 { if n < 45 { Kind::Fair } else if n < 80 { Kind::Fog } else { Kind::Lull } } else if n < 45 { Kind::Squall } else { Kind::Storm }
    };
    (one(k as i32 - 1), one(k as i32), smooth(0.0, TURNS, t - k * STAYS))
}

/// The weather at a place: rain, dark, fog (each 0 to 1), the waves' height out in it, how hard it blows and which way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub rain: f32,
    pub dark: f32,
    pub fog: f32,
    pub high: f32,
    pub hard: f32,
    pub blows: f32,
}

pub fn at(p: Vec2, t: f32) -> Now {
    let k = wild(p);
    if k <= 0.0 {
        return Now::default();
    }
    let (was, is, far) = turned(t);
    let v: Vec<f32> = was.is().iter().zip(is.is()).map(|(a, b)| a + (b - a) * far).collect();
    // the wind swings right round when it turns
    let way = |n: f32| hash(n as i32 + SEED.get().copied().unwrap_or(0), 7, 812) * TAU;
    let n = (t / STAYS).floor();
    let (a, b) = (way(n - 1.0), way(n));
    let swing = (b - a + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
    Now { rain: v[0] * k, dark: v[1] * k, fog: v[2] * k, high: v[3], hard: v[4], blows: a + swing * far }
}

/// How bright the lightning is just now, and which strike of it this is.
pub fn flash(p: Vec2, t: f32) -> (f32, i32) {
    let storm = smooth(0.62, 0.85, at(p, t).dark);
    let n = (t / 3.7).floor();
    let s = t - n * 3.7 - hash(n as i32, 1, 813) * 2.6;
    if storm <= 0.0 || hash(n as i32, 2, 813) < 0.25 || s < 0.0 {
        return (0.0, 0);
    }
    // two quick strokes
    ((((-s * 16.0).exp() + if s > 0.14 { 0.8 * (-(s - 0.14) * 9.0).exp() } else { 0.0 }) * storm).min(1.0), n as i32)
}

/// How bright and hazy it is in fair weather, and what rain and lightning are drawn with.
pub struct Skies {
    fair: Environment,
    sun: Option<(Entity, SunLight)>,
    rain: Vec<Entity>,
    bolts: Vec<Entity>,
}

const BOX: f32 = 26.0;

impl Skies {
    pub fn begin(w: &mut World, r: &mut Renderer) -> Result<(), String> {
        // streaks in a box that goes round with the camera, over and over
        let mut m = MeshData::default();
        for i in 0..if crate::low() { 260 } else { 900 } {
            let h = |k: i32| hash(i, k, 820) - 0.5;
            let (c, a, long) = (Vec3::new(h(1), h(2), h(3)) * BOX, h(4) * TAU, 0.55 + 0.5 * hash(i, 5, 820));
            let side = Vec3::new(a.cos(), a.sin(), 0.0) * 0.006;
            let n = m.vertices.len() as u32;
            for (s, z) in [(-1.0, 0.0), (1.0, 0.0), (1.0, long), (-1.0, long)] {
                m.vertices.push(Vertex { pos: (c + side * s + Vec3::Z * z).into(), normal: [0.0, 0.0, 1.0], uv: [0.0; 2] });
            }
            m.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3, n, n + 2, n + 1, n, n + 3, n + 2]);
        }
        let mesh = r.add_mesh(&m)?;
        let mut make = |w: &mut World, mesh, material| {
            let e = w.spawn();
            w.insert(e, Transform::default());
            w.insert(e, Model { mesh, material });
            w.insert(e, Hidden);
            e
        };
        let wet = Material { color: [0.62, 0.70, 0.76, 1.0], roughness: 0.6, no_shadow: true, ..Material::default() };
        let rain = (0..3).map(|_| make(w, mesh, wet)).collect();
        // three forks of lightning, 600 m high
        let mut bolts = Vec::new();
        for k in 0..3 {
            let mut m = MeshData::default();
            let mut arm = |from: Vec3, to: Vec3, thick: f32, seed: i32| {
                let mut a = from;
                for i in 1..=14 {
                    let t = i as f32 / 14.0;
                    let jag = |n: i32| (hash(i * 7 + seed, n, 821) - 0.5) * 64.0 * (1.0 - t * 0.4);
                    let b = from.lerp(to, t) + if i < 14 { Vec3::new(jag(1), jag(2), 0.0) } else { Vec3::ZERO };
                    let n = m.vertices.len() as u32;
                    let wide = thick * (1.0 - 0.6 * t);
                    for d in [Vec3::X, Vec3::Y] {
                        let base = m.vertices.len() as u32;
                        for (q, s) in [(a, -1.0), (a, 1.0), (b, 1.0), (b, -1.0)] {
                            m.vertices.push(Vertex { pos: (q + d * s * wide).into(), normal: [0.0, 0.0, 1.0], uv: [0.0; 2] });
                        }
                        m.indices.extend([0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2].map(|i| i + base));
                    }
                    let _ = n;
                    a = b;
                }
            };
            arm(Vec3::new(0.0, 0.0, 600.0), Vec3::new(40.0, 20.0, 0.0), 2.6, k * 50);
            arm(Vec3::new(10.0, 8.0, 380.0), Vec3::new(170.0, -60.0, 90.0), 1.3, k * 50 + 17);
            let mesh = r.add_mesh(&m)?;
            bolts.push(make(w, mesh, Material { color: [1.0; 4], emissive: [16.0, 18.0, 26.0], no_shadow: true, ..Material::default() }));
        }
        let sun = w.query::<SunLight>().next().map(|(e, s)| (e, *s));
        let fair = *w.resource::<Environment>().ok_or("no sky")?;
        w.insert_resource(Skies { fair, sun, rain, bolts });
        Ok(())
    }
}

/// Each frame: the sky, the haze, the light and the rain where the camera is.
pub fn system(w: &mut World) {
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    let Some(s) = w.remove_resource::<Skies>() else { return };
    let eye = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.camera)).map_or(Vec3::ZERO, |t| t.translation);
    let p = eye.truncate();
    let (now, still) = (at(p, t), belt(p));
    let (bright, strike) = flash(p, t);
    let mix = |a: [f32; 3], b: [f32; 3], k: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k);
    if let Some(e) = w.resource_mut::<Environment>() {
        if let (Some(f), Some(fair)) = (&mut e.fog, s.fair.fog) {
            // (a haze lies on the dead water)
            f.density = fair.density + 0.0010 * still + 0.0040 * now.rain + 0.016 * now.fog.powi(2);
            f.max = fair.max + (0.985 - fair.max) * now.fog.max(now.rain * 0.7);
            f.color = mix(mix(fair.color, [0.62, 0.68, 0.70], now.fog.max(still * 0.5)), [0.085, 0.105, 0.125], now.dark);
            f.color = mix(f.color, [0.75, 0.82, 1.0], bright * 0.45);
            f.sun_glow = fair.sun_glow * (1.0 - now.dark);
            // (`temples::murk` changes this from under the water)
            f.height_falloff = fair.height_falloff;
        }
        if let (Some(k), Some(fair)) = (&mut e.sky, s.fair.sky) {
            k.clouds = if fair.physical { fair.clouds + (1.0 - fair.clouds) * (now.dark * 1.3).min(1.0) } else { 0.0 };
            k.zenith = mix(mix(fair.zenith, [0.035, 0.045, 0.060], now.dark), [0.6, 0.7, 0.95], bright * 0.5);
            k.horizon = mix(mix(fair.horizon, [0.13, 0.155, 0.18], now.dark), [0.7, 0.8, 1.0], bright * 0.5);
        }
        e.weather.wetness = now.rain * 0.9;
        e.exposure = s.fair.exposure * (1.0 - 0.42 * now.dark) * (1.0 + 1.4 * bright);
    }
    if let Some((e, fair)) = s.sun {
        if let Some(l) = w.get_mut::<SunLight>(e) {
            l.intensity = fair.intensity * (1.0 - 0.88 * now.dark.max(now.fog * 0.7));
            l.color = mix(fair.color, [0.80, 0.88, 1.0], now.dark);
        }
    }
    let show = |w: &mut World, e: Entity, on: bool| if on == w.has::<Hidden>(e) { if on { w.remove::<Hidden>(e); } else { w.insert(e, Hidden); } };
    let slant = Vec3::new(-now.blows.sin(), now.blows.cos(), 0.0) * now.hard * 5.0 - Vec3::Z * 21.0;
    for (n, &e) in s.rain.iter().enumerate() {
        show(w, e, now.rain > 0.12 + n as f32 * 0.28 && eye.z > 0.0);
        if let Some(q) = w.get_mut::<Transform>(e) {
            // (each falls through its box and starts again; the three are never together)
            let k = ((t * 21.0 / BOX + n as f32 / 3.0).fract() - 0.5) * BOX;
            let lean = Quat::from_rotation_arc(Vec3::NEG_Z, slant.normalize());
            q.rotation = lean * Quat::from_rotation_z(n as f32 * 2.1);
            q.translation = eye + slant.normalize() * k;
        }
    }
    for (n, &e) in s.bolts.iter().enumerate() {
        let on = bright > 0.25 && strike.rem_euclid(3) as usize == n;
        show(w, e, on);
        if let (true, Some(q)) = (on, w.get_mut::<Transform>(e)) {
            let a = hash(strike, 5, 814) * TAU;
            q.translation = (p + Vec2::from_angle(a) * (650.0 + 600.0 * hash(strike, 6, 814))).extend(0.0);
        }
    }
    w.insert_resource(s);
}
