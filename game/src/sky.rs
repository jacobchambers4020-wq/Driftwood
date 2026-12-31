//! Sky Peak Island, the South Sea's starter island: eight mountains straight up out of the water, rope bridges between the high ones,
//! a two-way conveyor down to a dock from each, and on the tallest, Crown Peak, the castle of the Skyborn, the bird folk who rule it.
//! Jacob's own design: the peaks, their order, the bridges and the names are from art/Sky Peak royal archipelago.png and browser/index.html.

use crate::craft::Craft;
use crate::far::sheet;
use crate::isles::{Kind, ISLES};
use crate::land::{fbm, hash, smooth, Land};
use crate::place::{Place, DECK};
use crate::settle::{barrel, crate_box, facing, on, rocks, set};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::landmarks;
use hearth_game::town::{Builder, Surface};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Its number in `ISLES`.
pub const SKY: usize = 18;

pub struct Peak {
    pub name: &'static str,
    pub at: Vec2,
    /// How far from its middle the top's edge is, how high that is, and how far out its foot.
    pub top: f32,
    pub high: f32,
    pub foot: f32,
}

pub const fn peak(name: &'static str, x: f32, y: f32, top: f32, high: f32, foot: f32) -> Peak {
    Peak { name, at: Vec2::new(x, y), top, high, foot }
}

pub const CROWN: usize = 2;
/// (In the browser version's order.)
pub static PEAKS: [Peak; 8] = [
    peak("Human Village", -205.0, 150.0, 36.0, 74.0, 64.0),
    peak("Trading Village", -75.0, 215.0, 40.0, 84.0, 71.0),
    peak("Crown Peak", 0.0, 0.0, 64.0, 118.0, 129.0),
    peak("Forge Peak", -310.0, 50.0, 36.0, 68.0, 62.0),
    peak("Windwatch", 245.0, 130.0, 38.0, 76.0, 67.0),
    peak("Garden Peak", 95.0, 215.0, 42.0, 82.0, 73.0),
    peak("Harbor Bluff", -205.0, -130.0, 38.0, 26.0, 52.0),
    peak("Lantern Bluff", 205.0, -130.0, 42.0, 28.0, 56.0),
];
/// Which summits have a bridge between them.
pub const BRIDGES: [(usize, usize); 5] = [(3, 0), (0, 1), (1, 2), (2, 5), (5, 4)];
/// The sea caves: whose foot each is at, and which way round it (from east, anticlockwise).
pub const CAVES: [(usize, f32); 4] = [(0, 2.05), (3, 3.30), (5, 1.10), (7, 0.15)];

/// The level ground each dock starts from: its middle, how far across from it, how high.
pub fn shelf(k: usize) -> (Vec2, f32, f32) {
    let p = &PEAKS[k];
    if k == CROWN { (Vec2::new(0.0, -140.0), 16.0, 2.8) } else { (p.at - Vec2::Y * (p.foot + 4.0), 9.0, 2.6) }
}

pub fn cave(k: usize) -> (Vec2, f32) {
    let (p, a) = (&PEAKS[CAVES[k].0], CAVES[k].1);
    (p.at + Vec2::from_angle(a) * (p.foot + 3.0), a)
}

/// The peaks of an isle that has cliffs like these.
pub fn peaks_of(k: Kind) -> &'static [Peak] {
    match k { Kind::Peaks => &PEAKS, Kind::Kites => &crate::south::KITES, Kind::Thunder => &crate::south::THUNDER, Kind::Spires => &crate::outer::SPIRES, Kind::Loft => &crate::outer::MOOR, _ => &[] }
}

/// The conveyors that aren't on Sky Peak: the isle, which of its peaks, and how high the ground is at the bottom.
pub const LIFTS: [(usize, usize, f32); 4] = [(crate::south::KITEWIND, 0, 8.0), (crate::south::THUNDERHEAD, 0, 12.0), (crate::outer::LARKSPIRE, 0, 9.0), (crate::outer::LOFTMOOR, 0, 9.0)];

/// Which isle a conveyor's on, and where it goes.
pub fn belt_of(k: usize) -> (usize, &'static Peak) {
    if k < PEAKS.len() { return (SKY, &PEAKS[k]) }
    let (isle, n, _) = LIFTS[k - PEAKS.len()];
    (isle, &peaks_of(ISLES[isle].kind)[n])
}

/// How far out from a peak's middle a place is, its buttresses and gullies counted in.
pub fn off(p: &Peak, q: Vec2) -> f32 {
    let d = q - p.at;
    let a = d.y.atan2(d.x);
    let round = Vec2::new(a.cos(), a.sin()) * p.foot;
    let out = smooth(p.top - 4.0, p.top + 10.0, d.length());
    d.length() + (fbm(round / 15.0 + p.at, 1811) - 0.5) * (5.0 + 17.0 * out) + (fbm(round / 5.5 + p.at, 1812) - 0.5) * 6.0 * out
}

pub fn inland(q: Vec2) -> f32 {
    let mut d = f32::MIN;
    for (k, p) in PEAKS.iter().enumerate() {
        let s = shelf(k);
        d = d.max(p.foot - off(p, q)).max(s.1 + 3.0 - q.distance(s.0));
    }
    (0..CAVES.len()).fold(d, |d, k| d.max(11.0 - q.distance(cave(k).0)))
}

/// How high a peak stands at a place (far below everything, off it).
pub fn cliff(p: &Peak, q: Vec2) -> f32 {
    let o = off(p, q);
    if o > p.foot { return -99.0 }
    let t = ((o - p.top) / (p.foot - p.top)).clamp(0.0, 1.0);
    // sheer at the top, easing out to its foot, with ledges
    let ledge = 0.055 * (t * 15.0 + 5.0 * fbm(q / 21.0, 1813)).sin() * smooth(0.03, 0.18, t) * smooth(1.0, 0.7, t);
    let up = ((1.0 - t).powf(1.7) + ledge).clamp(0.0, 1.0);
    p.high * up + if t <= 0.0 { (fbm(q / 17.0, 1814) - 0.5) * 0.7 } else { 0.0 }
}

pub fn height(q: Vec2, d: f32) -> f32 {
    let mut h = if d < 0.0 { (d * 0.17).max(-22.0) } else { 2.4 * (1.0 - (-d / 9.0).exp()) };
    for p in &PEAKS { h = h.max(cliff(p, q)) }
    // the tops, the docks and the caves' ledges are level
    for (k, p) in PEAKS.iter().enumerate() {
        let r = p.top - 9.0;
        h = p.high + (h - p.high) * smooth(r, r + 4.0, q.distance(p.at));
        let (c, r, z) = shelf(k);
        h = z + (h - z) * smooth(r, r + 9.0, q.distance(c));
    }
    for k in 0..CAVES.len() {
        h = 1.5 + (h - 1.5) * smooth(7.5, 14.0, q.distance(cave(k).0));
    }
    h
}

/// Where nothing grows on the tops: the squares, the paths up from the conveyors, the castle's court.
pub fn trodden(q: Vec2) -> bool {
    PEAKS.iter().enumerate().any(|(k, p)| { let d = q - p.at; d.length() < p.top && (k == CROWN || d.length() < p.top - 20.0 || d.x.abs() < 2.4 && d.y < 0.0) })
}

/// Where on the cliffs' picture a place is: round the peak it's on, and up it. (There and back again, so there's no seam.)
pub fn cliff_uv(p: Vec3, kind: Kind) -> [f32; 2] {
    let q = p.truncate();
    let k = peaks_of(kind).iter().min_by(|a, b| (q.distance(a.at) - a.foot).total_cmp(&(q.distance(b.at) - b.foot))).unwrap_or(&PEAKS[0]);
    let d = q - k.at;
    [d.x.atan2(-d.y).abs() / PI * (k.foot / 32.0).round().max(1.0) + k.at.x * 0.013, p.z / 118.0 + 0.05 * (d.x / 17.0).sin()]
}

/// The line a peak's conveyor runs along, from its dock to its top, a metre or so at a time. From the isle's middle.
pub fn belt(land: &Land, k: usize) -> Vec<Vec3> {
    if k >= PEAKS.len() { return climb(land, belt_of(k).1, LIFTS[k - PEAKS.len()].2, 0.5, 0.30, 1.0) }
    climb(land, &PEAKS[k], shelf(k).2, if k == CROWN { 4.0 } else { 0.5 }, if k == CROWN { 0.27 } else { 0.30 }, if k % 2 == 0 { 1.0 } else { -1.0 })
}

/// A conveyor's line up a peak from ground so high at its foot, `out` metres beyond it, swinging from side to side by a share of its height.
fn climb(land: &Land, p: &Peak, from: f32, out: f32, swing: f32, side: f32) -> Vec<Vec3> {
    let (a, b) = (p.foot + out, p.top + 2.5);
    let swing = p.high * swing;
    let flat = |t: f32| p.at + Vec2::new(-swing * (t * TAU).sin() * side, -(a + (b - a) * t));
    let n = 160;
    let mut far = vec![0.0f32];
    for i in 1..=n { far.push(far[i - 1] + flat(i as f32 / n as f32).distance(flat((i - 1) as f32 / n as f32))) }
    let long = far[n];
    let (low, high) = (from + 0.50, p.high + 0.50);
    let mut line: Vec<Vec3> = (0..=n).map(|i| {
        let (q, t) = (flat(i as f32 / n as f32), i as f32 / n as f32);
        // (well clear of the rock, but down to the ground at both ends)
        let clear = 0.45 + 0.65 * smooth(0.0, 0.06, t) * smooth(1.0, 0.94, t);
        q.extend((low + (high - low) * far[i] / long).max(land.at(q) + clear).min(high))
    }).collect();
    // (never down on the way up, and no sudden steps)
    for i in 1..line.len() { line[i].z = line[i].z.max(line[i - 1].z) }
    for _ in 0..12 {
        let z: Vec<f32> = line.iter().map(|q| q.z).collect();
        for i in 1..line.len() - 1 { line[i].z = (z[i - 1] + z[i] + z[i + 1]) / 3.0 }
    }
    for i in 1..=8 { line.push((p.at - Vec2::Y * (b - i as f32 * 1.2)).extend(high)) }
    let start = line[0];
    for i in 1..=2 { line.insert(0, start - Vec3::Y * i as f32 * 1.2) }
    line
}

/// So far along a line, and the way it goes there.
pub fn along(line: &[Vec3], mut s: f32) -> (Vec3, Vec3) {
    for w in line.windows(2) {
        let l = w[0].distance(w[1]);
        if s <= l { return (w[0].lerp(w[1], s / l.max(1e-4)), (w[1] - w[0]).normalize_or(Vec3::Y)) }
        s -= l;
    }
    let n = line.len();
    (line[n - 1], (line[n - 1] - line[n - 2]).normalize_or(Vec3::Y))
}

