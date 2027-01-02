//! Under the water: diving, and the sunken temples. (Jacob, Dec 29, 2026: "Go ahead and make a few temples that are under the water",
//! "In random spots.") There are five in and about the East Sea, and four in each of the others, after the isles round them (Jan 2, 2027: "I want to
//! add temples in the under the water in all the seas", "Make them all a little different. Kind of compared to the islands around it"): each its own design (`blender/temples.py`), each on a rise of sea bed of its own out in open water.
//! Where they are is worked out from one number, which is kept in the save: the same all through a game, and different in the next.
//! Ships pass over them. Pale water, bubbles and a light show where one is when you're near, and there's a relic in each.

use crate::isles::{sea_of, wall_height, Kind, ISLES};
use crate::land::hash;
use crate::play::Play;
use crate::ship::{plan, Lies, Ship};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_assets::ModelFile;
use hearth_game::models::{upload, Uploaded};
use hearth_game::{Environment, Hidden, Input, Lamp, Model, RendererJobs, SunLight};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_render::{Material, Renderer};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// In the files a unit's this many metres.
const BIG: f32 = 10.0;
/// How much water there is over the highest of one (the deepest ship draws 3.2 m), and how much more in the Wild Water's great waves.
const OVER: f32 = 5.3;
const WILD: f32 = 2.4;

/// Each design: its file, its name, what's in it, and what that's worth.
pub const MANY: usize = 17;
pub const DESIGNS: [(&str, &str, &str, u32); MANY] = [
    ("choir", "The Drowned Choir", "the Singer's Harp", 120),
    ("steps", "The Stepped House", "the Sun Mask", 160),
    ("mouth", "The Angler's Mouth", "the Caught Pearl", 140),
    ("nave", "The Long Nave", "the Veiled Lady's Crown", 180),
    ("hands", "The Four Hands", "the Moon Dial", 200),
    // the South Sea's: the bird folk's, and what the thunder, the glass and the cane isles had before them
    ("aerie", "The Sunken Aerie", "the First Feather", 170),
    ("drum", "The Storm Drum", "the Thunder Stick", 180),
    ("glass", "The Glass Hall", "the Sun Lens", 160),
    ("reeds", "The Reed Shrine", "the Jade Flute", 190),
    // the West Sea's: kings', lions', and half-giants'
    ("lion", "The Drowned Lion", "the Lion's Eye", 200),
    ("kings", "The Gate of Kings", "the Gold Scarab", 220),
    ("azure", "The Blue Dome Below", "the Star Lamp", 180),
    ("jars", "The Giants' Jars", "the Giant's Ring", 190),
    // the North Sea's
    ("longhall", "The Sunk Longhall", "the Hearth Horn", 200),
    ("icevault", "The Ice Vault", "the Great Bear's Claw", 210),
    ("tusks", "The Aisle of Tusks", "the Ivory Crown", 200),
    ("forge", "The Cold Forge", "the First Hammer", 240),
];

/// Which isle each of the other seas' lies off (they're in `DESIGNS`'s order, from the sixth).
const BESIDE: [Kind; MANY - 5] = [Kind::Nests, Kind::Thunder, Kind::Glass, Kind::Cane, Kind::Paw, Kind::Kings, Kind::Azure, Kind::Pots, Kind::Hearth, Kind::Frost, Kind::Tusk, Kind::Anvil];

/// What `temples.py` says of one: where its relic stands, how far out its floor goes, where its lamp hangs, how high it is.
struct Facts {
    relic: Vec3,
    wide: f32,
    lamp: Vec3,
    high: f32,
}

fn facts() -> &'static [Facts; MANY] {
    static ALL: OnceLock<[Facts; MANY]> = OnceLock::new();
    ALL.get_or_init(|| {
        DESIGNS.map(|d| {
            let l = include_str!("../data/temples.txt").lines().find(|l| l.starts_with(d.0)).unwrap_or("");
            let n: Vec<f32> = l.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
            match n.as_slice() {
                &[x, y, z, wide, a, b, c, high] => Facts { relic: Vec3::new(x, y, z), wide, lamp: Vec3::new(a, b, c), high },
                _ => Facts { relic: Vec3::Z, wide: 12.0, lamp: Vec3::Z * 3.0, high: 9.0 },
            }
        })
    })
}

