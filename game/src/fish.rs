//! What lives in the sea and is only its own size: shoals of small fish by the piers and in the shallows, fish that jump, and sharks
//! out where it's deep; and fishing for them with a rod, from anywhere dry with water in front of it. (The monsters aren't here.)

use crate::isles::{nearest, ISLES};
use crate::land::hash;
use crate::place::Here;
use crate::play::{Play, MIDDLE};
use crate::ship::Ship;
use crate::story::{Class, Who, LOCALS};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Stroke};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_assets::ModelFile;
use hearth_game::models::Skinned;
use hearth_game::{Hidden, Input, Model, Orbit, Walker};
use hearth_physics::Physics;
use hearth_render::Renderer;
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{PI, TAU};

/// A kind of fish: its name, its model, how long that is and how far along it the tail's root is, what one weighs (least, most), what
/// a middling one fetches, and what's said of it.
pub struct Kind {
    pub name: &'static str,
    model: &'static str,
    long: f32,
    root: f32,
    kg: (f32, f32),
    coins: f32,
    about: &'static str,
}

pub const KINDS: [Kind; 6] = [
    Kind { name: "Silverling", model: "silverling", long: 0.24, root: 0.80, kg: (0.10, 0.35), coins: 2.0, about: "Supper, if you catch nine more" },
    Kind { name: "Sunfin", model: "sunfin", long: 0.34, root: 0.80, kg: (0.3, 0.9), coins: 5.0, about: "Bright as a lantern and about as clever" },
    Kind { name: "Rosejack", model: "rosejack", long: 0.52, root: 0.80, kg: (1.0, 3.6), coins: 9.0, about: "They fight like that all the way to the pan" },
    Kind { name: "Barred Runner", model: "runner", long: 0.58, root: 0.82, kg: (0.8, 4.5), coins: 8.0, about: "Never still, even now" },
    Kind { name: "Moonplate", model: "moonplate", long: 0.62, root: 0.82, kg: (2.0, 7.0), coins: 15.0, about: "Comes up from the deep to look at the moon" },
    Kind { name: "Old King", model: "kingfish", long: 1.45, root: 0.82, kg: (18.0, 62.0), coins: 60.0, about: "Older than the pier. They'll talk about this one" },
];

/// How common each kind is by each isle, and out in the open sea.
const WATERS: [[f32; 6]; 69] = [
    [6.0, 3.0, 2.0, 1.0, 0.0, 0.3],
    [7.0, 1.0, 1.0, 3.0, 0.0, 0.3],
    [2.0, 1.0, 6.0, 1.0, 1.0, 0.4],
    [3.0, 6.0, 2.0, 0.0, 2.0, 0.3],
    [4.0, 5.0, 3.0, 0.0, 0.0, 0.4],
    [2.0, 0.0, 1.0, 5.0, 3.0, 0.5],
    [6.0, 2.0, 2.0, 2.0, 0.0, 0.3],
    [6.0, 3.0, 1.0, 2.0, 0.0, 0.3],
    [2.0, 0.0, 4.0, 4.0, 1.0, 0.6],
    [5.0, 4.0, 1.0, 0.0, 1.0, 0.8],
    [2.0, 6.0, 3.0, 0.0, 3.0, 0.4],
    [4.0, 1.0, 2.0, 5.0, 1.0, 0.4],
    [5.0, 2.0, 5.0, 1.0, 0.0, 0.3],
    [3.0, 2.0, 4.0, 3.0, 2.0, 0.6],
    [2.0, 1.0, 5.0, 4.0, 0.0, 0.5],
    [3.0, 5.0, 1.0, 2.0, 3.0, 0.7],
    [5.0, 5.0, 4.0, 0.0, 1.0, 0.3],
    [4.0, 3.0, 1.0, 1.0, 4.0, 0.5],
    [2.0, 6.0, 3.0, 3.0, 2.0, 0.5],
    [5.0, 4.0, 1.0, 4.0, 0.0, 0.4],
    [6.0, 2.0, 4.0, 1.0, 1.0, 0.4],
    [3.0, 6.0, 1.0, 2.0, 1.0, 0.5],
    [2.0, 5.0, 6.0, 1.0, 3.0, 0.6],
    [6.0, 5.0, 2.0, 1.0, 1.0, 0.3],
    [1.0, 0.0, 3.0, 5.0, 5.0, 0.8],
    [4.0, 3.0, 2.0, 3.0, 1.0, 0.4],
    [3.0, 5.0, 4.0, 0.0, 2.0, 0.6],
    [1.0, 6.0, 3.0, 2.0, 2.0, 0.5],
    [6.0, 3.0, 1.0, 3.0, 1.0, 0.4],
    [4.0, 2.0, 5.0, 3.0, 2.0, 0.7],
    [6.0, 4.0, 3.0, 1.0, 0.0, 0.3],
    [5.0, 4.0, 2.0, 3.0, 1.0, 0.4],
    [4.0, 1.0, 4.0, 5.0, 1.0, 0.5],
    [3.0, 3.0, 3.0, 3.0, 3.0, 0.9],
    [2.0, 3.0, 5.0, 3.0, 5.0, 1.0],
    [3.0, 5.0, 2.0, 2.0, 4.0, 0.5],
    [5.0, 2.0, 3.0, 1.0, 0.0, 0.4],
    [3.0, 1.0, 4.0, 3.0, 1.0, 0.5],
    [4.0, 6.0, 2.0, 1.0, 2.0, 0.4],
    [5.0, 2.0, 2.0, 2.0, 0.0, 0.4],
    [6.0, 4.0, 1.0, 0.0, 1.0, 0.3],
    [4.0, 5.0, 2.0, 2.0, 2.0, 0.4],
    [4.0, 1.0, 4.0, 2.0, 0.0, 0.5],
    [3.0, 2.0, 3.0, 3.0, 2.0, 0.6],
    [4.0, 2.0, 3.0, 2.0, 1.0, 0.5],
    [5.0, 3.0, 2.0, 1.0, 1.0, 0.4],
    [2.0, 1.0, 5.0, 3.0, 2.0, 0.6],
    [4.0, 2.0, 4.0, 2.0, 0.0, 0.4],
    [6.0, 4.0, 2.0, 1.0, 1.0, 0.3],
    [1.0, 1.0, 3.0, 4.0, 5.0, 0.9],
    [3.0, 4.0, 3.0, 3.0, 2.0, 0.5],
    [5.0, 3.0, 2.0, 2.0, 1.0, 0.5],
    [2.0, 3.0, 1.0, 4.0, 4.0, 0.5],
    [1.0, 1.0, 1.0, 4.0, 5.0, 0.6],
    [1.0, 2.0, 5.0, 5.0, 3.0, 0.6],
    [2.0, 1.0, 3.0, 2.0, 1.0, 0.6],
    [3.0, 2.0, 2.0, 3.0, 3.0, 0.6],
    [1.0, 5.0, 3.0, 4.0, 5.0, 0.5],
    [2.0, 2.0, 4.0, 3.0, 1.0, 0.6],
    [1.0, 3.0, 5.0, 3.0, 5.0, 0.5],
    [4.0, 4.0, 5.0, 3.0, 4.0, 0.8],
    [2.0, 2.0, 3.0, 3.0, 1.0, 0.4],
    [1.0, 4.0, 3.0, 5.0, 5.0, 0.8],
    [3.0, 2.0, 2.0, 1.0, 4.0, 0.5],
    [4.0, 3.0, 2.0, 3.0, 4.0, 0.6],
    [5.0, 2.0, 3.0, 1.0, 1.0, 0.5],
    [3.0, 5.0, 5.0, 2.0, 1.0, 0.6],
    [2.0, 3.0, 4.0, 1.0, 1.0, 0.6],
    [1.0, 3.0, 3.0, 1.0, 3.0, 0.6],
];
const OPEN: [f32; 6] = [1.0, 0.0, 1.0, 5.0, 4.0, 1.0];

