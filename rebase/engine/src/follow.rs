//! The driver of the original that takes a car along given places and times: cars of cutscenes in modes 1 and 2. Written after what Driver.exe does (0x8E1F40 looks ahead and holds the speed, 0x447310 chooses
//! between grip, slide and countersteer, 0x8DFFE0 pushes the car a little towards the way), names in rebase/code/names.txt. Sides: right is positive here; the game's own steering counts to the left.
use crate::{math::*, vehicle::{Input, Vehicle}};

/// The way for the next half second: places 1/64 s apart from `t` on, with the axes of the car there
pub struct Way { pub t: f64, pub at: Vec<(V3, [V3; 3])> }
const STEP: f64 = 1. / 64.;
impl Way {
    fn part(&self, t: f64) -> (usize, f64) { let k = (t - self.t) / STEP; let i = (k.max(0.) as usize).min(self.at.len() - 2); (i, k - i as f64) }
    /// Place and axes; before and after the way it goes on straight (0x8F3C90)
    fn spot(&self, t: f64) -> (V3, [V3; 3]) {
        let (i, k) = self.part(t); let (a, b) = (&self.at[i], &self.at[i + 1]); let c = clamp(k, 0., 1.); let z = norm(ease(a.1[2], b.1[2], c)); let x = norm(cross(ease(a.1[1], b.1[1], c), z)); (ease(a.0, b.0, k), [x, cross(z, x), z])
    }
    fn vel(&self, t: f64) -> V3 { let (i, _) = self.part(t); mulk(sub(self.at[i + 1].0, self.at[i].0), 1. / STEP) }
}
fn flat(a: V3) -> V3 { [a[0], 0., a[2]] }
fn right(a: V3) -> V3 { [a[2], 0., -a[0]] }
/// Turned to the right by an angle, seen from above
fn round(v: V3, a: f64) -> V3 { let (s, c) = a.sin_cos(); [v[0] * c + v[2] * s, 0., v[2] * c - v[0] * s] }
fn side(v: f64) -> f64 { if v < 0. { -1. } else { 1. } }
fn part(v: f64) -> f64 { clamp(v, 0., 1.) }
/// How one turns to the other: as an angle times its axis, in the world
fn between(a: &[V3; 3], b: &[V3; 3]) -> V3 { let s = (0..3).fold([0.; 3], |s, i| add(s, cross(a[i], b[i]), 0.5)); let l = len(s); if l < 1e-9 { return [0.; 3]; } let c = ((0..3).map(|i| dot(a[i], b[i])).sum::<f64>() - 1.) / 2.; mulk(s, l.atan2(c) / l) }
fn spun(a: &[V3; 3], w: V3) -> [V3; 3] { let l = len(w); if l < 1e-9 { return *a; } let n = mulk(w, 1. / l); let (s, c) = l.sin_cos(); a.map(|v| add(add(mulk(v, c), cross(n, v), s), n, dot(n, v) * (1. - c))) }

/// What the tyres and the engine of this car can do (0x8B2DF0), forces as pushes of one beat
struct Can { mass: f64, drag: f64, lock: f64, peak: f64, grip: f64, stop: f64, pull: f64, rear: bool, front: f64, back: f64 }
/// What the way asks for: direction to drive in, direction to point in when that is another one, speed, how much turning is foreseen
struct Want { dir: V3, nose: Option<V3>, speed: f64, back: bool, damp: f64 }
#[derive(Clone, Copy, Default)] struct Did { steer: f64, gas: f64, brake: f64, hand: bool, how: u8 }

