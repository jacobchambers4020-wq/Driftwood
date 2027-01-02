//! The Sky Temple: a rock with an avian monastery on it, up in the clouds over the South Sea, that never stays where it was. (Jacob,
//! Dec 30, 2026: "go ahead and make the Sky Temple move around the South Sea", "like big pockets of water shooting up", "to get up to the
//! island", "but you'd have to find it", "and time it.") The sea under it boils and then goes all the way up, through the well in the
//! middle of the rock: be on the bubbles when it does. There are others about the sea that go up a little way and drop you again.

use crate::land::{fbm, hash, smooth};
use crate::place::Place;
use crate::play::{Play, MIDDLE};
use crate::ship::Ship;
use crate::sky::{arched, glow, hanging, lathe, lump, perch, plate, plume, rope, rope_bridge, stand, tube, wing};
use crate::towns::{blossom, bunting, guardian, lamp, pole};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Surface};
use hearth_game::{Hidden, Model, Walker};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_render::{Material, MeshData};
use hearth_world::{Entity, Time, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How high its courts are over the sea.
pub const HIGH: f32 = 190.0;
/// How far out its rock goes, and how wide the well through the middle is.
const WIDE: f32 = 62.0;
const WELL: f32 = 8.0;
/// Where the water puts you down.
pub const LANDING: Vec2 = Vec2::new(0.0, -14.0);

const fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The way it drifts, round and round (always over open water, so there's always sea under the well).
pub const WAY: [Vec2; 12] = [
    v2(2700.0, -19800.0), v2(3100.0, -21800.0), v2(2900.0, -24200.0), v2(2700.0, -26800.0), v2(-1000.0, -27300.0), v2(-1400.0, -24600.0), v2(-1300.0, -22400.0), v2(-5500.0, -21500.0), v2(-5600.0, -19200.0), v2(-5400.0, -17300.0), v2(-1800.0, -17200.0), v2(2400.0, -17500.0),
];
/// The others: where the sea goes up and there's nothing at the top.
pub const FALSE: [Vec2; 5] = [v2(-1200.0, -20800.0), v2(3300.0, -21200.0), v2(3100.0, -25800.0), v2(-5800.0, -24800.0), v2(-5200.0, -17700.0)];
/// How high those go.
const SHORT: f32 = 62.0;

const PACE: f32 = 7.0;
/// How near somebody has to be for it to hold still.
const SHY: f32 = 1100.0;
const FIRST: f32 = 12400.0;

/// Each spout, over and over: it boils, it blows, it's calm.
pub const PERIOD: f32 = 40.0;
pub const BOIL: f32 = 6.0;
pub const BLOW: f32 = 14.0;
/// How long after it blows it'll still take you, and how near its middle you have to be.
pub const CATCH: f32 = 4.0;
pub const REACH: f32 = 7.5;
/// How long the way up takes.
const UP: f32 = 8.5;

pub fn long() -> f32 {
    (0..WAY.len()).map(|k| WAY[k].distance(WAY[(k + 1) % WAY.len()])).sum()
}

pub fn along(s: f32) -> Vec2 {
    let mut s = s.rem_euclid(long());
    for k in 0..WAY.len() {
        let (a, b) = (WAY[k], WAY[(k + 1) % WAY.len()]);
        let d = a.distance(b);
        if s <= d { return a.lerp(b, s / d) }
        s -= d;
    }
    WAY[0]
}

/// Where it is before anything's moved it.
pub fn first() -> Vec2 {
    along(FIRST)
}

/// Whether somebody lives up there.
pub fn aloft(l: &crate::story::Local) -> bool {
    l.z.is_some_and(|z| z > 150.0)
}

pub struct Drift {
    /// How far along its way it is, and where that is.
    pub s: f32,
    pub at: Vec2,
    pub seen: Option<Vec2>,
    pub still: bool,
    pub clock: f32,
    /// What's solid of it, and those of it that are in the world (only while somebody's near).
    solid: std::sync::Arc<Vec<Solid>>,
    built: Vec<Entity>,
    drawn: Vec<Entity>,
    /// Each spout's column, its crown, and the boiling at its foot; and foam that climbs the nearest.
    spouts: Vec<[Entity; 4]>,
    foam: Vec<Entity>,
    /// Which spout has them, and for how long it has.
    pub riding: Option<(usize, f32)>,
    told: Option<(usize, u8)>,
    sighted: bool,
}

type Solid = (Vec<Vec3>, Vec<[u32; 3]>);

impl Drift {
    /// Where a spout comes up (the first's the true one).
    pub fn spout(&self, k: usize) -> Vec2 {
        if k == 0 { self.at } else { FALSE[k - 1] }
    }

    /// How far into its round a spout is.
    pub fn phase(&self, k: usize) -> f32 {
        (self.clock + k as f32 * 7.3).rem_euclid(PERIOD)
    }

    fn tall(k: usize) -> f32 {
        if k == 0 { HIGH + 3.0 } else { SHORT }
    }

    /// How high the water stands at a spout just now.
    pub fn column(&self, k: usize) -> f32 {
        let t = self.phase(k) - BOIL;
        if t < 0.0 || t > BLOW { return 0.0 }
        Self::tall(k) * smooth(0.0, if k == 0 { 2.4 } else { 1.2 }, t) * (1.0 - smooth(BLOW - 1.8, BLOW, t).powi(2))
    }

    fn nearest(&self, p: Vec2) -> (usize, f32) {
        (0..=FALSE.len()).map(|k| (k, self.spout(k).distance(p))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, f32::MAX))
    }
}

/// Whether a swimmer's by a spout: the boiling water holds them up while they wait.
pub fn holds(w: &World, p: Vec2) -> bool {
    w.resource::<Drift>().is_some_and(|d| d.nearest(p).1 < 90.0)
}

pub fn ready(w: &mut World) {
    let (p, _) = build();
    let solid = crate::place::lots(&p.solid_parts(), 2500);
    if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("Sky Temple: {} thousand triangles, {} solid", p.triangles() / 1000, p.solids() / 1000) }
    w.insert_resource(Drift { s: FIRST, at: first(), seen: None, still: false, clock: 0.0, solid: std::sync::Arc::new(solid), built: Vec::new(), drawn: Vec::new(), spouts: Vec::new(), foam: Vec::new(), riding: None, told: None, sighted: false });
}

/// A new game: it could be anywhere.
pub fn anywhere(w: &mut World) {
    let n = crate::weather::SEED.get().copied().unwrap_or(0);
    put(w, hash(n, 6, 890) * long());
}

/// Puts it somewhere else along its way, and everybody on it.
pub fn put(w: &mut World, s: f32) {
    let (Some(mut d), Some(mut p)) = (w.remove_resource::<Drift>(), w.remove_resource::<Play>()) else { return };
    // (what's solid of it is put back where it is now)
    d.built.drain(..).for_each(|e| { w.despawn(e); });
    d.s = s.rem_euclid(long());
    go(&mut d, &mut p, w);
    w.insert_resource(p);
    w.insert_resource(d);
}

