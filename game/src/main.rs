//! Driftwood Isle: a third-person open-world pirate RPG, on Hearth Engine.
//!
//! `driftwood` plays it. `DRIFTWOOD_SHOTS=folder driftwood` draws pictures of it there without opening a window.
//! `DRIFTWOOD_LOW=1` draws less finely, for weak graphics cards.

mod body;
mod hud;
mod land;
mod laptop;
mod place;
mod play;
#[cfg(test)]
mod tests;
mod story;

use glam::Vec3;
use hearth_game::{run, Environment, Game, Orbit, Settings};
use hearth_render::{Fog, GiVolume, Post, Sky, SunClipmap, Upscale};
use hearth_world::Transform;
use land::Land;
use place::Place;

/// Drawn for a small laptop (Intel's built-in graphics, 4 GB of memory).
pub fn low() -> bool {
    static LOW: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LOW.get_or_init(|| std::env::var_os("DRIFTWOOD_LOW").is_some())
}

/// The whole game, except what's drawn (that needs a graphics card: `dress`).
pub fn game() -> (Game, Land, Place) {
    let mut g = Game::new("Driftwood Isle");
    let land = Land::new();
    let place = Place::new(&land);
    place.solid(&mut g.world, &land);
    play::begin(&mut g, &land, &place);
    g.world.insert_resource(Environment {
        sky: Some(Sky { physical: true, clouds: 0.28, ground: [0.40, 0.42, 0.42], ..Sky::default() }),
        fog: Some(Fog { color: [0.55, 0.68, 0.78], density: 0.0016, height_falloff: 0.012, max: 0.85, sun_glow: 0.35, ..Fog::default() }),
        // (light from all round, from what is really there: the plain sky light draws hard lines across faces)
        gi: if low() { GiVolume::Off } else { GiVolume::Low },
        wind: [2.2, 0.8, 0.0],
        sun_clipmap: if low() { SunClipmap::Off } else { SunClipmap::Low },
        post: Post { ao: if low() { 0.0 } else { 0.8 }, smooth_edges: true, temporal: !low(), bloom: 0.12, saturation: 1.08, reflections: 0.0, ..Post::default() },
        ..Environment::default()
    });
    if low() {
        g.world.insert_resource(Environment {
            // (a plain sky in the real one's colours: the real one took half of a small card's time)
            sky: Some(Sky { physical: false, clouds: 0.0, zenith: [0.13, 0.30, 0.58], horizon: [0.60, 0.72, 0.80], ground: [0.38, 0.40, 0.40], ..Sky::default() }),
            fog: Some(Fog { color: [0.55, 0.68, 0.78], density: 0.0016, height_falloff: 0.012, max: 0.85, sun_glow: 0.0, ..Fog::default() }),
            wind: [2.2, 0.8, 0.0],
            shadows: false,
            ray_tracing: false,
            simple: true,
            post: Post { ao: 0.0, bloom: 0.0, smooth_edges: false, temporal: false, reflections: 0.0, bounce: 0.0, saturation: 1.08, ..Post::default() },
            ..Environment::default()
        });
        laptop::begin(&mut g.world);
        g.update.add("fineness", laptop::system);
    }
    g.add_ui("driftwood", hud::layer(&land));
    (g, land, place)
}

fn dress(g: &mut Game, r: &mut hearth_render::Renderer, land: &Land, place: Place) -> Result<(), String> {
    place.draw(&mut g.world, r, land, if low() { 1024 } else { 3072 })?;
    play::dress(&mut g.world, r)
}

