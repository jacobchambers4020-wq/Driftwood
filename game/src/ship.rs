//! The captain's own ship: how she's designed at the shipyard, where she lies at each isle's pier, and drawing her. The hulls and
//! the figures for her bow are made in Blender (`blender/ship.py`); her colours, sailcloth and flag are put on here.

use crate::isles::{Kind, ISLES};
use crate::land::{hash, smooth};
use crate::place::DECK;
use crate::play::Play;
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::models::{upload, Uploaded};
use hearth_game::{Hidden, Model, RendererJobs};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_render::{Material, Renderer, TextureId};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{PI, TAU};

/// What there is to choose at the shipyard, a row for each.
pub const ROWS: [(&str, &[&str]); 11] = [
    ("Hull", &["Sloop", "Brig", "Galleon"]),
    ("Paint", &["Dark oak", "Black", "Crimson", "Navy", "Sea green", "White", "Plum", "Driftwood"]),
    ("Stripe", &["Ochre", "White", "Black", "Crimson", "Teal", "Coral", "Gold"]),
    ("Sails", &["Canvas", "White", "Black", "Crimson", "Navy", "Sea green", "Saffron"]),
    ("Sail pattern", &["Plain", "Broad stripes", "Emblem", "Stripes and emblem"]),
    ("Emblem", &["Skull and bones", "Anchor", "Cutlasses", "Sea star", "Kraken", "Compass"]),
    ("Flag", &["Black", "Crimson", "Navy", "White", "Sea green", "Plum"]),
    ("Figurehead", &["None", "Sea serpent", "Shark", "Gull", "Kraken", "Ram"]),
    ("Figure's finish", &["Gilded", "White", "Bronze", "Coral", "Black"]),
    ("Her name", &["Crimson", "Salt", "Midnight", "Lucky", "Broken", "Silver", "Howling", "Merry", "Widow's", "Golden", "Storm", "Last"]),
    ("", &["Gull", "Tide", "Lantern", "Kraken", "Rose", "Promise", "Wave", "Serpent", "Star", "Fortune", "Pearl", "Wind"]),
];
/// What each hull costs, once.
pub const PRICES: [u32; 3] = [0, 150, 400];
const FILES: [&str; 3] = ["sloop", "brig", "galleon"];
const FIGURES: [&str; 6] = ["", "serpent", "shark", "gull", "kraken", "ram"];

const PAINT: [[u8; 3]; 8] = [[96, 62, 42], [42, 42, 46], [138, 34, 32], [36, 58, 104], [40, 104, 92], [222, 214, 196], [92, 48, 84], [168, 142, 112]];
const STRIPE: [[u8; 3]; 7] = [[206, 154, 74], [230, 222, 202], [36, 36, 40], [156, 36, 34], [48, 122, 118], [214, 110, 84], [226, 178, 70]];
const CLOTH: [[u8; 3]; 7] = [[222, 206, 172], [240, 238, 230], [46, 46, 52], [158, 38, 36], [44, 64, 116], [70, 140, 122], [226, 160, 62]];
const FLAG: [[u8; 3]; 6] = [[30, 30, 34], [156, 30, 32], [32, 50, 104], [236, 232, 220], [36, 112, 98], [88, 42, 88]];
const FINISH: [[u8; 3]; 5] = [[240, 186, 82], [232, 226, 210], [150, 98, 58], [222, 104, 80], [44, 44, 48]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Design(pub [usize; ROWS.len()]);

impl Design {
    pub const FIRST: Design = Design([0, 0, 0, 0, 2, 0, 0, 1, 0, 0, 0]);

    pub fn name(&self) -> String {
        format!("{} {}", ROWS[9].1[self.0[9]], ROWS[10].1[self.0[10]])
    }

    pub fn hull(&self) -> usize {
        self.0[0]
    }

    /// The next (or the last) choice in a row.
    pub fn turn(&mut self, row: usize, by: i32) {
        self.0[row] = (self.0[row] as i32 + by).rem_euclid(ROWS[row].1.len() as i32) as usize;
    }

    /// From a save: anything there's no such choice for is left as it was.
    pub fn read(s: &str) -> Design {
        let mut d = Design::FIRST;
        for (i, v) in s.split_whitespace().filter_map(|v| v.parse::<usize>().ok()).enumerate().take(ROWS.len()) {
            if v < ROWS[i].1.len() {
                d.0[i] = v;
            }
        }
        d
    }

    pub fn write(&self) -> String {
        self.0.map(|v| v.to_string()).join(" ")
    }
}

/// What the game needs to know of a hull (from ship.py): its sizes, and what's solid aboard.
pub struct Plan {
    pub long: f32,
    /// Half her width at the gate, how far along the gate is, and how high the deck is there.
    side: f32,
    gate: f32,
    pub deck: f32,
    /// Where the figure goes.
    beak: Vec2,
    /// Where you stand at the wheel (along, up).
    pub helm: Vec2,
    /// Where the stairs up to it are (how far to each side, and along).
    #[allow(dead_code)]
    pub stair: Vec2,
    solid: (Vec<Vec3>, Vec<[u32; 3]>),
}

pub fn plan(hull: usize) -> &'static Plan {
    static PLANS: std::sync::OnceLock<Vec<Plan>> = std::sync::OnceLock::new();
    &PLANS.get_or_init(|| {
        [include_str!("../data/ship_sloop.txt"), include_str!("../data/ship_brig.txt"), include_str!("../data/ship_galleon.txt")].map(|s| {
            let mut p = Plan { long: 0.0, side: 0.0, gate: 0.0, deck: 0.0, beak: Vec2::ZERO, helm: Vec2::ZERO, stair: Vec2::ZERO, solid: Default::default() };
            for l in s.lines() {
                let (kind, rest) = l.split_at(1);
                let n: Vec<f32> = rest.split_whitespace().filter_map(|v| v.parse().ok()).collect();
                match (kind, n.as_slice()) {
                    ("m", &[long, side, gate, deck, by, bz, hy, hz, sx, sy, ..]) => (p.long, p.side, p.gate, p.deck, p.beak, p.helm, p.stair) = (long, side, gate, deck, Vec2::new(by, bz), Vec2::new(hy, hz), Vec2::new(sx, sy)),
                    ("v", &[x, y, z]) => p.solid.0.push(Vec3::new(x, y, z)),
                    ("t", &[a, b, c]) => p.solid.1.push([a as u32, b as u32, c as u32]),
                    _ => {}
                }
            }
            p
        }).into()
    })[hull]
}

