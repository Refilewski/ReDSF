//! Damage of the car, as in the game: how much a blow does (0x89E9B0), how it adds up (0x881A00), how it spreads over the panels (0x8858F0, 0x89DCF0),
//! when the glass cracks (0x89B070) and when a panel comes loose, hangs or falls off (0x89DE20). Read from Driver.exe, not measured in the running game.
//! Mine: how loose panels swing, how those that fell off fly and lie, and when mirrors and spoilers come off (the game does that in another place).
use crate::{cars::Panel, collision::Land, data::Drive, math::*, vehicle::{Vehicle, STEP}};

const SCALE: f64 = 0.025; // the game's own script sets it with setOverallDamageScalar; the program alone has 0.05
const FAST: f64 = 0.074568; // 1 at 30 mph
const KNEE: f64 = 1.9; // from here on (92 km/h) damage grows with the square of the speed
const PART: f64 = 4. * 0.05 / SCALE; // a panel gets that many times what the car gets
const CAR: [f64; 3] = [3.5, 4.9, 4.]; // against a car instead of WALL: hit in the front, the rear, the side (game.7b0+0x82a4)
const WALL: f64 = 1.15; // against a wall
/// What state a panel is in
pub mod state { pub const FIXED: u8 = 0; pub const LOOSE: u8 = 2; pub const HANGS: u8 = 3; pub const OFF: u8 = 4; }
use state::*;

/// A panel that fell off
#[derive(Clone, Copy, Debug)]
pub struct Free { pub pos: V3, pub axes: [V3; 3], vel: V3, ang: V3, still: f64 }
/// Where a panel is: on the car, turned on its hinge, or lying somewhere
#[derive(Clone, Copy, Debug)]
pub enum Place { Shut, Turned(f64), Away(V3, [V3; 3]) }
impl Place {
    /// A moment between two steps
    pub fn between(&self, next: &Place, part: f64) -> Place { match (*self, *next) {
        (Place::Away(p, a), Place::Away(q, b)) => Place::Away(ease(p, q, part), [0, 1, 2].map(|k| norm(ease(a[k], b[k], part)))), (Place::Turned(a), Place::Turned(b)) => Place::Turned(mix(a, b, part)), (Place::Shut, Place::Turned(b)) => Place::Turned(b * part), _ => *next,
    } }
}
/// The car a panel hangs on. com: from the origin of its shape to the middle of its mass
#[derive(Clone, Copy)] pub struct Body { pub pos: V3, pub axes: [V3; 3], pub com: V3, pub vel: V3, pub ang: V3 }
impl Body { pub fn of(c: &Vehicle) -> Body { Body { pos: c.pos, axes: [c.x, c.y, c.z], com: c.com, vel: c.vel, ang: c.ang } } }
/// low, high: damage at the right side of the car (-x) and at the left one (+x), 0 to 1. crack: 0 to 3, for the glass
#[derive(Clone, Copy, Debug, Default)]
pub struct Part { pub low: f64, pub high: f64, pub crack: u8, pub state: u8, angle: f64, spin: f64, free: Option<Free>, /* how long the wind has held it wide open */ torn: f64 }
impl Part {
    /// For the takes (take.rs)
    pub fn whole(&self) -> bool { self.low == 0. && self.high == 0. && self.state == 0 && self.crack == 0 && self.angle == 0. && self.free.is_none() }
    pub fn write(&self, o: &mut crate::take::Put) { for x in [self.low, self.high, self.crack as f64, self.state as f64, self.angle] { o.n(x); } o.b(self.free.is_some()); if let Some(f) = &self.free { o.p(f.pos); for a in f.axes { o.v(a); } } }
    pub fn read(r: &mut crate::take::Get) -> Part { let mut p = Part { low: r.n(), high: r.n(), crack: r.n() as u8, state: r.n() as u8, angle: r.n(), spin: 0., free: None, torn: 0. }; if r.b() { p.free = Some(Free { pos: r.p(), axes: [r.v(), r.v(), r.v()], vel: [0.; 3], ang: [0.; 3], still: 9. }); } p }
    pub fn place(&self) -> Place { match self.free { Some(f) => Place::Away(f.pos, f.axes), None if self.angle != 0. => Place::Turned(self.angle), None => Place::Shut } }
    pub fn at(&self, x: f64) -> f64 { clamp((self.low + self.high) / 2. + (self.high - self.low) / 2. * x, 0., 1.) } // x: -1 to 1 across the car
}

