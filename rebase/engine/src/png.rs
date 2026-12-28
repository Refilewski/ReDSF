//! PNG and base64. Only what the exporters write (8 bits per channel, not interlaced); saving is for screenshots.
#[derive(Clone)]
pub struct Image { pub w: usize, pub h: usize, pub px: Vec<u8> } // RGBA, alpha not multiplied in

impl Image {
    /// Brought down to w x h: every new pixel is the mean of what it covers
    pub fn smaller(&self, w: usize, h: usize) -> Image {
        if (w, h) == (self.w, self.h) { return self.clone(); } let spans = |n: usize, of: usize| -> Vec<Vec<(usize, f32)>> { let k = of as f32 / n as f32; (0..n).map(|i| { let (a, b) = (i as f32 * k, (i + 1) as f32 * k); (a as usize..(b.ceil() as usize).min(of)).map(|j| (j, (b.min(j as f32 + 1.) - a.max(j as f32)).max(0.) / k)).collect() }).collect() };
        let (across, down) = (spans(w, self.w), spans(h, self.h)); let mut px = vec![0u8; w * h * 4]; let mut row = vec![[0f32; 4]; w];
        for (y, d) in down.iter().enumerate() { row.fill([0.; 4]); for &(j, v) in d { for (o, a) in row.iter_mut().zip(&across) { for &(i, u) in a { let p = &self.px[(j * self.w + i) * 4..][..4]; let k = u * v * p[3] as f32; for c in 0..3 { o[c] += p[c] as f32 * k; } o[3] += k; } } }
            for (o, p) in row.iter().zip(px[y * w * 4..].chunks_exact_mut(4)) { if o[3] > 0. { for c in 0..3 { p[c] = (o[c] / o[3] + 0.5) as u8; } p[3] = (o[3] + 0.5) as u8; } } }
        Image { w, h, px }
    }
}
pub fn base64(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3); let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue };
        acc = acc << 6 | v as u32; bits += 6;
        if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); }
    }
    out
}

/// Canonical Huffman codes: how many codes of each length, and the symbols in order
struct Codes { count: [u16; 16], symbols: Vec<u16> }
impl Codes {
    fn new(lengths: &[u8]) -> Codes {
        let mut count = [0u16; 16]; for &l in lengths { count[l as usize] += 1; }
        count[0] = 0;
        let mut symbols = Vec::new();
        for l in 1..16 { symbols.extend((0..lengths.len()).filter(|&i| lengths[i] == l as u8).map(|i| i as u16)); }
        Codes { count, symbols }
    }
}
struct Bits<'a> { s: &'a [u8], at: usize, acc: u32, n: u32 }
impl Bits<'_> {
    fn take(&mut self, n: u32) -> Result<u32, String> {
        while self.n < n { self.acc |= (*self.s.get(self.at).ok_or("deflate: data ends too early")? as u32) << self.n; self.at += 1; self.n += 8; }
        let v = self.acc & ((1u32 << n) - 1); self.acc >>= n; self.n -= n; Ok(v)
    }
    fn symbol(&mut self, c: &Codes) -> Result<usize, String> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for l in 1..16 {
            code |= self.take(1)? as i32; let n = c.count[l] as i32;
            if code - n < first { return Ok(c.symbols[(index + code - first) as usize] as usize); }
            index += n; first = (first + n) << 1; code <<= 1;
        }
        Err("deflate: wrong code".into())
    }
}

/// zlib stream
pub fn inflate(data: &[u8]) -> Result<Vec<u8>, String> {
    const LEN: [(u16, u8); 29] = [(3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2),
        (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0)];
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let mut b = Bits { s: data, at: 2, acc: 0, n: 0 }; let mut out: Vec<u8> = Vec::new();
    loop {
        let last = b.take(1)? == 1;
        let (lit, far) = match b.take(2)? {
            0 => {
                b.acc = 0; b.n = 0;
                let n = u16::from_le_bytes(data.get(b.at..b.at + 2).ok_or("deflate: data ends too early")?.try_into().unwrap()) as usize;
                out.extend_from_slice(data.get(b.at + 4..b.at + 4 + n).ok_or("deflate: data ends too early")?); b.at += 4 + n;
                if last { return Ok(out); }
                continue;
            }
            1 => { let mut l = [8u8; 288]; l[144..256].fill(9); l[256..280].fill(7); (Codes::new(&l), Codes::new(&[5; 30])) }
            2 => {
                let (nl, nd, nc) = (b.take(5)? as usize + 257, b.take(5)? as usize + 1, b.take(4)? as usize + 4);
                let mut l = [0u8; 19]; for &i in &ORDER[..nc] { l[i] = b.take(3)? as u8; }
                let c = Codes::new(&l); let mut l = Vec::with_capacity(nl + nd);
                while l.len() < nl + nd {
                    let (v, n) = match b.symbol(&c)? {
                        16 => (*l.last().ok_or("deflate: nothing to repeat")?, 3 + b.take(2)?), 17 => (0, 3 + b.take(3)?), 18 => (0, 11 + b.take(7)?), s => (s as u8, 1),
                    };
                    l.extend(std::iter::repeat_n(v, n as usize));
                }
                if l.len() > nl + nd { return Err("deflate: too many lengths".into()); }
                (Codes::new(&l[..nl]), Codes::new(&l[nl..]))
            }
            _ => return Err("deflate: wrong block".into()),
        };
        loop {
            match b.symbol(&lit)? {
                s @ 0..=255 => out.push(s as u8),
                256 => break,
                s => {
                    let (base, extra) = *LEN.get(s - 257).ok_or("deflate: wrong length")?; let n = base as usize + b.take(extra as u32)? as usize;
                    let d = b.symbol(&far)?; let e = if d < 4 { 0 } else { d as u32 / 2 - 1 };
                    let back = if d < 4 { d + 1 } else { ((2 + (d & 1)) << e) + 1 } + b.take(e)? as usize;
                    if back > out.len() { return Err("deflate: distance before the start".into()); }
                    for _ in 0..n { out.push(out[out.len() - back]); }
                }
            }
        }
        if last { return Ok(out); }
    }
}

