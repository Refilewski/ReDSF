//! The driver of `--drive`, made for films (the user's wish, 2026-12-27: a powerful AI that drives and drifts for cinematics, sees the other cars, and hits neither them nor walls).
//! Ten times a second it drives the next three seconds in its head, in some 150 ways: a copy of the car with the game's own physics, on the real ground, among the traffic as it will be by then. Each way of driving is a `Plan`
//! (which side of the lane, how fast into the bend, when to pull the handbrake, how far sideways, how much gas); the one that gets the most points is driven, by the same hands that drove it in the head, so what was seen there also happens.
//! Points: metres made, time spent sideways in a bend. Off: walls, cars and what comes close to them, pavements, spins, ending up across the street or too fast for the next bend.
use crate::{collision::{hull, overlap, Land}, jobs, math::*, roads::{right, Roads}, smoke::Random, traffic::{turn, Thing, Traffic}, vehicle::{Input, Vehicle}};

/// Metres between two points of the way; how far it thinks ahead, in beats of 1/60 s; a look at the traffic every so many beats; new thoughts every so many
const STEP: f64 = 2.; const FAR: usize = 174; const LOOK: usize = 6; const THINK: usize = 6;
/// Ground under the lanes for people
const PAVEMENT: i32 = 21;

/// side: metres to the right of the lane; grip: how hard it dares to turn, m/s²; pace: 0 drives, 1 lets it roll, 2 brakes. A slide: to: to the left of the car (1), to the right (-1) or none (0), angle [rad], firm: how hard the wheel holds it, when it starts and ends, how long the handbrake
#[derive(Clone, Copy, Debug)] struct Plan { side: f64, grip: f64, pace: u8, to: f64, angle: f64, firm: f64, gas: f64, start: f64, end: f64, hand: f64 }
const CALM: Plan = Plan { side: 0., grip: 9., pace: 0, to: 0., angle: 0., firm: 2., gas: 1., start: 0., end: 0., hand: 0. };

/// The middle of our lane, a point every STEP metres, with directions
#[derive(Clone, Default)] struct Way(Vec<(V3, V3)>);
impl Way {
    fn at(&self, from: usize, s: f64) -> (V3, V3) { let n = self.0.len(); let i = (from + (s.max(0.) / STEP) as usize).min(n - 1); let j = (i + 1).min(n - 1); let k = (s.max(0.) / STEP).fract(); let (a, b) = (self.0[i], self.0[j]); if len(sub(a.0, b.0)) > 6. { return a; } (ease(a.0, b.0, k), norm(ease(a.1, b.1, k))) }
    /// Turn between two points, to the right positive
    fn bend(&self, i: usize, k: usize) -> f64 { let n = self.0.len(); let (a, b) = (self.0[i.min(n - 1)].1, self.0[(i + k).min(n - 1)].1); dot(b, right(a)).atan2(dot(a, b)) }
    fn off(&self, i: usize, p: V3) -> f64 { let w = self.0[i]; dot(sub(p, w.0), right(w.1)) }
    fn passed(&self, mut i: usize, p: V3) -> usize { while i + 2 < self.0.len() && dot(sub(p, self.0[i + 1].0), self.0[i + 1].1) > 0. { i += 1; } i }
    /// How fast it may be here, to make all bends of the next 90 m
    fn most(&self, i: usize, grip: f64, top: f64) -> f64 { let mut v = top; for k in 0..45 { let b = self.bend(i + k, 3).abs() / (3. * STEP); if b > 0.004 { v = v.min((grip / b + 2. * 6.5 * k as f64 * STEP).sqrt()); } } v }
}

