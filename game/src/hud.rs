//! What's drawn over the game: a compass, the quest, stamina, talk, the map and the pause screen.

use crate::isles::{Kind, ISLES};
use crate::land::Land;
use crate::play::{heading, where_is, Play, PAGE};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Stroke};
use hearth_game::Orbit;
use hearth_world::{Transform, World};
use std::f32::consts::{PI, TAU};

const CREAM: Color32 = Color32::from_rgb(244, 232, 206);
const GOLD: Color32 = Color32::from_rgb(232, 190, 104);
const INK: Color32 = Color32::from_rgba_premultiplied(10, 16, 20, 205);

fn words(p: &egui::Painter, at: egui::Pos2, a: Align2, s: &str, size: f32, c: Color32) {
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
            let q = (glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / n as f32 - 0.5) * land.isle.size;
            let h = land.at(q);
            let i = (y * n + x) * 4;
            let shade = (1.0 + land.slope(q).dot(glam::Vec2::new(0.35, -0.35))).clamp(0.6, 1.3) * if land.isle.kind == Kind::Concord && h > 40.0 && h < 600.0 { 0.62 } else { 1.0 };
            let c = |k: usize| (rgba[i + k] as f32 * shade).min(255.0) as u8;
            out.push(if h > 0.0 { Color32::from_rgb(c(0), c(1), c(2)) } else { let d = (1.0 + h / 9.0).clamp(0.0, 1.0); Color32::from_rgb((22.0 + 60.0 * d) as u8, (72.0 + 88.0 * d) as u8, (98.0 + 66.0 * d) as u8) });
        }
    }
    egui::ColorImage::new([n, n], out)
}

/// How far across the chart of the whole sea is, and its middle.
const CHART: f32 = 6300.0;
const CHART_MID: glam::Vec2 = glam::Vec2::new(1060.0, 60.0);

/// The chart of this part of the sea: every isle where it lies, and the Great Wall.
fn chart(lands: &[Land], n: usize) -> egui::ColorImage {
    let mut out = Vec::with_capacity(n * n);
    let ink = |c: [f32; 3], k: f32| Color32::from_rgb((c[0] * k).min(255.0) as u8, (c[1] * k).min(255.0) as u8, (c[2] * k).min(255.0) as u8);
    for y in (0..n).rev() {
        for x in 0..n {
            let q = (glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / n as f32 - 0.5) * CHART + CHART_MID;
            let i = crate::isles::nearest(q);
            let p = q - ISLES[i].at;
            let within = p.abs().max_element() < ISLES[i].size * 0.5;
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
                    Kind::Lantern => ink([232.0, 214.0, 168.0], light),
                    _ if h > 2.2 => ink([158.0, 166.0, 98.0], light),
                    _ => ink([228.0, 208.0, 156.0], light),
                }
            } else {
                // pale shallows round every shore, fading into open water
                let near = if within { (1.0 + h / 22.0).clamp(0.0, 1.0) } else { 0.0 };
                ink([58.0 + 74.0 * near, 118.0 + 62.0 * near, 138.0 + 38.0 * near], paper)
            });
        }
    }
    egui::ColorImage::new([n, n], out)
}

