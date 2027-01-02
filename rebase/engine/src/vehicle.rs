//! Car physics driven by the game's own parameters (VO3D). The formulas were read from the game's code.
//! Meaning of the parameters: driversf-forza (MIT), research/handling.md; the numbers in p(...) are the parameter numbers used there.
//! The game works out all forces 25 times a second, changes the speed in one go and lets the car coast until the next beat. `beat` does the same,
//! in the same order. They are checked step by step against driving recorded in the game (check gra). Mine: collisions and whatever is marked "mine".
//! Car axes: +z front, +y up, +x left. SI units.
use crate::{collision::{hull, overlap, Land, Surface}, data::Drive, math::*};
use std::{f64::consts::PI, sync::Arc};

pub const STEP: f64 = 1. / 240.;
/// The game's beat. Forces are kept in the game's unit, where force / mass is the change of speed in one beat
pub const TICK: f64 = 0.04;
const UNIT: f64 = 25.; // 25 N per unit of force in the game
const RPM: f64 = PI / 30.;
const KERB: i32 = 29; // surface type of the side of a kerb
const NOSE: f64 = 1.4; const GONE: f64 = 0.3; const HIGH: f64 = 0.68; // a wheel looks for the road from 0.68 m above its lowest point to 0.3 m below it: a line of 0.98 m (car +0xdbc, its length +0xddc)

/// Surface types (table at 0xE3755C): grip, and "soft" (sand, grass, dirt)
fn grip(kind: i32) -> f64 {
    if kind < 0 { return 1.; }
    match kind & 127 { 2 | 3 | 4 | 7 => 0.7, 17 | 28 => 0., 20 => 0.5, 22 => 2., _ => 1. }
}
/// 0x8C0C50: count wheels on material 0x38 and accumulate forward travel.
fn ground_drag_step(was: f64, forward: f64, wheels: usize, total: usize) -> f64 {
    let travel = forward * TICK;
    if wheels > 0 && total > 0 && travel > 0.00001 { (was + travel * (wheels as f64 / total as f64) / 50.).min(1.) }
    else { (was - TICK / 1.5).max(0.) }
}
fn soft(kind: i32) -> bool { kind >= 0 && matches!(kind & 127, 2 | 3 | 4 | 7) }

