//! The log of the program: a new file for every start in the folder "logs" next to it (DSF_LOGS: another folder; "0": none). `log!` writes a line there and to the console.
//! A guard looks at the window's thread. When no picture has come for a few seconds, it writes down in which functions that thread stands, so a hang can be found without a debugger.
//! It also writes down panics and crashes, with the same list of functions. Names of the engine's own functions need ReDSF.pdb next to the program.
use std::{fs::{self, File}, io::Write, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed}, Mutex, OnceLock}, time::{Duration, Instant}};

const LONG: [u64; 2] = [30_000, 5000]; // ms without a picture that count as a hang: while loading (the driver builds the shaders of a new version then), and later
#[cfg(all(windows, target_arch = "x86_64"))] const DEEP: usize = 48; // functions in a list
struct Log { file: Mutex<File>, path: PathBuf }
static LOG: OnceLock<Log> = OnceLock::new();
static BEAT: AtomicU64 = AtomicU64::new(0); // when the window's thread last said that it lives, in ms; 0: nobody looks
static DRIVES: AtomicBool = AtomicBool::new(false); // loading is over
static ASKS: AtomicBool = AtomicBool::new(false); // a question to the user is open, so standing still is right
pub const STOPPED: &str = "the program stops here"; // after a PANIC that was not caught, for telemetry.rs
static THREAD: AtomicU32 = AtomicU32::new(0); static STAGE: Mutex<String> = Mutex::new(String::new());

fn born() -> Instant { static T: OnceLock<Instant> = OnceLock::new(); *T.get_or_init(Instant::now) }
fn ms() -> u64 { born().elapsed().as_millis() as u64 + 1 }

#[macro_export] macro_rules! log { ($($a:tt)*) => { $crate::log::line(&format!($($a)*)) }; }

/// For the user's file and for whoever started the program from a console
pub fn line(text: &str) { eprintln!("{text}"); note(text); }
/// Only for the file. Every line is on the disk at once, so also the last one before a crash
pub fn note(text: &str) {
    let Some(l) = LOG.get() else { return }; let mut f = l.file.lock().unwrap_or_else(|e| e.into_inner());
    let _ = f.write_all(format!("{:9.3}  {}\r\n", born().elapsed().as_secs_f64(), text.trim_end().replace('\n', "\r\n           ")).as_bytes());
}
pub fn path() -> Option<&'static Path> { LOG.get().map(|l| l.path.as_path()) }

