//! The window, keyboard, mouse, menu and OpenGL context, straight from Windows. Nothing here knows about the game.
#![allow(non_snake_case, clippy::upper_case_acronyms)]
use crate::gl;
use std::{cell::RefCell, ffi::{c_char, c_void, CString}, ptr::{null, null_mut}};

type H = *mut c_void;
#[repr(C)] struct WNDCLASS { size: u32, style: u32, proc_: unsafe extern "system" fn(H, u32, usize, isize) -> isize, a: i32, b: i32, instance: H, icon: H, cursor: H, back: H, menu: *const u16, name: *const u16, small: H }
#[repr(C)] #[derive(Default, Clone, Copy)] struct POINT { x: i32, y: i32 }
#[repr(C)] #[derive(Default, Clone, Copy)] struct RECT { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct MSG { h: H, msg: u32, w: usize, l: isize, time: u32, pt: POINT }
#[repr(C)] #[derive(Clone, Copy)] struct PLACEMENT { len: u32, flags: u32, show: u32, min: POINT, max: POINT, normal: RECT }
#[repr(C)] struct MONITORINFO { size: u32, all: RECT, work: RECT, flags: u32 }
#[repr(C)] struct PFD { size: u16, version: u16, flags: u32, kind: u8, colour: u8, c: [u8; 6], alpha: u8, d: [u8; 6], depth: u8, stencil: u8, aux: u8, layer: u8, reserved: u8, masks: [u32; 3] }
#[repr(C)] #[derive(Default)] struct GLYPHMETRICS { w: u32, h: u32, x: i32, y: i32, step: i16, stepy: i16 }
#[repr(C)] #[derive(Default)] pub struct SYSTEMTIME { pub year: u16, pub month: u16, pub weekday: u16, pub day: u16, pub hour: u16, pub minute: u16, pub second: u16, pub ms: u16 }

#[link(name = "user32")] extern "system" {
    fn RegisterClassExW(c: *const WNDCLASS) -> u16; fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: H, menu: H, inst: H, p: *const c_void) -> H;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize; fn PeekMessageW(m: *mut MSG, h: H, a: u32, b: u32, r: u32) -> i32; fn TranslateMessage(m: *const MSG) -> i32; fn DispatchMessageW(m: *const MSG) -> isize;
    fn ShowWindow(h: H, c: i32) -> i32; fn GetClientRect(h: H, r: *mut RECT) -> i32; fn SetWindowTextW(h: H, t: *const u16) -> i32; fn SetCapture(h: H) -> H; fn ReleaseCapture() -> i32; fn LoadCursorW(i: H, n: *const u16) -> H; fn GetDC(h: H) -> H;
    fn CreateMenu() -> H; fn CreatePopupMenu() -> H; fn AppendMenuW(m: H, f: u32, id: usize, t: *const u16) -> i32; fn SetMenu(h: H, m: H) -> i32; fn CheckMenuItem(m: H, id: u32, f: u32) -> u32;
    fn MessageBoxW(h: H, t: *const u16, c: *const u16, k: u32) -> i32; fn SetProcessDpiAwarenessContext(c: isize) -> i32; fn GetWindowLongPtrW(h: H, i: i32) -> isize; fn SetWindowLongPtrW(h: H, i: i32, v: isize) -> isize;
    fn GetWindowPlacement(h: H, p: *mut PLACEMENT) -> i32; fn SetWindowPlacement(h: H, p: *const PLACEMENT) -> i32; fn MonitorFromWindow(h: H, f: u32) -> H; fn GetMonitorInfoW(m: H, i: *mut MONITORINFO) -> i32;
    fn SetWindowPos(h: H, a: H, x: i32, y: i32, w: i32, z: i32, f: u32) -> i32;
}
#[link(name = "gdi32")] extern "system" {
    fn ChoosePixelFormat(d: H, p: *const PFD) -> i32; fn SetPixelFormat(d: H, f: i32, p: *const PFD) -> i32; fn SwapBuffers(d: H) -> i32; fn CreateCompatibleDC(d: H) -> H; fn DeleteDC(d: H) -> i32; fn SelectObject(d: H, o: H) -> H; fn DeleteObject(o: H) -> i32;
    fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, n: *const u16) -> H; fn GetGlyphOutlineW(d: H, c: u32, f: u32, m: *mut GLYPHMETRICS, n: u32, b: *mut c_void, t: *const [i32; 4]) -> u32;
}
#[link(name = "opengl32")] extern "system" { fn wglCreateContext(d: H) -> H; fn wglMakeCurrent(d: H, c: H) -> i32; fn wglDeleteContext(c: H) -> i32; fn wglGetProcAddress(n: *const c_char) -> *const c_void; }
#[link(name = "kernel32")] extern "system" { fn GetModuleHandleW(n: *const u16) -> H; fn GetProcAddress(m: H, n: *const c_char) -> *const c_void; fn GetLocalTime(t: *mut SYSTEMTIME); }

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn now() -> SYSTEMTIME { let mut t = SYSTEMTIME::default(); unsafe { GetLocalTime(&mut t) }; t }

