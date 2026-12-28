//! The game's archives (CHNK: .sp, .dngc, .fchunk) and DDS textures. The files are only ever opened for reading.
//! Format from driversf-forza and dsf-enhanced (MIT, Copyright (c) 2026 xob0t): formats/chnk.py, dds.py. Confirmed on the files: `check_data.py` compares with their parsers.
//!   header  "CHNK", u32 total size, u32 count, u32 version        entry  4cc, u32 offset from this CHNK, u8 version, u8 name length, u8 align, u8, u32 size; the name follows the data
use std::{borrow::Cow, fs::File, path::{Path, PathBuf}};

pub type Res<T> = Result<T, String>;
pub type Uid = u64;

pub fn u16_(b: &[u8], o: usize) -> u16 { u16::from_le_bytes([b[o], b[o + 1]]) }
pub fn u32_(b: &[u8], o: usize) -> u32 { u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) }
pub fn u64_(b: &[u8], o: usize) -> u64 { u64::from_le_bytes(b[o..o + 8].try_into().unwrap()) }
pub fn f32_(b: &[u8], o: usize) -> f32 { f32::from_bits(u32_(b, o)) }
/// Text up to the first zero
pub fn text(b: &[u8]) -> String { b.iter().take_while(|c| **c != 0).map(|&c| c as char).collect() }
pub fn find(b: &[u8], what: &[u8], from: usize) -> Option<usize> { b.get(from..)?.windows(what.len()).position(|w| w == what).map(|i| i + from) }

/// Runs a reader of the game's files; a damaged file (an index outside the data) becomes an error, not a crash
pub fn guarded<T>(what: &str, f: impl FnOnce() -> Res<T>) -> Res<T> {
    crate::log::tried(|| std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))).unwrap_or_else(|_| Err("the data does not look as expected, the file may be damaged or changed by a mod".into())).map_err(|e| format!("{what}: {e}"))
}

/// Where the bytes come from: the file itself, or a part of it read into memory. Positions are always positions in the file.
pub trait Source { fn get(&self, at: u64, n: usize) -> Res<Cow<'_, [u8]>>; }
pub struct Pack { file: File, from: u64, pub path: PathBuf, pub size: u64 }
pub struct Part { bytes: Vec<u8>, at: u64 }

impl Pack {
    pub fn open(path: &Path) -> Res<Pack> {
        let bad = |e: std::io::Error| format!("{}: {e}", path.display()); let (file, from, size) = crate::bundle::open(path).map_err(bad)?; Ok(Pack { file, from, path: path.into(), size })
    }
    pub fn whole(&self) -> Res<Vec<u8>> { Ok(self.get(0, self.size as usize)?.into_owned()) }
    /// One read into memory, for places where many small ones would be slow
    pub fn part(&self, e: &Entry) -> Res<Part> { Ok(Part { bytes: self.get(e.at, e.size)?.into_owned(), at: e.at }) }
}
impl Source for Pack {
    fn get(&self, at: u64, n: usize) -> Res<Cow<'_, [u8]>> {
        if at + n as u64 > self.size { return Err(format!("{}: the file ends too early", self.path.display())); }
        let mut b = vec![0; n]; let mut done = 0;
        while done < n { match crate::system::read_at(&self.file, &mut b[done..], self.from + at + done as u64) { Ok(0) => return Err(format!("{}: the file ends too early", self.path.display())), Ok(k) => done += k, Err(e) => return Err(format!("{}: {e}", self.path.display())) } }
        Ok(b.into())
    }
}
impl Source for Part {
    fn get(&self, at: u64, n: usize) -> Res<Cow<'_, [u8]>> { let o = at.wrapping_sub(self.at) as usize; o.checked_add(n).and_then(|e| self.bytes.get(o..e)).map(Cow::from).ok_or_else(|| "the archive ends too early".into()) }
}

