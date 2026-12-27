//! Driving in the city, straight from the files of the user's own copy of the game. From the former web version. Stopping the camera at walls is mine, not the game's.
//!   ReDSF.exe                       the window. When a newer ReDSF.exe is built it starts that one by itself (--resume), in the same place
//!   ReDSF.exe --shot picture.png [--size 1280x720] [--car 62] [--paint 0] [--body 0] [--place 0 | --at x,z,heading] [--camera 0 [--look yaw,pitch]] [--steps 480] [--hit x,y,z,nx,ny,nz,speed;... [--then 240] [--hurt]] [--gas 1] [--brake 1] [--steer 1] [--plain] [--mph] [--wide] [--menu graphics] [--song 2] [--traffic 36 [--people 36 [--portrait 0 | driver | side | hands | grip | palm]]] [--frames 300 [--slide | --stop]] [--style "look=original quality=low blur=1"]
//!   ReDSF.exe --remote              no window, orders on the standard input (remote.rs)
//!   ReDSF.exe --icons               small pictures of all cars for the menu (icons.rs); the menu starts it on its own
//!   ReDSF.exe --pack file.exe       one program with the game's files and the larger textures inside (bundle.rs)
#![windows_subsystem = "windows"]
use dsf::{people::{self, Crowd, Figure}, litter::{Litter, Marks}, roads::{self, Roads}, traffic::{self, Traffic, Thing}, bundle, camera::Chase, carmodel::{CarPainter, Model, Pose}, cars::{Car, Garage, Seat}, city::City, collision::*, damage::Damage, take::Hit, data::{self, Name}, gpu::{self, gpu, Image, R8}, hud::Hud, jobs::Jobs, math::*, media::Media, pack::Res, png, render::{self, Looks, Screen}, rain::Rain, water::{Sea, Waves}, sound::{self, Ears, Motion, Sound}, sky, smoke::{Random, Smoke}, vehicle::*, win::{self, key, Event, Window}};
use std::{collections::HashSet, f64::consts::PI, fs::File, io::{BufWriter, Write}, path::Path, sync::Arc, time::Instant};

mod icons; mod menu; mod remote; mod studio;
use studio::Do; use menu::{Act, Menu, Page, Splash};

const SPOTS: [(&str, V3, f64); 10] = [ // x, height to look from, z; heading. The height itself comes from the collision data
    ("Ambulance mission start", [-432.7, 45., 2009.1], 120.), ("Downtown street", [-320.2, 45., 1947.9], 120.), ("Freeway ramp", [-972., 58., 1324.], 18.), ("Long downhill", [-672., 94., 2788.], 102.), ("In the bay (the car floats)", [-2560., 3., -1150.], 100.),
    ("Golden Gate Bridge", [-3045., 200., -978.7], 172.5), ("Hills", [-4264.6, 200., 1248.4], 87.5), ("Motorway", [-1706.5, 200., -4090.5], 107.5), ("Postcard view", [-384.7, 200., -94.1], 0.), ("Garage from the past", [-3583.9, 200., -5075.6], 0.),
];
const RAD: f64 = PI / 180.;
const KEYS: &str = "Esc or ~\tthis menu\nW, S\tgas, brake and reverse\nA, D\tsteer (or the arrow keys)\nSpace\thandbrake\nC\tcamera: chase, bonnet, bumper\nV\tfree camera\nR\tback on wheels and repaired\nT\tback to start\nP\tnext paint\nB\tnext body (some cars)\nTab\twider map\nH\tinstruments on or off\nN\trecord the drive\nG\tkeep the last minute for a film\nJ\tfilm editor\nM\tmusic on or off\n, and .\tsong before, next song\nF2\tnext style: Original, Console, Modern\nF3\tDLSS 5\nF4\tframe generation\nF5\ttextures 4x larger\nF6\tvolumetric clouds\nF7\tnext mood of the game\nF8\tnext colours (Modern)\nF9\tnew light from rays\nL\tnext time of day (Modern)\nK\train, storm, dry again (Modern)\nF11\tfull screen\nF12\tthe real game at the same place";
const FLY: &str = "Free camera    W A S D: move    E, Q: up, down    mouse or arrows: look    wheel: speed    Shift: fast    F: time    H: hide this    V: back to the car";

/// A camera that flies on its own. yaw: 0 looks along z; speed in m/s; go: does the time of the car run
struct Fly { eye: V3, yaw: f64, pitch: f64, fov: f64, speed: f64, go: bool }
impl Fly {
    fn dir(&self) -> V3 { let c = self.pitch.cos(); [self.yaw.sin() * c, self.pitch.sin(), self.yaw.cos() * c] }
    fn turn(&mut self, x: f64, y: f64) { self.yaw -= x; self.pitch = clamp(self.pitch - y, -1.5, 1.5); }
    /// ahead, right and up: from -1 to 1
    fn go(&mut self, ahead: f64, right: f64, up: f64, k: f64) { let k = k * self.speed; let mut e = add(self.eye, self.dir(), ahead * k); e = add(e, [-self.yaw.cos(), 0., self.yaw.sin()], right * k); e[1] += up * k; self.eye = [clamp(e[0], -9000., 9000.), clamp(e[1], -20., 3000.), clamp(e[2], -9000., 9000.)]; }
}

