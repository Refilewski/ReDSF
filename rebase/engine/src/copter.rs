//! A helicopter. The game of 2011 has none to be seen: in its one mission with a helicopter ("heat from above") the player looks out of it. So the shape is ours, made in Blender by shapes/helicopter.py; its sounds are the game's (bank 3290931351, `sound::WAILS`).
//! It knows nothing of the police: it flies to whoever it is told to, so a mission of the story can use it as well. Who calls it: siege.rs.
use std::f64::consts::TAU; use crate::{collision::Land, math::*, people::{Figure, Hand}, png};

/// How high over the one it follows, and how far behind
const HIGH: f64 = 30.; const BEHIND: f64 = 75.; /* m/s, about 210 km/h: a fast car on an open road gets away from it */ const TOP: f64 = 58.; const PUSH: f64 = 9.; /* turns of the rotors a second */ const TURNS: [f64; 2] = [6.5, 31.];
/// Further than this it does not see him
pub const SEES: f64 = 220.; /* away: so far from him it is gone */ const GONE: f64 = 650.;
#[derive(Clone, Debug)] pub struct Copter { pub pos: V3, pub vel: V3, /* where its nose points, without the lean */ pub z: V3, lean: [f64; 2], turn: f64, /* how much higher than it wants to be, because of the houses */ over: f64, /* the way around somebody who stands */ round: f64, pub leaves: bool, /* stands in the air, for pictures */ pub still: bool, /* until it looks again, and what it saw */ look: f64, pub seen: bool }
impl Copter {
    /// It comes from that side
    pub fn new(to: V3, from: V3) -> Copter { let pos = add(add(to, from, 420.), [0., 90., 0.], 1.); Copter { pos, vel: [0.; 3], z: mulk(from, -1.), lean: [0.; 2], turn: 0., over: 0., round: 0., leaves: false, still: false, look: 0., seen: false } }
    pub fn gone(&self, he: V3) -> bool { self.leaves && len(sub(self.pos, he)) > GONE }
    /// he: whom it follows, and how he moves
    pub fn step(&mut self, land: &dyn Land, he: V3, speed: V3, dt: f64) {
        self.turn += dt; if self.still { return; } let flat = [speed[0], 0., speed[2]]; let fast = len(flat); self.round += dt * 0.25 * (1. - fast / 12.).max(0.); let back = if fast > 4. { mulk(flat, -1. / fast) } else { let d = sub(self.pos, he); let d = norm([d[0], 0., d[2] + 1e-6]); let (c, s) = ((dt * 1.2).cos(), (dt * 1.2).sin()); [d[0] * c + d[2] * s, 0., d[2] * c - d[0] * s] };
        // houses: as high as it takes here and where it will be in the next two seconds
        let inside = |p: V3| land.wall(p[0], p[1], p[2]).is_some(); let hits = (0..5).any(|k| inside(add(add(self.pos, [self.vel[0], 0., self.vel[2]], k as f64 * 0.4), [0., -6., 0.], 1.))); self.over = clamp(self.over + if hits { 20. } else { -14. } * dt, 0., 160.);
        let goal = if self.leaves { add(add(self.pos, self.z, 300.), [0., 40., 0.], 1.) } else { let mut g = add(he, back, BEHIND); g[1] = he[1] + HIGH + self.over; g };
        let d = sub(goal, self.pos); /* no faster than it can brake in time */ let far = d[0].hypot(d[2]); let k = (far * 0.7).min((PUSH * far).sqrt()) / far.max(0.01); let mut want = add([d[0] * k, 0., d[2] * k], if self.leaves { [0.; 3] } else { flat }, 1.); let v = len(want); if v > TOP { want = mulk(want, TOP / v); } want[1] = clamp(d[1] * 0.6, -12., 16.); if hits { want[1] = want[1].max(14.); }
        let mut push = mulk(sub(want, self.vel), 1.6); let p = push[0].hypot(push[2]); if p > PUSH { push = [push[0] * PUSH / p, push[1], push[2] * PUSH / p]; } self.vel = add(self.vel, push, dt); self.pos = add(self.pos, self.vel, dt);
        let to = if self.leaves { self.vel } else { sub(he, self.pos) }; if to[0].hypot(to[2]) > 3. { let to = norm([to[0], 0., to[2]]); self.z = norm(add(mulk(self.z, 1. - (dt * 1.5).min(1.)), to, (dt * 1.5).min(1.))); } let x = norm(cross([0., 1., 0.], self.z));
        let lean = [dot(push, self.z) * 0.028 + dot(self.vel, self.z) * 0.003, dot(push, x) * 0.03]; for k in 0..2 { self.lean[k] += (clamp(lean[k], -0.4, 0.4) - self.lean[k]) * (dt * 2.5).min(1.); }
        self.look -= dt; if self.look <= 0. { self.look = 0.25; self.seen = self.sees(land, he); }
    }
    /// Nothing between them: no house, no bridge over him, no tunnel
    pub fn sees(&self, land: &dyn Land, he: V3) -> bool { let d = sub(self.pos, he); let far = len(d); if far > SEES || land.ground(he[0], he[2], self.pos[1]).is_some_and(|g| g.h > he[1] + 3.) { return false; } let n = (far / 3.).ceil() as usize; !(1..n).any(|k| { let p = add(add(he, [0., 1.2, 0.], 1.), d, k as f64 / n as f64); land.wall(p[0], p[1], p[2]).is_some() }) }
    /// Its body and both rotors, for a figure of 16 pieces
    pub fn places(&self) -> Vec<M4> {
        let x = norm(cross([0., 1., 0.], self.z)); let (c, s) = (self.lean[0].cos(), self.lean[0].sin()); let z = add(mulk(self.z, c), [0., -1., 0.], s); let y = cross(z, x); let (c, s) = (self.lean[1].cos(), self.lean[1].sin()); let (x2, y2) = (add(mulk(x, c), y, -s), add(mulk(y, c), x, s)); let body = matrix(x2, y2, z, self.pos);
        let a = (self.turn * TURNS[0]).fract() * TAU; let b = (self.turn * TURNS[1]).fract() * TAU; let main = mul(&body, &matrix([a.cos(), 0., -a.sin()], [0., 1., 0.], [a.sin(), 0., a.cos()], MAIN)); let tail = mul(&body, &matrix([1., 0., 0.], [0., b.cos(), b.sin()], [0., -b.sin(), b.cos()], TAIL)); let mut all = vec![body; 16]; (all[1], all[2]) = (main, tail); all
    }
    /// The lamp under its nose and which way it shines: from there `beams` of common.glsl reaches the ground
    pub fn lamp(&self, he: V3) -> (V3, V3) { let d = norm(sub(add(he, [0., 1.5, 0.], 1.), self.pos)); (add(he, d, -24.), d) }
}
/// The middles of the rotors, as in shapes/helicopter.py
const MAIN: V3 = [0., 1.75, 0.1]; const TAIL: V3 = [0.3, 0.75, -6.55];
/// The shape, for `Model::person`: bone 0 the body, 1 the rotor, 2 the one at the tail. Made in Blender by shapes/helicopter.py
pub fn figure() -> Result<Figure, String> {
    let b = include_bytes!("../shapes/helicopter.bin"); let u = |i: usize| u32::from_le_bytes(std::array::from_fn(|k| b[i * 4 + k])); let f = |i: usize| f32::from_bits(u(i)); let (n, m) = (u(0) as usize, u(1) as usize); let p = |i: usize| 2 + i * 9;
    let verts = (0..n).map(|i| { let q = p(i); let bone = u(q + 8) as u8; ([f(q), f(q + 1), f(q + 2)], [f(q + 3), f(q + 4), f(q + 5)], [f(q + 6), f(q + 7)], [bone, bone], 255) }).collect(); let tris = (0..m).map(|i| u(p(n) + i)).collect();
    Ok(Figure { verts, tris, skin: png::read(include_bytes!("../shapes/helicopter.png"))?, bones: vec![(-1, [0.; 3]); 16], gait: None, hands: [Hand::plain(); 2], cry: 0, story: None, fit: [0.; 3] })
}

