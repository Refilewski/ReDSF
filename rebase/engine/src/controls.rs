//! What the player can do, and with which key: the original's assignments, and what the user has changed in the game (media/InputControlSet1.txt, for pads InputControlSet2.txt). Knows nothing of a window or a device. The plan for wheels: CONTROLS.md
use crate::pad::Kind; use std::{collections::{HashMap, HashSet}, ops::{Deref, DerefMut}, path::Path};

/// Keys are scan codes (+256: extended), as in win.rs. The buttons of the mouse are counted from here
pub const MOUSE: u16 = 0x300;
/// A pad: its 15 buttons in SDL's order, from STICKS on the halves of the sticks (left one: left, right, up, down; then the right one), then the triggers
pub const PAD: u16 = 0x400; pub const STICKS: usize = 15; pub const LT: usize = 23; pub const RT: usize = 24; pub const LEVELS: usize = 25;
const fn half(i: u16) -> u16 { PAD + STICKS as u16 + i } const LTRIGGER: u16 = PAD + LT as u16; const RTRIGGER: u16 = PAD + RT as u16;

/// What is held down now: keys and buttons by their codes, and how deep on the pad
pub struct Held { pub keys: HashSet<u16>, pub pad: [f64; LEVELS], /* keys of a keyboard that says how deep, 0-1 */ pub depth: HashMap<u16, f64> }
impl Default for Held { fn default() -> Held { Held { keys: HashSet::new(), pad: [0.; LEVELS], depth: HashMap::new() } } }
impl Deref for Held { type Target = HashSet<u16>; fn deref(&self) -> &HashSet<u16> { &self.keys } }
impl DerefMut for Held { fn deref_mut(&mut self) -> &mut HashSet<u16> { &mut self.keys } }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action { Gas, Brake, Left, Right, Hand, Boost, Ram, Horn, Map, Shift, View, LookLeft, LookRight, LookBack, LookOff, LookUp, LookDown, Ahead, Back, AsideLeft, AsideRight, TurnLeft, TurnRight, Higher, Lower, Home, Next, Previous, Song, GearUp, GearDown, Hint, Pause }
use Action::*;
/// The parts of the list of keys in the menu, in their order
pub const GROUPS: [&str; 5] = ["Driving", "Camera and map", "Shift", "Music", "Menu"];
impl Action { pub fn group(self) -> &'static str { GROUPS[match self { Gas | Brake | Left | Right | Hand | Boost | Ram | Horn | GearUp | GearDown => 0, Map | Hint | View | LookLeft | LookRight | LookBack | LookOff | LookUp | LookDown => 1, Next | Previous | Song => 3, Pause => 4, _ => 2 }] }
    /// When it counts: 1 in the car, 2 above the city, 3 always. The same key may do one thing here and another there
    fn when(self) -> u8 { match self { Shift | Next | Previous | Song | Pause => 3, _ if self.group() == GROUPS[2] => 2, _ => 1 } }
}

