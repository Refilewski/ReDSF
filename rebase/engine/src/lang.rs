//! The language of the texts: what the user has chosen in the menu, otherwise the one of the system, otherwise English. The game's own texts come from its folder Locale, those of the program from words.txt.
//! The program writes everything in English, and only what draws letters asks for the translation: notes, reports and the status on Discord stay English
use std::{collections::HashMap, fs, sync::{atomic::{AtomicUsize, Ordering::Relaxed}, LazyLock, Mutex}};

/// The languages the original offers in its menu: folder in Locale, name of its own, code, number in Windows. In the order of words.txt, and of the original's menu
pub const ALL: [(&str, &str, &str, u16); 7] = [("English", "English", "en", 0x09), ("French", "Français", "fr", 0x0C), ("German", "Deutsch", "de", 0x07), ("Italian", "Italiano", "it", 0x10), ("Russian", "Русский", "ru", 0x19), ("Spanish", "Español", "es", 0x0A), ("Polish", "Polski", "pl", 0x15)];
static NOW: AtomicUsize = AtomicUsize::new(0);
pub fn now() -> usize { NOW.load(Relaxed) }
pub fn set(i: usize) { NOW.store(i.min(ALL.len() - 1), Relaxed); SAID.lock().unwrap().clear(); }
/// By the name of its folder, its own name or its code
pub fn named(n: &str) -> Option<usize> { let n = n.trim().to_lowercase(); ALL.iter().position(|l| [l.0, l.1, l.2].iter().any(|x| x.to_lowercase() == n)) }
/// "pl-PL", "pl_PL.UTF-8"
#[cfg(any(not(windows), test))] fn coded(c: &str) -> Option<usize> { let c = c.trim().split(['-', '_', '.']).next()?.to_lowercase(); ALL.iter().position(|l| l.2 == c) }
pub fn kept() -> usize { crate::data::own("language.txt").and_then(|f| fs::read_to_string(f).ok()).and_then(|t| named(&t)).or_else(system).unwrap_or(0) }
pub fn keep() -> Result<(), String> { let Some(f) = crate::data::own("language.txt") else { return Ok(()) }; fs::write(&f, ALL[now()].0).map_err(|e| format!("{}: {e}", f.display())) }

#[cfg(windows)] fn system() -> Option<usize> { #[link(name = "kernel32")] unsafe extern "system" { fn GetUserDefaultUILanguage() -> u16; } let n = unsafe { GetUserDefaultUILanguage() } & 0x3FF; ALL.iter().position(|l| l.3 == n) }
/// The first language of the system settings; what is set in a terminal is only its own
#[cfg(target_os = "macos")] fn system() -> Option<usize> { let o = std::process::Command::new("/usr/bin/defaults").args(["read", "-g", "AppleLanguages"]).output().ok()?; let t = String::from_utf8_lossy(&o.stdout).into_owned(); coded(t.split(|c: char| !c.is_alphanumeric() && c != '-').find(|w| !w.is_empty())?) }
#[cfg(not(any(windows, target_os = "macos")))] fn system() -> Option<usize> { coded(&["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|n| std::env::var(n).ok()).find(|v| !v.is_empty())?) }

