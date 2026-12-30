//! Chase camera that behaves like the one in the game. From the former web version; written after studying Driver.exe (0x5B0AD0, start 0x5B0400).
//! Step of 1/120 s. Notes and what is missing: docs/physics.md.
use crate::{math::*, vehicle::Vehicle};
use std::{f64::consts::PI, sync::OnceLock};

pub const CAM_STEP: f64 = 1. / 120.;
const RAD: f64 = PI / 180.;

/// The game's own noise (0x8BB2B0, 0x8BB7C0), its table made anew the same way (0x8BBAD0, start value 0x1E22B): the shake over a rough road is the same at the same place.
/// Compared with the table in the running game number by number on 2026-12-28. Directions for two axes, steps for one, the order
type Noise = (Vec<[f64; 2]>, Vec<f64>, Vec<usize>);
fn table() -> &'static Noise {
    static TABLE: OnceLock<Noise> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut v = 0x1E22Bu32 | 1; let mut s = [0u32; 17]; for x in &mut s { *x = v; v = v.wrapping_mul(0x1E0F3).wrapping_add(0x23EC4E); }
        let mut i = 0; let mut draw = move || { i = (i + 16) % 17; s[i] = s[i].wrapping_add(s[(i + 5) % 17]); s[i] }; for _ in 0..20 { draw(); }
        let (mut two, mut one) = (vec![], vec![]); for _ in 0..256 { let mut n = || (draw() & 511) as f64 / 256. - 1.; one.push(n()); let (a, b) = (n(), n()); let l = a.hypot(b); two.push([a / l, b / l]); for _ in 0..3 { n(); } }
        let mut t: Vec<usize> = (0..256).collect(); for i in (1..256).rev() { let k = (draw() & 255) as usize; t.swap(i, k); }
        for _ in 0..2 { let k = (draw() & 255) as usize; t.push(t[k]); } t.resize(512, 0); // the game fills only two entries past the end, behind them are zeros
        (two, one, t)
    })
}
pub(crate) fn noise(x: f64, y: f64) -> f64 {
    let (g, _, t) = table(); let (i, j) = (x.floor(), y.floor()); let (a, b) = (x - i, y - j); let e = |q: f64| q * q * (3. - 2. * q); let (i, j) = (i as i64, j as i64);
    let at = |m: i64, n: i64| { let c = g[t[t[((i + m) & 255) as usize] + ((j + n) & 255) as usize]]; c[0] * (a - m as f64) + c[1] * (b - n as f64) };
    mix(mix(at(0, 0), at(1, 0), e(a)), mix(at(0, 1), at(1, 1), e(a)), e(b))
}
/// Along one axis
fn along(x: f64) -> f64 { let (_, g, t) = table(); let i = x.floor(); let f = x - i; let i = i as i64; let of = |m: i64| g[t[((i + m) & 255) as usize]]; let (a, b) = (of(0) * f, of(1) * (f - 1.)); a + (b - a) * f * f * (3. - 2. * f) }

/// How a blow moves a camera (+0x4F0 and +0x514 behind the car, 0x5B0A90; +0x480 and +0x4A4 for the driver's head, 0x5B8350; the push itself: function 12, 0x5B5C60). In the axes of the car.
/// The push is the change of speed by a blow (`Vehicle::knock`)
#[derive(Clone, Copy, Default, Debug)] pub struct Shock { pub at: V3, vel: V3 }
impl Shock {
    fn step(&mut self, push: V3, part: f64, home: f64, most: f64) {
        self.vel = add(self.vel, push, part); self.vel = ease(self.vel, mulk(self.at, -home), 0.2); self.at = add(self.at, self.vel, CAM_STEP); let far = len(self.at); if far > most { self.at = mulk(self.at, most / far); }
    }
}
/// What a car does to a camera on it, from step to step
#[derive(Clone, Copy, Default, Debug)] pub struct Ride { /* the bonnet: the speed twice, eased quickly and slowly, and in the same way how fast the car tips to its side */ quick: V3, slow: V3, bend: [f64; 2], /* the driver's head: the shock, and how far it leans with the car */ head: Shock, lean: f64 }

/// What the ram does in this step: it charges (0-1), was thrown (0-1, how far the throw is), or nothing. `Ram::shown` in boost.rs
#[derive(Clone, Copy, PartialEq, Default, Debug)] pub enum Push { #[default] No, Charge(f64), Throw(f64) }

/// What boost and ram do to the camera: in the game effects 3 (0x5D0970, numbers 0x5D0520) and 2 (0x5D0FA0, numbers 0x5D0DD0) of its list at +0x208.
/// Read in Driver.exe and measured in the running game on 2026-12-28 (WORLD.md, "Boost", "Ram"): both only move the eye along the car, the camera keeps its direction. Steps of 1/120 s. The game has no flames for the boost: its files hold only a name for them.
#[derive(Clone, Default)]
pub struct Kick { /* the ram: which part of the way, steps in it, from where */ part: Part, t: f64, from: f64, most: f64, back: f64, /* how the charge shakes a camera on the car: to the side, up; -1 to 1 times the charge */ rattle: [f64; 2], /* the boost */ away: f64, open: f64, trembling: f64, seed: u32 }
#[derive(Clone, Copy, PartialEq, Default)] enum Part { #[default] Idle, Charge, Throw, Settle, End }
/// Metres closer at full charge; further back when thrown (cameraMaxZoomOutDistance); where it settles before it comes home
const CLOSER: f64 = -4.; const OUT: f64 = 2.; const REST: f64 = -0.1;
/// Seconds of the three ways back
const THROWN: f64 = 0.2; const SETTLES: f64 = 0.5; const HOME: f64 = 0.05;
/// The boost: metres back while it holds and at its peak, degrees wider, how it trembles (0.35 * cameraShakeScale)
const SUSTAIN: f64 = 2.; const PEAK: f64 = 3.; const WIDER: f64 = 20.; const TREMBLE: f64 = 0.35 * 0.05;

