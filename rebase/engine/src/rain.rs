//! Falling rain and snow. All of it is in the shaders (rain.vert): nothing is remembered from frame to frame
use crate::{gpu::*, pack::Res, spv};
/// Drops of rain and of a storm, flakes of snow and of a blizzard
const MANY: [u32; 4] = [26000, 38000, 30000, 52000];
pub struct Rain(Pipe);
impl Rain {
    /// On a card with rays the drops ask them for a roof, else the light map of the game says where the sky is open
    pub fn new() -> Res<Option<Rain>> { Ok(Some(Rain(gpu().graphics(&Look { vs: if gpu().ray { spv!("rain.vert") } else { spv!("rain.vert.flat") }, fs: spv!("rain.frag"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, strip: true, cover: true, ..Look::default() })?))) }
    /// dt: since the last picture, for the speed of the camera; slow: in slow motion the shutter is open for a shorter time of the drops, or a camera that goes round a moment that stands still would draw them as long lines
    pub fn draw(&self, f: u64, dt: f64, slow: f64, sort: usize) { #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, dt: f32, bright: f32, slow: f32 } let g = gpu(); g.bind(&self.0); g.push(&Push { f, dt: dt as f32, bright: 0.62, slow: slow as f32 }); g.d.vkCmdDraw(g.cmd(), 4, MANY[(sort.max(1) - 1).min(3)], 0, 0); }
}