fn go(d: &mut Drift, p: &mut Play, w: &mut World) {
    let to = along(d.s);
    let by = (to - d.at).extend(0.0);
    d.at = to;
    for &e in &d.drawn {
        if let Some(t) = w.get_mut::<Transform>(e) { t.translation = to.extend(HIGH) }
    }
    p.lift(by, w);
}

/// The captain, set down in the temple's court.
pub fn land(w: &mut World, p: &mut Play) {
    let Some(at) = w.resource::<Drift>().map(|d| d.at) else { return };
    p.go(w, (at + LANDING).extend(HIGH + 0.05), 0.0);
    p.steady = 8;
}

pub fn system(w: &mut World) {
    let dt = w.resource::<Time>().map_or(0.0, |t| t.delta).clamp(0.0, 0.1);
    let (Some(mut d), Some(mut p)) = (w.remove_resource::<Drift>(), w.remove_resource::<Play>()) else { return };
    let at = w.get::<Transform>(p.captain).map_or(Vec3::ZERO, |t| t.translation);
    let me = at.truncate();
    let off = me.distance(d.at);
    let paused = p.paused;
    if !paused { d.clock += dt }

    // it drifts, till somebody's near
    let still = off < SHY || d.riding.is_some();
    if !still && !paused {
        if d.still { d.built.drain(..).for_each(|e| { w.despawn(e); }) }
        d.s = (d.s + PACE * dt).rem_euclid(long());
        go(&mut d, &mut p, w);
    }
    d.still = still;
    if still && d.built.len() < d.solid.len() {
        // (a little at a time, unless they're up there already)
        let all = at.z > 90.0 || d.drawn.is_empty();
        for _ in 0..if all { d.solid.len() } else { 1 } {
            let Some((vertices, triangles)) = d.solid.get(d.built.len()).cloned() else { break };
            let e = w.spawn_named("Sky Temple", Transform::at(d.at.extend(HIGH)));
            w.insert(e, Body::Fixed);
            w.insert(e, Shape::new(ShapeKind::Mesh { vertices, triangles }));
            d.built.push(e);
        }
        if all && off < 100.0 && at.z > 90.0 { p.steady = p.steady.max(3) }
    }

    // sighted
    if off < 1000.0 {
        if !d.sighted && at.z < 120.0 {
            p.story.news = Some((if p.story.has("aloft") { "The Sky Temple, right overhead" } else { "There's something up in that cloud. An island!" }.into(), 0.0));
        }
        d.sighted = true;
        d.seen = Some(d.at);
    } else if off > 1500.0 {
        d.sighted = false;
    }

    // the spouts
    let sailing = w.resource::<Ship>().is_some_and(|s| s.helm.is_some());
    let aboard = w.resource::<Ship>().is_some_and(|s| s.aboard(at));
    let (k, away) = d.nearest(me);
    let t = d.phase(k);
    let ready = !paused && p.riding.is_none() && !p.story.talking() && p.yard.is_none();
    if away < 260.0 && at.z < 40.0 && d.riding.is_none() && ready {
        // (said once each time round)
        let now = if t < BOIL { 1 } else if t < BOIL + CATCH { 2 } else if t < BOIL + BLOW { 3 } else { 0 };
        let near = away < REACH + if sailing || aboard { 10.0 } else { 0.0 };
        if d.told != Some((k, now)) {
            let say = match now {
                1 => Some(if near { "It's bubbling. Stay right there!" } else { "The sea's boiling! Get onto the bubbles, quick" }),
                3 if away < 60.0 => Some("Missed it. Wait for it to boil again"),
                0 if away < 120.0 => Some("The water's warm here, and very still. Wait"),
                _ => None,
            };
            if let Some(s) = say { p.story.news = Some((s.into(), 0.0)) }
            d.told = Some((k, now));
        }
        if now == 2 && near && (p.swimming || sailing || aboard) {
            if sailing { crate::sail::leave(&mut p, w, None) }
            p.dark = 0.0;
            p.story.news = None;
            (p.map, p.ferry, p.journal) = (0, false, false);
            d.riding = Some((k, 0.0));
        }
    } else if away > 300.0 {
        d.told = None;
    }
    if let (Some((k, t)), false) = (d.riding, paused) {
        let t = t + dt;
        d.riding = Some((k, t));
        let c = d.spout(k);
        let swirl = Vec2::from_angle(t * 2.6) * 1.1 * (1.0 - smooth(UP - 2.0, UP, t));
        let (to, done, fling) = if k == 0 {
            let up = (HIGH + 5.0) * smooth(0.0, UP, t).powf(0.8);
            let over = smooth(UP, UP + 1.2, t);
            // (over the well's edge, and down on your feet)
            let q = (c + swirl).lerp(c + LANDING, over);
            (q.extend(up - 5.0 * over * over + 1.6 * (over * PI).sin() + MIDDLE + 0.06), t >= UP + 1.2, None)
        } else {
            let up = SHORT * smooth(0.0, 2.8, t).powf(0.8);
            ((c + swirl).extend(up + MIDDLE), t >= 2.9, Some(Vec2::from_angle(k as f32 * 2.1 + d.clock)))
        };
        if let Some(q) = w.get_mut::<Transform>(p.captain) { q.translation = to }
        if let Some(q) = w.get_mut::<Transform>(p.figure) { q.translation = to - Vec3::Z * MIDDLE }
        if let Some(q) = w.get_mut::<Walker>(p.captain) { (q.wish, q.gravity, q.fall, q.jump) = (Vec3::ZERO, 0.0, 0.0, false) }
        p.yaw += dt * if done { 0.0 } else { 2.2 * (1.0 - smooth(UP - 2.5, UP, t)) };
        (p.steady, p.lifted, p.swimming, p.diving) = (3, true, false, false);
        (p.stamina, p.breath) = (100.0, 100.0);
        if done {
            d.riding = None;
            p.lifted = false;
            match fling {
                None => {
                    if !p.story.has("aloft") {
                        p.story.note("drift");
                        p.story.note("aloft");
                    }
                    p.story.news = Some(("The Sky Temple".into(), 0.0));
                }
                Some(way) => {
                    // (nothing up here: over you go)
                    p.steady = 0;
                    if let Some(q) = w.get_mut::<Walker>(p.captain) { (q.wish, q.fall) = (way.extend(0.0) * 9.0, 5.0) }
                    p.story.news = Some(("Nothing up here but the view. Not this one!".into(), 0.0));
                }
            }
        }
    }
    show(&mut d, w, me);
    w.insert_resource(p);
    w.insert_resource(d);
}

fn hide(w: &mut World, e: Entity, gone: bool) {
    if w.has::<Hidden>(e) != gone {
        if gone { w.insert(e, Hidden) } else { w.remove::<Hidden>(e); }
    }
}