/// A drive written down every 1/24 s, much like by the logger inside the game (read by physics/compare_drive.py)
struct Tape { out: BufWriter<File>, n: u32 }
impl Tape {
    fn new() -> std::io::Result<Tape> {
        let (t, dir) = (win::now(), data::logs()); std::fs::create_dir_all(&dir)?;
        let name = format!("drive-{}{:02}{:02}-{:02}{:02}{:02}.jsonl", t.year, t.month, t.day, t.hour, t.minute, t.second); Ok(Tape { out: BufWriter::new(File::options().create(true).append(true).open(dir.join(name))?), n: 0 })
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
    garage: Garage, media: Media, screen: Screen, city: City, world: Arc<World>, painter: CarPainter, smoke: Smoke, marks: Marks, /* what the marks were left in */ snowy: bool, litter: Litter, rain: Option<Rain>, waves: Option<Waves>, sea: Arc<Sea>, wet: Image, sound: Option<Sound>, loud: [f64; 4], roads: Option<Roads>, traffic: Traffic, kinds: Vec<(u32, Model, [f64; 2], Option<Seat>)>, seat: Option<Seat>, tanner: Option<usize>, sitting: Vec<u64>, slots: Vec<u64>, folk: Vec<(Figure, Model)>, walkers: Option<Crowd>, sight: (V3, V3), ear: V3, was: V3, hud: Hud, cars: Vec<Name>, places: Vec<Place>,
    id: u32, body: usize, model: Model, large: bool, car: Vehicle, damage: Damage, place: usize, chase: Chase, shots: [Pose; 2], half: bool, rest: f64, camera: usize, look: [f64; 2], held: bool, /* films: how the car stands instead of the last two steps, what is shown, the last minute, a label (left?) */ pose: Option<Pose>, stage: studio::Stage, past: studio::Past, words: Option<(String, bool)>, studio: Option<studio::Studio>, toast: (String, f64), effects: bool, fog: bool, rnd: Random, tape: Option<Tape>, brake: f64,
    view: Option<(V3, V3, f64)>, tune: (u32, bool, f64), clean: bool, still_grain: [f64; 2], // a camera given from outside; no instruments
    discord: dsf::discord::Discord, looks: Looks, menu: Menu, fly: Option<Fly>, around: Option<f64>, frozen: bool, slow: f64, fps: String, // around: the camera goes round the car, at this angle; frozen: the car stands still in time; slow: below 1 in slow motion of a film
}

fn snap(c: &Vehicle, d: &Damage) -> Pose { Pose { part: 0., pos: c.pos, x: c.x, y: c.y, z: c.z, steer: c.steer, wheels: c.wheels.iter().enumerate().map(|(i, w)| [w.up, w.spin, c.flex(i)]).collect(), panels: d.places() } }

/// Where the driver of a car sits and the rim of its steering wheel
impl Game {
    fn load(game: &Path, id: u32, body: usize, place: usize) -> Res<Game> { Game::load_telling(game, id, body, place, &|_, _| ()) }
    /// tell: hears what is being read and how much is done, 0-1
    fn load_telling(game: &Path, id: u32, body: usize, place: usize, tell: &dyn Fn(&str, f64)) -> Res<Game> {
        tell("Reading the cars, the sky and the map", 0.03);
        let (garage, media, map) = std::thread::scope(|s| { let (g, m) = (s.spawn(|| data::garage(game)), s.spawn(|| Media::load(game))); let map = data::map(game); (g.join().unwrap(), m.join().unwrap(), map) }); let (garage, media, map) = (garage?, media?, Arc::new(map?));
        let jobs = Arc::new(Jobs::new(4)); let cars = data::names(&garage, &media.labels); let screen = Screen::new(&media.moods, &media.skies, &media.noise, &media.spots, &media.shades)?; let land = { let map = map.clone(); std::thread::spawn(move || map.collision(|_| true).map(World::new)) }; let sea = { let map = map.clone(); std::thread::spawn(move || map.sea()) };
        let city = City::load(map, jobs.clone(), &mut |part| tell("Building the city", 0.3 + 0.55 * part))?; tell("Reading the ground", 0.88); let mut world = land.join().map_err(|_| "The ground of the city could not be read")??; let sea = Arc::new(Sea { at: sea.join().map_err(|_| "The sea could not be read")?? }); world.sea = Some(sea.clone()); let world = Arc::new(world);
        let n = dsf::map::WET_N as u32; let wet = Image::still(n, n, 1, 1, R8)?; wet.send(&sea.at.iter().map(|w| *w as u8 * 255).collect::<Vec<_>>(), &[0], [0, 0, n, n, 1]); let hud = Hud::new(&media, world.clone(), jobs)?; let smoke = Smoke::new(&media.smoke)?;
        let mut places: Vec<Place> = SPOTS.iter().map(|s| Place { name: s.0.into(), at: s.1, heading: s.2 }).collect(); places.extend(media.garages.iter().filter_map(|g| road(&world, g.1[0], g.1[1]).map(|(at, heading)| Place { name: title(&g.0), at, heading })));
        let c = garage.load(id, body)?; let car = Vehicle::new(&c.drive, &*world); let damage = Damage::new(&c.panels, &c.drive); let seed = win::now(); let seed = 1 + seed.ms as u64 + seed.second as u64 * 1000 + seed.minute as u64 * 60000;
        tell("Getting the car ready", 0.94); let mut g = Game { screen, city, world, painter: CarPainter::new(&media.blob)?, smoke, marks: Marks::new()?, snowy: false, litter: Litter::new(220)?, rain: Rain::new()?, waves: if gpu().ray { Some(Waves::new()?) } else { None }, sea, wet, sound: None, loud: data::loudness(), roads: None, traffic: Traffic::new(vec![], vec![], 0), kinds: vec![], seat: c.seat(), tanner: None, sitting: vec![], slots: vec![], folk: vec![], walkers: None, sight: ([0.; 3], [0., 0., 1.]), ear: [0.; 3], was: [0.; 3], hud, cars, id, body, model: Model::load(&c, false)?, large: false, chase: Chase::new(&car), shots: [snap(&car, &damage), snap(&car, &damage)], car, damage, place: place.min(places.len() - 1), places, half: false, rest: 0., camera: 0, look: [0.; 2], held: false, pose: None, stage: Default::default(), past: Default::default(), words: None, studio: None, toast: (String::new(), 0.),
            discord: dsf::discord::Discord::new(), looks: Looks::new(), menu: Menu::new(&media, dsf::media::sleeve(game))?, fly: None, around: None, frozen: false, slow: 1., fps: String::new(), effects: true, fog: true, rnd: Random(seed * 0x9E3779B97F4A7C15), tape: None, brake: 0., view: None, tune: (0, false, 0.), clean: false, still_grain: [0.5; 2], garage, media };
        g.city.set_car(&g.model.entries()); g.respawn()?; gpu().keep(); Ok(g)
    }
    /// Reads the roads and the cars of the traffic. Without them the streets stay empty
    fn people(&mut self, game: &Path, tell: &dyn Fn(&str, f64)) -> Res<()> {
        tell("Letting the traffic out", 0.96); let roads = Roads::read(game)?; let (mut sizes, mut paints) = (vec![], vec![]); for id in traffic::MODELS { let c = self.garage.load(id, 0)?; let m = Model::load(&c, false)?; sizes.push(traffic::size(&c.drive)); paints.push(m.paints.len()); self.kinds.push((id, m, [c.drive.params[40], c.drive.params[42]], c.seat())); gpu().flush()?; }
        match people::figures(game, 40) { Ok(l) => { for f in l { let m = Model::person(&f)?; self.folk.push((f, m)); } gpu().flush()?; self.walkers = Some(Crowd::new(&roads, self.folk.iter().map(|f| f.0.leg).collect(), self.most()[1])); } Err(e) => dsf::log!("{e}") }
        match people::tanner(game).and_then(|f| Ok((Model::person(&f)?, f))) { Ok((m, f)) => { self.tanner = Some(self.folk.len()); self.folk.push((f, m)); gpu().flush()?; } Err(e) => dsf::log!("{e}") } self.roads = Some(roads); self.traffic = Traffic::new(sizes, paints, self.most()[0]); self.crowd(); Ok(())
    }
    /// How many cars and people, from the menu
    fn most(&self) -> [usize; 2] { [(self.loud[2] * 60.).round() as usize, (self.loud[3] * 60.).round() as usize] }
    fn me(&self) -> Thing { let c = &self.car; Thing { at: add(c.pos, c.z, (c.lo[2] + c.hi[2]) / 2.), long: (c.hi[2] - c.lo[2]) / 2., wide: (c.hi[0] - c.lo[0]) / 2., z: c.z, vel: c.vel } }
    /// Fills the streets anew, after a jump to another place
    fn crowd(&mut self) { let me = self.me(); if let Some(r) = &self.roads { self.traffic.fill(r, &*self.world, me); if let Some(w) = &mut self.walkers { w.fill(r, &*self.world, me); } } }
    /// Everything that lives in the city, once a frame
    fn live(&mut self, dt: f64) {
        self.traffic.most = self.most()[0]; let me = self.me(); let Some(r) = &self.roads else { return }; if self.traffic.most < self.traffic.cars.len() { self.traffic.cars.truncate(self.traffic.most); } let (eye, dir) = self.sight; let seen = |p: V3| { let d = sub(p, eye); dot(d, dir) > len(d) * 0.55 }; let on_foot = self.walkers.as_ref().map_or(vec![], |w| w.things()); self.traffic.step(r, &*self.world, me, &on_foot, &seen, dt);
        let most = self.most()[1]; if let Some(w) = &mut self.walkers { w.most = most; let cars: Vec<Thing> = self.traffic.cars.iter().map(|c| Thing { at: c.pos, long: (c.size.hi[2] - c.size.lo[2]) / 2., wide: (c.size.hi[0] - c.size.lo[0]) / 2., z: c.z, vel: c.vel() }).collect(); w.step(r, &*self.world, me, &cars, &seen, dt); }
    }
    /// Blows between the player's car and the others
    fn touch(&mut self) {
        let c = &mut self.car; let reach = c.hi[2] - c.lo[2] + 4.; for o in &mut self.traffic.cars { if (o.pos[0] - c.pos[0]).abs() > reach || (o.pos[2] - c.pos[2]).abs() > reach { continue; } if let Some((at, j, fast)) = c.bump(&o.hull(), o.pos[1] + 0.2, o.pos[1] + o.size.hi[1] - o.size.lo[1], o.vel(), o.size.mass) { if fast > 0.05 { o.push(at, j); } if fast > 0.8 { self.past.hits.push(Hit { at, how: len(j), car: true }); if let Some(s) = &self.sound { s.hit(at, len(j), true); } } } }
    }
    /// Car and camera are calculated every 1/120 s while the screen refreshes at its own pace. What is drawn is a moment between the last two steps,
    /// the same one for both (up to 8 ms late). Otherwise at 144 Hz the car jumped by several cm and left a double image.
    fn restart(&mut self) { self.screen.cut(); self.painter.cut(); self.chase = Chase::new(&self.car); self.half = false; self.rest = 0.; self.shots = [snap(&self.car, &self.damage), snap(&self.car, &self.damage)]; }
    fn respawn(&mut self) -> Res<()> { let p = &self.places[self.place]; let (at, heading) = (p.at, p.heading); self.put(at, heading) }
    fn put(&mut self, at: V3, heading: f64) -> Res<()> { self.car.place(&*self.world, at, heading); self.damage.repair(); self.city.settle(self.car.pos, 300.)?; self.restart(); self.smoke.clear(); self.marks.clear(); self.litter.clear(); self.model.dust = 0.12; self.look = [0.; 2]; self.crowd(); self.past.forget(); Ok(()) }
    fn flip(&mut self) { self.car.flip(&*self.world); self.damage.repair(); self.restart(); }
    fn dress(&mut self, c: &Car, paint: usize) -> Res<()> { self.model = Model::load(c, self.large)?; self.city.set_car(&self.model.entries()); self.model.paint = paint; Ok(()) }
    /// The larger textures of the city and the car, or those of the game. all: wait until they are there
    fn textures(&mut self, all: bool) -> Res<()> { let on = self.screen.look.large; if on != self.large { self.large = on; let c = self.garage.load(self.id, self.body)?; self.dress(&c, self.model.paint)?; } self.city.larger(on, all) }
    fn choose(&mut self, id: u32, body: usize) -> Res<()> {
        let c = self.garage.load(id, body)?; let paint = if id == self.id { self.model.paint } else { 0 }; self.dress(&c, paint)?; self.body = body; let (at, heading) = (self.car.pos, self.car.heading()); self.car = Vehicle::new(&c.drive, &*self.world); self.damage = Damage::new(&c.panels, &c.drive); self.seat = c.seat(); self.id = id; self.car.place(&*self.world, at, heading); self.restart(); self.past.forget(); Ok(())
    }
    fn step(&mut self, input: Input) {
        let on = input.brake > 0. && dot(self.car.vel, self.car.z) > 0.5; self.brake = mix(self.brake, on as u32 as f64, STEP * 25.);
        let rough = match (self.screen.look.rich, self.screen.look.rain, self.screen.look.storm) { (true, _, true) => 2.3, (true, true, _) => 1.35, _ => 1. }; self.car.rough += (rough - self.car.rough) * STEP * 0.4;
        self.car.step(&*self.world, input); self.bang(); self.touch(); self.damage.step(&self.car, &*self.world); self.half = !self.half; if self.half { self.chase.step(&self.car); self.shots.swap(0, 1); self.shots[1] = snap(&self.car, &self.damage); }
        if let Some(t) = &mut self.tape { if t.step(self.id, &self.car, input).is_err() { self.tape = None; } } // no room on the disk: stop recording, not the game
    }
    /// Hits of the last step, for the sound. The push: the mass that a corner of the car puts against the wall, about half of it, times the speed
    fn bang(&mut self) { for b in self.car.blows.iter().filter(|b| b.2 > 0.8) { let h = Hit { at: self.car.world(add(b.0, self.car.com, -1.)), how: b.2 * self.car.mass * 0.5, car: false }; if self.past.hits.len() < 64 { self.past.hits.push(h); } if let Some(s) = &self.sound { s.hit(h.at, h.how, false); } } }
    /// Tells the sound where everything is now
    fn listen(&mut self, (eye, at, _): (V3, V3, f64), dt: f64) {
        let Some(mut s) = self.sound.take() else { return }; s.know(&self.garage, self.id); let still = self.frozen || self.menu.open; let go = if dt > 0. { mulk(sub(eye, self.ear), 1. / dt) } else { [0.; 3] }; self.ear = eye; let out = self.fly.is_some() || self.around.is_some() || self.view.is_some();
        let ears = Ears { at: eye, ahead: norm(sub(at, eye)), vel: if len(go) > 120. { [0.; 3] } else { go }, inside: if out { 0 } else { self.camera } };
        let mut all = vec![(1, Motion::of(self.id, &self.car, &self.damage))]; let mut near: Vec<&traffic::Other> = self.traffic.cars.iter().filter(|c| len(sub(c.pos, eye)) < 70.).collect(); near.sort_by(|a, b| len(sub(a.pos, eye)).total_cmp(&len(sub(b.pos, eye)))); for c in near.into_iter().take(6) { let (id, _, [idle, top], _) = &self.kinds[c.model]; s.know(&self.garage, *id); if c.horn { s.horn(c.id); }
                let gear = (c.speed / 8.).floor(); let part = clamp((c.speed - gear * 8.) / 8. * 0.45 + if gear > 0. { 0.2 } else { 0. }, 0., 0.7); all.push((c.id, Motion { model: *id, at: c.pos, vel: c.vel(), ahead: c.z, nose: c.size.hi[2] * 0.7, tail: c.size.lo[2] * 0.95, rpm: (idle + (top - idle) * part) as f32, idle: *idle as f32, top: *top as f32, gas: c.gas as f32, speed: c.speed as f32, fastest: 60., gear: gear as i32 + 1, slip: if c.loose() && c.speed > 1. { [[2. * c.speed as f32, 0., 0.]; 2] } else { [[0.; 3]; 2] }, press: [0.; 2], ground: [5; 2], damage: 0., rub: 0. })); } s.now(ears, all, still);
        let look = self.screen.look; s.rain(if !look.wet() || still { 0. } else if look.storm { 1. } else { 0.55 }); if let Some(far) = self.screen.storm.heard.take() { s.thunder(far); } self.sound = Some(s);
    }
    fn between(&self) -> Pose {
        if let Some(p) = &self.pose { return p.clone(); }
        let part = clamp((self.rest + if self.half { 0. } else { STEP }) / (2. * STEP), 0., 1.); let [a, b] = &self.shots; let axis = |p, q| norm(ease(p, q, part));
        Pose { part, pos: ease(a.pos, b.pos, part), x: axis(a.x, b.x), y: axis(a.y, b.y), z: axis(a.z, b.z), steer: mix(a.steer, b.steer, part), wheels: a.wheels.iter().zip(&b.wheels).map(|(p, q)| [0, 1, 2].map(|k| mix(p[k], q[k], part))).collect(),
            panels: a.panels.iter().zip(&b.panels).map(|(p, q)| p.between(q, part)).collect() }
    }
    /// Camera: eye, the point it looks at, vertical field of view in degrees
    fn watch(&mut self, s: &Pose, dt: f64) -> (V3, V3, f64) {
        if let Some(v) = self.view { return v; } if let Some(f) = &self.fly { return (f.eye, add(f.eye, f.dir(), 1.), f.fov); }
        if let Some(a) = self.around { // the car stands right of the middle, because the menu is on the left
            let (lo, hi) = (self.car.lo, self.car.hi); let long = (hi[2] - lo[2]).max(3.5); let base = add(s.pos, [0., 1., 0.], 0.25 * (hi[1] - lo[1])); let out = [a.sin(), 0.22, a.cos()]; let eye = self.clear(base, out, long * 1.45 + 0.6); let dir = norm(sub(base, eye)); return (eye, add(base, norm([dir[2], 0., -dir[0]]), long * 0.42), 38.);
        }
        let c = &self.car; if !self.held && len(c.vel) > 3. { let k = (-dt * 2.5).exp(); self.look = self.look.map(|x| x * k); } let [yaw, pitch] = self.look;
        let tall = |deg: f64| 2. * ((deg * RAD / 2.).tan() * 9. / 16.).atan() / RAD; let p = |i| c.p(i);
        if self.camera > 0 { // bonnet: p535-p537, bumper: p327-p329; height above the road + 0.30 m (measured in driversf-forza, research/cockpit.md)
            let hood = self.camera == 1; let i = if hood { 535 } else { 327 }; let l = [p(i), p(i + 1) + 0.3 + self.model.hub_y - p(360), p(i + 2) + if hood { 0. } else { self.model.max[2] }]; let tilt = 2. * RAD - pitch;
            let eye = add(add(add(s.pos, s.x, l[0] - c.com[0]), s.y, l[1] - c.com[1]), s.z, l[2] - c.com[2]); return (eye, add(add(add(eye, s.z, yaw.cos()), s.x, yaw.sin()), s.y, tilt.tan()), tall(p(308)));
        }
        let g = self.chase.view(c, s.part, yaw, pitch); let (base, line) = (add(s.pos, g.base, 1.), sub(g.eye, g.base)); let far = len(line);
        (self.clear(base, mulk(line, 1. / far), far), add(s.pos, g.at, 1.), tall(g.fov))
    }
    /// From a point near the car back along dir, as far as the way is clear, and above the ground
    fn clear(&self, base: V3, dir: V3, far: f64) -> V3 { let d = self.free(base, dir, far); let mut eye = add(base, dir, d.min(far).max(1.2)); if let Some(h) = self.world.ground(eye[0], eye[2], eye[1] + 1.5) { eye[1] = eye[1].max(h.h + 0.35); } eye }
    fn free(&self, base: V3, dir: V3, far: f64) -> f64 {
        let mut d = 0.;
        while d < far {
            let [x, y, z] = add(base, dir, d + 0.25 + 0.3);
            if self.world.wall(x, y, z).is_some_and(|w| w.solid || w.depth < 1.) || self.world.solids(x, z, 0.).iter().any(|b| b.lo < y && b.hi > y && inside(&b.hull, x, z) && b.slab(x, z).is_none_or(|q| q.0 > y)) { break; }
            d += 0.25;
        }
        d.min(far)
    }
    fn draw(&mut self, dt: f64, shift: [f64; 2]) -> Res<()> {
        let s = self.between(); let (eye, at, fov) = self.watch(&s, dt); self.listen((eye, at, fov), dt); let dir = norm(sub(at, eye)); self.sight = (eye, dir); let (w, h) = (self.screen.w, self.screen.h); let cell = self.city.light_at(s.pos);
        self.textures(false)?; self.model.dent(&self.damage)?; self.city.stream(eye)?; self.hud.stream(s.pos, dt == 0.); self.hud.ready(&self.media, self.id, w, h)?; let time = if self.frozen { 0. } else { dt }; self.smoke.step(&self.car, time); self.smoke.spray(&self.car, self.screen.look.grey(), time); let (wet, snow) = (self.screen.look.grey(), self.screen.look.snow); if snow != self.snowy { self.snowy = snow; self.marks.clear(); } if self.screen.rich() || snow { if time > 0. && (snow || !wet) { self.marks.wheels(&self.car, snow); for c in &self.traffic.cars { self.marks.slide(&*self.world, c); } } } if self.screen.rich() { let mut near = vec![(self.car.pos, self.car.vel)]; near.extend(self.traffic.cars.iter().filter(|c| len(sub(c.pos, eye)) < 50.).map(|c| (c.pos, c.vel()))); self.litter.step(&*self.world, eye, norm(sub(at, eye)), &near, wet, time); let off = self.car.wheels.iter().filter(|w| w.touch && w.ground.is_some_and(|g| g.kind != 5)).count() as f64 / 4.; self.model.dust = clamp(self.model.dust + time * (self.car.speed().abs().min(25.) * 0.0011 * off - if wet { 0.01 } else { 0. }), 0.04, 1.); } gpu().mark("start");
        let mut eye = eye; if eye[1] < 4. && eye[1] > -8. && self.screen.rich() && self.world.wet(eye[0], eye[2]) { eye[1] = eye[1].max(dsf::water::height(eye[0], eye[2], self.car.time, self.car.rough) + 0.45); } // never under water
        let cam = self.screen.begin(eye, at, fov * RAD); let still = dot(self.car.vel, self.car.vel) < 0.1; let q = &mut self.screen.f; q.fog = self.fog as u32 as f32; q.set[1][0] = if still { 3. } else { self.brake as f32 * 3. }; /* in the game a standing car keeps its brake lights on */ q.set[1][2] = (self.car.gear < 0) as u8 as f32; let c = &self.car; let mid = add(s.pos, s.z, (c.lo[2] + c.hi[2]) / 2.); let flat = norm([s.z[0], 0., s.z[2]]); let f32_ = |v: [f64; 4]| v.map(|x| x as f32); let seed = q.car_at[3]; q.car_at = f32_([mid[0], mid[1], mid[2], 0.]); q.car_at[3] = seed; q.car_fwd = f32_([flat[0], flat[2], (c.hi[2] - c.lo[2]) / 2., (c.hi[0] - c.lo[0]) / 2.]); let go = if dt > 0. { sub(s.pos, self.was) } else { [0.; 3] }; let go = if len(go) > 30. { [0.; 3] } else { go }; q.car_go = f32_([go[0], go[1], go[2], s.z[1]]); self.was = s.pos;
        q.sea = f32_([c.time + self.rest, c.rough, (c.afloat > 0.) as u8 as f64, c.speed()]); q.wet = self.wet.tex; self.city.fill(q); self.painter.fill(q, &self.model, &self.car, &s, &cam, cell); self.slots.resize(dsf::city::CROWD, 0); for k in self.slots.iter_mut() { if *k != 0 && !self.traffic.cars.iter().any(|c| c.id == *k) && !self.walkers.iter().flat_map(|w| &w.all).any(|w| w.id == *k) && !self.sitting.contains(k) { *k = 0; } } let rest = if self.frozen { 0. } else { self.traffic.rest() };
        let rich_ = self.screen.look.rich; let mut all = vec![]; let mut whose: Vec<Option<usize>> = vec![None; dsf::city::CROWD]; for c in &self.traffic.cars { let (_, model, _, _) = &self.kinds[c.model]; let k = match self.slots.iter().position(|k| *k == c.id) { Some(k) => k, None => { let Some(k) = self.slots.iter().position(|k| *k == 0) else { continue }; self.slots[k] = c.id; self.city.set_other(k, &model.entries()); k } }; whose[k] = Some(c.model); let pos = add(c.pos, c.vel(), rest); all.push(dsf::carmodel::Stands { who: c.id, k, model, paint: c.paint, places: model.plain(pos, [c.x, c.y, c.z], c.steer, c.spin + c.speed * rest / c.size.wheel, c.size.wheel), mid: pos, brake: if c.brake { 3. } else { 0. }, back: false, cell: self.city.light_at(add(pos, [0., 0.5, 0.], 1.)) }); }
        // drivers, where one can look into the car. Who sits in which car stays the same
        self.sitting.clear(); if rich_ && !self.folk.is_empty() {
            let mut cabs: Vec<(u64, M4, Seat, f64, V3)> = all.iter().filter(|s| len(sub(s.mid, eye)) < 40.).filter_map(|s| { let c = self.traffic.cars.iter().find(|c| c.id == s.who)?; Some((s.who, s.places[0], self.kinds[c.model].3?, c.steer, s.mid)) }).collect();
            if let (Some(seat), Some(m)) = (self.seat, self.painter.body()) { if self.camera == 0 || self.fly.is_some() || self.around.is_some() { cabs.push((1, m, seat, s.steer * 2., s.pos)); } }
            for (who, body, seat, steer, mid) in cabs { let id = 1 << 40 | who; let most = self.tanner.unwrap_or(self.folk.len()).max(1); let look = match self.tanner { Some(t) if who == 1 => t, _ => (who as usize * 7 + 3) % most }; let (figure, model) = &self.folk[look]; let k = match self.slots.iter().position(|k| *k == id) { Some(k) => k, None => { let Some(k) = self.slots.iter().position(|k| *k == 0) else { continue }; self.slots[k] = id; self.city.set_other(k, &model.entries()); k } }; self.sitting.push(id); whose[k] = Some(1000 + look); all.push(dsf::carmodel::Stands { who: id, k, model, paint: 0, places: people::sit(figure, &body, &seat, steer), mid, brake: 0., back: false, cell: self.city.light_at(add(mid, [0., 0.5, 0.], 1.)) }); }
        }
        if let Some(crowd) = &self.walkers { for w in &crowd.all { let (figure, model) = &self.folk[w.look]; let k = match self.slots.iter().position(|k| *k == w.id) { Some(k) => k, None => { let Some(k) = self.slots.iter().position(|k| *k == 0) else { continue }; self.slots[k] = w.id; self.city.set_other(k, &model.entries()); k } }; whose[k] = Some(1000 + w.look); all.push(dsf::carmodel::Stands { who: w.id, k, model, paint: 0, places: people::pose(figure, w.pos, w.z, w.phase, w.fast, crowd.time + w.id as f64), mid: w.pos, brake: 0., back: false, cell: self.city.light_at(add(w.pos, [0., 0.5, 0.], 1.)) }); } }
        if rich_ || q.night > 0. { // lamps of the other cars and the lights at crossings
            if q.night > 0. { let mut near: Vec<_> = self.traffic.cars.iter().map(|c| (len(sub(c.pos, eye)), c)).filter(|c| c.0 < 160. && dot(sub(c.1.pos, eye), dir) > -45.).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); let l: Vec<f32> = near.iter().take(11).flat_map(|(_, c)| { let s = &c.size; let p = add(add(add(c.pos, c.vel(), rest), c.y, 0.62), c.z, (s.lo[2] + s.hi[2]) / 2.); [p[0], p[1], p[2], (s.hi[2] - s.lo[2]) / 2., c.z[0], c.z[1], c.z[2], c.brake as u8 as f64].map(|x| x as f32) }).collect(); q.others_n = l.len() as u32 / 8; if !l.is_empty() { q.others = gpu().put(gpu::bytes(&l)).2; } }
            if let Some(r) = &self.roads { let l = r.signs(eye, self.traffic.time()); q.signs_n = l.len() as u32 / 6; if !l.is_empty() { q.signs = gpu().put(gpu::bytes(&l)).2; } } }
        self.painter.others(all, &cam); self.painter.send(q); let (kinds, folk) = (&self.kinds, &self.folk); let which = |k: usize| whose[k].map(|m| if m >= 1000 { &folk[m - 1000].1 } else { &kinds[m].1 }); let piece = |k: usize| self.city.other(k); let (car, seen, rich) = (self.city.car(), self.camera != 2 || self.fly.is_some() || self.around.is_some(), self.screen.rich());
        if self.screen.rays() { let mut all = vec![]; self.city.stand(&mut all); self.painter.stand(&self.model, car, rich, &mut all); self.painter.stand_others(&which, &piece, rich, &mut all); self.screen.world(&all)?; } let f = self.screen.send(); self.screen.clouds(f);
        self.screen.solid(|| { if seen { self.painter.draw(&self.model, f, car, false, rich); } self.painter.draw_others(&which, f, &piece, false, rich); self.city.draw(&cam, f, false, true); if let Some(w) = self.waves.as_ref().filter(|_| rich && self.sea.near(eye[0], eye[2], 700.)) { w.draw(f); } if rich { self.litter.draw(f, dsf::carmodel::LITTER); } }); self.screen.light(f);
        self.screen.over(|| { if rich || self.snowy { self.marks.draw(eye, f); } if !rich { self.painter.draw_shadow(&*self.world, &self.car, &s, &cam, f, !self.screen.rays()); } if seen { self.painter.draw(&self.model, f, car, true, rich); } self.painter.draw_others(&which, f, &piece, true, rich); self.city.draw(&cam, f, true, false); if self.screen.look.night() { self.city.glow(f); } self.smoke.draw(eye, f); });
        self.screen.still(f); self.screen.present(f, self.effects, shift, dt, len(sub(eye, s.pos))); if let Some(r) = self.rain.as_ref().filter(|_| self.screen.look.grey()) { self.screen.front(|| r.draw(f, dt, self.slow)); } 
        // the music that has just changed shows for a few seconds
        let deck = self.sound.as_ref().map(|s| s.deck()); if let Some(d) = &deck { if (d.turn, d.on) != (self.tune.0, self.tune.1) { self.tune = (d.turn, d.on, 5.); } else if !self.menu.open { self.tune.2 -= dt; } }
        let (menu, fly) = (self.menu.open, self.fly.is_some()); if self.studio.is_none() && (menu || !self.clean) { self.screen.flat(|| { if !menu && !fly { self.hud.draw(&self.media, w, h, s.pos, dir, s.z, self.car.shown().abs()); if let (Some(d), true) = (&deck, self.tune.2 > 0.) { if let Some(q) = d.songs.get(d.now) { self.hud.bind(); self.menu.tune(&self.media.letters, (w, h), q, d.on, self.tune.2.min(1.)); } } } else { self.hud.bind(); if menu { self.menu.draw(self, &self.media.letters, (w, h)); } else { self.menu.hint(&self.media.letters, (w, h), FLY); } } if self.toast.1 > 0. { self.hud.bind(); self.menu.hint(&self.media.letters, (w, h), &self.toast.0); } }); } if self.studio.is_some() { self.screen.flat(|| { self.hud.bind(); self.menu.time(self, &self.media.letters, (w, h)); if menu { self.menu.draw(self, &self.media.letters, (w, h)); } }); } if let Some((t, left)) = &self.words { self.screen.flat(|| { self.hud.bind(); self.menu.label(&self.media.letters, (w, h), t, *left); }); } Ok(())
    }
    /// Number of this car in the list
    fn at_car(&self) -> usize { self.cars.iter().position(|c| c.id == self.id).unwrap_or(0) }
    fn fly(&mut self) { self.fly = if self.fly.is_some() { None } else { let s = self.between(); let (eye, at, fov) = self.watch(&s, 0.); let d = norm(sub(at, eye)); Some(Fly { eye, yaw: d[0].atan2(d[2]), pitch: d[1].asin(), fov, speed: 12., go: false }) }; self.screen.cut(); }
    /// Everything the menu and the keys can do, apart from what belongs to the window
    fn act(&mut self, a: Act) -> Res<()> {
        match a {
            Act::Film(d) => self.film_do(d)?, Act::Set(s) if self.studio.is_some() => { self.restyle(s); } Act::Look(i) if self.studio.is_some() => { let s = self.studio.as_ref().unwrap(); let (look, _) = s.film.look(s.s); let mut to = [render::Style::original(), render::Style::console(), render::Style::new().best()][i]; (to.hour, to.mood) = (look.hour, look.mood); to = to.with_weather(look.sort()); self.restyle(to); } Act::Reset | Act::Best | Act::Keep | Act::Car(_) | Act::Body(_) | Act::Paint(_) | Act::Place(_) | Act::Flip | Act::Start | Act::Record | Act::Fly | Act::Camera if self.studio.is_some() => {}
            Act::Go(p) => { let rows = Menu::page(p, self); self.menu.go(p, &rows); } Act::Close => self.menu.open = false,
            Act::Look(i) => { self.looks.now = i; self.save(); } Act::Set(s) => { self.looks.change(s); self.save(); } Act::Reset => { self.looks.reset(); self.save(); }
            Act::Best => { let s = self.best(self.looks.all[render::MODERN]); self.looks.now = render::MODERN; self.looks.change(s); self.save(); } Act::Keep => if let Some(p) = data::best() { std::fs::write(&p, self.looks.style().text()).map_err(|e| format!("{}: {e}", p.display()))?; }
            Act::Car(i) => { let id = self.cars[i].id; self.choose(id, 0)?; } Act::Body(by) => if self.model.bodies > 1 { let n = self.model.bodies as i32; self.choose(self.id, (self.body as i32 + by).rem_euclid(n) as usize)?; }, Act::Paint(by) => self.model.paint = (self.model.paint as i32 + by).rem_euclid(self.model.paints.len() as i32) as usize,
            Act::Place(i) => { self.place = i; self.menu.open = false; self.respawn()?; } Act::Flip => { self.menu.open = false; self.flip(); } Act::Start => { self.menu.open = false; self.respawn()?; }
            Act::Fly => { self.menu.open = false; self.around = None; self.fly(); } Act::Camera => self.camera = (self.camera + 1) % 3, Act::Mph => self.hud.mph = !self.hud.mph, Act::Effects => self.effects = !self.effects, Act::Fog => self.fog = !self.fog, Act::Map => self.hud.wide = !self.hud.wide, Act::Bare => self.clean = !self.clean,
            Act::Loud(i, v) => { self.loud[i] = v as f64 / 10.; if let Some(s) = &self.sound { s.loud(self.loud[0]); s.music(self.loud[1]); } data::keep_loudness(self.loud); }
            Act::Song(i) => if let Some(s) = &self.sound { s.song(i); }, Act::Skip(by) => if let Some(s) = &self.sound { s.skip(by); }, Act::Pause => if let Some(s) = &self.sound { s.pause(); }, Act::Mixed => if let Some(s) = &self.sound { s.mixed(); },
            Act::Record => self.tape = if self.tape.is_some() { None } else { Some(Tape::new().map_err(|e| format!("Cannot save the recording: {e}"))?) }, Act::Discord => self.discord.flip(), Act::None | Act::Exit | Act::Full | Act::Twin | Act::Folder => {}
        } Ok(())
    }
    /// What the user has kept, or the ones chosen by measuring. Mood, time of day and weather stay as they are
    fn best(&self, s: render::Style) -> render::Style { let mut b = s.best(); if let Some(t) = data::best().and_then(|p| std::fs::read_to_string(p).ok()) { b.read(&t); (b.mood, b.hour, b.rain, b.storm, b.snow) = (s.mood, s.hour, s.rain, s.storm, s.snow); } b }
    fn save(&mut self) { if self.studio.is_some() { return; } self.screen.look = self.looks.style(); if let Some(p) = data::style() { let _ = std::fs::write(p, self.looks.text()); } }
    /// What a key does while driving
    fn key(&self, k: u16) -> Act {
        if self.studio.is_some() { // the editor has keys of its own; those of the picture stay: F2 to F9, L, K without the free camera
            let by = |n: i32| Act::Film(Do::Go(n)); let hand = self.fly.is_some(); return match k { key::SPACE if !hand => Act::Film(Do::Play), key::LEFT if !hand => by(-6), key::RIGHT if !hand => by(6), key::COMMA => by(-1), key::DOT => by(1), key::UP if !hand => Act::Film(Do::Pick(-1)), key::DOWN if !hand => Act::Film(Do::Pick(1)), key::ONE..=key::ZERO => Act::Film(Do::Cam([15, 3, 4, 5, 6, 7, 9, 13, 14, 0][(k - key::ONE) as usize])), key::X => Act::Film(Do::Cut), key::DEL => Act::Film(Do::Drop), key::Z => Act::Film(Do::Undo), key::V => Act::Film(Do::Hand), key::K if hand => Act::Film(Do::Key), key::I => Act::Film(Do::From(1)), key::O => Act::Film(Do::To(-1)), key::LESS => Act::Film(Do::Pace(5)), key::MORE => Act::Film(Do::Pace(0)), key::ENTER => Act::Film(Do::Record), key::J => Act::Film(Do::Leave), key::H => Act::None,
                key::K | key::L | key::F2..=key::F9 => self.own_key(k), key::F11 => Act::Full, _ => Act::None }; }
        self.own_key(k)
    }
    fn own_key(&self, k: u16) -> Act {
        let s = self.looks.style(); let flip = |n: &str| { let mut s = s; if let Some(i) = render::SWITCHES.iter().position(|w| w.0 == n) { s.flip(i); } Act::Set(s) };
        match k {
            key::C => Act::Camera, key::R => Act::Flip, key::P => Act::Paint(1), key::B => Act::Body(1), key::T => Act::Start, key::TAB => Act::Map, key::N => Act::Record, key::G => Act::Film(Do::Keep), key::J => Act::Film(Do::Open), key::F12 => Act::Twin, key::H => Act::Bare, key::F11 => Act::Full, key::V => Act::Fly, key::M => Act::Pause, key::COMMA => Act::Skip(-1), key::DOT => Act::Skip(1),
            key::F2 => Act::Look((self.looks.now + 1) % render::LOOKS.len()), key::F3 => flip("dlss5"), key::F4 => flip("twice"), key::F5 => flip("large"), key::F6 => flip("clouds"), key::F9 => flip("rays"), key::F7 => Act::Set(render::Style { mood: (s.mood + 1) % self.media.moods.len(), ..s }),
            key::F8 if s.rich => Act::Set(render::Style { film: (s.film + 1) % render::FILMS.len(), ..s }), key::L => Act::Set(render::Style { hour: if s.rich { (s.hour + 1) % sky::HOURS.len() } else if s.night() { 0 } else { sky::NIGHT }, ..s }), key::K => Act::Set(s.weather()), _ => Act::None,
        }
    }
    /// For the status on Discord
    fn doing(&self, start: bool) -> [String; 2] {
        let s = self.looks.style(); let mut look = render::LOOKS[self.looks.now].1.to_string(); if s.rich || s.night() { look += &format!(", {}", dsf::sky::HOURS[s.hour].1.to_lowercase()); } look += ["", ", rain", ", storm", ", snow"][s.sort()];
        [if start { "Looking at the city".into() } else if self.fly.is_some() { "Flying over the city".into() } else { self.name() }, look]
    }
    fn name(&self) -> String { self.cars.iter().find(|c| c.id == self.id).map_or(String::new(), |c| c.full()) }
    fn about(&self) -> String {
        let (c, name) = (&self.car, self.name());
        format!("{name}\n{:.0} kg, {} gears, top speed {:.0} km/h ({:.0} mph)\nHandling data read from the game files.\n\n{}\n\n{}", c.mass, c.gears.len(), c.p(160) * 1.609, c.p(160), self.city.about(), gpu().about)
    }
}

