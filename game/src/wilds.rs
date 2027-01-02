//! The land behind each isle's first town (Jacob, Dec 30, 2026: "make the islands bigger, because the world is lifesize"): roads up into the
//! hills, hamlets, watchtowers and ruins, woods and meadows. Its shape is `Isle::behind` and `Isle::relief`; where the roads and the hamlets
//! are is in `wilds_sites.rs`, worked out by the `wild_sites` test (run it again if an isle's shape changes).

use crate::isles::{Isle, Kind as K};
use crate::land::{fbm, hash, smooth, Land};
use crate::place::Place;
use crate::settle::{barrel, crate_box, facing, set};
use crate::sky::{lathe, lump, plume, stand, tube};
use crate::towns::{bed, cart, flags, house, lamp, put, seat, stall, well, Style};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::landmarks;
use hearth_game::town::{Builder, Surface};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub struct Wild {
    pub isle: usize,
    /// Each a line of places with how high it is there.
    pub roads: &'static [&'static [Vec3]],
    pub hamlets: &'static [Vec3],
    /// A watchtower, and what's left of something older.
    pub tower: Vec3,
    pub ruin: Vec3,
}

include!("wilds_sites.rs");

/// How far out from its middle a hamlet's ground is level.
pub const GREEN: f32 = 25.0;
/// (While the sites are being worked out, there aren't any.)
pub static NONE: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Only what shows from afar is wanted: no trees, nothing small.
    pub static FAR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn of(i: &Isle) -> Option<&'static Wild> {
    if i.wild().is_none() || NONE.load(Relaxed) { return None }
    WILDS.iter().find(|w| crate::isles::ISLES[w.isle].kind == i.kind)
}

/// The nearest of its roads: how far off, and how high it is there (all of them near by, the nearest much the most).
fn way(w: &Wild, p: Vec2, reach: f32) -> (f32, f32) {
    let (mut near, mut z, mut sum) = (f32::MAX, 0.0, 0.0);
    for line in w.roads {
        for s in line.windows(2) {
            let (a, b) = (s[0].truncate(), s[1].truncate());
            if (p - a).abs().max_element() > reach + 46.0 { continue }
            let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
            let d = p.distance(a + (b - a) * t);
            near = near.min(d);
            let k = 1.0 / (0.6 + d).powi(4);
            z += (s[0].z + (s[1].z - s[0].z) * t) * k;
            sum += k;
        }
    }
    (near, if sum > 0.0 { z / sum } else { 0.0 })
}

/// The ground as they've made it.
pub fn level(i: &Isle, p: Vec2, mut h: f32) -> f32 {
    let Some(w) = of(i) else { return h };
    let (off, z) = way(w, p, 26.0);
    // (where an older road's nearer, that one's as it was)
    let older = if off < 24.0 { smooth(-4.0, 5.0, i.way(p).0 - off) } else { 1.0 };
    h += (z - h) * (1.0 - smooth(4.0, 24.0, off)) * older;
    for (c, r) in spots(w) { let d = p.distance(c.truncate()); if d < r + 40.0 { h = c.z + (h - c.z) * smooth(r, r + 34.0, d) } }
    h
}

fn spots(w: &Wild) -> impl Iterator<Item = (Vec3, f32)> + '_ {
    w.hamlets.iter().map(|c| (*c, GREEN)).chain([(w.tower, 6.0), (w.ruin, 12.0)]).filter(|c| c.0.z > 0.0)
}

pub fn trodden(i: &Isle, p: Vec2) -> f32 {
    of(i).map_or(f32::MAX, |w| way(w, p, 30.0).0)
}

pub fn clear(i: &Isle, p: Vec2) -> f32 {
    of(i).map_or(f32::MAX, |w| spots(w).map(|(c, r)| p.distance(c.truncate()) - r).fold(f32::MAX, f32::min))
}