/// kind: what the program was started for, part of the file's name
pub fn start(kind: &str) {
    born(); let dir = match std::env::var_os("DSF_LOGS") { Some(d) if d == "0" => return, Some(d) => d.into(), None => match crate::data::own("logs") { Some(d) => d, None => return } };
    if fs::create_dir_all(&dir).is_err() { return; } tidy(&dir, kind); let t = crate::system::now(); let id = std::process::id();
    let path = dir.join(format!("{}-{:02}-{:02}_{:02}-{:02}-{:02}_{kind}_{id}.log", t.year, t.month, t.day, t.hour, t.minute, t.second)); let Ok(file) = File::create(&path) else { return };
    if LOG.set(Log { file: Mutex::new(file), path }).is_err() { return; }
    note(&format!("ReDSF {}, {}, program {id}, started {}-{:02}-{:02} {:02}:{:02}:{:02}", env!("CARGO_PKG_VERSION"), if crate::bundle::whole() { "the game inside" } else { "the game beside" }, t.year, t.month, t.day, t.hour, t.minute, t.second));
    note(&format!("code of ReDSF: {}", crate::origin::built())); note(&format!("asked for: {}", std::env::args().skip(1).collect::<Vec<_>>().join(" "))); for (k, v) in std::env::vars().filter(|v| v.0.starts_with("DSF_")) { note(&format!("{k}={v}")); }
    let window = kind == "window" && std::env::var_os("DSF_ASIDE").is_none(); THREAD.store(thread(), Relaxed); let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        note(&format!("PANIC: {i}\n{}", here())); old(i); if thread() != THREAD.load(Relaxed) || TRIES.get() > 0 { return; } // somebody else deals with it
        // The program ends here and now. Tidying up after a mistake would wait for the graphics card, for ever if it was the card's work that was cut short
        note(STOPPED); let sends = crate::telemetry::stopped(); rest(); if window { let text = format!("ReDSF had to stop because of a mistake in the program:\n{i}\n\nIt is written down in:\n{}", self::path().map_or(String::new(), |p| p.display().to_string())); if cfg!(target_os = "macos") { crate::system::complain(&text); crate::after::mistake(); /* only the main thread may */ } else { let _ = std::thread::spawn(move || { crate::system::complain(&text); crate::after::mistake(); }).join(); } } crate::telemetry::wait(sends); crate::system::end(101)
    })); watch();
}
thread_local! { static TRIES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
/// For reading data that may be damaged: a panic in it is caught by whoever asks, so the program goes on
pub fn tried<T>(f: impl FnOnce() -> T) -> T { TRIES.set(TRIES.get() + 1); let r = f(); TRIES.set(TRIES.get() - 1); r }
/// Only files that `start` has named, of the same kind: a night of recordings does not push out the logs of the window
fn tidy(dir: &Path, kind: &str) {
    let mut all: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "log") && p.file_name().is_some_and(|n| { let n = n.to_string_lossy(); n.starts_with("20") && n.matches('_').count() == 3 && n.contains(&format!("_{kind}_")) })).collect();
    all.sort(); let n = all.len(); for p in all.iter().take((n + 1).saturating_sub(if kind == "window" { crate::after::KEPT[crate::after::logs().kept] } else { 20 })) { let _ = fs::remove_file(p); }
}

/// The guard begins: the thread that called `start` has to call `beat` again and again
pub fn guard() {
    beat(); static ONE: OnceLock<()> = OnceLock::new(); if LOG.get().is_none() || ONE.set(()).is_err() { return; }
    std::thread::spawn(|| { let mut since = 0; loop {
        std::thread::sleep(Duration::from_millis(500)); let b = BEAT.load(Relaxed); if b == 0 || ASKS.load(Relaxed) { since = 0; continue; } let still = ms().saturating_sub(b);
        if since > 0 && b != since { note(&format!("it goes on, after {:.1} s", (b - since) as f64 / 1e3)); since = 0; }
        if since == 0 && still > LONG[DRIVES.load(Relaxed) as usize] { since = b; let stage = STAGE.lock().map(|s| s.clone()).unwrap_or_default(); note(&format!("HANG: no picture for {:.1} s; last: {stage}\n{}", still as f64 / 1e3, of(THREAD.load(Relaxed)))); }
    } });
}
pub fn beat() { BEAT.store(ms(), Relaxed); }
/// A picture is finished. Counts only while the guard looks
pub fn alive() { if BEAT.load(Relaxed) != 0 { beat(); } }
/// Loading is over: from now on a few seconds are long
pub fn driving() { stage("driving"); DRIVES.store(true, Relaxed); }
/// The guard stops looking
pub fn rest() { BEAT.store(0, Relaxed); }
/// What is being done now. It is written down, and named when it hangs
pub fn stage(text: &str) { beat(); if let Ok(mut s) = STAGE.lock() { if *s == text { return; } *s = text.into(); } note(text); }
/// Something that waits for the user, for example a question in a window
pub fn asking<T>(what: &str, f: impl FnOnce() -> T) -> T { note(&format!("asks the user: {what}")); waiting(f) }
/// Something that may take long without being a hang, for example the start of a new program that Windows looks through first: the guard goes on afterwards
pub fn waiting<T>(f: impl FnOnce() -> T) -> T { let was = ASKS.swap(true, Relaxed); let r = f(); if BEAT.load(Relaxed) != 0 { beat(); } ASKS.store(was, Relaxed); r }

