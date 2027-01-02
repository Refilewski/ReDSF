//! The status on Discord: what is being done, with which car and where, the look of the picture, what the player has got, and two buttons (others see them, oneself does not). It goes to the Discord on this computer through its pipe or socket (`discord-ipc-0`), from a thread of its own, so a slow Discord never holds up the picture.
//! Protocol: discord.com/developers/docs/topics/rpc. Each message is a number (0 hello, 1 message, 2 end, 3 ping, 4 pong), a length and JSON. Nothing is sent when it is off, when Discord is not running or without the number of an application.
use std::{env, fs::{self, File}, io::{self, Read, Write}, path::PathBuf, sync::mpsc::*, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

/// The number of the application "ReDSF" from discord.com/developers/applications. Not a secret. Empty: no status
const APP: &str = "1587100373670297714";
/// Discord fetches the picture itself, so nothing has to be put into the application
const PICTURE: &str = "https://raw.githubusercontent.com/Refilewski/ReDSF/main/docs/icon.png";
const BUTTONS: [[&str; 2]; 2] = [["Download ReDSF", "https://github.com/Refilewski/ReDSF/releases/latest"], ["Discord server", "https://discord.gg/GfZVqTF85T"]];
const REST: Duration = Duration::from_secs(5); // Discord takes 5 changes in 20 seconds
const AGAIN: Duration = Duration::from_secs(30);

/// The number and the name of the pipe. DSF_DISCORD="number,name": another one, for check_window.py
fn app() -> Option<(String, String)> {
    if std::env::args().any(|a| a == "--host" || a == "--join") { return None; }
    if let Ok(s) = env::var("DSF_DISCORD") { let (a, p) = s.split_once(',')?; return Some((a.into(), p.into())); }
    (!APP.is_empty() && env::var_os("DSF_ASIDE").is_none()).then(|| (APP.into(), "discord-ipc-".into()))
}
pub fn ready() -> bool { app().is_some() }
fn note() -> Option<PathBuf> { crate::data::own("discord.txt") }

/// what: the first line; how: the second; got: over the picture; chase: the clock counts the chase and not the whole evening
#[derive(Clone, Default, PartialEq, Debug)] pub struct Now { pub what: String, pub how: String, pub got: String, pub chase: bool }
/// With the second it counts from
type Told = Option<(Now, u64)>;
fn clock() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
pub struct Discord { tell: Option<Sender<Told>>, said: Option<Now>, /* when the program and the last chase began */ since: [u64; 2], pub on: bool }
impl Discord {
    pub fn new() -> Discord {
        let on = note().and_then(|n| fs::read_to_string(n).ok()).is_none_or(|t| t.trim() != "off");
        let tell = app().map(|(app, pipe)| { let (tell, told) = channel(); thread::spawn(move || run(&app, &pipe, &told)); tell }); Discord { tell, said: None, since: [clock(); 2], on }
    }
    pub fn flip(&mut self) { self.on = !self.on; if let Some(n) = note() { let _ = fs::write(n, if self.on { "on" } else { "off" }); } }
    /// What is going on. Only changes are sent
    pub fn say(&mut self, now: Now) {
        let now = self.on.then_some(now); if now == self.said { return; } let hunted = |n: &Option<Now>| n.as_ref().is_some_and(|n| n.chase); if hunted(&now) && !hunted(&self.said) { self.since[1] = clock(); }
        self.said = now.clone(); if let Some(t) = &self.tell { let _ = t.send(now.map(|n| { let s = self.since[n.chase as usize]; (n, s) })); }
    }
}

fn run(app: &str, pipe: &str, told: &Receiver<Told>) {
    let mut line: Option<File> = None; let mut tried: Option<Instant> = None; let mut n = 0u64; let Ok(mut now) = told.recv() else { return }; let mut sent = false;
    loop {
        while let Ok(x) = told.try_recv() { now = x; sent = false; }
        if !sent {
            if line.is_none() && now.is_some() && tried.is_none_or(|t| t.elapsed() > AGAIN) { tried = Some(Instant::now()); line = (0..10).find_map(|i| hello(app, &format!("{pipe}{i}")).ok()); }
            if let Some(f) = &mut line { n += 1; match write(f, 1, &activity(&now, n)).and_then(|_| answer(f)) { Ok(()) => sent = true, Err(_) => line = None } } else if now.is_none() { sent = true; }
        }
        // asleep until something changes; without Discord it looks again now and then
        match told.recv_timeout(if sent { Duration::from_secs(3600) } else { REST }) { Ok(x) => { now = x; sent = false; if line.is_some() { thread::sleep(REST); } } Err(RecvTimeoutError::Timeout) => {} Err(RecvTimeoutError::Disconnected) => return }
    }
}
fn hello(app: &str, pipe: &str) -> io::Result<File> { let mut f = crate::system::pipe(pipe)?; write(&mut f, 0, &format!(r#"{{"v":1,"client_id":"{}"}}"#, text(app)))?; answer(&mut f)?; Ok(f) }
fn write(f: &mut File, kind: u32, json: &str) -> io::Result<()> { let mut b = kind.to_le_bytes().to_vec(); b.extend((json.len() as u32).to_le_bytes()); b.extend(json.as_bytes()); f.write_all(&b) }
fn answer(f: &mut File) -> io::Result<()> {
    loop {
        let mut head = [0; 8]; f.read_exact(&mut head)?; let word = |i: usize| u32::from_le_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]); let size = word(4) as usize; if size > 1 << 20 { return Err(io::ErrorKind::InvalidData.into()); }
        let mut body = vec![0; size]; f.read_exact(&mut body)?; match word(0) { 3 => write(f, 4, &String::from_utf8_lossy(&body))?, 2 => return Err(io::ErrorKind::ConnectionAborted.into()), _ => return Ok(()) }
    }
}
/// Safe inside quotation marks. Discord wants from 2 to 128 letters in a line
fn text(s: &str) -> String { s.chars().take(120).flat_map(|c| match c { '"' | '\\' => vec!['\\', c], c if c.is_control() => vec![' '], c => vec![c] }).collect() }
fn activity(now: &Told, n: u64) -> String {
    let buttons = BUTTONS.map(|[a, b]| format!(r#"{{"label":"{a}","url":"{b}"}}"#)).join(",");
    let what = now.as_ref().map_or("null".into(), |(w, since)| format!(r#"{{"details":"{}","state":"{}","timestamps":{{"start":{since}}},"assets":{{"large_image":"{PICTURE}","large_text":"{}"}},"buttons":[{buttons}]}}"#, text(&w.what), text(&w.how), text(&w.got)));
    format!(r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{},"activity":{what}}},"nonce":"{n}"}}"#, std::process::id())
}

#[cfg(test)] mod tests {
    use super::*; use crate::json::Json;
    #[test] fn a_status_is_proper_json() {
        let j = Json::parse(&activity(&Some((Now { what: "A \"fast\" \\ car\n".into(), how: "Modern".into(), got: "3 tokens".into(), chase: false }, 7)), 1)).unwrap(); let a = &j["args"]["activity"]; assert_eq!((a["details"].str(), a["state"].str(), a["timestamps"]["start"].f()), ("A \"fast\" \\ car ", "Modern", 7.)); assert_eq!(a["assets"]["large_text"].str(), "3 tokens"); assert!(BUTTONS.iter().all(|b| b[0].len() <= 32)); // Discord takes no longer ones
        assert!(Json::parse(&activity(&None, 2)).unwrap()["args"]["activity"].is_null());
    }
}
