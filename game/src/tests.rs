//! The game played by itself, with the real keys, physics and camera (no graphics card needed).

use crate::land::Land;
use crate::place::DECK;
use crate::play::{heading, where_is, Play};
use crate::story::{Story, Who};
use glam::{Vec2, Vec3};
use hearth_game::{Control, Game, Orbit};
use hearth_world::Transform;
use winit::keyboard::KeyCode as K;

const DT: f32 = 1.0 / 60.0;

fn at(g: &Game) -> Vec3 {
    let p = g.world.resource::<Play>().unwrap();
    crate::colossus::captain(&g.world, p.captain)
}

fn put(g: &mut Game, to: Vec3) {
    crate::colossus::moved_to(&mut g.world, to);
}

fn look(g: &mut Game, d: Vec2) {
    let c = g.world.resource::<Play>().unwrap().camera;
    g.world.get_mut::<Orbit>(c).unwrap().yaw = heading(d).to_degrees();
}

fn key(g: &mut Game, k: K, on: bool) {
    g.input_mut().set(Control::Key(k), on);
}

fn wait(g: &mut Game, seconds: f32) {
    for _ in 0..(seconds / DT) as usize {
        g.tick(DT);
    }
}

fn tap(g: &mut Game, k: K) {
    key(g, k, true);
    g.tick(DT);
    key(g, k, false);
    g.tick(DT);
}

/// Holds W, steering with the camera, until it's within `near` of each point in turn.
fn walk(g: &mut Game, points: &[Vec2], near: f32) {
    for &p in points {
        let mut left = 60.0 * 60.0;
        while at(g).truncate().distance(p) > near {
            let d = p - at(g).truncate();
            look(g, d);
            key(g, K::KeyW, true);
            g.tick(DT);
            left -= 1.0;
            assert!(left > 0.0, "stuck at {:?} on the way to {p:?}", at(g));
        }
    }
    key(g, K::KeyW, false);
    wait(g, 0.4);
}

/// Talks to whoever's near, picking the first answer each time, until they're done.
fn talk(g: &mut Game, who: Who) {
    assert_eq!(g.world.resource::<Play>().unwrap().near, Some(who), "at {:?}", at(g));
    tap(g, K::KeyE);
    for _ in 0..30 {
        let s = &g.world.resource::<Play>().unwrap().story;
        if !s.talking() {
            return;
        }
        let k = if s.choices.is_empty() { K::KeyE } else { K::Digit1 };
        tap(g, k);
    }
    panic!("the talk with {who:?} never ends");
}

fn new() -> (Game, (f32, f32)) {
    let (mut g, _, places) = crate::game();
    wait(&mut g, 0.6);
    (g, places[0].pier)
}

#[test]
fn both_quests_can_be_played_from_the_pier_to_the_end() {
    let (mut g, _) = new();
    let spot = |g: &Game, who| where_is(g.world.resource::<Play>().unwrap(), who).truncate();
    let (dock, vale, cart) = (spot(&g, Who::Dockmaster), spot(&g, Who::Vale), spot(&g, Who::Cart));
    let v = Vec2::new;
    let split = [v(0.0, -122.0), v(0.0, -92.0), v(3.0, -58.0)];
    let west = [v(-30.0, -54.0), v(-62.0, -50.0), vale];
    let north = [v(14.0, -24.0), v(4.0, 10.0), v(-6.0, 38.0), v(0.0, 56.0), cart];
    let back = |way: &[Vec2]| { let mut b: Vec<Vec2> = way.iter().rev().skip(1).copied().collect(); b.extend(split.iter().rev()); b.push(dock); b };
    walk(&mut g, &[dock], 2.2);
    talk(&mut g, Who::Dockmaster);
    walk(&mut g, &[split.as_slice(), &west].concat(), 2.2);
    talk(&mut g, Who::Vale);
    walk(&mut g, &back(&west), 2.2);
    talk(&mut g, Who::Dockmaster);
    assert_eq!(g.world.resource::<Play>().unwrap().story.coins, 25);
    walk(&mut g, &[split.as_slice(), &north].concat(), 2.4);
    talk(&mut g, Who::Cart);
    walk(&mut g, &back(&north), 2.2);
    talk(&mut g, Who::Dockmaster);
    let s = &g.world.resource::<Play>().unwrap().story;
    assert_eq!(s.coins, 65);
    assert!(s.has("done") && s.goal().2.is_none());
}

#[test]
fn the_pier_holds_you_up_and_houses_stop_you() {
    let (mut g, pier) = new();
    assert!((at(&g).z - 0.9 - DECK).abs() < 0.12, "standing on the pier: {:?}", at(&g));
    walk(&mut g, &[Vec2::new(0.0, pier.1 + 3.0)], 1.0);
    assert!((at(&g).z - 0.9 - DECK).abs() < 0.12, "still on it at the far end: {:?}", at(&g));
    // straight at a house from the square: stopped at its front, never through it
    let house = Vec2::new(20.0, -84.0);
    put(&mut g, Land::new(0).on(Vec2::new(9.0, -88.5)) + Vec3::Z * 1.2);
    wait(&mut g, 0.5);
    let d = house - at(&g).truncate();
    look(&mut g, d);
    key(&mut g, K::KeyW, true);
    let mut nearest = f32::MAX;
    for _ in 0..300 {
        g.tick(DT);
        nearest = nearest.min(at(&g).truncate().distance(house + d.normalize() * 4.0));
    }
    assert!(nearest > 1.0, "walked into the middle of the house");
}

#[test]
fn jumping_leaves_the_ground_and_comes_back() {
    let (mut g, _) = new();
    let from = at(&g).z;
    key(&mut g, K::Space, true);
    let mut top = from;
    for _ in 0..90 {
        g.tick(DT);
        key(&mut g, K::Space, false);
        top = top.max(at(&g).z);
    }
    assert!(top > from + 0.8, "only {}", top - from);
    assert!((at(&g).z - from).abs() < 0.08);
}

#[test]
fn swimming_floats_tires_and_is_rescued_and_you_can_walk_out() {
    let (mut g, pier) = new();
    put(&mut g, Vec3::new(30.0, pier.1, 0.5));
    wait(&mut g, 4.0);
    let p = g.world.resource::<Play>().unwrap();
    assert!(p.swimming && (at(&g).z + 0.36).abs() < 0.15, "afloat: {:?}", at(&g));
    wait(&mut g, 24.0);
    assert!(at(&g).truncate().length() < Vec2::new(30.0, pier.1).length(), "brought back");
    assert!((at(&g).z - 0.9 - DECK).abs() < 0.15, "onto the pier: {:?}", at(&g));
    // swims ashore beside the pier and walks up the beach
    put(&mut g, Vec3::new(14.0, pier.0 - 34.0, 0.2));
    wait(&mut g, 1.0);
    assert!(g.world.resource::<Play>().unwrap().swimming);
    walk(&mut g, &[Vec2::new(12.0, -118.0)], 2.0);
    let p = g.world.resource::<Play>().unwrap();
    assert!(!p.swimming && at(&g).z > 1.5, "{:?}", at(&g));
}

#[test]
fn w_goes_away_from_the_camera_and_the_captain_turns_to_face_it() {
    let (mut g, _) = new();
    put(&mut g, Land::new(0).on(Vec2::new(0.0, -100.0)) + Vec3::Z);
    wait(&mut g, 0.5);
    let from = at(&g).truncate();
    look(&mut g, -Vec2::X);
    key(&mut g, K::KeyW, true);
    wait(&mut g, 1.0);
    let d = at(&g).truncate() - from;
    assert!(d.x < -3.0 && d.y.abs() < 0.5, "{d:?}");
    let p = g.world.resource::<Play>().unwrap();
    assert!((p.yaw - heading(-Vec2::X)).abs() < 0.1);
    let eye = g.world.get::<Transform>(p.camera).unwrap().translation;
    assert!(eye.x > at(&g).x + 2.0, "the camera's behind: {eye:?}");
}

#[test]
fn saying_no_leaves_the_job_open() {
    let mut s = Story::new();
    s.start(Who::Dockmaster);
    s.next();
    s.choose(2);
    assert!(!s.talking() && !s.has("manifest"));
    s.start(Who::Vale);
    assert!(s.line.1.contains("Move along"));
}

/// Rings for the ferry where the captain stands, and picks an isle.
fn ferry(g: &mut Game, to: usize) {
    // (no ferry finds the turtle: they're simply put there)
    if to == crate::roam::TURTLE || crate::isles::sea_of(crate::isles::ISLES[to].at()) != crate::isles::sea_of(crate::isles::ISLES[g.world.resource::<Play>().unwrap().isle].at()) {
        let mut p = g.world.remove_resource::<Play>().unwrap();
        let (dock, yaw) = p.docks[to];
        p.go(&mut g.world, dock, yaw);
        p.isle = to;
        g.world.insert_resource(p);
        wait(g, 0.5);
        return;
    }
    let dock = g.world.resource::<Play>().unwrap().docks[g.world.resource::<Play>().unwrap().isle].0;
    put(g, dock + Vec3::Z);
    wait(g, 0.5);
    talk_or(g, Who::Ferry);
    let from = g.world.resource::<Play>().unwrap().isle;
    let pages = crate::isles::ISLES.len().div_ceil(crate::play::PAGE);
    for _ in 0..(to / crate::play::PAGE + pages - from / crate::play::PAGE) % pages {
        tap(g, K::Digit0);
    }
    tap(g, [K::Digit1, K::Digit2, K::Digit3, K::Digit4, K::Digit5, K::Digit6, K::Digit7, K::Digit8, K::Digit9][to % crate::play::PAGE]);
    wait(g, 0.5);
    let p = g.world.resource::<Play>().unwrap();
    assert_eq!(p.isle, to);
    assert!((at(g).z - 0.9 - DECK).abs() < 0.15, "on the pier of {}: {:?}", crate::isles::ISLES[to].name, at(g));
}

fn talk_or(g: &mut Game, who: Who) {
    assert_eq!(g.world.resource::<Play>().unwrap().near, Some(who), "at {:?}", at(g));
    tap(g, K::KeyE);
}

#[test]
fn every_isle_can_be_reached_and_walked_to_the_end_of_its_road() {
    let (mut g, _) = new();
    for n in [1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33] {
        ferry(&mut g, n);
        let isle = &crate::isles::ISLES[n];
        let mut way: Vec<Vec2> = isle.roads[0].iter().map(|p| p.truncate() + isle.at()).collect();
        if n == 3 { way.push(Vec2::new(0.0, 28.0) + isle.at()) }
        if n == 9 { way.extend([[0.0, -104.0], [-5.0, -66.0], [4.0, -30.0], [0.0, 16.0]].map(|p| Vec2::from(p) + isle.at())) }
        // (round the clock in the middle of the square)
        if n == 6 { way.splice(1..3, [Vec2::new(-9.0, -160.0) + isle.at(), Vec2::new(-9.0, -140.0) + isle.at()]); }
        // (over both bridges, to the Great Bell)
        if n == 11 { way.extend([crate::far::span(0, 1).0, crate::far::span(0, 1).1, (crate::far::SPIRES[1].0 + Vec2::new(18.0, -12.0)).extend(0.0), (crate::far::SPIRES[1].0 + Vec2::new(19.0, 4.0)).extend(0.0), crate::far::span(1, 2).0, crate::far::span(1, 2).1].map(|p| p.truncate() + isle.at())) }
        walk(&mut g, &way, 2.4);
        // (and up round Old Cap to its gallery)
        if n == 17 {
            let l = Land::new(17);
            let foot = l.at(crate::more::OLD_CAP.0);
            let start = crate::more::stair(-0.04).truncate();
            walk(&mut g, &[Vec2::new(start.x * 1.25, start.y - 2.0) + isle.at(), start + isle.at()], 0.8);
            let up: Vec<Vec2> = (0..=60).map(|k| crate::more::stair(k as f32 / 60.0).truncate() + isle.at()).collect();
            walk(&mut g, &up, 0.9);
            assert!((at(&g).z - 0.9 - foot - crate::more::GALLERY).abs() < 0.6, "up Old Cap: {:?}, {foot}", at(&g));
        }
        if n == 11 { assert!((at(&g).z - 0.9 - crate::far::SPIRES[2].2).abs() < 1.5, "across: {:?}", at(&g)) }
        // (and out along the boards to the moot)
        if n == 10 {
            put(&mut g, (isle.at() + Vec2::new(0.0, -100.0)).extend(4.6));
            walk(&mut g, &[isle.at() + Vec2::new(0.0, -60.0), isle.at() + Vec2::new(0.0, 28.0)], 1.5);
        }
        assert!(at(&g).z > 1.5, "{}: {:?}", isle.name, at(&g));
    }
}

#[test]
fn the_climb_takes_you_up_the_wall_and_you_can_walk_to_the_citadels_gate() {
    let (mut g, _) = new();
    ferry(&mut g, 5);
    let v = |x: f32, y: f32| Vec2::new(x, y) + crate::isles::CONCORD;
    walk(&mut g, &[v(-620.0, 0.0), v(-569.0, 0.0)], 1.0);
    talk_or(&mut g, Who::ClimbUp);
    wait(&mut g, 0.6);
    assert!((at(&g).z - 0.9 - crate::isles::TOP).abs() < 0.4, "on top: {:?}", at(&g));
    // through the great gate, round the fountain, up the stair
    walk(&mut g, &[v(-385.0, 0.0), v(-340.0, 0.0), v(-275.0, -3.0), v(-255.0, -21.0), v(-215.0, 0.0), v(-185.0, 0.0), v(-90.0, 0.0)], 2.0);
    assert!((at(&g).z - 0.9 - crate::isles::TOP - crate::isles::TERRACE).abs() < 0.5, "before the citadel: {:?}", at(&g));
}

#[test]
fn everybody_stands_on_something() {
    let (mut g, _) = new();
    let mut off = vec![];
    for n in 0..crate::isles::ISLES.len() {
        // (only the isle you're on is there to stand on)
        if n > 0 {
            ferry(&mut g, n);
        }
        let there: Vec<(Who, Vec3)> = g.world.resource::<Play>().unwrap().people.iter().map(|q| (q.who, q.at)).filter(|q| crate::isles::nearest(q.1.truncate()) == n && q.1.z < 150.0 && !matches!(q.0, Who::Local(k) if crate::meridian::rides(&crate::story::LOCALS[k as usize]))).collect();
        assert!(!there.is_empty(), "nobody on isle {n}");
        for (who, at) in there {
            let hit = g.physics.ray_hit(at + Vec3::new(0.47, 0.013, 1.0), -Vec3::Z, 3.0, &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)).unwrap_or_else(|| panic!("no ground under {who:?} at {at:?}"));
            if (hit.distance - 1.0).abs() >= 0.3 { off.push((who, n, hit.distance - 1.0)) }
        }
    }
    assert!(off.is_empty(), "off the ground (by how much): {off:?}");
}

#[test]
fn each_isle_has_the_folk_it_should() {
    use crate::story::{folk, Folk, Kin, LOCALS};
    let mut kinds = std::collections::HashSet::new();
    for n in 0..crate::isles::ISLES.len() {
        let mut kin: Vec<Kin> = LOCALS.iter().filter(|l| l.isle == n).map(|l| l.kin).collect();
        if n == 0 {
            kin.extend([Who::Dockmaster, Who::Vale, Who::Merchant, Who::Sailor, Who::Fisher, Who::Marine].map(Who::kin));
        }
        let (dry, wet) = (kin.contains(&Kin::Human), kin.iter().any(|k| *k != Kin::Human));
        assert_eq!((dry, wet), match folk(n) { Folk::Humans => (true, false), Folk::FishFolk | Folk::Skyborn | Folk::AllGiants | Folk::AllBears => (false, true), Folk::Both | Folk::Winged | Folk::Giants | Folk::Bears => (true, true) }, "isle {n}: {kin:?}");
        kinds.extend(kin);
    }
    assert_eq!(kinds.len(), 15, "people, half-giants, bears, six kinds of fish folk, and six of bird folk");
}

#[test]
fn everybody_has_something_to_say() {
    for n in 0..crate::story::LOCALS.len() {
        let mut s = crate::story::Story::new();
        s.start(Who::Local(n as u16));
        assert!(s.talking() && !s.line.1.is_empty(), "{}", crate::story::LOCALS[n].name);
    }
}

/// By ferry to somebody (or something), and all the way through what they have to say (the first answer each time).
fn visit(g: &mut Game, who: Who) {
    let to = where_is(g.world.resource::<Play>().unwrap(), who);
    let isle = crate::isles::nearest(to.truncate());
    if g.world.resource::<Play>().unwrap().isle != isle {
        ferry(g, isle);
    }
    let close = |g: &Game| g.world.resource::<Play>().unwrap().near == Some(who);
    for k in 0..12 {
        let d = Vec2::from_angle(k as f32 * 2.4) * (1.0 + k as f32 * 0.08);
        // (they may be on the move)
        let to = where_is(play(g), who);
        put(g, to + d.extend(1.05));
        wait(g, 0.3);
        if close(g) && (at(g).z - 0.9 - to.z).abs() < 0.6 { break }
    }
    talk(g, who);
    wait(g, 0.1);
}

fn local(part: &str) -> Who {
    Who::Local(crate::story::LOCALS.iter().position(|l| l.part == part).unwrap() as u16)
}

fn has(g: &Game, flag: &str) -> bool {
    g.world.resource::<Play>().unwrap().story.has(flag)
}

fn done(g: &Game, quest: &str) -> bool {
    g.world.resource::<Play>().unwrap().story.journal.get(quest).unwrap().state == hearth_kits::quests::State::Complete
}

