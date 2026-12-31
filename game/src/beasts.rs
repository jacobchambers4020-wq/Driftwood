//! The great beasts of the deep: the megalodon, the kraken, the sea snake and the giant crab. Most live in the Calm Belt, a few in the
//! Wild Water, and now and then one strays among the isles. They hunt ships under sail, never swimmers or a ship at a pier. A musician's
//! song makes them gentle. (Jacob, Dec 29, 2026: "giant megalodons krakens", "giant snakes ... giant crabs", "Make most of them in the
//! calm belt", and the musician "calms the creatures that try to attack you".) Models and joints from `blender/beasts.py`; how they move
//! is worked out here.

use crate::land::{hash, smooth};
use crate::play::Play;
use crate::ship::{plan, Ship};
use crate::story::Class;
use crate::weather::{belt, wild};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use hearth_assets::ModelFile;
use hearth_game::models::{upload, Uploaded};
use hearth_game::{Hidden, Model, RendererJobs, Skinned};
use hearth_world::{Entity, Time, Transform, World};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Megalodon,
    Kraken,
    Serpent,
    Crab,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Megalodon, Kind::Kraken, Kind::Serpent, Kind::Crab];
    fn file(self) -> &'static str {
        ["megalodon", "kraken", "serpent", "crab"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["a megalodon", "a kraken", "a great sea snake", "a giant crab"][self as usize]
    }
    /// What the lookout shouts when it's seen, what's said when it strikes, and when it's a musician's ship.
    fn cry(self) -> [&'static str; 3] {
        match self {
            Kind::Megalodon => ["A fin! Megalodon!", "The megalodon rams you!", "The megalodon swims along to your song"],
            Kind::Kraken => ["The water's boiling... Kraken!", "The kraken's got hold of you! Break loose: [A] [D]", "The kraken sways to your song"],
            Kind::Serpent => ["Coils in the water! Sea snake!", "The sea snake strikes!", "The sea snake dances to your song"],
            Kind::Crab => ["That's no island! Giant crab!", "The crab's claw comes down!", "The crab taps its claws to your song"],
        }
    }
    /// How much of a ship one blow takes (of 1).
    fn harm(self) -> f32 {
        [0.20, 0.09, 0.15, 0.17][self as usize]
    }
}

/// One joint: where it is at rest, and which way it runs.
struct Joint {
    name: String,
    at: Vec3,
    turn: f32,
}

struct Plan {
    size: f32,
    joints: Vec<Joint>,
}

fn plans() -> &'static [Plan; 4] {
    static ALL: OnceLock<[Plan; 4]> = OnceLock::new();
    ALL.get_or_init(|| {
        let text = include_str!("../data/beasts.txt");
        Kind::ALL.map(|k| {
            let mut p = Plan { size: 1.0, joints: Vec::new() };
            for l in text.lines() {
                let w: Vec<&str> = l.split_whitespace().collect();
                if w.first() != Some(&k.file()) { continue }
                let n: Vec<f32> = w[2..].iter().filter_map(|v| v.parse().ok()).collect();
                match n.as_slice() {
                    [s] => p.size = *s,
                    [x, y, z, t] => p.joints.push(Joint { name: w[1].into(), at: Vec3::new(*x, *y, *z), turn: *t }),
                    _ => {}
                }
            }
            p
        })
    })
}

/// What one's about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// Below, or lying still, till a ship's near.
    Lurks,
    /// Round about the ship, and shown.
    Stalks,
    /// Going for it.
    Strikes,
    /// Has hold of it.
    Holds,
    /// Going down and away.
    Leaves,
    /// Swimming along, harming nobody.
    Charmed,
}

pub struct Beast {
    pub kind: Kind,
    pub mood: Mood,
    pub at: Vec2,
    pub yaw: f32,
    speed: f32,
    /// How far up it is: 0 out of sight below, 1 as far out of the water as it comes.
    up: f32,
    /// Seconds in this mood, and altogether.
    since: f32,
    clock: f32,
    /// How open its mouth or claws are, and how far through a blow it is (0 to 1).
    gape: f32,
    blow: f32,
    hit: bool,
    /// Blows still to come, and how hard it's held on to.
    blows: i32,
    grip: f32,
    side: f32,
    root: Entity,
    joints: Vec<Entity>,
    /// Where the sea snake's been, for its coils to follow.
    trail: Vec<Vec3>,
    drawn: Vec<Entity>,
    asked: bool,
    /// Which one of its kind: its colours, its size and what's grown on it all go by this.
    look: i32,
    pub big: f32,
}

#[derive(Default)]
pub struct Beasts {
    pub all: Vec<Beast>,
    /// How far's been sailed since the last, and how far till the next.
    sailed: f32,
    next: f32,
    count: i32,
    models: HashMap<Kind, Uploaded>,
    reading: HashMap<Kind, std::thread::JoinHandle<Option<ModelFile>>>,
    /// The last way the wheel was thrown while held.
    threw: f32,
}

