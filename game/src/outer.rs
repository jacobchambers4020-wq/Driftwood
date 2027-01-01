//! The outer isles of the South Sea (Jacob, Dec 30, 2026: "make the same amount of islands that there is in the East Blue", "I don't mind
//! them being big islands. I just want more islands", "spread out"): nine more, in a wide ring round the first seven. Larkspire's peaks
//! and their great organ; Glasshaven, glass blown out of its own dunes; Steamstair, white terraces of hot pools; Canebrake, a teahouse in a
//! wood of giant cane; Stillwing and its fallen stone bird; Waxwell, honeycomb taller than houses; Loftmoor and its balloons; Rustholt,
//! where it's always autumn and people live in casks; and Magpie Cross, a market of everything anybody ever lost.

use crate::isles::{Kind as K, ISLES};
use crate::land::{fbm, hash, smooth, Land};
use crate::place::{Place, DECK};
use crate::settle::{barrel, crate_box, facing, grow, rocks, set};
use crate::sky::{bridge, cliff, conveyor, glow, lathe, lump, off, peak, perch, plate, plume, rope, stand, tube, wing, Peak};
use crate::south::{boards, cloud, country, floats, hill, lots, show, square, village, TOWN};
use crate::towns::{bed, blossom, bunting, cart, flags, guardian, house, lamp, path, pole, put, seat, some, stall, Style};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::landmarks;
use hearth_game::town::{Builder, Surface};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const LARKSPIRE: usize = 25;
pub const STEAMSTAIR: usize = 27;
pub const CANEBRAKE: usize = 28;
pub const WAXWELL: usize = 30;
pub const LOFTMOOR: usize = 31;
pub const RUSTHOLT: usize = 32;

pub static SPIRES: [Peak; 3] = [peak("the Organ Loft", -10.0, 66.0, 32.0, 72.0, 56.0), peak("Treble Rock", -118.0, 28.0, 22.0, 56.0, 42.0), peak("Bass Rock", 96.0, 46.0, 24.0, 62.0, 46.0)];
pub static MOOR: [Peak; 1] = [peak("the Moor", 0.0, 64.0, 46.0, 48.0, 74.0)];

/// How far out each one's coast is, and how far north of the middle its land's middle lies (so the harbour's always in the same place).
fn wide(k: K) -> (f32, f32) {
    let r = match k { K::Glass => 262.0, K::Steam => 290.0, K::Cane => 270.0, K::Statue => 290.0, K::Honey => 256.0, K::Loft => 240.0, K::Autumn => 280.0, K::Magpie => 270.0, _ => 236.0 };
    (r, r - 236.0)
}

/// Steamstair's mound, Canebrake's pond, Magpie Cross's square, Rustholt's great maple.
const MOUND: Vec2 = Vec2::new(0.0, 66.0);
pub const POND: Vec2 = Vec2::new(0.0, 46.0);
const BAZAAR: Vec2 = Vec2::new(0.0, 36.0);
const MAPLE: Vec2 = Vec2::new(0.0, 74.0);

pub fn shore(k: K, p: Vec2) -> f32 {
    let (r, e) = wide(k);
    let q = p - Vec2::new(0.0, e);
    let a = q.y.atan2(q.x);
    let s = 2600 + k as u32 * 10;
    let t = s as f32 * 0.7;
    // (square to the harbour in the south, as it likes elsewhere)
    let free = smooth(-0.92, -0.55, a.sin());
    let coast = r * (1.0 + free * (0.055 * (2.0 * a + t).sin() + 0.045 * (3.0 * a + t * 1.7).sin() + 0.02 * (7.0 * a + t).sin())) + (fbm(p / 25.0, s) - 0.5) * 20.0 * free + (fbm(p / 25.0, s) - 0.5) * 6.0 - q.length();
    crate::sky::peaks_of(k).iter().map(|q| q.foot + 16.0 - off(q, p)).fold(coast, f32::max)
}

pub fn height(k: K, p: Vec2, d: f32) -> f32 {
    let beach = |floor: f32| if d < 0.0 { (d * 0.16).max(floor) } else { 3.0 * (1.0 - (-d / 17.0).exp()) };
    let inside = |a: f32, b: f32| smooth(a, b, d);
    let e = wide(k).1;
    let v = Vec2::new;
    match k {
        K::Spires => SPIRES.iter().fold(beach(-22.0) + inside(10.0, 60.0) * (8.0 * hill(p, v(-20.0, 20.0), 100.0) + 6.0 * hill(p, v(80.0, 30.0), 70.0) + fbm(p / 38.0, 2707) * 5.0), |h, q| h.max(cliff(q, p))),
        K::Loft => MOOR.iter().fold(beach(-22.0) + inside(10.0, 60.0) * (8.0 * hill(p, v(0.0, 30.0), 120.0) + fbm(p / 44.0, 2717) * 6.0), |h, q| h.max(cliff(q, p))),
        K::Glass => {
            // dunes, their steep sides to the north-east
            let g = p.x * 0.8 + p.y * 0.6 + 14.0 * fbm(p / 60.0, 2721);
            let w = (g / 46.0).rem_euclid(1.0);
            let crest = if w < 0.72 { smooth(0.0, 0.72, w) } else { 1.0 - smooth(0.72, 1.0, w) };
            beach(-22.0) + inside(24.0, 90.0) * (crest * (5.0 + 7.0 * fbm(p / 70.0, 2722)) + 8.0 * hill(p, v(0.0, 46.0), 80.0)) + 0.10 * inside(4.0, 20.0) * (g * 2.4).sin()
        }
        K::Steam => {
            // (level for every pool)
            let h = terraces(p, d);
            pools().iter().fold(h, |h, (c, r)| h + (c.z - h) * smooth(r + 5.5, r + 1.2, p.distance(c.truncate())))
        }
        K::Cane => {
            let h = beach(-22.0) + inside(10.0, 70.0) * (fbm(p / 42.0, 2741) * 9.0 + 9.0 * hill(p, v(-110.0, 100.0), 80.0) + 11.0 * hill(p, v(120.0, 110.0), 80.0) + 4.0 * hill(p, v(0.0, 180.0), 70.0));
            let q = p.distance(POND) + (fbm(p / 14.0, 2742) - 0.5) * 7.0;
            -2.2 + (h + 2.2) * smooth(25.0, 46.0, q)
        }
        K::Statue => beach(-22.0) + inside(10.0, 90.0) * (fbm(p / 46.0, 2751) * 8.0 + 9.0 * hill(p, v(0.0, 120.0), 130.0) + 12.0 * hill(p, v(-150.0, 40.0), 60.0) + 8.0 * hill(p, v(140.0, 170.0), 70.0)),
        K::Honey => {
            // six-sided steps, like the comb itself
            let h = inside(10.0, 70.0) * (fbm(p / 40.0, 2761) * 7.0 + 10.0 * hill(p, v(0.0, 100.0), 100.0));
            let g = v(p.x / 15.0, p.y / 13.0);
            let row = g.y.round();
            let c = v((g.x - 0.5 * row.rem_euclid(2.0)).round() + 0.5 * row.rem_euclid(2.0), row) * v(15.0, 13.0);
            let raised = 1.8 * (hash(c.x as i32, c.y as i32, 2762) > 0.62) as i32 as f32 * smooth(7.0, 5.6, p.distance(c));
            beach(-22.0) + h + raised * inside(20.0, 40.0)
        }
        K::Autumn => beach(-22.0) + inside(10.0, 80.0) * (fbm(p / 58.0, 2771) * 10.0 + 15.0 * hill(p, v(-130.0, 90.0), 80.0) + 13.0 * hill(p, v(130.0, 60.0), 74.0) + 8.0 * hill(p, MAPLE, 90.0) + 12.0 * hill(p, v(30.0, e + 170.0), 80.0)),
        _ => {
            // Magpie Cross: a bowl with a broken rim, gaps to the four winds
            let q = p - BAZAAR;
            let gap = smooth(13.0, 26.0, q.x.abs().min(q.y.abs()));
            let rim = 20.0 * (-((q.length() - 76.0 - 10.0 * (fbm(p / 20.0, 2781) - 0.5)) / 13.0).powi(2)).exp() * gap;
            beach(-22.0) + inside(10.0, 70.0) * (5.0 + fbm(p / 36.0, 2782) * 5.0) + rim * inside(10.0, 40.0)
        }
    }
}

const fn style(wall: Surface, roof: Surface, framed: bool) -> Style {
    Style { wall, roof, framed }
}

/// Steamstair's steps, before the pools.
fn terraces(p: Vec2, d: f32) -> f32 {
    let inside = |a: f32, b: f32| smooth(a, b, d);
    let q = p.distance(MOUND) + (fbm(p / 36.0, 2731) - 0.5) * 34.0;
    let up = 46.0 * smooth(152.0, 20.0, q) * inside(4.0, 60.0);
    let step = 4.6;
    let s = up / step;
    let shore = if d < 0.0 { (d * 0.16).max(-22.0) } else { 3.0 * (1.0 - (-d / 17.0).exp()) };
    shore + step * (s.floor() + smooth(0.70, 0.98, s - s.floor())) + 0.5 * fbm(p / 9.0, 2732) * inside(4.0, 30.0)
}

/// Steamstair's pools down the sides of the mound: where, how high, how far across. (Clear of the road up.)
fn pools() -> &'static [(Vec3, f32)] {
    static ALL: std::sync::OnceLock<Vec<(Vec3, f32)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let road = ISLES[STEAMSTAIR].roads[0];
        let mut out: Vec<(Vec3, f32)> = Vec::new();
        for (ring, n) in [(39.0f32, 7), (60.0, 11), (82.0, 15), (105.0, 18), (127.0, 20)] {
            for i in 0..n {
                let k = ring as i32;
                let a = (i as f32 + 0.5 * hash(i, k, 2737)) / n as f32 * TAU;
                let q = MOUND + Vec2::from_angle(a) * (ring + 6.0 * (hash(i, k, 2738) - 0.5));
                let r = 3.6 + 3.0 * hash(i, k, 2739);
                let off = road.windows(2).map(|s| { let (u, v) = (s[0].truncate(), s[1].truncate()); let t = ((q - u).dot(v - u) / (v - u).length_squared()).clamp(0.0, 1.0); q.distance(u + (v - u) * t) }).fold(f32::MAX, f32::min);
                if off < r + 10.0 || out.iter().any(|(c, s)| c.truncate().distance(q) < r + s + 7.0) { continue }
                out.push((q.extend(terraces(q, shore(K::Steam, q)) + 0.4), r));
            }
        }
        out
    })
}

pub fn ours(k: K) -> bool {
    matches!(k, K::Spires | K::Glass | K::Steam | K::Cane | K::Statue | K::Honey | K::Loft | K::Autumn | K::Magpie | K::Wrecks)
}

/// Where nothing grows: the white terraces, the blown sand (but for a patch here and there), the market.
pub fn bare(k: K, q: Vec2) -> bool {
    match k {
        K::Steam => q.distance(MOUND) < 148.0,
        K::Glass => fbm(q / 26.0, 2724) < 0.56,
        K::Magpie => q.distance(BAZAAR) < 46.0,
        K::Wrecks => true,
        // (only by the water)
        K::Doom => q.distance(crate::doom::POOL.0) > 74.0,
        _ => false,
    }
}

/// Somewhere among the open ground, over and over: clear of the roads, the plots, whatever's been put there already and (`steep`) slopes.
fn scatter(land: &Land, tries: i32, most: usize, k: u32, r: impl Fn(i32) -> f32, steep: f32, taken: &mut Vec<(Vec2, f32)>, mut f: impl FnMut(i32, Vec2, f32)) {
    let mut n = 0;
    for i in 0..tries {
        if n >= most { break }
        let q = Vec2::new(hash(i, 1, k) - 0.5, hash(i, 2, k) - 0.5) * land.isle.size * 0.94;
        let r = r(i);
        if land.inland(q) < 9.0 + r || land.road(q).0 < 2.6 + r || land.plot(q) < r || land.slope(q).length() > steep || land.at(q) < 1.9 || crate::more::wanted(land, q, r + 2.0) || taken.iter().any(|(c, s)| c.distance(q) < r + s) { continue }
        taken.push((q, r));
        n += 1;
        f(i, q, r);
    }
}

// ---- Larkspire ----

/// An organ pipe standing at `c`, `h` high: its foot, its mouth, its rim.
fn pipe(b: &mut Builder, c: Vec3, r: f32, h: f32, turn: f32) {
    let n = if crate::low() { 10 } else { 18 };
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(c), &[(r * 0.3, 0.0), (r, 1.3), (r, h), (r * 1.12, h + 0.06), (r * 1.12, h + 0.22), (r * 0.88, h + 0.22), (r * 0.88, h - 1.4)], n, true);
    let q = Quat::from_rotation_z(turn);
    b.boxr(Surface::Iron, c + q * Vec3::new(0.0, -r * 0.97, 0.0) + Vec3::Z * 2.0, Vec3::new(r * 1.05, 0.14, 0.42), q);
    b.boxr(Surface::Gold, c + q * Vec3::new(0.0, -r * 1.05, 0.0) + Vec3::Z * 2.3, Vec3::new(r * 1.3, 0.24, 0.12), q);
    lathe(b.mesh(Surface::Snow), Mat4::from_translation(c), &[(r * 1.02, h * 0.62), (r * 1.06, h * 0.64), (r * 1.02, h * 0.66)], n, false);
}

