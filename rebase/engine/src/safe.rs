//! Safe options and the detailed log. When the last start of the window ended with a crash, the next one asks whether to go on with less: no ray tracing, none of the extras of the makers of cards, the picture of the original.
//! The user's own settings are not touched: with safe options the picture is kept in a file of its own (`data::style`). They stay on until they are switched off under About, so a card that cannot do more does not crash at every second start.
//! When mods were on in that start, it asks first whether to leave them out this once (DSF_NO_MODS=1, which a program that starts itself again passes on).
//! DSF_SAFE=1: on for this start; 0: off, and nothing is asked. DSF_DETAIL=1: the detailed log for this start
use crate::log; use std::{collections::HashMap, env, fs, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex}};

static ON: AtomicBool = AtomicBool::new(false); pub(crate) static DETAIL: AtomicBool = AtomicBool::new(false);
pub const QUESTION: &str = "The game was unstable the last time. Do you want to turn on safe options? They leave out ray tracing and the extras of the graphics card, and the picture is simpler. Your settings are kept. You can turn them off again under About.";
pub const MODS: &str = "The game stopped the last time, and mods were on. Do you want to start without mods this once? Which mods are on is kept.";
/// Mods are left out of this start
pub fn no_mods() -> bool { env::var("DSF_NO_MODS").is_ok_and(|s| s != "0") }
/// Were mods on in the start with this log (`mods::start` writes them down)
fn modded(t: &str) -> bool { t.lines().any(|l| l.trim_start().split_once("  ").is_some_and(|l| l.1.starts_with("mod ") && !l.1.contains(" refused: "))) }
fn note() -> Option<PathBuf> { crate::data::own("safe-options.txt") }
fn wordy() -> Option<PathBuf> { crate::data::own("detailed-log.txt") }

/// Is as much as possible left out
pub fn on() -> bool { ON.load(Relaxed) }
/// Is every step on the card written down
pub fn detailed() -> bool { DETAIL.load(Relaxed) }
/// Only for the detailed log
pub fn detail(text: impl FnOnce() -> String) { if detailed() { log::note(&text()); } }
fn keep(f: Option<PathBuf>, on: bool) -> Result<(), String> { let Some(f) = f else { return Ok(()) }; if on { fs::write(&f, "on") } else if f.exists() { fs::remove_file(&f) } else { Ok(()) }.map_err(|e| format!("{}: {e}", f.display())) }
/// For the next start: the card is opened differently
pub fn choose(on: bool) -> Result<(), String> { if on { fresh(); } keep(note(), on) }
pub fn choose_detail(on: bool) -> Result<(), String> { DETAIL.store(on, Relaxed); log::note(&format!("detailed log: {on}")); keep(wordy(), on) }
/// What was set the last time with safe options may be what crashed
fn fresh() { if let Some(f) = crate::data::own(PICTURE) { let _ = fs::remove_file(f); } }
/// The settings of the picture while safe options are on
pub const PICTURE: &str = "graphics-safe.txt";