/// How many there can be about at once.
fn most() -> usize {
    if crate::low() { 1 } else { 3 }
}

fn ahead(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), yaw.cos())
}

fn toward(from: f32, to: f32, most: f32) -> f32 {
    let d = (to - from + PI).rem_euclid(TAU) - PI;
    from + d.clamp(-most, most)
}

fn deep(p: Vec2) -> bool {
    crate::isles::ISLES.iter().all(|i| p.distance(i.middle()) > i.span() * 0.5 + 60.0) && crate::isles::wall_height(p) < -12.0
}

/// Which it is that comes, by where the ship is and how many have come.
fn which(p: Vec2, n: i32) -> Kind {
    let h = hash(n, 2, 840);
    if belt(p) > 0.5 {
        Kind::ALL[((n as usize) + (h * 1.7) as usize) % 4]
    } else if h < 0.45 {
        Kind::Megalodon
    } else if h < 0.75 {
        Kind::Serpent
    } else {
        Kind::Kraken
    }
}

/// How far a ship goes before another comes.
fn between(p: Vec2, n: i32) -> f32 {
    let h = 0.7 + 0.6 * hash(n, 1, 840);
    h * if belt(p) > 0.5 { 170.0 } else if wild(p) > 0.5 { 1100.0 } else { 4200.0 }
}

impl Beasts {
    pub fn come(&mut self, w: &mut World, kind: Kind, at: Vec2, yaw: f32) {
        let root = w.spawn_named("Beast", Transform { translation: at.extend(-60.0), scale: Vec3::splat(plans()[kind as usize].size), ..Transform::default() });
        let joints = plans()[kind as usize].joints.iter().map(|j| {
            let e = w.spawn();
            w.insert(e, Transform { translation: j.at, rotation: Quat::from_rotation_z(j.turn), ..Transform::default() });
            let _ = w.set_parent(e, Some(root));
            e
        }).collect();
        // (no two alike: Jacob, Dec 29, 2026: "make everyone look different")
        let look = self.count + crate::weather::SEED.get().copied().unwrap_or(0);
        let blows = [3, 1, 3, 3][kind as usize];
        let side = if hash(self.count, 4, 840) < 0.5 { -1.0 } else { 1.0 };
        self.all.push(Beast { kind, mood: Mood::Lurks, at, yaw, speed: 0.0, up: 0.0, since: 0.0, clock: hash(self.count, 5, 840) * 40.0, gape: 0.0, blow: 0.0, hit: false, blows, grip: 0.0, side, root, joints, trail: Vec::new(), drawn: Vec::new(), asked: false, look, big: 0.84 + 0.42 * hash(look, 1, 850) });
        self.count += 1;
    }

    /// No more come (the tests that are about something else).
    #[cfg(test)]
    pub fn quiet(&mut self) {
        (self.next, self.sailed) = (1e9, 0.0);
    }

    fn gone(&mut self, w: &mut World, n: usize) {
        let b = self.all.remove(n);
        b.drawn.iter().chain(&b.joints).chain([&b.root]).for_each(|&e| { w.despawn(e); });
    }
}

/// For the pictures: one by her side, doing something, `since` seconds into it.
pub fn stage(w: &mut World, kind: Kind, mood: Mood, off: Vec2, up: f32, since: f32) {
    let look = std::env::var("SHOT_LOOK").ok().and_then(|v| v.parse().ok());
    let Some((at, yaw)) = w.resource::<Ship>().and_then(|s| s.helm.as_ref()).map(|h| (h.at, h.yaw)) else { return };
    let mut b = w.remove_resource::<Beasts>().unwrap_or_default();
    let there = at + ahead(yaw) * off.y + ahead(yaw - PI / 2.0) * off.x;
    b.come(w, kind, there, crate::play::heading(at - there));
    if let Some(q) = b.all.last_mut() {
        (q.mood, q.up, q.since, q.grip) = (mood, up, since, 1.0);
        if let Some(n) = look { (q.look, q.big) = (n, 0.84 + 0.42 * hash(n, 1, 850)) }
        q.speed = 9.0;
    }
    (b.next, b.sailed) = (1e9, 0.0);
    w.insert_resource(b);
}

/// Whether they're all drawn that should be.
pub fn drawn(w: &World) -> bool {
    w.resource::<Beasts>().is_none_or(|b| b.all.iter().all(|q| !q.drawn.is_empty()))
}

/// Starts reading them, on the side: a captain's going to sea.
fn ready(b: &mut Beasts, w: &mut World) {
    if w.resource::<crate::weather::Skies>().is_none() {
        return; // (nothing's drawn)
    }
    for k in Kind::ALL {
        if !b.models.contains_key(&k) && !b.reading.contains_key(&k) {
            b.reading.insert(k, std::thread::spawn(move || hearth_assets::load(&crate::body::data(&format!("beast_{}{}.glb", k.file(), if crate::low() { "_low" } else { "" }))).ok()));
        }
    }
}

