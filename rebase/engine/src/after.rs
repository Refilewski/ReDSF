//! After a crash: the log may go to the author with a yes for this one log, and the drive goes on from the place where it stopped. Also what the user has chosen for the logs: their number, the speed written down often, whether to be asked.
//! While somebody drives the place is kept every few seconds (`place`). A mistake of our own or a driver that stops can offer to start again at once (`mistake`); after a crash of a library only the next start can (`begin`).
use crate::{data, log, safe, system, telemetry};
use std::{fs, process::Command, sync::atomic::{AtomicU8, Ordering::Relaxed}};

pub const KEPT: [usize; 4] = [5, 20, 50, 200];
/// speed: the speed of the picture and its parts every 5 s, not once a minute; kept: a number in `KEPT`; ask: after a crash, whether its log may be sent
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Logs { pub speed: bool, pub kept: usize, pub ask: bool }
impl Logs {
    fn of(t: &str) -> Logs { let get = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(k)?.strip_prefix('=')); Logs { speed: get("speed") == Some("1"), kept: get("kept").and_then(|k| k.parse().ok()).and_then(|k| KEPT.iter().position(|n| *n == k)).unwrap_or(1), ask: get("ask") != Some("0") } }
    fn text(self) -> String { format!("speed={}\nkept={}\nask={}\n", self.speed as u8, KEPT[self.kept], self.ask as u8) }
}
pub fn logs() -> Logs { Logs::of(&data::own("logs.txt").and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default()) }
pub fn keep(l: Logs) -> Result<(), String> { data::own("logs.txt").map_or(Ok(()), |f| fs::write(&f, l.text()).map_err(|e| format!("{}: {e}", f.display()))) }

const PLACE: &str = "last-place.txt"; pub const AGAIN: &str = "--again";
const SEND: &str = "ReDSF stopped because of a mistake the last time. May the log of that start be sent to its author? It holds settings, graphics card, pads, mods and what was done in the menu. Folders and your name are taken out first. Only this one log is sent.";
const ON: &str = "Do you want to go on from the place where the game stopped?"; const RESTART: &str = "Start ReDSF again and go on from the same place?";
/// Where the player is now (`Game::state`), standing still
pub fn place(state: &str) { if let Some(f) = data::own(PLACE) { let mut v: Vec<&str> = state.split(',').collect(); let n = v.len(); for x in v.iter_mut().skip(n.saturating_sub(3)) { *x = "0"; } let _ = fs::write(f, v.join(",")); } }
fn read(t: &str) -> Option<Vec<f64>> { let v: Vec<f64> = t.trim().split(',').map(|x| x.parse().ok().filter(|x: &f64| x.is_finite())).collect::<Option<_>>()?; (v.len() == 21).then_some(v) }
fn take() -> Option<Vec<f64>> { let f = data::own(PLACE)?; let t = fs::read_to_string(&f).ok(); let _ = fs::remove_file(f); read(&t?) }
/// The program ends as it should
pub fn ended() { take(); }
fn may_ask() -> bool { telemetry::ready() && telemetry::level() < telemetry::Level::Crashes && logs().ask }

/// At the start, after the questions of safe.rs. goes_on: the program has started itself again. The answer: where to go on
pub fn begin(goes_on: bool) -> Option<Vec<f64>> {
    let at = take(); if goes_on || std::env::var_os("DSF_ASIDE").is_some() { return None; } let again = std::env::args().any(|a| a == AGAIN); let (path, _) = safe::last().filter(|l| telemetry::broke(&l.1))?;
    if !again && may_ask() && system::ask(SEND) { std::thread::spawn(move || { telemetry::send(&path); }); }
    let at = at?; (again || std::env::var_os("DSF_SAFE").is_none() && system::ask(ON)).then(|| { log::note("goes on from the last place"); at })
}
/// The program has to stop, and the user has read why: may the log be sent, and shall it start again. Only somebody who was driving is asked the second
pub fn mistake() {
    if std::env::var_os("DSF_ASIDE").is_some() || cfg!(target_os = "android") { return; } if may_ask() && system::ask(SEND) { if let Some(p) = log::path() { telemetry::send(p); } }
    let there = data::own(PLACE).is_some_and(|f| f.is_file()); if there && system::ask(RESTART) { if let Some(p) = crate::update::program() { if let Err(e) = Command::new(p).arg(AGAIN).spawn() { log::note(&format!("it does not start again: {e}")); } } }
}

/// The log of now, sent by hand from the menu
static BY_HAND: AtomicU8 = AtomicU8::new(0);
pub fn send_now() { if BY_HAND.load(Relaxed) == 1 { return; } let Some(p) = log::path() else { return }; BY_HAND.store(1, Relaxed); log::note("the user sends this log"); std::thread::spawn(move || BY_HAND.store(if telemetry::send(p) { 2 } else { 3 }, Relaxed)); }
pub fn sending() -> &'static str { ["", "Sending", "Sent", "Did not arrive"][BY_HAND.load(Relaxed) as usize % 4] }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn what_was_chosen_is_read_again() {
        let none = Logs { speed: false, kept: 1, ask: true }; for t in ["", "x", "speed=\nkept=7\nask=", "kept=-1"] { assert_eq!(Logs::of(t), none, "{t}"); }
        for speed in [false, true] { for kept in 0..KEPT.len() { for ask in [false, true] { let l = Logs { speed, kept, ask }; assert_eq!(Logs::of(&l.text()), l); } } }
    }
    /// A place that is damaged, as after a crash while it was written, is none
    #[test] fn a_place_is_whole_or_none() { let good = vec!["1.5"; 21].join(","); assert_eq!(read(&good), Some(vec![1.5; 21])); for bad in [String::new(), vec!["1"; 20].join(","), good.replacen("1.5", "NaN", 1), good.replacen("1.5", "", 1)] { assert!(read(&bad).is_none()); } }
    #[test] fn the_questions_are_translated() { for q in [SEND, ON, RESTART] { assert!(include_str!("words.txt").lines().any(|l| l.starts_with(&format!("{q} | "))), "{q}"); } }
}