#[derive(Default)] pub struct Follower { /* it has been close to the way once */ caught: bool, sway: f64, beat: usize, stick: f64 }
impl Follower {
    /// Before every step of 1/120 s. near: mode 1, the car is also pushed towards the way. high: how much higher the middle of the car is than its file says
    pub fn step(&mut self, v: &mut Vehicle, way: &Way, t: f64, near: bool, com: V3) -> Input {
        let here = way.spot(t); let there = way.vel(t);
        if !self.caught { let d = flat(sub(here.0, v.pos)); self.caught = dot(d, d) < 0.25 && dot(here.1[2], v.z) > 0.96592 && { let d = flat(sub(there, v.vel)); dot(d, d) < 49. }; }
        let turn = if self.caught && near { self.push(v, way, t, com) } else { 0. }; self.sway += (turn - self.sway) * 0.05;
        // the pedals and the wheel only once a beat
        if !v.due() { return v.want; }
        self.beat += 1; self.think(v, way, t, near, com)
    }
    /// 0x8DFFE0: place, speed and turning, each a small part of what is missing. Gives how much the turning was changed
    fn push(&self, v: &mut Vehicle, way: &Way, t: f64, com: V3) -> f64 {
        const FAR: f64 = 0.25; let (p, a) = way.spot(t); let ax = [v.x, v.y, v.z]; let touch = v.down > 0; let went = way.vel(t); let went = if dot(went, went) < 1. { [0.; 3] } else if went[1].abs() > 50. { flat(went) } else { went };
        let own = add(add(add(v.pos, ax[0], -com[0]), ax[1], 0.), ax[2], -com[2]); let miss = add(sub(p, own), a[1], com[1]); let mut miss = add(miss, sub(went, v.vel), FAR);
        let mut dir = add(went, v.vel, 1.); if dot(dir, dir) > 1. { dir = norm(dir); } miss = add(miss, dir, dot(dir, miss) * 2.); if touch { miss = add(miss, a[1], -dot(a[1], miss)); }
        let l = len(miss); if l > 0.05 { v.pos = add(v.pos, miss, (l - 0.05) / l * 0.005 * l.min(1.) / l); }
        let dv = mulk(miss, 0.02 / FAR); if dot(dv, dv) > 1e-5 { v.vel = add(v.vel, dv, 1.); }
        let mut w = mulk(between(&a, &way.spot(t + 0.3).1), 1. / 0.3); if dot(w, w) > 400. { w = [0.; 3]; } let mut d = mulk(between(&spun(&ax, mulk(v.ang, FAR)), &spun(&a, mulk(w, FAR))), 1. / FAR);
        if touch { d = mulk(a[1], dot(d, a[1])); } let d = mulk(d, 0.05); v.ang = add(v.ang, d, 1.); dot(d, a[1])
    }
    /// 0x8E1F40
    fn think(&mut self, v: &mut Vehicle, way: &Way, t: f64, near: bool, com: V3) -> Input {
        const AHEAD: f64 = 0.2; const TIME: f64 = 0.5; let can = Can::new(v); let front = can.front;
        let ((p, a), (q, b)) = (way.spot(t), way.spot(t + AHEAD)); let (went, goes) = (way.vel(t), way.vel(t + AHEAD)); let along = dot(goes, b[2]); let off = sub(p, v.pos); let gap = dot(off, b[2]) + com[2];
        let more = (0.125 * dot(sub(went, v.vel), b[2]) + gap) / TIME; let speed = more + along; let head = norm(flat(v.z)); let far = len(off);
        // much askew beside a near place of the way: point where the car of the way points
        let mut nose = None; if far < 3. && dot(a[2], v.z) < 0.9 {
            let s = sign(dot(v.vel, v.z)); let mut n = add(a[2], a[0], s * dot(off, a[0]) * 0.25); n = add(n, add(off, a[0], -dot(off, a[0])), far / 3.); let c = way.spot(t + 0.1); let mut m = flat(mulk(sub(add(c.0, c.1[2], front), add(p, a[2], front)), 10.)); if len(m) > 1. { m = norm(m); }
            let n = flat(add(n, add(m, a[0], -dot(m, a[0])), 0.75)); if dot(n, n) > 0.1 { nose = Some(norm(n)); }
        }
        let dir = flat(sub(add(q, b[2], side(along) * 3. + front), add(v.pos, v.z, front))); let dir = if dot(dir, dir) > 0. { norm(dir) } else { dir };
        let did = can.choose(v, head, &Want { dir, nose, speed: speed.abs(), back: speed < 0., damp: if near { 0.1 } else { 0.4 } });
        // the swaying that `push` takes away is answered with the wheel, then half way to where the wheel was
        let on = dot(v.vel, head); let mut steer = did.steer + self.sway * 50. * sign(on); if (self.stick - steer).abs() < 0.5 { steer += (self.stick - steer) * 0.75; } steer = clamp(steer, -1., 1.);
        let mut go = did.gas - did.brake; let mut pace = None; let go_v = len(v.vel);
        if !(near && self.caught && matches!(did.how, 6 | 7 | 8 | 11)) {
            if go_v < 10. && gap.abs() < 2. { let mut s = more * 0.25 + along; if gap.abs() < 0.1 && along.abs() < 0.1 { s = 0.; } pace = Some(s); steer *= part(on.abs()); go = 0.; }
            else if matches!(did.how, 2 | 3) && go > 0.15 { go = v.throttle(speed, speed * v.p(13) * 0.25 + (speed - go_v) / TIME * can.mass * 0.04) - did.brake; }
        } else if dot(went, went) > 1. { let l = len(went); if -(25. / can.mass * dot(went, a[2]) / l * v.p(368)) < (len(goes) - l) / AHEAD { go = 1.; } }
        self.stick = steer; (v.lead, v.pace) = (true, pace); Input { gas: go.max(0.), brake: (-go).max(0.), steer, hand: did.hand, ..Input::default() }
    }
}
impl Can {
    fn new(v: &Vehicle) -> Can {
        let p = |i: usize| v.p(i); let peak = p(379) * p(368) / p(367) * 1.25; let z = |f: bool| v.wheels.iter().filter(|w| w.front == f).map(|w| w.at[2]).sum::<f64>() / v.wheels.iter().filter(|w| w.front == f).count().max(1) as f64;
        Can { mass: p(0), drag: p(13) * 0.25, lock: p(298).max(0.01).to_radians(), peak, grip: (p(375) + 1.) * peak.cos() * p(368) * 1.8, stop: (p(377) + p(378)) * p(368), pull: v.most(v.speed()).max(0.) * 0.8, rear: p(371) < 0.3, front: z(true), back: -z(false) }
    }
    /// Wheel that takes the nose to `dir` (0x446DF0): damp, how far ahead the turning is foreseen
    fn wheel(&self, v: &Vehicle, h: V3, dir: V3, much: f64, damp: f64) -> f64 { let n = round(h, v.ang[1] * damp); let a = clamp(dot(dir, n), -1., 1.).acos() * side(dot(dir, right(n))); clamp(clamp(a, -self.lock, self.lock) / self.lock * much * side(dot(v.vel, h)), -1., 1.) }
    /// Pedals for a speed in half a second (0x446BE0)
    fn pedals(&self, on: f64, speed: f64) -> (f64, f64) {
        let drag = -self.drag * on * 25. / self.mass; let need = (speed - on) / 0.5; let s = side(on); let f = if s * drag <= s * need { self.pull } else { -self.stop }; let need = need - drag; let k = part(need / (s * 25. / self.mass * f - drag)) * side(need); (part(k), part(-k))
    }
    /// 0x447310
    fn choose(&self, v: &Vehicle, h: V3, w: &Want) -> Did {
        let vel = flat(v.vel); let go = len(v.vel); let on = dot(v.vel, h); let pedals = |s: f64| self.pedals(on, s); let did = |steer: f64, (gas, brake): (f64, f64), hand: bool, how: u8| Did { steer, gas, brake, hand, how };
        if w.speed < 1. && go * go < 2. { return did(0., (0., 0.), true, 0); } let back = if w.back { -1. } else { 1. }; if dot(w.dir, w.dir) < 1e-6 { return did(0., pedals(w.speed * back), false, 0); }
        let mut nose = w.nose.unwrap_or(w.dir); if w.back { if w.nose.is_none() || dot(nose, h) < 0. { nose = mulk(nose, -1.); } return did(self.wheel(v, h, nose, 0.5, w.damp), pedals(-w.speed), false, 1); }
        let (r, yaw, angle) = (right(h), v.ang[1], v.steer); let (vf, vr) = (add(vel, r, yaw * self.front), add(vel, r, -yaw * self.back)); let sin = self.peak.sin(); let slow = on.abs().max(5.);
        // how far the tyres are bent, 1: they can hold no more; seen along the car in front and at the back, and along the front wheel
        let (nf, nr) = (-dot(vf, r) / (sin * slow), -dot(vr, r) / (sin * slow)); let along = round(h, angle); let nw = (dot(vf, right(along)) / (sin * dot(vf, along).abs().max(5.))).abs(); let slide = nr.abs(); let to = |d: V3, much: f64| self.wheel(v, h, d, much, w.damp);
        // no more wheel than what the front tyres can use
        let tame = |s: f64| if len(vf) < 0.5 { s } else { let a = clamp(dot(norm(vf), r), -1., 1.).asin(); clamp(clamp(self.lock * s, a - self.peak, a + self.peak) / self.lock, -1., 1.) };
        if slide * 1.5 < nw && nw > 3. && angle.abs() > self.lock * 0.5 && dot(nose, h) <= 0.98 { let s = to(nose, 1.); return did(s, (0., 0.), slide > 0.5 && on.abs() > 3. && yaw * s < 0., 10); }
        if dot(w.dir, h) > 0.98 && dot(nose, h) > 0.98 && nf.abs() < 1. && slide < 1. { return did(to(nose, 1.), pedals(w.speed), false, 2); }
        if (go < 10. || on < 0.) && nw < 3. && slide < 2. && yaw < 4. {
            let s = to(round(nose, yaw * 0.1), 1.5); let (g, b) = pedals(side(clamp(on * 1.5, -0.7, 0.7) + clamp(dot(w.dir, h) + 0.258819, -1., 1.)) * w.speed); let k = angle.sin().abs() * 1.5 + 1.; return did(s, (part(g * k), part(b * k)), false, 3);
        }
        if dot(nose, h) < 0.2 && (on > 6. || slide > 1.) && dot(nose, r) * nr > 0. { let s = tame(to(round(nose, yaw * 0.1), 1.)); let hand = slide > 0.5 && on.abs() > 3. && s * yaw > 0.; return did(s, (0., if hand { 0. } else { 0.6 }), hand, 4); }
        if go >= 1. && slide >= 2. && dot(vel, round(h, yaw * 0.1)) / go < 0.85 && nr * nf > 0. && yaw * nr > 0. && dot(vf, vf) > 25. { return did(to(norm(vf), 1.25), (0., 0.), false, 9); }
        let turn = clamp(dot(nose, r), -1., 1.).asin(); let most = self.grip * 25. / self.mass; let mut aim = nose;
        if w.nose.is_none() { let need = mulk(sub(mulk(w.dir, w.speed), vel), 10.); let g = if len(vel) < 0.001 { h } else { norm(vel) }; let lim = ((most / (self.pull / self.mass * 25. + dot(need, h)).max(0.1)).atan().abs() * 1.75).min(0.942478); aim = round(g, clamp(self.peak / most * dot(need, right(g)), -lim, lim)); }
        let mut s = self.wheel(v, h, aim, 0.9, 0.2); if nf.abs() <= 2. { s = tame(s); } let ratio = if yaw.abs() >= 1e-5 { turn / yaw } else { 100. }; if ratio < 0.2 { return did(s, (0., 0.), false, 11); }
        if ratio > 0.5 { if dot(sub(mulk(w.dir, w.speed), vel), h) < 0. { if turn * nr > 0. && slide > 0.5 && turn.abs() > self.peak * 1.5 { return did(s, (0., 0.), true, 7); } } else if self.rear && (self.pull / self.grip).powi(2) > 1. - nr * nr { return did(s, (1., 0.), false, 8); } }
        did(s, pedals(w.speed), false, 6)
    }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn turns_are_measured_and_made_alike() { let a = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]; for w in [[0., 0.7, 0.], [0.2, -0.4, 0.1], [0.; 3]] { let b = between(&a, &spun(&a, w)); assert!(len(sub(b, w)) < 1e-9, "{b:?}"); } let q = round([0., 0., 1.], 0.3); assert!(len(sub(q, spun(&a, [0., 0.3, 0.])[2])) < 1e-9 && dot(q, right([0., 0., 1.])) > 0.); }
    #[test] fn way_goes_on_straight() { let ax = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]; let w = Way { t: 2., at: (0..4).map(|i| ([0., 0., i as f64 * STEP * 10.], ax)).collect() }; for t in [1.9, 2., 2.01, 2.3] { assert!((w.spot(t).0[2] - (t - 2.) * 10.).abs() < 1e-9); assert!((w.vel(t)[2] - 10.).abs() < 1e-9); } }
}
