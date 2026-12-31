//! Driving in the city, straight from the files of the user's own copy of the game. From the former web version. Stopping the camera at walls is mine, not the game's.
//!   ReDSF.exe                       the window. When a newer ReDSF.exe is built it starts that one by itself (--resume), in the same place
//!   ReDSF.exe --shot picture.png [--size 1280x720] [--car 62] [--paint 0] [--body 0] [--place 0 | --at x,z,heading] [--camera 0 [--look yaw,pitch]] [--steps 480] [--hit x,y,z,nx,ny,nz,speed;... [--then 240] [--hurt]] [--gas 1] [--brake 1] [--steer 1] [--plain] [--mph] [--gears] [--wide] [--fade 10] [--menu graphics] [--song 2] [--traffic 36 [--people 36 [--portrait 0 | driver | side | hands | grip | palm]]] [--frames 300 [--slide | --stop]] [--style "look=original quality=low blur=1"]
//!                                   with --photo round,height,distance,tilt,angle,blur,hour,size: through the photo mode (photo.rs)
//!   ReDSF.exe --play x.play --out x.mp4   the game played after a script and recorded, with instruments, Shift and menu (play.rs)
//!   ReDSF.exe --missions | --mission "name"   Lua mission runtime
//!   ReDSF.exe --remote              no window, orders on the standard input (remote.rs)
//!   ReDSF.exe --vr [pretend]        the window and a headset (xr.rs); pretend: one that is not there, for looking at the pictures. With --shot: both eyes side by side
//!   ReDSF.exe --pads [seconds]      which pads are there and what is pressed on them (pad.rs)
//!   ReDSF.exe --icons               small pictures of all cars for the menu (icons.rs); made at the first start, or by the menu when that was cut off
//!   ReDSF.exe --pack file.exe       one program with the game's files and the larger textures inside (bundle.rs)
#![windows_subsystem = "windows"]
use dsf::{people::{self, Crowd, Figure}, props::Props, litter::{Litter, Marks}, roads::{self, Roads}, traffic::{self, Traffic, Thing}, bundle, camera::{Chase, Look, Way}, carmodel::{CarPainter, Model, Pose}, cars::{Car, Garage, Seat}, city::City, collision::*, controls::{self, Action, Controls, Held, MOUSE, PAD}, pad::{Feel, Kind, Pads}, boost::{self, Boost, Ram}, damage::{self, Damage}, take::Hit, data::{self, Name}, gpu::{self, gpu, Image, R8}, hud::Hud, jobs::Jobs, math::*, media::Media, pack::Res, png, render::{self, Looks, Screen}, rain::Rain, water::{Sea, Waves}, sound::{self, Ears, Motion, Sound}, sky, smoke::{Random, Smoke}, vehicle::*, system, win::{self, key, Event, Window}};
use std::{collections::HashMap, f64::consts::PI, fs::File, io::{BufWriter, Write}, path::Path, sync::Arc, time::Instant};

use dsf::xr::{self, Base, Eye, Headset, Sheet};
mod above; mod clock; mod crew; mod goals; mod patrol; mod icons; mod logo; mod menu; mod modding; mod photo; mod play; mod reel; mod remote; mod studio; mod troupe;
use studio::Do; use menu::{Act, Menu, Page, Splash};

const SPOTS: [(&str, V3, f64); 10] = [ // x, height to look from, z; heading. The height itself comes from the collision data
    ("Ambulance mission start", [-432.7, 45., 2009.1], 120.), ("Downtown street", [-320.2, 45., 1947.9], 120.), ("Freeway ramp", [-972., 58., 1324.], 18.), ("Long downhill", [-672., 94., 2788.], 102.), ("In the bay (the car floats)", [-2560., 3., -1150.], 100.),
    ("Golden Gate Bridge", [-3045., 200., -978.7], 172.5), ("Hills", [-4264.6, 200., 1248.4], 87.5), ("Motorway", [-1706.5, 200., -4090.5], 107.5), ("Postcard view", [-384.7, 200., -94.1], 0.), ("Garage from the past", [-3583.9, 200., -5075.6], 0.),
];
/// Beyond the original (`beyond.rs`): where the window begins instead of at the first of SPOTS, which lies in the shadow of the houses: 40 m down the street (naymapl, pull request 3)
const SUNNY: (V3, f64) = ([-398.1, 45., 1989.1], 120.);
const RAD: f64 = PI / 180.;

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
        let (t, dir) = (system::now(), data::logs()); std::fs::create_dir_all(&dir)?;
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

mod mission_world;
mod mission_telemetry;
fn mission_ram_stage(now: boost::Now) -> u8 {
    match now {
        boost::Now::Idle => 0,
        boost::Now::Charge => 1,
        boost::Now::Throw => 2,
        boost::Now::Brake => 3,
    }
}

struct Game {
    missions: Option<dsf::missions::NativeMissions>,
    mission_bad_models: std::collections::HashSet<u32>,
    mission_damage_disabled: std::collections::HashSet<u64>,
    scripts: modding::Scripts,
    /* the rings of the eye in Shift; nothing when the game's file has none */ iris: Option<dsf::iris::Iris>,
    /* the mods that are there, and the folders of those switched on */ mods: (Vec<dsf::mods::Mod>, Vec<String>), /* time that passes */ clock: clock::Clock, police: dsf::police::Police, /* hits on patrol cars in this step: which, how hard, where, how fast it was */ met: Vec<(u64, f64, V3, V3)>, goals: goals::Goals, stunts: dsf::stunts::Stunts, /* the game's words for them, and of which language */ feats: (usize, std::collections::HashMap<u32, String>), garage: Arc<Garage>, media: Media, screen: Screen, city: City, world: Arc<World>, painter: CarPainter, smoke: Smoke, debris: dsf::debris::Debris, marks: Marks, /* what the marks were left in */ snowy: bool, litter: Litter, rain: Option<Rain>, waves: Option<Waves>, sea: Arc<Sea>, wet: Image, sound: Option<Sound>, /* the music as it was last written down; None: this run keeps nothing */ tuned: Option<(bool, usize, bool)>, loud: [f64; 7], /* gears by hand, force of the wheel: data::hands */ hands: [f64; 4], /* what the original does not have, all off: beyond.rs */ beyond: dsf::beyond::Beyond, /* keyboard that says how deep a key is */ board: Option<String>, /* the wheel: its name, what the player shall show, is it set up; asked for in the menu: 1 begin or leave out, 2 stop */ wheel: (Option<String>, Option<String>, bool), teach: u8, /* the action that waits for a new key; what came of the last one */ ask: Option<Action>, said: Option<(Action, String)>, roads: Option<Roads>, traffic: Traffic, kinds: Vec<(u32, Model, [f64; 2], Option<Seat>, Damage)>, /* the dents of other cars, by their numbers, and their own shapes */ hurt: HashMap<u64, Damage>, twins: HashMap<u64, Model>, seat: Option<Seat>, tanner: Option<usize>, /* people of the story who are in `folk`, by their row in the game's list */ story: HashMap<usize, usize>, sitting: Vec<u64>, /* people at most, by a film or a test */ folks: Option<usize>, slots: Vec<u64>, folk: Vec<(Figure, Model)>, walkers: Option<Crowd>, sight: (V3, V3), ear: V3, was: V3, hud: Hud, cars: Vec<Name>, places: Vec<Place>,
    id: u32, body: usize, model: Model, /* the larger textures of a car just taken over, still on their way */ finer: Option<dsf::carmodel::Finer>, large: bool, car: Vehicle, damage: Damage, boost: Boost, ram: Ram, place: usize, chase: Chase, shots: [Pose; 2], half: bool, rest: f64, camera: usize, /* looking around with the stick, keys and mouse */ look: Look, controls: Controls, /* the first pad: its name and signs; how hard the last blow was, fading */ pad: Option<(String, Kind)>, jolt: f64, /* a headset: is one in use, the camera behind the car instead of in the seat, the eyes in this picture, the middle of their room, what the ordinary camera would see, how far the car went; the view shall be centred */ vr: bool, behind: bool, eyes: Option<[Eye; 2]>, base: Base, held: (V3, V3, f64), /* half a frame earlier, for the generated picture */ halfway: (V3, V3, f64), went: [f32; 4], centre: bool, /* films: how the car stands instead of the last two steps, what is shown, the last minute, a label (left?) */ pose: Option<Pose>, stage: studio::Stage, past: studio::Past, words: Option<(String, bool)>, studio: Option<studio::Studio>, toast: (String, f64), effects: bool, rnd: Random, tape: Option<Tape>, brake: f64, /* everything that can be knocked over */ props: Props, /* indicators: side, flashes since then, heading then */ /* the key of the horn is down; how long the siren of the player's car has been on, s */ honk: bool, wail: Option<f64>, blink: (i8, f64, f64), lit: bool,
    view: Option<(V3, V3, f64)>, /* how far the picture leans with the car: above 0 when its top points to the left */ tip: f64, tune: (u32, bool, f64), clean: bool, still_grain: [f64; 2], // a camera given from outside; no instruments
    discord: dsf::discord::Discord, looks: Looks, /* how the window stands on the screen, what is chosen in the menu but not used yet, what the screen can do */ shown: win::Show, wish: win::Show, desk: win::Desk, menu: Menu, photo: Option<photo::Photo>, fly: Option<Fly>, /* Shift (above.rs); what the player's car and the models of `kinds` are made of; seconds without damage; how long the car has been a wreck */ above: Option<above::Above>, drive: data::Drive, makes: Vec<(data::Drive, usize)>, unhurt: f64, wreck: f64, around: Option<f64>, frozen: bool, slow: f64, fps: String, // around: the camera goes round the car, at this angle; frozen: the car stands still in time; slow: below 1 in slow motion of a film
}

fn snap(c: &Vehicle, d: &Damage) -> Pose { Pose { part: 0., pos: c.pos, x: c.x, y: c.y, z: c.z, steer: c.steer, wheels: c.wheels.iter().enumerate().map(|(i, w)| [w.up, w.spin, c.flex(i)]).collect(), panels: d.places() } }

