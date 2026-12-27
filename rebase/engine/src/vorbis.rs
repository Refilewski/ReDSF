//! The packed Vorbis of Wwise 2010 (bank version 48), as the game keeps its longer sounds. Written from the Vorbis I specification; how Wwise packs it was described by hcs (ww2ogg, BSD).
//! What Wwise leaves out: the headers, and the codebooks. Those lie in Driver.exe: a table of pointers, so they are read from the user's own copy.
//!   chunk "vorb" (52 bytes): u32 samples, ... +0x18 where the setup is in the data, +0x1C the first packet, +0x30 sizes of blocks (powers of 2); every packet: u16 size, u32 position
use crate::pack::{u16_, u32_, Res};

struct Bits<'a> { b: &'a [u8], at: usize }
impl Bits<'_> {
    /// Past the end come zeros, as the format wants
    fn get(&mut self, n: u32) -> u32 { let mut v = 0; for i in 0..n { let on = self.b.get(self.at >> 3).map_or(0, |x| x >> (self.at & 7) & 1); v |= (on as u32) << i; self.at += 1; } v }
    fn flag(&mut self) -> bool { self.get(1) == 1 }
    fn done(&self) -> bool { self.at > self.b.len() * 8 }
}
fn ilog(x: u32) -> u32 { 32 - x.leading_zeros() }

/// The codebooks from Driver.exe
pub struct Books { exe: Vec<u8>, at: Vec<usize> }
impl Books {
    /// The table lies at 0xFE35F8 in the version 1.04; in another one it is looked for: 598 pointers, each a little further than the one before
    pub fn read(exe: Vec<u8>) -> Res<Books> {
        if exe.len() < 0x400 || &exe[..2] != b"MZ" { return Err("not a program".into()); }
        let pe = u32_(&exe, 0x3C) as usize; let n = u16_(&exe, pe + 6) as usize; let first = pe + 24 + u16_(&exe, pe + 20) as usize; let base = u32_(&exe, pe + 52);
        let parts: Vec<[u32; 3]> = (0..n).map(|i| { let o = first + 40 * i; [u32_(&exe, o + 12), u32_(&exe, o + 16), u32_(&exe, o + 20)] }).collect();
        let place = |a: u32| { let a = a.checked_sub(base)?; parts.iter().find(|p| a >= p[0] && a < p[0] + p[1]).map(|p| (p[2] + a - p[0]) as usize) };
        let run = |o: usize| { let mut last = 0; let mut k = 0; while o + 4 * k + 4 <= exe.len() && k < 598 { let v = u32_(&exe, o + 4 * k); if v <= last || k > 0 && v - last > 6000 || k == 0 && place(v).is_none() { break; } last = v; k += 1; } k };
        let from = match place(0xFE35F8).filter(|o| run(*o) == 598) { Some(o) => o, None => (0..exe.len() / 4).map(|i| i * 4).find(|o| run(*o) == 598).ok_or("no codebooks")? };
        let at = (0..598).map(|k| place(u32_(&exe, from + 4 * k)).ok_or("a codebook outside the program")).collect::<Result<Vec<_>, _>>()?; Ok(Books { exe, at })
    }
}