/// total: 0 new, 1 a wreck
#[derive(Clone)]
pub struct Damage { pub total: f64, pub parts: Vec<Part>, panels: Vec<Panel>, half: V3, reach: f64, scale: f64, /* the most that the front structure gets: p504 */ most: f64, seen: f64, was: Option<V3>, /* panels whose glass has just burst: where, which way, in the car */ burst: Vec<(V3, V3)> }

/// Turns v around an axis of length 1
pub fn around(v: V3, axis: V3, a: f64) -> V3 { let (s, c) = a.sin_cos(); add(add(mulk(v, c), cross(axis, v), s), axis, dot(axis, v) * (1. - c)) }

impl Damage {
    pub fn new(panels: &[Panel], d: &Drive) -> Damage { Damage { total: 0., parts: vec![Part::default(); panels.len()], panels: panels.to_vec(), half: mulk(sub(d.max, d.min), 0.5), reach: d.params[138], scale: SCALE, most: d.params.get(504).copied().filter(|m| *m > 0.).unwrap_or(1.), seen: 0., was: None, burst: vec![] } }
    pub fn set_scale(&mut self, scale: f64) { if scale.is_finite() && scale >= 0. { self.scale = scale; } }
    pub fn scale(&self) -> f64 { self.scale }
    pub fn repair(&mut self) { self.total = 0.; self.seen = 0.; self.was = None; self.burst.clear(); self.parts.fill(Part::default()); }
    /// Apply damage explicitly requested by a mission script.
    pub fn scripted(&mut self, amount: f64) {
        if amount.is_finite() {
            self.total = (self.total + amount).clamp(0., 1.);
        }
    }
    pub fn panels(&self) -> &[Panel] { &self.panels }
    /// How wide half the car is
    pub fn wide(&self) -> f64 { self.half[0] }
    /// How far the front is pushed in at x, -1 to 1 across the car
    pub fn front(&self, x: f64) -> f64 { self.panels.iter().position(|q| q.role == 37).map_or(0., |i| self.parts[i].at(x)) }
    pub fn push_front(&mut self, to: f64) { if let Some(i) = self.panels.iter().position(|q| q.role == 37) { (self.parts[i].low, self.parts[i].high) = (to, to); } }
    pub fn places(&self) -> Vec<Place> { self.parts.iter().map(|p| p.place()).collect() }

    /// After every step of the physics
    pub fn step(&mut self, car: &Vehicle, land: &dyn Land) {
        for other in [false, true] { // a wall touches the car in several places at once: one blow, between them
            let some = || car.blows.iter().filter(|b| b.3 == other); let all: f64 = some().map(|b| b.2).sum(); if all <= 0. { continue; } let mid = |f: fn(&(V3, V3, f64, bool)) -> V3| some().fold([0.; 3], |s, b| add(s, f(b), b.2 / all)); let speed = some().fold(0f64, |m, b| m.max(b.2)); self.blow(mid(|b| b.0), norm(mid(|b| b.1)), speed, other, Some(&Body::of(car)));
        }
        self.sway(&Body::of(car), 1, land);
    }
    /// The parts of a replay. on: it runs on, so glass that bursts now is told
    pub fn show(&mut self, parts: &[Part], on: bool) { self.burst.clear(); if on { for ((q, a), b) in self.panels.iter().zip(&self.parts).zip(parts) { if a.crack < 3 && b.crack == 3 { self.burst.extend(q.glass); } } } self.parts.clear(); self.parts.extend_from_slice(parts); }
    /// The glass that burst since the last question, in the world: where, which way
    pub fn bursts(&mut self, car: &Body) -> Vec<(V3, V3)> { let out = |v: V3| add(add(mulk(car.axes[0], v[0]), car.axes[1], v[1]), car.axes[2], v[2]); self.burst.drain(..).map(|(at, to)| (add(car.pos, out(sub(at, car.com)), 1.), out(to))).collect() }
    /// The loose panels, so many steps of the physics later
    pub fn sway(&mut self, car: &Body, steps: usize, land: &dyn Land) {
        let push = self.was.map_or([0.; 3], |w| mulk(sub(car.vel, w), 1. / (STEP * steps.max(1) as f64))); self.was = Some(car.vel); let own = |v: V3| car.axes.map(|a| dot(v, a));
        let push = own(push); let pull = sub(own([0., -9.81, 0.]), mulk(push, (60. / len(push).max(1e-9)).min(1.))); let air = own(car.vel);
        for _ in 0..steps { for (p, q) in self.parts.iter_mut().zip(&self.panels) { if let Some(f) = &mut p.free { f.step(q.half, land); } else if p.state >= LOOSE { p.swing(q, pull, air); if p.torn > 0.2 { p.state = OFF; p.torn = 0.; p.free = Some(Free::new(q, p.angle, car, [0., 0., -1.])); } } } }
    }

