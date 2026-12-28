//! The user's own copy of the game: where it is and what is read from it. Nothing is ever written there.
use crate::{bundle, cars::Garage, map::Map, math::V3, media::Label, pack::Res};
use std::{env, fs, path::{Path, PathBuf}};

/// What the physics needs to know about a car
#[derive(Clone)]
pub struct Drive { pub params: Vec<f64>, pub wheels: Vec<(V3, f64)>, pub hub_y: f64, pub min: V3, pub max: V3, pub shell: Option<(V3, V3)>, pub hull: Vec<V3>, pub pipes: Vec<(V3, V3)> } // pipes: where the exhaust comes out and which way it blows; wheels: hub, radius; shell: the box the game uses in collisions; hull: the corners of the smaller boxes in it, which meet the ground

const NEEDED: [&str; 10] = ["Install/MegaMesh.sp", "Install/dngvehicles.sp", "Install/san_francisco.dngc", "Install/skies.sp", "Locale/English/global.fchunk", "media/Fonts.fchunk", "media/GUI_SinglePlayer.fchunk", "media/ScriptsLuaScripts.fchunk", "media/SfxMisc.fchunk", "media/SfxParticles.fchunk"];
/// The first file of the game that is not there
pub fn missing(game: &Path) -> Option<&'static str> { NEEDED.into_iter().find(|f| { let p = game.join(f); !bundle::has(&p) && !crate::system::real(&p).is_file() }) }
/// Next to the program: the folder chosen by the user
fn note() -> Option<PathBuf> { Some(env::current_exe().ok()?.with_file_name("game-folder.txt")) }
pub fn remember(game: &Path) { if let Some(n) = note() { let _ = fs::write(n, game.to_string_lossy().as_bytes()); } }

/// Settings of the picture, next to the program
pub fn style() -> Option<PathBuf> { Some(env::current_exe().ok()?.with_file_name("graphics.txt")) }

/// How the window stands on the screen, next to the program
pub fn window() -> crate::win::Show { env::current_exe().ok().and_then(|e| fs::read_to_string(e.with_file_name("window.txt")).ok()).map_or(Default::default(), |t| crate::win::Show::read(&t)) }
pub fn keep_window(s: crate::win::Show) { if let Ok(e) = env::current_exe() { let _ = fs::write(e.with_file_name("window.txt"), s.text()); } }

/// Money, tokens, garages and cars of the player (progress.rs), next to the program
pub fn progress() -> Option<PathBuf> { Some(env::current_exe().ok()?.with_file_name("progress.txt")) }

/// The settings the user has kept as the best ones
pub fn best() -> Option<PathBuf> { Some(env::current_exe().ok()?.with_file_name("best.txt")) }
/// Films and the drives they are cut from: engine/films of the project, the folder that DSF_FILMS names, or a folder next to the program
pub fn films() -> PathBuf { if let Some(d) = env::var_os("DSF_FILMS") { return d.into(); } let exe = env::current_exe().unwrap_or_default(); for d in exe.ancestors() { let f = d.join("rebase/engine/films"); if d.join("rebase/engine/src").is_dir() { return f; } } exe.with_file_name("films") }
/// Pictures of the photo mode: engine/photos of the project, the folder that DSF_PHOTOS names, or a folder next to the program
pub fn photos() -> PathBuf { env::var_os("DSF_PHOTOS").map_or_else(|| films().with_file_name("photos"), PathBuf::from) }
/// How loud everything is, how loud the music is, how many cars and how many people there are, 0-1, next to the program
/// Sound, music, traffic, people, how strongly a pad shakes, is there police (0 or 1)
pub fn loudness() -> [f64; 7] { let t = env::current_exe().ok().and_then(|e| fs::read_to_string(e.with_file_name("sound.txt")).ok()).unwrap_or_default(); let mut v = t.split_whitespace().filter_map(|x| x.parse::<f64>().ok()).map(|x| x.clamp(0., 1.)); [0.7, 0.5, 0.6, 0.6, 0.7, 1., 0.].map(|d| v.next().unwrap_or(d)) }
/// Settings of the controls: gears by hand (0 or 1), strength of the wheel's force, does the depth of a key count (0 or 1)
pub fn hands() -> [f64; 3] { let t = env::current_exe().ok().and_then(|e| fs::read_to_string(e.with_file_name("controls.txt")).ok()).unwrap_or_default(); let mut v = t.split_whitespace().filter_map(|x| x.parse::<f64>().ok()).map(|x| x.clamp(0., 1.)); [0., 0.6, 1.].map(|d| v.next().unwrap_or(d)) }
pub fn keep_hands(v: [f64; 3]) { if let Ok(e) = env::current_exe() { let _ = fs::write(e.with_file_name("controls.txt"), v.map(|x| x.to_string()).join(" ")); } }
/// The level of the boost's bar, 0-3 (boost.rs)
pub fn bar() -> usize { env::current_exe().ok().and_then(|e| fs::read_to_string(e.with_file_name("boost.txt")).ok()).and_then(|t| t.trim().parse().ok()).unwrap_or(0) }
pub fn keep_bar(level: usize) { if let Ok(e) = env::current_exe() { let _ = fs::write(e.with_file_name("boost.txt"), level.to_string()); } }
pub fn keep_loudness(v: [f64; 7]) { if let Ok(e) = env::current_exe() { let _ = fs::write(e.with_file_name("sound.txt"), v.map(|x| x.to_string()).join(" ")); } }