pub fn length(line: &[Vec3]) -> f32 {
    line.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// To the right of the way a line goes, level.
pub fn beside(way: Vec3) -> Vec3 {
    Vec3::new(way.y, -way.x, 0.0).normalize_or(Vec3::X)
}

/// How far each of the two lanes is from the middle (up on the right, down on the left).
pub const LANE: f32 = 1.05;

/// The ends of a bridge, at the very edges of the two tops.
pub fn span(land: &Land, a: usize, c: usize) -> (Vec3, Vec3) {
    let all = peaks_of(land.isle.kind);
    let edge = |p: &Peak, to: &Peak| {
        let d = (to.at - p.at).normalize();
        let far = (0..80).map(|i| p.top - 8.0 + i as f32 * 0.25).find(|r| land.at(p.at + d * *r) < p.high - 0.35).unwrap_or(p.top);
        (p.at + d * (far - 0.5)).extend(p.high + 0.05)
    };
    (edge(&all[a], &all[c]), edge(&all[c], &all[a]))
}

// ---- What it's built of ----

/// The far isles' round shapes, with no more sides to them than their size needs (there's a great deal of small stuff here).
fn sides(n: usize, size: f32, least: usize) -> usize {
    let k = if size < 0.12 { 0.5 } else if size < 0.35 { 0.7 } else { 1.0 } * if crate::low() { 0.6 } else { 1.0 };
    ((n as f32 * k).round() as usize).clamp(least.min(n), n)
}

pub fn lump(m: &mut hearth_render::MeshData, c: Vec3, size: Vec3, turn: Quat, rows: usize, dent: impl Fn(Vec3) -> f32) {
    crate::far::lump(m, c, size, turn, sides(rows, size.max_element(), if size.max_element() < 0.35 && crate::low() { 3 } else { 4 }), dent)
}

pub fn lathe(m: &mut hearth_render::MeshData, at: Mat4, line: &[(f32, f32)], n: usize, both: bool) {
    let wide = line.iter().map(|l| l.0).fold(0.0, f32::max);
    crate::far::lathe(m, at, line, sides(n, wide, 6), both)
}

pub fn tube(m: &mut hearth_render::MeshData, line: &[Vec3], r: impl Fn(f32) -> f32, n: usize) {
    let wide = r(0.4);
    crate::far::tube(m, line, r, sides(n, wide * 1.6, 3))
}

pub fn rope(b: &mut Builder, line: &[Vec3], r: f32) {
    let m = b.mesh(Surface::Thatch);
    let from = m.vertices.len();
    // (every other point will do on a laptop)
    let some: Vec<Vec3> = if crate::low() && line.len() > 6 { line.iter().step_by(2).chain((line.len() % 2 == 0).then(|| &line[line.len() - 1])).copied().collect() } else { line.to_vec() };
    crate::far::tube(m, &some, |_| r, if crate::low() { 3 } else { 4 });
    m.vertices[from..].iter_mut().for_each(|v| v.uv = [v.uv[1], v.uv[0]]);
}

/// A lamp's globe.
pub fn glow(b: &mut Builder, c: Vec3, size: Vec3) {
    let m = b.mesh(Surface::LitGlass);
    let from = m.vertices.len();
    lump(m, c, size, Quat::IDENTITY, 7, |_| 1.0);
    m.vertices[from..].iter_mut().for_each(|v| v.uv = [0.676 + 0.01 * (v.uv[0] - 0.3), 0.082 + 0.01 * (v.uv[1] - 0.3)]);
}

pub fn plate(b: &mut Builder, s: Surface, c: Vec3, r: f32, turn: Quat, thick: f32) {
    let at = Mat4::from_rotation_translation(turn * Quat::from_rotation_x(FRAC_PI_2), c);
    lathe(b.mesh(s), at, &[(r, 0.0), (r, thick), (0.001, thick)], 18, false);
}

/// One gilt feather standing at `c`, its root there and its point along `up`, broad across `side`.
pub fn plume(b: &mut Builder, s: Surface, c: Vec3, up: Vec3, side: Vec3, long: f32, wide: f32, bend: f32) {
    let out = up.cross(side).normalize_or(Vec3::Y);
    let shape = [0.30f32, 0.72, 0.96, 1.0, 0.92, 0.70, 0.36, 0.02];
    for turn in [1.0f32, -1.0] {
        let few = long < 1.3 || crate::low();
        sheet(b.mesh(s), if few { 4 } else { 8 }, if few { 3 } else { 5 }, false, |i, j| {
            let (i, u) = if few { ([0usize, 2, 5, 7][i], (j as f32 - 1.0) * turn) } else { (i, (j as f32 / 2.0 - 1.0) * turn) };
            let t = i as f32 / 7.0;
            c + up * long * t + out * bend * long * t * t + side * u * wide * shape[i] + out * turn * 0.20 * wide * shape[i] * (1.0 - u * u)
        });
    }
}

/// A wing opened out from `c` toward `side`: long feathers fanned from straight up to nearly level, two shorter rows over them.
pub fn wing(b: &mut Builder, s: Surface, c: Vec3, side: Vec3, front: Vec3, big: f32) {
    for (row, (n, long, wide)) in [(11, 1.0f32, 0.075f32), (9, 0.66, 0.080), (7, 0.38, 0.080)].into_iter().enumerate() {
        for k in 0..n {
            let u = k as f32 / (n - 1) as f32;
            let a = 1.42 - 1.22 * u;
            let way = (Vec3::Z * a.sin() + side * a.cos()).normalize();
            let root = c + side * big * (0.06 + 0.26 * u) + Vec3::Z * big * (0.10 * (u * PI).sin() + 0.03) + front * (0.028 + row as f32 * 0.035) * big;
            plume(b, s, root, way, way.cross(front).normalize(), big * long * (1.0 - 0.38 * u), big * wide, 0.05);
        }
    }
    let arm: Vec<Vec3> = (0..=10).map(|i| { let u = i as f32 / 10.0; c + side * big * (0.02 + 0.34 * u) + Vec3::Z * big * (0.13 * (u * PI).sin() + 0.02) + front * 0.13 * big }).collect();
    tube(b.mesh(s), &arm, |t| big * (0.060 - 0.030 * t), 9);
}

/// Cloth hung from a rail at `top`, facing `front`, with a gilt bird on it.
pub fn hanging(b: &mut Builder, top: Vec3, front: Vec3, w: f32, h: f32) {
    let side = Vec3::Z.cross(front).normalize();
    b.boxr(Surface::Gold, top + front * 0.05, Vec3::new(w + 0.5, 0.14, 0.14), Quat::from_rotation_arc(Vec3::X, side));
    let at = |u: f32, v: f32| {
        let point = 1.0 - 0.14 * (1.0 - (2.0 * u - 1.0).abs());
        top + side * (u - 0.5) * w - Vec3::Z * h * v * point + front * (0.10 + 0.07 * (u * 9.0 + v * 2.0).sin() * v)
    };
    sheet(b.mesh(Surface::Snow), 8, 9, true, |i, j| at(j as f32 / 8.0, i as f32 / 7.0));
    for s in [-1.0f32, 1.0] {
        let e: Vec<Vec3> = (0..=6).map(|i| at(0.5 + s * 0.5, i as f32 / 6.0) + front * 0.03).collect();
        tube(b.mesh(Surface::Gold), &e, |_| 0.05, 5);
    }
    // the bird: a body, two wings, a tail
    let c = at(0.5, 0.42) + front * 0.10;
    let q = |x: f32, z: f32| (side * x + Vec3::Z * z).normalize();
    let k = w * 0.36;
    plume(b, Surface::Gold, c - Vec3::Z * k * 0.5, Vec3::Z, side, k * 1.35, k * 0.20, 0.0);
    for s in [-1.0f32, 1.0] {
        for (x, z, l) in [(0.95f32, 0.75f32, 1.15f32), (1.0, 0.40, 1.02), (1.0, 0.05, 0.80)] {
            plume(b, Surface::Gold, c + Vec3::Z * k * 0.10, q(x * s, z), q(-z * s, x), k * l, k * 0.15, 0.0);
        }
        plume(b, Surface::Gold, c - Vec3::Z * k * 0.35, q(0.35 * s, -1.0), q(1.0, 0.35 * s), k * 0.65, k * 0.13, 0.0);
    }
}

/// A round tower of dressed stone under a teal spire, `r` across from its middle and `h` to the eaves, a gilt feather on top.
pub fn tower(b: &mut Builder, c: Vec3, r: f32, h: f32, spire: f32) {
    let at = Mat4::from_translation(c);
    lathe(b.mesh(Surface::PaleStone), at, &[(r + 0.7, -2.5), (r + 0.7, 0.9), (r + 0.15, 1.3), (r, 2.0), (r * 0.97, h - 1.8), (r * 1.04, h - 1.5), (r * 1.20, h - 0.5), (r * 1.20, h + 0.3), (r * 0.9, h + 0.3)], 26, false);
    for z in [0.42f32, 0.74] { lathe(b.mesh(Surface::Gold), at, &[(r, h * z - 0.12), (r + 0.16, h * z), (r, h * z + 0.12)], 26, false) }
    // the spire: a little bell-shaped, ribbed with gold
    let line: Vec<(f32, f32)> = (0..=9).map(|i| { let t = i as f32 / 9.0; (r * 1.34 * (1.0 - t).powf(1.25).max(0.012), h + 0.1 + spire * t) }).collect();
    lathe(b.mesh(Surface::Slate), at, &line, 26, true);
    lathe(b.mesh(Surface::Gold), at, &[(r * 1.33, h + 0.02), (r * 1.40, h + 0.14), (r * 1.31, h + 0.30)], 26, true);
    let top = c + Vec3::Z * (h + spire);
    lump(b.mesh(Surface::Gold), top, Vec3::splat(r * 0.13), Quat::IDENTITY, 8, |_| 1.0);
    for a in [0.0f32, FRAC_PI_2] { plume(b, Surface::Gold, top, Vec3::Z, Vec3::new(a.cos(), a.sin(), 0.0), r * 0.95, r * 0.17, 0.0) }
    // slim lit windows, winding up it
    for i in 0..((h / 3.4) as i32).max(1) {
        for s in 0..3 {
            let a = -FRAC_PI_2 + i as f32 * 0.55 + s as f32 / 3.0 * TAU;
            let q = Quat::from_rotation_z(a + FRAC_PI_2);
            let w = c + Vec3::new(a.cos(), a.sin(), 0.0) * (r * 0.99) + Vec3::Z * (3.6 + i as f32 * 3.4);
            if w.z > c.z + h - 2.2 { continue }
            b.boxr(Surface::Frame, w, Vec3::new(1.05, 0.34, 2.1), q);
            b.boxr(Surface::LitGlass, w, Vec3::new(0.68, 0.46, 1.7), q);
        }
    }
}

/// A tall window with a round head, `w` wide and `h` high, in a wall that faces `front`; its sill's at `c`.
pub fn arched(b: &mut Builder, c: Vec3, front: Vec3, w: f32, h: f32) {
    let side = Vec3::Z.cross(front).normalize();
    let q = Quat::from_rotation_arc(Vec3::X, side);
    b.boxr(Surface::LitGlass, c + Vec3::Z * (h - w / 2.0) / 2.0 + front * 0.03, Vec3::new(w, 0.12, h - w / 2.0), q);
    plate(b, Surface::LitGlass, c + Vec3::Z * (h - w / 2.0) + front * 0.02, w / 2.0, Quat::from_rotation_arc(-Vec3::Y, front), 0.07);
    let edge: Vec<Vec3> = (0..=18).map(|i| { let t = i as f32 / 18.0; let (x, z) = if t < 0.3 { (-1.0, t / 0.3) } else if t > 0.7 { (1.0, (1.0 - t) / 0.3) } else { let a = PI - (t - 0.3) / 0.4 * PI; return c + side * a.cos() * w * 0.56 + Vec3::Z * (h - w / 2.0 + a.sin() * w * 0.56) + front * 0.12 }; c + side * x * w * 0.56 + Vec3::Z * z * (h - w / 2.0) + front * 0.12 }).collect();
    tube(b.mesh(Surface::PaleStone), &edge, |_| 0.17, 7);
    b.boxr(Surface::PaleStone, c - Vec3::Z * 0.12 + front * 0.16, Vec3::new(w * 1.4, 0.5, 0.26), q);
    b.boxr(Surface::Gold, c + Vec3::Z * h * 0.45 + front * 0.09, Vec3::new(w, 0.07, 0.07), q);
    b.boxr(Surface::Gold, c + Vec3::Z * h * 0.45 + front * 0.09, Vec3::new(0.07, 0.07, h * 0.9), q);
}

/// How high the hall's floor is over the courtyard, and the dais over that.
pub const FLOOR: f32 = 1.0;
pub const DAIS: f32 = 0.6;

/// Puts something up that can be walked into: its walls, floors and posts, not its gilding, lamps and cloth.
pub fn stand(p: &mut Place, b: Builder) {
    let mut made = b.finish();
    let mut trim = Builder::new().finish();
    let (hard, soft) = std::mem::take(&mut made.parts).into_iter().partition(|(s, _)| matches!(s, Surface::Stone | Surface::PaleStone | Surface::Plaster | Surface::Timber | Surface::Door | Surface::Brick | Surface::Iron | Surface::Terracotta | Surface::Shutter | Surface::Slate | Surface::Rock));
    (made.parts, trim.parts) = (hard, soft);
    p.add(made, Mat4::IDENTITY, true);
    p.add(trim, Mat4::IDENTITY, false);
}

/// The castle on Crown Peak: a hall open to whoever comes, towers round it, gilt wings over it.
fn castle(p: &mut Place, land: &Land) {
    let z = PEAKS[CROWN].high;
    let v = |x: f32, y: f32, h: f32| Vec3::new(x, y, z + h);
    let mut b = Builder::new();
    let (x0, y0, y1, tall) = (13.0f32, 8.0f32, 40.0f32, 19.0f32);
    // its footing and the steps up to the door
    b.boxa(Surface::Stone, v(-x0 - 1.4, y0 - 1.4, -2.0), v(x0 + 1.4, y1 + 1.4, FLOOR - 0.06));
    b.boxa(Surface::PaleStone, v(-x0 + 0.5, y0 - 1.3, FLOOR - 0.1), v(x0 - 0.5, y1 - 0.5, FLOOR));
    for i in 0..5 { b.boxa(Surface::PaleStone, v(-6.5 - 0.5 * (4 - i) as f32, y0 - 1.4 - 0.55 * (4 - i) as f32, -0.5), v(6.5 + 0.5 * (4 - i) as f32, y0 - 1.0, 0.2 * (i + 1) as f32)) }
    // the hall's walls, its door left open
    let door = 3.4f32;
    for s in [-1.0f32, 1.0] {
        let (l, r) = if s < 0.0 { (-x0, -door) } else { (door, x0) };
        b.boxa(Surface::PaleStone, v(l, y0, 0.0), v(r, y0 + 1.2, tall));
        b.boxa(Surface::PaleStone, v(if s < 0.0 { -x0 } else { x0 - 1.2 }, y0 + 1.2, 0.0), v(if s < 0.0 { -x0 + 1.2 } else { x0 }, y1, tall));
        // the great doors, thrown back
        b.boxr(Surface::Door, v(s * (door + 0.25), y0 - 1.35, FLOOR + 3.6), Vec3::new(0.24, 3.2, 7.2), Quat::from_rotation_z(s * 0.30));
        for h in [1.6f32, 5.6] { b.boxr(Surface::Gold, v(s * (door + 0.22), y0 - 1.35, FLOOR + h), Vec3::new(0.32, 3.1, 0.30), Quat::from_rotation_z(s * 0.30)) }
    }
    b.boxa(Surface::PaleStone, v(-door, y0, FLOOR + 7.2 + 1.7), v(door, y0 + 1.2, tall));
    for i in 0..9 {
        // (round-headed)
        let (a, e) = (i as f32 / 9.0 * PI, (i + 1) as f32 / 9.0 * PI);
        let m = (a + e) / 2.0;
        b.boxr(Surface::PaleStone, v(m.cos() * (door + 0.5), y0 + 0.6, FLOOR + 5.5 + m.sin() * (door + 0.5)), Vec3::new(1.5, 1.6, 1.45), Quat::from_rotation_y(-m + FRAC_PI_2));
    }
    let arch: Vec<Vec3> = (0..=20).map(|i| { let a = PI - i as f32 / 20.0 * PI; v(a.cos() * (door + 0.1), y0 - 0.12, FLOOR + 5.5 + a.sin() * (door + 0.1)) }).collect();
    tube(b.mesh(Surface::Gold), &arch, |_| 0.22, 8);
    b.boxa(Surface::PaleStone, v(-x0, y1 - 1.2, 0.0), v(x0, y1, tall));
    // the roof of it: a floor of beams inside, teal slopes outside
    b.boxa(Surface::Timber, v(-x0 + 0.6, y0 + 0.6, 13.6), v(x0 - 0.6, y1 - 0.6, 14.1));
    for k in 0..7 { b.boxa(Surface::Timber, v(-x0 + 1.0, y0 + 3.0 + k as f32 * 4.2, 13.0), v(x0 - 1.0, y0 + 3.6 + k as f32 * 4.2, 13.7)) }
    b.boxa(Surface::PaleStone, v(-x0 - 0.7, y0 - 0.7, tall), v(x0 + 0.7, y1 + 0.7, tall + 0.7));
    b.boxa(Surface::Gold, v(-x0 - 0.85, y0 - 0.85, tall + 0.25), v(x0 + 0.85, y1 + 0.85, tall + 0.5));
    landmarks::hip_roof(&mut b, v(0.0, (y0 + y1) / 2.0, 0.0), x0 * 2.0, y1 - y0, tall + 0.7, 9.0, 0.6, Surface::Slate);
    // inside: pillars, a long carpet, lamps, and the throne
    b.boxa(Surface::Snow, v(-1.7, y0 - 1.0, FLOOR), v(1.7, y1 - 6.5, FLOOR + 0.03));
    for s in [-1.0f32, 1.0] {
        b.boxa(Surface::Gold, v(s * 1.82 - 0.12, y0 - 1.0, FLOOR), v(s * 1.82 + 0.12, y1 - 6.5, FLOOR + 0.04));
        for k in 0..5 {
            let c = v(s * 7.2, y0 + 4.5 + k as f32 * 5.6, FLOOR);
            lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(1.05, 0.0), (1.05, 0.45), (0.72, 0.8), (0.62, 1.2), (0.55, 9.8), (0.70, 10.2), (1.10, 11.2), (1.10, 12.1)], 18, false);
            lathe(b.mesh(Surface::Gold), Mat4::from_translation(c), &[(0.60, 9.5), (0.74, 9.65), (0.60, 9.8)], 18, false);
            glow(&mut b, c + Vec3::new(-s * 0.95, 0.0, 3.5), Vec3::splat(0.26));
            b.boxa(Surface::Gold, c + Vec3::new(-s * 0.95 - 0.05, -0.05, 2.7), c + Vec3::new(-s * 0.95 + 0.05, 0.05, 3.3));
            arched(&mut b, v(s * (x0 - 1.2), y0 + 7.3 + k as f32 * 5.6 - 0.0, FLOOR + 2.4), Vec3::X * -s, 1.7, 6.5);
            arched(&mut b, v(s * x0, y0 + 7.3 + k as f32 * 5.6, FLOOR + 2.4), Vec3::X * s, 1.7, 6.5);
        }
        hanging(&mut b, v(s * 4.6, y1 - 1.3, 11.6), -Vec3::Y, 2.6, 6.6);
        hanging(&mut b, v(s * 8.2, y0, 15.4), -Vec3::Y, 3.6, 9.0);
    }
    for i in 0..3 { b.boxa(Surface::PaleStone, v(-5.0 + 0.4 * i as f32, y1 - 7.0 + 0.5 * i as f32, FLOOR - 0.1), v(5.0 - 0.4 * i as f32, y1 - 1.2, FLOOR + 0.2 * (i + 1) as f32)) }
    let t = v(0.0, y1 - 2.6, FLOOR + DAIS);
    b.boxa(Surface::PaleStone, t + Vec3::new(-1.0, -0.8, 0.0), t + Vec3::new(1.0, 0.6, 0.55));
    b.boxa(Surface::Snow, t + Vec3::new(-0.8, -0.75, 0.55), t + Vec3::new(0.8, 0.4, 0.68));
    b.boxa(Surface::Gold, t + Vec3::new(-1.0, 0.4, 0.0), t + Vec3::new(1.0, 0.65, 2.7));
    b.boxa(Surface::Snow, t + Vec3::new(-0.75, 0.34, 0.7), t + Vec3::new(0.75, 0.42, 2.4));
    for s in [-1.0f32, 1.0] {
        b.boxa(Surface::Gold, t + Vec3::new(s * 0.98 - 0.14, -0.8, 0.55), t + Vec3::new(s * 0.98 + 0.14, 0.5, 1.15));
        wing(&mut b, Surface::Gold, t + Vec3::new(s * 0.7, 0.5, 1.5), Vec3::X * s, -Vec3::Y, 2.6);
    }
    for a in 0..5 { let u = a as f32 / 2.0 - 1.0; plume(&mut b, Surface::Gold, t + Vec3::new(u * 0.5, 0.52, 2.6), Vec3::new(u * 0.45, 0.0, 1.0).normalize(), Vec3::X, 1.5 - 0.3 * u.abs(), 0.18, 0.0) }
    // over the door: the great gilt wings, and a feather between them
    let c = v(0.0, y0 - 0.3, 15.2);
    for s in [-1.0f32, 1.0] { wing(&mut b, Surface::Gold, v(s * 12.5, y0 + 2.5, 17.5), Vec3::X * s, -Vec3::Y, 17.0) }
    plate(&mut b, Surface::Gold, c + Vec3::Z * 0.6, 1.9, Quat::IDENTITY, 0.35);
    plate(&mut b, Surface::Snow, c + Vec3::Z * 0.6 - Vec3::Y * 0.2, 1.5, Quat::IDENTITY, 0.3);
    for (x, l) in [(-0.35f32, 1.9f32), (0.0, 2.4), (0.35, 1.9)] { plume(&mut b, Surface::Gold, c + Vec3::new(x, -0.6, -0.5), Vec3::new(x, 0.0, 1.0).normalize(), Vec3::X, l, 0.24, 0.0) }
    // side halls, lower, with a walk along their tops
    for s in [-1.0f32, 1.0] {
        let (l, r) = if s < 0.0 { (-32.0f32, -x0) } else { (x0, 32.0) };
        b.boxa(Surface::Stone, v(l - 0.5, 15.5, -2.0), v(r + 0.5, 35.5, 0.6));
        b.boxa(Surface::PaleStone, v(l, 16.0, 0.0), v(r, 35.0, 11.0));
        b.boxa(Surface::Gold, v(l - 0.3, 15.7, 10.4), v(r + 0.3, 35.3, 10.65));
        b.boxa(Surface::PaleStone, v(l - 0.4, 15.6, 10.65), v(r + 0.4, 35.4, 11.3));
        landmarks::hip_roof(&mut b, v((l + r) / 2.0, 25.5, 0.0), r - l - 1.0, 18.0, 11.3, 5.0, 0.3, Surface::Slate);
        for k in 0..3 { arched(&mut b, v(s * (17.5 + k as f32 * 4.6), 16.0, 2.6), -Vec3::Y, 1.5, 5.6) }
        for k in 0..4 { arched(&mut b, v(s * (17.5 + k as f32 * 4.0), 35.0, 2.6), Vec3::Y, 1.5, 5.6) }
        tower(&mut b, v(s * 15.0, 9.5, 0.0), 3.6, 27.0, 11.0);
        tower(&mut b, v(s * 33.0, 17.5, 0.0), 3.9, 18.0, 9.5);
        tower(&mut b, v(s * 30.0, 36.0, 0.0), 3.4, 22.0, 9.5);
        tower(&mut b, v(s * 10.5, 40.5, 0.0), 3.0, 32.0, 10.5);
    }
    // the great tower, up through the middle of it all, under a dome with the highest feather in the South Sea
    let m = v(0.0, 27.0, 0.0);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(m), &[(8.2, 14.0), (8.2, 27.5), (8.9, 28.2), (8.9, 29.4), (7.2, 29.6), (6.9, 31.0), (6.8, 40.5), (7.6, 41.6), (7.9, 42.6), (6.6, 42.7)], 36, false);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        arched(&mut b, m + d * 6.86 + Vec3::Z * 32.6, d, 1.35, 5.6);
        lathe(b.mesh(Surface::Gold), Mat4::from_translation(m + Vec3::new((a + 0.26).cos(), (a + 0.26).sin(), 0.0) * 7.15), &[(0.30, 29.6), (0.22, 30.2), (0.20, 40.2), (0.34, 41.2)], 9, false);
    }
    let dome: Vec<(f32, f32)> = (0..=12).map(|i| { let a = i as f32 / 12.0 * FRAC_PI_2; (7.5 * a.cos().max(0.03), 42.7 + 7.4 * a.sin()) }).collect();
    lathe(b.mesh(Surface::Slate), Mat4::from_translation(m), &dome, 36, false);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let rib: Vec<Vec3> = dome.iter().map(|(r, h)| m + Vec3::new(a.cos() * (r + 0.05), a.sin() * (r + 0.05), *h)).collect();
        tube(b.mesh(Surface::Gold), &rib, |t| 0.17 - 0.06 * t, 6);
    }
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(m), &[(7.6, 42.4), (8.1, 42.7), (7.6, 43.1)], 36, true);
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(m), &[(1.5, 49.6), (1.7, 50.2), (0.9, 50.8), (0.7, 51.6), (1.2, 52.2), (0.4, 52.8)], 18, false);
    for a in [0.0f32, 0.8, 1.6, 2.4] {
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        plume(&mut b, Surface::Gold, m + Vec3::Z * 52.2, Vec3::Z, d, 11.5, 1.75, 0.0);
        for s in [-1.0f32, 1.0] { plume(&mut b, Surface::Gold, m + Vec3::Z * 52.0, (Vec3::Z + d * s * 0.42).normalize(), (d - Vec3::Z * s * 0.42).normalize(), 6.2, 0.95, 0.10) }
    }
    stand(p, b);
    p.seen();
    // the courtyard: a fountain with a bird over it, a low wall round the edge, trees in tubs, flags
    let mut b = Builder::new();
    let c = v(0.0, -17.0, 0.0);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(6.6, -0.5), (6.6, 0.55), (6.9, 0.70), (6.9, 0.85), (6.1, 0.85), (6.0, 0.35), (1.6, 0.30)], 40, false);
    lathe(b.mesh(Surface::Glass), Mat4::from_translation(c), &[(6.05, 0.62), (0.001, 0.64)], 40, false);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(1.3, 0.2), (0.75, 0.9), (0.55, 2.2), (0.8, 2.6), (2.7, 3.0), (2.8, 3.2), (2.5, 3.2), (0.6, 2.95), (0.5, 3.6), (0.7, 3.9), (0.001, 3.95)], 28, false);
    lathe(b.mesh(Surface::Glass), Mat4::from_translation(c), &[(2.55, 3.12), (0.001, 3.14)], 28, false);
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let line: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; c + d * (2.75 + 1.3 * t.sqrt()) + Vec3::Z * (3.2 - 2.55 * t * t) }).collect();
        tube(b.mesh(Surface::Frame), &line, |t| 0.045 + 0.05 * t, 5);
    }
    let bird = c + Vec3::Z * 4.6;
    lump(b.mesh(Surface::Gold), bird, Vec3::new(0.55, 0.62, 0.95), Quat::from_rotation_x(-0.3), 14, |_| 1.0);
    lump(b.mesh(Surface::Gold), bird + Vec3::new(0.0, -0.42, 1.0), Vec3::new(0.36, 0.42, 0.38), Quat::IDENTITY, 12, |_| 1.0);
    tube(b.mesh(Surface::Gold), &[bird + Vec3::new(0.0, -0.75, 1.05), bird + Vec3::new(0.0, -1.0, 1.0), bird + Vec3::new(0.0, -1.08, 0.82)], |t| 0.15 - 0.13 * t, 8);
    for s in [-1.0f32, 1.0] { wing(&mut b, Surface::Gold, bird + Vec3::new(s * 0.35, 0.1, 0.25), Vec3::X * s, -Vec3::Y, 3.1) }
    for u in [-0.4f32, 0.0, 0.4] { plume(&mut b, Surface::Gold, bird + Vec3::new(0.0, 0.35, -0.6), Vec3::new(u, 0.9, -0.55).normalize(), Vec3::X, 1.7, 0.24, 0.0) }
    // paving in rings
    for (r, w) in [(9.0f32, 0.5f32), (13.0, 0.35)] { lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(r + w, 0.0), (r + w, 0.05), (r - w, 0.05), (r - w, 0.0)], 48, false) }
    // the wall round the edge: gaps for the conveyor and the bridges
    let gaps: Vec<Vec2> = [-Vec2::Y].into_iter().chain([1usize, 5].map(|k| PEAKS[k].at.normalize())).collect();
    let r = PEAKS[CROWN].top - 6.5;
    let n = 96;
    for k in 0..n {
        let d = Vec2::from_angle((k as f32 + 0.5) / n as f32 * TAU);
        if gaps.iter().any(|g| g.distance(d) * r < 5.0) { continue }
        let q = Quat::from_rotation_z(d.y.atan2(d.x) + FRAC_PI_2);
        let at = (d * r).extend(z);
        let long = TAU * r / n as f32;
        b.boxr(Surface::PaleStone, at + Vec3::Z * 0.25, Vec3::new(long + 0.02, 0.9, 1.2), q);
        b.boxr(Surface::PaleStone, at + Vec3::Z * 1.25, Vec3::new(long + 0.03, 0.75, 0.24), q);
        for i in 0..3 { lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(at + q * Vec3::X * (i as f32 - 1.0) * long / 3.0), &[(0.14, 0.85), (0.20, 0.98), (0.10, 1.14)], 7, false) }
        if k % 6 == 0 {
            b.boxr(Surface::PaleStone, at + Vec3::Z * 0.7, Vec3::new(1.2, 1.2, 2.2), q);
            lathe(b.mesh(Surface::Gold), Mat4::from_translation(at), &[(0.5, 1.8), (0.34, 2.0), (0.12, 2.1), (0.10, 2.5)], 10, false);
            glow(&mut b, at + Vec3::Z * 2.75, Vec3::splat(0.30));
        }
    }
    for s in [-1.0f32, 1.0] {
        for (x, y, h) in [(11.0f32, -2.0f32, 8.0f32), (17.0, -14.0, 9.0), (16.0, -29.0, 9.0), (7.0, -43.0, 8.0)] {
            // teal pennants on tall poles
            let c = v(s * x, y, 0.0);
            lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(c), &[(0.7, -0.4), (0.7, 0.4), (0.4, 0.7), (0.001, 0.75)], 12, false);
            b.cyl(Surface::Timber, c, 0.10, h, 8, true);
            plume(&mut b, Surface::Gold, c + Vec3::Z * h, Vec3::Z, Vec3::X, 1.1, 0.20, 0.0);
            sheet(b.mesh(Surface::Snow), 4, 10, true, |i, j| { let (u, w) = (j as f32 / 9.0, i as f32 / 3.0 - 0.5); c + Vec3::new(0.1 + u * 3.4, 0.22 * (u * 7.0 + x).sin() * u, h - 0.8 + w * 1.3 * (1.0 - u * 0.85) - 0.35 * u * u) });
        }
        for (x, y) in [(9.5f32, 3.0f32), (24.0, 11.0), (22.0, -22.0), (30.0, 3.0)] {
            let c = v(s * x, y, 0.0);
            b.boxa(Surface::PaleStone, c + Vec3::new(-0.75, -0.75, -0.1), c + Vec3::new(0.75, 0.75, 0.9));
            b.cone(Surface::Leaf, c + Vec3::Z * 0.8, 0.95, 3.6, 12);
            b.cone(Surface::Leaf, c + Vec3::Z * 2.2, 0.75, 3.2, 12);
        }
    }
    stand(p, b);
    let _ = land;
}

