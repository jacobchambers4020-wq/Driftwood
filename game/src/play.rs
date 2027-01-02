//! Playing: the captain seen from behind, walking, running, jumping and swimming, and talking to whoever's near.
//! Hearth does the hard parts (its `Orbit` camera, its `Walker` that climbs steps and stops at walls); this joins them:
//! W is away from the camera, and the captain turns to face the way they're going.

use crate::body::{self, Doing, Look, Wardrobe};
use crate::isles::{nearest, FOOT, ISLES, LIP, QUAY, TOP};
use crate::land::{Land, VILLAGE};
use crate::place::{Place, DECK};
use crate::bench::{BENCHES, NEEDS, PILES};
use crate::sail;
use crate::ship::{self, Lies, Ship};
use crate::story::{Class, Kin, Story, Who, LOCALS, THINGS};
use glam::{Quat, Vec2, Vec3};
use hearth_game::{Control, Game, Input, Orbit, SunLight, View, Walker, PadButton};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{PI, TAU};
use winit::keyboard::KeyCode;

/// From the middle of somebody's solid shape down to their feet.
pub const MIDDLE: f32 = 0.9;
const WALK: f32 = 2.0;
const JOG: f32 = 4.6;
const SPRINT: f32 = 7.2;
/// On the air, with the monks' feather.
const GLIDE: f32 = 9.5;
const SWIM: f32 = 2.4;
/// Under the water: how fast along, how fast straight up and down, and how long a breath lasts (seconds).
const DIVE: f32 = 2.9;
const SINK: f32 = 2.5;
const BREATH: f32 = 50.0;
/// How near you have to be to talk to somebody.
const NEAR: f32 = 2.8;

pub struct Person {
    pub who: Who,
    pub root: Entity,
    /// What stops you walking through them.
    solid: Entity,
    pub at: Vec3,
    pub yaw: f32,
    pub home: f32,
}

pub struct Play {
    /// The solid captain (the camera follows it), and the drawn one.
    pub captain: Entity,
    pub figure: Entity,
    pub camera: Entity,
    pub yaw: f32,
    pub stamina: f32,
    winded: bool,
    pub swimming: bool,
    /// Going up a waterspout.
    pub lifted: bool,
    /// Under the water, not on it; and how much breath is left (100: all of it).
    pub diving: bool,
    pub breath: f32,
    since_ground: f32,
    /// Where they were last frame, and how long they've been trying to go somewhere and not got there.
    held: (Vec3, f32),
    /// The drawn captain's feet, eased so steps don't jolt.
    feet: f32,
    /// How far tipped forward (swimming).
    tip: f32,
    pub people: Vec<Person>,
    pub cart: Vec3,
    /// Where each of the things to be found lies, and what's drawn there.
    pub things: Vec<(Vec3, Vec<Entity>)>,
    pub near: Option<Who>,
    pub story: Story,
    /// The map: 0 put away, 1 the isle you're on, 2 the whole sea.
    pub map: u8,
    /// The list of quests.
    pub journal: bool,
    /// At the shipyard: the row being chosen from.
    pub yard: Option<usize>,
    /// Whose slip that is: the isle, and whether it's the captain's own bench (or Bess's yard).
    pub slip: (usize, bool),
    /// Choosing a trade, as a game begins: the row.
    pub choosing: Option<usize>,
    /// Each isle's bench, and what there is to gather, with what's drawn there.
    pub benches: Vec<Vec3>,
    pub piles: Vec<(Vec3, Vec<Entity>)>,
    /// Frames the captain's held where they are, while something solid's put under them.
    pub steady: u8,
    /// Asked to start all over (once more does it).
    pub sure: bool,
    /// Choosing where the ferry goes.
    pub ferry: bool,
    /// Whether the list of isles is the chart table's (a course to lay), not the ferryman's.
    pub laying: bool,
    /// Whether it's the shuttle's (Sky Peak's own docks).
    pub shuttle: bool,
    /// Choosing which of the starter islands to begin on: the row.
    pub starting: Option<usize>,
    /// Sky Peak's conveyors, bottom to top, and which one's being ridden: whether up, and how far along.
    pub belts: Vec<Vec<Vec3>>,
    pub riding: Option<(usize, bool, f32)>,
    /// And which way its waterfalls run.
    pub runs: Vec<Vec<Vec3>>,
    /// Which page of the ferry's list is up.
    pub page: usize,
    /// The isle you're at (the last one, out at sea).
    pub isle: usize,
    /// Where you stand at each isle's pier, and the way you face.
    pub docks: Vec<(Vec3, f32)>,
    /// With a rod in hand (`fish.rs`): stood still, but free to look about.
    pub angling: bool,
    pub paused: bool,
    pub dark: f32,
}

pub fn captain_look() -> Look {
    Look { pieces: &["head", "hands", "legs", "coat", "hair_long", "tricorn", "plume", "sword"], skin: [214, 158, 122], fin: [214, 120, 52], hair: [64, 40, 28], coat: [128, 32, 36], trim: [172, 128, 62], vest: [120, 104, 82], shirt: [236, 226, 206], trousers: [70, 62, 68], boots: [58, 40, 30], hat: [48, 38, 40], head: [1.0; 3], build: [1.0; 3] }
}

/// Somebody as they're drawn: their clothes, and for fish folk their own head, hands, feet and colours.
fn look_of(who: Who) -> Look {
    let l = clothes_of(who);
    let k = match who { Who::Local(n) => n as usize, _ => 1 };
    // (two or three colours of each kind: skin, fins)
    let (coat, plain, colours): (&'static [&'static str], &'static [&'static str], [([u8; 3], [u8; 3]); 3]) = match who.kin() {
        Kin::Human | Kin::HalfGiant => return desert(who, l),
        Kin::Bear => return frostkin(who, l),
        Kin::Reef => (&["reef", "webbed", "bare_legs", "coat"], &["reef", "webbed", "bare_legs", "shirt"], [([92, 134, 152], [240, 196, 84]), ([62, 150, 126], [238, 132, 48]), ([196, 104, 92], [250, 214, 160])]),
        Kin::Shark => (&["shark", "webbed", "bare_legs", "coat", "backfin"], &["shark", "webbed", "bare_legs", "shirt", "backfin"], [([124, 142, 156], [96, 112, 126]), ([92, 112, 136], [70, 86, 106]), ([150, 138, 118], [116, 104, 88])]),
        Kin::Angler => (&["angler", "webbed", "bare_legs", "coat"], &["angler", "webbed", "bare_legs", "shirt"], [([98, 74, 96], [168, 84, 104]), ([72, 82, 104], [120, 150, 170]), ([118, 78, 66], [196, 120, 80])]),
        Kin::Octopus => (&["octopus", "webbed", "bare_legs", "coat"], &["octopus", "webbed", "bare_legs", "shirt"], [([186, 88, 72], [240, 204, 176]), ([140, 96, 158], [226, 200, 226]), ([92, 140, 150], [222, 222, 196])]),
        Kin::Eel => (&["eel", "webbed", "bare_legs", "coat"], &["eel", "webbed", "bare_legs", "shirt"], [([112, 128, 70], [176, 150, 70]), ([82, 104, 112], [210, 182, 92]), ([134, 104, 66], [204, 120, 66])]),
        // (down, quills)
        Kin::Eagle | Kin::Hawk | Kin::Owl | Kin::Falcon | Kin::Raven | Kin::Macaw => return skyborn(who, l),
        Kin::Puffer => (&["puffer", "webbed", "bare_legs", "coat"], &["puffer", "webbed", "bare_legs", "shirt"], [([206, 172, 96], [236, 188, 74]), ([196, 148, 116], [236, 132, 92]), ([146, 166, 120], [232, 206, 96])]),
    };
    let (skin, fin) = colours[k % 3];
    Look { pieces: if l.pieces.contains(&"coat") { coat } else { plain }, skin, fin, head: [1.06; 3], build: stature(who.kin()).1, ..l }
}

