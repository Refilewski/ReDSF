//! Damage of the car, as in the game: how much a blow does (0x89E9B0), how it adds up (0x881A00), how it spreads over the panels (0x8858F0, 0x89DCF0),
//! when the glass cracks (0x89B070) and when a panel comes loose, hangs or falls off (0x89DE20). Read from Driver.exe, not measured in the running game.
//! Mine: how loose panels swing, how those that fell off fly and lie, and when mirrors and spoilers come off (the game does that in another place).
use crate::{cars::{Bulb, Panel, FRONT, REAR}, collision::Land, data::Drive, math::*, vehicle::{Vehicle, STEP}};

const SCALE: f64 = 0.025; // the game's own script sets it with setOverallDamageScalar; the program alone has 0.05
const FAST: f64 = 0.074568; // 1 at 30 mph
const KNEE: f64 = 1.9; // from here on (92 km/h) damage grows with the square of the speed
const PART: f64 = 4. * 0.05 / SCALE; // a panel gets that many times what the car gets
const CAR: [f64; 3] = [3.5, 4.9, 4.]; // against a car: hit in the front, the rear, the side (game.7b0+0x82a4)
const MET: [f64; 2] = [1., 1.15]; // what was hit: scenery, a car (game.7b0+0x82cc and +0x82c0, read in the running game 2027-01-01)
const HELD: [f64; 2] = [10., 80.]; const PARTS: f64 = 5.; // 1/120 s: a contact that lasts longer than the first costs nothing more, and it is forgotten after the second without a touch; a blow above 5 m/s ends it (0x8826A0, 0x87FC80, +0x8310)
const GROWS: f64 = 0.2; // as much of a blow shows at once at each side of a part; the cracks are counted from that (0x89DCF0, game.7b0+0x82a0)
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
/// Added to the state of a part in a kept drive when two numbers of scraping follow; older drives have none
const RUBBED: f64 = 16.;
/// The car a panel hangs on. com: from the origin of its shape to the middle of its mass
#[derive(Clone, Copy)] pub struct Body { pub pos: V3, pub axes: [V3; 3], pub com: V3, pub vel: V3, pub ang: V3 }
impl Body { pub fn of(c: &Vehicle) -> Body { Body { pos: c.pos, axes: [c.x, c.y, c.z], com: c.com, vel: c.vel, ang: c.ang } } }
/// low, high: damage at the right side of the car (-x) and at the left one (+x), 0 to 1. crack: 0 to 3, for the glass
#[derive(Clone, Copy, Debug, Default)]
pub struct Part { pub low: f64, pub high: f64, pub crack: u8, pub state: u8, /* paint scraped off at the two sides, 0 to 1; it does not dent (0x887640) */ pub rub: [f64; 2], angle: f64, spin: f64, free: Option<Free>, /* how long the wind has held it wide open */ torn: f64 }
impl Part {
    /// For the takes (take.rs)
    pub fn whole(&self) -> bool { self.low == 0. && self.high == 0. && self.state == 0 && self.crack == 0 && self.rub == [0.; 2] && self.angle == 0. && self.free.is_none() }
    pub fn write(&self, o: &mut crate::take::Put) { let rubbed = self.rub != [0.; 2]; for x in [self.low, self.high, self.crack as f64, self.state as f64 + if rubbed { RUBBED } else { 0. }, self.angle] { o.n(x); } if rubbed { for x in self.rub { o.n(x); } } o.b(self.free.is_some()); if let Some(f) = &self.free { o.p(f.pos); for a in f.axes { o.v(a); } } }
    pub fn read(r: &mut crate::take::Get) -> Part { let mut p = Part { low: r.n(), high: r.n(), crack: r.n() as u8, state: 0, rub: [0.; 2], angle: 0., spin: 0., free: None, torn: 0. }; let state = r.n(); p.state = (state % RUBBED) as u8; p.angle = r.n(); if state >= RUBBED { p.rub = [r.n(), r.n()]; } if r.b() { p.free = Some(Free { pos: r.p(), axes: [r.v(), r.v(), r.v()], vel: [0.; 3], ang: [0.; 3], still: 9. }); } p }
    pub fn place(&self) -> Place { match self.free { Some(f) => Place::Away(f.pos, f.axes), None if self.angle != 0. => Place::Turned(self.angle), None => Place::Shut } }
    /// How much paint is scraped off there
    pub fn bare(&self, x: f64) -> f64 { let [a, b] = self.rub; clamp((a + b) / 2. + (b - a) / 2. * x, 0., 1.) }
    /// A lamp at x across the car is broken (0x8831F0)
    pub fn dark(&self, x: f64) -> bool { self.state == OFF || self.at(x) > 0.1 }
    /// All that the points of the body look different by
    pub fn looks(&self) -> (f64, f64, u8, [f64; 2], bool) { (self.low, self.high, self.crack, self.rub, self.state == OFF) }
    pub fn at(&self, x: f64) -> f64 { clamp((self.low + self.high) / 2. + (self.high - self.low) / 2. * x, 0., 1.) } // x: -1 to 1 across the car
}

