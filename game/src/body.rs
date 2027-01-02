//! Driftwood's people: the model made in Blender (`blender/people.py`, all our own), jointed at the hips, knees, shoulders,
//! elbows and neck (the fish folk's heads, hands and feet are `blender/fishfolk.py`'s, on the same joints), and moved by sums instead of animation files. Feet at z = 0, facing +y, about 1.8 m tall.

use glam::{Mat4, Quat, Vec3};
use hearth_assets::ModelFile;
use hearth_game::models::{upload, Lods, Uploaded};
use hearth_game::{Model, Skinned};
use hearth_render::{Material, MaterialKind, Renderer};
use hearth_world::{Entity, Transform, World};
use std::f32::consts::{PI, TAU};

/// What somebody looks like: which pieces of the model they wear, and its colours as people name them (sRGB, 0 to 255).
#[derive(Clone, Copy)]
pub struct Look {
    pub pieces: &'static [&'static str],
    pub skin: [u8; 3],
    /// A fish folk's fins.
    pub fin: [u8; 3],
    pub hair: [u8; 3],
    pub coat: [u8; 3],
    pub trim: [u8; 3],
    pub vest: [u8; 3],
    pub shirt: [u8; 3],
    pub trousers: [u8; 3],
    pub boots: [u8; 3],
    pub hat: [u8; 3],
    /// Their head's width, depth and height against the model's.
    pub head: [f32; 3],
    /// How heavily they're built, against the model: how much broader their chest and shoulders are, and how much thicker their
    /// arms and legs.
    pub build: [f32; 3],
}

impl Look {
    fn material(&self, name: &str, base: Material) -> Material {
        let c = match name {
            "skin" | "scale" | "wet" => self.skin,
            "fin" => self.fin,
            // the Skyborn: a head's down, a wing's quills
            "down" => self.skin,
            "quill" => self.fin,
            "hair" => self.hair,
            "coat" => self.coat,
            "trim" => self.trim,
            "vest" => self.vest,
            "shirt" => self.shirt,
            "trousers" => self.trousers,
            "boots" => self.boots,
            "hat" => self.hat,
            "leather" => [92, 58, 38],
            _ => return base,
        };
        // (the model's pictures are about 0.7 where nothing shades them)
        let f = |v: u8| (v as f32 / 255.0).powf(2.2) * 1.45;
        // (fish skin: quieter than the colour's name, or it glows in the sun)
        if matches!(name, "scale" | "wet" | "fin") || name == "skin" && !self.pieces.contains(&"head") {
            let c = c.map(f);
            let grey = c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1;
            let q = |v: f32| (v + (grey - v) * 0.30) * if name == "fin" { 0.85 } else { 0.66 };
            return Material { color: [q(c[0]), q(c[1]), q(c[2]), 1.0], ..base };
        }
        // (the Frostkin's fur, the same: it's all of them that shows)
        if matches!(name, "down" | "quill") && self.pieces.contains(&"paws") {
            let c = c.map(f);
            let grey = c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1;
            let q = |v: f32| (v + (grey - v) * 0.34) * if crate::low() { 0.72 } else { 0.9 };
            return Material { color: [q(c[0]), q(c[1]), q(c[2]), 1.0], ..base };
        }
        let kind = if name == "skin" && !crate::low() && self.pieces.contains(&"head") { MaterialKind::Skin } else { base.kind };
        Material { color: [f(c[0]), f(c[1]), f(c[2]), 1.0], kind, ..base }
    }
}

/// Where the bones were when the model was made: the arms held out this far (people.py's ARM).
const ARM: f32 = 0.70;
const SHOULDER: Vec3 = Vec3::new(0.178, -0.005, 0.462);
const NECK: f32 = 0.56;

fn bind(bone: &str) -> Option<Mat4> {
    let torso = Mat4::from_translation(Vec3::Z * 0.95);
    let side = if bone.ends_with('R') { 1.0 } else { -1.0 };
    let arm = torso * Mat4::from_rotation_translation(Quat::from_rotation_y(-side * ARM), SHOULDER * Vec3::new(side, 1.0, 1.0));
    let thigh = Mat4::from_translation(Vec3::new(side * 0.088, 0.0, 0.93));
    Some(match bone.split('.').next()? {
        "torso" => torso,
        "head" => torso * Mat4::from_translation(Vec3::Z * NECK),
        "arm" => arm,
        "fore" => arm * Mat4::from_translation(Vec3::Z * -0.30),
        "thigh" => thigh,
        "shin" => thigh * Mat4::from_translation(Vec3::Z * -0.46),
        _ => return None,
    })
}

/// The models on the graphics card, shared by everybody: people and their clothes, and what's the fish folk's own.
pub struct Wardrobe {
    ups: Vec<Uploaded>,
}