/// Who'll buy a catch, one on every isle (the fisher on Driftwood besides).
const BUYERS: [&str; 69] = ["nan", "tolly", "shale", "quill", "quay", "dory", "dot", "tack", "annie", "nacre", "tolling", "pinch", "marrow", "scupper", "tide", "hana", "morel", "kellan", "tether", "twig", "nugget", "rill", "bale", "static", "trill", "shard", "simmer", "sencha", "plinth", "drizzle", "ballast", "windfall", "bauble", "splinter", "goltan", "hadi", "petra", "sorrel", "brush", "safia", "corin", "gorda", "menna", "crust", "delve", "brine", "sluicer", "prick", "inky", "gapswift", "gno", "woad", "edda", "gudrun", "pike_", "ulf", "simmerling", "snag", "tansel", "orrin", "cinderpaw", "minnow_", "slush", "rowan_", "beeswax", "posy", "bosun_", "mush", "dolm"];

/// What's been caught.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Creel {
    /// How many of each kind there are to sell, and what they'd all fetch.
    pub has: [u32; 6],
    pub worth: u32,
    /// How many of each have ever been caught, and the heaviest.
    pub ever: [u32; 6],
    pub best: [f32; 6],
}

impl Creel {
    pub fn count(&self) -> u32 {
        self.has.iter().sum()
    }

    /// Puts one in; whether it's the heaviest yet of a kind that's been caught before.
    fn put(&mut self, kind: usize, kg: f32) -> bool {
        let best = self.ever[kind] > 0 && kg > self.best[kind];
        self.has[kind] += 1;
        self.ever[kind] += 1;
        self.best[kind] = self.best[kind].max(kg);
        self.worth += price(kind, kg);
        best
    }

    /// For the save: one line, as `read` takes it.
    pub fn write(&self) -> String {
        let all: Vec<String> = self.has.iter().chain(&self.ever).map(|n| n.to_string()).chain(self.best.iter().map(|b| format!("{b:.2}"))).collect();
        format!("creel {} {}\n", self.worth, all.join(" "))
    }

    pub fn read(text: &str) -> Creel {
        let n: Vec<f32> = text.split_whitespace().map(|v| v.parse().ok().filter(|v: &f32| v.is_finite() && *v >= 0.0).unwrap_or(0.0)).collect();
        let at = |k: usize| n.get(k).copied().unwrap_or(0.0);
        Creel { worth: at(0) as u32, has: std::array::from_fn(|k| at(1 + k) as u32), ever: std::array::from_fn(|k| at(7 + k) as u32), best: std::array::from_fn(|k| at(13 + k)) }
    }
}

fn price(kind: usize, kg: f32) -> u32 {
    let k = &KINDS[kind];
    ((k.coins * kg * 2.0 / (k.kg.0 + k.kg.1)).round() as u32).max(1)
}

/// How the fishing's going.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// The rod's put away.
    Away,
    Cast { t: f32 },
    Wait { left: f32, nudge: f32 },
    /// Something's got hold of it: how long there is to strike.
    Bite { left: f32 },
    /// Winding it in: how far off it still is (1 where it was hooked), how near the line is to breaking, and whether it's running.
    Reel { kind: usize, kg: f32, off: f32, strain: f32, runs: bool, turn: f32 },
    Show { kind: usize, kg: f32, best: bool, t: f32 },
}

struct Shoal {
    kind: usize,
    home: Vec2,
    /// The highest of the bottom round about.
    floor: f32,
    fish: Vec<(Entity, Entity)>,
}

struct Shark {
    root: Entity,
    bones: [Entity; 6],
    at: Vec2,
    yaw: f32,
    z: f32,
    speed: f32,
    phase: f32,
    aim: Vec2,
    think: f32,
    /// How long it's been round a swimmer, and how long till it'll try again.
    hunts: f32,
    full: f32,
}

/// Every fish in the sea (that's drawn), the sharks, and the captain's rod.
pub struct Fish {
    pub line: Line,
    /// Where a cast would land from here, if it's anywhere to fish.
    pub offer: Option<Vec2>,
    look: f32,
    /// Where the float is.
    pub float: Vec2,
    from: Vec2,
    dry: f32,
    shoals: Vec<Shoal>,
    isle: Option<usize>,
    sharks: Vec<Shark>,
    /// One of each kind to leap (and to hold up when it's caught), and the leap that's going on: which, from where, which way, how long.
    leapers: Vec<(Entity, Entity)>,
    leap: Option<(usize, Vec3, f32, f32)>,
    next_leap: f32,
    rings: Vec<(Entity, Vec3, f32, f32)>,
    drops: Vec<(Entity, Vec3, Vec3, f32)>,
    rod: Entity,
    bob: Entity,
    cord: Vec<Entity>,
    /// How far the rod's up (radians), eased.
    lift: f32,
    dip: f32,
    dice: i32,
    /// Moving stops the fishing, but not if they were still walking when they cast.
    stood: bool,
}

const JOINTS: [f32; 6] = [0.9, 0.45, 0.05, -0.35, -0.75, -1.08];

impl Fish {
    pub fn begin(w: &mut World) {
        let low = crate::low();
        let one = |w: &mut World, name: &str| {
            let e = w.spawn_named(name, Transform::at(Vec3::Z * -40.0));
            w.insert(e, Hidden);
            e
        };
        let fish = |w: &mut World, kind: usize| {
            let (e, t) = (one(w, "Fish"), w.spawn());
            let k = &KINDS[kind];
            w.insert(t, Transform::at(Vec3::Y * k.long * (0.5 - k.root)));
            let _ = w.set_parent(t, Some(e));
            (e, t)
        };
        let shoals = (0..if low { 2 } else { 5 }).map(|n| {
            let kind = [0, 1, 3, 2, 0][n];
            Shoal { kind, home: Vec2::splat(1e5), floor: -9.0, fish: (0..if low { 5 } else { [10, 7, 7, 5, 10][n] }).map(|_| fish(w, kind)).collect() }
        }).collect();
        let leapers = (0..KINDS.len()).map(|k| fish(w, k)).collect();
        let sharks = (0..if low { 2 } else { 3 }).map(|n| {
            let root = one(w, "Shark");
            let bones = JOINTS.map(|y| {
                let e = w.spawn();
                w.insert(e, Transform::at(Vec3::Y * y));
                let _ = w.set_parent(e, Some(root));
                e
            });
            Shark { root, bones, at: Vec2::splat(1e5), yaw: n as f32 * 2.1, z: -1.0, speed: 1.6, phase: n as f32, aim: Vec2::ZERO, think: 0.0, hunts: 0.0, full: 0.0 }
        }).collect();
        let rings = (0..8).map(|_| (one(w, "Ripple"), Vec3::ZERO, 1.0, 9.0)).collect();
        let drops = (0..14).map(|_| (one(w, "Drop"), Vec3::ZERO, Vec3::ZERO, 9.0)).collect();
        let (rod, bob) = (one(w, "Rod"), one(w, "Float"));
        let cord = (0..10).map(|_| one(w, "Line")).collect();
        w.insert_resource(Fish { line: Line::Away, offer: None, look: 0.0, float: Vec2::ZERO, from: Vec2::ZERO, dry: 0.0, shoals, isle: None, sharks, leapers, leap: None, next_leap: 3.0, rings, drops, rod, bob, cord, lift: 0.0, dip: 0.0, dice: 0, stood: false });
    }

