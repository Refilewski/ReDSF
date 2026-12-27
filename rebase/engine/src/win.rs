//! The window, keyboard and mouse, straight from Windows; starts Vulkan. Nothing here knows about the game.
#![allow(non_snake_case, clippy::upper_case_acronyms)]
use crate::gpu;
use std::{cell::RefCell, ffi::{c_char, c_void}, ptr::{null, null_mut}};

type H = *mut c_void;
#[repr(C)] struct WNDCLASS { size: u32, style: u32, proc_: unsafe extern "system" fn(H, u32, usize, isize) -> isize, a: i32, b: i32, instance: H, icon: H, cursor: H, back: H, menu: *const u16, name: *const u16, small: H }
#[repr(C)] #[derive(Default, Clone, Copy)] struct POINT { x: i32, y: i32 }
#[repr(C)] #[derive(Default, Clone, Copy)] struct RECT { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct MSG { h: H, msg: u32, w: usize, l: isize, time: u32, pt: POINT }
#[repr(C)] #[derive(Clone, Copy)] struct PLACEMENT { len: u32, flags: u32, show: u32, min: POINT, max: POINT, normal: RECT }
#[repr(C)] struct MONITORINFO { size: u32, all: RECT, work: RECT, flags: u32 }
#[repr(C)] #[derive(Default)] struct GLYPHMETRICS { w: u32, h: u32, x: i32, y: i32, step: i16, stepy: i16 }
#[repr(C)] #[derive(Default)] pub struct SYSTEMTIME { pub year: u16, pub month: u16, pub weekday: u16, pub day: u16, pub hour: u16, pub minute: u16, pub second: u16, pub ms: u16 }

#[link(name = "user32")] extern "system" {
    fn RegisterClassExW(c: *const WNDCLASS) -> u16; fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: H, menu: H, inst: H, p: *const c_void) -> H;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize; fn PeekMessageW(m: *mut MSG, h: H, a: u32, b: u32, r: u32) -> i32; fn TranslateMessage(m: *const MSG) -> i32; fn DispatchMessageW(m: *const MSG) -> isize;
    fn ShowWindow(h: H, c: i32) -> i32; fn GetClientRect(h: H, r: *mut RECT) -> i32; fn SetWindowTextW(h: H, t: *const u16) -> i32; fn SetCapture(h: H) -> H; fn ReleaseCapture() -> i32; fn LoadCursorW(i: H, n: *const u16) -> H; fn LoadIconW(i: H, n: *const u16) -> H;
    fn MessageBoxW(h: H, t: *const u16, c: *const u16, k: u32) -> i32; fn SetProcessDpiAwarenessContext(c: isize) -> i32; fn GetWindowLongPtrW(h: H, i: i32) -> isize; fn SetWindowLongPtrW(h: H, i: i32, v: isize) -> isize;
    fn GetWindowPlacement(h: H, p: *mut PLACEMENT) -> i32; fn SetWindowPlacement(h: H, p: *const PLACEMENT) -> i32; fn MonitorFromWindow(h: H, f: u32) -> H; fn GetMonitorInfoW(m: H, i: *mut MONITORINFO) -> i32;
    fn SetWindowPos(h: H, a: H, x: i32, y: i32, w: i32, z: i32, f: u32) -> i32;
}
#[link(name = "gdi32")] extern "system" {
    fn CreateCompatibleDC(d: H) -> H; fn DeleteDC(d: H) -> i32; fn SelectObject(d: H, o: H) -> H; fn DeleteObject(o: H) -> i32;
    fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, n: *const u16) -> H; fn GetGlyphOutlineW(d: H, c: u32, f: u32, m: *mut GLYPHMETRICS, n: u32, b: *mut c_void, t: *const [i32; 4]) -> u32;
}
#[link(name = "kernel32")] extern "system" { fn GetModuleHandleW(n: *const u16) -> H; fn GetProcAddress(m: H, n: *const c_char) -> *const c_void; fn LoadLibraryW(n: *const u16) -> H; fn GetLocalTime(t: *mut SYSTEMTIME); }

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn now() -> SYSTEMTIME { let mut t = SYSTEMTIME::default(); unsafe { GetLocalTime(&mut t) }; t }

