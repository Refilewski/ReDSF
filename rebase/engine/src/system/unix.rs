//! The side of Linux, macOS and Android: the C library.
use super::{Reach, Time};
use std::{ffi::{c_char, c_int, c_void, CStr, CString, OsStr}, fs::File, io, os::unix::{ffi::OsStrExt, fs::FileExt, net::UnixStream}, path::{Path, PathBuf}, process::Command, sync::OnceLock, time::{SystemTime, UNIX_EPOCH}};

const MAC: bool = cfg!(target_os = "macos");
/// struct tm of glibc, musl and macOS, all 64-bit
#[repr(C)] struct Tm { sec: c_int, min: c_int, hour: c_int, day: c_int, month: c_int, year: c_int, weekday: c_int, of_year: c_int, summer: c_int, off: i64, zone: *const c_char }
extern "C" { fn dlopen(n: *const c_char, how: c_int) -> *mut c_void; fn dlsym(l: *mut c_void, n: *const c_char) -> *mut c_void; fn localtime_r(t: *const i64, to: *mut Tm) -> *mut Tm; fn _exit(code: c_int) -> !; }

pub fn now() -> Time {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default(); let mut m: Tm = unsafe { std::mem::zeroed() }; unsafe { localtime_r(&(t.as_secs() as i64), &mut m); }
    Time { year: (m.year + 1900) as u16, month: m.month as u16 + 1, day: m.day as u16, hour: m.hour as u16, minute: m.min as u16, second: m.sec as u16, ms: t.subsec_millis() as u16 }
}

// On a Mac Vulkan is a library that translates it into Metal; a Vulkan SDK puts it in /usr/local/lib, Homebrew in /opt/homebrew/lib
pub(super) const VULKAN: &[&str] = if MAC { &["libvulkan.1.dylib", "/usr/local/lib/libvulkan.1.dylib", "/opt/homebrew/lib/libvulkan.1.dylib", "libMoltenVK.dylib", "/usr/local/lib/libMoltenVK.dylib", "/opt/homebrew/lib/libMoltenVK.dylib"] } else { &["libvulkan.so.1", "libvulkan.so"] };
pub(super) const SDL: &[&str] = if MAC { &["libSDL3.0.dylib", "/opt/homebrew/lib/libSDL3.0.dylib", "/usr/local/lib/libSDL3.0.dylib"] } else { &["libSDL3.so.0"] }; pub(super) const SDL_OF_SYSTEM: bool = true;
pub(super) fn load(name: &OsStr, _: Reach) -> *mut c_void { let Ok(n) = CString::new(name.as_bytes()) else { return std::ptr::null_mut() }; unsafe { dlopen(n.as_ptr(), 2) } } // RTLD_NOW
pub(super) fn find(l: *mut c_void, name: &CStr) -> *const c_void { unsafe { dlsym(l, name.as_ptr()) } }
pub(super) fn wine() -> bool { false }

/// Nothing to hide here: programs open no window of their own
pub fn quiet(c: &mut Command) -> &mut Command { c }
// handles are a thing of Windows, and so are the programs that would get them
pub fn myself(_: u32) -> usize { 0 }
pub fn close(_: *mut c_void) {}
/// Ends the program here and now, without tidying up
pub fn end(code: u32) -> ! { unsafe { _exit(code as c_int) } }
/// Only Windows needs it
pub fn modest() {}
/// Only Windows answers this for a thread that does not own the window
pub fn pointer(_: isize) -> Option<((i32, i32), bool)> { None }
pub fn read_at(f: &File, to: &mut [u8], at: u64) -> io::Result<usize> { f.read_at(to, at) }
/// The other end of a socket in the folder for such things. Discord from Flatpak or Snap has a folder of its own in there
pub fn pipe(name: &str) -> io::Result<File> {
    let d = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"].iter().find_map(std::env::var_os).map_or("/tmp".into(), PathBuf::from);
    let mut r = Err(io::ErrorKind::NotFound.into()); for sub in ["", "app/com.discordapp.Discord", "snap.discord"] { r = UnixStream::connect(d.join(sub).join(name)); if r.is_ok() { break; } } Ok(File::from(std::os::fd::OwnedFd::from(r?)))
}
/// The same path with the letters it has on the disk: the game was made for Windows, where large and small ones are the same
pub fn real(p: &Path) -> PathBuf {
    if p.exists() { return p.to_path_buf(); } let (Some(dir), Some(name)) = (p.parent().filter(|d| !d.as_os_str().is_empty()), p.file_name()) else { return p.to_path_buf() };
    let dir = real(dir); let name = name.to_string_lossy().to_lowercase(); std::fs::read_dir(&dir).into_iter().flatten().flatten().find(|e| e.file_name().to_string_lossy().to_lowercase() == name).map_or_else(|| dir.join(p.file_name().unwrap()), |e| e.path())
}
/// Where shops keep their games: folders of Steam, and folders with a folder for every game
pub fn shops() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let Some(h) = std::env::var_os("HOME").map(PathBuf::from) else { return (vec![], vec![]) };
    (["Library/Application Support/Steam", ".steam/steam", ".local/share/Steam", ".var/app/com.valvesoftware.Steam/.local/share/Steam", "snap/steam/common/.local/share/Steam"].map(|d| h.join(d)).to_vec(), ["Games", ".wine/drive_c/Program Files (x86)/Ubisoft/Ubisoft Game Launcher/games"].map(|d| h.join(d)).to_vec())
}