fn larkspire(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let plain = style(Surface::PaleStone, Surface::Slate, true);
    village(&mut b, &mut small, land, &[plain, style(Surface::Plaster, Surface::Slate, true)], &[Surface::Snow, Surface::Gold, Surface::Frame], 1101, [0, 5]);
    conveyor(&mut b, land, crate::sky::PEAKS.len() + 2);
    let top = |k: usize, x: f32, y: f32| (SPIRES[k].at + Vec2::new(x, y)).extend(SPIRES[k].high);
    // the great organ: pipes in a half ring, tallest in the middle, on a stone stage with a wing either side
    let c = top(0, 0.0, 9.0);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(15.0, -1.5), (15.0, 0.35), (13.8, 0.35), (13.8, 0.7), (0.001, 0.7)], 34, false);
    let n = 19;
    for i in 0..n {
        let u = i as f32 / (n - 1) as f32 * 2.0 - 1.0;
        let a = FRAC_PI_2 - u * 1.35;
        pipe(&mut b, c + Vec3::new(a.cos() * 11.6, a.sin() * 11.6, 0.7), 0.50 + 0.32 * (1.0 - u.abs()), 6.0 + 15.0 * (1.0 - u.abs()).powf(1.25), a - FRAC_PI_2);
        if i % 2 == 0 { pipe(&mut b, c + Vec3::new(a.cos() * 9.9, a.sin() * 9.9, 0.7), 0.30, 3.4 + 5.0 * (1.0 - u.abs()), a - FRAC_PI_2) }
    }
    for s in [-1.0f32, 1.0] { wing(&mut small, Surface::Frame, c + Vec3::new(s * 11.8, 2.5, 5.0), Vec3::X * s, -Vec3::Y, 9.0) }
    // its keys: three rows, a bench
    b.boxa(Surface::Door, c + Vec3::new(-2.2, 2.6, 0.7), c + Vec3::new(2.2, 4.0, 2.6));
    for r in 0..3 {
        let (y, z) = (2.5 - 0.42 * (2 - r) as f32, 1.55 + 0.24 * r as f32);
        b.boxa(Surface::Door, c + Vec3::new(-1.9, y - 0.24, z - 0.12), c + Vec3::new(1.9, y + 0.3, z));
        for i in 0..some(26) { let x = -1.8 + 3.6 * (i as f32 + 0.5) / some(26) as f32; small.boxr(if i % 5 == 1 || i % 5 == 3 { Surface::Iron } else { Surface::Frame }, c + Vec3::new(x, y, z + 0.03), Vec3::new(3.3 / some(26) as f32, 0.42, 0.06), Quat::IDENTITY) }
    }
    b.boxa(Surface::Timber, c + Vec3::new(-1.1, 0.3, 0.7), c + Vec3::new(1.1, 0.8, 1.25));
    for r in 0..3 { for i in 0..5 + r { let a = -FRAC_PI_2 + (i as f32 - (4 + r) as f32 / 2.0) * 0.42; let q = c + Vec3::new(a.cos(), a.sin(), 0.0) * (18.0 + 3.0 * r as f32) - Vec3::Z * 0.0; if (q.x - SPIRES[0].at.x).abs() < 3.4 { continue } seat(&mut small, q, a + FRAC_PI_2) } }
    // Treble Rock: chimes in a ring, every one a note
    let c = top(1, 0.0, 2.0);
    for i in 0..9 {
        let a = i as f32 / 9.0 * TAU + 0.35;
        let q = c + Vec3::new(a.cos(), a.sin(), 0.0) * 11.0;
        let t = Quat::from_rotation_z(a + FRAC_PI_2);
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, q + t * Vec3::new(s * 1.7, 0.0, 2.0), Vec3::new(0.24, 0.24, 4.4), t) }
        b.boxr(Surface::Timber, q + Vec3::Z * 4.2, Vec3::new(4.4, 0.3, 0.3), t);
        for j in 0..5 { let x = -1.3 + 0.65 * j as f32; let l = 1.0 + 0.32 * ((i + j) % 5) as f32; small.cyl(Surface::Gold, q + t * Vec3::X * x + Vec3::Z * (3.7 - l), 0.10, l, 8, true); rope(&mut small, &[q + t * Vec3::X * x + Vec3::Z * 3.7, q + t * Vec3::X * x + Vec3::Z * 4.1], 0.02) }
    }
    perch(&mut b, set(c + Vec3::Y * 1.0, 0.0), 6.0, 5.4, true, true);
    // Bass Rock: three drums of horns, each as long as a boat
    let c = top(2, 0.0, 4.0);
    for (i, (x, y, t)) in [(-8.0f32, 5.0f32, 0.5f32), (1.0, 9.0, 0.0), (10.0, 4.0, -0.6)].into_iter().enumerate() {
        let (q, o) = (Quat::from_rotation_z(t) * Quat::from_rotation_x(FRAC_PI_2 - 0.35), c + Vec3::new(x, y, 1.4));
        lathe(b.mesh(Surface::Gold), Mat4::from_rotation_translation(q, o), &[(0.24, -5.0), (0.32, -2.0), (0.6, 1.2), (1.2, 3.2), (2.3, 4.5), (2.5, 4.6), (2.1, 4.3), (0.5, 1.0)], 22, true);
        for z in [-3.0f32, 0.5] { let f = o + q * Vec3::Z * z; b.boxa(Surface::Timber, Vec3::new(f.x - 0.2, f.y - 0.2, c.z - 0.3), Vec3::new(f.x + 0.2, f.y + 0.2, f.z)) }
        lathe(small.mesh(Surface::Snow), Mat4::from_rotation_translation(q, o), &[(0.66, 1.1), (0.76, 1.3), (0.72, 1.5)], 18, false);
        let _ = i;
    }
    house(&mut b, Mat4::from_rotation_translation(Quat::from_rotation_z(1.9), top(2, -11.0, -6.0)), 6.2, 5.8, 1177, plain);
    for k in 0..3 { flags(&mut small, land, SPIRES[k].at - Vec2::Y * if k == 0 { 12.0 } else { 3.0 }, if k == 0 { 8.0 } else { 6.0 }, 111 + k as i32) }
    for (k, x, y) in [(0usize, -9.0f32, -8.0f32), (0, 9.0, -8.0), (0, -5.0, -22.0), (1, 6.0, -11.0), (2, 6.0, -11.0)] { lamp(&mut b, top(k, x, y), 2.9) }
    for s in [-1.0f32, 1.0] { guardian(&mut b, top(0, s * 6.5, -21.0), 0.0, 1.0) }
    p.clear = country(&mut b, &mut small, land, plain, [Surface::Leaf, Surface::Snow], &SPIRES.each_ref().map(|q| (q.at, q.foot + 3.0)), 5, 111);
    stand(p, b);
    for c in [1, 2] { bridge(p, land, 0, c) }
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    let r = crate::sky::run(land, &SPIRES[2], -0.9, 2.2);
    crate::sky::falls(&mut p.falls, &r, &SPIRES[2], -0.9, 2.2, 41);
    let r = crate::sky::run(land, &SPIRES[1], 3.6, 1.8);
    crate::sky::falls(&mut p.falls, &r, &SPIRES[1], 3.6, 1.8, 42);
    rocks(p, land, Surface::Rock, 500, 1.2);
    grow(p, land, 1000, 0.16, 0.16, 26.0);
}

// ---- Glasshaven ----

const GLASSES: [Surface; 4] = [Surface::Glass, Surface::Snow, Surface::Slate, Surface::Gold];

/// A flower of blown glass, `h` high.
fn glass_flower(b: &mut Builder, c: Vec3, h: f32, k: i32) {
    let (s, t) = (GLASSES[k as usize % 4], GLASSES[(k / 4 + 1) as usize % 4]);
    let lean = Vec3::new((k as f32 * 1.9).cos(), (k as f32 * 1.3).sin(), 0.0) * h * 0.14;
    let top = c + lean + Vec3::Z * h;
    tube(b.mesh(Surface::Glass), &(0..=6).map(|i| { let u = i as f32 / 6.0; c + lean * u * u + Vec3::Z * h * u }).collect::<Vec<_>>(), |u| 0.05 * h.sqrt() * (1.3 - 0.5 * u), 7);
    let r = h * 0.30;
    match k % 3 {
        0 => for i in 0..7 { let a = i as f32 / 7.0 * TAU; plume(b, s, top, Vec3::new(a.cos(), a.sin(), 0.55).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), r * 1.3, r * 0.34, 0.3) },
        1 => lathe(b.mesh(s), Mat4::from_translation(top), &[(0.05, -0.1), (r * 0.5, r * 0.15), (r * 0.62, r * 0.7), (r * 0.5, r * 1.1), (r * 0.95, r * 1.5)], if crate::low() { 9 } else { 18 }, true),
        _ => for i in 0..5 { let a = i as f32 * 1.26; lump(b.mesh(if i == 0 { t } else { s }), top + Vec3::new(a.cos() * 0.4, a.sin() * 0.4, i as f32 * 0.24) * r, Vec3::splat(r * 0.42), Quat::IDENTITY, 8, |_| 1.0) },
    }
    lump(b.mesh(t), top + Vec3::Z * r * 0.12, Vec3::splat(r * 0.20), Quat::IDENTITY, 7, |_| 1.0);
    for i in 0..2 { let a = k as f32 + i as f32 * 2.6; plume(b, Surface::Glass, c + lean * 0.1 + Vec3::Z * h * 0.2, Vec3::new(a.cos(), a.sin(), 0.9).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), h * 0.32, h * 0.05, 0.25) }
}

/// A house under a dome of glass.
fn glass_house(b: &mut Builder, at: Mat4, r: f32, k: usize) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let n = if crate::low() { 14 } else { 26 };
    lathe(b.mesh(Surface::PaleStone), at, &[(r + 0.4, -0.8), (r + 0.4, 0.3), (r, 0.35), (r, 2.7), (r + 0.25, 2.8), (r + 0.25, 3.05), (r - 0.3, 3.05)], n, false);
    let dome: Vec<(f32, f32)> = (0..=8).map(|i| { let a = i as f32 / 8.0 * FRAC_PI_2; (((r - 0.1) * a.cos()).max(0.02), 3.0 + r * 0.95 * a.sin()) }).collect();
    lathe(b.mesh(GLASSES[k % 4]), at, &dome, n, true);
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; let l: Vec<Vec3> = dome.iter().map(|(w, z)| v(a.cos() * (w + 0.03), a.sin() * (w + 0.03), *z)).collect(); tube(b.mesh(Surface::Iron), &l, |_| 0.06, 5) }
    lathe(b.mesh(Surface::Gold), Mat4::from_rotation_translation(q, v(0.0, 0.0, 3.0 + r * 0.93)), &[(0.4, 0.0), (0.3, 0.3), (0.5, 0.6), (0.2, 0.9), (0.001, 1.7)], 10, false);
    b.boxr(Surface::Door, v(0.0, -r + 0.02, 1.35), Vec3::new(1.3, 0.3, 2.1), q);
    b.boxr(Surface::Timber, v(0.0, -r - 0.05, 2.5), Vec3::new(1.8, 0.4, 0.2), q);
    for s in [-1.0f32, 1.0] { let t = q * Quat::from_rotation_z(s * 0.8); plate(b, Surface::LitGlass, c + t * Vec3::new(0.0, -r - 0.02, 1.7), 0.5, t, 0.1); let ring: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; c + t * Vec3::new(a.cos() * 0.54, -r - 0.08, 1.7 + a.sin() * 0.54) }).collect(); tube(b.mesh(Surface::Iron), &ring, |_| 0.06, 5) }
}

fn glasshaven(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    for (i, (at, w, _)) in lots(land).into_iter().enumerate() { glass_house(&mut b, at, w * 0.52, i) }
    square(&mut b, &mut small, land, Surface::Slate, &[Surface::Snow, Surface::Slate, Surface::Gold], 1201, [3, 1]);
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    // the Great Kiln, a bottle of brick as high as a church, its fires never out
    let c = on(0.0, 52.0);
    lathe(b.mesh(Surface::Brick), Mat4::from_translation(c), &[(11.0, -2.0), (11.0, 0.8), (10.0, 1.0), (9.8, 6.0), (8.6, 11.0), (5.6, 17.0), (3.6, 23.0), (3.3, 27.0), (4.0, 27.6), (4.0, 28.6), (2.6, 28.6)], 30, true);
    b.cyl(Surface::LitGlass, c + Vec3::Z * 27.6, 2.7, 0.3, 14, true);
    for (r, z) in [(10.0f32, 5.6f32), (8.7, 10.8), (5.8, 16.8)] { lathe(b.mesh(Surface::Iron), Mat4::from_translation(c), &[(r, z - 0.25), (r + 0.22, z), (r, z + 0.25)], 30, false) }
    for i in 0..8 {
        let a = -FRAC_PI_2 + i as f32 / 8.0 * TAU;
        let (d, q) = (Vec3::new(a.cos(), a.sin(), 0.0), Quat::from_rotation_z(a + FRAC_PI_2));
        b.boxr(Surface::LitGlass, c + d * 9.9 + Vec3::Z * 2.0, Vec3::new(2.4, 0.6, 2.6), q);
        for j in 0..7 { let e = (j as f32 + 0.5) / 7.0 * PI; b.boxr(Surface::PaleStone, c + d * 10.1 + q * Vec3::new(e.cos() * 1.6, 0.0, 0.0) + Vec3::Z * (3.2 + e.sin() * 1.3), Vec3::new(0.8, 0.9, 0.6), q * Quat::from_rotation_y(FRAC_PI_2 - e)) }
        for s in [-1.0f32, 1.0] { b.boxr(Surface::PaleStone, c + d * 10.1 + q * Vec3::X * s * 1.6 + Vec3::Z * 1.7, Vec3::new(0.6, 0.9, 3.2), q) }
        // a bench before each: a blowing iron with a bubble on it, a bucket, what's been made today
        let e = c + d * 15.0;
        if i == 0 { continue }
        b.boxr(Surface::Timber, e + Vec3::Z * 0.75, Vec3::new(2.6, 1.0, 0.12), q);
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, e + q * Vec3::X * s * 1.1 + Vec3::Z * 0.36, Vec3::new(0.12, 0.8, 0.72), q) }
        for j in 0..4 { let x = -0.9 + 0.6 * j as f32; let g = GLASSES[(i + j) % 4]; lathe(small.mesh(g), Mat4::from_translation(e + q * Vec3::X * x + Vec3::Z * 0.81), &[[(0.12, 0.0), (0.20, 0.16), (0.06, 0.34), (0.09, 0.46)], [(0.14, 0.0), (0.05, 0.1), (0.05, 0.3), (0.2, 0.46)]][j % 2], 10, true) }
        tube(small.mesh(Surface::Iron), &[e + q * Vec3::new(1.7, 0.2, 0.0) + Vec3::Z * 0.1, e + q * Vec3::new(1.7, -0.5, 0.0) + Vec3::Z * 1.7], |_| 0.035, 5);
        lump(small.mesh(Surface::LitGlass), e + q * Vec3::new(1.7, -0.6, 0.0) + Vec3::Z * 1.95, Vec3::new(0.24, 0.24, 0.32), Quat::IDENTITY, 9, |_| 1.0);
        barrel(&mut b, e + q * Vec3::new(-1.9, 0.3, 0.0));
    }
    // an arch of coloured glass over the road, spires out on the dunes, and the garden
    let g = on(4.0, -92.0);
    let bow: Vec<Vec3> = (0..=20).map(|i| { let a = PI * (1.0 - i as f32 / 20.0); g + Vec3::new(a.cos() * 6.4, 0.0, a.sin() * 8.4 - 0.4) }).collect();
    for (j, s) in GLASSES.into_iter().enumerate() { tube(b.mesh(s), &bow.iter().map(|q| *q + Vec3::new(0.0, (j as f32 - 1.5) * 0.62, 0.0)).collect::<Vec<_>>(), |_| 0.34, 9) }
    let mut taken: Vec<(Vec2, f32)> = vec![(Vec2::new(0.0, 52.0), 19.5), (Vec2::new(4.0, -92.0), 8.0)];
    for (i, (x, y, h)) in [(-86.0f32, 20.0f32, 24.0f32), (-72.0, 34.0, 15.0), (96.0, 72.0, 28.0), (82.0, 88.0, 18.0), (-60.0, 150.0, 22.0), (60.0, 176.0, 16.0), (120.0, -40.0, 14.0)].into_iter().enumerate() {
        let c = on(x, y);
        taken.push((Vec2::new(x, y), 6.0));
        for j in 0..5 { let a = j as f32 * 1.26 + i as f32; let r = if j == 0 { 0.0 } else { 2.5 }; let l = h * if j == 0 { 1.0 } else { 0.35 + 0.3 * hash(j, i as i32, 2720) }; let w = 0.9 + l * 0.05; let t = Quat::from_rotation_z(a) * Quat::from_rotation_y(if j == 0 { 0.0 } else { 0.24 }); lathe(b.mesh(GLASSES[(i + j as usize) % 4]), Mat4::from_rotation_translation(t, c + Vec3::new(a.cos(), a.sin(), 0.0) * r), &[(w, -1.5), (w * 1.1, l * 0.3), (w * 0.8, l * 0.78), (0.001, l)], 6, false) }
    }
    // (thick about the kiln, a few blown out over the dunes)
    let mut n = 0;
    for i in 0..4000 {
        let q = Vec2::new(0.0, 52.0) + Vec2::from_angle(hash(i, 1, 2725) * TAU) * (22.0 + 48.0 * hash(i, 2, 2725));
        let r = 0.7 + 0.8 * hash(i, 3, 2725);
        if land.road(q).0 < 3.0 + r || taken.iter().any(|(c, s)| c.distance(q) < (r + s) * if *s > 3.0 { 1.0 } else { 0.85 }) || fbm(q / 13.0, 2726) < 0.40 { continue }
        taken.push((q, r));
        glass_flower(&mut small, land.on(q) - Vec3::Z * 0.1, (1.4 + 3.0 * hash(i, 4, 2725)) * (0.7 + 0.4 * r), i);
        n += 1;
        if n > if crate::low() { 150 } else { 320 } { break }
    }
    scatter(land, 5000, if crate::low() { 60 } else { 150 }, 2723, |i| 0.8 + 0.9 * hash(i, 4, 2723), 0.7, &mut taken, |i, q, r| { let near = smooth(120.0, 20.0, q.distance(Vec2::new(0.0, 52.0))); glass_flower(&mut small, land.on(q) - Vec3::Z * 0.1, (1.3 + 2.6 * near) * (0.7 + 0.5 * r), i) });
    for (x, y) in [(8.0f32, -104.0f32), (6.0, -70.0), (18.0, -40.0), (12.0, 0.0), (-6.0, 22.0), (8.0, 24.0)] { lamp(&mut b, on(x, y), 2.9) }
    let farms = country(&mut b, &mut small, land, style(Surface::PaleStone, Surface::Slate, false), [Surface::Leaf, Surface::Gold], &taken, 3, 121);
    p.clear = farms;
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    rocks(p, land, Surface::Rock, 250, 0.9);
    grow(p, land, 1300, 0.45, 0.0, 14.0);
}

