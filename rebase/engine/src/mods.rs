//! Mods for our engine: folders in "mods" next to the program or above it. Looked through first (guard.rs): one with a program, a link or something far too large in it is refused. How to make one: MODS.md. Own format, nothing of the game's.
use crate::{guard, hd, math::*, pack::{Dds, Uid}, data::Drive};
use std::{env, fs, path::{Path, PathBuf}, sync::OnceLock};

/// Names a mod may use for the numbers of a car (VO3D). Everything else: p and the number
pub const NAMES: [(&str, &[usize]); 7] = [("mass", &[0, 15, 16, 17]), ("power", &[18]), ("top", &[160]), ("grip", &[377, 378]), ("brakes", &[365]), ("steering", &[298]), ("gears", &[361])];
#[derive(Clone, Copy, PartialEq, Debug)] pub enum How { Times, Set, Add }
/// car: None means all of them
#[derive(Clone, PartialEq, Debug)] pub struct Change { pub car: Option<u32>, pub what: Vec<usize>, pub how: How, pub by: f64 }
#[derive(Clone, PartialEq, Debug)] pub struct Spot { pub name: String, pub at: V3, pub heading: f64 }
#[derive(Clone, Default, Debug)] pub struct Mod { /* the folder: this is what mods.txt remembers */ pub key: String, pub name: String, pub by: String, pub about: String, pub dir: PathBuf, pub textures: usize, pub handling: Vec<Change>, pub places: Vec<Spot>, /* cars of its own (carfile.rs), each with its number */ pub cars: Vec<(u32, PathBuf)>, /* lines that could not be read */ pub wrong: Vec<String>, /* the language of its script (script.rs) */ pub script: Option<&'static str>, /* why it is not taken at all (guard.rs); nothing of it is read then */ pub refused: Vec<String> }

fn lines(t: &str) -> impl Iterator<Item = (usize, &str)> { t.trim_start_matches('\u{feff}').lines().enumerate().map(|(i, l)| (i + 1, l.split('#').next().unwrap_or("").trim())).filter(|l| !l.1.is_empty()) }
/// "62 power *1.2", "* p298 =35": which car, what, how much
fn change(l: &str) -> Option<Change> {
    let w: Vec<&str> = l.split_whitespace().collect(); let [car, what, by] = w[..] else { return None }; let car = if car == "*" { None } else { Some(car.parse().ok()?) };
    let what = match NAMES.iter().find(|n| n.0 == what) { Some(n) => n.1.to_vec(), None => vec![what.strip_prefix('p')?.parse().ok()?] }; let (how, by) = if let Some(n) = by.strip_prefix('*') { (How::Times, n) } else if let Some(n) = by.strip_prefix('=') { (How::Set, n) } else { (How::Add, by) };
    let by: f64 = by.parse().ok().filter(|b: &f64| b.is_finite() && b.abs() < 1e7)?; /* a named number set in all its places would be nonsense: the mass is not the inertia */ if how != How::Times && what.len() > 1 { return None; } Some(Change { car, what, how, by })
}
/// "Top of the hill = -320 41 1947 180": a name, a place in metres and a direction in degrees
fn spot(l: &str) -> Option<Spot> { let (name, n) = l.rsplit_once('=')?; let n: Vec<f64> = n.split_whitespace().map(|x| x.parse().ok().filter(|x: &f64| x.is_finite() && x.abs() < 20000.)).collect::<Option<_>>()?; let [x, y, z, heading] = n[..] else { return None }; let name = name.trim(); if name.is_empty() { return None; } Some(Spot { name: guard::tame(name, 40), at: [x, y, z], heading }) }

