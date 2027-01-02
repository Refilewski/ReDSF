//! Pads, through SDL3 (zlib licence, third_party/SDL3): Xbox 360, One and Series, DualShock 3, 4 and DualSense, and whatever else SDL knows. Without the library there are simply no pads. On Linux and macOS it may also be the one of the system.
//! SDL is only asked for the state of the pads; window and keyboard stay with win.rs. What the buttons do: controls.rs.
use crate::{controls::{LEVELS, LT, PAD, RT, STICKS}, depth::Depths, system::{sdl, Library}, wheel::Wheels, win::Event};
use std::{ffi::{c_char, c_int, c_void, CStr, CString}, time::{Duration, Instant}};

/// Whose signs are on the buttons
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Xbox, Sony3, Sony4, Sony5 }
/// How deep every button, half of a stick and trigger is pressed, 0-1, by its code without PAD
pub type Levels = [f64; LEVELS];

/// axes: left stick across and down, right stick, left and right trigger, as SDL gives them; buttons: a bit for each, in SDL's order.
/// The dead zones are the game's: sticks nothing up to 0.2 and full from 0.8, the left one up and down 0.4 to 0.8 (0x856020, 0x856090), triggers from 0.2 on (0x8564E0)
pub fn levels(axes: [i16; 6], buttons: u32) -> Levels {
    let v = axes.map(|a| (a as f64 / 32767.).max(-1.)); let part = |x: f64, from: f64, to: f64| ((x - from) / (to - from)).clamp(0., 1.); let mut l = [0.; LEVELS];
    for (i, x) in l.iter_mut().enumerate().take(STICKS) { *x = (buttons >> i & 1) as f64; }
    for (i, x) in v[..4].iter().enumerate() { let from = if i == 1 { 0.4 } else { 0.2 }; l[STICKS + 2 * i] = part(-x, from, 0.8); l[STICKS + 2 * i + 1] = part(*x, from, 0.8); }
    l[LT] = part(v[4], 0.2, 1.); l[RT] = part(v[5], 0.2, 1.); l
}
/// What was pressed and let go since the last time. A stick or trigger counts as pressed above half; the left stick pushed up, which is the boost, above 0.8 and until 0.2, as in the game
pub struct Edges { since: [Option<f64>; LEVELS] }
impl Default for Edges { fn default() -> Edges { Edges { since: [None; LEVELS] } } }
impl Edges {
    /// now: seconds. The cross and the sticks repeat while they are held, for the menu
    pub fn step(&mut self, l: &Levels, now: f64) -> Vec<Event> {
        let mut out = vec![];
        for (i, s) in self.since.iter_mut().enumerate() {
            let k = PAD + i as u16; let (on, off) = if i == STICKS + 2 { (0.8, 0.2) } else { (0.5, 0.35) };
            match s { None if l[i] > on => { *s = Some(now + 0.4); out.push(Event::Down(k)); } Some(_) if l[i] < off => { *s = None; out.push(Event::Up(k)); } Some(t) if now >= *t && (11..LT).contains(&i) => { *t = now + 0.1; out.push(Event::Again(k)); } _ => {} }
        } out
    }
}

type P = *mut c_void;
macro_rules! sdl { ($($n:ident: fn($($t:ty),*) $(-> $r:ty)?;)*) => { #[allow(non_snake_case, dead_code)] pub(crate) struct Sdl { $(pub $n: unsafe extern "C" fn($($t),*) $(-> $r)?),* }
    impl Sdl { unsafe fn load(lib: Library) -> Option<Sdl> { Some(Sdl { $($n: { let f = lib.get(CStr::from_bytes_with_nul_unchecked(concat!("SDL_", stringify!($n), "\0").as_bytes())); if f.is_null() { return None; } std::mem::transmute::<*const c_void, unsafe extern "C" fn($($t),*) $(-> $r)?>(f) }),* }) } } } }