/// How one of them's part is drawn, by which one it is; nothing if this one hasn't got it.
fn looks(kind: Kind, look: i32, part: &str, m: hearth_render::Material) -> Option<hearth_render::Material> {
    let h = |n: i32| hash(look, n, 851);
    // its hide: five colourings of each kind, and a shade either way
    let hides: [[[f32; 3]; 5]; 4] = [
        [[1.0, 1.0, 1.0], [1.9, 1.75, 1.55], [0.50, 0.55, 0.62], [1.25, 0.98, 0.72], [0.70, 1.15, 1.10]],
        [[1.0, 1.0, 1.0], [0.42, 1.5, 3.6], [1.5, 3.4, 1.0], [0.62, 1.2, 4.2], [2.3, 5.5, 5.0]],
        [[1.0, 1.0, 1.0], [6.0, 0.62, 0.42], [2.6, 2.6, 2.7], [3.0, 0.55, 2.0], [5.2, 1.55, 0.35]],
        [[1.0, 1.0, 1.0], [0.30, 1.05, 2.6], [0.55, 0.62, 0.80], [0.52, 1.7, 0.95], [1.25, 2.1, 2.6]],
    ];
    let c = (h(1) * 5.0) as usize % 5;
    let k = 0.85 + 0.3 * h(2);
    let tint = |m: hearth_render::Material, c: [f32; 3]| hearth_render::Material { color: [m.color[0] * c[0] * k, m.color[1] * c[1] * k, m.color[2] * c[2] * k, 1.0], ..m };
    let has = |n: i32, often: f32| h(n) < often;
    match part {
        "hide" | "coils" | "shell" => Some(tint(m, hides[kind as usize][c])),
        "slime" if kind == Kind::Kraken => Some(tint(m, hides[1][c])),
        "slime" if kind == Kind::Serpent => Some(tint(m, [[1.0, 1.0, 1.0], [0.25, 1.2, 5.0], [0.5, 2.6, 4.0], [1.2, 0.4, 2.8]][(h(3) * 4.0) as usize % 4])),
        // lights along it, on some: each its own colour
        "gleam" => has(4, 0.72).then(|| hearth_render::Material { emissive: [[0.3, 1.7, 2.4], [0.5, 2.3, 0.7], [2.3, 0.9, 0.2], [1.6, 0.5, 2.4]][(h(5) * 4.0) as usize % 4], no_shadow: true, ..m }),
        "orb" => Some(hearth_render::Material { color: [[1.0, 0.95, 0.8, 1.0], [1.1, 0.45, 0.25, 1.0], [0.45, 1.0, 0.75, 1.0]][(h(6) * 3.0) as usize % 3], emissive: [0.10, 0.06, 0.02], ..m }),
        "some_barnacle" => has(7, 0.6).then_some(m),
        "some_harpoon" => has(8, 0.5).then_some(m),
        "some_horn" => has(9, 0.65).then_some(m),
        // a crab carries an islet, a wreck or a reef about with it
        "some_palm" => (h(10) < 0.40).then_some(m),
        "some_wreck" => (0.40..0.72).contains(&h(10)).then_some(m),
        "some_coral" => (h(10) >= 0.72 || h(11) < 0.3).then_some(m),
        _ => Some(m),
    }
}

/// Puts one's model on its joints.
fn dress(w: &mut World, r: &mut hearth_render::Renderer) {
    let Some(mut b) = w.remove_resource::<Beasts>() else { return };
    for n in 0..b.all.len() {
        if !b.all[n].asked || !b.all[n].drawn.is_empty() { continue }
        let kind = b.all[n].kind;
        if !b.models.contains_key(&kind) {
            let Some(file) = b.reading.remove(&kind).and_then(|t| t.join().ok().flatten()) else { eprintln!("{} can't be drawn", kind.name()); continue };
            b.models.insert(kind, upload(r, file).0);
        }
        let Some(up) = b.models.get(&kind) else { continue };
        let (joints, fix) = (&plans()[kind as usize].joints, Mat4::from_quat(ModelFile::UP_FIX));
        let (mut drawn, mut last, mut k_) = (Vec::new(), usize::MAX, 0);
        for (part, _, node) in up.parts_with_nodes() {
            k_ = if node == last { k_ + 1 } else { 0 };
            last = node;
            let name = up.file.nodes[node].mesh.and_then(|m| up.file.meshes[m].parts[k_].1).map_or("", |m| up.file.materials[m].name.as_str());
            let Some(material) = looks(kind, b.all[n].look, name.rsplit(':').next().unwrap_or(name), part.material) else { continue };
            let Some(skin) = up.file.nodes[node].skin.map(|s| &up.file.skins[s]) else { continue };
            let mut s = Skinned { bones: Vec::new(), inverse_bind: Vec::new() };
            for &j in &skin.joints {
                let Some(k) = joints.iter().position(|q| q.name == up.file.nodes[j].name) else { continue };
                s.bones.push(b.all[n].joints[k]);
                s.inverse_bind.push(Mat4::from_rotation_translation(Quat::from_rotation_z(joints[k].turn), joints[k].at).inverse() * fix);
            }
            let e = w.spawn();
            w.insert(e, Transform::default());
            let _ = w.set_parent(e, Some(b.all[n].root));
            w.insert(e, Model { mesh: part.mesh, material });
            w.insert(e, s);
            drawn.push(e);
        }
        b.all[n].drawn = drawn;
    }
    w.insert_resource(b);
}

