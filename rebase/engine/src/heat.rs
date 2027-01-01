//! Beyond the original (`beyond.rs`, off at first): felony levels, crimes that the police see, and roadblocks. The game of 2011 has none of them in free driving (felony_getaway.lua).
//! The ideas and most of the numbers are those of the mod "Felony Rework" for the game; it has no licence, so nothing of its code is here, only its rules told anew. What is marked "ours" is not from it.
use crate::{math::*, police, roads::{right, Roads}, smoke::Random};

/// From this sum on the chase has level 2, 3 ... 6
pub const FROM: [f64; 5] = [1000., 3000., 4500., 7500., 10000.];
/// How many times faster the sum grows on each level; EVERY: points a second on top of which that comes (ours)
pub const TIMES: [f64; 6] = [1.5, 2., 4., 6., 8., 10.]; const EVERY: f64 = 6.;
/// Police cars at once on each level (ours: the mod asks for 10, ours drive closer)
pub const CARS: [usize; 6] = [3, 3, 4, 5, 6, 8];
/// Fast enough that a patrol car remembers it; that it follows at once (m/s)
const FAST: f64 = 42.; const MAD: f64 = 48.; /* how close it has to be: ours */ pub const SEES: f64 = 80.; const ENOUGH: f64 = 100.; pub const HIT: f64 = 30.;
/// A roadblock stands so far ahead
pub const AHEAD: f64 = 300.; /* and nobody else so close to it */ pub const CLEAR: f64 = 50.;

