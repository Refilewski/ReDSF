//! The buttons on the screen of a phone and what the fingers on them do (touch.rs says where they lie). Drawn over the finished picture, half transparent, in letters of the system.
use dsf::{canvas::{Canvas, Paint, Path}, controls::{Action, Controls, LEVELS, PAD}, gpu::Image, hud::{put, Push}, pad::Levels, system::letter, touch::{keys, Mode, REACH}, vk::VK_FORMAT_R8G8B8A8_UNORM as RGBA8};

/// high: for which height of the screen the pictures were made; all: a picture for every name; ring, thumb: the two parts of the stick
#[derive(Default)] pub struct Fingers { mode: Mode, held: Vec<(Action, f64)>, thumb: Option<[(f64, f64); 2]>, high: i32, all: Vec<(&'static str, Image)>, ring: Option<Image>, dot: Option<Image> }
/// A word in the middle of 0, 0, so wide at most
fn word(text: &str, wide: f64, size: f64) -> Path {
    let l: Vec<_> = text.chars().map(|c| letter("Arial", 700, c)).collect(); let long: f64 = l.iter().map(|l| l.1).sum(); let k = size.min(wide / long.max(0.1)); let mut x = -long * k / 2.; let mut all = vec![];
    for (shape, step) in l { all.extend(Path(shape).moved([k, 0., 0., k, x, k * 0.36]).0); x += step * k; } Path(all)
}
/// A disc with a rim and a word, as large as r pixels to every side
fn disc(r: f64, name: &str) -> Result<Image, String> {
    let n = (r * 2.).ceil() as usize + 2; let mut c = Canvas::new(n, n, 1., -(n as f64) / 2., -(n as f64) / 2.); let rim = (r * 0.05).max(1.5); c.fill(&Path::disc(0., 0., r), &Paint::Flat([1., 1., 1., 0.95])); c.fill(&Path::disc(0., 0., r - rim), &Paint::Flat([0.12, 0.12, 0.13, 1.])); if !name.is_empty() { c.fill(&word(name, r * 1.5, r * 0.62), &Paint::Flat([1.; 4])); } Image::picture(n, n, &c.bytes(), RGBA8, false)
}
impl Fingers {
    /// What is held, by the buttons of a pad that do the same
    pub fn press(&mut self, mode: Mode, held: Vec<(Action, f64)>, thumb: Option<[(f64, f64); 2]>, c: &Controls) -> Levels { let mut l = [0.; LEVELS]; for (a, v) in &held { if let Some(x) = c.button(*a).checked_sub(PAD).and_then(|i| l.get_mut(i as usize)) { *x = f64::max(*x, *v); } } (self.mode, self.held, self.thumb) = (mode, held, thumb); l }
    pub fn shown(&self) -> bool { self.mode != Mode::Menu }
    /// Before drawing: the pictures for this size of the screen
    pub fn ready(&mut self, (_, h): (i32, i32)) -> Result<(), String> {
        if self.high == h { return Ok(()); } let k = h as f64; self.all.clear(); for key in [Mode::Drive, Mode::Above].into_iter().flat_map(keys) { if !self.all.iter().any(|a| a.0 == key.name) { self.all.push((key.name, disc(key.r * k, key.name)?)); } }
        self.ring = Some(disc(REACH * k, "")?); self.dot = Some(disc(REACH * k * 0.42, "")?); self.high = h; Ok(())
    }
    pub fn draw(&self, (w, h): (i32, i32)) {
        let show = |i: &Image, (x, y): (f64, f64), r: f64, a: f32| { let wide = r * 2. * i.w as f64 / (i.w as f64 - 2.).max(1.); put(&Push { tex: i.tex, screen: [w as f32, h as f32], at: [(x - wide / 2.) as f32, (y - wide / 2.) as f32], turn: [wide as f32, 0., 0., wide as f32], part: [0., 0., 1., 1.], tint: [a; 4], ..Push::default() }); }; let k = h as f64;
        for key in keys(self.mode) { let Some(i) = self.all.iter().find(|a| a.0 == key.name) else { continue }; let [x, y, r] = key.place((w as f64, k)); let on = self.held.iter().any(|a| a.0 == key.action); show(&i.1, (x, y), r, if on { 0.9 } else { 0.42 }); }
        // without a thumb the stick lies where one would rest
        let [middle, at] = self.thumb.unwrap_or([(0.31 * k, 0.61 * k); 2]); let far = (at.0 - middle.0).hypot(at.1 - middle.1).max(1.); let s = (REACH * k / far).min(1.); let at = (middle.0 + (at.0 - middle.0) * s, middle.1 + (at.1 - middle.1) * s); let a = if self.thumb.is_some() { 0.5 } else { 0.25 };
        if let (Some(r), Some(d)) = (&self.ring, &self.dot) { show(r, middle, REACH * k, a * 0.8); show(d, at, REACH * k * 0.42, a * 1.6); }
    }
}
