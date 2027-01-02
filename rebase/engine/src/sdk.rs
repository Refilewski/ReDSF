//! What somebody who makes a mod needs, in the program itself: `ReDSF.exe --mod …` (docs/SDK.md). Reads the game of whoever runs it; what `textures` writes out belongs to the game and is only for working on it
use crate::{carfile, cars::Info, data, mods::{self, Mod, NAMES}, pack::{Dds, Res, Uid}, png};
use std::{collections::HashSet, fs, path::{Path, PathBuf}};

pub const HELP: &str = "ReDSF --mod new NAME                     a new mod in the folder \"mods\", with examples to fill in
ReDSF --mod new NAME lua|ui|pages|rust|c the same with a script to begin with
ReDSF --mod pages [WORD]                 the pages of the game's own interface, for ui.page
ReDSF --mod pages PACKAGE/BLOCK/PAGE     the objects, scenes and shapes of one
ReDSF --mod names                        what a script can read, change and hear of
ReDSF --mod check [NAME or FOLDER]       reads a mod, or all of them, and says what is wrong
ReDSF --mod cars                         the cars of the game and their numbers
ReDSF --mod handling CAR                 the numbers a car drives with
ReDSF --mod textures CAR FOLDER [png]    the pictures of a car, each with its number as name
ReDSF --mod textures city FOLDER [png]   the shared pictures of the city
ReDSF --mod film                         the example films
ReDSF --mod film new NAME EXAMPLE        a copy of one, to change
ReDSF --mod film scenes [SCENE]          the cutscenes of the game, or the cameras and cars of one
ReDSF --mod film check NAME              is it written well, and when each shot begins
ReDSF --mod film look NAME               a small picture of each shot; makes the drives it needs
ReDSF --mod film record NAME             an MP4, needs ffmpeg
png: also as PNG, to look at";
/// Whole scenes as text: name and words. NAME in them becomes the name of the film, so that two films do not share their drives
pub const FILMS: [(&str, &str); 5] = [("chase", include_str!("../../sdk/films/chase.film")), ("meeting", include_str!("../../sdk/films/meeting.film")), ("compare", include_str!("../../sdk/films/compare.film")), ("camera", include_str!("../../sdk/films/camera.film")), ("scene", include_str!("../../sdk/films/scene.film"))];
/// Scripts to begin with: files of the new mod and their words. The sources lie in a folder of their own, main.wasm is made from them
const HEADER: &str = include_str!("../../sdk/scripts/c/redsf.h");
fn script(language: &str) -> Res<Vec<(&'static str, &'static str)>> {
    Ok(match language { "lua" => vec![("main.lua", include_str!("../../sdk/scripts/main.lua"))], "ui" => vec![("main.lua", include_str!("../../sdk/scripts/ui/main.lua"))], "pages" => vec![("main.lua", include_str!("../../sdk/scripts/pages/main.lua"))], "rust" => vec![("script/Cargo.toml", include_str!("../../sdk/scripts/rust/Cargo.toml")), ("script/src/lib.rs", include_str!("../../sdk/scripts/rust/src/lib.rs")), ("script/src/redsf.rs", include_str!("../../sdk/scripts/rust/src/redsf.rs"))], "c" | "c++" | "cpp" => vec![("script/main.c", include_str!("../../sdk/scripts/c/main.c")), ("script/redsf.h", HEADER)], l => return Err(format!("{l}: lua, ui, pages, rust or c")) })
}
/// The first line of an example says what it shows
fn about(t: &str) -> &str { t.lines().next().unwrap_or("").trim_start_matches(['#', ' ']) }
pub fn example(which: &str, name: &str) -> Res<String> { crate::recipe::plain(name)?; let t = FILMS.iter().find(|f| f.0 == which).ok_or_else(|| format!("no example {which}; there are {}", FILMS.map(|f| f.0).join(", ")))?.1; Ok(t.replace("NAME", name)) }
/// `--mod film check|look|record NAME` in the words that the program itself has for films
pub fn film_words(a: Vec<String>) -> Vec<String> {
    let w: Vec<&str> = a.iter().map(|s| s.as_str()).collect(); if w.starts_with(&["--mod", "film", "scenes"]) && w.len() < 5 { return std::iter::once("--scenes".to_string()).chain(a[3..].iter().cloned()).collect(); } let ["--mod", "film", what @ ("check" | "look" | "record"), name] = w[..] else { return a }; let dir = data::films(); let stem = name.strip_suffix(".film").unwrap_or(name); let own = Path::new(name); let file = if own.is_file() { own.to_path_buf() } else { dir.join(format!("{stem}.film")) };
    let out = dir.join(file.file_stem().unwrap_or_default()); let s = |p: &Path| p.to_string_lossy().into_owned(); let (file, out) = (s(&file), s(&out)); let l: Vec<String> = match what { "check" => vec!["--check".into(), file], "look" => vec!["--film".into(), file, "--still".into(), "shots".into(), "--draft".into(), "--out".into(), out], _ => vec!["--film".into(), file, "--out".into(), format!("{out}.mp4")] }; l
}
const HEAD: &str = "name = {}\nby = \nabout = \n";
const HANDLING: &str = "# One change in a line: number of the car (* for all), what, how much. Take away the # in front to use a line.\n# The numbers of the cars: --mod cars. What a car has now: --mod handling 62\n# *1.2 multiplies, =35 sets, 5 adds. Names: mass power top grip brakes steering gears; every other number: p and its number\n# 62 power *1.2\n# *  grip  *1.1\n";
const PLACES: &str = "# More rows on the page Places: Name = x y z direction. Metres and degrees\n# Top of the hill = -320 41 1947 180\n";

