//! The game's HUD. From the former web version. Digits, lettering (Agency FB), make and model plates and the player's arrow come from the game files (media.rs).
//! Places, sizes and colours are measured on screenshots of the game at 1280x720 and scaled to the window.
//! The streets on the minimap are the game's own model of them (map.rs, streets), the garages come from its scripts. North is -z.
//! The yellow bar is the state of the car, the grey one the boost.
//! The speed, the state of the car and the boost are the game's own scenes (scenes.rs) with the game's movement; what is painted here for them is only for a game without that file.
//! What does not move is painted once into textures; the map itself is drawn by a shader (sprite.frag).
use crate::{canvas::*, scenes::{self, atlas::{self, Atlas}, Stage}, progress::{self, Prize, Progress}, gpu::*, math::*, media::{Font, Kind, Media}, pack::Res, spv, system};
use std::f64::consts::{PI, TAU};
pub mod gates;

mod hotspot;
pub use hotspot::{ActivityMarkers, Walls};
mod activity;
mod garage;
pub mod dare;
pub mod preview;
const Y: f64 = 69.6; const R: f64 = 88.4; const TOP: f64 = 37.5; const ME: f64 = 107.; // on its own 270 wide canvas: centre and radius, flat top, height of the player's arrow

/// The streets of the large map are greyer than those of the small one: 171 of 255 in the running game
const ROAD: f32 = 0.67;
/// The alleys on it, before ROAD: measured in the running game
const ALLEY: [f32; 3] = [0.98, 0.58, 0.27];
/// How far the sign of a thing to do goes from its middle on a screen 1280 wide; near: 1 on the map from near by
fn badge(kind: Kind, near: f64) -> f64 { match kind { Kind::Challenge => 12.4 + 6. * near, Kind::Activity => 10.2 + 5. * near, Kind::Dare => 5. + 2.5 * near } }
/// A texture and its place on the screen in pixels
struct Sprite { tex: Image, x: f64, y: f64, w: f64, h: f64 }
impl Sprite { fn new(c: &Canvas, x: f64, y: f64) -> Res<Sprite> { Ok(Sprite { tex: upload(c.w, c.h, &c.bytes())?, x, y, w: c.w as f64, h: c.h as f64 }) } }
fn upload(w: usize, h: usize, px: &[u8]) -> Res<Image> { Image::picture(w, h, px, RGBA8, false) }
/// The same as in sprite.vert
/// tint: the colour a white picture gets, all 0: the picture as it is
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Push { pub tex: u32, pub k: f32, pub screen: [f32; 2], pub at: [f32; 2], pub turn: [f32; 4], pub part: [f32; 4], pub place: [f32; 2], pub front: [f32; 2], pub zoom: f32, pub wide: u32, pub tint: [f32; 4] }
/// The same as in sprite.vert, VEIL
#[repr(C)] #[derive(Clone, Copy)] struct Waves { from: u64, screen: [f32; 2], at: [f32; 2], r: f32, clear: f32, time: f32, near: f32, tex: [u32; 4], depth: u32, rest: u32 }
pub fn put(p: &Push) { gpu().push(p); gpu().draw(4, 1); }
/// Draws pictures onto a finished picture, one at a time
pub fn flat() -> Res<Pipe> { gpu().graphics(&Look { vs: spv!("sprite.vert"), fs: spv!("sprite.frag"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, strip: true, ..Look::default() }) }
/// The same picture with its colours multiplied by how much of it is there
pub fn premultiplied(px: &[u8]) -> Vec<u8> { let mut px = px.to_vec(); for p in px.chunks_exact_mut(4) { for k in 0..3 { p[k] = (p[k] as u32 * p[3] as u32 / 255) as u8; } } px }
fn f<const N: usize>(v: [f64; N]) -> [f32; N] { v.map(|x| x as f32) }

struct Ready { size: (i32, i32), car: u32, mph: bool, panel: Sprite, digits: Vec<Sprite>, /* gears by hand, not in the game: R, N, 1 and so on */ gears: Vec<Sprite>, /* full bars of the boost and of the car's state, drawn over the empty ones on the panel as far as they go */ bars: [Sprite; 2], key: Sprite, /* on the map: a patrol car, a car of the chase and the red around it */ dots: [Sprite; 3], /* the middle of the picture in Shift: the ring, nothing to take */ aims: [Sprite; 2], /* the bar while it burns, and its spark */ hot: Sprite, spark: Sprite, drop: Sprite, north: Sprite, /* indicators, left and right: not in the game */ turns: [Sprite; 2] }
/// A sign in the city: its middle in parts of the screen, its radius in parts of the height, how clear it is, how far away (what is nearer covers it; 0: nothing does)
pub struct Sign { pub at: [f64; 2], pub r: f64, pub a: f64, pub deep: f64, /* one of media::ON_MAP */ pub event: Option<usize> }
/// The map: a disc cut off flat at the top. In units of the 1280x720 screen: its middle across, middle and radius of the disc, the flat top, the player's arrow; how high its camera stands above the player in metres, sine of how far that leans forward, how strongly it narrows (units); size of the signs.
/// Unfolded it is the same dial, only larger. Everything is the game's: places and sizes from the scene expand_map (GUI_SinglePlayer, 15 frames), the camera as measured in the running game while it unfolds (0x75AB20 moves it along with the size of the picture)
#[derive(Clone, Copy)] struct Dial { x: f64, /* middle of the picture: the arrow stands there on the small map, and north is counted from there */ mid: f64, y: f64, r: f64, top: f64, me: f64, up: f64, lean: f64, focus: f64, signs: f64 }
/// Half the width of the small map's picture; the camera sees 110 degrees across it, and 73 from the first moment on when it unfolds, until it is let go
const CARD: &str = "zap_stats_panel_enter"; /* two rings run together on the button of HINT: iFocus_Refreshed = 2 in the game's page */ const SHINE: &str = "focus_refreshed"; const HINT: [&str; 2] = ["focus_highlight_entrance", "focus_expand"]; /* the panel of a token, its bar, how far the bar is */ const PRIZE: [&str; 3] = ["unlocks", "unlocks_bar", "unlocks_bar_animation"]; /* half of the sign of a token on the small map: 15 m of its camera (targetstyles.lua) */ const TOKEN: f64 = 4.05; const HALF_WIDE: f64 = 135.; const RAD: f64 = PI / 180.;
impl Dial {
    fn new(t: f64, opens: bool, wide: f64, times: f64) -> Dial {
        let (big, rim, mid) = (mix(1., 2.1225, t), mix(1., 2.13, t), mix(97., 169., t)); let lean = (8.183 * RAD * t).sin(); let focus = HALF_WIDE * big / ((if opens { 73. } else { 110. }) * RAD / 2.).tan();
        Dial { x: wide / 2., mid: mix(ME, 191., t), y: mid - (97. - Y) * rim, r: R * rim, top: mid - (97. - TOP) * rim, me: mix(ME, 191., t) + focus * lean / (1. - lean * lean).sqrt(), up: mix(350. * times, 1700., t), lean, focus, signs: mix(1., 0.73, t) }
    }
    /// Its rectangle on the screen with the rim
    fn frame(&self) -> [f64; 4] { let m = 0.034 * self.r + 1.; let y = (self.top - m - 1.).floor(); [self.x - self.r - m, y, 2. * (self.r + m), self.y + self.r + m - y] }
    /// Where a place lands, from the player's arrow, y down; the place is counted from the player. The same as in street.vert
    fn spot(&self, look: [f64; 2], [x, y, z]: V3) -> [f64; 2] { let s = self.lean; let c = (1. - s * s).sqrt(); let h = self.up; let (ahead, side, low) = ((x * look[0] + z * look[1]) / h, (-x * look[1] + z * look[0]) / h, 1. - y / h); let w = (c * low + ahead * s).max(0.05); [self.focus * side / w, -self.focus * ((ahead * c - s * low) / w + s / c)] }
    /// On the screen, and does it lie on the dial; outside (or always) it is moved to the rim
    fn held(&self, [mut a, mut b]: [f64; 2], always: bool) -> ([f64; 2], bool) {
        let c = self.me - self.y; let q = a * a + b * b; let t = (-b * c + (b * b * c * c - q * (c * c - self.r * self.r)).max(0.).sqrt()) / q; let up = if b < 0. { (self.top - self.me) / b } else { 1e9 }; let end = t.min(up);
        if end < 1. || always { a *= end; b *= end; } ([self.x + a, self.me + b], end >= 1.)
    }
    /// Where a sign is drawn; one that does not wait on the rim is only there while its place lies on the dial
    fn sign(&self, q: [f64; 2], rim: bool) -> Option<[f64; 2]> { let (at, inside) = self.held(q, false); (inside || rim).then_some(at) }
    /// How far a place on the screen is from the rim
    fn room(&self, [x, y]: [f64; 2]) -> f64 { (self.r - (x - self.x).hypot(y - self.y)).min(y - self.top) }
}
/// The masks of the two small maps in the page of split screen (`ss_p1_minimap`, `ss_p2_minimap`): their middles across, how much larger than a single player's, and how much lower in units of that
const SPLIT: [f64; 4] = [366.5, 915., 1.04, 26.];
/// How clear the white of the speedometer is, measured on two pictures of the game, over a bright and a dark street; and of its unlit segments
const LIT: f32 = 0.48; const UNLIT: f32 = 0.09;
/// A sign of a mission on the map: its picture, where, half its size in metres of the small map, its colour
pub struct Mark { pub tex: u32, pub at: V3, pub r: f64, pub colour: [f64; 4], /* farther away it waits on the rim; the scripts call it `constrain` */ pub rim: bool, /* it points there, as the car does */ pub front: Option<V3> }
pub struct Hud { display_scale: Option<f64>, /* in split screen: what one unit of this page is there, and where the middle of the small map lies, in pixels */ split: Option<(f64, f64)>, /* only the small map: no speed, damage, boost and HINT */ pub bare: bool, /* an event runs: no garages, tokens and other things to do on the maps, nobody can go there */ pub tied: bool, /* the part of the city that is open in a mission of the story, with its picture */ lock: Option<(std::sync::Arc<crate::locks::Lock>, Image)>, markers: Option<hotspot::Markers>, /* signs of what can be done, media::ON_MAP */ badges: Vec<Image>, /* the map of the pause menu; torn: the game's files for it could not be read */ pub atlas: Option<Box<Atlas>>, torn: bool, /* which signs it shows, and Shift too: atlas::FILTERS */ pub filter: usize, /* is that map open; which way the keys pull it */ pub charted: bool, pub pan: [f64; 2], pub marks: Vec<Mark>, /* beyond the original: `Prize::clearer` */ pub clear: bool, /* HINT is to begin to shine */ shines: bool, /* the game's own instruments, what they show in this frame, whether they are on (boost; speed), the state of the car before, was it burning */ stage: Option<Stage>, /* the panel of a dare */ task: dare::Panel, /* the one before it, and is it alone on the screen */ card: (Option<(u32, preview::Pick)>, bool), /* the hint: how far it is unfolded, in frames of the game's scene; its title, its parts, how long it stays in all */ note: (f64, String, Vec<String>, f64), /* is the map's key the drawn TAB */ pub tab: bool, /* in Shift: the sign in the middle (0 none, 1 the ring, 2 nothing to take) and the model on the card */ zapped: (u8, Option<u32>), sheet_: scenes::Sheet, lit: [bool; 2], was: (f64, bool), /* police cars after the player; those that only drive about */ pub cops: Vec<V3>, pub patrols: Vec<V3>, /* the boost or the ram is on */ pub burning: bool, /* how far the map is unfolded, 0-1; is it held open */ pub open: f64, pub opens: bool, /* frames since the map appeared, up to 20 */ pub fresh: f64, chart: Pipe, streets: Option<Streets>, /* signs of a token: over the street, on the map */ token: [Image; 2], /* the layer before the first of them (map::Veil): its drawing, three pictures, its corners in parts of the sign's radius; seconds it has moved */ veil: Option<(Pipe, [Image; 3], Vec<[f32; 8]>)>, beat: f64, /* what the panel has to show next */ prize: Option<Prize>, plain: Pipe, arrows: Image, ready: Option<Ready>, pub mph: bool, pub wide: bool }

fn level(d: V3) -> [f64; 2] { let l = d[0].hypot(d[2]); if l > 0. { [d[0] / l, d[2] / l] } else { [0., 1.] } }
/// A letter as a shape, `px` high, its middle at x and the baseline at y
fn letters(font: &str, weight: i32, sign: &str, px: f64, x: f64, y: f64) -> Path {
    let (mut at, mut out) = (0., Path::default());
    for c in sign.chars() { let (l, step) = system::letter(font, weight, c); out.0.extend(Path(l).moved([px, 0., 0., px, at, 0.]).0); at += step * px; }
    out.moved([1., 0., 0., 1., x - at / 2., y])
}
/// A key of the keyboard, 33x33
fn key(d: &mut Canvas, x: f64, y: f64, sign: &str) {
    let grey = |a: &str, b: &str| Paint::down(y, y + 33., &[(0., hex(a)), (1., hex(b))]);
    for (o, r, p) in [(0., 5., Paint::Flat(hex("#7c7c7c"))), (1., 4., grey("#f2f2f2", "#8b8b8b")), (3.5, 3., grey("#d9d9d9", "#c6c6c6"))] { d.fill(&Path::round(x + o, y + o, 33. - 2. * o, 33. - 2. * o, r), &p); }
    let px = if sign.len() > 1 { 10.5 } else { 19. }; d.fill(&letters("Arial", 700, sign, px, x + 16.5, y + 17.5 + px * 0.31), &Paint::Flat(hex("#5d5d5d")));
}

impl Hud {
    /// Only for independent windows. Invalidate text even when the size in pixels did not change.
    pub fn unit_at(&self, w: i32, h: i32) -> f64 { self.k(w, h) }
    fn k(&self, w: i32, h: i32) -> f64 { self.split.map_or_else(|| unit(w, h, self.display_scale), |s| s.0) }
    /// The small map where the page of split screen has it. window: whole; from: where this half begins; None: a picture of its own
    pub fn halved(&mut self, half: Option<((i32, i32), i32, bool)>) {
        let split = half.map(|(window, from, second)| { let k = crate::splitui::Panels::unit(window); (k * SPLIT[2], (crate::splitui::Panels::start(window, from) + SPLIT[second as usize]) * k) });
        if self.split != split { self.ready = None; self.split = split; }
    }
    pub fn display(&mut self, scale: Option<f64>) {
        if self.display_scale != scale { self.ready = None; self.display_scale = scale; }
    }
    pub fn new(media: &Media) -> Res<Hud> {
        let a = &media.arrows;
        let [street, small] = &media.token; let sign = |e: &crate::map::Emblem| Image::picture(e.image.w, e.image.h, &premultiplied(&e.image.px), RGBA8, true); let chart = gpu().graphics(&Look { vs: spv!("sprite.vert"), fs: spv!("sprite.frag.chart"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, strip: true, ..Look::default() })?;
        let veil = match &street.veil { Some(v) => { let of = |i: &crate::png::Image| Image::picture(i.w, i.h, &i.px, RGBA8, true); let [a, b, c] = &v.pictures; let r = street.reach as f32; Some((gpu().graphics(&Look { vs: spv!("sprite.vert.veil"), fs: spv!("sprite.frag.veil"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, ..Look::default() })?, [of(a)?, of(b)?, of(c)?], v.corners.iter().map(|c| { let mut c = *c; c[0] /= r; c[1] /= r; c }).collect())) } None => None };
        Ok(Hud { display_scale: None, split: None, bare: false, tied: false, lock: None, markers: media.markers.as_ref().map(|m| hotspot::Markers::new(m, media.disc.as_ref())).transpose()?, badges: media.badges.iter().map(sign).collect::<Res<_>>()?, atlas: None, torn: false, filter: 0, charted: false, pan: [0.; 2], marks: vec![], veil, beat: 0., clear: false, shines: false, note: (0., String::new(), vec![], 0.), tab: true, stage: None, task: Default::default(), card: (None, false), zapped: (0, None), sheet_: Default::default(), lit: [false; 2], was: (1., false), cops: vec![], patrols: vec![], burning: false, open: 0., opens: false, fresh: 20., chart, streets: None, token: [sign(street)?, sign(small)?], prize: None, plain: flat()?, arrows: upload(a.w, a.h, &premultiplied(&a.px))?, ready: None, mph: false, wide: false })
    }
    /// The game's own instruments instead of ours. None: ours
    /// The language has changed: the game's texts anew, and what is drawn once
    pub fn speak(&mut self, all: &std::collections::HashMap<u32, String>) { self.atlas = None; if let Some(s) = &mut self.stage { s.speak(all); } self.ready = None; }
    pub fn play(&mut self, stage: Option<Stage>) { self.stage = stage; self.lit = [false; 2]; self.zapped = (0, None); self.ready = None; if let Some(s) = &mut self.stage { for n in 1..4 { s.hide(&format!("sp_resource_bar_move_{n}"), true); s.hide_all(&format!("sp_use_{n}_")); } s.hide("focus_button", true); /* the font has no keys of a keyboard: `keys` */ /* the bar of several players */ s.hide_all("resource_use_"); s.lay("SP_resource_bar_colour_4", [0.294531, 0.8905]); /* in the file almost two units lower than its frame: a light dot under the right end, which the game does not show; why not is unknown */ } }
    /// One frame of them, before drawing. on: the bar of the boost, the speed and the state of the car; much: both bars; whole: at the top of Shift the place the player looks at, how high the eye is and which way it looks; aimed: in Shift, are cars chosen at this height, and which model is meant
    pub fn live(&mut self, media: &Media, dt: f64, on: [bool; 2], whole: Option<(V3, f64, f64)>, aimed: Option<(bool, Option<u32>)>, (w, h): (i32, i32), car: u32, kmh: f64, much: [f64; 2], card: Option<&(String, String, f64)>) -> Res<()> {
        let k = self.k(w, h); let Some(s) = &mut self.stage else { return Ok(()) }; let first = self.lit == [false; 2]; let (right, down) = (w as f64 / k - 1280., h as f64 / k - 720.); let bars = much.map(|m| clamp(m, 0., 1.));
        const LEFT: [&str; 7] = ["sp_resourcebar_display_4", "sp_resourcebar_animation", "sp_resourcebar_use", "sp_resourcebar_use_repeat", "sp_resourcebar_use_flare", "sp_resourcebar_use_shake", "sp_resourcebar_use_end"]; const RIGHT: [&str; 5] = ["speedometer_show", "car_damage_display", "car_damage_bar", "car_damage_flash", "car_damage_shake"];
        if on[0] != self.lit[0] { if on[0] { s.play(LEFT[0]); } else { for n in LEFT { s.stop(n); } } }
        if on[0] {
            s.set(LEFT[1], bars[0] * 160.); let was = self.was.1 && self.lit[0]; if self.burning && !was { s.stop(LEFT[6]); s.play(LEFT[2]); s.repeat(LEFT[3]); s.play(LEFT[4]); s.play(LEFT[5]); } if !self.burning && was { for n in &LEFT[2..6] { s.stop(n); } s.play(LEFT[6]); }
        }
        // HINT and what it unfolds to; it folds up by the same scene played backwards, as the game's page does (PlayMenuScene, nReverseWay 1)
        if on[0] != self.lit[0] { if on[0] { if first { s.step(5.); } s.play(HINT[0]); } else { for n in HINT { s.stop(n); } s.stop(SHINE); self.note.0 = 0.; } }
        if card.is_some() { s.stop(SHINE); self.shines = false; } else if on[0] && std::mem::take(&mut self.shines) && s.has(SHINE) { s.stop(SHINE); s.play(SHINE); }
        if on[0] {
            if let Some((title, text, left)) = card { if *title != self.note.1 || *left > self.note.3 || self.note.2.is_empty() { self.note.2 = s.parts("focus_objective_info", &crate::lang::say(text).to_uppercase(), 2); self.note.1 = title.clone(); self.note.3 = *left; s.say("focus_objective", &crate::lang::say(title).to_uppercase()); } let n = self.note.2.len(); let i = ((1. - left / self.note.3) * n as f64).max(0.) as usize; s.say("focus_objective_info", &self.note.2[i.min(n - 1)]); } else { self.note.3 = 0.; }
            self.note.0 = clamp(self.note.0 + if card.is_some() { 60. } else { -60. } * dt, 0., 17.); if self.note.0 > 0. { s.set(HINT[1], self.note.0); } else { s.stop(HINT[1]); }
        }
        // the picture beside the title is another one for every kind of challenge: left out, the bar has the sign of a token
        if let Some(p) = self.prize.take_if(|_| on[0]) { for n in PRIZE { s.stop(n); } s.hide("unlocks_icon", true); for (o, t) in ["unlocks_title", "unlocks_content"].iter().zip(p.says) { let t = if self.clear { Prize::clearer(t, |i| s.text(i)) } else { t }; s.say_text(o, t); } s.say("unlocks_bar_current", &p.n.to_string()); s.say("unlocks_bar_total", &progress::SET.to_string()); s.play(PRIZE[0]); s.play(PRIZE[1]); s.set(PRIZE[2], 100. * p.n as f64 / progress::SET as f64); }
        if on[1] != self.lit[1] { if on[1] { s.play(RIGHT[0]); s.play(RIGHT[1]); } else { for n in RIGHT { s.stop(n); } } }
        if on[1] {
            s.set(RIGHT[2], bars[1] * 100.); if self.was.0 - bars[1] > 0.004 { s.play(RIGHT[3]); s.play(RIGHT[4]); } let shown = if self.mph { kmh / 1.609344 } else { kmh }; s.say("speedometer_number", &format!("{}", (shown + 0.5).floor().clamp(0., 999.))); s.hide("2d_car_kmh", self.mph); s.hide("2d_car_mph", !self.mph);
            let signs = media.labels.get(&car).map(|l| &l.signs); for (i, n) in ["vehicle_brand_driving", "vehicle_model_driving"].iter().enumerate() { s.say(n, signs.map_or("", |q| &q[i])); }
        }
        // The net of all streets with a red drop, at the top of Shift instead of the round map; the drop's place, size and turn as in 0x6D0540
        const NET: [&str; 2] = ["google_map_show", "google_map_icon"]; match whole { None => for n in NET { s.stop(n); }, Some((at, up, turn)) => { if !s.plays(NET[0]) { for n in NET { s.play(n); } } let [_, low, _, top] = &crate::shift::LEVELS; let big = if up > low.up { 0.35 + 0.65 * up / top.up } else { 0.35 }; s.pose("minimap_google_cursor_null", [(at[0] + 500.) / 4000. * 0.056640625 + 0.498046875, at[2] / 4900. * 0.121527776 + 0.18125], big, turn); for n in NET { s.shift(n, [right / 2., 0.]); } } }
        // Shift. That the card comes in anew only when there was none, and that the bars that are not reached are dark, follows the user's picture and is a guess
        let sign = match aimed { None => 0, Some((true, None)) => 2, _ => 1 }; let card = aimed.and_then(|a| a.1).filter(|id| media.labels.contains_key(id));
        if sign != self.zapped.0 { for n in ["zap_reticule", "zap_reticule_blocked"] { s.stop(n); } match sign { 1 => s.repeat("zap_reticule"), 2 => s.play("zap_reticule_blocked"), _ => {} } }
        if card != self.zapped.1 { match card.and_then(|id| media.labels.get(&id)) { None => s.stop(CARD), Some(l) => { if self.zapped.1.is_none() { s.play(CARD); } s.say("vehicle_brand_zap", &l.signs[0]); s.say("vehicle_model_zap", &l.signs[1]); for (i, much) in l.rates.iter().enumerate() { for j in 0..15 { s.dim(&format!("2d_stats_bar{:02}_block{:02}", i + 1, j + 1), if (j as f64) < (much * 15.).round() { 1. } else { 0.37 }); } } } } }
        s.shift(CARD, [right, down]); s.shift("zap_reticule", [right / 2., down / 2.]); s.shift("zap_reticule_blocked", [right / 2., down / 2.]); self.zapped = (sign, card);
        for n in LEFT.into_iter().chain(HINT).chain(PRIZE).chain([SHINE]) { s.shift(n, [0., down]); } for n in RIGHT { s.shift(n, [right, down]); } self.was = (bars[1], self.burning); self.lit = on; s.step(if first { 5. } else { dt }); self.sheet_ = s.sheet(); s.ready(&self.sheet_)
    }
    /// The game's panel for a token. False: its page has none
    pub fn wins(&mut self, p: Prize) -> bool { let there = self.stage.as_ref().is_some_and(|s| PRIZE.iter().all(|n| s.has(n))); if there { self.prize = Some(p); } there }
    /// HINT shines once, 3 s long; when it is not on the screen now, as soon as it is
    pub fn shine(&mut self) { self.shines = true; }
    /// Texts of the game in the player's language
    pub fn texts<const N: usize>(&self, ids: [u32; N]) -> Option<[String; N]> { let s = self.stage.as_ref()?; let all: Option<Vec<_>> = ids.iter().map(|i| s.text(*i)).collect(); all?.try_into().ok() }
    /// Does the game's own page show the hint
    pub fn hints(&self) -> bool { self.stage.as_ref().is_some_and(|s| s.has(HINT[0]) && s.has(HINT[1])) }
    /// Where the key of the hint and that of the map belong: middle, size, how clear, in units of the menu. dial: is the small map shown
    pub fn keys(&self, w: i32, h: i32, dial: bool) -> [Option<[f64; 4]>; 2] {
        let k = self.k(w, h); let hint = self.stage.as_ref().filter(|_| self.hints() && self.lit[0]).and_then(|s| { let v = |c| s.value(HINT[1], "focus_button", c).or_else(|| s.value(HINT[0], "focus_button", c)); let a = v(58)?; (a > 0.).then_some([s.value(HINT[0], "focus_button", 0)? * 1280., v(1)? * 720. + h as f64 / k - 720., 33., a]) });
        [hint, (dial && !self.ends() && !self.tab && self.folded()).then(|| { let drop = self.split.map_or(0., |_| SPLIT[3]); [self.dialled(w, h).1.x - 116., 53. + drop, 33., (self.fresh / 7.5).min(1.)] })]
    }
    /// Is the map as good as folded up: then its key stands beside it
    fn folded(&self) -> bool { self.open < if self.opens { 0.234 } else { 0.334 } }
    /// The place of the car on Shift's card, in the game's units: it drives in from the right (`Dummy_Vehicle`)
    pub fn card(&self) -> Option<V3> { let s = self.stage.as_ref()?; let v = |c| s.value(CARD, "Dummy_Vehicle", c); Some([v(14)?, v(15)?, v(16)?]) }
    /// Is there a map that can be unfolded
    pub fn unfolds(&self) -> bool { self.streets.is_some() }
    /// Once a picture: is the map shown. When it appears it fades in evenly over 20 frames of 1/60 s, its key over 7.5 (the game's scene minimap_show)
    pub fn appear(&mut self, shown: bool, dt: f64) { self.beat += dt; self.fresh = if shown { (self.fresh + dt * 60.).min(20.) } else { 0. }; }
    fn tinted(&self, screen: [f64; 2], tex: &Image, [x, y]: [f64; 2], r: f64, a: f64, light: f64) { let c = (light * a) as f32; put(&Push { tex: tex.tex, screen: f(screen), at: f([x - r, y - r]), turn: f([2. * r, 0., 0., 2. * r]), part: [0., 0., 1., 1.], tint: [c, c, c, a.max(0.004) as f32], ..Push::default() }); }
    /// Signs of tokens and garages over the city
    /// depth: how near everything in the picture is, in `Image::tex`
    pub fn signs(&self, w: i32, h: i32, all: &[Sign], depth: Option<u32>) { self.bind(); let screen = [w as f64, h as f64]; for s in all { let q = s.r * h as f64; let at = [s.at[0] * w as f64, s.at[1] * h as f64]; if let Some(t) = s.event { if let Some(t) = self.badges.get(t) { self.tinted(screen, t, at, q, s.a, 1.); } } else { let c = s.a as f32; let depth = depth.filter(|_| s.deep > 0.); put(&Push { tex: self.token[0].tex, screen: f(screen), at: f([at[0] - q, at[1] - q]), turn: f([2. * q, 0., 0., 2. * q]), part: [0., 0., 1., 1.], tint: [c, c, c, c.max(0.004)], wide: depth.map_or(0, |d| d + 1), zoom: (crate::render::NEAR / s.deep.max(0.01)) as f32, ..Push::default() });
        if let Some((pipe, t, corners)) = &self.veil { gpu().bind(pipe); let from = gpu().put(bytes(corners)).2; gpu().push(&Waves { from, screen: f(screen), at: f(at), r: q as f32, clear: c, time: self.beat as f32, near: (crate::render::NEAR / s.deep.max(0.01)) as f32, tex: [self.token[0].tex, t[0].tex, t[1].tex, t[2].tex], depth: depth.map_or(0, |d| d + 1), rest: 0 }); gpu().draw(corners.len() as u32, 1); self.bind(); } } } }
    /// Only a part of the city is open: the streets beyond are darker on the maps, and nothing out there has a sign
    pub fn close(&mut self, lock: Option<&std::sync::Arc<crate::locks::Lock>>) -> Res<()> {
        if self.lock.as_ref().map(|l| std::sync::Arc::as_ptr(&l.0)) != lock.map(std::sync::Arc::as_ptr) {
            let side = crate::locks::MASK;
            self.lock = lock.map(|l| -> Res<_> { Ok((l.clone(), upload(side, side, &l.mask.iter().flat_map(|m| [*m, *m, *m, 255]).collect::<Vec<_>>())?)) }).transpose()?;
        }
        if let Some(s) = &mut self.streets { s.mask = self.lock.as_ref().map_or(0, |l| l.1.tex + 1); }
        Ok(())
    }
    /// Is this place in the open part?
    /// Can the player do now what lies there
    fn leads(&self, p: V3) -> bool { !self.tied && self.opened(p) }
    fn opened(&self, p: V3) -> bool { self.lock.as_ref().is_none_or(|l| l.0.room(p) > 0.) }
    /// The streets the game shows on its map
    pub fn chart(&mut self, s: crate::map::Streets) -> Res<()> { self.streets = Some(Streets::new(s)?); Ok(()) }
    fn dialled(&self, w: i32, h: i32) -> (f64, Dial) { let k = self.k(w, h); let mut d = Dial::new(if self.streets.is_some() { self.open } else { 0. }, self.opens, w as f64 / k, if self.wide { 3. } else { 1. }); if let Some((_, x)) = self.split { d.x = x / k; for y in [&mut d.mid, &mut d.y, &mut d.top, &mut d.me] { *y += SPLIT[3]; } } (k, d) }
    /// The streets around a place into a picture of their own. Before `dial` or `draw`, outside of any other drawing
    pub fn lay(&mut self, w: i32, h: i32, pos: V3, dir: V3) -> Res<()> { let (k, d) = self.dialled(w, h); if let Some(s) = &mut self.streets { s.lay(&d, k, pos, level(dir))?; } Ok(()) }
    /// The map around a place, small or unfolded. dir: which way is up; front: where the arrow points
    pub fn dial(&self, media: &Media, got: &Progress, w: i32, h: i32, pos: V3, dir: V3, front: V3) {
        let Some(r) = &self.ready else { return }; let screen = [w as f64, h as f64]; let look = level(dir); let g = gpu(); let (k, d) = self.dialled(w, h); let left = (d.x * k).round() - 135. * k; let clear = self.fresh / 20.;
        if let Some(tex) = self.streets.as_ref().and_then(|s| s.tex()) {
            let [x, y, wide, tall] = d.frame(); g.bind(&self.chart); g.push(&Push { tex, k: k as f32, screen: f(screen), at: f([x * k, y * k]), turn: f([wide * k, 0., 0., tall * k]), part: f([x - d.x, y - d.me, wide, tall]), tint: f([d.r, d.y - d.me, d.top - d.me, 0.]), zoom: clear as f32, ..Push::default() }); g.draw(4, 1);
        }
        g.bind(&self.plain); let on = |p: V3| d.held(d.spot(look, sub(p, pos)), false);
        let put = |s: &Sprite, [x, y]: [f64; 2], size: f64| self.tinted(screen, &s.tex, [x * k, y * k], s.w / 2. * size * d.signs, clear, 1.);
        // red around the cars of a chase; it stays inside of the dial
        for p in &self.cops { let (q, inside) = on(*p); if inside { put(&r.dots[2], q, ((d.room(q) + 4.) / 25.).clamp(0.2, 1.)); } }
        // TokenProximityDistanceCallback starts at 100 m. collectableability.lua changes it in three steps.
        for t in media.tokens.iter().filter(|t| !got.tokens.contains(&t.id) && self.leads(t.at)) { if (t.at[0] - pos[0]).hypot(t.at[2] - pos[2]) > got.token_range() { continue; } if let (q, true) = on(t.at) { self.tinted(screen, &self.token[1], q.map(|v| v * k), TOKEN * k * d.signs, clear, 1.); } }
        // gates of a mission: on the rim when they lie farther away. 30 m are twice the sign of a token
        for m in &self.marks { let Some(q) = d.sign(d.spot(look, sub(m.at, pos)), m.rim) else { continue }; let r = m.r / 15. * TOKEN * k * d.signs; let a = m.colour[3] * clear; let c = m.colour.map(|v| (v * a) as f32); let (co, si) = m.front.map_or((1., 0.), |d| { let d = level(d); let a = (-d[0] * look[1] + d[1] * look[0]).atan2(d[0] * look[0] + d[1] * look[1]); (a.cos(), a.sin()) }); let (x, y) = (2. * r * co, 2. * r * si); self::put(&Push { tex: m.tex, screen: f(screen), at: f([q[0] * k - (x - y) / 2., q[1] * k - (y + x) / 2.]), turn: f([x, y, -y, x]), part: [0., 0., 1., 1.], tint: [c[0], c[1], c[2], a.max(0.004) as f32], ..Push::default() }); }
        for p in &self.patrols { if let (q, true) = on(*p) { put(&r.dots[0], q, 1.); } } for p in &self.cops { put(&r.dots[1], on(*p).0, 1.); }
        for e in media.events.iter().filter(|e| atlas::wanted(self.filter, e) && self.leads(e.at)) { if let (q, true) = on(e.at) { if let Some(t) = self.badges.get(e.sign()) { self.tinted(screen, t, q.map(|v| v * k), badge(e.kind, 0.) * k * d.signs, clear, 1.); } } }
        for g in media.depots.iter().filter(|g| self.leads(g.at)) {
            if let (q, true) = on(g.at) {
                if let Some(t) = self.badges.get(got.garage_sign(g.id)) { self.tinted(screen, t, q.map(|v| v * k), 25. * k * d.signs, clear, 1.); }
            }
        }
        let n = Dial { me: d.mid, ..d }.held([-look[0], look[1]], true).0; let a = (n[1] - d.mid).atan2(n[0] - d.x); let (c, s) = (a.cos(), a.sin()); let e = r.drop.w * d.signs; self.dim(clear, screen, &r.drop.tex, [e * c, e * s, -e * s, e * c], [n[0] * k - (e * c - e * s) / 2., n[1] * k - (e * s + e * c) / 2.], [0., 0., 1., 1.]); put(&r.north, n, 1.);
        self.arrow(screen, [d.x * k, d.me * k], look, front, k * d.signs, clear); if self.tab && self.folded() { self.dim((self.fresh / 7.5).min(1.), screen, &r.key.tex, [r.key.w, 0., 0., r.key.h], [left + r.key.x, r.key.y + self.split.map_or(0., |_| SPLIT[3] * k)], [0., 0., 1., 1.]); }
    }
    /// The game's map of the pause menu, when its files can be read: from now on `atlas` is there. at: over which place it opens
    pub fn unfold(&mut self, game: &std::path::Path, words: &std::collections::HashMap<u32, String>, at: V3) {
        if self.atlas.is_none() && !self.torn { match crate::map::Around::read(game).and_then(|a| Atlas::read(game, &a, words)) { Ok(a) => self.atlas = Some(Box::new(a)), Err(e) => { self.torn = true; crate::log::note(&format!("the map of the pause menu: {e}")); } } }
        let tied = self.tied; if let Some(a) = &mut self.atlas { a.open([at[0], at[2]]); a.garages(!tied); }
    }
    /// What a key does on that map
    pub fn chart_key(&mut self, d: atlas::Press) { if d == atlas::Press::Filter { self.filter = (self.filter + 1) % atlas::FILTERS.len(); } else if let Some(a) = &mut self.atlas { a.act(d); } }
    /// The map moves on; before any drawing. home: the place it comes back to; me: where the player is, and which way it looks
    pub fn spread(&mut self, dt: f64, home: V3, me: V3, front: V3, w: i32, h: i32) -> Res<()> {
        let (pan, k) = (self.pan, self.k(w, h)); let Some(a) = &mut self.atlas else { return Ok(()) }; let streets = &mut self.streets; a.step(dt, [home[0], home[2]], pan, |p| streets.as_ref().is_none_or(|s| s.near(p))); a.ready(self.filter, [me[0], me[2]], front[0].atan2(-front[2]), (w, h))?;
        let (at, scale) = a.view(); let (wide, tall) = (w as f64 / k, h as f64 / k); const UP: f64 = 7500.; if let (Some(s), true) = (streets, a.streets) { s.paint([-wide / 2., -tall / 2., wide, tall], k * if w > 2600 { 1. } else { 2. }, [at[0], 0., at[1]], [0., -1.], [UP, scale * UP, 0.], wide / scale, ALLEY)?; } Ok(())
    }
    /// Draws it: the city, the streets, the signs, the edges with the legend
    pub fn draw_atlas(&self, media: &Media, got: &Progress, w: i32, h: i32) {
        let Some(a) = &self.atlas else { return }; let screen = [w as f64, h as f64]; let k = (screen[0] / 1280.).min(screen[1] / 720.); self.bind(); a.draw_ground(w, h);
        if let (Some(t), true) = (self.streets.as_ref().and_then(|s| s.on.as_ref()), a.streets) { put(&Push { tex: t.0.tex, screen: f(screen), turn: f([screen[0], 0., 0., screen[1]]), part: [0., 0., 1., 1.], tint: [ROAD, ROAD, ROAD, 1.], ..Push::default() }); }
        let on = |p: V3| a.spot([p[0], p[2]], w, h); let near = a.grown();
        for t in media.tokens.iter().filter(|t| !got.tokens.contains(&t.id) && self.leads(t.at)) { self.tinted(screen, &self.token[1], on(t.at), (3.6 + 1.4 * near) * k, 1., 1.); }
        for kind in [Kind::Dare, Kind::Activity, Kind::Challenge] { for e in media.events.iter().filter(|e| e.kind == kind && atlas::wanted(self.filter, e) && self.leads(e.at)) { if let Some(t) = self.badges.get(e.sign()) { self.tinted(screen, t, on(e.at), badge(kind, near) * k, 1., 1.); } } }
        for g in media.depots.iter().filter(|g| self.leads(g.at)) { if let Some(t) = self.badges.get(got.garage_sign(g.id)) { self.tinted(screen, t, on(g.at), 15. * (0.62 + 0.3 * near) * k, 1., 1.); } }
        a.draw_me(w, h); a.draw_edge(w, h); self.bind(); let left = atlas::Atlas::aside(w, h).map(|x| x * k);
        for (i, p) in a.legend_signs(self.filter) { if let Some(t) = self.badges.get(i) { self.tinted(screen, t, [left[0] + p[0] * 1280. * k, left[1] + p[1] * 720. * k], [14., 12.][(i > 2) as usize] * k, 1., 1.); } }
    }
    /// The signs of Shift: the game's own ones, with the bar of the boost, and true; or our ring
    pub fn zap(&self, w: i32, h: i32, which: usize, a: f64) -> bool { let Some(s) = &self.stage else { self.aim(w, h, which, a); return false }; s.draw_as(&self.sheet_, w, h, self.k(w, h)); true }
    /// The middle of the picture in Shift, drawn by us
    fn aim(&self, w: i32, h: i32, which: usize, a: f64) { let Some(r) = &self.ready else { return }; self.bind(); let s = &r.aims[which]; self.tinted([w as f64, h as f64], &s.tex, [w as f64 / 2., h as f64 / 2.], s.w / 2., a, 1.); }
    fn arrow(&self, screen: [f64; 2], [x, y]: [f64; 2], look: [f64; 2], front: V3, k: f64, clear: f64) {
        let a = (-front[0] * look[1] + front[2] * look[0]).atan2(front[0] * look[0] + front[2] * look[1]); let (c, s, e) = (a.cos() * 19. * k, a.sin() * 19. * k, 1. / 256.);
        self.dim(clear, screen, &self.arrows, [c, s, -s, c], [x - (c - s) / 2., y - (s + c) / 2.], [29. * e, 103. / 128., 24. * e, 24. / 128.]);
    }
    /// A sprite that is only partly there
    fn dim(&self, a: f64, screen: [f64; 2], tex: &Image, turn: [f64; 4], at: [f64; 2], part: [f64; 4]) { if a >= 1. { return self.sprite(screen, tex, turn, at, part); } put(&Push { tex: tex.tex, screen: f(screen), at: f(at), turn: f(turn), part: f(part), tint: [a.max(0.004) as f32; 4], ..Push::default() }); }
    fn sprite(&self, screen: [f64; 2], tex: &Image, turn: [f64; 4], at: [f64; 2], part: [f64; 4]) { put(&Push { tex: tex.tex, screen: f(screen), at: f(at), turn: f(turn), part: f(part), ..Push::default() }); }
    fn still(&self, screen: [f64; 2], s: &Sprite) { self.sprite(screen, &s.tex, [s.w, 0., 0., s.h], [s.x, s.y], [0., 0., 1., 1.]); }

    /// For whatever else is drawn on the finished picture (menu.rs)
    pub fn bind(&self) { gpu().bind(&self.plain); }
    /// Paints what is new since the last frame: another car, another size of the window. Before `draw`, outside of drawing
    pub fn ready(&mut self, media: &Media, car: u32, w: i32, h: i32) -> Res<()> {
        if self.stage.is_some() { if let Some(r) = &mut self.ready { r.car = car; } } // the game's scenes show the car themselves; painting all of this again took 60 ms at every change of cars
        if self.ready.as_ref().is_none_or(|r| (r.size, r.car, r.mph) != ((w, h), car, self.mph)) { self.ready = Some(self.prepare(media, car, w, h)?); gpu().wait(); } Ok(()) }
    /// pos: car position, dir: where the camera looks, front: where the car points. Draws on the current target, over the finished picture.
    pub fn draw(&self, media: &Media, w: i32, h: i32, pos: V3, dir: V3, front: V3, kmh: f64, lamps: u8, much: [f64; 2], gear: Option<i32>, got: &Progress, hint: bool) {
        let Some(r) = &self.ready else { return }; if let Some(s) = self.stage.as_ref().filter(|_| self.ends()) { self.bind(); return s.draw_as(&self.sheet_, w, h, self.k(w, h)); } let screen = [w as f64, h as f64]; self.dial(media, got, w, h, pos, dir, front); self.bind();
        if self.bare { return; } for (t, bit) in r.turns.iter().zip([2, 4]) { if lamps & bit > 0 { self.still(screen, t); } }
        if !hint { self.left(w, h, much[0]); } let p = &r.panel; self.sprite(screen, &p.tex, [p.w / 2., 0., 0., p.h], [p.x + p.w / 2., p.y], [0.5, 0., 0.5, 1.]);
        if let Some(s) = &self.stage { s.draw_as(&self.sheet_, w, h, self.k(w, h)); self.bind(); if let Some(s) = gear.and_then(|g| r.gears.get((g + 1).max(0) as usize)) { self.still(screen, s); } return; } let (s, part) = (&r.bars[1], clamp(much[1], 0., 1.)); if part > 0. { self.sprite(screen, &s.tex, [s.w * part, 0., 0., s.h], [s.x, s.y], [0., 0., part, 1.]); }
        let shown = if self.mph { kmh / 1.609344 } else { kmh }; let text = format!("{}", (shown + 0.5).floor().clamp(0., 999.));
        for (i, c) in text.bytes().enumerate() { self.still(screen, &r.digits[(text.len() - i - 1) * 10 + (c - b'0') as usize]); }
        if let Some(s) = gear.and_then(|g| r.gears.get((g + 1).max(0) as usize)) { self.still(screen, s); }
    }

    /// HINT and the bar of the boost, also in Shift. A hint takes their place while it is shown
    pub fn left(&self, w: i32, h: i32, much: f64) {
        let Some(r) = &self.ready else { return }; self.bind(); let screen = [w as f64, h as f64]; let p = &r.panel; self.sprite(screen, &p.tex, [p.w / 2., 0., 0., p.h], [p.x, p.y], [0., 0., 0.5, 1.]); if self.stage.is_some() { return; }
        let (s, part) = (if self.burning { &r.hot } else { &r.bars[0] }, clamp(much, 0., 1.)); if part > 0. { self.sprite(screen, &s.tex, [s.w * part, 0., 0., s.h], [s.x, s.y], [0., 0., part, 1.]); }
        if self.burning { self.tinted(screen, &r.spark.tex, [s.x + s.w * part, s.y + s.h * 0.5], r.spark.w / 2., 1., 1.); }
    }

    fn prepare(&self, media: &Media, car: u32, w: i32, h: i32) -> Res<Ready> {
        let k = self.k(w, h); let wide = w as f64 / k; let right = wide - 1280.; let bottom = h as f64; let same = [1., 0., 0., 1., 0., 0.]; // the right side keeps its distance from the right edge
        let small = |size: f64| { let n = (size * k).ceil() as usize; Canvas::new(n, n, k, -(n as f64) / 2. / k, -(n as f64) / 2. / k) }; // picture around the point 0, 0
        // the bottom of the screen, 200 high
        let rows = (200. * k).round(); let mut d = Canvas::new(w as usize, rows as usize, k, 0., 720. - rows / k);
        let mut fade = |x0: f64, x1: f64, y0: f64, y1: f64, a0: f64, a1: f64| { let (a, b) = if a0 > a1 { (0., x1) } else { (x0, wide) }; d.fill(&Path::rect(a, y0, b - a, y1 - y0), &Paint::across(x0, x1, &[(0., black(a0)), (1., black(a1))])); };
        let ours = self.stage.is_none(); let old = !self.hints(); if old { fade(0., 400., 573., 617.5, 0.28, 0.); } if ours { fade(400., 600., 620., 665., 0.4, 0.); fade(wide - 420., wide - 300., 577.5, 665., 0., 0.4); }
        if old { d.fill(&Path::rect(0., 617.5, 400., 1.5), &Paint::across(0., 400., &[(0., hex("#ffffff1c")), (1., hex("#fff0"))]));
        key(&mut d, 127., 579., "~"); write(&media.letters, &mut d, &crate::lang::say("HINT"), 166., 607., 22., 0., 1.); }
        let stops = |s: &[(f64, &str)]| s.iter().map(|q| (q.0, hex(q.1))).collect::<Vec<_>>();
        let (grey, amber) = (stops(&[(0., "#808080"), (0.1, "#9b9b9b"), (0.3, "#b2b2b2"), (0.5, "#bfbfbf"), (1., "#d6d6d6")]), stops(&[(0., "#f98b10"), (0.12, "#fa9a10"), (0.5, "#faae11"), (1., "#f7c50f")])); let none = stops(&[(0., "#2b2b2b"), (1., "#363636")]);
        let boost = |d: &mut Canvas, c: &[(f64, Rgba)], full: bool| bar(d, 132.5, 535., 629.2, c, "#00000048", [10.5, 19.4, 0.3], full); let state = |d: &mut Canvas, c: &[(f64, Rgba)]| bar(d, right + 983.8, right + 1152., 629.2, c, "#00000045", [10.8, 19.5, 0.6], false);
        if ours { boost(&mut d, &none, false); state(&mut d, &none); }
        let alone = |a: f64, b: f64, paint: &dyn Fn(&mut Canvas)| { let (px, py) = (((a - 4.6) * k).floor(), (bottom - (720. - 628.) * k).floor()); let mut d = Canvas::new(((b - a + 4.6) * k).ceil() as usize + 1, (29. * k).ceil() as usize + 1, k, px / k, 720. - (bottom - py) / k); paint(&mut d); Sprite::new(&d, px, py) };
        let hot = alone(132.5, 535., &|d| boost(d, &stops(&[(0., "#c8641c"), (0.5, "#ee8f35"), (1., "#ffb357")]), true))?; let bars = [alone(132.5, 535., &|d| boost(d, &grey, true))?, alone(right + 983.8, right + 1152., &|d| state(d, &amber))?];
        if let Some(l) = media.labels.get(&car).filter(|_| ours) { for (g, bottom) in [(l.badge, 582.), (l.plate, 607.5 + l.plate.map_or(0., |g| g.from[3]) * 0.425)] {
            if let Some(g) = g { let [_, _, w, h] = g.from; d.image(&media.plates, g.from, [right + 1019. + (g.at[0] - 50.) * 0.85, bottom - h * 0.85, w * 0.85, h * 0.85], same); }
        } }
        // the segments that are not lit shine through a little at the two places on the right (seen on pictures of the game)
        d.alpha = UNLIT; if let Some(q) = media.digits.glyphs.get(&56).filter(|_| ours) { for place in 1..3 { d.image(&media.digits.sheet, q.from, [right + 1147.5 - place as f64 * 27.5, 586., 27.4, 38.], same); } }
        d.alpha = LIT; if ours { write(&media.letters, &mut d, &crate::lang::say(if self.mph { "MPH" } else { "KM/H" }), right + 1146.5, 624., 19., 0.2, 0.87); }
        let panel = Sprite::new(&d, 0., bottom - rows)?;
        // every digit at each of the three places, so that nothing is painted while driving
        let mut digits = vec![];
        for place in 1..4 { for c in 0..10 {
            let x = right + 1147.5 - place as f64 * 27.5; let (px, py) = ((x * k).floor(), (bottom - (720. - 586.) * k).floor()); let mut d = Canvas::new((27.4 * k).ceil() as usize + 1, (38. * k).ceil() as usize + 1, k, px / k, 720. - (bottom - py) / k);
            d.alpha = LIT; if let Some(q) = media.digits.glyphs.get(&(48 + c)) { d.image(&media.digits.sheet, q.from, [x, 586., 27.4, 38.], same); } digits.push(Sprite::new(&d, px, py)?);
        } }
        let mut gears = vec![]; for c in ["R", "N", "1", "2", "3", "4", "5", "6", "7", "8"] { let (px, py) = (((right + 1150.) * k).floor(), (bottom - (720. - 580.) * k).floor()); let mut d = Canvas::new((26. * k).ceil() as usize + 1, (24. * k).ceil() as usize + 1, k, px / k, 720. - (bottom - py) / k); d.alpha = 0.9; write(&media.letters, &mut d, c, right + 1155., 600., 17., 0.2, 0.95); gears.push(Sprite::new(&d, px, py)?); }
        let (kx, ky) = ((2. * k).floor(), (36. * k).floor()); let mut d = Canvas::new((35. * k).ceil() as usize, (35. * k).ceil() as usize, k, kx / k, ky / k); key(&mut d, 2.5, 36.5, "TAB"); let key = Sprite::new(&d, kx, ky)?;
        // the map: blue a patrol car, white with red around it a car of the chase
        let dot = |r: f64, edge: &str, c: &str| { let mut d = small(2. * r + 4.); d.fill(&Path::disc(0., 0., r), &Paint::Flat(hex(edge))); d.fill(&Path::disc(0., 0., r - 0.8), &Paint::Flat(hex(c))); Sprite::new(&d, 0., 0.) };
        let dots = [dot(3.9, "#0b3c58", "#12a4ee")?, dot(3.1, "#ffffff", "#ffffff")?, dot(25., "#d4202a88", "#d4202a30")?];
        // Shift: an orange ring with a point; a red sign where nothing can be taken
        let ring = |d: &mut Canvas, r: f64| { let circle = Path::arc(0., 0., r, 0., TAU); for (wide, c) in [(9., "#ff8a1e22"), (5.5, "#ff9a2a55"), (2.8, "#ffb440"), (1.2, "#ffe7a0")] { d.stroke(&circle, wide, hex(c)); } };
        let aims = { let mut a = small(120.); ring(&mut a, 28.); a.fill(&Path::disc(0., 0., 1.6), &Paint::Flat(hex("#ffb440"))); let mut c = small(80.); let red = hex("#d4252b"); c.stroke(&Path::arc(0., 0., 26., 0., TAU), 9., red); c.stroke(&[(18., -18.), (-18., 18.)], 9., red); [Sprite::new(&a, 0., 0.)?, Sprite::new(&c, 0., 0.)?] };
        let spark = { let mut d = small(170.); ring(&mut d, 58.); for (r, c) in [(16., "#ffb02022"), (10., "#ffc83c55"), (6., "#ffe680"), (3.4, "#ffffff")] { d.fill(&Path::disc(0., 0., r), &Paint::Flat(hex(c))); } Sprite::new(&d, 0., 0.)? };
        // north: a drop pointing outwards, and an upright letter on it
        let mut d = small(32.); let ink = Paint::Flat(hex("#0b0b0c"));
        for (r, tip, c) in [(10.2, 14., "#0b0b0c"), (9., 12., "#fff")] { let mut p = Path::arc(0., 0., r, 0.7, TAU - 0.7); p.push((tip, 0.)); d.fill(&Path(vec![p]), &Paint::Flat(hex(c))); }
        let drop = Sprite::new(&d, 0., 0.)?; let mut d = small(18.); d.fill(&Path::disc(0., 0., 7.3), &ink); d.fill(&letters("Arial Black", 900, "N", 11., 0., 4.), &Paint::Flat([1.; 4])); let north = Sprite::new(&d, 0., 0.)?;
        let turn = |x: f64, s: f64| { let mut d = small(26.); for (grow, c) in [(1.18, "#0b0b0c"), (1., "#35d04a")] { d.fill(&Path::poly(&[(-11., 0.), (0., -9.), (0., -4.), (10., -4.), (10., 4.), (0., 4.), (0., 9.)].map(|(x, y): (f64, f64)| (x * s * grow, y * grow))), &Paint::Flat(hex(c))); } Sprite::new(&d, (x * k).round(), (bottom - 134. * k).round()) };
        let turns = [turn(right + 1166., 1.)?, turn(right + 1196., -1.)?]; Ok(Ready { size: (w, h), car, mph: self.mph, panel, digits, gears, bars, key, dots, aims, hot, spark, drop, north, turns })
    }
}

/// Text in the game's lettering; tall: height of a capital letter, lean: slant, tight: narrower
fn write(f: &Font, d: &mut Canvas, text: &str, x: f64, base: f64, tall: f64, lean: f64, tight: f64) {
    let Some(m) = f.glyphs.get(&('M' as u32)) else { return }; let k = tall / m.from[3]; let mut at = 0.;
    for c in text.chars() {
        let Some(q) = f.glyphs.get(&(c as u32)) else { at += 9. * k; continue };
        d.image(&f.sheet, q.from, [at + q.at[0] * k, (q.at[1] - m.at[1] - m.from[3]) * k, q.from[2] * k, q.from[3] * k], [tight, 0., -lean, 1., x, base]); at += q.step * k;
    }
}

/// Slanted bar with a grey frame. Corners: top left x, top right x, both 4.5 further left at the bottom
fn bar(d: &mut Canvas, a: f64, b: f64, top: f64, colours: &[(f64, Rgba)], low: &str, bend: [f64; 3], stripes: bool) {
    let tall = 26.3; let end = top + tall; let shape = |i: f64| Path::poly(&[(a + i * 1.2, top + i), (b - i * 1.2, top + i), (b - 4.6 - i, end - i), (a - 4.6 + i, end - i)]); let all = Path::rect(a - 9., top, b - a + 9., tall);
    d.fill(&shape(0.), &Paint::down(top, end, &[(0., hex("#b9b5af")), (1., hex("#6b6966"))])); d.fill(&shape(2.), &Paint::Flat(hex("#323232")));
    d.clip(Some(&shape(2.))); d.fill(&all, &Paint::across(a, b, colours));
    if stripes { let mut x = a + 2.; while x < a + 105. { d.fill(&Path::poly(&[(x + 2.3, top), (x + 4.5, top), (x, end), (x - 2.2, end)]), &Paint::Flat(black(0.21 * (1. - (x - a) / 105.)))); x += 4.5; } }
    let (p, q, r) = ((a - 9., top + bend[0]), (a + (b - a) * bend[2], top + bend[1]), (b, top + bend[1])); // darker lower part
    let mut curve: Vec<_> = (0..=24).map(|i| { let t = i as f64 / 24.; let s = 1. - t; (s * s * p.0 + 2. * s * t * q.0 + t * t * r.0, s * s * p.1 + 2. * s * t * q.1 + t * t * r.1) }).collect(); curve.extend([(b, end), (a - 9., end)]);
    d.fill(&Path(vec![curve]), &Paint::Flat(hex(low))); d.fill(&all, &Paint::down(top, end, &[(0.07, black(0.4)), (0.25, black(0.)), (0.6, black(0.)), (0.93, black(0.42))]));
    d.fill(&Path::rect(a - 9., top, 26., tall), &Paint::across(a - 4., a + 14., &[(0., black(0.6)), (1., black(0.))])); d.clip(None);
}

/// The streets of the game's map on the graphics card, and the picture they are drawn into: twice as fine as the screen, so that their edges are smooth
struct Streets { pipe: Pipe, verts: Buffer, order: Buffer, cells: Vec<([f64; 2], u32, u32)>, on: Option<(Image, Image)>, /* the mask of the part that is open, `StreetPush::mask` */ mask: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct StreetPush { verts: u64, order: u64, pos: [f32; 3], look: [f32; 2], view: [f32; 4], frame: [f32; 4], alley: [f32; 3], mask: u32 }
impl Streets {
    fn new(s: crate::map::Streets) -> Res<Streets> {
        let g = gpu(); let hold = |b: &[u8]| -> Res<Buffer> { let q = Buffer::new(b.len() as u64)?; g.write(&q, 0, b); Ok(q) }; let (verts, order) = (hold(bytes(&s.verts))?, hold(bytes(&s.order))?); g.wait();
        Ok(Streets { pipe: g.graphics(&Look { vs: spv!("street.vert"), fs: spv!("street.frag"), colours: &[RGBA8], cull: false, ..Look::default() })?, verts, order, cells: s.cells, on: None, mask: 0 })
    }
    fn tex(&self) -> Option<u32> { self.on.as_ref().map(|o| o.0.tex) }
    fn lay(&mut self, d: &Dial, k: f64, pos: V3, look: [f64; 2]) -> Res<()> {
        let [x, y, wide, tall] = d.frame(); let far = d.up / d.focus * d.r * 2.6 + 380.; self.paint([x - d.x, y - d.me, wide, tall], k * 2., pos, look, [d.up, d.focus, d.lean], far, [0.; 3])
    }
    /// frame: the picture in units of the 1280 wide screen, from the middle of the view; k: its pixels for one of them; [height, how strongly it narrows, how far it leans]; far: no street beyond
    fn paint(&mut self, frame: [f64; 4], k: f64, pos: V3, look: [f64; 2], [up, focus, lean]: V3, far: f64, alley: [f32; 3]) -> Res<()> {
        let size = |v: f64| ((v * k / 8.).ceil() as u32).max(1) * 8; let (w, h) = (size(frame[2]), size(frame[3])); if self.on.as_ref().is_none_or(|o| (o.0.w, o.0.h) != (w, h)) { self.on = Some((Image::target(w, h, 1, RGBA8)?, Image::target(w, h, 1, DEPTH)?)); }
        let (to, depth) = self.on.as_ref().unwrap(); let g = gpu(); g.pass(&[(to, true)], Some((depth, true)), || {
            g.bind(&self.pipe); g.push(&StreetPush { verts: self.verts.at, order: self.order.at, pos: f(pos), look: f(look), view: f([up, focus, lean, (1. - lean * lean).sqrt()]), frame: f(frame), alley, mask: self.mask });
            for (at, first, n) in &self.cells { if (at[0] - pos[0]).hypot(at[1] - pos[2]) < far { g.draw_from(*first, *n); } }
        }); Ok(())
    }
    /// Is there a street within half a kilometre: the map goes no farther
    fn near(&self, p: [f64; 2]) -> bool { self.cells.iter().any(|c| (c.0[0] - p[0]).abs().max((c.0[1] - p[1]).abs()) < 512.) }
}

#[cfg(test)] mod tests {
    use super::*;
    /// The place of a sign on the unfolded map is the place the shader shows there, and what lies far away stays on the rim
    #[test] fn signs_lie_on_their_streets() {
        for open in [0., 0.4, 1.] { let q = Dial::new(open, open > 0.4, 1280., 1.); let look = level([0.6, 0., -0.8]); let (s, c) = (q.lean, (1. - q.lean * q.lean).sqrt()); let h = q.up;
            for i in -5..=5 { for j in -5..=5 { let (x, y) = (i as f64 * 15., j as f64 * 15.); let v = -y / q.focus - s / c; let t = h / (c - v * s); let (ahead, side) = (t * (s + v * c), t * x / q.focus); let p = q.spot(look, [ahead * look[0] - side * look[1], 0., ahead * look[1] + side * look[0]]); assert!((p[0] - x).abs() < 1e-6 && (p[1] - y).abs() < 1e-6, "{x} {y}: {p:?}"); } }
            for a in 0..12 { let a = a as f64 * PI / 6.; let (p, inside) = q.held([a.cos() * 900., a.sin() * 900.], false); assert!(!inside && q.room(p).abs() < 1e-6, "{p:?}"); } }
    }
    /// Gates of a mission wait on the rim, activities of the city do not (`constrain = false` in targetstyles.lua)
    #[test] fn activities_far_away_are_not_on_the_small_map() {
        for open in [0., 1.] { let q = Dial::new(open, false, 1280., 1.); assert!(q.sign([900., 0.], false).is_none() && q.sign([900., 0.], true).is_some() && q.sign([5., 5.], false).is_some()); }
    }
}

// In a separate window one design pixel is one Windows logical pixel.
// Shrink to fit on small screens so that neither edge loses instruments.
pub fn unit(w: i32, h: i32, scale: Option<f64>) -> f64 {
    let fit = (w as f64 / 1280.).min(h as f64 / 720.);
    scale.filter(|k| k.is_finite() && *k > 0.).map_or(fit, |k| k.min(fit))
}