    /// at: where, seen from the car; n: which way the car is pushed; speed: impulse magnitude per mass in m/s (0x89EA90, 0x89E9B0); other: it was a car
    pub fn blow(&mut self, at: V3, n: V3, speed: f64, other: bool, car: Option<&Body>) {
        let x = speed * FAST; let from = if n[1] > 0.707 { (1. - n[1]) * 3.4129696 * 0.3 } else if n[1] < -0.707 { 0.3 } else { 1. }; 
        let end = if at[2] > 0. { if n[0].abs() <= 0.866 { 0 } else { 2 } } else if n[0].abs() <= 0.707 { 1 } else { 2 }; // 0 the front was hit, 1 the rear, 2 a side (0x8816A0)
        let much = if speed < 0.5 { 0. } else { self.scale * from * if other { if from < 1. { 1. } else { CAR[end] } } else { WALL } * if x > KNEE { x * x / KNEE } else { x } }; if much <= 0.001 { return; } // 0x886370
        self.total = if self.total < 0.97 { (self.total + much).min(1.) } else if much > 0.03 { 1. } else { self.total }; // nearly a wreck: small knocks do not finish it off
        if much <= 0.01 && self.total <= self.seen + 0.01 { return; } self.seen = self.total;
        let side = |x: f64| { let u = x / self.half[0] + 1.; clamp((1. - (1. - u).powi(3)) * u / 2., 0., 1.) }; let d = n.map(f64::abs); let far = dot(n, self.half).abs() * (self.total + 0.01) * self.reach * 1.5;
        for i in 0..self.parts.len() {
            if self.gone(i) { continue; } let q = &self.panels[i]; let far = if q.role == 8 { far * 1.5 } else { far }; let away = dot(sub(q.mid, at).map(f64::abs), d) - dot(q.half, d) - 0.25; if away > far { continue; }
            let part = side(at[0] - q.mid[0]); let fall = 1. - (away.max(0.) / far).powi(2); let along = clamp(at[2] / self.half[2], -1., 1.); let mine = if q.flags & 1 << 23 != 0 { [0., 1., (-along).max(0.)][end] } else if q.flags & 1 << 22 != 0 { [1., 0., along.max(0.)][end] } else { 1. }; // parts of one end stay out of blows on the other
            let hit = PART * much * mine * fall / (1. - (side(at[0]) - part).abs()).max(0.5); if hit < 0.01 { continue; }
            let p = &mut self.parts[i]; let whole = p.crack < 3; p.add(hit, part, if q.role == 37 && self.total < 1. { self.most } else { 1. }); if whole && p.crack == 3 { self.burst.extend(q.glass); } let next = p.next(q, self.total, hit);
            if next != p.state { p.state = next; if next == OFF { match car { Some(c) => p.free = Some(Free::new(q, p.angle, c, n)), None => p.state = HANGS } } }
        }
    }
    /// The panel, or one that carries it, fell off
    fn gone(&self, i: usize) -> bool { self.parts[i].state == OFF || self.panels[i].over.is_some_and(|o| self.gone(o)) }
}

