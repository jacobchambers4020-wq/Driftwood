//! The isles round Sky Peak, in the South Sea (Jacob, Dec 30, 2026: "make them similar to the island, but also make different types"):
//! Kitewind and Thunderhead, with cliffs, bridges and conveyors like Sky Peak's; Nestfall, a town up in giant trees; Copperstep, a copper
//! quarry cut down in steps to a green lake; Drumreef, three sand cays round a lagoon and a stage of giant drums; and Thistledown,
//! dandelion clocks as tall as houses. (The Sky Temple that drifts over them all is in `drift.rs`.)

use crate::craft::Craft;
use crate::far::sheet;
use crate::isles::{Kind as K, ISLES};
use crate::land::{fbm, hash, smooth, Land};
use crate::place::{Place, DECK};
use crate::settle::{barrel, boats, crate_box, facing, grow, rocks, set};
use crate::sky::{arched, bridge, cliff, conveyor, crane, falls, glow, hanging, lathe, lump, off, peak, perch, plate, plume, rope, run, stand, tube, wing, Peak};
use crate::towns::{bed, blossom, bunting, cart, flags, guardian, house, lamp, path, pole, seat, sign, some, stall, well, Style};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::landmarks::{self, hip_roof};
use hearth_game::town::{Builder, Surface};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const KITEWIND: usize = 19;
pub const NESTFALL: usize = 20;
pub const THISTLEDOWN: usize = 23;
pub const THUNDERHEAD: usize = 24;

/// Every one of them lands you in the same sort of place: a village in the south, and a road on from it.
pub const TOWN: Vec2 = Vec2::new(0.0, -144.0);

pub static KITES: [Peak; 2] = [peak("Kite Hill", -66.0, 52.0, 32.0, 60.0, 56.0), peak("Tether Rock", 74.0, 78.0, 27.0, 52.0, 48.0)];
pub static THUNDER: [Peak; 2] = [peak("the Rods", -10.0, 70.0, 36.0, 78.0, 66.0), peak("Raven Rock", 100.0, 40.0, 24.0, 58.0, 46.0)];

/// Nestfall's trees: where, how thick, and how far across from the trunk its platform goes.
pub const TREES: [(Vec2, f32, f32); 5] = [(Vec2::new(0.0, 40.0), 7.0, 19.0), (Vec2::new(-84.0, 6.0), 5.0, 14.5), (Vec2::new(84.0, 14.0), 5.2, 14.5), (Vec2::new(-52.0, 118.0), 4.8, 14.0), (Vec2::new(60.0, 116.0), 5.0, 14.0)];
/// How high the town up in them is.
pub const CANOPY: f32 = 31.0;

/// Copperstep's pit, and Drumreef's lagoon.
const PIT: Vec2 = Vec2::new(0.0, 52.0);
const LAGOON: Vec2 = Vec2::new(0.0, 34.0);
/// Drumreef's walks: the ends of each.
pub const WALKS: [[f32; 4]; 4] = [[0.0, -96.0, 0.0, 34.0], [0.0, 34.0, -128.0, 74.0], [0.0, 34.0, 128.0, 74.0], [0.0, 34.0, 0.0, 128.0]];

pub fn hill(p: Vec2, c: Vec2, r: f32) -> f32 {
    (-(p - c).length_squared() / (r * r)).exp()
}

/// Extra ground beyond a round isle: what its peaks need, or (below nothing) what its water takes away.
pub fn shore(k: crate::isles::Kind, p: Vec2, round: f32) -> f32 {
    use crate::isles::Kind as K;
    match k {
        K::Kites | K::Thunder => crate::sky::peaks_of(k).iter().map(|q| q.foot + 16.0 - off(q, p)).fold(round, f32::max),
        K::Copper => round,
        K::Drums => {
            // three cays round open water, and the harbour's own sand
            let isle = |c: Vec2, r: f32, s: u32| r - p.distance(c) + (fbm(p / 19.0, s) - 0.5) * 20.0;
            isle(Vec2::new(0.0, -152.0), 82.0, 2210).max(isle(Vec2::new(-150.0, 84.0), 62.0, 2211)).max(isle(Vec2::new(150.0, 84.0), 62.0, 2212)).max(isle(Vec2::new(0.0, 172.0), 60.0, 2213))
        }
        _ => round,
    }
}

pub fn height(k: crate::isles::Kind, p: Vec2, d: f32) -> f32 {
    use crate::isles::Kind as K;
    let beach = |floor: f32| if d < 0.0 { (d * 0.16).max(floor) } else { 3.0 * (1.0 - (-d / 17.0).exp()) };
    let inland = |a: f32, b: f32| smooth(a, b, d);
    match k {
        K::Kites => {
            let h = beach(-22.0) + inland(10.0, 60.0) * (7.0 * hill(p, Vec2::new(-30.0, 20.0), 90.0) + 6.0 * hill(p, Vec2::new(70.0, 40.0), 70.0) + fbm(p / 40.0, 2107) * 5.0);
            KITES.iter().fold(h, |h, q| h.max(cliff(q, p)))
        }
        K::Thunder => {
            let h = beach(-24.0) + inland(6.0, 60.0) * (12.0 * hill(p, Vec2::new(0.0, 30.0), 110.0) + fbm(p / 17.0, 2307) * 5.0);
            // (its cliffs go down in blocks, like the columns they're made of)
            THUNDER.iter().fold(h, |h, q| { let c = cliff(q, p); let k = 4.6; let s = k * ((c / k).floor() + smooth(0.55, 0.95, c / k - (c / k).floor())); h.max(if c > 4.0 && c < q.high - 5.0 { s } else { c }) })
        }
        K::Nests => {
            let roots = TREES.iter().map(|(c, r, _)| 3.4 * hill(p, *c, r * 3.0) * (0.7 + 0.5 * ((p - *c).y.atan2((p - *c).x) * 6.0).sin().abs())).sum::<f32>();
            beach(-22.0) + inland(10.0, 60.0) * (fbm(p / 38.0, 2407) * 7.0 + roots + 3.0 * hill(p, TREES[0].0, 70.0))
        }
        K::Copper => {
            // a high rim, stepped down inside to the lake
            let q = p.distance(PIT) + (fbm(p / 34.0, 2121) - 0.5) * 26.0;
            let rim = 40.0 * smooth(40.0, 116.0, q) * smooth(2.0, 72.0, d);
            let step = 5.6;
            let cut = step * ((rim / step).floor() + smooth(0.62, 0.94, rim / step - (rim / step).floor()));
            let lake = smooth(46.0, 34.0, q) * 5.4;
            beach(-22.0) + if q < 116.0 { cut } else { rim } - lake + inland(20.0, 60.0) * smooth(100.0, 130.0, q) * fbm(p / 24.0, 2122) * 7.0
        }
        K::Drums => if d < 0.0 { (d * 0.12).max(if p.distance(LAGOON) < 150.0 { -3.2 } else { -22.0 }) } else { 2.6 * (1.0 - (-d / 14.0).exp()) + inland(8.0, 24.0) * fbm(p / 15.0, 2207) * 1.4 },
        _ => {
            // Thistledown: long soft hills
            let hills = 15.0 * hill(p, Vec2::new(-90.0, 40.0), 80.0) + 19.0 * hill(p, Vec2::new(20.0, 96.0), 92.0) + 13.0 * hill(p, Vec2::new(118.0, 20.0), 66.0) + 6.0 * hill(p, Vec2::new(-20.0, -40.0), 60.0);
            beach(-22.0) + inland(10.0, 80.0) * (hills + fbm(p / 64.0, 2507) * 6.0)
        }
    }
}

/// Boards on posts from one place to another; `deep`: how far down the posts go (0: it hangs from ropes).
pub fn boards(b: &mut Builder, a: Vec3, c: Vec3, half: f32, deep: f32) {
    let (d, long) = ((c - a).normalize(), a.distance(c));
    let q = Quat::from_rotation_z(d.y.atan2(d.x) - FRAC_PI_2);
    let side = Vec3::new(d.y, -d.x, 0.0);
    let step = if crate::low() { 0.9 } else { 0.46 };
    for k in 0..(long / step) as i32 + 1 {
        let j = hash(k, (a.x + a.y) as i32, 5);
        b.boxr(Surface::Timber, a + d * k as f32 * step - Vec3::Z * (0.065 + 0.01 * j), Vec3::new(half * 2.0 + j * 0.2, step - 0.03, 0.12), q);
    }
    let n = (long / 4.6) as i32;
    for k in 0..=n {
        for s in [-1.0f32, 1.0] {
            let at = a + d * (k as f32 * long / n.max(1) as f32) + side * half * s;
            b.cyl(Surface::Timber, at - Vec3::Z * deep.max(0.3), 0.12, deep.max(0.3) + 0.95, 7, true);
            lump(b.mesh(Surface::Gold), at + Vec3::Z * 1.02, Vec3::splat(0.14), Quat::IDENTITY, 5, |_| 1.0);
            if k < n {
                let p = |t: f32| a + d * ((k as f32 + t) * long / n.max(1) as f32) + side * half * s + Vec3::Z * (0.86 - 0.9 * t * (1.0 - t));
                rope(b, &(0..=5).map(|i| p(i as f32 / 5.0)).collect::<Vec<_>>(), 0.032);
            }
        }
    }
}

/// The village by the pier: houses about a paved square, a well, stalls, flags, lamps and flowers. How it's built is up to `styles`.
pub fn village(b: &mut Builder, small: &mut Builder, land: &Land, styles: &[Style], colours: &[Surface], k: u32, goods: [usize; 2]) {
    for (i, (at, w, d)) in lots(land).into_iter().enumerate() {
        house(b, at, w, d, k + i as u32 * 23, styles[i % styles.len()]);
        if i % 3 == 0 { let (_, q, c) = at.to_scale_rotation_translation(); sign(b, c + q * Vec3::new(w * 0.5 - 0.3, -d / 2.0 - 0.15, 2.95), q * -Vec3::Y, k + i as u32) }
    }
    if plan(land.isle.kind) == Plan::Hall { hall(b, small, land, styles[0]) }
    square(b, small, land, styles[0].roof, colours, k, goods);
}

/// How a village is laid out (Jacob, Dec 30, 2026: "don't make all the islands set up the same").
#[derive(Clone, Copy, PartialEq)]
enum Plan {
    /// Round the green, one of three ways.
    Ring(usize),
    /// A row of houses along the water, looking at the sea.
    Front,
    /// Strung out along the road inland.
    Road,
    /// Few houses, and one big hall.
    Hall,
}

fn plan(k: K) -> Plan {
    match k {
        K::Thistle | K::Spires | K::Cane => Plan::Front,
        K::Glass | K::Autumn | K::Statue => Plan::Road,
        K::Steam | K::Thunder => Plan::Hall,
        K::Copper => Plan::Ring(1),
        K::Honey => Plan::Ring(2),
        K::Paw | K::Humps => Plan::Front,
        K::Grove | K::Mesa | K::Gild | K::Dyes => Plan::Road,
        K::Salt | K::Split => Plan::Front,
        K::Spikes | K::Noon => Plan::Ring(1),
        K::Night => Plan::Ring(2),
        K::Pots | K::Azure => Plan::Ring(1),
        K::Hearth | K::Lamps | K::Anvil | K::Fjord => Plan::Road,
        K::Wake | K::Skate | K::Sledge => Plan::Front,
        K::Tusk | K::Aurora | K::Tallow | K::Stones => Plan::Ring(1),
        K::Kettle | K::Rime => Plan::Ring(2),
        _ => Plan::Ring(0),
    }
}

/// A house off the green: where, how high its ground's been made, and which way it looks.
type Pad = (Vec2, f32, f32);

/// The ones off the green on an isle.
fn pads(i: &crate::isles::Isle) -> &'static [Pad] {
    static ALL: std::sync::OnceLock<Vec<Vec<Pad>>> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| crate::isles::ISLES.iter().map(|i| match plan(i.kind) {
        Plan::Front => [-69.0f32, -57.0, -45.0, 26.0, 38.0, 50.0].map(|x| (Vec2::new(x, -186.0 + 2.0 * (x * 0.3).sin()), 2.9, 0.0)).to_vec(),
        Plan::Road => {
            // (the road from the green on, a house each side of it every so often)
            let mut out = vec![];
            let mut run = -32.0f32;
            for w in i.roads[0].windows(2).skip(2) {
                let (a, c) = (w[0], w[1]);
                let long = a.truncate().distance(c.truncate());
                let d = (c - a).truncate() / long;
                while run < long && out.len() < 6 {
                    if run > 0.0 {
                        let q = a + (c - a) * (run / long);
                        let side = if out.len() % 2 == 0 { 1.0 } else { -1.0 };
                        let off = Vec2::new(d.y, -d.x) * side;
                        out.push((q.truncate() + off * 8.6, q.z, (-off.y).atan2(-off.x) + FRAC_PI_2));
                    }
                    run += 7.5;
                }
                run -= long;
            }
            out
        }
        _ => vec![],
    }).collect());
    &all[crate::isles::ISLES.iter().position(|o| o.kind == i.kind).unwrap_or(0)]
}

fn near(p: Vec2) -> bool {
    p.x.abs() < 95.0 && (-215.0..-20.0).contains(&p.y)
}

/// How far a place is from the nearest of them.
pub fn laid(i: &crate::isles::Isle, p: Vec2) -> f32 {
    if !near(p) { return f32::MAX }
    pads(i).iter().map(|(c, ..)| p.distance(*c) - 5.6).fold(f32::MAX, f32::min)
}

/// The ground made flat for them.
pub fn level(i: &crate::isles::Isle, p: Vec2, mut h: f32) -> f32 {
    if !near(p) { return h }
    for (c, z, _) in pads(i) { h = z + (h - z) * smooth(5.4, 11.0, p.distance(*c)) }
    h
}

/// Where a village's houses go: each one's place and which way it looks, and how wide and deep it is.
pub fn lots(land: &Land) -> Vec<(Mat4, f32, f32)> {
    let ways: [&[(f32, f32, f32, f32)]; 5] = [
        &[(-20.5, -9.0, 7.2, 6.4), (-22.0, 8.0, 6.6, 6.6), (21.0, -10.0, 6.8, 6.2), (22.5, 7.5, 7.4, 6.4), (-12.5, 21.0, 6.4, 6.0), (13.5, 21.5, 6.8, 6.2)],
        &[(-23.0, -1.0, 9.6, 7.4), (-16.0, -25.0, 6.2, 5.8), (20.0, -15.0, 6.4, 6.0), (23.5, 5.0, 6.6, 6.2), (-13.0, 22.5, 6.2, 5.8), (14.5, 22.5, 7.0, 6.4)],
        &[(-15.5, -27.0, 6.4, 6.0), (-22.5, -7.0, 6.8, 6.4), (-19.0, 13.0, 7.2, 6.4), (16.0, -29.0, 6.6, 6.0), (23.5, -3.0, 9.2, 7.2), (15.0, 21.0, 6.4, 6.0)],
        // (with a street or a waterfront as well: only a couple on the green)
        &[(-22.5, 4.0, 8.4, 7.0), (22.0, -4.0, 7.2, 6.4)],
        // (round a hall)
        &[(22.0, -8.0, 7.0, 6.4), (21.0, 9.0, 6.6, 6.2), (-15.0, -26.0, 6.4, 6.0), (14.0, 23.0, 6.8, 6.2)],
    ];
    let way = match plan(land.isle.kind) { Plan::Ring(n) => n, Plan::Front | Plan::Road => 3, Plan::Hall => 4 };
    let mut out: Vec<_> = ways[way].iter().map(|&(x, y, w, d)| {
        let to = -Vec2::new(x, y);
        (Mat4::from_rotation_translation(Quat::from_rotation_z(to.y.atan2(to.x) + FRAC_PI_2), land.on(TOWN + Vec2::new(x, y))), w, d)
    }).collect();
    for (i, (c, z, turn)) in pads(&land.isle).iter().enumerate() { out.push((Mat4::from_rotation_translation(Quat::from_rotation_z(*turn), c.extend(*z)), 6.2 + 0.4 * (i % 3) as f32, 5.8 + 0.3 * (i % 2) as f32)) }
    out
}