impl Kick {
    fn random(&mut self) -> f64 { self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223); (self.seed >> 8) as f64 / (1u32 << 23) as f64 - 1. }
    /// Metres to the side, up and back
    fn step(&mut self, c: &Vehicle, push: Push) -> V3 {
        let mut shake = [0.; 2]; let part = match (push, self.part) { (Push::Charge(_), _) => Part::Charge, (Push::Throw(_), Part::Charge) => Part::Throw, (Push::No, Part::Charge) => Part::Settle, (_, p) => p };
        if part != self.part { (self.part, self.t, self.from) = (part, 0., self.back); }
        self.rattle = [0.; 2];
        if let Push::Throw(m) = push { self.most = m; }
        let soft = |x: f64| { let x = clamp(x, 0., 1.); x * x * (3. - 2. * x) }; let gone = |s: f64| self.t / (s * 120.); let mut over = false;
        match self.part {
            Part::Idle => self.back = 0.,
            Part::Charge => if let Push::Charge(m) = push { let to = CLOSER * m; self.back += (to - self.back) * if to > self.back { 0.05 } else { 1. }; let a = 0.02 * m; let r = [self.random(), self.random()]; shake = r.map(|r| r * a - a / 2.); self.rattle = r.map(|r| r * m); },
            Part::Throw => { let k = 1. - (1. - gone(THROWN).min(1.)).powi(3); self.back = mix(self.from, OUT * self.most, k); over = k >= 1. - 1e-5; }
            Part::Settle => { let k = soft(gone(SETTLES)); self.back = mix(self.from, REST, k); over = k >= 1. - 1e-5; }
            Part::End => { let k = soft(gone(HOME)); self.back = mix(self.from, 0., k); over = k >= 1. - 1e-5; }
        }
        self.t += 1.; if over { (self.part, self.t, self.from) = (match self.part { Part::Throw => Part::Settle, Part::Settle => Part::End, _ => Part::Idle }, 0., self.back); }
        // the boost: the pressure times how fast the car is of what it can do
        let p = c.boost; let fast = c.speed().abs() / (c.p(160) * 0.44701925); let far = if p <= 1. { SUSTAIN * p } else { mix(SUSTAIN, PEAK, (p - 1.) / 0.5) };
        self.away += (far * fast - self.away) * 0.01; self.open += ((WIDER * p * fast).min(WIDER * 1.5) - self.open) * 0.01; self.trembling = if p > 0. { TREMBLE } else { self.trembling * 0.9 };
        let a = self.away * self.trembling * fast; [shake[0] + self.random() * a, shake[1] + self.random() * a, self.back + self.away]
    }
}

#[derive(Clone, Copy, Default, Debug)]
/// open: degrees that the boost adds; kick: how far boost and ram move the eye; hood: how much of its way the angle of the bonnet camera has opened; rattle: `Kick::rattle`
pub struct Shot { pub base: V3, pub dir: V3, pub up: V3, pub yaw: f64, pub rate: f64, pub from: V3, pub to: V3, pub open: f64, pub kick: V3, pub hood: f64, /* the same of the driver's eyes */ pub seat: f64, pub rattle: [f64; 2], /* how far the point runs ahead of the car; the shock, in the world */ pub run: f64, pub shock: V3, pub ride: Ride }
pub struct Seen { pub eye: V3, pub at: V3, pub base: V3, pub fov: f64 }

#[derive(Clone, Default)]
pub struct Chase {
    pub shift: f64, pub trail: [V3; 5], pub up: V3, pub head: V3, pub pull: V3, pub fast: f64, pub sure: f64, pub turn: f64, pub rate: f64, pub vel: V3, pub jolt: f64, pub back: V3, pub shock: Shock, pub ride: Ride, pub sway: f64, pub ticks: u32, pub kick: Kick, pub hood: f64, pub seat: f64,
    pub last: Shot, pub shot: Shot,
}

impl Chase {
    pub fn new(c: &Vehicle) -> Chase {
        let at = anchor(c, 0.);
        let mut s = Chase { trail: [-5., -4., -3., -2., -1.].map(|k| add(at, c.z, k)), up: c.y, head: c.z, pull: c.z, fast: 1., sure: 1., vel: c.vel, back: add(at, c.z, -c.p(302)), rate: len(c.vel) / c.p(311), ride: Ride { quick: c.vel, slow: c.vel, bend: [dot(c.ang, c.z) * 0.05; 2], head: Default::default(), lean: lean(c) }, ..Default::default() };
        s.step(c, Push::No); s.last = s.shot;
        s
    }

