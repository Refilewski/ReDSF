//! The user's own copy of the game: where it is and what is read from it. Nothing is ever written there.
use crate::{bundle, cars::Garage, map::Map, math::V3, media::Label, pack::Res};
use std::{env, fs, path::{Path, PathBuf}};

/// What the physics needs to know about a car
#[derive(Clone)]
pub struct Drive { pub params: Vec<f64>, pub wheels: Vec<(V3, f64)>, pub hub_y: f64, pub min: V3, pub max: V3, pub shell: Option<(V3, V3)>, pub hull: Vec<V3>, pub pipes: Vec<(V3, V3)>, /* the two lamps a light trail comes from */ pub tails: Vec<V3>, pub tow: crate::trailer::Tow } // pipes: where the exhaust comes out and which way it blows; wheels: hub, radius; shell: the box the game uses in collisions; hull: the corners of the smaller boxes in it, which meet the ground

const NEEDED: [&str; 10] = ["Install/MegaMesh.sp", "Install/dngvehicles.sp", "Install/san_francisco.dngc", "Install/skies.sp", "Locale/English/global.fchunk", "media/Fonts.fchunk", "media/GUI_SinglePlayer.fchunk", "media/ScriptsLuaScripts.fchunk", "media/SfxMisc.fchunk", "media/SfxParticles.fchunk"];
/// The game's files that are read, without the languages: for origin.rs
pub fn read_from() -> Vec<&'static str> { NEEDED.iter().copied().filter(|f| !f.starts_with("Locale")).chain(["media/san_franciscoAI.fchunk", "Install/character_global.fchunk", "media/WWiseCollisions.fchunk", "Install/WWiseAmbient.sp"]).collect() }
/// The first file of the game that is not there
pub fn missing(game: &Path) -> Option<&'static str> { NEEDED.into_iter().find(|f| { let p = game.join(f); !bundle::has(&p) && !crate::system::real(&p).is_file() }) }
/// A file of the program itself: settings in `config`, what was earned in `save`, the rest right there (`room`). All of it next to the program, but for an application of macOS in the user's own folder, because an application is signed and is replaced as a whole
pub fn own(name: &str) -> Option<PathBuf> { static MOVED: std::sync::Once = std::sync::Once::new(); let b = base()?; MOVED.call_once(|| gather(&b)); Some(placed(&b, name)) }
fn base() -> Option<PathBuf> {
    let exe = crate::system::program().ok()?; if !cfg!(target_os = "macos") || !exe.parent()?.ends_with("Contents/MacOS") { return Some(exe.parent()?.into()); }
    let dir = PathBuf::from(env::var_os("HOME")?).join("Library/Application Support/ReDSF"); fs::create_dir_all(&dir).ok()?; Some(dir)
}
const ROOMS: [&str; 2] = ["config", "save"];
fn room(name: &str) -> Option<&'static str> { if matches!(name, "mods-kept" | "last-place.txt" | "boost.txt") || name.starts_with("progress") { Some(ROOMS[1]) } else { name.ends_with(".txt").then_some(ROOMS[0]) } }
/// Until 2027-01-01 all of them lay beside the program, and there an older version still writes them: such a file moves into its folder, unless the one in the folder is younger. What cannot be moved is used where it is
fn placed(base: &Path, name: &str) -> PathBuf {
    let flat = base.join(name); let Some(r) = room(name) else { return flat }; let to = base.join(r).join(name); if fs::create_dir_all(base.join(r)).is_err() { return flat; }
    let when = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok(); if let Some(old) = when(&flat) { if when(&to).is_none_or(|new| old >= new && flat.is_file()) && fs::rename(&flat, &to).is_err() && !to.exists() { return flat; } } to
}
/// All that older versions left beside the program, at once. By name: a README.txt there is not ours to move
const OLDER: [&str; 26] = ["beyond.txt", "best.txt", "boost.txt", "controls.txt", "detailed-log.txt", "discord.txt", "driver-asked.txt", "game-folder.txt", "graphics.txt", "graphics-safe.txt", "keys.txt", "language.txt", "last-place.txt", "loading.txt", "logs.txt", "menu.txt", "mods-kept", "mods.txt", "music.txt", "safe-options.txt", "sharper.txt", "sound.txt", "telemetry.txt", "updates.txt", "wheel.txt", "window.txt"];
fn gather(base: &Path) {
    for n in OLDER { placed(base, n); } for e in fs::read_dir(base).into_iter().flatten().flatten() { let n = e.file_name().to_string_lossy().into_owned(); if n.starts_with("progress") && n.ends_with(".txt") { placed(base, &n); } }
}
/// For a version that does not know the folders: everything once more beside the program
pub fn lay_out() { if let Some(b) = base() { spread(&b); } }
pub(crate) fn spread(base: &Path) { for r in ROOMS { for e in fs::read_dir(base.join(r)).into_iter().flatten().flatten() { if e.path().is_file() { if let Err(e) = fs::copy(e.path(), base.join(e.file_name())) { crate::log::note(&format!("a setting stays in {r}: {e}")); } } } } }
/// The folder of the game, chosen by the user
fn note() -> Option<PathBuf> { own("game-folder.txt") }
pub fn remember(game: &Path) { if let Some(n) = note() { let _ = fs::write(n, game.to_string_lossy().as_bytes()); } }

