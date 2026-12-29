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
    g.world.get::<Transform>(p.captain).unwrap().translation
}

fn put(g: &mut Game, to: Vec3) {
    let c = g.world.resource::<Play>().unwrap().captain;
    g.world.get_mut::<Transform>(c).unwrap().translation = to;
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
    let dock = g.world.resource::<Play>().unwrap().docks[g.world.resource::<Play>().unwrap().isle].0;
    put(g, dock + Vec3::Z);
    wait(g, 0.5);
    talk_or(g, Who::Ferry);
    for _ in 0..to / crate::play::PAGE {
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
    for n in [1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13] {
        ferry(&mut g, n);
        let isle = &crate::isles::ISLES[n];
        let mut way: Vec<Vec2> = isle.roads[0].iter().map(|p| p.truncate() + isle.at).collect();
        if n == 3 { way.push(Vec2::new(0.0, 28.0) + isle.at) }
        if n == 9 { way.extend([[0.0, -104.0], [-5.0, -66.0], [4.0, -30.0], [0.0, 16.0]].map(|p| Vec2::from(p) + isle.at)) }
        // (round the clock in the middle of the square)
        if n == 6 { way.splice(1..3, [Vec2::new(-9.0, -160.0) + isle.at, Vec2::new(-9.0, -140.0) + isle.at]); }
        // (over both bridges, to the Great Bell)
        if n == 11 { way.extend([crate::far::span(0, 1).0, crate::far::span(0, 1).1, (crate::far::SPIRES[1].0 + Vec2::new(18.0, -12.0)).extend(0.0), (crate::far::SPIRES[1].0 + Vec2::new(19.0, 4.0)).extend(0.0), crate::far::span(1, 2).0, crate::far::span(1, 2).1].map(|p| p.truncate() + isle.at)) }
        walk(&mut g, &way, 2.4);
        if n == 11 { assert!((at(&g).z - 0.9 - crate::far::SPIRES[2].2).abs() < 1.5, "across: {:?}", at(&g)) }
        // (and out along the boards to the moot)
        if n == 10 {
            put(&mut g, (isle.at + Vec2::new(0.0, -100.0)).extend(4.6));
            walk(&mut g, &[isle.at + Vec2::new(0.0, -60.0), isle.at + Vec2::new(0.0, 28.0)], 1.5);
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
    for n in 0..crate::isles::ISLES.len() {
        // (only the isle you're on is there to stand on)
        if n > 0 {
            ferry(&mut g, n);
        }
        let there: Vec<(Who, Vec3)> = g.world.resource::<Play>().unwrap().people.iter().map(|q| (q.who, q.at)).filter(|q| crate::isles::nearest(q.1.truncate()) == n).collect();
        assert!(!there.is_empty(), "nobody on isle {n}");
        for (who, at) in there {
            let hit = g.physics.ray_hit(at + Vec3::new(0.45, 0.0, 1.0), -Vec3::Z, 3.0, &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)).unwrap_or_else(|| panic!("no ground under {who:?} at {at:?}"));
            assert!((hit.distance - 1.0).abs() < 0.3, "{who:?} is {} off the ground", hit.distance - 1.0);
        }
    }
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
        assert_eq!((dry, wet), match folk(n) { Folk::Humans => (true, false), Folk::FishFolk => (false, true), Folk::Both => (true, true) }, "isle {n}: {kin:?}");
        kinds.extend(kin);
    }
    assert_eq!(kinds.len(), 7, "people, and six kinds of fish folk");
}

#[test]
fn everybody_has_something_to_say() {
    for n in 0..crate::story::LOCALS.len() {
        let mut s = crate::story::Story::new();
        s.start(Who::Local(n as u8));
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
        put(g, to + d.extend(1.05));
        wait(g, 0.3);
        if close(g) && (at(g).z - 0.9 - to.z).abs() < 0.6 { break }
    }
    talk(g, who);
    wait(g, 0.1);
}

fn local(part: &str) -> Who {
    Who::Local(crate::story::LOCALS.iter().position(|l| l.part == part).unwrap() as u8)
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
        let (mut g, _) = new();
        let s = g.world.resource_mut::<crate::ship::Ship>().unwrap();
        (s.owned, s.design.0[0]) = (true, hull);
        for n in 0..crate::isles::ISLES.len() {
            if n > 0 { ferry(&mut g, n) }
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
            let hit = g.physics.ray_hit(t + Vec3::Z * 9.0, -Vec3::Z, 20.0, &[], !hearth_physics::layers::bit(hearth_physics::layers::TRIGGER)).unwrap();
            assert!((hit.distance - 9.0).abs() < 0.3, "isle {n}, {t:?}: {}", hit.distance - 9.0);
        }
    }
}