impl Plan {
    /// Half her width.
    pub fn side(&self) -> f32 {
        self.side
    }
}

/// Where the captain's ship is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lies {
    /// At an isle's pier.
    Pier(usize),
    /// Out on the water, on a heading.
    Sea { at: Vec2, yaw: f32 },
}

/// Where a ship lies: her middle and which way she points, and the plank from the pier to her gate.
#[derive(Clone, Copy, Debug)]
pub struct Berth {
    pub at: Vec3,
    pub yaw: f32,
    pub plank: [Vec3; 2],
}

/// Her place at an isle's pier (`pier`: where it starts and ends, as `Place` has it).
pub fn berth(isle: usize, pier: (f32, f32), hull: usize) -> Berth {
    let (i, p) = (&ISLES[isle], plan(hull));
    let (from, way, _) = i.pier;
    let side = Vec2::new(way.y, -way.x);
    // the gate comes between two of the pier's posts; at Driftwood she lies inside the landing, her bow to the beach
    let (gate, half, ahead) = match i.kind {
        Kind::Driftwood => {
            let least = pier.1 + 7.5 + p.long / 2.0 + p.gate;
            let y = (0..12).map(|k| pier.0 - 3.0 - 5.5 * (k as f32 + 0.5)).filter(|y| *y >= least).last().unwrap_or(least);
            (Vec2::new(0.0, y), 2.0, -way)
        }
        // (between two of the mole's bollards)
        Kind::Concord => (from + way * (pier.1 - 15.5), 5.3, way),
        _ => {
            let long = pier.1 - pier.0;
            let s = (0..20).map(|k| 3.0 + 5.0 * (k as f32 + 0.5)).filter(|s| *s < long - 2.0).last().unwrap_or(long - 4.0);
            (from + way * (pier.0 + s), 1.6, way)
        }
    };
    let gap = 1.0;
    let at = gate + side * (half + gap + p.side) - ahead * p.gate + i.at();
    let edge = gate + i.at();
    Berth { at: at.extend(0.0), yaw: crate::play::heading(ahead), plank: [(edge + side * (half - 1.0)).extend(DECK + 0.03), (edge + side * (half + gap + 0.55)).extend(p.deck + 0.09)] }
}

