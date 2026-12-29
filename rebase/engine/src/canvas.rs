//! Small 2D painter for the HUD: smooth shapes, gradients, clipping and pictures. Works like the browser's canvas, which the HUD was written for.
use crate::png::Image;

pub type Rgba = [f32; 4]; // alpha not multiplied in, 0-1
/// "#rgb", "#rgba", "#rrggbb" or "#rrggbbaa"
pub fn hex(s: &str) -> Rgba {
    let d: Vec<u32> = s.bytes().skip(1).map(|c| (c as char).to_digit(16).unwrap_or(0)).collect(); let long = d.len() > 4;
    let at = |i: usize| if long { d.get(i * 2).map(|a| a * 16 + d[i * 2 + 1]) } else { d.get(i).map(|a| a * 17) }.unwrap_or(255) as f32 / 255.;
    [at(0), at(1), at(2), at(3)]
}
pub fn black(a: f64) -> Rgba { [0., 0., 0., a as f32] }

pub enum Paint { Flat(Rgba), Line([f64; 4], Vec<(f64, Rgba)>) } // Line: from x0, y0 to x1, y1
impl Paint {
    pub fn across(x0: f64, x1: f64, stops: &[(f64, Rgba)]) -> Paint { Paint::Line([x0, 0., x1, 0.], stops.to_vec()) }
    pub fn down(y0: f64, y1: f64, stops: &[(f64, Rgba)]) -> Paint { Paint::Line([0., y0, 0., y1], stops.to_vec()) }
    fn at(&self, x: f64, y: f64) -> Rgba {
        match self {
            Paint::Flat(c) => *c,
            Paint::Line([x0, y0, x1, y1], s) => {
                let (dx, dy) = (x1 - x0, y1 - y0); let t = ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy);
                let i = s.iter().position(|q| q.0 >= t).unwrap_or(s.len()); if i == 0 { return s[0].1; } if i == s.len() { return s[i - 1].1; }
                let ((a, p), (b, q)) = (s[i - 1], s[i]); let k = ((t - a) / (b - a)) as f32; std::array::from_fn(|c| p[c] + (q[c] - p[c]) * k)
            }
        }
    }
}

#[derive(Default, Clone)]
pub struct Path(pub Vec<Vec<(f64, f64)>>);
impl Path {
    pub fn poly(p: &[(f64, f64)]) -> Path { Path(vec![p.to_vec()]) }
    pub fn rect(x: f64, y: f64, w: f64, h: f64) -> Path { Path::poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]) }
    /// Points on an arc from angle a to b
    pub fn arc(x: f64, y: f64, r: f64, a: f64, b: f64) -> Vec<(f64, f64)> { let n = ((b - a).abs() * 12.).ceil().max(1.) as i32; (0..=n).map(|i| { let t = a + (b - a) * i as f64 / n as f64; (x + r * t.cos(), y + r * t.sin()) }).collect() }
    pub fn disc(x: f64, y: f64, r: f64) -> Path { Path(vec![Path::arc(x, y, r, 0., std::f64::consts::TAU)]) }
    pub fn round(x: f64, y: f64, w: f64, h: f64, r: f64) -> Path {
        use std::f64::consts::FRAC_PI_2 as Q;
        Path(vec![[Path::arc(x + w - r, y + r, r, -Q, 0.), Path::arc(x + w - r, y + h - r, r, 0., Q), Path::arc(x + r, y + h - r, r, Q, 2. * Q), Path::arc(x + r, y + r, r, 2. * Q, 3. * Q)].concat()])
    }
    pub fn moved(&self, m: [f64; 6]) -> Path { Path(self.0.iter().map(|l| l.iter().map(|&(x, y)| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])).collect()).collect()) }
}