/// Keys by their place on the keyboard (scan code, +256: extended), so other layouts work the same
pub mod key {
    pub const W: u16 = 0x11; pub const A: u16 = 0x1E; pub const S: u16 = 0x1F; pub const D: u16 = 0x20; pub const C: u16 = 0x2E; pub const R: u16 = 0x13; pub const T: u16 = 0x14; pub const N: u16 = 0x31; pub const H: u16 = 0x23;
    pub const SPACE: u16 = 0x39; pub const TAB: u16 = 0x0F; pub const TILDE: u16 = 0x29; pub const F11: u16 = 0x57; pub const ESC: u16 = 0x01; pub const UP: u16 = 0x148; pub const DOWN: u16 = 0x150; pub const LEFT: u16 = 0x14B; pub const RIGHT: u16 = 0x14D;
}
pub enum Event { Down(u16), Up(u16), Lost, Grab(bool), Move(i32, i32), Menu(u32), Close }

thread_local! { static EVENTS: RefCell<(Vec<Event>, (i32, i32), bool)> = const { RefCell::new((Vec::new(), (0, 0), false)) }; } // queue, mouse, is it held
unsafe extern "system" fn proc_(h: H, m: u32, w: usize, l: isize) -> isize {
    let code = || ((l >> 16 & 0xFF) | (l >> 24 & 1) << 8) as u16; let at = ((l & 0xFFFF) as i16 as i32, (l >> 16 & 0xFFFF) as i16 as i32);
    let push = |e| EVENTS.with_borrow_mut(|q| q.0.push(e));
    match m {
        0x100 | 0x104 => { if l >> 30 & 1 == 0 { push(Event::Down(code())); } if m == 0x100 { return 0; } } // WM_(SYS)KEYDOWN, the repeated ones left out
        0x101 | 0x105 => { push(Event::Up(code())); if m == 0x101 { return 0; } }
        0x201 => { SetCapture(h); EVENTS.with_borrow_mut(|q| { q.1 = at; q.2 = true; q.0.push(Event::Grab(true)); }); return 0; }
        0x202 => { ReleaseCapture(); return 0; }
        0x215 => EVENTS.with_borrow_mut(|q| if q.2 { q.2 = false; q.0.push(Event::Grab(false)); }), // WM_CAPTURECHANGED
        0x200 => EVENTS.with_borrow_mut(|q| if q.2 { q.0.push(Event::Move(at.0 - q.1.0, at.1 - q.1.1)); q.1 = at; }),
        0x008 | 0x211 => push(Event::Lost), // WM_KILLFOCUS, WM_ENTERMENULOOP
        0x111 if l == 0 => { push(Event::Menu(w as u32 & 0xFFFF)); return 0; }
        0x112 if w & 0xFFF0 == 0xF100 && l == 0 => return 0, // Alt alone does not open the menu
        0x014 => return 1, // WM_ERASEBKGND
        0x010 => { push(Event::Close); return 0; }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}

pub struct Window { h: H, dc: H, menu: H, shown: bool, before: Option<(isize, PLACEMENT)> }
impl Window {
    /// The window appears only after `show`
    pub fn new(title: &str) -> Result<Window, String> {
        // SAFETY: ordinary Win32 calls; every pointer lives until the end of the call it is passed to
        unsafe {
            SetProcessDpiAwarenessContext(-4); // real pixels on every monitor
            let (inst, class, title) = (GetModuleHandleW(null()), wide("dsf"), wide(title));
            let c = WNDCLASS { size: size_of::<WNDCLASS>() as u32, style: 0x20, proc_, a: 0, b: 0, instance: inst, icon: null_mut(), cursor: LoadCursorW(null_mut(), 32512 as *const u16), back: null_mut(), menu: null(), name: class.as_ptr(), small: null_mut() };
            RegisterClassExW(&c);
            let h = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), 0x02CF0000, i32::MIN, i32::MIN, 1600, 900, null_mut(), null_mut(), inst, null()); // overlapped window at the default place
            if h.is_null() { return Err("Cannot open a window".into()); }
            let dc = GetDC(h);
            let p = PFD { size: size_of::<PFD>() as u16, version: 1, flags: 4 | 32 | 1, kind: 0, colour: 32, c: [0; 6], alpha: 8, d: [0; 6], depth: 0, stencil: 0, aux: 0, layer: 0, reserved: 0, masks: [0; 3] };
            if SetPixelFormat(dc, ChoosePixelFormat(dc, &p), &p) == 0 { return Err("No OpenGL on this graphics card".into()); }
            let old = wglCreateContext(dc); wglMakeCurrent(dc, old);
            let create = wglGetProcAddress(c"wglCreateContextAttribsARB".as_ptr()); if create.is_null() { return Err("The graphics driver has no OpenGL 3.3".into()); }
            let create: unsafe extern "system" fn(H, H, *const i32) -> H = std::mem::transmute(create);
            let ctx = create(dc, null_mut(), [0x2091, 3, 0x2092, 3, 0x9126, 1, 0].as_ptr()); // version 3.3, core profile
            if ctx.is_null() { return Err("The graphics driver has no OpenGL 3.3".into()); }
            wglMakeCurrent(dc, ctx); wglDeleteContext(old);
            let lib = GetModuleHandleW(wide("opengl32.dll").as_ptr());
            gl::load(&|n| { let n = CString::new(n).unwrap(); let f = wglGetProcAddress(n.as_ptr()); if (f as isize) > 3 { f } else { GetProcAddress(lib, n.as_ptr()) } })?;
            Ok(Window { h, dc, menu: null_mut(), shown: true, before: None })
        }
    }
    pub fn vsync(&self, on: bool) { unsafe { let f = wglGetProcAddress(c"wglSwapIntervalEXT".as_ptr()); if !f.is_null() { std::mem::transmute::<*const c_void, unsafe extern "system" fn(i32) -> i32>(f)(on as i32); } } }
    pub fn show(&self) { unsafe { ShowWindow(self.h, 3); } } // maximised
    pub fn size(&self) -> (i32, i32) { let mut r = RECT::default(); unsafe { GetClientRect(self.h, &mut r) }; (r.r, r.b) }
    pub fn swap(&self) { unsafe { SwapBuffers(self.dc); } }
    pub fn title(&self, t: &str) { unsafe { SetWindowTextW(self.h, wide(t).as_ptr()); } }
    pub fn say(&self, title: &str, text: &str) { unsafe { MessageBoxW(self.h, wide(text).as_ptr(), wide(title).as_ptr(), 0x40); } }
    pub fn events(&self) -> Vec<Event> {
        unsafe { let mut m: MSG = std::mem::zeroed(); while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 { TranslateMessage(&m); DispatchMessageW(&m); } }
        EVENTS.with_borrow_mut(|q| std::mem::take(&mut q.0))
    }
    /// Menus with their items; id 0 is a line
    pub fn menu(&mut self, menus: &[(&str, Vec<(u32, String)>)]) {
        unsafe {
            self.menu = CreateMenu();
            for (name, items) in menus {
                let m = CreatePopupMenu(); for (id, t) in items { AppendMenuW(m, if *id == 0 { 0x800 } else { 0 }, *id as usize, wide(t).as_ptr()); }
                AppendMenuW(self.menu, 0x10, m as usize, wide(name).as_ptr());
            }
            SetMenu(self.h, self.menu);
        }
    }
    pub fn tick(&self, id: u32, on: bool) { unsafe { CheckMenuItem(self.menu, id, if on { 8 } else { 0 }); } }
    fn bar(&self) { unsafe { SetMenu(self.h, if self.shown && self.before.is_none() { self.menu } else { null_mut() }); } }
    pub fn toggle_menu(&mut self) { self.shown = !self.shown; self.bar(); }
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
        self.bar();
    }
}
pub fn complain(text: &str) { unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("Driver: San Francisco rebase").as_ptr(), 0x10); } }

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
