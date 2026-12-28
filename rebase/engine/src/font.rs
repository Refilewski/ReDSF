//! Shapes of letters straight from a TrueType file (.ttf), for systems that do not give them out themselves. Only what a few words on the screen need: no hinting, no kerning.
//! The format: Microsoft's and Apple's public description of TrueType (tables head, hhea, hmtx, maxp, loca, glyf, cmap 4 and 12).
use crate::pack::Res;

type Line = Vec<(f64, f64)>;
pub struct Font { b: Vec<u8>, head: usize, hhea: usize, hmtx: usize, loca: usize, glyf: usize, cmap: usize, em: f64 }
impl Font {
    fn u16(&self, i: usize) -> Option<usize> { Some(u16::from_be_bytes(self.b.get(i..i + 2)?.try_into().ok()?) as usize) }
    fn i16(&self, i: usize) -> Option<f64> { Some(self.u16(i)? as u16 as i16 as f64) }
    fn u32(&self, i: usize) -> Option<usize> { Some(u32::from_be_bytes(self.b.get(i..i + 4)?.try_into().ok()?) as usize) }
    pub fn read(b: Vec<u8>) -> Res<Font> { Font::tables(b).ok_or_else(|| "not a TrueType font".into()) }
    fn tables(b: Vec<u8>) -> Option<Font> {
        let mut f = Font { b, head: 0, hhea: 0, hmtx: 0, loca: 0, glyf: 0, cmap: 0, em: 0. }; let start = if f.b.get(..4)? == b"ttcf" { f.u32(12)? } else { 0 }; // several fonts in one file: the first
        for i in 0..f.u16(start + 4)? { let t = start + 12 + i * 16; let at = f.u32(t + 8)?; match f.b.get(t..t + 4)? { b"head" => f.head = at, b"hhea" => f.hhea = at, b"hmtx" => f.hmtx = at, b"loca" => f.loca = at, b"glyf" => f.glyf = at, b"cmap" => f.cmap = at, _ => {} } }
        if [f.head, f.hhea, f.hmtx, f.loca, f.glyf, f.cmap].contains(&0) { return None; } f.em = f.u16(f.head + 18)? as f64; (f.em > 0.).then_some(f)
    }
    /// The number of a letter's shape; 0: the font does not have it
    fn number(&self, c: char) -> Option<usize> {
        let c = c as usize; let list: Vec<usize> = (0..self.u16(self.cmap + 2)?).filter_map(|i| { let at = self.cmap + 4 + i * 8; let kind = (self.u16(at)?, self.u16(at + 2)?); matches!(kind, (3, 1 | 10) | (0, _)).then_some(self.cmap + self.u32(at + 4)?) }).collect();
        list.into_iter().find_map(|t| match self.u16(t)? {
            4 => { let n = self.u16(t + 6)? / 2; let k = (0..n).find(|k| self.u16(t + 14 + k * 2).is_some_and(|e| e >= c))?; let (from, step, off) = (self.u16(t + 16 + (n + k) * 2)?, self.u16(t + 16 + (2 * n + k) * 2)?, t + 16 + (3 * n + k) * 2); if c < from { return None; }
                let g = match self.u16(off)? { 0 => (c + step) & 0xFFFF, o => match self.u16(off + o + (c - from) * 2)? { 0 => 0, g => (g + step) & 0xFFFF } }; (g > 0).then_some(g) }
            12 => (0..self.u32(t + 12)?).find_map(|i| { let g = t + 16 + i * 12; let (a, b) = (self.u32(g)?, self.u32(g + 4)?); (a..=b).contains(&c).then_some(self.u32(g + 8)? + c - a) }), _ => None })
    }
    /// Lines around a shape, in the units of the font, y up
    fn shape(&self, g: usize, deep: u32) -> Option<Vec<Line>> {
        let at = |i: usize| if self.u16(self.head + 50)? == 0 { Some(self.u16(self.loca + i * 2)? * 2) } else { self.u32(self.loca + i * 4) }; let (from, to) = (at(g)?, at(g + 1)?); if to <= from || deep > 4 { return Some(vec![]); } let g = self.glyf + from; let n = self.i16(g)?;
        if n < 0. { // put together from other shapes
            let (mut p, mut out) = (g + 10, vec![]); loop {
                let (flags, part) = (self.u16(p)?, self.u16(p + 2)?); p += 4; let (dx, dy) = if flags & 1 > 0 { p += 4; (self.i16(p - 4)?, self.i16(p - 2)?) } else { p += 2; (*self.b.get(p - 2)? as i8 as f64, *self.b.get(p - 1)? as i8 as f64) }; let (dx, dy) = if flags & 2 > 0 { (dx, dy) } else { (0., 0.) };
                let mut k = |yes: bool| -> Option<f64> { if !yes { return None; } p += 2; Some(self.i16(p - 2)? / 16384.) }; let m = if flags & 8 > 0 { let s = k(true)?; [s, 0., 0., s] } else if flags & 0x40 > 0 { [k(true)?, 0., 0., k(true)?] } else if flags & 0x80 > 0 { [k(true)?, k(true)?, k(true)?, k(true)?] } else { [1., 0., 0., 1.] };
                out.extend(self.shape(part, deep + 1)?.into_iter().map(|l| l.into_iter().map(|(x, y)| (m[0] * x + m[2] * y + dx, m[1] * x + m[3] * y + dy)).collect::<Line>())); if flags & 0x20 == 0 { return Some(out); }
            }
        }
        let n = n as usize; let ends: Option<Vec<usize>> = (0..n).map(|i| self.u16(g + 10 + i * 2)).collect(); let ends = ends?; if ends.windows(2).any(|w| w[1] < w[0]) { return None; } let count = ends.last().map_or(0, |e| e + 1); let mut p = g + 10 + n * 2; p += 2 + self.u16(p)?;
        let mut flags = vec![]; while flags.len() < count { let f = *self.b.get(p)?; p += 1; let more = if f & 8 > 0 { p += 1; *self.b.get(p - 1)? } else { 0 }; for _ in 0..=more { flags.push(f); } } flags.truncate(count);
        let mut line = |short: u8, same: u8| -> Option<Vec<f64>> { let mut v = 0.; flags.iter().map(|f| { v += match (f & short > 0, f & same > 0) { (true, plus) => { p += 1; let d = *self.b.get(p - 1)? as f64; if plus { d } else { -d } } (false, true) => 0., _ => { p += 2; self.i16(p - 2)? } }; Some(v) }).collect() }; let (x, y) = (line(2, 16)?, line(4, 32)?);
        let mut first = 0; Some(ends.into_iter().filter_map(|end| {
            let q: Vec<(f64, f64, bool)> = (first..=end).map(|i| (x[i], y[i], flags[i] & 1 > 0)).collect(); first = end + 1; if q.len() < 2 { return None; }
            // between two points that only bend the line lies one it goes through
            let mut all = vec![]; for i in 0..q.len() { let (a, b) = (q[i], q[(i + 1) % q.len()]); all.push(a); if !a.2 && !b.2 { all.push(((a.0 + b.0) / 2., (a.1 + b.1) / 2., true)); } } let s = all.iter().position(|a| a.2)?; all.rotate_left(s); all.push(all[0]);
            let (mut out, mut i) = (vec![(all[0].0, all[0].1)], 1); while i < all.len() { if all[i].2 { out.push((all[i].0, all[i].1)); i += 1; continue; } let (a, b, c) = (all[i - 1], all[i], all[i + 1]); for k in 1..=8 { let t = k as f64 / 8.; let s = 1. - t; out.push((s * s * a.0 + 2. * s * t * b.0 + t * t * c.0, s * s * a.1 + 2. * s * t * b.1 + t * t * c.1)); } i += 2; } Some(out)
        }).collect())
    }
    /// The outline of a letter in units of the font size, y down, and the step to the next letter. None: the font does not have it, or is damaged
    pub fn letter(&self, c: char) -> Option<(Vec<Line>, f64)> {
        let g = self.number(c)?; let l = self.shape(g, 0)?; let wide = self.u16(self.hhea + 34)?.max(1); let step = self.u16(self.hmtx + g.min(wide - 1) * 4)? as f64 / self.em; Some((l.into_iter().map(|l| l.into_iter().map(|(x, y)| (x / self.em, -y / self.em)).collect()).collect(), step))
    }
}
#[cfg(test)] mod tests { use super::*;
    /// A damaged file is refused or gives nothing, it never stops the program
    #[test] fn damage_does_no_harm() {
        assert!(Font::read(vec![]).is_err()); assert!(Font::read(vec![7; 5000]).is_err()); let Some(b) = crate::system::fonts().into_iter().find_map(|f| std::fs::read(f).ok()) else { println!("no font here"); return }; let whole = Font::read(b.clone()).unwrap(); assert!(whole.letter('A').is_some_and(|l| l.0.len() == 2));
        for n in [100, 1000, b.len() / 3, b.len() / 2] { if let Ok(f) = Font::read(b[..n.min(b.len())].to_vec()) { for c in ['A', 'g', 'É'] { let _ = f.letter(c); } } } let mut r = crate::smoke::Random(9); for _ in 0..40 { let mut c = b.clone(); for _ in 0..300 { let i = (r.next() * c.len() as f64) as usize; c[i] = (r.next() * 256.) as u8; } if let Ok(f) = Font::read(c) { for c in ['A', 'g', '8', 'É'] { let _ = f.letter(c); } } }
    }
}
