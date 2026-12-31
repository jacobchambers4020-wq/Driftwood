//! What stands on Driftwood: the harbour, village, fort, ships, wreck, rocks, palms and grass (the other isles are in
//! settle.rs), and putting every isle on the graphics card. The buildings, ships and rocks are made by Hearth's own builders.

use crate::isles::Kind;
use crate::craft::Craft;
use crate::land::{fbm, hash, Land, FORT, PASS, VILLAGE};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Building, Pictures, Surface};
use hearth_game::{crag, landmarks, Hidden, Model, MoreInstanced, MoreWater};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_render::water::{Ocean, Water};
use hearth_render::{Instanced, Material, MeshData, Renderer, Vertex};
use hearth_world::{Entity, Transform, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The pier's walk is this high over the sea.
pub const DECK: f32 = 1.75;

#[derive(Default)]
pub struct Place {
    /// Everything built, one mesh for each surface.
    parts: Vec<(Surface, MeshData)>,
    skyline: Vec<(Surface, MeshData)>,
    slim: bool,
    solid: (Vec<Vec3>, Vec<[u32; 3]>),
    pub palms: [Vec<Mat4>; 3],
    pub bushes: Vec<Mat4>,
    /// Boats and ships that ride the waves (on a strong card): each, where it lies, and how long it is.
    pub afloat: Vec<(crate::craft::Craft, Mat4, f32)>,
    /// Broad-leaved trees, and pines.
    pub trees: Vec<Mat4>,
    pub pines: Vec<Mat4>,
    /// A crater's lava: its middle and how far across.
    pub lava: Option<(Vec3, f32)>,
    /// Waterfalls.
    pub falls: Vec<crate::sky::Fall>,
    /// Where you stand when the ferry's let you off, and which way you face (0 north, turning left).
    pub landing: (Vec3, f32),
    /// Where the pier starts and ends (y; it runs south along x = 0).
    pub pier: (f32, f32),
    pub cart: Vec3,
    /// Where nothing's to grow, and no rock's to lie.
    pub clear: Vec<(Vec2, f32)>,
    /// Old bones, on isles whose snow-white is something else (what's made of `Banner` while `bony`).
    pub bones: MeshData,
    pub bony: bool,
    /// Leaves that have turned: each colour, and what has it.
    pub leaves: Vec<([f32; 3], MeshData)>,
}

impl Place {
    /// What's been built so far is what shows of the isle from out at sea.
    pub fn seen(&mut self) {
        self.skyline = self.parts.iter().filter(|(s, _)| !matches!(s, Surface::Iron | Surface::LitGlass | Surface::Door | Surface::Glass | Surface::Frame | Surface::Shutter)).cloned().collect();
    }

    /// Crowns whose leaves have turned (snow for red, gold, terracotta for orange): drawn as leaves close by, plain from afar.
    pub fn turned(&mut self, b: Builder) {
        self.seen_too(&b);
        for (s, mut m) in b.parts {
            let c = match s { Surface::Snow => [1.10, 0.11, 0.045], Surface::Gold => [1.55, 0.86, 0.06], _ => [1.45, 0.42, 0.05] };
            // (sprays standing out of the edge)
            let every = if crate::low() { 7 } else { 3 };
            for i in (0..m.vertices.len()).step_by(every) {
                let h = |k: i32| hash(i as i32, k, 2854);
                let (p, n) = (Vec3::from(m.vertices[i].pos), Vec3::from(m.vertices[i].normal).normalize_or(Vec3::Z));
                let side = n.cross(Vec3::Z).normalize_or(Vec3::X);
                let d = (n + side * (h(1) - 0.5) * 1.6 + Vec3::Z * (h(2) - 0.6)).normalize();
                let w = d.cross(n + Vec3::Z * 0.3).normalize_or(side) * (0.17 + 0.10 * h(3));
                let long = 0.45 + 0.35 * h(4);
                let base = m.vertices.len() as u32;
                for (q, u) in [(p - n * 0.1, [0.0f32, 0.0f32]), (p + d * long * 0.5 + w, [0.1, 0.0]), (p + d * long * 0.5 - w, [0.0, 0.1]), (p + d * long, [0.1, 0.1])] { m.vertices.push(Vertex { pos: q.into(), normal: (n + Vec3::Z * 0.5).normalize().into(), uv: [u[0] + h(5), u[1] + h(6)] }) }
                m.indices.extend([0, 1, 2, 1, 3, 2].map(|k| base + k));
            }
            self.leaves.push((c, m));
        }
    }

    /// And this too, that's to be put up later than the rest.
    pub fn seen_too(&mut self, b: &Builder) {
        for (s, m) in b.parts.iter().filter(|(s, _)| !matches!(s, Surface::Iron | Surface::LitGlass | Surface::Door | Surface::Glass | Surface::Frame | Surface::Shutter)) {
            let i = self.skyline.iter().position(|(k, _)| k == s).unwrap_or_else(|| { self.skyline.push((*s, MeshData::default())); self.skyline.len() - 1 });
            let to = &mut self.skyline[i].1;
            let base = to.vertices.len() as u32;
            to.vertices.extend(m.vertices.iter().copied());
            to.indices.extend(m.indices.iter().map(|k| base + k));
        }
    }

    /// A boat or a ship at the waterline, `long` metres from end to end, its bow along +x. (Solid where it lies, but drawn on
    /// its own, so it can move.)
    pub fn float(&mut self, craft: crate::craft::Craft, at: Mat4, long: f32) {
        self.afloat.push((craft, at, long));
        let (points, faces) = craft.solid(long);
        let base = self.solid.0.len() as u32;
        self.solid.0.extend(points.into_iter().map(|v| at.transform_point3(v)));
        self.solid.1.extend(faces.into_iter().map(|t| t.map(|k| base + k)));
    }

    pub fn add(&mut self, b: Building, at: Mat4, solid: bool) {
        for (s, mut m) in b.parts {
            // (a corner that isn't a number would send rays astray all round it)
            if m.vertices.iter().any(|v| !Vec3::from(v.pos).is_finite()) {
                m.indices = m.indices.chunks_exact(3).filter(|t| t.iter().all(|k| Vec3::from(m.vertices[*k as usize].pos).is_finite())).flatten().copied().collect();
                for v in m.vertices.iter_mut().filter(|v| !Vec3::from(v.pos).is_finite()) { v.pos = [0.0; 3] }
            }
            let bone = self.bony && s == Surface::Banner;
            if bone { self.parts.push((s, std::mem::take(&mut self.bones))) }
            let i = if bone { Some(self.parts.len() - 1) } else { self.parts.iter().position(|(k, _)| *k == s) }.unwrap_or_else(|| { self.parts.push((s, MeshData::default())); self.parts.len() - 1 });
            let to = &mut self.parts[i].1;
            let base = to.vertices.len() as u32;
            to.vertices.extend(m.vertices.iter().map(|v| Vertex { pos: at.transform_point3(v.pos.into()).into(), normal: at.transform_vector3(v.normal.into()).normalize_or(Vec3::Z).into(), uv: v.uv }));
            to.indices.extend(m.indices.iter().map(|k| base + k));
            if bone { self.bones = self.parts.remove(i).1 }
            if !solid || matches!(s, Surface::Leaf | Surface::Bloom | Surface::Awning) || s == Surface::Banner && !bone {
                continue;
            }
            let base = self.solid.0.len() as u32;
            self.solid.0.extend(m.vertices.iter().map(|v| at.transform_point3(v.pos.into())));
            self.solid.1.extend(m.indices.chunks_exact(3).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).map(|t| [base + t[0], base + t[1], base + t[2]]));
        }
    }

    /// The same for one tree among thousands: four sides and no more.
    pub fn stem(&mut self, at: Vec3, r: f32, h: f32) {
        let base = self.solid.0.len() as u32;
        for z in [0.0, h] { for (x, y) in [(-r, -r), (r, -r), (r, r), (-r, r)] { self.solid.0.push(at + Vec3::new(x, y, z)) } }
        for k in 0..4u32 { let j = (k + 1) % 4; self.solid.1.extend([[base + k, base + j, base + j + 4], [base + k, base + j + 4, base + k + 4]]) }
    }

    /// A thin upright post nobody can walk through (a palm's trunk).
    pub fn post(&mut self, at: Vec3, r: f32, h: f32) {
        let mut b = Builder::new();
        b.cyl(Surface::Timber, at, r, h, 6, true);
        let base = self.solid.0.len() as u32;
        let m = &b.parts[0].1;
        self.solid.0.extend(m.vertices.iter().map(|v| Vec3::from(v.pos)));
        self.solid.1.extend(m.indices.chunks_exact(3).map(|t| [base + t[0], base + t[1], base + t[2]]));
    }

    pub fn new(land: &Land) -> Place {
        if land.isle.kind != Kind::Driftwood {
            return crate::settle::settle(land);
        }
        let size = land.isle.size;
        let mut p = Place::default();
        let on = |x: f32, y: f32, yaw: f32| Mat4::from_rotation_translation(Quat::from_rotation_z(yaw), land.on(Vec2::new(x, y)));
        // a house's front looks along -y; turned so it faces the square
        let facing = |x: f32, y: f32| { let d = VILLAGE - Vec2::new(x, y); d.y.atan2(d.x) + FRAC_PI_2 };

        // the village
        for (i, (x, y, w, d)) in [(-18.0f32, -104.0f32, 8.5f32, 8.0f32), (-20.0, -86.0, 9.5, 8.5), (19.0, -103.0, 9.0, 8.0), (20.0, -84.0, 10.0, 9.0), (-13.0, -70.0, 8.0, 7.5)].into_iter().enumerate() {
            p.add(landmarks::island_house(w, d, 11 + i as u64 * 29), on(x, y, facing(x, y)), true);
        }
        let mut well = Builder::new();
        let c = land.on(VILLAGE + Vec2::new(5.5, 2.0));
        well.cyl(Surface::Stone, c - Vec3::Z * 0.3, 1.15, 1.15, 14, false);
        well.cyl(Surface::Stone, c - Vec3::Z * 0.3, 1.35, 0.55, 14, true);
        well.cyl(Surface::Glass, c - Vec3::Z * 0.3, 1.12, 0.95, 14, true);
        for s in [-1.0f32, 1.0] {
            well.boxa(Surface::Timber, c + Vec3::new(s * 1.2 - 0.08, -0.08, 0.0), c + Vec3::new(s * 1.2 + 0.08, 0.08, 2.5));
        }
        well.boxa(Surface::Timber, c + Vec3::new(-1.3, -0.06, 2.05), c + Vec3::new(1.3, 0.06, 2.17));
        for s in [-1.0f32, 1.0] {
            well.boxr(Surface::Thatch, c + Vec3::new(0.0, s * 0.62, 2.62), Vec3::new(3.2, 1.55, 0.14), Quat::from_rotation_x(-s * 0.62));
        }
        p.add(well.finish(), Mat4::IDENTITY, true);

        // the harbour: a long pier from the beach, a landing across its end, crates and barrels
        let start = (0..200).map(|k| -110.0 - k as f32 * 0.5).find(|&y| land.at(Vec2::new(0.0, y)) < DECK - 0.12).unwrap_or(-140.0) + 1.5;
        let end = start - 62.0;
        p.pier = (start, end);
        p.landing = (Vec3::new(0.0, start - 30.0, DECK), 0.0);
        let mut pier = Builder::new();
        let mut plank = |y: f32, x0: f32, x1: f32| {
            let k = hash((y * 7.0) as i32, x0 as i32, 5);
            pier.boxa(Surface::Timber, Vec3::new(x0 - k * 0.12, y - 0.215, DECK - 0.13), Vec3::new(x1 + k * 0.10, y + 0.215, DECK - 0.012 * k));
        };
        let mut y = start;
        while y > end {
            plank(y, -2.0, 2.0);
            y -= 0.45;
        }
        let mut y = end + 6.0;
        while y > end {
            plank(y, -13.0, -2.1);
            plank(y, 2.1, 13.0);
            y -= 0.45;
        }
        let mut y = start - 3.0;
        while y > end - 0.5 {
            for x in [-1.95f32, 1.95] {
                pier.cyl(Surface::Timber, Vec3::new(x, y, -9.0), 0.17, 9.0 + DECK + 0.75, 8, true);
            }
            pier.boxa(Surface::Timber, Vec3::new(-2.0, y - 0.12, DECK - 0.40), Vec3::new(2.0, y + 0.12, DECK - 0.13));
            y -= 5.5;
        }
        for x in [-12.8f32, -7.5, 7.5, 12.8] {
            for y in [end + 0.2, end + 5.9] {
                pier.cyl(Surface::Timber, Vec3::new(x, y, -9.0), 0.17, 9.0 + DECK + 0.6, 8, true);
            }
        }
        for (k, (x, y, s)) in [(-11.2f32, 3.6f32, 1.1f32), (-10.0, 4.3, 0.8), (-11.0, 4.9, 0.75), (10.6, 3.2, 1.0), (11.4, 4.6, 0.9), (1.35, 20.0, 0.75), (-1.4, 34.0, 0.8)].into_iter().enumerate() {
            let c = Vec3::new(x, end + y, DECK + s / 2.0);
            let q = Quat::from_rotation_z(k as f32 * 0.7);
            pier.boxr(Surface::Door, c, Vec3::splat(s), q);
            for e in [-1.0f32, 1.0] {
                pier.boxr(Surface::Timber, c + Vec3::Z * e * s * 0.44, Vec3::new(s * 1.04, s * 1.04, s * 0.12), q);
            }
        }
        for (x, y) in [(-9.0f32, 2.4f32), (-8.2, 2.9), (9.3, 4.4), (1.5, 41.0), (-1.5, 12.0)] {
            let c = Vec3::new(x, end + y, DECK);
            pier.cyl(Surface::Door, c, 0.34, 0.92, 12, true);
            for z in [0.12f32, 0.68] {
                pier.cyl(Surface::Iron, c + Vec3::Z * z, 0.355, 0.07, 12, false);
            }
        }
        p.add(pier.finish(), Mat4::IDENTITY, true);
        // (the pier's west side is kept clear for the captain's own ship)
        // ships: the Rose of Brine alongside the landing, fishing boats, a wreck on the east beach
        p.float(Craft::Galleon(1), Mat4::from_translation(Vec3::new(0.0, end - 6.6, 0.0)), 36.0);
        for (k, (x, y, yaw)) in [(6.0f32, 30.0f32, 1.75f32), (17.5, 11.0, 0.5)].into_iter().enumerate() {
            p.float(Craft::Smack(k), Mat4::from_rotation_translation(Quat::from_rotation_z(yaw), Vec3::new(x, end + y, 0.0)), 7.0);
        }
        let mut shore = Vec2::new(0.94, -0.34).normalize() * 100.0;
        while land.at(shore) > 0.0 {
            shore += shore.normalize();
        }
        p.add(landmarks::wreck(5, 24.0), Mat4::from_rotation_translation(Quat::from_rotation_z(2.3), shore.extend(0.2)), true);
        // fishing huts by the beach
        for (x, y, yaw, s) in [(-44.0f32, -112.0f32, 0.35f32, 4u64), (42.0, -112.0, -0.4, 9)] {
            p.add(landmarks::stilt_hut(6.5, 6.0, s), on(x, y, yaw), true);
        }

        // the Marine fort on its hill, its gate to the south
        p.add(landmarks::island_fort(3, 0.42), on(FORT.x, FORT.y, 0.0), true);

        crate::settle::village(&mut p, land, VILLAGE, 13.0);
        p.seen();

        // the broken cart in Red Pass
        p.cart = land.on(PASS + Vec2::new(3.4, 1.5));
        p.add(cart(), Mat4::from_rotation_translation(Quat::from_rotation_z(0.7) * Quat::from_rotation_y(0.38), p.cart + Vec3::Z * 0.42), true);

        let mut loose = Builder::new();
        for (x, y, turn) in [(1.9f32, 3.0f32, 0.5f32), (5.6, 3.4, 1.2), (5.2, -0.6, 2.0)] {
            let c = land.on(PASS + Vec2::new(x, y));
            loose.boxr(Surface::Door, c + Vec3::Z * 0.20, Vec3::new(0.62, 0.52, 0.48), Quat::from_rotation_z(turn) * Quat::from_rotation_x(0.10));
        }
        p.add(loose.finish(), Mat4::IDENTITY, true);

        // rocks: in the shallows, at the mountains' feet, and standing over the pass
        let mut rocks = Builder::new();
        let mut seed = 77u64;
        let mut rock = |x: f32, y: f32, s: Vec3| {
            // (sat down to the lowest ground under it, so none of it hangs over a slope)
            let low = (0..8).map(|k| land.at(Vec2::new(x, y) + Vec2::from_angle(k as f32 * TAU / 8.0) * s.x * 1.15)).fold(f32::MAX, f32::min);
            crag::crag(&mut rocks, Surface::Rock, &mut seed, Vec3::new(x, y, low + s.z * 0.42), s)
        };
        for (x, y, a, b, h) in [(-11.0f32, 58.0f32, 3.2f32, 2.6f32, 4.6f32), (12.5, 66.0, 3.6, 2.8, 5.4), (-12.0, 72.0, 2.6, 3.0, 3.6), (11.0, 52.0, 2.2, 2.0, 2.8), (-9.0, 84.0, 2.4, 2.0, 3.0), (14.0, 82.0, 2.6, 2.2, 3.4)] {
            rock(x, y, Vec3::new(a, b, h));
        }
        for i in 0..900 {
            let q = (Vec2::new(hash(i, 1, 90), hash(i, 2, 90)) - 0.5) * size * 0.86;
            let (d, k) = (land.inland(q), hash(i, 3, 90));
            let shallows = (-20.0..-3.0).contains(&d) && k < 0.20 && q.x.abs() > 24.0;
            let foot = land.slope(q).length() > 0.5 && k < 0.30;
            if (shallows || foot) && land.plot(q) > 6.0 && land.road(q).0 > 6.0 {
                let s = 0.6 + hash(i, 4, 90) * if shallows { 2.2 } else { 1.7 };
                rock(q.x, q.y, Vec3::new(s, s * 0.8, s * (0.7 + 0.5 * k)));
            }
        }
        p.add(rocks.finish(), Mat4::IDENTITY, true);

        // palms along the beaches and round the houses; bushes inland
        for i in 0..1500 {
            let q = (Vec2::new(hash(i, 1, 30), hash(i, 2, 30)) - 0.5) * size * 0.8;
            let (d, h, k) = (land.inland(q), land.at(q), hash(i, 3, 30));
            if d < 5.0 || land.road(q).0 < 4.0 || land.plot(q) < 1.0 || land.slope(q).length() > 0.6 || h > 20.0 {
                continue;
            }
            let at = land.on(q);
            let turn = Quat::from_rotation_z(k * 97.0);
            if k < 0.36 * (1.0 - ((d - 14.0) / 60.0).clamp(0.0, 0.85)) * (0.5 + fbm(q / 20.0, 31)) {
                let tall = 6.5 + hash(i, 4, 30) * 5.0;
                p.palms[i as usize % 3].push(Mat4::from_scale_rotation_translation(Vec3::splat(tall), turn, at - Vec3::Z * 0.2));
                p.post(at - Vec3::Z * 0.3, 0.24, 3.5);
            } else if k > 0.55 && d > 14.0 {
                p.bushes.push(Mat4::from_scale_rotation_translation(Vec3::splat(0.7 + hash(i, 5, 30) * 0.9), turn, at - Vec3::Z * 0.12));
            }
        }
        for (x, y) in [(-9.0f32, -108.0f32), (9.5, -110.0), (-24.0, -96.0), (26.0, -94.0), (12.0, -72.0)] {
            let at = land.on(Vec2::new(x, y));
            p.palms[(x as i32).unsigned_abs() as usize % 3].push(Mat4::from_scale_rotation_translation(Vec3::splat(8.0), Quat::from_rotation_z(x), at - Vec3::Z * 0.2));
            p.post(at - Vec3::Z * 0.3, 0.24, 3.5);
        }
        crate::camps::build(&mut p, land);
        crate::wilds::build(&mut p, land);
        p
    }

    /// The solid world: the ground and everything built on it.
    pub fn solid(&self, w: &mut World, land: &Land) {
        let n = land.isle.grid() as u32;
        let at = Transform::at(land.isle.middle().extend(0.0));
        let g = w.spawn_named("Ground", at);
        w.insert(g, Body::Fixed);
        w.insert(g, Shape::new(ShapeKind::Heights { columns: n, rows: n, heights: land.heights.clone(), size: Vec2::splat(land.isle.span()) }));
        if !self.slim {
            solid(w, land.isle, self.solid.clone());
        }
    }

    /// Only what's needed of an isle you're not on: its skyline and its pier. (A small laptop hasn't the memory for them all.)
    pub fn slimmed(self) -> Place {
        if std::env::var_os("DRIFTWOOD_WEIGH").is_some() { println!("slim {:?}: {} of {} thousand triangles seen from afar", self.landing.0.truncate(), self.skyline.iter().map(|m| m.1.indices.len()).sum::<usize>() / 3000, self.parts.iter().map(|m| m.1.indices.len()).sum::<usize>() / 3000) }
        Place { skyline: self.skyline, pier: self.pier, landing: self.landing, slim: true, ..Place::default() }
    }

    /// Something solid that's drawn some other way.
    pub fn stone(&mut self, m: &MeshData) {
        let base = self.solid.0.len() as u32;
        self.solid.0.extend(m.vertices.iter().map(|v| Vec3::from(v.pos)));
        self.solid.1.extend(m.indices.chunks_exact(3).map(|t| [base + t[0], base + t[1], base + t[2]]));
    }

    /// All that's solid of it.
    pub fn solid_parts(&self) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        self.solid.clone()
    }

    pub fn solids(&self) -> usize {
        self.solid.1.len()
    }

    pub fn triangles(&self) -> usize {
        self.parts.iter().map(|(_, m)| m.indices.len() / 3).sum()
    }
}