/// Pictures of the game: the start as it's played, then the captain stood about the island.
fn shots(folder: &std::path::Path) -> Result<(), String> {
    let wide = std::env::var("SHOT_WIDTH").ok().and_then(|s| s.parse::<u32>().ok()).unwrap_or(1280);
    let only = std::env::var("SHOT_ONLY").ok();
    let mut r = hearth_render::Renderer::headless(wide, wide * 9 / 16)?;
    let t = std::time::Instant::now();
    let (mut g, land, place) = game();
    println!("built triangles: {}", place.triangles());
    let pier = place.pier;
    dress(&mut g, &mut r, &land, place)?;
    println!("made in {:.1} s", t.elapsed().as_secs_f32());
    let mut shooter = hearth_game::ui::Shooter::new(&mut r);
    // name, where the captain stands (x, y), which way they and the camera look (degrees, turning left from north), camera
    // pitch and distance, keys held
    let views: [(&str, [f32; 2], f32, f32, f32, f32, &str); 14] = [
        ("start", [0.0, pier.0 - 30.0], 0.0, 0.0, 8.0, 4.0, ""),
        ("front", [0.0, pier.0 - 30.0], 0.0, 158.0, 3.0, 2.0, ""),
        ("run", [0.0, pier.0 - 40.0], 0.0, 75.0, 8.0, 4.5, "ws"),
        ("jump", [0.0, pier.0 - 40.0], 0.0, 100.0, 4.0, 4.5, "wj"),
        ("ship", [0.0, pier.1 + 14.0], 180.0, 160.0, 6.0, 7.0, ""),
        ("dockmaster", [0.4, pier.0 + 3.6], 0.0, 12.0, 8.0, 3.4, "e"),
        ("village", [1.5, -104.0], 0.0, 10.0, 7.0, 4.5, ""),
        ("fort", [-72.0, -56.0], 30.0, 34.0, 3.0, 5.0, ""),
        ("pass", [-1.0, 48.0], 0.0, -10.0, 4.0, 5.0, ""),
        ("cart", [1.6, 61.6], -60.0, -50.0, 12.0, 4.0, ""),
        ("swim", [16.0, pier.0 - 34.0], 40.0, 60.0, 14.0, 4.5, "w"),
        ("map", [1.5, -104.0], 0.0, 8.0, 12.0, 5.0, "m"),
        ("overlook", [9.0, 12.0], 180.0, 172.0, 9.0, 5.5, ""),
        ("vale", [-79.0, -43.2], 8.0, 22.0, 6.0, 3.6, "e"),
    ];
    for (name, at, yaw, look, pitch, far, keys) in views {
        if only.as_ref().is_some_and(|o| !o.split(',').any(|s| s == name)) {
            continue;
        }
        use hearth_game::Control::Key;
        use winit::keyboard::KeyCode as K;
        let (captain, camera) = g.world.resource::<play::Play>().map(|p| (p.captain, p.camera)).ok_or("no play")?;
        let ground = if at[0].abs() < 2.0 && at[1] < pier.0 { place::DECK } else { land.at(at.into()) };
        if let Some(t) = g.world.get_mut::<Transform>(captain) {
            t.translation = Vec3::new(at[0], at[1], ground.max(-1.0) + 1.0);
        }
        if let Some(p) = g.world.resource_mut::<play::Play>() {
            p.yaw = yaw.to_radians();
        }
        let aim = |g: &mut Game| if let Some(o) = g.world.get_mut::<Orbit>(camera) { (o.yaw, o.pitch, o.distance) = (look, pitch, far) };
        aim(&mut g);
        let hold = |g: &mut Game, on: bool, what: &str| {
            for (c, k) in [('w', K::KeyW), ('s', K::ShiftLeft), ('j', K::Space), ('e', K::KeyE), ('m', K::Tab)] {
                if what.contains(c) { g.input_mut().set(Key(k), on) }
            }
        };
        for _ in 0..40 {
            g.tick(1.0 / 60.0);
        }
        // moving, they go the way they're facing: the camera swings round to the side only for the picture
        if keys.contains('w') {
            if let Some(o) = g.world.get_mut::<Orbit>(camera) { o.yaw = yaw }
            hold(&mut g, true, &keys.replace('j', ""));
            for _ in 0..52 {
                g.tick(1.0 / 60.0);
            }
        }
        hold(&mut g, true, keys);
        for _ in 0..if keys.contains('j') { 17 } else { 2 } {
            g.tick(1.0 / 60.0);
        }
        if keys.contains('w') {
            aim(&mut g);
            hold(&mut g, false, "w");
            g.tick(0.001);
        }
        let rgba = shooter.shoot(&mut g, &mut r, 7)?;
        hold(&mut g, false, "wsjem");
        hearth_render::save_png(&folder.join(format!("{name}.png")), &rgba, wide, wide * 9 / 16)?;
        println!("{name}");
        // leave any talk or map behind
        if let Some(p) = g.world.resource_mut::<play::Play>() {
            p.map = false;
            p.story = story::Story::new();
        }
        g.tick(1.0 / 60.0);
    }
    Ok(())
}

