//! The Blender models that stand about on the West Sea's isles (`blender/desert.py`): statues, columns, doors, domes, wind-cut rock, camels,
//! cactus, what a market sells. Each is on the card once, however many there are of it; it goes on when the first isle that has any is come to.

use crate::place::Place;
use glam::{Mat4, Quat, Vec3};
use hearth_game::town::Surface;
use hearth_render::{Material, MeshData, MeshId, Renderer};
use std::sync::OnceLock;

/// What there is: its name, how far its foot is under its origin, and (at its own size) how tall it is and how thick what's solid of it
/// is when it's only to be walked round (0: all of its shape's solid).
const ALL: [(&str, f32, f32, f32); 52] = [
    ("king", 0.29, 2.2, 0.0), ("bearer", 0.15, 2.2, 0.0), ("lion", 0.17, 1.5, 0.0), ("column", 0.0, 2.0, 0.0), ("stump", 0.0, 1.2, 0.0), ("obelisk", 0.19, 2.6, 0.0), ("portal", 0.08, 2.3, 0.0), ("dome", 0.45, 2.4, 0.0),
    ("crag", 0.08, 1.1, 0.0), ("hoodoo", 0.06, 2.0, 0.0), ("boulder", 0.08, 0.6, 0.0), ("rockarch", 0.14, 1.1, 0.0), ("camel", 0.0, 2.1, 0.34), ("camel_rest", 0.0, 1.2, 0.36), ("cactus", 0.03, 2.1, 0.14), ("aloe", 0.0, 1.0, 0.0),
    ("thorntree", 0.05, 2.0, 0.12), ("jars", 0.0, 0.75, 0.34), ("spices", 0.0, 0.5, 0.45), ("rugs", 0.0, 1.3, 0.34),
    ("crowd0", 0.0, 1.5, 0.0), ("crowd1", 0.0, 1.5, 0.0), ("crowd2", 0.0, 1.5, 0.0),
    // (the second eight isles', `blender/sands.py`)
    ("landship", 0.0, 3.1, 0.0), ("headframe", 0.08, 4.5, 0.0), ("minecart", 0.0, 0.95, 0.40), ("barrel", 0.05, 0.95, 0.46), ("pear", 0.04, 1.4, 0.30), ("shard", 0.08, 2.1, 0.0), ("orrery", 0.08, 2.5, 0.50),
    ("vat", 0.10, 0.66, 1.0), ("drying", 0.08, 3.05, 0.0), ("minaret", 0.60, 4.2, 0.0),
    // (the North Sea's, `blender/frost.py`)
    ("snowpine", 0.0, 3.0, 0.16), ("snowcrag", 0.06, 1.1, 0.0), ("snowrock", 0.06, 0.6, 0.0), ("icespire", 0.04, 2.1, 0.0), ("floe", 0.0, 0.12, 0.0), ("floe2", 0.0, 0.17, 0.0), ("igloo", 0.0, 1.0, 0.0), ("bearpost", 0.0, 2.5, 0.28),
    ("mammoth", 0.0, 2.9, 0.62), ("sled", 0.0, 1.0, 0.34), ("menhir", 0.0, 2.45, 0.0), ("candle", 0.0, 3.0, 0.52), ("telescope", 0.0, 2.9, 0.62), ("snowman", 0.0, 1.5, 0.38), ("icebreaker", 0.0, 1.9, 0.0),
    ("windmast", 0.0, 9.0, 0.30), ("stove", 0.0, 2.6, 0.62), ("eardish", 0.0, 4.2, 1.1), ("dynamo", 0.0, 2.5, 1.2),
];

/// One kind of them in one colour, and where they are.
pub struct Lot {
    kind: usize,
    colour: [f32; 3],
    pub at: Vec<Mat4>,
}

impl Lot {
    /// Where each goes as the models come from the file (which has up along y).
    pub fn stood(&self) -> Vec<Mat4> {
        self.at.iter().map(|m| *m * Mat4::from_quat(hearth_assets::ModelFile::UP_FIX)).collect()
    }
}

/// Each one's shape from a way off: for what's solid of it, and the skyline.
fn shapes() -> &'static [MeshData] {
    static S: OnceLock<Vec<MeshData>> = OnceLock::new();
    S.get_or_init(|| {
        let file = hearth_assets::load(&crate::body::data("desert_low.glb")).expect("desert_low.glb");
        let up = hearth_assets::ModelFile::UP_FIX;
        ALL.iter().map(|(name, ..)| {
            let mut out = MeshData::default();
            let Some(n) = file.nodes.iter().find(|n| n.name == format!("{name}_far")).and_then(|n| n.mesh) else { return out };
            for (m, _) in &file.meshes[n].parts {
                let base = out.vertices.len() as u32;
                out.vertices.extend(m.vertices.iter().map(|v| hearth_render::Vertex { pos: (up * Vec3::from(v.pos)).into(), normal: (up * Vec3::from(v.normal)).into(), uv: v.uv }));
                out.indices.extend(m.indices.iter().map(|k| base + k));
            }
            out
        }).collect()
    })
}