/// Each frame.
pub fn system(w: &mut World) {
    let mut b = w.remove_resource::<Beasts>().unwrap_or_default();
    let (Some(mut p), Some(mut s)) = (w.remove_resource::<Play>(), w.remove_resource::<Ship>()) else { return };
    let paused = p.paused || p.map > 0 || p.journal;
    let dt = if paused { 0.0 } else { w.resource::<Time>().map_or(0.0, |t| t.delta).clamp(0.0, 0.1) };
    let rudder = s.helm.as_ref().map_or(0.0, |h| h.rudder);
    let wrecked = if dt > 0.0 { hunt(&mut b, w, &mut p, &mut s, rudder, dt) } else { false };
    let ship = s.helm.as_ref().map(|h| (h.at, h.yaw, s.design.hull()));
    w.insert_resource(p);
    w.insert_resource(s);
    for q in &mut b.all {
        pose(q, w, ship);
    }
    // off the card till it's needed there
    let ask = b.all.iter_mut().filter(|q| !q.asked && b.reading.get(&q.kind).is_none_or(|t| t.is_finished())).map(|q| q.asked = true).count() > 0;
    if ask && w.resource::<crate::weather::Skies>().is_some() {
        let mut jobs = w.remove_resource::<RendererJobs>().unwrap_or_default();
        jobs.0.push(Box::new(dress));
        w.insert_resource(jobs);
    }
    w.insert_resource(b);
    if wrecked {
        wreck(w);
    }
}

/// She's had all she can take: captain and ship wash up at the nearest pier, and she's patched up there.
fn wreck(w: &mut World) {
    let Some(mut p) = w.remove_resource::<Play>() else { return };
    let n = w.resource::<Ship>().and_then(|s| s.helm.as_ref()).map_or(0, |h| crate::isles::nearest(h.at));
    crate::sail::leave(&mut p, w, Some(n));
    let (dock, yaw) = p.docks[n];
    p.go(w, dock, yaw);
    (p.isle, p.dark) = (n, 1.0);
    p.story.news = Some((format!("Wrecked! You wash up at {}, and they patch her up", crate::isles::ISLES[n].name), 0.0));
    if let Some(s) = w.resource_mut::<Ship>() {
        s.hurt = 0.0;
    }
    w.insert_resource(p);
}