impl Mod {
    pub fn read(dir: &Path) -> Option<Mod> {
        let key = dir.file_name()?.to_str()?.to_string(); let text = |f: &str| guard::text(&dir.join(f)); if fs::symlink_metadata(dir.join("mod.txt")).is_err() { return None; } let mut m = Mod { name: guard::tame(&key, 60), key, dir: dir.into(), refused: guard::look(dir), ..Mod::default() }; if !m.refused.is_empty() { return Some(m); } let head = text("mod.txt")?; let mut api = true;
        for (_, l) in lines(&head) { if let Some((k, v)) = l.split_once('=') { let v = guard::tame(v.trim(), 120); match k.trim() { "name" if !v.is_empty() => m.name = v, "by" => m.by = v, "about" => m.about = v, "api" => if v.parse::<u32>().is_ok_and(|a| a > crate::script::API) { api = false; m.wrong.push(format!("api = {v}: this ReDSF knows {}, a newer one is needed", crate::script::API)); }, _ => {} } } } if api { m.script = [("main.lua", "Lua"), ("main.wasm", "WebAssembly")].iter().find(|f| dir.join(f.0).is_file()).map(|f| f.1); }
        for (n, l) in lines(&text("handling.txt").unwrap_or_default()) { match change(l) { Some(c) => m.handling.push(c), None => m.wrong.push(format!("handling.txt, line {n}")) } }
        for (n, l) in lines(&text("places.txt").unwrap_or_default()) { match spot(l) { Some(s) => m.places.push(s), None => m.wrong.push(format!("places.txt, line {n}")) } }
        m.textures = fs::read_dir(dir.join("textures")).map_or(0, |d| d.flatten().filter(|f| f.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("dds"))).count());
        let mut cars: Vec<PathBuf> = fs::read_dir(dir.join("cars")).map_or(vec![], |d| d.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("car"))).collect()); cars.sort(); for f in cars { let Some(n) = f.file_stem().and_then(|n| n.to_str()) else { continue }; m.cars.push((number(&m.key, n), f)); } Some(m)
    }
    pub fn holds(&self) -> String { let some = |n: usize, one: &str, more: &str| match n { 0 => None, 1 => Some(format!("1 {one}")), n => Some(format!("{n} {more}")) }; let l: Vec<String> = [some(self.textures, "texture", "textures"), some(self.handling.len(), "change of driving", "changes of driving"), some(self.places.len(), "place", "places"), some(self.cars.len(), "car", "cars"), self.script.map(|l| format!("a script in {l}"))].into_iter().flatten().collect(); if l.is_empty() { "Nothing in it".into() } else { l.join(", ") } }
}

/// The number of a car in a mod: always the same for the same names, far above the numbers of the game (62 to 303), so films and handling.txt can name it
fn number(key: &str, file: &str) -> u32 { 10_000 + format!("{key}/{file}").to_lowercase().bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) % 50_000 }
/// The car with this number, when one of the mods that are on has it
pub fn car(id: u32) -> Option<&'static Path> { on().iter().rev().flat_map(|m| &m.cars).find(|c| c.0 == id).map(|c| c.1.as_path()) }

/// DSF_MODS_DIR, or "mods" next to the program or above it
pub fn folder() -> Option<PathBuf> { env::var_os("DSF_MODS_DIR").map(PathBuf::from).or_else(|| crate::data::own("mods").filter(|d| d.is_dir())).or_else(|| crate::system::program().ok()?.ancestors().skip(1).map(|d| d.join("mods")).find(|d| d.is_dir())) }
/// Where a new folder for mods belongs
pub fn home() -> Option<PathBuf> { folder().or_else(|| crate::data::own("mods")) }
fn note() -> Option<PathBuf> { crate::data::own("mods.txt") }
/// Every mod that is there, in the order of their folders
pub fn all() -> Vec<Mod> { let Some(d) = folder().and_then(|d| fs::read_dir(d).ok()) else { return vec![] }; let mut l: Vec<Mod> = d.flatten().filter_map(|d| Mod::read(&d.path())).collect(); l.sort_by_key(|m| m.key.to_lowercase()); l }
/// The folders of the mods that are switched on
pub fn wanted() -> Vec<String> { note().and_then(|n| fs::read_to_string(n).ok()).map_or(vec![], |t| t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()) }
pub fn flip(key: &str) -> std::io::Result<()> { let mut l = wanted(); match l.iter().position(|k| k == key) { Some(i) => { l.remove(i); } None => l.push(key.into()) } fs::write(note().ok_or(std::io::ErrorKind::NotFound)?, l.join("\n")) }