/// A corner of a flat model: its place (y up), its colour, its place on the picture that is laid over the model
pub type Corner = ([f64; 2], Rgba, [f64; 2]);
/// Flat models with coloured corners, painted one after the other into a square picture of n pixels that shows `reach` to every side of the middle. A pixel is asked at four places, so that slanted edges are smooth
pub fn models(n: usize, reach: f64, all: &[(Vec<[Corner; 3]>, Option<Image>)]) -> Image {
    let fine = 2 * n; let mut px = vec![[0f32; 4]; fine * fine]; let step = 2. * reach / fine as f64;
    for (threes, pic) in all { for t in threes {
        let [a, b, c] = t.map(|c| c.0); let twice = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]); if twice.abs() < 1e-12 { continue; }
        let ends = |k: usize, flip: f64| { let v = [a[k], b[k], c[k]].map(|v| (v * flip + reach) / step); (v.iter().fold(f64::MAX, |m, x| m.min(*x)).max(0.) as usize, (v.iter().fold(0f64, |m, x| m.max(*x)).ceil() as usize).min(fine)) }; let ((x0, x1), (y0, y1)) = (ends(0, 1.), ends(1, -1.));
        for y in y0..y1 { for x in x0..x1 {
            let p = [(x as f64 + 0.5) * step - reach, reach - (y as f64 + 0.5) * step]; let part = |u: [f64; 2], v: [f64; 2]| ((u[0] - p[0]) * (v[1] - p[1]) - (v[0] - p[0]) * (u[1] - p[1])) / twice; let w = [part(b, c), part(c, a), part(a, b)]; if w.iter().any(|w| *w < 0.) { continue; }
            let mut own: Rgba = std::array::from_fn(|k| (0..3).map(|i| t[i].1[k] * w[i] as f32).sum()); if let Some(q) = pic { let [u, v] = [0, 1].map(|k| (0..3).map(|i| t[i].2[k] * w[i]).sum::<f64>().rem_euclid(1.)); let o = ((v * q.h as f64) as usize).min(q.h - 1) * q.w + ((u * q.w as f64) as usize).min(q.w - 1); for k in 0..4 { own[k] *= q.px[o * 4 + k] as f32 / 255.; } }
            let under = &mut px[y * fine + x]; for k in 0..4 { under[k] = under[k] * (1. - own[3]) + if k < 3 { own[k] * own[3] } else { own[3] }; }
        } }
    } }
    let px = px.iter().flat_map(|p| [0, 1, 2, 3].map(|k| ((if k < 3 && p[3] > 0. { p[k] / p[3] } else { p[k] }).clamp(0., 1.) * 255.).round() as u8)).collect(); Image { w: fine, h: fine, px }.smaller(n, n)
}

