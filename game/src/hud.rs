//! What's drawn over the game: a compass, the quest, stamina, talk, the map and the pause screen.

use crate::isles::{Kind, ISLES, SEAS};
use crate::land::Land;
use crate::play::{heading, where_is, Play, PAGE};
use crate::bench::{list, NEEDS, STUFF};
use crate::sail;
use crate::ship::{Lies, Ship, PRICES, ROWS};
use crate::story::{Class, Who, THINGS};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Stroke};
use hearth_game::Orbit;
use hearth_world::{Transform, World};
use std::f32::consts::{PI, TAU};

pub const CREAM: Color32 = Color32::from_rgb(244, 232, 206);
pub const GOLD: Color32 = Color32::from_rgb(232, 190, 104);
pub const INK: Color32 = Color32::from_rgba_premultiplied(10, 16, 20, 205);

pub fn words(p: &egui::Painter, at: egui::Pos2, a: Align2, s: &str, size: f32, c: Color32) {
    p.text(at + vec2(1.0, 1.5), a, s, FontId::proportional(size), Color32::from_black_alpha(190));
    p.text(at, a, s, FontId::proportional(size), c);
}

fn diamond(g: &egui::Painter, c: egui::Pos2, r: f32) {
    g.add(egui::Shape::convex_polygon(vec![c - vec2(0.0, r), c + vec2(r * 0.72, 0.0), c + vec2(0.0, r), c - vec2(r * 0.72, 0.0)], GOLD, Stroke::new(r * 0.16, Color32::from_black_alpha(200))));
}

/// The island's map as a small picture (sea where the ground's under water).
pub fn map_picture(land: &Land, n: usize) -> egui::ColorImage {
    let rgba = land.picture(n);
    let mut out = Vec::with_capacity(n * n);
    for y in (0..n).rev() {
        for x in 0..n {
            let q = (glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / n as f32 - 0.5) * land.isle.span() + land.isle.mid();
            let h = land.at(q);
            let i = (y * n + x) * 4;
            let shade = (1.0 + land.slope(q).dot(glam::Vec2::new(0.35, -0.35))).clamp(0.6, 1.3) * if land.isle.kind == Kind::Concord && h > 40.0 && h < 600.0 { 0.62 } else { 1.0 };
            let c = |k: usize| (rgba[i + k] as f32 * shade).min(255.0) as u8;
            out.push(if h > 0.0 { Color32::from_rgb(c(0), c(1), c(2)) } else { let d = (1.0 + h / 9.0).clamp(0.0, 1.0); Color32::from_rgb((22.0 + 60.0 * d) as u8, (72.0 + 88.0 * d) as u8, (98.0 + 66.0 * d) as u8) });
        }
    }
    egui::ColorImage::new([n, n], out)
}

/// The chart of this part of the sea: every isle where it lies, and the Great Wall.
fn chart(lands: &[Land], n: usize, sea: usize) -> egui::ColorImage {
    let mut out = Vec::with_capacity(n * n);
    let ink = |c: [f32; 3], k: f32| Color32::from_rgb((c[0] * k).min(255.0) as u8, (c[1] * k).min(255.0) as u8, (c[2] * k).min(255.0) as u8);
    for y in (0..n).rev() {
        for x in 0..n {
            let q = (glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / n as f32 - 0.5) * SEAS[sea].2 + SEAS[sea].1;
            // (not the one that swims)
            let off = |n: usize| q.distance(ISLES[n].middle()) - ISLES[n].span() * 0.5;
            let i = (0..ISLES.len()).filter(|n| *n != crate::roam::TURTLE).min_by(|&a, &b| off(a).total_cmp(&off(b))).unwrap_or(0);
            let p = q - ISLES[i].at();
            let within = ISLES[i].within(p);
            let h = if within { lands[i].at(p) } else { crate::isles::wall_height(q) };
            let paper = 0.95 + 0.07 * crate::land::fbm(q / 90.0, 900);
            out.push(if h > 0.0 {
                let s = if within { lands[i].slope(p) } else { glam::Vec2::new(crate::isles::wall_height(q + glam::Vec2::X * 9.0) - h, crate::isles::wall_height(q + glam::Vec2::Y * 9.0) - h) / 9.0 };
                let light = (1.0 + s.dot(glam::Vec2::new(0.35, -0.35))).clamp(0.55, 1.25) * paper;
                match ISLES[i].kind {
                    Kind::Concord if h > 400.0 => ink([206.0, 194.0, 170.0], light),
                    _ if !within || ISLES[i].kind == Kind::Concord => ink([150.0, 122.0, 98.0], light),
                    Kind::Cinder => ink([112.0, 92.0, 84.0], light),
                    Kind::Greenmantle => ink([112.0, 146.0, 82.0], light),
                    Kind::Halcyon => ink([176.0, 162.0, 120.0], light),
                    Kind::Downs => ink([176.0, 178.0, 96.0], light),
                    Kind::Sawtooth => ink([104.0, 104.0, 108.0], light),
                    Kind::Tangle => ink([104.0, 116.0, 78.0], light),
                    Kind::Hollow => ink([126.0, 160.0, 146.0], light),
                    Kind::Bells => ink([158.0, 150.0, 138.0], light),
                    Kind::Brine => ink([232.0, 206.0, 200.0], light),
                    Kind::Ribs => ink([220.0, 184.0, 128.0], light),
                    Kind::Cutlass => ink([164.0, 104.0, 78.0], light),
                    Kind::Shellback => ink([146.0, 126.0, 74.0], light),
                    Kind::Petal => ink([222.0, 158.0, 172.0], light),
                    Kind::Kites if h < 40.0 => ink([150.0, 160.0, 98.0], light),
                    Kind::Kites => ink([176.0, 190.0, 120.0], light),
                    Kind::Nests => ink([104.0, 140.0, 78.0], light),
                    Kind::Copper => ink([206.0, 132.0, 84.0], light),
                    Kind::Drums => ink([244.0, 222.0, 178.0], light),
                    Kind::Thistle => ink([192.0, 204.0, 146.0], light),
                    Kind::Spires => ink([150.0, 168.0, 140.0], light),
                    Kind::Glass => ink([244.0, 216.0, 166.0], light),
                    Kind::Steam => ink([240.0, 236.0, 224.0], light),
                    Kind::Cane => ink([96.0, 140.0, 84.0], light),
                    Kind::Statue => ink([150.0, 162.0, 118.0], light),
                    Kind::Honey => ink([226.0, 182.0, 84.0], light),
                    Kind::Loft => ink([178.0, 184.0, 118.0], light),
                    Kind::Autumn => ink([206.0, 112.0, 56.0], light),
                    Kind::Magpie => ink([112.0, 120.0, 112.0], light),
                    Kind::Wrecks => ink([126.0, 92.0, 62.0], light),
                    k if crate::west::ours(k) => { let (g, r) = (crate::west::grounds(k).1, crate::west::grounds(k).2); let c = (g[1] * crate::land::smooth(44.0, 20.0, h) + r[1] * crate::land::smooth(20.0, 44.0, h)) * 246.0; ink([c.x, c.y, c.z], light) }
                    Kind::Doom if h > 24.0 => ink([176.0, 112.0, 76.0], light),
                    Kind::Doom => ink([236.0, 202.0, 140.0], light),
                    Kind::Thunder => ink([96.0, 94.0, 112.0], light),
                    Kind::Peaks if h < 24.0 => ink([150.0, 132.0, 108.0], light),
                    Kind::Peaks => ink([150.0, 172.0, 104.0], light),
                    Kind::Caps => ink([176.0, 96.0, 92.0], light),
                    Kind::Lantern => ink([232.0, 214.0, 168.0], light),
                    _ if h > 2.2 => ink([158.0, 166.0, 98.0], light),
                    _ => ink([228.0, 208.0, 156.0], light),
                }
            } else {
                // pale shallows round every shore, fading into open water
                let near = if within { (1.0 + h / 22.0).clamp(0.0, 1.0) } else { 0.0 };
                // the Calm Belt: pale, in long still bands
                let k = crate::sea::belt(q) * (0.62 + 0.13 * (q.y / 46.0 + 3.0 * crate::land::fbm(q / 400.0, 901)).sin());
                // and between its two sides the Wild Water: dark, all swirls
                let f = crate::weather::wild(q) * 0.92;
                let swirl = (crate::land::fbm(q / 210.0, 902) * 26.0).sin() * 0.5 + 0.5;
                let mix = |a: f32, calm: f32, wild: f32| { let a = a + (calm - a) * k; a + (wild - a) * f };
                ink([mix(58.0 + 74.0 * near, 124.0, 26.0 + 34.0 * swirl), mix(118.0 + 62.0 * near, 196.0, 48.0 + 46.0 * swirl), mix(138.0 + 38.0 * near, 184.0, 78.0 + 44.0 * swirl)], paper)
            });
        }
    }
    egui::ColorImage::new([n, n], out)
}