pub fn level(sum: f64) -> u8 { 1 + FROM.iter().filter(|f| sum >= **f).count() as u8 }
pub struct Heat { pub level: u8, /* how long the new level is still shown */ pub news: f64, crime: f64, /* until somebody has reported him */ report: Option<f64>, /* until the next roadblock; None: not drawn yet */ wait: Option<f64>, rnd: Random }
impl Default for Heat { fn default() -> Heat { Heat { level: 0, news: 0., crime: 0., report: None, wait: None, rnd: Random(0x5851F42D4C957F2D) } } }
impl Heat {
    fn between(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.rnd.next() }
    /// The sum after dt of a chase. True: a level more
    pub fn grow(&mut self, sum: &mut f64, dt: f64) -> bool { *sum += EVERY * TIMES[self.level.clamp(1, 6) as usize - 1] * dt; self.news = (self.news - dt).max(0.); let l = level(*sum); let up = l > self.level && self.level > 0; if up { self.news = 4.; self.wait = None; } self.level = l; up }
    /// He hit somebody: in a chase it counts at once
    pub fn hit(&mut self, sum: Option<&mut f64>) { match sum { Some(s) => *s += HIT * TIMES[self.level.clamp(1, 6) as usize - 1], None => self.crime += HIT } }
    /// Without a chase. seen: a patrol car is close. True: they come after him
    pub fn watch(&mut self, seen: bool, fast: f64, dt: f64) -> bool {
        self.level = 0; self.wait = None; self.news = 0.; if seen && fast >= MAD { self.forget(); return true; }
        if seen && fast >= FAST { self.crime += 20. * dt; } else { self.crime = (self.crime - dt).max(0.); } // both ours
        if self.crime >= ENOUGH { self.crime = 0.; if self.report.is_none() && self.rnd.next() < 0.5 { self.report = Some(self.between(10., 80.)); } }
        if let Some(t) = &mut self.report { *t -= dt; if *t <= 0. { self.forget(); return true; } } false
    }
    pub fn forget(&mut self) { (self.crime, self.report) = (0., None); }
    /// Is it time for a roadblock: how many halves of the street it closes. levels: with felony levels they begin at level 3, and the higher the more often
    pub fn block(&mut self, levels: bool, dt: f64) -> Option<usize> {
        let (a, b) = if !levels { (30., 60.) } else { match self.level { 0..=2 => { self.wait = None; return None; } 3 => (45., 180.), 4 => (30., 70.), _ => (20., 45.) } };
        let t = match self.wait { Some(t) => t - dt, None => self.between(a, b) }; if t > 0. { self.wait = Some(t); return None; } self.wait = None;
        match (self.rnd.next() * 3.) as u32 { 0 => Some(1), 1 => Some(2), _ => None }
    }
    /// No place for it: soon again
    pub fn again(&mut self) { self.wait = Some(3.); }
}
/// Police cars across the street
pub struct Block { pub cars: Vec<u64>, pub at: V3, /* he was close to it */ met: bool, past: f64 }
impl Block {
    pub fn new(cars: Vec<u64>, at: V3) -> Block { Block { cars, at, met: false, past: 0. } }
    /// Is it over: he went past it and is away again, or never came
    pub fn done(&mut self, me: V3, dt: f64) -> bool { let far = len(sub(me, self.at)); self.met |= far < 50.; if self.met && far > 60. { self.past += dt; } far > 800. || self.met && (far > 120. || self.past > 5.) }
}
/// Where the cars of a roadblock stand and which way they point: about 300 m ahead on the street he drives along, across his half of it or both
pub fn places(roads: &Roads, me: V3, way: V3, halves: usize) -> Option<(V3, Vec<(V3, V3)>)> {
    let (mut r, s) = police::on(roads, me)?; let mut dir = if dot(roads.at(r, s).1, way) >= 0. { 1. } else { -1. }; let mut s = s; let mut left = AHEAD; let long = |r: u32| roads.roads[r as usize].long;
    for _ in 0..40 {
        let rest = if dir > 0. { long(r) - s } else { s };
        // not on a crossing: 15 m from both ends, and then at most 50 m off the 300
        let (gone, whole) = (long(r) - rest, long(r)); if whole > 31. { let u = clamp(gone + left, 15., whole - 15.); if (u - gone - left).abs() < 50. && u > gone { return across(roads, r, if dir > 0. { u } else { whole - u }, dir, halves); } } if left < -50. { return None; }
        left -= rest; let end = (dir > 0.) as u8; let from = mulk(roads.at(r, if end == 1 { long(r) } else { 0. }).1, dir);
        let go = |n: &(u32, u8)| { let t = roads.at(n.0, if n.1 == 0 { 0. } else { long(n.0) }).1; dot(from, mulk(t, if n.1 == 0 { 1. } else { -1. })) };
        let n = roads.ways(r, end).into_iter().map(|n| (n.0, n.1)).filter(|n| n.0 != r && go(n) > 0.3).max_by(|a, b| go(a).total_cmp(&go(b)))?; /* over the crossing */ left -= len(sub(roads.at(n.0, if n.1 == 0 { 0. } else { long(n.0) }).0, roads.at(r, if end == 1 { long(r) } else { 0. }).0)); r = n.0; (dir, s) = if n.1 == 0 { (1., 0.) } else { (-1., long(r)) };
    } None
}
fn across(roads: &Roads, r: u32, s: f64, dir: f64, halves: usize) -> Option<(V3, Vec<(V3, V3)>)> {
    let own = if dir > 0. { 1 } else { 2 }; let mut all = vec![]; for way in [own, 3 - own].into_iter().take(halves) {
        let l: Vec<_> = roads.lanes(r, s).iter().filter(|l| l.way == way && l.wide > 1.2).collect(); if l.is_empty() { continue; }
        let (a, b) = l.iter().fold((f64::MAX, f64::MIN), |q, l| (q.0.min(l.mid - l.wide / 2.), q.1.max(l.mid + l.wide / 2.))); let n = ((b - a) / 5.2).floor().clamp(1., 2.);
        for k in 0..n as usize { let x = a + (b - a) * (k as f64 + 0.5) / n; let (p, t) = roads.beside(r, s + if way == own { 0. } else { 1.5 * dir }, x); let (c, e) = (1.5f64.cos(), 1.5f64.sin()); all.push((p, norm(add(mulk(t, c * dir), right(t), if k % 2 == 0 { e } else { -e })))); }
    }
    (!all.is_empty()).then(|| (roads.at(r, s).0, all))
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn six_levels_and_each_faster() {
        assert_eq!([0., 999., 1000., 3000., 4500., 7500., 9999., 10000., 1e6].map(level), [1, 1, 2, 3, 4, 5, 5, 6, 6]);
        let mut h = Heat::default(); let mut sum = 0.; h.grow(&mut sum, 1.); assert!((sum - 9.).abs() < 1e-9 && h.level == 1); let mut ups = vec![]; let mut t = 0.; while h.level < 6 { t += 0.1; if h.grow(&mut sum, 0.1) { ups.push(t); assert!(h.news > 3.9); } assert!(t < 1000.); }
        assert_eq!(ups.len(), 5); println!("{ups:?}"); let was = sum; h.hit(Some(&mut sum)); assert_eq!(sum - was, 300.);
    }
    #[test] fn only_who_is_seen_is_followed() {
        let mut h = Heat::default(); for _ in 0..1000 { assert!(!h.watch(false, 60., 0.1)); } assert!(!h.watch(true, 41., 0.1)); assert!(h.watch(true, 48., 0.1));
        // a report comes for about half of them, 10 to 80 s later
        let mut n = 0; for k in 0..200 { let mut h = Heat { rnd: Random((k as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)), ..Heat::default() }; h.hit(None); h.hit(None); h.hit(None); h.hit(None); let mut t = 0.; while t < 90. { t += 0.1; if h.watch(false, 0., 0.1) { assert!((9.9..80.2).contains(&t), "{t}"); n += 1; break; } } } println!("{n} of 200 reported"); assert!((70..130).contains(&n), "{n}");
    }
    #[test] fn roadblocks_from_level_three() {
        let mut h = Heat::default(); h.level = 2; for _ in 0..10000 { assert!(h.block(true, 0.1).is_none()); }
        for (level, a, b) in [(3, 45., 180.), (4, 30., 70.), (6, 20., 45.)] { h.level = level; h.wait = None; let mut kinds = [0; 3]; let mut t = 0.; while kinds.iter().sum::<i32>() < 90 { t += 0.1; let had = h.wait.is_some(); let k = h.block(true, 0.1); if let Some(k) = k { kinds[k] += 1; } if had && h.wait.is_none() { assert!((a - 0.3..b + 0.3).contains(&t), "level {level}: {t}"); t = 0.; if k.is_none() { kinds[0] += 1; } } } assert!(kinds.iter().all(|k| *k > 12), "{kinds:?}"); }
    }
    #[test] fn a_roadblock_goes_when_he_is_past() {
        let mut b = Block::new(vec![], [0., 0., 300.]); assert!(!b.done([0.; 3], 0.1)); assert!(!b.done([0., 0., 295.], 0.1)); assert!(!b.done([0., 0., 365.], 0.1)); let mut t = 0.; while !b.done([0., 0., 370.], 0.1) { t += 0.1; } assert!((4.5..5.2).contains(&t), "{t}"); assert!(Block::new(vec![], [0., 0., 900.]).done([0.; 3], 0.1));
    }
    /// On the real streets: cars on the lanes, across them, about 300 m away by road. Needs the game
    #[test] fn roadblocks_stand_across_real_streets() {
        let Ok(dir) = crate::data::need_game() else { return }; let roads = Roads::read(&dir).unwrap(); let (mut n, mut none, mut cars, mut fit) = (0, 0, [0; 5], 0);
        for r in (0..roads.roads.len() as u32).step_by(23).filter(|r| roads.drives(*r)) { let (p, t) = roads.at(r, roads.roads[r as usize].long / 2.); let Some((at, all)) = places(&roads, p, t, 2) else { none += 1; continue }; n += 1; cars[all.len().min(4)] += 1; let far = len(sub(at, p)); assert!(far < 620., "{r}: {far}"); fit += (140. ..380.).contains(&far) as i32; if !(140. ..380.).contains(&far) { print!("{far:.0} (road {:.0} m) ", roads.roads[r as usize].long); }
            for (i, (a, z)) in all.iter().enumerate() { let (q, _) = police::on(&roads, *a).unwrap(); let _ = q; assert!(len(sub(*a, at)) < 25.); for (b, _) in &all[i + 1..] { assert!(len(sub(*a, *b)) > 2.5, "{r}: two cars in one place, {:.1} m", len(sub(*a, *b))); } assert!((len(*z) - 1.).abs() < 1e-6); } }
        println!("{n} roadblocks, {none} without a place, by cars {cars:?}, {fit} at a good distance"); assert!(fit * 3 > (n + none) * 2);
    }
}