pub fn layer(lands: &[Land]) -> impl FnMut(&mut egui::Ui, &mut World) + 'static {
    // (made side by side: there are a few)
    let pictures: Vec<egui::ColorImage> = std::thread::scope(|s| {
        let mut all: Vec<_> = lands.iter().map(|l| s.spawn(move || map_picture(l, 512))).collect();
        all.push(s.spawn(move || chart(lands, 640)));
        all.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    let mut maps: Vec<Option<egui::TextureHandle>> = vec![None; pictures.len()];
    move |ui, w| {
        let Some(p) = w.resource::<Play>() else { return };
        let r = ui.max_rect();
        let g = ui.painter().clone();
        let u = (r.height() / 720.0).clamp(0.7, 2.0);
        let at = w.get::<Transform>(p.captain).map_or(glam::Vec3::ZERO, |t| t.translation);
        let look = w.get::<Orbit>(p.camera).map_or(0.0, |o| o.yaw.to_radians());
        let (quest, next, goal) = p.story.goal();
        let goal = goal.map(|who| where_is(p, who));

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

        // the quest and coins
        let tl = r.left_top() + vec2(24.0, 22.0) * u;
        words(&g, tl, Align2::LEFT_TOP, &quest, 19.0 * u, GOLD);
        words(&g, tl + vec2(0.0, 26.0 * u), Align2::LEFT_TOP, &next, 14.5 * u, CREAM);
        words(&g, r.right_top() + vec2(-24.0, 22.0) * u, Align2::RIGHT_TOP, &format!("{} coins", p.story.coins), 17.0 * u, GOLD);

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
        } else if let Some(who) = p.near.filter(|_| !p.swimming && p.map == 0 && !p.ferry && !p.paused) {
            words(&g, pos2(r.center().x, r.bottom() - r.height() * 0.24), Align2::CENTER_CENTER, &format!("[E]  {}", who.prompt()), 18.0 * u, CREAM);
        }

        if p.map > 0 || p.ferry {
            g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(170));
            let whole = p.map == 2 || p.ferry;
            let (n, isle) = (if whole { ISLES.len() } else { p.isle }, &ISLES[p.isle]);
            let (mid, across) = if whole { (CHART_MID, CHART) } else { (isle.at, isle.size) };
            let s = r.height() * 0.80;
            let b = Rect::from_center_size(r.center() + vec2(if p.ferry { 120.0 * u } else { 0.0 }, 8.0 * u), vec2(s, s));
            if let Some(picture) = pictures.get(n) {
                let t = maps[n].get_or_insert_with(|| ui.ctx().load_texture("map", picture.clone(), egui::TextureOptions::LINEAR));
                g.rect_filled(b.expand(8.0 * u), CornerRadius::same(4), Color32::from_rgb(84, 58, 36));
                g.image(t.id(), b, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            let on = |q: glam::Vec2| b.center() + vec2(q.x - mid.x, mid.y - q.y) / across * s;
            if whole {
                for i in &ISLES {
                    let down = if i.kind == Kind::Concord { 0.0 } else { i.size * 0.5 / across * s + 9.0 * u };
                    words(&g, on(i.at) + vec2(0.0, down), Align2::CENTER_CENTER, i.name, 14.0 * u, CREAM);
                }
                words(&g, on(glam::Vec2::new(3330.0, 1900.0)), Align2::CENTER_CENTER, "The Great Wall", 14.0 * u, CREAM);
                words(&g, on(glam::Vec2::new(2050.0, -2250.0)), Align2::CENTER_CENTER, "E A S T   S E A", 20.0 * u, CREAM.gamma_multiply(0.6));
            } else {
                for (n, q) in isle.places {
                    words(&g, on(isle.at + *q), Align2::CENTER_CENTER, n, 15.0 * u, CREAM);
                }
            }
            if !p.ferry {
                words(&g, pos2(b.center().x, b.top() - 22.0 * u), Align2::CENTER_CENTER, if whole { "The East Sea" } else { isle.name }, 20.0 * u, GOLD);
                words(&g, pos2(b.center().x, b.bottom() + 20.0 * u), Align2::CENTER_CENTER, if whole { "[Tab] put it away" } else { "[Tab] the whole sea" }, 13.0 * u, CREAM);
            } else {
                let x = b.left() - 280.0 * u;
                words(&g, pos2(x, r.center().y - 190.0 * u), Align2::LEFT_CENTER, "Where to?", 26.0 * u, GOLD);
                for (row, (k, i)) in ISLES.iter().enumerate().skip(p.page * PAGE).take(PAGE).enumerate() {
                    let here = k == p.isle;
                    words(&g, pos2(x, r.center().y + (-144.0 + row as f32 * 32.0) * u), Align2::LEFT_CENTER, &format!("{}   {}{}", row + 1, i.name, if here { "  (here)" } else { "" }), 18.0 * u, if here { CREAM.gamma_multiply(0.5) } else { CREAM });
                }
                words(&g, pos2(x, r.center().y + 150.0 * u), Align2::LEFT_CENTER, "0   More isles", 18.0 * u, GOLD);
                words(&g, pos2(x, r.center().y + 196.0 * u), Align2::LEFT_CENTER, "[Esc] stay", 13.0 * u, CREAM.gamma_multiply(0.7));
            }
            if let Some(q) = goal.filter(|q| b.contains(on(q.truncate()))) {
                diamond(&g, on(q.truncate()) - vec2(0.0, 14.0 * u), 10.0 * u);
            }
            let (c, d) = (on(at.truncate()), vec2(-p.yaw.sin(), -p.yaw.cos()));
            let side = vec2(-d.y, d.x);
            g.add(egui::Shape::convex_polygon(vec![c + d * 13.0 * u, c - d * 8.0 * u + side * 8.0 * u, c - d * 8.0 * u - side * 8.0 * u], Color32::from_rgb(214, 52, 44), Stroke::new(1.5 * u, Color32::WHITE)));
        }
        if p.dark > 0.0 {
            g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha((p.dark * 255.0) as u8));
        }
        if p.paused {
            g.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(165));
            let c = r.center() - vec2(0.0, 130.0 * u);
            words(&g, c, Align2::CENTER_CENTER, "Driftwood Isle", 44.0 * u, GOLD);
            for (k, (key, what)) in [("W A S D", "Move"), ("Mouse", "Look (wheel: closer, further)"), ("Shift", "Sprint"), ("Alt", "Stroll"), ("Space", "Jump"), ("E", "Talk, search"), ("Tab", "Map (again: the whole sea)"), ("R", "Back to the pier"), ("Esc", "Carry on"), ("F10", "Quit")].into_iter().enumerate() {
                let y = c.y + (52.0 + k as f32 * 26.0) * u;
                words(&g, pos2(c.x - 18.0 * u, y), Align2::RIGHT_CENTER, key, 16.0 * u, GOLD);
                words(&g, pos2(c.x + 18.0 * u, y), Align2::LEFT_CENTER, what, 16.0 * u, CREAM);
            }
        }
    }
}
