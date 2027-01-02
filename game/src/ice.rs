//! The ice out on the North Sea (Jacob, Jan 2, 2027: "Go ahead and add more ice in that ocean"): pack in fields with open leads through it, and bergs
//! as big as castles. What's where is worked out from the place alone, so it's always the same; only what's near the captain's there. Small ice is
//! shouldered aside by a hull; a berg's solid, and a helmsman has to go round. (What lies close about each isle is `north::floes`.)

use crate::isles::{sea_of, ISLES};
use crate::land::{fbm, hash, smooth};
use crate::play::Play;
use crate::ship::{plan, Ship};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_assets::ModelFile;
use hearth_game::{Hidden, Model};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_render::{Material, Renderer};
use hearth_world::{Entity, Time, Transform, World};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::OnceLock;

const NAMES: [&str; 5] = ["berg", "berg2", "berg3", "floe", "floe2"];
/// A square of sea for floes, and one for bergs.
const PACK: f32 = 150.0;
const BERG: f32 = 620.0;

/// A piece of it: which model, where, how big (across, and up), how it's turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub kind: usize,
    pub at: Vec2,
    pub size: Vec2,
    pub yaw: f32,
}

/// How cold the sea is at a place: 0 where there's never ice, 1 in the middle of the North Sea.
fn cold(p: Vec2) -> f32 {
    if sea_of(p) != 3 { return 0.0 }
    smooth(15200.0, 17600.0, p.y) * (1.0 - crate::weather::belt(p)) * (1.0 - crate::weather::wild(p))
}

/// Whether it's kept open there: about the isles and straight out from their piers, and where the Meridian goes. `r`: how wide the piece is.
fn open(p: Vec2, r: f32, berg: bool) -> bool {
    let call = crate::meridian::STOPS[3].1;
    if p.distance(call) < 760.0 + r || (p.x - call.x).abs() < 340.0 + r && p.y < call.y { return true }
    ISLES.iter().filter(|i| i.home.y > 13200.0).any(|i| {
        let out = p - (i.at() + i.pier.0);
        p.distance(i.middle()) < i.span() * 0.5 + if berg { 420.0 } else { 120.0 } + r || (-20.0..if berg { 1500.0 } else { 760.0 }).contains(&out.dot(i.pier.1)) && out.perp_dot(i.pier.1).abs() < if berg { 150.0 } else { 46.0 } + r
    })
}

/// The berg of one square, if it has one.
fn berg(x: i32, y: i32) -> Option<Piece> {
    let h = |k: i32| hash(x, y * 31 + k, 7700);
    let high = 16.0 + 52.0 * h(3).powf(1.8);
    let across = high * (1.0 + 0.7 * h(4));
    let at = (Vec2::new(x as f32, y as f32) + 0.5 + (Vec2::new(h(1), h(2)) - 0.5) * 0.66) * BERG;
    (h(5) < 0.72 * cold(at) && !open(at, across * 1.5, true)).then(|| Piece { kind: (h(6) * 2.99) as usize, at, size: Vec2::new(across, high), yaw: h(7) * TAU })
}

/// The bergs within so far of a place.
pub fn bergs(p: Vec2, far: f32) -> Vec<Piece> {
    let n = (far / BERG).ceil() as i32 + 1;
    let c = (p / BERG).floor().as_ivec2();
    (-n..=n).flat_map(|y| (-n..=n).map(move |x| (x, y))).filter_map(|(x, y)| berg(c.x + x, c.y + y)).filter(|b| b.at.distance(p) < far).collect()
}

/// The floes of one square: many where the pack is, a few where it isn't.
fn floes(x: i32, y: i32, near: &[Piece], out: &mut Vec<Piece>) {
    let mid = (Vec2::new(x as f32, y as f32) + 0.5) * PACK;
    let cold = cold(mid);
    if cold < 0.05 { return }
    // (fields a mile or so across, and winding leads between)
    let field = smooth(0.42, 0.62, fbm(mid / 900.0, 7710)) * smooth(0.03, 0.09, (fbm(mid / 620.0, 7711) - 0.5).abs());
    let n = (cold * (5.0 + 25.0 * field) + hash(x, y, 7712)) as i32;
    let from = out.len();
    for k in 0..n * 2 {
        if out.len() - from >= n as usize { break }
        let h = |j: i32| hash(x * 7 + k, y * 13 + j, 7713);
        let u = k as f32 / (n * 2) as f32;
        let size = if field > 0.3 && u < 0.10 { 17.0 + 15.0 * h(3) } else if u < 0.35 { 7.0 + 8.0 * h(3) } else { 1.8 + 4.6 * h(3) };
        let at = mid + (Vec2::new(h(1), h(2)) - 0.5) * PACK;
        if open(at, size, false) || out[from..].iter().any(|o| o.at.distance(at) < (o.size.x + size) * 0.95) || near.iter().any(|b| b.at.distance(at) < b.size.x * 1.25 + size) { continue }
        out.push(Piece { kind: 3 + (h(4) * 1.99) as usize, at, size: Vec2::new(size, (3.0 + 0.5 * size).min(13.0)), yaw: h(5) * TAU });
    }
}

