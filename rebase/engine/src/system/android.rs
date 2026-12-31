//! What only a phone has: the folders of the app, its questions (android/java/Game.java), the driver of the graphics card that comes along, and the way out for sound (AAudio).
//! The program itself is the library libredsf.so inside the APK; there is no exe, so `program` names a file in the folder of the app that never exists, and everything "next to the program" lies there.
use std::{ffi::{c_char, c_int, c_void, CStr, CString}, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::{atomic::AtomicBool, OnceLock}};
use winit::platform::android::activity::AndroidApp;

/// The window is gone, because the player looks at another app: nothing is drawn and nothing is heard until it comes back
pub static AWAY: AtomicBool = AtomicBool::new(false);
static APP: OnceLock<AndroidApp> = OnceLock::new(); static MAIN: OnceLock<std::thread::ThreadId> = OnceLock::new();
/// The first thing the program does. What the APK brings for this folder is written there once: settings and the pictures of the cars
pub fn begin(app: AndroidApp) {
    app.set_window_flags(winit::platform::android::activity::WindowManagerFlags::KEEP_SCREEN_ON, winit::platform::android::activity::WindowManagerFlags::empty()); let _ = APP.set(app); let _ = MAIN.set(std::thread::current().id());
    // try.txt: NAME=VALUE in every line, what a computer would give the program on its way (DSF_TIMES=1, TU_DEBUG=sysmem). For measuring over the cable
    for l in std::fs::read_to_string(home().join("try.txt")).unwrap_or_default().lines() { if let Some((k, v)) = l.trim().split_once('=').filter(|l| l.0.starts_with("DSF_") || l.0.starts_with("TU_")) { std::env::set_var(k, v); } }
    for name in crate::bundle::list("own/") { let to = home().join(&name[4..]); if to.exists() { continue; } match crate::bundle::folder("own").ok_or("not there".into()).and_then(|d| crate::bundle::read(&d.join(&name[4..])).map_err(|e| e.to_string())).and_then(|b| std::fs::write(&to, b).map_err(|e| e.to_string())) { Ok(()) => {} Err(e) => eprintln!("{name}: {e}") } }
    // a crash cannot say anything any more, so the next start does
    let last = std::fs::read_dir(home().join("logs")).into_iter().flatten().flatten().map(|e| e.path()).max(); if last.and_then(|f| std::fs::read(f).ok()).is_some_and(|b| b.windows(6).any(|w| w == b"CRASH:")) { say("The last time ReDSF stopped by itself. Its log says where: the button on the left shares it.", false); }
}
pub fn app() -> AndroidApp { APP.get().expect("the app").clone() }

// winit does not report a refresh rate here. Android can change it even while driving.
use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
static PERIOD: AtomicI64 = AtomicI64::new(0);
type Changed = extern "C" fn(i64, *mut c_void);
#[link(name = "android")] extern "C" {
    fn AChoreographer_getInstance() -> *mut c_void;
    fn AChoreographer_registerRefreshRateCallback(c: *mut c_void, callback: Changed, data: *mut c_void);
    fn AChoreographer_unregisterRefreshRateCallback(c: *mut c_void, callback: Changed, data: *mut c_void);
}
#[link(name = "nativewindow")] extern "C" { fn ANativeWindow_setFrameRate(window: *mut c_void, rate: f32, compatibility: i8) -> i32; }
extern "C" fn changed(ns: i64, _: *mut c_void) { PERIOD.store(ns, Relaxed); }
pub struct Display(*mut c_void);
impl Display {
    pub fn watch() -> Self {
        // SAFETY: android_main runs on the activity's looper. The callback holds no reference to the activity or its window.
        unsafe {
            let c = AChoreographer_getInstance();
            if !c.is_null() { AChoreographer_registerRefreshRateCallback(c, changed, null_mut()); }
            Self(c)
        }
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        // SAFETY: the same looper, callback and data as in watch, before android_main returns.
        if !self.0.is_null() { unsafe { AChoreographer_unregisterRefreshRateCallback(self.0, changed, null_mut()); } }
        PERIOD.store(0, Relaxed);
    }
}
pub fn beat() -> f64 { PERIOD.load(Relaxed).max(0) as f64 * 1e-9 }
/// A preference for the game's own window. Zero clears it. Android decides whether it can switch seamlessly.
pub fn prefer_sixty(on: bool) {
    let Some(w) = app().native_window() else { return };
    // SAFETY: w owns a reference through the call. 0 is ANATIVEWINDOW_FRAME_RATE_COMPATIBILITY_DEFAULT.
    let r = unsafe { ANativeWindow_setFrameRate(w.ptr().as_ptr().cast(), if on { 60. } else { 0. }, 0) };
    if r != 0 { crate::log::note(&format!("the window declined the refresh hint ({r})")); }
}
/// Settings, logs, progress: Android/data/<the app>/files, which a computer on the cable can read too
pub fn home() -> PathBuf { let a = app(); a.external_data_path().filter(|d| std::fs::create_dir_all(d).is_ok()).or_else(|| a.internal_data_path()).unwrap_or_default() }

