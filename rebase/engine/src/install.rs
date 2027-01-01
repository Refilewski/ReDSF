//! The questions of the very first start, on the screen of the installation (`menu::Splash`): an answer or two, Continue, a few more, Install. The city is read behind them from the first second.
//! Nothing here draws or knows the window: what is where, what a click or a key does, what was answered.
use dsf::{lang::{self, say}, win::key};

/// A question: what it says, its answers. More answers than fit beside each other are turned through one by one
pub struct Ask { pub what: &'static str, pub answers: &'static [&'static str] }
pub const LANGUAGE: usize = 0; pub const MENU: usize = 1; pub const PICTURE: usize = 2; pub const QUALITY: usize = 3; pub const SCREEN: usize = 4; pub const FILMS: usize = 5;
pub const ALL: [Ask; 6] = [Ask { what: "Language", answers: &[] }, Ask { what: "Menu", answers: &["Modern", "Original"] }, Ask { what: "Graphics", answers: &["Modern", "Console", "Original"] },
    Ask { what: "Quality", answers: &["By itself", "Low", "Medium", "High"] }, Ask { what: "Screen", answers: &["Full screen", "Window"] }, Ask { what: "Films and pictures", answers: &["Sharper", "As in the game"] }];
/// Which questions stand on which page
const PAGES: [std::ops::Range<usize>; 2] = [0..3, 3..6];
/// What can be met with the mouse: an answer of a question, the next or the last answer of one that is turned through, the buttons below
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Spot { Answer(usize, usize), Turn(usize, bool), Back, On }
/// In units of a screen 720 high: where the names of the questions end, where their answers begin and end, the first row, from row to row, how high a row is
pub const NAMES: f64 = 250.; const FROM: f64 = 264.; const TO: f64 = 600.; const TOP: f64 = 282.; const EACH: f64 = 38.; pub const TALL: f64 = 30.; const GAP: f64 = 6.;

#[derive(Clone, Debug)] pub struct Setup { pub page: usize, /* the question the keys change; behind the last one the button */ pub at: usize, pub given: [usize; 6], pub under: Option<Spot>, pub done: bool, /* seconds since this page came, for its way in */ pub age: f64, /* the left button of the mouse was down */ down: bool }
impl Setup {
    pub fn new(original: bool) -> Setup { Setup { page: 0, at: PAGES[0].start, given: [lang::now(), original as usize, 0, 0, 0, 0], under: None, done: false, age: 0., down: false } }
    pub fn asks(&self) -> std::ops::Range<usize> { PAGES[self.page].clone() }
    pub fn answer(i: usize, j: usize) -> String { if i == LANGUAGE { lang::ALL[j].1.into() } else { say(ALL[i].answers[j]) } }
    fn many(i: usize) -> usize { if i == LANGUAGE { lang::ALL.len() } else { ALL[i].answers.len() } }
    /// What the button on the right says
    pub fn on(&self) -> &'static str { if self.page + 1 == PAGES.len() { "Install" } else { "Continue" } }
    pub fn row(&self, i: usize) -> f64 { TOP + (i - PAGES[self.page].start) as f64 * EACH }
    /// Everything that can be met, with its place: x, y, width, height
    pub fn spots(&self) -> Vec<(Spot, [f64; 4])> {
        let mut out = vec![]; for i in self.asks() { let y = self.row(i); if i == LANGUAGE { out.push((Spot::Turn(i, false), [FROM, y, 40., TALL])); out.push((Spot::Turn(i, true), [TO - 40., y, 40., TALL])); } else { let n = Self::many(i); let w = (TO - FROM - GAP * (n as f64 - 1.)) / n as f64; out.extend((0..n).map(|j| (Spot::Answer(i, j), [FROM + j as f64 * (w + GAP), y, w, TALL]))); } }
        let y = TOP + 3. * EACH + 14.; if self.page > 0 { out.push((Spot::Back, [FROM, y, 120., TALL + 4.])); } out.push((Spot::On, [TO - 170., y, 170., TALL + 4.])); out
    }
    /// x, y: in the same units
    pub fn hit(&self, x: f64, y: f64) -> Option<Spot> { self.spots().into_iter().find(|(_, [a, b, w, h])| x >= *a && x < a + w && y >= *b && y < b + h).map(|s| s.0) }
    /// The mouse as it is now. down: its left button
    pub fn mouse(&mut self, x: f64, y: f64, down: bool) { self.under = self.hit(x, y); let click = down && !self.down; self.down = down; if click { self.click(x, y); } }
    pub fn click(&mut self, x: f64, y: f64) { if let (Some(s), false) = (self.hit(x, y), self.done) { self.take(s); } }
    fn take(&mut self, s: Spot) { match s { Spot::Answer(i, j) => { (self.at, self.given[i]) = (i, j); } Spot::Turn(i, on) => { self.at = i; self.turn(i, on); } Spot::Back => self.go(self.page.saturating_sub(1)), Spot::On => if self.page + 1 == PAGES.len() { self.done = true; } else { self.go(self.page + 1); } } if matches!(s, Spot::Answer(LANGUAGE, _) | Spot::Turn(LANGUAGE, _)) { lang::set(self.given[LANGUAGE]); } }
    fn turn(&mut self, i: usize, on: bool) { let n = Self::many(i); self.given[i] = (self.given[i] + if on { 1 } else { n - 1 }) % n; }
    fn go(&mut self, page: usize) { if page != self.page { (self.page, self.at, self.age, self.under) = (page, PAGES[page].start, 0., None); } }
    /// The keys of the menu: up and down choose the question, left and right its answer, Enter goes on, Esc back
    pub fn key(&mut self, k: u16) {
        if self.done { return; } let r = self.asks(); match k {
            key::UP => self.at = if self.at > r.start { self.at - 1 } else { r.end }, key::DOWN => self.at = if self.at < r.end { self.at + 1 } else { r.start },
            key::LEFT | key::RIGHT if r.contains(&self.at) => self.take(if self.at == LANGUAGE { Spot::Turn(self.at, k == key::RIGHT) } else { let (n, g) = (Self::many(self.at), self.given[self.at]); Spot::Answer(self.at, if k == key::RIGHT { (g + 1).min(n - 1) } else { g.saturating_sub(1) }) }),
            key::ENTER => self.take(Spot::On), key::ESC => self.take(Spot::Back), _ => {} }
    }
}
#[cfg(test)] mod tests {
    use super::*;
    /// Every answer and button is met where it stands, none lies over another, and all of them leave the bar below free
    #[test] fn everything_is_met_where_it_stands() {
        let mut s = Setup::new(false); for page in 0..PAGES.len() { s.go(page); let all = s.spots(); for (i, (spot, [x, y, w, h])) in all.iter().enumerate() { assert!(*x >= NAMES && x + w <= TO + 1e-9 && y + h < 470.); assert_eq!(s.hit(x + w / 2., y + h / 2.), Some(*spot)); for (_, [a, b, c, d]) in &all[i + 1..] { assert!(x + w <= a + 1e-9 || a + c <= x + 1e-9 || y + h <= *b || b + d <= *y); } } assert_eq!(s.hit(900., 300.), None); }
    }
    /// With the keys alone, and with the mouse alone; a button that is held counts once
    #[test] fn answered_by_keys_and_by_the_mouse() {
        let mut s = Setup::new(true); assert_eq!(s.given[MENU], 1); for k in [key::DOWN, key::LEFT, key::LEFT, key::DOWN, key::RIGHT, key::RIGHT, key::RIGHT] { s.key(k); } assert_eq!((s.given[MENU], s.given[PICTURE]), (0, 2)); s.key(key::ENTER); assert!(s.page == 1 && !s.done); s.key(key::ESC); assert_eq!(s.page, 0); s.key(key::ENTER); s.key(key::UP); s.key(key::RIGHT); s.key(key::ENTER); assert!(s.done); let was = s.given; s.key(key::ESC); s.key(key::LEFT); assert!(s.done && s.given == was);
        let mut s = Setup::new(true); let at = |s: &Setup, q: Spot| { let [x, y, w, h] = s.spots().into_iter().find(|p| p.0 == q).unwrap().1; (x + w / 2., y + h / 2.) }; let p = at(&s, Spot::Answer(PICTURE, 1)); s.mouse(p.0, p.1, false); assert_eq!((s.under, s.given[PICTURE]), (Some(Spot::Answer(PICTURE, 1)), 0)); s.mouse(p.0, p.1, true); assert_eq!(s.given[PICTURE], 1);
        let p = at(&s, Spot::On); for _ in 0..5 { s.mouse(p.0, p.1, true); } assert_eq!(s.page, 0, "pressed elsewhere"); s.mouse(p.0, p.1, false); for _ in 0..5 { s.mouse(p.0, p.1, true); } assert!(s.page == 1 && !s.done); s.mouse(p.0, p.1, false); s.mouse(p.0, p.1, true); assert!(s.done);
    }
}