/// A conveyor: two belts of slats side by side on a trestle, a toothed wheel at each end.
pub fn conveyor(b: &mut Builder, land: &Land, k: usize) {
    let line = belt(land, k);
    let long = length(&line);
    let turned = |way: Vec3| { let s = beside(way); Quat::from_mat3(&glam::Mat3::from_cols(way, -s, way.cross(-s))) };
    let slats = (long / if crate::low() { 1.5 } else { 0.75 }) as i32;
    for i in 0..=slats {
        let (c, way) = along(&line, i as f32 / slats as f32 * long);
        let q = turned(way);
        for s in [-1.0f32, 1.0] {
            b.boxr(Surface::Iron, c + beside(way) * s * LANE - Vec3::Z * 0.10, Vec3::new(if crate::low() { 1.2 } else { 0.58 }, 1.72, 0.12), q);
            if i % 4 == 0 { b.boxr(Surface::Door, c + beside(way) * s * LANE - Vec3::Z * 0.01, Vec3::new(0.16, 1.72, 0.10), q) }
        }
    }
    let parts = (long / 2.6) as i32;
    for i in 0..parts {
        let (a, _) = along(&line, i as f32 / parts as f32 * long);
        let (e, _) = along(&line, (i + 1) as f32 / parts as f32 * long);
        let way = (e - a).normalize();
        let (m, q) = ((a + e) / 2.0, turned(way));
        for (x, h) in [(-2.08f32, 0.14f32), (0.0, 0.0), (2.08, 0.14)] { b.boxr(Surface::Timber, m + beside(way) * x + Vec3::Z * h, Vec3::new(a.distance(e) + 0.06, 0.26, 0.52), q) }
        b.boxr(Surface::Gold, m + beside(way) * 2.10 + Vec3::Z * 0.42, Vec3::new(a.distance(e) + 0.04, 0.12, 0.07), q);
        b.boxr(Surface::Gold, m - beside(way) * 2.10 + Vec3::Z * 0.42, Vec3::new(a.distance(e) + 0.04, 0.12, 0.07), q);
        // the trestle
        if i % 3 == 0 {
            let s = beside(way);
            let foot = |x: f32| { let q = a + s * x; (q, land.at(q.truncate()).max(-14.0) - 0.8) };
            let (l, zl) = foot(-1.9);
            let (r, zr) = foot(1.9);
            if a.z - zl.min(zr) < 1.7 { continue }
            for (c, z) in [(l, zl), (r, zr)] { b.boxa(Surface::Timber, Vec3::new(c.x - 0.25, c.y - 0.25, z), Vec3::new(c.x + 0.25, c.y + 0.25, a.z - 0.1)) }
            let low = zl.max(zr).max(-1.0);
            let mut z = a.z - 0.7;
            let mut n = 0;
            while z - 4.2 > low && n < 9 {
                b.boxr(Surface::Timber, (a - Vec3::Z * (a.z - z)) + Vec3::ZERO, Vec3::new(0.26, 3.9, 0.30), Quat::from_rotation_arc(Vec3::Y, s));
                let (p, q) = (Vec3::new(l.x, l.y, z), Vec3::new(r.x, r.y, z - 4.2));
                b.boxr(Surface::Timber, (p + q) / 2.0, Vec3::new(p.distance(q), 0.18, 0.22), Quat::from_rotation_arc(Vec3::X, (q - p).normalize()));
                z -= 4.2;
                n += 1;
            }
        }
    }
    // a step up to each end
    for (e, s) in [(line[0], -1.0f32), (line[line.len() - 1], 1.0)] {
        b.boxa(Surface::Door, Vec3::new(e.x - 1.95, e.y + if s < 0.0 { -1.3 } else { -0.1 }, e.z - 1.6), Vec3::new(e.x + 1.95, e.y + if s < 0.0 { 0.1 } else { 1.3 }, e.z - 0.27));
        b.boxa(Surface::Timber, Vec3::new(e.x - 2.0, e.y + s * 1.3 - 0.08, e.z - 1.6), Vec3::new(e.x + 2.0, e.y + s * 1.3 + 0.08, e.z - 0.26));
    }
    // the wheels
    for (s, big) in [(0.7f32, 1.15f32), (long - 0.7, 1.5)] {
        let (c, way) = along(&line, s);
        let side = beside(way);
        for x in [-2.35f32, 2.35] {
            let at = Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, side), c + side * x + Vec3::Z * 0.2);
            lathe(b.mesh(Surface::Gold), at, &[(big * 0.45, -0.18), (big * 0.78, -0.15), (big, -0.16), (big, 0.16), (big * 0.78, 0.15), (big * 0.45, 0.18), (0.001, 0.2)], 24, true);
            for t in 0..14 {
                let a = t as f32 / 14.0 * TAU;
                b.boxr(Surface::Gold, at.transform_point3(Vec3::new(a.cos(), a.sin(), 0.0) * (big + 0.12)), Vec3::new(0.34, 0.30, 0.30), Quat::from_rotation_arc(Vec3::Z, side) * Quat::from_rotation_z(a));
            }
            b.boxr(Surface::Timber, c + side * x * 1.12 - Vec3::Z * 0.5, Vec3::new(0.35, 0.35, 2.0), Quat::IDENTITY);
        }
    }
}