// ---- Steamstair ----

fn steamstair(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let white = style(Surface::Plaster, Surface::Shutter, false);
    village(&mut b, &mut small, land, &[white, style(Surface::PaleStone, Surface::Shutter, false)], &[Surface::Slate, Surface::Frame, Surface::Terracotta], 1301, [1, 0]);
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let n = if crate::low() { 18 } else { 34 };
    // a pool: a rim of white stone, scalloped, brimming, and drips of stone down its outside
    let mut pool = |b: &mut Builder, small: &mut Builder, c: Vec3, r: f32, k: i32| {
        let rim: Vec<Vec3> = (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; let w = r * (1.0 + 0.10 * (a * 3.0 + k as f32).sin() + 0.05 * (a * 7.0).sin()); c + Vec3::new(a.cos() * w, a.sin() * w, 0.22) }).collect();
        tube(b.mesh(Surface::Frame), &rim, |t| 0.24 + 0.07 * (t * 60.0).sin(), 7);
        small.mesh(Surface::Glass);
        lathe(small.mesh(Surface::Glass), Mat4::from_translation(c + Vec3::Z * 0.24), &[(r * 1.02, 0.0), (0.001, 0.02)], n, false);
        for i in 0..some(9) { let q = rim[(hash(i, k, 2734) * n as f32) as usize]; let o = (q - c).normalize(); lump(b.mesh(Surface::Frame), q + o * 0.3 - Vec3::Z * 0.5, Vec3::new(0.34, 0.34, 0.9 + 0.7 * hash(i, k + 1, 2734)), Quat::IDENTITY, 6, |_| 1.0) }
    };
    let mut taken: Vec<(Vec2, f32)> = vec![(MOUND, 14.0)];
    // the topmost, where it comes up, a bath house by it
    pool(&mut b, &mut small, on(-7.0, 74.0), 5.4, 1);
    perch(&mut b, set(on(-9.0, 60.0), 0.6), 6.6, 5.4, false, true);
    let c = on(-7.0, 74.0) + Vec3::Z * 0.3;
    lathe(b.mesh(Surface::Frame), Mat4::from_translation(c), &[(1.4, -0.4), (1.1, 0.5), (0.7, 1.4), (0.5, 1.5), (0.4, 1.0)], 14, true);
    if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("pools: {:?}", pools().iter().map(|p| (p.0.round(), p.1.round())).collect::<Vec<_>>()) }
    for (i, (c, r)) in pools().iter().enumerate() {
        let q = c.truncate();
        taken.push((q, r + 2.0));
        pool(&mut b, &mut small, land.on(q), *r, i as i32);
        // somebody's towel, a bucket
        if i % 3 == 0 { let t = land.on(q + Vec2::from_angle(i as f32) * (r + 1.3)); small.boxr([Surface::Terracotta, Surface::Slate, Surface::Gold][i / 3 % 3], t + Vec3::Z * 0.06, Vec3::new(1.7, 0.7, 0.07), Quat::from_rotation_z(i as f32)); barrel(&mut small, t + Vec3::new(0.0, 0.9, -0.3)) }
    }
    // the road up has a rail and lamps, and screens to change behind
    for (x, y) in [(6.0f32, -100.0f32), (36.0, -70.0), (56.0, -28.0), (73.0, 6.0), (62.0, 44.0), (34.0, 74.0), (13.0, 58.0)] { lamp(&mut b, on(x, y), 2.8) }
    for i in 0..5 {
        let a = 2.6 + i as f32 * 0.55;
        let q = MOUND + Vec2::from_angle(a) * 17.0;
        let t = Quat::from_rotation_z(a + FRAC_PI_2);
        let c = land.on(q);
        for j in 0..3 { let o = c + t * Vec3::new((j as f32 - 1.0) * 1.3, 0.25 * (j % 2) as f32, 1.0); small.boxr(Surface::Timber, o, Vec3::new(1.3, 0.09, 2.0), t * Quat::from_rotation_z(if j % 2 == 0 { 0.3 } else { -0.3 })); small.boxr(Surface::Frame, o, Vec3::new(1.12, 0.11, 1.75), t * Quat::from_rotation_z(if j % 2 == 0 { 0.3 } else { -0.3 })) }
    }
    // stones that have grown up out of it, striped
    scatter(land, 5000, if crate::low() { 60 } else { 130 }, 2735, |i| 0.8 + 1.4 * hash(i, 4, 2735), 0.9, &mut taken, |i, q, r| {
        let c = land.on(q);
        for j in 0..5 { let w = r * (1.0 - 0.17 * j as f32); lump(b.mesh(if j % 2 == 0 { Surface::Frame } else { Surface::Rock }), c + Vec3::new(0.1 * (i as f32 + j as f32).sin(), 0.0, j as f32 * r * 0.52), Vec3::new(w, w, r * 0.42), Quat::from_rotation_z(i as f32), 7, |_| 1.0) }
    });
    p.clear = country(&mut b, &mut small, land, white, [Surface::Leaf, Surface::Terracotta], &taken, 4, 131);
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    rocks(p, land, Surface::Rock, 300, 0.9);
    grow(p, land, 1500, 0.40, 0.10, 6.0);
}

// ---- Canebrake ----

/// One clump of giant cane.
fn cane(b: &mut Builder, leaves: &mut Builder, c: Vec3, k: i32) {
    for i in 0..5 {
        let (a, r) = (hash(i, k, 2743) * TAU, 1.5 * hash(i, k + 1, 2743).sqrt());
        let h = 9.0 + 7.0 * hash(i, k + 2, 2743);
        let foot = c + Vec3::new(a.cos() * r, a.sin() * r, -0.3);
        let lean = Vec3::new(a.cos(), a.sin(), 0.0) * h * 0.10;
        let at = |t: f32| foot + lean * t * t + Vec3::Z * h * t;
        let w = 0.13 + 0.09 * hash(i, k + 3, 2743);
        tube(b.mesh(if (i + k) % 5 == 0 { Surface::Gold } else { Surface::Shutter }), &(0..=4).map(|j| at(j as f32 / 4.0)).collect::<Vec<_>>(), |t| w * (1.0 - 0.45 * t), if crate::low() { 6 } else { 9 });
        if !crate::low() { for j in [1, 2, 3, 5] { let q = at(j as f32 / 9.0); lathe(b.mesh(Surface::Shutter), Mat4::from_translation(q), &[(w * 0.9, -0.05), (w * 1.18, 0.0), (w * 0.9, 0.05)], 8, false) } }
        for j in 0..if crate::low() { 7 } else { 14 } {
            let t = 0.42 + 0.58 * hash(j, k + i * 7, 2744);
            let e = hash(j, k + i * 7 + 3, 2744) * TAU;
            plume(leaves, Surface::Leaf, at(t), Vec3::new(e.cos(), e.sin(), 0.15 - 0.4 * hash(j, i, 2745)).normalize(), Vec3::new(-e.sin(), e.cos(), 0.3).normalize(), 2.0 + 1.6 * hash(j, i + 2, 2745), if crate::low() { 0.42 } else { 0.27 }, 0.25);
        }
    }
}

/// A paper lantern hung from a crook.
fn paper(b: &mut Builder, small: &mut Builder, c: Vec3, k: i32) {
    let d = Vec3::new((k as f32 * 2.1).cos(), (k as f32 * 2.1).sin(), 0.0);
    tube(b.mesh(Surface::Timber), &[c - Vec3::Z * 0.3, c + Vec3::Z * 2.3, c + Vec3::Z * 2.9 + d * 0.3, c + Vec3::Z * 2.95 + d * 0.9], |_| 0.07, 6);
    let l = c + Vec3::Z * 2.3 + d * 0.9;
    lathe(small.mesh(Surface::Snow), Mat4::from_translation(l - Vec3::Z * 0.42), &[(0.16, 0.0), (0.33, 0.14), (0.38, 0.4), (0.33, 0.66), (0.16, 0.8)], 10, false);
    glow(small, l - Vec3::Z * 0.45, Vec3::new(0.12, 0.12, 0.07));
    for z in [-0.43f32, 0.38] { small.cyl(Surface::Gold, l + Vec3::Z * z, 0.17, 0.06, 8, true) }
}

