//! The frame: what is drawn first and into what, the light, the game's picture effects. Shaders are in src/shaders.
//! Order and formulas of the effects: the game's post-processing shaders in SfxMisc.fchunk, values from its moods.
use crate::{clouds::Clouds, gpu::*, math::*, media::{Sky, MOODS}, nr::{self, Nr}, pack::to_half, png, fsr::{self, Upscale}, regen::{Eye, Regen}, sky, spv, vk::*};
use std::time::Instant;

/// Pictures the city and the car are drawn into: colour and gloss, directions, baked light, movement on the screen, number of the material
pub const PARTS: [VkFormat; 5] = [HALF, VK_FORMAT_R16G16B16A16_SNORM, RGBA8, VK_FORMAT_R16G16_SFLOAT, VK_FORMAT_R16_UINT];
pub const NEAR: f64 = 0.2; const ADAPT_RATE: f64 = 0.0247;

/// A mood of the game: light, sky, haze and picture. The same as Air in common.glsl. around, half: the middle of the ambient light, and how much more or less of it comes from the side; sky_up, sky_to, sky_mix, sky_grey: strength of the sky, the colour it goes to and how far, how grey it is; sky, sky_turn, sky_sun: its picture, where that starts, where the sun is in it, clear: the same without clouds;
/// haze_near: 1000 m / where the haze ends, haze_most: how much of it is there; tone: middle grey in the light and in the dark, where they change, the brightest thing; border: strength and width of the dark frame
#[repr(C)] #[derive(Clone, Copy, Default, Debug)]
pub struct Air { pub sun: [f32; 3], pub sky_up: f32, pub spec: [f32; 3], pub sky_mix: f32, pub car_spec: [f32; 3], pub haze_near: f32, pub around: [f32; 3], pub haze_most: f32, pub half: [f32; 3], pub lut: u32, pub haze: [f32; 3], pub grain: f32, pub sky_to: [f32; 3], pub grain_from: f32, pub bloom: [f32; 3], pub glow_from: f32, pub tone: [f32; 4], pub border: [f32; 2], pub sky: u32, pub sky_turn: f32, pub sky_sun: [f32; 3], pub sky_grey: f32, pub clear: u32, pub mirror: [f32; 3], pub boost: f32, pub pane: f32 }
/// Clouds seen from a place, the same as in common.glsl
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Veil { pub map: u32, pub shade: u32, pub from: [f32; 3] }

/// The same as Frame in common.glsl
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct Frame {
    pub vp: [f32; 16], pub old: [f32; 16], pub rx: [f32; 3], pub near: f32, pub ry: [f32; 3], pub time: f32, pub rz: [f32; 3], pub frame: u32,
    pub eye: [f32; 3], pub bias: f32, pub eye_old: [f32; 3], pub sun_size: f32, pub right: [f32; 3], pub fog: f32, pub up: [f32; 3], pub mode: u32,
    pub size: [f32; 2], pub full: [f32; 2], pub jitter: [f32; 2], pub jitter_old: [f32; 2],
    pub pieces: u64, pub cells: u64, pub materials: u64, pub moves: u64, pub car_materials: u64, pub world: u64,
    pub c2: [f32; 3], pub car_cell: u32, pub c3: [f32; 3], pub relief: f32, pub paint: [f32; 4], pub coat: [f32; 4],
    pub albedo: u32, pub normal: u32, pub baked: u32, pub motion: u32, pub id: u32, pub depth: u32, pub noise: u32, pub colour: u32,
    pub rx_old: [f32; 3], pub depth_old: u32, pub ry_old: [f32; 3], pub normal_old: u32, pub rz_old: [f32; 3], pub blue: u32, pub shadow: u32, pub bounce: u32, pub shaft: u32, pub detail: u32, pub set: [[f32; 4]; 4], pub air: Air, pub veil: [Veil; 2], pub veil_mix: f32, pub scene: u32, pub cube: u32, pub panes: u32, pub stains: u32, pub reach: f32, pub sun_dir: [f32; 3], pub flash: [f32; 4], pub sea: [f32; 4], pub car_at: [f32; 4], pub car_fwd: [f32; 4], pub car_go: [f32; 4], pub night: f32, pub wet: u32, pub sea_id: u32, pub lamps_at: u32, pub lamps: u64, pub rooms: u32, pub id_old: u32, pub lit: u32, pub others: u64, pub signs: u64, pub others_n: u32, pub signs_n: u32,
}
/// What a drawing shader is told: the frame's numbers and which piece it draws
#[repr(C)] #[derive(Clone, Copy)] pub struct Go { pub f: u64, pub piece: u32, pub pad: u32 }
pub fn f3(v: V3) -> [f32; 3] { v.map(|x| x as f32) }
pub fn f16(m: &M4) -> [f32; 16] { m.map(|x| x as f32) }

#[repr(C)] #[derive(Clone, Copy, Default)] struct Post { f: u64, src: u32, to: u32, mean: u32, glow: u32, film: u32, full: u32, size: [f32; 2], dir: [f32; 2], tap: [[f32; 2]; 4], k: f32, grain: f32, shift: [f32; 2] }

/// 7 samples that stand for 13 pixels: middle, then pairs taken with one sample between two pixels
fn taps(sigma: f64) -> [[f32; 2]; 4] {
    let g = |x: f64| (-x * x / 2. / sigma.powi(2)).exp(); let pair = |x: f64| { let (a, b) = (g(x), g(x + 1.)); [x + b / (a + b), a + b] };
    let t = [[0., g(0.)], pair(1.), pair(3.), pair(5.)]; let sum = t[0][1] + 2. * (t[1][1] + t[2][1] + t[3][1]); t.map(|[x, w]| [x as f32, (w / sum) as f32])
}

/// 64x64 points with random numbers that are never similar for neighbours, so that the noise of the rays is fine and easy to remove.
/// Each next point goes where there is the most room (after R. Ulichney, "void and cluster", 1993)
fn blue_noise() -> Vec<u8> {
    const N: usize = 64; let reach: Vec<f32> = (0..N * N).map(|i| { let d = |x: usize| x.min(N - x) as f32; (-(d(i % N).powi(2) + d(i / N).powi(2)) / 4.5).exp() }).collect(); let mut out = vec![0; N * N * 4];
    let one = |seed: u64| { let mut r = crate::smoke::Random(seed); let mut full: Vec<f32> = (0..N * N).map(|_| r.next() as f32 * 1e-3).collect(); let mut rank = vec![0u8; N * N];
        for k in 0..N * N { let at = (0..N * N).min_by(|&a, &b| full[a].total_cmp(&full[b])).unwrap(); rank[at] = (k * 256 / (N * N)) as u8; for y in 0..N { for x in 0..N { full[y * N + x] += reach[((y + N - at / N) % N) * N + (x + N - at % N) % N]; } } full[at] += 1e6; } rank };
    std::thread::scope(|s| { let one = &one; let t: Vec<_> = (1..5u64).map(|c| s.spawn(move || one(c * 0x1E3779B97F4A7C15))).collect(); for (c, t) in t.into_iter().enumerate() { for (i, v) in t.join().unwrap().into_iter().enumerate() { out[i * 4 + c] = v; } } }); out
}
fn halton(mut i: u32, b: u32) -> f64 { let (mut f, mut r) = (1., 0.); while i > 0 { f /= b as f64; r += f * (i % b) as f64; i /= b; } r }