/// total: 0 new, 1 a wreck
#[derive(Clone)]
pub struct Damage { pub total: f64, pub parts: Vec<Part>, panels: Vec<Panel>, half: V3, reach: f64, /* the most that the front structure gets: p504 */ most: f64, seen: f64, /* the contact that goes on: for how long, and until it is forgotten, in 1/120 s */ held: [f64; 2], was: Option<V3>, /* panels whose glass has just burst: where, which way, in the car */ burst: Vec<(V3, V3)>, /* lamps that have just broken, the same with their colour */ out: Vec<Bulb> }

/// Turns v around an axis of length 1
pub fn around(v: V3, axis: V3, a: f64) -> V3 { let (s, c) = a.sin_cos(); add(add(mulk(v, c), cross(axis, v), s), axis, dot(axis, v) * (1. - c)) }

/// How much of a blow at x (-1 to 1 across the car) goes to its +x side
/// 0 the front was hit, 1 the rear, 2 a side (0x8816A0)
fn end(at: V3, n: V3) -> usize { if at[2] > 0. { if n[0].abs() <= 0.866 { 0 } else { 2 } } else if n[0].abs() <= 0.707 { 1 } else { 2 } }
fn across(x: f64) -> f64 { let u = x + 1.; clamp((1. - (1. - u).powi(3)) * u / 2., 0., 1.) }
/// The lamps of a panel that broke between two moments
fn broken<'a>(q: &'a Panel, was: &Part, now: &Part, wide: f64) -> impl Iterator<Item = Bulb> + 'a { let (was, now) = (*was, *now); q.bulbs.iter().filter(move |b| { let x = b.at[0] / wide; !was.dark(x) && now.dark(x) }).copied() }

impl Damage {
    pub fn new(panels: &[Panel], d: &Drive) -> Damage { Damage { total: 0., parts: vec![Part::default(); panels.len()], panels: panels.to_vec(), /* of the box it collides with, not of what is seen: +0x48dc, recorded 2027-01-01 */ half: { let (lo, hi) = d.shell.unwrap_or((d.min, d.max)); mulk(sub(hi, lo), 0.5) }, reach: d.params[138], most: d.params.get(504).copied().filter(|m| *m > 0.).unwrap_or(1.), seen: 0., held: [0.; 2], was: None, burst: vec![], out: vec![] } }
    pub fn repair(&mut self) { self.total = 0.; self.seen = 0.; self.held = [0.; 2]; self.was = None; self.burst.clear(); self.out.clear(); self.parts.fill(Part::default()); }
    pub fn panels(&self) -> &[Panel] { &self.panels }
    /// How wide half the car is
    pub fn wide(&self) -> f64 { self.half[0] }
    /// How far the front is pushed in at x, -1 to 1 across the car
    pub fn front(&self, x: f64) -> f64 { self.panels.iter().position(|q| q.role == 37).map_or(0., |i| self.parts[i].at(x)) }
    pub fn push_front(&mut self, to: f64) { if let Some(i) = self.panels.iter().position(|q| q.role == 37) { (self.parts[i].low, self.parts[i].high) = (to, to); } }
    pub fn places(&self) -> Vec<Place> { self.parts.iter().map(|p| p.place()).collect() }