/// The captain's ship, and the shipyard's.
pub struct Ship {
    pub design: Design,
    /// What's on the slip at the shipyard, while it's being chosen.
    pub trial: Design,
    pub owned: bool,
    /// Which hulls have been paid for.
    pub hulls: [bool; 3],
    /// Where each isle's pier starts and ends.
    piers: Vec<(f32, f32)>,
    /// Moves with her: the camera goes round it at the shipyard.
    pub root: Entity,
    pub lies: Lies,
    /// The wheel, while the captain has it.
    pub helm: Option<crate::sail::Helm>,
    pub captain: Option<Entity>,
    /// Whether whoever has the wheel's a navigator.
    pub navigated: bool,
    /// Whether the navigator's table is fitted (Jacob, Dec 29, 2026: "a navigation workbench where you can put on your ship"), and what's
    /// drawn of it; and the isle a course is laid for.
    pub table: bool,
    pub table_parts: Vec<Entity>,
    pub course: Option<usize>,
    /// Whether what's solid of her has the table in it.
    tabled: bool,
    /// How battered she is (0 sound, 1 a wreck), how hard she's shaking from a blow, and whether something's got hold of her.
    pub hurt: f32,
    pub shake: f32,
    pub held: f32,
    /// What's solid of her, and which hull, lying where, it was made for.
    solid: Option<(Entity, usize, Lies)>,
    /// What's to be drawn, and what is: her looks, and the pier her plank runs to.
    shown: Option<Design>,
    drawn: Option<Design>,
    plank: Option<(usize, usize)>,
    parts: Vec<Entity>,
    /// Those of the parts that are sails, and whether it's the mainsail.
    sails: Vec<(Entity, bool)>,
    planks: Vec<Entity>,
    model: Option<(usize, Uploaded)>,
    figures: Option<Uploaded>,
    pictures: Vec<TextureId>,
    /// How much she rides the sea just now (not while you're near enough to step aboard).
    ride: f32,
}

/// Where on each hull the navigator's table stands: aft of the wheel, before the stern lanterns, clear of the stairs. (It's a smaller one
/// on a sloop.)
pub fn table_at(hull: usize) -> Vec3 {
    let p = plan(hull);
    Vec3::new(0.0, p.helm.x - [1.32, 2.0, 2.4][hull], p.helm.y)
}

fn table_size(hull: usize) -> f32 {
    if hull == 0 { 0.74 } else { 1.0 }
}

/// What it costs: coins at Bess Oakum's, or timber, canvas and iron at a shipwright's bench.
pub const TABLE: (u32, [u32; 3]) = (40, [2, 1, 1]);

/// The isle with the shipyard.
pub const YARD: usize = 6;

impl Ship {
    pub fn begin(w: &mut World, piers: Vec<(f32, f32)>) {
        let root = w.spawn_named("My ship", Transform::default());
        w.insert_resource(Ship { design: Design::FIRST, trial: Design::FIRST, owned: false, hulls: [true, false, false], piers, root, lies: Lies::Pier(YARD), helm: None, captain: None, navigated: false, table: false, table_parts: Vec::new(), course: None, tabled: false, hurt: 0.0, shake: 0.0, held: 0.0, solid: None, shown: None, drawn: None, plank: None, parts: Vec::new(), sails: Vec::new(), planks: Vec::new(), model: None, figures: None, pictures: Vec::new(), ride: 0.0 });
    }

    pub fn berth(&self, isle: usize, hull: usize) -> Berth {
        berth(isle, self.piers[isle], hull)
    }

    #[cfg(test)]
    pub fn pier(&self, isle: usize) -> (f32, f32) {
        self.piers[isle]
    }

    /// Whether somebody's standing on her.
    pub fn aboard(&self, at: Vec3) -> bool {
        if !self.owned {
            return false;
        }
        let p = plan(self.design.hull());
        let (mid, yaw) = self.spot(self.design.hull(), self.lies);
        let q = Quat::from_rotation_z(-yaw) * (at - mid);
        q.y.abs() < p.long * 0.5 && q.x.abs() < p.side && q.z > p.deck + 0.3
    }
}

impl Ship {
    /// Her middle and heading, lying somewhere.
    pub fn spot(&self, hull: usize, lies: Lies) -> (Vec3, f32) {
        match lies {
            Lies::Pier(n) => { let b = self.berth(n, hull); (b.at, b.yaw) }
            Lies::Sea { at, yaw } => (at.extend(0.0), yaw),
        }
    }

    /// Where the chart table is, if she's got one.
    pub fn charts(&self) -> Option<Vec3> {
        let (at, yaw) = (self.owned && self.table).then(|| self.spot(self.design.hull(), self.lies))?;
        Some(at + Quat::from_rotation_z(yaw) * table_at(self.design.hull()))
    }

    /// Where the captain stands to take the wheel.
    pub fn wheel(&self) -> Option<Vec3> {
        let (at, yaw) = self.owned.then(|| self.spot(self.design.hull(), self.lies))?;
        let h = plan(self.design.hull()).helm;
        Some(at + Quat::from_rotation_z(yaw) * Vec3::new(0.0, h.x, h.y))
    }
}