// As in SDL_gamepad.h, SDL_init.h, SDL_hints.h of 3.4.22
sdl! {
    SetHint: fn(*const c_char, *const c_char) -> bool; InitSubSystem: fn(u32) -> bool; GetError: fn() -> *const c_char; free: fn(P);
    SetGamepadEventsEnabled: fn(bool); SetJoystickEventsEnabled: fn(bool); UpdateGamepads: fn(); GetGamepads: fn(*mut c_int) -> *mut u32; OpenGamepad: fn(u32) -> P; CloseGamepad: fn(P); GamepadConnected: fn(P) -> bool;
    GetGamepadName: fn(P) -> *const c_char; GetGamepadType: fn(P) -> c_int; GetGamepadAxis: fn(P, c_int) -> i16; GetGamepadButton: fn(P, c_int) -> bool;
    RumbleGamepad: fn(P, u16, u16, u32) -> bool; RumbleGamepadTriggers: fn(P, u16, u16, u32) -> bool; SetGamepadLED: fn(P, u8, u8, u8) -> bool; SendGamepadEffect: fn(P, *const c_void, c_int) -> bool;
    // for depth.rs, SDL_hidapi.h
    hid_init: fn() -> c_int; hid_device_change_count: fn() -> u32; hid_enumerate: fn(u16, u16) -> P; hid_free_enumeration: fn(P); hid_open_path: fn(*const c_char) -> P; hid_close: fn(P) -> c_int; hid_set_nonblocking: fn(P, c_int) -> c_int; hid_read: fn(P, *mut u8, usize) -> c_int; hid_write: fn(P, *const u8, usize) -> c_int;
    // for wheel.rs, SDL_joystick.h and SDL_haptic.h; the ones with Virtual for its test
    GetJoysticks: fn(*mut c_int) -> *mut u32; IsGamepad: fn(u32) -> bool; GetJoystickTypeForID: fn(u32) -> c_int; OpenJoystick: fn(u32) -> P; CloseJoystick: fn(P); JoystickConnected: fn(P) -> bool; GetJoystickName: fn(P) -> *const c_char; GetJoystickVendor: fn(P) -> u16; GetJoystickProduct: fn(P) -> u16; UpdateJoysticks: fn();
    GetNumJoystickAxes: fn(P) -> c_int; GetNumJoystickButtons: fn(P) -> c_int; GetNumJoystickHats: fn(P) -> c_int; GetJoystickAxis: fn(P, c_int) -> i16; GetJoystickButton: fn(P, c_int) -> bool; GetJoystickHat: fn(P, c_int) -> u8;
    OpenHapticFromJoystick: fn(P) -> P; CloseHaptic: fn(P); GetHapticFeatures: fn(P) -> u32; SetHapticAutocenter: fn(P, c_int) -> bool; CreateHapticEffect: fn(P, *const c_void) -> c_int; UpdateHapticEffect: fn(P, c_int, *const c_void) -> bool; RunHapticEffect: fn(P, c_int, u32) -> bool;
    AttachVirtualJoystick: fn(*const c_void) -> u32; DetachVirtualJoystick: fn(u32) -> bool; SetJoystickVirtualAxis: fn(P, c_int, i16) -> bool; SetJoystickVirtualButton: fn(P, c_int, bool) -> bool; SetJoystickVirtualHat: fn(P, c_int, u8) -> bool;
}

/// A picture as a packed PNG, which SDL writes (SDL_surface.h); without SDL our own, not packed
pub fn keep(to: &std::path::Path, img: &crate::png::Image) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", to.display()); let part = to.with_extension("part"); let name = CString::new(part.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
    let done = img.px.len() == img.w * img.h * 4 && sdl().is_some_and(|lib| unsafe {
        let of = |n: &CStr| lib.get(n); let (make, save, drop) = (of(c"SDL_CreateSurfaceFrom"), of(c"SDL_SavePNG"), of(c"SDL_DestroySurface")); if make.is_null() || save.is_null() || drop.is_null() { return false; }
        let make = std::mem::transmute::<*const c_void, unsafe extern "C" fn(c_int, c_int, u32, *const u8, c_int) -> P>(make); let save = std::mem::transmute::<*const c_void, unsafe extern "C" fn(P, *const c_char) -> bool>(save); let drop = std::mem::transmute::<*const c_void, unsafe extern "C" fn(P)>(drop);
        let s = make(img.w as c_int, img.h as c_int, 0x1676_2004, img.px.as_ptr(), img.w as c_int * 4); /* SDL_PIXELFORMAT_ABGR8888: red first in memory */ if s.is_null() { return false; } let ok = save(s, name.as_ptr()); drop(s); ok });
    if !done { std::fs::write(&part, crate::png::write(img)).map_err(fail)?; } std::fs::rename(&part, to).map_err(fail)
}

/// SDL with its pads, joysticks and forces
pub(crate) fn start() -> Option<Sdl> {
    sdl().and_then(|l| { let s = unsafe { Sdl::load(l) }; if s.is_none() { crate::log!("this SDL3 is too old: no pads"); } s }).filter(|s| unsafe {
        // no window of SDL's own, so it must not wait for one to be in front; the driver of Sony for the DualShock 3, if the user has it
        for (n, v) in [("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1"), ("SDL_JOYSTICK_HIDAPI_PS3_SIXAXIS_DRIVER", "1")] { let (n, v) = (CString::new(n).unwrap(), CString::new(v).unwrap()); (s.SetHint)(n.as_ptr(), v.as_ptr()); }
        let _one = crate::system::SDL_STARTS.lock().unwrap_or_else(|e| e.into_inner()); let ok = (s.InitSubSystem)(0x2000); if ok { (s.SetGamepadEventsEnabled)(false); (s.SetJoystickEventsEnabled)(false); (s.hid_init)(); if !(s.InitSubSystem)(0x1000) { crate::log!("SDL: no forces for wheels"); } } else { crate::log!("SDL: {}: no pads", CStr::from_ptr((s.GetError)()).to_string_lossy()); } ok
    })
}