fn canebrake(p: &mut Place, land: &Land) {
    let (mut b, mut small, mut leaves) = (Builder::new(), Builder::new(), Builder::new());
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    for (i, (at, w, d)) in lots(land).into_iter().enumerate() { perch(&mut b, at * Mat4::from_translation(Vec3::Z * 0.25), w * 0.92, d * 0.92, true, i % 3 == 0) }
    square(&mut b, &mut small, land, Surface::Terracotta, &[Surface::Snow, Surface::Gold, Surface::Frame], 1401, [0, 2]);
    // the pond: a teahouse out in the middle of it, a humped bridge from the road, stepping stones and lilies
    let deck = POND.extend(DECK);
    lathe(b.mesh(Surface::Door), Mat4::from_translation(deck), &[(11.5, -0.3), (11.5, 0.0), (0.001, 0.0)], 32, false);
    for i in 0..14 { let a = i as f32 / 14.0 * TAU; b.cyl(Surface::Timber, deck + Vec3::new(a.cos() * 10.8, a.sin() * 10.8, -6.0), 0.2, 5.9, 8, true); if (a - 1.5 * PI).abs() > 0.4 { b.boxr(Surface::Terracotta, deck + Vec3::new(a.cos() * 11.0, a.sin() * 11.0, 0.5), Vec3::new(0.18, 0.18, 1.1), Quat::from_rotation_z(a)) } }
    for z in [0.5f32, 0.98] { let l: Vec<Vec3> = (0..=40).map(|i| { let a = -FRAC_PI_2 + 0.32 + (TAU - 0.64) * i as f32 / 40.0; deck + Vec3::new(a.cos() * 11.0, a.sin() * 11.0, z) }).collect(); tube(b.mesh(Surface::Terracotta), &l, |_| 0.07, 6) }
    perch(&mut b, Mat4::from_translation(deck + Vec3::new(0.0, 1.5, -0.2)), 10.0, 8.6, false, true);
    // (mats, low tables, a kettle over coals)
    for (i, (x, y)) in [(-2.6f32, 0.6f32), (2.6, 0.6), (-2.6, 3.6), (2.6, 3.6)].into_iter().enumerate() {
        let c = deck + Vec3::new(x, y, 0.14);
        small.boxr(Surface::Thatch, c, Vec3::new(2.6, 2.2, 0.06), Quat::IDENTITY);
        small.boxr(Surface::Door, c + Vec3::Z * 0.36, Vec3::new(1.2, 0.8, 0.09), Quat::IDENTITY);
        for (u, v) in [(-0.5f32, -0.3f32), (0.5, -0.3), (-0.5, 0.3), (0.5, 0.3)] { small.boxr(Surface::Timber, c + Vec3::new(u, v, 0.17), Vec3::new(0.08, 0.08, 0.3), Quat::IDENTITY) }
        for j in 0..3 { lathe(small.mesh([Surface::Frame, Surface::Slate][(i + j) % 2]), Mat4::from_translation(c + Vec3::new(-0.35 + 0.35 * j as f32, 0.1 * (j % 2) as f32, 0.41)), &[(0.05, 0.0), (0.09, 0.05), (0.10, 0.12)], 8, true) }
        lump(small.mesh(Surface::Terracotta), c + Vec3::new(-0.9, 0.0, 0.12), Vec3::new(0.32, 0.32, 0.12), Quat::IDENTITY, 6, |_| 1.0);
    }
    let shore = (0..120).map(|k| POND.y - 46.0 + k as f32 * 0.4).find(|y| land.at(Vec2::new(0.0, *y)) < 1.5).unwrap_or(POND.y - 34.0) - 2.4;
    let (a, m, c) = (on(0.0, shore) + Vec3::Z * 0.12, Vec3::new(0.0, (shore + POND.y - 11.0) / 2.0, 4.0), Vec3::new(0.0, POND.y - 10.6, DECK + 0.02));
    let hump = |t: f32| { let q = a.lerp(c, t); Vec3::new(q.x, q.y, q.z + (m.z - (a.z + c.z) / 2.0) * (t * PI).sin()) };
    let parts = 7;
    for i in 0..parts { boards(&mut b, hump(i as f32 / parts as f32), hump((i + 1) as f32 / parts as f32), 1.5, 1.2) }
    for i in 0..some(80) {
        let q = POND + Vec2::from_angle(hash(i, 1, 2746) * TAU) * (12.5 + 16.0 * hash(i, 2, 2746));
        if land.at(q) > -0.5 || q.x.abs() < 2.6 && q.y < POND.y { continue }
        let r = 0.4 + 0.5 * hash(i, 3, 2746);
        plate(&mut small, Surface::Leaf, q.extend(0.10), r, Quat::from_rotation_x(-FRAC_PI_2), 0.03);
        if i % 4 == 0 { for j in 0..7 { let a = j as f32 / 7.0 * TAU; plume(&mut small, Surface::Bloom, q.extend(0.14), Vec3::new(a.cos(), a.sin(), 0.8).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), 0.42, 0.13, 0.2) } }
    }
    // a gate on the road, lanterns all the way, and the cane
    let g = on(6.0, -96.0);
    for s in [-1.0f32, 1.0] { b.cyl(Surface::Shutter, g + Vec3::new(s * 3.8, 0.0, -0.8), 0.34, 7.4, 10, true) }
    for (z, l) in [(6.2f32, 10.2f32), (5.0, 8.6)] { tube(b.mesh(Surface::Shutter), &(0..=8).map(|i| { let u = i as f32 / 4.0 - 1.0; g + Vec3::new(u * l / 2.0, 0.0, z + 0.4 * u * u) }).collect::<Vec<_>>(), |_| 0.24, 8) }
    plate(&mut small, Surface::Snow, g + Vec3::new(0.0, -0.3, 5.6), 0.7, Quat::IDENTITY, 0.12);
    for (i, (x, y)) in [(3.6f32, -118.0f32), (2.6, -84.0), (13.0, -66.0), (6.0, -50.0), (14.0, -30.0), (4.4, -14.0), (-3.4, 0.0), (3.6, 2.0)].into_iter().enumerate() { paper(&mut b, &mut small, on(x, y), i as i32) }
    let mut taken: Vec<(Vec2, f32)> = vec![(POND, 36.0), (Vec2::new(6.0, -96.0), 6.0)];
    let mut trunks = Vec::new();
    scatter(land, 14000, if crate::low() { 330 } else { 620 }, 2747, |i| 1.5 + 0.9 * hash(i, 4, 2747), 0.7, &mut taken, |i, q, _| { let c = land.on(q); if fbm(q / 40.0, 2748) > 0.36 { cane(&mut b, &mut leaves, c, i); trunks.push(c) } });
    for i in 0..some(26) { let a = i as f32 * 0.7; let q = POND + Vec2::from_angle(a) * (35.0 + 3.0 * hash(i, 1, 2749)); if q.x.abs() < 6.0 && q.y < POND.y { continue } let c = land.on(q); let s = 0.6 + 0.9 * hash(i, 2, 2749); lump(b.mesh(Surface::Rock), c, Vec3::new(s * 1.3, s, s * 0.8), Quat::from_rotation_z(a), 7, |d| 0.8 + 0.4 * fbm(Vec2::new(d.x * 3.0 + a, d.y * 3.0 + d.z), 2750)) }
    p.clear = country(&mut b, &mut small, land, style(Surface::Plaster, Surface::Thatch, true), [Surface::Leaf, Surface::Frame], &taken, 3, 141);
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    p.add(leaves.finish(), Mat4::IDENTITY, false);
    for c in trunks { p.post(c - Vec3::Z * 0.3, 0.9, 3.5) }
    floats(p, land);
    rocks(p, land, Surface::Rock, 250, 0.9);
    grow(p, land, 700, 0.12, 0.03, 20.0);
}

// ---- Stillwing ----

/// A broken column: how high it stands, and what's fallen off it.
fn column(b: &mut Builder, c: Vec3, r: f32, h: f32, k: i32) {
    b.boxr(Surface::PaleStone, c + Vec3::Z * 0.1, Vec3::new(r * 3.0, r * 3.0, 1.0), Quat::from_rotation_z(0.05 * k as f32));
    let n = if crate::low() { 12 } else { 24 };
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(r * 1.25, 0.6), (r * 1.25, 0.9), (r, 1.1), (r * 0.92, h), (r * 0.3, h + 0.25 + 0.4 * hash(k, 1, 2752))], n, false);
    if k % 3 == 0 { b.boxr(Surface::PaleStone, c + Vec3::Z * (h + 0.5), Vec3::new(r * 2.7, r * 2.7, 0.8), Quat::from_rotation_z(0.2)) }
    let a = k as f32 * 2.3;
    if k % 3 != 0 { for j in 0..2 { let q = c + Vec3::new(a.cos(), a.sin(), 0.0) * (3.0 + 2.6 * j as f32) + Vec3::Z * r * 0.6; lathe(b.mesh(Surface::PaleStone), Mat4::from_rotation_translation(Quat::from_rotation_z(a + 0.3 * j as f32) * Quat::from_rotation_y(FRAC_PI_2), q), &[(0.001, -1.1), (r * 0.94, -1.1), (r * 0.94, 1.1), (0.001, 1.15)], n, false) } }
}

fn stillwing(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let stone = style(Surface::Stone, Surface::Thatch, true);
    village(&mut b, &mut small, land, &[stone, style(Surface::PaleStone, Surface::Thatch, false)], &[Surface::Snow, Surface::Gold, Surface::Frame], 1501, [5, 4]);
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    let s = Surface::PaleStone;
    // the bird: it sits as high as a lighthouse, one wing up, the other come down across the hill
    let c = on(0.0, 112.0);
    for (r, z) in [(24.0f32, 0.0f32), (22.5, 0.45), (21.0, 0.9)] { lathe(b.mesh(Surface::Stone), Mat4::from_translation(c), &[(r, -3.0), (r, z + 0.45), (0.001, z + 0.45)], 8, false) }
    let c = c + Vec3::Z * 1.35;
    let body = [(10.0f32, 1.5f32), (13.0, 4.0), (14.5, 9.0), (14.0, 16.0), (12.0, 24.0), (9.0, 31.0), (6.6, 36.0), (6.0, 39.0)];
    let wide = |z: f32| body.windows(2).find(|w| z <= w[1].1).map_or(6.0, |w| w[0].0 + (w[1].0 - w[0].0) * ((z - w[0].1) / (w[1].1 - w[0].1)).clamp(0.0, 1.0));
    lathe(b.mesh(s), Mat4::from_translation(c), &body, if crate::low() { 26 } else { 48 }, false);
    // its feathers, row over row
    let rows = if crate::low() { 9 } else { 15 };
    for r in 0..rows {
        let z = 5.0 + 32.0 * r as f32 / rows as f32;
        let w = wide(z);
        let n = (TAU * w / if crate::low() { 3.4 } else { 2.1 }) as i32;
        for i in 0..n { let a = (i as f32 + 0.5 * (r % 2) as f32) / n as f32 * TAU; let d = Vec3::new(a.cos(), a.sin(), 0.0); if hash(i, r, 2753) < 0.10 { continue } plume(&mut b, s, c + d * (w + 0.05) + Vec3::Z * z, (d * 0.42 - Vec3::Z).normalize(), Vec3::new(-a.sin(), a.cos(), 0.0), if crate::low() { 5.2 } else { 3.6 }, if crate::low() { 1.15 } else { 0.72 }, -0.05) }
    }
    let h = c + Vec3::new(0.0, -1.6, 44.0);
    crate::far::lump(b.mesh(s), h, Vec3::new(6.6, 7.4, 6.8), Quat::IDENTITY, if crate::low() { 12 } else { 20 }, |_| 1.0);
    // (the beak, chipped; brows; one eye lit and one gone)
    tube(b.mesh(s), &[h + Vec3::new(0.0, -5.6, 0.6), h + Vec3::new(0.0, -9.6, 0.4), h + Vec3::new(0.0, -12.0, -1.6), h + Vec3::new(0.0, -12.3, -3.4)], |t| 2.5 - 2.2 * t, 12);
    for e in [-1.0f32, 1.0] {
        let eye = h + Vec3::new(e * 4.7, -4.3, 1.5);
        lump(b.mesh(Surface::Stone), eye, Vec3::splat(1.75), Quat::IDENTITY, 9, |_| 1.0);
        let out = Vec3::new(e * 0.75, -0.66, 0.05).normalize();
        lump(b.mesh(if e < 0.0 { Surface::LitGlass } else { Surface::Iron }), eye + out * 0.75, Vec3::splat(1.25), Quat::IDENTITY, 10, |_| 1.0);
        tube(b.mesh(s), &[eye + Vec3::new(-e * 1.6, -1.2, 1.5), eye + Vec3::new(e * 0.4, -0.7, 2.3), eye + Vec3::new(e * 2.2, 1.4, 2.6)], |t| 0.75 - 0.3 * t, 7);
        for i in 0..4 { plume(&mut b, s, h + Vec3::new(e * (1.0 + 1.3 * i as f32), 2.0 + i as f32, 5.2 - 0.6 * i as f32), Vec3::new(e * (0.15 + 0.12 * i as f32), 0.7, 0.8).normalize(), Vec3::X, 7.5 - i as f32, 0.9, 0.1) }
        // its feet
        for i in -1..=1 { let f = c + Vec3::new(e * 6.0 + i as f32 * 2.0, -12.0, 0.8); tube(b.mesh(s), &[f + Vec3::new(-i as f32 * 1.0, 5.0, 1.6), f + Vec3::new(0.0, 0.0, 0.6), f + Vec3::new(i as f32 * 0.6, -4.6, 0.2), f + Vec3::new(i as f32 * 0.7, -6.0, -0.5)], |t| 1.35 - 0.9 * t, 9) }
    }
    wing(&mut b, s, c + Vec3::new(-11.0, 0.0, 22.0), -Vec3::X, -Vec3::Y, 38.0);
    // the fallen one: its bones a ridge you can walk under, feathers sunk in the grass
    let (w0, w1) = (Vec2::new(26.0, 96.0), Vec2::new(96.0, 40.0));
    let way = (w1 - w0).normalize();
    let arm: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; let q = w0 + (w1 - w0) * t; q.extend(land.at(q) + 1.0 + 7.0 * (t * PI).sin()) }).collect();
    crate::far::tube(b.mesh(s), &arm, |t| 2.6 - 1.6 * t, 12);
    for i in 0..22 {
        let t = (i as f32 + 0.5) / 22.0;
        let q = arm[(t * 14.0) as usize].lerp(arm[((t * 14.0) as usize + 1).min(14)], (t * 14.0).fract());
        let d = Vec3::new(way.y, -way.x, 0.0) * -1.0;
        plume(&mut b, s, q, (d + Vec3::new(way.x, way.y, 0.0) * (0.9 * t - 0.2) - Vec3::Z * (0.16 + 0.2 * (t * PI).sin())).normalize(), Vec3::new(way.x, way.y, 0.25).normalize(), 26.0 - 8.0 * t, 1.6, 0.04);
    }
    let mut taken: Vec<(Vec2, f32)> = vec![(Vec2::new(0.0, 112.0), 27.0)];
    for i in 0..=6 { taken.push((w0 + (w1 - w0) * i as f32 / 6.0 + Vec2::new(-way.y, way.x) * 9.0, 15.0)) }
    // between its feet, a small bright altar with everything anybody's left there
    let a = c + Vec3::new(0.0, -17.6, 0.0);
    b.boxa(Surface::Stone, a + Vec3::new(-1.7, -0.7, -0.2), a + Vec3::new(1.7, 0.7, 1.05));
    b.boxa(Surface::PaleStone, a + Vec3::new(-1.95, -0.9, 1.05), a + Vec3::new(1.95, 0.9, 1.22));
    for i in 0..9 { let x = -1.6 + 0.4 * i as f32; if i % 2 == 0 { small.cyl(Surface::Frame, a + Vec3::new(x, 0.2, 1.22), 0.07, 0.3, 7, true); glow(&mut small, a + Vec3::new(x, 0.2, 1.6), Vec3::new(0.05, 0.05, 0.09)) } else { blossom(&mut small, a + Vec3::new(x, -0.3, 1.32), 0.17, i % 3) } }
    // the avenue up to it, and what's left of the walls
    for i in 0..8 { let y = -88.0 + 22.0 * i as f32; for e in [-1.0f32, 1.0] { let k = i * 2 + (e > 0.0) as i32; let x = e * 9.5 + if i < 3 { 4.0 } else { 0.0 }; let q = Vec2::new(x, y); taken.push((q, 6.0)); column(&mut b, on(x, y), 1.05, 2.5 + 7.0 * hash(k, 2, 2754), k) } }
    for i in 0..5 { let y = -78.0 + 34.0 * i as f32; let c = on(if i < 2 { 4.0 } else { 0.0 }, y); if i % 2 == 0 { for e in [-1.0f32, 1.0] { guardian(&mut b, c + Vec3::new(e * 6.0, 6.0, 0.0), 0.0, 1.1) } } }
    scatter(land, 5000, if crate::low() { 46 } else { 100 }, 2755, |i| 2.0 + 2.0 * hash(i, 4, 2755), 0.5, &mut taken, |i, q, r| {
        let c = land.on(q);
        let t = i as f32 * 1.7;
        match i % 4 {
            0 => column(&mut b, c, 0.8, 2.0 + 4.0 * hash(i, 5, 2755), i),
            1 => for j in 0..4 { b.boxr(Surface::Stone, c + Vec3::new((j as f32 * 1.9 + t).cos() * r * 0.5, (j as f32 * 1.9 + t).sin() * r * 0.5, 0.35), Vec3::new(1.7, 1.1, 1.0), Quat::from_rotation_z(t + j as f32) * Quat::from_rotation_x(0.2 * (j as f32 - 1.5))) },
            2 => { // a length of wall with a window in it
                let q = Quat::from_rotation_z(t);
                for j in 0..7 { for z in 0..(5 - (j as i32 - 3).abs()).max(1) { if (2..5).contains(&j) && z == 1 { continue } b.boxr(Surface::Stone, c + q * Vec3::X * (j as f32 - 3.0) * 0.86 + Vec3::Z * (0.2 + 0.72 * z as f32), Vec3::new(0.84, 0.8, 0.70), q) } }
            }
            _ => plume(&mut b, s, c + Vec3::Z * 0.2, Vec3::new(t.cos(), t.sin(), 0.12).normalize(), Vec3::new(-t.sin(), t.cos(), 0.1), 7.0, 0.9, 0.05),
        }
        for j in 0..3 { lump(small.mesh(Surface::Leaf), c + Vec3::new((t + j as f32 * 2.0).cos() * r * 0.6, (t + j as f32 * 2.0).sin() * r * 0.6, 0.15), Vec3::new(0.9, 0.8, 0.28), Quat::IDENTITY, 6, |d| 0.7 + 0.6 * fbm(Vec2::new(d.x * 3.0 + t, d.y * 3.0), 2756)) }
    });
    for (x, y) in [(6.0f32, -112.0f32), (0.0, -52.0), (5.0, -8.0), (-5.0, 34.0), (5.0, 70.0)] { lamp(&mut b, on(x, y), 2.9) }
    p.clear = taken.clone();
    p.clear.extend(country(&mut b, &mut small, land, stone, [Surface::Leaf, Surface::Gold], &taken, 5, 151));
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    floats(p, land);
    rocks(p, land, Surface::Rock, 400, 1.0);
    grow(p, land, 1500, 0.10, 0.22, 30.0);
}

