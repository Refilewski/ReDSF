//! Is the driver of the graphics card too old, is the card supported at all, and what picture does it get at the first start. What Vulkan says about the cards comes from gpu.rs (`seen`).
//! Nothing is downloaded: at most the page of the maker opens in the player's browser, after a yes.
use crate::{data, log, system}; use std::{fs, sync::{Mutex, OnceLock}};

/// kind: 1 inside the processor, 2 a card of its own, 4 no card, the processor draws (VkPhysicalDeviceType). room: its own memory in MB
#[derive(Clone, Debug, Default, PartialEq)] pub struct Card { pub name: String, pub vendor: u32, pub api: u32, pub driver: String, pub kind: i32, pub rays: bool, pub room: u64 }
static USED: OnceLock<Card> = OnceLock::new(); static STOPPED: Mutex<Option<(String, u32)>> = Mutex::new(None);
/// The card that is used
pub fn seen(c: Card) { let _ = USED.set(c); }
pub fn card() -> Option<&'static Card> { USED.get() }

const NVIDIA: u32 = 0x10DE; const AMD: u32 = 0x1002; const INTEL: u32 = 0x8086;
fn page(vendor: u32) -> &'static str { match vendor { NVIDIA => "https://www.nvidia.com/en-us/drivers/", AMD => "https://www.amd.com/en/support/download/drivers.html", INTEL => "https://www.intel.com/content/www/us/en/download-center/home.html", _ => "https://support.microsoft.com/windows" } }
/// By the name Windows knows, when there is no driver that could be asked
fn maker(name: &str) -> u32 { let n = name.to_lowercase(); let has = |w: &[&str]| w.iter().any(|w| n.contains(w)); if has(&["nvidia", "geforce", "quadro"]) { NVIDIA } else if has(&["amd", "radeon", "ati "]) { AMD } else if has(&["intel"]) { INTEL } else { 0 } }

fn number(api: u32) -> String { format!("{}.{}.{}", api >> 22, api >> 12 & 0x3FF, api & 0xFFF) }
/// The last number of Vulkan's version grows with every edition of its headers, for all makers alike: 1.3.275 is of January 2024. A driver that was built with an older one is at least that old
const FRESH: u32 = 1 << 22 | 3 << 12 | 275;
fn old(c: &Card) -> bool { c.kind != 4 && c.api < FRESH }

pub const OLD: &str = "The driver of {} is old ({}). With it ReDSF can be slow, draw mistakes or stop. Do you want to open the page with the newest driver and start ReDSF after the update? No: the game starts now, and this driver is not asked about again.";
pub const SLOW: &str = "Windows has no driver for the graphics card, so the processor draws the picture ({}). ReDSF will be far too slow. Do you want to open the page with drivers? No: the game starts anyway.";
const CANNOT: &str = "ReDSF cannot start: the graphics card or its driver is not supported ({}). It needs Vulkan 1.2 or newer. First install the newest driver. GeForce 500, Radeon HD 6000, Intel HD 5000 and older cards cannot do it with any driver.";
const VISIT: &str = " Do you want to open the page with drivers?";
fn fill(t: &str, with: &[&str]) -> String { with.iter().fold(t.into(), |t: String, w| t.replacen("{}", w, 1)) }

/// Why the game cannot start here. all: what Vulkan found. The answer is the text of the error
pub fn stopped(all: &[Card]) -> String {
    let names = if all.is_empty() { system::cards() } else { all.iter().map(|c| format!("{}, driver {}, Vulkan {}", c.name, c.driver, number(c.api))).collect() };
    let vendor = all.iter().map(|c| c.vendor).chain(names.iter().map(|n| maker(n))).find(|v| [NVIDIA, AMD, INTEL].contains(v)).unwrap_or(0);
    let what = if names.is_empty() { "no driver with Vulkan".into() } else if all.is_empty() { format!("{}: no driver with Vulkan", names.join(", ")) } else { names.join("; ") };
    let t = fill(CANNOT, &[&what]); *STOPPED.lock().unwrap() = Some((t.clone(), vendor)); t
}
/// Instead of the bare error: the same words and the way to the driver. False: the error is another one
pub fn explain(e: &str) -> bool {
    let Some((t, vendor)) = STOPPED.lock().unwrap().take().filter(|s| s.0 == e) else { return false }; if !cfg!(windows) { return false; }
    if system::ask(&(t + VISIT)) { system::browse(page(vendor)); } true
}