pub struct Pilot { wild: f64, rnd: Random, way: Way, end: Option<(u32, f64, f64, f64)>, plan: Plan, since: usize, beat: usize, stuck: f64, back: f64, lost: f64, pub spent: f64, corner: (bool, f64), pub corners: [u32; 2], /* behind another car of a film: the way is given, and how fast it may go now; where all others will be, every LOOK beats */ led: bool, pub limit: Option<f64>, pub known: Option<Vec<Vec<Thing>>> }
impl Pilot {
    /// wild: 0 calm, 1 sideways round every corner that has room for it. name: another name, another way through the city
    pub fn new(wild: f64, name: &str) -> Pilot { let seed = name.bytes().fold(0xCBF29CE484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001B3)); let mut rnd = Random(seed | 1); for _ in 0..8 { rnd.next(); } Pilot { wild, rnd, way: Way::default(), end: None, plan: CALM, since: 0, beat: 0, stuck: 0., back: 0., lost: 0., spent: 0., corner: (false, 0.), corners: [0; 2], led: false, limit: None, known: None } }
    /// Drives along these points, wherever the roads go, and stops at their end
    pub fn after(&mut self, points: &[V3]) { let mut p: Vec<V3> = vec![]; for q in points { while let Some(l) = p.last().copied() { let d = sub(*q, l); let far = len(d); if far < STEP { break; } p.push(add(l, d, STEP / far)); } if p.is_empty() { p.push(*q); } } let n = p.len(); self.way = Way((0..n).map(|i| { let d = sub(p[(i + 1).min(n - 1)], p[i.saturating_sub(1)]); (p[i], norm([d[0], d[1], d[2] + if len(d) < 1e-6 { 1. } else { 0. }])) }).collect()); self.led = true; }
    /// Metres of that way still ahead
    pub fn left(&self) -> f64 { self.way.0.len() as f64 * STEP }
    /// Does it think in this beat? Then `known` is wanted
    pub fn thinks(&self) -> bool { self.beat % THINK == 0 }
    /// The beats after now for which `known` says where everybody is
    pub fn beats() -> impl Iterator<Item = usize> { (1..=FAR / LOOK).map(|k| k * LOOK) }
    fn top(&self) -> f64 { self.limit.unwrap_or(13. + 17. * self.wild) }
    /// Has to be told every sixtieth of a second. walkers: people on foot
    pub fn drive(&mut self, r: &Roads, land: &(dyn Land + Sync), c: &Vehicle, traffic: &Traffic, walkers: &[Thing]) -> Input {
        const DT: f64 = 1. / 60.; self.follow(r, c.pos, norm([c.z[0], 0., c.z[2]]), DT); let v = c.speed(); if self.way.0.len() < 8 { return Input { brake: if v > 1. { 0.6 } else { 0. }, ..Input::default() }; }
        if self.beat % THINK == 0 { let t = std::time::Instant::now(); self.think(r, land, c, traffic, walkers); self.spent += t.elapsed().as_secs_f64(); } self.beat += 1; let input = act(&self.way, 0, &self.plan, c, self.since, self.top()); self.since += 1;
        // how many corners, how many of them sideways
        let go = c.vel[0].hypot(c.vel[2]); let slip = if go > 5. { dot(c.vel, c.x).atan2(dot(c.vel, c.z)).abs() } else { 0. }; if self.way.bend(0, 7).abs() > 0.3 { self.corner = (true, self.corner.1.max(slip)); } else if self.corner.0 { if self.way.bend(0, 3).abs() < 0.1 { self.corners[0] += 1; if self.corner.1.max(slip) > 0.3 { self.corners[1] += 1; } self.corner = (false, 0.); } else { self.corner.1 = self.corner.1.max(slip); } }
        if len(c.vel) < 1. { self.stuck += DT; } else { self.stuck = 0.; } if self.stuck > 3. { self.back = 1.4; self.stuck = 0.; } if self.back > 0. { self.back -= DT; return Input { gas: 0., brake: 1., steer: -input.steer, hand: false, boost: false, ram: false }; } input
    }
    /// Drops what lies behind and finds out how it goes on
    fn follow(&mut self, r: &Roads, pos: V3, flat: V3, dt: f64) {
        if self.way.0.len() > 2 { let i = self.way.passed(0, pos); self.way.0.drain(..i); } if self.led { return; }
        let astray = self.way.0.first().is_none_or(|w| self.way.off(0, pos).abs() > 16. || dot(w.1, flat) < -0.2 || (w.0[1] - pos[1]).abs() > 8.); self.lost = if astray { self.lost + dt } else { 0. };
        if self.way.0.is_empty() || self.lost > 1.5 { self.lost = 0.; self.way.0.clear(); let mut best = 1e9; self.end = None; for (id, s) in r.around(pos[0], pos[2], if self.beat == 0 { 90. } else { 30. }) { if !r.drives(id) { continue; } let long = r.roads[id as usize].long; let mut s = s; for _ in 0..3 { let (p, t) = r.at(id, s); s = clamp(s + dot(sub(pos, p), t), 0., long); }
            let (p, t) = r.at(id, s); let along = dot(t, flat); let dir = if along < 0. { -1. } else { 1. }; let x = dot(sub(pos, p), right(t)); let Some(l) = r.lane(id, s, if dir > 0. { 1 } else { 2 }, x) else { continue }; let q = sub(r.beside(id, s, l.mid).0, pos); if q[1].abs() > 6. { continue; } let cost = len(q) + 25. * (1. - along.abs()); if cost < best { best = cost; self.end = Some((id, s, l.mid, dir)); } } }
        while self.way.0.len() < 75 {
            let Some((id, s, x, dir)) = self.end else { return }; let long = r.roads[id as usize].long; let on = s + dir * STEP; if (0.0..=long).contains(&on) { let x = r.lane(id, on, if dir > 0. { 1 } else { 2 }, x).map_or(x, |l| x + clamp(l.mid - x, -0.2, 0.2)); let (p, t) = r.beside(id, on, x); self.way.0.push((p, mulk(t, dir))); self.end = Some((id, on, x, dir)); continue; }
            // a crossing: rather round a corner when it is wild, never back, not into a street without a way out
            let end = (dir > 0.) as u8; let (p, t) = r.beside(id, if dir > 0. { long } else { 0. }, x); let t = mulk(t, dir); let mut all: Vec<_> = r.ways(id, end).into_iter().filter(|n| n.0 != id).filter_map(|n| { let (bow, side) = turn(r, p, t, n, x * dir)?; let k = dot(bow.at(bow.long).1, t); let open = !r.ways(n.0, 1 - n.1).is_empty(); Some((if k < -0.5 { 1e-4 } else if k > 0.8 { 1. } else { 0.5 + 2.5 * self.wild } * if open { 1. } else { 1e-3 }, n, bow, side)) }).collect();
            if all.is_empty() { self.end = None; return; } let mut pick = self.rnd.next() * all.iter().map(|a| a.0).sum::<f64>(); let i = all.iter().position(|a| { pick -= a.0; pick < 0. }).unwrap_or(0); let (_, n, bow, side) = all.swap_remove(i); let mut s = 0.; while s < bow.long { self.way.0.push(bow.at(s)); s += STEP; } self.end = Some((n.0, if n.1 == 0 { 0. } else { r.roads[n.0 as usize].long }, side, if n.1 == 0 { 1. } else { -1. }));
        }
    }
    fn think(&mut self, r: &Roads, land: &(dyn Land + Sync), c: &Vehicle, traffic: &Traffic, walkers: &[Thing]) {
        // where the others will be, when we go on as we do now
        let me = |c: &Vehicle| Thing { at: add(c.pos, c.z, (c.lo[2] + c.hi[2]) / 2.), long: (c.hi[2] - c.lo[2]) / 2., wide: (c.hi[0] - c.lo[0]) / 2., z: c.z, vel: c.vel }; let mut mine = Vec::with_capacity(FAR); { let mut q = c.clone(); let mut i = 0; for k in 0..FAR { let input = act(&self.way, i, &self.plan, &q, self.since + k, self.top()); for _ in 0..4 { q.step(land, input); } i = self.way.passed(i, q.pos); mine.push(me(&q)); } }
        let others = self.known.take().unwrap_or_else(|| traffic.foretell(r, land, &mine, walkers, LOOK, 120.));
        let old = Plan { start: self.plan.start - self.since as f64 / 60., end: self.plan.end - self.since as f64 / 60., hand: self.plan.hand - self.since as f64 / 60., ..self.plan }; let mut all = vec![old];
        for side in [0., -2.2, 2.2, -4.4, 4.4] { for pace in 0..3 { all.push(Plan { side, pace, ..CALM }); } } let mut n = || self.rnd.next(); let v = len(c.vel);
        // the next bend worth a slide
        let bend = (0..((v * 1.7 + 12.) / STEP) as usize).map(|i| self.way.bend(i, 7)).find(|b| b.abs() > 0.27); let mut one = |to: f64| { let mut p = Plan { side: (n() + n() - 1.) * 5., grip: 7. + 20. * n(), ..CALM }; if to != 0. { let start = 1.1 * n() - 0.2; let hand = (n() * 1.1 - 0.25).max(0.); p = Plan { to, angle: 0.25 + 0.75 * n(), firm: 1. + 3. * n(), gas: 0.45 + 0.6 * n(), start, end: start + 0.5 + 2.4 * n(), hand: start + hand, ..p }; } p };
        for i in 0..110 { let to = bend.map_or(0., |b| if i % 4 == 0 { 0. } else { -b.signum() }); all.push(one(to)); }
        for _ in 0..30 { let mut w = |x: f64, by: f64| x + (n() + n() - 1.) * by; all.push(Plan { side: w(old.side, 1.5), grip: w(old.grip, 4.).max(5.), angle: clamp(w(old.angle, 0.25), 0.2, 1.05), firm: clamp(w(old.firm, 0.8), 0.6, 5.), gas: clamp(w(old.gas, 0.25), 0.2, 1.), start: old.start, end: w(old.end, 0.5), hand: w(old.hand, 0.15), pace: old.pace, to: old.to }); }
        let (way, top, wild) = (&self.way, self.top(), self.wild); let points = jobs::all(all.len(), |i| play(way, land, c, &others, &all[i], top, wild) + if i == 0 { 1.5 } else { 0. }); let i = (0..all.len()).max_by(|a, b| points[*a].total_cmp(&points[*b])).unwrap_or(0);
        self.plan = all[i]; self.since = 0;
    }
}