/// The bumps of dirt, sand and grass (0x8ABD00): one octave of the noise where the ray hits, how high by the kind of ground (0xE37564).
/// Held against the running game at 558 contacts of a wheel: at most 6 mm apart, the bumps are up to 71 mm
pub fn surface_offset(kind: i32, hit: V3) -> f64 {
    if kind < 0 { return 0.; }
    let amplitude = match kind & 127 {
        2 => 0.25, 3 | 8 | 11 => 0.2, 4 => 0.15, 21 | 30 | 56 => 0.1, _ => return 0.,
    };
    clamp(crate::camera::noise(hit[0] * 0.5, hit[2] * 0.5) * amplitude * 0.8, -0.15, 0.4)
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Input { pub gas: f64, pub brake: f64, pub steer: f64, pub hand: bool, pub boost: bool, pub ram: bool }

#[derive(Clone, Default, Debug)]
pub struct Wheel {
    pub front: bool, pub r: f64, pub at: V3, pub share: f64,
    /// lowest point of the unloaded wheel
    pub refp: V3,
    pub up: f64, pub spin: f64, pub c: f64, pub load: f64, pub heat: f64, pub smoke: f64,
    pub roll: f64, pub rim: f64, pub over: f64, pub lock: f64, pub slip: f64, pub ratio: f64, pub slide: f64,
    pub brush: V3, pub lag: [f64; 2], pub touch: bool,
    pub ground: Option<Surface>, pub contact: Option<V3>, pub spot: Option<V3>, pub vel: Option<V3>, pub fwd: Option<V3>,
    pub axle: V3, pub side: V3, /* speed of what it stands on */ pub under: V3,
    /// Force of the last beat: spring, tyre along and across the wheel
    pub out: V3,
}
impl Wheel {
    fn vel(&self) -> V3 { self.vel.unwrap_or_default() }
    fn fwd(&self) -> V3 { self.fwd.unwrap_or_default() }
    fn n(&self) -> V3 { self.ground.map_or([0., 1., 0.], |g| g.n) }
}
#[derive(Clone, Copy, Debug)]
pub struct Safe { pub pos: V3, pub q: [f64; 4] }

#[derive(Clone)]
pub struct Vehicle {
    params: Arc<[f64]>,
    pub mass: f64, inertia: V3, pub com: V3, sag: f64, pub conv: f64, pub gears: Vec<f64>, pub lo: V3, pub hi: V3,
    pub wheels: Vec<Wheel>,
    pub pos: V3, pub q: [f64; 4], pub vel: V3, pub ang: V3, pub x: V3, pub y: V3, pub z: V3,
    pub steer: f64, pub stick: f64, /* the keys on their way, the stick of a pad now and a beat ago */ keys: f64, pub pad: f64, pad_was: f64, pub gear: i32, pub shift: f64, pub rpm: f64, pub shaft: f64, pub clutch: f64, pub open: bool, pub auto: bool,
    /// The gear the driver wants, when he changes by himself: -1 reverse, 0 none. None: the game's automatic
    pub hands: Option<i32>,
    /// A real steering wheel turns the car's as it is, without the ramp for keys. foot: how far the clutch is pressed
    pub direct: bool, pub foot: f64,
    /* Only the local player has the ground-drag state */ ground_drag: Option<f64>, pub tick: f64, pub react: f64, pub axle: f64, pub bal: f64, pub level: f64, pub push: [f64; 2], pub gx: f64, pub side: f64,
    pub hits: u32, pub hit: f64, pub time: f64, pub lost: f64, pub was: V3, pub shoe: [f64; 2], pub help: f64, pub hold: f64, pub bump: f64,
    pub rear: f64, pub front: f64, pub down: usize,
    /// Torque with which the engine turns the body the other way
    pub kick: f64,
    /// Gas and brake after `pedals` in the last beat
    pub pedal: [f64; 2],
    pub safe: Safe, pub older: Option<Safe>, pub safe_at: f64, pub rescues: u32, /* the speed limiter of this step (0x8BC4D0); the game scales drag and rolling resistance by it too */ limit: f64,
    /// What the car hit in the last step: place and direction of the push, both as seen from the car, and impulse per mass for damage.
    pub blows: Vec<(V3, V3, f64, /* against a car */ bool)>,
    /// All that touched it in the last step, in the world, for bits and sparks (crash.rs)
    pub touches: Vec<crate::crash::Touch>,
    /// How much blows of 0.5 m/s and more have changed its speed since the cameras last looked (0x5B5C60); whoever steps the cameras empties it
    pub knock: V3,
    /// The box of the car in collisions, from the game's file
    pub shell: (V3, V3), /* the corners of the game's own boxes, from the centre of mass */ hull: Arc<[V3]>, spun: (f64, f64),
    /// How much of the floor is in the sea (0-1), how rough the sea is, and what the driver wants. See water.rs
    pub afloat: f64, pub rough: f64, pub want: Input,
    /// Pressure of the boost and how long it still lasts; damage of the car, 1: a wreck (see `Damage::total`)
    pub boost: f64, blow: f64, pub worn: f64,
    /// For drivers of the program (0x8AD830): the wheel turns as it is told, without the help for players; and a speed to hold instead of pedals
    pub lead: bool, pub pace: Option<f64>,
}

/// Collisions: one blow changes the turning by at most HIT_SPIN; full friction from 64 km/h
const HIT_SPIN: f64 = 0.35; const SLOW: f64 = 0.003121;
// what a blow is made of: friction, bounce, and how much of the way across is taken away (`strike`). Products of the game's table of materials (0xE37550, 32 bytes each): the car's
// boxes are of material 9 (0.35, 0.01, 0.5), roads and walls 0.84, 0.55, 1. Against a wall (0x894600) and a car (0x8920F0) less at low speed: times speed^2 * SLOW
/// How much heavier than the lighter one the heavier of two counts at most: `vehiclemanagercore.lua` sets it (0x655C50, +0x82F0); the program alone has 6931.7. Found by Timmy, the user's ChatGPT
const LEVEL: f64 = 4000.;
/// In a blow a car is heavier than its mass in the handling data; its turning inertia is not (0x8AE650 gives it to the body)
pub const BODY: f64 = 1.7329255;
const AT_GROUND: [f64; 3] = [0.294, 0.0055, 0.75]; const AT_CAR: [f64; 3] = [0.5, 0.001, 1.]; const AT_DECK: [f64; 3] = [0.15, 0.001, 0.5];

/// The law of a blow (0xC05F90; Chatterjee and Ruina, 1998), in any frame. whole: the push that would stop the point altogether; n: the normal; first: the push that would only stop the way
/// inwards. Between the two as far as `hold` says; when that asks for more than the friction `rub` can give, only as far as the friction goes. `bounce` of the way in comes back.
/// Tried on the original's own calls: `check calls FILE`, recorded with code/record.py
pub fn law(whole: V3, n: V3, first: f64, [rub, bounce, hold]: [f64; 3]) -> V3 {
    let up = dot(whole, n); let along = add(whole, n, -up); let (side, back) = (len(along), 1. + bounce); let push = up - first;
    let part = if side * hold > (rub * (push * hold + back * first)).abs() { let d = side - rub * push; if d.abs() <= 1e-5 { return [0.; 3]; } back * first * rub / d } else { hold };
    add(mulk(along, part), n, push * part + back * first)
}

impl Vehicle {
    pub fn new(d: &Drive, land: &dyn Land) -> Vehicle {
        let p = |i: usize| d.params[i]; let com = [0., p(30), p(32)]; let g = -p(140);
        let mid = d.wheels.iter().map(|w| w.0[2]).sum::<f64>() / d.wheels.len() as f64; let sag = p(4).max(g * p(0) / (4. * UNIT * p(1)));
        let wheels = d.wheels.iter().map(|&(hub, r)| {
            let front = hub[2] > mid; let at = add([hub[0], d.hub_y, hub[2]], com, -1.);
            Wheel { front, r, at, share: if front { p(371) } else { 1. - p(371) }, refp: add(at, [0., 1., 0.], -r - sag - p(25)), ..Default::default() }
        }).collect();
        let mut v = Vehicle {
            mass: p(0), inertia: [p(15) * p(26), p(16) * p(26), p(17) * p(26)], com, sag, conv: p(361) * p(360) * RPM, // conv: shaft speed -> m/s
            gears: (0..(p(282) + 0.5).floor() as usize).map(|i| p(276 + i)).collect(), lo: add(d.min, com, -1.), hi: add(d.max, com, -1.), wheels, params: d.params.as_slice().into(),
            pos: [0.; 3], q: [0., 0., 0., 1.], vel: [0.; 3], ang: [0.; 3], x: [1., 0., 0.], y: [0., 1., 0.], z: [0., 0., 1.],
            ground_drag: None, steer: 0., stick: 0., keys: 0., pad: 0., pad_was: 0., gear: 1, shift: 0., rpm: 0., shaft: 0., clutch: 0., open: true, auto: false, hands: None, direct: false, foot: 0., tick: 0., react: 0., axle: 0., bal: 0., level: 1., push: [0.; 2],
            gx: 0., side: 0.5, hits: 0, hit: 0., time: 0., lost: 0., was: [0.; 3], shoe: [0.; 2], help: 0., hold: 1., bump: -9., rear: 0., front: 0., down: 0, kick: 0., pedal: [0.; 2], hull: d.hull.iter().map(|p| add(*p, com, -1.)).collect(), shell: d.shell.map_or((add(d.min, com, -1.), add(d.max, com, -1.)), |s| (add(s.0, com, -1.), add(s.1, com, -1.))), spun: (-9., 0.), knock: [0.; 3], afloat: 0., rough: 1., want: Input::default(),
            safe: Safe { pos: [0.; 3], q: [0., 0., 0., 1.] }, older: None, safe_at: 0., rescues: 0, limit: 1., blows: vec![], touches: vec![], boost: 0., blow: 0., worn: 0., lead: false, pace: None,
        };
        v.place(land, [0.; 3], 0.);
        v
    }
    pub fn p(&self, i: usize) -> f64 { self.params[i] }
    pub fn numbers(&self) -> usize { self.params.len() }
    /// For scripts of mods: one number of the handling while driving, with what `new` works out of it. false: there is no such number, or the car would come apart with it. How a car stands (its springs, its middle) stays as it was made
    pub fn set_number(&mut self, i: usize, v: f64) -> bool {
        let Some(&was) = self.params.get(i) else { return false }; if !v.is_finite() || was > 0. && v <= 0. || was != 0. && (v / was).abs() > 100. || was > 0. && v < was / 100. || i == 282 { return false; } Arc::make_mut(&mut self.params)[i] = v; let p = |i: usize| self.params[i];
        match i { 0 => self.mass = v, 15 | 16 | 17 | 26 => self.inertia = [p(15) * p(26), p(16) * p(26), p(17) * p(26)], 360 | 361 => self.conv = p(361) * p(360) * RPM, _ => {} } if let Some(g) = i.checked_sub(276).and_then(|k| self.gears.get_mut(k)) { *g = v; } true
    }

    /// Heading in degrees: front = (sin h, 0, cos h)
    /// This car is controlled by the player, as checked by 0x8B1B59.
    pub fn player(&mut self) { self.ground_drag = Some(0.); }
    pub fn place(&mut self, land: &dyn Land, at: V3, heading: f64) {
        let a = heading * PI / 360.; let g = land.ground(at[0], at[2], at[1] + 2.);
        let y = g.map_or(at[1], |g| g.h) - self.wheels[0].refp[1] - self.sag;
        self.pos = [at[0], y, at[2]]; self.q = [0., a.sin(), 0., a.cos()]; self.vel = [0.; 3]; self.ang = [0.; 3];
        self.steer = 0.; self.stick = 0.; self.keys = 0.; self.pad_was = 0.; self.gear = 1; self.shift = 0.; self.rpm = self.p(40); self.shaft = 0.; self.clutch = 0.; self.open = true; self.auto = false;
        if self.ground_drag.is_some() { self.ground_drag = Some(0.); }
        self.tick = 0.; self.react = 0.; self.axle = 0.; self.bal = self.p(345); self.level = 1.; self.push = [0.; 2]; self.gx = 0.; self.side = 0.5;
        self.hits = 0; self.hit = 0.; self.time = 0.; self.lost = 0.; self.was = [0.; 3]; self.shoe = [self.p(365); 2]; self.help = 0.; self.hold = 1.; self.bump = -9.;
        self.rear = 0.; self.front = 0.; self.down = 0; self.kick = 0.; self.boost = 0.; self.blow = 0.;
        for w in &mut self.wheels {
            *w = Wheel { front: w.front, r: w.r, at: w.at, share: w.share, refp: w.refp, spin: w.spin, smoke: w.smoke, spot: w.spot, axle: w.axle, side: w.side, c: -GONE, ..Default::default() };
        }
        self.turn(); self.safe = Safe { pos: self.pos, q: self.q }; self.safe_at = 0.;
    }

    /// Quaternion -> car axes in the world
    pub fn turn(&mut self) {
        let [x, y, z, w] = self.q;
        self.x = [1. - 2. * (y * y + z * z), 2. * (x * y + z * w), 2. * (x * z - y * w)];
        self.y = [2. * (x * y - z * w), 1. - 2. * (x * x + z * z), 2. * (y * z + x * w)];
        self.z = [2. * (x * z + y * w), 2. * (y * z - x * w), 1. - 2. * (x * x + y * y)];
    }
    /// How high the ground is under the wheels
    pub fn under_wheels(&self) -> f64 { self.wheels.iter().filter_map(|w| w.spot).map(|p| p[1]).reduce(f64::min).unwrap_or(self.pos[1] - 0.6) }
    pub fn world(&self, l: V3) -> V3 { add(add(add(self.pos, self.x, l[0]), self.y, l[1]), self.z, l[2]) }
    /// Inverse inertia in the world times t
    pub fn inv_inertia(&self, t: V3) -> V3 {
        [self.x, self.y, self.z].iter().zip(self.inertia).fold([0.; 3], |s, (&a, i)| add(s, a, dot(a, t) / i))
    }
    pub fn vel_at(&self, r: V3) -> V3 { add(self.vel, cross(self.ang, r), 1.) }
    pub fn speed(&self) -> f64 { dot(self.vel, self.z) }
    /// The game's speedometer, km/h
    pub fn shown(&self) -> f64 {
        let v = self.speed().abs();
        3.6 * if v <= 22. { v } else { v * (1. + ((v - 22.) * 0.00995).powf(1.7)).min(1.3) }
    }

    /// Shape of the torque curve
    fn torque(&self, rpm: f64) -> f64 {
        let p = |i| self.p(i); let x = (rpm - p(40)).max(0.) / (p(42) - p(40));
        (if x < p(524) { x / p(524) * (1. - p(522)) + p(522) } else { 1. - (x - p(524)) / (1. - p(524)) * (1. - p(523)) }).max(0.)
    }
    /// The car is already moving: sets wheel, shaft and engine speeds (tests, replaying recordings)
    pub fn rolling(&mut self, v: f64, gear: i32) {
        self.gear = gear; self.axle = v; self.shaft = v / self.conv; self.rpm = self.p(40).max(self.shaft / self.rel()); self.clutch = 1.; self.open = false; self.auto = false;
        for w in &mut self.wheels { w.roll = v; w.rim = v; }
    }
    fn rel(&self) -> f64 { if self.gear < 0 { self.p(275) } else { self.gears[self.gear as usize - 1] } }
    /// Will one of the next two steps, one of the game, be one with forces?
    pub fn due(&self) -> bool { self.tick + 2. * STEP > TICK - 1e-6 }
    /// The most the engine pushes the car at this speed, in the best gear, for one beat (0x8C34F0), and that gear
    fn best(&self, v: f64) -> (f64, usize) {
        let p = |i: usize| self.p(i); let net = |rpm: f64| self.torque(rpm) * 0.25 * p(18) - ((rpm.abs() * p(359) + p(358)) * rpm + p(357)); let n = self.gears.len();
        if v.abs() < self.crawl() { return (net(p(40)) / self.gears[0] / p(361), 1); }
        if v < 0. { let rpm = v / (p(275) * self.conv); return (if rpm > p(42) { 0. } else { net(rpm) / p(275) / p(361) }, 0); }
        (0..n).filter_map(|i| { let rpm = v / (self.gears[i] * self.conv); (rpm < p(186) * p(42) || i + 1 == n).then(|| (net(rpm) / self.gears[i] / p(361), i + 1)) }).fold((0., 1), |a, b| if b.0 > a.0 { b } else { a })
    }
    pub fn most(&self, v: f64) -> f64 { self.best(v).0 }
    /// Already moving when it appears, in the gear that pulls best (0x8AE400)
    pub fn launched(&mut self) { let v = self.speed(); let g = self.best(v).1; self.rolling(v, if g == 0 { -1 } else { g as i32 }); }
    /// How far the pedal has to go for this push at this speed (0x8C3980). The game asks as if the car were in first gear: in a higher one it is all or nothing
    pub fn throttle(&self, v: f64, push: f64) -> f64 {
        let p = |i: usize| self.p(i); match self.best(v).1 { 0 => return -1., 1 => {} _ => return 1. } let rel = self.gears[0]; let rpm = v / (rel * self.conv); let low = (1. - p(364)) * p(40);
        let k = (rel * p(361) * push + (rpm.abs() * p(359) + p(358)) * rpm + p(357)) / (self.torque(rpm) * 0.25 * p(18)).max(1e-9); if k >= 1. { return 1.; } clamp((rpm / (1. - p(364) * k.max(0.)) - low) / (p(42) - low), 0., 1.)
    }
    /// Threshold of slow driving (0x8C2960), 5.5 m/s for the Challenger
    fn crawl(&self) -> f64 { (self.gears[0] * self.conv * self.p(40)).abs() * 2.5 }

    /// What the road does to the steering wheel, 1: a hard push to the left. The front tyres want to roll straight; close to the limit they lose that pull before they slide, and the wheel goes light (ours, not the game's)
    pub fn aligning(&self) -> f64 {
        let (mut push, mut load) = (0., 0.); for w in self.wheels.iter().filter(|w| w.front && w.touch) { let far = clamp(1. - (w.slip.abs() - 0.06) / 0.14, 0.25, 1.); push += dot(w.side, self.x) * w.out[2] * far; load += w.load.abs() / UNIT; } if load <= 0. { return 0.; }
        clamp(-push / load, -1., 1.) - clamp(self.stick, -1., 1.) * 0.08 * clamp(self.speed().abs() / 5., 0., 1.)
    }
    /// Gears by hand on or off. The original has none, so all rules for them are ours
    pub fn by_hand(&mut self, on: bool) { if !on { self.hands = None; } else if self.hands.is_none() { self.hands = Some(self.gear); } }
    /// Revs that a gear would need now, as a part of the most there are; below 0: the car rolls the other way
    fn revs(&self, gear: i32) -> f64 { let rel = if gear < 0 { self.p(275) } else { self.gears[gear as usize - 1] }; self.axle / (rel * self.conv) / self.p(42) }
    /// Would the gearbox take it: not over the revs, and not against the way the car rolls
    fn fits(&self, gear: i32) -> bool { gear == 0 || { let r = self.revs(gear); r < 1.08 && (r >= 0. || self.axle.abs() < 3.) } }
    /// One gear up or down, for a key or a paddle: reverse, none, first and so on. false: the gearbox does not take it
    pub fn next_gear(&mut self, by: i32) -> bool { let Some(now) = self.hands else { return false }; let to = (now + by).clamp(-1, self.gears.len() as i32); let ok = to != now && self.fits(to); if ok { self.hands = Some(to); } ok }
    /// The gear that is held in a shifter with gates. It goes in as soon as the revs allow
    pub fn set_gear(&mut self, gear: i32) { if self.hands.is_some() { self.hands = Some(gear.clamp(-1, self.gears.len() as i32)); } }
    /// Once a beat: the wanted gear goes in, the same way as the game's own change, first clutch, then the throttle matches the revs
    fn obey(&mut self) {
        let Some(to) = self.hands.filter(|g| *g != 0 && *g != self.gear) else { return }; if !self.fits(to) { return; } let turned = (to < 0) != (self.gear < 0); self.gear = to;
        if turned { self.clutch = 0.; self.open = false; self.auto = false; } else { self.auto = true; self.open = true; self.shift = (self.p(516) / TICK + 1e-6).floor(); }
    }

    /// Gear change (0x8C2F00): up near the end of the revs, down when the lower gear has the revs and pulls 5% harder. The game takes p518 x acceleration off the gas first; that is 0 in all 150 cars
    fn change(&mut self, v: f64, gas: f64) {
        let p = |i| self.params[i]; let red = p(42); let conv = self.conv; let at = |rel: f64| v / (rel * conv); let was = self.gear;
        let up = p(183) + (p(186) - p(183)) * gas; let low = p(184) + (p(185) - p(184)) * gas; let g = |i: i32| self.gears[i as usize];
        let spin = (self.rpm + 1.) / (at(g(was - 1)).abs() + 1.); let pull = |rpm: f64, rel: f64| self.torque(rpm) / rel;
        let mut gear = was;
        while (gear as usize) < self.gears.len() {
            let (a, b) = (g(gear - 1), g(gear)); let (next, now) = ((1. + p(362)) * at(b) * spin, at(a) * spin);
            if b / a * next < 1.1 * red * low { break; }
            if now <= red * up && (pull(next, b) <= pull(now, a) * 1.05 || up <= low) { break; }
            gear += 1;
        }
        let mut rpm = self.rpm;
        while gear <= was {
            if gear < 2 { break; }
            let a = g(gear - 2); let lower = at(a);
            if red * low <= lower || pull(lower, a) <= pull(rpm, g(gear - 1)) * 1.05 || up <= low { break; }
            gear -= 1; rpm = lower;
        }
        if gear != was { self.gear = gear; self.auto = true; self.open = true; self.shift = (self.p(516) / TICK + 1e-6).floor(); }
    }

    /// Engine, clutch and shaft, one step of 0.04 s (0x8C3CF0). Checked against the recordings: revs and shaft match in every step.
    /// v: rolling speed of the driven wheels, slip: are the tyres sliding (the game does not change gear then).
    fn engine(&mut self, v: f64, mut gas: f64, slip: bool, locked: bool, turned: bool) {
        let params = self.params.clone(); let p = |i: usize| params[i];
        let (idle, red, back, conv) = (p(40), p(42), self.gear < 0, self.conv);
        if self.auto { // after a gear change the throttle matches the revs by itself
            if !back && self.hands.is_none() {
                while (self.gear as usize) < self.gears.len() && v / (self.rel() * conv) > p(183) * red { self.gear += 1; }
                while self.gear > 1 && v / (self.rel() * conv) < idle { self.gear -= 1; }
            }
            gas = if self.rpm <= v / (self.rel() * conv) { 1. } else { 0. }; self.open = true;
        }
        let slow = v.abs() < self.crawl();
        let slack = |c: &Vehicle| (c.rpm - idle.max(v / (c.rel() * conv))) / (red - idle);
        if !locked && self.rpm >= idle {
            if !slow {
                if self.open || self.auto {
                    if self.shift > 0. { self.shift -= 1.; }
                    else if slack(self).abs() < p(362) || !self.auto { self.open = false; self.auto = false; }
                }
            } else {
                if gas >= 0.1 { if self.open && self.rpm > 0.9 * red { self.clutch = 1.; } self.open = false; } else { self.open = true; }
                self.auto = false;
            }
            if !self.auto && !slip && !back && self.hands.is_none() {
                let odd = slow || self.shaft * v < 0.; let free = slack(self);
                if (free < p(362) || odd) && free < 0.1 { self.change(v, gas); if self.auto { gas = 0.; } }
            }
        }
        if self.gear > 1 || !slow || gas > 0.6 || self.auto || locked {
            if locked || self.rpm < idle { self.open = true; self.auto = false; }
            self.clutch = clamp(self.clutch - if self.open { 1. } else { -0.1 }, 0., 1.);
        } else { // pulling away slowly on light throttle
            let low = (1. - p(364)) * idle; let rel = self.rel(); let want = (conv * rel * ((red - low) * 0.6 + low) * clamp((gas - 0.1) / 0.5, 0., 1.)).abs();
            self.open = self.rpm < idle || (self.shaft / rel < self.rpm) != ((conv * self.shaft).abs() < want);
            self.clutch = if self.open { 0. } else { (self.clutch + 0.01).min(1.) };
        }
        // 0x8C33D1 opens the clutch on the beat that selects the opposite direction.
        if turned { self.clutch = 0.; self.open = true; }
        if self.hands == Some(0) { self.clutch = 0.; self.open = true; self.auto = false; } // no gear
        if self.foot > 0.02 { self.clutch = self.clutch.min(1. - self.foot); }
        if self.rpm > red { gas *= 0.5; }
        let low = (1. - p(364)) * idle; let target = (red - low) * gas + low; let (rpm, old, rel) = (self.rpm, self.shaft, self.rel());
        let power = self.torque(rpm) * clamp((target - rpm) / (p(364) * target).max(100.) + 1., 0., 1.);
        let x = self.speed().abs() / (p(160) * 0.447019); let k = if x < 0.9 { 1. } else if x <= 1. { 1. - ((x - 0.9) / 0.1).powi(4) * gas } else { 1. - gas }; self.limit = k; // speed limiter
        let k = k * (1. + 1.5 * self.boost) * if self.worn >= 1. { 0. } else if self.worn > 0.9 { 0.8 } else { 1. }; // the boost, and a damaged engine (0x8BEE70); that a wreck does not pull is mine
        let drag = ((rpm.abs() * p(359) + p(358)) * rpm + p(357)) * k; /* the same factor for what the engine loses, as in the game */ let (a, b) = (TICK / p(355), TICK / p(356));
        let gap = rpm - old / rel; let cap = p(570) * 0.25 * p(18) * self.clutch; let hold = if gap.abs() <= 0.1 { 0. } else { clamp(p(569) * gap, -cap, cap) / gap * sign(rel) }; // clutch (0x8C3CF0)
        let road = v / conv; let mut pull = p(361) * self.react; let mut load = old - road;
        if load.abs() <= 1e-4 { load = 0.; } else { load = pull / load; if load < 0. { load = -load; pull = -pull; } }
        let rub = 0.002 * old * k; let n = (hold / rel + load) * b + 1.; // drivetrain drag
        let next = (((load * old - pull - rub) * b + old) * hold * a + ((0.25 * p(18) * power * k - drag) * a + rpm) * n) / ((load * b + 1.) * hold * a * rel + n);
        self.rpm = if next.abs() > 20000. { rpm } else { next }; self.kick = (self.rpm - rpm) / a;
        self.shaft = if self.clutch != 0. { (((self.rpm * hold + load * old) - pull - rub) * b + old) / n } else { road };
        self.axle = self.shaft * conv;
    }

    /// The wheel on the other end of the same axle
    pub fn mate(&self, i: usize) -> Option<usize> {
        let w = &self.wheels[i];
        self.wheels.iter().enumerate().filter(|(j, q)| *j != i && q.front == w.front && sign(q.at[0]) != sign(w.at[0])).min_by(|a, b| (a.1.at[2] - w.at[2]).abs().total_cmp(&(b.1.at[2] - w.at[2]).abs())).map(|m| m.0)
    }

    /// Speeds of the driven wheels (0x8C0DF0): each rolls on its own and the differential (p497) shares the excess of the axle.
    /// The wheel on the side with less grip gets more.
    fn spread(&mut self, v: f64) {
        let over = self.axle - v; let weak = self.side.min(1. - self.side); let share = self.p(497);
        let full = 2. * self.p(368) / (4. * self.p(369)) * (v / if over.abs() < 1e-5 { 1e-5 } else { over }).abs();
        let less = if full < 1. - weak { weak / (1. - weak) * full } else { weak };
        for i in 0..self.wheels.len() {
            let mate = self.mate(i).map(|m| self.wheels[m].touch); let left = self.side; let w = &mut self.wheels[i];
            if !(w.share > 0.) { w.over = 0.; continue; }
            let mut part = 1.;
            if share > 1. && over.abs() > 1e-5 {
                part = if !w.touch { if mate == Some(true) { 2. } else { 1. } } else if mate == Some(false) { 0. }
                    else { 2. * if (w.at[0] > 0.) == (1. - left < left) { 1. - less } else { less } };
            }
            w.over = ((part - 1.) * (share - 1.) + 1.) * w.share * over;
        }
    }

    fn mu(&self, slide: f64) -> f64 { self.p(376) * self.p(378) / (self.p(376) + slide) + self.p(377) }

    /// How much of its speed the brake takes from the wheels (1: locked), 0x8BCBB0. The brake bites over a few beats: the front ends at 0.23, the rear locks.
    /// The handbrake locks the rear at once. Gas and brake together when standing: the front is held, the rear spins.
    fn brakes(&mut self, gas: f64, brake: f64, hand: bool, both: f64, v: f64) {
        let p = |i: usize| self.params[i]; let (full, rest, f) = (p(365), p(366), clamp(brake, 0., 1.)); let mut s = self.shoe; let touch = self.wheels.iter().all(|w| !w.front || w.touch);
        let (front, mut rear);
        if f >= p(166) && touch && v.abs() > p(24) && gas < 0.5 {
            s[0] = s[0].min(rest * full).max(s[0] - 25.); front = 1. - s[0] / full;
            s[1] = full - (full - s[0]) * p(393); rear = (front * p(393)).min(1.);
        } else {
            let burn = both > p(166) && gas > 0.5 && v.abs() < p(24);
            if burn { s[0] = (s[0] - 25.).max(0.); front = 1. - s[0] / full; }
            else if f > 1e-5 { s[0] = (1. - (1. - rest) * f) * full; front = 0.95 * f * (1. - rest); }
            else { s[0] = (s[0] + 100.).min(full); front = 1. - s[0] / full; }
            if burn { s[1] = full; rear = 0.; } else { s[1] = full - (full - s[0]) * p(393); rear = clamp(front * p(393), 0., 1.); }
        }
        if hand { rear = 1.; }
        let soften = |k: f64| if k < 0.9 { k / 3.6 } else { k };
        self.shoe = s; self.front = soften(front); self.rear = soften(rear);
    }

    /// Angle of the front wheels (0x8AF860, matches the recordings to about 0.2 deg). At low speed and in a big slide the steering
    /// acts directly; otherwise the wheels follow the direction the front travels in (automatic countersteer p380) plus what the tyre can hold.
    pub fn steering(&mut self, slip: f64, dt: f64) {
        let p = |i: usize| self.params[i]; let v = self.speed(); let lock = p(298) * PI / 180.; let yaw = dot(self.ang, self.y); let old = self.steer;
        let w = self.wheels.iter().find(|q| q.front).expect("front wheel"); let at = w.at[2];
        let seen: Vec<V3> = self.wheels.iter().filter(|q| q.front).filter_map(|q| q.vel).collect(); let mean = |a: V3| seen.iter().map(|q| dot(*q, a)).sum::<f64>() / seen.len() as f64;
        let (along, across) = if seen.is_empty() { (v, dot(self.vel, self.x) + yaw * at) } else { (mean(self.z), mean(self.x)) };
        let path = (if along < 0. { -across } else { across }).atan2(along.abs().max(0.5));
        let lat = if w.vel.is_some() { self.wheels[0].slide } else { -old.sin() * v + old.cos() * (dot(self.vel, self.x) + yaw * at) };
        let b = clamp((v.abs() - 1.) / p(470), 0., 1.); let hold = p(379) * p(368) / p(367) * self.mu(lat.abs());
        let follow = ((p(380) - 1.) * b + 1.) * path; let full = self.stick * lock; let f = (slip.abs() * p(381)).min(1.);
        let mut aim = hold * self.stick + follow;
        if v > p(383) { aim -= yaw * p(382) * clamp((v - p(383)) / (p(384) - p(383)), 0., 1.); }
        aim = (1. - (1. - f) * b) * full + (1. - f) * b * aim;
        let k = (slip.abs() * p(391)).min(1.); let mix = |i: usize, j: usize| p(i) + (p(j) - p(i)) * k;
        // Back towards the direction of travel fast, then slowly just around it, then further out: three speeds within one beat
        let (way, most, near) = (sign(aim - old), mix(389, 390), mix(387, 388)); let (mut now, mut left) = (old, dt);
        if (old - path) * (aim - old) < 0. {
            let t = left.min((aim - old).abs() / most).min((path - old).abs() / most); now += way * most * t; left -= t;
            if (aim - now).abs() < 1e-6 || left < 1e-6 { left = 0.; } else { now = path; }
        }
        if left != 0. && (now - path).abs() < 0.05 { let t = left.min((aim - now).abs().min((0.05 + now - path).abs()) / near); now += way * near * t; left -= t; }
        if left > 0. { now += clamp(aim - now, -mix(385, 386) * left, mix(385, 386) * left); }
        let mut go = now - old; let least = (full - old) * mix(494, 495) * dt;
        if (go.abs() < least.abs() || go * least < 0.) && hold < (full - follow).abs() { go = least; }
        self.steer = clamp(old + go, -lock, lock);
    }

    /// Assist (0x8BD9B0, matches the recordings in every step): the rear's share of the grip and the total level.
    /// Left out: p346-p348 and p372, zero in all 150 cars.
    fn assist(&mut self, input: Input, dt: f64) {
        let hand = input.hand; let p = |i: usize| self.params[i]; let v = self.speed(); let fast = len(self.vel); let yaw = dot(self.ang, self.y);
        let lat = |front: bool| dot(self.vel, self.x) + yaw * self.wheels.iter().find(|q| q.front == front).expect("wheel").at[2]; let back = if v < 0. { -1. } else { 1. };
        let front = (back * lat(true)).atan2(v.abs().max(0.5)); let rear = (back * lat(false)).atan2(v.abs().max(0.01));
        // sideways acceleration, smoothed (+0xD54)
        self.gx += (dot(add(self.vel, self.was, -1.), self.x) / TICK - self.gx) * 0.25; self.was = self.vel;
        let mut bal = p(345) + p(373) * self.push[0] + p(374) * self.push[1] + p(351) * clamp((front - self.steer).sin().abs() * v * 0.03, -1., 1.);
        if v < 0. && input.gas > 0.25 { bal += p(350) * (input.gas - 0.25) / 0.75; } // gas while still rolling back
        if hand && fast > 0.1 { bal += p(349) * v.abs() / fast; }
        self.level = 1. + p(510) * (v / 1000.).powi(2);
        if !hand && rear.abs() > p(353) && fast > p(411) {
            let s = ((fast - p(411)) * p(412)).min(1.) * clamp((rear.abs() - p(353)) * p(354), -1., 1.);
            let with = clamp(self.steer / (p(298) * PI / 180.), -1., 1.); // full strength when steering into the slide, none the other way
            bal += p(352) * s * (1. - clamp((with - sign(rear)).abs() * 0.5, 0., 1.));
            self.level += p(375) * s;
        }
        bal = clamp(bal + p(511) * (v / 1000.).powi(2), 0., 1.);
        let most = p(344) * 25. * dt;
        self.side += clamp(clamp(0.5 + p(496) * self.gx, 0., 1.) - self.side, -most, most);
        self.bal += clamp(bal - self.bal, -most, most);
    }

    /// Pedals (0x8BC6E0, matches the recordings). S brakes at speed; below the threshold it selects reverse at once
    /// and brakes with the engine, so the car passes through zero without a jerk. W works the same way when reversing.
    fn pedals(&mut self, input: Input) -> (f64, f64) {
        let Input { gas, brake, hand, .. } = input; let v = self.speed(); let axle = if hand { v } else { self.axle };
        if let Some(s) = self.pace { let k = (s - self.axle) * 0.05; return (clamp(k, 0., 1.), if s.abs() < 0.1 { 1. } else { clamp(-k, 0., 1.) }); }
        if self.hands.is_some() { self.obey(); return (gas, if gas < 0.1 && brake < 0.1 && axle.abs() < 1. { 1. } else { brake }); } // the pedals do what is written on them
        let limit = self.crawl(); let fast = axle.abs(); let both = gas - brake; let ahead = self.gear > 0; let (mut drive, mut stop) = (gas, brake);
        if fast >= limit {
            if !hand && brake > 0. && ahead && v < -limit || !(axle > 0. || hand || (ahead && gas > 0.)) { drive = -brake; stop = gas; }
        } else if !(gas > 0.1 && brake > 0.1) {
            if both.abs() < 0.6 && both * axle < 0. && fast > 1. { drive = 0.; stop = both.abs(); }
            else if both.abs() < 0.1 && fast < 1. { drive = 0.; stop = 1.; } // standing: the game holds the brake by itself
            else { drive = both; stop = (1. - fast / limit) * clamp(0.3 - both.abs() * 4., 0., 1.); }
        }
        if drive < 0. { self.gear = -1; } else if self.gear < 0 { self.gear = 1; } // releasing reverse selects first again (0x8C340D)
        (drive.abs(), stop)
    }

    /// Pressure of the boost in this beat (0x8BBE30) with the settings of the game's scripts: it shoots up to 1.5 in two beats, holds at 1 and falls in two
    fn blast(&mut self, on: bool) {
        const PART: f64 = 0.05; const MOST: f64 = 1.5; // attack, decay and release take the same time
        if on && self.blow <= 0. { self.blow = 3. * PART; }
        if self.blow <= 0. { self.boost = 0.; return; }
        if self.blow > PART {
            self.boost = if self.blow >= 2. * PART { (self.boost + MOST / PART * TICK).min(MOST) } else { (self.boost + (1. - MOST) / PART * TICK).max(1.) }; self.blow -= TICK;
        } else if on { self.boost = 1.; self.blow = PART; } else { self.boost = (self.boost - TICK / PART).max(0.); self.blow -= TICK; if self.blow <= 0. { self.blow = 0.; self.boost = 0.; } }
    }

    pub fn step(&mut self, land: &dyn Land, input: Input) {
        self.tick += STEP; self.want = Input { steer: clamp(input.steer + self.pad, -1., 1.), ..input };
        if self.tick > TICK - 1e-6 { self.tick -= TICK; self.beat(land, input); }
        self.go(land, STEP);
    }

    /// Puts the wheels on the ground at once, for a car set down in a given place
    pub fn settle(&mut self, land: &dyn Land) {
        for i in 0..self.wheels.len() {
            let q = self.world(self.wheels[i].refp); let Some(g) = land.ground(q[0], q[2], q[1] + 0.6) else { continue };
            let c = g.n[1] * (g.h - q[1]) / dot(g.n, self.y).max(0.3); self.wheels[i].up = clamp(clamp(c, self.p(4), self.p(3)) - self.sag - self.p(25), self.p(292), self.p(188));
        }
    }

    /// The car coasts at a steady speed; collisions are mine
    pub fn go(&mut self, land: &dyn Land, dt: f64) {
        self.time += dt;
        self.pos = add(self.pos, self.vel, dt);
        let ([x, y, z, w], [i, j, k], h) = (self.q, self.ang, dt / 2.);
        let q = [x + h * (i * w + j * z - k * y), y + h * (j * w + k * x - i * z), z + h * (k * w + i * y - j * x), w - h * (i * x + j * y + k * z)];
        let l = q.iter().map(|c| c * c).sum::<f64>().sqrt(); self.q = q.map(|c| c / l);
        self.turn();
        self.collide(land); self.float(land, dt);
        self.rescue(land, dt);
        for i in 0..self.wheels.len() { // where the wheel is drawn; mine: smoothed over a few steps
            let u = &self.wheels[i]; let mut c = -GONE;
            if let (true, Some(at)) = (u.touch, u.contact) { let n = u.n(); c = dot(n, add(at, self.world(u.refp), -1.)) / dot(n, self.y).max(0.3); }
            let to = clamp(clamp(c, self.p(4), self.p(3)) - self.sag - self.p(25), self.p(292), self.p(188)); // 0x88D620
            let spot = u.contact.map(|q| add(q, self.vel, self.tick));
            let u = &mut self.wheels[i];
            u.up += (to - u.up) * 0.3; u.spin += u.rim / u.r * dt; u.spot = spot;
        }
    }

    /// For 2 s after a collision the game calms the turning, 5 % a beat (`postCollisionDamperStrength` 1 times 0.05), and adds up to 33 % grip (0x8B17B0), whichever way the driver steers
    fn recover(&mut self) {
        let yaw = dot(self.ang, self.y); let since = self.time - self.bump;
        self.help = if since < 2. { (self.help + 0.15).min(1.) } else { 0. };
        let k = self.help * (2. - since).min(1.);
        self.hold = if self.help != 0. { 1. + 0.33 * k } else { 1. };
        if self.help != 0. { self.ang = add(self.ang, self.y, -yaw * k * 0.05); }
    }

    /// One ray per wheel, down the car's own axis (0x8BF7B0). A step in the road counts only as far as the wheel has moved sideways,
    /// so a wheel standing at the edge of a kerb does not jump up and down.
    fn cast(&mut self, i: usize, land: &dyn Land) {
        let up = self.y; let z = self.z; let base = self.world(self.wheels[i].refp); let top = add(base, up, HIGH);
        let w = &mut self.wheels[i]; let old = if w.touch { w.contact.map(|c| add(c, w.under, TICK)) } else { None };
        let mut found: Option<(V3, Surface, bool)> = None;
        if up[1] > 0.15 {
            let mut at = top; // where the look begins: on a steep ramp the slope under the wheel's own point may already be higher than that
            for _ in 0..2 {
                let mut g = land.ground(at[0], at[2], top[1]);
                // side of a kerb, or a narrow gap without data: the wheel stays on the plane it was on
                let odd = match g { Some(g) => g.kind == KERB || g.n[1] < 0.15, None => w.ground.is_some() && !land.known(at[0], at[2]) };
                if odd {
                    g = match (old, w.ground) {
                        (Some(q), Some(o)) => Some(Surface { h: q[1] - (o.n[0] * (at[0] - q[0]) + o.n[2] * (at[2] - q[2])) / o.n[1], ..o }),
                        _ => g.map(|g| Surface { h: g.h, n: [0., 1., 0.], kind: 0 }),
                    };
                }
                // no road at the corrected point: the first one counts
                let Some(g) = g else { break };
                let t = dot(g.n, add(top, [at[0], g.h, at[2]], -1.)) / dot(g.n, up).max(0.15); let hit = add(top, up, -t);
                found = Some((hit, g, odd));
                if (hit[0] - at[0]).hypot(hit[2] - at[2]) < 0.02 { break; }
                at = hit;
            }
        }
        let Some((mut hit, g, continued)) = found.filter(|(hit, _, _)| dot(up, add(*hit, base, -1.)) > -GONE) else {
            w.touch = false; w.c = -GONE; w.brush = [0.; 3]; w.load = 0.; w.contact = None; return;
        };
        // 0x8C2080. A plane continued from the previous contact already includes its offset.
        if !continued { hit = add(hit, up, surface_offset(g.kind, hit)); }
        if let Some(old) = old {
            let go = (hit[0] - old[0]).hypot(hit[2] - old[2]); let rise = hit[1] - old[1];
            if go > 0. && go < 0.2 && rise.abs() > go { hit[1] = old[1] + sign(rise) * go; }
            // the rubber stretches by the way the contact moved, less the way the wheel rolled; at most 3 cm (0x8BA170)
            let mut b = add(add(w.brush, add(hit, old, -1.), 1.), w.fwd.unwrap_or(z), -w.rim * TICK); b = add(b, g.n, -dot(b, g.n));
            let l = len(b); w.brush = if l > 0.03 { b.map(|x| x * 0.03 / l) } else { b };
        }
        w.under = land.moves(hit[0], hit[2], g.h); w.ground = Some(g); w.contact = Some(hit); w.c = dot(up, add(hit, base, -1.)); w.touch = true;
    }

    /// From the keys and the stick of a pad to the steering wheel, once a beat (0x899970, 0x899580). Left is positive here and negative in the game.
    /// Keys turn it by 0.09 a beat and by 0.18 on the way back. A stick is not slowed at all: the wheel is even one beat ahead of it, by as much as it has moved since the last beat; the game limits this only to the right.
    fn hands_on(&mut self, keys: f64) {
        if self.direct { self.stick = keys; self.keys = keys; return; }
        let go = keys - self.keys; let pace = if (go < 0.) == (self.keys < 0.) { 0.09 } else { 0.18 }; self.keys += clamp(go, -pace, pace);
        let ahead = (2. * self.pad - self.pad_was).max(-1.); self.pad_was = self.pad; let (a, b) = (ahead, self.keys);
        self.stick = if (a < 0.) != (b < 0.) { a + b } else if a < 0. { a.min(b) } else { a.max(b) };
    }

    /// All forces of one beat, then the change of speed
    pub fn beat(&mut self, land: &dyn Land, input: Input) {
        self.hands_on(input.steer);
        self.recover();
        if self.lead { let lock = self.p(298).to_radians(); let most = 4. * TICK; self.stick = input.steer; self.steer += clamp(clamp(input.steer, -1., 1.) * lock - self.steer, -most, most); }
        else { self.steering(dot(self.vel, self.x).atan2(self.speed().abs().max(0.5)), TICK); }

        for i in 0..self.wheels.len() { self.cast(i, land); }
        self.forces(input);
    }

    /// Angle of one wheel: of the front ones the inner turns more
    pub fn aim(&self, i: usize, steer: f64) -> f64 {
        let l = self.p(392); if !self.wheels[i].front { 0. } else if steer.abs() < 0.01 * l { steer } else { (l / (l / steer.tan() - self.wheels[i].at[0])).atan() }
    }

    /// How far the tyre under this wheel is bent sideways, for the picture (0x874EA0)
    pub fn flex(&self, i: usize) -> f64 { let w = &self.wheels[i]; let k = clamp(w.roll.abs() * 0.2, 0., 1.); -w.lag[0] * k - (1. - k) * dot(w.brush, self.x) }

    /// The beat from the moment it is known where the wheels touch the road
    pub fn forces(&mut self, input: Input) {
        self.limit = 1.; // engine() sets it when the engine runs
        let m = self.mass; let count = self.wheels.len(); let p4 = self.p(4);
        for i in 0..count {
            let w = &self.wheels[i]; let a = self.aim(i, self.steer);
            let n = if w.touch { w.n() } else { self.y }; let axle = add(add([0.; 3], self.x, a.cos()), self.z, -a.sin());
            let fwd = norm(cross(axle, n)); let vel = add(self.vel_at(add(w.contact.unwrap_or_else(|| self.world(w.refp)), self.pos, -1.)), if w.touch { w.under } else { [0.; 3] }, -1.);
            let w = &mut self.wheels[i];
            w.axle = axle; w.fwd = Some(fwd); w.side = cross(n, fwd); w.vel = Some(vel); w.roll = dot(vel, fwd); w.load = 0.;
        }
        let firm = self.wheels.iter().filter(|w| w.touch && w.c > p4).count(); let v = self.wheels.iter().map(|w| w.roll).sum::<f64>() / count as f64;
        self.down = self.wheels.iter().filter(|w| w.touch).count();

        self.blast(input.boost); let hand = input.hand; let was_gear = self.gear; let (gas, brake) = self.pedals(input); let turned = (self.gear < 0) != (was_gear < 0); if turned { self.open = true; } self.pedal = [gas, brake];
        self.assist(input, TICK);
        let still = brake >= 0.9 && gas <= 0.1 && v.abs() < 1.; // standing on the brake: the wheels hold the car in place
        self.brakes(gas, brake, hand, input.gas.min(input.brake), v);
        let mean = |c: &Vehicle, f: fn(&Wheel) -> f64| { let (s, n) = c.wheels.iter().filter(|w| w.share > 0. && w.touch).fold((0., 0), |(s, n), w| (s + f(w), n + 1)); if n > 0 { s / n as f64 } else { 0. } };
        let road = mean(self, |w| w.roll); let slip = (mean(self, |w| w.slip) > 0.3 || mean(self, |w| w.ratio) > 0.7) && gas > 0.2;
        if still && self.gear > 0 { if self.hands.is_none() { self.gear = 1; } self.open = true; self.auto = true; }
        if let Some(s) = self.pace { // the wheels turn as fast as they are told (0x8BEE70)
            self.gear = if s < 0. { -1 } else { self.best(s).1.max(1) as i32 }; self.axle = s; self.shaft = s / self.conv; self.rpm = self.p(40).max(self.shaft / self.rel()); self.clutch = 1.; self.open = false; self.auto = false; self.kick = 0.;
        } else { self.engine(road, gas, slip, still, turned); } self.spread(road);

        let (mut force, mut twist, mut along, mut drag) = ([0., m * self.p(if firm > 0 { 140 } else { 141 }) * TICK, 0.], [0.; 3], 0., 0.);
        let mut push = |f: V3, r: V3| { force = add(force, f, 1.); twist = add(twist, cross(r, f), 1.); };
        self.react = 0.;
        for i in 0..count {
            let lock = if self.wheels[i].front { self.front } else { self.rear }; let w = &mut self.wheels[i];
            w.lock = lock;
            w.rim = if still { 0. } else { (if w.touch { w.roll } else { w.rim * 0.99 }) + w.over }; w.rim *= 1. - w.lock; if still { w.lock = 1.; }
            if !w.touch { w.slip = 0.; w.slide = 0.; w.ratio = 0.; continue; }
            let spring = self.spring(i); let w = &mut self.wheels[i]; w.slide = (w.rim - w.roll).hypot(dot(w.vel(), w.side));
            let more = 1. + 0.2 * self.boost; /* tractionTweak (0x8BD170) */ let (fx, fy) = self.tyre(i, still); let (fx, fy) = (fx * more, fy * more); let w = &mut self.wheels[i]; w.out = [spring, fx, fy]; let w = &self.wheels[i]; let n = w.n();
            // rolling resistance (0x8BA760): along the wheel, not along the car's motion
            let roll = -0.25 * self.p(13) / count as f64 * w.roll * w.roll.abs().min(1.) * self.limit; // times the limiter, as in the game (handling.md of driversf-forza)
            if w.share > 0. && !still { self.react += fx; } // what holds a standing car does not load the engine (+0x148)
            let pull = add([0.; 3], w.fwd(), fx); let rest = add(add(add([0.; 3], w.side, fy), w.fwd(), roll), self.sprung(n), spring);
            along += dot(pull, self.z); drag += dot(rest, self.z);
            // The forces act above the contact with the road (0x8BD170), so the car leans less
            let r = add(w.contact.unwrap_or(self.pos), self.pos, -1.);
            if w.c <= p4 { let flat = add(r, self.y, -dot(r, self.y)); push(pull, flat); push(rest, flat); }
            else { push(pull, if w.front { r } else { add(r, self.y, 0.25 * w.r) }); push(rest, add(r, self.y, self.p(if w.front { 527 } else { 528 }))); }
        }
        // The engine speeding up leans the body the other way (0x8BEE70); p512 is the direction of the crankshaft
        if self.down > 0 { let (s, c) = self.p(512).sin_cos(); twist = add(add(twist, self.x, self.kick * s), self.z, -self.kick * c); }
        self.push = [along, drag]; // tyre forces along the car: lengthwise, then drag and side force of the steered wheels (+0xD64, +0xD68)

        let fast = len(self.vel); let top = self.speed().abs() / (self.p(160) * 0.447019);
        let mut ground = 0.; if let Some(was) = self.ground_drag {
            let wheels = self.wheels.iter().filter(|w| w.touch && w.ground.is_some_and(|g| g.kind >= 0 && g.kind & 127 == 0x38)).count();
            ground = ground_drag_step(was, self.speed(), wheels, self.wheels.len()); self.ground_drag = Some(ground);
        }
        let force = add(force, self.vel, -(self.p(509) + ground * 0.6) * self.limit * fast - if top > 1. { 0.02 * m * (top - 1.).min(1.) } else { 0. });
        self.vel = add(self.vel, force, 1. / m);
        self.ang = add(self.ang, self.inv_inertia(twist), 1.);
        let calm = (1. - self.p(14)) * if len(self.ang) > 5. { 0.9 } else { 1. }; self.ang = self.ang.map(|x| x * calm); // damping of rotation (0x8BE990)
        if firm * 2 <= count { self.level_out(fast); }
        for w in &mut self.wheels { warm(w); }
    }

    /// In the air the nose slowly follows the path of the flight (0x8BE410)
    fn level_out(&mut self, fast: f64) {
        let p = |i: usize| self.params[i]; let s = clamp((fast - 5.) * 0.05, 0., 1.) * p(532);
        if !(s > 0.) { return; }
        let way = add(self.vel, [0., 1., 0.], p(141) * p(533)); let axis = cross([0., 1., 0.], way);
        if len(axis) < 0.001 { return; }
        let n = norm(cross(way, axis)); let a = norm(axis); let up = add(self.y, cross(self.ang, [0., 1., 0.]), p(533));
        let now = norm(add(up, a, -clamp(dot(a, up), -0.5, 0.5))); let turn = cross(n, now);
        if len(turn) < 0.001 { return; }
        self.ang = add(self.ang, norm(turn), -s * clamp(1. - (1. - dot(n, now)) * p(534), 0., 1.));
    }

    /// The spring pushes along the road's normal, but never forwards or back along the car
    fn sprung(&self, n: V3) -> V3 { norm(add(n, self.z, -dot(n, self.z))) }

    /// Spring, damper and anti-roll bar of one wheel (0x8BA900)
    fn spring(&mut self, i: usize) -> f64 {
        let p = |i: usize| self.params[i]; let w = &self.wheels[i]; let mate = self.mate(i).map_or(w.c, |m| self.wheels[m].c);
        let mut x = w.c + (w.c.max(0.) - mate.max(0.)) * p(498);
        let n = w.n(); let lean = dot(n, self.y); let (low, long) = (p(4), p(3)); let k = p(1) * if w.front { 1. } else { p(505) } * (1. + p(507) * clamp(x / long, 0., 1.));
        if x <= 0. || lean < 0. { return 0.; }
        if x > long { x = (x - long) * 5. + long; } else if x <= low { x = 0.; } else if x < low + 0.1 { x = (x - low) / 0.1 * (low + 0.1); }
        let rate = -dot(w.vel(), n) * TICK; let f = (k * x + p(2) * if w.front { 1. } else { p(506) } * rate * if rate > 0. { 1. } else { p(508) }).max(0.);
        let up = self.y; let w = &mut self.wheels[i];
        w.vel = Some(add(w.vel(), up, rate / TICK)); w.load = f * UNIT;
        f * clamp(lean * 3., 0., 1.)
    }

    /// The tyre (0x8B8110): c < 1 the force grows with slip, c >= 1 full friction against the direction of the slide.
    /// Slip angle and slip ratio build up over the road covered (lag), so the tyre answers late at low speed. Returns the force along and across the wheel.
    fn tyre(&mut self, i: usize, still: bool) -> (f64, f64) {
        let w = &self.wheels[i]; let p = |i: usize| self.params[i]; let (n, vl, vs, speed) = (w.n(), w.roll, dot(w.vel(), w.side), len(w.vel()));
        if still { // holds the car in place (+0x15F)
            let l = (0.03 / (speed * 0.02).max(1e-9)).min(1.) * 0.02; let k = -100. * self.mass * TICK; let b = add(w.brush, w.vel(), l); let out = (k * dot(b, w.fwd()), k * dot(b, w.side));
            let w = &mut self.wheels[i]; w.slip = 0.; w.ratio = 0.; w.lag = [0.; 2];
            return out;
        }
        let kind = w.ground.map_or(-1, |g| g.kind);
        let part = if w.front { 1. - self.bal } else { self.bal } * if w.at[0] > 0. { 1. - self.side } else { self.side } * self.level * self.level;
        let turn = w.rim - vl; let slide = turn.hypot(vs); let a4 = 4. * p(369); let side1 = p(367) * if w.front { 1. } else { p(517) }; let most = p(368) * self.hold;
        let angle = vs.atan2(vl.abs().max(5.)); let s = turn / vl.abs().max(1.5);
        // lag of the slip angle; below 5 m/s it winds up like a spring
        let k = (vl.abs() * 3. * TICK).min(1.); let was = w.lag[0]; let slow = 1. - vl.abs() / 5.;
        let mut a = (1. - k) * was + angle * k * 0.1 + if slow > 0. { vs * slow * 0.1 * TICK } else { 0. };
        if a * was < 0. && was.abs() <= a.abs() { a = -0.5 * was; }
        a = clamp(a, -most * 0.1 / side1, most * 0.1 / side1);
        let mut q = w.lag[1];
        if s.abs() > 1e-5 || q.abs() > 1e-5 {
            let j = ((s.abs() * 50. + 1.) * (speed * TICK).max(0.1)).min(1.);
            q = clamp((1. - j) * q + s * j * 0.1, -most * 0.1 / a4, most * 0.1 / a4);
        }
        let c = (s * a4).hypot(angle * side1) / most; let x = c.min(1.);
        let lat = a * 10. * side1 * part / (s * p(515)).hypot(1.); let long = q * 10. * a4 * part / (angle * p(514)).hypot(1.);
        let mut road = grip(kind);
        if road > 1. && slide < 10. { road = (1. - slide / 10.) * (1. - road) + road; }
        let full = clamp((road - 1.) * p(525) + 1., 0., 2.) * part * most;
        let lean = clamp(dot(w.side, w.axle).abs(), 0., 1.).acos(); let tilt = clamp(1. - (lean.max(p(413)) - p(413)) * p(414), 0.1, 1.); // a wheel leaning far from the road loses grip
        let mut mu = self.mu(slide); let steep = 1. - (1. - 2. * n[1]).abs(); let slowly = speed * speed * 0.2;
        if slowly < 3. { mu *= 1. + 25. * ((1. / (slowly + 1.) - 0.25) * steep).max(0.) * clamp((1.2 - road) * 2., 0., 1.); } // holds better on a steep slope when almost standing
        // direction of the slide; almost standing (below 2.24 m/s): of the stretched rubber
        let d = if speed * speed <= 5. { [-dot(w.brush, w.fwd()) / 0.03, -dot(w.brush, w.side) / 0.03] } else { [turn / slide.max(1.), -vs / slide.max(1.)] };
        let fade = 1. - clamp((p(4) - w.c) / GONE, 0., 1.); // hanging lower than the springs reach
        // a sliding tyre heats up and grips up to p530 harder (+0x140, p529-p531)
        let warm = if w.heat <= 0.5 { 1. } else { 1. + (2. * w.heat - 1.) * (p(530) * p(531) / (turn.abs() + p(531)) + p(529) - 1.) }; let all = mu * tilt * fade * warm;
        // soft ground: other friction, and the wheel digs in, the faster it slides the harder it pushes
        let firm = if soft(kind) { p(526) } else { 1. }; let dig = if soft(kind) && p(519) > 0. { (p(519) / p(521) - p(519) / (p(521) + slide)) * fade * part } else { 0. };
        let out = (all * ((1. - x) * long + x * full * d[0]) * firm + dig * d[0], all * (x * full * d[1] - (1. - x) * lat) * firm + dig * d[1] * p(520));
        let w = &mut self.wheels[i]; w.lag = [a, q]; w.slip = angle; w.ratio = s;
        out
    }

    /// A blow at a point by the game's own `law`; made: friction, bounce, hold
    fn strike(&mut self, at: V3, n: V3, made: [f64; 3], other: Option<f64>) -> f64 {
        let r = add(at, self.pos, -1.); let v = self.vel_at(r); let vn = dot(v, n); if vn >= 0. { return 0.; } self.touches.push(crate::crash::Touch { at, n, fast: -vn, slide: add(v, n, -vn), car: other.is_some(), soft: false });
        let give = |d: V3| add(mulk(d, 1. / (self.mass * BODY)), cross(self.inv_inertia(cross(r, d)), r), 1.);
        let k = [give([1., 0., 0.]), give([0., 1., 0.]), give([0., 0., 1.])]; let det = dot(k[0], cross(k[1], k[2])); if det.abs() < 1e-30 { return 0.; }
        let whole = [dot(mulk(v, -1.), cross(k[1], k[2])) / det, dot(k[0], cross(mulk(v, -1.), k[2])) / det, dot(k[0], cross(k[1], mulk(v, -1.))) / det];
        let first = -vn / dot(give(n), n); self.push(r, n, vn, law(whole, n, first, made), other)
    }
    /// The push of a blow into the car's speed and turning
    fn push(&mut self, r: V3, n: V3, vn: f64, total: V3, other: Option<f64>) -> f64 {
        let mut turn = self.inv_inertia(cross(r, total));
        // after a hit the turning stays between 0.35 rad/s the other way and 0.35 more than before (0x87FE00); the rest of the push goes into its path
        if self.time - self.spun.0 >= 1. / 120. { self.spun = (self.time, dot(self.ang, self.y)); }
        let (now, was) = (dot(self.ang, self.y), self.spun.1); let (low, high) = (was.min(0.) - HIT_SPIN, was.max(0.) + HIT_SPIN); let yaw = dot(turn, self.y);
        if now + yaw > high && yaw > 0. || now + yaw < low && yaw < 0. {
            turn = add(turn, self.y, clamp(now + yaw, low, high) - now - yaw);
        }
        let mass = self.mass * BODY; self.vel = add(self.vel, total, 1. / mass); if len(total) >= 0.5 * mass { self.knock = add(self.knock, total, 1. / mass); }
        self.ang = add(self.ang, turn, 1.);
        // 0x89EA90: the full impulse, including friction. Against a car only our share acts.
        let impulse = len(total);
        let speed = other.map_or(impulse / mass, |m| {
            let m = m * BODY; let divisor = mass.min(mass.min(m) + LEVEL);
            impulse * (m / (m + mass)) / divisor
        });
        if speed >= 0.5 { let own = |v: V3| [dot(v, self.x), dot(v, self.y), dot(v, self.z)]; self.blows.push((add(own(r), self.com, 1.), own(n), speed, other.is_some())); }
        -vn
    }
    /// Pushes the car out of an obstacle; returns how hard it hit
    pub fn solve(&mut self, at: V3, n: V3, depth: f64) -> f64 { self.pos = add(self.pos, n, depth.min(0.3)); let v = self.vel_at(add(at, self.pos, -1.)); let s = (dot(v, v) * SLOW).min(1.); self.strike(at, n, [AT_GROUND[0] * s, AT_GROUND[1] * s + 0.0001, AT_GROUND[2]], None) }

    /// Points of its underside
    pub fn under(&self) -> Vec<V3> { let (l, h) = self.shell; let y = self.lo[1]; let mut all = vec![]; for i in 0..=2 { for j in 0..=4 { all.push(self.world([mix(l[0], h[0], i as f64 / 2.), y, mix(l[2], h[2], j as f64 / 4.)])); } } all }
    /// A blow against something that can be moved: its outline from above, lowest and highest point, speed, mass. Both get their share. Returns the place, the push on the other (N·s) and how fast they met
    pub fn bump(&mut self, other: &[crate::collision::P2], lo: f64, hi: f64, vel: V3, mass: f64) -> Option<(V3, V3, f64)> {
        let y = self.pos[1]; if y + self.lo[1] > hi || y + self.hi[1] < lo { return None; } let (l, h) = self.shell; let own = hull([[l[0], l[2]], [h[0], l[2]], [h[0], h[2]], [l[0], h[2]]].map(|[a, b]| { let p = self.world([a, 0., b]); [p[0], p[2]] }).to_vec());
        let o = overlap(&own, other)?; let n = [o.n[0], 0., o.n[1]]; let at = [o.at[0], y, o.at[1]]; let k = mass / (mass + self.mass); self.pos = add(self.pos, n, (o.depth * k).min(0.3)); let (v, w) = (self.vel, self.ang); let s = (dot(v, v).max(dot(vel, vel)) * SLOW).min(1.); self.vel = sub(self.vel, vel); let (from, felt) = (self.vel, self.knock);
        let fast = self.strike(at, n, [AT_CAR[0] * s, AT_CAR[1], AT_CAR[2]], Some(mass)); let gain = sub(self.vel, from); self.vel = add(v, gain, k); self.ang = add(w, sub(self.ang, w), k); self.knock = add(felt, sub(self.knock, felt), k); if fast > 0.3 { self.bump = self.time; self.hit = self.hit.max(fast * k); } Some((at, mulk(gain, -k * self.mass), fast))
    }
    /// A blow that somebody else has worked out, in the units of `bump`: its share for this car, and the mass of the one who struck
    pub fn struck(&mut self, at: V3, push: V3, mass: f64) {
        let k = mass / (mass + self.mass); let (v, w, felt) = (self.vel, self.ang, self.knock);
        // the whole push first, as `bump` does, so that the damage is the same
        self.push(sub(at, self.pos), norm(push), 0., mulk(push, BODY / k), Some(mass));
        self.vel = add(v, sub(self.vel, v), k); self.ang = add(w, sub(self.ang, w), k); self.knock = add(felt, sub(self.knock, felt), k); self.bump = self.time;
    }
    fn collide(&mut self, land: &dyn Land) {
        let (lo, hi, pos) = (self.lo, self.hi, self.pos); let y = pos[1]; let (floor, roof) = (y + lo[1] + 0.35, y + hi[1]);
        let (l, h) = self.shell; let corners = [[l[0], l[2]], [h[0], l[2]], [h[0], h[2]], [l[0], h[2]]].map(|[a, b]| self.world([a, 0., b]));
        let mut hard = 0f64; self.blows.clear(); self.touches.clear();
        let body = hull(corners.iter().map(|c| [c[0], c[2]]).collect()); let reach = (hi[2] - lo[2]).hypot(hi[0] - lo[0]) / 2. + 0.5;
        for b in land.solids(pos[0], pos[2], reach) {
            if b.hi < floor || b.lo > roof { continue; }
            let Some(o) = overlap(&body, &b.hull) else { continue };
            // a ramp is met by the nose before the wheels are on it: as far as the nose reaches out, the slope may rise under it; and on the ramp the car leans with it
            let own = self.world([0., lo[1] + 0.35, 0.]); let lean = own[1] - ((o.at[0] - own[0]) * self.y[0] + (o.at[1] - own[2]) * self.y[2]) / self.y[1].max(0.5); let rise = b.rise(); let low = if rise > 0. && rise < 0.8 { floor.max(lean) + rise * NOSE } else { floor };
            if !b.blocks(o.at[0], o.at[1], low, roof.max(low + 0.5)) { continue; }
            hard = hard.max(self.solve([o.at[0], y, o.at[1]], [o.n[0], 0., o.n[1]], o.depth));
        }
        for i in 0..4 { for s in [0., 0.33, 0.67] {
            let q = add(add([0.; 3], corners[i], 1. - s), corners[(i + 1) % 4], s);
            let Some(w) = land.wall(q[0], y, q[2]) else { continue };
            let behind = !w.solid && w.depth + dot(w.n, add(q, self.pos, -1.)) > 0.; // the middle of the car is on the other side
            if behind && w.depth < 0.3 { hard = hard.max(self.solve([q[0], y, q[2]], mulk(w.n, -1.), 0.3 - w.depth)); }
            else if !behind && (w.solid || w.depth < 1.) { hard = hard.max(self.solve([q[0], y, q[2]], w.n, w.depth)); }
        } }
        // underside and roof against the ground: the boxes of the game (UPVH), without them the box around the car with its underside at axle height
        let belly = (lo[1] + 0.15).max(self.wheels[0].at[1]); let own = self.hull.clone(); let plain = [[0, 0, 0], [0, 0, 1], [1, 0, 0], [1, 0, 1], [0, 1, 0], [0, 1, 1], [1, 1, 0], [1, 1, 1]].map(|c| [if c[0] == 1 { hi[0] } else { lo[0] }, if c[1] == 1 { hi[1] - 0.1 } else { belly }, if c[2] == 1 { hi[2] - 0.3 } else { lo[2] + 0.3 }]);
        let mut inner = vec![]; if land.narrow() { let (l, h) = self.shell; for x in [0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875] { for z in [0., 0.25, 0.5, 0.75, 1.] { inner.push([mix(l[0], h[0], x), l[1], mix(l[2], h[2], z)]); } } }
        for c in if own.is_empty() { &plain[..] } else { &own[..] }.iter().chain(&inner) {
            let q = self.world(*c);
            // deeper under the top of a box it stands beside it: a barrier must not lift the car onto itself
            if let Some(mut g) = land.ground(q[0], q[2], y + 1.) {
                if g.n[1] < 0.5 { g.n = [0., 1., 0.]; } // a point just inside the face of a kerb or of a ramp's sheet is nearer to its top: the body is lifted over the edge, not stopped by it (192 touches on the ramp in the game, none of them steep)
                if g.h > q[1] && g.h - q[1] < if g.kind == -1 || g.kind == crate::traffic::ROUGH { 0.25 } else { 1. } { self.pos[1] += ((g.h - q[1]) * 0.2).min(0.02); let u = land.moves(q[0], q[2], g.h); self.vel = add(self.vel, u, -1.); let w = self.vel_at(add(q, self.pos, -1.)); let how = if g.kind == crate::traffic::ROUGH { [AT_DECK[0] * (dot(w, w) * SLOW).min(1.), AT_DECK[1], AT_DECK[2]] } else { AT_GROUND }; self.strike(q, g.n, how, None); if let Some(t) = self.touches.last_mut().filter(|t| t.at == q) { t.soft = soft(g.kind); } self.vel = add(self.vel, u, 1.); }
            }
        }
        if hard > 0.3 { self.bump = self.time; }
        self.hit = hard.max(self.hit - 20. * STEP);
        if hard > 2. { self.hits += 1; }
    }

    /// Fell out of the collision data: go back to the last good place
    fn rescue(&mut self, land: &dyn Land, dt: f64) {
        if self.afloat > 0. || self.pos[1] > -8. && land.wet(self.pos[0], self.pos[2]) { self.lost = 0.; return; }
        if land.ground(self.pos[0], self.pos[2], self.pos[1] + 0.5).is_some_and(|g| self.pos[1] - g.h < 60.) {
            self.lost = 0.;
            if self.down == 4 && self.y[1] > 0.7 && self.time - self.safe_at > 0.5 { self.older = Some(self.safe); self.safe = Safe { pos: self.pos, q: self.q }; self.safe_at = self.time; }
            return;
        }
        if self.pos[1] > self.safe.pos[1] - 5. { self.lost = 0.; return; } // a gap in the ground under a jump is no fall: only what has dropped 5 m below the last safe place is caught (Timmy, ../ReDSF-timmy3/FINDINGS.md)
        self.lost += dt;
        if self.lost < 0.25 { return; }
        let s = self.older.unwrap_or(self.safe);
        self.pos = [s.pos[0], s.pos[1] + 0.1, s.pos[2]]; self.q = s.q; self.vel = [0.; 3]; self.ang = [0.; 3];
        self.lost = 0.; self.rescues += 1; self.turn();
    }

    pub fn heading(&self) -> f64 { self.z[0].atan2(self.z[2]) * 180. / PI }
    /// Put it on its wheels in the same place
    pub fn flip(&mut self, land: &dyn Land) { self.place(land, self.pos, self.heading()); }
}

/// Heat of a sliding tyre (0x8B7010)
fn warm(w: &mut Wheel) {
    let (across, spin) = (dot(w.vel(), w.side).abs(), (w.roll - w.rim).abs());
    let skid = if w.touch { (0.5 * (across - 0.15 * w.rim).max(0.) + spin - 2.5).max(0.) } else { 0. };
    w.smoke = (skid * 0.25).min(1.) * (1. - (1. - w.heat) * 0.65); // how much it smokes and marks the road (0x8B9C40); visible above 0.1
    let sweep = if w.touch { (across - 0.25534 * w.rim).max(0.) * 0.5 + spin } else { 0. };
    let cap = if w.touch { clamp(2. * grip(w.ground.map_or(-1, |g| g.kind)) - 1., 0., 1.) } else { 0. };
    w.heat = if w.touch && sweep > 5. && w.heat < cap { w.heat + (cap - w.heat) * ((sweep - 5.) * 10.).min(1.) * cap.max(0.25) * TICK } else { w.heat * (1. - 0.01 * ((1. - cap) * 1.5 + 1.)) };
}

#[cfg(test)] mod as_the_game_pairs { use super::*;
    struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<crate::collision::Surface> { Some(crate::collision::Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<crate::collision::Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&crate::collision::Solid> { vec![] } }
    /// The partner of a wheel stands beside it, also with six wheels (0x8B7C10 has them by number: 0 and 2, 1 and 3, 4 and 5, 6 and 7; whether the game puts the wheels of a file in another order first was not checked). Needs the game
    #[test] fn wheels_of_an_axle() {
        let Ok(game) = crate::data::need_game() else { return }; let g = crate::data::garage(&game).unwrap(); let (mut six, mut other) = (0, vec![]);
        for id in g.list.iter().map(|i| i.id) { let Ok(c) = g.load(id, 0) else { continue }; let v = Vehicle::new(&c.drive, &Flat); let n = v.wheels.len(); if n < 4 { continue; } six += (n > 4) as usize; if (0..n).any(|i| v.mate(i) != Some(if i < 4 { i ^ 2 } else { i ^ 1 })) { other.push((id, n)); } for i in 0..n { let m = v.mate(i).unwrap(); assert!(v.mate(m) == Some(i) && (v.wheels[m].at[2] - v.wheels[i].at[2]).abs() < 0.2, "car {id}, wheels {i} and {m} of {n}"); } }
        println!("{six} with more than four wheels; {} not numbered like that in the file", other.len()); assert!(six >= 10);
    }
    /// The heavier of two counts at most 4000 more than the lighter one (0x89EA90 with the script's number)
    #[test] fn a_lorry_and_a_small_car() {
        let Ok(game) = crate::data::need_game() else { return }; let c = crate::data::garage(&game).unwrap().load(62, 0).unwrap(); let hit = |own: f64, other: f64| { let mut v = Vehicle::new(&c.drive, &Flat); v.mass = own / BODY; v.push([0., 0., 1.], [0., 0., -1.], -5., [0., 0., -100000.], Some(other / BODY)); v.blows[0].2 };
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} {b}"); near(hit(10000., 1000.), 100000. / 11. / 5000.); near(hit(3000., 3000.), 100000. / 2. / 3000.);
    }
}
#[cfg(test)]
mod law_of_a_blow {
    use super::*;
    #[test] fn sticks_slides_and_pulls() {
        let up = [0., 0., 1.]; let near = |a: V3, b: V3| assert!(len(sub(a, b)) < 1e-9, "{a:?} {b:?}");
        near(law([1., 0., 10.], up, 10., [0.5, 0., 1.]), [1., 0., 10.]); // little sideways: the friction holds all of it
        near(law([1., 0., 10.], up, 10., [0.5, 0.1, 0.5]), [0.5, 0., 11.]); // half of it, and a tenth of the way in comes back
        near(law([20., 0., 10.], up, 10., [0.5, 0., 1.]), [5., 0., 10.]); // much sideways: friction times the push
        near(law([5., 0., -30.], up, 10., [0.5, 0., 1.]), [5., 0., -30.]); // the original compares squares: a push that pulls has as much friction as one that presses
    }
}