/// The big hall some villages are built round: steps, posts along the front, rows of windows, a clock in a turret.
fn hall(b: &mut Builder, small: &mut Builder, land: &Land, style: Style) {
    let c = land.on(TOWN + Vec2::new(-21.5, 2.0));
    let q = Quat::from_rotation_z(FRAC_PI_2);
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let (w, d) = (18.0f32, 9.0f32);
    b.boxr(Surface::Stone, v(0.0, 0.0, 0.1), Vec3::new(w + 1.0, d + 1.0, 1.4), q);
    b.boxr(style.wall, v(0.0, 0.0, 4.2), Vec3::new(w, d, 7.2), q);
    let mut top = Builder::new();
    hearth_game::landmarks::hip_roof(&mut top, Vec3::ZERO, w + 0.6, d + 0.6, 7.8, 4.4, 0.9, style.roof);
    crate::towns::put(b, top, Mat4::from_rotation_translation(q, c));
    for f in 0..2 { for i in 0..7 {
        if f == 0 && i == 3 { continue }
        let (x, z) = ((i as f32 - 3.0) * 2.45, 2.5 + 3.2 * f as f32);
        for (s, t) in [(-1.0f32, q), (1.0, q * Quat::from_rotation_z(std::f32::consts::PI))] {
            b.boxr(Surface::LitGlass, v(x, s * (d / 2.0 + 0.03), z), Vec3::new(1.0, 0.12, 1.7), t);
            b.boxr(Surface::Frame, v(x, s * (d / 2.0 + 0.07), z), Vec3::new(0.09, 0.12, 1.7), t);
            for e in [-0.78f32, 0.78] { b.boxr(Surface::Shutter, v(x + e, s * (d / 2.0 + 0.06), z), Vec3::new(0.44, 0.1, 1.8), t) }
        }
    } }
    b.boxr(Surface::Door, v(0.0, -d / 2.0 - 0.05, 2.1), Vec3::new(2.2, 0.18, 2.7), q);
    for i in 0..6 { b.boxr(Surface::Timber, v((i as f32 - 2.5) * 3.1, -d / 2.0 - 2.2, 2.2), Vec3::new(0.34, 0.34, 4.4), q) }
    b.boxr(style.roof, v(0.0, -d / 2.0 - 1.3, 4.45), Vec3::new(w - 0.6, 3.2, 0.24), q * Quat::from_rotation_x(0.16));
    b.boxr(Surface::Stone, v(0.0, -d / 2.0 - 1.6, 0.25), Vec3::new(w - 0.8, 2.6, 0.9), q);
    for i in 0..3 { b.boxr(Surface::Stone, v(0.0, -d / 2.0 - 3.1 - 0.42 * i as f32, 0.35 - 0.2 * i as f32), Vec3::new(4.0, 0.5, 0.6), q) }
    b.boxr(style.wall, v(0.0, 0.0, 12.6), Vec3::new(3.0, 3.0, 5.6), q);
    b.cone(style.roof, v(0.0, 0.0, 15.4), 2.7, 3.4, 4);
    for s in 0..4 { let t = q * Quat::from_rotation_z(s as f32 * FRAC_PI_2); let o = v(0.0, 0.0, 14.0) + t * Vec3::new(0.0, -1.53, 0.0); b.boxr(Surface::Frame, o, Vec3::new(1.7, 0.08, 1.7), t); small.boxr(Surface::Iron, o + t * Vec3::new(0.0, -0.06, 0.28), Vec3::new(0.09, 0.05, 0.7), t); small.boxr(Surface::Iron, o + t * Vec3::new(0.2, -0.06, 0.0), Vec3::new(0.5, 0.05, 0.09), t) }
}

/// A village without its houses.
pub fn square(b: &mut Builder, small: &mut Builder, land: &Land, roof: Surface, colours: &[Surface], k: u32, goods: [usize; 2]) {
    let on = |x: f32, y: f32| land.on(TOWN + Vec2::new(x, y));
    let face = |x: f32, y: f32| { let d = -Vec2::new(x, y); Mat4::from_rotation_translation(Quat::from_rotation_z(d.y.atan2(d.x) + FRAC_PI_2), on(x, y)) };
    flags(small, land, TOWN, 10.5, k as i32);
    path(small, land, &[TOWN - Vec2::Y * 50.0, TOWN - Vec2::Y * 9.5], 2.6, k as i32);
    well(b, on(-4.5, 2.0), roof);
    let poles = [(9.0f32, 9.0f32), (-9.0, 9.5), (-10.5, -9.0), (10.0, -9.5)].map(|(x, y)| pole(b, on(x, y), 5.4));
    for i in 0..4 { bunting(small, poles[i], poles[(i + 1) % 4], colours) }
    stall(b, face(9.5, -2.5), goods[0], colours[0]);
    stall(b, face(-9.5, -3.0), goods[1], colours[1 % colours.len()]);
    for (x, y) in [(6.5f32, 7.0f32), (-6.5, -8.0), (4.6, -14.0), (-4.6, -24.0), (4.6, -34.0)] { lamp(b, on(x, y), 2.8) }
    for (i, (x, y, u, w)) in [(-15.5f32, -16.5f32, -11.0f32, -14.0f32), (14.5, 14.0, 17.0, 14.8), (-17.0, 15.0, -15.0, 16.4)].into_iter().enumerate() { bed(small, on(x, y), on(u, w), 1.3, k as i32 + i as i32) }
    seat(small, on(4.0, 8.0), 0.2);
    cart(b, on(12.5, -17.0), 0.8, k as usize);
    for (x, y) in [(-13.0f32, -4.0f32), (-13.6, -3.2), (15.0, 1.0)] { barrel(b, on(x, y)) }
    crate_box(b, on(14.6, 2.2) + Vec3::Z * 0.4, 0.8, 0.4);
}

/// The land between: smallholdings with a fence, rows of something growing, a hut and a haycock; along the beaches, racks of fish, nets and
/// boats turned over. What grows and what it's roofed with is each isle's own. `keep`: places nothing's to be put.
pub fn country(b: &mut Builder, small: &mut Builder, land: &Land, style: Style, crop: [Surface; 2], keep: &[(Vec2, f32)], farms: usize, k: i32) -> Vec<(Vec2, f32)> {
    let mut put: Vec<(Vec2, f32)> = keep.to_vec();
    let free = |q: Vec2, r: f32, put: &[(Vec2, f32)]| !crate::more::wanted(land, q, r + 3.0) && land.road(q).0 > r + 3.0 && land.plot(q) > r && put.iter().all(|(c, s)| c.distance(q) > r + s) && (0..8).all(|i| { let e = q + Vec2::from_angle(i as f32 * TAU / 8.0) * r; land.slope(e).length() < 0.30 && land.at(e) > 2.2 });
    let on = |q: Vec2| land.on(q);
    let mut n = 0;
    for i in 0..6000 {
        if n >= farms { break }
        let q = Vec2::new(hash(i, 1, k as u32), hash(i, 2, k as u32)) * land.isle.size - land.isle.size / 2.0;
        if !free(q, 13.0, &put) { continue }
        put.push((q, 15.0));
        n += 1;
        let turn = hash(i, 3, k as u32) * TAU;
        let (x, y) = (Vec2::from_angle(turn), Vec2::from_angle(turn + FRAC_PI_2));
        let at = |u: f32, v: f32| on(q + x * u + y * v);
        // the fence, with a gap for the gate
        let corners = [(-10.0f32, -7.0f32), (6.0, -7.0), (6.0, 7.0), (-10.0, 7.0)];
        for e in 0..4 {
            let ((u, v), (s, t)) = (corners[e], corners[(e + 1) % 4]);
            let m = ((u - s).abs() + (v - t).abs()) / 2.0;
            for j in 0..m as i32 {
                let f = |j: i32| { let t0 = j as f32 / m; at(u + (s - u) * t0, v + (t - v) * t0) };
                b.boxr(Surface::Timber, f(j) + Vec3::Z * 0.45, Vec3::new(0.13, 0.13, 1.3), Quat::from_rotation_z(turn));
                if e == 1 && (3..5).contains(&j) { continue }
                let (g, h) = (f(j), f(j + 1));
                for z in [0.45f32, 0.88] { small.boxr(Surface::Timber, (g + h) / 2.0 + Vec3::Z * (z + 0.03 * (hash(j, e as i32, 2701) - 0.5)), Vec3::new(g.distance(h) + 0.12, 0.05, 0.11), Quat::from_rotation_arc(Vec3::X, (h - g).normalize())) }
            }
        }
        // what grows
        for r in 0..9 {
            for c in 0..if crate::low() { 12 } else { 24 } {
                let g = at(-9.2 + c as f32 * 14.4 / if crate::low() { 12.0 } else { 24.0 }, -6.0 + r as f32 * 1.5);
                let h = 0.6 + 0.35 * hash(c, r + i, 2702);
                for a in 0..3 { let e = a as f32 * 2.1 + c as f32; plume(small, crop[0], g - Vec3::Z * 0.05, Vec3::new(e.cos() * 0.35, e.sin() * 0.35, 1.0).normalize(), Vec3::new(-e.sin(), e.cos(), 0.0), h, 0.07, 0.1) }
                if (c + r) % 2 == 0 { lump(small.mesh(crop[1]), g + Vec3::Z * h * 0.9, Vec3::new(0.12, 0.12, 0.17), Quat::IDENTITY, 5, |_| 1.0) }
            }
        }
        // a hut looking at it, a haycock, a trough, somebody's hat on a pole to keep the birds off (they're the birds)
        let front = at(10.6, 0.0);
        let hut = Mat4::from_rotation_translation(Quat::from_rotation_z(turn - FRAC_PI_2), front);
        if crate::west::ours(land.isle.kind) { crate::west::mud_tower(b, small, hut, 5.0, 4.6, 1 + i % 2, i) } else { house(b, hut, 5.0, 4.4, (k + i) as u32 * 7, style) }
        let c = at(9.6, 6.4);
        lathe(b.mesh(Surface::Thatch), Mat4::from_translation(c), &[(1.5, -0.2), (1.6, 0.5), (1.2, 1.5), (0.5, 2.3), (0.001, 2.6)], 14, false);
        b.boxr(Surface::Timber, c + Vec3::Z * 2.6, Vec3::new(0.09, 0.09, 1.0), Quat::IDENTITY);
        barrel(b, at(7.4, -4.4));
        crate_box(b, at(7.5, -5.6) + Vec3::Z * 0.35, 0.7, turn);
        let c = at(-2.0, 0.7);
        b.boxr(Surface::Timber, c + Vec3::Z * 1.0, Vec3::new(0.10, 0.10, 2.2), Quat::from_rotation_z(turn));
        small.boxr(Surface::Timber, c + Vec3::Z * 1.55, Vec3::new(1.7, 0.08, 0.08), Quat::from_rotation_z(turn));
        lump(small.mesh(Surface::Thatch), c + Vec3::Z * 2.15, Vec3::splat(0.24), Quat::IDENTITY, 7, |_| 1.0);
        lathe(small.mesh(Surface::Thatch), Mat4::from_translation(c + Vec3::Z * 2.25), &[(0.55, 0.0), (0.24, 0.08), (0.20, 0.32), (0.001, 0.36)], 10, true);
        for s in [-1.0f32, 1.0] { small.boxr(style.roof, c + Quat::from_rotation_z(turn) * Vec3::new(s * 0.45, 0.0, 1.3), Vec3::new(0.7, 0.07, 0.62), Quat::from_rotation_z(turn)) }
    }
    // the beaches
    let mut n = 0;
    for i in 0..5000 {
        if n >= 9 { break }
        let q = Vec2::from_angle(hash(i, 1, 2710 + k as u32) * TAU) * land.isle.size * (0.2 + 0.28 * hash(i, 2, 2710 + k as u32));
        let h = land.at(q);
        if !(1.0..2.4).contains(&h) || land.road(q).0 < 14.0 || land.plot(q) < 4.0 || q.x.abs() < 24.0 && q.y < -150.0 || put.iter().any(|(c, r)| c.distance(q) < r + 9.0) || land.slope(q).length() > 0.3 || crate::more::wanted(land, q, 7.0) { continue }
        put.push((q, 9.0));
        n += 1;
        let turn = land.slope(q).y.atan2(land.slope(q).x);
        let v = |u: f32, w: f32| on(q + Vec2::from_angle(turn).rotate(Vec2::new(u, w)));
        let t = Quat::from_rotation_z(turn);
        match n % 3 {
            0 => {
                // fish drying on a rack
                for s in [-1.0f32, 1.0] { for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(e * 0.4, s * 2.0) + Vec3::Z * 0.9, Vec3::new(0.10, 0.10, 2.3), t * Quat::from_rotation_y(-e * 0.36)) } }
                let (a, c) = (v(0.0, -2.2) + Vec3::Z * 1.9, v(0.0, 2.2) + Vec3::Z * 1.9);
                b.boxr(Surface::Timber, (a + c) / 2.0, Vec3::new(a.distance(c), 0.09, 0.09), Quat::from_rotation_arc(Vec3::X, (c - a).normalize()));
                for j in 0..11 { let f = a.lerp(c, (j as f32 + 0.5) / 11.0) - Vec3::Z * 0.42; lump(small.mesh([Surface::Iron, Surface::Gold, Surface::Terracotta][j % 3]), f, Vec3::new(0.05, 0.11, 0.27), t, 6, |_| 1.0); plume(small, Surface::Iron, f - Vec3::Z * 0.24, -Vec3::Z, t * Vec3::Y, 0.2, 0.09, 0.0) }
                barrel(b, v(1.6, 1.4));
            }
            1 => {
                // a boat turned over on trestles, being tarred
                for s in [-1.4f32, 1.4] { b.boxr(Surface::Timber, v(0.0, s) + Vec3::Z * 0.35, Vec3::new(1.8, 0.14, 0.7), t) }
                let c = v(0.0, 0.0) + Vec3::Z * 0.75;
                sheet(b.mesh(Surface::Door), 9, 13, true, |r, j| { let (a, u) = (r as f32 / 8.0 * PI, j as f32 / 6.0 - 1.0); let w = 0.85 * (1.0 - u * u).max(0.0).powf(0.55); c + t * Vec3::new(-a.cos() * w, u * 2.7, a.sin().powf(0.8) * 0.75 * (1.0 - 0.35 * u * u)) });
                b.boxr(Surface::Timber, c + Vec3::Z * 0.76, Vec3::new(0.10, 4.4, 0.12), t);
                lathe(b.mesh(Surface::Iron), Mat4::from_translation(v(1.7, -1.0)), &[(0.3, 0.0), (0.38, 0.3), (0.32, 0.55), (0.24, 0.5)], 10, true);
                for s in [-0.5f32, 0.5] { b.boxr(Surface::Timber, v(-1.7, s) + Vec3::Z * 0.10, Vec3::new(0.09, 3.0, 0.07), t * Quat::from_rotation_z(0.2 * s)) }
            }
            _ => {
                // a camp: a sail for a roof, a fire, nets and floats
                for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(1.6, s * 1.7) + Vec3::Z * 1.0, Vec3::new(0.10, 0.10, 2.2), t) }
                let (a, c, d, e) = (v(1.6, -1.8) + Vec3::Z * 2.0, v(1.6, 1.8) + Vec3::Z * 2.0, v(-1.6, 2.0) + Vec3::Z * 0.1, v(-1.6, -2.0) + Vec3::Z * 0.1);
                sheet(small.mesh(crop[1]), 7, 7, true, |r, j| { let (x, y) = (r as f32 / 6.0, j as f32 / 6.0); a.lerp(c, y).lerp(e.lerp(d, y), x) - Vec3::Z * 0.7 * x * (1.0 - x) });
                let f = v(3.4, 0.0);
                for j in 0..7 { let r = j as f32 / 7.0 * TAU; lump(small.mesh(Surface::Stone), f + Vec3::new(r.cos() * 0.55, r.sin() * 0.55, 0.08), Vec3::splat(0.17), Quat::IDENTITY, 5, |_| 1.0) }
                small.cone(Surface::LitGlass, f, 0.24, 0.6, 7);
                for j in 0..10 { let r = j as f32 * 2.4; lump(small.mesh([Surface::Gold, Surface::Terracotta][j % 2]), v(0.2 + r.cos() * 0.7, 3.4 + r.sin() * 0.6) + Vec3::Z * 0.13, Vec3::splat(0.15), Quat::IDENTITY, 6, |_| 1.0) }
                crate_box(b, v(0.2, -1.0) + Vec3::Z * 0.3, 0.6, turn + 0.3);
            }
        }
    }
    put.split_off(keep.len())
}

