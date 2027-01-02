//! Scripts of mods: `main.lua` (Luau) and `main.wasm` (WebAssembly: Rust, C, C++ and whatever else can be compiled to it). docs/SDK.md, "Scripts"
//! Each mod gets a closed room of its own. Out of it leads only what stands here: reading values (GET), asking for changes (SET), hearing of events (EVENTS), writing a line in the log, keeping a few values. No files, no network, no programs, no clock but the game's.
//! A script never touches the engine itself: it reads a copy of the state, and its orders are checked here and carried out after it has ended (modding.rs). Too much time or memory, or a mistake: that mod's script is switched off, the game goes on.
use crate::guard; use mlua::{Function, Lua, LuaOptions, StdLib, Variadic, VmState}; use std::{cell::{Cell, RefCell}, collections::{BTreeMap, HashMap}, path::{Path, PathBuf}, rc::Rc, time::{Duration, Instant}};
use wasmi::{Caller, Config, Engine, Extern, Linker, Module, Store, StoreLimits, StoreLimitsBuilder};

/// Grows when something here is taken away or means something else, not when something is added. A mod says which one it is made for: `api = 1` in mod.txt
pub const API: u32 = 1;
#[derive(Clone, PartialEq, Debug)] pub enum Value { Number(f64), Text(String) }
impl Value { pub fn number(&self) -> f64 { match self { Value::Number(n) => *n, Value::Text(t) => t.parse().unwrap_or(f64::NAN) } } pub fn text(&self) -> String { match self { Value::Number(n) => format!("{n}"), Value::Text(t) => t.clone() } } }
impl From<f64> for Value { fn from(n: f64) -> Value { Value::Number(n) } } impl From<bool> for Value { fn from(n: bool) -> Value { Value::Number(n as u8 as f64) } } impl From<&str> for Value { fn from(t: &str) -> Value { Value::Text(t.into()) } } impl From<String> for Value { fn from(t: String) -> Value { Value::Text(t) } }
/// The state as scripts see it
pub type State = HashMap<String, Value>;
#[derive(Clone, PartialEq, Debug)] pub struct Order { pub what: &'static str, pub with: Vec<Value> }
impl Order { pub fn n(&self, i: usize) -> f64 { self.with.get(i).map_or(0., |v| v.number()) } pub fn t(&self, i: usize) -> String { self.with.get(i).map_or(String::new(), |v| v.text()) } }
#[derive(Clone, PartialEq, Debug)] pub struct Event { pub name: &'static str, pub with: Vec<(&'static str, Value)> }