/// Something to be put on the card in its turn: its name, its shape, and its surface or what it's made of.
type Later = (String, MeshData, Result<Surface, Material>);

/// The slow parts of drawing an isle, worked out beforehand (on the side, if there's time).
struct Ready {
    picture: (Vec<u8>, u32, u32),
    /// The same, on the card already.
    sent: Option<hearth_render::ReadyTexture>,
    /// The ground (and the cliffs) and what's built, in pieces.
    ground: [Vec<MeshData>; 2],
    parts: Vec<(Surface, MeshData)>,
    grass: Vec<Mat4>,
    little: Vec<Vec<Mat4>>,
    shore: Option<crate::sea::Shore>,
    /// The models of the ships and boats that lie there.
    craft: crate::craft::Waiting,
}

impl Ready {
    fn new(land: &Land, p: &Place, n: usize, sender: Option<hearth_render::Uploader>) -> Ready {
        let low = crate::low();
        let isle = land.isle;
        let at = isle.at().extend(0.0);
        let picture = painted(n).filter(|_| low).unwrap_or_else(|| {
            let fine = if low { 1024 } else if isle.wild().is_some() { 4096 } else if n == 0 || n == crate::sky::SKY { 3072 } else { 2048 };
            (land.picture(fine), fine as u32, fine as u32)
        });
        let on_the_side = sender.is_some();
        let sent = sender.and_then(|s| s.texture(&picture.0, picture.1, picture.2, None).ok());
        let (flat, steep) = land.mesh(if low { ((isle.span() / 4.0) as usize).min(isle.grid()) } else { isle.grid() }, low);
        let ground = [flat, steep].map(|m| pieces(&m, (isle.span() / 14.0).max(62.0)));
        // (in pieces on a small card, so what's behind you or behind the hill costs nothing)
        let parts = p.parts.iter().flat_map(|(kind, m)| pieces(m, (isle.size / 6.0).max(70.0)).into_iter().map(move |m| (*kind, m))).collect();
        // grass: tufts where the ground is green, thickest off the paths
        let mut tufts = Vec::new();
        let across = isle.size * if isle.kind == Kind::Peaks { 0.86 } else if crate::outer::ours(isle.kind) { 0.90 } else { 0.72 };
        let tries = ((if low { 110_000.0 } else { 300_000.0 }) * (across / 317.0).powi(2)) as i32;
        let most = if isle.kind == Kind::Cinder { 9.0 } else if isle.kind == Kind::Driftwood { 24.0 } else if isle.kind == Kind::Sawtooth { 7.0 } else if isle.kind == Kind::Ribs { 0.0 } else if isle.kind == Kind::Shellback { 6.0 } else if isle.kind == Kind::Cutlass { 16.0 } else if isle.kind == Kind::Brine { 30.0 } else { 90.0 };
        for i in 0..if isle.kind == Kind::Concord { 0 } else { tries.min(if low { 260_000 } else { 800_000 }) } {
            let q = (Vec2::new(hash(i, 1, 50), hash(i, 2, 50)) - 0.5) * across;
            // (cheapest questions first)
            if isle.kind == Kind::Peaks && crate::sky::trodden(q) || crate::outer::bare(isle.kind, q) { continue }
            if fbm(q / 12.0, 51) <= 0.30 {
                continue;
            }
            let h = land.at(q);
            if h > 2.3 && h < most && land.slope(q).length() < 0.6 && land.road(q).0 > 2.6 && !(isle.kind == Kind::Brine && crate::far::pan(q).is_some()) && (isle.kind == Kind::Driftwood && q.distance(VILLAGE) > 13.0 || isle.kind != Kind::Driftwood && land.plot(q) > if isle.kind == Kind::Halcyon { 1.0 } else { -8.0 }) && !(isle.kind == Kind::Driftwood && q.distance(FORT) < 40.0 && (q - FORT).abs().max_element() < 29.0) {
                let k = hash(i, 3, 50);
                tufts.push(Mat4::from_translation(at) * Mat4::from_scale_rotation_translation(Vec3::new(1.0, 1.0, 0.7 + k * 0.7), Quat::from_rotation_z(k * TAU * 7.0), land.on(q)));
            }
        }
        if isle.wild().is_some() && isle.kind != Kind::Ribs && isle.kind != Kind::Glass {
            let (span, mid) = (isle.span(), isle.mid());
            let top = if matches!(isle.kind, Kind::Cinder | Kind::Sawtooth) { 24.0 } else { 90.0 };
            for i in 0..(span * span * if low { 0.36 } else { 0.8 }) as i32 {
                let q = (Vec2::new(hash(i, 1, 58), hash(i, 2, 58)) - 0.5) * span + mid;
                if fbm(q / 12.0, 51) <= 0.36 { continue }
                let h = land.at(q);
                if h < 2.3 || h > top || isle.core(q) > -8.0 || land.slope(q).length() > 0.6 || crate::wilds::trodden(isle, q) < 2.6 || crate::wilds::clear(isle, q) < -8.0 { continue }
                let k = hash(i, 3, 58);
                tufts.push(Mat4::from_translation(at) * Mat4::from_scale_rotation_translation(Vec3::new(1.15, 1.15, 0.8 + k * 0.8), Quat::from_rotation_z(k * TAU * 7.0), land.on(q)));
            }
        }
        Ready { picture, sent, ground, parts, grass: tufts, little: (0..if low { 0 } else { 7 }).map(|k| scattered(land, k).into_iter().map(|m| Mat4::from_translation(at) * m).collect()).collect(), shore: (!low).then(|| crate::sea::Shore::new(land, n)), craft: if on_the_side { crate::craft::read_all(p.afloat.iter().map(|a| a.0)) } else { Default::default() } }
    }
}

