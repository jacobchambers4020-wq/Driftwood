//! What there is to do on the island: who says what when, and the two quests, on Hearth's dialogue and quest kits.

use crate::bench::{NEEDS, PILES};
use hearth_kits::dialogue::{Dialogue, Say, Talk};
use hearth_kits::quests::{Journal, Note, Quest, State};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    Dockmaster,
    Vale,
    Cart,
    Merchant,
    Sailor,
    Fisher,
    Marine,
    /// Somebody on one of the other isles (their number in `LOCALS`).
    Local(u16),
    /// Something lying about to be found (its number in `THINGS`).
    Thing(u8),
    /// The shipwright's bench by each pier.
    Bench,
    /// Something for building with (its number in `PILES`).
    // (there are more than 256 of them)
    Pile(u16),
    /// The wheel of the captain's own ship.
    Wheel,
    /// The navigator's table, aboard.
    Charts,
    /// The bell for the ferry, at every pier.
    Ferry,
    /// Sky Peak's conveyors (which peak's, and whether it's from the bottom), and the boat that goes round its docks.
    Belt(u8, bool),
    Shuttle,
    /// Up on Old Boro: where his trunk comes (0), and his bell (1).
    Boro(u8),
    /// Aboard the Meridian: the lift up (0) and down (1), the helm (2), the stern doors (3).
    Tech(u8),
    /// The railway up the Great Wall: its foot, and its top.
    ClimbUp,
    ClimbDown,
}

/// What the captain was before they were a captain: chosen when a game's begun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Shipwright,
    Musician,
    Fighter,
    Marksman,
    Navigator,
}

impl Class {
    pub const ALL: [Class; 5] = [Class::Shipwright, Class::Musician, Class::Fighter, Class::Marksman, Class::Navigator];

    pub fn name(self) -> &'static str {
        ["Shipwright", "Musician", "Fighter", "Marksman", "Navigator"][self as usize]
    }

    /// What it does for them.
    pub fn about(self) -> &'static str {
        ["Builds ships at the workbench by any pier, from what's gathered", "Calms the sea with a song, and the beasts in it", "Strong as an ox: sprints and swims twice as long", "Sharp eyes: spots things to find from much further off", "The only one who can read the map: your ship sails fastest and smoothest"][self as usize]
    }

    pub fn read(s: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.name().eq_ignore_ascii_case(s))
    }
}

/// What somebody is. Some isles are all human, some all fish folk, and on some they live side by side (`folk`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kin {
    Human,
    Reef,
    Shark,
    Angler,
    Octopus,
    Eel,
    Puffer,
    /// The Skyborn, the South Sea's bird folk.
    Eagle,
    Hawk,
    Owl,
    Falcon,
    Raven,
    Macaw,
    /// The half-giants of Ashen Heights.
    HalfGiant,
    /// The Frostkin: werebears.
    Bear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folk {
    Humans,
    FishFolk,
    Both,
    /// People and the Skyborn.
    Winged,
    /// Only the Skyborn.
    Skyborn,
    /// People and half-giants.
    Giants,
    /// Only half-giants.
    AllGiants,
    /// People and the Frostkin.
    Bears,
    /// Only the Frostkin.
    AllBears,
}

/// Who lives on each isle.
pub fn folk(isle: usize) -> Folk {
    match isle {
        // Sky Peak Island, Kitewind, Thistledown
        18 | 19 | 23 | 28 | 31 | 33 => Folk::Winged,
        // Nestfall, Thunderhead
        20 | 24 | 25 | 29 => Folk::Skyborn,
        // Drumreef (Copperstep's all people)
        22 | 32 | 34 => Folk::Both,
        // Steamstair
        27 => Folk::FishFolk,
        // (Jacob, Jan 1, 2027: "three islands fully giant islands ... maybe four of them, a mix between them. Plus the beginner island")
        // Doom Island, Camelback, Old Paw, Dategrove, the Roar
        35 | 36 | 39 | 40 | 44 => Folk::Giants,
        // High Mesa, Potsherd, Kingsrow
        37 | 42 | 43 => Folk::AllGiants,
        // Bluedome
        41 => Folk::Both,
        // Whitepan, Manyhue; Echo Gap (the rest of the second eight are all people)
        38 | 46 => Folk::Both,
        50 => Folk::Winged,
        // Frostbite, Tuskreach, the Anvil; Hearthhold, Skatemere, Sledgerun; Kettle, Frozen Wake; Rimewater; Ringstones (the rest of the North are all people)
        52 | 55 | 60 => Folk::AllBears,
        53 | 61 | 67 => Folk::Bears,
        56 | 57 => Folk::Both,
        62 => Folk::FishFolk,
        68 => Folk::AllGiants,
        // Driftwood, Greenmantle, Port Halcyon, Brinefield, Ribhaven, Cutlass Cay, Capstead
        0 | 4 | 6 | 12 | 13 | 14 | 17 => Folk::Both,
        // Lantern Ring, Sawtooth, Tanglefoot, Pearl Hollow, Old Shellback
        3 | 8 | 9 | 10 | 15 => Folk::FishFolk,
        // Gullrest, Cinder Isle, High Concord, Millers' Down, Bellspire, Petalmere
        _ => Folk::Humans,
    }
}

/// Somebody on one of the isles: their name, what they say (a part of talk.txt), the isle, where they stand on it (and
/// how high, when it isn't on the ground), which way they face, and who they're dressed like.
pub struct Local {
    pub name: &'static str,
    pub part: &'static str,
    pub isle: usize,
    pub at: [f32; 2],
    pub z: Option<f32>,
    pub yaw: f32,
    pub like: Who,
    pub kin: Kin,
}

/// Something to find: what the prompt says, what it is (a part of talk.txt), the isle and where on it, which way it faces, what
/// has to have happened before it's there to be found, what's set once it has been, and the model it's drawn with.
pub struct Thing {
    pub prompt: &'static str,
    pub part: &'static str,
    pub isle: usize,
    pub at: [f32; 2],
    pub z: Option<f32>,
    pub yaw: f32,
    pub after: &'static str,
    pub flag: &'static str,
    pub model: &'static str,
}

const BOTTLES: u32 = 18;

pub static THINGS: [Thing; 32] = [
    Thing { prompt: "Pick up the bottle", part: "letter1", isle: 0, at: [70.0, -108.0], z: None, yaw: 0.0, after: "", flag: "bottle1", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter2", isle: 1, at: [-60.0, -68.0], z: None, yaw: 0.7, after: "", flag: "bottle2", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter3", isle: 2, at: [-58.0, -304.0], z: None, yaw: 1.4, after: "", flag: "bottle3", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter4", isle: 3, at: [-62.0, -160.0], z: None, yaw: 2.1, after: "", flag: "bottle4", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter5", isle: 4, at: [-50.0, -288.0], z: None, yaw: 2.8, after: "", flag: "bottle5", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter6", isle: 5, at: [-604.0, 26.0], z: None, yaw: 0.5, after: "", flag: "bottle6", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter7", isle: 6, at: [90.0, -202.0], z: None, yaw: 1.2, after: "", flag: "bottle7", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter8", isle: 7, at: [78.0, -244.0], z: None, yaw: 1.9, after: "", flag: "bottle8", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter9", isle: 8, at: [54.0, -132.0], z: None, yaw: 2.6, after: "", flag: "bottle9", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter10", isle: 9, at: [40.0, -190.0], z: None, yaw: 0.3, after: "", flag: "bottle10", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter11", isle: 10, at: [-54.0, -180.0], z: None, yaw: 1.0, after: "", flag: "bottle11", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter12", isle: 11, at: [52.0, -142.0], z: None, yaw: 1.7, after: "", flag: "bottle12", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter13", isle: 12, at: [-52.0, -226.0], z: None, yaw: 2.4, after: "", flag: "bottle13", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter14", isle: 13, at: [54.0, -200.0], z: None, yaw: 0.1, after: "", flag: "bottle14", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter15", isle: 14, at: [54.0, -194.0], z: None, yaw: 0.8, after: "", flag: "bottle15", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter16", isle: 15, at: [38.0, -236.0], z: None, yaw: 1.5, after: "", flag: "bottle16", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter17", isle: 16, at: [54.0, -222.0], z: None, yaw: 2.2, after: "", flag: "bottle17", model: "bottle" },
    Thing { prompt: "Pick up the bottle", part: "letter18", isle: 17, at: [54.0, -208.0], z: None, yaw: 2.9, after: "", flag: "bottle18", model: "bottle" },
    Thing { prompt: "Read the carved stone", part: "stone1", isle: 4, at: [8.0, -176.0], z: None, yaw: 1.0, after: "king", flag: "stone1", model: "stone" },
    Thing { prompt: "Read the carved stone", part: "stone2", isle: 4, at: [64.0, -86.0], z: None, yaw: 1.7, after: "king", flag: "stone2", model: "stone" },
    Thing { prompt: "Read the carved stone", part: "stone3", isle: 4, at: [100.0, 12.0], z: None, yaw: 2.4, after: "king", flag: "stone3", model: "stone" },
    Thing { prompt: "Look at the board", part: "wren_plate", isle: 8, at: [-94.0, -104.0], z: None, yaw: 0.1, after: "wren", flag: "wren_found", model: "plate" },
    Thing { prompt: "Dig here", part: "chest_open", isle: 2, at: [-130.0, -266.0], z: None, yaw: 0.8, after: "", flag: "chest", model: "chest" },
    Thing { prompt: "Search the cave", part: "cave1", isle: 18, at: [-235.9, 209.5], z: Some(1.5), yaw: 0.0, after: "", flag: "cave1", model: "cave" },
    Thing { prompt: "Search the cave", part: "cave2", isle: 18, at: [-374.2, 39.7], z: Some(1.5), yaw: 0.0, after: "", flag: "cave2", model: "cave" },
    Thing { prompt: "Search the cave", part: "cave3", isle: 18, at: [129.5, 282.7], z: Some(1.5), yaw: 0.0, after: "", flag: "cave3", model: "cave" },
    Thing { prompt: "Search the cave", part: "cave4", isle: 18, at: [263.3, -121.2], z: Some(1.5), yaw: 0.0, after: "", flag: "cave4", model: "cave" },
    Thing { prompt: "Fit the wheel on the spindle", part: "spindle_fit", isle: 35, at: [-30.0, -226.4], z: None, yaw: 0.0, after: "wheel", flag: "channels", model: "spindle" },
    Thing { prompt: "Read the king's order", part: "order_copy", isle: 35, at: [-180.5, 155.4], z: None, yaw: 0.0, after: "decree", flag: "order_read", model: "order" },
    Thing { prompt: "Light the beacon", part: "light_ember", isle: 52, at: [13.0, -207.6], z: None, yaw: 0.0, after: "lights", flag: "light_ember", model: "beacon" },
    Thing { prompt: "Light the beacon", part: "light_rime", isle: 52, at: [-290.0, 55.4], z: None, yaw: 0.0, after: "lights", flag: "light_rime", model: "beacon" },
    Thing { prompt: "Light the beacon", part: "light_hollow", isle: 52, at: [304.0, 57.4], z: None, yaw: 0.0, after: "lights", flag: "light_hollow", model: "beacon" },
];

impl Thing {
    /// Whether it's there just now. (Stones and boards stay where they are once they've been read.)
    pub fn there(&self, s: &Story) -> bool {
        match self.model {
            "bottle" => !s.has(self.flag),
            "chest" => s.bottles() == BOTTLES,
            _ => true,
        }
    }

    /// Whether there's anything to do with it.
    pub fn wanted(&self, s: &Story) -> bool {
        self.there(s) && !s.has(self.flag) && (self.after.is_empty() || s.has(self.after))
    }
}

/// (whoever lives on Old Boro: where they are on him)
const BORO: usize = crate::colossus::ISLE;
const fn aback(x: f32, y: f32) -> Option<f32> {
    Some(crate::colossus::back(x, y))
}
const HEAD: Option<f32> = Some(crate::colossus::DECK.2);