/// How they build there.
fn style(k: K, n: usize) -> Style {
    let (wall, roof, framed) = match k {
        K::Driftwood | K::Gullrest | K::Halcyon | K::Greenmantle => (Surface::Plaster, Surface::Terracotta, false),
        K::Brine | K::Ribs | K::Glass | K::Hollow => (Surface::Plaster, Surface::Thatch, false),
        K::Cinder | K::Thunder | K::Magpie | K::Sawtooth => (Surface::Stone, Surface::Slate, false),
        K::Downs | K::Thistle | K::Honey | K::Caps | K::Tangle => (Surface::Plaster, Surface::Thatch, true),
        K::Copper | K::Autumn | K::Cutlass => (Surface::Brick, Surface::Terracotta, true),
        _ => (Surface::Plaster, Surface::Slate, true),
    };
    Style { wall: if n % 3 == 2 { Surface::Stone } else { wall }, roof, framed }
}

/// Everything there is of it.
pub fn build(p: &mut Place, land: &Land) {
    let Some(w) = of(land.isle) else { return };
    let kind = land.isle.kind;
    let far = FAR.with(|f| f.get());
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let dry = crate::west::ours(kind);
    for (n, c) in w.hamlets.iter().enumerate() { if dry { crate::west::hamlet(p, &mut b, &mut small, land, *c, n + w.isle, far) } else { hamlet(&mut b, &mut small, land, *c, kind, n + w.isle, far) } }
    if w.tower.z > 0.0 { put(&mut b, whole(landmarks::timber_tower(w.isle as u64 + 3, 15.0)), set(w.tower, w.isle as f32)) }
    if w.ruin.z > 0.0 { if dry { crate::west::ruin(p, w.ruin, kind, w.isle) } else { ruin(&mut b, &mut small, w.ruin, w.isle as i32) } }
    // the roads: posts at the turns, a cart or a milestone now and then
    if !far {
        for (j, line) in w.roads.iter().enumerate() { for (i, q) in line.iter().enumerate().skip(1) {
            if i % 4 != 2 || land.isle.core(q.truncate()) > -30.0 { continue }
            let d = (line[i].truncate() - line[i - 1].truncate()).normalize_or(Vec2::Y);
            let at = land.on(q.truncate() + Vec2::new(d.y, -d.x) * 3.6);
            match (i + j) % 3 {
                0 => { b.boxr(Surface::Timber, at + Vec3::Z * 1.2, Vec3::new(0.16, 0.16, 2.8), Quat::IDENTITY); for s in [0.0f32, 1.0] { b.boxr(Surface::Door, at + Vec3::Z * (2.1 - 0.36 * s) + d.extend(0.0) * (0.5 - s), Vec3::new(1.2, 0.07, 0.28), Quat::from_rotation_z(d.to_angle() + 0.3 * s)) } }
                1 => { b.boxr(Surface::Stone, at + Vec3::Z * 0.35, Vec3::new(0.5, 0.3, 1.0), Quat::from_rotation_z(d.to_angle() + 0.1)); }
                _ => lamp(&mut b, at, 2.8),
            }
        } }
    }
    p.seen_too(&b);
    stand(p, b);
    p.add(small.finish(), Mat4::IDENTITY, false);
    if far { return }
    if crate::north::mine(kind) { crate::north::woods(p, land, true); return crate::north::scatter(p, land, true) }
    if dry { crate::west::shade(p, land); return crate::west::wilderness(p, land, true, &[]) }
    grow(p, land);
    crags(p, land);
}

fn whole(b: hearth_game::town::Building) -> Builder {
    let mut o = Builder::new();
    o.parts = b.parts;
    o
}

