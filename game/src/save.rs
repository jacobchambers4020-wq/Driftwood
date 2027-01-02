//! The game kept between sittings: a small text file in the player's own folder, written whenever something's changed. Only the
//! played game keeps one (pictures, films and tests don't).

use crate::play::Play;
use crate::ship::{Design, Lies, Ship};
use crate::story::Class;
use hearth_kits::quests::State;
use hearth_world::{Time, World};
use std::path::PathBuf;

/// Where it's kept, what was last written, and how long ago it was looked at.
pub struct Kept {
    path: PathBuf,
    last: String,
    since: f32,
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))?;
    Some(base.join("driftwood/save.txt"))
}

pub fn write(w: &World) -> String {
    let (Some(p), Some(s)) = (w.resource::<Play>(), w.resource::<Ship>()) else { return String::new() };
    let mut out = format!("driftwood 1\nisle {}\ncoins {}\nship {} {}\nhulls {}\n", p.isle, p.story.coins, s.owned as u8, s.design.write(), s.hulls.map(|h| (h as u8).to_string()).join(" "));
    if let Some(c) = p.story.class {
        out += &format!("class {}\n", c.name());
    }
    out += &format!("stock {}\n", p.story.stock.map(|n| n.to_string()).join(" "));
    if let Some(r) = w.resource::<crate::roam::Roams>() {
        // (to the nearest hundred metres while it swims, so there isn't something new to write down every moment)
        out += &format!("turtle {:.1} {}", if r.still { r.s } else { (r.s / 100.0).round() * 100.0 }, r.way);
        if let Some(q) = r.seen { out += &format!(" {:.1} {:.1}", q.x, q.y) }
        out += "\n";
    }
    if let Some(m) = w.resource::<crate::meridian::Meridian>() {
        out += &format!("meridian {} {} {} {}", m.stop, m.up as u8, m.stowed as u8, m.inside as u8);
        if let Some(q) = m.seen { out += &format!(" {:.0} {:.0}", q.x, q.y) }
        out += "\n";
    }
    if let Some(b) = w.resource::<crate::colossus::Boro>() {
        out += &format!("boro {:.0} {}", (b.s / 100.0).round() * 100.0, b.up as u8);
        if let Some(q) = b.seen { out += &format!(" {:.0} {:.0}", (q.x / 100.0).round() * 100.0, (q.y / 100.0).round() * 100.0) }
        out += "\n";
    }
    if let Some(d) = w.resource::<crate::drift::Drift>() {
        // (up there: that's where they'll wake)
        let up = d.still && w.get::<hearth_world::Transform>(p.captain).is_some_and(|t| t.translation.z > crate::drift::HIGH - 1.0 && t.translation.truncate().distance(d.at) < 120.0);
        out += &format!("drift {:.1} {}", if d.still { d.s } else { (d.s / 100.0).round() * 100.0 }, up as u8);
        if let Some(q) = d.seen { out += &format!(" {:.0} {:.0}", q.x, q.y) }
        out += "\n";
    }
    if s.table {
        out += &format!("table {}\n", s.course.map_or(-1, |n| n as i32));
    }
    if let Some(t) = w.resource::<crate::temples::Temples>() {
        out += &format!("temples {}\n", t.seed);
    }
    if s.hurt > 0.0 {
        out += &format!("hurt {:.2}\n", s.hurt);
    }
    if p.story.creel != Default::default() {
        out += &p.story.creel.write();
    }
    // (how the sea's laid out: a place at sea from before the isles were spread out means nothing now)
    out += "sea 2\n";
    // where she's been left, and whether the captain's aboard out there
    let aboard = s.helm.is_some() || matches!(s.lies, Lies::Sea { .. }) && w.get::<hearth_world::Transform>(p.captain).is_some_and(|t| s.aboard(t.translation));
    out += &match s.lies {
        Lies::Pier(n) => format!("lies pier {n}\n"),
        Lies::Sea { at, yaw } => format!("lies {} {:.1} {:.1} {:.3}\n", if aboard { "sailing" } else { "sea" }, at.x, at.y, yaw),
    };
    if let Some(t) = &p.story.tracked {
        out += &format!("track {t}\n");
    }
    for f in &p.story.flags {
        out += &format!("flag {f}\n");
    }
    for q in &p.story.journal.quests {
        let state = match q.state { State::Active => "active", State::Complete => "complete", State::Open => "open", _ => continue };
        out += &format!("quest {} {state} {}\n", q.id, q.objectives.iter().map(|o| o.done.to_string()).collect::<Vec<_>>().join(" "));
    }
    out
}