#[test]
fn a_ship_can_be_earned_designed_and_boarded() {
    let (mut g, _) = new();
    for part in ["bess", "keel", "fenn", "hettie", "bess"] {
        visit(&mut g, local(part));
    }
    assert!(g.world.resource::<Play>().unwrap().yard.is_some(), "on the slip");
    // a galleon can't be paid for; a sloop with a shark on her bow and saffron sails is the first one, free
    tap(&mut g, K::ArrowLeft);
    tap(&mut g, K::KeyE);
    assert!(!has(&g, "built"));
    tap(&mut g, K::ArrowRight);
    for _ in 0..3 { tap(&mut g, K::ArrowDown) }
    tap(&mut g, K::ArrowLeft);
    for _ in 0..4 { tap(&mut g, K::ArrowDown) }
    tap(&mut g, K::ArrowRight);
    tap(&mut g, K::KeyE);
    let s = g.world.resource::<crate::ship::Ship>().unwrap();
    assert!(s.owned && s.design.0[0] == 0 && s.design.0[3] == 6 && s.design.0[7] == 2, "{:?}", s.design);
    assert!(g.world.resource::<Play>().unwrap().yard.is_none() && !done(&g, "ship"));
    ferry(&mut g, 0);
    send(&mut g, 0);
    board(&mut g, 0);
    assert!(done(&g, "ship"));
}

/// From the pier over the plank onto her deck, and aft to the wheel.
fn board(g: &mut Game, isle: usize) {
    wait(g, 0.3);
    let (b, p) = { let s = g.world.resource::<crate::ship::Ship>().unwrap(); (s.berth(isle, s.design.hull()), crate::ship::plan(s.design.hull())) };
    let name = crate::isles::ISLES[isle].name;
    put(g, b.plank[0] + Vec3::Z * 1.0);
    wait(g, 0.4);
    let in_ = (b.plank[1] - b.plank[0]).truncate().normalize();
    walk(g, &[b.plank[1].truncate() + in_ * 1.3], 0.4);
    let deck = b.plank[1].z - 0.09;
    assert!((at(g).z - 0.9 - deck).abs() < 0.35, "on deck at {name}: {:?}, deck {deck}", at(g));
    assert!(g.world.resource::<crate::ship::Ship>().unwrap().aboard(at(g)), "aboard at {name}");
    // up a stair to the wheel: along the side she's boarded from
    let turn = glam::Quat::from_rotation_z(b.yaw);
    let me = (turn.inverse() * (at(g) - b.at)).truncate();
    let on = |x: f32, y: f32| (b.at + turn * Vec3::new(x, y, 0.0)).truncate();
    let x = me.x.signum() * p.stair.x;
    let run = ((p.helm.y - p.deck) / 0.20).round().max(3.0) * 0.25;
    walk(g, &[on(x * 0.45, me.y), on(x * 0.45, p.stair.y + run + 0.75), on(x, p.stair.y + run + 0.7), on(x, p.stair.y - 0.9), on(x * 0.5, p.helm.x - 0.6)], 0.35);
    assert!((at(g).z - 0.9 - p.helm.y).abs() < 0.3, "at the wheel at {name}: {:?}, {}", at(g), p.helm.y);
}

#[test]
fn every_hull_can_be_boarded_at_every_pier() {
    for hull in 0..3 {
        let mut g = with_ship(hull);
        for n in 0..crate::isles::ISLES.len() {
            if n > 0 {
                ferry(&mut g, n);
                send(&mut g, n);
            }
            board(&mut g, n);
        }
    }
}

#[test]
fn every_quest_can_be_finished_and_the_game_is_kept() {
    let (mut g, _) = new();
    let things = |model: &str| (0..crate::story::THINGS.len()).filter(|n| crate::story::THINGS[*n].model == model).map(|n| Who::Thing(n as u8)).collect::<Vec<_>>();
    for who in [Who::Dockmaster, Who::Vale, Who::Dockmaster, Who::Cart, Who::Dockmaster, Who::Dockmaster, local("tack"), local("barley"), local("shale"), local("barley"), local("ila"), things("plate")[0], local("ila"), local("marrable")] {
        visit(&mut g, who);
    }
    assert!(done(&g, "bread") && done(&g, "wren") && has(&g, "king"));
    for t in things("stone") { visit(&mut g, t) }
    visit(&mut g, local("marrable"));
    assert!(done(&g, "king"));
    for t in things("bottle") { visit(&mut g, t) }
    let before = g.world.resource::<Play>().unwrap().story.coins;
    visit(&mut g, things("chest")[0]);
    assert!(done(&g, "bottles") && g.world.resource::<Play>().unwrap().story.coins == before + 200);
    // kept, and read back into a new game
    let text = crate::save::write(&g.world);
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    assert_eq!(crate::save::write(&h.world), text);
    // the Commodore's silver ends it one way, the truth the other
    visit(&mut g, local("reyes"));
    assert!(has(&g, "hushed") && done(&g, "axle"));
    let mut s = std::mem::replace(&mut h.world.resource_mut::<Play>().unwrap().story, Story::new());
    let coins = s.coins;
    let mut say = |who: Who, pick: usize| {
        s.start(who);
        for _ in 0..12 {
            if !s.talking() { return }
            if s.choices.is_empty() { s.next() } else { s.choose(pick) }
        }
    };
    say(local("reyes"), 1);
    say(Who::Dockmaster, 1);
    assert!(s.has("axle_done") && s.coins == coins + 60);
}

#[test]
fn what_theres_to_find_lies_on_the_ground() {
    let (mut g, _) = new();
    for n in 0..crate::isles::ISLES.len() {
        if n > 0 { ferry(&mut g, n) }
        let all: Vec<Vec3> = g.world.resource::<Play>().unwrap().things.iter().map(|t| t.0).filter(|t| crate::isles::nearest(t.truncate()) == n).collect();
        for t in all {
            // (some are in caves)
            let up = if (0..crate::sky::CAVES.len()).any(|k| n == crate::sky::SKY && (crate::sky::cave(k).0 + ISLES[n].at()).distance(t.truncate()) < 1.0) { 2.0 } else { 9.0 };
            let hit = g.physics.ray_hit(t + Vec3::Z * up, -Vec3::Z, 20.0, &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)).unwrap();
            assert!((hit.distance - up).abs() < 0.3, "isle {n}, {t:?}: {}", hit.distance - up);
        }
    }
}

use crate::isles::ISLES;
use crate::sail::Helm;
use crate::ship::{Lies, Ship};
use crate::story::Class;

fn with_ship(hull: usize) -> Game {
    let (mut g, _) = new();
    let s = g.world.resource_mut::<Ship>().unwrap();
    (s.owned, s.design.0[0], s.lies) = (true, hull, Lies::Pier(0));
    g
}

/// Has the ship brought round to the pier the captain's at, from the ferry's list.
fn send(g: &mut Game, n: usize) {
    let dock = g.world.resource::<Play>().unwrap().docks[n].0;
    put(g, dock + Vec3::Z);
    wait(g, 0.5);
    talk_or(g, Who::Ferry);
    let sea = |p: Vec2| crate::isles::sea_of(p);
    let far = match g.world.resource::<Ship>().unwrap().lies { Lies::Pier(k) => sea(ISLES[k].at()), Lies::Sea { at, .. } => sea(at) } != sea(ISLES[n].at());
    let was = g.world.resource::<Ship>().unwrap().lies;
    tap(g, K::KeyQ);
    if far {
        // (her crew won't cross the Wild Water by themselves: she's simply put there)
        assert_eq!(g.world.resource::<Ship>().unwrap().lies, was);
        g.world.resource_mut::<Ship>().unwrap().lies = Lies::Pier(n);
        wait(g, 0.3);
    }
    assert_eq!(g.world.resource::<Ship>().unwrap().lies, Lies::Pier(n));
    wait(g, 0.5);
}

fn play(g: &Game) -> &Play {
    g.world.resource::<Play>().unwrap()
}

fn helm(g: &Game) -> Helm {
    g.world.resource::<Ship>().unwrap().helm.clone().expect("nobody's at the wheel")
}

/// Stands the captain at the wheel (wherever she lies) and takes it.
fn take_wheel(g: &mut Game) {
    wait(g, 0.2);
    let q = g.world.resource::<Ship>().unwrap().wheel().unwrap();
    put(g, q + Vec3::Z * 0.95);
    wait(g, 0.3);
    talk_or(g, Who::Wheel);
    wait(g, 0.2);
    helm(g);
}