    /// The next throw of the dice, 0 to 1.
    fn roll(&mut self, t: f32) -> f32 {
        self.dice += 1;
        hash(self.dice, (t * 60.0) as i32, 77)
    }

    /// Rings on the water where something's broken it, and drops flying.
    fn splash(&mut self, at: Vec3, size: f32) {
        if let Some(r) = self.rings.iter_mut().max_by(|a, b| a.3.total_cmp(&b.3)) {
            (r.1, r.2, r.3) = (at, size, 0.0);
        }
        let n = if size > 0.8 { 7 } else if size > 0.3 { 4 } else { 0 };
        for k in 0..n {
            self.dice += 1;
            let (a, u) = (hash(self.dice, k, 78) * TAU, hash(self.dice, k, 79));
            if let Some(d) = self.drops.iter_mut().max_by(|a, b| a.3.total_cmp(&b.3)) {
                (d.1, d.2, d.3) = (at, Vec3::new(a.cos() * size, a.sin() * size, 1.6 + 1.6 * u), 0.0);
            }
        }
    }

    #[cfg(test)]
    pub fn sharks_at(&self) -> Vec<Vec3> {
        self.sharks.iter().map(|s| s.at.extend(s.z)).collect()
    }

    #[cfg(test)]
    pub fn shoals_at(&self) -> Vec<(Vec2, f32)> {
        self.shoals.iter().map(|s| (s.home, s.floor)).collect()
    }
}

/// The ground under a place in the sea (or over it).
fn ground(w: &World, p: Vec2) -> f32 {
    let n = nearest(p);
    let (i, q) = (&ISLES[n], p - ISLES[n].at());
    let z = crate::isles::wall_height(p);
    match w.resource::<Here>().and_then(|h| h.lands.get(n)) {
        Some(l) if i.within(q) => z.max(l.at(q)),
        _ => z,
    }
}

/// Whether there's open water at a place: no ground near the top, and nothing built or floating over it.
fn open(w: &World, p: Vec2, captain: Entity) -> bool {
    let solid = !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER);
    ground(w, p) < -0.55 && w.resource::<Physics>().and_then(|f| f.ray_hit(p.extend(24.0), -Vec3::Z, 25.0, &[captain], solid)).is_none_or(|h| 24.0 - h.distance < -0.6)
}

fn ahead(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), yaw.cos())
}

/// Where a cast lands from here: the water in front, not too near and not over a rail or a deck.
fn reach(w: &World, p: &Play, feet: Vec3, look: f32) -> Option<(Vec2, f32)> {
    if !(-0.45..9.0).contains(&feet.z) {
        return None;
    }
    let (here, on) = (feet.truncate(), ahead(look));
    let far = [9.0f32, 7.5, 6.0].into_iter().find(|d| open(w, here + on * *d, p.captain) && open(w, here + on * (*d - 1.6), p.captain))?;
    // (and how near in the water comes, which is as far as anything can be wound)
    let mut dry = far - 1.6;
    while dry > 1.2 && open(w, here + on * (dry - 0.4), p.captain) {
        dry -= 0.4;
    }
    // somewhere you'd stand to fish: the water's not across a field
    (dry < 5.2).then_some((here + on * far, dry))
}

/// What bites here: a kind of fish and its weight.
fn takes(f: &mut Fish, p: Vec2, t: f32) -> (usize, f32) {
    let out = crate::sea::out(p);
    let near = &WATERS[nearest(p)];
    let odds: [f32; 6] = std::array::from_fn(|k| near[k] + (OPEN[k] - near[k]) * out);
    let mut left = f.roll(t) * odds.iter().sum::<f32>();
    let kind = odds.iter().position(|o| { left -= o; left < 0.0 }).unwrap_or(0);
    let (a, b) = KINDS[kind].kg;
    // (big ones are rarer than small ones)
    (kind, a + (b - a) * f.roll(t).powf(1.7))
}

/// Whether there's a buyer on an isle.
#[cfg(test)]
pub fn sold_at(n: usize) -> bool {
    n == 0 || LOCALS.iter().any(|l| l.isle == n && BUYERS.contains(&l.part))
}

/// Whether somebody buys fish.
fn buys(who: Who) -> bool {
    match who {
        Who::Fisher => true,
        Who::Local(n) => BUYERS.contains(&LOCALS[n as usize].part),
        _ => false,
    }
}

pub fn system(w: &mut World) {
    let (Some(mut f), Some(mut p)) = (w.remove_resource::<Fish>(), w.remove_resource::<Play>()) else { return };
    let (dt, t) = w.resource::<Time>().map_or((0.0, 0.0), |t| (t.delta.clamp(0.0, 0.1), t.elapsed as f32));
    if !p.paused && p.map == 0 && !p.journal {
        let at = w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation);
        fishing(&mut f, &mut p, w, at, dt, t);
        swim(&mut f, &p, w, at, dt, t);
        prowl(&mut f, &mut p, w, at, dt, t);
        tackle(&mut f, &p, w, at, dt, t);
    }
    w.insert_resource(p);
    w.insert_resource(f);
}