fn hamlet(b: &mut Builder, small: &mut Builder, land: &Land, c: Vec3, kind: K, n: usize, far: bool) {
    let mid = c.truncate();
    let on = |x: f32, y: f32| land.on(mid + Vec2::new(x, y));
    let turn = hash(n as i32, 1, 3100) * TAU;
    // houses round a green, one gap where the road comes in and nobody's quite in line
    let many = 5 + (hash(n as i32, 2, 3100) * 2.9) as i32;
    for i in 0..many {
        let a = turn + (i as f32 + 0.25 * hash(i, n as i32, 3101)) / many as f32 * TAU;
        let q = Vec2::from_angle(a) * (17.0 + 2.6 * hash(i, n as i32, 3102));
        if land.road(mid + q).0 < 6.0 { continue }
        house(b, set(on(q.x, q.y), facing(q, Vec2::ZERO)), 6.0 + 2.2 * hash(i, n as i32, 3103), 5.6 + 1.0 * hash(i, n as i32, 3104), (n as i32 * 40 + i) as u32, style(kind, i as usize));
    }
    match n % 4 {
        // a mill; a shrine; a sawyers' yard; a market
        0 => put(b, whole(landmarks::windmill(n as u64 + 5)), Mat4::from_translation(on(3.0, 4.0))),
        1 => put(b, whole(landmarks::standing_stones(n as u64, 6.0)), Mat4::from_translation(on(0.0, 1.0))),
        2 => {
            for (x, y, t) in [(-5.0f32, 3.0f32, 0.3f32), (4.5, 5.0, 1.2), (5.0, -4.0, -0.4)] {
                let q = Quat::from_rotation_z(t);
                for (k, (u, z)) in [(-0.7f32, 0.36f32), (0.0, 0.36), (0.7, 0.36), (-0.35, 0.96), (0.35, 0.96), (0.0, 1.56)].into_iter().enumerate() { let o = on(x, y) + Vec3::Z * z; tube(b.mesh(Surface::Timber), &[o + q * Vec3::new(-2.6 + 0.2 * (k % 2) as f32, u, 0.0), o + q * Vec3::new(2.6, u, 0.0)], |_| 0.34, 8) }
            }
            for s in [-1.0f32, 1.0] { for e in [-1.0f32, 1.0] { b.boxr(Surface::Timber, on(s * 1.4, e * 0.4) + Vec3::Z * 0.6, Vec3::new(0.12, 0.12, 1.7), Quat::from_rotation_x(e * 0.45)) } }
            tube(b.mesh(Surface::Timber), &[on(-2.4, 0.0) + Vec3::Z * 1.35, on(2.4, 0.0) + Vec3::Z * 1.35], |_| 0.26, 8);
        }
        _ => for i in 0..3 { let a = i as f32 * 2.09 + 0.4; let q = Vec2::from_angle(a) * 6.0; stall(b, set(on(q.x, q.y), facing(q, Vec2::ZERO)), i + n, [Surface::Awning, Surface::Terracotta, Surface::Shutter][i]) },
    }
    if far { return }
    if n % 4 != 1 { well(b, on(-6.5, -5.0), style(kind, 0).roof) }
    flags(small, land, mid, if n % 4 == 0 { 0.1 } else { 5.0 }, n as i32);
    for (x, y) in [(8.5f32, 7.5f32), (-9.0, 6.5), (7.5, -8.5)] { lamp(b, on(x, y), 2.8) }
    cart(b, on(10.5, 0.5), 0.8 + n as f32, n);
    seat(small, on(-3.5, 9.0), turn);
    bed(small, on(-11.0, 1.0), on(-10.0, 4.5), 1.2, n as i32);
    for (x, y) in [(9.6f32, -3.4f32), (10.3, -2.8), (-8.4, -8.6)] { barrel(b, on(x, y)) }
    crate_box(b, on(9.4, -5.0) + Vec3::Z * 0.42, 0.85, 0.4);
    // a field or two beyond the houses
    for f in 0..2 {
        let a = turn + 1.1 + f as f32 * 2.6;
        let q = mid + Vec2::from_angle(a) * 41.0;
        if land.at(q) < 2.6 || land.slope(q).length() > 0.24 || land.road(q).0 < 14.0 || land.inland(q) < 12.0 { continue }
        let (x, y) = (Vec2::from_angle(a), Vec2::from_angle(a + FRAC_PI_2));
        let at = |u: f32, v: f32| land.on(q + x * u + y * v);
        for e in 0..4 { let k = [(-9.0f32, -8.0f32), (9.0, -8.0), (9.0, 8.0), (-9.0, 8.0)]; let (s, t) = (k[e], k[(e + 1) % 4]); for j in 0..7 { let g = |j: i32| at(s.0 + (t.0 - s.0) * j as f32 / 7.0, s.1 + (t.1 - s.1) * j as f32 / 7.0); b.boxr(Surface::Timber, g(j) + Vec3::Z * 0.45, Vec3::new(0.14, 0.14, 1.3), Quat::IDENTITY); if e == 3 && j == 3 { continue } let (l, r) = (g(j), g(j + 1)); for z in [0.42f32, 0.86] { small.boxr(Surface::Timber, (l + r) / 2.0 + Vec3::Z * z, Vec3::new(l.distance(r) + 0.1, 0.05, 0.1), Quat::from_rotation_arc(Vec3::X, (r - l).normalize())) } } }
        for r in 0..8 { for u in 0..if crate::low() { 11 } else { 20 } { let g = at(-7.8 + 15.6 * u as f32 / if crate::low() { 10.0 } else { 19.0 }, -6.6 + r as f32 * 1.9); for l in 0..3 { let e = l as f32 * 2.1 + u as f32; plume(small, if f == 0 { Surface::Leaf } else { Surface::Thatch }, g - Vec3::Z * 0.05, Vec3::new(e.cos() * 0.35, e.sin() * 0.35, 1.0).normalize(), Vec3::new(-e.sin(), e.cos(), 0.0), 0.7 + 0.3 * hash(u, r, 3105), 0.09, 0.1) } } }
        lathe(b.mesh(Surface::Thatch), Mat4::from_translation(at(11.5, 5.0)), &[(1.5, -0.3), (1.6, 0.5), (1.2, 1.5), (0.5, 2.3), (0.001, 2.6)], 12, false);
    }
}