// ---- letters
/// Files of fonts, the ones most like Arial first, thick ones before thin ones
pub fn fonts() -> Vec<PathBuf> {
    static ALL: OnceLock<Vec<PathBuf>> = OnceLock::new(); ALL.get_or_init(|| {
        let mut all = vec![]; let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default(); let mut dirs: Vec<(PathBuf, u32)> = if MAC { vec![("/System/Library/Fonts/Supplemental".into(), 0), ("/Library/Fonts".into(), 0)] } else { vec![("/usr/share/fonts".into(), 0), ("/usr/local/share/fonts".into(), 0), ("/run/host/fonts".into(), 0), ("/system/fonts".into(), 0), (home.join(".local/share/fonts"), 0), (home.join(".fonts"), 0)] };
        while let Some((d, deep)) = dirs.pop() { for p in std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()) { if p.is_dir() { if deep < 6 { dirs.push((p, deep + 1)); } } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ttf")) { all.push(p); } } }
        let rank = |p: &PathBuf| { let n: String = p.file_stem().unwrap_or_default().to_string_lossy().to_lowercase().replace([' ', '_', '-'], ""); let kind = ["arial", "liberationsans", "arimo", "helvetica", "nimbussans", "dejavusans", "notosans", "roboto", "sourcesanspro", "ubuntu", "cantarell"].iter().position(|k| n.strip_prefix(k).is_some_and(|r| matches!(r, "" | "bold" | "bd" | "regular" | "b" | "r"))).unwrap_or(99); (kind, !(n.ends_with("bold") || n.ends_with("bd")), n) }; all.sort_by_cached_key(rank); all
    }).clone()
}
/// Outline of a letter in units of the font size, y down, and the step to the next letter. Without any font: nothing, and a usual step
pub fn letter(_: &str, weight: i32, c: char) -> (Vec<Vec<(f64, f64)>>, f64) {
    static TWO: OnceLock<[Option<crate::font::Font>; 2]> = OnceLock::new();
    let two = TWO.get_or_init(|| { let bold = |p: &PathBuf| { let n = p.file_stem().unwrap_or_default().to_string_lossy().to_lowercase(); n.ends_with("bold") || n.ends_with("bd") }; [false, true].map(|b| { let all = fonts(); let f = all.iter().filter(|p| bold(p) == b).chain(all.iter()).take(40).find_map(|p| crate::font::Font::read(std::fs::read(p).ok()?).ok().filter(|f| f.letter('A').is_some())); if f.is_none() { crate::log!("no TrueType font was found: some words are missing on the screen"); } f }) });
    two[(weight >= 600) as usize].as_ref().and_then(|f| f.letter(c)).unwrap_or((vec![], 0.5))
}

/// The layer of Metal that Vulkan draws into, put into a view of AppKit. Through the runtime of Objective-C, as in its public headers
/// The modes of a screen in the order winit has them (the same question to the system): their size in pixels, and whether the system lets a program set them
#[cfg(target_os = "macos")] pub fn modes(display: u32) -> Vec<((u32, u32), bool)> {
    #[link(name = "CoreGraphics", kind = "framework")] unsafe extern "C" { fn CGDisplayCopyAllDisplayModes(display: u32, options: *const c_void) -> *const c_void; fn CGDisplayModeGetPixelWidth(mode: *const c_void) -> usize; fn CGDisplayModeGetPixelHeight(mode: *const c_void) -> usize; fn CGDisplayModeIsUsableForDesktopGUI(mode: *const c_void) -> bool; }
    #[link(name = "CoreFoundation", kind = "framework")] unsafe extern "C" { fn CFArrayGetCount(all: *const c_void) -> isize; fn CFArrayGetValueAtIndex(all: *const c_void, i: isize) -> *const c_void; fn CFRelease(what: *const c_void); }
    unsafe {
        let all = CGDisplayCopyAllDisplayModes(display, std::ptr::null()); if all.is_null() { return vec![]; }
        let r = (0..CFArrayGetCount(all)).map(|i| { let m = CFArrayGetValueAtIndex(all, i); ((CGDisplayModeGetPixelWidth(m) as u32, CGDisplayModeGetPixelHeight(m) as u32), CGDisplayModeIsUsableForDesktopGUI(m)) }).collect(); CFRelease(all); r
    }
}
#[cfg(target_os = "macos")] pub fn metal(view: *mut c_void, scale: f64) -> *mut c_void {
    type Id = *mut c_void; #[link(name = "QuartzCore", kind = "framework")] extern "C" {} #[link(name = "objc")] extern "C" { fn objc_getClass(n: *const c_char) -> Id; fn sel_registerName(n: *const c_char) -> Id; fn objc_msgSend(); }
    // SAFETY: the signatures are those of +[CALayer layer], -[CALayer setContentsScale:], -[NSView setLayer:] and -[NSView setWantsLayer:]; called on the main thread, where the window lives
    unsafe {
        let send = objc_msgSend as unsafe extern "C" fn(); let make: unsafe extern "C" fn(Id, Id) -> Id = std::mem::transmute(send); let give: unsafe extern "C" fn(Id, Id, Id) = std::mem::transmute(send); let size: unsafe extern "C" fn(Id, Id, f64) = std::mem::transmute(send); let yes: unsafe extern "C" fn(Id, Id, i8) = std::mem::transmute(send);
        let class = objc_getClass(c"CAMetalLayer".as_ptr()); if class.is_null() { return std::ptr::null_mut(); } let layer = make(class, sel_registerName(c"layer".as_ptr())); size(layer, sel_registerName(c"setContentsScale:".as_ptr()), scale); give(view, sel_registerName(c"setLayer:".as_ptr()), layer); yes(view, sel_registerName(c"setWantsLayer:".as_ptr()), 1); layer
    }
}
