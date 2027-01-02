//! Driftwood Isle: a third-person open-world pirate RPG, on Hearth Engine.
//!
//! `driftwood` plays it. `DRIFTWOOD_SHOTS=folder driftwood` draws pictures of it there without opening a window.
//! `DRIFTWOOD_LOW=1` draws less finely, for weak graphics cards.

mod bench;
mod body;
mod craft;
mod bones;
mod roam;
mod more;
mod beasts;
mod weather;
mod temples;
mod far;
mod fish;
mod hud;
mod isles;
mod land;
mod laptop;
mod place;
mod play;
mod sail;
mod save;
mod sea;
mod settle;
mod ship;
mod sky;
mod towns;
mod south;
mod doom;
mod props;
mod west;
mod sands;
mod arena;
mod outer;
mod camps;
mod wilds;
mod drift;
mod colossus;
mod north;
mod meridian;
mod frost;
mod ice;
#[cfg(test)]
mod tests;
mod story;

use glam::Vec3;
use hearth_game::{run, Environment, Game, Orbit, Settings};
use hearth_render::{Fog, GiVolume, Post, Sky, SunClipmap, Upscale};
use hearth_world::Transform;
use land::Land;
use place::Place;

/// Drawn for a small laptop (Intel's built-in graphics, 4 GB of memory). `DRIFTWOOD_LOW=1` asks for it and `DRIFTWOOD_LOW=0` for
/// the full picture; left to itself, the game goes by the graphics card: built into the processor or one of its own.
pub fn low() -> bool {
    static LOW: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LOW.get_or_init(|| match std::env::var("DRIFTWOOD_LOW") {
        Ok(s) => s != "0",
        Err(_) if cfg!(test) => false,
        Err(_) => {
            let i = wgpu::Instance::default();
            let best = wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() };
            pollster::block_on(i.request_adapter(&best)).is_ok_and(|a| a.get_info().device_type == wgpu::DeviceType::IntegratedGpu)
        }
    })
}

/// Whether only the isle you're on is kept whole (always, but for painting the laptops' ground).
pub fn one_at_a_time() -> bool {
    std::env::var_os("DRIFTWOOD_BAKE").is_none()
}

/// The whole game, except what's drawn (that needs a graphics card: `dress`).
pub fn game() -> (Game, Vec<Land>, Vec<Place>) {
    roam::begin();
    let mut g = Game::new("Driftwood Isle");
    // (the isles are made side by side; a small laptop makes a few at a time, and keeps only the first whole)
    let mut made: Vec<(Land, Place)> = Vec::new();
    let every: Vec<usize> = (0..isles::ISLES.len()).collect();
    for some in every.chunks(if low() { 3 } else { every.len() }) {
        std::thread::scope(|s| {
            let all: Vec<_> = some.iter().map(|&n| s.spawn(move || {
                let l = Land::new(n);
                // (one's made whole: the first, or the one that's being painted)
                let bake = std::env::var("BAKE_ISLE").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let whole = n == if one_at_a_time() { 0 } else { bake };
                wilds::FAR.with(|f| f.set(!whole));
                let p = Place::new(&l);
                (l, if whole { p } else { p.slimmed() })
            })).collect();
            made.extend(all.into_iter().filter_map(|t| t.join().ok()));
        });
    }
    let (lands, places): (Vec<Land>, Vec<Place>) = made.into_iter().unzip();
    for (p, l) in places.iter().zip(&lands) {
        p.solid(&mut g.world, l);
    }
    play::begin(&mut g, &lands, &places);
    if one_at_a_time() {
        place::Here::begin(&mut g.world, &lands);
        g.update.add("arrive", place::arrive);
    }
    roam::ready(&mut g.world);
    drift::ready(&mut g.world);
    colossus::ready(&mut g.world);
    meridian::ready(&mut g.world);
    ice::ready(&mut g.world);
    g.update.add("roam", roam::system);
    g.update.add("sights", place::sights);
    g.update.add("weather", weather::system);
    g.update.add("murk", temples::murk);
    g.update.add("sea", sea::system);
    g.world.insert_resource(Environment {
        sky: Some(Sky { physical: true, clouds: 0.42, ground: [0.40, 0.42, 0.42], ..Sky::default() }),
        fog: Some(Fog { color: [0.50, 0.65, 0.80], density: 0.00030, height_falloff: 0.0022, max: 0.72, sun_glow: 0.35, ..Fog::default() }),
        // (light from all round, from what is really there: the plain sky light draws hard lines across faces)
        // (an average card's share of it all: a middling grid of light, sun shadows 256 m out, and no ray tracing)
        gi: if low() { GiVolume::Off } else { GiVolume::Medium },
        ray_tracing: false,
        wind: [2.2, 0.8, 0.0],
        sun_clipmap: if low() { SunClipmap::Off } else { SunClipmap::High },
        post: Post { ao: if low() { 0.0 } else { 0.8 }, smooth_edges: true, temporal: !low(), bloom: 0.14, saturation: 1.14, contrast: 1.07, warmth: 0.03, reflections: 0.0, bounce: 0.0, ..Post::default() },
        ..Environment::default()
    });
    if low() {
        g.world.insert_resource(Environment {
            // (a plain sky in the real one's colours: the real one took half of a small card's time)
            sky: Some(Sky { physical: false, clouds: 0.0, zenith: [0.13, 0.30, 0.58], horizon: [0.60, 0.72, 0.80], ground: [0.38, 0.40, 0.40], ..Sky::default() }),
            fog: Some(Fog { color: [0.50, 0.65, 0.80], density: 0.00030, height_falloff: 0.0022, max: 0.72, sun_glow: 0.0, ..Fog::default() }),
            wind: [2.2, 0.8, 0.0],
            shadows: false,
            ray_tracing: false,
            simple: true,
            post: Post { ao: 0.0, bloom: 0.0, smooth_edges: false, temporal: false, reflections: 0.0, bounce: 0.0, saturation: 1.08, ..Post::default() },
            ..Environment::default()
        });
    }
    laptop::begin(&mut g.world);
    g.update.add("fineness", laptop::system);
    // (the engine can move the world back under the camera when it's far out; the instances, docks and maps here are in whole-sea
    // places, exact to a quarter of a millimetre at the Wall. Needed, and to be handled, when the map grows past about 15 km)
    g.world.insert_resource(hearth_game::FloatingOrigin { on: false, ..Default::default() });
    g.update.add("the North Sea's ice", ice::system);
    // (last: he takes the captain with him)
    g.update.add("Boro", colossus::system);
    g.update.add("the Meridian", meridian::system);
    g.add_ui("driftwood", hud::layer(&lands));
    (g, lands, places)
}

fn dress(g: &mut Game, r: &mut hearth_render::Renderer, lands: &[Land], places: Vec<Place>) -> Result<(), String> {
    place::draw(places, &mut g.world, r, lands)?;
    play::dress(&mut g.world, r)?;
    arena::dress(&mut g.world, r)?;
    frost::dress(&mut g.world, r, &lands[frost::FROST])?;
    doom::dress(&mut g.world, r, &lands[doom::DOOM])
}

