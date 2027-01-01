//! What ReDSF tells its author, and only after a yes on the first screen (`Page::Tell` in menu.rs): a few numbers when the program ends, and the log of a start that ended with a crash. No name, no number of the user or the computer.
//! It goes to our own small server (`rebase/telemetry/worker.mjs`), which passes it on to a closed channel on Discord. The address of Discord's webhook is only there: whoever has it can write to the channel and even delete the webhook, so it must not be in a program that everybody can open.
//! Sent by the system's own curl, a program of its own, so nothing here holds up the picture. What was sent stands in the log. A crash of a library cannot be sent while it happens: the next start does it.
use crate::log; use std::{env, fs, io::Write, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::{atomic::{AtomicU8, Ordering::Relaxed}, Mutex}, time::{Duration, Instant, SystemTime}};

/// The address of our server, not a secret. Empty: nothing is asked and nothing is sent
const TO: &str = "https://redsf-reports.no-ok.workers.dev/";
const MOST: usize = 180_000; // bytes of a log
const REPORTS: usize = 3; // old logs sent at one start
const SENT: &str = "sent to the author of ReDSF: ";

#[derive(Clone, Copy, PartialEq, Debug)] #[repr(u8)] pub enum Level { Unasked, Nothing, Crashes, All }
use Level::*;
impl Level { pub fn name(self) -> &'static str { match self { Unasked => "Not chosen", Nothing => "Nothing", Crashes => "Crash reports", All => "Crash reports and numbers" } } }
static LEVEL: AtomicU8 = AtomicU8::new(0);
/// The look of the picture, its size, and for how long it was drawn with how many pictures
struct Drive { look: String, size: (i32, i32), seconds: f64, pictures: f64 }
static DRIVE: Mutex<Option<Drive>> = Mutex::new(None);

/// DSF_TELEMETRY: another address, for check_telemetry.py. Tests beside the screen never send to the real one
fn to() -> Option<String> { if cfg!(target_os = "android") { return None; } /* no curl there */ if let Ok(s) = env::var("DSF_TELEMETRY") { return Some(s).filter(|s| !s.is_empty()); } (!TO.is_empty() && env::var_os("DSF_ASIDE").is_none()).then(|| TO.into()) }
pub fn ready() -> bool { to().is_some() }
fn note() -> Option<PathBuf> { crate::data::own("telemetry.txt") }
pub fn level() -> Level { match LEVEL.load(Relaxed) { 1 => Nothing, 2 => Crashes, 3 => All, _ => Unasked } }
/// The user's choice. Only what happens from now on is sent
pub fn choose(l: Level) { LEVEL.store(l as u8, Relaxed); if let Some(n) = note() { let _ = fs::write(n, match l { All => "all", Crashes => "crashes", _ => "nothing" }); } }

/// Reads the choice, and sends the crashes of earlier starts that were not sent yet
pub fn begin() {
    let Some(n) = note().filter(|_| ready()) else { return }; let l = match fs::read_to_string(&n).unwrap_or_default().trim() { "all" => All, "crashes" => Crashes, "nothing" => Nothing, _ => Unasked }; LEVEL.store(l as u8, Relaxed);
    if l < Crashes { return; } let (Some(now), Ok(since)) = (log::path(), fs::metadata(&n).and_then(|m| m.modified())) else { return };
    std::thread::spawn(move || for f in crashed(now, since) { let Ok(t) = fs::read(&f) else { continue }; if post(&report(&String::from_utf8_lossy(&t))).is_some_and(|c| arrived(c, Duration::from_secs(30))) { told(&f, "the crash report"); } });
}
/// The logs beside this one that tell of a crash after the choice was made and were not sent yet, the newest first
fn crashed(now: &Path, since: SystemTime) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = fs::read_dir(now.parent().unwrap_or(Path::new("."))).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p != now && p.extension().is_some_and(|e| e == "log") && p.file_name().is_some_and(|n| n.to_string_lossy().contains("_window_")) && fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t > since)).collect();
    all.sort(); all.reverse(); all.retain(|p| fs::read(p).is_ok_and(|b| bad(&String::from_utf8_lossy(&b)))); all.truncate(REPORTS); all
}
/// Did this start end badly: a crash, a mistake, or a hang that never went on. A mistake that was caught does not count
fn bad(t: &str) -> bool { !t.contains(SENT) && broke(t) }
/// The same, sent or not. After an update the old program only waits for Windows to start the new one: up to 0.1.9 it called that a hang
pub fn broke(t: &str) -> bool { let last = |w: &str| t.rfind(w); t.contains(log::STOPPED) || t.contains("  CRASH: ") || t.contains("  ended with a mistake: ") || !t.contains(" took the place of ") && !t.contains("  back to ReDSF ") && last("  HANG: ").is_some_and(|h| last("  it goes on, after ").is_none_or(|g| g < h) && last("  ended").is_none_or(|e| e < h)) }
fn told(f: &Path, what: &str) { if let Ok(mut f) = fs::File::options().append(true).open(f) { let _ = write!(f, "           {SENT}{what}\r\n"); } }