/// The water, as it is just now.
fn show(d: &mut Drift, w: &mut World, me: Vec2) {
    if d.spouts.is_empty() { return }
    let far = d.at.distance(me) > if crate::low() { 4200.0 } else { 7000.0 };
    for &e in &d.drawn { hide(w, e, far) }
    let t = d.clock;
    for k in 0..d.spouts.len() {
        let [inner, outer, crown, boil] = d.spouts[k];
        let c = d.spout(k);
        let near = c.distance(me) < 4000.0;
        let (h, phase) = (d.column(k), d.phase(k));
        let wide = if k == 0 { 1.0 } else { 0.8 };
        let up = near && h > 1.0;
        for (e, turn, r) in [(inner, 1.9f32, 0.72f32), (outer, -1.3, 1.0)] {
            hide(w, e, !up);
            if let (Some(q), true) = (w.get_mut::<Transform>(e), up) {
                let throb = 1.0 + 0.05 * (t * 9.0 + turn).sin();
                *q = Transform { translation: c.extend(-1.0), rotation: Quat::from_rotation_z(t * turn), scale: Vec3::new(r * wide * throb, r * wide * throb, (h + 1.0) / 100.0) };
            }
        }
        hide(w, crown, !up);
        if let (Some(q), true) = (w.get_mut::<Transform>(crown), up) {
            *q = Transform { translation: c.extend(h - 1.0), rotation: Quat::from_rotation_z(-t * 2.3), scale: Vec3::splat(wide * (1.0 + 0.10 * (t * 11.0).sin())) };
        }
        let strong = smooth(0.0, 2.0, phase) * (1.0 - smooth(BOIL + BLOW, BOIL + BLOW + 3.0, phase));
        hide(w, boil, !(near && strong > 0.02));
        if let (Some(q), true) = (w.get_mut::<Transform>(boil), near) {
            *q = Transform { translation: c.extend(-0.5 + 0.5 * strong + 0.22 * (t * 7.0).sin()), rotation: Quat::from_rotation_z(t * 0.9), scale: Vec3::new(1.0, 1.0, 0.4 + 0.9 * strong) * strong.max(0.05) };
        }
    }
    let (k, away) = d.nearest(me);
    let (c, h) = (d.spout(k), d.column(k));
    for (i, &e) in d.foam.iter().enumerate() {
        let on = away < 1500.0 && h > 4.0;
        hide(w, e, !on);
        if !on { continue }
        let i = i as i32;
        let (z, a) = ((t * 34.0 + hash(i, 1, 2600) * 200.0).rem_euclid(h), t * 2.4 + hash(i, 2, 2600) * TAU);
        if let Some(q) = w.get_mut::<Transform>(e) {
            *q = Transform { translation: (c + Vec2::from_angle(a) * 4.0).extend(z), rotation: Quat::from_rotation_z(a), scale: Vec3::new(0.8, 0.8, 2.4) * (0.6 + 0.9 * hash(i, 3, 2600)) };
        }
    }
}