/// words: length, code (the first bit is the lowest), entry; quick: the same for the first 8 bits
struct Book { dim: usize, words: std::collections::HashMap<(u8, u32), u32>, most: u8, quick: Vec<(u8, u32)>, table: Vec<f32> }
impl Book {
    fn read(books: &Books, id: usize) -> Res<Book> {
        let from = *books.at.get(id).ok_or("no such codebook")?; let mut r = Bits { b: &books.exe[from..(from + 65536).min(books.exe.len())], at: 0 }; let (dim, n) = (r.get(4) as usize, r.get(14) as usize); let mut long = vec![0u8; n];
        if r.flag() { let mut l = r.get(5) + 1; let mut i = 0; while i < n { let k = r.get(ilog((n - i) as u32)) as usize; if i + k > n || l > 32 { return Err("a bad codebook".into()); } long[i..i + k].fill(l as u8); i += k; l += 1; } }
        else { let w = r.get(3); let thin = r.flag(); for l in &mut long { if !thin || r.flag() { *l = r.get(w) as u8 + 1; } } }
        // codes: every entry takes the lowest free place of its length
        let mut free = [0u32; 33]; let mut words = std::collections::HashMap::new(); let mut first = true;
        for (e, &l) in long.iter().enumerate().filter(|q| *q.1 > 0) {
            let code; if first { first = false; code = 0; for k in 1..=l as usize { free[k] = 1 << (32 - k); } }
            else { let mut z = l as usize; while z > 0 && free[z] == 0 { z -= 1; } if z == 0 { return Err("a codebook with too many codes".into()); } code = free[z]; free[z] = 0; for y in z + 1..=l as usize { free[y] = code + (1 << (32 - y)); } }
            words.insert((l, code.reverse_bits()), e as u32);
        }
        let mut quick = vec![(0u8, 0u32); 256]; for (&(l, c), &e) in words.iter().filter(|w| w.0.0 <= 8) { for h in 0..1u32 << (8 - l) { quick[(c | h << l) as usize] = (l, e); } }
        let mut table = vec![];
        if r.flag() {
            let float = |x: u32| { let m = (x & 0x1FFFFF) as f32 * 2f32.powi((x >> 21 & 0x3FF) as i32 - 788); if x >> 31 == 1 { -m } else { m } };
            let (low, step) = (float(r.get(32)), float(r.get(32))); let w = r.get(4) + 1; let sum = r.flag(); let mut q = 1usize; while (q + 1).pow(dim as u32) <= n { q += 1; }
            let v: Vec<f32> = (0..q).map(|_| r.get(w) as f32).collect(); for e in 0..n { let (mut last, mut div) = (0., 1); for _ in 0..dim { let x = v[e / div % q] * step + low + last; if sum { last = x; } table.push(x); div *= q; } }
        }
        Ok(Book { dim, most: long.iter().copied().max().unwrap_or(0), words, quick, table })
    }
    fn word(&self, r: &mut Bits) -> Option<usize> {
        let at = r.at; let (l, e) = self.quick[r.get(8) as usize]; r.at = at; if l > 0 { r.at += l as usize; return (!r.done()).then_some(e as usize); }
        let mut c = 0; for l in 1..=self.most { c |= r.get(1) << (l - 1); if r.done() { return None; } if l > 8 { if let Some(e) = self.words.get(&(l, c)) { return Some(*e as usize); } } } None
    }
    fn values(&self, r: &mut Bits) -> Option<&[f32]> { let e = self.word(r)?; self.table.get(e * self.dim..(e + 1) * self.dim) }
}

struct Class { dim: usize, sub: u32, master: usize, books: Vec<Option<usize>> }
struct Floor { parts: Vec<usize>, classes: Vec<Class>, times: u32, xs: Vec<u32>, order: Vec<usize>, near: Vec<(usize, usize)> }
struct Residue { kind: u32, from: usize, to: usize, size: usize, classes: usize, book: usize, books: Vec<[Option<usize>; 8]> }
struct Mapping { pairs: Vec<(usize, usize)>, mux: Vec<usize>, subs: Vec<(usize, usize)> }
struct Setup { books: Vec<Book>, floors: Vec<Floor>, residues: Vec<Residue>, mappings: Vec<Mapping>, modes: Vec<(bool, usize)> }