/// A place in a text for something else; true: only for a number
type Holes = Vec<bool>;
struct Pattern { parts: Vec<&'static str>, holes: Holes, to: [&'static str; 6] }
struct Words { whole: HashMap<&'static str, [&'static str; 6]>, with: Vec<Pattern> }
static WORDS: LazyLock<Words> = LazyLock::new(|| {
    let (mut whole, mut with) = (HashMap::new(), vec![]); for (from, to) in lines() { let (parts, holes) = cut(from); if holes.is_empty() { whole.insert(from, to); } else { with.push(Pattern { parts, holes, to }); } }
    with.sort_by_key(|p| std::cmp::Reverse(p.parts.iter().map(|t| t.len()).sum::<usize>())); Words { whole, with } // the one that says the most comes first
});
fn lines() -> impl Iterator<Item = (&'static str, [&'static str; 6])> { include_str!("words.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| { let mut c = l.split(" | "); let from = c.next()?; let to: Vec<_> = c.collect(); Some((from, to.try_into().ok()?)) }) }
/// "{#} of {}" -> "", " of ", "" and the two holes
fn cut(t: &'static str) -> (Vec<&'static str>, Holes) { let (mut parts, mut holes, mut rest) = (vec![], vec![], t); while let Some(i) = rest.find('{') { let Some(j) = rest[i..].find('}') else { break }; parts.push(&rest[..i]); holes.push(&rest[i..i + j] == "{#"); rest = &rest[i + j + 1..]; } parts.push(rest); (parts, holes) }
fn number(t: &str) -> bool { t.contains(|c: char| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit() || " \u{a0}.,+-".contains(c)) }
/// What stands in the holes, when the text is made that way
fn fits<'a>(p: &Pattern, t: &'a str) -> Option<Vec<&'a str>> {
    let mut rest = t.strip_prefix(p.parts[0])?; let mut got = vec![]; let n = p.holes.len();
    for (i, only) in p.holes.iter().enumerate() { let next = p.parts[i + 1]; let at = if i + 1 == n { rest.strip_suffix(next)?.len() } else { rest.find(next)? }; let part = &rest[..at]; if part.trim().is_empty() || *only && !number(part) { return None; } got.push(part); rest = &rest[at + next.len()..]; } Some(got)
}
fn fill(to: &'static str, with: &[String]) -> String { let (parts, _) = cut(to); let mut out = String::new(); let mut rest = to; for (i, p) in parts.iter().enumerate() { out += p; rest = &rest[p.len()..]; if let Some(j) = rest.find('}') { let k = rest[1..j].parse::<usize>().map_or(i, |k| k - 1); out += with.get(k).map_or("", |t| t); rest = &rest[j + 1..]; } } out }
/// None: nothing here knows this text
fn find(t: &str, l: usize) -> Option<String> {
    if let Some(w) = WORDS.whole.get(t) { return Some(w[l].into()); }
    if t.contains("    ") { let all: Vec<_> = t.split("    ").map(|p| find(p, l)).collect(); return all.iter().any(|p| p.is_some()).then(|| t.split("    ").zip(all).map(|(p, q)| q.unwrap_or(p.into())).collect::<Vec<_>>().join("    ")); }
    WORDS.with.iter().find_map(|p| fits(p, t).map(|got| fill(p.to[l], &got.iter().map(|g| find(g, l).unwrap_or(g.to_string())).collect::<Vec<_>>())))
}
static SAID: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
/// A text of the program in the language of now; one that is not in words.txt stays as it is
pub fn say(t: &str) -> String {
    let l = now(); if l == 0 || t.is_empty() { return t.into(); } let mut said = SAID.lock().unwrap(); if let Some(s) = said.get(t) { return s.clone(); }
    let s = find(t, l - 1).unwrap_or_else(|| { if let Some(f) = std::env::var_os("DSF_WORDS") { use std::io::Write; if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(f) { let _ = writeln!(f, "{t}"); } } t.into() });
    if said.len() > 4000 { said.clear(); } said.insert(t.into(), s.clone()); s // numbers that change are new texts each time
}

