//! The other ships and boats: traders, the World Government's fleet, fishing smacks and dories. They're made in Blender
//! (`blender/ship.py`, the captain's own hulls, and `blender/boats.py`), painted here, and shared by all that are the same.

use crate::land::{fbm, hash, smooth};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_assets::ModelFile;
use hearth_game::models::{upload, Uploaded};
use hearth_game::{landmarks, Model};
use hearth_render::{Material, Renderer, TextureId};
use hearth_world::{Entity, Transform, World};
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

/// What kind of craft, and which of its colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Craft {
    Brig(usize),
    Galleon(usize),
    Smack(usize),
    Dory(usize),
}

/// How a hull's painted: her sides, the stripe, the sails, and what crosses them (none, or broad stripes of it).
struct Livery {
    hull: [u8; 3],
    stripe: [u8; 3],
    sail: [u8; 3],
    band: Option<[u8; 3]>,
    flag: [u8; 3],
}

const fn livery(hull: [u8; 3], stripe: [u8; 3], sail: [u8; 3], band: Option<[u8; 3]>, flag: [u8; 3]) -> Livery {
    Livery { hull, stripe, sail, band, flag }
}

/// The big ships' (0: the World Government's; then the Rose of Brine, and traders).
const SHIPS: [Livery; 4] = [
    livery([226, 222, 210], [40, 62, 112], [238, 236, 228], None, [40, 62, 112]),
    livery([84, 50, 36], [150, 52, 44], [218, 200, 164], None, [150, 52, 44]),
    livery([58, 70, 62], [204, 170, 96], [222, 210, 182], Some([76, 116, 104]), [76, 116, 104]),
    livery([112, 78, 50], [44, 40, 40], [214, 188, 148], None, [206, 148, 62]),
];

/// The small boats'.
const BOATS: [Livery; 5] = [
    livery([54, 104, 116], [226, 214, 184], [166, 84, 50], None, [0; 3]),
    livery([224, 214, 190], [160, 56, 44], [222, 206, 172], Some([160, 66, 52]), [0; 3]),
    livery([128, 88, 56], [66, 118, 96], [206, 156, 84], None, [0; 3]),
    livery([70, 78, 86], [214, 162, 78], [226, 216, 192], Some([88, 122, 134]), [0; 3]),
    livery([150, 62, 48], [230, 220, 196], [96, 74, 62], None, [0; 3]),
];

impl Craft {
    /// The file it's in (`_low` for the laptop), which of the things in there, and how long that is.
    fn model(self) -> (&'static str, &'static str, f32) {
        match self {
            Craft::Brig(_) => ("ship_brig", "", 25.0),
            Craft::Galleon(_) => ("ship_galleon", "", 35.0),
            Craft::Smack(_) => ("boats", "smack", 7.0),
            Craft::Dory(_) => ("boats", "dory", 5.0),
        }
    }

    fn livery(self) -> (&'static Livery, usize) {
        match self {
            Craft::Brig(n) | Craft::Galleon(n) => (&SHIPS[n % SHIPS.len()], n % SHIPS.len()),
            Craft::Smack(n) | Craft::Dory(n) => (&BOATS[n % BOATS.len()], 10 + n % BOATS.len()),
        }
    }

    /// What's solid of one `long` metres long, its bow along +x, to stand on or swim into.
    pub fn solid(self, long: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let text = match self {
            Craft::Brig(_) => include_str!("../data/ship_brig.txt"),
            Craft::Galleon(_) => include_str!("../data/ship_galleon.txt"),
            // (an open boat's near enough the engine's own)
            _ => {
                let b = landmarks::boat(3, long);
                let mut out = (Vec::new(), Vec::new());
                for (_, m) in b.parts {
                    let base = out.0.len() as u32;
                    out.0.extend(m.vertices.iter().map(|v| Vec3::from(v.pos)));
                    out.1.extend(m.indices.chunks_exact(3).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).map(|t| [base + t[0], base + t[1], base + t[2]]));
                }
                return out;
            }
        };
        let k = long / self.model().2;
        let mut out = (Vec::new(), Vec::new());
        for l in text.lines() {
            let n: Vec<f32> = l.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
            match (l.as_bytes().first(), n.as_slice()) {
                (Some(b'v'), &[x, y, z]) => out.0.push(Vec3::new(y, -x, z) * k),
                (Some(b't'), &[a, b, c]) => out.1.push([a as u32, b as u32, c as u32]),
                _ => {}
            }
        }
        out
    }
}

/// The models on the graphics card, and the sails' cloth.
#[derive(Default)]
pub struct Fleet {
    models: HashMap<&'static str, Uploaded>,
    cloth: HashMap<usize, [TextureId; 1]>,
    /// Read already, and not yet on the card.
    pub waiting: Waiting,
}

pub type Waiting = HashMap<&'static str, ModelFile>;

/// Reads one of the files.
fn read(file: &str) -> Result<ModelFile, String> {
    let mut m = hearth_assets::load(&crate::body::data(&format!("{file}{}.glb", if crate::low() { "_low" } else { "" })))?;
    // (these are seen from the quay, not walked over: half the captain's own ship's detail is plenty)
    for i in m.images.iter_mut().filter(|i| i.width > 2048) {
        let (x, y) = (i.width / 2, i.height / 2);
        if let Some(full) = image::RgbaImage::from_raw(i.width, i.height, std::mem::take(&mut i.rgba)) {
            i.rgba = image::imageops::thumbnail(&full, x, y).into_raw();
            (i.width, i.height) = (x, y);
        }
    }
    Ok(m)
}