/// Sails her with the keys to an isle's pier, and moors.
fn sail_to(g: &mut Game, to: usize) {
    let long = ISLES[to].pier.2;
    let way = ISLES[to].pier.1;
    let (mut near, mut spent, mut slowest, mut rubbed) = (false, 0.0, 0.0f32, 0);
    let first = helm(g).at;
    while helm(g).set < 2 { tap(g, K::KeyW) }
    loop {
        // (one of them swims)
        let end = crate::sail::off_pier(to);
        let clear = end + way * 90.0;
        // (from one sea to another an ordinary ship can't: as if the Meridian had let her out in the middle)
        if crate::isles::sea_of(first) != crate::isles::sea_of(ISLES[to].home) { g.world.resource_mut::<crate::meridian::Meridian>().unwrap().inside = true }
        // (beasts have tests of their own)
        if let Some(b) = g.world.resource_mut::<crate::beasts::Beasts>() { b.quiet() }
        let h = helm(g);
        if h.offer == Some(to) { break }
        near |= h.at.distance(clear) < 60.0;
        // round the outside of any isle that's in the way
        let mut aim = if near { end - way * long * 0.5 } else { clear };
        let d = aim - h.at;
        let blocks = ISLES.iter().enumerate().filter(|_| !near).filter_map(|(n, i)| {
            let m = i.middle() - h.at;
            let r = i.span() * if n == to { 0.42 } else { 0.52 };
            let along = m.dot(d.normalize_or_zero());
            let off = m - d.normalize_or_zero() * along;
            (along > 0.0 && along < d.length() && off.length() < r && m.length() > 30.0).then(|| (along, i.middle() - off.normalize_or(Vec2::Y) * (r + 60.0)))
        });
        // (and round any berg)
        let ice = crate::ice::bergs(h.at, 1200.0).into_iter().filter_map(|b| {
            let (m, r) = (b.at - h.at, b.wide() + 50.0);
            let along = m.dot(d.normalize_or_zero());
            let off = m - d.normalize_or_zero() * along;
            (along > 0.0 && along < d.length() && off.length() < r).then(|| (along, b.at - off.normalize_or(Vec2::Y) * (r + 30.0)))
        });
        let blocks = blocks.chain(ice);
        // (the nearest of them first)
        if let Some((_, round)) = blocks.min_by(|a, b| a.0.total_cmp(&b.0)) { aim = round }
        let turn = (heading(aim - h.at) - h.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        key(g, K::KeyA, turn > 0.06);
        key(g, K::KeyD, turn < -0.06);
        let t = std::time::Instant::now();
        g.tick(DT);
        let t = t.elapsed().as_secs_f32();
        if t > 0.03 { println!("  slow {:.0} ms at {:?}, isle {}", t * 1000.0, helm(g).at, play(g).isle) }
        slowest = slowest.max(t);
        spent += DT;
        // the captain's at the wheel the whole way
        let s = g.world.resource::<Ship>().unwrap();
        let q = s.wheel().unwrap();
        assert!((at(g) - q).truncate().length() < 2.5 && (at(g).z - 0.9 - q.z).abs() < 2.5, "adrift at {:?}, the wheel's at {q:?}", at(g));
        rubbed += crate::sail::touches(&g.world, h.at, h.yaw, s.design.hull(), 0.0).is_some() as u32;
        assert!(spent < if crate::isles::sea_of(ISLES[to].at()) == crate::isles::sea_of(first) { 1400.0 } else { 4800.0 }, "never got to {}: {h:?}", ISLES[to].name);
    }
    key(g, K::KeyA, false);
    key(g, K::KeyD, false);
    println!("{} in {spent:.0} s, the slowest frame {:.0} ms, touching something for {rubbed} frames", ISLES[to].name, slowest * 1000.0);
    tap(g, K::KeyE);
    wait(g, 0.6);
    let s = g.world.resource::<Ship>().unwrap();
    assert!(s.helm.is_none() && s.lies == Lies::Pier(to) && s.aboard(at(g)), "moored at {}: {:?}", ISLES[to].name, at(g));
    let deck = s.wheel().unwrap().z;
    assert!((at(g).z - 0.9 - deck).abs() < 0.3, "stood on deck at {}: {:?}, {deck}", ISLES[to].name, at(g));
}

#[test]
fn a_captain_picks_a_trade_and_only_then_sets_off() {
    for (n, c) in Class::ALL.into_iter().enumerate() {
        let (mut g, _) = new();
        g.world.resource_mut::<Play>().unwrap().choosing = Some(0);
        let from = at(&g);
        key(&mut g, K::KeyA, true);
        wait(&mut g, 0.4);
        key(&mut g, K::KeyA, false);
        assert!(at(&g).distance(from) < 0.1 && play(&g).story.class.is_none());
        if n == 2 { tap(&mut g, K::Digit3) } else {
            for _ in 0..n { tap(&mut g, K::ArrowDown) }
            tap(&mut g, K::KeyE);
        }
        assert_eq!(play(&g).story.class, Some(c));
        assert!(play(&g).choosing.is_none() && !play(&g).story.talking());
        // (and it begins on Driftwood)
        assert!(play(&g).starting.is_some());
        tap(&mut g, K::Digit1);
        assert!(play(&g).starting.is_none() && play(&g).isle == 0);
        key(&mut g, K::KeyW, true);
        wait(&mut g, 1.0);
        key(&mut g, K::KeyW, false);
        assert!(at(&g).distance(from) > 1.5, "{c:?} can walk: {from:?} to {:?}", at(&g));
        // sprinting: the fighter's got twice the wind
        put(&mut g, Land::new(0).on(Vec2::new(0.0, -100.0)) + Vec3::Z);
        look(&mut g, Vec2::Y);
        key(&mut g, K::ShiftLeft, true);
        key(&mut g, K::KeyW, true);
        wait(&mut g, 3.0);
        let left = play(&g).stamina;
        assert_eq!(left > 82.0, c == Class::Fighter, "{c:?} has {left} left");
    }
}

#[test]
fn only_a_shipwright_can_work_at_the_bench() {
    for c in [Class::Musician, Class::Fighter, Class::Marksman] {
        let (mut g, _) = new();
        let s = &mut g.world.resource_mut::<Play>().unwrap().story;
        s.become_a(c);
        s.stock = [50; 3];
        visit(&mut g, Who::Bench);
        assert!(play(&g).yard.is_none() && !play(&g).story.has("built"));
        assert!((0..crate::bench::PILES.len()).all(|n| !play(&g).story.pile_there(n)));
    }
}

/// Gathers everything there is on an isle.
fn gather(g: &mut Game, isle: usize) {
    for n in (0..crate::bench::PILES.len()).filter(|n| crate::bench::PILES[*n].1 == isle) {
        visit(g, Who::Pile(n as u16));
        assert!(at(g).z > 1.4, "pile {n} is at the water's edge: {:?}", at(g));
        assert!(!play(g).story.pile_there(n), "gathered {n}");
    }
}

#[test]
fn a_shipwright_builds_on_the_first_isle_and_then_bigger() {
    let (mut g, _) = new();
    g.world.resource_mut::<Play>().unwrap().story.become_a(Class::Shipwright);
    visit(&mut g, Who::Bench);
    assert_eq!(play(&g).slip, (0, true));
    tap(&mut g, K::KeyE);
    assert!(!has(&g, "built") && play(&g).yard.is_some(), "nothing to build with yet");
    tap(&mut g, K::Escape);
    assert!(play(&g).yard.is_none());
    gather(&mut g, 0);
    assert_eq!(play(&g).story.stock, [4, 2, 1]);
    visit(&mut g, Who::Bench);
    tap(&mut g, K::KeyE);
    assert_eq!(play(&g).story.stock, [0; 3]);
    let s = g.world.resource::<Ship>().unwrap();
    assert!(s.owned && s.lies == Lies::Pier(0) && done(&g, "bench"));
    board(&mut g, 0);
    assert!(done(&g, "ship"));
    // Bess has something to say to somebody who's built their own
    visit(&mut g, local("bess"));
    if play(&g).yard.is_some() { tap(&mut g, K::Escape) }
    // everything there is makes the other two
    for n in 1..ISLES.len() {
        ferry(&mut g, n);
        gather(&mut g, n);
    }
    let coins = play(&g).story.coins;
    for hull in [1, 2] {
        visit(&mut g, Who::Bench);
        while g.world.resource::<Ship>().unwrap().trial.hull() != hull { tap(&mut g, K::ArrowRight) }
        tap(&mut g, K::KeyE);
        assert_eq!(g.world.resource::<Ship>().unwrap().design.hull(), hull, "{:?}", play(&g).story.stock);
    }
    assert_eq!(play(&g).story.coins, coins);
}

#[test]
fn she_sails_to_every_isle_and_moors() {
    let mut g = with_ship(0);
    let mut from = 0;
    for to in [1, 2, 3, 4, 6, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 0] {
        take_wheel(&mut g);
        let h = helm(&g);
        assert!(h.offer.is_none() || h.at.distance(ISLES[from].at()) > 40.0);
        sail_to(&mut g, to);
        from = to;
        assert_eq!(play(&g).isle, to);
    }
    // and ashore over the plank
    let b = { let s = g.world.resource::<Ship>().unwrap(); s.berth(0, 0) };
    board(&mut g, 0);
    walk(&mut g, &[b.plank[1].truncate()], 3.0);
    // (what's solid of an isle come to by sea is all there)
    take_wheel(&mut g);
    sail_to(&mut g, 1);
    let dock = play(&g).docks[1].0;
    put(&mut g, dock + Vec3::Z);
    wait(&mut g, 0.4);
    let way: Vec<Vec2> = ISLES[1].roads[0].iter().map(|p| p.truncate() + ISLES[1].at()).collect();
    walk(&mut g, &way, 2.4);
}

#[test]
fn she_leaves_every_pier_cleanly_with_nobody_steering() {
    for hull in 0..3 {
        let mut g = with_ship(hull);
        for n in 0..ISLES.len() {
            if n > 0 {
                ferry(&mut g, n);
                send(&mut g, n);
            }
            take_wheel(&mut g);
            tap(&mut g, K::KeyW);
            for k in 0..600 {
                g.tick(DT);
                let h = helm(&g);
                assert!(crate::sail::touches(&g.world, h.at, h.yaw, hull, 0.0).is_none(), "hull {hull} ran into something {k} frames out of {}: {h:?}", ISLES[n].name);
            }
            assert!(helm(&g).speed > 6.0, "hull {hull}, {}: {:?}", ISLES[n].name, helm(&g));
            tap(&mut g, K::KeyE);
            wait(&mut g, 0.3);
        }
    }
}

#[test]
fn the_big_hulls_sail_too() {
    for hull in [1, 2] {
        let mut g = with_ship(hull);
        for to in [1, 9, 5] {
            take_wheel(&mut g);
            sail_to(&mut g, to);
        }
    }
}

#[test]
fn the_shallows_turn_her_aside_and_never_hold_her() {
    // full sail at the shore from all round, hands off the wheel: she's never aground, and always gets away again
    for n in [0, 5, 6, 11] {
        let mut g = with_ship(1);
        if n > 0 { ferry(&mut g, n) }
        for k in 0..6 {
            let d = Vec2::from_angle(k as f32 * 1.047 + 0.3);
            let from = ISLES[n].middle() + d * (ISLES[n].span() * 0.5 + 160.0);
            if (from - Vec2::new(400.0, 200.0)).abs().max_element() > 9200.0 || crate::isles::wall_height(from) > -20.0 { continue }
            { let s = g.world.resource_mut::<Ship>().unwrap(); (s.lies, s.helm) = (Lies::Sea { at: from, yaw: heading(-d) }, None); }
            take_wheel(&mut g);
            tap(&mut g, K::KeyW);
            tap(&mut g, K::KeyW);
            let mut best = 0.0f32;
            for k in 0..(110.0 / DT) as usize {
                g.tick(DT);
                // (a beast can have her in that time, and that has a test of its own)
                if let Some(b) = g.world.resource_mut::<crate::beasts::Beasts>() { b.quiet() }
                let h = helm(&g);
                let l = &g.world.resource::<crate::place::Here>().unwrap().lands[n];
                let q = h.at - ISLES[n].at();
                let deep = if ISLES[n].within(q) { l.at(q) } else { -9.0 };
                assert!(deep < 0.0, "aground at {q:?} on {}", ISLES[n].name);
                // (long after she's met it, she's sailing freely again)
                if k as f32 * DT > 60.0 { best = best.max(h.speed) }
            }
            let h = helm(&g);
            assert!(best > 7.0, "still held at {:?} on {}: {h:?}", h.at - ISLES[n].at(), ISLES[n].name);
            tap(&mut g, K::KeyE);
        }
    }
}

#[test]
fn the_wheel_can_be_left_at_sea_and_taken_again() {
    for hull in 0..3 {
        let mut g = with_ship(hull);
        take_wheel(&mut g);
        tap(&mut g, K::KeyW);
        wait(&mut g, 20.0);
        let h = helm(&g);
        assert!(h.speed > 9.0 && h.at.distance(Vec2::ZERO) > 200.0, "{h:?}");
        tap(&mut g, K::KeyE);
        wait(&mut g, 1.0);
        let on = |g: &Game| g.world.resource::<Ship>().unwrap().aboard(at(g)) && !play(g).swimming;
        assert!(on(&g) && g.world.resource::<Ship>().unwrap().helm.is_none());
        // about the deck, a jump, and she's stayed where she was
        key(&mut g, K::KeyS, true);
        wait(&mut g, 0.25);
        key(&mut g, K::KeyS, false);
        tap(&mut g, K::Space);
        wait(&mut g, 1.5);
        assert!(on(&g), "{:?}", at(&g));
        take_wheel(&mut g);
        assert!(helm(&g).at.distance(h.at) < 3.0 && helm(&g).set == 0);
        // over the side: R brings captain and ship back
        tap(&mut g, K::KeyE);
        wait(&mut g, 0.3);
        put(&mut g, (h.at + Vec2::new(40.0, 0.0)).extend(0.0));
        wait(&mut g, 1.0);
        assert!(play(&g).swimming);
        wait(&mut g, 30.0);
        assert!(!play(&g).swimming && at(&g).z > 1.0, "saved from drowning: {:?}", at(&g));
        // at the wheel, R brings them both back
        take_wheel(&mut g);
        tap(&mut g, K::KeyR);
        wait(&mut g, 0.6);
        assert!(matches!(g.world.resource::<Ship>().unwrap().lies, Lies::Pier(_)) && g.world.resource::<Ship>().unwrap().helm.is_none());
        assert!((at(&g).z - 0.9 - DECK).abs() < 0.2, "{:?}", at(&g));
    }
}

#[test]
fn quitting_at_sea_comes_back_at_sea() {
    let mut g = with_ship(1);
    g.world.resource_mut::<Play>().unwrap().story.become_a(Class::Musician);
    take_wheel(&mut g);
    tap(&mut g, K::KeyW);
    wait(&mut g, 25.0);
    let there = helm(&g).at;
    // at the wheel, then at anchor walking the deck: either way they're back at the wheel, sails furled
    for k in 0..2 {
        if k == 1 { tap(&mut g, K::KeyE); wait(&mut g, 0.5); }
        let text = crate::save::write(&g.world);
        let (mut h, _) = new();
        assert!(crate::save::read(&mut h.world, &text));
        wait(&mut h, 1.0);
        let q = helm(&h);
        assert!(q.at.distance(there) < 12.0 && q.set == 0, "{:?} {there:?}", q);
        assert_eq!(play(&h).story.class, Some(Class::Musician));
        tap(&mut h, K::KeyE);
        wait(&mut h, 1.0);
        assert!(h.world.resource::<Ship>().unwrap().aboard(at(&h)));
    }
    // left at anchor with the captain ashore
    let dock = play(&g).docks[0].0;
    put(&mut g, dock + Vec3::Z);
    wait(&mut g, 0.5);
    let text = crate::save::write(&g.world);
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    wait(&mut h, 0.5);
    let s = h.world.resource::<Ship>().unwrap();
    assert!(s.helm.is_none() && matches!(s.lies, Lies::Sea { .. }));
    assert!((at(&h).z - 0.9 - DECK).abs() < 0.2);
    assert_eq!(crate::save::write(&h.world), text);
    send(&mut h, 0);
}

#[test]
fn a_game_kept_before_there_were_trades_still_loads() {
    let mut g = with_ship(2);
    ferry(&mut g, 3);
    let text: String = crate::save::write(&g.world).lines().filter(|l| !["class", "stock", "lies"].iter().any(|k| l.starts_with(k))).map(|l| format!("{l}\n")).collect();
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    wait(&mut h, 0.5);
    let s = h.world.resource::<Ship>().unwrap();
    assert!(s.owned && s.lies == Lies::Pier(3) && play(&h).story.class.is_none());
    board(&mut h, 3);
}

/// Sets a ship off with somebody of a trade at the wheel, somewhere out at sea.
fn at_sea(c: Class, hull: usize, at: [f32; 2]) -> Game {
    let mut g = with_ship(hull);
    g.world.resource_mut::<Play>().unwrap().story.become_a(c);
    take_wheel(&mut g);
    let h = g.world.resource_mut::<Ship>().unwrap().helm.as_mut().unwrap();
    (h.at, h.yaw, h.set, h.speed) = (at.into(), std::f32::consts::FRAC_PI_2, 2, 8.0);
    g
}

#[test]
fn a_musician_calms_the_sea_and_a_navigator_is_fastest_and_steadiest() {
    let open = [-4200.0, -3600.0];
    let mut all = Vec::new();
    for c in Class::ALL {
        let mut g = at_sea(c, 1, open);
        let (mut tossed, mut swell) = (0.0f32, 0.0);
        for k in 0..1500 {
            g.tick(DT);
            // (held on the spot, so it's the same sea for everybody)
            let s = g.world.resource_mut::<Ship>().unwrap();
            s.helm.as_mut().unwrap().at = open.into();
            let root = s.root;
            if k > 600 {
                tossed = tossed.max(g.world.get::<Transform>(root).map(|t| t.rotation * Vec3::Z).unwrap().angle_between(Vec3::Z));
                swell = crate::sea::swell(&g.world);
            }
        }
        all.push((c, helm(&g).speed, tossed, swell));
    }
    let of = |c: Class| *all.iter().find(|a| a.0 == c).unwrap();
    let (n, m, f) = (of(Class::Navigator), of(Class::Musician), of(Class::Fighter));
    assert!(m.3 < 0.3 && f.3 > 1.1, "{all:?}");
    assert!((m.1 - f.1).abs() < 0.5, "a musician's ship is no faster: {all:?}");
    assert!(all.iter().all(|a| a.0 == Class::Navigator || a.1 < n.1 - 1.5), "{all:?}");
    assert!(n.2 < f.2 * 0.75, "{all:?}");
}

#[test]
fn smaller_ships_are_faster() {
    let v: Vec<f32> = (0..3).map(|hull| { let mut g = at_sea(Class::Fighter, hull, [-4200.0, -3600.0]); wait(&mut g, 12.0); helm(&g).speed }).collect();
    assert!(v[0] > v[1] + 1.5 && v[1] > v[2] + 1.5, "{v:?}");
}

#[test]
fn only_a_navigator_can_read_the_map() {
    for c in Class::ALL {
        let (mut g, _) = new();
        g.world.resource_mut::<Play>().unwrap().story.become_a(c);
        tap(&mut g, K::Tab);
        assert_eq!(play(&g).map > 0, c == Class::Navigator, "{c:?}");
    }
}

#[test]
fn the_calm_belt_has_two_sides_and_the_wild_water_turns_in_seconds() {
    use crate::weather::*;
    let p = |y: f32| Vec2::new(300.0, y);
    assert!(belt(p(-9340.0)) > 0.9 && belt(p(-13640.0)) > 0.9 && belt(p(-11440.0)) < 0.01 && belt(p(-7400.0)) < 0.01);
    assert!(wild(p(-11440.0)) > 0.9 && wild(p(-9340.0)) < 0.01 && wild(p(-13640.0)) < 0.01);
    assert!((0..60).all(|t| crate::sail::wind_at(p(-9340.0), t as f32 * 7.0).1 < 0.1));
    for k in 1..200 {
        let (was, is, _) = turned(k as f32 * 24.0 + 9.0);
        assert!(was != is && turned(k as f32 * 24.0 + 3.0) == (was, is, 1.0), "it's turned within three seconds");
    }
    // through all of it and out to the far side and back
    let mut g = at_sea(Class::Navigator, 0, [600.0, -8640.0]);
    g.world.resource_mut::<Ship>().unwrap().helm.as_mut().unwrap().yaw = std::f32::consts::PI;
    let mut seen = std::collections::HashSet::new();
    let mut low = 0.0f32;
    for _ in 0..60 * 420 {
        // (as if the Meridian had let her out in it: nobody else gets through)
        g.world.resource_mut::<crate::meridian::Meridian>().unwrap().inside = true;
        g.tick(DT);
        let Some(h) = g.world.resource::<Ship>().unwrap().helm.clone() else { break };
        low = low.min(h.at.y);
        if wild(h.at) > 0.9 { seen.insert(turned(g.world.resource::<hearth_world::Time>().unwrap().elapsed as f32).1.name()); }
        // (nothing about: that's for the next test)
        if let Some(b) = g.world.resource_mut::<crate::beasts::Beasts>() { b.quiet() }
    }
    assert!(seen.len() >= 3 && low < -13640.0, "{seen:?} {low}");
}

#[test]
fn beasts_come_in_the_calm_belt_and_spare_a_musician() {
    use crate::beasts::{Beasts, Mood};
    for (c, y) in [(Class::Fighter, -9340.0), (Class::Musician, -9340.0), (Class::Fighter, 1500.0)] {
        let mut g = at_sea(c, 1, [-300.0, y]);
        let mut kinds = std::collections::HashSet::new();
        let (mut worst, mut wrecks, mut charmed) = (0.0f32, 0, false);
        for k in 0..60 * 300 {
            g.tick(DT);
            let s = g.world.resource_mut::<Ship>().unwrap();
            worst = worst.max(s.hurt);
            let Some(h) = &mut s.helm else { wrecks += 1; break };
            // (back and forth in the belt)
            if h.at.x < -1500.0 { h.yaw = -std::f32::consts::FRAC_PI_2 } else if h.at.x > 1200.0 { h.yaw = std::f32::consts::FRAC_PI_2 }
            h.at.y += (y - h.at.y) * 0.02;
            key(&mut g, K::KeyA, k % 80 < 30);
            key(&mut g, K::KeyD, k % 80 >= 40 && k % 80 < 70);
            if let Some(b) = g.world.resource::<Beasts>() {
                b.all.iter().for_each(|q| { kinds.insert(q.kind); charmed |= q.mood == Mood::Charmed; assert!(q.at.is_finite()) });
            }
        }
        if y < -4000.0 {
            assert!(kinds.len() >= if wrecks > 0 { 1 } else if crate::low() { 2 } else { 3 }, "{c:?} met {kinds:?}");
        } else {
            assert!(kinds.len() <= 1, "among the isles: {kinds:?}");
        }
        if c == Class::Musician { assert!(worst == 0.0 && charmed && wrecks == 0) } else if y < -4000.0 { assert!(worst > 0.1) }
        println!("{c:?} at {y}: met {kinds:?}, hull {worst:.2}, wrecks {wrecks}");
        if wrecks > 0 {
            // washed up at a pier, on their feet, and she's mended and there
            wait(&mut g, 1.0);
            let s = g.world.resource::<Ship>().unwrap();
            assert!(s.hurt == 0.0 && matches!(s.lies, Lies::Pier(_)));
            assert!((at(&g).z - 0.9 - DECK).abs() < 0.3);
        }
    }
}

#[test]
fn every_beast_looks_different() {
    let mut g = at_sea(Class::Fighter, 1, [-600.0, -9340.0]);
    let mut b = g.world.remove_resource::<crate::beasts::Beasts>().unwrap_or_default();
    for _ in 0..12 { b.come(&mut g.world, crate::beasts::Kind::Crab, Vec2::ZERO, 0.0) }
    let sizes: std::collections::HashSet<u32> = b.all.iter().map(|q| (q.big * 1000.0) as u32).collect();
    assert!(sizes.len() > 10);
}

#[test]
fn a_chart_table_is_fitted_and_holds_a_course() {
    let mut g = with_ship(1);
    {
        let p = g.world.resource_mut::<Play>().unwrap();
        p.story.become_a(Class::Navigator);
        p.story.coins = 100;
    }
    ferry(&mut g, crate::ship::YARD);
    g.world.resource_mut::<Play>().unwrap().story.note("yard");
    wait(&mut g, 0.1);
    assert!(play(&g).yard.is_some(), "at the yard");
    tap(&mut g, K::KeyT);
    assert!(g.world.resource::<Ship>().unwrap().table && play(&g).story.coins == 60);
    tap(&mut g, K::Escape);
    // the wheel can still be got to in every hull, and the table read
    let lies = g.world.resource::<Ship>().unwrap().lies;
    let Lies::Pier(n) = lies else { panic!() };
    for hull in 0..3 {
        g.world.resource_mut::<Ship>().unwrap().design.0[0] = hull;
        let dock = play(&g).docks[n].0;
        put(&mut g, dock + Vec3::Z);
        wait(&mut g, 0.3);
        println!("hull {hull}");
        board(&mut g, n);
        let to = g.world.resource::<Ship>().unwrap().charts().unwrap();
        assert!(at(&g).distance(to) < 3.4, "hull {hull}: {}", at(&g).distance(to));
    }
    g.world.resource_mut::<Ship>().unwrap().course = Some(3);
    let text = crate::save::write(&g.world);
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    assert!(h.world.resource::<Ship>().unwrap().table && h.world.resource::<Ship>().unwrap().course == Some(3));
    // hands off, all the way there
    for (from, to) in [(n, 3), (3, 8), (8, 9), (9, 5)] {
        g.world.resource_mut::<Ship>().unwrap().course = Some(to);
        take_wheel(&mut g);
        while helm(&g).set < 2 { tap(&mut g, K::KeyW) }
        let mut there = false;
        for _ in 0..60 * 1500 {
            g.tick(DT);
            if let Some(b) = g.world.resource_mut::<crate::beasts::Beasts>() { b.quiet() }
            if helm(&g).offer == Some(to) { there = true; break }
        }
        assert!(there, "{from} to {to}: {:?}", helm(&g));
        tap(&mut g, K::KeyE);
        wait(&mut g, 0.4);
        assert_eq!(play(&g).isle, to);
    }
}

// ---- fish, and fishing ----

use crate::fish::{Fish, Line, KINDS};

fn line(g: &Game) -> Line {
    g.world.resource::<Fish>().unwrap().line.clone()
}

/// Stands on an isle's pier where there's water to cast into, looking at it.
fn by_the_water(g: &mut Game, n: usize) {
    let (dock, yaw) = play(g).docks[n];
    let out = -Vec2::new(-yaw.sin(), yaw.cos());
    for k in 0..90 {
        // (from its middle, or on a broad one from its edge)
        for (s, over) in [(1.0f32, 0.0), (-1.0, 0.0), (1.0, 3.0), (-1.0, 3.0), (1.0, 5.5), (-1.0, 5.5)] {
            put(g, dock + (out * (k as f32 * 1.5 - 24.0) + Vec2::new(out.y, -out.x) * s * over).extend(1.0));
            look(g, Vec2::new(out.y, -out.x) * s);
            wait(g, 0.35);
            let dry = |g: &Game| g.world.resource::<Fish>().unwrap().offer.is_some() && !play(g).swimming && at(g).z > 1.2;
            // (and not on their way down past it)
            if dry(g) {
                let z = at(g).z;
                wait(g, 0.7);
                // (nor sliding off a mooring post)
                if dry(g) && (at(g).z - z).abs() < 0.02 { return }
            }
        }
    }
    panic!("nowhere to fish from {}'s pier", ISLES[n].name);
}

/// Casts, waits for a bite, strikes, and winds it in the way Edda says: not while it runs.
fn catch(g: &mut Game) {
    let before: u32 = play(g).story.creel.ever.iter().sum();
    for _ in 0..12 {
        wait(g, 0.3);
        tap(g, K::KeyF);
        assert!(line(g) != Line::Away && play(g).angling);
        let mut left = 60.0 * 90.0;
        while !matches!(line(g), Line::Bite { .. }) {
            g.tick(DT);
            left -= 1.0;
            assert!(left > 0.0, "nothing ever bites");
        }
        tap(g, K::KeyF);
        while let Line::Reel { runs, .. } = line(g) {
            key(g, K::KeyF, !runs);
            g.tick(DT);
            left -= 1.0;
            assert!(left > 0.0, "it's never landed: {:?}", line(g));
        }
        key(g, K::KeyF, false);
        if matches!(line(g), Line::Show { .. }) {
            assert_eq!(play(g).story.creel.ever.iter().sum::<u32>(), before + 1);
            wait(g, 6.5);
            assert!(line(g) == Line::Away && !play(g).angling);
            return;
        }
    }
    panic!("twelve casts and nothing landed");
}

#[test]
fn fish_can_be_caught_kept_and_sold() {
    let (mut g, _) = new();
    by_the_water(&mut g, 0);
    let stood = at(&g);
    for _ in 0..3 { catch(&mut g) }
    assert!(at(&g).distance(stood) < 0.1);
    let c = play(&g).story.creel.clone();
    assert!(c.count() == 3 && c.worth >= 3);
    // kept with the game
    let text = crate::save::write(&g.world);
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    let d = &play(&h).story.creel;
    assert!((d.has, d.ever, d.worth) == (c.has, c.ever, c.worth) && d.best.iter().zip(c.best).all(|(a, b)| (a - b).abs() < 0.01));
    // and a game from before there was any fishing still loads, with an empty creel
    let old: String = text.lines().filter(|l| !l.starts_with("creel")).map(|l| format!("{l}\n")).collect();
    assert!(crate::save::read(&mut h.world, &old));
    // to Edda
    let before = play(&g).story.coins;
    let to = where_is(play(&g), Who::Fisher);
    for k in 0..12 {
        put(&mut g, to + (Vec2::from_angle(k as f32 * 2.4) * 1.3).extend(1.05));
        wait(&mut g, 0.3);
        if play(&g).near == Some(Who::Fisher) { break }
    }
    assert_eq!(play(&g).near, Some(Who::Fisher));
    tap(&mut g, K::KeyG);
    assert_eq!((play(&g).story.coins, play(&g).story.creel.count(), play(&g).story.creel.worth), (before + c.worth, 0, 0));
    tap(&mut g, K::KeyG);
    assert_eq!(play(&g).story.coins, before + c.worth);
}

#[test]
fn there_is_fishing_at_every_pier_and_aboard_at_anchor() {
    let (mut g, _) = new();
    for n in 0..ISLES.len() {
        if n > 0 { ferry(&mut g, n) }
        by_the_water(&mut g, n);
        wait(&mut g, 0.5);
        let near = g.world.resource::<Fish>().unwrap().shoals_at().iter().filter(|s| s.0.distance(at(&g).truncate()) < 150.0 && s.1 < -0.8).count();
        assert!(near >= 2, "{}: {near} shoals", ISLES[n].name);
        // walking off puts the rod away
        tap(&mut g, K::KeyF);
        wait(&mut g, 1.5);
        assert!(play(&g).angling, "{}: {:?} at {:?}, {:?}", ISLES[n].name, line(&g), at(&g), play(&g).story.news);
        key(&mut g, K::KeyS, true);
        wait(&mut g, 0.2);
        key(&mut g, K::KeyS, false);
        assert!(!play(&g).angling);
    }
    let mut g = with_ship(1);
    take_wheel(&mut g);
    wait(&mut g, 20.0);
    tap(&mut g, K::KeyE);
    wait(&mut g, 1.0);
    let s = g.world.resource::<Ship>().unwrap();
    let (mid, yaw) = s.spot(1, s.lies);
    let on = Vec2::new(-yaw.sin(), yaw.cos());
    let mut ok = false;
    for k in 0..60 {
        let side = Vec2::new(on.y, -on.x) * if k % 2 == 0 { 1.0 } else { -1.0 };
        put(&mut g, mid + (on * (k as f32 * 0.4 - 12.0) + side * 2.2).extend(6.0));
        look(&mut g, side);
        wait(&mut g, 1.2);
        if g.world.resource::<Fish>().unwrap().offer.is_some() { ok = true; break }
    }
    assert!(ok, "nowhere to fish from her deck");
    assert!(g.world.resource::<Ship>().unwrap().aboard(at(&g)));
    catch(&mut g);
}

#[test]
fn no_fishing_inland_or_in_the_water_and_a_line_can_break() {
    let (mut g, _) = new();
    put(&mut g, Land::new(0).on(Vec2::new(0.0, -80.0)) + Vec3::Z);
    wait(&mut g, 0.8);
    tap(&mut g, K::KeyF);
    assert!(!play(&g).angling && g.world.resource::<Fish>().unwrap().offer.is_none());
    by_the_water(&mut g, 0);
    tap(&mut g, K::KeyF);
    wait(&mut g, 1.2);
    // a king that's running, held on to
    crate::fish::stage(&mut g.world, Line::Reel { kind: 5, kg: 50.0, off: 0.9, strain: 0.2, runs: true, turn: 3.0 });
    key(&mut g, K::KeyF, true);
    wait(&mut g, 2.0);
    key(&mut g, K::KeyF, false);
    assert!(line(&g) == Line::Away && play(&g).story.creel.count() == 0);
    // every isle has somebody who buys
    assert!(KINDS.iter().all(|k| !k.name.is_empty()));
    assert!((0..ISLES.len()).all(crate::fish::sold_at));
}

#[test]
fn sharks_keep_to_the_deep_and_only_come_for_a_swimmer_far_out() {
    let (mut g, _) = new();
    let l = Land::new(0);
    // swimming beside the pier: never troubled
    by_the_water(&mut g, 0);
    let d = { let c = play(&g).camera; let y = g.world.get::<Orbit>(c).unwrap().yaw.to_radians(); Vec2::new(-y.sin(), y.cos()) };
    let spot = at(&g) + (d * 9.0).extend(-1.6);
    put(&mut g, spot);
    for _ in 0..60 * 40 {
        g.world.resource_mut::<Play>().unwrap().stamina = 100.0;
        g.tick(DT);
        assert!(!play(&g).story.news.as_ref().is_some_and(|n| n.0.contains("shark") || n.0.contains("fin!")), "troubled by the pier");
        for s in g.world.resource::<Fish>().unwrap().sharks_at() {
            let n = crate::isles::nearest(s.truncate());
            let q = s.truncate() - ISLES[n].at();
            assert!(s.x > 9e4 || !ISLES[n].within(q) || n != 0 || l.at(q) < s.z + 0.1, "aground at {s:?}");
            assert!(s.x > 9e4 || s.distance(at(&g)) > 5.0, "too near the pier: {s:?}");
        }
        if g.world.resource::<Fish>().unwrap().sharks_at().is_empty() { break }
    }
    // far out over the deep
    let far = (0..60).map(|k| Vec2::from_angle(k as f32 * 0.7) * (150.0 + k as f32)).find(|q| q.length() < ISLES[0].size * 0.5 - 20.0 && l.at(*q) < -6.0 && (*q - play(&g).docks[0].0.truncate()).length() > 120.0).expect("deep water");
    put(&mut g, far.extend(-0.4));
    let (mut warned, mut bitten) = (false, false);
    for _ in 0..60 * 200 {
        let p = g.world.resource_mut::<Play>().unwrap();
        bitten |= p.stamina < 80.0;
        p.stamina = 100.0;
        g.tick(DT);
        let z = at(&g).z;
        put(&mut g, far.extend(z));
        let news = play(&g).story.news.as_ref().map(|n| n.0.clone()).unwrap_or_default();
        warned |= news.contains("fin!");
        assert!(!bitten || warned);
        if bitten { break }
    }
    assert!(warned && bitten, "warned {warned}, bitten {bitten}");
}

#[test]
fn the_turtle_swims_and_everything_on_it_goes_too() {
    use crate::roam::{along, long, now, Roams, TURTLE};
    // its way keeps clear of every other isle and its pier
    for k in 0..=((long() / 20.0) as usize) {
        let q = along(k as f32 * 20.0);
        for (n, i) in ISLES.iter().enumerate().filter(|i| i.0 != TURTLE) {
            assert!(q.distance(i.middle()) > i.span() * 0.5 + 340.0, "too near {} at {q:?}", i.name);
            assert!(q.distance(crate::sail::off_pier(n)) > 380.0, "over {}'s pier end at {q:?}", i.name);
        }
    }
    let (mut g, _) = new();
    let from = now();
    wait(&mut g, 60.0);
    let gone = now().distance(from);
    assert!((400.0..600.0).contains(&gone), "swum {gone}");
    // a visitor: it lies still, and everybody's where they should be on it, on solid ground
    ferry(&mut g, TURTLE);
    let here = now();
    wait(&mut g, 20.0);
    assert_eq!(now(), here);
    assert!((at(&g).z - 0.9 - DECK).abs() < 0.2);
    let there: Vec<(Who, Vec3)> = play(&g).people.iter().map(|q| (q.who, q.at)).filter(|q| crate::isles::nearest(q.1.truncate()) == TURTLE).collect();
    assert_eq!(there.len(), 3);
    println!("{here:?} me {:?} {there:?}", at(&g));
    for (who, at) in &there {
        assert!(at.truncate().distance(here) < 300.0);
        let hit = g.physics.ray_hit(*at + Vec3::new(0.47, 0.013, 1.0), -Vec3::Z, 3.0, &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)).unwrap_or_else(|| panic!("nothing under {who:?}"));
        assert!((hit.distance - 1.0).abs() < 0.3);
        // (their own solid selves came along)
        let hit = g.physics.ray_hit(*at + Vec3::new(2.0, 0.0, 1.0), -Vec3::X, 3.0, &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)).map(|h| h.distance);
        assert!(hit.is_some_and(|d| d < 2.0), "{who:?} isn't solid: {hit:?}");
    }
    let way: Vec<Vec2> = ISLES[TURTLE].roads[0].iter().map(|p| p.truncate() + here).collect();
    walk(&mut g, &way, 2.4);
    // seen, kept, and somewhere else in another game's hands
    assert!(g.world.resource::<Roams>().unwrap().seen.is_some());
    ferry(&mut g, 0);
    let text = crate::save::write(&g.world);
    wait(&mut g, 90.0);
    assert!(now().distance(here) > 600.0, "off again: {}", now().distance(here));
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    assert!(now().distance(here) < 80.0, "{:?} {here:?}", now());
    assert_eq!(crate::save::write(&h.world), text);
    // the ferry won't
    tap(&mut h, K::Escape);
    assert!(play(&h).docks[TURTLE].0.truncate().distance(now()) < 400.0);
    // found by ship: sailed to, and moored at
    let mut g = with_ship(0);
    take_wheel(&mut g);
    sail_to(&mut g, TURTLE);
    assert!(g.world.resource::<Ship>().unwrap().lies == Lies::Pier(TURTLE) || play(&g).isle == TURTLE);
    let moored = now();
    ferry(&mut g, 0);
    wait(&mut g, 20.0);
    assert_eq!(now(), moored, "it waits while she's moored there");
}

