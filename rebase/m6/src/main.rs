//! Driving in the city. From m1/viewer/drive.js. Stopping the camera at walls is mine, not the game's.
//!   dsf.exe                       the window
//!   dsf.exe --shot picture.png [--size 1280x720] [--car 62] [--place 0] [--camera 0] [--steps 480] [--gas 1] [--brake 1] [--steer 1] [--plain] [--mph] [--wide] [--frames 300 [--slide]]
#![windows_subsystem = "windows"]
use dsf::{camera::Chase, carmodel::{CarPainter, Model, Pose}, city::City, collision::*, data::{self, Data}, gl, hud::Hud, math::*, png, screen::Screen, smoke::{Random, Smoke}, vehicle::*, win::{self, key, Event, Window}};
use std::{collections::HashSet, f64::consts::PI, fs::File, io::{BufWriter, Write}, time::Instant};

const SPOTS: [(&str, V3, f64); 4] = [ // x, height to look from, z; heading. The height itself comes from the collision data
    ("Ambulance mission start", [-432.7, 45., 2009.1], 120.), ("Downtown street", [-320.2, 45., 1947.9], 120.), ("Freeway ramp", [-972., 58., 1324.], 18.), ("Long downhill", [-672., 94., 2788.], 102.),
];
const NEAR: f64 = 0.2; const RAD: f64 = PI / 180.;
const KEYS: &str = "W\tgas\nS\tbrake and reverse\nA, D\tsteer (or the arrow keys)\nSpace\thandbrake\nC\tcamera: chase, bonnet, bumper\nR\tback on wheels\nT\tback to start\nN\trecord the drive\nTab\twider map\n~ or H\thide the menu\nF11\tfull screen\n\nDrag the mouse to look around.";
mod id { pub const CAR: u32 = 100; pub const PLACE: u32 = 200; pub const KMH: u32 = 300; pub const MPH: u32 = 301; pub const EFFECTS: u32 = 302; pub const FOG: u32 = 303; pub const MAP: u32 = 304; pub const CAMERA: u32 = 305; pub const FULL: u32 = 306; pub const HIDE: u32 = 307;
    pub const RECORD: u32 = 308; pub const FLIP: u32 = 309; pub const START: u32 = 310; pub const KEYS: u32 = 311; pub const ABOUT: u32 = 312; pub const EXIT: u32 = 313; }

/// A drive written down every 1/24 s, much like by the logger inside the game (read by m5/podglad.py)
struct Tape { out: BufWriter<File>, n: u32 }
impl Tape {
    fn new(data: &Data) -> std::io::Result<Tape> {
        let (t, dir) = (win::now(), data.logs()); std::fs::create_dir_all(&dir)?;
        let name = format!("podglad-{}{:02}{:02}-{:02}{:02}{:02}.jsonl", t.year, t.month, t.day, t.hour, t.minute, t.second); Ok(Tape { out: BufWriter::new(File::options().create(true).append(true).open(dir.join(name))?), n: 0 })
    }
    fn step(&mut self, car: u32, c: &Vehicle, i: Input) -> std::io::Result<()> {
        self.n += 1; if self.n % 10 != 0 { return Ok(()); }
        let r = |x: f64| (x * 1e4 + 0.5).floor() / 1e4; let v = |a: V3| { let [x, y, z] = a.map(r); format!("[{x},{y},{z}]") }; let kinds: Vec<String> = c.wheels.iter().map(|w| w.ground.map_or(-1, |g| g.kind).to_string()).collect();
        writeln!(self.out, "{{\"id\":{car},\"i\":{},\"t\":{},\"P\":{},\"X\":{},\"Y\":{},\"Z\":{},\"V\":{},\"W\":{},\"gas\":{},\"brake\":{},\"hand\":{},\"dc\":{},\"steer\":{},\"bal\":{},\"gear\":{},\"axle\":{},\"n\":{},\"hit\":{},\"type\":[{}]}}",
            self.n / 10, self.n as f64 / 240., v(c.pos), v(c.x), v(c.y), v(c.z), v(c.vel), v(c.ang), i.gas, i.brake, i.hand, r(c.stick), r(c.steer), r(c.bal), c.gear, r(c.axle), c.down, r(c.hit), kinds.join(","))?;
        if self.n % 480 == 0 { self.out.flush()?; } Ok(())
    }
}

