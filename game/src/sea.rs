//! The sea as it moves: its waves lie down in the shallows and break on every beach (from a map of how deep it is and how far
//! off the shore), and boats and swimmers ride them. Only on a strong graphics card; a small laptop's sea is flat.

use crate::land::{smooth, Land};
use crate::place::sea;
use glam::{Quat, Vec2, Vec3};
use hearth_game::MoreWater;
use hearth_render::{Renderer, TextureId};
use hearth_world::{Entity, Time, Transform, World};

/// Cells a side in an isle's shore map.
const N: usize = 900;

/// How deep it is round an isle, and how far off the shore.
pub struct Shore {
    mid: Vec2,
    wide: f32,
    cells: Vec<[f32; 2]>,
    pub map: Option<TextureId>,
    isle: usize,
}

impl Shore {
    pub fn new(land: &Land, isle: usize) -> Shore {
        let wide = land.isle.span() + 320.0;
        let cell = wide / N as f32;
        let mut deep = vec![0.0f32; N * N];
        for (i, d) in deep.iter_mut().enumerate() {
            let p = (Vec2::new((i % N) as f32 + 0.5, (i / N) as f32 + 0.5) / N as f32 - 0.5) * wide + land.isle.mid();
            let inside = land.isle.within(p);
            *d = if inside { -land.at(p) } else { -crate::isles::wall_height(p + land.isle.at()).max(land.isle.height(p)) };
        }
        // how far it is to dry land: passed along from cell to cell, there and back
        let mut off: Vec<f32> = deep.iter().map(|d| if *d <= 0.0 { 0.0 } else { 1e6 }).collect();
        for back in [false, true] {
            for k in 0..N * N {
                let i = if back { N * N - 1 - k } else { k };
                let (x, y, s) = ((i % N) as i32, (i / N) as i32, if back { -1 } else { 1 });
                for (dx, dy, far) in [(-1, 0, 1.0f32), (0, -1, 1.0), (-1, -1, 1.414), (1, -1, 1.414)] {
                    let (a, b) = (x + dx * s, y + dy * s);
                    if (0..N as i32).contains(&a) && (0..N as i32).contains(&b) {
                        off[i] = off[i].min(off[b as usize * N + a as usize] + far * cell);
                    }
                }
            }
        }
        // (open sea at the map's edge, so nothing changes where it ends)
        let cells = (0..N * N).map(|i| {
            let e = ((i % N).min(N - 1 - i % N)).min((i / N).min(N - 1 - i / N)) as f32 * cell;
            let k = smooth(60.0, 4.0, e);
            [deep[i].max(0.0) * (1.0 - k) + 40.0 * k, off[i].min(400.0) * (1.0 - k) + 300.0 * k]
        }).collect();
        Shore { mid: land.isle.middle(), wide, cells, map: None, isle }
    }

    pub fn upload(&mut self, r: &mut Renderer) -> Result<(), String> {
        let byte = |v: f32, most: f32| (v / most * 255.0).clamp(0.0, 255.0) as u8;
        let rgba: Vec<u8> = self.cells.iter().flat_map(|c| [byte(c[0], 25.5), byte(c[1], 255.0), 0, 255]).collect();
        self.map = Some(r.add_data_texture(&rgba, N as u32, N as u32, hearth_render::DataKind::Linear)?);
        Ok(())
    }

    fn at(&self, p: Vec2) -> [f32; 2] {
        let g = ((p - self.mid) / self.wide + 0.5) * N as f32 - 0.5;
        if g.min_element() < 0.0 || g.max_element() >= (N - 1) as f32 {
            return [100.0, 1000.0];
        }
        self.cells[g.y as usize * N + g.x as usize]
    }
}

/// The shore of the isle you're at, and what floats there.
pub struct Sea {
    pub shores: Vec<Shore>,
    /// Each boat: its body, where it lies, which way, how long it is, and the isle it's at.
    pub boats: Vec<(Entity, Vec3, Quat, f32, usize)>,
}

impl Sea {
    fn shore(&self, p: Vec2) -> [f32; 2] {
        let n = crate::isles::nearest(p);
        self.shores.iter().find(|s| s.isle == n).map_or([100.0, 1000.0], |s| s.at(p))
    }
}

/// How high the waves stand just now, trough to crest (metres).
pub struct Swell(pub f32);

/// By the isles; and what a musician at sea sings it down to.
pub const MILD: f32 = 0.55;
pub const SUNG: f32 = 0.16;
/// How much higher they stand out in the open, in a hard wind.
const MORE: f32 = 1.35;

pub fn swell(w: &World) -> f32 {
    w.resource::<Swell>().map_or(MILD, |s| s.0)
}

/// 0 by the isles, 1 the worst there is in the East Sea (and near twice that in the Wild Water).
pub fn rough(w: &World) -> f32 {
    ((swell(w) - MILD) / MORE).clamp(0.0, 1.8)
}

/// How far out in the open a place is (0 by any isle, 1 well out).
pub fn out(p: Vec2) -> f32 {
    let off = crate::isles::ISLES.iter().map(|i| p.distance(i.middle()) - i.span() * 0.5).fold(f32::MAX, f32::min);
    crate::land::smooth(90.0, 330.0, off)
}