/// A bridge of planks and rope from one summit to the next, teal flags all the way over.
pub fn bridge(p: &mut Place, land: &Land, a: usize, c: usize) {
    let (a, c) = span(land, a, c);
    rope_bridge(p, a, c, 0.15);
}

/// The same between any two places, sagging by a share of its length.
pub fn rope_bridge(p: &mut Place, a: Vec3, c: Vec3, sag: f32) {
    let (d, long) = ((c - a).truncate().normalize(), a.truncate().distance(c.truncate()));
    let turn = Quat::from_rotation_z(d.y.atan2(d.x));
    let side = Vec3::new(-d.y, d.x, 0.0);
    let hang = |t: f32| a + (c - a) * t - Vec3::Z * long * sag * t * (1.0 - t);
    let mut b = Builder::new();
    let planks = (long / 0.55) as i32;
    for i in 0..=planks {
        let t = i as f32 / planks as f32;
        let lean = (hang((t + 0.01).min(1.0)) - hang((t - 0.01).max(0.0))).normalize();
        b.boxr(Surface::Door, hang(t) - Vec3::Z * 0.06, Vec3::new(0.52, 2.7 + 0.2 * hash(i, 1, 1820), 0.11), turn * Quat::from_rotation_y(-lean.z.asin()));
    }
    for (e, w) in [(a, -1.0f32), (c, 1.0)] {
        for s in [-1.0f32, 1.0] {
            let at = e + side * s * 2.05 + d.extend(0.0) * w * 0.8;
            b.boxr(Surface::Stone, at + Vec3::Z * 0.1, Vec3::new(1.1, 1.1, 1.6), turn);
            b.cyl(Surface::Timber, at - Vec3::Z * 0.5, 0.27, 5.0, 10, true);
            plume(&mut b, Surface::Gold, at + Vec3::Z * 4.4, Vec3::Z, side, 1.5, 0.26, 0.0);
        }
        b.boxr(Surface::Timber, e + d.extend(0.0) * w * 0.8 + Vec3::Z * 4.1, Vec3::new(0.35, 4.8, 0.35), turn);
    }
    stand(p, b);
    let mut b = Builder::new();
    for s in [-1.0f32, 1.0] {
        let line = |t: f32| hang(t) + side * s * 1.45 + Vec3::Z * (1.05 + 3.1 * (2.0 * t - 1.0).powi(8));
        rope(&mut b, &(0..=50).map(|i| line(i as f32 / 50.0)).collect::<Vec<_>>(), 0.06);
        rope(&mut b, &(0..=50).map(|i| hang(i as f32 / 50.0) + side * s * 1.35 - Vec3::Z * 0.1).collect::<Vec<_>>(), 0.05);
        let n = (long / 1.5) as i32;
        for i in 1..n {
            let t = i as f32 / n as f32;
            b.boxr(Surface::Thatch, (line(t) + hang(t) + side * s * 1.35) / 2.0, Vec3::new(0.04, 0.04, line(t).z - hang(t).z), turn);
            if i % 2 == 0 {
                let f = line(t) - Vec3::Z * 0.30;
                b.boxr(if i % 4 == 0 { Surface::Snow } else { Surface::Frame }, f, Vec3::new(0.5, 0.02, 0.46), turn * Quat::from_rotation_y(0.12 * (i as f32 * 2.1).sin()));
            }
        }
    }
    p.add(b.finish(), Mat4::IDENTITY, false);
}

/// A waterfall: the water, and the white where it lands.
pub type Fall = (hearth_render::MeshData, hearth_render::MeshData);

/// Where they are: which peak's, which way off it (from east, anticlockwise), and how wide (half of it).
const FALLS: [(usize, f32, f32); 6] = [(CROWN, -2.35, 2.8), (CROWN, -0.72, 3.2), (6, -2.5, 1.6), (7, -0.75, 1.7), (5, 0.35, 1.6), (0, 3.6, 1.4)];

