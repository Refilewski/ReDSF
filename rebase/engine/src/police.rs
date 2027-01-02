//! Police: when a chase begins and ends, where new cars come from and how they drive after the player. What it does to the city: patrol.rs.
//! The rules and their numbers are the game's (gamelogic/felony, WORLD.md, "Police"). Its "force" is the whole impulse of the contact in N s, like for the dares (`missions::Blow`). How the cars find their way and steer is ours: its program does that where scripts do not show it.
use crate::{collision::Land, math::*, roads::Roads, smoke::Random, vehicle::{Input, Vehicle, STEP}};
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

pub const FRONT: f64 = 2500.; pub const SIDE: f64 = 5000.; pub const ALWAYS: f64 = 20000.; const WARN: f64 = 10.; // how long a warning counts is ours
pub const MOST: usize = 3; const LOST: f64 = 100.; const HOLD: f64 = 25.; const SLOW: f64 = 10.; const LAST: f64 = 10.; /* caught: so long slow and near before the countdown of LAST */ const CATCH: f64 = 3.; /* new cars only so long after the start */ const FIRST: f64 = 120.; /* patrollerRadius: further away for 3 s, a car is lost */ const RADIUS: f64 = 400.; /* a patrol car this close joins before a new one is made */ pub const NEAR: f64 = RADIUS - 20.; pub const FRESH: f64 = 15.; const TRY: f64 = 30.;
/// What an escape pays (felony_feedback.lua, chapter 1: WORLD.md, "What an escape pays"): from 1000 one less every 29/120 s down to 250. shortcut: always chapter 1, ours has no story yet
pub const PAYS: (f64, f64, f64) = (1000., 250., 29. / 120.);
/* the circle after Shift: further from the hunted car (warning from CLOSE on) */ pub const CIRCLE: f64 = 500.; pub const CLOSE: f64 = 350.;
const APART: f64 = 3.; const KEPT: usize = 260; const GRIP: f64 = 7.5;
/// How the original's cars catch up, measured beside it on 2027-01-01 (compare/chase.py): up to 247 km/h, 40 m/s faster than the player at most, from standing to 120 km/h in 1.5 s, and as hard on the brakes when they have passed him
const TOP: f64 = 69.; const CLOSING: f64 = 40.; const PULL: f64 = 16.; const EASE: f64 = 14.; /* from here on it takes its place around the player */ const ROUND: f64 = 45.;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum News { Warned, Chase, Escaped, Caught, /* away from the hunted car too long */ Left }
/// A police car after the player: our own driving, with the car's own numbers. id: its number in the traffic
pub struct Cop { pub id: u64, pub car: Vehicle, way: Vec<V3>, plan: f64, stuck: f64, back: f64, /* how often it had to back out since it was last close */ tries: u32, pub over: f64, /* how long it has been further than RADIUS */ far: f64 }
impl Cop { pub fn new(id: u64, car: Vehicle) -> Cop { Cop { id, car, way: vec![], plan: 0., stuck: 0., back: 0., tries: 0, over: 0., far: 0. } } }
pub struct Police { pub cops: Vec<Cop>, pub chase: bool, /* what an escape now pays */ pub worth: f64, trail: Vec<V3>, /* seconds: a warning still counts; until a new car comes; nobody near; held; until the next try to ram */ warned: f64, next: f64, clear: f64, held: f64, attack: f64, /* after a chase nobody starts another one at once */ calm: f64, /* since the start of the chase */ time: f64, rnd: Random, /* the car the player left with Shift: its traffic id (0: not known) and place; until it is found, the newest id before it was left */ pub hunted: Option<(u64, V3)>, pub seek: Option<u64>, /* how far from it, and how long outside the circle */ gap: f64, away: f64, /* how it ended, and how long that is still said */ pub told: Option<(News, f64)>, /* they took the player's car: nobody gets back into it with Shift */ pub seized: bool, /* beyond the original (heat.rs): so many cars at once and for as long as the chase lasts, and the sum grows instead of running down; 0: the game's rules */ pub most: usize, /* a helicopter sees him: he does not get away */ pub eye: bool, /* Survival of split screen: so many of them ram him at the same time, 0: nobody does (the chase of free driving) */ pub rams: usize }
impl Default for Police { fn default() -> Police { Police::new() } }
impl Police {
    pub fn new() -> Police { Police { cops: vec![], chase: false, worth: 0., trail: vec![], warned: 0., next: 0., clear: 0., held: 0., attack: TRY, calm: 0., time: 0., rnd: Random(0x1F123BB5159A55E5), hunted: None, seek: None, gap: 0., away: 0., told: None, seized: false, most: 0, eye: false, rams: 0 } }
    /// The player's car and a patrol car met. force: N s; front: with the player's front; faster: was the player the faster one
    pub fn crash(&mut self, force: f64, front: bool, faster: bool) -> Option<News> {
        if self.chase || self.calm > 0. { return None; }
        if force >= ALWAYS || faster && (front && force >= FRONT || force >= SIDE) || self.warned > 0. && force >= FRONT { self.begin(); return Some(News::Chase); }
        if force >= SIDE { self.warned = WARN; return Some(News::Warned); } None
    }
    pub fn begin(&mut self) { (self.chase, self.worth, self.warned, self.clear, self.held, self.next, self.attack, self.time) = (true, PAYS.0, 0., 0., 0., 5., TRY, 0.); (self.hunted, self.seek, self.gap, self.away) = (None, None, 0., 0.); }
    /// Whole points of willpower an escape pays now
    pub fn pays(&self) -> u32 { self.worth.ceil() as u32 }
    /// Everybody goes back to the traffic
    pub fn end(&mut self) { self.chase = false; self.calm = 3.; self.trail.clear(); (self.hunted, self.seek, self.gap, self.away) = (None, None, 0., 0.); }
    /// The player has left the hunted car with Shift: so far from it, or high in Shift (the game's level 4 on). 10 s of that and the chase is over; caught and escaped wait meanwhile, and so does what an escape pays
    pub fn circle(&mut self, far: f64, high: bool, dt: f64) -> Option<News> { if !self.chase { return None; } self.gap = far; self.away = if far > CIRCLE || high { self.away + dt } else { 0. }; if self.away > LAST { self.end(); return Some(News::Left); } None }
    /// How far from the hunted car, and 0 to 1: how close the chase is to being over by the circle
    pub fn outside(&self) -> (f64, f64) { (self.gap, (self.away / LAST).clamp(0., 1.)) }
    /// The player's way, and is the chase over
    pub fn watch(&mut self, me: V3, fast: f64, dt: f64) -> Option<News> {
        self.warned -= dt; self.calm -= dt; if !self.chase { return None; } (self.gap, self.away) = (0., 0.);
        self.trace(me);
        self.time += dt; self.next -= dt * self.cars().saturating_sub(self.cops.len()) as f64; /* two missing, twice as fast */ self.attack -= dt; for c in &mut self.cops { c.far = if len(sub(c.car.pos, me)) > RADIUS { c.far + dt } else { 0. }; } if self.attack < -4. { self.attack = TRY; } let near = self.cops.iter().map(|c| len(sub(c.car.pos, me))).fold(f64::MAX, f64::min);
        self.clear = if near > LOST && self.time > LAST && !self.eye { self.clear + dt } else { 0. }; if self.clear == 0. && self.most == 0 { self.worth = (self.worth - dt / PAYS.2).max(PAYS.1); } /* escaping counts only 10 s after the start; it stands still while he gets away */ self.held = if near < HOLD && fast < SLOW { self.held + dt } else { 0. };
        if self.clear > LAST { self.end(); return Some(News::Escaped); } if self.held > CATCH + LAST { self.end(); return Some(News::Caught); } None
    }
    /// The player's way: those far behind drive along it
    pub fn trace(&mut self, me: V3) { if self.trail.last().is_some_and(|p| len(sub(*p, me)) > 40.) { self.trail.clear(); } if self.trail.last().is_none_or(|p| len(sub(*p, me)) > APART) { self.trail.push(me); if self.trail.len() > KEPT { self.trail.remove(0); } } }
    /// Cars that are lost: further than RADIUS for 3 s (the game's), or stuck far behind (ours: our driving gets stuck). They leave, and a new one may take their place
    pub fn lost(&self, me: V3) -> Vec<u64> { self.cops.iter().filter(|c| c.far > 3. || len(sub(c.car.pos, me)) > 120. && c.tries > 1).map(|c| c.id).collect() }
    /// 0 to 1: how close the player is to being caught, and to getting away
    pub fn state(&self) -> [f64; 2] { [self.held - CATCH, self.clear].map(|t| (t / LAST).clamp(0., 1.)) }
    /// The order at the start stays 7 s (primaryPromptShowTime), not the whole chase
    /// The end is said for 3 s (delayTime), then the player who was caught is thrown out into Shift. True: now
    pub fn tell(&mut self, dt: f64) -> bool { let Some((n, t)) = &mut self.told else { return false }; *t -= dt; if *t > 0. { return false; } let out = *n == News::Caught; self.told = None; out }
    pub fn orders(&self) -> bool { self.chase && self.time < 7. }
    /// Is it time for one more: fewer than MOST, only in the first 120 s, the wait over
    pub fn due(&self) -> bool { self.chase && self.cops.len() < self.cars() && (self.most > 0 || self.time < FIRST) && self.next <= 0. && self.hunted.is_none() }
    pub fn cars(&self) -> usize { if self.most > 0 { self.most } else { MOST } }
    /// One more came: the next one waits 5-10 s
    pub fn came(&mut self) { self.next = 5. + 5. * self.rnd.next(); }
    /// Is it time for one more, and where: behind on the player's way, or ahead or beside on a street where nobody looks (`from`). worn: unused (the game's rule with half of the damage is about the first police car, WORLD.md), kept for check.rs. Returns the place and which way it points
    pub fn wants(&mut self, roads: &Roads, me: V3, _worn: f64, seen: &dyn Fn(V3) -> bool) -> Option<(V3, V3)> {
        if !self.due() { return None; } let kind = self.from(); let good = |p: V3| { let d = len(sub(p, me)); (100. ..220.).contains(&d) && !seen(p) };
        // which way the player goes; ahead or beside: whichever is more (ours, the game does not say)
        let h = self.trail.windows(2).last().map(|w| norm([w[1][0] - w[0][0], 0., w[1][2] - w[0][2]])); let fits = |p: V3, k: u8| h.is_none_or(|h| { let d = sub(p, me); let along = d[0] * h[0] + d[2] * h[2]; let across = (d[0] * h[2] - d[2] * h[0]).abs(); if k == 1 { along > across } else { across >= along.abs() } });
        let behind = self.trail.windows(2).rev().find(|w| good(w[0])).map(|w| (w[0], norm(sub(w[1], w[0])))); let rnd = &mut self.rnd;
        let mut street = |k: u8| { let all = roads.around(me[0], me[2], 200.); for _ in 0..12 { if all.is_empty() { break; } let (r, s) = all[((rnd.next() * all.len() as f64) as usize).min(all.len() - 1)]; if !roads.drives(r) { continue; } let (p, t) = roads.at(r, s); if !good(p) || (p[1] - me[1]).abs() > 40. || k > 0 && !fits(p, k) { continue; } let z = if dot(t, sub(me, p)) > 0. { 1. } else { -1. }; let Some(l) = roads.lane(r, s, if z > 0. { 1 } else { 2 }, 0.) else { continue }; return Some((roads.beside(r, s, l.mid).0, mulk(t, z))); } None };
        // while the countdown of the escape runs only from behind
        let at = match kind { 0 if self.clear > 0. => behind, 0 => behind.or_else(|| street(0)), k => street(k).or(behind) }?;
        self.came(); Some(at)
    }
    /// From where the next one comes: 0 behind, 1 the front, 2 the side; behind and the front twice as often as the side, always behind while the countdown of the escape runs (the game's)
    fn from(&mut self) -> u8 { if self.clear > 0. { return 0; } let k = self.rnd.next() * 5.; if k < 2. { 0 } else if k < 4. { 1 } else { 2 } }
    /// What the hands of number i do now
    pub fn drive(&mut self, i: usize, roads: &Roads, me: &Vehicle) -> Input {
        let attack = self.attack < 0.; let trail = &self.trail; let c = &mut self.cops[i]; let (at, v) = (c.car.pos, c.car.speed()); c.over = if c.car.y[1] < 0.4 { c.over + STEP } else { 0. };
        if c.back > 0. { c.back -= STEP; let side = dot(sub(me.pos, at), c.car.x); return Input { brake: 1., steer: if side > 0. { -0.8 } else { 0.8 }, ..Input::default() }; }
        let d = sub(me.pos, at); let far = len(d); let (aim, mut want);
        let fast = len([me.vel[0], 0., me.vel[2]]); let ahead = if fast > 3. { norm([me.vel[0], 0., me.vel[2]]) } else { norm([me.z[0], 0., me.z[2]]) }; let left = [ahead[2], 0., -ahead[0]];
        // where it is, seen from the player: metres ahead and to the left
        let (on, off) = (-dot(d, ahead), -dot(d, left)); let side = if off.abs() > 1. { off.signum() } else if c.id % 2 == 0 { 1. } else { -1. };
        let rams = i < self.rams && far < 90. && d[1].abs() < 4.;
        if rams {
            // where he will be when they meet; one that is already in front of him brakes on his line (ramInFrontDistance)
            let front = on > 5. && dot(c.car.z, ahead) > 0.3;
            if front { let reach = 6. + v.max(0.) * 0.5; aim = add(me.pos, ahead, on + reach); want = if on < 30. { fast * 0.6 } else { fast * 0.9 }; }
            else { let meet = (far / len(sub(c.car.vel, me.vel)).max(8.)).min(1.5); aim = add(me.pos, me.vel, meet); want = (fast + 6. + far * 0.4).min(TOP); }
        }
        else if (far < ROUND || on < 0. && -on < 2. * ROUND && off.abs() < 9. && dot(c.car.z, ahead) > 0.9) && d[1].abs() < 4. {
            // its place: the first cuts him off, the second goes beside him, the third stays behind. Nobody pushes him along, except for the seconds of an attack, when the second one rams
            let ram = attack && i == 1; let (to, across) = match i % 3 { 0 => (9. + fast * 0.25, 0.), 1 => (1.5, if ram { 0. } else { side * if fast > 4. { 3. } else { 5. } }), _ => (-10. - fast * 0.15, 0.) };
            let gap = to - on; /* past him on the side it is on, never through him */ let past = i % 3 != 2 && !ram && on < 5. && on > -25.; let lane = if past { side * off.abs().clamp(3.2, 6.) } else { across };
            want = fast + if gap > 0. { (2. * EASE * gap).sqrt().min(CLOSING) } else { -(2. * 4. * -gap).sqrt() }; if i % 3 == 0 && gap.abs() < 6. { want = want.min(fast * 0.6); } /* still right behind him: it brakes in time instead of hitting him */ if !ram && on < -4. && off.abs() < 2.6 { want = want.min(fast + (2. * EASE * (-on - 8.).max(0.)).sqrt()); } if ram && far < 12. { want = fast + 6.; }
            want = want.max(0.); if fast < 2. && gap.abs() < 3. { want = 0.; }
            let reach = (4. + v.max(0.) * 0.45).min(if gap > 0. { gap.max(4.) } else { 30. }); aim = add(add(add(me.pos, ahead, on + reach), left, lane), me.vel, 0.1);
        }
        else {
            let on = trail.iter().enumerate().rev().map(|(k, p)| (k, len(sub(*p, at)))).filter(|q| q.1 < 12.).min_by(|a, b| a.1.total_cmp(&b.1)); c.plan -= STEP;
            let points: &[V3] = if let Some((k, _)) = on { c.plan = 0.; &trail[k..] } else { if c.plan <= 0. { c.plan = 1.5; c.way = route(roads, at, c.car.z, me.pos); } let k = c.way.iter().enumerate().map(|(k, p)| (k, len(sub(*p, at)))).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |q| q.0); &c.way[k..] };
            let look = 6. + v.max(0.) * 0.55; want = TOP; if far < 120. { want = want.min(fast + (2. * EASE * far).sqrt().min(CLOSING)); } let mut s = 0.; let mut to = None; let mut last = at; let mut way: Option<V3> = None; let reach = v * v / 12. + 25.;
            for p in points { let q = sub(*p, last); let l = len(q); if l < 1.5 { continue; } s += l; let z = mulk(q, 1. / l); if let Some(w) = way { let bend = len(sub(z, w)) / l; if bend > 0.006 { want = want.min((GRIP / bend + 11. * (s - l)).sqrt().max(5.)); } } if s > 6. { way = Some(z); } last = *p; if to.is_none() && s >= look { to = Some(*p); } if s > reach { break; } }
            aim = to.unwrap_or(if points.is_empty() { me.pos } else { last });
        }
        let q = sub(aim, at); let side = dot(q, c.car.x).atan2(dot(q, c.car.z)); if side.abs() > 0.9 { want = want.min(9.); }
        // what the engine and the brakes alone cannot do: less the faster it goes, only on its wheels and pointing where it wants to go
        if c.car.down >= 3 && side.abs() < 0.5 && v > -1. { let pull = if want > v + 3. && far > 15. { PULL * (1. - v / TOP).max(0.) } else if v > want + 3. { -PULL * 0.6 } else { 0. }; c.car.vel = add(c.car.vel, c.car.z, pull * STEP); }
        let gas = clamp((want - v) * 0.35, 0., 1.); c.stuck = if v.abs() < 1. && gas > 0.3 && (far > 7. || rams) { c.stuck + STEP } else { 0. }; if c.stuck > 1.2 { c.stuck = 0.; c.back = 1.3; c.tries += 1; } if far < 40. { c.tries = 0; }
        Input { gas, brake: clamp((v - want - 1.) * 0.2, 0., 1.), steer: clamp(side * 2.2, -1., 1.), hand: false, boost: far > 60. && side.abs() < 0.1 && want > v + 5., ram: false }
    }
}
/// The street nearest to a place: which one, how far along it, how far to the right
pub fn on(roads: &Roads, p: V3) -> Option<(u32, f64)> { roads.around(p[0], p[2], 40.).into_iter().filter(|q| roads.drives(q.0)).map(|(r, s)| { let (a, x) = roads.along(r, s, p); let a = clamp(a, 0., roads.roads[r as usize].long); (x.abs() + 2. * (roads.at(r, a).0[1] - p[1]).abs(), r, a) }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, q.2)) }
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
/// Straight on for the tests
pub fn chaser(id: u64, d: &crate::data::Drive, land: &dyn Land, at: V3, z: V3) -> Cop { let mut c = Vehicle::new(d, land); c.place(land, at, z[0].atan2(z[2]).to_degrees()); c.vel = mulk(z, FRESH); Cop::new(id, c) }