/// What can be read
pub const GET: &[(&str, &str)] = &[
    ("time", "seconds of play since the scripts began; stands still in the menu"), ("dt", "seconds since the last step"),
    ("car.id", "number of the car (--mod cars)"), ("car.name", "its name"), ("car.x", "where it is, in metres; also car.y (up) and car.z"), ("car.heading", "where its nose points, in degrees"), ("car.speed", "m/s, below 0 backwards"), ("car.vx", "speed along each axis; also car.vy, car.vz"), ("car.upright", "1 on its wheels, -1 on its roof"),
    ("car.rpm", "revolutions of the engine a minute"), ("car.gear", "-1 reverse, 0 none"), ("car.wheels", "how many wheels touch the ground"), ("car.damage", "0 whole, 1 a wreck"), ("car.sea", "1 in the water"), ("car.paint", "number of the paint, from 0"), ("car.paints", "how many this car has"), ("car.all", "the numbers of all cars there are, with spaces between"), ("car.number.N", "number N of its handling (--mod handling)"),
    ("boost.points", "what is in the bar"), ("boost.full", "how much goes in"), ("boost.on", "1 while it burns"), ("ram.on", "1 while it charges or throws"),
    ("input.gas", "what the player does, 0 to 1; also input.brake, input.hand, input.boost, input.ram"), ("input.steer", "-1 to 1"),
    ("shift", "1 while the player is above the city"), ("police.chase", "1 during a chase"), ("money", "the player's money"), ("tokens", "film tokens found"),
    ("camera.x", "the eye; also camera.y, camera.z"), ("camera.tx", "the point it looks at; also camera.ty, camera.tz"), ("camera.fov", "height of the view in degrees"), ("camera.mode", "0 behind, 1 bonnet, 2 bumper, 3 the driver's eyes"),
    ("ui.wide", "how wide the screen is where its height is 720"), ("ui.open", "1 while a menu or buttons of a mod have the pointer and the keys"),
    ("style.NAME", "a setting of the picture, as in a style of films: style.hour, style.mood, style.rain, style.scale, …"), ("world.pace", "how fast time runs"), ("world.traffic", "cars on the street at most"), ("world.people", "people at most"),
    ("cars", "how many of the other cars are listed: the 16 nearest within 150 m"), ("cars.N.id", "of the N-th nearest, from 1; also .model, .x, .y, .z, .heading, .speed, .far (metres away), .wreck, .police"),
    ("event.NAME", "for WebAssembly: what belongs to the event that is being told; Lua gets it as a table"),
];
/// What can be changed: name, what it needs (n number, t text), what it does
pub const SET: &[(&str, &str, &str)] = &[
    ("car.choose", "n", "another car, by its number"), ("car.place", "nnn", "puts the car somewhere: x, z, heading"), ("car.speed", "n", "m/s ahead, below 0 backwards"), ("car.push", "nnn", "adds to its speed: x, y, z in m/s, y is up"), ("car.spin", "n", "turns it around its height, degrees a second"), ("car.flip", "", "back on its wheels, repaired"),
    ("car.repair", "", "whole again"), ("car.damage", "n", "0 to 1"), ("car.paint", "n", "number of the paint"), ("car.blink", "n", "-1 left, 1 right, 2 both, 0 off"), ("car.number", "nn", "number and value: the handling, at once, until the car is changed"),
    ("boost.points", "n", "fills or empties the bar"), ("boost.level", "n", "0 to 3, as in the menu, not kept"),
    ("input", "tn", "gas, brake, steer, hand, boost or ram and how much, for this step only"), ("world.pace", "n", "0.05 to 4: slow motion or faster"), ("world.traffic", "n", "cars on the street at most, below 0: the player's setting"), ("world.people", "n", "the same for people"),
    ("style", "tt", "a setting of the picture and its value: style hour night, style weather storm, style mood Fog. The player's settings are not changed"), ("style.back", "", "the picture as the player has it"),
    ("camera.place", "nnnnnnn", "the camera stands here: eye x, y, z, looks at x, y, z, height of the view in degrees"), ("camera.back", "", "the player's camera"), ("camera.mode", "n", "0 behind, 1 bonnet, 2 bumper, 3 the driver's eyes"),
    ("shift.up", "", "above the city"), ("shift.home", "", "back into the own car"),
    ("traffic.push", "nnnn", "the id of another car and x, y, z in m/s"), ("traffic.blow", "nn", "the id of another car and how hard it is hit, in m/s"),
    ("text", "tnnnt", "name, x, y, size, words: a text that stays. The screen is 720 high and 1280 or more wide; the same name again changes it"), ("text.colour", "tnnnn", "name, red, green, blue, cover, 0 to 1"), ("text.away", "t", "takes it away"), ("message", "tn", "words below in the middle, and seconds"),
    ("ui.panel", "tnnnn", "name, x, y, width, height: a dark pane. What was made first lies below; the same name again changes it"), ("ui.text", "tnnnt", "name, x, y of the foot of the letters, size, words"), ("ui.bar", "tnnnnn", "name, x, y, width, height, how full from 0 to 1"), ("ui.picture", "tnnnnt", "name, x, y, width, height, file: a .png in the folder ui of the mod"),
    ("ui.button", "tnnnnt", "name, x, y, width, height, words. It can be pressed after ui.hold 1, then the event ui.button comes"), ("ui.hold", "n", "1: pointer, arrows, Enter and Esc go to the buttons of this mod; 0 gives them back, Esc too"), ("ui.colour", "tnnnn", "name of a piece, red, green, blue, cover, 0 to 1"), ("ui.away", "t", "takes away the piece or menu of this name and all named NAME.something"),
    ("ui.menu", "tt", "name, title: opens a menu with the keys, the mouse and the pad"), ("ui.row", "tttt", "menu, name of the row, words, value: a row at the end, or other words in an old one. With a value left and right change it"),
    ("ui.page", "tt", "name, PACKAGE/BLOCK/PAGE: a page of the game's own interface (--mod pages), below the other pieces, with its scene Main. ui.away and ui.colour work on it too"), ("ui.place", "tnnn", "name of a page, x, y, size (1: as in the game). Without it a page stands in the middle"),
    ("ui.play", "ttn", "name of a page, scene, 1 again and again or 0 once: an animation of the game; at its end it stays as it is"), ("ui.frame", "ttn", "name of a page, scene, frame: the scene stands there, as the game does with its bars"), ("ui.stop", "tt", "name of a page, scene: what only this scene shows is gone"),
    ("ui.say", "ttt", "name of a page, object, words. ID:NUMBER is a text of the game in the player's language"), ("ui.show", "ttn", "name of a page, object, 1 or 0: the object and all that hangs on it"), ("ui.put", "tttn", "name of a page, object, what, number: x and y (of 1280 and 720), width, height, turn (degrees), wide and high (1: as in the game), red, green, blue, cover"), ("ui.wear", "ttt", "name of a page, object, shape: another shape of the page on it"),
    ("ui.area", "tnnnn", "name, x, y, width, height: a button that is not seen"), ("ui.touch", "ttt", "name, name of a page, object: the object becomes a button, wherever it goes"),
    ("hud", "n", "0 hides map and speed"), ("sound", "t", "a sound of the game's interface, by the name of its event"), ("music", "t", "next, previous or pause"),
];
/// What is told, with its fields. In WebAssembly an event is its place in this list
pub const EVENTS: &[(&str, &str)] = &[
    ("key", "a key went down while driving: name"), ("hit", "the car hit something: force (m/s), car (1 another car)"), ("wreck", "the car is a wreck"), ("repaired", "it is whole again"), ("car", "the player sits in another car: id, name"), ("up", "Shift, up"), ("down", "Shift, back in a car"),
    ("chase", "the police begins a chase"), ("escape", "the chase is over"), ("token", "a film token: count"), ("money", "the money changed: now, by"), ("air", "all wheels left the ground"), ("landed", "seconds in the air: time"),
    ("ui.button", "a button of this script was pressed: name"), ("ui.row", "a row of its menu: menu, row, by (0 chosen, -1 left, 1 right)"), ("ui.closed", "the player left with Esc: menu, empty for buttons"), ("ui.over", "another button is chosen, by the pointer or the arrows: name, empty for none"),
];