// ---- under the water ----

use crate::temples::{sites, sunk, Temples, DESIGNS};

fn temple(g: &Game, n: usize) -> crate::temples::Site {
    g.world.resource::<Temples>().unwrap().sites[n]
}

fn pitch(g: &mut Game, down: f32) {
    let c = play(g).camera;
    g.world.get_mut::<Orbit>(c).unwrap().pitch = down;
}

/// Swims under water to each place in turn, looking the way they're going; from where they are.
fn dive_to(g: &mut Game, points: &[Vec3], near: f32) {
    for &p in points {
        let mut left = 60.0 * 40.0;
        while at(g).distance(p) > near {
            let d = p - at(g);
            look(g, d.truncate());
            pitch(g, 0.0);
            let along = d.truncate().length() > near * 0.6;
            key(g, K::KeyW, along);
            key(g, K::KeyC, d.z < -0.35);
            key(g, K::Space, d.z > 0.35);
            g.tick(DT);
            left -= 1.0;
            assert!(left > 0.0, "stuck at {:?} on the way to {p:?}, breath {}", at(g), play(g).breath);
            assert!(play(g).swimming, "out of the water at {:?}, news {:?}", at(g), play(g).story.news);
        }
    }
    for k in [K::KeyW, K::KeyC, K::Space] { key(g, k, false) }
}

#[test]
fn temples_lie_in_random_spots_out_of_everybodys_way() {
    let mut all = std::collections::HashSet::new();
    for seed in 0..40 {
        let s = sites(seed);
        assert_eq!(s, sites(seed), "the same all through a game");
        let mut kinds: Vec<usize> = s.iter().map(|s| s.design).collect();
        kinds.sort();
        assert_eq!(kinds, (0..crate::temples::MANY).collect::<Vec<_>>());
        // (four to each of the other seas, and no berg on top of one)
        for (k, q) in s.iter().enumerate() { assert_eq!(crate::isles::sea_of(q.at.truncate()), [0, 0, 0, 0, crate::isles::sea_of(s[4].at.truncate()), 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3][k], "seed {seed}: {k}"); assert!(crate::ice::bergs(q.at.truncate(), 120.0).is_empty()) }
        for (n, q) in s.iter().enumerate() {
            let p = q.at.truncate();
            all.insert((p.x as i32, p.y as i32));
            assert!((-17.5..-9.0).contains(&q.at.z), "{q:?}");
            for i in ISLES.iter().filter(|i| i.kind != ISLES[crate::roam::TURTLE].kind) { assert!(p.distance(i.middle()) > (i.span() * 0.5 + 170.0).max(450.0), "seed {seed}: {n} by {}", i.name) }
            assert!(crate::temples::off_the_turtle(p) > 470.0, "seed {seed}: {n} under the turtle at {p:?}");
            assert!(crate::isles::wall_height(p) < -20.0);
            assert_eq!(crate::weather::belt(p) > 0.5, n == 3, "seed {seed}: {p:?}");
            assert_eq!(crate::weather::wild(p) > 0.5, n == 4, "seed {seed}: {p:?}");
        }
    }
    assert!(all.len() > 600, "different each game");
}