/// One isle as it's drawn: close up, and from out at sea.
struct Sight {
    at: Vec2,
    reach: f32,
    near: Vec<Entity>,
    far: Vec<Entity>,
    /// Its palms, trees and grass.
    copies: Vec<Instanced>,
    close: Option<bool>,
    /// Whether it's on the card close up, and all that's there of it then.
    loaded: bool,
    held: (Vec<hearth_render::MeshId>, Vec<hearth_render::TextureId>, Vec<hearth_render::InstancesId>),
}

/// Every isle, so only the one you're at is drawn in full.
pub struct Sights(Vec<Sight>);

impl Sights {
    /// One of them's moved.
    pub fn carry(&mut self, n: usize, d: Vec2) {
        if let Some(s) = self.0.get_mut(n) {
            s.at += d;
        }
    }
}

/// Shows each isle close up or from afar, by where the captain is.
pub fn sights(w: &mut World) {
    let Some(mut s) = w.remove_resource::<Sights>() else { return };
    let eye = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.captain)).map_or(Vec2::ZERO, |t| t.translation.truncate());
    // (one that's still being put on the card is seen as from afar till it's all there)
    let part = w.resource::<Here>().filter(|h| !h.later.is_empty()).map(|h| h.isle);
    let mut changed = false;
    for (n, i) in s.0.iter_mut().enumerate() {
        // (it has to be well past the line to change back, so it never flickers)
        let close = i.loaded && part != Some(n) && eye.distance(i.at) < i.reach + if i.close == Some(true) { 60.0 } else { 0.0 };
        if i.close == Some(close) {
            continue;
        }
        changed = true;
        i.close = Some(close);
        for (list, shown) in [(&i.near, close), (&i.far, !close)] {
            for &e in list {
                if shown { w.remove::<Hidden>(e); } else { w.insert(e, Hidden) }
            }
        }
    }
    if changed {
        w.insert_resource(MoreInstanced(s.0.iter().filter(|i| i.close == Some(true)).flat_map(|i| i.copies.iter().copied()).collect()));
    }
    w.insert_resource(s);
}

/// An isle's painted ground for small laptops (its shadows already in it), if it's been made (`DRIFTWOOD_BAKE`).
pub fn painted(n: usize) -> Option<(Vec<u8>, u32, u32)> {
    if std::env::var_os("DRIFTWOOD_BARE").is_some() { return None }
    let p = image::open(crate::body::data(&format!("ground_low_{n}.jpg"))).ok()?.to_rgba8();
    let (w, h) = p.dimensions();
    Some((p.into_raw(), w, h))
}

/// What all the isles are drawn with: each surface's look, what grows, the small things.
pub struct Kit {
    bone: Material,
    pictures: Pictures,
    made: std::collections::HashMap<(Surface, Tint), Material>,
    sheets: std::collections::HashMap<Surface, hearth_render::TextureId>,
    shader: Option<hearth_render::MaterialShaderId>,
    cliff: Material,
    lava: Material,
    /// Falling water.
    water: Material,
    grown: Vec<Vec<(hearth_render::MeshId, hearth_render::MeshId, Material)>>,
    near_trees: Vec<(hearth_render::MeshId, Material)>,
    little: Vec<(hearth_render::MeshId, Material, f32)>,
    bush: hearth_render::MeshId,
    tuft: hearth_render::MeshId,
    fleet: crate::craft::Fleet,
    sender: hearth_render::Uploader,
}

/// The isles whose buildings have colours of their own.
type Tint = Option<Kind>;

fn tint(k: Kind) -> Tint {
    matches!(k, Kind::Concord | Kind::Hollow | Kind::Bells | Kind::Brine | Kind::Ribs | Kind::Cutlass | Kind::Shellback | Kind::Petal | Kind::Caps | Kind::Peaks | Kind::Kites | Kind::Nests | Kind::Copper | Kind::Drums | Kind::Thistle | Kind::Thunder | Kind::Spires | Kind::Glass | Kind::Steam | Kind::Cane | Kind::Statue | Kind::Honey | Kind::Loft | Kind::Autumn | Kind::Magpie | Kind::Wrecks).then_some(k)
}