// ---- in which functions a thread stands
/// Windows on x64: any thread can be looked at
#[cfg(all(windows, target_arch = "x86_64"))] mod stack {
    use super::*; use std::{ffi::{c_char, c_void, CStr}, os::windows::ffi::OsStrExt, ptr::null_mut};
    pub fn thread() -> u32 { unsafe { GetCurrentThreadId() } } pub fn here() -> String { list(&at()) } pub fn of(thread: u32) -> String { list(&stands(thread)) } pub fn watch() { unsafe { SetUnhandledExceptionFilter(crash); AddVectoredExceptionHandler(1, heap); } }
    type H = *mut c_void;
    #[link(name = "kernel32")] extern "system" {
        fn GetCurrentThreadId() -> u32; fn GetCurrentProcess() -> H; fn OpenThread(access: u32, inherit: i32, id: u32) -> H; fn SuspendThread(h: H) -> u32; fn ResumeThread(h: H) -> u32; fn GetThreadContext(h: H, c: *mut Context) -> i32; fn CloseHandle(h: H) -> i32;
        fn RtlCaptureContext(c: *mut Context); fn RtlLookupFunctionEntry(at: u64, base: *mut u64, history: H) -> H; fn RtlVirtualUnwind(kind: u32, base: u64, at: u64, f: H, c: *mut Context, data: *mut H, frame: *mut u64, p: H) -> H;
        fn SetUnhandledExceptionFilter(f: unsafe extern "system" fn(*const Fault) -> i32) -> H; fn AddVectoredExceptionHandler(first: u32, f: unsafe extern "system" fn(*const Fault) -> i32) -> H; fn GetModuleHandleExW(how: u32, at: usize, m: *mut H) -> i32; fn GetModuleFileNameW(m: H, to: *mut u16, n: u32) -> u32;
    }
    #[link(name = "dbghelp")] extern "system" { fn SymSetOptions(o: u32) -> u32; fn SymInitializeW(p: H, path: *const u16, all: i32) -> i32; fn SymRefreshModuleList(p: H) -> i32; fn SymFromAddr(p: H, at: u64, off: *mut u64, s: *mut Symbol) -> i32; fn SymGetLineFromAddr64(p: H, at: u64, off: *mut u32, l: *mut Line) -> i32; }
    /// The registers of a thread (CONTEXT of winnt.h, x64)
    #[repr(C, align(16))] struct Context { a: [u64; 6], flags: u32, b: u32, c: [u64; 12], rsp: u64, d: [u64; 11], rip: u64, rest: [u64; 122] }
    const _: () = assert!(size_of::<Context>() == 1232 && std::mem::offset_of!(Context, flags) == 0x30 && std::mem::offset_of!(Context, rsp) == 0x98 && std::mem::offset_of!(Context, rip) == 0xF8);
    #[repr(C)] struct Fault { what: *const [u32; 4], c: *const Context }
    #[repr(C)] struct Symbol { size: u32, kind: u32, r: [u64; 2], index: u32, len: u32, base: u64, flags: u32, value: u64, at: u64, reg: u32, scope: u32, tag: u32, n: u32, most: u32, name: [u8; 516] }
    #[repr(C)] struct Line { size: u32, key: H, line: u32, file: *const c_char, at: u64 }
    type Places = ([u64; DEEP], usize);

    /// Nothing here may ask for memory: the thread that is looked at may hold the lock of the heap
    unsafe fn walk(c: &mut Context) -> Places {
        let mut out = ([0; DEEP], 0); while out.1 < DEEP && c.rip != 0 {
            out.0[out.1] = c.rip; out.1 += 1; let mut base = 0; let f = RtlLookupFunctionEntry(c.rip, &mut base, null_mut());
            if f.is_null() { if c.rsp == 0 || c.rsp & 7 != 0 || out.1 > 1 { break; } c.rip = *(c.rsp as *const u64); c.rsp += 8; } else { let (mut d, mut e) = (null_mut(), 0); RtlVirtualUnwind(0, base, c.rip, f, c, &mut d, &mut e, null_mut()); }
        } out
    }
    fn at() -> Places { unsafe { let mut c: Context = std::mem::zeroed(); RtlCaptureContext(&mut c); walk(&mut c) } }
    fn stands(thread: u32) -> Places {
        unsafe {
            let h = OpenThread(0x4A, 0, thread); if h.is_null() { return ([0; DEEP], 0); } let mut c: Context = std::mem::zeroed(); c.flags = 0x10_000B; let mut r = ([0; DEEP], 0);
            if SuspendThread(h) != u32::MAX { if GetThreadContext(h, &mut c) != 0 { r = walk(&mut c); } ResumeThread(h); } CloseHandle(h); r
        }
    }
    fn list(p: &Places) -> String {
        static ONE: Mutex<bool> = Mutex::new(false); let mut ready = ONE.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            let me = GetCurrentProcess(); if !*ready { SymSetOptions(0x16); let dir: Vec<u16> = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.as_os_str().encode_wide().chain([0]).collect())).unwrap_or(vec![0]); SymInitializeW(me, dir.as_ptr(), 1); *ready = true; } else { SymRefreshModuleList(me); } // names without decorations, read when needed, with lines
            p.0[..p.1].iter().enumerate().map(|(i, &at)| {
                let mut m = null_mut(); let mut name = [0u16; 512]; let from = if GetModuleHandleExW(6, at as usize, &mut m) != 0 { let n = GetModuleFileNameW(m, name.as_mut_ptr(), 512) as usize; String::from_utf16_lossy(&name[..n]).rsplit('\\').next().unwrap_or("").to_string() } else { "?".into() };
                let ask = at - (i > 0) as u64; /* a return address already belongs to the next line */ let mut s: Symbol = std::mem::zeroed(); (s.size, s.most) = (88, 512); let mut off = 0; let what = if SymFromAddr(me, ask, &mut off, &mut s) != 0 { format!(" {}", CStr::from_ptr(s.name.as_ptr().cast()).to_string_lossy()) } else { String::new() };
                let mut l: Line = std::mem::zeroed(); l.size = size_of::<Line>() as u32; let mut off = 0; let place = if SymGetLineFromAddr64(me, ask, &mut off, &mut l) != 0 && !l.file.is_null() { format!(" ({}:{})", CStr::from_ptr(l.file).to_string_lossy().rsplit(['\\', '/']).next().unwrap_or(""), l.line) } else { String::new() };
                format!("  {from}+{:#x}{what}{place}\n", at.wrapping_sub(m as u64))
            }).collect()
        }
    }
    /// A broken heap ends the program without asking the filter above, so it is looked for before anybody else
    unsafe extern "system" fn heap(f: *const Fault) -> i32 { if !f.is_null() && (*(*f).what)[0] == 0xC000_0374 { crash(f); } 0 }
    unsafe extern "system" fn crash(f: *const Fault) -> i32 {
        static ONE: AtomicBool = AtomicBool::new(false); if !ONE.swap(true, Relaxed) && !f.is_null() { let mut c: Context = std::ptr::read((*f).c); note(&format!("CRASH: {:#x}\n{}", (*(*f).what)[0], list(&walk(&mut c)))); } 0 // Windows does the rest, as before
    }
}
/// Elsewhere only the own one, by Rust itself
#[cfg(not(all(windows, target_arch = "x86_64")))] mod stack {
    use super::*;
    pub fn thread() -> u32 { static N: AtomicU32 = AtomicU32::new(1); thread_local! { static ME: u32 = N.fetch_add(1, Relaxed); } ME.with(|n| *n) }
    pub fn here() -> String { std::backtrace::Backtrace::force_capture().to_string() } pub fn of(_: u32) -> String { "(in which functions: only written on Windows x64)".into() }
    #[cfg(windows)] pub fn watch() {}
    /// The usual signals of a crash: written down, then the system does the rest, as before
    #[cfg(unix)] pub fn watch() {
        extern "C" { fn signal(n: i32, f: usize) -> usize; } extern "C" fn crash(n: i32) { unsafe { signal(n, 0); } if LOG.get().is_some_and(|l| l.file.try_lock().is_ok()) { note(&format!("CRASH: signal {n}")); note(&here()); } }
        for n in [4, 6, 8, 11, if cfg!(target_os = "macos") { 10 } else { 7 }] { unsafe { signal(n, crash as extern "C" fn(i32) as usize); } } // illegal instruction, abort, arithmetic, bad address, bus
    }
}
use stack::{here, of, thread, watch};