    /// So much time goes by, in s
    pub fn pass(&mut self, dt: f64) { let t = dt * 120.; self.held[1] -= t; if self.held[1] < 1. { self.held = [0.; 2]; } else { self.held[0] += t; } }
    /// Two things press on each other: does a blow of this strength still hurt? Not while the same contact goes on, so pushing a car or sliding along a wall costs nothing after the first moment. at, n: as for `blow`
    pub fn hurts(&mut self, at: V3, n: V3, speed: f64, other: bool) -> bool {
        if !other && (end(at, n) != 2 || n[2].abs() > 0.5) { return true; } // against what stands only sliding along it counts as held
        let yes = self.held[0] <= HELD[0]; if speed > PARTS { self.held[1] = 0.; } else { if self.held[1] < 1. { self.held[0] = 0.; } self.held[1] = HELD[1]; } yes
    }
    /// After every step of the physics
    pub fn step(&mut self, car: &Vehicle, land: &dyn Land) {
        self.pass(STEP); let own = |v: V3| [car.x, car.y, car.z].map(|a| dot(v, a)); let mut much = [0.; 2]; for other in [false, true] { // a wall touches the car in several places at once: one blow, between them
            let some = || car.blows.iter().filter(|b| b.3 == other); let all: f64 = some().map(|b| b.2).sum(); if all <= 0. { if let Some(t) = car.touches.iter().find(|t| t.car == other) { self.hurts(add(own(sub(t.at, car.pos)), car.com, 1.), own(t.n), 0., other); } continue; } let mid = |f: fn(&(V3, V3, f64, bool)) -> V3| some().fold([0.; 3], |s, b| add(s, f(b), b.2 / all)); let speed = some().fold(0f64, |m, b| m.max(b.2)); let (at, n) = (mid(|b| b.0), norm(mid(|b| b.1))); if self.hurts(at, n, speed, other) { much[other as usize] = self.blow(at, n, speed, other, Some(&Body::of(car))); }
        }
        for other in [false, true] { let Some(t) = car.touches.iter().filter(|t| t.car == other).max_by(|a, b| len(a.slide).total_cmp(&len(b.slide))) else { continue }; self.scrape(add(own(sub(t.at, car.pos)), car.com, 1.), own(t.n), own(t.slide), much[other as usize], 1.); }
        self.sway(&Body::of(car), 1, land);
    }
    /// The parts of a replay. on: it runs on, so glass that bursts now is told
    pub fn show(&mut self, parts: &[Part], on: bool) { self.burst.clear(); self.out.clear(); if on { let wide = self.half[0]; for ((q, a), b) in self.panels.iter().zip(&self.parts).zip(parts) { self.out.extend(broken(q, a, b, wide)); if a.crack < 3 && b.crack == 3 { self.burst.extend(q.glass); } } } self.parts.clear(); self.parts.extend_from_slice(parts); }
    /// The glass that burst since the last question, in the world: where, which way
    pub fn bursts(&mut self, car: &Body) -> Vec<(V3, V3)> { let out = |v: V3| add(add(mulk(car.axes[0], v[0]), car.axes[1], v[1]), car.axes[2], v[2]); self.burst.drain(..).map(|(at, to)| (add(car.pos, out(sub(at, car.com)), 1.), out(to))).collect() }
    /// The lamps that broke since the last question, in the world
    pub fn lamps(&mut self, car: &Body) -> Vec<Bulb> { let out = |v: V3| add(add(mulk(car.axes[0], v[0]), car.axes[1], v[1]), car.axes[2], v[2]); self.out.drain(..).map(|b| Bulb { at: add(car.pos, out(sub(b.at, car.com)), 1.), to: out(b.to), tint: b.tint }).collect() }
    /// Something goes along the car for `steps` steps (0x8809F0): paint comes off the parts within 0.35 m, more the more the way of it lies along the part's own axis. In the car's axes. much: damage of the blow it belongs to
    pub fn scrape(&mut self, at: V3, n: V3, slide: V3, much: f64, steps: f64) {
        let k = 0.002 * dot(slide, slide) * (much + 0.1); if k <= 0.01 || n[1] > 0.707 { return; } let way = norm(slide).map(f64::abs); let u = across(at[0] / self.half[0]);
        for i in 0..self.parts.len() { if self.gone(i) { continue; } let q = &self.panels[i]; let off: V3 = std::array::from_fn(|k| ((at[k] - q.mid[k]).abs() - q.half[k]).max(0.)); if len(off) > 0.35 { continue; }
            let k = k * steps * STEP * 120. * way[match q.role { 4 | 5 => 1, 35 | 36 => 0, _ => 2 }]; let r = &mut self.parts[i].rub; r[0] = (r[0] + (1. - u).powi(2) * k).min(1.); r[1] = (r[1] + u * u * k).min(1.); }
    }
    /// The loose panels, so many steps of the physics later
    pub fn sway(&mut self, car: &Body, steps: usize, land: &dyn Land) {
        let push = self.was.map_or([0.; 3], |w| mulk(sub(car.vel, w), 1. / (STEP * steps.max(1) as f64))); self.was = Some(car.vel); let own = |v: V3| car.axes.map(|a| dot(v, a));
        let push = own(push); let pull = sub(own([0., -9.81, 0.]), mulk(push, (60. / len(push).max(1e-9)).min(1.))); let air = own(car.vel);
        for _ in 0..steps { for (p, q) in self.parts.iter_mut().zip(&self.panels) { if let Some(f) = &mut p.free { f.step(q.half, land); } else if p.state >= LOOSE { p.swing(q, pull, air); if p.torn > 0.2 { p.state = OFF; p.torn = 0.; p.free = Some(Free::new(q, p.angle, car, [0., 0., -1.])); } } } }
    }

