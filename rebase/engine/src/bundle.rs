//! One program with everything inside: the files of the game and the larger textures glued to the end of ReDSF.exe and read from there, never unpacked.
//! On Android the same out of the APK: its files under assets/game are not compressed there (android/build.py), so they too are read where they lie.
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
    #[cfg(target_os = "android")] ALL.get_or_init(|| { let exe = crate::system::phone::apk()?; let list = packed(&File::open(&exe).ok()?, "assets/game/")?; (!list.is_empty()).then_some(Inside { exe, list }) });
    ALL.get_or_init(|| {
        let exe = env::current_exe().ok()?; let f = File::open(&exe).ok()?; let size = f.metadata().ok()?.len(); let read = |at: u64, n: usize| -> Option<Vec<u8>> { let mut b = vec![0; n]; let mut done = 0; while done < n { match crate::system::read_at(&f, &mut b[done..], at + done as u64).ok()? { 0 => return None, k => done += k } } Some(b) };
        let end = read(size.checked_sub(32)?, 32)?; if &end[16..] != MARK { return None; } let (at, n) = (u64_(&end, 0), u64_(&end, 8)); if at.checked_add(n)? != size - 32 { return None; }
        let list = String::from_utf8(read(at, n as usize)?).ok()?.lines().filter_map(|l| { let mut p = l.split('\t'); Some((p.next()?.to_string(), (p.next()?.parse().ok()?, p.next()?.parse().ok()?))) }).collect(); Some(Inside { exe, list })
    }).as_ref()
}
/// The files of a zip whose names begin so and which are not compressed: where they begin and how large they are. After APPNOTE.TXT of PKWARE, 4.3; only for a zip below 4 GB without a comment at its end
#[cfg(any(target_os = "android", test))] fn packed(f: &File, under: &str) -> Option<HashMap<String, (u64, u64)>> {
    let read = |at: u64, n: usize| -> Option<Vec<u8>> { let mut b = vec![0; n]; let mut done = 0; while done < n { match crate::system::read_at(f, &mut b[done..], at + done as u64).ok()? { 0 => return None, k => done += k } } Some(b) }; let (two, four) = (|b: &[u8], o: usize| u16::from_le_bytes([b[o], b[o + 1]]) as usize, |b: &[u8], o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as u64);
    let end = read(f.metadata().ok()?.len().checked_sub(22)?, 22)?; if !end.starts_with(b"PK\x05\x06") { return None; } let all = read(four(&end, 16), four(&end, 12) as usize)?; let mut o = 0; let mut list = HashMap::new();
    while o + 46 <= all.len() && all[o..].starts_with(b"PK\x01\x02") {
        let (name, more) = (two(&all, o + 28), two(&all, o + 30) + two(&all, o + 32)); let n = String::from_utf8_lossy(all.get(o + 46..o + 46 + name)?).into_owned();
        if let (Some(n), 0) = (n.strip_prefix(under), two(&all, o + 10)) { let at = four(&all, o + 42); let head = read(at, 30)?; list.insert(n.to_string(), (at + 30 + (two(&head, 26) + two(&head, 28)) as u64, four(&all, o + 24))); } o += 46 + name + more;
    } Some(list)
}
pub fn whole() -> bool { inside().is_some() }
/// What is inside under such a name
pub fn list(under: &str) -> Vec<String> { inside().map_or(vec![], |i| i.list.keys().filter(|k| k.starts_with(under)).cloned().collect()) }
/// The folder of the game, or one in it, when everything is inside
pub fn folder(sub: &str) -> Option<PathBuf> { inside().filter(|i| i.list.keys().any(|k| k.starts_with(sub))).map(|_| Path::new(ROOT).join(sub)) }
fn place(path: &Path) -> Option<(&'static Path, u64, u64)> { let p = path.strip_prefix(ROOT).ok()?.to_str()?.replace('\\', "/"); let i = inside()?; i.list.get(&p).map(|q| (i.exe.as_path(), q.0, q.1)) }
pub fn has(path: &Path) -> bool { place(path).is_some() }
/// A file, where it begins and its size
pub fn open(path: &Path) -> io::Result<(File, u64, u64)> { match place(path) { Some((exe, at, size)) => Ok((File::open(exe)?, at, size)), None => { let f = File::open(crate::system::real(path))?; let size = f.metadata()?.len(); Ok((f, 0, size)) } } }

/// All of a file, from inside or from the disk
pub fn read(path: &Path) -> io::Result<Vec<u8>> { use io::{Read, Seek}; let (mut f, at, size) = open(path)?; f.seek(io::SeekFrom::Start(at))?; let mut b = Vec::with_capacity(size as usize); f.take(size).read_to_end(&mut b)?; Ok(b) }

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

#[cfg(test)] mod tests {
    use super::*;
    /// A small zip made by hand: two files that are not compressed, one of them elsewhere, and one that is compressed
    #[test] fn files_in_an_apk() {
        let (mut z, mut all) = (vec![], vec![]); let head = |to: &mut Vec<u8>, how: u16, n: usize, name: &str, more: &[u8]| { to.extend([20, 0, 0, 0]); to.extend(how.to_le_bytes()); to.extend([0; 8]); to.extend((n as u32).to_le_bytes()); to.extend((n as u32).to_le_bytes()); to.extend((name.len() as u16).to_le_bytes()); to.extend((more.len() as u16).to_le_bytes()); };
        for (name, how, text, more) in [("assets/game/media/a.bin", 0u16, "hello", &[0u8; 7][..]), ("lib/x.so", 0, "no", &[]), ("assets/game/small", 8, "xx", &[]), ("assets/game/own/b.txt", 0, "there", &[])] {
            let at = z.len() as u32; z.extend(b"PK\x03\x04"); head(&mut z, how, text.len(), name, more); z.extend(name.as_bytes()); z.extend(more); z.extend(text.as_bytes());
            all.extend(b"PK\x01\x02\x14\0"); head(&mut all, how, text.len(), name, &[]); all.extend([0; 10]); all.extend(at.to_le_bytes()); all.extend(name.as_bytes());
        }
        let at = z.len() as u32; z.extend(&all); z.extend(b"PK\x05\x06\0\0\0\0\x04\0\x04\0"); z.extend((all.len() as u32).to_le_bytes()); z.extend(at.to_le_bytes()); z.extend([0, 0]);
        let f = env::temp_dir().join(format!("redsf-apk-{}", std::process::id())); fs::write(&f, &z).unwrap(); let l = packed(&File::open(&f).unwrap(), "assets/game/").unwrap(); let mut n: Vec<_> = l.keys().cloned().collect(); n.sort(); assert_eq!(n, ["media/a.bin", "own/b.txt"]);
        for (n, t) in [("media/a.bin", "hello"), ("own/b.txt", "there")] { let (at, size) = l[n]; assert_eq!(&z[at as usize..(at + size) as usize], t.as_bytes()); } fs::remove_file(&f).unwrap();
    }
    #[test] fn reads_a_file_from_the_disk() { let f = env::temp_dir().join(format!("redsf-read-{}", std::process::id())); fs::write(&f, b"0123456789").unwrap(); assert_eq!(read(&f).unwrap(), b"0123456789"); fs::remove_file(&f).unwrap(); assert!(read(&f).is_err()); }
}