#[repr(C)] struct From { file: *const c_char, base: *mut c_void, name: *const c_char, at: *mut c_void }
extern "C" { fn dladdr(at: *const c_void, to: *mut From) -> c_int; }
/// The folder this library was unpacked to when the app was installed
pub fn libraries() -> Option<PathBuf> { let mut f = From { file: null(), base: null_mut(), name: null(), at: null_mut() }; if unsafe { dladdr(libraries as *const c_void, &mut f) } == 0 || f.file.is_null() { return None; } let p = PathBuf::from(unsafe { CStr::from_ptr(f.file) }.to_str().ok()?); Some(p.parent()?.to_path_buf()) }
/// The APK: lib/arm64/libredsf.so lies in the same folder
pub fn apk() -> Option<PathBuf> { Some(libraries()?.parent()?.parent()?.join("base.apk")).filter(|p| p.is_file()) }

/// vkGetInstanceProcAddr of Turnip (Mesa, MIT), the open driver for Adreno, put under the system's own Vulkan by libadrenotools (BSD-2-Clause). The driver that phones of 2022 and 2023 come with knows only Vulkan 1.1.
/// None: another kind of card, or the file driver.txt in the folder of the app says "system"
pub fn vulkan() -> Option<*const c_void> {
    if !Path::new("/dev/kgsl-3d0").exists() { return None; } if std::fs::read_to_string(home().join("driver.txt")).is_ok_and(|t| t.trim() == "system") { crate::log::note("the driver of the system, as driver.txt says"); return None; }
    // drawn straight into memory, not in tiles: the city has so many draws that going over them again for the tiles took 15 of 37 ms (Adreno 730, 2026-12-31)
    if std::env::var_os("TU_DEBUG").is_none() { std::env::set_var("TU_DEBUG", "sysmem"); }
    let dir = libraries()?; const DRIVER: &str = "libvulkan_freedreno.so"; if !dir.join(DRIVER).is_file() { return None; } let text = |s: String| CString::new(s).ok();
    let tools = super::Library::open(dir.join("libadrenotools.so").as_os_str(), super::Reach::Any).map_err(|e| crate::log::note(&e)).ok()?; let open = tools.get(c"adrenotools_open_libvulkan"); if open.is_null() { return None; }
    // SAFETY: the signature is the one of adrenotools/driver.h; 1: ADRENOTOOLS_DRIVER_CUSTOM, 2: RTLD_NOW
    let open: unsafe extern "C" fn(c_int, c_int, *const c_char, *const c_char, *const c_char, *const c_char, *const c_char, *mut *mut c_void) -> *mut c_void = unsafe { std::mem::transmute(open) };
    let (hooks, from, name) = (text(format!("{}/", dir.display()))?, text(format!("{}/", dir.display()))?, text(DRIVER.into())?); let l = unsafe { open(2, 1, null(), hooks.as_ptr(), from.as_ptr(), name.as_ptr(), null(), null_mut()) }; if l.is_null() { crate::log::note("Turnip does not load, the driver of the system is asked"); return None; }
    crate::log::note("the driver of the graphics card: Turnip, from this app"); Some(super::Library(l).get(c"vkGetInstanceProcAddr")).filter(|p| !p.is_null())
}