/// Each frame: she's where she was left (or on show, while she's being designed), as she's designed, riding the water.
pub fn system(w: &mut World) {
    let Some((yard, eye)) = w.resource::<Play>().map(|p| (p.yard.map(|_| p.slip.0), w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation))) else { return };
    let (dt, t) = w.resource::<Time>().map_or((0.0, 0.0), |t| (t.delta, t.elapsed as f32));
    let Some(mut s) = w.remove_resource::<Ship>() else { return };
    let want = match yard { Some(n) => Some((s.trial, Lies::Pier(n))), None => s.owned.then_some((s.design, s.lies)) };
    // solid, but not while she's under way
    let solid = want.filter(|_| s.helm.is_none() || yard.is_some()).map(|(d, l)| (d.hull(), l));
    if solid != s.solid.map(|x| (x.1, x.2)) || solid.is_some() && s.tabled != s.table {
        s.tabled = s.table;
        if let Some((e, ..)) = s.solid.take() {
            w.despawn(e);
        }
        if let Some((hull, lies)) = solid {
            let p = plan(hull);
            let (at, yaw) = s.spot(hull, lies);
            let e = w.spawn_named("Ship's decks", Transform { translation: at, rotation: Quat::from_rotation_z(yaw), ..Transform::default() });
            w.insert(e, Body::Fixed);
            let (mut points, mut faces) = p.solid.clone();
            if let Lies::Pier(n) = lies {
                // (and the plank to her gate, as she sees it)
                let b = s.berth(n, hull);
                let back = Quat::from_rotation_z(-b.yaw);
                let [from, to] = b.plank.map(|q| back * (q - b.at));
                let (across, n) = ((to - from).cross(Vec3::Z).normalize_or(Vec3::Y) * 0.55, points.len() as u32);
                points.extend([from - across - Vec3::Z * 0.06, from + across - Vec3::Z * 0.06, to + across, to - across]);
                faces.extend([[n, n + 1, n + 2], [n, n + 2, n + 3]]);
            }
            if s.table {
                // (a box round the table)
                let (c, n) = (table_at(hull), points.len() as u32);
                points.extend((0..8).map(|k| c + table_size(hull) * Vec3::new(if k & 1 == 0 { -0.70 } else { 0.70 }, if k & 2 == 0 { -0.43 } else { 0.43 }, if k & 4 == 0 { 0.0 } else { 0.92 })));
                faces.extend([[4, 5, 7], [4, 7, 6], [0, 1, 5], [0, 5, 4], [2, 6, 7], [2, 7, 3], [0, 4, 6], [0, 6, 2], [1, 3, 7], [1, 7, 5]].map(|f| f.map(|i| i + n)));
            }
            w.insert(e, Shape::new(ShapeKind::Mesh { vertices: points, triangles: faces }));
            s.solid = Some((e, hull, lies));
        }
    }
    let plank = want.and_then(|(d, l)| match l { Lies::Pier(n) if s.helm.is_none() || yard.is_some() => Some((d.hull(), n)), _ => None });
    if want.map(|x| x.0) != s.shown || plank != s.plank {
        (s.shown, s.plank) = (want.map(|x| x.0), plank);
        let mut jobs = w.remove_resource::<RendererJobs>().unwrap_or_default();
        jobs.0.push(Box::new(|w, r| {
            if let Err(e) = draw(w, r) {
                eprintln!("the ship can't be drawn: {e}");
            }
        }));
        w.insert_resource(jobs);
    }
    if let Some((d, lies)) = want {
        let p = plan(d.hull());
        let (at, yaw) = s.spot(d.hull(), lies);
        let far = yard.is_some() || eye.distance(at) > p.long * 0.5 + 16.0;
        // (at the wheel it's `sail` that says how she sits)
        s.ride += (far as u8 as f32 - s.ride) * (1.0 - (-dt * 1.2).exp());
        let k = s.ride * 17.0 / p.long;
        if let (Some(q), true) = (w.get_mut::<Transform>(s.root), s.helm.is_none() || yard.is_some()) {
            q.translation = at + Vec3::Z * (t * 0.8).sin() * 0.13 * k;
            q.rotation = Quat::from_rotation_z(yaw) * Quat::from_rotation_y((t * 0.62).sin() * 0.026 * k) * Quat::from_rotation_x((t * 0.8 + 1.0).sin() * 0.012 * k);
        }
        let hull = d.hull();
        for &e in &s.table_parts {
            if s.table == w.has::<hearth_game::Hidden>(e) {
                if s.table { w.remove::<hearth_game::Hidden>(e); } else { w.insert(e, hearth_game::Hidden) }
            }
            if let Some(t) = w.get_mut::<Transform>(e) {
                (t.translation, t.scale) = (table_at(hull), Vec3::splat(table_size(hull)));
                // (worked at from the wheel's side)
                t.rotation = Quat::from_rotation_z(PI) * hearth_assets::ModelFile::UP_FIX;
            }
        }
        // as many of her sails as are set (all of them at a pier, to be looked at; none at anchor)
        let set = match (&s.helm, lies) { _ if yard.is_some() => 2, (Some(h), _) => h.set, (_, Lies::Pier(_)) => 2, _ => 0 };
        let gone = crate::low() && eye.distance(at) > 1100.0;
        for &e in &s.parts {
            let furled = s.sails.iter().find(|x| x.0 == e).is_some_and(|x| if x.1 { set < 1 } else { set < 2 });
            if w.has::<Hidden>(e) != (gone || furled) {
                if gone || furled { w.insert(e, Hidden) } else { w.remove::<Hidden>(e); }
            }
        }
    }
    w.insert_resource(s);
}