/// One of them, where it lies: the middle of its floor, and which way it's turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub design: usize,
    pub at: Vec3,
    pub yaw: f32,
}

impl Site {
    pub fn place(&self, p: Vec3) -> Vec3 {
        self.at + Quat::from_rotation_z(self.yaw) * p
    }

    pub fn relic(&self) -> Vec3 {
        self.place(facts()[self.design].relic)
    }

    pub fn flag(&self) -> String {
        format!("temple_{}", DESIGNS[self.design].0)
    }

    fn seen(&self) -> String {
        format!("seen_{}", DESIGNS[self.design].0)
    }
}

/// How far a place is from the turtle's way.
pub fn off_the_turtle(p: Vec2) -> f32 {
    crate::roam::WAY.windows(2).map(|s| {
        let way = s[1] - s[0];
        p.distance(s[0] + way * ((p - s[0]).dot(way) / way.length_squared()).clamp(0.0, 1.0))
    }).fold(f32::MAX, f32::min)
}

/// Whether there's room for one: clear of every isle, of the ways in to their piers, and of the Wall.
fn room(p: Vec2) -> bool {
    // (the turtle's never where it was: its whole way's kept clear of instead)
    let isles = ISLES.iter().enumerate().filter(|i| i.0 != crate::roam::TURTLE).all(|(_, i)| {
        let (d, way) = (p - i.middle(), i.pier.1);
        let out = p - (i.at() + i.pier.0);
        d.length() > (i.span() * 0.5 + 170.0).max(450.0) && !(out.dot(way) > 0.0 && out.dot(way) < 700.0 && out.perp_dot(way).abs() < 110.0)
    });
    isles && off_the_turtle(p) > 480.0 && (0..8).all(|k| wall_height(p + Vec2::from_angle(k as f32 * TAU / 8.0) * 160.0) < -20.0)
}

/// Where they all are, from one number.
pub fn sites(seed: i32) -> [Site; MANY] {
    // (three out in the East Sea, one in the near side of the Calm Belt, east of where the turtle turns, one in the Wild Water)
    const WHERE: [[f32; 4]; 5] = [[-5000.0, 1200.0, -5200.0, 5400.0], [600.0, 7400.0, -800.0, 7600.0], [600.0, 7400.0, -7400.0, -800.0], [6300.0, 8600.0, -9580.0, -9100.0], [-5200.0, 6800.0, -12340.0, -10340.0]];
    let r = |i: i32, k: i32| hash(seed.wrapping_mul(131).wrapping_add(i), k, 960);
    // which design is where
    let mut order = [0, 1, 2, 3, 4];
    for i in (1..5).rev() {
        order.swap(i, (r(-1, i as i32) * (i + 1) as f32) as usize % (i + 1));
    }
    let mut out: Vec<Site> = Vec::new();
    for (n, [x0, x1, y0, y1]) in WHERE.into_iter().enumerate() {
        let spot = (0..4000).map(|i| Vec2::new(x0 + (x1 - x0) * r(i, 10 + n as i32), y0 + (y1 - y0) * r(i, 20 + n as i32))).find(|p| room(*p) && out.iter().all(|s| s.at.truncate().distance(*p) > 650.0));
        let p = spot.unwrap_or(Vec2::new(600.0 + n as f32 * 1400.0, -11440.0));
        let design = order[n];
        let deep = facts()[design].high + OVER + WILD * crate::weather::wild(p);
        out.push(Site { design, at: p.extend(-deep), yaw: r(n as i32, 30) * TAU });
    }
    // the other seas': each off the isle it's after, some way out, a different way each game
    for (k, kind) in BESIDE.into_iter().enumerate() {
        let n = k + 5;
        let i = ISLES.iter().find(|i| i.kind == kind).expect("its isle");
        let clear = |p: Vec2| {
            let boro = (0..240).all(|k| crate::colossus::along(crate::colossus::long() * k as f32 / 240.0).distance(p) > 340.0);
            room(p) && sea_of(p) == sea_of(i.home) && crate::weather::belt(p) < 0.02 && crate::weather::wild(p) < 0.02 && crate::meridian::STOPS.iter().all(|s| s.1.distance(p) > 700.0) && boro && crate::ice::bergs(p, 260.0).is_empty()
        };
        let spot = (0..3000).map(|t| i.middle() + Vec2::from_angle(r(t, 40 + n as i32) * TAU) * (i.span() * 0.5 + 220.0 + 1100.0 * r(t, 70 + n as i32))).find(|p| clear(*p) && out.iter().all(|s| s.at.truncate().distance(*p) > 650.0));
        let p = spot.unwrap_or(i.middle() + Vec2::X * (i.span() * 0.5 + 700.0));
        out.push(Site { design: n, at: p.extend(-facts()[n].high - OVER), yaw: r(n as i32, 30) * TAU });
    }
    std::array::from_fn(|n| out[n])
}

