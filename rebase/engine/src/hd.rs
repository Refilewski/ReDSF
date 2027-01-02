//! Textures four times larger than in the game: hd.py makes them from the user's own copy. When they are not there, the game's own are used.
use crate::{gpu::*, bundle, pack::{Dds, Pack, Res, Uid}};
use std::{env, path::{Path, PathBuf}, sync::atomic::{AtomicU32, Ordering::Relaxed}};

/// DSF_HD_DIR, the program itself (bundle.rs) or a folder "hd" next to the program or above it
pub fn folder() -> Option<PathBuf> { env::var_os("DSF_HD_DIR").map(PathBuf::from).or_else(|| bundle::folder("hd")).or_else(|| crate::system::program().ok()?.ancestors().skip(1).map(|d| d.join("hd")).find(|d| d.is_dir())) }
/// How many times larger than the game's they are taken for the player's window; the program for pictures and films takes all there is
static TIMES: AtomicU32 = AtomicU32::new(4);
pub fn times() -> u32 { TIMES.load(Relaxed) }
/// tall: lines of the window that are drawn, room: memory of the card in MB. On a small screen or a small card the larger ones only take memory: there the game's own stay
pub fn fit(tall: f64, room: u64) { TIMES.store(fitting(tall, left(room, budget())), Relaxed); }
/// Of the card's memory, what there is for the game. The system always keeps a little for itself: only when other programs hold more than a sixth does it count
fn left(room: u64, now: Option<(u64, u64)>) -> u64 { now.map_or(room, |(_, may)| room.min(may * 6 / 5)) }
/// Now and then while the game runs: when it holds more than the system gives it, what is loaded from now on comes one size smaller. True: that has just changed
pub fn press(now: Option<(u64, u64)>) -> bool { let t = times(); let over = pressed(t, now); if over < t { TIMES.store(over, Relaxed); } over < t }
fn pressed(times: u32, now: Option<(u64, u64)>) -> u32 { match now { Some((has, may)) if has > may && times > 1 => times / 2, _ => times } }
fn fitting(tall: f64, room: u64) -> u32 { if tall < 1000. || room < 5_500 { 1 } else if tall < 1800. || room < 9_000 { 2 } else { 4 } }
/// The folder, when anything of it is wanted here
pub fn wanted() -> Option<PathBuf> { folder().filter(|_| times() > 1) }
/// One of ours. hd.py makes them 4 times larger with the version 2 times larger behind it, unless a file says the folder ends there: `python hd.py --twice`
pub fn ours(dir: &Path, u: Uid) -> Option<Dds> { let d = read(dir, u)?; if times() < 4 && !dir.join("twice.txt").exists() { Some(halved(d)) } else { Some(d) } }
/// Without its largest version
fn halved(d: Dds) -> Dds {
    let (w, h, n) = (d.w(), d.h(), d.mips()); let first = w.div_ceil(4) * h.div_ceil(4) * match d.kind() { b"DXT1" => 8, b"DXT5" => 16, _ => return d }; if n < 3 || w < 8 || h < 8 || d.bytes.len() <= 128 + first { return d; }
    let mut b = d.bytes[..128].to_vec(); for (at, v) in [(12, h / 2), (16, w / 2), (28, n - 1)] { b[at..at + 4].copy_from_slice(&(v as u32).to_le_bytes()); } b[20..24].copy_from_slice(&((first / 4) as u32).to_le_bytes()); b.extend(&d.bytes[128 + first..]); Dds { bytes: b }
}
pub fn read(dir: &Path, u: Uid) -> Option<Dds> { let bytes = Pack::open(&dir.join(format!("{u:016x}.dds"))).ok()?.whole().ok()?; (bytes.len() > 128 && bytes.starts_with(b"DDS ")).then_some(Dds { bytes }) }

/// A texture that goes to the graphics card a bit in every frame
pub struct Slow { pub image: Image, file: Dds, levels: Vec<(usize, usize)>, level: usize, row: usize }
impl Slow {
    pub fn new(file: Dds, srgb: bool) -> Res<Option<Slow>> { Ok(Image::empty(&file, srgb)?.map(|(image, levels)| Slow { image, file, levels, level: 0, row: 0 })) }
    /// True: all of it was sent. room: how many bytes may still go in this frame
    pub fn go(&mut self, room: &mut usize) -> bool {
        while let Some(&(at, size)) = self.levels.get(self.level) {
            if *room == 0 { return false; } let rows = (self.image.h as usize >> self.level).max(1).div_ceil(4); let one = size / rows; let n = (*room / one).clamp(1, rows - self.row); // rows of blocks
            self.image.rows(self.level as u32, self.row as u32 * 4, n as u32 * 4, &self.file.bytes[at + self.row * one..][..n * one]); *room = room.saturating_sub(n * one); self.row += n; if self.row == rows { self.row = 0; self.level += 1; }
        }
        true
    }
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn larger_textures_only_where_they_are_seen() { assert_eq!([fitting(720., 16_000), fitting(1080., 8_000), fitting(1440., 16_000), fitting(2160., 16_000), fitting(2160., 8_000), fitting(2160., 4_000)], [1, 2, 2, 4, 2, 1]); }
    #[test] fn other_programs_on_the_card_make_the_textures_smaller() {
        assert_eq!([left(16_000, None), left(16_000, Some((500, 15_200))), left(16_000, Some((500, 6_000))), left(6_000, Some((0, 5_200)))], [16_000, 16_000, 7_200, 6_000]); assert_eq!(fitting(2160., left(16_000, Some((500, 6_000)))), 2);
        assert_eq!([pressed(4, Some((9_000, 8_000))), pressed(2, Some((9_000, 8_000))), pressed(1, Some((9_000, 8_000))), pressed(4, Some((7_000, 8_000))), pressed(4, None)], [2, 1, 1, 4, 4]);
    }
    #[test] fn without_the_largest_version() {
        let mut b = vec![0u8; 128]; b[..4].copy_from_slice(b"DDS "); for (at, v) in [(12, 16u32), (16, 32), (28, 4)] { b[at..at + 4].copy_from_slice(&v.to_le_bytes()); } b[84..88].copy_from_slice(b"DXT1"); for (i, n) in [32 * 8, 8 * 8, 2 * 8, 8].into_iter().enumerate() { b.extend(vec![i as u8 + 1; n]); }
        let d = halved(Dds { bytes: b }); assert_eq!((d.w(), d.h(), d.mips(), d.bytes.len()), (16, 8, 3, 128 + 88)); assert_eq!((d.bytes[128], d.bytes[128 + 64], d.bytes[128 + 80]), (2, 3, 4));
    }
}