    pub fn step(&mut self, c: &Vehicle, push: Push) {
        let p = |i| c.p(i); let v = c.vel; let speed = len(v); let (x, z) = (c.x, c.z); let hit = [dot(c.knock, x), dot(c.knock, c.y), dot(c.knock, z)]; self.ticks = self.ticks.wrapping_add(1);
        // when pulling away the point runs ahead of the car by up to p601 metres, at speed it comes back
        self.shift += ((1. - self.fast) * p(601) * (dot(v, z) / 20.).min(1.) - self.shift) * 0.05;
        let at = anchor(c, self.shift);

        // pitch comes from the path over the last 5 points, one per metre, not from the body: nose dive does not rock the camera
        let h = &mut self.trail; let step = add(at, h[4], -1.); let far = len(step);
        if far > 30. { let kick = self.kick.clone(); *self = Chase::new(c); self.kick = kick; return; } // the car was moved
        let mut way = if far > 1. { h.rotate_left(1); h[4] = at; add(h[4], h[0], -1.) } else { add(add(add(h[4], h[0], -1.), add(h[1], h[0], -1.), -far), step, 1.) }.map(|x| x / 4.);
        if way[0] * way[0] + way[2] * way[2] < 0.1 { way = add(way, z, 0.25); }
        let side = cross([0., 1., 0.], way);
        if way[1] > 0. { way[1] *= 0.75; }
        let mut up = ease(cross(way, side), self.up, 0.75);
        if speed < 3. && c.down > 2 { // almost standing: settle to the slope of the road
            let n = norm(c.wheels.iter().filter(|w| w.load != 0.).filter_map(|w| w.ground).fold([0.; 3], |s, g| add(s, g.n, 1.)));
            if n[1] > 0.7 { up = ease(up, n, 0.1 * (1. - speed / 3.)); }
        }
        up = norm(up);
        let mut left = cross(up, z); left[1] = 0.; left = norm(left);
        let front = norm(cross(left, up)); up = cross(front, left); self.up = up;

        // heading: the smoothed front of the car; in the air and in a spin it trails behind as if on a string
        let ahead = clamp((dot(front, v) / speed.max(1.) + 0.3) / 0.2, 0., 1.) * clamp((speed - 10.) / 10., 0., 1.);
        self.head = norm(ease(self.head, front, 0.0328));
        self.fast += (ahead - self.fast) * if ahead > self.fast { 0.01 } else { 0.25 };
        let calm = if c.y[1] > 0.2 { 1. } else { 0. } * clamp(1. - (c.ang[1].abs() - 1.5) * 0.5, 0., 1.) * c.down.min(1) as f64;
        self.sure += (calm - self.sure) * if calm > self.sure { 0.01 } else { 0.25 };
        let sure = if self.sure < 0.05 { 0. } else { self.sure }; let rope = add(at, self.back, -1.);
        self.pull = norm(ease(self.pull, norm(add(rope, up, -dot(rope, up))), 0.0328));
        let dir = if sure >= 0.99 { self.head } else if sure <= 0.01 { self.pull } else { norm(ease(self.pull, self.head, sure)) };
        self.back = add(at, dir, -p(302));

        // in a slide it looks 0.3 of the angle towards the direction of travel
        let mut want = 0.;
        if speed >= 10. {
            let on = dot(v, z) / speed; let mut a = clamp(dot(v, x) / speed, -1., 1.).asin(); let mut f = speed;
            if on < 0. { a = if a < 0. { -PI } else { PI } - a; f *= clamp(on + 1., 0., 1.); }
            want = clamp((f - 10.) * 0.05, 0., 1.) * a * 0.3;
        }
        self.turn = wrap(self.turn + wrap(want - self.turn) * 0.25);
        let yaw = self.turn * sure;

        // speed: the field of view grows and the camera moves closer by p600
        self.rate += (if speed < 1. { 0. } else { speed / p(311) } - self.rate) * 0.1;
        // shake: vertical acceleration of the car and roughness of the road
        let mut lift = (v[1] - self.vel[1]) / CAM_STEP; self.vel = v;
        if sure >= 0.75 { lift += (noise(at[0] * 0.2, at[2] * 0.2) * 1.5).max(0.) * speed; }
        self.jolt += (lift - self.jolt) * 0.015;
        let bob = -0.01 * self.jolt; let kick = self.kick.step(c, push); let kick = add(add(mulk(left, kick[0]), up, kick[1]), front, -kick[2]);
        self.hood += (opened(c, 564, 562) - self.hood) * 0.1; self.seat += (opened(c, 541, 561) - self.seat) * 0.1;

        // a blow: the eye goes with it and comes back, and it trembles. The game takes the axes of the camera for those of the world here, so does this
        self.shock.step(hit, 1., 2., 0.5); let mut shock = [0.; 3];
        if dot(self.shock.at, self.shock.at) >= 1e-4 {
            let w = add(add(mulk(x, self.shock.at[0]), c.y, self.shock.at[1]), z, self.shock.at[2]); let l = add(mulk(dir, yaw.cos()), cross(up, dir), yaw.sin()); let line = norm(add(l, up, (p(304) - p(301)) / (p(305) - p(302)).abs().max(1.))); let a = norm(cross([0., 1., 0.], mulk(line, -1.))); let b = cross(mulk(line, -1.), a); let v = [dot(w, a), dot(w, b), -dot(w, line)];
            let t = self.ticks as f64 / 60.; let r = [11., 12., 13.].map(|k| (along(t * k) - 0.5) * 0.25); shock = [v[0] * (1. + r[0]), v[1] * (r[1] - 1.), v[2] * (1. + r[2])].map(|q| q * sure);
        }
        // in a bend it slides a little aside (0x5AF440)
        let aside = dot(cross(up, dir), z); self.sway += (aside * aside.abs() * c.y[1].max(0.) * sure - self.sway) * 0.01; shock = add(shock, cross(up, dir), self.sway * p(314));
        // the cameras on the car: 0x5CD7F0, 0x5B8350
        let q = &mut self.ride; q.quick = ease(q.quick, v, 0.25); q.slow = ease(q.slow, v, 0.05); let bend = dot(c.ang, c.z) * 0.05; q.bend = [q.bend[0] + (bend - q.bend[0]) * 0.25, q.bend[1] + (bend - q.bend[1]) * 0.05];
        q.head.step(hit, 0.5, 3., 0.1); q.lean += (lean(c) - q.lean) * p(438);

        self.last = self.shot;
        self.shot = Shot {
            base: add(at, c.pos, -1.), dir, up, yaw, rate: self.rate, to: [0., p(304), p(305)],
            from: [0., p(301) + bob * if bob < 0. { 1. } else { 3. }, p(302) - clamp(self.rate, 0., 1.) * p(600)], run: self.shift, shock, ride: self.ride, open: self.kick.open, kick, hood: self.hood, seat: self.seat, rattle: self.kick.rattle,
        };
    }