type Solid = (Vec<Vec3>, Vec<[u32; 3]>);

/// What's solid of each: the laptop's stones and bed (not the weed). Read once.
fn solids() -> &'static [Solid; MANY] {
    static ALL: OnceLock<[Solid; MANY]> = OnceLock::new();
    ALL.get_or_init(|| {
        DESIGNS.map(|d| {
            let mut out = Solid::default();
            let Ok(file) = hearth_assets::load(&crate::body::data(&format!("temple_{}_low.glb", d.0))) else { eprintln!("temple_{}_low.glb is missing", d.0); return out };
            for n in file.nodes.iter().filter(|n| n.name == "temple" || n.name == "bed") {
                for (m, _) in n.mesh.iter().flat_map(|m| &file.meshes[*m].parts) {
                    let base = out.0.len() as u32;
                    out.0.extend(m.vertices.iter().map(|v| ModelFile::UP_FIX * Vec3::from(v.pos) * BIG));
                    out.1.extend(m.indices.chunks_exact(3).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).map(|t| [base + t[0], base + t[1], base + t[2]]));
                }
            }
            out
        })
    })
}

/// The temples of this game.
pub struct Temples {
    pub seed: i32,
    pub sites: [Site; MANY],
    /// Which is near enough to be there: what's solid of it, and what's still to be made solid.
    near: Option<usize>,
    built: Vec<Entity>,
    rest: Vec<Solid>,
    /// What's drawn of it, and the relic's parts.
    drawn: Vec<Entity>,
    relic: Vec<Entity>,
    model: Option<Uploaded>,
    reading: Option<(usize, std::thread::JoinHandle<Result<ModelFile, String>>)>,
    asked: bool,
    lamp: Option<Entity>,
    bubbles: Vec<Entity>,
    /// What's been said of it this time.
    told: bool,
    named: bool,
    /// What E would do just now.
    pub offer: Option<Offer>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Offer {
    Relic(usize),
    Aboard,
}

impl Temples {
    pub fn begin(w: &mut World) {
        let seed = crate::weather::SEED.get().copied().unwrap_or(0);
        w.insert_resource(Temples { seed, sites: sites(seed), near: None, built: Vec::new(), rest: Vec::new(), drawn: Vec::new(), relic: Vec::new(), model: None, reading: None, asked: false, lamp: None, bubbles: Vec::new(), told: false, named: false, offer: None });
        // (read on the side, so the first one come to doesn't stop the ship)
        if crate::weather::SEED.get().is_some() {
            std::thread::spawn(|| { solids(); });
        }
    }

    /// Whether the near one's all there to be seen.
    pub fn ready(&self) -> bool {
        !self.drawn.is_empty() && self.rest.is_empty()
    }