/// A place in the car, counted as in its model, in the world
fn c_at(s: &Pose, com: V3, v: V3) -> V3 { add(add(add(s.pos, s.x, v[0] - com[0]), s.y, v[1] - com[1]), s.z, v[2] - com[2]) }
/// Where the driver of a car sits and the rim of its steering wheel
impl Game {
    fn load(game: &Path, id: u32, body: usize, place: usize) -> Res<Game> { Game::load_telling(game, id, body, place, &|_, _| ()) }
    /// tell: hears what is being read and how much is done, 0-1
    fn load_telling(game: &Path, id: u32, body: usize, place: usize, tell: &dyn Fn(&str, f64)) -> Res<Game> {
        tell("Reading the cars, the sky and the map", 0.03);
        let (garage, media, map) = std::thread::scope(|s| { let (g, m) = (s.spawn(|| data::garage(game)), s.spawn(|| Media::load(game))); let map = data::map(game); (g.join().unwrap(), m.join().unwrap(), map) }); let (garage, media, map) = (Arc::new(garage?), media?, Arc::new(map?));
        let page = { let game = game.to_path_buf(); std::thread::spawn(move || dsf::scenes::Page::read(&game, "SinglePlayer", "Master", "Master")) }; let jobs = Arc::new(Jobs::new(4)); let cars = data::names(&garage, &media.labels); let mut screen = Screen::new(&media.moods, &media.skies, &media.noise, &media.spots, &media.shades)?; if let Err(e) = screen.heights(&media.heights) { dsf::log::note(&format!("moods of Shift: {e}")); } let land = { let map = map.clone(); std::thread::spawn(move || map.collision(|_| true).map(World::new)) }; let sea = { let map = map.clone(); std::thread::spawn(move || map.sea()) };
        let props = Props::new(map.spots()?); let city = City::load(map, jobs.clone(), &mut |part| tell("Building the city", 0.3 + 0.55 * part))?; tell("Reading the ground", 0.88); let mut world = land.join().map_err(|_| "The ground of the city could not be read")??; let sea = Arc::new(Sea { at: sea.join().map_err(|_| "The sea could not be read")?? }); world.sea = Some(sea.clone()); let world = Arc::new(world);
        let n = dsf::map::WET_N as u32; let wet = Image::still(n, n, 1, 1, R8)?; wet.send(&sea.at.iter().map(|w| *w as u8 * 255).collect::<Vec<_>>(), &[0], [0, 0, n, n, 1]); let mut hud = Hud::new(&media)?; match dsf::map::streets(game).and_then(|s| hud.chart(s)) { Ok(()) => {} Err(e) => dsf::log::note(&e) } hud.play(match page.join() { Ok(Ok(p)) => Some(dsf::scenes::Stage::new(p)), Ok(Err(e)) => { dsf::log::note(&e); None } Err(_) => None }); let smoke = Smoke::new(&media.smoke, &media.fumes)?; let debris = dsf::debris::Debris::new(&media.bits)?; let iris = dsf::iris::Eye::read(game).and_then(dsf::iris::Iris::new).map_err(|e| dsf::log::note(&e)).ok();
        let mut places: Vec<Place> = SPOTS.iter().map(|s| Place { name: s.0.into(), at: s.1, heading: s.2 }).collect(); places.extend(media.garages.iter().filter_map(|g| road(&world, g.1[0], g.1[1]).map(|(at, heading)| Place { name: title(&g.0), at, heading }))); places.extend(dsf::mods::on().iter().flat_map(|m| m.places.iter()).map(|p| Place { name: p.name.clone(), at: p.at, heading: p.heading }));
        let c = garage.load(id, body)?; let car = Vehicle::new(&c.drive, &*world); let damage = Damage::new(&c.panels, &c.drive); let seed = system::now(); let seed = 1 + seed.ms as u64 + seed.second as u64 * 1000 + seed.minute as u64 * 60000;
        tell("Getting the car ready", 0.94); let mut g = Game { missions: None, mission_bad_models: Default::default(), mission_damage_disabled: Default::default(), scripts: Default::default(), iris, mods: (dsf::mods::all(), dsf::mods::wanted()), clock: Default::default(), police: Default::default(), met: vec![], goals: goals::Goals::new(), finer: None, stunts: Default::default(), feats: (usize::MAX, Default::default()), boost: Boost::default(), ram: Ram::default(), props, honk: false, wail: None, blink: (0, 0., 0.), lit: false, screen, city, world, painter: CarPainter::new(&media.blob)?, smoke, debris, marks: Marks::new()?, snowy: false, litter: Litter::new(220)?, rain: Rain::new()?, waves: if gpu().ray { Some(Waves::new()?) } else { None }, sea, wet, sound: None, tuned: None, loud: data::loudness(), hands: data::hands(), beyond: Default::default(), board: None, wheel: Default::default(), teach: 0, ask: None, said: None, roads: None, traffic: Traffic::new(vec![], vec![], 0), kinds: vec![], hurt: HashMap::new(), twins: HashMap::new(), seat: c.seat(), tanner: None, story: HashMap::new(), sitting: vec![], folks: None, slots: vec![], folk: vec![], walkers: None, sight: ([0.; 3], [0., 0., 1.]), ear: [0.; 3], was: [0.; 3], hud, cars, id, body, model: Model::load(&c, false)?, large: false, chase: Chase::new(&car), shots: [snap(&car, &damage), snap(&car, &damage)], car, damage, place: place.min(places.len() - 1), places, half: false, rest: 0., camera: 0, look: Default::default(), controls: Controls::load(game), pad: None, jolt: 0., vr: false, behind: false, eyes: None, base: Base::level([0.; 3], [0., 0., 1.]), held: ([0.; 3], [0., 0., 1.], 60.), halfway: ([0.; 3], [0., 0., 1.], 60.), went: [0.; 4], centre: false, pose: None, stage: Default::default(), past: Default::default(), words: None, studio: None, toast: (String::new(), 0.),
            discord: dsf::discord::Discord::new(), looks: Looks::new(), shown: Default::default(), wish: Default::default(), desk: win::Desk { size: (2560, 1440), modes: vec![(2560, 1440), (1920, 1080), (1280, 720)] }, menu: Menu::new(&media)?, photo: None, fly: None, above: None, drive: c.drive.clone(), makes: vec![], unhurt: 0., wreck: 0., around: None, frozen: false, slow: 1., fps: String::new(), effects: true, rnd: Random(seed.wrapping_mul(0x9E3779B97F4A7C15)), tape: None, brake: 0., view: None, tip: 0., tune: (0, false, 0.), clean: false, still_grain: [0.5; 2], garage, media };
        g.city.set_car(&g.model.entries()); g.respawn()?;
        let args: Vec<String> = std::env::args().collect();
        let selected = args.iter().position(|a| a == "--mission").and_then(|i| args.get(i+1));
        let dare = args.iter().position(|a| a == "--dare").map(|i|
            args.get(i+1).and_then(|s| s.parse::<u32>().ok()).ok_or("--dare requires a numeric ID")
        ).transpose()?;
        if selected.is_some() || dare.is_some() || args.iter().any(|a| a == "--missions") {
            let mut missions = dsf::missions::NativeMissions::new(game)?;
            missions.attach_world(g.world.clone());
            if let Some(path) = dsf::data::own("mission-progress.txt") {
                if let Err(e) = missions.open_profile(&path) { dsf::log::note(&e); }
            }
            let name = if let Some(uid) = dare {
                missions.start_dare(uid)?;
                format!("Dare {uid}")
            } else {
                let name = match selected {
                    Some(name) => Some(name.clone()),
                    None => missions.resume_story()?,
                };
                if let Some(name) = name {
                    missions.start(&name)?;
                    name
                } else {
                    "Story complete".to_owned()
                }
            };
            if missions.active.is_some() {
                if let Some((position, heading, model)) = missions.spawn()? {
                if model != g.id { g.choose(model, 0)?; }
                g.put(position, heading.to_degrees())?;
                }
            }
            g.toast = (name.into(), 5.);
            g.missions = Some(missions);
        }
        gpu().keep(); Ok(g)
    }
    /// Reads the roads and the cars of the traffic. Without them the streets stay empty
    fn people(&mut self, game: &Path, tell: &dyn Fn(&str, f64)) -> Res<()> {
        tell("Letting the traffic out", 0.96); let roads = Roads::read(game)?; let (mut sizes, mut paints) = (vec![], vec![]); for id in traffic::MODELS.into_iter().chain(traffic::COPS) { let c = self.garage.load(id, 0)?; let m = Model::load(&c, false)?; sizes.push(traffic::size(&c.drive)); paints.push(m.paints.len()); self.kinds.push((id, m, [c.drive.params[40], c.drive.params[42]], c.seat(), Damage::new(&c.panels, &c.drive))); self.makes.push((c.drive, 0)); gpu().flush()?; }
        match people::figures(game, 40) { Ok(l) => { for f in l { let m = Model::person(&f)?; self.folk.push((f, m)); } gpu().flush()?; self.walkers = Some(Crowd::new(&roads, &self.folk.iter().map(|f| &f.0).collect::<Vec<_>>(), self.most()[1], people::Density::read(game).map_err(|e| dsf::log!("How many people by the place: {e}")).ok())); } Err(e) => dsf::log!("{e}") }
        match people::tanner(game).and_then(|f| Ok((Model::person(&f)?, f))) { Ok((m, f)) => { self.tanner = Some(self.folk.len()); self.folk.push((f, m)); gpu().flush()?; } Err(e) => dsf::log!("{e}") } self.roads = Some(roads); self.traffic = Traffic::new(sizes, paints, self.most()[0]); self.crowd(); Ok(())
    }
    /// How many cars and people, from the menu
    fn most(&self) -> [usize; 2] { let own = self.scripts.most; [own[0].unwrap_or((self.loud[2] * dsf::traffic::FULL).round() as usize), own[1].or(self.folks).unwrap_or(if self.loud[3] > 0. { dsf::people::FULL } else { 0 })] }
    /// How many people against the game's number, which is where the slider stands at the start. A number named by a script, a film or a test is a limit only
    fn share(&self) -> f64 { if self.scripts.most[1].or(self.folks).is_some() { 1. } else { self.loud[3] / 0.6 } }
    fn me(&self) -> Thing { let c = &self.car; Thing { at: add(c.pos, c.z, (c.lo[2] + c.hi[2]) / 2.), long: (c.hi[2] - c.lo[2]) / 2., wide: (c.hi[0] - c.lo[0]) / 2., z: c.z, vel: c.vel } }
    /// Fills the streets anew, after a jump to another place
    fn crowd(&mut self) { let me = self.me(); if let Some(r) = &self.roads { self.traffic.fill(r, &*self.world, me); let (most, share) = (self.most()[1], self.share()); if let Some(w) = &mut self.walkers { w.most = most; w.thin(share); w.fill(r, &*self.world, me); } } }
    /// Everything that lives in the city, once a frame
    fn live(&mut self, dt: f64) {
        if self.above.is_none() { if let Some(i) = &mut self.iris { i.motion.card = false; i.motion.step(None, [0.; 2], dt); } for q in &mut self.screen.aloft { *q = if *q > 0.002 { *q * (-dt as f32 * 6.).exp() } else { 0. }; } } self.seek(dt); self.tick(dt); self.patrol(); self.traffic.most = self.most()[0]; let me = self.me(); let Some(r) = &self.roads else { return }; let most = self.traffic.most; let mut n = 0; self.traffic.cars.retain(|c| { n += !c.led as usize; c.led || n <= most }); let (eye, dir) = self.sight; let edge = self.above.as_ref().map_or(0.55, |a| a.shift.edge(self.screen.w as f64 / self.screen.h.max(1) as f64)); let edge = if self.eyes.is_some() { 0.3 } else { edge }; let seen = |p: V3| { let d = sub(p, eye); dot(d, dir) > len(d) * edge }; let on_foot = self.walkers.as_ref().map_or(vec![], |w| w.things()); self.traffic.step(r, &*self.world, me, &on_foot, &seen, dt);
        let (most, share) = (self.most()[1], self.share()); if let Some(w) = &mut self.walkers { w.thin(share); w.most = most; w.gaze = (len(sub(self.sight.0, self.car.pos)) < 40.).then(|| Crowd::ahead(self.sight.0, self.sight.1)); let cars: Vec<Thing> = self.traffic.cars.iter().map(|c| Thing { at: c.pos, long: (c.size.hi[2] - c.size.lo[2]) / 2., wide: (c.size.hi[0] - c.size.lo[0]) / 2., z: c.z, vel: c.vel() }).collect(); w.step(r, &*self.world, me, &cars, &seen, dt); }
        self.crumple(dt); for c in self.traffic.cars.iter_mut().filter(|c| c.loose()) { self.props.other(c); }
    }
    /// The dents of the other cars, by the same rules as the player's
    fn crumple(&mut self, dt: f64) {
        self.hurt.retain(|k, _| self.traffic.cars.iter().any(|c| c.id == *k)); let steps = (dt / STEP).round().clamp(0., 24.) as usize;
        let mut all = vec![]; for c in &mut self.traffic.cars {
            if self.mission_damage_disabled.contains(&c.id) { c.hits.clear(); continue; }
            if c.hits.is_empty() && !self.hurt.contains_key(&c.id) { continue; } let (_, model, _, _, whole) = &self.kinds[c.model]; let d = self.hurt.entry(c.id).or_insert_with(|| whole.clone());
            d.set_scale(self.damage.scale());
            let axes = [c.x, c.y, c.z]; let pos = add(c.pos, c.y, c.size.wheel - model.hub_y); let own = |v: V3| axes.map(|a| dot(v, a)); let body = damage::Body { pos, axes, com: [0.; 3], vel: c.vel(), ang: [0.; 3] };
            for (at, n, fast, other) in c.hits.drain(..) { d.blow(own(sub(add(at, [0., 0.5, 0.], 1.), pos)), own(n), fast, other, Some(&body)); } d.sway(&body, steps, &*self.world); let burst = d.bursts(&body); if !burst.is_empty() { all.push((burst, c.vel())); } if d.parts.iter().any(|p| !p.whole()) { c.parts.clone_from(&d.parts); }
        }
        for (l, vel) in all { self.panes(l, vel); }
    }
    /// Glass that has just burst: the game's splinters and its sound (0x882DF0). They fly on with the speed of the car (its +0x30)
    fn panes(&mut self, all: Vec<(V3, V3)>, vel: V3) { for (at, to) in all { self.debris.blast(&[dsf::debris::Blast { event: dsf::effects::GLASS, at, to, go: vel }], &*self.world); if let Some(s) = &self.sound { s.glass(at); } } }
    /// Blows between the player's car and the others
    fn touch(&mut self) {
        let hard = if self.ram.now == boost::Now::Throw { boost::HARDER } else { 1. }; let c = &mut self.car; let reach = c.hi[2] - c.lo[2] + 8.; for o in &mut self.traffic.cars { if (o.pos[0] - c.pos[0]).abs() > reach || (o.pos[2] - c.pos[2]).abs() > reach { continue; } if self.kinds[o.model].0 == traffic::RAMP && traffic::Deck::of(o, self.kinds[o.model].1.hub_y).carries(&c.under()) { continue; } if let Some((at, j, fast)) = c.bump(&o.hull(), o.pos[1] + 0.2, o.pos[1] + o.size.hi[1] - o.size.lo[1], o.vel(), o.size.mass) { if self.loud[5] > 0. && (traffic::MODELS.len()..traffic::FIXED).contains(&o.model) { self.met.push((o.id, len(j), at, o.vel())); } if fast > 0.3 {
            if let Some(missions) = &mut self.missions {
                let script_id = mission_world::mission_car_id(o.id).unwrap_or(0);
                let side = match dot(sub(at, c.pos), c.z) {
                    x if x > 1. => "Front", x if x < -1. => "Behind", _ => "Side",
                };
                let stage = mission_ram_stage(self.ram.now);
                let hit = missions.abilities(self.boost.on, stage, self.ram.charge, self.boost.points)
                    .and_then(|_| missions.collision(o.id, script_id, self.kinds[o.model].0, len(j), side));
                if let Err(e) = hit {
                    dsf::log::note(&format!("Mission collision: {e}"));
                }
            }
        }
        if fast > 0.05 { o.push(at, j); o.hurt(at, norm(j), fast * hard * c.mass / (c.mass + o.size.mass), true); } if fast > 0.8 { self.scripts.tell("hit", vec![("force", fast.into()), ("car", true.into())]); self.smoke.strike(at, len(j), c.vel, c.under_wheels()); self.debris.crash(len(j), at, c.vel, c.under_wheels()); self.past.hits.push(Hit { at, how: len(j), car: true, prop: 0, which: dsf::props::NOTHING }); if let Some(s) = &self.sound { s.hit(at, len(j), true, 0); if len(c.vel) > 5. && !o.led { s.horn(o.id, sound::Why::Hit); } } } } }
    }
    /// Car and camera are calculated every 1/120 s while the screen refreshes at its own pace. What is drawn is a moment between the last two steps,
    /// the same one for both (up to 8 ms late). Otherwise at 144 Hz the car jumped by several cm and left a double image.
    fn restart(&mut self) { self.stunts.forget(); self.screen.cut(); self.begin(); }
    /// The same for the car alone: the picture goes on
    fn begin(&mut self) { self.painter.cut(); self.chase = Chase::new(&self.car); self.half = false; self.rest = 0.; self.shots = [snap(&self.car, &self.damage), snap(&self.car, &self.damage)]; }
    fn respawn(&mut self) -> Res<()> { let p = &self.places[self.place]; let (at, heading) = (p.at, p.heading); self.put(at, heading) }
    fn put(&mut self, at: V3, heading: f64) -> Res<()> { self.above = None; self.screen.roll = 0.; self.hub_at(None); self.car.place(&*self.world, at, heading); self.damage.repair(); (self.boost, self.ram) = (Boost::of(self.boost.level), Ram::default()); self.city.settle(self.car.pos, 300.)?; self.restart(); self.smoke.clear(); self.debris.clear(); self.marks.clear(); self.litter.clear(); self.model.dust = 0.12; (self.model.snow, self.model.drops) = (-1., -1.); self.look = Default::default(); self.crowd(); self.past.forget(); Ok(()) }
    fn flip(&mut self) { self.car.flip(&*self.world); self.damage.repair(); (self.boost, self.ram) = (Boost::of(self.boost.level), Ram::default()); self.restart(); }
    fn dress(&mut self, c: &Car, paint: usize) -> Res<()> { self.finer = None; self.model = Model::load(c, self.large)?; self.city.set_car(&self.model.entries()); self.model.paint = paint; Ok(()) }
    /// The larger textures of the city and the car, or those of the game. all: wait until they are there
    fn textures(&mut self, all: bool) -> Res<()> { let on = self.screen.look.large; if on != self.large { self.large = on; let c = self.garage.load(self.id, self.body)?; self.dress(&c, self.model.paint)?; } if let Some(f) = &mut self.finer { if f.step(&mut self.model, all)? { self.finer = None; self.city.set_car(&self.model.entries()); } } self.city.larger(on, all) }
    fn choose(&mut self, id: u32, body: usize) -> Res<()> {
        let c = self.garage.load(id, body)?; self.change(id, body, &c, c.seat())
    }
    /// The same with a car that is read already
    fn change(&mut self, id: u32, body: usize, c: &Car, seat: Option<Seat>) -> Res<()> {
        self.ashore(); self.drive = c.drive.clone(); let paint = if id == self.id { self.model.paint } else { dsf::cars::first_paint(id, c.paints.len()) }; self.dress(c, paint)?; self.body = body; let (at, heading) = (self.car.pos, self.car.heading()); self.car = Vehicle::new(&c.drive, &*self.world); self.damage = Damage::new(&c.panels, &c.drive); self.seat = seat; self.id = id; self.wail = None; self.car.place(&*self.world, at, heading); self.restart(); self.past.forget(); Ok(())
    }
    fn step(&mut self, mut input: Input) {
        let mut arrival = None;
        let mut scripted = None;
        let telemetry = self.missions.as_ref().filter(|m| m.active.is_some()).map(|_| self.dare_telemetry());
        let mut mission_notice = None;
        let mut abilities_allowed = (true, true);
        let mut mission_damage_disabled = false;
        let mut damage_state = (false, 0., 0.025);
        if let Some(missions) = &mut self.missions {
            if missions.active.is_some() {
                let result = (|| -> Result<Option<String>, String> {
                    missions.input(input)?;
                    let ram_stage = mission_ram_stage(self.ram.now);
                    missions.abilities(self.boost.on, ram_stage, self.ram.charge, self.boost.points)?;
                    abilities_allowed = missions.abilities_allowed()?;
                    if let Some(telemetry) = telemetry { missions.dare_telemetry(telemetry)?; }
                    let name = missions.step(STEP, self.car.pos, self.car.heading().to_radians(),
                        self.car.speed(), self.damage.total)?;
                    damage_state = missions.damage_state()?;
                    mission_damage_disabled = damage_state.0;
                    mission_notice = missions.take_notice()?;
                    if mission_notice.is_some() {
                        if let Err(e) = missions.save_profile() { dsf::log::note(&e); }
                    }
                    if missions.ticked() { scripted = Some(missions.vehicles()?); }
                    Ok(name)
                })();
                match result {
                    Ok(Some(name)) => {
                        self.toast = (name, 5.);
                        match missions.spawn() {
                            Ok(spawn) => arrival = spawn,
                            Err(e) => dsf::log::note(&format!("Mission spawn: {e}")),
                        }
                    }
                    Ok(None) => (),
                    Err(e) => {
                        dsf::log::note(&format!("Mission stopped: {e}"));
                        self.toast = ("Mission stopped. See log for details.".into(), 8.);
                        scripted = Some(Vec::new());
                        self.missions = None;
                    }
                }
            }
        }
        if self.missions.as_ref().is_some_and(|m| m.active.is_none()) {
            self.missions = None;
            scripted = Some(Vec::new());
        }
        if let Some(notice) = mission_notice { self.toast = (notice, 5.); }
        input.boost &= abilities_allowed.0;
        input.ram &= abilities_allowed.1;
        self.damage.set_scale(damage_state.2);
        self.damage.scripted(damage_state.1);
        if let Some((position, heading, model)) = arrival {
            let result = (|| -> Res<()> {
                if model != self.id { self.choose(model, 0)?; }
                self.put(position, heading.to_degrees())
            })();
            if let Err(e) = result { dsf::log::note(&format!("Mission spawn: {e}")); }
        }
        if let Some(vehicles) = scripted {
            let damage = self.sync_mission_vehicles(&vehicles);
            if let Some(missions) = &mut self.missions {
                for (id, amount) in damage {
                    if let Err(e) = missions.vehicle_damage(id, amount) {
                        dsf::log::note(&format!("Mission vehicle damage: {e}"));
                    }
                }
            }
        }
        let whole = self.damage.total < 1.; let air = if self.car.down == 0 { Some(len(self.car.vel) * STEP) } else { None }; self.car.worn = self.damage.total;
        let able = whole && self.car.afloat <= 0.; let points = self.boost.points; input.boost = self.boost.step(input.boost, able && !self.ram.busy(), self.car.speed() > -0.5, air, STEP); if self.ram.busy() { self.boost.points = points; } // the bar does not fill while the ram is at work
        self.ram.step(input.ram, able && !self.boost.on, &mut self.boost, &mut self.car, STEP);
        for (at, how, kind) in self.props.step(&*self.world, STEP) { if let Some(s) = &self.sound { s.hit(at, how, false, kind); } } let b = &mut self.blink; if b.0 != 0 { b.1 += STEP * 1.45; if b.0 != 2 && wrap((self.car.heading() - b.2) * RAD).abs() > 0.8 && self.car.steer.abs() < 0.06 { *b = (0, 0., 0.); } } if (traffic::flash(self.blink.0, self.blink.1) & 6 != 0) != self.lit { self.lit = !self.lit; if let Some(s) = &self.sound { s.tick(self.lit); } } // goes out by itself after the turn
        let on = input.brake > 0. && dot(self.car.vel, self.car.z) > 0.5; self.brake = mix(self.brake, on as u32 as f64, STEP * 25.);
        let rough = match (self.screen.look.rich, self.screen.look.rain, self.screen.look.storm) { (true, _, true) => 2.3, (true, true, _) => 1.35, _ => 1. }; self.car.rough += (rough - self.car.rough) * STEP * 0.4;
        let near = self.car.pos; let all: Vec<_> = self.traffic.cars.iter().filter(|c| self.kinds[c.model].0 == traffic::RAMP && len(sub(c.pos, near)) < 20.).map(|c| traffic::Deck::of(c, self.kinds[c.model].1.hub_y)).collect();
        if all.is_empty() { self.car.step(&*self.world, input); } else { self.car.step(&traffic::Decks { land: &*self.world, all }, input); } self.bang(); self.touch(); self.pursue(); self.feat();
        // the water of a broken hydrant lifts whatever stands on it: up to nearly the weight of a car, ours
        for (at, _) in self.props.jets() { let c = &mut self.car; let d = sub(at, c.pos); let far = d[0].hypot(d[2]); if far > 3.2 || d[1].abs() > 2.5 { continue; } let (a, b) = (dot(d, c.x), dot(d, c.z)); let (l, h) = (c.lo, c.hi); if a < l[0] - 0.3 || a > h[0] + 0.3 || b < l[2] - 0.3 || b > h[2] + 0.3 { continue; } let push = [0., 11500. * STEP, 0.]; c.vel = add(c.vel, push, 1. / c.mass); let turn = c.inv_inertia(cross([d[0], 0., d[2]], push)); c.ang = add(c.ang, turn, 1.); } for (at, how, kind, which) in self.props.car(&mut self.car, self.beyond.on(dsf::beyond::HEAVY)) { if self.past.hits.len() < 64 { self.past.hits.push(Hit { at, how, car: true, prop: kind, which }); } self.jolt = self.jolt.max(clamp(how / 9000., 0.1, 0.45)); self.debris.blast(&self.props.blasts(which, self.car.vel, self.car.mass), &*self.world); if let Some(s) = &self.sound { s.hit(at, how, true, kind); } } if self.ram.now == boost::Now::Throw || self.unhurt > 0. || mission_damage_disabled { self.car.blows.clear(); } self.unhurt -= STEP; self.damage.step(&self.car, &*self.world); let burst = self.damage.bursts(&damage::Body::of(&self.car)); self.panes(burst, self.car.vel); if whole && self.damage.total >= 1. { self.toast = ("The car is a wreck: repair it in the menu, or take another one".into(), 6.); } self.half = !self.half; if self.half { self.chase.step(&self.car, self.ram.shown()); self.car.knock = [0.; 3]; self.shots.swap(0, 1); self.shots[1] = snap(&self.car, &self.damage); }
        if let Some(t) = &mut self.tape { if t.step(self.id, &self.car, input).is_err() { self.tape = None; } } // no room on the disk: stop recording, not the game
    }
    /// Money for driving well: stunts.rs. Only for the player at the wheel, in a car that still drives
    fn feat(&mut self) {
        if self.above.is_some() || self.fly.is_some() || self.studio.is_some() || self.damage.total >= 1. || self.car.afloat > 0. { if !self.stunts.lines.is_empty() { self.stunts.forget(); if let Some(s) = &self.sound { s.ui(sound::COUNT[1]); } } return; }
        let c = &self.car; let push = c.blows.iter().fold(0f64, |m, b| m.max(b.2 * c.mass)); self.stunts.crash(push);
        for h in self.stunts.step(c, &self.traffic.cars, self.boost.on, STEP) { let Some(s) = &self.sound else { continue }; use dsf::stunts::Heard as H; s.ui(match h { H::Count => sound::COUNT[0], H::Stop => sound::COUNT[1], H::Passed => sound::PASSED, H::Beside(id) => { let own = self.roads.as_ref().is_none_or(|r| traffic::own_side(r, c.pos, c.z)); s.horn(id, if own { sound::Why::Passed } else { sound::Why::Wrong }); continue } }); }
    }
    /// Hits of the last step, for the sound. The push: the mass that a corner of the car puts against the wall, about half of it, times the speed
    /// Smoke from the exhausts of every car near enough, the player's and the others'
    fn exhausts(&mut self, eye: V3, dt: f64) {
        self.smoke.drift(dt); if dt <= 0. { return; } let turn = |a: [V3; 3], v: V3| add(add(mulk(a[0], v[0]), a[1], v[1]), a[2], v[2]);
        if self.damage.total < 1. && self.car.afloat <= 0. { let c = &self.car; let all: Vec<_> = self.drive.pipes.iter().map(|(p, d)| (c.world(add(*p, c.com, -1.)), turn([c.x, c.y, c.z], *d))).collect(); self.smoke.exhaust(0, &all, len(c.vel), dt); }
        for c in self.traffic.cars.iter().filter(|c| !c.dead && len(sub(c.pos, eye)) < dsf::smoke::SEEN) { let Some((d, _)) = self.makes.get(c.model) else { continue }; let a = [c.x, c.y, c.z]; let at = add(c.pos, c.y, c.size.wheel - d.hub_y); let all: Vec<_> = d.pipes.iter().map(|(p, d)| (add(at, turn(a, *p), 1.), turn(a, *d))).collect(); self.smoke.exhaust(c.id, &all, c.speed, dt); }
    }
    fn bang(&mut self) { for b in self.car.blows.iter().filter(|b| b.2 > 0.8) { self.scripts.tell("hit", vec![("force", b.2.into()), ("car", false.into())]); self.jolt = self.jolt.max(clamp(b.2 / 9., 0.15, 1.)); let h = Hit { at: self.car.world(add(b.0, self.car.com, -1.)), how: b.2 * self.car.mass * 0.5, car: false, prop: 0, which: dsf::props::NOTHING }; if self.past.hits.len() < 64 { self.past.hits.push(h); } if self.car.afloat <= 0. { self.smoke.strike(h.at, h.how, self.car.vel, self.car.under_wheels()); self.debris.crash(h.how, h.at, self.car.vel, self.car.under_wheels()); } if let Some(s) = &self.sound { s.hit(h.at, h.how, false, 0); } } }
    /// Snow and rain gather on the car while it stands in the open, and the wind of driving takes them off again. How fast is ours
    fn fall(&mut self, dt: f64) {
        let look = self.screen.look; let (snow, wet) = (look.snow, look.wet()); self.painter.fallen = [if snow { if look.blizzard() { 0.55 } else { 0.42 } } else { 0. }, if wet { 0.8 } else { 0. }];
        if self.model.snow < 0. || self.model.drops < 0. || self.studio.is_some() { (self.model.snow, self.model.drops) = (if snow { 0.5 } else { 0. }, if wet { 1. } else { 0. }); return; }
        if dt <= 0. { return; } let p = self.car.pos; let v = len(self.car.vel); let open = self.world.ground(p[0], p[2], p[1] + 40.).is_none_or(|g| g.h < p[1] + 3.); let m = &mut self.model; let sea = self.car.afloat > 0.;
        let more = if snow && open { if look.blizzard() { 0.034 } else { 0.015 } } else { 0. }; let less = if sea { 2. } else { (v - 5.).max(0.) * 0.0065 * m.snow + if snow { 0. } else { 0.02 } }; let was = m.snow; m.snow = clamp(m.snow + (more - less) * dt, 0., 1.2); let off = if sea { 0. } else { (v - 5.).max(0.) * 0.0065 * was };
        let more = if sea { 3. } else if wet && open { if look.storm { 0.5 } else { 0.25 } } else { 0. }; let less = 0.012 + (v - 4.).max(0.) * 0.007 * m.drops; let drip = (v - 4.).max(0.) * m.drops; m.drops = clamp(m.drops + (more - less) * dt, 0., 1.);
        if off > 0.004 { self.smoke.shed(&self.car, (off * 900.).min(130.), true, dt); } else if drip > 1. { self.smoke.shed(&self.car, (drip * 2.5).min(60.), false, dt); }
    }
    /// Writes down what the music player does, when it has changed
    fn remember(&mut self) { let (Some(was), Some(s)) = (self.tuned, &self.sound) else { return }; let d = s.deck(); let now = (d.on, d.now, d.mixed); if !d.songs.is_empty() && now != was { data::keep_music(now); self.tuned = Some(now); } }
    /// Tells the sound where everything is now
    fn listen(&mut self, (eye, at, _): (V3, V3, f64), dt: f64) {
        let Some(mut s) = self.sound.take() else { return }; s.know(&self.garage, self.id); let still = self.frozen || self.menu.open; let go = if dt > 0. { mulk(sub(eye, self.ear), 1. / dt) } else { [0.; 3] }; self.ear = eye; let out = self.fly.is_some() || self.above.is_some() || self.around.is_some() || self.view.is_some();
        let ears = Ears { at: eye, ahead: norm(sub(at, eye)), vel: if len(go) > 120. { [0.; 3] } else { go }, inside: if out { 0 } else { [0, 1, 2, 1][self.camera] } };
        let mut all = vec![(1, Motion::of(self.id, &self.car, &self.damage))]; let mut near: Vec<&traffic::Other> = self.traffic.cars.iter().filter(|c| len(sub(c.pos, eye)) < 70.).collect(); near.sort_by(|a, b| len(sub(a.pos, eye)).total_cmp(&len(sub(b.pos, eye)))); for c in near.into_iter().take(6) { let (id, _, [idle, top], _, _) = &self.kinds[c.model]; s.know(&self.garage, *id); if c.horn { s.horn(c.id, sound::Why::Waits); }
                if let Some(e) = self.stage.troupe.find(c.id) { all.push((c.id, Motion::of(*id, &e.car, &e.damage))); continue; }
                let gear = (c.speed / 8.).floor(); let part = clamp((c.speed - gear * 8.) / 8. * 0.45 + if gear > 0. { 0.2 } else { 0. }, 0., 0.7); all.push((c.id, Motion { model: *id, at: c.pos, vel: c.vel(), ahead: c.z, nose: c.size.hi[2] * 0.7, tail: c.size.lo[2] * 0.95, rpm: (idle + (top - idle) * part) as f32, idle: *idle as f32, top: *top as f32, gas: c.gas as f32, speed: c.speed as f32, fastest: 60., gear: gear as i32 + 1, slip: if c.loose() && c.speed > 1. { [[2. * c.speed as f32, 0., 0.]; 2] } else { [[0.; 3]; 2] }, press: [0.; 2], ground: [5; 2], damage: 0., rub: 0. })); } s.now(ears, all, still); if let Some(w) = self.walkers.as_mut().filter(|_| !still) { for (who, at, e) in w.cries.drain(..) { s.cry(who, at, e); } }
        let look = self.screen.look; let dull = self.above.as_ref().map_or(0., |a| a.shift.dull()); s.dull(dull); s.aloft(self.above.as_ref().filter(|a| a.shift.stage != dsf::shift::Stage::Down).map(|a| a.shift.air())); s.rush(if still { 0. } else { self.car.boost.min(1.).max(match self.ram.now { boost::Now::Charge => 0.7 * self.ram.charge, boost::Now::Throw => 1., _ => 0. }) }); s.gale(if still { 0. } else if look.blizzard() { 1. } else if look.storm { 0.3 } else { 0. }); s.water(self.props.jets().map(|j| j.0).filter(|p| len(sub(*p, eye)) < 90.).collect()); s.rain(if !look.wet() || still { 0. } else if look.storm { 1. } else { 0.55 }); if let Some(far) = self.screen.storm.heard.take() { s.thunder(far); } self.sound = Some(s);
    }
    fn between(&self) -> Pose {
        if let Some(p) = &self.pose { return p.clone(); }
        let part = clamp((self.rest + if self.half { 0. } else { STEP }) / (2. * STEP), 0., 1.); let [a, b] = &self.shots; let axis = |p, q| norm(ease(p, q, part));
        Pose { part, pos: ease(a.pos, b.pos, part), x: axis(a.x, b.x), y: axis(a.y, b.y), z: axis(a.z, b.z), steer: mix(a.steer, b.steer, part), wheels: a.wheels.iter().zip(&b.wheels).map(|(p, q)| [0, 1, 2].map(|k| mix(p[k], q[k], part))).collect(),
            panels: a.panels.iter().zip(&b.panels).map(|(p, q)| p.between(q, part)).collect() }
    }
    /// Camera: eye, the point it looks at, vertical field of view in degrees
    fn watch(&mut self, s: &Pose) -> (V3, V3, f64) { let v = self.watch_car(s); if self.view.is_some() || self.fly.is_some() || self.around.is_some() { return v; } self.above.as_ref().map_or(v, |a| a.shift.seen(v)) }
    /// The seat of the driver, when the player looks out of his car through the driver's eyes
    fn cabin(&self) -> Option<Seat> { self.seat.filter(|_| self.camera == 3 && self.view.is_none() && self.fly.is_none() && self.above.is_none() && self.around.is_none()) }
    fn watch_car(&mut self, s: &Pose) -> (V3, V3, f64) {
        if let Some(v) = self.view { return v; } self.tip = 0.; if let Some(f) = &self.fly { return (f.eye, add(f.eye, f.dir(), 1.), f.fov); }
        if let Some(a) = self.around { // the car stands right of the middle, because the menu is on the left
            let (lo, hi) = (self.car.lo, self.car.hi); let long = (hi[2] - lo[2]).max(3.5); let base = add(s.pos, [0., 1., 0.], 0.25 * (hi[1] - lo[1])); let out = [a.sin(), 0.22, a.cos()]; let eye = self.clear(base, out, long * 1.45 + 0.6); let dir = norm(sub(base, eye)); return (eye, add(base, norm([dir[2], 0., -dir[0]]), long * 0.42), 38.);
        }
        let c = &self.car; let (yaw, back, narrow) = (self.look.yaw(), self.look.back, self.look.narrow());
        let tall = |deg: f64| 2. * ((deg * RAD / 2.).tan() * 9. / 16.).atan() / RAD; let p = |i| c.p(i);
        if let Some(q) = self.cabin() { // the driver's eyes: p430-p442, back p451-p457; in the game's numbers ahead is below 0 (0x88DF80, 0x5B77E0, 0x5B8350, 0x5B6420)
            let to = |v: V3| c_at(s, c.com, v); if back { let (eye, at) = (to([p(451), p(452), -p(453)]), to([p(454), p(455), -p(456)])); let (_, dir, up) = self.chase.head(c, s.part, norm(sub(at, eye)), 0., Some(s.y)); self.tip = dsf::camera::leaning(dir, up); return (eye, add(eye, dir, 1.), tall(p(457))); }
            let (angle, ahead) = self.chase.eyes(c, s.part, yaw, narrow); let yaw = yaw * if yaw < 0. { p(584) } else { p(458) } / 90.; let at = [q.rim.mid[0] - p(430), p(431), -p(432)]; let eye = add(to(at), s.z, ahead);
            let tilt = (p(434) - at[1]).atan2(p(435).abs()); let dir = norm(add(s.z, s.y, tilt.tan()));
            let (off, dir, up) = self.chase.head(c, s.part, dir, yaw, None); let eye = add(add(add(eye, s.x, off[0]), s.y, off[1]), s.z, off[2]); self.tip = dsf::camera::leaning(dir, up); return (eye, add(eye, dir, 1.), tall(angle));
        }
        if self.camera > 0 && self.camera < 3 { // bonnet: p535-p537, bumper: p327-p329; height above the road + 0.30 m (measured in driversf-forza, research/cockpit.md); the bumper: from the box that the car collides with, less when the front is pushed in (0x5B51C0)
            let hood = self.camera == 1; let i = match (hood, back) { (true, true) => 545, (true, false) => 535, _ => 327 }; /* back: the bonnet has a place of its own, the bumper the same one at the other end (0x5CCEA0, 0x5B51C0) */
            let l = [p(i), p(i + 1) + 0.3 + self.model.hub_y - p(360), match (hood, back) { (true, _) => p(i + 2), (_, true) => c.shell.0[2] + 2. * c.com[2] - p(i + 2), _ => c.shell.1[2] + c.com[2] + p(i + 2) - self.damage.front(0.) * p(492) }]; let (angle, up, shake) = self.chase.on_car(c, hood, back, s.part); let (sway, more) = if hood { self.chase.sways(c, s.part) } else { ([0.; 3], 0.) }; let (tilt, angle) = if back { (up * RAD, angle) } else { (up * RAD * narrow, angle * narrow) }; let yaw = if back { PI } else { yaw };
            let eye = add(add(add(s.pos, s.x, l[0] - c.com[0] + shake[0] + sway[0]), s.y, l[1] - c.com[1] + shake[1] + sway[1]), s.z, l[2] - c.com[2] + sway[2]);
            let dir = norm(add(add(mulk(s.z, yaw.cos()), s.x, yaw.sin()), s.y, tilt.tan())); let eye = if hood || back { eye } else { add(eye, dir, -0.3 * (1. - narrow) / 0.4) }; let flat = norm(add(s.y, dir, -dot(s.y, dir))); let up = add(mulk(flat, more.cos()), cross(dir, flat), if back { more.sin() } else { -more.sin() }); self.tip = dsf::camera::leaning(dir, up); return (eye, add(eye, dir, 1.), tall(angle));
        }
        let g = self.chase.view(c, s.part, yaw, clamp(self.look.over(), -0.2, 1.2)); let (base, line) = (add(s.pos, g.base, 1.), sub(g.eye, g.base)); let far = len(line);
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
    /// The middle of the headset's room: the eyes of the driver, who turns with his car, or else the place of the ordinary camera, level
    fn room(&mut self, s: &Pose, (eye, at, _): (V3, V3, f64)) -> Base {
        let free = self.behind || self.view.is_some() || self.fly.is_some() || self.above.is_some() || self.around.is_some(); let seat = self.seat.filter(|_| !free); self.painter.within = seat.is_some();
        let (Some(q), Some(m)) = (seat, self.model.poses(&self.car, s).first().copied()) else { return Base::level(eye, sub(at, eye)) };
        let p = [q.at[0], (q.at[1] + 0.70).min(q.roof - 0.12), q.at[2] + 0.04]; let col = |k: usize| norm([m[k * 4], m[k * 4 + 1], m[k * 4 + 2]]); Base { at: [0, 1, 2].map(|k| m[k] * p[0] + m[k + 4] * p[1] + m[k + 8] * p[2] + m[k + 12]), x: mulk(col(0), -1.), y: col(1), z: mulk(col(2), -1.) }
    }
    /// One picture for each eye, and the sheet. (w, h): the window
    fn worn(&mut self, x: &mut Headset, eyes: [Eye; 2], dt: f64, shift: [f64; 2], (w, h): (i32, i32)) -> Res<()> {
        self.screen.look = self.looks.style().worn(); (self.vr, self.camera) = (true, 0); let (w, h) = (w.max(640) as u32, h.max(360) as u32); self.screen.sheets(w, h)?; x.sheet(w, h)?; self.eyes = Some(eyes);
        for i in 0..2 { self.screen.resize(x.size.0 as i32, x.size.1 as i32)?; self.draw(dt, shift)?; x.take(i, self.screen.out())?; self.screen.swap(); self.painter.swap(); } if let Some([s, _]) = &self.screen.sheets { x.take(2, s)?; } Ok(())
    }
    /// Where the sheet hangs. Above the city its signs have to lie over the cars they mean, so there it is exactly the picture of the ordinary camera, far away
    fn hung(&self) -> Sheet { let (w, h) = self.screen.desk(); let part = w as f64 / h as f64; let (eye, at, fov) = self.held; if self.above.is_some() && !self.menu.open { let tall = (fov * RAD / 2.).tan(); return Sheet { far: 30., wide: tall * part, tall, dir: self.base.inward(norm(sub(at, eye))) }; } let tall = 0.36; Sheet { far: 2., wide: tall * part, tall, dir: [0., -0.06, -1.] } }
    fn plain(&mut self) { if self.eyes.take().is_some() { self.screen.single(); self.painter.within = false; self.screen.look = self.looks.style(); } }
    fn draw(&mut self, dt: f64, shift: [f64; 2]) -> Res<()> {
        let second = self.screen.second; let whole = dt; let dt = if second { 0. } else { dt }; /* the second eye sees the same moment */ let s = self.between(); if !second { let was = self.held; self.held = self.watch(&s); self.halfway = (ease(was.0, self.held.0, 0.5), ease(was.1, self.held.1, 0.5), (was.2 + self.held.2) / 2.); if self.above.is_none() && self.photo.is_none() { self.screen.roll = self.stage.optics.map_or(-self.tip, |o| o.roll); } if self.eyes.is_some() { self.base = self.room(&s, self.held); } else { self.painter.within = self.cabin().is_some(); } }
        const CLOSE: f64 = 0.08; let worn = self.eyes.map(|e| self.base.camera(&e[second as usize], CLOSE)); let (eye, at, fov) = worn.as_ref().map_or(self.held, |c| (c.eye, add(c.eye, cross(c.up, c.right), 1.), self.held.2)); if !second { self.listen((eye, at, fov), dt); } let dir = norm(sub(at, eye)); self.sight = (eye, dir); let (w, h) = self.screen.desk(); let cell = self.city.light_at(s.pos);
        gpu().mark("before"); self.textures(false)?; self.model.dent(&self.damage.parts, self.damage.wide())?;
        { let cars = &self.traffic.cars; let gone: Vec<u64> = self.twins.keys().filter(|k| !cars.iter().any(|c| c.id == **k && !c.parts.is_empty())).copied().collect(); for k in gone { self.twins.remove(&k); for s in self.slots.iter_mut() { if *s == k { *s = 0; } } }
          for c in cars.iter().filter(|c| !c.parts.is_empty()) { if !self.twins.contains_key(&c.id) { self.twins.insert(c.id, self.kinds[c.model].1.twin()?); for s in self.slots.iter_mut() { if *s == c.id { *s = 0; } } } if let Some(m) = self.twins.get_mut(&c.id) { m.dent(&c.parts, c.wide())?; } } } let near = self.near(eye, s.pos); self.city.stream(near)?; for i in &self.city.fresh { self.props.whole(*i); } for i in self.city.hold(near) { if self.studio.is_none() { self.props.stand(i); } } let moved = self.props.moved(); self.city.shove(&moved, self.props.spots())?; self.city.fresh.clear(); self.hud.ready(&self.media, self.id, w, h)?; self.menu.ready((w, h))?; self.menu.badges(&self.media, (w, h), false)?; let pace = self.pace(); let time = if self.frozen { 0. } else { dt * pace }; self.smoke.step(&self.car, time); self.debris.step(time, self.held.0); self.smoke.spray(&self.car, self.screen.look.grey(), time); self.fall(time); if self.studio.is_none() { self.smoke.fumes(&self.car, self.damage.total, time); } self.exhausts(eye, time); let mut jets: Vec<_> = self.props.jets().filter(|j| len(sub(j.0, eye)) < 160.).collect(); jets.sort_by(|a, b| len(sub(a.0, eye)).total_cmp(&len(sub(b.0, eye)))); for (at, age) in jets.into_iter().take(3) { self.smoke.jet(at, age, time); } let (wet, snow) = (self.screen.look.grey(), self.screen.look.snow); if snow != self.snowy { self.snowy = snow; self.marks.clear(); } if time > 0. && (snow || !wet) { self.marks.wheels(0, &self.car, snow); for c in self.traffic.cars.iter().filter(|c| c.id < troupe::FIRST) { self.marks.slide(&*self.world, c); } } self.play_tyres(time, snow, time > 0. && (snow || !wet)); if self.screen.rich() { let mut near = vec![(self.car.pos, self.car.vel)]; near.extend(self.traffic.cars.iter().filter(|c| len(sub(c.pos, eye)) < 50.).map(|c| (c.pos, c.vel()))); self.litter.step(&*self.world, eye, norm(sub(at, eye)), &near, wet, time); let off = self.car.wheels.iter().filter(|w| w.touch && w.ground.is_some_and(|g| g.kind != 5)).count() as f64 / 4.; self.model.dust = clamp(self.model.dust + time * (self.car.speed().abs().min(25.) * 0.0011 * off - if wet { 0.01 } else { 0. }), 0.04, 1.); } gpu().mark("new things");
        let mut eye = eye; if worn.is_none() && eye[1] < 4. && eye[1] > -8. && self.screen.rich() && self.world.wet(eye[0], eye[2]) { eye[1] = eye[1].max(dsf::water::height(eye[0], eye[2], self.car.time, self.car.rough) + 0.45); } // never under water
        let marks = self.marks(); let cam = match worn { Some(c) => self.screen.begin_with(c, CLOSE), None => self.screen.begin(eye, at, fov * RAD) }; let card = self.card(&cam); let still = dot(self.car.vel, self.car.vel) < 0.1; let q = &mut self.screen.f; q.fog = render::FOGS[self.screen.look.fog].1; q.set[1][0] = if still { 3. } else { self.brake as f32 * 3. }; /* in the game a standing car keeps its brake lights on */ q.set[1][2] = (self.car.gear < 0) as u8 as f32; let c = &self.car; let mid = add(s.pos, s.z, (c.lo[2] + c.hi[2]) / 2.); let flat = norm([s.z[0], 0., s.z[2]]); let f32_ = |v: [f64; 4]| v.map(|x| x as f32); let seed = q.car_at[3]; q.car_at = f32_([mid[0], mid[1], mid[2], 0.]); q.car_at[3] = seed; q.car_fwd = f32_([flat[0], flat[2], (c.hi[2] - c.lo[2]) / 2., (c.hi[0] - c.lo[0]) / 2.]); let go = if dt > 0. { sub(s.pos, self.was) } else { [0.; 3] }; let go = if len(go) > 30. { [0.; 3] } else { go }; if !second { self.went = f32_([go[0], go[1], go[2], s.z[1]]); } q.car_go = self.went; self.was = s.pos;
        q.sea = f32_([c.time + self.rest, c.rough, if c.afloat > 0. { 1. + clamp((c.y[1] - 0.8) / 0.15, 0., 1.) } else { 0. }, c.speed()]); q.wet = self.wet.tex; (q.pick, q.ring) = marks; self.city.fill(q); self.painter.blink = traffic::word(traffic::flash(self.blink.0, self.blink.1), self.wail); self.painter.calm = self.screen.look.twice; self.painter.fill(q, &self.model, &self.car, &s, &cam, cell); self.slots.resize(dsf::city::CROWD, 0); for k in self.slots.iter_mut() { if *k != 0 && !self.traffic.cars.iter().any(|c| c.id == *k) && !self.walkers.iter().flat_map(|w| &w.all).any(|w| w.id == *k) && !self.sitting.contains(k) { *k = 0; } } let rest = if self.frozen { 0. } else { self.traffic.rest() };
        let mut all = vec![]; let mut whose: Vec<Option<usize>> = vec![None; dsf::city::CROWD]; let mut dented = vec![None; dsf::city::CROWD]; for c in &self.traffic.cars { let model = self.twins.get(&c.id).unwrap_or(&self.kinds[c.model].1); let k = match self.slots.iter().position(|k| *k == c.id) { Some(k) => k, None => { let Some(k) = self.slots.iter().position(|k| *k == 0) else { continue }; self.slots[k] = c.id; self.city.set_other(k, &model.entries()); k } }; whose[k] = Some(c.model); dented[k] = Some(c.id); let loose: Vec<_> = c.parts.iter().map(|p| p.place()).collect(); let pos = add(c.pos, c.vel(), rest); all.push(dsf::carmodel::Stands { who: c.id, k, model, paint: c.paint, places: match self.stage.troupe.find(c.id) { Some(e) => model.poses(&e.car, &e.pose), None => model.plain(pos, [c.x, c.y, c.z], c.steer, c.spin + c.speed * rest / c.size.wheel, c.size.wheel, &loose) }, mid: pos, brake: if c.brake { 3. } else { 0. }, back: c.lamps(self.traffic.time()), cell: self.city.light_at(add(pos, [0., 0.5, 0.], 1.)) }); }
        // drivers, where one can look into the car. Who sits in which car stays the same
        self.sitting.clear(); if !self.folk.is_empty() {
            let mut cabs: Vec<(u64, M4, Seat, f64, V3)> = all.iter().filter(|s| len(sub(s.mid, eye)) < 40. && self.stage.troupe.find(s.who).is_none_or(|e| e.driver || e.track.is_some())).filter_map(|s| { let c = self.traffic.cars.iter().find(|c| c.id == s.who)?; Some((s.who, s.places[0], self.kinds[c.model].3?, c.steer, s.mid)) }).collect();
            if let (Some(seat), Some(m)) = (self.seat, self.painter.body()) { if !self.painter.within && (self.camera == 0 || self.fly.is_some() || self.above.is_some() || self.around.is_some()) { cabs.push((1, m, seat, s.steer * 2., s.pos)); } }
            // a cutscene says itself who sits where, and who is on foot
            for p in Game::posed(&self.stage, &self.folk, &self.story, &cabs, eye) { let model = &self.folk[p.look].1; let k = match self.slots.iter().position(|k| *k == p.id) { Some(k) => k, None => { let Some(k) = self.slots.iter().position(|k| *k == 0) else { continue }; self.slots[k] = p.id; self.city.set_other(k, &model.entries()); k } }; self.sitting.push(p.id); whose[k] = Some(1000 + p.look); all.push(dsf::carmodel::Stands { who: p.id, k, model, paint: 0, places: p.places, mid: p.mid, brake: 0., back: 0., cell: self.city.light_at(add(p.mid, [0., 0.5, 0.], 1.)) }); }
            for (who, body, seat, steer, mid) in cabs { if Game::crewed(&self.stage, who) { continue; } let id = 1 << 40 | who; let most = self.tanner.unwrap_or(self.folk.len()).max(1); let look = match self.tanner { Some(t) if who == 1 => t, _ => (who as usize * 7 + 3) % most }; let (figure, model) = &self.folk[look]; let k = match self.slots.iter().position(|k| *k == id) { Some(k) => k, None => { let Some(k) = self.slots.iter().position(|k| *k == 0) else { continue }; self.slots[k] = id; self.city.set_other(k, &model.entries()); k } }; self.sitting.push(id); whose[k] = Some(1000 + look); all.push(dsf::carmodel::Stands { who: id, k, model, paint: 0, places: people::sit(figure, &body, &seat, steer), mid, brake: 0., back: 0., cell: self.city.light_at(add(mid, [0., 0.5, 0.], 1.)) }); }
        }
        const OWN: usize = 1 << 20; if let Some((of, places, mid)) = card { let id = dsf::carmodel::CARD << 40 | of; let (m, model, paint) = match self.traffic.cars.iter().find(|c| c.id == of) { Some(c) => (c.model, self.twins.get(&c.id).unwrap_or(&self.kinds[c.model].1), c.paint), None => (OWN, &self.model, self.model.paint) };
            let k = self.slots.iter().position(|k| *k == id).or_else(|| { let k = self.slots.iter().position(|k| *k == 0)?; self.slots[k] = id; self.city.set_other(k, &model.entries()); Some(k) }); if let Some(k) = k { self.sitting.push(id); whose[k] = Some(m); dented[k] = Some(of); all.push(dsf::carmodel::Stands { who: id, k, model, paint, places, mid, brake: -1., back: 0., cell }); } }
        if let Some(crowd) = &self.walkers { for w in &crowd.all { let (figure, model) = &self.folk[w.look]; let k = match self.slots.iter().position(|k| *k == w.id) { Some(k) => k, None => { let Some(k) = self.slots.iter().position(|k| *k == 0) else { continue }; self.slots[k] = w.id; self.city.set_other(k, &model.entries()); k } }; whose[k] = Some(1000 + w.look); all.push(dsf::carmodel::Stands { who: w.id, k, model, paint: 0, places: people::stands(figure, w, crowd.time), mid: w.pos, brake: 0., back: 0., cell: self.city.light_at(add(w.pos, [0., 0.5, 0.], 1.)) }); } }
        { // lamps of the other cars and the lights at crossings
            if q.night > 0. { let mut near: Vec<_> = self.traffic.cars.iter().map(|c| (len(sub(c.pos, eye)), c)).filter(|c| c.0 < 160. && dot(sub(c.1.pos, eye), dir) > -45.).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); let l: Vec<f32> = near.iter().take(11).flat_map(|(_, c)| { let s = &c.size; let p = add(add(add(c.pos, c.vel(), rest), c.y, 0.62), c.z, (s.lo[2] + s.hi[2]) / 2.); [p[0], p[1], p[2], (s.hi[2] - s.lo[2]) / 2., c.z[0], c.z[1], c.z[2], c.brake as u8 as f64].map(|x| x as f32) }).collect(); q.others_n = l.len() as u32 / 8; if !l.is_empty() { q.others = gpu().put(gpu::bytes(&l)).2; } }
            if let Some(r) = &self.roads { let l = r.signs(eye, self.traffic.time()); q.signs_n = l.len() as u32 / 6; if !l.is_empty() { q.signs = gpu().put(gpu::bytes(&l)).2; } } }
        let rich = self.screen.rich(); let simple = self.screen.look.simple; self.painter.others(all, &cam, rich && !simple, self.screen.tall())?; self.painter.send(&mut self.screen.f); self.screen.near.clone_from(&self.painter.near); let (kinds, folk, twins) = (&self.kinds, &self.folk, &self.twins); let which = |k: usize| whose[k].map(|m| if m == OWN { &self.model } else if m >= 1000 { &folk[m - 1000].1 } else { dented[k].and_then(|id| twins.get(&id)).unwrap_or(&kinds[m].1) }); let piece = |k: usize| self.city.other(k); let (car, seen, rich) = (self.city.car(), self.camera != 2 || self.fly.is_some() || self.above.is_some() || self.around.is_some(), self.screen.rich());
        if self.screen.rays() { let mut all = vec![]; self.city.stand((!rich || simple).then_some(eye), &mut all); self.painter.stand(&self.model, car, rich, &mut all); self.painter.stand_others(&which, &piece, rich, (!rich || simple).then_some(eye), &mut all); self.screen.world(&all)?; } let suns = self.screen.suns()?; let f = self.screen.send(); if !second { self.screen.clouds(f); }
        if let Some(suns) = &suns { for (i, (sun, f)) in suns.iter().enumerate() { let v = self.city.sunlit(sun); let sifted = self.screen.cull.is_some(); if let Some(q) = &self.screen.cull { self.city.sift(q, &v, *f, dsf::cull::ALL); gpu().wait(); } self.screen.cast(i, || self.city.cast(sun, &v, *f, sifted)); self.screen.cast(i + 2, || self.painter.cast(&self.model, &which, &piece, *f)); } gpu().mark("shadows"); }
        let view = self.city.view(&cam); let cull = self.screen.cull.is_some(); if let Some(q) = &self.screen.cull { self.city.sift(q, &view, f, !0); gpu().wait(); }
        self.screen.solid(|| { if seen { self.painter.draw(&self.model, f, car, false, rich); } if cull { self.city.sifted(&view, f, false); } else { self.painter.draw_others(&which, f, &piece, false, rich, false); self.city.draw(&cam, f, false, true); } if let Some(w) = self.waves.as_ref().filter(|_| rich && self.sea.near(eye[0], eye[2], 700.)) { w.draw(f); } if rich { self.litter.draw(f, dsf::carmodel::LITTER); } },
            |q, hiz| { self.city.sift(q, &view, f, hiz); self.painter.sift(q, f, hiz); }, || { self.city.sifted(&view, f, true); self.painter.draw_others(&which, f, &piece, false, rich, true); }); self.screen.light(f);
        self.screen.over(|| { self.marks.draw(eye, f); if !rich { self.painter.draw_shadow(&*self.world, &self.car, &s, &cam, f, simple && !self.screen.rays()); self.painter.spots(&self.traffic.cars.iter().filter(|c| len(sub(c.pos, eye)) < 70.).map(|c| (add(c.pos, c.vel(), rest), [c.x, c.y, c.z], c.size)).collect::<Vec<_>>(), &cam, f); } if seen { self.painter.draw(&self.model, f, car, true, rich); } self.painter.draw_others(&which, f, &piece, true, rich, cull); self.city.draw(&cam, f, true, false); if self.screen.look.night() { self.city.glow(f); } self.smoke.draw(eye, f); self.debris.draw(eye, f); });
        self.screen.still(f); let sharp = self.above.as_ref().map_or(len(sub(eye, s.pos)), |a| mix(len(sub(eye, s.pos)), len(sub(eye, a.shift.spot)), a.shift.much())); let sharp = self.focus(eye, dir).or(self.stage.optics.filter(|o| o.wide > 0.).map(|o| o.sharp)).unwrap_or(sharp); self.screen.present(f, self.effects, shift, if self.photo.is_some() { 0. } else { whole }, sharp); if let Some(r) = self.rain.as_ref().filter(|_| self.screen.look.grey()) { self.screen.front(|| r.draw(f, if self.photo.is_some() { 0. } else { whole }, self.slow * pace, self.screen.look.sort())); } if let Some(i) = self.iris.as_mut().filter(|i| i.motion.seen() && self.eyes.is_none()) { self.screen.eye(i)?; } if let (Some(e), false) = (&self.eyes, second) { let [_, _, u, d] = e[0].edges; self.screen.monitor(u / (u - d)); } if self.eyes.is_none() { self.project()?; }
        // the music that has just changed shows for a few seconds
        self.hud.tab = self.controls.name(Action::Map) == "Tab"; self.hud.burning = self.boost.on || self.ram.now == boost::Now::Charge; /* the bar of the ram goes out when it is let go (0x7AB570 answers "stopped") */
        if !self.menu.open && self.photo.is_none() && self.studio.is_none() && !self.clean { let free = self.fly.is_none(); let (up, aimed) = (self.above.is_some(), self.aimed().filter(|_| free)); let whole = self.above.as_ref().filter(|a| free && a.shift.level == 3 && a.shift.stage == dsf::shift::Stage::Above).map(|a| { let (eye, at, _) = self.held; (a.shift.spot, eye[1], (eye[0] - at[0]).atan2(eye[2] - at[2])) }); self.hud.live(&self.media, dt, [free && (self.goals.card.is_none() || self.hud.hints()), free && !up], whole, aimed, (w, h), self.id, self.car.shown().abs(), [self.boost.points / self.boost.full(), 1. - self.damage.total], self.goals.card.as_ref())?; }
        let deck = self.sound.as_ref().map(|s| s.deck()); if let Some(d) = &deck { if (d.turn, d.on) != (self.tune.0, self.tune.1) { self.tune = (d.turn, d.on, 5.); } else if !self.menu.open { self.tune.2 -= dt; } }
        if self.feats.0 != dsf::lang::now() && !self.stunts.lines.is_empty() { let i = dsf::lang::now(); let all = data::need_game().and_then(|g| dsf::media::strings(&g, i)).unwrap_or_default(); self.feats = (i, dsf::stunts::TEXTS.iter().filter_map(|t| Some((*t, all.get(t)?.clone()))).collect()); }
        if !self.scripts.notes.is_empty() && !self.menu.open && self.photo.is_none() && self.studio.is_none() { self.screen.flat(|| { self.hud.bind(); self.menu.notes(&self.media.letters, (w, h), self.scripts.notes.values()); }); }
        let (menu, fly) = (self.menu.open, self.fly.is_some()); if let Some(q) = &self.photo { if !q.bare { let said = self.toast.1 > 0.; let text = if said { self.toast.0.clone() } else { self.photo_help() }; self.screen.flat(|| { self.hud.bind(); if menu { self.menu.draw(self, &self.media.letters, (w, h)); } if said || q.help && !menu { self.menu.hint(&self.media.letters, (w, h), &text); } }); } } else if self.studio.is_none() && (menu || !self.clean) { let sheet = if fly || self.view.is_some() { None } else { self.sheet(self.held) }; let signs = [self.held, self.halfway].map(|from| if menu || fly || self.view.is_some() { vec![] } else if self.above.is_some() { self.landmarks(from) } else { self.signs(from) }); let deep = self.screen.deep(); let spot = self.above.as_ref().map_or(s.pos, |a| a.shift.spot);
        if !menu { let shown = !self.clean && sheet.as_ref().map_or(!fly, |q| q.level < 3 && q.much > 0.5); self.hud.appear(shown, dt); }
        match &sheet { _ if menu => {} Some(q) => if q.level < 3 && q.much > 0.5 { self.hud.lay(w, h, spot, dir)?; }, None if !fly => self.hud.lay(w, h, s.pos, dir)?, None => {} }
        let mission_prompt = if !menu && !fly && !self.clean && self.photo.is_none()
            && self.studio.is_none() && self.above.is_none() && self.goals.card.is_none() {
            self.missions.as_mut().filter(|m| m.active.is_some()).and_then(|m| m.hud_text().ok().flatten())
        } else { None };
        self.screen.flats(|half| { self.hud.signs(w, h, &signs[half as usize], deep); if let (false, Some(q)) = (menu, &sheet) { if q.level < 3 && q.much > 0.5 { self.hud.dial(&self.media, &self.goals.got, w, h, spot, dir, dir); } if self.goals.card.is_none() { self.hud.left(w, h, self.boost.points / self.boost.full()); } let own = self.hud.zap(w, h, (q.level < 2 && q.pick.is_none()) as usize, q.much); self.hud.bind(); self.menu.above(&self.media, (w, h), q, !own); } else if !menu && !fly { self.hud.draw(&self.media, w, h, s.pos, dir, s.z, self.car.shown().abs(), traffic::flash(self.blink.0, self.blink.1), [self.boost.points / self.boost.full(), 1. - self.damage.total], self.car.hands, &self.goals.got, self.goals.card.is_some()); if let (true, Some(t)) = (self.hud.open == 0., self.pressing()) { self.hud.bind(); self.menu.order(&self.media.letters, (w, h), &t); } if let (Some(d), true) = (&deck, self.tune.2 > 0. && self.goals.card.is_none()) { if let Some(q) = d.songs.get(d.now) { self.hud.bind(); self.menu.tune(&self.media.letters, (w, h), q, d.on, [Action::Previous, Action::Song, Action::Next].map(|a| self.controls.name(a)), self.tune.2.min(1.)); } } } else { self.hud.bind(); if menu { self.menu.draw(self, &self.media.letters, (w, h)); } else { self.menu.hint(&self.media.letters, (w, h), &format!("Free camera    W A S D: move    C, Ctrl: up, down    mouse or arrows: look    wheel: speed    Shift: fast    Space: time    {}: back to the car", self.controls.name(Action::View))); } } if !menu && !fly { self.hud.bind(); for (at, a) in self.hud.keys(w, h, sheet.as_ref().is_none_or(|q| q.level < 3 && q.much > 0.5)).into_iter().zip([Action::Hint, Action::Map]) { if let Some(at) = at { self.menu.button(&self.media.letters, (w, h), &self.controls.name(a), at); } } if let Some((t, l, left)) = self.goals.card.as_ref().filter(|_| !self.hud.hints()) { self.menu.card(&self.media.letters, (w, h), t, l, if self.goals.held.is_some() { 1. } else { left.min(1.) }); } if self.goals.purse.1 > 0. { self.menu.purse(&self.media.letters, (w, h), self.goals.got.money, self.goals.purse.1.min(1.)); } if self.above.is_none() { self.menu.feats(&self.media.letters, (w, h), &self.stunts.lines, &self.feats.1); } } if let Some(ref prompt) = mission_prompt {
            self.hud.bind(); self.menu.card(&self.media.letters, (w, h), "Objective", prompt, 1.);
        } if self.toast.1 > 0. { self.hud.bind(); self.menu.hint(&self.media.letters, (w, h), &self.toast.0); } }); } if self.studio.is_some() { self.screen.flat(|| { self.hud.bind(); self.menu.time(self, &self.media.letters, (w, h)); if menu { self.menu.draw(self, &self.media.letters, (w, h)); } }); } if let Some((t, left)) = &self.words { self.screen.flat(|| { self.hud.bind(); self.menu.label(&self.media.letters, (w, h), t, *left); }); } Ok(())
    }
    /// Number of this car in the list
    fn at_car(&self) -> usize { self.cars.iter().position(|c| c.id == self.id).unwrap_or(0) }
    fn fly(&mut self) { self.fly = if self.fly.is_some() { None } else { let s = self.between(); let (eye, at, fov) = self.watch(&s); let d = norm(sub(at, eye)); self.ashore(); Some(Fly { eye, yaw: d[0].atan2(d[2]), pitch: d[1].asin(), fov, speed: 12., go: false }) }; self.screen.cut(); }
    /// Everything the menu and the keys can do, apart from what belongs to the window
    fn act(&mut self, a: Act) -> Res<()> {
        match a {
            Act::Photo(d) => self.photo_do(d)?, Act::Film(d) => { if d == Do::Open { self.ashore(); } self.film_do(d)?; } Act::Set(s) if self.studio.is_some() => { self.restyle(s); } Act::Look(i) if self.studio.is_some() => { let s = self.studio.as_ref().unwrap(); let (look, _) = s.film.look(s.s); let mut to = [render::Style::original(), render::Style::console(), render::Style::new().best()][i]; (to.hour, to.mood) = (look.hour, look.mood); to = to.with_weather(look.sort()); self.restyle(to); } Act::Reset | Act::Best | Act::Keep | Act::Level(_) | Act::Custom | Act::Car(_) | Act::Body(_) | Act::Paint(_) | Act::Place(_) | Act::Flip | Act::Blink(_) | Act::Start | Act::Record | Act::Fly | Act::Shift | Act::Camera if self.studio.is_some() => {}
            Act::FreeDrive => {
                drop(self.missions.take());
                self.sync_mission_vehicles(&[]);
                self.hurt.retain(|id, _| mission_world::mission_car_id(*id).is_none());
                self.menu.open = false;
                self.toast = ("Free drive".into(), 3.);
            }
            Act::ResumeStory | Act::Mission(_) | Act::Dare(_) => {
                let game = data::need_game()?;
                // Dropping the previous runtime flushes its profile before the new one loads.
                drop(self.missions.take());
                self.sync_mission_vehicles(&[]);
                self.hurt.retain(|id, _| mission_world::mission_car_id(*id).is_none());
                let mut missions = dsf::missions::NativeMissions::new(&game)?;
                missions.attach_world(self.world.clone());
                if let Some(path) = data::own("mission-progress.txt") {
                    if let Err(e) = missions.open_profile(&path) { dsf::log::note(&e); }
                }
                let name = match a {
                    Act::Dare(id) => { missions.start_dare(id)?; format!("Dare {id}") }
                    Act::Mission(i) => {
                        let name = mission_catalog().0.get(i).ok_or("Unknown mission")?;
                        missions.start(name)?;
                        name.clone()
                    }
                    Act::ResumeStory => match missions.resume_story()? {
                        Some(name) => { missions.start(&name)?; name }
                        None => "Story complete".to_owned(),
                    },
                    _ => unreachable!(),
                };
                if missions.active.is_some() {
                    if let Some((position, heading, model)) = missions.spawn()? {
                        if model != self.id { self.choose(model, 0)?; }
                        self.put(position, heading.to_degrees())?;
                    }
                }
                self.missions = missions.active.is_some().then_some(missions);
                self.menu.open = false;
                self.toast = (name, 5.);
            }
            Act::Shift => { self.menu.open = false; self.shift()?; } Act::Flip if self.above.is_some() => { self.menu.open = false; self.home()?; } Act::Camera | Act::Blink(_) if self.above.is_some() => {}
            Act::Go(p) => { self.said = None; let rows = Menu::page(p, self); self.menu.go(p, &rows); } Act::Close => self.menu.open = false,
            Act::Look(i) => { self.looks.now = i; self.save(); } Act::Set(s) => { self.looks.change(s); self.save(); } Act::Level(q) => { self.looks.choose(q); self.save(); } Act::Custom => { self.looks.mine(); self.save(); } Act::Wish(s) => { self.wish = s; self.menu.sized(); } Act::Reset => { self.looks.reset(); self.save(); }
            Act::Best => { let s = self.best(self.looks.all[render::MODERN]); self.looks.now = render::MODERN; self.looks.change(s); self.save(); } Act::Keep => if let Some(p) = data::best() { std::fs::write(&p, self.looks.style().text()).map_err(|e| format!("{}: {e}", p.display()))?; }
            Act::Car(i) => { let id = self.cars[i].id; self.choose(id, 0)?; } Act::Body(by) => if self.model.bodies > 1 { let n = self.model.bodies as i32; self.choose(self.id, (self.body as i32 + by).rem_euclid(n) as usize)?; }, Act::Mod(i) => { let key = self.mods.0[i].key.clone(); dsf::mods::flip(&key).map_err(|e| format!("mods.txt cannot be written: {e}"))?; self.mods.1 = dsf::mods::wanted(); } Act::Mods => { let to = dsf::mods::home().ok_or("the program does not know where it is")?; std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?; let _ = std::process::Command::new("explorer").arg(to).spawn(); } Act::Depot(i) => self.buy_garage(i)?, Act::Offer(i) => self.buy_car(i)?, Act::Paint(by) => self.model.paint = (self.model.paint as i32 + by).rem_euclid(self.model.paints.len() as i32) as usize,
            Act::Place(i) => { self.place = i; self.menu.open = false; self.respawn()?; } Act::Flip => { self.menu.open = false; self.flip(); } Act::Start => { self.menu.open = false; self.respawn()?; }
            Act::Fly => { self.menu.open = false; self.around = None; self.fly(); } Act::Camera if self.vr => self.behind = !self.behind, Act::Camera => self.camera = (self.camera + 1) % if self.seat.is_some() { 4 } else { 3 }, Act::Blink(k) => self.blink = if self.blink.0 == k { (0, 0., 0.) } else { (k, 0., self.car.heading()) }, Act::Mph => self.hud.mph = !self.hud.mph, Act::Gears => { self.hands[0] = 1. - self.hands[0]; data::keep_hands(self.hands); } Act::Depth => { self.hands[2] = 1. - self.hands[2]; data::keep_hands(self.hands); } Act::Force(v) => { self.hands[1] = v as f64 / 10.; data::keep_hands(self.hands); } Act::Mouse(v) => { self.hands[3] = v.max(1) as f64 / 100.; data::keep_hands(self.hands); } Act::Teach => self.teach = 1, Act::Untaught => self.teach = 2, Act::Key(a) => (self.ask, self.said) = (Some(a), None), Act::Unkeyed => self.ask = None,
            Act::Keyed(k) => if let Some(a) = self.ask { match self.controls.put(a, k) { Ok(t) => { (self.ask, self.said) = (None, Some((a, if t.is_empty() { "Kept in keys.txt".into() } else { t }))); self.keep_keys()?; } Err(t) => (self.ask, self.said) = (None, Some((a, t))) } }, Act::Keys => { self.controls.forget(); self.said = None; self.keep_keys()?; }
             Act::Gear(by) => { self.car.next_gear(by); } Act::Effects => self.effects = !self.effects, Act::Map => self.hud.wide = !self.hud.wide, Act::Bare => self.clean = !self.clean,
            Act::Beyond(i) => { self.beyond.flip(i); self.beyond.keep(); self.go_beyond(); }
            Act::Bar(i) => { self.boost = Boost::of(i); data::keep_bar(i); }
            Act::Loud(i, v) => { self.loud[i] = v as f64 / 10.; if let Some(s) = &self.sound { s.loud(self.loud[0]); s.music(self.loud[1]); } data::keep_loudness(self.loud); }
            Act::Song(i) => if let Some(s) = &self.sound { s.song(i); }, Act::Skip(by) => if let Some(s) = &self.sound { s.skip(by); }, Act::Pause => if let Some(s) = &self.sound { s.pause(); }, Act::Mixed => if let Some(s) = &self.sound { s.mixed(); },
            Act::Record => self.tape = if self.tape.is_some() { None } else { Some(Tape::new().map_err(|e| format!("Cannot save the recording: {e}"))?) }, Act::Discord => self.discord.flip(), Act::Detail => dsf::safe::choose_detail(!dsf::safe::detailed())?, Act::Language(i) => { self.speak(i)?; dsf::lang::keep()?; } Act::Tell(l) => { dsf::telemetry::choose(l); self.menu.told(); } Act::Renew(d) => { use dsf::update::{self, Do}; match d { Do::Yes => update::fetch(), Do::No => self.menu.told(), Do::Never => { update::choose(false)?; self.menu.told(); } Do::Look => update::flip()?, Do::Page => update::open(), Do::Restart | Do::Back => {} } } Act::Centre => { self.centre = true; self.menu.open = false; } Act::None | Act::Exit | Act::Full | Act::Apply | Act::Twin | Act::Folder | Act::Vr | Act::Safe => {}
        } Ok(())
    }
    /// Another language, at once: the menu asks for its texts in every picture, the instruments get theirs anew
    fn speak(&mut self, i: usize) -> Res<()> { dsf::lang::set(i); self.hud.speak(&dsf::media::strings(&data::need_game()?, i)?); Ok(()) }
    fn keep_keys(&self) -> Res<()> { data::keep_keys(&self.controls.text(&data::keys().unwrap_or_default())) }
    /// What the user has kept, or the ones chosen by measuring. Mood, time of day and weather stay as they are
    fn best(&self, s: render::Style) -> render::Style { let mut b = s.best(); if let Some(t) = data::best().and_then(|p| std::fs::read_to_string(p).ok()) { b.read(&t); (b.mood, b.hour, b.rain, b.storm, b.snow, b.fog) = (s.mood, s.hour, s.rain, s.storm, s.snow, s.fog); } b }
    fn save(&mut self) { if self.studio.is_some() { return; } self.save_look(); if self.photo.is_some() { return self.overlay(); } if let Some(p) = data::style() { let _ = std::fs::write(p, self.looks.text()); } }
    fn key(&mut self, k: u16) -> Act {
        if self.studio.is_some() { // the editor has keys of its own; those of the picture stay: F2 to F9, L, K without the free camera
            let by = |n: i32| Act::Film(Do::Go(n)); let hand = self.fly.is_some(); return match k { key::SPACE if !hand => Act::Film(Do::Play), key::LEFT if !hand => by(-6), key::RIGHT if !hand => by(6), key::COMMA => by(-1), key::DOT => by(1), key::UP if !hand => Act::Film(Do::Pick(-1)), key::DOWN if !hand => Act::Film(Do::Pick(1)), key::ONE..=key::ZERO => Act::Film(Do::Cam([15, 3, 4, 5, 6, 7, 9, 13, 14, 0][(k - key::ONE) as usize])), key::X => Act::Film(Do::Cut), key::DEL => Act::Film(Do::Drop), key::Z => Act::Film(Do::Undo), key::V => Act::Film(Do::Hand), key::K if hand => Act::Film(Do::Key), key::I => Act::Film(Do::From(1)), key::O => Act::Film(Do::To(-1)), key::LESS => Act::Film(Do::Pace(5)), key::MORE => Act::Film(Do::Pace(0)), key::ENTER => Act::Film(Do::Record), key::J => Act::Film(Do::Leave), key::H => Act::None,
                key::K | key::L | key::F2..=key::F9 => self.picture_key(k), key::F11 => Act::Full, _ => Act::None }; }
        self.game_key(k)
    }
    /// Keys of the film editor that change the picture from the head on
    fn picture_key(&self, k: u16) -> Act {
        let s = self.looks.style(); let flip = |n: &str| { let mut s = s; if let Some(i) = render::SWITCHES.iter().position(|w| w.0 == n) { s.flip(i); } Act::Set(s) };
        match k {
            key::F2 => Act::Look((self.looks.now + 1) % render::LOOKS.len()), key::F3 => flip("dlss5"), key::F4 => flip("twice"), key::F5 => flip("large"), key::F6 => flip("clouds"), key::F9 => flip("rays"), key::F7 => Act::Set(render::Style { mood: (s.mood + 1) % self.media.moods.len(), ..s }),
            key::F8 if s.rich => Act::Set(render::Style { film: (s.film + 1) % render::FILMS.len(), ..s }), key::L => Act::Set(render::Style { hour: if s.rich { (s.hour + 1) % sky::HOURS.len() } else if s.night() { 0 } else { sky::NIGHT }, ..s }), key::K => Act::Set(s.weather()), _ => Act::None,
        }
    }
    /// The keys of the original game, while driving, above the city (Shift) and with the free camera
    fn game_key(&mut self, k: u16) -> Act {
        if k == key::F11 { return Act::Full; } if self.photo.is_none() && self.fly.is_none() && self.controls.is(Action::Hint, k) && !(self.hands[0] > 0. && self.above.is_none() && self.controls.is(Action::GearDown, k)) { self.hold_hint(k); return Act::None; } let c = &self.controls;
        if self.photo.is_some() { return self.photo_key(k); } if let Some(f) = &mut self.fly { if k == key::SPACE { f.go = !f.go; } return if c.is(Action::View, k) { Act::Fly } else { Act::None }; }
        if self.above.is_some() { let by = c.is(Action::Higher, k) as i32 - c.is(Action::Lower, k) as i32; if c.is(Action::Home, k) { return Act::Flip; } if by != 0 { self.climb(by); return Act::None; } }
        else if c.is(Action::View, k) { return Act::Camera; } else if c.is(Action::Song, k) { return Act::Pause; }
        if self.above.is_none() && self.hands[0] > 0. { if c.is(Action::GearUp, k) { return Act::Gear(1); } if c.is(Action::GearDown, k) { return Act::Gear(-1); } }
        if c.is(Action::Next, k) { Act::Skip(1) } else if c.is(Action::Previous, k) { Act::Skip(-1) } else { Act::None }
    }
    /// Hands the switches of `beyond.rs` to those who ask for them
    fn go_beyond(&mut self) { use dsf::beyond::*; self.hud.clear = self.beyond.on(PANEL); self.debris.shines = self.beyond.on(SHINE); self.look.free = self.beyond.on(MOUSE); (self.places[0].at, self.places[0].heading) = if self.beyond.on(SUN) { SUNNY } else { (SPOTS[0].1, SPOTS[0].2) }; }
    /// The stick, the keys and the mouse turn the camera of the car (`camera::Look`)
    fn glance(&mut self, keys: &Held, dt: f64) {
        let c = &self.controls; let off = c.on(Action::LookOff, keys); let stick = if off { [0.; 2] } else { [c.axis(Action::LookLeft, Action::LookRight, keys), c.axis(Action::LookDown, Action::LookUp, keys)] };
        let way = match self.camera { 0 => Way::Behind, 3 if self.cabin().is_some() => Way::Eyes, 3 => Way::Behind, _ => Way::OnCar };
        if self.look.step(way, stick, c.on(Action::LookBack, keys), self.chase.aside(&self.car), &self.car, dt) { self.screen.cut(); } if let Some(how) = self.look.loose.take() { self.chase.let_go(&self.car, how); }
    }
    /// What the pad gives to the hands: blows, slipping tyres, boost and ram. The game takes it from its sound engine (0xEC8850, not read); this mixture is ours
    fn feel(&mut self, dt: f64) -> Feel {
        self.jolt *= (-dt * 7.).exp(); if self.jolt < 0.02 { self.jolt = 0.; } let k = self.loud[4]; if k == 0. || self.frozen || self.above.is_some() || self.studio.is_some() { return Feel::default(); }
        let m = Motion::of(self.id, &self.car, &self.damage); let v = m.speed as f64; let over = |s: [f32; 3]| clamp(s.iter().fold(0f32, |a, b| a.max(*b)) as f64 - 1., 0., 1.) * clamp(v / 8., 0., 1.); let (front, rear) = (over(m.slip[0]), over(m.slip[1])); let rush = match self.ram.now { boost::Now::Charge => 0.35 * self.ram.charge, boost::Now::Throw => 0.8, _ => if self.car.boost > 0. { 0.25 } else { 0. } };
        let [gas, brake] = [self.car.pedal[0], self.car.pedal[1]].map(|x| clamp(x, 0., 1.)); let turns = clamp((m.rpm / m.top.max(1.)) as f64, 0., 1.);
        Feel { low: k * self.jolt.max(rush), high: k * (0.45 * front.max(rear)).max(0.6 * self.jolt).max(0.5 * rush), triggers: [k * 0.5 * front * brake, k * 0.4 * rear * gas], brake: k * brake * clamp(v / 15., 0., 1.) * 0.8, gas: if gas > 0.3 && turns > 0.75 { k * turns } else { 0. }, beat: 12. + 28. * turns }
    }
    /// For the status on Discord
    fn doing(&self, start: bool) -> dsf::discord::Now {
        let s = self.looks.style(); let mut look = render::LOOKS[self.looks.now].1.to_string(); if s.rich || s.night() { look += &format!(", {}", dsf::sky::HOURS[s.hour].1.to_lowercase()); } look += ["", ", rain", ", storm", ", snow", ", blizzard"][s.sort()];
        if self.vr { look += ", VR"; } let car = self.name(); let got = &self.goals.got; let many = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" }); let chase = self.police.chase && !start && self.studio.is_none();
        let what = if start { "Looking at the city".into() } else if let Some(e) = &self.studio { if e.busy().is_some() { "Recording a film" } else { "Cutting a film" }.into() } else if self.photo.is_some() { format!("Taking a picture of the {car}") } else if self.fly.is_some() { "Flying over the city".into() }
            else if self.menu.cars() { "Choosing a car".into() } else if chase { format!("Running from the police: {car}") } else if self.above.is_some() { "In Shift, looking for a car".into() } else { car };
        dsf::discord::Now { what, how: look, got: format!("{} of {} film tokens, {}, {}", got.tokens.len(), self.media.tokens.len(), many(got.garages.len(), "garage"), many(got.cars.len(), "bought car")), chase }
    }
    /// A page of the menu by its name: for pictures and --remote
    fn leaf(&mut self, name: &str) -> Res<()> {
        let page = Page::named(name).ok_or("--menu: no such page")?; let film = matches!(page, Page::Film | Page::Shot | Page::Reel | Page::New | Page::Cast | Page::Scenes); if film && self.studio.is_none() { self.act(Act::Film(Do::Open))?; } if page == Page::Photo && self.photo.is_none() { self.act(Act::Photo(photo::Do::Open))?; }
        let root = if film { Page::Film } else if page == Page::Photo { page } else { Page::Main }; self.menu.show(root); if page != root { let rows = Menu::page(page, self); self.menu.go(page, &rows); } self.around = if self.menu.cars() { Some(self.car.heading() * RAD + 0.6) } else { None }; Ok(())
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

/// The program once more, in the same place
fn again(g: &Game, vr: bool) -> Res<()> { let mut c = std::process::Command::new(dsf::update::program().ok_or("the program does not know where it is")?); c.args(["--resume", &g.state()]); if vr { c.arg("--vr"); if xr::here().is_some_and(|r| r.pretend) { c.arg("pretend"); } } c.spawn().map(|_| ()).map_err(|e| e.to_string()) }
fn play(mut win: Window, game: &Path, from: Option<Vec<f64>>) -> Res<()> {
    dsf::carmodel::LATER.store(true, std::sync::atomic::Ordering::Relaxed); dsf::log::guard(); dsf::log::note(&format!("game: {}\ngraphics card: {}", game.display(), gpu().about)); dsf::origin::tell(&game); gpu().window(win.surface()?); win.show(data::window()); win.title(&format!("ReDSF: {}…", dsf::lang::say("loading"))); win.events();
    let born = data::born(); let splash = Splash::new(game, Some(&win), (0, 0))?; let tell = |text: &str, part: f64| splash.show(text, part);
    let beyond = dsf::beyond::Beyond::open(); let mut g = match &from { Some(n) => { let mut g = Game::load_telling(game, n[0] as u32, n[1] as usize, n[4] as usize, &tell)?; g.pictures(&tell)?; g.go_on(n)?; g } None => { let mut g = Game::load_telling(game, 62, 0, 0, &tell)?; g.pictures(&tell)?; let (at, way) = if beyond.on(dsf::beyond::SUN) { SUNNY } else { (SPOTS[0].1, SPOTS[0].2) }; g.put(at, way)?; g.menu.begin(); if dsf::telemetry::ready() && dsf::telemetry::level() == dsf::telemetry::Level::Unasked { g.menu.go(Page::Tell, &Menu::page(Page::Tell, &g)); } g } }; g.beyond = beyond; g.go_beyond(); if let Err(e) = g.people(game, &|_, _| ()) { win.say("ReDSF", &format!("The streets stay empty: {e}")); } g.own_goals(); g.sound = Some(Sound::new(game, g.loud[0])); if let Some(s) = &g.sound { s.music(g.loud[1]); let was = data::music(); s.resume(was); if g.menu.first() { s.theme(game); } g.tuned = Some(was); } drop(splash); let (mut start, mut seen) = (false, 0.); // start: at the first screen, for so many seconds
    if let Some(t) = data::style().and_then(|p| std::fs::read_to_string(p).ok()) { g.looks.read(&t); } else if dsf::safe::on() { g.looks.now = 0; g.looks.choose(2); /* Original, Medium */ } else if cfg!(metal) && !gpu().ray { g.looks.now = 0; g.looks.change(render::Style { scale: 0.67, ..g.looks.style() }); } /* a Mac without parts for rays starts with what an M1 draws 60 times a second on its whole screen */ g.boost = Boost::of(data::bar()); g.screen.look = g.looks.style(); dsf::log::stage(&format!("loaded; {}: {}", render::LOOKS[g.looks.now].1, g.screen.look.text().replace('\n', " ")));
    let mut keys = Held::default(); let mut pads = Pads::new(); let mut moved = [0.; 2]; /* the mouse in this picture, above the city */ let (mut taking, mut wide) = (false, false); let (mut pace, mut beat) = (dsf::pace::Pace::default(), win.beat()); let mut head = if xr::here().is_some() { let (w, h) = win.size(); match Headset::new((w.max(640) as u32, h.max(360) as u32)) { Ok(h) => Some(h), Err(e) => { win.say("VR", &format!("The headset cannot be used: {e}")); None } } } else { None }; g.vr = head.is_some(); (g.shown, g.wish, g.desk) = (win.now, win.now, win.desk()); /* the key of Shift went down above the city; the map is wider because of a key */ let (mut last, mut titled, mut frames) = (Instant::now(), Instant::now(), 0); let mut count = 0u64; let (mut wrote, mut told) = (Instant::now(), false);
    g.scripts_open(); let mut fetching = false; // the page of the update was open while it downloaded
    loop {
        // a new version: asked once, at the first screen; downloaded while its page is open it goes on by itself
        if g.menu.waits() && dsf::update::news() { let r = Menu::page(Page::Update, &g); g.menu.renew(&r); }
        if !g.menu.renewing() { fetching = false; } else { let now = dsf::update::step(); fetching |= now == dsf::update::Step::Loading; if fetching && now == dsf::update::Step::Ready { match dsf::update::install() { Ok(()) => { dsf::update::start()?; return Ok(()); } Err(e) => dsf::log::note(&format!("the update did not work: {e}")) } } let r = g.menu.rows(&g); g.menu.settle(&r); }
        count += 1; dsf::log::beat(); gpu().fresh(g.screen.look.lag, true, count);
        // a headset says when a frame begins, so it is asked before the keys
        let mut news = vec![]; let mut eyes = None; if let Some(x) = &mut head { news = x.step(); if std::mem::take(&mut g.centre) { x.centre(); } eyes = x.wait()?; } if head.as_ref().is_some_and(|x| x.over) { dsf::log::note("the headset is gone"); eyes = None; head = None; g.vr = false; } let worn = head.as_ref().is_some_and(|x| x.running());
        pads.wheels.codes = [Action::GearUp, Action::GearDown, Action::Hand, Action::Boost, Action::Ram, Action::Shift, Action::View, Action::Pause].map(|a| g.controls.button(a)); match std::mem::take(&mut g.teach) { 1 => pads.wheels.teach(), 2 => pads.wheels.stop(), _ => {} } if !g.menu.open { pads.wheels.stop(); }
        let mut events = win.events(); events.extend(pads.step(win.front() || worn)); g.wheel = (pads.wheels.name().map(String::from), pads.wheels.telling(), pads.wheels.set.from[0].is_some()); let wheel = pads.wheels.set.now(&pads.wheels.all).filter(|_| win.front() || worn); events.extend(news); keys.pad = pads.levels; g.board = pads.depths.name().map(String::from); keys.depth = if win.front() && g.hands[2] > 0. { pads.depths.keys() } else { Default::default() }; let touch = head.as_ref().filter(|x| x.touch); if let Some(x) = touch { for (a, b) in keys.pad.iter_mut().zip(x.levels) { *a = a.max(b); } }
        let pad = pads.first().or(touch.map(|_| ("Touch", Kind::Xbox))); if pad.map(|p| p.0) != g.pad.as_ref().map(|p| p.0.as_str()) { g.pad = pad.map(|p| (p.0.to_string(), p.1)); g.controls.pad = None; }
        for e in events {
            // which signs the hints show; in the menu a pad stands for the keys
            match e { Event::Down(k) if k >= PAD => g.controls.pad = g.pad.as_ref().map(|p| p.1), Event::Down(_) | Event::Grab(true, ..) => g.controls.pad = None, _ => {} }
            // an action waits for its new key: everything goes there. A click or a button of the pad is no key but leaves it as it is, like Esc
            if g.ask.is_some() { if let Some(a) = match e { Event::Down(k) if k == key::ESC || k >= PAD => Some(Act::Unkeyed), Event::Down(k) => Some(Act::Keyed(k)), Event::Grab(true, ..) | Event::Lost => Some(Act::Unkeyed), Event::Again(_) | Event::Point(..) | Event::Wheel(_) => Some(Act::None), _ => None } { if let Err(e) = g.act(a) { win.say("ReDSF", &format!("The keys cannot be kept: {e}")); } if !matches!(e, Event::Lost) { continue; } } }
            let e = match e { Event::Down(k) if g.menu.open && k >= PAD => { if g.controls.is(Action::Pause, k) && !g.menu.starting() { g.menu.open = false; continue; } match controls::in_menu(k) { Some(k) => Event::Down(k), None => continue } } Event::Again(k) if k >= PAD => match controls::in_menu(k) { Some(k) if g.menu.open => Event::Again(k), _ => continue }, e => e };
            let size = win.size(); let act = match e {
                Event::Close => { dsf::log::note("the window was closed"); return Ok(()) }, Event::Lost => { keys.clear(); taking = false; g.drop_hint(None); Act::None }
                Event::Up(k) => { keys.remove(&k); g.drop_hint(Some(k)); if g.controls.is(Action::Shift, k) && std::mem::take(&mut taking) && g.above.is_some() && !g.menu.open { Act::Shift } else { Act::None } } Event::Grab(false, ..) if std::mem::take(&mut taking) && g.above.is_some() && !g.menu.open => { keys.remove(&(MOUSE + 1)); Act::Shift }
                Event::Down(k) | Event::Again(k) if g.menu.open && k < MOUSE && k != key::F11 && !(g.studio.is_some() && matches!(k, key::F2..=key::F9)) => { let rows = g.menu.rows(&g); g.menu.key(k, &rows) }
                Event::Point(x, y) if g.menu.open => { let rows = g.menu.rows(&g); g.menu.point(x, y, size, false, &rows) } Event::Grab(true, x, y) if g.menu.open => { let rows = g.menu.rows(&g); g.menu.point(x, y, size, true, &rows) }
                Event::Wheel(n) => { if g.menu.open { let rows = g.menu.rows(&g); for _ in 0..n.abs() { g.menu.wheel(-n.signum(), size, &rows); } } else if g.above.is_some() { g.climb(-n.signum()); } else if g.photo.is_some() { g.aim([0.; 2], [0.; 3], 0.94f64.powi(n), 0.); } else if let Some(f) = &mut g.fly { f.speed = clamp(f.speed * 1.25f64.powi(n), 0.5, 400.); } Act::None }
                Event::Down(k) if !g.menu.open && (k == key::ESC || (g.studio.is_none() || k >= PAD) && g.controls.is(Action::Pause, k)) => { keys.clear(); taking = false; g.menu.show(if g.studio.is_some() { Page::Film } else if g.photo.is_some() { Page::Photo } else { Page::Main }); Act::None }
                Event::Again(k) if g.studio.is_some() && matches!(k, key::LEFT | key::RIGHT | key::COMMA | key::DOT | key::I | key::O) => g.key(k),
                // up at once, but into a car only when the key is let go, as in the game
                Event::Down(_) | Event::Grab(true, ..) if g.studio.is_none() && g.fly.is_none() && !g.menu.open && matches!(e, Event::Down(k) if g.controls.is(Action::Shift, k)) | (matches!(e, Event::Grab(..)) && g.controls.is(Action::Shift, MOUSE + 1)) => { keys.insert(if let Event::Down(k) = e { k } else { MOUSE + 1 }); taking = g.above.is_some(); if taking { Act::None } else { Act::Shift } }
                Event::Down(k) => { keys.insert(k); if g.scripts.any() { let n = if k < MOUSE { controls::called(k) } else if k >= PAD { controls::button(k, Kind::Xbox) } else { "mouse".into() }; g.scripts.tell("key", vec![("name", n.into())]); } g.key(k) }
                Event::Grab(true, ..) if g.photo.is_some() => Act::Photo(photo::Do::Take), Event::Grab(on, ..) => { if on { keys.insert(MOUSE + 1); } else { keys.remove(&(MOUSE + 1)); } Act::None } Event::Again(_) | Event::Point(..) => Act::None,
                Event::Move(x, y) => { let (x, y) = (x as f64, y as f64); if g.menu.open { } else if g.photo.is_some() { let k = 0.0035 * g.fly.as_ref().map_or(1., |f| (f.fov / 50.).min(1.)); g.aim([x * k, y * k], [0.; 3], 1., 0.); } else if let Some(f) = &mut g.fly { f.turn(x * 0.0035, y * 0.0035); } else if g.above.is_some() { moved = [moved[0] + x, moved[1] + y]; } else if g.studio.is_none() && !g.controls.on(Action::LookOff, &keys) { g.look.moved(x, y, g.hands[3]); } Act::None }
            };
            if g.menu.open || act == Act::Close { if let Some(s) = &g.sound { match act { Act::None => if let Some(e) = g.menu.heard() { s.ui(e); }, Act::Close => { g.menu.heard(); s.ui(sound::BACK); } _ => { g.menu.heard(); s.ui(sound::SELECT); } } } }
            match act {
                Act::None => {} Act::Exit => { dsf::log::note("Exit in the menu"); return Ok(()) }, Act::Full | Act::Apply => { if act == Act::Full { win.toggle_full(); } else if !win.stand(g.wish) { win.say("ReDSF", "The screen did not take this resolution. The one of the desktop stays."); } (g.shown, g.wish, g.desk) = (win.now, win.now, win.desk()); data::keep_window(win.now); dsf::log::note(&format!("the window stands: {:?}", win.now)); } Act::Vr => { again(&g, !g.vr)?; return Ok(()); }
                Act::Renew(d @ (dsf::update::Do::Restart | dsf::update::Do::Back)) => match if d == dsf::update::Do::Back { dsf::update::back() } else { dsf::update::install() } { Ok(()) => { dsf::update::start()?; return Ok(()); } Err(e) => { keys.clear(); dsf::log::note(&format!("the update did not work: {e}")); win.say("ReDSF", "The update did not work. Your version stays as it was."); } },
                Act::Safe => match dsf::safe::choose(!dsf::safe::on()) { Ok(()) => { again(&g, g.vr)?; return Ok(()); } Err(e) => win.say("ReDSF", &e) },
                Act::Twin => if let Some(p) = data::twin() { if let Err(e) = std::process::Command::new("python").arg(p).args(["teleport", &g.state()]).spawn() { win.say("The real game", &format!("Python did not start: {e}")); } },
                Act::Folder => { keys.clear(); if data::choose_game().is_some() { again(&g, g.vr)?; return Ok(()); } }
                a => if let Err(e) = { if a == Act::Go(Page::Resolution) { (g.wish, g.desk) = (g.shown, win.desk()); } dsf::log::note(&format!("the menu or a key: {a:?}")); let done = g.act(a); g.remember(); done } { keys.clear(); win.say("ReDSF", &if matches!(a, Act::Car(_) | Act::Body(_)) { format!("This car cannot be used: {e}") } else { e }); },
            }
        }
        let dt = last.elapsed().as_secs_f64().min(0.1); last = Instant::now(); let dt = pace.even(dt, if cfg!(target_os = "macos") && render::SYNCS[g.screen.look.sync].1 == gpu::Sync::Screen { beat } else { 0. }); let on = |a, b| (keys.contains(&a) || keys.contains(&b)) as i32 as f64;
        let away = g.menu.open || g.fly.is_some(); let was = std::mem::replace(&mut start, g.menu.starting()); seen += dt; if !g.menu.first() { if let Some(s) = &g.sound { s.calm(); } } if start { g.view = Some(bay(seen)); } else if was { g.view = None; g.city.settle(g.car.pos, 300.)?; g.restart(); }
        g.frozen = g.menu.open && !start || g.fly.as_ref().is_some_and(|f| !f.go); g.around = if g.menu.cars() { Some(g.around.unwrap_or(g.car.heading() * RAD + 0.6) + dt * 0.22) } else { None };
        g.news(); if g.photo.is_some() { if !g.menu.open { let p = |i: usize| keys.pad[controls::STICKS + i]; let quick = if keys.contains(&key::SHIFT) || keys.contains(&(PAD + 9)) { 5. } else { 1. } * dt; let b = |i: u16| on(PAD + i, PAD + i);
            let turn = [(on(key::RIGHT, key::RIGHT) - on(key::LEFT, key::LEFT) + (p(5) - p(4)) * 1.3) * dt * 1.4, (on(key::DOWN, key::DOWN) - on(key::UP, key::UP) + (p(7) - p(6)) * 1.4) * dt]; let go = [on(key::W, key::W) - on(key::S, key::S) + p(2) - p(3), on(key::D, key::D) - on(key::A, key::A) + p(1) - p(0), on(key::E, key::C) - on(key::Q, key::CTRL) + keys.pad[controls::RT] - keys.pad[controls::LT]].map(|x| x * quick * 2.);
            let (zoom, tilt) = ((0.8 * dt * (b(12) - b(11))).exp(), 30. * dt * (on(key::X, key::X) - on(key::Z, key::Z) + b(14) - b(13))); if turn != [0.; 2] || go != [0.; 3] || zoom != 1. || tilt != 0. { g.aim(turn, go, zoom, tilt); g.overlay(); } } }
        else if let Some(f) = g.fly.as_mut().filter(|_| !g.menu.open) { f.turn((on(key::RIGHT, key::RIGHT) - on(key::LEFT, key::LEFT)) * dt * 1.4, (on(key::DOWN, key::DOWN) - on(key::UP, key::UP)) * dt); f.go(on(key::W, key::W) - on(key::S, key::S), on(key::D, key::D) - on(key::A, key::A), on(key::E, key::C) - on(key::Q, key::CTRL), dt * if keys.contains(&key::SHIFT) { 5. } else { 1. }); let p = |i: usize| keys.pad[controls::STICKS + i]; f.turn((p(5) - p(4)) * dt * 1.8, (p(7) - p(6)) * dt * 1.4); f.go(p(2) - p(3), p(1) - p(0), keys.pad[controls::RT] - keys.pad[controls::LT], dt * if keys.contains(&(PAD + 9)) { 5. } else { 1. }); }
        win.hold(g.studio.is_none() && !g.menu.open); let quiet = away || g.studio.is_some(); if quiet || g.above.is_some() { g.look = Default::default(); } else { g.glance(&keys, dt); } let far = !quiet && g.controls.on(Action::Map, &keys); if far != wide { wide = far; if let Some(s) = &g.sound { s.ui(dsf::wwise::hash(if far { "HUD_MiniMap_Open_OneShot" } else { "HUD_MiniMap_Close_OneShot" })); } } g.hud.opens = far; g.hud.open = clamp(g.hud.open + if far { dt } else { -dt } * 4., 0., 1.);
         let pace = if g.above.is_none() || g.frozen || g.studio.is_some() { 1. } else { let mouse = std::mem::take(&mut moved); if let Some(a) = &mut g.above { a.shift.push(mouse[0], mouse[1], dt); a.shift.turn(g.controls.axis(Action::TurnLeft, Action::TurnRight, &keys) * dt * dsf::shift::TURN, 0.); } let (go, side) = (g.controls.axis(Action::Back, Action::Ahead, &keys), g.controls.axis(Action::AsideLeft, Action::AsideRight, &keys)); g.hover(dt, go, side)? };
        let input = { let c = &g.controls; let on = |a| c.on(a, &keys); Input { gas: c.much(Action::Gas, &keys), brake: c.much(Action::Brake, &keys), steer: c.steer(&keys)[0], hand: on(Action::Hand), boost: on(Action::Boost), ram: on(Action::Ram) } }; let input = if away { Input { gas: 0., brake: 0., steer: 0., hand: start, boost: false, ram: false } } else { g.driver(input) }; let own = g.hands[0] > 0. && !away && g.above.is_none(); let horn = !away && g.above.is_none() && g.photo.is_none() && g.studio.is_none() && g.controls.on(Action::Horn, &keys); g.horn(horn); g.car.by_hand(own); g.car.direct = false; g.car.foot = 0.; g.car.pad = if away || g.other().is_some() { 0. } else { g.controls.steer(&keys)[1] }; let mut input = input; if let Some(w) = wheel.filter(|_| !away && g.above.is_none()) { input.gas = input.gas.max(w.gas); input.brake = input.brake.max(w.brake); if input.steer == 0. && g.car.pad == 0. { g.car.pad = w.steer; } // the game takes a wheel for the same axis
            if own { g.car.foot = w.clutch; if let Some(k) = w.gear { g.car.set_gear(k); } } } // whoever drives for the player has the automatic
        if g.studio.is_some() { let (w, h) = win.size(); if let Err(e) = g.edit(dt, w.max(1) as f64 / h.max(1) as f64) { win.say("ReDSF", &e); g.leave_studio()?; } if g.studio.as_ref().is_some_and(|s| s.busy().is_some()) { std::thread::sleep(std::time::Duration::from_millis(150)); } } // the card belongs to the recording
        else if !g.frozen { let input = if start || away || g.photo.is_some() { input } else { g.script_step(input, dt) }; let dt = dt * pace * if start { 1. } else { g.scripts.pace.unwrap_or(1.) }; g.rest += dt; while g.rest >= STEP { g.step(input); g.rest -= STEP; } g.live(dt); if !start { g.keep(dt); }
            // as in the game, a wreck throws the player up after a moment
            if g.damage.total < 1. || start || away || g.above.is_some() { g.wreck = 0.; } else { g.wreck += dt; if g.wreck > 2.2 && g.roads.is_some() { g.rise()?; } } }
        let felt = g.feel(dt); if let Some(x) = &mut head { x.feel(&felt); } pads.push(if g.frozen || g.menu.open || away || g.above.is_some() || g.studio.is_some() { 0. } else { g.hands[1] * clamp(g.car.aligning() + (if frames % 6 < 3 { 0.4 } else { -0.4 }) * g.jolt.min(1.), -1., 1.) }); pads.feel(felt); g.toast.1 -= dt; if !g.menu.open { g.hint_time(dt); }
        if g.menu.cars() { g.menu.fetch(&g.cars, false); }
        let (w, h) = win.size(); if let (Some(x), true) = (&mut head, worn) { // what the window shows waits for nothing
            if let Some(e) = eyes { let shift = [g.rnd.next(), g.rnd.next()]; gpu().sync(gpu::Sync::Now, false, 0); g.worn(x, e, dt, shift, (w, h))?; gpu().end(g.screen.sheets.as_ref().filter(|_| w >= 16 && h >= 16).map(|s| (&s[1], None)))?; x.done(Some(g.hung()))?; frames += 1; } else { gpu().end(None)?; }
        } else { g.plain(); if w < 16 || h < 16 { std::thread::sleep(std::time::Duration::from_millis(30)); continue; } // minimised
        g.screen.resize(w, h)?; let shift = [g.rnd.next(), g.rnd.next()]; gpu().sync(render::SYNCS[g.screen.look.sync].1, g.screen.look.twice, render::PAPERS[g.screen.look.hdr]); g.draw(dt, shift)?; gpu().fresh(g.screen.look.lag, false, count); gpu().end(Some((g.screen.out(), g.screen.between())))?; frames += 1; } if count == 1 { dsf::log::driving(); } if count == 30 && std::env::var_os("DSF_BREAK").is_some() { panic!("asked for by DSF_BREAK"); } // check_window.py: does a mistake end the program
        let took = last.elapsed().as_secs_f64(); if took > 0.4 { dsf::log::note(&format!("a slow picture: {:.0} ms; the parts of the last one on the graphics card: {}", took * 1e3, gpu().times().iter().filter(|t| t.1 > 0.5).map(|t| format!("{} {:.1}", t.0, t.1)).collect::<Vec<_>>().join(", "))); }
        let since = titled.elapsed().as_secs_f64();
        if since > 0.5 {
            beat = win.beat();
            if g.menu.open || count < 600 { gpu().keep(); } // new settings may have asked for new shaders
            g.remember(); g.menu.fetch(&g.cars, false); let now = g.doing(start); g.discord.say(now);
            if data::born().is_some_and(|t| Some(t) != born) && g.tape.is_none() { again(&g, g.vr)?; return Ok(()); }
            let rate = frames as f64 / since; dsf::telemetry::drew(format!("{}, {}", render::LOOKS[g.looks.now].1, g.looks.level().map_or("Custom", |q| render::QUALITY[q])), (w, h), frames as f64, since); let card: f64 = gpu().times().iter().map(|t| t.1).sum(); g.fps = format!("{rate:.0} fps{}    graphics card {card:.1} ms", if g.screen.look.twice { format!(" ({:.0} shown)", 2. * rate) } else { String::new() });
            if wrote.elapsed().as_secs() >= 60 || !told { told = true; wrote = Instant::now(); dsf::log::note(&format!("{}; {}; memory of the card {:?} MB", g.fps, g.screen.redrawn().unwrap_or("no DLSS 5".into()), gpu().memory())); }
            win.title(&(format!("ReDSF  |  {}  |  {}", g.name(), g.fps) + if dsf::safe::on() { "  |  Safe options" } else { "" } + &g.tape.as_ref().map_or(String::new(), |t| format!("  |  ● Recording {}:{:02}", t.n / 14400, t.n / 240 % 60)) + &g.screen.redrawn().map_or(String::new(), |t| format!("  |  {t}")) + &if std::env::var_os("DSF_TIMES").is_some() { gpu().times().iter().map(|t| format!("; {} {:.1}", t.0, t.1)).collect() } else { String::new() })); titled = Instant::now(); frames = 0;
        }
    }
}

/// A picture without showing the window: for the tests
fn shot(game: &Path, a: &[String]) -> Res<()> {
    let get = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)); let num = |n: &str, d: f64| get(n).map_or(Ok(d), |s| s.parse().map_err(|_| format!("{n}: {s} is not a number"))); let has = |n: &str| a.iter().any(|x| x == n);
    let file = get("--shot").ok_or("--shot needs a file name")?; let size = get("--size").map_or("1280x720", |s| s.as_str()); let (w, h) = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("--size: for example 1280x720")?;
    if has("--vr") { xr::begin(true)?; } gpu::start(None)?; if get("--menu").is_some_and(|p| p == "loading") { let s = Splash::new(game, None, (w, h))?; s.show("Building the city", 0.6); let px = s.read()?; return std::fs::write(file, png::write(&png::Image { w: w as usize, h: h as usize, px })).map_err(|e| format!("{file}: {e}")); }
    let t = Instant::now(); let mut g = Game::load(game, num("--car", 62.)? as u32, num("--body", 0.)? as usize, num("--place", 0.)? as usize)?; let loaded = t.elapsed();
    if let Some(p) = get("--at") { let p: Vec<f64> = p.split(',').filter_map(|x| x.parse().ok()).collect(); let [x, z, h] = p[..] else { return Err("--at: x,z,heading".into()) }; g.put([x, 1e4, z], h)?; } g.model.paint = (num("--paint", 0.)? as usize).min(g.model.paints.len() - 1);
    if let Some(s) = get("--style") { g.screen.look.read(s); } g.screen.truth = has("--truth"); g.screen.resize(w, h)?; g.camera = num("--camera", 0.)? as usize % 4; g.effects = !has("--plain"); g.clean = has("--bare"); g.hud.mph = has("--mph"); g.car.by_hand(has("--gears")); g.hud.wide = has("--wide"); g.hud.opens = has("--unfold"); g.hud.open = if has("--unfold") { num("--unfold", 1.).unwrap_or(1.) } else { 0. }; g.hud.fresh = num("--fade", 20.)?; if has("--hint") { for _ in 0..=num("--hint", 0.).unwrap_or(0.) as usize { g.give_hint(); } }
    if let Some(n) = get("--traffic").and_then(|n| n.parse::<f64>().ok()) { g.loud[2] = n / dsf::traffic::FULL; g.folks = Some(get("--people").and_then(|n| n.parse().ok()).unwrap_or(0)); let t = Instant::now(); g.people(game, &|_, _| ())?; println!("traffic loaded in {:.2} s", t.elapsed().as_secs_f64()); }
    if let Some(n) = get("--song").and_then(|n| n.parse().ok()) { let q = Sound::new(game, 0.); for _ in 0..200 { if !q.deck().songs.is_empty() { break; } std::thread::sleep(std::time::Duration::from_millis(20)); } q.song(n); g.sound = Some(q); }
    dsf::update::pretend(); if let Some(p) = get("--menu") { let s = g.screen.look; g.looks.now = if s.rich { render::MODERN } else { (s.film < 2) as usize }; g.looks.all[g.looks.now] = s; let first = p.split(',').next().unwrap_or("");
        if first == "start" { g.menu.begin(); g.view = Some(bay(0.)); } else if first != "fly" { g.leaf(first)?; } }
    let input = Input { gas: num("--gas", 0.)?, brake: num("--brake", 0.)?, steer: num("--steer", 0.)?, hand: has("--hand"), boost: has("--boost"), ram: has("--ready") }; if let Ok(b) = num("--worn", -1.) { if b >= 0. { g.damage.total = b; } } if let Ok(b) = num("--fuel", -1.) { if b >= 0. { g.boost.points = b; } }
    if let Some(n) = get("--driver").and_then(|n| n.parse().ok()) { g.tanner = Some(n); } // somebody else than Tanner in the player's car, with --traffic
    g.loud[5] = has("--police") as u8 as f64; g.loud[6] = 0.; // otherwise the pictures of the traffic stay as they were
    for _ in 0..num("--steps", 480.)? as usize { g.step(input); }
    for b in get("--hit").map_or("", |s| s.as_str()).split(';').filter(|b| !b.is_empty()) { let b: Vec<f64> = b.split(',').filter_map(|x| x.parse().ok()).collect(); let [x, y, z, a, b, c, v] = b[..] else { return Err("--hit: x,y,z,nx,ny,nz,speed;...".into()) }; g.damage.blow([x, y, z], norm([a, b, c]), v, false, Some(&damage::Body::of(&g.car))); } for _ in 0..num("--then", 0.)? as usize { g.step(input); }
    if has("--hurt") { for (q, p) in g.damage.panels().iter().zip(&g.damage.parts).filter(|p| p.1.low + p.1.high > 0.) { println!("role {:3} state {} glass {} damage {:.2} {:.2}", q.role, p.state, p.crack, p.low, p.high); } println!("total {:.3}", g.damage.total); }
    if has("--feats") { g.stunts.lines = [(dsf::stunts::DRIFT, 127, true), (dsf::stunts::BONUS, 100, false), (dsf::stunts::CLOSE, 20, false), (dsf::stunts::HALF, 50, false)].map(|(text, n, metres)| dsf::stunts::Line { text, n, metres, left: Some(60.) }).into(); }
    if has("--purse") { g.goals.purse = (g.goals.got.money, 4.); }
    if let Some((y, p)) = get("--look").and_then(|s| s.split_once(',')) { g.look.set(y.parse().unwrap_or(0.)); g.look.tilt = p.parse().unwrap_or(0.); } // in radians, pitch below 0: up
    g.menu.badges(&g.media, (w, h), true)?; if g.menu.cars() { g.menu.fetch(&g.cars, true); g.around = Some(g.car.heading() * RAD + 0.6); } if get("--menu").is_some_and(|p| p == "fly") { g.fly(); if let Some(f) = &mut g.fly { f.go(-1., 1., 0.6, 1.); f.turn(0.4, 0.); } }
    let up = get("--shift").map(|s| s.split(',').filter_map(|x| x.parse::<f64>().ok()).collect::<Vec<_>>()); if let Some(u) = &up { let of = |i: usize, d: f64| u.get(i).copied().unwrap_or(d); g.rise()?; for _ in 0..90 { g.hover(1. / 60., 0., 0.)?; } for _ in 0..of(0, 0.) as usize { g.climb(1); } if let Some(a) = &mut g.above { a.shift.turn(of(2, 0.), of(3, 0.)); } for _ in 0..240 { g.hover(1. / 60., 0., 0.)?; } for _ in 0..(of(1, 0.) * 60.) as usize { g.hover(1. / 60., 1., 0.)?; } g.live(0.02); for _ in 0..30 { g.hover(1. / 60., 0., 0.)?; } for _ in 0..(of(5, 0.).abs() * 60.) as usize { g.hover(1. / 60., 0., of(5, 0.).signum())?; } } // --shift 1,2,0.3,0: the player is above, at this height, has flown so many seconds ahead, turned by so much to the right and down; with a fifth number he then takes the car over that is so near to his own one, 1: the nearest; with a sixth he flies so many seconds to the right at the end, below 0 to the left
    let more: Vec<&str> = get("--menu").map_or(vec![], |p| p.split(',').skip(1).collect()); // --menu main,cars,keys: every further page goes into a file of its own, p-cars.png beside p.png
    g.rest = 0.; g.textures(true)?; let from = g.above.as_ref().map_or(g.car.pos, |a| a.shift.eye); g.city.settle(from, 1e9)?; g.screen.settle(); for _ in 0..40 { g.draw(0., [0.5; 2])?; gpu().end(None)?; } g.draw(0., [0.5; 2])?; let mut img = g.screen.picture(false)?; for p in more { gpu().end(None)?; g.leaf(p)?; g.menu.fetch(&g.cars, true); for _ in 0..12 { g.draw(0., [0.5; 2])?; gpu().end(None)?; } g.draw(0., [0.5; 2])?; let q = g.screen.picture(false)?; let name = file.replace(".png", &format!("-{p}.png")); std::fs::write(&name, png::write(&q)).map_err(|e| format!("{name}: {e}"))?; } let (frames, every) = (num("--frames", 0.)?, num("--every", 4.)? as usize); let input = if has("--slide") { Input { gas: 0., brake: 0., steer: 1., hand: true, boost: false, ram: false } } else if has("--stop") { Input { gas: 0., brake: 1., steer: 0., hand: false, boost: false, ram: false } } else { Input { ram: false, ..input } }; // --ready: the ram is held in --steps and let go; --charge 60: held for so many --frames
    let other = |g: &Game| g.traffic.cars.iter().filter(|c| !has("--truck") || g.kinds[c.model].0 == traffic::RAMP).map(|c| (len(sub(c.pos, g.car.pos)), c.id)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|c| c.1); let chosen = get("--other").and_then(|_| other(&g)); // --truck: only a ramp truck; --other x,y,z: the nearest other car from there (left, up, ahead); --dents 12: hit in front and from the side at so many m/s; --blink -1: its indicator
    if let (Some(id), Ok(v)) = (chosen, num("--dents", 0.)) { if let Some(c) = g.traffic.cars.iter_mut().find(|c| c.id == id) { if v > 0. { let (nose, side) = (add(add(c.pos, c.z, c.size.hi[2]), c.x, 0.4), add(c.pos, c.x, c.size.hi[0])); c.hurt(nose, mulk(c.z, -1.), v, true); c.hurt(side, mulk(c.x, -1.), v * 0.8, true); } } }
    if let (Some(id), Ok(v)) = (chosen, num("--ram", 0.)) { if let Some(c) = g.traffic.cars.iter().find(|c| c.id == id).filter(|_| v > 0.) { let (at, z) = (add(add(c.pos, c.z, if has("--truck") { -24. } else { -12. }), c.x, if has("--truck") { 0. } else { 0.5 }), c.z); g.car.place(&*g.world, at, z[0].atan2(z[2]) / RAD); g.car.vel = mulk(z, v); g.restart(); } } // --ram 25: the player drives into it from behind
    if let Ok(v) = num("--prop", 0.) { if v > 0. { // --prop 20 --tall 1 --nth 3 --bits 5: the player drives into something on the street, at least so tall (m), that breaks into at least so many pieces; --event 1a2b3c4d: that throws this
        let event = get("--event").and_then(|e| u32::from_str_radix(e.trim_start_matches("0x"), 16).ok()); let (tall, nth, bits) = (num("--tall", 0.)?, num("--nth", 0.)? as usize, num("--bits", 0.)? as usize); let near = g.car.pos; let mut all: Vec<_> = g.props.spots().iter().filter(|s| event.is_none_or(|e| s.shots.iter().any(|q| q.event == e)) && s.hi[1] - s.lo[1] >= tall && s.bits.len() >= bits && (s.wet || !has("--hydrant")) && g.world.ground(s.m[3][0], s.m[3][2], s.m[3][1] + 1.).is_some_and(|q| (q.h - s.m[3][1]).abs() < 0.4)).map(|s| s.m[3]).collect(); all.sort_by(|a, b| len(sub(*a, near)).total_cmp(&len(sub(*b, near))));
        if let Some(p) = all.get(nth) { let z = g.car.z; let at = add(add(*p, z, -9.), g.car.x, 0.35); g.car.place(&*g.world, at, z[0].atan2(z[2]) / RAD); g.car.vel = mulk(z, v); g.restart(); }
    } }
    if let Some((n, far)) = get("--token").and_then(|v| { let mut v = v.split(','); Some((v.next()?.parse::<u32>().ok()?, v.next().and_then(|f| f.parse().ok()).unwrap_or(12.))) }) { // --token 3,60: a token hangs 60 m ahead (12 without a number), and the panel and the line of the third one are shown
        let at = add(g.car.pos, g.car.z, far); let y = g.world.ground(at[0], at[2], at[1] + 1.).map_or(at[1], |q| q.h); g.goals.got.tokens.clear(); g.media.tokens.push(dsf::progress::Token { id: u32::MAX, at: [at[0], y, at[2]] }); g.stunts.tell(dsf::stunts::TOKEN, dsf::progress::WORTH); if let Some(p) = dsf::progress::Prize::after(n) { g.hud.wins(p); }
    }
    if let Ok(b) = num("--lies", -1.) { if b >= 0. { (g.model.snow, g.model.drops) = (b, b.min(1.)); } } // so much snow or water on the car
    if let Some(p) = get("--jet") { let p: Vec<f64> = p.split(',').filter_map(|x| x.parse().ok()).collect(); if let [side, ahead] = p[..] { let at = add(add(g.car.pos, g.car.x, side), g.car.z, ahead); let y = g.world.ground(at[0], at[2], at[1] + 1.).map_or(at[1], |q| q.h); g.props.burst([at[0], y, at[2]]); } } // a broken hydrant beside the car
    if let Ok(b) = num("--indicate", 0.) { if b != 0. { g.blink = (b as i8, 0., g.car.heading()); } }
    if let Ok(n) = num("--chase", 0.) { if n > 0. && !g.kinds.is_empty() { g.call_police(n as usize); } } // --chase 2: so many police cars come from behind, with --traffic
    if let Some(n) = up.as_ref().and_then(|u| u.get(4)).filter(|n| **n >= 1.) { let mut near: Vec<(f64, u64)> = g.traffic.cars.iter().map(|c| (len(sub(c.pos, g.car.pos)), c.id)).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); let (far, id) = *near.get(*n as usize - 1).ok_or("--shift: no such car")?; let was = g.name(); g.take_over(id)?; println!("from {was} into {}, {far:.0} m away, {:.0} km/h", g.name(), g.car.speed() * 3.6); }
    if let Some(p) = get("--photo") { // round, height (radians), distance, tilt, angle, blur 0-10, hour 0-4 (below 0: as it is), size 0-2
        let v: Vec<f64> = p.split(',').filter_map(|x| x.parse().ok()).collect(); let [a, up, far, tilt, angle, soft, hour, size] = v[..] else { return Err("--photo: round,height,distance,tilt,angle,blur,hour,size".into()) }; let page = g.menu.open; if g.menu.open { g.menu.open = false; } if get("--menu").is_none() { g.looks.now = if g.screen.look.rich { render::MODERN } else { 0 }; g.looks.all[g.looks.now] = g.screen.look; }
        gpu().end(None)?; g.frozen = true; g.photo_do(photo::Do::Open)?; if let Some(p) = &mut g.photo { (p.round, p.tilt, p.soft, p.size, p.sun) = (Some([a, up, far]), tilt, soft as usize, (size as usize).min(2), Some(hour).filter(|h| *h >= 0.)); } if let Some(f) = &mut g.fly { f.fov = angle; } g.aim([0.; 2], [0.; 3], 1., 0.); g.overlay(); g.screen.anew();
        let t = Instant::now(); img = if page { g.menu.open = true; g.screen.cut(); for _ in 0..40 { g.draw(0., [0.5; 2])?; gpu().end(None)?; } g.draw(0., [0.5; 2])?; g.screen.picture(false)? } else { g.still()? }; println!("photo {}x{} in {:.2} s", img.w, img.h, t.elapsed().as_secs_f64()); }
    let portrait = get("--portrait").and_then(|n| n.parse::<usize>().ok()); // a picture of one of the people
    if frames > 0. { let t = Instant::now(); let mut parts: Vec<(&str, f64)> = vec![]; let (mut worst, mut slow) = (0f64, vec![]); let held = num("--charge", 0.)?; for i in 0..frames as usize { let one = Instant::now(); let (time, input) = (every as f64 / 240., g.driver(input)); let pace = if up.is_some() { g.hover(time, 0., 0.)? } else { 1. }; let steps = if up.is_some() { g.rest += time * pace; let n = (g.rest / STEP) as usize; g.rest -= n as f64 * STEP; n } else { every }; for _ in 0..steps { g.step(Input { ram: (i as f64) < held, ..input }); } g.live(time * pace); if let Some([a, b, c, d, e, h, w]) = get("--view").and_then(|s| <[f64; 7]>::try_from(s.split(',').filter_map(|x| x.parse().ok()).collect::<Vec<f64>>()).ok()) { g.view = Some(([a, b, c], [d, e, h], w)); } /* from, to, angle */ if let Some(c) = chosen.and_then(|id| g.traffic.cars.iter_mut().find(|c| c.id == id)) { if let Ok(b) = num("--blink", 0.) { if b != 0. { c.blink = b as i8; } } let q: Vec<f64> = get("--other").unwrap().split(',').filter_map(|x| x.parse().ok()).collect(); if let [x, y, z] = q[..] { g.view = Some((add(add(add(c.pos, c.x, x), [0., 1., 0.], y), c.z, z), add(c.pos, [0., 0.6, 0.], 1.), 45.)); } } if let (Some(q), Some(m), Some(c)) = (get("--portrait").map(|s| s.split(',').filter_map(|x| x.parse::<f64>().ok()).collect::<Vec<_>>()).filter(|q| q.len() == 7), g.painter.body(), g.seat) { let p = |v: V3| [0, 1, 2].map(|k| m[k] * v[0] + m[k + 4] * v[1] + m[k + 8] * v[2] + m[k + 12]); g.view = Some((p(add(c.rim.mid, [q[0], q[1], q[2]], 1.)), p(add(c.rim.mid, [q[3], q[4], q[5]], 1.)), q[6])); } /* from, to: metres from the middle of the steering wheel (left, up, ahead), then the angle of view */ else if let (Some("driver" | "side" | "hands" | "grip" | "palm" | "legs"), Some(m), Some(Seat { at: seat, .. })) = (get("--portrait").map(|s| s.as_str()), g.painter.body(), g.seat) { let p = |v: V3| [0, 1, 2].map(|k| m[k] * v[0] + m[k + 4] * v[1] + m[k + 8] * v[2] + m[k + 12]); let off = if get("--portrait").map(|s| s.as_str()) == Some("side") { [1.9, 0.75, 0.3] } else { [0.5, 0.95, 2.4] }; g.view = Some(if get("--portrait").map(|s| s.as_str()) == Some("legs") { (p(add(seat, [1.5, -0.22, 1.5], 1.)), p(add(seat, [0., -0.12, 0.55], 1.)), 50.) } else if get("--portrait").map(|s| s.as_str()) == Some("hands") { (p(add(seat, [0.02, 0.80, -0.06], 1.)), p(add(seat, [0., 0.44, 0.42], 1.)), 55.) } else if get("--portrait").map(|s| s.as_str()) == Some("palm") { (p(add(seat, [-0.04, 0.66, 0.16], 1.)), p(add(seat, [-0.17, 0.51, 0.42], 1.)), 34.) } else if get("--portrait").map(|s| s.as_str()) == Some("grip") { (p(add(seat, [0.16, 0.74, 0.86], 1.)), p(add(seat, [0., 0.56, 0.45], 1.)), 45.) } else { (p(add(seat, off, 1.)), p(add(seat, [0., 0.35, 0.15], 1.)), 40.) }); } if let Some(n) = portrait { if let Some(w) = g.walkers.as_ref().and_then(|w| w.all.get(n)) { let side = roads::right(w.z); g.view = Some((add(add(add(w.pos, side, 2.6), w.z, 1.6), [0., 1.3, 0.], 1.), add(w.pos, [0., 0.95, 0.], 1.), 42.)); } } g.draw(every as f64 / 240., [0.5; 2])?; if let (Some(f), true) = (get("--between"), i + 1 == frames as usize) { let p = g.screen.picture(true)?; std::fs::write(f, png::write(&p)).map_err(|e| format!("{f}: {e}"))?; } gpu().end(None)?; let ms = one.elapsed().as_secs_f64() * 1e3; worst = worst.max(ms); if ms > 9. { let most = gpu().times().into_iter().max_by(|a, b| a.1.total_cmp(&b.1)); slow.push(format!("{i}: {ms:.1}, most: {} {:.1}", most.map_or("", |m| m.0), most.map_or(0., |m| m.1))); } for (n, v) in gpu().times() { match parts.iter_mut().find(|p| p.0 == n) { Some(p) => p.1 += v / frames, None => parts.push((n, v / frames)) } } } println!("{:.2} ms a frame, longest {worst:.1} (over 9 ms: {slow:?}); card {:.2}: {}", t.elapsed().as_secs_f64() * 1000. / frames, parts.iter().map(|p| p.1).sum::<f64>(), parts.iter().map(|t| format!("{} {:.2}", t.0, t.1)).collect::<Vec<_>>().join(", ")); g.draw(1. / 60., [0.5; 2])?; img = g.screen.picture(false)?;
        if let Some(n) = get("--truth").and_then(|n| n.parse::<usize>().ok()) { gpu().end(None)?; g.screen.cut(); for _ in 0..n { g.draw(0., [0.5; 2])?; gpu().end(None)?; } g.draw(0., [0.5; 2])?; img = g.screen.picture(false)?; } } // the same moment, the light from around as the mean of n frames: what a denoiser should get
    if let Ok(far) = num("--away", 0.) { if far > 0. { // --away 1500: what the --frames broke, then so many metres away and back again; do the things stand?
        let home = g.car.pos; let steps = (far / 100.).ceil() as i32; gpu().end(None)?; println!("before: {} lie, broken {:?}", g.props.fallen(), g.props.broken()); let mut told = false;
        for k in (0..=steps).chain((0..steps).rev()) { g.car.pos = add(home, g.car.z, k as f64 * far / steps as f64); g.city.settle(g.car.pos, 300.)?; g.restart(); for _ in 0..2 { g.draw(0., [0.5; 2])?; gpu().end(None)?; } if !told && g.props.fallen() == 0 { told = true; println!("everything stands again {:.0} m away", len(sub(g.car.pos, home))); } }
        println!("after: {} lie, broken {:?}", g.props.fallen(), g.props.broken()); gpu().end(None)?; g.car.pos = add(home, g.car.z, -14.); g.city.settle(g.car.pos, 1e9)?; g.debris.clear(); g.restart(); for _ in 0..30 { g.draw(0., [0.5; 2])?; gpu().end(None)?; } g.draw(0., [0.5; 2])?; img = g.screen.picture(false)?;
    } }
    if let Some(t) = g.screen.redrawn() { println!("{t}"); }
    if has("--vr") { // both eyes of a pretended headset side by side, and the sheet in a file of its own; --behind: the camera behind the car. DSF_HEAD turns the head
        g.behind = has("--behind"); g.looks.all[g.looks.now] = g.screen.look; gpu().end(None)?; let mut x = Headset::new((w as u32, h as u32))?; let n = num("--frames", 0.)?.max(40.) as usize; let (mut i, mut parts) = (0, vec![]); let t = Instant::now();
        while i < n { x.step(); let Some(e) = x.wait()? else { continue }; i += 1; if !g.frozen { for _ in 0..3 { g.step(input); } g.live(3. * STEP); } g.worn(&mut x, e, 3. * STEP, [0.5; 2], (w, h))?;
            if i == n { let (a, b) = (g.screen.picture(false)?, { g.screen.swap(); let b = g.screen.picture(false); g.screen.swap(); b? }); let row = a.w * 4; img = png::Image { w: a.w * 2, h: a.h, px: a.px.chunks(row).zip(b.px.chunks(row)).flat_map(|(a, b)| [a, b].concat()).collect() }; if let Some(s) = &g.screen.sheets { for (k, end) in [(0, "sheet"), (1, "window")] { std::fs::write(file.replace(".png", &format!("-{end}.png")), png::write(&png::Image { w: s[k].w as usize, h: s[k].h as usize, px: s[k].read()? })).map_err(|e| e.to_string())?; } } }
            else if i == n - 1 { parts = gpu().times(); } gpu().end(None)?; x.done(Some(g.hung()))?; }
        let (frames, layers, wrong) = xr::pretend::report(); println!("headset: {frames} frames, layers {layers:?}, {:.2} ms a frame, card {:.2} ms, mistakes {wrong:?}", t.elapsed().as_secs_f64() * 1e3 / n as f64, parts.iter().map(|p| p.1).sum::<f64>()); }
    println!("loaded in {:.2} s; {}; Vulkan errors: {}; card memory {:?} MB; car {:?}, {:.1} km/h", loaded.as_secs_f64(), gpu().about, gpu::mistakes(), gpu().memory(), g.car.pos.map(|x| (x * 1e3).round() / 1e3), g.car.speed() * 3.6);
    std::fs::write(file, png::write(&img)).map_err(|e| format!("{file}: {e}"))
}