pub fn layer(lands: &[Land]) -> impl FnMut(&mut egui::Ui, &mut World) + 'static {
    // (made side by side: there are a few; each isle's, then each sea's)
    let pictures: Vec<egui::ColorImage> = std::thread::scope(|s| {
        let mut all: Vec<_> = lands.iter().map(|l| s.spawn(move || map_picture(l, 512))).collect();
        (0..SEAS.len()).for_each(|k| all.push(s.spawn(move || chart(lands, 640, k))));
        all.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    let mut maps: Vec<Option<egui::TextureHandle>> = vec![None; pictures.len()];
    move |ui, w| {
        let Some(p) = w.resource::<Play>() else { return };
        let r = ui.max_rect();
        let g = ui.painter().clone();
        let u = (r.height() / 720.0).clamp(0.7, 2.0);
        let at = crate::colossus::captain(w, p.captain);
        let look = w.get::<Orbit>(p.camera).map_or(0.0, |o| o.yaw.to_radians());
        let (quest, next, goal) = p.story.goal();
        let ship = w.resource::<Ship>();
        let helm = ship.and_then(|s| s.helm.as_ref());
        let goal = goal.and_then(|who| if who == Who::Wheel { ship.and_then(|s| s.wheel()) } else { Some(where_is(p, who)) }).filter(|_| helm.is_none() || p.story.goal().2 != Some(Who::Wheel));

        if let (Some(row), false) = (p.choosing, p.paused) {
            classes(&g, r, u, row);
            return;
        }
        if let (Some(row), false) = (p.starting, p.paused) {
            starts(&g, r, u, row);
            return;
        }

        if let (Some(row), false) = (p.yard, p.paused) {
            if let Some(s) = w.resource::<Ship>() {
                shipyard(&g, r, u, p, s, row);
            }
            return;
        }

        // a glint on what's lying about to be found
        if let (Some(eye), Some(view), true) = (w.get::<Transform>(p.camera), w.get::<hearth_game::View>(p.camera), p.map == 0 && !p.ferry && !p.journal) {
            let t = w.resource::<hearth_world::Time>().map_or(0.0, |t| t.elapsed as f32);
            let sees = if p.story.class == Some(Class::Marksman) { 60.0 } else { 26.0 };
            let things = p.things.iter().enumerate().filter(|(n, _)| THINGS[*n].wanted(&p.story)).map(|(n, t)| (t.0, if THINGS[n].model == "bottle" { 0.35 } else { 1.2 }));
            let piles = p.piles.iter().enumerate().filter(|(n, _)| p.story.pile_there(*n)).map(|(_, t)| (t.0, 0.9));
            for (n, (q, up)) in things.chain(piles).enumerate().filter(|(_, t)| t.0.distance(at) < sees) {
                let d = eye.rotation.inverse() * (q + glam::Vec3::Z * up - eye.translation);
                // (the camera looks along its own +y)
                if d.y > 0.3 {
                    let k = r.height() * 0.5 / (view.fov.to_radians() * 0.5).tan() / d.y;
                    let c = r.center() + vec2(d.x, -d.z) * k;
                    let s = (0.55 + 0.45 * (t * 3.0 + n as f32).sin()) * (1.0 - q.distance(at) / sees).sqrt() * 9.0 * u;
                    for (a, b) in [(s, s * 0.16), (s * 0.16, s)] {
                        g.add(egui::Shape::convex_polygon(vec![c - vec2(0.0, b), c + vec2(a, 0.0), c + vec2(0.0, b), c - vec2(a, 0.0)], Color32::from_rgba_unmultiplied(255, 236, 170, 215), Stroke::NONE));
                    }
                }
            }
        }

        // the compass
        let (mid, half) = (pos2(r.center().x, r.top() + 30.0 * u), 230.0 * u);
        g.rect_filled(Rect::from_center_size(mid, vec2(half * 2.0 + 20.0 * u, 26.0 * u)), CornerRadius::same((13.0 * u) as u8), Color32::from_black_alpha(110));
        let mark = |turn: f32, what: &str, size: f32, c: Color32| {
            // (headings turn left; the compass reads left to right)
            let d = (look - turn + PI).rem_euclid(TAU) - PI;
            if d.abs() <= 1.2 {
                words(&g, mid + vec2(d / 1.2 * half, 0.0), Align2::CENTER_CENTER, what, size * u, c.gamma_multiply(1.0 - (d.abs() / 1.2).powi(4) * 0.9));
            }
        };
        for (k, n) in ["N", "NW", "W", "SW", "S", "SE", "E", "NE"].into_iter().enumerate() {
            mark(k as f32 * PI / 4.0, n, if k % 2 == 0 { 17.0 } else { 11.0 }, CREAM);
        }
        if let Some(q) = goal {
            let away = (q - at).truncate();
            let d = ((look - heading(away) + PI).rem_euclid(TAU) - PI).clamp(-1.2, 1.2);
            diamond(&g, mid + vec2(d / 1.2 * half, 0.0), 8.0 * u);
            words(&g, mid + vec2(0.0, 25.0 * u), Align2::CENTER_CENTER, &format!("{:.0} m", away.length()), 12.0 * u, GOLD);
        }

        // the course that's laid
        let course = ship.filter(|_| p.story.class == Some(Class::Navigator)).and_then(|s| s.course);
        if let (Some(n), Some(h)) = (course, helm) {
            let away = ISLES[n].at() - h.at;
            let d = ((look - heading(away) + PI).rem_euclid(TAU) - PI).clamp(-1.2, 1.2);
            let c = mid + vec2(d / 1.2 * half, 15.0 * u);
            g.add(egui::Shape::convex_polygon(vec![c, c + vec2(7.0, 11.0) * u, c + vec2(-7.0, 11.0) * u], Color32::from_rgb(120, 220, 210), Stroke::new(1.0 * u, Color32::from_black_alpha(180))));
            words(&g, mid + vec2(0.0, 44.0 * u), Align2::CENTER_CENTER, &format!("Course: {}, {:.0} m", ISLES[n].name, away.length()), 13.0 * u, Color32::from_rgb(150, 230, 220));
        }

        // the quest and coins
        let tl = r.left_top() + vec2(24.0, 22.0) * u;
        words(&g, tl, Align2::LEFT_TOP, &quest, 19.0 * u, GOLD);
        words(&g, tl + vec2(0.0, 26.0 * u), Align2::LEFT_TOP, &next, 14.5 * u, CREAM);
        words(&g, r.right_top() + vec2(-24.0, 22.0) * u, Align2::RIGHT_TOP, &format!("{} coins", p.story.coins), 17.0 * u, GOLD);
        if p.story.class == Some(Class::Shipwright) {
            for k in 0..3 {
                words(&g, r.right_top() + vec2(-24.0, 46.0 + k as f32 * 19.0) * u, Align2::RIGHT_TOP, &format!("{} {}", p.story.stock[k], STUFF[k]), 14.0 * u, CREAM);
            }
        }
        if let (Some(s), Some(h), true) = (ship, helm, p.map == 0 && !p.paused && !p.journal) {
            let t = w.resource::<hearth_world::Time>().map_or(0.0, |t| t.elapsed as f32);
            sailing(&g, r, u, p, s, h, t, crate::sea::rough(w));
        }

        // stamina, when it isn't full
        if p.stamina < 99.5 {
            let bar = Rect::from_center_size(pos2(r.center().x, r.bottom() - 34.0 * u), vec2(240.0, 8.0) * u);
            g.rect_filled(bar.expand(2.0 * u), CornerRadius::same(5), Color32::from_black_alpha(150));
            let c = if p.stamina < 25.0 { Color32::from_rgb(224, 92, 66) } else { Color32::from_rgb(126, 200, 132) };
            g.rect_filled(Rect::from_center_size(bar.center(), vec2(bar.width() * p.stamina / 100.0, bar.height())), CornerRadius::same(4), c);
            words(&g, bar.center_top() - vec2(0.0, 12.0 * u), Align2::CENTER_CENTER, if p.swimming { "Swimming" } else { "Stamina" }, 12.0 * u, CREAM);
        }
        if let Some((s, t)) = &p.story.news {
            let fade = (t * 3.0).min((5.0 - t) * 1.5).clamp(0.0, 1.0);
            words(&g, pos2(r.center().x, r.top() + r.height() * 0.20), Align2::CENTER_CENTER, s, 25.0 * u, GOLD.gamma_multiply(fade));
        }

        if p.story.talking() {
            let lines = p.story.choices.len() as f32;
            let size = vec2((r.width() * 0.62).min(820.0 * u), (112.0 + lines * 27.0) * u);
            let b = Rect::from_min_size(pos2(r.center().x - size.x / 2.0, r.bottom() - size.y - 26.0 * u), size);
            g.rect_filled(b, CornerRadius::same(10), INK);
            g.rect_stroke(b, CornerRadius::same(10), Stroke::new(1.5 * u, GOLD.gamma_multiply(0.6)), egui::StrokeKind::Inside);
            let x = b.left_top() + vec2(24.0, 16.0) * u;
            g.text(x, Align2::LEFT_TOP, &p.story.line.0, FontId::proportional(18.0 * u), GOLD);
            let text = g.layout(p.story.line.1.clone(), FontId::proportional(16.5 * u), CREAM, size.x - 48.0 * u);
            let low = text.size().y;
            g.galley(x + vec2(0.0, 27.0 * u), text, CREAM);
            for (k, c) in p.story.choices.iter().enumerate() {
                g.text(x + vec2(6.0 * u, 27.0 * u + low + (12.0 + k as f32 * 27.0) * u), Align2::LEFT_TOP, format!("{}   {c}", k + 1), FontId::proportional(16.0 * u), GOLD);
            }
            if p.story.choices.is_empty() {
                g.text(b.right_bottom() - vec2(20.0, 12.0) * u, Align2::RIGHT_BOTTOM, "[E] continue", FontId::proportional(13.0 * u), CREAM.gamma_multiply(0.7));
            }
        } else if let Some(who) = p.near.filter(|_| !p.angling && !p.swimming && p.map == 0 && !p.ferry && !p.paused && !p.journal) {
            words(&g, pos2(r.center().x, r.bottom() - r.height() * 0.24), Align2::CENTER_CENTER, &format!("[E]  {}", who.prompt()), 18.0 * u, CREAM);
        }

        crate::fish::hud(&g, r, u, w, p);
        crate::temples::hud(&g, r, u, w, p);

        if p.map > 0 || p.ferry {
            g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(170));
            let whole = p.map == 2 || p.ferry;
            // (the sea the list's page is of, or the one you're in)
            let sea = if p.ferry && !p.shuttle { crate::isles::sea_of(ISLES[(p.page * PAGE).min(ISLES.len() - 1)].at()) } else { crate::isles::sea_of(at.truncate()) };
            let whole = whole && !p.shuttle;
            let (n, isle) = (if whole { ISLES.len() + sea } else { p.isle }, &ISLES[p.isle]);
            let (mid, across) = if whole { (SEAS[sea].1, SEAS[sea].2) } else { (isle.middle(), isle.span()) };
            let s = r.height() * 0.80;
            let b = Rect::from_center_size(r.center() + vec2(if p.ferry { 120.0 * u } else { 0.0 }, 8.0 * u), vec2(s, s));
            // (the ferryman's list is everybody's, his chart isn't)
            let reads = p.story.class == Some(Class::Navigator);
            if let Some(picture) = pictures.get(n).filter(|_| reads) {
                let t = maps[n].get_or_insert_with(|| ui.ctx().load_texture("map", picture.clone(), egui::TextureOptions::LINEAR));
                g.rect_filled(b.expand(8.0 * u), CornerRadius::same(4), Color32::from_rgb(84, 58, 36));
                g.image(t.id(), b, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            let on = |q: glam::Vec2| b.center() + vec2(q.x - mid.x, mid.y - q.y) / across * s;
            if !reads {
            } else if whole {
                // where the turtle was when it was last seen
                if let Some(q) = w.resource::<crate::roam::Roams>().and_then(|r| r.seen).filter(|_| sea == 0) {
                    let c = on(q);
                    for (dx, dy, s) in [(6.0f32, 7.5f32, 3.6f32), (-9.0, 3.0, 2.8), (9.0, -2.0, 2.8), (-6.0, -7.0, 2.6), (6.0, -8.0, 2.6)] { g.circle_filled(c + vec2(dx, dy) * u, s * u, Color32::from_rgb(108, 132, 104)); }
                    g.circle(c, 9.0 * u, Color32::from_rgb(150, 122, 68), Stroke::new(1.5 * u, Color32::from_rgb(84, 64, 34)));
                    words(&g, c + vec2(0.0, 19.0 * u), Align2::CENTER_CENTER, "Old Shellback, last seen", 13.0 * u, CREAM);
                }
                for i in ISLES.iter().filter(|i| i.kind != Kind::Shellback && crate::isles::sea_of(i.at()) == sea) {
                    let down = if i.kind == Kind::Concord { 0.0 } else { i.span() * 0.46 / across * s + 9.0 * u };
                    words(&g, on(i.middle()) + vec2(0.0, down), Align2::CENTER_CENTER, i.name, 14.0 * u, CREAM);
                }
                if let Some(q) = w.resource::<crate::meridian::Meridian>().and_then(|d| d.seen).filter(|q| crate::isles::sea_of(*q) == sea) {
                    let c = on(q);
                    g.add(egui::Shape::convex_polygon(vec![c + vec2(0.0, -11.0) * u, c + vec2(4.6, -2.0) * u, c + vec2(4.0, 9.0) * u, c + vec2(-4.0, 9.0) * u, c + vec2(-4.6, -2.0) * u], Color32::from_rgb(214, 232, 238), Stroke::new(1.4 * u, Color32::from_rgb(90, 226, 240))));
                    words(&g, c + vec2(0.0, 19.0 * u), Align2::CENTER_CENTER, "The Meridian, last seen", 13.0 * u, CREAM);
                }
                if sea == 1 {
                    if let Some(q) = w.resource::<crate::drift::Drift>().and_then(|d| d.seen) {
                        let c = on(q);
                        for (dx, dy, s) in [(-7.0f32, 1.0f32, 5.0f32), (0.0, -3.0, 7.0), (7.0, 1.0, 5.0)] { g.circle_filled(c + vec2(dx, dy) * u, s * u, Color32::from_rgb(240, 246, 250)); }
                        words(&g, c + vec2(0.0, 15.0 * u), Align2::CENTER_CENTER, "The Sky Temple, last seen", 13.0 * u, CREAM);
                    }
                    words(&g, on(glam::Vec2::new(-7800.0, -32600.0)), Align2::CENTER_CENTER, "S O U T H   S E A", 20.0 * u, CREAM.gamma_multiply(0.6));
                    words(&g, on(glam::Vec2::new(600.0, -14100.0)), Align2::CENTER_CENTER, "T H E   C A L M   B E L T", 15.0 * u, Color32::from_rgb(214, 246, 236));
                } else if sea == 3 {
                    words(&g, on(glam::Vec2::new(6400.0, 37000.0)), Align2::CENTER_CENTER, "N O R T H   S E A", 20.0 * u, CREAM.gamma_multiply(0.6));
                } else if sea == 2 {
                    if let Some(q) = w.resource::<crate::colossus::Boro>().and_then(|d| d.seen) {
                        let c = on(q);
                        let grey = Color32::from_rgb(178, 166, 158);
                        for (dx, dy, s) in [(0.0f32, 0.0f32, 6.5f32), (-7.0, -2.5, 4.6), (-3.6, -2.0, 4.0)] { g.circle_filled(c + vec2(dx, dy) * u, s * u, grey); }
                        for dx in [-3.6f32, 3.6] { g.line_segment([c + vec2(dx, 3.0) * u, c + vec2(dx, 10.0) * u], Stroke::new(3.0 * u, grey)); }
                        g.line_segment([c + vec2(-10.5, -2.0) * u, c + vec2(-12.5, 7.0) * u], Stroke::new(2.0 * u, grey));
                        words(&g, c + vec2(0.0, 18.0 * u), Align2::CENTER_CENTER, "Old Boro, last seen", 13.0 * u, CREAM);
                    }
                    words(&g, on(glam::Vec2::new(-34000.0, 7200.0)), Align2::CENTER_CENTER, "W E S T   S E A", 20.0 * u, CREAM.gamma_multiply(0.6));
                } else {
                words(&g, on(glam::Vec2::new(10460.0, 5400.0)), Align2::CENTER_CENTER, "The Great Wall", 14.0 * u, CREAM);
                words(&g, on(glam::Vec2::new(-7800.0, 9000.0)), Align2::CENTER_CENTER, "E A S T   S E A", 20.0 * u, CREAM.gamma_multiply(0.6));
                words(&g, on(glam::Vec2::new(600.0, -9320.0)), Align2::CENTER_CENTER, "T H E   C A L M   B E L T", 15.0 * u, Color32::from_rgb(214, 246, 236));
                words(&g, on(glam::Vec2::new(600.0, -13660.0)), Align2::CENTER_CENTER, "T H E   C A L M   B E L T", 15.0 * u, Color32::from_rgb(214, 246, 236));
                words(&g, on(glam::Vec2::new(600.0, -11400.0)), Align2::CENTER_CENTER, "T H E   W I L D   W A T E R", 20.0 * u, CREAM);
                }
            } else {
                for (n, q) in isle.places {
                    words(&g, on(isle.at() + *q), Align2::CENTER_CENTER, n, 15.0 * u, CREAM);
                }
            }
            if !p.ferry {
                words(&g, pos2(b.center().x, b.top() - 22.0 * u), Align2::CENTER_CENTER, if whole { SEAS[sea].0 } else { isle.name }, 20.0 * u, GOLD);
                words(&g, pos2(b.center().x, b.bottom() + 20.0 * u), Align2::CENTER_CENTER, if whole { "[Tab] put it away" } else { "[Tab] the whole sea" }, 13.0 * u, CREAM);
            } else {
                let x = b.left() - 280.0 * u;
                words(&g, pos2(x, r.center().y - 190.0 * u), Align2::LEFT_CENTER, if p.laying { "Lay a course" } else if p.shuttle { "Which dock?" } else { "Where to?" }, 26.0 * u, GOLD);
                for (row, name) in (if w.resource::<crate::meridian::Meridian>().is_some_and(|m| m.up) { crate::meridian::STOPS.iter().map(|s| (s.0, glam::Vec3::ZERO, 0.0)).collect() } else { crate::play::stops(p.isle) }).iter().enumerate().filter(|_| p.shuttle) {
                    words(&g, pos2(x, r.center().y + (-144.0 + row as f32 * 32.0) * u), Align2::LEFT_CENTER, &format!("{}   {}", row + 1, name.0), 18.0 * u, CREAM);
                }
                for (row, (k, i)) in ISLES.iter().enumerate().filter(|_| !p.shuttle).skip(p.page * PAGE).take(PAGE).enumerate() {
                    let here = k == p.isle;
                    words(&g, pos2(x, r.center().y + (-144.0 + row as f32 * 32.0) * u), Align2::LEFT_CENTER, &format!("{}   {}{}", row + 1, i.name, if here { "  (here)" } else if k == crate::roam::TURTLE { "  (somewhere)" } else { "" }), 18.0 * u, if here { CREAM.gamma_multiply(0.5) } else { CREAM });
                }
                if !p.shuttle { words(&g, pos2(x, r.center().y + 150.0 * u), Align2::LEFT_CENTER, "0   More isles", 18.0 * u, GOLD) }
                if !p.laying && !p.shuttle && ship.is_some_and(|s| s.owned && s.lies != Lies::Pier(p.isle)) {
                    words(&g, pos2(x, r.center().y + 182.0 * u), Align2::LEFT_CENTER, "Q   Send for your ship", 18.0 * u, GOLD);
                }
                words(&g, pos2(x, r.center().y + 218.0 * u), Align2::LEFT_CENTER, "[Esc] stay", 13.0 * u, CREAM.gamma_multiply(0.7));
            }
            // the temples that have been dived to
            for (q, name) in crate::temples::charted(w, p).into_iter().filter(|t| reads && whole && crate::isles::sea_of(t.0) == sea) {
                let c = on(q);
                for k in 0..3 {
                    let x = c.x + (k - 1) as f32 * 4.0 * u;
                    g.line_segment([pos2(x, c.y + 5.0 * u), pos2(x, c.y - 4.0 * u)], Stroke::new(2.0 * u, CREAM));
                }
                g.line_segment([c + vec2(-6.5, -5.0) * u, c + vec2(6.5, -5.0) * u], Stroke::new(2.5 * u, CREAM));
                words(&g, c + vec2(0.0, 14.0 * u), Align2::CENTER_CENTER, name, 12.0 * u, CREAM);
            }
            // her own ship, where she lies
            if let Some(s) = ship.filter(|s| reads && s.owned && s.helm.is_none()) {
                let c = on(s.spot(s.design.hull(), s.lies).0.truncate());
                if b.contains(c) {
                    let hull = [vec2(-9.0, -1.0), vec2(9.0, -1.0), vec2(6.0, 6.0), vec2(-6.0, 6.0)].map(|v| c + v * u).to_vec();
                    g.add(egui::Shape::convex_polygon(hull, Color32::from_rgb(92, 56, 30), Stroke::new(1.0 * u, CREAM)));
                    g.add(egui::Shape::convex_polygon(vec![c + vec2(-1.0, -14.0) * u, c + vec2(8.0, -3.0) * u, c + vec2(-1.0, -3.0) * u], CREAM, Stroke::new(1.0 * u, Color32::from_black_alpha(160))));
                }
            }
            if let (Some(n), true, Some(s)) = (course, whole && reads, ship) {
                let (a, z) = (on(s.spot(s.design.hull(), s.lies).0.truncate()), on(ISLES[n].at()));
                let steps = ((z - a).length() / (9.0 * u)).max(1.0) as i32;
                for k in (0..steps).step_by(2) {
                    let f = |k: i32| a + (z - a) * (k as f32 / steps as f32);
                    g.line_segment([f(k), f(k + 1)], Stroke::new(2.0 * u, Color32::from_rgb(190, 40, 34)));
                }
            }
            if let Some(q) = goal.filter(|q| reads && b.contains(on(q.truncate()))) {
                diamond(&g, on(q.truncate()) - vec2(0.0, 14.0 * u), 10.0 * u);
            }
            let (c, d) = (on(at.truncate()), vec2(-p.yaw.sin(), -p.yaw.cos()));
            let side = vec2(-d.y, d.x);
            if reads { g.add(egui::Shape::convex_polygon(vec![c + d * 13.0 * u, c - d * 8.0 * u + side * 8.0 * u, c - d * 8.0 * u - side * 8.0 * u], Color32::from_rgb(214, 52, 44), Stroke::new(1.5 * u, Color32::WHITE))); }
        }
        if p.journal {
            journal(&g, r, u, p);
        }
        if p.dark > 0.0 {
            g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha((p.dark * 255.0) as u8));
        }
        if p.paused {
            g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(165));
            let c = r.center() - vec2(0.0, 130.0 * u);
            words(&g, c, Align2::CENTER_CENTER, "Driftwood Isle", 44.0 * u, GOLD);
            for (k, (key, what)) in [("W A S D", "Move"), ("Mouse", "Look (wheel: closer, further)"), ("Shift", "Sprint"), ("Alt", "Stroll"), ("Space", "Jump"), ("E", "Talk, search, take the wheel"), ("Tab", "Map (a navigator's; again: the whole sea)"), ("J", "Quests"), ("F", "Fish, by the water (G: sell them)"), ("R", "Back to the pier"), ("Esc", "Carry on"), ("F10", "Save and quit"), ("Backspace", if p.sure { "Again to lose everything and start over" } else { "Start a new game" })].into_iter().enumerate() {
                let y = c.y + (52.0 + k as f32 * 26.0) * u;
                words(&g, pos2(c.x - 18.0 * u, y), Align2::RIGHT_CENTER, key, 16.0 * u, GOLD);
                words(&g, pos2(c.x + 18.0 * u, y), Align2::LEFT_CENTER, what, 16.0 * u, CREAM);
            }
        }
    }
}