    /// Another game's.
    pub fn set(&mut self, seed: i32) {
        (self.seed, self.sites) = (seed, sites(seed));
        self.near = None;
        self.asked = true;
    }
}

/// Whether a place is over one of them (`more`: metres past its floor's edge).
pub fn over(w: &World, p: Vec2, more: f32) -> bool {
    w.resource::<Temples>().is_some_and(|t| t.sites.iter().any(|s| s.at.truncate().distance(p) < facts()[s.design].wide + more))
}

/// Her owner's own ship, lying out at sea near a place.
fn my_ship(w: &World, p: Vec2, near: f32) -> Option<(Vec3, f32)> {
    let s = w.resource::<Ship>().filter(|s| s.owned && s.helm.is_none() && matches!(s.lies, Lies::Sea { .. }))?;
    let (hull, spot) = (s.design.hull(), s.spot(s.design.hull(), s.lies));
    (spot.0.truncate().distance(p) < near + plan(hull).long * 0.5).then(|| (spot.0 + Quat::from_rotation_z(spot.1) * Vec3::new(0.0, plan(hull).helm.x, plan(hull).helm.y + 0.03), spot.1))
}

/// Whether somebody swimming here is held up: over a temple, or by their own ship at anchor near one. (No current there, and they don't tire.)
pub fn held_up(w: &World, p: Vec2) -> bool {
    crate::drift::holds(w, p) || over(w, p, 32.0) || over(w, p, 110.0) && my_ship(w, p, 26.0).is_some()
}

/// Where a swimmer who's had enough is put: aboard, if her ship's by.
pub fn haven(w: &World, p: Vec2) -> Option<(Vec3, f32)> {
    my_ship(w, p, 110.0)
}

/// Whether they're beside their ship, to climb aboard.
fn beside(w: &World, at: Vec3) -> bool {
    let Some(s) = w.resource::<Ship>().filter(|s| s.owned && s.helm.is_none()) else { return false };
    let p = plan(s.design.hull());
    let (mid, yaw) = s.spot(s.design.hull(), s.lies);
    let q = Quat::from_rotation_z(-yaw) * (at - mid);
    q.x.abs() < p.side() + 4.5 && q.y.abs() < p.long * 0.5 + 3.0
}

/// Each frame, after everybody's moved.
pub fn system(w: &mut World) {
    let (Some(mut t), Some(mut p)) = (w.remove_resource::<Temples>(), w.remove_resource::<Play>()) else { return };
    let (dt, clock) = w.resource::<Time>().map_or((0.0, 0.0), |t| (t.delta, t.elapsed as f32));
    let at = w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation);
    let here = at.truncate();
    let drawing = w.resource::<crate::weather::Skies>().is_some();
    let near = |t: &Temples, far: f32| (0..MANY).filter(|&n| t.sites[n].at.truncate().distance(here) < far).min_by(|&a, &b| t.sites[a].at.truncate().distance(here).total_cmp(&t.sites[b].at.truncate().distance(here)));

    // the one that's near is there; the rest aren't
    let want = near(&t, if t.near.is_some() { 380.0 } else { 300.0 });
    if want != t.near || t.asked && want.is_none() && !t.built.is_empty() {
        t.built.drain(..).chain(t.drawn.drain(..)).chain(t.relic.drain(..)).chain(t.lamp.take()).chain(t.bubbles.drain(..)).for_each(|e| { w.despawn(e); });
        (t.near, t.asked, t.told, t.named, t.offer) = (want, false, false, false, None);
        t.rest.clear();
        t.reading = None;
        if let Some(n) = want {
            let s = t.sites[n];
            t.rest = lots(&solids()[s.design], if drawing { 2200 } else { usize::MAX });
            if drawing {
                t.reading = Some((n, std::thread::spawn(move || hearth_assets::load(&crate::body::data(&format!("temple_{}{}.glb", DESIGNS[s.design].0, if crate::low() { "_low" } else { "" }))))));
                let e = w.spawn_named("Temple's lamp", Transform::at(s.place(facts()[s.design].lamp)));
                w.insert(e, Lamp { color: if matches!(DESIGNS[s.design].0, "forge" | "longhall" | "reeds") { [1.0, 0.66, 0.34] } else { [0.42, 0.95, 1.0] }, intensity: 26.0, range: 17.0, cone: None, shadows: false, size: 0.5, length: 0.0, width: 0.0 });
                t.lamp = Some(e);
            }
        }
    }
    if let (Some(n), Some(some)) = (t.near, t.rest.pop()) {
        let s = t.sites[n];
        let e = w.spawn_named("Temple", Transform { translation: s.at, rotation: Quat::from_rotation_z(s.yaw), ..Transform::default() });
        w.insert(e, Body::Fixed);
        w.insert(e, Shape::new(ShapeKind::Mesh { vertices: some.0, triangles: some.1 }));
        t.built.push(e);
    }
    if !t.asked && t.reading.as_ref().is_some_and(|r| r.1.is_finished()) {
        t.asked = true;
        let mut jobs = w.remove_resource::<RendererJobs>().unwrap_or_default();
        jobs.0.push(Box::new(|w, r| if let Err(e) = dress(w, r) { eprintln!("a temple can't be drawn: {e}") }));
        w.insert_resource(jobs);
    }