/// Falling water's picture, `n` pixels square: long white streaks over blue, torn through with gaps. It repeats.
pub fn water_picture(n: usize) -> Vec<u8> {
    let round = |x: f32, y: f32, across: i32, down: i32, k: u32| {
        let (p, i) = (Vec2::new(x * across as f32, y * down as f32), Vec2::new((x * across as f32).floor(), (y * down as f32).floor()));
        let f = p - i;
        let u = f * f * (Vec2::splat(3.0) - 2.0 * f);
        let at = |a: i32, b: i32| hash((i.x as i32 + a).rem_euclid(across), (i.y as i32 + b).rem_euclid(down), k);
        let (a, b) = (at(0, 0) + (at(1, 0) - at(0, 0)) * u.x, at(0, 1) + (at(1, 1) - at(0, 1)) * u.x);
        a + (b - a) * u.y
    };
    (0..n * n).flat_map(|i| {
        let (x, y) = ((i % n) as f32 / n as f32, (i / n) as f32 / n as f32);
        let x = x + 0.012 * (y * TAU * 2.0).sin();
        let streak = 0.55 * round(x.rem_euclid(1.0), y, 34, 3, 1890) + 0.30 * round(x.rem_euclid(1.0), y, 80, 6, 1891) + 0.15 * round(x.rem_euclid(1.0), y, 9, 4, 1892);
        let white = smooth(0.40, 0.62, streak);
        let c = Vec3::new(0.42, 0.72, 0.84).lerp(Vec3::new(0.96, 0.99, 1.0), white);
        let whole = smooth(0.27, 0.33, 0.7 * streak + 0.3 * round(x.rem_euclid(1.0), y, 14, 5, 1893));
        [(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, (whole * 255.0) as u8]
    }).collect()
}

/// The way a waterfall goes: along the top, over the edge and down the cliff to the sea, just off the rock.
pub fn run(land: &Land, p: &Peak, a: f32, wide: f32) -> Vec<Vec3> {
    let (d, side) = (Vec2::from_angle(a), Vec2::from_angle(a + FRAC_PI_2));
    let mut run: Vec<Vec3> = Vec::new();
    let mut z = p.high + 0.25;
    let mut r = p.top - 8.0;
    while r < p.foot + 16.0 {
        let g = [-0.6f32, -0.3, 0.0, 0.3, 0.6].iter().map(|s| land.at(p.at + d * r + side * s * wide)).fold(f32::MIN, f32::max);
        z = (g + 0.55).min(z);
        run.push((p.at + d * r).extend(z.max(0.05)));
        if z <= 0.1 { break }
        r += 0.8;
    }
    run
}

/// Water over the edge of a peak, the way `a` (from east, anticlockwise), down the cliff to the sea.
pub fn falls(out: &mut Vec<Fall>, run: &[Vec3], p: &Peak, a: f32, wide: f32, k: usize) {
    let (d, side) = (Vec2::from_angle(a), Vec2::from_angle(a + FRAC_PI_2));
    let n = run.len();
    // (it leaves the lip with some way on it, so it hangs clear of the rock)
    let at = |i: usize, u: f32, out: f32| run[i] + (d * (0.5 + out) * smooth(p.high + 0.2, p.high - 5.0, run[i].z)).extend(0.0) + (side * u).extend(0.0) + Vec3::Z * (0.10 + 0.35 * out * smooth(p.high + 0.2, p.high - 5.0, run[i].z));
    let mut long = vec![0.0f32];
    for i in 1..n { long.push(long[i - 1] + run[i].distance(run[i - 1])) }
    // ribbons of it, one before another
    let mut m = hearth_render::MeshData::default();
    let strands = if crate::low() { 4 } else { 9 };
    for s in 0..strands {
        let h = |x: i32| hash(s, x + k as i32 * 10, 1830);
        let (mid, half) = if s < 2 { ((s as f32 - 0.5) * wide * 0.5, wide * 0.75) } else { ((h(1) * 2.0 - 1.0) * wide * 0.8, wide * (0.22 + 0.30 * h(2))) };
        let base = m.vertices.len();
        sheet(&mut m, n, 5, false, |i, j| {
            let f = j as f32 / 2.0 - 1.0;
            let spread = 1.0 + 0.55 * i as f32 / n as f32;
            at(i, (mid + f * half) * spread + 0.25 * (i as f32 * 0.35 + s as f32 * 2.0).sin(), 0.22 * s as f32 * if s < 2 { 0.4 } else { 1.0 })
        });
        for (v, x) in m.vertices[base..].iter_mut().enumerate().map(|(x, v)| (v, x)) { v.uv = [((x % 5) as f32 / 4.0) * (half / 1.7).max(0.35) + s as f32 * 0.37, long[x / 5] / 16.0 + s as f32 * 0.61] }
    }
    // where it lands
    let foot = at(n - 1, 0.0, 0.3);
    let mut pool = Builder::new();
    for i in 0..if crate::low() { 14 } else { 40 } {
        let (x, y) = (hash(i, 1, 1832) * 2.0 - 1.0, hash(i, 2, 1832));
        let c = foot.truncate().extend(0.02) + (side * x * wide * 1.9 + d * (y * wide * 1.7 - 0.9)).extend(0.0);
        let r = (0.40 + 0.75 * hash(i, 3, 1832)) * (1.25 - 0.6 * x.abs());
        lump(pool.mesh(Surface::Frame), c, Vec3::new(r, r, r * 0.55), Quat::from_rotation_z(i as f32), 8, |v| 0.86 + 0.26 * fbm(Vec2::new(v.x * 3.0 + i as f32, v.y * 3.0 + v.z * 2.0), 1833));
    }
    out.push((m, pool.finish().parts.remove(0).1));
}

/// A roof on four posts with a gilt wing standing on its ridge: how the Skyborn build. `w` by `d`, its front -y.
pub fn perch(b: &mut Builder, at: Mat4, w: f32, d: f32, walls: bool, winged: bool) {
    let (_, q, c) = at.to_scale_rotation_translation();
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    b.boxr(Surface::Stone, v(0.0, 0.0, -0.3), Vec3::new(w + 1.0, d + 1.0, 1.1), q);
    b.boxr(Surface::Door, v(0.0, 0.0, 0.27), Vec3::new(w + 0.8, d + 0.8, 0.10), q);
    for x in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] { b.boxr(Surface::Timber, v(x * w / 2.0, y * d / 2.0, 1.9), Vec3::new(0.32, 0.32, 3.8), q) } }
    if walls {
        b.boxr(Surface::Plaster, v(0.0, d / 2.0 - 0.1, 1.75), Vec3::new(w, 0.22, 3.0), q);
        for s in [-1.0f32, 1.0] {
            b.boxr(Surface::Plaster, v(s * (w / 2.0 - 0.1), 0.0, 1.75), Vec3::new(0.22, d, 3.0), q);
            b.boxr(Surface::Plaster, v(s * (w / 4.0 + 0.4), -d / 2.0 + 0.1, 1.75), Vec3::new(w / 2.0 - 0.8, 0.22, 3.0), q);
            b.boxr(Surface::LitGlass, v(s * w * 0.32, -d / 2.0 - 0.03, 1.8), Vec3::new(0.9, 0.12, 1.1), q);
            b.boxr(Surface::Timber, v(s * w * 0.32, -d / 2.0 - 0.06, 1.8), Vec3::new(0.08, 0.14, 1.2), q);
        }
        b.boxr(Surface::Door, v(0.0, -d / 2.0 + 0.08, 1.35), Vec3::new(1.5, 0.2, 2.2), q);
    }
    // the roof: swept up at the eaves like a wing, red tiles, gilt along the ridge
    let (rw, rd, z, up) = (w / 2.0 + 1.3, d / 2.0 + 1.3, 3.5, 2.3 + w * 0.14);
    for s in [-1.0f32, 1.0] {
        sheet(b.mesh(Surface::Terracotta), 8, 11, true, |i, j| {
            let (t, u) = (i as f32 / 7.0, (j as f32 / 5.0 - 1.0) * s);
            let y = s * rd * (1.0 - t);
            v(u * rw * (1.0 - 0.10 * t), y, z + up * t.powf(1.35) + 0.55 * u.abs().powi(3) * (1.0 - t))
        });
        let e: Vec<Vec3> = (0..=10).map(|j| { let u = j as f32 / 5.0 - 1.0; v(u * rw, s * rd, z + 0.55 * u.abs().powi(3)) }).collect();
        tube(b.mesh(Surface::Timber), &e, |_| 0.12, 6);
        b.boxr(Surface::Plaster, v(s * w * 0.46, 0.0, z + up * 0.38), Vec3::new(0.2, rd * 0.9, up * 0.62), q);
    }
    tube(b.mesh(Surface::Gold), &[v(-rw * 0.92, 0.0, z + up), v(rw * 0.92, 0.0, z + up)], |_| 0.17, 7);
    if winged {
        for s in [-1.0f32, 1.0] { wing(b, Surface::Frame, v(s * 0.2, 0.0, z + up), q * Vec3::X * s, q * -Vec3::Y, w * 0.55) }
        plume(b, Surface::Gold, v(0.0, 0.0, z + up), Vec3::Z, q * Vec3::X, w * 0.42, w * 0.05, 0.0);
    }
}

/// A crane with a net of cargo hanging from it. It reaches along `turn`'s +x.
pub fn crane(b: &mut Builder, c: Vec3, turn: f32) {
    let q = Quat::from_rotation_z(turn);
    let v = |x: f32, z: f32| c + q * Vec3::new(x, 0.0, z);
    b.boxr(Surface::Timber, v(0.0, 0.2), Vec3::new(1.5, 1.5, 0.4), q);
    b.cyl(Surface::Timber, c, 0.26, 5.6, 10, true);
    for (p, e) in [(v(-1.3, 5.2), v(4.4, 6.3)), (v(0.0, 3.0), v(2.4, 5.8)), (v(0.0, 3.4), v(-1.2, 5.2))] {
        b.boxr(Surface::Timber, (p + e) / 2.0, Vec3::new(p.distance(e), 0.24, 0.28), Quat::from_rotation_arc(Vec3::X, (e - p).normalize()));
    }
    rope(b, &[v(4.2, 6.2), v(4.2, 3.2)], 0.045);
    rope(b, &[v(4.2, 6.4), v(0.0, 5.7), v(-1.2, 5.3)], 0.045);
    let load = v(4.2, 2.5);
    lump(b.mesh(Surface::Thatch), load, Vec3::new(0.75, 0.75, 0.8), Quat::IDENTITY, 10, |d| 0.92 + 0.10 * (d.x * 14.0).sin() * (d.z * 14.0).sin());
    crate_box(b, load + Vec3::Z * 0.1, 0.8, turn);
    let hub = Mat4::from_rotation_translation(q * Quat::from_rotation_x(FRAC_PI_2), v(-0.2, 1.7));
    lathe(b.mesh(Surface::Gold), hub, &[(0.001, -0.5), (0.62, -0.48), (0.62, -0.34), (0.001, -0.33)], 16, true);
}

/// A dock at a peak's foot: a deck on piles, a crane, a store, cargo, and a boat or two.
fn dock(p: &mut Place, land: &Land, k: usize) {
    let (c, _, _) = shelf(k);
    let y0 = (0..60).map(|i| c.y - i as f32 * 0.5).find(|y| land.at(Vec2::new(c.x, *y)) < DECK - 0.1).unwrap_or(c.y - 12.0) + 2.0;
    let (w, deep) = if k == CROWN { (20.0f32, 14.0f32) } else { (9.0, 13.0) };
    // (Crown Peak's is to the pier's east: the west side's for the captain's own ship)
    let l = if k == CROWN { 1.9 } else { -w };
    let mut b = Builder::new();
    let mut y = y0;
    let mut i = 0;
    while y > y0 - deep {
        let j = hash(i, k as i32, 1840);
        b.boxa(Surface::Timber, Vec3::new(c.x + l - if k == CROWN { 0.0 } else { 0.15 * j }, y - 0.215, DECK - 0.13), Vec3::new(c.x + w + 0.12 * j, y + 0.215, DECK - 0.014 * j));
        y -= 0.45;
        i += 1;
    }
    for ix in 0..=(w / 3.0) as i32 {
        for s in [-1.0f32, 1.0] {
            let x = c.x + s * (w - ix as f32 * 3.0);
            if k == CROWN && x - c.x < 2.5 { continue }
            for (y, over) in [(y0 - 1.5, 0.0f32), (y0 - deep * 0.5, 0.0), (y0 - deep + 0.1, 0.8)] { b.cyl(Surface::Timber, Vec3::new(x, y, -10.0), 0.17, 10.0 + DECK - 0.1 + over, 8, true) }
        }
    }
    let at = |x: f32, y: f32| Vec3::new(c.x + x, y0 + y, DECK);
    // the store: one side open
    let hut = at(w - 3.6, -3.4);
    for (x, y) in [(-2.2f32, -1.8f32), (2.2, -1.8), (-2.2, 1.8), (2.2, 1.8)] { b.boxa(Surface::Timber, hut + Vec3::new(x - 0.12, y - 0.12, 0.0), hut + Vec3::new(x + 0.12, y + 0.12, 2.9)) }
    b.boxa(Surface::Door, hut + Vec3::new(-2.2, 1.72, 0.0), hut + Vec3::new(2.2, 1.86, 2.8));
    b.boxa(Surface::Door, hut + Vec3::new(2.12, -1.8, 0.0), hut + Vec3::new(2.26, 1.8, 2.8));
    landmarks::hip_roof(&mut b, hut, 4.8, 4.0, 2.8, 1.5, 0.5, if matches!(k, 6 | 1) { Surface::Shutter } else { Surface::Terracotta });
    for (i, (x, y, s)) in [(-1.2f32, 0.9f32, 1.1f32), (0.1, 1.0, 0.9), (-1.1, 0.8, 0.8), (1.2, 0.9, 1.0), (1.2, -0.5, 0.8)].into_iter().enumerate() {
        crate_box(&mut b, hut + Vec3::new(x, y, s / 2.0 + if i == 2 { 1.1 } else { 0.0 }), s, 0.2 + i as f32 * 0.3);
    }
    crane(&mut b, at(l + 2.4 + if k == CROWN { 9.0 } else { 0.0 }, -deep + 3.0), if k == CROWN { -1.2 } else { -2.2 });
    for (x, y) in [(l + 1.4, -2.0f32), (l + 2.3, -2.6), (l + 1.5, -3.2), (w - 1.0, -deep + 1.4)] { barrel(&mut b, at(x, y)) }
    for (i, (x, y, s)) in [(l + 5.4, -deep + 1.6, 0.9f32), (l + 6.6, -deep + 1.8, 0.7), (w - 2.4, -deep + 1.6, 0.8)].into_iter().enumerate() { crate_box(&mut b, at(x, y) + Vec3::Z * s / 2.0, s, i as f32 * 0.8) }
    // the shuttle's bell, on a post by the shelf
    let c = bell(k).extend(shelf(k).2);
    b.boxa(Surface::Timber, c + Vec3::new(-0.1, -0.1, -0.4), c + Vec3::new(0.1, 0.1, 2.6));
    b.boxa(Surface::Timber, c + Vec3::new(-0.08, -0.7, 2.4), c + Vec3::new(0.08, 0.1, 2.56));
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(c + Vec3::new(0.0, -0.55, 0.0)), &[(0.24, 1.86), (0.22, 1.95), (0.14, 2.15), (0.10, 2.32), (0.001, 2.38)], 14, true);
    stand(p, b);
    let y = y0 - deep;
    let c = shelf(k).0;
    if k == CROWN {
        // (the pier's west side is kept clear for the captain's own ship)
        p.float(Craft::Smack(2), set(Vec3::new(c.x + 14.0, y - 4.0, 0.0), 0.15), 8.5);
    } else {
        p.float(Craft::Smack(k), set(Vec3::new(c.x + 3.0, y - 3.0, 0.0), 0.1 + k as f32 * 0.7), 7.5);
        if k == 6 { for s in [-1.0f32, 1.0] { p.float(Craft::Smack(k + 3), set(Vec3::new(c.x + s * (w + 4.0), y + 4.0, 0.0), 1.5), 7.0) } }
        else { p.float(Craft::Dory(k), set(Vec3::new(c.x - w - 2.6, y + 5.0, 0.0), 1.4), 5.0) }
    }
}