/// A surface's colour on one of them, and how rough it is.
fn tinted(k: Kind, s: Surface) -> Option<[f32; 4]> {
    Some(match (k, s) {
        // shell: rose, sea-green, pearl; sea-green crystal; coral
        (Kind::Hollow | Kind::Brine, Surface::Plaster) => [1.02, 0.66, 0.66, 0.38],
        (Kind::Hollow, Surface::Snow) => [0.52, 0.92, 0.84, 0.35],
        (Kind::Hollow | Kind::Brine, Surface::Frame) => [0.98, 0.90, 1.02, 0.35],
        (Kind::Hollow, Surface::Glass) => [0.30, 1.0, 0.95, 0.15],
        (Kind::Hollow, Surface::Terracotta) => [1.35, 0.72, 0.78, 0.7],
        (Kind::Hollow, Surface::Rock) => [0.62, 0.72, 0.76, 0.95],
        (Kind::Hollow, Surface::Stone) => [0.92, 0.90, 0.84, 0.9],
        // slate roofs the blue-green of old copper, grey rock
        (Kind::Bells, Surface::Slate) => [0.62, 1.12, 0.98, 0.7],
        (Kind::Bells, Surface::Rock) => [0.80, 0.78, 0.74, 0.95],
        (Kind::Bells, Surface::Terracotta) => [1.2, 0.62, 0.52, 0.9],
        // brine: from sea-blue through green and pink to salt
        (Kind::Brine, Surface::Shutter) => [0.16, 0.62, 0.66, 0.10],
        (Kind::Brine, Surface::Gold) => [0.24, 0.78, 1.7, 0.12],
        (Kind::Brine, Surface::Snow) => [1.0, 0.98, 0.97, 0.8],
        // old bone
        (Kind::Ribs, Surface::Snow) => [0.80, 0.76, 0.66, 0.75],
        (Kind::Ribs, Surface::Slate) => [0.34, 0.27, 0.22, 0.6],
        (Kind::Ribs, Surface::Plaster) => [0.92, 0.74, 0.54, 0.95],
        (Kind::Ribs, Surface::Rock) => [1.0, 0.86, 0.66, 0.95],
        (Kind::Ribs, Surface::Awning) => [1.05, 0.50, 0.30, 0.95],
        // pirates: black cloth, tarred boards, red rock
        (Kind::Cutlass, Surface::Slate) => [0.10, 0.10, 0.12, 0.95],
        (Kind::Cutlass, Surface::Snow) => [0.72, 0.68, 0.60, 0.8],
        (Kind::Cutlass, Surface::Banner) => [0.16, 0.14, 0.16, 0.95],
        (Kind::Cutlass, Surface::Shutter) => [0.62, 0.16, 0.13, 0.75],
        (Kind::Cutlass, Surface::Timber) => [1.05, 0.86, 0.70, 0.85],
        // the old turtle's own hide; pearl and rose on it
        (Kind::Shellback, Surface::Rock) => [0.50, 0.66, 0.52, 0.75],
        (Kind::Shellback, Surface::Plaster) => [1.02, 0.72, 0.58, 0.38],
        (Kind::Shellback, Surface::Snow) => [0.56, 0.86, 0.94, 0.35],
        (Kind::Shellback, Surface::Frame) => [1.02, 0.94, 0.90, 0.30],
        (Kind::Shellback, Surface::Terracotta) => [1.30, 0.66, 0.60, 0.7],
        // blossom, vermilion, blue-green tiles, pond water
        (Kind::Petal, Surface::Bloom) => [1.30, 1.02, 1.12, 0.9],
        (Kind::Petal, Surface::Terracotta) => [1.45, 0.36, 0.26, 0.55],
        (Kind::Petal, Surface::Slate) => [0.42, 0.86, 0.82, 0.45],
        (Kind::Petal, Surface::Shutter) => [0.10, 0.42, 0.40, 0.06],
        // caps: scarlet, teal, amber, violet; pale flesh
        (Kind::Caps, Surface::Terracotta) => [1.35, 0.30, 0.24, 0.42],
        (Kind::Caps, Surface::Shutter) => [0.16, 0.62, 0.60, 0.42],
        (Kind::Caps, Surface::Gold) => [1.10, 0.62, 0.22, 0.45],
        // Copperstep: roofs gone green, new copper, orange rock
        (Kind::Copper, Surface::Slate) => [0.42, 1.15, 0.92, 0.6],
        (Kind::Copper, Surface::Rock) => [1.35, 0.76, 0.50, 0.95],
        (Kind::Copper, Surface::Stone) => [1.12, 0.94, 0.80, 0.9],
        // Drumreef: hot colours on the drums and the coral
        (Kind::Drums, Surface::Terracotta) => [1.40, 0.44, 0.34, 0.55],
        (Kind::Drums, Surface::Slate) => [0.12, 0.78, 0.92, 0.5],
        (Kind::Drums, Surface::Snow) => [0.62, 0.16, 0.34, 0.6],
        (Kind::Drums, Surface::Gold) => [1.5, 0.86, 0.14, 0.5],
        (Kind::Drums, Surface::Bloom) => [1.3, 0.9, 1.1, 0.7],
        // Thistledown: lilac cloth, soft green stalks
        (Kind::Thistle, Surface::Snow) => [0.44, 0.34, 0.74, 0.85],
        (Kind::Thistle, Surface::Shutter) => [0.42, 0.62, 0.30, 0.8],
        (Kind::Thistle, Surface::Frame) => [1.12, 1.10, 1.06, 0.95],
        // Flotsam: tarred and weathered boards, black flags
        (Kind::Wrecks, Surface::Door) => [1.15, 1.75, 2.5, 0.95],
        (Kind::Wrecks, Surface::Slate) => [0.10, 0.10, 0.12, 0.95],
        (Kind::Wrecks, Surface::Snow) => [0.80, 0.76, 0.66, 0.8],
        (Kind::Wrecks, Surface::Shutter) => [0.10, 0.17, 0.18, 0.9],
        (Kind::Wrecks, Surface::Terracotta) => [1.05, 0.30, 0.22, 0.9],
        (Kind::Loft, Surface::Slate) => [0.10, 0.10, 0.12, 0.9],
        // the outer isles of the South Sea (`outer.rs`)
        (Kind::Spires, Surface::Snow) => [0.1, 0.34, 0.62, 0.8],
        (Kind::Spires, Surface::Slate) => [0.2, 0.42, 0.8, 0.5],
        (Kind::Spires, Surface::Rock) => [1.05, 0.9, 0.74, 0.95],
        (Kind::Spires, Surface::Gold) => [1.05, 0.78, 0.42, 0.3],
        (Kind::Glass, Surface::Glass) => [0.2, 0.85, 0.8, 0.06],
        (Kind::Glass, Surface::Snow) => [0.82, 0.16, 0.42, 0.1],
        (Kind::Glass, Surface::Slate) => [0.1, 0.24, 0.95, 0.08],
        (Kind::Glass, Surface::Gold) => [1.25, 0.62, 0.1, 0.08],
        (Kind::Glass, Surface::Rock) => [1.2, 0.86, 0.62, 0.95],
        (Kind::Glass, Surface::Brick) => [1.05, 0.72, 0.6, 0.9],
        (Kind::Steam, Surface::Glass) => [0.16, 0.8, 0.92, 0.05],
        (Kind::Steam, Surface::Frame) => [1.02, 0.98, 0.9, 0.7],
        (Kind::Steam, Surface::Shutter) => [0.14, 0.46, 0.6, 0.7],
        (Kind::Steam, Surface::Rock) => [1.35, 1.02, 0.7, 0.9],
        (Kind::Steam, Surface::Slate) => [0.3, 0.75, 0.95, 0.8],
        (Kind::Steam, Surface::Terracotta) => [1.3, 0.62, 0.46, 0.8],
        (Kind::Cane, Surface::Shutter) => [0.4, 0.66, 0.2, 0.45],
        (Kind::Cane, Surface::Snow) => [0.9, 0.14, 0.08, 0.7],
        (Kind::Cane, Surface::Gold) => [1.05, 0.86, 0.3, 0.45],
        (Kind::Cane, Surface::Slate) => [0.3, 0.62, 0.66, 0.4],
        (Kind::Statue, Surface::PaleStone) => [0.84, 0.88, 0.76, 0.95],
        (Kind::Statue, Surface::Stone) => [0.76, 0.82, 0.7, 0.95],
        (Kind::Statue, Surface::Snow) => [0.16, 0.4, 0.36, 0.85],
        (Kind::Honey, Surface::Gold) => [1.35, 0.74, 0.16, 0.35],
        (Kind::Honey, Surface::Awning) => [1.5, 1.0, 0.16, 0.8],
        (Kind::Honey, Surface::Rock) => [1.45, 0.86, 0.36, 0.9],
        (Kind::Honey, Surface::Shutter) => [0.42, 0.62, 0.26, 0.8],
        (Kind::Loft, Surface::Snow) => [0.03, 0.36, 0.4, 0.85],
        (Kind::Loft, Surface::Terracotta) => [1.25, 0.52, 0.4, 0.7],
        (Kind::Loft, Surface::Rock) => [1.05, 0.88, 0.68, 0.95],
        (Kind::Autumn, Surface::Snow) => [0.72, 0.1, 0.05, 0.9],
        (Kind::Autumn, Surface::Gold) => [1.05, 0.46, 0.04, 0.9],
        (Kind::Autumn, Surface::Terracotta) => [1.05, 0.42, 0.18, 0.9],
        (Kind::Autumn, Surface::Shutter) => [0.2, 0.42, 0.34, 0.8],
        (Kind::Autumn, Surface::Leaf) => [1.15, 0.8, 0.45, 0.9],
        (Kind::Magpie, Surface::Slate) => [0.12, 0.13, 0.17, 0.5],
        (Kind::Magpie, Surface::Snow) => [0.04, 0.36, 0.42, 0.8],
        (Kind::Magpie, Surface::Shutter) => [0.44, 0.16, 0.6, 0.8],
        (Kind::Magpie, Surface::Awning) => [0.95, 0.62, 0.2, 0.9],
        (Kind::Magpie, Surface::Rock) => [0.52, 0.5, 0.56, 0.95],
        (Kind::Magpie, Surface::Glass) => [0.35, 0.9, 0.8, 0.08],
        (Kind::Magpie, Surface::Brick) => [0.62, 0.6, 0.7, 0.9],
        // Thunderhead: black columns, violet slates, blue-white glass
        (Kind::Thunder, Surface::Brick) => [0.40, 0.38, 0.48, 0.85],
        (Kind::Thunder, Surface::Terracotta) => [0.34, 0.40, 0.95, 0.6],
        (Kind::Thunder, Surface::Slate) => [0.36, 0.30, 0.62, 0.5],
        (Kind::Thunder, Surface::Stone) => [0.52, 0.52, 0.60, 0.9],
        (Kind::Thunder, Surface::Snow) => [0.20, 0.16, 0.44, 0.85],
        (Kind::Thunder, Surface::Rock) => [0.30, 0.30, 0.37, 0.8],
        (Kind::Thunder, Surface::Glass) => [0.62, 0.86, 1.05, 0.08],
        (Kind::Kites | Kind::Nests, Surface::Snow) => [0.02, 0.26, 0.28, 0.85],
        (Kind::Kites, Surface::Shutter) => [0.15, 0.40, 1.05, 0.6],
        (Kind::Kites | Kind::Nests, Surface::Rock) => [1.05, 0.88, 0.68, 0.95],
        (Kind::Kites, Surface::Terracotta) => [1.20, 0.72, 0.56, 0.75],
        // teal spires and cloth, blue Marine roofs, honey-coloured rock, bright water
        (Kind::Peaks, Surface::Slate) => [0.16, 0.86, 0.86, 0.45],
        (Kind::Peaks, Surface::Snow) => [0.02, 0.26, 0.28, 0.85],
        (Kind::Peaks, Surface::Shutter) => [0.15, 0.40, 1.05, 0.6],
        (Kind::Peaks, Surface::Rock) => [1.05, 0.88, 0.68, 0.95],
        (Kind::Peaks, Surface::Brick) => [1.0, 0.82, 0.72, 0.95],
        (Kind::Peaks, Surface::Terracotta) => [1.20, 0.72, 0.56, 0.75],
        (Kind::Peaks, Surface::PaleStone) => [1.18, 1.10, 0.96, 0.8],
        (Kind::Peaks, Surface::Glass) => [0.34, 0.86, 0.98, 0.12],
        (Kind::Caps, Surface::Slate) => [0.92, 0.52, 1.30, 0.42],
        (Kind::Caps, Surface::Plaster) => [1.04, 0.96, 0.82, 0.8],
        (Kind::Caps, Surface::Frame) => [1.0, 0.88, 0.76, 0.8],
        (Kind::Caps, Surface::Snow) => [1.0, 0.94, 0.80, 0.8],
        _ => return None,
    })
}

type Boats = Vec<(Entity, Vec3, Quat, f32, usize)>;

impl Kit {
    fn new(r: &mut Renderer) -> Result<Kit, String> {
    let low = crate::low();
    // each surface's picture, once for all the isles
    let pictures = Pictures::make(if low { 256 } else { 1024 });
    let shader = if low { None } else { Some(r.add_material_shader(include_str!("../data/ground.wgsl"))?) };
    let cliff = {
        let n = if low { 1024 } else { 2048 };
        Material { roughness: 0.95, texture: Some(r.add_texture(&crate::land::cliff_picture(n), n as u32, n as u32)?), ..Material::default() }
    };
    let water = {
        let n = if low { 256 } else { 1024 };
        Material { roughness: 0.35, texture: Some(r.add_texture(&crate::sky::water_picture(n), n as u32, n as u32)?), alpha_cutoff: 0.5, double_sided: true, no_shadow: true, emissive: [0.03, 0.05, 0.06], ..Material::default() }
    };
    let bone = {
        let n = if low { 256 } else { 1024 };
        let (color, normal) = crate::bones::picture(n as usize);
        let normal_map = if low { None } else { Some(r.add_data_texture(&normal, n, n, hearth_render::DataKind::Normal)?) };
        Material { roughness: 0.8, texture: Some(r.add_texture(&color, n, n)?), normal_map, ..Material::default() }
    };
    let lava = {
        let n = 256usize;
        let rgba: Vec<u8> = (0..n * n).flat_map(|i| {
            let p = Vec2::new((i % n) as f32, (i / n) as f32) / 11.0;
            let crust = crate::land::smooth(0.02, 0.17, (fbm(p, 801) - 0.5).abs() + (fbm(p * 2.3, 811) - 0.5).abs() * 0.35);
            let c = Vec3::new(1.0, 0.52, 0.10).lerp(Vec3::new(0.16, 0.05, 0.04), crust) * 255.0;
            [c.x as u8, c.y as u8, c.z as u8, 255]
        }).collect();
        let t = Some(r.add_texture(&rgba, n as u32, n as u32)?);
        Material { roughness: 0.9, texture: t, emissive: [2.6, 1.5, 0.8], emissive_map: t, ..Material::default() }
    };

    // what grows, once for all the isles: close by, and further off a few of its triangles
    let leaf = |c: [f32; 3], sway: f32| Material { color: [c[0], c[1], c[2], 1.0], roughness: 0.8, double_sided: true, sway, ..Material::default() };
    let bark = Material { color: [0.36, 0.27, 0.18, 1.0], roughness: 0.95, sway: 0.004, ..Material::default() };
    let mut plants: Vec<Vec<(MeshData, Material)>> = (0..3u64).map(|k| {
        let (fronds, trunk) = landmarks::palm(k * 17 + 3, 1.0);
        // a bunch of coconuts under the fronds
        let mut trunk = trunk;
        let top = trunk.vertices.iter().map(|v| Vec3::from(v.pos)).fold(Vec3::NEG_INFINITY, |a, b| if b.z > a.z { b } else { a });
        for i in 0..5 { let a = i as f32 * 1.26 + k as f32; crate::far::lump(&mut trunk, top + Vec3::new(a.cos() * 0.022, a.sin() * 0.022, -0.012 - 0.008 * (i % 2) as f32), Vec3::splat(0.0155), Quat::IDENTITY, 6, |_| 1.0) }
        vec![(fronds, leaf([0.105, 0.20, 0.045], 0.004)), (trunk, bark)]
    }).collect();
    let near_trees = if low { None } else { Some(leafy()) };
    plants.push(tree(r, 0)?);
    let (tiers, stem) = landmarks::pine(5, 1.0);
    plants.push(vec![(tiers, leaf([0.055, 0.115, 0.055], 0.003)), (stem, bark)]);
    // (two more shapes of broad tree)
    for k in 1..3 { plants.push(tree(r, k)?) }
    let mut grown = Vec::new();
    for parts in plants {
        let mut out = Vec::new();
        for (mesh, material) in parts {
            let less = hearth_assets::lod::lods(&mesh).into_iter().nth(1).unwrap_or_else(|| mesh.clone());
            out.push((r.add_mesh(&mesh)?, r.add_mesh(&less)?, material));
        }
        grown.push(out);
    }
    let near_trees = match near_trees {
        Some(parts) => {
            let mut out = Vec::new();
            for (mesh, material) in parts { out.push((r.add_mesh(&mesh)?, material)); }
            out
        }
        None => Vec::new(),
    };
    let little = if low { Vec::new() } else { little(r)? };
    let (bush, tuft) = (r.add_mesh(&bush())?, r.add_mesh(&tuft())?);

        Ok(Kit { bone, pictures, made: Default::default(), sheets: Default::default(), shader, cliff, lava, water, grown, near_trees, little, bush, tuft, fleet: Default::default(), sender: r.uploader() })
    }