struct One { id: u32, sample: Levels, pad: P, kind: Kind, name: String }
/// What the player feels, all 0-1: the slow and the fast motor, the motors in the triggers (Xbox One and Series); how hard the brake pushes back and how much the throttle trembles, how often in a second (DualSense)
#[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Feel { pub low: f64, pub high: f64, pub triggers: [f64; 2], pub brake: f64, pub gas: f64, pub beat: f64 }
pub struct Pads { pub wheels: Wheels, pub depths: Depths, sdl: Option<Sdl>, open: Vec<One>, edges: Edges, began: Instant, looked: Option<Instant>, felt: (Feel, Instant), pub levels: Levels, /* fingers on the screen count like a pad (touch.rs) */ pub touch: Levels }
/// How strongly the two motors run, as the game gives it to XInput (0xCD0B10): the slow one with a jump at 0.4, both still up to 0.05
fn motors(low: f64, high: f64) -> [u16; 2] {
    let (low, high) = (low.clamp(0., 1.), high.clamp(0., 1.));
    [if low > 0.4 { low * 75365.25 - 9830.25 } else if low > 0.05 { low * 11468.626 + 5242.8 } else { 0. } as u16, if high > 0.05 { high * 57343. + 8192. } else { 0. } as u16]
}
impl Pads {
    /// SDL is started here; it takes a moment
    pub fn new() -> Pads {
        Pads { wheels: Wheels::default(), depths: Depths::default(), sdl: start(), open: vec![], edges: Edges::default(), began: Instant::now(), looked: None, felt: (Feel::default(), Instant::now()), levels: [0.; LEVELS], touch: [0.; LEVELS] }
    }
    /// Once a picture. front: is the window in front; otherwise everything counts as let go
    pub fn step(&mut self, front: bool) -> Vec<Event> {
        let Some(s) = &self.sdl else { self.levels = self.touch; return self.edges.step(&self.levels, self.began.elapsed().as_secs_f64()) };
        unsafe {
            (s.UpdateGamepads)(); self.open.retain(|o| { let there = (s.GamepadConnected)(o.pad); if !there { crate::log::note(&format!("pad gone: {}", o.name)); (s.CloseGamepad)(o.pad); } there });
            if self.looked.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
                self.looked = Some(Instant::now()); let mut n = 0; let list = (s.GetGamepads)(&mut n); let ids: Vec<u32> = if list.is_null() { vec![] } else { std::slice::from_raw_parts(list, n.max(0) as usize).to_vec() }; if !list.is_null() { (s.free)(list.cast()); }
                for id in ids { if self.open.iter().any(|o| o.id == id) { continue; } let pad = (s.OpenGamepad)(id); if pad.is_null() { continue; }
                    let kind = match (s.GetGamepadType)(pad) { 4 => Kind::Sony3, 5 => Kind::Sony4, 6 => Kind::Sony5, _ => Kind::Xbox }; let name = (s.GetGamepadName)(pad); let name = if name.is_null() { "Pad".into() } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
                    (s.SetGamepadLED)(pad, 250, 150, 10); crate::log::note(&format!("pad: {name}, {kind:?}")); self.open.push(One { id, sample: [0.; LEVELS], pad, kind, name }); }
            }
            self.depths.step(s); self.wheels.step(s); self.levels = if front { self.wheels.set.levels(&self.wheels.all, &self.wheels.codes) } else { [0.; LEVELS] };
            for o in &mut self.open { o.sample = [0.; LEVELS]; if front { let axes = std::array::from_fn(|i| (s.GetGamepadAxis)(o.pad, i as c_int)); let buttons = (0..STICKS).filter(|i| (s.GetGamepadButton)(o.pad, *i as c_int)).fold(0, |b, i| b | 1 << i); o.sample = levels(axes, buttons); for (a, b) in self.levels.iter_mut().zip(o.sample) { *a = a.max(b); } } }
        }
        for (a, b) in self.levels.iter_mut().zip(self.touch) { *a = a.max(b); } self.edges.step(&self.levels, self.began.elapsed().as_secs_f64())
    }
    /// Separate SDL instance IDs, before mixing in wheels, touch and the other pads.
    pub fn samples(&self) -> impl ExactSizeIterator<Item = (u32, Levels)> + Clone + '_ {
        self.open.iter().map(|o| (o.id, o.sample))
    }
    /// Name and signs of the first pad
    pub fn first(&self) -> Option<(&str, Kind)> { self.open.first().map(|o| (o.name.as_str(), o.kind)) }
    /// Did SDL start
    pub fn ready(&self) -> bool { self.sdl.is_some() }
    /// force of the steering wheel, 1: everything to the left
    pub fn push(&mut self, force: f64) { if let Some(s) = &self.sdl { self.wheels.feel(s, force); } }
    pub fn feel(&mut self, f: Feel) {
        let Some(s) = &self.sdl else { return }; let zero = Feel::default(); if self.open.is_empty() || f == zero && self.felt.0 == zero || f != zero && self.felt.1.elapsed() < Duration::from_millis(40) { return; }
        let u = |x: f64| (x.clamp(0., 1.) * 65535.) as u16; let was = std::mem::replace(&mut self.felt, (f, Instant::now())).0;
        unsafe { for o in &self.open {
            let [low, high] = motors(f.low, f.high); (s.RumbleGamepad)(o.pad, low, high, 150); if o.kind == Kind::Xbox { (s.RumbleGamepadTriggers)(o.pad, u(f.triggers[0]), u(f.triggers[1]), 150); }
            if o.kind == Kind::Sony5 { let e = effect(&f); if e != effect(&was) { (s.SendGamepadEffect)(o.pad, e.as_ptr().cast(), e.len() as c_int); } }
        } }
    }
}
impl Drop for Pads { fn drop(&mut self) { self.felt.1 -= Duration::from_secs(1); self.feel(Feel::default()); if let Some(s) = &self.sdl { self.wheels.close(s); self.depths.close(s); for o in &self.open { unsafe { (s.CloseGamepad)(o.pad); } } } } }