    /// Position of the camera and of the point it looks at, relative to the centre of mass. yaw, pitch: looking around with the mouse.
    /// part (0-1): the moment between the last two steps. Without it the picture jumps at 144 Hz.
    pub fn view(&self, c: &Vehicle, part: f64, yaw: f64, pitch: f64) -> Seen {
        let (s, e) = (&self.last, &self.shot); let base = ease(s.base, e.base, part); let from = ease(s.from, e.from, part); let n = norm(ease(s.up, e.up, part));
        let back = mulk(norm(ease(s.dir, e.dir, part)), -1.); let x = norm(cross([0., 1., 0.], back)); let y = cross(back, x);
        let a = s.yaw + wrap(e.yaw - s.yaw) * part + yaw; let seen = add(mulk(back, -a.cos()), cross(n, back), -a.sin()); let from = add(from, [0., 0., mix(s.run, e.run, part)], dot(seen, c.z));
        let place = |l: V3| {
            let (up, z) = (l[1] * pitch.cos() + l[2] * pitch.sin(), l[2] * pitch.cos() - l[1] * pitch.sin());
            let q = add(add(add([0.; 3], x, l[0]), y, up), back, z); // from here on: rotation around the camera's own "up" axis
            add(base, add(add(mulk(q, a.cos()), cross(n, q), a.sin()), n, dot(n, q) * (1. - a.cos())), 1.)
        };
        let kick = add(ease(s.kick, e.kick, part), ease(s.shock, e.shock, part), 1.); Seen { eye: add(place(from), kick, 1.), at: add(place(e.to), kick, 1.), base, fov: (fov(c, mix(s.rate, e.rate, part)) + mix(s.open, e.open, part)).min(150.) }
    }
}