#[cfg(test)]
mod falls {
    use super::*; use crate::collision::*;
    /// Flat ground at 0, with a gap from z 0 to 20 m (Timmy's case), or nothing at all from z 0 on
    struct Gap { void: bool } impl Land for Gap {
        fn ground(&self, _: f64, z: f64, top: f64) -> Option<Surface> { (top >= 0. && (z < 0. || !self.void && z >= 20.)).then_some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) }
        fn known(&self, _: f64, z: f64) -> bool { z < 0. || !self.void && z >= 20. } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    /// A jump over a gap flies on at its speed; a car that drives off into nothing is put back. Needs the game
    #[test] fn a_jump_is_no_fall() {
        let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(255, 0).unwrap();
        for void in [false, true] { let land = Gap { void };
            let mut v = Vehicle::new(&c.drive, &land); v.place(&land, [0., 0., -50.], 0.); v.rolling(40., 3); v.vel = [0., 0., 40.]; for _ in 0..240 { v.step(&land, Input::default()); }
            v.pos = [0., 3., -0.05]; v.vel = [0., 2., 40.]; v.ang = [0.; 3]; for _ in 0..(if void { 1200 } else { 150 }) { v.step(&land, Input::default()); }
            if void { assert_eq!(v.rescues, 1, "a fall into nothing is caught"); } else { assert!(v.rescues == 0 && v.pos[2] > 20. && v.vel[2] > 35., "the jump goes on: {:?} {:?}", v.pos, v.vel); }
        }
    }
}