pub fn read(w: &mut World, text: &str) -> bool {
    if text.lines().next() != Some("driftwood 1") {
        return false;
    }
    let (Some(mut p), Some(mut s)) = (w.remove_resource::<Play>(), w.remove_resource::<Ship>()) else { return false };
    let mut isle = 0;
    let (mut lies, mut aboard) = (None, false);
    let mut turtle: Vec<f32> = Vec::new();
    let mut drift: Vec<f32> = Vec::new();
    let mut boro: Vec<f32> = Vec::new();
    let mut tech: Vec<f32> = Vec::new();
    let spread = text.lines().any(|l| l == "sea 2");
    for l in text.lines().skip(1) {
        let (what, rest) = l.split_once(' ').unwrap_or((l, ""));
        match what {
            "isle" => isle = rest.parse().ok().filter(|n| *n < p.docks.len()).unwrap_or(0),
            "coins" => p.story.coins = rest.parse().unwrap_or(0),
            "track" => p.story.tracked = Some(rest.into()),
            "flag" => { p.story.flags.insert(rest.into()); }
            "ship" => {
                let (own, d) = rest.split_once(' ').unwrap_or((rest, ""));
                (s.owned, s.design) = (own == "1", Design::read(d));
                s.trial = s.design;
            }
            "class" => p.story.class = Class::read(rest),
            "table" => (s.table, s.course) = (true, rest.parse().ok().filter(|n| *n < p.docks.len())),
            "turtle" => turtle = rest.split_whitespace().filter_map(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).collect(),
            "meridian" => tech = rest.split_whitespace().filter_map(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).collect(),
            "boro" => boro = rest.split_whitespace().filter_map(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).collect(),
            "drift" => drift = rest.split_whitespace().filter_map(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).collect(),
            "temples" => if let (Ok(n), Some(t)) = (rest.parse(), w.resource_mut::<crate::temples::Temples>()) { t.set(n) },
            "hurt" => s.hurt = rest.parse::<f32>().unwrap_or(0.0).clamp(0.0, 0.95),
            "stock" => rest.split_whitespace().zip(&mut p.story.stock).for_each(|(v, n)| *n = v.parse().unwrap_or(0)),
            "creel" => p.story.creel = crate::fish::Creel::read(rest),
            "lies" => {
                let words: Vec<&str> = rest.split_whitespace().collect();
                let n: Vec<f32> = words.iter().skip(1).filter_map(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).collect();
                lies = match (words.first(), n.as_slice()) {
                    (Some(&"pier"), &[k]) if (k as usize) < p.docks.len() => Some(Lies::Pier(k as usize)),
                    (Some(&("sea" | "sailing")), &[x, y, yaw]) => {
                        aboard = words[0] == "sailing";
                        Some(Lies::Sea { at: glam::Vec2::new(x, y), yaw })
                    }
                    _ => None,
                };
            }
            "hulls" => rest.split_whitespace().zip(&mut s.hulls).for_each(|(v, h)| *h = v == "1"),
            "quest" => {
                let mut words = rest.split_whitespace();
                let (id, state) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
                if let Some(q) = p.story.journal.quests.iter_mut().find(|q| q.id == id) {
                    q.state = match state { "active" => State::Active, "complete" => State::Complete, _ => State::Open };
                    q.objectives.iter_mut().zip(words).for_each(|(o, n)| o.done = n.parse().unwrap_or(0).min(o.needed));
                }
            }
            _ => {}
        }
    }
    if !spread {
        turtle.truncate(2);
        if matches!(lies, Some(Lies::Sea { .. })) { (lies, aboard) = (None, false) }
    }
    // (the turtle first, with whoever's on it)
    if turtle.len() >= 2 {
        w.insert_resource(p);
        w.insert_resource(s);
        crate::roam::put(w, turtle[0]);
        if let Some(r) = w.resource_mut::<crate::roam::Roams>() {
            (r.way, r.seen) = (if turtle[1] < 0.0 { -1.0 } else { 1.0 }, (turtle.len() >= 4).then(|| glam::Vec2::new(turtle[2], turtle[3])));
        }
        let (Some(a), Some(b)) = (w.remove_resource::<Play>(), w.remove_resource::<Ship>()) else { return false };
        (p, s) = (a, b);
    }
    let (dock, yaw) = p.docks[isle];
    p.go(w, dock, yaw);
    p.isle = isle;
    // (a game kept before she could be sailed: she's where the captain is)
    s.lies = lies.unwrap_or(Lies::Pier(isle));
    s.helm = None;
    let aboard = aboard && s.owned;
    w.insert_resource(s);
    if aboard {
        crate::sail::take(&mut p, w);
    }
    w.insert_resource(p);
    if tech.len() >= 4 {
        crate::meridian::put(w, tech[0] as usize);
        if let Some(m) = w.resource_mut::<crate::meridian::Meridian>() { (m.stowed, m.inside) = (tech[2] > 0.5, tech[3] > 0.5); m.seen = (tech.len() >= 6).then(|| glam::Vec2::new(tech[4], tech[5])) }
        if tech[1] > 0.5 {
            if let Some(mut p) = w.remove_resource::<Play>() {
                crate::meridian::land(w, &mut p);
                w.insert_resource(p);
            }
        }
    }
    if boro.len() >= 2 {
        crate::colossus::put(w, boro[0]);
        if let Some(b) = w.resource_mut::<crate::colossus::Boro>() { b.seen = (boro.len() >= 4).then(|| glam::Vec2::new(boro[2], boro[3])) }
        if boro[1] > 0.5 && !aboard {
            if let Some(mut p) = w.remove_resource::<Play>() {
                crate::colossus::land(w, &mut p);
                w.insert_resource(p);
            }
        }
    }
    if drift.len() >= 2 {
        crate::drift::put(w, drift[0]);
        if let Some(d) = w.resource_mut::<crate::drift::Drift>() { d.seen = (drift.len() >= 4).then(|| glam::Vec2::new(drift[2], drift[3])) }
        if drift[1] > 0.5 && !aboard {
            if let Some(mut p) = w.remove_resource::<Play>() {
                crate::drift::land(w, &mut p);
                w.insert_resource(p);
            }
        }
    }
    true
}