/// Looking around, as the game does it (0x5B01E0 and 0x5B0A90 behind the car, 0x5CD7F0 and 0x5B4AF0 on it, 0x5B5D60 and 0x5B7D00 for the driver's eyes).
/// The stick points where to look: up ahead, to the side aside, down back. It never looks up or down. The mouse turns only the camera behind the car, and only around it; `free` is not the game's (`beyond.rs`).
#[derive(Clone, Default)]
pub struct Look { /* radians, left above 0, now and one step ago; how far the stick is up, which narrows the angle */ yaw: [f64; 2], near: [f64; 2], pub back: bool, /* down above 0; only for pictures from the command line, the game has none */ pub tilt: f64, mouse: f64, /* beyond the original: the camera follows the hand at once, also up and down. Round the car (left above 0) and over it: where the hand is, where the camera is, how long the hand rests */ pub free: bool, hand: [f64; 2], hover: [f64; 2], rest: f64, idle: f64, slack: f64, owed: f64, kind: Option<Way>, /* how far the stick was out; what the camera behind the car has to do when it is let go: `Chase::let_go` */ much: f64, pub loose: Option<Loose>, /* on the car the stick is read in every 7th step */ pub beat: u8, read: ([f64; 2], bool) }
/// How far the free mouse takes the camera down and up, in radians
const LOWEST: f64 = -0.2; const HIGHEST: f64 = 0.8;
fn smooth(k: f64) -> f64 { k * k * (3. - 2. * k) }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Loose { /* its rope hangs straight behind the car again */ Straight, /* turned by so much */ By(f64) }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Way { Behind, OnCar, Eyes }
impl Look {
    /// The mouse, in counts. One count is sensitivity x 0.0025 in every step; two steps to a picture at 60 a second (inferred). fast: the sensitivity, 0-1 (the game keeps it at +0x4D98 of the profile)
    pub fn moved(&mut self, x: f64, y: f64, fast: f64) {
        if self.free { let count = fast * 0.0025 * 2.; self.hand = [self.hand[0] - x * count, clamp(self.hand[1] + y * count, LOWEST, HIGHEST)]; self.rest = 0.; return; } // y: down above 0; the game does nothing with it
        self.mouse = wrap(self.mouse + x * fast * 0.0025 * 2.); self.idle = 0.;
    }
    pub fn yaw(&self) -> f64 { let k = clamp(self.owed / CAM_STEP, 0., 1.); self.yaw[0] + wrap(self.yaw[1] - self.yaw[0]) * k + self.hover[0] }
    /// How far the camera behind the car stands higher than it does by itself
    pub fn over(&self) -> f64 { self.tilt + self.hover[1] }
    /// The free mouse (naymapl, pull request 7): the camera follows the hand within two pictures, stays for a second after it, as the game's does, and goes home in the next as softly as it started. A stick takes it over
    fn follow(&mut self, stick: bool, dt: f64) {
        let was = self.rest; self.rest += dt; if stick { self.hand = [0.; 2]; } else if self.rest > 1. { let left = |t: f64| 1. - smooth(clamp(t - 1., 0., 1.)); let k = if left(was) > 1e-6 { left(self.rest) / left(was) } else { 0. }; self.hand = if self.rest >= 2. { [0.; 2] } else { [wrap(self.hand[0]) * k, self.hand[1] * k] }; }
        let k = 1. - (-dt / 0.035).exp(); self.hover = [wrap(self.hover[0] + wrap(self.hand[0] - self.hover[0]) * k), self.hover[1] + (self.hand[1] - self.hover[1]) * k];
    }
    /// What the angle of the bonnet, the bumper and the driver is multiplied with: the stick up looks closer
    pub fn narrow(&self) -> f64 { 1. - 0.4 * mix(self.near[0], self.near[1], clamp(self.owed / CAM_STEP, 0., 1.)) }
    /// The end of the last step, not a moment between two of them; for tests
    pub fn arrive(&mut self) { (self.yaw[0], self.near[0]) = (self.yaw[1], self.near[1]); }
    /// Straight ahead again: another place, the menu, Shift. What the player has chosen stays (`free` was lost here in 0.1.6, so the free mouse never worked in the window: the program begins in the menu)
    pub fn reset(&mut self) { *self = Look { free: self.free, ..Default::default() }; }
    pub fn set(&mut self, yaw: f64) { *self = Look { free: self.free, yaw: [yaw; 2], back: yaw.abs() > 3., ..Default::default() }; }
    /// Stick: right and up above 0. aside: how far the camera already looks beside the front of the car. True: the picture jumps
    pub fn step(&mut self, way: Way, stick: [f64; 2], button: bool, aside: f64, c: &Vehicle, dt: f64) -> bool {
        if self.kind != Some(way) { *self = Look { kind: Some(way), idle: 9., beat: self.beat, free: self.free, ..Default::default() }; }
        let mut cut = false; self.owed += dt.min(0.1); if way != Way::Behind { self.mouse = 0.; }
        if self.free && way == Way::Behind { self.mouse = 0.; self.follow(stick != [0.; 2] || button, dt.min(0.1)); } else { (self.hand, self.hover) = ([0.; 2], [0.; 2]); }
        while self.owed >= CAM_STEP { self.owed -= CAM_STEP; self.idle += CAM_STEP; self.yaw[0] = self.yaw[1]; self.near[0] = self.near[1]; let ([mut x, mut y], mut held) = (stick, button);
            if way == Way::OnCar { if self.beat == 0 { self.read = (stick, button); self.beat = 7; } self.beat -= 1; ([x, y], held) = self.read; }
            if way == Way::Behind { // a mouse is a stick at its end, for 2 s: one second it stays, in the next it comes home. A stick that was let go is a mouse that points ahead (0x5B0020)
                if x != 0. || y != 0. { self.mouse = 0.; self.idle = 0.; }
                let k = clamp(self.idle - 1., 0., 1.); let most = (1. - k) * PI * self.mouse.signum(); if most.abs() < self.mouse.abs() { self.mouse += (most - self.mouse) * k; }
                if x != 0. || y != 0. {} else if self.idle < 2. { (x, y) = self.mouse.sin_cos(); } else if self.mouse != 0. { self.mouse = 0.; (x, y) = (0., 0.); }
            }
            let far = x.hypot(y); let to = -x.atan2(y); let now = self.yaw[1]; let was = self.back; let mut near = 0.;
            let jump = match way {
                Way::Behind => {
                    let (much, mut want) = if far <= 0.05 { (0., 0.) } else if y > -0.25 { let k = clamp((far - 0.05) * 1.1, 0., 1.); (k, to * k) } else { (1., to) };
                    if held { want = if much > 0. { want - if want < 0. { -PI } else { PI } } else { PI }; } self.back = held; want = wrap(want - much * aside);
                    let miss = (1. - self.slack) * wrap(now - want).abs();
                    let next = if miss > 0.5 { want } else { let k = if far > 0.05 || held { (1. - self.slack * 0.95) * 0.1 } else { 0.19 }; wrap(now + wrap(want - now) * k) };
                    self.slack = clamp(self.slack - 0.015 + wrap(next - now).abs() * 0.5, 0., 1.); self.yaw[1] = next;
                    if self.much > 0.05 && much < self.much { let by = if much <= 0. { self.loose = Some(Loose::Straight); -aside * 0.25 } else { let by = (much / self.much - 1.) * aside * much * 0.25; self.loose = Some(Loose::By(by)); by }; self.yaw[1] = wrap(next - by); } self.much = much; miss > 0.5
                }
                Way::OnCar => {
                    self.back = held || far > 0.05 && y < -0.2; let want = if far > 0.05 { clamp(to * far, -PI / 2., PI / 2.) } else { 0. }; near = clamp(y, 0., 1.).powi(2);
                    let jump = self.back != was; self.yaw[1] = if self.back { 0. } else if jump { want } else { now + (want - now) * 0.1 }; jump
                }
                Way::Eyes => {
                    let most = c.p(460) * RAD; let want = if held { wrap(-x.atan2(-1.)) } else if far < 0.05 { 0. } else if to.abs() <= most { near = clamp(y, 0., 1.).powi(2); to * far } else { to };
                    let jump = wrap(now - want).abs() > most; self.yaw[1] = if jump { want } else { wrap(now + wrap(want - now) * c.p(439)) }; self.back = self.yaw[1].abs() > most; jump || self.back != was
                }
            };
            self.near[1] += (near - self.near[1]) * 0.1; if jump { self.yaw[0] = self.yaw[1]; cut = true; }
        }
        cut
    }
}
/// How far the camera behind the car looks beside the car's front (left above 0), and what happens to its rope when the stick is let go (0x5B0A90)
impl Chase {
    pub fn aside(&self, c: &Vehicle) -> f64 { let d = self.shot.dir; dot(d, c.x).atan2(dot(d, c.z)) }
    pub fn let_go(&mut self, c: &Vehicle, how: Loose) { let d = self.shot.dir; self.pull = match how { Loose::Straight => c.z, Loose::By(a) => [d[0] * a.cos() + d[2] * a.sin(), d[1], d[2] * a.cos() - d[0] * a.sin()] }; self.back = add(add(c.pos, self.shot.base, 1.), self.pull, -c.p(302)); }
}
/// Which way the head of the driver leans: with the car, but less, and never further than p444 as long as the car itself does not (0x5B67A0)
fn lean(c: &Vehicle) -> f64 { let r = tipped(c); let most = c.p(444) * RAD; let part = r * (c.p(443) + c.p(445) * len(c.vel)); let k = clamp((r.abs() - most) / (PI / 2. - most), 0., 1.); if r.abs() < most { clamp(part, -most, most) } else { mix(part, r, k) } }
/// How far the car is tipped to its side: above 0 when its top points to the left
pub fn tipped(c: &Vehicle) -> f64 { leaning(c.z, c.y) }
/// The same for any picture, from its direction and its top
pub fn leaning(dir: V3, up: V3) -> f64 { let h = cross([0., 1., 0.], dir); if dot(h, h) < 1e-10 { return 0.; } let h = norm(h); dot(up, h).atan2(dot(up, cross(dir, h))) }

