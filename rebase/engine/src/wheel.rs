//! Steering wheels, pedals and shifters, each perhaps a device of its own, through the joysticks of SDL3. Which axis is the brake nobody can know beforehand, so the player shows it once (`Learn`, menu "Steering wheel"); that is kept in wheel.txt beside the program.
//! No wheel was here while this was written (2026-12-28): everything is tested with made-up values and a joystick that SDL pretends. The structures for the force are from memory of SDL_haptic.h (3.x).
use crate::{controls::{LEVELS, PAD}, pad::{Levels, Sdl}};
use std::{ffi::{c_int, c_void, CStr}, path::PathBuf, time::{Duration, Instant}};
type P = *mut c_void;

/// What can be shown, in the order it is asked for: name in the file, what the player is told, is it an axis
pub const STEPS: [(&str, &str, bool); 19] = [("steer", "Turn the wheel left, as far as it shall take for full lock, and back", true), ("gas", "Press the throttle and let go", true), ("brake", "Press the brake and let go", true), ("clutch", "Press the clutch and let go", true),
    ("up", "Press what shall change the gear up", false), ("down", "Press what shall change the gear down", false), ("1", "Shifter: into first gear and out", false), ("2", "Shifter: second gear and out", false), ("3", "Shifter: third gear and out", false), ("4", "Shifter: fourth gear and out", false), ("5", "Shifter: fifth gear and out", false), ("6", "Shifter: sixth gear and out", false), ("r", "Shifter: reverse and out", false),
    ("hand", "Press the button for the handbrake", false), ("boost", "Press the button for the boost", false), ("ram", "Press the button for the ram", false), ("shift", "Press the button for Shift", false), ("view", "Press the button for the next camera", false), ("menu", "Press the button for the menu", false)];
const GAS: usize = 1; const BRAKE: usize = 2; const CLUTCH: usize = 3; const UP: usize = 4; const FIRST: usize = 6; const REVERSE: usize = 12; const HAND: usize = 13;
/// The buttons that do what a button of a pad does: up, down, then from HAND on
pub const CODES: usize = 8;

/// One device now: maker and product, axes -1 to 1, buttons with the four sides of each hat after them
#[derive(Clone, Default, Debug, PartialEq)] pub struct Dev { pub id: u32, pub axes: Vec<f64>, pub buttons: Vec<bool>, /* how many are real buttons */ pub real: usize }
/// Where a value comes from. from, to: the axis let go and pressed
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Source { pub dev: u32, pub axis: bool, pub i: usize, pub from: f64, pub to: f64 }
impl Source {
    fn raw(&self, all: &[Dev]) -> Option<f64> { let d = all.iter().find(|d| d.id == self.dev)?; if self.axis { d.axes.get(self.i).copied() } else { d.buttons.get(self.i).map(|b| *b as u8 as f64) } }
    /// 0-1, for the wheel also below 0
    fn much(&self, all: &[Dev]) -> Option<f64> { Some(((self.raw(all)? - self.from) / (self.to - self.from)).clamp(-1., 1.)) }
}
/// What the wheel says. steer: 1 is full left, as in `Input`; gear: from a shifter with gates, 0 when none is in
#[derive(Clone, Copy, Default, Debug, PartialEq)] pub struct Now { pub steer: f64, pub gas: f64, pub brake: f64, pub clutch: f64, pub gear: Option<i32> }

