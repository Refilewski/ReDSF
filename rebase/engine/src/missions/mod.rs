//! Missions and dares: the game's own compiled scripts run in a Lua of their own, 120 steps a second, and this is the engine they ask. The rules, the goals, the texts and the results are theirs; nothing of them is in the repository.
//! A function of the engine that is not built stops the mission and is named (host.lua says which may be missing without harm). Which dares can be played: `Missions::dares`.
//! Begun as pull request 13 by masterpasta2009 (Lewis Vigus), whose reading of the scripts, roads and rays is still here; rewritten since.
pub mod devmenu; mod driving; mod lua; pub mod marked; pub mod markers; mod natives; pub mod places; mod scripts; mod world;
use crate::{collision::World, map::hotspot::Disc, math::*, pack::Res, vehicle::{Input, Vehicle, BODY}};
use lua::{Value, Vm}; use markers::Signs; use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Arc, Mutex}};

/// The clock of the scripts
pub const TICK: f64 = 1. / 120.;
/// place and heading (radians) where it begins; text: the number of the game's own text, numbers: what stands in its holes; lacks: what it needs and is not built, empty when it can be played
#[derive(Clone, Debug, PartialEq)] pub struct Dare { pub id: u32, pub chapter: u32, pub kind: String, pub text: u32, pub numbers: Vec<f64>, pub at: V3, pub heading: f64, /* willpower for the one who wins it */ pub pays: u32, pub lacks: Vec<String>, /* which picture it has (feedbackSystem.previewScreen), the text of HINT */ pub icon: String, pub hint: u32, /* the camera of its preview: where, where to, how wide in radians */ pub from: V3, pub look: V3, pub wide: f64 }
/// The dare that runs. counts: false while it waits after it was lost; left: seconds, when it has a limit and the clock runs; limit: that limit; again: the scripts ask whether to try once more
#[derive(Clone, Debug, PartialEq)] pub struct Now { pub id: u32, pub counts: bool, pub text: u32, pub numbers: Vec<f64>, pub percent: f64, pub left: Option<f64>, pub limit: Option<f64>, pub again: bool, /* texts the scripts show meanwhile: in the middle of the screen, and behind HINT */ pub prompt: Option<u32>, pub hint: Option<u32> }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum End { Won(/* willpower */ u32), Lost, Left }
/// A blow on the player's car. force: N·s; up, along: how far the push points up in the world and along the car's own axis
#[derive(Clone, Debug, PartialEq)] pub struct Blow { /* number and model of the other car */ pub car: Option<(u64, u32)>, /* N s: the whole impulse, as the game tells its scripts (0x4996D0, 0x62D040), so with `vehicle::BODY` */ pub force: f64, pub up: f64, pub along: f64, pub side: &'static str, /* on what he tows, not on his own car */ pub towed: bool }
impl Blow {
    fn side(at: V3, c: &Vehicle) -> &'static str { let (l, h) = (c.lo[2], c.hi[2]); if at[2] > mix(l, h, 0.8) { "Front" } else if at[2] < mix(l, h, 0.2) { "Behind" } else { "Side" } }
    /// What the car hit in its last step beside other cars
    pub fn walls(c: &Vehicle) -> Vec<Blow> { c.blows.iter().filter(|b| !b.3).map(|b| { let up = c.x[1] * b.1[0] + c.y[1] * b.1[1] + c.z[1] * b.1[2]; Blow { car: None, force: b.2 * c.mass * BODY, up, along: b.1[1], side: Self::side(add(b.0, c.com, -1.), c), towed: false } }).collect() }
    /// Another car: where, in the world, and the push on it
    pub fn other(c: &Vehicle, id: u64, model: u32, at: V3, push: V3) -> Blow { let q = sub(at, c.pos); let n = norm(push); Blow { car: Some((id, model)), force: len(push) * BODY, up: -n[1], along: -dot(n, c.y), side: Self::side([dot(q, c.x), dot(q, c.y), dot(q, c.z)], c), towed: false } }
    /// Another car against what the player tows
    pub fn behind(c: &crate::traffic::Other, id: u64, model: u32, at: V3, push: V3) -> Blow { let z = dot(sub(at, c.pos), c.z); let n = norm(push); let (l, h) = (c.size.lo[2], c.size.hi[2]); Blow { car: Some((id, model)), force: len(push) * BODY, up: -n[1], along: -dot(n, c.y), side: if z > mix(l, h, 0.8) { "Front" } else if z < mix(l, h, 0.2) { "Behind" } else { "Side" }, towed: true } }
}
/// The player's car at this moment. drift, jump: how far the one that runs has gone, in metres (stunts.rs); heading: radians; damage: 1 is a wreck
#[derive(Clone, Copy, Debug)] pub struct Car { pub at: V3, pub heading: f64, pub speed: f64, pub top: f64, pub off_road: usize, pub camera: usize, pub with_flow: bool, pub damage: f64, pub drift: Option<f64>, pub jump: Option<f64> }
impl Car { pub fn of(c: &Vehicle, damage: f64, drift: Option<f64>, jump: Option<f64>) -> Car { Car { at: c.pos, heading: c.heading().to_radians(), speed: c.speed(), top: c.p(160) * 0.44701925, off_road: driving::off_road(c), camera: 0, with_flow: true, damage, drift, jump } } }