// ---- Waxwell ----

/// One cell of comb, looking along `q`'s -y: six walls, and honey in it (1), a lid of wax (2) or nothing (0).
fn cell(b: &mut Builder, c: Vec3, q: Quat, r: f32, deep: f32, fill: usize) {
    let at = Mat4::from_rotation_translation(q * Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(PI / 6.0), c);
    lathe(b.mesh(Surface::Gold), at, &[(r * 0.86, -deep / 2.0), (r * 0.86, deep / 2.0), (r * 1.0, deep / 2.0), (r * 1.0, -deep / 2.0)], 6, true);
    match fill {
        1 => lathe(b.mesh(Surface::LitGlass), at, &[(r * 0.87, deep * 0.30), (0.001, deep * 0.36)], 6, false),
        2 => lathe(b.mesh(Surface::Thatch), at, &[(r * 0.87, deep * 0.46), (r * 0.5, deep * 0.54), (0.001, deep * 0.56)], 6, false),
        _ => lathe(b.mesh(Surface::Timber), at, &[(r * 0.87, -deep * 0.40), (0.001, -deep * 0.36)], 6, false),
    }
}

/// A skep to live in: coils of straw, a round door, a chimney of wax.
fn skep(b: &mut Builder, at: Mat4, r: f32, k: i32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let n = if crate::low() { 16 } else { 30 };
    let coils = 9;
    let line: Vec<(f32, f32)> = (0..coils * 2 + 1).map(|i| { let t = i as f32 / (coils * 2) as f32; let w = r * (1.0 - t.powf(2.6)).max(0.0).sqrt(); ((w + if i % 2 == 0 { 0.0 } else { 0.13 }).max(0.02), r * 1.55 * t) }).collect();
    lathe(b.mesh(Surface::Thatch), at, &line, n, false);
    b.boxr(Surface::Stone, c - Vec3::Z * 0.3, Vec3::new(r * 2.1, r * 2.1, 0.7), q);
    plate(b, Surface::Door, c + q * Vec3::new(0.0, -r * 1.0, 1.05), 0.98, q, 0.25);
    let ring: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; c + q * Vec3::new(a.cos() * 1.05, -r * 1.0 - 0.14, 1.05 + a.sin() * 1.05) }).collect();
    tube(b.mesh(Surface::Gold), &ring, |_| 0.13, 6);
    for s in [-1.0f32, 1.0] { let t = q * Quat::from_rotation_z(s * 0.95); cell(b, c + t * Vec3::new(0.0, -r * 0.96, 1.7), t, 0.55, 0.4, 1) }
    b.cyl(Surface::Gold, c + q * Vec3::new(r * 0.45, r * 0.2, r * 1.2), 0.26, r * 0.5, 6, true);
    if k % 2 == 0 { cell(b, c + q * Vec3::new(0.0, -r * 0.72, r * 1.12), q * Quat::from_rotation_x(0.5), 0.6, 0.35, 1) }
}

fn waxwell(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    for (i, (at, w, _)) in lots(land).into_iter().enumerate() { skep(&mut b, at, w * 0.52, i as i32) }
    square(&mut b, &mut small, land, Surface::Thatch, &[Surface::Gold, Surface::Frame, Surface::Shutter], 1601, [2, 0]);
    // the Great Comb: a wall of it, curving round a court with a pool of honey
    let mid = Vec2::new(0.0, 66.0);
    let c = on(mid.x, mid.y);
    let (r, big) = (27.0f32, if crate::low() { 1.9f32 } else { 1.5 });
    let cols = (PI * 1.16 * r / (big * 1.74)) as i32;
    for i in 0..cols {
        let u = (i as f32 + 0.5) / cols as f32;
        let a = -0.25 + (PI + 0.5) * u;
        let tall = 9.0 + 15.0 * (u * PI).sin().powf(0.8) + 4.0 * fbm(Vec2::new(u * 7.0, 1.0), 2763);
        for j in 0..(tall / (big * 1.5)) as i32 {
            let a = a + if j % 2 == 0 { 0.0 } else { big * 0.87 / r };
            let d = Vec3::new(a.cos(), a.sin(), 0.0);
            let h = hash(i, j, 2764);
            cell(&mut b, c + d * (r + 0.5 * hash(j, i, 2765)) + Vec3::Z * (big * 0.8 + j as f32 * big * 1.5), Quat::from_rotation_z(a - FRAC_PI_2), big, 2.4, if h < 0.42 { 1 } else if h < 0.62 { 2 } else { 0 });
        }
        // (solid behind)
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        b.boxr(Surface::Rock, c + d * (r + 1.6) + Vec3::Z * (tall * 0.45 - 1.0), Vec3::new(big * 1.9, 1.6, tall * 0.9 + 2.0), Quat::from_rotation_z(a - FRAC_PI_2));
    }
    let o = c + Vec3::new(0.0, 9.0, 0.0);
    for i in 0..18 { let a = i as f32 / 18.0 * TAU; b.boxr(Surface::Gold, o + Vec3::new(a.cos() * 7.0, a.sin() * 7.0, 0.3), Vec3::new(0.9, 2.5, 1.0), Quat::from_rotation_z(a)) }
    lathe(b.mesh(Surface::LitGlass), Mat4::from_translation(o + Vec3::Z * 0.42), &[(6.8, 0.0), (0.001, 0.03)], 18, false);
    for i in 0..5 { let a = 0.6 + 0.5 * i as f32; let t = c + Vec3::new(a.cos(), a.sin(), 0.0) * 25.4 + Vec3::Z * 13.0; let l: Vec<Vec3> = (0..=5).map(|k| t - Vec3::Z * (12.6 - 0.0) * k as f32 / 5.0).collect(); tube(b.mesh(Surface::LitGlass), &l, |t| 0.16 + 0.16 * t, 7) }
    // ladders up it, buckets, jars on shelves
    for (i, a) in [0.5f32, 1.5, 2.6].into_iter().enumerate() {
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let side = Vec3::new(-a.sin(), a.cos(), 0.0);
        let (lo, hi) = (c + d * 22.6, c + d * 25.2 + Vec3::Z * (11.0 + i as f32));
        for e in [-0.35f32, 0.35] { tube(b.mesh(Surface::Timber), &[lo + side * e, hi + side * e], |_| 0.07, 5) }
        for k in 0..22 { small.boxr(Surface::Timber, lo.lerp(hi, (k as f32 + 0.5) / 22.0), Vec3::new(0.06, 0.72, 0.06), Quat::from_rotation_z(a)) }
    }
    for (x, y, t) in [(-13.0f32, -6.0f32, 0.5f32), (13.0, -6.0, -0.5)] {
        let (e, q) = (on(mid.x + x, mid.y + y), Quat::from_rotation_z(t));
        for z in [0.5f32, 1.3, 2.1] { b.boxr(Surface::Door, e + Vec3::Z * z, Vec3::new(3.4, 0.7, 0.10), q); for j in 0..7 { lathe(small.mesh(Surface::LitGlass), Mat4::from_translation(e + q * Vec3::X * (-1.45 + 0.48 * j as f32) + Vec3::Z * (z + 0.05)), &[(0.16, 0.0), (0.18, 0.1), (0.18, 0.36), (0.12, 0.44)], 8, true); small.cyl(Surface::Frame, e + q * Vec3::X * (-1.45 + 0.48 * j as f32) + Vec3::Z * (z + 0.48), 0.14, 0.06, 8, true) } }
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, e + q * Vec3::X * s * 1.75 + Vec3::Z * 1.2, Vec3::new(0.12, 0.7, 2.6), q) }
    }
    // hives in rows along the road, and sunflowers higher than your head
    let mut taken: Vec<(Vec2, f32)> = vec![(mid, 33.0)];
    for i in 0..14 { let (x, y) = ([-9.0f32, 21.0][i % 2] + if i % 2 == 0 { -3.0 } else { 3.0 } * (i / 2 % 2) as f32, -104.0 + 13.0 * (i / 2) as f32); let c = on(x, y); taken.push((Vec2::new(x, y), 1.8)); b.boxr(Surface::Timber, c + Vec3::Z * 0.4, Vec3::new(1.4, 1.2, 0.12), Quat::IDENTITY); for (u, v) in [(-0.5f32, -0.4f32), (0.5, -0.4), (-0.5, 0.4), (0.5, 0.4)] { b.boxr(Surface::Timber, c + Vec3::new(u, v, 0.1), Vec3::new(0.1, 0.1, 0.7), Quat::IDENTITY) } lathe(b.mesh(Surface::Thatch), Mat4::from_translation(c + Vec3::Z * 0.46), &(0..9).map(|k| { let t = k as f32 / 8.0; ((0.6 * (1.0 - t.powf(2.4)).max(0.0).sqrt() + 0.05 * (k % 2) as f32).max(0.01), 1.0 * t) }).collect::<Vec<_>>(), 14, false); small.boxr(Surface::Iron, c + Vec3::new(0.0, -0.58, 0.55), Vec3::new(0.34, 0.12, 0.10), Quat::IDENTITY) }
    scatter(land, 24000, if crate::low() { 1500 } else { 3400 }, 2766, |_| 0.55, 0.5, &mut taken, |i, q, _| {
        if fbm(q / 24.0, 2767) < 0.54 { return }
        let c = land.on(q);
        let h = 1.7 + 1.3 * hash(i, 3, 2766);
        small.boxr(Surface::Shutter, c + Vec3::Z * h / 2.0, Vec3::new(0.07, 0.07, h), Quat::IDENTITY);
        let (f, t) = (c + Vec3::Z * h, Quat::from_rotation_z(-0.4 + 0.5 * hash(i, 4, 2766)) * Quat::from_rotation_x(0.3));
        for j in 0..if crate::low() { 8 } else { 14 } { let a = j as f32 / if crate::low() { 8.0 } else { 14.0 } * TAU; plume(&mut small, Surface::Awning, f, t * Vec3::new(a.cos(), -0.15, a.sin()).normalize(), t * Vec3::new(-a.sin(), 0.0, a.cos()), 0.52, 0.11, 0.0) }
        plate(&mut small, Surface::Door, f - t * Vec3::Y * 0.05, 0.22, t, 0.10);
        for s in [-1.0f32, 1.0] { plume(&mut small, Surface::Leaf, c + Vec3::Z * h * 0.45, Vec3::new(s, 0.2, 0.4).normalize(), Vec3::Y, 0.6, 0.15, 0.2) }
    });
    for (x, y) in [(6.0f32, -112.0f32), (3.0, -60.0), (12.0, -20.0), (5.0, 24.0), (-10.0, 44.0), (10.0, 44.0)] { lamp(&mut b, on(x, y), 2.8) }
    p.clear = country(&mut b, &mut small, land, style(Surface::Plaster, Surface::Thatch, true), [Surface::Leaf, Surface::Awning], &taken, 4, 161);
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    floats(p, land);
    rocks(p, land, Surface::Rock, 200, 0.8);
    grow(p, land, 900, 0.16, 0.14, 24.0);
}

// ---- Loftmoor ----

/// Where the balloons are moored (from the Moor's middle), and how much line they have.
const MOORED: [(f32, f32, f32); 5] = [(-26.0, 6.0, 11.0), (27.0, 4.0, 14.0), (-19.0, 28.0, 16.0), (20.0, 29.0, 10.0), (0.0, 37.0, 20.0)];