/// Settings of the picture, next to the program; with safe options (safe.rs) in a file of their own
pub fn style() -> Option<PathBuf> { own(if crate::safe::on() { crate::safe::PICTURE } else { "graphics.txt" }) }

/// How the window stands on the screen, next to the program
pub fn window() -> crate::win::Show { own("window.txt").and_then(|f| fs::read_to_string(f).ok()).map_or(Default::default(), |t| crate::win::Show::read(&t)) }
pub fn keep_window(s: crate::win::Show) { if let Some(f) = own("window.txt") { let _ = fs::write(f, s.text()); } }

/// Money, tokens, garages and cars of the player (progress.rs), next to the program
pub fn progress() -> Option<PathBuf> { own("progress.txt") }

/// The settings the user has kept as the best ones
pub fn best() -> Option<PathBuf> { own("best.txt") }
/// Films and the drives they are cut from: engine/films of the project, the folder that DSF_FILMS names, or a folder next to the program
pub fn films() -> PathBuf { if let Some(d) = env::var_os("DSF_FILMS") { return d.into(); } let exe = crate::system::program().unwrap_or_default(); for d in exe.ancestors() { let f = d.join("rebase/engine/films"); if d.join("rebase/engine/src").is_dir() { return f; } } own("films").unwrap_or_default() }
/// Pictures of the photo mode: engine/photos of the project, the folder that DSF_PHOTOS names, or a folder next to the program
pub fn photos() -> PathBuf { env::var_os("DSF_PHOTOS").map_or_else(|| films().with_file_name("photos"), PathBuf::from) }
/// How loud everything is, how loud the music is, how many cars and how many people there are, 0-1, next to the program
/// Sound, music, traffic, people, how strongly a pad shakes, is there police (0 or 1)
pub fn loudness() -> [f64; 7] { let t = own("sound.txt").and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default(); let mut v = t.split_whitespace().filter_map(|x| x.parse::<f64>().ok()).map(|x| x.clamp(0., 1.)); [0.7, 0.5, 0.6, 0.6, 0.7, 1., 0.].map(|d| v.next().unwrap_or(d)) }
/// The music player: does it play, which song, in random order
pub fn music() -> (bool, usize, bool) { tune(&own("music.txt").and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default()) }
fn tune(t: &str) -> (bool, usize, bool) { let v: Vec<usize> = t.split_whitespace().map_while(|x| x.parse().ok()).collect(); let at = |i: usize| v.get(i).copied().unwrap_or(0); (at(0) > 0, at(1), at(2) > 0) }
pub fn keep_music((on, now, mixed): (bool, usize, bool)) { if let Some(f) = own("music.txt") { let _ = fs::write(f, format!("{} {now} {}", on as u8, mixed as u8)); } }
/// Settings of the controls: gears by hand (0 or 1), strength of the wheel's force, does the depth of a key count (0 or 1)
pub fn hands() -> [f64; 4] { let t = own("controls.txt").and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default(); let mut v = t.split_whitespace().filter_map(|x| x.parse::<f64>().ok()).map(|x| x.clamp(0., 1.)); [0., 0.6, 1., 0.5].map(|d| v.next().unwrap_or(d)) }
/// The player's own keys, see `Controls::own`
pub fn keys() -> Option<String> { fs::read_to_string(own("keys.txt")?).ok() }
pub fn keep_keys(text: &str) -> Result<(), String> { let f = own("keys.txt").ok_or("the program does not know where it is")?; fs::write(&f, text).map_err(|e| format!("{}: {e}", f.display())) }
pub fn keep_hands(v: [f64; 4]) { if let Some(f) = own("controls.txt") { let _ = fs::write(f, v.map(|x| x.to_string()).join(" ")); } }
/// Is the menu the one of the game: the player's choice, next to the program. Without it ReDSF's own
/// A film of the game. The scenes write the path as Windows does and do not mind capitals
pub fn film_of(game: &Path, name: &str) -> Result<PathBuf, String> {
    let mut file = game.to_path_buf(); for part in ["Common", "fmv"].into_iter().chain(name.split(['\\', '/'])) { file = fs::read_dir(&file).map_err(|e| format!("{}: {e}", file.display()))?.flatten().find(|f| f.file_name().to_string_lossy().eq_ignore_ascii_case(part)).ok_or_else(|| format!("the game has no film {name}"))?.path(); } Ok(file)
}
pub fn old_menu() -> bool { own("menu.txt").and_then(|f| fs::read_to_string(f).ok()).is_some_and(|t| t.trim() == "original") }
/// Was there a choice between the two menus
pub fn menu_chosen() -> bool { own("menu.txt").is_some_and(|f| f.exists()) }
pub fn keep_menu(original: bool) { if let Some(f) = own("menu.txt") { let _ = fs::write(f, if original { "original" } else { "modern" }); } }
/// The level of the boost's bar, 0-3 (boost.rs)
pub fn bar() -> usize { own("boost.txt").and_then(|f| fs::read_to_string(f).ok()).and_then(|t| t.trim().parse().ok()).unwrap_or(0) }
pub fn keep_loudness(v: [f64; 7]) { if let Some(f) = own("sound.txt") { let _ = fs::write(f, v.map(|x| x.to_string()).join(" ")); } }