/// Names of folders that every system takes and mods.txt can remember
fn plain(name: &str) -> Res<&str> { let n = name.trim(); if n.is_empty() || n.len() > 60 || n.starts_with('.') || !n.chars().all(|c| c.is_ascii_alphanumeric() || " -_.".contains(c)) || n.ends_with('.') { return Err("the name of a mod: letters without accents, digits, space, - and _".into()); } Ok(n) }
pub fn new(home: &Path, name: &str) -> Res<PathBuf> {
    let d = home.join(plain(name)?); if d.exists() { return Err(format!("{} is there already", d.display())); } let bad = |e: std::io::Error| format!("{}: {e}", d.display());
    for k in ["textures", "cars"] { fs::create_dir_all(d.join(k)).map_err(bad)?; } for (f, t) in [("mod.txt", HEAD.replace("{}", name.trim())), ("handling.txt", HANDLING.into()), ("places.txt", PLACES.into())] { fs::write(d.join(f), t).map_err(bad)?; } Ok(d)
}

/// Of the game here: the numbers of its textures and of its cars, and how many numbers the handling of a car has
type Known = (HashSet<Uid>, HashSet<u32>, usize);
/// What is wrong with a texture of a mod. None: nothing
pub fn texture(name: &str, b: &[u8]) -> Option<String> {
    if name.len() != 16 || !name.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) { return Some("its name has to be the number of a texture of the game: 16 of 0-9 and a-f, small letters".into()); }
    if let Some(e) = crate::guard::picture(b) { return Some(e); } let d = Dds { bytes: b.to_vec() }; let block = if d.kind() == b"DXT1" { 8 } else { 16 };
    let (w, h, n) = (d.w(), d.h(), d.mips());
    let need: usize = 128 + (0..n).map(|l| (w >> l).max(1).div_ceil(4) * (h >> l).max(1).div_ceil(4) * block).sum::<usize>(); if b.len() < need { return Some(format!("ends too early: {} bytes instead of {need}", b.len())); }
    if w % 4 != 0 || h % 4 != 0 { return Some(format!("{w}x{h}: both sides have to be multiples of 4")); } if n == 1 && w.max(h) > 8 { return Some("no smaller levels (mipmaps): it will flicker from far away. Save it with them".into()); } None
}
/// Everything that is wrong with a mod, in words. known: when there is a game here
pub fn check(m: &Mod, known: Option<&Known>) -> Vec<String> {
    if !m.refused.is_empty() { return m.refused.iter().map(|w| format!("refused. {w}")).collect(); } let mut l: Vec<String> = m.wrong.iter().map(|w| format!("{w}: not understood")).collect(); let files = |d: &str| { let mut l: Vec<PathBuf> = fs::read_dir(m.dir.join(d)).map_or(vec![], |d| d.flatten().map(|f| f.path()).collect()); l.sort(); l };
    for f in files("textures") {
        let (name, short) = (f.file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned()), f.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())); if f.extension().is_none_or(|e| e != "dds") { l.push(format!("textures/{short}: left out, only .dds is read")); continue; }
        match fs::read(&f) { Err(e) => l.push(format!("textures/{short}: {e}")), Ok(b) => if let Some(e) = texture(&name, &b) { l.push(format!("textures/{short}: {e}")); } else if let (Some(k), Ok(u)) = (known, Uid::from_str_radix(&name, 16)) { if !k.0.contains(&u) { l.push(format!("textures/{short}: the game has no texture with this number")); } } }
    }
    for f in files("cars") { let short = f.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()); if f.extension().is_none_or(|e| !e.eq_ignore_ascii_case("car")) { if f.extension().is_some_and(|e| e == "specs") { if let Some(Err(e)) = crate::handling::Specs::beside(&f) { l.push(format!("cars/{e}")); } } else { l.push(format!("cars/{short}: left out, only .car and .specs are read")); } continue; } match carfile::open(&f) { Err(e) => l.push(format!("cars/{short}: {e}")), Ok(c) => if c.like != 0 && known.is_some_and(|k| !k.1.contains(&c.like)) { l.push(format!("cars/{short}: it should drive like car {}, which the game does not have", c.like)); } } }
    let mut own: HashSet<u32> = m.cars.iter().map(|c| c.0).collect(); if let Some(k) = known { own.extend(&k.1); for c in m.handling.iter().filter_map(|c| c.car).filter(|c| !own.contains(c)) { l.push(format!("handling.txt: car {c} is neither in the game nor in this mod")); } }
    if m.script.is_some() { if let Some(Err(e)) = crate::script::try_out(&m.key, &m.dir) { l.push(format!("script: {e}")); } }
    if let Some(k) = known { for c in &m.handling { if let Some(p) = c.what.iter().find(|p| **p >= k.2) { l.push(format!("handling.txt: there is no p{p}, the last one is p{}", k.2.saturating_sub(1))); } } }
    if m.textures + m.handling.len() + m.places.len() + m.cars.len() == 0 && m.script.is_none() && m.wrong.is_empty() { l.push("nothing in it yet".into()); } l
}

