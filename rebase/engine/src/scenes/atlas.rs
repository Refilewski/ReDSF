//! The map of the pause menu, seen straight from above: the picture of the whole city from MegaMesh.sp, the streets of the small map, the signs of what can be done, and the game's own pages Map (black edges) and backgroundPauseMap (what the signs mean, keys).
//! How it moves: PauseMapScreen (0x6D7F20). Scale and brightness are measured on two pictures of the running game (2026-12-31).
use super::{pause::Layer, *};
use crate::{gpu::Image, hud::{put, Push}, map::Around, media::{Event, Kind}};

/// Pixels for a metre on a screen 1280 wide: far, near
const SCALE: [f64; 2] = [0.1625, 0.2756];
/// The game moves this much of the way in a tick: scale and the place far away, the place near by; and so many metres with a key held
const SLOW: f64 = 0.05; const QUICK: f64 = 0.1; const STEP: f64 = 75.;
/// A guess: the menu of the game has 30 ticks a second
const TICKS: f64 = 30.;
/// Light of the ground: from around, from the sun, and what is always there
const LIGHT: [f64; 3] = [0.13, 0.355, 0.038];
/// The filters of the legend, texts of the game: all, speed, chase, stunt, not completed
pub const FILTERS: [u32; 5] = [243963, 243964, 243965, 243966, 231370];
/// Hide the streets, show them
const STREETS: [u32; 2] = [246515, 246514];
/// Where the keys stand, parts of the screen: filter, the four ways, zoom and its two, streets, back
const KEYS: [(f64, f64); 10] = [(0.895, 0.717), (0.895, 0.76), (0.921, 0.76), (0.947, 0.76), (0.973, 0.76), (0.895, 0.801), (0.932, 0.801), (0.959, 0.801), (0.895, 0.844), (0.895, 0.885)];

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Press { Filter, Zoom, In, Out, Streets, Back }
/// Is this sign shown with a filter of the map: also in Shift, where the game uses the same one
pub fn wanted(filter: usize, e: &Event) -> bool { !(1..=3).contains(&filter) || e.way as usize + 1 == filter }