// ---- questions: a window of Android's own, through one method of Game.java. The numbers are places in the tables of jni.h
type Env = *mut *const [*const c_void; 229];
fn java(name: &CStr, kind: &CStr, text: Option<&str>, question: bool) -> bool {
    let app = app(); let vm = app.vm_as_ptr() as *mut *const [*const c_void; 8]; let me = app.activity_as_ptr();
    // SAFETY: the signatures are those of jni.h; the thread stays joined to Java until it ends
    unsafe {
        let mut env: Env = null_mut(); let join: unsafe extern "system" fn(*mut c_void, *mut Env, *mut c_void) -> c_int = std::mem::transmute((**vm)[4]); if join(vm.cast(), &mut env, null_mut()) != 0 || env.is_null() { return false; } let t = &**env;
        let class: unsafe extern "system" fn(Env, *mut c_void) -> *mut c_void = std::mem::transmute(t[31]); let method: unsafe extern "system" fn(Env, *mut c_void, *const c_char, *const c_char) -> *mut c_void = std::mem::transmute(t[33]); let string: unsafe extern "system" fn(Env, *const c_char) -> *mut c_void = std::mem::transmute(t[167]);
        let call: unsafe extern "system" fn(Env, *mut c_void, *mut c_void, *const u64) -> u8 = std::mem::transmute(t[39]); let forget: unsafe extern "system" fn(Env) = std::mem::transmute(t[17]);
        let drop: unsafe extern "system" fn(Env, *mut c_void) = std::mem::transmute(t[23]); /* nothing else lets go of them on a thread like this one */
        let own = class(env, me); let m = method(env, own, name.as_ptr(), kind.as_ptr()); drop(env, own); if m.is_null() { forget(env); return false; } let s = text.and_then(|t| CString::new(t.replace('\0', " ")).ok()).map_or(null_mut(), |t| string(env, t.as_ptr())); let r = call(env, me, m, [s as u64, question as u64].as_ptr()); if !s.is_null() { drop(env, s); } forget(env); r != 0
    }
}
/// The window went away while a question was on the screen; win.rs has not heard of it
pub static LOST: AtomicBool = AtomicBool::new(false);
/// There was a question: whatever finger was lifted meanwhile, win.rs has not heard of it either
pub static ASKED: AtomicBool = AtomicBool::new(false);
/// Waits for the answer. A question has Yes and No, anything else only OK.
/// Android stops the whole app at each of its steps (start, window, fingers) until the thread of the game has heard of it: whoever only waits here never sees the question (it was so on 2026-12-31). So the steps are heard here meanwhile, and win.rs looks itself whether there is a window
pub fn say(text: &str, question: bool) -> bool {
    use winit::platform::android::activity::{InputStatus, MainEvent, PollEvent}; if !java(c"ask", c"(Ljava/lang/String;Z)Z", Some(text), question) { return false; } let app = app(); let nap = std::time::Duration::from_millis(50); let mine = MAIN.get() == Some(&std::thread::current().id());
    while java(c"waits", c"()Z", None, false) { if !mine { std::thread::sleep(nap); continue; } app.poll_events(Some(nap), |e| if let PollEvent::Main(MainEvent::TerminateWindow { .. }) = e { if let Some(g) = crate::gpu::started() { g.shut(); } LOST.store(true, std::sync::atomic::Ordering::Relaxed); });
        // a finger that nobody takes for 5 s, and Android says that the app hangs
        if let Ok(mut i) = app.input_events_iter() { while i.next(|_| InputStatus::Handled) {} } }
    if mine { ASKED.store(true, std::sync::atomic::Ordering::Relaxed); }
    java(c"said", c"()Z", None, false)
}
/// What Android itself wrote about this app, for the log: there stands why a driver did not load
pub fn overheard() { if let Ok(o) = std::process::Command::new("/system/bin/logcat").args(["-d", "-t", "150", "-v", "brief"]).output() { crate::log::note(&format!("the log of Android:\n{}", String::from_utf8_lossy(&o.stdout))); } }
/// The app goes from the screen and from the list of recent ones
pub fn gone() { if APP.get().is_some() { java(c"leave", c"()Z", None, false); } }