/// Before the game loads: true, the player wants to update first. Each driver is asked about once. Not on a phone and a Mac, whose drivers come with the program, and not under Wine, where it belongs to Linux
pub fn first() -> bool {
    let Some(c) = card() else { return false }; if cfg!(any(target_os = "android", target_os = "macos")) || std::env::var_os("DSF_ASIDE").is_some() && std::env::var_os("DSF_DRIVER").is_none() { return false; }
    let tried = std::env::var("DSF_DRIVER").unwrap_or_default(); // "old", "none": check_first_start.py looks at the questions
    let t = if c.kind == 4 || tried == "none" { fill(SLOW, &[&c.name]) } else if old(c) || tried == "old" { fill(OLD, &[&c.name, &c.driver]) } else { return false }; log::note(&format!("the driver is old or missing: {c:?}")); if !cfg!(windows) || system::wine() { return false; }
    let (now, file) = (format!("{} {}", c.name, c.driver), data::own("driver-asked.txt")); if file.as_ref().and_then(|f| fs::read_to_string(f).ok()).is_some_and(|t| t.trim() == now) { return false; }
    if system::ask(&t) { system::browse(page(if c.kind == 4 { system::cards().iter().map(|n| maker(n)).find(|v| *v > 0).unwrap_or(0) } else { c.vendor })); return true; }
    if let Some(f) = file { let _ = fs::write(f, now); } false
}

/// The quality (as in render::QUALITY) a mode (LOOKS) begins with on this card. Which mode is the player's own choice. Measured on an RX 9070, the card inside a Ryzen 9800X3D and a phone, the steps between are estimated; `Tune` puts it right
pub fn suggest(c: &Card, look: usize, fingers: bool) -> usize {
    if fingers || c.kind == 4 { return 0; } let own = c.kind == 2;
    if look == 2 { match c.room { r if own && c.rays && r >= 11_000 => 3, r if own && c.rays && r >= 7_500 => 2, _ if own => 1, _ => 0 } } else { match c.room { r if own && r >= 3_500 => 3, _ if own => 2, _ => 1 } }
}
/// The quality for the small pictures of the cars, always in Modern: High as ever, less where the card begins with less, the least with safe options
pub fn photos(c: Option<&Card>, fingers: bool, safe: bool) -> usize { if safe { 0 } else { c.map_or(3, |c| suggest(c, 2, fingers).min(3)) } }
/// The first settings are a guess from the name plate; the city behind the menu then shows what the card can do at the size of this screen. While its pictures take too long the quality goes down, step by step, until the player sets it
#[derive(Default)] pub struct Tune { /* the quality is the program's, not the player's */ pub free: bool, pub on: bool, seen: Vec<f64>, wait: u32 }
/// So much of the 16.7 ms of 60 pictures a second may go before the drive begins, which costs more than the view over the bay [ms]
const ROOM: f64 = 11.;
/// Looks at the card this often after a change before it counts: new shaders and pictures are being made
const REST: u32 = 4;
impl Tune {
    pub fn begin() -> Tune { Tune { free: true, on: true, wait: REST, ..Tune::default() } }
    /// took: what a picture costs the card now [ms], twice a second. Some: the quality to take instead of q
    pub fn step(&mut self, took: f64, q: usize) -> Option<usize> {
        if !self.on || took <= 0. { return None; } if self.wait > 0 { self.wait -= 1; return None; } self.seen.push(took); if self.seen.len() < 5 { return None; }
        let mut v = std::mem::take(&mut self.seen); v.sort_by(f64::total_cmp); if v[2] <= ROOM || q == 0 { self.on = false; return None; } self.wait = REST; Some(q - 1)
    }
}

