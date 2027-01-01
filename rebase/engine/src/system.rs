//! Everything the engine asks of the system itself: libraries, questions, folders, letters, the time. One side for Windows (system/windows.rs), one for Linux and macOS (system/unix.rs); the rest of the engine does not know where it runs.
//! The window, keys and mouse are in win.rs, through winit. What only a phone has is in system/android.rs; for the rest it counts as Linux.
use std::{ffi::{c_void, CStr, OsStr}, path::{Path, PathBuf}};
#[cfg(windows)] #[path = "system/windows.rs"] mod own;
#[cfg(unix)] #[path = "system/unix.rs"] mod own;
#[cfg(target_os = "android")] #[path = "system/android.rs"] pub mod phone;
pub use own::*;

/// The time on the clock of this place
#[derive(Default, Clone, Copy, Debug)] pub struct Time { pub year: u16, pub month: u16, pub day: u16, pub hour: u16, pub minute: u16, pub second: u16, pub ms: u16 }

/// Which files a library may bring along. System: only from the folder of the system itself; Beside: from its own folder too; Any: wherever the system looks
#[derive(Clone, Copy, PartialEq)] pub enum Reach { System, Beside, Any }
/// A library loaded while running. It stays until the program ends
#[derive(Clone, Copy)] pub struct Library(pub(crate) *mut c_void);
// SAFETY: only an address, never freed
unsafe impl Send for Library {} unsafe impl Sync for Library {}
impl Library {
    pub fn open(name: &OsStr, from: Reach) -> Result<Library, String> { let l = own::load(name, from); if l.is_null() { Err(format!("{} does not load", name.to_string_lossy())) } else { Ok(Library(l)) } }
    /// Null when there is no such function
    pub fn get(&self, name: &CStr) -> *const c_void { own::find(self.0, name) }
}

/// Where the program is. On a phone: a name in the folder of the app, because there is no exe
pub fn program() -> std::io::Result<PathBuf> { #[cfg(target_os = "android")] { Ok(phone::home().join("ReDSF")) } #[cfg(not(target_os = "android"))] { std::env::current_exe() } }
/// Is it played with fingers on the screen: on a phone, or with DSF_TOUCH=1 to look at the buttons
pub fn fingers() -> bool { cfg!(target_os = "android") || std::env::var_os("DSF_TOUCH").is_some() }

/// Address of vkGetInstanceProcAddr, or null. DSF_VULKAN: another library, for trying a driver
pub fn vulkan() -> *const c_void {
    #[cfg(target_os = "android")] if let Some(p) = phone::vulkan() { return p; }
    let own_ = std::env::var_os("DSF_VULKAN").map(PathBuf::from); let near = beside(VULKAN); let far = VULKAN.iter().map(PathBuf::from);
    own_.into_iter().chain(near).chain(far).find_map(|f| { let l = Library::open(f.as_os_str(), Reach::Any).ok()?; Some(l.get(c"vkGetInstanceProcAddr")).filter(|p| !p.is_null()) }).unwrap_or(std::ptr::null())
}
/// SDL counts its users without a lock: pads and sound start it one after another
pub static SDL_STARTS: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// SDL3 (zlib licence): next to the program or above it, in the folder third_party of the project, or the system's own
pub fn sdl() -> Option<Library> {
    static ONE: std::sync::OnceLock<Option<Library>> = std::sync::OnceLock::new();
    *ONE.get_or_init(|| { let near: Vec<PathBuf> = beside(SDL).collect(); let far = if SDL_OF_SYSTEM { SDL } else { &[] }.iter().map(PathBuf::from); near.into_iter().chain(far).find_map(|f| match Library::open(f.as_os_str(), Reach::Any) { Ok(l) => Some(l), Err(e) => { if f.is_absolute() { crate::log!("{e}"); } None } }) })
}
/// A library that comes with the program, not with the system
pub fn near(names: &'static [&'static str]) -> Option<Library> { beside(names).find_map(|f| match Library::open(f.as_os_str(), Reach::Beside) { Ok(l) => Some(l), Err(e) => { crate::log!("{e}"); None } }) }
/// The first of these files that is there, see beside
pub fn path(names: &'static [&'static str]) -> Option<PathBuf> { beside(names).next() }
/// The files of these names that lie next to the program, in a folder above it, or in nr or third_party/SDL3 there
fn beside(names: &'static [&'static str]) -> impl Iterator<Item = PathBuf> { let exe = program().unwrap_or_default(); exe.ancestors().skip(1).map(Path::to_path_buf).collect::<Vec<_>>().into_iter().flat_map(move |d| names.iter().filter(|n| !Path::new(n).is_absolute()).flat_map(move |n| [d.join(n), d.join("Frameworks").join(n), d.join("nr").join(n), d.join("third_party/SDL3").join(n)]).collect::<Vec<_>>()).filter(|f| f.is_file()) }