/// A state with something under every name, for trying a script without the game
pub fn sample() -> State {
    let mut s = State::new(); for (n, _) in GET { if !n.contains("NAME") && !n.contains(".N") { s.insert(n.to_string(), Value::Number(1.)); } } for n in ["car.y", "car.z", "car.vy", "car.vz", "input.brake", "input.hand", "input.boost", "input.ram", "camera.y", "camera.z", "camera.ty", "camera.tz"] { s.insert(n.into(), Value::Number(0.)); }
    for k in ["id", "model", "x", "y", "z", "heading", "speed", "far", "wreck", "police"] { s.insert(format!("cars.1.{k}"), Value::Number(1.)); } for i in 0..700 { s.insert(format!("car.number.{i}"), Value::Number(1.)); } for (k, v) in [("car.name", "Challenger"), ("style.hour", "day"), ("style.mood", "ClearDay")] { s.insert(k.into(), v.into()); } s
}
/// What a player can do with the buttons and menus in these orders
fn presses(l: &[Order]) -> Vec<Event> { l.iter().flat_map(|o| match o.what { "ui.button" | "ui.area" | "ui.touch" => ["ui.over", "ui.button"].map(|name| Event { name, with: vec![("name", o.t(0).into())] }).into(), "ui.row" => [0., -1., 1.].iter().filter(|by| **by == 0. || !o.t(3).is_empty()).map(|by| Event { name: "ui.row", with: vec![("menu", o.t(0).into()), ("row", o.t(1).into()), ("by", (*by).into())] }).collect(), "ui.menu" => vec![Event { name: "ui.closed", with: vec![("menu", o.t(0).into())] }], _ => vec![] }).take(200).collect() }
/// Lets a script begin, hear of every event once and make a few steps. Its lines and orders, or what is wrong
pub fn try_out(key: &str, dir: &Path) -> Option<Result<(Vec<String>, Vec<Order>), String>> {
    let state = Rc::new(sample()); let all: Vec<Event> = EVENTS.iter().filter(|e| !e.0.starts_with("ui.")).map(|e| Event { name: e.0, with: match e.0 { "key" => vec![("name", "N".into())], "hit" => vec![("force", 6f64.into()), ("car", 1f64.into())], "car" => vec![("id", 62f64.into()), ("name", "Challenger".into())], "token" => vec![("count", 1f64.into())], "money" => vec![("now", 100f64.into()), ("by", 1f64.into())], "landed" => vec![("time", 1f64.into())], _ => vec![] } }).collect();
    Some(Room::open(key, dir, None)?.and_then(|mut r| crate::pack::guarded("script", || { r.begin(&state)?; let mut o = r.orders(); /* then whatever can be pressed is pressed */ let mut news = all; let mut met = std::collections::HashSet::new(); for _ in 0..5 { r.step(&state, &news, 1. / 60.)?; let l = r.orders(); news = presses(&l).into_iter().filter(|e| met.insert(format!("{e:?}"))).collect(); o.extend(l); } Ok((r.lines(), o)) })))
}

/// Of one script. The first call may take longer: it sets things up
const BEGIN: Duration = Duration::from_secs(2); const EACH: Duration = Duration::from_millis(100); const FUEL_BEGIN: u64 = 1_000_000_000; const FUEL: u64 = 30_000_000; const MEMORY: usize = 64 << 20; const MODULE: u64 = 32 << 20; const ORDERS: usize = 256; const LINES: usize = 200; const WORDS: usize = 2000; const KEPT: usize = 200;
/// What a room and the engine have in common
#[derive(Default)] struct Shared { state: Rc<State>, orders: Vec<Order>, lines: Vec<String>, said: usize, kept: BTreeMap<String, String>, fresh: bool }
impl Shared {
    fn get(&self, k: &str) -> Option<&Value> { self.state.get(k) }
    fn say(&mut self, t: &str) { self.said += 1; if self.said <= LINES { self.lines.push(guard::tame(t, 300)); if self.said == LINES { self.lines.push("(no more lines of this script are written down)".into()); } } }
    /// An order that makes no sense is a mistake of the script, told where it stands
    fn set(&mut self, what: &str, with: Vec<Value>) -> Result<(), String> {
        let Some(&(what, needs, _)) = SET.iter().find(|s| s.0 == what) else { return Err(format!("nothing is called \"{}\" (--mod names lists everything)", guard::tame(what, 60))) };
        if with.len() != needs.len() { return Err(format!("{what} needs {} values, not {}", needs.len(), with.len())); }
        let mut to = vec![]; for (i, (v, k)) in with.into_iter().zip(needs.chars()).enumerate() { to.push(if k == 'n' { let n = v.number(); if !n.is_finite() || n.abs() > 1e7 { return Err(format!("{what}: value {} has to be a number", i + 1)); } Value::Number(n) } else { let t = v.text(); if t.len() > WORDS { return Err(format!("{what}: the text is too long")); } Value::Text(guard::tame(&t, WORDS)) }); }
        if self.orders.len() >= ORDERS { return Err(format!("more than {ORDERS} orders at once")); } self.orders.push(Order { what, with: to }); Ok(())
    }
    fn keep(&mut self, k: &str, v: &str) -> Result<(), String> { if k.is_empty() || k.len() > 60 || k.contains(['=', '\n', '\r']) || v.len() > WORDS || v.contains(['\n', '\r']) { return Err("keep: a short name without = and a value of one line".into()); } if self.kept.len() >= KEPT && !self.kept.contains_key(k) { return Err(format!("keep: more than {KEPT} values")); } if self.kept.get(k).is_none_or(|o| o != v) { self.kept.insert(k.into(), v.into()); self.fresh = true; } Ok(()) }
}