/// The cameras on the car, bonnet and bumper: the angle across, how far they look up (degrees), how far the ram shakes them to the side and up (metres).
/// Boost and ram leave their angle alone (measured in the running game). 0x5CD7F0, 0x5CD060, 0x5B4AF0
impl Chase { pub fn on_car(&self, c: &Vehicle, bonnet: bool, back: bool, part: f64) -> (f64, f64, [f64; 2]) {
    let far = if bonnet { 0.005 } else { 0.1 }; let shake = [0, 1].map(|i| mix(self.last.rattle[i], self.shot.rattle[i], part) * far); if bonnet { (mix(c.p(544), if back { c.p(544) } else { c.p(563) }, mix(self.last.hood, self.shot.hood, part)), c.p(567), shake) } else { (c.p(543), c.p(566), shake) }
} }
/// How the bonnet's camera sways when the speed changes, in the axes of the car, and how far it tips more than the car does (0x5CD7F0)
impl Chase { pub fn sways(&self, c: &Vehicle, part: f64) -> (V3, f64) {
    let (s, e) = (&self.last.ride, &self.shot.ride); let d = sub(ease(s.quick, e.quick, part), ease(s.slow, e.slow, part)); ([dot(d, c.x) * 0.015, (dot(d, c.y) * -0.01).max(-0.025), (dot(d, c.z) * -0.01).max(-0.025)], mix(s.bend[0] - s.bend[1], e.bend[0] - e.bend[1], part))
} }
/// The driver's head: how far a blow moves it, in the axes of the car, and the direction and the top of the picture: dir as he sits, turned aside by yaw around his own top, which leans with the car, and by the blow. top: looking back it is the car's. The game takes the axes of the car, written in the world, for those of the picture (0x5B8350): so does this
impl Chase { pub fn head(&self, c: &Vehicle, part: f64, dir: V3, yaw: f64, top: Option<V3>) -> (V3, V3, V3) {
    let (s, e) = (&self.last.ride, &self.shot.ride); let x = ease(s.head.at, e.head.at, part); let tip = mix(s.lean, e.lean, part); let h = norm(cross([0., 1., 0.], dir)); let u = cross(dir, h); let up = top.map_or_else(|| add(mulk(u, tip.cos()), h, tip.sin()), |t| norm(add(t, dir, -dot(t, dir)))); let dir = add(mulk(dir, yaw.cos()), cross(up, dir), yaw.sin()); let m = [mulk(cross(up, dir), -1.), up, mulk(dir, -1.)];
    let turned = |v: V3, a: V3, t: f64| { let (s, k) = t.sin_cos(); add(add(mulk(v, k), cross(a, v), s), a, dot(a, v) * (1. - k)) }; let row = |i: usize| { let mut v = [0.; 3]; v[i] = 1.; let v = turned(turned(v, c.z, -x[0]), c.x, -1.5 * x[2]); add(add(mulk(m[0], v[0]), m[1], v[1]), m[2], v[2]) };
    ([-x[0], -0.7 * x[1], -x[2]], mulk(row(2), -1.), row(1))
} }
/// The driver's eyes: the angle across and how far they come forward, both with the speed and less the further they look aside; to the right they come forward by p583. 0x5B8350, 0x5B7EE0
impl Chase { pub fn eyes(&self, c: &Vehicle, part: f64, yaw: f64, narrow: f64) -> (f64, f64) {
    let v = mix(self.last.seat, self.shot.seat, part); let aside = clamp(yaw.to_degrees() / c.p(459).max(1.), -1., 1.); let open = (c.p(436) + (c.p(540) - c.p(436)) * v) * narrow; (mix(open, c.p(436), aside.abs()), c.p(542) * v * (1. - aside.abs()) + c.p(583) * (-aside).max(0.))
} }
/// How far the angle of a camera on the car is open at this speed: the number of the speed (mph) of the whole way, that of the bend of the curve
fn opened(c: &Vehicle, all: usize, bend: usize) -> f64 {
    let v = c.speed(); if v < 1. { return 0.; } let x = clamp(v / (c.p(all) * 0.44701925), 0., 1.); let k = c.p(bend); x + (x * x - x) * clamp(k, 0., 1.) + (1. - (1. - x).powi(2) - x) * clamp(-k, 0., 1.)
}

