//! What has to be done now, in the look of the Modern menu: the board of an activity or a chase at the left edge, where the
//! game has its own panels, the countdown, one line under the round map, and the card of the end. What it says: playing/board.rs.
//! Dares have the game's own panel (hud/dare.rs).
use super::*;

/// At the left edge: what it is, the clock, how much of it is done, what it brings
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Board {
    pub title: String,
    pub text: String,
    pub left: Option<f64>,
    /// so many of so many
    pub count: Option<(usize, usize)>,
    /// how full the bar is, 0 to 1, and whether that is bad
    pub bar: Option<(f64, bool)>,
    pub pays: Option<u32>,
    /// under the game's panel of a dare
    pub low: bool,
}
/// The card in the middle: won or lost, why, and the two keys
#[derive(Clone, Default, Debug, PartialEq)]
pub struct End {
    pub won: bool,
    pub title: String,
    pub text: String,
    pub pays: u32,
    pub keys: [(String, String); 2],
}
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Duty {
    pub board: Option<Board>,
    /// seconds until it begins
    pub starts: Option<f64>,
    /// a key, or nothing, and what it is for
    pub word: Option<(String, String)>,
    pub end: Option<End>,
}
/// What is shown, and for how long the board, the line and the card have been there
#[derive(Default)]
pub struct Shown {
    pub now: Duty,
    ages: [f64; 3],
}
impl Shown {
    pub fn step(&mut self, now: Duty, dt: f64) {
        let was = [self.now.board.is_some(), self.now.word == now.word, self.now.end.is_some()];
        let there = [now.board.is_some(), now.word.is_some(), now.end.is_some()];
        for (i, age) in self.ages.iter_mut().enumerate() {
            *age = if was[i] && there[i] { *age + dt } else { 0. };
        }
        self.now = now;
    }
    /// 0 to 1, quick at first
    fn come(&self, i: usize) -> f64 {
        1. - (1. - (self.ages[i] / 0.22).min(1.)).powi(3)
    }
}

const DARK: [f32; 4] = [0.02, 0.022, 0.03, 0.72];
const BLUE: [f32; 4] = [0.16, 0.62, 0.86, 1.];
const BAD: [f32; 4] = [0.93, 0.24, 0.16, 1.];
/// From here on the clock is red
const HURRY: f64 = 10.;
/// The last second of the four says GO
fn called(left: f64) -> Option<u32> {
    (left > 0.).then(|| (left.ceil() as u32).clamp(1, 4) - 1)
}
/// 1:04.3
fn clock(left: f64) -> String {
    let t = (left.max(0.) * 10.).round() as u64;
    format!("{}:{:02}.{}", t / 600, t / 10 % 60, t % 10)
}