// ---- sound: aaudio/AAudio.h, there since Android 8
type Stream = *mut c_void;
#[link(name = "aaudio")] extern "C" {
    fn AAudio_createStreamBuilder(b: *mut *mut c_void) -> i32; fn AAudioStreamBuilder_setFormat(b: *mut c_void, f: i32); fn AAudioStreamBuilder_setChannelCount(b: *mut c_void, n: i32); fn AAudioStreamBuilder_setSampleRate(b: *mut c_void, n: i32); fn AAudioStreamBuilder_setUsage(b: *mut c_void, n: i32); fn AAudioStreamBuilder_setBufferCapacityInFrames(b: *mut c_void, n: i32);
    fn AAudioStreamBuilder_openStream(b: *mut c_void, s: *mut Stream) -> i32; fn AAudioStreamBuilder_delete(b: *mut c_void) -> i32; fn AAudioStream_setBufferSizeInFrames(s: Stream, n: i32) -> i32; fn AAudioStream_requestStart(s: Stream) -> i32; fn AAudioStream_requestPause(s: Stream) -> i32; fn AAudioStream_write(s: Stream, from: *const c_void, frames: i32, most: i64) -> i32; fn AAudioStream_close(s: Stream) -> i32;
}
/// 16 bits, two sides, to whatever plays sound now
pub struct Out(Stream);
impl Out {
    pub fn open(rate: i32, waiting: i32) -> Result<Out, i32> {
        // SAFETY: used as aaudio/AAudio.h says; 1: 16 bits, 14: a game
        unsafe { let mut b = null_mut(); let r = AAudio_createStreamBuilder(&mut b); if r != 0 { return Err(r); } AAudioStreamBuilder_setFormat(b, 1); AAudioStreamBuilder_setChannelCount(b, 2); AAudioStreamBuilder_setSampleRate(b, rate); AAudioStreamBuilder_setUsage(b, 14); AAudioStreamBuilder_setBufferCapacityInFrames(b, waiting); let mut s = null_mut(); let r = AAudioStreamBuilder_openStream(b, &mut s); AAudioStreamBuilder_delete(b); if r != 0 { return Err(r); } let o = Out(s); AAudioStream_setBufferSizeInFrames(s, waiting); let r = AAudioStream_requestStart(s); if r != 0 { return Err(r); } Ok(o) }
    }
    /// Waits until there is room. Err: the headphones were pulled out, or the like: it has to be opened again
    pub fn write(&self, data: &[i16]) -> Result<(), i32> { let mut done = 0; while done < data.len() { let n = unsafe { AAudioStream_write(self.0, data[done..].as_ptr().cast(), (data.len() - done) as i32 / 2, 500_000_000) }; if n <= 0 { return Err(n); } done += n as usize * 2; } Ok(()) }
    pub fn rest(&self) { unsafe { AAudioStream_requestPause(self.0); } }
    pub fn go_on(&self) { unsafe { AAudioStream_requestStart(self.0); } }
}
impl Drop for Out { fn drop(&mut self) { unsafe { AAudioStream_close(self.0); } } }
