//! The races of split screen, as the game's own scripts judge them (ScriptsSplitScreen, read 2027-01-02): Pure Race is one
//! round over a long course, Sprint Race the best of five short ones. The gates come one after another, each driver has his own
//! next one, and the round ends when the first driver is through the last. Nothing here knows the engine.
use crate::math::*;

/// From the call for the cars to GO (countdownstate.lua: the race runs when more than 3 s have passed)
pub const COUNTDOWN: f64 = 3.;
/// A car in a race is never hurt more than this (maxAllowedDamage)
pub const HURT: f64 = 0.74;
/// How long the result of a round stays before the next one. Ours: the game's length is not measured yet
pub const PAUSE: f64 = 5.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Pure, Sprint }

/// The sets of cars (onlinemodesettings.lua). One is drawn for a race and both drive it
const ROAD: &[u32] = &[226, 135, 243, 139, 189, 225];
const MIXED: &[u32] = &[229, 182, 228, 143, 139, 133, 299];
const MIXED2: &[u32] = &[229, 182, 228, 143, 133, 299];
const MUSCLE: &[u32] = &[236, 191, 233, 175, 160, 230];
const MIXED_RALLY: &[u32] = &[217, 195, 142, 275];
const RALLY: &[u32] = &[217, 195, 142, 275, 293];
const RALLY2: &[u32] = &[217, 195, 142, 275, 292];

impl Kind {
    pub fn title(self) -> &'static str { match self { Kind::Pure => "Pure Race", Kind::Sprint => "Sprint Race" } }
    pub fn rounds(self) -> usize { match self { Kind::Pure => 1, Kind::Sprint => 5 } }
    /// So many rounds won end the race before the last round
    pub fn enough(self) -> usize { self.rounds() / 2 + 1 }
    /// The game's texts when a round is over (onlinescreendata.lua): which one, and what decided it
    pub fn result(self) -> [u32; 2] { match self { Kind::Pure => [184917, 169326], Kind::Sprint => [242342, 169346] } }
    /// The courses that the game draws from (usableRouteIndicies, the last list)
    pub fn courses(self) -> &'static [usize] {
        match self {
            Kind::Pure => &[1, 2, 3, 4, 5, 8, 9],
            Kind::Sprint => &[1, 3, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 17, 18, 19, 20, 21, 23],
        }
    }
    /// How many courses there are in the files
    pub fn most(self) -> usize { match self { Kind::Pure => 9, Kind::Sprint => 25 } }
    /// The file, the route and its start
    pub fn names(self, n: usize) -> [String; 3] {
        let (file, name) = match self { Kind::Pure => ("PureRace", "Pure Race"), Kind::Sprint => ("SprintRace", "Sprint Race") };
        [format!("MP_{file}{n:02}"), format!("{name} {n:02}"), format!("{name} Start {n:02}")]
    }
    /// The cars that course is driven with
    pub fn cars(self, n: usize) -> &'static [u32] {
        match (self, n) {
            (Kind::Pure, 1) => MIXED, (Kind::Pure, 2 | 8) => RALLY, (Kind::Pure, 3) => MIXED2, (Kind::Pure, 5) => MIXED_RALLY,
            (Kind::Sprint, _) => SPRINT[(n - 1).min(SPRINT.len() - 1)],
            _ => ROAD,
        }
    }
}
/// Of each course of Sprint Race
const SPRINT: [&[u32]; 25] = [MIXED, ROAD, ROAD, MIXED, RALLY2, RALLY, MUSCLE, ROAD, RALLY2, MIXED, RALLY2, MIXED, MIXED, ROAD, MUSCLE, MUSCLE, ROAD, MIXED_RALLY, ROAD, ROAD, MUSCLE, MIXED, ROAD, MUSCLE, ROAD];