/// The player's car is stored under the name of its driver
fn car_name(n: &str) -> String { if n == "Tanner" { "Dodge Challenger R/T (Tanner)".into() } else { n.split('|').next().unwrap_or(n).into() } }

struct Game {
    data: Data, screen: Screen, city: City, world: World, painter: CarPainter, smoke: Smoke, hud: Hud, cars: Vec<(u32, String)>,
    id: u32, model: Model, car: Vehicle, place: usize, chase: Chase, shots: [Pose; 2], half: bool, rest: f64, camera: usize, look: [f64; 2], held: bool, effects: bool, fog: bool, rnd: Random, tape: Option<Tape>,
}

fn snap(c: &Vehicle) -> Pose { Pose { part: 0., pos: c.pos, x: c.x, y: c.y, z: c.z, steer: c.steer, wheels: c.wheels.iter().map(|w| [w.up, w.spin]).collect() } }

impl Game {
    fn load(data: Data, id: Option<u32>, place: usize) -> Result<Game, String> {
        let var = |n| data.var("cars/index.js", n);
        let cars: Vec<(u32, String)> = var("CARS")?.arr().iter().map(|c| (c["id"].f() as u32, car_name(c["name"].str()))).collect(); let id = id.or(cars.first().map(|c| c.0)).ok_or("No cars. Run export_car.py")?;
        let screen = Screen::new(&png::base64(var("LUT")?.str()), &png::base64(var("NOISE")?.str()))?; let world = World::load(&data)?; let city = City::load(&data)?; let hud = Hud::new(&data, &world)?;
        let smoke = Smoke::new(&data.png("hud/smoke.png")?)?; let c = data.car(id)?; let car = Vehicle::new(&data::drive(&c), &world); let seed = win::now(); let seed = 1 + seed.ms as u64 + seed.second as u64 * 1000 + seed.minute as u64 * 60000;
        let mut g = Game { screen, city, world, painter: CarPainter::new()?, smoke, hud, cars, id, model: Model::load(&c)?, chase: Chase::new(&car), shots: [snap(&car), snap(&car)], car, place, half: false, rest: 0., camera: 0, look: [0.; 2], held: false,
            effects: true, fog: true, rnd: Random(seed * 0x9E3779B97F4A7C15), tape: None, data };
        g.respawn(); Ok(g)
    }
    /// Car and camera are calculated every 1/120 s while the screen refreshes at its own pace. What is drawn is a moment between the last two steps,
    /// the same one for both (up to 8 ms late). Otherwise at 144 Hz the car jumped by several cm and left a double image.
    fn restart(&mut self) { self.chase = Chase::new(&self.car); self.half = false; self.rest = 0.; self.shots = [snap(&self.car), snap(&self.car)]; }
    fn respawn(&mut self) { let (_, at, heading) = SPOTS[self.place]; self.car.place(&self.world, at, heading); self.restart(); self.smoke.clear(); self.look = [0.; 2]; }
    fn flip(&mut self) { self.car.flip(&self.world); self.restart(); }
    fn choose(&mut self, id: u32) -> Result<(), String> {
        let c = self.data.car(id)?; self.model = Model::load(&c)?; let (at, heading) = (self.car.pos, self.car.heading()); self.car = Vehicle::new(&data::drive(&c), &self.world); self.id = id; self.car.place(&self.world, at, heading); self.restart(); Ok(())
    }
    fn step(&mut self, input: Input) {
        self.car.step(&self.world, input); self.half = !self.half; if self.half { self.chase.step(&self.car); self.shots.swap(0, 1); self.shots[1] = snap(&self.car); }
        if let Some(t) = &mut self.tape { if t.step(self.id, &self.car, input).is_err() { self.tape = None; } } // no room on the disk: stop recording, not the game
    }
    fn between(&self) -> Pose {
        let part = clamp((self.rest + if self.half { 0. } else { STEP }) / (2. * STEP), 0., 1.); let [a, b] = &self.shots; let axis = |p, q| norm(ease(p, q, part));
        Pose { part, pos: ease(a.pos, b.pos, part), x: axis(a.x, b.x), y: axis(a.y, b.y), z: axis(a.z, b.z), steer: mix(a.steer, b.steer, part), wheels: a.wheels.iter().zip(&b.wheels).map(|(p, q)| [mix(p[0], q[0], part), mix(p[1], q[1], part)]).collect() }
    }
    /// Camera: eye, the point it looks at, vertical field of view in degrees
    fn watch(&mut self, s: &Pose, dt: f64) -> (V3, V3, f64) {
        let c = &self.car; if !self.held && len(c.vel) > 3. { let k = (-dt * 2.5).exp(); self.look = self.look.map(|x| x * k); } let [yaw, pitch] = self.look;
        let tall = |deg: f64| 2. * ((deg * RAD / 2.).tan() * 9. / 16.).atan() / RAD; let p = |i| c.p(i);
        if self.camera > 0 { // bonnet: p535-p537, bumper: p327-p329; height above the road + 0.30 m (measured in driversf-forza, research/cockpit.md)
            let hood = self.camera == 1; let i = if hood { 535 } else { 327 }; let l = [p(i), p(i + 1) + 0.3 + self.model.hub_y - p(360), p(i + 2) + if hood { 0. } else { self.model.max[2] }]; let tilt = 2. * RAD - pitch;
            let eye = add(add(add(s.pos, s.x, l[0] - c.com[0]), s.y, l[1] - c.com[1]), s.z, l[2] - c.com[2]); return (eye, add(add(add(eye, s.z, yaw.cos()), s.x, yaw.sin()), s.y, tilt.tan()), tall(p(308)));
        }
        let g = self.chase.view(c, s.part, yaw, pitch); let (base, line) = (add(s.pos, g.base, 1.), sub(g.eye, g.base)); let far = len(line); let dir = mulk(line, 1. / far); let mut d = 0.;
        while d < far { // move back from the car as long as the way is clear
            let [x, y, z] = add(base, dir, d + 0.25 + 0.3);
            if self.world.wall(x, y, z).is_some_and(|w| w.solid || w.depth < 1.) || self.world.solids(x, z, 0.).iter().any(|b| b.lo < y && b.hi > y && inside(&b.hull, x, z) && b.slab(x, z).is_none_or(|q| q.0 > y)) { break; }
            d += 0.25;
        }
        let mut eye = add(base, dir, d.min(far).max(1.2)); if let Some(h) = self.world.ground(eye[0], eye[2], eye[1] + 1.5) { eye[1] = eye[1].max(h.h + 0.35); }
        (eye, add(s.pos, g.at, 1.), tall(g.fov))
    }
    fn draw(&mut self, dt: f64, shift: [f64; 2]) {
        let s = self.between(); let (eye, at, fov) = self.watch(&s, dt); let dir = norm(sub(at, eye)); let (w, h) = (self.screen.w, self.screen.h);
        let cam = view(eye, at, fov * RAD, w as f64 / h as f64, NEAR, 5000.); let right = norm(cross(dir, [0., 1., 0.])); let up = cross(right, dir); let light = self.city.light_at(s.pos[0], s.pos[2]); let far = len(sub(eye, s.pos));
        self.screen.begin(&cam, eye); self.city.draw(&cam, eye, right, up, self.fog, false); self.painter.draw_shadow(&self.world, &self.car, &s, &cam, far, NEAR, light);
        if self.camera != 2 { self.painter.draw(&self.model, &self.car, &s, &cam, eye, far, NEAR, light); }
        self.city.draw(&cam, eye, right, up, self.fog, true); self.smoke.step(&self.car, dt); self.smoke.draw(&cam, eye, right, up);
        self.screen.present(self.effects, shift); self.hud.draw(&self.data, self.id, w, h, s.pos, dir, s.z, self.car.shown().abs());
    }
    fn about(&self) -> String {
        let c = &self.car; let name = self.cars.iter().find(|q| q.0 == self.id).map_or("", |q| q.1.as_str());
        format!("{name}\n{:.0} kg, {} gears, top speed {:.0} km/h ({:.0} mph)\nHandling data read from the game files.\n\n{}\n\n{}, OpenGL {}", c.mass, c.gears.len(), c.p(160) * 1.609, c.p(160), self.city.about, gl::about(gl::RENDERER), gl::about(gl::VERSION))
    }
}