#[cfg(test)] mod tests { use super::*;
    fn card(name: &str, vendor: u32, minor: u32, patch: u32, kind: i32, rays: bool, room: u64) -> Card { Card { name: name.into(), vendor, api: 1 << 22 | minor << 12 | patch, driver: "1.2".into(), kind, rays, room } }
    #[test] fn a_slow_card_ends_with_what_it_can_do() {
        // what a level costs on cards of different strength: the search stops at the first one that fits, or at the last there is
        let end = |k: f64, from: usize| { let mut t = Tune::begin(); let mut at = from; for _ in 0..400 { if let Some(n) = t.step(k * (1. + at as f64), at) { at = n; } } assert!(!t.on && t.free); at };
        assert_eq!([end(2., 3), end(3., 3), end(5., 3), end(5., 1), end(50., 3)], [3, 2, 1, 1, 0]);
        let mut t = Tune::begin(); for _ in 0..REST { assert_eq!(t.step(400., 3), None); } for ms in [5., 300., 6., 5., 5.] { assert_eq!(t.step(ms, 3), None); } assert!(!t.on, "one slow picture is no slow card");
    }
    #[test] fn only_old_drivers_are_asked_about() {
        assert!(old(&card("GeForce GTX 770", NVIDIA, 2, 175, 2, false, 2048)) && old(&card("a", AMD, 3, 204, 2, true, 8192)));
        for (minor, patch) in [(3, 275), (3, 302), (4, 300), (4, 0)] { assert!(!old(&card("a", AMD, minor, patch, 2, true, 8192)), "1.{minor}.{patch}"); }
    }
    #[test] fn a_card_that_cannot_is_named() {
        let t = stopped(&[card("GeForce GTX 560", NVIDIA, 1, 100, 2, false, 1024)]); assert!(t.contains("GeForce GTX 560, driver 1.2, Vulkan 1.1.100") && !t.contains("{}"), "{t}"); assert_eq!(STOPPED.lock().unwrap().take().unwrap().1, NVIDIA);
        assert_eq!([maker("NVIDIA GeForce GT 540M"), maker("AMD Radeon HD 6800"), maker("Intel(R) HD Graphics 4000"), maker("Microsoft Basic Display Adapter")], [NVIDIA, AMD, INTEL, 0]);
    }
    #[test] fn weak_cards_begin_with_less() {
        let of = |kind, rays, room| [0, 1, 2].map(|look| suggest(&card("a", AMD, 4, 300, kind, rays, room), look, false));
        assert_eq!([of(2, true, 16304), of(2, true, 8192), of(2, false, 4096), of(2, false, 2048), of(1, true, 16000), of(4, false, 32000)], [[3, 3, 3], [3, 3, 2], [3, 3, 1], [2, 2, 1], [1, 1, 0], [0, 0, 0]]);
        assert_eq!(suggest(&card("Adreno", 0x5143, 3, 300, 1, false, 8000), 0, true), 0);
    }
    #[test] fn the_photos_ask_no_more_than_the_first_settings() {
        let of = |kind, rays, room| photos(Some(&card("a", INTEL, 3, 215, kind, rays, room)), false, false);
        assert_eq!([of(1, false, 8080), of(2, false, 6000), of(2, true, 8192), of(2, true, 16304)], [0, 1, 2, 3]); assert_eq!([photos(None, false, false), photos(None, false, true)], [3, 0]);
    }
    /// The questions have all languages, also with names in them
    #[test] fn every_question_is_translated() {
        let was = crate::lang::now(); for l in 1..crate::lang::ALL.len() { crate::lang::set(l); for t in [fill(OLD, &["GeForce GTX 770", "474.89"]), fill(SLOW, &["llvmpipe"]), fill(CANNOT, &["GeForce GTX 560, driver 1.2, Vulkan 1.1.100"]) + VISIT] { let s = crate::lang::say(&t); assert!(s != t && !s.contains('{'), "{l}: {s}"); } } crate::lang::set(was);
    }
}