/// The point the camera follows: middle of the model moved by p598, p599
fn anchor(c: &Vehicle, shift: f64) -> V3 { c.world([-c.com[0], c.p(599) - c.com[1], c.p(598) + shift - c.com[2]]) }

/// Horizontal field of view for a 16:9 picture, in degrees
fn fov(c: &Vehicle, x: f64) -> f64 {
    let p = |i| c.p(i); let k = p(602); let (a, b) = (clamp(x / k, 0., 1.), clamp((x - k) / (1. - k), 0., 1.));
    (p(308) + (b * b * (1. - p(603)) + (1. - (1. - a).powi(2)) * p(603)) * (p(309) - p(308))).min(130.)
}

#[cfg(test)] mod tests { use super::*;
    /// The ram pulls the camera 4 m closer, the throw sends it 2 m back, then it comes home; the boost only moves it back. Needs the game
    #[test] fn ram_and_boost() {
        let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap(); let mut v = Vehicle::new(&c.drive, &NoLand); v.rolling(30., 3); v.vel = mulk(v.z, 30.);
        let mut k = Kick::default(); let mut way = vec![]; for i in 0..180 { way.push(k.step(&v, Push::Charge((i + 1) as f64 / 180.))[2]); } assert!((way[89] + 2.).abs() < 0.03 && (way[179] + 4.).abs() < 0.03, "{} {}", way[89], way[179]);
        for i in 0..48 { way.push(k.step(&v, Push::Throw(i as f64 / 48.))[2]); } let most = way.iter().cloned().fold(-9., f64::max); assert!(most > 0.5 && most < 2., "{most}"); for _ in 0..120 { way.push(k.step(&v, Push::Throw(1.))[2]); } assert!(way.last().unwrap().abs() < 1e-3 && k.part == Part::Idle, "{:?}", way.last());
        for _ in 0..60 { k.step(&v, Push::Charge(0.3)); } for _ in 0..80 { k.step(&v, Push::No); } assert!(k.step(&v, Push::No)[2].abs() < 0.11); // broken off
        let mut k = Kick::default(); v.boost = 1.; for _ in 0..198 { k.step(&v, Push::No); } assert!(k.away > 0.5 && k.open > 5. && k.open < WIDER, "{} {}", k.away, k.open); v.boost = 0.; for _ in 0..1200 { k.step(&v, Push::No); } assert!(k.away < 1e-3 && k.open < 1e-2);
        // the whole camera: at full charge the eye is 4 m nearer and looks the same way; the angles on the bonnet as measured (87.1 at 11 m/s, 91.1 at 41 m/s)
        let mut c = Chase::new(&v); let wait = |c: &mut Chase, p: Push| { for _ in 0..240 { c.step(&v, p); } let s = c.view(&v, 1., 0., 0.); (s.eye, norm(sub(s.at, s.eye))) }; let (a, b) = (wait(&mut c, Push::No), wait(&mut c, Push::Charge(1.)));
        let d = sub(b.0, a.0); assert!((dot(d, v.z) - 4.).abs() < 0.05 && d[1].abs() < 0.05 && dot(a.1, b.1) > 0.99999, "{d:?} {:?} {:?}", a.1, b.1);
        for (fast, angle) in [(11., 87.1), (41., 91.1)] { v.vel = mulk(v.z, fast); let mut c = Chase::new(&v); for _ in 0..240 { c.step(&v, Push::No); } let got = c.on_car(&v, true, false, 1.); assert!((got.0 - angle).abs() < 0.2 && got.1 == 2., "{got:?}"); }
    }
    /// The stick shows the way: down is back, at once; the mouse stays a second and comes home in the next. Needs the game
    #[test] fn around() {
        let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap(); let v = Vehicle::new(&c.drive, &NoLand);
        let deg = |l: &Look| l.yaw[1] / RAD; let go = |l: &mut Look, w, s, held, n| { let mut cuts = 0; for _ in 0..n { cuts += l.step(w, s, held, 0., &v, CAM_STEP * 1.0001) as i32; } cuts };
        for way in [Way::Behind, Way::Eyes, Way::OnCar] {
            let mut l = Look::default(); assert_eq!(go(&mut l, way, [0., -1.], false, 60), 1, "{way:?}"); assert!(l.back || way == Way::Behind); if way != Way::OnCar { assert!((deg(&l).abs() - 180.).abs() < 0.1, "{way:?} {}", deg(&l)); }
            go(&mut l, way, [0.; 2], false, 400); assert!(deg(&l).abs() < 0.1 && !l.back); go(&mut l, way, [0.; 2], true, 60); assert!(l.back); go(&mut l, way, [0.; 2], false, 400);
            go(&mut l, way, [1., 0.], false, 400); assert!((deg(&l) + 90.).abs() < 0.5, "{way:?} right {}", deg(&l)); go(&mut l, way, [0., 1.], false, 400); assert!(deg(&l).abs() < 0.5 && (l.narrow() < 0.61) == (way != Way::Behind), "{way:?} up");
        }
        let mut l = Look::default(); go(&mut l, Way::Behind, [0.; 2], false, 1); for _ in 0..40 { l.moved(4., 0., 0.5); go(&mut l, Way::Behind, [0.; 2], false, 1); } let want = -40. * 4. * 0.0025 / RAD;
        go(&mut l, Way::Behind, [0.; 2], false, 100); assert!((deg(&l) - want).abs() < 0.5, "{} {want}", deg(&l)); go(&mut l, Way::Behind, [0.; 2], false, 160); assert!(deg(&l).abs() < 0.5, "{}", deg(&l));
        println!("eyes: p439 {} p460 {}", v.p(439), v.p(460));
    }
    /// The mouse against the running original (compare/mouse.py, 2026-12-30): the same counts in every step of the camera, then the hand rests. The game turned by so many radians after so many steps. Up and down did nothing there. 0.04 rad: a step and a half on the way home. Needs the game
    #[test] fn mouse() {
        let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap(); let v = Vehicle::new(&c.drive, &NoLand);
        for (counts, steps, seen) in [(5., 96, &[(12, -0.035), (48, -0.245), (96, -0.548), (300, -0.605), (324, -0.482)][..]), (40., 36, &[(12, -0.279), (24, -0.772), (36, -1.313), (60, -1.747), (204, -1.801), (240, -1.183), (276, -0.215), (324, 0.)]), (150., 36, &[(12, -1.44), (24, -2.735), (36, -2.874), (96, -1.346), (156, -0.531), (252, -0.471), (276, -0.182)])] {
            let mut l = Look::default(); for _ in 0..400 { l.step(Way::Behind, [0.; 2], false, 0., &v, CAM_STEP * 1.0001); } let mut far = 0f64;
            for i in 1..=324 { if i <= steps { l.moved(counts / 2., 40., 0.5); } l.step(Way::Behind, [0.; 2], false, 0., &v, CAM_STEP * 1.0001); if let Some((_, want)) = seen.iter().find(|s| s.0 == i) { let d = wrap(l.yaw[1] - want).abs(); println!("{counts} step {i}: game {want}, ours {:.3}", l.yaw[1]); far = far.max(d); } }
            println!("{counts}: at most {far:.3} rad apart"); assert!(far < 0.04, "{counts} counts a step: {far} rad from the game");
        }
    }
    /// The free mouse: a quick move neither jumps nor stands still, up and down work, a second of rest and then home; switched off, nothing of it is left. Needs the game
    #[test] fn free_mouse() {
        let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap(); let v = Vehicle::new(&c.drive, &NoLand); const DT: f64 = 1. / 30.;
        for (much, aside) in [(40., 0.), (100., 0.15), (250., 0.15)] {
            let mut l = Look { free: true, ..Default::default() }; let mut was = [0.; 2]; let mut next = |l: &mut Look| { assert!(!l.step(Way::Behind, [0.; 2], false, aside, &v, DT), "the picture jumps"); let now = [l.yaw(), l.over()]; let d = wrap(now[0] - was[0]).abs(); was = now; d };
            for _ in 0..100 { next(&mut l); } let start = l.yaw(); for i in 0..8 { l.moved(much, 20., 0.5); let d = next(&mut l); assert!(d < much * 0.0025 * 1.001 && d > much * 0.0025 * if i == 0 { 0.5 } else { 0.8 }, "{much}: picture {i} turns by {d}"); }
            for _ in 0..15 { next(&mut l); } let want = start - 8. * much * 0.0025; assert!(wrap(l.yaw() - want).abs() < 1e-3 && (l.over() - 0.4).abs() < 1e-3, "{much}: {} {want}, {}", l.yaw(), l.over());
            let mut far = 0f64; for _ in 0..50 { far = far.max(next(&mut l)); } assert!((l.yaw() - start).abs() < 1e-3 && l.over().abs() < 1e-3 && far < PI * 1.6 * DT, "{much}: home {} {far}", l.yaw());
        }
        let mut l = Look { free: true, ..Default::default() }; let go = |l: &mut Look, stick, n| for _ in 0..n { l.step(Way::Behind, stick, false, 0., &v, DT); }; go(&mut l, [0.; 2], 1); assert!(l.free); l.moved(0., 9e3, 0.5); assert_eq!(l.hand[1], HIGHEST); l.moved(0., -9e3, 0.5); assert_eq!(l.hand[1], LOWEST);
        l.moved(300., 0., 0.5); go(&mut l, [0.; 2], 9); assert!(l.over() < -0.19); go(&mut l, [1., 0.], 90); assert!((l.yaw() + PI / 2.).abs() < 0.01 && l.over().abs() < 1e-3, "a stick takes the camera from the mouse: {} {}", l.yaw(), l.over());
        l.moved(0., 99., 0.5); go(&mut l, [0.; 2], 3); assert!(l.over() > 0.1); l.reset(); assert!(l.free && l.over() == 0., "the menu switches the free mouse off"); go(&mut l, [0.; 2], 1); l.moved(0., 99., 0.5); go(&mut l, [0.; 2], 3); assert!(l.over() > 0.1); l.free = false; go(&mut l, [0.; 2], 1); assert_eq!(l.over(), 0.); l.moved(0., 99., 0.5); go(&mut l, [0.; 2], 3); assert_eq!(l.over(), 0.);
    }
    struct NoLand; use crate::collision::*; impl Land for NoLand { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
}
