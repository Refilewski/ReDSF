//! Police: when a chase begins and ends, where new cars come from and how they drive after the player. What it does to the city: patrol.rs.
//! The rules and their numbers are the game's (gamelogic/felony, WORLD.md, "Police"). That its "force" is a push in N s is a guess. How the cars find their way and steer is ours: its program does that where scripts do not show it.
use crate::{collision::Land, math::*, roads::Roads, smoke::Random, vehicle::{Input, Vehicle, STEP}};
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

pub const FRONT: f64 = 2500.; pub const SIDE: f64 = 5000.; pub const ALWAYS: f64 = 20000.; const WARN: f64 = 10.; // how long a warning counts is ours
pub const MOST: usize = 3; const LOST: f64 = 100.; const HOLD: f64 = 25.; const SLOW: f64 = 10.; const LAST: f64 = 10.; pub const FRESH: f64 = 15.; const TRY: f64 = 30.;
const APART: f64 = 3.; const KEPT: usize = 260; const GRIP: f64 = 7.5; const TOP: f64 = 58.;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum News { Warned, Chase, Escaped, Caught }
/// A police car after the player: our own driving, with the car's own numbers. id: its number in the traffic
pub struct Cop { pub id: u64, pub car: Vehicle, way: Vec<V3>, plan: f64, stuck: f64, back: f64, /* how often it had to back out since it was last close */ tries: u32, pub over: f64 }
impl Cop { pub fn new(id: u64, car: Vehicle) -> Cop { Cop { id, car, way: vec![], plan: 0., stuck: 0., back: 0., tries: 0, over: 0. } } }
pub struct Police { pub cops: Vec<Cop>, pub chase: bool, trail: Vec<V3>, /* seconds: a warning still counts; until a new car comes; nobody near; held; until the next try to ram */ warned: f64, next: f64, clear: f64, held: f64, attack: f64, /* after a chase nobody starts another one at once */ calm: f64, rnd: Random }
impl Default for Police { fn default() -> Police { Police::new() } }
impl Police {
    pub fn new() -> Police { Police { cops: vec![], chase: false, trail: vec![], warned: 0., next: 0., clear: 0., held: 0., attack: TRY, calm: 0., rnd: Random(0x1F123BB5159A55E5) } }
    /// The player's car and a patrol car met. force: N s; front: with the player's front; faster: was the player the faster one
    pub fn crash(&mut self, force: f64, front: bool, faster: bool) -> Option<News> {
        if self.chase || self.calm > 0. { return None; }
        if force >= ALWAYS || faster && (front && force >= FRONT || force >= SIDE) || self.warned > 0. && force >= FRONT { self.begin(); return Some(News::Chase); }
        if force >= SIDE { self.warned = WARN; return Some(News::Warned); } None
    }
    pub fn begin(&mut self) { (self.chase, self.warned, self.clear, self.held, self.next, self.attack) = (true, 0., 0., 0., 5., TRY); }
    /// Everybody goes back to the traffic
    pub fn end(&mut self) { self.chase = false; self.calm = 3.; self.trail.clear(); }
    /// The player's way, and is the chase over
    pub fn watch(&mut self, me: V3, fast: f64, dt: f64) -> Option<News> {
        self.warned -= dt; self.calm -= dt; if !self.chase { return None; }
        if self.trail.last().is_some_and(|p| len(sub(*p, me)) > 40.) { self.trail.clear(); } if self.trail.last().is_none_or(|p| len(sub(*p, me)) > APART) { self.trail.push(me); if self.trail.len() > KEPT { self.trail.remove(0); } }
        self.next -= dt; self.attack -= dt; if self.attack < -4. { self.attack = TRY; } let near = self.cops.iter().map(|c| len(sub(c.car.pos, me))).fold(f64::MAX, f64::min);
        self.clear = if near > LOST { self.clear + dt } else { 0. }; self.held = if near < HOLD && fast < SLOW { self.held + dt } else { 0. };
        if self.clear > LAST { self.end(); return Some(News::Escaped); } if self.held > LAST { self.end(); return Some(News::Caught); } None
    }
    /// Cars that will not catch up any more: further away than new ones come, or stuck far behind. They leave, and a new one takes their place
    pub fn lost(&self, me: V3) -> Vec<u64> { self.cops.iter().filter(|c| { let d = len(sub(c.car.pos, me)); d > 240. || d > 120. && c.tries > 1 }).map(|c| c.id).collect() }
    /// 0 to 1: how close the player is to being caught, and to getting away
    pub fn state(&self) -> [f64; 2] { [self.held, self.clear].map(|t| (t / LAST).min(1.)) }
    /// Is it time for one more, and where: on the player's way behind them or on another street, where nobody looks. worn: the damage of the player's car. Returns the place and which way it points
    pub fn wants(&mut self, roads: &Roads, me: V3, worn: f64, seen: &dyn Fn(V3) -> bool) -> Option<(V3, V3)> {
        if !self.chase || self.cops.len() >= MOST || self.next > 0. && worn < 0.5 { return None; } let good = |p: V3| { let d = len(sub(p, me)); (100. ..220.).contains(&d) && !seen(p) };
        let behind = self.trail.windows(2).rev().find(|w| good(w[0])).map(|w| (w[0], norm(sub(w[1], w[0])))); let at = behind.or_else(|| { let all = roads.around(me[0], me[2], 200.); for _ in 0..12 { if all.is_empty() { break; } let (r, s) = all[((self.rnd.next() * all.len() as f64) as usize).min(all.len() - 1)]; if !roads.drives(r) { continue; } let (p, t) = roads.at(r, s); if !good(p) || (p[1] - me[1]).abs() > 40. { continue; } let z = if dot(t, sub(me, p)) > 0. { 1. } else { -1. }; let Some(l) = roads.lane(r, s, if z > 0. { 1 } else { 2 }, 0.) else { continue }; return Some((roads.beside(r, s, l.mid).0, mulk(t, z))); } None })?;
        self.next = 5. + 5. * self.rnd.next(); Some(at)
    }
    /// What the hands of number i do now
    pub fn drive(&mut self, i: usize, roads: &Roads, me: &Vehicle) -> Input {
        let attack = self.attack < 0.; let trail = &self.trail; let c = &mut self.cops[i]; let (at, v) = (c.car.pos, c.car.speed()); c.over = if c.car.y[1] < 0.4 { c.over + STEP } else { 0. };
        if c.back > 0. { c.back -= STEP; let side = dot(sub(me.pos, at), c.car.x); return Input { brake: 1., steer: if side > 0. { -0.8 } else { 0.8 }, ..Input::default() }; }
        let d = sub(me.pos, at); let far = len(d); let (aim, mut want);
        if far < 28. && d[1].abs() < 4. { let lead = (far / v.max(12.)).min(0.7); aim = add(me.pos, me.vel, lead); want = me.speed().abs() + if attack { 9. } else { 2.5 } + far * 0.35; }
        else {
            let on = trail.iter().enumerate().rev().map(|(k, p)| (k, len(sub(*p, at)))).filter(|q| q.1 < 12.).min_by(|a, b| a.1.total_cmp(&b.1)); c.plan -= STEP;
            let points: &[V3] = if let Some((k, _)) = on { c.plan = 0.; &trail[k..] } else { if c.plan <= 0. { c.plan = 1.5; c.way = route(roads, at, c.car.z, me.pos); } let k = c.way.iter().enumerate().map(|(k, p)| (k, len(sub(*p, at)))).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |q| q.0); &c.way[k..] };
            let look = 6. + v.max(0.) * 0.55; want = TOP; let mut s = 0.; let mut to = None; let mut last = at; let mut way: Option<V3> = None; let reach = v * v / 12. + 25.;
            for p in points { let q = sub(*p, last); let l = len(q); if l < 1.5 { continue; } s += l; let z = mulk(q, 1. / l); if let Some(w) = way { let bend = len(sub(z, w)) / l; if bend > 0.006 { want = want.min((GRIP / bend + 11. * (s - l)).sqrt().max(5.)); } } if s > 6. { way = Some(z); } last = *p; if to.is_none() && s >= look { to = Some(*p); } if s > reach { break; } }
            aim = to.unwrap_or(if points.is_empty() { me.pos } else { last });
        }
        let q = sub(aim, at); let side = dot(q, c.car.x).atan2(dot(q, c.car.z)); if side.abs() > 0.9 { want = want.min(9.); }
        let gas = clamp((want - v) * 0.35, 0., 1.); c.stuck = if v.abs() < 1. && gas > 0.3 && far > 7. { c.stuck + STEP } else { 0. }; if c.stuck > 1.2 { c.stuck = 0.; c.back = 1.3; c.tries += 1; } if far < 40. { c.tries = 0; }
        Input { gas, brake: clamp((v - want - 1.) * 0.2, 0., 1.), steer: clamp(side * 2.2, -1., 1.), hand: false, boost: far > 60. && side.abs() < 0.1 && want > v + 5., ram: false }
    }
}
/// The street nearest to a place: which one, how far along it, how far to the right
fn on(roads: &Roads, p: V3) -> Option<(u32, f64)> { roads.around(p[0], p[2], 40.).into_iter().filter(|q| roads.drives(q.0)).map(|(r, s)| { let (a, x) = roads.along(r, s, p); let a = clamp(a, 0., roads.roads[r as usize].long); (x.abs() + 2. * (roads.at(r, a).0[1] - p[1]).abs(), r, a) }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, q.2)) }
/// The shortest way over the streets, as points about 5 m apart; empty: there is none within 1.5 km
pub fn route(roads: &Roads, from: V3, z: V3, to: V3) -> Vec<V3> {
    let (Some((r0, a)), Some((r1, b))) = (on(roads, from), on(roads, to)) else { return vec![] }; let long = |r: u32| roads.roads[r as usize].long; let mm = |m: f64| (m * 1000.) as u64;
    let line = |r: u32, dir: i8, s0: f64, s1: f64, out: &mut Vec<V3>| { let n = ((s1 - s0).abs() / 5.).ceil().max(1.) as usize; for k in 0..=n { let s = mix(s0, s1, k as f64 / n as f64); let x = roads.lane(r, clamp(s, 0.5, long(r) - 0.5), if dir > 0 { 1 } else { 2 }, 0.).map_or(0., |l| l.mid); out.push(roads.beside(r, s, x).0); } };
    if r0 == r1 { let mut out = vec![]; line(r0, if b > a { 1 } else { -1 }, a, b, &mut out); return out; }
    let ahead = dot(roads.at(r0, a).1, z) >= 0.; let mut heap = BinaryHeap::new(); let mut best: HashMap<(u32, i8), (u64, Option<(u32, i8)>)> = HashMap::new(); for dir in [1i8, -1] { let cost = mm(if dir > 0 { long(r0) - a } else { a } + if (dir > 0) == ahead { 0. } else { 25. }); heap.push(Reverse((cost, r0, dir))); best.insert((r0, dir), (cost, None)); }
    let mut end = None; while let Some(Reverse((cost, r, dir))) = heap.pop() {
        if r == r1 { end = Some((r, dir)); break; } if cost > 1_500_000 { break; } if best.get(&(r, dir)).is_some_and(|q| q.0 < cost) { continue; }
        for (q, e) in roads.ways(r, (dir > 0) as u8) { let way = if e == 0 { 1i8 } else { -1 }; let more = cost + mm(if q == r1 { if way > 0 { b } else { long(q) - b } } else { long(q) }); if best.get(&(q, way)).is_none_or(|w| more < w.0) { best.insert((q, way), (more, Some((r, dir)))); heap.push(Reverse((more, q, way))); } }
    }
    let Some(mut k) = end else { return vec![] }; let mut all = vec![k]; while let Some(p) = best.get(&k).and_then(|q| q.1) { all.push(p); k = p; if all.len() > 400 { return vec![]; } } all.reverse();
    let mut out = vec![]; for (i, (r, dir)) in all.iter().enumerate() { let (s0, s1) = if *dir > 0 { (0., long(*r)) } else { (long(*r), 0.) }; line(*r, *dir, if i == 0 { a } else { s0 }, if i + 1 == all.len() { b } else { s1 }, &mut out); } out
}
/// The bits of the lamps on the roof (Stands::back, `lamp` in surface.glsl): on, and which half of them
pub fn beacon(time: f64, id: u64) -> u8 { let t = time * 3.2 + id as f64 * 0.37; 32 | if t.fract() < 0.5 { 64 } else { 128 } }
/// Straight on for the tests
pub fn chaser(id: u64, d: &crate::data::Drive, land: &dyn Land, at: V3, z: V3) -> Cop { let mut c = Vehicle::new(d, land); c.place(land, at, z[0].atan2(z[2]).to_degrees()); c.vel = mulk(z, FRESH); Cop::new(id, c) }