impl Part {
    /// part: how much of it goes to the +x side
    fn add(&mut self, hit: f64, part: f64, most: f64) {
        let least = clamp((self.low.max(self.high) - 0.75) * 2., 0., most); self.low = clamp(self.low + hit * (1. - part), least, most); self.high = clamp(self.high + hit * part, least, most); // a side that is nearly crushed takes the other one with it
        let m = self.low + self.high; self.crack = self.crack.max(if m > 0.6 { 3 } else if m > 0.3 { 2 } else if m > 0.15 { 1 } else { 0 });
    }
    fn next(&self, q: &Panel, total: f64, hit: f64) -> u8 {
        if self.state == OFF { return OFF; } let hangs = q.swings() && !matches!(q.role, 31..=34 | 52..=57); // doors and wings only crumple
        if !q.loose() || !q.swings() { return if q.loose() && matches!(q.role, 40 | 41 | 124) && self.low + self.high > 1.2 { OFF } else { self.state }; }
        let most = if matches!(q.role, 5 | 6 | 15 | 35 | 36 | 40 | 41 | 123..=127 | 129..=131 | 136) { if total > 0.75 { OFF } else if total > 0.4 { HANGS } else { LOOSE } } else if total > 0.97 { OFF } else if total > 0.75 { HANGS } else if total > 0.1 { LOOSE } else { FIXED };
        if most <= self.state { return self.state; } let mut s = self.state; if hit > 0.25 { s = (s + 1).max(LOOSE); if hit > 0.6 { s += 1; } } s = s.min(most); if s == HANGS && !hangs { LOOSE } else { s }
    }
    /// pull: what the panel feels as gravity, air: speed of the car, both as seen from it
    fn swing(&mut self, q: &Panel, pull: V3, air: V3) {
        let Some((at, axis, limit)) = q.hinge else { return }; if limit == 0. { return; } let arm = around(sub(q.mid, at), axis, self.angle); let size = dot(arm, arm);
        let (shut, open, turn) = if size < 0.02 { // a bumper: its hinge is in its middle, so it hangs down on the side that got more
            let most = limit.abs() * if self.state == HANGS { 1.8 } else { 0.6 }; let to = most * clamp((self.low - self.high) * 3., -1., 1.) * axis[2]; (-most, most, 90. * (to - self.angle) - (pull[1] + 9.81) * 0.4)
        } else {
            let flat = mulk(arm, 1. / size.sqrt()); let wind = mulk(air, -len(air) * 0.02); let wind = add(wind, flat, -dot(wind, flat)); let lift = if dot(arm, air) > 0. { dot(air, air) * 0.012 } else { 0. };
            let (a, b) = (limit * 0.08, limit * if self.state == HANGS { 1. } else { 0.3 }); (a.min(b), a.max(b), dot(axis, cross(arm, add(add(pull, wind, 1.), [0., 1., 0.], lift))) / (1.33 * size))
        };
        self.spin = (self.spin + turn * STEP) * (-3. * STEP).exp(); self.angle += self.spin * STEP; if self.angle < shut || self.angle > open { self.angle = clamp(self.angle, shut, open); self.spin *= -0.3; }
        // a hanging bonnet that opens against the wind and is held at 0.8 of its way for 0.2 s is torn off (0x8716E0)
        if self.state == HANGS && size >= 0.02 && axis[0] < 0. && self.angle.abs() >= 0.8 * limit.abs() { self.torn += STEP; } else { self.torn = 0.; }
    }
}