/// Reads all the files these are in (slow: for doing on the side, while there's a sea between).
pub fn read_all(wanted: impl Iterator<Item = Craft>) -> Waiting {
    let mut out = Waiting::new();
    for file in wanted.map(|c| c.model().0) {
        if !out.contains_key(file) {
            if let Ok(m) = read(file) {
                out.insert(file, m);
            }
        }
    }
    out
}

impl Fleet {
    /// Lets go of the models that aren't among these (they're big, and it's another isle now).
    pub fn keep(&mut self, r: &mut Renderer, wanted: &[Craft]) {
        let gone: Vec<&str> = self.models.keys().copied().filter(|f| !wanted.iter().any(|c| c.model().0 == *f)).collect();
        for u in gone.into_iter().filter_map(|f| self.models.remove(f)) {
            let (meshes, pictures) = u.gpu_ids();
            meshes.into_iter().for_each(|m| r.remove_mesh(m));
            pictures.into_iter().for_each(|t| r.remove_texture(t));
        }
    }

    /// Draws one under `root` (its bow along +x), giving what was made.
    pub fn draw(&mut self, w: &mut World, r: &mut Renderer, root: Entity, craft: Craft, long: f32) -> Result<Vec<Entity>, String> {
        let (file, what, was) = craft.model();
        if !self.models.contains_key(file) {
            let m = match self.waiting.remove(file) { Some(m) => m, None => read(file)? };
            let (up, notes) = upload(r, m);
            notes.iter().for_each(|n| eprintln!("{file}: {n}"));
            self.models.insert(file, up);
        }
        let (l, key) = craft.livery();
        if !self.cloth.contains_key(&key) {
            let n = if crate::low() { 128 } else { 512 };
            let t = r.add_texture(&cloth(l, n), n as u32, n as u32)?;
            self.cloth.insert(key, [t]);
        }
        let sail = self.cloth[&key][0];
        let ink = |c: [u8; 3], k: f32| { let f = |v: u8| (v as f32 / 255.0).powf(2.2) * k; [f(c[0]), f(c[1]), f(c[2]), 1.0] };
        let paint = |name: &str, base: Material| match name {
            "hull" => Material { color: ink(l.hull, 1.35), roughness: 0.66, ..base },
            "stripe" => Material { color: ink(l.stripe, 1.25), roughness: 0.6, ..base },
            "trim" => Material { color: ink([112, 78, 52], 1.35), roughness: 0.6, ..base },
            "deck" => Material { color: ink([172, 138, 100], 1.45), roughness: 0.8, ..base },
            "panel" => Material { color: ink([124, 86, 58], 1.6), roughness: 0.7, ..base },
            "mast" => Material { color: ink([150, 108, 72], 1.6), roughness: 0.65, ..base },
            "pane" => Material { color: [0.55, 0.36, 0.16, 1.0], emissive: [0.45, 0.26, 0.10], roughness: 0.15, ..base },
            "lamp" => Material { color: [0.9, 0.62, 0.3, 1.0], emissive: [1.8, 1.1, 0.45], ..base },
            "sail" | "sail_main" => Material { color: [1.0; 4], texture: Some(sail), roughness: 0.95, ..base },
            "flag" => Material { color: ink(l.flag, 1.0), roughness: 0.95, ..base },
            "figure" => Material { color: ink([196, 138, 84], 1.0), roughness: 0.8, ..base },
            _ => base,
        };
        let turn = Mat4::from_scale_rotation_translation(Vec3::splat(long / was), Quat::from_rotation_z(-FRAC_PI_2), Vec3::ZERO);
        let u = &self.models[file];
        let (mut out, mut count) = (Vec::new(), HashMap::new());
        for (part, m, node) in u.parts_with_nodes() {
            let k = count.entry(node).or_insert(0usize);
            let (i, n) = (*k, &u.file.nodes[node]);
            *k += 1;
            if !n.name.starts_with(what) {
                continue;
            }
            let name = n.mesh.and_then(|m| u.file.meshes[m].parts.get(i)).and_then(|p| p.1).map_or("", |m| u.file.materials[m].name.as_str());
            let name = name.rsplit(':').next().unwrap_or(name).split('.').next().unwrap_or(name);
            let (scale, rotation, translation) = (turn * m).to_scale_rotation_translation();
            let e = w.spawn();
            w.insert(e, Transform { translation, rotation, scale });
            w.set_parent(e, Some(root))?;
            w.insert(e, Model { mesh: part.mesh, material: paint(name, part.material) });
            out.push(e);
        }
        Ok(out)
    }
}

/// Sailcloth in panels, patched and stained.
fn cloth(l: &Livery, n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / n as f32;
            let c = if l.band.is_some() && ((q.x * 7.0) as i32) % 2 == 1 { l.band.unwrap_or(l.sail) } else { l.sail };
            let seam = (q.x * 14.0).fract();
            let seam = 1.0 - 0.15 * smooth(0.05, 0.0, seam.min(1.0 - seam));
            // (a patch or two, let in where it's torn)
            let cell = (q * 7.0).floor();
            let patch = if hash(cell.x as i32, cell.y as i32, 211) > 0.93 { 0.88 } else { 1.0 };
            let k = seam * patch * (0.86 + 0.24 * fbm(q * 6.0, 213)) * (0.985 + 0.03 * hash(x as i32, y as i32, 217));
            out.extend(c.map(|v| (v as f32 * k).clamp(0.0, 255.0) as u8));
            out.push(255);
        }
    }
    out
}