#[cfg(test)] mod tests { use super::*;
    #[test] fn only_a_hit_on_a_patrol_car_starts_it() {
        let mut p = Police::new(); assert_eq!(p.crash(2000., true, true), None); assert_eq!(p.crash(3000., false, true), None); assert_eq!(p.crash(3000., true, false), None); assert_eq!(p.crash(3000., true, true), Some(News::Chase)); assert_eq!(p.crash(30000., true, true), None);
        let mut p = Police::new(); assert_eq!(p.crash(6000., false, false), Some(News::Warned)); assert_eq!(p.crash(3000., false, false), Some(News::Chase)); let mut p = Police::new(); assert_eq!(p.crash(20000., false, false), Some(News::Chase));
    }
    #[test] fn a_warning_is_forgotten() { let mut p = Police::new(); p.crash(6000., false, false); p.watch([0.; 3], 0., 11.); assert_eq!(p.crash(3000., false, false), None); }
    #[test] fn away_for_ten_seconds_is_escaped() { let mut p = Police::new(); p.begin(); let mut t = 0.; let news = loop { t += 0.1; if let Some(n) = p.watch([t, 0., 0.], 20., 0.1) { break n; } assert!(t < 20.); }; assert_eq!(news, News::Escaped); assert!((9.9..10.4).contains(&t), "{t}"); assert!(!p.chase); assert_eq!(p.crash(9e4, true, true), None); }
}