impl Pen<'_> {
    fn board(&self, b: &Board, come: f64) {
        let rows = b.left.is_some() || b.count.is_some();
        let high = 44. + if rows { 40. } else { 0. } + if b.text.is_empty() { 0. } else { 22. } + if b.bar.is_some() { 18. } else { 0. } + if b.pays.is_some() { 26. } else { 0. };
        let (off, y, a) = (-60. * (1. - come), if b.low { 318. } else { 92. }, come as f32);
        let (x, to) = (LEFT + off, 330. + off);
        let dim = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * a];
        self.slab(-40. + off, y, 384., high, high / 12., dim(DARK));
        self.slab(344. + off, y, 4., high, high / 12., dim(GOLD));
        let title = say(&b.title).to_uppercase();
        self.text(&title, x, y + 28., 17., to - x - 10., dim(GOLD));
        let mut at = y + 38.;
        if rows {
            if let Some(t) = b.left {
                self.text(&clock(t), x, at + 29., 26., 150., dim(if t <= HURRY { BAD } else { white(1.) }));
            }
            if let Some((n, of)) = b.count {
                let t = format!("{n} / {of}");
                self.text(&t, to - 10. - self.wide(&t, 20.).min(130.), at + 29., 20., 130., dim(white(0.95)));
            }
            at += 40.;
        }
        if !b.text.is_empty() {
            self.text(&say(&b.text), x, at + 15., 13., to - x - 10., dim(white(0.85)));
            at += 22.;
        }
        if let Some((much, bad)) = b.bar {
            let long = to - x - 10.;
            self.slab(x, at + 5., long, 6., 1.5, dim(white(0.18)));
            self.slab(x, at + 5., long * much.clamp(0., 1.), 6., 1.5, dim(if bad { BAD } else { GOLD }));
            at += 18.;
        }
        if let Some(n) = b.pays {
            self.text(&format!("+ {} WP", dsf::progress::commas(n)), x, at + 17., 16., 200., dim(BLUE));
        }
    }
    /// Under the round map
    fn word(&self, (key, text): &(String, String), come: f64) {
        let (text, a, mid) = (say(text), come as f32, self.screen[0] as f64 / self.k / 2.);
        let plate = if key.is_empty() { 0. } else { self.wide(&say(key), 9.).max(18.) + 22. };
        let wide = self.wide(&text, 20.).min(900.);
        let x = mid - (plate + wide) / 2.;
        self.slab(x - 22., 176., plate + wide + 44., 38., 6., [DARK[0], DARK[1], DARK[2], DARK[3] * a]);
        self.slab(x - 26., 176., 4., 38., 6., [GOLD[0], GOLD[1], GOLD[2], a]);
        if plate > 0. {
            self.plate(key, x + plate / 2. - 5., 195., 27., a);
        }
        self.text(&text, x + plate, 205., 20., wide + 0.01, white(0.95 * a));
    }
    fn starts(&self, left: f64) {
        let Some(n) = called(left) else { return };
        let text = if n == 0 { "GO".to_string() } else { n.to_string() };
        // large when it comes, and it fades before the next one
        let part = left.ceil() - left;
        let (tall, a) = (96. + 40. * (1. - part).powi(4), (4. * (1. - part)).min(1.) as f32);
        let (mid, base) = (self.screen[0] as f64 / self.k / 2., 330. + tall / 2.);
        let x = mid - self.wide(&text, tall) / 2.;
        let p = self.tilted(mid);
        p.text(&text, x + 3., base + 3., tall, 1e4, [0., 0., 0., 0.55 * a]);
        p.text(&text, x, base, tall, 1e4, if n == 0 { [GOLD[0], GOLD[1], GOLD[2], a] } else { white(a) });
    }
    fn end(&self, e: &End, come: f64) {
        let a = come as f32;
        let dim = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * a];
        let mid = self.screen[0] as f64 / self.k / 2.;
        let (w, h) = (620., 190. + if e.pays > 0 { 34. } else { 0. });
        let (x, y) = (mid - w / 2. - 40. * (1. - come), 250.);
        self.slab(x, y, w, h, h / 12., dim([DARK[0], DARK[1], DARK[2], 0.86]));
        let mark = if e.won { GOLD } else { BAD };
        self.slab(x - 8., y, 5., h, h / 12., dim(mark));
        let from = x + 40.;
        let title = say(&e.title).to_uppercase();
        let t = self.tilted(from);
        t.text(&title, from, y + 66., 34., w - 90., dim(white(1.)));
        t.slab(from, y + 78., self.wide(&title, 34.).min(w - 90.), 4., 2., dim(mark));
        t.slab(from, y + 85., self.wide(&title, 34.).min(w - 90.) - 4., 2., 1., dim(mark));
        self.text(&say(&e.text), from, y + 118., 16., w - 80., dim(white(0.88)));
        let mut low = y + 130.;
        if e.pays > 0 {
            self.text(&format!("+ {} WP", dsf::progress::commas(e.pays)), from, low + 22., 20., 300., dim(BLUE));
            low += 34.;
        }
        let mut at = from;
        for (key, what) in &e.keys {
            let (what, wide) = (say(what), self.wide(&say(key), 9.).max(18.) + 16.);
            self.plate(key, at + wide / 2., low + 27., 27., a);
            self.text(&what, at + wide + 8., low + 33., 15., 210., dim(white(0.95)));
            at += wide + 36. + self.wide(&what, 15.).min(210.);
        }
    }
}
impl Menu {
    /// open: nothing large, like the unfolded map, covers the screen
    pub fn draw_duty(&self, letters: &Font, size: (i32, i32), open: bool) {
        let (p, d) = (self.pen(letters, size), &self.duty.now);
        if let Some(b) = d.board.as_ref().filter(|_| open && d.end.is_none()) {
            p.board(b, self.duty.come(0));
        }
        if let Some(w) = d.word.as_ref().filter(|_| open && d.end.is_none()) {
            p.word(w, self.duty.come(1));
        }
        if let Some(t) = d.starts.filter(|_| open) {
            p.starts(t);
        }
        if let Some(e) = &d.end {
            p.end(e, self.duty.come(2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_countdown_and_the_clock() {
        assert_eq!([4., 3.01, 3., 2., 1., 0.2, 0.].map(called), [Some(3), Some(3), Some(2), Some(1), Some(0), Some(0), None]);
        assert_eq!([0., 9.96, 64.32, 125.].map(clock), ["0:00.0", "0:10.0", "1:04.3", "2:05.0"]);
    }
    #[test]
    fn a_new_line_comes_in_anew_and_the_board_stays() {
        let mut s = Shown::default();
        let duty = |w: &str| Duty { board: Some(Board::default()), word: Some((String::new(), w.into())), ..Default::default() };
        for _ in 0..30 { s.step(duty("one"), 1. / 60.); }
        assert!(s.come(0) == 1. && s.come(1) == 1. && s.come(2) == 0.);
        s.step(duty("two"), 1. / 60.);
        assert!(s.come(0) == 1. && s.come(1) == 0.);
        s.step(Duty::default(), 1. / 60.);
        assert_eq!(s.come(0), 0.);
    }
}
