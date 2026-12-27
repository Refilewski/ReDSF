//! Falling rain. All of it is in the shaders (rain.vert): nothing is remembered from frame to frame
use crate::{gpu::*, pack::Res, spv};
const DROPS: u32 = 15000;
pub struct Rain(Pipe);
impl Rain {
    /// None on a card without rays: the drops ask them for a roof
    pub fn new() -> Res<Option<Rain>> { if !gpu().ray { return Ok(None); } Ok(Some(Rain(gpu().graphics(&Look { vs: spv!("rain.vert"), fs: spv!("rain.frag"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, strip: true, ..Look::default() })?))) }
    /// dt: since the last picture, for the speed of the camera
    pub fn draw(&self, f: u64, dt: f64) { #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, dt: f32, bright: f32 } let g = gpu(); g.bind(&self.0); g.push(&Push { f, dt: dt as f32, bright: 0.62 }); g.d.vkCmdDraw(g.cmd(), 4, DROPS, 0, 0); }
}