/// One log, after a yes for just this one, whatever is chosen for the others. Waits; did it arrive
pub fn send(f: &Path) -> bool { let Ok(t) = fs::read(f) else { return false }; let ok = ready() && post(&report(&String::from_utf8_lossy(&t))).is_some_and(|c| arrived(c, Duration::from_secs(20))); if ok { told(f, "this log, with a yes for it alone"); } else { log::note("the log did not reach the author"); } ok }

/// The program has to stop now: sends the log of this start, when the user wants that. Give the answer to `wait`
pub fn stopped() -> Option<Child> { if level() < Crashes { return None; } post(&report(&String::from_utf8_lossy(&fs::read(log::path()?).ok()?))) }
/// Until it has arrived, but not for long. When it did not, the next start tries again
pub fn wait(c: Option<Child>) { if c.is_some_and(|c| arrived(c, Duration::from_secs(5))) { if let Some(p) = log::path() { told(p, "the crash report"); } } }

/// While it draws: how the picture looks, its size, pictures in the last seconds
pub fn drew(look: String, size: (i32, i32), pictures: f64, seconds: f64) { if let Ok(mut d) = DRIVE.lock() { let d = d.get_or_insert(Drive { look: String::new(), size, seconds: 0., pictures: 0. }); (d.look, d.size) = (look, size); d.seconds += seconds; d.pictures += pictures; } }
/// The program ends as it should: the numbers. It does not wait for them
pub fn ended() {
    if level() != All { return; } let Ok(d) = DRIVE.lock() else { return }; let Some(d) = d.as_ref().filter(|d| d.seconds > 0.) else { return }; let text = numbers(d); if post(&text).is_some() { log::note(&format!("{SENT}{text}")); }
}