    /// at: where, seen from the car; n: which way the car is pushed; speed: impulse magnitude per mass in m/s (0x89EA90, 0x89E9B0); other: it was a car
    pub fn blow(&mut self, at: V3, n: V3, speed: f64, other: bool, car: Option<&Body>) -> f64 {
        let x = speed * FAST; let from = if n[1] > 0.707 { (1. - n[1]) * 3.4129696 * 0.3 } else if n[1] < -0.707 { 0.3 } else { 1. }; 
        let end = end(at, n);
        let much = if speed < 0.5 { 0. } else { SCALE * from * MET[other as usize] * if other && from >= 1. { CAR[end] } else { 1. } * if x > KNEE { x * x / KNEE } else { x } }; if much <= 0.001 { return much; } // 0x886370
        self.total = if self.total < 0.97 { (self.total + much).min(1.) } else if much > 0.03 { 1. } else { self.total }; // nearly a wreck: small knocks do not finish it off
        if much <= 0.01 && self.total <= self.seen + 0.01 { return much; } self.seen = self.total;
        let wide = self.half[0]; let old = self.parts.clone(); let side = |x: f64| across(x / wide); let d = n.map(f64::abs); let far = dot(n, self.half).abs() * (self.total + 0.01) * self.reach * 1.5;
        for i in 0..self.parts.len() {
            if self.gone(i) { continue; } let q = &self.panels[i]; let far = if q.role == 8 { far * 1.5 } else { far }; let away = dot(sub(q.mid, at).map(f64::abs), d) - dot(q.half, d) - 0.25; if away > far { continue; }
            let part = side(at[0] - q.mid[0]); let fall = 1. - (away.max(0.) / far).powi(2); let along = clamp(at[2] / self.half[2], -1., 1.); let mine = if q.flags & REAR != 0 { [0., 1., (-along).max(0.)][end] } else if q.flags & FRONT != 0 { [1., 0., along.max(0.)][end] } else { 1. }; // parts of one end stay out of blows on the other
            let hit = PART * much * mine * fall / (1. - (side(at[0]) - part).abs()).max(0.5); if hit < 0.01 { continue; }
            let p = &mut self.parts[i]; let whole = p.crack < 3; p.add(hit, part, if q.role == 37 && self.total < 1. { self.most } else { 1. }); if whole && p.crack == 3 { self.burst.extend(q.glass); } let next = p.next(q, self.total, hit);
            if next != p.state { p.state = next; if next == OFF { match car { Some(c) => p.free = Some(Free::new(q, p.angle, c, n)), None => p.state = HANGS } } }
        }
        // what belongs to the front takes the dents of the structure under it, the rear those of its own or of the shell, whatever it got by itself; then the lamps (0x8831F0, 0x89AFC0; recorded 2027-01-01)
        for (mark, roles) in [(FRONT, [37, 37]), (REAR, [39, 38])] { let Some(k) = roles.iter().find_map(|r| self.panels.iter().position(|q| q.role == *r)) else { continue }; let (low, high) = (self.parts[k].low, self.parts[k].high); for (p, q) in self.parts.iter_mut().zip(&self.panels) { if q.flags & mark != 0 { (p.low, p.high) = (low, high); } } }
        for (i, was) in old.iter().enumerate() { let new: Vec<Bulb> = broken(&self.panels[i], was, &self.parts[i], wide).collect(); self.out.extend(new); }
        much
    }
    /// The panel, or one that carries it, fell off
    fn gone(&self, i: usize) -> bool { self.parts[i].state == OFF || self.panels[i].over.is_some_and(|o| self.gone(o)) }
}