pub fn floats(p: &mut Place, land: &Land) {
    boats(p, land, &[(13.0, 5.0, 0.1, 7.0), (27.0, -5.2, 3.0, 7.5)]);
}

// ---- Kitewind ----

/// A kite on its rack or in the air: its middle at the origin, its nose along +z. Four kinds.
fn kite(b: &mut Builder, k: usize, big: f32) {
    let cloth = |i: usize| [Surface::Snow, Surface::Terracotta, Surface::Gold, Surface::Shutter, Surface::Frame][(k + i) % 5];
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * big;
    let mut both = |b: &mut Builder, s: Surface, p: Vec3, q: Vec3, r: Vec3| { let n = (q - p).cross(r - p).normalize_or(Vec3::Y); b.tri(s, p, q, r, n); b.tri(s, p, r, q, -n) };
    match k % 4 {
        0 => {
            // a diamond, quartered, with a long tail of bows
            let (t, l, r, d, m) = (v(0.0, 0.0, 1.2), v(-0.95, 0.12, 0.25), v(0.95, 0.12, 0.25), v(0.0, 0.0, -1.5), v(0.0, -0.10, 0.25));
            for (i, (p, q)) in [(t, l), (l, d), (d, r), (r, t)].into_iter().enumerate() { both(b, cloth(i % 2), m, p, q) }
            tube(b.mesh(Surface::Timber), &[t, m, d], |_| 0.02 * big, 5);
            tube(b.mesh(Surface::Timber), &[l, m, r], |_| 0.02 * big, 5);
        }
        1 => {
            // a box: two square bands of cloth on four sticks
            for (x, y) in [(-0.6f32, -0.6f32), (0.6, -0.6), (0.6, 0.6), (-0.6, 0.6)] { b.boxr(Surface::Timber, v(x, y, 0.0), Vec3::new(0.06, 0.06, 2.6) * big, Quat::IDENTITY) }
            for (i, z) in [-0.95f32, 0.95].into_iter().enumerate() {
                for a in 0..4 { let q = Quat::from_rotation_z(a as f32 * FRAC_PI_2); let w = |x: f32, h: f32| q * v(x * 0.6, -0.6, z + h * 0.34); both(b, cloth(i + a % 2), w(-1.0, -1.0), w(1.0, -1.0), w(1.0, 1.0)); both(b, cloth(i + a % 2), w(-1.0, -1.0), w(1.0, 1.0), w(-1.0, 1.0)) }
            }
        }
        2 => {
            // a bird, wings spread
            lump(b.mesh(cloth(0)), Vec3::ZERO, v(0.22, 0.16, 0.85), Quat::IDENTITY, 9, |_| 1.0);
            for s in [-1.0f32, 1.0] {
                for i in 0..7 { let a = 0.35 + 0.28 * i as f32; plume(b, cloth(1 + i % 2), v(s * 0.1, 0.0, 0.35), Vec3::new(s * a.sin().max(0.2), 0.10, a.cos() * 0.8).normalize(), Vec3::new(-a.cos() * s, 0.0, a.sin()).normalize(), big * (2.1 - 0.15 * i as f32), big * 0.24, 0.06) }
            }
            for u in [-0.35f32, 0.0, 0.35] { plume(b, cloth(1), v(0.0, 0.0, -0.6), Vec3::new(u, 0.0, -1.0).normalize(), Vec3::X, big * 1.3, big * 0.17, 0.0) }
        }
        _ => {
            // a great fish, hollow, that fills with wind
            let line: Vec<(f32, f32)> = (0..=9).map(|i| { let t = i as f32 / 9.0; (big * (0.20 + 0.62 * (t * PI * 0.9 + 0.35).sin().max(0.0) * (1.0 - 0.45 * t)), big * (1.7 - 3.6 * t)) }).rev().collect();
            lathe(b.mesh(cloth(0)), Mat4::IDENTITY, &line, 14, true);
            for i in 0..4 { let z = big * (1.1 - i as f32 * 0.65); let r = line.iter().min_by(|a, b| (a.1 - z).abs().total_cmp(&(b.1 - z).abs())).map_or(0.4, |l| l.0); lathe(b.mesh(cloth(1 + i % 2)), Mat4::IDENTITY, &[(r * 1.03, z - 0.14 * big), (r * 1.05, z), (r * 1.03, z + 0.14 * big)], 14, true) }
            for s in [-1.0f32, 1.0] { plume(b, cloth(2), v(s * 0.55, 0.0, 0.5), Vec3::new(s, 0.2, -0.6).normalize(), Vec3::new(0.5 * s, 0.0, 0.8).normalize(), big * 1.0, big * 0.22, 0.1); plume(b, cloth(2), v(0.0, 0.0, -1.8), Vec3::new(s * 0.6, 0.0, -1.0).normalize(), Vec3::X, big * 1.1, big * 0.24, 0.0); lump(b.mesh(Surface::Frame), v(s * 0.62, -0.22, 1.05), Vec3::splat(0.14 * big), Quat::IDENTITY, 7, |_| 1.0) }
        }
    }
    // its tail
    let tail: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v(0.35 * (t * 7.0).sin() * t, 0.9 * t * t + 0.15 * (t * 5.0).sin(), -1.5 - 3.2 * t) }).collect();
    if k % 4 != 1 {
        rope(b, &tail, 0.018 * big);
        for (i, p) in tail.iter().enumerate().skip(2).step_by(2) { for s in [-1.0f32, 1.0] { both(b, cloth(i / 2), *p, *p + v(s * 0.26, 0.0, 0.12), *p + v(s * 0.26, 0.0, -0.12)) } }
    }
}

fn kitewind(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let plain = Style { wall: Surface::Plaster, roof: Surface::Shutter, framed: true };
    village(&mut b, &mut small, land, &[plain, Style { roof: Surface::Terracotta, ..plain }], &[Surface::Snow, Surface::Frame, Surface::Terracotta, Surface::Gold], 701, [2, 0]);
    conveyor(&mut b, land, crate::sky::PEAKS.len());
    let top = |k: usize, x: f32, y: f32| (KITES[k].at + Vec2::new(x, y)).extend(KITES[k].high);
    // Kite Hill: the kite-makers' hall, open along its front, kites hung in it and on racks outside
    let c = top(0, -2.0, 15.0);
    b.boxa(Surface::Stone, c + Vec3::new(-11.5, -5.5, -1.5), c + Vec3::new(11.5, 6.5, 0.3));
    b.boxa(Surface::Door, c + Vec3::new(-11.0, -5.2, 0.3), c + Vec3::new(11.0, 6.0, 0.42));
    b.boxa(Surface::Plaster, c + Vec3::new(-11.0, 5.6, 0.3), c + Vec3::new(11.0, 6.0, 5.2));
    for s in [-1.0f32, 1.0] { b.boxa(Surface::Plaster, c + Vec3::new(s * 10.8 - 0.2, -5.0, 0.3), c + Vec3::new(s * 10.8 + 0.2, 6.0, 5.2)) }
    for i in 0..6 { let x = -10.6 + i as f32 * 4.24; b.boxa(Surface::Timber, c + Vec3::new(x - 0.2, -5.3, 0.3), c + Vec3::new(x + 0.2, -4.9, 5.3)); for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c + Vec3::new(x + e * 0.6, -5.1, 4.7), Vec3::new(1.5, 0.16, 0.2), Quat::from_rotation_y(e * 0.75)) } }
    hip_roof(&mut b, c + Vec3::Y * 0.4, 22.4, 11.6, 5.3, 4.4, 1.0, Surface::Shutter);
    for i in 0..4 { let mut k = Builder::new(); kite(&mut k, i, 0.9); crate::towns::put(&mut small, k, Mat4::from_rotation_translation(Quat::from_rotation_z(0.3 * i as f32) * Quat::from_rotation_x(0.2), c + Vec3::new(-7.6 + i as f32 * 5.0, 1.0, 3.6))) }
    for x in [-6.0f32, 2.5] {
        b.boxa(Surface::Door, c + Vec3::new(x - 2.2, -2.6, 1.2), c + Vec3::new(x + 2.2, -1.0, 1.32));
        for (e, f) in [(-2.0f32, -2.4f32), (2.0, -2.4), (-2.0, -1.2), (2.0, -1.2)] { b.boxa(Surface::Timber, c + Vec3::new(x + e - 0.07, f - 0.07, 0.4), c + Vec3::new(x + e + 0.07, f + 0.07, 1.2)) }
        for i in 0..4 { b.boxr([Surface::Snow, Surface::Terracotta, Surface::Gold, Surface::Frame][i], c + Vec3::new(x - 1.6 + i as f32 * 1.05, -1.8, 1.42), Vec3::new(0.8, 1.0, 0.2), Quat::from_rotation_z(0.1 * i as f32)) }
    }
    for (i, (x, y, t)) in [(-20.0f32, -2.0f32, 1.2f32), (16.0, -6.0, -0.5), (12.0, -17.0, 0.4)].into_iter().enumerate() {
        let (c, q) = (top(0, x, y), Quat::from_rotation_z(t));
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c + q * Vec3::new(s * 3.2, 0.0, 1.7), Vec3::new(0.16, 0.16, 3.6), q); b.boxr(Surface::Timber, c + q * Vec3::new(s * 3.2, 0.5, 1.0), Vec3::new(0.12, 0.12, 2.4), q * Quat::from_rotation_x(0.45)) }
        for z in [1.1f32, 3.3] { b.boxr(Surface::Timber, c + q * Vec3::new(0.0, 0.0, z), Vec3::new(6.8, 0.12, 0.12), q) }
        for e in [-1.0f32, 1.0] { let mut k = Builder::new(); kite(&mut k, i * 2 + (e > 0.0) as usize, 0.85); crate::towns::put(&mut small, k, Mat4::from_rotation_translation(q * Quat::from_rotation_x(-0.12), c + q * Vec3::new(e * 1.6, -0.2, 2.6))) }
    }
    flags(&mut small, land, KITES[0].at, 8.0, 71);
    // where they're let go from: a ramp of boards out over the edge, a wind-sock by it
    let c = top(0, -24.0, -14.0);
    b.boxr(Surface::Door, c + Vec3::new(-5.0, -3.0, 1.0), Vec3::new(12.0, 5.0, 0.22), Quat::from_rotation_z(0.55) * Quat::from_rotation_y(0.16));
    for k in 0..4 { let d = Quat::from_rotation_z(0.55) * Vec3::new(1.0 - k as f32 * 3.4, 0.0, 0.0); for s in [-2.2f32, 2.2] { let q = c + Vec3::new(-5.0, -3.0, 0.0) + d + Quat::from_rotation_z(0.55) * Vec3::Y * s + Vec3::X * 2.0; b.boxa(Surface::Timber, Vec3::new(q.x - 0.14, q.y - 0.14, land.at(q.truncate()) - 1.0), Vec3::new(q.x + 0.14, q.y + 0.14, c.z + 1.0 + k as f32 * 0.3)) } }
    let m = pole(&mut b, top(0, -18.0, -20.0), 8.0);
    lathe(small.mesh(Surface::Terracotta), Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, Vec3::new(0.75, 0.55, -0.2).normalize()), m), &[(0.75, 0.0), (0.62, 1.1), (0.46, 2.3), (0.30, 3.6)], 12, true);
    // Tether Rock: mooring posts for the biggest, a windlass, a mill
    let c = top(1, 0.0, 0.0);
    p.add(landmarks::windmill(21), set(top(1, 9.0, 12.0), 0.4), true);
    for i in 0..6 { let a = i as f32 / 6.0 * TAU + 0.5; let q = c + Vec3::new(a.cos() * 18.0, a.sin() * 18.0, 0.0); if a.sin() > 0.3 { continue } lathe(b.mesh(Surface::Stone), Mat4::from_translation(q), &[(1.0, -0.5), (0.9, 0.5), (0.5, 0.7), (0.42, 1.7), (0.62, 1.8), (0.62, 2.0), (0.001, 2.1)], 12, false); lathe(b.mesh(Surface::Gold), Mat4::from_translation(q), &[(0.45, 1.2), (0.55, 1.3), (0.45, 1.4)], 12, false) }
    for s in [-1.0f32, 1.0] { b.boxa(Surface::Timber, c + Vec3::new(s * 1.8 - 0.2, -6.4, 0.0), c + Vec3::new(s * 1.8 + 0.2, -5.6, 2.0)) }
    lathe(b.mesh(Surface::Thatch), Mat4::from_rotation_translation(Quat::from_rotation_y(FRAC_PI_2), c + Vec3::new(0.0, -6.0, 1.4)), &[(0.75, -1.4), (0.55, -1.2), (0.5, 0.0), (0.55, 1.2), (0.75, 1.4)], 16, true);
    house(&mut b, Mat4::from_rotation_translation(Quat::from_rotation_z(1.9), top(1, -12.0, 9.0)), 6.4, 6.0, 777, plain);
    flags(&mut small, land, KITES[1].at - Vec2::Y * 3.0, 7.0, 72);
    for (k, x, y) in [(0usize, -9.0f32, 6.0f32), (0, 8.0, 5.0), (0, 4.0, -22.0), (1, 6.0, -12.0), (1, -8.0, -9.0)] { lamp(&mut b, top(k, x, y), 2.8) }
    guardian(&mut b, top(0, -7.0, -21.0), 0.0, 0.9);
    guardian(&mut b, top(0, 7.0, -21.0), 0.0, 0.9);
    p.clear = country(&mut b, &mut small, land, plain, [Surface::Leaf, Surface::Gold], &KITES.each_ref().map(|q| (q.at, q.foot + 3.0)), 5, 71);
    stand(p, b);
    bridge(p, land, 0, 1);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    let r = run(land, &KITES[1], -1.1, 2.0);
    falls(&mut p.falls, &r, &KITES[1], -1.1, 2.0, 31);
    floats(p, land);
    rocks(p, land, Surface::Rock, 500, 1.2);
    grow(p, land, 900, 0.22, 0.12, 24.0);
}