/// Films the game being played by itself with the real keys: raw RGBA frames to stdout, `FILM_FPS` a second.
/// `DRIFTWOOD_FILM=960x540 driftwood | ffmpeg -f rawvideo -pix_fmt rgba -s 960x540 -r 24 -i - film.mp4`
fn film(size: &str) -> Result<(), String> {
    use hearth_game::Control::Key;
    use std::io::Write;
    use winit::keyboard::KeyCode as K;
    let (wide, tall) = size.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).ok_or("DRIFTWOOD_FILM is WIDTHxHEIGHT")?;
    let number = |n: &str, d: f32| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (fps, most) = (number("FILM_FPS", 24.0), number("FILM_FRAMES", 1e9) as usize);
    let mut r = hearth_render::Renderer::headless(wide, tall)?;
    let (mut g, land, place) = game();
    let pier = place.pier;
    dress(&mut g, &mut r, &land, place)?;
    let mut shooter = hearth_game::ui::Shooter::new(&mut r);
    let mut out = std::io::stdout().lock();
    for _ in 0..60 {
        g.tick(1.0 / 60.0);
    }
    shooter.shoot(&mut g, &mut r, 6)?;
    // what's done, in order: go to a place (sprinting or not), look about for a while, or press a key
    enum Do { Go(f32, f32, bool), Look(f32, f32), Press(K, f32), Put(f32, f32) }
    use Do::*;
    let dock = play::where_is(g.world.resource::<play::Play>().ok_or("no play")?, story::Who::Dockmaster);
    let acts = [Look(0.5, 0.0), Look(1.6, 40.0), Look(1.2, -40.0), Go(0.0, pier.0 - 16.0, true), Press(K::Space, 0.0), Go(0.3, pier.0 - 2.0, true), Go(dock.x - 0.8, dock.y - 1.9, false),
        Press(K::KeyE, 2.6), Press(K::KeyE, 1.4), Press(K::Digit1, 3.0), Press(K::KeyE, 1.4), Press(K::Digit1, 1.8), Press(K::KeyE, 0.6),
        Go(-1.5, -114.0, true), Go(0.0, -101.0, true), Look(1.6, 70.0), Look(1.0, -30.0), Press(K::Tab, 2.0), Press(K::Tab, 0.3), Put(16.0, pier.0 - 26.0), Go(14.0, pier.0 - 14.0, false), Go(12.0, pier.0 + 3.0, false), Look(0.8, 0.0)];
    let mut n = 0;
    let camera = g.world.resource::<play::Play>().map(|p| (p.camera, p.captain)).ok_or("no play")?;
    for act in acts {
        let mut t = 0.0;
        let from = g.world.get::<Orbit>(camera.0).map_or(0.0, |o| o.yaw);
        if let Put(x, y) = act {
            if let Some(at) = g.world.get_mut::<Transform>(camera.1) { at.translation = Vec3::new(x, y, -0.3) }
        }
        if let Press(k, _) = act { g.input_mut().set(Key(k), true) }
        loop {
            let at = g.world.get::<Transform>(camera.1).map_or(Vec3::ZERO, |t| t.translation);
            let mut done = false;
            match act {
                Go(x, y, fast) => {
                    let d = glam::Vec2::new(x, y) - at.truncate();
                    done = d.length() < 0.7 || t > 20.0;
                    let to = play::heading(d).to_degrees();
                    if let Some(o) = g.world.get_mut::<Orbit>(camera.0) {
                        let turn = (to - o.yaw + 180.0).rem_euclid(360.0) - 180.0;
                        o.yaw += turn * (1.0 - (-3.5 / fps).exp());
                    }
                    g.input_mut().set(Key(K::KeyW), !done);
                    g.input_mut().set(Key(K::ShiftLeft), fast && !done);
                }
                Look(s, by) => {
                    done = t >= s;
                    if let Some(o) = g.world.get_mut::<Orbit>(camera.0) { o.yaw = from + by * land::smooth(0.0, s, t) }
                }
                Press(k, s) => {
                    if t > 0.0 { g.input_mut().set(Key(k), false) }
                    done = t > 0.0 && t >= s;
                }
                Put(..) => done = t > 0.1,
            }
            if done { break }
            g.tick(1.0 / fps);
            t += 1.0 / fps;
            out.write_all(&shooter.shoot(&mut g, &mut r, 1)?).map_err(|e| e.to_string())?;
            n += 1;
            if n % 24 == 0 { eprintln!("{n} frames") }
            if n >= most { return Ok(()) }
        }
    }
    Ok(())
}

