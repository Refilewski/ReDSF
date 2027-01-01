//! The side of Windows: Win32 straight from its libraries.
#![allow(non_snake_case, clippy::upper_case_acronyms)]
use super::{Reach, Time};
use std::{ffi::{c_char, c_void, CStr, OsStr}, fs::File, io, os::windows::{ffi::OsStrExt, process::CommandExt}, path::{Path, PathBuf}, process::Command, ptr::{null, null_mut}};

type H = *mut c_void;
#[repr(C)] #[derive(Default, Clone, Copy)] struct RECT { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct MONITORINFO { size: u32, all: RECT, work: RECT, flags: u32, /* MONITORINFOEXW */ name: [u16; 32] }
/// DISPLAY_DEVICEW
#[repr(C)] struct DEVICE { size: u32, name: [u16; 32], text: [u16; 128], flags: u32, id: [u16; 128], key: [u16; 128] }
/// DEVMODEW, 220 bytes; only the part about a screen is named
#[repr(C)] #[derive(Clone, Copy)] struct DEVMODE { name: [u16; 32], spec: u16, driver: u16, size: u16, extra: u16, fields: u32, a: [u32; 4], b: [i16; 5], form: [u16; 32], log: u16, bits: u32, w: u32, h: u32, flags: u32, rate: u32, c: [u32; 8] }
#[repr(C)] #[derive(Default)] struct GLYPHMETRICS { w: u32, h: u32, x: i32, y: i32, step: i16, stepy: i16 }

#[link(name = "user32")] extern "system" {
    fn GetDC(h: H) -> H; fn ReleaseDC(h: H, d: H) -> i32; fn SetClassLongPtrW(h: H, i: i32, v: isize) -> usize; fn MonitorFromWindow(h: H, f: u32) -> H; fn GetMonitorInfoW(m: H, i: *mut MONITORINFO) -> i32;
    fn SetWindowPos(h: H, a: H, x: i32, y: i32, w: i32, z: i32, f: u32) -> i32; fn GetForegroundWindow() -> H; fn GetCursorPos(p: *mut [i32; 2]) -> i32; fn ScreenToClient(h: H, p: *mut [i32; 2]) -> i32; fn GetAsyncKeyState(k: i32) -> i16; fn GetSystemMetrics(i: i32) -> i32;
    fn EnumDisplayDevicesW(of: *const u16, i: u32, d: *mut DEVICE, f: u32) -> i32; fn EnumDisplaySettingsW(name: *const u16, i: u32, m: *mut DEVMODE) -> i32; fn ChangeDisplaySettingsExW(name: *const u16, m: *const DEVMODE, h: H, f: u32, p: *mut c_void) -> i32;
}
#[link(name = "gdi32", kind = "raw-dylib")] extern "system" {
    fn CreateCompatibleDC(d: H) -> H; fn DeleteDC(d: H) -> i32; fn SelectObject(d: H, o: H) -> H; fn DeleteObject(o: H) -> i32; fn GetStockObject(i: i32) -> H; fn GdiFlush() -> i32; fn SetDIBitsToDevice(d: H, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, from: u32, rows: u32, px: *const c_void, head: *const [u32; 10], kind: u32) -> i32;
    fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, n: *const u16) -> H; fn GetGlyphOutlineW(d: H, c: u32, f: u32, m: *mut GLYPHMETRICS, n: u32, b: *mut c_void, t: *const [i32; 4]) -> u32;
}
#[link(name = "kernel32")] extern "system" { fn GetModuleHandleW(n: *const u16) -> H; fn GetProcAddress(m: H, n: *const c_char) -> *const c_void; fn LoadLibraryW(n: *const u16) -> H; fn LoadLibraryExW(n: *const u16, none: H, how: u32) -> H; fn GetLocalTime(t: *mut [u16; 8]); fn GetCurrentProcess() -> H; fn DuplicateHandle(from: H, h: H, to: H, out: *mut H, access: u32, inherit: i32, how: u32) -> i32; fn CloseHandle(h: H) -> i32; fn TerminateProcess(p: H, code: u32) -> i32; }