/// Carries on from the last sitting, and keeps this one.
pub fn begin(w: &mut World) {
    let Some(path) = path() else { return };
    if let Ok(text) = std::fs::read_to_string(&path) {
        if read(w, &text) {
            if let Some(p) = w.resource_mut::<Play>() {
                p.story.news = Some(("Welcome back, Captain".into(), 0.0));
            }
        } else {
            // (kept, not written over: it's from some other version)
            let _ = std::fs::rename(&path, path.with_extension("old"));
        }
    }
    // (a new game, or one from before there were trades)
    if let Some(p) = w.resource_mut::<Play>().filter(|p| p.story.class.is_none()) {
        p.choosing = Some(0);
    }
    let last = write(w);
    w.insert_resource(Kept { path, last, since: 0.0 });
}

pub fn system(w: &mut World) {
    let dt = w.resource::<Time>().map_or(0.0, |t| t.delta);
    let Some(k) = w.resource_mut::<Kept>() else { return };
    k.since += dt;
    if k.since > 2.0 {
        k.since = 0.0;
        now(w);
    }
}

/// Writes it down now, if anything's changed.
pub fn now(w: &mut World) {
    let text = write(w);
    let Some(k) = w.resource_mut::<Kept>() else { return };
    if text.is_empty() || text == k.last {
        return;
    }
    // (beside it first, so a power cut can't leave half a file)
    let half = k.path.with_extension("new");
    let done = k.path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&half, &text)).and_then(|_| std::fs::rename(&half, &k.path));
    match done {
        Ok(()) => k.last = text,
        Err(e) => eprintln!("the game couldn't be saved: {e}"),
    }
}

/// Starts all over: a fresh story, no ship.
pub fn start_over(w: &mut World, p: &mut Play) {
    p.story = crate::story::Story::new();
    p.choosing = Some(0);
    // (and the temples are somewhere else)
    if let Some(t) = w.resource_mut::<crate::temples::Temples>() {
        let other = t.seed.wrapping_mul(31).wrapping_add(7) % 90_001;
        t.set(other);
    }
    if let Some(s) = w.resource_mut::<Ship>() {
        (s.owned, s.design, s.trial, s.hulls, s.helm, s.lies) = (false, Design::FIRST, Design::FIRST, [true, false, false], None, Lies::Pier(crate::ship::YARD));
    }
    p.riding = None;
    let (dock, yaw) = p.docks[0];
    p.go(w, dock, yaw);
    p.isle = 0;
}