fn layers(book: &Book) -> Res<[Layer; 3]> { let one = |n: &str| Layer::new(book, n).map_err(|e| format!("{n}: {e}")); Ok([one("Map")?, one("backgroundPauseMap")?, one("backgroundPauseMap")?]) }
pub struct Atlas { edge: Layer, legend: Layer, me: Layer, ground: Image, at: V2, goal: V2, near: bool, k: f64, pub streets: bool, words: [String; 7] }
impl Atlas {
    pub fn read(game: &Path, around: &Around, words: &HashMap<u32, String>) -> Res<Self> {
        let book = Book::open(game, "SinglePlayer", "Pause")?; let [edge, mut legend, mut me] = layers(&book)?;
        let l = &mut legend.stage; l.speak(words); for n in ["legendHolderMissions", "daresHolder", "Text.ButtonL1", "Text.ButtonR1", "Text.ButtonStickR", "Text.ButtonStickL", "Text.ButtonBCircle", "ButtonPrompt_ZoomButtonIcon", "Text.ButtonPrompt_Scroll"] { l.hide(n, true); }
        let m = &mut me.stage; if !m.page.names.contains_key(ME) { return Err("no sign of the player on the map".into()); } let own: Vec<_> = m.page.objects.iter().enumerate().filter(|(_, o)| o.name != ME && !matches!(o.what, What::Nothing)).map(|(i, _)| i).collect(); m.hidden.extend(own);
        let said = |i: u32| words.get(&i).cloned().or_else(|| l.text(i)).unwrap_or_default(); let all = [FILTERS[0], FILTERS[1], FILTERS[2], FILTERS[3], FILTERS[4], STREETS[0], STREETS[1]].map(said);
        Ok(Self { edge, legend, me, ground: ground(around)?, at: [0.; 2], goal: [0.; 2], near: false, k: SCALE[0], streets: true, words: all })
    }
    /// The legend without its line about garages (garagesVisible)
    pub fn garages(&mut self, shown: bool) { for n in ["Msh.mapIcon_garages", "Text.PauseMenu_MapKey_Garages"] { self.legend.stage.hide(n, !shown); } }
    /// Opened again: over this place, from far away. The filter and the streets stay as they were
    pub fn open(&mut self, at: V2) { (self.at, self.goal, self.near, self.k) = (at, at, false, SCALE[0]); }
    pub fn act(&mut self, d: Press) { match d { Press::Zoom => self.zoom(!self.near), Press::In => self.zoom(true), Press::Out => self.zoom(false), Press::Streets => self.streets = !self.streets, _ => {} } }
    /// Is the map near, or on its way there
    pub fn close(&self) -> bool { self.near }
    fn zoom(&mut self, near: bool) { if near && !self.near { self.goal = self.at; } self.near = near; }
    /// me: the place the map comes back to when it is far away. pan: which way the keys pull, x and z. free: may the middle of the map stand there
    pub fn step(&mut self, dt: f64, me: V2, pan: V2, free: impl Fn(V2) -> bool) {
        let much = |part: f64| 1. - (1. - part).powf(dt * TICKS); let k = SCALE[self.near as usize]; self.k += (k - self.k) * much(SLOW);
        if self.near { for i in 0..2 { let mut to = self.goal; to[i] += pan[i] * STEP * dt * TICKS; if free(to) { self.goal = to; } } } else { self.goal = me; }
        let part = much(if self.near { QUICK } else { SLOW }); for i in 0..2 { self.at[i] += (self.goal[i] - self.at[i]) * part; }
    }
    /// Middle of the picture in the city, pixels for a metre of a screen 1280 wide
    pub fn view(&self) -> (V2, f64) { (self.at, self.k) }
    /// How large the signs are: they grow a little with the city
    pub fn grown(&self) -> f64 { (self.k - SCALE[0]) / (SCALE[1] - SCALE[0]) }
    /// A place of the city on the screen, in pixels
    pub fn spot(&self, p: V2, w: i32, h: i32) -> V2 { let k = unit(w, h, false) * self.k; [w as f64 / 2. + (p[0] - self.at[0]) * k, h as f64 / 2. + (p[1] - self.at[1]) * k] }
    /// Before drawing. turn: which way the player looks, 0 north, clockwise
    pub fn ready(&mut self, filter: usize, me: V2, turn: f64, (w, h): (i32, i32)) -> Res<()> {
        // the game's page is 16:9: in another window its middle stays in the middle and the legend at the right edge
        self.legend.stage.shift("Main", Self::aside(w, h)); self.me.stage.shift("Main", [(w as f64 / unit(w, h, false) - WIDE) / 2., (h as f64 / unit(w, h, false) - TALL) / 2.]); self.edge.stage.shift("Main", [w as f64 / unit(w, h, true) - WIDE, 0.]);
        let at = [0.5 + (me[0] - self.at[0]) * self.k / WIDE, 0.5 + (me[1] - self.at[1]) * self.k / TALL]; let m = &mut self.me.stage; let up = m.page.names.get("legendHolder").map_or([0.; 2], |&i| m.page.objects[i].place); m.pose(ME, [at[0] - up[0], at[1] - up[1]], 0.77, turn);
        let l = &mut self.legend.stage; l.say("Text.ButtonPrompt_EventType_Current", &self.words[filter]); l.say("Text.ButtonPrompt_HideShowButtons", &self.words[if self.streets { 5 } else { 6 }]);
        for n in ["hotspot_map_challenge", "hotspot_map_standard"] { l.hide(n, (1..=3).contains(&filter)); }
        self.edge.ready()?; self.legend.ready()?; self.me.ready()
    }
    /// The city as a picture. The pipe of the pictures has to be bound
    pub fn draw_ground(&self, w: i32, h: i32) {
        let k = unit(w, h, false) * self.k; const TO: f64 = 9.3005954e-5; let part = [(self.at[0] - w as f64 / 2. / k) * TO + 0.5, (self.at[1] - h as f64 / 2. / k) * TO + 0.5, w as f64 / k * TO, h as f64 / k * TO].map(|x| x as f32);
        put(&Push { tex: self.ground.tex, screen: [w as f32, h as f32], turn: [w as f32, 0., 0., h as f32], part, ..Push::default() });
    }
    /// How far the legend with its keys lies from its place on a screen of 16:9
    pub fn aside(w: i32, h: i32) -> V2 { let k = unit(w, h, false); [w as f64 / k - WIDE, (h as f64 / k - TALL) / 2.] }
    /// The black edges and the list of the signs. Leaves its own pipe behind
    pub fn draw_edge(&self, w: i32, h: i32) { self.edge.cover(w, h); self.legend.draw(w, h); }
    pub fn draw_me(&self, w: i32, h: i32) { self.me.draw(w, h); }
    /// Where the legend has its signs for challenges and activities, parts of the screen: with a filter the game shows the signs of that kind there
    pub fn legend_signs(&self, filter: usize) -> Vec<(usize, V2)> { if !(1..=3).contains(&filter) { return vec![]; } vec![(filter - 1, [0.894, 0.404]), (filter + 2, [0.894, 0.447])] }
    /// Middles of the signs of the keys in units of a screen 1280 x 720. The order: `KEYS`
    pub fn keys() -> [V2; 10] { KEYS.map(|(x, y)| [x * WIDE, y * TALL]) }
}
impl Press {
    /// What a click does there: the lines on the right, or the city itself, which comes nearer. x, y in units of a screen 1280 x 720
    pub fn hit(x: f64, y: f64) -> Option<Press> {
        if x < 0.777 * WIDE { return Some(Press::Zoom); } let y = y / TALL; [(0.717, Press::Filter), (0.801, Press::Zoom), (0.844, Press::Streets), (0.885, Press::Back)].into_iter().find(|q| (q.0 - y).abs() < 0.021).map(|q| q.1)
    }
}
const ME: &str = "Msh.Hotspot_icon_player";
/// Colour and light of the far ground, put together once
fn ground(a: &Around) -> Res<Image> {
    let (c, l) = (a.colour.rgba()?, a.light.rgba()?); if (c.w, c.h) != (l.w, l.h) { return Err("the picture of the city and its light have different sizes".into()); }
    let mut px = c.px; for (p, l) in px.chunks_exact_mut(4).zip(l.px.chunks_exact(4)) { let k = LIGHT[0] * l[0] as f64 / 255. + LIGHT[1] * l[1] as f64 / 255.; for v in &mut p[..3] { *v = (*v as f64 * k + LIGHT[2] * 255.).round().min(255.) as u8; } p[3] = 255; }
    Image::picture(c.w, c.h, &px, crate::gpu::RGBA8, true)
}
/// How many signs of a kind there are, for the log and the tests
pub fn count(all: &[Event], k: Kind) -> usize { all.iter().filter(|e| e.kind == k).count() }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn the_maps_texts_and_signs() {
        let Ok(game) = crate::data::need_game() else { return }; let words = crate::media::strings(&game, 0).unwrap(); let all = layers(&Book::open(&game, "SinglePlayer", "Pause").unwrap()).unwrap(); assert!(all[2].stage.page.names.contains_key(ME));
        assert_eq!(FILTERS.map(|i| words[&i].to_uppercase()), ["ALL EVENTS", "SPEED EVENTS", "CHASE EVENTS", "STUNT EVENTS", "NOT COMPLETED"]); assert_eq!(STREETS.map(|i| words[&i].to_uppercase()), ["HIDE ROADS", "SHOW ROADS"]);
    }
}
