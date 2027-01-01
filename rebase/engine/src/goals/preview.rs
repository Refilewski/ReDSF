//! What the game shows between the key and the start of a dare (feedbacksystempreviewscreen.lua, showIntroCamera): black, the car at the dare's place,
//! the camera of its preview, the panel with its words, and the question whether to begin. In Shift the same panel stands above the city beside a dare.
use super::*;
use dsf::{hud::preview::{Card, Pick}, missions::places, win::key};

/// fadeTime, the black before the picture comes, when the buttons come after the panel, how long the panel has to go, and when the button comes in Shift
const FADE: f64 = 0.5; const BLACK: f64 = 0.25; const ASKS: f64 = 1.5; const GOES: f64 = 0.5; const ABOVE: f64 = 1.;

#[derive(Clone, Copy, PartialEq, Debug)] enum Phase { Out, Black, Shown, Goes, Close }
/// What is to be done when a phase ends
#[derive(Clone, Copy, PartialEq, Debug)] enum Do { There, Panel, Hide, End }
/// The clock of it, without the game. no: the lower button is chosen; taken: what was answered
#[derive(Clone, Copy, PartialEq, Debug)] struct Clock { phase: Phase, t: f64, no: bool, taken: Option<bool> }
impl Clock {
    fn new() -> Self { Self { phase: Phase::Out, t: 0., no: false, taken: None } }
    fn step(&mut self, dt: f64) -> Option<Do> {
        self.t += dt;
        let (long, next, what) = match self.phase {
            Phase::Out => (FADE, Phase::Black, Do::There), Phase::Black => (BLACK, Phase::Shown, Do::Panel),
            Phase::Shown => { self.taken?; (0., Phase::Goes, Do::Hide) }
            Phase::Goes => { if self.t >= GOES { (self.phase, self.t) = (Phase::Close, self.t - GOES); } return None; }
            Phase::Close => (FADE, Phase::Close, Do::End),
        };
        (self.t >= long).then(|| { self.t = if self.phase == Phase::Shown { 0. } else { self.t - long }; self.phase = next; what })
    }
    fn asks(&self) -> bool { self.phase == Phase::Shown && self.t >= ASKS && self.taken.is_none() }
    /// 0 to 1: how black the picture is
    fn dark(&self) -> f64 { match self.phase { Phase::Out | Phase::Close => (self.t / FADE).min(1.), Phase::Black => 1., Phase::Shown => (1. - self.t / FADE).max(0.), Phase::Goes => 0. } }
    /// true: something has changed that is to be heard
    fn key(&mut self, k: u16) -> Option<u32> {
        if !self.asks() { return None; }
        match k {
            key::UP | key::W if self.no => { self.no = false; Some(sound::MOVE) } key::DOWN | key::S if !self.no => { self.no = true; Some(sound::MOVE) }
            key::ENTER | key::ENTER2 | key::SPACE => { self.taken = Some(!self.no); Some(sound::SELECT) } key::ESC | key::BACK => { self.taken = Some(false); Some(sound::SELECT) } _ => None
        }
    }
}
pub struct Preview { dare: u32, /* the one that ran until now */ busy: Option<u32>, clock: Clock, /* the camera the player drove with, and was the player above */ camera: usize, above: Option<V3> }