// ---- Nestfall ----

/// One stair round the biggest tree: where it starts (an angle), how far each step goes round and up.
const TREAD: f32 = 1.35;
const RISE: f32 = 0.34;
pub const STAIR_FOOT: f32 = -FRAC_PI_2 + 0.35;

/// A place on the stair, `t` of the way up from ground so high.
pub fn stair(ground: f32, t: f32) -> Vec3 {
    let (c, r, _) = TREES[0];
    let out = r + 2.3;
    let a = STAIR_FOOT + (CANOPY - ground) / RISE * TREAD / out * t;
    (c + Vec2::from_angle(a) * out).extend(ground + (CANOPY - ground) * t)
}

/// A great tree: a fluted trunk on spreading roots, boughs, and a crown of leaves in clouds.
pub fn giant(b: &mut Builder, leaves: &mut Builder, c: Vec3, r: f32, tall: f32, k: i32) {
    let n = if crate::low() { 20 } else { 40 };
    let rows = [-3.0f32, 0.0, 1.5, 4.0, 9.0, 18.0, 28.0, 38.0, tall];
    sheet(b.mesh(Surface::Timber), rows.len(), n + 1, false, |i, j| {
        let (z, a) = (rows[i], j as f32 / n as f32 * TAU);
        let foot = (-z.max(0.0) / 3.2).exp();
        // (the one with the stair round it stands straight: there's no room for roots under the treads)
        let spread = if k == 0 { 0.10 } else { 1.0 };
        let flute = 1.0 + (0.05 + 0.30 * foot * spread) * (a * 7.0 + 0.5 * (z * 0.16 + k as f32).sin()).sin() + 0.05 * (a * 17.0 + z * 0.3).sin();
        let wide = r * (1.0 - 0.36 * (z / tall).max(0.0).powf(1.3)) * (1.0 + 0.75 * foot * spread) * flute;
        c + Vec3::new(a.cos() * wide, a.sin() * wide, z)
    });
    for i in 0..9 {
        let (a, z) = (i as f32 * 2.4 + k as f32, tall * (0.62 + 0.042 * i as f32));
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let l = 13.0 + 6.0 * hash(i, k, 2420);
        let line: Vec<Vec3> = (0..=6).map(|j| { let t = j as f32 / 6.0; c + Vec3::Z * (z + 7.0 * t.powf(1.4)) + d * (r * 0.4 + l * t) + Vec3::new((t * 4.0 + a).sin(), (t * 3.0).cos(), 0.0) * 0.8 * t }).collect();
        tube(b.mesh(Surface::Timber), &line, |t| r * (0.26 - 0.19 * t), 9);
        for j in 0..3 {
            let q = line[4 + j.min(2)] + Vec3::new(hash(i, j as i32, 2421) - 0.5, hash(i, j as i32 + 5, 2421) - 0.5, 0.6) * 4.0;
            let s = 5.2 + 3.4 * hash(i, j as i32 + 9, 2421);
            cloud(leaves, q, Vec3::new(s, s, s * 0.62), i * 7 + j as i32 + k);
        }
    }
    cloud(leaves, c + Vec3::Z * (tall + 5.0), Vec3::new(13.0, 13.0, 7.5), k + 99);
}

pub fn cloud(b: &mut Builder, c: Vec3, size: Vec3, k: i32) {
    crate::far::lump(b.mesh(Surface::Leaf), c, size, Quat::from_rotation_z(k as f32), if crate::low() { 7 } else { 15 }, |d| 0.72 + 0.50 * fbm(Vec2::new(d.x * 3.4 + k as f32 * 3.1, d.y * 3.4 + d.z * 4.0), 2422));
}

/// A house woven of withies, round, a mat over its door: a nest with a lid. Its front is -y.
fn nest_house(b: &mut Builder, at: Mat4, r: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let line: Vec<(f32, f32)> = (0..=10).map(|i| { let t = i as f32 / 10.0; (r * (1.0 - (t * 0.985).powf(2.4)).sqrt() * (0.86 + 0.22 * (t * PI).sin()), r * 1.25 * t) }).collect();
    lathe(b.mesh(Surface::Thatch), Mat4::from_rotation_translation(q, c), &line, 22, false);
    // the withies: hoops, laid crooked
    for i in 0..some(13) {
        let t = (i as f32 + 0.5) / some(13) as f32;
        let (w, z) = { let j = (t * 10.0) as usize; (line[j].0 * 1.03, line[j].1 + (t * 10.0).fract() * r * 0.125) };
        let tilt = Quat::from_rotation_x(0.16 * (hash(i, k, 2430) - 0.5)) * Quat::from_rotation_y(0.16 * (hash(i, k + 1, 2430) - 0.5));
        let hoop: Vec<Vec3> = (0..=20).map(|j| { let a = j as f32 / 20.0 * TAU; c + q * (Vec3::Z * z + tilt * Vec3::new(a.cos() * w, a.sin() * w, 0.0)) }).collect();
        tube(b.mesh(if i % 3 == 0 { Surface::Timber } else { Surface::Thatch }), &hoop, |_| 0.09, 5);
    }
    b.boxr(Surface::Door, v(0.0, -r * 0.93, 0.98), Vec3::new(1.15, 0.5, 1.95), q);
    let arch: Vec<Vec3> = (0..=12).map(|i| { let a = PI - i as f32 / 12.0 * PI; v(a.cos() * 0.82, -r * 0.93 - 0.3, 0.2 + a.sin().max(0.0) * 2.0) }).collect();
    tube(b.mesh(Surface::Timber), &arch, |_| 0.12, 6);
    for s in [-1.0f32, 1.0] { let a = -FRAC_PI_2 + s * 0.85; let t = q * Quat::from_rotation_z(s * 0.85); let w = v(a.cos() * r * 0.98, a.sin() * r * 0.98, 1.45); plate(b, Surface::LitGlass, w, 0.42, t, 0.10); let ring: Vec<Vec3> = (0..=14).map(|i| { let e = i as f32 / 14.0 * TAU; w + t * Vec3::new(e.cos() * 0.46, -0.06, e.sin() * 0.46) }).collect(); tube(b.mesh(Surface::Timber), &ring, |_| 0.07, 5) }
    for i in 0..5 { let a = -0.9 + 0.45 * i as f32; plume(b, [Surface::Frame, Surface::Snow, Surface::Gold][i % 3], v(0.0, 0.0, r * 1.2), q * Vec3::new(a.sin(), 0.2, a.cos()).normalize(), q * Vec3::new(a.cos(), 0.0, -a.sin()), 1.5, 0.2, 0.05) }
}

fn nestfall(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    // on the ground: a landing of woven houses among the roots
    let on = |x: f32, y: f32| land.on(TOWN + Vec2::new(x, y));
    for (i, (x, y, r)) in [(-18.0f32, -8.0f32, 3.6f32), (-19.0, 8.0, 3.2), (18.0, -9.0, 3.4), (20.0, 7.0, 3.8), (-9.0, 20.0, 3.1), (11.0, 20.0, 3.3)].into_iter().enumerate() { nest_house(&mut b, set(on(x, y), facing(Vec2::new(x, y), Vec2::ZERO)), r, i as i32) }
    flags(&mut small, land, TOWN, 10.0, 81);
    path(&mut small, land, &[TOWN - Vec2::Y * 50.0, TOWN - Vec2::Y * 9.0], 2.6, 81);
    let poles = [(9.0f32, 9.0f32), (-9.0, 9.5), (-10.5, -9.0), (10.0, -9.5)].map(|(x, y)| pole(&mut b, on(x, y), 5.4));
    for i in 0..4 { bunting(&mut small, poles[i], poles[(i + 1) % 4], &[Surface::Snow, Surface::Frame, Surface::Gold]) }
    stall(&mut b, set(on(9.0, -2.0), facing(Vec2::new(9.0, -2.0), Vec2::ZERO)), 5, Surface::Snow);
    stall(&mut b, set(on(-9.0, 1.0), facing(Vec2::new(-9.0, 1.0), Vec2::ZERO)), 0, Surface::Gold);
    for (x, y) in [(4.6f32, -16.0f32), (-4.6, -26.0), (4.6, -36.0), (7.0, 7.0)] { lamp(&mut b, on(x, y), 2.8) }
    // a fire with a kettle over it, logs to sit on
    let c = on(-4.8, 3.4);
    for i in 0..9 { let a = i as f32 / 9.0 * TAU; lump(b.mesh(Surface::Stone), c + Vec3::new(a.cos(), a.sin(), 0.12), Vec3::splat(0.26), Quat::from_rotation_z(a), 6, |_| 1.0) }
    b.cone(Surface::LitGlass, c + Vec3::Z * 0.1, 0.4, 0.9, 9);
    for i in 0..3 { let a = i as f32 / 3.0 * TAU; b.boxr(Surface::Timber, c + Vec3::new(a.cos() * 0.55, a.sin() * 0.55, 1.1), Vec3::new(0.08, 0.08, 2.6), Quat::from_rotation_z(a) * Quat::from_rotation_y(-0.45)) }
    lump(b.mesh(Surface::Iron), c + Vec3::Z * 1.35, Vec3::new(0.38, 0.38, 0.33), Quat::IDENTITY, 9, |_| 1.0);
    // the trees, and the stair up the biggest
    let mut leaves = Builder::new();
    for (i, (c, r, _)) in TREES.iter().enumerate() { giant(&mut b, &mut leaves, land.on(*c) - Vec3::Z * 0.5, *r, 58.0 - 3.0 * (i % 3) as f32, i as i32 * 13) }
    let ground = land.at(stair(0.0, 0.0).truncate());
    let n = ((CANOPY - ground) / RISE) as i32;
    let end = { let s = stair(ground, 1.0).truncate() - TREES[0].0; s.y.atan2(s.x) };
    let turn = TREAD / (TREES[0].1 + 2.3);
    for k in 0..n {
        let c = stair(ground, k as f32 / n as f32);
        let a = STAIR_FOOT + turn * (CANOPY - ground) / RISE * k as f32 / n as f32;
        let q = Quat::from_rotation_z(a);
        b.boxr(Surface::Door, c + Vec3::Z * 0.05, Vec3::new(3.0, 1.45, 0.16), q);
        if k % 3 == 0 { b.boxr(Surface::Timber, c + q * Vec3::X * 1.4 + Vec3::Z * 0.6, Vec3::new(0.11, 0.11, 1.2), q); b.boxr(Surface::Timber, c - q * Vec3::X * 0.4 - Vec3::Z * 0.5, Vec3::new(2.4, 0.18, 0.18), q * Quat::from_rotation_y(-0.35)) }
        if k % 12 == 6 { glow(&mut b, c + q * Vec3::X * 1.4 + Vec3::Z * 1.4, Vec3::new(0.17, 0.17, 0.22)) }
    }
    let rail: Vec<Vec3> = (0..=n).map(|k| { let c = stair(ground, k as f32 / n as f32); let d = (c.truncate() - TREES[0].0).normalize(); c + (d * 1.4).extend(1.15) }).collect();
    tube(b.mesh(Surface::Timber), &rail, |_| 0.05, 5);
    // the platforms: rings of boards about each trunk, open where the stair comes up
    let links = [(0usize, 1usize), (0, 2), (0, 3), (0, 4), (1, 3), (2, 4)];
    for (i, (c, r, out)) in TREES.iter().enumerate() {
        let c3 = c.extend(CANOPY);
        let segs = (out * 3.4) as i32;
        for k in 0..segs {
            let a = end + (k as f32 + 0.5) / segs as f32 * TAU;
            let q = Quat::from_rotation_z(a);
            let d = Vec3::new(a.cos(), a.sin(), 0.0);
            let back = (end - a).rem_euclid(TAU);
            // (over the stair's last turn: only its outer part's boarded)
            let from = if i == 0 && back < 9.5 * turn { r + 4.1 } else { r * 0.62 };
            let wide = TAU * out / segs as f32 + 0.05;
            b.boxr(Surface::Door, c3 + d * (from + out) / 2.0 - Vec3::Z * 0.06, Vec3::new(out - from, wide, 0.16), q);
            let gate = links.iter().filter(|(x, y)| *x == i || *y == i).any(|(x, y)| { let to = (TREES[if *x == i { *y } else { *x }].0 - *c).normalize(); to.distance(Vec2::from_angle(a)) * out < 2.4 });
            if !gate {
                b.boxr(Surface::Timber, c3 + d * (out - 0.2) + Vec3::Z * 0.5, Vec3::new(0.12, 0.12, 1.2), q);
                for h in [0.55f32, 1.08] { b.boxr(Surface::Timber, c3 + d * (out - 0.2) + Vec3::Z * h, Vec3::new(0.08, wide, 0.09), q) }
            }
            // (none across the last of the stair, at head height)
            if k % 5 == 0 && !(i == 0 && back < 4.2) { b.boxr(Surface::Timber, c3 + d * (r + out) / 2.0 - Vec3::Z * ((out - r) * 0.32 + 0.4), Vec3::new((out - r) * 1.15, 0.34, 0.34), q * Quat::from_rotation_y(-0.6)) }
            if k % 8 == 3 && !gate { glow(&mut b, c3 + d * (out - 0.2) + Vec3::Z * 1.38, Vec3::new(0.17, 0.17, 0.22)) }
        }
        // two or three nests on each
        for j in 0..if i == 0 { 3 } else { 2 } {
            let a = end + [1.9f32, 3.1, 4.6][j] + i as f32 * 0.9;
            let d = Vec2::from_angle(a);
            if links.iter().filter(|(x, y)| *x == i || *y == i).any(|(x, y)| (TREES[if *x == i { *y } else { *x }].0 - *c).normalize().distance(d) < 0.42) { continue }
            nest_house(&mut b, set((*c + d * (out - 3.9)).extend(CANOPY), a - FRAC_PI_2 + PI), 2.9, i as i32 * 5 + j as i32);
        }
    }
    let trunks: Vec<(Vec2, f32)> = TREES.iter().map(|t| (t.0, t.2)).chain([(Vec2::new(-44.0, -52.0), 10.0)]).collect();
    p.clear = country(&mut b, &mut small, land, Style { wall: Surface::Thatch, roof: Surface::Thatch, framed: false }, [Surface::Leaf, Surface::Frame], &trunks, 4, 81);
    stand(p, b);
    for (x, y) in links {
        let ((a, _, ra), (c, _, rc)) = (TREES[x], TREES[y]);
        let d = (c - a).normalize();
        crate::sky::rope_bridge(p, (a + d * (ra - 0.4)).extend(CANOPY + 0.04), (c - d * (rc - 0.4)).extend(CANOPY + 0.04), 0.13);
    }
    p.seen();
    p.seen_too(&leaves);
    for (_, m) in leaves.finish().parts { p.crown(m, [0.15, 0.30, 0.06], 3.4) }
    p.add(small.finish(), Mat4::IDENTITY, false);
    // eggs in a great open nest by the road, bigger than anybody
    let mut b = Builder::new();
    let c = land.on(Vec2::new(-44.0, -52.0));
    lathe(b.mesh(Surface::Thatch), Mat4::from_translation(c), &[(6.4, -0.6), (7.4, 0.8), (7.9, 1.9), (7.2, 2.5), (5.6, 1.7), (3.0, 1.0), (0.001, 0.9)], 30, false);
    for i in 0..some(90) { let a = hash(i, 1, 2440) * TAU; let t = hash(i, 2, 2440); b.boxr(if i % 4 == 0 { Surface::Timber } else { Surface::Thatch }, c + Vec3::new(a.cos() * (6.9 + 0.8 * t), a.sin() * (6.9 + 0.8 * t), 0.5 + 1.9 * t), Vec3::new(4.2, 0.13, 0.13), Quat::from_rotation_z(a + FRAC_PI_2 + 0.5 * (hash(i, 3, 2440) - 0.5)) * Quat::from_rotation_y(0.4 * (hash(i, 4, 2440) - 0.5))) }
    for (x, y, s, k) in [(-1.7f32, 0.8f32, 1.7f32, Surface::Frame), (1.9, 1.0, 1.55, Surface::Snow), (0.2, -1.9, 1.6, Surface::Plaster)] { lump(b.mesh(k), c + Vec3::new(x, y, 1.0 + s * 0.85), Vec3::new(s * 0.78, s * 0.78, s), Quat::from_rotation_x(0.15 * x), 14, |d| 1.0 - 0.10 * d.z) }
    // fallen feathers, longer than a boat
    for i in 0..some(14) { let q = Vec2::new(hash(i, 1, 2441) - 0.5, hash(i, 2, 2441) - 0.5) * 380.0; if land.inland(q) < 14.0 || land.road(q).0 < 6.0 || land.plot(q) < 2.0 { continue } let a = hash(i, 3, 2441) * TAU; plume(&mut b, [Surface::Frame, Surface::Snow, Surface::Gold][i as usize % 3], land.on(q) + Vec3::Z * 0.25, Vec3::new(a.cos(), a.sin(), 0.10).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), 5.0 + 3.0 * hash(i, 4, 2441), 0.7, 0.06) }
    stand(p, b);
    floats(p, land);
    rocks(p, land, Surface::Rock, 300, 0.9);
    grow(p, land, 1800, 0.10, 0.5, 30.0);
    // (nothing up through the platforms, or in the way at the stair's foot)
    let clear = |m: &Mat4| { let q = m.w_axis.truncate().truncate(); TREES.iter().all(|t| t.0.distance(q) > t.2 + 3.0) && !links.iter().any(|(x, y)| { let (a, c) = (TREES[*x].0, TREES[*y].0); let t = ((q - a).dot(c - a) / (c - a).length_squared()).clamp(0.0, 1.0); q.distance(a + (c - a) * t) < 5.0 }) };
    p.trees.retain(clear);
}

