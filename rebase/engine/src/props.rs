//! Small things on the streets that a car knocks over: bollards, bins, lamp posts, phone boxes, signs. In the game's files they are separate models of the material `prop_*` without any collision; that these are the ones it knocks over is a guess from that.
//! Masses, the speed they cost (3-6 km/h each, seen in the recordings) and how they fly are ours. A thing that lies stays so until its part of the city is read again.
use crate::{collision::{hull, overlap, Land, P2}, map::Spot, math::*, vehicle::Vehicle};
use std::collections::HashMap;

const SQUARE: f64 = 8.; const BEAT: f64 = 1. / 120.;
/// Speed (m/s) needed to break a thing off, and what the breaking alone costs
const BREAKS: f64 = 1.5; const COST: f64 = 0.7;
/// A thing that was knocked over. turn: where the axes of the world went; own: its sides before that; from: its middle then
struct Body { from: V3, at: V3, turn: [V3; 3], own: [V3; 3], half: V3, vel: V3, ang: V3, mass: f64, age: f64, still: f64, sleeps: bool, told: bool, /* stands again: forgotten after the next look */ back: bool, /* since it last made a sound, and the hardest blow of this beat (N·s) */ quiet: f64, blow: f64 }
/// For the picture: which one, its middle before and now, how it is turned, has it come to rest
pub struct Moved { pub cell: usize, pub n: u32, pub from: V3, pub at: V3, pub turn: [V3; 3], pub rests: bool }
pub struct Props { all: Vec<Spot>, grid: HashMap<(i32, i32), Vec<u32>>, down: HashMap<u32, Body>, rest: f64, /* where water shoots up, since when */ jets: Vec<(u32, V3, f64)> }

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

