//! Survival of split screen, as the game's own scripts judge it (ScriptsSplitScreen and the "SS Survival" tasks, read 2027-01-02):
//! both drivers flee from the police together, over ten stages of one course. A gate that one of them passes counts for both.
//! At the last gate of a stage both get another car, the police get faster ones, and who was wrecked is back in it.
//! It ends when both are wrecked, or after the tenth stage. Nothing here knows the engine.
use crate::{math::*, race::Gate, smoke::Random};

pub const COURSES: usize = 3;
pub const LEVELS: usize = 10;
/// From the call for the cars to GO, as in the races
pub const COUNTDOWN: f64 = crate::race::COUNTDOWN;
/// A police car further than this from the one it is after is replaced (maxChaserDistance)
pub const FAR: f64 = 200.;
/// Who is further than this from the last gate of a stage gets the new car at the next start (respawnDistanceFromGate)
pub const NEAR: f64 = 110.;
/// How much of a blow counts, for the drivers and for the police, by stage (survivalAI)
pub const TOUGH: [f64; LEVELS] = [0.8, 0.85, 0.9, 1., 1., 1., 1., 1.1, 1.25, 1.5];
pub const WEAK: [f64; LEVELS] = [2., 1.8, 1.6, 1.4, 1.2, 1., 0.9, 0.8, 0.7, 0.6];

/// The two cars of the first stage; later both drive the same one
pub const FIRST: [u32; 2] = [62, 192];
const CARS: [[u32; LEVELS - 1]; COURSES] = [
    [231, 128, 205, 275, 215, 248, 189, 226, 232],
    [129, 159, 193, 275, 182, 189, 211, 225, 232],
    [184, 149, 126, 275, 215, 248, 189, 216, 232],
];
/// The police cars of the mode, from the slowest to the fastest: a to d in `COPS`
pub const MODELS: [u32; 4] = [271, 280, 269, 265];
const COPS: [[&str; LEVELS]; COURSES] = [
    ["aaaa", "aaaaaa", "abbabb", "bbcccc", "bccccc", "cccccd", "cccddd", "ccdddddd", "cddddddc", "dddddddd"],
    ["aaaa", "aaaaaa", "abbabb", "bbbbbb", "bccccc", "cccccc", "ccccdd", "ccccdddd", "ccdddddd", "dddddddd"],
    ["aaaa", "aaaaaa", "abbabb", "bbbccc", "cccccc", "cccccc", "ccccdd", "cccddddd", "cddddddd", "dddddddd"],
];
/// Course and level are counted from 0 here and everywhere below
pub fn car(course: usize, level: usize, driver: usize) -> u32 { if level == 0 { FIRST[driver] } else { CARS[course][level - 1] } }
/// The police of a stage. The odd ones (0, 2...) are after the second driver, the others after the first
pub fn cops(course: usize, level: usize) -> Vec<u32> { COPS[course][level].bytes().map(|b| MODELS[(b - b'a') as usize]).collect() }
/// How many of those after one driver ram him at the same time (groupAggression: low, average, high). The words are the game's, the numbers a guess
pub fn rams(level: usize) -> usize { match level { 0 => 1, 1..=5 => 2, _ => 4 } }