/// For each action, in the order of the enum: what it does, for the menu; the game's names for it, with the place in the pair of an axis; the keys when the file does not say.
/// Without a name the file is not asked: the user wants W S A D to drive and the arrows to turn the camera (2026-12-28), the other way round than the game, and M for the music, because W is the gas
type Line = (Action, &'static str, &'static [(&'static str, usize)], &'static [u16]);
const TABLE: [Line; 33] = [
    (Gas, "Gas", &[], &[0x11]), (Brake, "Brake and reverse", &[], &[0x1F]), (Left, "Steer left", &[], &[0x1E]), (Right, "Steer right", &[], &[0x20]),
    (Hand, "Handbrake", &[("Vehicle_HandBrake", 0)], &[0x39]), (Boost, "Boost", &[("Activate_Boost", 0)], &[0x1D]), (Ram, "Ram: hold, let go", &[("Activate_Ram", 0)], &[0x38]), (Horn, "Horn, or the siren", &[("Vehicle_Horn", 0)], &[0x23]), (Map, "The map unfolds, while held", &[("Zoom_Minimap", 0)], &[0x0F]),
    (Shift, "Up, and into another car", &[("Zap_In", 0), ("Zap_In_Ext", 0)], &[0x2A, MOUSE + 1]),
    (View, "Next camera", &[("Camera_Change", 0)], &[0x30]), (LookLeft, "Look left", &[], &[0x14B]), (LookRight, "Look right", &[], &[0x14D]), (LookBack, "Look back", &[], &[0x150]), (LookOff, "Mouse does not turn the camera", &[("Camera_DisableControl", 0)], &[MOUSE + 2]), (LookUp, "Look, camera up", &[], &[0x148]), (LookDown, "Look, camera down", &[], &[]),
    (Ahead, "Ahead", &[("Zap_Move_BackForward", 1)], &[0x11]), (Back, "Backwards", &[("Zap_Move_BackForward", 0)], &[0x1F]), (AsideLeft, "To the left", &[("Zap_Move_LeftRight", 0)], &[0x1E]), (AsideRight, "To the right", &[("Zap_Move_LeftRight", 1)], &[0x20]),
    (TurnLeft, "Turn left", &[("Zap_Look_LeftRight", 0)], &[0x14B]), (TurnRight, "Turn right", &[("Zap_Look_LeftRight", 1)], &[0x14D]), /* the game's Zap_Up goes nearer, Zap_Down away: its own hints show it so */ (Higher, "Higher", &[("Zap_Down", 0)], &[0x150]), (Lower, "Lower", &[("Zap_Up", 0)], &[0x148]), (Home, "Back to your car", &[("Zap_Return", 0)], &[0x2C]),
    (Next, "Next song", &[("Jukebox_NextTrack", 0)], &[0x12]), (Previous, "Song before", &[("Jukebox_PrevTrack", 0)], &[0x10]), (Song, "Music on or off", &[], &[0x32]), (GearUp, "Gear up, by hand", &[], &[0x13]), (GearDown, "Gear down, by hand", &[], &[0x21]), (Hint, "Hint", &[], &[0x29]), (Pause, "This menu", &[("PauseButton", 0)], &[0x01]),
];

/// The same for a pad, in the same order: the game's names, the buttons when the file does not say
type PadLine = (&'static [(&'static str, usize)], &'static [u16]);
const PADS: [PadLine; 33] = [
    (&[("Vehicle_Accelerate", 0)], &[RTRIGGER]), (&[("Vehicle_Reverse", 0)], &[LTRIGGER]), (&[("Vehicle_Steer", 0)], &[half(0)]), (&[("Vehicle_Steer", 1)], &[half(1)]), (&[("Vehicle_HandBrake", 0)], &[PAD + 1]), (&[("Activate_Boost", 0)], &[half(2)]), (&[("Activate_Ram", 0)], &[PAD + 9]), (&[("Vehicle_Horn", 0)], &[PAD + 7]), (&[("Zoom_Minimap", 0)], &[PAD + 3]),
    (&[("Zap_In", 0)], &[PAD]), (&[("Camera_Change", 0)], &[PAD + 4]), (&[("Camera_LookLeft", 0)], &[half(4)]), (&[("Camera_LookRight", 0)], &[half(5)]), (&[("Camera_LookBack", 0)], &[PAD + 8]), (&[("Camera_DisableControl", 0)], &[PAD + 10]), /* not from the file: its Camera_LookUp is the stick pulled down, for a camera that tilts; the camera of the car has the stick itself (0x5B01E0) */ (&[], &[half(6)]), (&[], &[half(7)]),
    (&[("Zap_Move_BackForward", 1)], &[half(2)]), (&[("Zap_Move_BackForward", 0)], &[half(3)]), (&[("Zap_Move_LeftRight", 0)], &[half(0)]), (&[("Zap_Move_LeftRight", 1)], &[half(1)]), (&[("Zap_Look_LeftRight", 0)], &[half(4)]), (&[("Zap_Look_LeftRight", 1)], &[half(5)]),
    (&[("Zap_Down", 0), ("Zap_Down", 1)], &[half(7), LTRIGGER]), (&[("Zap_Up", 0), ("Zap_Up", 1)], &[half(6), RTRIGGER]), (&[("Zap_Return", 0)], &[PAD + 10]), (&[("Jukebox_NextTrack", 0)], &[PAD + 14]), (&[("Jukebox_PrevTrack", 0)], &[PAD + 13]), (&[("Jukebox_Pause", 0)], &[PAD + 12]), (&[], &[PAD + 10]), (&[], &[PAD + 2]), (&[("Focus", 0)], &[PAD + 2]), (&[("PauseButton", 0)], &[PAD + 6]),
];
/// The game's names of the buttons, without BUTTON_XI_, in SDL's order (GUIDE is SDL's), then the names on an Xbox pad, on Sony's
const BUTTONS: [(&str, &str, &str); 15] = [("A", "A", "Cross"), ("B", "B", "Circle"), ("X", "X", "Square"), ("Y", "Y", "Triangle"), ("BACK", "Back", "Share"), ("GUIDE", "Guide", "PS"), ("START", "Start", "Options"), ("LEFT_THUMB", "Left stick pressed", "L3"), ("RIGHT_THUMB", "Right stick pressed", "R3"), ("LEFT_SHOULDER", "LB", "L1"), ("RIGHT_SHOULDER", "RB", "R1"),
    ("DPAD_UP", "Cross up", "Cross up"), ("DPAD_DOWN", "Cross down", "Cross down"), ("DPAD_LEFT", "Cross left", "Cross left"), ("DPAD_RIGHT", "Cross right", "Cross right")];
const HALVES: [(&str, &str); 8] = [("-STICK_XI_LEFT_HORZ", "Left stick left"), ("+STICK_XI_LEFT_HORZ", "Left stick right"), ("+STICK_XI_LEFT_VERT", "Left stick up"), ("-STICK_XI_LEFT_VERT", "Left stick down"), ("-STICK_XI_RIGHT_HORZ", "Right stick left"), ("+STICK_XI_RIGHT_HORZ", "Right stick right"), ("+STICK_XI_RIGHT_VERT", "Right stick up"), ("-STICK_XI_RIGHT_VERT", "Right stick down")];
/// A word of the file: a key, a button of the mouse or of a pad, half of a stick
fn control(word: &str) -> Option<u16> {
    if let Some(i) = HALVES.iter().position(|h| h.0 == word) { return Some(half(i as u16)); }
    match word.strip_prefix("BUTTON_XI_") { Some("LEFT_TRIGGER") => Some(LTRIGGER), Some("RIGHT_TRIGGER") => Some(RTRIGGER), Some(b) => BUTTONS.iter().position(|q| q.0 == b).map(|i| PAD + i as u16), None => word.strip_prefix("BUTTON_").and_then(code) }
}
/// The name of a button, a half of a stick or a trigger
pub fn button(code: u16, kind: Kind) -> String {
    let i = (code - PAD) as usize; let sony = kind != Kind::Xbox;
    match i { 4 if kind == Kind::Sony5 => "Create", 4 if kind == Kind::Sony3 => "Select", 6 if kind == Kind::Sony3 => "Start", LT => if sony { "L2" } else { "LT" }, RT => if sony { "R2" } else { "RT" }, _ if i < STICKS => if sony { BUTTONS[i].2 } else { BUTTONS[i].1 }, _ => HALVES[i - STICKS].1 }.into()
}
/// The picture of a button as a letter: `media::ICONS` and on, in the order of assets/pads.png (an Xbox pad, Sony's, then what differs on a DualShock 3 and a DualSense)
pub fn icon(code: u16, kind: Kind) -> String {
    let i = (code - PAD) as u32; let n = match (kind, i) { (Kind::Xbox, _) => i, (Kind::Sony3, 4) => 50, (Kind::Sony3, 6) => 51, (Kind::Sony5, 4) => 52, (Kind::Sony5, 6) => 53, _ => i + LEVELS as u32 }; char::from_u32(crate::media::ICONS + n).map(String::from).unwrap_or_default()
}
/// In the menu a pad does what these keys do: the cross and the left stick, A, B; Start leaves it
pub fn in_menu(k: u16) -> Option<u16> { match k.checked_sub(PAD)? as usize { 11 | 17 => Some(0x148), 12 | 18 => Some(0x150), 13 | 15 => Some(0x14B), 14 | 16 => Some(0x14D), 0 => Some(0x1C), 1 => Some(0x01), _ => None } }

/// The game's names of the keys, without BUTTON_, their codes and what we call them. Those that no file of the game uses (F1 to F12, the block of digits and so on) are guesses from the names in Driver.exe
const KEYS: [(&str, u16, &str); 37] = [
    ("ESCAPE", 0x01, "Esc"), ("RETURN", 0x1C, "Enter"), ("SPACE", 0x39, "Space"), ("TAB", 0x0F, "Tab"), ("GRAVE", 0x29, "~"), ("BACKSPACE", 0x0E, "Backspace"), ("LSHIFT", 0x2A, "Left Shift"), ("RSHIFT", 0x36, "Right Shift"), ("LCONTROL", 0x1D, "Left Ctrl"), ("RCONTROL", 0x11D, "Right Ctrl"), ("LALT", 0x38, "Left Alt"), ("RALT", 0x138, "Right Alt"),
    ("UP", 0x148, "Up"), ("DOWN", 0x150, "Down"), ("LEFT", 0x14B, "Left"), ("RIGHT", 0x14D, "Right"), ("PGUP", 0x149, "Page Up"), ("PGDN", 0x151, "Page Down"), ("HOME", 0x147, "Home"), ("END", 0x14F, "End"), ("INSERT", 0x152, "Insert"), ("DELETE", 0x153, "Delete"), ("NUMPADENTER", 0x11C, "Enter (digits)"),
    ("MINUS", 0x0C, "-"), ("EQUALS", 0x0D, "="), ("LBRACKET", 0x1A, "["), ("RBRACKET", 0x1B, "]"), ("SEMICOLON", 0x27, ";"), ("APOSTROPHE", 0x28, "'"), ("COMMA", 0x33, ","), ("PERIOD", 0x34, "."), ("SLASH", 0x35, "/"), ("BACKSLASH", 0x2B, "\\"), ("CAPITAL", 0x3A, "Caps Lock"),
    ("MOUSE_1", MOUSE + 1, "Left mouse button"), ("MOUSE_2", MOUSE + 2, "Right mouse button"), ("MOUSE_3", MOUSE + 3, "Middle mouse button"),
];
/// Rows of the keyboard: the code of the first key, then one after another
const ROWS: [(u16, &str); 4] = [(0x02, "1234567890"), (0x10, "QWERTYUIOP"), (0x1E, "ASDFGHJKL"), (0x2C, "ZXCVBNM")];

fn code(name: &str) -> Option<u16> {
    if let Some(k) = KEYS.iter().find(|k| k.0 == name) { return Some(k.1); }
    if name.len() == 1 { return ROWS.iter().find_map(|r| r.1.find(name).map(|i| r.0 + i as u16)); }
    if let Some(d) = name.strip_prefix("NUMPAD").and_then(|d| d.parse::<usize>().ok()) { return [0x52, 0x4F, 0x50, 0x51, 0x4B, 0x4C, 0x4D, 0x47, 0x48, 0x49].get(d).copied(); }
    match name.strip_prefix('F')?.parse::<u16>().ok()? { n @ 1..=10 => Some(0x3A + n), n @ 11..=12 => Some(0x4C + n), _ => None }
}
/// The name of a key for keys.txt, the other way round than `code`; None: a key that has no name here
fn spelled(k: u16) -> Option<String> {
    if let Some(q) = KEYS.iter().find(|q| q.1 == k) { return Some(q.0.into()); } if let Some(c) = ROWS.iter().find_map(|r| r.1.chars().nth(k.checked_sub(r.0)? as usize)) { return Some(c.into()); }
    (1..=12).map(|n| format!("F{n}")).chain((0..10).map(|n| format!("NUMPAD{n}"))).find(|n| code(n) == Some(k))
}
pub fn called(code: u16) -> String {
    if let Some(k) = KEYS.iter().find(|k| k.1 == code) { return k.2.into(); }
    if let Some(c) = ROWS.iter().find_map(|r| r.1.chars().nth(code.checked_sub(r.0)? as usize)) { return c.into(); }
    match code { 0x3B..=0x44 => format!("F{}", code - 0x3A), 0x57 | 0x58 => format!("F{}", code - 0x4C), _ => (0..10).find(|d| self::code(&format!("NUMPAD{d}")) == Some(code)).map_or(format!("key {code}"), |d| format!("{d} (digits)")) }
}

/// Reads the file into the lists of keys. right: does a code belong to this device at all
fn fill<'a>(text: &str, lists: impl Iterator<Item = (&'a mut Vec<u16>, &'static [(&'static str, usize)])>, right: &dyn Fn(u16) -> bool) {
    let words: Vec<&str> = text.lines().flat_map(|l| l.split('#').next().unwrap_or("").split_whitespace()).collect(); let mut all: Vec<(&str, &[&str])> = vec![];
    for (i, _) in words.iter().enumerate().filter(|w| *w.1 == "ACTION") { let rest = &words[i + 1..]; let end = rest.iter().position(|w| *w == "END" || *w == "ACTION").unwrap_or(rest.len()); if end >= 3 && rest.get(end) == Some(&"END") { all.push((rest[0], &rest[2..end])); } }
    for (keys, names) in lists {
        if names.is_empty() { continue; } let said: Vec<Option<u16>> = names.iter().filter_map(|(name, at)| { let w = all.iter().rev().find(|a| a.0 == *name)?.1.get(*at)?; if *w == "NULL" { Some(None) } else { control(w).filter(|k| right(*k)).map(Some) } }).collect();
        if said.len() == names.len() { *keys = said.into_iter().flatten().collect(); }
    }
}