fn quote(s: &str) -> String { let mut o = String::from("\""); for c in s.chars() { match c { '"' | '\\' => { o.push('\\'); o.push(c); } '\n' => o.push_str("\\n"), c if c.is_control() => {} c => o.push(c) } } o + "\"" }
const NOW: &str = env!("CARGO_PKG_VERSION");
fn system(version: &str) -> String { let wine = if cfg!(all(windows, target_arch = "x86_64")) && !crate::system::direct3d() { ", Wine" } else { "" }; format!(r#""version":{},"system":{}"#, quote(version), quote(&format!("{} {}{wine}", env::consts::OS, env::consts::ARCH))) }
fn numbers(d: &Drive) -> String { format!(r#"{{"kind":"numbers",{},"card":{},"look":{},"size":"{}x{}","minutes":{:.0},"fps":{:.0}}}"#, system(NOW), quote(&crate::gpu::about()), quote(&d.look), d.size.0, d.size.1, d.seconds / 60., d.pictures / d.seconds) }
/// The version that wrote the log: after an update the new one sends what the old one left
fn wrote(log: &str) -> &str { log.lines().next().and_then(|l| l.split_once("  ReDSF ")?.1.split(',').next()).filter(|v| v.starts_with(|c: char| c.is_ascii_digit()) && v.len() < 30).unwrap_or(NOW) }
fn report(log: &str) -> String { format!(r#"{{"kind":"crash",{},"log":{}}}"#, system(wrote(log)), quote(&clean(&short(log), &names()))) }

/// The beginning (card, settings) and the end (the crash) of a long log
fn short(t: &str) -> String { if t.len() <= MOST { return t.into(); } let cut = |mut i: usize| { while !t.is_char_boundary(i) { i += 1; } i }; format!("{}\n... left out ...\n{}", &t[..cut(MOST / 9)], &t[cut(t.len() - MOST * 8 / 9)..]) }
/// What the user and the computer are called
fn names() -> Vec<String> {
    let home = ["USERPROFILE", "HOME"].iter().filter_map(env::var_os).filter_map(|h| Some(Path::new(&h).file_name()?.to_string_lossy().into_owned())); let mut all: Vec<String> = ["USERNAME", "USER", "LOGNAME", "COMPUTERNAME", "HOSTNAME", "USERDOMAIN"].iter().filter_map(|n| env::var(n).ok()).chain(home).filter(|n| n.chars().count() > 1).collect();
    all.sort_by_key(|n| std::cmp::Reverse(n.len())); all.dedup(); all
}
/// Without folders and without these names. Of a path only the last part stays, and not even that when it is the folder of a user. Rather too much is taken out than too little
fn clean(t: &str, names: &[String]) -> String { let c: String = t.lines().map(|l| paths(l) + "\n").collect(); names.iter().fold(c, |t, n| without(&t, n)) }
fn paths(l: &str) -> String {
    let c: Vec<char> = l.chars().collect(); let at = |i: usize| c.get(i).copied().unwrap_or('\0'); let slash = |x: char| x == '\\' || x == '/'; let mut out = String::new(); let mut i = 0;
    let drive = |i: usize| at(i).is_ascii_alphabetic() && at(i + 1) == ':' && slash(at(i + 2)) && (i == 0 || !at(i - 1).is_alphanumeric());
    while i < c.len() {
        let before = if i == 0 { ' ' } else { at(i - 1) }; let root = at(i) == '/' && (before.is_whitespace() || "\"'`=(:,".contains(before)) && (at(i + 1).is_alphanumeric() || "._~".contains(at(i + 1)) && at(i + 1) != '\0'); let share = at(i) == '\\' && at(i + 1) == '\\' && !slash(before);
        if !drive(i) && !root && !share { out.push(at(i)); i += 1; continue; }
        let mut j = i + if drive(i) { 3 } else { 1 }; while j < c.len() && !"\"<>|*?:\t".contains(c[j]) && !drive(j) { j += 1; } // spaces belong to names too
        let part: String = c[i..j].iter().collect(); let mut last = part.rsplit(slash); let name = last.next().unwrap_or(""); let above = last.next().unwrap_or("").to_lowercase(); out += "<folder>/"; if !["users", "home", "documents and settings"].contains(&above.as_str()) && !share { out += name; } i = j;
    } out
}
/// Takes a name out wherever it stands as a word, in large or small letters
fn without(t: &str, name: &str) -> String {
    let (c, n): (Vec<char>, Vec<char>) = (t.chars().collect(), name.chars().collect()); let same = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase()); let mut out = String::new(); let mut i = 0;
    while i < c.len() { let j = i + n.len(); if j <= c.len() && c[i..j].iter().zip(&n).all(|(a, b)| same(*a, *b)) && (i == 0 || !c[i - 1].is_alphanumeric()) && (j == c.len() || !c[j].is_alphanumeric()) { out += "<name>"; i = j; } else { out.push(c[i]); i += 1; } } out
}

/// Windows has curl since 2018, in its own folder; elsewhere it is nearly always there
fn post(text: &str) -> Option<Child> {
    let to = to()?; let curl = if cfg!(windows) { PathBuf::from(env::var_os("SystemRoot")?).join("System32").join("curl.exe") } else { "curl".into() }; let mut c = Command::new(curl);
    c.args(["-q", "--silent", "--fail", "--max-time", "20", "--proto", if env::var_os("DSF_TELEMETRY").is_some() { "=http,https" } else { "=https" }, "--user-agent", "ReDSF", "--header", "Content-Type: application/json", "--data-binary", "@-"]).arg(to).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()); // -q: not the user's own settings of curl
    let mut c = crate::system::quiet(&mut c).spawn().ok()?; c.stdin.take()?.write_all(text.as_bytes()).ok()?; Some(c)
}
fn arrived(mut c: Child, most: Duration) -> bool { let t = Instant::now(); loop { match c.try_wait() { Ok(Some(s)) => return s.success(), Ok(None) if t.elapsed() < most => std::thread::sleep(Duration::from_millis(50)), _ => return false } } }

impl PartialOrd for Level { fn partial_cmp(&self, o: &Level) -> Option<std::cmp::Ordering> { (*self as u8).partial_cmp(&(*o as u8)) } }

#[cfg(test)] mod tests {
    use super::*; use crate::json::Json;
    #[test] fn nothing_of_the_user_stays() {
        let n = ["Jan Kowalski".to_string(), "PC-JAN".into()]; let is = |a: &str, b: &str| assert_eq!(clean(a, &n), format!("{b}\n"), "{a}");
        is(r"asks the user: C:\Users\Jan Kowalski\Games\Driver.exe is not there", "asks the user: <folder>/Driver.exe is not there"); is(r"C:\Users\Jan Kowalski", "<folder>/"); is(r"DSF_LOGS=D:\a\b and E:/c/d", "DSF_LOGS=<folder>/b and <folder>/d");
        is(r"\\?\C:\Users\x\y.log", r"<folder>/?\<folder>/y.log"); is(r"from \\server\jan\x", "from <folder>/"); is("open /home/jan/my game/a.sp: no", "open <folder>/a.sp: no"); is("folder /home/jan", "folder <folder>/"); is("jan KOWALSKI on pc-jan, not pc-january", "<name> on <name>, not pc-january");
        for same in ["PANIC: panicked at src\\main.rs:386:5:", "ReDSF.exe+0x12ab dsf::log::here (log.rs:40)", "12.5 km/h, 3 / 4, https://example.org", "AMD Radeon RX 9070, Vulkan 1.3.302"] { is(same, same); }
    }
    #[test] fn which_logs_are_reports() {
        for t in ["1.0  CRASH: 0xc0000005", "1.0  ended with a mistake: no card", "1.0  HANG: no picture for 5.1 s", "2.0  HANG: a\n3.0  it goes on, after 6 s\n9.0  HANG: b"] { assert!(bad(t), "{t}"); assert!(!bad(&format!("{t}\n{SENT}the crash report"))); }
        assert!(bad(&format!("1.0  PANIC: x\n1.0  {}", log::STOPPED))); for t in ["1.0  PANIC: caught\n9.0  ended", "2.0  HANG: a\n3.0  it goes on, after 6 s\n9.0  ended", "9.0  ended", "", "224.0  ReDSF 0.1.9 took the place of 0.1.8\n230.8  HANG: no picture for 5.3 s; last: driving"] { assert!(!bad(t), "{t}"); }
    }
    #[test] fn a_report_names_the_version_that_wrote_it() {
        for (log, v) in [("    0.001  ReDSF 0.1.8, the game beside, program 1\r\n    0.002  x", "0.1.8"), ("    0.001  something else", NOW), ("", NOW)] { assert_eq!(Json::parse(&report(log)).unwrap()["version"].str(), v, "{log}"); }
    }
    #[test] fn proper_json_and_not_too_long() {
        let j = Json::parse(&report(&format!("a \"b\" \\ \u{1}c\r\n{}", "é".repeat(MOST)))).unwrap(); assert!(j["log"].str().starts_with("a \"b\" \\ c\n") && j["log"].str().len() < MOST + 200); assert_eq!(j["kind"].str(), "crash");
        let j = Json::parse(&numbers(&Drive { look: "Modern, High".into(), size: (1920, 1080), seconds: 120., pictures: 12000. })).unwrap(); assert_eq!((j["minutes"].f(), j["fps"].f(), j["size"].str()), (2., 100., "1920x1080"));
    }
}