fn hunt(b: &mut Beasts, w: &mut World, p: &mut Play, s: &mut Ship, rudder: f32, dt: f32) -> bool {
    let hull = s.design.hull();
    s.shake = (s.shake - dt * 1.4).max(0.0);
    s.held = 0.0;
    let Some(h) = &mut s.helm else {
        // (nobody under sail to hunt: they go back down)
        for n in (0..b.all.len()).rev() {
            let q = &mut b.all[n];
            if q.mood != Mood::Leaves { (q.mood, q.since) = (Mood::Leaves, 0.0) }
            leave(q, dt);
            if q.up <= 0.01 && q.since > 2.0 { b.gone(w, n) }
        }
        return false;
    };
    ready(b, w);
    let sings = p.story.class == Some(Class::Musician);
    let long = plan(hull).long;
    let side = plan(hull).side();

    // another comes, now and then: up ahead, or off to one side
    b.sailed += h.speed.abs() * dt + if belt(h.at) > 0.5 { 2.5 * dt } else { 0.0 };
    if b.next <= 0.0 {
        b.next = between(h.at, b.count);
    }
    if b.next < 1e8 && b.sailed > b.next.min(between(h.at, b.count)) && b.all.len() < most() {
        let kind = which(h.at, b.count);
        let a = h.yaw + (hash(b.count, 3, 840) - 0.5) * if kind == Kind::Crab { 0.5 } else { 2.0 };
        let at = h.at + ahead(a) * match kind { Kind::Crab => 210.0, Kind::Kraken => 95.0, _ => 150.0 };
        (b.sailed, b.next) = (0.0, 0.0);
        // (not two of a kind, nor in the shallows)
        if deep(at) && b.all.iter().all(|q| q.kind != kind && q.at.distance(at) > 60.0) {
            b.come(w, kind, at, hash(b.count, 6, 840) * TAU);
        } else {
            (b.count, b.sailed) = (b.count + 1, between(h.at, b.count) * 0.7);
        }
    }

    let mut blow: Option<(Kind, Vec2)> = None;
    let mut news = None;
    for n in (0..b.all.len()).rev() {
        let q = &mut b.all[n];
        q.since += dt;
        q.clock += dt;
        let to = h.at - q.at;
        let far = to.length();
        let turn = |q: &mut Beast, a: f32, k: f32| q.yaw = toward(q.yaw, a, k * dt);
        let set = |q: &mut Beast, m: Mood| (q.mood, q.since, q.hit, q.blow) = (m, 0.0, false, 0.0);
        let ease = |a: &mut f32, to: f32, k: f32| *a += (to - *a) * (1.0 - (-dt * k).exp());
        if sings && !matches!(q.mood, Mood::Charmed | Mood::Leaves) && far < 130.0 {
            set(q, Mood::Charmed);
            news = Some(q.kind.cry()[2]);
        }
        if (far > 420.0 || !deep(h.at)) && q.mood != Mood::Leaves {
            set(q, Mood::Leaves);
        }
        let round = crate::play::heading(to.perp() * q.side + to * ((far - long * 0.5 - 34.0) / 40.0).clamp(-0.8, 1.6));
        match (q.mood, q.kind) {
            (Mood::Leaves, _) => {
                leave(q, dt);
                if q.up <= 0.01 && q.since > 3.0 {
                    b.gone(w, n);
                }
                continue;
            }
            (Mood::Charmed, k) => {
                // alongside, a ship's length off, keeping her pace
                let berth = h.at + ahead(h.yaw - PI / 2.0 * q.side) * (side + if k == Kind::Kraken { 30.0 } else if k == Kind::Crab { 26.0 } else { 17.0 }) + ahead(h.yaw) * long * 0.15;
                let d = berth - q.at;
                if d.length() > 7.0 { turn(q, crate::play::heading(d), 1.2) } else { turn(q, h.yaw, 0.9) }
                let want = (h.speed.max(0.0) + (d.dot(ahead(q.yaw)) * 0.35).clamp(-3.0, 7.0)).max(if matches!(k, Kind::Megalodon | Kind::Serpent) { 2.5 } else { 0.0 });
                ease(&mut q.speed, want, 1.0);
                ease(&mut q.up, if k == Kind::Serpent { 0.75 } else { 0.85 }, 0.8);
                ease(&mut q.gape, 0.12, 2.0);
                q.at += ahead(q.yaw) * q.speed * dt;
                if q.since > 75.0 { set(q, Mood::Leaves) }
            }
            (Mood::Lurks, Kind::Crab) => {
                // lies like an islet, its back out of the water, till she's near
                ease(&mut q.up, 0.30, 0.9);
                if far < long * 0.5 + 52.0 || q.since > 60.0 && far < 160.0 {
                    set(q, Mood::Stalks);
                    news = Some(q.kind.cry()[0]);
                }
            }
            (Mood::Lurks, _) => {
                let k = if q.kind == Kind::Kraken { 6.0 } else { 12.0 };
                turn(q, crate::play::heading(to), 1.0);
                ease(&mut q.speed, k, 1.0);
                q.at += ahead(q.yaw) * q.speed * dt;
                if far < long * 0.5 + if q.kind == Kind::Kraken { 45.0 } else { 80.0 } || q.since > 14.0 {
                    set(q, Mood::Stalks);
                    news = Some(q.kind.cry()[0]);
                }
            }
            (Mood::Stalks, Kind::Crab) => {
                turn(q, crate::play::heading(to), 0.9);
                ease(&mut q.up, 1.0, 1.1);
                ease(&mut q.gape, 0.8, 2.0);
                let reach = side + 21.0;
                ease(&mut q.speed, if far > reach { 7.5 } else { 0.0 }, 1.6);
                q.at += to.normalize_or_zero() * q.speed * dt;
                if far < reach + 7.0 && q.since > 2.2 { set(q, Mood::Strikes) }
                if q.since > 26.0 { set(q, Mood::Leaves) }
            }
            (Mood::Stalks, Kind::Kraken) => {
                turn(q, crate::play::heading(to), 0.8);
                ease(&mut q.up, 0.92, 0.7);
                let reach = side + 15.0;
                ease(&mut q.speed, if far > reach { 13.0 } else { 0.0 }, 1.4);
                q.at += to.normalize_or_zero() * q.speed * dt;
                if far < reach + 5.0 && q.since > 2.6 {
                    set(q, Mood::Holds);
                    (q.grip, b.threw) = (1.0, 0.0);
                    news = Some(q.kind.cry()[1]);
                }
                if q.since > 24.0 { set(q, Mood::Leaves) }
            }
            (Mood::Stalks, k) => {
                // round and round her, the fin (or the coils) showing
                turn(q, round, 1.0);
                ease(&mut q.speed, (h.speed.abs() * 0.9 + 7.0).max(11.0), 1.0);
                ease(&mut q.up, if k == Kind::Megalodon { 0.42 } else { 0.62 }, 1.2);
                ease(&mut q.gape, 0.15, 2.0);
                q.at += ahead(q.yaw) * q.speed * dt;
                if q.since > 6.5 + 3.0 * hash(q.blows, 8, 841) { set(q, Mood::Strikes) }
            }
            (Mood::Strikes, Kind::Crab) => {
                turn(q, crate::play::heading(to), 0.6);
                q.blow = (q.since / 1.7).min(1.0);
                q.gape = if q.blow < 0.5 { 1.0 } else { 0.1 };
                if q.blow > 0.52 && !q.hit {
                    q.hit = true;
                    if far < side + 31.0 { blow = Some((q.kind, to.normalize_or_zero())) }
                }
                if q.blow >= 1.0 {
                    q.blows -= 1;
                    let m = if q.blows > 0 { Mood::Stalks } else { Mood::Leaves };
                    set(q, m);
                }
            }
            (Mood::Strikes, k) => {
                // straight at her side, mouth open
                let near = side + if k == Kind::Megalodon { 11.0 } else { 9.0 };
                if !q.hit { turn(q, crate::play::heading(to + ahead(h.yaw) * h.speed * (far / 30.0)), 1.9) } else { turn(q, round, 1.3) }
                ease(&mut q.speed, if q.hit { 12.0 } else { h.speed.abs() * 0.6 + 22.0 }, 1.5);
                ease(&mut q.up, if q.hit { 0.2 } else { 1.0 }, if q.hit { 1.2 } else { 2.2 });
                ease(&mut q.gape, if q.hit { 0.1 } else { smooth(75.0, 25.0, far) }, 5.0);
                q.blow = smooth(60.0, near, far);
                q.at += ahead(q.yaw) * q.speed * dt;
                if far < near && !q.hit {
                    q.hit = true;
                    q.since = 0.0;
                    q.side = -q.side;
                    blow = Some((k, to.normalize_or_zero()));
                }
                if q.hit && q.since > 2.2 || q.since > 11.0 {
                    q.blows -= q.hit as i32;
                    let m = if q.blows > 0 { Mood::Stalks } else { Mood::Leaves };
                    set(q, m);
                }
            }
            (Mood::Holds, _) => {
                // its arms are round her; throw the wheel from side to side to break them loose
                let reach = side + 13.0;
                turn(q, crate::play::heading(to), 1.2);
                q.at += to.normalize_or_zero() * (far - reach) * (1.0 - (-dt * 2.0).exp());
                s.held = 1.0;
                h.speed *= (-dt * 1.8f32).exp();
                let was = q.blow;
                q.blow = (q.since * 0.42).fract();
                if q.blow > 0.55 && was <= 0.55 { blow = Some((q.kind, to.normalize_or_zero())) }
                if rudder.abs() > 0.35 && rudder.signum() != b.threw {
                    b.threw = rudder.signum();
                    q.grip -= 0.17;
                }
                if q.grip <= 0.0 || q.since > 16.0 {
                    set(q, Mood::Leaves);
                    news = Some("You break loose!");
                }
            }
        }
    }
    if let Some((k, way)) = blow {
        s.hurt += k.harm() * [1.25, 1.0, 0.8][hull];
        s.shake = 1.0;
        h.at += way * if crate::sail::touches(w, h.at + way * 3.5, h.yaw, hull, 0.0).is_none() { 3.5 } else { 0.0 };
        h.yaw += 0.10 * ahead(h.yaw).perp_dot(way).signum();
        h.speed *= 0.6;
        if k != Kind::Kraken { news = Some(k.cry()[1]) }
    }
    if let Some(t) = news {
        p.story.news = Some((t.into(), 0.0));
    }
    s.hurt >= 1.0
}