/// Keys by their place on the keyboard (scan code, +256: extended), so other layouts work the same
pub mod key {
    pub const W: u16 = 0x11; pub const A: u16 = 0x1E; pub const S: u16 = 0x1F; pub const D: u16 = 0x20; pub const C: u16 = 0x2E; pub const R: u16 = 0x13; pub const T: u16 = 0x14; pub const N: u16 = 0x31; pub const P: u16 = 0x19; pub const B: u16 = 0x30; pub const F2: u16 = 0x3C; pub const F3: u16 = 0x3D; pub const F4: u16 = 0x3E; pub const F5: u16 = 0x3F; pub const F6: u16 = 0x40; pub const F7: u16 = 0x41; pub const F8: u16 = 0x42; pub const F9: u16 = 0x43; pub const H: u16 = 0x23; pub const L: u16 = 0x26; pub const K: u16 = 0x25; pub const M: u16 = 0x32; pub const COMMA: u16 = 0x33; pub const DOT: u16 = 0x34;
    pub const SPACE: u16 = 0x39; pub const TAB: u16 = 0x0F; pub const TILDE: u16 = 0x29; pub const F11: u16 = 0x57; pub const F12: u16 = 0x58; pub const ESC: u16 = 0x01; pub const ENTER: u16 = 0x1C; pub const ENTER2: u16 = 0x11C; pub const BACK: u16 = 0x0E; pub const SHIFT: u16 = 0x2A; pub const CTRL: u16 = 0x1D; pub const E: u16 = 0x12; pub const Q: u16 = 0x10; pub const F: u16 = 0x21; pub const V: u16 = 0x2F; pub const G: u16 = 0x22; pub const J: u16 = 0x24; pub const X: u16 = 0x2D; pub const Z: u16 = 0x2C; pub const I: u16 = 0x17; pub const O: u16 = 0x18; pub const DEL: u16 = 0x153; pub const ONE: u16 = 0x02; pub const ZERO: u16 = 0x0B; pub const LESS: u16 = 0x1A; pub const MORE: u16 = 0x1B; pub const UP: u16 = 0x148; pub const DOWN: u16 = 0x150; pub const LEFT: u16 = 0x14B; pub const RIGHT: u16 = 0x14D;
}
/// Again: a key held down repeats itself; Grab: the button of the mouse, Move: how far it went while held, Point: where it is when it is not held, Wheel: notches, up is positive
pub enum Event { Down(u16), Again(u16), Up(u16), Lost, Grab(bool, i32, i32), Move(i32, i32), Point(i32, i32), Wheel(i32), Close }