/// Doom Island's people, as Jacob drew them and wrote them; everybody else as they are.
fn desert(who: Who, l: Look) -> Look {
    let Who::Local(n) = who else { return l };
    let l = if LOCALS[n as usize].kin == Kin::HalfGiant { Look { build: stature(Kin::HalfGiant).1, head: [0.98; 3], ..l } } else { l };
    match LOCALS[n as usize].part {
        "samira" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_long", "bandana", "scarf"], skin: [184, 124, 86], hair: [44, 30, 26], shirt: [232, 222, 200], trim: [58, 74, 108], trousers: [66, 70, 88], hat: [226, 226, 222], ..l },
        "goltan" => Look { pieces: &["head", "hands", "legs", "coat", "hair_tied", "beard", "bandana", "sword"], skin: [158, 102, 70], hair: [60, 46, 40], coat: [150, 96, 48], trim: [214, 176, 96], vest: [96, 44, 40], shirt: [226, 212, 184], hat: [150, 40, 38], ..l },
        "zara" => Look { pieces: &["head", "hands", "legs", "coat", "hair_long", "satchel"], skin: [142, 90, 62], hair: [34, 26, 26], coat: [112, 46, 78], trim: [222, 178, 92], vest: [210, 160, 84], shirt: [236, 220, 190], ..l },
        "barek" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_tied", "beard"], skin: [150, 98, 68], hair: [30, 24, 24], shirt: [126, 84, 54], trousers: [66, 54, 48], head: [1.04, 1.0, 1.0], build: [1.14, 1.20, 1.06], ..l },
        "sahir" => Look { pieces: &["head", "hands", "legs", "coat", "epaulettes", "scarf", "bandana", "sword"], skin: [166, 110, 76], hair: [36, 26, 24], coat: [122, 30, 34], trim: [226, 180, 84], vest: [70, 40, 38], trousers: [62, 50, 48], hat: [124, 30, 34], build: [1.06, 1.08, 1.02], ..l },
        "doomguard1" | "doomguard2" => Look { pieces: &["head", "hands", "legs", "coat", "epaulettes", "cap", "spear"], skin: if n % 2 == 0 { [176, 120, 84] } else { [134, 86, 60] }, hair: [34, 26, 24], coat: [36, 48, 112], trim: [230, 184, 84], vest: [196, 150, 66], trousers: [70, 60, 58], hat: [206, 160, 70], build: [1.08, 1.10, 1.02], ..l },
        "ozmar" => Look { pieces: &["head", "hands", "legs", "coat", "epaulettes", "beard", "hair_long", "crown"], skin: [190, 134, 98], hair: [72, 60, 56], coat: [132, 22, 34], trim: [238, 190, 84], vest: [228, 196, 120], shirt: [240, 230, 206], trousers: [84, 30, 44], head: [1.06, 1.04, 1.0], build: [1.22, 1.12, 1.04], ..l },
        "nima" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_tied", "scarf", "quiver"], skin: [170, 114, 80], hair: [52, 36, 28], shirt: [196, 164, 112], trim: [60, 128, 122], trousers: [120, 96, 68], ..l },
        "nara" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_long", "bandana", "quiver"], skin: [128, 82, 58], hair: [30, 24, 24], shirt: [108, 124, 84], trousers: [104, 84, 62], hat: [206, 168, 106], ..l },
        "tarsa" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_long", "scarf", "sword"], skin: [178, 116, 80], hair: [36, 26, 26], shirt: [70, 54, 48], trim: [150, 32, 36], trousers: [60, 48, 46], ..l },
        "azrak" => Look { pieces: &["head", "hands", "legs", "coat", "beard", "bandana", "sword"], skin: [150, 98, 70], hair: [26, 22, 24], coat: [44, 38, 42], trim: [216, 84, 36], vest: [110, 30, 28], shirt: [60, 50, 52], trousers: [46, 40, 44], hat: [120, 26, 28], build: [1.10, 1.12, 1.02], ..l },
        "khezan" => Look { pieces: &["head", "hands", "legs", "coat", "hair_tied", "scarf", "sword"], skin: [132, 86, 62], hair: [28, 22, 22], coat: [84, 30, 32], trim: [196, 92, 44], vest: [50, 42, 44], trousers: [54, 46, 46], ..l },
        "orren" => Look { pieces: &["head", "hands", "legs", "coat", "beard", "cap", "spear"], skin: [172, 118, 84], hair: [178, 170, 160], coat: [150, 132, 98], trim: [96, 130, 118], vest: [112, 96, 74], hat: [134, 116, 86], ..l },
        "rokar" => Look { pieces: &["head", "hands", "legs", "coat", "hair_tied", "beard", "satchel"], skin: [124, 80, 56], hair: [210, 204, 196], coat: [86, 118, 112], trim: [222, 186, 110], vest: [160, 132, 88], ..l },
        "bulan" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_long", "beard", "bandana"], skin: [188, 132, 98], hair: [48, 34, 28], shirt: [214, 200, 174], trousers: [104, 78, 56], hat: [222, 212, 190], ..l },
        "dargan" => Look { pieces: &["head", "hands", "legs", "coat", "hair_long", "beard"], skin: [160, 108, 78], hair: [196, 188, 180], coat: [112, 72, 48], trim: [214, 168, 84], vest: [146, 42, 40], trousers: [84, 66, 54], ..l },
        "merek" => Look { pieces: &["head", "hands", "legs", "coat", "epaulettes", "beard", "cap"], skin: [140, 94, 68], hair: [40, 30, 28], coat: [92, 96, 104], trim: [180, 150, 92], vest: [120, 84, 54], hat: [104, 108, 116], ..l },
        "risa" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_long", "scarf"], skin: [196, 140, 104], hair: [126, 60, 36], shirt: [92, 62, 48], trim: [44, 112, 118], trousers: [78, 64, 56], ..l },
        "tharan" => Look { pieces: &["head", "hands", "legs", "shirt", "beard", "bandana"], skin: [150, 98, 72], hair: [150, 62, 34], shirt: [78, 58, 50], trousers: [58, 48, 46], hat: [60, 50, 48], ..l },
        "vorn" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_tied", "beard"], skin: [122, 84, 64], hair: [30, 24, 24], shirt: [120, 40, 36], trousers: [56, 48, 50], ..l },
        "kael" => Look { pieces: &["head", "hands", "legs", "shirt", "hair_tied", "scarf"], skin: [172, 120, 90], hair: [216, 190, 130], shirt: [72, 84, 96], trim: [160, 50, 40], trousers: [70, 60, 58], ..l },
        "cassel" => Look { hair: [52, 40, 36], skin: [184, 130, 96], ..l },
        _ if LOCALS[n as usize].isle >= crate::frost::FROST && matches!(LOCALS[n as usize].kin, Kin::Human | Kin::HalfGiant) && !matches!(LOCALS[n as usize].like, Who::Marine) => {
            // (the North Sea's: furs, wool, and something over their ears)
            let h = |k: i32| crate::land::hash(n as i32, k, 7500);
            let pick = |k: i32, of: &[[u8; 3]]| of[(h(k) * of.len() as f32) as usize % of.len()];
            let cloth = [[46, 72, 108], [128, 44, 40], [74, 92, 78], [150, 118, 74], [86, 60, 92], [60, 62, 74], [172, 92, 44], [44, 104, 108]];
            let sets: [&'static [&'static str]; 7] = [&["head", "hands", "legs", "coat", "hair_long", "scarf", "mantle"], &["head", "hands", "legs", "coat", "hair_tied", "beard", "cap", "scarf"], &["head", "hands", "legs", "shirt", "hair_tied", "scarf", "mantle"], &["head", "hands", "legs", "coat", "hair_long", "scarf", "satchel"], &["head", "hands", "legs", "coat", "hair_tied", "cap", "scarf", "goggles"], &["head", "hands", "legs", "coat", "beard", "cap", "mantle"], &["head", "hands", "legs", "shirt", "hair_long", "scarf", "bandana", "coil"]];
            Look { pieces: sets[(h(1) * 7.0) as usize % 7], skin: pick(2, &[[232, 184, 154], [214, 158, 124], [188, 130, 98], [150, 100, 74], [122, 80, 60]]), fin: [206, 200, 190], hair: pick(3, &[[52, 38, 30], [206, 170, 108], [150, 74, 38], [188, 184, 178], [34, 28, 28]]), coat: pick(4, &cloth), shirt: pick(5, &cloth), trim: pick(6, &[[214, 184, 120], [178, 62, 50], [90, 140, 160], [226, 222, 210]]), vest: pick(7, &cloth), hat: pick(8, &cloth), trousers: pick(9, &[[70, 62, 58], [58, 64, 78], [92, 76, 60]]), ..l }
        }
        _ if LOCALS[n as usize].isle > crate::doom::DOOM && matches!(LOCALS[n as usize].kin, Kin::Human | Kin::HalfGiant) => {
            // (the other desert isles: their own cut and colours, no two alike)
            let h = |k: i32| crate::land::hash(n as i32, k, 5400);
            let pick = |k: i32, of: &[[u8; 3]]| of[(h(k) * of.len() as f32) as usize % of.len()];
            let cloth = [[150, 62, 40], [44, 92, 110], [196, 142, 62], [98, 54, 92], [66, 96, 62], [214, 200, 168], [120, 84, 56], [42, 56, 104]];
            let sets: [&'static [&'static str]; 6] = [&["head", "hands", "legs", "shirt", "hair_long", "scarf", "bandana"], &["head", "hands", "legs", "coat", "hair_tied", "beard", "bandana"], &["head", "hands", "legs", "shirt", "hair_tied", "scarf", "satchel"], &["head", "hands", "legs", "coat", "hair_long", "scarf"], &["head", "hands", "legs", "shirt", "beard", "cap"], &["head", "hands", "legs", "coat", "hair_tied", "satchel"]];
            Look { pieces: sets[(h(1) * 6.0) as usize % 6], skin: pick(2, &[[186, 128, 92], [158, 104, 72], [128, 82, 58], [104, 68, 50], [204, 148, 112]]), hair: pick(3, &[[34, 26, 24], [60, 42, 32], [30, 24, 26], [176, 168, 160], [110, 56, 34]]), coat: pick(4, &cloth), shirt: pick(5, &cloth), trim: pick(6, &[[222, 178, 92], [200, 92, 50], [70, 128, 130], [232, 222, 196]]), vest: pick(7, &cloth), trousers: pick(8, &[[86, 72, 58], [64, 60, 72], [120, 98, 70], [70, 54, 48]]), hat: pick(9, &cloth), build: [l.build[0] * (0.96 + 0.14 * h(10)), l.build[1] * (0.96 + 0.16 * h(11)), l.build[2]], ..l }
        }
        _ => l,
    }
}

/// The Frostkin: Frostbite's werebears, as Jacob drew them, and their cousins on the isles round it.
fn frostkin(who: Who, l: Look) -> Look {
    let Who::Local(n) = who else { return l };
    let (brown, white, red, black) = ([132, 96, 68], [236, 232, 222], [150, 92, 62], [48, 44, 48]);
    let l = Look { build: stature(Kin::Bear).1, head: [1.10; 3], fin: [206, 196, 182], boots: [70, 50, 38], ..l };
    match LOCALS[n as usize].part {
        "edda" => Look { pieces: &["brownbear", "mane", "scarf", "paws", "bearfeet", "shirt", "lamp"], skin: brown, hair: [92, 56, 34], shirt: [196, 190, 178], trim: [122, 36, 40], trousers: [70, 62, 66], ..l },
        "hroth" => Look { pieces: &["whitebear", "paws", "bearfeet", "shirt", "apron", "hammer"], skin: white, shirt: [150, 142, 130], trousers: [66, 58, 54], ..l },
        "lampkeeper" => Look { pieces: &["redbear", "specs", "mantle", "scarf", "paws", "bearfeet", "coat", "lamp"], skin: red, coat: [30, 52, 104], trim: [222, 178, 82], vest: [120, 34, 42], trousers: [58, 56, 70], ..l },
        "skarn" => Look { pieces: &["blackbear", "braids", "mantle", "paws", "bearfeet", "coat", "coil"], skin: black, hair: [40, 36, 40], coat: [34, 46, 76], trim: [150, 122, 84], vest: [66, 52, 44], trousers: [50, 48, 54], ..l },
        "frost_rokar" => Look { pieces: &["brownbear", "braids", "mantle", "paws", "bearfeet", "coat", "epaulettes", "sword"], skin: [122, 80, 52], hair: [150, 142, 132], coat: [110, 32, 36], trim: [226, 184, 92], vest: [84, 62, 46], trousers: [60, 50, 48], build: [1.50, 1.62, 1.38], ..l },
        "lyra" => Look { pieces: &["whitebear", "mane", "scarf", "quiver", "paws", "bearfeet", "shirt"], skin: [226, 220, 208], hair: [176, 168, 156], shirt: [72, 92, 84], trim: [150, 52, 44], trousers: [84, 72, 60], build: [1.28, 1.36, 1.24], ..l },
        "thrain" => Look { pieces: &["brownbear", "braids", "paws", "bearfeet", "shirt", "apron", "hammer"], skin: [164, 110, 66], hair: [116, 72, 42], shirt: [64, 76, 96], trousers: [70, 60, 54], ..l },
        "frost_kael" => Look { pieces: &["blackbear", "scarf", "paws", "bearfeet", "shirt", "sword"], skin: [60, 52, 52], shirt: [70, 44, 42], trim: [134, 28, 30], trousers: [48, 42, 44], ..l },
        _ => {
            let h = |k: i32| crate::land::hash(n as i32, k, 7510);
            let pick = |k: i32, of: &[[u8; 3]]| of[(h(k) * of.len() as f32) as usize % of.len()];
            let cloth = [[48, 72, 104], [124, 44, 42], [78, 96, 76], [158, 122, 76], [84, 62, 92], [64, 66, 76], [176, 100, 50], [46, 104, 104]];
            let sets: [&'static [&'static str]; 8] = [&["brownbear", "mantle", "paws", "bearfeet", "coat"], &["whitebear", "scarf", "paws", "bearfeet", "shirt"], &["redbear", "scarf", "paws", "bearfeet", "coat", "satchel"], &["blackbear", "mantle", "paws", "bearfeet", "shirt"], &["brownbear", "mane", "scarf", "paws", "bearfeet", "coat"], &["redbear", "braids", "paws", "bearfeet", "shirt", "coil"], &["whitebear", "mane", "mantle", "paws", "bearfeet", "coat"], &["blackbear", "braids", "scarf", "paws", "bearfeet", "coat"]];
            let k = (h(1) * 8.0) as usize % 8;
            let w = 0.88 + 0.24 * h(2);
            let skin = [brown, white, red, black, brown, red, white, black][k].map(|c: u8| (c as f32 * w).min(250.0) as u8);
            Look { pieces: sets[k], skin, hair: pick(3, &[[92, 58, 36], [150, 142, 132], [56, 44, 40], [150, 80, 40]]), coat: pick(4, &cloth), shirt: pick(5, &cloth), trim: pick(6, &[[214, 178, 96], [170, 56, 48], [96, 144, 160]]), vest: pick(7, &cloth), trousers: pick(8, &[[70, 62, 58], [58, 62, 76], [88, 74, 60]]), ..l }
        }
    }
}

