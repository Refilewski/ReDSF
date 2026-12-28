//! Clouds in the air, not the ones painted on the game's sky. Two finished maps of the whole sky fade from one to the other while a third one is drawn, a piece in each frame,
//! so the price does not depend on the size of the window. Shapes and light: clouds.comp, how the maps are used: `veil` and `shade` in common.glsl.
use crate::{gpu::*, math::V3, render::{f3, Frame, Veil}, spv};

const SIZE: [u32; 2] = [4096, 1024]; const ACROSS: u32 = 8; const PARTS: u32 = ACROSS * 8; const SHADE: u32 = 512;
const WIND: [f64; 2] = [9., 4.]; const FIRST: [f64; 2] = [1700., 2300.]; // metres a second; where the clouds start, so that the first places are in the sun
struct Map { sky: Image, shade: Image, from: V3, time: f64 }
/// maps: a moment ago, now, being drawn. part: the next piece; whole: everything at once in this frame, then `hold` the result until the next map is ready; key: what the light of the clouds depends on
pub struct Clouds { noise: Image, sky: Pipe, ground: Pipe, maps: [Map; 3], part: u32, whole: bool, hold: bool, key: usize }
#[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, to: u32, at: [i32; 2], from: [f32; 3], drift: [f32; 2], noise: u32 }
impl Clouds {
    pub fn new() -> Result<Clouds, String> {
        let g = gpu(); let noise = Image::volume(128, 128, 128, RGBA8)?; g.run(&g.compute(spv!("cloudnoise.comp"), &[])?, &noise.store[0], 128, 128 * 128);
        let map = || -> Result<Map, String> { Ok(Map { sky: Image::target(SIZE[0], SIZE[1], 7, HALF)?, shade: Image::target(SHADE, SHADE, 1, R8)?, from: [0.; 3], time: 0. }) };
        Ok(Clouds { noise, sky: g.compute(spv!("clouds.comp"), &[0])?, ground: g.compute(spv!("clouds.comp"), &[1])?, maps: [map()?, map()?, map()?], part: 0, whole: true, hold: false, key: 0 })
    }
    /// After a jump to another place
    pub fn cut(&mut self) { self.whole = true; }
    /// Chooses the maps for this frame
    pub fn begin(&mut self, f: &mut Frame, eye: V3, key: usize) {
        let eye = [eye[0], eye[1].min(600.), eye[2]]; let now = f.time as f64; if key != self.key { self.key = key; self.whole = true; }
        if self.whole { self.part = 0; self.maps[1].from = eye; self.maps[1].time = now; } else { if self.part == PARTS { self.maps.rotate_left(1); self.part = 0; self.hold = false; } if self.part == 0 { self.maps[2].from = eye; self.maps[2].time = now; } }
        for i in 0..2 { let m = &self.maps[i]; let t = now - m.time; f.veil[i] = Veil { map: m.sky.tex, shade: m.shade.tex, from: f3([m.from[0] + WIND[0] * t, m.from[1], m.from[2] + WIND[1] * t]) }; } // the wind moves the finished maps too
        f.veil_mix = if self.whole || self.hold { 1. } else { self.part as f32 / PARTS as f32 };
    }
    /// The next piece
    pub fn draw(&mut self, f: u64) {
        let g = gpu(); let m = &self.maps[if self.whole { 1 } else { 2 }]; let push = |to: &Image, at| Push { f, to: to.store[0], at, from: f3(m.from), drift: [0, 1].map(|i| (FIRST[i] + WIND[i] * m.time) as f32), noise: self.noise.tex };
        if self.whole || self.part == 0 { g.run(&self.ground, &push(&m.shade, [0; 2]), SHADE, SHADE); }
        if self.whole { g.run(&self.sky, &push(&m.sky, [0; 2]), SIZE[0], SIZE[1]); m.sky.shrink(); self.whole = false; self.hold = true; }
        else { let (w, h) = (SIZE[0] / ACROSS, SIZE[1] / (PARTS / ACROSS)); g.run(&self.sky, &push(&m.sky, [(self.part % ACROSS * w) as i32, (self.part / ACROSS * h) as i32]), w, h); self.part += 1; if self.part == PARTS { m.sky.shrink(); } }
        g.mark("clouds");
    }
}
