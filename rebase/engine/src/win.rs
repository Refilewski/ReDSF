//! The window, keys and mouse, through winit (Apache-2.0), the same on every system; starts Vulkan. Nothing here knows about the game.
//! winit wants to call the program; here it is the other way round (`pump_app_events`): `Window::events` asks for what has happened since the last picture.
//! On a phone the window goes away when the player looks at another app, and the surface for Vulkan with it: `events` waits there until it is back. Fingers become a pad in touch.rs.
//! The screen in another resolution: on Windows by system/windows.rs, elsewhere by winit. Wayland does not let a program do that, so only the desktop's own is offered there.
use crate::{controls::{Action, MOUSE}, gpu, system, touch::{Mode, Touch}};
use std::{cell::RefCell, time::Duration};
#[cfg(not(windows))] use winit::monitor::{MonitorHandle, VideoModeHandle};
use winit::{application::ApplicationHandler, dpi::{PhysicalPosition, PhysicalSize}, event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent}, event_loop::{ActiveEventLoop, EventLoop, EventLoopBuilder}, keyboard::{KeyCode, NativeKeyCode, PhysicalKey}, platform::pump_events::EventLoopExtPumpEvents,
    raw_window_handle::{HasDisplayHandle, HasWindowHandle}, window::{CursorGrabMode, Fullscreen, Window as Own, WindowAttributes, WindowId, WindowLevel}};