#[cfg(test)] mod ground_drag_tests {
    use super::*;
    struct Ground(i32);
    impl Land for Ground {
        fn ground(&self, _: f64, _: f64, top: f64) -> Option<Surface> { (top >= 0.).then_some(Surface { h: 0., n: [0., 1., 0.], kind: self.0 }) }
        fn known(&self, _: f64, _: f64) -> bool { true }
        fn wall(&self, _: f64, _: f64, _: f64) -> Option<crate::collision::Wall> { None }
        fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&crate::collision::Solid> { vec![] }
    }
    #[test] fn only_the_player_builds_ground_drag() {
        let Ok(dir) = crate::data::need_game() else { return };
        let car = crate::data::garage(&dir).unwrap().load(255, 0).unwrap();
        let (mut player, mut other) = (Vehicle::new(&car.drive, &Ground(0x38)), Vehicle::new(&car.drive, &Ground(0x38)));
        player.player();
        for c in [&mut player, &mut other] { c.vel = [0., 0., 20.]; c.beat(&Ground(0x38), Input::default()); }
        assert!((player.ground_drag.unwrap() - 0.016).abs() < 1e-8);
        assert!(other.ground_drag.is_none());
        assert!(player.vel[2] < other.vel[2]);
        let was = player.ground_drag.unwrap(); player.beat(&Ground(5), Input::default());
        assert!((player.ground_drag.unwrap() - (was - TICK / 1.5).max(0.)).abs() < 1e-8);
    }
    #[test] fn rises_by_forward_distance_and_decays_off_surface() {
        assert!((ground_drag_step(0., 25., 2, 4) - 0.01).abs() < 1e-9);
        assert_eq!(ground_drag_step(0.99, 100., 4, 4), 1.);
        assert!((ground_drag_step(1., 25., 0, 4) - (1. - TICK / 1.5)).abs() < 1e-9);
        assert_eq!(ground_drag_step(0., -25., 4, 4), 0.);
        assert_eq!(ground_drag_step(0., 25., 0, 0), 0.);
        let mut d = 0.; for _ in 0..50 { d = ground_drag_step(d, 25., 4, 4); }
        assert!((d - 1.).abs() < 1e-9);
        for _ in 0..38 { d = ground_drag_step(d, 25., 0, 4); } assert_eq!(d, 0.);
    }
}