#[derive(Clone, Copy)]
pub struct Entry { pub tag: [u8; 4], pub at: u64, pub size: usize, name: u8 }
impl Entry {
    pub fn is(&self, tag: &str) -> bool { self.tag == tag.as_bytes() }
    pub fn read<'a>(&self, s: &'a impl Source) -> Res<Cow<'a, [u8]>> { s.get(self.at, self.size) }
    pub fn name(&self, s: &impl Source) -> Res<String> { Ok(text(&s.get(self.at + self.size as u64, self.name as usize)?)) }
    /// What is inside; nothing if this is not a container
    pub fn kids(&self, s: &impl Source) -> Res<Vec<Entry>> { if self.size < 16 { Ok(vec![]) } else { entries(s, self.at, false) } }
    pub fn kid(&self, s: &impl Source, tag: &str) -> Res<Option<Entry>> { Ok(self.kids(s)?.into_iter().find(|e| e.is(tag))) }
    /// A chain of containers that has to be there
    pub fn down(&self, s: &impl Source, tags: &[&str]) -> Res<Entry> { tags.iter().try_fold(*self, |e, t| e.kid(s, t)?.ok_or_else(|| format!("no {t}"))) }
    /// Everything with this tag, at any depth
    pub fn walk(&self, s: &impl Source, tag: &str, see: &mut dyn FnMut(Entry) -> Res<()>) -> Res<()> { for e in self.kids(s)? { if e.is(tag) { see(e)?; } else { e.walk(s, tag, see)?; } } Ok(()) }
}
fn entries(s: &impl Source, at: u64, must: bool) -> Res<Vec<Entry>> {
    let h = s.get(at, 16)?; if &h[..4] != b"CHNK" { return if must { Err("not a CHNK archive of the game".into()) } else { Ok(vec![]) }; }
    if u32_(&h, 12) >> 31 != 0 { return Err("a compressed archive, not supported".into()); }
    let n = u32_(&h, 8) as usize; let t = s.get(at + 16, n * 16)?;
    Ok(t.chunks_exact(16).map(|b| Entry { tag: b[..4].try_into().unwrap(), at: at + u32_(b, 4) as u64, name: b[9], size: u32_(b, 12) as usize }).collect())
}
/// The top level of an archive
pub fn root(s: &impl Source) -> Res<Vec<Entry>> { entries(s, 0, true) }

/// A DDS file: DXT1, DXT3 or DXT5
#[derive(Clone)]
pub struct Dds { pub bytes: Vec<u8> }
impl Dds {
    pub fn w(&self) -> usize { u32_(&self.bytes, 16) as usize }
    pub fn h(&self) -> usize { u32_(&self.bytes, 12) as usize }
    pub fn mips(&self) -> usize { (u32_(&self.bytes, 28) as usize).max(1) }
    pub fn kind(&self) -> &[u8] { &self.bytes[84..88] }
    /// The first DDS texture after a position in a file without looking at its structure
    pub fn after(b: &[u8], at: usize) -> Res<Dds> {
        let o = find(b, b"DDS \x7c\0\0\0", at).ok_or("no texture")?; let mut d = Dds { bytes: b[o..o + 128].to_vec() }; let block = if d.kind() == b"DXT1" { 8 } else { 16 };
        let n = d.w().div_ceil(4) * d.h().div_ceil(4) * block; d.bytes.extend(b.get(o + 128..o + 128 + n).ok_or("a texture ends too early")?); d.bytes[28..32].copy_from_slice(&[1, 0, 0, 0]); Ok(d)
    }
    /// The largest level as RGBA
    pub fn rgba(&self) -> Res<crate::png::Image> {
        if self.kind() == [0; 4] && u32_(&self.bytes, 88) == 32 { let (w, h) = (self.w(), self.h()); let mut px = self.bytes.get(128..128 + w * h * 4).ok_or("a texture ends too early")?.to_vec(); for q in px.chunks_exact_mut(4) { q.swap(0, 2); } return Ok(crate::png::Image { w, h, px }); } // not compressed: blue, green, red, alpha
        let (w, h, five) = (self.w(), self.h(), match self.kind() { b"DXT1" => false, b"DXT5" => true, k => return Err(format!("a texture of an unknown kind {}", text(k))) }); let mut px = vec![0u8; w * h * 4]; let block = if five { 16 } else { 8 };
        for (i, b) in self.bytes[128..].chunks_exact(block).take(w.div_ceil(4) * h.div_ceil(4)).enumerate() {
            let (bx, by) = (i % w.div_ceil(4) * 4, i / w.div_ceil(4) * 4); let c = &b[block - 8..]; let (c0, c1) = (u16_(c, 0) as u32, u16_(c, 2) as u32);
            let full = |c: u32| { let (r, g, b) = (c >> 8 & 0xF8, c >> 3 & 0xFC, c << 3 & 0xF8); [r | r >> 5, g | g >> 6, b | b >> 5] }; let (p, q) = (full(c0), full(c1)); let four = five || c0 > c1;
            let colour = |k: u32| -> [u8; 4] { let f = |i: usize| match k { 0 => p[i], 1 => q[i], 2 if four => (2 * p[i] + q[i]) / 3, 2 => (p[i] + q[i]) / 2, _ if four => (p[i] + 2 * q[i]) / 3, _ => 0 } as u8; [f(0), f(1), f(2), if k == 3 && !four { 0 } else { 255 }] };
            let bits = u32_(c, 4); let alpha = |t: usize| -> u8 {
                let (a, z) = (b[0] as u32, b[1] as u32); let k = ((0..6).fold(0u64, |s, i| s | (b[2 + i] as u64) << (8 * i)) >> (3 * t) & 7) as u32;
                (match k { 0 => a, 1 => z, _ if a > z => ((8 - k) * a + (k - 1) * z) / 7, 6 => 0, 7 => 255, _ => ((6 - k) * a + (k - 1) * z) / 5 }) as u8
            };
            for t in 0..16 { let (x, y) = (bx + t % 4, by + t / 4); if x >= w || y >= h { continue; } let mut c = colour(bits >> (2 * t) & 3); if five { c[3] = alpha(t); } px[(y * w + x) * 4..][..4].copy_from_slice(&c); }
        }
        Ok(crate::png::Image { w, h, px })
    }
}