/// Pictures of a light that is found with rays: as it comes, the past (this frame and the last one), two for smoothing
struct Noisy { raw: Image, past: [Image; 2], sums: Option<[Image; 2]>, work: [Image; 2] }
impl Noisy {
    fn new(w: u32, h: u32, raw: VkFormat, sums: bool, exact: bool) -> Result<Noisy, String> { let t = |f| Image::target(w, h, 1, f); let long = if exact { VK_FORMAT_R32G32B32A32_SFLOAT } else { HALF }; /* 32 bits: small additions get lost in 16, and the mean of 40 frames came out too dark */ Ok(Noisy { raw: t(raw)?, past: [t(long)?, t(long)?], sums: if sums { Some([t(VK_FORMAT_R16G16_SFLOAT)?, t(VK_FORMAT_R16G16_SFLOAT)?]) } else { None }, work: [t(HALF)?, t(HALF)?] }) }
}
/// Pipelines that need rays. The numbers in calm: over time, between neighbours
struct Rays { lamp: Pipe, lamp_calm: [Pipe; 2], shade: Pipe, shade_calm: [Pipe; 2], bounce: Pipe, bounce_calm: [Pipe; 2], shaft: Pipe, shaft_calm: [Pipe; 2], light: Pipe, near: Pipe }
/// now: which of the pairs belongs to this frame
struct Targets { parts: [Image; 5], normal2: Image, id2: Image, depth: [Image; 2], colour: Image, out: Image, shade: Option<Noisy>, lamp: Option<Noisy>, bounce: Option<Noisy>, shaft: Option<Noisy>, still: [Image; 2], lens: Image, twin: Option<Twin>, scene: Image }
/// For frame generation: the last picture before the picture effects, the one between it and the new one, the same finished
struct Twin { was: Image, mid: Image, out: Image, half: Image, flow: Option<Flow> }
/// For the optical flow: brightness of both pictures at half size, the flow itself from coarse to fine
struct Flow { luma: [Image; 2], ways: Vec<Image> }
#[derive(Clone, Copy)] struct Last { vp: [f32; 16], eye: [f32; 3], rays: [[f32; 3]; 3], jitter: [f32; 2] }
/// What the picture looks like. rich: light, shadows and reflections from rays instead of the original ones, and the effects below it; edges: 0 as they are, 1 FXAA, 2 from many frames (TAA); scale: size of what is drawn against the window; film, mood, hour: numbers in FILMS, MOODS and sky::HOURS; detail: how many rays, 0 to 3
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Style { pub rich: bool, pub paths: bool, pub shafts: bool, pub blur: bool, pub focus: bool, pub flare: bool, pub fringe: bool, pub sharp: bool, pub lag: bool, pub frame: bool, pub clouds: bool, pub relief: bool, pub large: bool, pub twice: bool, pub nr: bool, pub rain: bool, pub storm: bool, pub snow: bool, pub neural: bool, pub maps: bool, pub edges: usize, pub gen: usize, pub scale: f64, pub sync: usize, pub hdr: usize, pub film: usize, pub mood: usize, pub hour: usize, pub power: usize, pub detail: usize }
/// Name in the file and on the command line, in the menu, where it is
pub const SWITCHES: [(&str, &str, fn(&mut Style) -> &mut bool); 20] = [("rays", "New light from rays", |s| &mut s.rich), ("paths", "Path tracing", |s| &mut s.paths), ("shafts", "Sun shafts", |s| &mut s.shafts), ("blur", "Motion blur", |s| &mut s.blur), ("focus", "Depth of field", |s| &mut s.focus),
    ("flare", "Lens flare", |s| &mut s.flare), ("fringe", "Colour fringe", |s| &mut s.fringe), ("sharp", "Sharpening", |s| &mut s.sharp), ("antilag", "Radeon Anti-Lag 2", |s| &mut s.lag), ("frame", "Dark frame", |s| &mut s.frame), ("clouds", "Volumetric clouds", |s| &mut s.clouds), ("relief", "Depth of walls (parallax)", |s| &mut s.relief), ("large", "Textures 4x larger", |s| &mut s.large), ("twice", "Frame generation", |s| &mut s.twice), ("dlss5", "DLSS 5", |s| &mut s.nr), ("rain", "Rain", |s| &mut s.rain), ("storm", "Storm", |s| &mut s.storm), ("snow", "Snow", |s| &mut s.snow), ("neural", "Neural denoiser (FSR)", |s| &mut s.neural), ("maps", "Real materials (roughness)", |s| &mut s.maps)];