/// Until the card has drawn the first picture Windows fills the window itself: white, unless its class has a colour (GCLP_HBRBACKGROUND, BLACK_BRUSH)
pub fn dark(window: isize) { unsafe { SetClassLongPtrW(window as H, -10, GetStockObject(4) as isize); } }
/// Draws in the window without the graphics card: it stays until the card shows its first picture
pub fn first(window: isize, p: &crate::png::Image) { let px: Vec<u8> = p.px.chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], 0]).collect(); let (w, h) = (p.w as u32, p.h as u32); let head = [40, w, (h as i32).wrapping_neg() as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0]; unsafe { let d = GetDC(window as H); let n = SetDIBitsToDevice(d, 0, 0, w, h, 0, 0, 0, h, px.as_ptr().cast(), &head, 0); if n == 0 { crate::log!("the first picture: Windows did not draw it, {}", io::Error::last_os_error()); } ReleaseDC(window as H, d); GdiFlush(); } }
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn now() -> Time { let mut t = [0; 8]; unsafe { GetLocalTime(&mut t) }; let [year, month, _, day, hour, minute, second, ms] = t; Time { year, month, day, hour, minute, second, ms } }

pub(super) const VULKAN: &[&str] = &["vulkan-1.dll"]; pub(super) const SDL: &[&str] = &["SDL3.dll"]; pub(super) const SDL_OF_SYSTEM: bool = false;
pub(super) fn load(name: &OsStr, from: Reach) -> H {
    let w: Vec<u16> = name.encode_wide().chain([0]).collect(); unsafe { match from { Reach::Any => LoadLibraryW(w.as_ptr()), Reach::System => LoadLibraryExW(w.as_ptr(), null_mut(), 0x800), Reach::Beside => LoadLibraryExW(w.as_ptr(), null_mut(), 0x1100) } }
}
pub(super) fn find(l: H, name: &CStr) -> *const c_void { unsafe { GetProcAddress(l, name.as_ptr()) } }
/// The names of the graphics cards, each once. One card stands there once for every screen it could have
pub(super) fn cards() -> Vec<String> {
    let mut all: Vec<String> = vec![]; for i in 0..64 { let mut d: DEVICE = unsafe { std::mem::zeroed() }; d.size = size_of::<DEVICE>() as u32; if unsafe { EnumDisplayDevicesW(null(), i, &mut d, 0) } == 0 { break; } let t = String::from_utf16_lossy(&d.text[..d.text.iter().position(|c| *c == 0).unwrap_or(128)]); if !t.trim().is_empty() && !all.contains(&t) { all.push(t); } } all
}
/// Wine says so itself
pub(super) fn wine() -> bool { unsafe { let m = GetModuleHandleW(wide("ntdll.dll").as_ptr()); !m.is_null() && !GetProcAddress(m, c"wine_get_version".as_ptr()).is_null() } }

/// A program without a console window of its own
pub fn quiet(c: &mut Command) -> &mut Command { c.creation_flags(0x0800_0000) }
/// A handle of this program that a program started by it can use, with these rights and no more
pub fn myself(rights: u32) -> usize { unsafe { let mut h = null_mut(); let me = GetCurrentProcess(); DuplicateHandle(me, me, me, &mut h, rights, 1, 0); h as usize } }
// SAFETY: Windows only looks the handle up and never reads what it points to; a wrong one is refused
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn close(handle: *mut c_void) { unsafe { CloseHandle(handle); } }
/// Ends the program here and now, without tidying up
pub fn end(code: u32) -> ! { unsafe { TerminateProcess(GetCurrentProcess(), code); } std::process::abort() }
pub fn read_at(f: &File, to: &mut [u8], at: u64) -> io::Result<usize> { std::os::windows::fs::FileExt::seek_read(f, to, at) }
/// The other end of a named pipe
pub fn pipe(name: &str) -> io::Result<File> { File::options().read(true).write(true).open(format!(r"\\.\pipe\{name}")) }
/// Windows does not care about large and small letters
pub fn real(p: &Path) -> PathBuf { p.to_path_buf() }
/// Where shops keep their games: the folder of Steam, and folders with a folder for every game
pub fn shops() -> (Vec<PathBuf>, Vec<PathBuf>) { let Some(d) = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from) else { return (vec![], vec![]) }; (vec![d.join("Steam")], vec![d.join("Ubisoft/Ubisoft Game Launcher/games")]) }