/// Those who fight at the Roar (`arena.rs`'s `CAST` has how tall they are and what they fight with).
pub fn fighter(k: usize) -> Look {
    let plain = Look { coat: [120, 40, 34], trim: [226, 178, 84], vest: [70, 44, 40], shirt: [150, 44, 36], trousers: [74, 52, 44], boots: [70, 46, 32], ..captain_look() };
    match k {
        // the Red Gate's champion, against Old Tideblade the shark
        0 => Look { pieces: &["head", "hands", "legs", "shirt", "hair_tied", "beard", "bandana"], skin: [168, 112, 78], hair: [40, 28, 24], hat: [160, 30, 28], build: [1.14, 1.24, 1.08], ..plain },
        1 => Look { pieces: &["shark", "webbed", "bare_legs", "shirt", "backfin"], skin: [112, 130, 146], fin: [82, 98, 114], shirt: [42, 70, 92], trousers: [46, 54, 70], head: [1.06; 3], build: stature(Kin::Shark).1, ..plain },
        // the Boulder of Ashen Heights, against a reef man quick on his feet
        2 => Look { pieces: &["head", "hands", "legs", "shirt", "beard", "hair_long"], skin: [176, 120, 88], hair: [130, 60, 34], shirt: [92, 70, 52], trousers: [84, 64, 48], head: [0.98; 3], build: stature(Kin::HalfGiant).1, ..plain },
        3 => Look { pieces: &["reef", "webbed", "bare_legs", "shirt"], skin: [196, 104, 92], fin: [250, 214, 160], shirt: [38, 98, 104], trousers: [60, 54, 60], head: [1.06; 3], build: stature(Kin::Reef).1, ..plain },
        // a woman of the sand scouts, against an eel
        4 => Look { pieces: &["head", "hands", "legs", "shirt", "hair_long", "scarf"], skin: [128, 82, 58], hair: [28, 22, 24], shirt: [196, 150, 70], trim: [150, 36, 34], trousers: [96, 76, 54], build: [1.02, 1.08, 1.02], ..plain },
        _ => Look { pieces: &["eel", "webbed", "bare_legs", "shirt"], skin: [82, 104, 112], fin: [210, 182, 92], shirt: [112, 84, 52], trousers: [52, 56, 52], head: [1.06; 3], build: stature(Kin::Eel).1, ..plain },
    }
}

/// The Skyborn: each their own head, wings and talons, and what they wear. (Zephyr, Rook, Sable and the King as Jacob drew them.)
fn skyborn(who: Who, l: Look) -> Look {
    let Who::Local(n) = who else { return l };
    let build = [1.03, 1.05, 1.0];
    match LOCALS[n as usize].part {
        "aeron" => Look { pieces: &["eagle", "crown", "wings", "gloves", "talons", "coat", "epaulettes"], skin: [246, 240, 226], fin: [220, 186, 112], coat: [18, 112, 112], trim: [232, 190, 92], vest: [226, 216, 190], shirt: [240, 232, 214], trousers: [232, 224, 204], head: [1.24; 3], build: [1.14, 1.12, 1.02], ..l },
        "zephyr" => Look { pieces: &["eagle", "scarf", "quiver", "wings", "gloves", "talons", "shirt"], skin: [240, 234, 222], fin: [176, 160, 142], trim: [74, 128, 84], shirt: [112, 84, 56], trousers: [92, 102, 58], head: [1.10; 3], build, ..l },
        "skyguard" => Look { pieces: &["falcon", "spear", "wings", "gloves", "talons", "coat", "epaulettes"], skin: [98, 108, 128], fin: [92, 102, 122], coat: [20, 104, 108], trim: [226, 186, 96], vest: [206, 196, 170], trousers: [216, 206, 184], head: [1.14; 3], build: [1.14, 1.12, 1.02], ..l },
        "rook_guard" => Look { pieces: &["hawk", "scarf", "spear", "wings", "gloves", "talons", "coat", "epaulettes"], skin: [150, 98, 58], fin: [128, 104, 84], coat: [58, 68, 92], trim: [58, 108, 190], vest: [150, 116, 76], trousers: [96, 78, 58], head: [1.16; 3], build: [1.14, 1.12, 1.02], ..l },
        "bran" => Look { pieces: &["raven", "goggles", "wings", "gloves", "talons", "shirt"], skin: [40, 42, 56], fin: [46, 50, 72], shirt: [168, 72, 44], trousers: [74, 62, 56], head: [1.14; 3], build: [1.14, 1.12, 1.02], ..l },
        "sable" => Look { pieces: &["owl", "goggles", "satchel", "wings", "gloves", "talons", "shirt"], skin: [226, 212, 190], fin: [122, 98, 78], shirt: [86, 98, 58], trousers: [112, 88, 62], head: [1.10; 3], build, ..l },
        "pico" => Look { pieces: &["macaw", "satchel", "wings", "gloves", "talons", "shirt"], skin: [206, 44, 34], fin: [38, 104, 190], shirt: [238, 196, 84], trousers: [62, 104, 96], head: [1.14; 3], build, ..l },
        "gale" => Look { pieces: &["falcon", "scarf", "wings", "gloves", "talons", "shirt"], skin: [186, 132, 84], fin: [168, 124, 88], trim: [186, 72, 62], shirt: [202, 190, 164], trousers: [86, 82, 98], head: [1.04; 3], build: [1.02, 1.04, 0.98], ..l },
        "plume" => Look { pieces: &["macaw", "scarf", "wings", "gloves", "talons", "coat"], skin: [66, 148, 74], fin: [226, 178, 52], trim: [240, 220, 170], coat: [122, 58, 116], trousers: [92, 72, 88], head: [1.12; 3], build, ..l },
"abbess" => Look { pieces: &["hornowl", "scarf", "wings", "gloves", "talons", "coat", "epaulettes"], skin: [240, 232, 216], fin: [214, 196, 168], coat: [206, 122, 36], trim: [238, 204, 112], trousers: [150, 60, 44], head: [1.14; 3], build, ..l },
        "updraft" => Look { pieces: &["falcon", "scarf", "wings", "gloves", "talons", "coat"], skin: [150, 154, 172], fin: [120, 126, 150], coat: [214, 134, 44], trim: [168, 52, 40], trousers: [138, 58, 44], head: [1.10; 3], build, ..l },
        "lull" => Look { pieces: &["raven", "satchel", "wings", "gloves", "talons", "coat"], skin: [58, 54, 76], fin: [84, 72, 112], coat: [220, 148, 62], trim: [92, 164, 170], trousers: [138, 58, 44], head: [1.10; 3], build, ..l },
        "tansy" => Look { pieces: &["hornowl", "satchel", "wings", "gloves", "talons", "coat"], skin: [186, 142, 98], fin: [142, 100, 66], coat: [128, 74, 58], trim: [214, 180, 110], trousers: [120, 104, 84], head: [1.10; 3], build, ..l },
        // (everybody else: their own kind's head, and one of a few suits of clothes and colours)
        _ => {
            let k = n as usize;
            let kin = LOCALS[k].kin;
            let set: [&'static [&'static str]; 6] = match kin {
                Kin::Eagle => [&["eagle", "scarf", "wings", "gloves", "talons", "shirt"]; 6],
                Kin::Hawk => [&["hawk", "satchel", "wings", "gloves", "talons", "coat"]; 6],
                Kin::Falcon => [&["falcon", "goggles", "scarf", "wings", "gloves", "talons", "shirt"], &["falcon", "scarf", "satchel", "wings", "gloves", "talons", "shirt"], &["falcon", "quiver", "wings", "gloves", "talons", "shirt"], &["falcon", "goggles", "wings", "gloves", "talons", "coat"], &["falcon", "scarf", "wings", "gloves", "talons", "coat"], &["falcon", "satchel", "wings", "gloves", "talons", "shirt"]],
                Kin::Raven => [&["raven", "goggles", "satchel", "wings", "gloves", "talons", "coat"], &["raven", "scarf", "wings", "gloves", "talons", "shirt"], &["raven", "wings", "gloves", "talons", "coat", "epaulettes"], &["raven", "satchel", "wings", "gloves", "talons", "shirt"], &["raven", "scarf", "wings", "gloves", "talons", "coat"], &["raven", "goggles", "wings", "gloves", "talons", "shirt"]],
                Kin::Macaw => [&["macaw", "scarf", "wings", "gloves", "talons", "shirt"]; 6],
                _ => [&["hornowl", "scarf", "wings", "gloves", "talons", "coat"], &["owl", "scarf", "wings", "gloves", "talons", "shirt"], &["owl", "satchel", "wings", "gloves", "talons", "coat"], &["hornowl", "goggles", "wings", "gloves", "talons", "shirt"], &["owl", "scarf", "wings", "gloves", "talons", "coat"], &["hornowl", "wings", "gloves", "talons", "coat"]],
            };
            let ([skin, fin], a) = (match kin {
                Kin::Eagle => [[238, 232, 220], [150, 134, 116]],
                Kin::Hawk => [[168, 122, 82], [108, 84, 66]],
                Kin::Falcon => [[[132, 138, 156], [112, 118, 140]], [[196, 150, 104], [156, 116, 84]], [[92, 96, 112], [138, 132, 128]]][k % 3],
                Kin::Raven => [[[38, 42, 58], [44, 50, 76]], [[52, 44, 58], [70, 52, 82]], [[34, 46, 50], [40, 66, 70]]][k % 3],
                Kin::Macaw => [[[48, 132, 196], [238, 176, 46]], [[232, 120, 44], [58, 150, 92]], [[206, 44, 34], [38, 104, 190]]][k % 3],
                _ => [[[214, 196, 170], [138, 112, 88]], [[150, 118, 90], [104, 78, 60]], [[236, 228, 214], [168, 160, 150]]][k % 3],
            }, k * 7);
            let c = [[70, 96, 112], [142, 78, 58], [88, 104, 62], [120, 84, 132], [172, 132, 68], [62, 78, 98], [156, 66, 74]];
            Look { pieces: set[k % 6], skin, fin, coat: c[a % 7], shirt: c[(a + 3) % 7], trim: [[226, 196, 120], [198, 84, 62], [110, 160, 168]][k % 3], trousers: [[98, 84, 68], [72, 78, 92], [116, 98, 72]][k % 3], head: [1.12; 3], build, ..l }
        }
    }
}