/// How long a frame takes with parts of the picture switched off, one at a time: `DRIFTWOOD_BENCH=683x384 driftwood`.
fn bench(size: &str) -> Result<(), String> {
    let (wide, tall) = size.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).ok_or("DRIFTWOOD_BENCH is WIDTHxHEIGHT")?;
    let mut r = hearth_render::Renderer::headless(wide, tall)?;
    let (mut g, land, place) = game();
    dress(&mut g, &mut r, &land, place)?;
    let memory = || std::fs::read_to_string("/proc/self/status").unwrap_or_default().lines().filter(|l| l.starts_with("VmRSS") || l.starts_with("VmHWM")).map(|l| l.split_whitespace().nth(1).and_then(|n| n.parse::<u32>().ok()).unwrap_or(0) / 1024).collect::<Vec<_>>();
    println!("memory (most, now) MB: {:?}", memory());
    for _ in 0..40 { g.tick(1.0 / 60.0) }
    let env = g.world.resource::<Environment>().copied().unwrap_or_default();
    let copies = g.world.resource::<hearth_game::MoreInstanced>().cloned().unwrap_or_default();
    let water = g.world.resource::<hearth_game::MoreWater>().cloned().unwrap_or_default();
    let mut scene = hearth_render::Scene::default();
    for name in ["everything", "no water", "no grass or palms", "no people", "no fog", "nothing extra"] {
        let all = name == "nothing extra";
        let mut e = env;
        if all || name == "no shadows" { e.shadows = false }
        if all || name == "plain sky" { e.sky = Some(Sky { physical: false, clouds: 0.0, zenith: [0.16, 0.34, 0.62], horizon: [0.62, 0.72, 0.80], ground: [0.40, 0.42, 0.42], ..Sky::default() }) }
        if all || name == "no fog" { e.fog = None }
        if all || name == "no finishing" { e.post = Post { ao: 0.0, bloom: 0.0, smooth_edges: false, temporal: false, reflections: 0.0, bounce: 0.0, ..Post::default() } }
        g.world.insert_resource(e);
        let mut water = water.clone();
        if all || name == "no water" { water.0.clear() }
        if name == "plain water" { for w in &mut water.0 { (w.ocean, w.reflections, w.refraction, w.caustics) = (None, 0.0, 0.0, 0.0) } }
        g.world.insert_resource(water);
        g.world.insert_resource(if all || name == "no grass or palms" { hearth_game::MoreInstanced::default() } else { copies.clone() });
        let people = !(all || name == "no people");
        let mut cpu = 0.0;
        let mut total = 0.0;
        for k in 0..26 {
            if k == 6 { r.read_rgba(r.picture())?; (cpu, total) = (0.0, 0.0); }
            let t = std::time::Instant::now();
            g.tick(1.0 / 60.0);
            hearth_game::extract(&g.world, &mut scene);
            if !people { scene.skinned.clear() }
            cpu += t.elapsed().as_secs_f32();
            r.draw_offscreen(&scene)?;
            if k == 25 { r.read_rgba(r.picture())?; }
            total += t.elapsed().as_secs_f32();
        }
        let mut parts = r.gpu_times();
        let sum: f32 = parts.iter().map(|p| p.1).sum();
        parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        let cpus: f32 = r.cpu_times().iter().filter(|p| p.0.starts_with("(processor)")).map(|p| p.1).sum();
        println!("{name}: {:.1} ms a frame; game {:.1}, engine's processor work {cpus:.1}, card {sum:.1}: {}", total * 50.0, cpu * 50.0, parts.iter().take(9).filter(|p| p.1 > 0.15).map(|p| format!("{} {:.1}", p.0, p.1)).collect::<Vec<_>>().join(", "));
    }
    println!("memory (most, now) MB: {:?}", memory());
    Ok(())
}

fn main() -> Result<(), String> {
    if let Some(file) = std::env::var_os("DRIFTWOOD_BAKE") {
        // paints the small laptops' ground: a PNG, to be made data/ground_low.jpg
        let (mut g, land, place) = game();
        g.tick(1.0 / 60.0);
        let rgba = laptop::shaded_ground(&g, &land, &place.palms.concat(), 2048);
        return hearth_render::save_png(std::path::Path::new(&file), &rgba, 2048, 2048);
    }
    if let Ok(size) = std::env::var("DRIFTWOOD_BENCH") {
        return bench(&size);
    }
    if let Ok(size) = std::env::var("DRIFTWOOD_FILM") {
        return film(&size);
    }
    if let Some(folder) = std::env::var_os("DRIFTWOOD_SHOTS") {
        return shots(std::path::Path::new(&folder));
    }
    let (g, land, place) = game();
    let settings = Settings { capture_mouse: true, fullscreen: low(), render_scale: if low() { laptop::start_scale() } else { 1.0 }, upscale: Upscale::Off, ..Settings::default() };
    run(g, settings, move |g, r, _| {
        if let Err(e) = dress(g, r, &land, place) {
            eprintln!("The island couldn't be drawn: {e}");
            std::process::exit(1);
        }
    })
}