fn setup(b: &[u8], all: &Books, ch: usize) -> Res<Setup> {
    let mut r = Bits { b, at: 0 }; let n = r.get(8) + 1; let ids: Vec<usize> = (0..n).map(|_| r.get(10) as usize).collect(); let books = ids.into_iter().map(|i| Book::read(all, i)).collect::<Res<Vec<_>>>()?;
    let floors = (0..r.get(6) + 1).map(|_| {
        let parts: Vec<usize> = (0..r.get(5)).map(|_| r.get(4) as usize).collect(); let n = parts.iter().max().map_or(0, |m| m + 1);
        let classes: Vec<Class> = (0..n).map(|_| { let dim = r.get(3) as usize + 1; let sub = r.get(2); let master = if sub > 0 { r.get(8) as usize } else { 0 }; Class { dim, sub, master, books: (0..1 << sub).map(|_| (r.get(8) as usize).checked_sub(1)).collect() } }).collect();
        let times = r.get(2) + 1; let w = r.get(4); let mut xs = vec![0, 1 << w]; for &p in &parts { for _ in 0..classes[p].dim { xs.push(r.get(w)); } }
        let mut order: Vec<usize> = (0..xs.len()).collect(); order.sort_by_key(|&i| xs[i]);
        let near = (0..xs.len()).map(|i| if i < 2 { (0, 0) } else { let lo = (0..i).filter(|&j| xs[j] < xs[i]).max_by_key(|&j| xs[j]).unwrap_or(0); let hi = (0..i).filter(|&j| xs[j] > xs[i]).min_by_key(|&j| xs[j]).unwrap_or(1); (lo, hi) }).collect(); Floor { parts, classes, times, xs, order, near }
    }).collect();
    let residues = (0..r.get(6) + 1).map(|_| {
        let kind = r.get(2); let (from, to, size, classes, book) = (r.get(24) as usize, r.get(24) as usize, r.get(24) as usize + 1, r.get(6) as usize + 1, r.get(8) as usize);
        let has: Vec<u32> = (0..classes).map(|_| { let low = r.get(3); low | if r.flag() { r.get(5) << 3 } else { 0 } }).collect(); let books = has.iter().map(|h| std::array::from_fn(|k| (h >> k & 1 == 1).then(|| r.get(8) as usize))).collect(); Residue { kind, from, to, size, classes, book, books }
    }).collect();
    let mappings = (0..r.get(6) + 1).map(|_| {
        let subs = if r.flag() { r.get(4) + 1 } else { 1 }; let w = ilog(ch as u32 - 1); let pairs = if r.flag() { (0..r.get(8) + 1).map(|_| (r.get(w) as usize, r.get(w) as usize)).collect() } else { vec![] }; r.get(2);
        let mux = (0..ch).map(|_| if subs > 1 { r.get(4) as usize } else { 0 }).collect(); Mapping { pairs, mux, subs: (0..subs).map(|_| { r.get(8); (r.get(8) as usize, r.get(8) as usize) }).collect() }
    }).collect();
    let modes = (0..r.get(6) + 1).map(|_| (r.flag(), r.get(8) as usize)).collect(); if r.done() { return Err("the setup ends too early".into()); } Ok(Setup { books, floors, residues, mappings, modes })
}
impl Floor {
    /// The curve of loudness, or None: silence
    fn read(&self, r: &mut Bits, books: &[Book], n: usize) -> Option<Vec<f32>> {
        if !r.flag() { return None; } let range = [256, 128, 86, 64][self.times as usize - 1]; let w = ilog(range as u32 - 1); let mut y = vec![r.get(w) as i32, r.get(w) as i32];
        for &p in &self.parts { let c = &self.classes[p]; let mut v = if c.sub > 0 { books.get(c.master)?.word(r)? } else { 0 }; for _ in 0..c.dim { let b = c.books[v & ((1 << c.sub) - 1)]; v >>= c.sub; y.push(match b { Some(b) => books.get(b)?.word(r)? as i32, None => 0 }); } }
        let line = |x0: u32, y0: i32, x1: u32, y1: i32, x: u32| { let (dy, dx) = (y1 - y0, (x1 - x0) as i32); let off = dy.abs() * (x - x0) as i32 / dx; if dy < 0 { y0 - off } else { y0 + off } };
        let mut on = vec![true; y.len()]; let mut z = y.clone();
        for i in 2..y.len() {
            let (lo, hi) = self.near[i]; let p = line(self.xs[lo], z[lo], self.xs[hi], z[hi], self.xs[i]); let v = y[i]; let (up, down) = (range - p, p); let room = 2 * up.min(down);
            if v == 0 { on[i] = false; z[i] = p; } else { on[lo] = true; on[hi] = true; z[i] = if v >= room { if up > down { v - down + p } else { p - v + up - 1 } } else if v & 1 == 1 { p - (v + 1) / 2 } else { p + v / 2 }; }
        }
        let mut out = vec![0f32; n]; let loud = |y: i32| 10f32.powf((y.clamp(0, 255) as f32 * 0.546_876 - 139.4533) / 20.); let (mut x0, mut y0) = (0u32, z[0] * self.times as i32);
        for &i in self.order.iter().skip(1).filter(|&&i| on[i]) { let (x1, y1) = (self.xs[i], z[i] * self.times as i32); for x in x0..x1.min(n as u32) { out[x as usize] = loud(line(x0, y0, x1, y1, x)); } (x0, y0) = (x1, y1); } for x in x0 as usize..n { out[x] = loud(y0); } Some(out)
    }
}
impl Residue {
    fn read(&self, r: &mut Bits, books: &[Book], out: &mut [Vec<f32>], quiet: &[bool]) {
        let n = out[0].len(); let ch = out.len(); if self.kind == 2 { if quiet.iter().all(|q| *q) { return; } let mut one = vec![vec![0f32; n * ch]]; self.parts(r, books, &mut one, &[false]); for (i, v) in one[0].iter().enumerate() { out[i % ch][i / ch] += v; } } else { self.parts(r, books, out, quiet); }
    }
    fn parts(&self, r: &mut Bits, books: &[Book], out: &mut [Vec<f32>], quiet: &[bool]) -> Option<()> {
        let n = out[0].len(); let (from, to) = (self.from.min(n), self.to.min(n)); let count = (to - from) / self.size; let head = books.get(self.book)?; let mut class = vec![vec![0usize; count + head.dim]; out.len()];
        for pass in 0..8 { let mut p = 0; while p < count {
            if pass == 0 { for c in (0..out.len()).filter(|c| !quiet[*c]) { let mut v = head.word(r)?; for k in (0..head.dim).rev() { class[c][p + k] = v % self.classes; v /= self.classes; } } }
            for _ in 0..head.dim { if p >= count { break; } for c in (0..out.len()).filter(|c| !quiet[*c]) { let Some(b) = self.books[class[c][p]][pass] else { continue }; let b = books.get(b)?; let o = from + p * self.size;
                if self.kind == 0 { let step = self.size / b.dim; for i in 0..step { for (k, v) in b.values(r)?.iter().enumerate() { out[c][o + i + k * step] += v; } } } else { let mut i = 0; while i < self.size { for v in b.values(r)? { if i < self.size { out[c][o + i] += v; } i += 1; } } } } p += 1; }
        } } Some(())
    }
}