/// DSF_GAME_DIR, the program itself (bundle.rs), the remembered folder, or "Driver San Francisco" in one of the folders above the program or the current one
pub fn find_game() -> Option<PathBuf> {
    let mut list: Vec<PathBuf> = env::var_os("DSF_GAME_DIR").map(PathBuf::from).into_iter().chain(bundle::folder("")).collect(); list.extend(note().and_then(|n| fs::read_to_string(n).ok()).map(|s| PathBuf::from(s.trim())));
    for s in [crate::system::program().ok(), env::current_dir().ok()].iter().flatten() { for d in s.ancestors() { list.extend([d.join("Driver San Francisco"), d.to_path_buf()]); } }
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
pub fn map_file(game: &Path) -> PathBuf {
    let kept = game.join("_backup/oryginal-mapy/san_francisco.dngc"); env::var_os("DSF_MAP").map(PathBuf::from).unwrap_or(if kept.is_file() { kept } else { game.join("Install/san_francisco.dngc") })
}
/// Everything the program reads, for bundle.rs: the path inside and the file
pub fn everything(game: &Path) -> Res<Vec<(String, PathBuf)>> {
    let mut all: Vec<_> = NEEDED.iter().map(|f| (f.to_string(), if f.ends_with(".dngc") { map_file(game) } else { game.join(f) })).collect(); let dir = crate::hd::folder().ok_or("no larger textures: folder hd")?;
    for f in ["media/san_franciscoAI.fchunk", "Install/character_global.fchunk", "media/WWiseCollisions.fchunk", "Install/WWiseAmbient.sp"] { if game.join(f).is_file() { all.push((f.into(), game.join(f))); } } // traffic, people, hits: the game also runs without them
    for f in (1..crate::lang::ALL.len()).map(crate::media::locale) { if game.join(&f).is_file() { all.push((f.clone(), game.join(f))); } } // the other languages
    let mut big: Vec<_> = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.filter_map(|f| f.ok()).map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "dds")).collect(); big.sort();
    all.extend(big.into_iter().filter_map(|p| Some((format!("hd/{}", p.file_name()?.to_str()?), p)))); Ok(all)
}