/// A line of keys.txt: the number of the action and its keys
fn said(l: &str) -> Option<(usize, Vec<u16>)> {
    let mut w = l.split('#').next().unwrap_or("").split_whitespace(); let n = w.next()?; let a = TABLE.iter().position(|t| format!("{:?}", t.0).eq_ignore_ascii_case(n))?; let w: Vec<String> = w.map(str::to_uppercase).collect();
    if w == ["NONE"] { return Some((a, vec![])); } let k: Vec<u16> = w.iter().map(|n| code(n)).collect::<Option<_>>()?; (!k.is_empty()).then_some((a, k))
}

/// pad: was a pad the last thing the player used, and whose signs are on it: then the hints name its buttons
/// was: the keys without keys.txt
pub struct Controls { keys: Vec<Vec<u16>>, was: Vec<Vec<u16>>, pads: Vec<Vec<u16>>, pub pad: Option<Kind> }
impl Default for Controls { fn default() -> Controls { let keys: Vec<Vec<u16>> = TABLE.iter().map(|l| l.3.to_vec()).collect(); Controls { was: keys.clone(), keys, pads: PADS.iter().map(|l| l.1.to_vec()).collect(), pad: None } } }
impl Controls {
    /// The user's own files, read where the game keeps them. Without them: the original's defaults
    pub fn load(game: &Path) -> Controls { let text = |n: &str| crate::bundle::read(&game.join(n)).map_or(String::new(), |b| String::from_utf8_lossy(&b).into_owned()); let mut c = Controls::read(&text("media/InputControlSet1.txt"), &text("media/InputControlSet2.txt")); if let Some(t) = crate::data::keys() { c.own(&t); } c }
    /// ACTION name, BUTTON or AXIS, one or two controls, END. An action the file leaves out, or gives a key we do not know, keeps its defaults; NULL takes the key away
    pub fn read(keys: &str, pads: &str) -> Controls {
        let mut c = Controls::default(); fill(keys, c.keys.iter_mut().zip(TABLE.iter().map(|l| l.2)), &|k| k < PAD); fill(pads, c.pads.iter_mut().zip(PADS.iter().map(|l| l.0)), &|k| k >= PAD);
        for (now, was) in [(&mut c.keys, 0x01), (&mut c.pads, PAD + 6)] { if now[Pause as usize].is_empty() { now[Pause as usize] = vec![was]; } } c.was = c.keys.clone(); c // without the menu nobody could leave
    }
    /// config/keys.txt next to the program stands above everything: a line for each action, its name in `Action` and one or more keys, "Gas UP" or "Map TAB M"; NONE takes the key away. A line that is not understood changes nothing
    pub fn own(&mut self, text: &str) {
        for l in text.lines() { if let Some((a, k)) = said(l) { self.keys[a] = k; } }
    }
    /// The text of keys.txt after a change in the menu: a line for each action whose keys are the player's own. What the player wrote beside them stays
    pub fn text(&self, old: &str) -> String {
        let line = |a: usize| format!("{:?} {}", TABLE[a].0, if self.keys[a].is_empty() { "NONE".into() } else { self.keys[a].iter().filter_map(|k| spelled(*k)).collect::<Vec<_>>().join(" ") }); let (mut out, mut done) = (String::new(), HashSet::new());
        for l in old.lines() { match said(l) { None => { out += l; out.push('\n'); } Some((a, k)) => if self.keys[a] != self.was[a] && done.insert(a) { out += &if k == self.keys[a] { l.into() } else { line(a) + &l.find('#').map_or(String::new(), |i| format!(" {}", &l[i..])) }; out.push('\n'); } } }
        for a in (0..TABLE.len()).filter(|a| self.keys[*a] != self.was[*a] && !done.contains(a)) { out += &line(a); out.push('\n'); } out
    }
    /// Gives an action this key in place of those it had. When another action had it that counts at the same time, the two change keys, or the other one is left without. Says what happened; a mistake: why this key cannot be used
    pub fn put(&mut self, a: Action, k: u16) -> Result<String, String> {
        if k == 0x01 || k == 0x57 { return Err(format!("{} always does the same", called(k))); } if k >= PAD || spelled(k).is_none() { return Err("This key has no name here, take another one".into()); }
        let i = a as usize; if self.keys[i] == [k] { return Ok(String::new()); } let old = self.keys[i].first().copied().filter(|o| *o != k); let hit = |c: &Controls, b: Action, k: u16| TABLE.iter().map(|l| l.0).find(|o| *o != b && o.when() & b.when() != 0 && c.keys[*o as usize].contains(&k)); let mut news = vec![];
        self.keys[i] = vec![k];
        while let Some(b) = hit(self, a, k) {
            let q = b as usize; self.keys[q].retain(|x| *x != k); if let Some(o) = old.filter(|o| self.keys[q].is_empty() && hit(self, b, *o).is_none()) { self.keys[q] = vec![o]; }
            news.push(format!("{}: now {}", TABLE[q].1, self.keys[q].first().map_or("no key".into(), |x| called(*x))));
        } Ok(news.join("; "))
    }
    /// All keys as they are without keys.txt
    pub fn forget(&mut self) { self.keys = self.was.clone(); }
    /// The first button of an action, for the buttons of a wheel, which count as those of a pad
    pub fn button(&self, a: Action) -> u16 { self.pads[a as usize].first().copied().unwrap_or(0) }
    fn both(&self, a: Action) -> impl Iterator<Item = &u16> { self.keys[a as usize].iter().chain(&self.pads[a as usize]) }
    pub fn is(&self, a: Action, k: u16) -> bool { self.both(a).any(|q| *q == k) }
    pub fn on(&self, a: Action, down: &Held) -> bool { self.both(a).any(|k| down.contains(k)) }
    /// How much, 0-1: a key all or nothing, unless its keyboard says how deep, a stick or trigger as deep as it is
    pub fn much(&self, a: Action, down: &Held) -> f64 { let [keys, pad] = self.each(a, down); keys.max(pad) }
    fn each(&self, a: Action, down: &Held) -> [f64; 2] { [self.keys[a as usize].iter().map(|k| down.depth.get(k).copied().unwrap_or(down.contains(k) as u8 as f64)).fold(0., f64::max), self.pads[a as usize].iter().map(|k| down.pad[(*k - PAD) as usize]).fold(0., f64::max)] }
    /// The steering, -1 to 1: the keys and the pad each for itself, because the car follows them differently (`Vehicle::hands_on`)
    pub fn steer(&self, down: &Held) -> [f64; 2] { let (l, r) = (self.each(Action::Left, down), self.each(Action::Right, down)); [l[0] - r[0], l[1] - r[1]] }
    /// -1 to 1
    pub fn axis(&self, less: Action, more: Action, down: &Held) -> f64 { self.much(more, down) - self.much(less, down) }
    /// The first key of an action, or the first button when the pad was used last, for hints
    pub fn name(&self, a: Action) -> String { match self.pad { Some(kind) => self.pads[a as usize].first().map(|k| icon(*k, kind)), None => self.keys[a as usize].first().map(|k| called(*k)) }.unwrap_or("no key".into()) }
    /// The key that takes what a panel of the game offers
    pub fn accept(&self) -> String { self.pad.map_or_else(|| called(0x1C), |kind| icon(PAD, kind)) }
    /// For the page "Keys": what, with what
    pub fn list(&self) -> Vec<(Action, &'static str, String)> { TABLE.iter().zip(&self.keys).map(|(l, k)| (l.0, l.1, if k.is_empty() { "no key".into() } else { k.iter().map(|k| called(*k)).collect::<Vec<_>>().join(", ") })).collect() }
    pub fn buttons(&self, kind: Kind) -> Vec<(Action, &'static str, String)> { TABLE.iter().zip(&self.pads).filter(|(l, _)| l.0 != LookOff).map(|(l, k)| (l.0, l.1, if k.is_empty() { "no button".into() } else { k.iter().map(|k| icon(*k, kind)).collect::<Vec<_>>().join(" ") })).collect() }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn own_keys_stand_above() { let mut c = Controls::default(); c.own("# mine\nGas UP\nlookup w # camera\nHand SPACE X\nBrake NOKEY\nNothing UP\nLeft"); assert!(c.is(Gas, 0x148) && !c.is(Gas, 0x11) && c.is(LookUp, 0x11) && c.is(Hand, 0x39) && c.is(Hand, 0x2D) && c.is(Brake, 0x1F) && c.is(Left, 0x1E)); }
    #[test] fn a_key_from_the_menu() {
        let mut c = Controls::default(); for l in &TABLE { for k in l.3 { assert!(!TABLE.iter().any(|o| o.0 != l.0 && o.0.when() & l.0.when() != 0 && o.3.contains(k)), "{:?} shares a key", l.0); } }
        assert_eq!(c.put(Gas, 0x148).unwrap(), "Look, camera up: now W"); assert!(c.is(Gas, 0x148) && !c.is(Gas, 0x11) && c.is(LookUp, 0x11) && !c.is(LookUp, 0x148) && c.is(Ahead, 0x11) && c.is(Lower, 0x148)); // above the city nothing changes
        assert_eq!(c.put(Hand, 0x2D).unwrap(), ""); assert_eq!(c.put(LookDown, 0x39).unwrap(), ""); assert_eq!(c.put(LookDown, 0x1D).unwrap(), "Boost: now Space");
        assert_eq!(c.put(Gas, 0x2A).unwrap(), "Up, and into another car: now Left mouse button"); assert!(c.is(Shift, MOUSE + 1) && !c.is(Shift, 0x2A)); // it still has the button of the mouse
        let mut d = Controls::default(); assert_eq!(d.put(Gas, 0x32).unwrap(), "Music on or off: now no key"); // W moves ahead above the city, where the music counts too
        for k in [0x01, 0x57, 0x15B, PAD] { let was = d.keys.clone(); assert!(d.put(Brake, k).is_err()); assert_eq!(d.keys, was); }
        for c in [c, d] { let mut e = Controls::default(); e.own(&c.text("")); assert_eq!(e.keys, c.keys); }
    }
    #[test] fn the_players_words_stay() {
        let mut c = Controls::default(); let t = "# mine\nGas UP # the arrow\nnot a line\n\nBrake DOWN\nBrake x\nHand space\n"; c.own(t); assert_eq!(c.text(t), "# mine\nGas UP # the arrow\nnot a line\n\nBrake X\n"); // the last line for the brake counts; the handbrake has that key anyway
        c.put(Gas, 0x24).unwrap(); assert_eq!(c.text(t), "# mine\nGas J # the arrow\nnot a line\n\nBrake X\n"); c.forget(); assert_eq!(c.text(t), "# mine\nnot a line\n\n"); assert!(c.is(Gas, 0x11));
    }
    #[test] fn the_table_follows_the_enum() { for (i, l) in TABLE.iter().enumerate() { assert_eq!(l.0 as usize, i, "{:?}", l.0); assert_eq!(l.0 == Pause, i == TABLE.len() - 1); } }
    #[test] fn the_users_file_wins() {
        let c = Controls::read("# BUTTON_X\nACTION Vehicle_Accelerate\n BUTTON\n BUTTON_UP\nEND ACTION Vehicle_HandBrake\n BUTTON\n BUTTON_N\nEND\nACTION Zap_Move_LeftRight\nAXIS BUTTON_J BUTTON_L END\nACTION Activate_Ram BUTTON NULL END\nACTION Vehicle_Horn BUTTON BUTTON_H END ACTION Activate_Boost BUTTON BUTTON_WHAT END ACTION PauseButton BUTTON NULL END ACTION Zap_Down BUTTON BUTTON_F5", "");
        assert!(c.is(Hand, 0x31) && !c.is(Hand, 0x39)); assert!(c.is(Gas, 0x11) && !c.is(Gas, 0x148)); /* the user's own wish stands above the file */ assert!(c.is(AsideLeft, 0x24) && c.is(AsideRight, 0x26)); assert_eq!(c.name(Ram), "no key"); // taken away
        assert!(c.is(Boost, 0x1D) && c.is(Map, 0x0F) && c.is(Pause, 0x01) && c.is(Higher, 0x150)); // unknown, left out, needed, cut off
        let down = Held { keys: HashSet::from([0x26]), ..Held::default() }; assert_eq!(c.axis(AsideLeft, AsideRight, &down), 1.); assert_eq!(c.axis(TurnLeft, TurnRight, &down), 0.);
    }
    #[test] fn every_key_has_one_name() {
        let mut names: Vec<String> = KEYS.iter().map(|k| k.0.to_string()).chain(ROWS.iter().flat_map(|r| r.1.chars().map(String::from))).chain((1..=12).map(|n| format!("F{n}"))).chain((0..10).map(|n| format!("NUMPAD{n}"))).collect(); let n = names.len();
        let mut codes: Vec<u16> = names.iter().map(|k| code(k).unwrap_or_else(|| panic!("{k}"))).collect(); codes.sort(); codes.dedup(); assert_eq!(codes.len(), n); for k in &codes { assert_eq!(code(&spelled(*k).unwrap()), Some(*k)); } names = codes.iter().map(|c| called(*c)).collect(); names.sort(); names.dedup(); assert_eq!(names.len(), n);
        for (n, c) in [("W", 0x11), ("H", 0x23), ("B", 0x30), ("F1", 0x3B), ("F12", 0x58), ("0", 0x0B)] { assert_eq!(code(n), Some(c), "{n}"); assert_eq!(called(c), n); }
    }
    #[test] fn a_key_with_depth() { let c = Controls::default(); let mut d = Held { keys: HashSet::from([0x11, 0x1E]), depth: HashMap::from([(0x11, 0.3), (0x20, 0.5)]), ..Held::default() }; assert_eq!((c.much(Gas, &d), c.axis(Left, Right, &d)), (0.3, -0.5)); d.depth.insert(0x11, 0.); assert_eq!(c.much(Gas, &d), 0.); d.pad[RT] = 0.7; assert_eq!(c.much(Gas, &d), 0.7); }
    #[test] fn a_pad_is_read_by_its_depth() {
        { let c = Controls::read("", "ACTION Camera_LookUp BUTTON -STICK_XI_RIGHT_VERT END ACTION Camera_LookDown BUTTON +STICK_XI_RIGHT_VERT END"); assert!(c.is(LookDown, half(7)) && c.is(LookUp, half(6)) && c.is(LookBack, PAD + 8)); }
        let c = Controls::read("", "ACTION Vehicle_Accelerate BUTTON BUTTON_XI_RIGHT_SHOULDER END ACTION Zap_Down AXIS -STICK_XI_RIGHT_VERT BUTTON_XI_X END ACTION Vehicle_HandBrake BUTTON BUTTON_H END ACTION PauseButton BUTTON NULL END");
        assert!(c.is(Gas, PAD + 10) && c.is(Gas, 0x11) && !c.is(Gas, RTRIGGER)); assert!(c.is(Higher, half(7)) && c.is(Higher, PAD + 2)); assert!(c.is(Hand, PAD + 1) && !c.is(Hand, 0x23) && c.is(Pause, PAD + 6)); // a key is not a button
        let mut down = Held::default(); down.pad[STICKS] = 0.4; assert_eq!(c.axis(Left, Right, &down), -0.4); down.insert(0x20); assert_eq!(c.axis(Left, Right, &down), 0.6); assert_eq!(c.name(Shift), "Left Shift");
        assert_eq!([Kind::Xbox, Kind::Sony3, Kind::Sony4, Kind::Sony5].map(|k| Controls { pad: Some(k), ..Controls::default() }.name(View).chars().next().unwrap() as u32 - crate::media::ICONS), [4, 50, 29, 52]); assert_eq!([Kind::Xbox, Kind::Sony3, Kind::Sony4, Kind::Sony5].map(|k| button(PAD + 4, k)), ["Back", "Select", "Share", "Create"]); assert_eq!(icon(RTRIGGER, Kind::Sony5).chars().next().map(|c| c as u32 - crate::media::ICONS), Some(49));
    }
}