/// A balloon: its basket's floor at the origin. `k`: its colours.
fn balloon(b: &mut Builder, k: usize) {
    let cloths = [Surface::Terracotta, Surface::Frame, Surface::Snow, Surface::Gold, Surface::Shutter];
    let (o, r) = (Vec3::Z * 11.5, 5.6f32);
    let g = if crate::low() { 10 } else { 16 };
    // gores, turn and turn about
    let prof = |t: f32| { let a = -FRAC_PI_2 + 0.34 + t * (PI - 0.34); (r * a.cos().max(0.0) * if a < 0.0 { 1.0 - 0.14 * (a.sin()).powi(2) } else { 1.0 }, r * 1.12 * a.sin() * if a < 0.0 { 1.22 } else { 1.0 }) };
    for i in 0..g {
        let s = cloths[(k + if i % 2 == 0 { 0 } else { 1 + k % 2 }) % 5];
        crate::far::sheet(b.mesh(s), if crate::low() { 9 } else { 15 }, 5, true, |x, y| { let (w, z) = prof(x as f32 / if crate::low() { 8.0 } else { 14.0 }); let u = y as f32 / 4.0; let a = (i as f32 + u) / g as f32 * TAU; let puff = 1.0 + 0.035 * (u * PI).sin(); o + Vec3::new(a.cos() * w * puff, a.sin() * w * puff, z) });
    }
    let (mouth, low) = prof(0.0);
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; rope(b, &[o + Vec3::new(a.cos() * mouth, a.sin() * mouth, low), Vec3::new(a.cos() * 0.9, a.sin() * 0.9, 1.2)], 0.03) }
    lathe(b.mesh(Surface::Thatch), Mat4::IDENTITY, &[(0.001, 0.0), (0.9, 0.0), (1.05, 1.1), (1.15, 1.2), (1.05, 1.3), (0.95, 1.2), (0.82, 0.12), (0.001, 0.12)], 14, true);
    for z in [0.35f32, 0.75] { lathe(b.mesh(Surface::Timber), Mat4::IDENTITY, &[(0.95 + 0.1 * z, z - 0.05), (1.03 + 0.1 * z, z), (0.95 + 0.1 * z, z + 0.05)], 14, false) }
    b.cyl(Surface::Timber, Vec3::Z * 2.6, 0.3, 0.3, 8, true);
    b.cone(Surface::Gold, Vec3::Z * 2.9, 0.22, 0.9, 8);
    for i in 0..4 { let a = i as f32 * FRAC_PI_2 + 0.4; lump(b.mesh(Surface::Thatch), Vec3::new(a.cos() * 1.2, a.sin() * 1.2, 0.7), Vec3::new(0.2, 0.2, 0.34), Quat::IDENTITY, 6, |_| 1.0) }
}

fn loftmoor(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let plain = style(Surface::Plaster, Surface::Terracotta, true);
    p.bony = true;
    crate::camps::haven(&mut b, &mut small, land, 7);
    let _ = plain;
    conveyor(&mut b, land, crate::sky::PEAKS.len() + 3);
    let top = |x: f32, y: f32| (MOOR[0].at + Vec2::new(x, y)).extend(MOOR[0].high);
    // the moorings: a round of boards, a ring to tie to, steps, sandbags
    for (i, (x, y, _)) in MOORED.into_iter().enumerate() {
        let c = top(x, y);
        lathe(b.mesh(Surface::Door), Mat4::from_translation(c), &[(4.4, -0.6), (4.4, 0.32), (0.001, 0.32)], 22, false);
        lathe(b.mesh(Surface::Iron), Mat4::from_translation(c + Vec3::Z * 0.32), &[(0.5, 0.0), (0.42, 0.2), (0.2, 0.3), (0.16, 0.8), (0.3, 0.9), (0.001, 1.0)], 12, false);
        for j in 0..12 { let a = j as f32 / 12.0 * TAU + i as f32; if j % 4 == 0 { continue } lump(b.mesh(Surface::Thatch), c + Vec3::new(a.cos() * 3.9, a.sin() * 3.9, 0.55), Vec3::new(0.34, 0.5, 0.26), Quat::from_rotation_z(a), 6, |_| 1.0) }
        let m = pole(&mut b, c + Vec3::new(5.2, -2.0, 0.0), 5.0);
        lathe(small.mesh(Surface::Terracotta), Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, Vec3::new(0.85, 0.35, -0.2).normalize()), m), &[(0.42, 0.0), (0.34, 0.8), (0.22, 1.9)], 9, true);
    }
    // the sewing loft, long and high, and one being mended spread out by it
    let c = top(-28.0, -14.0);
    let q = Quat::from_rotation_z(0.62);
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    b.boxr(Surface::Stone, v(0.0, 0.0, -0.2), Vec3::new(17.0, 8.6, 1.2), q);
    b.boxr(Surface::Plaster, v(0.0, 0.0, 3.0), Vec3::new(16.0, 7.6, 5.4), q);
    for i in 0..6 { for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(-7.9 + 3.16 * i as f32, s * 3.85, 3.0), Vec3::new(0.3, 0.2, 5.4), q); if i < 5 && !(i == 2 && s < 0.0) { b.boxr(Surface::LitGlass, v(-6.3 + 3.16 * i as f32, s * 3.83, 3.4), Vec3::new(1.5, 0.14, 1.9), q); b.boxr(Surface::Frame, v(-6.3 + 3.16 * i as f32, s * 3.88, 3.4), Vec3::new(0.10, 0.14, 1.9), q) } } }
    b.boxr(Surface::Door, v(0.0, -3.86, 1.9), Vec3::new(2.4, 0.2, 3.0), q);
    let mut roof = Builder::new();
    landmarks::gable_roof(&mut roof, Vec3::ZERO, 16.4, 8.0, 5.6, 4.0, 0.9, Surface::Terracotta, Surface::Plaster);
    put(&mut b, roof, Mat4::from_rotation_translation(q, c));
    crate::far::sheet(small.mesh(Surface::Snow), 12, 18, true, |i, j| { let (x, y) = (j as f32 / 17.0, i as f32 / 11.0); let w = top(16.0 + 14.0 * x, -26.0 + 15.0 * y + 3.0 * x); w + Vec3::Z * (0.10 + 0.9 * fbm(Vec2::new(x * 4.0, y * 4.0), 2718) * (x * PI).sin() * (y * PI).sin()) });
    crate::far::sheet(small.mesh(Surface::Frame), 8, 12, true, |i, j| { let (x, y) = (j as f32 / 11.0, i as f32 / 7.0); top(19.0 + 7.0 * x, -22.0 + 7.0 * y) + Vec3::Z * (0.25 + 0.95 * fbm(Vec2::new(x * 3.0 + 2.0, y * 3.0), 2718) * (x * PI).sin() * (y * PI).sin()) });
    flags(&mut small, land, MOOR[0].at + Vec2::Y * 6.0, 10.0, 171);
    flags(&mut small, land, MOOR[0].at - Vec2::Y * 24.0, 8.0, 172);
    path(&mut small, land, &[MOOR[0].at - Vec2::Y * 34.0, MOOR[0].at - Vec2::Y * 2.0], 2.4, 171);
    for (x, y) in [(-5.0f32, -34.0f32), (5.0, -34.0), (-8.0, -6.0), (8.0, -6.0), (-9.0, 16.0), (9.0, 16.0)] { lamp(&mut b, top(x, y), 2.9) }
    let poles = [(11.5f32, 12.0f32), (-11.5, 12.0), (-11.0, -2.0), (11.0, -2.0)].map(|(x, y)| pole(&mut b, top(x, y), 6.0));
    for i in 0..4 { bunting(&mut small, poles[i], poles[(i + 1) % 4], &[Surface::Terracotta, Surface::Frame, Surface::Snow, Surface::Gold]) }
    seat(&mut small, top(4.0, 9.0), 0.4);
    for (x, y) in [(-15.0f32, -24.0f32), (-14.0, -25.0)] { crate_box(&mut b, top(x, y) + Vec3::Z * 0.4, 0.8, x) }
    // the kitchen, for the feast: a long table under an awning
    stall(&mut b, set(top(13.0, -14.0), -0.7), 2, Surface::Terracotta);
    b.boxr(Surface::Door, top(3.4, 4.0) + Vec3::Z * 0.85, Vec3::new(2.0, 7.4, 0.14), Quat::IDENTITY);
    for y in [1.0f32, 7.0] { b.boxr(Surface::Timber, top(3.4, y) + Vec3::Z * 0.42, Vec3::new(1.6, 0.16, 0.84), Quat::IDENTITY) }
    for i in 0..9 { lathe(small.mesh([Surface::Frame, Surface::Shutter, Surface::Gold][i % 3]), Mat4::from_translation(top(2.8 + 0.6 * (i % 3) as f32, 0.9 + 0.75 * i as f32) + Vec3::Z * 0.93), &[(0.08, 0.0), (0.2, 0.05), (0.24, 0.12)], 9, true) }
    p.clear = country(&mut b, &mut small, land, plain, [Surface::Leaf, Surface::Gold], &[(MOOR[0].at, MOOR[0].foot + 3.0)], 6, 171);
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    let r = crate::sky::run(land, &MOOR[0], -0.7, 2.4);
    crate::sky::falls(&mut p.falls, &r, &MOOR[0], -0.7, 2.4, 43);
    floats(p, land);
    rocks(p, land, Surface::Rock, 400, 1.1);
    grow(p, land, 1000, 0.18, 0.12, 22.0);
}

// ---- Rustholt ----

const AUTUMN: [Surface; 3] = [Surface::Snow, Surface::Gold, Surface::Terracotta];

/// The same over all the land behind.
pub fn maples(p: &mut Place, land: &Land) {
    let (mut b, mut leaves) = (Builder::new(), Builder::new());
    let i = land.isle;
    let mut n = 0;
    for t in 0..20000 {
        if n >= if crate::low() { 420 } else { 620 } { break }
        let h = |k: i32| hash(t, k, 2779);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * i.span() + i.mid();
        if i.core(q) > -14.0 || land.inland(q) < 12.0 || land.at(q) < 2.4 || land.road(q).0 < 6.0 || land.plot(q) < 3.0 || land.slope(q).length() > 0.8 || fbm(q / 80.0, 2780) < 0.42 { continue }
        n += 1;
        let c = land.on(q);
        maple(&mut b, &mut leaves, c, 8.0 + 8.0 * h(3), t);
        p.post(c - Vec3::Z * 0.4, 0.40, 4.0);
    }
    p.add(b.finish(), Mat4::IDENTITY, false);
    p.turned(leaves);
}

/// A tree with its leaves turned.
fn maple(b: &mut Builder, leaves: &mut Builder, c: Vec3, h: f32, k: i32) {
    let s = AUTUMN[k as usize % 3];
    let lean = Vec3::new((k as f32 * 1.3).cos(), (k as f32 * 2.7).sin(), 0.0) * h * 0.05;
    tube(b.mesh(Surface::Timber), &[c - Vec3::Z * 0.4, c + Vec3::Z * h * 0.25 + lean * 0.4, c + Vec3::Z * h * 0.55 + lean], |t| h * (0.045 - 0.022 * t), 8);
    for i in 0..4 {
        let a = i as f32 * 1.57 + k as f32;
        let from = c + Vec3::Z * h * (0.34 + 0.05 * i as f32) + lean * 0.6;
        let end = from + Vec3::new(a.cos(), a.sin(), 0.8) * h * 0.22;
        tube(b.mesh(Surface::Timber), &[from, end], |t| h * (0.018 - 0.010 * t), 5);
        leafy(leaves, if (i + k) % 5 == 0 { AUTUMN[(k as usize + 1) % 3] } else { s }, end, Vec3::new(h * 0.21, h * 0.21, h * 0.15), k + i);
    }
    leafy(leaves, s, c + Vec3::Z * h * 0.80 + lean, Vec3::new(h * 0.25, h * 0.25, h * 0.20), k + 9);
}

fn leafy(b: &mut Builder, s: Surface, c: Vec3, size: Vec3, k: i32) {
    let rows = if crate::low() { 7 } else { 9 };
    let m = b.mesh(s);
    let from = m.vertices.len();
    crate::far::lump(m, c, size, Quat::from_rotation_z(k as f32), rows, |d| 0.70 + 0.56 * fbm(Vec2::new(d.x * 3.6 + k as f32 * 3.1, d.y * 3.6 + d.z * 4.0), 2772));
    // (the leaves' picture laid evenly round it, about 5 m of it at a time)
    let cols = rows * 2 + 1;
    for (n, v) in m.vertices[from..].iter_mut().enumerate() { v.uv = [(n % cols) as f32 / (cols - 1) as f32 * (size.x * 1.25).round().max(1.0), (n / cols) as f32 / (rows - 1) as f32 * size.x * 0.6 + k as f32 * 0.37] }
}

/// A cask on its side, `r` across from its middle and `l` long, somebody's front door in the end of it. The front is -y.
fn cask(b: &mut Builder, at: Mat4, r: f32, l: f32) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    let lie = Mat4::from_rotation_translation(q * Quat::from_rotation_x(FRAC_PI_2), v(0.0, 0.0, r + 0.2));
    let w = |t: f32| r * (0.86 + 0.14 * (1.0 - (2.0 * t - 1.0).powi(2)));
    let mut line = vec![(0.001, -l / 2.0 + 0.3), (w(0.0) - 0.15, -l / 2.0 + 0.3), (w(0.0) - 0.15, -l / 2.0)];
    line.extend((0..=8).map(|i| (w(i as f32 / 8.0), l * (i as f32 / 8.0 - 0.5))));
    line.extend([(w(1.0) - 0.15, l / 2.0), (w(1.0) - 0.15, l / 2.0 - 0.3), (0.001, l / 2.0 - 0.3)]);
    let n = if crate::low() { 20 } else { 36 };
    lathe(b.mesh(Surface::Door), lie, &line, n, false);
    for t in [0.04f32, 0.2, 0.36, 0.64, 0.8, 0.96] { let (e, z) = (w(t), l * (t - 0.5)); lathe(b.mesh(Surface::Iron), lie, &[(e - 0.02, z - 0.13), (e + 0.07, z - 0.12), (e + 0.07, z + 0.12), (e - 0.02, z + 0.13)], n, false) }
    // (front is lie's +z)
    let y = -l / 2.0 + 0.24;
    b.boxr(Surface::Timber, v(0.0, y, 1.35), Vec3::new(1.7, 0.16, 2.7), q);
    b.boxr(Surface::Shutter, v(0.0, y - 0.06, 1.3), Vec3::new(1.3, 0.16, 2.3), q);
    b.boxr(Surface::Stone, v(0.0, -l / 2.0 - 0.5, 0.05), Vec3::new(2.4, 1.2, 0.3), q);
    for s in [-1.0f32, 1.0] { plate(b, Surface::LitGlass, v(s * r * 0.52, y - 0.06, r * 1.05), r * 0.16, q, 0.08); for a in [0.0f32, FRAC_PI_2] { b.boxr(Surface::Timber, v(s * r * 0.52, y - 0.12, r * 1.05), Vec3::new(r * 0.33, 0.06, 0.07), q * Quat::from_rotation_y(a)) } }
    plate(b, Surface::LitGlass, v(0.0, y - 0.06, r * 1.58), r * 0.13, q, 0.08);
    for (e, s) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { b.boxr(Surface::Timber, v(e * r * 0.62, s * l * 0.3, 0.25), Vec3::new(0.9, 0.5, r * 0.55), q * Quat::from_rotation_y(-e * 0.5)) }
    b.cyl(Surface::Brick, v(r * 0.3, l * 0.2, r * 1.9), 0.34, 1.7, 8, true);
    b.cone(Surface::Iron, v(r * 0.3, l * 0.2, r * 1.9 + 1.7), 0.5, 0.4, 8);
}