fn known(game: &Path) -> Res<Known> { let mut most = 0; let g = data::garage(game)?; let mut t: HashSet<Uid> = data::map(game)?.textures.keys().copied().collect(); let cars: HashSet<u32> = g.list.iter().map(|i| i.id).filter(|i| *i < 10_000).collect(); for &c in &cars { if let Ok(c) = g.load(c, crate::cars::ALL) { most = most.max(c.drive.params.len()); t.extend(c.textures.iter().chain(&c.scratches).chain(&c.grime).map(|t| t.0)); } } Ok((t, cars, most)) }
fn save(to: &Path, u: Uid, d: &Dds, look: bool) -> Res<()> { let bad = |e: std::io::Error| format!("{}: {e}", to.display()); fs::write(to.join(format!("{u:016x}.dds")), &d.bytes).map_err(bad)?; if look { if let Ok(p) = d.rgba() { fs::write(to.join(format!("{u:016x}.png")), png::write(&p)).map_err(bad)?; } } Ok(()) }
fn model(l: &[Info], id: u32) -> String { l.iter().find(|i| i.id == id).map_or(String::new(), |i| i.model.clone()) }

/// Does a folder, there or not yet, lie in another one
fn within(to: &Path, home: &Path) -> bool { let Ok(home) = fs::canonicalize(home) else { return false }; let Ok(to) = std::path::absolute(to) else { return true }; to.ancestors().find_map(|a| fs::canonicalize(a).ok()).is_none_or(|a| a.starts_with(&home)) }
/// words: what follows --mod
pub fn run(words: &[String]) -> Res<()> {
    let w: Vec<&str> = words.iter().map(|s| s.as_str()).collect(); let id = |s: &str| s.parse::<u32>().map_err(|_| format!("{s} is not the number of a car: --mod cars lists them"));
    match w[..] {
        ["new", name] => { let d = new(&mods::home().ok_or("the program does not know where it is")?, name)?; println!("{}\nPut things into it, see with --mod check whether they are right, then switch it on in the menu under Mods", d.display()); Ok(()) }
        ["new", name, language] => {
            let files = script(language)?; let list = if language == "pages" { Some(crate::pages::lua(&data::need_game()?)?) } else { None }; let d = new(&mods::home().ok_or("the program does not know where it is")?, name)?; for (f, t) in files { let f = d.join(f); let bad = |e: std::io::Error| format!("{}: {e}", f.display()); if let Some(p) = f.parent() { fs::create_dir_all(p).map_err(bad)?; } fs::write(&f, t).map_err(bad)?; } if let Some(t) = list { let f = d.join("lua/pages.lua"); fs::create_dir_all(d.join("lua")).and_then(|_| fs::write(&f, t)).map_err(|e| format!("{}: {e}", f.display()))?; }
            println!("{}\n{}, see with --mod check whether it is right, then switch it on in the menu under Mods", d.display(), if matches!(language, "lua" | "ui" | "pages") { "The script is main.lua" } else { "The sources are in the folder script; make main.wasm from them as the first lines there say" }); Ok(())
        }
        ["names"] => {
            use crate::script::{EVENTS, GET, SET}; println!("Read: redsf.get(name)"); for (n, t) in GET { println!("  {n:16} {t}"); } println!("\nChange: redsf.set(name, values)"); for (n, needs, t) in SET { println!("  {n:16} {:26} {t}", needs.chars().map(|c| if c == 'n' { "number" } else { "text" }).fold(vec![], |mut l: Vec<(&str, usize)>, w| { match l.last_mut() { Some(q) if q.0 == w => q.1 += 1, _ => l.push((w, 1)) } l }).iter().map(|(w, k)| if *k > 1 { format!("{k} {w}s") } else { w.to_string() }).collect::<Vec<_>>().join(", ")); }
            println!("\nHear of: redsf.on(name, function(e) … end)"); println!("  {:16} once a picture; gets the seconds since the last one", "step"); for (i, (n, t)) in EVENTS.iter().enumerate() { println!("  {n:16} {t}  [{i}]"); } println!("\nKeep from start to start: redsf.keep(name, value), redsf.kept(name). A line in the log: print(…)\nThe number in [ ]: which event it is in WebAssembly"); Ok(())
        }
        ["check", ref which @ ..] if which.len() < 2 => {
            let l: Vec<Mod> = match which.first() { None => mods::all(), Some(n) => { let d = [Some(PathBuf::from(n)), mods::folder().map(|d| d.join(n))].into_iter().flatten().find(|d| d.join("mod.txt").is_file()).ok_or(format!("{n}: no folder with a mod.txt in it"))?; vec![Mod::read(&fs::canonicalize(&d).map_err(|e| e.to_string())?).ok_or(format!("{n}: cannot be read"))?] } };
            if l.is_empty() { return Err("no mods here. --mod new NAME makes one".into()); } let known = data::find_game().map(|g| known(&g)).transpose()?; if known.is_none() { println!("The game was not found, so numbers of cars and textures are not checked"); }
            let mut bad = 0; for m in &l { println!("{} ({}): {}", m.name, m.key, m.holds()); for (n, f) in &m.cars { println!("  car {n}: {}", carfile::title(f).unwrap_or_default()); } let mut l = check(m, known.as_ref()); if let (Some(g), Some(Ok((_, o)))) = (data::find_game().filter(|_| m.script.is_some()), crate::script::try_out(&m.key, &m.dir)) { l.extend(crate::pages::trial(&g, &o).into_iter().map(|e| format!("script: {e}"))); } for e in l { println!("  ! {e}"); bad += 1; } } if bad > 0 { Err(format!("{bad} to put right")) } else { println!("All right"); Ok(()) }
        }
        ["film"] => { for (n, t) in FILMS { println!("{n}: {}", about(t)); } Ok(()) }
        ["film", "new", name, which] => { let t = example(which, name)?; let d = data::films(); let f = d.join(format!("{name}.film")); if f.exists() { return Err(format!("{} is there already", f.display())); } fs::create_dir_all(&d).and_then(|_| fs::write(&f, t)).map_err(|e| format!("{}: {e}", f.display()))?; println!("{}\nChange it with any editor of text, or in the program with J. What every word means: docs/SDK.md", f.display()); Ok(()) }
        ["pages", path] if path.contains('/') => {
            let (p, b, s) = crate::pages::address(path)?; let i = crate::scenes::Page::read(&data::need_game()?, p, b, s)?.inside(); println!("{path}"); for (w, n) in [("behind it the game has", &i.behind), ("before it the game has", &i.before)] { if !n.is_empty() { println!("{w} {p}/{b}/{n}"); } } println!("\nScenes: ui.play, ui.frame"); for (n, a, z) in &i.scenes { println!("  {n:44} frames {a} to {z}"); }
            println!("\nObjects: ui.say, ui.show, ui.put, ui.touch"); for (n, k, t) in &i.objects { println!("  {n:44} {k:8} {}", t.replace(['\n', '\r'], " ").chars().take(70).collect::<String>()); } println!("\nShapes of this block: ui.wear"); for s in &i.shapes { println!("  {s}"); } Ok(())
        }
        ["pages", ref word @ ..] if word.len() < 2 => { let w = word.first().map_or(String::new(), |w| w.to_lowercase()); let mut n = 0; crate::pages::all(&data::need_game()?, |t, p| if t.to_lowercase().contains(&w) { let i = p.inside(); println!("{t}  ({} objects, {} scenes)", i.objects.len(), i.scenes.len()); n += 1; })?; println!("{n} pages. --mod pages PACKAGE/BLOCK/PAGE says what is in one"); Ok(()) }
        ["cars"] => { for i in &data::garage(&data::need_game()?)?.list { println!("{:5} {} {}", i.id, i.model, i.class); } Ok(()) }
        ["handling", car] => {
            let g = data::garage(&data::need_game()?)?; let c = g.load(id(car)?, 0)?; println!("# {car} {}: the names, then every number that is not 0", model(&g.list, id(car)?)); for (n, l) in NAMES { println!("{car} {n} {}", l.iter().filter_map(|&i| c.drive.params.get(i)).map(|x| format!("{x}")).collect::<Vec<_>>().join(" ")); }
            for (i, x) in c.drive.params.iter().enumerate().filter(|p| *p.1 != 0.) { println!("{car} p{i} ={x}"); } Ok(())
        }
        ["textures", what, to, ref more @ ..] if more.is_empty() || more == ["png"] => {
            let (game, look, to) = (data::need_game()?, !more.is_empty(), Path::new(to)); if within(to, &game) { return Err("not into the folder of the game: that one is only read".into()); } fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?; let mut n = 0;
            if what == "city" { let m = data::map(&game)?; for (&u, &e) in &m.textures { save(to, u, &m.texture(e)?, look)?; n += 1; } } else { let c = data::garage(&game)?.load(id(what)?, crate::cars::ALL)?; for (u, d) in &c.textures { save(to, *u, d, look)?; n += 1; } }
            println!("{n} pictures in {}\nThey belong to the game: change them for your mod, do not pass on the untouched ones", to.display()); Ok(())
        }
        _ => Err(HELP.into()),
    }
}