    t.offer = None;
    let sailing = w.resource::<Ship>().is_some_and(|s| s.helm.is_some());
    if let Some(n) = t.near {
        let s = t.sites[n];
        let f = &facts()[s.design];
        let off = s.at.truncate().distance(here);
        if off < 170.0 && !t.told && at.z < 14.0 {
            t.told = true;
            if !p.story.has(&s.flag()) {
                p.story.news = Some((if sailing { "Pale water, and bubbles. There's something down there" } else { "The water's pale here. There's something down there" }.into(), 0.0));
            }
        }
        if off > 260.0 { t.told = false }
        if p.diving && off < f.wide + 8.0 && at.z < s.at.z + f.high + 1.5 && !t.named {
            t.named = true;
            p.story.flags.insert(s.seen());
            p.story.news = Some((DESIGNS[s.design].1.into(), 0.0));
        }
        let has = p.story.has(&s.flag());
        if p.swimming && !has && s.relic().distance(at) < 2.5 {
            t.offer = Some(Offer::Relic(n));
        }
        for &e in &t.relic {
            set_hidden(w, e, has);
        }
        // bubbles, in strings from the floor up to the top
        if drawing {
            if t.bubbles.is_empty() && !t.drawn.is_empty() {
                t.bubbles = bubbles(w, &s);
            }
            for (k, &e) in t.bubbles.iter().enumerate() {
                let k = k as i32;
                let string = k % 6;
                let from = Vec2::from_angle(string as f32 * 2.4 + s.yaw) * f.wide * [0.15, 0.55, 0.8, 0.35, 0.95, 0.65][string as usize];
                let (deep, pace) = (-s.at.z, 0.9 + 0.5 * hash(k, 1, 961));
                let up = (clock * pace + deep * hash(k, 2, 961)).rem_euclid(deep);
                let sway = Vec2::new((up * 1.3 + k as f32).sin(), (up * 1.1 + k as f32 * 2.0).cos()) * 0.22;
                if let Some(q) = w.get_mut::<Transform>(e) {
                    q.translation = (s.at.truncate() + from + sway).extend(s.at.z + up);
                    q.scale = Vec3::splat((0.07 + 0.10 * hash(k, 3, 961)) * (0.6 + up / deep));
                }
            }
        }
    }
    if t.offer.is_none() && p.swimming && !p.diving && beside(w, at) {
        t.offer = Some(Offer::Aboard);
    }
    let reading = p.paused || p.map > 0 || p.ferry || p.journal || p.choosing.is_some() || p.story.talking();
    if w.resource::<Input>().is_some_and(|i| i.pressed("interact")) && !reading && dt > 0.0 {
        match t.offer.take() {
            Some(Offer::Relic(n)) => {
                let s = t.sites[n];
                let (_, _, what, worth) = DESIGNS[s.design];
                p.story.flags.insert(s.flag());
                p.story.coins += worth;
                let all = t.sites.iter().filter(|s| p.story.has(&s.flag())).count();
                p.story.news = Some((format!("You take {what}   +{worth} coins   ({all} of {MANY} relics)"), 0.0));
            }
            Some(Offer::Aboard) => {
                let to = w.resource::<Ship>().map(|s| { let h = s.design.hull(); let (q, yaw) = s.spot(h, s.lies); (q + Quat::from_rotation_z(yaw) * Vec3::new(0.0, plan(h).helm.x, plan(h).helm.y + 0.03), yaw) });
                if let Some((feet, yaw)) = to {
                    p.go(w, feet, yaw);
                    (p.steady, p.dark) = (6, 0.6);
                    p.story.news = Some(("Aboard, and dripping".into(), 0.0));
                }
            }
            None => {}
        }
    }
    w.insert_resource(p);
    w.insert_resource(t);
}

fn set_hidden(w: &mut World, e: Entity, hide: bool) {
    if hide != w.has::<Hidden>(e) {
        if hide { w.insert(e, Hidden) } else { w.remove::<Hidden>(e); }
    }
}

/// The same triangles, so many at a time (making them solid takes a moment).
fn lots((points, faces): &Solid, most: usize) -> Vec<Solid> {
    faces.chunks(most).map(|some| {
        let (mut out, mut was) = (Solid::default(), std::collections::HashMap::new());
        for f in some {
            out.1.push(f.map(|k| *was.entry(k).or_insert_with(|| { out.0.push(points[k as usize]); out.0.len() as u32 - 1 })));
        }
        out
    }).collect()
}