pub struct Missions { vm: Vm, deck: Option<(u64, V3)>, /* what the scripts know to hang on the car; None: they are told again */ tow: Option<Option<u64>>, away: Vec<u64>, rest: f64, pub signs: Signs, /* the dark discs the scripts lay on the road */ pub discs: Vec<Disc>, /* cars and trailers the map of the game marks by itself */ pub marked: marked::Marked, now: Option<Now>, /* the screen of a won dare is shown */ pub screen: bool, was: [Option<f64>; 2], pub ends: Vec<(u32, End)>, /* a course: where the car was, gates behind it */ road: Option<(Option<V3>, usize)> }
fn all(v: V3) -> Vec<Value> { v.iter().map(|x| (*x).into()).collect() }
fn id(t: &str) -> u32 { t.strip_prefix("ID:").and_then(|t| t.parse().ok()).unwrap_or(0) }
fn numbers(v: &Value) -> Vec<f64> { v.list().iter().filter_map(Value::number).collect() }

/// Scripts and what they expect from the engine, read once for each game folder
struct Files { chunks: HashMap<(String, String), Vec<u8>>, natives: String }
fn files(game: &Path) -> Res<Arc<Files>> {
    static KEPT: Mutex<Option<(PathBuf, Arc<Files>)>> = Mutex::new(None); let mut kept = KEPT.lock().map_err(|e| e.to_string())?; if let Some((p, f)) = &*kept { if p == game { return Ok(f.clone()); } }
    let chunks = scripts::read(game)?; let natives = natives::discover(chunks.values())?; let f = Arc::new(Files { chunks, natives }); *kept = Some((game.into(), f.clone())); Ok(f)
}
/// The engine's functions and properties as others wrote them down (xob0t, MIT); only the names go to Lua
const API: &str = include_str!("../../../lib/driversf-forza/research/lua-api.tsv");

