//! What there is to do on the island: who says what when, and the two quests, on Hearth's dialogue and quest kits.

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
    Local(u8),
    /// The bell for the ferry, at every pier.
    Ferry,
    /// The railway up the Great Wall: its foot, and its top.
    ClimbUp,
    ClimbDown,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folk {
    Humans,
    FishFolk,
    Both,
}

/// Who lives on each isle.
pub fn folk(isle: usize) -> Folk {
    match isle {
        // Driftwood, Greenmantle, Port Halcyon, Brinefield, Ribhaven
        0 | 4 | 6 | 12 | 13 => Folk::Both,
        // Lantern Ring, Sawtooth, Tanglefoot, Pearl Hollow
        3 | 8 | 9 | 10 => Folk::FishFolk,
        // Gullrest, Cinder Isle, High Concord, Millers' Down, Bellspire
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

pub static LOCALS: [Local; 47] = [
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
    Local { name: "Rook", part: "rook", isle: 8, at: [-10.0, 27.0], z: None, yaw: 2.4, like: Who::Sailor, kin: Kin::Shark },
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
            Who::Ferry => "Ring for the ferry",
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
        journal.refresh();
        Story { script, flags: BTreeSet::new(), journal, coins: 0, talk: None, with: None, line: Default::default(), choices: Vec::new(), news: None }
    }

    pub fn has(&self, f: &str) -> bool {
        self.flags.contains(f)
    }

    pub fn talking(&self) -> bool {
        self.talk.is_some()
    }

    fn part(&self, who: Who) -> &'static str {
        match who {
            Who::Dockmaster if self.has("done") => "dock_done",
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
            Who::Local(n) => LOCALS[n as usize].part,
            Who::Ferry | Who::ClimbUp | Who::ClimbDown => "end",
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

    fn learned(&mut self, flag: &str) {
        if let "manifest" | "cart" = flag {
            if self.journal.start(flag).is_ok() {
                let name = self.journal.get(flag).map(|q| q.name.clone()).unwrap_or_default();
                self.news = Some((format!("Quest started: {name}"), 0.0));
            }
        }
        for n in self.journal.happened(flag, 1) {
            match n {
                Note::Completed { quest, rewards } => {
                    let coins: u32 = rewards.iter().filter(|r| r.0 == "coins").map(|r| r.1).sum();
                    self.coins += coins;
                    let name = self.journal.get(&quest).map(|q| q.name.clone()).unwrap_or_default();
                    self.news = Some((format!("Quest complete: {name}   +{coins} coins"), 0.0));
                }
                Note::Progress { .. } if self.news.as_ref().is_none_or(|n| n.1 > 0.5) => self.news = Some(("Quest updated".into(), 0.0)),
                _ => {}
            }
        }
    }

    /// The quest to show (its name and what to do next), and who to go to.
    pub fn goal(&self) -> (String, String, Option<Who>) {
        let active = self.journal.quests.iter().find(|q| q.state == State::Active);
        if let Some(q) = active {
            let next = q.objectives.iter().find(|o| o.done < o.needed).map(|o| o.text.clone()).unwrap_or_default();
            let who = match (q.id.as_str(), self.has("receipt"), self.has("seal")) {
                ("manifest", false, _) => Who::Vale,
                ("cart", _, false) => Who::Cart,
                _ => Who::Dockmaster,
            };
            return (q.name.clone(), next, Some(who));
        }
        if self.has("done") {
            return ("Driftwood Isle".into(), "Explore the island".into(), None);
        }
        let what = if self.has("paid") { "Ask the dockmaster about his missing cart" } else { "Find work with the dockmaster" };
        ("Driftwood Isle".into(), what.into(), Some(Who::Dockmaster))
    }
}