/// A round bead, shared by all of them.
struct Bead(hearth_render::MeshId);

fn bubbles(w: &mut World, s: &Site) -> Vec<Entity> {
    let Some(mesh) = w.resource::<Bead>().map(|b| b.0) else { return Vec::new() };
    (0..if crate::low() { 18 } else { 42 }).map(|_| {
        let e = w.spawn();
        w.insert(e, Transform::at(s.at));
        w.insert(e, Model { mesh, material: Material { color: [0.80, 0.95, 1.0, 0.55], roughness: 0.1, no_shadow: true, emissive: [0.05, 0.09, 0.10], ..Material::default() } });
        e
    }).collect()
}

/// Puts the near one on the card, and takes the last one off it.
fn dress(w: &mut World, r: &mut Renderer) -> Result<(), String> {
    if w.resource::<Bead>().is_none() {
        let mesh = r.add_mesh(&hearth_render::shapes::sphere(8, 12))?;
        w.insert_resource(Bead(mesh));
    }
    let Some(mut t) = w.remove_resource::<Temples>() else { return Ok(()) };
    if let Some(old) = t.model.take() {
        let (meshes, pictures) = old.gpu_ids();
        meshes.into_iter().for_each(|m| r.remove_mesh(m));
        pictures.into_iter().for_each(|p| r.remove_texture(p));
    }
    let made = match t.reading.take() {
        Some((n, job)) if t.near == Some(n) => job.join().map_err(|_| "it couldn't be read".to_string()).and_then(|f| f).map(|file| {
            let up = upload(r, file).0;
            let s = t.sites[n];
            let at = Mat4::from_scale_rotation_translation(Vec3::splat(BIG), Quat::from_rotation_z(s.yaw), s.at);
            for (part, m, node) in up.parts_with_nodes() {
                let name = up.file.nodes[node].name.as_str();
                let (scale, rotation, translation) = (at * m).to_scale_rotation_translation();
                let e = w.spawn();
                w.insert(e, Transform { translation, rotation, scale });
                let k = up.parts_with_nodes().iter().filter(|p| p.2 == node).position(|p| p.0.mesh == part.mesh).unwrap_or(0);
                let what = up.file.nodes[node].mesh.and_then(|m| up.file.meshes[m].parts[k].1).map_or("", |m| up.file.materials[m].name.as_str());
                let mut material = part.material;
                match what.rsplit(':').next().unwrap_or(what) {
                    "gleam" => (material.emissive, material.no_shadow) = ([0.55, 2.2, 2.6], true),
                    "ember" => (material.emissive, material.no_shadow) = ([3.0, 1.15, 0.28], true),
                    // (the weed leans with the water)
                    "weed" => (material.sway, material.roughness) = (0.022, 0.6),
                    "relic" => (material.emissive, material.roughness, material.metallic) = ([0.30, 0.19, 0.05], 0.28, 0.75),
                    _ => {}
                }
                w.insert(e, Model { mesh: part.mesh, material });
                if name == "relic" { t.relic.push(e) } else { t.drawn.push(e) }
            }
            t.model = Some(up);
        }),
        _ => Ok(()),
    };
    w.insert_resource(t);
    made
}

/// How far the camera is under the sea's top, if it is.
pub fn sunk(w: &World) -> Option<f32> {
    let eye = w.resource::<Play>().and_then(|p| w.get::<Transform>(p.camera))?.translation;
    let top = crate::sea::rise(w, eye.truncate());
    (eye.z < top).then_some(top - eye.z)
}

/// How fast it takes each colour from what's seen through it, and its own: on a strong card, and on a small one.
const INSIDE: [([f32; 3], [f32; 3]); 2] = [([0.040, 0.017, 0.012], [0.005, 0.044, 0.086]), ([0.034, 0.017, 0.013], [0.010, 0.105, 0.155])];

/// Water that's looked through from inside is clearer than it is from the top (or nobody'd see a temple till they'd bumped into it).
pub fn clear(w: &World, water: &mut hearth_render::water::Water) {
    if sunk(w).is_some() {
        (water.absorb, water.color) = INSIDE[crate::low() as usize];
    }
}