/// Where the line lies, which way it is driven, and how wide the road is there
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gate { pub at: V3, pub heading: f64, pub wide: f64 }
impl Gate {
    /// Over the line between two moments, in either direction, not farther aside than half of the road and not less than 9 m
    pub fn through(&self, a: V3, b: V3) -> bool {
        let (s, c) = self.heading.sin_cos();
        let along = |p: V3| (p[0] - self.at[0]) * s + (p[2] - self.at[2]) * c;
        let aside = ((b[0] - self.at[0]) * c - (b[2] - self.at[2]) * s).abs();
        (along(a) < 0.) != (along(b) < 0.) && aside <= self.wide.max(18.) / 2. && (b[1] - self.at[1]).abs() < 12.
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Runner { pub passed: usize, pub won: usize, was: Option<V3> }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News { Go, Gate(usize), Round(usize), Over(usize) }

pub struct Race {
    pub kind: Kind,
    pub gates: Vec<Gate>,
    pub runners: [Runner; 2],
    /// Counted from 1
    pub round: usize,
    /// Seconds since GO; before it negative
    pub clock: f64,
    /// Who won the round, and for how long that is known
    pub ended: Option<(usize, f64)>,
    /// Gates of both in the rounds that are over
    pub past: Vec<[usize; 2]>,
}
impl Race {
    pub fn new(kind: Kind, gates: Vec<Gate>) -> Self {
        Race { kind, gates, runners: Default::default(), round: 1, clock: -COUNTDOWN, ended: None, past: vec![] }
    }
    pub fn held(&self) -> bool { self.clock < 0. || self.ended.is_some() }
    pub fn over(&self) -> bool {
        self.ended.is_some_and(|(k, _)| self.round >= self.kind.rounds() || self.runners[k].won >= self.kind.enough())
    }
    /// The next gate of a driver
    pub fn next(&self, k: usize) -> Option<usize> { Some(self.runners[k].passed).filter(|n| *n < self.gates.len()) }
    /// Who leads: more gates, and with as many, nearer to the next one
    pub fn first(&self, at: [V3; 2]) -> usize {
        if let Some((k, _)) = self.ended { return k; }
        let [a, b] = self.runners.map(|r| r.passed);
        if a != b { return (b > a) as usize; }
        let far = |p: V3| self.gates.get(a).map_or(0., |g| len(sub(g.at, p)));
        (far(at[1]) < far(at[0])) as usize
    }
    pub fn step(&mut self, at: [V3; 2], dt: f64) -> Vec<News> {
        let mut news = vec![];
        if let Some((_, t)) = &mut self.ended { *t += dt; return news; }
        let before = self.clock;
        self.clock += dt;
        if before < 0. && self.clock >= 0. { news.push(News::Go); }
        // both in the same step: the one who leads was there first
        let first = self.first(at);
        for k in [first, 1 - first] {
            let was = self.runners[k].was.replace(at[k]);
            if self.clock < 0. || self.ended.is_some() { continue; }
            let (Some(a), Some(g)) = (was, self.gates.get(self.runners[k].passed)) else { continue };
            if !g.through(a, at[k]) { continue; }
            self.runners[k].passed += 1;
            news.push(News::Gate(k));
            if self.runners[k].passed == self.gates.len() {
                self.runners[k].won += 1;
                self.ended = Some((k, 0.));
                self.past.push(self.runners.map(|r| r.passed));
                news.push(if self.over() { News::Over(k) } else { News::Round(k) });
            }
        }
        news
    }
    /// What the last page shows of each, 0 to 100: the part of the course, or of the gates of his three best rounds (missionCompleteData)
    pub fn scores(&self) -> [f64; 2] {
        let best = self.kind.enough();
        [0, 1].map(|k| {
            let mut all: Vec<usize> = self.past.iter().map(|p| p[k]).collect();
            all.sort_by(|a, b| b.cmp(a));
            100. * all.iter().take(best).sum::<usize>() as f64 / (best * self.gates.len()).max(1) as f64
        })
    }
    /// The next round, on another course
    pub fn again(&mut self, gates: Vec<Gate>) {
        for r in &mut self.runners { (r.passed, r.was) = (0, None); }
        (self.gates, self.round, self.clock, self.ended) = (gates, self.round + 1, -COUNTDOWN, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn course() -> Vec<Gate> { (1..=3).map(|i| Gate { at: [0., 0., 50. * i as f64], heading: 0., wide: 10. }).collect() }
    /// Drives both straight on, at so many metres in a step, until something ends
    fn drive(r: &mut Race, fast: [f64; 2], aside: [f64; 2]) -> Vec<News> {
        let (mut z, mut all) = ([0.; 2], vec![]);
        for _ in 0..4000 {
            if !r.held() { for k in 0..2 { z[k] += fast[k]; } }
            all.extend(r.step([0, 1].map(|k| [aside[k], 0., z[k]]), 0.01));
            if r.ended.is_some() { break; }
        }
        all
    }
    #[test]
    fn the_first_through_the_last_gate_wins() {
        let mut r = Race::new(Kind::Pure, course());
        assert!(r.held());
        let all = drive(&mut r, [0.2, 0.3], [0.; 2]);
        assert_eq!(all[0], News::Go);
        assert_eq!(all.last(), Some(&News::Over(1)));
        assert_eq!(r.runners.map(|r| r.passed), [2, 3]);
        assert!(r.held() && r.over());
    }
    #[test]
    fn a_gate_beside_the_road_does_not_count() {
        let mut r = Race::new(Kind::Pure, course());
        drive(&mut r, [0.3, 0.2], [9.5, 8.5]);
        assert_eq!((r.runners[0].passed, r.ended.map(|e| e.0)), (0, Some(1)));
        // the second gate counts only after the first
        let mut r = Race::new(Kind::Pure, course());
        r.clock = 0.;
        r.step([[0., 0., 90.], [0.; 3]], 0.01);
        r.step([[0., 0., 110.], [0.; 3]], 0.01);
        assert_eq!(r.runners[0].passed, 0);
    }
    #[test]
    fn nothing_counts_before_go() {
        let mut r = Race::new(Kind::Pure, course());
        r.step([[0., 0., 40.], [0.; 3]], 0.01);
        r.step([[0., 0., 60.], [0.; 3]], 0.01);
        assert_eq!(r.runners[0].passed, 0);
    }
    #[test]
    fn three_rounds_won_end_a_sprint() {
        let mut r = Race::new(Kind::Sprint, course());
        for n in 1..=3 {
            assert_eq!(r.round, n);
            let end = drive(&mut r, [0.3, 0.2], [0.; 2]).pop();
            assert_eq!(end, Some(if n < 3 { News::Round(0) } else { News::Over(0) }));
            if n < 3 { r.again(course()); }
        }
        assert_eq!(r.scores().map(f64::round), [100., 67.]);
        // won in turns: the fifth decides
        let mut r = Race::new(Kind::Sprint, course());
        for n in 0..5 { drive(&mut r, if n % 2 == 0 { [0.3, 0.2] } else { [0.2, 0.3] }, [0.; 2]); assert_eq!(r.over(), n == 4); if n < 4 { r.again(course()); } }
    }
    #[test]
    fn who_leads() {
        let mut r = Race::new(Kind::Pure, course());
        assert_eq!(r.first([[0., 0., 10.], [0., 0., 20.]]), 1);
        r.runners[0].passed = 1;
        assert_eq!(r.first([[0., 0., 10.], [0., 0., 20.]]), 0);
    }
}
