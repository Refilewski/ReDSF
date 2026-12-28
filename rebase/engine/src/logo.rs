//! The name of the program as shapes of our own, sharp in every resolution: the letters of the game's font are 31 pixels high, and enlarged to the size of a logo they were blurred. In the manner of that font, but not taken from it.
use dsf::{canvas::{Canvas, Paint, Path, Rgba}, gpu::Image, hud::put, hud::Push, vk::VK_FORMAT_R8G8B8A8_UNORM as RGBA8};

/// How high and how wide the name is, in units of its letters
const HIGH: f64 = 31.; const WIDE: f64 = 82.;
/// A shape with rounded corners: x, y and how far from the corner the bend begins
fn bent(p: &[(f64, f64, f64)]) -> Vec<(f64, f64)> {
    let n = p.len(); (0..n).flat_map(|i| { let ((ax, ay, _), (x, y, r), (bx, by, _)) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]); if r == 0. { return vec![(x, y)]; } let to = |qx: f64, qy: f64| { let l = (qx - x).hypot(qy - y); let r = r.min(l / 2.); (x + (qx - x) / l * r, y + (qy - y) / l * r) }; let (a, b) = (to(ax, ay), to(bx, by));
        (0..=12).map(|k| { let t = k as f64 / 12.; let s = 1. - t; (s * s * a.0 + 2. * s * t * x + t * t * b.0, s * s * a.1 + 2. * s * t * y + t * t * b.1) }).collect() }).collect()
}
/// Outlines go round one way, holes the other
fn letters() -> Path {
    let hole = |mut l: Vec<(f64, f64)>| { l.reverse(); l }; let at = |x: f64, l: Vec<(f64, f64)>| l.into_iter().map(|p| (p.0 + x, p.1)).collect::<Vec<_>>();
    let r = bent(&[(0., 0., 0.), (13., 0., 4.5), (13., 18.5, 4.), (9.1, 18.5, 0.), (13.6, 31., 0.), (10., 31., 0.), (5.7, 18.5, 0.), (3.4, 18.5, 0.), (3.4, 31., 0.), (0., 31., 0.)]);
    let e = bent(&[(0., 12., 4.), (11.6, 12., 4.), (11.6, 22.8, 0.), (3.3, 22.8, 0.), (3.3, 28., 1.5), (8.3, 28., 1.5), (8.3, 25.7, 0.), (11.6, 25.7, 0.), (11.6, 31., 4.), (0., 31., 4.)]);
    let s = bent(&[(0., 0., 4.5), (12.8, 0., 4.5), (12.8, 8.6, 0.), (9.4, 8.6, 0.), (9.4, 3.2, 1.5), (3.4, 3.2, 1.5), (3.4, 11.2, 1.5), (12.8, 17., 3.), (12.8, 31., 4.5), (0., 31., 4.5), (0., 22.4, 0.), (3.4, 22.4, 0.), (3.4, 27.8, 1.5), (9.4, 27.8, 1.5), (9.4, 19.2, 1.5), (0., 13.4, 3.)]);
    let f = bent(&[(0., 0., 0.), (11.4, 0., 0.), (11.4, 3.2, 0.), (3.4, 3.2, 0.), (3.4, 13.9, 0.), (10.2, 13.9, 0.), (10.2, 17.1, 0.), (3.4, 17.1, 0.), (3.4, 31., 0.), (0., 31., 0.)]);
    Path(vec![at(0., r), at(0., hole(bent(&[(3.4, 3.2, 0.), (9.6, 3.2, 1.5), (9.6, 15.3, 1.5), (3.4, 15.3, 0.)]))), at(18.6, e), at(18.6, hole(bent(&[(3.3, 15., 1.5), (8.3, 15., 1.5), (8.3, 19.9, 0.), (3.3, 19.9, 0.)]))),
        at(35.2, bent(&[(0., 0., 0.), (13., 0., 4.5), (13., 31., 4.5), (0., 31., 0.)])), at(35.2, hole(bent(&[(3.4, 3.2, 0.), (9.6, 3.2, 1.5), (9.6, 27.8, 1.5), (3.4, 27.8, 0.)]))), at(53.2, s), at(70.6, f)])
}
fn drawn(tall: usize) -> Canvas { let k = tall as f64 / HIGH; let mut c = Canvas::new((WIDE * k).ceil() as usize, tall, k, 0., 0.); let grey = |v: f32| -> Rgba { [v, v, v, 1.] }; c.fill(&letters(), &Paint::down(0., HIGH, &[(0., grey(1.)), (0.35, grey(0.98)), (1., grey(0.72))])); c }
/// Made for one height in pixels, so that every pixel of it is one of the screen
pub struct Logo { tex: Image, tall: usize }
impl Logo {
    pub fn new(tall: f64) -> Result<Logo, String> { let tall = tall.round().max(8.) as usize; let c = drawn(tall); Ok(Logo { tex: Image::picture(c.w, c.h, &c.bytes(), RGBA8, false)?, tall }) }
    pub fn suits(&self, tall: f64) -> bool { self.tall == tall.round().max(8.) as usize }
    /// x, base: in pixels of the screen, where the letters begin and where they stand
    pub fn draw(&self, x: f64, base: f64, screen: [f32; 2]) { put(&Push { tex: self.tex.tex, screen, at: [x.round() as f32, base.round() as f32 - self.tall as f32], turn: [self.tex.w as f32, 0., 0., self.tex.h as f32], part: [0., 0., 1., 1.], ..Push::default() }); }
}

#[cfg(test)] mod tests { use super::*;
    /// The name fills its picture, the holes in R, e and D are open, and there is room between the letters
    #[test] fn the_letters_are_whole() {
        let c = drawn(310); let b = c.bytes(); let at = |x: f64, y: f64| b[(((y * 10.) as usize) * c.w + (x * 10.) as usize) * 4 + 3]; for (x, y) in [(1., 1.), (1., 30.), (20., 21.), (36., 15.), (60., 15.), (72., 30.), (80., 1.)] { assert_eq!(at(x, y), 255, "{x} {y}"); } for (x, y) in [(6., 9.), (24., 17.), (41., 15.), (16., 15.), (33., 25.), (51., 15.), (68., 15.), (78., 25.)] { assert_eq!(at(x, y), 0, "{x} {y}"); }
    }
}