/// Keys by their place on the keyboard, so other layouts work the same. The numbers are the scan codes of a PC keyboard (+256: extended) on every system
pub mod key {
    pub const W: u16 = 0x11; pub const A: u16 = 0x1E; pub const S: u16 = 0x1F; pub const D: u16 = 0x20; pub const C: u16 = 0x2E; pub const R: u16 = 0x13; pub const T: u16 = 0x14; pub const N: u16 = 0x31; pub const P: u16 = 0x19; pub const B: u16 = 0x30; pub const F2: u16 = 0x3C; pub const F3: u16 = 0x3D; pub const F4: u16 = 0x3E; pub const F5: u16 = 0x3F; pub const F6: u16 = 0x40; pub const F7: u16 = 0x41; pub const F8: u16 = 0x42; pub const F9: u16 = 0x43; pub const H: u16 = 0x23; pub const L: u16 = 0x26; pub const K: u16 = 0x25; pub const M: u16 = 0x32; pub const COMMA: u16 = 0x33; pub const DOT: u16 = 0x34;
    pub const SPACE: u16 = 0x39; pub const TAB: u16 = 0x0F; pub const F11: u16 = 0x57; pub const F12: u16 = 0x58; pub const ESC: u16 = 0x01; pub const ENTER: u16 = 0x1C; pub const ENTER2: u16 = 0x11C; pub const BACK: u16 = 0x0E; pub const SHIFT: u16 = 0x2A; pub const CTRL: u16 = 0x1D; pub const E: u16 = 0x12; pub const Q: u16 = 0x10; pub const F: u16 = 0x21; pub const V: u16 = 0x2F; pub const G: u16 = 0x22; pub const J: u16 = 0x24; pub const X: u16 = 0x2D; pub const Z: u16 = 0x2C; pub const I: u16 = 0x17; pub const O: u16 = 0x18; pub const DEL: u16 = 0x153; pub const ONE: u16 = 0x02; pub const ZERO: u16 = 0x0B; pub const LESS: u16 = 0x1A; pub const MORE: u16 = 0x1B; pub const UP: u16 = 0x148; pub const DOWN: u16 = 0x150; pub const LEFT: u16 = 0x14B; pub const RIGHT: u16 = 0x14D;
}
/// The number of a key in `key`, from the name winit has for its place; the same table on every system. None: a key that no PC keyboard has
fn place(k: PhysicalKey) -> Option<u16> {
    use KeyCode::*;
    Some(match k {
        PhysicalKey::Code(c) => match c {
            Escape => 0x01, Digit1 => 0x02, Digit2 => 0x03, Digit3 => 0x04, Digit4 => 0x05, Digit5 => 0x06, Digit6 => 0x07, Digit7 => 0x08, Digit8 => 0x09, Digit9 => 0x0A, Digit0 => 0x0B, Minus => 0x0C, Equal => 0x0D, Backspace => 0x0E, Tab => 0x0F,
            KeyQ => 0x10, KeyW => 0x11, KeyE => 0x12, KeyR => 0x13, KeyT => 0x14, KeyY => 0x15, KeyU => 0x16, KeyI => 0x17, KeyO => 0x18, KeyP => 0x19, BracketLeft => 0x1A, BracketRight => 0x1B, Enter => 0x1C, ControlLeft => 0x1D,
            KeyA => 0x1E, KeyS => 0x1F, KeyD => 0x20, KeyF => 0x21, KeyG => 0x22, KeyH => 0x23, KeyJ => 0x24, KeyK => 0x25, KeyL => 0x26, Semicolon => 0x27, Quote => 0x28, Backquote => 0x29, ShiftLeft => 0x2A, Backslash => 0x2B,
            KeyZ => 0x2C, KeyX => 0x2D, KeyC => 0x2E, KeyV => 0x2F, KeyB => 0x30, KeyN => 0x31, KeyM => 0x32, Comma => 0x33, Period => 0x34, Slash => 0x35, ShiftRight => 0x36, NumpadMultiply => 0x37, AltLeft => 0x38, Space => 0x39, CapsLock => 0x3A,
            F1 => 0x3B, F2 => 0x3C, F3 => 0x3D, F4 => 0x3E, F5 => 0x3F, F6 => 0x40, F7 => 0x41, F8 => 0x42, F9 => 0x43, F10 => 0x44, F11 => 0x57, F12 => 0x58, Pause => 0x45, ScrollLock => 0x46, NumLock => 0x145, PrintScreen => 0x137,
            Numpad7 => 0x47, Numpad8 => 0x48, Numpad9 => 0x49, NumpadSubtract => 0x4A, Numpad4 => 0x4B, Numpad5 => 0x4C, Numpad6 => 0x4D, NumpadAdd => 0x4E, Numpad1 => 0x4F, Numpad2 => 0x50, Numpad3 => 0x51, Numpad0 => 0x52, NumpadDecimal => 0x53, IntlBackslash => 0x56,
            NumpadEnter => 0x11C, ControlRight => 0x11D, NumpadDivide => 0x135, AltRight => 0x138, Home => 0x147, ArrowUp => 0x148, PageUp => 0x149, ArrowLeft => 0x14B, ArrowRight => 0x14D, End => 0x14F, ArrowDown => 0x150, PageDown => 0x151, Insert => 0x152, Delete => 0x153, SuperLeft => 0x15B, SuperRight => 0x15C, ContextMenu => 0x15D, _ => return None },
        PhysicalKey::Unidentified(NativeKeyCode::Android(4)) => 0x01, /* the way back */ PhysicalKey::Unidentified(NativeKeyCode::Windows(c)) => c & 0xFF | ((c >> 8 == 0xE0) as u16) << 8, _ => return None })
}
/// Again: a key held down repeats itself; Grab: the left button of the mouse, Move: how far it went while held, Point: where it is, held or not, Wheel: notches, up is positive
pub enum Event { Down(u16), Again(u16), Up(u16), Lost, Grab(bool, i32, i32), Move(i32, i32), Point(i32, i32), Wheel(i32), Close }