#[cfg(test)] mod tests { use super::*; use crate::collision::*; struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    /// A police car at a place, pointing north
    fn cop(at: V3) -> Option<Cop> { let dir = crate::data::need_game().ok()?; let d = crate::data::garage(&dir).unwrap().load(62, 0).unwrap().drive; Some(chaser(1, &d, &Flat, at, [0., 0., 1.])) }
    #[test] fn only_a_hit_on_a_patrol_car_starts_it() {
        let mut p = Police::new(); assert_eq!(p.crash(2000., true, true), None); assert_eq!(p.crash(3000., false, true), None); assert_eq!(p.crash(3000., true, false), None); assert_eq!(p.crash(3000., true, true), Some(News::Chase)); assert_eq!(p.crash(30000., true, true), None);
        let mut p = Police::new(); assert_eq!(p.crash(6000., false, false), Some(News::Warned)); assert_eq!(p.crash(3000., false, false), Some(News::Chase)); let mut p = Police::new(); assert_eq!(p.crash(20000., false, false), Some(News::Chase));
    }
    #[test] fn an_escape_pays_less_the_longer_it_takes() {
        let Some(_) = cop([5., 0., 0.]) else { return }; let near = || cop([5., 0., 0.]).unwrap(); // a police car 5 m away
        let mut p = Police::new(); p.begin(); assert_eq!(p.pays(), 1000); p.cops.push(near());
        for _ in 0..120 { p.watch([0.; 3], 20., 1. / 120.); } assert_eq!(p.pays(), 1000 - 4, "one less every 29/120 s while the police are near"); // 1 s: 4.14 steps
        p.cops.clear(); p.time = LAST; /* the escape counts by now */ let was = p.pays(); for _ in 0..600 { p.watch([0.; 3], 20., 1. / 120.); } assert_eq!(p.pays(), was, "it stands still while he gets away");
        p.begin(); p.cops.push(near()); for _ in 0..120 * 400 { p.watch([0.; 3], 20., 1. / 120.); } assert_eq!(p.pays(), 250, "never below the floor");
    }
    #[test] fn caught_after_three_and_ten_seconds() {
        let Some(c) = cop([5., 0., 0.]) else { return }; let mut p = Police::new(); p.begin(); p.cops.push(c); let mut t = 0.;
        let news = loop { t += 0.1; if let Some(n) = p.watch([0.; 3], 2., 0.1) { break n; } if (2.9..3.).contains(&t) { assert_eq!(p.state()[0], 0., "the countdown starts after 3 s"); } assert!(t < 20.); }; assert_eq!(news, News::Caught); assert!((12.9..13.4).contains(&t), "{t}");
    }
    #[test] fn new_cars_only_at_first_and_faster_when_more_are_missing() {
        let mut p = Police::new(); p.begin(); p.watch([0.; 3], 20., 1.6); assert!(!p.due()); p.watch([0.; 3], 20., 0.1); assert!(p.due(), "three missing: 5 s go by three times as fast");
        let mut p = Police::new(); p.begin(); p.time = 119.; p.next = 0.; assert!(p.due()); p.time = 121.; assert!(!p.due());
    }
    #[test] fn lost_further_than_400_m_for_3_s() { let Some(c) = cop([450., 0., 0.]) else { return }; let mut p = Police::new(); p.begin(); p.cops.push(c); p.watch([0.; 3], 20., 2.9); assert!(p.lost([0.; 3]).is_empty()); p.watch([0.; 3], 20., 0.2); assert_eq!(p.lost([0.; 3]), vec![1]); }
    #[test] fn new_cars_from_behind_while_the_countdown_runs() { let mut p = Police::new(); p.begin(); let mut n = [0; 3]; for _ in 0..10000 { n[p.from() as usize] += 1; } assert!(n.iter().all(|&k| k > 1800) && (1.8..2.2).contains(&(n[1] as f64 / n[2] as f64)) && (0.9..1.1).contains(&(n[0] as f64 / n[1] as f64)), "{n:?}"); p.clear = 1.; assert!((0..100).all(|_| p.from() == 0)); }
    #[test] fn away_from_the_hunted_car_for_ten_seconds_ends_it() {
        let mut p = Police::new(); p.begin(); for _ in 0..90 { assert_eq!(p.circle(600., false, 0.1), None); } assert_eq!(p.circle(400., false, 0.1), None); assert_eq!(p.outside().1, 0., "back inside: anew");
        for _ in 0..100 { assert_eq!(p.circle(600., false, 0.1), None); } assert_eq!(p.circle(600., false, 0.15), Some(News::Left)); assert!(!p.chase);
        p.begin(); let mut t = 0.; while p.circle(10., true, 0.1).is_none() { t += 0.1; } assert!((9.9..10.2).contains(&t), "high in Shift counts too: {t}"); p.begin(); p.hunted = Some((0, [0.; 3])); p.next = 0.; assert!(!p.due(), "no new cars meanwhile");
    }
    #[test] fn the_order_to_lose_them_goes_after_seven_seconds() { let mut p = Police::new(); assert!(!p.orders()); p.begin(); assert!(p.orders()); p.watch([0.; 3], 20., 6.9); assert!(p.orders()); p.watch([0.; 3], 20., 0.2); assert!(p.chase && !p.orders()); }
    #[test] fn who_is_caught_is_thrown_out_after_three_seconds() { for (n, out) in [(News::Caught, true), (News::Escaped, false)] { let mut p = Police::new(); p.told = Some((n, 3.)); assert!(!p.tell(2.9) && p.told.is_some()); assert_eq!(p.tell(0.2), out); assert!(p.told.is_none() && !p.tell(1.)); } }
    #[test] fn a_helicopter_that_sees_him_keeps_the_chase() { let mut p = Police::new(); p.begin(); p.eye = true; for _ in 0..600 { assert_eq!(p.watch([0.; 3], 20., 0.1), None); } p.eye = false; let mut t = 0.; while p.watch([0.; 3], 20., 0.1).is_none() { t += 0.1; assert!(t < 11.); } }
    #[test] fn with_levels_more_cars_and_the_sum_stays() { let mut p = Police::new(); p.begin(); p.most = 5; p.worth = 40.; p.time = 500.; p.next = 0.; assert!(p.due()); p.watch([0.; 3], 20., 1.); assert_eq!(p.worth, 40.); }
    #[test] fn a_warning_is_forgotten() { let mut p = Police::new(); p.crash(6000., false, false); p.watch([0.; 3], 0., 11.); assert_eq!(p.crash(3000., false, false), None); }
    #[test] fn away_for_ten_seconds_is_escaped() { let mut p = Police::new(); p.begin(); let mut t = 0.; let news = loop { t += 0.1; if let Some(n) = p.watch([t, 0., 0.], 20., 0.1) { break n; } assert!(t < 25.); }; assert_eq!(news, News::Escaped); assert!((19.9..20.4).contains(&t), "counts only 10 s after the start: {t}"); assert!(!p.chase); assert_eq!(p.crash(9e4, true, true), None); }
}