fn rustholt(p: &mut Place, land: &Land) {
    let (mut b, mut small, mut leaves) = (Builder::new(), Builder::new(), Builder::new());
    let on = |x: f32, y: f32| land.on(Vec2::new(x, y));
    for (i, (at, w, _)) in lots(land).into_iter().enumerate() { cask(&mut b, at, w * 0.36 + 0.3 * (i % 2) as f32, 6.8) }
    square(&mut b, &mut small, land, Surface::Terracotta, &[Surface::Snow, Surface::Gold, Surface::Frame], 1801, [4, 0]);
    // the Great Maple, and round it the three casks everybody's cider goes in
    let c = on(MAPLE.x, MAPLE.y);
    let n = if crate::low() { 20 } else { 40 };
    let rows = [-2.0f32, 0.0, 1.5, 4.0, 9.0, 16.0, 24.0];
    crate::far::sheet(b.mesh(Surface::Timber), rows.len(), n + 1, false, |i, j| { let (z, a) = (rows[i], j as f32 / n as f32 * TAU); let foot = (-z.max(0.0) / 2.6).exp(); let w = 3.6 * (1.0 - 0.014 * z) * (1.0 + 0.9 * foot) * (1.0 + (0.05 + 0.22 * foot) * (a * 6.0).sin()); c + Vec3::new(a.cos() * w, a.sin() * w, z) });
    for i in 0..11 {
        let (a, z) = (i as f32 * 2.4, 15.0 + 1.6 * i as f32);
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let l = 17.0 - 0.8 * i as f32;
        tube(b.mesh(Surface::Timber), &(0..=5).map(|j| { let t = j as f32 / 5.0; c + Vec3::Z * (z + 5.0 * t.powf(1.5)) + d * l * t }).collect::<Vec<_>>(), |t| 1.2 - 0.9 * t, 8);
        for j in 0..3 { let q = c + Vec3::Z * (z + 5.0 + 2.0 * j as f32) + d * l * (0.55 + 0.25 * j as f32); let s = 5.4 + 2.0 * hash(i, j, 2773); leafy(&mut leaves, AUTUMN[(i as usize * 2 + j as usize) % 3], q, Vec3::new(s, s, s * 0.62), i * 5 + j) }
    }
    leafy(&mut leaves, Surface::Snow, c + Vec3::Z * 35.0, Vec3::new(11.0, 11.0, 6.5), 77);
    for (i, a) in [0.35f32, FRAC_PI_2, PI - 0.35].into_iter().enumerate() { let q = MAPLE + Vec2::from_angle(a) * 25.0; cask(&mut b, set(land.on(q), facing(q, MAPLE)), 4.4 + 0.4 * (i == 1) as i32 as f32, 12.0) }
    // the press: a screw, a tub, apples in heaps
    let e = on(-13.0, 52.0);
    for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, e + Vec3::new(s * 2.0, 0.0, 2.2), Vec3::new(0.45, 0.45, 4.8), Quat::IDENTITY) }
    b.boxr(Surface::Timber, e + Vec3::Z * 4.4, Vec3::new(5.0, 0.6, 0.6), Quat::IDENTITY);
    b.cyl(Surface::Iron, e + Vec3::Z * 1.9, 0.16, 3.2, 10, true);
    b.boxr(Surface::Timber, e + Vec3::Z * 5.1, Vec3::new(0.2, 5.2, 0.2), Quat::from_rotation_z(0.6));
    lathe(b.mesh(Surface::Door), Mat4::from_translation(e), &[(1.5, 0.0), (1.6, 1.4), (1.5, 1.45), (1.4, 1.2)], 18, true);
    lathe(b.mesh(Surface::Door), Mat4::from_translation(e + Vec3::Z * 1.6), &[(1.3, 0.0), (1.3, 0.3), (0.001, 0.3)], 18, false);
    for (h, (x, y)) in [(-17.0f32, 55.0f32), (-17.5, 50.0), (12.0, 50.0)].into_iter().enumerate() { let o = on(x, y); for i in 0..some(80) { let (a, r) = (i as f32 * 2.4, 1.5 * (i as f32 / some(80) as f32).sqrt()); lump(small.mesh(if (i + h as i32) % 4 == 0 { Surface::Gold } else { Surface::Snow }), o + Vec3::new(a.cos() * r, a.sin() * r, 0.1 + 0.9 * (1.0 - r / 1.5)), Vec3::splat(0.15), Quat::IDENTITY, 5, |_| 1.0) } }
    cart(&mut b, on(14.0, 44.0), 0.7, 3);
    for i in 0..9 { barrel(&mut b, on(9.0 + 1.0 * (i % 3) as f32, 54.0 + 1.0 * (i / 3) as f32)) }
    p.add(landmarks::windmill(47), set(on(112.0, 60.0), -0.5), true);
    flags(&mut small, land, MAPLE - Vec2::Y * 17.0, 9.0, 181);
    let mut taken: Vec<(Vec2, f32)> = vec![(MAPLE, 36.0), (Vec2::new(112.0, 60.0), 9.0), (Vec2::new(-14.0, 48.0), 8.0), (Vec2::new(12.0, 48.0), 7.0)];
    let keep = taken.clone();
    let farms = country(&mut b, &mut small, land, style(Surface::Plaster, Surface::Terracotta, true), [Surface::Leaf, Surface::Gold], &keep, 6, 181);
    taken.extend(farms.iter().copied());
    let mut trunks = Vec::new();
    scatter(land, 9000, if crate::low() { 150 } else { 330 }, 2774, |i| 2.6 + 1.8 * hash(i, 4, 2774), 0.7, &mut taken, |i, q, r| { let c = land.on(q); maple(&mut b, &mut leaves, c, 7.0 + 2.6 * (r - 2.6) + 4.0 * hash(i, 5, 2774), i); trunks.push(c) });
    // leaves lying in drifts, pumpkins
    for i in 0..some(1500) {
        let q = Vec2::new(hash(i, 1, 2775) - 0.5, hash(i, 2, 2775) - 0.5) * land.isle.size * 0.9;
        if land.inland(q) < 14.0 || land.at(q) < 2.4 || fbm(q / 15.0, 2776) < 0.47 { continue }
        let (a, c) = (i as f32 * 1.7, land.on(q));
        for j in 0..3 { let e = a + j as f32 * 2.0; plume(&mut small, AUTUMN[(i + j) as usize % 3], c + Vec3::new(e.cos() * 0.5, e.sin() * 0.5, 0.05), Vec3::new(e.cos(), e.sin(), 0.12).normalize(), Vec3::new(-e.sin(), e.cos(), 0.0), 0.34, 0.12, 0.1) }
        if i % 23 == 0 && land.road(q).0 > 2.0 && land.plot(q) > 1.0 { for j in 0..8 { let e = j as f32 / 8.0 * TAU; lump(small.mesh(Surface::Gold), c + Vec3::new(e.cos() * 0.2, e.sin() * 0.2, 0.28), Vec3::new(0.2, 0.2, 0.3), Quat::IDENTITY, 6, |_| 1.0) } small.cyl(Surface::Leaf, c + Vec3::Z * 0.5, 0.05, 0.22, 5, true) }
    }
    for (x, y) in [(6.0f32, -110.0f32), (-4.0, -70.0), (8.0, -34.0), (0.0, 8.0), (-9.0, 40.0), (9.0, 38.0)] { lamp(&mut b, on(x, y), 2.8) }
    p.clear = farms;
    stand(p, b);
    p.seen();
    p.turned(leaves);
    p.add(small.finish(), Mat4::IDENTITY, false);
    for c in trunks { p.post(c - Vec3::Z * 0.4, 0.40, 4.0) }
    p.post(c - Vec3::Z, 4.0, 12.0);
    floats(p, land);
    rocks(p, land, Surface::Rock, 300, 0.9);
}

// ---- Magpie Cross ----

/// A tent, round, striped, with a pennant.
fn tent(b: &mut Builder, small: &mut Builder, at: Mat4, r: f32, k: usize) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let cloth = [Surface::Awning, Surface::Snow, Surface::Shutter, Surface::Frame];
    let n = if crate::low() { 12 } else { 24 };
    lathe(b.mesh(cloth[k % 4]), at, &[(r, -0.2), (r * 0.96, 2.2)], n, true);
    lathe(b.mesh(cloth[(k + 1) % 4]), at, &[(r * 1.12, 2.0), (r * 1.10, 2.25), (r * 0.55, 3.5), (r * 0.14, 5.2), (0.001, 5.5)], n, true);
    b.boxr(Surface::Iron, c + q * Vec3::new(0.0, -r * 0.97, 1.0), Vec3::new(1.3, 0.2, 2.1), q);
    for s in [-1.0f32, 1.0] { plume(small, cloth[(k + 1) % 4], c + q * Vec3::new(s * 0.15, -r - 0.05, 2.15), q * Vec3::new(s * 0.45, -0.1, -1.0).normalize(), q * Vec3::X, 2.2, 0.36, 0.0) }
    b.cyl(Surface::Gold, c + Vec3::Z * 5.3, 0.06, 1.6, 6, true);
    plume(small, cloth[k % 4], c + Vec3::Z * 6.7, Vec3::new(0.9, 0.3, 0.1).normalize(), Vec3::Z, 1.5, 0.3, 0.05);
}

fn magpie_cross(p: &mut Place, land: &Land) {
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let pied = style(Surface::Plaster, Surface::Slate, true);
    p.bony = true;
    crate::camps::haven(&mut b, &mut small, land, 12);
    let _ = pied;
    let on = |x: f32, y: f32| land.on(BAZAAR + Vec2::new(x, y));
    // the Hoard: everything anybody's lost, in one heap, and the bird that started it on top
    let c = on(0.0, 0.0);
    crate::far::lump(b.mesh(Surface::Gold), c - Vec3::Z * 0.6, Vec3::new(7.4, 7.0, 4.6), Quat::IDENTITY, if crate::low() { 12 } else { 22 }, |d| 0.80 + 0.40 * fbm(Vec2::new(d.x * 5.0, d.y * 5.0 + d.z * 3.0), 2783));
    for i in 0..some(260) {
        let (a, u) = (i as f32 * 2.4, (i as f32 + 0.5) / some(260) as f32);
        let r = 7.4 * u.sqrt();
        let q = c + Vec3::new(a.cos() * r, a.sin() * r, 3.7 * (1.0 - u).powf(0.55));
        let t = Quat::from_rotation_z(a) * Quat::from_rotation_x(hash(i, 1, 2784) * 2.0);
        let s = 0.24 + 0.24 * hash(i, 2, 2784);
        match i % 7 {
            0 => lathe(small.mesh(Surface::Gold), Mat4::from_rotation_translation(t, q), &[(s * 0.5, 0.0), (s * 0.2, s * 0.3), (s * 0.2, s), (s * 0.8, s * 1.4), (s, s * 2.0)], 9, true),
            1 => plate(&mut small, Surface::Gold, q, s, t, 0.05),
            2 => lump(small.mesh([Surface::Glass, Surface::Awning, Surface::Shutter][i as usize / 7 % 3]), q, Vec3::splat(s * 0.6), t, 5, |_| 1.0),
            3 => small.boxr(Surface::Iron, q, Vec3::new(0.10, 0.06, s * 5.0), t),
            4 => { let l: Vec<Vec3> = (0..=10).map(|j| { let e = j as f32 / 10.0 * TAU; q + t * Vec3::new(e.cos() * s, e.sin() * s, 0.0) }).collect(); tube(small.mesh(Surface::Gold), &l, |_| 0.05, 5) }
            5 => small.boxr(Surface::Door, q, Vec3::new(s * 2.2, s * 1.5, s * 1.4), t),
            _ => lump(small.mesh(Surface::Iron), q, Vec3::new(s, s, s * 0.7), t, 6, |_| 1.0),
        }
    }
    b.cyl(Surface::Timber, c, 0.42, 13.0, 10, true);
    let m = c + Vec3::Z * 13.0;
    lump(b.mesh(Surface::Slate), m + Vec3::Z * 1.3, Vec3::new(0.95, 1.7, 1.15), Quat::from_rotation_x(0.35), 12, |_| 1.0);
    lump(b.mesh(Surface::Frame), m + Vec3::new(0.0, -0.45, 0.95), Vec3::new(0.86, 1.2, 0.85), Quat::from_rotation_x(0.35), 10, |_| 1.0);
    lump(b.mesh(Surface::Slate), m + Vec3::new(0.0, -1.5, 2.7), Vec3::new(0.66, 0.78, 0.68), Quat::IDENTITY, 10, |_| 1.0);
    b.boxr(Surface::Iron, m + Vec3::new(0.0, -2.5, 2.6), Vec3::new(0.24, 1.0, 0.26), Quat::IDENTITY);
    { let l: Vec<Vec3> = (0..=12).map(|j| { let e = j as f32 / 12.0 * TAU; m + Vec3::new(e.cos() * 0.55, -2.95, 2.1 + e.sin() * 0.55) }).collect(); tube(b.mesh(Surface::Gold), &l, |_| 0.09, 6) }
    for e in [-1.0f32, 1.0] { lump(b.mesh(Surface::Gold), m + Vec3::new(e * 0.52, -1.9, 2.9), Vec3::splat(0.15), Quat::IDENTITY, 6, |_| 1.0); wing(&mut b, Surface::Slate, m + Vec3::new(e * 0.7, 0.0, 1.5), Vec3::X * e, -Vec3::Y, 4.4); plume(&mut b, Surface::Frame, m + Vec3::new(e * 0.9, -0.5, 1.8), Vec3::new(e, 0.0, 0.5).normalize(), Vec3::Z, 2.0, 0.34, 0.05) }
    for i in 0..4 { plume(&mut b, Surface::Slate, m + Vec3::new(0.12 * (i as f32 - 1.5), 1.6, 0.9), Vec3::new(0.08 * (i as f32 - 1.5), 1.0, -0.35).normalize(), Vec3::X, 4.2, 0.34, 0.0) }
    // rings of stalls and tents, four ways left open, strings of flags to them all
    let mut poles = Vec::new();
    for i in 0..16 {
        let a = (i as f32 + 0.5) / 16.0 * TAU;
        if (a * 2.0).sin().abs() < 0.40 { continue }
        let q = Vec2::from_angle(a) * 19.0;
        stall(&mut b, set(on(q.x, q.y), facing(q, Vec2::ZERO)), i % 6, [Surface::Awning, Surface::Snow, Surface::Shutter, Surface::Frame][i % 4]);
    }
    for i in 0..16 {
        let a = (i as f32 + 0.5) / 16.0 * TAU;
        if (a * 2.0).sin().abs() < 0.38 { poles.push(pole(&mut b, on(a.cos() * 27.0, a.sin() * 27.0), 7.0)); continue }
        let q = Vec2::from_angle(a) * 33.0;
        if i % 3 == 1 { house(&mut b, set(on(q.x, q.y), facing(q, Vec2::ZERO)), 6.6, 6.0, 1950 + i as u32, pied) } else { tent(&mut b, &mut small, set(on(q.x, q.y), facing(q, Vec2::ZERO)), 3.4, i) }
    }
    for q in &poles { bunting(&mut small, *q, c + Vec3::Z * 12.4, &[Surface::Snow, Surface::Frame, Surface::Shutter, Surface::Gold]) }
    flags(&mut small, land, BAZAAR - Vec2::Y * 13.0, 5.0, 191);
    path(&mut small, land, &[BAZAAR - Vec2::Y * 44.0, BAZAAR - Vec2::Y * 16.0], 3.0, 191);
    // rugs laid out with odds and ends, carts between
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU + 0.2;
        let q = on(a.cos() * 11.8, a.sin() * 11.8);
        if a.sin() < -0.86 { continue }
        let t = Quat::from_rotation_z(a);
        small.boxr([Surface::Awning, Surface::Snow, Surface::Terracotta][i % 3], q + Vec3::Z * 0.06, Vec3::new(1.5, 2.3, 0.07), t);
        for j in 0..8 { let o = q + t * Vec3::new(-0.45 + 0.9 * (j % 2) as f32, -0.85 + 0.55 * (j / 2) as f32, 0.12); match (i + j) % 4 { 0 => lathe(small.mesh(Surface::Gold), Mat4::from_translation(o), &[(0.1, 0.0), (0.17, 0.12), (0.06, 0.3), (0.1, 0.36)], 8, true), 1 => lump(small.mesh(Surface::Glass), o + Vec3::Z * 0.08, Vec3::splat(0.12), Quat::IDENTITY, 6, |_| 1.0), 2 => small.boxr(Surface::Door, o + Vec3::Z * 0.08, Vec3::new(0.32, 0.22, 0.2), t), _ => small.cyl(Surface::Iron, o, 0.12, 0.18, 8, true) } }
    }
    for (x, y, t) in [(-26.0f32, -7.0f32, 0.3f32), (26.0, 7.0, 3.3), (7.0, 26.0, 1.4)] { cart(&mut b, on(x, y), t, (x + 40.0) as usize) }
    for (x, y) in [(-4.0f32, -26.0f32), (4.0, -36.0), (-14.0, -4.0), (14.0, 4.0), (-4.0, 26.0), (26.0, -5.0)] { lamp(&mut b, on(x, y), 3.0) }
    // the south gate, hung with keys
    let g = land.on(Vec2::new(0.0, BAZAAR.y - 74.0));
    for e in [-1.0f32, 1.0] { b.boxa(Surface::Brick, g + Vec3::new(e * 5.6 - 1.1, -1.1, -1.5), g + Vec3::new(e * 5.6 + 1.1, 1.1, 7.4)); b.boxa(Surface::PaleStone, g + Vec3::new(e * 5.6 - 1.4, -1.4, 7.4), g + Vec3::new(e * 5.6 + 1.4, 1.4, 8.0)); b.cone(Surface::Slate, g + Vec3::new(e * 5.6, 0.0, 8.0), 1.7, 2.6, 4) }
    let bar: Vec<Vec3> = (0..=8).map(|i| { let u = i as f32 / 4.0 - 1.0; g + Vec3::new(u * 4.8, 0.0, 6.6 + 0.8 * (1.0 - u * u)) }).collect();
    tube(b.mesh(Surface::Iron), &bar, |_| 0.16, 7);
    for i in 0..13 { let u = (i as f32 + 0.5) / 6.5 - 1.0; let o = g + Vec3::new(u * 4.5, 0.0, 6.4 + 0.8 * (1.0 - u * u)); let l = 0.5 + 0.8 * hash(i, 1, 2785); rope(&mut small, &[o, o - Vec3::Z * l], 0.02); let k = o - Vec3::Z * (l + 0.2); plate(&mut small, Surface::Gold, k, 0.17, Quat::from_rotation_z(i as f32), 0.05); small.boxr(Surface::Gold, k - Vec3::Z * 0.42, Vec3::new(0.06, 0.05, 0.56), Quat::from_rotation_z(i as f32)); small.boxr(Surface::Gold, k - Vec3::Z * 0.62, Vec3::new(0.2, 0.05, 0.08), Quat::from_rotation_z(i as f32)) }
    p.clear = country(&mut b, &mut small, land, pied, [Surface::Leaf, Surface::Snow], &[(BAZAAR, 98.0), (Vec2::new(0.0, BAZAAR.y - 74.0), 9.0)], 5, 191);
    stand(p, b);
    p.seen();
    p.add(small.finish(), Mat4::IDENTITY, false);
    floats(p, land);
    rocks(p, land, Surface::Rock, 500, 1.1);
    grow(p, land, 1300, 0.18, 0.20, 34.0);
    let _ = (bed as fn(_, _, _, _, _), cloud as fn(_, _, _, _));
}