/// Something that was here before: a ring of pillars, half of them down, steps, a great head on its side.
fn ruin(b: &mut Builder, small: &mut Builder, c: Vec3, k: i32) {
    for r in 0..3 { b.cyl(Surface::Stone, c - Vec3::Z * (0.9 + 0.35 * r as f32 - 0.7), 9.0 + r as f32 * 0.9, 0.36, if crate::low() { 16 } else { 28 }, true) }
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.2;
        let q = c + Vec3::new(a.cos() * 7.2, a.sin() * 7.2, 0.2);
        let h = [5.6f32, 5.6, 2.2, 5.6, 1.1, 3.8, 5.6, 1.6][(i + k) as usize % 8];
        lathe(b.mesh(Surface::PaleStone), Mat4::from_translation(q), &[(0.95, -0.3), (0.95, 0.25), (0.66, 0.4), (0.60, h), (0.42, h + 0.05), (0.001, h + 0.1)], if crate::low() { 10 } else { 18 }, false);
        if h > 5.0 { b.boxr(Surface::PaleStone, q + Vec3::Z * (h + 0.25), Vec3::new(1.6, 1.6, 0.4), Quat::from_rotation_z(a)) }
        else { let d = Vec3::new((a + 1.2).cos(), (a + 1.2).sin(), 0.0); tube(b.mesh(Surface::PaleStone), &[q + d * 1.4 + Vec3::Z * 0.55, q + d * (5.4 - h) + Vec3::Z * 0.45], |_| 0.58, 9) }
    }
    // (two still with their lintel on)
    let f = |i: i32| { let a = i as f32 / 8.0 * TAU + 0.2; c + Vec3::new(a.cos() * 7.2, a.sin() * 7.2, 6.45) };
    if let Some(i) = (0..8).find(|i| [5.6f32, 5.6, 2.2, 5.6, 1.1, 3.8, 5.6, 1.6][(i + k) as usize % 8] > 5.0 && [5.6f32, 5.6, 2.2, 5.6, 1.1, 3.8, 5.6, 1.6][(i + 1 + k) as usize % 8] > 5.0) { let (l, r) = (f(i), f(i + 1)); b.boxr(Surface::PaleStone, (l + r) / 2.0, Vec3::new(l.distance(r) + 1.6, 1.3, 0.9), Quat::from_rotation_z((r - l).y.atan2((r - l).x))) }
    let q = Quat::from_rotation_z(k as f32) * Quat::from_rotation_y(1.25);
    let h = c + Vec3::new(0.0, 0.6, 1.1);
    lump(b.mesh(Surface::Stone), h, Vec3::new(1.25, 1.35, 1.75), q, if crate::low() { 11 } else { 19 }, |d| { let e = |x: f32, z: f32, w: f32| (-(d - Vec3::new(x, -0.9, z).normalize()).length_squared() / (w * w)).exp(); 1.0 - 0.18 * (e(0.32, 0.18, 0.20) + e(-0.32, 0.18, 0.20)) + 0.20 * e(0.0, -0.05, 0.16) - 0.08 * e(0.0, -0.38, 0.22) });
    for i in 0..14 { let a = i as f32 * 2.4; lump(small.mesh(Surface::Leaf), c + Vec3::new(a.cos() * 8.6, a.sin() * 8.6, 0.15), Vec3::splat(0.5 + 0.3 * hash(i, k, 3106)), Quat::from_rotation_z(a), 5, |_| 1.0) }
}