// ---- Copperstep ----

/// Winding gear over a shaft: a leaning frame, two wheels, ropes.
fn headframe(b: &mut Builder, c: Vec3, turn: f32, h: f32) {
    let q = Quat::from_rotation_z(turn);
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    for s in [-1.0f32, 1.0] {
        for (a, e) in [(v(s * 2.4, -2.4, -0.5), v(s * 1.2, -1.2, h)), (v(s * 2.4, 2.4, -0.5), v(s * 1.2, 1.2, h)), (v(s * 1.6, 9.0, -0.5), v(s * 1.2, 1.2, h - 0.6))] { b.boxr(Surface::Timber, (a + e) / 2.0, Vec3::new(a.distance(e), 0.42, 0.42), Quat::from_rotation_arc(Vec3::X, (e - a).normalize())) }
        let wheel = Mat4::from_rotation_translation(q * Quat::from_rotation_y(FRAC_PI_2), v(s * 0.55, 0.0, h + 1.0));
        lathe(b.mesh(Surface::Gold), wheel, &[(1.45, -0.12), (1.6, -0.16), (1.6, 0.16), (1.45, 0.12), (1.45, -0.12)], 24, true);
        for i in 0..4 { b.boxr(Surface::Gold, v(s * 0.55, 0.0, h + 1.0), Vec3::new(0.10, 0.10, 3.0), q * Quat::from_rotation_x(i as f32 * PI / 4.0)) }
        rope(b, &[v(s * 0.55, -1.5, h + 1.0), v(s * 0.55, -1.5, 0.4)], 0.05);
    }
    for z in [0.32f32, 0.66, 1.0] { let w = 2.4 - 1.2 * z; for (x, y, l, t) in [(0.0f32, -w, 2.0 * w, 0.0f32), (0.0, w, 2.0 * w, 0.0), (-w, 0.0, 2.0 * w, FRAC_PI_2), (w, 0.0, 2.0 * w, FRAC_PI_2)] { b.boxr(Surface::Timber, v(x, y, h * z), Vec3::new(l + 0.3, 0.26, 0.30), q * Quat::from_rotation_z(t)); b.boxr(Surface::Timber, v(x, y, h * (z - 0.16)), Vec3::new(l * 1.7, 0.14, 0.18), q * Quat::from_rotation_z(t) * Quat::from_rotation_y(0.85)) } }
    b.boxr(Surface::Door, v(0.0, 0.0, h + 0.1), Vec3::new(3.0, 3.4, 0.16), q);
    b.boxr(Surface::Stone, v(0.0, 0.0, 0.2), Vec3::new(3.4, 3.4, 0.8), q);
    b.boxr(Surface::Iron, v(0.0, 0.0, 0.62), Vec3::new(2.4, 2.4, 0.06), q);
}

fn copperstep(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let stone = Style { wall: Surface::Stone, roof: Surface::Slate, framed: true };
    village(&mut b, &mut small, land, &[stone, Style { wall: Surface::Brick, roof: Surface::Gold, framed: false }, Style { wall: Surface::Plaster, ..stone }], &[Surface::Slate, Surface::Gold, Surface::Frame], 801, [3, 4]);
    // the way in through the rim: an arch of dressed stone over the cutting, a copper sun on it
    let g = land.on(Vec2::new(0.0, -74.0));
    for s in [-1.0f32, 1.0] { b.boxa(Surface::Stone, g + Vec3::new(s * 6.6 - 1.7, -1.7, -2.0), g + Vec3::new(s * 6.6 + 1.7, 1.7, 9.0)); b.boxa(Surface::PaleStone, g + Vec3::new(s * 6.6 - 2.0, -2.0, 8.6), g + Vec3::new(s * 6.6 + 2.0, 2.0, 9.5)); glow(&mut b, g + Vec3::new(s * 4.6, -1.9, 4.2), Vec3::new(0.26, 0.26, 0.34)) }
    for i in 0..13 { let a = (i as f32 + 0.5) / 13.0 * PI; b.boxr(Surface::PaleStone, g + Vec3::new(a.cos() * 5.6, 0.0, 9.0 + a.sin() * 4.2), Vec3::new(1.7, 3.0, 1.6), Quat::from_rotation_y(FRAC_PI_2 - a)) }
    plate(&mut b, Surface::Gold, g + Vec3::new(0.0, -1.6, 13.6), 1.5, Quat::IDENTITY, 0.3);
    for i in 0..12 { let a = i as f32 / 12.0 * TAU; plume(&mut b, Surface::Gold, g + Vec3::new(a.cos() * 1.4, -1.7, 13.6 + a.sin() * 1.4), Vec3::new(a.cos(), 0.0, a.sin()), Vec3::new(-a.sin(), 0.0, a.cos()), 1.5, 0.28, 0.0) }
    // winding gear up on the steps, and works by the lake
    for (x, y, t, h) in [(-74.0f32, 40.0f32, 0.5f32, 11.0f32), (72.0, 66.0, -0.8, 13.0), (-20.0, 128.0, 2.8, 10.0)] { headframe(&mut b, land.on(Vec2::new(x, y)), t, h) }
    let w = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let c = w(30.0, 12.0);
    for (x, y, h) in [(0.0f32, 0.0f32, 12.0f32), (6.5, 1.5, 9.5)] {
        // smelters: fat bottles of brick with a fire in the belly
        lathe(b.mesh(Surface::Brick), Mat4::from_translation(c + Vec3::new(x, y, 0.0)), &[(3.0, -2.0), (3.0, 1.0), (2.8, 3.0), (2.0, 5.5), (1.2, h - 1.2), (1.15, h - 0.6), (1.5, h - 0.4), (1.5, h), (1.0, h)], 20, true);
        b.boxr(Surface::LitGlass, c + Vec3::new(x, y - 2.9, 0.9), Vec3::new(1.3, 0.5, 1.5), Quat::IDENTITY);
        b.boxr(Surface::Stone, c + Vec3::new(x, y - 2.95, 1.9), Vec3::new(2.1, 0.8, 0.5), Quat::IDENTITY);
        b.cyl(Surface::LitGlass, c + Vec3::new(x, y, h - 0.35), 0.95, 0.12, 12, true);
        for z in [2.2f32, 4.4] { lathe(b.mesh(Surface::Gold), Mat4::from_translation(c + Vec3::new(x, y, 0.0)), &[(if z < 3.0 { 2.95 } else { 2.45 }, z - 0.14), (if z < 3.0 { 3.05 } else { 2.45 }, z), (if z < 3.0 { 2.85 } else { 2.2 }, z + 0.14)], 20, false) }
    }
    for i in 0..some(26) { let q = c + Vec3::new(-6.0 + (i % 5) as f32 * 0.72, -3.0 + ((i / 5) % 3) as f32 * 0.42, 0.14 + (i / 15) as f32 * 0.26); b.boxr(Surface::Gold, q, Vec3::new(0.64, 0.32, 0.22), Quat::from_rotation_z(0.05 * (i % 3) as f32)) }
    // rails round the lake, trucks on them
    let track: Vec<Vec3> = (0..=40).map(|i| { let a = -2.2 + i as f32 / 40.0 * 4.6; let q = PIT + Vec2::from_angle(a) * 51.0; q.extend(land.at(q)) }).collect();
    for (i, s) in track.windows(2).enumerate() {
        let (m, d) = ((s[0] + s[1]) / 2.0, s[1] - s[0]);
        let q = Quat::from_rotation_arc(Vec3::X, d.normalize());
        for e in [-0.45f32, 0.45] { b.boxr(Surface::Iron, m + q * Vec3::Y * e + Vec3::Z * 0.17, Vec3::new(d.length() + 0.05, 0.09, 0.11), q) }
        for k in 0..some(5) { b.boxr(Surface::Timber, s[0] + d * (k as f32 + 0.5) / some(5) as f32 + Vec3::Z * 0.06, Vec3::new(0.26, 1.5, 0.13), q) }
        if [5, 6, 7, 20, 31].contains(&i) {
            b.boxr(Surface::Iron, m + Vec3::Z * 0.55, Vec3::new(1.9, 1.1, 0.12), q);
            for e in [-1.0f32, 1.0] { b.boxr(Surface::Door, m + q * Vec3::new(0.0, e * 0.6, 0.0) + Vec3::Z * 0.98, Vec3::new(1.9, 0.09, 0.8), q); b.boxr(Surface::Door, m + q * Vec3::new(e * 0.92, 0.0, 0.0) + Vec3::Z * 0.98, Vec3::new(0.09, 1.2, 0.8), q) }
            for k in 0..some(12) { lump(b.mesh(if i % 2 == 0 { Surface::Gold } else { Surface::Slate }), m + q * Vec3::new(hash(k, i as i32, 2130) * 1.5 - 0.75, hash(k, i as i32 + 3, 2130) * 0.9 - 0.45, 0.0) + Vec3::Z * (1.25 + 0.3 * hash(k, 7, 2130)), Vec3::splat(0.22), Quat::from_rotation_z(k as f32), 5, |d| 0.8 + 0.4 * fbm(Vec2::new(d.x * 3.0, d.y * 3.0 + d.z), 2131)) }
        }
    }
    // veins of green and raw copper in the steps, ladders from one to the next
    for i in 0..some(170) {
        let a = hash(i, 1, 2132) * TAU;
        let q = PIT + Vec2::from_angle(a) * (52.0 + 66.0 * hash(i, 2, 2132));
        if land.road(q).0 < 6.0 || land.slope(q).length() < 0.6 { continue }
        let s = 0.7 + 1.5 * hash(i, 3, 2132);
        lump(b.mesh(if i % 3 == 0 { Surface::Gold } else { Surface::Slate }), land.on(q) + Vec3::Z * 0.1, Vec3::new(s, s * 0.7, s * 0.6), Quat::from_rotation_z(a), 7, |d| 0.7 + 0.6 * fbm(Vec2::new(d.x * 2.6 + i as f32, d.y * 2.6 + d.z * 2.0), 2133));
    }
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU + 0.3;
        let d = Vec2::from_angle(a);
        if a.sin() < -0.75 { continue }
        for r in [62.0f32, 80.0, 98.0] {
            let (lo, hi) = (PIT + d * (r - 3.0), PIT + d * (r + 5.0));
            let (lo, hi) = (land.on(lo), land.on(hi));
            if hi.z - lo.z < 3.0 || hash(i, r as i32, 2134) < 0.4 { continue }
            let (way, side) = ((hi - lo).normalize(), Vec3::new(-d.y, d.x, 0.0));
            for e in [-0.35f32, 0.35] { b.boxr(Surface::Timber, (lo + hi) / 2.0 + side * e + Vec3::Z * 0.5, Vec3::new(lo.distance(hi) + 1.0, 0.09, 0.12), Quat::from_rotation_arc(Vec3::X, way)) }
            for k in 0..(lo.distance(hi) / 0.45) as i32 { b.boxr(Surface::Timber, lo + way * k as f32 * 0.45 + Vec3::Z * 0.5, Vec3::new(0.07, 0.7, 0.07), Quat::from_rotation_z(a)) }
        }
    }
    crane(&mut b, w(-34.0, 24.0), 0.4);
    // a jetty on the lake, and a statue all of copper out in the middle of it
    boards(&mut b, Vec3::new(-6.0, 6.0, 1.6), Vec3::new(-4.0, 34.0, 1.6), 1.3, 6.0);
    let c = PIT.extend(0.0);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(4.4, -6.0), (4.0, 0.6), (3.2, 0.9), (3.0, 2.2), (3.4, 2.5), (0.001, 2.6)], 20, false);
    let s = Surface::Gold;
    lathe(b.mesh(s), Mat4::from_translation(c), &[(1.5, 2.6), (1.25, 4.6), (0.95, 6.6), (1.2, 8.4), (0.5, 9.2), (0.42, 9.5)], 16, false);
    lump(b.mesh(s), c + Vec3::Z * 10.3, Vec3::new(0.75, 0.82, 0.95), Quat::IDENTITY, 12, |_| 1.0);
    b.cone(s, c + Vec3::Z * 10.8, 1.1, 0.5, 14);
    lump(b.mesh(Surface::LitGlass), c + Vec3::new(0.0, -0.95, 10.95), Vec3::splat(0.16), Quat::IDENTITY, 6, |_| 1.0);
    tube(b.mesh(s), &[c + Vec3::new(1.1, 0.0, 8.0), c + Vec3::new(2.1, -0.4, 8.8), c + Vec3::new(2.3, -0.6, 10.8)], |t| 0.36 - 0.1 * t, 9);
    tube(b.mesh(s), &[c + Vec3::new(-1.1, 0.0, 8.0), c + Vec3::new(-1.8, -0.7, 6.8), c + Vec3::new(-1.2, -1.4, 6.0)], |t| 0.36 - 0.1 * t, 9);
    b.boxr(Surface::Timber, c + Vec3::new(2.3, -0.6, 11.2), Vec3::new(0.16, 0.16, 3.4), Quat::from_rotation_x(0.2));
    tube(b.mesh(Surface::Slate), &(0..=8).map(|i| { let a = -0.8 + i as f32 * 0.2; c + Vec3::new(2.3, -0.9 + a.sin() * 1.6, 11.3 + a.cos() * 1.6) }).collect::<Vec<_>>(), |t| 0.17 - 0.13 * (2.0 * t - 1.0).abs(), 6);
    for (x, y) in [(6.0f32, -100.0f32), (-6.0, -60.0), (6.0, -34.0), (12.0, 4.0), (-14.0, 4.0)] { lamp(&mut b, w(x, y), 2.9) }
    p.clear = country(&mut b, &mut small, land, stone, [Surface::Leaf, Surface::Gold], &[(PIT, 128.0)], 4, 85);
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    p.float(Craft::Dory(3), set(Vec3::new(-9.0, 30.0, 0.0), 1.2), 5.0);
    floats(p, land);
    rocks(p, land, Surface::Rock, 500, 1.1);
    grow(p, land, 700, 0.14, 0.06, 8.0);
}

