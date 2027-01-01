//! Panes of glass for the Modern menu: they bend and soften what lies behind them (glass.frag). The user's wish of 2027-01-01, "liquid glass".
use dsf::{spv, gpu::{gpu, Image, Look, Pipe, RGBA8}, hud::{flat, put, Push}};

pub struct Glass { pipe: Pipe, /* to go on with after a pane */ flat: Pipe, behind: Option<Image>, /* as large as that is */ size: (u32, u32) }
/// One pane in pixels. lean: how much further right its upper edge lies; seen: 0 to 1
pub struct Pane { pub at: [f64; 2], pub size: [f64; 2], pub lean: f64, pub round: f64, pub tint: [f32; 4], pub seen: f32 }
impl Glass {
    pub fn new() -> Result<Glass, String> { Ok(Glass { pipe: gpu().graphics(&Look { vs: spv!("sprite.vert"), fs: spv!("glass.frag"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, strip: true, ..Look::default() })?, flat: flat()?, behind: None, size: (0, 0) }) }
    /// Takes what is drawn so far; outside of drawing
    pub fn take(&mut self, from: &Image) -> Result<(), String> {
        if self.size != (from.w, from.h) { self.behind = None; self.behind = Some(Image::target((from.w / 2).max(1), (from.h / 2).max(1), 6.min((from.w.min(from.h) / 2).max(1).ilog2() + 1), RGBA8)?); self.size = (from.w, from.h); }
        if let Some(b) = &self.behind { gpu().wait(); from.copy(b); b.shrink(); gpu().wait(); } Ok(())
    }
    /// k: pixels for one unit of a screen 720 high. The pipe for flat pictures is there again afterwards. False: there is no picture to look through yet
    pub fn pane(&self, k: f64, p: &Pane) -> bool {
        let Some(b) = &self.behind else { return false }; let f = |x: f64| x as f32; let [w, h] = p.size.map(f); gpu().bind(&self.pipe);
        put(&Push { tex: b.tex, k: f(k), screen: [self.size.0 as f32, self.size.1 as f32], at: [f(p.at[0] + p.lean), f(p.at[1])], turn: [w, 0., -f(p.lean), h], part: [0., 0., 1., 1.], place: [w, h], front: [f(p.round).min(w / 2.).min(h / 2.), f(p.lean)], zoom: p.seen, wide: 0, tint: p.tint }); gpu().bind(&self.flat); true
    }
}