impl Props {
    pub fn new(all: Vec<Spot>) -> Props {
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, s) in all.iter().enumerate() { let f = s.foot(); let span = |k: usize| { let q = f.iter().map(|p| p[k]); ((q.clone().fold(f64::MAX, f64::min) / SQUARE).floor() as i32, (q.fold(f64::MIN, f64::max) / SQUARE).floor() as i32) }; let (x, z) = (span(0), span(1)); for x in x.0..=x.1 { for z in z.0..=z.1 { grid.entry((x, z)).or_default().push(i as u32); } } }
        Props { all, grid, down: HashMap::new(), rest: 0., jets: vec![] }
    }
    pub fn count(&self) -> usize { self.all.len() } pub fn spots(&self) -> &[Spot] { &self.all }
    fn near(&self, p: V3, r: f64) -> Vec<u32> { let at = |v: f64| (v / SQUARE).floor() as i32; let mut out = vec![]; for x in at(p[0] - r)..=at(p[0] + r) { for z in at(p[2] - r)..=at(p[2] + r) { out.extend(self.grid.get(&(x, z)).into_iter().flatten()); } } out.sort(); out.dedup(); out }
    /// What an outline between two heights runs into with this speed. slows: hears where, which way the thing stands from the car, how much of the speed (m/s) is lost, how hard it was (N·s); standing: is it met too slowly to break
    fn meet(&mut self, body: &[P2], mid: V3, r: f64, low: f64, high: f64, vel: V3, mass: f64, slows: &mut dyn FnMut(V3, V3, f64, f64, Option<f64>, u8)) {
        let fast = vel[0].hypot(vel[2]); if fast < 0.05 { return; }
        for i in self.near(mid, r) {
            let s = &self.all[i as usize];
            if let Some(b) = self.down.get_mut(&i) { // lies there: it is pushed along
                if fast < 2. || b.age < 0.35 && !b.sleeps || len(sub(b.at, mid)) > r + len(b.half) { continue; } let c = b.corners(); if c.iter().all(|p| p[1] > high || p[1] < low - 0.4) { continue; }
                let Some(o) = overlap(body, &hull(c.iter().map(|p| [p[0], p[2]]).collect())) else { continue }; let d = norm(add([vel[0] / fast, 0.12, vel[2] / fast], [o.n[0], 0., o.n[1]], -0.4)); let at = [o.at[0], b.at[1], o.at[1]]; let r = sub(at, b.at); let gap = fast * 0.85 - dot(b.speed(r), d); if gap < 0.5 { continue; }
                let j = gap / b.gives(r, d); b.push(r, mulk(d, j)); (b.age, b.still, b.sleeps, b.told) = (0., 0., false, false); slows(at, d, (j / mass).min(0.3), j, None, s.kind); continue;
            }
            let base = s.m[3][1] + s.lo[1]; let tall = s.hi[1] - s.lo[1]; if base > high || base + tall < low || base + tall < low + 0.05 { continue; } let Some(o) = overlap(body, &s.foot()) else { continue }; let n = [-o.n[0], 0., -o.n[1]]; let into = dot(vel, n); if into <= 0. { continue; }
            let at = [o.at[0], base + (tall * 0.6).min(0.55), o.at[1]]; if fast < BREAKS { slows(at, n, 0., 0., Some(o.depth), s.kind); continue; }
            let mid = s.middle(); let mut b = Body { from: mid, at: mid, turn: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], own: [0, 1, 2].map(|k| norm(s.m[k])), half: [0, 1, 2].map(|k| (s.hi[k] - s.lo[k]) / 2. * len(s.m[k])), vel: [0.; 3], ang: [0.; 3], mass: s.mass(), age: 0., still: 0., sleeps: false, told: false, back: false, quiet: 0., blow: 0. };
            let d = norm(add([vel[0] / fast, 0.1, vel[2] / fast], n, 0.5)); let r = sub(at, mid); let j = fast * 1.1 / b.gives(r, d); b.push(r, mulk(d, j)); self.down.insert(i, b); if s.wet { self.jets.push((i, [mid[0], base, mid[2]], 0.)); } slows(at, n, (COST + j / mass).min(fast * 0.8), j, None, s.kind);
        }
    }
    /// The player's car. Returns where it hit something, how hard and of what material, for the sound
    pub fn car(&mut self, c: &mut Vehicle) -> Vec<(V3, f64, u8)> {
        let under = c.under(); let body = hull(under.iter().map(|p| [p[0], p[2]]).collect()); let low = under.iter().fold(f64::MAX, |a, p| a.min(p[1])); let (mid, vel, mass) = (c.pos, c.vel, c.mass); let (mut out, mut hits) = (vec![], vec![]);
        self.meet(&body, mid, 5., low, mid[1] + c.hi[1], vel, mass, &mut |at, n, less, j, stands, kind| hits.push((at, n, less, j, stands, kind)));
        for (at, n, less, j, stands, kind) in hits {
            if let Some(depth) = stands { c.solve([at[0], c.pos[1], at[2]], mulk(n, -1.), depth); continue; }
            let v = c.vel; let fast = v[0].hypot(v[2]); if fast > 0.1 { let k = (less / fast).min(0.8); c.vel = [v[0] * (1. - k), v[1], v[2] * (1. - k)]; }
            if less >= COST * 0.5 { let r = sub(at, c.pos); let own = |v: V3| [dot(v, c.x), dot(v, c.y), dot(v, c.z)]; let b = (add(own(r), c.com, 1.), own(mulk(n, -1.)), less * 1.6); c.blows.push((b.0, b.1, b.2, false)); } out.push((at, j.min(9000.).max(800.), kind));
        } out
    }
    /// Another car that slides after a blow
    pub fn other(&mut self, o: &mut crate::traffic::Other) { let (mid, vel, mass) = (o.pos, o.vel(), o.size.mass); let long = o.size.hi[2] - o.size.lo[2]; let body = o.hull(); let mut lost = 0.; self.meet(&body, mid, long / 2. + 1., mid[1] + 0.2, mid[1] + o.size.hi[1] - o.size.lo[1], vel, mass, &mut |_, _, less, _, _, _| lost += less); if lost > 0. { o.slow(lost); } }
    /// Returns what fell on the ground: where, how hard (N·s), the material
    pub fn step(&mut self, land: &dyn Land, dt: f64) -> Vec<(V3, f64, u8)> {
        for j in &mut self.jets { j.2 += dt; } let mut out = vec![]; self.rest += dt;
        while self.rest >= BEAT { self.rest -= BEAT; for (i, b) in self.down.iter_mut().filter(|b| !b.1.sleeps) { b.step(land); if b.blow > 8. && b.quiet > 0.14 { b.quiet = 0.; out.push((b.at, b.blow, self.all[*i as usize].kind)); } } } out
    }
    /// Water from the ground without a hydrant, for pictures
    pub fn burst(&mut self, at: V3) { self.jets.push((0, at, 0.)); }
    /// Broken hydrants: where the water comes out and for how many seconds it has
    pub fn jets(&self) -> impl Iterator<Item = (V3, f64)> + '_ { self.jets.iter().map(|j| (j.1, j.2)) }
    /// Everything that moved since the last look
    pub fn moved(&mut self) -> Vec<Moved> { let all = &self.all; let out = self.down.iter_mut().filter(|b| !b.1.told).map(|(i, b)| { b.told = b.sleeps; let s = &all[*i as usize]; Moved { cell: s.cell, n: s.n, from: b.from, at: b.at, turn: b.turn, rests: b.sleeps } }).collect(); self.down.retain(|_, b| !b.back); out }
    /// This part of the city was read again: everything in it stands
    pub fn whole(&mut self, cell: usize) { let all = &self.all; self.down.retain(|i, _| all[*i as usize].cell != cell); self.jets.retain(|j| all[j.0 as usize].cell != cell); }
    /// Everything knocked over near a place, for the takes: which one, its middle, how it is turned
    pub fn poses(&self, near: V3) -> Vec<(u32, V3, V3, V3)> { let mut l: Vec<_> = self.down.iter().filter(|b| !b.1.back && len(sub(b.1.at, near)) < 150.).map(|(i, b)| (*i, b.at, b.turn[0], b.turn[1])).collect(); l.sort_by_key(|q| q.0); l }
    /// Shows a moment of a take: these lie or fly like this, everything else stands
    pub fn show(&mut self, all: &[(u32, V3, V3, V3)]) {
        for (i, b) in &mut self.down { if !all.iter().any(|q| q.0 == *i) && !b.back { (b.at, b.turn, b.sleeps, b.told, b.back) = (b.from, [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], true, false, true); } }
        for &(i, at, x, y) in all { let Some(s) = self.all.get(i as usize) else { continue }; let (x, y) = (norm(x), norm(y)); let turn = [x, y, norm(cross(x, y))]; let b = self.down.entry(i).or_insert_with(|| { let mid = s.middle(); Body { from: mid, at: mid, turn: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], own: [0, 1, 2].map(|k| norm(s.m[k])), half: [0, 1, 2].map(|k| (s.hi[k] - s.lo[k]) / 2. * len(s.m[k])), vel: [0.; 3], ang: [0.; 3], mass: s.mass(), age: 0., still: 0., sleeps: true, told: false, back: false, quiet: 0., blow: 0. } });
            if len(sub(b.at, at)) > 1e-3 || len(sub(b.turn[0], turn[0])) > 1e-3 || len(sub(b.turn[1], turn[1])) > 1e-3 || b.back { (b.at, b.turn, b.told, b.sleeps, b.back) = (at, turn, false, true, false); } }
    }
    pub fn fallen(&self) -> usize { self.down.len() }
}
#[cfg(test)]
mod tests {
    use super::*; use crate::{collision::{Solid, Surface, Wall}, vehicle::Input};
    struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    /// A bollard, a bin and a lamp post in the way: each falls, comes to rest on the ground and costs 2-8 km/h; a slow car is stopped. Needs the game
    #[test] fn fall_over() {
        let Ok(dir) = crate::data::need_game() else { return }; let d = crate::data::garage(&dir).unwrap().load(62, 0).unwrap().drive;
        for (name, lo, hi, foot) in [("bollard", [-0.08, 0., -0.08], [0.08, 0.91, 0.08], [-0.08, 0.08, -0.08, 0.08]), ("bin", [-0.33, 0., -0.3], [0.33, 1.03, 0.3], [-0.33, 0.33, -0.3, 0.3]), ("lamp post", [-0.17, 0., -2.91], [0.17, 12.78, 0.14], [-0.11, 0.11, -0.14, 0.14])] { for speed in [0.8, 8., 20., 45.] {
            let mut p = Props::new(vec![Spot { cell: 0, n: 0, m: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [0.3, 0., 6.]], lo, hi, foot, kind: 0, wet: false }]); let mut c = Vehicle::new(&d, &Flat); c.place(&Flat, [0.; 3], 0.); c.vel = [0., 0., speed]; let mut was = speed; let mut lost = 0.;
            for _ in 0..240 * 14 { c.step(&Flat, Input { gas: if speed < 1. { 0.02 } else { 0. }, ..Input::default() }); let before = c.vel[2]; let hit = p.car(&mut c); if !hit.is_empty() && lost == 0. { was = before; lost = before - c.vel[2]; } p.step(&Flat, crate::vehicle::STEP); }
            if speed < 1. { assert!(p.fallen() == 0 && c.pos[2] < 5., "{name}: a slow car went through, {:.1?}", c.pos); continue; } let b = p.down.values().next().unwrap_or_else(|| panic!("nothing fell: {name} {speed}, the car is at {:.1?}, {:.1?}", c.pos, c.vel)); let low = b.corners().iter().fold(9f64, |a, q| a.min(q[1])); println!("{name} at {was:.1} m/s: {:.1} km/h lost, lies {:.1?} from its place, lowest corner {low:.2}, rests {}", lost * 3.6, sub(b.at, b.from), b.sleeps);
            assert!(b.sleeps && low.abs() < 0.12 && (2. ..12.).contains(&(lost * 3.6)) && len(sub(b.at, b.from)) < 110.);
        } }
    }
}