/// How tall a kind stands against people, and how it's built (chest, arms, legs). Fish folk are bigger and stronger than people, bird folk a little smaller.
pub fn stature(k: Kin) -> (f32, [f32; 3]) {
    match k {
        Kin::Human => (1.0, [1.0; 3]),
        Kin::Reef => (1.10, [1.24, 1.34, 1.18]),
        Kin::Shark => (1.24, [1.38, 1.55, 1.28]),
        Kin::Angler => (1.14, [1.32, 1.42, 1.22]),
        Kin::Octopus => (1.12, [1.28, 1.36, 1.18]),
        Kin::Eel => (1.18, [1.20, 1.32, 1.15]),
        Kin::Puffer => (1.10, [1.42, 1.44, 1.28]),
        // (Jacob, Dec 30, 2026: the bird folk a little smaller than people, "not overly small")
        Kin::Eagle | Kin::Hawk => (0.93, [1.04, 1.06, 1.0]),
        Kin::Raven => (0.93, [1.04, 1.06, 1.0]),
        Kin::Falcon => (0.91, [1.02, 1.04, 1.0]),
        Kin::Owl => (0.90, [1.04, 1.06, 1.0]),
        Kin::Macaw => (0.89, [1.02, 1.04, 1.0]),
        // (half as tall again as anybody, and then some)
        Kin::HalfGiant => (1.74, [1.26, 1.40, 1.20]),
        // (bears: a head taller than anybody, and twice as broad)
        Kin::Bear => (1.16, [1.42, 1.56, 1.34]),
    }
}

fn clothes_of(who: Who) -> Look {
    let plain = Look { skin: [222, 172, 138], hair: [84, 56, 38], coat: [90, 90, 90], trim: [160, 122, 66], vest: [128, 112, 88], shirt: [222, 212, 192], trousers: [104, 90, 74], boots: [74, 52, 38], hat: [150, 48, 44], head: [1.0; 3], ..captain_look() };
    match who {
        Who::Dockmaster => Look { pieces: &["head", "hands", "legs", "coat", "hair_tied", "beard", "cap"], skin: [186, 128, 94], hair: [186, 182, 176], coat: [56, 76, 72], trim: [128, 104, 66], hat: [44, 50, 56], head: [1.05, 1.02, 0.97], ..plain },
        Who::Vale => Look { pieces: &["head", "hands", "legs", "coat", "hair_tied", "epaulettes", "tricorn", "sword"], skin: [140, 94, 68], hair: [38, 28, 26], coat: [36, 62, 118], trim: [226, 218, 198], vest: [222, 214, 196], trousers: [226, 220, 208], boots: [44, 38, 38], hat: [32, 46, 88], head: [0.94, 0.96, 0.98], ..plain },
        Who::Marine => Look { pieces: &["head", "hands", "legs", "coat", "hair_tied", "cap", "sword"], hair: [136, 96, 56], coat: [48, 80, 142], trim: [226, 218, 198], vest: [216, 208, 192], trousers: [220, 214, 202], hat: [230, 226, 216], head: [0.98, 1.0, 1.03], ..plain },
        Who::Merchant => Look { pieces: &["head", "hands", "legs", "coat", "hair_long", "beard"], skin: [234, 190, 158], hair: [158, 82, 42], coat: [104, 66, 118], trim: [196, 156, 84], vest: [170, 140, 80], head: [1.06, 1.03, 0.96], ..plain },
        Who::Sailor => Look { pieces: &["head", "hands", "legs", "shirt", "hair_tied", "beard", "bandana"], skin: [198, 140, 106], hair: [214, 210, 204], shirt: [112, 138, 156], head: [1.0, 1.0, 1.04], ..plain },
        Who::Fisher => Look { pieces: &["head", "hands", "legs", "shirt", "hair_long", "bandana"], skin: [164, 112, 82], hair: [52, 34, 28], shirt: [206, 162, 98], hat: [62, 122, 118], head: [0.95, 0.97, 0.98], ..plain },
        // (each their own hair and coat, so no two are twins)
        Who::Local(n) => {
            let k = n as usize;
            let l = clothes_of(LOCALS[k].like);
            if matches!(LOCALS[k].like, Who::Marine | Who::Vale) {
                return Look { hair: [[60, 40, 30], [150, 110, 70], [40, 34, 34]][k % 3], head: [0.96 + 0.03 * (k % 3) as f32, 1.0, 1.0], ..l };
            }
            Look { hair: [[196, 190, 184], [122, 70, 38], [70, 48, 36], [34, 26, 26], [172, 150, 120], [92, 44, 30]][k % 6], coat: [[70, 88, 104], [96, 74, 52], [74, 50, 44], [40, 96, 100], [92, 98, 58], [66, 98, 62]][k % 6], shirt: [[206, 190, 160], [150, 160, 170], [190, 176, 150], [226, 150, 84], [214, 204, 186], [200, 206, 180]][k % 6], ..l }
        }
        Who::Cart | Who::Thing(_) | Who::Pile(_) | Who::Bench | Who::Wheel | Who::Charts | Who::Ferry | Who::Belt(..) | Who::Boro(_) | Who::Tech(_) | Who::Shuttle | Who::ClimbUp | Who::ClimbDown => plain,
    }
}

fn solid_person(w: &mut World, name: &str, feet: Vec3, moves: bool) -> Entity {
    let e = w.spawn_named(name, Transform::at(feet + Vec3::Z * MIDDLE));
    w.insert(e, if moves { Body::Moved } else { Body::Fixed });
    w.insert(e, Shape::new(ShapeKind::Capsule { half_height: 0.6, radius: 0.3 }));
    e
}

/// Puts the captain, the camera, the sun and everybody else in the world, and the game's rules in its frame.
pub fn begin(g: &mut Game, lands: &[Land], places: &[Place]) {
    let (land, place) = (&lands[0], &places[0]);
    let w = &mut g.world;
    let (from, to) = place.pier;
    // just off the boat, part way down the pier, looking at the island
    let start = Vec3::new(0.0, from - 30.0, DECK);
    let captain = solid_person(w, "Captain", start, true);
    w.insert(captain, Walker { step_height: 0.52, max_slope: 48.0, jump_speed: 6.4, ..Walker::default() });
    let figure = w.spawn_named("Captain's body", Transform::at(start));
    body::joints(w, figure, 0.0);
    let camera = w.spawn_named("Camera", Transform::at(start + Vec3::new(0.0, -4.0, 2.0)));
    w.insert(camera, View { fov: 62.0, near: if std::env::var_os("DRIFTWOOD_FAR").is_some() { 25.0 } else if crate::low() { 0.2 } else { 0.1 }, far: 16000.0 });
    w.insert(camera, Orbit { target: "Captain".into(), look_at: Vec3::Z * 0.62, distance: 4.0, min_distance: 1.6, max_distance: 10.0, pitch: 10.0, min_pitch: -38.0, max_pitch: 72.0, ..Orbit::default() });
    let sun = w.spawn_named("Sun", Transform { rotation: Quat::from_rotation_z(-0.75) * Quat::from_rotation_x(0.92), ..Transform::default() });
    w.insert(sun, SunLight { color: [1.0, 0.93, 0.80], intensity: 3.4 });

    let fort = Vec3::new(-79.5, -40.5, 0.0);
    let mut people = Vec::new();
    for (who, x, y, yaw) in [
        (Who::Dockmaster, 1.3, from + 6.0, 2.8f32),
        (Who::Vale, fort.x, fort.y, 2.9),
        (Who::Marine, fort.x - 10.5, fort.y + 0.8, 3.3),
        (Who::Merchant, VILLAGE.x - 7.5, VILLAGE.y + 3.0, -1.7),
        (Who::Sailor, -8.6, to + 4.5, 0.2),
        (Who::Fisher, -13.0, from + 5.0, -2.7),
    ] {
        let p = Vec2::new(x, y);
        let at = if who == Who::Sailor { p.extend(DECK) } else { land.on(p) };
        let solid = solid_person(w, &format!("{who:?}"), at, false);
        let root = w.spawn_named(&format!("{who:?}'s body"), Transform { translation: at, rotation: Quat::from_rotation_z(yaw), scale: Vec3::splat(0.96 + (x.abs() * 7.0).fract() * 0.07) * stature(who.kin()).0 });
        body::joints(w, root, x.abs() * 3.0);
        people.push(Person { who, root, solid, at, yaw, home: yaw });
    }
    for (n, l) in LOCALS.iter().enumerate() {
        let (p, isle) = (Vec2::from(l.at), &ISLES[l.isle]);
        let at = p.extend(l.z.unwrap_or_else(|| lands[l.isle].at(p))) + if crate::drift::aloft(l) { crate::drift::first() } else { isle.at() }.extend(0.0);
        // (on Old Boro: and what's solid of them is where what's solid of him is)
        let (rides, tech) = (crate::colossus::rides(l), crate::meridian::rides(l));
        let (at, yaw) = if rides { crate::colossus::first_of(l) } else if tech { crate::meridian::first_of(l) } else { (at, l.yaw) };
        let solid = solid_person(w, l.name, if rides { crate::colossus::stage_of(l) } else if tech { crate::meridian::stage_of(l) } else { at }, false);
        let root = w.spawn_named(&format!("{}'s body", l.name), Transform { translation: at, rotation: Quat::from_rotation_z(yaw), scale: Vec3::splat(0.95 + (n as f32 * 0.37).fract() * 0.09) * stature(l.kin).0 });
        body::joints(w, root, n as f32 * 1.7);
        people.push(Person { who: Who::Local(n as u16), root, solid, at, yaw, home: yaw });
    }
    let things = THINGS.iter().map(|t| {
        let (p, isle) = (Vec2::from(t.at), &ISLES[t.isle]);
        (p.extend(t.z.unwrap_or_else(|| lands[t.isle].at(p))) + isle.at().extend(0.0), Vec::new())
    }).collect();
    let on = |isle: usize, p: [f32; 2]| (Vec2::from(p) + ISLES[isle].at()).extend(lands[isle].at(p.into()));
    let benches: Vec<Vec3> = BENCHES.iter().enumerate().map(|(n, p)| on(n, *p)).collect();
    for (n, at) in benches.iter().enumerate() {
        let e = w.spawn_named("Workbench", Transform { translation: *at + Vec3::Z * 0.5, rotation: Quat::from_rotation_z(crate::bench::turned(n)), ..Transform::default() });
        w.insert(e, Body::Fixed);
        w.insert(e, Shape::new(ShapeKind::Box { half: Vec3::new(1.3, 0.48, 0.5) }));
    }
    let piles = PILES.iter().map(|&(_, isle, p)| (on(isle, p), Vec::new())).collect();
    Ship::begin(w, places.iter().map(|p| p.pier).collect());
    let docks = places.iter().zip(&ISLES).map(|(p, i)| (p.landing.0 + i.at().extend(0.0), p.landing.1)).collect();
    w.insert_resource(Play { captain, figure, camera, yaw: 0.0, stamina: 100.0, winded: false, lifted: false, swimming: false, diving: false, breath: 100.0, since_ground: 0.0, held: (Vec3::ZERO, 0.0), feet: start.z, tip: 0.0, people, cart: place.cart, things, near: None, story: Story::new(), journal: false, yard: None, slip: (ship::YARD, false), choosing: None, benches, piles, steady: 0, sure: false, map: 0, ferry: false, laying: false, shuttle: false, starting: None, belts: crate::sky::belts(lands), riding: None, runs: crate::sky::runs(lands), page: 0, isle: 0, docks, angling: false, paused: false, dark: 0.0 });
    let input = g.input_mut();
    for (n, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9, KeyCode::Digit0].into_iter().enumerate() {
        input.bind(&format!("answer{}", n + 1), Control::Key(key));
    }
    input.bind("walk", Control::Key(KeyCode::AltLeft));
    input.bind("quit", Control::Key(KeyCode::F10));
    input.bind("journal", Control::Key(KeyCode::KeyJ));
    input.bind("fetch", Control::Key(KeyCode::KeyQ));
    input.bind("table", Control::Key(KeyCode::KeyT));
    input.bind("fish", Control::Key(KeyCode::KeyF));
    input.bind("fish", Control::Pad(PadButton::East));
    input.bind("sell", Control::Key(KeyCode::KeyG));
    input.bind("sell", Control::Pad(PadButton::LeftBumper));
    input.bind("over", Control::Key(KeyCode::Backspace));
    for (name, keys) in [("pick_up", [KeyCode::ArrowUp, KeyCode::KeyW]), ("pick_down", [KeyCode::ArrowDown, KeyCode::KeyS]), ("pick_left", [KeyCode::ArrowLeft, KeyCode::KeyA]), ("pick_right", [KeyCode::ArrowRight, KeyCode::KeyD])] {
        keys.into_iter().for_each(|k| input.bind(name, Control::Key(k)));
    }
    for (name, b) in [("pick_up", PadButton::Up), ("pick_down", PadButton::Down), ("pick_left", PadButton::Left), ("pick_right", PadButton::Right)] {
        input.bind(name, Control::Pad(b));
    }
    g.update.add("on Boro", crate::colossus::come_in);
    g.update.add("on the Meridian", crate::meridian::come_in);
    g.update.add("conveyors", crate::sky::system);
    g.update.add("the ice ferries", crate::frost::system);
    g.update.add("the king's water", crate::doom::system);
    crate::arena::begin(&mut g.world);
    g.update.add("the fights", crate::arena::system);
    g.update.add("airs", crate::south::system);
    g.update.add("breezes", crate::outer::system);
    g.update.add("play", system);
    g.update.add("drift", crate::drift::system);
    g.update.add("ship", ship::system);
    g.update.add("beasts", crate::beasts::system);
    g.update.add("sail", sail::system);
    crate::fish::Fish::begin(&mut g.world);
    g.update.add("fish", crate::fish::system);
    crate::temples::Temples::begin(&mut g.world);
    g.update.add("temples", crate::temples::system);
}