#[derive(Clone, Default, Debug, PartialEq)] pub struct Set { pub from: [Option<Source>; STEPS.len()], /* which way a positive force turns the wheel: 1 left, -1 right, 0 not known, then there is no force */ pub push: f64 }
impl Set {
    pub fn text(&self) -> String { let mut t = String::new(); for (s, q) in STEPS.iter().zip(&self.from) { if let Some(q) = q { t += &format!("{} {:08x} {} {} {} {}\n", s.0, q.dev, if q.axis { "axis" } else { "button" }, q.i, q.from, q.to); } } t + &format!("push {}\n", self.push) }
    /// Lines that make no sense are left out
    pub fn read(t: &str) -> Set {
        let mut s = Set::default(); for l in t.lines() { let w: Vec<&str> = l.split_whitespace().collect(); if let ["push", v] = w[..] { s.push = v.parse::<f64>().map_or(0., |v| if v == 1. || v == -1. { v } else { 0. }); continue; } let [name, dev, kind, i, from, to] = w[..] else { continue }; let Some(k) = STEPS.iter().position(|s| s.0 == name) else { continue };
            if let (Ok(dev), Ok(i), Ok(from), Ok(to)) = (u32::from_str_radix(dev, 16), i.parse(), from.parse::<f64>(), to.parse::<f64>()) { if (to - from).abs() > 0.05 && (kind == "axis") == STEPS[k].2 { s.from[k] = Some(Source { dev, axis: STEPS[k].2, i, from, to }); } } } s
    }
    fn value(&self, k: usize, all: &[Dev]) -> f64 { self.from[k].and_then(|s| s.much(all)).unwrap_or(0.) }
    /// None: no wheel is there, or none was set up
    pub fn now(&self, all: &[Dev]) -> Option<Now> {
        let steer = self.from[0]?.much(all)?; let pedal = |k| ((self.value(k, all) - 0.03) / 0.94).clamp(0., 1.); let gates = self.from[FIRST..=REVERSE].iter().flatten().any(|s| s.raw(all).is_some());
        let gear = gates.then(|| (FIRST..=REVERSE).find(|k| self.value(*k, all) > 0.5).map_or(0, |k| if k == REVERSE { -1 } else { (k - FIRST) as i32 + 1 })); Some(Now { steer, gas: pedal(GAS), brake: pedal(BRAKE), clutch: pedal(CLUTCH), gear })
    }
    /// The buttons as those of a pad. codes: what up, down, handbrake, boost, ram, Shift, camera and menu are there; a hat is the cross
    pub fn levels(&self, all: &[Dev], codes: &[u16; CODES]) -> Levels {
        let mut l = [0.; LEVELS]; let mut on = |c: u16| if let Some(x) = c.checked_sub(PAD).and_then(|c| l.get_mut(c as usize)) { *x = 1.; }; for (n, c) in codes.iter().enumerate() { let k = if n < 2 { UP + n } else { HAND + n - 2 }; if self.value(k, all) > 0.5 { on(*c); } }
        for d in all.iter().filter(|d| self.from.iter().flatten().any(|s| s.dev == d.id)) { for (i, _) in d.buttons.iter().enumerate().skip(d.real).filter(|b| *b.1) { on(PAD + 11 + ((i - d.real) % 4) as u16); } } l
    }
}