pub fn data(name: &str) -> std::path::PathBuf {
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("data").join(name)));
    beside.filter(|p| p.exists()).unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data").join(name))
}

impl Wardrobe {
    pub fn load(r: &mut Renderer) -> Result<Wardrobe, String> {
        let mut ups = Vec::new();
        for name in if crate::low() { ["people_low.glb", "fish_low.glb", "birds_low.glb", "bears_low.glb"] } else { ["people.glb", "fish.glb", "birds.glb", "bears.glb"] } {
            let (up, notes) = upload(r, hearth_assets::load(&data(name))?);
            for n in notes {
                eprintln!("{name}: {n}");
            }
            ups.push(up);
        }
        Ok(Wardrobe { ups })
    }

    /// Dresses somebody: their pieces of the model, in their colours, on their joints.
    pub fn dress(&self, w: &mut World, root: Entity, l: &Look) -> Result<(), String> {
        let f = w.get::<Figure>(root).ok_or("that entity has no joints")?;
        let joint = |n: &str| {
            let k = n.ends_with('R') as usize;
            Some(match n.split('.').next()? { "torso" => f.torso, "head" => f.head, "arm" => f.arms[k], "fore" => f.fores[k], "thigh" => f.thighs[k], "shin" => f.shins[k], _ => return None })
        };
        // (each part swells about its own bone, so nothing further down the limb is stretched)
        let [chest, arm, leg] = l.build;
        let brawn = |n: &str| match n.split('.').next() {
            Some("torso") => Vec3::new(chest, 1.0 + (chest - 1.0) * 0.85, 1.0),
            Some("arm" | "fore") => Vec3::new(arm, arm, 1.0),
            Some("thigh" | "shin") => Vec3::new(leg, leg, 1.0),
            _ => Vec3::ONE,
        };
        let up = Mat4::from_quat(ModelFile::UP_FIX);
        let mut all_bones = Vec::new();
        for file in self.ups.iter().map(|u| &u.file) {
            let mut bones = Vec::new();
            for s in &file.skins {
                let mut b = Vec::new();
                for &j in &s.joints {
                    let n = &file.nodes[j].name;
                    b.push((joint(n).ok_or_else(|| format!("the model has a bone the game doesn't know: {n}"))?, Mat4::from_scale(brawn(n)) * bind(n).ok_or("a bone without a place")?.inverse() * up));
                }
                bones.push(b);
            }
            all_bones.push(bones);
        }
        let (head, arms, thighs) = (f.head, f.arms, f.thighs);
        for (joints, x, wide) in [(arms, SHOULDER.x, chest), (thighs, 0.088, 1.0 + (leg - 1.0) * 0.8)] {
            for (e, s) in joints.into_iter().zip([-1.0f32, 1.0]) {
                if let Some(t) = w.get_mut::<Transform>(e) {
                    t.translation.x = s * x * wide;
                }
            }
        }
        if let Some(t) = w.get_mut::<Transform>(head) {
            t.scale = Vec3::from(l.head);
        }
        for piece in l.pieces {
            let find = |f: &ModelFile| f.nodes.iter().position(|n| n.name == *piece && n.mesh.is_some());
            let (which, n) = self.ups.iter().enumerate().find_map(|(k, u)| Some((k, find(&u.file)?))).ok_or_else(|| format!("the model has no {piece}"))?;
            let (from, bones) = (&self.ups[which], &all_bones[which]);
            let file: &ModelFile = &from.file;
            let mesh = file.nodes[n].mesh.unwrap_or(0);
            let skin = &bones[file.nodes[n].skin.ok_or("a piece with no bones")?];
            let made = from.parts_with_nodes();
            for (k, (part, _, _)) in made.iter().filter(|p| p.2 == n).enumerate() {
                let name = file.meshes[mesh].parts[k].1.map(|m| file.materials[m].name.as_str()).unwrap_or("");
                let e = w.spawn();
                w.insert(e, Transform::default());
                w.set_parent(e, Some(root))?;
                w.insert(e, Model { mesh: part.mesh, material: l.material(name.rsplit(':').next().unwrap_or(name), part.material) });
                w.insert(e, Skinned { bones: skin.iter().map(|b| b.0).collect(), inverse_bind: skin.iter().map(|b| b.1).collect() });
                if let Some(f) = w.get_mut::<Figure>(root) {
                    f.parts.push(e);
                }
                let simpler = from.simpler(mesh, k);
                // (only well away: up close the simpler copies show at the seams and in the hair)
                if !simpler.is_empty() && !(crate::low() && l.pieces.contains(&"plume")) {
                    w.insert(e, Lods { meshes: simpler.to_vec(), size: if crate::low() { 1.0 } else { 5.0 } });
                }
            }
        }
        Ok(())
    }
}

