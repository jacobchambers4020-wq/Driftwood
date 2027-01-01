//! What stands on the isles round Driftwood: Gullrest's light, Ashmouth under the volcano, the walk of lanterns in the
//! lagoon, Mossport and its temple (the outer isles are in far.rs), and High Concord, the World Government's citadel on the Great Wall.

use crate::isles::{Kind, FOOT, LIP, QUAY, STAIR, TERRACE, TOP};
use crate::craft::Craft;
use crate::land::{fbm, hash, Land};
use crate::place::{Place, DECK};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{self, Builder, Building, Surface};
use hearth_game::{crag, grand::harbor, landmarks};
use hearth_render::Vertex;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub fn settle(land: &Land) -> Place {
    let mut p = Place::default();
    pier(&mut p, land);
    match land.isle.kind {
        Kind::Gullrest => gullrest(&mut p, land),
        Kind::Cinder => cinder(&mut p, land),
        Kind::Lantern => lantern(&mut p, land),
        Kind::Greenmantle => greenmantle(&mut p, land),
        Kind::Concord => concord(&mut p, land),
        Kind::Halcyon => halcyon(&mut p, land),
        Kind::Downs => downs(&mut p, land),
        Kind::Sawtooth => sawtooth(&mut p, land),
        Kind::Tangle => tangle(&mut p, land),
        Kind::Hollow => crate::far::hollow(&mut p, land),
        Kind::Bells => crate::far::bells(&mut p, land),
        Kind::Brine => crate::far::brinefield(&mut p, land),
        Kind::Ribs => crate::far::ribhaven(&mut p, land),
        Kind::Cutlass => crate::more::cutlass(&mut p, land),
        Kind::Shellback => crate::more::shellback(&mut p, land),
        Kind::Petal => crate::more::petalmere(&mut p, land),
        Kind::Caps => crate::more::capstead(&mut p, land),
        Kind::Peaks => crate::sky::sky_peak(&mut p, land),
        Kind::Spires | Kind::Glass | Kind::Steam | Kind::Cane | Kind::Statue | Kind::Honey | Kind::Loft | Kind::Autumn | Kind::Magpie => crate::outer::build(&mut p, land),
        Kind::Kites | Kind::Nests | Kind::Copper | Kind::Drums | Kind::Thistle | Kind::Thunder => crate::south::build(&mut p, land),
        Kind::Wrecks => crate::camps::flotsam(&mut p, land),
        Kind::Doom => crate::doom::build(&mut p, land),
        Kind::Arena => crate::arena::build(&mut p, land),
        Kind::Humps | Kind::Mesa | Kind::Needles | Kind::Paw | Kind::Grove | Kind::Azure | Kind::Pots | Kind::Kings => crate::west::build(&mut p, land),
        Kind::Driftwood => {}
    }
    if land.isle.kind != Kind::Driftwood { crate::camps::build(&mut p, land) }
    crate::wilds::build(&mut p, land);
    p
}

pub fn set(at: Vec3, turn: f32) -> Mat4 {
    Mat4::from_rotation_translation(Quat::from_rotation_z(turn), at)
}

pub fn on(land: &Land, x: f32, y: f32, turn: f32) -> Mat4 {
    set(land.on(Vec2::new(x, y)), turn)
}

/// The turn that points a house's front (its -y side) from one place to another.
pub fn facing(from: Vec2, to: Vec2) -> f32 {
    let d = to - from;
    d.y.atan2(d.x) + FRAC_PI_2
}

/// The pier: planks on posts, from where the beach goes under. Straight out, the way the isle says.
fn pier(p: &mut Place, land: &Land) {
    let (from, way, long) = land.isle.pier;
    let start = (0..240).map(|k| k as f32 * 0.5).find(|d| land.at(from + way * *d) < DECK - 0.12).unwrap_or(0.0) - 1.5;
    let foot = from + way * start;
    // built running along -y, then turned
    let frame = Mat4::from_rotation_translation(Quat::from_rotation_z(facing(Vec2::ZERO, way)), foot.extend(0.0));
    let great = land.isle.kind == Kind::Concord;
    let half = if great { 5.0 } else { 1.6 };
    let mut b = Builder::new();
    if great {
        // the navy's mole: stone all the way down
        b.boxa(Surface::Stone, Vec3::new(-half, -long, -24.0), Vec3::new(half, 6.0, DECK));
        b.boxa(Surface::PaleStone, Vec3::new(-half - 0.3, -long - 0.3, DECK - 0.5), Vec3::new(half + 0.3, 6.0, DECK + 0.02));
        for k in 0..(long / 9.0) as i32 {
            for s in [-1.0f32, 1.0] {
                b.cyl(Surface::Iron, Vec3::new(s * (half - 0.5), -4.0 - k as f32 * 9.0, DECK), 0.22, 0.7, 8, true);
            }
        }
    } else {
        let mut y = 0.0;
        while y > -long {
            let k = hash((y * 7.0) as i32, 3, 5);
            b.boxa(Surface::Timber, Vec3::new(-half - k * 0.12, y - 0.215, DECK - 0.13), Vec3::new(half + k * 0.1, y + 0.215, DECK - 0.012 * k));
            y -= 0.45;
        }
        let mut y = -3.0;
        while y > -long - 0.5 {
            for x in [-half, half] {
                b.cyl(Surface::Timber, Vec3::new(x, y, -12.0), 0.16, 12.0 + DECK + 0.7, 8, true);
            }
            b.boxa(Surface::Timber, Vec3::new(-half, y - 0.12, DECK - 0.4), Vec3::new(half, y + 0.12, DECK - 0.13));
            y -= 5.0;
        }
        for (x, y, s) in [(1.0f32, -long * 0.55, 0.75f32), (-1.0, -long * 0.8, 0.85)] {
            crate_box(&mut b, Vec3::new(x, y, DECK + s / 2.0), s, y);
        }
    }
    p.add(b.finish(), frame, true);
    let stand = foot + way * (long * 0.45);
    p.pier = (start, start + long);
    p.landing = (stand.extend(DECK), crate::play::heading(-way));
}

pub fn crate_box(b: &mut Builder, c: Vec3, s: f32, turn: f32) {
    let q = Quat::from_rotation_z(turn);
    b.boxr(Surface::Door, c, Vec3::splat(s), q);
    for e in [-1.0f32, 1.0] {
        b.boxr(Surface::Timber, c + Vec3::Z * e * s * 0.44, Vec3::new(s * 1.04, s * 1.04, s * 0.12), q);
    }
}

pub fn barrel(b: &mut Builder, c: Vec3) {
    b.cyl(Surface::Door, c, 0.34, 0.92, 12, true);
    for z in [0.12f32, 0.68] {
        b.cyl(Surface::Iron, c + Vec3::Z * z, 0.355, 0.07, 12, false);
    }
}

/// Boats lying at the isle's pier: how far out, which side, turned how much.
pub fn boats(p: &mut Place, land: &Land, list: &[(f32, f32, f32, f32)]) {
    let (from, way, _) = land.isle.pier;
    let side = Vec2::new(-way.y, way.x);
    let foot = from + way * p.pier.0;
    // (that side of the pier's kept clear for the captain's own ship)
    for (k, &(out, off, turn, long)) in list.iter().enumerate().filter(|b| b.1 .1 > 0.0) {
        p.float(if long < 6.9 { Craft::Dory(k + land.isle.size as usize / 20) } else { Craft::Smack(k + land.isle.size as usize / 20) }, set((foot + way * out + side * off).extend(0.0), way.y.atan2(way.x) + turn), long);
    }
}