pub fn read(file: &[u8]) -> Result<Image, String> {
    if !file.starts_with(b"\x89PNG\r\n\x1a\n") { return Err("not a PNG file".into()); }
    let be = |o: usize| file.get(o..o + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()) as usize).ok_or("PNG: file ends too early");
    let (w, h, kind) = (be(16)?, be(20)?, file.get(24..29).ok_or("PNG: no header")?);
    let ch = match kind { [8, 6, 0, 0, 0] => 4, [8, 2, 0, 0, 0] => 3, _ => return Err(format!("PNG: unsupported kind {kind:?}")) };
    let (mut at, mut z) = (8, Vec::new());
    while at + 8 < file.len() {
        let n = be(at)?;
        if &file[at + 4..at + 8] == b"IDAT" { z.extend_from_slice(file.get(at + 8..at + 8 + n).ok_or("PNG: file ends too early")?); }
        at += n + 12;
    }
    let raw = inflate(&z)?; let row = w * ch;
    if raw.len() < (row + 1) * h { return Err("PNG: too little data".into()); }
    let mut prev = vec![0u8; row]; let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let filter = raw[y * (row + 1)]; let mut line = raw[y * (row + 1) + 1..(y + 1) * (row + 1)].to_vec();
        for i in 0..row {
            let (a, b, c) = (if i >= ch { line[i - ch] } else { 0 } as i32, prev[i] as i32, if i >= ch { prev[i - ch] } else { 0 } as i32);
            let add = match filter {
                0 => 0, 1 => a, 2 => b, 3 => (a + b) / 2,
                4 => { let p = a + b - c; let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs()); if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c } }
                _ => return Err("PNG: wrong filter".into()),
            };
            line[i] = line[i].wrapping_add(add as u8);
        }
        for q in line.chunks_exact(ch) { px.extend_from_slice(&q[..3]); px.push(if ch == 4 { q[3] } else { 255 }); }
        prev = line;
    }
    Ok(Image { w, h, px })
}

/// Not compressed
pub fn write(img: &Image) -> Vec<u8> {
    let mut raw = Vec::with_capacity((img.w * 4 + 1) * img.h);
    for r in img.px.chunks_exact(img.w * 4) { raw.push(0); raw.extend_from_slice(r); }
    let mut z = vec![0x78, 1]; let blocks = raw.chunks(65535).count();
    for (i, b) in raw.chunks(65535).enumerate() { z.push((i + 1 == blocks) as u8); z.extend((b.len() as u16).to_le_bytes()); z.extend((!(b.len() as u16)).to_le_bytes()); z.extend_from_slice(b); }
    let (mut a, mut b) = (1u32, 0u32); for &x in &raw { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
    z.extend((b << 16 | a).to_be_bytes());
    let table: Vec<u32> = (0..256u32).map(|i| (0..8).fold(i, |c, _| if c & 1 == 1 { 0xEDB88320 ^ c >> 1 } else { c >> 1 })).collect();
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = [(img.w as u32).to_be_bytes(), (img.h as u32).to_be_bytes()].concat(); head.extend([8, 6, 0, 0, 0]);
    for (name, body) in [(b"IHDR", &head), (b"IDAT", &z), (b"IEND", &vec![])] {
        out.extend((body.len() as u32).to_be_bytes()); let from = out.len(); out.extend_from_slice(name); out.extend_from_slice(body);
        let crc = !out[from..].iter().fold(!0u32, |c, &x| table[((c ^ x as u32) & 255) as usize] ^ c >> 8); out.extend(crc.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        let img = Image { w: 131, h: 190, px: (0..131 * 190 * 4).map(|i| (i * 7 % 251) as u8).collect() };
        let q = read(&write(&img)).unwrap(); assert!(q.w == 131 && q.h == 190 && q.px == img.px);
        assert!(read(b"\x89PNG\r\n\x1a\nxxxx").is_err()); assert_eq!(base64("aGk="), b"hi");
    }
    #[test]
    fn smaller() {
        let img = Image { w: 4, h: 2, px: [[200, 0, 0, 255], [100, 0, 0, 255], [9, 9, 9, 0], [0, 80, 0, 255]].concat().repeat(2) }; let q = img.smaller(2, 1); assert_eq!(q.px, [150, 0, 0, 255, 0, 80, 0, 128]);
        let q = img.smaller(3, 1); assert_eq!((q.w, q.h, q.px.len()), (3, 1, 12)); assert_eq!(q.px[..4], [175, 0, 0, 255]);
    }
}