/// When the program was built: the window looks whether there is a newer one
pub fn born() -> Option<std::time::SystemTime> { fs::metadata(crate::system::program().ok()?).ok()?.modified().ok() }
/// The tool that puts the real game in the same place (compare/). It is only in the project, not next to a program given to someone
pub fn twin() -> Option<PathBuf> { crate::system::program().ok()?.ancestors().map(|d| d.join("compare/pair.py")).find(|p| p.is_file()) }

/// For the recordings: physics/logs of the project, or a folder next to the program
pub fn logs() -> PathBuf {
    let exe = crate::system::program().unwrap_or_default(); for d in exe.ancestors() { for l in ["physics/logs", "rebase/physics/logs"] { if d.join(l).is_dir() { return d.join(l); } } } own("logs").unwrap_or_default()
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
#[cfg(test)] mod tests { use super::*;
    #[test] fn the_music_is_read_as_it_was_written() { assert_eq!(tune("1 12 0"), (true, 12, false)); assert_eq!(tune("0 3 1"), (false, 3, true)); assert_eq!(tune(""), (false, 0, false)); assert_eq!(tune("nonsense"), (false, 0, false)); }
}
#[cfg(test)] mod rooms { use super::*;
    #[test] fn old_files_move_into_their_folders() {
        let d = env::temp_dir().join(format!("redsf-rooms-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(d.join("mods-kept")).unwrap(); let is = |p: &str| fs::read_to_string(d.join(p)).unwrap_or("-".into()); let put = |p: &str, t: &str, age: u64| { fs::write(d.join(p), t).unwrap(); fs::File::options().write(true).open(d.join(p)).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(age)).unwrap(); };
        put("graphics.txt", "mine", 50); put("progress.txt", "money 7", 50); put("mods-kept/a.txt", "1", 50); put("README.md", "x", 50);
        for (n, to) in [("graphics.txt", "config/graphics.txt"), ("progress.txt", "save/progress.txt"), ("mods-kept", "save/mods-kept"), ("keys.txt", "config/keys.txt"), ("logs", "logs"), ("car-colours-150.png", "car-colours-150.png")] { assert_eq!(placed(&d, n), d.join(to)); }
        assert_eq!([is("graphics.txt"), is("config/graphics.txt"), is("save/progress.txt"), is("save/mods-kept/a.txt"), is("README.md")], ["-", "mine", "money 7", "1", "x"]);
        // an older version has written since then; and a file that was forgotten there
        put("graphics.txt", "later", 10); put("progress.txt", "money 1", 90); placed(&d, "graphics.txt"); placed(&d, "progress.txt"); assert_eq!([is("config/graphics.txt"), is("save/progress.txt"), is("progress.txt")], ["later", "money 7", "money 1"]);
        put("progress-2.txt", "old", 50); put("sound.txt", "0.5", 50); put("README.txt", "x", 50); gather(&d); assert_eq!([is("save/progress-2.txt"), is("config/sound.txt"), is("sound.txt"), is("README.txt")], ["old", "0.5", "-", "x"]);
        spread(&d); assert_eq!([is("graphics.txt"), is("progress.txt"), is("config/graphics.txt")], ["later", "money 7", "later"]); fs::remove_dir_all(&d).unwrap();
    }
}