pub use crate::weather::belt;

/// The sea gets up out between the isles, and lies down by them and for a musician. (Only under sail: at anchor her decks are
/// still, so the waves have to be too.)
fn settle(w: &mut World) {
    let (dt, t) = w.resource::<Time>().map_or((0.0, 0.0), |t| (t.delta, t.elapsed as f32));
    let Some(p) = w.resource::<crate::play::Play>() else { return };
    let ship = w.resource::<crate::ship::Ship>();
    let helm = ship.and_then(|s| s.helm.as_ref()).map(|h| h.at);
    let aboard = helm.is_some() || w.get::<Transform>(p.captain).zip(ship).is_some_and(|(t, s)| s.owned && s.aboard(t.translation));
    let want = match (p.story.class, helm) {
        (_, Some(at)) if belt(at) > 0.5 => 0.05,
        (Some(crate::story::Class::Musician), _) if aboard => SUNG,
        (_, Some(at)) if crate::weather::wild(at) > 0.0 => { let k = crate::weather::wild(at); MILD + (crate::weather::at(at, t).high - MILD) * k }
        (_, Some(at)) => MILD + MORE * out(at) * (0.45 + 0.55 * crate::land::smooth(0.44, 0.85, crate::sail::wind(t).1)),
        _ => MILD,
    };
    let now = swell(w);
    w.insert_resource(Swell(now + (want - now) * (1.0 - (-dt / if want < MILD || helm.is_some_and(|h| crate::weather::wild(h) > 0.0) || helm.is_none() { 1.6 } else { 4.0 }).exp())));
}

/// The water with its waves as they are just now, clearer when it's looked through from inside.
fn water(w: &World) -> hearth_render::water::Water {
    let mut s = seen(w);
    crate::temples::clear(w, &mut s);
    s
}

fn seen(w: &World) -> hearth_render::water::Water {
    let (mut s, high) = (sea(), swell(w));
    if let Some(o) = &mut s.ocean {
        o.height = high;
    }
    // the Calm Belt's is glassy and pale
    let k = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.captain)).map_or(0.0, |t| belt(t.translation.truncate()));
    if k > 0.0 {
        let to = |a: &mut [f32; 3], b: [f32; 3]| a.iter_mut().zip(b).for_each(|(a, b)| *a += (b - *a) * k);
        to(&mut s.color, [0.012, 0.150, 0.150]);
        to(&mut s.absorb, [0.30, 0.050, 0.055]);
        s.ripples *= 1.0 - 0.6 * k;
    }
    // (on a small card there's only the ripples to tell it by)
    s.ripples *= if s.ocean.is_some() { (high / MILD).clamp(0.45, 1.25) } else { (high / MILD).clamp(0.30, 1.9) };
    s
}

/// How high the sea stands at a place just now, over its level.
pub fn rise(w: &World, p: Vec2) -> f32 {
    let Some(s) = w.resource::<Sea>() else { return 0.0 };
    let Some(ocean) = seen(w).ocean else { return 0.0 };
    let [deep, off] = s.shore(p);
    ocean.at(p.x, p.y, w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32), ocean.open_over(deep, off)).0
}

/// Each frame: the shore's map for the isle you're at, and the boats on the waves.
pub fn system(w: &mut World) {
    settle(w);
    let mut water = water(w);
    let Some(s) = w.remove_resource::<Sea>() else {
        // (the small card's sea is a sheet that goes along with you)
        let eye = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.captain)).map_or(Vec2::ZERO, |t| t.translation.truncate());
        water.center = ((eye / 500.0).round() * 500.0).extend(0.0);
        w.insert_resource(MoreWater(vec![water]));
        return;
    };
    let t = w.resource::<Time>().map_or(0.0, |t| t.elapsed as f32);
    let eye = w.resource::<crate::play::Play>().and_then(|p| w.get::<Transform>(p.camera)).map_or(Vec2::ZERO, |t| t.translation.truncate());
    if let Some(o) = &mut water.ocean {
        let n = crate::isles::nearest(eye);
        let [deep, off] = s.shore(eye);
        o.open = o.open_over(deep, off);
        if let Some(shore) = s.shores.iter().find(|s| s.isle == n) {
            (o.shore, o.shore_center, o.shore_size) = (shore.map, shore.mid.into(), [shore.wide; 2]);
        }
        for (e, at, turn, long, isle) in &s.boats {
            if *isle != n {
                continue;
            }
            let [deep, off] = s.shore(at.truncate());
            let (up, slope) = o.at(at.x, at.y, t, o.open_over(deep.max(1.2), off.max(12.0)));
            // a long hull rides over the short waves
            let k = (6.0 / long).min(1.0);
            let roll = (t * 0.9 + at.x * 0.7).sin() * 0.022 * (8.0 / long).min(1.0);
            if let Some(b) = w.get_mut::<Transform>(*e) {
                b.translation = *at + Vec3::Z * up * (0.45 + 0.5 * k);
                b.rotation = Quat::from_rotation_arc(Vec3::Z, Vec3::new(-slope[0] * k, -slope[1] * k, 1.0).normalize()) * *turn * Quat::from_rotation_x(roll);
            }
        }
    }
    w.insert_resource(MoreWater(vec![water]));
    w.insert_resource(s);
}