static ON: OnceLock<Vec<Mod>> = OnceLock::new();
/// Once, at the start of the program. Tests and tools do not call it, so they always see the plain game
pub fn start(keys: &[String]) { let l: Vec<Mod> = if keys.is_empty() { vec![] } else { all().into_iter().filter(|m| keys.contains(&m.key)).filter(|m| { for w in &m.refused { crate::log::note(&format!("mod {} refused: {w}", m.key)); } m.refused.is_empty() }).collect() }; for m in &l { crate::log::note(&format!("mod {}: {}", m.key, m.holds())); for w in &m.wrong { crate::log::note(&format!("mod {}: not understood: {w}", m.key)); } } let _ = ON.set(l); }
pub fn on() -> &'static [Mod] { ON.get().map_or(&[], |l| l) }
/// The texture of a mod; of two mods the later one wins
pub fn texture(u: Uid) -> Option<Dds> { on().iter().rev().filter(|m| m.textures > 0).find_map(|m| hd::read(&m.dir.join("textures"), u).filter(|d| guard::picture(&d.bytes).inspect(|e| crate::log::note(&format!("mod {}: textures/{u:016x}.dds left out: {e}", m.key))).is_none())) }
/// A weight of nothing or less would tear the driving apart, so such a change does not count
fn apply(l: &[Change], car: u32, params: &mut [f64]) { for c in l.iter().filter(|c| c.car.is_none_or(|k| k == car)) { for &i in &c.what { if let Some(p) = params.get_mut(i) { let new = match c.how { How::Times => *p * c.by, How::Set => c.by, How::Add => *p + c.by }; if new.is_finite() && (new > 0. || !NAMES[0].1.contains(&i)) { *p = new; } } } } }
pub fn tune(car: u32, d: &mut Drive) { for m in on() { apply(&m.handling, car, &mut d.params); } }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn lines_of_a_mod() {
        assert_eq!(change("62 power *1.2"), Some(Change { car: Some(62), what: vec![18], how: How::Times, by: 1.2 })); assert_eq!(change("* p298 =35").unwrap().how, How::Set); assert_eq!(change("* top 10").unwrap().how, How::Add);
        for bad in ["power *2", "62 speed *2", "x power *2", "62 mass =900", "62 power *NaN", "62 power *1e30", "62 power * 2"] { assert!(change(bad).is_none(), "{bad}"); }
        assert_eq!(spot("Hill = 1 2 -3 90"), Some(Spot { name: "Hill".into(), at: [1., 2., -3.], heading: 90. })); for bad in ["Hill 1 2 3 4", "= 1 2 3 4", "Hill = 1 2 3", "Hill = 1 2 inf 4"] { assert!(spot(bad).is_none(), "{bad}"); }
        let mut p = vec![10.; 20]; apply(&[change("7 mass *2").unwrap(), change("8 power *3").unwrap(), change("* p1 5").unwrap(), change("* p500 *2").unwrap()], 7, &mut p); assert_eq!((p[0], p[15], p[17], p[18], p[1]), (20., 20., 20., 10., 15.)); apply(&[change("* mass *0").unwrap(), change("* mass *-1").unwrap()], 7, &mut p); assert_eq!(p[0], 20.);
    }
    #[test] fn a_car_keeps_its_number() { let n = number("mazda", "rx-7"); assert_eq!(n, number("Mazda", "RX-7")); assert_ne!(n, number("mazda", "rx-8")); assert!((10_000..60_000).contains(&n)); }
    #[test] fn a_whole_mod() {
        let d = env::temp_dir().join(format!("redsf-mod-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(d.join("textures")).unwrap(); assert!(Mod::read(&d).is_none());
        fs::write(d.join("mod.txt"), "\u{feff}name = A test\r\nby=me # nobody\r\n").unwrap(); fs::write(d.join("handling.txt"), "# all\n* grip *1.1\nnonsense\n").unwrap(); fs::write(d.join("textures/0000000000000001.dds"), b"DDS ").unwrap();
        let m = Mod::read(&d).unwrap(); fs::remove_dir_all(&d).unwrap(); assert_eq!((m.name.as_str(), m.by.as_str(), m.textures, m.handling.len()), ("A test", "me", 1, 1)); assert_eq!(m.wrong, ["handling.txt, line 3"]); assert_eq!(m.holds(), "1 texture, 1 change of driving"); assert!(m.refused.is_empty());
    }
}