/// From frequencies to time: n numbers to 2n, with a plain Fourier transform of 2n points
struct Turn { n: usize, spin: Vec<[f32; 2]>, before: Vec<[f32; 2]>, after: Vec<[f32; 2]>, window: Vec<f32> }
fn times(a: [f32; 2], b: [f32; 2]) -> [f32; 2] { [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]] }
impl Turn {
    fn new(n: usize) -> Turn {
        let pi = std::f64::consts::PI; let m = n as f64; let e = |a: f64| [a.cos() as f32, a.sin() as f32]; let mid = 0.5 + m / 2.;
        Turn { n, spin: (0..n).map(|k| e(pi * k as f64 / m)).collect(), before: (0..n).map(|k| e(pi / m * mid * k as f64)).collect(), after: (0..2 * n).map(|i| e(pi / m * (i as f64 + mid) * 0.5)).collect(), window: (0..n).map(|i| { let s = (pi / 2. * (i as f64 + 0.5) / m).sin(); (pi / 2. * s * s).sin() as f32 }).collect() }
    }
    fn go(&self, x: &[f32]) -> Vec<f32> {
        let size = 2 * self.n; let w = size.trailing_zeros(); let mut a = vec![[0f32; 2]; size]; for k in 0..self.n { a[k.reverse_bits() >> (usize::BITS - w)] = [x[k] * self.before[k][0], x[k] * self.before[k][1]]; }
        let mut half = 1; while half < size { let step = self.n / half; for s in (0..size).step_by(2 * half) { for k in 0..half { let t = times(a[s + k + half], self.spin[k * step]); let u = a[s + k]; a[s + k] = [u[0] + t[0], u[1] + t[1]]; a[s + k + half] = [u[0] - t[0], u[1] - t[1]]; } } half *= 2; }
        (0..size).map(|i| a[i][0] * self.after[i][0] - a[i][1] * self.after[i][1]).collect()
    }
}

