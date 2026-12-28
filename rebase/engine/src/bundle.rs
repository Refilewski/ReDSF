//! One program with everything inside: the files of the game and the larger textures glued to the end of ReDSF.exe and read from there, never unpacked.
//! `ReDSF.exe --pack file.exe` makes it. It holds the data of the user's own copy of the game, so it is for the user only, not for sending.
//!   the program; the files, each from a multiple of 4096; the list, "path \t position \t size \n"; u64 position and u64 size of the list, MARK
use crate::pack::{u64_, Res};
use std::{collections::HashMap, env, fs::{self, File}, io::{self, BufWriter, Write}, path::{Path, PathBuf}, sync::OnceLock};

const MARK: &[u8; 16] = b"DSF, all inside1";
/// Stands for the folder of the game; no real path can have such a name
const ROOT: &str = "|inside|";
/// Windows does not start programs of 4 GiB or more
const MOST: u64 = u32::MAX as u64;

struct Inside { exe: PathBuf, list: HashMap<String, (u64, u64)> }
fn inside() -> Option<&'static Inside> {
    static ALL: OnceLock<Option<Inside>> = OnceLock::new();
    ALL.get_or_init(|| {
        let exe = env::current_exe().ok()?; let f = File::open(&exe).ok()?; let size = f.metadata().ok()?.len(); let read = |at: u64, n: usize| -> Option<Vec<u8>> { let mut b = vec![0; n]; let mut done = 0; while done < n { match crate::system::read_at(&f, &mut b[done..], at + done as u64).ok()? { 0 => return None, k => done += k } } Some(b) };
        let end = read(size.checked_sub(32)?, 32)?; if &end[16..] != MARK { return None; } let (at, n) = (u64_(&end, 0), u64_(&end, 8)); if at.checked_add(n)? != size - 32 { return None; }
        let list = String::from_utf8(read(at, n as usize)?).ok()?.lines().filter_map(|l| { let mut p = l.split('\t'); Some((p.next()?.to_string(), (p.next()?.parse().ok()?, p.next()?.parse().ok()?))) }).collect(); Some(Inside { exe, list })
    }).as_ref()
}
pub fn whole() -> bool { inside().is_some() }
/// The folder of the game, or one in it, when everything is inside
pub fn folder(sub: &str) -> Option<PathBuf> { inside().map(|_| Path::new(ROOT).join(sub)) }
fn place(path: &Path) -> Option<(&'static Path, u64, u64)> { let p = path.strip_prefix(ROOT).ok()?.to_str()?.replace('\\', "/"); let i = inside()?; i.list.get(&p).map(|q| (i.exe.as_path(), q.0, q.1)) }
pub fn has(path: &Path) -> bool { place(path).is_some() }
/// A file, where it begins and its size
pub fn open(path: &Path) -> io::Result<(File, u64, u64)> { match place(path) { Some((exe, at, size)) => Ok((File::open(exe)?, at, size)), None => { let f = File::open(crate::system::real(path))?; let size = f.metadata()?.len(); Ok((f, 0, size)) } } }

/// files: the path inside and where it is now
pub fn pack(to: &Path, files: &[(String, PathBuf)]) -> Res<u64> {
    if inside().is_some() { return Err("this program already has everything inside, use the plain ReDSF.exe".into()); }
    let bad = |p: &Path, e: io::Error| format!("{}: {e}", p.display()); let exe = env::current_exe().map_err(|e| e.to_string())?; let size = |p: &Path| fs::metadata(p).map(|m| m.len()).map_err(|e| bad(p, e));
    let round = |n: u64| n.next_multiple_of(4096); let mut at = round(size(&exe)?); let mut list = vec![]; for (_, p) in files { let n = size(p)?; list.push((at, n)); at = round(at + n); }
    let text: String = files.iter().zip(&list).map(|(f, l)| format!("{}\t{}\t{}\n", f.0, l.0, l.1)).collect(); let total = at + text.len() as u64 + 32; if total >= MOST { return Err(format!("{total} bytes together, Windows starts programs below {MOST}")); }
    let mut out = BufWriter::with_capacity(1 << 20, File::create(to).map_err(|e| bad(to, e))?); let mut done = 0u64;
    for (p, start, n) in [(&exe, 0, size(&exe)?)].into_iter().chain(files.iter().zip(&list).map(|(f, l)| (&f.1, l.0, l.1))) {
        out.write_all(&vec![0; (start - done) as usize]).map_err(|e| bad(to, e))?; let k = io::copy(&mut File::open(p).map_err(|e| bad(p, e))?, &mut out).map_err(|e| bad(p, e))?; if k != n { return Err(format!("{}: changed while it was read", p.display())); } done = start + n;
    }
    out.write_all(&vec![0; (at - done) as usize]).and_then(|_| out.write_all(text.as_bytes())).and_then(|_| out.write_all(&at.to_le_bytes())).and_then(|_| out.write_all(&(text.len() as u64).to_le_bytes())).and_then(|_| out.write_all(MARK)).and_then(|_| out.flush()).map_err(|e| bad(to, e))?; Ok(total)
}