#[cfg(test)] mod tests {
    use super::*;
    #[cfg(all(windows, target_arch = "x86_64"))] #[inline(never)] fn stands_here(stop: &AtomicBool) { while !stop.load(Relaxed) { std::thread::sleep(Duration::from_millis(1)); } std::hint::black_box(stop); }
    /// The list names the function that a thread stands in, and the thread goes on afterwards
    #[cfg(all(windows, target_arch = "x86_64"))] #[test] fn finds_the_function() {
        let stop = AtomicBool::new(false); let id = AtomicU32::new(0);
        std::thread::scope(|s| { let t = s.spawn(|| { id.store(thread(), Relaxed); stands_here(&stop); 7 }); while id.load(Relaxed) == 0 { std::thread::yield_now(); } std::thread::sleep(Duration::from_millis(30));
            let l = of(id.load(Relaxed)); stop.store(true, Relaxed); assert_eq!(t.join().unwrap(), 7); assert!(l.contains("stands_here") && l.contains("log.rs"), "{l}"); });
        let l = here(); assert!(l.contains("finds_the_function"), "{l}");
    }
    /// The guard does not look while something is waited for, and counts anew afterwards
    #[test] fn waiting_is_no_hang() {
        born(); BEAT.store(1, Relaxed); std::thread::sleep(Duration::from_millis(20)); assert!(waiting(|| waiting(|| ASKS.load(Relaxed)) && ASKS.load(Relaxed))); assert!(!ASKS.load(Relaxed) && BEAT.load(Relaxed) > 1); rest(); waiting(|| ()); assert_eq!(BEAT.load(Relaxed), 0, "nobody looks");
    }
    #[test] fn removes_only_its_own() {
        let d = std::env::temp_dir().join(format!("redsf-log-{}", std::process::id())); fs::create_dir_all(&d).unwrap(); for i in 0..20 + 5 { fs::write(d.join(format!("2026-12-27_10-00-{i:02}_window_1.log")), "").unwrap(); } fs::write(d.join("mine.log"), "").unwrap(); fs::write(d.join("2026-12-26_10-00-00_film_1.log"), "").unwrap(); fs::write(d.join("20 notes.txt"), "").unwrap(); tidy(&d, "window");
        let mut left: Vec<String> = fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect(); left.sort(); fs::remove_dir_all(&d).unwrap(); assert_eq!(left.len(), 20 - 1 + 3); assert!(left.contains(&"mine.log".into()) && left.contains(&"20 notes.txt".into()) && left[1].contains("film") && left[2].contains("10-00-06"), "{left:?}");
    }
}

/// Where the time of a recording goes: thousandths of a millisecond, added up by the parts themselves. `studio` tells them at the end
pub static SPENT: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];
#[derive(Clone, Copy)] pub enum Spent { Card, Copy, Queue, Blend, Encoder }
pub fn spent<T>(on: Spent, work: impl FnOnce() -> T) -> T { let t = std::time::Instant::now(); let r = work(); SPENT[on as usize].fetch_add(t.elapsed().as_micros() as u64, std::sync::atomic::Ordering::Relaxed); r }
/// Milliseconds a picture. Card and copy stop the drawing, and so does the queue when it is full; blend and encoder run beside it
pub fn told(pictures: usize) -> String { let v: Vec<String> = SPENT.iter().map(|x| format!("{:.1}", x.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1e3 / pictures.max(1) as f64)).collect(); format!("ms a picture: card {}, copy {}, waiting for the encoder {}; beside it: blend {}, encoder {}", v[0], v[1], v[2], v[3], v[4]) }