/// Rocks: some in the shallows, some where it's steep.
pub fn rocks(p: &mut Place, land: &Land, s: Surface, tries: i32, big: f32) {
    let mut b = Builder::new();
    let mut seed = 77u64 + land.isle.points as u64;
    for i in 0..tries {
        let q = (Vec2::new(hash(i, 1, 90), hash(i, 2, 90)) - 0.5) * land.isle.size * 0.92;
        let (d, k) = (land.inland(q), hash(i, 3, 90));
        let shallows = (-24.0..-2.0).contains(&d) && k < 0.17;
        let foot = d > 0.0 && land.slope(q).length() > 0.5 && k < 0.22;
        let pier = land.isle.pier;
        let clear = (q - pier.0).dot(pier.1) > -10.0 && (q - pier.0).perp_dot(pier.1).abs() < 26.0;
        if (shallows || foot) && !clear && land.plot(q) > 5.0 && land.road(q).0 > 5.0 {
            let s0 = (0.6 + hash(i, 4, 90) * 2.0) * big;
            let low = (0..8).map(|k| land.at(q + Vec2::from_angle(k as f32 * TAU / 8.0) * s0 * 1.15)).fold(f32::MAX, f32::min);
            if land.road(q).0 < 6.0 + s0 * 2.0 {
                continue;
            }
            let size = Vec3::new(s0, s0 * 0.8, s0 * (0.7 + 0.6 * k));
            crag::crag(&mut b, s, &mut seed, q.extend(low.max(-3.0) + size.z * 0.42), size);
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
}

/// What grows: palms by the shore, trees further in. `palms` and `trees`: how thick (0 to 1).
pub fn grow(p: &mut Place, land: &Land, tries: i32, palms: f32, trees: f32, highest: f32) {
    for i in 0..tries {
        let q = (Vec2::new(hash(i, 1, 30), hash(i, 2, 30)) - 0.5) * land.isle.size * 0.92;
        let (d, k) = (land.inland(q), hash(i, 3, 30));
        if d < 5.0 || p.clear.iter().any(|(c, r)| c.distance(q) < *r) || land.road(q).0 < 4.5 || land.plot(q) < 1.0 || land.slope(q).length() > 0.85 || land.isle.kind == Kind::Brine && crate::far::pan(q).is_some() {
            continue;
        }
        let at = land.on(q);
        if at.z > highest || at.z < 1.4 {
            continue;
        }
        let turn = Quat::from_rotation_z(k * 97.0);
        let (lush, shore) = (0.35 + 1.1 * fbm(q / 34.0, 31), 1.0 - ((d - 14.0) / 46.0).clamp(0.0, 1.0));
        if k < palms * shore * lush {
            let tall = 6.5 + hash(i, 4, 30) * 5.0;
            p.palms[i as usize % 3].push(Mat4::from_scale_rotation_translation(Vec3::splat(tall), turn, at - Vec3::Z * 0.2));
            p.post(at - Vec3::Z * 0.3, 0.24, 3.5);
        } else if hash(i, 6, 30) < trees * (1.0 - shore) * lush {
            let tall = 9.0 + hash(i, 4, 30) * 9.0;
            p.trees.push(Mat4::from_scale_rotation_translation(Vec3::new(tall * 1.05, tall * 1.05, tall), turn, at - Vec3::Z * 0.4));
            p.post(at - Vec3::Z * 0.4, 0.42, 4.0);
        } else if hash(i, 7, 30) < 0.16 && d > 12.0 {
            p.bushes.push(Mat4::from_scale_rotation_translation(Vec3::splat(0.7 + hash(i, 5, 30) * 0.9), turn, at - Vec3::Z * 0.12));
        }
    }
}

/// What makes a square lived in: stalls, lamps, a washing line, a signpost, crates and barrels. `r`: how far out it all stands.
pub fn village(p: &mut Place, land: &Land, mid: Vec2, r: f32) {
    let mut b = Builder::new();
    let free = |q: Vec2| land.road(q).0 > 2.6;
    // market stalls, open to the middle
    for (k, a) in [2.45f32, 0.72].into_iter().enumerate() {
        let q0 = mid + Vec2::from_angle(a) * (r - 3.5);
        if !free(q0) { continue }
        let c = land.on(q0);
        let q = Quat::from_rotation_z(facing(q0, mid));
        let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
        for (x, y, h) in [(-1.3f32, -0.8f32, 2.15f32), (1.3, -0.8, 2.15), (-1.3, 0.8, 2.6), (1.3, 0.8, 2.6)] {
            b.boxr(Surface::Timber, at(x, y, h / 2.0 - 0.1), Vec3::new(0.09, 0.09, h + 0.2), q);
        }
        b.boxr(Surface::Awning, at(0.0, -0.1, 2.42), Vec3::new(3.0, 2.3, 0.04), q * Quat::from_rotation_x(0.26));
        b.boxr(Surface::Door, at(0.0, -0.55, 0.86), Vec3::new(2.6, 0.85, 0.07), q);
        b.boxr(Surface::Door, at(0.0, -0.93, 0.42), Vec3::new(2.6, 0.05, 0.84), q);
        // what's for sale: fruit in trays, bottles, cloth
        for i in 0..4 {
            let x = -0.98 + i as f32 * 0.65;
            b.boxr(Surface::Timber, at(x, -0.55, 0.94), Vec3::new(0.56, 0.66, 0.10), q);
            for j in 0..6 {
                let (dx, dy) = ((j % 3) as f32 * 0.17 - 0.17, (j / 3) as f32 * 0.24 - 0.12);
                let s = [Surface::Terracotta, Surface::Thatch, Surface::Leaf, Surface::Gold][(i + k) % 4];
                b.boxr(s, at(x + dx, -0.55 + dy, 1.05), Vec3::splat(0.12), q * Quat::from_rotation_z(j as f32) * Quat::from_rotation_x(0.6));
            }
        }
        for (x, y) in [(1.9f32, 0.3f32), (2.2, -0.4)] {
            barrel(&mut b, land.on((at(x, y, 0.0)).truncate()));
        }
        let e = land.on(at(-2.0, 0.2, 0.0).truncate());
        crate_box(&mut b, e + Vec3::Z * 0.35, 0.7, 0.4);
        crate_box(&mut b, e + Vec3::new(0.1, 0.1, 0.95), 0.5, 1.1);
    }
    // lamps
    for k in 0..6 {
        let q0 = mid + Vec2::from_angle(k as f32 / 6.0 * TAU + 0.35) * (r - 1.0);
        if !free(q0) { continue }
        let c = land.on(q0);
        b.boxa(Surface::Stone, c + Vec3::new(-0.2, -0.2, -0.3), c + Vec3::new(0.2, 0.2, 0.25));
        b.cyl(Surface::Timber, c, 0.07, 2.7, 8, true);
        b.boxa(Surface::Iron, c + Vec3::new(-0.16, -0.16, 2.68), c + Vec3::new(0.16, 0.16, 2.74));
        b.boxa(Surface::LitGlass, c + Vec3::new(-0.12, -0.12, 2.74), c + Vec3::new(0.12, 0.12, 3.06));
        b.cone(Surface::Iron, c + Vec3::Z * 3.06, 0.24, 0.2, 8);
    }
    // a washing line between two posts
    let q0 = mid + Vec2::from_angle(3.5) * (r + 1.5);
    if free(q0) {
        let c = land.on(q0);
        for s in [-1.0f32, 1.0] {
            b.boxa(Surface::Timber, c + Vec3::new(s * 2.4 - 0.05, -0.05, -0.3), c + Vec3::new(s * 2.4 + 0.05, 0.05, 2.1));
        }
        b.boxa(Surface::Iron, c + Vec3::new(-2.4, -0.008, 2.0), c + Vec3::new(2.4, 0.008, 2.016));
        for (x, wide, tall, s) in [(-1.7f32, 0.8f32, 1.0f32, Surface::Frame), (-0.7, 0.6, 0.7, Surface::Awning), (0.25, 0.9, 1.1, Surface::Frame), (1.4, 0.7, 0.8, Surface::Shutter)] {
            b.boxr(s, c + Vec3::new(x, 0.0, 2.0 - tall / 2.0), Vec3::new(wide, 0.02, tall), Quat::from_rotation_x(0.06));
        }
    }
    // a signpost by the way in
    let q0 = mid + Vec2::new(3.4, -(r - 2.0));
    let c = land.on(q0);
    b.boxa(Surface::Timber, c + Vec3::new(-0.07, -0.07, -0.3), c + Vec3::new(0.07, 0.07, 2.5));
    for (z, turn, long) in [(2.2f32, 0.3f32, 1.1f32), (1.9, 2.6, 0.95), (1.6, 1.4, 0.9)] {
        let q = Quat::from_rotation_z(turn);
        b.boxr(Surface::Door, c + Vec3::Z * z + q * Vec3::X * long * 0.5, Vec3::new(long, 0.05, 0.22), q);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
}

fn gullrest(p: &mut Place, land: &Land) {
    village(p, land, Vec2::new(0.0, -48.0), 12.0);
    let mid = Vec2::new(0.0, -48.0);
    for (i, (x, y)) in [(-17.0f32, -60.0f32), (-20.0, -42.0), (18.0, -61.0), (20.0, -41.0)].into_iter().enumerate() {
        p.add(landmarks::island_house(7.5 + (i % 2) as f32, 7.0, 51 + i as u64 * 13), on(land, x, y, facing(Vec2::new(x, y), mid)), true);
    }
    for (x, y, turn, s) in [(-32.0f32, -80.0f32, 0.3f32, 7u64), (33.0, -78.0, -0.35, 3), (-46.0, -58.0, 0.8, 5)] {
        p.add(landmarks::stilt_hut(6.0, 5.5, s), on(land, x, y, turn), true);
    }
    // the Old Light
    p.add(landmarks::lighthouse(4), on(land, 10.0, 56.0, 0.0) * Mat4::from_scale(Vec3::splat(1.15)), true);
    p.add(landmarks::island_house(6.5, 6.0, 90), on(land, 1.0, 58.0, facing(Vec2::new(1.0, 58.0), Vec2::new(8.0, 44.0))), true);
    p.seen();
    // racks of drying fish and nets, baskets
    let mut b = Builder::new();
    for (x, y) in [(-9.0f32, -72.0f32), (9.5, -73.0), (11.0, -80.0)] {
        let c = land.on(Vec2::new(x, y));
        for s in [-1.0f32, 1.0] {
            b.boxa(Surface::Timber, c + Vec3::new(s * 2.0 - 0.06, -0.06, -0.2), c + Vec3::new(s * 2.0 + 0.06, 0.06, 2.0));
        }
        for z in [1.1f32, 1.85] {
            b.boxa(Surface::Timber, c + Vec3::new(-2.1, -0.04, z), c + Vec3::new(2.1, 0.04, z + 0.07));
            for k in 0..9 {
                b.boxr(Surface::Frame, c + Vec3::new(-1.7 + k as f32 * 0.42, 0.05, z - 0.20), Vec3::new(0.13, 0.03, 0.36), Quat::from_rotation_y(0.1 * (k % 3) as f32));
            }
        }
    }
    for (x, y) in [(-6.0f32, -66.0f32), (-6.7, -66.6), (6.4, -67.0)] {
        barrel(&mut b, land.on(Vec2::new(x, y)));
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    boats(p, land, &[(12.0, 5.0, 0.1, 6.5), (24.0, -5.2, 3.0, 7.0), (35.0, 5.4, 0.0, 7.5), (-8.0, 17.0, 1.2, 5.5)]);
    rocks(p, land, Surface::Rock, 500, 1.0);
    grow(p, land, 700, 0.30, 0.06, 30.0);
}

fn cinder(p: &mut Place, land: &Land) {
    village(p, land, Vec2::new(0.0, -238.0), 13.0);
    let mid = Vec2::new(0.0, -238.0);
    for (i, (x, y)) in [(-17.0f32, -250.0f32), (-20.0, -231.0), (18.0, -249.0), (19.0, -229.0)].into_iter().enumerate() {
        p.add(landmarks::dwarf_house(8.0, 7.0, 15 + i as u64 * 7), on(land, x, y, facing(Vec2::new(x, y), mid)), true);
    }
    p.add(landmarks::stilt_hut(6.5, 6.0, 6), on(land, -36.0, -268.0, 0.3), true);
    p.add(landmarks::mine_mouth(5), on(land, -74.0, -214.0, facing(Vec2::new(-74.0, -214.0), mid)), true);
    p.add(landmarks::standing_stones(4, 5.0), on(land, 78.0, -205.0, 0.4), true);
    p.seen();
    let mut b = Builder::new();
    // the forge: a roof on posts, a hearth that never goes out
    let c = land.on(Vec2::new(0.5, -221.0));
    for (x, y) in [(-2.6f32, -1.9f32), (2.6, -1.9), (-2.6, 1.9), (2.6, 1.9)] {
        b.boxa(Surface::Timber, c + Vec3::new(x - 0.12, y - 0.12, -0.3), c + Vec3::new(x + 0.12, y + 0.12, 2.9));
    }
    landmarks::hip_roof(&mut b, c, 5.6, 4.2, 2.9, 1.5, 0.5, Surface::Slate);
    b.boxa(Surface::Stone, c + Vec3::new(-1.1, 0.6, -0.2), c + Vec3::new(1.1, 1.7, 0.95));
    b.boxa(Surface::LitGlass, c + Vec3::new(-0.8, 0.75, 0.9), c + Vec3::new(0.8, 1.55, 1.02));
    b.boxa(Surface::Iron, c + Vec3::new(-0.35, -0.75, 0.0), c + Vec3::new(0.35, -0.45, 0.85));
    for (x, y) in [(3.4f32, -0.5f32), (3.6, 0.4), (-3.5, 0.0)] {
        barrel(&mut b, land.on(Vec2::new(0.5 + x, -221.0 + y)));
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.lava = Some((Vec3::new(20.0, 30.0, 119.5), 66.0));
    boats(p, land, &[(16.0, 5.0, 0.1, 7.0), (31.0, -5.4, 3.1, 7.5)]);
    rocks(p, land, Surface::Brick, 1500, 1.5);
    grow(p, land, 1500, 0.10, 0.05, 11.0);
}

fn lantern(p: &mut Place, land: &Land) {
    // the walk: out over the lagoon from the village sand, with huts on both sides of it
    let start = (0..120).map(|k| -140.0 + k as f32 * 0.5).find(|&y| land.at(Vec2::new(0.0, y)) < DECK - 0.15).unwrap_or(-120.0) - 1.5;
    let mut b = Builder::new();
    let mut walk = |a: Vec2, c: Vec2, half: f32| {
        let (d, long) = ((c - a).normalize(), a.distance(c));
        let q = Quat::from_rotation_z(d.y.atan2(d.x) - FRAC_PI_2);
        for k in 0..(long / 0.45) as i32 + 1 {
            let j = hash(k, (a.x + a.y) as i32, 5);
            b.boxr(Surface::Timber, (a + d * k as f32 * 0.45).extend(DECK - 0.065 - 0.01 * j), Vec3::new(half * 2.0 + j * 0.2, 0.43, 0.12), q);
        }
        let side = Vec2::new(d.y, -d.x);
        for k in 0..(long / 5.0) as i32 + 1 {
            for s in [-1.0f32, 1.0] {
                let at = a + d * (k as f32 * 5.0).min(long) + side * half * s;
                let tall = if k % 2 == 0 { 2.6 } else { 0.7 };
                b.cyl(Surface::Timber, at.extend(-5.0), 0.13, 5.0 + DECK + tall, 7, true);
                if k % 2 == 0 {
                    // the lanterns it's named for
                    let c = at.extend(DECK + tall) - (side * s * 0.34).extend(0.12);
                    b.boxr(Surface::Timber, at.extend(DECK + tall - 0.05) - (side * s * 0.17).extend(0.0), Vec3::new(0.45, 0.45, 0.07), q);
                    b.boxr(Surface::LitGlass, c - Vec3::Z * 0.20, Vec3::new(0.24, 0.24, 0.32), q);
                    b.boxr(Surface::Shutter, c, Vec3::new(0.34, 0.34, 0.06), q);
                    b.boxr(Surface::Shutter, c - Vec3::Z * 0.39, Vec3::new(0.30, 0.30, 0.05), q);
                }
            }
        }
    };
    walk(Vec2::new(0.0, start), Vec2::new(0.0, 24.0), 1.7);
    walk(Vec2::new(-46.0, -58.0), Vec2::new(46.0, -58.0), 1.3);
    walk(Vec2::new(-38.0, -14.0), Vec2::new(38.0, -14.0), 1.3);
    // the meeting place at the end
    for k in 0..34 {
        let y = 24.0 + k as f32 * 0.45;
        let half = (7.7f32 * 7.7 - (y - 31.5) * (y - 31.5)).max(0.0).sqrt();
        b.boxa(Surface::Timber, Vec3::new(-half, y - 0.215, DECK - 0.13), Vec3::new(half, y + 0.215, DECK - 0.01));
    }
    for k in 0..8 {
        let c = Vec2::new(0.0, 31.5) + Vec2::from_angle(k as f32 / 8.0 * TAU + 0.39) * 5.6;
        b.cyl(Surface::Timber, c.extend(-5.0), 0.16, 5.0 + DECK + 3.0, 8, true);
    }
    landmarks::hip_roof(&mut b, Vec3::new(0.0, 31.5, DECK), 11.0, 11.0, 3.0, 4.2, 0.9, Surface::Thatch);
    b.boxa(Surface::LitGlass, Vec3::new(-0.4, 31.1, DECK + 2.2), Vec3::new(0.4, 31.9, DECK + 3.1));
    p.add(b.finish(), Mat4::IDENTITY, true);
    // (a hut's floor is a little over a metre up: set so it's level with the walk)
    let hut = |p: &mut Place, x: f32, y: f32, turn: f32, s: u64| p.add(landmarks::stilt_hut(6.6, 6.2, s), set(Vec3::new(x, y, DECK - 1.0), turn), true);
    for (i, x) in [-40.0f32, -28.0, -16.0, 16.0, 28.0, 40.0].into_iter().enumerate() {
        hut(p, x, -58.0 + 2.6, 0.0, 30 + i as u64);
        if i % 2 == 0 { hut(p, x + 4.0, -58.0 - 2.6, PI, 40 + i as u64) }
        if x.abs() < 39.0 { hut(p, x, -14.0 - 2.6, PI, 50 + i as u64) }
        if i % 2 == 1 && x.abs() < 39.0 { hut(p, x, -14.0 + 2.6, 0.0, 60 + i as u64) }
    }
    for (x, y, turn) in [(-13.0f32, -152.0f32, 1.3f32), (14.0, -149.0, -1.3)] {
        p.add(landmarks::stilt_hut(6.5, 6.0, 8), on(land, x, y, turn), true);
    }
    p.seen();
    for (k, (x, y, turn)) in [(-6.0f32, -40.0f32, 0.4f32), (7.0, -30.0, 2.0), (-22.0, 10.0, 1.0), (24.0, 14.0, 2.6), (60.0, -40.0, 0.2), (-52.0, 40.0, 1.8)].into_iter().enumerate() {
        p.float(Craft::Dory(k), set(Vec3::new(x, y, 0.0), turn), 5.5);
    }
    boats(p, land, &[(14.0, 5.0, 0.1, 6.5), (28.0, -5.2, 3.0, 7.0)]);
    // two carved posts either side of the tide gate
    for s in [-1.0f32, 1.0] {
        let c = Vec2::from_angle(-PI / 4.0 + s * 0.19) * 152.0;
        p.add(landmarks::standing_stones(9, 3.0), set(c.extend(land.at(c).max(-2.0) - 0.4), 0.3 * s), true);
    }
    rocks(p, land, Surface::Rock, 420, 0.8);
    grow(p, land, 2600, 0.42, 0.0, 9.0);
}

/// Port Halcyon: streets of tall houses round Clock Square, the docks, the Exchange on its hill, and the Great Light.
fn halcyon(p: &mut Place, land: &Land) {
    let mid = Vec2::new(0.0, -150.0);
    let mut n = 0u64;
    let mut row = |p: &mut Place, c: Vec2, turn: f32| {
        n += 1;
        let mut spec = town::HouseSpec::random(n * 97 + 5);
        spec.width = spec.width.min(10.2);
        spec.depth = spec.depth.min(10.5);
        spec.shop = c.x.abs() < 40.0 && n % 2 == 0;
        spec.slate = false;
        p.add(town::house(&spec), on(land, c.x, c.y, turn), true);
    };
    // three streets across, and a row of warehouses' and merchants' fronts on the docks
    for y in [-191.0f32, -109.0] {
        for s in [-1.0f32, 1.0] {
            for k in 0..5 {
                let x = s * (11.5 + k as f32 * 11.2);
                for (dy, turn) in [(9.4f32, 0.0f32), (-9.4, PI)] {
                    if Vec2::new(x, y + dy).distance(mid) < 76.0 { row(p, Vec2::new(x, y + dy), turn) }
                }
            }
        }
    }
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            let x = s * (30.0 + k as f32 * 11.2);
            row(p, Vec2::new(x, -150.0 + 9.4), 0.0);
            row(p, Vec2::new(x, -150.0 - 9.4), PI);
        }
    }
    village(p, land, mid, 17.0);
    let mut b = Builder::new();
    // the clock: a stone shaft, a face on each side, a pointed roof
    let c = land.on(mid);
    b.boxa(Surface::Stone, c + Vec3::new(-3.4, -3.4, -0.4), c + Vec3::new(3.4, 3.4, 1.0));
    b.boxa(Surface::Stone, c + Vec3::new(-2.3, -2.3, 1.0), c + Vec3::new(2.3, 2.3, 19.0));
    for z in [7.0f32, 13.0, 19.0, 25.0] {
        b.boxa(Surface::Frame, c + Vec3::new(-2.7, -2.7, z - 0.25), c + Vec3::new(2.7, 2.7, z + 0.25));
    }
    b.boxa(Surface::Plaster, c + Vec3::new(-2.5, -2.5, 19.0), c + Vec3::new(2.5, 2.5, 25.0));
    for k in 0..4 {
        let q = Quat::from_rotation_z(k as f32 * FRAC_PI_2);
        let at = |x: f32, z: f32, y: f32| c + q * Vec3::new(x, -2.5 - y, 22.0 + z);
        for j in 0..3 {
            let t = q * Quat::from_rotation_y(j as f32 * PI / 6.0);
            b.boxr(Surface::Gold, at(0.0, 0.0, 0.03), Vec3::new(3.9, 0.12, 3.9), t);
            b.boxr(Surface::Frame, at(0.0, 0.0, 0.08), Vec3::new(3.4, 0.12, 3.4), t);
        }
        b.boxr(Surface::Iron, at(0.35, 0.42, 0.17), Vec3::new(1.2, 0.05, 0.14), q * Quat::from_rotation_y(-0.88));
        b.boxr(Surface::Iron, at(0.0, 0.7, 0.18), Vec3::new(0.10, 0.05, 1.6), q);
        for z in [4.0f32, 10.0, 16.0] {
            b.boxr(Surface::Glass, c + q * Vec3::new(0.0, -2.32, z), Vec3::new(0.7, 0.1, 1.8), q);
        }
    }
    b.cone(Surface::Slate, c + Vec3::Z * 25.2, 4.2, 9.0, 4);
    b.boxa(Surface::Gold, c + Vec3::new(-0.09, -0.09, 34.0), c + Vec3::new(0.09, 0.09, 36.4));
    // the docks' goods
    for k in 0..34 {
        let (x, y) = ((hash(k, 1, 11) - 0.5) * 150.0, -222.0 - hash(k, 2, 11) * 9.0);
        if x.abs() < 9.0 || land.at(Vec2::new(x, y)) < 1.6 { continue }
        let c = land.on(Vec2::new(x, y));
        if k % 3 == 0 { barrel(&mut b, c) } else { crate_box(&mut b, c + Vec3::Z * 0.5, 1.0, k as f32) }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    // up the hill: the Exchange, trees and lamps round its court
    p.add(block(44.0, 20.0, 3), on(land, 0.0, 76.0, 0.0), true);
    let c = land.on(Vec2::new(0.0, 76.0));
    let mut b = Builder::new();
    for k in 0..4 {
        b.boxa(Surface::Stone, c + Vec3::new(-15.0, -20.0 + k as f32 * 0.6, -0.4), c + Vec3::new(15.0, -10.0, 0.22 * (k + 1) as f32));
    }
    for k in 0..8 {
        let at = c + Vec3::new(-12.6 + k as f32 * 3.6, -16.2, 0.8);
        b.boxa(Surface::PaleStone, at + Vec3::new(-0.95, -0.95, 0.0), at + Vec3::new(0.95, 0.95, 0.45));
        b.cyl(Surface::PaleStone, at, 0.66, 9.6, 14, true);
        b.boxa(Surface::PaleStone, at + Vec3::new(-0.95, -0.95, 9.3), at + Vec3::new(0.95, 0.95, 9.8));
    }
    b.boxa(Surface::PaleStone, c + Vec3::new(-14.4, -17.6, 10.6), c + Vec3::new(14.4, -9.8, 12.2));
    // the pediment, with the port's gilded ship's wheel in it
    let m = b.mesh(Surface::PaleStone);
    for (y, n) in [(-17.6f32, Vec3::NEG_Y), (-9.8, Vec3::Y)] {
        let base = m.vertices.len() as u32;
        for (x, z) in [(-14.4f32, 12.2f32), (14.4, 12.2), (0.0, 17.4)] {
            m.vertices.push(Vertex { pos: (c + Vec3::new(x, y, z)).into(), normal: n.into(), uv: [x / 3.0, z / 3.0] });
        }
        m.indices.extend(if y < -10.0 { [base, base + 1, base + 2] } else { [base, base + 2, base + 1] });
    }
    for s in [-1.0f32, 1.0] {
        let lean = (5.2f32).atan2(14.4);
        b.boxr(Surface::Slate, c + Vec3::new(s * 7.3, -13.7, 14.95), Vec3::new(16.2, 8.8, 0.3), Quat::from_rotation_y(s * lean));
    }
    for k in 0..4 {
        b.boxr(Surface::Gold, c + Vec3::new(0.0, -17.7, 14.1), Vec3::new(3.6, 0.16, 0.22), Quat::from_rotation_y(k as f32 * PI / 4.0));
        b.boxr(Surface::Gold, c + Vec3::new(0.0, -17.7, 14.1), Vec3::new(1.9, 0.14, 1.9), Quat::from_rotation_y(k as f32 * PI / 8.0));
    }
    // a lantern tower over the middle
    b.boxa(Surface::PaleStone, c + Vec3::new(-3.6, -3.6, 14.0), c + Vec3::new(3.6, 3.6, 24.5));
    for k in 0..4 {
        let q = Quat::from_rotation_z(k as f32 * FRAC_PI_2);
        b.boxr(Surface::LitGlass, c + q * Vec3::new(0.0, -3.62, 22.2), Vec3::new(2.0, 0.1, 2.8), q);
    }
    b.cone(Surface::Slate, c + Vec3::Z * 24.5, 5.2, 7.5, 8);
    b.boxa(Surface::Gold, c + Vec3::new(-0.1, -0.1, 31.5), c + Vec3::new(0.1, 0.1, 34.0));
    p.add(b.finish(), Mat4::IDENTITY, true);
    village(p, land, Vec2::new(0.0, 40.0), 14.0);
    for (x, y) in [(-34.0f32, 44.0f32), (34.0, 44.0), (-38.0, 66.0), (38.0, 66.0)] {
        p.pines.push(on(land, x, y, x) * Mat4::from_scale(Vec3::splat(11.0)));
    }
    p.add(landmarks::temple(5, 0.8), on(land, -62.0, -150.0, FRAC_PI_2), true);
    // the Great Light on its point, seen from half the sea
    p.add(harbor::great_light(3), on(land, 128.0, -198.0, 0.0), true);
    p.seen();
    // the harbour: a long wall with a crane each side, and everything that's tied up there
    for s in [-1.0f32, 1.0] {
        let y = (0..200).map(|k| -215.0 - k as f32 * 0.5).find(|&y| land.at(Vec2::new(s * 44.0, y)) < 1.0).unwrap_or(-250.0) - 6.0;
        p.add(harbor::sea_wall(Vec3::new(s * 4.0, y, DECK), Vec3::new(s * 84.0, y, DECK), 9.0, 14.0, false), Mat4::IDENTITY, true);
        p.add(harbor::crane(3 + (s > 0.0) as u64), set(Vec3::new(s * 38.0, y, DECK), 0.0), true);
        p.float(if s > 0.0 { Craft::Galleon(2) } else { Craft::Brig(3) }, set(Vec3::new(s * 58.0, y - 12.0, 0.0), if s > 0.0 { 0.0 } else { PI }), 34.0);
        for k in 0..4 {
            p.float(if k % 2 == 0 { Craft::Smack((k as usize + (s > 0.0) as usize) * 3 / 2) } else { Craft::Dory(k as usize) }, set(Vec3::new(s * (14.0 + k as f32 * 5.0), y - 8.0 - (k % 2) as f32 * 3.0, 0.0), 1.4 + k as f32 * 0.1), 6.5);
        }
    }
    p.float(Craft::Galleon(0), set(Vec3::new(-150.0, -330.0, 0.0), 0.7), 42.0);
    rocks(p, land, Surface::Rock, 700, 1.1);
    grow(p, land, 3600, 0.20, 0.34, 70.0);
}

/// Millers' Down: a village green, a farm, barley on the slopes and three windmills along the top.
fn downs(p: &mut Place, land: &Land) {
    let mid = Vec2::new(0.0, -186.0);
    for (i, (x, y)) in [(-20.0f32, -198.0f32), (-22.0, -178.0), (21.0, -199.0), (22.0, -177.0), (-12.0, -164.0)].into_iter().enumerate() {
        p.add(landmarks::cottage(11 + i as u64 * 7), on(land, x, y, facing(Vec2::new(x, y), mid)), true);
    }
    for (k, (x, y)) in [(-104.0f32, 20.0f32), (26.0, 98.0), (132.0, 44.0)].into_iter().enumerate() {
        p.add(landmarks::windmill(3 + k as u64), on(land, x, y, 0.3 - k as f32 * 0.35), true);
    }
    // Barley Farm: the house, a long barn, stacks of hay
    p.add(landmarks::cottage(40), on(land, -66.0, -78.0, 1.2), true);
    p.add(landmarks::longhouse(16.0, 8.0, 7), on(land, -58.0, -95.0, 2.9), true);
    p.seen();
    village(p, land, mid, 12.0);
    let mut b = Builder::new();
    for (k, (x, y)) in [(-47.0f32, -90.0f32), (-44.0, -82.0), (-74.0, -92.0)].into_iter().enumerate() {
        let c = land.on(Vec2::new(x, y));
        b.cyl(Surface::Thatch, c - Vec3::Z * 0.2, 1.9, 2.0, 12, false);
        b.cone(Surface::Thatch, c + Vec3::Z * 1.8, 2.15, 1.7 + k as f32 * 0.2, 12);
    }
    // rail fences beside the road up
    for line in land.isle.roads {
        for s in line.windows(2) {
            let (a, c) = (s[0].truncate(), s[1].truncate());
            let (d, long) = ((c - a).normalize(), a.distance(c));
            let side = Vec2::new(-d.y, d.x) * 4.2;
            for e in [-1.0f32, 1.0] {
                let mut last: Option<Vec3> = None;
                for k in 1..(long / 3.2) as i32 {
                    let q = a + d * k as f32 * 3.2 + side * e;
                    let at = land.on(q);
                    let gap = at.z < 5.0 || land.plot(q) < 3.0 || land.road(q).0 < 3.8;
                    if !gap {
                        b.boxa(Surface::Timber, at + Vec3::new(-0.07, -0.07, -0.3), at + Vec3::new(0.07, 0.07, 1.15));
                        if let Some(l) = last {
                            for z in [0.5f32, 0.95] {
                                b.boxr(Surface::Timber, (l + at) * 0.5 + Vec3::Z * z, Vec3::new(l.distance(at), 0.05, 0.10), Quat::from_rotation_arc(Vec3::X, (at - l).normalize()));
                            }
                        }
                    }
                    last = (!gap).then_some(at);
                }
            }
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    boats(p, land, &[(12.0, 5.0, 0.1, 6.5), (26.0, -5.2, 3.0, 7.0)]);
    rocks(p, land, Surface::Rock, 400, 1.0);
    // hedges along the fields, and a few big trees
    for i in 0..5200 {
        let q = (Vec2::new(hash(i, 1, 35), hash(i, 2, 35)) - 0.5) * 520.0;
        let g = Vec2::new(q.x * 0.96 + q.y * 0.28, q.y * 0.96 - q.x * 0.28) / Vec2::new(58.0, 44.0);
        let edge = (g - g.floor() - 0.5).abs().max_element();
        let at = land.on(q);
        if at.z < 5.0 || edge < 0.478 || land.plot(q) < 3.0 || land.road(q).0 < 6.0 { continue }
        p.bushes.push(set(at - Vec3::Z * 0.1, i as f32) * Mat4::from_scale(Vec3::splat(1.0 + 0.6 * hash(i, 3, 35))));
        if i % 23 == 0 {
            p.trees.push(set(at - Vec3::Z * 0.4, i as f32) * Mat4::from_scale(Vec3::splat(10.0 + hash(i, 4, 35) * 5.0)));
            p.post(at, 0.42, 4.0);
        }
    }
    grow(p, land, 1500, 0.16, 0.03, 8.0);
}

/// Sawtooth: Keelhaul, a village made of wrecks, under a wall of black teeth with more wrecks on them.
fn sawtooth(p: &mut Place, land: &Land) {
    let mid = Vec2::new(0.0, -96.0);
    let mut b = Builder::new();
    let mut seed = 991u64;
    // the Teeth: great spires standing out of the sea, all round but the harbour
    for i in 0..46 {
        let a = i as f32 / 46.0 * TAU + hash(i, 1, 96) * 0.1;
        if a.sin() < -0.72 { continue }
        let q = Vec2::from_angle(a) * (150.0 + 96.0 * hash(i, 2, 96));
        let tall = 14.0 + 40.0 * hash(i, 3, 96).powi(2);
        let wide = tall * (0.22 + 0.12 * hash(i, 4, 96));
        let foot = land.at(q).max(-6.0) - 3.0;
        // (not across the road there is there now)
        if crate::wilds::trodden(land.isle, q) < wide * 3.4 + 6.0 { continue }
        crag::crag(&mut b, Surface::Brick, &mut seed, q.extend(foot + tall * 0.42), Vec3::new(wide, wide * 0.8, tall * 0.62));
        crag::crag(&mut b, Surface::Brick, &mut seed, (q + Vec2::from_angle(a * 7.0) * wide * 1.1).extend(foot + tall * 0.2), Vec3::new(wide * 0.8, wide * 0.7, tall * 0.34));
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    // the village: hulls hauled up the shingle and roofed over
    for (k, (x, y, turn, long)) in [(-21.0f32, -101.0f32, 1.2f32, 19.0f32), (22.0, -99.0, -1.5, 21.0), (-15.0, -78.0, 0.3, 17.0)].into_iter().enumerate() {
        p.add(landmarks::wreck(5 + k as u64 * 4, long), on(land, x, y, turn), true);
        let c = Vec2::new(x, y) + Vec2::from_angle(turn + FRAC_PI_2) * if x < 0.0 { -7.5 } else { -7.5 };
        if land.road(c).0 > 6.0 { p.add(landmarks::stilt_hut(5.6, 5.0, 70 + k as u64), on(land, c.x, c.y, facing(c, mid)), true) }
    }
    p.add(landmarks::timber_tower(6, 11.0), on(land, 14.0, -82.0, 0.3), true);
    // Last Anchor: the warning fire on the top, and a great anchor stood up beside it
    let c = land.on(Vec2::new(-15.0, 32.0));
    let mut b = Builder::new();
    b.cyl(Surface::Brick, c - Vec3::Z * 0.4, 1.5, 1.5, 10, true);
    b.boxa(Surface::LitGlass, c + Vec3::new(-0.75, -0.75, 1.0), c + Vec3::new(0.75, 0.75, 1.55));
    for k in 0..5 {
        b.boxr(Surface::Timber, c + Vec3::Z * 1.5, Vec3::new(0.2, 0.2, 2.0), Quat::from_rotation_z(k as f32 * 1.25) * Quat::from_rotation_x(0.9));
    }
    let a = land.on(Vec2::new(-19.5, 27.0));
    b.boxr(Surface::Iron, a + Vec3::Z * 2.6, Vec3::new(0.36, 0.36, 6.0), Quat::from_rotation_x(0.12));
    b.boxr(Surface::Timber, a + Vec3::new(0.0, -0.3, 4.9), Vec3::new(3.6, 0.34, 0.34), Quat::IDENTITY);
    for s in [-1.0f32, 1.0] {
        b.boxr(Surface::Iron, a + Vec3::new(s * 0.95, 0.25, 0.45), Vec3::new(2.3, 0.4, 0.42), Quat::from_rotation_y(-s * 0.55));
        b.boxr(Surface::Iron, a + Vec3::new(s * 1.9, 0.25, 1.35), Vec3::new(0.9, 0.5, 0.2), Quat::from_rotation_y(s * 0.7));
    }
    // ribs of older ships along the beach
    for i in 0..5 {
        let q = Vec2::new(-52.0 + i as f32 * 27.0 + if i > 1 { 14.0 } else { 0.0 }, -122.0 + hash(i, 1, 97) * 8.0);
        let (c, turn) = (land.on(q), Quat::from_rotation_z(hash(i, 2, 97) * 3.0));
        if land.isle.pier.0.x.abs() + 7.0 > q.x.abs() { continue }
        b.boxr(Surface::Timber, c + Vec3::Z * 0.1, Vec3::new(9.0, 0.35, 0.35), turn);
        for k in 0..6 {
            for s in [-1.0f32, 1.0] {
                let tall = 1.4 + 1.6 * hash(i * 9 + k, (s + 2.0) as i32, 98);
                b.boxr(Surface::Timber, c + turn * Vec3::new(-3.6 + k as f32 * 1.45, s * (0.7 + tall * 0.22), tall * 0.5), Vec3::new(0.2, 0.2, tall), turn * Quat::from_rotation_x(-s * 0.42));
            }
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.seen();
    village(p, land, mid, 12.5);
    // and out on the Teeth, the ones nobody's hauled in
    for (k, (deg, far, turn, long)) in [(18.0f32, 172.0f32, 0.6f32, 24.0f32), (62.0, 186.0, 2.2, 28.0), (118.0, 178.0, 1.2, 22.0), (164.0, 180.0, 2.9, 26.0), (-20.0, 190.0, 1.9, 30.0)].into_iter().enumerate() {
        let q = Vec2::from_angle(deg.to_radians()) * far;
        if crate::wilds::trodden(land.isle, q) < 20.0 { continue }
        p.add(landmarks::wreck(31 + k as u64 * 3, long), set(q.extend(land.at(q).max(-1.6)), turn) * Mat4::from_rotation_x(0.18), true);
    }
    boats(p, land, &[(13.0, 5.0, 0.1, 6.5), (27.0, -5.2, 3.0, 7.0)]);
    rocks(p, land, Surface::Brick, 1500, 1.4);
    grow(p, land, 700, 0.05, 0.05, 14.0);
}

/// Tanglefoot: mangroves standing in the mud on their roots, and a village on legs over the pools.
fn tangle(p: &mut Place, land: &Land) {
    let start = (0..160).map(|k| -152.0 + k as f32 * 0.5).find(|&y| land.at(Vec2::new(0.0, y)) < DECK - 0.15).unwrap_or(-130.0) - 1.5;
    let mut b = Builder::new();
    // the walks: crooked, from hut to hut
    let ways: [&[Vec2]; 3] = [
        &[Vec2::new(0.0, start), Vec2::new(0.0, -104.0), Vec2::new(-5.0, -66.0), Vec2::new(4.0, -30.0), Vec2::new(0.0, 22.0)],
        &[Vec2::new(-4.0, -72.0), Vec2::new(-34.0, -62.0), Vec2::new(-56.0, -40.0)],
        &[Vec2::new(-2.0, -52.0), Vec2::new(30.0, -58.0), Vec2::new(54.0, -36.0)],
    ];
    for way in ways {
        for s in way.windows(2) {
            let (d, long) = ((s[1] - s[0]).normalize(), s[0].distance(s[1]) + 0.8);
            let q = Quat::from_rotation_z(d.y.atan2(d.x) - FRAC_PI_2);
            for k in 0..(long / 0.45) as i32 + 1 {
                let j = hash(k, (s[0].x + s[0].y) as i32, 6);
                b.boxr(Surface::Timber, (s[0] + d * k as f32 * 0.45).extend(DECK - 0.075 - 0.012 * j), Vec3::new(2.5 + j * 0.5, 0.42, 0.12), q * Quat::from_rotation_z((j - 0.5) * 0.10));
            }
            let side = Vec2::new(d.y, -d.x);
            for k in 0..(long / 4.4) as i32 + 1 {
                for e in [-1.0f32, 1.0] {
                    let at = s[0] + d * k as f32 * 4.4 + side * 1.35 * e;
                    let tall = if (k + (e > 0.0) as i32) % 3 == 0 { 2.5 } else { 0.5 };
                    b.cyl(Surface::Timber, at.extend(-4.0), 0.11, 4.0 + DECK + tall, 7, true);
                    if tall > 2.0 {
                        b.boxr(Surface::LitGlass, at.extend(DECK + tall - 0.28) - (side * e * 0.24).extend(0.0), Vec3::new(0.22, 0.22, 0.30), q);
                        b.boxr(Surface::Timber, at.extend(DECK + tall - 0.06) - (side * e * 0.18).extend(0.0), Vec3::new(0.5, 0.3, 0.06), q);
                    }
                }
            }
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    for (i, (x, y, tx, ty)) in [(-13.0f32, -92.0f32, 0.0f32, -92.0f32), (13.0, -88.0, 0.0, -88.0), (-15.0, -56.0, -2.0, -50.0), (-34.0, -50.0, -34.0, -60.0), (-64.0, -34.0, -56.0, -40.0), (31.0, -46.0, 30.0, -56.0), (62.0, -30.0, 54.0, -36.0), (12.0, -14.0, 2.0, -14.0), (-9.0, 4.0, 1.0, 4.0), (0.0, 30.0, 0.0, 20.0)].into_iter().enumerate() {
        p.add(landmarks::stilt_hut(6.2, 5.6, 80 + i as u64), set(Vec3::new(x, y, DECK - 1.0), facing(Vec2::new(x, y), Vec2::new(tx, ty))), true);
    }
    for (x, y, turn) in [(-11.0f32, -160.0f32, 1.3f32), (12.0, -163.0, -1.4)] {
        p.add(landmarks::stilt_hut(6.2, 5.6, 9), on(land, x, y, turn), true);
    }
    p.seen();
    village(p, land, Vec2::new(0.0, -168.0), 10.0);
    for (k, (x, y, turn)) in [(7.0f32, -74.0f32, 0.4f32), (-20.0, -78.0, 2.0), (14.0, 20.0, 1.0), (-18.0, 26.0, 2.6)].into_iter().enumerate() {
        p.float(Craft::Dory(k + 2), set(Vec3::new(x, y, 0.0), turn), 4.8);
    }
    boats(p, land, &[(13.0, 5.0, 0.1, 6.0), (27.0, -5.2, 3.0, 6.5)]);
    // the mangroves: a broad crown on a knot of arching roots
    let mut b = Builder::new();
    for i in 0..5200 {
        let q = (Vec2::new(hash(i, 1, 36), hash(i, 2, 36)) - 0.5) * 520.0;
        let z = land.at(q);
        let near_walk = ways.iter().flat_map(|w| w.windows(2)).any(|s| {
            let t = ((q - s[0]).dot(s[1] - s[0]) / (s[1] - s[0]).length_squared()).clamp(0.0, 1.0);
            q.distance(s[0] + (s[1] - s[0]) * t) < 6.5
        });
        if !(-1.3..2.0).contains(&z) || q.length() > 236.0 || near_walk || land.road(q).0 < 6.0 || land.plot(q) < 3.0 || q.distance(Vec2::new(0.0, 20.0)) < 27.0 || q.x.abs() < 24.0 && q.y < -196.0 || fbm(q / 30.0, 37) < 0.34 + 0.2 * hash(i, 5, 36) {
            continue;
        }
        let tall = 7.0 + 6.0 * hash(i, 3, 36);
        let up = z.max(0.0) + 1.5;
        p.trees.push(set(q.extend(up), i as f32) * Mat4::from_scale(Vec3::new(tall * 1.3, tall * 1.3, tall)));
        p.post(q.extend(z - 0.5), 0.6, 4.0);
        for k in 0..5 {
            let a = Vec2::from_angle(k as f32 * TAU / 5.0 + i as f32);
            let (top, foot) = (q.extend(up + 0.5), (q + a * (1.3 + 0.7 * hash(i, k + 7, 36))).extend(z - 0.5));
            let knee = (top + foot) * 0.5 + a.extend(0.0) * 0.35 + Vec3::Z * 0.45;
            for (s, e) in [(top, knee), (knee, foot)] {
                b.boxr(Surface::Timber, (s + e) * 0.5, Vec3::new(0.13, 0.13, s.distance(e) + 0.08), Quat::from_rotation_arc(Vec3::Z, (e - s).normalize()));
            }
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, false);
    grow(p, land, 900, 0.10, 0.0, 4.0);
}

fn greenmantle(p: &mut Place, land: &Land) {
    village(p, land, Vec2::new(0.0, -205.0), 14.0);
    let mid = Vec2::new(0.0, -205.0);
    for (i, (x, y)) in [(-19.0f32, -219.0f32), (-24.0, -203.0), (-17.0, -186.0), (20.0, -220.0), (24.0, -201.0), (13.0, -181.0)].into_iter().enumerate() {
        p.add(landmarks::island_house(8.5 + (i % 3) as f32 * 0.7, 8.0, 71 + i as u64 * 17), on(land, x, y, facing(Vec2::new(x, y), mid)), true);
    }
    p.add(landmarks::windmill(3), on(land, 52.0, -196.0, 0.5), true);
    p.add(landmarks::stilt_hut(6.5, 6.0, 12), on(land, -44.0, -238.0, 0.4), true);
    // the Drowned King's temple, on its terrace, with a ring of older stones before it
    let t = Vec2::new(-30.0, 104.0);
    p.add(landmarks::island_temple(6, 1.25), set(land.on(t) + Vec3::new(0.0, 0.0, 0.0), 0.0), true);
    p.add(landmarks::standing_stones(12, 8.0), set(land.on(t + Vec2::new(16.0, -20.0)), 0.6), true);
    let mut b = Builder::new();
    for k in 0..12 {
        // the way up to it, between broken columns
        let (y, s) = (t.y - 34.0 + (k / 2) as f32 * 5.2, if k % 2 == 0 { -1.0f32 } else { 1.0 });
        let at = land.on(Vec2::new(t.x + s * 5.0, y));
        let tall = 1.2 + hash(k, 1, 5) * 4.4;
        b.cyl(Surface::Stone, at - Vec3::Z * 0.4, 0.62, tall + 0.4, 10, true);
        b.boxa(Surface::Stone, at + Vec3::new(-0.85, -0.85, -0.5), at + Vec3::new(0.85, 0.85, 0.25));
        if tall > 4.3 { b.boxa(Surface::Stone, at + Vec3::new(-0.8, -0.8, tall), at + Vec3::new(0.8, 0.8, tall + 0.4)) }
        if k % 5 == 1 { b.boxr(Surface::Stone, at + Vec3::new(s * 2.2, 0.8, 0.45), Vec3::new(3.0, 1.0, 1.0), Quat::from_rotation_z(k as f32)) }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.add(landmarks::timber_tower(4, 9.0), on(land, 126.0, 25.0, 0.3), true);
    p.seen();
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (26.0, -5.2, 3.0, 7.5), (38.0, 5.6, 0.1, 6.0)]);
    rocks(p, land, Surface::Rock, 1300, 1.3);
    grow(p, land, 7000, 0.26, 0.62, 76.0);
}

/// A long stone block of rooms, its door on -y: `d` deep, `floors` high, a steep blue roof.
fn block(w: f32, d: f32, floors: i32) -> Building {
    let mut b = Builder::new();
    let h = floors as f32 * 3.6 + 0.8;
    b.boxa(Surface::Stone, Vec3::new(-w / 2.0 - 0.3, -d / 2.0 - 0.3, -0.6), Vec3::new(w / 2.0 + 0.3, d / 2.0 + 0.3, 0.8));
    b.boxa(Surface::PaleStone, Vec3::new(-w / 2.0, -d / 2.0, 0.8), Vec3::new(w / 2.0, d / 2.0, h));
    b.boxa(Surface::Frame, Vec3::new(-w / 2.0 - 0.2, -d / 2.0 - 0.2, h - 0.35), Vec3::new(w / 2.0 + 0.2, d / 2.0 + 0.2, h));
    landmarks::gable_roof(&mut b, Vec3::ZERO, w, d, h, d * 0.55, 0.6, Surface::Slate, Surface::PaleStone);
    let n = (w / 4.2) as i32;
    for f in 0..floors {
        for k in 0..n {
            let x = -w / 2.0 + (k as f32 + 0.5) * w / n as f32;
            for s in [-1.0f32, 1.0] {
                if f == 0 && s < 0.0 && k == n / 2 { continue }
                let c = Vec3::new(x, s * (d / 2.0 + 0.02), 2.6 + f as f32 * 3.6);
                b.boxr(Surface::Frame, c, Vec3::new(1.5, 0.14, 2.1), Quat::IDENTITY);
                b.boxr(Surface::Glass, c + Vec3::Y * s * 0.05, Vec3::new(1.1, 0.10, 1.7), Quat::IDENTITY);
            }
        }
    }
    let x = -w / 2.0 + (n as f32 / 2.0).floor() * w / n as f32 + w / n as f32 * 0.5;
    b.boxr(Surface::Frame, Vec3::new(x, -d / 2.0 - 0.05, 1.9), Vec3::new(2.4, 0.3, 3.4), Quat::IDENTITY);
    b.boxr(Surface::Door, Vec3::new(x, -d / 2.0 - 0.12, 1.75), Vec3::new(1.8, 0.3, 3.0), Quat::IDENTITY);
    b.finish()
}

/// A great gun on its carriage, pointing along -y.
pub fn gun(b: &mut Builder, at: Mat4) {
    let (_, q, c) = at.to_scale_rotation_translation();
    b.boxr(Surface::Timber, c + q * Vec3::new(0.0, 0.4, 0.55), Vec3::new(1.5, 2.8, 0.6), q);
    let up = q * Quat::from_rotation_x(-0.10);
    b.boxr(Surface::Iron, c + q * Vec3::new(0.0, -0.6, 1.28), Vec3::new(0.62, 4.4, 0.62), up);
    b.boxr(Surface::Iron, c + q * Vec3::new(0.0, -0.6, 1.28), Vec3::new(0.62, 4.4, 0.62), up * Quat::from_rotation_y(PI / 4.0));
    b.boxr(Surface::Iron, c + q * Vec3::new(0.0, 1.2, 1.12), Vec3::new(0.86, 1.0, 0.86), up);
    for (x, y) in [(-0.85f32, -0.5f32), (0.85, -0.5), (-0.85, 1.3), (0.85, 1.3)] {
        for k in 0..2 {
            b.boxr(Surface::Door, c + q * Vec3::new(x, y, 0.4), Vec3::new(0.2, 0.72, 0.72), q * Quat::from_rotation_x(k as f32 * PI / 4.0));
        }
    }
}

/// A flagpole `h` tall with a long banner hanging from its arm (along x).
fn banner(b: &mut Builder, c: Vec3, h: f32, q: Quat) {
    b.cyl(Surface::Stone, c - Vec3::Z * 0.4, h * 0.05 + 0.3, 1.2, 8, true);
    b.cyl(Surface::Frame, c, h * 0.012 + 0.06, h, 6, true);
    b.boxr(Surface::Gold, c + Vec3::Z * (h + 0.2), Vec3::splat(h * 0.04 + 0.1), q * Quat::from_rotation_y(PI / 4.0));
    let (w, tall) = (h * 0.19, h * 0.56);
    b.boxr(Surface::Frame, c + Vec3::Z * (h * 0.94) + q * Vec3::X * w * 0.5, Vec3::new(w * 1.1, 0.12, 0.12), q);
    let m = b.mesh(Surface::Banner);
    let base = m.vertices.len() as u32;
    for (x, z, u, v) in [(0.06f32, 0.93f32, 0.0f32, 0.0f32), (1.0, 0.93, 1.0 / 3.0, 0.0), (1.0, 0.0, 1.0 / 3.0, 1.0), (0.06, 0.0, 0.0, 1.0)] {
        let z = if v == 0.0 { h * z } else { h * 0.93 - tall };
        m.vertices.push(Vertex { pos: (c + q * Vec3::new(x * w, 0.0, 0.0) + Vec3::Z * z).into(), normal: (q * Vec3::NEG_Y).into(), uv: [u, v] });
    }
    m.indices.extend([0, 2, 1, 0, 3, 2].map(|k| base + k));
}

/// High Concord. Everything on the Wall's top is at `TOP`; the gate, the climb and the harbour are on its west side.
fn concord(p: &mut Place, _: &Land) {
    let up = |x: f32, y: f32, turn: f32| set(Vec3::new(x, y, TOP), turn);
    let west = -FRAC_PI_2;

    // the citadel itself: a castle two and a half times over, its gate to the west, on a terrace of its own with a great
    // stair up to it from the square
    let high = TOP + TERRACE;
    let mut b = Builder::new();
    b.boxa(Surface::PaleStone, Vec3::new(STAIR.0, -218.0, TOP - 1.0), Vec3::new(352.0, 218.0, high));
    b.boxa(Surface::Stone, Vec3::new(STAIR.0 - 1.4, -219.4, TOP - 1.0), Vec3::new(353.4, 219.4, TOP + 5.0));
    b.boxa(Surface::Stone, Vec3::new(STAIR.0 - 0.8, -218.8, high - 2.0), Vec3::new(352.8, 218.8, high + 0.05));
    let steps = 96;
    for k in 0..steps {
        let t = k as f32 / steps as f32;
        let x = STAIR.1 + (STAIR.0 - STAIR.1) * t;
        b.boxa(Surface::Stone, Vec3::new(x, -19.0, TOP - 0.5), Vec3::new(STAIR.0, 19.0, TOP + TERRACE * (k + 1) as f32 / steps as f32));
    }
    for s in [-1.0f32, 1.0] {
        // the stair's sides, stepping down with it, a lamp on each
        for k in 0..5 {
            let (t0, t1) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
            let (xa, xb) = (STAIR.1 + (STAIR.0 - STAIR.1) * t0, STAIR.1 + (STAIR.0 - STAIR.1) * t1);
            let z = TOP + TERRACE * t1 + 1.2;
            b.boxa(Surface::PaleStone, Vec3::new(xa, s * 21.0 - 2.0, TOP - 0.5), Vec3::new(xb, s * 21.0 + 2.0, z));
            b.boxa(Surface::Iron, Vec3::new(xa + 1.6, s * 21.0 - 0.15, z), Vec3::new(xa + 1.9, s * 21.0 + 0.15, z + 3.0));
            b.boxa(Surface::LitGlass, Vec3::new(xa + 1.25, s * 21.0 - 0.5, z + 3.0), Vec3::new(xa + 2.25, s * 21.0 + 0.5, z + 4.3));
        }
        // buttresses along the terrace's faces, and a parapet on top
        for k in 0..18 {
            let x = STAIR.0 + 12.0 + k as f32 * 25.4;
            b.boxa(Surface::Stone, Vec3::new(x - 2.2, s * 220.0 - 3.2, TOP - 1.0), Vec3::new(x + 2.2, s * 220.0 + 3.2, high - 7.0));
        }
        for k in 0..8 {
            let y = s * (34.0 + k as f32 * 24.0);
            b.boxa(Surface::Stone, Vec3::new(STAIR.0 - 5.0, y - 2.2, TOP - 1.0), Vec3::new(STAIR.0, y + 2.2, high - 7.0));
        }
        b.boxa(Surface::Stone, Vec3::new(STAIR.0, s * 217.0 - 0.8, high), Vec3::new(352.0, s * 217.0 + 0.8, high + 1.5));
        b.boxa(Surface::Stone, Vec3::new(STAIR.0, (s * 120.5) - 98.0, high), Vec3::new(STAIR.0 + 1.6, (s * 120.5) + 98.0, high + 1.5));
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.add(landmarks::castle(3, 2.6), set(Vec3::new(130.0, 0.0, high), west) * Mat4::from_scale(Vec3::new(1.0, 1.0, 1.3)), true);
    for (x, y) in [(STAIR.0 + 6.0, 213.0f32), (STAIR.0 + 6.0, -213.0), (346.0, 213.0), (346.0, -213.0)] {
        p.add(landmarks::wall_tower(51, 74.0), up(x, y, 0.0) * Mat4::from_scale(Vec3::new(2.6, 2.6, 1.0)), true);
    }

    // the outer wall, a tower every so often, and the great gate at the head of the climb
    let (x0, x1, y) = (-370.0f32, 385.0f32, 385.0f32);
    let corners = [Vec2::new(x0, 50.0), Vec2::new(x0, y), Vec2::new(x1, y), Vec2::new(x1, -y), Vec2::new(x0, -y), Vec2::new(x0, -50.0)];
    for (k, s) in corners.windows(2).enumerate() {
        let n = (s[0].distance(s[1]) / 68.0).ceil();
        for i in 0..n as i32 {
            let (a, c) = (s[0].lerp(s[1], i as f32 / n), s[0].lerp(s[1], (i + 1) as f32 / n));
            // (its own frame along x, so its battlements face out; going clockwise, out is to the left)
            let d = c - a;
            p.add(landmarks::wall_run(Vec3::ZERO, Vec3::X * d.length(), 22.0, 1.0), up(a.x, a.y, d.y.atan2(d.x)), true);
            p.add(landmarks::wall_tower(k as u64 * 9 + i as u64, 34.0), up(a.x, a.y, 0.0) * Mat4::from_scale(Vec3::new(1.5, 1.5, 1.0)), true);
        }
    }
    p.add(landmarks::wall_tower(77, 34.0), up(x0, -50.0, 0.0) * Mat4::from_scale(Vec3::new(1.5, 1.5, 1.0)), true);
    p.add(town::city_gate(5), up(x0 - 4.0, 0.0, west) * Mat4::from_scale(Vec3::splat(1.3)), true);

    p.seen();

    // the Marines' two courts, north and south of the square
    for s in [-1.0f32, 1.0] {
        p.add(landmarks::island_fort(if s > 0.0 { 5 } else { 8 }, 1.0), up(-255.0, s * 262.0, if s > 0.0 { 0.0 } else { PI }), true);
    }
    // rows of barracks and offices along the walls
    for s in [-1.0f32, 1.0] {
        for k in 0..6 {
            for row in 0..2 {
                let (x, y) = (-130.0 + k as f32 * 84.0, s * (268.0 + row as f32 * 56.0));
                p.add(block(56.0, 15.0, 3 + (k + row) % 2), up(x, y, if s > 0.0 { 0.0 } else { PI }), true);
            }
        }
    }
    let mut b = Builder::new();
    // laid stone: the square, and the way in from the gate
    b.boxa(Surface::Stone, Vec3::new(-365.0, -13.0, TOP - 0.5), Vec3::new(STAIR.1 + 1.0, 13.0, TOP + 0.07));
    b.boxa(Surface::PaleStone, Vec3::new(-338.0, -100.0, TOP - 0.5), Vec3::new(STAIR.1 + 2.0, 100.0, TOP + 0.04));
    b.boxa(Surface::Stone, Vec3::new(-408.0, -13.0, TOP - 0.5), Vec3::new(-366.0, 13.0, TOP + 0.05));
    // the Great Square: guards' lines of banners down both sides of the way in, a fountain in the middle
    for k in 0..6 {
        for s in [-1.0f32, 1.0] {
            banner(&mut b, Vec3::new(-340.0 + k as f32 * 30.0, s * 17.0, TOP), 15.0, Quat::from_rotation_z(if s > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 }));
        }
    }
    for (x, y) in [(-186.0f32, -92.0f32), (-186.0, 92.0), (-330.0, 92.0), (-330.0, -92.0)] {
        banner(&mut b, Vec3::new(x, y, TOP), 42.0, Quat::from_rotation_z(-FRAC_PI_2));
    }
    // an obelisk for each of the four seas, tipped with gold
    for (x, y) in [(-215.0f32, -52.0f32), (-215.0, 52.0), (-300.0, -52.0), (-300.0, 52.0)] {
        let c = Vec3::new(x, y, TOP);
        for (k, (half, z)) in [(6.0f32, 0.8f32), (4.6, 1.6), (3.4, 4.2)].into_iter().enumerate() {
            b.boxa(if k == 2 { Surface::PaleStone } else { Surface::Stone }, c + Vec3::new(-half, -half, -0.4), c + Vec3::new(half, half, z));
        }
        for k in 0..12 {
            let half = 2.1 - k as f32 * 0.075;
            b.boxa(Surface::PaleStone, c + Vec3::new(-half, -half, 4.2 + k as f32 * 2.2), c + Vec3::new(half, half, 4.2 + (k + 1) as f32 * 2.2));
        }
        b.boxa(Surface::Gold, c + Vec3::new(-1.45, -1.45, 30.6), c + Vec3::new(1.45, 1.45, 31.2));
        b.cone(Surface::Gold, c + Vec3::Z * 31.2, 1.6, 3.4, 4);
    }
    // gardens either side of the way: clipped beds in stone kerbs, a pine in each corner, lamps between
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            let c = Vec3::new(-318.0 + k as f32 * 38.0, s * 78.0, TOP);
            b.boxa(Surface::PaleStone, c + Vec3::new(-12.0, -8.0, -0.4), c + Vec3::new(12.0, 8.0, 0.55));
            b.boxa(Surface::Leaf, c + Vec3::new(-11.4, -7.4, 0.3), c + Vec3::new(11.4, 7.4, 0.95));
            b.boxa(Surface::Bloom, c + Vec3::new(-7.0, -3.4, 0.6), c + Vec3::new(7.0, 3.4, 1.12));
            for (x, y) in [(-9.5f32, -5.5f32), (9.5, -5.5), (-9.5, 5.5), (9.5, 5.5)] {
                p.pines.push(Mat4::from_scale_rotation_translation(Vec3::splat(8.5), Quat::from_rotation_z(x), c + Vec3::new(x, y, 0.4)));
            }
            let l = c + Vec3::new(19.0, 0.0, 0.0);
            b.boxa(Surface::Stone, l + Vec3::new(-0.5, -0.5, -0.4), l + Vec3::new(0.5, 0.5, 0.9));
            b.cyl(Surface::Iron, l, 0.13, 5.0, 8, true);
            b.boxa(Surface::LitGlass, l + Vec3::new(-0.35, -0.35, 5.0), l + Vec3::new(0.35, 0.35, 5.9));
            b.cone(Surface::Iron, l + Vec3::Z * 5.9, 0.62, 0.5, 8);
        }
    }
    // guns along the lip, looking out over the sea
    for k in -9..=9i32 {
        if k.abs() < 2 { continue }
        let c = Vec3::new(-LIP + 32.0, k as f32 * 19.0, TOP);
        b.boxa(Surface::Stone, c + Vec3::new(-5.0, -3.4, -3.0), c + Vec3::new(4.0, 3.4, 0.35));
        for s in [-1.0f32, 1.0] {
            b.boxa(Surface::Stone, c + Vec3::new(-5.2, s * 3.4 - 0.7, -3.0), c + Vec3::new(-2.2, s * 3.4 + 0.7, 1.9));
        }
        gun(&mut b, set(c + Vec3::Z * 0.35, west));
    }
    // the climb: a railway straight up the cliff, its winding house at the top
    let (top, foot) = (Vec3::new(-LIP, 0.0, TOP), Vec3::new(-LIP - FOOT, 0.0, QUAY));
    let (d, long) = ((foot - top).normalize(), foot.distance(top));
    let q = Quat::from_rotation_arc(Vec3::X, d);
    let off = Vec3::new(d.z, 0.0, -d.x);
    for y in [-5.2f32, -2.4, 2.4, 5.2] {
        b.boxr(Surface::Iron, (top + foot) * 0.5 + Vec3::Y * y + off * 1.3, Vec3::new(long + 4.0, 0.24, 0.34), q);
    }
    for k in 0..(long / 4.4) as i32 {
        b.boxr(Surface::Timber, top + d * (k as f32 * 4.4) + off * 0.95, Vec3::new(0.55, 13.0, 0.5), q);
        if k % 8 == 0 {
            for y in [-6.9f32, 6.9] {
                b.boxr(Surface::Stone, top + d * (k as f32 * 4.4) + Vec3::Y * y + off * 0.4, Vec3::new(2.2, 1.4, 4.4), q);
            }
        }
    }
    let mut car = |c: Vec3| {
        b.boxa(Surface::Timber, c + Vec3::new(-3.0, -2.0, 0.0), c + Vec3::new(3.0, 2.0, 0.3));
        for (x, y) in [(-2.9f32, -1.9f32), (2.9, -1.9), (-2.9, 1.9), (2.9, 1.9)] {
            b.boxa(Surface::Iron, c + Vec3::new(x - 0.08, y - 0.08, 0.0), c + Vec3::new(x + 0.08, y + 0.08, 3.0));
        }
        for y in [-1.95f32, 1.95] {
            b.boxa(Surface::Door, c + Vec3::new(-2.9, y - 0.05, 0.3), c + Vec3::new(2.9, y + 0.05, 1.2));
        }
        landmarks::hip_roof(&mut b, c, 5.8, 3.8, 3.0, 1.0, 0.4, Surface::Slate);
    };
    car(foot + Vec3::new(-4.2, -3.8, 0.05));
    car(top + d * (long * 0.45) + Vec3::new(-3.6, 3.8, 0.0));
    // the quay's own guns, crates and barrels
    for k in 0..26 {
        let (x, y) = (-575.0 - hash(k, 1, 9) * 50.0, (hash(k, 2, 9) - 0.5) * 190.0);
        if y.abs() < 14.0 { continue }
        if k % 3 == 0 { barrel(&mut b, Vec3::new(x, y, QUAY)) } else { crate_box(&mut b, Vec3::new(x, y, QUAY + 0.6), 1.2, k as f32) }
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
    p.add(landmarks::fountain(3.2), up(-255.0, 0.0, 0.0), true);
    for s in [-1.0f32, 1.0] {
        p.add(landmarks::wall_tower(31, 24.0), up(-LIP + 14.0, s * 21.0, 0.0) * Mat4::from_scale(Vec3::new(1.3, 1.3, 1.0)), true);
        // on the quay: stores, and a tower at each end
        for k in 0..2 {
            p.add(block(30.0, 13.0, 2), set(Vec3::new(-582.0, s * (36.0 + k as f32 * 40.0), QUAY), west), true);
        }
        p.add(landmarks::wall_tower(41, 18.0), set(Vec3::new(-632.0, s * 100.0, QUAY), 0.0) * Mat4::from_scale(Vec3::new(1.6, 1.6, 1.0)), true);
    }
    // the fleet, alongside the mole and lying off
    for (k, (x, y, turn, long)) in [(-692.0f32, 42.0f32, 3.2f32, 40.0f32), (-700.0, -14.0, 0.1, 44.0), (-745.0, 85.0, 2.5, 46.0), (-760.0, -96.0, 0.5, 42.0)].into_iter().enumerate() {
        p.float(if k % 2 == 0 { Craft::Galleon(0) } else { Craft::Brig(0) }, set(Vec3::new(x, y, 0.0), turn), long);
    }
    // heath and pines outside the walls
    for i in 0..900 {
        let q = Vec2::new((hash(i, 1, 33) - 0.5) * 800.0, (hash(i, 2, 33) - 0.5) * 1300.0);
        if q.y.abs() > 400.0 && q.x.abs() < 340.0 {
            let h = crate::isles::wall_height(q + crate::isles::ISLES[5].at());
            let z = if q.y.abs() < 470.0 { TOP } else { h.min(TOP + 200.0) };
            if q.y.abs() < 465.0 {
                let tall = 11.0 + hash(i, 3, 33) * 9.0;
                p.pines.push(Mat4::from_scale_rotation_translation(Vec3::splat(tall), Quat::from_rotation_z(i as f32), Vec3::new(q.x, q.y, z - 0.3)));
            }
        }
    }
}