/// Woods, thick in some places and open in others; pines high up; palms round the shore and in the dry isles.
fn grow(p: &mut Place, land: &Land) {
    let i = land.isle;
    let (k, span, mid) = (i.kind, i.span(), i.mid());
    let (most, tries) = if crate::low() { (3200, 30_000) } else { (6500, 60_000) };
    // (how wooded, and how much of that's palms)
    let (woods, palms): (f32, f32) = match k {
        K::Ribs | K::Glass | K::Brine => (0.10, 0.9),
        K::Cinder | K::Thunder | K::Sawtooth => (0.34, 0.05),
        K::Downs | K::Thistle | K::Statue => (0.36, 0.06),
        K::Driftwood | K::Gullrest | K::Hollow | K::Cutlass => (0.66, 0.42),
        K::Greenmantle | K::Tangle | K::Nests | K::Cane => (1.0, 0.12),
        K::Autumn => (0.0, 0.0),
        _ => (0.66, 0.12),
    };
    if k == K::Autumn { return crate::outer::maples(p, land) }
    if k == K::Caps { crate::more::caps(p, land) }
    let mut n = 0;
    for t in 0..tries {
        if n >= most { break }
        let h = |s: i32| hash(t, s, 3110);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * span + mid;
        if i.core(q) > -14.0 { continue }
        let wood = smooth(0.40, 0.62, fbm(q / 95.0, 3111));
        let kind = h(3);
        if h(4) > (0.05 + 0.95 * wood) * woods.max(0.12) { continue }
        let d = land.inland(q);
        if d < 7.0 { continue }
        let at = land.on(q);
        if at.z < if k == K::Tangle { 0.5 } else { 1.8 } || land.slope(q).length() > 0.95 || land.road(q).0 < 5.0 || land.plot(q) < 2.0 { continue }
        let turn = Quat::from_rotation_z(h(5) * TAU);
        n += 1;
        if kind < palms * if d < 60.0 { 1.0 } else if woods < 0.2 { 1.0 } else { 0.25 } || d < 26.0 {
            if d > 90.0 && palms < 0.2 { continue }
            p.palms[t as usize % 3].push(Mat4::from_scale_rotation_translation(Vec3::splat(6.5 + 5.0 * h(6)), turn, at - Vec3::Z * 0.2));
            p.stem(at - Vec3::Z * 0.3, 0.2, 3.5);
        } else if at.z > 44.0 + 18.0 * h(7) || matches!(k, K::Cinder | K::Thunder) {
            p.pines.push(Mat4::from_scale_rotation_translation(Vec3::splat(8.0 + 7.0 * h(6)), turn, at - Vec3::Z * 0.4));
            p.stem(at - Vec3::Z * 0.4, 0.34, 4.0);
        } else if h(8) < 0.78 {
            let tall = 9.0 + 10.0 * h(6) * (0.5 + 0.5 * wood);
            p.trees.push(Mat4::from_scale_rotation_translation(Vec3::new(tall * 1.05, tall * 1.05, tall), turn, at - Vec3::Z * 0.4));
            p.stem(at - Vec3::Z * 0.4, 0.36, 4.0);
        } else {
            p.bushes.push(Mat4::from_scale_rotation_translation(Vec3::splat(0.8 + h(6)), turn, at - Vec3::Z * 0.12));
        }
    }
}