// ---- Drumreef ----

/// A drum, `r` across from its middle and `h` high: staves, a skin, ropes laced down it, painted bands.
fn drum(b: &mut Builder, c: Vec3, q: Quat, r: f32, h: f32, paint: Surface) {
    let at = Mat4::from_rotation_translation(q, c);
    lathe(b.mesh(paint), at, &[(r * 0.90, 0.0), (r * 1.02, h * 0.3), (r * 1.04, h * 0.5), (r * 1.02, h * 0.7), (r * 0.94, h)], 24, false);
    lathe(b.mesh(Surface::Frame), at, &[(r * 0.98, h * 0.98), (r * 0.96, h * 1.03), (0.001, h * 1.04)], 24, false);
    for z in [0.06f32, 0.94] { lathe(b.mesh(Surface::Timber), at, &[(r * 0.95, h * z - 0.05 * r), (r * 1.05, h * z), (r * 0.95, h * z + 0.05 * r)], 24, true) }
    let n = if crate::low() { 10 } else { 18 };
    for i in 0..n {
        let (a, e) = (i as f32 / n as f32 * TAU, (i as f32 + 0.5) / n as f32 * TAU);
        let v = |a: f32, z: f32| at.transform_point3(Vec3::new(a.cos() * r * 1.05, a.sin() * r * 1.05, h * z));
        rope(b, &[v(a, 0.92), v(e, 0.5), v(a, 0.08)], 0.018 * r.max(1.0));
        lump(b.mesh(Surface::Gold), v(a, 0.92), Vec3::splat(0.05 * r.max(1.0)), Quat::IDENTITY, 5, |_| 1.0);
    }
}

/// Their houses: a drum on legs, a hat of thatch over it, a ladder up. The front is -y.
fn drum_house(b: &mut Builder, at: Mat4, r: f32, k: usize) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    for i in 0..6 { let a = i as f32 / 6.0 * TAU; b.boxr(Surface::Timber, v(a.cos() * r * 0.82, a.sin() * r * 0.82, -1.0), Vec3::new(0.24, 0.24, 5.0), q) }
    lathe(b.mesh(Surface::Door), Mat4::from_rotation_translation(q, v(0.0, 0.0, 1.35)), &[(r + 1.1, 0.0), (r + 1.1, 0.16), (0.001, 0.16)], 22, false);
    drum(b, v(0.0, 0.0, 1.5), q, r, 2.7, [Surface::Terracotta, Surface::Slate, Surface::Snow, Surface::Gold][k % 4]);
    let hat: Vec<(f32, f32)> = (0..=6).map(|i| { let t = i as f32 / 6.0; ((r + 1.2) * (1.0 - t).powf(0.85).max(0.02), 4.1 + 2.6 * t) }).collect();
    lathe(b.mesh(Surface::Thatch), Mat4::from_rotation_translation(q, c), &hat, 22, true);
    b.boxr(Surface::Door, v(0.0, -r * 1.0, 2.6), Vec3::new(1.1, 0.4, 2.0), q);
    for s in [-1.0f32, 1.0] { let t = q * Quat::from_rotation_z(s * 0.8); plate(b, Surface::LitGlass, c + t * Vec3::new(0.0, -r * 1.0, 2.9), 0.42, t, 0.14) }
    for i in 0..5 { b.boxr(Surface::Door, v(0.0, -r - 1.2 - 0.34 * (4 - i) as f32, 0.12 + 0.29 * i as f32), Vec3::new(1.6, 0.42, 0.12), q) }
    for i in 0..9 { let a = i as f32 / 9.0 * TAU; if (a - 1.5 * PI).abs() < 0.5 { continue } b.boxr(Surface::Timber, v(a.cos() * (r + 1.0), a.sin() * (r + 1.0), 1.95), Vec3::new(0.09, 0.09, 1.0), q) }
}

/// An arch of coral over the water, `w` across and `h` high: branches, sponges and fans on it.
fn coral_arch(b: &mut Builder, c: Vec3, turn: f32, w: f32, h: f32, k: i32) {
    let q = Quat::from_rotation_z(turn);
    let line: Vec<Vec3> = (0..=16).map(|i| { let a = PI * i as f32 / 16.0; c + q * Vec3::new(-a.cos() * w / 2.0, 0.5 * (a * 3.0 + k as f32).sin(), a.sin().powf(0.8) * h - 4.0 * (1.0 - a.sin()).powi(3)) }).collect();
    let main = [Surface::Terracotta, Surface::Snow, Surface::Bloom][k as usize % 2];
    crate::far::tube(b.mesh(main), &line, |t| w * (0.075 + 0.03 * (t * 23.0 + k as f32).sin() + 0.05 * (2.0 * t - 1.0).powi(4)), if crate::low() { 7 } else { 14 });
    for i in 0..some(34) {
        let t = 0.06 + 0.88 * hash(i, k, 2220);
        let p = line[(t * 16.0) as usize];
        let up = (p - c - q * Vec3::Z * h * 0.3).normalize_or(Vec3::Z);
        let s = 0.5 + 1.1 * hash(i, k + 1, 2220);
        let side = q * Vec3::new(hash(i, k + 2, 2220) - 0.5, hash(i, k + 3, 2220) - 0.5, 0.2) * 1.2;
        let d = (up + side).normalize();
        match i % 3 {
            0 => for e in [-0.5f32, 0.0, 0.5] { let f = (d + q * Vec3::new(e, 0.3 * e, 0.0)).normalize(); tube(b.mesh([Surface::Terracotta, Surface::Gold, Surface::Snow][i as usize / 3 % 3]), &[p, p + d * s * 0.9, p + d * s * 1.1 + f * s * 1.1], |t| s * (0.16 - 0.08 * t), 6) },
            1 => lump(b.mesh([Surface::Gold, Surface::Frame, Surface::Slate][i as usize / 3 % 3]), p + d * s * 0.6, Vec3::splat(s * 0.55), Quat::IDENTITY, 7, |v| 0.85 + 0.2 * (v.x * 9.0).sin() * (v.y * 9.0).sin()),
            _ => plume(b, [Surface::Snow, Surface::Slate, Surface::Terracotta][i as usize / 3 % 3], p + d * 0.4, d, d.any_orthonormal_vector(), s * 2.0, s * 0.7, 0.1),
        }
    }
}

fn drumreef(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let toward = |x: f32, y: f32, tx: f32, ty: f32| set(on(x, y), facing(Vec2::new(x, y), Vec2::new(tx, ty)));
    for (i, (x, y, r)) in [(-19.0f32, -156.0f32, 3.2f32), (-22.0, -137.0, 3.5), (20.0, -157.0, 3.4), (22.0, -136.0, 3.1), (-40.0, -150.0, 2.9), (41.0, -148.0, 3.0)].into_iter().enumerate() { drum_house(&mut b, toward(x, y, 0.0, -144.0), r, i) }
    for (i, (x, y)) in [(-160.0f32, 100.0f32), (-172.0, 74.0), (-142.0, 108.0), (160.0, 100.0), (172.0, 76.0), (143.0, 109.0), (-14.0, 190.0), (15.0, 189.0)].into_iter().enumerate() { let (tx, ty) = if x < -100.0 { (-140.0, 80.0) } else if x > 100.0 { (140.0, 80.0) } else { (0.0, 160.0) }; drum_house(&mut b, toward(x, y, tx, ty), 3.0 + 0.2 * (i % 3) as f32, i + 2) }
    flags(&mut small, land, TOWN, 10.0, 91);
    path(&mut small, land, &[TOWN - Vec2::Y * 50.0, TOWN - Vec2::Y * 9.0], 2.6, 91);
    path(&mut small, land, &[TOWN + Vec2::Y * 9.0, Vec2::new(0.0, -104.0)], 2.6, 92);
    let poles = [(9.0f32, -135.0f32), (-9.0, -134.5), (-10.5, -153.0), (10.0, -153.5)].map(|(x, y)| pole(&mut b, on(x, y), 5.6));
    for i in 0..4 { bunting(&mut small, poles[i], poles[(i + 1) % 4], &[Surface::Terracotta, Surface::Gold, Surface::Slate, Surface::Snow]) }
    stall(&mut b, toward(9.0, -146.0, 0.0, -144.0), 1, Surface::Terracotta);
    stall(&mut b, toward(-9.0, -143.0, 0.0, -144.0), 0, Surface::Slate);
    for (x, y) in [(4.6f32, -168.0f32), (-4.6, -178.0), (4.6, -124.0), (-4.6, -114.0)] { lamp(&mut b, on(x, y), 2.7) }
    // the walks, and the stage they meet at
    let start = (0..120).map(|k| -112.0 + k as f32 * 0.5).find(|&y| land.at(Vec2::new(0.0, y)) < DECK - 0.12).unwrap_or(-90.0) - 1.5;
    for (k, [x, y, u, v]) in WALKS.into_iter().enumerate() {
        let (a, c) = if k == 0 { (Vec2::new(x, start), Vec2::new(u, v - 13.0)) } else {
            let (a, c) = (Vec2::new(x, y), Vec2::new(u, v));
            let d = (c - a).normalize();
            let far = (0..200).map(|i| i as f32 * 0.5).find(|s| land.at(a + d * (a.distance(c) - s)) < DECK - 0.12).unwrap_or(0.0);
            (a + d * 13.0, c - d * (far - 1.5))
        };
        boards(&mut b, a.extend(DECK), c.extend(DECK), 1.6, 6.0);
    }
    let c = LAGOON.extend(DECK);
    lathe(b.mesh(Surface::Door), Mat4::from_translation(c), &[(14.0, -0.3), (14.0, 0.0), (0.001, 0.0)], 40, false);
    for i in 0..18 { let a = i as f32 / 18.0 * TAU; b.cyl(Surface::Timber, c + Vec3::new(a.cos() * 13.2, a.sin() * 13.2, -8.0), 0.2, 7.9, 8, true) }
    for i in 0..5 { b.cyl(Surface::Timber, c + Vec3::new((i as f32 * 1.26).cos() * 6.0, (i as f32 * 1.26).sin() * 6.0, -8.0), 0.2, 7.9, 8, true) }
    drum(&mut b, c + Vec3::new(0.0, 6.6, 0.0), Quat::IDENTITY, 3.4, 2.9, Surface::Terracotta);
    for (x, y, r, h, s) in [(-6.6f32, 4.0f32, 1.7f32, 2.3f32, Surface::Slate), (6.6, 4.0, 1.7, 2.3, Surface::Snow), (-8.6, -0.6, 1.1, 1.7, Surface::Gold), (8.6, -0.6, 1.1, 1.7, Surface::Gold), (-9.0, -4.2, 0.7, 1.2, Surface::Terracotta), (9.0, -4.2, 0.7, 1.2, Surface::Terracotta)] { drum(&mut b, c + Vec3::new(x, y, 0.0), Quat::IDENTITY, r, h, s) }
    // two hung in frames, as big as houses, and beaters by them
    for s in [-1.0f32, 1.0] {
        let m = c + Vec3::new(s * 4.4, 11.0, 0.0);
        for e in [-1.0f32, 1.0] { b.boxa(Surface::Timber, m + Vec3::new(e * 3.4 - 0.25, -0.25, 0.0), m + Vec3::new(e * 3.4 + 0.25, 0.25, 7.6)) }
        b.boxa(Surface::Timber, m + Vec3::new(-4.0, -0.3, 7.3), m + Vec3::new(4.0, 0.3, 7.8));
        drum(&mut b, m + Vec3::new(0.0, 1.0, 4.0), Quat::from_rotation_x(FRAC_PI_2), 2.7, 2.0, if s < 0.0 { Surface::Slate } else { Surface::Snow });
        for i in 0..3 { rope(&mut b, &[m + Vec3::new(-1.5 + 1.5 * i as f32, 0.0, 7.3), m + Vec3::new(-1.0 + 1.0 * i as f32, 0.0, 6.4)], 0.05) }
        plume(&mut b, Surface::Gold, m + Vec3::Z * 7.8, Vec3::Z, Vec3::X, 1.8, 0.4, 0.0);
        tube(b.mesh(Surface::Timber), &[c + Vec3::new(s * 3.6, 2.6, 0.1), c + Vec3::new(s * 4.4, 4.6, 0.3)], |_| 0.07, 6);
        lump(b.mesh(Surface::Frame), c + Vec3::new(s * 4.45, 4.7, 0.3), Vec3::splat(0.26), Quat::IDENTITY, 7, |_| 1.0);
    }
    for i in 0..10 { let a = -FRAC_PI_2 + 0.5 + i as f32 / 9.0 * (TAU - 1.0); if WALKS.iter().skip(1).any(|w| (Vec2::new(w[2], w[3]) - LAGOON).normalize().distance(Vec2::from_angle(a)) < 0.22) { continue } let q = pole(&mut b, c + Vec3::new(a.cos() * 13.2, a.sin() * 13.2, 0.0), 4.4); glow(&mut b, q - Vec3::Z * 0.5 - Vec3::new(a.cos(), a.sin(), 0.0) * 0.5, Vec3::new(0.24, 0.24, 0.30)) }
    // the reef: arches over the ways in, heads of coral in the shallows
    for (i, (x, y, t, w, h)) in [(-78.0f32, -40.0f32, 0.9f32, 26.0f32, 15.0f32), (80.0, -42.0, -0.9, 28.0, 17.0), (-70.0, 128.0, -0.7, 22.0, 12.0), (72.0, 130.0, 0.7, 24.0, 14.0), (0.0, 84.0, 0.0, 16.0, 11.0)].into_iter().enumerate() { coral_arch(&mut b, Vec3::new(x, y, -1.0), t, w, h, i as i32 + 3) }
    p.clear = country(&mut b, &mut small, land, Style { wall: Surface::Door, roof: Surface::Thatch, framed: false }, [Surface::Leaf, Surface::Terracotta], &[], 3, 91);
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    let mut b = Builder::new();
    for i in 0..some(260) {
        let q = LAGOON + Vec2::from_angle(hash(i, 1, 2221) * TAU) * (24.0 + 120.0 * hash(i, 2, 2221));
        let z = land.at(q);
        if !(-3.6..-0.6).contains(&z) || WALKS.iter().any(|w| { let (s, e) = (Vec2::new(w[0], w[1]), Vec2::new(w[2], w[3])); let t = ((q - s).dot(e - s) / (e - s).length_squared()).clamp(0.0, 1.0); q.distance(s + (e - s) * t) < 3.0 }) { continue }
        let s = 0.8 + 1.4 * hash(i, 3, 2221);
        let c = q.extend(z - 0.1);
        match i % 4 {
            0 => crate::far::coral(&mut b, c, s * 1.2, i),
            1 => lump(b.mesh([Surface::Gold, Surface::Snow, Surface::Frame][i as usize / 4 % 3]), c, Vec3::new(s, s, s * 0.6), Quat::IDENTITY, 8, |d| 0.9 + 0.10 * (d.x * 14.0).sin() * (d.y * 14.0).cos()),
            2 => for j in 0..5 { let a = j as f32 * 1.26; tube(b.mesh([Surface::Slate, Surface::Terracotta][i as usize / 4 % 2]), &[c, c + Vec3::new(a.cos() * 0.4, a.sin() * 0.4, 1.0) * s], |t| s * (0.13 + 0.07 * t), 7) },
            _ => for j in 0..3 { let a = j as f32 * 1.1 + i as f32; plume(&mut b, [Surface::Terracotta, Surface::Snow][i as usize / 4 % 2], c, Vec3::new(a.cos() * 0.25, a.sin() * 0.25, 1.0).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), s * 1.5, s * 0.6, 0.08) },
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, false);
    for (k, (x, y, t)) in [(9.0f32, -60.0f32, 0.4f32), (-14.0, -20.0, 2.0), (-60.0, 40.0, 1.0), (52.0, 20.0, 2.6)].into_iter().enumerate() { p.float(Craft::Dory(k), set(Vec3::new(x, y, 0.0), t), 5.0) }
    floats(p, land);
    grow(p, land, 2600, 0.42, 0.0, 20.0);
}