    /// (`tint`: the isles with colours of their own, like the World Government's blue roofs)
    fn surface(&mut self, r: &mut Renderer, s: Surface, tint: Tint) -> Result<Material, String> {
        if let Some(m) = self.made.get(&(s, tint)) {
            return Ok(*m);
        }
        let rgba = self.pictures.pictures.iter().find(|p| p.0 == s).map(|p| &p.1).ok_or("a surface has no picture")?;
        // (what's of bone looks it)
        let mut lie = None;
        let texture = if s == Surface::Snow && matches!(tint, Some(Kind::Ribs | Kind::Cutlass)) {
            let n = self.pictures.size;
            let (color, normal) = crate::bones::picture(n as usize);
            if !crate::low() { lie = Some(r.add_data_texture(&normal, n, n, hearth_render::DataKind::Normal)?) }
            Some(r.add_texture(&color, n, n)?)
        } else {
            // (one picture on the card for each surface, however many isles colour it their own way)
            Some(match self.sheets.get(&s) {
                Some(t) => *t,
                None => {
                    let t = r.add_texture(rgba, self.pictures.size, self.pictures.size)?;
                    self.sheets.insert(s, t);
                    t
                }
            })
        };
        let own = tint.and_then(|k| tinted(k, s));
        let (color, roughness, metallic) = own.map_or_else(|| match s {
            Surface::Glass => ([0.55, 0.75, 0.80, 1.0], 0.12, 0.0),
            Surface::Gold => ([1.0; 4], 0.35, 0.8),
            Surface::Iron => ([1.0; 4], 0.5, 0.6),
            // sun-bleached wood, red mountain rock, sailcloth
            Surface::Timber => ([1.65, 1.55, 1.45, 1.0], 0.85, 0.0),
            Surface::Door => ([1.2, 1.1, 1.0, 1.0], 0.85, 0.0),
            Surface::Rock => ([1.05, 0.72, 0.56, 1.0], 0.95, 0.0),
            // (black lava rock, the picture's own grey otherwise)
            Surface::Brick => ([0.34, 0.30, 0.31, 1.0], 0.95, 0.0),
            Surface::Awning => ([1.15, 1.02, 0.86, 1.0], 0.95, 0.0),
            Surface::Shutter => ([0.30, 0.62, 0.62, 1.0], 0.8, 0.0),
            Surface::Slate if tint == Some(Kind::Concord) => ([0.62, 0.86, 1.30, 1.0], 0.8, 0.0),
            Surface::PaleStone => ([1.12, 1.10, 1.06, 1.0], 0.9, 0.0),
            _ => ([1.0; 4], 0.9, 0.0),
        }, |c| ([c[0], c[1], c[2], 1.0], c[3], 0.0));
        // (Pearl Hollow's crystals and falling water shine a little)
        let glow = if s.glows() { [0.9, 0.55, 0.25] } else if s == Surface::Glass && tint == Some(Kind::Hollow) { [0.02, 0.30, 0.27] } else if s == Surface::Glass && tint == Some(Kind::Peaks) { [0.02, 0.10, 0.12] } else if s == Surface::Glass && tint == Some(Kind::Thunder) { [0.16, 0.26, 0.55] } else if s == Surface::Glass && matches!(tint, Some(Kind::Steam | Kind::Glass)) { [0.01, 0.10, 0.11] } else if tint == Some(Kind::Glass) && s == Surface::Snow { [0.10, 0.01, 0.05] } else if tint == Some(Kind::Glass) && s == Surface::Slate { [0.01, 0.03, 0.14] } else if tint == Some(Kind::Glass) && s == Surface::Gold { [0.14, 0.06, 0.0] } else if tint == Some(Kind::Honey) && s == Surface::Gold { [0.10, 0.045, 0.0] } else { [0.0; 3] };
        let m = Material { color, roughness, metallic, emissive: glow, emissive_map: s.glows().then_some(texture).flatten(), texture, normal_map: lie, double_sided: matches!(s, Surface::Awning | Surface::Banner | Surface::Leaf | Surface::Thatch), ..Material::default() };
        self.made.insert((s, tint), m);
        Ok(m)
    }

    /// Puts an isle on the card: close up, from afar, or both.
    #[allow(clippy::too_many_arguments)]
    fn isle(&mut self, w: &mut World, r: &mut Renderer, n: usize, p: &Place, land: &Land, (near, far): (bool, bool), boats: &mut Boats, shores: &mut Vec<crate::sea::Shore>, ready: Option<Ready>, mut later: Option<&mut Vec<Later>>) -> Result<Sight, String> {
        let low = crate::low();
        let isle = land.isle;
        let at = isle.at().extend(0.0);
        // (honey-coloured in the south)
        let cliff = match isle.kind { Kind::Peaks | Kind::Kites | Kind::Spires | Kind::Loft => Material { color: [1.34, 1.12, 0.84, 1.0], ..self.cliff }, Kind::Thunder => Material { color: [0.46, 0.46, 0.54, 1.0], ..self.cliff }, _ => self.cliff };
        let mut s = Sight { at: isle.middle(), reach: isle.span() * 0.5 + if low { 260.0 } else { 700.0 }, near: Vec::new(), far: Vec::new(), copies: Vec::new(), close: None, loaded: near, held: Default::default() };
        let mut put = |w: &mut World, r: &mut Renderer, close: bool, name: &str, m: &MeshData, material: Material| -> Result<(), String> {
            if m.indices.is_empty() || !(if close { near } else { far }) {
                return Ok(());
            }
            let mesh = r.add_mesh(m)?;
            let e = w.spawn_named(name, Transform::at(at));
            w.insert(e, Model { mesh, material });
            if close {
                s.near.push(e);
                s.held.0.push(mesh);
            } else {
                s.far.push(e);
            }
            Ok(())
        };
        // (a small laptop gets the ground with its shadows already painted in)
        // (and from afar, a small one that stays)
        let small = if far && crate::one_at_a_time() {
            let i = painted(n).and_then(|(d, x, y)| image::RgbaImage::from_raw(x, y, d)).map(|i| image::imageops::thumbnail(&i, 512, 512).into_raw()).unwrap_or_else(|| land.picture(512));
            Some(r.add_texture(&i, 512, 512)?)
        } else {
            None
        };
        // (nothing of it's needed for one that's only seen from afar)
        let mut ready = if near { Some(ready.unwrap_or_else(|| Ready::new(land, p, n, None))) } else { None };
        let texture = match &mut ready {
            Some(q) => Some(match q.sent.take() { Some(t) => r.add_ready_texture(t)?, None => r.add_texture(&q.picture.0, q.picture.1, q.picture.2)? }),
            None => small,
        };
        let ground = Material { color: [1.0; 4], roughness: 0.96, texture, shader: self.shader, ..Material::default() };
        s.held.1.extend(texture.filter(|_| near));
        let grounds = ready.iter_mut().flat_map(|q| { let [a, b] = std::mem::take(&mut q.ground); [(a, "Ground piece", ground), (b, "Cliffs", cliff)] });
        for (list, name, material) in grounds {
            for m in list {
                match &mut later { Some(l) => l.push((name.into(), m, Err(material))), None => put(w, r, true, name, &m, material)? }
            }
        }
        if far {
        let (flat, steep) = land.mesh((isle.span() / if matches!(isle.kind, Kind::Peaks | Kind::Kites | Kind::Thunder | Kind::Spires | Kind::Loft) { 7.0 } else { 15.0 }).max(40.0) as usize, true);
        put(w, r, false, "Ground from afar", &flat, Material { shader: None, texture: small.or(ground.texture), ..ground })?;
        put(w, r, false, "Cliffs from afar", &steep, cliff)?;
        }
        for (kind, m) in ready.iter_mut().flat_map(|q| std::mem::take(&mut q.parts)) {
            let name = format!("Built {kind:?}");
            match &mut later {
                Some(l) => l.push((name, m, Ok(kind))),
                None => {
                    let material = self.surface(r, kind, tint(isle.kind))?;
                    put(w, r, true, &name, &m, material)?;
                }
            }
        }
        // from out at sea: roofs, walls and masts, not their trim
        for (kind, m) in &p.skyline {
            // (what's under a metre can't be seen from there)
            let m = &coarse(m, if low { 1.3 } else { 0.8 });
            let material = self.surface(r, *kind, tint(isle.kind))?;
            put(w, r, false, &format!("Built {kind:?} from afar"), m, material)?;
        }
        if let Some((c, wide)) = p.lava {
            let mut m = hearth_render::shapes::plane(wide);
            for v in &mut m.vertices {
                v.pos = (Vec3::from(v.pos) + c).into();
            }
            put(w, r, true, "Lava", &m, self.lava)?;
        }

        if !p.bones.indices.is_empty() { put(w, r, true, "Bones", &p.bones, self.bone)? }
        if near {
            for (c, m) in &p.leaves { put(w, r, true, "Turned leaves", m, Material { color: [c[0] * 0.55, c[1] * 0.55, c[2] * 0.55, 1.0], roughness: 0.9, double_sided: true, sway: 0.003, texture: self.grown[3][0].2.texture, ..Material::default() })? }
        }
        for (water, white) in &p.falls {
            put(w, r, true, "Waterfall", water, self.water)?;
            put(w, r, true, "Where it lands", white, Material { color: [0.92, 0.97, 1.0, 1.0], roughness: 0.7, no_shadow: true, ..Material::default() })?;
        }

        let Some(mut ready) = ready else { return Ok(s) };
        let out = |list: &[Mat4]| list.iter().map(|m| Mat4::from_translation(at) * *m).collect::<Vec<_>>();
        // (broad trees come in three shapes, turn about; on a strong card they're all leaves close by, and that's one shape)
        let many = self.near_trees.is_empty();
        let shape = |n: usize| p.trees.iter().enumerate().filter(|(i, _)| if many { i % 3 == n } else { n == 0 }).map(|(_, m)| *m).collect::<Vec<Mat4>>();
        for (k, list) in [&p.palms[0], &p.palms[1], &p.palms[2], &shape(0), &p.pines, &shape(1), &shape(2)].into_iter().enumerate() {
            if list.is_empty() {
                continue;
            }
            let set = r.add_instances(&out(list))?;
            s.held.2.push(set);
            // (on a strong card, trees have all their leaves close by)
            let leaves = k == 3 && !self.near_trees.is_empty();
            // (Petalmere's are in blossom: what would be green is pink)
            let bloom = |m: Material| if isle.kind == Kind::Petal && matches!(k, 3 | 5 | 6) && m.color[1] > m.color[0] { Material { color: [0.80, 0.33, 0.44, 1.0], ..m } } else { m };
            for &(mesh, material) in self.near_trees.iter().filter(|_| leaves) {
                s.copies.push(Instanced { mesh, material: bloom(material), set, max_distance: 75.0, min_distance: 0.0, crowd: None });
            }
            let near = if low { 26.0 } else { 0.0 };
            for &(mesh, less, material) in &self.grown[k] {
                let material = bloom(material);
                if leaves {
                    s.copies.push(Instanced { mesh, material, set, max_distance: 0.0, min_distance: 75.0, crowd: None });
                    continue;
                }
                s.copies.push(Instanced { mesh, material, set, max_distance: near, min_distance: 0.0, crowd: None });
                if low {
                    s.copies.push(Instanced { mesh: less, material, set, max_distance: if std::env::var_os("DRIFTWOOD_FAR").is_some() { 4000.0 } else { 520.0 }, min_distance: near, crowd: None });
                }
            }
        }
        if !p.bushes.is_empty() {
            let set = r.add_instances(&out(&p.bushes))?;
            s.held.2.push(set);
            s.copies.push(Instanced { mesh: self.bush, material: Material { color: [0.09, 0.155, 0.030, 1.0], roughness: 1.0, double_sided: true, sway: 0.02, ..Material::default() }, set, max_distance: if low { 80.0 } else { 170.0 }, min_distance: 0.0, crowd: None });
        }
        let tufts = ready.grass;
        if !tufts.is_empty() {
            let set = r.add_instances(&tufts)?;
            s.held.2.push(set);
            s.copies.push(Instanced { mesh: self.tuft, material: Material { color: match isle.kind { Kind::Autumn => if low { [0.46, 0.25, 0.05, 1.0] } else { [0.30, 0.15, 0.03, 1.0] }, Kind::Glass => if low { [0.42, 0.38, 0.18, 1.0] } else { [0.26, 0.23, 0.10, 1.0] }, _ => if low { [0.21, 0.30, 0.07, 1.0] } else { [0.115, 0.175, 0.035, 1.0] } }, roughness: 0.9, double_sided: true, no_shadow: true, sway: 0.05, ..Material::default() }, set, max_distance: if low { 24.0 } else { 70.0 }, min_distance: 0.0, crowd: None });
        }
        // flowers in the grass, ferns under trees, shells and stones along the tide's edge, driftwood
        for ((mesh, material, far), list) in self.little.iter().zip(&ready.little) {
            if !list.is_empty() {
                let set = r.add_instances(list)?;
            s.held.2.push(set);
                s.copies.push(Instanced { mesh: *mesh, material: *material, set, max_distance: *far, min_distance: 0.0, crowd: None });
            }
        }
        self.fleet.waiting = std::mem::take(&mut ready.craft);
        for &(craft, m, long) in p.afloat.iter().filter(|_| near) {
            let (_, turn, spot) = m.to_scale_rotation_translation();
            let root = w.spawn_named("Boat", Transform { translation: spot + at, rotation: turn, ..Transform::default() });
            s.near.extend(self.fleet.draw(w, r, root, craft, long)?);
            if low {
                s.near.push(root);
            } else {
                boats.push((root, spot + at, turn, long, n));
            }
        }
        if !low {
            if let Some(mut shore) = ready.shore {
                shore.upload(r)?;
                shores.push(shore);
            }
        }
        self.fleet.waiting.clear();
        Ok(s)
    }
}

/// Points and triangles.
type Solid = (Vec<Vec3>, Vec<[u32; 3]>);

