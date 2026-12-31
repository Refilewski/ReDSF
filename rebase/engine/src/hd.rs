//! Textures four times larger than in the game: hd.py makes them from the user's own copy. When they are not there, the game's own are used.
use crate::{gpu::*, bundle, pack::{Dds, Pack, Res, Uid}};
use std::{env, path::{Path, PathBuf}};

/// DSF_HD_DIR, the program itself (bundle.rs) or a folder "hd" next to the program or above it
pub fn folder() -> Option<PathBuf> { env::var_os("DSF_HD_DIR").map(PathBuf::from).or_else(|| bundle::folder("hd")).or_else(|| crate::system::program().ok()?.ancestors().skip(1).map(|d| d.join("hd")).find(|d| d.is_dir())) }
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
