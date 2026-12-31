//! What a log says about where things come from, so that a crash can be told from a change somebody made: which source this program was built from, its own fingerprint, the mods, and whether the game's files are the ones we know.
//! It is a hint and no proof: whoever changes the program can change this too. Nothing is stopped or refused because of it.
use std::{fs::File, io::{Read, Seek, SeekFrom}, path::Path};

/// SHA-256 (FIPS 180-4), so that a program can be compared with the one in a release by any other tool
pub fn sha256(data: &[u8]) -> String {
    let primes: Vec<u64> = (2u64..312).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).collect();
    // the first 32 bits behind the point of a root, in whole numbers: a double is not exact enough for the cube roots
    let root = |p: u64, k: u32| { let (mut lo, mut hi) = (0u128, 1u128 << 37); while hi - lo > 1 { let m = (lo + hi) / 2; if m.pow(k) <= (p as u128) << (32 * k) { lo = m; } else { hi = m; } } lo as u32 };
    let k: Vec<u32> = primes.iter().take(64).map(|p| root(*p, 3)).collect(); let mut h: Vec<u32> = primes.iter().take(8).map(|p| root(*p, 2)).collect();
    let whole = data.len() / 64 * 64; let mut tail = data[whole..].to_vec(); tail.push(0x80); while tail.len() % 64 != 56 { tail.push(0); } tail.extend((data.len() as u64 * 8).to_be_bytes());
    for b in data[..whole].chunks_exact(64).chain(tail.chunks_exact(64)) {
        let mut w = [0u32; 64]; for (w, b) in w.iter_mut().zip(b.chunks_exact(4)) { *w = u32::from_be_bytes(b.try_into().unwrap()); }
        for i in 16..64 { let (a, b) = (w[i - 15], w[i - 2]); w[i] = w[i - 16].wrapping_add(a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3).wrapping_add(w[i - 7]).wrapping_add(b.rotate_right(17) ^ b.rotate_right(19) ^ b >> 10); }
        let mut s = [0u32; 8]; s.copy_from_slice(&h);
        for i in 0..64 {
            let [a, b, c, d, e, f, g, q] = s; let x = q.wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25)).wrapping_add(e & f ^ !e & g).wrapping_add(k[i]).wrapping_add(w[i]);
            let y = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22)).wrapping_add(a & b ^ a & c ^ b & c); s = [x.wrapping_add(y), a, b, c, d.wrapping_add(x), e, f, g];
        }
        for (h, s) in h.iter_mut().zip(s) { *h = h.wrapping_add(s); }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// The game's files that the engine reads, as they are in a clean PC 1.04: size, and the beginning of `print`
const KNOWN: &[(&str, u64, &str)] = &[
    ("Install/MegaMesh.sp", 8632320, "44d7ec47469b3c04"),
    ("Install/dngvehicles.sp", 483110912, "281ac3eea5857637"),
    ("Install/san_francisco.dngc", 532107264, "0a334cf14716580f"),
    ("Install/skies.sp", 29140992, "cd55e600a8262702"),
    ("media/Fonts.fchunk", 1679360, "b9004e1658e8742a"),
    ("media/GUI_SinglePlayer.fchunk", 16805888, "d0f013bd75d6e81a"),
    ("media/ScriptsLuaScripts.fchunk", 4988928, "ae1e7bf15e4e948e"),
    ("media/SfxMisc.fchunk", 5111808, "9f5d94288f420c2c"),
    ("media/SfxParticles.fchunk", 4657152, "ae7ee3e6ed953aff"),
    ("media/san_franciscoAI.fchunk", 4403200, "812ccfa16bf4b641"),
    ("Install/character_global.fchunk", 14032896, "5870942c8adb9232"),
    ("media/WWiseCollisions.fchunk", 2265088, "d11a67521ab1a36d"),
    ("Install/WWiseAmbient.sp", 1683456, "3571f00907bdb463"),
];
/// A fingerprint without reading hundreds of megabytes: the size and 256 pieces of 4 KB, spread evenly. A small change between them is not seen
fn print(f: &Path) -> std::io::Result<(u64, String)> {
    const N: u64 = 256; const PIECE: u64 = 4096; let mut f = File::open(f)?; let size = f.metadata()?.len(); let mut all = size.to_le_bytes().to_vec();
    if size <= N * PIECE { f.read_to_end(&mut all)?; } else { for i in 0..N { let mut b = [0; PIECE as usize]; f.seek(SeekFrom::Start((size - PIECE) * i / (N - 1)))?; f.read_exact(&mut b)?; all.extend(b); } }
    Ok((size, sha256(&all)[..16].to_string()))
}