/// Whether a place is on a berg, as a hull finds it (rounder than it is, so there's nowhere in it to be caught).
pub fn under(w: &World, p: Vec2) -> bool {
    w.resource::<Drift>().is_some_and(|d| d.bergs.iter().any(|b| b.at.distance(p) < b.wide()))
}
/// Whether there's a berg close by.
pub fn by(w: &World, p: Vec2) -> bool {
    w.resource::<Drift>().is_some_and(|d| d.bergs.iter().any(|b| b.at.distance(p) < b.wide() + 110.0))
}
impl Piece {
    /// Half how wide a hull finds it.
    pub fn wide(&self) -> f32 { self.size.x * [1.10, 1.42, 1.06, 1.0, 1.0][self.kind] }
}

/// How far out it's there: floes, bergs.
fn reach() -> (f32, f32) {
    if crate::low() { (620.0, 2600.0) } else { (980.0, 4600.0) }
}

/// What's solid of each berg: the laptop's model, its own size.
type Solid = (Vec<Vec3>, Vec<[u32; 3]>);
fn solids() -> &'static [Solid] {
    static ALL: OnceLock<Vec<Solid>> = OnceLock::new();
    ALL.get_or_init(|| {
        let file = hearth_assets::load(&crate::body::data("bergs_low.glb")).expect("bergs_low.glb");
        NAMES[..3].iter().map(|name| {
            let mut out = Solid::default();
            for n in file.nodes.iter().filter(|n| n.name == format!("{name}_far")) {
                for (m, _) in n.mesh.iter().flat_map(|m| &file.meshes[*m].parts) {
                    let base = out.0.len() as u32;
                    out.0.extend(m.vertices.iter().map(|v| ModelFile::UP_FIX * Vec3::from(v.pos)));
                    out.1.extend(m.indices.chunks_exact(3).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).map(|t| [base + t[0], base + t[1], base + t[2]]));
                }
            }
            out
        }).collect()
    })
}

/// What's there just now.
#[derive(Default)]
pub struct Drift {
    /// The square the captain was in when it was last worked out.
    cell: Option<(i32, i32)>,
    pub floes: Vec<Piece>,
    pub bergs: Vec<Piece>,
    /// What's solid, by which berg it is.
    solid: HashMap<(i32, i32), Entity>,
    /// Each model near to and far off, and whatever's been drawn with them: a piece of each, as many as have been wanted at once.
    models: Vec<[Option<(hearth_render::MeshId, Material)>; 2]>,
    pool: HashMap<(usize, usize), Vec<Entity>>,
    shown: Vec<(Entity, usize)>,
}

pub fn ready(w: &mut World) {
    w.insert_resource(Drift::default());
}

pub fn dress(w: &mut World, r: &mut Renderer) -> Result<(), String> {
    let low = crate::low();
    let (up, notes) = hearth_game::models::upload(r, hearth_assets::load(&crate::body::data(if low { "bergs_low.glb" } else { "bergs.glb" }))?);
    for n in notes { eprintln!("bergs: {n}") }
    let parts = up.parts_with_nodes();
    let models = NAMES.iter().enumerate().map(|(k, name)| ["near", "far"].map(|how| {
        let (m, ..) = parts.iter().find(|(.., n)| up.file.nodes[*n].name == format!("{name}_{how}"))?;
        let c = m.material.color;
        let b = if low { 0.92 } else { 1.18 } * if k < 3 { 0.94 } else { 1.0 };
        Some((m.mesh, Material { color: [c[0] * b, c[1] * b * 1.07, c[2] * b * 1.11, 1.0], emissive: [0.03, 0.05, 0.06], no_shadow: k > 2, ..m.material }))
    })).collect();
    if let Some(d) = w.resource_mut::<Drift>() { (d.models, d.cell) = (models, None) }
    Ok(())
}

fn stood(b: &Piece, up: f32, lean: Quat) -> Transform {
    Transform { translation: b.at.extend(up), rotation: Quat::from_rotation_z(b.yaw) * lean * ModelFile::UP_FIX, scale: ModelFile::UP_FIX.inverse().mul_vec3(b.size.xxy()).abs() }
}
use glam::Vec2Swizzles;