/// Where the shuttle boat's bell hangs at each dock.
pub fn bell(k: usize) -> Vec2 {
    shelf(k).0 + if k == CROWN { Vec2::new(9.0, -4.0) } else { Vec2::new(5.5, -1.0) }
}

/// A hollow in the rock at the water's edge: a hood of stone over a ledge, somebody's lantern in it.
fn hollow(b: &mut Builder, k: usize) {
    let (c, a) = cave(k);
    let q = Quat::from_rotation_z(a + FRAC_PI_2);
    let c = c.extend(1.5);
    // (its mouth is to the sea, -y)
    for inside in [false, true] {
        let r = if inside { 3.3f32 } else { 4.6 };
        sheet(b.mesh(Surface::Rock), 9, 17, false, |i, j| {
            let (t, u) = (i as f32 / 8.0, if inside { 16 - j } else { j } as f32 / 16.0);
            let (w, y) = (u * PI, if inside { -2.4 + t * 5.4 } else { -3.0 + t * 7.4 });
            let shut = (1.0 - (t * 1.02).powi(4)).max(0.02).sqrt();
            let rough = 0.86 + 0.32 * fbm(Vec2::new(u * 5.0 + k as f32 * 3.0, t * 4.0 + inside as i32 as f32 * 9.0), 1850);
            c + q * Vec3::new(w.cos() * r * shut * rough, y, (w.sin() * r * 0.95 * shut * rough) - 0.3)
        });
    }
    // (the lip between the two)
    for i in 0..12 {
        let w = (i as f32 + 0.5) / 12.0 * PI;
        lump(b.mesh(Surface::Rock), c + q * Vec3::new(w.cos() * 3.9, -2.7, w.sin() * 3.7 - 0.2), Vec3::splat(1.0 + 0.4 * hash(i, k as i32, 1851)), Quat::from_rotation_z(i as f32), 8, |d| 0.82 + 0.36 * fbm(Vec2::new(d.x * 2.0 + i as f32, d.y * 2.0 + d.z * 2.0), 1852));
    }
    let v = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z);
    b.boxr(Surface::Timber, v(1.5, 0.6, 0.18), Vec3::new(0.7, 0.7, 0.36), q);
    glow(b, v(1.5, 0.6, 0.55), Vec3::new(0.17, 0.17, 0.22));
    match k {
        // the pirates' cache; blue crystal; a spring; a wrecked sailor's camp
        0 => { crate_box(b, v(0.0, 1.0, 0.42), 0.85, a); barrel(b, v(-1.1, 1.0, 0.0)); for i in 0..14 { lump(b.mesh(Surface::Gold), v(-0.5 + hash(i, 1, 1853), 0.1 + 0.4 * hash(i, 2, 1853), 0.03), Vec3::new(0.09, 0.09, 0.03), Quat::IDENTITY, 5, |_| 1.0) } }
        1 => for i in 0..9 { let h = 0.5 + 1.1 * hash(i, 3, 1853); let at = v(-1.4 + 0.33 * i as f32, 1.5 - 0.5 * hash(i, 4, 1853), -0.1); b.cone(Surface::Glass, at, 0.22 + 0.1 * hash(i, 5, 1853), h, 6) },
        2 => { lathe(b.mesh(Surface::Glass), Mat4::from_translation(v(-0.2, 1.0, 0.0)), &[(1.25, 0.06), (0.001, 0.07)], 20, false); for i in 0..13 { let w = i as f32 / 13.0 * TAU; lump(b.mesh(Surface::Stone), v(-0.2 + w.cos() * 1.35, 1.0 + w.sin() * 1.35, 0.05), Vec3::splat(0.22), Quat::IDENTITY, 6, |_| 1.0) } }
        _ => { b.boxr(Surface::Thatch, v(-0.7, 1.1, 0.10), Vec3::new(0.9, 2.0, 0.18), q); crate_box(b, v(0.6, 1.7, 0.35), 0.7, a + 0.4); b.boxr(Surface::Frame, v(0.6, 1.6, 0.72), Vec3::new(0.5, 0.36, 0.02), q * Quat::from_rotation_z(0.3)) }
    }
}

