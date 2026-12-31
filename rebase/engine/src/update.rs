//! A new version of ReDSF: at a start of the window it asks GitHub for the latest release, and the menu (`Page::Update`) asks the player: yes, no, never again. Only a yes downloads anything.
//! The package is checked against the SHA-256 that GitHub gives for it, then the files of the program change places: the new ones beside the program, the old ones into the folder previous-version, from where "Back to the version before" (About) takes them. Settings, saves and mods are not in a package, so they stay.
//! A release without a package for this system (macOS until now), a program built from the source or one in a folder that cannot be written only gets a word that there is a new version.
//! GitHub sees what it sees of every visitor (the internet address), nothing else is sent. The system's own curl and tar do the work, as in telemetry.rs. "Never again" is kept in updates.txt beside the program.
//! DSF_UPDATE: another address, for check_update.py. Tests beside the screen (DSF_ASIDE) never ask the real one
use crate::{json::Json, log, origin::sha256}; use std::{env, fs, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Mutex, OnceLock}, time::Duration};

const FROM: &str = "https://api.github.com/repos/Refilewski/ReDSF/releases/latest";
const PAGES: &str = "https://github.com/Refilewski/ReDSF/releases";
const MOST: u64 = 300 << 20; // bytes of a package
const NOW: &str = env!("CARGO_PKG_VERSION");
const PROGRAM: &str = if cfg!(windows) { "ReDSF.exe" } else { "ReDSF" };
const OLD: &str = "previous-version"; const WORK: &str = "update"; const NAME: &str = "version.txt"; // which version lies in OLD

#[derive(Clone, PartialEq, Debug)] struct File { name: String, url: String, size: u64, sum: String }
/// What the latest release is. No file: there is no package for this system
#[derive(Clone, PartialEq, Debug)] pub struct News { pub version: String, file: Option<File> }
/// Ready: downloaded, checked and unpacked, only the change of the files is left
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Step { Nothing, Found, Loading, Ready, Failed }
/// Why the program does not do it itself
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Can { Yes, NoBuild, ByHand }
/// What a row of the menu does
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Do { Yes, No, Never, Look, Page, Restart, Back }
struct State { step: Step, news: Option<News>, can: Can, asked: bool }
static STATE: Mutex<State> = Mutex::new(State { step: Step::Nothing, news: None, can: Can::Yes, asked: false });
fn state() -> std::sync::MutexGuard<'static, State> { STATE.lock().unwrap_or_else(|e| e.into_inner()) }

/// Where the program is. Asked once: on Linux the system follows a file that was moved, so after a change it would name the old one
pub fn program() -> Option<&'static Path> { static P: OnceLock<Option<PathBuf>> = OnceLock::new(); P.get_or_init(|| crate::system::program().ok()).as_deref() }
fn home() -> Result<&'static Path, String> { program().and_then(Path::parent).ok_or("the program does not know where it is".into()) }
fn other() -> Option<String> { env::var("DSF_UPDATE").ok().filter(|s| !s.is_empty()) }
fn from() -> Option<String> { if cfg!(target_os = "android") { return None; } /* an app cannot replace itself */ other().or_else(|| env::var_os("DSF_ASIDE").is_none().then(|| FROM.into())) }
fn note() -> Option<PathBuf> { crate::data::own("updates.txt") }
/// May it look for new versions at a start
pub fn on() -> bool { !note().and_then(|n| fs::read_to_string(n).ok()).is_some_and(|t| t.trim() == "never") }
pub fn choose(on: bool) -> Result<(), String> { let n = note().ok_or("the program does not know where it is")?; fs::write(&n, if on { "ask" } else { "never" }).map_err(|e| format!("{}: {e}", n.display())) }