/// The same triangles in lots of no more than so many (what's solid takes a moment to take in: it's done a lot at a time).
pub fn lots((points, faces): &Solid, most: usize) -> Vec<Solid> {
    faces.chunks(most).map(|some| {
        let (mut out, mut was) = (Solid::default(), std::collections::HashMap::new());
        for f in some {
            out.1.push(f.map(|k| *was.entry(k).or_insert_with(|| {
                out.0.push(points[k as usize]);
                out.0.len() as u32 - 1
            })));
        }
        out
    }).collect()
}

fn solid(w: &mut World, isle: &crate::isles::Isle, s: Solid) -> Entity {
    let b = w.spawn_named("Built", Transform::at(isle.at().extend(0.0)));
    w.insert(b, Body::Fixed);
    w.insert(b, Shape::new(ShapeKind::Mesh { vertices: s.0, triangles: s.1 }));
    b
}

/// One isle at a time: which is there, what's solid on it, and one that's made but not yet on the card.
pub struct Here {
    pub lands: std::sync::Arc<Vec<Land>>,
    pub isle: usize,
    built: Vec<Entity>,
    /// What's solid of it that isn't there yet.
    rest: Vec<Solid>,
    /// What's to be drawn of it that isn't on the card yet.
    later: Vec<Later>,
    fresh: Option<(Place, Option<Ready>)>,
    /// The next one, being made on the side while there's a sea between (so a ship under sail doesn't stop for it).
    coming: Option<(usize, std::thread::JoinHandle<(Place, Ready)>)>,
}

impl Here {
    /// Whether there's still some of an isle to come.
    /// Whether it's an isle that's here, or on its way.
    pub fn is(&self, n: usize) -> bool {
        self.isle == n || self.coming.as_ref().is_some_and(|c| c.0 == n)
    }

    pub fn busy(&self) -> bool {
        self.coming.is_some() || !self.rest.is_empty() || !self.later.is_empty()
    }

    pub fn begin(w: &mut World, lands: &[Land]) {
        let built = w.query::<hearth_world::Name>().into_iter().filter(|(_, n)| n.0 == "Built").map(|(e, _)| e).collect();
        w.insert_resource(Here { lands: std::sync::Arc::new(lands.to_vec()), isle: 0, built, rest: Vec::new(), later: Vec::new(), fresh: None, coming: None });
    }
}

/// When you've come to another isle: its walls and floors at once, and what's drawn of it as soon as the card can be used.
pub fn arrive(w: &mut World) {
    let Some((n, dark)) = w.resource::<crate::play::Play>().map(|p| (p.isle, p.dark > 0.0)) else { return };
    let Some(mut h) = w.remove_resource::<Here>() else { return };
    // (under sail there's time: nothing's to be stood on yet, and a stop would show)
    let slowly = !dark && w.resource::<crate::ship::Ship>().is_some_and(|s| s.helm.is_some());
    if h.isle == n {
        for _ in 0..if slowly { 1 } else { h.rest.len() } {
            let Some(s) = h.rest.pop() else { break };
            h.built.push(solid(w, h.lands[n].isle, s));
        }
        if !h.later.is_empty() {
            let mut jobs = w.remove_resource::<hearth_game::RendererJobs>().unwrap_or_default();
            jobs.0.push(Box::new(move |w, r| {
                if let Err(e) = more(w, r, slowly) {
                    eprintln!("the isle can't be drawn: {e}");
                }
            }));
            w.insert_resource(jobs);
        }
        w.insert_resource(h);
        return;
    }
    if slowly && h.coming.as_ref().is_none_or(|c| c.0 != n) {
        let lands = h.lands.clone();
        let sender = w.resource::<Kit>().map(|k| k.sender.clone());
        h.coming = Some((n, std::thread::spawn(move || {
            let p = Place::new(&lands[n]);
            let q = Ready::new(&lands[n], &p, n, sender);
            (p, q)
        })));
    }
    if slowly && h.coming.as_ref().is_some_and(|c| !c.1.is_finished()) {
        w.insert_resource(h);
        return;
    }
    let (p, ready) = match h.coming.take().filter(|c| c.0 == n).and_then(|c| c.1.join().ok()) { Some((p, q)) => (p, Some(q)), None => (Place::new(&h.lands[n]), None) };
    for e in h.built.drain(..) {
        w.despawn(e);
    }
    h.rest = lots(&p.solid, if slowly { 2500 } else { usize::MAX });
    if !slowly {
        h.built = h.rest.drain(..).map(|s| solid(w, h.lands[n].isle, s)).collect();
    }
    (h.isle, h.fresh) = (n, Some((p, ready)));
    w.insert_resource(h);
    let mut jobs = w.remove_resource::<hearth_game::RendererJobs>().unwrap_or_default();
    jobs.0.push(Box::new(|w, r| {
        if let Err(e) = bring(w, r) {
            eprintln!("the isle can't be drawn: {e}");
        }
    }));
    w.insert_resource(jobs);
}

/// Puts a little more of the isle on the card: as much as there's time for in a frame, or (`slowly` false) all that's left.
fn more(w: &mut World, r: &mut Renderer, slowly: bool) -> Result<(), String> {
    let from = std::time::Instant::now();
    let (Some(mut kit), Some(mut sights), Some(mut h)) = (w.remove_resource::<Kit>(), w.remove_resource::<Sights>(), w.remove_resource::<Here>()) else { return Ok(()) };
    let (s, isle) = (&mut sights.0[h.isle], h.lands[h.isle].isle);
    let mut went = Ok(());
    while let Some((name, m, look)) = h.later.pop() {
        if m.indices.is_empty() {
            continue;
        }
        let made = look.map_or_else(Ok, |kind| kit.surface(r, kind, tint(isle.kind))).and_then(|material| Ok((r.add_mesh(&m)?, material)));
        match made {
            Ok((mesh, material)) => {
                let e = w.spawn_named(&name, Transform::at(isle.at().extend(0.0)));
                w.insert(e, Model { mesh, material });
                if s.close != Some(true) {
                    w.insert(e, Hidden);
                }
                s.near.push(e);
                s.held.0.push(mesh);
            }
            Err(e) => went = Err(e),
        }
        if slowly && from.elapsed().as_secs_f32() > 0.003 {
            break;
        }
    }
    w.insert_resource(kit);
    w.insert_resource(sights);
    w.insert_resource(h);
    went
}

/// Takes the last isle off the card and puts on the one you've come to.
pub fn bring(w: &mut World, r: &mut Renderer) -> Result<(), String> {
    let Some((n, (p, ready))) = w.resource_mut::<Here>().and_then(|h| Some((h.isle, h.fresh.take()?))) else { return Ok(()) };
    let (Some(mut kit), Some(mut sights), Some(mut h)) = (w.remove_resource::<Kit>(), w.remove_resource::<Sights>(), w.remove_resource::<Here>()) else { return Err("nothing's been drawn yet".into()) };
    w.insert_resource(MoreInstanced(Vec::new()));
    for s in sights.0.iter_mut().filter(|s| s.loaded) {
        for e in s.near.drain(..) {
            w.despawn(e);
        }
        s.held.0.drain(..).for_each(|m| r.remove_mesh(m));
        s.held.1.drain(..).for_each(|t| r.remove_texture(t));
        s.held.2.drain(..).for_each(|i| r.remove_instances(i));
        s.copies.clear();
        (s.loaded, s.close) = (false, None);
    }
    let (slowly, mut later) = (ready.is_some(), Vec::new());
    let (mut boats, mut shores) = (Vec::new(), Vec::new());
    if let Some(old) = w.remove_resource::<crate::sea::Sea>() {
        for b in &old.boats {
            w.despawn(b.0);
        }
        old.shores.iter().filter_map(|s| s.map).for_each(|t| r.remove_texture(t));
    }
    kit.fleet.keep(r, &p.afloat.iter().map(|a| a.0).collect::<Vec<_>>());
    let made = kit.isle(w, r, n, &p, &h.lands[n], (true, false), &mut boats, &mut shores, ready, if slowly { Some(&mut later) } else { None });
    h.later = later;
    if let Ok(mut s) = made {
        s.far = std::mem::take(&mut sights.0[n].far);
        sights.0[n] = s;
    }
    if !crate::low() {
        w.insert_resource(crate::sea::Sea { shores, boats });
    }
    w.insert_resource(kit);
    w.insert_resource(sights);
    w.insert_resource(h);
    self::sights(w);
    Ok(())
}

/// Something that's drawn on its own, about its own middle (the Sky Temple), in the colours of one of the isles.
pub fn hang(w: &mut World, r: &mut Renderer, p: &Place, kind: Kind) -> Result<Vec<Entity>, String> {
    let Some(mut kit) = w.remove_resource::<Kit>() else { return Err("nothing's been drawn yet".into()) };
    let mut out = Vec::new();
    let white = Material { color: [0.92, 0.97, 1.0, 1.0], roughness: 0.7, no_shadow: true, ..Material::default() };
    let water = kit.water;
    let mut all: Vec<(&MeshData, Material)> = p.falls.iter().flat_map(|(a, b)| [(a, water), (b, white)]).collect();
    for (s, m) in &p.parts { all.push((m, kit.surface(r, *s, tint(kind))?)) }
    for (m, material) in all {
        if m.indices.is_empty() { continue }
        let e = w.spawn_named("Sky Temple's walls", Transform::default());
        w.insert(e, Model { mesh: r.add_mesh(m)?, material });
        out.push(e);
    }
    w.insert_resource(kit);
    Ok(out)
}

/// The honey-coloured rock of the South Sea.
pub fn cliffs(w: &World) -> Option<Material> {
    w.resource::<Kit>().map(|k| Material { color: [1.34, 1.12, 0.84, 1.0], ..k.cliff })
}

/// What falling water's made of (and water going the other way).
pub fn falling(w: &World) -> Option<Material> {
    w.resource::<Kit>().map(|k| k.water)
}

/// Puts every isle on the graphics card and into the world.
pub fn draw(places: Vec<Place>, w: &mut World, r: &mut Renderer, lands: &[Land]) -> Result<(), String> {
    let low = crate::low();
    let mut kit = Kit::new(r)?;
    let (mut boats, mut shores) = (Vec::new(), Vec::new());
    let mut sights = Vec::new();
    for (n, (p, land)) in places.into_iter().zip(lands).enumerate() {
        sights.push(kit.isle(w, r, n, &p, land, (!p.slim, true), &mut boats, &mut shores, None, None)?);
    }

    // the Great Wall, both ways from the citadel
    let (cliffs, top) = crate::land::great_wall();
    let heath = Material { color: [0.20, 0.23, 0.14, 1.0], roughness: 1.0, ..Material::default() };
    for (m, material) in [(cliffs, kit.cliff), (top, heath)] {
        for m in pieces(&m, 1600.0) {
            let mesh = r.add_mesh(&m)?;
            let e = w.spawn_named("The Great Wall", Transform::default());
            w.insert(e, Model { mesh, material });
        }
    }
    w.insert_resource(kit);
    w.insert_resource(Sights(sights));
    self::sights(w);
    w.insert_resource(MoreWater(vec![sea()]));
    if !low {
        w.insert_resource(crate::sea::Sea { shores, boats });
    }
    Ok(())
}

/// A tapering round limb from one place to another.
fn limb(m: &mut MeshData, a: Vec3, b: Vec3, ra: f32, rb: f32) {
    let d = (b - a).normalize();
    let x = d.any_orthonormal_vector();
    let y = d.cross(x);
    let (n, base) = (9u32, m.vertices.len() as u32);
    for (c, r, v) in [(a, ra, 0.0f32), (b, rb, a.distance(b) * 6.0)] {
        for k in 0..=n {
            let t = k as f32 / n as f32 * TAU;
            let out = x * t.cos() + y * t.sin();
            m.vertices.push(Vertex { pos: (c + out * r).into(), normal: out.into(), uv: [k as f32 / n as f32, v] });
        }
    }
    for k in 0..n {
        m.indices.extend([k, k + 1, k + n + 2, k, k + n + 2, k + n + 1].map(|i| base + i));
    }
}