pub fn system(w: &mut World) {
    let Some(c) = w.resource::<Play>().map(|p| p.captain) else { return };
    let me = crate::meridian::captain(w, c).unwrap_or_else(|| crate::colossus::captain(w, c)).truncate();
    let Some(mut d) = w.remove_resource::<Drift>() else { return };
    let cell = ((me.x / 75.0).floor() as i32, (me.y / 75.0).floor() as i32);
    let any = me.y > 9000.0;
    if any && d.cell != Some(cell) || !any && d.cell.is_some() {
        d.cell = any.then_some(cell);
        let (near, far) = reach();
        d.bergs = if any { bergs(me, far) } else { vec![] };
        d.floes.clear();
        if any {
            let (n, c) = ((near / PACK).ceil() as i32, (me / PACK).floor().as_ivec2());
            let about: Vec<Piece> = d.bergs.iter().filter(|b| b.at.distance(me) < near + 300.0).copied().collect();
            for y in -n..=n { for x in -n..=n { if Vec2::new(x as f32, y as f32).length() * PACK < near { floes(c.x + x, c.y + y, &about, &mut d.floes) } } }
        }
        // what's solid: the bergs a ship or a swimmer could come to
        let want: HashMap<(i32, i32), Piece> = d.bergs.iter().filter(|b| b.at.distance(me) < 620.0).map(|b| ((b.at.x as i32, b.at.y as i32), *b)).collect();
        d.solid.retain(|k, e| want.contains_key(k) || { w.despawn(*e); false });
        for (k, b) in want {
            d.solid.entry(k).or_insert_with(|| {
                let (points, faces) = &solids()[b.kind];
                let t = Mat4::from_scale_rotation_translation(b.size.xxy(), Quat::from_rotation_z(b.yaw), Vec3::ZERO);
                let e = w.spawn_named("Iceberg", Transform::at(b.at.extend(0.0)));
                w.insert(e, Body::Fixed);
                w.insert(e, Shape::new(ShapeKind::Mesh { vertices: points.iter().map(|p| t.transform_point3(*p)).collect(), triangles: faces.clone() }));
                e
            });
        }
        // and each piece given something to be drawn with
        if !d.models.is_empty() {
            let mut used: HashMap<(usize, usize), usize> = HashMap::new();
            d.shown.clear();
            for (n, b) in d.bergs.iter().chain(&d.floes).enumerate() {
                let lod = usize::from(crate::low() || b.at.distance(me) > if b.kind < 3 { 14.0 * b.size.y } else { 60.0 });
                let Some((mesh, material)) = d.models[b.kind][lod] else { continue };
                let k = used.entry((b.kind, lod)).or_insert(0);
                let all = d.pool.entry((b.kind, lod)).or_default();
                if *k == all.len() { let e = w.spawn_named("Ice", Transform::default()); w.insert(e, Model { mesh, material }); all.push(e) }
                let e = all[*k];
                *k += 1;
                w.remove::<Hidden>(e);
                let t = stood(b, if b.kind < 3 { 0.0 } else { -0.06 }, Quat::IDENTITY);
                if let Some(x) = w.get_mut::<Transform>(e) { *x = t }
                d.shown.push((e, n));
            }
            for (k, all) in &d.pool { for &e in &all[used.get(k).copied().unwrap_or(0)..] { if !w.has::<Hidden>(e) { w.insert(e, Hidden) } } }
        }
    }
    // near to, floes lift and lean with the sea, and a hull shoulders them aside
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    let hull = w.resource::<Ship>().and_then(|s| s.helm.as_ref().map(|h| (h.at, h.yaw, s.design.hull()))).map(|(at, yaw, h)| (at, Quat::from_rotation_z(-yaw), plan(h).long * 0.5, plan(h).side()));
    let first = d.bergs.len();
    for &(e, n) in &d.shown {
        if n < first { continue }
        let mut b = d.floes[n - first];
        if b.at.distance(me) > 170.0 { continue }
        if let Some((at, turn, long, side)) = hull {
            let q = (turn * (b.at - at).extend(0.0)).truncate();
            // (as if she were an egg a bit bigger than she is, and the floe's pushed out to its edge)
            let (rx, ry) = (side + 1.2 + b.size.x, long + 2.0 + b.size.x);
            let k = (q / Vec2::new(rx, ry)).length();
            if k < 1.0 { let s = if q.x < 0.0 { -1.0 } else { 1.0 }; let x = rx * (1.0 - (q.y / ry).powi(2)).max(0.0).sqrt(); b.at = at + (turn.inverse() * Vec3::new(s * x, q.y, 0.0)).truncate(); b.yaw += 0.5 * s * (1.0 - k) }
        }
        let f = 1.0 / (1.0 + 0.10 * b.size.x);
        let up = crate::sea::rise(w, b.at) * f.min(0.8) - 0.06;
        let lean = Quat::from_rotation_x(0.05 * f * (t * 0.8 + b.at.x).sin()) * Quat::from_rotation_y(0.05 * f * (t * 0.7 + b.at.y).cos());
        let s = stood(&b, up, lean);
        if let Some(x) = w.get_mut::<Transform>(e) { *x = s }
    }
    w.insert_resource(d);
}