fn play(mut win: Window, data: Data) -> Result<(), String> {
    win.show(); win.title("Loading…"); gl::gl().Clear(gl::COLOR_BUFFER_BIT); win.swap(); win.events(); win.vsync(true);
    let mut g = Game::load(data, None, 0)?; let line = || (0, String::new()); let item = |id, s: &str| (id, s.to_string());
    win.menu(&[("&Car", g.cars.iter().enumerate().map(|(i, c)| (id::CAR + i as u32, c.1.clone())).collect()), ("&Place", SPOTS.iter().enumerate().map(|(i, s)| (id::PLACE + i as u32, s.0.to_string())).collect()),
        ("&View", vec![item(id::KMH, "Speed in km/h"), item(id::MPH, "Speed in mph"), line(), item(id::EFFECTS, "Game picture effects"), item(id::FOG, "Fog"), item(id::MAP, "Wider map\tTab"), item(id::CAMERA, "Next camera\tC"), line(), item(id::FULL, "Full screen\tF11"), item(id::HIDE, "Hide the menu\t~ or H")]),
        ("&Drive", vec![item(id::FLIP, "Back on wheels\tR"), item(id::START, "Back to start\tT"), item(id::RECORD, "Record\tN"), line(), item(id::EXIT, "Exit")]), ("&Help", vec![item(id::KEYS, "Keys"), item(id::ABOUT, "About this car and place")])]);
    let mut keys: HashSet<u16> = HashSet::new(); let (mut last, mut titled, mut frames) = (Instant::now(), Instant::now(), 0); let mut ticks = true;
    loop {
        for e in win.events() {
            let mut command = 0;
            match e {
                Event::Close => return Ok(()), Event::Lost => keys.clear(), Event::Up(k) => { keys.remove(&k); } Event::Grab(on) => g.held = on,
                Event::Move(x, y) => { g.look[0] -= x as f64 * 0.005; g.look[1] = clamp(g.look[1] + y as f64 * 0.004, -0.2, 1.2); }
                Event::Down(k) => { keys.insert(k); command = match k { key::C => id::CAMERA, key::R => id::FLIP, key::T => id::START, key::TAB => id::MAP, key::N => id::RECORD, key::TILDE | key::H => id::HIDE, key::F11 => id::FULL, key::ESC if win.full() => id::FULL, _ => 0 }; }
                Event::Menu(m) => command = m,
            }
            match command {
                0 => continue, id::CAMERA => g.camera = (g.camera + 1) % 3, id::FLIP => g.flip(), id::START => g.respawn(), id::MAP => g.hud.wide = !g.hud.wide, id::KMH => g.hud.mph = false, id::MPH => g.hud.mph = true, id::EFFECTS => g.effects = !g.effects, id::FOG => g.fog = !g.fog,
                id::HIDE => win.toggle_menu(), id::FULL => win.toggle_full(), id::EXIT => return Ok(()), id::KEYS => win.say("Keys", KEYS), id::ABOUT => win.say("About", &g.about()),
                id::RECORD => g.tape = if g.tape.is_some() { None } else { Tape::new(&g.data).map_err(|e| win.say("Recording", &format!("Cannot save the recording: {e}"))).ok() },
                m if m >= id::PLACE => { g.place = (m - id::PLACE) as usize; g.respawn(); } m => { let car = g.cars[(m - id::CAR) as usize].0; g.choose(car)?; }
            }
            ticks = true;
        }
        if ticks {
            ticks = false; for (i, on) in [(id::KMH, !g.hud.mph), (id::MPH, g.hud.mph), (id::EFFECTS, g.effects), (id::FOG, g.fog), (id::MAP, g.hud.wide), (id::RECORD, g.tape.is_some())] { win.tick(i, on); }
            for (i, c) in g.cars.iter().enumerate() { win.tick(id::CAR + i as u32, c.0 == g.id); } for i in 0..SPOTS.len() { win.tick(id::PLACE + i as u32, i == g.place); }
        }
        let dt = last.elapsed().as_secs_f64().min(0.1); last = Instant::now(); let on = |a, b| (keys.contains(&a) || keys.contains(&b)) as i32 as f64;
        let input = Input { gas: on(key::W, key::UP), brake: on(key::S, key::DOWN), steer: on(key::A, key::LEFT) - on(key::D, key::RIGHT), hand: keys.contains(&key::SPACE) };
        g.rest += dt; while g.rest >= STEP { g.step(input); g.rest -= STEP; }
        let (w, h) = win.size(); if w < 16 || h < 16 { std::thread::sleep(std::time::Duration::from_millis(30)); continue; } // minimised
        g.screen.resize(w, h)?; let shift = [g.rnd.next(), g.rnd.next()]; g.draw(dt, shift); win.swap(); frames += 1;
        let since = titled.elapsed().as_secs_f64();
        if since > 0.5 {
            let name = g.cars.iter().find(|c| c.0 == g.id).map_or("", |c| c.1.as_str()); let tape = g.tape.as_ref().map_or(String::new(), |t| format!("  |  ● Recording {}:{:02}", t.n / 14400, t.n / 240 % 60));
            win.title(&format!("DSF: driving in San Francisco  |  {name}  |  {:.0} fps{tape}", frames as f64 / since)); titled = Instant::now(); frames = 0;
        }
    }
}

