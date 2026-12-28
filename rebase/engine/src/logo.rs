//! The name of the program as shapes, sharp in every resolution: the letters of the game's font (Agency FB) are pictures 31 pixels high, and enlarged to the size of a logo they were blurred. Drawn by hand after these five letters, in their proportions; no font file is used.
use dsf::{canvas::{Canvas, Paint, Path, Rgba}, gpu::Image, hud::put, hud::Push, vk::VK_FORMAT_R8G8B8A8_UNORM as RGBA8};

/// How high and how wide the name is, in pixels of the game's letters
const HIGH: f64 = 30.47; const WIDE: f64 = 82.;
/// A shape with rounded corners: x, y and how far from the corner the bend begins
fn bent(p: &[(f64, f64, f64)]) -> Vec<(f64, f64)> {
    let n = p.len(); (0..n).flat_map(|i| { let ((ax, ay, _), (x, y, r), (bx, by, _)) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]); if r == 0. { return vec![(x, y)]; } let to = |qx: f64, qy: f64| { let l = (qx - x).hypot(qy - y); let r = r.min(l / 2.); (x + (qx - x) / l * r, y + (qy - y) / l * r) }; let (a, b) = (to(ax, ay), to(bx, by));
        (0..=12).map(|k| { let t = k as f64 / 12.; let s = 1. - t; (s * s * a.0 + 2. * s * t * x + t * t * b.0, s * s * a.1 + 2. * s * t * y + t * t * b.1) }).collect() }).collect()
}
/// Where each letter stands is the game's too. Outlines go round one way, holes the other
fn letters() -> Path {
    let at = |x: f64, l: &[(f64, f64, f64)]| bent(l).into_iter().map(|p| (p.0 + x, p.1 - 0.53)).collect::<Vec<_>>(); let hole = |mut l: Vec<(f64, f64)>| { l.reverse(); l };
    Path(vec![
        // R: its leg does not touch the stem
        at(-0.53, &[(0.53, 0.53, 0.), (13., 0.53, 2.2), (13., 16.27, 2.2), (8.2, 16.27, 0.), (13.5, 31., 0.), (10.72, 31., 0.), (4.97, 14., 0.), (10.27, 14., 0.), (10.27, 3., 0.), (3.27, 3., 0.), (3.27, 31., 0.), (0.53, 31., 0.)]),
        at(17.47, &[(0.27, 12., 2.4), (10.73, 12., 2.4), (10.73, 22., 0.8), (2.73, 22., 0.), (2.73, 28.73, 0.3), (8.27, 28.73, 0.3), (8.27, 25.27, 0.), (10.73, 25.27, 0.), (10.73, 31., 2.4), (0.27, 31., 2.4)]), hole(at(17.47, &[(2.73, 14.27, 0.3), (8.27, 14.27, 0.3), (8.27, 20., 0.), (2.73, 20., 0.)])),
        at(34.47, &[(0.53, 0.53, 0.), (13.27, 0.53, 4.8), (13.27, 31., 4.8), (0.53, 31., 0.)]), hole(at(34.47, &[(3.27, 3., 0.), (10.53, 3., 2.6), (10.53, 28.53, 2.6), (3.27, 28.53, 0.)])),
        at(54.47, &[(0.27, 0.53, 2.4), (12.27, 0.53, 2.4), (12.27, 9.73, 0.), (9.53, 9.73, 0.), (9.53, 3., 0.), (3., 3., 0.), (3., 9.5, 1.), (12.27, 20.6, 1.2), (12.27, 31., 2.6), (0.27, 31., 2.4), (0.27, 21.27, 0.), (3., 21.27, 0.), (3., 28.53, 0.), (9.53, 28.53, 0.), (9.53, 21.43, 1.), (0.27, 10.1, 1.2)]),
        at(71.47, &[(0.53, 0.53, 0.), (10.47, 0.53, 0.), (10.47, 3., 0.), (3.27, 3., 0.), (3.27, 14.27, 0.), (10., 14.27, 0.), (10., 16.73, 0.), (3.27, 16.73, 0.), (3.27, 31., 0.), (0.53, 31., 0.)])])
}
fn drawn(tall: usize) -> Canvas { let k = tall as f64 / HIGH; let mut c = Canvas::new((WIDE * k).ceil() as usize, tall, k, 0., 0.); let grey = |v: f32| -> Rgba { [v, v, v, 1.] }; c.fill(&letters(), &Paint::down(0., HIGH, &[(0., grey(1.)), (0.42, grey(1.)), (1., grey(0.7))])); c }
/// Made for one height in pixels, so that every pixel of it is one of the screen
pub struct Logo { tex: Image, tall: usize }
impl Logo {
    pub fn new(tall: f64) -> Result<Logo, String> { let tall = tall.round().max(8.) as usize; let c = drawn(tall); Ok(Logo { tex: Image::picture(c.w, c.h, &c.bytes(), RGBA8, false)?, tall }) }
    pub fn suits(&self, tall: f64) -> bool { self.tall == tall.round().max(8.) as usize }
    /// x, base: in pixels of the screen, where the letters begin and where they stand
    pub fn draw(&self, x: f64, base: f64, screen: [f32; 2]) { put(&Push { tex: self.tex.tex, screen, at: [x.round() as f32, base.round() as f32 - self.tall as f32], turn: [self.tex.w as f32, 0., 0., self.tex.h as f32], part: [0., 0., 1., 1.], ..Push::default() }); }
}

#[cfg(test)] mod tests { use super::*;
    /// The name fills its picture, what is open in the letters is open, and there is room between them
    #[test] fn the_letters_are_whole() {
        let c = drawn(305); let k = c.k; let b = c.bytes(); let at = |x: f64, y: f64| b[(((y * k) as usize) * c.w + (x * k) as usize) * 4 + 3];
        for (x, y) in [(1., 1.), (1., 30.), (11.5, 30.), (6., 14.5), (19., 20.), (24., 20.5), (36., 15.), (46.5, 15.), (60., 1.5), (61., 15.), (60., 29.), (73., 30.), (81., 1.)] { assert_eq!(at(x, y), 255, "{x} {y}"); }
        for (x, y) in [(6., 9.), (3.8, 14.5), (4., 22.), (15., 15.), (23., 16.), (23., 25.), (33., 25.), (41., 15.), (51., 15.), (61., 6.), (61., 24.), (69., 15.), (79., 25.)] { assert_eq!(at(x, y), 0, "{x} {y}"); }
    }
}