/// What somebody who fights is about: how far on guard, how far through a blow (0: none), behind a shield, down on a knee, blade held high.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fight {
    pub guard: f32,
    pub blow: f32,
    pub block: f32,
    pub kneel: f32,
    pub cheer: f32,
}

/// Somebody's joints, and how they're moving now.
pub struct Figure {
    torso: Entity,
    head: Entity,
    /// What's drawn on them.
    pub parts: Vec<Entity>,
    arms: [Entity; 2],
    fores: [Entity; 2],
    thighs: [Entity; 2],
    shins: [Entity; 2],
    /// How far through a stride (radians), and the speed the legs are showing (metres a second).
    stride: f32,
    pub speed: f32,
    air: f32,
    swim: f32,
    clock: f32,
    /// Holding a rod out in both hands, and how far into that they are.
    pub holds: bool,
    hold: f32,
    /// How they fight, if they do.
    pub fight: Fight,
    /// Where the head looks, away from straight ahead (radians: left, up).
    pub look: [f32; 2],
}

impl Figure {
    /// Their forearms, left and right.
    pub fn fores(&self) -> [Entity; 2] {
        self.fores
    }
}

/// Where somebody's right hand is, in the world.
pub fn hand(w: &World, root: Entity) -> Option<Vec3> {
    let f = w.get::<Figure>(root)?;
    let m = [root, f.torso, f.arms[1], f.fores[1]].iter().filter_map(|e| w.get::<Transform>(*e)).fold(Mat4::IDENTITY, |m, t| m * Mat4::from_scale_rotation_translation(t.scale, t.rotation, t.translation));
    Some(m.transform_point3(Vec3::Z * -0.31))
}

/// What a body is doing, given each frame.
#[derive(Clone, Copy, Default)]
pub struct Doing {
    pub speed: f32,
    pub airborne: bool,
    pub swimming: bool,
}

/// The joints alone (the game can run, and be tested, without a graphics card).
pub fn joints(w: &mut World, root: Entity, seed: f32) {
    let mut joint = |parent: Entity, at: Vec3| {
        let e = w.spawn();
        w.insert(e, Transform::at(at));
        w.set_parent(e, Some(parent)).expect("a new joint has no parent yet");
        e
    };
    let torso = joint(root, Vec3::Z * 0.95);
    let head = joint(torso, Vec3::Z * NECK);
    let arms = [-1.0f32, 1.0].map(|s| joint(torso, SHOULDER * Vec3::new(s, 1.0, 1.0)));
    let fores = arms.map(|a| joint(a, Vec3::Z * -0.30));
    let thighs = [-1.0f32, 1.0].map(|s| joint(root, Vec3::new(s * 0.088, 0.0, 0.93)));
    let shins = thighs.map(|t| joint(t, Vec3::Z * -0.46));
    w.insert(root, Figure { torso, head, parts: Vec::new(), arms, fores, thighs, shins, stride: 0.0, speed: 0.0, air: 0.0, swim: 0.0, clock: seed, holds: false, hold: 0.0, fight: Fight::default(), look: [0.0; 2] });
}