/// The part of a package's name that stands for this system (release.py)
fn system() -> String { format!("{}-{}", env::consts::OS, match env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", a => a }) }
/// 0.1.2-alpha.1 < 0.1.2 < 0.1.2-r1 < 0.1.3. None: not a version of ours
fn rank(v: &str) -> Option<([u32; 3], i32, u32)> {
    let (main, end) = v.split_once('-').map_or((v, ""), |(a, b)| (a, b)); let mut n = main.split('.').map(|x| x.parse::<u32>().ok()); let three = [n.next()??, n.next()??, n.next()??]; if n.next().is_some() { return None; }
    let last = |t: &str| if t.is_empty() { Some(0) } else { t.trim_start_matches('.').parse().ok() };
    Some(if end.is_empty() { (three, 0, 0) } else if let Some(r) = end.strip_prefix("alpha") { (three, -3, last(r)?) } else if let Some(r) = end.strip_prefix("beta") { (three, -2, last(r)?) } else if let Some(r) = end.strip_prefix("rc") { (three, -1, last(r)?) } else { (three, 1, last(end.strip_prefix('r')?)?) })
}
fn newer(a: &str, than: &str) -> bool { matches!((rank(a), rank(than)), (Some(a), Some(b)) if a > b) }

/// What GitHub's answer says. Only a file of ours, under the name that release.py gives it, and only with a sum to check it by
fn read(text: &str, system: &str, trusted: &str) -> Result<News, String> {
    let j = Json::parse(text)?; let version = j["tag_name"].str().trim_start_matches('v').to_string(); if rank(&version).is_none() { return Err(format!("not a version: {version:?}")); }
    let name = format!("ReDSF-{version}-{system}.{}", if system.starts_with("windows") { "zip" } else { "tar.gz" });
    let file = j["assets"].arr().iter().find(|a| a["name"].str() == name).and_then(|a| {
        let (url, sum, size) = (a["browser_download_url"].str(), a["digest"].str().strip_prefix("sha256:")?, a["size"].f() as u64);
        (url.starts_with(trusted) && sum.len() == 64 && sum.bytes().all(|c| c.is_ascii_hexdigit()) && (1..MOST).contains(&size)).then(|| File { name: name.clone(), url: url.into(), size, sum: sum.to_lowercase() })
    });
    Ok(News { version, file })
}
fn tool(name: &str) -> Result<Command, String> { let mut c = Command::new(if cfg!(windows) { PathBuf::from(env::var_os("SystemRoot").ok_or("no folder of Windows")?).join("System32").join(format!("{name}.exe")) } else { name.into() }); c.stdin(Stdio::null()); crate::system::quiet(&mut c); Ok(c) }
fn curl(url: &str, more: &[&str]) -> Result<Vec<u8>, String> {
    let how = if other().is_some() { "=http,https" } else { "=https" }; let mut c = tool("curl")?; // -q: not the user's own settings of curl
    let o = c.args(["-q", "--silent", "--show-error", "--fail", "--location", "--proto", how, "--proto-redir", how, "--connect-timeout", "15", "--user-agent", "ReDSF"]).args(more).arg(url).output().map_err(|e| format!("curl: {e}"))?;
    if o.status.success() { Ok(o.stdout) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
}
/// Built from the source here, with the game inside, an application of macOS (signed as a whole), or in a folder that belongs to somebody else
fn by_hand() -> bool {
    let Ok(h) = home() else { return true }; if crate::bundle::whole() || h.ends_with("Contents/MacOS") || program().and_then(Path::file_name).is_none_or(|n| n != PROGRAM) || h.ancestors().take(4).any(|d| d.join("Cargo.toml").is_file()) { return true; }
    let try_ = h.join(format!("update-{}.tmp", std::process::id())); let ok = fs::write(&try_, b"").is_ok(); let _ = fs::remove_file(&try_); !ok
}

/// Asks GitHub. None: this is the newest
fn look() -> Result<Option<News>, String> {
    let url = from().ok_or("not asked in a test")?; let t = curl(&url, &["--max-time", "20", "--header", "Accept: application/vnd.github+json"])?; let trusted = if other().is_some() { "http".into() } else { format!("{PAGES}/download/") };
    let n = read(&String::from_utf8_lossy(&t), &system(), &trusted)?; log::note(&format!("latest version on GitHub: {}, package for {}: {}", n.version, system(), n.file.as_ref().map_or("none", |f| &f.name))); if !newer(&n.version, NOW) { return Ok(None); }
    let mut s = state(); s.can = if n.file.is_none() { Can::NoBuild } else if by_hand() { Can::ByHand } else { Can::Yes }; s.news = Some(n.clone()); s.step = Step::Found; Ok(Some(n))
}
/// At a start of the window, beside everything else. Without the internet nothing happens
pub fn begin() { program(); if from().is_some() && on() { again(); } }
fn again() { std::thread::spawn(|| if let Err(e) = look() { log::note(&format!("no look for a new version: {e}")); }); }
/// The switch under About. Switched on it looks at once
pub fn flip() -> Result<(), String> { let to = !on(); choose(to)?; if to && from().is_some() && step() == Step::Nothing { again(); } Ok(()) }

pub fn step() -> Step { state().step }
pub fn can() -> Can { state().can }
pub fn version() -> Option<String> { state().news.as_ref().map(|n| n.version.clone()) }
/// Is there something to ask that was not asked yet in this start
pub fn news() -> bool { let s = state(); s.step == Step::Found && !s.asked }
pub fn asked() { state().asked = true; }
/// How much of the package is here, 0 to 1
pub fn part() -> f64 { let Some(f) = state().news.as_ref().and_then(|n| n.file.clone()) else { return 0. }; home().ok().and_then(|h| fs::metadata(h.join(WORK).join(&f.name)).ok()).map_or(0., |m| (m.len() as f64 / f.size as f64).min(1.)) }

/// The player said yes
pub fn fetch() {
    { let mut s = state(); if !matches!(s.step, Step::Found | Step::Failed) || s.can != Can::Yes { return; } s.step = Step::Loading; }
    std::thread::spawn(|| { let r = load(); state().step = if let Err(e) = r { log::note(&format!("the update did not work: {e}")); Step::Failed } else { Step::Ready }; });
}
fn load() -> Result<(), String> {
    let f = state().news.as_ref().and_then(|n| n.file.clone()).ok_or("nothing to download")?; let work = home()?.join(WORK); let to = work.join(&f.name); let new = work.join("new"); clear(&work)?; fs::create_dir_all(&new).map_err(|e| format!("{}: {e}", new.display()))?;
    log::note(&format!("downloads {} ({} bytes)", f.url, f.size)); curl(&f.url, &["--max-filesize", &MOST.to_string(), "--speed-limit", "1000", "--speed-time", "60", "--output", &to.to_string_lossy()])?;
    let b = fs::read(&to).map_err(|e| format!("{}: {e}", to.display()))?; let sum = sha256(&b); if b.len() as u64 != f.size || sum != f.sum { let _ = clear(&work); return Err(format!("the file is not the one of the release: {} bytes, SHA-256 {sum}", b.len())); }
    let o = tool("tar")?.arg("-xf").arg(&to).arg("-C").arg(&new).output().map_err(|e| format!("tar: {e}"))?; if !o.status.success() { return Err(format!("tar: {}", String::from_utf8_lossy(&o.stderr).trim())); } let _ = fs::remove_file(&to);
    let inside = new.join("ReDSF"); if inside.is_dir() { let flat = work.join("flat"); fs::rename(&inside, &flat).and_then(|_| fs::remove_dir(&new)).and_then(|_| fs::rename(&flat, &new)).map_err(|e| format!("{}: {e}", new.display()))?; } // the packages for Linux have a folder of their own
    files(&new).map(|_| ())
}
/// Only folders that this file has made. Something may still hold a file for a moment: the program that has just ended, a virus scanner
fn clear(d: &Path) -> Result<(), String> { let mut left = 20; loop { match fs::remove_dir_all(d) { Ok(()) => return Ok(()), Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()), Err(e) if left == 0 => return Err(format!("{}: {e}", d.display())), Err(_) => { left -= 1; std::thread::sleep(Duration::from_millis(100)); } } } }
/// The files of a version, the program itself last
fn files(d: &Path) -> Result<Vec<String>, String> {
    let mut all = vec![]; for e in fs::read_dir(d).map_err(|e| format!("{}: {e}", d.display()))? { let e = e.map_err(|e| e.to_string())?; let n = e.file_name().to_string_lossy().into_owned(); if !e.file_type().is_ok_and(|t| t.is_file()) { return Err(format!("{n} does not belong in a package")); } if n != NAME { all.push(n); } }
    if !all.iter().any(|n| n == PROGRAM) { return Err(format!("{PROGRAM} is not in the package")); } all.sort_by_key(|n| (n == PROGRAM, n.clone())); Ok(all)
}
/// Puts the files of `new` into `home` and those they replace into `old`. A program that runs can be moved, also on Windows. When one file cannot be moved, everything goes back to where it was
fn swap(new: &Path, home: &Path, old: &Path) -> Result<(), String> {
    let all = files(new)?; clear(old)?; fs::create_dir_all(old).map_err(|e| format!("{}: {e}", old.display()))?; let mut done: Vec<(PathBuf, PathBuf)> = vec![];
    for n in &all { let (a, b, c) = (new.join(n), home.join(n), old.join(n)); let steps = if b.exists() { vec![(b.clone(), c), (a, b)] } else { vec![(a, b)] };
        for (x, y) in steps { if let Err(e) = fs::rename(&x, &y) { for (x, y) in done.iter().rev() { if let Err(e) = fs::rename(y, x) { log::note(&format!("{} stays in {}: {e}", x.display(), y.display())); } } return Err(format!("{}: {e}", x.display())); } done.push((x, y)); } } Ok(())
}
/// The new version takes its place. The program has to start anew at once afterwards
pub fn install() -> Result<(), String> {
    if step() != Step::Ready { return Err("there is no new version to put in place".into()); } let h = home()?; let r = swap(&h.join(WORK).join("new"), h, &h.join(OLD)); if let Err(e) = r { state().step = Step::Failed; return Err(e); }
    let _ = fs::write(h.join(OLD).join(NAME), NOW); let _ = clear(&h.join(WORK)); log::note(&format!("ReDSF {} took the place of {NOW}", version().unwrap_or_default())); Ok(())
}
/// The version that can be brought back
pub fn before() -> Option<String> { let o = home().ok()?.join(OLD); if !o.join(PROGRAM).is_file() { return None; } fs::read_to_string(o.join(NAME)).ok().map(|t| t.trim().to_string()).filter(|v| rank(v).is_some()) }
/// Back to it; the one of now can be brought back in the same way
pub fn back() -> Result<(), String> {
    let was = before().ok_or("there is no version before this one")?; let h = home()?; let (work, old) = (h.join(WORK), h.join(OLD)); clear(&work)?; fs::create_dir_all(&work).map_err(|e| e.to_string())?; let new = work.join("new"); fs::rename(&old, &new).map_err(|e| format!("{}: {e}", old.display()))?;
    if let Err(e) = swap(&new, h, &old) { let _ = clear(&old); let _ = fs::rename(&new, &old); return Err(e); } let _ = fs::write(old.join(NAME), NOW); let _ = clear(&work); log::note(&format!("back to ReDSF {was} from {NOW}")); Ok(())
}
/// The program that lies there now, as if the player had started it
pub fn start() -> Result<(), String> { Command::new(program().ok_or("the program does not know where it is")?).spawn().map(|_| ()).map_err(|e| e.to_string()) }
/// The page of the new version, in the player's browser
pub fn open() {
    let url = version().map_or(PAGES.into(), |v| format!("{PAGES}/tag/v{v}")); let _ = Command::new(if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" }).arg(url).spawn();
}

/// ReDSF.exe --update [look | back]: the same without the window
pub fn run(a: &[String]) -> Result<(), String> {
    match a.first().map(|s| s.as_str()) { Some("back") => { let v = before(); back()?; println!("Back to ReDSF {}", v.unwrap_or_default()); return Ok(()); } Some("look") | None => {} Some(x) => return Err(format!("--update {x}: only look and back")) }
    let Some(n) = look()? else { println!("ReDSF {NOW} is the newest version"); return Ok(()) }; println!("ReDSF {} is on GitHub, this is {NOW}", n.version);
    match can() { Can::NoBuild => { println!("There is no package for {}: {PAGES}", system()); return Ok(()); } Can::ByHand => { println!("This copy was built or installed in another way: update it there"); return Ok(()); } Can::Yes => {} } if !a.is_empty() { return Ok(()); }
    load()?; state().step = Step::Ready; install()?; println!("ReDSF {} is in its place", n.version); Ok(())
}
/// For pictures of the page without the internet (--menu update, DSF_UPDATE_PAGE=found, none, hand, loading, ready or failed)
pub fn pretend() {
    let Ok(p) = env::var("DSF_UPDATE_PAGE") else { return }; let mut s = state(); s.news = Some(News { version: "9.9.9".into(), file: None }); s.asked = true; s.can = match p.as_str() { "none" => Can::NoBuild, "hand" => Can::ByHand, _ => Can::Yes }; s.step = match p.as_str() { "loading" => Step::Loading, "ready" => Step::Ready, "failed" => Step::Failed, _ => Step::Found };
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn which_is_newer() {
        let up = ["0.1.2-alpha.1", "0.1.2-alpha.2", "0.1.2-beta.1", "0.1.2", "0.1.2-r1", "0.1.2-r2", "0.1.3", "0.1.10", "0.2.0", "1.0.0"]; for (i, a) in up.iter().enumerate() { for (j, b) in up.iter().enumerate() { assert_eq!(newer(a, b), i > j, "{a} {b}"); } }
        for no in ["", "1", "1.2", "1.2.3.4", "0.1.x", "0.1.4-foo", "0.1.4/../x"] { assert!(!newer(no, "0.0.1"), "{no}"); } assert!(rank(NOW).is_some(), "Cargo.toml: {NOW}");
    }
    #[test] fn only_our_packages() {
        let sum = "AB".repeat(32); let answer = |name: &str, url: &str, digest: &str| format!(r#"{{"tag_name":"v0.2.0","assets":[{{"name":"{name}","browser_download_url":"{url}","digest":"{digest}","size":1000}}]}}"#); let at = "https://github.com/Refilewski/ReDSF/releases/download/"; let (good, url, d) = ("ReDSF-0.2.0-windows-x64.zip", format!("{at}v0.2.0/ReDSF-0.2.0-windows-x64.zip"), format!("sha256:{sum}"));
        let n = read(&answer(good, &url, &d), "windows-x64", at).unwrap(); assert_eq!(n.version, "0.2.0"); assert_eq!(n.file.unwrap().sum, sum.to_lowercase());
        for (t, s) in [(answer(good, &url, &d), "macos-arm64"), (answer("other.zip", &url, &d), "windows-x64"), (answer(good, "https://example.org/a.zip", &d), "windows-x64"), (answer(good, &url, ""), "windows-x64"), (answer(good, &url, "sha256:12"), "windows-x64")] { assert_eq!(read(&t, s, at).unwrap().file, None, "{t}"); }
        assert!(read(r#"{"message":"Not Found"}"#, "windows-x64", at).is_err() && read("<html>", "windows-x64", at).is_err());
    }
    /// Files change places, and go back when one of them cannot be moved
    #[test] fn files_change_places() {
        let d = env::temp_dir().join(format!("redsf-update-{}", std::process::id())); let _ = fs::remove_dir_all(&d); let (new, home, old) = (d.join("new"), d.join("home"), d.join("old")); let put = |p: &Path, t: &str| { fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, t).unwrap(); }; let is = |p: PathBuf| fs::read_to_string(p).unwrap_or("-".into());
        put(&new.join(PROGRAM), "2"); put(&new.join("a.txt"), "2"); put(&new.join("b.txt"), "2"); put(&home.join(PROGRAM), "1"); put(&home.join("a.txt"), "1"); put(&home.join("graphics.txt"), "mine");
        swap(&new, &home, &old).unwrap(); assert_eq!([is(home.join(PROGRAM)), is(home.join("a.txt")), is(home.join("b.txt")), is(home.join("graphics.txt")), is(old.join(PROGRAM)), is(old.join("a.txt")), is(old.join("b.txt"))], ["2", "2", "2", "mine", "1", "1", "-"]);
        put(&new.join(PROGRAM), "3"); put(&new.join("a.txt"), "3"); put(&new.join("z.txt"), "3"); fs::create_dir_all(home.join("z.txt/full")).unwrap(); fs::create_dir_all(old.join("x")).unwrap(); let block = home.join("z.txt/full"); // a folder where a file should go: it is moved away, so block that by holding it open below
        let held = fs::read_dir(&block).unwrap(); let _ = swap(&new, &home, &old); drop(held); assert!(["2", "3"].contains(&is(home.join(PROGRAM)).as_str())); assert_eq!(is(home.join("a.txt")), is(home.join(PROGRAM)), "half a version");
        fs::remove_file(new.join(PROGRAM)).ok(); put(&new.join("a.txt"), "4"); assert!(swap(&new, &home, &old).is_err() && is(home.join("a.txt")) != "4", "a package without the program"); fs::remove_dir_all(&d).unwrap();
    }
}