// ---- Thistledown ----

/// A dandelion clock, `h` high and its head `r` across from its middle: a hollow stem, and seeds standing out all round, each with its own
/// little parasol. `bare`: how much of it's blown away (0 to 1).
fn clock(b: &mut Builder, c: Vec3, h: f32, r: f32, bare: f32, k: i32) {
    let lean = Vec3::new((k as f32 * 1.7).cos(), (k as f32 * 2.3).sin(), 0.0) * h * 0.06;
    let top = c + lean + Vec3::Z * h;
    tube(b.mesh(Surface::Shutter), &(0..=7).map(|i| { let t = i as f32 / 7.0; c - Vec3::Z * 0.4 + lean * t * t + Vec3::Z * (h + 0.4) * t }).collect::<Vec<_>>(), |t| r * (0.12 - 0.03 * t), 9);
    lump(b.mesh(Surface::Door), top, Vec3::splat(r * 0.24), Quat::IDENTITY, 8, |_| 1.0);
    for i in 0..6 { let a = i as f32 / 6.0 * TAU; plume(b, Surface::Shutter, top - Vec3::Z * r * 0.12, Vec3::new(a.cos(), a.sin(), -0.9).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), r * 0.75, r * 0.09, 0.0) }
    let n = if crate::low() { 46 } else { (150.0 * (r / 3.0).min(1.3)) as i32 };
    for i in 0..n {
        if hash(i, k, 2520) < bare { continue }
        let z = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
        let a = i as f32 * 2.39996;
        let d = Vec3::new(a.cos() * (1.0 - z * z).sqrt(), a.sin() * (1.0 - z * z).sqrt(), z);
        if z < -0.9 { continue }
        seed(b, top + d * r * 0.24, d, r * 0.76, r * 0.20, if crate::low() { 4 } else { 7 });
    }
    // leaves at its foot
    for i in 0..5 { let a = i as f32 / 5.0 * TAU + k as f32; plume(b, Surface::Leaf, c, Vec3::new(a.cos(), a.sin(), 0.45).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), r * 1.3, r * 0.24, 0.25) }
}

/// One seed: a stalk out along `d`, and a ring of fine hairs at the end of it.
fn seed(b: &mut Builder, c: Vec3, d: Vec3, long: f32, wide: f32, hairs: usize) {
    let end = c + d * long;
    let x = d.any_orthonormal_vector();
    let y = d.cross(x);
    let t = wide * 0.055;
    b.tri(Surface::Frame, c + x * t, c - x * t, end, y);
    b.tri(Surface::Frame, c - x * t, c + x * t, end, -y);
    for i in 0..hairs {
        let a = i as f32 / hairs as f32 * TAU;
        let o = x * a.cos() + y * a.sin();
        let s = x * -a.sin() + y * a.cos();
        let tip = end + o * wide + d * wide * 0.45;
        b.tri(Surface::Frame, end, tip + s * wide * 0.30, tip - s * wide * 0.30, (d - o * 0.4).normalize());
        b.tri(Surface::Frame, end, tip - s * wide * 0.30, tip + s * wide * 0.30, (o * 0.4 - d).normalize());
    }
}

fn thistledown(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let thatch = Style { wall: Surface::Plaster, roof: Surface::Thatch, framed: true };
    village(&mut b, &mut small, land, &[thatch, Style { framed: false, ..thatch }, Style { wall: Surface::Stone, ..thatch }], &[Surface::Frame, Surface::Bloom, Surface::Gold], 901, [2, 4]);
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    // the spinning barn, sheets of cloth out to dry all down the hill from it
    let c = on(46.0, -70.0);
    b.boxa(Surface::Stone, c + Vec3::new(-10.5, -5.5, -2.0), c + Vec3::new(10.5, 5.5, 0.8));
    b.boxa(Surface::Plaster, c + Vec3::new(-10.0, -5.0, 0.8), c + Vec3::new(10.0, 5.0, 5.2));
    for i in 0..6 { for y in [-5.1f32, 5.1] { b.boxa(Surface::Timber, c + Vec3::new(-10.0 + i as f32 * 4.0 - 0.2, y - 0.14, 0.6), c + Vec3::new(-10.0 + i as f32 * 4.0 + 0.2, y + 0.14, 5.3)) } }
    landmarks::gable_roof(&mut b, c, 20.0, 10.0, 5.2, 5.0, 1.0, Surface::Thatch, Surface::Plaster);
    b.boxa(Surface::Door, c + Vec3::new(-2.0, -5.25, 0.3), c + Vec3::new(2.0, -4.95, 4.0));
    for x in [-7.8f32, -4.2, 4.2, 7.8] { arched(&mut b, c + Vec3::new(x, -5.0, 1.7), -Vec3::Y, 1.2, 2.5) }
    for (i, (x, y)) in [(36.0f32, -46.0f32), (52.0, -44.0), (68.0, -40.0), (40.0, -34.0), (58.0, -30.0)].into_iter().enumerate() {
        let (a, e) = (on(x - 5.0, y), on(x + 5.0, y + 1.0));
        for q in [a, e] { b.boxa(Surface::Timber, q + Vec3::new(-0.09, -0.09, -0.4), q + Vec3::new(0.09, 0.09, 3.5)) }
        rope(&mut b, &[a + Vec3::Z * 3.4, (a + e) / 2.0 + Vec3::Z * 3.15, e + Vec3::Z * 3.4], 0.03);
        for s in 0..2 { sheet(small.mesh([Surface::Frame, Surface::Bloom, Surface::Snow][(i + s) % 3]), 7, 10, true, |r, j| { let (u, v) = (j as f32 / 9.0, r as f32 / 6.0); let t = 0.06 + 0.46 * s as f32 + 0.42 * u; a.lerp(e, t) + Vec3::Z * (3.25 - 2.6 * v) + Vec3::Y * (0.35 * (u * 7.0 + i as f32).sin() * v + 0.5 * v * v) }) }
    }
    // the clocks: a grove of great ones up the hill, the biggest with a stair of pegs and a crow's nest under its head
    let great = on(20.0, 92.0);
    clock(&mut small, great, 26.0, 8.5, 0.0, 1);
    b.cyl(Surface::Shutter, great - Vec3::Z * 0.5, 0.95, 24.0, 14, false);
    for i in 0..10 { let a = i as f32 / 10.0 * TAU; seat(&mut small, great + Vec3::new(a.cos() * 7.0, a.sin() * 7.0, on(20.0 + a.cos() * 7.0, 92.0 + a.sin() * 7.0).z - great.z), a - FRAC_PI_2) }
    flags(&mut small, land, Vec2::new(20.0, 92.0), 9.5, 96);
    let mut put: Vec<(Vec2, f32)> = vec![(Vec2::new(20.0, 92.0), 9.0), (Vec2::new(46.0, -70.0), 14.0), (Vec2::new(52.0, -40.0), 20.0)];
    let mut n = 0;
    for i in 0..900 {
        let q = Vec2::new(hash(i, 1, 2521) - 0.5, hash(i, 2, 2521) - 0.5) * 420.0;
        let big = hash(i, 3, 2521).powi(2);
        let r = 1.3 + 4.2 * big;
        if land.inland(q) < 14.0 || land.road(q).0 < 4.0 + r || land.plot(q) < r + 1.0 || put.iter().any(|(o, s)| o.distance(q) < (r + s) * 1.05 + 1.0) { continue }
        put.push((q, r));
        let c = on(q.x, q.y);
        clock(&mut small, c, 3.0 + 13.0 * big + 2.0 * hash(i, 4, 2521), r, if i % 7 == 0 { 0.6 } else { 0.06 }, i);
        b.cyl(Surface::Shutter, c - Vec3::Z * 0.4, r * 0.11, 3.5, 7, false);
        n += 1;
        if n > if crate::low() { 48 } else { 84 } { break }
    }
    // small ones and yellow flowers in the grass; bales of down on carts
    for i in 0..some(700) {
        let q = Vec2::new(hash(i, 1, 2522) - 0.5, hash(i, 2, 2522) - 0.5) * 400.0;
        if land.inland(q) < 10.0 || land.road(q).0 < 2.6 || land.plot(q) < -4.0 || fbm(q / 17.0, 2523) < 0.48 { continue }
        let c = on(q.x, q.y);
        if i % 4 == 0 { let h = 0.7 + 0.5 * hash(i, 3, 2522); small.boxr(Surface::Shutter, c + Vec3::Z * h / 2.0, Vec3::new(0.04, 0.04, h), Quat::IDENTITY); lump(small.mesh(Surface::Frame), c + Vec3::Z * h, Vec3::splat(0.17), Quat::IDENTITY, 6, |_| 1.0) }
        else { blossom(&mut small, c + Vec3::Z * 0.32, 0.15, 2); small.boxr(Surface::Leaf, c + Vec3::Z * 0.08, Vec3::new(0.34, 0.14, 0.05), Quat::from_rotation_z(i as f32)) }
    }
    for (x, y, t) in [(30.0f32, -80.0f32, 0.4f32), (62.0, -78.0, 2.0)] { let c = on(x, y); for i in 0..5 { lump(b.mesh(Surface::Frame), c + Vec3::new((i % 3) as f32 * 1.5 - 1.5, (i / 3) as f32 * 1.3, 0.7 + (i / 3) as f32 * 0.2), Vec3::new(0.85, 0.75, 0.75), Quat::from_rotation_z(t + i as f32), 9, |d| 0.9 + 0.14 * fbm(Vec2::new(d.x * 6.0, d.y * 6.0 + d.z * 4.0), 2524)) } }
    p.add(landmarks::windmill(33), set(on(-96.0, 40.0), 0.5), true);
    house(&mut b, set(on(-74.0, 22.0), 1.0), 7.0, 6.4, 977, thatch);
    for (x, y) in [(6.0f32, -100.0f32), (-6.0, -66.0), (12.0, -20.0), (4.0, 30.0)] { lamp(&mut b, on(x, y), 2.8) }
    let clocks: Vec<(Vec2, f32)> = put.clone();
    p.clear = country(&mut b, &mut small, land, thatch, [Surface::Leaf, Surface::Snow], &clocks, 6, 95);
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    floats(p, land);
    rocks(p, land, Surface::Rock, 250, 0.8);
    grow(p, land, 500, 0.16, 0.05, 40.0);
}

// ---- Thunderhead ----

/// A rod to catch the lightning: a mast of copper on glass feet, rings and a ball at the top.
fn rod(b: &mut Builder, c: Vec3, h: f32) {
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(2.2, -1.0), (2.2, 0.5), (1.6, 0.9), (1.5, 1.6), (0.001, 1.7)], 14, false);
    for i in 0..4 { let a = i as f32 * FRAC_PI_2 + 0.4; lathe(b.mesh(Surface::Glass), Mat4::from_translation(c + Vec3::new(a.cos() * 0.8, a.sin() * 0.8, 1.6)), &[(0.34, 0.0), (0.22, 0.2), (0.34, 0.4), (0.22, 0.6), (0.34, 0.8), (0.001, 0.85)], 10, false) }
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(c), &[(1.2, 2.4), (1.2, 2.6), (0.42, 2.8), (0.32, h * 0.5), (0.16, h - 1.0), (0.12, h)], 12, true);
    for i in 0..5 { let z = h * (0.36 + 0.11 * i as f32); let r = 1.5 - 0.22 * i as f32; let ring: Vec<Vec3> = (0..=18).map(|k| { let a = k as f32 / 18.0 * TAU; c + Vec3::new(a.cos() * r, a.sin() * r, z) }).collect(); tube(b.mesh(Surface::Gold), &ring, |_| 0.11, 7); for k in 0..3 { b.boxr(Surface::Gold, c + Vec3::Z * z, Vec3::new(r * 2.0, 0.07, 0.07), Quat::from_rotation_z(k as f32 * PI / 3.0)) } }
    lump(b.mesh(Surface::Gold), c + Vec3::Z * (h + 0.5), Vec3::splat(0.75), Quat::IDENTITY, 12, |_| 1.0);
    b.cone(Surface::Gold, c + Vec3::Z * (h + 1.1), 0.16, 2.2, 8);
}

/// Sand the lightning's turned to glass: a crooked branching thing, standing where it struck.
fn struck(b: &mut Builder, c: Vec3, h: f32, k: i32) {
    fn limb(b: &mut Builder, a: Vec3, d: Vec3, l: f32, r: f32, k: i32, deep: i32) {
        let mut line = vec![a];
        for i in 1..=4 { let w = Vec3::new(hash(k, i, 2320) - 0.5, hash(k, i + 9, 2320) - 0.5, 0.2 * hash(k, i + 18, 2320)); let last = line[line.len() - 1]; line.push(last + (d + w * 0.9).normalize() * l / 4.0) }
        tube(b.mesh(Surface::Glass), &line, |t| r * (1.0 - 0.65 * t), 6);
        if deep > 0 { for i in 0..3 { let w = Vec3::new(hash(k + 31, i, 2321) - 0.5, hash(k + 31, i + 4, 2321) - 0.5, 0.25); limb(b, line[2 + i as usize % 3], (d * 0.55 + w * 1.7).normalize(), l * 0.55, r * 0.5, k * 3 + i + 1, deep - 1) } }
    }
    limb(b, c - Vec3::Z * 0.3, Vec3::Z, h, h * 0.055, k, if crate::low() { 1 } else { 2 });
}

