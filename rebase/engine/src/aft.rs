//! What the mirrors in the cabin show where no rays are traced: a small picture of the street behind, drawn before the real one in the light of the original game.
//! Only for Modern and only through the driver's eyes. Seen from the driver's eyes, not from each mirror: the error is the metre between them.
use crate::{gpu::*, math::*, spv}; use crate::render::{f16, f3, Frame, PARTS};

/// 82 degrees wide: the mirror in the middle shows about 25, those at the doors the same, 8 further out
const SIZE: (u32, u32) = (1024, 384); const TALL: f64 = 36.;
pub struct Aft { parts: Vec<Image>, depth: Image, colour: Image, light: [Pipe; 2] }
impl Aft {
    pub fn new() -> Result<Aft, String> {
        let g = gpu(); Ok(Aft { parts: PARTS.iter().map(|p| Image::drawn(SIZE.0, SIZE.1, *p)).collect::<Result<_, _>>()?, depth: Image::target(SIZE.0, SIZE.1, 1, DEPTH)?, colour: Image::target(SIZE.0, SIZE.1, 1, HALF)?, light: [g.compute(spv!("light.comp"), &[])?, g.compute(spv!("light.comp.day"), &[])?] })
    }
    /// back: where the car's rear looks
    pub fn cam(eye: V3, back: V3, near: f64) -> Cam { tilted(eye, add(eye, back, 1.), TALL * std::f64::consts::PI / 180., SIZE.0 as f64 / SIZE.1 as f64, near, 0.) }
    /// The frame's numbers of the real picture, made into those of this one
    pub fn frame(&self, main: &Frame, c: &Cam) -> Frame {
        let vp = f16(&c.vp); let [colour, normal, baked, motion, id] = [0, 1, 2, 3, 4].map(|i| self.parts[i].tex); let (rx, ry, rz, size) = (f3(c.rx), f3(c.ry), f3(c.rz), [SIZE.0 as f32, SIZE.1 as f32]);
        Frame { vp, old: vp, rx, ry, rz, rx_old: rx, ry_old: ry, rz_old: rz, eye: f3(c.eye), eye_old: f3(c.eye), right: f3(c.right), up: f3(c.up), size, full: size, jitter: [0.; 2], jitter_old: [0.; 2], bias: 0., albedo: colour, normal, baked, motion, id, id_old: id, normal_old: normal, depth: self.depth.tex, depth_old: self.depth.tex, colour: self.colour.tex, scene: !0, aft: !0, ..*main }
    }
    /// solid: everything that cannot be seen through, over: the rest. day: nothing of night or rain
    pub fn draw(&self, f: u64, day: bool, solid: impl FnOnce(), over: impl FnOnce()) {
        let g = gpu(); let c: Vec<_> = self.parts.iter().map(|i| (i, true)).collect(); g.pass(&c, Some((&self.depth, true)), solid);
        #[repr(C)] #[derive(Clone, Copy)] struct Ray { f: u64, to: u32 } g.run(&self.light[day as usize], &Ray { f, to: self.colour.store[0] }, SIZE.0, SIZE.1); g.pass(&[(&self.colour, false)], Some((&self.depth, false)), over); g.wait(); g.mark("mirrors");
    }
    /// The real picture is told where to look
    pub fn show(&self, main: &mut Frame, c: &Cam) { main.aft = self.colour.tex; main.aft_vp = f16(&c.vp); }
}