// ---- the screen in another resolution. Not through winit: it ends the program when the screen refuses
// modes of the screen: the usual flags of wingdi.h
const NOW: u32 = u32::MAX; const DESKTOP: u32 = u32::MAX - 1; const PELS: u32 = 0x40000 | 0x80000 | 0x100000 | 0x400000;
unsafe fn mode(name: &[u16; 32], i: u32) -> Option<DEVMODE> { let mut m: DEVMODE = std::mem::zeroed(); m.size = size_of::<DEVMODE>() as u16; (EnumDisplaySettingsW(name.as_ptr(), i, &mut m) != 0).then_some(m) }
/// The mode of the screen with this size: at the pace the desktop has, else the fastest
unsafe fn fitting(name: &[u16; 32], size: (i32, i32)) -> Option<DEVMODE> { let d = mode(name, DESKTOP)?; let mut m = (0..).map_while(|i| mode(name, i)).filter(|m| (m.w as i32, m.h as i32) == size && m.bits == d.bits).max_by_key(|m| (m.rate == d.rate, m.rate))?; m.fields = PELS; Some(m) }

unsafe fn monitor(h: H) -> MONITORINFO { let mut i: MONITORINFO = std::mem::zeroed(); i.size = size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromWindow(h, 2), &mut i); i }
/// Which screen was switched, to what, and is it switched now
#[derive(Default)] pub struct Screen(Option<([u16; 32], DEVMODE, bool)>);
impl Screen {
    /// The size of the desktop on the window's screen, and what else the screen can show, the largest first
    pub fn modes(h: isize) -> ((i32, i32), Vec<(i32, i32)>) {
        unsafe {
            let i = monitor(h as H); let Some(d) = mode(&i.name, DESKTOP).or(mode(&i.name, NOW)) else { return ((i.all.r - i.all.l, i.all.b - i.all.t), vec![]) };
            ((d.w as i32, d.h as i32), (0..).map_while(|k| mode(&i.name, k)).filter(|m| m.bits == d.bits).map(|m| (m.w as i32, m.h as i32)).collect())
        }
    }
    /// The part of the window's screen that is free of the taskbar: left, top, width, height
    pub fn free(h: isize) -> [i32; 4] { let r = unsafe { monitor(h as H) }.work; [r.l, r.t, r.r - r.l, r.b - r.t] }
    /// false: the screen refused
    pub fn take(&mut self, h: isize, size: (i32, i32)) -> bool { unsafe { let name = monitor(h as H).name; match fitting(&name, size) { Some(m) if ChangeDisplaySettingsExW(name.as_ptr(), &m, null_mut(), 4, null_mut()) == 0 => { self.0 = Some((name, m, true)); true } _ => false } } }
    /// The desktop in its own resolution again
    pub fn give_back(&mut self) { if let Some((name, _, on)) = &mut self.0 { if std::mem::take(on) { unsafe { ChangeDisplaySettingsExW(name.as_ptr(), null(), null_mut(), 0, null_mut()); } } } }
    pub fn forget(&mut self) { self.give_back(); self.0 = None; }
    /// The window over the whole of its screen, also when that has just become larger or smaller
    pub fn cover(h: isize) { unsafe { let r = monitor(h as H).all; SetWindowPos(h as H, null_mut(), r.l, r.t, r.r - r.l, r.b - r.t, 0x20); } }
    /// Another program came to the front while the screen has the resolution of the game: the desktop gets its own back, and the game takes it again later. true: the window has to be made small
    pub fn lend(&mut self, h: isize) -> bool {
        let Some((name, m, on)) = self.0 else { return false }; let front = unsafe { GetForegroundWindow() } == h as H; if front == on { return false; }
        if front { self.0 = Some((name, m, true)); unsafe { ChangeDisplaySettingsExW(name.as_ptr(), &m, null_mut(), 4, null_mut()); } Screen::cover(h); false } else { self.give_back(); true }
    }
}
/// Windows gives the resolution back by itself when a program ends, also after a crash; this does it at once
impl Drop for Screen { fn drop(&mut self) { self.give_back(); } }

