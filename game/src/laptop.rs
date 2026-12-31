//! Keeping it at 60 frames a second: how finely the 3D picture is drawn follows how long the graphics card
//! takes (words and menus always stay sharp), and the island's shadows are painted into its ground ahead of time.

use crate::land::{hash, smooth, Land};
use glam::{Mat4, Vec2, Vec3};
use hearth_game::{Game, RendererJobs, SunLight};
use hearth_physics::layers;
use hearth_render::Renderer;
use hearth_world::{Transform, World};

/// The share of the window's width and height the 3D picture is drawn at, now, and what it's learnt.
pub struct Fineness {
    now: f32,
    took: f32,
    since: f32,
    /// Finer than this was too slow, and when that was found out.
    too_much: f32,
    clock: f32,
    window: [u32; 2],
    /// `DRIFTWOOD_FPS`: this second's frames (milliseconds each).
    frames: Vec<f32>,
}

const LEAST: f32 = 0.40;
const MOST: f32 = 1.0;
/// Where it starts: an average card can usually draw every dot, a small laptop can't.
fn start() -> f32 {
    if crate::low() { 0.80 } else { 0.90 }
}
/// Milliseconds of the card's time a frame may take: a 60th of a second, less what showing it and the desktop take.
const ROOM: f32 = 11.8;