impl Part {
    /// part: how much of it goes to the +x side
    fn add(&mut self, hit: f64, part: f64, most: f64) {
        let was = [self.low, self.high]; let least = clamp((self.low.max(self.high) - 0.75) * 2., 0., most); self.low = clamp(self.low + hit * (1. - part), least, most); self.high = clamp(self.high + hit * part, least, most); // a side that is nearly crushed takes the other one with it
        let m = self.low.min(was[0] + GROWS) + self.high.min(was[1] + GROWS); self.crack = self.crack.max(if m > 0.6 { 3 } else if m > 0.3 { 2 } else if m > 0.15 { 1 } else { 0 });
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
    fn panel(role: u16, mid: V3, bulbs: Vec<Bulb>) -> Panel { Panel { role, over: None, flags: 0, hinge: None, mid, half: [0.9, 0.3, 0.3], bulbs, glass: None } }
    fn made(panels: Vec<Panel>) -> Damage { Damage { total: 0., parts: vec![Part::default(); panels.len()], panels, half: [1., 0.7, 2.3], reach: 1., most: 1., seen: 0., held: [0.; 2], was: None, burst: vec![], out: vec![] } }
    /// Two scrapes recorded in the running game (fx_wall.calls), a step of 1/120 s: how much came off parts whose axis is the car's length and its width, all on the +x side
    /// One push recorded in the running game (physicsCar.hit, 2027-01-01): when (1/120 s), how strong; what each blow cost there. The cars stay together for 160 steps
    #[test] fn pushing_a_car_costs_only_the_first_blows() {
        let game = [(0, 11.304, 0.084821), (1, 6.964, 0.052251), (2, 4.178, 0.031348), (9, 0.570, 0.004280), (14, 0.719, 0.), (20, 0.676, 0.), (57, 0.296, 0.), (59, 0.609, 0.), (110, 0.780, 0.), (160, 0.160, 0.)]; let n = norm([-0.16, 0.01, -0.99]);
        let mut d = made(vec![]); let mut t = 0; for (at, v, cost) in game { d.pass((at - t) as f64 / 120.); t = at; let was = d.total; if d.hurts([0., 0., 2.3], n, v, true) { d.blow([0., 0., 2.3], n, v, true, None); } assert!((d.total - was - cost).abs() < 2e-5, "{at}: {} instead of {cost}", d.total - was); }
        d.pass(0.7); let was = d.total; assert!(d.hurts([0., 0., 2.3], n, 3., true)); d.blow([0., 0., 2.3], n, 3., true, None); assert!(d.total > was + 0.02, "a new blow after they parted hurts again");
        let mut d = made(vec![]); d.blow([1., 0., 0.3], [-1., 0., -0.06], 22.492, false, None); assert!((d.total - 0.041929).abs() < 2e-5, "a wall, in the same recording: {}", d.total);
    }
    /// Fourteen blows of the Challenger into a wall, recorded in the running game (2027-01-01, `rebase/compare/out/crash-2027-01-01`, not in git): which corner, how far in front, how strong; the car's sum after it, with the weak touches of the other corner that followed; then how much both sides of the front structure and of the windscreen got, and with which blow the windscreen bursts. Needs the game
    #[test] fn a_wall_as_recorded() {
        let Ok(game) = crate::data::need_game() else { return }; let c = crate::data::garage(&game).unwrap().load(62, 0).unwrap(); let mut d = Damage::new(&c.panels, &c.drive); let com = [0., c.drive.params[30], c.drive.params[32]]; let body = Body { pos: [0.; 3], axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], com, vel: [0.; 3], ang: [0.; 3] };
        let blows = [(-1., 2.188, 13.596), (1., 2.123, 13.467), (1., 2.057, 12.936), (1., 1.994, 13.668), (-1., 1.960, 13.385), (1., 1.895, 12.784), (-1., 1.895, 14.210), (1., 1.863, 13.215), (1., 1.863, 13.890), (-1., 1.863, 12.329), (1., 1.863, 12.856), (1., 1.863, 13.075), (1., 1.863, 13.175), (1., 1.863, 12.762)];
        let total = [0.0283, 0.0563, 0.0842, 0.1132, 0.1420, 0.1689, 0.1989, 0.2271, 0.2589, 0.2899, 0.3182, 0.3474, 0.3766, 0.4049]; let front = [(0.203, 0.), (0.203, 0.201), (0.203, 0.394), (0.203, 0.5), (0.402, 0.5), (0.402, 0.5), (0.5, 0.5)]; let pane = [(0., 0.061), (0., 0.156), (0.081, 0.156), (0.081, 0.280), (0.081, 0.416), (0.081, 0.561), (0.081, 0.710)];
        let of = |role: u16| c.panels.iter().position(|q| q.role == role).unwrap(); let (f, w) = (of(37), of(8)); let mut first = None; let (mut off, mut worst) = (0f64, 0f64);
        for (k, (x, z, v)) in blows.into_iter().enumerate() {
            d.blow(add([x * 0.932, -0.306, z], com, 1.), norm([-0.17 * x, 0.078, -0.982]), v, false, Some(&body)); let (a, p) = (d.parts[f], d.parts[w]); let g = front[k.min(6)]; off = off.max((a.low - g.0).abs()).max((a.high - g.1).abs()); if k >= 7 { let g = pane[k - 7]; worst = worst.max((p.low - g.0).abs()).max((p.high - g.1).abs()); } else { assert!(p.low + p.high == 0., "the windscreen is out of reach at first"); }
            assert!(d.total < total[k] + 0.001 && d.total > total[k] - 0.009, /* the weak touches: up to 3.7 m/s together */ "{k}: {} instead of {}", d.total, total[k]); d.total = total[k]; if first.is_none() && !d.bursts(&body).is_empty() { first = Some(k); }
        }
        println!("front {off:.4}, windscreen {worst:.4}, bursts with blow {first:?}"); assert!(off < 0.005 && worst < 0.03, "front {off}, windscreen {worst}"); assert_eq!(first, Some(12)); let bonnet = d.parts[of(4)]; assert_eq!(bonnet.state, FIXED, "the bonnet stays shut");
    }
    /// The nose against a wall is no sliding along it
    #[test] fn only_sliding_along_a_wall_is_held() {
        let mut d = made(vec![]); let mut go = |at: V3, n: V3| { d.repair(); (0..30).filter(|_| { d.pass(1. / 120.); d.hurts(at, n, 1., false) }).count() };
        assert_eq!(go([0., 0., 2.3], [0., 0., -1.]), 30); assert_eq!(go([1., 0., 0.], [-1., 0., 0.]), 11);
    }
    #[test] fn scraping_as_recorded() {
        for (fast, along, across) in [(155f64, 0.02164f64, 0.02278f64), (145.6, 0.02047, 0.02066)] { let mut d = made(vec![panel(33, [0., 0.5, 2.], vec![]), panel(35, [0., 0.5, 2.], vec![]), panel(35, [0., 0.5, -2.], vec![])]);
            d.scrape([1., 0.5, 2.], [-1., 0., 0.], mulk(norm([across, 0., along]), fast.sqrt()), 0., 2.); let r = |i: usize| d.parts[i].rub; assert!((r(0)[1] - along).abs() < 4e-4 && (r(1)[1] - across).abs() < 4e-4, "{:?} {:?}", r(0), r(1)); assert_eq!((r(0)[0], r(2)), (0., [0.; 2]), "the other side, and what is too far"); assert!(d.parts[0].at(1.) == 0., "it does not dent"); }
        let mut d = made(vec![panel(33, [0., 0.5, 2.], vec![])]); d.scrape([1., 0.5, 2.], [-1., 0., 0.], [0., 0., 7.], 0., 2.); assert_eq!(d.parts[0].rub, [0.; 2], "too slow"); d.scrape([1., 0.5, 2.], [0., 1., 0.], [0., 0., 20.], 0., 2.); assert_eq!(d.parts[0].rub, [0.; 2], "from below");
        d.blow([0.9, 0.5, 2.3], [0., 0., -1.], 20., false, None); assert!(d.parts[0].at(1.) > 0.1 && d.parts[0].rub == [0.; 2], "a blow dents and scrapes nothing");
    }
    /// The lamp on the side of the blow breaks once, the other one stays; a drive that was kept knows it, and one from before the scraping is still read
    #[test] fn a_lamp_breaks_once() {
        let bulb = |x: f64| Bulb { at: [x, 0.5, 2.3], to: [0., 0., 1.], tint: [1.; 3] }; let mut d = made(vec![panel(33, [0., 0.5, 2.], vec![bulb(-0.9), bulb(0.9)])]); let body = Body { pos: [0.; 3], axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], com: [0.; 3], vel: [0.; 3], ang: [0.; 3] };
        d.blow([0.9, 0.5, 2.3], [0., 0., -1.], 13., false, None); let l = d.lamps(&body); assert_eq!(l.len(), 1); assert!(l[0].at[0] > 0.); d.blow([0.9, 0.5, 2.3], [0., 0., -1.], 5., false, None); assert!(d.lamps(&body).is_empty()); let all = d.parts.clone(); d.repair(); d.show(&all, true); assert_eq!(d.lamps(&body).len(), 1);
        for rub in [[0.; 2], [0.25, 0.5]] { let p = Part { rub, state: HANGS, angle: 0.5, ..all[0] }; let mut o = crate::take::Put(vec![]); p.write(&mut o); assert_eq!(o.0.len(), if rub[0] > 0. { 8 } else { 6 }, "without scraping as before"); let q = Part::read(&mut crate::take::Get::new(&o.0)); assert!((q.rub, q.state, q.angle) == (rub, HANGS, 0.5)); }
    }
    /// Every car of the game has its lamps on panels. The four lamps of the Challenger that broke in the running game at 13.5 m/s (fx_wall.calls, fx_blow.calls): their places (2-3 cm apart, not explained) and directions, and that the same four break here after a blow like that one. Needs the game
    #[test] fn lamps_hang_on_panels() {
        let Ok(game) = crate::data::need_game() else { return }; let g = crate::data::garage(&game).unwrap(); let (mut cars, mut with, mut points) = (0, 0, 0);
        for id in g.list.iter().map(|i| i.id) { let Ok(c) = g.load(id, 0) else { continue }; cars += 1; with += c.panels.iter().any(|q| !q.bulbs.is_empty()) as usize; points += c.materials.iter().flat_map(|m| &m.bend).any(|b| b.lamp > 0 && b.bulb.0 != crate::cars::NONE) as usize; }
        println!("{cars} cars, {with} with lamps, {points} with points of them"); assert!(cars > 100 && with * 10 > cars * 9 && points * 10 > cars * 9);
        let seen = [([0.607, 2.211], [-0.066, 0., 0.998], 3), ([0.778, 2.225], [-0.103, 0., 0.995], 3), ([0.932, 2.064], [0.999, -0.002, 0.037], 1), ([0.647, 2.184], [0., 0., 1.], 1)]; let c = g.load(62, 0).unwrap(); let mut d = Damage::new(&c.panels, &c.drive); let body = Body { pos: [0.; 3], axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], com: [0.; 3], vel: [0.; 3], ang: [0.; 3] };
        d.blow([c.drive.max[0], 0., c.drive.max[2]], norm([-0.22, 0., -0.97]), 13.5, false, None); let l = d.lamps(&body); for (i, p) in c.panels.iter().enumerate().filter(|p| !p.1.bulbs.is_empty()) { println!("role {} damage {:?} lamps {}", p.role, (d.parts[i].low, d.parts[i].high), p.bulbs.len()); }
        for (at, to, tint) in seen { assert!(l.iter().any(|b| (b.at[0] - at[0]).hypot(b.at[2] - at[1]) < 0.05 && len(sub(b.to, to)) < 0.01 && b.tint == crate::cars::TINTS[tint]), "{at:?} is not among {l:?}"); } assert_eq!(l.len(), 4, "{l:?}");
    }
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