/// k: pixels per unit; x, y: the unit coordinates of the top left corner
pub struct Canvas { pub w: usize, pub h: usize, pub k: f64, x: f64, y: f64, px: Vec<Rgba>, clip: Option<Vec<f32>>, pub alpha: f32 }
impl Canvas {
    pub fn new(w: usize, h: usize, k: f64, x: f64, y: f64) -> Canvas { Canvas { w, h, k, x, y, px: vec![[0.; 4]; w * h], clip: None, alpha: 1. } }
    /// Calls f(pixel, share of the pixel covered) for the pixels of a shape
    fn cover(&self, path: &Path, mut f: impl FnMut(usize, usize, f32)) {
        let pts: Vec<Vec<(f64, f64)>> = path.0.iter().map(|l| l.iter().map(|p| ((p.0 - self.x) * self.k, (p.1 - self.y) * self.k)).collect()).collect(); let all = || pts.iter().flatten();
        let (x0, x1) = (all().map(|p| p.0).fold(f64::MAX, f64::min).floor(), all().map(|p| p.0).fold(f64::MIN, f64::max)); let (y0, y1) = (all().map(|p| p.1).fold(f64::MAX, f64::min).floor(), all().map(|p| p.1).fold(f64::MIN, f64::max));
        if !(x0 <= x1) { return; }
        let (w, h) = ((x1 - x0).ceil() as usize + 3, (y1 - y0).ceil() as usize + 1); let mut acc = vec![0f32; w * h];
        for l in &pts { for i in 0..l.len() { let (a, b) = (l[i], l[(i + 1) % l.len()]); edge(&mut acc, w, h, (a.0 - x0, a.1 - y0), (b.0 - x0, b.1 - y0)); } }
        for j in 0..h {
            let y = y0 as i64 + j as i64; if y < 0 || y >= self.h as i64 { continue; }
            let mut sum = 0f32;
            for i in 0..w { sum += acc[j * w + i]; let c = sum.abs().min(1.); let x = x0 as i64 + i as i64; if c > 1e-3 && x >= 0 && x < self.w as i64 { f(x as usize, y as usize, c); } }
        }
    }
    fn put(&mut self, i: usize, c: Rgba, cover: f32) {
        let a = c[3] * cover * self.alpha * self.clip.as_ref().map_or(1., |m| m[i]); let p = &mut self.px[i];
        for k in 0..3 { p[k] = c[k] * a + p[k] * (1. - a); } p[3] = a + p[3] * (1. - a);
    }
    fn unit(&self, x: usize, y: usize) -> (f64, f64) { ((x as f64 + 0.5) / self.k + self.x, (y as f64 + 0.5) / self.k + self.y) }
    pub fn fill(&mut self, path: &Path, paint: &Paint) {
        let mut todo = vec![]; self.cover(path, |x, y, c| todo.push((x, y, c)));
        for (x, y, c) in todo { let (u, v) = self.unit(x, y); self.put(y * self.w + x, paint.at(u, v), c); }
    }
    /// Line with round ends
    pub fn stroke(&mut self, line: &[(f64, f64)], width: f64, c: Rgba) {
        for y in 0..self.h { for x in 0..self.w {
            let (u, v) = self.unit(x, y);
            let d = line.windows(2).map(|s| { let ((ax, ay), (bx, by)) = (s[0], s[1]); let (dx, dy) = (bx - ax, by - ay); let t = (((u - ax) * dx + (v - ay) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0., 1.); (u - ax - t * dx).hypot(v - ay - t * dy) }).fold(f64::MAX, f64::min);
            let a = ((width / 2. - d) * self.k + 0.5).clamp(0., 1.); if a > 0. { self.put(y * self.w + x, c, a as f32); }
        } }
    }
    /// What is painted until `clip(None)` stays inside the shape
    pub fn clip(&mut self, path: Option<&Path>) {
        self.clip = path.map(|p| { let mut m = vec![0.; self.w * self.h]; self.cover(p, |x, y, c| m[y * self.w + x] = c); m });
    }
    /// Part `from` (x, y, w, h) of a picture into the rectangle `to`, then moved by the matrix. Smoothed over 4x4 pixels (Mitchell), like the browser at high quality.
    pub fn image(&mut self, img: &Image, from: [f64; 4], to: [f64; 4], m: [f64; 6]) {
        let mut todo = vec![]; self.cover(&Path::rect(to[0], to[1], to[2], to[3]).moved(m), |x, y, c| todo.push((x, y, c))); let det = m[0] * m[3] - m[1] * m[2];
        for (x, y, c) in todo {
            let (u, v) = self.unit(x, y); let (u, v) = (u - m[4], v - m[5]); let (u, v) = ((m[3] * u - m[2] * v) / det, (m[0] * v - m[1] * u) / det);
            let q = sample(img, from, (u - to[0]) / to[2] * from[2], (v - to[1]) / to[3] * from[3]); if q[3] > 0. { self.put(y * self.w + x, q, c); }
        }
    }
    /// Pixels with the alpha multiplied in, for the graphics card
    pub fn bytes(&self) -> Vec<u8> { self.px.iter().flatten().map(|x| (x.clamp(0., 1.) * 255. + 0.5) as u8).collect() }
}

fn sample(img: &Image, from: [f64; 4], x: f64, y: f64) -> Rgba {
    let weight = |t: f64| { let t = t.abs(); (if t < 1. { (7. * t - 12.) * t * t + 16. / 3. } else if t < 2. { ((-7. / 3. * t + 12.) * t - 20.) * t + 32. / 3. } else { 0. }) / 6. };
    let (i, j) = ((x - 0.5).floor(), (y - 0.5).floor()); let mut s = [0f64; 4];
    for b in -1..3 { for a in -1..3 {
        let (cx, cy) = (i + a as f64, j + b as f64); let w = weight(x - 0.5 - cx) * weight(y - 0.5 - cy);
        let o = ((from[1] + cy.clamp(0., from[3] - 1.)) as usize * img.w + (from[0] + cx.clamp(0., from[2] - 1.)) as usize) * 4; let p = &img.px[o..o + 4]; let al = p[3] as f64 / 255. * w;
        for k in 0..3 { s[k] += p[k] as f64 / 255. * al; } s[3] += al;
    } }
    let a = s[3].clamp(0., 1.); if a < 1e-4 { return [0.; 4]; }
    [(s[0] / s[3]).clamp(0., 1.) as f32, (s[1] / s[3]).clamp(0., 1.) as f32, (s[2] / s[3]).clamp(0., 1.) as f32, a as f32]
}

/// Adds one edge of a shape: how much each pixel to its right gains, so that a running sum along the row gives the covered area
fn edge(acc: &mut [f32], w: usize, h: usize, a: (f64, f64), b: (f64, f64)) {
    if a.1 == b.1 { return; }
    let (dir, a, b) = if a.1 < b.1 { (1., a, b) } else { (-1., b, a) }; let slope = (b.0 - a.0) / (b.1 - a.1); let mut x = a.0;
    for y in a.1 as usize..h.min(b.1.ceil() as usize) {
        let dy = (y as f64 + 1.).min(b.1) - (y as f64).max(a.1); let next = x + slope * dy; let d = dy * dir; let (x0, x1) = if x < next { (x, next) } else { (next, x) };
        let (first, last) = (x0.floor(), x1.ceil()); let row = &mut acc[y * w..(y + 1) * w]; let i = first as usize;
        if last <= first + 1. { let m = 0.5 * (x + next) - first; row[i] += (d - d * m) as f32; row[i + 1] += (d * m) as f32; }
        else { // the edge crosses several pixels: area to the left of it up to each pixel boundary
            let area = |q: f64| { let t = (q - x0).clamp(0., x1 - x0); t * t / 2. / (x1 - x0) + (q - x1).max(0.) }; let mut done = 0.;
            for c in i..last as usize { let cover = area(c as f64 + 1.) - area(c as f64); row[c] += (d * (cover - done)) as f32; done = cover; }
            row[last as usize] += (d * (1. - done)) as f32;
        }
        x = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn area(p: &Path) -> f64 { let mut c = Canvas::new(64, 64, 1., 0., 0.); c.fill(p, &Paint::Flat([1.; 4])); c.px.iter().map(|p| p[3] as f64).sum() }
    #[test]
    fn covers_the_right_area() {
        assert!((area(&Path::rect(3.25, 4.5, 10.5, 7.25)) - 10.5 * 7.25).abs() < 1e-2);
        assert!((area(&Path::disc(30., 30., 20.)) - 1256.6).abs() < 5.);
        assert!((area(&Path::poly(&[(2.3, 5.1), (60.2, 9.7), (11.9, 40.4)])) - 0.5 * ((60.2 - 2.3) * (40.4 - 5.1) - (11.9 - 2.3) * (9.7 - 5.1f64)).abs()).abs() < 0.5);
        assert_eq!(area(&Path::rect(-20., -20., 200., 200.)).round(), 4096.); assert_eq!(hex("#0009")[3], 0.6); assert_eq!(hex("#969696")[3], 1.);
    }
}
