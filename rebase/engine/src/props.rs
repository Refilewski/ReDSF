//! Small things on the streets that a car knocks over: bollards, bins, lamp posts, phone boxes, signs. In the game's files they are separate models of the material `prop_*` without any collision; that these are the ones it knocks over is a guess from that.
//! What stands in the game's list with pieces breaks into them (`map.rs`, `breaking`): shelters, booths, masts, benches, hydrants. Which pieces and where they are is the game's; how they fly apart is ours.
//! Masses, the speed they cost (3-6 km/h each, seen in the recordings) and how they fly are ours. A thing that lies stays so until its part of the city is read again.
use crate::{collision::{hull, overlap, Land, P2}, map::{Shot, Spot}, math::*, vehicle::Vehicle};
use std::collections::{HashMap, VecDeque};

const SQUARE: f64 = 8.; const BEAT: f64 = 1. / 120.;
/// Speed (m/s) needed to break a thing off, and what the breaking alone costs
const BREAKS: f64 = 1.5;
/// A thing that was knocked over. turn: where the axes of the world went; own: its sides before that; from: its middle then
struct Body { from: V3, at: V3, turn: [V3; 3], own: [V3; 3], half: V3, vel: V3, ang: V3, mass: f64, age: f64, still: f64, sleeps: bool, told: bool, /* stands again: forgotten after the next look */ back: bool, /* since it last made a sound, and the hardest blow of this beat (N·s) */ quiet: f64, blow: f64, /* broken: its pieces lie about instead of it */ gone: bool, /* the stump in the ground, it never moves */ fixed: bool }
/// The number of a piece: the thing in the lower bits, one more than the piece above them
const PART: u32 = 24; const WHOLE: u32 = (1 << PART) - 1;
/// So many broken things keep their pieces; the oldest ones are cleared away (as many as `city::WRECKS`)
const WRECKS: usize = crate::city::WRECKS;
/// Always the same number for the same piece, 0 to 1: takes and tests come out alike
fn chance(i: u32, k: u32) -> f64 { let mut x = (i as u64 ^ (k as u64) << 40).wrapping_mul(0x9E37_79B9_7F4A_7C15); x ^= x >> 29; x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9); (x >> 40) as f64 / (1u64 << 24) as f64 }
/// For the picture: which one, its middle before and now, how it is turned, has it come to rest
/// bit: 0 the thing itself, otherwise one more than the piece of it; hidden: it is not to be seen any more
pub struct Moved { pub spot: u32, pub bit: usize, pub hidden: bool, pub cell: usize, pub n: u32, pub from: V3, pub at: V3, pub turn: [V3; 3], pub rests: bool }
pub struct Props { all: Vec<Spot>, grid: HashMap<(i32, i32), Vec<u32>>, down: HashMap<u32, Body>, rest: f64, /* broken things, the oldest first */ wrecks: VecDeque<u32>, /* where water shoots up, since when */ jets: Vec<(u32, V3, f64)>, /* how often a thing or a piece has thrown each of its things */ thrown: HashMap<(u32, u8), u16> }
/// What a blow makes a thing throw: which thing or piece, and a bit for each of its `shots`
pub type Thrown = (u32, u32);
/// From these forces (N) on a blow counts as light, middling, hard; below the first nothing flies (`Driver.exe`, 0xDE434C, read by 0x583480)
const HARD: [f64; 3] = [12000., 24000., 42000.];
/// The push (N s) given in one of the 60 steps a second as a force: a guess. With our masses a bin of 25 kg throws from some 30 km/h on
const STEPS: f64 = 60.;