/// A picture without showing the window: for the tests and the comparison with the web version
fn shot(data: Data, a: &[String]) -> Result<(), String> {
    let get = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)); let num = |n: &str, d: f64| get(n).map_or(Ok(d), |s| s.parse().map_err(|_| format!("{n}: {s} is not a number"))); let has = |n: &str| a.iter().any(|x| x == n);
    let file = get("--shot").ok_or("--shot needs a file name")?; let size = get("--size").map_or("1280x720", |s| s.as_str()); let (w, h) = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("--size: for example 1280x720")?;
    let _win = Window::new("dsf")?; let place = (num("--place", 0.)? as usize).min(SPOTS.len() - 1); let t = Instant::now(); let id = get("--car").map(|_| num("--car", 0.)).transpose()?.map(|x| x as u32); let mut g = Game::load(data, id, place)?; let loaded = t.elapsed();
    g.screen.resize(w, h)?; g.screen.hide()?; g.camera = num("--camera", 0.)? as usize % 3; g.effects = !has("--plain"); g.hud.mph = has("--mph"); g.hud.wide = has("--wide");
    let input = Input { gas: num("--gas", 0.)?, brake: num("--brake", 0.)?, steer: num("--steer", 0.)?, hand: has("--hand") };
    for _ in 0..num("--steps", 480.)? as usize { g.step(input); }
    g.rest = 0.; g.draw(0., [0.5; 2]); let mut img = g.screen.picture(); let frames = num("--frames", 0.)?; let input = if has("--slide") { Input { gas: 0., brake: 0., steer: 1., hand: true } } else { input };
    if frames > 0. { let t = Instant::now(); for _ in 0..frames as usize { for _ in 0..4 { g.step(input); } g.draw(1. / 60., [0.5; 2]); } img = g.screen.picture(); println!("{:.2} ms na klatkę", t.elapsed().as_secs_f64() * 1000. / frames); }
    println!("wczytanie {:.2} s; {}; błąd OpenGL {:#x}; auto {:?}, {:.1} km/h", loaded.as_secs_f64(), gl::about(gl::RENDERER), gl::gl().GetError(), g.car.pos.map(|x| (x * 1e3).round() / 1e3), g.car.speed() * 3.6);
    std::fs::write(file, png::write(&img)).map_err(|e| format!("{file}: {e}"))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let quiet = a.iter().any(|x| x == "--shot");
    let done = Data::find().and_then(|d| if quiet { shot(d, &a) } else { play(Window::new("DSF: driving in San Francisco")?, d) });
    if let Err(e) = done { if quiet { eprintln!("Error: {e}"); } else { win::complain(&e); } std::process::exit(1); }
}