#[cfg(test)] mod direction_tests {
    use super::*;
    struct Flat;
    impl Land for Flat {
        fn ground(&self, _: f64, _: f64, top: f64) -> Option<Surface> { (top >= 0.).then_some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) }
        fn known(&self, _: f64, _: f64) -> bool { true }
        fn wall(&self, _: f64, _: f64, _: f64) -> Option<crate::collision::Wall> { None }
        fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&crate::collision::Solid> { vec![] }
    }
    #[test] fn reverse_opens_the_clutch_before_it_grips() {
        let Ok(dir) = crate::data::need_game() else { return };
        let car = crate::data::garage(&dir).unwrap().load(62, 0).unwrap();
        let mut v = Vehicle::new(&car.drive, &Flat); v.place(&Flat, [0.; 3], 0.); v.rolling(4., 1); v.vel = mulk(v.z, 4.);
        let brake = Input { brake: 1., ..Input::default() };
        v.beat(&Flat, brake); assert_eq!(v.gear, -1); assert!(v.open && v.clutch == 0.);
        v.beat(&Flat, brake); assert!(!v.open && (v.clutch - 0.1).abs() < 1e-8);
        v.beat(&Flat, Input::default()); assert_eq!(v.gear, 1); assert!(v.open && v.clutch == 0.);
    }
}