/// Puts everybody's drawn shapes on.
pub fn dress(w: &mut World, r: &mut hearth_render::Renderer) -> Result<(), String> {
    let p = w.resource::<Play>().ok_or("the game hasn't begun")?;
    let mut all = vec![(p.figure, captain_look())];
    all.extend(p.people.iter().map(|q| (q.root, look_of(q.who))));
    if let Some(b) = w.resource::<crate::arena::Bouts>() { all.extend(b.all.iter().map(|f| (f.root, fighter(f.kind)))) }
    let spots: Vec<Vec3> = p.things.iter().map(|t| t.0).collect();
    if crate::low() {
        // no moving shadows on a small card: a soft dark patch under everybody's feet instead
        let n = 64usize;
        let soft: Vec<u8> = (0..n * n).flat_map(|i| { let d = Vec2::new((i % n) as f32 - 31.5, (i / n) as f32 - 31.5).length() / 31.5; [255, 255, 255, (crate::land::smooth(1.0, 0.15, d) * 255.0) as u8] }).collect();
        let texture = Some(r.add_texture(&soft, n as u32, n as u32)?);
        let mesh = r.add_mesh(&hearth_render::shapes::plane(1.0))?;
        for (root, _) in &all {
            let e = w.spawn();
            w.insert(e, Transform { translation: Vec3::Z * 0.04, scale: Vec3::new(1.0, 0.85, 1.0), ..Transform::default() });
            w.set_parent(e, Some(*root))?;
            w.insert(e, hearth_game::Model { mesh, material: hearth_render::Material { color: [0.02, 0.025, 0.035, 0.62], roughness: 1.0, texture, no_shadow: true, ..Default::default() } });
        }
    }
    let load = |r: &mut hearth_render::Renderer, name: &str| -> Result<hearth_game::models::Uploaded, String> {
        let (up, notes) = hearth_game::models::upload(r, hearth_assets::load(&body::data(name))?);
        notes.iter().for_each(|n| eprintln!("{name}: {n}"));
        Ok(up)
    };
    let put = |w: &mut World, from: &hearth_game::models::Uploaded, model: &str, size: f32, yaw: f32, at: Vec3, hidden: bool| {
        let mut parts = Vec::new();
        for (part, m, node) in from.parts_with_nodes() {
            if from.file.nodes[node].name == model {
                let all = glam::Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_z(yaw), at) * m;
                let (scale, rotation, translation) = all.to_scale_rotation_translation();
                let e = w.spawn();
                w.insert(e, Transform { translation, rotation, scale });
                w.insert(e, part);
                if hidden {
                    w.insert(e, hearth_game::Hidden);
                }
                parts.push(e);
            }
        }
        parts
    };
    let found = load(r, "things.glb")?;
    let things: Vec<Vec<Entity>> = THINGS.iter().zip(spots).map(|(t, at)| put(w, &found, t.model, if t.model == "bottle" { 1.35 } else { 1.0 }, t.yaw, at - Vec3::Z * if t.model == "stone" { 0.16 } else { 0.0 }, true)).collect();
    let (benches, heaps) = w.resource::<Play>().map(|p| (p.benches.clone(), p.piles.iter().map(|q| q.0).collect::<Vec<_>>())).unwrap_or_default();
    let shop = load(r, "bench.glb")?;
    let table = put(w, &shop, "charts", 1.0, 0.0, Vec3::ZERO, true);
    if let Some(root) = w.resource::<Ship>().map(|s| s.root) {
        for &e in &table {
            w.set_parent(e, Some(root))?;
        }
    }
    if let Some(s) = w.resource_mut::<Ship>() {
        s.table_parts = table;
    }
    for (n, at) in benches.into_iter().enumerate() {
        put(w, &shop, "bench", 1.0, crate::bench::turned(n), at, false);
    }
    let heaps: Vec<Vec<Entity>> = heaps.into_iter().enumerate().map(|(n, at)| put(w, &shop, crate::bench::STUFF[PILES[n].0], 1.0, n as f32 * 1.3, at, true)).collect();
    if let Some(p) = w.resource_mut::<Play>() {
        p.things.iter_mut().zip(things).for_each(|(t, d)| t.1 = d);
        p.piles.iter_mut().zip(heaps).for_each(|(t, d)| t.1 = d);
    }
    sail::Wake::begin(w, r)?;
    crate::weather::Skies::begin(w, r)?;
    crate::fish::dress(w, r)?;
    crate::sky::dress(w, r)?;
    crate::south::dress(w, r)?;
    crate::outer::dress(w, r)?;
    crate::drift::dress(w, r)?;
    crate::colossus::dress(w, r)?;
    crate::meridian::dress(w, r)?;
    crate::ice::dress(w, r)?;
    let clothes = Wardrobe::load(r)?;
    all.into_iter().try_for_each(|(e, l)| clothes.dress(w, e, &l))
}

/// The short way round from one heading to another.
fn turn_to(from: f32, to: f32, most: f32) -> f32 {
    let d = (to - from + PI).rem_euclid(TAU) - PI;
    from + d.clamp(-most, most)
}

/// The heading (0 north, turning left) that looks along `d`.
pub fn heading(d: Vec2) -> f32 {
    (-d.x).atan2(d.y)
}

fn system(w: &mut World) {
    let Some(mut p) = w.remove_resource::<Play>() else { return };
    frame(&mut p, w);
    w.insert_resource(p);
}