/// A broad tree with all its leaves, 1 m tall (the same shape as `tree`, so one can stand in for the other).
fn leafy() -> Vec<(MeshData, Material)> {
    let mut wood = MeshData::default();
    limb(&mut wood, Vec3::new(0.0, 0.0, -0.03), Vec3::new(0.008, 0.0, 0.10), 0.038, 0.026);
    limb(&mut wood, Vec3::new(0.008, 0.0, 0.10), Vec3::new(-0.004, 0.006, 0.34), 0.026, 0.020);
    let lumps = [(0.0f32, 0.0f32, 0.76f32, 0.235f32), (0.20, 0.06, 0.66, 0.185), (-0.17, 0.12, 0.67, 0.175), (-0.04, -0.20, 0.64, 0.175), (0.10, 0.20, 0.72, 0.14), (0.15, -0.13, 0.73, 0.15)];
    for (x, y, z, _) in lumps {
        let mid = Vec3::new(x * 0.45, y * 0.45, 0.48);
        limb(&mut wood, Vec3::new(-0.004, 0.006, 0.33), mid, 0.014, 0.010);
        limb(&mut wood, mid, Vec3::new(x, y, z), 0.010, 0.003);
    }
    let mut leaves = MeshData::default();
    for i in 0..3600 {
        let h = |k: i32| hash(i, k, 910);
        let (x, y, z, r) = lumps[(h(1) * 6.0) as usize % 6];
        let (a, up) = (h(2) * TAU, h(3) * 1.75 - 0.75);
        let out = Vec3::new(a.cos() * (1.0 - up * up).max(0.0).sqrt(), a.sin() * (1.0 - up * up).max(0.0).sqrt(), up);
        let c = Vec3::new(x, y, z) + out * Vec3::new(1.0, 1.0, 0.72) * r * (0.62 + 0.45 * h(4));
        // each a leaf bent along its middle, hanging a little
        let q = Quat::from_rotation_z(a + (h(5) - 0.5) * 2.4) * Quat::from_rotation_y(0.35 + h(6) * 0.9);
        let (long, wide) = (0.026 + 0.018 * h(7), 0.011 + 0.006 * h(8));
        let n = (out + Vec3::Z * 0.35).normalize();
        let base = leaves.vertices.len() as u32;
        for p in [Vec3::ZERO, Vec3::new(long * 0.5, wide, 0.004), Vec3::new(long * 0.5, -wide, 0.004), Vec3::new(long * 1.1, 0.0, -0.004)] {
            leaves.vertices.push(Vertex { pos: (c + q * p).into(), normal: (n + q * Vec3::Z * 0.35).normalize().into(), uv: [0.5; 2] });
        }
        leaves.indices.extend([0, 1, 2, 1, 3, 2].map(|k| base + k));
    }
    vec![
        (leaves, Material { color: [0.085, 0.175, 0.022, 1.0], roughness: 1.0, double_sided: true, sway: 0.003, ..Material::default() }),
        (wood, Material { color: [0.13, 0.095, 0.062, 1.0], roughness: 0.95, sway: 0.003, ..Material::default() }),
    ]
}

/// The small things on the ground, on a strong card: each a shape, what it's made of, and how far off it's drawn.
fn little(r: &mut Renderer) -> Result<Vec<(hearth_render::MeshId, Material, f32)>, String> {
    let mut out = Vec::new();
    let mut put = |r: &mut Renderer, m: MeshData, c: [f32; 3], sway: f32, far: f32| -> Result<(), String> {
        out.push((r.add_mesh(&m)?, Material { color: [c[0], c[1], c[2], 1.0], roughness: if sway > 0.0 { 1.0 } else { 0.75 }, double_sided: sway > 0.0, no_shadow: far < 60.0, sway, ..Material::default() }, far));
        Ok(())
    };
    // flowers: five petals on a few stalks (the stalks are the grass)
    let mut flower = MeshData::default();
    for s in 0..5 {
        let c = Vec3::new(hash(s, 1, 920) * 0.5 - 0.25, hash(s, 2, 920) * 0.5 - 0.25, 0.22 + 0.16 * hash(s, 3, 920));
        for k in 0..5 {
            let q = Quat::from_rotation_z(k as f32 / 5.0 * TAU) * Quat::from_rotation_y(-0.35);
            let base = flower.vertices.len() as u32;
            for p in [Vec3::ZERO, Vec3::new(0.026, 0.015, 0.0), Vec3::new(0.026, -0.015, 0.0), Vec3::new(0.046, 0.0, 0.0)] {
                flower.vertices.push(Vertex { pos: (c + q * p).into(), normal: (q * Vec3::Z).into(), uv: [0.5; 2] });
            }
            flower.indices.extend([0, 1, 2, 1, 3, 2].map(|k| base + k));
        }
    }
    put(r, flower.clone(), [0.85, 0.78, 0.62], 0.05, 48.0)?;
    put(r, flower.clone(), [0.80, 0.16, 0.12], 0.05, 48.0)?;
    put(r, flower, [0.62, 0.40, 0.78], 0.05, 48.0)?;
    // ferns
    let mut fern = blades(18, 0.10, 0.55, 0.85, 31);
    let more = blades(11, 0.09, 0.8, 0.5, 37);
    let base = fern.vertices.len() as u32;
    fern.vertices.extend(more.vertices);
    fern.indices.extend(more.indices.iter().map(|i| i + base));
    put(r, fern, [0.06, 0.15, 0.035], 0.03, 90.0)?;
    // stones and shells
    let mut stones = MeshData::default();
    for s in 0..7 {
        let c = Vec3::new(hash(s, 1, 930) * 1.4 - 0.7, hash(s, 2, 930) * 1.4 - 0.7, 0.0);
        let k = 0.03 + 0.07 * hash(s, 3, 930);
        let ball = hearth_render::shapes::sphere(6, 9);
        let base = stones.vertices.len() as u32;
        let q = Quat::from_rotation_z(s as f32);
        stones.vertices.extend(ball.vertices.iter().map(|v| Vertex { pos: (c + q * (Vec3::from(v.pos) * Vec3::new(1.3, 0.9, 0.55) * k * 2.0)).into(), normal: (q * Vec3::from(v.normal)).into(), uv: v.uv }));
        stones.indices.extend(ball.indices.iter().map(|i| i + base));
    }
    put(r, stones.clone(), [0.42, 0.36, 0.31], 0.0, 70.0)?;
    put(r, stones, [0.86, 0.76, 0.68], 0.0, 40.0)?;
    // driftwood
    let mut log = MeshData::default();
    limb(&mut log, Vec3::new(-1.3, 0.0, 0.08), Vec3::new(0.2, 0.12, 0.17), 0.13, 0.11);
    limb(&mut log, Vec3::new(0.2, 0.12, 0.17), Vec3::new(1.5, -0.05, 0.30), 0.11, 0.05);
    limb(&mut log, Vec3::new(0.1, 0.1, 0.16), Vec3::new(0.5, 0.75, 0.42), 0.06, 0.02);
    limb(&mut log, Vec3::new(-0.6, 0.05, 0.12), Vec3::new(-0.9, -0.5, 0.36), 0.05, 0.015);
    put(r, log, [0.40, 0.34, 0.27], 0.0, 160.0)?;
    Ok(out)
}

/// Where the small things of one kind lie on an isle.
fn scattered(land: &Land, kind: usize) -> Vec<Mat4> {
    let isle = land.isle;
    if isle.kind == Kind::Concord {
        return Vec::new();
    }
    let area = (isle.size / 440.0).powi(2);
    let tries = [30_000.0, 14_000.0, 16_000.0, 26_000.0, 18_000.0, 5_000.0, 2_600.0][kind] * area;
    let mut out = Vec::new();
    for i in 0..tries as i32 {
        let s = 940 + kind as u32 * 10;
        let q = (Vec2::new(hash(i, 1, s), hash(i, 2, s)) - 0.5) * isle.size * 0.9;
        let h = land.at(q);
        let shore = kind >= 4;
        // (nothing grows in the cobbles or the corn)
        if crate::outer::bare(isle.kind, q) && !shore || isle.kind == Kind::Halcyon && land.plot(q) < 0.0 || isle.kind == Kind::Sawtooth && kind < 4 && h > 7.0 || isle.kind == Kind::Brine && crate::far::pan(q).is_some() || isle.kind == Kind::Ribs && kind < 4 || isle.kind == Kind::Peaks && !shore && crate::sky::trodden(q) {
            continue;
        }
        if shore && !(0.12..1.7).contains(&h) || !shore && !(2.4..80.0).contains(&h) {
            continue;
        }
        // (in patches, not evenly)
        let patch = fbm(q / 11.0, s + 1);
        let enough = match kind { 0 => 0.52, 1 => 0.62, 2 => 0.60, 3 => 0.50, 6 => 0.0, _ => 0.44 };
        if patch < enough || isle.kind == Kind::Cinder && (kind < 4 || kind == 5) || land.road(q).0 < 2.4 || !shore && (land.slope(q).length() > 0.55 || land.plot(q) < -9.0 && isle.kind != Kind::Driftwood) || land.inland(q) < 0.0 {
            continue;
        }
        if isle.kind == Kind::Driftwood && !shore && (q.distance(VILLAGE) < 13.0 || (q - FORT).abs().max_element() < 30.0) {
            continue;
        }
        let k = hash(i, 3, s);
        out.push(Mat4::from_scale_rotation_translation(Vec3::splat(0.7 + 0.6 * hash(i, 4, s)), Quat::from_rotation_z(k * TAU), land.on(q)));
    }
    out
}

/// Leaves, close together: light on top of dark, with gaps to look into. (Grey: the tree's own colour goes over it.)
fn leaf_picture(n: usize) -> Vec<u8> {
    let mut out = vec![[52.0f32, 60.0, 50.0]; n * n];
    let count = 1500i32;
    for i in 0..count {
        let h = |k: i32| hash(i, k, 2850);
        let (cx, cy, a) = (h(1), h(2), h(3) * TAU);
        let (long, wide) = (0.030 + 0.022 * h(4), 0.011 + 0.008 * h(5));
        let over = i as f32 / count as f32;
        let tone = (70.0 + 150.0 * over) * (0.80 + 0.35 * h(6));
        let warm = h(7);
        let reach = (long * n as f32) as i32 + 1;
        let (px, py) = ((cx * n as f32) as i32, (cy * n as f32) as i32);
        for y in -reach..=reach { for x in -reach..=reach {
            let q = Vec2::from_angle(-a).rotate(Vec2::new(x as f32, y as f32) / n as f32);
            let u = q.x / long;
            let side = wide * (1.0 - u * u).max(0.0) * (1.0 - 0.35 * u);
            if u.abs() > 1.0 || q.y.abs() > side { continue }
            // (a rib down the middle, one half in its own shade)
            let k = if q.y.abs() < wide * 0.10 { 1.16 } else if q.y > 0.0 { 1.0 } else { 0.80 } * (1.0 - 0.28 * (q.y.abs() / side.max(1e-5)).powi(4));
            let to = ((py + y).rem_euclid(n as i32) * n as i32 + (px + x).rem_euclid(n as i32)) as usize;
            out[to] = [tone * k * (0.90 + 0.35 * warm), tone * k, tone * k * (0.96 - 0.25 * warm)];
        } }
    }
    out.into_iter().flat_map(|c| [c[0].min(255.0) as u8, c[1].min(255.0) as u8, c[2].min(255.0) as u8, 255]).collect()
}

/// Bark: ridges running up it, broken across.
fn bark_picture(n: usize) -> Vec<u8> {
    (0..n * n).flat_map(|i| {
        let (u, v) = ((i % n) as f32 / n as f32, (i / n) as f32 / n as f32);
        let wave = 0.035 * (v * TAU * 2.0).sin() + 0.02 * (v * TAU * 5.0 + 1.0).sin();
        let ridge = ((u + wave) * TAU * 6.0).sin() * 0.5 + 0.5;
        let cell = hash(((u + wave) * 12.0).floor() as i32 % 12, (v * 14.0).floor() as i32, 2851);
        let across = crate::land::smooth(0.10, 0.0, ((v * 14.0).fract() - 0.5).abs()) * (cell > 0.45) as i32 as f32;
        let k = (0.42 + 0.58 * ridge.powf(0.7)) * (1.0 - 0.45 * across) * (0.82 + 0.3 * cell) * 235.0;
        [k as u8, (k * 0.94) as u8, (k * 0.86) as u8, 255]
    }).collect()
}