pub fn dress(w: &mut World, r: &mut hearth_render::Renderer) -> Result<(), String> {
    let (place, [rock, bloom]) = build();
    let mut drawn = crate::place::hang(w, r, &place, crate::isles::Kind::Peaks)?;
    let Some(water) = crate::place::falling(w) else { return Err("there's no water to draw".into()) };
    let Some(stone) = crate::place::cliffs(w) else { return Err("there's no rock to draw".into()) };
    let white = Material { color: [0.94, 0.98, 1.0, 1.0], roughness: 0.7, no_shadow: true, emissive: [0.10, 0.12, 0.13], ..Material::default() };
    // the grass: light and dark in patches, worn thin round the edges of things
    let n = 256usize;
    let lawn: Vec<u8> = (0..n * n).flat_map(|i| {
        // (it meets itself at its edges)
        let (x, y) = ((i % n) as f32 / n as f32, (i / n) as f32 / n as f32);
        let round = |f: f32, k: u32| { let v = |x: f32, y: f32| fbm(Vec2::new(x, y) * f, k); let (a, c) = (v(x, y) * (1.0 - x) + v(x - 1.0, y) * x, v(x, y - 1.0) * (1.0 - x) + v(x - 1.0, y - 1.0) * x); a * (1.0 - y) + c * y };
        let g = 0.5 * round(5.0, 2680) + 0.3 * round(23.0, 2681) + 0.2 * hash(i as i32, 1, 2682);
        let c = Vec3::new(0.30, 0.44, 0.13).lerp(Vec3::new(0.60, 0.70, 0.28), smooth(0.28, 0.72, g));
        [(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]
    }).collect();
    let lawn = r.add_texture(&lawn, n as u32, n as u32)?;
    let mut own = |w: &mut World, r: &mut hearth_render::Renderer, name: &str, m: &MeshData, material: Material| -> Result<Entity, String> {
        let e = w.spawn_named(name, Transform::default());
        w.insert(e, Model { mesh: r.add_mesh(m)?, material });
        Ok(e)
    };
    for (m, material) in [(ground(), Material { color: if crate::low() { [0.9, 0.95, 0.9, 1.0] } else { [0.58, 0.68, 0.62, 1.0] }, texture: Some(lawn), roughness: 1.0, ..Material::default() }), (rock, stone), (bloom, Material { color: [0.90, 0.56, 0.66, 1.0], roughness: 1.0, double_sided: true, ..Material::default() }), (cloud(), Material { color: [0.95, 0.97, 1.0, 1.0], roughness: 1.0, no_shadow: true, emissive: [0.16, 0.18, 0.21], ..Material::default() })] {
        drawn.push(own(w, r, "Sky Temple's own", &m, material)?);
    }
    // a column a hundred metres high, to be drawn out to whatever it is
    let mut column = Builder::new();
    let line: Vec<(f32, f32)> = (0..=24).map(|i| { let t = i as f32 / 24.0; (4.4 + 1.9 * (-t * 14.0).exp() + 0.5 * (t * 31.0).sin() * (1.0 - t) + 0.8 * smooth(0.9, 1.0, t), t * 100.0) }).collect();
    lathe(column.mesh(Surface::Snow), Mat4::IDENTITY, &line, 20, true);
    let mut column = column.finish().parts.remove(0).1;
    let n = column.vertices.len();
    for v in &mut column.vertices { let a = v.pos[1].atan2(v.pos[0]); v.uv = [a / TAU + 0.5, v.pos[2] / 34.0] }
    // (where it meets itself, the picture has to run on past its edge)
    for f in column.indices.clone().chunks_exact(3) {
        let u: Vec<f32> = f.iter().map(|k| column.vertices[*k as usize].uv[0]).collect();
        if u.iter().cloned().fold(0.0, f32::max) - u.iter().cloned().fold(1.0, f32::min) > 0.5 {
            for k in f { if column.vertices[*k as usize].uv[0] < 0.5 { let v = &mut column.vertices[*k as usize]; if (v.uv[0] - 0.0).abs() < 0.02 { v.uv[0] += 1.0 } } }
        }
    }
    debug_assert!(n > 0);
    let mut crown = Builder::new();
    for k in 0..if crate::low() { 14 } else { 30 } {
        let (a, u) = (k as f32 * 2.4, hash(k, 1, 2601));
        let o = Vec3::new(a.cos(), a.sin(), 0.0);
        crate::far::lump(crown.mesh(Surface::Snow), o * (2.0 + 3.6 * u) + Vec3::Z * (3.2 - 3.0 * u * u), Vec3::new(1.5, 1.2, 1.3) * (0.7 + 0.7 * hash(k, 2, 2601)), Quat::from_rotation_z(a), if crate::low() { 7 } else { 12 }, |d| 0.8 + 0.4 * fbm(Vec2::new(d.x * 3.0 + k as f32, d.y * 3.0 + d.z), 2602));
    }
    let crown = crown.finish().parts.remove(0).1;
    let mut boil = Builder::new();
    for k in 0..if crate::low() { 70 } else { 170 } {
        let (a, u) = (k as f32 * 2.4, ((k as f32 + 0.5) / if crate::low() { 70.0 } else { 170.0 }).sqrt());
        let s = 0.30 + 0.62 * hash(k, 1, 2603);
        lump(boil.mesh(Surface::Snow), Vec3::new(a.cos(), a.sin(), 0.0) * u * 9.5, Vec3::new(s, s, s * 0.75), Quat::from_rotation_z(a), 6, |_| 1.0);
    }
    let boil = boil.finish().parts.remove(0).1;
    let bead = hearth_render::shapes::sphere(6, 9);
    let mut spouts = Vec::new();
    for _ in 0..=FALSE.len() {
        let s = [own(w, r, "Waterspout", &column, water)?, own(w, r, "Waterspout", &column, water)?, own(w, r, "Waterspout's crown", &crown, white)?, own(w, r, "Boiling sea", &boil, white)?];
        s.iter().for_each(|e| w.insert(*e, Hidden));
        spouts.push(s);
    }
    let mut foam = Vec::new();
    for _ in 0..if crate::low() { 12 } else { 40 } { let e = own(w, r, "Foam going up", &bead, white)?; w.insert(e, Hidden); foam.push(e) }
    let at = w.resource::<Drift>().map_or(first(), |d| d.at);
    for &e in &drawn { if let Some(t) = w.get_mut::<Transform>(e) { t.translation = at.extend(HIGH) } }
    if let Some(d) = w.resource_mut::<Drift>() { (d.drawn, d.spouts, d.foam) = (drawn, spouts, foam) }
    Ok(())
}

// ---- What it's built like ----

/// How far out the rock goes at an angle.
fn rim(a: f32) -> f32 {
    WIDE * (0.90 + 0.10 * (a * 3.0 + 0.7).sin() + 0.05 * (a * 7.0).sin() + 0.03 * (a * 17.0).cos())
}

/// The grass on top (its own colour, so it isn't one of the surfaces).
fn ground() -> MeshData {
    let mut m = MeshData::default();
    let n = if crate::low() { 48 } else { 120 };
    crate::far::sheet(&mut m, 7, n + 1, false, |i, j| {
        let (t, a) = (1.0 - i as f32 / 6.0, j as f32 / n as f32 * TAU);
        let r = WELL + 0.4 + (rim(a) - WELL - 0.4) * t;
        Vec3::new(a.cos() * r, a.sin() * r, -0.02 - 1.2 * smooth(0.90, 1.0, t))
    });
    for (c, r) in ISLETS {
        crate::far::sheet(&mut m, 4, 25, false, |i, j| { let (t, a) = (1.0 - i as f32 / 3.0, j as f32 / 24.0 * TAU); let q = r * t * (1.0 + 0.09 * (a * 3.0).sin()); c + Vec3::new(a.cos() * q, a.sin() * q, -0.02 - 0.5 * smooth(0.8, 1.0, t)) });
    }
    for q in &mut m.vertices { q.uv = [q.pos[0] / 19.0, q.pos[1] / 19.0] }
    m
}

/// The two small rocks that hang by it.
const ISLETS: [(Vec3, f32); 2] = [(Vec3::new(-92.0, 34.0, 5.0), 13.0), (Vec3::new(88.0, 46.0, 9.0), 12.0)];

/// The cloud it goes about in.
fn cloud() -> MeshData {
    let mut b = Builder::new();
    for k in 0..if crate::low() { 34 } else { 80 } {
        let a = k as f32 * 2.39996;
        let u = hash(k, 1, 2610);
        let r = 72.0 + 46.0 * u;
        let s = 13.0 + 15.0 * hash(k, 2, 2610);
        let z = -46.0 + 30.0 * hash(k, 3, 2610) - 12.0 * u;
        // (never over the well's way down)
        crate::far::lump(b.mesh(Surface::Snow), Vec3::new(a.cos() * r, a.sin() * r, z), Vec3::new(s * 1.35, s * 1.35, s * 0.55), Quat::from_rotation_z(a), if crate::low() { 7 } else { 13 }, |d| 0.72 + 0.55 * fbm(Vec2::new(d.x * 2.6 + k as f32 * 1.7, d.y * 2.6 + d.z * 2.2), 2611));
    }
    b.finish().parts.remove(0).1
}

/// A roof swept up at its four corners, like wings lifting.
fn swept(b: &mut Builder, c: Vec3, w: f32, up: f32, tiles: Surface) {
    for side in 0..4 {
        let q = Quat::from_rotation_z(side as f32 * FRAC_PI_2);
        crate::far::sheet(b.mesh(tiles), 8, 13, true, |i, j| {
            let (t, u) = (i as f32 / 7.0, j as f32 / 6.0 - 1.0);
            let half = w * (1.0 - 0.86 * t);
            c + q * Vec3::new(u * half, -half, up * t.powf(1.5) + 0.16 * w * u.abs().powi(4) * (1.0 - t).powi(2))
        });
        let edge: Vec<Vec3> = (0..=12).map(|j| { let u = j as f32 / 6.0 - 1.0; c + q * Vec3::new(u * w, -w, 0.16 * w * u.abs().powi(4)) }).collect();
        tube(b.mesh(Surface::Gold), &edge, |_| 0.12, 6);
        let hip: Vec<Vec3> = (0..=7).map(|i| { let t = i as f32 / 7.0; let half = w * (1.0 - 0.86 * t); c + q * Vec3::new(half, -half, up * t.powf(1.5) + 0.16 * w * (1.0 - t).powi(2) + 0.06) }).collect();
        tube(b.mesh(Surface::Gold), &hip, |t| 0.17 - 0.05 * t, 6);
        // a bell and a feather at each corner
        let k = c + q * Vec3::new(w, -w, 0.16 * w);
        lathe(b.mesh(Surface::Gold), Mat4::from_translation(k - Vec3::Z * 0.95), &[(0.26, 0.0), (0.20, 0.25), (0.13, 0.45), (0.001, 0.55)], 8, false);
        rope(b, &[k, k - Vec3::Z * 0.4], 0.03);
        plume(b, Surface::Snow, k, (q * Vec3::new(1.0, -1.0, 1.3)).normalize(), (q * Vec3::new(1.0, 1.0, 0.0)).normalize(), w * 0.22, w * 0.035, 0.1);
    }
}

/// One floor of the great temple: walls, round windows, posts all round it.
fn floor(b: &mut Builder, c: Vec3, w: f32, h: f32, posts: bool) {
    b.boxa(Surface::Plaster, c + Vec3::new(-w, -w, 0.0), c + Vec3::new(w, w, h));
    for side in 0..4 {
        let q = Quat::from_rotation_z(side as f32 * FRAC_PI_2);
        for x in [-0.55f32, 0.55] {
            let v = c + q * Vec3::new(x * w, -w - 0.02, h * 0.52);
            plate(b, Surface::LitGlass, v, h * 0.20, q, 0.08);
            let ring: Vec<Vec3> = (0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; v + q * Vec3::new(a.cos() * h * 0.22, -0.08, a.sin() * h * 0.22) }).collect();
            tube(b.mesh(Surface::Gold), &ring, |_| 0.08, 5);
        }
        for z in [0.12f32, 0.92] { b.boxr(Surface::Terracotta, c + q * Vec3::new(0.0, -w - 0.05, h * z), Vec3::new(w * 2.0 + 0.3, 0.2, 0.32), q) }
        if posts {
            for i in 0..5 {
                let x = (i as f32 / 4.0 * 2.0 - 1.0) * (w + 2.2);
                if side == 0 && i == 2 { continue }
                let v = c + q * Vec3::new(x, -w - 2.2, 0.0);
                b.cyl(Surface::Terracotta, v, 0.30, h, 12, true);
                lathe(b.mesh(Surface::Gold), Mat4::from_translation(v), &[(0.42, 0.0), (0.42, 0.25), (0.31, 0.4)], 10, false);
                lathe(b.mesh(Surface::Gold), Mat4::from_translation(v + Vec3::Z * (h - 0.6)), &[(0.31, 0.0), (0.52, 0.45), (0.52, 0.6)], 10, false);
            }
        }
    }
}