fn frame(p: &mut Play, w: &mut World) {
    let dt = w.resource::<Time>().map_or(0.0, |t| t.delta).clamp(0.0, 0.1);
    let Some(i) = w.resource::<Input>() else { return };
    let motion = Vec2::new(i.axis("move_x"), i.axis("move_y")).clamp_length_max(1.0);
    let (sprint, stroll, jump, act) = (i.held("sprint"), i.held("walk"), i.pressed("jump"), i.pressed("interact"));
    let (sink, rise_up) = (i.held("crouch"), i.held("jump"));
    let (map, menu, rescue) = (i.pressed("map"), i.pressed("menu"), i.pressed("reload"));
    let (quit, journal, over) = (i.pressed("quit"), i.pressed("journal"), i.pressed("over"));
    let fetch = i.pressed("fetch");
    let table = i.pressed("table");
    let pick = [i.pressed("pick_down") as i32 - i.pressed("pick_up") as i32, i.pressed("pick_right") as i32 - i.pressed("pick_left") as i32];
    let answer = (1..=10).find(|n| i.pressed(&format!("answer{n}")));
    let wheel = i.wheel;
    let steering = |w: &World| w.resource::<Ship>().is_some_and(|s| s.helm.is_some());
    // (the key that picks a trade does nothing else)
    let choosing = p.choosing.is_some() || p.starting.is_some();
    if let Some(row) = p.choosing {
        // nothing else till a trade's been picked
        let row = (row as i32 + pick[0]).rem_euclid(Class::ALL.len() as i32) as usize;
        p.choosing = Some(row);
        if let Some(n) = answer.filter(|n| *n <= Class::ALL.len()).map(|n| n - 1).or(act.then_some(row)) {
            p.choosing = None;
            p.story.become_a(Class::ALL[n]);
            // (a new game: and where does it begin?)
            if p.story.flags.iter().all(|f| f == "bench") && p.story.coins == 0 { p.starting = Some(0) }
        }
    } else if let Some(row) = p.starting {
        let row = (row as i32 + pick[0]).rem_euclid(STARTS.len() as i32) as usize;
        p.starting = Some(row);
        if let Some(n) = answer.filter(|n| *n <= STARTS.len()).map(|n| n - 1).or(act.then_some(row)) {
            if let Some(isle) = STARTS[n].3 {
                p.starting = None;
                if isle != p.isle || isle == crate::sky::SKY { p.begin_on(w, isle) }
            }
        }
    }
    let (act, answer, menu, map, journal, jump, rescue) = if choosing { (false, None, false, false, false, false, false) } else { (act, answer, menu, map, journal, jump, rescue) };
    if menu {
        p.sure = false;
        if p.yard.is_some() { p.leave_yard(w) } else if p.journal { p.journal = false } else if p.ferry { p.ferry = false } else if p.map > 0 { p.map = 0 } else { p.paused = !p.paused }
        // the mouse is let go while it's paused
        if let Some(m) = w.resource_mut::<hearth_game::ui::Pointer>() {
            m.free = p.paused;
        }
    }
    let clear = !p.paused && !p.story.talking() && p.yard.is_none();
    if journal && clear {
        (p.journal, p.map, p.ferry) = (!p.journal, 0, false);
    }
    if let (true, Some(n)) = (p.journal, answer) {
        // (the compass follows the one that's picked)
        if let Some(id) = p.story.active().get(n - 1).map(|q| q.id.clone()) {
            p.story.tracked = Some(id);
        }
    }
    if over && p.paused {
        if p.sure {
            (p.sure, p.paused) = (false, false);
            if let Some(m) = w.resource_mut::<hearth_game::ui::Pointer>() {
                m.free = false;
            }
            crate::save::start_over(w, p);
        } else {
            p.sure = true;
        }
    }
    if map && clear {
        p.journal = false;
        if p.story.class == Some(Class::Navigator) {
            (p.map, p.ferry) = ((p.map + 1) % 3, false);
        } else {
            p.story.news = Some(("Only a navigator can read the map".into(), 0.0));
        }
    }
    if quit {
        crate::save::now(w);
        std::process::exit(0);
    }
    let mut act = act;
    let reading = p.paused || p.map > 0 || p.journal;
    if steering(w) {
        if !reading {
            sail::steer(p, w, &sail::Asked { sail: -pick[0], rudder: -motion.x, back: motion.y < -0.5, act, rescue }, dt);
        }
        // (letting go of the wheel isn't also taking hold of it)
        act = false;
    }
    let sailing = steering(w);
    let still = sailing || p.riding.is_some() || p.choosing.is_some() || p.starting.is_some() || p.paused || p.map > 0 || p.ferry || p.journal || p.yard.is_some() || p.angling || p.story.talking();
    let Some(at) = w.get::<Transform>(p.captain).map(|t| t.translation) else { return };
    let look = w.get::<Orbit>(p.camera).map_or(0.0, |o| o.yaw.to_radians());
    let grounded = w.get::<Walker>(p.captain).is_some_and(|k| k.grounded);

    // in the water: afloat when it's over the chest, out again when the bottom lifts them
    p.swimming = if p.swimming { at.z < -0.24 + crate::sea::rise(w, at.truncate()).max(0.0) || !grounded && at.z < 0.1 } else { at.z < -0.30 };
    // C goes under; the top of the water's where a dive ends
    let (sink, rise_up) = (sink && !still, rise_up && !still);
    p.diving = p.swimming && (sink || p.diving && at.z < -0.62);
    let held_up = p.swimming && crate::temples::held_up(w, at.truncate());
    let moving = !still && motion.length() > 0.12;
    let running = sprint && moving && !p.swimming && !p.winded;
    let tough = if p.story.class == Some(Class::Fighter) { 0.5 } else { 1.0 };
    p.stamina = (p.stamina + if p.paused { 0.0 } else { dt } * if p.diving { 0.0 } else if held_up { 5.0 } else if p.swimming { -4.0 * tough } else if running { -9.0 * tough } else { 16.0 }).clamp(0.0, 100.0);
    p.breath = (p.breath + if p.paused { 0.0 } else if p.diving && at.z < -0.75 { -dt * 100.0 / BREATH * tough } else { dt * 45.0 }).clamp(0.0, 100.0);
    // (once out of breath, no sprinting till it's a quarter back)
    p.winded = p.stamina < 1.0 || p.winded && p.stamina < 25.0;
    let speed = if p.diving { DIVE } else if p.swimming { SWIM } else if running { SPRINT } else if stroll { WALK } else { JOG };
    let mut wish = if moving { (Quat::from_rotation_z(look) * motion.extend(0.0)) * speed } else { Vec3::ZERO };
    // (under water you go the way you're looking, down as well as along)
    let mut climb = (rise_up as i32 - sink as i32) as f32 * SINK;
    if p.diving && moving {
        let pitch = w.get::<Orbit>(p.camera).map_or(0.0, |o| o.pitch.to_radians());
        let ahead = motion.y * speed;
        // (looking a little down at your own back is still straight ahead)
        let pitch = if pitch > 0.0 { (pitch - 0.26).max(0.0) * 1.35 } else { pitch * 1.35 }.clamp(-1.35, 1.35);
        climb = (climb - ahead * pitch.sin()).clamp(-DIVE, DIVE);
        wish = Quat::from_rotation_z(look) * Vec3::new(motion.x * speed, ahead * pitch.cos(), 0.0);
    }
    p.isle = nearest(at.truncate());
    let isle = &ISLES[p.isle];
    // (the current turns swimmers back)
    if let Some(away) = isle.beyond(at.truncate() - isle.at()).filter(|_| p.swimming && !held_up) {
        wish -= (away * (wish.truncate().dot(away).max(0.0) + 1.5)).extend(0.0);
    }
    if moving {
        p.yaw = turn_to(p.yaw, heading(wish.truncate()), dt * if p.swimming { 4.0 } else { 11.0 });
    }
    // a step they ought to be up by now: they're put on it (far from the middle of the world numbers are coarser, and feet catch on edges)
    let slow = moving && grounded && !p.swimming && at.distance(p.held.0) < 0.3 * speed * dt;
    p.held = (at, if slow { p.held.1 + dt } else { 0.0 });
    if p.held.1 > 0.06 {
        let to = at + wish.normalize_or_zero() * 0.42;
        let solid = !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER);
        let up = w.resource::<hearth_physics::Physics>().and_then(|f| f.ray_hit(to + Vec3::Z * (0.60 - MIDDLE), -Vec3::Z, 0.58, &[p.captain], solid)).map(|h| 0.60 - h.distance);
        if let Some(up) = up.filter(|u| (0.06..0.52).contains(u)) {
            if let Some(t) = w.get_mut::<Transform>(p.captain) { t.translation += Vec3::Z * (up + 0.03) + wish.normalize_or_zero() * 0.06 }
            p.held.1 = 0.0;
        }
    }
    let rise = if p.swimming { crate::sea::rise(w, at.truncate()) } else { 0.0 };
    let crate_rise = rise;
    if let Some(k) = w.get_mut::<Walker>(p.captain) {
        // (starts and stops are quick, not instant)
        let quick = 1.0 - (-dt * if k.grounded || p.swimming { 14.0 } else { 3.0 }).exp();
        k.wish = k.wish.lerp(wish, quick);
        if sailing || p.riding.is_some() || p.steady > 0 {
            // (carried, or waiting for a deck to stand on)
            (k.wish, k.gravity, k.fall, k.jump) = (Vec3::ZERO, 0.0, 0.0, false);
        } else if p.diving {
            k.gravity = 0.0;
            // (as far up as the top, and no further)
            let want = climb.min((-0.40 + crate_rise - at.z) * 3.5);
            k.fall += (want - k.fall) * (1.0 - (-dt * 5.0).exp());
            k.jump = false;
        } else if p.swimming {
            k.gravity = 0.0;
            // (up and down with the waves)
            k.fall += ((-0.36 + rise - at.z) * 3.5 - k.fall) * (1.0 - (-dt * 6.0).exp());
            k.jump = false;
        } else {
            // (with the monks' feather: held up by the air, for as long as jump's held)
            let gliding = rise_up && !k.grounded && k.fall < -2.0 && p.story.has("feather");
            k.gravity = if gliding { 0.0 } else { 18.0 };
            if gliding {
                k.fall += (-2.6 - k.fall) * (1.0 - (-dt * 4.0).exp());
                if moving { k.wish = k.wish.lerp(wish.normalize_or_zero() * GLIDE, 1.0 - (-dt * 2.0).exp()) }
            }
            k.jump |= jump && !still;
        }
    }
    p.steady = p.steady.saturating_sub(1);
    p.since_ground = if grounded || p.swimming || sailing || p.steady > 0 { 0.0 } else { p.since_ground + dt };
    // carried along by a conveyor
    if let (Some((k, up, s)), false) = (p.riding, p.paused) {
        let line = &p.belts[k];
        let long = crate::sky::length(line);
        let s = s + dt * crate::sky::RIDES;
        let (c, way) = crate::sky::along(line, if up { s } else { long - s });
        let feet = c + crate::sky::beside(way) * if up { crate::sky::LANE } else { -crate::sky::LANE };
        if s < long {
            p.riding = Some((k, up, s));
            p.yaw = turn_to(p.yaw, heading(way.truncate() * if up { 1.0 } else { -1.0 }), dt * 4.0);
        } else {
            // (off the end, on their own feet)
            p.riding = None;
            p.steady = 2;
            if up && k == crate::sky::CROWN && p.story.has("south") { p.story.note("crown_up") }
            if p.story.news.is_none() { p.story.news = Some((if up { crate::sky::belt_of(k).1.name.into() } else if k < crate::sky::PEAKS.len() { format!("{} dock", crate::sky::PEAKS[k].name) } else { "Off you get".into() }, 0.0)) }
        }
        if let Some(t) = w.get_mut::<Transform>(p.captain) { t.translation = feet + Vec3::Z * (MIDDLE + 0.02) }
        if let Some(q) = w.get_mut::<Walker>(p.captain) { (q.wish, q.gravity, q.fall, q.jump) = (Vec3::ZERO, 0.0, 0.0, false) }
        p.feet = feet.z;
        p.since_ground = 0.0;
    }
    let at = w.get::<Transform>(p.captain).map_or(at, |t| t.translation);
    // out of strength in the water, fallen out of the world, or asked for: back to the pier
    let washed = p.swimming && (p.stamina <= 0.0 || p.breath <= 0.0);
    let mut now = at;
    if washed || at.z < -30.0 || (rescue && !still) {
        // (their own crew's nearer than any pier, if she's at anchor there)
        let aboard = crate::temples::haven(w, at.truncate()).filter(|_| washed);
        let (dock, yaw) = aboard.unwrap_or(p.docks[p.isle]);
        now = p.go(w, dock, yaw);
        if aboard.is_some() { p.steady = 6 }
        p.story.news = Some((if aboard.is_some() { "Your crew haul you out" } else if washed { "A fishing crew pulls you from the water" } else { "Back at the pier" }.into(), 0.0));
    }
    // where to, on the ferry
    if p.shuttle && p.ferry && !p.paused {
        // (aboard the Meridian it's where she's to go)
        let tech = w.resource_mut::<crate::meridian::Meridian>().filter(|m| m.up);
        if let (Some(m), Some(n)) = (tech, answer) {
            if n <= crate::meridian::STOPS.len() { m.asked = Some(9 + n as u8); (p.ferry, p.shuttle) = (false, false) }
        } else if let Some(q) = answer.and_then(|n| stops(p.isle).get(n - 1).copied()) {
            (p.ferry, p.shuttle) = (false, false);
            now = p.go(w, q.1 + Vec3::new(-1.5, -0.6, 0.0) * if p.isle == crate::sky::SKY { 1.0 } else { 0.0 }, if p.isle == crate::sky::SKY { 0.0 } else { q.2 });
            p.story.news = Some((if p.isle == crate::sky::SKY { format!("{} dock", q.0) } else { format!("{}. The ice closes up behind her", q.0) }, 0.0));
        }
    } else if let (true, Some(10), false) = (p.ferry, answer, p.paused) {
        p.page = (p.page + 1) % ISLES.len().div_ceil(PAGE);
    } else if let (true, Some(n), false) = (p.ferry, answer.map(|n| n + p.page * PAGE).filter(|n| *n <= ISLES.len()), p.paused) {
        p.ferry = false;
        if n - 1 == crate::roam::TURTLE && p.isle != n - 1 {
            p.story.news = Some(("Old Shellback swims. Nobody can say where it is today".into(), 0.0));
        } else if p.laying {
            // a course for her to hold
            if let Some(s) = w.resource_mut::<Ship>() {
                s.course = Some(n - 1);
            }
            p.story.news = Some((format!("Course laid for {}. At the wheel, she'll hold it", ISLES[n - 1].name), 0.0));
        } else if crate::isles::sea_of(ISLES[n - 1].at()) != crate::isles::sea_of(ISLES[p.isle].at()) {
            p.story.news = Some(("No ferry crosses the Wild Water, and no ship either, but one. Sail up to it, and the Meridian will find you".into(), 0.0));
        } else if n - 1 != p.isle {
            let (dock, yaw) = p.docks[n - 1];
            now = p.go(w, dock, yaw);
            p.isle = n - 1;
            p.story.news = Some((ISLES[n - 1].name.into(), 0.0));
        }
    }
    // her crew bring the captain's ship round to this pier
    if p.ferry && !p.laying && !p.shuttle && fetch && !p.paused {
        let here = p.isle;
        let far = w.resource::<Ship>().is_some_and(|s| s.owned && crate::isles::sea_of(match s.lies { Lies::Pier(n) => ISLES[n].at(), Lies::Sea { at, .. } => at }) != crate::isles::sea_of(ISLES[here].at()));
        if far {
            p.ferry = false;
            p.story.news = Some(("She's in the other sea. Your crew won't cross the Wild Water without you".into(), 0.0));
        } else        if let Some(s) = w.resource_mut::<Ship>().filter(|s| s.owned && s.lies != Lies::Pier(here)) {
            s.lies = Lies::Pier(here);
            p.ferry = false;
            p.dark = 1.0;
            p.story.news = Some((format!("Your crew bring the {} alongside", s.design.name()), 0.0));
        }
    }
    p.dark = (p.dark - dt * 0.8).max(0.0);

    // the drawn captain
    let feet = now.z - MIDDLE;
    let airborne = p.since_ground > 0.12 || p.lifted;
    p.feet = if airborne || p.swimming || (feet - p.feet).abs() > 1.0 { feet } else { p.feet + (feet - p.feet) * (1.0 - (-dt * 18.0).exp()) };
    // (a diver lies along the way they're going, head first down and feet first never)
    let slope = w.get::<Walker>(p.captain).map_or(0.0, |k| k.fall.atan2(k.wish.length().max(0.35)));
    p.tip += (if p.diving { if moving || sink || rise_up { (1.30 - slope).clamp(0.12, 2.75) } else { 0.90 } } else if p.swimming { 0.35 + 0.80 * (wish.length() / SWIM).min(1.0) } else { 0.0 } - p.tip) * (1.0 - (-dt * 5.0).exp());
    let along = Quat::from_rotation_z(p.yaw);
    let lean = along * Quat::from_rotation_x(-p.tip);
    // (tipped about the chest, so a swimmer lies along the top of the water)
    let chest = Vec3::new(now.x, now.y, p.feet) + Vec3::Z * 1.25;
    if let (Some(t), false) = (w.get_mut::<Transform>(p.figure), sailing) {
        t.rotation = lean;
        t.translation = chest - lean * (Vec3::Z * 1.25);
    }
    let shown = w.get::<Walker>(p.captain).map_or(0.0, |k| k.wish.length());
    body::step(w, p.figure, Doing { speed: if p.swimming { 0.0 } else { shown }, airborne, swimming: p.swimming }, dt);

    // the camera: over the right shoulder, pulled back a little at a run; held still in a talk
    let ship_long = w.resource::<Ship>().map_or(20.0, |s| ship::plan(if p.yard.is_some() { s.trial } else { s.design }.hull()).long);
    if let Some(o) = w.get_mut::<Orbit>(p.camera) {
        let side = 0.38 * (o.distance / 4.0).min(1.0);
        o.look_at = o.look_at.lerp(Quat::from_rotation_z(look) * (Vec3::X * side) + Vec3::Z * if p.swimming { 0.75 } else { 0.62 }, 1.0 - (-dt * 12.0).exp());
        if sailing {
            o.look_at = Vec3::Z * ship_long * 0.30;
        }
        if p.yard.is_some() {
            o.yaw += dt * 5.0;
            // (she's seen to the right of the list)
            o.look_at = Quat::from_rotation_z(o.yaw.to_radians()) * (Vec3::X * -0.24 * ship_long) + Vec3::Z * ship_long * 0.36;
        }
        let free = !still || p.yard.is_some() || sailing && !reading || p.angling;
        if free {
            o.distance = (o.distance * (1.0 - wheel * 0.1)).clamp(o.min_distance, o.max_distance);
        }
        o.turn = if !free || p.paused { 0.0 } else { 1.0 };
    }
    if let Some(v) = w.get_mut::<View>(p.camera) {
        v.fov += (if running { 67.0 } else { 62.0 } - v.fov) * (1.0 - (-dt * 4.0).exp());
    }

    // who's near, and talking to them
    let belts: Vec<(Who, Vec3)> = if p.riding.is_some() { Vec::new() } else {
        let ends = p.belts.iter().enumerate().filter(|(k, _)| crate::sky::belt_of(*k).0 == p.isle).flat_map(|(k, l)| [(Who::Belt(k as u8, true), l[1] - Vec3::Z * 0.5), (Who::Belt(k as u8, false), l[l.len() - 1] - Vec3::Z * 0.5)]);
        let bells = stops(p.isle).into_iter().map(|q| (Who::Shuttle, q.1));
        ends.chain(bells).collect()
    };
    let found = p.things.iter().enumerate().filter(|(n, _)| THINGS[*n].there(&p.story)).map(|(n, t)| (Who::Thing(n as u8), t.0));
    let spots = p.people.iter().map(|q| (q.who, q.at)).chain(found).chain([(Who::Cart, p.cart), (Who::ClimbUp, CLIMB[0]), (Who::ClimbDown, CLIMB[1])]).chain(belts).chain(p.docks.iter().map(|d| (Who::Ferry, d.0)))
        .chain(p.benches.iter().map(|b| (Who::Bench, *b)))
        .chain(p.piles.iter().enumerate().filter(|(n, _)| p.story.pile_there(*n)).map(|(n, q)| (Who::Pile(n as u16), q.0)))
        .chain(w.resource::<crate::colossus::Boro>().map(|b| b.spots()).unwrap_or_default())
        .chain(w.resource::<crate::meridian::Meridian>().map(|b| b.spots()).unwrap_or_default())
        .chain(w.resource::<Ship>().and_then(|s| s.wheel()).map(|q| (Who::Wheel, q)))
        .chain(w.resource::<Ship>().and_then(|s| s.charts()).map(|q| (Who::Charts, q)));
    p.near = spots.map(|(who, s)| (who, s.distance(now - Vec3::Z * MIDDLE))).filter(|x| x.1 < NEAR).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0).filter(|_| !sailing);
    if p.yard.is_some() && !p.paused {
        if table {
            p.fit_table(w);
        }
        p.choose_ship(w, pick, act);
    } else if p.paused || p.map > 0 || p.ferry || p.journal || sailing || p.riding.is_some() || p.angling || p.choosing.is_some() || p.starting.is_some() {
        // nothing
    } else if p.story.talking() {
        match answer {
            Some(n) => p.story.choose(n - 1),
            None if act || jump => p.story.next(),
            None => {}
        }
    } else if let (true, Some(who), false) = (act, p.near, p.swimming) {
        match who {
            Who::Ferry => (p.ferry, p.page, p.laying, p.shuttle) = (true, p.isle / PAGE, false, false),
            Who::Shuttle => (p.ferry, p.page, p.laying, p.shuttle) = (true, 0, false, true),
            Who::Belt(k, up) => p.riding = Some((k as usize, up, 0.0)),
            Who::Tech(2) => (p.ferry, p.page, p.laying, p.shuttle) = (true, 0, false, true),
            Who::Tech(k) => if let Some(m) = w.resource_mut::<crate::meridian::Meridian>() { m.asked = Some(k) },
            Who::Boro(k) => if let Some(b) = w.resource_mut::<crate::colossus::Boro>() { b.asked = Some(k) },
            Who::Pile(n) => p.story.gather(n as usize),
            Who::Wheel => sail::take(p, w),
            Who::Charts if p.story.class == Some(Class::Navigator) => (p.ferry, p.page, p.laying, p.shuttle) = (true, p.isle / PAGE, true, false),
            Who::Charts => p.story.news = Some(("Only a navigator can make sense of these".into(), 0.0)),
            Who::Bench if p.story.class == Some(Class::Shipwright) => {
                p.slip = (p.isle, true);
                p.enter_yard(w);
            }
            Who::ClimbUp | Who::ClimbDown => {
                let up = who == Who::ClimbUp;
                let (to, yaw) = if up { (CLIMB[1] + Vec3::X * 3.5, -PI / 2.0) } else { (CLIMB[0] - Vec3::X * 3.5, PI / 2.0) };
                p.go(w, to, yaw);
                p.story.news = Some((if up { "High Concord" } else { "Concord Quay" }.into(), 0.0));
            }
            _ => p.story.start(who),
        }
    }
    if let Some(who) = p.story.with {
        let s = where_is(p, who);
        p.yaw = turn_to(p.yaw, heading((s - now).truncate()), dt * 6.0);
    }
    if let Some(n) = &mut p.story.news {
        n.1 += dt;
        if n.1 > 5.0 {
            p.story.news = None;
        }
    }
    // a talk that ends at the shipyard's gate
    if p.story.has("yard") && !p.story.talking() {
        p.story.flags.remove("yard");
        p.slip = (ship::YARD, false);
        p.enter_yard(w);
    }
    if p.story.has("built") && !p.story.has("aboard") && w.resource::<Ship>().is_some_and(|s| s.aboard(now)) {
        p.story.note("aboard");
        let name = w.resource::<Ship>().map(|s| s.design.name()).unwrap_or_default();
        p.story.news = Some((format!("Welcome aboard the {name}, Captain"), 0.0));
    }
    for (n, (at, parts)) in p.things.iter().enumerate() {
        // (the chest's under the sand till it's dug up)
        let gone = at.distance(now) > 160.0 || !THINGS[n].there(&p.story) || THINGS[n].model == "chest" && !p.story.has("chest");
        for &e in parts {
            if w.has::<hearth_game::Hidden>(e) != gone {
                if gone { w.insert(e, hearth_game::Hidden) } else { w.remove::<hearth_game::Hidden>(e); }
            }
        }
    }
    for (n, (at, parts)) in p.piles.iter().enumerate() {
        let gone = at.distance(now) > if crate::low() { 70.0 } else { 160.0 } || !p.story.pile_there(n);
        for &e in parts {
            if w.has::<hearth_game::Hidden>(e) != gone {
                if gone { w.insert(e, hearth_game::Hidden) } else { w.remove::<hearth_game::Hidden>(e); }
            }
        }
    }
    let with = p.story.with;
    for q in &mut p.people {
        let away = now - q.at;
        q.yaw = turn_to(q.yaw, if with == Some(q.who) { heading(away.truncate()) } else { q.home }, dt * 4.0);
        // they watch you go by
        let side = turn_to(0.0, heading(away.truncate()) - q.yaw, PI);
        let glance = if away.length() < 7.0 && side.abs() < 1.5 { side.clamp(-1.0, 1.0) } else { 0.0 };
        if let Some(t) = w.get_mut::<Transform>(q.root) {
            t.rotation = Quat::from_rotation_z(q.yaw);
        }
        if let Some(f) = w.get_mut::<body::Figure>(q.root) {
            f.look[0] += (glance - f.look[0]) * (1.0 - (-dt * 5.0).exp());
        }
        // (on a small laptop, nobody's drawn or moved who's too far off to make out)
        // (nor anywhere, on another isle)
        {
            let gone = away.length() > if crate::low() { 62.0 } else { 260.0 };
            let parts = w.get::<body::Figure>(q.root).map(|f| f.parts.clone()).unwrap_or_default();
            if parts.first().is_some_and(|&e| w.has::<hearth_game::Hidden>(e) != gone) {
                for e in parts {
                    if gone { w.insert(e, hearth_game::Hidden) } else { w.remove::<hearth_game::Hidden>(e); }
                }
            }
            if gone { continue }
        }
        body::step(w, q.root, Doing::default(), dt);
    }
}