impl Free {
    fn new(q: &Panel, angle: f64, c: &Body, n: V3) -> Free {
        let (at, turn) = match q.hinge { Some((p, axis, _)) => (add(p, around(sub(q.mid, p), axis, angle), 1.), [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|v| around(v, axis, angle))), None => (q.mid, [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]) };
        let out = |v: V3| add(add(mulk(c.axes[0], v[0]), c.axes[1], v[1]), c.axes[2], v[2]); let r = out(sub(at, c.com)); let away = out(norm([q.mid[0], 0., q.mid[2]])); let n = out(n);
        Free { pos: add(c.pos, r, 1.), axes: turn.map(out), vel: add(add(add(add(c.vel, cross(c.ang, r), 1.), away, 1.5), [0., 1., 0.], 2.), n, 1.), ang: add(c.ang, cross(away, [0., 1., 0.]), -3.), still: 0. }
    }
    /// A box that falls on the ground. Walls and the car do not stop it
    fn step(&mut self, half: V3, land: &dyn Land) {
        if self.still > 0.5 { return; } let half = half.map(|h| h.max(0.03)); let inertia = dot(half, half) * 2. / 9.; self.vel[1] -= 9.81 * STEP; self.pos = add(self.pos, self.vel, STEP);
        let w = len(self.ang); if w > 1e-6 { let k = mulk(self.ang, 1. / w); let [x, y, _] = self.axes.map(|a| around(a, k, w * STEP)); let x = norm(x); let z = norm(cross(x, y)); self.axes = [x, cross(z, x), z]; }
        let (mut up, mut on) = (0f64, false);
        for k in 0..8 {
            let r = (0..3).fold([0.; 3], |s, j| add(s, self.axes[j], if k >> j & 1 == 1 { half[j] } else { -half[j] })); let p = add(self.pos, r, 1.); let Some(g) = land.ground(p[0], p[2], self.pos[1] + 0.5) else { continue }; let deep = g.h - p[1]; if deep <= 0. { continue; }
            on = true; up = up.max(deep); let v = add(self.vel, cross(self.ang, r), 1.); let vn = dot(v, g.n); if vn >= 0. { continue; }
            let soft = |d: V3| { let t = cross(r, d); 1. + dot(t, t) / inertia }; let j = -vn * if vn < -1. { 1.25 } else { 1. } / soft(g.n); let slide = add(v, g.n, -vn); let vt = len(slide); let mut push = mulk(g.n, j); if vt > 1e-3 { let t = mulk(slide, 1. / vt); push = add(push, t, -(0.5 * j).min(vt / soft(t))); }
            self.vel = add(self.vel, push, 1.); self.ang = add(self.ang, cross(r, push), 1. / inertia);
        }
        self.pos[1] += up.min(0.05); let w = len(self.ang); if w > 15. { self.ang = mulk(self.ang, 15. / w); } if on { self.ang = mulk(self.ang, 0.985); }
        self.still = if on && len(self.vel) < 0.2 && len(self.ang) < 0.4 { self.still + STEP } else { 0. };
    }
}

#[cfg(test)] mod tests { use super::*;
    /// Every car of the game: the markers of the glass look into the car, as in all of the files; a blow does it once and not again, and that a replay does the same. Needs the game
    #[test] fn glass_bursts_once() {
        let Ok(game) = crate::data::need_game() else { return }; let g = crate::data::garage(&game).unwrap(); let (mut cars, mut front, mut back, mut burst) = (0, 0, 0, 0);
        for id in g.list.iter().map(|i| i.id) {
            let Ok(c) = g.load(id, 0) else { continue }; cars += 1;
            for q in &c.panels { let Some((at, to)) = q.glass else { continue }; match q.role { 8 => front += 1, 38 => back += 1, _ => {} } assert!((len(to) - 1.).abs() < 1e-3 && (q.role != 8 || to[2] < 0.) && (q.role != 38 || to[2] > 0.), "{id}, {}: {at:?} {to:?}", q.role); }
            let Some(i) = c.panels.iter().position(|q| q.role == 8 && q.glass.is_some()) else { continue }; let mut d = Damage::new(&c.panels, &c.drive); let body = Body { pos: [10., 0., 0.], axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], com: [0.; 3], vel: [0.; 3], ang: [0.; 3] };
            let mut n = 0; for _ in 0..40 { let was = d.parts.clone(); d.blow([0., 0.5, c.drive.max[2]], [0., 0., -1.], 15., false, None); let new = was.iter().zip(&d.parts).zip(&c.panels).filter(|((a, b), q)| a.crack < 3 && b.crack == 3 && q.glass.is_some()).count(); assert_eq!(d.bursts(&body).len(), new, "{id}"); n += (was[i].crack < 3 && d.parts[i].crack == 3) as usize; }
            assert!(n <= 1, "{id}: {n} times"); burst += n; let all = d.parts.clone(); d.repair(); d.show(&all, true); assert_eq!(!d.bursts(&body).is_empty(), all.iter().zip(&c.panels).any(|(p, q)| p.crack == 3 && q.glass.is_some())); d.show(&all, true); assert!(d.bursts(&body).is_empty()); d.repair(); d.show(&all, false); assert!(d.bursts(&body).is_empty());
        }
        println!("{cars} cars, {front} windscreens, {back} rear windows, {burst} windscreens burst"); assert!(cars > 100 && front > 100 && burst > 100);
    }
}