/// DSF_GAME_DIR, the program itself (bundle.rs), the remembered folder, or "Driver San Francisco" in one of the folders above the program or the current one
pub fn find_game() -> Option<PathBuf> {
    let mut list: Vec<PathBuf> = env::var_os("DSF_GAME_DIR").map(PathBuf::from).into_iter().chain(bundle::folder("")).collect(); list.extend(note().and_then(|n| fs::read_to_string(n).ok()).map(|s| PathBuf::from(s.trim())));
    for s in [env::current_exe().ok(), env::current_dir().ok()].iter().flatten() { for d in s.ancestors() { list.extend([d.join("Driver San Francisco"), d.to_path_buf()]); } }
    list.into_iter().find(|d| missing(d).is_none())
}
/// Where shops usually install the game: the libraries of Steam and the folder of Ubisoft Connect
pub fn installed() -> Option<PathBuf> {
    let (steam, mut all) = crate::system::shops();
    for s in steam { let list = fs::read_to_string(s.join("steamapps/libraryfolders.vdf")).unwrap_or_default(); all.extend(list.lines().filter_map(|l| l.trim().strip_prefix("\"path\"")).map(|l| PathBuf::from(l.trim().trim_matches('"').replace("\\\\", "\\"))).chain([s.clone()]).map(|d| d.join("steamapps/common"))); }
    all.into_iter().map(|d| crate::system::real(&d.join("Driver San Francisco"))).find(|d| missing(d).is_none())
}
/// The folder the user points at, until it is the right one. None: they gave up
pub fn choose_game() -> Option<PathBuf> {
    loop {
        let d = crate::system::folder("Choose the folder of your copy of Driver: San Francisco, the one with Driver.exe")?; let inside = d.join("Driver San Francisco"); let d = if missing(&d).is_some() && missing(&inside).is_none() { inside } else { d };
        let Some(f) = missing(&d) else { remember(&d); return Some(d) }; if !crate::system::ask(&format!("This is not the folder of the game, or the copy is not complete:\n{}\nis not there.\n\nChoose again?", d.join(f).components().collect::<PathBuf>().display())) { return None; }
    }
}
pub fn need_game() -> Res<PathBuf> { find_game().ok_or_else(|| "The game was not found. Set DSF_GAME_DIR to the folder of Driver: San Francisco (the one with Driver.exe).".into()) }