/// DOWNTOWN -> Downtown
fn title(s: &str) -> String { s.split(' ').map(|w| w[..1].to_string() + &w[1..].to_lowercase()).collect::<Vec<_>>().join(" ") }

/// The first screen: slowly over the bay, the city on the right of the menu
fn bay(t: f64) -> (V3, V3, f64) { let a = t * 0.02; let eye = [-2700. + 260. * a.sin(), 46. + 10. * (a * 1.7).sin(), -1010. + 90. * a.cos()]; let turn = 1.12 + 0.05 * (a * 0.8).sin(); (eye, add(eye, [turn.sin(), -0.06, turn.cos()], 1.), 40.) }

fn play(mut win: Window, game: &Path, from: Option<Vec<f64>>) -> Res<()> {
    dsf::log::guard(); dsf::log::note(&format!("game: {}\ngraphics card: {}", game.display(), gpu().about)); gpu().window(win.surface()?); win.show(); win.title("ReDSF: loading…"); win.events();
    let born = data::born(); let splash = Splash::new(game, Some(&win), (0, 0))?; let tell = |text: &str, part: f64| splash.show(text, part);
    let mut g = match &from { Some(n) => { let mut g = Game::load_telling(game, n[0] as u32, n[1] as usize, n[4] as usize, &tell)?; g.go_on(n)?; g } None => { let mut g = Game::load_telling(game, 62, 0, 0, &tell)?; g.menu.begin(); g } }; if let Err(e) = g.people(game, &|_, _| ()) { win.say("ReDSF", &format!("The streets stay empty: {e}")); } g.sound = Some(Sound::new(game, g.loud[0])); if let Some(s) = &g.sound { s.music(g.loud[1]); } drop(splash); let (mut start, mut seen) = (false, 0.); // start: at the first screen, for so many seconds
    if let Some(t) = data::style().and_then(|p| std::fs::read_to_string(p).ok()) { g.looks.read(&t); } g.screen.look = g.looks.style(); dsf::log::stage(&format!("loaded; {}: {}", render::LOOKS[g.looks.now].1, g.screen.look.text().replace('\n', " ")));
    let mut keys: HashSet<u16> = HashSet::new(); let (mut last, mut titled, mut frames) = (Instant::now(), Instant::now(), 0); let mut count = 0u64; let (mut wrote, mut told) = (Instant::now(), false);
    loop {
        count += 1; dsf::log::beat(); gpu().fresh(g.screen.look.lag, true, count);
        for e in win.events() {
            let size = win.size(); let act = match e {
                Event::Close => { dsf::log::note("the window was closed"); return Ok(()) }, Event::Lost => { keys.clear(); g.held = false; Act::None } Event::Up(k) => { keys.remove(&k); Act::None }
                Event::Down(k) | Event::Again(k) if g.menu.open && !matches!(k, key::F2..=key::F9 | key::F11 | key::F12) => { let rows = g.menu.rows(&g); g.menu.key(k, &rows) }
                Event::Point(x, y) if g.menu.open => { let rows = g.menu.rows(&g); g.menu.point(x, y, size, false, &rows) } Event::Grab(true, x, y) if g.menu.open => { let rows = g.menu.rows(&g); g.menu.point(x, y, size, true, &rows) }
                Event::Wheel(n) => { if g.menu.open { let rows = g.menu.rows(&g); for _ in 0..n.abs() { g.menu.wheel(-n.signum(), &rows); } } else if let Some(f) = &mut g.fly { f.speed = clamp(f.speed * 1.25f64.powi(n), 0.5, 400.); } Act::None }
                Event::Down(key::ESC | key::TILDE) => { keys.clear(); g.held = false; g.menu.show(if g.studio.is_some() { Page::Film } else { Page::Main }); Act::None }
                Event::Again(k) if g.studio.is_some() && matches!(k, key::LEFT | key::RIGHT | key::COMMA | key::DOT | key::I | key::O) => g.key(k), Event::Down(key::F) if g.fly.is_some() && g.studio.is_none() => { if let Some(f) = &mut g.fly { f.go = !f.go; } Act::None }
                Event::Down(k) => { keys.insert(k); g.key(k) }
                Event::Grab(on, ..) => { g.held = on; Act::None } Event::Again(_) | Event::Point(..) => Act::None,
                Event::Move(x, y) => { let (x, y) = (x as f64, y as f64); if g.menu.open { } else if let Some(f) = &mut g.fly { f.turn(x * 0.0035, y * 0.0035); } else { g.look[0] -= x * 0.005; g.look[1] = clamp(g.look[1] + y * 0.004, -0.2, 1.2); } Act::None }
            };
            if g.menu.open || act == Act::Close { if let Some(s) = &g.sound { match act { Act::None => if let Some(e) = g.menu.heard() { s.ui(e); }, Act::Close => { g.menu.heard(); s.ui(sound::BACK); } _ => { g.menu.heard(); s.ui(sound::SELECT); } } } }
            match act {
                Act::None => {} Act::Exit => { dsf::log::note("Exit in the menu"); return Ok(()) }, Act::Full => win.toggle_full(),
                Act::Twin => if let Some(p) = data::twin() { if let Err(e) = std::process::Command::new("python").arg(p).args(["teleport", &g.state()]).spawn() { win.say("The real game", &format!("Python did not start: {e}")); } },
                Act::Folder => { keys.clear(); if data::choose_game().is_some() { std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?).args(["--resume", &g.state()]).spawn().map_err(|e| e.to_string())?; return Ok(()); } }
                a => if let Err(e) = { dsf::log::note(&format!("the menu or a key: {a:?}")); g.act(a) } { keys.clear(); win.say("ReDSF", &if matches!(a, Act::Car(_) | Act::Body(_)) { format!("This car cannot be used: {e}") } else { e }); },
            }
        }
        let dt = last.elapsed().as_secs_f64().min(0.1); last = Instant::now(); let on = |a, b| (keys.contains(&a) || keys.contains(&b)) as i32 as f64;
        let away = g.menu.open || g.fly.is_some(); let was = std::mem::replace(&mut start, g.menu.starting()); seen += dt; if start { g.view = Some(bay(seen)); } else if was { g.view = None; g.city.settle(g.car.pos, 300.)?; g.restart(); }
        g.frozen = g.menu.open && !start || g.fly.as_ref().is_some_and(|f| !f.go); g.around = if g.menu.cars() { Some(g.around.unwrap_or(g.car.heading() * RAD + 0.6) + dt * 0.22) } else { None };
        if let Some(f) = g.fly.as_mut().filter(|_| !g.menu.open) { f.turn((on(key::RIGHT, key::RIGHT) - on(key::LEFT, key::LEFT)) * dt * 1.4, (on(key::DOWN, key::DOWN) - on(key::UP, key::UP)) * dt); f.go(on(key::W, key::W) - on(key::S, key::S), on(key::D, key::D) - on(key::A, key::A), on(key::E, key::SPACE) - on(key::Q, key::CTRL), dt * if keys.contains(&key::SHIFT) { 5. } else { 1. }); }
        let input = Input { gas: on(key::W, key::UP), brake: on(key::S, key::DOWN), steer: on(key::A, key::LEFT) - on(key::D, key::RIGHT), hand: keys.contains(&key::SPACE) }; let input = if away { Input { gas: 0., brake: 0., steer: 0., hand: start } } else { input };
        if g.studio.is_some() { let (w, h) = win.size(); if let Err(e) = g.edit(dt, w.max(1) as f64 / h.max(1) as f64) { win.say("ReDSF", &e); g.leave_studio()?; } if g.studio.as_ref().is_some_and(|s| s.busy().is_some()) { std::thread::sleep(std::time::Duration::from_millis(150)); } } // the card belongs to the recording
        else if !g.frozen { g.rest += dt; while g.rest >= STEP { g.step(input); g.rest -= STEP; } g.live(dt); if !start { g.keep(dt); } }
        g.toast.1 -= dt;
        let (w, h) = win.size(); if w < 16 || h < 16 { std::thread::sleep(std::time::Duration::from_millis(30)); continue; } // minimised
        g.screen.resize(w, h)?; let shift = [g.rnd.next(), g.rnd.next()]; gpu().sync(render::SYNCS[g.screen.look.sync].1, g.screen.look.twice, render::PAPERS[g.screen.look.hdr]); g.draw(dt, shift)?; gpu().fresh(g.screen.look.lag, false, count); gpu().end(Some((g.screen.out(), g.screen.between())))?; frames += 1; if count == 1 { dsf::log::driving(); } if count == 30 && std::env::var_os("DSF_BREAK").is_some() { panic!("asked for by DSF_BREAK"); } // check_window.py: does a mistake end the program
        let took = last.elapsed().as_secs_f64(); if took > 0.4 { dsf::log::note(&format!("a slow picture: {:.0} ms; the parts of the last one on the graphics card: {}", took * 1e3, gpu().times().iter().filter(|t| t.1 > 0.5).map(|t| format!("{} {:.1}", t.0, t.1)).collect::<Vec<_>>().join(", "))); }
        let since = titled.elapsed().as_secs_f64();
        if since > 0.5 {
            if g.menu.open || count < 600 { gpu().keep(); } // new settings may have asked for new shaders
            g.menu.fetch(&g.cars); let now = g.doing(start); g.discord.say(now);
            if data::born().is_some_and(|t| Some(t) != born) && g.tape.is_none() { std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?).args(["--resume", &g.state()]).spawn().map_err(|e| e.to_string())?; return Ok(()); }
            let rate = frames as f64 / since; let card: f64 = gpu().times().iter().map(|t| t.1).sum(); g.fps = format!("{rate:.0} fps{}    graphics card {card:.1} ms", if g.screen.look.twice { format!(" ({:.0} shown)", 2. * rate) } else { String::new() });
            if wrote.elapsed().as_secs() >= 60 || !told { told = true; wrote = Instant::now(); dsf::log::note(&format!("{}; {}; memory of the card {:?} MB", g.fps, g.screen.redrawn().unwrap_or("no DLSS 5".into()), gpu().memory())); }
            win.title(&(format!("ReDSF  |  {}  |  {}", g.name(), g.fps) + &g.tape.as_ref().map_or(String::new(), |t| format!("  |  ● Recording {}:{:02}", t.n / 14400, t.n / 240 % 60)) + &g.screen.redrawn().map_or(String::new(), |t| format!("  |  {t}")) + &if std::env::var_os("DSF_TIMES").is_some() { gpu().times().iter().map(|t| format!("; {} {:.1}", t.0, t.1)).collect() } else { String::new() })); titled = Instant::now(); frames = 0;
        }
    }
}