/// The mouse while driving. Led: hidden, and led back to the middle of the window after every move; Locked: the system holds it and tells how far the hand went
#[derive(Clone, Copy, PartialEq)] enum Held { No, Led, Locked }
/// What winit calls. at: where the mouse is; pressed: is its left button down; rest: parts of a pixel and of a notch that were too small to count yet
#[cfg(windows)] #[path = "second_window.rs"] mod second_window;
struct Ears { #[cfg(windows)] extra: second_window::Extra, own: Option<Own>, bad: String, icon: bool, all: Vec<Event>, at: (i32, i32), pressed: bool, held: Held, page_cursor: bool, rest: [f64; 3], touch: Touch, /* the window is gone, for now; it is there again but Vulkan does not know it yet */ away: bool, back: bool }
fn middle(w: &Own) -> (i32, i32) { let s = w.inner_size(); (s.width as i32 / 2, s.height as i32 / 2) }
fn lead_back(w: &Own) { let (x, y) = middle(w); let _ = w.set_cursor_position(PhysicalPosition::new(x, y)); }
/// The whole part of a sum that grows by little; what is left waits
fn whole(sum: &mut f64, by: f64) -> i32 { *sum += by; let n = sum.trunc(); *sum -= n; n as i32 }
impl Ears {
    fn up(&mut self) { if std::mem::take(&mut self.pressed) { self.all.push(Event::Grab(false, self.at.0, self.at.1)); } }
    fn moved(&mut self, at: (i32, i32)) {
        match (self.held, &self.own) {
            (Held::Locked, _) => {} (Held::Led, Some(w)) => { let m = middle(w); if at != m { self.all.push(Event::Move(at.0 - m.0, at.1 - m.1)); lead_back(w); } }
            _ => { if self.pressed { self.all.push(Event::Move(at.0 - self.at.0, at.1 - self.at.1)); } else if matches!(self.all.last(), Some(Event::Point(..))) { self.all.pop(); } self.at = at; self.all.push(Event::Point(at.0, at.1)); } // of many places in one picture only the last one counts
        }
    }
}
impl ApplicationHandler for Ears {
    /// macOS ends a program by itself: Cmd+Q, its menu, shutting the computer down. Nobody reads the events after this, so what `main` does last is done here
    fn exiting(&mut self, _: &ActiveEventLoop) { if cfg!(target_os = "macos") { crate::log::note("the system ends the program"); crate::log::rest(); crate::telemetry::ended(); crate::log::note("ended"); } else { self.all.push(Event::Close); } }
    fn resumed(&mut self, l: &ActiveEventLoop) { if self.own.is_none() { match l.create_window(looks(self.icon)) { Ok(w) => self.own = Some(w), Err(e) => self.bad = format!("Cannot open a window: {e}") } } else if self.away { (self.away, self.back) = (false, true); } }
    /// A question before the window was there has heard of it instead (system::phone::say)
    #[cfg(target_os = "android")] fn about_to_wait(&mut self, l: &ActiveEventLoop) { if self.own.is_none() && self.bad.is_empty() && system::phone::app().native_window().is_some() { self.resumed(l); } }
    /// Only phones say this. When it returns, the window does not exist any more
    fn suspended(&mut self, _: &ActiveEventLoop) { if cfg!(target_os = "android") { crate::log::note("the window is gone"); gpu::gpu().shut(); self.away = true; self.touch.clear(); self.all.push(Event::Lost); } }
    #[cfg(windows)]
    fn about_to_wait(&mut self, active: &ActiveEventLoop) {
        if let Some(first) = &self.own { self.extra.update(active, first); }
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _id: WindowId, e: WindowEvent) {
        #[cfg(windows)]
        if self.own.as_ref().is_some_and(|w| w.id() != _id) && !self.extra.forward(_id, &e) { return; }
        match e {
            // a key that was already down when the window came to the front does not count
            WindowEvent::KeyboardInput { event, is_synthetic, .. } => if let Some(k) = place(event.physical_key) { match event.state { ElementState::Released => self.all.push(Event::Up(k)), _ if is_synthetic => {} _ if event.repeat => self.all.push(Event::Again(k)), _ => self.all.push(Event::Down(k)) } },
            WindowEvent::MouseInput { state, button, .. } => { let on = state == ElementState::Pressed; match button { MouseButton::Left if on => { self.pressed = true; self.all.push(Event::Grab(true, self.at.0, self.at.1)); } MouseButton::Left => self.up(), MouseButton::Right | MouseButton::Middle => { let k = MOUSE + if button == MouseButton::Right { 2 } else { 3 }; self.all.push(if on { Event::Down(k) } else { Event::Up(k) }); } _ => {} } }
            WindowEvent::CursorMoved { position: p, .. } => self.moved((p.x as i32, p.y as i32)),
            WindowEvent::MouseWheel { delta, .. } => { let n = match delta { MouseScrollDelta::LineDelta(_, y) => y as f64, MouseScrollDelta::PixelDelta(p) => p.y / 40. }; let n = whole(&mut self.rest[2], n); if n != 0 { self.all.push(Event::Wheel(n)); } }
            WindowEvent::Touch(t) => { let at = (t.location.x, t.location.y); let l = match t.phase { TouchPhase::Started => self.touch.down(t.id, at), TouchPhase::Moved => self.touch.moved(t.id, at), TouchPhase::Ended => { let mut l = self.touch.moved(t.id, at); l.extend(self.touch.up(t.id, false)); l } TouchPhase::Cancelled => self.touch.up(t.id, true) }; self.all.extend(l); }
            WindowEvent::Focused(on) => { if !on { self.up(); self.all.push(Event::Lost); } }
            WindowEvent::CloseRequested => self.all.push(Event::Close), _ => {}
        }
    }
    /// The window itself is asked whether it is in front: macOS sends no `Focused(true)` for a window that comes up in front (measured on 2026-12-28), and with a flag of our own the mouse was dead there
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) { if let (DeviceEvent::MouseMotion { delta: (x, y) }, Held::Locked, true) = (e, self.held, self.own.as_ref().is_some_and(|w| w.has_focus())) { let m = (whole(&mut self.rest[0], x), whole(&mut self.rest[1], y)); if m != (0, 0) { self.all.push(Event::Move(m.0, m.1)); } } }
}
fn looks(icon: bool) -> WindowAttributes {
    let a = Own::default_attributes().with_title("ReDSF").with_visible(false).with_inner_size(PhysicalSize::new(1600, 900)); let a = if aside() { a.with_position(PhysicalPosition::new(20000, 100)).with_inner_size(PhysicalSize::new(1280, 720)).with_active(false).with_window_level(WindowLevel::AlwaysOnBottom) } else { a };
    #[cfg(windows)] { use winit::{platform::windows::{IconExtWindows, WindowAttributesExtWindows}, window::Icon}; let a = a.with_class_name("dsf").with_drag_and_drop(false); if !icon { return a; } let i = |n| Icon::from_resource(1, Some(PhysicalSize::new(n, n))).ok(); a.with_window_icon(i(32)).with_taskbar_icon(i(256)) }
    #[cfg(target_os = "linux")] { use winit::platform::{wayland::WindowAttributesExtWayland, x11::WindowAttributesExtX11}; let a = WindowAttributesExtWayland::with_name(a, "ReDSF", "redsf"); let a = WindowAttributesExtX11::with_name(a, "ReDSF", "redsf"); if icon { a.with_window_icon(picture()) } else { a } }
    #[cfg(not(any(windows, target_os = "linux")))] { let _ = icon; a }
}
/// The icon for systems that do not take it out of the program itself
#[cfg(target_os = "linux")] fn picture() -> Option<winit::window::Icon> { let p = crate::png::read(include_bytes!("../../../docs/icon.png")).ok()?; winit::window::Icon::from_rgba(p.px, p.w as u32, p.h as u32).ok() }
fn listening() -> Result<EventLoop<()>, String> {
    #[allow(unused_mut)] let mut b: EventLoopBuilder<()> = EventLoop::builder(); #[cfg(target_os = "android")] { use winit::platform::android::EventLoopBuilderExtAndroid; b.with_android_app(system::phone::app()); }
    // GNOME gives programs on Wayland no frame around the window; through X11 it does
    #[cfg(target_os = "linux")] { use winit::platform::x11::EventLoopBuilderExtX11; if std::env::var_os("DISPLAY").is_some() && std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("GNOME")) { b.with_x11(); } }
    b.build().map_err(|e| format!("Cannot open a window: {e}"))
}

