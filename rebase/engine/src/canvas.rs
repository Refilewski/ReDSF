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

/// Triangles with a colour at every corner, one over another, as the graphics card would draw them: the flat models of the game's signs. The picture reaches equally far from the middle to all sides, y up
pub struct Shaded { n: usize, k: f64, px: Vec<Rgba> }
impl Shaded {
    pub fn new(n: usize, reach: f64) -> Shaded { Shaded { n, k: n as f64 / 2. / reach, px: vec![[0.; 4]; n * n] } }
    /// Place, colour and place on the picture that is laid over it, for each corner
    pub fn triangle(&mut self, c: [([f64; 2], Rgba, [f32; 2]); 3], pic: Option<&Image>) {
        let mid = self.n as f64 / 2.; let q = c.map(|c| [mid + c.0[0] * self.k, mid - c.0[1] * self.k]); let all = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]); if all.abs() < 1e-9 { return; }
        let span = |a: usize| { let (lo, hi) = q.iter().fold((f64::MAX, f64::MIN), |s, p| (s.0.min(p[a]), s.1.max(p[a]))); (lo.max(0.) as usize, (hi.max(0.).ceil() as usize).min(self.n)) }; let ((x0, x1), (y0, y1)) = (span(0), span(1));
        // a pixel on an edge belongs to one of the two triangles only: the edge that is an upper or a left one
        let keeps = |a: [f64; 2], b: [f64; 2]| { let (dx, dy) = ((b[0] - a[0]) * all.signum(), (b[1] - a[1]) * all.signum()); dy < 0. || dy == 0. && dx > 0. }; let own = [keeps(q[1], q[2]), keeps(q[2], q[0]), keeps(q[0], q[1])];
        for y in y0..y1 { for x in x0..x1 {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5); let w1 = ((px - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (py - q[0][1])) / all; let w2 = ((q[1][0] - q[0][0]) * (py - q[0][1]) - (px - q[0][0]) * (q[1][1] - q[0][1])) / all; let w = [1. - w1 - w2, w1, w2];
            if w.iter().zip(own).any(|(w, own)| *w < 0. || *w == 0. && !own) { continue; } let mix = |f: &dyn Fn(usize) -> f32| (0..3).map(|i| f(i) * w[i] as f32).sum::<f32>(); let mut t: Rgba = std::array::from_fn(|k| mix(&|i| c[i].1[k]));
            if let Some(p) = pic { let at = |a: usize, n: usize| ((mix(&|i| c[i].2[a]).rem_euclid(1.) * n as f32) as usize).min(n - 1); let o = (at(1, p.h) * p.w + at(0, p.w)) * 4; for (k, v) in t.iter_mut().enumerate() { *v *= p.px[o + k] as f32 / 255.; } }
            let d = &mut self.px[y * self.n + x]; for k in 0..3 { d[k] = d[k] * (1. - t[3]) + t[k] * t[3]; } d[3] = d[3] * (1. - t[3]) + t[3];
        } }
    }
    pub fn done(self) -> Image { Image { w: self.n, h: self.n, px: self.px.iter().flat_map(|p| { let a = p[3].max(1e-6); [p[0] / a, p[1] / a, p[2] / a, p[3]].map(|x| (x.clamp(0., 1.) * 255. + 0.5) as u8) }).collect() } }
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