#[cfg(test)] mod tests { use super::*; use crate::collision::*;
    struct Town(bool); impl Land for Town { fn ground(&self, _: f64, _: f64, top: f64) -> Option<Surface> { Some(Surface { h: if self.0 && top > 8. { 8. } else { 0. }, n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    #[test] fn it_comes_stays_with_him_and_leaves() {
        let mut he = [0.; 3]; let v = [0., 0., 40.]; let mut c = Copter::new(he, [1., 0., 0.]); for _ in 0..60 * 30 { he = add(he, v, 1. / 60.); c.step(&Town(false), he, v, 1. / 60.); }
        let d = sub(c.pos, he); assert!((60. ..120.).contains(&len(d)) && d[1] > 20. && d[2] < -50. && c.seen, "{d:?}"); c.leaves = true; let mut t = 0.; while !c.gone(he) { c.step(&Town(false), he, [0.; 3], 1. / 60.); t += 1. / 60.; assert!(t < 60.); }
        let mut c = Copter::new([0.; 3], [0., 0., 1.]); for _ in 0..60 * 40 { c.step(&Town(false), [0.; 3], [0.; 3], 1. / 60.); } assert!((50. ..110.).contains(&len(c.pos)), "{:?}", c.pos);
        // faster than it can fly: it falls behind and loses him
        let mut he = [0.; 3]; let v = [0., 0., 75.]; let mut c = Copter::new(he, [0., 0., -1.]); for _ in 0..60 * 30 { he = add(he, v, 1. / 60.); c.step(&Town(false), he, v, 1. / 60.); } assert!(!c.seen && len(sub(c.pos, he)) > 300.);
    }
    #[test] fn a_bridge_hides_him() { let c = Copter { pos: [20., 36., 0.], ..Copter::new([0.; 3], [1., 0., 0.]) }; assert!(c.sees(&Town(false), [0.; 3])); assert!(!c.sees(&Town(true), [0.; 3])); assert!(!c.sees(&Town(false), [0., 0., 300.])); }
    #[test] fn its_shape_is_whole() { let f = figure().unwrap(); assert!(f.tris.len() % 3 == 0 && f.tris.iter().all(|i| (*i as usize) < f.verts.len())); for v in &f.verts { assert!(v.0.iter().all(|x| x.is_finite() && x.abs() < 7.5) && (v.1.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 0.02, "{v:?}"); }
        // every side looks outwards: the sense of its corners agrees with its normals
        let p = |i: u32| f.verts[i as usize].0.map(|x| x as f64); let bad = f.tris.chunks(3).filter(|t| { let n = cross(sub(p(t[1]), p(t[0])), sub(p(t[2]), p(t[0]))); len(n) > 1e-5 && dot(n, f.verts[t[0] as usize].1.map(|x| x as f64)) < 0. }).count(); println!("{} corners, {bad} turned", f.verts.len()); assert!(bad * 200 < f.tris.len() / 3); }
}