pub fn garage(game: &Path) -> Res<Garage> { Garage::open(&game.join("Install/dngvehicles.sp")) }
/// The original map, also when a mod has changed the installed one and left a copy
pub fn map(game: &Path) -> Res<Map> { Map::open(&map_file(game), &game.join("Install/MegaMesh.sp")) }
fn map_file(game: &Path) -> PathBuf {
    let kept = game.join("_backup/oryginal-mapy/san_francisco.dngc"); env::var_os("DSF_MAP").map(PathBuf::from).unwrap_or(if kept.is_file() { kept } else { game.join("Install/san_francisco.dngc") })
}
/// Everything the program reads, for bundle.rs: the path inside and the file
pub fn everything(game: &Path) -> Res<Vec<(String, PathBuf)>> {
    let mut all: Vec<_> = NEEDED.iter().map(|f| (f.to_string(), if f.ends_with(".dngc") { map_file(game) } else { game.join(f) })).collect(); let dir = crate::hd::folder().ok_or("no larger textures: folder hd")?;
    for f in ["media/san_franciscoAI.fchunk", "Install/character_global.fchunk", "media/WWiseCollisions.fchunk"] { if game.join(f).is_file() { all.push((f.into(), game.join(f))); } } // traffic, people, hits: the game also runs without them
    let mut big: Vec<_> = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.filter_map(|f| f.ok()).map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "dds")).collect(); big.sort();
    all.extend(big.into_iter().filter_map(|p| Some((format!("hd/{}", p.file_name()?.to_str()?), p)))); Ok(all)
}

/// When the program was built: the window looks whether there is a newer one
pub fn born() -> Option<std::time::SystemTime> { fs::metadata(env::current_exe().ok()?).ok()?.modified().ok() }
/// The tool that puts the real game in the same place (compare/). It is only in the project, not next to a program given to someone
pub fn twin() -> Option<PathBuf> { env::current_exe().ok()?.ancestors().map(|d| d.join("compare/pair.py")).find(|p| p.is_file()) }

/// For the recordings: physics/logs of the project, or a folder next to the program
pub fn logs() -> PathBuf {
    let exe = env::current_exe().unwrap_or_default(); for d in exe.ancestors() { for l in ["physics/logs", "rebase/physics/logs"] { if d.join(l).is_dir() { return d.join(l); } } } exe.with_file_name("logs")
}

/// CHALLENGER R/T -> Challenger R/T: short words and those with digits stay as they are
pub fn plain(s: &str) -> String {
    let word = |w: &str| if w.chars().count() < 4 || w.chars().any(|c| c.is_ascii_digit()) { w.to_string() } else { let mut c = w.chars(); c.next().into_iter().chain(c.as_str().to_lowercase().chars()).collect() };
    s.split(' ').map(|w| w.split('-').map(word).collect::<Vec<_>>().join("-")).collect::<Vec<_>>().join(" ")
}
/// A car on the list: make and the rest of the name, different for every car
#[derive(Clone)]
pub struct Name { pub id: u32, pub make: String, pub model: String }
impl Name { pub fn full(&self) -> String { if self.make == OTHER { self.model.clone() } else { format!("{} {}", self.make, self.model) } } }
const OTHER: &str = "Other";
pub fn names(g: &Garage, labels: &std::collections::HashMap<u32, Label>) -> Vec<Name> {
    let mut all: Vec<(Name, Vec<String>)> = g.list.iter().map(|i| {
        let l = labels.get(&i.id).filter(|l| !l.make.is_empty() && !l.model.is_empty()); let (make, model) = l.map_or((OTHER.into(), i.model.clone()), |l| (plain(&l.make), plain(&l.model)));
        (Name { id: i.id, make, model }, [i.class.split('|').next().unwrap_or("").trim().to_string(), l.map_or(String::new(), |l| l.year.clone()), format!("no. {}", i.id)].into_iter().filter(|s| !s.is_empty()).collect())
    }).collect();
    for k in 0..3 { // the same name twice: add the game's own label, the year, the number
        let same: Vec<bool> = all.iter().map(|a| all.iter().filter(|b| (&a.0.make, &a.0.model) == (&b.0.make, &b.0.model)).count() > 1).collect();
        for (a, _) in all.iter_mut().zip(same).filter(|q| q.1) { if let Some(e) = a.1.get(k) { a.0.model = if k == 0 { format!("{} ({e})", a.0.model) } else { format!("{}, {e})", a.0.model.trim_end_matches(')')) }; } }
    }
    let mut all: Vec<Name> = all.into_iter().map(|a| a.0).collect(); all.sort_by(|a, b| (a.make == OTHER, &a.make, &a.model).cmp(&(b.make == OTHER, &b.make, &b.model))); all
}