/// After the weather's had its say (it says it all again each frame, so there's nothing to put back): how it looks from under.
pub fn murk(w: &mut World) {
    if w.resource::<crate::weather::Skies>().is_none() { return }
    let Some(deep) = sunk(w) else { return };
    let k = (deep / 16.0).clamp(0.0, 1.0);
    let sun = w.query::<SunLight>().next().map(|(e, _)| e);
    let mut shine = Vec3::ZERO;
    if let Some(l) = sun.and_then(|e| w.get_mut::<SunLight>(e)) {
        l.intensity *= 0.80 - 0.38 * k;
        l.color = [l.color[0] * 0.62, l.color[1] * 0.95, l.color[2]];
        shine = Vec3::from(l.color) * l.intensity;
    }
    if let Some(e) = w.resource_mut::<Environment>() {
        // far off it all goes to the water's own colour, in the light there is (what the water does to what's behind it comes to the same)
        let sky = e.sky.map_or(Vec3::splat(0.4), |s| (Vec3::from(s.zenith) + Vec3::from(s.horizon)) * 0.5);
        let deep = Vec3::from(INSIDE[crate::low() as usize].1) * (sky + shine * 0.55);
        if let Some(f) = &mut e.fog {
            f.color = deep.into();
            (f.density, f.max, f.sun_glow, f.height_falloff) = (if crate::low() { 0.017 } else { 0.006 }, 1.0, 0.0, 0.0);
        }
        e.weather.wetness = 0.0;
        e.exposure *= if crate::low() { 1.45 } else { 1.65 } - 0.2 * k;
    }
}

/// The breath that's left, and what the keys do in the water.
pub fn hud(g: &egui::Painter, r: Rect, u: f32, w: &World, p: &Play) {
    if p.paused || p.map > 0 || p.ferry || p.journal || p.yard.is_some() || p.story.talking() { return }
    let cream = Color32::from_rgb(244, 232, 206);
    let words = |at: egui::Pos2, s: &str, size: f32, c: Color32| {
        g.text(at + vec2(1.0, 1.5), Align2::CENTER_CENTER, s, FontId::proportional(size), Color32::from_black_alpha(190));
        g.text(at, Align2::CENTER_CENTER, s, FontId::proportional(size), c);
    };
    if p.breath < 99.5 {
        let bar = Rect::from_center_size(pos2(r.center().x, r.bottom() - if p.stamina < 99.5 { 66.0 } else { 34.0 } * u), vec2(240.0, 8.0) * u);
        g.rect_filled(bar.expand(2.0 * u), CornerRadius::same(5), Color32::from_black_alpha(150));
        let c = if p.breath < 28.0 { Color32::from_rgb(224, 92, 66) } else { Color32::from_rgb(126, 206, 224) };
        g.rect_filled(Rect::from_center_size(bar.center(), vec2(bar.width() * p.breath / 100.0, bar.height())), CornerRadius::same(4), c);
        words(bar.center_top() - vec2(0.0, 12.0 * u), if p.breath < 28.0 { "Breath: get to the top!" } else { "Breath" }, 12.0 * u, cream);
    }
    if !p.swimming { return }
    let low = r.center_bottom() - vec2(0.0, 100.0 * u);
    words(low, if p.diving { "[W] the way you look    [Space] up    [C] down" } else { "[C]  Dive" }, 13.0 * u, cream.gamma_multiply(0.85));
    let what = match w.resource::<Temples>().and_then(|t| t.offer.map(|o| (o, t))) {
        Some((Offer::Relic(n), t)) => format!("[E]  Take {}", DESIGNS[t.sites[n].design].2),
        Some((Offer::Aboard, _)) => "[E]  Climb aboard".into(),
        None => return,
    };
    words(pos2(r.center().x, r.bottom() - r.height() * 0.24), &what, 18.0 * u, cream);
}

/// The temples a navigator's chart has on it: those that have been dived to.
pub fn charted(w: &World, p: &Play) -> Vec<(Vec2, &'static str)> {
    w.resource::<Temples>().map_or(Vec::new(), |t| t.sites.iter().filter(|s| p.story.has(&s.seen())).map(|s| (s.at.truncate(), DESIGNS[s.design].1)).collect())
}