thread_local! { static EVENTS: RefCell<(Vec<Event>, (i32, i32), bool)> = const { RefCell::new((Vec::new(), (0, 0), false)) }; } // queue, mouse, is it held
unsafe extern "system" fn proc_(h: H, m: u32, w: usize, l: isize) -> isize {
    let code = || ((l >> 16 & 0xFF) | (l >> 24 & 1) << 8) as u16; let at = ((l & 0xFFFF) as i16 as i32, (l >> 16 & 0xFFFF) as i16 as i32);
    let push = |e| EVENTS.with_borrow_mut(|q| q.0.push(e));
    match m {
        0x100 | 0x104 => { push(if l >> 30 & 1 == 0 { Event::Down(code()) } else { Event::Again(code()) }); if m == 0x100 { return 0; } } // WM_(SYS)KEYDOWN
        0x101 | 0x105 => { push(Event::Up(code())); if m == 0x101 { return 0; } }
        0x201 => { SetCapture(h); EVENTS.with_borrow_mut(|q| { q.1 = at; q.2 = true; q.0.push(Event::Grab(true, at.0, at.1)); }); return 0; }
        0x202 => { ReleaseCapture(); return 0; }
        0x215 => EVENTS.with_borrow_mut(|q| if q.2 { q.2 = false; q.0.push(Event::Grab(false, q.1.0, q.1.1)); }), // WM_CAPTURECHANGED
        0x200 => EVENTS.with_borrow_mut(|q| if q.2 { q.0.push(Event::Move(at.0 - q.1.0, at.1 - q.1.1)); q.1 = at; } else { q.0.push(Event::Point(at.0, at.1)); }),
        0x20A => { push(Event::Wheel((w >> 16) as i16 as i32 / 120)); return 0; }
        0x008 | 0x211 => push(Event::Lost), // WM_KILLFOCUS, WM_ENTERMENULOOP
        0x112 if w & 0xFFF0 == 0xF100 && l == 0 => return 0, // Alt alone does not open the menu
        0x014 => return 1, // WM_ERASEBKGND
        0x010 => { push(Event::Close); return 0; }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}

pub struct Window { h: H, before: Option<(isize, PLACEMENT)> }
impl Window {
    /// The window appears only after `show`
    pub fn new(title: &str) -> Result<Window, String> {
        // SAFETY: ordinary Win32 calls; every pointer lives until the end of the call it is passed to
        unsafe {
            SetProcessDpiAwarenessContext(-4); // real pixels on every monitor
            let (inst, class, title) = (GetModuleHandleW(null()), wide("dsf"), wide(title));
            let c = WNDCLASS { size: size_of::<WNDCLASS>() as u32, style: 0x20, proc_, a: 0, b: 0, instance: inst, icon: LoadIconW(inst, 1 as *const u16), cursor: LoadCursorW(null_mut(), 32512 as *const u16), back: null_mut(), menu: null(), name: class.as_ptr(), small: null_mut() };
            RegisterClassExW(&c);
            let h = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), 0x02CF0000, i32::MIN, i32::MIN, 1600, 900, null_mut(), null_mut(), inst, null()); // overlapped window at the default place
            if h.is_null() { return Err("Cannot open a window".into()); }
            if std::env::var_os("DSF_CHECK").is_some() { modest(); }
            let lib = LoadLibraryW(wide("vulkan-1.dll").as_ptr()); gpu::start(if lib.is_null() { null() } else { GetProcAddress(lib, c"vkGetInstanceProcAddr".as_ptr()) })?;
            Ok(Window { h, before: None })
        }
    }
    pub fn surface(&self) -> Result<gpu::Surface, String> { gpu::Surface::new(unsafe { GetModuleHandleW(null()) }, self.h) }
    /// Maximised. DSF_ASIDE: beside the screen and without taking the keyboard, for check_window.py
    pub fn show(&self) { unsafe { if std::env::var_os("DSF_ASIDE").is_some() { SetWindowPos(self.h, 1 as H, 20000, 100, 1296, 759, 0x50); } else { ShowWindow(self.h, 3); } } }
    pub fn size(&self) -> (i32, i32) { let mut r = RECT::default(); unsafe { GetClientRect(self.h, &mut r) }; (r.r, r.b) }
    pub fn title(&self, t: &str) { unsafe { SetWindowTextW(self.h, wide(t).as_ptr()); } }
    pub fn say(&self, title: &str, text: &str) { crate::log::asking(text, || unsafe { MessageBoxW(self.h, wide(text).as_ptr(), wide(title).as_ptr(), 0x40); }) }
    pub fn events(&self) -> Vec<Event> {
        unsafe { let mut m: MSG = std::mem::zeroed(); while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 { TranslateMessage(&m); DispatchMessageW(&m); } }
        EVENTS.with_borrow_mut(|q| std::mem::take(&mut q.0))
    }
    pub fn full(&self) -> bool { self.before.is_some() }
    /// Full screen without a frame, and back
    pub fn toggle_full(&mut self) {
        unsafe {
            if let Some((style, p)) = self.before.take() { SetWindowLongPtrW(self.h, -16, style); SetWindowPlacement(self.h, &p); SetWindowPos(self.h, null_mut(), 0, 0, 0, 0, 0x27); }
            else {
                let mut p: PLACEMENT = std::mem::zeroed(); p.len = size_of::<PLACEMENT>() as u32; GetWindowPlacement(self.h, &mut p);
                let mut i: MONITORINFO = std::mem::zeroed(); i.size = size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromWindow(self.h, 2), &mut i);
                let style = GetWindowLongPtrW(self.h, -16); self.before = Some((style, p)); SetWindowLongPtrW(self.h, -16, style & !0x00CF0000);
                SetWindowPos(self.h, null_mut(), i.all.l, i.all.t, i.all.r - i.all.l, i.all.b - i.all.t, 0x20);
            }
        }
    }
}
/// Gives up the rights of an administrator, for this program only: the Vulkan loader does not look for the checking layer in a program that has them
unsafe fn modest() {
    let lib = LoadLibraryW(wide("advapi32.dll").as_ptr()); let (open, set) = (GetProcAddress(lib, c"OpenProcessToken".as_ptr()), GetProcAddress(lib, c"SetTokenInformation".as_ptr())); if open.is_null() || set.is_null() { return; }
    let open: unsafe extern "system" fn(H, u32, *mut H) -> i32 = std::mem::transmute(open); let set: unsafe extern "system" fn(H, u32, *const c_void, u32) -> i32 = std::mem::transmute(set);
    let sid: [u8; 12] = [1, 1, 0, 0, 0, 0, 0, 16, 0, 0x20, 0, 0]; #[repr(C)] struct Label { sid: *const u8, attributes: u32 } let (mut token, label) = (null_mut(), Label { sid: sid.as_ptr(), attributes: 0x20 }); // S-1-16-8192: the ordinary level
    if open(-1isize as H, 0x88, &mut token) != 0 { set(token, 25, (&raw const label).cast(), 28); }
}
/// A question with Yes and No
pub fn ask(text: &str) -> bool { crate::log::asking(text, || unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("ReDSF").as_ptr(), 0x24) == 6 }) }
pub fn complain(text: &str) { crate::log::asking(text, || unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("ReDSF").as_ptr(), 0x10); }) }