fn leave(q: &mut Beast, dt: f32) {
    q.since += dt;
    q.clock += dt;
    q.up = (q.up - dt * 0.45).max(0.0);
    q.gape *= 1.0 - (dt * 2.0).min(1.0);
    q.at += ahead(q.yaw) * q.speed.clamp(3.0, 9.0) * dt;
}

/// A frame running along `y`, its top toward `up`.
fn along(y: Vec3, up: Vec3) -> Quat {
    let y = y.normalize_or(Vec3::Y);
    let x = y.cross(up).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

/// Puts a beast's joints where they go just now.
fn pose(q: &mut Beast, w: &mut World, ship: Option<(Vec2, f32, usize)>) {
    let plan_ = &plans()[q.kind as usize];
    let (size, t, big) = (plan_.size * q.big, q.clock, q.big);
    let sea = crate::sea::rise(w, q.at) * if q.kind == Kind::Crab { 0.4 } else { 0.8 };
    let e3 = |a: f32, b: f32, k: f32| a + (b - a) * k;
    let mut set: Vec<(Vec3, Quat)> = plan_.joints.iter().map(|j| (j.at, Quat::from_rotation_z(j.turn))).collect();
    let mut root = Transform { translation: q.at.extend(0.0), rotation: Quat::from_rotation_z(q.yaw), scale: Vec3::splat(size) };
    match q.kind {
        Kind::Megalodon => {
            // its back (and the fin) show at 0.4, and it's half out with its head up when it strikes
            root.translation.z = sea + big * if q.up < 0.42 { e3(-13.0, -3.7, q.up / 0.42) } else { e3(-3.7, -1.0, (q.up - 0.42) / 0.58) };
            root.rotation *= Quat::from_rotation_x(0.20 * smooth(0.55, 1.0, q.up) + 0.03 * (t * 0.7).sin()) * Quat::from_rotation_y(0.10 * (t * 0.5).sin());
            let beat = t * (1.7 + q.speed * 0.10);
            let (mut at, mut a) = (Vec3::ZERO, 0.0f32);
            for i in 0..7 {
                let k = i as f32 / 6.0;
                let bend = (0.04 + 0.30 * k * k) * (beat - k * 2.6).sin();
                let step = if i == 0 { plan_.joints[0].at } else { plan_.joints[i].at - plan_.joints[i - 1].at };
                at += if i == 0 { step } else { Quat::from_rotation_z(a) * step };
                a = bend;
                set[i] = (at, Quat::from_rotation_z(bend));
            }
            let head = Mat4::from_rotation_translation(set[0].1, set[0].0);
            let (_, r, at) = (head * Mat4::from_translation(plan_.joints[7].at - plan_.joints[0].at) * Mat4::from_rotation_x(-0.52 * q.gape)).to_scale_rotation_translation();
            set[7] = (at, r);
        }
        Kind::Kraken => {
            root.translation.z = sea + big * e3(-19.0, -1.6, q.up) + 0.35 * (t * 0.9).sin();
            let lean = 0.05 * (t * 0.6).sin();
            set[0].1 = Quat::from_rotation_x(-0.06 + lean) * Quat::from_rotation_y(0.05 * (t * 0.43).sin());
            let inv = root.rotation.inverse();
            for k in 0..8 {
                let base = plan_.joints[1 + k * 9].at;
                let out = Vec3::new(base.x, base.y, 0.0).normalize();
                let side = Vec3::new(-out.y, out.x, 0.0);
                let len = plan_.joints[2 + k * 9].at.distance(base);
                // arms on the ship's side go over and round her when she's held; the rest writhe up out of the water
                let front = out.y;
                let slam = if q.mood == Mood::Holds { smooth(0.0, 0.35, q.blow) - smooth(0.40, 0.56, q.blow) } else { 0.0 };
                let (mut at, mut d) = (base, out);
                let ph = t * 0.85 + k as f32 * 1.9;
                for j in 0..9 {
                    let u = j as f32 / 8.0;
                    set[1 + k * 9 + j] = (at, along(d, if d.z.abs() > 0.9 { -out } else { Vec3::Z }));
                    let free = out * (0.75 - 0.9 * u) + Vec3::Z * (0.95 * (1.0 - u * 0.9) - 1.3 * smooth(0.55, 1.0, u) + 0.25 * (ph - u * 3.0).sin()) + side * (0.65 * (ph * 0.8 - u * 4.2).sin() * (0.3 + u));
                    let want = match ship {
                        Some((sat, _, _)) if q.mood == Mood::Holds && front > 0.2 => {
                            // up, over her rail and down the far side
                            let to = inv * (sat.extend(0.0) - root.translation) / size;
                            let across = Vec3::new(to.x, to.y, 0.0).normalize_or(Vec3::Y);
                            let fan = side * (out.x.signum() * 0.35 * (1.0 - u));
                            let raise = if k % 2 == 0 { slam } else { 0.15 };
                            across * (0.55 + 0.6 * smooth(0.2, 0.6, u)) + fan + Vec3::Z * (1.25 * (1.0 - u * 1.65) + 1.5 * raise * (1.0 - u * 0.6)) + side * 0.18 * (ph * 1.4 - u * 5.0).sin()
                        }
                        _ => free,
                    };
                    d = (d * 0.35 + want.normalize_or(out) * 0.65).normalize_or(out);
                    at += d * len;
                }
            }
        }
        Kind::Serpent => {
            // the head leads, rearing up to strike; the coils go where it's been, in and out of the water
            let rear = smooth(0.66, 1.0, q.up);
            let head = q.at.extend(sea + e3(-9.0, 1.1, (q.up / 0.62).min(1.0)) + 7.5 * rear * (1.0 - 0.75 * q.blow) + 0.5 * (t * 1.3).sin());
            root = Transform { translation: head, rotation: Quat::IDENTITY, scale: Vec3::splat(size) };
            let link = plan_.joints[1].at.distance(plan_.joints[0].at) * size;
            let back = -ahead(q.yaw).extend(0.0);
            if q.trail.is_empty() {
                q.trail = (0..26).map(|i| head + back * link * i as f32).collect();
            }
            q.trail[0] = head + back * 0.34 * size * 0.6;
            for i in 1..26 {
                let was = q.trail[i - 1];
                let mut here = q.trail[i];
                // humps that run down it, and none on the neck when it rears
                let k = i as f32;
                let hump = 2.3 * (k * 0.92 - t * 1.9).sin() - 0.9;
                let z = sea + hump * smooth(0.0, 0.5, q.up) - 9.0 * (1.0 - smooth(0.0, 0.5, q.up));
                let neck = smooth(6.0, 1.0, k) * smooth(0.35, 0.7, q.up);
                here.z = e3(z, e3(was.z, z, 0.25), neck);
                let sway = Vec2::new(-back.y, back.x) * 0.05 * (k * 0.7 - t * 2.0).sin();
                let d = here - was + sway.extend(0.0);
                q.trail[i] = was + d.normalize_or(back) * link;
            }
            let face = {
                let level = ahead(q.yaw).extend(0.10 - 0.38 * rear - 0.4 * q.blow * rear);
                along(level, Vec3::Z)
            };
            // (the head's own joint is the first of the spine)
            set[0] = ((q.trail[0] - head) / size, face);
            for i in 1..26 {
                let d = (q.trail[i - 1] - q.trail[(i + 1).min(25)]).normalize_or(-back);
                set[i] = ((q.trail[i] - head) / size, along(d, Vec3::Z));
            }
            let h = Mat4::from_rotation_translation(set[0].1, set[0].0);
            let n = 26;
            let (_, r, at) = (h * Mat4::from_translation(plan_.joints[n].at - plan_.joints[0].at) * Mat4::from_rotation_x(0.10 - 0.62 * q.gape)).to_scale_rotation_translation();
            set[n] = (at, r);
        }
        Kind::Crab => {
            root.translation.z = sea + big * e3(-7.0, 1.3, q.up) + 0.22 * (t * 0.8).sin();
            root.rotation *= Quat::from_rotation_x(0.10 * smooth(0.5, 1.0, q.up) + 0.02 * (t * 0.9).sin()) * Quat::from_rotation_y(0.025 * (t * 0.7).sin());
            let find = |n: &str| plan_.joints.iter().position(|j| j.name == n);
            let walk = t * (1.1 + q.speed * 0.5);
            let tuck = 1.0 - smooth(0.25, 0.8, q.up);
            for (s, side) in [(-1.0f32, "L"), (1.0, "R")] {
                for i in 0..4 {
                    let (Some(a), Some(b)) = (find(&format!("leg{side}{i}")), find(&format!("shin{side}{i}"))) else { continue };
                    let ph = walk * 2.0 + i as f32 * PI * 0.5 + if s > 0.0 { PI } else { 0.0 };
                    let swing = Quat::from_rotation_z(0.16 * ph.sin()) * Quat::from_rotation_y(-s * (0.10 * ph.cos().max(0.0) + 0.45 * tuck));
                    let hip = Mat4::from_rotation_translation(swing, plan_.joints[a].at);
                    let (_, r, at) = (hip * Mat4::from_translation(plan_.joints[b].at - plan_.joints[a].at) * Mat4::from_rotation_y(s * (0.10 * ph.cos() + 0.5 * tuck))).to_scale_rotation_translation();
                    (set[a], set[b]) = ((plan_.joints[a].at, swing), (at, r));
                }
                let (Some(a), Some(b), Some(c)) = (find(&format!("arm{side}")), find(&format!("palm{side}")), find(&format!("finger{side}"))) else { continue };
                // the big right claw goes up, and comes down; the other's held out, snapping
                let hit = if s > 0.0 && q.mood == Mood::Strikes { smooth(0.0, 0.40, q.blow) * 1.15 - 1.75 * smooth(0.42, 0.54, q.blow) + 0.60 * smooth(0.75, 1.0, q.blow) } else { 0.0 };
                let idle = 0.22 * (t * 1.1 + s).sin() * (1.0 - tuck);
                let raise = 0.25 * (1.0 - tuck) + 0.10 * idle + hit * 0.55;
                let arm = Mat4::from_translation(plan_.joints[a].at) * Mat4::from_rotation_x(raise - 0.35 * tuck);
                let palm = arm * Mat4::from_translation(plan_.joints[b].at - plan_.joints[a].at) * Mat4::from_rotation_z(-s * 0.15 * idle) * Mat4::from_rotation_x(raise * 1.2 + hit * 0.6);
                let snap = if s < 0.0 && q.gape > 0.4 { 0.5 + 0.5 * (t * 5.0).sin() } else { q.gape };
                let finger = palm * Mat4::from_translation(plan_.joints[c].at - plan_.joints[b].at) * Mat4::from_rotation_x(0.42 * snap - 0.04);
                for (n, m) in [(a, arm), (b, palm), (c, finger)] {
                    let (_, r, at) = m.to_scale_rotation_translation();
                    set[n] = (at, r);
                }
            }
        }
    }
    if let Some(r) = w.get_mut::<Transform>(q.root) {
        *r = root;
    }
    for (e, (at, turn)) in q.joints.iter().zip(set) {
        if let Some(r) = w.get_mut::<Transform>(*e) {
            (r.translation, r.rotation) = (at, turn);
        }
    }
    let hide = q.up <= 0.012;
    for &e in &q.drawn {
        if hide != w.has::<Hidden>(e) {
            if hide { w.insert(e, Hidden); } else { w.remove::<Hidden>(e); }
        }
    }
}