#[cfg(test)] mod tests {
    use super::*;
    /// Every line of words.txt has all languages with the same places for numbers and names, and stands there once
    #[test] fn the_table_is_whole() {
        let all: Vec<_> = lines().collect(); assert_eq!(all.len(), include_str!("words.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).count(), "a line without six translations"); let mut seen = std::collections::HashSet::new();
        for (from, to) in all { assert!(seen.insert(from), "twice: {from}"); let mut n = cut(from).1; n.sort(); for t in to { let (p, mut h) = cut(t); h.sort(); assert!(!t.trim().is_empty() && h.len() == n.len(), "{from}: {t}"); if !p.is_empty() && !t.contains("{1}") { assert_eq!(h, n, "{from}: {t}"); } } }
    }
    #[test] fn texts_are_put_together() {
        let de = |t: &str| find(t, 1).unwrap_or("?".into()); assert_eq!(de("Graphics"), "Grafik"); assert_eq!(de("3 of 12"), "3 von 12"); assert_eq!(de("Space: fly"), "Leertaste: fliegen"); assert_eq!(de("60 fps (120 shown)    graphics card 14.0 ms"), "60 Bilder/s (120 gezeigt)    Grafikkarte 14.0 ms"); assert_eq!(de("Enter: choose    Esc: back"), "Enter: wählen    Esc: zurück");
        assert_eq!(de("The closest one is 320 m to the left, higher up. Each is worth 500."), "Die nächste: 320 m links, weiter oben. Jede ist 500 wert."); assert_eq!(de("2560x1440, windowed"), "2560x1440, Fenster"); assert_eq!(find("Dodge Challenger", 5), None);
        assert_eq!((coded("pl-PL"), coded("de_DE.UTF-8"), coded("ja"), named("Русский"), named(" polish\n")), (Some(6), Some(2), None, Some(4), Some(6)));
    }
    /// Every hint of the game in every language, with sums that have a gap in them ("2 000", `progress::money`): nothing of it stays English
    #[test] fn the_hints_are_translated() {
        let m = crate::progress::money(12000); let mut all: Vec<String> = ["Map", "Film tokens", "Garage for sale", /* "Shift" is a name */ "Boost and ram", "Repair", "Hold Tab: the map unfolds, with tokens and garages.", "F1: up over the city, and down into another car.", "Hold F2 for the boost. Hold F3 and let go to ram.", "Drive into a garage of your own, or choose Repair the car in the menu."].map(String::from).into();
        for w in ["ahead", "behind you", "to the right", "to the left"] { for h in ["", ", higher up", ", lower down"] { all.push(format!("The closest one is 410 m {w}{h}. Each is worth {m}.")); for p in ["free", &m] { all.push(format!("Downtown, 1120 m {w}{h}: {p}. You have {m}.")); } } }
        for (a, b) in [("Left stick", "takes the car"), ("W A S D or the mouse", "goes down to the street")] { all.push(format!("{a} to fly. Q and E to turn. R and F for the height. F1 {b}. F2 goes back to your car.")); }
        for l in 0..6 { for t in &all { let s = find(t, l).unwrap_or_else(|| panic!("{}: {t}", ALL[l + 1].0)); assert!(!["closest", "Each", "You have", " the ", "ahead", "behind", "higher", "lower", "free", "goes", "takes"].iter().any(|w| s.contains(w)), "{}: {s}", ALL[l + 1].0); } }
    }
    /// The names that stand in lists elsewhere
    #[test] fn the_lists_are_translated() {
        use crate::{controls, film, media, render, sky, win}; let mut all: Vec<&str> = vec![]; all.extend(render::LOOKS.iter().map(|x| x.1)); all.extend(render::QUALITY); all.extend(render::DETAILS); all.extend(render::FILMS); all.extend(render::GRADES); all.extend(render::FOGS.iter().map(|x| x.0)); all.extend(render::SYNCS.iter().map(|x| x.0)); all.extend(sky::HOURS.iter().map(|x| x.1)); all.extend(media::MOODS.iter().map(|x| x.1));
        all.extend(film::CAMS.iter().map(|x| x.1)); all.extend(film::SPLITS.iter().map(|x| x.1)); all.extend(film::HOWS.iter().map(|x| x.1)); all.extend(win::WAYS.iter().map(|x| x.2)); all.extend(render::SWITCHES.iter().map(|x| x.1).filter(|n| !n.contains("Radeon") && !n.starts_with("DLSS") && *n != "Frame generation")); let c = controls::Controls::default(); let list = c.list(); let what: Vec<String> = list.iter().map(|x| x.1.to_string()).collect(); all.extend(what.iter().map(|s| s.as_str()));
        let missing: Vec<_> = all.into_iter().filter(|t| find(t, 5).is_none()).collect(); assert!(missing.is_empty(), "not in words.txt: {missing:?}");
    }
}