/// Takes the old ship off the card and puts on the one that's wanted.
fn draw(w: &mut World, r: &mut Renderer) -> Result<(), String> {
    let Some(mut s) = w.remove_resource::<Ship>() else { return Ok(()) };
    let made = s.draw(w, r);
    w.insert_resource(s);
    made
}

fn ink(c: [u8; 3], k: f32) -> [f32; 4] {
    let f = |v: u8| (v as f32 / 255.0).powf(2.2) * k;
    [f(c[0]), f(c[1]), f(c[2]), 1.0]
}

fn free(r: &mut Renderer, u: Uploaded) {
    let (meshes, pictures) = u.gpu_ids();
    meshes.into_iter().for_each(|m| r.remove_mesh(m));
    pictures.into_iter().for_each(|t| r.remove_texture(t));
}

fn load(r: &mut Renderer, name: &str) -> Result<Uploaded, String> {
    let (up, notes) = upload(r, hearth_assets::load(&crate::body::data(&format!("{name}{}.glb", if crate::low() { "_low" } else { "" })))?);
    notes.iter().for_each(|n| eprintln!("{name}: {n}"));
    Ok(up)
}

impl Ship {
    fn draw(&mut self, w: &mut World, r: &mut Renderer) -> Result<(), String> {
        if self.drawn != self.shown {
            self.drawn = self.shown;
            self.draw_her(w, r)?;
        }
        for e in self.planks.drain(..) {
            w.despawn(e);
        }
        self.plank.map_or(Ok(()), |(hull, isle)| self.draw_plank(w, r, self.berth(isle, hull)))
    }