/// The player shows one thing after another
pub struct Learn { pub step: usize, rest: Vec<Dev>, got: Option<(Source, f64)>, pub set: Set }
impl Learn {
    pub fn new(all: &[Dev]) -> Learn { Learn { step: 0, rest: all.to_vec(), got: None, set: Set::default() } }
    /// Not there: the next one; without a first gear there is no shifter with gates. true: that was the last
    pub fn skip(&mut self, all: &[Dev]) -> bool { self.step = if self.step == FIRST { HAND } else { self.step + 1 }; self.rest = all.to_vec(); self.got = None; self.step >= STEPS.len() }
    /// Once a picture. true: everything was shown
    pub fn see(&mut self, all: &[Dev]) -> bool {
        if self.step >= STEPS.len() { return true; } let axis = STEPS[self.step].2;
        let Some((s, rest)) = &mut self.got else { // what has moved the furthest since this step began
            let mut best = 0.4; for d in all { let Some(r) = self.rest.iter().find(|r| r.id == d.id) else { self.rest = all.to_vec(); return false }; if axis { for (i, (a, b)) in d.axes.iter().zip(&r.axes).enumerate() { if self.step > 0 && self.set.from[0].is_some_and(|w| (w.dev, w.i) == (d.id, i)) { continue; } /* the wheel itself is no pedal */ let far = (a - b).abs(); if far > best { best = far; self.got = Some((Source { dev: d.id, axis, i, from: *b, to: *a }, *b)); } } }
                else if let Some(i) = d.buttons.iter().take(d.real).zip(&r.buttons).position(|(a, b)| *a && !*b) { self.got = Some((Source { dev: d.id, axis, i, from: 0., to: 1. }, 0.)); } } return false;
        };
        let Some(v) = s.raw(all) else { self.got = None; return false }; if (v - *rest).abs() > (s.to - *rest).abs() && (v - *rest) * (s.to - *rest) > 0. { s.to = v; } if (v - s.to).abs() < 0.6 * (s.to - *rest).abs() { return false; } // not let go yet
        let (mut s, rest) = (*s, *rest); if axis { let way = (s.to - rest).signum(); if self.step == 0 { s.from = 0.; /* an axis can stand anywhere until it is first moved */ } else { (s.from, s.to) = (-way, way); if self.step == BRAKE { if let Some(g) = self.set.from[GAS].as_mut().filter(|g| (g.dev, g.i) == (s.dev, s.i)) { g.from = 0.; s.from = 0.; } } } /* both pedals on one axis: the middle is nothing */ }
        self.set.from[self.step] = Some(s); self.step += 1; self.rest = all.to_vec(); self.got = None; self.step >= STEPS.len()
    }
}

/// SDL_HapticConstant inside the union SDL_HapticEffect, which is at most 72 bytes long
#[repr(C)] #[derive(Clone, Copy)] struct Constant { kind: u16, way: u8, dir: [i32; 3], length: u32, delay: u16, button: u16, interval: u16, level: i16, attack: [u16; 4], rest: [u64; 8] }
fn constant(level: f64) -> Constant { Constant { kind: 1, way: 1, dir: [1, 0, 0], length: u32::MAX, delay: 0, button: 0, interval: 0, level: (level.clamp(-1., 1.) * 32767.) as i16, attack: [0; 4], rest: [0; 8] } }

