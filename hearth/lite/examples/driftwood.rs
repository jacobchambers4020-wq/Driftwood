use glam::{Quat, Vec2};
use hearth_game::{levels, run, Game, Input, Settings, View};
use hearth_world::{Time, Transform, World};
use std::path::PathBuf;

const CART: Vec2 = Vec2::new(-22., 40.);
const PORT: Vec2 = Vec2::new(3., -24.);
const VALE: Vec2 = Vec2::new(-50., -5.);
const START: Vec2 = Vec2::new(0., -21.);
// The island GLB stores 361 rows of 361 vertices. Rows here run south to north.
fn ground(data: &[u8], p: Vec2) -> f32 {
    let v = (p - Vec2::new(-92., -67.)) * (360. / 184.);
    if v.min_element() < 0. || v.max_element() >= 360. {
        return -4.;
    }
    let n = v.x as usize + 361 * v.y as usize;
    let h = |i: usize| f32::from_le_bytes(data[i * 4..i * 4 + 4].try_into().unwrap());
    let a = v.x.fract();
    let b = v.y.fract();
    (1. - b) * ((1. - a) * h(n) + a * h(n + 1)) + b * ((1. - a) * h(n + 361) + a * h(n + 362))
}
struct Voyage {
    terrain: Vec<u8>,
    pos: Vec2,
    yaw: f32,
    pitch: f32,
    energy: f32,
    stage: usize,
    coins: u32,
    msg: &'static str,
}
impl Voyage {
    fn new(terrain: Vec<u8>) -> Self {
        assert_eq!(terrain.len(), 361 * 361 * 4);
        Self {
            terrain,
            pos: START,
            yaw: -2.3561945,
            pitch: -0.15,
            energy: 100.,
            stage: 0,
            coins: 0,
            msg: "Find the dockmaster by the harbor.",
        }
    }
    fn target(&self) -> Vec2 {
        if self.stage == 1 {
            VALE
        } else if self.stage == 3 {
            CART
        } else {
            PORT
        }
    }
    fn interact(&mut self) {
        if self.pos.distance(self.target()) > 3. {
            self.msg = "Move closer to speak.";
            return;
        }
        self.msg = match self.stage {
            0 => {
                self.stage = 1;
                "Dockmaster — Take this sealed manifest to Lt. Vale at the western fort."
            }
            1 => {
                self.stage = 2;
                "Vale — One cargo cart is missing. Take my signed receipt back to the docks."
            }
            2 => {
                self.stage = 3;
                self.coins += 25;
                "Dockmaster — A cart missing? I'll warn the crews. Take 25 coins. Check Red Pass for our cart."
            }
            3 => {
                self.stage = 4;
                "The axle is broken. Take the cargo seal back to the harbor."
            }
            4 => {
                self.stage = 5;
                self.coins += 40;
                "Dockmaster — Our seal! I’ll send a repair crew. Here’s 40 coins."
            }
            _ => "Dockmaster — You've earned your pay, sailor.",
        }
    }
    fn reset(&mut self) {
        self.pos = START;
        self.energy = 100.;
        self.yaw = -2.3561945;
        self.pitch = -0.15;
        self.msg = "Back at the harbor.";
    }
    fn swimming(&self) -> bool {
        ground(&self.terrain, self.pos) < -0.85
    }
    fn walk(&mut self, dir: Vec2, fast: bool, dt: f32) {
        let wet = self.swimming();
        let sprint = fast && !wet && self.energy > 5. && dir.length_squared() > 0.01;
        let speed = if wet {
            2.6
        } else if sprint {
            7.
        } else {
            4.
        };
        let step = dir.clamp_length_max(1.) * speed * dt;
        for delta in [Vec2::X * step.x, Vec2::Y * step.y] {
            let next = self.pos + delta;
            let rise = ground(&self.terrain, next) - ground(&self.terrain, self.pos);
            if rise <= delta.length() * 1.2 + 0.0001
                && next.distance(PORT) > 0.8
                && next.distance(VALE) > 0.8
            {
                self.pos = next;
            }
        }
        self.energy = (self.energy
            + dt * if wet {
                -4.
            } else if sprint {
                -10.
            } else {
                12.
            })
        .clamp(0., 100.);
        if wet && self.energy <= 0. {
            self.reset();
            self.msg = "A fishing crew pulled you from the water.";
        }
    }
}
fn step(w: &mut World) {
    let Some(i) = w.resource::<Input>() else {
        return;
    };
    let dt = w.resource::<Time>().map_or(0., |t| t.delta.clamp(0., 0.05));
    let motion = Vec2::new(i.axis("move_x"), i.axis("move_y"));
    let (sx, mx) = i.axis_parts("look_x");
    let (sy, my) = i.axis_parts("look_y");
    let (run, talk, reset) = (i.held("sprint"), i.pressed("interact"), i.pressed("reload"));
    let Some(v) = w.resource_mut::<Voyage>() else {
        return;
    };
    v.yaw -= (sx * 90. * dt + mx).to_radians();
    v.pitch = (v.pitch + (sy * 90. * dt + my).to_radians()).clamp(-1.45, 1.45);
    if reset {
        v.reset();
    }
    v.walk(Vec2::from_angle(v.yaw).rotate(motion), run, dt);
    if talk {
        v.interact();
    }
    let eye = v.pos.extend((ground(&v.terrain, v.pos) + 1.65).max(0.45));
    let rot = Quat::from_rotation_z(v.yaw) * Quat::from_rotation_x(v.pitch);
    let cam = w.query::<View>().next().map(|(e, _)| e);
    if let Some(t) = cam.and_then(|e| w.get_mut::<Transform>(e)) {
        t.translation = eye;
        t.rotation = rot;
    }
}
// Use full island meshes directly instead of rebuilding distant copies at every launch.
fn load_isle(
    w: &mut World,
    r: &mut hearth_render::Renderer,
    folder: &std::path::Path,
) -> Result<Vec<String>, String> {
    use hearth_game::models::{self, KeptPictures, ModelRef};
    let (_, mut notes) = levels::registry().load_file(w, &folder.join("Driftwood.level.json"))?;
    let files: Vec<_> = w
        .query::<ModelRef>()
        .map(|(e, m)| (e, m.file.clone()))
        .collect();
    let mut pictures = KeptPictures::new();
    let mut loaded = std::collections::HashMap::new();
    for (e, path) in files {
        w.remove::<ModelRef>(e);
        if !loaded.contains_key(&path) {
            let file = hearth_assets::load(&folder.join(&path))?;
            let (model, issues, _) = models::upload_close(r, file, &mut pictures);
            notes.extend(issues);
            loaded.insert(path.clone(), model);
        }
        notes.extend(models::instantiate(w, &loaded[&path], e)?);
    }
    notes.extend(models::resolve(w, r, folder));
    Ok(notes)
}
fn main() -> Result<(), String> {
    let folder = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_exe().unwrap().with_file_name("scene"));
    let mut game = Game::new("Driftwood Isle | The missing cart");
    game.world.insert_resource(Voyage::new(
        std::fs::read(folder.join("ground.bin")).map_err(|e| e.to_string())?,
    ));
    game.update.add("Explore Driftwood", step);
    game.add_ui("Log", |ui, w| {
        let Some(v) = w.resource::<Voyage>() else {
            return;
        };
        egui::Window::new("Driftwood Isle")
            .default_width(300.)
            .show(ui.ctx(), |ui| {
                ui.label(format!(
                    "{}   •   Stamina {:.0}   •   {} coins",
                    if v.swimming() { "Swimming" } else { "On foot" },
                    v.energy,
                    v.coins
                ));
                ui.label(v.msg);
                if v.stage < 5 {
                    let d = v.target() - v.pos;
                    let local = Vec2::from_angle(-v.yaw).rotate(d);
                    let angle = local.x.atan2(local.y).to_degrees();
                    let hint = if d.length() <= 3. {
                        if v.stage == 3 {
                            "E to inspect"
                        } else {
                            "E to speak"
                        }
                    } else if angle.abs() < 10. {
                        "Ahead"
                    } else if angle > 0. {
                        "Turn right"
                    } else {
                        "Turn left"
                    };
                    ui.strong(format!(
                        "{}  {:.0} m  •  {}",
                        if v.stage == 1 {
                            "Lt. Vale"
                        } else if v.stage == 3 {
                            "Lost cart"
                        } else {
                            "Dockmaster"
                        },
                        d.length(),
                        hint
                    ));
                } else {
                    ui.strong("Cart located • Free exploration");
                }
                ui.small("WASD move   •   Mouse look   •   Shift sprint   •   R rescue");
            });
    });
    if let Some(list) = std::env::var_os("DRIFTWOOD_SHOTS") {
        let width = std::env::var("SHOT_WIDTH")
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1280);
        let height = width * 9 / 16;
        eprintln!("Starting renderer");
        let mut r = hearth_render::Renderer::headless(width, height)?;
        eprintln!("Loading scene");
        let notes = load_isle(&mut game.world, &mut r, &folder)?;
        eprintln!("{notes:?}");
        game.tick(0.016);
        let cam = game.world.query::<View>().next().unwrap().0;
        let mut scene = hearth_render::Scene::default();
        for line in std::fs::read_to_string(list)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let mut words = line.split_whitespace();
            let Some(id) = words.next() else { continue };
            if !id.chars().all(|c| c.is_ascii_alphanumeric()) {
                return Err("Invalid view name".into());
            }
            let a: Vec<f32> = words
                .map(str::parse)
                .collect::<Result<_, _>>()
                .map_err(|_| "Invalid camera")?;
            if a.len() != 6 {
                return Err("Expected six coordinates".into());
            }
            let t = game.world.get_mut::<Transform>(cam).unwrap();
            t.translation = glam::Vec3::from_slice(&a);
            let d = (glam::Vec3::from_slice(&a[3..]) - t.translation).normalize();
            t.rotation =
                Quat::from_rotation_z((-d.x).atan2(d.y)) * Quat::from_rotation_x(d.z.asin());
            game.world.update_transforms();
            hearth_game::extract(&game.world, &mut scene);
            let rgba = if id == "Arrival" {
                game.tick(0.016);
                let mut shooter = hearth_game::ui::Shooter::new(&mut r);
                shooter.shoot(&mut game, &mut r, 2)?
            } else {
                r.render(&scene)?
            };
            hearth_render::save_png(&PathBuf::from(format!("{id}.png")), &rgba, width, height)
                .map_err(|e| e.to_string())?;
            eprintln!("Captured {id}");
        }
        return Ok(());
    }
    run(
        game,
        Settings {
            capture_mouse: true,
            ..Default::default()
        },
        move |g, r, _| {
            let notes = load_isle(&mut g.world, r, &folder).expect("Load Driftwood");
            g.note(notes);
        },
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> PathBuf {
        PathBuf::from(std::env::var_os("DRIFTWOOD_SCENE").expect("set DRIFTWOOD_SCENE"))
    }
    fn start() -> Voyage {
        Voyage::new(std::fs::read(scene().join("ground.bin")).unwrap())
    }
    fn approach(v: &mut Voyage, p: Vec2) {
        for _ in 0..1800 {
            let d = p - v.pos;
            if d.length() < 2.0 {
                return;
            }
            v.walk(d, false, 1. / 60.);
        }
        panic!("stopped at {:?}", v.pos)
    }
    #[test]
    fn delivery() {
        let mut v = start();
        v.interact();
        assert_eq!(v.stage, 0);
        for p in [PORT, VALE, PORT, PORT] {
            approach(&mut v, p);
            v.interact();
        }
        assert_eq!((v.stage, v.coins), (3, 25));
    }
    #[test]
    fn cart_route() {
        let mut v = start();
        for p in [PORT, VALE, PORT, CART, PORT, PORT] {
            approach(&mut v, p);
            v.interact();
        }
        assert_eq!((v.stage, v.coins), (5, 65));
    }
    #[test]
    fn rescue() {
        let mut v = start();
        v.pos = Vec2::new(0., -60.);
        assert!(v.swimming());
        for _ in 0..510 {
            v.walk(Vec2::ZERO, false, 0.05);
        }
        assert_eq!(v.pos, START);
        assert!(!v.swimming());
    }
    #[test]
    fn hearth_input_and_camera() {
        use hearth_game::Control;
        use winit::keyboard::KeyCode;
        let mut g = Game::new("Test");
        let (_, notes) = levels::registry()
            .load_file(&mut g.world, &scene().join("Driftwood.level.json"))
            .unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(g.world.query::<View>().count(), 1);
        g.world.insert_resource(start());
        g.update.add("Walk", step);
        g.input_mut().set(Control::Key(KeyCode::KeyW), true);
        for _ in 0..10 {
            g.tick(1. / 60.);
        }
        let p = g.world.resource::<Voyage>().unwrap().pos;
        assert!(p.distance(START) > 0.4);
        let e = g.world.query::<View>().next().unwrap().0;
        assert_eq!(
            g.world.get::<Transform>(e).unwrap().translation.truncate(),
            p
        );
    }
    #[test]
    fn import_models() {
        let level: serde_json::Value =
            serde_json::from_slice(&std::fs::read(scene().join("Driftwood.level.json")).unwrap())
                .unwrap();
        let mut names = std::collections::HashSet::new();
        for e in level["entities"].as_array().unwrap() {
            if let Some(name) = e["components"]["Model"]["file"].as_str() {
                if names.insert(name) {
                    let model = hearth_assets::load(&scene().join(name))
                        .unwrap_or_else(|err| panic!("{name}: {err}"));
                    assert!(!model.meshes.is_empty(), "{name}");
                }
            }
        }
        assert!(names.len() >= 20);
    }
}