#[test]
fn every_temple_can_be_sailed_to_dived_to_and_robbed() {
    let only = std::env::var("ONLY").ok().map(|v| v.split(',').map(|x| x.parse().unwrap()).collect::<Vec<usize>>());
    for n in (0..crate::temples::MANY).filter(|n| only.as_ref().is_none_or(|o| o.contains(n))) {
        let hull = n % 3;
        let mut g = with_ship(hull);
        g.world.resource_mut::<Play>().unwrap().story.become_a(Class::Marksman);
        take_wheel(&mut g);
        let s = temple(&g, n);
        // over the top of it under full sail, and she never touches
        let on = Vec2::from_angle(s.yaw + 0.4);
        {
            let h = g.world.resource_mut::<Ship>().unwrap().helm.as_mut().unwrap();
            (h.at, h.yaw, h.set, h.speed) = (s.at.truncate() - on * 130.0, heading(on), 2, 10.0);
        }
        let mut near = f32::MAX;
        for _ in 0..60 * 20 {
            // (one's in the Wild Water: where only the Meridian can let you out)
            g.world.resource_mut::<crate::meridian::Meridian>().unwrap().inside = n == 4;
            g.tick(DT);
            if let Some(b) = g.world.resource_mut::<crate::beasts::Beasts>() { b.quiet() }
            let h = helm(&g);
            near = near.min(h.at.distance(s.at.truncate()));
            assert!(crate::sail::touches(&g.world, h.at, h.yaw, hull, 0.0).is_none(), "{} touched at {:?}", DESIGNS[s.design].1, h.at);
            if near < 40.0 && h.at.distance(s.at.truncate()) < 40.0 { break }
        }
        assert!(near < 40.0);
        g.world.resource_mut::<crate::meridian::Meridian>().unwrap().inside = n == 4;
        // anchor, and over the side
        {
            let h = g.world.resource_mut::<Ship>().unwrap().helm.as_mut().unwrap();
            (h.at, h.speed) = (s.at.truncate() + on * 36.0, 0.0);
        }
        g.tick(DT);
        tap(&mut g, K::KeyE);
        wait(&mut g, 0.6);
        assert!(g.world.resource::<Ship>().unwrap().aboard(at(&g)));
        let from = s.at.truncate() - on * 6.0;
        put(&mut g, from.extend(0.4));
        wait(&mut g, 1.5);
        assert!(play(&g).swimming && !play(&g).diving && at(&g).z > -1.0, "{:?}", at(&g));
        // straight down before the way in, in through it, and to the relic
        let front = match DESIGNS[s.design].0 { "steps" => 14.0, "nave" => 14.5, "mouth" => 13.0, "choir" | "hands" => 7.2, "longhall" => 16.8, _ => 14.6 };
        // (the newer ones have a way in that's straight, and clear at a swimmer's height)
        let inside = [Vec3::new(0.0, front, 1.5), Vec3::new(0.0, (front - 5.0).min(9.6), 1.4)];
        dive_to(&mut g, &[s.place(Vec3::new(0.0, front, -s.at.z - 0.6))], 1.2);
        dive_to(&mut g, &inside.map(|q| s.place(q)), 0.9);
        assert!(play(&g).diving && play(&g).breath > 40.0, "{}", play(&g).breath);
        dive_to(&mut g, &[s.relic() + Vec3::Z * 0.5], 1.9);
        let (left, coins) = (play(&g).breath, play(&g).story.coins);
        println!("{}: at the relic with {left:.0} breath", DESIGNS[s.design].1);
        assert!(left > 30.0);
        tap(&mut g, K::KeyE);
        assert!(play(&g).story.has(&s.flag()) && play(&g).story.coins == coins + DESIGNS[s.design].3, "{}: {:?}", DESIGNS[s.design].1, play(&g).story.news);
        tap(&mut g, K::KeyE);
        assert_eq!(play(&g).story.coins, coins + DESIGNS[s.design].3, "once each");
        // out the way they came, and up
        dive_to(&mut g, &[s.place(inside[1]), s.place(inside[0]), s.place(Vec3::new(0.0, front, -s.at.z - 0.5))], 1.0);
        key(&mut g, K::Space, true);
        wait(&mut g, 1.0);
        key(&mut g, K::Space, false);
        wait(&mut g, 3.0);
        assert!(!play(&g).diving && play(&g).swimming && play(&g).breath > 99.0 && at(&g).z > -1.0, "{:?} breath {}", at(&g), play(&g).breath);
        // (resting on the top there, and back aboard)
        g.world.resource_mut::<Play>().unwrap().stamina = 40.0;
        wait(&mut g, 2.0);
        assert!(play(&g).stamina > 45.0);
        let (mid, yaw) = { let s = g.world.resource::<Ship>().unwrap(); s.spot(hull, s.lies) };
        put(&mut g, mid + glam::Quat::from_rotation_z(yaw) * Vec3::new(crate::ship::plan(hull).side() + 2.6, 0.0, -0.4));
        wait(&mut g, 0.3);
        tap(&mut g, K::KeyE);
        wait(&mut g, 0.6);
        assert!(g.world.resource::<Ship>().unwrap().aboard(at(&g)) && !play(&g).swimming, "{:?}", at(&g));
        // kept
        let text = crate::save::write(&g.world);
        let (mut h, _) = new();
        assert!(crate::save::read(&mut h.world, &text));
        assert!(play(&h).story.has(&s.flag()) && temple(&h, n) == s);
    }
}

#[test]
fn a_breath_runs_out_and_somebody_hauls_you_up() {
    let (mut g, _) = new();
    let s = temple(&g, 0);
    let over = s.at.truncate() + Vec2::new(4.0, 20.0);
    put(&mut g, over.extend(-0.4));
    wait(&mut g, 0.5);
    key(&mut g, K::KeyC, true);
    wait(&mut g, 3.0);
    assert!(play(&g).diving && at(&g).z < -5.0 && sunk(&g.world).is_some(), "{:?}", at(&g));
    let mut spent = 0.0;
    while play(&g).swimming {
        assert!(play(&g).stamina > 99.0);
        g.tick(DT);
        spent += DT;
        assert!(spent < 60.0);
    }
    assert!((40.0..52.0).contains(&spent), "{spent}");
    key(&mut g, K::KeyC, false);
    wait(&mut g, 0.6);
    // (no ship of their own about: the nearest pier)
    assert!((at(&g).z - 0.9 - DECK).abs() < 0.2 && play(&g).breath > 99.0 && !play(&g).diving, "{:?}", at(&g));
    // and to her deck when she's at anchor there
    let mut g = with_ship(1);
    { let q = g.world.resource_mut::<Ship>().unwrap(); q.lies = Lies::Sea { at: s.at.truncate() + Vec2::X * 40.0, yaw: 0.3 }; }
    put(&mut g, over.extend(-0.4));
    wait(&mut g, 0.5);
    key(&mut g, K::KeyC, true);
    wait(&mut g, 1.0);
    g.world.resource_mut::<Play>().unwrap().breath = 1.0;
    wait(&mut g, 1.5);
    key(&mut g, K::KeyC, false);
    wait(&mut g, 0.6);
    assert!(g.world.resource::<Ship>().unwrap().aboard(at(&g)), "{:?}", at(&g));
}

#[test]
fn diving_by_a_pier_and_games_kept_before_there_were_temples() {
    let (mut g, pier) = new();
    // off the end of the pier: down to the sand, along it, and up on the beach again
    let y = (0..200).map(|k| pier.0 - k as f32).find(|y| Land::new(0).at(Vec2::new(8.0, *y)) < -4.0).expect("deep water");
    put(&mut g, Vec3::new(8.0, y, -0.4));
    wait(&mut g, 0.5);
    let top = at(&g).z;
    key(&mut g, K::KeyC, true);
    wait(&mut g, 4.0);
    key(&mut g, K::KeyC, false);
    let bed = Land::new(0).at(at(&g).truncate());
    assert!(play(&g).diving && at(&g).z < top - 0.8 && at(&g).z > bed + 0.6, "{:?} over {bed}", at(&g));
    // looking up and going forward comes up
    look(&mut g, Vec2::Y);
    pitch(&mut g, -30.0);
    key(&mut g, K::KeyW, true);
    wait(&mut g, 6.0);
    key(&mut g, K::KeyW, false);
    wait(&mut g, 1.0);
    assert!(!play(&g).diving, "{:?}", at(&g));
    // a kept game that says nothing of temples still loads, and one from another game has them where that game had
    let text = crate::save::write(&g.world);
    let old: String = text.lines().filter(|l| !l.starts_with("temples")).map(|l| format!("{l}\n")).collect();
    let (mut h, _) = new();
    assert!(old.len() < text.len() && crate::save::read(&mut h.world, &old));
    let other = text.replace("temples 0", "temples 41");
    // (and where the turtle's got to makes no odds to where they are)
    let were = sites(41);
    crate::roam::put(&mut h.world, 300.0);
    assert_eq!(were, sites(41));
    assert!(crate::save::read(&mut h.world, &other));
    assert_eq!(h.world.resource::<Temples>().unwrap().sites, sites(41));
    assert!(crate::save::write(&h.world).contains("temples 41"));
}

/// Rides a conveyor from where the captain is, to its other end.
fn ride(g: &mut Game, k: usize, up: bool) {
    let spot = { let l = &g.world.resource::<Play>().unwrap().belts[k]; if up { l[1] } else { l[l.len() - 1] } };
    if at(g).truncate().distance(spot.truncate()) > 2.0 { let before = spot.truncate() + Vec2::Y * if up { -3.4 } else { 3.4 }; walk(g, &[before], 0.8); walk(g, &[spot.truncate()], 2.0) }
    talk_or(g, Who::Belt(k as u8, up));
    let mut n = 0;
    while g.world.resource::<Play>().unwrap().riding.is_some() {
        g.tick(DT);
        n += 1;
        assert!(n < 60 * 60, "never off conveyor {k}");
    }
    wait(g, 0.6);
    let want = if up { crate::sky::belt_of(k).1.high } else if k < crate::sky::PEAKS.len() { crate::sky::shelf(k).2 } else { crate::sky::LIFTS[k - crate::sky::PEAKS.len()].2 };
    assert!((at(g).z - 0.9 - want).abs() < 1.2, "off conveyor {k}, up {up}: {:?}, wanted {want}", at(g));
}

#[test]
fn sky_peak_can_be_begun_on_and_its_quests_played_to_the_end() {
    use crate::sky::{bell, cave, shelf, BRIDGES, CAVES, CROWN, PEAKS, SKY};
    let (mut g, _) = new();
    // a new game: a trade, then which sea
    g.world.resource_mut::<Play>().unwrap().choosing = Some(0);
    tap(&mut g, K::Digit3);
    assert!(play(&g).starting.is_some());
    tap(&mut g, K::Digit2);
    wait(&mut g, 0.6);
    assert!(play(&g).isle == SKY && play(&g).starting.is_none() && (at(&g).z - 0.9 - DECK).abs() < 0.2, "on Crown Peak's pier: {:?}", at(&g));
    let mid = crate::isles::ISLES[SKY].at();
    let local = |part: &str| Who::Local(crate::story::LOCALS.iter().position(|l| l.part == part).unwrap() as u16);
    let spot = |g: &Game, part: &str| where_is(play(g), local(part)).truncate();
    assert_eq!(play(&g).story.goal().2, Some(local("zephyr")));
    walk(&mut g, &[mid + Vec2::new(0.0, -152.0)], 1.5);
    let to = spot(&g, "zephyr");
    walk(&mut g, &[to], 2.2);
    talk(&mut g, local("zephyr"));
    assert!(play(&g).story.has("south"));
    // up, past the fountain, up the steps and in to the king
    walk(&mut g, &[mid + Vec2::new(0.0, -138.0)], 1.0);
    ride(&mut g, CROWN, true);
    assert!(play(&g).story.has("crown_up"));
    walk(&mut g, &[[0.0f32, -48.0], [0.0, -30.0], [-9.0, -22.0], [-9.0, -10.0], [0.0, -1.0], [0.0, 9.0], [0.0, 30.0]].map(|p| mid + Vec2::from(p)), 1.2);
    let king = spot(&g, "aeron");
    walk(&mut g, &[king], 2.4);
    talk(&mut g, local("aeron"));
    assert!(play(&g).story.has("audience") && play(&g).story.has("gear") && play(&g).story.coins == 25, "{} coins", play(&g).story.coins);
    // every bridge, both ways round the summits
    let over = |g: &mut Game, a: usize, c: usize| {
        let l = Land::new(SKY);
        let (p, q) = crate::sky::span(&l, a, c);
        let d = (q - p).truncate().normalize();
        put(g, (p.truncate() - d * 3.0 + mid).extend(PEAKS[a].high + 1.0));
        wait(g, 0.4);
        walk(g, &[p.truncate() + mid, q.truncate() + mid, q.truncate() + d * 3.0 + mid], 1.2);
        assert!((at(g).z - 0.9 - PEAKS[c].high).abs() < 1.0, "over from {} to {}: {:?}", PEAKS[a].name, PEAKS[c].name, at(g));
    };
    for (a, c) in BRIDGES { over(&mut g, a, c); over(&mut g, c, a) }
    // every conveyor down and up again, from each summit's own square; and the shuttle to each dock
    for k in 0..PEAKS.len() {
        put(&mut g, (PEAKS[k].at + mid + Vec2::new(0.0, -PEAKS[k].top + 14.0)).extend(PEAKS[k].high + 1.0));
        wait(&mut g, 0.3);
        ride(&mut g, k, false);
        let to = (k + 3) % PEAKS.len();
        walk(&mut g, &[bell(k) + mid + Vec2::new(-1.0, -0.5)], 0.9);
        talk_or(&mut g, Who::Shuttle);
        assert!(play(&g).ferry && play(&g).shuttle);
        tap(&mut g, [K::Digit1, K::Digit2, K::Digit3, K::Digit4, K::Digit5, K::Digit6, K::Digit7, K::Digit8][to]);
        wait(&mut g, 0.4);
        assert!((at(&g).truncate() - bell(to) - mid).length() < 2.5 && (at(&g).z - 0.9 - shelf(to).2).abs() < 0.4, "shuttle to {}: {:?}", PEAKS[to].name, at(&g));
        ride(&mut g, to, true);
    }
    // the gear: from the forge to the bluff
    for (part, flag) in [("bran", "gear_got"), ("mira", "gear_done"), ("sable", "caves")] {
        let s = where_is(play(&g), local(part));
        put(&mut g, s + Vec3::new(0.0, -1.6, 1.0));
        wait(&mut g, 0.3);
        talk(&mut g, local(part));
        assert!(play(&g).story.has(flag), "{part}");
    }
    assert_eq!(play(&g).story.coins, 85);
    // the caves: swum to, and walked into
    for k in 0..CAVES.len() {
        let (c, a) = cave(k);
        put(&mut g, (c + Vec2::from_angle(a) * 16.0 + mid).extend(-0.3));
        wait(&mut g, 0.5);
        walk(&mut g, &[c + mid], 1.6);
        assert!(!play(&g).swimming && at(&g).z > 1.5, "in cave {k}: {:?}", at(&g));
        tap(&mut g, K::KeyE);
        while play(&g).story.talking() { tap(&mut g, K::KeyE) }
        assert!(play(&g).story.has(&format!("cave{}", k + 1)), "cave {k}");
    }
    let s = where_is(play(&g), local("sable"));
    put(&mut g, s + Vec3::new(0.0, -1.6, 1.0));
    wait(&mut g, 0.3);
    talk(&mut g, local("sable"));
    assert!(play(&g).story.has("caves_done") && play(&g).story.coins == 85 + 33 + 80, "{} coins", play(&g).story.coins);
    // kept, and there again
    let text = crate::save::write(&g.world);
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    wait(&mut h, 0.6);
    assert!(play(&h).isle == SKY && play(&h).story.has("sky_start") && play(&h).story.coins == 198);
}

#[test]
fn doom_island_can_be_begun_on_and_its_quests_played_to_the_end() {
    use crate::doom::{DOOM, HARBOR, RIDGE};
    let (mut g, _) = new();
    g.world.resource_mut::<Play>().unwrap().choosing = Some(0);
    tap(&mut g, K::Digit1);
    tap(&mut g, K::Digit3);
    wait(&mut g, 0.6);
    assert!(play(&g).isle == DOOM && play(&g).starting.is_none() && has(&g, "doom_start") && (at(&g).z - 0.9 - DECK).abs() < 0.2, "on the harbour's pier: {:?}", at(&g));
    let mid = crate::isles::ISLES[DOOM].at();
    let q = |x: f32, y: f32| mid + Vec2::new(x, y);
    // up the pier, through the market, and every step of the king's road on foot, to his throne
    walk(&mut g, &[q(372.0, -190.0), q(352.0, -190.0), HARBOR + mid], 1.6);
    let road: Vec<Vec2> = crate::isles::ISLES[DOOM].roads[0].iter().skip(3).map(|p| p.truncate() + mid).collect();
    walk(&mut g, &road, 2.2);
    walk(&mut g, &[q(-190.0, 190.0), q(-190.0, 222.0), q(-190.0, 250.3)], 0.9);
    assert!((at(&g).z - 0.9 - RIDGE - crate::doom::FLOOR).abs() < 1.5, "before the throne: {:?}", at(&g));
    talk(&mut g, local("ozmar"));
    // his two quests
    for (part, flag) in [("samira", "spring"), ("bulan", "waves"), ("tarsa", "wheel")] {
        visit(&mut g, local(part));
        assert!(has(&g, flag), "{part}");
    }
    let thing = |model: &str| Who::Thing(crate::story::THINGS.iter().position(|t| t.model == model).unwrap() as u8);
    visit(&mut g, thing("spindle"));
    assert!(has(&g, "channels"), "the wheel's on");
    for (part, flag) in [("samira", "spring_done"), ("cassel", "decree")] {
        visit(&mut g, local(part));
        assert!(has(&g, flag), "{part}");
    }
    visit(&mut g, thing("order"));
    visit(&mut g, local("cassel"));
    assert!(done(&g, "spring") && done(&g, "decree") && play(&g).story.coins == 140, "{}", play(&g).story.coins);
}