    fn draw_her(&mut self, w: &mut World, r: &mut Renderer) -> Result<(), String> {
        self.sails.clear();
        for e in self.parts.drain(..) {
            w.despawn(e);
        }
        self.pictures.drain(..).for_each(|t| r.remove_texture(t));
        let hull = self.shown.map(|s| s.hull());
        if self.model.as_ref().map(|m| m.0) != hull {
            if let Some((_, old)) = self.model.take() {
                free(r, old);
            }
        }
        let Some(d) = self.shown else { return Ok(()) };
        if self.model.is_none() {
            self.model = Some((d.hull(), load(r, &format!("ship_{}", FILES[d.hull()]))?));
        }
        if self.figures.is_none() && d.0[7] > 0 {
            self.figures = Some(load(r, "figures")?);
        }
        let n = if crate::low() { 256 } else { 1024 };
        let mut pic = |r: &mut Renderer, rgba: Vec<u8>, h: usize| -> Result<TextureId, String> {
            let t = r.add_texture(&rgba, n as u32, h as u32)?;
            self.pictures.push(t);
            Ok(t)
        };
        let main = pic(r, sailcloth(&d, true, n), n)?;
        let plain = pic(r, sailcloth(&d, false, n), n)?;
        let flag = pic(r, flag(&d, n), n)?;
        let p = plan(d.hull());
        let paint = |name: &str, base: Material| match name {
            // (the pictures are about 0.6 where nothing shades them)
            "hull" => Material { color: ink(PAINT[d.0[1]], 1.35), roughness: 0.62, ..base },
            "stripe" => Material { color: ink(STRIPE[d.0[2]], 1.25), roughness: 0.55, ..base },
            "trim" => Material { color: ink(PAINT[d.0[1]].map(|v| (v as f32 * 0.72 + 14.0) as u8), 1.35), roughness: 0.55, ..base },
            "deck" => Material { color: ink([172, 138, 100], 1.45), roughness: 0.8, ..base },
            "panel" => Material { color: ink([128, 84, 56], 1.7), roughness: 0.65, ..base },
            "mast" => Material { color: ink([150, 108, 72], 1.6), roughness: 0.65, ..base },
            "pane" => Material { color: [0.55, 0.36, 0.16, 1.0], emissive: [0.55, 0.32, 0.12], roughness: 0.15, ..base },
            "lamp" => Material { color: [0.9, 0.62, 0.3, 1.0], emissive: [2.2, 1.35, 0.55], ..base },
            "sail_main" => Material { color: [1.0; 4], texture: Some(main), roughness: 0.95, ..base },
            "sail" => Material { color: [1.0; 4], texture: Some(plain), roughness: 0.95, ..base },
            "flag" => Material { color: [1.0; 4], texture: Some(flag), roughness: 0.95, ..base },
            "figure" => Material { color: ink(FINISH[d.0[8]], 1.5), metallic: if matches!(d.0[8], 0 | 2) { 0.75 } else { 0.0 }, roughness: if matches!(d.0[8], 0 | 2) { 0.34 } else { 0.55 }, ..base },
            _ => base,
        };
        let mut put = |w: &mut World, u: &Uploaded, only: Option<&str>, at: Mat4| -> Result<(), String> {
            let mut count = std::collections::HashMap::new();
            for (part, m, node) in u.parts_with_nodes() {
                let k = count.entry(node).or_insert(0usize);
                let (i, n) = (*k, &u.file.nodes[node]);
                *k += 1;
                if only.is_some_and(|o| o != n.name) {
                    continue;
                }
                let name = n.mesh.and_then(|m| u.file.meshes[m].parts.get(i)).and_then(|p| p.1).map_or("", |m| u.file.materials[m].name.as_str());
                let name = name.rsplit(':').next().unwrap_or(name).split('.').next().unwrap_or(name);
                let (scale, rotation, translation) = (at * m).to_scale_rotation_translation();
                let e = w.spawn();
                w.insert(e, Transform { translation, rotation, scale });
                w.set_parent(e, Some(self.root))?;
                w.insert(e, Model { mesh: part.mesh, material: paint(name, part.material) });
                self.parts.push(e);
                if matches!(name, "sail" | "sail_main") {
                    self.sails.push((e, name == "sail_main"));
                }
            }
            Ok(())
        };
        if let Some((_, u)) = &self.model {
            put(w, u, None, Mat4::IDENTITY)?;
        }
        if let (Some(u), true) = (&self.figures, d.0[7] > 0) {
            let size = 0.62 + p.long * 0.026;
            put(w, u, Some(FIGURES[d.0[7]]), Mat4::from_translation(Vec3::new(0.0, p.beak.x + 0.15, p.beak.y + 0.34 * size)) * Mat4::from_scale(Vec3::splat(size)))?;
        }
        Ok(())
    }

    /// The plank she's boarded by, which stays put while she rides.
    fn draw_plank(&mut self, w: &mut World, r: &mut Renderer, b: Berth) -> Result<(), String> {
        let [from, to] = b.plank;
        let along = to - from;
        let mut m = hearth_render::MeshData::default();
        let mut slab = |c: Vec3, h: Vec3| {
            for (n, u, v) in [(Vec3::Z, Vec3::X, Vec3::Y), (-Vec3::Z, Vec3::Y, Vec3::X), (Vec3::X, Vec3::Y, Vec3::Z), (-Vec3::X, Vec3::Z, Vec3::Y), (Vec3::Y, Vec3::Z, Vec3::X), (-Vec3::Y, Vec3::X, Vec3::Z)] {
                let k = m.vertices.len() as u32;
                for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let q = c + (n + u * a + v * b) * h;
                    m.vertices.push(hearth_render::Vertex { pos: q.into(), normal: n.into(), uv: [a, b] });
                }
                m.indices.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
            }
        };
        let long = along.length();
        for x in [-0.33f32, 0.0, 0.33] {
            slab(Vec3::new(0.0, x, -0.03), Vec3::new(long / 2.0, 0.155, 0.03));
        }
        for i in 0..(long / 0.42) as i32 {
            slab(Vec3::new(-long / 2.0 + 0.3 + i as f32 * 0.42, 0.0, 0.015), Vec3::new(0.03, 0.47, 0.018));
        }
        let mesh = r.add_mesh(&m)?;
        let yaw = along.y.atan2(along.x);
        let e = w.spawn_named("Gangplank", Transform { translation: (from + to) / 2.0, rotation: Quat::from_rotation_z(yaw) * Quat::from_rotation_y(-(along.z / along.truncate().length()).atan()), ..Transform::default() });
        w.insert(e, Model { mesh, material: Material { color: ink([176, 138, 96], 0.8), roughness: 0.85, ..Material::default() } });
        self.planks.push(e);
        Ok(())
    }
}

// ---- the sails and the flag ----