/// Before the card is opened. goes_on: the program has started itself again, so nothing is asked
pub fn begin(goes_on: bool) {
    let there = |f: Option<PathBuf>| f.is_some_and(|f| f.exists()); let said = env::var("DSF_SAFE").ok(); let mut on = said.as_deref().map_or_else(|| there(note()), |s| s != "0"); let mut wide = there(wordy()) || env::var("DSF_DETAIL").is_ok_and(|s| s != "0");
    if !goes_on && said.is_none() && env::var_os("DSF_ASIDE").is_none() { if let Some(t) = last().map(|l| l.1).filter(|t| unstable(t)) {
        log::note("the last start ended badly"); wide = true; // so the next log says more, whatever the answer is
        let less = !no_mods() && modded(&t) && crate::system::ask(MODS); if less { env::set_var("DSF_NO_MODS", "1"); log::note("without mods this once"); } // one thing at a time: if it was the mods, the picture can stay
        /* a phone begins with the least there is, and has asked about the log already (system/android.rs) */ if !less && !on && !cfg!(target_os = "android") && crate::system::ask(QUESTION) { on = true; if let Err(e) = choose(true) { log::note(&format!("safe options cannot be kept: {e}")); } }
    } }
    wide |= on; ON.store(on, Relaxed); DETAIL.store(wide, Relaxed); if on || wide { log::note(&format!("safe options: {on}, detailed log: {wide}")); }
    detail(|| format!("the computer: {} {}, {} threads, {}", env::consts::OS, env::consts::ARCH, std::thread::available_parallelism().map_or(0, |n| n.get()), env::var("PROCESSOR_IDENTIFIER").unwrap_or_default()));
}
/// The log of the start of the window before this one, and what it says. Not one of a test
pub fn last() -> Option<(PathBuf, String)> { before(log::path()?).filter(|l| !l.1.contains("  DSF_ASIDE=")) }
fn before(now: &Path) -> Option<(PathBuf, String)> {
    let all = fs::read_dir(now.parent()?).ok()?.flatten().map(|e| e.path()).filter(|p| p != now && p.extension().is_some_and(|e| e == "log") && p.file_name().is_some_and(|n| n.to_string_lossy().contains("_window_")));
    let last = all.max()?; let t = String::from_utf8_lossy(&fs::read(&last).ok()?).into_owned(); Some((last, t))
}
/// Did it end badly, and could the card have to do with it. A mistake before the card was open (no game, no Vulkan) does not get better with safe options
fn unstable(t: &str) -> bool { !t.contains("  DSF_ASIDE=") && crate::telemetry::broke(t) && (t.contains("graphics card: ") || t.contains("Vulkan: ")) }

static NAMES: Mutex<Option<HashMap<usize, &'static str>>> = Mutex::new(None);
/// Remembers what a shader is called, for the detailed log
pub fn named(name: &'static str, code: &'static [u8]) -> &'static [u8] { NAMES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert(code.as_ptr() as usize, name); code }
pub fn name(code: &[u8]) -> &'static str { NAMES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|n| n.get(&(code.as_ptr() as usize)).copied()).unwrap_or("a shader") }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn asks_after_a_crash_only() {
        let card = "    0.100  graphics card: X\r\n"; let is = |t: &str, yes: bool| assert_eq!(unstable(&format!("{card}{t}")), yes, "{t}");
        is("    1.000  ended with a mistake: Vulkan: drawing (the graphics driver stopped) failed (-4)\r\n", true); is("    1.000  CRASH: 0xc0000005\r\n", true); is("    1.000  ended\r\n", false); is("    1.000  driving\r\n", false);
        is("    1.000  HANG: no picture for 5.0 s\r\n", true); is("    1.000  HANG: no picture for 5.0 s\r\n    9.000  it goes on, after 8.0 s\r\n", false);
        is("    1.000  CRASH: 0xc0000005\r\n           sent to the author of ReDSF: the crash report\r\n", true); // whether it was sent does not matter here
        assert!(!unstable("    0.100  ended with a mistake: no game\r\n")); assert!(unstable("    0.100  ended with a mistake: Vulkan: opening the graphics card failed (-3)\r\n")); is("    0.000  DSF_ASIDE=1\r\n    1.000  CRASH: 0xc0000005\r\n", false);
    }
    #[test] fn looks_at_the_last_start_only() {
        let d = env::temp_dir().join(format!("redsf-safe-{}", std::process::id())); fs::create_dir_all(&d).unwrap(); let f = |n: &str, t: &str| { let p = d.join(n); fs::write(&p, t).unwrap(); p };
        f("2026-12-28_10-00-00_window_9.log", "old"); f("2026-12-29_09-00-00_window_7.log", "last"); f("2026-12-29_09-30-00_film_8.log", "film"); let now = f("2026-12-29_10-00-00_window_1.log", "now"); let t = before(&now); fs::remove_dir_all(&d).unwrap(); assert_eq!(t.map(|l| l.1).as_deref(), Some("last"));
    }
    #[test] fn sees_mods_in_a_log() { assert!(modded("    0.000  asked for: \r\n    0.100  mod my car: 1 car\r\n")); assert!(!modded("    0.100  mod bad refused: A mod may hold no programs: a.exe\r\n    0.200  model 1\r\n")); assert!(!modded("    0.000  asked for: --mod check\r\n")); }
    #[test] fn the_question_is_translated() { for q in [QUESTION, MODS] { assert!(include_str!("words.txt").lines().any(|l| l.starts_with(&format!("{q} | ")))); } }
}