pub fn sky_peak(p: &mut Place, land: &Land) {
    let weigh = |p: &Place, what: &str| if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("{what}: {} thousand triangles, {} solid; {} bushes, {} trees", p.triangles() / 1000, p.solids() / 1000, p.bushes.len(), p.trees.len()) };
    castle(p, land);
    weigh(p, "castle");
    let mut b = Builder::new();
    for k in 0..PEAKS.len() { conveyor(&mut b, land, k) }
    stand(p, b);
    weigh(p, "conveyors");
    for (a, c) in BRIDGES { bridge(p, land, a, c) }
    weigh(p, "bridges");
    let at = |k: usize, x: f32, y: f32| PEAKS[k].at + Vec2::new(x, y);
    let face = |k: usize, x: f32, y: f32, tx: f32, ty: f32| on(land, at(k, x, y).x, at(k, x, y).y, facing(Vec2::new(x, y), Vec2::new(tx, ty)));

    // the human village: red roofs round a square, a lookout, a garden behind each
    p.add(landmarks::timber_tower(5, 9.0), on(land, at(0, 9.0, 23.0).x, at(0, 9.0, 23.0).y, 0.2), true);
    // the trading village: the Marine outpost with its blue roofs, and the market
    let mut b = Builder::new();
    let v = |k: usize, x: f32, y: f32, h: f32| at(k, x, y).extend(PEAKS[k].high + h);
    let t = v(1, -13.0, 17.0, 0.0);
    lathe(b.mesh(Surface::Stone), Mat4::from_translation(t), &[(5.2, -2.0), (5.2, 1.0), (4.6, 1.4), (4.2, 14.0), (5.2, 15.2), (5.2, 16.6), (4.7, 16.6), (4.7, 15.4), (0.01, 15.4)], 24, false);
    for i in 0..10 { let a = i as f32 / 10.0 * TAU; b.boxr(Surface::Stone, t + Vec3::new(a.cos() * 4.95, a.sin() * 4.95, 17.1), Vec3::new(0.6, 1.5, 1.2), Quat::from_rotation_z(a)); b.boxr(Surface::Timber, t + Vec3::new(a.cos() * 3.9, a.sin() * 3.9, 17.0), Vec3::new(0.25, 0.25, 3.4), Quat::IDENTITY) }
    b.cone(Surface::Shutter, t + Vec3::Z * 18.6, 5.7, 4.6, 20);
    for i in 0..4 { let a = -FRAC_PI_2 + i as f32 * 1.4; arched(&mut b, t + Vec3::new(a.cos(), a.sin(), 0.0) * 4.36 + Vec3::Z * (4.0 + i as f32 * 2.0), Vec3::new(a.cos(), a.sin(), 0.0), 0.9, 2.2) }
    b.boxa(Surface::Stone, v(1, -6.0, 13.0, -1.5), v(1, 12.0, 24.0, 6.0));
    b.boxa(Surface::PaleStone, v(1, -6.3, 12.7, 5.6), v(1, 12.3, 24.3, 6.2));
    landmarks::hip_roof(&mut b, v(1, 3.0, 18.5, 0.0), 18.0, 11.0, 6.2, 4.2, 0.8, Surface::Shutter);
    b.boxa(Surface::Door, v(1, 1.8, 12.85, 0.0), v(1, 4.2, 13.1, 2.9));
    for x in [-3.2f32, 7.4, 10.0] { arched(&mut b, v(1, x, 13.0, 1.9), -Vec3::Y, 1.1, 2.6) }
    for (x, y, h) in [(3.0f32, 11.0f32, 12.0f32), (-20.0, 6.0, 10.0)] {
        let c = v(1, x + 6.5, y, 0.0);
        b.cyl(Surface::Timber, c, 0.12, h, 8, true);
        sheet(b.mesh(Surface::Shutter), 5, 10, true, |i, j| { let (u, w) = (j as f32 / 9.0, i as f32 / 4.0); c + Vec3::new(0.1 + u * 3.2, 0.25 * (u * 6.0).sin() * u, h - 0.2 - w * 1.9 - 0.2 * u) });
    }
    for (x, y) in [(18.0f32, 6.0f32), (19.5, 7.2), (18.4, 8.0), (19.0, 6.6)] { crate_box(&mut b, v(1, x, y, 0.55), 1.1, x + y) }
    stand(p, b);
    // Forge Peak: the works, its chimneys, and heaps of what it eats and makes
    let mut b = Builder::new();
    for (x, y, h) in [(-11.0f32, 23.5f32, 15.0f32), (4.0, 24.5, 12.0), (18.0, 12.0, 10.0)] {
        lathe(b.mesh(Surface::Brick), Mat4::from_translation(v(3, x, y, 0.0)), &[(1.9, -1.0), (1.8, 0.8), (1.25, 3.0), (0.95, h - 0.9), (1.25, h - 0.6), (1.25, h), (0.8, h)], 16, true);
        b.cyl(Surface::LitGlass, v(3, x, y, h - 0.4), 0.78, 0.15, 12, true);
    }
    let f = v(3, 15.0, 5.0, 0.0);
    for (x, y) in [(-3.4f32, -2.6f32), (3.4, -2.6), (-3.4, 2.6), (3.4, 2.6)] { b.boxa(Surface::Timber, f + Vec3::new(x - 0.16, y - 0.16, -0.3), f + Vec3::new(x + 0.16, y + 0.16, 3.3)) }
    landmarks::hip_roof(&mut b, f, 7.4, 5.8, 3.2, 1.9, 0.6, Surface::Terracotta);
    b.boxa(Surface::Brick, f + Vec3::new(-1.6, 0.9, -0.2), f + Vec3::new(1.6, 2.4, 1.0));
    b.boxa(Surface::LitGlass, f + Vec3::new(-1.3, 1.05, 0.95), f + Vec3::new(1.3, 2.2, 1.08));
    b.boxa(Surface::Brick, f + Vec3::new(-1.6, 1.9, 1.0), f + Vec3::new(1.6, 2.6, 3.4));
    b.boxa(Surface::Timber, f + Vec3::new(-0.4, -0.9, 0.0), f + Vec3::new(0.4, -0.3, 0.6));
    b.boxa(Surface::Iron, f + Vec3::new(-0.62, -0.8, 0.6), f + Vec3::new(0.62, -0.4, 0.92));
    // gears for the conveyors, stood against the wall and lying about
    for (i, (x, y, r, flat)) in [(9.0f32, 12.4f32, 1.5f32, false), (-19.0, -13.0, 1.0, true), (8.0, -9.0, 1.3, true), (10.6, -7.6, 0.8, true)].into_iter().enumerate() {
        let c = v(3, x, y, if flat { 0.15 } else { r });
        let m = Mat4::from_rotation_translation(if flat { Quat::IDENTITY } else { Quat::from_rotation_x(FRAC_PI_2 - 0.12) }, c);
        lathe(b.mesh(Surface::Gold), m, &[(r * 0.28, -0.14), (r * 0.8, -0.12), (r, -0.14), (r, 0.14), (r * 0.8, 0.12), (r * 0.28, 0.14), (r * 0.28, -0.14)], 24, true);
        for t in 0..12 { let a = t as f32 / 12.0 * TAU; b.boxr(Surface::Gold, m.transform_point3(Vec3::new(a.cos(), a.sin(), 0.0) * (r + 0.1)), Vec3::new(0.3, 0.27, 0.26), m.to_scale_rotation_translation().1 * Quat::from_rotation_z(a + i as f32)) }
    }
    for i in 0..26 { let (x, y) = (-14.0 + 3.4 * hash(i, 1, 1860), -13.0 + 3.0 * hash(i, 2, 1860)); lump(b.mesh(Surface::Iron), v(3, x, y, 0.2 + 0.6 * hash(i, 3, 1860)), Vec3::splat(0.45), Quat::from_rotation_z(i as f32), 6, |d| 0.8 + 0.4 * fbm(Vec2::new(d.x * 3.0, d.y * 3.0 + d.z), 1861)) }
    for (x, y) in [(-19.0f32, 8.0f32), (-18.0, 9.0), (11.0, -4.0)] { barrel(&mut b, v(3, x, y, 0.0)) }
    // Windwatch: the Skyborn's own, under winged roofs, and the signal tower
    perch(&mut b, set(v(4, 0.0, 19.0, 0.0), 0.0), 10.0, 7.0, true, true);
    perch(&mut b, set(v(4, 20.0, -3.0, 0.0), facing(Vec2::new(20.0, -3.0), Vec2::ZERO)), 6.5, 5.5, true, true);
    perch(&mut b, set(v(4, -18.0, -10.0, 0.0), facing(Vec2::new(-18.0, -10.0), Vec2::ZERO)), 5.5, 5.0, true, false);
    perch(&mut b, set(v(4, 14.0, -18.0, 0.0), facing(Vec2::new(14.0, -18.0), Vec2::ZERO)), 5.0, 4.6, false, true);
    let s = v(4, 17.0, 14.0, 0.0);
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (a, e) = (s + Vec3::new(x * 2.3, y * 2.3, -0.5), s + Vec3::new(x * 1.4, y * 1.4, 14.0));
        b.boxr(Surface::Timber, (a + e) / 2.0, Vec3::new(a.distance(e), 0.34, 0.34), Quat::from_rotation_arc(Vec3::X, (e - a).normalize()));
    }
    for i in 0..4 {
        let h = 2.6 + i as f32 * 3.3;
        for a in 0..4 { let t = Quat::from_rotation_z(a as f32 * FRAC_PI_2); let r = 2.25 - 0.9 * h / 14.0; b.boxr(Surface::Timber, s + t * Vec3::new(0.0, -r, h), Vec3::new(r * 2.0, 0.16, 0.2), t); b.boxr(Surface::Timber, s + t * Vec3::new(0.0, -r, h - 1.6), Vec3::new(r * 2.5, 0.12, 0.14), t * Quat::from_rotation_y(0.62)) }
    }
    b.boxa(Surface::Door, s + Vec3::new(-2.2, -2.2, 14.0), s + Vec3::new(2.2, 2.2, 14.25));
    for a in 0..4 { let t = Quat::from_rotation_z(a as f32 * FRAC_PI_2); b.boxr(Surface::Timber, s + t * Vec3::new(0.0, -2.1, 15.2), Vec3::new(4.4, 0.12, 0.14), t); b.boxr(Surface::Timber, s + t * Vec3::new(-2.0, -2.0, 15.6), Vec3::new(0.2, 0.2, 3.0), t) }
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(s), &[(0.3, 14.2), (0.9, 14.9), (1.0, 15.2), (0.7, 15.2)], 16, true);
    glow(&mut b, s + Vec3::Z * 15.6, Vec3::new(0.6, 0.6, 0.75));
    landmarks::hip_roof(&mut b, s, 4.4, 4.4, 17.0, 2.2, 0.7, Surface::Terracotta);
    for x in [-1.0f32, 1.0] { wing(&mut b, Surface::Frame, s + Vec3::new(x * 0.2, 0.0, 19.0), Vec3::X * x, -Vec3::Y, 3.6) }
    for (x, y) in [(-8.0f32, 8.0f32), (8.0, 8.0), (-10.0, -20.0), (-22.0, 6.0)] {
        // tall poles, a feather over a long banner
        let c = v(4, x, y, 0.0);
        b.cyl(Surface::Timber, c - Vec3::Z * 0.3, 0.13, 7.6, 8, true);
        hanging(&mut b, c + Vec3::new(0.0, -0.12, 6.6), -Vec3::Y, 1.2, 3.6);
        plume(&mut b, Surface::Frame, c + Vec3::Z * 7.2, Vec3::Z, Vec3::X, 1.7, 0.26, 0.0);
    }
    // Garden Peak: wheat, sheep, apple trees in rows, and the mill
    p.add(landmarks::windmill(9), on(land, at(5, 19.0, 17.0).x, at(5, 19.0, 17.0).y, 0.25), true);
    let g = |x: f32, y: f32| v(5, x, y, 0.0);
    for i in 0..if crate::low() { 260 } else { 900 } {
        let q = Vec2::new(-22.0 + 18.0 * hash(i, 1, 1870), -23.0 + 13.0 * ((hash(i, 2, 1870) * 12.0).floor() + 0.3 * hash(i, 4, 1870)) / 12.0);
        if q.length() > 31.0 { continue }
        let h = 0.75 + 0.35 * hash(i, 3, 1870);
        let c = g(q.x, q.y);
        let t = Quat::from_rotation_z(hash(i, 5, 1870) * 3.0);
for a in 0..3 { let (o, l) = (Vec3::new((a as f32 * 2.1).cos(), (a as f32 * 2.1).sin(), 0.0) * 0.13, Vec3::new(hash(i, a, 1874) - 0.5, hash(i, a + 5, 1874) - 0.5, 4.5).normalize()); b.boxr(Surface::Thatch, c + o + l * h * 0.4, Vec3::new(0.035, 0.035, h * 0.8), t * Quat::from_rotation_arc(Vec3::Z, l)); lump(b.mesh(Surface::Thatch), c + o + l * h * 0.9, Vec3::new(0.055, 0.055, 0.15), t, 5, |_| 1.0) }
    }
    let pen = [(6.0f32, -23.0f32), (24.0, -19.0), (29.0, -5.0), (12.0, -6.0), (5.0, -12.0), (6.0, -23.0)];
    for w in pen.windows(2) {
        let (a, e) = (g(w[0].0, w[0].1), g(w[1].0, w[1].1));
        let n = (a.distance(e) / 2.4).ceil() as i32;
        for i in 0..n { let c = a.lerp(e, i as f32 / n as f32); b.boxa(Surface::Timber, c + Vec3::new(-0.08, -0.08, -0.3), c + Vec3::new(0.08, 0.08, 1.15)) }
        for h in [0.5f32, 0.95] { b.boxr(Surface::Timber, (a + e) / 2.0 + Vec3::Z * h, Vec3::new(a.distance(e), 0.07, 0.12), Quat::from_rotation_arc(Vec3::X, (e - a).normalize())) }
    }
    for (i, (x, y)) in [(11.0f32, -17.0f32), (16.0, -12.0), (20.0, -15.0), (22.0, -9.0), (9.5, -12.5)].into_iter().enumerate() {
        // sheep
        let (c, t) = (g(x, y), Quat::from_rotation_z(i as f32 * 1.7));
        lump(b.mesh(Surface::Plaster), c + Vec3::Z * 0.72, Vec3::new(0.62, 0.40, 0.40), t, 12, |d| 0.90 + 0.16 * fbm(Vec2::new(d.x * 7.0 + 3.0, d.y * 7.0 + d.z * 5.0), 1871));
        lump(b.mesh(Surface::Iron), c + t * Vec3::new(0.68, 0.0, 0.86), Vec3::new(0.24, 0.14, 0.17), t * Quat::from_rotation_y(0.4), 8, |_| 1.0);
        for (lx, ly) in [(-0.35f32, -0.2f32), (0.35, -0.2), (-0.35, 0.2), (0.35, 0.2)] { b.boxr(Surface::Iron, c + t * Vec3::new(lx, ly, 0.22), Vec3::new(0.10, 0.10, 0.46), t) }
    }
    for i in 0..9 {
        let q = at(5, -8.0 + (i % 3) as f32 * 7.5, 6.0 + (i / 3) as f32 * 8.0);
        if q.distance(at(5, 19.0, 17.0)) < 8.0 { continue }
        p.trees.push(Mat4::from_scale_rotation_translation(Vec3::splat(5.4 + hash(i, 1, 1872)), Quat::from_rotation_z(i as f32), land.on(q)));
        p.post(land.on(q), 0.25, 3.0);
        let c = land.on(q);
        for j in 0..7 { let a = j as f32 * 0.9 + i as f32; lump(b.mesh(Surface::Terracotta), c + Vec3::new(a.cos() * 1.3, a.sin() * 1.3, 2.6 + 0.9 * hash(j, i, 1873)), Vec3::splat(0.13), Quat::IDENTITY, 5, |_| 1.0) }
    }
    // Harbor Bluff: fishers, blue roofs, nets on racks, a boat being mended
    for (x, y, w) in [(-17.0f32, 12.0f32, 8.0f32), (2.0, 20.0, 7.0)] {
        let m = face(6, x, y, 0.0, -4.0);
        let (_, q, c) = m.to_scale_rotation_translation();
        b.boxr(Surface::Stone, c - Vec3::Z * 0.4, Vec3::new(w + 0.6, 7.0, 1.4), q);
        b.boxr(Surface::Plaster, c + Vec3::Z * 1.7, Vec3::new(w, 6.4, 3.2), q);
        landmarks::hip_roof(&mut b, c, 0.01, 0.01, 3.2, 0.01, 0.01, Surface::Shutter);
        for s in [-1.0f32, 1.0] {
            // a blue gable, end on to the square
            sheet(b.mesh(Surface::Shutter), 4, 2, true, |i, j| { let t = i as f32 / 3.0; c + q * Vec3::new(s * (w / 2.0 + 0.7) * (1.0 - t), if (j == 0) == (s > 0.0) { -4.0 } else { 4.0 }, 3.1 + 2.7 * t) });
            b.tri(Surface::Plaster, c + q * Vec3::new(-w / 2.0, s * 3.2, 3.2), c + q * Vec3::new(w / 2.0, s * 3.2, 3.2), c + q * Vec3::new(0.0, s * 3.2, 5.7), q * Vec3::Y * s);
            b.boxr(Surface::LitGlass, c + q * Vec3::new(s * w * 0.30, -3.22, 1.9), Vec3::new(1.0, 0.10, 1.1), q);
            b.boxr(Surface::Frame, c + q * Vec3::new(s * w * 0.30, -3.24, 1.9), Vec3::new(0.08, 0.14, 1.2), q);
        }
        b.boxr(Surface::Door, c + q * Vec3::new(0.0, -3.24, 1.25), Vec3::new(1.2, 0.12, 2.3), q);
    }
    let k = v(6, 17.0, 8.0, 0.0);
    lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(k), &[(3.4, -1.0), (3.4, 0.5), (3.0, 0.7)], 20, false);
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; b.boxr(Surface::Timber, k + Vec3::new(a.cos() * 2.7, a.sin() * 2.7, 2.2), Vec3::new(0.22, 0.22, 3.4), Quat::IDENTITY) }
    b.cone(Surface::Shutter, k + Vec3::Z * 3.7, 3.7, 2.8, 16);
    for (x, y, t) in [(-14.0f32, -10.0f32, 0.3f32), (-8.0, -16.0, 0.1), (13.0, -11.0, -0.4)] {
        let (c, q) = (v(6, x, y, 0.0), Quat::from_rotation_z(t));
        for s in [-1.0f32, 1.0] { b.boxr(Surface::Timber, c + q * Vec3::new(s * 2.4, 0.0, 1.1), Vec3::new(0.13, 0.13, 2.6), q) }
        b.boxr(Surface::Timber, c + Vec3::Z * 2.3, Vec3::new(5.2, 0.11, 0.11), q);
        for i in 0..11 { for s in [0.42f32, -0.42] { b.boxr(Surface::Thatch, c + q * Vec3::new(-2.1 + i as f32 * 0.42, 0.03, 1.35), Vec3::new(0.03, 0.03, 2.0), q * Quat::from_rotation_y(s)) } }
    }
    for (x, y) in [(-3.0f32, -20.0f32), (-4.0, -19.0), (20.0, -2.0), (8.0, 14.0)] { barrel(&mut b, v(6, x, y, 0.0)) }
    p.add(landmarks::boat(4, 5.5), set(v(6, 18.0, -4.0, 0.3), 2.0) * Mat4::from_rotation_x(0.35), true);
    // Lantern Bluff: the warehouse, the expedition's tents, and lanterns everywhere
    let c = v(7, 2.0, 16.0, 0.0);
    b.boxa(Surface::Stone, c + Vec3::new(-10.6, -5.6, -1.2), c + Vec3::new(10.6, 6.6, 0.4));
    b.boxa(Surface::Door, c + Vec3::new(-10.0, -5.0, 0.0), c + Vec3::new(10.0, 6.0, 5.0));
    for i in 0..6 { for y in [-5.05f32, 6.05] { b.boxa(Surface::Timber, c + Vec3::new(-10.0 + i as f32 * 4.0 - 0.18, y - 0.18, 0.0), c + Vec3::new(-10.0 + i as f32 * 4.0 + 0.18, y + 0.18, 5.2)) } }
    sheet(b.mesh(Surface::Terracotta), 15, 2, true, |i, j| { let a = i as f32 / 14.0 * PI; c + Vec3::new(if j == 0 { -10.9 } else { 10.9 }, 0.5 - a.cos() * 6.4, 5.0 + a.sin() * 4.4) });
    for x in [-9.95f32, 9.95] { for i in 0..14 { let (a, e) = (i as f32 / 14.0 * PI, (i + 1) as f32 / 14.0 * PI); let w = |a: f32| c + Vec3::new(x, 0.5 - a.cos() * 5.6, 5.0 + a.sin() * 3.9); b.tri(Surface::Door, c + Vec3::new(x, 0.5, 5.0), w(a), w(e), Vec3::X * x.signum()) } }
    b.boxa(Surface::Timber, c + Vec3::new(-2.6, -5.25, 0.0), c + Vec3::new(2.6, -5.0, 4.2));
    b.boxa(Surface::Iron, c + Vec3::new(-2.4, -5.30, 0.2), c + Vec3::new(2.4, -5.1, 0.4));
    // (an anchor over its doors)
    let k = c + Vec3::new(0.0, -5.4, 6.4);
    b.boxa(Surface::Iron, k + Vec3::new(-0.10, -0.1, -1.0), k + Vec3::new(0.10, 0.1, 1.0));
    b.boxa(Surface::Iron, k + Vec3::new(-0.55, -0.09, 0.55), k + Vec3::new(0.55, 0.09, 0.72));
    tube(b.mesh(Surface::Iron), &(0..=10).map(|i| { let a = PI + i as f32 / 10.0 * PI; k + Vec3::new(a.cos() * 0.85, 0.0, -0.15 + a.sin() * 0.85) }).collect::<Vec<_>>(), |t| 0.13 - 0.10 * (2.0 * t - 1.0).abs().powi(6), 7);
    for (x, y, t) in [(-23.0f32, 4.0f32, 0.5f32), (-20.0, -11.0, 1.0)] {
        let (c, q) = (v(7, x, y, 0.0), Quat::from_rotation_z(t));
        for s in [-1.0f32, 1.0] { sheet(b.mesh(Surface::Frame), 6, 2, true, |i, j| { let u = i as f32 / 5.0; c + q * Vec3::new(s * 2.4 * (1.0 - u), if (j == 0) == (s > 0.0) { -2.4 } else { 2.4 }, 2.7 * u - 0.25 * (u * PI).sin()) }) }
        for y in [-2.4f32, 2.4] { b.boxr(Surface::Timber, c + q * Vec3::new(0.0, y, 1.4), Vec3::new(0.12, 0.12, 2.9), q) }
        b.boxr(Surface::Thatch, c + q * Vec3::new(0.6, 0.2, 0.1), Vec3::new(0.9, 2.0, 0.2), q);
    }
    crane(&mut b, v(7, 24.0, 5.0, 0.0), 0.2);
    for (i, (x, y, s)) in [(17.0f32, -6.0f32, 1.2f32), (18.4, -6.2, 1.0), (17.4, -7.6, 1.1), (17.6, -6.6, 0.9), (20.5, -2.0, 1.2), (-9.0, 6.0, 1.0)].into_iter().enumerate() { crate_box(&mut b, v(7, x, y, s / 2.0 + if i == 3 { 1.15 } else { 0.0 }), s, i as f32 * 0.5) }
    for i in 0..12 {
        let q = Vec2::from_angle(-1.2 + i as f32 / 12.0 * TAU) * 31.0;
        if (q.x.abs() < 6.0 && q.y < 0.0) || q.y > 6.0 && q.x.abs() < 16.0 { continue }
        let c = v(7, q.x, q.y, 0.0);
        b.cyl(Surface::Timber, c - Vec3::Z * 0.3, 0.09, 3.2, 8, true);
        let i = -q.normalize() * 0.5;
        b.boxr(Surface::Timber, c + Vec3::new(i.x / 2.0, i.y / 2.0, 2.8), Vec3::new(0.7, 0.08, 0.08), Quat::from_rotation_z(i.y.atan2(i.x)));
        glow(&mut b, c + Vec3::new(i.x, i.y, 2.4), Vec3::new(0.22, 0.22, 0.28));
        b.cone(Surface::Iron, c + Vec3::new(i.x, i.y, 2.62), 0.24, 0.2, 8);
    }
    // the caves under it all
    for k in 0..CAVES.len() { hollow(&mut b, k) }
    stand(p, b);
    p.seen();
    weigh(p, "villages");
    crate::towns::detail(p, land);
    weigh(p, "detail");
    for k in 0..PEAKS.len() { dock(p, land, k) }
    for (k, a, w) in FALLS { let run = run(land, &PEAKS[k], a, w); falls(&mut p.falls, &run, &PEAKS[k], a, w, k) }
    weigh(p, "docks and water");
    rocks(p, land, Surface::Rock, 1500, 1.7);
    weigh(p, "rocks");
    greenery(p, land);
    weigh(p, "green");
}

