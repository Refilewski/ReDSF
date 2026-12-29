//! Clouds in the air, not the ones painted on the game's sky. Two finished maps of the whole sky fade from one to the other while a third one is drawn, a piece in each frame,
//! (128 of them, or 64 when they are finer) so the price does not depend on the size of the window. A piece is every 16th block of 8x8 pixels across and every 8th down, from the whole sky: a piece that was one corner of it cost 2 ms or 15, and every two seconds the game stuttered. Shapes and light: clouds.comp, how the maps are used: `veil` and `shade` in common.glsl.
use crate::{gpu::*, math::V3, render::{f3, Frame, Veil}, spv};

const SIZE: [u32; 2] = [4096, 1024]; /// The pieces of the simpler clouds and of the finer ones
const APART: [[u32; 2]; 2] = [[16, 8], [8, 8]]; const SHADE: u32 = 512;
const WIND: [f64; 2] = [9., 4.]; const FIRST: [f64; 2] = [1700., 2300.]; // metres a second; where the clouds start, so that the first places are in the sun
struct Map { sky: Image, shade: Image, from: V3, time: f64 }
/// maps: a moment ago, now, being drawn. part: the next piece; whole: everything at once in this frame, then `hold` the result until the next map is ready; key: what the light of the clouds depends on
pub struct Clouds { noise: Image, sky: [Pipe; 2], ground: Pipe, maps: [Map; 3], finer: bool, part: u32, whole: bool, hold: bool, key: usize }
#[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, to: u32, at: [i32; 2], from: [f32; 3], drift: [f32; 2], noise: u32, apart: [u32; 2] }
impl Clouds {
    pub fn new() -> Result<Clouds, String> {
        let g = gpu(); let noise = Image::volume(128, 128, 128, RGBA8)?; g.run(&g.compute(spv!("cloudnoise.comp"), &[])?, &noise.store[0], 128, 128 * 128);
        let map = || -> Result<Map, String> { Ok(Map { sky: Image::target(SIZE[0], SIZE[1], 7, HALF)?, shade: Image::target(SHADE, SHADE, 1, R8)?, from: [0.; 3], time: 0. }) };
        Ok(Clouds { noise, sky: [g.compute(spv!("clouds.comp"), &[0, 0])?, g.compute(spv!("clouds.comp"), &[0, 1])?], ground: g.compute(spv!("clouds.comp"), &[1])?, maps: [map()?, map()?, map()?], finer: false, part: 0, whole: true, hold: false, key: 0 })
    }
    /// After a jump to another place
    pub fn cut(&mut self) { self.whole = true; }
    fn parts(&self) -> u32 { let [x, y] = APART[self.finer as usize]; x * y }
    /// Chooses the maps for this frame. finer: every step of the way through them is looked at
    pub fn begin(&mut self, f: &mut Frame, eye: V3, key: usize, finer: bool) {
        if finer != self.finer { self.finer = finer; self.whole = true; }
        let eye = [eye[0], eye[1].min(600.), eye[2]]; let now = f.time as f64; if key != self.key { self.key = key; self.whole = true; }
        if self.whole { self.part = 0; self.maps[1].from = eye; self.maps[1].time = now; } else { if self.part == self.parts() { self.maps.rotate_left(1); self.part = 0; self.hold = false; } if self.part == 0 { self.maps[2].from = eye; self.maps[2].time = now; } }
        for i in 0..2 { let m = &self.maps[i]; let t = now - m.time; f.veil[i] = Veil { map: m.sky.tex, shade: m.shade.tex, from: f3([m.from[0] + WIND[0] * t, m.from[1], m.from[2] + WIND[1] * t]) }; } // the wind moves the finished maps too
        f.veil_mix = if self.whole || self.hold { 1. } else { self.part as f32 / self.parts() as f32 };
    }
    /// The next piece
    pub fn draw(&mut self, f: u64) {
        let g = gpu(); let (sky, apart, parts) = (&self.sky[self.finer as usize], APART[self.finer as usize], self.parts()); let m = &self.maps[if self.whole { 1 } else { 2 }]; let push = |to: &Image, at, apart| Push { f, to: to.store[0], at, from: f3(m.from), drift: [0, 1].map(|i| (FIRST[i] + WIND[i] * m.time) as f32), noise: self.noise.tex, apart };
        if self.whole || self.part == 0 { g.run(&self.ground, &push(&m.shade, [0; 2], [1; 2]), SHADE, SHADE); }
        if self.whole { g.run(sky, &push(&m.sky, [0; 2], [1; 2]), SIZE[0], SIZE[1]); m.sky.shrink(); self.whole = false; self.hold = true; }
        else { g.run(sky, &push(&m.sky, [(self.part % apart[0]) as i32, (self.part / apart[0]) as i32], apart), SIZE[0] / apart[0], SIZE[1] / apart[1]); self.part += 1; if self.part == parts { m.sky.shrink(); } }
        g.mark("clouds");
    }
}