fn grey(p: Vec2, s: f32, k: u32) -> f32 {
    crate::land::fbm(p * s, k)
}

fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0))
}

fn light(c: [u8; 3]) -> bool {
    c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32 > 1300
}

/// What the emblem's drawn in, so it shows on its cloth.
fn mark(on: [u8; 3]) -> [f32; 3] {
    if light(on) { [38.0, 34.0, 38.0] } else { [236.0, 228.0, 208.0] }
}

/// A square of sailcloth: panels stitched side by side, a little stained, with her pattern on it.
fn sailcloth(d: &Design, main: bool, n: usize) -> Vec<u8> {
    let c = CLOTH[d.0[3]];
    let (base, ink) = (c.map(|v| v as f32), mark(c));
    let other = blend(base, if light(c) { [150.0, 44.0, 40.0] } else { [226.0, 214.0, 186.0] }, 0.82);
    let (striped, marked) = (matches!(d.0[4], 1 | 3), main && d.0[4] >= 2);
    let mut out = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let q = Vec2::new((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32);
            let edge = 1.5 / n as f32;
            let mut col = base;
            if striped {
                let s = (q.x * 7.0).fract();
                let on = ((q.x * 7.0) as i32) % 2 == 1;
                col = if on { other } else { base };
                let _ = s;
            }
            if marked {
                // (v runs down the sail; the emblem stands in the middle of it)
                let e = emblem(d.0[5], Vec2::new((q.x - 0.5) / 0.33, (0.47 - q.y) / 0.33), edge / 0.33);
                let under = if striped { blend(col, base, smooth(1.32, 1.24, Vec2::new((q.x - 0.5) / 0.33, (0.47 - q.y) / 0.33).length())) } else { col };
                col = blend(under, ink, e * 0.93);
            }
            let seam = (q.x * 14.0).fract();
            let seam = 1.0 - 0.16 * smooth(0.035, 0.0, seam.min(1.0 - seam));
            let reef = [0.20f32, 0.36].iter().map(|r| smooth(0.007, 0.002, (q.y - r).abs())).fold(0.0, f32::max);
            let rim = q.min(Vec2::ONE - q).min_element();
            let hem = 1.0 - 0.13 * smooth(0.022, 0.018, rim);
            let stain = 0.90 + 0.17 * grey(q, 6.0, 71) + 0.07 * grey(q * Vec2::new(4.0, 1.0), 12.0, 75) - 0.10 * smooth(0.65, 1.0, q.y) * grey(q, 14.0, 79);
            let thread = 0.985 + 0.03 * hash(x as i32, y as i32, 7);
            let k = seam * hem * stain * thread * (1.0 - 0.12 * reef);
            out.extend(col.map(|v| (v * k).clamp(0.0, 255.0) as u8));
            out.push(255);
        }
    }
    out
}

fn flag(d: &Design, n: usize) -> Vec<u8> {
    let c = FLAG[d.0[6]];
    let (base, ink) = (c.map(|v| v as f32), mark(c));
    let mut out = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let q = Vec2::new((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32);
            // (it's half as wide again as it's tall)
            let e = emblem(d.0[5], Vec2::new((q.x - 0.5) * 1.5, 0.5 - q.y) / 0.38, 1.5 / n as f32 / 0.38);
            let col = blend(base, ink, e);
            let k = 0.90 + 0.18 * grey(q, 7.0, 91);
            out.extend(col.map(|v| (v * k).clamp(0.0, 255.0) as u8));
            out.push(255);
        }
    }
    out
}