/// The rod, from the keys: casting, waiting, striking, winding in; and selling what's been caught.
fn fishing(f: &mut Fish, p: &mut Play, w: &mut World, at: Vec3, dt: f32, t: f32) {
    let Some(i) = w.resource::<Input>() else { return };
    let (press, held, sell) = (i.pressed("fish"), i.held("fish"), i.pressed("sell"));
    let moves = Vec2::new(i.axis("move_x"), i.axis("move_y")).length() > 0.4;
    let feet = at - Vec3::Z * MIDDLE;
    let busy = p.story.talking() || p.ferry || p.choosing.is_some() || p.yard.is_some() || p.swimming || w.resource::<Ship>().is_some_and(|s| s.helm.is_some());
    if sell && !busy && p.near.is_some_and(buys) && p.story.creel.count() > 0 {
        let c = &mut p.story.creel;
        let (n, coins) = (c.count(), c.worth);
        (c.has, c.worth) = ([0; 6], 0);
        p.story.coins += coins;
        p.story.news = Some((format!("Sold {n} fish   +{coins} coins"), 0.0));
    }
    if f.line == Line::Away {
        f.look -= dt;
        if f.look < 0.0 || press {
            f.look = 0.2;
            let look = w.get::<Orbit>(p.camera).map_or(p.yaw, |o| o.yaw.to_radians());
            let steady = w.get::<Walker>(p.captain).is_some_and(|k| k.grounded);
            f.offer = None;
            if !busy && steady {
                if let Some((to, dry)) = reach(w, p, feet, look) {
                    (f.offer, f.dry) = (Some(to), dry);
                }
            }
        }
        if let (true, Some(to)) = (press, f.offer) {
            (f.line, f.float, f.from, f.stood) = (Line::Cast { t: 0.0 }, to, feet.truncate(), !moves);
            p.yaw = crate::play::heading(to - feet.truncate());
            p.angling = true;
        }
    } else {
        f.stood |= !moves;
        let reeling = matches!(f.line, Line::Reel { .. });
        // walking off puts it away (not with a fish on: that's held on to), and so does being taken anywhere
        if busy || p.dark > 0.5 || feet.truncate().distance(f.from) > 1.5 || moves && f.stood && !reeling {
            f.line = Line::Away;
        }
    }
    let bob = f.float.extend(crate::sea::rise(w, f.float));
    let shoal = f.shoals.iter().any(|s| s.home.distance(f.float) < 13.0);
    let wait = |f: &mut Fish| Line::Wait { left: (4.0 + 7.0 * f.roll(t)) * if shoal { 0.6 } else { 1.0 }, nudge: 1.5 };
    f.line = match f.line.clone() {
        Line::Cast { t: k } if k + dt > 0.95 => {
            f.splash(bob, 0.35);
            wait(f)
        }
        Line::Cast { t } => Line::Cast { t: t + dt },
        Line::Wait { .. } if press => Line::Away,
        Line::Wait { left, .. } if left < dt => {
            f.splash(bob, 0.5);
            Line::Bite { left: 1.3 }
        }
        Line::Wait { left, nudge } => {
            // (they look at it first)
            let nudge = if nudge < dt { f.dip = f.dip.max(0.03); f.splash(bob, 0.16); 1.0 + 2.5 * f.roll(t) } else { nudge - dt };
            Line::Wait { left: left - dt, nudge }
        }
        Line::Bite { .. } if press => {
            let (kind, kg) = takes(f, f.float, t);
            f.splash(bob, 0.8);
            Line::Reel { kind, kg, off: 1.0, strain: 0.15, runs: false, turn: 0.9 }
        }
        Line::Bite { left } if left < dt => {
            p.story.news = Some(("Gone. It took the bait with it".into(), 0.0));
            wait(f)
        }
        Line::Bite { left } => Line::Bite { left: left - dt },
        Line::Reel { kind, kg, mut off, mut strain, mut runs, mut turn } => {
            let heavy = (kg / 9.0).sqrt().min(1.6);
            turn -= dt;
            if turn < 0.0 {
                runs = !runs;
                turn = if runs { 0.7 + 0.5 * heavy + 0.5 * f.roll(t) } else { 1.3 + 1.0 * f.roll(t) };
                f.splash(bob, 0.5 + 0.4 * heavy);
            }
            match (runs, held) {
                (true, true) => { strain += dt * (0.62 + 0.45 * heavy); off -= dt * 0.03 }
                (true, false) => { strain -= dt * 0.5; off += dt * (0.05 + 0.025 * heavy) }
                (false, true) => { strain += dt * 0.05 * heavy - dt * 0.12; off -= dt * 0.40 / (1.0 + 1.1 * heavy) }
                (false, false) => { strain -= dt * 0.7; off += dt * 0.05 }
            }
            strain = strain.max(0.0);
            if strain >= 1.0 {
                p.story.news = Some(("The line snaps!".into(), 0.0));
                Line::Away
            } else if off > 1.45 {
                p.story.news = Some(("It throws the hook".into(), 0.0));
                Line::Away
            } else if off <= 0.0 {
                let best = p.story.creel.put(kind, kg);
                f.splash(bob, 1.0);
                Line::Show { kind, kg, best, t: 0.0 }
            } else {
                Line::Reel { kind, kg, off, strain, runs, turn }
            }
        }
        Line::Show { t: k, .. } if k > 6.0 || press && k > 0.5 => Line::Away,
        Line::Show { kind, kg, best, t } => Line::Show { kind, kg, best, t: t + dt },
        Line::Away => Line::Away,
    };
    p.angling = f.line != Line::Away;
}