/// The file, the route of a stage and its start. Some names in the files end with a space
pub fn names(course: usize, level: usize) -> [String; 3] {
    let (c, l) = (course + 1, level + 1);
    let end = if matches!((c, l), (1, 3) | (2, 3 | 6 | 8 | 9)) { " " } else { "" };
    let route = if (c, l) == (1, 1) { "Survival Level 1".into() } else { format!("Survival {c} Level {l}{end}") };
    [format!("SplitScreen_Survival{c:02}"), route, format!("Survival {c} Level {l} start{}", if c == 2 { " " } else { "" })]
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News { Go, Gate, /* the next stage has begun */ Level, /* all stages done? */ Over(bool) }

pub struct Survival {
    pub course: usize,
    stages: Vec<Vec<Gate>>,
    pub level: usize,
    /// Gates of this stage that are behind them
    pub passed: usize,
    /// Seconds since GO; before it negative
    pub clock: f64,
    /// Wrecked in this stage: looks on until the next one
    pub out: [bool; 2],
    was: [Option<V3>; 2],
    pub ended: Option<bool>,
    /// Seconds since the end
    pub since: f64,
}
impl Survival {
    pub fn new(course: usize, stages: Vec<Vec<Gate>>) -> Self {
        Survival { course, stages, level: 0, passed: 0, clock: -COUNTDOWN, out: [false; 2], was: [None; 2], ended: None, since: 0. }
    }
    pub fn held(&self) -> bool { self.clock < 0. || self.ended.is_some() }
    pub fn next(&self) -> Option<Gate> { self.stages[self.level].get(self.passed).copied().filter(|_| self.ended.is_none()) }
    pub fn gates(&self) -> usize { self.stages[self.level].len() }
    /// Where the stage before this one ended
    pub fn last(&self) -> Option<V3> { self.stages[self.level.checked_sub(1)?].last().map(|g| g.at) }
    /// Stages that are done
    pub fn done(&self) -> usize { if self.ended == Some(true) { LEVELS } else { self.level } }
    /// The bar of both, 0 to 100: stages, gates, and how near the one who leads is to the next gate (splitscreensurvivalhuds.lua)
    pub fn score(&self, at: [V3; 2]) -> f64 {
        let Some(g) = self.next() else { return 10. * self.done() as f64 };
        let from = self.passed.checked_sub(1).map(|n| self.stages[self.level][n].at).or(self.last());
        let long = from.map_or(0., |p| len(sub(g.at, p)));
        let far = (0..2).filter(|k| !self.out[*k]).map(|k| len(sub(g.at, at[k]))).fold(f64::MAX, f64::min);
        let part = if long > 1. { (1. - far / long).clamp(0., 1.) } else { 0. };
        100. / LEVELS as f64 * (self.level as f64 + (self.passed as f64 + part) / self.gates().max(1) as f64)
    }
    /// 3 bronze, 2 silver, 1 gold, from 50, 70 and 90 % of the stages
    pub fn medal(&self) -> usize { match self.done() * 100 / LEVELS { 90.. => 1, 70.. => 2, 50.. => 3, _ => 0 } }
    /// worn: the damage of both cars, 1 is a wreck
    pub fn step(&mut self, at: [V3; 2], worn: [f64; 2], dt: f64) -> Vec<News> {
        let mut news = vec![];
        if self.ended.is_some() { self.since += dt; return news; }
        let before = self.clock;
        self.clock += dt;
        if before < 0. && self.clock >= 0. { news.push(News::Go); }
        let was = std::mem::replace(&mut self.was, at.map(Some));
        if self.clock < 0. { return news; }
        for k in 0..2 { self.out[k] |= worn[k] >= 1.; }
        if self.out == [true; 2] { self.ended = Some(false); news.push(News::Over(false)); return news; }
        let Some(g) = self.next() else { return news };
        if !(0..2).any(|k| !self.out[k] && was[k].is_some_and(|a| g.through(a, at[k]))) { return news; }
        self.passed += 1;
        news.push(News::Gate);
        if self.passed < self.gates() { return news; }
        if self.level + 1 == LEVELS { self.ended = Some(true); news.push(News::Over(true)); return news; }
        (self.level, self.passed, self.out, self.was) = (self.level + 1, 0, [false; 2], [None; 2]);
        news.push(News::Level);
        news
    }
}

/// A car of the traffic that could become a police car. how: 0 behind him, 1 towards him, 3 beside him, 8 ahead on his way
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pick { pub i: usize, pub how: u32, score: f64 }
/// The choice of sssurvivalspawner.lua: which car of the traffic the police take over. me: where, which way, m/s. cars: where and which way
pub fn pick((at, z, fast): (V3, V3, f64), cars: &[(V3, V3)], rnd: &mut Random) -> Option<Pick> {
    let soon = add(at, z, fast);
    let mut all = vec![];
    // wider and wider, until somebody is there
    for reach in [80., 130., 180.] {
        for (i, (p, way)) in cars.iter().enumerate() {
            if len(sub(*p, soon)) > reach { continue; }
            let (d, same) = (sub(*p, at), dot(z, *way));
            let far = len(d);
            let on = dot(norm(d), z);
            let (how, score) = if same < 0. {
                if same >= -0.8 || on <= 0.8 { continue; }
                (1, (far - 2. * fast).abs() * 0.025 - on / 2. + same)
            } else if far >= FAR * 0.9 { continue }
            else if on < -0.8 && same > 0.7 { (0, far * 0.025 + on - same) }
            else if far < 30. && same > 0.9 { (3, (far - 15.).abs() * 0.025 + on - same) }
            else if on > 0.5 && far > 20. { (8, (far - fast).abs() * 0.025 - on / 2. - same) }
            else { continue };
            all.push(Pick { i, how, score });
        }
        if !all.is_empty() { break; }
    }
    all.sort_by(|a, b| b.how.cmp(&a.how).then(a.score.total_cmp(&b.score)));
    let most = (rnd.next() * 9.) as u32;
    all.iter().find(|p| p.how <= most).or(all.first()).copied()
}
/// How a new one joins (engageBehaviour): 1 at once; 2 to 5 goes on along its street until `joins`
pub fn patience(how: u32, rnd: &mut Random) -> u32 { if how >= 4 { 2 + (rnd.next() * 4.) as u32 } else { 1 } }
/// Is it time for one that waits ahead: he is slow, or beside or past it, or near enough
pub fn joins(patience: u32, (at, z, fast): (V3, V3, f64), cop: V3) -> bool {
    let d = sub(cop, at);
    patience <= 1 || fast < 30. || dot(norm(d), z) < 0.5 || len(d) < 30. * (patience as f64 - 2.)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stages() -> Vec<Vec<Gate>> { (0..LEVELS).map(|n| (1..=2).map(|i| Gate { at: [100. * n as f64, 0., 50. * i as f64], heading: 0., wide: 10. }).collect()).collect() }
    fn begun() -> Survival { let mut s = Survival::new(0, stages()); s.clock = 0.; s }
    /// One driver through the gate that is next; the other stands
    fn pass(s: &mut Survival, k: usize, worn: [f64; 2]) -> Vec<News> {
        let g = s.next().unwrap().at;
        let at = |z: f64| { let mut all = [[0., 0., -500.]; 2]; all[k] = add(g, [0., 0., 1.], z); all };
        s.step(at(-3.), worn, 0.01);
        s.step(at(3.), worn, 0.01)
    }
    #[test]
    fn a_gate_of_one_counts_for_both() {
        let mut s = begun();
        assert_eq!(pass(&mut s, 0, [0.; 2]), [News::Gate]);
        assert_eq!(pass(&mut s, 1, [0.; 2]), [News::Gate, News::Level]);
        assert_eq!((s.level, s.passed, s.last()), (1, 0, Some([0., 0., 100.])));
    }
    #[test]
    fn a_wreck_looks_on_until_the_next_stage() {
        let mut s = begun();
        assert!(pass(&mut s, 1, [0., 1.]).is_empty(), "a wreck passes no gate");
        assert_eq!(s.out, [false, true]);
        // it stays out also when its car is no longer a wreck
        assert!(pass(&mut s, 1, [0.; 2]).is_empty());
        pass(&mut s, 0, [0.; 2]);
        pass(&mut s, 0, [0.; 2]);
        assert_eq!((s.level, s.out), (1, [false; 2]));
    }
    #[test]
    fn both_wrecked_is_the_end() {
        let mut s = begun();
        assert_eq!(s.step([[0.; 3]; 2], [1., 0.5], 0.01), []);
        assert_eq!(s.step([[0.; 3]; 2], [1., 1.], 0.01), [News::Over(false)]);
        assert!(s.held() && s.next().is_none() && s.done() == 0);
    }
    #[test]
    fn ten_stages_and_the_medals() {
        let (mut s, mut medals) = (begun(), vec![]);
        while s.ended.is_none() { pass(&mut s, 0, [0.; 2]); if s.passed == 0 { medals.push(s.medal()); } }
        assert_eq!((s.ended, s.done(), s.medal()), (Some(true), 10, 1));
        assert_eq!(medals, [0, 0, 0, 0, 3, 3, 2, 2, 1]);
    }
    #[test]
    fn the_bar_of_both() {
        let mut s = begun();
        pass(&mut s, 0, [0.; 2]);
        // half way from the first gate to the second: three quarters of the first stage
        let near = |z| [[0., 0., z], [0., 0., -900.]];
        assert!((s.score(near(75.)) - 7.5).abs() < 1e-9);
        assert!((s.score(near(-300.)) - 5.).abs() < 1e-9, "never less than what is behind them");
        pass(&mut s, 0, [0.; 2]);
        assert!(s.score(near(0.)) >= 10.);
    }
    #[test]
    fn nothing_counts_before_go() {
        let mut s = Survival::new(0, stages());
        assert!(pass(&mut s, 0, [1.; 2]).is_empty());
        assert!(s.held() && s.out == [false; 2]);
    }
    #[test]
    fn the_police_of_the_stages() {
        for c in 0..COURSES {
            let n: Vec<usize> = (0..LEVELS).map(|l| cops(c, l).len()).collect();
            assert_eq!(n, [4, 6, 6, 6, 6, 6, 6, 8, 8, 8]);
            assert_eq!(cops(c, 9), [265; 8]);
        }
        assert_eq!(cops(0, 2), [271, 280, 280, 271, 280, 280]);
    }
    #[test]
    fn whom_the_police_take_over() {
        let me = ([0.; 3], [0., 0., 1.], 20.);
        let (to, back) = ([0., 0., 1.], [0., 0., -1.]);
        let how = |cars: &[(V3, V3)]| pick(me, cars, &mut Random(7)).map(|p| p.how);
        assert_eq!(how(&[([0., 0., -40.], to)]), Some(0));
        assert_eq!(how(&[([3., 0., 60.], back)]), Some(1));
        assert_eq!(how(&[([4., 0., 2.], to)]), Some(3));
        assert_eq!(how(&[([0., 0., 70.], to)]), Some(8));
        // behind him and driving away, across ahead, or too far
        assert_eq!(how(&[([0., 0., -40.], back), ([40., 0., 0.], [1., 0., -0.5]), ([0., 0., 260.], to)]), None);
        // of two towards him the one he meets in two seconds
        assert_eq!(pick(me, &[([0., 0., 90.], back), ([0., 0., 42.], back)], &mut Random(7)).unwrap().i, 1);
    }
    #[test]
    fn one_ahead_waits_for_him() {
        let me = |fast| ([0.; 3], [0., 0., 1.], fast);
        assert!(!joins(4, me(40.), [0., 0., 100.]) && joins(4, me(40.), [0., 0., 50.]));
        assert!(joins(4, me(20.), [0., 0., 100.]) && joins(4, me(40.), [0., 0., -100.]) && joins(1, me(40.), [0., 0., 100.]));
    }
}