/// Boulders at the feet of the mountains and about the meadows.
fn crags(p: &mut Place, land: &Land) {
    let i = land.isle;
    let mut b = Builder::new();
    let mut seed = 991u64 + i.kind as u64;
    let mut n = 0;
    for t in 0..9000 {
        if n >= if crate::low() { 170 } else { 340 } { break }
        let h = |s: i32| hash(t, s, 3120);
        let q = (Vec2::new(h(1), h(2)) - 0.5) * i.span() + i.mid();
        if i.core(q) > -20.0 { continue }
        let d = land.inland(q);
        let steep = land.slope(q).length();
        if !(d > 4.0 && (steep > 0.5 || h(3) < 0.10) || (-20.0..-3.0).contains(&d) && h(3) < 0.20) || land.road(q).0 < 10.0 || land.plot(q) < 6.0 { continue }
        n += 1;
        let s = 0.8 + 3.2 * h(4).powi(2);
        let size = Vec3::new(s, s * 0.85, s * (0.6 + 0.6 * h(5)));
        let low = (0..6).map(|k| land.at(q + Vec2::from_angle(k as f32 * PI / 3.0) * s)).fold(f32::MAX, f32::min);
        hearth_game::crag::crag(&mut b, Surface::Rock, &mut seed, q.extend(low.max(-3.0) + size.z * 0.36), size);
    }
    p.add(b.finish(), Mat4::IDENTITY, true);
}