/// Where the mouse is in a window now, and is its first button down. From any thread; None: the window is not in front
pub fn pointer(window: isize) -> Option<((i32, i32), bool)> { unsafe { let h = window as H; let mut p = [0; 2]; if h.is_null() || GetForegroundWindow() != h || GetCursorPos(&mut p) == 0 || ScreenToClient(h, &mut p) == 0 { return None; } let swapped = GetSystemMetrics(23) != 0; Some(((p[0], p[1]), GetAsyncKeyState(1 + swapped as i32) < 0)) } }
/// Gives up the rights of an administrator, for this program only: the Vulkan loader does not look for the checking layer in a program that has them
pub fn modest() { unsafe {
    let lib = LoadLibraryW(wide("advapi32.dll").as_ptr()); let (open, set) = (GetProcAddress(lib, c"OpenProcessToken".as_ptr()), GetProcAddress(lib, c"SetTokenInformation".as_ptr())); if open.is_null() || set.is_null() { return; }
    let open: unsafe extern "system" fn(H, u32, *mut H) -> i32 = std::mem::transmute(open); let set: unsafe extern "system" fn(H, u32, *const c_void, u32) -> i32 = std::mem::transmute(set);
    let sid: [u8; 12] = [1, 1, 0, 0, 0, 0, 0, 16, 0, 0x20, 0, 0]; #[repr(C)] struct Label { sid: *const u8, attributes: u32 } let (mut token, label) = (null_mut(), Label { sid: sid.as_ptr(), attributes: 0x20 }); // S-1-16-8192: the ordinary level
    if open(-1isize as H, 0x88, &mut token) != 0 { set(token, 25, (&raw const label).cast(), 28); }
} }

/// Files of fonts, for the test of font.rs
pub fn fonts() -> Vec<PathBuf> { vec![r"C:\Windows\Fonts\arialbd.ttf".into()] }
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

#[cfg(test)] mod tests {
    use super::*;
    /// The screens of this computer say what they can show and take each of it (only asked, nothing is switched)
    #[test] fn what_the_screen_takes() {
        assert_eq!((size_of::<DEVMODE>(), size_of::<MONITORINFO>()), (220, 104));
        unsafe { let mut i: MONITORINFO = std::mem::zeroed(); i.size = size_of::<MONITORINFO>() as u32; if GetMonitorInfoW(MonitorFromWindow(null_mut(), 1), &mut i) == 0 { return; } let mut all: Vec<_> = (0..).map_while(|k| mode(&i.name, k)).map(|m| (m.w as i32, m.h as i32)).collect(); all.sort(); all.dedup(); for s in all { if let Some(m) = fitting(&i.name, s) { assert_eq!(ChangeDisplaySettingsExW(i.name.as_ptr(), &m, null_mut(), 2, null_mut()), 0, "{s:?}"); println!("{}x{} at {} Hz", m.w, m.h, m.rate); } } }
    }
    /// Our own reader of font files, for the other systems, against Windows
    #[test] fn our_letters_are_those_of_windows() {
        let Ok(b) = std::fs::read(r"C:\Windows\Fonts\arialbd.ttf") else { println!("no Arial here"); return }; let f = crate::font::Font::read(b).unwrap();
        for c in ['A', 'B', 'g', '8', '%', ' ', 'É', '\u{17c}'] { let ((a, s), (b, t)) = (letter("Arial", 700, c), f.letter(c).unwrap()); assert!((s - t).abs() < 0.002, "{c}: {s} {t}"); assert_eq!(a.len(), b.len(), "{c}");
            let area = |l: &[Vec<(f64, f64)>]| l.iter().map(|l| (0..l.len()).map(|i| { let (p, q) = (l[i], l[(i + 1) % l.len()]); p.0 * q.1 - q.0 * p.1 }).sum::<f64>() / 2.).sum::<f64>(); assert!((area(&a) - area(&b)).abs() < 0.002, "{c}: {} {}", area(&a), area(&b)); }
    }
}