/// Moves somebody's joints on by `dt` seconds.
pub fn step(w: &mut World, root: Entity, d: Doing, dt: f32) {
    let Some(f) = w.get_mut::<Figure>(root) else { return };
    let ease = |now: f32, to: f32, quick: f32| now + (to - now) * (1.0 - (-dt * quick).exp());
    f.clock += dt;
    f.speed = ease(f.speed, d.speed, 10.0);
    f.air = ease(f.air, d.airborne as u8 as f32, 12.0);
    f.swim = ease(f.swim, d.swimming as u8 as f32, 6.0);
    f.hold = ease(f.hold, f.holds as u8 as f32, 9.0);
    let v = f.speed;
    // a stride's length grows with speed, so the feet keep up with the ground
    let length = 1.15 + v * 0.26;
    f.stride = (f.stride + (v / length * TAU + d.swimming as u8 as f32 * 2.4) * dt) % TAU;
    let (walk, run) = ((v / 1.6).min(1.0), ((v - 3.0) / 3.2).clamp(0.0, 1.0));
    let ground = (1.0 - f.air) * (1.0 - f.swim);
    let (s, breath) = (f.stride, (f.clock * 1.7).sin());
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;

    let bob = (2.0 * s).cos() * (0.018 + 0.030 * run) * walk * ground;
    let lean = -(0.03 * walk + 0.17 * run) * (1.0 - f.swim) - 0.14 * f.fight.guard - 0.24 * f.fight.kneel + 0.10 * f.fight.cheer - 0.22 * crate::land::smooth(0.44, 0.60, f.fight.blow) * crate::land::smooth(1.0, 0.7, f.fight.blow);
    let sway = s.sin() * walk * ground;
    let torso = (Vec3::Z * (0.95 + bob - 0.012 * walk), Quat::from_rotation_z(-sway * (0.08 + 0.10 * run)) * Quat::from_rotation_x(lean + breath * 0.008) * Quat::from_rotation_y(sway * 0.025));
    let head = Quat::from_rotation_z(sway * (0.06 + 0.08 * run) + f.look[0]) * Quat::from_rotation_x(-lean * 0.8 + f.look[1] + f.swim * 0.95 + breath * 0.012);
    let mut turns: Vec<(Entity, Quat)> = vec![(f.head, head)];
    for (k, side) in [(0usize, -1.0f32), (1, 1.0)] {
        // each leg half a stride behind the other; each arm with the other side's leg
        let a = s + if k == 0 { 0.0 } else { PI };
        let swing = a.sin();
        let lift = (a.cos()).max(0.0);
        let kick = (f.clock * 5.5 + a).sin();
        let thigh = mix(mix(swing * mix(0.44, 0.82, run) * walk + 0.16 * run, if k == 0 { 0.75 } else { -0.15 }, f.air), kick * 0.28 - 0.12, f.swim);
        let knee = mix(mix(-(0.07 + lift * mix(0.75, 1.55, run) * walk + 0.12 * run), if k == 0 { -1.25 } else { -0.55 }, f.air), -0.22 - kick.max(0.0) * 0.3, f.swim);
        let reach = s * 1.0;
        let arm = mix(mix(-swing * mix(0.40, 0.88, run) * walk, -0.35, f.air), 2.35 + reach.sin() * 0.65, f.swim);
        let out = mix(mix(0.17 + 0.02 * breath + 0.05 * run, 0.75, f.air), 0.38 - reach.cos() * 0.42, f.swim);
        let elbow = mix(mix(0.22 + 0.16 * walk + 1.15 * run, 0.75, f.air), 0.35, f.swim);
        // (the right hand's forward on the rod, the left at its butt)
        let (arm, out, elbow) = (mix(arm, if k == 1 { 0.62 } else { 0.10 }, f.hold), mix(out, if k == 1 { 0.02 } else { -0.10 }, f.hold), mix(elbow, if k == 1 { 0.95 } else { 1.45 }, f.hold));
        // (fighting: a wide stance, the shield across, the blade back over the shoulder and down)
        let g = f.fight;
        let (thigh, knee) = (mix(thigh, thigh * 0.7 + if k == 0 { 0.34 } else { -0.16 }, g.guard), mix(knee, knee * 0.7 - 0.30, g.guard));
        let (thigh, knee) = (mix(thigh, if k == 0 { 1.42 } else { 0.10 }, g.kneel), mix(knee, if k == 0 { -1.40 } else { -1.52 }, g.kneel));
        let smooth = crate::land::smooth;
        let (up, down) = (smooth(0.0, 0.42, g.blow) * smooth(0.60, 0.44, g.blow), smooth(0.44, 0.60, g.blow) * smooth(1.0, 0.72, g.blow));
        let (arm, elbow) = if k == 1 { (mix(arm, 0.80 + 1.85 * up - 0.10 * down, g.guard), mix(elbow, 1.25 + 0.25 * up - 0.95 * down, g.guard)) } else { (mix(arm, 0.55 + 0.55 * g.block, g.guard), mix(elbow, 1.15 + 0.45 * g.block, g.guard)) };
        let (arm, elbow) = (mix(arm, if k == 1 { 2.85 } else { 0.3 }, g.cheer), mix(elbow, 0.15, g.cheer));
        let (arm, elbow) = (mix(arm, 0.55, g.kneel), mix(elbow, 0.35, g.kneel));
        let across = if k == 0 { -1.15 * g.guard * (1.0 - g.kneel) * (1.0 - g.cheer) } else { 0.0 };
        turns.push((f.thighs[k], Quat::from_rotation_y(-side * (0.035 + 0.10 * g.guard)) * Quat::from_rotation_x(thigh)));
        turns.push((f.shins[k], Quat::from_rotation_x(knee)));
        turns.push((f.arms[k], Quat::from_rotation_z(across) * Quat::from_rotation_y(-side * out) * Quat::from_rotation_x(arm)));
        turns.push((f.fores[k], Quat::from_rotation_x(elbow)));
    }
    let t = f.torso;
    if let Some(at) = w.get_mut::<Transform>(t) {
        (at.translation, at.rotation) = torso;
    }
    for (e, q) in turns {
        if let Some(at) = w.get_mut::<Transform>(e) {
            at.rotation = q;
        }
    }
}