pub const EDGES: [&str; 4] = ["Off", "FXAA", "TAA", "FSR 4"]; pub const GENS: [&str; 4] = ["Frame blend", "Optical flow", "Motion and depth", "FSR"]; pub const SCALES: [f64; 7] = [0.5, 0.59, 0.67, 0.77, 1., 1.5, 2.]; pub const SYNCS: [(&str, Sync); 3] = [("V-Sync", Sync::Screen), ("Newest picture", Sync::Newest), ("Do not wait", Sync::Now)]; /* how bright white is on a screen in HDR, cd/m2; 0: off */ pub const PAPERS: [u32; 6] = [0, 120, 160, 200, 250, 300];
/// How much of the picture comes from DLSS 5: the rest is the engine's own. Above 100 %: what it changes is exaggerated
pub const POWERS: [f32; 12] = [0.25, 0.5, 0.75, 1., 1.25, 1.5, 2., 3., 4., 5., 7.5, 10.]; const FULL: usize = 3;
/// What happens to the finished picture. The game for consoles had colour tables, film grain and a dark frame. The one for PC was sold without them, and the mod "PostProcess Enable" brings them back
pub const FILMS: [&str; 4] = ["Console", "Console, fine grain", "PC as sold", "Modern"];
fn clear_day() -> usize { MOODS.iter().position(|m| m.0 == "ClearDay").unwrap_or(0) }
const SORTS: [&str; 4] = ["dry", "rain", "storm", "snow"];
impl Style {
    pub fn new() -> Style { Style { rich: true, paths: true, shafts: true, blur: true, focus: false, flare: true, fringe: false, sharp: true, lag: true, frame: true, clouds: true, relief: true, large: true, twice: false, nr: false, rain: false, storm: false, snow: false, neural: false, maps: true, edges: if fsr::there().0 { 3 } else { 2 }, gen: 3, scale: 1., sync: 0, hdr: 0, film: 3, mood: clear_day(), hour: 1, power: FULL, detail: 2 } }
    /// The game as sold for PC: its own light, sky, textures and picture, in the mood of free driving
    pub fn original() -> Style { Style { rich: false, paths: false, shafts: false, blur: false, focus: false, flare: false, fringe: false, sharp: false, lag: true, frame: false, clouds: false, relief: false, large: false, twice: false, nr: false, rain: false, storm: false, snow: false, neural: false, maps: false, edges: 1, gen: 3, scale: 1., sync: 0, hdr: 0, film: 2, mood: clear_day(), hour: 0, power: FULL, detail: 2 } }
    /// The same as the console versions showed it: colour table, grain and dark frame
    pub fn console() -> Style { Style { film: 0, frame: true, ..Style::original() } }
    /// Everything that costs time, as the level says. Max of Modern also turns on DLSS 5 (when its folder is there) and frame generation, the other levels turn them off. What is a matter of taste (mood, picture, blur and so on) stays
    pub fn with_quality(self, q: usize) -> Style {
        let q = q.min(QUALITY.len() - 1); let detail = if self.rich { [0, 0, 1, 2, 2, 3] } else { [0, 0, 0, 2, 3, 3] }[q]; let scale = if self.rich { [0.5, 0.59, 0.67, 0.77, 1., 1.25] } else { [0.5, 0.77, 1., 1., 1., 1.5] }[q];
        Style { scale, detail, edges: if self.edges >= 2 && (self.rich || q > 3) { self.edges } else if self.rich || q > 3 { if self.rich && fsr::there().0 { 3 } else { 2 } } else { 1 }, paths: self.rich && q > 3, shafts: self.rich && q > 1, clouds: self.rich && q > 1, large: q > if self.rich { 2 } else { 3 }, nr: if self.rich && nr::there() { q == QUALITY.len() - 1 } else { self.nr }, twice: if self.rich { q == QUALITY.len() - 1 } else { self.twice }, ..self }
    }
    /// The best picture that still drives smoothly on an RX 9070 at 2560x1440 (measured 2026-12-27: Max costs as much as Ultra, and 77 % looks like 100 %): every effect, DLSS 5, FSR 4 and FSR's generated frames.
    /// The mood, the time of day and the weather stay, they are a matter of taste
    pub fn best(self) -> Style { let s = Style { hdr: self.hdr, mood: self.mood, hour: self.hour, rain: self.rain, storm: self.storm, snow: self.snow, neural: false, ..Style::new() }.with_quality(QUALITY.len() - 1); Style { scale: 0.77, gen: 3, power: 5, twice: true, ..s } }
    /// The level these settings are the same as; None: the user's own mixture
    pub fn quality(&self) -> Option<usize> { (0..QUALITY.len()).find(|&q| self.with_quality(q) == *self) }
    /// Do the street lamps throw shadows: at night, except where only one ray in all is wanted
    pub fn lamps(&self) -> bool { self.rich && self.hour == sky::NIGHT && self.detail > 0 }
    pub fn text(mut self) -> String { let mut t: String = SWITCHES.iter().map(|s| format!("{}={}\n", s.0, *(s.2)(&mut self) as u8)).collect(); t += &format!("edges={}\nframes={}\nscale={}\nsync={}\nhdr={}\nfilm={}\nmood={}\nhour={}\ndlss5power={}\ndetail={}\n", self.edges, self.gen, self.scale, self.sync, self.hdr, self.film, MOODS[self.mood].0, sky::HOURS[self.hour].0, POWERS[self.power], self.detail); t }
    /// What has to be read to get from these settings to others, in one line
    pub fn towards(self, to: Style) -> String { let bare = |s: Style| s.with_weather(0).text(); let (a, b) = (bare(self), bare(to)); let mut o: Vec<String> = a.lines().zip(b.lines()).filter(|(a, b)| a != b).map(|(_, b)| b.into()).collect(); if self.sort() != to.sort() { o.push(format!("weather={}", SORTS[to.sort()])); } o.join(" ") }
    /// Lines like in `text`; what is not understood stays as it was. look=original, console or modern: all of it as that look comes; quality=potato to max: see with_quality
    pub fn read(&mut self, text: &str) { for (k, v) in text.split_whitespace().filter_map(|l| l.split_once('=')) { if k == "look" { *self = LOOKS[LOOKS.iter().position(|l| l.0 == v).unwrap_or(MODERN)].2(); } if (k, v) == ("quality", "best") { *self = self.best(); } if let ("quality", Some(i)) = (k, QUALITY.iter().position(|q| q.eq_ignore_ascii_case(v))) { *self = self.with_quality(i); } if let ("weather", Some(i)) = (k, SORTS.iter().position(|w| *w == v)) { *self = self.with_weather(i); } if let ("mood", Some(i)) = (k, MOODS.iter().position(|m| m.0 == v)) { self.mood = i; } if let ("hour", Some(i)) = (k, sky::HOURS.iter().position(|h| h.0 == v)) { self.hour = i; } let n: Option<f64> = v.parse().ok(); let Some(n) = n else { continue }; match k { "edges" => self.edges = (n as usize).min(3), "frames" => self.gen = (n as usize).min(3), "scale" => self.scale = n.clamp(0.33, 2.), "sync" => self.sync = (n as usize).min(2), "dlss5power" => self.power = POWERS.iter().enumerate().min_by(|a, b| (*a.1 as f64 - n).abs().total_cmp(&(*b.1 as f64 - n).abs())).map_or(FULL, |p| p.0), "detail" => self.detail = (n as usize).min(3), "hdr" => self.hdr = (n as usize).min(PAPERS.len() - 1), "film" => self.film = (n as usize).min(FILMS.len() - 1), _ => for s in &SWITCHES { if s.0 == k { *(s.2)(self) = n > 0.; } } } } if self.storm { self.rain = false; } if self.wet() { self.snow = false; } }
    /// The first word that `read` would not understand
    pub fn odd(text: &str) -> Option<&str> { text.split_whitespace().find(|w| { let Some((k, v)) = w.split_once('=') else { return true }; !match k { "look" => LOOKS.iter().any(|l| l.0 == v), "quality" => v == "best" || QUALITY.iter().any(|q| q.eq_ignore_ascii_case(v)), "weather" => SORTS.contains(&v), "mood" => MOODS.iter().any(|m| m.0 == v), "hour" => sky::HOURS.iter().any(|h| h.0 == v), _ => v.parse::<f64>().is_ok() && Style::new().text().lines().any(|l| l.split_once('=').is_some_and(|l| l.0 == k)) } }) }
    /// Switches one of SWITCHES. Of rain, storm and snow there is only one at a time
    pub fn flip(&mut self, i: usize) { let b = (SWITCHES[i].2)(self); *b = !*b; let on = *b; match SWITCHES[i].0 { "rain" if on => (self.storm, self.snow) = (false, false), "storm" if on => (self.rain, self.snow) = (false, false), "snow" if on => (self.rain, self.storm) = (false, false), _ => {} } }
    /// Does it rain; a storm has rain too
    pub fn wet(&self) -> bool { self.rain || self.storm }
    /// Clouds from one end of the sky to the other
    pub fn grey(&self) -> bool { self.wet() || self.snow }
    pub fn night(&self) -> bool { self.hour == sky::NIGHT }
    /// The weather by number: dry, rain, storm, snow
    pub fn sort(&self) -> usize { if self.storm { 2 } else if self.snow { 3 } else { self.rain as usize } }
    pub fn with_weather(self, i: usize) -> Style { Style { rain: i == 1, storm: i == 2, snow: i == 3, ..self } }
    /// K: the next one
    pub fn weather(self) -> Style { self.with_weather((self.sort() + 1) % 4) }
    /// The same as in common.glsl
    fn mode(&self) -> u32 { let on = |b: bool, bit: u32| b as u32 * bit; let edges = on(self.edges == 1, 128); if self.rich { 1 | on(self.shafts, 2) | on(self.paths, 4) | on(self.flare, 8) | on(self.fringe, 16) | on(self.focus, 32) | on(self.sharp, 64) | on(self.clouds, 256) | on(self.wet(), 512) | on(self.storm, 1024) | on(self.snow, 2048) | on(self.maps, 4096) | edges } else { on(self.wet(), 512) | on(self.storm, 1024) | on(self.snow, 2048) | edges } }
}
/// The styles to choose from: name in the file, in the menu, how it comes
pub const LOOKS: [(&str, &str, fn() -> Style); 3] = [("original", "Original", Style::original), ("console", "Console", Style::console), ("modern2", "Modern", Style::new)]; pub const MODERN: usize = 2;
pub const QUALITY: [&str; 6] = ["Potato", "Low", "Medium", "High", "Ultra", "Max"]; pub const DETAILS: [&str; 4] = ["Low", "Medium", "High", "Full"];
/// Each style keeps what was changed in it. Waiting for the screen and Anti-Lag belong to the computer, so they are common
#[derive(Clone, Copy, PartialEq)] pub struct Looks { pub all: [Style; 3], pub now: usize }
impl Looks {
    pub fn new() -> Looks { Looks { all: LOOKS.map(|l| l.2()), now: MODERN } }
    pub fn style(&self) -> Style { self.all[self.now] }
    pub fn change(&mut self, s: Style) { self.all[self.now] = s; for b in &mut self.all { (b.lag, b.sync, b.hdr) = (s.lag, s.sync, s.hdr); } }
    /// The style as it came
    pub fn reset(&mut self) { let s = self.style(); self.change(Style { lag: s.lag, sync: s.sync, hdr: s.hdr, ..LOOKS[self.now].2() }); }
    pub fn text(&self) -> String { format!("look={}\n", LOOKS[self.now].0) + &LOOKS.iter().zip(&self.all).map(|(l, s)| format!("[{}]\n{}", l.0, s.text())).collect::<String>() }
    /// A file from before the styles has no names in it: all of it is the modern one. Parts with an unknown name are left out, also "modern": the look until 2026-12-26, whose settings do not fit the new one.
    /// Until 2026-12-27 Console was a switch inside Original
    pub fn read(&mut self, text: &str) {
        let mut at = MODERN; for l in text.lines().map(str::trim) { let is = |n: &str| LOOKS.iter().position(|k| k.0 == n); if let Some(i) = l.strip_prefix("look=").and_then(is) { self.now = i; } else if let Some(i) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')).and_then(is) { at = i; } else if l.starts_with('[') { at = LOOKS.len(); } else if let Some(s) = self.all.get_mut(at) { s.read(l); } }
        if !text.contains("[console]") && self.all[0].film < 2 { self.all[1] = self.all[0]; self.all[0].film = 2; self.all[0].frame = false; if self.now == 0 { self.now = 1; } }
        self.change(self.style());
    }
}
pub struct Screen { light: Pipe, rays: Option<Rays>, still: Pipe, between: Pipe, scatter: [Pipe; 2], send: Pipe, tone: [Pipe; 3], nr: Option<Nr>, feed: Pipe, regen: std::cell::RefCell<Option<Regen>>, larger: std::cell::RefCell<Option<Upscale>>, middle: std::cell::RefCell<Option<fsr::Between>>, given: Pipe, flow: [Pipe; 4], ms: f32, jump: bool, twin: bool, lens: Pipe, post: Vec<Pipe>, noise: Image, blue: Image, spots: Vec<Image>, shades: Vec<f32>, moods: Vec<(Air, Image)>, _skies: Vec<[Image; 2]>, hours: Vec<(sky::Air, Image)>, clouds: Option<Clouds>, pub storm: Storm, steady: Option<([f32; 3], [f32; 3], [f32; 3])>, logs: Image, mean: Image, glow: Vec<[Image; 2]>, bloom: Vec<[Image; 2]>, t: Option<Targets>, world: Option<Accel>, seen: Option<Instant>, begun: Instant, last: Option<Last>, now: usize, made: Option<(Style, bool)>, rich: bool, pub f: Frame, pub w: i32, pub h: i32, size: (u32, u32), pub look: Style, show: f32, pub part: Part, /* for measuring the denoisers: only the mean of all frames, nothing smoothed */ pub truth: bool, /* a fixed moment of the wind, for comparing pictures */ pub wind: Option<f32>, /* films: a moment between the hours, see sky::Air::between */ pub sun: Option<f64>, /* a film: every frame lasts as long as the last one, however long it was drawn */ pub steps: bool, sunned: Option<(f64, sky::Air, Image, f32)> }
/// Lightning. from: when the last one began, next: when the next one comes, far: metres to it; heard: is there a new one the sound does not know of
#[derive(Default)] pub struct Storm { from: f64, next: f64, dir: V3, far: f64, seed: f64, pub heard: Option<f64> }
impl Storm {
    /// Where the lightning is and how bright, if there is one. DSF_BOLT=1: one that stays, for pictures
    fn now(&mut self, on: bool, t: f64) -> Option<(V3, f64)> {
        if !on { self.next = 0.; return None; } let stay = std::env::var_os("DSF_BOLT").is_some(); if self.next == 0. { self.next = t + if stay { 0. } else { 2. }; }
        if t >= self.next && !(stay && self.far > 0.) { let mut r = crate::smoke::Random((t * 1e4) as u64 * 0x9E3779B97F4A7C15 + 77); r.next(); let mut n = || r.next(); let a = if stay { 0.4 } else { n() * std::f64::consts::TAU }; self.far = 700. + 4300. * n() * n(); self.seed = 1. + n() * 90.; self.dir = norm([a.sin(), 0.62, a.cos()]); self.from = t; self.next = t + 3.5 + 11. * n(); self.heard = Some(self.far); }
        if stay { return Some((self.dir, 0.8)); } let t = t - self.from; if self.far == 0. || !(0. ..0.7).contains(&t) { return None; } let hit = |at: f64, k: f64| if t < at { 0. } else { k * (-(t - at) * 15.).exp() }; let k = (hit(0., 0.8) + hit(0.09, 1.) + hit(0.26, 0.6)) * (1800. / self.far).clamp(0.35, 1.3); (k > 0.01).then_some((self.dir, k))
    }
}
/// For comparing with the game (remote.rs): all of the light, without the sun, or only the colours in even light without haze
#[derive(Clone, Copy, PartialEq)] pub enum Part { All, NoSun, Even }
#[repr(C)] #[derive(Clone, Copy)] struct Ray { f: u64, to: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct Calm { f: u64, src: u32, to: u32, past: u32, keep: u32, was: u32, sums: u32, step: i32, most: f32 }
#[repr(C)] #[derive(Clone, Copy)] struct Still { f: u64, src: u32, past: u32, to: u32, fresh: f32 }
/// The field of the game's table of shadows the camera is in (0x6AC3C0)
fn field(eye: V3) -> usize { let at = |x: f64| ((x.clamp(-4500., 4500.) * 38. / 9000. + 19.) * 0.5) as usize; at(eye[2]) * 20 + at(eye[0]) }
/// The sky of sky.rs as a picture for the shaders
fn hour_picture(a: &sky::Air) -> Result<Image, String> { let t = Image::still(sky::W as u32, sky::H as u32, 1, 1, HALF)?; let px: Vec<u16> = a.px.iter().flat_map(|c| [c[0], c[1], c[2], 1.]).map(to_half).collect(); t.send(bytes(&px), &[0], [0, 0, sky::W as u32, sky::H as u32, 1]); Ok(t) }
impl Screen {
    /// moods: in the order of MOODS, each with its colour table: 16^3, RGBA, blue slowest. skies: all that the moods use. noise: 128 x 128, one channel. shades: 20 x 20 fields of the city
    pub fn new(moods: &[(Air, Vec<u8>)], skies: &[Sky], noise: &[u8], spots: &[crate::pack::Dds; 2], shades: &[f32]) -> Result<Screen, String> {
        if moods.len() != MOODS.len() || moods.iter().any(|m| m.1.len() != 16 * 16 * 16 * 4) || noise.len() != 128 * 128 || shades.len() != 400 { return Err("The game's colour tables, film grain or table of shadows have a different size than expected".into()); }
        let g = gpu(); let n = Image::still(128, 128, 1, 1, R8)?; n.send(noise, &[0], [0, 0, 128, 128, 1]); let domes = skies.iter().map(|s| { let i = Image::still(2048, 512, 1, 10, HALF)?; i.send(bytes(&s.px), &[0], [0, 0, 2048, 512, 1]); i.shrink(); let c = Image::still(64, 64, 1, 1, HALF)?; c.send(bytes(&s.clear), &[0], [0, 0, 64, 64, 1]); Ok([i, c]) }).collect::<Result<Vec<_>, String>>()?;
        let moods = moods.iter().zip(MOODS).map(|((a, px), m)| { let k = skies.iter().position(|s| s.name == m.2).ok_or("a mood without a sky")?; let l = Image::still(16, 16, 16, 1, RGBA8)?; l.send(px, &[0], [0, 0, 16, 16, 16]); Ok((Air { lut: l.tex, sky: domes[k][0].tex, clear: domes[k][1].tex, sky_turn: skies[k].turn, sky_sun: skies[k].sun, ..*a }, l)) }).collect::<Result<Vec<_>, String>>()?;
        let hours = (0..sky::HOURS.len()).map(|i| { let a = sky::Air::new(i); let t = hour_picture(&a)?; Ok((a, t)) }).collect::<Result<Vec<_>, String>>()?;
        let mut glow = vec![]; for (w, h) in [(320, 176), (160, 88), (80, 44), (40, 22)] { glow.push([Image::target(w, h, 1, HALF)?, Image::target(w, h, 1, HALF)?]); } // picture and a spare one for the other direction
        let mut bloom = vec![]; for (w, h) in [(640, 360), (320, 180), (160, 90), (80, 45)] { bloom.push([Image::target(w, h, 1, HALF)?, Image::target(w, h, 1, HALF)?]); } // sizes as in the game
        let post = (0..8).map(|i| g.compute(spv!("post.comp"), &[i])).collect::<Result<_, _>>()?;
        let mut two = vec![]; for d in spots { two.push(Image::compressed(d, false)?.ok_or("the spots of the windows are in an unknown format")?); }
        let blue = Image::still(64, 64, 1, 1, RGBA8)?; blue.send(&blue_noise(), &[0], [0, 0, 64, 64, 1]);
        let rays = if g.ray { let calm = |half| -> Result<[Pipe; 2], String> { Ok([g.compute(spv!("calm.comp"), &[0, half, 0])?, g.compute(spv!("calm.comp"), &[1, half, 0])?]) }; Some(Rays { lamp: g.compute(spv!("shade.comp"), &[1])?, lamp_calm: [g.compute(spv!("calm.comp"), &[0, 0, 1])?, g.compute(spv!("calm.comp"), &[1, 0, 1])?], shade: g.compute(spv!("shade.comp"), &[0])?, shade_calm: calm(0)?, bounce: g.compute(spv!("bounce.comp"), &[])?, bounce_calm: calm(1)?, shaft: g.compute(spv!("shaft.comp"), &[])?, shaft_calm: calm(2)?, light: g.compute(spv!("light.comp.trace"), &[])?, near: g.compute(spv!("light.comp.near"), &[])? }) } else { None };
        Ok(Screen { shades: shades.to_vec(), light: g.compute(spv!("light.comp"), &[])?, rays, still: g.compute(spv!("still.comp"), &[])?, between: g.compute(spv!("between.comp"), &[])?, scatter: [g.compute(spv!("scatter.comp"), &[0])?, g.compute(spv!("scatter.comp"), &[1])?], send: g.compute(spv!("send.comp"), &[])?, tone: [g.compute(spv!("tone.comp"), &[0])?, g.compute(spv!("tone.comp"), &[1])?, g.compute(spv!("tone.comp"), &[2])?], nr: None, feed: g.compute(spv!("regen.comp"), &[])?, regen: Default::default(), larger: Default::default(), middle: Default::default(), given: g.compute(spv!("fsr.comp"), &[])?, flow: [g.compute(spv!("flow.comp"), &[0])?, g.compute(spv!("flow.comp"), &[1])?, g.compute(spv!("flow.comp"), &[2])?, g.compute(spv!("flow.comp"), &[3])?], ms: 16.7, jump: true, twin: false, lens: g.compute(spv!("lens.comp"), &[])?, made: None, blue, spots: two, world: None, now: 0, rich: false, size: (0, 0), part: Part::All, truth: false, wind: None, sun: None, steps: false, sunned: None, show: std::env::var("DSF_SHOW").ok().and_then(|s| s.parse().ok()).unwrap_or(0.), look: Style::new(), post, noise: n, moods, _skies: domes, hours, clouds: None, storm: Storm::default(), steady: None, logs: Image::target(128, 128, 8, HALF)?, mean: Image::target(1, 1, 1, VK_FORMAT_R32_SFLOAT)?, glow, bloom, t: None, seen: None, begun: Instant::now(), last: None, f: Frame::default(), w: 0, h: 0 })
    }
    /// The size of the window
    pub fn resize(&mut self, w: i32, h: i32) -> Result<(), String> {
        let rich = self.look.rich && self.rays.is_some(); let k = self.look.scale; let size = ((w as f64 * k).round() as u32, (h as f64 * k).round() as u32); let moves = self.sun.is_some(); let old = self.made.replace((self.look, moves)); let made_of = |(s, moves): (Style, bool)| (s.rich, s.scale, s.edges.max(1), s.blur || s.focus, s.shafts, s.clouds, (s.twice, s.gen), s.nr, s.lamps() || moves && s.rich && s.detail > 0, s.neural);
        if (w, h) == (self.w, self.h) && old.map(made_of) == Some(made_of((self.look, moves))) { if old.is_some_and(|(o, _)| Style { power: o.power, sync: o.sync, hdr: o.hdr, lag: o.lag, hour: if moves { o.hour } else { self.look.hour }, ..self.look } != o) { self.last = None; } return Ok(()); } // the same pictures will do
        let (soft, lens) = (self.look.edges >= 2, rich && (self.look.blur || self.look.focus)); let half = (size.0.div_ceil(2), size.1.div_ceil(2));
        crate::log::stage(&format!("pictures made anew: window {w}x{h}, drawn at {}x{}; {}", size.0, size.1, old.map_or(self.look.text().replace('\n', " "), |o| o.0.towards(self.look))));
        if !self.look.nr { self.nr = None; } else if self.nr.is_none() { self.nr = Some(Nr::new()); } self.t = None; (self.w, self.h, self.size, self.rich) = (w, h, size, rich); self.last = None; if !(rich && self.look.clouds) { self.clouds = None; } else if self.clouds.is_none() { self.clouds = Some(Clouds::new()?); } let t = |f| Image::target(size.0, size.1, 1, f); let full = |f| Image::target(w as u32, h as u32, 1, f); let small = |f| Image::target(8, 8, 1, f);
        let small_ = |f| Image::target(size.0, size.1, 1, f); self.t = Some(Targets { parts: [t(PARTS[0])?, t(PARTS[1])?, t(PARTS[2])?, t(PARTS[3])?, t(PARTS[4])?], normal2: t(PARTS[1])?, id2: t(PARTS[4])?, depth: [t(DEPTH)?, t(DEPTH)?], colour: t(HALF)?, out: full(RGBA8)?,
            shade: if rich { Some(Noisy::new(size.0, size.1, VK_FORMAT_R16G16_SFLOAT, false, self.truth)?) } else { None }, lamp: if rich && (self.look.lamps() || moves && self.look.detail > 0) { Some(Noisy::new(size.0, size.1, VK_FORMAT_R16G16_SFLOAT, false, false)?) } else { None }, bounce: if rich { Some(Noisy::new(half.0, half.1, HALF, true, true)?) } else { None }, shaft: if rich && self.look.shafts { Some(Noisy::new(half.0, half.1, HALF, true, false)?) } else { None }, lens: if lens { full(HALF)? } else { small(HALF)? }, still: if soft { [full(HALF)?, full(HALF)?] } else { [small(HALF)?, small(HALF)?] }, twin: if self.look.twice { Some(Twin { was: full(HALF)?, mid: full(HALF)?, out: full(RGBA8)?, half: small_(VK_FORMAT_R32_UINT)?, flow: if self.look.gen == 1 { let (a, b) = (w as u32, h as u32); let l = || Image::target(a.div_ceil(2), b.div_ceil(2), 7, VK_FORMAT_R16G16_SFLOAT); Some(Flow { luma: [l()?, l()?], ways: (0..7).rev().map(|i| Image::target((a >> 2 + i).max(1), (b >> 2 + i).max(1), 1, VK_FORMAT_R16G16_SFLOAT)).collect::<Result<_, _>>()? }) } else { None } }) } else { None }, scene: if rich { small(HALF)? } else { Image::target(1280, 704, 2, HALF)? } }); self.twin = false;
        self.regen = Default::default(); if rich && self.look.neural { match Regen::new(half.0, half.1) { Ok(r) => self.regen = Some(r).into(), Err(e) => crate::log!("the neural denoiser: {e}") } }
        let full = (w as u32, h as u32); self.larger = Default::default(); if self.look.edges == 3 { match Upscale::new(size, full) { Ok(r) => self.larger = Some(r).into(), Err(e) => crate::log!("FSR 4: {e}; TAA instead") } }
        self.middle = Default::default(); if self.look.twice && self.look.gen == 3 { match fsr::Between::new(size, full) { Ok(r) => self.middle = Some(r).into(), Err(e) => crate::log!("FSR frame generation: {e}; motion and depth instead") } } Ok(())
    }
    /// A jump to another place: nothing of the last picture is good for the next one
    pub fn cut(&mut self) { self.last = None; if let Some(c) = &mut self.clouds { c.cut(); } }
    /// A new scene: also the exposure starts from the beginning instead of getting used to the light
    pub fn anew(&mut self) { self.cut(); self.blink(); }
    /// Only the exposure
    pub fn blink(&mut self) { self.seen = None; }
    /// The parts of the last picture, for comparing with the game: name, format in Direct3D 9. depth: near / distance; light: before the picture effects
    pub fn pieces(&self) -> Vec<(&'static str, u32, &Image)> { let Some(t) = &self.t else { return vec![] }; vec![("frame", 32, &t.out), ("light", 113, &t.colour), ("depth", 114, &t.depth[self.now]), ("colour", 113, &t.parts[0]), ("baked", 32, &t.parts[2])] }
    pub fn rich(&self) -> bool { self.rich }
    /// Are rays used at all. The look of the original game takes only its sharp shadows from them
    pub fn rays(&self) -> bool { self.rays.is_some() }
    /// What DLSS 5 does, for the title of the window
    pub fn redrawn(&self) -> Option<String> { self.nr.as_ref().map(|n| n.text()) }
    /// Waits until DLSS 5 is ready. For pictures without the window
    pub fn settle(&mut self) { let size = (self.w as u32, self.h as u32); while let Some(n) = &mut self.nr { if n.ready(size) || !n.waits() { break; } std::thread::sleep(std::time::Duration::from_millis(20)); } }
    /// Fills in what is known about the camera. The rest of `f` belongs to the city and the car
    pub fn begin(&mut self, eye: V3, at: V3, fov: f64) -> Cam {
        self.now = 1 - self.now; self.jump = self.last.is_none(); let n = self.now; let Some(t) = &self.t else { panic!("resize first") }; let (w, h) = (self.size.0 as f64, self.size.1 as f64); let c = camera(eye, at, fov, w / h, NEAR); let frame = self.f.frame.wrapping_add(1);
        let i = frame % 32 + 1; let jitter = if self.look.edges >= 2 { [((halton(i, 2) - 0.5) * 2. / w) as f32, ((halton(i, 3) - 0.5) * 2. / h) as f32] } else if self.rich { [0.; 2] } else { [1. / w as f32, -1. / h as f32] }; // the original look: half a pixel to the right and down, as Direct3D 9 draws
        let new = Last { vp: f16(&c.vp), eye: f3(eye), rays: [f3(c.rx), f3(c.ry), f3(c.rz)], jitter }; let old = self.last.unwrap_or(new); let of = |i: &Image| i.tex; let normal = [&t.parts[1], &t.normal2]; let ids = [&t.parts[4], &t.id2];
        self.f = Frame { vp: new.vp, old: old.vp, eye_old: old.eye, rx: new.rays[0], ry: new.rays[1], rz: new.rays[2], near: NEAR as f32, time: self.wind.unwrap_or_else(|| self.begun.elapsed().as_secs_f32()), frame, eye: f3(eye), right: f3(c.right), up: f3(c.up), size: [w as f32, h as f32], full: [self.w as f32, self.h as f32], jitter, jitter_old: old.jitter, sun_size: 0.006, relief: (self.rich && self.look.relief) as u32 as f32, bias: self.look.scale.log2() as f32 - if self.rich && self.look.edges >= 2 { 0.5 } else { 0. },
            albedo: of(&t.parts[0]), normal: normal[n].tex, baked: of(&t.parts[2]), motion: of(&t.parts[3]), id: of(ids[n]), id_old: of(ids[1 - n]), depth: t.depth[n].tex, colour: t.colour.tex, noise: self.noise.tex, blue: self.blue.tex, rx_old: old.rays[0], ry_old: old.rays[1], rz_old: old.rays[2], depth_old: t.depth[1 - n].tex, normal_old: normal[1 - n].tex,
            shadow: t.shade.as_ref().map_or(0, |s| s.work[0].tex), bounce: t.bounce.as_ref().map_or(0, |s| s.work[0].tex), shaft: t.shaft.as_ref().map_or(0, |s| s.work[0].tex), lit: t.lamp.as_ref().map_or(!0, |s| s.work[0].tex), detail: self.look.detail as u32, mode: if self.rich { self.look.mode() } else { Style { rich: false, ..self.look }.mode() }, set: [[0.8, 1.08, 0.2, 0.], [0., 0.8, 0., 0.], [0.9, 0.5, 0., 0.], [0., 0., 0., self.show]], air: self.moods[self.look.mood].0, scene: if self.rich || self.last.is_none() { !0 } else { t.scene.tex }, panes: self.spots[0].tex, stains: self.spots[1].tex, reach: 74. + self.shades[field(eye)], sun_dir: f3(if self.rich { self.hours[self.look.hour].0.dir } else { norm([0.25, 0.76, -0.6]) }), ..Frame::default() };
        // the modern look: sun and sky of the hour (sky.rs). A mood of the game changes them as much as it differs from the clear day
        if self.rich {
            if let Some(x) = self.sun { if self.sunned.as_ref().is_none_or(|s| s.0 != x) { let (a, lamps) = sky::Air::between(x, &self.hours[sky::NIGHT].0); match hour_picture(&a) { Ok(t) => self.sunned = Some((x, a, t, lamps as f32)), Err(e) => crate::log!("{e}") } } } else { self.sunned = None; }
            let own = &self.hours[self.look.hour]; let (h, t, night) = self.sunned.as_ref().map_or((&own.0, &own.1, (self.look.hour == sky::NIGHT) as u8 as f32), |s| (&s.1, &s.2, s.3)); self.f.sun_dir = f3(h.dir); let clear = self.moods[clear_day()].0; let a = &mut self.f.air; let part = |x: [f32; 3], y: [f32; 3]| [0, 1, 2].map(|i| x[i] / y[i].max(1e-4)); let by = |x: V3, k: [f32; 3]| [0, 1, 2].map(|i| x[i] as f32 * k[i]);
            let (sun, all) = (part(a.sun, clear.sun), part(a.around, clear.around)); let grey = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; let mist = part(a.haze, clear.haze); let mist = mist.map(|x| (x / grey(mist).max(1e-4)).clamp(0.5, 2.));
            a.sun = by(h.sun, sun); a.around = by(h.around, all).map(|x| x * 0.8); a.half = a.around.map(|x| x * 0.25); (a.spec, a.car_spec) = (a.sun.map(|x| x * 0.25), a.sun.map(|x| x * 0.8));
            a.haze_most = ((a.haze_most * a.haze_near) / (clear.haze_most * clear.haze_near).max(1e-6)).clamp(0.4, 8.); a.haze = mist; a.sky_to = all; (a.clear, a.sky_turn) = (t.tex, -(h.dir[0].atan2(h.dir[2]) / std::f64::consts::TAU) as f32);
            if night > 0. { self.f.night = night; let k = 1. + 0.7 * night; a.around = a.around.map(|x| x * k); a.half = a.half.map(|x| x * k); } /* a city never gets black: its own light comes back from the air */
            self.steady = None; if self.look.grey() { // clouds from one end to the other: hardly any sun, grey light from everywhere, thick air
                let all = 0.30 * grey(a.sun) * (h.dir[1] as f32 + 0.25) + 0.45 * grey(a.around); let by_night = grey(a.around) * if self.look.storm { 1.5 } else if self.look.snow { 2.1 } else { 1.9 }; let by_day = all * if self.look.storm { 0.50 } else if self.look.snow { 1. } else { 0.85 }; let all = by_day + (by_night - by_day) * night; /* at night low clouds give back the light of the city */ a.sun = a.sun.map(|x| x * 0.035); a.around = [all * 0.96, all, all * 1.05]; a.half = a.around.map(|x| x * 0.35); (a.spec, a.car_spec) = (a.sun, a.sun); a.haze = [0.95, 1., 1.06]; a.haze_most = (a.haze_most * if self.look.snow { 4.2 } else { 2.6 }).min(9.); self.f.set[2][0] = 1.7; self.f.set[2][1] = 0.; self.f.set[0][2] = 0.;
                self.steady = Some((a.sun, a.around, self.f.sun_dir)); if let Some((dir, k)) = self.storm.now(self.look.storm, self.f.time as f64) { self.f.flash = [dir[0] as f32, dir[1] as f32, dir[2] as f32, k as f32]; self.f.car_at[3] = self.storm.seed as f32; let a = &mut self.f.air; let c = [0.72, 0.82, 1.].map(|x| x * k as f32); a.sun = [0, 1, 2].map(|i| a.sun[i] + c[i] * 2.2); a.around = [0, 1, 2].map(|i| a.around[i] + c[i] * 0.30); (a.spec, a.car_spec) = (a.sun, a.sun); self.f.sun_dir = f3(dir); }
            }
        } else { self.older(); } if !self.look.frame { self.f.air.border[0] = 0.; }
        if self.part != Part::All { let a = &mut self.f.air; (a.sun, a.spec, a.car_spec) = ([0.; 3], [0.; 3], [0.; 3]); if self.part == Part::Even { (a.around, a.half, a.haze_most) = ([1.; 3], [0.; 3], 0.); } }
        if let Some(c) = &mut self.clouds { c.begin(&mut self.f, eye, self.look.mood * 32 + self.look.hour + self.look.rain as usize * 8 + self.look.storm as usize * 16 + self.look.snow as usize * 24 + self.sun.map_or(0, |x| 1000 + (x * 40.).round() as usize * 1000)); } self.world = None; c
    }
    /// Night, rain and snow for the two older looks, made the way a game of 2011 would have made them: other numbers for the same light, sky and haze.
    /// The light baked into the city stays; the sun in it becomes the moon, or almost nothing under clouds
    fn older(&mut self) {
        let look = self.look; let a = &mut self.f.air; let grey = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; let by = |x: [f32; 3], k: [f32; 3]| [0, 1, 2].map(|i| x[i] * k[i]);
        if look.grey() {
            let all = (grey(a.around) * if look.snow { 1.15 } else { 1.25 } + grey(a.sun) * if look.snow { 0.16 } else { 0.10 }) * if look.storm { 0.64 } else { 1. }; a.around = [all * 0.99, all, all * 1.02]; a.half = a.around.map(|x| x * 0.30); let s = if look.snow { 0.10 } else { 0.07 }; a.sun = [grey(a.sun) * s; 3]; (a.spec, a.car_spec) = (a.spec.map(|x| x * 0.12), a.car_spec.map(|x| x * 0.12));
            let c = if look.snow { all * 0.92 } else { all * 0.62 }; a.haze = [c * 0.98, c, c * 1.03]; a.haze_near *= if look.snow { 3.4 } else if look.storm { 3. } else { 2.2 }; a.haze_most = a.haze_most.max(if look.snow { 0.95 } else if look.storm { 0.90 } else { 0.85 }); a.sky_to = a.haze; a.sky_mix = 0.93; a.sky_up = 1.; a.sky_grey = 0.5;
        }
        if look.night() {
            self.f.night = 1.; let closed = look.grey(); let k = if look.storm { [0.430, 0.425, 0.450] } else if look.rain { [0.300, 0.290, 0.300] } else if closed { [0.210, 0.205, 0.215] } else { [0.230, 0.255, 0.335] }; a.around = by(a.around, k); a.half = by(a.half, k); let m = if closed { [0.02; 3] } else { [0.045, 0.058, 0.088] }; a.sun = by(a.sun, m); (a.spec, a.car_spec) = (by(a.spec, m), by(a.car_spec, m));
            a.haze = if look.snow { [0.175, 0.165, 0.165] } else if closed { [0.118, 0.110, 0.114] } else { [0.036, 0.043, 0.066] }; if closed { a.sky_to = a.haze; a.sky_mix = 0.97; } else { (a.sky_to, a.sky_mix, a.sky_up, a.sky_grey) = ([0.30, 0.42, 0.85], 0.45, a.sky_up * 0.026, 0.); } a.pane *= 0.06; a.boost *= 1.5;
        }
        // a lightning as games drew it then: for a moment the sky and everything under it get light, without shadows
        if let Some((dir, k)) = self.storm.now(look.storm, self.f.time as f64) { self.f.flash = [dir[0] as f32, dir[1] as f32, dir[2] as f32, k as f32]; self.f.car_at[3] = self.storm.seed as f32; let a = &mut self.f.air; let add = |x: [f32; 3], much: f32| [0, 1, 2].map(|i| x[i] + [0.80, 0.90, 1.][i] * k as f32 * much); a.around = add(a.around, 0.46); a.half = add(a.half, 0.14); a.haze = add(a.haze, 0.44); a.sky_to = add(a.sky_to, 0.60); }
    }
    /// Everything the rays can hit in this frame
    pub fn world(&mut self, all: &[Stand]) -> Result<(), String> { let a = Accel::world(all)?; self.f.world = a.at; self.world = Some(a); gpu().wait(); gpu().mark("list for rays"); Ok(()) }
    /// The frame's numbers, for the shaders
    pub fn send(&self) -> u64 { gpu().put(bytes(&[self.f])).2 }
    /// The next piece of the clouds, before everything else
    /// They are drawn over many frames, so all pieces must get the same light: not that of a lightning, which would leave bright squares in the sky
    pub fn clouds(&mut self, _f: u64) { let Some(c) = &mut self.clouds else { return }; let mut q = self.f; if let Some((sun, around, dir)) = self.steady { (q.air.sun, q.air.around, q.sun_dir, q.flash) = (sun, around, dir, [0.; 4]); } c.draw(gpu().put(bytes(&[q])).2); }
    /// Everything solid
    pub fn solid(&self, draw: impl FnOnce()) { let Some(t) = &self.t else { return }; let c: Vec<_> = t.parts.iter().enumerate().map(|(i, p)| (if i == 1 && self.now == 1 { &t.normal2 } else if i == 4 && self.now == 1 { &t.id2 } else { p }, true)).collect(); gpu().pass(&c, Some((&t.depth[self.now], true)), draw); gpu().mark("shapes"); }
    pub fn light(&self, f: u64) {
        let Some(t) = &self.t else { return }; let g = gpu(); let (w, h) = self.size; let ray = |to: &Image| Ray { f, to: to.store[0] };
        let (Some(r), Some(s), Some(b), true) = (&self.rays, &t.shade, &t.bounce, self.rich) else { g.run(self.rays.as_ref().map_or(&self.light, |r| &r.near), &ray(&t.colour), w, h); g.mark("light"); return };
        let (n, o) = (self.now, 1 - self.now); let start = self.last.is_none();
        let calm = |p: &[Pipe; 2], x: &Noisy, rounds: i32, most: f32| {
            let (w, h) = (x.raw.w, x.raw.h); let base = Calm { f, src: x.raw.tex, to: x.work[rounds as usize & 1].store[0], past: x.past[o].tex, keep: x.past[n].store[0], was: x.sums.as_ref().map_or(!0, |s| s[o].tex), sums: x.sums.as_ref().map_or(!0, |s| s[n].store[0]), step: 1, most: if start { 1. } else { most } }; g.run(&p[0], &base, w, h);
            for i in 0..rounds { let from = (rounds - i) as usize & 1; g.run(&p[1], &Calm { src: x.work[from].tex, to: x.work[1 - from].store[0], past: x.past[n].tex, keep: if i == 0 && x.sums.is_some() { x.past[n].store[0] } else { !0 }, step: 1 << i, ..base }, w, h); }
        };
        g.run(&r.shade, &ray(&s.raw), w, h); g.mark("shadow rays"); if self.truth { calm(&r.shade_calm, s, 0, 1e6); } else { calm(&r.shade_calm, s, 3, if self.f.flash[3] > 0. { 2. } else { 12. }); } g.mark("shadow smoothing"); if let Some(s) = &t.lamp { g.run(&r.lamp, &ray(&s.raw), w, h); g.mark("lamp rays"); calm(&r.lamp_calm, s, 3, 24.); g.mark("lamp smoothing"); }
        g.run(&r.bounce, &ray(&b.raw), b.raw.w, b.raw.h); g.mark("light rays"); if self.truth { calm(&r.bounce_calm, b, 0, 1e6); } else if !self.regen.borrow_mut().as_mut().is_some_and(|q| self.learned(f, q, b)) { calm(&r.bounce_calm, b, 4, 40.); } g.mark("light smoothing");
        if let Some(s) = &t.shaft { g.run(&r.shaft, &ray(&s.raw), s.raw.w, s.raw.h); calm(&r.shaft_calm, s, 2, 16.); g.mark("sun shafts"); }
        g.run(&r.light, &ray(&t.colour), w, h); g.mark("light and reflections");
    }
    /// The light from around through the neural network (regen.rs). False: it did not work
    fn learned(&self, f: u64, q: &mut Regen, b: &Noisy) -> bool {
        let g = gpu(); let o = |i: usize| q.side.own[i].store[0]; g.run(&self.feed, &[f as u32, (f >> 32) as u32, b.raw.tex, o(0), o(1), o(2), o(3), o(4)], b.raw.w, b.raw.h); let c = &self.f; let len = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let axes = [c.right, c.up, c.rz]; let mut view = [0.; 16]; view[15] = 1.; for (j, a) in axes.iter().enumerate() { for i in 0..3 { view[i * 4 + j] = a[i]; } view[12 + j] = -(0..3).map(|i| a[i] * c.eye[i]).sum::<f32>(); }
        let (n, far) = (c.near, 20000.); let mut projection = [0.; 16]; projection[0] = 1. / len(c.rx); projection[5] = 1. / len(c.ry); projection[10] = far / (far - n); projection[11] = 1.; projection[14] = -n * far / (far - n);
        let k = c.frame; let one = [(k & 1) as f32, ((k >> 1 ^ k) & 1) as f32]; let jitter = [0.25 - one[0] * 0.5 + c.jitter[0] * c.size[0] * 0.25, 0.25 - one[1] * 0.5 - c.jitter[1] * c.size[1] * 0.25]; // each frame another one of 2x2 pixels stands for all four: to the network that is a camera moved a little
        q.go(&Eye { view, projection, jitter, moved: [0, 1, 2].map(|i| c.eye_old[i] - c.eye[i]), frame: k, fresh: self.last.is_none() }, &b.work[0])
    }
    /// The camera as FSR wants it
    fn camera(&self, fresh: bool) -> fsr::Eye { let c = &self.f; let len = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); let far = len(c.rz); fsr::Eye { jitter: [c.jitter[0] * c.size[0] / 2., -c.jitter[1] * c.size[1] / 2.], near: c.near, angle: 2. * (len(c.ry) / far).atan(), ms: self.ms, fresh, at: c.eye, up: c.up, right: c.right, ahead: c.rz.map(|x| x / far) } }
    /// FSR 4: smooth edges and the full size. False: it did not work
    fn larger(&self, f: u64, t: &Targets) -> bool {
        let mut l = self.larger.borrow_mut(); let Some(q) = l.as_mut() else { return false }; let o = |i: usize| q.side.own[i].store[0]; gpu().run(&self.given, &[f as u32, (f >> 32) as u32, t.colour.tex, o(0), o(1), o(2)], self.size.0, self.size.1); q.go(&self.camera(self.last.is_none()), &t.still[self.now])
    }
    /// The picture in the middle by the method that is set, from the finished one and the last one
    fn middle(&self, f: u64, now: &Image, w: &Twin) {
        let g = gpu(); let good = self.twin; #[repr(C)] #[derive(Clone, Copy)] struct Way { now: u32, was: u32, to: u32, from: u32, level: f32, first: f32 }
        if let Some(q) = self.middle.borrow_mut().as_mut() { // always, because it remembers the last picture itself
            let o = |i: usize| q.side.own[i].store[0]; g.run(&self.tone[0], &[now.tex, o(0), self.mean.tex], w.mid.w, w.mid.h); g.run(&self.given, &[f as u32, (f >> 32) as u32, 0, 0, o(1), o(2)], self.size.0, self.size.1);
            if q.go(&self.camera(!good)) { g.run(&self.tone[1], &[q.side.own[3].tex, w.mid.store[0], self.mean.tex], w.mid.w, w.mid.h); return; }
        }
        if !good { return; } let way = |now: &Image, was: &Image, to: &Image, from: u32| Way { now: now.tex, was: was.tex, to: to.store[0], from, level: 0., first: 0. };
        if self.look.gen == 0 { g.run(&self.flow[3], &way(now, &w.was, &w.mid, 0), w.mid.w, w.mid.h); return; }
        if let Some(o) = &w.flow {
            for (from, to) in [(now, &o.luma[0]), (&w.was, &o.luma[1])] { g.run(&self.flow[0], &way(from, from, to, 0), to.w, to.h); to.shrink(); } let mut from = 0;
            for (i, to) in o.ways.iter().enumerate() { g.run(&self.flow[1], &Way { level: (o.ways.len() - 1 - i) as f32, first: (i == 0) as u32 as f32, ..way(&o.luma[0], &o.luma[1], to, from) }, to.w, to.h); from = to.tex; }
            g.run(&self.flow[2], &way(now, &w.was, &w.mid, from), w.mid.w, w.mid.h); return;
        }
        #[repr(C)] #[derive(Clone, Copy)] struct Between { f: u64, now: u32, was: u32, to: u32, half: u32 } #[repr(C)] #[derive(Clone, Copy)] struct Scatter { f: u64, to: u32, pad: u32 }
        for p in &self.scatter { g.run(p, &Scatter { f, to: w.half.store[0], pad: 0 }, w.half.w, w.half.h); } g.run(&self.between, &Between { f, now: now.tex, was: w.was.tex, to: w.mid.store[0], half: w.half.tex }, w.mid.w, w.mid.h);
    }
    /// Everything that can be seen through
    pub fn over(&self, draw: impl FnOnce()) { let Some(t) = &self.t else { return }; gpu().pass(&[(&t.colour, false)], Some((&t.depth[self.now], false)), draw); gpu().mark("glass and smoke"); }
    /// Makes one smooth picture of the last frames and remembers the camera
    pub fn still(&mut self, f: u64) {
        let Some(t) = &self.t else { return }; let (n, o) = (self.now, 1 - self.now); if !self.rich { gpu().wait(); t.colour.copy(&t.scene); t.scene.shrink(); gpu().mark("picture for the paint"); } if self.look.edges >= 2 { if !self.larger(f, t) { gpu().run(&self.still, &Still { f, src: t.colour.tex, past: t.still[o].tex, to: t.still[n].store[0], fresh: if self.last.is_none() { 1. } else { 0.08 } }, self.w as u32, self.h as u32); } gpu().mark("smooth edges"); }
        let q = &self.f; self.last = Some(Last { vp: q.vp, eye: q.eye, rays: [q.rx, q.ry, q.rz], jitter: q.jitter });
    }
    /// The game's tone curve. dt: since the last picture, focus: distance of what should be sharp, effects: also the exposure and glow, and the colour table, film grain and dark frame if the style has them. shift: where the grain starts
    pub fn present(&mut self, f: u64, effects: bool, shift: [f64; 2], dt: f64, focus: f64) {
        let Some(t) = &self.t else { return }; if dt > 0. { self.ms = (dt * 1e3).clamp(1., 100.) as f32; } let mut done = if self.look.edges >= 2 { &t.still[self.now] } else { &t.colour }; let g = gpu();
        let mut nr = self.nr.take(); if let Some(n) = &mut nr { if n.ready((self.w as u32, self.h as u32)) { if let Some(i) = n.go(f, &self.send, &self.tone, self.mean.tex, done, self.jump, POWERS[self.look.power]) { done = i; } g.mark("dlss5"); } } g.second();
        if t.lens.w > 8 { #[repr(C)] #[derive(Clone, Copy)] struct Lens { f: u64, src: u32, to: u32, open: f32, focus: f32 } let open = if self.steps && self.look.blur && dt > 0. { 0.5 } else if self.look.blur && dt > 0. { (0.4 / 60. / dt).min(4.) as f32 } else { 0. }; g.run(&self.lens, &Lens { f, src: done.tex, to: t.lens.store[0], open, focus: focus as f32 }, t.lens.w, t.lens.h); done = &t.lens; g.mark("lens"); }
        let post = |i: usize, from: &Image, to: &Image, p: Post| g.run(&self.post[i], &Post { src: from.tex, to: to.store[0], mean: self.mean.tex, size: [to.w as f32, to.h as f32], ..p }, to.w, to.h); let none = Post { f, ..Post::default() };
        if effects {
            let frames = self.seen.map_or(1e3, |t| if self.steps { 1. } else { t.elapsed().as_secs_f64() * 60. }); self.seen = Some(Instant::now()); // the game's rate is per frame; taken as 60 a second
            post(0, done, &self.logs, none); self.logs.shrink(); post(1, &self.logs, &self.mean, Post { k: (1. - (1. - ADAPT_RATE).powf(frames)) as f32, ..none });
            if self.rich { post(2, done, &self.glow[0][0], Post { film: self.look.film as u32, ..none });
            let blur = |from: usize, to: usize, tap| { let [a, b] = &self.glow[to]; post(3, &self.glow[from][0], b, Post { dir: [1. / b.w as f32, 0.], tap, ..none }); post(3, b, a, Post { dir: [0., 1. / a.h as f32], tap, ..none }); };
            for i in 1..4 { blur(i - 1, i, taps(2.)); } for i in (0..3).rev() { blur(i + 1, i, taps(3.)); }
            } else {
                let b = &self.bloom; post(5, done, &b[0][0], none); let row = |from: &Image, to: &Image, across: bool| post(6, from, to, Post { dir: if across { [1. / from.w as f32, 0.] } else { [0., 1. / from.h as f32] }, ..none });
                for i in 0..4 { row(&b[i][0], &b[i][1], false); if i < 3 { row(&b[i][1], &b[i + 1][0], true); } } post(7, &b[3][1], &b[0][0], Post { film: b[2][1].tex, glow: b[1][1].tex, k: b[3][0].tex as f32, grain: b[2][0].tex as f32, full: b[1][0].tex, ..none });
            }
        }
        let last = Post { glow: if self.rich { self.glow[0][0].tex } else { self.bloom[0][0].tex }, film: if !effects { 0 } else if self.look.film < 2 { 1 } else if self.look.film == 3 && !self.rich { 2 } else { self.look.film as u32 }, full: effects as u32, grain: if self.look.film == 1 { 0.1 } else { 1. }, shift: shift.map(|x| x as f32), ..none }; post(4, done, &t.out, last); g.mark("picture effects"); self.twin = t.twin.is_some() && !self.jump;
        if let Some(w) = &t.twin {
            self.middle(f, done, w); if self.twin { let mut half = self.f; for (a, b) in half.vp.iter_mut().zip(half.old) { *a = (*a + b) / 2.; } post(4, &w.mid, &w.out, Post { f: g.put(bytes(&[half])).2, shift: shift.map(|x| (x + 0.5).fract() as f32), ..last }); }
            done.copy(&w.was); g.mark("frame between");
        }
        self.nr = nr;
    }
    /// Something on the finished picture before the instruments
    pub fn front(&self, draw: impl Fn()) { for i in [Some(self.out()), self.between()].into_iter().flatten() { gpu().pass(&[(i, false)], None, &draw); } gpu().mark("rain"); }
    /// On top of the finished picture
    pub fn flat(&self, draw: impl Fn()) { for i in [Some(self.out()), self.between()].into_iter().flatten() { gpu().pass(&[(i, false)], None, &draw); } gpu().mark("instruments"); }
    pub fn out(&self) -> &Image { &self.t.as_ref().expect("resize first").out }
    /// The generated picture that belongs before this one
    pub fn between(&self) -> Option<&Image> { self.t.as_ref()?.twin.as_ref().filter(|_| self.twin).map(|w| &w.out) }
    pub fn picture(&self, between: bool) -> Result<png::Image, String> { let i = if between { self.between().ok_or("there is no generated picture")? } else { self.out() }; Ok(png::Image { w: i.w as usize, h: i.h as usize, px: { let mut px = i.read()?; for p in px.chunks_exact_mut(4) { p[3] = 255; } px } }) }
}
#[cfg(test)] mod tests {
    use super::*;
    /// Rain, storm and snow are never on together, from the menu, from a file and with K; the strength of DLSS 5 comes back from a file
    #[test] fn weather_and_power() {
        let at = |n: &str| SWITCHES.iter().position(|s| s.0 == n).unwrap(); let mut s = Style::new(); s.flip(at("rain")); assert!(s.rain && !s.storm); s.flip(at("storm")); assert!(s.storm && !s.rain); s.flip(at("rain")); assert!(s.rain && !s.storm); s.flip(at("rain")); assert!(!s.rain && !s.storm); s.flip(at("snow")); assert!(s.snow); s.flip(at("storm")); assert!(s.storm && !s.snow); s.flip(at("snow")); assert!(s.snow && !s.wet());
        for t in ["rain=1 storm=1", "storm=1 rain=1"] { let mut s = Style::new(); s.read(t); assert!(s.storm && !s.rain, "{t}"); } let mut seen = vec![]; for _ in 0..8 { s = s.weather(); assert!(s.rain as u32 + s.storm as u32 + s.snow as u32 <= 1); seen.push(s.sort()); } assert_eq!(seen[..4], [0, 1, 2, 3]); let mut o = Style::original(); let mut seen = vec![]; for _ in 0..4 { o = o.weather(); seen.push(o.sort()); } assert_eq!(seen, [1, 2, 3, 0]); o.read("storm=1"); assert!(o.storm && !o.rain);
        for i in 0..POWERS.len() { let mut a = Style::new(); a.power = i; a.detail = i % 4; let mut b = Style::new(); b.read(&a.text()); assert!(a == b); }
    }
    /// Every level of every style is recognised and comes back from a file, and an old file with Console inside Original is understood
    #[test] fn styles_and_quality() {
        for l in LOOKS { for q in 0..QUALITY.len() { let s = l.2().with_quality(q); assert_eq!(s.quality(), Some(q), "{} {q}", l.0); let mut r = l.2(); r.read(&s.text()); assert!(r == s); r.read(&format!("look={} quality={}", l.0, QUALITY[q].to_lowercase())); assert!(r == s); } }
        assert_eq!((Style::new().quality(), Style::original().quality(), Style::console().quality()), (Some(4), Some(3), Some(3))); let mut a = Looks::new(); a.now = 1; a.all[0].blur = true; let mut b = Looks::new(); b.read(&a.text()); assert!(a == b);
        let mut old = Looks::new(); old.read("look=original\n[original]\nfilm=0\nframe=1\nedges=0\n[modern2]\nhour=night"); assert_eq!((old.now, old.all[0].film, old.all[1].film, old.all[1].edges), (1, 2, 0, 0)); assert_eq!(old.all[2].hour, sky::NIGHT);
    }
}