#[cfg(test)] mod tests {
    use super::*; use crate::mods::How;
    fn dds(kind: &[u8; 4], w: u32, h: u32, mips: u32) -> Vec<u8> { let mut b = vec![0u8; 128]; b[..4].copy_from_slice(b"DDS "); b[12..16].copy_from_slice(&h.to_le_bytes()); b[16..20].copy_from_slice(&w.to_le_bytes()); b[28..32].copy_from_slice(&mips.to_le_bytes()); b[84..88].copy_from_slice(kind); let n: usize = (0..mips).map(|l| ((w >> l).max(1).div_ceil(4) * (h >> l).max(1).div_ceil(4)) as usize * if kind == b"DXT1" { 8 } else { 16 }).sum(); b.resize(128 + n, 0); b }
    #[test] fn textures_of_a_mod() {
        let n = "2698ee34af521200"; assert_eq!(texture(n, &dds(b"DXT1", 16, 8, 5)), None); assert_eq!(texture(n, &dds(b"DXT5", 64, 64, 7)), None);
        for (n, b, say) in [("wall", dds(b"DXT1", 16, 16, 5), "name"), (n, dds(b"DXT3", 16, 16, 5), "DXT3"), (n, dds(b"DXT1", 16, 16, 1), "smaller"), (n, dds(b"DXT1", 18, 16, 5), "multiples"), (n, dds(b"DXT1", 16, 16, 5)[..200].to_vec(), "early"), (n, b"PNG".to_vec(), "DDS"), (n, dds(b"DXT1", 4, 4, 1)[..128].to_vec(), "early")] { assert!(texture(n, &b).unwrap().contains(say), "{say}"); }
        let mut b = dds(b"DXT1", 16, 16, 5); for i in 0..128 { let was = b[i]; b[i] = 0xFF; let _ = texture(n, &b); b[i] = was; }
    }
    #[test] fn example_films_are_whole() {
        for (n, _) in FILMS { let t = example(n, "my-film").unwrap(); let f = crate::film::Film::read(&t).unwrap_or_else(|e| panic!("{n}: {e}")); assert!(!t.contains("NAME") && about(&t).len() > 20); if f.scene().is_some() { assert_eq!(crate::film::Film::read(&f.text()).unwrap().text(), f.text()); continue; } let has = |x: &str| f.drives.iter().any(|d| d.name == x); assert!(has(&f.take), "{n}");
            for a in &f.cast { if let crate::cast::Role::Drives(d, _) = &a.role { assert!(has(d), "{n}: {d}"); } } for s in &f.shots { assert!(s.to <= f.drives[0].seconds, "{n}"); } assert_eq!(crate::film::Film::read(&f.text()).unwrap().text(), f.text()); } assert!(example("chase", "../x").is_err() && example("none", "x").is_err());
        let w = |l: &str| film_words(l.split(' ').map(String::from).collect()); assert_eq!(w("--mod film check a")[0], "--check"); assert_eq!((w("--mod film scenes"), w("--mod film scenes 66")), (w("--scenes"), w("--scenes 66"))); assert!(w("--mod film record a")[3].ends_with("a.mp4")); for l in ["--mod film", "--mod check", "--mod film new a chase"] { assert_eq!(w(l).join(" "), l); }
    }
    #[test] fn nothing_is_written_into_the_game() {
        let d = std::env::temp_dir().join(format!("redsf-within-{}", std::process::id())); let game = d.join("The Game"); fs::create_dir_all(game.join("media")).unwrap(); fs::create_dir_all(d.join("The Game 2")).unwrap();
        for (t, is) in [("The Game", true), ("The Game/new/deeper", true), ("The Game/media", true), ("The Game 2", false), ("The Game 2/../The Game/x", true), ("out", false), (".", false)] { assert_eq!(within(&d.join(t), &game), is, "{t}"); } fs::remove_dir_all(d).unwrap();
    }
    #[test] fn a_new_mod_is_right_once_something_is_in_it() {
        let home = std::env::temp_dir().join(format!("redsf-sdk-{}", std::process::id())); let d = new(&home, "My mod").unwrap(); assert!(new(&home, "My mod").is_err()); for bad in ["", "../x", "a/b", "C:x", ".x", "x."] { assert!(new(&home, bad).is_err(), "{bad}"); }
        let m = Mod::read(&d).unwrap(); assert_eq!((m.name.as_str(), m.wrong.len()), ("My mod", 0)); assert_eq!(check(&m, None), ["nothing in it yet"]);
        // the examples count once the # in front is gone
        for f in ["handling.txt", "places.txt"] { let t = fs::read_to_string(d.join(f)).unwrap(); let l: String = t.lines().filter_map(|l| l.strip_prefix("# ")).filter(|l| l.starts_with("62 ") || l.starts_with("*  ") || l.starts_with("Top ")).map(|l| format!("{l}\n")).collect(); fs::write(d.join(f), l).unwrap(); }
        let m = Mod::read(&d).unwrap(); assert_eq!((m.handling.len(), m.places.len(), m.handling[0].how), (2, 1, How::Times)); assert!(check(&m, Some(&(HashSet::new(), HashSet::from([62]), 400))).is_empty()); assert_eq!(check(&m, Some(&(HashSet::new(), HashSet::new(), 400))).len(), 1);
        fs::write(d.join("textures/2698ee34af521200.dds"), dds(b"DXT1", 16, 16, 5)).unwrap(); fs::write(d.join("textures/note.png"), "").unwrap(); fs::write(d.join("cars/x.car"), "x").unwrap(); let m = Mod::read(&d).unwrap(); assert_eq!((check(&m, None).len(), check(&m, Some(&(HashSet::new(), HashSet::from([62]), 400))).len()), (2, 3)); fs::remove_dir_all(home).unwrap();
    }
}
