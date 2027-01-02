//! Falling rain and snow. All of it is in the shaders (rain.vert): nothing is remembered from frame to frame
use crate::{gpu::*, pack::Res, spv};
/// Drops of rain and of a storm, flakes of snow and of a blizzard
const MANY: [u32; 4] = [34000, 64000, 30000, 52000];
/// Dust in the air of a dry day or night, moths for each street lamp, and for how many lamps
const DUST: u32 = 1100; const EACH: u32 = 7; const LAMPS: u32 = 24;
/// The third one is the rain without rays
pub struct Rain(Pipe, Pipe, Pipe);
impl Rain {
    /// On a card with rays the drops ask them for a roof, else the light map of the game says where the sky is open
    pub fn new() -> Res<Option<Rain>> { let of = |vs, fs| gpu().graphics(&Look { vs, fs, colours: &[RGBA8], test: false, write: false, cull: false, blend: true, strip: true, cover: true, ..Look::default() }); let ray = gpu().ray;
        Ok(Some(Rain(of(if ray { spv!("rain.vert") } else { spv!("rain.vert.flat") }, spv!("rain.frag"))?, of(if ray { spv!("motes.vert") } else { spv!("motes.vert.flat") }, spv!("motes.frag"))?, of(spv!("rain.vert.flat"), spv!("rain.frag"))?))) }
    /// Pollen in the sun and moths around the lamps (motes.vert), when nothing falls
    pub fn motes(&self, f: u64) { #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, dust: u32, each: u32 } let g = gpu(); g.bind(&self.1); g.push(&Push { f, dust: DUST, each: EACH }); g.draw(4, DUST + EACH * LAMPS); }
    /// dt: since the last picture, for the speed of the camera; slow: in slow motion the shutter is open for a shorter time of the drops, or a camera that goes round a moment that stands still would draw them as long lines
    pub fn draw(&self, f: u64, dt: f64, slow: f64, sort: usize, rays: bool) { #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, dt: f32, bright: f32, slow: f32 } let g = gpu(); g.bind(if rays { &self.0 } else { &self.2 }); g.push(&Push { f, dt: dt as f32, bright: 0.8, slow: slow as f32 }); g.draw(4, MANY[(sort.max(1) - 1).min(3)]); }
}
