//! Driving in the city, straight from the files of the user's own copy of the game. From m1/viewer/drive.js. Stopping the camera at walls is mine, not the game's.
//!   dsf.exe                       the window. When a newer dsf.exe is built it starts that one by itself (--resume), in the same place
//!   dsf.exe --shot picture.png [--size 1280x720] [--car 62] [--paint 0] [--body 0] [--place 0 | --at x,z,heading] [--camera 0 [--look yaw,pitch]] [--steps 480] [--hit x,y,z,nx,ny,nz,speed;... [--then 240] [--hurt]] [--gas 1] [--brake 1] [--steer 1] [--plain] [--mph] [--wide] [--frames 300 [--slide | --stop]] [--style "look=original blur=1 edges=2 scale=0.67"]
//!   dsf.exe --remote              no window, orders on the standard input (remote.rs)
//!   dsf.exe --pack file.exe       one program with the game's files and the larger textures inside (bundle.rs)
#![windows_subsystem = "windows"]
use dsf::{bundle, camera::Chase, carmodel::{CarPainter, Model, Pose}, cars::{Car, Garage}, city::City, collision::*, damage::Damage, data::{self, Name}, gpu::{self, gpu}, hud::Hud, jobs::Jobs, math::*, media::{Media, MOODS}, pack::Res, png, render::{self, Screen}, smoke::{Random, Smoke}, vehicle::*, win::{self, key, Event, Item, Window}};
use std::{collections::HashSet, f64::consts::PI, fs::File, io::{BufWriter, Write}, path::Path, sync::Arc, time::Instant};

mod remote;

const SPOTS: [(&str, V3, f64); 4] = [ // x, height to look from, z; heading. The height itself comes from the collision data
    ("Ambulance mission start", [-432.7, 45., 2009.1], 120.), ("Downtown street", [-320.2, 45., 1947.9], 120.), ("Freeway ramp", [-972., 58., 1324.], 18.), ("Long downhill", [-672., 94., 2788.], 102.),
];
const RAD: f64 = PI / 180.;
const KEYS: &str = "W\tgas\nS\tbrake and reverse\nA, D\tsteer (or the arrow keys)\nSpace\thandbrake\nC\tcamera: chase, bonnet, bumper\nF2\toriginal look of the game or the modern one\nF3\tDLSS 5: redrawn by a neural network (GeForce RTX 50, or OpenNR on a Radeon; slow)\nF4\tframe generation: one more picture between two\nF5\ttextures four times larger or those of the game\nF6\tvolumetric clouds or the painted sky of the game\nF7\tnext mood of the game\nF8\tConsole over the original look on or off; in the modern look: the next picture\nF9\tnew light or the light of the original game\nP\tnext paint\nB\tnext body version (some cars)\nR\tback on wheels and repaired\nT\tback to start\nN\trecord the drive\nF12\tthe same place and car in the real game (only in the project)\nTab\twider map\n~ or H\thide the menu\nF11\tfull screen\n\nDrag the mouse to look around.";
mod id { pub const CONSOLE: u32 = 330; pub const CAR: u32 = 1000; pub const PAINT: u32 = 314; pub const BODY: u32 = 315; pub const PLACE: u32 = 200; pub const KMH: u32 = 300; pub const MPH: u32 = 301; pub const EFFECTS: u32 = 302; pub const FOG: u32 = 303; pub const MAP: u32 = 304; pub const CAMERA: u32 = 305; pub const FULL: u32 = 306; pub const HIDE: u32 = 307;
    pub const RECORD: u32 = 308; pub const FLIP: u32 = 309; pub const START: u32 = 310; pub const KEYS: u32 = 311; pub const SWITCH: u32 = 400; pub const EDGES: u32 = 420; pub const SCALE: u32 = 430; pub const SYNC: u32 = 440; pub const FILM: u32 = 450; pub const MOOD: u32 = 460; pub const ABOUT: u32 = 312; pub const EXIT: u32 = 313; pub const RESET: u32 = 316; pub const TWIN: u32 = 317; pub const LOOK: u32 = 320; }