pub fn build(p: &mut Place, land: &Land) {
    match land.isle.kind {
        K::Spires => larkspire(p, land),
        K::Glass => glasshaven(p, land),
        K::Steam => steamstair(p, land),
        K::Cane => canebrake(p, land),
        K::Statue => stillwing(p, land),
        K::Honey => waxwell(p, land),
        K::Loft => loftmoor(p, land),
        K::Autumn => rustholt(p, land),
        _ => magpie_cross(p, land),
    }
    if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("{}: {} thousand triangles, {} solid; farms and camps at {:?}", land.isle.name, p.triangles() / 1000, p.solids() / 1000, p.clear.iter().take(8).map(|c| c.0.round()).collect::<Vec<_>>()) }
    let _ = TOWN;
}

// ---- What moves on them ----

/// Balloons on their lines, steam off the pools, bees, and leaves coming down.
pub struct Breezes {
    balloons: Vec<(Vec<Entity>, Entity)>,
    steam: Vec<Entity>,
    bees: Vec<Entity>,
    leaves: Vec<Entity>,
}

pub fn dress(w: &mut World, r: &mut hearth_render::Renderer) -> Result<(), String> {
    use hearth_render::Material;
    let hidden = |w: &mut World, name: &str, m: hearth_game::Model| { let e = w.spawn_named(name, Transform::default()); w.insert(e, m); w.insert(e, hearth_game::Hidden); e };
    let mut line = Builder::new();
    line.boxa(Surface::Thatch, Vec3::new(0.0, -0.03, -0.03), Vec3::new(1.0, 0.03, 0.03));
    let line = hearth_game::Model { mesh: r.add_mesh(&line.finish().parts[0].1)?, material: crate::south::paint(Surface::Thatch) };
    let mut balloons = Vec::new();
    for k in 0..MOORED.len() + 2 {
        let mut b = Builder::new();
        balloon(&mut b, k);
        let mut parts = Vec::new();
        for (s, m) in &b.finish().parts { let m = hearth_game::Model { mesh: r.add_mesh(m)?, material: crate::south::paint(*s) }; parts.push(hidden(w, "Balloon", m)) }
        balloons.push((parts, hidden(w, "Balloon's line", line.clone())));
    }
    let one = |r: &mut hearth_render::Renderer, f: &dyn Fn(&mut Builder)| -> Result<hearth_render::MeshId, String> { let mut b = Builder::new(); f(&mut b); r.add_mesh(&b.finish().parts[0].1) };
    let puff = one(r, &|b| crate::far::lump(b.mesh(Surface::Snow), Vec3::ZERO, Vec3::ONE, Quat::IDENTITY, 8, |d| 0.75 + 0.5 * fbm(Vec2::new(d.x * 2.4, d.y * 2.4 + d.z * 2.0), 2790)))?;
    let bee = one(r, &|b| { lump(b.mesh(Surface::Gold), Vec3::ZERO, Vec3::new(0.05, 0.085, 0.05), Quat::IDENTITY, 6, |_| 1.0); for s in [-1.0f32, 1.0] { plume(b, Surface::Gold, Vec3::Z * 0.04, Vec3::new(s, 0.2, 0.5).normalize(), Vec3::Y, 0.12, 0.035, 0.0) } })?;
    let leaf = one(r, &|b| plume(b, Surface::Snow, Vec3::ZERO, Vec3::Y, Vec3::X, 0.30, 0.11, 0.15))?;
    let some = |n: usize| if crate::low() { n / 3 } else { n };
    let steam = (0..some(72)).map(|_| hidden(w, "Steam", hearth_game::Model { mesh: puff, material: Material { color: [0.95, 0.97, 1.0, 0.30], roughness: 1.0, no_shadow: true, emissive: [0.10, 0.11, 0.12], ..Default::default() } })).collect();
    let bees = (0..some(120)).map(|k| hidden(w, "Bee", hearth_game::Model { mesh: bee, material: Material { color: if k % 3 == 0 { [0.10, 0.06, 0.02, 1.0] } else { [0.85, 0.46, 0.04, 1.0] }, roughness: 0.7, no_shadow: true, double_sided: true, ..Default::default() } })).collect();
    let leaves = (0..some(150)).map(|k| hidden(w, "Leaf", hearth_game::Model { mesh: leaf, material: Material { color: [[0.62, 0.07, 0.03, 1.0], [0.80, 0.36, 0.03, 1.0], [0.55, 0.20, 0.04, 1.0]][k % 3], roughness: 0.9, no_shadow: true, double_sided: true, ..Default::default() } })).collect();
    w.insert_resource(Breezes { balloons, steam, bees, leaves });
    Ok(())
}

pub fn system(w: &mut World) {
    let Some(s) = w.remove_resource::<Breezes>() else { return };
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    let me = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.captain)).map_or(Vec3::ZERO, |t| t.translation);
    let off = |n: usize| me.truncate().distance(ISLES[n].home);
    let near = off(LOFTMOOR) < 1700.0;
    let mid = (ISLES[LOFTMOOR].home + MOOR[0].at).extend(MOOR[0].high);
    for (k, (parts, cord)) in s.balloons.iter().enumerate() {
        for &e in parts { show(w, e, near) }
        show(w, *cord, near && k < MOORED.len());
        if !near { continue }
        let f = k as f32;
        let sway = Vec3::new((t * 0.21 + f * 1.7).sin(), (t * 0.17 + f * 2.3).cos(), 0.35 * (t * 0.4 + f).sin());
        let at = if let Some((x, y, long)) = MOORED.get(k) { mid + Vec3::new(*x, *y, *long) + sway * 1.4 } else {
            // (two are off round the isle on business of their own)
            let a = t * 0.013 + f * PI;
            mid + Vec3::new(a.cos() * 210.0, a.sin() * 190.0, 34.0 + 16.0 * (f - 5.0)) + sway * 3.0
        };
        let q = Quat::from_rotation_z(0.25 * (t * 0.11 + f).sin() + f) * Quat::from_rotation_x(0.03 * sway.y);
        for &e in parts { if let Some(m) = w.get_mut::<Transform>(e) { (m.translation, m.rotation) = (at, q) } }
        if let Some((x, y, _)) = MOORED.get(k) {
            let from = mid + Vec3::new(*x, *y, 1.2);
            if let Some(m) = w.get_mut::<Transform>(*cord) { (m.translation, m.rotation, m.scale) = (from, Quat::from_rotation_arc(Vec3::X, (at - from).normalize()), Vec3::new(at.distance(from), 1.0, 1.0)) }
        }
    }
    let near = off(STEAMSTAIR) < 900.0;
    let top = ISLES[STEAMSTAIR].home + MOUND;
    let n = s.steam.len();
    for (k, &e) in s.steam.iter().enumerate() {
        show(w, e, near);
        if !near { continue }
        let i = k as i32;
        // (a third of it's the fountain at the top; the rest's off the pools down the sides)
        let life = (t * (0.10 + 0.05 * hash(i, 1, 2791)) + hash(i, 2, 2791)).fract();
        let (from, tall, big) = if k < n / 3 { (top + Vec2::new(-7.0, 8.0), 30.0, 3.4) } else { let a = i as f32 * 2.4; let r = 26.0 + 92.0 * hash(i, 3, 2791); (top + Vec2::from_angle(a) * r, 9.0, 2.2) };
        let ground = if k < n / 3 { 45.5 } else { 47.0 * smooth(152.0, 20.0, from.distance(top)) + 2.0 };
        if let Some(m) = w.get_mut::<Transform>(e) { *m = Transform { translation: from.extend(ground + tall * life.powf(0.8)) + Vec3::new(5.0 * life * life, 2.0 * life, 0.0), rotation: Quat::from_rotation_z(i as f32 + t * 0.1), scale: Vec3::splat((0.3 + big * life) * (1.0 - life.powi(4)).max(0.01)) } }
    }
    for (all, n, box_, fall) in [(&s.bees, WAXWELL, 44.0f32, false), (&s.leaves, RUSTHOLT, 60.0, true)] {
        let near = off(n) < 380.0;
        for (k, &e) in all.iter().enumerate() {
            show(w, e, near);
            if !near { continue }
            let i = k as i32;
            let h = |j: i32| hash(i, j, 2792);
            let drift = Vec2::new(h(1), h(2)) * box_ + if fall { Vec2::new(t * (0.7 + h(3)), t * 0.35) } else { Vec2::new((t * (0.5 + h(3)) + i as f32).sin(), (t * (0.6 + h(4)) + i as f32 * 2.0).cos()) * 2.6 };
            let q = me.truncate() + Vec2::new((drift.x - me.x).rem_euclid(box_), (drift.y - me.y).rem_euclid(box_)) - box_ / 2.0;
            let z = if fall { me.z - 1.5 + 15.0 * (1.0 - (t * (0.055 + 0.03 * h(5)) + h(6)).fract()) } else { me.z + 0.1 + 2.2 * h(5) + 0.4 * (t * (1.1 + h(6)) + i as f32).sin() };
            let turn = if fall { Quat::from_rotation_z(t * (0.8 + h(7)) + i as f32) * Quat::from_rotation_x((t * 1.7 + i as f32).sin()) } else { Quat::from_rotation_z(t * (0.5 + h(3)) + i as f32) };
            if let Some(m) = w.get_mut::<Transform>(e) { (m.translation, m.rotation) = (q.extend(z), turn) }
        }
    }
    w.insert_resource(s);
}