/// A broad tree, 1 m tall, one of three shapes: roots spread at its foot, a trunk that bends and forks, and a crown of leafy lumps with
/// loose sprays standing out of them.
fn tree(r: &mut Renderer, shape: usize) -> Result<Vec<(MeshData, Material)>, String> {
    let low = crate::low();
    let lumps: &[(f32, f32, f32, f32)] = match shape {
        // round and full; wide and flat-topped; tall, in tiers
        0 => &[(0.0, 0.0, 0.78, 0.23), (0.21, 0.06, 0.66, 0.18), (-0.18, 0.13, 0.67, 0.18), (-0.05, -0.21, 0.63, 0.18), (0.10, 0.20, 0.72, 0.14), (0.15, -0.14, 0.74, 0.15), (-0.20, -0.08, 0.76, 0.13)],
        1 => &[(0.03, 0.02, 0.80, 0.19), (0.30, 0.05, 0.71, 0.17), (-0.27, 0.12, 0.72, 0.18), (-0.06, -0.29, 0.69, 0.17), (0.12, 0.27, 0.73, 0.16), (0.22, -0.20, 0.75, 0.14), (-0.24, -0.16, 0.77, 0.14)],
        _ => &[(0.0, 0.0, 0.88, 0.15), (0.11, 0.05, 0.73, 0.17), (-0.13, 0.05, 0.69, 0.16), (0.02, -0.15, 0.62, 0.17), (0.13, 0.12, 0.54, 0.15), (-0.12, -0.12, 0.50, 0.14), (-0.06, 0.16, 0.79, 0.12)],
    };
    let mut crown = MeshData::default();
    let (rows, cols) = if low { (7u32, 11u32) } else { (13, 21) };
    for (k, &(x, y, z, big)) in lumps.iter().enumerate() {
        let base = crown.vertices.len() as u32;
        let at = |th: f32, ph: f32| {
            let n = Vec3::new(th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos());
            let rag = 0.90 + 0.13 * (n.x * 7.0 + n.z * 5.0 + k as f32).sin() * (n.y * 8.0 - n.z * 4.0 + 2.0 * k as f32).cos() + 0.16 * (fbm(Vec2::new(n.x * 2.6 + n.z * 1.7 + k as f32 * 9.0, n.y * 2.6 - n.z), 2852) - 0.5);
            (Vec3::new(x, y, z) + n * big * rag * Vec3::new(1.0, 1.0, if n.z < 0.0 { 0.62 } else { 0.86 }), n)
        };
        for i in 0..=rows { for j in 0..=cols {
            let (th, ph) = (i as f32 / rows as f32 * PI, j as f32 / cols as f32 * TAU);
            let (p, n) = at(th, ph);
            // (lit as one crown, not as so many balls)
            let whole = (p - Vec3::new(0.0, 0.0, 0.60)).normalize_or(Vec3::Z);
            crown.vertices.push(Vertex { pos: p.into(), normal: (n * 0.6 + whole * 0.7 + Vec3::Z * 0.15).normalize().into(), uv: [ph / TAU * (big * 9.0).round().max(1.0), th / PI * big * 5.0 + k as f32 * 0.37] });
        } }
        for i in 0..rows { for j in 0..cols { let a = base + i * (cols + 1) + j; let c = a + cols + 1; crown.indices.extend([a, c, a + 1, a + 1, c, c + 1]) } }
        // sprays of leaves past its edge
        for i in 0..if low { 26 } else { 60 } {
            let h = |q: i32| hash(i + k as i32 * 100, q, 2853);
            let (p, n) = at((h(1) * 0.72 + 0.10) * PI, h(2) * TAU);
            let side = n.cross(Vec3::Z).normalize_or(Vec3::X);
            let d = (n + side * (h(3) - 0.5) * 1.4 + Vec3::Z * (h(4) - 0.6)).normalize();
            let s = d.cross(n + Vec3::Z * 0.3).normalize_or(side);
            let (long, wide) = (0.050 + 0.035 * h(5), 0.019 + 0.012 * h(6));
            let base = crown.vertices.len() as u32;
            let from = p - n * 0.012;
            for (q, u) in [(from, [0.1, 0.1]), (from + d * long * 0.5 + s * wide, [0.2, 0.1]), (from + d * long * 0.5 - s * wide, [0.1, 0.2]), (from + d * long - Vec3::Z * 0.008, [0.2, 0.2])] {
                crown.vertices.push(Vertex { pos: q.into(), normal: (n + Vec3::Z * 0.5).normalize().into(), uv: [u[0] + h(7), u[1] + h(8)] });
            }
            crown.indices.extend([0, 1, 2, 1, 3, 2].map(|q| base + q));
        }
    }
    let mut b = Builder::new();
    let round = if low { 7 } else { 12 };
    let wood = b.mesh(Surface::Timber);
    let lean = [0.02f32, -0.03, 0.01][shape.min(2)];
    let fork = Vec3::new(lean, 0.01, [0.42f32, 0.46, 0.40][shape.min(2)]);
    crate::far::tube(wood, &[Vec3::new(0.0, 0.0, -0.05), Vec3::new(0.0, 0.0, 0.03), Vec3::new(-lean * 0.6, 0.006, 0.18), fork, Vec3::new(lean * 0.5, 0.0, 0.62)], |t| 0.036 * (1.0 - 0.62 * t) + 0.030 * (1.0 - t * 7.0).max(0.0), round);
    for i in 0..5 { let a = i as f32 * 1.257 + shape as f32; let d = Vec3::new(a.cos(), a.sin(), 0.0); crate::far::tube(wood, &[d * 0.018 + Vec3::Z * 0.07, d * 0.055 + Vec3::Z * 0.022, d * 0.11 - Vec3::Z * 0.02], |t| 0.020 - 0.012 * t, if low { 5 } else { 8 }) }
    for (i, &(x, y, z, _)) in lumps.iter().enumerate().skip(1) {
        let from = Vec3::new(0.0, 0.0, 0.0).lerp(fork, 0.72 + 0.05 * (i % 4) as f32);
        let to = Vec3::new(x, y, z);
        crate::far::tube(wood, &[from, from.lerp(to, 0.45) - Vec3::new(x, y, 0.0) * 0.08, to], |t| 0.017 - 0.011 * t, if low { 5 } else { 8 });
    }
    let n = if low { 128 } else { 512 };
    let leaves = r.add_texture(&leaf_picture(n * 2), n as u32 * 2, n as u32 * 2)?;
    let bark = r.add_texture(&bark_picture(n), n as u32, n as u32)?;
    let green = [[0.150f32, 0.335, 0.075], [0.175, 0.335, 0.065], [0.125, 0.305, 0.090]][shape.min(2)];
    Ok(vec![
        (crown, Material { color: [green[0], green[1], green[2], 1.0], roughness: 0.9, texture: Some(leaves), double_sided: true, sway: 0.003, ..Material::default() }),
        (b.finish().parts.remove(0).1, Material { color: [0.30, 0.225, 0.150, 1.0], roughness: 0.95, texture: Some(bark), sway: 0.003, ..Material::default() }),
    ])
}

pub fn sea() -> Water {
    if crate::low() {
        // small waves only: the open sea's real swell costs a small card more than the whole island
        // (a sheet that goes along with you: one as wide as the world lay metres too high or low at its far ends)
        return Water { center: Vec3::ZERO, size: [34000.0, 34000.0], absorb: [0.55, 0.13, 0.065], color: [0.006, 0.085, 0.15], roughness: 0.14, ripples: 0.9, ripple_size: 3.2, flow: [0.5, 0.25], refraction: 0.0, reflections: 0.0, caustics: 0.0, planar: false, foam: 0.5, ocean: None, ..Water::default() };
    }
    // (flat: the engine bends it from the middle of the map, which laid it 7 m too low in the South Sea)
    // clear tropical water: turquoise over sand, deep blue further out
    Water { center: Vec3::ZERO, size: [96_000.0, 96_000.0], absorb: [0.36, 0.062, 0.042], color: [0.004, 0.060, 0.095], roughness: 0.06, ripples: 0.8, ripple_size: 1.6, refraction: 0.45, reflections: 1.0, caustics: 0.75, foam: 0.40, planar: false, ocean: Some(Ocean { height: 0.55, wind: 1.2, open: 0.6, round: 0.0, ..Ocean::default() }), ..Water::default() }
}

/// A cargo cart on its side: one wheel on, one lying by it, its crates burst open. About 3 m long.
fn cart() -> Building {
    let mut b = Builder::new();
    let wheel = |b: &mut Builder, at: Mat4| {
        let (_, q, c) = at.to_scale_rotation_translation();
        for k in 0..12 {
            let a = Quat::from_rotation_y(k as f32 / 12.0 * TAU);
            b.boxr(Surface::Timber, c + q * (a * Vec3::Z * 0.55), Vec3::new(0.32, 0.09, 0.10), q * a);
            if k % 2 == 0 {
                b.boxr(Surface::Timber, c + q * (a * Vec3::Z * 0.28), Vec3::new(0.05, 0.05, 0.52), q * a);
            }
        }
        b.boxr(Surface::Iron, c, Vec3::new(0.16, 0.18, 0.16), q);
    };
    b.boxr(Surface::Door, Vec3::ZERO, Vec3::new(2.5, 1.3, 0.09), Quat::IDENTITY);
    for s in [-1.0f32, 1.0] {
        b.boxr(Surface::Door, Vec3::new(0.0, s * 0.65, 0.26), Vec3::new(2.5, 0.06, 0.46), Quat::IDENTITY);
        b.boxr(Surface::Door, Vec3::new(s * 1.25, 0.0, 0.26), Vec3::new(0.06, 1.3, 0.46), Quat::IDENTITY);
        b.boxr(Surface::Timber, Vec3::new(2.1, s * 0.4, -0.02), Vec3::new(1.9, 0.08, 0.08), Quat::from_rotation_y(0.12));
    }
    wheel(&mut b, Mat4::from_translation(Vec3::new(-0.4, 0.80, 0.0)));
    wheel(&mut b, Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_y(0.3), Vec3::new(0.6, -1.7, -0.36)));
    for (k, (x, y, z)) in [(-0.6f32, 0.1f32, 0.34f32), (0.3, -0.2, 0.32)].into_iter().enumerate() {
        b.boxr(Surface::Door, Vec3::new(x, y, z), Vec3::new(0.62, 0.52, 0.48), Quat::from_rotation_z(k as f32 * 0.8) * Quat::from_rotation_x(k as f32 * 0.25));
    }
    b.finish()
}

/// What there is of a mesh in triangles with a side at least so long, and only the corners those use.
fn coarse(m: &MeshData, least: f32) -> MeshData {
    let mut out = MeshData::default();
    let mut was = std::collections::HashMap::new();
    for t in m.indices.chunks_exact(3) {
        let p = [t[0], t[1], t[2]].map(|k| Vec3::from(m.vertices[k as usize].pos));
        if p[0].distance(p[1]).max(p[1].distance(p[2])).max(p[2].distance(p[0])) < least { continue }
        for k in t { let n = *was.entry(*k).or_insert_with(|| { out.vertices.push(m.vertices[*k as usize]); out.vertices.len() as u32 - 1 }); out.indices.push(n) }
    }
    out
}

/// A mesh in squares `size` metres across, each only the corners it uses.
fn pieces(m: &MeshData, size: f32) -> Vec<MeshData> {
    let mut by: std::collections::BTreeMap<(i32, i32), (MeshData, std::collections::HashMap<u32, u32>)> = Default::default();
    for t in m.indices.chunks_exact(3) {
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let c = t.iter().map(|&i| Vec3::from(m.vertices[i as usize].pos)).sum::<Vec3>() / 3.0;
        let (to, seen) = by.entry(((c.x / size).floor() as i32, (c.y / size).floor() as i32)).or_default();
        for &i in t {
            let k = *seen.entry(i).or_insert_with(|| { to.vertices.push(m.vertices[i as usize]); to.vertices.len() as u32 - 1 });
            to.indices.push(k);
        }
    }
    by.into_values().map(|p| p.0).collect()
}

/// Blades fanning out from a point.
fn blades(n: usize, wide: f32, tall: f32, out: f32, seed: u32) -> MeshData {
    let mut m = MeshData::default();
    for i in 0..n {
        let k = hash(i as i32, 0, seed);
        let a = i as f32 / n as f32 * TAU + k;
        let (d, side) = (Vec3::new(a.cos(), a.sin(), 0.0), Vec3::new(-a.sin(), a.cos(), 0.0));
        let from = d * out * 0.35 * hash(i as i32, 1, seed);
        let (h, o) = (tall * (0.6 + 0.4 * k), out * (0.5 + 0.5 * hash(i as i32, 2, seed)));
        let base = m.vertices.len() as u32;
        for (t, w) in [(0.0f32, 1.0f32), (0.55, 0.75), (1.0, 0.0)] {
            let c = from + d * o * t * t + Vec3::Z * h * (1.0 - (1.0 - t).powi(2));
            for s in [-1.0f32, 1.0] {
                m.vertices.push(Vertex { pos: (c + side * wide * w * 0.5 * s).into(), normal: (Vec3::Z + d * 0.45).normalize().into(), uv: [0.0; 2] });
            }
        }
        m.indices.extend([0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4].map(|k| base + k));
    }
    m
}

fn tuft() -> MeshData {
    if crate::low() {
        return blades(7, 0.050, 0.40, 0.30, 3);
    }
    blades(13, 0.030, 0.40, 0.30, 3)
}

fn bush() -> MeshData {
    let mut m = blades(46, 0.16, 0.95, 0.95, 8);
    let low = blades(30, 0.17, 0.5, 1.0, 12);
    let base = m.vertices.len() as u32;
    m.vertices.extend(low.vertices);
    m.indices.extend(low.indices.iter().map(|i| i + base));
    m
}