fn spin(v: V3, w: V3, dt: f64) -> V3 { let a = len(w) * dt; if a < 1e-9 { return v; } let k = norm(w); let (s, c) = a.sin_cos(); add(add(mulk(v, c), cross(k, v), s), k, dot(k, v) * (1. - c)) }
impl Body {
    fn turned(&self, v: V3) -> V3 { add(add(mulk(self.turn[0], v[0]), self.turn[1], v[1]), self.turn[2], v[2]) }
    fn corners(&self) -> [V3; 8] { let ax = self.own.map(|a| self.turned(a)); std::array::from_fn(|i| (0..3).fold(self.at, |p, k| add(p, ax[k], self.half[k] * if i >> k & 1 == 1 { 1. } else { -1. }))) }
    fn inertia(&self) -> f64 { self.mass * dot(self.half, self.half) / 3. }
    /// How much a push at r along n moves that place
    fn gives(&self, r: V3, n: V3) -> f64 { let c = cross(r, n); 1. / self.mass + dot(c, c) / self.inertia() }
    fn push(&mut self, r: V3, j: V3) { self.vel = add(self.vel, j, 1. / self.mass); self.ang = add(self.ang, cross(r, j), 1. / self.inertia()); }
    fn speed(&self, r: V3) -> V3 { add(self.vel, cross(self.ang, r), 1.) }
    fn step(&mut self, land: &dyn Land) {
        self.age += BEAT; self.quiet += BEAT; self.blow = 0.; self.vel[1] -= 9.81 * BEAT; self.vel = mulk(self.vel, 1. - 0.012 * len(self.vel) * BEAT); self.at = add(self.at, self.vel, BEAT); let w = self.ang;
        let x = norm(spin(self.turn[0], w, BEAT)); let y = spin(self.turn[1], w, BEAT); let z = norm(cross(x, y)); self.turn = [x, cross(z, x), z]; let mut deep = 0f64; let mut lies = false;
        for p in self.corners() {
            let Some(g) = land.ground(p[0], p[2], self.at[1].max(p[1]) + 0.6) else { continue }; let d = (g.h - p[1]) * g.n[1]; if d < 0. { continue; } lies = true; deep = deep.max(d); let r = sub(p, self.at); let v = self.speed(r); let vn = dot(v, g.n); if vn >= 0. { continue; }
            let j = -vn * if vn < -1.5 { 1.25 } else { 1. } / self.gives(r, g.n); if vn < -1. { self.blow = self.blow.max(j); } self.push(r, mulk(g.n, j)); let v = self.speed(r); let side = add(v, g.n, -dot(v, g.n)); let s = len(side); if s > 1e-3 { let t = mulk(side, -1. / s); self.push(r, mulk(t, (s / self.gives(r, t)).min(0.7 * j))); }
        }
        if deep > 0. { self.at[1] += deep.min(0.1) * 0.6; } if lies { self.ang = mulk(self.ang, 1. - 1.6 * BEAT); self.vel = mulk(self.vel, 1. - 0.6 * BEAT); }
        if let Some(w) = land.wall(self.at[0], self.at[1], self.at[2]) { let vn = dot(self.vel, w.n); if (w.solid || w.depth < 0.6) && vn < 0. { self.vel = add(self.vel, w.n, -1.3 * vn); } }
        self.still = if lies && len(self.vel) < 0.25 && len(self.ang) < 0.5 { self.still + BEAT } else { 0. }; if self.still > 0.35 || self.age > 12. { self.sleeps = true; (self.vel, self.ang) = ([0.; 3], [0.; 3]); }
    }
}

/// The material of a thing or of its piece, for the sound; a piece without one sounds like the whole
fn kind(all: &[Spot], i: u32) -> u8 { let s = &all[(i & WHOLE) as usize]; match (i >> PART) as usize { 0 => s.kind, k => match s.bits[k - 1].kind { 0 => s.kind, k => k } } }
fn shots(all: &[Spot], i: u32) -> &[Shot] { let s = &all[(i & WHOLE) as usize]; match (i >> PART) as usize { 0 => &s.shots, k => &s.bits[k - 1].shots } }
/// A thing or a piece where it was, at rest
fn resting(s: &Spot, i: u32) -> Body {
    let (m, lo, hi, mass, fixed) = match (i >> PART) as usize { 0 => (s.m, s.lo, s.hi, s.mass(), false), k => { let b = &s.bits[k - 1]; let size = |b: &crate::map::Bit| (0..3).map(|k| (b.hi[k] - b.lo[k]).max(0.05)).product::<f64>(); let all: f64 = s.bits.iter().filter(|b| !b.stays).map(size).sum(); (s.placed(b), b.lo, b.hi, (s.mass() * size(b) / all.max(1e-6)).clamp(1.5, s.mass()), b.stays) } };
    let mid: V3 = std::array::from_fn(|k| m[3][k] + (0..3).map(|a| m[a][k] * (lo[a] + hi[a]) / 2.).sum::<f64>());
    Body { from: mid, at: mid, turn: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], own: [0, 1, 2].map(|k| norm(m[k])), half: [0, 1, 2].map(|k| ((hi[k] - lo[k]) / 2. * len(m[k])).max(0.01)), vel: [0.; 3], ang: [0.; 3], mass, age: 0., still: 0., sleeps: fixed, told: false, back: false, quiet: 0., blow: 0., gone: false, fixed }
}