/// Asks for a folder in the window of the Explorer, where a path can also be pasted. None: cancelled
pub fn folder(question: &str) -> Option<std::path::PathBuf> {
    type Id = (u32, u16, u16, [u8; 8]); const DIALOG: Id = (0xDC1C5A9C, 0xE88A, 0x4DDE, [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7]); const IFILE_OPEN: Id = (0xD57C7288, 0xD4AD, 0x4768, [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60]);
    /// Method n of a COM object: the first word of the object points at the list of its methods
    unsafe fn method(o: H, n: usize) -> *const c_void { (**(o as *const *const [*const c_void; 32]))[n] }
    // SAFETY: CoInitializeEx, CoCreateInstance, CoTaskMemFree as in combaseapi.h; the numbers of the methods as in the lists IFileOpenDialog and IShellItem in shobjidl_core.h
    unsafe {
        let lib = LoadLibraryW(wide("ole32.dll").as_ptr()); let get = |n: &std::ffi::CStr| Some(GetProcAddress(lib, n.as_ptr())).filter(|f| !f.is_null());
        let begin: unsafe extern "system" fn(H, u32) -> i32 = std::mem::transmute(get(c"CoInitializeEx")?); let create: unsafe extern "system" fn(*const Id, H, u32, *const Id, *mut H) -> i32 = std::mem::transmute(get(c"CoCreateInstance")?); let free: unsafe extern "system" fn(*mut u16) = std::mem::transmute(get(c"CoTaskMemFree")?);
        type Plain = unsafe extern "system" fn(H) -> u32; type Number = unsafe extern "system" fn(H, u32) -> i32; type Text = unsafe extern "system" fn(H, *const u16) -> i32; type Window = unsafe extern "system" fn(H, H) -> i32; type Out = unsafe extern "system" fn(H, *mut H) -> i32; type Name = unsafe extern "system" fn(H, u32, *mut *mut u16) -> i32;
        begin(null_mut(), 2); let mut d = null_mut(); if create(&DIALOG, null_mut(), 1, &IFILE_OPEN, &mut d) < 0 { return None; } let release = |o: H| { std::mem::transmute::<_, Plain>(method(o, 2))(o); };
        std::mem::transmute::<_, Number>(method(d, 9))(d, 0x20 | 0x40 | 0x800); std::mem::transmute::<_, Text>(method(d, 17))(d, wide(question).as_ptr()); // only folders, only real ones, only those that exist
        let mut item = null_mut(); let ok = std::mem::transmute::<_, Window>(method(d, 3))(d, null_mut()) >= 0 && std::mem::transmute::<_, Out>(method(d, 20))(d, &mut item) >= 0; release(d); if !ok { return None; }
        let mut name = null_mut(); let ok = std::mem::transmute::<_, Name>(method(item, 5))(item, 0x80058000, &mut name) >= 0; release(item); if !ok { return None; }
        let n = (0..).take_while(|&i| *name.add(i) != 0).count(); let path = String::from_utf16_lossy(std::slice::from_raw_parts(name, n)); free(name); Some(path.into())
    }
}