/// What the captain holds: the rod, its line, its float, and what's on the end of it.
fn tackle(f: &mut Fish, p: &Play, w: &mut World, at: Vec3, dt: f32, t: f32) {
    let away = f.line == Line::Away;
    if let Some(b) = w.get_mut::<crate::body::Figure>(p.figure) {
        b.holds = !away;
    }
    // drops and rings
    let mut rings = std::mem::take(&mut f.rings);
    for (e, q, size, age) in &mut rings {
        *age += dt;
        let k = *age / (0.8 + *size * 0.5);
        show(w, *e, k < 1.0);
        if k < 1.0 {
            let z = crate::sea::rise(w, q.truncate()) + 0.025;
            place(w, *e, Transform { translation: q.truncate().extend(z), scale: Vec3::new(1.0, 1.0, 0.35 * (1.0 - k)) * *size * (0.25 + 1.1 * k.sqrt()), ..Transform::default() });
            if let Some(m) = w.get_mut::<Model>(*e) {
                m.material.color[3] = 0.55 * (1.0 - k);
            }
        }
    }
    f.rings = rings;
    for (e, q, v, age) in &mut f.drops {
        *age += dt;
        v.z -= 9.8 * dt;
        *q += *v * dt;
        let on = *age < 0.8 && q.z > -0.15;
        show(w, *e, on);
        if on {
            place(w, *e, Transform { translation: *q, scale: Vec3::splat(0.035), ..Transform::default() });
        }
    }
    let caught = if let Line::Show { kind, .. } = f.line { Some(kind) } else { None };
    show(w, f.rod, !away);
    if away {
        show(w, f.bob, false);
        f.cord.iter().for_each(|e| show(w, *e, false));
        (f.lift, f.dip) = (0.5, 0.0);
        return;
    }
    // the rod in both hands: back over the shoulder and out for a cast, down to wait, up and shaking with something on it
    let want = match f.line {
        Line::Cast { t } if t < 0.42 => 1.9,
        Line::Cast { .. } => 0.35,
        Line::Bite { .. } => 0.45,
        Line::Reel { runs, strain, .. } => if runs { 0.62 + 0.05 * (t * 37.0).sin() } else { 0.95 + 0.25 * strain },
        Line::Show { .. } => 1.02,
        _ => 0.52,
    };
    f.lift += (want - f.lift) * (1.0 - (-dt * if matches!(f.line, Line::Cast { .. }) { 11.0 } else { 6.0 }).exp());
    let hand = crate::body::hand(w, p.figure).unwrap_or(at);
    let turn = Quat::from_rotation_z(p.yaw) * Quat::from_rotation_x(f.lift);
    place(w, f.rod, Transform { translation: hand, rotation: turn, ..Transform::default() });
    let tip = hand + turn * Vec3::new(0.0, 2.54, -0.03);
    // the end of the line
    let on = ahead(p.yaw);
    let mut dip = f.dip * (-dt * 5.0).exp();
    let end = match f.line {
        Line::Cast { t } if t < 0.42 => tip - Vec3::Z * 0.9 - on.extend(0.0) * 0.3,
        Line::Cast { t } => {
            let k = ((t - 0.42) / 0.53).min(1.0);
            tip.lerp(f.float.extend(0.0), k) + Vec3::Z * 3.4 * k * (1.0 - k)
        }
        Line::Reel { off, runs, .. } => {
            let far = f.from.distance(f.from + on * f.dry) + 0.4;
            let whole = f.from + on * 9.0;
            let d = (far + (f.from.distance(whole) - far) * off).max(far);
            let q = f.from + on * d + Vec2::new(on.y, -on.x) * (t * if runs { 3.1 } else { 1.3 }).sin() * (0.35 + 0.9 * off.clamp(0.0, 1.0));
            f.float = q;
            dip = 0.10;
            q.extend(0.0)
        }
        Line::Show { .. } => tip - Vec3::Z * (tip.z - at.z - if caught == Some(5) { 1.0 } else { 0.62 }).max(0.3),
        _ => f.float.extend(0.0),
    };
    if let Line::Bite { left } = f.line {
        dip = 0.15 + 0.05 * (left * 22.0).sin();
    }
    f.dip = dip;
    let wet = !matches!(f.line, Line::Cast { .. } | Line::Show { .. });
    let end = if wet { end + Vec3::Z * (crate::sea::rise(w, end.truncate()) + 0.03 - dip) } else { end };
    show(w, f.bob, caught.is_none());
    let nod = Quat::from_rotation_x(0.10 * (t * 1.9).sin()) * Quat::from_rotation_y(0.12 * (t * 1.4).sin() + if matches!(f.line, Line::Reel { .. }) { 0.6 } else { 0.0 });
    place(w, f.bob, Transform { translation: end, rotation: nod, scale: Vec3::splat(1.5) });
    // (slack in the air while it waits, straight when there's something pulling)
    let top = if wet { end + nod * (Vec3::Z * 0.32) } else { end };
    let slack = match f.line { Line::Reel { .. } | Line::Show { .. } => 0.0, Line::Bite { .. } => 0.03, _ => 0.10 } * tip.distance(top);
    let n = f.cord.len() as f32;
    let point = |k: f32| tip.lerp(top, k) - Vec3::Z * slack * 4.0 * k * (1.0 - k);
    for (k, &e) in f.cord.iter().enumerate() {
        let (a, b) = (point(k as f32 / n), point((k + 1) as f32 / n));
        let thin = if crate::low() { 0.0045 } else { 0.0028 };
        show(w, e, true);
        place(w, e, Transform { translation: a, rotation: Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)), scale: Vec3::new(thin, a.distance(b), thin) });
    }
    if let (Some(k), Line::Show { kg, t, .. }) = (caught, f.line.clone()) {
        // held up by the line, side on to whoever's looking
        let kind = &KINDS[k];
        let big = (kg * 2.0 / (kind.kg.0 + kind.kg.1)).cbrt() * if k < 2 { 1.35 } else { 1.0 };
        let (e, tail) = f.leapers[k];
        show(w, e, true);
        let look = w.get::<Orbit>(p.camera).map_or(p.yaw, |o| o.yaw.to_radians());
        let q = Quat::from_rotation_z(look - PI / 2.0 + 0.40 * (t * 1.7).sin()) * Quat::from_rotation_x(PI / 2.0);
        place(w, e, Transform { translation: top - Vec3::Z * kind.long * 0.5 * big, rotation: q, scale: Vec3::splat(big) });
        wag(w, tail, (t * 16.0).sin() * 0.7 * (-t * 0.5).exp());
    } else if f.leap.is_none() {
        f.leapers.iter().for_each(|x| show(w, x.0, false));
    }
}

fn wag(w: &mut World, tail: Entity, a: f32) {
    if let Some(t) = w.get_mut::<Transform>(tail) {
        t.rotation = Quat::from_rotation_z(a);
    }
}

fn show(w: &mut World, e: Entity, on: bool) {
    if w.has::<Hidden>(e) == on {
        // (what's drawn is on entities under this one)
        let all: Vec<Entity> = std::iter::once(e).chain(w.get::<Worn>(e).map(|d| d.0.clone()).unwrap_or_default()).collect();
        for e in all {
            if on { w.remove::<Hidden>(e); } else { w.insert(e, Hidden) }
        }
    }
}

/// What's drawn of one of these.
struct Worn(Vec<Entity>);

fn place(w: &mut World, e: Entity, to: Transform) {
    if let Some(t) = w.get_mut::<Transform>(e) {
        *t = to;
    }
}

