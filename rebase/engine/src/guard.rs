//! What a mod may bring. Its folder is looked through before anything in it is read, at every start: no programs under any name, no links out of the folder, no sizes that fill the memory. docs/MODS.md, "Protection"
//! It is a guard against known ways, not a proof: a mistake in a reader can still be there. So the readers check everything themselves too (carfile.rs, `picture` here), and their tests feed them damaged files.
use std::{fs, io::Read, path::Path};

/// Of one mod: files, bytes, folders inside folders. The largest car known here has 40 MB, a texture of 16384x16384 with its smaller levels 358 MB
pub const FILES: usize = 20_000; pub const BYTES: u64 = 8 << 30; pub const ONE: u64 = 512 << 20; pub const DEEP: usize = 6; pub const TEXT: u64 = 1 << 20;
/// What a system starts, installs or loads when somebody opens it
const PROGRAMS: &[&str] = &["exe", "dll", "com", "scr", "pif", "cpl", "ocx", "sys", "drv", "msi", "msp", "msix", "appx", "bat", "cmd", "ps1", "psm1", "psd1", "ps1xml", "vbs", "vbe", "js", "jse", "mjs", "wsf", "wsh", "wsc", "sct", "hta", "chm", "hlp", "lnk", "url", "website", "scf", "reg", "inf", "jar", "class", "jnlp", "py", "pyw", "pyc", "pyz", "rb", "pl", "php", "sh", "bash", "zsh", "command", "desktop", "appimage", "app", "dmg", "pkg", "deb", "rpm", "so", "dylib", "asi", "node", "gadget", "application", "appref-ms", "library-ms", "search-ms", "settingcontent-ms", "msc", "iso", "img", "vhd", "vhdx", "docm", "xlsm", "luac"];
/// How programs begin, whatever their file is called: Windows, Linux, macOS (four ways, and several in one), a script that names its program, compiled Lua, a link of Windows
const STARTS: &[&[u8]] = &[b"MZ", b"\x7fELF", b"\xfe\xed\xfa\xce", b"\xfe\xed\xfa\xcf", b"\xce\xfa\xed\xfe", b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe", b"#!", b"\x1bLua", b"\x4c\x00\x00\x00\x01\x14\x02\x00"];

/// Text of somebody else, for the menu and the log: one line, nothing that is not seen, not longer than `most`
pub fn tame(t: &str, most: usize) -> String { t.chars().filter(|c| !c.is_control() && !matches!(*c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')).take(most).collect() }
pub fn program(name: &str) -> bool { let n = name.trim_end_matches(['.', ' ']); n.rsplit_once('.').is_some_and(|(_, e)| PROGRAMS.contains(&e.trim().to_lowercase().as_str())) }
/// A text of a mod, not longer than it may be
pub fn text(f: &Path) -> Option<String> { let mut b = vec![]; fs::File::open(f).ok()?.take(TEXT).read_to_end(&mut b).ok()?; Some(String::from_utf8_lossy(&b).into_owned()) }

/// Everything because of which a mod is not taken, at most ten. Nothing: it may be read
pub fn look(dir: &Path) -> Vec<String> { let mut l = vec![]; if fs::symlink_metadata(dir).is_ok_and(|m| m.file_type().is_symlink()) { return vec!["A mod may hold no links: its own folder".into()]; } let (mut files, mut bytes) = (0, 0); walk(dir, dir, 0, &mut files, &mut bytes, &mut l); l.truncate(10); l }
fn walk(top: &Path, dir: &Path, deep: usize, files: &mut usize, bytes: &mut u64, l: &mut Vec<String>) {
    let short = |p: &Path| tame(&p.strip_prefix(top).unwrap_or(p).to_string_lossy().replace('\\', "/"), 80); let Ok(all) = fs::read_dir(dir) else { return l.push(format!("Cannot be read: {}", short(dir))) };
    for e in all {
        if l.len() >= 10 { return; } let Ok(e) = e else { return l.push(format!("Cannot be read: {}", short(dir))) }; let p = e.path(); let name = e.file_name().to_string_lossy().into_owned();
        *files += 1; if *files > FILES { return l.push("Too many files in it".into()); }
        let Ok(m) = fs::symlink_metadata(&p) else { l.push(format!("Cannot be read: {}", short(&p))); continue }; let kind = m.file_type();
        if kind.is_symlink() { l.push(format!("A mod may hold no links: {}", short(&p))); continue; } // never followed; on Windows also junctions
        if program(&name) { l.push(format!("A mod may hold no programs: {}", short(&p))); continue; }
        if kind.is_dir() { if deep + 1 >= DEEP { l.push(format!("Too many folders in folders: {}", short(&p))); } else { walk(top, &p, deep + 1, files, bytes, l); } continue; }
        if !kind.is_file() { l.push(format!("Not an ordinary file: {}", short(&p))); continue; } // a pipe or a device would hold the program up
        if m.len() > ONE { l.push(format!("Too large: {}", short(&p))); continue; } *bytes += m.len(); if *bytes > BYTES { return l.push("Too large as a whole".into()); }
        let mut b = vec![]; if fs::File::open(&p).and_then(|f| f.take(8).read_to_end(&mut b)).is_err() { l.push(format!("Cannot be read: {}", short(&p))); } else if STARTS.iter().any(|s| b.starts_with(s)) { l.push(format!("A mod may hold no programs: {}", short(&p))); }
    }
}

/// Why a picture of a mod cannot go to the card. None: it can
pub fn picture(b: &[u8]) -> Option<String> {
    if b.len() < 128 || !b.starts_with(b"DDS ") { return Some("not a DDS file".into()); } let n = |o: usize| crate::pack::u32_(b, o) as usize; let (h, w) = (n(12), n(16)); let block = match &b[84..88] { b"DXT1" => 8, b"DXT5" => 16, k => return Some(format!("saved as {}: it has to be DXT1 (BC1), or DXT5 (BC3) with alpha", tame(&String::from_utf8_lossy(k), 4))) };
    if !(1..=16384).contains(&w) || !(1..=16384).contains(&h) { return Some(format!("a size of {w}x{h}")); } if n(28) > 15 { return Some(format!("{} levels", n(28))); }
    let need = 128 + w.div_ceil(4) * h.div_ceil(4) * block; if b.len() < need { return Some(format!("ends too early: {} bytes instead of {need}", b.len())); } None
}

/// A file that a film from somebody else names: only one on this computer. Another computer (`\\name\…`) would be told who asks, and ffmpeg takes addresses of the network too
pub fn here(f: &str) -> Result<(), String> { let g = f.replace('\\', "/"); let drive = g.len() > 2 && g.as_bytes()[1] == b':' && g.as_bytes()[0].is_ascii_alphabetic(); let rest = if drive { &g[2..] } else { &g[..] }; if g.starts_with("//") || rest.contains(':') || g.starts_with('-') { Err(format!("{}: only a file on this computer", tame(f, 80))) } else { Ok(()) } }
/// The name of a drive that was kept, or a cutscene
pub fn drive(n: &str) -> Result<(), String> { let m = n.strip_prefix("scene:").unwrap_or(n); if m.contains(['/', '\\', ':']) || m.contains("..") { Err(format!("take {}: a name, not a path", tame(n, 80))) } else { Ok(()) } }

#[cfg(test)] pub mod tests {
    use super::*;
    /// Numbers that look like chance and are the same every time
    pub struct Dice(pub u64); impl Dice { pub fn next(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n.max(1) as u64) as usize } }
    /// Damages a file in the ways that readers trip over: single bytes, lengths and counts of the largest and smallest kind, cut, doubled
    pub fn hurt(b: &[u8], d: &mut Dice) -> Vec<u8> {
        let mut c = b.to_vec(); for _ in 0..1 + d.next(4) { if c.len() < 8 { break; } let at = d.next(c.len() - 4); match d.next(6) { 0 => c[at] = d.next(256) as u8, 1 => c[at..at + 4].copy_from_slice(&[0u32, 1, u32::MAX, i32::MAX as u32, 0x8000_0000, 0x4000_0000][d.next(6)].to_le_bytes()), 2 => c[at..at + 4].copy_from_slice(&[f32::NAN, f32::INFINITY, 1e38, -1e38, 1e-40][d.next(5)].to_le_bytes()), 3 => c.truncate(at), 4 => { let n = d.next(64).min(c.len() - at); let p = c[at..at + n].to_vec(); c.splice(at..at, p); } _ => c[at] ^= 1 << d.next(8) } } c
    }
    fn folder(n: &str) -> std::path::PathBuf { let d = std::env::temp_dir().join(format!("redsf-guard-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(d.join("textures")).unwrap(); fs::write(d.join("mod.txt"), "name = x").unwrap(); d }
    #[test] fn a_good_mod_is_taken() { let d = folder("good"); fs::write(d.join("textures/0000000000000001.dds"), b"DDS ").unwrap(); fs::write(d.join("read me.md"), "Made with a program.exe").unwrap(); fs::write(d.join("empty.txt"), "").unwrap(); let l = look(&d); fs::remove_dir_all(&d).unwrap(); assert!(l.is_empty(), "{l:?}"); }
    #[test] fn harmful_mods_are_refused() {
        for (name, what) in [("run.exe", &b"x"[..]), ("RUN.ExE", b"x"), ("a.dll", b"x"), ("textures/a.bat", b"x"), ("a.ps1", b"x"), ("a.lnk", b"x"), ("a.asi", b"x"), ("photo.png.scr", b"x"), ("a.sh", b"x"), ("textures/0000000000000001.dds", b"MZ\x90\0"), ("about.txt", b"\x7fELF\x02"), ("about.txt", b"#!/bin/sh\n"), ("a.lua", b"\x1bLuaQ"), ("a.car", b"\xcf\xfa\xed\xfe")] {
            let d = folder("bad"); fs::write(d.join(name), what).unwrap(); let l = look(&d); fs::remove_dir_all(&d).unwrap(); assert!(l.len() == 1 && l[0].contains(name.rsplit('/').next().unwrap()), "{name}: {l:?}");
        }
        let d = folder("deep"); fs::create_dir_all(d.join("1/2/3/4/5/6/7")).unwrap(); let l = look(&d); fs::remove_dir_all(&d).unwrap(); assert_eq!(l.len(), 1);
        let d = folder("large"); fs::File::create(d.join("big.dds")).unwrap().set_len(ONE + 1).unwrap(); let l = look(&d); fs::remove_dir_all(&d).unwrap(); assert_eq!(l, ["Too large: big.dds"]);
        assert!(program("a.exe. .") && program("a. exe") && !program("exe") && !program("a.dds") && !program("a.lua"));
    }
    /// A folder of a mod that leads somewhere else, made without rights of an administrator: a junction on Windows
    #[test] fn links_are_not_followed() {
        let (d, away) = (folder("link"), folder("away")); fs::write(away.join("secret.txt"), "x").unwrap(); let to = d.join("cars");
        #[cfg(windows)] assert!(std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&to).arg(&away).output().unwrap().status.success());
        #[cfg(unix)] std::os::unix::fs::symlink(&away, &to).unwrap();
        let (l, own) = (look(&d), look(&to)); #[cfg(windows)] fs::remove_dir(&to).unwrap(); #[cfg(unix)] fs::remove_file(&to).unwrap(); let kept = away.join("secret.txt").is_file(); fs::remove_dir_all(&d).unwrap(); fs::remove_dir_all(&away).unwrap(); assert!(kept); assert_eq!(l, ["A mod may hold no links: cars"]); assert_eq!(own.len(), 1);
    }
    /// Whatever `picture` lets through can be drawn: every level that is sent lies inside the file
    #[test] fn damaged_pictures() {
        let mut b = vec![0u8; 128 + 8 * (16 + 4 + 1 + 1 + 1)]; b[..4].copy_from_slice(b"DDS "); b[12] = 16; b[16] = 16; b[28] = 5; b[84..88].copy_from_slice(b"DXT1"); assert_eq!(picture(&b), None); let mut d = Dice(7); let mut good = 0;
        for i in 0..20_000 { let mut c = if i % 2 == 0 { hurt(&b, &mut d) } else { let mut c = b.clone(); let at = [12, 16, 28, 84][d.next(4)]; c[at + d.next(4)] = d.next(256) as u8; c }; if picture(&c).is_none() { good += 1; let p = crate::pack::Dds { bytes: std::mem::take(&mut c) }; if p.w() * p.h() <= 1 << 20 { assert!(p.rgba().is_ok()); } } } assert!((100..19_900).contains(&good), "{good}");
        for at in [12, 16] { let mut c = b.clone(); c[at] = 0; assert!(picture(&c).is_some()); }
    }
    #[test] fn films_stay_here() {
        for good in ["C:/my music/a b.mp3", "C:\\music\\a.mp3", "music/a.mp3", "/home/a/b.ogg", "a-b.wav"] { assert!(here(good).is_ok(), "{good}"); } for bad in ["http://x.y/a.mp3", "https://x", "\\\\x\\y\\a.mp3", "//x/y", "\\/x/y", "concat:a|b", "file:a", "C:/a:b", "-i", "tcp://1.2.3.4:5"] { assert!(here(bad).is_err(), "{bad}"); }
        for good in ["a", "my drive 2", "scene:66"] { assert!(drive(good).is_ok()); } for bad in ["../a", "C:/a", "\\\\x\\y", "scene:../a", "a/b"] { assert!(drive(bad).is_err(), "{bad}"); }
    }
    #[test] fn text_for_the_menu() { assert_eq!(tame("a\nb\u{202e}exe\0", 40), "abexe"); assert_eq!(tame("abcdef", 3), "abc"); }
}