struct One { id: u32, key: u32, stick: P, name: String }
/// A push to find out which way the force goes: when it began, where the wheel stood
struct Trial { began: Instant, at: f64 }
pub struct Wheels { open: Vec<One>, pub all: Vec<Dev>, pub set: Set, pub learn: Option<Learn>, trial: Option<Trial>, looked: Option<Instant>, force: Option<(P, c_int, u32)>, tried: Option<u32>, last: (f64, Instant), pub codes: [u16; CODES] }
fn file() -> Option<PathBuf> { std::env::current_exe().ok().map(|e| e.with_file_name("wheel.txt")) }
impl Default for Wheels { fn default() -> Wheels { Wheels { open: vec![], all: vec![], set: file().and_then(|f| std::fs::read_to_string(f).ok()).map_or(Set::default(), |t| Set::read(&t)), learn: None, trial: None, looked: None, force: None, tried: None, last: (0., Instant::now()), codes: [0; CODES] } } }
impl Wheels {
    /// Reads every joystick that is not a pad
    pub(crate) fn step(&mut self, s: &Sdl) { unsafe {
        let gone: Vec<One>; (gone, self.open) = std::mem::take(&mut self.open).into_iter().partition(|o| !(s.JoystickConnected)(o.stick)); for o in gone { crate::log::note(&format!("wheel gone: {}", o.name)); if self.force.is_some_and(|f| f.2 == o.key) { self.release(s); } if self.tried == Some(o.key) { self.tried = None; } (s.CloseJoystick)(o.stick); }
        if self.looked.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) { self.looked = Some(Instant::now()); let mut n = 0; let list = (s.GetJoysticks)(&mut n); let ids = if list.is_null() { vec![] } else { let v = std::slice::from_raw_parts(list, n.max(0) as usize).to_vec(); (s.free)(list.cast()); v };
            for id in ids { if self.open.iter().any(|o| o.id == id) || (s.IsGamepad)(id) && (s.GetJoystickTypeForID)(id) != 2 { continue; } let stick = (s.OpenJoystick)(id); if stick.is_null() { continue; } let name = (s.GetJoystickName)(stick); let name = if name.is_null() { "Wheel".into() } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
                let key = (s.GetJoystickVendor)(stick) as u32 * 65536 + (s.GetJoystickProduct)(stick) as u32; crate::log::note(&format!("wheel, pedals or shifter: {name}, {key:08x}")); self.open.push(One { id, key, stick, name }); } }
        self.all = self.open.iter().map(|o| { let n = |f: unsafe extern "C" fn(P) -> c_int| f(o.stick).max(0); let mut buttons: Vec<bool> = (0..n(s.GetNumJoystickButtons)).map(|i| (s.GetJoystickButton)(o.stick, i)).collect(); let real = buttons.len(); for h in 0..n(s.GetNumJoystickHats) { let h = (s.GetJoystickHat)(o.stick, h); buttons.extend([h & 1, h & 4, h & 8, h & 2].map(|b| b != 0)); } // up, down, left, right, as the cross
            Dev { id: o.key, axes: (0..n(s.GetNumJoystickAxes)).map(|i| ((s.GetJoystickAxis)(o.stick, i) as f64 / 32767.).max(-1.)).collect(), buttons, real } }).collect();
        if self.learn.as_mut().is_some_and(|l| l.see(&self.all)) { self.learnt(); } self.attempt(s);
    } }
    /// The first name, for the menu
    pub fn name(&self) -> Option<&str> { let first = self.set.from[0].map(|s| s.dev); self.open.iter().find(|o| Some(o.key) == first).or(self.open.first()).map(|o| o.name.as_str()) }
    /// Begins, or leaves out what is asked for now
    pub fn teach(&mut self) { match &mut self.learn { None if !self.all.is_empty() => self.learn = Some(Learn::new(&self.all)), None => {} Some(l) => if l.skip(&self.all) { self.learnt(); } } }
    pub fn stop(&mut self) { self.learn = None; }
    fn learnt(&mut self) { let Some(l) = self.learn.take() else { return }; if l.set.from[0].is_none() { return; } self.set = l.set; self.tried = None; self.keep(); let at = self.set.from[0].and_then(|s| s.raw(&self.all)).unwrap_or(0.); self.trial = Some(Trial { began: Instant::now(), at }); }
    fn keep(&self) { if let Some(f) = file() { let _ = std::fs::write(f, self.set.text()); } }
    pub fn telling(&self) -> Option<String> { if let Some(l) = &self.learn { return STEPS.get(l.step).map(|s| s.1.into()); } self.trial.as_ref().map(|_| "Let go of the wheel: it moves a little by itself".into()) }
    /// A weak push for less than half a second, from 1.5 s after the end on. When the wheel does not move, there will be no force
    fn attempt(&mut self, s: &Sdl) {
        let Some(t) = &mut self.trial else { return }; let Some(now) = self.set.from[0].and_then(|w| Some((w.raw(&self.all)?, w.to.signum()))) else { self.trial = None; return }; let since = t.began.elapsed().as_secs_f64(); if since < 1.5 { t.at = now.0; return; }
        let moved = now.0 - t.at; let done = moved.abs() > 0.03; if done || since > 1.95 { self.set.push = if done { (moved * now.1).signum() } else { 0. }; self.trial = None; self.write(s, 0.); self.keep(); crate::log::note(&format!("force of the wheel: {}", self.set.push)); } else { self.write(s, 0.25); }
    }
    /// force: 1 pushes with everything to the left
    pub(crate) fn feel(&mut self, s: &Sdl, force: f64) { if self.trial.is_some() || self.learn.is_some() { return; } if self.set.push == 0. { return; } let f = force * self.set.push; if (f - self.last.0).abs() < 0.004 || self.last.1.elapsed() < Duration::from_millis(8) && f != 0. { return; } self.write(s, f); }
    fn write(&mut self, s: &Sdl, level: f64) { unsafe {
        let Some(dev) = self.set.from[0].map(|w| w.dev) else { return }; let e = constant(level); let at = (&raw const e).cast::<c_void>(); self.last = (level, Instant::now());
        if self.force.is_none() && self.tried != Some(dev) && level != 0. { let Some(o) = self.open.iter().find(|o| o.key == dev) else { return }; self.tried = Some(dev); let h = (s.OpenHapticFromJoystick)(o.stick); if h.is_null() { return; } if (s.GetHapticFeatures)(h) & 1 == 0 { (s.CloseHaptic)(h); return; } (s.SetHapticAutocenter)(h, 0); let id = (s.CreateHapticEffect)(h, at); if id < 0 || !(s.RunHapticEffect)(h, id, 1) { crate::log!("the force of the wheel cannot be used"); (s.CloseHaptic)(h); return; } self.force = Some((h, id, dev)); }
        if let Some((h, id, _)) = self.force { (s.UpdateHapticEffect)(h, id, at); }
    } }
    fn release(&mut self, s: &Sdl) { if let Some((h, ..)) = self.force.take() { unsafe { (s.CloseHaptic)(h); } } }
    pub(crate) fn close(&mut self, s: &Sdl) { self.release(s); for o in self.open.drain(..) { unsafe { (s.CloseJoystick)(o.stick); } } }
}