/// The shoals, and whatever leaps.
fn swim(f: &mut Fish, p: &Play, w: &mut World, at: Vec3, dt: f32, t: f32) {
    let me = at.truncate();
    let out = crate::sea::out(me);
    // where they keep to: about the pier and the shallows of the isle that's near, or round about somebody out at sea
    if out < 0.5 && f.isle != Some(p.isle) {
        f.isle = Some(p.isle);
        let (dock, yaw) = p.docks[p.isle];
        let (dock, on) = (dock.truncate(), -ahead(yaw));
        let side = Vec2::new(on.y, -on.x);
        let mut homes: Vec<(Vec2, f32)> = Vec::new();
        for k in 0..160 {
            let r = |j| hash(k, j, 700 + p.isle as u32);
            // (the first of them near where people stand and look down)
            let near = homes.len() < 2;
            let q = dock + on * (r(0) * if near { 46.0 } else { 90.0 } - 22.0) + side * (if r(1) > 0.5 { 1.0 } else { -1.0 }) * (5.0 + r(2) * if near { 9.0 } else { 46.0 });
            let z = (0..6).map(|a| ground(w, q + Vec2::from_angle(a as f32 * TAU / 6.0) * 2.6)).fold(ground(w, q), f32::max);
            if (-7.0..-0.9).contains(&z) && open(w, q, p.captain) && homes.iter().all(|h| h.0.distance(q) > 9.0) {
                homes.push((q, z));
                if homes.len() == f.shoals.len() { break }
            }
        }
        for (n, s) in f.shoals.iter_mut().enumerate() {
            (s.home, s.floor) = homes.get(n).copied().unwrap_or((Vec2::splat(1e5), -9.0));
        }
    } else if out >= 0.5 {
        f.isle = None;
        for n in 0..f.shoals.len() {
            if f.shoals[n].home.distance(me) > 75.0 {
                let a = f.roll(t) * TAU;
                let q = me + Vec2::from_angle(a) * (22.0 + 40.0 * f.roll(t));
                (f.shoals[n].home, f.shoals[n].floor) = (q, ground(w, q).max(-9.0));
            }
        }
    }
    let sees = if crate::low() { 38.0 } else { 70.0 };
    for (n, s) in f.shoals.iter().enumerate() {
        let on = s.home.distance(me) < sees && s.floor < -0.6;
        // they scatter from a swimmer
        let fright = if p.swimming { crate::land::smooth(7.0, 2.0, s.home.distance(me)) } else { 0.0 };
        let mid = |t: f32| s.home + Vec2::new((t * 0.11 + n as f32).sin(), (t * 0.083 + n as f32 * 2.0).cos()) * 2.0;
        for (j, &(e, tail)) in s.fish.iter().enumerate() {
            show(w, e, on);
            if !on { continue }
            let h = |k: u32| hash(j as i32, n as i32, 710 + k);
            let (r, a0, pace) = ((0.5 + 1.5 * h(0)) * (1.0 + 1.6 * fright), h(1) * 1.9, (0.42 + 0.10 * h(2)) * if n % 2 == 0 { 1.0 } else { -1.0 });
            let spot = |t: f32| mid(t) + Vec2::from_angle(a0 + t * pace) * r * Vec2::new(1.3, 0.8);
            let (q, next) = (spot(t), spot(t + 0.12));
            // (near enough the top to be seen, and off the bottom)
            let z = (-0.28 - 0.55 * h(3) + 0.10 * (t * 0.7 + h(1) * 9.0).sin()).max(s.floor + 0.15).min(-0.20);
            let beat = (t * (9.0 + 4.0 * h(2)) + h(1) * 20.0).sin();
            place(w, e, Transform { translation: q.extend(z), rotation: Quat::from_rotation_z(crate::play::heading(next - q) + 0.10 * beat), scale: Vec3::splat(1.05 + 0.45 * h(3)) });
            wag(w, tail, -0.55 * (t * (9.0 + 4.0 * h(2)) + h(1) * 20.0 - 0.9).sin());
        }
    }
    // one leaps now and then
    if let Some((k, from, yaw, age)) = f.leap {
        let age2 = age + dt;
        let q = from + (ahead(yaw) * 1.9 * age2).extend(3.3 * age2 - 4.9 * age2 * age2);
        let e = f.leapers[k];
        if q.z < from.z && age2 > 0.3 {
            f.leap = None;
            f.splash(q, 0.55 + KINDS[k].long * 0.4);
            show(w, e.0, false);
        } else {
            f.leap = Some((k, from, yaw, age2));
            let climb = (3.3 - 9.8 * age2).atan2(1.9);
            show(w, e.0, true);
            place(w, e.0, Transform { translation: q, rotation: Quat::from_rotation_z(yaw) * Quat::from_rotation_x(climb), ..Transform::default() });
            wag(w, e.1, (t * 34.0).sin() * 0.6);
        }
    } else if !matches!(f.line, Line::Show { .. }) {
        f.next_leap -= dt;
        if f.next_leap < 0.0 {
            f.next_leap = 3.0 + 6.0 * f.roll(t);
            let n = (f.roll(t) * f.shoals.len() as f32) as usize % f.shoals.len();
            let (home, kind) = (f.shoals[n].home, f.shoals[n].kind);
            let q = home + Vec2::from_angle(f.roll(t) * TAU) * 1.5;
            if home.distance(me) < 55.0 && open(w, q, p.captain) {
                let z = crate::sea::rise(w, q);
                let yaw = f.roll(t) * TAU;
                f.leap = Some((kind, q.extend(z), yaw, 0.0));
                f.splash(q.extend(z), 0.5);
            }
        }
    }
}

/// The sharks: about the isle where it's deep, alongside a ship under sail, and round anybody who swims out too far.
fn prowl(f: &mut Fish, p: &mut Play, w: &mut World, at: Vec3, dt: f32, t: f32) {
    let me = at.truncate();
    let helm = w.resource::<Ship>().and_then(|s| Some((s.helm.as_ref()?, crate::ship::plan(s.design.hull()))));
    let ship = helm.map(|(h, plan)| (h.at, h.yaw, h.speed, plan.side(), plan.long));
    let isle = &ISLES[p.isle];
    // (the pier and the beaches are safe: it's only somebody a long way out over deep water they'll come for)
    let dock = p.docks[p.isle];
    let on = -ahead(dock.1);
    let by_pier = (me - dock.0.truncate()).dot(on).clamp(-20.0, isle.pier.2 + 12.0);
    let prey = p.swimming && !crate::temples::held_up(w, me) && ground(w, me) < DEEP && me.distance(dock.0.truncate() + on * by_pier) > 34.0;
    let sees = if crate::low() { 120.0 } else { 240.0 };
    let mut sharks = std::mem::take(&mut f.sharks);
    for (n, s) in sharks.iter_mut().enumerate() {
        s.think -= dt;
        s.full -= dt;
        if s.at.distance(me) > 270.0 {
            // brought round again, well off and under
            let from = ship.filter(|_| crate::sea::out(me) > 0.3).map(|_| me);
            let spot = (0..12).map(|_| { let a = f.roll(t) * TAU; let r = 90.0 + 90.0 * f.roll(t); from.unwrap_or(me) + Vec2::from_angle(a) * r }).find(|q| ground(w, *q) < DEEP);
            let Some(q) = spot else { show(w, s.root, false); continue };
            (s.at, s.z, s.think, s.hunts) = (q, -2.6, 0.0, 0.0);
        }
        let hunting = prey && s.full < 0.0 && s.at.distance(me) < 140.0 && n < 2;
        let mut quick = 1.7;
        if hunting {
            if s.hunts == 0.0 {
                p.story.news = Some(("A fin! Get back to the shallows".into(), 0.0));
            }
            s.hunts += dt;
            // round and round, then in
            if s.hunts < 7.0 + n as f32 * 4.0 {
                let a = (s.at - me).to_angle() + 0.7;
                (s.aim, quick) = (me + Vec2::from_angle(a) * 9.0, 4.2);
            } else {
                (s.aim, quick) = (me, 5.6);
                if s.at.distance(me) < 1.9 {
                    // (sharks have an ear for a tune)
                    if p.story.class != Some(Class::Musician) {
                        p.stamina = (p.stamina - 34.0).max(0.0);
                        p.story.news = Some(("A shark has a go at you!".into(), 0.0));
                    }
                    f.splash(me.extend(0.0), 1.6);
                    (s.full, s.hunts, s.think) = (16.0, 0.0, 6.0);
                    s.aim = s.at + ahead(s.yaw) * 60.0;
                }
            }
        } else {
            s.hunts = 0.0;
            if let Some((q, yaw, speed, side, long)) = ship.filter(|(q, ..)| crate::sea::out(*q) > 0.15 && s.full < 0.0) {
                // (alongside, a little astern: they'll keep up with her for a while)
                let m = [1.0f32, -1.0, 1.0][n % 3];
                let across = Vec2::new(yaw.cos(), yaw.sin()) * m * (side + 9.0 + 5.0 * n as f32 + 2.5 * (t * 0.21 + n as f32).sin());
                s.aim = q + across + ahead(yaw) * (long * (0.15 - 0.55 * (n % 3) as f32) + 14.0);
                quick = if s.at.distance(q) < 60.0 { (speed + 0.35 * (s.aim - s.at).dot(ahead(yaw)).clamp(-8.0, 14.0)).clamp(1.7, 26.0) } else { speed + 5.0 };
            } else if s.think < 0.0 {
                s.think = 5.0 + 6.0 * f.roll(t);
                // somewhere else out where it's deep
                for _ in 0..8 {
                    let q = isle.middle() + Vec2::from_angle((me - isle.middle()).to_angle() + (f.roll(t) - 0.5) * 2.4) * isle.span() * (0.34 + 0.30 * f.roll(t));
                    if ground(w, q) < DEEP {
                        s.aim = q;
                        break;
                    }
                }
            }
        }
        // it turns towards that, and away from the shallows before it's in them
        let mut to = s.aim - s.at;
        let nose = s.at + ahead(s.yaw) * (5.0 + s.speed * 1.2);
        let shoals = ground(w, nose) > -3.2;
        if shoals {
            let deep = [0.7f32, -0.7, 1.4, -1.4, 2.4, -2.4, PI].into_iter().map(|a| ahead(s.yaw + a)).find(|d| ground(w, s.at + *d * 9.0) < -3.6);
            to = deep.unwrap_or(s.at - isle.at());
            quick = quick.min(2.4);
        }
        let d = (crate::play::heading(to) - s.yaw + PI).rem_euclid(TAU) - PI;
        // (the last rush is a tight one, or it would circle a swimmer for ever)
        let turn = d.clamp(-1.0, 1.0) * if hunting && s.aim == me { 4.6 } else if shoals || hunting { 1.7 } else { 0.8 };
        s.yaw += turn * dt;
        s.speed += (quick - s.speed) * (1.0 - (-dt * 1.4).exp());
        let next = s.at + ahead(s.yaw) * s.speed * dt;
        if ground(w, next) < -2.4 || ground(w, next) < ground(w, s.at) {
            s.at = next;
        }
        // the fin's out more often than not
        let up = hunting || (t * 0.13 + n as f32 * 2.0).sin() > -0.35 || ship.is_some();
        let want = (if up { -0.36f32 } else { -1.7 }).max(ground(w, s.at) + 0.6);
        s.z += (want - s.z) * (1.0 - (-dt * 0.9).exp());
        s.phase += dt * (2.2 + s.speed * 0.9);
        let seen = s.at.distance(me) < sees;
        show(w, s.root, seen);
        if !seen { continue }
        let z = s.z + if s.z > -0.8 { crate::sea::rise(w, s.at) } else { 0.0 };
        place(w, s.root, Transform { translation: s.at.extend(z), rotation: Quat::from_rotation_z(s.yaw) * Quat::from_rotation_y(-0.35 * turn.clamp(-0.8, 0.8)), ..Transform::default() });
        let sway = |k: usize| [0.020f32, 0.008, 0.030, 0.085, 0.175, 0.27][k] * (s.phase - k as f32 * 0.85).sin() + [0.05f32, 0.0, -0.02, 0.0, 0.10, 0.22][k] * -turn * 0.5;
        for k in 0..6usize {
            let (a, b) = (k.saturating_sub(1), (k + 1).min(5));
            let bend = (sway(b) - sway(a)) / (JOINTS[a] - JOINTS[b]);
            place(w, s.bones[k], Transform { translation: Vec3::new(sway(k), JOINTS[k], 0.0), rotation: Quat::from_rotation_z(bend), ..Transform::default() });
        }
    }
    f.sharks = sharks;
}

