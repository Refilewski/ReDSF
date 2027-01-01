//! The first thing in the window, before the graphics card can draw: the car of the pause menu over the whole screen and STARTING across it (the user's wish, 2027-01-01; the real game shows nothing like it). Put together by the processor from the player's own files, given to Windows by `system::first`.
use super::{title::Parts, *}; use crate::{jobs, png::Image};

/// How much of the width the word takes, where its feet stand
const WIDE: f64 = 0.86; const FEET: f64 = 0.90;
/// The letters of the word as lines, 10 high: the game's own are pictures 31 pixels high and far too small for this. Drawn by hand in their manner, as the name of the program is (logo.rs)
type Line = &'static [(f64, f64)]; const TALL: f64 = 10.; const PEN: f64 = 1.05;
const S: &[Line] = &[&[(4., 2.9), (4., 0.9), (3.6, 0.53), (0.9, 0.53), (0.53, 0.9), (0.53, 3.1), (4., 6.7), (4., 9.1), (3.6, 9.47), (0.9, 9.47), (0.53, 9.1), (0.53, 7.1)]]; const T: &[Line] = &[&[(0.53, 0.53), (4., 0.53)], &[(2.26, 0.53), (2.26, 9.47)]];
const A: &[Line] = &[&[(0.53, 9.47), (2.1, 0.53), (2.5, 0.53), (4.07, 9.47)], &[(1.05, 6.9), (3.55, 6.9)]]; const R: &[Line] = &[&[(0.53, 9.47), (0.53, 0.53), (3.6, 0.53), (4., 0.9), (4., 4.7), (3.6, 5.1), (2., 5.1)], &[(2.3, 5.1), (4.07, 9.47)]];
const I: &[Line] = &[&[(0.53, 0.53), (0.53, 9.47)]]; const N: &[Line] = &[&[(0.53, 9.47), (0.53, 0.53), (4., 9.47), (4., 0.53)]]; const G: &[Line] = &[&[(4., 2.9), (4., 0.9), (3.6, 0.53), (0.9, 0.53), (0.53, 0.9), (0.53, 9.1), (0.9, 9.47), (3.6, 9.47), (4., 9.1), (4., 5.4), (2.6, 5.4)]];
const WORD: [(&[Line], f64); 8] = [(S, 4.53), (T, 4.53), (A, 4.6), (R, 4.6), (T, 4.53), (I, 1.06), (N, 4.53), (G, 4.53)]; const GAP: f64 = 1.3;
fn long() -> f64 { WORD.iter().map(|l| l.1).sum::<f64>() + GAP * 7. }
/// How much of a pixel the word covers; u, v: in units of the letters, k: pixels in one
fn ink(u: f64, v: f64, k: f64) -> f32 {
    let mut x = 0.; for (lines, w) in WORD { if u > x - 0.5 && u < x + w + 0.5 { let u = u - x; let d = lines.iter().flat_map(|l| l.windows(2)).map(|s| { let ((ax, ay), (bx, by)) = (s[0], s[1]); let (dx, dy) = (bx - ax, by - ay); let t = (((u - ax) * dx + (v - ay) * dy) / (dx * dx + dy * dy)).clamp(0., 1.); (u - ax - t * dx).hypot(v - ay - t * dy) }).fold(f64::MAX, f64::min); return ((PEN / 2. - d) * k + 0.5).clamp(0., 1.) as f32; } x += w + GAP; } 0.
}
/// A picture read between its points, 0 to 1 in each colour
fn between(p: &Image, x: f64, y: f64) -> [f32; 4] {
    let (x, y) = (x.clamp(0., p.w as f64 - 1.), y.clamp(0., p.h as f64 - 1.)); let (i, j) = (x as usize, y as usize); let (u, v) = ((x - i as f64) as f32, (y - j as f64) as f32); let at = |i: usize, j: usize| &p.px[(j.min(p.h - 1) * p.w + i.min(p.w - 1)) * 4..][..4]; let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
    std::array::from_fn(|k| ((a[k] as f32 * (1. - u) + b[k] as f32 * u) * (1. - v) + (c[k] as f32 * (1. - u) + d[k] as f32 * u) * v) / 255.)
}
pub fn picture(game: &Path, w: usize, h: usize) -> Res<Image> { let car = Parts::read(game, true)?.car.ok_or("no picture of the car")?; Ok(put(&car, w.max(16), h.max(16))) }
fn put(car: &Image, w: usize, h: usize) -> Image {
    let k = (w as f64 * WIDE / long()).min(h as f64 * 0.5 / TALL); let (left, high) = ((w as f64 - long() * k) / 2., h as f64 * FEET - TALL * k);
    let cover = (w as f64 / car.w as f64).max(h as f64 / car.h as f64); let (dx, dy) = ((car.w as f64 - w as f64 / cover) / 2., (car.h as f64 - h as f64 / cover) / 2.);
    let rows = jobs::all(h, |y| { let mut row = Vec::with_capacity(w * 4); let t = y as f32 / h as f32; let dark = 1. - 0.55 * ((t - 0.45) / 0.55).clamp(0., 1.); for x in 0..w {
        let c = between(car, dx + (x as f64 + 0.5) / cover - 0.5, dy + (y as f64 + 0.5) / cover - 0.5); let mut q: [f32; 3] = std::array::from_fn(|i| (c[i] * c[3] + [0.05, 0.055, 0.07][i] * (1. - c[3])) * dark);
        let (u, v) = ((x as f64 + 0.5 - left) / k, (y as f64 + 0.5 - high) / k); let a = if v > -0.5 && v < TALL + 0.5 { ink(u, v, k) } else { 0. };
        for s in &mut q { *s += (1. - *s) * a; } row.extend(q.map(|s| (s * 255. + 0.5) as u8)); row.push(255); } row });
    Image { w, h, px: rows.concat() }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn the_first_picture_has_the_car_and_the_word() {
        let Ok(game) = crate::data::need_game() else { return }; for (w, h) in [(1280, 720), (1024, 768), (2560, 1080), (3840, 2160)] {
            let t = std::time::Instant::now(); let p = picture(&game, w, h).unwrap(); println!("{w}x{h}: {:.0} ms", t.elapsed().as_secs_f64() * 1e3); assert_eq!(p.px.len(), w * h * 4);
            let white = |x: usize, y: usize| p.px[(y * w + x) * 4..][..3].iter().all(|c| *c > 250); let cols: Vec<usize> = (0..w).filter(|x| (h / 2..h).any(|y| white(*x, y))).collect(); let (a, b) = (cols[0] as f64 / w as f64, *cols.last().unwrap() as f64 / w as f64); assert!(a > 0.02 && b < 0.98 && b - a > 0.55, "{a} {b}"); assert!((0..w).all(|x| !white(x, h - 2)), "the word leaves the screen");
            let light = p.px.chunks_exact(4).take(w * h / 2).map(|c| c[1] as usize).sum::<usize>() / (w * h / 2); assert!(light > 20, "no car: {light}");
        }
    }
}