/// The docks an isle's own boat goes round (Sky Peak's shuttle, Frostbite's ice-breaking ferries): each one's name, where its bell hangs, and
/// which way you're looking when you've landed.
pub fn stops(isle: usize) -> Vec<(&'static str, Vec3, f32)> {
    let mid = ISLES[isle].at();
    if isle == crate::sky::SKY { return (0..crate::sky::PEAKS.len()).map(|k| (crate::sky::PEAKS[k].name, (crate::sky::bell(k) + mid).extend(crate::sky::shelf(k).2), 0.0)).collect() }
    if isle == crate::frost::FROST { return crate::frost::STOPS.iter().enumerate().map(|(k, (n, at))| (*n, (*at + mid).extend(DECK), [0.0, -PI / 2.0, PI / 2.0][k])).collect() }
    Vec::new()
}

/// The starter islands, one in each sea: their names, their seas, a line about each, and which isle (the ones that are built).
pub const STARTS: [(&str, &str, &str, Option<usize>); 4] = [
    ("Driftwood Isle", "East Sea", "A harbour village, a Marine fort and a mountain pass with a bad name", Some(0)),
    ("Sky Peak Island", "South Sea", "Eight peaks over the water, and the castle of the bird folk", Some(crate::sky::SKY)),
    ("Doom Island", "West Sea", "A desert kingdom with a greedy king, and half-giants in the quarry under his castle", Some(crate::doom::DOOM)),
    ("Frostbite Island", "North Sea", "Three werebear villages in a sea of ice, and a mountain with a bad temper", Some(crate::frost::FROST)),
];