#[test]
fn frostbite_can_be_begun_on_and_its_lights_lit() {
    use crate::frost::{BEACONS, FROST, LODGE_AT, STAIR, STOPS};
    let (mut g, _) = new();
    g.world.resource_mut::<Play>().unwrap().choosing = Some(0);
    tap(&mut g, K::Digit3);
    tap(&mut g, K::Digit4);
    wait(&mut g, 0.6);
    assert!(play(&g).isle == FROST && play(&g).starting.is_none() && has(&g, "frost_start") && (at(&g).z - 0.9 - DECK).abs() < 0.2, "on Ember Bay's dock: {:?}", at(&g));
    assert_eq!(play(&g).story.goal().2, Some(local("lampkeeper")));
    let mid = crate::isles::ISLES[FROST].at();
    let thing = |part: &str| Who::Thing(crate::story::THINGS.iter().position(|t| t.part == part).unwrap() as u8);
    // up the dock to the keeper, and his three beacons: each from its own dock, by the ice ferry
    let to = where_is(play(&g), local("lampkeeper")).truncate();
    walk(&mut g, &[STOPS[0].1 + mid + Vec2::new(-1.3, 2.0), to], 2.2);
    talk(&mut g, local("lampkeeper"));
    assert!(has(&g, "lights"));
    for (k, part) in ["light_ember", "light_rime", "light_hollow"].into_iter().enumerate() {
        if k > 0 {
            let from = (STOPS[k - 1].1 + mid).extend(DECK + 1.0);
            put(&mut g, from + Vec3::new(-0.8, -0.5, 0.0));
            wait(&mut g, 0.3);
            talk_or(&mut g, Who::Shuttle);
            assert!(play(&g).ferry && play(&g).shuttle);
            tap(&mut g, [K::Digit1, K::Digit2, K::Digit3][k]);
            wait(&mut g, 0.4);
            assert!((at(&g).truncate() - STOPS[k].1 - mid).length() < 3.0 && (at(&g).z - 0.9 - DECK).abs() < 0.4, "the ferry to {}: {:?}", STOPS[k].0, at(&g));
        }
        let to = where_is(play(&g), thing(part)).truncate();
        walk(&mut g, &[to], 2.2);
        talk_or(&mut g, thing(part));
        while play(&g).story.talking() { tap(&mut g, K::KeyE) }
        assert!(has(&g, part), "{part}, by {:?}", BEACONS[k]);
    }
    // the whole of Bear Hollow's stair on foot, to the lodge
    walk(&mut g, &STAIR.map(|p| p.truncate() + mid), 1.6);
    assert!((at(&g).z - 0.9 - STAIR[5].z).abs() < 2.0, "at the top of the stair: {:?}", at(&g));
    walk(&mut g, &[STAIR[5].truncate().lerp(LODGE_AT, 0.3) + mid], 1.6);
    visit(&mut g, local("lampkeeper"));
    assert!(done(&g, "lights") && play(&g).story.coins == 90, "{}", play(&g).story.coins);
}

#[test]
fn the_north_seas_quests_can_be_played() {
    let (mut g, _) = new();
    for (part, flag) in [("shag", "calf"), ("moth", "calf_found"), ("shag", "calf_done"), ("vesper", "wick"), ("trimmer", "wick_got"), ("vesper", "wick_done"), ("lintel", "rune"), ("ottar", "rune_read"), ("lintel", "rune_done")] {
        visit(&mut g, local(part));
        assert!(has(&g, flag), "{part}");
    }
    assert!(done(&g, "calf") && done(&g, "wick") && done(&g, "rune") && play(&g).story.coins == 220, "{}", play(&g).story.coins);
}

#[test]
fn the_isles_round_doom_island_can_be_walked_and_their_quests_played() {
    let (mut g, _) = new();
    // from each pier, up through the village, to the end of the road on foot
    for n in std::env::var("ONLY").map_or((36..crate::isles::ISLES.len()).collect::<Vec<_>>(), |v| v.split(',').map(|x| x.parse().unwrap()).collect()) {
        ferry(&mut g, n);
        let i = &crate::isles::ISLES[n];
        let way: Vec<Vec2> = i.roads[0].iter().skip(1).map(|p| p.truncate() + i.at()).collect();
        walk(&mut g, &way[..1], 3.0);
        walk(&mut g, &way[1..], 2.6);
        let last = i.roads[0][i.roads[0].len() - 1];
        assert!((at(&g).z - 0.9 - last.z).abs() < 1.6, "{}: {:?}, not {last:?}", i.name, at(&g));
    }
    // up the stepped tomb's stair, to the door on top
    let mid = crate::isles::ISLES[43].at();
    put(&mut g, (mid + Vec2::new(0.0, 50.0)).extend(9.6));
    walk(&mut g, &[mid + Vec2::new(0.0, 60.0), mid + Vec2::new(0.0, 116.0)], 1.4);
    assert!(at(&g).z > 36.0, "on top of the tomb: {:?}", at(&g));
    for (part, flag) in [("kingwarden", "seals"), ("ines", "seal_paw"), ("kiln", "seal_pots"), ("yusra", "seal_grove"), ("wick", "seal_needles"), ("kingwarden", "seals_done"), ("saffronlady", "pinch"), ("oona", "pouch"), ("saffronlady", "pinch_done")] {
        visit(&mut g, local(part));
        assert!(has(&g, flag), "{part}");
    }
    assert!(done(&g, "seals") && done(&g, "pinch") && play(&g).story.coins == 210, "{}", play(&g).story.coins);
    // the second eight's
    for (part, flag) in [("timekeeper", "sun"), ("glasskeeper", "sun_lens"), ("brack", "sun_gold"), ("crimson", "sun_cord"), ("timekeeper", "sun_done"), ("sefa", "echo"), ("answer", "echo_heard"), ("sefa", "echo_done"), ("saltlash", "cup"), ("needle", "cup_grease"), ("sefa", "cup_wheel"), ("saltlash", "cup_done")] {
        visit(&mut g, local(part));
        assert!(has(&g, flag), "{part}");
    }
    assert!(done(&g, "sun") && done(&g, "cup") && done(&g, "echo") && play(&g).story.coins == 540, "{}", play(&g).story.coins);
    // up the dial's pointer on foot, to the look-out on top
    let mid = crate::isles::ISLES[51].at() + crate::sands::DIAL;
    put(&mut g, (mid + Vec2::new(0.0, -24.0)).extend(12.6));
    walk(&mut g, &[mid + Vec2::new(0.0, -18.0), mid + Vec2::new(0.0, 20.5)], 1.4);
    assert!(at(&g).z > 41.0, "on top of the dial: {:?}", at(&g));
}

#[test]
fn the_stadium_can_be_climbed_its_fights_go_on_and_its_quest_is_played() {
    use crate::arena::{now, FIRST, FLOOR, LAST, LONG, MID, ROAR};
    let (mut g, _) = new();
    ferry(&mut g, ROAR);
    let m = crate::isles::ISLES[ROAR].at();
    let q = |x: f32, y: f32| m + Vec2::new(x, y);
    // through the gate, onto the sand, up the stairs by the gap, along the walk and up every row to the top
    walk(&mut g, &[q(0.0, -206.0), q(0.0, -100.0), q(0.0, -40.0)], 2.0);
    assert!((at(&g).z - 0.9 - FLOOR).abs() < 0.4, "in the ring: {:?}", at(&g));
    walk(&mut g, &[q(4.0, -42.0), q(7.2, -38.0), q(7.2, -17.6), q(11.0, -16.6)], 0.7);
    assert!((at(&g).z - 0.9 - FIRST).abs() < 0.5, "on the walk: {:?}", at(&g));
    let a = -std::f32::consts::FRAC_PI_2 + 0.5 / 12.0 * std::f32::consts::TAU;
    let up = |r: f32| m + MID + Vec2::from_angle(a) * r;
    walk(&mut g, &[up(60.4), up(80.0), up(110.0), up(136.5)], 0.8);
    assert!((at(&g).z - 0.9 - LAST).abs() < 1.6, "in the top row: {:?}", at(&g));
    // the three pairs: always apart, always on the sand, and once a fight somebody's down
    for pair in 0..3 {
        let mut down = 0;
        for i in 0..(LONG * 30.0) as i32 {
            let t = i as f32 / 10.0;
            let ((a, _, v, f), (b, _, _, e)) = (now(pair, 0, t), now(pair, 1, t));
            assert!(a.length() < 54.0 && b.length() < 54.0 && a.distance(b) > 1.6 && v < 9.0, "pair {pair} at {t}: {a} {b} {v}");
            assert!(f.kneel * e.kneel < 0.01 && f.blow * e.blow == 0.0);
            down += (f.kneel > 0.99 || e.kneel > 0.99) as i32;
        }
        assert!(down > 60, "{down}");
    }
    for (part, flag) in [("bellow", "band"), ("runa", "band_lost"), ("fifty", "band_found"), ("runa", "band_done")] {
        visit(&mut g, local(part));
        assert!(has(&g, flag), "{part}");
    }
    assert!(done(&g, "band") && play(&g).story.coins == 80);
}

#[test]
fn no_ferry_crosses_the_wild_water_but_a_ship_can() {
    let (mut g, _) = new();
    let dock = play(&g).docks[0].0;
    put(&mut g, dock + Vec3::Z);
    wait(&mut g, 0.4);
    talk_or(&mut g, Who::Ferry);
    tap(&mut g, K::Digit0);
    tap(&mut g, K::Digit0);
    tap(&mut g, K::Digit1);
    wait(&mut g, 0.3);
    assert_eq!(play(&g).isle, 0, "{:?}", play(&g).story.news);
    // the way south: calm, wild, calm, and then an ordinary sea again
    let x = 300.0;
    let kind = |y: f32| { let p = Vec2::new(x, y); (crate::weather::belt(p) > 0.5, crate::weather::wild(p) > 0.5) };
    assert_eq!([-6000.0, -9400.0, -11400.0, -13600.0, -15200.0, -22000.0].map(kind), [(false, false), (true, false), (false, true), (true, false), (false, false), (false, false)]);
}

#[test]
fn a_ship_can_be_sailed_to_the_south_sea_and_back() {
    let mut g = with_ship(0);
    g.world.resource_mut::<Play>().unwrap().story.become_a(Class::Navigator);
    take_wheel(&mut g);
    sail_to(&mut g, crate::sky::SKY);
    // ashore, and up to the castle
    let b = { let s = g.world.resource::<Ship>().unwrap(); s.berth(crate::sky::SKY, 0) };
    board(&mut g, crate::sky::SKY);
    walk(&mut g, &[b.plank[1].truncate()], 3.0);
    let mid = ISLES[crate::sky::SKY].at();
    put(&mut g, (mid + Vec2::new(0.0, -139.0)).extend(crate::sky::shelf(crate::sky::CROWN).2 + 1.0));
    wait(&mut g, 0.4);
    ride(&mut g, crate::sky::CROWN, true);
    take_wheel(&mut g);
    sail_to(&mut g, 0);
}

#[test]
fn the_isles_round_sky_peak_can_be_climbed_and_the_kite_made() {
    use crate::south::{stair, CANOPY, KITEWIND, NESTFALL, THUNDERHEAD, TREES, WALKS};
    let (mut g, _) = new();
    let home = |n: usize| ISLES[n].at();
    // the conveyors up and down, and the bridges both ways
    for (n, k) in [(KITEWIND, 8usize), (THUNDERHEAD, 9), (crate::outer::LARKSPIRE, 10), (crate::outer::LOFTMOOR, 11)] {
        ferry(&mut g, n);
        let l = Land::new(n);
        let foot = play(&g).belts[k][1];
        put(&mut g, foot + Vec3::new(0.0, -4.0, 1.2));
        wait(&mut g, 0.5);
        ride(&mut g, k, true);
        let all = crate::sky::peaks_of(ISLES[n].kind);
        for (a, c) in [(0usize, 1usize), (1, 0), (0, 2), (2, 0)].into_iter().filter(|(a, c)| a.max(c) < &all.len()) {
            let (p, q) = crate::sky::span(&l, a, c);
            let d = (q - p).truncate().normalize();
            put(&mut g, (p.truncate() - d * 3.0 + home(n)).extend(all[a].high + 1.0));
            wait(&mut g, 0.4);
            walk(&mut g, &[p.truncate() + home(n), q.truncate() + home(n), q.truncate() + d * 3.0 + home(n)], 1.2);
            assert!((at(&g).z - 0.9 - all[c].high).abs() < 1.0, "over to {}: {:?}", all[c].name, at(&g));
        }
        put(&mut g, (all[0].at + home(n) + Vec2::new(0.0, -all[0].top + 9.0)).extend(all[0].high + 1.0));
        wait(&mut g, 0.3);
        ride(&mut g, k, false);
    }
    // Nestfall: round and up the big tree on foot, then out over every bridge
    ferry(&mut g, NESTFALL);
    let l = Land::new(NESTFALL);
    let ground = l.at(stair(0.0, 0.0).truncate());
    let from = stair(ground, 0.0);
    let back = { let d = (stair(ground, 0.01) - from).truncate().normalize(); from.truncate() - d * 3.0 };
    put(&mut g, (back + home(NESTFALL)).extend(l.at(back) + 1.2));
    wait(&mut g, 0.4);
    let mut up: Vec<Vec2> = (0..=90).map(|k| stair(ground, k as f32 / 90.0).truncate() + home(NESTFALL)).collect();
    let last = stair(ground, 1.0).truncate() - TREES[0].0;
    up.extend([0.12f32, 0.3].map(|a| TREES[0].0 + Vec2::from_angle(a).rotate(last) * 1.25 + home(NESTFALL)));
    walk(&mut g, &up, 0.8);
    assert!((at(&g).z - 0.9 - CANOPY).abs() < 0.5, "up in the canopy: {:?}", at(&g));
    for (a, c) in [(0usize, 1usize), (0, 2), (0, 3), (0, 4), (1, 3), (2, 4)] {
        let ((p, _, r), (q, _, s)) = (TREES[a], TREES[c]);
        let d = (q - p).normalize();
        put(&mut g, (p + d * (r - 2.5) + home(NESTFALL)).extend(CANOPY + 1.0));
        wait(&mut g, 0.4);
        walk(&mut g, &[p + d * (r + 1.0) + home(NESTFALL), q - d * (s + 1.0) + home(NESTFALL), q - d * (s - 2.5) + home(NESTFALL)], 1.0);
        assert!((at(&g).z - 0.9 - CANOPY).abs() < 0.6, "from tree {a} to {c}: {:?}", at(&g));
    }
    // Drumreef: dry-shod from the harbour to the drums and on to every cay
    ferry(&mut g, 22);
    let m = home(22);
    walk(&mut g, &[m + Vec2::new(0.0, -160.0), m + Vec2::new(-3.6, -146.0), m + Vec2::new(-2.0, -128.0), m + Vec2::new(0.0, -106.0), m + Vec2::new(0.0, 24.0)], 1.5);
    assert!((at(&g).z - 0.9 - DECK).abs() < 0.3, "among the drums: {:?}", at(&g));
    for w in &WALKS[1..] {
        let (a, c) = (Vec2::new(w[0], w[1]), Vec2::new(w[2], w[3]));
        let d = (c - a).normalize();
        put(&mut g, (a + d * 12.0 + m).extend(DECK + 1.0));
        wait(&mut g, 0.4);
        walk(&mut g, &[a + d * 24.0 + m, c + m], 1.4);
        assert!(!play(&g).swimming && at(&g).z - 0.9 > 1.0, "to the cay at {c}: {:?}", at(&g));
    }
    // and the kite: down, wire, lightning, in any order
    for (part, flag) in [("odile", "kite"), ("corvin", "jar"), ("floss", "down"), ("adit", "wire"), ("odile", "kite_done")] {
        visit(&mut g, local(part));
        assert!(has(&g, flag), "{part}");
    }
    assert!(done(&g, "kite") && play(&g).story.coins == 150);
}