/// Outline of a letter in units of the font size, y down, and the step to the next letter
pub fn letter(font: &str, weight: i32, c: char) -> (Vec<Vec<(f64, f64)>>, f64) {
    const EM: f64 = 1024.; let mut out = vec![];
    unsafe {
        let dc = CreateCompatibleDC(null_mut()); let f = CreateFontW(-(EM as i32), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 0, 0, wide(font).as_ptr()); let old = SelectObject(dc, f);
        let (mut m, one) = (GLYPHMETRICS::default(), [0x10000, 0, 0, 0x10000]); // identity matrix, 16.16
        let n = GetGlyphOutlineW(dc, c as u32, 2, &mut m, 0, null_mut(), &one); let mut b = vec![0u8; if n == u32::MAX { 0 } else { n as usize }];
        if !b.is_empty() { GetGlyphOutlineW(dc, c as u32, 2, &mut m, n, b.as_mut_ptr().cast(), &one); }
        SelectObject(dc, old); DeleteObject(f); DeleteDC(dc);
        let u32_ = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()); let u16_ = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]);
        let point = |o: usize| (u32_(o) as i32 as f64 / 65536. / EM, -(u32_(o + 4) as i32 as f64) / 65536. / EM);
        let mut at = 0;
        while at + 16 <= b.len() { // TTPOLYGONHEADER, then curves: 1 straight lines, 2 quadratic splines
            let end = at + u32_(at) as usize; let mut line = vec![point(at + 8)]; at += 16;
            while at < end {
                let (kind, n) = (u16_(at), u16_(at + 2) as usize); let p: Vec<_> = (0..n).map(|i| point(at + 4 + i * 8)).collect(); at += 4 + n * 8;
                if kind == 1 { line.extend(p); continue; }
                for i in 0..n - 1 {
                    let (a, q) = (line[line.len() - 1], p[i]); let to = if i + 2 < n { ((q.0 + p[i + 1].0) / 2., (q.1 + p[i + 1].1) / 2.) } else { p[i + 1] };
                    for k in 1..=8 { let t = k as f64 / 8.; let s = 1. - t; line.push((s * s * a.0 + 2. * s * t * q.0 + t * t * to.0, s * s * a.1 + 2. * s * t * q.1 + t * t * to.1)); }
                }
            }
            out.push(line);
        }
        (out, m.step as f64 / EM)
    }
}