// ---- questions of the system, through rfd. On Linux they need the desktop portal (folders) and zenity (texts); a text is written to the console too, in case there is no window for it. On a phone Game.java asks, and there is no folder to choose
#[cfg(target_os = "android")] mod asks {
    use super::*;
    pub fn ask(text: &str) -> bool { crate::log::asking(text, || phone::say(&crate::lang::say(text), true)) }
    pub fn complain(text: &str) { eprintln!("{text}"); phone::overheard(); crate::log::asking(text, || phone::say(&crate::lang::say(text), false)); }
    pub fn say(_: &winit::window::Window, _: &str, text: &str) { complain(text); }
    pub fn folder(_: &str) -> Option<PathBuf> { None }
}
#[cfg(target_os = "android")] pub use asks::*;
#[cfg(not(target_os = "android"))] use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
/// A question with Yes and No
#[cfg(not(target_os = "android"))] pub fn ask(text: &str) -> bool { crate::log::asking(text, || MessageDialog::new().set_title("ReDSF").set_description(crate::lang::say(text)).set_buttons(MessageButtons::YesNo).show() == MessageDialogResult::Yes) }
#[cfg(not(target_os = "android"))] pub fn complain(text: &str) { eprintln!("{text}"); crate::log::asking(text, || MessageDialog::new().set_level(MessageLevel::Error).set_title("ReDSF").set_description(crate::lang::say(text)).show()); }
/// A text that belongs to a window: it stays in front of it
#[cfg(not(target_os = "android"))] pub fn say(of: &winit::window::Window, title: &str, text: &str) { crate::log::asking(text, || MessageDialog::new().set_parent(of).set_title(title).set_description(crate::lang::say(text)).show()); }
/// Asks for a folder. None: cancelled
#[cfg(not(target_os = "android"))] pub fn folder(question: &str) -> Option<PathBuf> { crate::log::asking(question, || FileDialog::new().set_title(crate::lang::say(question)).pick_folder()) }
/// Can the libraries of AMD and NVIDIA that need Direct3D 12 work here? They are made for Windows on x64; under Wine and Proton there is no way to share pictures with them
pub fn direct3d() -> bool { cfg!(all(windows, target_arch = "x86_64")) && !own::wine() }

/// A page of ours or of a maker of cards, in the player's browser; a folder, in the program for files
pub fn browse(url: impl AsRef<OsStr>) { let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" }).arg(url).spawn(); }
/// Windows made by Wine or Proton
pub fn wine() -> bool { cfg!(windows) && own::wine() }
/// The names of the graphics cards, as the system knows them without any Vulkan. Only Windows is asked
pub fn cards() -> Vec<String> { #[cfg(windows)] { own::cards() } #[cfg(not(windows))] { vec![] } }

/// The program has no console of its own on Windows. For what is asked for in one (--mod) it writes into the one it was started from; output that goes to a file stays there
pub fn console() { #[cfg(windows)] { use std::os::windows::io::AsRawHandle; if !std::io::stdout().as_raw_handle().is_null() { return; } /* attaching would take the file away */ let Ok(k) = Library::open(OsStr::new("kernel32.dll"), Reach::System) else { return }; let f = k.get(c"AttachConsole"); if !f.is_null() { unsafe { std::mem::transmute::<*const c_void, extern "system" fn(u32) -> i32>(f)(u32::MAX); } } } }

/// The end of a program that used the graphics card, when everything is written. The libraries in it do not get to tidy up: AMD's amdihk64.dll writes past a block of its own and frees it then, which ended now and then with 0xC0000374
pub fn leave(code: u32) -> ! { use std::io::Write; let _ = std::io::stdout().flush(); #[cfg(target_os = "android")] phone::gone(); end(code) }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn what_every_system_has() {
        let t = now(); assert!(t.year >= 2026 && (1..=12).contains(&t.month) && (1..=31).contains(&t.day) && t.hour < 24 && t.minute < 60 && t.ms < 1000, "{t:?}");
        assert!(Library::open("no-such-library-here".as_ref(), Reach::Any).is_err());
        let f = std::env::temp_dir().join(format!("redsf-system-{}", std::process::id())); std::fs::write(&f, b"0123456789").unwrap(); let mut b = [0; 4]; assert_eq!(read_at(&std::fs::File::open(&f).unwrap(), &mut b, 3).unwrap(), 4); assert_eq!(&b, b"3456"); std::fs::remove_file(&f).unwrap();
    }
    /// A file of the game under a name in other letters, as on a disk of Linux
    #[test] fn finds_names_in_other_letters() {
        let d = std::env::temp_dir().join(format!("redsf-names-{}", std::process::id())); std::fs::create_dir_all(d.join("Media/Sub")).unwrap(); std::fs::write(d.join("Media/Sub/fonts.FCHUNK"), b"x").unwrap();
        assert!(real(&d.join("media/sub/Fonts.fchunk")).is_file()); assert!(!real(&d.join("media/sub/other.fchunk")).is_file()); std::fs::remove_dir_all(&d).unwrap();
    }
    /// Letters have a shape and a width, a space only a width
    #[test] fn letters_have_a_shape() { let (a, step) = letter("Arial", 700, 'B'); if a.is_empty() && cfg!(unix) { println!("no font here"); return; } assert_eq!(a.len(), 3); assert!((0.5..0.9).contains(&step), "{step}"); let (s, step) = letter("Arial", 700, ' '); assert!(s.is_empty() && step > 0.1); }
}