/// How many isles the ferry's list shows at once (keys 1 to 9; 0 turns the page).
pub const PAGE: usize = 9;

/// Where the Climb's cars are got into, at the foot and at the top.
const CLIMB: [Vec3; 2] = [Vec3::new(ISLES_CONCORD.x - LIP - FOOT - 9.0, ISLES_CONCORD.y, QUAY), Vec3::new(ISLES_CONCORD.x - LIP + 9.0, ISLES_CONCORD.y, TOP)];
const ISLES_CONCORD: Vec2 = crate::isles::CONCORD;

impl Play {
    /// Onto the shipyard's slip: the camera goes round the ship while she's designed.
    pub fn enter_yard(&mut self, w: &mut World) {
        self.yard = Some(0);
        if let Some(s) = w.resource_mut::<Ship>() {
            s.trial = s.design;
        }
        self.look_at_ship(w, true);
    }

    fn look_at_ship(&self, w: &mut World, first: bool) {
        let Some((d, yaw)) = w.resource::<Ship>().map(|s| (s.trial, s.berth(self.slip.0, s.trial.hull()).yaw)) else { return };
        let long = ship::plan(d.hull()).long;
        if let Some(o) = w.get_mut::<Orbit>(self.camera) {
            (o.target, o.look_at, o.keep_clear) = ("My ship".into(), Vec3::Z * long * 0.36, false);
            (o.min_distance, o.max_distance, o.distance) = (long * 0.5, long * 2.6, long * 1.62);
            if first {
                (o.yaw, o.pitch) = (yaw.to_degrees() + 62.0, 7.0);
            }
        }
    }

    pub fn leave_yard(&mut self, w: &mut World) {
        self.yard = None;
        // (facing Bess, or the bench)
        let at = w.get::<Transform>(self.captain).map_or(self.docks[self.slip.0].0, |t| t.translation);
        let to = if self.slip.1 { self.benches[self.slip.0] } else { LOCALS.iter().position(|l| l.part == "bess").map_or(at, |n| where_is(self, Who::Local(n as u16))) };
        self.camera_behind(w, heading((to - at).truncate()));
    }

    /// Begins on another of the starter islands: just off the boat, on its pier.
    pub fn begin_on(&mut self, w: &mut World, isle: usize) {
        let (dock, yaw) = self.docks[isle];
        self.go(w, dock, yaw);
        self.isle = isle;
        if isle == crate::sky::SKY { self.story.note("sky_start") }
        if isle == crate::doom::DOOM { self.story.note("doom_start") }
        if isle == crate::frost::FROST { self.story.note("frost_start") }
        let news = self.story.class.map_or(ISLES[isle].name.to_string(), |c| format!("{}. Fair winds, {}", ISLES[isle].name, c.name()));
        self.story.news = Some((news, 0.0));
    }

    /// The camera back over the captain's shoulder, looking along a heading.
    pub fn camera_behind(&self, w: &mut World, yaw: f32) {
        if let Some(o) = w.get_mut::<Orbit>(self.camera) {
            (o.target, o.look_at, o.keep_clear) = ("Captain".into(), Vec3::Z * 0.62, true);
            (o.min_distance, o.max_distance, o.distance) = (1.6, 10.0, 4.0);
            (o.yaw, o.pitch) = (yaw.to_degrees(), 10.0);
        }
    }

    /// Standing at the wheel: feet there, facing so.
    pub fn at_wheel(&mut self, feet: f32, yaw: f32) {
        (self.feet, self.yaw, self.swimming, self.tip, self.stamina) = (feet, yaw, false, 0.0, 100.0);
    }

    /// The shipyard's list: up and down it, along a row, and having her built.
    /// An isle's moved, with everything on it.
    pub fn carry(&mut self, isle: usize, d: Vec3) {
        self.docks[isle].0 += d;
        self.benches[isle] += d;
        self.people.iter_mut().filter(|q| matches!(q.who, Who::Local(n) if LOCALS[n as usize].isle == isle)).for_each(|q| q.at += d);
        self.things.iter_mut().zip(&THINGS).filter(|t| t.1.isle == isle).for_each(|t| t.0.0 += d);
        self.piles.iter_mut().zip(&PILES).filter(|t| t.1.1 == isle).for_each(|t| t.0.0 += d);
    }

    /// The Sky Temple's moved, and the monks with it.
    pub fn lift(&mut self, d: Vec3, w: &mut World) {
        for q in self.people.iter_mut().filter(|q| matches!(q.who, Who::Local(n) if crate::drift::aloft(&LOCALS[n as usize]))) {
            q.at += d;
            for e in [q.root, q.solid] { if let Some(t) = w.get_mut::<Transform>(e) { t.translation += d } }
        }
    }

    /// Has the navigator's table fitted, while she's on the slip.
    fn fit_table(&mut self, w: &mut World) {
        let Some(s) = w.resource_mut::<Ship>() else { return };
        let (price, need) = ship::TABLE;
        let news = if s.table {
            "She's got a chart table already".to_string()
        } else if !s.owned {
            "Build her first, then the table".to_string()
        } else if self.slip.1 && (0..3).any(|k| self.story.stock[k] < need[k]) {
            format!("A chart table takes {}", crate::bench::list(need))
        } else if !self.slip.1 && self.story.coins < price {
            format!("A chart table costs {price} coins. You have {}", self.story.coins)
        } else {
            if self.slip.1 { (0..3).for_each(|k| self.story.stock[k] -= need[k]) } else { self.story.coins -= price }
            s.table = true;
            "The chart table's fitted, by the wheel".to_string()
        };
        self.story.news = Some((news, 0.0));
    }

    fn choose_ship(&mut self, w: &mut World, pick: [i32; 2], build: bool) {
        let Some(row) = self.yard else { return };
        let row = (row as i32 + pick[0]).rem_euclid(ship::ROWS.len() as i32) as usize;
        self.yard = Some(row);
        if pick[1] != 0 {
            if let Some(s) = w.resource_mut::<Ship>() {
                s.trial.turn(row, pick[1]);
            }
            if row == 0 {
                self.look_at_ship(w, false);
            }
        }
        if build {
            let Some(s) = w.resource_mut::<Ship>() else { return };
            let hull = s.trial.hull();
            let kind = ship::ROWS[0].1[hull].to_lowercase();
            if self.slip.1 {
                // at the bench: with what's been gathered
                let need = if s.hulls[hull] && s.owned { [0; 3] } else { NEEDS[hull] };
                if (0..3).any(|k| self.story.stock[k] < need[k]) {
                    self.story.news = Some((format!("A {kind} takes {}", crate::bench::list(need)), 0.0));
                    return;
                }
                (0..3).for_each(|k| self.story.stock[k] -= need[k]);
            } else {
                let price = if s.hulls[hull] { 0 } else { ship::PRICES[hull] };
                if self.story.coins < price {
                    self.story.news = Some((format!("A {kind} costs {price} coins. You have {}", self.story.coins), 0.0));
                    return;
                }
                self.story.coins -= price;
            }
            (s.hulls[hull], s.design, s.owned, s.lies) = (true, s.trial, true, Lies::Pier(self.slip.0));
            let name = s.design.name();
            // (her first ship's the same quest whoever built her: nothing's left to be asked for)
            if self.slip.1 && !self.story.has("built") {
                ["ship", "timber", "cloth", "anchor"].iter().for_each(|f| self.story.note(f));
            }
            self.story.note("built");
            self.story.news = Some((format!("The {name} is yours. She's at the pier"), 0.0));
            self.leave_yard(w);
        }
    }

    /// Puts the captain somewhere, rested, looking the way they face; the picture comes back up from black. Where their middle is.
    pub fn go(&mut self, w: &mut World, feet: Vec3, yaw: f32) -> Vec3 {
        let now = feet + Vec3::Z * MIDDLE;
        if let Some(t) = w.get_mut::<Transform>(self.captain) {
            t.translation = now;
        }
        if let Some(k) = w.get_mut::<Walker>(self.captain) {
            (k.wish, k.fall) = (Vec3::ZERO, 0.0);
        }
        if let Some(o) = w.get_mut::<Orbit>(self.camera) {
            o.yaw = yaw.to_degrees();
        }
        (self.stamina, self.swimming, self.feet, self.dark, self.yaw) = (100.0, false, feet.z, 1.0, yaw);
        (self.diving, self.breath) = (false, 100.0);
        now
    }
}

/// Where a goal is on the ground (the wheel's isn't here: `Ship::wheel` knows).
pub fn where_is(p: &Play, who: Who) -> Vec3 {
    match who {
        Who::Thing(n) => p.things[n as usize].0,
        Who::Pile(n) => p.piles[n as usize].0,
        Who::Bench => p.benches[p.isle],
        Who::Belt(k, up) => { let l = &p.belts[k as usize]; if up { l[1] } else { l[l.len() - 1] } }
        _ => p.people.iter().find(|q| q.who == who).map_or(p.cart, |q| q.at),
    }
}
