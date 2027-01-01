//! Who sits in the cars that a mission drives, and in the player's own while the scripts hold it. The scripts say where and how fast at
//! most (ActiveLifeAI); how a car gets there is ours, because the game's driving lies in its program and was not read.
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};
use crate::{
    math::*,
    roads::Roads,
    vehicle::{Input, Vehicle, STEP},
};

/// Two thirds of g: what the bends are taken with; 6 m/s² to slow down before them
const GRIP: f64 = 7.;
const SLOW: f64 = 12.;

/// Where to
pub enum Course<'a> {
    /// over the streets
    To(V3),
    /// along this line; the number tells one line from another
    Along(u64, &'a [V3]),
}

#[derive(Default)]
pub struct Chauffeur {
    line: Option<u64>,
    way: Vec<V3>,
    at: usize,
    goal: Option<V3>,
    plan: f64,
    stuck: f64,
    back: f64,
}

impl Chauffeur {
    /// The end is no reason to stop
    pub fn drive(&mut self, roads: &Roads, car: &Vehicle, course: Course, top: f64) -> Input {
        let mut own = std::mem::take(&mut self.way);
        let line = match course {
            Course::To(goal) => {
                self.plan -= STEP;
                let strayed = own.get(self.at).is_none_or(|p| len(sub(*p, car.pos)) > 25.);
                let moved = self.goal.is_none_or(|g| len(sub(g, goal)) > 15.);
                if self.line.take().is_some() || self.goal.is_none() || (moved || strayed) && self.plan <= 0. {
                    self.goal = Some(goal);
                    self.plan = 1.;
                    own = way(roads, car.pos, car.z, goal);
                    self.at = 0;
                }
                &own[..]
            }
            Course::Along(id, line) => {
                if self.line != Some(id) {
                    self.line = Some(id);
                    self.at = (0..line.len()).min_by(|&a, &b| len(sub(line[a], car.pos)).total_cmp(&len(sub(line[b], car.pos)))).unwrap_or(0);
                }
                line
            }
        };
        let input = self.steer(car, line, top);
        self.way = own;
        input
    }
    fn steer(&mut self, car: &Vehicle, line: &[V3], top: f64) -> Input {
        let Some(&goal) = line.get((self.at + 3).min(line.len().saturating_sub(1))) else {
            return Input { hand: true, ..Default::default() };
        };
        let v = car.speed();
        if self.back > 0. {
            self.back -= STEP;
            let side = dot(sub(goal, car.pos), car.x);
            return Input { brake: 1., steer: if side > 0. { -0.8 } else { 0.8 }, ..Default::default() };
        }
        let near = |k: usize| len(sub(line[k], car.pos));
        let end = line.len().min(self.at + 30);
        self.at = (self.at..end).min_by(|&a, &b| near(a).total_cmp(&near(b))).unwrap_or(self.at);
        let look = 7. + 0.45 * v.max(0.);
        let (mut want, mut s, mut aim, mut last, mut dir) = (top, 0., None, car.pos, None::<V3>);
        let reach = v * v / SLOW + 30.;
        for p in &line[self.at.min(line.len())..] {
            let q = sub(*p, last);
            let l = len(q);
            if l < 1.5 { continue; }
            s += l;
            let z = mulk(q, 1. / l);
            if let Some(w) = dir {
                let bend = len(sub(z, w)) / l.max(4.);
                if bend > 0.004 { want = want.min((GRIP / bend + SLOW * (s - l)).sqrt().max(6.)); }
            }
            if s > 8. { dir = Some(z); }
            last = *p;
            if aim.is_none() && s >= look { aim = Some(*p); }
            if s > reach { break; }
        }
        let q = sub(aim.unwrap_or(last), car.pos);
        let side = dot(q, car.x).atan2(dot(q, car.z));
        if side.abs() > 0.9 { want = want.min(9.); }
        let gas = clamp((want - v) * 0.5, 0., 1.);
        self.stuck = if v.abs() < 1. && gas > 0.3 { self.stuck + STEP } else { 0. };
        if self.stuck > 1.5 { (self.stuck, self.back) = (0., 1.3); }
        Input {
            gas,
            brake: clamp((v - want - 1.) * 0.2, 0., 1.),
            steer: clamp(2.6 * side - 0.12 * car.ang[1], -1., 1.),
            ..Default::default()
        }
    }
}