/// Works out where the roads and hamlets go on one isle (for `wild_sites`): the table's lines for it.
#[cfg(test)]
pub fn sites(n: usize) -> String {
    let i = &crate::isles::ISLES[n];
    let Some((c, r)) = i.wild() else { return String::new() };
    NONE.store(true, Relaxed);
    let land = Land::new(n);
    let at = |q: Vec2| land.at(q);
    // (the swamp's hardly above the tide, Copperstep's all up on its table)
    let (dry, lift) = match i.kind { K::Tangle => (1.05f32, 0.0f32), K::Copper => (3.2, 48.0), _ => (3.2, 0.0) };
    let bumpy = |q: Vec2, r: f32| { let v: Vec<f32> = (0..16).map(|k| at(q + Vec2::from_angle(k as f32 * PI / 8.0) * r * if k % 2 == 0 { 1.0 } else { 0.5 })).collect(); v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min) };
    // the hamlets: level, dry, well apart
    let mut spots: Vec<(f32, Vec2)> = vec![];
    for t in 0..5000 { let q = c + (Vec2::new(hash(t, 1, 3130), hash(t, 2, 3130)) - 0.5) * r * 1.8; if i.behind(q) < 66.0 || i.core(q) > -110.0 || at(q) < dry || at(q) > if i.kind == K::Fjord { 96.0 } else { 62.0 } + lift { continue } spots.push((bumpy(q, 30.0) + 1.5 * hash(t, 3, 3130) + at(q) * 0.03, q)) }
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut hamlets: Vec<Vec2> = vec![];
    for (b, q) in &spots { if *b > if i.kind == K::Fjord { 34.0 } else { 17.0 } { break } if hamlets.iter().all(|h| h.distance(*q) > r * 0.62) { hamlets.push(*q) } if hamlets.len() == if r > 600.0 { 3 } else { 2 } { break } }
    let free = |q: Vec2, hs: &[Vec2], far: f32| hs.iter().all(|h| h.distance(q) > far);
    // the tower as high as there's a flat place, the ruin somewhere pretty
    let (mut tower, mut ruin) = ((f32::MIN, Vec2::ZERO), (f32::MIN, Vec2::ZERO));
    for t in 0..6000 { let q = c + (Vec2::new(hash(t, 1, 3131), hash(t, 2, 3131)) - 0.5) * r * 1.7; if i.behind(q) < 50.0 || i.core(q) > -90.0 || at(q) < dry.min(5.0) || !free(q, &hamlets, 90.0) { continue } let b = bumpy(q, 11.0); if b > 7.5 { continue } let s = at(q).min(72.0 + lift * 0.6) - 3.0 * b; if s > tower.0 { tower = (s, q) } }
    for t in 0..6000 { let q = c + (Vec2::new(hash(t, 1, 3132), hash(t, 2, 3132)) - 0.5) * r * 1.7; if i.behind(q) < 30.0 || i.core(q) > -90.0 || at(q) < dry || !free(q, &hamlets, 130.0) || q.distance(tower.1) < 180.0 { continue } let b = bumpy(q, 17.0); if b > 6.0 { continue } let s = 20.0 * hash(t, 4, 3132) - 2.0 * b - (at(q) - 24.0 - lift).abs() * 0.2; if s > ruin.0 { ruin = (s, q) } }
    // the ways between, over a grid of 16 m: round water, up slopes at a slant
    let place = crate::settle::settle(&land);
    let step = 16.0;
    let cells = (i.span() / step) as i32;
    let pos = |x: i32, y: i32| i.mid() + Vec2::new(x as f32 - cells as f32 / 2.0, y as f32 - cells as f32 / 2.0) * step;
    let cell = |q: Vec2| { let g = (q - i.mid()) / step + cells as f32 / 2.0; (g.x.round() as i32, g.y.round() as i32) };
    let mut full = vec![false; (cells * cells) as usize];
    for v in place.solid_parts().0.iter().filter(|v| v.z > at(v.truncate()) + if matches!(i.kind, K::Greenmantle | K::Tangle) { 4.3 } else { 0.5 }) { let (x, y) = cell(v.truncate()); if (0..cells).contains(&x) && (0..cells).contains(&y) { full[(y * cells + x) as usize] = true } }
    let mut roads: Vec<Vec<Vec3>> = vec![];
    let mut ends: Vec<(Vec2, bool)> = hamlets.iter().map(|h| (*h, true)).collect();
    ends.sort_by(|a, b| a.0.length().total_cmp(&b.0.length()));
    if tower.0 > -1e6 { ends.push((tower.1, false)) }
    if ruin.0 > -1e6 { ends.push((ruin.1, false)) }
    let mut starts: Vec<Vec3> = i.roads.iter().flat_map(|l| l.iter().copied()).filter(|v| v.z > dry.min(2.6) && v.z < if i.kind == K::Mesa { 12.0 } else { 60.0 + lift } && v.y > -170.0).collect();
    for (end, _) in ends {
        let goal = cell(end);
        let mut cost = vec![f32::MAX; (cells * cells) as usize];
        let mut from: Vec<i32> = vec![-1; cost.len()];
        let mut heap = std::collections::BinaryHeap::new();
        for s in &starts { let (x, y) = cell(s.truncate()); let k = (y * cells + x) as usize; cost[k] = 0.0; heap.push((std::cmp::Reverse(0i64), k)) }
        while let Some((std::cmp::Reverse(d), k)) = heap.pop() {
            let d = d as f32 / 100.0;
            if d > cost[k] + 0.02 { continue }
            let (x, y) = (k as i32 % cells, k as i32 / cells);
            if (x, y) == goal { break }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (2, 1), (2, -1), (-2, 1), (-2, -1), (1, 2), (1, -2), (-1, 2), (-1, -2)] {
                let (u, v) = (x + dx, y + dy);
                if !(0..cells).contains(&u) || !(0..cells).contains(&v) { continue }
                let j = (v * cells + u) as usize;
                let (p, q) = (pos(x, y), pos(u, v));
                let m = (p + q) / 2.0;
                let wet = [q, m].iter().any(|q| at(*q) < dry.min(2.6) - 0.2 || i.inland(*q) < 14.0);
                // (across the swamp on causeways)
                if wet && i.kind != K::Tangle || full[j] && (u, v) != goal || [m, q].iter().any(|q| i.plot(*q) < 5.0 && i.core(*q) > -30.0 || i.kind == K::Mesa && { let w = i.way(*q); w.0 < 36.0 && w.1 > 13.0 }) { continue }
                let len = p.distance(q);
                let g = (at(q) - at(p)).abs() / len;
                let c = cost[k] + len * (1.0 + if wet { 1.6 } else { 0.0 } + (g * 9.0).powi(2) + if i.core(q) > 0.0 { 0.4 } else { 0.0 });
                if c < cost[j] { cost[j] = c; from[j] = k as i32; heap.push((std::cmp::Reverse((c * 100.0) as i64), j)) }
            }
        }
        let mut k = goal.1 * cells + goal.0;
        if cost[k as usize] == f32::MAX { println!("no way on {} to {end}", i.name); continue }
        let mut line = vec![];
        while k >= 0 { line.push(pos(k % cells, k / cells)); k = from[k as usize] }
        line.reverse();
        let s0 = *starts.iter().min_by(|a, b| a.truncate().distance(line[0]).total_cmp(&b.truncate().distance(line[0]))).unwrap();
        line[0] = s0.truncate();
        *line.last_mut().unwrap() = end;
        // corners rounded off, then a place every 30 m or so, each as high as the land about it
        for _ in 0..2 { let mut o = vec![line[0]]; for w in line.windows(2) { o.push(w[0].lerp(w[1], 0.28)); o.push(w[0].lerp(w[1], 0.72)) } o.push(line[line.len() - 1]); line = o }
        let mut out = vec![line[0]];
        let mut run = 0.0;
        for w in line.windows(2) { run += w[0].distance(w[1]); if run > 28.0 { out.push(w[1]); run = 0.0 } }
        if out.last().unwrap().distance(end) < 16.0 && out.len() > 1 { out.pop(); }
        out.push(end);
        let mut z: Vec<f32> = out.iter().map(|q| (0..8).map(|k| at(*q + Vec2::from_angle(k as f32 * PI / 4.0) * 9.0)).sum::<f32>() / 8.0).map(|h| h.max(if i.kind == K::Tangle { 1.35 } else { 2.7 })).collect();
        z[0] = s0.z;
        for _ in 0..3 { let o = z.clone(); for k in 1..z.len() - 1 { z[k] = (o[k - 1] + 2.0 * o[k] + o[k + 1]) / 4.0 } }
        // (never steeper than one in two and a bit)
        for _ in 0..60 { for k in 1..z.len() - 1 { let (l, r) = (out[k].distance(out[k - 1]) * 0.44, out[k].distance(out[k + 1]) * 0.44); let (lo, hi) = ((z[k - 1] - l).max(z[k + 1] - r), (z[k - 1] + l).min(z[k + 1] + r)); z[k] = if lo > hi { (lo + hi) / 2.0 } else { z[k].clamp(lo, hi) } } let e = z.len() - 1; let r = out[e].distance(out[e - 1]) * 0.36; z[e] = z[e].clamp(z[e - 1] - r, z[e - 1] + r) }
        let line: Vec<Vec3> = out.iter().zip(&z).map(|(q, z)| q.extend(*z)).collect();
        starts.extend(line.iter().skip(2).copied());
        roads.push(line);
    }
    NONE.store(false, Relaxed);
    let v = |p: &Vec3| format!("v({:.1}, {:.1}, {:.1})", p.x, p.y, p.z);
    let end = |q: Vec2| roads.iter().find(|l| l.last().unwrap().truncate().distance(q) < 0.5).map(|l| *l.last().unwrap());
    let lost = Vec3::new(1e6, 1e6, -1.0);
    println!("{}: {} m of road, {} hamlets {:?}, tower {:?}, ruin {:?}", i.name, roads.iter().map(|l| l.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>()).sum::<f32>() as i32, hamlets.len(), hamlets, tower, ruin);
    format!("    // {}\n    Wild {{ isle: {n}, roads: &[{}], hamlets: &[{}], tower: {}, ruin: {} }},\n", i.name, roads.iter().map(|l| format!("&[{}]", l.iter().map(v).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", "), hamlets.iter().filter_map(|h| end(*h)).map(|h| v(&h)).collect::<Vec<_>>().join(", "), v(&end(tower.1).unwrap_or(lost)), v(&end(ruin.1).unwrap_or(lost)))
}