#[cfg(test)] mod tests {
    use super::*;
    const W: u32 = 0x046dc24f; const G: u32 = 0x046d0001;
    fn devs(axes: [f64; 3], buttons: &[usize], gate: Option<usize>) -> Vec<Dev> { let on = |n: usize, l: &[usize]| (0..n).map(|i| l.contains(&i)).collect::<Vec<_>>(); vec![Dev { id: W, axes: axes.to_vec(), buttons: on(12, buttons), real: 8 }, Dev { id: G, axes: vec![], buttons: on(7, gate.as_slice()), real: 7 }] }
    /// Shows everything: pedals upside down, as most wheels have them, and never moved before
    fn shown() -> Set {
        let still = devs([0.; 3], &[], None); let mut l = Learn::new(&still); let mut go = |a: Vec<Dev>, b: Vec<Dev>| { let n = l.step; l.see(&a); l.see(&a); assert_eq!(l.step, n, "waits until it is let go"); l.see(&b); assert_eq!(l.step, n + 1); };
        go(devs([-0.5, 0., 0.], &[], None), devs([0.02, 0., 0.], &[], None)); go(devs([0., -1., 0.], &[], None), devs([0., 1., 0.], &[], None)); go(devs([0., 1., -1.], &[], None), devs([0., 1., 1.], &[], None)); let rest = devs([0., 1., 1.], &[], None);
        assert!(!l.skip(&rest)); assert_eq!(l.step, UP); for b in 0..2 { let n = l.step; l.see(&devs([0., 1., 1.], &[b], None)); l.see(&rest); assert_eq!(l.step, n + 1); } for g in 0..7 { l.see(&devs([0., 1., 1.], &[], Some(g))); l.see(&rest); } assert_eq!(l.step, HAND);
        for b in 2..8 { let done = l.see(&devs([0., 1., 1.], &[b], None)) | l.see(&rest); assert_eq!(done, b == 7); } l.set
    }
    #[test] fn a_wheel_is_learnt() {
        let s = shown(); let n = s.now(&devs([-0.25, 0., -1.], &[], Some(2))).unwrap(); assert!((n.steer - 0.5).abs() < 0.01 && (n.gas - 0.5).abs() < 0.01 && n.brake == 1. && n.clutch == 0. && n.gear == Some(3), "{n:?}");
        assert_eq!(s.now(&devs([1., 1., 1.], &[], Some(6))).unwrap(), Now { steer: -1., gear: Some(-1), ..Now::default() }); assert_eq!(s.now(&devs([0., 1., 1.], &[], None)).unwrap().gear, Some(0)); assert_eq!(s.now(&[]), None);
        let l = s.levels(&devs([0., 1., 1.], &[0, 2, 9], None), &[PAD + 10, PAD + 2, PAD + 1, PAD + 17, PAD + 9, PAD, PAD + 4, PAD + 6]); let on: Vec<usize> = (0..LEVELS).filter(|i| l[*i] > 0.).collect(); assert_eq!(on, [1, 10, 12]); // handbrake, gear up, hat down
    }
    #[test] fn it_is_kept_as_text() { let mut s = shown(); s.push = -1.; assert_eq!(Set::read(&s.text()), s); assert_eq!(Set::read("gas zz axis 1 0 1\ngas 1 button 1 0 1\nbrake 1 axis 1 1 1\npush 7\nnothing"), Set::default()); }
    #[test] fn both_pedals_on_one_axis() {
        let d = |a: f64, b: f64| vec![Dev { id: W, axes: vec![a, b], buttons: vec![], real: 0 }]; let mut l = Learn::new(&d(0., 0.)); for (a, b) in [(1., 0.), (0., 1.), (0., -1.)] { l.see(&d(a, b)); l.see(&d(0., 0.)); } assert_eq!(l.step, 3);
        let n = l.set.now(&d(0., 0.)).unwrap(); assert!(n.gas == 0. && n.brake == 0.); let n = l.set.now(&d(-1., -1.)).unwrap(); assert!(n.gas == 0. && n.brake == 1. && n.steer == -1. && n.gear.is_none());
    }
    #[test] fn the_effect_has_the_size_of_sdl() { assert_eq!(std::mem::offset_of!(Constant, dir), 4); assert_eq!(std::mem::offset_of!(Constant, length), 16); assert_eq!(std::mem::offset_of!(Constant, level), 26); assert!(size_of::<Constant>() >= 72); }
    /// The whole way through the real SDL, with a joystick that it pretends itself
    #[test] fn sdl_reads_a_pretended_wheel() {
        #[repr(C)] struct Desc { version: u32, kind: u16, pad: u16, vendor: u16, product: u16, axes: u16, buttons: u16, balls: u16, hats: u16, touch: u16, sensors: u16, pad2: [u16; 2], masks: [u32; 2], name: *const std::ffi::c_char, rest: [usize; 11] }
        let _one = crate::pad::ALONE.lock().unwrap_or_else(|e| e.into_inner()); let Some(s) = crate::pad::start() else { println!("no SDL3.dll"); return }; let d = Desc { version: size_of::<Desc>() as u32, kind: 2, pad: 0, vendor: 0x046d, product: 0xc24f, axes: 3, buttons: 8, balls: 0, hats: 1, touch: 0, sensors: 0, pad2: [0; 2], masks: [0; 2], name: c"Pretended wheel".as_ptr(), rest: [0; 11] };
        unsafe { let id = (s.AttachVirtualJoystick)((&raw const d).cast()); assert!(id != 0, "{:?}", CStr::from_ptr((s.GetError)())); let mut w = Wheels { set: Set::default(), ..Wheels::default() }; w.step(&s); let o = w.open.iter().find(|o| o.id == id).expect("opened"); let stick = o.stick; assert_eq!((o.key, o.name.as_str()), (W, "Pretended wheel"));
            assert!((s.SetJoystickVirtualAxis)(stick, 1, -32768) && (s.SetJoystickVirtualButton)(stick, 5, true) && (s.SetJoystickVirtualHat)(stick, 0, 4)); (s.UpdateJoysticks)(); w.step(&s); let d = w.all.iter().find(|d| d.id == W).unwrap(); assert_eq!((d.axes.len(), d.axes[1], d.real, d.buttons.len()), (3, -1., 8, 12)); assert!(d.buttons[5] && d.buttons[9] && !d.buttons[8]); w.close(&s); (s.DetachVirtualJoystick)(id); }
    }
}
