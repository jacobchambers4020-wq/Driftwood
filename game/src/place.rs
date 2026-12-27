//! What stands on the island: the harbour, village, fort, ships, wreck, rocks, palms and grass. The buildings, ships and
//! rocks are made by Hearth's own builders; this file only says where they go.

use crate::land::{fbm, hash, inland, plot, road, Land, FORT, PASS, SIZE, VILLAGE};
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_game::town::{Builder, Building, Pictures, Surface};
use hearth_game::{crag, grand::harbor, landmarks, Model, MoreInstanced, MoreWater};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_render::water::{Ocean, Water};
use hearth_render::{Instanced, Material, MeshData, Renderer, Vertex};
use hearth_world::{Transform, World};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The pier's walk is this high over the sea.
pub const DECK: f32 = 1.75;

#[derive(Default)]
pub struct Place {
    /// Everything built, one mesh for each surface.
    parts: Vec<(Surface, MeshData)>,
    solid: (Vec<Vec3>, Vec<[u32; 3]>),
    pub palms: [Vec<Mat4>; 3],
    bushes: Vec<Mat4>,
    /// Where the pier starts and ends (y; it runs south along x = 0).
    pub pier: (f32, f32),
    pub cart: Vec3,
}

impl Place {
    fn add(&mut self, b: Building, at: Mat4, solid: bool) {
        for (s, m) in b.parts {
            let i = self.parts.iter().position(|(k, _)| *k == s).unwrap_or_else(|| { self.parts.push((s, MeshData::default())); self.parts.len() - 1 });
            let to = &mut self.parts[i].1;
            let base = to.vertices.len() as u32;
            to.vertices.extend(m.vertices.iter().map(|v| Vertex { pos: at.transform_point3(v.pos.into()).into(), normal: at.transform_vector3(v.normal.into()).normalize_or(Vec3::Z).into(), uv: v.uv }));
            to.indices.extend(m.indices.iter().map(|k| base + k));
            if !solid || matches!(s, Surface::Leaf | Surface::Bloom | Surface::Banner | Surface::Awning) {
                continue;
            }
            let base = self.solid.0.len() as u32;
            self.solid.0.extend(m.vertices.iter().map(|v| at.transform_point3(v.pos.into())));
            self.solid.1.extend(m.indices.chunks_exact(3).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).map(|t| [base + t[0], base + t[1], base + t[2]]));
        }
    }

    /// A thin upright post nobody can walk through (a palm's trunk).
    fn post(&mut self, at: Vec3, r: f32, h: f32) {
        let mut b = Builder::new();
        b.cyl(Surface::Timber, at, r, h, 6, true);
        let base = self.solid.0.len() as u32;
        let m = &b.parts[0].1;
        self.solid.0.extend(m.vertices.iter().map(|v| Vec3::from(v.pos)));
        self.solid.1.extend(m.indices.chunks_exact(3).map(|t| [base + t[0], base + t[1], base + t[2]]));
    }

    pub fn new(land: &Land) -> Place {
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
        // ships: the Rose of Brine alongside the landing, fishing boats, a wreck on the east beach
        p.add(harbor::tall_ship(7, 36.0, false), Mat4::from_translation(Vec3::new(0.0, end - 6.6, 0.0)), true);
        for (k, (x, y, yaw)) in [(-6.2f32, 24.0f32, 1.4f32), (6.0, 30.0, 1.75), (-6.4, 40.0, 1.6), (17.5, 11.0, 0.5)].into_iter().enumerate() {
            p.add(landmarks::boat(3 + k as u64 * 5, 7.0), Mat4::from_rotation_translation(Quat::from_rotation_z(yaw), Vec3::new(x, end + y, 0.0)), true);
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
            let q = (Vec2::new(hash(i, 1, 90), hash(i, 2, 90)) - 0.5) * SIZE * 0.86;
            let (d, k) = (inland(q), hash(i, 3, 90));
            let shallows = (-20.0..-3.0).contains(&d) && k < 0.20 && q.x.abs() > 24.0;
            let foot = land.slope(q).length() > 0.5 && k < 0.30;
            if (shallows || foot) && plot(q) > 6.0 && road(q).0 > 6.0 {
                let s = 0.6 + hash(i, 4, 90) * if shallows { 2.2 } else { 1.7 };
                rock(q.x, q.y, Vec3::new(s, s * 0.8, s * (0.7 + 0.5 * k)));
            }
        }
        p.add(rocks.finish(), Mat4::IDENTITY, true);

        // palms along the beaches and round the houses; bushes inland
        for i in 0..1500 {
            let q = (Vec2::new(hash(i, 1, 30), hash(i, 2, 30)) - 0.5) * SIZE * 0.8;
            let (d, h, k) = (inland(q), land.at(q), hash(i, 3, 30));
            if d < 5.0 || road(q).0 < 4.0 || plot(q) < 1.0 || land.slope(q).length() > 0.6 || h > 20.0 {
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
        p
    }

    /// The solid world: the ground and everything built on it.
    pub fn solid(&self, w: &mut World, land: &Land) {
        let n = crate::land::POINTS as u32;
        let g = w.spawn_named("Ground", Transform::default());
        w.insert(g, Body::Fixed);
        w.insert(g, Shape::new(ShapeKind::Heights { columns: n, rows: n, heights: land.heights.clone(), size: Vec2::splat(SIZE) }));
        let b = w.spawn_named("Built", Transform::default());
        w.insert(b, Body::Fixed);
        w.insert(b, Shape::new(ShapeKind::Mesh { vertices: self.solid.0.clone(), triangles: self.solid.1.clone() }));
    }

    pub fn triangles(&self) -> usize {
        self.parts.iter().map(|(_, m)| m.indices.len() / 3).sum()
    }

    /// Puts it all on the graphics card and into the world.
    pub fn draw(self, w: &mut World, r: &mut Renderer, land: &Land, fine: usize) -> Result<(), String> {
        let low = crate::low();
        // (a small laptop gets the ground with its shadows already painted in)
        let texture = Some(if low {
            let p = image::load_from_memory(include_bytes!("../data/ground_low.jpg")).map_err(|e| e.to_string())?.to_rgba8();
            r.add_texture(&p, p.width(), p.height())?
        } else {
            r.add_texture(&land.picture(fine), fine as u32, fine as u32)?
        });
        let g = w.find("Ground").ok_or("the ground isn't there")?;
        let whole = if low { land.mesh(148, true) } else { land.mesh(crate::land::POINTS, false) };
        let shader = if crate::low() { None } else { Some(r.add_material_shader(include_str!("../data/ground.wgsl"))?) };
        let material = Material { color: [1.0; 4], roughness: 0.96, texture, shader, ..Material::default() };
        if low {
            for m in pieces(&whole, 62.0) {
                let mesh = r.add_mesh(&m)?;
                let e = w.spawn_named("Ground piece", Transform::default());
                w.insert(e, Model { mesh, material });
            }
        } else {
            let mesh = r.add_mesh(&whole)?;
            w.insert(g, Model { mesh, material });
        }

        let pictures = Pictures::make(if crate::low() { 256 } else { 512 });
        for (s, m) in &self.parts {
            let rgba = pictures.pictures.iter().find(|p| p.0 == *s).map(|p| &p.1).ok_or("a surface has no picture")?;
            let texture = Some(r.add_texture(rgba, pictures.size, pictures.size)?);
            let (color, roughness, metallic) = match s {
                Surface::Glass => ([0.55, 0.75, 0.80, 1.0], 0.12, 0.0),
                Surface::Gold => ([1.0; 4], 0.35, 0.8),
                Surface::Iron => ([1.0; 4], 0.5, 0.6),
                // sun-bleached wood, red mountain rock, sailcloth
                Surface::Timber => ([1.65, 1.55, 1.45, 1.0], 0.85, 0.0),
                Surface::Door => ([1.2, 1.1, 1.0, 1.0], 0.85, 0.0),
                Surface::Rock => ([1.05, 0.72, 0.56, 1.0], 0.95, 0.0),
                Surface::Awning => ([1.15, 1.02, 0.86, 1.0], 0.95, 0.0),
                Surface::Shutter => ([0.30, 0.62, 0.62, 1.0], 0.8, 0.0),
                _ => ([1.0; 4], 0.9, 0.0),
            };
            let glow = if s.glows() { [0.9, 0.55, 0.25] } else { [0.0; 3] };
            let material = Material { color, roughness, metallic, emissive: glow, emissive_map: s.glows().then_some(texture).flatten(), texture, double_sided: matches!(s, Surface::Awning | Surface::Banner | Surface::Leaf | Surface::Thatch), ..Material::default() };
            // (in pieces on a small card, so what's behind you or behind the hill costs nothing)
            for m in if low { pieces(m, 70.0) } else { vec![m.clone()] } {
                let mesh = r.add_mesh(&m)?;
                let e = w.spawn_named(&format!("Built {s:?}"), Transform::default());
                w.insert(e, Model { mesh, material });
            }
        }

        let mut copies = Vec::new();
        for (k, places) in self.palms.iter().enumerate() {
            let set = r.add_instances(places)?;
            let (fronds, trunk) = landmarks::palm(k as u64 * 17 + 3, 1.0);
            let leaf = Material { color: [0.105, 0.20, 0.045, 1.0], roughness: 0.7, double_sided: true, sway: 0.004, ..Material::default() };
            let bark = Material { color: [0.36, 0.27, 0.18, 1.0], roughness: 0.95, sway: 0.004, ..Material::default() };
            for (mesh, material) in [(fronds, leaf), (trunk, bark)] {
                let near = if low { 26.0 } else { 0.0 };
                copies.push(Instanced { mesh: r.add_mesh(&mesh)?, material, set, max_distance: near, min_distance: 0.0, crowd: None });
                if low {
                    // further off: a few of its triangles
                    let simple = hearth_assets::lod::lods(&mesh).into_iter().nth(1).unwrap_or(mesh);
                    copies.push(Instanced { mesh: r.add_mesh(&simple)?, material, set, max_distance: 0.0, min_distance: near, crowd: None });
                }
            }
        }
        let set = r.add_instances(&self.bushes)?;
        copies.push(Instanced { mesh: r.add_mesh(&bush())?, material: Material { color: [0.09, 0.155, 0.035, 1.0], roughness: 0.9, double_sided: true, sway: 0.02, ..Material::default() }, set, max_distance: if crate::low() { 80.0 } else { 170.0 }, min_distance: 0.0, crowd: None });
        // grass: tufts where the ground is green, thickest off the paths
        let mut tufts = Vec::new();
        for i in 0..if crate::low() { 110_000 } else { 260_000 } {
            let q = (Vec2::new(hash(i, 1, 50), hash(i, 2, 50)) - 0.5) * SIZE * 0.72;
            let h = land.at(q);
            if h > 2.3 && h < 24.0 && road(q).0 > 2.6 && q.distance(VILLAGE) > 13.0 && land.slope(q).length() < 0.6 && fbm(q / 12.0, 51) > 0.30 && !(q.distance(FORT) < 40.0 && (q - FORT).abs().max_element() < 29.0) {
                let k = hash(i, 3, 50);
                tufts.push(Mat4::from_scale_rotation_translation(Vec3::new(1.0, 1.0, 0.7 + k * 0.7), Quat::from_rotation_z(k * TAU * 7.0), land.on(q)));
            }
        }
        let set = r.add_instances(&tufts)?;
        copies.push(Instanced { mesh: r.add_mesh(&tuft())?, material: Material { color: if crate::low() { [0.21, 0.30, 0.07, 1.0] } else { [0.115, 0.175, 0.035, 1.0] }, roughness: 0.9, double_sided: true, no_shadow: true, sway: 0.05, ..Material::default() }, set, max_distance: if crate::low() { 24.0 } else { 75.0 }, min_distance: 0.0, crowd: None });
        w.insert_resource(MoreInstanced(copies));
        w.insert_resource(MoreWater(vec![sea()]));
        Ok(())
    }
}

pub fn sea() -> Water {
    if crate::low() {
        // small waves only: the open sea's real swell costs a small card more than the whole island
        return Water { center: Vec3::ZERO, size: [9000.0, 9000.0], absorb: [0.55, 0.13, 0.065], color: [0.006, 0.085, 0.15], roughness: 0.14, ripples: 0.9, ripple_size: 3.2, flow: [0.5, 0.25], refraction: 0.0, reflections: 0.0, caustics: 0.0, planar: false, foam: 0.5, ocean: None, ..Water::default() };
    }
    Water { center: Vec3::ZERO, size: [24000.0, 24000.0], absorb: [0.42, 0.075, 0.05], color: [0.008, 0.10, 0.13], foam: 0.6, planar: false, ocean: Some(Ocean { height: 0.35, wind: 1.2, open: 0.6, round: crate::land::PLANET, ..Ocean::default() }), ..Water::default() }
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