/// Which of the four seas does it begin in?
fn starts(g: &egui::Painter, r: Rect, u: f32, row: usize) {
    g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(150));
    let b = Rect::from_center_size(r.center(), vec2(640.0, 396.0) * u);
    g.rect_filled(b, CornerRadius::same(10), INK);
    g.rect_stroke(b, CornerRadius::same(10), Stroke::new(1.5 * u, GOLD.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    words(g, b.center_top() + vec2(0.0, 36.0 * u), Align2::CENTER_CENTER, "Where does it begin?", 28.0 * u, GOLD);
    for (k, (name, sea, about, isle)) in crate::play::STARTS.iter().enumerate() {
        let y = b.top() + (100.0 + k as f32 * 66.0) * u;
        let (on, dim) = (k == row, if isle.is_some() { 1.0 } else { 0.45 });
        if on {
            g.rect_filled(Rect::from_min_max(pos2(b.left() + 16.0 * u, y - 30.0 * u), pos2(b.right() - 16.0 * u, y + 30.0 * u)), CornerRadius::same(6), GOLD.gamma_multiply(0.18));
        }
        words(g, pos2(b.left() + 34.0 * u, y - 11.0 * u), Align2::LEFT_CENTER, &format!("{}   {}, {}", k + 1, name, sea), 20.0 * u, if on { GOLD } else { CREAM }.gamma_multiply(dim));
        words(g, pos2(b.left() + 62.0 * u, y + 13.0 * u), Align2::LEFT_CENTER, about, 14.5 * u, CREAM.gamma_multiply(dim * if on { 1.0 } else { 0.7 }));
    }
    words(g, b.center_bottom() - vec2(0.0, 24.0 * u), Align2::CENTER_CENTER, "[W S] choose    [E] begin", 13.0 * u, CREAM.gamma_multiply(0.85));
}

/// What were you, before you were a captain?
fn classes(g: &egui::Painter, r: Rect, u: f32, row: usize) {
    g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(150));
    let size = vec2(640.0, 462.0) * u;
    let b = Rect::from_center_size(r.center(), size);
    g.rect_filled(b, CornerRadius::same(10), INK);
    g.rect_stroke(b, CornerRadius::same(10), Stroke::new(1.5 * u, GOLD.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    words(g, b.center_top() + vec2(0.0, 36.0 * u), Align2::CENTER_CENTER, "What are you, Captain?", 28.0 * u, GOLD);
    for (k, c) in Class::ALL.iter().enumerate() {
        let y = b.top() + (100.0 + k as f32 * 66.0) * u;
        let on = k == row;
        if on {
            g.rect_filled(Rect::from_min_max(pos2(b.left() + 16.0 * u, y - 30.0 * u), pos2(b.right() - 16.0 * u, y + 30.0 * u)), CornerRadius::same(6), GOLD.gamma_multiply(0.18));
        }
        words(g, pos2(b.left() + 34.0 * u, y - 11.0 * u), Align2::LEFT_CENTER, &format!("{}   {}", k + 1, c.name()), 20.0 * u, if on { GOLD } else { CREAM });
        words(g, pos2(b.left() + 62.0 * u, y + 13.0 * u), Align2::LEFT_CENTER, c.about(), 14.5 * u, CREAM.gamma_multiply(if on { 1.0 } else { 0.7 }));
    }
    words(g, b.center_bottom() - vec2(0.0, 24.0 * u), Align2::CENTER_CENTER, "[W S] choose    [E] that's me", 13.0 * u, CREAM.gamma_multiply(0.85));
}

/// At the wheel: how much sail, how fast, where the wind is, and what the keys do.
#[allow(clippy::too_many_arguments)]
fn sailing(g: &egui::Painter, r: Rect, u: f32, p: &Play, s: &Ship, h: &sail::Helm, t: f32, rough: f32) {
    let low = r.center_bottom() - vec2(0.0, 26.0 * u);
    words(g, low, Align2::CENTER_CENTER, "[W S] more sail, less    [A D] steer    [R] back to the pier", 13.0 * u, CREAM.gamma_multiply(0.85));
    let e = h.offer.map_or("[E]  Drop anchor".to_string(), |n| format!("[E]  Moor at {}", ISLES[n].name));
    words(g, low - vec2(0.0, 28.0 * u), Align2::CENTER_CENTER, &e, if h.offer.is_some() { 20.0 } else { 14.0 } * u, if h.offer.is_some() { GOLD } else { CREAM });
    // the wind, as it's felt from the wheel: up is the way she's heading
    let c = r.right_bottom() + vec2(-86.0, -96.0) * u;
    let big = 46.0 * u;
    g.circle_filled(c, big + 6.0 * u, Color32::from_black_alpha(120));
    g.circle_stroke(c, big + 6.0 * u, Stroke::new(1.5 * u, GOLD.gamma_multiply(0.6)));
    g.add(egui::Shape::convex_polygon(vec![c + vec2(0.0, -20.0) * u, c + vec2(7.0, -4.0) * u, c + vec2(5.0, 18.0) * u, c + vec2(-5.0, 18.0) * u, c + vec2(-7.0, -4.0) * u], Color32::from_rgb(120, 78, 44), Stroke::new(1.0 * u, CREAM.gamma_multiply(0.7))));
    let (blows, hard) = sail::wind_at(h.at, t);
    let still = crate::sea::belt(h.at);
    let a = blows - h.yaw;
    let (d, side) = (vec2(-a.sin(), -a.cos()), vec2(a.cos(), -a.sin()));
    let tip = c - d * (big - 20.0 * u);
    g.line_segment([c - d * (big + 2.0 * u), tip], Stroke::new((2.0 + 2.5 * hard) * u, Color32::from_rgb(150, 214, 232)));
    g.add(egui::Shape::convex_polygon(vec![tip + d * 9.0 * u, tip + side * 7.0 * u, tip - side * 7.0 * u], Color32::from_rgb(150, 214, 232), Stroke::NONE));
    let how = if still > 0.7 { "No wind" } else { match (h.yaw - blows).cos() { x if x > 0.45 => "Fair wind", x if x < -0.45 => "Wind ahead", _ => "Wind abeam" } };
    words(g, c + vec2(0.0, 66.0 * u), Align2::CENTER_CENTER, how, 13.0 * u, CREAM);
    // her name, sail and speed
    let x = r.left_bottom() + vec2(26.0, -104.0) * u;
    words(g, x, Align2::LEFT_CENTER, &format!("The {}", s.design.name()), 20.0 * u, GOLD);
    words(g, x + vec2(0.0, 26.0 * u), Align2::LEFT_CENTER, ["Sails furled", "Mainsail set", "Full sail"][h.set as usize], 15.0 * u, CREAM);
    words(g, x + vec2(0.0, 48.0 * u), Align2::LEFT_CENTER, &format!("{:.0} knots, heading {}", h.speed.abs() * 1.94, sail::point(h.yaw)), 15.0 * u, CREAM);
    let (sea, c) = if still > 0.5 { ("The Calm Belt: dead water", Color32::from_rgb(170, 236, 222)) } else if crate::weather::wild(h.at) > 0.5 {
        let k = crate::weather::turned(t).1;
        (k.name(), if k == crate::weather::Kind::Storm { Color32::from_rgb(240, 130, 96) } else { CREAM })
    } else if p.story.class == Some(Class::Musician) { ("Your song calms the sea", GOLD) } else if rough > 0.45 { ("Rough sea", Color32::from_rgb(240, 150, 110)) } else if rough > 0.12 { ("The sea's getting up", CREAM) } else { ("Easy sea", CREAM) };
    words(g, x + vec2(0.0, 70.0 * u), Align2::LEFT_CENTER, sea, 15.0 * u, c);
    // how she's bearing up, once something's had a go at her
    if s.hurt > 0.0 {
        let b = Rect::from_min_size(x + vec2(0.0, -34.0 * u), vec2(170.0, 8.0) * u);
        g.rect_filled(b.expand(2.0 * u), CornerRadius::same(5), Color32::from_black_alpha(150));
        let k = (1.0 - s.hurt).clamp(0.0, 1.0);
        g.rect_filled(Rect::from_min_size(b.min, vec2(b.width() * k, b.height())), CornerRadius::same(4), if k < 0.35 { Color32::from_rgb(224, 92, 66) } else { Color32::from_rgb(214, 170, 92) });
        words(g, b.right_center() + vec2(8.0 * u, 0.0), Align2::LEFT_CENTER, "Hull", 12.0 * u, CREAM);
    }
}

/// The list of quests: what's being done (pick one to follow), and what's been finished.
fn journal(g: &egui::Painter, r: Rect, u: f32, p: &Play) {
    g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(170));
    let size = vec2((r.width() * 0.66).min(760.0 * u), r.height() * 0.80);
    let b = Rect::from_center_size(r.center(), size);
    g.rect_filled(b, CornerRadius::same(10), INK);
    g.rect_stroke(b, CornerRadius::same(10), Stroke::new(1.5 * u, GOLD.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    let x = b.left() + 30.0 * u;
    let mut y = b.top() + 30.0 * u;
    words(g, pos2(x, y), Align2::LEFT_CENTER, "Quests", 26.0 * u, GOLD);
    y += 40.0 * u;
    let active = p.story.active();
    let followed = p.story.goal().0;
    if active.is_empty() {
        words(g, pos2(x, y), Align2::LEFT_CENTER, "Nothing on just now. Talk to people.", 16.0 * u, CREAM);
        y += 34.0 * u;
    }
    for (k, q) in active.iter().enumerate() {
        let on = q.name == followed;
        words(g, pos2(x, y), Align2::LEFT_CENTER, &format!("{}   {}", k + 1, q.name), 18.0 * u, if on { GOLD } else { CREAM });
        if on {
            diamond(g, pos2(b.right() - 34.0 * u, y), 8.0 * u);
        }
        y += 24.0 * u;
        for o in &q.objectives {
            let over = o.done >= o.needed;
            let text = if o.needed > 1 { format!("{}  ({} of {})", o.text, o.done, o.needed) } else { o.text.clone() };
            let c = pos2(x + 34.0 * u, y);
            g.circle_stroke(c, 4.5 * u, Stroke::new(1.3 * u, CREAM.gamma_multiply(0.7)));
            if over {
                g.circle_filled(c, 3.0 * u, GOLD);
            }
            words(g, pos2(x + 48.0 * u, y), Align2::LEFT_CENTER, &text, 14.0 * u, CREAM.gamma_multiply(if over { 0.5 } else { 0.95 }));
            y += 20.0 * u;
            // (one after another: only as far as you've got)
            if q.in_order && !over {
                break;
            }
        }
        y += 9.0 * u;
    }
    let done: Vec<&str> = p.story.journal.quests.iter().filter(|q| q.state == hearth_kits::quests::State::Complete).map(|q| q.name.as_str()).collect();
    if !done.is_empty() {
        let text = g.layout(format!("Finished: {}", done.join(", ")), FontId::proportional(14.0 * u), CREAM.gamma_multiply(0.6), size.x - 60.0 * u);
        g.galley(pos2(x, y), text, CREAM);
    }
    words(g, b.center_bottom() - vec2(0.0, 18.0 * u), Align2::CENTER_CENTER, "[1 to 9] follow one on the compass      [J] put it away", 13.0 * u, CREAM.gamma_multiply(0.8));
}

/// The shipyard's list, down the left, with the ship herself beside it.
fn shipyard(g: &egui::Painter, r: Rect, u: f32, p: &Play, s: &Ship, row: usize) {
    let b = Rect::from_min_size(r.left_top() + vec2(26.0, 26.0) * u, vec2(372.0, 74.0 + ROWS.len() as f32 * 37.0) * u);
    g.rect_filled(b, CornerRadius::same(10), INK);
    g.rect_stroke(b, CornerRadius::same(10), Stroke::new(1.5 * u, GOLD.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    words(g, b.left_top() + vec2(22.0, 26.0) * u, Align2::LEFT_CENTER, if p.slip.1 { "Your Workbench" } else { "Bess Oakum's Shipyard" }, 21.0 * u, GOLD);
    for (k, (name, all)) in ROWS.iter().enumerate() {
        let y = b.top() + (68.0 + k as f32 * 37.0) * u;
        let on = k == row;
        if on {
            g.rect_filled(Rect::from_min_max(pos2(b.left() + 8.0 * u, y - 16.0 * u), pos2(b.right() - 8.0 * u, y + 16.0 * u)), CornerRadius::same(6), GOLD.gamma_multiply(0.18));
        }
        words(g, pos2(b.left() + 22.0 * u, y), Align2::LEFT_CENTER, name, 14.5 * u, CREAM.gamma_multiply(if on { 1.0 } else { 0.7 }));
        let c = pos2(b.left() + 254.0 * u, y);
        words(g, c, Align2::CENTER_CENTER, all[s.trial.0[k]], 16.0 * u, if on { GOLD } else { CREAM });
        if on {
            for d in [-1.0f32, 1.0] {
                let t = c + vec2(d * 102.0 * u, 0.0);
                g.add(egui::Shape::convex_polygon(vec![t + vec2(d * 6.0, 0.0) * u, t + vec2(-d * 4.0, -7.0) * u, t + vec2(-d * 4.0, 7.0) * u], GOLD, Stroke::NONE));
            }
        }
    }
    let hull = s.trial.hull();
    let price = if s.hulls[hull] { 0 } else { PRICES[hull] };
    let low = r.center_bottom() - vec2(0.0, 74.0 * u);
    words(g, low, Align2::CENTER_CENTER, &format!("The {}", s.trial.name()), 32.0 * u, GOLD);
    let need = if s.hulls[hull] && (s.owned || !p.slip.1) { [0; 3] } else { NEEDS[hull] };
    let short = if p.slip.1 { (0..3).any(|k| p.story.stock[k] < need[k]) } else { price > p.story.coins };
    let cost = match (price, s.owned) {
        _ if p.slip.1 && need != [0; 3] => format!("She takes {}. You have {}", list(need), list(p.story.stock)),
        (_, true) if p.slip.1 => "Paint and cloth are free".to_string(),
        (0, false) => "Her first hull is free".to_string(),
        (0, true) => "Paint and cloth are free".to_string(),
        (n, _) => format!("{n} coins for the {}. You have {}", ROWS[0].1[hull].to_lowercase(), p.story.coins),
    };
    words(g, low + vec2(0.0, 28.0 * u), Align2::CENTER_CENTER, &cost, 15.0 * u, if short { Color32::from_rgb(232, 120, 92) } else { CREAM });
    if s.owned && !s.table {
        let (coins, need) = crate::ship::TABLE;
        let what = if p.slip.1 { list(need) } else { format!("{coins} coins") };
        words(g, low - vec2(0.0, 34.0 * u), Align2::CENTER_CENTER, &format!("[T] fit a navigator's chart table: {what}"), 14.0 * u, CREAM);
    }
    words(g, low + vec2(0.0, 52.0 * u), Align2::CENTER_CENTER, "[W S] choose    [A D] change    [Mouse] look round    [E] build her    [T] chart table    [Esc] not yet", 13.0 * u, CREAM.gamma_multiply(0.85));
    if let Some((t, age)) = &p.story.news {
        words(g, pos2(r.center().x, r.top() + 40.0 * u), Align2::CENTER_CENTER, t, 20.0 * u, GOLD.gamma_multiply(((5.0 - age) * 1.5).clamp(0.0, 1.0)));
    }
}