/// The triggers of a DualSense: the 47 bytes that SDL passes on, in the order of its own example (testcontroller.c): which parts are meant, the right trigger from byte 10, the left one from 21.
/// 1: a steady force from a place on; 6: trembling, how often, how strong, from where; 5: nothing
fn effect(f: &Feel) -> [u8; 47] {
    let mut e = [0u8; 47]; e[0] = 0x04 | 0x08; let b = |x: f64| (x.clamp(0., 1.) * 255.) as u8; let steps = |x: f64| (x * 16.).round() / 16.; // in steps, so that not every picture sends something new
    if f.gas > 0. { e[10..14].copy_from_slice(&[6, f.beat.clamp(1., 60.).round() as u8, b(steps(f.gas)) / 4, 40]); } else { e[10] = 5; }
    if f.brake > 0. { e[21..24].copy_from_slice(&[1, 20, b(steps(f.brake))]); } else { e[21] = 5; } e
}

/// SDL may be started by one thread only: tests that use it wait for each other
#[cfg(test)] pub static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn dead_zones_of_the_game() {
        let at = |x: f64| (x * 32767.) as i16; let l = levels([at(0.5), at(-0.6), at(0.1), at(0.9), at(0.2), at(1.)], 1 << 1); let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-3, "{a} {b}");
        near(l[1], 1.); near(l[0], 0.); near(l[STICKS + 1], 0.5); near(l[STICKS], 0.); near(l[STICKS + 2], 0.5); near(l[STICKS + 3], 0.); near(l[STICKS + 5], 0.); near(l[STICKS + 7], 1.); near(l[LT], 0.); near(l[RT], 1.); near(levels([i16::MIN; 6], 0)[STICKS], 1.);
    }
    #[test] fn the_boost_starts_and_ends_like_the_game() {
        let mut e = Edges::default(); let mut go = |up: f64, t: f64| { let mut l = [0.; LEVELS]; l[STICKS + 2] = up; e.step(&l, t).iter().map(|e| match e { Event::Down(_) => 'd', Event::Up(_) => 'u', _ => 'a' }).collect::<String>() };
        assert_eq!([go(0.7, 0.), go(0.9, 0.1), go(0.3, 0.2), go(0.3, 0.6), go(0.3, 0.61), go(0.1, 0.7), go(0.1, 9.)], ["", "d", "", "a", "", "u", ""]);
    }
    /// Against the sums of Driver.exe, worked out by hand from its numbers
    #[test] fn motors_as_in_the_game() {
        for (x, low, high) in [(0., 0, 0), (0.05, 0, 0), (0.1, 6389, 13926), (0.4, 9830, 31129), (0.41, 21069, 31702), (0.7, 42925, 48332), (1., 65535, 65535), (3., 65535, 65535)] { assert_eq!(motors(x, x), [low, high], "{x}"); }
    }
    #[test] fn triggers_that_push_back() { let e = effect(&Feel { brake: 1., ..Feel::default() }); assert_eq!((e[0], e[10], &e[21..24]), (12, 5, &[1, 20, 255][..])); assert_eq!(effect(&Feel::default())[21], 5); }
}