/// A drive written down every 1/24 s, much like by the logger inside the game (read by m5/podglad.py)
struct Tape { out: BufWriter<File>, n: u32 }
impl Tape {
    fn new() -> std::io::Result<Tape> {
        let (t, dir) = (win::now(), data::logs()); std::fs::create_dir_all(&dir)?;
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

/// A place to start: the point is x, height to look from, z
struct Place { name: String, at: V3, heading: f64 }
/// The road closest to a point, and the direction in which it is longest
fn road(w: &World, x: f64, z: f64) -> Option<(V3, f64)> {
    let on = |x: f64, z: f64, h: f64| w.ground(x, z, h + 1.5).filter(|g| g.kind == 5 && (g.h - h).abs() < 1.5).map(|g| g.h);
    let spot = (0..60).flat_map(|r| (0..24).map(move |k| (r as f64 * 2.5, k as f64 * PI / 12.))).find_map(|(r, a)| { let (x, z) = (x + r * a.sin(), z + r * a.cos()); let h = w.ground(x, z, 1e4).filter(|g| g.kind == 5)?.h; (0..8).all(|k| { let a = k as f64 * PI / 4.; on(x + 3. * a.sin(), z + 3. * a.cos(), h).is_some() }).then_some([x, h, z]) })?;
    let long = |a: f64| { let (mut h, mut d) = (spot[1], 0.); while d < 150. { d += 3.; match on(spot[0] + d * a.sin(), spot[2] + d * a.cos(), h) { Some(q) => h = q, None => break } } d };
    let best = (0..72).map(|k| k as f64 * 5.).max_by(|a, b| (long(a * RAD) + 0.3 * long(a * RAD + PI)).total_cmp(&(long(b * RAD) + 0.3 * long(b * RAD + PI))))?; Some(([spot[0], spot[1] + 1., spot[2]], best))
}

struct Game {
    garage: Garage, media: Media, screen: Screen, city: City, world: Arc<World>, painter: CarPainter, smoke: Smoke, hud: Hud, cars: Vec<Name>, places: Vec<Place>,
    id: u32, body: usize, model: Model, large: bool, car: Vehicle, damage: Damage, place: usize, chase: Chase, shots: [Pose; 2], half: bool, rest: f64, camera: usize, look: [f64; 2], held: bool, effects: bool, fog: bool, rnd: Random, tape: Option<Tape>, brake: f64,
    view: Option<(V3, V3, f64)>, clean: bool, still_grain: [f64; 2], // a camera given from outside; no instruments
}

fn snap(c: &Vehicle, d: &Damage) -> Pose { Pose { part: 0., pos: c.pos, x: c.x, y: c.y, z: c.z, steer: c.steer, wheels: c.wheels.iter().enumerate().map(|(i, w)| [w.up, w.spin, c.flex(i)]).collect(), panels: d.places() } }

impl Game {
    fn load(game: &Path, id: u32, body: usize, place: usize) -> Res<Game> {
        let (garage, media, map) = std::thread::scope(|s| { let (g, m) = (s.spawn(|| data::garage(game)), s.spawn(|| Media::load(game))); let map = data::map(game); (g.join().unwrap(), m.join().unwrap(), map) }); let (garage, media, map) = (garage?, media?, Arc::new(map?));
        let jobs = Arc::new(Jobs::new(4)); let cars = data::names(&garage, &media.labels); let screen = Screen::new(&media.moods, &media.skies, &media.noise, &media.spots, &media.shades)?; let land = { let map = map.clone(); std::thread::spawn(move || map.collision(|_| true).map(World::new)) };
        let city = City::load(map, jobs.clone())?; let world = Arc::new(land.join().map_err(|_| "The ground of the city could not be read")??); let hud = Hud::new(&media, world.clone(), jobs)?; let smoke = Smoke::new(&media.smoke)?;
        let mut places: Vec<Place> = SPOTS.iter().map(|s| Place { name: s.0.into(), at: s.1, heading: s.2 }).collect(); places.extend(media.garages.iter().filter_map(|g| road(&world, g.1[0], g.1[1]).map(|(at, heading)| Place { name: title(&g.0), at, heading })));
        let c = garage.load(id, body)?; let car = Vehicle::new(&c.drive, &*world); let damage = Damage::new(&c.panels, &c.drive); let seed = win::now(); let seed = 1 + seed.ms as u64 + seed.second as u64 * 1000 + seed.minute as u64 * 60000;
        let mut g = Game { screen, city, world, painter: CarPainter::new(&media.blob)?, smoke, hud, cars, id, body, model: Model::load(&c, false)?, large: false, chase: Chase::new(&car), shots: [snap(&car, &damage), snap(&car, &damage)], car, damage, place: place.min(places.len() - 1), places, half: false, rest: 0., camera: 0, look: [0.; 2], held: false,
            effects: true, fog: true, rnd: Random(seed * 0x9E3779B97F4A7C15), tape: None, brake: 0., view: None, clean: false, still_grain: [0.5; 2], garage, media };
        g.city.set_car(&g.model.entries()); g.respawn()?; Ok(g)
    }
    /// Car and camera are calculated every 1/120 s while the screen refreshes at its own pace. What is drawn is a moment between the last two steps,
    /// the same one for both (up to 8 ms late). Otherwise at 144 Hz the car jumped by several cm and left a double image.
    fn restart(&mut self) { self.screen.cut(); self.painter.cut(); self.chase = Chase::new(&self.car); self.half = false; self.rest = 0.; self.shots = [snap(&self.car, &self.damage), snap(&self.car, &self.damage)]; }
    fn respawn(&mut self) -> Res<()> { let p = &self.places[self.place]; let (at, heading) = (p.at, p.heading); self.put(at, heading) }
    fn put(&mut self, at: V3, heading: f64) -> Res<()> { self.car.place(&*self.world, at, heading); self.damage.repair(); self.city.settle(self.car.pos, 300.)?; self.restart(); self.smoke.clear(); self.look = [0.; 2]; Ok(()) }
    fn flip(&mut self) { self.car.flip(&*self.world); self.damage.repair(); self.restart(); }
    fn dress(&mut self, c: &Car, paint: usize) -> Res<()> { self.model = Model::load(c, self.large)?; self.city.set_car(&self.model.entries()); self.model.paint = paint; Ok(()) }
    /// The larger textures of the city and the car, or those of the game. all: wait until they are there
    fn textures(&mut self, all: bool) -> Res<()> { let on = self.screen.look.large; if on != self.large { self.large = on; let c = self.garage.load(self.id, self.body)?; self.dress(&c, self.model.paint)?; } self.city.larger(on, all) }
    fn choose(&mut self, id: u32, body: usize) -> Res<()> {
        let c = self.garage.load(id, body)?; let paint = if id == self.id { self.model.paint } else { 0 }; self.dress(&c, paint)?; self.body = body; let (at, heading) = (self.car.pos, self.car.heading()); self.car = Vehicle::new(&c.drive, &*self.world); self.damage = Damage::new(&c.panels, &c.drive); self.id = id; self.car.place(&*self.world, at, heading); self.restart(); Ok(())
    }
    fn step(&mut self, input: Input) {
        let on = input.brake > 0. && dot(self.car.vel, self.car.z) > 0.5; self.brake = mix(self.brake, on as u32 as f64, STEP * 25.);
        self.car.step(&*self.world, input); self.damage.step(&self.car, &*self.world); self.half = !self.half; if self.half { self.chase.step(&self.car); self.shots.swap(0, 1); self.shots[1] = snap(&self.car, &self.damage); }
        if let Some(t) = &mut self.tape { if t.step(self.id, &self.car, input).is_err() { self.tape = None; } } // no room on the disk: stop recording, not the game
    }
    fn between(&self) -> Pose {
        let part = clamp((self.rest + if self.half { 0. } else { STEP }) / (2. * STEP), 0., 1.); let [a, b] = &self.shots; let axis = |p, q| norm(ease(p, q, part));
        Pose { part, pos: ease(a.pos, b.pos, part), x: axis(a.x, b.x), y: axis(a.y, b.y), z: axis(a.z, b.z), steer: mix(a.steer, b.steer, part), wheels: a.wheels.iter().zip(&b.wheels).map(|(p, q)| [0, 1, 2].map(|k| mix(p[k], q[k], part))).collect(),
            panels: a.panels.iter().zip(&b.panels).map(|(p, q)| p.between(q, part)).collect() }
    }
    /// Camera: eye, the point it looks at, vertical field of view in degrees
    fn watch(&mut self, s: &Pose, dt: f64) -> (V3, V3, f64) {
        if let Some(v) = self.view { return v; }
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
    fn draw(&mut self, dt: f64, shift: [f64; 2]) -> Res<()> {
        let s = self.between(); let (eye, at, fov) = self.watch(&s, dt); let dir = norm(sub(at, eye)); let (w, h) = (self.screen.w, self.screen.h); let cell = self.city.light_at(s.pos);
        self.textures(false)?; self.model.dent(&self.damage)?; self.city.stream(eye)?; self.hud.stream(s.pos, dt == 0.); self.hud.ready(&self.media, self.id, w, h)?; self.smoke.step(&self.car, dt); gpu().mark("start");
        let cam = self.screen.begin(eye, at, fov * RAD); let still = !self.screen.rich() && dot(self.car.vel, self.car.vel) < 0.1; let q = &mut self.screen.f; q.fog = self.fog as u32 as f32; q.set[1][0] = if still { 3. } else { self.brake as f32 * 3. }; /* in the game a standing car keeps its brake lights on */ q.set[1][2] = (self.car.gear < 0) as u8 as f32; self.city.fill(q); self.painter.fill(q, &self.model, &self.car, &s, &cam, cell); let (car, seen, rich) = (self.city.car(), self.camera != 2, self.screen.rich());
        if self.screen.rays() { let mut all = vec![]; self.city.stand(&mut all); self.painter.stand(&self.model, car, rich, &mut all); self.screen.world(&all)?; } let f = self.screen.send(); self.screen.clouds(f);
        self.screen.solid(|| { if seen { self.painter.draw(&self.model, f, car, false, rich); } self.city.draw(&cam, f, false, !rich); }); self.screen.light(f);
        self.screen.over(|| { if !rich { self.painter.draw_shadow(&*self.world, &self.car, &s, &cam, f, !self.screen.rays()); } if seen { self.painter.draw(&self.model, f, car, true, rich); } self.city.draw(&cam, f, true, false); self.smoke.draw(eye, f); });
        self.screen.still(f); self.screen.present(f, self.effects, shift, dt, len(sub(eye, s.pos))); if !self.clean { self.screen.flat(|| self.hud.draw(&self.media, w, h, s.pos, dir, s.z, self.car.shown().abs())); } Ok(())
    }
    fn name(&self) -> String { self.cars.iter().find(|c| c.id == self.id).map_or(String::new(), |c| c.full()) }
    fn about(&self) -> String {
        let (c, name) = (&self.car, self.name());
        format!("{name}\n{:.0} kg, {} gears, top speed {:.0} km/h ({:.0} mph)\nHandling data read from the game files.\n\n{}\n\n{}", c.mass, c.gears.len(), c.p(160) * 1.609, c.p(160), self.city.about(), gpu().about)
    }
}

/// DOWNTOWN -> Downtown
fn title(s: &str) -> String { s.split(' ').map(|w| w[..1].to_string() + &w[1..].to_lowercase()).collect::<Vec<_>>().join(" ") }

fn play(mut win: Window, game: &Path, from: Option<Vec<f64>>) -> Res<()> {
    gpu().window(win.surface()?); win.show(); win.title("Loading…"); win.events();
    let born = data::born(); let mut g = match &from { Some(n) => { let mut g = Game::load(game, n[0] as u32, n[1] as usize, n[4] as usize)?; g.go_on(n)?; g } None => Game::load(game, 62, 0, 0)? }; let one = |id, s: &str| Item::One(id, s.to_string()); let mut makes: Vec<Item> = vec![];
    for (i, c) in g.cars.iter().enumerate() { let item = Item::One(id::CAR + i as u32, c.model.clone()); match makes.last_mut() { Some(Item::More(m, l)) if *m == c.make => l.push(item), _ => makes.push(Item::More(c.make.clone(), vec![item])) } } makes.extend([Item::Line, one(id::PAINT, "Next paint\tP"), one(id::BODY, "Next body version\tB")]);
    let mut graphics: Vec<Item> = render::LOOKS.iter().enumerate().map(|(i, l)| one(id::LOOK + i as u32, l.1)).collect(); graphics.insert(1, one(id::CONSOLE, "    + Console: colours, grain and dark frame of the console version\tF8")); graphics.extend([one(id::RESET, "Put this look back as it came"), Item::Line]);
    graphics.extend([Item::More("Picture (F8: next)".into(), render::FILMS.iter().enumerate().map(|(i, s)| one(id::FILM + i as u32, s)).collect()), Item::More("Mood of the game (F7: next)".into(), MOODS.iter().enumerate().map(|(i, m)| one(id::MOOD + i as u32, m.1)).collect()), Item::Line]);
    graphics.extend(render::SWITCHES.iter().enumerate().map(|(i, s)| one(id::SWITCH + i as u32, s.1))); graphics.push(Item::Line); graphics.extend(render::EDGES.iter().enumerate().map(|(i, s)| one(id::EDGES + i as u32, s))); graphics.push(Item::Line);
    graphics.push(Item::More("Drawn size".into(), render::SCALES.iter().enumerate().map(|(i, s)| one(id::SCALE + i as u32, &format!("{:.0}%", s * 100.))).collect())); graphics.push(Item::More("Screen".into(), render::SYNCS.iter().enumerate().map(|(i, s)| one(id::SYNC + i as u32, s.0)).collect()));
    let mut looks = render::Looks::new(); if let Some(t) = data::style().and_then(|p| std::fs::read_to_string(p).ok()) { looks.read(&t); } g.screen.look = looks.style();
    win.menu(&[Item::More("&Car".into(), makes), Item::More("&Place".into(), g.places.iter().enumerate().map(|(i, s)| Item::One(id::PLACE + i as u32, s.name.clone())).collect()),
        Item::More("&View".into(), vec![one(id::KMH, "Speed in km/h"), one(id::MPH, "Speed in mph"), Item::Line, one(id::EFFECTS, "Game picture effects"), one(id::FOG, "Fog"), one(id::MAP, "Wider map\tTab"), one(id::CAMERA, "Next camera\tC"), Item::Line, one(id::FULL, "Full screen\tF11"), one(id::HIDE, "Hide the menu\t~ or H")]),
        Item::More("&Graphics".into(), graphics), Item::More("&Drive".into(), [one(id::FLIP, "Back on wheels\tR"), one(id::START, "Back to start\tT"), one(id::RECORD, "Record\tN")].into_iter().chain(data::twin().map(|_| one(id::TWIN, "The same place in the real game\tF12"))).chain([Item::Line, one(id::EXIT, "Exit")]).collect()), Item::More("&Help".into(), vec![one(id::KEYS, "Keys"), one(id::ABOUT, "About this car and place")])]);
    let mut keys: HashSet<u16> = HashSet::new(); let (mut last, mut titled, mut frames) = (Instant::now(), Instant::now(), 0); let mut ticks = true;
    let mut count = 0u64;
    loop {
        count += 1; gpu().fresh(g.screen.look.lag, true, count);
        for e in win.events() {
            let mut command = 0;
            match e {
                Event::Close => return Ok(()), Event::Lost => keys.clear(), Event::Up(k) => { keys.remove(&k); } Event::Grab(on) => g.held = on,
                Event::Move(x, y) => { g.look[0] -= x as f64 * 0.005; g.look[1] = clamp(g.look[1] + y as f64 * 0.004, -0.2, 1.2); }
                Event::Down(k) => { keys.insert(k); command = match k { key::C => id::CAMERA, key::R => id::FLIP, key::P => id::PAINT, key::B => id::BODY, key::T => id::START, key::TAB => id::MAP, key::N => id::RECORD, key::F12 => id::TWIN, key::TILDE | key::H => id::HIDE, key::F11 => id::FULL, key::F7 => id::MOOD + ((g.screen.look.mood + 1) % MOODS.len()) as u32, key::F8 if looks.now == 0 => id::CONSOLE, key::F8 => id::FILM + ((g.screen.look.film + 1) % render::FILMS.len()) as u32, key::F9 => id::SWITCH, key::F2 => id::LOOK + 1 - looks.now as u32, key::F3 => id::SWITCH + 13, key::F4 => id::SWITCH + 12, key::F5 => id::SWITCH + 11, key::F6 => id::SWITCH + 10, key::ESC if win.full() => id::FULL, _ => 0 }; }
                Event::Menu(m) => command = m,
            }
            match command {
                0 => continue, id::CAMERA => g.camera = (g.camera + 1) % 3, id::FLIP => g.flip(), id::START => g.respawn()?, id::MAP => g.hud.wide = !g.hud.wide, id::KMH => g.hud.mph = false, id::MPH => g.hud.mph = true, id::EFFECTS => g.effects = !g.effects, id::FOG => g.fog = !g.fog,
                id::HIDE => win.toggle_menu(), id::FULL => win.toggle_full(), id::EXIT => return Ok(()), id::TWIN => if let Some(p) = data::twin() { if let Err(e) = std::process::Command::new("python").arg(p).args(["teleport", &g.state()]).spawn() { win.say("The real game", &format!("Python did not start: {e}")); } }, id::KEYS => win.say("Keys", KEYS), id::ABOUT => win.say("About", &g.about()),
                id::RECORD => g.tape = if g.tape.is_some() { None } else { Tape::new().map_err(|e| win.say("Recording", &format!("Cannot save the recording: {e}"))).ok() },
                id::BODY => if g.model.bodies > 1 { g.choose(g.id, (g.body + 1) % g.model.bodies)?; }, id::PAINT => g.model.paint = (g.model.paint + 1) % g.model.paints.len(), m if m == id::RESET || m == id::CONSOLE || (id::LOOK..id::LOOK + 2).contains(&m) || (id::SWITCH..id::MOOD + 40).contains(&m) => {
                    let mut s = looks.style(); if m == id::CONSOLE { let on = looks.now == 0 && s.console(); looks.now = 0; s = looks.style().with_console(!on); } else if m == id::RESET { s = render::Style { lag: s.lag, sync: s.sync, ..render::LOOKS[looks.now].2() }; } else if m < id::SWITCH { looks.now = (m - id::LOOK) as usize; s = looks.style(); } else if m < id::EDGES { let b = (render::SWITCHES[(m - id::SWITCH) as usize].2)(&mut s); *b = !*b; } else if m < id::SCALE { s.edges = (m - id::EDGES) as usize; } else if m < id::SYNC { s.scale = render::SCALES[(m - id::SCALE) as usize]; } else if m < id::FILM { s.sync = (m - id::SYNC) as usize; } else if m < id::MOOD { s.film = (m - id::FILM) as usize; if looks.now == 0 { s.frame = true; } } else { s.mood = (m - id::MOOD) as usize; } looks.change(s); g.screen.look = s; if let Some(p) = data::style() { let _ = std::fs::write(p, looks.text()); }
                } m if m >= id::CAR => { let car = g.cars[(m - id::CAR) as usize].id; if let Err(e) = g.choose(car, 0) { win.say("This car cannot be used", &e); } } m => { g.place = (m - id::PLACE) as usize; g.respawn()?; }
            }
            ticks = true;
        }
        if ticks {
            ticks = false; for i in 0..2 { win.tick(id::LOOK + i as u32, i == looks.now); } win.tick(id::CONSOLE, looks.now == 0 && looks.style().console()); for (i, on) in [(id::KMH, !g.hud.mph), (id::MPH, g.hud.mph), (id::EFFECTS, g.effects), (id::FOG, g.fog), (id::MAP, g.hud.wide), (id::RECORD, g.tape.is_some())] { win.tick(i, on); }
            let mut s = g.screen.look; for (i, q) in render::SWITCHES.iter().enumerate() { win.tick(id::SWITCH + i as u32, *(q.2)(&mut s)); } for i in 0..3 { win.tick(id::EDGES + i as u32, s.edges == i); win.tick(id::SYNC + i as u32, s.sync == i); win.tick(id::FILM + i as u32, s.film == i); } for i in 0..MOODS.len() { win.tick(id::MOOD + i as u32, s.mood == i); } for (i, k) in render::SCALES.iter().enumerate() { win.tick(id::SCALE + i as u32, (s.scale - k).abs() < 0.005); }
            for (i, c) in g.cars.iter().enumerate() { win.tick(id::CAR + i as u32, c.id == g.id); } for i in 0..g.places.len() { win.tick(id::PLACE + i as u32, i == g.place); }
        }
        let dt = last.elapsed().as_secs_f64().min(0.1); last = Instant::now(); let on = |a, b| (keys.contains(&a) || keys.contains(&b)) as i32 as f64;
        let input = Input { gas: on(key::W, key::UP), brake: on(key::S, key::DOWN), steer: on(key::A, key::LEFT) - on(key::D, key::RIGHT), hand: keys.contains(&key::SPACE) };
        g.rest += dt; while g.rest >= STEP { g.step(input); g.rest -= STEP; }
        let (w, h) = win.size(); if w < 16 || h < 16 { std::thread::sleep(std::time::Duration::from_millis(30)); continue; } // minimised
        g.screen.resize(w, h)?; let shift = [g.rnd.next(), g.rnd.next()]; gpu().sync(render::SYNCS[g.screen.look.sync].1, g.screen.look.twice); g.draw(dt, shift)?; gpu().fresh(g.screen.look.lag, false, count); gpu().end(Some((g.screen.out(), g.screen.between())))?; frames += 1;
        let since = titled.elapsed().as_secs_f64();
        if since > 0.5 {
            if data::born().is_some_and(|t| Some(t) != born) && g.tape.is_none() { std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?).args(["--resume", &g.state()]).spawn().map_err(|e| e.to_string())?; return Ok(()); }
            let name = g.name(); let tape = g.tape.as_ref().map_or(String::new(), |t| format!("  |  ● Recording {}:{:02}", t.n / 14400, t.n / 240 % 60));
            win.title(&(format!("DSF: driving in San Francisco  |  {name}  |  {:.0} fps{}{tape}", frames as f64 / since, if g.screen.look.twice { format!(" ({:.0} shown)", 2. * frames as f64 / since) } else { String::new() }) + &g.screen.redrawn().map_or(String::new(), |t| format!("  |  {t}")) + &if std::env::var_os("DSF_TIMES").is_some() { gpu().times().iter().map(|t| format!("; {} {:.1}", t.0, t.1)).collect() } else { String::new() })); titled = Instant::now(); frames = 0;
        }
    }
}

/// A picture without showing the window: for the tests
fn shot(game: &Path, a: &[String]) -> Res<()> {
    let get = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)); let num = |n: &str, d: f64| get(n).map_or(Ok(d), |s| s.parse().map_err(|_| format!("{n}: {s} is not a number"))); let has = |n: &str| a.iter().any(|x| x == n);
    let file = get("--shot").ok_or("--shot needs a file name")?; let size = get("--size").map_or("1280x720", |s| s.as_str()); let (w, h) = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("--size: for example 1280x720")?;
    let _win = Window::new("dsf")?; let t = Instant::now(); let mut g = Game::load(game, num("--car", 62.)? as u32, num("--body", 0.)? as usize, num("--place", 0.)? as usize)?; let loaded = t.elapsed();
    if let Some(p) = get("--at") { let p: Vec<f64> = p.split(',').filter_map(|x| x.parse().ok()).collect(); let [x, z, h] = p[..] else { return Err("--at: x,z,heading".into()) }; g.put([x, 1e4, z], h)?; } g.model.paint = (num("--paint", 0.)? as usize).min(g.model.paints.len() - 1);
    if let Some(s) = get("--style") { g.screen.look.read(s); } g.screen.resize(w, h)?; g.camera = num("--camera", 0.)? as usize % 3; g.effects = !has("--plain"); g.hud.mph = has("--mph"); g.hud.wide = has("--wide");
    let input = Input { gas: num("--gas", 0.)?, brake: num("--brake", 0.)?, steer: num("--steer", 0.)?, hand: has("--hand") };
    for _ in 0..num("--steps", 480.)? as usize { g.step(input); }
    for b in get("--hit").map_or("", |s| s.as_str()).split(';').filter(|b| !b.is_empty()) { let b: Vec<f64> = b.split(',').filter_map(|x| x.parse().ok()).collect(); let [x, y, z, a, b, c, v] = b[..] else { return Err("--hit: x,y,z,nx,ny,nz,speed;...".into()) }; g.damage.blow([x, y, z], norm([a, b, c]), v, Some(&g.car)); } for _ in 0..num("--then", 0.)? as usize { g.step(input); }
    if has("--hurt") { for (q, p) in g.damage.panels().iter().zip(&g.damage.parts).filter(|p| p.1.low + p.1.high > 0.) { println!("rola {:3} stan {} szyba {} uszkodzenie {:.2} {:.2}", q.role, p.state, p.crack, p.low, p.high); } println!("razem {:.3}", g.damage.total); }
    if let Some((y, p)) = get("--look").and_then(|s| s.split_once(',')) { g.look = [y, p].map(|x| x.parse().unwrap_or(0.)); g.held = true; } // in radians, pitch below 0: up
    g.rest = 0.; g.textures(true)?; g.city.settle(g.car.pos, 1e9)?; g.screen.settle(); for _ in 0..40 { g.draw(0., [0.5; 2])?; gpu().end(None)?; } g.draw(0., [0.5; 2])?; let mut img = g.screen.picture(false)?; let (frames, every) = (num("--frames", 0.)?, num("--every", 4.)? as usize); let input = if has("--slide") { Input { gas: 0., brake: 0., steer: 1., hand: true } } else if has("--stop") { Input { gas: 0., brake: 1., steer: 0., hand: false } } else { input };
    if frames > 0. { let t = Instant::now(); let mut parts: Vec<(&str, f64)> = vec![]; let (mut worst, mut slow) = (0f64, vec![]); for i in 0..frames as usize { let one = Instant::now(); for _ in 0..every { g.step(input); } g.draw(every as f64 / 240., [0.5; 2])?; if let (Some(f), true) = (get("--between"), i + 1 == frames as usize) { let p = g.screen.picture(true)?; std::fs::write(f, png::write(&p)).map_err(|e| format!("{f}: {e}"))?; } gpu().end(None)?; let ms = one.elapsed().as_secs_f64() * 1e3; worst = worst.max(ms); if ms > 9. { slow.push(format!("{i}: {ms:.1}")); } for (n, v) in gpu().times() { match parts.iter_mut().find(|p| p.0 == n) { Some(p) => p.1 += v / frames, None => parts.push((n, v / frames)) } } } println!("{:.2} ms na klatkę, najdłuższa {worst:.1} (ponad 9 ms: {slow:?}); karta {:.2}: {}", t.elapsed().as_secs_f64() * 1000. / frames, parts.iter().map(|p| p.1).sum::<f64>(), parts.iter().map(|t| format!("{} {:.2}", t.0, t.1)).collect::<Vec<_>>().join(", ")); g.draw(1. / 60., [0.5; 2])?; img = g.screen.picture(false)?; }
    if let Some(t) = g.screen.redrawn() { println!("{t}"); }
    println!("wczytanie {:.2} s; {}; błędy Vulkana: {}; pamięć karty {:?} MB; auto {:?}, {:.1} km/h", loaded.as_secs_f64(), gpu().about, gpu::mistakes(), gpu().memory(), g.car.pos.map(|x| (x * 1e3).round() / 1e3), g.car.speed() * 3.6);
    std::fs::write(file, png::write(&img)).map_err(|e| format!("{file}: {e}"))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let pack = a.iter().position(|x| x == "--pack").map(|i| a.get(i + 1)); let remote = a.iter().any(|x| x == "--remote"); let quiet = remote || pack.is_some() || a.iter().any(|x| x == "--shot");
    let done = if let Some(to) = pack { to.ok_or("--pack needs a file name".to_string()).and_then(|to| { let all = data::everything(&data::need_game()?)?; println!("{} plików, {} bajtów", all.len(), bundle::pack(Path::new(to), &all)?); Ok(()) }) } else if remote { data::need_game().and_then(|d| remote::run(&d)) } else if quiet { data::need_game().and_then(|d| shot(&d, &a)) } else { start(a.iter().position(|x| x == "--resume").and_then(|i| a.get(i + 1)).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect::<Vec<f64>>()).filter(|n| n.len() == 21)) };
    if let Err(e) = done { if quiet { eprintln!("Error: {e}"); } else { win::complain(&e); } std::process::exit(1); }
}
fn start(from: Option<Vec<f64>>) -> Res<()> {
    let game = match data::find_game() { Some(d) => d, None => {
        let Some(d) = win::folder("Choose the folder of your copy of Driver: San Francisco (the one with Driver.exe)") else { return Ok(()) };
        if let Some(f) = data::missing(&d) { return Err(format!("This is not the folder of the game: {} is not there.", d.join(f).display())); } data::remember(&d); d
    } };
    play(Window::new("DSF: driving in San Francisco")?, &game, from)
}