/// vorb and data: chunks of the file. The samples of the channels one after another
pub fn decode(vorb: &[u8], data: &[u8], ch: usize, books: &Books) -> Res<Vec<i16>> {
    if vorb.len() != 52 || !(1..=2).contains(&ch) { return Err(format!("another kind of Vorbis ({} bytes, {ch} channels)", vorb.len())); }
    let total = u32_(vorb, 0) as usize; let packet = |at: usize| -> Option<(&[u8], usize)> { let n = u16_(data.get(at..at + 6)?, 0) as usize; Some((data.get(at + 6..at + 6 + n)?, at + 6 + n)) };
    let s = setup(packet(u32_(vorb, 0x18) as usize).ok_or("no setup")?.0, books, ch)?; let turns = [vorb[0x30], vorb[0x31]].map(|p| Turn::new(1 << (p.clamp(6, 13) - 1))); // half of a block
    let mut out: Vec<f32> = Vec::with_capacity((total + 4096) * ch); let mut last: Option<Vec<Vec<f32>>> = None; let mut at = u32_(vorb, 0x1C) as usize; let bits = ilog(s.modes.len() as u32 - 1);
    while let Some((b, next)) = packet(at) {
        at = next; let mut r = Bits { b, at: 0 }; if b.is_empty() || r.flag() { continue; } let Some(&(long, map)) = s.modes.get(r.get(bits) as usize) else { continue }; if long { r.get(2); } let turn = &turns[long as usize]; let n = turn.n; let m = s.mappings.get(map).ok_or("no such mapping")?;
        let mut curves = vec![]; for c in 0..ch { let f = m.subs.get(m.mux[c]).and_then(|q| s.floors.get(q.0)).ok_or("no such floor")?; curves.push(f.read(&mut r, &s.books, n)); }
        let mut quiet: Vec<bool> = curves.iter().map(|c| c.is_none()).collect(); for &(a, b) in &m.pairs { if !quiet[a] || !quiet[b] { quiet[a] = false; quiet[b] = false; } }
        let mut res = vec![vec![0f32; n]; ch]; for (i, q) in m.subs.iter().enumerate() { let mine: Vec<usize> = (0..ch).filter(|c| m.mux[*c] == i).collect(); if mine.is_empty() { continue; } let mut part: Vec<Vec<f32>> = mine.iter().map(|_| vec![0f32; n]).collect(); s.residues.get(q.1).ok_or("no such residue")?.read(&mut r, &s.books, &mut part, &mine.iter().map(|c| quiet[*c]).collect::<Vec<_>>()); for (c, p) in mine.into_iter().zip(part) { res[c] = p; } }
        for &(a, b) in m.pairs.iter().rev() { for i in 0..n { let (x, y) = (res[a][i], res[b][i]); let (p, q) = match (x > 0., y > 0.) { (true, true) => (x, x - y), (true, false) => (x + y, x), (false, true) => (x, x + y), _ => (x - y, x) }; res[a][i] = p; res[b][i] = q; } }
        let now: Vec<Vec<f32>> = res.iter().zip(&curves).map(|(x, c)| match c { Some(c) => turn.go(&x.iter().zip(c).map(|(a, b)| a * b).collect::<Vec<_>>()), None => vec![0.; 2 * n] }).collect();
        if let Some(old) = &last { // the right half of the last block over the left half of this one; the shorter one gives the window
            let o = old[0].len() / 2; let k = o.min(n); let w = &turns[(k == turns[1].n) as usize].window; let count = o / 2 + n / 2; // from the middle of one to the middle of the other
            for i in 0..count { let (a, b) = (i as i64 - (o as i64 - k as i64) / 2, i as i64 - (o as i64 - k as i64) / 2); for c in 0..ch {
                let x = if i < o { old[c][o + i] * if a < 0 { 1. } else if a < k as i64 { w[k - 1 - a as usize] } else { 0. } } else { 0. }; let j = i as i64 - (o as i64 - n as i64) / 2; let y = if j >= 0 && (j as usize) < n { now[c][j as usize] * if b < 0 { 0. } else if b < k as i64 { w[b as usize] } else { 1. } } else { 0. }; out.push(x + y);
            } }
        } last = Some(now);
    }
    if out.is_empty() { return Err("nothing inside".into()); } out.truncate(total * ch); Ok(out.iter().map(|x| (x * 32767.).clamp(-32768., 32767.) as i16).collect())
}