impl Place {
    /// Stands one of the Blender models somewhere, its foot at `at`, turned (its front's to -y), so many times its own size. `colour`: what its
    /// stone is dyed (what isn't stone keeps its own).
    pub fn prop(&mut self, name: &str, at: Vec3, yaw: f32, size: f32, colour: [f32; 3]) {
        self.prop_as(name, Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_z(yaw), at), colour);
    }

    pub fn prop_as(&mut self, name: &str, mut m: Mat4, colour: [f32; 3]) {
        let Some(kind) = ALL.iter().position(|a| a.0 == name) else { panic!("there's no {name}") };
        let (_, foot, tall, thick) = ALL[kind];
        m *= Mat4::from_translation(Vec3::Z * foot);
        match self.props.iter_mut().find(|l| l.kind == kind && l.colour == colour) {
            Some(l) => l.at.push(m),
            None => self.props.push(Lot { kind, colour, at: vec![m] }),
        }
        let size = m.x_axis.truncate().length();
        if name == "aloe" || name.starts_with("floe") && size < 4.0 || (name == "icespire" || name == "snowrock") && size < 1.0 || name.starts_with("crowd") { return }
        if thick > 0.0 { return self.stem(m.w_axis.truncate() - Vec3::Z * 0.3, thick * size, tall * size + 0.3) }
        let mut s = shapes()[kind].clone();
        for v in &mut s.vertices { (v.pos, v.normal) = (m.transform_point3(v.pos.into()).into(), m.transform_vector3(v.normal.into()).normalize_or(Vec3::Z).into()) }
        self.stone(&s);
        // (the big ones show from out at sea)
        if tall * m.z_axis.truncate().length() > 7.0 { self.skyward(if matches!(name, "crag" | "hoodoo" | "rockarch" | "boulder" | "snowcrag" | "snowrock") { Surface::Rock } else if name == "dome" { Surface::Slate } else { Surface::PaleStone }, &s) }
    }
}

/// How far off something shows, for how tall it is (ice on the sea's flat, but it's wide).
fn seen(name: &str, tall: f32) -> f32 {
    if name.starts_with("floe") { 4.6 } else { tall.max(0.6) }
}

/// How near and how far something's drawn from, and the pieces it's drawn with (each: whether the stone's colour goes on it: none, or what of it comes through).
type Step = (Vec<(MeshId, Material, Option<[f32; 3]>)>, f32, f32);

/// All of them, on the card.
pub struct Props(Vec<Vec<Step>>);

impl Props {
    pub fn load(r: &mut Renderer) -> Result<Props, String> {
        let low = crate::low();
        let (up, notes) = hearth_game::models::upload(r, hearth_assets::load(&crate::body::data(if low { "desert_low.glb" } else { "desert.glb" }))?);
        for n in notes { eprintln!("desert: {n}") }
        let parts = up.parts_with_nodes();
        let mut all = Vec::new();
        for (name, _, tall, _) in ALL {
            let steps: &[(&str, f32, f32)] = if low { &[("low", 0.0, 26.0), ("far", 26.0, 300.0)] } else { &[("near", 0.0, 22.0), ("low", 22.0, 90.0), ("far", 90.0, 700.0)] };
            let mut o: Vec<Step> = Vec::new();
            for &(how, from, to) in steps {
                let list: Vec<_> = parts.iter().filter(|(.., n)| up.file.nodes[*n].name == format!("{name}_{how}")).collect();
                if list.is_empty() { return Err(format!("desert.glb has no {name}_{how}")) }
                o.push((list.into_iter().map(|(m, ..)| {
                    // (stone's what was left pale)
                    let c = m.material.color;
                    let pale = c[0] > 0.7 && c[1] > 0.7 && c[2] > 0.6;
                    // (a dome's tiles are dyed, and the drum it's on is white)
                    let drum = name == "dome" && c[2] < 0.7;
                    (m.mesh, if name.starts_with("floe") { Material { color: [c[0] * 1.30, c[1] * 1.42, c[2] * 1.48, 1.0], emissive: [0.03, 0.05, 0.06], ..m.material } } else if drum { Material { color: [1.05, 0.98, 0.86, 1.0], ..m.material } } else { m.material }, (pale && !drum).then_some([1.35; 3]))
                }).collect(), from * seen(name, tall), to * seen(name, tall)));
            }
            all.push(o);
        }
        Ok(Props(all))
    }

    /// What one lot's drawn with. (How far off each step's good for goes by how big they are.)
    pub fn steps(&self, l: &Lot) -> Vec<(MeshId, Material, f32, f32)> {
        // (something ten times the size is needed near from not quite ten times as far)
        let big = l.at.iter().map(|m| m.x_axis.truncate().length()).sum::<f32>() / l.at.len().max(1) as f32;
        let tall = big * ALL[l.kind].2;
        let big = big.powf(0.72);
        let n = self.0[l.kind].len();
        self.0[l.kind].iter().enumerate().flat_map(|(i, (parts, from, to))| parts.iter().map(move |(mesh, m, stone)| {
            let c = m.color;
            // (a laptop's plainer light is half as bright again)
            let k = |j: usize| stone.map_or(if crate::low() { c[j].powf(1.45) * 0.62 } else { c[j] * 0.95 }, |s| if crate::low() { l.colour[j].powf(1.35) * s[j] * 0.56 } else { l.colour[j].powf(1.15) * s[j] * 0.80 });
            (*mesh, Material { color: [k(0), k(1), k(2), 1.0], no_shadow: (20..23).contains(&l.kind), ..*m }, from * big, if i + 1 == n && tall > 7.0 { 0.0 } else { to * big })
        })).collect()
    }
}