enum Kind { Lua(LuaRoom), Wasm(Box<WasmRoom>) }
/// The script of one mod
pub struct Room { pub key: String, kind: Kind, shared: Rc<RefCell<Shared>>, kept: Option<PathBuf> }
impl Room {
    /// None: the mod has no script. kept: the file for what it keeps, None: nothing is written
    pub fn open(key: &str, dir: &Path, kept: Option<PathBuf>) -> Option<Result<Room, String>> {
        let (lua, wasm) = (dir.join("main.lua"), dir.join("main.wasm")); if !lua.is_file() && !wasm.is_file() { return None; } let shared = Rc::new(RefCell::new(Shared::default()));
        if let Some(t) = kept.as_deref().and_then(guard::text) { shared.borrow_mut().kept = t.lines().filter_map(|l| l.split_once('=')).take(KEPT).map(|(k, v)| (k.to_string(), v.to_string())).collect(); }
        let kind = match (lua.is_file(), wasm.is_file()) { (true, true) => Err("main.lua and main.wasm: only one of them".into()), (true, _) => LuaRoom::open(dir, &shared).map(Kind::Lua).map_err(|e| short(&e)), _ => WasmRoom::open(&wasm, &shared).map(|w| Kind::Wasm(Box::new(w))) };
        Some(kind.map(|kind| Room { key: key.into(), kind, shared, kept }))
    }
    pub fn language(&self) -> &'static str { match self.kind { Kind::Lua(_) => "Lua", Kind::Wasm(_) => "WebAssembly" } }
    /// The first call, once
    pub fn begin(&mut self, state: &Rc<State>) -> Result<(), String> { self.shared.borrow_mut().state = state.clone(); match &mut self.kind { Kind::Lua(l) => l.begin().map_err(|e| short(&e)), Kind::Wasm(w) => w.begin() } }
    /// Tells what has happened, then lets it do its step
    pub fn step(&mut self, state: &Rc<State>, events: &[Event], dt: f64) -> Result<(), String> { self.shared.borrow_mut().state = state.clone(); match &mut self.kind { Kind::Lua(l) => l.step(events, dt).map_err(|e| short(&e)), Kind::Wasm(w) => w.step(state, events, dt) } }
    pub fn orders(&mut self) -> Vec<Order> { std::mem::take(&mut self.shared.borrow_mut().orders) }
    pub fn lines(&mut self) -> Vec<String> { std::mem::take(&mut self.shared.borrow_mut().lines) }
    /// Writes down what it keeps, when that has changed
    pub fn save(&mut self) { let mut s = self.shared.borrow_mut(); if let (true, Some(f)) = (std::mem::take(&mut s.fresh), &self.kept) { if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); } let _ = std::fs::write(f, s.kept.iter().map(|(k, v)| format!("{k}={v}\n")).collect::<String>()); } }
}
impl Drop for Room { fn drop(&mut self) { self.save(); } }
/// The first lines of a mistake: which file, which line, what
fn short(e: &mlua::Error) -> String { let t = e.to_string(); guard::tame(&t.lines().filter(|l| !l.trim().is_empty() && !l.starts_with("stack traceback")).take(2).collect::<Vec<_>>().join("  "), 300) }