impl Game {
    /// Is it there now: nobody drives, no instruments
    pub fn previews(&self) -> bool { self.goals.preview.is_some() }
    /// The car stands at the dare's place and waits
    pub fn waits(&self) -> bool { self.goals.preview.as_ref().is_some_and(|p| p.clock.phase != Phase::Out) }
    pub fn preview(&mut self, dare: u32) {
        let busy = self.dare_now(); let above = self.above.as_ref().map(|a| a.shift.spot);
        self.goals.preview = Some(Preview { dare, busy, clock: Clock::new(), camera: self.camera, above });
    }
    /// For a picture: the preview of a dare, or only the car beside it, for Shift
    pub fn pose_preview(&mut self, dare: u32, aloft: bool) -> Result<(), String> {
        self.open_dares()?; if !aloft { self.preview(dare); return Ok(()); }
        let d = self.playing.dares.iter().find(|d| d.0.id == dare).ok_or("no such dare")?.0.clone(); self.put(d.at, d.heading.to_degrees())
    }
    /// false: there is none, the key is for the game
    pub fn preview_key(&mut self, k: u16) -> bool {
        let Some(p) = &mut self.goals.preview else { return false };
        if let Some(e) = p.clock.key(dsf::controls::in_menu(k).unwrap_or(k)) { self.play(e); } true
    }
    /// 0 to 1, with the light that comes back after it
    pub(super) fn preview_dark(&self) -> f64 { self.goals.preview.as_ref().map_or(self.goals.light / FADE, |p| p.clock.dark()) }
    /// Once a picture
    pub fn preview_time(&mut self, dt: f64) -> Result<(), String> {
        self.goals.light = (self.goals.light - dt).max(0.);
        let Some(p) = &mut self.goals.preview else { return Ok(()) }; let (dare, busy, camera, above) = (p.dare, p.busy, p.camera, p.above);
        match p.clock.step(dt) {
            None => {}
            Some(Do::There) => {
                let Some(d) = self.playing.dares.iter().find(|d| d.0.id == dare).map(|d| d.0.clone()) else { self.goals.preview = None; return Ok(()) };
                self.stop_mission(); self.put(d.at, d.heading.to_degrees())?; self.camera = 0; if len(sub(d.from, d.at)) > 100. { self.city.settle(d.from, 300.)?; } // some look at the place where it is decided
                // the angle of the game is that of the width of a picture of 16:9, as in its scenes (cutscene.rs)
                self.view = Some((d.from, d.look, 2. * ((d.wide / 2.).tan() * 9. / 16.).atan().to_degrees())); self.screen.cut();
            }
            Some(Do::Panel) => self.play(sound::PREVIEW[0]), Some(Do::Hide) => self.play(sound::PREVIEW[1]),
            Some(Do::End) => {
                let yes = p.clock.taken == Some(true); self.goals.preview = None; self.view = None; self.camera = camera; self.goals.light = FADE; self.screen.cut();
                if let Some(id) = if yes { Some(dare) } else { busy } { if let Err(e) = self.start_dare(id) { self.toast = (e, 4.); } }
                if let (false, Some(spot)) = (yes, above) { self.rise()?; if let Some(a) = &mut self.above { a.shift.garage_exit(spot, 0.); } self.hub_at(Some(spot)); }
            }
        }
        Ok(())
    }
    /// What the panel says now. aloft: the dare beside which the player stands in Shift
    pub(super) fn preview_card(&mut self, aloft: Option<u32>, dt: f64) -> Option<Card> {
        let (id, pick) = match (&self.goals.preview, aloft) {
            (Some(p), _) => match p.clock.phase { Phase::Shown => (p.dare, if let Some(y) = p.clock.taken { Pick::Taken(!y) } else if p.clock.asks() { Pick::Two(p.clock.no) } else { Pick::None }), _ => { self.goals.aloft = None; return None } },
            (None, Some(id)) => { let t = match self.goals.aloft { Some((i, t)) if i == id => t + dt, _ => 0. }; self.goals.aloft = Some((id, t)); (id, if t >= ABOVE { Pick::One } else { Pick::None }) }
            _ => { self.goals.aloft = None; return None }
        };
        let (d, text) = self.playing.dares.iter().find(|d| d.0.id == id)?;
        let (key, yes) = if self.goals.preview.is_some() { (self.controls.accept(), YES) } else { (self.controls.name(Action::Hint), places::LOOK) };
        let warns = self.goals.preview.as_ref().is_some_and(|p| p.busy.is_some());
        Some(Card { id, kind: places::called(&d.kind)?, text: text.clone(), icon: d.icon.clone(), pays: d.pays, warns, pick, yes, no: NO, key })
    }
}
/// The words of the two buttons (setPreviewButtons)
const YES: u32 = 242358; const NO: u32 = 216901;

#[cfg(test)] mod tests {
    use super::*;
    fn run(c: &mut Clock, seconds: f64) -> Vec<Do> { (0..(seconds * 60.).round() as usize).filter_map(|_| c.step(1. / 60.)).collect() }
    #[test] fn it_goes_black_asks_and_begins() {
        let mut c = Clock::new(); assert_eq!(c.key(key::ENTER), None, "too early"); assert_eq!(run(&mut c, 0.52), [Do::There]); assert_eq!(c.dark(), 1.); assert_eq!(run(&mut c, 0.25), [Do::Panel]);
        assert!(c.dark() > 0.9); run(&mut c, 0.5); assert_eq!(c.dark(), 0.); assert!(!c.asks() && c.key(key::ENTER).is_none(), "the buttons come later"); run(&mut c, 1.1); assert!(c.asks());
        assert_eq!(c.key(key::UP), None); assert_eq!(c.key(key::DOWN), Some(sound::MOVE)); assert_eq!(c.key(key::UP), Some(sound::MOVE)); assert_eq!(c.key(key::ENTER), Some(sound::SELECT)); assert_eq!((c.taken, c.key(key::ESC)), (Some(true), None));
        assert_eq!(run(&mut c, 0.1), [Do::Hide]); assert_eq!(c.dark(), 0.); assert_eq!(run(&mut c, 0.8), []); assert!(c.dark() > 0.5); assert_eq!(run(&mut c, 0.3)[0], Do::End);
    }
    #[test] fn the_lower_button_and_esc_mean_no() {
        for keys in [&[key::DOWN, key::ENTER][..], &[key::ESC], &[key::BACK]] { let mut c = Clock::new(); run(&mut c, 3.); for k in keys { c.key(*k); } assert_eq!(c.taken, Some(false)); }
        let mut c = Clock::new(); assert!(run(&mut c, 60.).len() == 2 && c.asks(), "it waits");
    }
}