/// Pictures of the game: the start as it's played, then the captain stood about the island.
fn shots(folder: &std::path::Path) -> Result<(), String> {
    let wide = std::env::var("SHOT_WIDTH").ok().and_then(|s| s.parse::<u32>().ok()).unwrap_or(1280);
    let only = std::env::var("SHOT_ONLY").ok();
    let mut r = hearth_render::Renderer::headless(wide, wide * 9 / 16)?;
    let t = std::time::Instant::now();
    let (mut g, lands, places) = game();
    println!("built triangles: {:?}", places.iter().map(|p| p.triangles()).collect::<Vec<_>>());
    let pier = places[0].pier;
    let memory = |when: &str| if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("{when}: {:?} MB (most, now)", std::fs::read_to_string("/proc/self/status").unwrap_or_default().lines().filter(|l| l.starts_with("VmRSS") || l.starts_with("VmHWM")).filter_map(|l| l.split_whitespace().nth(1)?.parse::<u32>().ok()).map(|k| k / 1024).collect::<Vec<_>>()) };
    memory("made");
    dress(&mut g, &mut r, &lands, places)?;
    memory("on the card");
    println!("made in {:.1} s", t.elapsed().as_secs_f32());
    let mut shooter = hearth_game::ui::Shooter::new(&mut r);
    // name, where the captain stands (x, y), which way they and the camera look (degrees, turning left from north), camera
    // pitch and distance, keys held
    let mut views: Vec<(&str, [f32; 2], f32, f32, f32, f32, &str)> = vec![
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
    // on the other isles: (from the isle's own middle)
    for (name, n, at, yaw, look, pitch, far, keys) in [
        ("gullrest", 1usize, [0.0f32, -84.0f32], 0.0, 6.0, 6.0, 5.0, ""),
        ("oldlight", 1, [2.0, 20.0], 0.0, -8.0, -4.0, 5.0, ""),
        ("wall", 0, [130.0, 10.0], -90.0, -84.0, 2.0, 5.0, ""),
        ("cinder", 2, [0.0, -290.0], 0.0, 4.0, -4.0, 5.0, ""),
        ("ashmouth", 2, [3.0, -252.0], 0.0, -6.0, 6.0, 5.0, ""),
        ("kettle", 2, [47.3, 3.6], 46.0, 54.0, 22.0, 6.0, ""),
        ("lantern", 3, [0.4, -108.0], 0.0, 12.0, 8.0, 5.0, ""),
        ("lagoon", 3, [0.4, -40.0], 0.0, 38.0, 10.0, 6.0, ""),
        ("mossport", 4, [0.0, -236.0], 0.0, 8.0, 3.0, 5.0, ""),
        ("temple", 4, [-29.0, 58.0], 0.0, 6.0, 0.0, 6.0, ""),
        ("lookout", 4, [118.0, 17.0], -80.0, -74.0, 6.0, 6.0, ""),
        ("quay", 5, [-670.0, 0.0], -90.0, -80.0, -22.0, 7.0, ""),
        ("climb", 5, [-590.0, 0.0], -90.0, -88.0, -34.0, 6.0, ""),
        ("gate", 5, [-411.0, 0.0], -90.0, -80.0, -3.0, 7.0, ""),
        ("square", 5, [-330.0, 0.0], -90.0, -84.0, -3.0, 7.0, ""),
        ("citadel", 5, [-326.0, 60.0], -90.0, -70.0, -12.0, 10.0, ""),
        ("stair", 5, [-172.0, 0.0], 90.0, 84.0, 10.0, 6.0, ""),
        ("fleet", 5, [-640.0, 0.0], 90.0, 70.0, 4.0, 7.0, ""),
        ("edge", 5, [-405.0, 30.0], 90.0, 80.0, 14.0, 7.0, ""),
        ("docks", 6, [0.0, -262.0], 0.0, 12.0, 0.0, 7.0, ""),
        ("clock", 6, [-4.0, -182.0], 0.0, -8.0, -10.0, 6.0, ""),
        ("exchange", 6, [0.0, 26.0], 0.0, 10.0, -4.0, 7.0, ""),
        ("greatlight", 6, [84.0, -180.0], -90.0, -106.0, -14.0, 7.0, ""),
        ("downs", 7, [0.0, -214.0], 0.0, 6.0, -2.0, 6.0, ""),
        ("mills", 7, [12.0, -20.0], 0.0, 8.0, 0.0, 7.0, ""),
        ("sawtooth", 8, [0.0, -140.0], 0.0, 6.0, -2.0, 6.0, ""),
        ("anchor", 8, [-8.0, 24.0], 0.0, 30.0, 10.0, 7.0, ""),
        ("swamp", 9, [0.4, -118.0], 0.0, 8.0, 4.0, 5.0, ""),
        ("heron", 9, [1.0, 0.0], 0.0, 26.0, 8.0, 6.0, ""),
        // one of each kind of fish folk, either side of the captain
        ("folk", 0, [0.0, -101.0], 180.0, 0.0, 4.0, 4.2, "L"),
        ("ring", 3, [0.6, 19.6], 0.0, 12.0, 2.0, 3.0, ""),
        ("wreckers", 8, [5.6, -106.4], -20.0, -32.0, 2.0, 3.2, ""),
        ("mud", 9, [0.8, -2.4], 0.0, 0.0, 4.0, 3.2, ""),
        ("mixed", 6, [0.4, -177.4], 0.0, 4.0, 2.0, 3.6, ""),
        // the shipyard (Y and the ship's number), your ship at a pier (B), the list of quests (J)
        ("yard0", 6, [0.0, -262.0], 0.0, 0.0, 8.0, 0.0, "Y0"),
        ("yard1", 6, [0.0, -262.0], 0.0, 0.0, 8.0, 0.0, "Y1"),
        ("yard2", 6, [0.0, -262.0], 0.0, 0.0, 8.0, 0.0, "Y2"),
        ("berth", 0, [0.0, pier.0 - 12.0], 180.0, 160.0, 3.0, 7.0, "B1"),
        ("berth2", 3, [0.6, -196.0], 180.0, 154.0, 1.0, 5.0, "B2"),
        ("smacks", 6, [-0.8, -250.0], 60.0, 52.0, 6.0, 4.0, ""),
        ("aboard", 0, [-6.2, pier.0 - 40.5], 0.0, 168.0, 10.0, 6.0, "B1"),
        ("quests", 0, [1.5, -104.0], 0.0, 8.0, 12.0, 5.0, "J"),
        ("letter", 0, [69.0, -109.8], -30.0, 10.0, 34.0, 2.4, ""),
        ("stone", 4, [63.0, -87.8], -30.0, 6.0, 14.0, 3.2, "K"),
        ("wrenboard", 8, [-93.0, -105.8], 30.0, -6.0, 26.0, 2.6, "K"),
        ("treasure", 2, [-129.0, -267.8], 30.0, -8.0, 28.0, 2.6, "K"),
        ("hollow", 10, [0.0, -40.0], 0.0, 10.0, 0.0, 7.0, ""),
        ("shellrow", 10, [0.0, -150.0], 0.0, 0.0, 4.0, 5.0, ""),
        ("ledge", 10, [-3.0, 96.0], 180.0, 180.0, 16.0, 7.0, ""),
        ("moot", 10, [0.0, 8.0], 0.0, -20.0, 0.0, 6.0, ""),
        ("bellfoot", 11, [0.0, -186.0], 0.0, 0.0, -8.0, 6.0, ""),
        ("belltown", 11, [14.0, -24.0], 120.0, 130.0, 2.0, 6.0, ""),
        ("bridge", 11, [-28.0, -8.0], 45.0, 62.0, 4.0, 8.0, ""),
        ("ropes", 11, [-72.0, 72.0], -78.0, -78.0, 6.0, 6.0, ""),
        ("greatbell", 11, [66.0, 84.0], -30.0, -30.0, -6.0, 9.0, ""),
        ("rakers", 12, [0.0, -196.0], 0.0, 0.0, 2.0, 5.0, ""),
        ("pans", 12, [0.0, -84.0], 0.0, 28.0, 20.0, 9.0, ""),
        ("whitehall", 12, [0.0, 128.0], 180.0, 172.0, 22.0, 9.0, ""),
        ("boneair", 13, [-30.0, -180.0], 0.0, -14.0, 10.0, 46.0, ""),
        ("hand", 13, [70.0, 40.0], 0.0, -40.0, 24.0, 26.0, ""),
        ("lesser", 13, [92.0, -92.0], 0.0, -30.0, 8.0, 8.0, ""),
        ("tail", 13, [0.0, -214.0], 0.0, 0.0, -4.0, 5.0, ""),
        ("marrow", 13, [11.0, -76.0], 0.0, 4.0, -4.0, 6.0, ""),
        ("jaws", 13, [-3.0, 88.0], 0.0, 4.0, -8.0, 7.0, ""),
        ("skull", 13, [-34.0, 92.0], 0.0, -38.0, -6.0, 9.0, ""),
        ("cutlass", 14, [0.0, -205.0], 0.0, 0.0, -3.0, 7.0, ""),
        ("cutfort", 14, [14.0, 18.0], 20.0, 20.0, -6.0, 8.0, ""),
        ("cuttown", 14, [4.0, -112.0], 160.0, 160.0, 6.0, 7.0, ""),
        ("shellsea", 15, [40.0, -190.0], 0.0, -20.0, 6.0, 90.0, "H0"),
        ("cutsea", 14, [60.0, -228.0], 15.0, 15.0, -2.0, 12.0, ""),
        ("shellpier", 15, [0.0, -276.0], -8.0, -8.0, -4.0, 8.0, ""),
        ("shelltop", 15, [14.0, 42.0], 150.0, 150.0, 14.0, 8.0, ""),
        ("shellroad", 15, [112.0, -40.0], 160.0, 160.0, 10.0, 8.0, ""),
        ("shellhead", 15, [1.0, -268.0], -80.0, -80.0, -4.0, 9.0, ""),
        ("petal", 16, [0.0, -196.0], 0.0, 0.0, -4.0, 7.0, ""),
        ("petalroad", 16, [-24.0, -10.0], -10.0, -10.0, -10.0, 7.0, ""),
        ("petalpond", 16, [60.0, -32.0], -70.0, -70.0, 8.0, 7.0, ""),
        ("pagoda", 16, [-26.0, 16.0], -24.0, -24.0, -4.0, 8.0, ""),
        ("caps", 17, [0.0, -186.0], 0.0, 0.0, -4.0, 7.0, ""),
        ("oldcap", 17, [2.0, 12.0], 4.0, 4.0, -3.0, 9.0, ""),
        ("capwild", 17, [24.0, -54.0], 50.0, 50.0, -4.0, 7.0, ""),
        ("capup", 17, [4.0, -150.0], -150.0, -150.0, -6.0, 7.0, ""),
        ("falls", 10, [0.0, 103.0], 0.0, 0.0, -8.0, 6.0, ""),
        ("peaks", 18, [0.0, -330.0], 0.0, 0.0, 9.0, 150.0, ""),
        ("peaksea", 18, [330.0, -330.0], 0.0, 42.0, 5.0, 60.0, ""),
        ("peakback", 18, [-60.0, 400.0], 0.0, 186.0, 12.0, 90.0, ""),
        ("crowncourt", 18, [0.0, -40.0], 0.0, 0.0, 2.0, 9.0, ""),
        ("crowncastle", 18, [0.0, -56.0], 0.0, 0.0, -4.0, 30.0, ""),
        ("crownhall", 18, [0.0, 17.0], 0.0, 0.0, 4.0, 6.0, ""),
        ("hero", 18, [-180.0, -128.0], 0.0, -56.0, -9.0, 7.0, ""),
        ("hero2", 18, [-171.0, 146.0], 0.0, -128.0, -4.0, 5.0, ""),
        ("hero3", 18, [170.0, -126.0], 0.0, 52.0, -8.0, 7.0, ""),
        ("fallsup", 18, [150.0, -106.0], 0.0, 60.0, -4.0, 4.0, ""),
        ("fallfoot", 18, [118.0, -118.0], 0.0, 30.0, 2.0, 7.0, ""),
        ("lookeast", 18, [280.0, 128.0], 0.0, -90.0, 3.0, 5.0, ""),
        ("looksouth", 18, [214.0, 102.0], 0.0, 180.0, 3.0, 5.0, ""),
        ("birds1", 18, [22.0, -10.0], 0.0, 0.0, 3.0, 2.2, "P0"),
        ("birds2", 18, [22.0, -10.0], 0.0, 0.0, 3.0, 2.2, "P1"),
        ("crownside", 18, [18.0, -28.0], 0.0, 28.0, 3.0, 9.0, ""),
        ("crownview", 18, [0.0, -52.0], 0.0, 0.0, 28.0, 46.0, ""),
        ("king", 18, [0.4, 31.2], 0.0, 18.0, 4.0, 2.6, ""),
        ("crowndock", 18, [3.0, -172.0], 0.0, 4.0, 6.0, 24.0, ""),
        ("zephyr", 18, [3.0, -148.6], 0.0, -20.0, 4.0, 2.8, ""),
        ("skybridge", 18, [-28.0, 74.0], 0.0, 20.0, 8.0, 14.0, ""),
        ("forgepeak", 18, [-308.0, 38.0], 0.0, -8.0, 14.0, 16.0, ""),
        ("windwatch", 18, [241.0, 122.0], 0.0, -10.0, 9.0, 16.0, ""),
        ("gardenpeak", 18, [95.0, 196.0], 0.0, 0.0, 14.0, 22.0, ""),
        ("redvillage", 18, [-205.0, 132.0], 0.0, 0.0, 14.0, 18.0, ""),
        ("tradepeak", 18, [-75.0, 194.0], 0.0, 4.0, 12.0, 20.0, ""),
        ("harborbluff", 18, [-205.0, -158.0], 0.0, 0.0, 12.0, 20.0, ""),
        ("lanternbluff", 18, [205.0, -160.0], 0.0, 0.0, 12.0, 20.0, ""),
        ("seacave", 18, [-238.0, 214.0], 0.0, 200.0, 4.0, 10.0, ""),
        ("belttop", 18, [0.0, -60.0], 0.0, 180.0, 24.0, 12.0, ""),
        ("starts", 0, [0.0, -101.0], 0.0, 158.0, 3.0, 4.0, "S"),
        ("doomsea", 35, [470.0, -420.0], 0.0, 42.0, 4.0, 70.0, ""),
        ("doompier", 35, [400.0, -190.0], 90.0, 84.0, 6.0, 5.0, ""),
        ("doommarket", 35, [322.0, -190.0], 90.0, 84.0, 9.0, 10.0, ""),
        ("doomwalls", 35, [-196.0, 128.0], 0.0, 4.0, -6.0, 16.0, ""),
        ("doomcourt", 35, [-190.0, 184.0], 0.0, 6.0, 2.0, 14.0, ""),
        ("doomhall", 35, [-190.0, 232.0], 0.0, 0.0, 6.0, 8.0, ""),
        ("doomheights", 35, [-318.0, -98.0], 0.0, 6.0, 2.0, 16.0, ""),
        ("doomoasis", 35, [-44.0, -246.0], 0.0, -10.0, 10.0, 18.0, ""),
        ("doomarch", 35, [66.0, 2.0], 45.0, 50.0, 2.0, 16.0, ""),
        ("doomraiders", 35, [160.0, 206.0], 0.0, 2.0, 5.0, 16.0, ""),
        ("doomoutpost", 35, [340.0, 8.0], 0.0, -4.0, 2.0, 18.0, ""),
        ("doomking", 35, [-190.0, 247.6], 0.0, 4.0, 4.0, 3.2, ""),
        ("doomguards", 35, [-190.0, 177.6], 0.0, 4.0, 4.0, 4.0, ""),
        ("doomgiants", 35, [-322.0, -78.5], 20.0, 24.0, -4.0, 5.0, ""),
        ("doomchief", 35, [-331.0, -43.5], 0.0, 8.0, -6.0, 4.0, ""),
        ("doomfisher", 35, [355.6, -187.0], 90.0, 84.0, 6.0, 3.4, ""),
        ("doomtarsa", 35, [163.0, 250.6], 0.0, 4.0, 2.0, 3.6, ""),
        ("doomsluice", 35, [-29.0, -230.5], 0.0, 8.0, 8.0, 4.0, ""),
        ("doomduct", 35, [150.0, -150.0], 0.0, 20.0, 4.0, 14.0, ""),
        ("kitesea", 19, [120.0, -330.0], 0.0, 18.0, 3.0, 60.0, ""),
        ("kitetown", 19, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("nestsea", 20, [120.0, -330.0], 0.0, 18.0, 3.0, 60.0, ""),
        ("nesttown", 20, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("coppersea", 21, [120.0, -330.0], 0.0, 18.0, 3.0, 60.0, ""),
        ("coppertown", 21, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("drumsea", 22, [120.0, -330.0], 0.0, 18.0, 3.0, 60.0, ""),
        ("drumtown", 22, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("thistlesea", 23, [120.0, -330.0], 0.0, 18.0, 3.0, 60.0, ""),
        ("thistletown", 23, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("thundersea", 24, [120.0, -330.0], 0.0, 18.0, 3.0, 60.0, ""),
        ("thundertown", 24, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("kitehill", 19, [-66.0, 34.0], 0.0, 0.0, 2.0, 14.0, ""),
        ("kiterock", 19, [-36.0, 40.0], 0.0, -62.0, -6.0, 6.0, ""),
        ("nestup", 20, [16.0, 28.0], 0.0, 40.0, 8.0, 12.0, ""),
        ("nestfoot", 20, [10.0, -10.0], 0.0, 8.0, -16.0, 10.0, ""),
        ("copperpit", 21, [0.0, -56.0], 0.0, 0.0, 12.0, 14.0, ""),
        ("drumstage", 22, [0.0, 20.0], 0.0, 0.0, 6.0, 14.0, ""),
        ("clock", 23, [16.0, 66.0], 0.0, -8.0, -12.0, 9.0, ""),
        ("rods", 24, [-10.0, 56.0], 0.0, 0.0, -5.0, 7.0, ""),
        ("skyfar", 18, [-420.0, -560.0], 0.0, -37.0, 1.5, 8.0, "D14"),
        ("skyunder", 18, [-130.0, -330.0], 0.0, -21.0, 1.0, 5.0, "D14"),
        ("skyboil", 18, [-11.0, -20.0], 0.0, -28.0, 9.0, 8.0, "D4.5"),
        ("sky_court", 18, [0.0, -30.0], 0.0, 0.0, 6.0, 9.0, "D30"),
        ("sky_well", 18, [-13.0, -13.0], 0.0, -45.0, 16.0, 9.0, "D14"),
        ("sky_side", 18, [40.0, -9.0], 0.0, 62.0, 12.0, 10.0, "D30"),
        ("sky_gate", 18, [0.0, -40.0], 0.0, 180.0, 4.0, 8.0, "D30"),
        ("sky_isle", 18, [-86.0, 30.0], 0.0, -112.0, 12.0, 10.0, "D30"),
        ("kitefarm", 19, [150.0, -52.0], 0.0, 20.0, 12.0, 10.0, ""),
        ("nestfarm", 20, [42.0, -80.0], 0.0, 0.0, 12.0, 10.0, ""),
        ("copperlake", 21, [-14.0, 6.0], 0.0, -20.0, 10.0, 12.0, ""),
        ("drumstage2", 22, [0.0, 12.0], 0.0, 0.0, 9.0, 10.0, ""),
        ("thistlehill", 23, [30.0, 62.0], 0.0, 18.0, 2.0, 9.0, ""),
        ("thunderfarm", 24, [103.0, -49.0], 0.0, 16.0, 9.0, 9.0, ""),
        ("canopy", 20, [14.0, 50.0], 0.0, 60.0, 8.0, 9.0, ""),
        ("rookery", 24, [100.0, 34.0], 0.0, 0.0, 6.0, 10.0, ""),
        ("larksea", 25, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("larktown", 25, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("larksee", 25, [-10.0, 40.0], 0.0, 0.0, 6.0, 12.0, ""),
        ("glasssea", 26, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("glasstown", 26, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("glasssee", 26, [8.0, 14.0], 0.0, 0.0, 6.0, 12.0, ""),
        ("steamsea", 27, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("steamtown", 27, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("steamsee", 27, [52.0, -40.0], 0.0, 0.0, 6.0, 12.0, ""),
        ("canesea", 28, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("canetown", 28, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("canesee", 28, [1.0, 2.0], 0.0, 0.0, 6.0, 12.0, ""),
        ("stillsea", 29, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("stilltown", 29, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("stillsee", 29, [0.0, 44.0], 0.0, 0.0, 6.0, 12.0, ""),
        ("waxsea", 30, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("waxtown", 30, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("waxsee", 30, [0.0, 40.0], 0.0, 0.0, 6.0, 12.0, ""),
        ("loftsea", 31, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("lofttown", 31, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("loftsee", 31, [0.0, 40.0], 0.0, 0.0, 6.0, 12.0, ""),
        ("rustsea", 32, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("rusttown", 32, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("rustsee", 32, [0.0, 34.0], 0.0, 0.0, 6.0, 12.0, ""),
        ("magpiesea", 33, [120.0, -340.0], 0.0, 16.0, 3.0, 40.0, ""),
        ("magpietown", 33, [0.0, -178.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("magpiesee", 33, [0.0, 10.0], 0.0, 0.0, 6.0, 12.0, ""),
("camp0", 0, [68.0, -10.0], 0.0, -55.5, 24.0, 30.0, ""),
        ("camp4", 4, [94.0, -170.0], 0.0, -103.7, 24.0, 30.0, ""),
        ("camp13", 13, [-60.0, -13.0], 0.0, 110.0, 24.0, 30.0, ""),
        ("camp17", 17, [60.0, -60.0], 0.0, -86.4, 24.0, 30.0, ""),
        ("base6", 6, [-118.0, -76.0], 0.0, 131.5, 34.0, 78.0, ""),
        ("base7", 7, [104.0, -142.0], 0.0, -76.1, 34.0, 78.0, ""),
        ("base12", 12, [100.0, 118.0], 0.0, -70.0, 34.0, 78.0, ""),
        ("camp8", 8, [50.0, -94.0], 0.0, -115.0, 24.0, 30.0, ""),
        ("camp9", 9, [36.0, -156.0], 0.0, -70.0, 24.0, 30.0, ""),
        ("base19", 19, [72.0, -96.0], 0.0, -62.6, 34.0, 78.0, ""),
        ("base24", 24, [96.0, -108.0], 0.0, -77.0, 34.0, 78.0, ""),
        ("base27", 27, [126.0, -66.0], 0.0, -97.4, 34.0, 78.0, ""),
        ("base26", 26, [150.0, -78.0], 0.0, -80.9, 34.0, 78.0, ""),
        ("camp28", 28, [-44.0, -38.0], 0.0, 124.0, 24.0, 30.0, ""),
        ("camp32", 32, [38.0, -76.0], 0.0, -61.3, 24.0, 30.0, ""),
        ("camp30", 30, [52.0, -50.0], 0.0, -70.0, 24.0, 30.0, ""),
        ("camp29", 29, [36.0, 60.0], 0.0, -70.0, 24.0, 30.0, ""),
        ("camp25", 25, [48.0, -114.0], 0.0, -84.0, 24.0, 30.0, ""),
        ("hulk13", 34, [44.0, 18.0], 0.0, -70.0, 24.0, 9.0, ""),
        ("wreckshops", 34, [0.0, -74.0], 0.0, 28.0, 8.0, 9.0, ""),
        ("wreckshop2", 34, [2.0, -42.0], 0.0, -70.0, 6.0, 7.0, ""),
        ("loftshops", 31, [0.0, -166.0], 0.0, 30.0, 8.0, 9.0, ""),
        ("cutshops", 14, [0.0, -166.0], 0.0, 25.0, 8.0, 9.0, ""),
        ("camppost", 28, [-28.0, -52.0], 0.0, 40.0, 4.0, 5.0, ""),
        ("wrecksea", 34, [120.0, -260.0], 0.0, 26.0, 8.0, 40.0, ""),
        ("wrecktop", 34, [0.0, 0.0], 0.0, 20.0, 42.0, 190.0, ""),
        ("wreckin", 34, [0.0, -96.0], 0.0, 0.0, 8.0, 14.0, ""),
        ("wreckgreat", 34, [20.0, 2.0], 0.0, 20.0, 4.0, 16.0, ""),
        ("glassroad", 26, [0.0, -124.0], 0.0, 0.0, 14.0, 24.0, ""),
        ("larkfront", 25, [44.0, -200.0], 0.0, 40.0, 10.0, 24.0, ""),
        ("steamhall", 27, [-6.0, -146.0], 0.0, 80.0, 8.0, 18.0, ""),
("ham0", 0, [332.5, 303.9], 0.0, 6.2, 6.0, 9.0, ""),
        ("wild0", 0, [239.5, 147.0], 0.0, -39.6, 4.0, 9.0, ""),
        ("ham4", 4, [-589.5, 703.6], 0.0, -133.1, 6.0, 9.0, ""),
        ("wild4", 4, [-608.9, 198.1], 0.0, 58.1, 4.0, 9.0, ""),
        ("ham7", 7, [240.0, 253.3], 0.0, -10.8, 6.0, 9.0, ""),
        ("wild7", 7, [240.0, 48.3], 0.0, 4.3, 4.0, 9.0, ""),
        ("ham13", 13, [-3.5, 476.7], 0.0, -17.8, 6.0, 9.0, ""),
        ("wild13", 13, [-19.5, 322.9], 0.0, 19.1, 4.0, 9.0, ""),
        ("ham16", 16, [-340.5, 251.5], 0.0, 54.3, 6.0, 9.0, ""),
        ("wild16", 16, [-260.5, 27.5], 0.0, 15.0, 4.0, 9.0, ""),
        ("ham24", 24, [430.8, 217.2], 0.0, 18.5, 6.0, 9.0, ""),
        ("wild24", 24, [302.1, 41.9], 0.0, -33.9, 4.0, 9.0, ""),
        ("ham29", 29, [125.2, 413.6], 0.0, -63.4, 6.0, 9.0, ""),
        ("wild29", 29, [30.5, 280.5], 0.0, -8.5, 4.0, 9.0, ""),
        ("ham32", 32, [11.3, 448.5], 0.0, 11.9, 6.0, 9.0, ""),
        ("wild32", 32, [8.0, 271.1], 0.0, 21.3, 4.0, 9.0, ""),
        ("steampools", 27, [22.0, 74.0], 0.0, 70.0, 16.0, 16.0, ""),
        ("steamstep", 27, [80.0, 6.0], 0.0, 40.0, 10.0, 16.0, ""),
        ("stillbird", 29, [6.0, 60.0], 0.0, 4.0, -10.0, 12.0, ""),
        ("canewood", 28, [60.0, -30.0], 0.0, 30.0, 4.0, 10.0, ""),
        ("glassgarden", 26, [-24.0, 24.0], 0.0, 40.0, 8.0, 9.0, ""),
        ("waxfield", 30, [-40.0, -30.0], 0.0, 20.0, 6.0, 8.0, ""),
        ("rusthill", 32, [-60.0, 20.0], 0.0, -40.0, 6.0, 9.0, ""),
        ("larkrock", 25, [-118.0, 20.0], 0.0, -60.0, 8.0, 10.0, ""),
        ("eastmap", 0, [1.5, -104.0], 0.0, 8.0, 12.0, 5.0, "M"),
        ("southmap", 18, [0.0, -140.0], 0.0, 8.0, 12.0, 5.0, "M"),
        ("look45", 45, [0.0, 54.0], 0.0, 12.0, 8.0, 14.0, ""),
        ("look46", 46, [0.0, 38.0], 0.0, 12.0, 8.0, 14.0, ""),
        ("look47", 47, [0.0, 20.0], 0.0, 12.0, 8.0, 14.0, ""),
        ("look48", 48, [0.0, 38.0], 0.0, 12.0, 8.0, 14.0, ""),
        ("look49", 49, [0.0, 46.0], 0.0, 12.0, 8.0, 14.0, ""),
        ("look50", 50, [0.0, 66.0], 0.0, 12.0, 8.0, 14.0, ""),
        ("look51", 51, [0.0, 38.0], 0.0, 12.0, 8.0, 14.0, ""),
        ("look38", 38, [0.0, 30.0], 0.0, 12.0, 8.0, 14.0, ""),
        ("northmap", 52, [0.0, -262.0], 0.0, 8.0, 12.0, 5.0, "M"),
        ("fr_dock", 52, [1.0, -268.0], 0.0, 4.0, 7.0, 8.0, ""), ("fr_ember", 52, [8.0, -196.0], 0.0, 14.0, 7.0, 7.0, ""), ("fr_rime", 52, [-286.0, 45.0], 0.0, -82.0, 8.0, 7.0, ""), ("fr_hollow", 52, [284.0, 50.0], 0.0, 24.0, -4.0, 8.0, ""), ("fr_stair", 52, [240.0, 90.0], 0.0, -32.0, 2.0, 8.0, ""),
        ("fr_lodge", 52, [176.0, 234.0], 0.0, 20.0, 8.0, 8.0, ""), ("fr_over", 52, [30.0, -150.0], 0.0, 0.0, 30.0, 330.0, ""), ("fr_wood", 52, [60.0, -92.0], 0.0, -40.0, 10.0, 12.0, ""),
        ("look53", 53, [-3.0, 47.0], 0.0, -8.0, 4.0, 7.0, ""), ("look54", 54, [0.0, 66.0], 0.0, 10.0, 4.0, 7.0, ""), ("look55", 55, [-4.0, 52.0], 0.0, 0.0, 6.0, 7.0, ""), ("look56", 56, [-6.0, 60.0], 0.0, -10.0, 6.0, 7.0, ""), ("look57", 57, [0.0, 48.0], 0.0, 14.0, 4.0, 7.0, ""), ("look58", 58, [0.0, 62.0], 0.0, 0.0, -8.0, 7.0, ""), ("look59", 59, [8.0, 72.0], 0.0, 10.0, 0.0, 7.0, ""), ("look60", 60, [-4.0, 38.0], 0.0, -10.0, -4.0, 7.0, ""), ("look61", 61, [3.0, 56.0], 0.0, 6.0, 8.0, 7.0, ""), ("look62", 62, [3.0, 52.0], 0.0, 6.0, 4.0, 7.0, ""), ("look63", 63, [0.0, 20.0], 0.0, 0.0, -2.0, 7.0, ""), ("look64", 64, [-3.0, 46.0], 0.0, -4.0, -4.0, 7.0, ""), ("look65", 65, [0.0, 64.0], 0.0, 8.0, 2.0, 7.0, ""), ("look66", 66, [3.0, 8.0], 0.0, 4.0, -2.0, 7.0, ""), ("look67", 67, [-3.0, 26.0], 0.0, -4.0, 2.0, 7.0, ""), ("look68", 68, [3.0, 44.0], 0.0, 6.0, 0.0, 7.0, ""),
        ("fr_stair2", 52, [172.0, 236.0], 0.0, 200.0, 6.0, 8.0, ""), ("fr_lamp", 52, [15.3, -200.4], 0.0, -40.0, 4.0, 2.2, ""), ("fr_smith", 52, [205.0, 65.8], 0.0, 40.0, 4.0, 2.2, ""), ("fr_edda", 52, [-19.0, -205.2], 0.0, 40.0, 4.0, 2.2, ""), ("bears1", 52, [24.0, -196.0], 0.0, 0.0, 2.0, 2.2, "P2"), ("fr_skarn", 52, [-287.2, 46.4], 0.0, -45.0, 4.0, 2.2, ""),
        ("westmap", 44, [0.0, -140.0], 0.0, 8.0, 12.0, 5.0, "M"),
        ("farribs", 13, [0.0, -222.0], 0.0, 30.0, -4.0, 9.0, ""),
        // choosing a trade (C), the workbench (G) and designing at it (V), at the wheel (H, and the way out from the pier), and
        // coming alongside (N)
        ("class", 0, [0.0, -101.0], 0.0, 158.0, 3.0, 4.0, "C"),
        ("bench", 0, [0.0, 0.0], 0.0, 0.0, 14.0, 4.6, "G"),
        ("bench6", 6, [0.0, 0.0], 0.0, 0.0, 14.0, 4.6, "G"),
        ("timber", 0, [1.0, 0.0], 0.0, 0.0, 14.0, 3.6, "G"),
        ("canvas", 0, [5.0, 0.0], 0.0, 0.0, 14.0, 3.6, "G"),
        ("iron", 0, [7.0, 0.0], 0.0, 0.0, 14.0, 3.6, "G"),
        ("design", 0, [0.0, pier.0], 0.0, 0.0, 8.0, 0.0, "V0"),
        ("helm", 0, [0.0, -190.0], 0.0, 200.0, 13.0, 25.0, "H0"),
        ("helm1", 0, [0.0, -190.0], 0.0, 150.0, 12.0, 42.0, "H1"),
        ("helm2", 5, [0.0, -190.0], 0.0, 60.0, 10.0, 60.0, "H2"),
        ("wheel", 0, [0.0, -190.0], 0.0, 190.0, 8.0, 14.0, "H1"),
        ("wake", 2, [0.0, -190.0], 0.0, 176.0, 40.0, 60.0, "H1"),
        ("ice0", 52, [0.0, -262.0], 0.0, -14.0, 7.0, 46.0, "H1"), ("ice1", 52, [0.0, -262.0], 0.0, -16.0, 7.0, 46.0, "H2"), ("ice2", 52, [0.0, -262.0], 0.0, 20.0, 26.0, 90.0, "H1"), ("ice3", 52, [0.0, -262.0], 0.0, -20.0, 5.0, 40.0, "H0"),
        ("crossing", 0, [0.0, -190.0], 0.0, 24.0, 7.0, 30.0, "H0"),
        ("rough", 0, [0.0, -190.0], 0.0, 62.0, 7.0, 50.0, "H1"),
        ("calmed", 0, [0.0, -190.0], 0.0, 62.0, 7.0, 50.0, "H1"),
        ("megalodon", 0, [0.0, -190.0], 0.0, 25.0, 6.0, 40.0, "H1"),
        ("kraken", 0, [0.0, -190.0], 0.0, 35.0, 8.0, 46.0, "H1"),
        ("snake", 0, [0.0, -190.0], 0.0, 130.0, 5.0, 26.0, "H1"),
        ("crab", 0, [0.0, -190.0], 0.0, 40.0, 8.0, 44.0, "H1"),
        ("charmed", 0, [0.0, -190.0], 0.0, -50.0, 9.0, 56.0, "H1"),
        ("charttable", 6, [0.0, -190.0], 0.0, 45.0, 26.0, 3.6, "A1"),
        ("choir", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"),
        ("aerie", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("drum", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("glass", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("reeds", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("lion", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("kings", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("azure", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("jars", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("longhall", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("icevault", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("tusks", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("forge", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("inforge", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("inlion", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"), ("inhall", 0, [0.0, -190.0], 0.0, 14.0, 8.0, 6.0, "D"),
        ("steps", 0, [0.0, -190.0], 0.0, 16.0, 8.0, 6.0, "D"),
        ("mouth", 0, [0.0, -190.0], 0.0, 16.0, 7.0, 6.0, "D"),
        ("nave", 0, [0.0, -190.0], 0.0, 8.0, 9.0, 5.0, "D"),
        ("hands", 0, [0.0, -190.0], 0.0, 14.0, 7.0, 6.0, "D"),
        ("innave", 0, [0.0, -190.0], 0.0, 18.0, 10.0, 4.0, "D"),
        ("inchoir", 0, [0.0, -190.0], 0.0, 22.0, 10.0, 3.0, "D"),
        ("overit", 0, [0.0, -190.0], 0.0, 10.0, 34.0, 9.0, "D"),
        ("looking", 0, [0.0, -190.0], 0.0, 12.0, 8.0, 4.0, "D"),
        ("belt", 0, [0.0, -190.0], 0.0, 40.0, 7.0, 50.0, "H1"),
        ("wildfair", 0, [0.0, -190.0], 0.0, 62.0, 7.0, 50.0, "H1"),
        ("squall", 0, [0.0, -190.0], 0.0, 62.0, 7.0, 50.0, "H1"),
        ("storm", 0, [0.0, -190.0], 0.0, 150.0, 7.0, 50.0, "H1"),
        ("fogbank", 0, [0.0, -190.0], 0.0, 150.0, 7.0, 50.0, "H1"),
        ("moor", 3, [0.0, -190.0], 0.0, 12.0, 14.0, 42.0, "N1"),
        ("anchored", 0, [0.0, -190.0], 0.0, 120.0, 10.0, 6.0, "A1"),
        // fishing: waiting, a bite, winding it in, what's caught (F), and a shark (Q)
        ("cast", 0, [0.0, pier.0], 0.0, 34.0, 12.0, 4.4, "F0"),
        ("bite", 3, [0.0, -190.0], 0.0, 12.0, 14.0, 3.0, "F1"),
        ("reel", 6, [0.0, -250.0], 0.0, 40.0, 8.0, 4.4, "F2"),
        ("caught", 10, [0.0, -170.0], 0.0, 128.0, 2.0, 3.6, "F3"),
        ("caught2", 0, [0.0, pier.0], 0.0, 128.0, 2.0, 4.4, "F4"),
        ("shoal", 10, [0.0, -170.0], 0.0, 10.0, 34.0, 3.4, "F5"),
        ("shark", 0, [168.0, -128.0], -90.0, -78.0, 9.0, 3.6, "Q"),
        ("chart", 0, [1.5, -104.0], 0.0, 8.0, 12.0, 5.0, "M"),
        ("ferry", 0, [0.0, pier.0 - 30.0], 0.0, 8.0, 12.0, 5.0, "e"),
        ("tide", 3, [0.0, -150.0], 0.0, 8.0, 12.0, 5.0, "m"),
        ("concordmap", 5, [-330.0, 0.0], 0.0, 8.0, 12.0, 5.0, "m"),
    ] {
        let mid = isles::ISLES[n].at();
        views.push((name, [at[0] + mid.x, at[1] + mid.y], yaw, look, pitch, far, keys));
    }
    let wants = |name: &str| only.as_ref().is_none_or(|o| o.split(',').any(|s| s == name));
    // every isle from up in the air (`air0` and on)
    for n in 0..isles::ISLES.len() {
        let i = &isles::ISLES[n];
        let far = i.span() * if n == 5 { 0.75 } else if n == 34 { 0.70 } else if n == 15 { 1.0 } else if i.wild().is_some() { 0.86 } else { 0.80 };
        views.push((Box::leak(format!("air{n}").into_boxed_str()), i.middle().into(), 0.0, 22.0, 46.0, far, ""));
    }
    // the West Sea's others: from the sea, the village, what's in the middle, and up over both
    for (n, i) in isles::ISLES.iter().enumerate().skip(36) {
        let m = i.home;
        let end = if n == 37 { glam::Vec2::new(4.0, -64.0) } else { i.roads[0][i.roads[0].len() - 2].truncate() };
        for (k, at, turn, pitch, far) in [("ring", if n == 44 { glam::Vec2::new(0.0, 10.0) } else { glam::Vec2::new(0.0, -120.0) }, 0.0, 3.0, 6.0), ("stand", if n == 44 { glam::Vec2::new(103.6, 16.2) } else { glam::Vec2::new(0.0, -120.0) }, 75.0, 14.0, 5.0), ("duel", if n == 44 { glam::Vec2::new(-24.0, 58.6) } else { glam::Vec2::new(0.0, -120.0) }, 28.0, 4.0, 3.4), ("win", if n == 44 { glam::Vec2::new(23.0, 61.0) } else { glam::Vec2::new(0.0, -120.0) }, -25.0, 2.0, 3.4), ("yard", if n == 36 { glam::Vec2::new(0.0, 22.0) } else if n == 37 { glam::Vec2::new(0.0, 74.0) } else if n == 43 { glam::Vec2::new(0.0, -60.0) } else { glam::Vec2::new(3.0, -150.0) }, 20.0, 6.0, 5.0), ("sea", glam::Vec2::new(60.0, -330.0), 14.0f32, 1.0f32, 4.0f32), ("town", glam::Vec2::new(3.0, -182.0), 2.0, 7.0, 4.5), ("mid", end, 0.0, 2.0, 5.0), ("over", glam::Vec2::new(0.0, -110.0), 8.0, 24.0, 90.0)] { views.push((Box::leak(format!("{k}{n}").into_boxed_str()), (m + at).into(), turn, turn, pitch, far, "")) }
    }
    views.push(("airtemple", drift::first().into(), 0.0, 22.0, 30.0, 190.0, ""));
    // Old Boro: where the captain is on him (or by him), and the way they're looking from his
    let on_boro: [(&str, [f32; 3], f32, f32, f32, Option<f32>); 14] = [
        ("boro_sea", [330.0, 430.0, -0.3], 130.0, 3.0, 10.0, None), ("boro_side", [420.0, -40.0, -0.3], 92.0, 3.0, 11.0, None), ("boro_air", [0.0, 20.0, 163.0], 142.0, 20.0, 520.0, None), ("boro_over", [0.0, -20.0, 163.0], 160.0, 42.0, 210.0, None),
        ("boro_temple", [2.0, -74.0, 162.4], 183.0, -3.0, 12.0, None), ("boro_dress", [235.0, 60.0, 90.0], 100.0, -3.0, 20.0, None), ("boro_face", [70.0, 440.0, 190.0], 168.0, 4.0, 24.0, None),
        ("boro_street", [0.6, 50.0, 162.0], 176.0, 9.0, 7.0, None), ("boro_square", [4.0, -2.0, 162.4], 170.0, 12.0, 11.0, None), ("boro_homes", [-4.0, -66.0, 162.0], -24.0, 12.0, 12.0, None), ("boro_head", [1.0, 146.0, 198.7], 8.0, 14.0, 9.0, None), ("boro_back", [0.0, 158.0, 198.7], 176.0, 20.0, 10.0, None),
        ("boro_trunk", [14.0, 284.0, 0.4], 150.0, 2.0, 210.0, Some(0.30)), ("boro_stair", [0.0, 66.0, 168.0], -8.0, 10.0, 9.0, None),
    ];
    for v in &on_boro {
        let m = colossus::first();
        let q = m.transform_point3(Vec3::from(v.1));
        views.push((v.0, [q.x, q.y], 0.0, v.2 + m.to_scale_rotation_translation().1.to_euler(glam::EulerRot::ZYX).0.to_degrees(), v.3, v.4, "E"));
    }
    // the Meridian, the same way
    let on_her: [(&str, [f32; 3], f32, f32, f32, bool); 12] = [
        ("mer_air", [0.0, 20.0, 60.0], 138.0, 22.0, 560.0, false), ("mer_sea", [330.0, 420.0, -0.3], 142.0, 2.5, 10.0, false), ("mer_stern", [60.0, -560.0, -0.3], 6.0, 2.5, 12.0, false), ("mer_bay", [25.0, -240.0, 4.2], 12.0, 6.0, 8.0, false), ("mer_deck", [-3.0, -150.0, 27.1], -4.0, 4.0, 9.0, false),
        ("mer_helm", [0.0, -31.0, 43.1], 0.0, 2.0, 8.0, false), ("mer_bow", [6.0, 130.0, 27.1], -6.0, 8.0, 10.0, false), ("mer_lane", [52.5, 112.0, 30.1], 176.0, -6.0, 8.0, false), ("mer_pad", [18.0, -214.0, 27.1], 28.0, 0.0, 10.0, false), ("mer_side", [190.0, 150.0, 30.0], 126.0, 4.0, 40.0, false), ("mer_up", [30.0, 120.0, 110.0], 172.0, 10.0, 60.0, false), ("mer_fast", [0.0, 60.0, 60.0], 210.0, 14.0, 480.0, true),
    ];
    for v in &on_her {
        let m = meridian::lies();
        let q = m.transform_point3(Vec3::from(v.1));
        views.push((v.0, [q.x, q.y], 0.0, v.2 + m.to_scale_rotation_translation().1.to_euler(glam::EulerRot::ZYX).0.to_degrees(), v.3, v.4, "E"));
    }
    for (name, at, yaw, look, pitch, far, keys) in views {
        if !wants(name) {
            continue;
        }
        use hearth_game::Control::Key;
        use winit::keyboard::KeyCode as K;
        let (captain, camera) = g.world.resource::<play::Play>().map(|p| (p.captain, p.camera)).ok_or("no play")?;
        let n = isles::nearest(at.into());
        let ground = lands[n].at(glam::Vec2::from(at) - isles::ISLES[n].at());
        let deck = at[0].abs() < 2.0 && at[1] < pier.0 || name == "lantern" || name == "fr_dock" || ["lagoon", "quay", "docks", "swamp", "heron", "ring", "mud", "hollow", "moot", "yard0", "yard1", "yard2", "berth2", "smacks"].contains(&name);
        let ground = if deck { place::DECK } else { ground };
        if let Some(t) = g.world.get_mut::<Transform>(captain) {
            t.translation = Vec3::new(at[0], at[1], if name == "stand44" { arena::FIRST + 30.0 * 0.9 + 1.2 } else if name == "canopy" { south::CANOPY + 1.0 } else if name == "drumstage2" { place::DECK + 1.0 } else if name == "aboard" { 3.2 } else if name == "airtemple" { drift::HIGH } else if name.starts_with("air") && name != "air5" { ground.clamp(-1.0, 30.0) + 1.0 } else if name == "crownhall" || name == "king" || name == "doomhall" { ground + 2.0 } else { ground.max(-1.0) + 1.0 });
        }
        if let Some(p) = g.world.resource_mut::<play::Play>() {
            p.yaw = yaw.to_radians();
        }
        let aim = |g: &mut Game| if let Some(o) = g.world.get_mut::<Orbit>(camera) {
            // (from up in the air, walls or no walls)
            if far > 20.0 && at[1] != -340.0 { (o.keep_clear, o.max_distance) = (false, 2000.0) } else { (o.keep_clear, o.max_distance) = (true, 10.0) }
            (o.yaw, o.pitch, o.distance) = (look, pitch, far)
        };
        if !keys.contains('Y') { aim(&mut g) }
        let hold = |g: &mut Game, on: bool, what: &str| {
            for (c, k) in [('w', K::KeyW), ('s', K::ShiftLeft), ('j', K::Space), ('e', K::KeyE), ('m', K::Tab), ('f', K::KeyF)] {
                if what.contains(c) { g.input_mut().set(Key(k), on) }
            }
        };
        if keys.contains('K') || keys.contains('J') {
            if let Some(p) = g.world.resource_mut::<play::Play>() {
                for f in ["manifest", "ship", "timber", "bread", "wren", "king", "stone1"] { p.story.note(f) }
                (1..=18).for_each(|n| p.story.note(&format!("bottle{n}")));
                p.story.news = None;
                p.journal = keys.contains('J');
            }
        }
        if let Some(k) = keys.strip_prefix(['Y', 'B']).and_then(|k| k.parse::<usize>().ok()) {
            let looks = [[0, 7, 4, 0, 2, 3, 2, 3, 1, 3, 0], [1, 1, 3, 3, 2, 0, 0, 1, 0, 2, 7], [2, 3, 0, 0, 3, 5, 1, 2, 0, 10, 3]];
            if let Some(s) = g.world.resource_mut::<ship::Ship>() {
                (s.design, s.trial) = (ship::Design(looks[k]), ship::Design(looks[k]));
                (s.owned, s.lies) = (keys.starts_with('B'), ship::Lies::Pier(n));
            }
            // (her decks have to be there before anybody stands on them)
            ship::system(&mut g.world);
            if keys.starts_with('Y') {
                if let Some(p) = g.world.resource_mut::<play::Play>() { p.story.flags.insert("yard".into()); }
            }
        }
        if keys.contains('L') {
            let row: Vec<_> = g.world.resource_mut::<play::Play>().map(|p| {
                let kinds = [story::Kin::Reef, story::Kin::Shark, story::Kin::Octopus, story::Kin::Angler, story::Kin::Eel, story::Kin::Puffer];
                kinds.iter().zip([-3.5f32, -2.35, -1.15, 1.15, 2.35, 3.5]).filter_map(|(k, x)| {
                    let q = p.people.iter_mut().find(|q| q.who.kin() == *k)?;
                    let to = glam::Vec2::new(x * 0.92 + at[0], at[1] + 0.35 - x.abs() * 0.22);
                    q.at = lands[0].on(to);
                    (q.home, q.yaw) = (std::f32::consts::PI + x * 0.06, std::f32::consts::PI);
                    Some((q.root, q.at))
                }).collect()
            }).unwrap_or_default();
            for (e, to) in row {
                if let Some(t) = g.world.get_mut::<Transform>(e) { t.translation = to }
            }
        }
        if let Some(k) = keys.strip_prefix('F').and_then(|k| k.parse::<usize>().ok()) {
            let face = |g: &mut Game| {
                for _ in 0..20 { g.tick(1.0 / 60.0) }
                // (what's solid is only lent to the world while its systems run)
                g.world.insert_resource(std::mem::take(&mut g.physics));
                let spot = fish::stand(&g.world, n, k == 5);
                if let Some(p) = g.world.remove_resource() { g.physics = p }
                let Some((feet, turn)) = spot else { return println!("nowhere to fish") };
                if let Some(t) = g.world.get_mut::<Transform>(captain) { t.translation = feet + Vec3::Z * play::MIDDLE }
                if let Some(o) = g.world.get_mut::<Orbit>(camera) { o.yaw = turn.to_degrees() }
                for _ in 0..20 { g.tick(1.0 / 60.0) }
            };
            face(&mut g);
            face(&mut g);
            let turn = g.world.get::<Orbit>(camera).map_or(0.0, |o| o.yaw);
            if k == 5 {
                if let Some(p) = g.world.resource_mut::<play::Play>() { p.yaw = turn.to_radians() }
            } else {
                hold(&mut g, true, "f");
                g.tick(1.0 / 60.0);
                hold(&mut g, false, "f");
                for _ in 0..90 { g.tick(1.0 / 60.0) }
                let line = match k {
                    0 => fish::Line::Wait { left: 90.0, nudge: 90.0 },
                    1 => fish::Line::Bite { left: 9.0 },
                    2 => fish::Line::Reel { kind: 2, kg: 2.8, off: 0.62, strain: 0.3, runs: false, turn: 9.0 },
                    3 => fish::Line::Show { kind: 2, kg: 3.1, best: false, t: 0.6 },
                    _ => fish::Line::Show { kind: 5, kg: 47.0, best: false, t: 0.6 },
                };
                fish::stage(&mut g.world, line);
                for _ in 0..24 { g.tick(1.0 / 60.0) }
            }
            // (`look` is measured from the way they're facing)
            if let Some(o) = g.world.get_mut::<Orbit>(camera) { o.yaw = turn + look }
        }
        if keys == "Q" {
            for _ in 0..4 { g.tick(1.0 / 60.0) }
            fish::bring_shark(&mut g.world, glam::Vec2::new(at[0] + 5.0, at[1] - 1.0), 0.5);
        }
        if let Some(v) = on_her.iter().find(|v| v.0 == name) {
            meridian::pose(&mut g.world, v.1.into(), v.5);
            for _ in 0..20 { g.tick(1.0 / 60.0) }
            if let Some(p) = g.world.resource_mut::<play::Play>() { p.story.news = None }
        }
        if let Some(v) = on_boro.iter().find(|v| v.0 == name) {
            colossus::pose(&mut g.world, v.1.into(), v.5);
            for _ in 0..if v.5.is_some() { 3 } else { 20 } { g.tick(1.0 / 60.0) }
            if let Some(p) = g.world.resource_mut::<play::Play>() { p.story.news = None }
        }
        if let Some(k) = keys.strip_prefix('D').and_then(|k| k.parse::<f32>().ok()) {
            // by the Sky Temple (from its own middle): on it, or in the sea below, with its spout so far into its round
            let up = name.starts_with("sky_");
            let on = glam::Vec2::new(at[0], at[1]) - isles::ISLES[18].at();
            if let Some(d) = g.world.resource_mut::<drift::Drift>() { d.clock = k - 1.0 }
            let mid = g.world.resource::<drift::Drift>().map_or(glam::Vec2::ZERO, |d| d.at);
            if let Some(t) = g.world.get_mut::<Transform>(captain) { t.translation = (mid + on).extend(if name == "sky_isle" { drift::HIGH + 6.3 } else if up { drift::HIGH + 1.1 } else { -0.3 }) }
            for _ in 0..20 { g.tick(1.0 / 60.0) }
            if let Some(p) = g.world.resource_mut::<play::Play>() { p.story.news = None }
        }
        if let Some(k) = keys.strip_prefix('P').and_then(|k| k.parse::<usize>().ok()) {
            // the bird folk in a row, five at a time
            let set: Vec<&str> = [["aeron", "zephyr", "rook_guard", "bran", "sable"], ["skyguard", "pico", "gale", "plume", "tansy"], ["edda", "hroth", "lampkeeper", "skarn", "frost_rokar"]][k].to_vec();
            let mut to = Vec::new();
            let n_isle = n;
            if let Some(p) = g.world.resource_mut::<play::Play>() {
                for q in &mut p.people {
                    let story::Who::Local(n) = q.who else { continue };
                    let Some(i) = set.iter().position(|s| *s == story::LOCALS[n as usize].part) else { continue };
                    let o = isles::ISLES[n_isle].at();
                    q.at = lands[n_isle].on(glam::Vec2::new(at[0] - o.x + (i as f32 - 2.0) * if k == 2 { 1.35 } else { 0.92 }, at[1] - o.y + if k == 2 { 3.4 } else { 2.6 })) + o.extend(0.0);
                    (q.home, q.yaw) = (std::f32::consts::PI, std::f32::consts::PI);
                    to.push((q.root, q.at));
                }
            }
            for (e, a) in to { if let Some(t) = g.world.get_mut::<Transform>(e) { t.translation = a } }
            // (nobody in front of them)
            let parts = g.world.resource::<play::Play>().and_then(|p| g.world.get::<body::Figure>(p.figure)).map(|f| f.parts.clone()).unwrap_or_default();
            for e in parts { g.world.insert(e, hearth_game::Hidden) }
            if let Some(t) = g.world.get_mut::<Transform>(captain) { t.translation += Vec3::new(-0.35, 0.0, -0.25) }
            if let Some(o) = g.world.get_mut::<Orbit>(camera) { (o.min_distance, o.distance, o.look_at) = (0.4, 0.6, Vec3::new(0.38, 0.0, 0.45)) }
        }
        if keys == "S" {
            if let Some(p) = g.world.resource_mut::<play::Play>() { p.starting = Some(1) }
        }
        if keys == "C" {
            if let Some(p) = g.world.resource_mut::<play::Play>() { p.choosing = Some(0) }
        }
        if keys == "G" || keys.starts_with('V') {
            // (stood before the bench, or whichever pile it's of)
            let mut at = Vec3::ZERO;
            if let Some(p) = g.world.resource_mut::<play::Play>() {
                p.story.become_a(story::Class::Shipwright);
                (p.story.stock, p.story.news) = ([4, 2, 1], None);
                let mark = if name == "timber" { p.piles[0].0 } else if name == "canvas" { p.piles[4].0 } else if name == "iron" { p.piles[6].0 } else { p.benches[n] };
                let back = if name.starts_with("bench") { let a = bench::turned(n); Vec3::new(a.sin(), -a.cos(), 0.0) } else { (p.docks[n].0 - mark).normalize_or(Vec3::Y) };
                p.yaw = play::heading(-back.truncate());
                at = mark + back * 1.9;
                at.z = mark.z + 1.0;
            }
            if let Some(t) = g.world.get_mut::<Transform>(captain) { t.translation = at }
            let turn = g.world.resource::<play::Play>().map_or(0.0, |p| p.yaw.to_degrees());
            if let Some(o) = g.world.get_mut::<Orbit>(camera) { o.yaw = turn + 28.0 }
        }
        if let Some(k) = keys.strip_prefix(['V', 'H', 'N', 'A']).and_then(|k| k.parse::<usize>().ok()) {
            let looks = [[0, 7, 4, 0, 2, 3, 2, 3, 1, 3, 0], [1, 1, 3, 3, 2, 0, 0, 1, 0, 2, 7], [2, 3, 0, 0, 3, 5, 1, 2, 0, 10, 3]];
            if let Some(s) = g.world.resource_mut::<ship::Ship>() {
                (s.design, s.trial, s.owned, s.lies) = (ship::Design(looks[k]), ship::Design(looks[k]), !keys.starts_with('V'), ship::Lies::Pier(n));
            }
            // (the isle has to be there before she's cast off from it)
            for _ in 0..3 { g.tick(1.0 / 60.0) }
            let mut p = g.world.remove_resource::<play::Play>().ok_or("no play")?;
            p.isle = n;
            if keys.starts_with('V') {
                p.slip = (n, true);
                p.enter_yard(&mut g.world);
            } else {
                sail::take(&mut p, &mut g.world);
                p.dark = 0.0;
                if let Some(s) = g.world.resource_mut::<ship::Ship>() {
                    let b = s.berth(n, k);
                    let h = s.helm.as_mut().ok_or("no helm")?;
                    (h.set, h.speed) = if keys.starts_with('H') { (2, 9.0) } else { (1, 5.0) };
                    // (nearer to Port Halcyon, so that's made ready and brought up as it would be under way)
                    if name == "crossing" { (h.at, h.yaw, h.speed) = (isles::ISLES[0].at().lerp(isles::ISLES[6].at(), 0.62), 0.1, 16.0) }
                    if let Some(at) = OUT.iter().find(|o| o.0 == name) { (h.at, h.yaw, h.speed) = (at.1.into(), 0.1, 14.0) }
                    // (out in the ice, coming up on the tallest berg about)
                    if let Some(k) = name.strip_prefix("ice").and_then(|k| k.parse::<usize>().ok()) {
                        let all = ice::bergs([glam::Vec2::new(-3200.0, 22600.0), glam::Vec2::new(4600.0, 23800.0), glam::Vec2::new(1800.0, 28600.0), glam::Vec2::new(-4200.0, 28800.0)][k % 4], 1500.0);
                        let b = all.iter().filter(|b| b.kind == k % 3).max_by(|a, b| a.size.y.total_cmp(&b.size.y)).or(all.first()).ok_or("no berg")?;
                        (h.at, h.yaw, h.speed) = (b.at - glam::Vec2::new(b.size.x * 1.3 + 26.0, 190.0), 0.0, 14.0);
                    }
                    if keys.starts_with('N') { h.at += (b.at.truncate() - h.at).normalize_or_zero() * 14.0 }
                }
                if name == "charttable" { p.story.become_a(story::Class::Navigator); if let Some(s) = g.world.resource_mut::<ship::Ship>() { s.table = true } }
                if keys.starts_with('A') { sail::leave(&mut p, &mut g.world, None) }
            }
            if name == "calmed" { p.story.become_a(story::Class::Musician) }
            g.world.insert_resource(p);
            for _ in 0..if let Some(o) = OUT.iter().find(|o| o.0 == name) { o.2 } else if keys.starts_with('H') { 330 } else { 30 } {
                g.tick(1.0 / 60.0);
                if name == "crossing" {
                    std::thread::sleep(std::time::Duration::from_millis(12));
                    let t = std::time::Instant::now();
                    if let Some(mut jobs) = g.world.remove_resource::<hearth_game::RendererJobs>() { jobs.0.drain(..).for_each(|j| j(&mut g.world, &mut r)); }
                    if t.elapsed().as_millis() > 8 { println!("  a job of {} ms", t.elapsed().as_millis()) }
                }
            }
            if let Some(&(_, kind, mood, off, up, since, on)) = BEASTS.iter().find(|b| b.0 == name) {
                if name == "charmed" { if let Some(p) = g.world.resource_mut::<play::Play>() { p.story.class = Some(story::Class::Musician) } }
                beasts::stage(&mut g.world, kind, mood, off.into(), up, since);
                // (the camera's on the beast, not the ship)
                if let Some(o) = g.world.get_mut::<Orbit>(camera) { (o.target, o.look_at, o.min_distance, o.max_distance) = ("Beast".into(), Vec3::ZERO, 5.0, 90.0) }
                for n in 0..4000 {
                    if n >= on && beasts::drawn(&g.world) { break }
                    g.tick(if n < on { 1.0 / 60.0 } else { 0.0 });
                    if let Some(mut jobs) = g.world.remove_resource::<hearth_game::RendererJobs>() { jobs.0.drain(..).for_each(|j| j(&mut g.world, &mut r)); }
                    if n >= on { std::thread::sleep(std::time::Duration::from_millis(4)) }
                }
            }
            // (till it's that kind of weather, well settled)
            if let Some(k) = [("wildfair", weather::Kind::Fair), ("squall", weather::Kind::Squall), ("storm", weather::Kind::Storm), ("fogbank", weather::Kind::Fog)].iter().find(|k| k.0 == name).map(|k| k.1) {
                for _ in 0..30_000 {
                    g.tick(1.0 / 60.0);
                    let t = g.world.resource::<hearth_world::Time>().map_or(0.0, |t| t.elapsed as f32);
                    let there = glam::Vec2::new(600.0, -11440.0);
                    if weather::turned(t).1 == k && t % 24.0 > 9.0 && (name != "storm" || weather::flash(there, t + 0.7).0 > 0.6) { break }
                }
            }
            if let Some(p) = g.world.resource_mut::<play::Play>() { p.story.news = None }
            if !keys.starts_with('V') { if let Some(o) = g.world.get_mut::<Orbit>(camera) { o.yaw = look } }
            if !keys.starts_with('V') { aim(&mut g) }
        }
        if let Some(&(_, design, from, to)) = DIVES.iter().find(|d| d.0 == name) {
            // (a diver by a temple, looking from one place to another in it; `aim`'s pitch and distance as given)
            let s = *g.world.resource::<temples::Temples>().and_then(|t| t.sites.iter().find(|s| temples::DESIGNS[s.design].0 == design)).ok_or("no temple")?;
            let (at, to) = (if from[2] > 90.0 { s.place(Vec3::new(from[0], from[1], -s.at.z - 0.36)) } else { s.place(from.into()) }, s.place(to.into()));
            let yaw = play::heading((to - at).truncate());
            for k in 0..3000 {
                if let Some(t) = g.world.get_mut::<Transform>(captain) { t.translation = at }
                if let Some(p) = g.world.resource_mut::<play::Play>() { (p.swimming, p.diving, p.yaw, p.breath) = (true, from[2] < 90.0, yaw, 71.0) }
                g.tick(if k < 260 { 1.0 / 60.0 } else { 0.0 });
                if let Some(mut jobs) = g.world.remove_resource::<hearth_game::RendererJobs>() { jobs.0.drain(..).for_each(|j| j(&mut g.world, &mut r)); }
                if k > 260 && g.world.resource::<temples::Temples>().is_some_and(|t| t.ready()) { break }
                if k > 260 { std::thread::sleep(std::time::Duration::from_millis(4)) }
            }
            if let Some(o) = g.world.get_mut::<Orbit>(camera) { (o.yaw, o.pitch, o.distance) = (yaw.to_degrees() + look, pitch, far) }
            if let Some(p) = g.world.resource_mut::<play::Play>() { p.story.news = None }
        }
        for _ in 0..if DIVES.iter().any(|d| d.0 == name) { 6 } else { 40 } {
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
        if keys.contains('M') || keys == "m" || keys == "e" {
            if let Some(p) = g.world.resource_mut::<play::Play>() { p.story.class = Some(story::Class::Navigator) }
        }
        if keys.contains('M') {
            // (the second press: the whole sea)
            for on in [true, false, true, false] {
                hold(&mut g, on, "m");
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
        place::bring(&mut g.world, &mut r)?;
        if let Some(mut jobs) = g.world.remove_resource::<hearth_game::RendererJobs>() {
            jobs.0.drain(..).for_each(|j| j(&mut g.world, &mut r));
        }
        while g.world.resource::<place::Here>().is_some_and(|h| h.busy()) {
            g.tick(0.001);
            if let Some(mut jobs) = g.world.remove_resource::<hearth_game::RendererJobs>() { jobs.0.drain(..).for_each(|j| j(&mut g.world, &mut r)); }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        g.tick(0.001);
        let rgba = shooter.shoot(&mut g, &mut r, 7)?;
        hold(&mut g, false, "wsjem");
        hearth_render::save_png(&folder.join(format!("{name}.png")), &rgba, wide, wide * 9 / 16)?;
        println!("{name}");
        // leave any talk or map behind
        if let Some(p) = g.world.resource_mut::<play::Play>() {
            (p.map, p.ferry) = (0, false);
            p.story = story::Story::new();
            p.journal = false;
        }
        if keys.contains(['Y', 'V']) {
            if let Some(mut p) = g.world.remove_resource::<play::Play>() {
                p.leave_yard(&mut g.world);
                g.world.insert_resource(p);
            }
        }
        if let Some(mut p) = g.world.remove_resource::<play::Play>() {
            p.choosing = None;
            sail::leave(&mut p, &mut g.world, None);
            p.story.news = None;
            g.world.insert_resource(p);
        }
        if let Some(s) = g.world.resource_mut::<ship::Ship>() { s.owned = false }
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
    let (mut g, lands, places) = game();
    let pier = places[0].pier;
    dress(&mut g, &mut r, &lands, places)?;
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
    let (mut g, lands, places) = game();
    dress(&mut g, &mut r, &lands, places)?;
    let memory = || std::fs::read_to_string("/proc/self/status").unwrap_or_default().lines().filter(|l| l.starts_with("VmRSS") || l.starts_with("VmHWM")).map(|l| l.split_whitespace().nth(1).and_then(|n| n.parse::<u32>().ok()).unwrap_or(0) / 1024).collect::<Vec<_>>();
    println!("memory (most, now) MB: {:?}", memory());
    // (`BENCH_ISLE`: on that isle, at the head of its pier)
    if let Some(n) = std::env::var("BENCH_ISLE").ok().and_then(|s| s.parse::<usize>().ok()) {
        if let Some(mut p) = g.world.remove_resource::<play::Play>() {
            if let Some(&(dock, yaw)) = p.docks.get(n) { p.go(&mut g.world, dock, yaw); }
            g.world.insert_resource(p);
        }
    }
    for _ in 0..40 { g.tick(1.0 / 60.0) }
    place::bring(&mut g.world, &mut r)?;
    g.tick(1.0 / 60.0);
    println!("memory there (most, now) MB: {:?}", memory());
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

/// Pictures out at sea: where, and how many frames after setting off.
const OUT: [(&str, [f32; 2], usize); 12] = [("megalodon", [600.0, -9340.0], 260), ("kraken", [600.0, -9340.0], 260), ("snake", [600.0, -9340.0], 260), ("crab", [600.0, -9340.0], 260), ("charmed", [600.0, -9340.0], 260), ("rough", [-4200.0, -3600.0], 1000), ("calmed", [-4200.0, -3600.0], 1000), ("belt", [600.0, -9340.0], 700), ("wildfair", [600.0, -11440.0], 1), ("squall", [600.0, -11440.0], 1), ("storm", [600.0, -11440.0], 1), ("fogbank", [600.0, -11440.0], 1)];

/// And with the beasts: which, doing what, how far off her beam and ahead, how far up, how long at it, and how many frames more.
type Staged = (&'static str, beasts::Kind, beasts::Mood, [f32; 2], f32, f32, usize);
const BEASTS: [Staged; 5] = [
    ("megalodon", beasts::Kind::Megalodon, beasts::Mood::Strikes, [-44.0, 16.0], 0.7, 0.0, 48),
    ("kraken", beasts::Kind::Kraken, beasts::Mood::Holds, [-18.0, 2.0], 0.92, 0.4, 150),
    ("snake", beasts::Kind::Serpent, beasts::Mood::Stalks, [-30.0, 6.0], 0.6, 0.0, 330),
    ("crab", beasts::Kind::Crab, beasts::Mood::Strikes, [-25.0, 5.0], 1.0, 0.0, 26),
    ("charmed", beasts::Kind::Megalodon, beasts::Mood::Charmed, [-22.0, 2.0], 0.85, 0.0, 300),
];

/// Pictures under the water: which temple, where the diver is (a height of 99: on the top), and where they're looking.
const DIVES: [(&str, &str, [f32; 3], [f32; 3]); 24] = [
    ("choir", "choir", [2.0, 17.0, 3.0], [0.0, 0.0, 2.5]),
    ("steps", "steps", [3.0, 22.0, 4.0], [0.0, 0.0, 3.0]),
    ("mouth", "mouth", [2.5, 18.0, 3.2], [0.0, 0.0, 2.6]),
    ("nave", "nave", [0.0, 7.0, 2.2], [0.0, -10.0, 2.0]),
    ("hands", "hands", [3.0, 15.0, 3.0], [0.0, 0.0, 2.6]),
    ("innave", "nave", [1.0, -1.5, 1.6], [0.0, -8.0, 1.6]),
    ("inchoir", "choir", [0.6, 3.4, 1.7], [0.0, -1.4, 1.2]),
    ("overit", "hands", [4.0, 12.0, 99.0], [0.0, 0.0, 0.0]),
    ("aerie", "aerie", [3.5, 19.0, 4.2], [0.0, 0.0, 4.0]), ("drum", "drum", [4.0, 19.5, 4.4], [0.0, 0.0, 3.2]), ("glass", "glass", [4.0, 19.0, 3.6], [0.0, 0.0, 2.8]), ("reeds", "reeds", [3.0, 20.0, 3.4], [0.0, 0.0, 3.0]),
    ("lion", "lion", [5.5, 22.0, 4.6], [0.0, 2.0, 4.4]), ("kings", "kings", [3.0, 21.0, 3.6], [0.0, 4.0, 3.6]), ("azure", "azure", [3.0, 19.5, 4.0], [0.0, 0.0, 3.8]), ("jars", "jars", [3.5, 20.0, 3.6], [0.0, 2.0, 3.0]),
    ("longhall", "longhall", [6.0, 21.0, 4.4], [0.0, 2.0, 4.0]), ("icevault", "icevault", [2.5, 20.0, 3.8], [0.0, 0.0, 3.0]), ("tusks", "tusks", [1.5, 19.0, 3.4], [0.0, 0.0, 3.2]), ("forge", "forge", [4.0, 19.0, 4.4], [0.0, 0.0, 3.4]),
    ("inforge", "forge", [0.8, 5.6, 2.0], [0.0, -4.0, 2.2]), ("inlion", "lion", [0.3, -0.8, 1.6], [0.0, -5.4, 1.4]), ("inhall", "longhall", [0.8, 7.5, 2.2], [0.0, -6.0, 2.0]),
    ("looking", "mouth", [0.5, 5.0, 1.8], [0.0, -4.0, 1.4]),
];

fn main() -> Result<(), String> {
    if let Some(file) = std::env::var_os("DRIFTWOOD_BAKE") {
        // paints the small laptops' ground, one isle (`BAKE_ISLE`): a PNG, to be made data/ground_low_<isle>.jpg
        let n = std::env::var("BAKE_ISLE").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
        let (mut g, lands, places) = game();
        g.tick(1.0 / 60.0);
        let p = places.get(n).ok_or("there's no isle of that number")?;
        let wide = if n == 5 { 2048 } else if isles::ISLES[n].wild().is_some() { 2560 } else { 1536 };
        let rgba = laptop::shaded_ground(&g, &lands[n], &[p.palms.concat(), p.trees.clone()].concat(), wide);
        return hearth_render::save_png(std::path::Path::new(&file), &rgba, wide as u32, wide as u32);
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
    let (mut g, lands, places) = game();
    let _ = weather::SEED.set(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| (t.as_secs() % 90_000) as i32));
    roam::anywhere(&mut g.world);
    drift::anywhere(&mut g.world);
    colossus::anywhere(&mut g.world);
    save::begin(&mut g.world);
    g.update.add("save", save::system);
    let settings = Settings { capture_mouse: true, fullscreen: true, render_scale: laptop::start_scale(), upscale: Upscale::Off, ..Settings::default() };
    run(g, settings, move |g, r, _| {
        if let Err(e) = dress(g, r, &lands, places) {
            eprintln!("The island couldn't be drawn: {e}");
            std::process::exit(1);
        }
    })
}