impl Missions {
    /// Starts the game's scripts as far as free driving. Takes about a second. miles: the texts of this language speak of miles; the scripts turn their numbers into what it says while they load
    pub fn new(game: &Path, world: Arc<World>, miles: bool) -> Res<Missions> { let mut m = Self::read(game, world, miles)?; m.vm.call("mission_boot", &[])?; Ok(m) }
    /// The scripts are there, no session has begun
    fn read(game: &Path, world: Arc<World>, miles: bool) -> Res<Missions> {
        let files = files(game)?; let roads = world::Queries::new(crate::roads::Roads::read(game)?); roads.attach(world); let mut vm = Vm::new(roads)?;
        for ((pack, path), b) in &files.chunks { vm.keep(&format!("{pack}:{path}"), b)?; }
        let cars = crate::cars::Garage::open(&game.join("Install/dngvehicles.sp"))?.list.iter().map(|c| format!("{}\t{}", c.id, c.model)).collect::<Vec<_>>().join("\n");
        // engine.lua and world.lua read these three files; here they are texts in memory
        vm.run(b"local given = {} function mission_file(name, text) given[name] = text end io = { lines = function(name) return assert(given[name], name):gmatch('[^\\r\\n]+') end } function dofile(name) assert(name == 'vec.lua') end", "files")?;
        let api = API.lines().map(|l| l.splitn(4, '\t').take(3).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n"); let natives = files.natives.lines().map(|n| format!("1\t{n}\t")).collect::<Vec<_>>().join("\n");
        for (name, text) in [("out/natives.tsv", natives), ("../lib/driversf-forza/research/lua-api.tsv", api), ("out/cars.tsv", cars)] { vm.call("mission_file", &[name.into(), text.as_str().into()])?; }
        for (name, text) in [("vec.lua", include_str!("../../../missions/vec.lua")), ("engine.lua", include_str!("../../../missions/engine.lua")), ("world.lua", include_str!("../../../missions/world.lua"))] { vm.run(text.as_bytes(), name)?; }
        vm.run(b"io, dofile, mission_file = nil, nil, nil", "files")?; vm.run(if miles { b"missionMiles = true" } else { b"missionMiles = false" }, "miles")?;
        for (name, text) in [("host.lua", include_str!("host.lua")), ("markers.lua", include_str!("markers.lua")), ("dares.lua", include_str!("dares.lua"))] { vm.run(text.as_bytes(), name)?; }
        Ok(Missions { vm, deck: None, tow: None, away: vec![], rest: 0., signs: Signs::default(), discs: vec![], marked: Default::default(), now: None, screen: false, was: [None; 2], ends: vec![], road: None })
    }
    /// All dares of the game, in the order of their chapters
    pub fn dares(&mut self) -> Res<Vec<Dare>> {
        let list = self.vm.call("mission_dares", &[])?; let mut l = list.list().iter().map(|d| -> Option<Dare> { let d = d.list(); let n = |i: usize| d.get(i)?.number(); Some(Dare { id: n(0)? as u32, chapter: n(1)? as u32, kind: d.get(2)?.text()?.into(), text: id(d.get(3)?.text()?), numbers: numbers(d.get(4)?), at: numbers(d.get(5)?).try_into().ok()?, heading: n(6)?, pays: n(8)? as u32, lacks: d.get(7)?.list().iter().filter_map(|t| t.text().map(Into::into)).collect(), icon: d.get(9)?.text()?.into(), hint: id(d.get(10)?.text()?), from: numbers(d.get(11)?).get(..3)?.try_into().ok()?, look: numbers(d.get(11)?).get(3..6)?.try_into().ok()?, wide: *numbers(d.get(11)?).get(6)? }) }).collect::<Option<Vec<_>>>().ok_or("a dare that cannot be read")?;
        l.sort_by_key(|d| (d.chapter, d.id)); Ok(l)
    }
    /// What the scripts tell the player he lacks: the Thrill Cam (ability 7 of the garage), a larger bar for the boost (0-3), a car transporter
    pub fn owns(&mut self, thrill: bool, bar: usize, transporter: bool) -> Res<()> { self.vm.call("mission_owns", &[thrill.into(), (bar as f64).into(), transporter.into()]).map(|_| ()) }
    /// A dare was won before, in this game or an earlier one: a lost dare asks before it begins again
    pub fn has_won(&mut self) -> Res<()> { self.vm.call("mission_has_won", &[]).map(|_| ()) }
    /// The key beside "retry?". false: nothing was asked
    pub fn again(&mut self) -> Res<bool> { let yes = self.vm.call("mission_dare_again", &[])?.yes(); self.results()?; self.ends.retain(|e| e.1 != End::Left); self.look()?; Ok(yes) }
    /// Begins a dare in this car. Put the player's car at `Dare::at` first
    /// Returns the camera the script asks for: 3 the driver's eyes, 4 Thrill Cam
    pub fn dare(&mut self, id: u32, model: u32, car: &Car) -> Res<Option<usize>> { self.take(model, car)?; self.away.clear(); let eye = self.vm.call("mission_dare_start", &[(id as f64).into()])?.text().map(|t| if t == "ThrillCam" { 4 } else { 3 }); self.ends.clear(); self.look()?; Ok(eye) }
    pub fn stop(&mut self) -> Res<()> { self.leave_deck(None)?; self.away.clear(); self.vm.call("mission_dare_stop", &[])?; self.vm.call("mission_course_stop", &[])?; self.road = None; self.signs.clear(); self.discs.clear(); self.marked = Default::default(); self.results()?; self.look() }
    /// The player sits in another car now, as after Shift
    pub fn take(&mut self, model: u32, c: &Car) -> Res<()> { self.switch(model, c, None, None) }
    /// The traffic number assigned on leaving and the one selected in Shift.
    /// Keep all 64 bits as text across the float32 Lua boundary.
    pub fn switch(&mut self, model: u32, c: &Car, leaving: Option<u64>, entering: Option<u64>) -> Res<()> {
        self.leave_deck(None)?; self.tow = None;
        if let Some(id) = entering { self.away.retain(|i| *i != id); }
        if let Some(id) = leaving { self.away.push(id); }
        self.was = [None; 2];
        let key = |n: Option<u64>| n.map_or(Value::Nil, |id| Value::Text(id.to_string()));
        let mut a = vec![(model as f64).into(), key(leaving), key(entering)];
        a.extend(c.pose());
        self.vm.call("mission_take", &a).map(|_| ())
    }
    /// The player is above the city in Shift
    pub fn rise(&mut self) -> Res<()> { self.leave_deck(None)?; self.vm.call("mission_rise", &[]).map(|_| ()) }
    pub fn now(&self) -> Option<&Now> { self.now.as_ref() }
    /// The gates of one of the game's routes, to look at and drive through; no mission (markers.lua). In this car. Returns where each stands and its heading. Names: files in RouteData of that package
    pub fn course(&mut self, model: u32, car: &Car, package: &str, name: &str, /* a column of light instead of each gate, as an open race has them */ open: bool) -> Res<Vec<(V3, f64)>> { self.take(model, car)?; let l = self.vm.call("mission_course", &[package.into(), name.into(), (if open { "Hotspot" } else { "Checkpoint Gate" }).into()])?; self.road = Some((None, 0)); l.list().iter().map(|g| <[f64; 4]>::try_from(numbers(g)).map(|g| ([g[0], g[1], g[2]], g[3])).map_err(|_| "a gate that cannot be read".into())).collect() }
    /// A course of split screen: its gates, the signs at each of them, and where the cars start. names: the file, the route, its start
    pub fn race_course(&mut self, model: u32, car: &Car, package: &str, [file, name, start]: [&str; 3]) -> Res<(Vec<crate::race::Gate>, Vec<Signs>, (V3, f64))> {
        self.stop()?;
        self.take(model, car)?;
        let of = |v: &Value| <[f64; 4]>::try_from(numbers(v)).map(|g| ([g[0], g[1], g[2]], g[3])).map_err(|_| "a gate that cannot be read".to_string());
        let list = self.vm.call("mission_course", &[package.into(), name.into(), "Checkpoint Gate".into(), file.into()])?;
        let done = (|| {
            let start = of(&self.vm.call("mission_course_start", &[start.into()])?)?;
            let (mut gates, mut signs) = (vec![], vec![]);
            for g in list.list() {
                let (at, heading) = of(g)?;
                self.signs.clear();
                let now = self.vm.call("mission_markers", &[])?;
                self.signs.tell(&now, TICK)?;
                signs.push(self.signs.taken());
                let wide = self.vm.call("mission_course_next", &[])?.number().unwrap_or(18.);
                gates.push(crate::race::Gate { at, heading, wide });
            }
            Ok((gates, signs, start))
        })();
        self.stop()?;
        done
    }
    /// A route of a file of the package: its places, and the line of the streets it goes over
    #[allow(clippy::type_complexity)]
    pub fn course_line(&mut self, roads: &crate::roads::Roads, package: &str, file: &str, name: &str) -> Res<(Vec<(V3, f64)>, Vec<V3>)> {
        let all = self.vm.call("mission_course_line", &[package.into(), file.into(), name.into()])?;
        let [places, streets] = all.list() else { return Err("a route that cannot be read".into()) };
        let places = places.list().iter().map(|v| <[f64; 4]>::try_from(numbers(v)).map(|g| ([g[0], g[1], g[2]], g[3])).map_err(|_| "a place that cannot be read".to_string())).collect::<Res<_>>()?;
        let names = streets.list().iter().map(|s| { let s = s.list(); Some((s.first()?.text()?.to_string(), s.get(1)?.yes())) }).collect::<Option<Vec<_>>>().ok_or("a street that cannot be read")?;
        Ok((places, chauffeur::streets(roads, &names).ok_or("a route over a street that is not on the map")?))
    }
    /// How many gates of the course are behind the car
    pub fn gates(&self) -> Option<usize> { self.road.map(|r| r.1) }
    /// What Stunts credited and which standing props the player actually knocked down.
    /// No garage rent, tokens, purchases or changes to the purse enter this stream.
    pub fn driving(&mut self, earned: u32, smashed: &[u32]) -> Res<()> {
        if earned > 0 { self.vm.call("mission_income", &[(earned as f64).into()])?; }
        for &i in smashed {
            if i != crate::props::NOTHING { self.vm.call("mission_smash", &[(i as f64).into()])?; }
        }
        Ok(())
    }
    /// Functions of the engine that the scripts called and that are not built
    pub fn missing(&mut self) -> Res<Vec<String>> { Ok(self.vm.call("mission_missing", &[])?.list().iter().filter_map(|t| t.text().map(Into::into)).collect()) }
    /// dt in seconds of the city. An error ends the mission: the scripts do not go on after one
    pub fn step(&mut self, dt: f64, input: Input, car: &Car, blows: &[Blow]) -> Res<()> {
        if !(0. ..1.).contains(&dt) { return Err(format!("a step of {dt} s")); }
        for b in blows { self.blow(b)?; }
        self.rest += dt; while self.rest + 1e-9 >= TICK { self.rest -= TICK; self.tick(input, car)?; } Ok(())
    }
    fn blow(&mut self, b: &Blow) -> Res<()> {
        let (id, model) = b.car.unwrap_or_default(); self.vm.call("mission_blow", &[if b.car.is_some() { "Vehicle" } else { "Static" }.into(), b.force.into(), b.up.into(), b.along.into(), b.side.into(), id.to_string().as_str().into(), (model as f64).into(), b.towed.into()]).map(|_| ())
    }
    fn tick(&mut self, i: Input, c: &Car) -> Res<()> {
        for (k, (name, now)) in [("mission_drift", c.drift), ("mission_jump", c.jump)].into_iter().enumerate() { let was = std::mem::replace(&mut self.was[k], now); let (state, far) = match (was, now) { (None, Some(d)) => { self.vm.call(name, &["start".into(), d.into()])?; ("on", d) } (Some(_), Some(d)) => ("on", d), (Some(d), None) => ("end", d), _ => continue }; self.vm.call(name, &[state.into(), far.into()])?; }
        self.vm.call("mission_input", &[i.gas.into(), i.brake.into(), i.steer.into(), i.hand.into(), i.boost.into(), i.ram.into()])?; self.vm.call("mission_step", &c.pose())?;
        if let Some((was, n)) = &mut self.road { if let Some(a) = was.replace(c.at) { *n = self.vm.call("mission_course_drive", &[a[0].into(), a[2].into(), c.at[0].into(), c.at[2].into()])?.number().unwrap_or(0.) as usize; } }
        let list = self.vm.call("mission_markers", &[])?; self.signs.tell(&list, TICK)?;
        self.discs = self.vm.call("mission_discs", &[])?.list().iter().filter_map(|v| { let v = v.list(); let n = |i: usize| v.get(i).and_then(Value::number); Some(Disc { at: [n(0)?, n(1)?, n(2)?], colour: [n(3)?, n(4)?, n(5)?, n(6)?], wide: n(7)? }) }).collect();
        self.marked = marked::Marked::read(&self.vm.call("mission_marked", &[])?); self.results()?; self.look()
    }
    fn results(&mut self) -> Res<()> {
        for r in self.vm.call("mission_results", &[])?.list() { let r = r.list(); let (Some(id), Some(how), Some(pay)) = (r.first().and_then(Value::number), r.get(1).and_then(Value::text), r.get(2).and_then(Value::number)) else { return Err("a result that cannot be read".into()) }; self.ends.push((id as u32, match how { "COMPLETE" => End::Won(pay as u32), "FAILURE" => End::Lost, "ABANDONED" => End::Left, other => return Err(format!("the scripts ended with {other}, which is not known here")) })); }
        Ok(())
    }
    fn look(&mut self) -> Res<()> {
        let v = self.vm.call("mission_dare", &[])?; self.now = if v == Value::Nil { None } else { let l = v.list(); let n = |i: usize| l.get(i).and_then(Value::number).ok_or("a dare that cannot be read"); Some(Now { id: n(0)? as u32, counts: l[1].yes(), text: l.get(2).and_then(Value::text).map_or(0, id), numbers: l.get(3).map(numbers).unwrap_or_default(), percent: n(4)?.clamp(0., 100.), left: n(5).ok().filter(|s| *s >= 0.), limit: n(6).ok().filter(|s| *s >= 0.), again: l.get(7).is_some_and(Value::yes), prompt: l.get(8).and_then(Value::text).map(id).filter(|t| *t > 0), hint: l.get(9).and_then(Value::text).map(id).filter(|t| *t > 0) }) }; self.screen = self.vm.call("mission_dare_screen", &[])?.yes(); Ok(())
    }
}

pub mod trial;
pub mod activities;
pub mod campaign;
pub mod chauffeur;
#[cfg(test)] mod tests;