struct LuaRoom { lua: Lua, until: Rc<Cell<Instant>>, on: mlua::Table }
impl LuaRoom {
    fn open(dir: &Path, shared: &Rc<RefCell<Shared>>) -> mlua::Result<LuaRoom> {
        let lua = Lua::new_with(StdLib::STRING | StdLib::TABLE | StdLib::MATH | StdLib::BIT | StdLib::COROUTINE | StdLib::BUFFER | StdLib::VECTOR, LuaOptions::default())?; lua.set_memory_limit(MEMORY)?;
        let until = Rc::new(Cell::new(Instant::now() + BEGIN)); { let u = until.clone(); lua.set_interrupt(move |_| if Instant::now() > u.get() { Err(mlua::Error::runtime("it takes too long")) } else { Ok(VmState::Continue) }); }
        let bad = |e: String| mlua::Error::runtime(e); let g = lua.globals(); for n in ["collectgarbage", "loadstring", "getfenv", "setfenv", "newproxy", "os", "io", "debug", "package"] { g.raw_set(n, mlua::Nil)?; }
        let to = |v: &mlua::Value| -> Option<Value> { match v { mlua::Value::Integer(n) => Some(Value::Number(*n as f64)), mlua::Value::Number(n) => Some(Value::Number(*n)), mlua::Value::Boolean(b) => Some((*b).into()), mlua::Value::String(s) => Some(Value::Text(s.to_string_lossy())), _ => None } };
        let api = lua.create_table()?; api.set("version", API)?; let on = lua.create_table()?;
        { let s = shared.clone(); api.set("get", lua.create_function(move |l, k: String| match s.borrow().get(&k) { Some(Value::Number(n)) => Ok(mlua::Value::Number(*n)), Some(Value::Text(t)) => Ok(mlua::Value::String(l.create_string(t)?)), None => Ok(mlua::Nil) })?)?; }
        { let s = shared.clone(); api.set("set", lua.create_function(move |_, (k, v): (String, Variadic<mlua::Value>)| { let v = v.iter().enumerate().map(|(i, v)| to(v).ok_or_else(|| bad(format!("{}: value {} is neither a number nor a text", guard::tame(&k, 60), i + 1)))).collect::<mlua::Result<Vec<_>>>()?; s.borrow_mut().set(&k, v).map_err(bad) })?)?; }
        { let o = on.clone(); api.set("on", lua.create_function(move |_, (k, f): (String, Function)| { if k != "step" && !EVENTS.iter().any(|e| e.0 == k) { return Err(bad(format!("no event is called \"{}\"", guard::tame(&k, 60)))); } o.raw_set(k, f) })?)?; }
        { let s = shared.clone(); api.set("keep", lua.create_function(move |_, (k, v): (String, mlua::Value)| { let v = to(&v).ok_or_else(|| bad("keep: a number or a text".into()))?; s.borrow_mut().keep(&k, &v.text()).map_err(bad) })?)?; }
        { let s = shared.clone(); api.set("kept", lua.create_function(move |_, k: String| Ok(s.borrow().kept.get(&k).cloned()))?)?; }
        { let s = shared.clone(); let f = lua.create_function(move |_, v: Variadic<mlua::Value>| { let t: Vec<String> = v.iter().take(20).map(|v| to(v).map_or_else(|| v.type_name().to_string(), |v| v.text())).collect(); s.borrow_mut().say(&t.join("  ")); Ok(()) })?; api.set("log", f.clone())?; g.raw_set("print", f)?; }
        // other files of the same mod: lua/NAME.lua, each read once. A name, never a path
        let main = guard::text(&dir.join("main.lua")).ok_or_else(|| bad("main.lua cannot be read".into()))?; let (dir, had) = (dir.to_path_buf(), lua.create_table()?);
        g.raw_set("require", lua.create_function(move |l, n: String| { if n.is_empty() || n.len() > 40 || !n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') { return Err(bad("require: the name of a file in lua/, letters, digits and _ only".into())); } let was: mlua::Value = had.raw_get(n.as_str())?; if !was.is_nil() { return Ok(was); } let t = guard::text(&dir.join("lua").join(format!("{n}.lua"))).ok_or_else(|| bad(format!("lua/{n}.lua is not there")))?; had.raw_set(n.as_str(), true)?; let v: mlua::Value = l.load(t).set_name(format!("=lua/{n}.lua")).set_mode(mlua::chunk::ChunkMode::Text).call(())?; let v = if v.is_nil() { mlua::Value::Boolean(true) } else { v }; had.raw_set(n.as_str(), &v)?; Ok(v) })?)?;
        api.set_readonly(true); g.raw_set("redsf", api)?; lua.sandbox(true)?; let f = lua.load(main).set_name("=main.lua").set_mode(mlua::chunk::ChunkMode::Text).into_function()?; lua.set_named_registry_value("main", f)?; Ok(LuaRoom { lua, until, on })
    }
    fn begin(&mut self) -> mlua::Result<()> { self.until.set(Instant::now() + BEGIN); let f: Function = self.lua.named_registry_value("main")?; f.call(()) }
    fn step(&mut self, events: &[Event], dt: f64) -> mlua::Result<()> {
        self.until.set(Instant::now() + EACH); for e in events { if let Some(f) = self.on.raw_get::<Option<Function>>(e.name)? { let t = self.lua.create_table()?; for (k, v) in &e.with { match v { Value::Number(n) => t.raw_set(*k, *n)?, Value::Text(s) => t.raw_set(*k, s.as_str())? } } f.call::<()>(t)?; } }
        if let Some(f) = self.on.raw_get::<Option<Function>>("step")? { f.call::<()>(dt)?; } Ok(())
    }
}

/// What the functions of a WebAssembly room see
struct Inside { shared: Rc<RefCell<Shared>>, limits: StoreLimits, event: HashMap<String, Value>, rnd: u64, out: Vec<u8> }
struct WasmRoom { store: Store<Inside>, module: Module, linker: Linker<Inside>, step: Option<wasmi::TypedFunc<f64, ()>>, event: Option<wasmi::TypedFunc<i32, ()>> }
type In<'a> = Caller<'a, Inside>;
fn memory(c: &In) -> Option<wasmi::Memory> { match c.get_export("memory") { Some(Extern::Memory(m)) => Some(m), _ => None } }
fn bytes(c: &In, at: i32, n: i32, most: usize) -> Option<Vec<u8>> { let (at, n) = (at as u32 as usize, n as u32 as usize); if n > most { return None; } memory(c)?.data(c).get(at..at.checked_add(n)?).map(|b| b.to_vec()) }
fn words(c: &In, at: i32, n: i32, most: usize) -> Option<String> { String::from_utf8(bytes(c, at, n, most)?).ok() }
fn put(c: &mut In, at: i32, b: &[u8]) -> bool { let Some(m) = memory(c) else { return false }; let at = at as u32 as usize; at.checked_add(b.len()).and_then(|e| m.data_mut(c).get_mut(at..e)).map(|t| t.copy_from_slice(b)).is_some() }
/// Writes as much of a text as there is room for and answers how long it is; -1: there is none
fn give(c: &mut In, t: Option<String>, at: i32, room: i32) -> i32 { let Some(t) = t else { return -1 }; let n = t.len().min(room.max(0) as usize); if put(c, at, &t.as_bytes()[..n]) { t.len() as i32 } else { -1 } }
impl Inside { fn value(&self, k: &str) -> Option<Value> { k.strip_prefix("event.").and_then(|k| self.event.get(k)).cloned().or_else(|| self.shared.borrow().get(k).cloned()) } }
impl WasmRoom {
    fn open(file: &Path, shared: &Rc<RefCell<Shared>>) -> Result<WasmRoom, String> {
        if std::fs::metadata(file).map_or(true, |m| m.len() > MODULE) { return Err("main.wasm: too large".into()); } let b = std::fs::read(file).map_err(|e| format!("main.wasm: {e}"))?;
        let mut set = Config::default(); set.consume_fuel(true); let engine = Engine::new(&set); let bad = |e: wasmi::Error| guard::tame(&format!("main.wasm: {e}"), 300); let module = Module::new(&engine, &b[..]).map_err(bad)?;
        let limits = StoreLimitsBuilder::new().memory_size(MEMORY).table_elements(100_000).instances(1).memories(1).tables(8).build(); let mut store = Store::new(&engine, Inside { shared: shared.clone(), limits, event: HashMap::new(), rnd: 0x9E37_79B9_7F4A_7C15, out: vec![] }); store.limiter(|i| &mut i.limits);
        let mut l = Linker::new(&engine); WasmRoom::doors(&mut l).map_err(bad)?; WasmRoom::wasi(&mut l).map_err(bad)?; Ok(WasmRoom { store, module, linker: l, step: None, event: None })
    }
    /// The only way out: the functions of the module "redsf"
    fn doors(l: &mut Linker<Inside>) -> Result<(), wasmi::Error> {
        l.func_wrap("redsf", "get_number", |c: In, k: i32, n: i32| -> f64 { words(&c, k, n, 200).and_then(|k| c.data().value(&k)).map_or(f64::NAN, |v| v.number()) })?;
        l.func_wrap("redsf", "get_text", |mut c: In, k: i32, n: i32, to: i32, room: i32| -> i32 { let t = words(&c, k, n, 200).and_then(|k| c.data().value(&k)).map(|v| v.text()); give(&mut c, t, to, room) })?;
        // values: one in a line, numbers written out
        l.func_wrap("redsf", "set", |c: In, k: i32, n: i32, v: i32, m: i32| -> i32 { let (Some(k), Some(v)) = (words(&c, k, n, 200), words(&c, v, m, 4 * WORDS)) else { return -1 }; let v = if v.is_empty() { vec![] } else { v.split('\n').map(|t| Value::Text(t.into())).collect() }; let mut s = c.data().shared.borrow_mut(); match s.set(&k, v) { Ok(()) => 0, Err(e) => { s.say(&format!("set: {e}")); -1 } } })?;
        l.func_wrap("redsf", "log", |c: In, t: i32, n: i32| if let Some(t) = words(&c, t, n, 4 * WORDS) { c.data().shared.borrow_mut().say(&t); })?;
        l.func_wrap("redsf", "keep", |c: In, k: i32, n: i32, v: i32, m: i32| -> i32 { let (Some(k), Some(v)) = (words(&c, k, n, 200), words(&c, v, m, WORDS)) else { return -1 }; if c.data().shared.borrow_mut().keep(&k, &v).is_ok() { 0 } else { -1 } })?;
        l.func_wrap("redsf", "kept", |mut c: In, k: i32, n: i32, to: i32, room: i32| -> i32 { let t = words(&c, k, n, 200).and_then(|k| c.data().shared.borrow().kept.get(&k).cloned()); give(&mut c, t, to, room) })?; Ok(())
    }
    /// Many languages will not start without the functions of WASI. These are empty ones: what is written goes to the log, there are no files, no variables, no arguments, chance is made up and the clock stands still
    fn wasi(l: &mut Linker<Inside>) -> Result<(), wasmi::Error> {
        const W: &str = "wasi_snapshot_preview1"; const BAD: i32 = 8; const NO: i32 = 52;
        for n in ["args_sizes_get", "environ_sizes_get"] { l.func_wrap(W, n, |mut c: In, a: i32, b: i32| -> i32 { (!(put(&mut c, a, &[0; 4]) && put(&mut c, b, &[0; 4]))) as i32 * 21 })?; } for n in ["args_get", "environ_get"] { l.func_wrap(W, n, |_: i32, _: i32| -> i32 { 0 })?; }
        l.func_wrap(W, "clock_time_get", |mut c: In, _: i32, _: i64, to: i32| -> i32 { put(&mut c, to, &[0; 8]); 0 })?; l.func_wrap(W, "clock_res_get", |mut c: In, _: i32, to: i32| -> i32 { put(&mut c, to, &1_000_000u64.to_le_bytes()); 0 })?;
        l.func_wrap(W, "random_get", |mut c: In, at: i32, n: i32| -> i32 { if !(0..=65536).contains(&n) { return NO; } let mut x = c.data().rnd; let b: Vec<u8> = (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect(); c.data_mut().rnd = x; !put(&mut c, at, &b) as i32 * 21 })?;
        l.func_wrap(W, "fd_write", |mut c: In, fd: i32, at: i32, n: i32, done: i32| -> i32 {
            if !(1..=2).contains(&fd) { return BAD; } if !(0..=64).contains(&n) { return NO; } let Some(list) = bytes(&c, at, n * 8, 512) else { return 21 }; let mut all = 0u32; for q in list.chunks_exact(8) { let (p, m) = (i32::from_le_bytes(q[..4].try_into().unwrap()), i32::from_le_bytes(q[4..].try_into().unwrap())); let Some(b) = bytes(&c, p, m, 65536) else { return 21 }; all += b.len() as u32; c.data_mut().out.extend(b); }
            let i = c.data_mut(); while let Some(k) = i.out.iter().position(|b| *b == b'\n').or((i.out.len() > WORDS).then_some(WORDS)) { let l: Vec<u8> = i.out.drain(..=k).collect(); i.shared.borrow_mut().say(&String::from_utf8_lossy(&l)); } put(&mut c, done, &all.to_le_bytes()); 0
        })?;
        l.func_wrap(W, "fd_read", |_: i32, _: i32, _: i32, _: i32| -> i32 { BAD })?; l.func_wrap(W, "fd_close", |_: i32| -> i32 { BAD })?; l.func_wrap(W, "fd_seek", |_: i32, _: i64, _: i32, _: i32| -> i32 { BAD })?; l.func_wrap(W, "fd_fdstat_get", |mut c: In, fd: i32, to: i32| -> i32 { if !(0..=2).contains(&fd) { return BAD; } let mut b = [0u8; 24]; b[0] = 2; put(&mut c, to, &b); 0 })?; l.func_wrap(W, "fd_fdstat_set_flags", |_: i32, _: i32| -> i32 { BAD })?; l.func_wrap(W, "fd_filestat_get", |_: i32, _: i32| -> i32 { BAD })?; l.func_wrap(W, "fd_prestat_get", |_: i32, _: i32| -> i32 { BAD })?; l.func_wrap(W, "fd_prestat_dir_name", |_: i32, _: i32, _: i32| -> i32 { BAD })?;
        l.func_wrap(W, "path_open", |_: i32, _: i32, _: i32, _: i32, _: i32, _: i64, _: i64, _: i32, _: i32| -> i32 { NO })?; l.func_wrap(W, "path_filestat_get", |_: i32, _: i32, _: i32, _: i32, _: i32| -> i32 { NO })?; l.func_wrap(W, "poll_oneoff", |_: i32, _: i32, _: i32, _: i32| -> i32 { NO })?; l.func_wrap(W, "sched_yield", || -> i32 { 0 })?; l.func_wrap(W, "proc_exit", |code: i32| -> Result<(), wasmi::Error> { Err(wasmi::Error::i32_exit(code)) })?; Ok(())
    }
    fn wrong(e: wasmi::Error) -> String { if e.as_trap_code() == Some(wasmi::TrapCode::OutOfFuel) { "it takes too long".into() } else { guard::tame(&format!("main.wasm: {e}"), 300) } }
    fn begin(&mut self) -> Result<(), String> {
        self.store.set_fuel(FUEL_BEGIN).map_err(Self::wrong)?; let i = self.linker.instantiate_and_start(&mut self.store, &self.module).map_err(Self::wrong)?; for n in ["_initialize", "redsf_start"] { if let Ok(f) = i.get_typed_func::<(), ()>(&self.store, n) { f.call(&mut self.store, ()).map_err(Self::wrong)?; } }
        (self.step, self.event) = (i.get_typed_func(&self.store, "redsf_step").ok(), i.get_typed_func(&self.store, "redsf_event").ok()); if self.step.is_none() && self.event.is_none() && i.get_typed_func::<(), ()>(&self.store, "redsf_start").is_err() { return Err("main.wasm exports none of redsf_start(), redsf_step(f64), redsf_event(i32)".into()); } Ok(())
    }
    fn step(&mut self, _: &Rc<State>, events: &[Event], dt: f64) -> Result<(), String> {
        self.store.set_fuel(FUEL).map_err(Self::wrong)?; if let Some(f) = self.event { for e in events { let Some(i) = EVENTS.iter().position(|n| n.0 == e.name) else { continue }; self.store.data_mut().event = e.with.iter().map(|(k, v)| (k.to_string(), v.clone())).collect(); f.call(&mut self.store, i as i32).map_err(Self::wrong)?; } }
        if let Some(f) = self.step { f.call(&mut self.store, dt).map_err(Self::wrong)?; } Ok(())
    }
}

#[cfg(test)] mod tests {
    use super::*; use std::fs;
    fn dir(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("redsf-script-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(d.join("lua")).unwrap(); d }
    fn lua(n: &str, t: &str) -> Result<(Vec<String>, Vec<Order>), String> { let d = dir(n); fs::write(d.join("main.lua"), t).unwrap(); let r = try_out(n, &d).unwrap(); let _ = fs::remove_dir_all(d); r }
    /// WebAssembly by hand: imports of (module, name, type), types, one function redsf_start with this body
    fn wasm(n: &str, import: Option<(&str, &str)>, pages: u8, body: &[u8]) -> Result<(Vec<String>, Vec<Order>), String> {
        fn s(t: &str) -> Vec<u8> { let mut v = vec![t.len() as u8]; v.extend(t.bytes()); v } let mut b = b"\0asm\x01\0\0\0".to_vec(); let mut part = |id: u8, v: Vec<u8>| { b.push(id); b.push(v.len() as u8); b.extend(v); };
        part(1, vec![2, 0x60, 0, 0, 0x60, 2, 0x7f, 0x7f, 0]); if let Some((m, f)) = import { let mut v = vec![1]; v.extend(s(m)); v.extend(s(f)); v.extend([0, 1]); part(2, v); } let me = import.is_some() as u8;
        part(3, vec![1, 0]); part(5, vec![1, 0, pages]); let mut v = vec![2]; v.extend(s("redsf_start")); v.extend([0, me]); v.extend(s("memory")); v.extend([2, 0]); part(7, v); let mut v = vec![1, body.len() as u8 + 2, 0]; v.extend(body); v.push(0x0b); part(10, v);
        let d = dir(n); fs::write(d.join("main.wasm"), &b).unwrap(); let r = try_out(n, &d).unwrap(); let _ = fs::remove_dir_all(d); r
    }
    #[test] fn lua_reads_and_orders() {
        let (l, o) = lua("good", "redsf.on('hit', function(e) redsf.set('boost.points', e.force * 2) end)\nredsf.on('step', function(dt) redsf.set('car.speed', redsf.get('car.speed') + 1) end)\nprint('hello', redsf.get('car.name'), redsf.get('nothing') == nil)").unwrap();
        assert_eq!(l, ["hello  Challenger  1"]); assert_eq!(o.iter().filter(|o| o.what == "car.speed" && o.n(0) == 2.).count(), 5); assert!(o.contains(&Order { what: "boost.points", with: vec![12f64.into()] }));
    }
    #[test] fn examples_are_good() { let (l, o) = lua("example", include_str!("../../sdk/scripts/main.lua")).unwrap(); assert_eq!(l.len(), 1); for w in ["style", "text", "message", "world.pace", "boost.points"] { assert!(o.iter().any(|o| o.what == w), "{w}"); } }
    /// The check presses what the example shows: its rows give these orders. A mistake in a row is found
    #[test] fn the_check_presses_the_menus() {
        let t = include_str!("../../sdk/scripts/ui/main.lua"); let (_, o) = lua("ui", &t.replace("~= \"U\"", "~= \"N\"")).unwrap(); for w in ["ui.panel", "ui.text", "ui.bar", "ui.colour", "ui.away", "ui.menu", "ui.row", "style", "world.pace", "car.repair"] { assert!(o.iter().any(|o| o.what == w), "{w}"); }
        for (order, event) in [("'ui.button', 'b', 0, 0, 9, 9, 'B'", "ui.button"), ("'ui.row', 'm', 'r', 'R', ''", "ui.row"), ("'ui.menu', 'm', 'M'", "ui.closed")] { let e = lua("ui", &format!("redsf.on('{event}', function() error('found') end) redsf.on('step', function() redsf.set({order}) end)")).unwrap_err(); assert!(e.contains("found"), "{e}"); }
    }
    #[test] fn header_and_rust_know_the_events() { for (i, (n, _)) in EVENTS.iter().enumerate() { let n = n.to_uppercase().replace('.', "_"); assert!(include_str!("../../sdk/scripts/c/redsf.h").contains(&format!("REDSF_{n} = {i}"))); assert!(include_str!("../../sdk/scripts/rust/src/redsf.rs").contains(&format!("{n}: i32 = {i};"))); } }
    #[test] fn own_files_only() {
        let d = dir("req"); fs::write(d.join("lua/tools.lua"), "return { two = 2 }").unwrap(); fs::write(d.join("main.lua"), "local t = require('tools') assert(t == require('tools')) print(t.two)").unwrap(); assert_eq!(try_out("req", &d).unwrap().unwrap().0, ["2"]);
        for p in ["../main", "C:/x", "tools.lua", "", "nothing"] { fs::write(d.join("main.lua"), format!("require('{p}')")).unwrap(); assert!(try_out("req", &d).unwrap().is_err(), "{p}"); } let _ = fs::remove_dir_all(d);
    }
    #[test] fn nothing_leads_out() { for n in ["os", "io", "package", "debug", "loadstring", "load", "dofile", "loadfile", "collectgarbage", "getfenv", "setfenv", "newproxy"] { assert_eq!(lua("out", &format!("print({n} == nil)")).unwrap().0, ["1"], "{n}"); } for t in ["redsf.set = nil", "string.rep = nil", "getmetatable('').__index = nil", "redsf.set('car.nothing', 1)", "redsf.set('car.speed', 'x')", "redsf.set('car.speed', 0/0)", "redsf.set('car.speed', 1/0)", "redsf.set('car.speed')", "redsf.set('car.speed', {})", "redsf.on('nothing', print)", "redsf.keep('a=b', 1)", "redsf.keep('a', 'x\\ny')", "for i = 1, 300 do redsf.set('car.repair') end"] { assert!(lua("out", t).is_err(), "{t}"); } }
    #[test] fn endless_ones_end() {
        for t in ["while true do end", "while true do pcall(function() while true do end end) end", "local function f() return f() end f()", "local function f() f() end f()", "coroutine.wrap(function() while true do end end)()", "string.find(string.rep('a', 60), string.rep('a*', 40) .. 'b')", "string.gsub(string.rep('a', 200000), '.-.-.-.-b', '')", "table.sort(table.create(100000, 1), function() while true do end end)"] { let t0 = Instant::now(); assert!(lua("end", t).is_err(), "{t}"); assert!(t0.elapsed() < Duration::from_secs(6), "{t}: {:?}", t0.elapsed()); }
        let t0 = Instant::now(); assert!(lua("end", "redsf.on('step', function() while true do end end)").is_err()); assert!(t0.elapsed() < Duration::from_secs(1));
    }
    #[test] fn memory_has_an_end() { for t in ["local t = {} while true do t[#t + 1] = string.rep('x', 100000) .. #t end", "string.rep('x', 1e9)", "table.create(1e9, 1)", "buffer.create(1e9)", "local s = 'x' while true do s = s .. s end"] { assert!(lua("mem", t).is_err(), "{t}"); } }
    #[test] fn no_bytecode_and_no_nonsense() { let mut x = 9u64; for i in 0..300 { let d = dir("raw"); let b: Vec<u8> = (0..200).map(|k| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; if k == 0 { (i % 12) as u8 } else { x as u8 } }).collect(); fs::write(d.join("main.lua"), &b).unwrap(); assert!(try_out("raw", &d).unwrap().is_err()); fs::remove_file(d.join("main.lua")).unwrap(); fs::write(d.join("main.wasm"), &b).unwrap(); assert!(try_out("raw", &d).unwrap().is_err()); let _ = fs::remove_dir_all(d); } }
    #[test] fn wasm_is_held() {
        assert!(wasm("w0", None, 1, &[]).is_ok()); assert_eq!(wasm("w1", Some(("redsf", "log")), 1, &[0x41, 0, 0x41, 3, 0x10, 0]).unwrap().0.len(), 1);
        let t0 = Instant::now(); let e = wasm("w2", None, 1, &[0x03, 0x40, 0x0c, 0, 0x0b]).unwrap_err(); assert!(e.contains("too long"), "{e}"); assert!(t0.elapsed() < Duration::from_secs(10), "{:?}", t0.elapsed());
        assert!(wasm("w3", Some(("env", "system")), 1, &[]).is_err()); assert!(wasm("w4", None, 1, &[0x00]).is_err()); // a function that is not there; a trap
        assert!(wasm("w5", None, 1, &[0x41, 0x7f, 0x28, 2, 0, 0x1a]).is_err()); // reads outside its memory
        assert_eq!(wasm("w6", Some(("redsf", "log")), 1, &[0x41, 0x70, 0x41, 0x7f, 0x10, 0]).unwrap().0.len(), 0); // a text outside its memory is not read
        assert!(wasm("w7", None, 1, &[0x41, 0x80, 0x20, 0x40, 0, 0x41, 0x7f, 0x47, 0x04, 0x40, 0x00, 0x0b]).is_ok()); // 4096 pages more: refused, so -1
    }
    #[test] fn what_is_kept_stays() {
        let d = dir("keep"); let f = d.join("kept/a.txt"); fs::write(d.join("main.lua"), "local n = (tonumber(redsf.kept('n')) or 0) + 1 redsf.keep('n', n) print(n)").unwrap();
        for i in 1..4 { let mut r = Room::open("keep", &d, Some(f.clone())).unwrap().unwrap(); r.begin(&Rc::new(sample())).unwrap(); assert_eq!(r.lines(), [i.to_string()]); } let _ = fs::remove_dir_all(d);
    }
}