/// How deep it has to be for a shark.
const DEEP: f32 = -4.5;

/// Puts everything's drawn shapes on.
pub fn dress(w: &mut World, r: &mut Renderer) -> Result<(), String> {
    let file = if crate::low() { "catch_low.glb" } else { "catch.glb" };
    let (up, notes) = hearth_game::models::upload(r, hearth_assets::load(&crate::body::data(file))?);
    notes.iter().for_each(|n| eprintln!("{file}: {n}"));
    let Some(f) = w.remove_resource::<Fish>() else { return Err("no fish yet".into()) };
    let parts = up.parts_with_nodes();
    let node = |name: &str| up.file.nodes.iter().position(|n| n.name == name && n.mesh.is_some()).ok_or_else(|| format!("{file} has no {name}"));
    // (each part on an entity of its own under the one that moves; `under`: who's shown and hidden with it)
    let put = |w: &mut World, e: Entity, under: Entity, name: &str, shift: Vec3, clear: bool| -> Result<(), String> {
        let n = node(name)?;
        for (part, m, _) in parts.iter().filter(|p| p.2 == n) {
            let (scale, rotation, translation) = (Mat4::from_translation(shift) * *m).to_scale_rotation_translation();
            let mut material = part.material;
            if clear {
                (material.color[3], material.no_shadow) = (0.5, true);
            }
            let c = w.spawn();
            w.insert(c, Transform { translation, rotation, scale });
            w.set_parent(c, Some(e))?;
            w.insert(c, Model { mesh: part.mesh, material });
            w.insert(c, Hidden);
            let mut all = w.remove::<Worn>(under).map_or(Vec::new(), |d| d.0);
            all.push(c);
            w.insert(under, Worn(all));
        }
        Ok(())
    };
    let fish: Vec<(usize, Entity, Entity)> = f.shoals.iter().flat_map(|s| s.fish.iter().map(|x| (s.kind, x.0, x.1))).chain(f.leapers.iter().enumerate().map(|(k, x)| (k, x.0, x.1))).collect();
    for (k, e, tail) in fish {
        let k = &KINDS[k];
        put(w, e, e, k.model, Vec3::ZERO, false)?;
        put(w, tail, e, &format!("{}_tail", k.model), Vec3::Y * -k.long * (0.5 - k.root), false)?;
    }
    put(w, f.rod, f.rod, "rod", Vec3::ZERO, false)?;
    put(w, f.bob, f.bob, "float", Vec3::ZERO, false)?;
    for &e in &f.cord {
        put(w, e, e, "line", Vec3::ZERO, false)?;
    }
    for d in &f.drops {
        put(w, d.0, d.0, "drop", Vec3::ZERO, false)?;
    }
    for d in &f.rings {
        put(w, d.0, d.0, "ring", Vec3::ZERO, true)?;
    }
    // the sharks bend: the file's bones, by name, are this one's
    let n = node("shark")?;
    let skin = &up.file.skins[up.file.nodes[n].skin.ok_or("the shark has no bones")?];
    let fix = Mat4::from_quat(ModelFile::UP_FIX);
    for s in &f.sharks {
        let mut bones = Vec::new();
        for &j in &skin.joints {
            let k: usize = up.file.nodes[j].name.trim_start_matches('s').parse().map_err(|_| "the shark has a bone the game doesn't know")?;
            bones.push((s.bones[k], Mat4::from_translation(Vec3::Y * -JOINTS[k]) * fix));
        }
        for (part, _, _) in parts.iter().filter(|p| p.2 == n) {
            let c = w.spawn();
            w.insert(c, Transform::default());
            w.set_parent(c, Some(s.root))?;
            w.insert(c, Model { mesh: part.mesh, material: part.material });
            w.insert(c, Skinned { bones: bones.iter().map(|b| b.0).collect(), inverse_bind: bones.iter().map(|b| b.1).collect() });
            w.insert(c, Hidden);
            w.insert(s.root, Worn(vec![c]));
        }
    }
    w.insert_resource(f);
    Ok(())
}