#[test]
fn the_sky_temple_drifts_and_has_to_be_found_and_timed() {
    use crate::drift::{along, long, Drift, BLOW, BOIL, CATCH, FALSE, HIGH, LANDING, PERIOD};
    // over open water all the way round, clear of every isle, and so are the others
    for k in 0..400 {
        let p = along(long() * k as f32 / 400.0);
        for i in ISLES.iter().filter(|i| i.kind != ISLES[crate::roam::TURTLE].kind) { assert!(p.distance(i.middle()) > i.span() * 0.5 + 260.0, "{p} by {}", i.name) }
    }
    for p in FALSE { for i in &ISLES { assert!(p.distance(i.middle()) > i.span() * 0.5 + 200.0, "{p} by {}", i.name) } }
    let (mut g, _) = new();
    let d = |g: &Game| { let d = g.world.resource::<Drift>().unwrap(); (d.at, d.phase(0), d.still) };
    let clock = |g: &mut Game, k: usize, t: f32| g.world.resource_mut::<Drift>().unwrap().clock = t - k as f32 * 7.3 + PERIOD;
    // it moves while nobody's by, and the monks with it
    let abbess = |g: &Game| where_is(play(g), local("abbess"));
    let (was, she) = (d(&g).0, abbess(&g));
    wait(&mut g, 20.0);
    let moved = d(&g).0 - was;
    assert!(moved.length() > 80.0 && !d(&g).2 && (abbess(&g) - she).truncate().distance(moved) < 0.1);
    // come near, and it holds still
    let sea = |g: &mut Game, p: Vec2| { put(g, p.extend(-0.3)); wait(g, 0.6) };
    let to = d(&g).0;
    sea(&mut g, to + Vec2::new(40.0, 0.0));
    assert!(d(&g).2 && play(&g).swimming);
    // too soon: nothing takes you, and waiting there doesn't tire you
    let mid = d(&g).0;
    clock(&mut g, 0, BOIL + BLOW + 2.0);
    sea(&mut g, mid);
    wait(&mut g, 8.0);
    assert!(play(&g).swimming && play(&g).stamina > 99.0 && at(&g).truncate().distance(mid) < 6.0, "{:?}", at(&g));
    // too late: it's gone up without you
    clock(&mut g, 0, BOIL + CATCH + 0.5);
    sea(&mut g, mid);
    wait(&mut g, 3.0);
    assert!(at(&g).z < 2.0, "{:?}", at(&g));
    // on the bubbles as it blows: up through the well, and down on your feet
    clock(&mut g, 0, BOIL - 3.0);
    sea(&mut g, mid + Vec2::new(2.0, 1.0));
    wait(&mut g, 3.6 + 9.7 + 1.5);
    assert!(at(&g).truncate().distance(mid + LANDING) < 1.5 && (at(&g).z - 0.9 - HIGH).abs() < 0.4, "{:?}, wanted {}", at(&g), mid + LANDING);
    assert!(has(&g, "aloft") && has(&g, "drift"));
    // the monks stand on something
    for part in ["abbess", "updraft", "lull"] {
        let q = where_is(play(&g), local(part));
        let hit = g.physics.ray_hit(q + Vec3::new(0.45, 0.0, 1.0), -Vec3::Z, 3.0, &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)).unwrap_or_else(|| panic!("nothing under {part}"));
        assert!((hit.distance - 1.0).abs() < 0.3, "{part}: {}", hit.distance);
    }
    // round the well to the abbess, on foot, and the feather's yours
    walk(&mut g, &[[-14.0f32, -8.0], [-15.0, 6.0], [-7.0, 15.5], [-1.0, 18.6]].map(|p| mid + Vec2::from(p)), 1.4);
    let she = abbess(&g).truncate();
    walk(&mut g, &[she], 2.2);
    talk(&mut g, local("abbess"));
    assert!(has(&g, "feather") && done(&g, "drift") && play(&g).story.coins == 100);
    // over both bridges to the hermits' rocks
    for (c, r) in [(Vec2::new(-92.0, 34.0), 13.0f32), (Vec2::new(88.0, 46.0), 12.0)] {
        let e = c.normalize();
        put(&mut g, (mid + e * 47.0).extend(HIGH + 1.2));
        wait(&mut g, 0.4);
        walk(&mut g, &[mid + c - e * (r - 3.0)], 1.2);
        assert!(at(&g).z > HIGH + 4.0, "{:?}", at(&g));
    }
    // kept up there, and there again
    let text = crate::save::write(&g.world);
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    wait(&mut h, 1.5);
    assert!((at(&h).z - 0.9 - HIGH).abs() < 0.4 && at(&h).truncate().distance(d(&h).0 + LANDING) < 2.0, "{:?} by {}", at(&h), d(&h).0);
    // off the edge, on the feather: down slowly, and a long way along
    put(&mut g, (mid + Vec2::new(0.0, -66.0)).extend(HIGH));
    look(&mut g, -Vec2::Y);
    wait(&mut g, 0.6);
    key(&mut g, K::Space, true);
    key(&mut g, K::KeyW, true);
    wait(&mut g, 10.0);
    assert!(at(&g).z > HIGH - 60.0 && at(&g).y < mid.y - 130.0, "{:?} from {mid}", at(&g));
    key(&mut g, K::Space, false);
    key(&mut g, K::KeyW, false);
    wait(&mut g, 9.0);
    assert!(play(&g).swimming && at(&g).z > -3.0, "in the sea: {:?}", at(&g));
    // one of the others: up, and off again
    let p = FALSE[0];
    clock(&mut g, 1, BOIL - 1.0);
    sea(&mut g, p);
    let mut top = 0.0f32;
    for _ in 0..60 * 14 { g.tick(DT); top = top.max(at(&g).z) }
    assert!(top > 50.0 && top < 90.0 && play(&g).swimming, "{top}, {:?}", at(&g));
}

#[test]
fn a_waterspout_takes_a_captain_off_the_wheel() {
    use crate::drift::{Drift, BOIL, HIGH, PERIOD};
    let mut g = at_sea(Class::Navigator, 0, [2900.0, -24200.0]);
    crate::drift::put(&mut g.world, 0.0);
    let mid = g.world.resource::<Drift>().unwrap().at;
    let mut g = { drop(g); let mut g = at_sea(Class::Navigator, 0, [mid.x + 6.0, mid.y]); crate::drift::put(&mut g.world, 0.0); g };
    g.world.resource_mut::<Drift>().unwrap().clock = PERIOD + BOIL - 0.5;
    wait(&mut g, 13.0);
    assert!((at(&g).z - 0.9 - HIGH).abs() < 0.5, "{:?} by {mid}", at(&g));
    let s = g.world.resource::<Ship>().unwrap();
    assert!(s.helm.is_none() && matches!(s.lies, Lies::Sea { at, .. } if at.distance(mid) < 40.0), "she waits below");
}

#[test]
fn the_south_sea_has_as_many_isles_as_the_east_and_room_between_them() {
    let of = |sea: usize| ISLES.iter().filter(|i| crate::isles::sea_of(i.home) == sea && i.kind != crate::isles::Kind::Concord).count();
    // (and the East has the turtle, the South the Sky Temple)
    assert!(of(1) + 1 >= of(0), "{} in the East, {} in the South", of(0), of(1));
    for (n, i) in ISLES.iter().enumerate().filter(|i| i.0 >= crate::sky::SKY) {
        for (m, j) in ISLES.iter().enumerate().skip(n + 1) { assert!(i.middle().distance(j.middle()) > (i.span() + j.span()) / 2.0 + 400.0, "{} by {}", i.name, j.name); let _ = m; }
        // clear of the Great Wall, and all of its land inside its own ground
        for k in 0..64 {
            let d = Vec2::from_angle(k as f32 / 64.0 * std::f32::consts::TAU);
            assert!(crate::isles::wall_height(i.middle() + d * i.span() * 0.62) < -15.0, "{} under the Wall", i.name);
            let e = d / d.abs().max_element() * (i.span() * 0.5 - 2.0) + i.mid();
            assert!(i.inland(e) < -6.0, "{} runs off its own edge at {e}: {}", i.name, i.inland(e));
        }
        assert!(crate::sail::inside(i.middle() - Vec2::Y * (i.span() * 0.5 + 350.0)), "{} is past the edge of the map", i.name);
    }
}

#[test]
fn the_outer_isles_have_a_supper_and_an_eye_to_find() {
    let (mut g, _) = new();
    // over the humped bridge to the teahouse, dry-shod
    ferry(&mut g, crate::outer::CANEBRAKE);
    let m = ISLES[crate::outer::CANEBRAKE].at();
    put(&mut g, (m + Vec2::new(0.0, -8.0)).extend(Land::new(crate::outer::CANEBRAKE).at(Vec2::new(0.0, -8.0)) + 1.2));
    wait(&mut g, 0.4);
    walk(&mut g, &[m + Vec2::new(0.0, 6.0), m + Vec2::new(0.0, 22.0), m + Vec2::new(0.0, 38.0), m + Vec2::new(0.0, 45.0)], 1.2);
    assert!(!play(&g).swimming && (at(&g).z - 0.9 - DECK).abs() < 0.5, "in the teahouse: {:?}", at(&g));
    for (part, flag) in [("updrift", "feast"), ("bung", "cider"), ("kilner", "bowl"), ("queenie", "honey"), ("steep", "tea"), ("updrift", "feast_done"), ("mossback", "eye"), ("finders", "eye_got"), ("mossback", "eye_done")] {
        visit(&mut g, local(part));
        assert!(has(&g, flag), "{part}");
    }
    assert!(done(&g, "feast") && done(&g, "eye") && play(&g).story.coins == 320, "{}", play(&g).story.coins);
}

/// Not a test: where there's room on each isle for something new (`cargo test survey -- --ignored --nocapture`).
#[test]
fn every_base_and_camp_can_be_walked_into_and_the_wrecks_climbed() {
    use crate::camps::{decks, What, SPOTS};
    let (mut g, _) = new();
    let mut bad = vec![];
    let mut tell = |what: String, done: Result<(), Box<dyn std::any::Any + Send>>| if done.is_err() { bad.push(what) };
    for s in &SPOTS {
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ferry(&mut g, s.isle);
        let (l, home) = (Land::new(s.isle), ISLES[s.isle].at());
        let q = |x: f32, y: f32| s.at + Vec2::from_angle(s.turn).rotate(Vec2::new(x, y));
        let inside = if matches!(s.what, What::Bandits | What::Den) { q(0.6, -s.r * 0.34) } else { q(0.0, -s.r * 0.42) };
        let from = s.from.truncate();
        put(&mut g, (from + home).extend(l.at(from) + 1.2));
        wait(&mut g, 0.4);
        walk(&mut g, &[q(0.0, -s.r - 1.0) + home, q(0.0, -s.r * 0.6) + home, inside + home], 1.2);
        assert!((at(&g).z - 0.9 - s.z).abs() < 0.8, "into the {:?} on {}: {:?}", s.what, ISLES[s.isle].name, at(&g));
        }));
        tell(format!("the {:?} on {}", s.what, ISLES[s.isle].name), done);
    }
    // Flotsam: off the pier, along to the great ship, and up the planks onto each of them
    ferry(&mut g, 34);
    let home = ISLES[34].at();
    walk(&mut g, &[Vec2::new(0.0, -100.0) + home, Vec2::new(0.0, -20.0) + home, Vec2::new(0.0, 8.0) + home], 1.2);
    for (k, (foot, side, on, deck)) in decks().into_iter().enumerate() {
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        put(&mut g, (foot + home).extend(DECK + 1.2));
        wait(&mut g, 0.4);
        walk(&mut g, &[side + home, on + home], 0.9);
        assert!((at(&g).z - 0.9 - deck).abs() < 0.8, "aboard hulk {k}: {:?}, not {deck}", at(&g));
        }));
        tell(format!("hulk {k}"), done);
    }
    assert!(bad.is_empty(), "can't be got to: {bad:?}");
    // and it stays where it is
    let before = at(&g);
    wait(&mut g, 5.0);
    assert!(at(&g).distance(before) < 0.05);
}

#[test]
#[ignore]
fn survey() {
    for n in 0..ISLES.len() {
        if n == 5 || n == 15 || n == 18 { continue }
        let l = Land::new(n);
        let p = crate::settle::settle(&l);
        let cell = |q: Vec2| ((q.x / 4.0).floor() as i32, (q.y / 4.0).floor() as i32);
        let full: std::collections::HashSet<(i32, i32)> = p.solid_parts().0.iter().filter(|v| v.z > l.at(v.truncate()) - 0.5).map(|v| cell(v.truncate())).chain(p.falls.iter().flat_map(|f| f.0.vertices.iter().map(|v| cell(Vec2::new(v.pos[0], v.pos[1]))))).collect();
        for (what, r, most) in [("base", 36.0f32, 9.0f32), ("camp", 17.0, 7.0)] {
            let mut out: Vec<(f32, Vec2, f32)> = Vec::new();
            let half = ISLES[n].size as i32 / 2;
            for x in (-half..half).step_by(6) { for y in (-half..half).step_by(6) {
                let q = Vec2::new(x as f32, y as f32);
                if l.inland(q) < r * 0.9 || l.road(q).0 < r + 2.0 || l.plot(q) < r { continue }
                let ring: Vec<f32> = (0..24).map(|k| l.at(q + Vec2::from_angle(k as f32 * 0.2618) * r * if k % 2 == 0 { 1.0 } else { 0.5 })).collect();
                let (lo, hi) = (ring.iter().cloned().fold(f32::MAX, f32::min), ring.iter().cloned().fold(f32::MIN, f32::max));
                if hi - lo > most || lo < 1.6 { continue }
                let mut hit = 0;
                let c = (r / 4.0) as i32;
                let m = cell(q);
                for i in -c..=c { for j in -c..=c { if i * i + j * j <= c * c && full.contains(&(m.0 + i, m.1 + j)) { hit += 1 } } }
                // (a tree or two can go; a house can't)
                let road = l.road(q).0;
                out.push((hit as f32 * 1.4 + (hi - lo) * 2.0 + road * 0.06, q, (hi + lo) / 2.0));
            } }
            out.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut kept: Vec<(f32, Vec2, f32)> = Vec::new();
            for o in out { if kept.iter().all(|k| k.1.distance(o.1) > r * 2.0) { kept.push(o) } if kept.len() == 4 { break } }
            println!("{n} {} {what}: {}", ISLES[n].name, kept.iter().map(|k| format!("({:.0},{:.0}) z{:.1} s{:.0}", k.1.x, k.1.y, k.2, k.0)).collect::<Vec<_>>().join("  "));
        }
    }
}

/// Not a test: writes every surface's picture out to look at (`cargo test pictures_out -- --ignored`).
#[test]
#[ignore]
fn pictures_out() {
    let p = hearth_game::town::Pictures::make(512);
    std::fs::create_dir_all("/tmp/pics").unwrap();
    for (s, d) in p.pictures { image::save_buffer(format!("/tmp/pics/{s:?}.png"), &d, 512, 512, image::ColorType::Rgba8).unwrap() }
}

/// Not a test: works out the roads and hamlets of the land behind (`cargo test wild_sites -- --ignored --nocapture`).
#[test]
#[ignore]
fn wild_sites() {
    // (one isle's alone: ONLY=66)
    if let Ok(n) = std::env::var("ONLY") { println!("SITE {}", crate::wilds::sites(n.parse().unwrap())); return }
    let mut out = String::new();
    let mut n = 0;
    for i in 0..ISLES.len() { let s = crate::wilds::sites(i); if !s.is_empty() { n += 1; out += &s } }
    std::fs::write("src/wilds_sites.rs", format!("// (worked out by the `wild_sites` test)\nconst fn v(x: f32, y: f32, z: f32) -> Vec3 {{ Vec3::new(x, y, z) }}\npub static WILDS: [Wild; {n}] = [\n{out}];\n")).unwrap();
}

#[test]
fn the_roads_into_the_hills_are_clear_and_can_be_walked() {
    let (mut g, _) = new();
    let mut bad = vec![];
    let only = std::env::var("ONLY").ok().map(|v| v.parse::<usize>().unwrap());
    for w in crate::wilds::WILDS.iter().filter(|w| only.is_none_or(|n| n == w.isle)) {
        let (i, l) = (&ISLES[w.isle], Land::new(w.isle));
        ferry(&mut g, w.isle);
        assert!(!w.roads.is_empty() && !w.hamlets.is_empty(), "{} has nowhere to go", i.name);
        for (r, line) in w.roads.iter().enumerate() {
            for s in line.windows(2) {
                let (a, b) = (l.on(s[0].truncate()), l.on(s[1].truncate()));
                let n = (a.distance(b) / 2.0).ceil() as i32;
                for k in 0..n {
                    let (p, q) = (l.on(a.lerp(b, k as f32 / n as f32).truncate()), l.on(a.lerp(b, (k + 1) as f32 / n as f32).truncate()));
                    let steep = (q.z - p.z).abs() / p.truncate().distance(q.truncate());
                    if steep > 1.08 || p.z < 0.5 { bad.push(format!("{} road {r} at {p:?}: slope {steep:.2}", i.name)) }
                    let at = i.at().extend(1.3);
                    let d = q - p;
                    // (not in a hamlet or on the first isle, where there's a well or a mill or somebody's stall to walk round)
                    if i.core(p.truncate()) > -20.0 { continue }
                    if w.hamlets.iter().chain([&w.tower, &w.ruin]).any(|h| h.truncate().distance(p.truncate()) < 26.0) { continue }
                    if let Some(h) = g.physics.ray_hit(p + at, d.normalize(), d.length(), &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)) { bad.push(format!("{} road {r} at {p:?}: something {:.1} m on", i.name, h.distance)) }
                }
            }
        }
        // and up the last of the way to the first hamlet on foot
        let line = w.roads[0];
        let from = line.len().saturating_sub(5);
        put(&mut g, (line[from].truncate() + i.at()).extend(l.at(line[from].truncate()) + 1.2));
        wait(&mut g, 0.4);
        let to: Vec<Vec2> = line[from + 1..line.len() - 1].iter().map(|p| p.truncate() + i.at()).collect();
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| walk(&mut g, &to, 1.5))).is_err() { bad.push(format!("{}: can't walk to the first hamlet", i.name)) }
    }
    assert!(bad.is_empty(), "{} places:\n{}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

/// Nothing solid that isn't a number, or that's nowhere near its isle: one such corner and rays go astray all round it.
#[test]
fn whats_solid_is_all_there() {
    // (the North Sea's floes lie a good way out)
    for n in 0..ISLES.len() {
        let l = Land::new(n);
        let p = crate::place::Place::new(&l);
        let (v, t) = p.solid_parts();
        let bad = v.iter().filter(|v| !v.is_finite() || (v.truncate() - ISLES[n].mid()).abs().max_element() > ISLES[n].span() * 0.5 + if n >= crate::frost::FROST { 420.0 } else { 80.0 } || v.z.abs() > 900.0).take(3).collect::<Vec<_>>();
        println!("SOL {} {} corners {} triangles", ISLES[n].name, v.len(), t.len());
        assert!(bad.is_empty() || matches!(n, 5 | 15), "{}: {bad:?}", ISLES[n].name);
    }
}

/// All of every isle's first ground, and all of its new land with sea round it, is inside the square it's measured on.
#[test]
fn no_isle_runs_off_its_own_ground() {
    for i in ISLES.iter().filter(|i| i.wild().is_some()) {
        for k in 0..400 {
            let a = k as f32 / 100.0;
            let e = [Vec2::new(a % 1.0 - 0.5, -0.5), Vec2::new(a % 1.0 - 0.5, 0.5), Vec2::new(-0.5, a % 1.0 - 0.5), Vec2::new(0.5, a % 1.0 - 0.5)][k / 100];
            let q = e * (i.span() - 4.0) + i.mid();
            assert!(i.inland(q) < -4.0, "{} at {q}: {}", i.name, i.inland(q));
            // (the west and east of the first isle don't matter: they're always well inside)
            assert!(i.within(Vec2::new(0.0, -i.size * 0.5)), "{}", i.name);
        }
    }
}

#[test]
fn stairs_never_catch_anybody() {
    let (mut g, _) = new();
    ferry(&mut g, 5);
    let v = |x: f32, y: f32| Vec2::new(x, y) + crate::isles::CONCORD;
    for y in [-4.0f32, -3.1, -2.0, -1.3, 0.0, 0.4, 1.0, 2.2, 3.0, 4.1] {
        let up = 720.0 - g.physics.ray_hit(v(-130.0, y).extend(720.0), -Vec3::Z, 200.0, &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)).unwrap().distance + 1.2;
        put(&mut g, v(-130.0, y).extend(up));
        wait(&mut g, 0.4);
        walk(&mut g, &[v(-90.0, y)], 2.0);
    }
}