/// A tree in white and rose blossom, leaning over the edge.
pub fn tree(b: &mut Builder, bloom: &mut MeshData, c: Vec3, h: f32, k: i32) {
    let lean = Vec3::new((k as f32 * 2.1).cos(), (k as f32 * 2.1).sin(), 0.0);
    let line: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; c + Vec3::Z * h * 0.62 * t + lean * h * 0.22 * t * t + Vec3::new((t * 5.0).sin(), (t * 4.0).cos() - 1.0, 0.0) * 0.25 }).collect();
    tube(b.mesh(Surface::Timber), &line, |t| h * (0.055 - 0.028 * t), 8);
    for i in 0..5 {
        let a = i as f32 * 1.26 + k as f32;
        let from = line[4 + (i % 3) as usize];
        let end = from + Vec3::new(a.cos(), a.sin(), 0.55) * h * 0.27;
        tube(b.mesh(Surface::Timber), &[from, (from + end) / 2.0 - Vec3::Z * 0.1, end], |t| h * (0.022 - 0.014 * t), 5);
        for j in 0..3 { let s = h * (0.12 + 0.05 * hash(i, k + j, 2620)); crate::far::lump(bloom, end + Vec3::new((j as f32 * 2.0 + a).sin(), a.cos(), 0.4) * h * 0.06, Vec3::new(s * 1.2, s * 1.2, s * 0.7), Quat::from_rotation_z(a), if crate::low() { 7 } else { 16 }, |d| 0.66 + 0.66 * fbm(Vec2::new(d.x * 4.0 + k as f32, d.y * 4.0 + d.z * 3.0), 2621)) }
    }
}

/// The great bell, in an open house.
fn bell_house(b: &mut Builder, c: Vec3) {
    perch(b, Mat4::from_translation(c), 8.4, 8.4, false, true);
    let at = Mat4::from_translation(c + Vec3::Z * 0.9);
    lathe(b.mesh(Surface::Gold), at, &[(1.45, 0.0), (1.50, 0.12), (1.28, 0.35), (1.12, 0.9), (1.02, 1.5), (0.84, 1.95), (0.4, 2.2), (0.001, 2.25)], 26, true);
    for z in [0.55f32, 1.35] { lathe(b.mesh(Surface::Terracotta), at, &[(1.10, z - 0.06), (1.24, z), (1.10, z + 0.06)], 26, false) }
    b.boxr(Surface::Timber, c + Vec3::Z * 3.45, Vec3::new(8.4, 0.4, 0.4), Quat::IDENTITY);
    rope(b, &[c + Vec3::Z * 3.3, c + Vec3::Z * 3.1], 0.12);
    // the log it's rung with
    b.boxr(Surface::Timber, c + Vec3::new(-2.9, 0.0, 1.75), Vec3::new(2.3, 0.32, 0.32), Quat::IDENTITY);
    for x in [-3.7f32, -2.1] { rope(b, &[c + Vec3::new(x, 0.0, 1.9), c + Vec3::new(x, 0.0, 3.4)], 0.04) }
}