pub static LOCALS: [Local; 384] = [
    Local { name: "Nan Pell", part: "nan", isle: 1, at: [15.5, 45.0], z: None, yaw: 2.9, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Joss", part: "joss", isle: 1, at: [3.2, -68.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Brannoch", part: "brannoch", isle: 2, at: [2.4, -225.5], z: None, yaw: 2.8, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Ila", part: "ila", isle: 3, at: [2.2, 27.5], z: Some(crate::place::DECK), yaw: 2.9, like: Who::Fisher, kin: Kin::Angler },
    Local { name: "Quill", part: "quill", isle: 4, at: [-26.0, 64.0], z: None, yaw: 2.7, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Mistress Oake", part: "oake", isle: 4, at: [4.0, -214.0], z: None, yaw: 2.8, like: Who::Merchant, kin: Kin::Human },
    Local { name: "the quay guard", part: "quay", isle: 5, at: [-600.0, 7.5], z: None, yaw: 1.4, like: Who::Marine, kin: Kin::Human },
    Local { name: "the gate guard", part: "gate", isle: 5, at: [-388.0, 13.0], z: None, yaw: 1.5, like: Who::Marine, kin: Kin::Human },
    Local { name: "Commodore Reyes", part: "reyes", isle: 5, at: [-272.0, 10.5], z: None, yaw: 1.6, like: Who::Vale, kin: Kin::Human },
    Local { name: "the harbourmaster", part: "harbourmaster", isle: 6, at: [4.5, -208.0], z: None, yaw: 2.7, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Pim", part: "pim", isle: 6, at: [7.0, -143.0], z: None, yaw: 2.4, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Old Barley", part: "barley", isle: 7, at: [-50.0, -80.0], z: None, yaw: -1.6, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Dot Miller", part: "dot", isle: 7, at: [4.0, -194.0], z: None, yaw: 2.8, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Mother Keel", part: "keel", isle: 8, at: [3.5, -104.0], z: None, yaw: 2.8, like: Who::Dockmaster, kin: Kin::Eel },
    Local { name: "Gnash", part: "rook", isle: 8, at: [-10.0, 27.0], z: None, yaw: 2.4, like: Who::Sailor, kin: Kin::Shark },
    Local { name: "Sedge", part: "sedge", isle: 9, at: [0.6, 15.0], z: Some(crate::place::DECK), yaw: 2.9, like: Who::Fisher, kin: Kin::Eel },
    Local { name: "Grist", part: "grist", isle: 0, at: [4.3, -120.0], z: None, yaw: 2.2, like: Who::Sailor, kin: Kin::Shark },
    Local { name: "Old Wen", part: "wen", isle: 0, at: [3.2, -90.8], z: None, yaw: 2.4, like: Who::Merchant, kin: Kin::Puffer },
    Local { name: "Corrie", part: "corrie", isle: 1, at: [3.0, -48.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Tolly", part: "tolly", isle: 2, at: [-1.4, -225.3], z: None, yaw: -2.8, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Murrow", part: "murrow", isle: 3, at: [1.1, 22.2], z: Some(crate::place::DECK), yaw: 2.6, like: Who::Merchant, kin: Kin::Octopus },
    Local { name: "Bibb", part: "bibb", isle: 3, at: [-7.1, 31.8], z: Some(crate::place::DECK), yaw: -2.4, like: Who::Sailor, kin: Kin::Puffer },
    Local { name: "Shale", part: "shale", isle: 3, at: [-1.1, 4.7], z: Some(crate::place::DECK), yaw: -2.7, like: Who::Fisher, kin: Kin::Reef },
    Local { name: "Marrable", part: "marrable", isle: 4, at: [-29.2, 63.4], z: None, yaw: -2.4, like: Who::Merchant, kin: Kin::Octopus },
    Local { name: "Fenn", part: "fenn", isle: 4, at: [0.8, -212.7], z: None, yaw: -2.7, like: Who::Sailor, kin: Kin::Reef },
    Local { name: "Gullet", part: "gullet", isle: 6, at: [1.3, -206.7], z: None, yaw: -2.6, like: Who::Sailor, kin: Kin::Shark },
    Local { name: "Eight-Hand Dory", part: "dory", isle: 6, at: [3.0, -175.0], z: None, yaw: 2.3, like: Who::Merchant, kin: Kin::Octopus },
    Local { name: "Hob Lamplight", part: "hob", isle: 6, at: [3.8, -141.7], z: None, yaw: -2.6, like: Who::Dockmaster, kin: Kin::Angler },
    Local { name: "Captain Wray", part: "wray", isle: 6, at: [-2.2, -172.9], z: None, yaw: -2.4, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Hettie", part: "hettie", isle: 7, at: [0.8, -192.7], z: None, yaw: -2.7, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Barnaby Tack", part: "tack", isle: 8, at: [6.7, -102.8], z: None, yaw: 2.4, like: Who::Merchant, kin: Kin::Reef },
    Local { name: "Splint", part: "splint", isle: 8, at: [-3.2, -78.7], z: None, yaw: -2.5, like: Who::Sailor, kin: Kin::Angler },
    Local { name: "Bog Annie", part: "annie", isle: 9, at: [1.4, 9.2], z: Some(crate::place::DECK), yaw: 2.6, like: Who::Merchant, kin: Kin::Puffer },
    Local { name: "Tamsin Reed", part: "tamsin", isle: 9, at: [1.7, 0.3], z: Some(crate::place::DECK), yaw: 2.5, like: Who::Fisher, kin: Kin::Reef },
    Local { name: "Old Mudlark", part: "mudlark", isle: 9, at: [2.7, -11.0], z: Some(crate::place::DECK), yaw: 2.3, like: Who::Dockmaster, kin: Kin::Octopus },
    Local { name: "Bess Oakum", part: "bess", isle: 6, at: [-8.0, -214.0], z: None, yaw: -2.6, like: Who::Fisher, kin: Kin::Reef },
    Local { name: "Mother Nacre", part: "nacre", isle: 10, at: [2.6, 30.0], z: Some(crate::place::DECK), yaw: 2.9, like: Who::Merchant, kin: Kin::Octopus },
    Local { name: "Finn Scallop", part: "finn", isle: 10, at: [4.6, -116.0], z: None, yaw: 2.5, like: Who::Sailor, kin: Kin::Reef },
    Local { name: "Old Barnacle", part: "barnacle", isle: 10, at: [-4.6, 101.0], z: None, yaw: -2.6, like: Who::Dockmaster, kin: Kin::Shark },
    Local { name: "Tobias Clapper", part: "clapper", isle: 11, at: [4.6, -134.0], z: None, yaw: 2.6, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Marta Tolling", part: "tolling", isle: 11, at: [6.0, -30.0], z: None, yaw: -0.8, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Brother Hush", part: "hush", isle: 11, at: [68.0, 91.0], z: None, yaw: 2.2, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Wick Raker", part: "raker", isle: 12, at: [4.4, -168.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Sluice", part: "sluice", isle: 12, at: [3.4, -96.0], z: None, yaw: 2.5, like: Who::Fisher, kin: Kin::Eel },
    Local { name: "Pinch", part: "pinch", isle: 12, at: [-4.2, 134.0], z: None, yaw: -2.6, like: Who::Merchant, kin: Kin::Puffer },
    Local { name: "Osric Marrow", part: "marrow", isle: 13, at: [4.6, -152.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Glim", part: "glim", isle: 13, at: [-1.0, 125.0], z: None, yaw: 2.9, like: Who::Dockmaster, kin: Kin::Angler },
    Local { name: "Sal Dunnock", part: "sal", isle: 13, at: [4.6, 1.0], z: None, yaw: 1.7, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Captain Bramble", part: "bramble", isle: 14, at: [4.6, -146.0], z: None, yaw: 2.6, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Scupper", part: "scupper", isle: 14, at: [-9.5, -124.0], z: None, yaw: -1.6, like: Who::Merchant, kin: Kin::Shark },
    Local { name: "One-Bell Jory", part: "jory", isle: 14, at: [4.4, 42.0], z: None, yaw: 2.8, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Auntie Tide", part: "tide", isle: 15, at: [4.6, -214.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Octopus },
    Local { name: "Limpet", part: "limpet", isle: 15, at: [114.0, -30.0], z: None, yaw: 1.6, like: Who::Sailor, kin: Kin::Puffer },
    Local { name: "the Listener", part: "listener", isle: 15, at: [3.6, 19.0], z: Some(59.36), yaw: 2.6, like: Who::Dockmaster, kin: Kin::Angler },
    Local { name: "Hana Rill", part: "hana", isle: 16, at: [4.6, -172.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Old Senn", part: "senn", isle: 16, at: [-26.0, 6.0], z: None, yaw: -1.4, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Keeper Aro", part: "aro", isle: 16, at: [5.0, 62.0], z: None, yaw: 2.7, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Morel Tumbledown", part: "morel", isle: 17, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Spore", part: "spore", isle: 17, at: [-4.8, -104.0], z: None, yaw: -2.4, like: Who::Sailor, kin: Kin::Reef },
    Local { name: "Grandfather Inkwell", part: "inkwell", isle: 17, at: [5.5, 44.0], z: None, yaw: 2.8, like: Who::Fisher, kin: Kin::Octopus },
    Local { name: "Zephyr", part: "zephyr", isle: 18, at: [4.4, -146.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Eagle },
    Local { name: "King Aeron", part: "aeron", isle: 18, at: [0.0, 35.4], z: Some(118.0 + crate::sky::FLOOR + crate::sky::DAIS), yaw: 3.1416, like: Who::Vale, kin: Kin::Eagle },
    Local { name: "the royal guard", part: "skyguard", isle: 18, at: [5.6, 2.6], z: None, yaw: 3.0, like: Who::Marine, kin: Kin::Falcon },
    Local { name: "Kellan Reed", part: "kellan", isle: 18, at: [-201.5, 146.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Lieutenant Arlen", part: "arlen", isle: 18, at: [-72.0, 223.0], z: None, yaw: 3.0, like: Who::Vale, kin: Kin::Human },
    Local { name: "Bran Cinderwing", part: "bran", isle: 18, at: [-298.5, 50.5], z: None, yaw: 2.2, like: Who::Dockmaster, kin: Kin::Raven },
    Local { name: "Rook", part: "rook_guard", isle: 18, at: [240.0, 135.0], z: None, yaw: 2.2, like: Who::Marine, kin: Kin::Hawk },
    Local { name: "Old Tansy", part: "tansy", isle: 18, at: [91.0, 212.0], z: None, yaw: 2.7, like: Who::Merchant, kin: Kin::Owl },
    Local { name: "Mira Flint", part: "mira", isle: 18, at: [-200.4, -136.0], z: None, yaw: 2.6, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Sable", part: "sable", isle: 18, at: [199.0, -134.0], z: None, yaw: -2.6, like: Who::Sailor, kin: Kin::Owl },
    Local { name: "Pico", part: "pico", isle: 18, at: [-78.4, 206.8], z: None, yaw: 0.6, like: Who::Merchant, kin: Kin::Macaw },
    Local { name: "Gale", part: "gale", isle: 18, at: [-210.2, 148.4], z: None, yaw: -0.9, like: Who::Sailor, kin: Kin::Falcon },
    Local { name: "Madam Plume", part: "plume", isle: 18, at: [254.5, 117.0], z: None, yaw: 1.0, like: Who::Merchant, kin: Kin::Macaw },
    Local { name: "Skip Tether", part: "tether", isle: 19, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Odile Vane", part: "odile", isle: 19, at: [-62.0, 57.5], z: None, yaw: 2.8, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Swift", part: "swift", isle: 19, at: [79.0, 72.0], z: None, yaw: 0.8, like: Who::Sailor, kin: Kin::Falcon },
    Local { name: "Twig", part: "twig", isle: 20, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Macaw },
    Local { name: "Mother Broody", part: "broody", isle: 20, at: [-36.5, -61.0], z: None, yaw: -2.2, like: Who::Merchant, kin: Kin::Owl },
    Local { name: "Old Perch", part: "perch", isle: 20, at: [14.5, 46.0], z: Some(crate::south::CANOPY + 0.02), yaw: -1.2, like: Who::Dockmaster, kin: Kin::Hawk },
    Local { name: "Nugget Jo", part: "nugget", isle: 21, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Adit Marl", part: "adit", isle: 21, at: [3.8, -84.0], z: None, yaw: 2.6, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Pan Verdi", part: "verdi", isle: 21, at: [-5.3, 13.0], z: Some(1.6), yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Rill", part: "rill", isle: 22, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Fisher, kin: Kin::Reef },
    Local { name: "Tam Boomer", part: "boomer", isle: 22, at: [3.6, 32.0], z: Some(crate::place::DECK), yaw: 2.8, like: Who::Merchant, kin: Kin::Puffer },
    Local { name: "Cass Rattle", part: "cass", isle: 22, at: [-144.0, 82.0], z: None, yaw: -1.4, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Bale Hardy", part: "bale", isle: 23, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Granny Floss", part: "floss", isle: 23, at: [41.5, -77.5], z: None, yaw: 2.9, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Drowse", part: "drowse", isle: 23, at: [16.5, 86.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Owl },
    Local { name: "Static", part: "static", isle: 24, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Raven },
    Local { name: "Keeper Corvin", part: "corvin", isle: 24, at: [-6.4, 72.4], z: None, yaw: 2.8, like: Who::Dockmaster, kin: Kin::Raven },
    Local { name: "Mistral", part: "mistral", isle: 24, at: [97.0, 33.0], z: None, yaw: 2.4, like: Who::Sailor, kin: Kin::Falcon },
    // (the Sky Temple's: from its own middle, wherever that is)
    Local { name: "Abbess Cirra", part: "abbess", isle: 18, at: [0.0, 22.0], z: Some(crate::drift::HIGH + 0.05), yaw: 3.14, like: Who::Dockmaster, kin: Kin::Owl },
    Local { name: "Brother Updraft", part: "updraft", isle: 18, at: [35.0, -2.0], z: Some(crate::drift::HIGH + 0.05), yaw: 1.4, like: Who::Sailor, kin: Kin::Falcon },
    Local { name: "Sister Lull", part: "lull", isle: 18, at: [-24.0, 6.0], z: Some(crate::drift::HIGH + 0.05), yaw: -2.2, like: Who::Merchant, kin: Kin::Raven },
    Local { name: "Trill", part: "trill", isle: 25, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Macaw },
    Local { name: "Maestro Diapason", part: "diapason", isle: 25, at: [-6.0, 66.0], z: Some(72.72), yaw: 2.8, like: Who::Dockmaster, kin: Kin::Owl },
    Local { name: "Low Tom", part: "lowtom", isle: 25, at: [92.0, 38.0], z: None, yaw: 2.4, like: Who::Merchant, kin: Kin::Hawk },
    Local { name: "Shard Amity", part: "shard", isle: 26, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Kilner Bo", part: "kilner", isle: 26, at: [4.4, 34.0], z: None, yaw: 2.7, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Prisma", part: "prisma", isle: 26, at: [17.0, -64.0], z: None, yaw: 2.2, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Simmer", part: "simmer", isle: 27, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Fisher, kin: Kin::Puffer },
    Local { name: "Mother Scald", part: "scald", isle: 27, at: [7.0, 66.0], z: None, yaw: 1.4, like: Who::Merchant, kin: Kin::Octopus },
    Local { name: "Tepid Ned", part: "tepid", isle: 27, at: [44.0, -66.0], z: None, yaw: 2.4, like: Who::Sailor, kin: Kin::Reef },
    Local { name: "Sencha Reed", part: "sencha", isle: 28, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Mother Steep", part: "steep", isle: 28, at: [0.0, 50.4], z: Some(crate::place::DECK), yaw: 3.14, like: Who::Merchant, kin: Kin::Owl },
    Local { name: "Stillwater", part: "stillwater", isle: 28, at: [13.4, -50.0], z: None, yaw: 1.8, like: Who::Sailor, kin: Kin::Raven },
    Local { name: "Plinth", part: "plinth", isle: 29, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Fisher, kin: Kin::Hawk },
    Local { name: "Elder Mossback", part: "mossback", isle: 29, at: [5.2, 85.5], z: None, yaw: 2.7, like: Who::Dockmaster, kin: Kin::Owl },
    Local { name: "Cairn", part: "cairn", isle: 29, at: [-3.6, 16.0], z: None, yaw: -2.4, like: Who::Sailor, kin: Kin::Falcon },
    Local { name: "Drizzle", part: "drizzle", isle: 30, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Queenie Comb", part: "queenie", isle: 30, at: [4.4, 54.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Smoker Hal", part: "smoker", isle: 30, at: [10.4, -60.0], z: None, yaw: 1.9, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Ballast", part: "ballast", isle: 31, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Sailor, kin: Kin::Hawk },
    Local { name: "Cook Updrift", part: "updrift", isle: 31, at: [-2.4, 64.0], z: None, yaw: 2.2, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Aunt Valve", part: "valve", isle: 31, at: [-7.0, 52.0], z: None, yaw: -2.6, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Windfall", part: "windfall", isle: 32, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Old Bung", part: "bung", isle: 32, at: [-9.0, 50.0], z: None, yaw: -2.0, like: Who::Dockmaster, kin: Kin::Shark },
    Local { name: "Rusty", part: "rusty", isle: 32, at: [7.6, 8.0], z: None, yaw: 2.0, like: Who::Sailor, kin: Kin::Reef },
    Local { name: "Bauble", part: "bauble", isle: 33, at: [4.6, -158.0], z: None, yaw: 2.6, like: Who::Merchant, kin: Kin::Raven },
    Local { name: "Finders", part: "finders", isle: 33, at: [4.0, 24.4], z: None, yaw: 2.7, like: Who::Merchant, kin: Kin::Raven },
    Local { name: "Keepers", part: "keepers", isle: 33, at: [-4.0, 24.4], z: None, yaw: -2.7, like: Who::Sailor, kin: Kin::Human },
    // the bases, the camps, the dens (`camps.rs`), and Flotsam
    Local { name: "Commodore Vane-Tempest", part: "tempest", isle: 6, at: [-106.9, -68.8], z: None, yaw: -1.34, like: Who::Vale, kin: Kin::Human },
    Local { name: "the gate guard", part: "guard6", isle: 6, at: [-89.1, -68.5], z: None, yaw: -1.20, like: Who::Marine, kin: Kin::Human },
    Local { name: "a marine", part: "marine6", isle: 6, at: [-105.7, -74.8], z: None, yaw: -1.74, like: Who::Marine, kin: Kin::Human },
    Local { name: "Major Tansley", part: "tansley", isle: 7, at: [90.8, -143.2], z: None, yaw: 1.32, like: Who::Vale, kin: Kin::Human },
    Local { name: "the gate guard", part: "guard7", isle: 7, at: [73.8, -135.1], z: None, yaw: 1.46, like: Who::Marine, kin: Kin::Human },
    Local { name: "a marine", part: "marine7", isle: 7, at: [92.5, -137.4], z: None, yaw: 0.92, like: Who::Marine, kin: Kin::Human },
    Local { name: "Captain Brisk", part: "brisk", isle: 12, at: [87.8, 115.4], z: None, yaw: 1.43, like: Who::Vale, kin: Kin::Shark },
    Local { name: "the gate guard", part: "guard12", isle: 12, at: [63.3, 121.6], z: None, yaw: 1.57, like: Who::Marine, kin: Kin::Human },
    Local { name: "a marine", part: "marine12", isle: 12, at: [88.8, 121.4], z: None, yaw: 1.03, like: Who::Marine, kin: Kin::Human },
    Local { name: "Colonel Updraught", part: "updraught", isle: 19, at: [59.5, -100.2], z: None, yaw: 1.56, like: Who::Vale, kin: Kin::Human },
    Local { name: "the gate guard", part: "guard19", isle: 19, at: [41.0, -96.4], z: None, yaw: 1.70, like: Who::Marine, kin: Kin::Falcon },
    Local { name: "a marine", part: "marine19", isle: 19, at: [59.8, -94.2], z: None, yaw: 1.16, like: Who::Marine, kin: Kin::Human },
    Local { name: "Wing Captain Tarn", part: "tarn", isle: 24, at: [82.5, -109.0], z: None, yaw: 1.31, like: Who::Vale, kin: Kin::Hawk },
    Local { name: "the gate guard", part: "guard24", isle: 24, at: [66.4, -100.8], z: None, yaw: 1.45, like: Who::Marine, kin: Kin::Raven },
    Local { name: "a marine", part: "marine24", isle: 24, at: [84.3, -103.1], z: None, yaw: 0.91, like: Who::Marine, kin: Kin::Hawk },
    Local { name: "Commander Riptide", part: "riptide", isle: 27, at: [111.4, -61.3], z: None, yaw: 0.95, like: Who::Vale, kin: Kin::Shark },
    Local { name: "the gate guard", part: "guard27", isle: 27, at: [96.6, -46.7], z: None, yaw: 1.09, like: Who::Marine, kin: Kin::Eel },
    Local { name: "a marine", part: "marine27", isle: 27, at: [115.3, -56.6], z: None, yaw: 0.55, like: Who::Marine, kin: Kin::Shark },
    Local { name: "Lieutenant Flint", part: "flint", isle: 26, at: [137.1, -78.2], z: None, yaw: 1.24, like: Who::Vale, kin: Kin::Human },
    Local { name: "the gate guard", part: "guard26", isle: 26, at: [113.7, -67.4], z: None, yaw: 1.38, like: Who::Marine, kin: Kin::Human },
    Local { name: "a marine", part: "marine26", isle: 26, at: [139.3, -72.5], z: None, yaw: 0.84, like: Who::Marine, kin: Kin::Human },
    Local { name: "Red Hattie", part: "hattie", isle: 0, at: [70.0, -11.6], z: None, yaw: 1.08, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Lefty", part: "lefty", isle: 0, at: [55.8, -10.9], z: None, yaw: 1.68, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Mudge", part: "mudge", isle: 4, at: [94.1, -172.5], z: None, yaw: 0.24, like: Who::Sailor, kin: Kin::Eel },
    Local { name: "Skinny Jem", part: "jem", isle: 4, at: [84.6, -161.1], z: None, yaw: 0.84, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Sandy Claw", part: "sandy", isle: 13, at: [-61.5, -11.0], z: None, yaw: -2.31, like: Who::Sailor, kin: Kin::Shark },
    Local { name: "Dusty", part: "dusty", isle: 13, at: [-47.2, -15.2], z: None, yaw: -1.71, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Toadstool Jack", part: "toadstool", isle: 17, at: [60.9, -62.3], z: None, yaw: 0.54, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Spots", part: "spots", isle: 17, at: [48.3, -54.3], z: None, yaw: 1.14, like: Who::Fisher, kin: Kin::Puffer },
    Local { name: "Shadow Bai", part: "bai", isle: 28, at: [-45.9, -36.4], z: None, yaw: -2.07, like: Who::Sailor, kin: Kin::Raven },
    Local { name: "Snapper", part: "snapper", isle: 28, at: [-31.0, -37.0], z: None, yaw: -1.47, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Conker", part: "conker", isle: 32, at: [39.8, -77.7], z: None, yaw: 0.98, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Acorn", part: "acorn", isle: 32, at: [25.0, -75.8], z: None, yaw: 1.58, like: Who::Fisher, kin: Kin::Shark },
    Local { name: "Sticky Meg", part: "meg", isle: 30, at: [53.5, -52.0], z: None, yaw: 0.83, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Thumbs", part: "thumbs", isle: 30, at: [39.2, -47.8], z: None, yaw: 1.43, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Gravel Beak", part: "gravel", isle: 29, at: [37.5, 58.0], z: None, yaw: 0.83, like: Who::Sailor, kin: Kin::Hawk },
    Local { name: "Chip", part: "chip", isle: 29, at: [23.2, 62.2], z: None, yaw: 1.43, like: Who::Fisher, kin: Kin::Raven },
    Local { name: "Off-Key", part: "offkey", isle: 25, at: [49.0, -116.3], z: None, yaw: 0.58, like: Who::Sailor, kin: Kin::Raven },
    Local { name: "Flat", part: "flat", isle: 25, at: [36.1, -108.8], z: None, yaw: 1.18, like: Who::Fisher, kin: Kin::Macaw },
    Local { name: "Captain Wrack", part: "wrack", isle: 8, at: [45.8, -93.2], z: None, yaw: 0.44, like: Who::Dockmaster, kin: Kin::Angler },
    Local { name: "Grapple", part: "grapple", isle: 8, at: [43.8, -84.1], z: None, yaw: 0.64, like: Who::Sailor, kin: Kin::Reef },
    Local { name: "Captain Silt", part: "silt", isle: 9, at: [32.0, -158.4], z: None, yaw: 1.23, like: Who::Dockmaster, kin: Kin::Octopus },
    Local { name: "Leech", part: "leech", isle: 9, at: [23.0, -153.4], z: None, yaw: 1.43, like: Who::Sailor, kin: Kin::Eel },
    Local { name: "Captain Hollow Bess", part: "hollowbess", isle: 34, at: [0.4, 30.6], z: Some(crate::camps::GREAT), yaw: 3.00, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Splinter", part: "splinter", isle: 34, at: [4.4, -90.0], z: None, yaw: 2.70, like: Who::Sailor, kin: Kin::Reef },
    Local { name: "Bilge Annie", part: "bilge", isle: 34, at: [-4.2, -46.0], z: None, yaw: -2.20, like: Who::Merchant, kin: Kin::Human },
    Local { name: "One-Plank Pete", part: "plank", isle: 34, at: [30.0, -14.0], z: None, yaw: 0.20, like: Who::Fisher, kin: Kin::Puffer },
    Local { name: "Dirk", part: "dirk", isle: 31, at: [-3.6, -150.0], z: None, yaw: -2.40, like: Who::Sailor, kin: Kin::Falcon },
    Local { name: "Cutpurse Lil", part: "lil", isle: 33, at: [-3.8, -150.0], z: None, yaw: -2.40, like: Who::Sailor, kin: Kin::Raven },
    // (and who keeps the pirates' shops)
    Local { name: "Bess Cask", part: "cask", isle: 14, at: [-7.2, -150.8], z: None, yaw: -1.57, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Needles", part: "needles", isle: 14, at: [-7.2, -167.8], z: None, yaw: -1.57, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Powder Kegg", part: "kegg", isle: 8, at: [7.4, -131.7], z: None, yaw: 1.57, like: Who::Merchant, kin: Kin::Shark },
    Local { name: "Oddment", part: "oddment", isle: 9, at: [-7.0, -183.3], z: None, yaw: -1.57, like: Who::Merchant, kin: Kin::Octopus },
    Local { name: "Vellum", part: "vellum", isle: 31, at: [-8.4, -164.3], z: None, yaw: -1.57, like: Who::Merchant, kin: Kin::Owl },
    Local { name: "Brimsley", part: "brimsley", isle: 31, at: [12.2, -133.7], z: None, yaw: 1.57, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Hammer Jo", part: "hammer", isle: 33, at: [8.4, -166.2], z: None, yaw: 1.57, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Sip", part: "sip", isle: 33, at: [12.2, -133.7], z: None, yaw: 1.57, like: Who::Merchant, kin: Kin::Macaw },
    Local { name: "Clang", part: "clang", isle: 34, at: [7.4, -78.7], z: None, yaw: 1.57, like: Who::Merchant, kin: Kin::Eel },
    Local { name: "Feather Nell", part: "nell", isle: 34, at: [-7.4, -65.3], z: None, yaw: -1.57, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Tarry Bob", part: "bob", isle: 34, at: [7.4, -33.7], z: None, yaw: 1.57, like: Who::Merchant, kin: Kin::Reef },
    // up in the land behind, one in each isle's first hamlet (`wilds.rs`)
    Local { name: "Farmer Ruck", part: "ruck", isle: 0, at: [332.8, 344.6], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Shark },
    Local { name: "Widow Tern", part: "tern", isle: 1, at: [-180.5, 97.6], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Ashby", part: "ashby", isle: 2, at: [640.8, 450.3], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Old Bracken", part: "bracken", isle: 4, at: [-95.9, 845.1], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Goodwife Penn", part: "penn", isle: 6, at: [11.8, 1103.1], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Hob Furrow", part: "furrow", isle: 7, at: [260.0, 323.5], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Shard", part: "shardy", isle: 8, at: [283.3, 320.5], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Eel },
    Local { name: "Coral Jen", part: "jen", isle: 10, at: [-444.4, 796.7], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Octopus },
    Local { name: "Pinch of Salt", part: "pinchy", isle: 12, at: [-296.9, 938.9], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Dune Marrow", part: "dune", isle: 13, at: [18.5, 522.2], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Hermit Skully", part: "skully", isle: 14, at: [-419.6, 206.8], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Petal Wen", part: "petal", isle: 16, at: [51.3, 600.2], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Stalk", part: "stalk", isle: 17, at: [-239.7, 904.4], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Windle", part: "windle", isle: 19, at: [-330.4, 613.0], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Loam", part: "loam", isle: 20, at: [25.3, 517.3], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Macaw },
    Local { name: "Digger Orr", part: "orr", isle: 21, at: [-433.1, 802.7], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Downy Bess", part: "downy", isle: 23, at: [532.2, 354.6], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Crag", part: "crag", isle: 24, at: [420.0, 259.5], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Raven },
    Local { name: "Echo", part: "echo", isle: 25, at: [355.1, 69.3], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Macaw },
    Local { name: "Sandy Pane", part: "pane", isle: 26, at: [501.0, 468.2], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Drip", part: "drip", isle: 27, at: [423.7, 760.7], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Puffer },
    Local { name: "Reed", part: "reedy", isle: 28, at: [-129.3, 592.3], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Shepherd Quill", part: "shep", isle: 29, at: [-52.5, 897.1], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Hawk },
    Local { name: "Clover Ann", part: "clover", isle: 30, at: [-503.6, 553.8], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Gusty", part: "gusty", isle: 31, at: [318.5, 413.3], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Hawk },
    Local { name: "Russet", part: "russet", isle: 32, at: [110.0, 1217.0], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Trinket", part: "trinket", isle: 33, at: [-273.5, 492.0], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Raven },
    Local { name: "Creeper Moss", part: "creeper", isle: 9, at: [355.4, 437.9], z: None, yaw: -2.40, like: Who::Fisher, kin: Kin::Eel },
    // Doom Island (the people are Jacob's own, from the browser version and his drawing of them)
    Local { name: "Samira", part: "samira", isle: 35, at: [352.0, -186.0], z: None, yaw: -1.57, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Captain Goltan", part: "goltan", isle: 35, at: [341.0, -196.5], z: None, yaw: -1.20, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Zara", part: "zara", isle: 35, at: [292.0, -200.5], z: None, yaw: -0.40, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Barek", part: "barek", isle: 35, at: [313.5, -181.5], z: None, yaw: 2.90, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Sahir", part: "sahir", isle: 35, at: [-184.2, 162.0], z: None, yaw: 3.00, like: Who::Marine, kin: Kin::Human },
    Local { name: "the royal guard", part: "doomguard1", isle: 35, at: [-186.0, 183.0], z: None, yaw: 3.14, like: Who::Marine, kin: Kin::Human },
    Local { name: "the royal guard", part: "doomguard2", isle: 35, at: [-194.0, 183.0], z: None, yaw: 3.14, like: Who::Marine, kin: Kin::Human },
    Local { name: "King Ozmar", part: "ozmar", isle: 35, at: [-190.0, 251.3], z: Some(crate::doom::RIDGE + crate::doom::FLOOR + crate::doom::DAIS), yaw: 3.14, like: Who::Vale, kin: Kin::Human },
    Local { name: "Nima", part: "nima", isle: 35, at: [31.0, 27.0], z: None, yaw: 2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Nara", part: "nara", isle: 35, at: [15.0, 30.0], z: None, yaw: -2.40, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Tarsa", part: "tarsa", isle: 35, at: [163.5, 254.5], z: None, yaw: 2.90, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Azrak", part: "azrak", isle: 35, at: [167.5, 263.0], z: None, yaw: 2.90, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Khezan", part: "khezan", isle: 35, at: [155.5, 222.0], z: None, yaw: 3.00, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Orren", part: "orren", isle: 35, at: [-22.0, -232.0], z: None, yaw: 2.80, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Rokar", part: "rokar", isle: 35, at: [-41.0, -231.0], z: None, yaw: -2.70, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Bulan the mason", part: "bulan", isle: 35, at: [-318.0, -72.0], z: None, yaw: 2.60, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Chief Dargan", part: "dargan", isle: 35, at: [-331.0, -38.0], z: None, yaw: 3.00, like: Who::Dockmaster, kin: Kin::HalfGiant },
    Local { name: "Merek", part: "merek", isle: 35, at: [-303.0, -38.0], z: None, yaw: 3.00, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Risa", part: "risa", isle: 35, at: [-354.0, -74.0], z: None, yaw: -2.20, like: Who::Fisher, kin: Kin::HalfGiant },
    Local { name: "Tharan", part: "tharan", isle: 35, at: [-366.8, -96.0], z: None, yaw: 0.00, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Vorn", part: "vorn", isle: 35, at: [-284.0, -66.0], z: None, yaw: -1.80, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Kael", part: "kael", isle: 35, at: [-347.0, -48.0], z: None, yaw: -2.60, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Lieutenant Cassel", part: "cassel", isle: 35, at: [343.0, 67.5], z: None, yaw: 3.10, like: Who::Vale, kin: Kin::Human },
    Local { name: "the gate guard", part: "guard35", isle: 35, at: [349.0, 51.5], z: None, yaw: 3.00, like: Who::Marine, kin: Kin::Human },
    Local { name: "a marine", part: "marine35", isle: 35, at: [350.5, 70.0], z: None, yaw: 2.60, like: Who::Marine, kin: Kin::Human },
    // the isles round Doom Island
    Local { name: "Hadi", part: "hadi", isle: 36, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Mother Amber", part: "amber", isle: 36, at: [4.6, 27.0], z: None, yaw: 2.80, like: Who::Dockmaster, kin: Kin::HalfGiant },
    Local { name: "Whistle", part: "whistle", isle: 36, at: [-6.0, 98.0], z: None, yaw: -2.60, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Petra", part: "petra", isle: 37, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::HalfGiant },
    Local { name: "Grand Oona", part: "oona", isle: 37, at: [3.4, 106.0], z: None, yaw: 2.80, like: Who::Dockmaster, kin: Kin::HalfGiant },
    Local { name: "Chock", part: "chock", isle: 37, at: [16.0, -84.0], z: None, yaw: 2.20, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Sorrel", part: "sorrel", isle: BORO, at: [-6.6, -17.8], z: aback(-6.6, -17.8), yaw: -2.30, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Wick", part: "wick", isle: BORO, at: [-5.4, 147.0], z: HEAD, yaw: -0.60, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Grit", part: "grit", isle: BORO, at: [-2.9, 46.0], z: aback(-2.9, 46.0), yaw: -0.40, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Dusty Lou", part: "lou", isle: BORO, at: [5.9, -32.4], z: aback(5.9, -32.4), yaw: 1.20, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Old Tusk", part: "mahout", isle: BORO, at: [4.4, 156.4], z: HEAD, yaw: 1.10, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Tumble", part: "tumble", isle: BORO, at: [2.6, 14.0], z: aback(2.6, 14.0), yaw: 0.70, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Brush", part: "brush", isle: 39, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Professor Ines", part: "ines", isle: 39, at: [5.2, 46.0], z: None, yaw: 2.90, like: Who::Vale, kin: Kin::Human },
    Local { name: "Spade", part: "spade", isle: 39, at: [61.8, -63.7], z: None, yaw: 1.60, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Magpie Jack", part: "jack", isle: 39, at: [46.6, -60.4], z: None, yaw: 1.60, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Safia", part: "safia", isle: 40, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Elder Yusra", part: "yusra", isle: 40, at: [4.4, 7.0], z: None, yaw: 2.70, like: Who::Vale, kin: Kin::Human },
    Local { name: "Bucket", part: "bucket", isle: 40, at: [-5.4, -30.0], z: None, yaw: -2.20, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Corin", part: "corin", isle: 41, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Reef },
    Local { name: "Saffron", part: "saffronlady", isle: 41, at: [-5.0, 52.0], z: None, yaw: -2.40, like: Who::Merchant, kin: Kin::Human },
    Local { name: "the Keeper of Tides", part: "tidekeeper", isle: 41, at: [5.4, 78.6], z: None, yaw: 2.90, like: Who::Dockmaster, kin: Kin::Octopus },
    Local { name: "Gorda", part: "gorda", isle: 42, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::HalfGiant },
    Local { name: "Old Kiln", part: "kiln", isle: 42, at: [5.0, 38.0], z: None, yaw: 2.60, like: Who::Dockmaster, kin: Kin::HalfGiant },
    Local { name: "Crumb", part: "crumb", isle: 42, at: [-7.0, -20.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Menna", part: "menna", isle: 43, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Fisher, kin: Kin::HalfGiant },
    Local { name: "the Warden of Kings", part: "kingwarden", isle: 43, at: [5.6, 56.0], z: None, yaw: 2.90, like: Who::Vale, kin: Kin::HalfGiant },
    Local { name: "Hark", part: "hark", isle: 43, at: [-5.2, -44.0], z: None, yaw: -2.40, like: Who::Sailor, kin: Kin::HalfGiant },
    // the Roar
    Local { name: "Crust", part: "crust", isle: 44, at: [5.0, -190.0], z: None, yaw: 2.80, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Bellow the Ringmaster", part: "bellow", isle: 44, at: [5.4, -128.0], z: None, yaw: 2.90, like: Who::Vale, kin: Kin::Human },
    Local { name: "Odds", part: "odds", isle: 44, at: [-5.6, -160.0], z: None, yaw: -2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Runa Ironhand", part: "runa", isle: 44, at: [-7.0, -44.0], z: None, yaw: -2.40, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Stitch", part: "stitch", isle: 44, at: [3.6, -20.0], z: None, yaw: 2.90, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Granddad Fifty", part: "fifty", isle: 44, at: [37.6, -85.1], z: Some(crate::arena::FIRST + 48.0 * 0.9), yaw: 0.28, like: Who::Dockmaster, kin: Kin::Human },
    // more half-giants
    Local { name: "Tor", part: "tor", isle: 37, at: [-4.6, -130.0], z: None, yaw: -2.40, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Big Ada", part: "ada", isle: 37, at: [-9.0, 96.0], z: None, yaw: -2.20, like: Who::Fisher, kin: Kin::HalfGiant },
    Local { name: "Slate", part: "slate", isle: 37, at: [8.0, 118.0], z: None, yaw: 2.40, like: Who::Dockmaster, kin: Kin::HalfGiant },
    Local { name: "Dumpling", part: "dumpling", isle: 42, at: [-5.0, -134.0], z: None, yaw: -2.50, like: Who::Fisher, kin: Kin::HalfGiant },
    Local { name: "Uncle Crock", part: "crock", isle: 42, at: [-4.8, 37.0], z: None, yaw: -2.40, like: Who::Merchant, kin: Kin::HalfGiant },
    Local { name: "Little Jug", part: "jug", isle: 42, at: [8.0, -84.0], z: None, yaw: 2.20, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Bram", part: "bram", isle: 43, at: [-5.4, -130.0], z: None, yaw: -2.40, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Old Sister Flint", part: "bigflint", isle: 43, at: [-6.4, 20.0], z: None, yaw: -2.60, like: Who::Dockmaster, kin: Kin::HalfGiant },
    Local { name: "Pebble", part: "pebble", isle: 43, at: [6.4, -4.0], z: None, yaw: 2.50, like: Who::Fisher, kin: Kin::HalfGiant },
    Local { name: "Hodge", part: "hodge", isle: 36, at: [-4.4, 18.0], z: None, yaw: -2.40, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Tiny", part: "tiny", isle: 39, at: [-6.0, 36.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Marra", part: "marra", isle: 40, at: [5.0, -64.0], z: None, yaw: 2.30, like: Who::Fisher, kin: Kin::HalfGiant },
    // the second eight round Doom Island
    Local { name: "Delve", part: "delve", isle: 45, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Warden Sefa", part: "sefa", isle: 45, at: [4.4, 60.0], z: None, yaw: 2.80, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Rafters", part: "rafters", isle: 45, at: [-5.6, -20.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Brine", part: "brine", isle: 46, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Reef },
    Local { name: "Captain Saltlash", part: "saltlash", isle: 46, at: [4.6, 47.0], z: None, yaw: 2.80, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Axle Annie", part: "axleannie", isle: 46, at: [-5.0, 10.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Toll", part: "toll", isle: 46, at: [40.4, -62.6], z: None, yaw: 1.70, like: Who::Sailor, kin: Kin::Shark },
    Local { name: "Sluicer", part: "sluicer", isle: 47, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Forewoman Brack", part: "brack", isle: 47, at: [-4.6, 42.0], z: None, yaw: -2.80, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Canary", part: "canary", isle: 47, at: [-7.0, 0.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "the gold guard", part: "guard47", isle: 47, at: [-76.0, -56.6], z: None, yaw: 1.50, like: Who::Marine, kin: Kin::Human },
    Local { name: "Prick", part: "prick", isle: 48, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Mother Needle", part: "needle", isle: 48, at: [4.6, 46.0], z: None, yaw: 2.80, like: Who::Vale, kin: Kin::Human },
    Local { name: "Sap", part: "sap", isle: 48, at: [-9.6, -20.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Inky", part: "inky", isle: 49, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "the Glasskeeper", part: "glasskeeper", isle: 49, at: [4.6, 44.0], z: None, yaw: 2.90, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Cinder Nell", part: "cindernell", isle: 49, at: [-7.0, 0.0], z: None, yaw: -2.30, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Soot", part: "soot", isle: 49, at: [42.6, -46.6], z: None, yaw: 1.70, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Swift", part: "gapswift", isle: 50, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Fisher, kin: Kin::Hawk },
    Local { name: "Old Answer", part: "answer", isle: 50, at: [5.0, 92.0], z: None, yaw: 2.80, like: Who::Dockmaster, kin: Kin::Owl },
    Local { name: "Pebble Tom", part: "pebbletom", isle: 50, at: [10.0, -77.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Gno", part: "gno", isle: 51, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "the Timekeeper", part: "timekeeper", isle: 51, at: [-5.0, 40.0], z: None, yaw: -2.80, like: Who::Vale, kin: Kin::Human },
    Local { name: "Star-Eyed Lin", part: "lin", isle: 51, at: [82.0, 128.0], z: None, yaw: 2.40, like: Who::Fisher, kin: Kin::Human },
    Local { name: "a marine", part: "guard51", isle: 51, at: [-77.6, -56.4], z: None, yaw: 1.50, like: Who::Marine, kin: Kin::Human },
    Local { name: "Woad", part: "woad", isle: 38, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Octopus },
    Local { name: "Madam Crimson", part: "crimson", isle: 38, at: [4.8, 44.0], z: None, yaw: 2.80, like: Who::Vale, kin: Kin::Human },
    Local { name: "Splash", part: "splash", isle: 38, at: [-6.2, -26.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Edda", part: "edda", isle: 52, at: [-20.0, -204.0], z: None, yaw: -2.60, like: Who::Fisher, kin: Kin::Bear },
    Local { name: "the Lamp Keeper", part: "lampkeeper", isle: 52, at: [16.5, -199.0], z: None, yaw: 2.40, like: Who::Merchant, kin: Kin::Bear },
    Local { name: "Yrsa", part: "yrsa", isle: 52, at: [-15.0, -168.0], z: None, yaw: -2.20, like: Who::Vale, kin: Kin::Bear },
    Local { name: "Nuka", part: "nuka", isle: 52, at: [34.0, -162.0], z: None, yaw: 2.40, like: Who::Fisher, kin: Kin::Bear },
    Local { name: "Sera", part: "sera", isle: 52, at: [-233.0, 37.5], z: None, yaw: -0.40, like: Who::Merchant, kin: Kin::Bear },
    Local { name: "Skarn", part: "skarn", isle: 52, at: [-286.0, 47.5], z: None, yaw: -1.40, like: Who::Dockmaster, kin: Kin::Bear },
    Local { name: "Varkan", part: "varkan", isle: 52, at: [-279.0, 34.0], z: None, yaw: -1.40, like: Who::Fisher, kin: Kin::Bear },
    Local { name: "Njal", part: "njal", isle: 52, at: [300.0, 38.0], z: None, yaw: 1.40, like: Who::Sailor, kin: Kin::Bear },
    Local { name: "Hroth", part: "hroth", isle: 52, at: [204.0, 67.0], z: None, yaw: 2.70, like: Who::Marine, kin: Kin::Bear },
    Local { name: "Thrain", part: "thrain", isle: 52, at: [205.9, 76.0], z: None, yaw: 1.20, like: Who::Sailor, kin: Kin::Bear },
    Local { name: "Kael of the Ridge", part: "frost_kael", isle: 52, at: [243.0, 97.0], z: None, yaw: 2.00, like: Who::Sailor, kin: Kin::Bear },
    Local { name: "Hargar", part: "hargar", isle: 52, at: [256.0, 121.0], z: None, yaw: 1.00, like: Who::Marine, kin: Kin::Bear },
    Local { name: "Brunna", part: "brunna", isle: 52, at: [222.0, 176.0], z: None, yaw: 0.60, like: Who::Marine, kin: Kin::Bear },
    Local { name: "Borin", part: "borin", isle: 52, at: [158.0, 236.5], z: None, yaw: -2.80, like: Who::Marine, kin: Kin::Bear },
    Local { name: "Rokar", part: "frost_rokar", isle: 52, at: [172.0, 234.0], z: None, yaw: 2.90, like: Who::Dockmaster, kin: Kin::Bear },
    Local { name: "Lyra", part: "lyra", isle: 52, at: [182.0, 238.9], z: None, yaw: 1.50, like: Who::Sailor, kin: Kin::Bear },
    Local { name: "Gudrun", part: "gudrun", isle: 53, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Skald Ottar", part: "ottar", isle: 53, at: [6.5, 56.0], z: None, yaw: 2.60, like: Who::Vale, kin: Kin::Bear },
    Local { name: "the Firekeeper", part: "firekeeper", isle: 53, at: [-6.5, 57.0], z: None, yaw: -2.60, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "a marine", part: "guard53", isle: 53, at: [-76.0, -56.6], z: None, yaw: 1.50, like: Who::Marine, kin: Kin::Human },
    Local { name: "Pike", part: "pike_", isle: 54, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Fisher, kin: Kin::Human },
    Local { name: "the Ice Cutter", part: "icecutter", isle: 54, at: [-5.0, 46.0], z: None, yaw: -2.60, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Frostnip", part: "frostnip", isle: 54, at: [42.6, -46.6], z: None, yaw: 1.70, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Ulf", part: "ulf", isle: 55, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Bear },
    Local { name: "Mother Shag", part: "shag", isle: 55, at: [5.4, 42.0], z: None, yaw: 2.70, like: Who::Dockmaster, kin: Kin::Bear },
    Local { name: "Burr", part: "burr", isle: 55, at: [-7.0, 2.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Bear },
    Local { name: "Simmerling", part: "simmerling", isle: 56, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Puffer },
    Local { name: "Auntie Scald", part: "scald_n", isle: 56, at: [-5.5, 46.0], z: None, yaw: -2.70, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Blub", part: "blub", isle: 56, at: [7.0, 2.0], z: None, yaw: 2.30, like: Who::Sailor, kin: Kin::Octopus },
    Local { name: "Snag", part: "snag", isle: 57, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Angler },
    Local { name: "Admiral Frost", part: "admiralfrost", isle: 57, at: [-4.6, 16.0], z: None, yaw: -2.70, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Splice", part: "splice", isle: 57, at: [5.0, -14.0], z: None, yaw: 2.40, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Chilblain", part: "chilblain", isle: 57, at: [40.4, -62.6], z: None, yaw: 1.70, like: Who::Sailor, kin: Kin::Shark },
    Local { name: "Tansel", part: "tansel", isle: 58, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Wren Highhouse", part: "highhouse", isle: 58, at: [5.0, 50.0], z: None, yaw: 2.60, like: Who::Vale, kin: Kin::Human },
    Local { name: "Moth", part: "moth", isle: 58, at: [-7.0, 0.0], z: None, yaw: -2.30, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Snuff", part: "snuff", isle: 58, at: [42.6, -46.6], z: None, yaw: 1.70, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Orrin", part: "orrin", isle: 59, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Doctor Vesper", part: "vesper", isle: 59, at: [5.0, 76.0], z: None, yaw: 2.70, like: Who::Vale, kin: Kin::Human },
    Local { name: "Comet", part: "comet", isle: 59, at: [-16.0, -2.0], z: None, yaw: -2.00, like: Who::Sailor, kin: Kin::Human },
    Local { name: "a marine", part: "guard59", isle: 59, at: [-77.6, -56.4], z: None, yaw: 1.50, like: Who::Marine, kin: Kin::Human },
    Local { name: "Cinderpaw", part: "cinderpaw", isle: 60, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Bear },
    Local { name: "Forgemother Brand", part: "brand", isle: 60, at: [6.0, 34.0], z: None, yaw: 2.70, like: Who::Dockmaster, kin: Kin::Bear },
    Local { name: "Clinker", part: "clinker", isle: 60, at: [-6.6, -6.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Bear },
    Local { name: "Minnow Jack", part: "minnow_", isle: 61, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Fisher, kin: Kin::Human },
    Local { name: "Twirl", part: "twirl", isle: 61, at: [6.0, 42.0], z: None, yaw: 2.70, like: Who::Merchant, kin: Kin::Bear },
    Local { name: "Old Creel", part: "creel", isle: 61, at: [-2.0, -0.6], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Slush", part: "slush", isle: 62, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Eel },
    Local { name: "Elder Floe", part: "floe_", isle: 62, at: [-5.0, 50.0], z: None, yaw: -2.70, like: Who::Dockmaster, kin: Kin::Reef },
    Local { name: "Brrt", part: "brrt", isle: 62, at: [7.0, 2.0], z: None, yaw: 2.30, like: Who::Sailor, kin: Kin::Puffer },
    Local { name: "Rowan", part: "rowan_", isle: 63, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Steps", part: "steps_", isle: 63, at: [5.0, 27.0], z: None, yaw: 2.60, like: Who::Sailor, kin: Kin::Human },
    Local { name: "the Listener", part: "listener_n", isle: 63, at: [-50.0, 71.0], z: None, yaw: 2.60, like: Who::Vale, kin: Kin::Human },
    Local { name: "Beeswax", part: "beeswax", isle: 64, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "the Trimmer", part: "trimmer", isle: 64, at: [5.0, 48.0], z: None, yaw: 2.60, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Drip", part: "drip_n", isle: 64, at: [-7.0, 2.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Posy", part: "posy", isle: 65, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "the Gardener", part: "gardener", isle: 65, at: [4.5, 72.0], z: None, yaw: 2.60, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Pane", part: "pane_n", isle: 65, at: [-7.0, 2.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Bosun Hale", part: "bosun_", isle: 66, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Commander Thorne", part: "thorne", isle: 66, at: [5.0, 58.0], z: None, yaw: 2.70, like: Who::Vale, kin: Kin::Human },
    Local { name: "the gate guard", part: "guard66", isle: 66, at: [-6.0, 24.0], z: None, yaw: -0.30, like: Who::Marine, kin: Kin::Human },
    Local { name: "a marine", part: "marine66", isle: 66, at: [6.0, 24.0], z: None, yaw: 0.30, like: Who::Marine, kin: Kin::Human },
    Local { name: "Mush", part: "mush", isle: 67, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::Bear },
    Local { name: "Captain Skid", part: "skid", isle: 67, at: [-4.6, 32.0], z: None, yaw: -2.70, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Brake", part: "brake", isle: 67, at: [7.0, -8.0], z: None, yaw: 2.30, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Yelp", part: "yelp", isle: 67, at: [40.4, -62.6], z: None, yaw: 1.70, like: Who::Sailor, kin: Kin::Bear },
    Local { name: "Dolm", part: "dolm", isle: 68, at: [4.6, -158.0], z: None, yaw: 2.60, like: Who::Merchant, kin: Kin::HalfGiant },
    Local { name: "Grandmother Lintel", part: "lintel", isle: 68, at: [5.4, 46.0], z: None, yaw: 2.70, like: Who::Dockmaster, kin: Kin::HalfGiant },
    Local { name: "Sarsen", part: "sarsen", isle: 68, at: [-7.0, 0.0], z: None, yaw: -2.30, like: Who::Sailor, kin: Kin::HalfGiant },
    Local { name: "Lumen", part: "lumen", isle: 57, at: [24.5, 781.0], z: Some(3.2), yaw: 2.60, like: Who::Merchant, kin: Kin::Human },
    Local { name: "Chief Ratchet", part: "ratchet", isle: 57, at: [29.5, 824.0], z: Some(3.2), yaw: 2.00, like: Who::Dockmaster, kin: Kin::Octopus },
    Local { name: "Captain Voss", part: "voss", isle: 57, at: [4.0, 970.5], z: None, yaw: 0.60, like: Who::Vale, kin: Kin::Human },
    Local { name: "Professor Tesser", part: "tesser", isle: 57, at: [-44.0, 808.0], z: None, yaw: 0.30, like: Who::Dockmaster, kin: Kin::Human },
    Local { name: "Button", part: "button", isle: 57, at: [7.0, 1163.0], z: None, yaw: 2.40, like: Who::Sailor, kin: Kin::Human },
    Local { name: "Sprig", part: "sprig", isle: 57, at: [-9.0, 1188.0], z: None, yaw: -0.60, like: Who::Fisher, kin: Kin::Reef },
];

impl Who {
    pub fn kin(self) -> Kin {
        match self {
            Who::Local(n) => LOCALS[n as usize].kin,
            Who::Fisher => Kin::Reef,
            _ => Kin::Human,
        }
    }

    /// What the prompt says.
    pub fn prompt(self) -> String {
        let s = match self {
            Who::Local(n) => return format!("Talk to {}", LOCALS[n as usize].name),
            Who::Thing(n) => return THINGS[n as usize].prompt.into(),
            Who::Pile(n) => return format!("Gather the {}", crate::bench::STUFF[crate::bench::PILES[n as usize].0]),
            Who::Bench => "Work at the shipwright's bench",
            Who::Wheel => "Take the wheel",
            Who::Charts => "Set a course at the chart table",
            Who::Ferry => "Ring for the ferry",
            Who::Belt(k, up) => return if up { format!("Ride the conveyor up to {}", crate::sky::belt_of(k as usize).1.name) } else if (k as usize) < crate::sky::PEAKS.len() { "Ride the conveyor down to the dock".into() } else { "Ride the conveyor down".into() },
            Who::Shuttle => "Ring for the dock shuttle",
            Who::Tech(0) => "Take the lift up to the deck",
            Who::Tech(1) => "Take the lift down to the harbour",
            Who::Tech(2) => "Tell her where to go",
            Who::Tech(_) => "Leave by the stern doors",
            Who::Boro(0) => "Ask Old Boro to put you down",
            Who::Boro(_) => "Ring the bell (he stops, or walks on)",
            Who::ClimbUp => "Ride the Climb to the top",
            Who::ClimbDown => "Ride the Climb down to the quay",
            Who::Dockmaster => "Talk to the dockmaster",
            Who::Vale => "Talk to Lt. Vale",
            Who::Cart => "Search the broken cart",
            Who::Merchant => "Talk to Marlow",
            Who::Sailor => "Talk to Old Tam",
            Who::Fisher => "Talk to Edda",
            Who::Marine => "Talk to the marine",
        };
        s.into()
    }
}

pub struct Story {
    script: &'static Dialogue,
    pub flags: BTreeSet<String>,
    pub journal: Journal,
    pub coins: u32,
    talk: Option<Talk<'static>>,
    pub with: Option<Who>,
    /// What's on screen in a talk: who's speaking, their line, and the answers to pick from.
    pub line: (String, String),
    pub choices: Vec<String>,
    /// News to show for a while, and how long it's been up (seconds).
    pub news: Option<(String, f32)>,
    /// The quest the compass points to, if one's been picked.
    pub tracked: Option<String>,
    pub class: Option<Class>,
    /// What's been gathered and not yet built with: timber, canvas, iron.
    pub stock: [u32; 3],
    pub creel: crate::fish::Creel,
}

impl Story {
    pub fn new() -> Story {
        // (kept for as long as the game runs, so a talk in progress can point into it)
        let script: &'static Dialogue = Box::leak(Box::new(Dialogue::parse(include_str!("../data/talk.txt")).expect("data/talk.txt is written right")));
        let mut journal = Journal::default();
        let manifest = Quest::new("manifest", "The Sealed Manifest").in_order().objective("Take the manifest to Lt. Vale at the fort", "receipt", 1).objective("Bring Vale's receipt to the dockmaster", "paid", 1).reward("coins", 25);
        let cart = Quest::new("cart", "The Missing Cart").in_order().after("manifest").objective("Search Red Pass for the missing cart", "seal", 1).objective("Return the cargo seal to the dockmaster", "done", 1).reward("coins", 40);
        journal.add(manifest).expect("two quests, two names");
        journal.add(cart).expect("two quests, two names");
        let more = [
            Quest::new("ship", "A Ship of Your Own").objective("Ask Fenn on Greenmantle for good oak", "timber", 1).objective("Ask Hettie on Millers' Down for sailcloth", "cloth", 1).objective("Ask Mother Keel on Sawtooth for an anchor", "anchor", 1).objective("Design your ship with Bess Oakum at Port Halcyon", "built", 1).objective("Go aboard your ship", "aboard", 1),
            Quest::new("bread", "Bread for Pearls").in_order().objective("Take the loaves to Shale at the Lantern Ring", "pearls", 1).objective("Take the pearls back to Old Barley", "bread_done", 1).reward("coins", 60),
            Quest::new("wren", "A Lantern for the Wren").in_order().objective("Search the wrecks on Sawtooth for the Wren", "wren_found", 1).objective("Tell Ila what you found", "wren_home", 1).reward("coins", 70),
            Quest::new("king", "The Drowned King").in_order().objective("Read the carved stones on Greenmantle", "stone", 3).objective("Tell Marrable what they say", "king_done", 1).reward("coins", 80),
            Quest::new("axle", "The Sawn Axle").in_order().after("cart").objective("Ask Barnaby Tack on Sawtooth about the saw", "saw", 1).objective("Find the man in the good boots at High Concord", "boots", 1).objective("Tell the dockmaster", "axle_done", 1),
            Quest::new("bottles", "Letters from Captain Marrow").in_order().objective("Find Captain Marrow's letters, one on every isle", "bottle", BOTTLES).objective("Dig on the black beach of Cinder Isle", "chest", 1).reward("coins", 200),
            // the South Sea's
            Quest::new("south", "An Audience with the King").in_order().objective("Ride the conveyor up to Crown Peak", "crown_up", 1).objective("Speak to King Aeron in the castle", "audience", 1).reward("coins", 25),
            Quest::new("gear", "The Silent Conveyor").in_order().objective("Ask Bran Cinderwing on Forge Peak for a gear", "gear_got", 1).objective("Take the gear to Mira Flint on Harbor Bluff", "gear_done", 1).reward("coins", 60),
            Quest::new("caves", "What the Tide Hides").in_order().objective("Search the sea caves at the mountains' feet", "cave", 4).objective("Tell Sable on Lantern Bluff what's in them", "caves_done", 1).reward("coins", 80),
            Quest::new("kite", "The Kite That Reaches").objective("Ask Granny Floss on Thistledown for the longest down", "down", 1).objective("Ask Adit Marl on Copperstep for wire that won't snap", "wire", 1).objective("Ask Keeper Corvin on Thunderhead for a jar of lightning", "jar", 1).objective("Take it all to Odile Vane on Kitewind", "kite_done", 1).reward("coins", 150),
            Quest::new("feast", "A Feast That Won't Stay Down").objective("Ask Queenie Comb on Waxwell for a jar of the dark honey", "honey", 1).objective("Ask Old Bung on Rustholt for a keg of cider", "cider", 1).objective("Ask Mother Steep on Canebrake for her best tea", "tea", 1).objective("Ask Kilner Bo on Glasshaven for a bowl big enough", "bowl", 1).objective("Take it all up to Cook Updrift on Loftmoor", "feast_done", 1).reward("coins", 200),
            Quest::new("eye", "The Bird's Other Eye").in_order().objective("Ask after a big glass eye at Magpie Cross", "eye_got", 1).objective("Take it back to Elder Mossback on Stillwing", "eye_done", 1).reward("coins", 120),
            Quest::new("drift", "The Temple That Drifts").in_order().objective("Find the temple in the clouds, and be on the sea when it goes up", "aloft", 1).objective("Speak to Abbess Cirra", "feather", 1).reward("coins", 100),
            // the West Sea's
            Quest::new("spring", "Two Villages, One Spring").in_order().objective("Ask the half-giants of Ashen Heights about the dry channels", "waves", 1).objective("Get the brass wheel back from the raiders in the canyon", "wheel", 1).objective("Fit the wheel at the oasis", "channels", 1).objective("Tell Samira the water's running", "spring_done", 1).reward("coins", 90),
            Quest::new("band", "The Champion's Nerves").in_order().objective("Talk to Runa Ironhand, by the ring at the Roar", "band_lost", 1).objective("Ask Granddad Fifty, in the top row of the stadium", "band_found", 1).objective("Take Runa her wristband", "band_done", 1).reward("coins", 80),
            Quest::new("seals", "The Four Seals").objective("Ask after a king's seal at Old Paw", "seal_paw", 1).objective("Ask after one at Potsherd", "seal_pots", 1).objective("Ask after one at Dategrove", "seal_grove", 1).objective("Ask after one on the isle that walks", "seal_needles", 1).objective("Bring all four to the Warden of Kings at Kingsrow", "seals_done", 1).reward("coins", 140),
            Quest::new("walks", "The Isle That Walks").in_order().objective("Heave to near Old Boro, and let him pick you up", "boro_up", 1).objective("Speak to Old Tusk, on his head", "boro_done", 1).reward("coins", 100),
            Quest::new("pinch", "A Pinch of Red Gold").in_order().objective("Get a pouch of red-gold spice from Grand Oona, on top of High Mesa", "pouch", 1).objective("Take it to Saffron at Bluedome", "pinch_done", 1).reward("coins", 70),
            Quest::new("sun", "The Slow Sun").objective("Ask the Glasskeeper on Nightsand for a lens", "sun_lens", 1).objective("Ask Forewoman Brack on Gildvein for gold leaf", "sun_gold", 1).objective("Ask Madam Crimson on Manyhue for a cord that won't stretch", "sun_cord", 1).objective("Take it all to the Timekeeper on Noonstone", "sun_done", 1).reward("coins", 150),
            Quest::new("cup", "The Salt Cup").objective("Ask Mother Needle on Spikebloom for axle grease", "cup_grease", 1).objective("Ask Warden Sefa on Halfburied for a wheel that won't sink", "cup_wheel", 1).objective("Take them to Captain Saltlash on Whitepan", "cup_done", 1).reward("coins", 110),
            Quest::new("echo", "An Answer from the Gap").in_order().objective("Ask Old Answer in Echo Gap what the city said", "echo_heard", 1).objective("Tell Warden Sefa on Halfburied", "echo_done", 1).reward("coins", 70),
            Quest::new("crossing", "The Only Way Through").in_order().objective("Sail up to the Wild Water, and into the ship that answers", "mer_up", 1).objective("Let the Meridian take you to another sea", "mer_done", 1).reward("coins", 100),
            // the North Sea's
            Quest::new("lights", "Three Lights").objective("Light the beacon at Ember Bay", "light_ember", 1).objective("Light the beacon at Rimehook", "light_rime", 1).objective("Light the beacon at the foot of Bear Hollow", "light_hollow", 1).objective("Tell the Lamp Keeper they're lit", "lights_done", 1).reward("coins", 90),
            Quest::new("calf", "Six Hundred and Thirteen").in_order().objective("Look for a small mammoth where there are a lot of lamps", "calf_found", 1).objective("Tell Mother Shag on Tuskreach", "calf_done", 1).reward("coins", 70),
            Quest::new("wick", "The Long Night").in_order().objective("Ask the Trimmer on Tallow for a stub of candle", "wick_got", 1).objective("Take it to Doctor Vesper on Northlight", "wick_done", 1).reward("coins", 80),
            Quest::new("rune", "What the Stone Says").in_order().objective("Ask Skald Ottar at Hearthhold what the marks mean", "rune_read", 1).objective("Tell Grandmother Lintel on Ringstones", "rune_done", 1).reward("coins", 70),
            Quest::new("decree", "The King's Water Order").in_order().objective("Copy the king's order from the board by his gate", "order_read", 1).objective("Take the copy to Lieutenant Cassel", "decree_done", 1).reward("coins", 50),
            // (a shipwright's from the start)
            Quest::new("bench", "The Shipwright's Own").objective("Gather timber", "got_timber", NEEDS[0][0]).objective("Gather canvas", "got_canvas", NEEDS[0][1]).objective("Gather iron", "got_iron", NEEDS[0][2]).objective("Build a ship at the bench by the pier", "built", 1).reward("coins", 20),
        ];
        for q in more {
            journal.add(q).expect("every quest has its own name");
        }
        journal.refresh();
        Story { tracked: None, class: None, stock: [0; 3], creel: Default::default(), script, flags: BTreeSet::new(), journal, coins: 0, talk: None, with: None, line: Default::default(), choices: Vec::new(), news: None }
    }

    pub fn has(&self, f: &str) -> bool {
        self.flags.contains(f)
    }

    /// How many of Captain Marrow's letters have been found.
    pub fn bottles(&self) -> u32 {
        self.flags.iter().filter(|f| f.starts_with("bottle")).count() as u32
    }

    pub fn talking(&self) -> bool {
        self.talk.is_some()
    }

    fn part(&self, who: Who) -> &'static str {
        match who {
            Who::Dockmaster if self.has("axle_done") || self.has("hushed") => "dock_after",
            Who::Dockmaster if self.has("boots") => "dock_truth",
            Who::Dockmaster if self.has("axle") => "dock_axle_wait",
            Who::Dockmaster if self.has("done") => "dock_axle",
            Who::Dockmaster if self.has("seal") => "dock_seal",
            Who::Dockmaster if self.has("cart") => "dock_wait_cart",
            Who::Dockmaster if self.has("paid") => "dock_cart",
            Who::Dockmaster if self.has("receipt") => "dock_receipt",
            Who::Dockmaster if self.has("manifest") => "dock_wait_vale",
            Who::Dockmaster => "dock_new",
            Who::Vale if self.has("done") => "vale_after",
            Who::Vale if self.has("receipt") => "vale_wait",
            Who::Vale if self.has("manifest") => "vale_manifest",
            Who::Vale => "vale_new",
            Who::Cart if self.has("seal") => "cart_done",
            Who::Cart if self.has("cart") => "cart_search",
            Who::Cart => "cart_early",
            Who::Merchant => "merchant",
            Who::Sailor => "sailor",
            Who::Fisher => "fisher",
            Who::Marine => "marine",
            Who::Local(n) => self.local(LOCALS[n as usize].part),
            Who::Thing(n) => if THINGS[n as usize].wanted(self) { THINGS[n as usize].part } else { THINGS[n as usize].model },
            Who::Bench => "bench_no",
            Who::Ferry | Who::Belt(..) | Who::Boro(_) | Who::Tech(_) | Who::Shuttle | Who::ClimbUp | Who::ClimbDown | Who::Pile(_) | Who::Wheel | Who::Charts => "end",
        }
    }

    /// What somebody on one of the isles has to say just now.
    fn local(&self, part: &'static str) -> &'static str {
        let (has, not) = (|f: &str| self.has(f), |f: &str| !self.has(f));
        match part {
            "bess" if has("built") => "bess_done",
            "bess" if has("timber") && has("cloth") && has("anchor") => "bess_ready",
            "bess" if has("ship") => "bess_wait",
            "fenn" if has("ship") && not("timber") => "fenn_ship",
            "hettie" if has("ship") && not("cloth") => "hettie_ship",
            "keel" if has("ship") && not("anchor") => "keel_ship",
            "barley" if not("bread") => "barley_bread",
            "barley" if not("pearls") => "barley_wait",
            "barley" if not("bread_done") => "barley_pearls",
            "shale" if has("bread") && not("pearls") => "shale_bread",
            "ila" if has("wren_home") => "ila_after",
            "ila" if has("wren_found") => "ila_found",
            "ila" if has("wren") => "ila_wait",
            "marrable" if has("king_done") => "marrable_after",
            "marrable" if has("stone1") && has("stone2") && has("stone3") => "marrable_done",
            "marrable" if has("king") => "marrable_wait",
            "abbess" if not("feather") => "abbess_new",
            "updrift" if not("feast") => "updrift_feast",
            "updrift" if has("feast_done") => "updrift_after",
            "updrift" if has("honey") && has("cider") && has("tea") && has("bowl") => "updrift_done",
            "updrift" => "updrift_wait",
            "queenie" if has("feast") && not("honey") => "queenie_honey",
            "bung" if has("feast") && not("cider") => "bung_cider",
            "steep" if has("feast") && not("tea") => "steep_tea",
            "kilner" if has("feast") && not("bowl") => "kilner_bowl",
            "mossback" if not("eye") => "mossback_eye",
            "mossback" if has("eye_done") => "mossback_after",
            "mossback" if has("eye_got") => "mossback_done",
            "mossback" => "mossback_wait",
            "finders" if has("eye") && not("eye_got") => "finders_eye",
            "mistral" if not("drift") => "mistral_new",
            "odile" if not("kite") => "odile_kite",
            "odile" if has("kite_done") => "odile_after",
            "odile" if has("down") && has("wire") && has("jar") => "odile_done",
            "odile" => "odile_wait",
            "floss" if has("kite") && not("down") => "floss_down",
            "adit" if has("kite") && not("wire") => "adit_wire",
            "corvin" if has("kite") && not("jar") => "corvin_jar",
            "zephyr" if not("south") => "zephyr_new",
            "zephyr" if not("crown_up") => "zephyr_wait",
            "aeron" if not("audience") => "aeron_new",
            "aeron" if not("gear") => "aeron_gear",
            "aeron" if not("gear_done") => "aeron_wait",
            "bran" if has("gear") && not("gear_got") => "bran_gear",
            "mira" if has("gear_got") && not("gear_done") => "mira_gear",
            "mira" if has("gear_done") => "mira_after",
            "sable" if not("caves") => "sable_caves",
            "sable" if has("caves_done") => "sable_after",
            "sable" if (1..=4).all(|n| self.has(&format!("cave{n}"))) => "sable_done",
            "sable" => "sable_wait",
            "bellow" if not("band") => "bellow_new",
            "bellow" if has("band_done") => "bellow_after",
            "runa" if has("band_done") => "runa_after",
            "runa" if has("band_found") => "runa_done",
            "runa" if has("band") && not("band_lost") => "runa_lost",
            "fifty" if has("band_lost") && not("band_found") => "fifty_band",
            "kingwarden" if not("seals") => "kingwarden_new",
            "kingwarden" if has("seals_done") => "kingwarden_after",
            "kingwarden" if has("seal_paw") && has("seal_pots") && has("seal_grove") && has("seal_needles") => "kingwarden_done",
            "ines" if has("seals") && not("seal_paw") => "ines_seal",
            "kiln" if has("seals") && not("seal_pots") => "kiln_seal",
            "yusra" if has("seals") && not("seal_grove") => "yusra_seal",
            "wick" if has("seals") && not("seal_needles") => "wick_seal",
            "lampkeeper" if not("lights") => "lamp_new",
            "lampkeeper" if not("lights_done") && has("light_ember") && has("light_rime") && has("light_hollow") => "lamp_done",
            "lampkeeper" if not("lights_done") => "lamp_wait",
            "shag" if not("calf") => "shag_new",
            "shag" if has("calf_found") && not("calf_done") => "shag_done",
            "moth" if has("calf") && not("calf_found") => "moth_calf",
            "vesper" if not("wick") => "vesper_new",
            "vesper" if has("wick_got") && not("wick_done") => "vesper_done",
            "trimmer" if has("wick") && not("wick_got") => "trimmer_wick",
            "lintel" if not("rune") => "lintel_new",
            "lintel" if has("rune_read") && not("rune_done") => "lintel_done",
            "ottar" if has("rune") && not("rune_read") => "ottar_rune",
            "mahout" if not("boro_done") => "mahout_new",
            "saffronlady" if not("pinch") => "saffron_new",
            "saffronlady" if has("pinch_done") => "saffron_after",
            "saffronlady" if has("pouch") => "saffron_done",
            "oona" if has("pinch") && not("pouch") => "oona_pouch",
            "timekeeper" if not("sun") => "timekeeper_new",
            "timekeeper" if has("sun_done") => "timekeeper_after",
            "timekeeper" if has("sun_lens") && has("sun_gold") && has("sun_cord") => "timekeeper_done",
            "glasskeeper" if has("sun") && not("sun_lens") => "glasskeeper_lens",
            "brack" if has("sun") && not("sun_gold") => "brack_gold",
            "crimson" if has("sun") && not("sun_cord") => "crimson_cord",
            "saltlash" if not("cup") => "saltlash_new",
            "saltlash" if has("cup_done") => "saltlash_after",
            "saltlash" if has("cup_grease") && has("cup_wheel") => "saltlash_done",
            "needle" if has("cup") && not("cup_grease") => "needle_grease",
            "sefa" if has("cup") && not("cup_wheel") => "sefa_wheel",
            "sefa" if not("echo") => "sefa_new",
            "sefa" if has("echo_done") => "sefa_after",
            "sefa" if has("echo_heard") => "sefa_done",
            "answer" if has("echo") && not("echo_heard") => "answer_echo",
            "samira" if not("spring") => "samira_new",
            "samira" if has("spring_done") => "samira_after",
            "samira" if has("channels") => "samira_done",
            "samira" => "samira_wait",
            "bulan" if has("channels") => "bulan_after",
            "bulan" if has("spring") && not("waves") => "bulan_waves",
            "tarsa" if has("channels") => "tarsa_after",
            "tarsa" if has("waves") && not("wheel") => "tarsa_wheel",
            "cassel" if not("decree") => "cassel_new",
            "cassel" if has("decree_done") => "cassel_after",
            "cassel" if has("order_read") => "cassel_done",
            "cassel" => "cassel_wait",
            "ozmar" if has("channels") => "ozmar_after",
            "dargan" if has("channels") => "dargan_after",
            "tack" if has("axle") && not("saw") => "tack_saw",
            "reyes" if has("saw") && not("boots") && not("hushed") => "reyes_lisle",
            _ => part,
        }
    }

    pub fn start(&mut self, who: Who) {
        self.talk = Some(Talk::start(self.script, Some(self.part(who))));
        self.with = Some(who);
        self.go_on();
    }

    /// The next line (when there's nothing to choose).
    pub fn next(&mut self) {
        if self.choices.is_empty() {
            self.go_on();
        }
    }

    pub fn choose(&mut self, n: usize) {
        let Some(t) = &mut self.talk else { return };
        if n < self.choices.len() && t.choose(n, &self.flags).is_ok() {
            self.choices.clear();
            self.go_on();
        }
    }

    fn go_on(&mut self) {
        let Some(t) = &mut self.talk else { return };
        let before = self.flags.clone();
        match t.next(&mut self.flags) {
            Say::Line { who, text } => {
                self.line = (who, text);
            }
            // (the line they answer stays up over them)
            Say::Choose(c) => self.choices = c,
            Say::End => {
                self.talk = None;
                self.with = None;
                self.choices.clear();
            }
        }
        let new: Vec<String> = self.flags.difference(&before).cloned().collect();
        for f in new {
            self.learned(&f);
        }
    }

    /// Something's happened that a quest may be waiting for, outside a talk.
    pub fn note(&mut self, flag: &str) {
        if self.flags.insert(flag.into()) {
            self.learned(flag);
        }
    }

    fn learned(&mut self, flag: &str) {
        let starts = if flag.starts_with("bottle") { "bottles" } else { flag };
        if self.journal.start(starts).is_ok() {
            let name = self.journal.get(starts).map(|q| q.name.clone()).unwrap_or_default();
            self.news = Some((format!("Quest started: {name}"), 0.0));
        }
        // (letters and stones are all alike to their quests)
        let what = if flag.starts_with("bottle") { "bottle" } else if flag.starts_with("stone") { "stone" } else if flag.starts_with("cave") && flag.len() == 5 && flag != "caves" { "cave" } else { flag };
        if what == "cave" {
            // (looked into before anybody's asked: it still counts)
            self.coins += if flag == "cave1" { 18 } else { 5 };
        }
        if flag == "caves" {
            let before = (1..=4).filter(|n| self.has(&format!("cave{n}"))).count() as u32;
            if before > 0 { self.journal.happened("cave", before); }
        }
        if what == "bottle" {
            self.coins += 10;
        }
        if flag == "axle_done" {
            self.coins += 60;
        }
        let mut notes = self.journal.happened(what, 1);
        if flag == "built" {
            // (a shipwright who's gone to Bess for her hull needn't gather for one)
            for (f, n) in ["got_timber", "got_canvas", "got_iron"].into_iter().zip(NEEDS[0]) {
                notes.extend(self.journal.happened(f, n));
            }
        }
        if flag == "hushed" {
            // the Commodore's silver ends it there
            self.coins += 120;
            for f in ["boots", "axle_done"] {
                notes.extend(self.journal.happened(f, 1));
            }
        }
        for n in notes {
            match n {
                Note::Completed { quest, rewards } => {
                    let mut coins: u32 = rewards.iter().filter(|r| r.0 == "coins").map(|r| r.1).sum();
                    self.coins += coins;
                    if quest == "axle" {
                        coins = if flag == "hushed" { 120 } else { 60 };
                    }
                    let name = self.journal.get(&quest).map(|q| q.name.clone()).unwrap_or_default();
                    self.news = Some((if coins > 0 { format!("Quest complete: {name}   +{coins} coins") } else { format!("Quest complete: {name}") }, 0.0));
                    if self.tracked.as_deref() == Some(quest.as_str()) {
                        self.tracked = None;
                    }
                }
                Note::Progress { done, needed, .. } if self.news.as_ref().is_none_or(|n| n.1 > 0.5) => self.news = Some((if needed > 1 { format!("{done} of {needed}") } else { "Quest updated".into() }, 0.0)),
                _ => {}
            }
        }
    }

    /// Takes up a trade.
    pub fn become_a(&mut self, c: Class) {
        self.class = Some(c);
        if c == Class::Shipwright && !self.has("built") {
            self.note("bench");
        }
        self.news = Some((format!("Fair winds, {}", c.name()), 0.0));
    }

    /// Whether there's something there for this captain to gather.
    pub fn pile_there(&self, n: usize) -> bool {
        self.class == Some(Class::Shipwright) && !self.has(&format!("pile{n}"))
    }

    /// Gathers what's there.
    pub fn gather(&mut self, n: usize) {
        if !self.pile_there(n) {
            return;
        }
        let what = PILES[n].0;
        self.flags.insert(format!("pile{n}"));
        self.stock[what] += 1;
        self.journal.happened(["got_timber", "got_canvas", "got_iron"][what], 1);
        self.news = Some((format!("{} {}", self.stock[what], crate::bench::STUFF[what]), 0.0));
    }

    /// The quests being done, in the order they're listed.
    pub fn active(&self) -> Vec<&Quest> {
        self.journal.quests.iter().filter(|q| q.state == State::Active).collect()
    }

    /// The first thing of a kind that's still lying about.
    fn pile(&self, what: usize) -> Option<Who> {
        PILES.iter().enumerate().position(|(n, p)| p.0 == what && self.pile_there(n)).map(|n| Who::Pile(n as u16))
    }

    /// Who to go to (or what to find) for the next thing in a quest.
    fn target(&self, event: &str) -> Option<Who> {
        let local = |part: &str| LOCALS.iter().position(|l| l.part == part).map(|n| Who::Local(n as u16));
        let thing = |model: &str| THINGS.iter().position(|t| t.model == model && t.wanted(self)).map(|n| Who::Thing(n as u8));
        match event {
            "receipt" => Some(Who::Vale),
            "seal" => Some(Who::Cart),
            "paid" | "done" | "axle_done" => Some(Who::Dockmaster),
            "timber" => local("fenn"),
            "cloth" => local("hettie"),
            "anchor" => local("keel"),
            "built" if self.class == Some(Class::Shipwright) => Some(Who::Bench),
            "built" => local("bess"),
            "got_timber" => self.pile(0),
            "got_canvas" => self.pile(1),
            "got_iron" => self.pile(2),
            "aboard" => Some(Who::Wheel),
            "pearls" => local("shale"),
            "bread_done" => local("barley"),
            "wren_found" => thing("plate"),
            "wren_home" => local("ila"),
            "stone" => thing("stone"),
            "king_done" => local("marrable"),
            "saw" => local("tack"),
            "boots" => local("reyes"),
            "chest" => thing("chest"),
            "feather" => local("abbess"),
            "honey" => local("queenie"),
            "cider" => local("bung"),
            "tea" => local("steep"),
            "bowl" => local("kilner"),
            "feast_done" => local("updrift"),
            "eye_got" => local("finders"),
            "eye_done" => local("mossback"),
            "down" => local("floss"),
            "wire" => local("adit"),
            "jar" => local("corvin"),
            "kite_done" => local("odile"),
            "crown_up" => Some(Who::Belt(crate::sky::CROWN as u8, true)),
            "audience" => local("aeron"),
            "gear_got" => local("bran"),
            "gear_done" => local("mira"),
            "caves_done" => local("sable"),
            "band_lost" => local("runa"),
            "band_found" => local("fifty"),
            "band_done" => local("runa"),
            "seal_paw" => local("ines"),
            "seal_pots" => local("kiln"),
            "seal_grove" => local("yusra"),
            "seal_needles" => local("wick"),
            "seals_done" => local("kingwarden"),
            "boro_done" => local("mahout"),
            "light_ember" | "light_rime" | "light_hollow" => THINGS.iter().position(|t| t.flag == event).map(|n| Who::Thing(n as u8)),
            "mer_done" => local("voss"),
            "lights_done" => local("lampkeeper"),
            "calf_found" => local("moth"),
            "calf_done" => local("shag"),
            "wick_got" => local("trimmer"),
            "wick_done" => local("vesper"),
            "rune_read" => local("ottar"),
            "rune_done" => local("lintel"),
            "pouch" => local("oona"),
            "pinch_done" => local("saffronlady"),
            "sun_lens" => local("glasskeeper"),
            "sun_gold" => local("brack"),
            "sun_cord" => local("crimson"),
            "sun_done" => local("timekeeper"),
            "cup_grease" => local("needle"),
            "cup_wheel" => local("sefa"),
            "cup_done" => local("saltlash"),
            "echo_heard" => local("answer"),
            "echo_done" => local("sefa"),
            "waves" => local("bulan"),
            "wheel" => local("tarsa"),
            "channels" => thing("spindle"),
            "spring_done" => local("samira"),
            "order_read" => thing("order"),
            "decree_done" => local("cassel"),
            // (the letters are for finding)
            _ => None,
        }
    }

    /// The quest to show (its name and what to do next), and who to go to.
    pub fn goal(&self) -> (String, String, Option<Who>) {
        let active = self.active();
        let picked = self.tracked.as_ref().and_then(|t| active.iter().find(|q| q.id == *t)).or(active.first());
        if let Some(q) = picked {
            let next = q.objectives.iter().find(|o| o.done < o.needed);
            let text = next.map(|o| if o.needed > 1 { format!("{} ({} of {})", o.text, o.done, o.needed) } else { o.text.clone() }).unwrap_or_default();
            return (q.name.clone(), text, next.and_then(|o| self.target(&o.event)));
        }
        if self.has("sky_start") {
            // (begun in the South Sea)
            if !self.has("south") { return ("Sky Peak Island".into(), "Talk to Zephyr on the dock".into(), LOCALS.iter().position(|l| l.part == "zephyr").map(|n| Who::Local(n as u16))) }
            if self.has("audience") && !self.has("gear") { return ("Sky Peak Island".into(), "Ask King Aeron if there's anything you can do".into(), LOCALS.iter().position(|l| l.part == "aeron").map(|n| Who::Local(n as u16))) }
            return ("Sky Peak Island".into(), if self.has("caves") { "Explore the eight peaks" } else { "See who needs a hand on Lantern Bluff" }.into(), None);
        }
        if self.has("frost_start") {
            // (begun in the North Sea)
            let local = |part: &str| LOCALS.iter().position(|l| l.part == part).map(|n| Who::Local(n as u16));
            if !self.has("lights") { return ("Frostbite Island".into(), "Talk to the Lamp Keeper at the head of the dock".into(), local("lampkeeper")) }
            return ("Frostbite Island".into(), if self.has("met_rokar") { "Explore the North Sea" } else { "Climb Bear Hollow to the lodge" }.into(), None);
        }
        if self.has("doom_start") {
            // (begun in the West Sea)
            let local = |part: &str| LOCALS.iter().position(|l| l.part == part).map(|n| Who::Local(n as u16));
            if !self.has("spring") { return ("Doom Island".into(), "Talk to Samira at the head of the pier".into(), local("samira")) }
            if !self.has("decree") { return ("Doom Island".into(), "See what the Marines make of the king".into(), local("cassel")) }
            return ("Doom Island".into(), "Explore the desert kingdom".into(), None);
        }
        if self.has("done") {
            return ("Driftwood Isle".into(), if self.has("ship") { "Explore the East Sea" } else { "Ask at Port Halcyon about a ship of your own" }.into(), None);
        }
        let what = if self.has("paid") { "Ask the dockmaster about his missing cart" } else { "Find work with the dockmaster" };
        ("Driftwood Isle".into(), what.into(), Some(Who::Dockmaster))
    }
}
