//! Fingers on a screen instead of a pad: a stick wherever the left thumb comes down, buttons for the right one, the rest of the screen turns the camera. In the menu a finger points, taps and scrolls.
//! Knows nothing of a window. Places and sizes are parts of the height of the screen; the buttons are counted from its right edge, so they lie the same on every shape of phone.
use crate::{controls::Action, win::Event};

#[derive(Clone, Copy, PartialEq, Debug, Default)] pub enum Mode { #[default] Menu, Drive, /* Shift: over the city */ Above }
/// x: from the right edge (below 0: from the left one), y: from the top; r: how large; name: what stands on it
pub struct Key { pub action: Action, pub x: f64, pub y: f64, pub r: f64, pub name: &'static str }
const fn key(action: Action, x: f64, y: f64, r: f64, name: &'static str) -> Key { Key { action, x, y, r, name } }
// Below them on the right the speed of the car stays free, on the left the bar of the boost
const DRIVE: [Key; 11] = [key(Action::Gas, 0.17, 0.62, 0.125, "GAS"), key(Action::Brake, 0.55, 0.80, 0.1, "BRAKE"), key(Action::Hand, 0.44, 0.56, 0.08, "HAND"), key(Action::Boost, 0.16, 0.385, 0.085, "BOOST"), key(Action::Ram, 0.37, 0.365, 0.072, "RAM"), key(Action::Shift, 0.15, 0.2, 0.075, "SHIFT"),
    key(Action::View, 0.36, 0.07, 0.052, "CAM"), key(Action::Map, 0.51, 0.07, 0.052, "MAP"), key(Action::Horn, 0.66, 0.07, 0.052, "HORN"), key(Action::Hint, 0.81, 0.07, 0.052, "HINT"), key(Action::Pause, 0.09, 0.07, 0.052, "MENU")];
// In the corner stand what the chosen car can do and its picture
const ABOVE: [Key; 6] = [key(Action::Shift, 0.61, 0.64, 0.115, "SHIFT"), key(Action::Home, 0.40, 0.37, 0.085, "BACK"), key(Action::Lower, 0.17, 0.38, 0.085, "DOWN"), key(Action::Higher, 0.17, 0.205, 0.075, "UP"), key(Action::Map, 0.51, 0.07, 0.052, "MAP"), key(Action::Pause, 0.09, 0.07, 0.052, "MENU")];
/// How far the thumb goes until the wheel is all the way round, and below what it does not count
pub const REACH: f64 = 0.13; const STILL: f64 = 0.012;
/// A finger that went further than this in the menu scrolls and does not tap; one line for every so much
const TAP: f64 = 0.03; const LINE: f64 = 0.07;

pub fn keys(m: Mode) -> &'static [Key] { match m { Mode::Menu => &[], Mode::Drive => &DRIVE, Mode::Above => &ABOVE } }
impl Key {
    /// Its middle on a screen of this size, and how large it is, in pixels
    pub fn place(&self, (w, h): (f64, f64)) -> [f64; 3] { [w - self.x * h, self.y * h, self.r * h] }
}
#[derive(Clone, Copy, PartialEq, Debug)] enum Job { Key(usize), Stick, Look, /* how far it has scrolled, does it still count as a tap */ Menu(f64, bool) }
struct Finger { id: u64, from: (f64, f64), at: (f64, f64), job: Job }
#[derive(Default)] pub struct Touch { mode: Mode, size: (f64, f64), all: Vec<Finger> }
impl Touch {
    pub fn mode(&self) -> Mode { self.mode }
    /// Once a picture. When something else begins, no finger holds anything any more
    pub fn stand(&mut self, mode: Mode, (w, h): (i32, i32)) { self.size = (w.max(1) as f64, h.max(1) as f64); if mode != self.mode { self.mode = mode; self.all.clear(); } }
    pub fn clear(&mut self) { self.all.clear(); }
    pub fn down(&mut self, id: u64, at: (f64, f64)) -> Vec<Event> {
        self.all.retain(|f| f.id != id); if self.mode == Mode::Menu { let first = self.all.is_empty(); self.all.push(Finger { id, from: at, at, job: Job::Menu(0., first) }); return if first { vec![Event::Point(at.0 as i32, at.1 as i32)] } else { vec![] }; }
        // a little beside a button still means it: the nearest one counts
        let near = keys(self.mode).iter().enumerate().map(|(i, k)| { let [x, y, r] = k.place(self.size); (i, (at.0 - x).hypot(at.1 - y) - r) }).filter(|k| k.1 < self.size.1 * 0.03).min_by(|a, b| a.1.total_cmp(&b.1));
        let job = match near { Some((i, _)) => Job::Key(i), None if at.0 < self.size.0 * 0.45 && !self.all.iter().any(|f| f.job == Job::Stick) => Job::Stick, None => Job::Look }; self.all.push(Finger { id, from: at, at, job }); vec![]
    }
    pub fn moved(&mut self, id: u64, at: (f64, f64)) -> Vec<Event> {
        let h = self.size.1; let Some(f) = self.all.iter_mut().find(|f| f.id == id) else { return vec![] }; let was = std::mem::replace(&mut f.at, at); let mut out = vec![];
        match &mut f.job {
            Job::Look => { let d = (at.0 as i32 - was.0 as i32, at.1 as i32 - was.1 as i32); if d != (0, 0) { out.push(Event::Move(d.0, d.1)); } }
            // the middle of the stick comes along when the thumb goes too far, so that the way back is short
            Job::Stick => { let d = (at.0 - f.from.0, at.1 - f.from.1); let l = d.0.hypot(d.1); let most = REACH * 1.25 * h; if l > most { let k = 1. - most / l; f.from = (f.from.0 + d.0 * k, f.from.1 + d.1 * k); } }
            Job::Menu(gone, tap) => { if (at.0 - f.from.0).hypot(at.1 - f.from.1) > TAP * h { *tap = false; } if !*tap { let n = ((at.1 - f.from.1 - *gone) / (LINE * h)).trunc(); if n != 0. { *gone += n * LINE * h; out.push(Event::Wheel(n as i32)); } } }
            Job::Key(_) => {}
        } out
    }
    /// off: the system took the finger away
    pub fn up(&mut self, id: u64, off: bool) -> Vec<Event> {
        let Some(i) = self.all.iter().position(|f| f.id == id) else { return vec![] }; let f = self.all.remove(i); let (x, y) = (f.at.0 as i32, f.at.1 as i32); if matches!(f.job, Job::Menu(_, true)) && !off { vec![Event::Point(x, y), Event::Grab(true, x, y), Event::Grab(false, x, y)] } else { vec![] }
    }
    /// Where the stick is, 0 to 1 to every side: to the right, down
    fn stick(&self) -> [f64; 2] { self.all.iter().find(|f| f.job == Job::Stick).map_or([0.; 2], |f| [f.at.0 - f.from.0, f.at.1 - f.from.1].map(|d| { let d = d / self.size.1; (d.signum() * (d.abs() - STILL).max(0.) / (REACH - STILL)).clamp(-1., 1.) })) }
    /// What is held down, and how deep
    pub fn held(&self) -> Vec<(Action, f64)> {
        let mut l: Vec<_> = self.all.iter().filter_map(|f| if let Job::Key(i) = f.job { Some((keys(self.mode)[i].action, 1.)) } else { None }).collect(); let [x, y] = self.stick();
        let mut both = |less: Action, more: Action, v: f64| if v < 0. { l.push((less, -v)); } else if v > 0. { l.push((more, v)); }; match self.mode { Mode::Drive => both(Action::Left, Action::Right, x), Mode::Above => { both(Action::AsideLeft, Action::AsideRight, x); both(Action::Ahead, Action::Back, y); } Mode::Menu => {} } l
    }
    /// The stick for drawing: its middle and where the thumb is
    pub fn thumb(&self) -> Option<[(f64, f64); 2]> { self.all.iter().find(|f| f.job == Job::Stick).map(|f| [f.from, f.at]) }
}

#[cfg(test)] mod tests {
    use super::*;
    const SIZE: (i32, i32) = (2772, 1240); fn driving() -> Touch { let mut t = Touch::default(); t.stand(Mode::Drive, SIZE); t }
    fn at(m: Mode, a: Action) -> (f64, f64) { let [x, y, _] = keys(m).iter().find(|k| k.action == a).unwrap().place((SIZE.0 as f64, SIZE.1 as f64)); (x, y) }
    #[test] fn steers_and_gives_gas_at_once() {
        let mut t = driving(); assert!(t.down(1, (500., 800.)).is_empty()); t.down(2, at(Mode::Drive, Action::Gas)); assert_eq!(t.held(), [(Action::Gas, 1.)]); t.moved(1, (700., 700.)); let l = t.held(); assert_eq!(l[1], (Action::Right, 1.));
        /* the middle came along by 20: where the thumb began is now on the left of it */ t.moved(1, (500., 800.)); assert!(matches!(t.held()[1], (Action::Left, x) if x > 0.)); t.up(1, false); t.up(2, false); assert!(t.held().is_empty());
    }
    #[test] fn a_small_step_does_not_steer() { let mut t = driving(); t.down(1, (500., 800.)); t.moved(1, (510., 800.)); assert!(t.held().is_empty()); }
    #[test] fn the_rest_of_the_screen_looks_around() { let mut t = driving(); t.down(5, (1500., 500.)); assert!(matches!(t.moved(5, (1510., 490.))[..], [Event::Move(10, -10)])); assert!(t.held().is_empty()); assert!(t.moved(9, (0.3, -0.5)).is_empty()); }
    #[test] fn taps_and_scrolls_in_the_menu() {
        let mut t = Touch::default(); t.stand(Mode::Menu, SIZE); assert!(matches!(t.down(1, (300., 400.))[..], [Event::Point(300, 400)])); t.moved(1, (305., 404.)); assert!(matches!(t.up(1, false)[..], [Event::Point(305, 404), Event::Grab(true, 305, 404), Event::Grab(false, 305, 404)]));
        t.down(1, (300., 400.)); assert!(matches!(t.moved(1, (300., 600.))[..], [Event::Wheel(2)])); assert!(t.up(1, false).is_empty()); t.down(1, (300., 400.)); assert!(t.up(1, true).is_empty());
    }
    /// No two buttons lie on each other, all of them are on the screen, also on one of 16:9
    #[test] fn buttons_have_room() { for m in [Mode::Drive, Mode::Above] { for (w, h) in [(2772., 1240.), (1280., 720.)] { let l = keys(m); for (i, a) in l.iter().enumerate() { let [x, y, r] = a.place((w, h)); assert!(x - r > w * 0.45 && x + r < w && y - r > 0. && y + r < h, "{}", a.name); for b in &l[i + 1..] { let [p, q, s] = b.place((w, h)); assert!((x - p).hypot(y - q) > r + s, "{} {}", a.name, b.name); } } } } }
    #[test] fn what_is_held_ends_with_the_mode() { let mut t = driving(); t.down(2, at(Mode::Drive, Action::Shift)); t.stand(Mode::Above, SIZE); assert!(t.held().is_empty()); assert!(t.up(2, false).is_empty()); }
}