#[test]
fn old_boro_walks_the_west_sea_with_a_town_on_his_back() {
    use crate::colossus::{along, back, long, rides, town, Boro, Doing, BELL, DECK, LANDING, SEES, STAGE};
    let solid = !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER);
    // open water all the way round, and his town's not too much for anybody's card
    for k in 0..800 {
        let p = along(long() * k as f32 / 800.0);
        for i in &ISLES { assert!(p.distance(i.middle()) > i.span() * 0.5 + 300.0, "{p} by {}", i.name) }
    }
    let (p, _, _) = town();
    assert!(p.triangles() < 900_000, "{}", p.triangles());
    let (mut g, _) = new();
    let b = |g: &Game| { let b = g.world.resource::<Boro>().unwrap(); (b.at, b.yaw, b.doing) };
    let here = |g: &Game| g.world.resource::<Boro>().unwrap().on(at(g));
    let out = |g: &Game, q: Vec3| g.world.resource::<Boro>().unwrap().out(q);
    // he walks while nobody's by, and everybody on him goes too, and is stood where they were
    let riders: Vec<usize> = (0..crate::story::LOCALS.len()).filter(|n| rides(&crate::story::LOCALS[*n])).collect();
    assert_eq!(riders.len(), 6);
    let (was, _, _) = b(&g);
    wait(&mut g, 240.0);
    assert!(b(&g).0.distance(was) > 1000.0, "{was} to {}", b(&g).0);
    for &n in &riders {
        let l = &crate::story::LOCALS[n];
        let q = g.world.resource::<Boro>().unwrap().on(where_is(play(&g), Who::Local(n as u16)));
        assert!(q.distance(Vec2::from(l.at).extend(l.z.unwrap())) < 0.3, "{}: {q}", l.name);
    }
    // all the way round, and never on land
    g.world.resource_mut::<Boro>().unwrap().seen = None;
    // somebody swimming in front of him: he comes, he lifts them, and they're on his head
    let q = out(&g, Vec3::new(160.0, SEES * 0.7, -0.3));
    put(&mut g, q);
    let (mut t, mut top) = (0.0, 0.0f32);
    while !g.world.resource::<Boro>().unwrap().up && t < 120.0 { g.tick(DT); t += DT; top = top.max(at(&g).z) }
    wait(&mut g, 1.0);
    assert!(here(&g).truncate().distance(LANDING) < 2.0 && (here(&g).z - 0.9 - DECK.2).abs() < 0.4, "{:?} after {t} s", here(&g));
    assert!(top > 215.0 && has(&g, "boro_up") && play(&g).near == Some(Who::Boro(0)), "{top}");
    // everybody stands on something
    for &n in &riders {
        let l = &crate::story::LOCALS[n];
        let q = STAGE + Vec2::from(l.at).extend(l.z.unwrap());
        let hit = g.physics.ray_hit(q + Vec3::new(0.47, 0.013, 1.0), -Vec3::Z, 3.0, &[], solid).unwrap_or_else(|| panic!("nothing under {}", l.name));
        assert!((hit.distance - 1.0).abs() < 0.3, "{}: {}", l.name, hit.distance);
    }
    // on foot, while he walks: across to Old Tusk, down the stair, and the length of the town
    let stroll = |g: &mut Game, points: &[[f32; 2]], near: f32| {
        for p in points {
            let mut left = 60 * 60;
            while here(g).truncate().distance(Vec2::from(*p)) > near {
                let to = out(g, Vec2::from(*p).extend(0.0));
                let d = to.truncate() - at(g).truncate();
                look(g, d);
                key(g, K::KeyW, true);
                g.tick(DT);
                left -= 1;
                assert!(left > 0, "stuck at {:?} on the way to {p:?}", here(g));
            }
        }
        key(g, K::KeyW, false);
        wait(g, 0.4);
    };
    stroll(&mut g, &[[3.0, 157.4]], 0.5);
    talk(&mut g, local("mahout"));
    assert!(has(&g, "boro_done") && done(&g, "walks") && play(&g).story.coins == 100);
    let from = b(&g).0;
    stroll(&mut g, &[[0.0, 150.0], [0.0, 138.0], [0.0, 100.0], [0.0, 60.0], [0.0, 48.0], [-1.0, 20.0], [0.0, -8.0], [-5.0, -26.0], [0.0, -38.0], [0.0, -92.0]], 1.0);
    assert!((here(&g).z - 0.9 - back(0.0, -92.0)).abs() < 0.6, "{:?}", here(&g));
    assert!(b(&g).0.distance(from) > 200.0, "he went on walking: {}", b(&g).0.distance(from));
    // stood still, you stay put on him
    let (q, w0) = (here(&g), at(&g));
    wait(&mut g, 10.0);
    assert!(here(&g).distance(q) < 0.6 && at(&g).distance(w0) > 50.0, "{:?} from {q}", here(&g));
    // a house stops you, and nobody's shut in or out by the rail at the stair
    stroll(&mut g, &[[0.0, -50.0]], 1.0);
    let to = out(&g, Vec3::new(-30.0, -50.0, 0.0)) - at(&g);
    look(&mut g, to.truncate());
    key(&mut g, K::KeyW, true);
    wait(&mut g, 5.0);
    key(&mut g, K::KeyW, false);
    assert!(here(&g).x > -10.5, "{:?}", here(&g));
    // kept up there, and there again
    let text = crate::save::write(&g.world);
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    wait(&mut h, 1.5);
    assert!(here(&h).truncate().distance(LANDING) < 2.0 && (here(&h).z - 0.9 - DECK.2).abs() < 0.4, "{:?}", here(&h));
    // the bell stops him, and sets him off again
    let q = out(&g, (BELL + Vec2::new(1.2, 0.6)).extend(DECK.2 + 1.0));
    put(&mut g, q);
    wait(&mut g, 0.5);
    for stops in [true, false] {
        talk_or(&mut g, Who::Boro(1));
        wait(&mut g, 4.0);
        let was = b(&g).0;
        wait(&mut g, 4.0);
        assert_eq!(b(&g).0.distance(was) < 0.5, stops);
    }
    // down again: with no ship, he sees you to a pier
    let q = out(&g, LANDING.extend(DECK.2 + 1.0));
    put(&mut g, q);
    wait(&mut g, 0.5);
    talk_or(&mut g, Who::Boro(0));
    wait(&mut g, 13.0);
    let p = play(&g);
    assert!(!g.world.resource::<Boro>().unwrap().up && at(&g).truncate().distance(p.docks[p.isle].0.truncate()) < 3.0 && at(&g).z < 6.0, "{:?}", at(&g));
    // and off a ship, hove to in front of him, and back aboard her
    let to = { let b = g.world.resource::<Boro>().unwrap(); b.out(Vec3::new(40.0, 420.0, 0.0)) };
    let mut g = { drop(g); let mut g = at_sea(Class::Navigator, 1, [to.x, to.y]); let s = g.world.resource::<Boro>().unwrap().out(Vec3::new(40.0, 420.0, 0.0)); let h = g.world.resource_mut::<Ship>().unwrap().helm.as_mut().unwrap(); (h.at, h.set, h.speed) = (s.truncate(), 0, 0.0); g };
    let mut t = 0.0;
    while !g.world.resource::<Boro>().unwrap().up && t < 120.0 { g.tick(DT); t += DT }
    wait(&mut g, 1.0);
    assert!((here(&g).z - 0.9 - DECK.2).abs() < 0.4 && g.world.resource::<Ship>().unwrap().helm.is_none(), "{:?} after {t}", here(&g));
    wait(&mut g, 60.0);
    talk_or(&mut g, Who::Boro(0));
    wait(&mut g, 12.0);
    assert!(helm(&g).at.distance(b(&g).0) < 420.0, "by him, at the wheel again");
    assert!(!matches!(b(&g).2, Doing::Lowering(_)));
    // over the edge: a long way down, and into the sea
    let q = out(&g, Vec3::new(90.0, -20.0, 162.0));
    g.world.resource_mut::<Ship>().unwrap().helm = None;
    put(&mut g, q);
    wait(&mut g, 14.0);
    assert!(at(&g).z < 3.0 && at(&g).z > -6.0 && !g.world.resource::<Boro>().unwrap().up, "{:?}", at(&g));
}

#[test]
fn only_the_meridian_goes_through_the_wild_water() {
    use crate::meridian::{level, rides, Doing, Meridian, HELM, LANDING, LIFT, QUAY, STAGE, STOPS};
    let solid = !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER);
    // her stops: open water, each in its own sea, and the last in the middle of the Wild Water
    for (k, (name, p)) in STOPS.iter().enumerate() {
        for i in &ISLES { assert!(p.distance(i.middle()) > i.span() * 0.5 + 900.0, "{name} by {}", i.name) }
        if k < 4 { assert!(crate::isles::sea_of(*p) == k && crate::weather::wild(*p) < 0.01, "{name}") } else { assert!(crate::weather::wild(*p) > 0.9) }
    }
    // north from the East Sea by sail: the calm, and then she's thrown back, every time
    let mut g = at_sea(Class::Navigator, 1, [-3000.0, 9000.0]);
    let set = |g: &mut Game, at: Vec2, yaw: f32, s: u8, speed: f32| { let h = g.world.resource_mut::<Ship>().unwrap().helm.as_mut().unwrap(); (h.at, h.yaw, h.set, h.speed) = (at, yaw, s, speed) };
    let m = |g: &Game| { let m = g.world.resource::<Meridian>().unwrap(); (m.at, m.yaw, m.doing, m.up) };
    let on = |g: &Game| g.world.resource::<Meridian>().unwrap().on(at(g));
    let out = |g: &Game, q: Vec3| g.world.resource::<Meridian>().unwrap().out(q);
    let from = Vec2::new(-3000.0, 11_000.0);
    set(&mut g, from, 0.0, 2, 9.0);
    let (mut most, mut came) = (0.0f32, false);
    for _ in 0..60 * 150 { g.tick(DT); most = most.max(crate::weather::wild(helm(&g).at)); came |= matches!(m(&g).2, Doing::Backing(_)); if came { break } let h = helm(&g); set(&mut g, h.at, h.yaw, 2, h.speed.max(6.0)) }
    assert!(came && m(&g).0.distance(helm(&g).at) < 2200.0, "she's coming: {:?}", m(&g));
    for _ in 0..60 * 90 { let (q, a) = (helm(&g).at, helm(&g).yaw); set(&mut g, q, a, 2, 7.0); g.tick(DT); most = most.max(crate::weather::wild(helm(&g).at)); if matches!(m(&g).2, Doing::Lying(_)) { break } }
    assert!(most < 0.7, "{most}");
    // she's backed up; in through the stern doors
    let mut t = 0.0;
    while !matches!(m(&g).2, Doing::Lying(_)) && t < 120.0 { let (q, a) = (helm(&g).at, helm(&g).yaw); set(&mut g, q, a, 0, 0.0); g.tick(DT); t += DT }
    assert!(matches!(m(&g).2, Doing::Lying(_)), "{:?}", m(&g));
    let (q, a) = (out(&g, Vec3::new(0.0, -420.0, 0.0)).truncate(), m(&g).1);
    set(&mut g, q, a, 1, 6.0);
    let mut t = 0.0;
    while !m(&g).3 && t < 60.0 { let a = m(&g).1; let q = helm(&g).at; set(&mut g, q, a, 1, 6.0); g.tick(DT); t += DT }
    wait(&mut g, 1.0);
    assert!(m(&g).3 && on(&g).truncate().distance(LANDING) < 1.5 && (on(&g).z - 0.9 - QUAY).abs() < 0.3, "on her quay: {:?}", on(&g));
    assert!(has(&g, "mer_up") && g.world.resource::<Ship>().unwrap().helm.is_none());
    // everybody aboard stands on something
    for l in crate::story::LOCALS.iter().filter(|l| rides(l)) {
        let hit = g.physics.ray_hit(crate::meridian::stage_of(l) + Vec3::new(0.47, 0.013, 1.0), -Vec3::Z, 3.0, &[], solid).unwrap_or_else(|| panic!("nothing under {}", l.name));
        assert!((hit.distance - 1.0).abs() < 0.3, "{}: {}", l.name, hit.distance);
    }
    // along the quay to the lift, up, and to the helm
    let stroll = |g: &mut Game, points: &[Vec2], near: f32| {
        for p in points {
            let mut left = 60 * 90;
            while on(g).truncate().distance(*p) > near { let d = (out(g, p.extend(0.0)) - at(g)).truncate(); look(g, d); key(g, K::KeyW, true); g.tick(DT); left -= 1; assert!(left > 0, "stuck at {:?} on the way to {p:?}", on(g)) }
        }
        key(g, K::KeyW, false);
        wait(g, 0.4);
    };
    stroll(&mut g, &[LIFT[0] - Vec2::Y * 1.0], 1.2);
    talk_or(&mut g, Who::Tech(0));
    wait(&mut g, 0.5);
    assert!((on(&g).z - 0.9 - level(LIFT[1].x, LIFT[1].y)).abs() < 0.3, "up on deck: {:?}", on(&g));
    stroll(&mut g, &[Vec2::new(8.0, -130.0), Vec2::new(8.0, -60.0), HELM - Vec2::Y * 2.0], 1.2);
    assert!((on(&g).z - 0.9 - 42.0).abs() < 0.5, "{:?}", on(&g));
    // to the North Sea, walking about on the way
    talk_or(&mut g, Who::Tech(2));
    assert!(play(&g).ferry && play(&g).shuttle);
    tap(&mut g, K::Digit4);
    assert!(matches!(m(&g).2, Doing::Going(_)), "{:?}", play(&g).story.news);
    let (mut wildest, mut fastest, mut was) = (0.0f32, 0.0f32, m(&g).0);
    let mut t = 0.0;
    stroll(&mut g, &[Vec2::new(8.0, -60.0), Vec2::new(8.0, -130.0)], 1.5);
    let stood = on(&g);
    while !matches!(m(&g).2, Doing::Lying(_)) && t < 500.0 { for _ in 0..60 { g.tick(DT) } t += 1.0; wildest = wildest.max(crate::weather::wild(m(&g).0)); fastest = fastest.max(m(&g).0.distance(was)); was = m(&g).0 }
    assert!(m(&g).0.distance(STOPS[3].1) < 2.0 && wildest > 0.9 && fastest > 100.0, "{:?} in {t} s, {wildest}, {fastest}", m(&g));
    assert!(on(&g).distance(stood) < 1.0, "{:?} from {stood}", on(&g));
    assert!(done(&g, "crossing") && play(&g).story.coins == 100);
    // kept, and there again
    let text = crate::save::write(&g.world);
    let (mut h, _) = new();
    assert!(crate::save::read(&mut h.world, &text));
    wait(&mut h, 1.5);
    assert!(m(&h).3 && on(&h).truncate().distance(LANDING) < 2.0 && m(&h).0.distance(STOPS[3].1) < 2.0, "{:?}", on(&h));
    // out through the stern in her own ship, in the North Sea; and she can sail off
    let q = out(&g, (LANDING - Vec2::Y * 14.0).extend(QUAY + 1.0));
    put(&mut g, q);
    wait(&mut g, 0.4);
    talk_or(&mut g, Who::Tech(3));
    wait(&mut g, 0.5);
    assert!(!m(&g).3 && crate::isles::sea_of(helm(&g).at) == 3);
    let q = helm(&g).at;
    for _ in 0..3 { tap(&mut g, K::KeyW) }
    wait(&mut g, 20.0);
    assert!(helm(&g).at.distance(q) > 60.0, "{:?}", helm(&g));
}

#[test]
fn the_north_sea_has_ice_all_over_it_and_a_ship_can_get_about_in_it() {
    use crate::ice::bergs;
    // bergs out there and nowhere else, clear of every isle and the way in to it
    let all: Vec<_> = (-4..=4).flat_map(|x| (3..9).map(move |y| Vec2::new(x as f32 * 4500.0, y as f32 * 4500.0 + 2000.0))).flat_map(|p| bergs(p, 3200.0)).collect();
    println!("{} bergs (some counted twice)", all.len());
    assert!(all.len() > 250);
    for b in &all {
        assert!(b.at.y > 15200.0);
        for i in &ISLES { assert!(b.at.distance(i.middle()) > i.span() * 0.5 + 400.0 + b.size.x, "{b:?} by {}", i.name) }
    }
    assert!(bergs(Vec2::new(0.0, -2000.0), 5000.0).is_empty() && bergs(Vec2::new(-20000.0, 20000.0), 2000.0).is_empty());
    // from Frostbite to two others and back, by the wheel
    let mut g = with_ship(1);
    g.world.resource_mut::<Play>().unwrap().story.become_a(Class::Navigator);
    ferry(&mut g, crate::frost::FROST);
    g.world.resource_mut::<Ship>().unwrap().lies = Lies::Pier(crate::frost::FROST);
    take_wheel(&mut g);
    for to in [57, 52, 58] { sail_to(&mut g, to); board(&mut g, to); take_wheel(&mut g); println!("at {}", ISLES[to].name) }
}