/// A picture without showing the window: for the tests
fn shot(game: &Path, a: &[String]) -> Res<()> {
    let get = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)); let num = |n: &str, d: f64| get(n).map_or(Ok(d), |s| s.parse().map_err(|_| format!("{n}: {s} is not a number"))); let has = |n: &str| a.iter().any(|x| x == n);
    let file = get("--shot").ok_or("--shot needs a file name")?; let size = get("--size").map_or("1280x720", |s| s.as_str()); let (w, h) = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("--size: for example 1280x720")?;
    let _win = Window::new("dsf")?; if get("--menu").is_some_and(|p| p == "loading") { let s = Splash::new(game, None, (w, h))?; s.show("Building the city", 0.6); let px = s.out.read()?; return std::fs::write(file, png::write(&png::Image { w: w as usize, h: h as usize, px })).map_err(|e| format!("{file}: {e}")); }
    let t = Instant::now(); let mut g = Game::load(game, num("--car", 62.)? as u32, num("--body", 0.)? as usize, num("--place", 0.)? as usize)?; let loaded = t.elapsed();
    if let Some(p) = get("--at") { let p: Vec<f64> = p.split(',').filter_map(|x| x.parse().ok()).collect(); let [x, z, h] = p[..] else { return Err("--at: x,z,heading".into()) }; g.put([x, 1e4, z], h)?; } g.model.paint = (num("--paint", 0.)? as usize).min(g.model.paints.len() - 1);
    if let Some(s) = get("--style") { g.screen.look.read(s); } g.screen.truth = has("--truth"); g.screen.resize(w, h)?; g.camera = num("--camera", 0.)? as usize % 3; g.effects = !has("--plain"); g.clean = has("--bare"); g.hud.mph = has("--mph"); g.hud.wide = has("--wide");
    if let Some(n) = get("--traffic").and_then(|n| n.parse::<f64>().ok()) { g.loud[2] = n / 60.; g.loud[3] = get("--people").and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.) / 60.; let t = Instant::now(); g.people(game, &|_, _| ())?; println!("traffic loaded in {:.2} s", t.elapsed().as_secs_f64()); }
    if let Some(n) = get("--song").and_then(|n| n.parse().ok()) { let q = Sound::new(game, 0.); for _ in 0..200 { if !q.deck().songs.is_empty() { break; } std::thread::sleep(std::time::Duration::from_millis(20)); } q.song(n); g.sound = Some(q); }
    if let Some(p) = get("--menu") { let s = g.screen.look; g.looks.now = if s.rich { render::MODERN } else { (s.film < 2) as usize }; g.looks.all[g.looks.now] = s; let page = match p.as_str() { "graphics" => Page::Graphics, "more" => Page::More, "cars" => Page::Cars, "places" => Page::Places, "view" => Page::View, "keys" => Page::Keys, "about" => Page::About, "music" => Page::Music, "start" => Page::Start, "main" | "fly" => Page::Main, n => Page::Make(n.parse().map_err(|_| "--menu: no such page")?) };
        if page == Page::Start { g.menu.begin(); g.view = Some(bay(0.)); } else if p != "fly" { g.menu.show(page); } }
    let input = Input { gas: num("--gas", 0.)?, brake: num("--brake", 0.)?, steer: num("--steer", 0.)?, hand: has("--hand") };
    if let Some(n) = get("--driver").and_then(|n| n.parse().ok()) { g.tanner = Some(n); } // somebody else than Tanner in the player's car, with --traffic
    for _ in 0..num("--steps", 480.)? as usize { g.step(input); }
    for b in get("--hit").map_or("", |s| s.as_str()).split(';').filter(|b| !b.is_empty()) { let b: Vec<f64> = b.split(',').filter_map(|x| x.parse().ok()).collect(); let [x, y, z, a, b, c, v] = b[..] else { return Err("--hit: x,y,z,nx,ny,nz,speed;...".into()) }; g.damage.blow([x, y, z], norm([a, b, c]), v, Some(&g.car)); } for _ in 0..num("--then", 0.)? as usize { g.step(input); }
    if has("--hurt") { for (q, p) in g.damage.panels().iter().zip(&g.damage.parts).filter(|p| p.1.low + p.1.high > 0.) { println!("role {:3} state {} glass {} damage {:.2} {:.2}", q.role, p.state, p.crack, p.low, p.high); } println!("total {:.3}", g.damage.total); }
    if let Some((y, p)) = get("--look").and_then(|s| s.split_once(',')) { g.look = [y, p].map(|x| x.parse().unwrap_or(0.)); g.held = true; } // in radians, pitch below 0: up
    if g.menu.cars() { g.menu.fetch(&g.cars); g.around = Some(g.car.heading() * RAD + 0.6); } if get("--menu").is_some_and(|p| p == "fly") { g.fly(); if let Some(f) = &mut g.fly { f.go(-1., 1., 0.6, 1.); f.turn(0.4, 0.); } }
    g.rest = 0.; g.textures(true)?; g.city.settle(g.car.pos, 1e9)?; g.screen.settle(); for _ in 0..40 { g.draw(0., [0.5; 2])?; gpu().end(None)?; } g.draw(0., [0.5; 2])?; let mut img = g.screen.picture(false)?; let (frames, every) = (num("--frames", 0.)?, num("--every", 4.)? as usize); let input = if has("--slide") { Input { gas: 0., brake: 0., steer: 1., hand: true } } else if has("--stop") { Input { gas: 0., brake: 1., steer: 0., hand: false } } else { input };
    let portrait = get("--portrait").and_then(|n| n.parse::<usize>().ok()); // a picture of one of the people
    if frames > 0. { let t = Instant::now(); let mut parts: Vec<(&str, f64)> = vec![]; let (mut worst, mut slow) = (0f64, vec![]); for i in 0..frames as usize { let one = Instant::now(); for _ in 0..every { g.step(input); } g.live(every as f64 / 240.); if let (Some(q), Some(m), Some(c)) = (get("--portrait").map(|s| s.split(',').filter_map(|x| x.parse::<f64>().ok()).collect::<Vec<_>>()).filter(|q| q.len() == 7), g.painter.body(), g.seat) { let p = |v: V3| [0, 1, 2].map(|k| m[k] * v[0] + m[k + 4] * v[1] + m[k + 8] * v[2] + m[k + 12]); g.view = Some((p(add(c.rim.mid, [q[0], q[1], q[2]], 1.)), p(add(c.rim.mid, [q[3], q[4], q[5]], 1.)), q[6])); } /* from, to: metres from the middle of the steering wheel (left, up, ahead), then the angle of view */ else if let (Some("driver" | "side" | "hands" | "grip" | "palm" | "legs"), Some(m), Some(Seat { at: seat, .. })) = (get("--portrait").map(|s| s.as_str()), g.painter.body(), g.seat) { let p = |v: V3| [0, 1, 2].map(|k| m[k] * v[0] + m[k + 4] * v[1] + m[k + 8] * v[2] + m[k + 12]); let off = if get("--portrait").map(|s| s.as_str()) == Some("side") { [1.9, 0.75, 0.3] } else { [0.5, 0.95, 2.4] }; g.view = Some(if get("--portrait").map(|s| s.as_str()) == Some("legs") { (p(add(seat, [1.5, -0.22, 1.5], 1.)), p(add(seat, [0., -0.12, 0.55], 1.)), 50.) } else if get("--portrait").map(|s| s.as_str()) == Some("hands") { (p(add(seat, [0.02, 0.80, -0.06], 1.)), p(add(seat, [0., 0.44, 0.42], 1.)), 55.) } else if get("--portrait").map(|s| s.as_str()) == Some("palm") { (p(add(seat, [-0.04, 0.66, 0.16], 1.)), p(add(seat, [-0.17, 0.51, 0.42], 1.)), 34.) } else if get("--portrait").map(|s| s.as_str()) == Some("grip") { (p(add(seat, [0.16, 0.74, 0.86], 1.)), p(add(seat, [0., 0.56, 0.45], 1.)), 45.) } else { (p(add(seat, off, 1.)), p(add(seat, [0., 0.35, 0.15], 1.)), 40.) }); } if let Some(n) = portrait { if let Some(w) = g.walkers.as_ref().and_then(|w| w.all.get(n)) { let side = roads::right(w.z); g.view = Some((add(add(add(w.pos, side, 2.6), w.z, 1.6), [0., 1.3, 0.], 1.), add(w.pos, [0., 0.95, 0.], 1.), 42.)); } } g.draw(every as f64 / 240., [0.5; 2])?; if let (Some(f), true) = (get("--between"), i + 1 == frames as usize) { let p = g.screen.picture(true)?; std::fs::write(f, png::write(&p)).map_err(|e| format!("{f}: {e}"))?; } gpu().end(None)?; let ms = one.elapsed().as_secs_f64() * 1e3; worst = worst.max(ms); if ms > 9. { slow.push(format!("{i}: {ms:.1}")); } for (n, v) in gpu().times() { match parts.iter_mut().find(|p| p.0 == n) { Some(p) => p.1 += v / frames, None => parts.push((n, v / frames)) } } } println!("{:.2} ms a frame, longest {worst:.1} (over 9 ms: {slow:?}); card {:.2}: {}", t.elapsed().as_secs_f64() * 1000. / frames, parts.iter().map(|p| p.1).sum::<f64>(), parts.iter().map(|t| format!("{} {:.2}", t.0, t.1)).collect::<Vec<_>>().join(", ")); g.draw(1. / 60., [0.5; 2])?; img = g.screen.picture(false)?;
        if let Some(n) = get("--truth").and_then(|n| n.parse::<usize>().ok()) { gpu().end(None)?; g.screen.cut(); for _ in 0..n { g.draw(0., [0.5; 2])?; gpu().end(None)?; } g.draw(0., [0.5; 2])?; img = g.screen.picture(false)?; } } // the same moment, the light from around as the mean of n frames: what a denoiser should get
    if let Some(t) = g.screen.redrawn() { println!("{t}"); }
    println!("loaded in {:.2} s; {}; Vulkan errors: {}; card memory {:?} MB; car {:?}, {:.1} km/h", loaded.as_secs_f64(), gpu().about, gpu::mistakes(), gpu().memory(), g.car.pos.map(|x| (x * 1e3).round() / 1e3), g.car.speed() * 3.6);
    std::fs::write(file, png::write(&img)).map_err(|e| format!("{file}: {e}"))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let pack = a.iter().position(|x| x == "--pack").map(|i| a.get(i + 1)); let remote = a.iter().any(|x| x == "--remote"); let icons = a.iter().any(|x| x == "--icons"); let has = |n: &str| a.iter().any(|x| x == n); let films = has("--film") || has("--drive") || has("--takes") || has("--direct") || has("--check"); let quiet = remote || icons || films || pack.is_some() || a.iter().any(|x| x == "--shot");
    if let Some(kind) = if !quiet { Some("window") } else { [("--film", "film"), ("--drive", "drive"), ("--remote", "remote")].iter().find(|k| has(k.0)).map(|k| k.1) } { dsf::log::start(kind); } // pictures for the tests are too many
    let done = if let Some(to) = pack { to.ok_or("--pack needs a file name".to_string()).and_then(|to| { let all = data::everything(&data::need_game()?)?; println!("{} files, {} bytes", all.len(), bundle::pack(Path::new(to), &all)?); Ok(()) }) } else if icons { data::need_game().and_then(|d| { let _win = Window::new("dsf")?; let mut g = Game::load(&d, 62, 0, 1)?; let to = icons::file(&g.cars).ok_or("the program does not know where it is")?; g.icons(&to) }) } else if has("--takes") { studio::tell(a.iter().position(|x| x == "--takes").and_then(|i| a.get(i + 1))) } else if has("--check") { studio::check(&a) } else if has("--direct") { studio::direct(&a) } else if has("--film") { data::need_game().and_then(|d| studio::run(&d, &a)) } else if has("--drive") { data::need_game().and_then(|d| studio::drive(&d, &a)) } else if remote { data::need_game().and_then(|d| remote::run(&d)) } else if quiet { data::need_game().and_then(|d| shot(&d, &a)) } else { start(a.iter().position(|x| x == "--resume").and_then(|i| a.get(i + 1)).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect::<Vec<f64>>()).filter(|n| n.len() == 21)) };
    dsf::log::rest(); dsf::log::note(&done.as_ref().map_or_else(|e| format!("ended with a mistake: {e}"), |_| "ended".into()));
    if let Err(e) = done { if quiet { dsf::log!("Error: {e}"); } else { win::complain(&e); } std::process::exit(1); }
}
fn start(from: Option<Vec<f64>>) -> Res<()> {
    let game = match data::find_game() { Some(d) => d, None => {
        let found = data::installed().filter(|d| win::ask(&format!("Driver: San Francisco was found here:\n{}\n\nUse this copy? ReDSF only reads it. No: choose another folder.", d.display()))); if let Some(d) = &found { data::remember(d); }
        let Some(d) = found.or_else(data::choose_game) else { return Ok(()) }; d
    } };
    play(Window::new("ReDSF")?, &game, from)
}