/// Half precision numbers, as in the vertices
pub fn from_half(h: u16) -> f32 {
    let (s, e, m) = ((h as u32 & 0x8000) << 16, h as u32 >> 10 & 31, h as u32 & 0x3FF);
    match e { 0 => { let v = m as f32 * 2f32.powi(-24); if s != 0 { -v } else { v } } 31 => f32::from_bits(s | 0x7F800000 | m << 13), _ => f32::from_bits(s | (e + 112) << 23 | m << 13) }
}
/// To the nearest one, ties to even
pub fn to_half(x: f64) -> u16 {
    let s = if x.is_sign_negative() { 0x8000 } else { 0 }; let a = x.abs(); if a.is_nan() { return s | 0x7E00; } if a >= 65520. { return s | 0x7C00; }
    if a < 2f64.powi(-14) { return s | (a * 2f64.powi(24)).round_ties_even() as u16; } // also the carry into the first normal number
    let e = ((a.to_bits() >> 52) as i32 - 1023).clamp(-14, 15); let m = (a * 2f64.powi(10 - e)).round_ties_even() as u32; s | ((e + 14) as u32 * 1024 + m) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn halves() {
        for h in 0..=u16::MAX { let x = from_half(h); if x.is_finite() { assert_eq!(to_half(x as f64), h, "{x}"); } }
        assert_eq!(to_half(1. + 1. / 2048.), 0x3C00); assert_eq!(to_half(1. + 3. / 2048.), 0x3C02); assert_eq!(to_half(65519.), 0x7BFF); assert_eq!(to_half(1e9), 0x7C00);
    }
    #[test]
    fn damaged() {
        let p = |b: &[u8]| Part { bytes: b.to_vec(), at: 0 }; assert!(root(&p(b"CHNK")).is_err()); assert!(root(&p(b"nothing of the kind")).is_err());
        let mut b = b"CHNK".to_vec(); for x in [32u32, 1, 3] { b.extend(x.to_le_bytes()); } b.extend(b"VEHC\x20\0\0\0\0\0\0\0\x10\0\0\0"); let r = root(&p(&b)).unwrap(); assert!(r[0].is("VEHC") && r[0].read(&p(&b)).is_err());
        assert!(guarded("x", || { let v: Vec<u8> = vec![]; Ok(v[3]) }).is_err());
    }
}