/// Which source the program was made from (build.rs)
pub fn built() -> &'static str { env!("DSF_BUILT") }

/// Files beside Driver.exe that belong to mods of the original game or to tools that change its picture. Our engine loads none of them
fn beside(game: &Path) -> Vec<String> {
    const NAMES: [&str; 9] = ["d3d9.dll", "dxgi.dll", "d3d11.dll", "dinput8.dll", "version.dll", "winmm.dll", "reshade.ini", "reshade-shaders", "scripts"];
    let mut l: Vec<String> = std::fs::read_dir(game).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| { let n = n.to_lowercase(); NAMES.contains(&n.as_str()) || n.ends_with(".asi") }).collect(); l.sort(); l
}
fn files(game: &Path) -> String {
    let (mut same, mut other) = (0, vec![]);
    for (name, size, mark) in KNOWN { let p = if name.ends_with(".dngc") { crate::data::map_file(game) } else { game.join(name) }; match print(&p) { Ok((n, m)) if n == *size && m == *mark => same += 1, Ok((n, m)) => other.push(format!("{name} ({}, {m})", if n == *size { "same size".into() } else { format!("{n} bytes instead of {size}") })), Err(e) => other.push(format!("{name} (cannot be read: {})", e.kind())) } }
    if other.is_empty() { format!("the game's files: all {same} that were looked at are as in a clean 1.04") } else { format!("the game's files: {same} as in a clean 1.04, {} DIFFERENT (changed, or another edition): {}", other.len(), other.join(", ")) }
}

/// Written into the log beside the loading, in a thread of its own
pub fn tell(game: &Path) {
    let (on, all) = (crate::mods::on(), crate::mods::all()); let names = |l: &[crate::mods::Mod]| l.iter().map(|m| m.key.clone()).collect::<Vec<_>>().join(", ");
    crate::log::note(&format!("mods: {}; there but off: {}; larger textures (hd): {}", if on.is_empty() { "none on".into() } else { format!("{} ON: {}", on.len(), names(on)) }, all.len().saturating_sub(on.len()), if crate::hd::folder().is_some() { "yes" } else { "no" }));
    let game = game.to_path_buf(); let _ = std::thread::Builder::new().name("origin".into()).spawn(move || {
        if let Some(b) = crate::system::program().ok().and_then(|e| std::fs::read(e).ok()) { crate::log::note(&format!("this program: {} bytes, SHA-256 {}", b.len(), sha256(&b))); }
        if crate::bundle::whole() { return; } crate::log::note(&files(&game)); let l = beside(&game); if !l.is_empty() { crate::log::note(&format!("beside the game, not used by ReDSF: {}", l.join(", "))); }
    });
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn sha() {
        assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"); assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256(&[b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }
    #[test] fn a_changed_file_is_seen() {
        let f = std::env::temp_dir().join(format!("redsf-print-{}", std::process::id())); let mut d = vec![7u8; 3 << 20]; std::fs::write(&f, &d).unwrap(); let a = print(&f).unwrap(); d[100] = 8; std::fs::write(&f, &d).unwrap(); let b = print(&f).unwrap(); d.pop(); std::fs::write(&f, &d).unwrap(); let c = print(&f).unwrap(); std::fs::remove_file(&f).unwrap(); assert_ne!(a, b); assert_ne!(b.0, c.0);
    }
    /// For the list above: cargo test --lib prints_of_the_game -- --nocapture --ignored
    #[test] #[ignore] fn prints_of_the_game() { let g = crate::data::need_game().unwrap(); for f in crate::data::read_from() { let p = if f.ends_with(".dngc") { crate::data::map_file(&g) } else { g.join(f) }; if let Ok((n, m)) = print(&p) { println!("    (\"{f}\", {n}, \"{m}\"),"); } } }
}