/// Palms and bushes round the tops, and on every ledge down the cliffs that'll hold one.
fn greenery(p: &mut Place, land: &Land) {
    for (k, q) in PEAKS.iter().enumerate() {
        let clear = |a: f32, r: f32, room: f32| {
            let at = Vec2::from_angle(a) * r;
            // (not across a bridge's end, under the conveyor or in a waterfall)
            let ends = BRIDGES.iter().filter(|(x, y)| *x == k || *y == k).all(|(x, y)| { let to = PEAKS[if *x == k { *y } else { *x }].at - q.at; (to.normalize() * q.top).distance(at.normalize() * q.top) > room });
            let water = FALLS.iter().filter(|f| f.0 == k).all(|f| (Vec2::from_angle(f.1) * r).distance(at) > room);
            ends && water && !(at.x.abs() < room && at.y < 0.0)
        };
        let n = (q.top * 1.3) as i32;
        for i in 0..n {
            let a = (i as f32 + hash(i, k as i32, 1880)) / n as f32 * TAU;
            let r = q.top - 6.5 + 4.5 * hash(i, k as i32 + 9, 1880);
            let at = q.at + Vec2::from_angle(a) * r;
            if !clear(a, r, 5.5) || land.at(at) < q.high - 1.5 { continue }
            let (h, turn) = (hash(i, k as i32 + 20, 1880), Quat::from_rotation_z(a * 7.0));
            if h < 0.22 && k != CROWN {
                p.palms[i as usize % 3].push(Mat4::from_scale_rotation_translation(Vec3::splat(6.0 + 4.0 * hash(i, 4, 1881)), turn, land.on(at) - Vec3::Z * 0.2));
                p.post(land.on(at) - Vec3::Z * 0.3, 0.24, 3.5);
            } else {
                p.bushes.push(Mat4::from_scale_rotation_translation(Vec3::splat(1.0 + 1.3 * hash(i, 5, 1881)), turn, land.on(at) - Vec3::Z * 0.2));
            }
        }
        // the cliffs: clumps where it's a little less steep
        for i in 0..(q.high * q.foot / 9.0) as i32 {
            let a = hash(i, k as i32, 1882) * TAU;
            let r = q.top + 2.0 + (q.foot - q.top - 3.0) * hash(i, k as i32 + 9, 1882);
            let at = q.at + Vec2::from_angle(a) * r;
            let s = land.slope(at).length();
            if s > 2.3 || land.at(at) < 4.0 || !clear(a, r, 6.0) || k == CROWN && at.x.abs() < 38.0 && at.y < 0.0 || at.x - q.at.x > -26.0 && at.x - q.at.x < 26.0 && at.y < q.at.y || fbm(at / 13.0, 1883) < 0.5 { continue }
            let big = 1.6 + 2.0 * hash(i, 3, 1883);
            let turn = Quat::from_rotation_z(a * 5.0);
            if hash(i, 4, 1883) < 0.16 { p.trees.push(Mat4::from_scale_rotation_translation(Vec3::splat(5.0 + 3.5 * hash(i, 6, 1883)), turn, land.on(at) - Vec3::Z * 0.8)) }
            else { for j in 0..3 { let o = Vec2::from_angle(j as f32 * 2.1) * big * 0.5; p.bushes.push(Mat4::from_scale_rotation_translation(Vec3::splat(big * (0.7 + 0.2 * j as f32)), turn, land.on(at + o) - Vec3::Z * 0.4)) } }
        }
    }
}

// ---- The conveyors, running ----

/// How fast they go (metres a second): the cargo, and somebody riding.
pub const RUNS: f32 = 3.2;
pub const RIDES: f32 = 8.0;

/// Crates going up one side and down the other.
pub struct Cargo(Vec<(Entity, usize, f32, bool)>, Vec<(Entity, usize, f32, f32)>);

pub fn dress(w: &mut World, r: &mut hearth_render::Renderer) -> Result<(), String> {
    let mut b = Builder::new();
    crate_box(&mut b, Vec3::Z * 0.45, 0.9, 0.0);
    let made = b.finish();
    let mut parts = Vec::new();
    for (s, m) in &made.parts {
        let color = if *s == Surface::Door { [0.34, 0.20, 0.10, 1.0] } else { [0.50, 0.33, 0.18, 1.0] };
        parts.push(hearth_game::Model { mesh: r.add_mesh(m)?, material: hearth_render::Material { color, roughness: 0.9, ..Default::default() } });
    }
    let mut all = Vec::new();
    let each = if crate::low() { 3 } else { 7 };
    for k in 0..PEAKS.len() + LIFTS.len() {
        for i in 0..each * 2 {
            for m in &parts {
                let e = w.spawn_named("Cargo", Transform::default());
                w.insert(e, m.clone());
                w.insert(e, hearth_game::Hidden);
                all.push((e, k, (i as f32 / each as f32 / 1.0).fract() + 0.05 * (i / each) as f32, i < each));
            }
        }
    }
    // white water, to race down the falls
    let mut b = Builder::new();
    crate::far::lump(b.mesh(Surface::Frame), Vec3::ZERO, Vec3::new(1.5, 0.42, 0.20), Quat::IDENTITY, 7, |d| 0.8 + 0.4 * fbm(Vec2::new(d.x * 2.0, d.y * 3.0 + d.z), 1834));
    let foam = hearth_game::Model { mesh: r.add_mesh(&b.finish().parts[0].1)?, material: hearth_render::Material { color: [0.90, 0.96, 1.0, 1.0], roughness: 0.6, no_shadow: true, ..Default::default() } };
    let mut white = Vec::new();
    for k in 0..FALLS.len() {
        for i in 0..if crate::low() { 6 } else { 18 } {
            let e = w.spawn_named("White water", Transform::default());
            w.insert(e, foam.clone());
            w.insert(e, hearth_game::Hidden);
            white.push((e, k, hash(i, k as i32, 1835), hash(i, k as i32 + 9, 1835) * 2.0 - 1.0));
        }
    }
    w.insert_resource(Cargo(all, white));
    Ok(())
}

pub fn system(w: &mut World) {
    let Some(c) = w.remove_resource::<Cargo>() else { return };
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    let isle = w.resource::<crate::play::Play>().map_or(0, |p| p.isle);
    let near = isle == SKY;
    let lines = w.resource::<crate::play::Play>().map(|p| p.belts.clone()).unwrap_or_default();
    let long: Vec<f32> = lines.iter().map(|l| length(l)).collect();
    for &(e, k, from, up) in &c.0 {
        let near = isle == belt_of(k).0;
        if w.has::<hearth_game::Hidden>(e) == near {
            if near { w.remove::<hearth_game::Hidden>(e); } else { w.insert(e, hearth_game::Hidden) }
        }
        let (true, Some(line)) = (near, lines.get(k)) else { continue };
        let s = (from + t * RUNS / long[k]).fract();
        let (at, way) = along(line, (if up { s } else { 1.0 - s }) * long[k]);
        let side = beside(way);
        if let Some(m) = w.get_mut::<Transform>(e) {
            m.translation = at + side * if up { LANE } else { -LANE } - Vec3::Z * 0.03;
            m.rotation = Quat::from_mat3(&glam::Mat3::from_cols(way, -side, way.cross(-side)));
        }
    }
    let runs = w.resource::<crate::play::Play>().map(|p| p.runs.clone()).unwrap_or_default();
    for &(e, k, from, across) in &c.1 {
        if w.has::<hearth_game::Hidden>(e) == near {
            if near { w.remove::<hearth_game::Hidden>(e); } else { w.insert(e, hearth_game::Hidden) }
        }
        let (true, Some(line)) = (near, runs.get(k)) else { continue };
        let whole = length(line);
        // (faster the further it's fallen)
        let s = (from + t * 13.0 / whole).fract();
        let (at, way) = along(line, (0.25 * s + 0.75 * s * s) * whole);
        let side = beside(way);
        if let Some(m) = w.get_mut::<Transform>(e) {
            m.translation = at + side * across * FALLS[k].2 * (0.75 + 0.45 * s) + way.cross(-side) * 0.75;
            m.rotation = Quat::from_mat3(&glam::Mat3::from_cols(way, -side, way.cross(-side)));
            m.scale = Vec3::splat(0.55 + 0.75 * s) * (0.5 + FALLS[k].2 * 0.25);
        }
    }
    w.insert_resource(c);
}

/// Which way the falls run in the world.
pub fn runs(lands: &[Land]) -> Vec<Vec<Vec3>> {
    let mid = ISLES[SKY].at().extend(0.0);
    FALLS.iter().map(|&(k, a, w)| run(&lands[SKY], &PEAKS[k], a, w).into_iter().map(|q| q + mid).collect()).collect()
}

/// Where the conveyors run in the world.
pub fn belts(lands: &[Land]) -> Vec<Vec<Vec3>> {
    (0..PEAKS.len() + LIFTS.len()).map(|k| { let n = belt_of(k).0; let mid = ISLES[n].at().extend(0.0); belt(&lands[n], k).into_iter().map(|q| q + mid).collect() }).collect()
}