/// Whether a point (up is +y, the emblem fills about -1 to 1) is on one of the emblems, `soft` at its edge.
fn emblem(kind: usize, p: Vec2, soft: f32) -> f32 {
    if p.length() > 1.4 {
        return 0.0;
    }
    let rod = |p: Vec2, a: Vec2, b: Vec2, r: f32| { let (q, d) = (p - a, b - a); (q - d * (q.dot(d) / d.length_squared()).clamp(0.0, 1.0)).length() - r };
    let egg = |p: Vec2, c: Vec2, r: Vec2| (((p - c) / r).length() - 1.0) * r.min_element();
    let v = |x: f32, y: f32| Vec2::new(x, y);
    let m = v(p.x.abs(), p.y);
    let d = match kind {
        // a skull over crossed bones
        0 => {
            let mut bones = rod(m, v(-0.78, -0.86), v(0.78, 0.02), 0.075).min(rod(m, v(0.78, -0.86), v(-0.78, 0.02), 0.075));
            for (x, y) in [(0.86f32, -0.82f32), (0.78, -0.95), (0.86, -0.02), (0.78, 0.11)] {
                bones = bones.min((m - v(x, y)).length() - 0.115);
            }
            let head = egg(m, v(0.0, 0.34), v(0.52, 0.50)).min(egg(m, v(0.0, -0.08), v(0.32, 0.26)));
            let holes = egg(m, v(0.205, 0.24), v(0.150, 0.165)).min(rod(m, v(0.0, 0.05), v(0.035, -0.03), 0.045)).min(rod(m, v(0.075, -0.20), v(0.075, -0.33), 0.014)).min(rod(m, v(0.225, -0.18), v(0.215, -0.29), 0.014));
            bones.max(-(head - 0.075)).min(head.max(-holes))
        }
        1 => {
            let ring = ((p - v(0.0, 0.80)).length() - 0.15).abs() - 0.05;
            let arms = (((p - v(0.0, -0.18)).length() - 0.68).abs() - 0.085).max(p.y + 0.30);
            let fluke = rod(m, v(0.55, -0.60), v(0.80, -0.16), 0.03).min(rod(m, v(0.80, -0.16), v(0.50, -0.36), 0.05)).min(rod(m, v(0.80, -0.16), v(0.78, -0.48), 0.04));
            ring.min(rod(p, v(0.0, 0.62), v(0.0, -0.84), 0.085)).min(rod(m, v(0.0, 0.42), v(0.42, 0.42), 0.075)).min((m - v(0.44, 0.42)).length() - 0.10).min(arms).min(fluke)
        }
        2 => {
            // two curved blades, crossed
            let one = |q: Vec2| {
                let blade = (((q - v(-0.95, 0.75)).length() - 1.62).abs() - 0.085).max(-(q.y + 0.42)).max(q.y - 0.92 + (q.x - 0.62).max(0.0) * 2.0);
                blade.min(rod(q, v(0.02, -0.62), v(0.36, -0.36), 0.05)).min(rod(q, v(0.14, -0.52), v(-0.08, -0.92), 0.075)).min((q - v(-0.10, -0.95)).length() - 0.10)
            };
            one(v(p.x - 0.02, p.y)).min(one(v(-p.x - 0.02, p.y)))
        }
        3 => {
            let a = (p.x.atan2(p.y) + TAU) % (TAU / 5.0) - PI / 5.0;
            let q = p.length() * v(a.sin(), a.cos());
            let arm = rod(v(q.x.abs(), q.y), v(0.0, 0.0), v(0.0, 0.0), 0.36);
            // five blunt arms
            let b = ((p.x.atan2(p.y) + PI / 5.0 + TAU) % (TAU / 5.0)) - PI / 5.0;
            let s = p.length() * v(b.sin(), b.cos());
            let taper = s.x.abs() - 0.21 * (1.0 - (s.y / 0.98).clamp(0.0, 1.0)).powf(0.75) - 0.035;
            let star = arm.min(taper.max(s.y - 0.94).max(-s.y));
            let dots = (0..4).map(|k| (s - v(0.0, 0.22 + k as f32 * 0.17)).length() - 0.042 + k as f32 * 0.006).fold(9.0, f32::min);
            star.max(-dots)
        }
        4 => {
            let mut d = egg(m, v(0.0, 0.42), v(0.40, 0.52)).min(egg(m, v(0.0, -0.06), v(0.33, 0.22)));
            for (k, (x, len)) in [(0.09f32, 0.72f32), (0.20, 0.80), (0.30, 0.66)].into_iter().enumerate() {
                let mut last = v(x, -0.14);
                for i in 1..=12 {
                    let t = i as f32 / 12.0;
                    let next = v(x + (0.18 + k as f32 * 0.26) * t.powf(0.8) + 0.10 * (t * 6.5 + k as f32).sin() * t, -0.14 - len * t + (0.35 + k as f32 * 0.18) * t * t * t);
                    d = d.min(rod(m, last, next, 0.085 * (1.0 - t * 0.78)));
                    last = next;
                }
            }
            d.max(-egg(m, v(0.17, 0.02), v(0.075, 0.095)))
        }
        _ => {
            let point = |q: Vec2, long: f32, fat: f32| (q.x.abs() / fat + q.y.abs() / long - 1.0) * fat * 0.7;
            let turn = |a: f32| Vec2::from_angle(a).rotate(p);
            let r = p.length();
            let four = point(p, 1.0, 0.17).min(point(turn(PI / 2.0), 1.0, 0.17));
            let eight = point(turn(PI / 4.0), 0.66, 0.13).min(point(turn(-PI / 4.0), 0.66, 0.13));
            let ring = ((r - 0.60).abs() - 0.032).max(-(four - 0.03));
            four.min(eight.max(-(four - 0.028))).min(ring).max(-(r - 0.055))
        }
    };
    smooth(soft, -soft, d)
}
