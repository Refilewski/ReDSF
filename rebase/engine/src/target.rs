//! Tag and Trail Blazer of split screen, without the city: who scores, who holds the tag, who is in which trail.
//! Courses, cars, points and times are the game's (splitscreentaglogic.lua, splitscreentrailblazerlogic.lua), the trails as in
//! Driver.exe (0x89FC90, 0x8A0E90): 32 points behind a tail lamp, and only the first car in a trail counts.
use crate::math::*;
use std::collections::VecDeque;

pub const LIMIT: u32 = 100;
/// From the grid to GO!, as in a race
pub const COUNTDOWN: f64 = 3.;
/// Of both drivers
pub const CARS: [u32; 2] = [62, 176];
/// Nobody can take the tag so soon after it changed hands, and a touch counts so long after his last one
const SAFE: f64 = 1.5;
const TOUCH: f64 = 0.5;
/// Ours, as split screen has no Shift here: who is wrecked gets his car back after so many seconds
pub const MEND: f64 = 3.;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode { Tag, Trail }
impl Mode {
    pub fn title(self) -> &'static str { match self { Mode::Tag => "Tag", Mode::Trail => "Trail Blazer" } }
    /// The game's texts when it is over, and what to do
    pub fn result(self) -> [u32; 2] { match self { Mode::Tag => [184917, 169349], Mode::Trail => [184917, 169361] } }
    pub fn order(self) -> u32 { match self { Mode::Tag => 236583, Mode::Trail => 234338 } }
    /// The courses the game draws from (usableRouteIndicies)
    pub fn courses(self) -> &'static [usize] { match self { Mode::Tag => &[2, 1, 5], Mode::Trail => &[5, 2, 3] } }
    /// File, where both cars and the other one start, the way of that one
    pub fn names(self, n: usize) -> [String; 3] {
        match self {
            Mode::Tag => [format!("MP_Tag{n:02}"), format!("Tag_Start_{n:02}"), String::new()],
            Mode::Trail => [format!("MP_Trailblazer{n:02}"), format!("MP_Trailblazer_Spawn_{n:02}"), format!("MP_Trailblazer_Route_{n:02}")],
        }
    }
    /// The car that carries the tag, or leads
    pub fn car(self) -> u32 { match self { Mode::Tag => 203, Mode::Trail => 171 } }
    /// Seconds for a point
    pub fn every(self) -> f64 { match self { Mode::Tag => 1.5, Mode::Trail => 1. } }
    /// Its sign in the city and on the map
    pub fn signs(self) -> [i32; 2] { match self { Mode::Tag => [177, 256], Mode::Trail => [178, 255] } }
    pub fn long(self) -> Long { match self { Mode::Tag => Long::Metres(32.), Mode::Trail => Long::Seconds(2.) } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News { Go, Point(usize), /* by whom, from whom */ Took(usize, Option<usize>), Into(usize), OutOf(usize), Over(usize) }

/// What is so in this step. near: he touches who holds the tag, or is the first in a trail
#[derive(Clone, Copy, Default)]
pub struct Now { pub near: [bool; 2], pub wrecked: [bool; 2] }

pub struct Target {
    pub mode: Mode,
    pub score: [u32; 2],
    /// None: still the car of the game
    pub owner: Option<usize>,
    pub inside: [bool; 2],
    /// Below 0 before the start
    pub clock: f64,
    /// Who won, and the seconds since
    pub ended: Option<(usize, f64)>,
    /// Since the last point, the last touch that counted, and since the tag changed hands
    point: [f64; 2],
    touch: [f64; 2],
    held: f64,
}
impl Target {
    pub fn new(mode: Mode) -> Target { Target { mode, score: [0; 2], owner: None, inside: [false; 2], clock: -COUNTDOWN, ended: None, point: [0.; 2], touch: [0.; 2], held: 0. } }
    pub fn held(&self) -> bool { self.clock < 0. }
    pub fn first(&self) -> usize { (self.score[1] > self.score[0]) as usize }
    pub fn step(&mut self, now: Now, dt: f64) -> Vec<News> {
        let mut news = vec![];
        if let Some(e) = &mut self.ended { e.1 += dt; return news; }
        let was = self.clock;
        self.clock += dt;
        if self.clock < 0. { return news; }
        if was < 0. { news.push(News::Go); }
        self.held += dt;
        for t in self.point.iter_mut().chain(&mut self.touch) { *t += dt; }
        match self.mode {
            Mode::Tag => for k in 0..2 {
                if self.owner == Some(k) || now.wrecked[k] || !now.near[k] || self.touch[k] < TOUCH { continue; }
                self.touch[k] = 0.;
                if self.held <= SAFE && self.owner.is_some() { continue; }
                news.push(News::Took(k, self.owner.replace(k)));
                self.held = 0.;
                break;
            },
            Mode::Trail => for k in 0..2 {
                let inside = now.near[k] && !now.wrecked[k];
                if inside != std::mem::replace(&mut self.inside[k], inside) { news.push(if inside { News::Into(k) } else { News::OutOf(k) }); }
            },
        }
        for k in 0..2 {
            let scores = match self.mode { Mode::Tag => self.owner == Some(k) && !now.wrecked[k], Mode::Trail => self.inside[k] };
            // the clock runs on while he does not score: the first point comes at once
            if !scores || self.point[k] < self.mode.every() { continue; }
            self.point[k] = 0.;
            self.score[k] += 1;
            news.push(News::Point(k));
            if self.score[k] >= LIMIT { self.ended = Some((k, 0.)); news.push(News::Over(k)); break; }
        }
        news
    }
}

/// How long a trail is: as far, or as old
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Long { Metres(f64), Seconds(f64) }

const POINTS: usize = 32;

/// The box of a car: middle, axes, half of its size
#[derive(Clone, Copy)]
pub struct Case { pub at: V3, pub axes: [V3; 3], pub half: V3 }

/// A trail measured in metres shines only on a car that drives: from 15 mph on, whole 20 mph later (0x8A0370)
pub fn glow(speed: f64) -> f64 { ((speed - 6.7056) / 8.94).clamp(0., 1.) }
/// The two lamps of a car its trails come from, on its model
pub fn lamps(d: &crate::data::Drive) -> [V3; 2] {
    [0, 1].map(|k| d.tails.get(k).copied().unwrap_or([[-1., 1.][k] * (d.max[0] - 0.25), 0.8, d.min[2]]))
}

/// Behind one lamp, the newest place first
#[derive(Default)]
pub struct Trail { pub points: VecDeque<V3>, since: f64, /* the lamp now */ pub lamp: V3, /* who is first in it, and where: a piece and how far along it */ pub cut: Option<(usize, usize, f64)> }
impl Trail {
    pub fn clear(&mut self) { *self = Trail::default(); }
    pub fn step(&mut self, lamp: V3, long: Long, dt: f64) {
        self.lamp = lamp;
        self.since += dt;
        // a car that was put elsewhere
        if self.points.front().is_some_and(|p| len(sub(*p, lamp)) > 15.) { self.points.clear(); }
        let due = match long {
            // a step of a fast car is longer than the way between two points
            Long::Metres(m) => {
                let gap = m / POINTS as f64;
                while let Some(d) = self.points.front().map(|p| sub(lamp, *p)).filter(|d| len(*d) >= gap) {
                    self.points.push_front(add(self.points[0], norm(d), gap));
                }
                self.points.truncate(POINTS);
                self.points.is_empty()
            }
            Long::Seconds(s) => self.points.is_empty() || self.since >= s / POINTS as f64,
        };
        if !due { return; }
        self.since = 0.;
        self.points.push_front(lamp);
        self.points.truncate(POINTS);
    }
    /// From the lamp to the end
    pub fn line(&self) -> impl Iterator<Item = V3> + '_ { std::iter::once(self.lamp).chain(self.points.iter().copied()) }
    /// Who of these is the first in it
    pub fn meets(&mut self, cars: &[Case]) -> Option<usize> {
        let all: Vec<V3> = self.line().collect();
        self.cut = all.windows(2).enumerate().find_map(|(i, w)| {
            cars.iter().enumerate().filter_map(|(k, c)| Some((k, i, enters(c, w[0], w[1])?))).min_by(|a, b| a.2.total_cmp(&b.2))
        });
        self.cut.map(|c| c.0)
    }
    /// What is seen of it: it ends at the car in it
    pub fn shown(&self) -> Vec<V3> {
        let mut all: Vec<V3> = self.line().collect();
        if let Some((_, i, k)) = self.cut.filter(|c| c.1 + 1 < all.len()) {
            let end = ease(all[i], all[i + 1], k);
            all.truncate(i + 1);
            all.push(end);
        }
        all
    }
}
/// Where on the way from a to b the box begins, 0 to 1
fn enters(c: &Case, a: V3, b: V3) -> Option<f64> {
    let (mut from, mut to) = (0f64, 1f64);
    for k in 0..3 {
        let (p, d) = (dot(sub(a, c.at), c.axes[k]), dot(sub(b, a), c.axes[k]));
        if d.abs() < 1e-9 { if p.abs() > c.half[k] { return None; } continue; }
        let (u, v) = ((-c.half[k] - p) / d, (c.half[k] - p) / d);
        from = from.max(u.min(v));
        to = to.min(u.max(v));
    }
    (from <= to).then_some(from)
}
/// Do two cars touch? The boxes of the collisions never stay inside each other: a hand's width between them still counts
pub fn touch(a: &Case, b: &Case) -> bool {
    const NEAR: f64 = 0.12;
    let d = sub(b.at, a.at);
    let reach = |c: &Case, n: V3| (0..3).map(|k| c.half[k] * dot(c.axes[k], n).abs()).sum::<f64>();
    a.axes.iter().chain(&b.axes).all(|n| dot(d, *n).abs() <= reach(a, *n) + reach(b, *n) + NEAR)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f64 = 1. / 60.;
    fn begun(mode: Mode) -> Target { let mut t = Target::new(mode); while t.held() { t.step(Now::default(), DT); } t }
    fn run(t: &mut Target, s: f64, near: [bool; 2], wrecked: [bool; 2]) -> Vec<News> { (0..(s / DT).round() as usize).flat_map(|_| t.step(Now { near, wrecked }, DT)).collect() }
    #[test]
    fn the_tag_changes_hands() {
        let mut t = Target::new(Mode::Tag);
        assert!(run(&mut t, 2.9, [true; 2], [false; 2]).is_empty(), "nothing before GO!");
        let mut t = begun(Mode::Tag);
        assert_eq!(run(&mut t, 1., [false, true], [false; 2]), [News::Took(1, None)]);
        // he stays close to him: not within 1.5 s
        assert!(!run(&mut t, 0.4, [true, false], [false; 2]).iter().any(|n| matches!(n, News::Took(..))));
        assert!(run(&mut t, 1.5, [true, false], [false; 2]).contains(&News::Took(0, Some(1))));
    }
    #[test]
    fn a_point_every_second_and_a_half() {
        let mut t = begun(Mode::Tag);
        run(&mut t, 0.6, [true, false], [false; 2]);
        let was = t.score[0];
        run(&mut t, 15., [false; 2], [false; 2]);
        assert_eq!((t.score[0] - was, t.score[1]), (10, 0));
        // a wreck holds it and gets nothing, and the other one takes it from him
        let was = t.score[0];
        run(&mut t, 5., [false; 2], [true, false]);
        assert_eq!((t.score[0], t.owner), (was, Some(0)));
        run(&mut t, 0.1, [false, true], [true, false]);
        assert_eq!(t.owner, Some(1));
    }
    #[test]
    fn a_hundred_wins() {
        let mut t = begun(Mode::Trail);
        let news = run(&mut t, 101., [true, false], [false; 2]);
        assert_eq!((t.score, t.ended.unwrap().0), ([100, 0], 0));
        assert_eq!((news[0], *news.last().unwrap()), (News::Into(0), News::Over(0)));
        assert!(run(&mut t, 1., [false, true], [false; 2]).is_empty());
    }
    fn case(at: V3) -> Case { Case { at, axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], half: [1., 0.7, 2.2] } }
    #[test]
    fn how_long_a_trail_is() {
        let long = |long, v: f64| { let mut t = Trail::default(); for i in 0..600 { t.step([0., 1., i as f64 * v * DT], long, DT); } len(sub(t.lamp, *t.points.back().unwrap())) };
        assert!((long(Long::Seconds(2.), 20.) - 40.).abs() < 3.);
        assert!((long(Long::Metres(32.), 20.) - 32.).abs() < 2.);
        assert!((long(Long::Metres(32.), 5.) - 32.).abs() < 2.);
    }
    #[test]
    fn only_the_first_car_is_in_it() {
        let mut t = Trail::default();
        for i in 0..200 { t.step([0., 0.8, i as f64 * 20. * DT], Long::Seconds(2.), DT); }
        let z = t.lamp[2];
        assert_eq!(t.meets(&[case([0.5, 0.7, z - 20.]), case([0., 0.7, z - 10.])]), Some(1));
        assert!((z - t.shown().last().unwrap()[2] - 7.8).abs() < 0.01, "it ends at his front");
        assert_eq!(t.meets(&[case([0.5, 0.7, z - 20.]), case([3., 0.7, z - 10.])]), Some(0));
        assert_eq!(t.meets(&[case([2., 0.7, z - 20.]), case([0., 0.7, z - 60.])]), None);
        t.step([500., 0., 0.], Long::Seconds(2.), DT);
        assert_eq!(t.points.len(), 1, "it does not stretch over the city");
    }
    #[test]
    fn touching() {
        let a = case([0.; 3]);
        assert!(touch(&a, &case([2.1, 0., 0.])) && touch(&a, &case([0., 0., 4.45])));
        assert!(!touch(&a, &case([2.3, 0., 0.])) && !touch(&a, &case([0., 3., 0.])));
    }
}