/// What the hands and feet do under a plan, `t` beats after it was made. The same for the thought and for the deed
fn act(way: &Way, i: usize, p: &Plan, c: &Vehicle, t: usize, top: f64) -> Input {
    let t = t as f64 / 60.; let go = c.vel[0].hypot(c.vel[2]); let (ahead, dir) = way.at(i, 5. + go * 0.45); let far = 5. + go * 0.45; let goal = sub(add(ahead, right(dir), blend(way.off(i, c.pos), p.side, far, go)), c.pos); let to = dot(goal, c.x).atan2(dot(goal, c.z));
    let slip = if go > 3. { dot(c.vel, c.x).atan2(dot(c.vel, c.z)) } else { 0. }; let sliding = p.to != 0. && t >= p.start && t < p.end; let most = way.most(i, p.grip, if way.off(i, c.pos).abs() > 9. { 11. } else { top });
    if sliding { let course = (to - slip + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI; let steer = clamp(p.firm * (slip + p.to * p.angle) + 0.8 * course - c.ang[1] * 0.1, -1., 1.); return Input { gas: if go < most + 5. { p.gas } else { 0.15 }, brake: 0., steer, hand: t < p.hand, boost: false, ram: false }; }
    let v = c.speed(); let steer = clamp(to * 3. - c.ang[1] * 0.12, -1., 1.); let brake = if p.pace == 2 { if v > 0.5 { 1. } else { 0. } } else if v > most + 3. { clamp((v - most) / 8., 0.3, 1.) } else if p.pace == 1 && v > 4. { 0.12 } else { 0. };
    Input { gas: if brake > 0. || p.pace > 0 { 0. } else if v < most { 1. } else { 0.2 }, brake, steer, hand: false, boost: false, ram: false }
}

/// Drives a plan in the head: how good is it
fn play(way: &Way, land: &dyn Land, c: &Vehicle, others: &[Vec<Thing>], p: &Plan, top: f64, wild: f64) -> f64 {
    let mut c = c.clone(); let mut i = 0; let mut points = 0.; let (l, h) = (c.lo, c.hi); let left = |k: usize| 1.25 - k as f64 / FAR as f64; let mut slip = 0f64;
    for k in 0..FAR {
        let input = act(way, i, p, &c, k, top); for _ in 0..4 { c.step(land, input); if c.blows.iter().any(|b| b.2 > 0.5 && b.1[1].abs() < 0.7) { return points - 400. * left(k); } } i = way.passed(i, c.pos); if k % LOOK != LOOK - 1 { continue; }
        let go = c.vel[0].hypot(c.vel[2]); slip = if go > 3. { dot(c.vel, c.x).atan2(dot(c.vel, c.z)) } else { 0. }; let side = way.off(i, c.pos).abs(); let bend = way.bend(i.saturating_sub(3), 9).abs(); let dt = LOOK as f64 / 60.;
        // sideways is worth most in a bend; a spin nothing
        let much = clamp((slip.abs() - 0.12) / 0.5, 0., 1.) * clamp((go - 5.) / 6., 0., 1.); points += dt * wild * much * if bend > 0.25 { 34. } else { 3. }; if slip.abs() > 1.2 && go > 4. { points -= 60. * dt; } if go < 4. { points -= 8. * dt; } points -= dt * (side - 1.5).max(0.) * 1.1 + dt * clamp(side - 7., 0., 4.) * 10.;
        points -= dt * 3. * c.wheels.iter().filter(|w| w.ground.is_some_and(|g| g.kind == PAVEMENT)).count() as f64; if c.down == 0 { points -= 2. * dt; }
        // the others, with some air around them that grows with the time: nobody knows the future
        let room = |m: f64| hull([[l[0] - m, l[2] - m], [h[0] + m, l[2] - m], [h[0] + m, h[2] + m], [l[0] - m, h[2] + m]].map(|[a, b]| { let q = add(add(c.pos, c.x, a), c.z, b); [q[0], q[2]] }).to_vec()); let mut own: Option<[Vec<crate::collision::P2>; 2]> = None;
        for o in &others[(k / LOOK).min(others.len() - 1)] { let d = sub(o.at, c.pos); if d[1].abs() > 4. || d[0] * d[0] + d[2] * d[2] > 140. { continue; } let own = own.get_or_insert_with(|| [room(0.35 + 0.25 * k as f64 / FAR as f64), room(1.1)]); let s = right(o.z); let it = hull([[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[a, b]| { let q = add(add(o.at, s, a * o.wide), o.z, b * o.long); [q[0], q[2]] }).to_vec()); if overlap(&own[0], &it).is_some() { return points - 400. * left(k); } if overlap(&own[1], &it).is_some() { points -= 14. * dt; } }
    }
    // how it stands at the end: along the street, in the lane, not too fast for what comes
    let w = way.0[i]; let made = i as f64 * STEP + dot(sub(c.pos, w.0), w.1); let go = c.vel[0].hypot(c.vel[2]); let course = if go > 3. { dot(c.vel, right(w.1)).atan2(dot(c.vel, w.1)).abs() } else { 0.5 }; let nose = dot(c.z, right(w.1)).atan2(dot(c.z, w.1)).abs(); let bend = way.bend(i, 7).abs();
    points + made * 0.9 - 14. * (course - 0.15).max(0.) - 8. * (nose - if bend > 0.3 { 0.9 } else { 0.3 }).max(0.) - 5. * (go - way.most(i, 13., top)).max(0.) - 2. * (way.off(i, c.pos).abs() - 3.5).max(0.) - 3. * (slip.abs() - 0.8).max(0.)
}
/// The way from where it is over to the wished side: over as many metres as the speed needs
fn blend(from: f64, to: f64, s: f64, v: f64) -> f64 { let k = clamp(s / (v * 1.15).max(9.), 0., 1.); from + (to - from) * k * k * (3. - 2. * k) }