/// The fishing's part of the screen.
pub fn hud(g: &egui::Painter, r: Rect, u: f32, w: &World, p: &Play) {
    use crate::hud::{words, CREAM, GOLD, INK};
    let Some(f) = w.resource::<Fish>() else { return };
    if p.paused || p.map > 0 || p.ferry || p.journal || p.yard.is_some() || p.story.talking() {
        return;
    }
    let c = &p.story.creel;
    if c.count() > 0 {
        // (under the coins, and under what a shipwright's gathered)
        let down = if p.story.class == Some(Class::Shipwright) { 103.0 } else { 46.0 };
        words(g, r.right_top() + vec2(-24.0, down) * u, Align2::RIGHT_TOP, &format!("{} fish", c.count()), 14.0 * u, CREAM);
        if let (Some(_), Line::Away) = (p.near.filter(|n| buys(*n)), &f.line) {
            words(g, pos2(r.center().x, r.bottom() - r.height() * 0.24 + 28.0 * u), Align2::CENTER_CENTER, &format!("[G]  Sell your fish: {} coins", c.worth), 16.0 * u, GOLD);
        }
    }
    let low = pos2(r.center().x, r.bottom() - r.height() * 0.16);
    let small = |s: &str| words(g, low + vec2(0.0, 26.0 * u), Align2::CENTER_CENTER, s, 13.0 * u, CREAM.gamma_multiply(0.85));
    match &f.line {
        Line::Away => {
            if f.offer.is_some() && !p.swimming {
                words(g, r.center_bottom() - vec2(0.0, 62.0 * u), Align2::CENTER_CENTER, "[F]  Fish here", 14.0 * u, CREAM);
            }
        }
        Line::Cast { .. } => {}
        Line::Wait { .. } => {
            words(g, low, Align2::CENTER_CENTER, "Watch the float", 16.0 * u, CREAM);
            small("[F] wind it in    [W A S D] walk away");
        }
        Line::Bite { .. } => words(g, low, Align2::CENTER_CENTER, "[F]  A bite! Strike!", 26.0 * u, GOLD),
        Line::Reel { off, strain, runs, .. } => {
            words(g, low - vec2(0.0, 46.0 * u), Align2::CENTER_CENTER, if *runs { "It's running! Let it go" } else { "Hold [F] to wind it in" }, 20.0 * u, if *runs { Color32::from_rgb(240, 150, 110) } else { GOLD });
            let bar = |y: f32, what: &str, k: f32, c: Color32| {
                let b = Rect::from_center_size(low + vec2(0.0, y * u), vec2(260.0, 9.0) * u);
                g.rect_filled(b.expand(2.0 * u), CornerRadius::same(5), Color32::from_black_alpha(150));
                g.rect_filled(Rect::from_min_size(b.min, vec2(b.width() * k.clamp(0.0, 1.0), b.height())), CornerRadius::same(4), c);
                words(g, b.left_center() - vec2(12.0 * u, 0.0), Align2::RIGHT_CENTER, what, 13.0 * u, CREAM);
            };
            bar(-18.0, "Landed", 1.0 - off, Color32::from_rgb(126, 200, 132));
            bar(2.0, "Line", *strain, if *strain > 0.65 { Color32::from_rgb(224, 92, 66) } else { Color32::from_rgb(214, 190, 120) });
        }
        Line::Show { kind, kg, best, t } => {
            let k = &KINDS[*kind];
            let fade = (t * 4.0).min(1.0);
            let b = Rect::from_center_size(pos2(r.center().x, r.bottom() - 104.0 * u), vec2(470.0, 112.0) * u);
            g.rect_filled(b, CornerRadius::same(10), INK.gamma_multiply(fade));
            g.rect_stroke(b, CornerRadius::same(10), Stroke::new(1.5 * u, GOLD.gamma_multiply(0.6 * fade)), egui::StrokeKind::Inside);
            let mid = b.center_top();
            let weight = if *kg < 1.0 { format!("{:.0} g", kg * 1000.0) } else { format!("{kg:.1} kg") };
            words(g, mid + vec2(0.0, 27.0 * u), Align2::CENTER_CENTER, &format!("{}, {weight}", k.name), 25.0 * u, GOLD.gamma_multiply(fade));
            words(g, mid + vec2(0.0, 55.0 * u), Align2::CENTER_CENTER, k.about, 15.0 * u, CREAM.gamma_multiply(fade));
            let news = if c.ever[*kind] == 1 { "The first you've caught" } else if *best { "Your best yet!" } else { "" };
            words(g, mid + vec2(0.0, 84.0 * u), Align2::CENTER_CENTER, &format!("{news}{}Worth {} coins", if news.is_empty() { "" } else { "    " }, price(*kind, *kg)), 14.0 * u, CREAM.gamma_multiply(fade * 0.9));
        }
    }
}

/// For pictures and tests: straight to some point of the fishing.
pub fn stage(w: &mut World, line: Line) {
    if let Line::Show { kind, kg, .. } = &line {
        if let Some(p) = w.resource_mut::<Play>() { p.story.creel.put(*kind, *kg); }
    }
    if let Some(f) = w.resource_mut::<Fish>() {
        f.line = line;
    }
}

/// For pictures: somewhere to stand on a pier with water to cast into (nearest a shoal, if so asked), and the way to look.
pub fn stand(w: &World, n: usize, shoal: bool) -> Option<(Vec3, f32)> {
    let (p, f) = (w.resource::<Play>()?, w.resource::<Fish>()?);
    let (dock, yaw) = p.docks[n];
    let out = -ahead(yaw);
    let side = Vec2::new(out.y, -out.x);
    let mut all = Vec::new();
    for k in 0..70 {
        let mid = dock + (out * (k as f32 * 0.8 - 34.0)).extend(0.0);
        for s in [1.0f32, -1.0] {
            let feet = mid + (side * s * 1.0).extend(0.0);
            let look = crate::play::heading(side * s);
            let solid = !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER);
            let deck = w.resource::<Physics>()?.ray_hit(feet + Vec3::Z * 1.5, -Vec3::Z, 3.0, &[p.captain], solid).is_some_and(|h| (h.distance - 1.5).abs() < 0.15);
            if deck && reach(w, p, feet, look).is_some() {
                let near = f.shoals.iter().map(|s| s.home.distance(feet.truncate())).fold(f32::MAX, f32::min);
                all.push((if shoal { near } else { (k as f32 - 38.0).abs() }, feet, look));
            }
        }
    }
    all.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| (x.1, x.2))
}

/// For pictures: a shark brought close.
pub fn bring_shark(w: &mut World, at: Vec2, yaw: f32) {
    if let Some(s) = w.resource_mut::<Fish>().and_then(|f| f.sharks.first_mut()) {
        (s.at, s.yaw, s.z, s.aim, s.think) = (at, yaw, -0.36, at + ahead(yaw) * 50.0, 20.0);
    }
}