pub fn begin(w: &mut World) {
    let start = std::env::var("DRIFTWOOD_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(start());
    w.insert_resource(Fineness { now: start, took: 0.0, since: 0.0, too_much: MOST, clock: 0.0, window: [0; 2], frames: Vec::new() });
}

pub fn start_scale() -> f32 {
    std::env::var("DRIFTWOOD_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(start())
}

/// Each frame: looks at how long the card took, and draws less or more finely when it's been over or well under for a while.
pub fn system(w: &mut World) {
    if w.resource::<Fineness>().is_none() {
        return;
    }
    let dt = w.resource::<hearth_world::Time>().map_or(0.016, |t| t.delta);
    count(w);
    let screen = w.resource::<hearth_game::Input>().map_or(Vec2::ZERO, |i| i.screen);
    if w.resource::<RendererJobs>().is_none() {
        w.insert_resource(RendererJobs::default());
    }
    let Some(jobs) = w.resource_mut::<RendererJobs>() else { return };
    jobs.0.push(Box::new(move |w: &mut World, r: &mut Renderer| {
        let Some(f) = w.resource_mut::<Fineness>() else { return };
        let card: f32 = r.gpu_times().iter().map(|p| p.1).sum();
        // (a card that can't be timed: the whole frame's time stands in, which only says when it's too slow)
        let took = if card > 0.0 { card } else { dt * 1000.0 * 0.74 };
        f.took += (took - f.took) * 0.06;
        f.since += dt;
        f.clock += dt;
        let window = [screen.x as u32, screen.y as u32];
        let mut want = f.now;
        if f.since > 1.2 && f.clock > 3.0 {
            if f.took > ROOM {
                f.too_much = f.now;
                want = (f.now * (ROOM / f.took).sqrt().max(0.80) * 0.985).max(LEAST);
            } else if f.took < ROOM * 0.72 && f.since > 6.0 {
                want = (f.now * 1.07).min(MOST).min(if f.clock > 60.0 { MOST } else { f.too_much * 0.96 });
            }
        }
        if (want - f.now).abs() > 0.012 || (window != f.window && window[0] > 0) {
            (f.now, f.since, f.window) = (want, 0.0, window);
            if window[0] > 0 {
                r.resize_picture(((window[0] as f32 * want) as u32).max(64), ((window[1] as f32 * want) as u32).max(64));
            }
        }
    }));
}

/// With `DRIFTWOOD_FPS` set: prints how many frames each second had, its slowest and how finely it was drawn. `DRIFTWOOD_FPS=30`
/// also plays by itself (down the pier, through the village, looking about) for that many seconds, then leaves.
fn count(w: &mut World) {
    static ASKED: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    static LAST: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
    let Some(tour) = *ASKED.get_or_init(|| std::env::var("DRIFTWOOD_FPS").ok().map(|s| s.parse().unwrap_or(0.0))) else { return };
    let now = std::time::Instant::now();
    let took = LAST.lock().ok().and_then(|mut l| l.replace(now)).map_or(0.0, |t| (now - t).as_secs_f32() * 1000.0);
    let Some(f) = w.resource_mut::<Fineness>() else { return };
    let clock = f.clock;
    f.frames.push(took);
    let sum: f32 = f.frames.iter().sum();
    if sum >= 1000.0 {
        let late = f.frames.iter().filter(|t| **t > 20.0).count();
        println!("{:5.1} s: {:.1} fps, slowest {:.1} ms, {late} late, card {:.1} ms, drawn at {:.0}%", clock, f.frames.len() as f32 * 1000.0 / sum, f.frames.iter().fold(0.0f32, |a, b| a.max(*b)), f.took, f.now * 100.0);
        f.frames.clear();
    }
    if tour <= 1.0 {
        return;
    }
    if clock > tour {
        std::process::exit(0);
    }
    use hearth_game::Control::Key;
    use winit::keyboard::KeyCode as K;
    if let Some(i) = w.resource_mut::<hearth_game::Input>() {
        i.set(Key(K::KeyW), clock > 5.0);
        i.set(Key(K::ShiftLeft), clock > 5.0);
    }
    let camera = w.resource::<crate::play::Play>().map(|p| p.camera);
    if let Some(o) = camera.and_then(|c| w.get_mut::<hearth_game::Orbit>(c)) {
        o.yaw = if clock < 18.0 { 0.0 } else { (clock - 18.0) * 24.0 };
    }
}

/// The ground's picture with the sun's shadows and the dimmer light near walls and rocks in it, `n` pixels square.
pub fn shaded_ground(g: &Game, land: &Land, palms: &[Mat4], n: usize) -> Vec<u8> {
    let mut rgba = land.picture(n);
    let (size, mid, off) = (land.isle.span(), land.isle.at().extend(0.0), land.isle.mid());
    let sun = g.world.query::<SunLight>().next().and_then(|(e, _)| g.world.get::<Transform>(e)).map_or(Vec3::Z, |t| -(t.rotation * Vec3::NEG_Z)).normalize();
    let mine: Vec<_> = g.world.resource::<crate::play::Play>().map(|p| p.captain).into_iter().collect();
    let solid = !layers::bit(layers::TRIGGER);
    let at = |x: usize, y: usize| Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / n as f32 * size - size / 2.0 + off;
    let mut light = vec![1.0f32; n * n];
    let mut open = vec![1.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let p = at(x, y);
            let h = land.at(p);
            if h < -1.2 {
                continue;
            }
            let k = [hash(x as i32, y as i32, 1) - 0.5, hash(x as i32, y as i32, 2) - 0.5];
            let from = Vec3::new(p.x, p.y, h + 0.12) + mid;
            // a little spread, so edges are soft
            let s = (sun + Vec3::new(k[0], k[1], 0.0) * 0.025).normalize();
            if g.physics.ray_hit(from, s, if size > 1000.0 { 700.0 } else { 260.0 }, &mine, solid).is_some() {
                light[y * n + x] = 0.0;
            }
            if x % 2 == 0 && y % 2 == 0 {
                let mut hits = 0.0;
                for i in 0..7 {
                    let a = (i as f32 + k[0]) * 0.8976;
                    let d = Vec3::new(a.cos(), a.sin(), 0.55 + 0.3 * k[1]).normalize();
                    if let Some(q) = g.physics.ray_hit(from, d, 2.6, &mine, solid) {
                        hits += 1.0 - q.distance / 2.6;
                    }
                }
                let v = 1.0 - 0.75 * hits / 7.0;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    if x + dx < n && y + dy < n { open[(y + dy) * n + x + dx] = v }
                }
            }
        }
    }
    // the palms' crowns: a star of fronds where the sun throws it
    for m in palms {
        let (scale, turn, foot) = m.to_scale_rotation_translation();
        let crown = foot + turn * Vec3::new(0.0, 0.0, scale.z * 0.97);
        let mid = crown - sun * ((crown.z - land.at(foot.truncate())) / sun.z);
        let r = scale.x * 0.42;
        let c = ((mid.truncate() - off + size / 2.0) / size * n as f32, r / size * n as f32);
        for y in (c.0.y - c.1) as i32..=(c.0.y + c.1) as i32 {
            for x in (c.0.x - c.1) as i32..=(c.0.x + c.1) as i32 {
                if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 { continue }
                let d = Vec2::new(x as f32, y as f32) - c.0;
                let (l, a) = (d.length() / c.1, d.y.atan2(d.x));
                let frond = 0.5 + 0.5 * (a * 9.0 + scale.x * 3.0).cos();
                let k = smooth(1.0, 0.75, l) * smooth(0.35 * l + 0.02, 0.35 * l + 0.45, frond) * 0.85;
                let v = &mut light[y as usize * n + x as usize];
                *v = v.min(1.0 - k);
            }
        }
    }
    let soft = |v: &[f32], r: i32| {
        let mut out = v.to_vec();
        for across in [true, false] {
            let from = out.clone();
            for y in 0..n as i32 {
                for x in 0..n as i32 {
                    let mut s = 0.0;
                    for k in -r..=r {
                        let (a, b) = if across { ((x + k).clamp(0, n as i32 - 1), y) } else { (x, (y + k).clamp(0, n as i32 - 1)) };
                        s += from[b as usize * n + a as usize];
                    }
                    out[y as usize * n + x as usize] = s / (2 * r + 1) as f32;
                }
            }
        }
        out
    };
    let (light, open) = (soft(&light, 1), soft(&open, 3));
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        let (l, o) = (light[i], open[i]);
        // (what's in shadow still has the blue of the sky on it)
        for (c, shade) in [0.50f32, 0.56, 0.66].into_iter().enumerate() {
            px[c] = (px[c] as f32 * (shade + (1.0 - shade) * l) * o).min(255.0) as u8;
        }
    }
    rgba
}