/// For somebody whose pad does not work: what SDL sees of it
fn pads(seconds: f64) {
    let mut p = Pads::new(); println!("SDL3: {}", if p.ready() { "ready" } else { "not there" }); let (began,) = (Instant::now(),); let mut seen = String::new();
    while began.elapsed().as_secs_f64() < seconds { for e in p.step(true) { if let Event::Down(k) = e { println!("{} down: {}", k - PAD, controls::button(k, p.first().map_or(Kind::Xbox, |f| f.1))); } } let now = p.first().map_or("no pad".into(), |f| format!("{} ({:?}), Shift is on {}", f.0, f.1, { let mut c = Controls::default(); c.pad = Some(f.1); c.name(Action::Shift) })); if now != seen { println!("{now}"); seen = now; } std::thread::sleep(std::time::Duration::from_millis(8)); }
}

fn load_mission_catalog() -> Res<(Vec<String>, Vec<(u32, u32)>)> {
    let game = data::need_game()?;
    dsf::missions::NativeMissions::new(&game)?.catalog_names()
}

fn mission_catalog() -> &'static (Vec<String>, Vec<(u32, u32)>) {
    static CATALOG: std::sync::OnceLock<(Vec<String>, Vec<(u32, u32)>)> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| load_mission_catalog().unwrap_or_else(|e| {
        dsf::log::note(&format!("Mission catalog: {e}"));
        (Vec::new(), Vec::new())
    }))
}

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect(); let a = dsf::sdk::film_words(given.clone()); if a != given { system::console(); } if let Some(l) = a.iter().position(|x| x == "--language").and_then(|i| a.get(i + 1)) { let Some(l) = dsf::lang::named(l) else { eprintln!("--language: one of {}", dsf::lang::ALL.map(|l| l.0).join(", ")); std::process::exit(2) }; dsf::lang::set(l); } let pack = a.iter().position(|x| x == "--pack").map(|i| a.get(i + 1)); let remote = a.iter().any(|x| x == "--remote"); let icons = a.iter().any(|x| x == "--icons"); let has = |n: &str| a.iter().any(|x| x == n); let films = has("--try") || has("--play") || has("--film") || has("--drive") || has("--takes") || has("--cast") || has("--direct") || has("--check") || has("--scenes"); let quiet = remote || icons || films || pack.is_some() || a.iter().any(|x| x == "--shot");
    if has("--list-missions") || has("--list-dares") {
        system::console();
        let (names, dares) = match load_mission_catalog() {
            Ok(catalog) => catalog,
            Err(e) => { eprintln!("Mission catalog: {e}"); system::leave(1); }
        };
        if has("--list-missions") { for name in names { println!("{name}"); } }
        if has("--list-dares") { for (id, _) in dares { println!("{id}"); } }
        return;
    }
    if has("--mission") && a.iter().position(|x| x == "--mission").and_then(|i| a.get(i+1)).is_none() {
        system::console(); eprintln!("--mission requires a name"); system::leave(2);
    }
    // a switch that nobody knows never opens the game: a script written for a newer program would otherwise start it with a window and sound
    if !quiet && !["--mod", "--update", "--pads"].iter().any(|x| has(x)) { if let Some(x) = a.iter().find(|x| x.starts_with("--") && !["--resume", "--vr", "--language", "--mods", "--missions", "--mission", "--dare"].contains(&x.as_str())) { system::console(); eprintln!("{x}: this program has no such switch"); system::leave(2); } }
    if let Some(kind) = if has("--pads") { None } else if !quiet { Some("window") } else { [("--film", "film"), ("--play", "play"), ("--drive", "drive"), ("--remote", "remote")].iter().find(|k| has(k.0)).map(|k| k.1) } { dsf::log::start(kind); } // pictures for the tests are too many
    if let Some(i) = a.iter().position(|x| x == "--mod") { system::console(); let done = dsf::sdk::run(&a[i + 1..]); if let Err(e) = &done { eprintln!("{e}"); } system::leave(done.is_err() as u32); } // for those who make mods
    if let Some(i) = a.iter().position(|x| x == "--update") { system::console(); let done = dsf::update::run(&a[i + 1..]); if let Err(e) = &done { eprintln!("{e}"); } system::leave(done.is_err() as u32); }
    if has("--pads") { return pads(a.iter().position(|x| x == "--pads").and_then(|i| a.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(20.)); }
    { let named = a.iter().position(|x| x == "--mods").and_then(|i| a.get(i + 1)); match named { Some(l) => dsf::mods::start(&l.split(',').map(String::from).collect::<Vec<_>>()), None => {} } } // pictures for the tests: only the mods that are named
    let done = if let Some(to) = pack { to.ok_or("--pack needs a file name".to_string()).and_then(|to| { let all = data::everything(&data::need_game()?)?; println!("{} files, {} bytes", all.len(), bundle::pack(Path::new(to), &all)?); Ok(()) }) } else if icons { data::need_game().and_then(|d| { gpu::start(None)?; let mut g = Game::load(&d, 62, 0, 1)?; let to = icons::file(&g.cars).ok_or("the program does not know where it is")?; g.icons(&to, &|_| ()) }) } else if has("--cast") { data::need_game().and_then(|d| troupe::list(&d)) } else if has("--scenes") { data::need_game().and_then(|d| studio::scenes(&d, a.iter().position(|x| x == "--scenes").and_then(|i| a.get(i + 1)))) } else if has("--takes") { studio::tell(a.iter().position(|x| x == "--takes").and_then(|i| a.get(i + 1))) } else if has("--check") { studio::check(&a) } else if has("--direct") { studio::direct(&a) } else if has("--film") { data::need_game().and_then(|d| studio::run(&d, &a)) } else if has("--try") { data::need_game().and_then(|d| play::trial(&d, &a)) } else if has("--play") { data::need_game().and_then(|d| play::run(&d, &a)) } else if has("--drive") { data::need_game().and_then(|d| studio::drive(&d, &a)) } else if remote { data::need_game().and_then(|d| remote::run(&d)) } else if quiet { data::need_game().and_then(|d| shot(&d, &a)) } else { start(a.iter().position(|x| x == "--resume").and_then(|i| a.get(i + 1)).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect::<Vec<f64>>()).filter(|n| n.len() == 21)) };
    dsf::log::rest(); if !quiet && done.is_ok() { dsf::telemetry::ended(); } dsf::log::note(&done.as_ref().map_or_else(|e| format!("ended with a mistake: {e}"), |_| "ended".into()));
    if let Err(e) = done { if quiet { dsf::log!("Error: {e}"); } else { let sends = dsf::telemetry::stopped(); system::complain(&e); dsf::telemetry::wait(sends); } system::leave(1); } system::leave(0)
}
fn start(from: Option<Vec<f64>>) -> Res<()> {
    if !std::env::args().any(|a| a == "--language") { dsf::lang::set(dsf::lang::kept()); } // pictures for the tests are English, whatever the user has chosen
    dsf::telemetry::begin(); dsf::update::begin(); dsf::safe::begin(from.is_some()); if !std::env::args().any(|a| a == "--mods") { dsf::mods::start(&if dsf::safe::no_mods() { vec![] } else { dsf::mods::wanted() }); } // before the card is opened
    let game = match data::find_game() { Some(d) => d, None => {
        let found = data::installed().filter(|d| system::ask(&format!("Driver: San Francisco was found here:\n{}\n\nUse this copy? ReDSF only reads it. No: choose another folder.", d.display()))); if let Some(d) = &found { data::remember(d); }
        let Some(d) = found.or_else(data::choose_game) else { return Ok(()) }; d
    } };
    let a: Vec<String> = std::env::args().collect(); let vr = a.iter().position(|x| x == "--vr"); let no = vr.and_then(|i| xr::begin(a.get(i + 1).is_some_and(|x| x == "pretend")).err()); // before the graphics card is opened
    let win = Window::new("ReDSF")?; if let Some(e) = no { win.say("VR", &format!("The headset cannot be used, so the game goes on in the window.\n\n{e}")); } play(win, &game, from)
}