fn thunderhead(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let dark = Style { wall: Surface::Stone, roof: Surface::Slate, framed: true };
    village(&mut b, &mut small, land, &[dark, Style { framed: false, ..dark }, Style { wall: Surface::Brick, ..dark }], &[Surface::Snow, Surface::Gold, Surface::Shutter], 1001, [5, 3]);
    conveyor(&mut b, land, crate::sky::PEAKS.len() + 1);
    // columns of black rock standing off the cliffs, six-sided, packed like organ pipes
    for (k, q) in THUNDER.iter().enumerate() {
        for i in 0..if crate::low() { 150 } else { 420 } {
            let a = hash(i, k as i32, 2330) * TAU;
            let r = q.top + 3.0 + (q.foot - q.top - 1.0) * hash(i, k as i32 + 5, 2330);
            let at = q.at + Vec2::from_angle(a) * r;
            // (not under the conveyor, the bridge or the road)
            if k == 0 && (at.x - q.at.x).abs() < 27.0 && at.y < q.at.y || land.road(at).0 < 7.0 || land.plot(at) < 3.0 { continue }
            let g = land.at(at);
            if g < -3.0 || g > q.high - 6.0 { continue }
            let wide = 1.3 + 1.3 * hash(i, 3, 2331);
            let h = 2.0 + 7.0 * hash(i, 4, 2331);
            b.cyl(Surface::Rock, at.extend(g - 6.0), wide, h + 6.0, 6, true);
        }
    }
    // stepping columns in the shallows too
    for i in 0..some(200) { let q = Vec2::new(hash(i, 1, 2332) - 0.5, hash(i, 2, 2332) - 0.5) * 520.0; let d = land.inland(q); if !(-20.0..4.0).contains(&d) || q.x.abs() < 26.0 && q.y < -150.0 || fbm(q / 26.0, 2333) < 0.5 { continue } b.cyl(Surface::Rock, q.extend(land.at(q) - 3.0), 1.2 + 0.9 * hash(i, 3, 2332), 3.4 + 4.0 * hash(i, 4, 2332) + (d * 0.1).max(-1.0), 6, true) }
    let top = |k: usize, x: f32, y: f32| (THUNDER[k].at + Vec2::new(x, y)).extend(THUNDER[k].high);
    // the Rods: five of them about the keeper's tower, wires from one to the next
    let rods = [(-19.0f32, 5.0f32, 17.0f32), (-13.0, 21.0, 20.0), (13.0, 21.0, 20.0), (20.0, 4.0, 17.0), (0.0, 26.0, 26.0)];
    for (x, y, h) in rods { rod(&mut b, top(0, x, y), h) }
    for w in rods.windows(2) { let (a, e) = (top(0, w[0].0, w[0].1) + Vec3::Z * w[0].2 * 0.8, top(0, w[1].0, w[1].1) + Vec3::Z * w[1].2 * 0.8); rope(&mut b, &(0..=10).map(|i| { let t = i as f32 / 10.0; a.lerp(e, t) - Vec3::Z * 7.0 * t * (1.0 - t) }).collect::<Vec<_>>(), 0.05) }
    let c = top(0, 0.0, 9.0);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(6.2, -2.0), (6.2, 1.0), (5.5, 1.4), (5.0, 9.0), (6.0, 10.2), (6.0, 11.4), (4.4, 11.4), (4.2, 15.5), (5.0, 16.4)], 8, false);
    lathe(b.mesh(Surface::Slate), Mat4::from_translation(c), &[(6.0, 16.2), (4.0, 18.4), (1.4, 22.5), (0.001, 27.0)], 8, true);
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(c), &[(5.3, 5.8), (5.6, 6.0), (5.3, 6.2)], 8, true);
    lathe(b.mesh(Surface::LitGlass), Mat4::from_translation(c), &[(4.32, 12.2), (4.26, 14.6)], 8, false);
    b.boxr(Surface::Door, c + Vec3::new(0.0, -5.6, 1.5), Vec3::new(1.7, 0.9, 3.0), Quat::IDENTITY);
    for s in [-1.0f32, 1.0] { wing(&mut b, Surface::Iron, c + Vec3::new(s * 3.6, -2.0, 11.4), Vec3::X * s, -Vec3::Y, 6.5); hanging(&mut b, c + Vec3::new(s * 2.7, -5.1, 9.0), Vec3::new(s * 0.38, -0.92, 0.0).normalize(), 1.5, 4.6); guardian(&mut b, top(0, s * 6.5, -21.0), 0.0, 1.0) }
    flags(&mut small, land, THUNDER[0].at - Vec2::Y * 6.0, 9.0, 101);
    // jars of caught lightning, on shelves by the door and along the way
    for i in 0..7 { let q = top(0, -10.0 + i as f32 * 3.3, -11.0 + 1.4 * (i % 2) as f32); lathe(b.mesh(Surface::Stone), Mat4::from_translation(q), &[(0.55, -0.2), (0.5, 0.7), (0.62, 0.8), (0.001, 0.82)], 8, false); lathe(b.mesh(Surface::Glass), Mat4::from_translation(q + Vec3::Z * 0.8), &[(0.34, 0.0), (0.42, 0.3), (0.38, 0.75), (0.22, 0.95)], 12, true); glow(&mut b, q + Vec3::Z * 1.2, Vec3::new(0.18, 0.18, 0.28)); b.cyl(Surface::Gold, q + Vec3::Z * 1.74, 0.25, 0.12, 10, true) }
    // Raven Rock: a rookery of black stone
    perch(&mut b, set(top(1, 0.0, 11.0), 0.0), 8.0, 6.0, true, true);
    perch(&mut b, set(top(1, 12.5, -2.0), 1.9 - PI), 5.6, 5.0, true, false);
    house(&mut b, Mat4::from_rotation_translation(Quat::from_rotation_z(1.7), top(1, -11.5, 4.0)), 6.0, 5.6, 1077, dark);
    flags(&mut small, land, THUNDER[1].at - Vec2::Y * 3.0, 7.0, 102);
    for (k, x, y) in [(1usize, -6.0f32, -9.0f32), (1, 7.0, -9.0), (0, -8.0, -4.0), (0, 8.5, -4.0)] { lamp(&mut b, top(k, x, y), 2.9) }
    // glass where it's struck
    for i in 0..some(60) { let q = Vec2::new(hash(i, 1, 2334) - 0.5, hash(i, 2, 2334) - 0.5) * 420.0; if land.inland(q) < 6.0 || land.road(q).0 < 5.0 || land.plot(q) < 3.0 || land.slope(q).length() > 0.7 || THUNDER.iter().any(|t| t.at.distance(q) < t.foot + 3.0) { continue } struck(&mut b, land.on(q), 2.0 + 4.5 * hash(i, 3, 2334).powi(2), i) }
    p.clear = country(&mut b, &mut small, land, dark, [Surface::Leaf, Surface::LitGlass], &THUNDER.each_ref().map(|q| (q.at, q.foot + 3.0)), 5, 101);
    stand(p, b);
    bridge(p, land, 0, 1);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    floats(p, land);
    rocks(p, land, Surface::Rock, 500, 1.2);
    grow(p, land, 700, 0.06, 0.05, 20.0);
}

pub fn build(p: &mut Place, land: &Land) {
    use crate::isles::Kind as K;
    match land.isle.kind {
        K::Kites => kitewind(p, land),
        K::Nests => nestfall(p, land),
        K::Copper => copperstep(p, land),
        K::Drums => drumreef(p, land),
        K::Thunder => thunderhead(p, land),
        _ => thistledown(p, land),
    }
    if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("{}: {} thousand triangles, {} solid; farms and camps at {:?}", land.isle.name, p.triangles() / 1000, p.solids() / 1000, p.clear.iter().map(|c| c.0.round()).collect::<Vec<_>>()) }
}

// ---- What moves on them ----

/// The colours of things that are drawn on their own, not as part of an isle.
pub fn paint(s: Surface) -> hearth_render::Material {
    let (c, rough) = match s {
        Surface::Terracotta => ([0.62, 0.10, 0.06], 0.8),
        Surface::Gold => ([0.80, 0.50, 0.08], 0.5),
        Surface::Snow => ([0.02, 0.30, 0.32], 0.8),
        Surface::Shutter => ([0.10, 0.22, 0.62], 0.8),
        Surface::Timber => ([0.20, 0.12, 0.06], 0.9),
        Surface::Thatch => ([0.50, 0.36, 0.16], 0.9),
        _ => ([0.86, 0.84, 0.78], 0.8),
    };
    hearth_render::Material { color: [c[0], c[1], c[2], 1.0], roughness: rough, double_sided: true, ..Default::default() }
}

/// Kites on their lines, seeds on the wind, and lightning coming down to the Rods.
pub struct Airs {
    kites: Vec<(Vec<Entity>, Entity, Vec3, f32)>,
    seeds: Vec<(Entity, f32)>,
    bolts: Vec<Entity>,
}

/// Where a kite's line is made fast, which kind it is, how big, and how much line it has.
const FLYING: [(usize, f32, f32, usize, f32, f32); 9] = [(0, -20.0, 20.0, 2, 3.4, 74.0), (0, 14.0, -12.0, 0, 3.0, 58.0), (0, 22.0, 10.0, 3, 2.6, 66.0), (1, -14.0, -12.0, 1, 2.6, 52.0), (1, 14.5, -10.0, 2, 4.2, 88.0), (1, 17.0, 5.0, 3, 3.6, 70.0), (0, -8.0, -24.0, 0, 2.2, 40.0), (0, -28.0, 2.0, 1, 2.2, 46.0), (1, 0.0, -18.0, 0, 3.2, 62.0)];

pub fn dress(w: &mut World, r: &mut hearth_render::Renderer) -> Result<(), String> {
    let hidden = |w: &mut World, name: &str, m: hearth_game::Model| { let e = w.spawn_named(name, Transform::default()); w.insert(e, m); w.insert(e, hearth_game::Hidden); e };
    let mut line = Builder::new();
    line.boxa(Surface::Thatch, Vec3::new(0.0, -0.02, -0.02), Vec3::new(1.0, 0.02, 0.02));
    let line = hearth_game::Model { mesh: r.add_mesh(&line.finish().parts[0].1)?, material: paint(Surface::Thatch) };
    let mut kites = Vec::new();
    for (k, x, y, kind, big, long) in FLYING {
        let mut b = Builder::new();
        kite(&mut b, kind, big);
        let mut parts = Vec::new();
        for (s, m) in &b.finish().parts { let m = hearth_game::Model { mesh: r.add_mesh(m)?, material: paint(*s) }; parts.push(hidden(w, "Kite", m)) }
        let cord = hidden(w, "Kite line", line.clone());
        kites.push((parts, cord, (KITES[k].at + Vec2::new(x, y) + ISLES[KITEWIND].home).extend(KITES[k].high + 1.6), long));
    }
    let mut b = Builder::new();
    seed(&mut b, Vec3::ZERO, Vec3::Z, 0.8, 0.30, 9);
    lump(b.mesh(Surface::Frame), Vec3::ZERO, Vec3::new(0.05, 0.05, 0.12), Quat::IDENTITY, 5, |_| 1.0);
    let one = hearth_game::Model { mesh: r.add_mesh(&b.finish().parts[0].1)?, material: hearth_render::Material { no_shadow: true, ..paint(Surface::Frame) } };
    let seeds = (0..if crate::low() { 40 } else { 160 }).map(|i| (hidden(w, "Seed", one.clone()), i as f32)).collect();
    let mut bolts = Vec::new();
    for k in 0..4 {
        let mut b = Builder::new();
        let mut line = vec![Vec3::ZERO];
        for i in 1..=14 { line.push(Vec3::new((hash(i, k, 2340) - 0.5) * 9.0 * (i as f32 / 14.0).sqrt(), (hash(i, k + 7, 2340) - 0.5) * 9.0 * (i as f32 / 14.0).sqrt(), i as f32 * 8.0)) }
        crate::far::tube(b.mesh(Surface::Frame), &line, |t| 0.10 + 0.22 * t, 5);
        for j in [4usize, 7, 10] { let a = line[j]; crate::far::tube(b.mesh(Surface::Frame), &[a, a + Vec3::new(6.0 - j as f32, 3.0, -5.0), a + Vec3::new(11.0 - j as f32, 2.0, -11.0)], |t| 0.12 - 0.09 * t, 4) }
        let m = hearth_game::Model { mesh: r.add_mesh(&b.finish().parts[0].1)?, material: hearth_render::Material { color: [0.0, 0.0, 0.0, 1.0], emissive: [7.0, 8.0, 14.0], no_shadow: true, ..Default::default() } };
        bolts.push(hidden(w, "Lightning at the Rods", m));
    }
    w.insert_resource(Airs { kites, seeds, bolts });
    Ok(())
}

pub fn show(w: &mut World, e: Entity, on: bool) {
    if w.has::<hearth_game::Hidden>(e) == on {
        if on { w.remove::<hearth_game::Hidden>(e); } else { w.insert(e, hearth_game::Hidden) }
    }
}

pub fn system(w: &mut World) {
    let Some(a) = w.remove_resource::<Airs>() else { return };
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    let me = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.captain)).map_or(Vec3::ZERO, |t| t.translation);
    // (the kites are the first anybody sees of Kitewind)
    let near = me.truncate().distance(ISLES[KITEWIND].home) < 1500.0;
    for (i, (parts, cord, from, long)) in a.kites.iter().enumerate() {
        for &e in parts { show(w, e, near) }
        show(w, *cord, near);
        if !near { continue }
        let i = i as f32;
        let (up, turn) = (0.92 + 0.10 * (t * 0.31 + i * 1.9).sin(), 0.9 + 0.35 * (t * 0.23 + i * 2.7).sin());
        let at = *from + Vec3::new(turn.cos() * up.cos(), turn.sin() * up.cos(), up.sin()) * *long;
        let way = (at - *from).normalize();
        let q = Quat::from_rotation_z(turn - FRAC_PI_2) * Quat::from_rotation_x(-0.55 + 0.12 * (t * 0.9 + i).sin()) * Quat::from_rotation_y(0.22 * (t * 0.7 + i * 3.1).sin());
        for &e in parts { if let Some(m) = w.get_mut::<Transform>(e) { (m.translation, m.rotation) = (at, q) } }
        if let Some(m) = w.get_mut::<Transform>(*cord) { (m.translation, m.rotation, m.scale) = (*from, Quat::from_rotation_arc(Vec3::X, way), Vec3::new(at.distance(*from), 1.0, 1.0)) }
    }
    let mid = ISLES[THISTLEDOWN].home;
    let near = me.truncate().distance(mid) < 420.0;
    for &(e, i) in &a.seeds {
        show(w, e, near);
        if !near { continue }
        let n = i as i32;
        // (always somewhere about you)
        let size = 130.0;
        let drift = Vec2::new(hash(n, 1, 2530) * size + t * (1.3 + 0.8 * hash(n, 2, 2530)), hash(n, 3, 2530) * size + t * 0.6);
        let q = me.truncate() + Vec2::new((drift.x - me.x).rem_euclid(size), (drift.y - me.y).rem_euclid(size)) - size / 2.0;
        let z = me.z + 0.5 + 13.0 * hash(n, 4, 2530) + 1.1 * (t * 0.5 + i).sin();
        if let Some(m) = w.get_mut::<Transform>(e) { m.translation = q.extend(z); m.rotation = Quat::from_rotation_z(t * 0.4 + i) * Quat::from_rotation_x(0.35 * (t * 0.8 + i).sin()); m.scale = Vec3::splat(0.7 + 0.7 * hash(n, 5, 2530)) }
    }
    let near = me.truncate().distance(ISLES[THUNDERHEAD].home) < 1600.0;
    let beat = (t / 2.3).floor();
    let on = near && hash(beat as i32, 1, 2341) > 0.45 && (t / 2.3 - beat) * 2.3 < 0.24 && ((t * 26.0) as i32) % 3 != 1;
    let which = (hash(beat as i32, 2, 2341) * 4.0) as usize;
    for (k, &e) in a.bolts.iter().enumerate() {
        show(w, e, on && k == which);
        if on && k == which {
            let (x, y, h) = [(-13.0f32, 21.0f32, 22.6f32), (13.0, 21.0, 22.6), (0.0, 26.0, 28.6), (-19.0, 5.0, 19.6)][k];
            if let Some(m) = w.get_mut::<Transform>(e) { m.translation = (THUNDER[0].at + ISLES[THUNDERHEAD].home + Vec2::new(x, y)).extend(THUNDER[0].high + h) }
        }
    }
    w.insert_resource(a);
}