/// How the window stands on the screen
#[derive(Clone, Copy, PartialEq, Debug, Default)] pub enum Way { /* the screen belongs to the game, also in another resolution */ Full, /* a window without a frame over the whole desktop */ Borderless, #[default] Window }
pub const WAYS: [(Way, &str, &str); 3] = [(Way::Full, "full", "Fullscreen"), (Way::Borderless, "borderless", "Borderless fullscreen"), (Way::Window, "window", "Windowed")];
/// size: None is the desktop's for Full, and maximised for Window
#[derive(Clone, Copy, PartialEq, Debug, Default)] pub struct Show { pub way: Way, pub size: Option<(i32, i32)> }
impl Show {
    pub fn text(&self) -> String { format!("way={}\nsize={}\n", WAYS.iter().find(|w| w.0 == self.way).map_or("", |w| w.1), self.size.map_or("auto".into(), |s| format!("{}x{}", s.0, s.1))) }
    pub fn read(text: &str) -> Show { let mut s = Show::default(); for (k, v) in text.lines().filter_map(|l| l.trim().split_once('=')) { match k { "way" => if let Some(w) = WAYS.iter().find(|w| w.1 == v) { s.way = w.0; }, "size" => s.size = v.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).filter(|s: &(i32, i32)| s.0 >= 640 && s.1 >= 360), _ => {} } } s }
}
/// The screen the window is on: how large the desktop is and what else the screen can show, the largest first
#[derive(Clone, Default)] pub struct Desk { pub size: (i32, i32), pub modes: Vec<(i32, i32)> }
impl Desk {
    /// What can be chosen for a way to stand on the screen
    pub fn sizes(&self, way: Way) -> Vec<Option<(i32, i32)>> { match way { Way::Borderless => vec![None], Way::Full => [None].into_iter().chain(self.modes.iter().filter(|m| **m != self.size).map(|m| Some(*m))).collect(), Way::Window => [None].into_iter().chain([(3840, 2160), (3440, 1440), (2560, 1440), (1920, 1080), (1600, 900), (1366, 768), (1280, 720), (960, 540)].into_iter().filter(|s| s.0 < self.size.0 && s.1 < self.size.1).map(Some)).collect() } }
}

