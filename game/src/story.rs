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
}

impl Who {
    /// What the prompt says.
    pub fn prompt(self) -> &'static str {
        match self {
            Who::Dockmaster => "Talk to the dockmaster",
            Who::Vale => "Talk to Lt. Vale",
            Who::Cart => "Search the broken cart",
            Who::Merchant => "Talk to Marlow",
            Who::Sailor => "Talk to Old Tam",
            Who::Fisher => "Talk to Edda",
            Who::Marine => "Talk to the marine",
        }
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