/// The street nearest to a place, also one that the traffic does not use: slip roads, alleys, yards
fn on(roads: &Roads, p: V3) -> Option<(u32, f64)> {
    let all = roads.around(p[0], p[2], 40.).into_iter().map(|(r, s)| {
        let a = clamp(roads.along(r, s, p).0, 0., roads.roads[r as usize].long);
        let q = sub(roads.at(r, a).0, p);
        (q[0].hypot(q[2]) + 2. * q[1].abs(), r, a)
    });
    all.min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, q.2))
}
/// Over the streets, the shortest way. Where they make a great detour, or none leads there, straight on. The last metres always are
fn way(roads: &Roads, from: V3, z: V3, to: V3) -> Vec<V3> {
    let mut out = route(roads, from, z, to).unwrap_or_default();
    let long: f64 = out.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
    if long > 2.5 * len(sub(to, from)) + 150. { out.clear(); }
    let at = out.last().copied().unwrap_or(from);
    let n = (len(sub(to, at)) / 5.).ceil() as usize;
    out.extend((1..=n).map(|k| ease(at, to, k as f64 / n as f64)));
    smooth(out)
}
fn route(roads: &Roads, from: V3, z: V3, to: V3) -> Option<Vec<V3>> {
    let ((r0, a), (r1, b)) = (on(roads, from)?, on(roads, to)?);
    let long = |r: u32| roads.roads[r as usize].long;
    let line = |r: u32, a: f64, b: f64| {
        let n = ((b - a).abs() / 5.).ceil().max(1.) as usize;
        (0..=n).map(move |k| {
            let s = mix(a, b, k as f64 / n as f64);
            // in the lane nearest to the middle of the street, where it has lanes
            let x = roads.lane(r, clamp(s, 0.5, long(r) - 0.5), if b > a { 1 } else { 2 }, 0.).map_or(0., |l| l.mid);
            roads.beside(r, s, x).0
        })
    };
    if r0 == r1 { return Some(line(r0, a, b).collect()); }
    let mm = |m: f64| (m * 1000.) as u64;
    let ahead = dot(roads.at(r0, a).1, z) >= 0.;
    let mut heap = BinaryHeap::new();
    let mut best: HashMap<(u32, bool), (u64, (u32, bool))> = HashMap::new();
    for with in [true, false] {
        let cost = mm(if with { long(r0) - a } else { a } + if with == ahead { 0. } else { 60. });
        heap.push(Reverse((cost, r0, with)));
        best.insert((r0, with), (cost, (r0, with)));
    }
    let end = loop {
        let Reverse((cost, r, with)) = heap.pop()?;
        if r == r1 { break (r, with); }
        if cost > 3_000_000 { return None; }
        if best[&(r, with)].0 < cost { continue; }
        let q = &roads.roads[r as usize];
        for (next, e) in q.plain[with as usize].iter().chain(&q.met[with as usize]).copied() {
            let key = (next, e == 0);
            let more = cost + mm(if next == r1 { if key.1 { b } else { long(next) - b } } else { long(next) });
            if best.get(&key).is_none_or(|w| more < w.0) {
                best.insert(key, (more, (r, with)));
                heap.push(Reverse((more, next, key.1)));
            }
        }
    };
    let mut all = vec![end];
    while all[all.len() - 1].0 != r0 { all.push(best[&all[all.len() - 1]].1); }
    let n = all.len();
    let mut out = vec![];
    for (i, (r, with)) in all.into_iter().rev().enumerate() {
        let (s0, s1) = if with { (0., long(r)) } else { (long(r), 0.) };
        join(&mut out, line(r, if i == 0 { a } else { s0 }, if i + 1 == n { b } else { s1 }).collect());
    }
    Some(out)
}
/// The next street. Its first point can lie beside the last street or behind its end: then the end is left out, so that nobody turns back
fn join(out: &mut Vec<V3>, next: Vec<V3>) {
    let Some(&to) = next.first() else { return };
    while let [.., a, b] = out[..] {
        if out.len() < 4 || len(sub(to, b)) > 60. || dot(sub(to, b), norm(sub(b, a))) > 12. { break; }
        out.pop();
    }
    out.extend(next);
}
/// The streets of a route of the game, by name, along the way they were drawn or against it
pub fn streets(roads: &Roads, names: &[(String, bool)]) -> Option<Vec<V3>> {
    let mut out = vec![];
    for (name, with) in names {
        let r = roads.roads.iter().position(|r| r.name == *name)?;
        let long = roads.roads[r].long;
        let n = (long / 5.).ceil().max(1.) as usize;
        join(&mut out, (0..=n).map(|k| { let s = long * k as f64 / n as f64; roads.at(r as u32, if *with { s } else { long - s }).0 }).collect());
    }
    Some(smooth(out))
}
/// Corners of crossings as bends: each point moves towards the middle of its neighbours
fn smooth(mut p: Vec<V3>) -> Vec<V3> {
    p.dedup_by(|a, b| len(sub(*a, *b)) < 1.);
    for _ in 0..6 {
        let was = p.clone();
        for i in 1..p.len().saturating_sub(1) {
            p[i] = ease(was[i], ease(was[i - 1], was[i + 1], 0.5), 0.6);
        }
    }
    p
}