/// All of it, and what has colours of its own: the bare rock, and the blossom.
pub fn build() -> (Place, [MeshData; 2]) {
    let mut p = Place::default();
    let mut own = [MeshData::default(), MeshData::default()];
    let (mut b, mut small) = (Builder::new(), Builder::new());
    let v = Vec3::new;
    // the rock: over the edge, in under itself to a ragged ring, and up the well
    let n = if crate::low() { 44 } else { 110 };
    let rows: [(f32, f32); 11] = [(1.0, -1.0), (1.03, -4.0), (0.98, -9.0), (0.86, -16.0), (0.74, -24.0), (0.56, -34.0), (0.42, -46.0), (0.30, -58.0), (0.21, -52.0), (0.17, -26.0), (0.0, 0.0)];
    crate::far::sheet(&mut own[0], rows.len(), n + 1, false, |i, j| {
        let a = j as f32 / n as f32 * TAU;
        let (o, z) = rows[i];
        if i == rows.len() - 1 { return v(a.cos() * WELL, a.sin() * WELL, 0.0) }
        let rough = if i > 1 && i < 9 { 1.0 + 0.16 * (fbm(Vec2::new(a.cos() * 5.0, a.sin() * 5.0 + z * 0.09), 2630) - 0.5) * 2.0 } else { 1.0 };
        let hang = if (5..9).contains(&i) { 15.0 * (fbm(Vec2::new(a.cos() * 7.0, a.sin() * 7.0), 2631) - 0.45) } else { 0.0 };
        let r = (rim(a) * o * rough).max(WELL + 1.2);
        v(a.cos() * r, a.sin() * r, z + hang)
    });
    // (its sides are solid too, but not drawn twice)
    for q in &mut own[0].vertices { let a = q.pos[1].atan2(q.pos[0]).rem_euclid(TAU); q.uv = [a * 4.0, -q.pos[2] / 26.0] }
    for f in own[0].indices.clone().chunks_exact(3) {
        // (where it comes round to itself)
        let far = f.iter().map(|k| own[0].vertices[*k as usize].uv[0]).fold(0.0f32, f32::max);
        for k in f { let q = &mut own[0].vertices[*k as usize]; if far - q.uv[0] > 12.0 { q.uv[0] += TAU * 4.0 } }
    }
    p.stone(&own[0]);
    // (what holds you up: flat, from the well to the edge)
    for k in 0..n {
        let (a, c) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
        let q = |a: f32, r: f32| v(a.cos() * r, a.sin() * r, -0.05);
        let (e, f) = (rim(a) * 0.985, rim(c) * 0.985);
        b.tri(Surface::Rock, q(a, WELL), q(a, e), q(c, f), Vec3::Z);
        b.tri(Surface::Rock, q(a, WELL), q(c, f), q(c, WELL), Vec3::Z);
    }
    for (c, r) in ISLETS {
        lathe(b.mesh(Surface::Rock), Mat4::from_translation(c), &[(0.001, -r * 1.9), (r * 0.25, -r * 1.3), (r * 0.62, -r * 0.62), (r * 0.95, -r * 0.2), (r * 1.06, -0.5), (r * 0.9, -0.05), (0.001, -0.05)], 22, false);
    }
    // paving: rings of flags round the well, a causeway to the temple and to the bell
    let flag = |b: &mut Builder, c: Vec3, w: f32, d: f32, turn: f32, k: i32| b.boxr(if k % 5 == 0 { Surface::PaleStone } else { Surface::Stone }, c + Vec3::Z * (0.02 + 0.03 * hash(k, 3, 2640)), v(w - 0.07, d - 0.07, 0.14), Quat::from_rotation_z(turn));
    let step = if crate::low() { 2.0 } else { 1.15 };
    let mut r = WELL + 0.8;
    let mut k = 0;
    while r < 17.5 {
        let m = (TAU * r / step) as i32;
        for i in 0..m { let a = (i as f32 + 0.5 * (k % 2) as f32) / m as f32 * TAU; flag(&mut small, v(a.cos() * r, a.sin() * r, 0.0), TAU * r / m as f32, step, a + FRAC_PI_2, i * 7 + k); }
        r += step;
        k += 1;
    }
    for (from, to, half) in [(v(0.0, 17.5, 0.0), v(0.0, 26.0, 0.0), 3.4f32), (v(17.5, 0.0, 0.0), v(35.0, 0.0, 0.0), 1.8), (v(-17.5, 0.0, 0.0), v(-36.0, 0.0, 0.0), 1.8), (v(0.0, -17.5, 0.0), v(0.0, -34.0, 0.0), 2.4)] {
        let (d, side) = ((to - from).normalize(), (to - from).normalize().cross(Vec3::Z));
        let (rows, cols) = ((from.distance(to) / step) as i32, (2.0 * half / step).ceil() as i32);
        for i in 0..rows { for j in 0..cols { flag(&mut small, from + d * (i as f32 + 0.5) * step + side * ((j as f32 + 0.5) * step - half), step, step, d.y.atan2(d.x), i * 11 + j) } }
    }
    // the well's rail, open where the water sets you down
    let posts = 22;
    for i in 0..posts {
        let (a, c) = (i as f32 / posts as f32 * TAU, (i + 1) as f32 / posts as f32 * TAU);
        let gap = |a: f32| Vec2::from_angle(a).distance(Vec2::new(0.0, -1.0)) < 0.42;
        let q = |a: f32, z: f32| v(a.cos() * (WELL + 0.35), a.sin() * (WELL + 0.35), z);
        if !gap(a) { b.boxr(Surface::Terracotta, q(a, 0.55), v(0.26, 0.26, 1.2), Quat::from_rotation_z(a)); lump(small.mesh(Surface::Gold), q(a, 1.25), Vec3::splat(0.19), Quat::IDENTITY, 6, |_| 1.0) }
        if !gap(a) && !gap(c) { for z in [0.5f32, 0.98] { b.boxr(Surface::Terracotta, (q(a, z) + q(c, z)) / 2.0, v(0.12, q(a, z).distance(q(c, z)), 0.12), Quat::from_rotation_z((a + c) / 2.0)) } }
    }

    // the great temple: three floors on a stepped terrace, a wing of roof over each, and a golden heron of a bird at the top of it all
    let c = v(0.0, 40.0, 0.0);
    for (i, w) in [14.6f32, 13.9, 13.2].into_iter().enumerate() { b.boxa(if i == 1 { Surface::PaleStone } else { Surface::Stone }, c + v(-w, -w, -0.6), c + v(w, w, 0.38 * (i + 1) as f32)) }
    let base = c + Vec3::Z * 1.14;
    floor(&mut b, base, 8.6, 5.2, true);
    swept(&mut b, base + Vec3::Z * 5.0, 12.8, 3.6, Surface::Shutter);
    floor(&mut b, base + Vec3::Z * 7.6, 5.6, 3.8, false);
    swept(&mut b, base + Vec3::Z * 11.2, 8.8, 3.0, Surface::Shutter);
    floor(&mut b, base + Vec3::Z * 13.4, 3.4, 3.2, false);
    swept(&mut b, base + Vec3::Z * 16.4, 6.0, 4.4, Surface::Shutter);
    let top = base + Vec3::Z * 20.6;
    lathe(b.mesh(Surface::Gold), Mat4::from_translation(top), &[(1.3, -0.6), (1.0, 0.0), (0.5, 0.3), (0.42, 0.9), (0.8, 1.2), (0.42, 1.5), (0.3, 2.4)], 14, false);
    lump(small.mesh(Surface::Gold), top + Vec3::Z * 3.3, v(0.62, 0.9, 1.1), Quat::from_rotation_x(0.35), 10, |_| 1.0);
    tube(small.mesh(Surface::Gold), &[top + v(0.0, -0.5, 4.0), top + v(0.0, -0.95, 4.8), top + v(0.0, -0.8, 5.5)], |t| 0.26 - 0.08 * t, 8);
    lump(small.mesh(Surface::Gold), top + v(0.0, -0.9, 5.7), v(0.28, 0.4, 0.28), Quat::IDENTITY, 8, |_| 1.0);
    small.cone(Surface::Gold, top + v(0.0, -1.3, 5.6), 0.10, 0.2, 6);
    for s in [-1.0f32, 1.0] { wing(&mut small, Surface::Gold, top + v(s * 0.4, 0.0, 3.6), Vec3::X * s, -Vec3::Y, 6.4) }
    // its door, banners either side, a brazier each side of the steps
    b.boxr(Surface::Door, base + v(0.0, -8.65, 1.7), v(3.0, 0.3, 3.4), Quat::IDENTITY);
    b.boxr(Surface::Gold, base + v(0.0, -8.75, 1.7), v(0.12, 0.3, 3.4), Quat::IDENTITY);
    for s in [-1.0f32, 1.0] {
        b.boxr(Surface::Terracotta, base + v(s * 1.75, -8.8, 1.8), v(0.36, 0.5, 3.8), Quat::IDENTITY);
        hanging(&mut small, base + v(s * 4.4, -8.75, 4.7), -Vec3::Y, 1.5, 3.8);
        arched(&mut small, base + Vec3::new(s * 8.6, 0.0, 0.6), Vec3::X * s, 1.5, 3.2);
        let f = v(s * 5.4, 23.6, 0.0);
        lathe(b.mesh(Surface::Stone), Mat4::from_translation(f), &[(0.9, -0.2), (0.8, 0.3), (0.35, 0.5), (0.3, 1.3), (0.95, 1.7), (1.05, 2.0), (0.8, 1.9), (0.001, 1.8)], 14, false);
        small.cone(Surface::LitGlass, f + Vec3::Z * 1.8, 0.62, 1.3, 9);
    }
    b.boxr(Surface::Terracotta, base + v(0.0, -8.85, 3.75), v(4.4, 0.55, 0.44), Quat::IDENTITY);
    for k in 0..3 { b.boxa(Surface::PaleStone, v(-3.4, 24.6 + 0.42 * k as f32, -0.3), v(3.4, 27.0, 0.28 * (k + 1) as f32)) }

    // the bell; the monks' cells down the west; a pool in the south-east that runs off the edge
    bell_house(&mut b, v(41.0, 0.0, 0.3));
    for (i, a) in [2.62f32, 3.0, 3.42, 3.84].into_iter().enumerate() {
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let at = d * 43.0 + Vec3::Z * 0.25;
        perch(&mut b, Mat4::from_rotation_translation(Quat::from_rotation_z(a - FRAC_PI_2), at), 5.0, 4.6, true, i % 2 == 0);
        lamp(&mut b, d * 36.0 + v(-d.y, d.x, 0.0) * 4.4, 2.5);
    }
    let c = v(31.0, -27.0, 0.0);
    for i in 0..26 { let a = i as f32 / 26.0 * TAU; if (a - 5.55).abs() < 0.35 { continue } let s = 0.5 + 0.5 * hash(i, 1, 2650); lump(b.mesh(Surface::Stone), c + v(a.cos() * 7.6, a.sin() * 6.2, 0.05), v(s * 1.2, s, s * 0.8), Quat::from_rotation_z(a), 7, |_| 1.0) }
    let mut water = Builder::new();
    lathe(water.mesh(Surface::Glass), Mat4::from_translation(c + Vec3::Z * 0.09), &[(7.4, 0.0), (0.001, 0.01)], 26, false);
    for i in 0..9 { let a = i as f32 * 2.4; let q = c + v(a.cos() * 4.6 * hash(i, 3, 2651), a.sin() * 4.6 * hash(i, 3, 2651), 0.13); plate(&mut small, Surface::Leaf, q, 0.5, Quat::from_rotation_x(-FRAC_PI_2), 0.03); if i % 3 == 0 { blossom(&mut small, q + Vec3::Z * 0.12, 0.34, 1) } }
    p.add(water.finish(), Mat4::IDENTITY, false);
    // and three more that run off the edge from under the rock
    for (a, from, wide, fall) in [(-0.735f32, 39.0f32, 2.6f32, 84.0f32), (1.05, 50.0, 1.8, 62.0), (2.25, 50.0, 1.6, 56.0), (4.35, 50.0, 1.8, 66.0)] {
        let (d, side) = (Vec3::new(a.cos(), a.sin(), 0.0), Vec3::new(-a.sin(), a.cos(), 0.0));
        let edge = rim(a.rem_euclid(TAU));
        let mut m = MeshData::default();
        let mut long = 0.0;
        let line: Vec<(Vec3, f32)> = (0..=26).map(|i| { let t = i as f32 / 26.0; let q = if t < 0.2 { d * (from + (edge + 0.4 - from) * t / 0.2) + Vec3::Z * 0.1 } else { let u = (t - 0.2) / 0.8; d * (edge + 0.4 + 4.0 * u.sqrt()) + Vec3::Z * (0.1 - fall * u * u.sqrt()) }; (q, t) }).collect();
        let runs: Vec<f32> = line.iter().enumerate().map(|(i, l)| { if i > 0 { long += l.0.distance(line[i - 1].0) } long }).collect();
        crate::far::sheet(&mut m, line.len(), 7, true, |i, j| { let u = j as f32 / 3.0 - 1.0; let (q, t) = line[i]; q + side * u * wide * (0.6 + 0.4 * (1.0 - t)) + d * 0.5 * (1.0 - u * u) * smooth(0.2, 0.4, t) });
        let each = m.vertices.len() / (line.len() * 7).max(1);
        for (n, q) in m.vertices.iter_mut().enumerate() { let k = n % (line.len() * 7); q.uv = [(k % 7) as f32 / 6.0 * wide / 8.0, -runs[k / 7] / 16.0] }
        debug_assert!(each >= 1);
        let mut foam = Builder::new();
        for i in 0..if crate::low() { 6 } else { 16 } { let t = 0.55 + 0.45 * hash(i, 1, 2652); let (q, _) = line[(t * 26.0) as usize]; let s = 1.0 + 2.2 * t * hash(i, 2, 2652); lump(foam.mesh(Surface::Snow), q + side * (hash(i, 3, 2652) - 0.5) * wide * 2.2, v(s, s, s * 1.3), Quat::IDENTITY, 6, |_| 1.0) }
        p.falls.push((m, foam.finish().parts.remove(0).1));
    }

    // flags for the wind to read, strung across the well from pole to pole
    let poles: Vec<Vec3> = (0..6).map(|i| { let a = i as f32 / 6.0 * TAU + 0.52; pole(&mut b, v(a.cos() * 18.6, a.sin() * 18.6, 0.0), 7.4) }).collect();
    let colours = [Surface::Snow, Surface::Gold, Surface::Frame, Surface::Terracotta];
    for i in 0..6 { bunting(&mut small, poles[i], poles[(i + 1) % 6], &colours) }
    for i in 0..3 { bunting(&mut small, poles[i], poles[i + 3], &colours) }
    // prayer wheels along the way to the bell, lamps, guardians, trees
    for i in 0..7 {
        let c = v(19.6 + 2.1 * i as f32, 3.4, 0.0);
        b.boxr(Surface::Terracotta, c + Vec3::Z * 0.4, v(0.3, 0.3, 0.8), Quat::IDENTITY);
        lathe(small.mesh(Surface::Gold), Mat4::from_translation(c + Vec3::Z * 0.85), &[(0.001, 0.0), (0.5, 0.0), (0.56, 0.1), (0.5, 0.2), (0.5, 1.0), (0.56, 1.1), (0.5, 1.2), (0.12, 1.3), (0.10, 1.6)], 12, false);
        for z in [1.25f32, 1.6] { lathe(small.mesh(Surface::Terracotta), Mat4::from_translation(c), &[(0.51, z - 0.07), (0.53, z), (0.51, z + 0.07)], 12, false) }
    }
    b.boxr(Surface::Shutter, v(25.9, 3.4, 2.75), v(15.4, 1.5, 0.14), Quat::from_rotation_x(0.12));
    for x in [18.6f32, 33.2] { b.boxr(Surface::Timber, v(x, 3.4, 1.35), v(0.22, 0.22, 2.7), Quat::IDENTITY) }
    guardian(&mut b, v(-7.5, 21.5, 0.0), 0.0, 1.0);
    guardian(&mut b, v(7.5, 21.5, 0.0), 0.0, 1.0);
    for (x, y) in [(3.4f32, -22.0f32), (-3.4, -29.0), (-22.0, 2.8), (-29.0, -2.8), (36.0, 5.5)] { lamp(&mut b, v(x, y, 0.0), 2.7) }
    for (i, (x, y, h)) in [(-24.0f32, 32.0f32, 9.0f32), (26.0, 30.0, 10.0), (-26.0, -24.0, 8.5), (-13.0, -40.0, 9.5), (16.0, -42.0, 8.0), (44.0, -14.0, 7.5), (-36.0, 22.0, 7.0), (32.0, 18.0, 6.5)].into_iter().enumerate() { tree(&mut b, &mut own[1], v(x, y, -0.1), h, i as i32) }
    // a lookout in the south: boards out over nothing, a gate of red wood on them
    for i in 0..22 { b.boxr(Surface::Door, v(0.0, -34.0 - 1.35 * i as f32, 0.10), v(3.4, 1.3, 0.16), Quat::IDENTITY) }
    for y in [-52.0f32, -62.0] { for s in [-1.0f32, 1.0] { b.boxr(Surface::Terracotta, v(s * 1.75, y, -1.2), v(0.3, 0.3, 4.6), Quat::IDENTITY) } }
    for s in [-1.0f32, 1.0] {
        b.boxr(Surface::Terracotta, v(s * 2.5, -48.0, 2.6), v(0.44, 0.44, 5.6), Quat::from_rotation_y(-s * 0.05));
        rope(&mut b, &[v(s * 1.75, -52.0, 1.1), v(s * 1.75, -57.0, 0.85), v(s * 1.75, -62.0, 1.1)], 0.045);
    }
    let bar: Vec<Vec3> = (0..=10).map(|i| { let u = i as f32 / 5.0 - 1.0; v(u * 4.0, -48.0, 5.5 + 0.6 * u.abs().powi(3)) }).collect();
    tube(b.mesh(Surface::Terracotta), &bar, |_| 0.30, 8);
    b.boxr(Surface::Terracotta, v(0.0, -48.0, 4.4), v(5.6, 0.3, 0.34), Quat::IDENTITY);
    plate(&mut small, Surface::Gold, v(0.0, -48.25, 4.95), 0.42, Quat::IDENTITY, 0.12);
    // cushions round a mat, for sitting and saying nothing
    for i in 0..9 { let a = i as f32 / 9.0 * TAU; lump(small.mesh([Surface::Terracotta, Surface::Snow, Surface::Gold][i % 3]), v(-27.0 + a.cos() * 3.6, 12.0 + a.sin() * 3.6, 0.14), v(0.55, 0.55, 0.2), Quat::IDENTITY, 7, |_| 1.0) }
    lathe(small.mesh(Surface::Frame), Mat4::from_translation(v(-27.0, 12.0, 0.0)), &[(4.6, -0.02), (4.6, 0.05), (0.001, 0.05)], 22, false);
    // tufts and flowers
    for i in 0..if crate::low() { 420 } else { 1800 } {
        let (a, r) = (hash(i, 1, 2660) * TAU, 19.0 + 40.0 * hash(i, 2, 2660).sqrt());
        let q = v(a.cos() * r, a.sin() * r, 0.0);
        if r > rim(a) * 0.90 || q.truncate().distance(Vec2::new(0.0, 40.0)) < 20.5 || q.x.abs() < 3.4 && q.y < 0.0 || q.y.abs() < 5.0 && q.x.abs() > 17.0 || q.truncate().distance(Vec2::new(31.0, -27.0)) < 9.0 || q.x < -33.0 { continue }
        if i % 3 == 0 { blossom(&mut small, q + Vec3::Z * 0.28, 0.15, i as usize % 3) }
        for j in 0..3 { let e = j as f32 * 2.1 + i as f32; plume(&mut small, Surface::Leaf, q, v(e.cos() * 0.4, e.sin() * 0.4, 1.0).normalize(), v(-e.sin(), e.cos(), 0.0), 0.5 + 0.4 * hash(i, j + 4, 2660), 0.05, 0.12) }
    }
    // the hermits' rocks: a shrine on one, a nest on the other, a bridge to each
    let (c, _) = ISLETS[0];
    perch(&mut b, Mat4::from_rotation_translation(Quat::from_rotation_z(1.2), c + v(-3.0, 1.0, 0.25)), 5.4, 5.0, false, true);
    lathe(small.mesh(Surface::Gold), Mat4::from_translation(c + v(-3.0, 1.0, 0.5)), &[(0.9, 0.0), (0.8, 0.4), (0.4, 0.6), (0.36, 1.1), (0.75, 1.5), (0.001, 1.9)], 12, false);
    tree(&mut b, &mut own[1], c + v(4.0, 7.0, 0.0), 6.5, 21);
    let (c, _) = ISLETS[1];
    lathe(b.mesh(Surface::Thatch), Mat4::from_translation(c + v(2.0, 2.0, 0.0)), &[(3.6, -0.3), (4.3, 0.6), (4.5, 1.3), (4.0, 1.7), (2.8, 0.9), (0.001, 0.5)], 22, false);
    for (x, y) in [(1.2f32, 1.6f32), (2.9, 2.6)] { lump(small.mesh(Surface::Frame), c + v(x, y, 1.3), v(0.75, 0.75, 1.0), Quat::from_rotation_y(0.2), 9, |_| 1.0) }
    tree(&mut b, &mut own[1], c + v(-4.0, 6.0, 0.0), 7.0, 22);
    for i in 0..5 { let a = i as f32 * 1.3; glow(&mut small, ISLETS[i % 2].0 + v(a.cos() * 9.0, a.sin() * 9.0, 0.5), v(0.18, 0.18, 0.24)) }
    stand(&mut p, b);
    p.add(small.finish(), Mat4::IDENTITY, false);
    for (c, r) in ISLETS {
        let d = (c.truncate()).normalize();
        let a = d.y.atan2(d.x).rem_euclid(TAU);
        rope_bridge(&mut p, (d * (rim(a) - 2.0)).extend(0.12), (c.truncate() - d * (r - 1.5)).extend(c.z + 0.12), 0.10);
    }
    (p, own)
}
