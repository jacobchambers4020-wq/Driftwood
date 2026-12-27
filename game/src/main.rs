//! Driftwood Isle: a third-person open-world pirate RPG, on Hearth Engine.
//!
//! `driftwood` plays it. `DRIFTWOOD_SHOTS=folder driftwood` draws pictures of it there without opening a window.
//! `DRIFTWOOD_LOW=1` draws less finely, for weak graphics cards.

mod body;
mod hud;
mod land;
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

fn low() -> bool {
    std::env::var_os("DRIFTWOOD_LOW").is_some()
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
        post: Post { ao: if low() { 0.0 } else { 0.8 }, smooth_edges: true, temporal: true, bloom: 0.12, saturation: 1.08, reflections: 0.0, ..Post::default() },
        ..Environment::default()
    });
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

fn main() -> Result<(), String> {
    if let Some(folder) = std::env::var_os("DRIFTWOOD_SHOTS") {
        return shots(std::path::Path::new(&folder));
    }
    let (g, land, place) = game();
    let settings = Settings { capture_mouse: true, upscale: if low() { Upscale::Performance } else { Upscale::Off }, ..Settings::default() };
    run(g, settings, move |g, r, _| {
        if let Err(e) = dress(g, r, &land, place) {
            eprintln!("The island couldn't be drawn: {e}");
            std::process::exit(1);
        }
    })
}