impl Props {
    pub fn new(all: Vec<Spot>) -> Props {
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, s) in all.iter().enumerate() { let f = s.foot(); let span = |k: usize| { let q = f.iter().map(|p| p[k]); ((q.clone().fold(f64::MAX, f64::min) / SQUARE).floor() as i32, (q.fold(f64::MIN, f64::max) / SQUARE).floor() as i32) }; let (x, z) = (span(0), span(1)); for x in x.0..=x.1 { for z in z.0..=z.1 { grid.entry((x, z)).or_default().push(i as u32); } } }
        Props { all, grid, down: HashMap::new(), rest: 0., wrecks: VecDeque::new(), jets: vec![], thrown: HashMap::new() }
    }
    pub fn count(&self) -> usize { self.all.len() } pub fn spots(&self) -> &[Spot] { &self.all }
    fn near(&self, p: V3, r: f64) -> Vec<u32> { let at = |v: f64| (v / SQUARE).floor() as i32; let mut out = vec![]; for x in at(p[0] - r)..=at(p[0] + r) { for z in at(p[2] - r)..=at(p[2] + r) { out.extend(self.grid.get(&(x, z)).into_iter().flatten()); } } out.sort(); out.dedup(); out }
    /// What an outline between two heights runs into with this speed. hits: hears where, which way the thing stands from the car, how hard it was (N·s; the car itself loses nothing, as measured in the game: compare/things.py); standing: is it met too slowly to break; and which thing or piece
    fn meet(&mut self, body: &[P2], mid: V3, r: f64, low: f64, high: f64, vel: V3, hits: &mut dyn FnMut(V3, V3, f64, Option<f64>, u32)) {
        let fast = vel[0].hypot(vel[2]); if fast < 0.05 { return; }
        for (i, b) in self.down.iter_mut().filter(|b| !b.1.gone && !b.1.fixed && !b.1.back) { // lies there: it is pushed along
            if fast < 2. || b.age < 0.35 && !b.sleeps || len(sub(b.at, mid)) > r + len(b.half) { continue; } let c = b.corners(); if c.iter().all(|p| p[1] > high || p[1] < low - 0.4) { continue; }
            let Some(o) = overlap(body, &hull(c.iter().map(|p| [p[0], p[2]]).collect())) else { continue }; let d = norm(add([vel[0] / fast, 0.12, vel[2] / fast], [o.n[0], 0., o.n[1]], -0.4)); let at = [o.at[0], b.at[1], o.at[1]]; let r = sub(at, b.at); let gap = fast * 0.85 - dot(b.speed(r), d); if gap < 0.5 { continue; }
            let j = gap / b.gives(r, d); b.push(r, mulk(d, j)); (b.age, b.still, b.sleeps, b.told) = (0., 0., false, false); hits(at, d, j, None, *i);
        }
        for i in self.near(mid, r) {
            let s = &self.all[i as usize]; if self.down.contains_key(&i) { continue; }
            let base = s.m[3][1] + s.lo[1]; let tall = s.hi[1] - s.lo[1]; if base > high || base + tall < low || base + tall < low + 0.05 { continue; } let Some(o) = overlap(body, &s.foot()) else { continue }; let n = [-o.n[0], 0., -o.n[1]]; let into = dot(vel, n); if into <= 0. { continue; }
            let at = [o.at[0], base + (tall * 0.6).min(0.55), o.at[1]]; if fast < BREAKS { hits(at, n, 0., Some(o.depth), i); continue; }
            let mid = s.middle(); let mut b = resting(s, i);
            let d = norm(add([vel[0] / fast, 0.1, vel[2] / fast], n, 0.5)); let r = sub(at, mid); let j = fast * 1.1 / b.gives(r, d); b.push(r, mulk(d, j)); let whole = s.bits.is_empty(); if !whole { b.gone = true; b.sleeps = true; } self.down.insert(i, b); if !whole { self.shatter(i, at, vel, d); } let s = &self.all[i as usize]; if s.wet { self.jets.push((i, [mid[0], base, mid[2]], 0.)); } hits(at, n, j, None, i);
        }
    }
    /// A thing goes to pieces, hit at a place by something of this speed. Each piece flies on with the blow, away from it and up, those close to it the fastest
    fn shatter(&mut self, i: u32, at: V3, vel: V3, d: V3) {
        let s = &self.all[i as usize]; let fast = vel[0].hypot(vel[2]); let mut new: Vec<(u32, Body)> = (0..s.bits.len() as u32).map(|k| { let i = i | (k + 1) << PART; (i, resting(s, i)) }).collect(); let mid = s.middle();
        for (i, b) in new.iter_mut().filter(|b| !b.1.fixed) {
            let r = |k| chance(*i, k); let far = len(sub(b.at, at)); let much = fast * (0.55 + 0.4 * r(1)) / (1. + 0.12 * far); let out = norm(add(sub(b.at, mid), [r(2) - 0.5, 0.3, r(3) - 0.5], 0.4));
            b.vel = add(add(mulk(d, much), out, (0.8 + 0.1 * fast) * (0.6 + 0.8 * r(4))), [0., 1., 0.], 0.3 + 0.06 * fast * r(5)); let turn = (1. + 0.22 * fast).min(7.) / (0.6 + len(b.half)); b.ang = add(mulk(cross([0., 1., 0.], d), turn * r(6)), [r(7) - 0.5, r(8) - 0.5, r(9) - 0.5], turn);
        }
        self.down.extend(new); self.wrecks.retain(|w| *w != i); self.wrecks.push_back(i); if self.wrecks.len() > WRECKS { let old = self.wrecks.pop_front().unwrap(); for (_, b) in self.down.iter_mut().filter(|b| b.0 & WHOLE == old && b.0 >> PART > 0) { (b.back, b.sleeps, b.told) = (true, true, false); } }
    }
    /// The player's car. Returns where it hit something, how hard and of what material, for the sound. Things that give way cost it neither speed nor life, as measured in the game (`compare/things.py`)
    pub fn car(&mut self, c: &mut Vehicle) -> Vec<(V3, f64, u8, Thrown)> {
        let under = c.under(); let body = hull(under.iter().map(|p| [p[0], p[2]]).collect()); let low = under.iter().fold(f64::MAX, |a, p| a.min(p[1])); let (mid, vel) = (c.pos, c.vel); let (mut out, mut hits) = (vec![], vec![]);
        self.meet(&body, mid, 5., low, mid[1] + c.hi[1], vel, &mut |at, n, j, stands, i| hits.push((at, n, j, stands, i)));
        for (at, n, j, stands, i) in hits {
            if let Some(depth) = stands { c.solve([at[0], c.pos[1], at[2]], mulk(n, -1.), depth); continue; }
            let what = self.throws(i, j); out.push((at, j.min(9000.).max(800.), kind(&self.all, i), what));
        } out
    }
    /// Which of its things this one throws after such a push (N s), and that it has
    fn throws(&mut self, i: u32, j: f64) -> Thrown {
        let hard = HARD.iter().filter(|h| j * STEPS > **h).count(); let mut bits = 0; for (k, s) in shots(&self.all, i).iter().enumerate().take(32).filter(|s| s.1.level as usize + 1 == hard) { let n = self.thrown.entry((i, k as u8)).or_insert(0); if s.times.is_none_or(|t| *n < t) { *n = n.saturating_add(1); bits |= 1 << k; } } (i, bits)
    }
    /// The same with places and axes in the world, where the thing is now
    pub fn thrown(&self, (i, bits): Thrown) -> Vec<(Shot, V3, [V3; 3])> {
        let Some(s) = self.all.get((i & WHOLE) as usize).filter(|_| bits != 0) else { return vec![] }; let m = match (i >> PART) as usize { 0 => s.m, k => match s.bits.get(k - 1) { Some(b) => s.placed(b), None => return vec![] } };
        let b = self.down.get(&i); let way = |v: V3| { let v = add(add(mulk(m[0], v[0]), m[1], v[1]), m[2], v[2]); norm(b.map_or(v, |b| b.turned(v))) };
        shots(&self.all, i).iter().enumerate().take(32).filter(|q| bits >> q.0 & 1 == 1).map(|(_, q)| { let p = (0..3).fold(m[3], |p, k| add(p, m[k], q.at[k])); (q.clone(), b.map_or(p, |b| add(b.at, b.turned(sub(p, b.from)), 1.)), q.turn.map(way)) }).collect()
    }
    /// Another car that slides after a blow
    pub fn other(&mut self, o: &crate::traffic::Other) { let (mid, vel) = (o.pos, o.vel()); let long = o.size.hi[2] - o.size.lo[2]; let body = o.hull(); self.meet(&body, mid, long / 2. + 1., mid[1] + 0.2, mid[1] + o.size.hi[1] - o.size.lo[1], vel, &mut |_, _, _, _, _| {}); }
    /// Returns what fell on the ground: where, how hard (N·s), the material
    pub fn step(&mut self, land: &dyn Land, dt: f64) -> Vec<(V3, f64, u8)> {
        for j in &mut self.jets { j.2 += dt; } let mut out = vec![]; self.rest += dt;
        while self.rest >= BEAT { self.rest -= BEAT; for (i, b) in self.down.iter_mut().filter(|b| !b.1.sleeps) { b.step(land); if b.blow > 8. && b.quiet > 0.14 { b.quiet = 0.; if out.len() < 4 { out.push((b.at, b.blow, kind(&self.all, *i))); } } } } out
    }
    /// Water from the ground without a hydrant, for pictures
    pub fn burst(&mut self, at: V3) { self.jets.push((0, at, 0.)); }
    /// Broken hydrants: where the water comes out and for how many seconds it has
    pub fn jets(&self) -> impl Iterator<Item = (V3, f64)> + '_ { self.jets.iter().map(|j| (j.1, j.2)) }
    /// Everything that moved since the last look
    pub fn moved(&mut self) -> Vec<Moved> {
        let all = &self.all; let out = self.down.iter_mut().filter(|b| !b.1.told).map(|(i, b)| { b.told = b.sleeps; let s = &all[(i & WHOLE) as usize]; let bit = (i >> PART) as usize; Moved { spot: i & WHOLE, bit, hidden: if bit > 0 { b.back } else { b.gone && !b.back }, cell: s.cell, n: s.n, from: b.from, at: b.at, turn: b.turn, rests: b.sleeps } }).collect(); self.down.retain(|_, b| !b.back); out
    }
    /// This part of the city was read again: everything in it stands
    pub fn whole(&mut self, cell: usize) { let all = &self.all; self.down.retain(|i, _| all[(i & WHOLE) as usize].cell != cell); self.wrecks.retain(|i| all[*i as usize].cell != cell); self.jets.retain(|j| all[j.0 as usize].cell != cell); self.thrown.retain(|i, _| all[(i.0 & WHOLE) as usize].cell != cell); }
    /// The game forgot this square: everything in it stands again, seen from the next `moved` on
    pub fn stand(&mut self, cell: usize) {
        let all = &self.all; let here = |i: u32| all[(i & WHOLE) as usize].cell == cell; for (_, b) in self.down.iter_mut().filter(|b| here(*b.0)) { (b.at, b.turn, b.vel, b.ang, b.sleeps, b.told, b.back) = (b.from, [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], [0.; 3], [0.; 3], true, false, true); }
        self.wrecks.retain(|i| !here(*i)); self.jets.retain(|j| !here(j.0)); self.thrown.retain(|i, _| !here(i.0));
    }
    /// Everything knocked over near a place, for the takes: which one, its middle, how it is turned
    pub fn poses(&self, near: V3) -> Vec<(u32, V3, V3, V3)> { let mut l: Vec<_> = self.down.iter().filter(|b| !b.1.back && len(sub(b.1.at, near)) < 150.).map(|(i, b)| (*i, b.at, b.turn[0], b.turn[1])).collect(); l.sort_by_key(|q| q.0); l }
    /// Shows a moment of a take: these lie or fly like this, everything else stands
    pub fn show(&mut self, all: &[(u32, V3, V3, V3)]) {
        for (i, b) in &mut self.down { if !all.iter().any(|q| q.0 == *i) && !b.back { (b.at, b.turn, b.sleeps, b.told, b.back) = (b.from, [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], true, false, true); } }
        let mut broken: Vec<u32> = vec![];
        for &(i, at, x, y) in all {
            let Some(s) = self.all.get((i & WHOLE) as usize) else { continue }; if i >> PART > s.bits.len() as u32 { continue; } if i >> PART > 0 && !broken.contains(&(i & WHOLE)) { broken.push(i & WHOLE); } let (x, y) = (norm(x), norm(y)); let turn = [x, y, norm(cross(x, y))]; let b = self.down.entry(i).or_insert_with(|| Body { sleeps: true, told: true, back: true, ..resting(s, i) });
            if len(sub(b.at, at)) > 1e-3 || len(sub(b.turn[0], turn[0])) > 1e-3 || len(sub(b.turn[1], turn[1])) > 1e-3 || b.back { (b.at, b.turn, b.told, b.sleeps, b.back) = (at, turn, false, true, false); }
        }
        // a thing whose pieces lie there is not to be seen itself
        for (i, b) in self.down.iter_mut().filter(|b| b.0 >> PART == 0) { let gone = broken.contains(i); if b.gone != gone { b.gone = gone; b.told = false; } } self.wrecks.retain(|i| broken.contains(i)); for i in broken { if !self.wrecks.contains(&i) { self.wrecks.push_back(i); } }
    }
    /// Broken things and how many pieces of them there are
    pub fn broken(&self) -> (usize, usize) { (self.wrecks.len(), self.down.keys().filter(|i| **i >> PART > 0).count()) }
    pub fn fallen(&self) -> usize { self.down.keys().filter(|i| **i >> PART == 0).count() }
}
#[cfg(test)]
mod tests {
    use super::*; use crate::{collision::{Solid, Surface, Wall}, vehicle::Input};
    /// How fast the car has to be for a light, a middling and a hard blow on the things of the street; everything hit has its effects or none, as the game's table says. Needs the game
    #[test] fn what_flies_and_when() {
        let Ok(g) = crate::data::need_game() else { return }; let all = crate::data::map(&g).unwrap().spots().unwrap(); let mut seen = std::collections::BTreeMap::new(); for s in &all { seen.entry((s.shots.len(), s.kind, (s.mass() * 10.) as u32)).or_insert((0, s.clone())).0 += 1; }
        for ((n, kind, _), (many, s)) in &seen { let b = resting(s, 0); let v = HARD.map(|h| h / STEPS / 1.1 * b.gives([0., (0.5 - b.half[1]).min(0.), 0.], [0., 0., 1.]) * 3.6); println!("{many:5} of material {kind:2}, {:4.0} kg, {n} things to throw: from {:.0}, {:.0}, {:.0} km/h", s.mass(), v[0], v[1], v[2]); }
        let post = all.iter().position(|s| s.kind == 41 && s.shots.is_empty()).unwrap(); let bin = all.iter().position(|s| s.shots.iter().any(|q| q.event == 0x23251D42)).unwrap(); let mut p = Props::new(all);
        assert_eq!(p.throws(post as u32, 5000.).1, 0); assert_eq!(p.throws(bin as u32, 100.).1, 0, "too light"); let hit = p.throws(bin as u32, 2000.); assert!(hit.1 != 0); let out = p.thrown(hit); assert!(out.iter().all(|o| len(sub(o.1, p.all[bin].middle())) < 3.));
        assert_eq!(p.throws(bin as u32, 2000.).1, 0, "a bin throws its rubbish once"); let cell = p.all[bin].cell; p.stand(cell); assert!(p.throws(bin as u32, 2000.).1 != 0, "it stands again");
    }
    struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    /// A bollard, a bin and a lamp post in the way: each falls, comes to rest on the ground and costs 2-8 km/h; a slow car is stopped. Needs the game
    #[test] fn fall_over() {
        let Ok(dir) = crate::data::need_game() else { return }; let d = crate::data::garage(&dir).unwrap().load(62, 0).unwrap().drive;
        for (name, lo, hi, foot) in [("bollard", [-0.08, 0., -0.08], [0.08, 0.91, 0.08], [-0.08, 0.08, -0.08, 0.08]), ("bin", [-0.33, 0., -0.3], [0.33, 1.03, 0.3], [-0.33, 0.33, -0.3, 0.3]), ("lamp post", [-0.17, 0., -2.91], [0.17, 12.78, 0.14], [-0.11, 0.11, -0.14, 0.14])] { for speed in [0.8, 8., 20., 45.] {
            let mut p = Props::new(vec![Spot::plain([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [0.3, 0., 6.]], lo, hi, foot)]); let mut c = Vehicle::new(&d, &Flat); c.place(&Flat, [0.; 3], 0.); c.vel = [0., 0., speed]; let mut was = speed; let mut lost = 0.;
            for _ in 0..240 * 14 { c.step(&Flat, Input { gas: if speed < 1. { 0.02 } else { 0. }, ..Input::default() }); let before = c.vel[2]; let hit = p.car(&mut c); if !hit.is_empty() && lost == 0. { was = before; lost = before - c.vel[2]; } p.step(&Flat, crate::vehicle::STEP); }
            if speed < 1. { assert!(p.fallen() == 0 && c.pos[2] < 5., "{name}: a slow car went through, {:.1?}", c.pos); continue; } let b = p.down.values().next().unwrap_or_else(|| panic!("nothing fell: {name} {speed}, the car is at {:.1?}, {:.1?}", c.pos, c.vel)); let low = b.corners().iter().fold(9f64, |a, q| a.min(q[1])); println!("{name} at {was:.1} m/s: {:.1} km/h lost, lies {:.1?} from its place, lowest corner {low:.2}, rests {}", lost * 3.6, sub(b.at, b.from), b.sleeps);
            assert!(b.sleeps && low.abs() < 0.12 && lost.abs() < 0.01 && len(sub(b.at, b.from)) < 110.);
        } }
    }
    /// A shelter of a stump, a roof and a wall: the car goes through, loses no life, the stump stays, the other two lie on the ground and can be pushed again; a take shows the same and puts it back. Needs the game
    #[test] fn go_to_pieces() {
        let Ok(dir) = crate::data::need_game() else { return }; let d = crate::data::garage(&dir).unwrap().load(62, 0).unwrap().drive;
        let s = Spot::plain([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [0., 0., 8.]], [-1.5, 0., -0.8], [1.5, 2.5, 0.8], [-1.5, 1.5, -0.8, 0.8]).breaking(&[([0.; 3], [-0.2, 0., -0.2], [0.2, 0.1, 0.2], true), ([0., 2.4, 0.], [-1.5, -0.05, -0.8], [1.5, 0.05, 0.8], false), ([0., 1.2, -0.7], [-1.4, -1.1, -0.03], [1.4, 1.1, 0.03], false)]);
        let mut p = Props::new(vec![s]); let mut c = Vehicle::new(&d, &Flat); c.place(&Flat, [0.; 3], 0.); c.vel = [0., 0., 18.]; let mut hidden = false;
        for k in 0..240 * 14 { c.step(&Flat, Input::default()); let was = c.blows.len(); p.car(&mut c); assert_eq!(c.blows.len(), was, "a shelter costs life"); p.step(&Flat, crate::vehicle::STEP); if k % 8 == 0 { hidden |= p.moved().iter().any(|m| m.bit == 0 && m.hidden); } }
        assert!(hidden && p.broken() == (1, 3) && p.fallen() == 1, "{:?} {:?}", p.broken(), c.vel); let b = |k: u32| &p.down[&(k << PART)]; assert_eq!(b(1).at, b(1).from); for k in [2, 3] { let low = b(k).corners().iter().fold(9f64, |a, q| a.min(q[1])); assert!(b(k).sleeps && low.abs() < 0.15 && len(sub(b(k).at, b(k).from)) > 1., "piece {k}: {:.2?}, lowest {low:.2}", b(k).at); }
        let take = p.poses(b(2).at); assert_eq!(take.len(), 4); p.moved(); p.show(&[]); assert!(p.moved().iter().all(|m| m.hidden == (m.bit > 0)) && p.fallen() == 0 && p.broken() == (0, 0)); p.show(&take); let m = p.moved(); assert!(m.len() == 4 && m.iter().all(|m| m.hidden == (m.bit == 0))); p.stand(0); let m = p.moved(); assert!(m.len() == 4 && m.iter().all(|m| m.hidden == (m.bit > 0) && m.at == m.from) && p.fallen() == 0 && p.broken() == (0, 0) && p.moved().is_empty());
    }
}