/// The window of the game
pub struct Window { turn: RefCell<EventLoop<()>>, ears: RefCell<Ears>, pub now: Show, /* the last full screen and the last window, for F11 */ last: [Show; 2], #[cfg(windows)] screen: RefCell<system::Screen> }
impl Window {
    /// The window appears only after `show`
    pub fn new(title: &str) -> Result<Window, String> {
        let mut turn = listening()?; let mut ears = Ears { #[cfg(windows)] extra: Default::default(), own: None, bad: String::new(), icon: true, all: vec![], at: (0, 0), pressed: false, held: Held::No, page_cursor: false, rest: [0.; 3], touch: Touch::default(), away: false, back: false };
        for _ in 0..if cfg!(target_os = "android") { 10_000 } else { 50 } { turn.pump_app_events(Some(Duration::ZERO), &mut ears); if ears.own.is_some() { break; } if !ears.bad.is_empty() { return Err(ears.bad); } std::thread::sleep(Duration::from_millis(2)); } let Some(own) = &ears.own else { return Err("Cannot open a window".into()) }; own.set_title(title);
        gpu::start(Some(own.display_handle().map_err(|e| e.to_string())?.as_raw()))?;
        Ok(Window { turn: RefCell::new(turn), ears: RefCell::new(ears), now: Show::default(), last: [Show { way: Way::Borderless, size: None }, Show::default()], #[cfg(windows)] screen: Default::default() })
    }
    fn own<T>(&self, f: impl FnOnce(&Own) -> T) -> T { f(self.ears.borrow().own.as_ref().expect("the window")) }
    pub fn surface(&self) -> Result<gpu::Surface, String> { #[cfg(target_os = "android")] system::phone::LOST.store(false, std::sync::atomic::Ordering::Relaxed); self.own(|w| gpu::Surface::new(w.display_handle().map_err(|e| e.to_string())?.as_raw(), w.window_handle().map_err(|e| e.to_string())?.as_raw(), w.scale_factor())).map(|s| s.sized(self.room())) }
    /// For the first time. DSF_ASIDE: beside the screen and without taking the keyboard, for check_window.py
    pub fn show(&mut self, s: Show) { #[cfg(windows)] system::dark(self.handle()); if !aside() { self.own(|w| w.set_maximized(true)); } self.stand(s); self.own(|w| w.set_visible(true)); }
    /// STARTING, until the graphics card draws. Without it the window is black
    pub fn first(&self, game: &std::path::Path) { #[cfg(windows)] { let (w, h) = self.size(); match crate::scenes::starting::picture(game, w as usize, h as usize) { Ok(p) => { crate::log::note(&format!("the first picture: {w}x{h}")); system::first(self.handle(), &p) } Err(e) => crate::log::note(&format!("the first picture: {e}")) } } #[cfg(not(windows))] let _ = game; }
    pub fn size(&self) -> (i32, i32) { let s = self.own(|w| w.inner_size()); (s.width as i32, s.height as i32) }
    pub fn title(&self, t: &str) { self.own(|w| w.set_title(t)); }
    pub fn say(&self, title: &str, text: &str) { self.own(|w| system::say(w, title, text)); }
    pub fn events(&self) -> Vec<Event> {
        #[cfg(windows)] if self.screen.borrow_mut().lend(self.handle()) { self.own(|w| w.set_minimized(true)); }
        self.turn.borrow_mut().pump_app_events(Some(Duration::ZERO), &mut *self.ears.borrow_mut()); if cfg!(target_os = "android") { self.come_back(); } let (w, h) = self.room(); gpu::gpu().room(w, h); std::mem::take(&mut self.ears.borrow_mut().all)
    }
    /// A phone: the game stands still while its window is not there
    fn come_back(&self) {
        #[cfg(target_os = "android")] if system::phone::ASKED.swap(false, std::sync::atomic::Ordering::Relaxed) { let mut e = self.ears.borrow_mut(); e.away |= system::phone::LOST.swap(false, std::sync::atomic::Ordering::Relaxed); e.touch.clear(); e.all.push(Event::Lost); }
        while self.ears.borrow().away { #[cfg(target_os = "android")] { system::phone::AWAY.store(true, std::sync::atomic::Ordering::Relaxed); if system::phone::app().native_window().is_some() { let mut e = self.ears.borrow_mut(); (e.away, e.back) = (false, true); break; } } crate::log::beat(); self.turn.borrow_mut().pump_app_events(Some(Duration::from_millis(250)), &mut *self.ears.borrow_mut()); }
        if !std::mem::take(&mut self.ears.borrow_mut().back) { return; } match self.surface() { Ok(s) => { gpu::gpu().window(s); crate::log::note("the window is back"); } Err(e) => crate::log::note(&format!("the window is back, but {e}")) } #[cfg(target_os = "android")] system::phone::AWAY.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    /// Fingers as a pad, after `events`: what they hold and how deep, where the stick is. mode: what they do from now on
    pub fn fingers(&self, mode: Mode) -> (Vec<(Action, f64)>, Option<[(f64, f64); 2]>) { let size = self.size(); let t = &mut self.ears.borrow_mut().touch; t.stand(mode, size); (t.held(), t.thumb()) }
    fn room(&self) -> (u32, u32) { self.own(|w| w.inner_size()).into() }
    /// on: every move of the mouse is an `Event::Move`, nobody has to hold a button. Only while the window is in front, and never beside the screen, where the tests run
    pub fn hold(&self, on: bool) { self.hold_or_point(on, false); }
    /// A page can supply its own pointer while the mouse is free to leave the window.
    pub fn hold_or_point(&self, on: bool, page_cursor: bool) {
        let here = (on || page_cursor) && self.front() && !aside();
        let (on, page_cursor) = (here && on, here && !on && page_cursor);
        let mut e = self.ears.borrow_mut();
        if on == (e.held != Held::No) && page_cursor == e.page_cursor { return; }
        let Some(w) = &e.own else { return };
        let now = if !on { let _ = w.set_cursor_grab(CursorGrabMode::None); Held::No } else if cfg!(not(windows)) && w.set_cursor_grab(CursorGrabMode::Locked).is_ok() { Held::Locked } else { if cfg!(not(windows)) { let _ = w.set_cursor_grab(CursorGrabMode::Confined); } lead_back(w); Held::Led };
        w.set_cursor_visible(!on && !page_cursor); e.page_cursor = page_cursor; e.held = now; e.rest = [0.; 3];
    }
    /// How long the screen shows one picture, in seconds; 0: it does not say
    pub fn beat(&self) -> f64 {
        #[cfg(target_os = "android")] { system::phone::beat() }
        #[cfg(not(target_os = "android"))] { self.own(|w| w.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map_or(0., |f| 1e3 / f as f64)) }
    }
    pub fn front(&self) -> bool { self.own(|w| w.has_focus()) }
    /// The window for `system::pointer`
    pub fn id(&self) -> isize { #[cfg(windows)] return self.handle(); #[cfg(not(windows))] 0 }
    #[cfg(windows)] fn handle(&self) -> isize { use winit::raw_window_handle::RawWindowHandle; self.own(|w| match w.window_handle().map(|h| h.as_raw()) { Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(), _ => 0 }) }
    pub fn desk(&self) -> Desk {
        #[cfg(windows)] let (size, mut m) = system::Screen::modes(self.handle());
        #[cfg(not(windows))] let (size, mut m) = self.own(|w| w.current_monitor().or_else(|| w.primary_monitor()).or_else(|| w.available_monitors().next()).map_or(((1920, 1080), vec![]), |m| { let two = |s: PhysicalSize<u32>| (s.width as i32, s.height as i32); (two(m.size()), if self.may_switch() { modes(&m).iter().map(|v| two(v.size())).collect() } else { vec![] }) }));
        m.retain(|m| m.0 >= 960 && m.1 >= 540); m.sort_by_key(|m| (-m.0, -m.1)); m.dedup(); Desk { size, modes: m }
    }
    #[cfg(not(windows))] fn may_switch(&self) -> bool { use winit::raw_window_handle::RawDisplayHandle; self.own(|w| !matches!(w.display_handle().map(|h| h.as_raw()), Ok(RawDisplayHandle::Wayland(_)))) }
    /// F11: a window with a frame, and back to the full screen that was there last
    pub fn toggle_full(&mut self) { let s = self.last[(self.now.way != Way::Window) as usize]; self.put(s, true); }
    /// Stands on the screen as asked. false: the screen refused the resolution, and the one of the desktop stays
    pub fn stand(&mut self, s: Show) -> bool { self.put(s, false) }
    /// back: a window comes back where it was, also when it was moved and pulled by its edges
    fn put(&mut self, s: Show, back: bool) -> bool {
        self.now = s; self.last[(s.way == Way::Window) as usize] = s; gpu::ALONE.store(s.way == Way::Full, std::sync::atomic::Ordering::Relaxed); if aside() { return true; } let mut fine = true; #[cfg(windows)] self.screen.get_mut().forget();
        if s.way == Way::Window {
            let there = self.own(|w| { let f = w.fullscreen().is_some(); w.set_fullscreen(None); f });
            match s.size { _ if back && there => {} None => self.own(|w| w.set_maximized(true)), Some((a, b)) => self.own(|w| { w.set_maximized(false); let _ = w.request_inner_size(PhysicalSize::new(a, b)); self.centre(w, (a, b)); }) } return true;
        }
        if let (Way::Full, Some(size)) = (s.way, s.size) { fine = self.switch(size); if !fine { self.now.size = None; } else if cfg!(not(windows)) { return true; } }
        self.own(|w| w.set_fullscreen(Some(Fullscreen::Borderless(None)))); #[cfg(windows)] system::Screen::cover(self.handle()); fine
    }
    #[cfg(windows)] fn switch(&mut self, size: (i32, i32)) -> bool { let h = self.handle(); self.screen.get_mut().take(h, size) }
    /// At the pace the desktop has, else the fastest
    #[cfg(not(windows))] fn switch(&mut self, size: (i32, i32)) -> bool {
        if !self.may_switch() { return false; } self.own(|w| { let Some(m) = w.current_monitor() else { return false }; let pace = m.refresh_rate_millihertz().unwrap_or(0); let Some(v) = modes(&m).into_iter().filter(|v| (v.size().width as i32, v.size().height as i32) == size).max_by_key(|v| (v.bit_depth(), v.refresh_rate_millihertz() == pace, v.refresh_rate_millihertz())) else { return false }; w.set_fullscreen(Some(Fullscreen::Exclusive(v))); true })
    }
    fn centre(&self, w: &Own, size: (i32, i32)) {
        let (all, part) = (w.outer_size(), w.inner_size()); let (a, b) = (size.0 + all.width.saturating_sub(part.width) as i32, size.1 + all.height.saturating_sub(part.height) as i32);
        #[cfg(windows)] let [x, y, wide, high] = system::Screen::free(self.handle()); #[cfg(not(windows))] let [x, y, wide, high] = { let Some(m) = w.current_monitor() else { return }; let (p, s) = (m.position(), m.size()); [p.x, p.y, s.width as i32, s.height as i32] };
        w.set_outer_position(PhysicalPosition::new(x + ((wide - a) / 2).max(0), y + ((high - b) / 2).max(0)));
    }
}
/// The graphics card has to let go of the window before the window goes
impl Drop for Window { fn drop(&mut self) { gpu::raise(); gpu::gpu().shut(); } }
/// What the screen can really show. macOS also lists modes that it refuses to set, with the same size and pace as good ones (an LG 5K has 2560x1440 at 60 Hz twice), and winit ends the program when one of them is refused
#[cfg(not(windows))] fn modes(m: &MonitorHandle) -> Vec<VideoModeHandle> {
    #[cfg(target_os = "macos")] { use winit::platform::macos::MonitorHandleExtMacOS; let good = system::modes(m.native_id()); m.video_modes().zip(good).filter(|(v, (size, good))| *good && *size == v.size().into()).map(|(v, _)| v).collect() }
    #[cfg(not(target_os = "macos"))] m.video_modes().collect()
}
fn aside() -> bool { std::env::var_os("DSF_ASIDE").is_some() }
#[cfg(test)] mod tests {
    use super::*;
    /// The settings of the window come back from a file, nonsense in it does no harm
    #[test] fn ways_to_stand() {
        for w in WAYS { for size in [None, Some((1920, 1080))] { let s = Show { way: w.0, size }; assert_eq!(Show::read(&s.text()), s); } } assert_eq!(Show::read("way=x\nsize=3x4\nmess"), Show::default());
        let d = Desk { size: (2560, 1440), modes: vec![(2560, 1440), (1920, 1080)] }; assert_eq!(d.sizes(Way::Full), [None, Some((1920, 1080))]); assert_eq!(d.sizes(Way::Borderless), [None]); assert!(d.sizes(Way::Window).iter().flatten().all(|s| s.0 < 2560 && s.1 < 1440));
    }
    /// The table of keys against the one of winit for Windows, where the numbers come from
    #[cfg(windows)] #[test] fn keys_are_where_they_were() {
        use winit::platform::scancode::PhysicalKeyExtScancode; let mut n = 0; for c in (1..0x7F).flat_map(|c| [c, 0xE000 | c]) { let k = PhysicalKey::from_scancode(c); if matches!(k, PhysicalKey::Unidentified(_)) { continue; } if let Some(p) = place(k) { n += 1; if k.to_scancode() == Some(c) { assert_eq!(p as u32, c & 0xFF | ((c >> 8 == 0xE0) as u32) << 8, "{k:?}"); } } } assert!(n > 95, "{n}");
        for (k, c) in [(key::W, 0x11), (key::UP, 0xE048), (key::DEL, 0xE053), (key::ENTER2, 0xE01C), (key::SHIFT, 0x2A)] { assert_eq!(place(PhysicalKey::from_scancode(c)), Some(k)); }
    }
    #[test] fn small_steps_add_up() { let mut s = 0.; assert_eq!((0..10).map(|_| whole(&mut s, 0.25)).sum::<i32>(), 2); assert_eq!((0..10).map(|_| whole(&mut s, -0.25)).sum::<i32>(), -2); }
}
