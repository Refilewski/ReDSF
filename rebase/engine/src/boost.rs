//! The boost and its bar. The numbers are the game's own, from its scripts: nitroAbility, abilityConstants ("single"), scoreSystemAbility and zapSettings.
//! The game sells two upgrades of the bar with three levels each, for its size and for how fast it fills. The player buys them (`Progress::buy_upgrade`); `Boost::of` gives one level to both, for scripts and pictures.
//! What the pressure does to the car is in vehicle.rs (0x8BBE30).
use crate::{math::*, online::skills::bar, vehicle::Vehicle};
/// By level: points in a full bar, points used up in a second, how many times faster it fills
const SIZE: [f64; 4] = [100., 120., 140., 160.]; const USE: [f64; 4] = [60., 38., 32., 28.]; const FILLS: [f64; 4] = [1., 1.2, 1.4, 1.6];
/// Points needed to start
const START: f64 = 10.;
/// A released boost remains active for 0.1 s in the recorded game.
const RELEASE: f64 = 0.1;
/// Points that come back in a second, by how many there are
fn back(points: f64) -> f64 { if points >= 100. { 11. } else if points >= 15. { 9. } else { 7. } }

/// Over the network the bar has other rules (online/skills.rs); up: seconds in Shift, which takes from the same bar
#[derive(Clone, Copy, PartialEq, Default, Debug)] pub enum Online { #[default] No, Drives, Up(f64) }

pub struct Boost { pub online: Online, /* seconds since the start, for the rules online */ time: f64, /* the upgrade of the size */ pub level: usize, /* of the filling */ pub fill: usize, pub points: f64, pub on: bool, held: bool, /* seconds until a requested stop */ release: Option<f64>, /* metres in the air */ hop: f64 }
impl Default for Boost { fn default() -> Boost { Boost::of(0) } }
impl Boost {
    pub fn of(level: usize) -> Boost { let level = level.min(3); Boost { online: Online::No, time: 0., level, fill: level, points: SIZE[level], on: false, held: false, release: None, hop: 0. } }
    pub fn full(&self) -> f64 { SIZE[self.level] }
    /// How long a full bar lasts, in seconds
    pub fn lasts(&self) -> f64 { SIZE[self.level] / USE[self.level] }
    /// held: the key; can: nothing is in the way (a wreck, the sea); air: metres covered in this step without touching the road. Every start needs a new press
    pub fn step(&mut self, held: bool, can: bool, ahead: bool, air: Option<f64>, dt: f64) -> bool {
        if self.online != Online::No { return self.step_online(held, can, ahead, air, dt); }
        self.hop = air.map_or(0., |d| self.hop + d); let new = held && !self.held; self.held = held;
        if self.on && (!can || self.points < 1. || self.hop > 5.) { self.on = false; self.release = None; }
        else if self.on {
            if !held && self.release.is_none() { self.release = Some(RELEASE); }
            if let Some(left) = self.release {
                if left <= dt + 1e-9 { self.on = false; self.release = None; } else { self.release = Some(left - dt); }
            }
        } else if new && can && ahead && self.points >= START { self.on = true; }
        self.points = if self.on { (self.points - USE[self.level] * dt).max(0.) } else { (self.points + back(self.points) * FILLS[self.fill] * dt).min(self.full()) }; self.on
    }
    /// A start takes its points at once, then it lasts up to five seconds; nothing comes back meanwhile, nor in Shift
    fn step_online(&mut self, held: bool, can: bool, ahead: bool, air: Option<f64>, dt: f64) -> bool {
        self.hop = air.map_or(0., |d| self.hop + d); let new = held && !self.held; self.held = held; self.release = None;
        if let Online::Up(t) = &mut self.online { *t += dt; if *t > bar::FREE { self.points = (self.points - bar::drain(self.points) * dt).max(0.); } self.on = false; return false; }
        if self.on { self.time += dt; if !held || !can || self.points.floor() <= bar::LOW || self.time > bar::LONG || self.hop > 5. { self.on = false; } }
        else if new && can && ahead && self.points >= bar::START { self.points -= bar::COST; self.time = 0.; self.on = true; }
        if !self.on { self.points = (self.points + bar::back(self.points) * FILLS[self.fill] * dt).min(self.full()); } self.on
    }
    /// What the ram needs, takes at its start, and takes in a second
    fn ram(&self) -> [f64; 3] { if self.online == Online::No { [PRICE, PRICE, HOLD] } else { [bar::START, bar::COST, 0.] } }
}

/// The ram: held it charges, let go it throws the car ahead, then the car is braked back to about the way it would have made anyway.
/// Numbers: `ramAbility` in the game's scripts; what is done with them: 0x7AB5B0 and 0x7AAE50 in Driver.exe, read; the speeds measured in the running game on 2026-12-28.
/// From the code: extraSpeed is in m/s, but the car gets only REAL of it (17.3 m/s at full charge, with two cars, and the same part at a charge of 0.55; why was not found); the throw comes at once; damageScale is missing in the scripts, so it stays 0: the ramming car itself is not damaged (a guess from the name)
const CHARGE: f64 = 1.5; const EXTRA: f64 = 30. * REAL; const REAL: f64 = 0.577; const THROW: f64 = 0.4; const PULL: f64 = 0.25; const SLOWEST: f64 = 5.; const DAMP: f64 = 0.1; const PARACHUTE: f64 = 2.5; const HOP: f64 = 5.;
/// The recorded game starts the braking impulse one 0.04 s update after the throw ends.
const BRAKE_DELAY: f64 = 0.04;
/// The initial ramp spans about 1/6 s in the saved full-charge drive.
fn brake_ramp(time: f64) -> f64 { (time / 4.).min(10. / 60.) }
/// Points to start, and for each second of holding
const PRICE: f64 = 20.; const HOLD: f64 = 8.;
/// How much harder the hit car is damaged
pub const HARDER: f64 = 1.2;

#[derive(Clone, Copy, PartialEq, Default, Debug)] pub enum Now { #[default] Idle, Charge, Throw, Brake }
/// t: seconds in this part; charge: 0 to 1; from: the speed when the charge began, or before the throw if that was lower: it comes back to it (0x7AAE50); at: where it began; aim: the speed that the brake goes down to; much: what it takes off
#[derive(Default)] pub struct Ram { pub now: Now, pub charge: f64, t: f64, held: bool, from: f64, at: V3, aim: f64, much: f64 }
impl Ram {
    pub fn busy(&self) -> bool { matches!(self.now, Now::Charge | Now::Throw) }
    /// For the camera (0x7A9E30): the charge, then how far the throw is
    pub fn shown(&self) -> crate::camera::Push { use crate::camera::Push; match self.now { Now::Idle => Push::No, Now::Charge => Push::Charge(self.charge), Now::Throw => Push::Throw(((self.t / THROW + 1. - self.charge) * self.charge).min(1.)), Now::Brake => Push::Throw(self.charge) } }
    /// Before each step of the car. can: nothing is in the way, the boost included; hop: metres in the air
    pub fn step(&mut self, held: bool, can: bool, bar: &mut Boost, car: &mut Vehicle, dt: f64) {
        let new = held && !self.held; self.held = held; self.t += dt; let velocity = car.vel; let fast = len(velocity);
        match self.now {
            Now::Idle => if new && can && bar.points >= bar.ram()[0] && car.speed() > SLOWEST { bar.points -= bar.ram()[1]; *self = Ram { now: Now::Charge, held, from: fast.max(10.), ..Ram::default() }; },
            Now::Charge => {
                if !can || bar.hop > 5. { *self = Ram { held, ..Ram::default() }; return; }
                self.charge = (self.t / CHARGE).min(1.); bar.points = (bar.points - bar.ram()[2] * dt).max(0.);
                if self.t <= CHARGE && fast < TOP { car.vel = add(car.vel, car.z, EXTRA * PULL * dt / CHARGE); }
                if !held || bar.points <= 0. { self.from = fast.max(10.).min(self.from); self.at = car.pos; self.now = Now::Throw; self.t = 0.; car.vel = add(car.vel, car.z, EXTRA * self.charge); }
            }
            Now::Throw => {
                // it keeps to its line: turning and sliding sideways die out, a tenth in each 1/120 s
                let k = 1. - (1. - DAMP).powf(dt * 120.); car.ang = add(car.ang, car.y, -dot(car.ang, car.y) * k); car.vel = add(car.vel, car.x, -dot(car.vel, car.x) * k);
                let time = THROW * self.charge; if self.t < time { return; }
                let way = (PARACHUTE + 1.) * time * self.from - len(sub(car.pos, self.at)) + self.charge * HOP;
                self.aim = ((way / time - PARACHUTE / 16. * fast - (24. - PARACHUTE) / 16. * self.from) / PARACHUTE * 2.).max(10.); self.much = (fast - self.aim).max(0.); self.now = Now::Brake; self.t = 0.;
            }
            Now::Brake => {
                let time = THROW * self.charge * PARACHUTE; let short = brake_ramp(time); if self.t >= time + BRAKE_DELAY || !can { self.now = Now::Idle; return; }
                let elapsed = (self.t - BRAKE_DELAY).max(0.);
                let off = if elapsed <= 0. { 0. } else if elapsed <= short { if fast > self.aim { self.much * dt / short } else { 0. } } else { let part = (elapsed - short) / (time - short).max(1e-6); fast - (self.aim + (self.from - self.aim) * part) };
                if off > 0. && fast > 0.1 { car.vel = mulk(car.vel, 1. - (off / fast).min(1.)); }
            }
        }
        if self.now == Now::Charge {
            // 0x7ABA83: an impulse opposite the current velocity removes the excess over the lower limit.
            car.vel = add(car.vel, ram_correction(velocity, car.p(160)), 1.);
        }
    }
}
/// The game pulls no car over this while it charges, m/s
const TOP: f64 = 71.5263977;
/// The car's displayed top speed is in mph (0x8CFAD0). The impulse follows the full velocity, including sideways motion.
fn ram_correction(velocity: V3, top_mph: f64) -> V3 {
    let speed = len(velocity); let limit = TOP.min((top_mph * 0.44701925).max(0.));
    if speed > limit && speed > 0. { mulk(velocity, -(speed - limit) / speed) } else { [0.; 3] }
}

#[cfg(test)] mod tests { use super::*; use crate::collision::*;
    #[test] fn boost_release_drains_before_regeneration() {
        let mut b = Boost::of(3); let dt = 1. / 240.;
        for _ in 0..360 { assert!(b.step(true, true, true, None, dt)); }
        let at_release = b.points;
        for _ in 0..23 { assert!(b.step(false, true, true, None, dt)); }
        assert!((at_release - b.points - 28. * 23. * dt).abs() < 1e-8);
        assert!(!b.step(false, true, true, None, dt));
        let stopped = b.points; b.step(false, true, true, None, dt);
        assert!((b.points - stopped - 17.6 * dt).abs() < 1e-8);
        assert!(b.step(true, true, true, None, dt));
        assert!(!b.step(true, false, true, None, dt));
    }
    #[test] fn ram_limit_depends_on_the_car() {
        let v = [30., 0., 60.];
        assert_eq!(ram_correction(v, 200.), [0.; 3]);
        let corrected = add(v, ram_correction(v, 120.), 1.);
        assert!((len(corrected) - 120. * 0.44701925).abs() < 1e-9);
        assert!((corrected[0] / corrected[2] - 0.5).abs() < 1e-9);
        let fast = [0., 0., 90.];
        assert!((len(add(fast, ram_correction(fast, 1000.), 1.)) - TOP).abs() < 1e-9);
        assert_eq!(ram_correction([0.; 3], 0.), [0.; 3]);
    }
    #[test] fn ram_braking_waits_then_reduces_speed_over_the_ramp() {
        use crate::vehicle::*;
        let Ok(dir) = crate::data::need_game() else { return };
        let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap();
        let mut v = Vehicle::new(&c.drive, &Flat); v.vel = mulk(v.z, 50.);
        let mut b = Boost::default();
        let mut r = Ram { now: Now::Brake, charge: 1., from: 20., aim: 10., much: 40., ..Ram::default() };
        for _ in 0..9 { r.step(false, true, &mut b, &mut v, STEP); }
        assert!((len(v.vel) - 50.).abs() < 1e-8);
        for _ in 0..15 { r.step(false, true, &mut b, &mut v, STEP); }
        assert!((len(v.vel) - 35.).abs() < 1e-8, "{}", len(v.vel));
        assert!((brake_ramp(1.) - 1. / 6.).abs() < 1e-8);
        assert!((brake_ramp(0.4) - 0.1).abs() < 1e-8);
    }
    #[test] fn charge_corrects_overspeed_only_while_charging() {
        use crate::vehicle::*;
        let Ok(dir) = crate::data::need_game() else { return };
        let c = crate::data::garage(&dir).unwrap().load(255, 0).unwrap();
        let mut v = Vehicle::new(&c.drive, &Flat);
        let mut b = Boost::of(3); let mut r = Ram { now: Now::Charge, held: true, ..Ram::default() };
        v.vel = [0., 0., 80.]; let limit = TOP.min(v.p(160) * 0.44701925);
        r.step(true, true, &mut b, &mut v, STEP);
        assert!((len(v.vel) - limit).abs() < 1e-8);
        v.vel = [0., 0., 80.]; r = Ram::default();
        r.step(false, true, &mut b, &mut v, STEP);
        assert_eq!(len(v.vel), 80.);
    }
    #[test] fn online_other_numbers_count() {
        let mut b = Boost { online: Online::Drives, ..Boost::of(0) }; let dt = 1. / 120.; let mut t = 0.;
        while b.step(true, true, true, None, dt) { t += dt; } assert!((t - 5.).abs() < 0.03, "{t}"); assert!((b.points - 75.).abs() < 0.05);
        b.step(false, true, true, None, dt); b.points = 50.9; assert!(!b.step(true, true, true, None, dt), "started with too little");
        b.step(false, true, true, None, dt); b.points = 51.; assert!(b.step(true, true, true, None, dt) && b.points < 26.1); assert!(!b.step(false, true, true, None, dt), "let go, it ends");
        b.points = 60.; b.online = Online::Up(0.); for _ in 0..240 { b.step(true, true, true, None, dt); } assert!((b.points - 58.).abs() < 0.05, "{}", b.points);
        b.online = Online::Drives; b.points = 0.; t = 0.; while b.points < 25. { b.step(false, true, true, None, dt); t += dt; } assert!((t - 25. / 3.85).abs() < 0.05);
        assert_eq!((b.ram(), Boost::of(0).ram()), ([51., 25., 0.], [20., 20., 8.]));
    }
    #[test] fn bar() {
        let mut b = Boost::default(); let dt = 1. / 240.; let mut t = 0.; while b.step(true, true, true, None, dt) { t += dt; } assert!((t - 1.65).abs() < 0.03, "{t}");
        for _ in 0..720 { assert!(!b.step(true, true, true, None, dt), "started again without a new press"); } assert!(b.points > 20.);
        b.points = 5.; b.step(false, true, true, None, dt); assert!(!b.step(true, true, true, None, dt), "started with too little");
        b.points = 50.; b.step(false, true, true, None, dt); assert!(b.step(true, true, true, None, dt)); assert!(b.step(true, true, true, Some(4.), dt) && !b.step(true, true, true, Some(4.), dt), "in the air");
        t = 0.; b.points = 0.; while b.points < b.full() { b.step(false, true, true, None, dt); t += dt; } println!("full again in {t:.1} s"); assert!((t - 11.6).abs() < 0.2, "{t}");
        for (level, long) in [(1, 3.13), (2, 4.34), (3, 5.68)] { let mut b = Boost::of(level); t = 0.; while b.step(true, true, true, None, dt) { t += dt; } assert!((t - long).abs() < 0.03, "{level}: {t}"); while b.points < b.full() { b.step(false, true, true, None, dt); } assert_eq!(b.points, 100. + 20. * level as f64); }
    }
    /// A miss: charged for 1.5 s, thrown, braked back. Then a short press, too few points and a tie with the steps of the physics. Needs the game
    #[test] fn thrown() {
        use crate::vehicle::*; let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap();
        for (hold, least) in [(1.5, 17.), (0.75, 8.4)] {
            let mut v = Vehicle::new(&c.drive, &Flat); v.rolling(20., 2); v.vel = mulk(v.z, 20.); let (mut b, mut r) = (Boost::default(), Ram::default()); let (mut most, mut before, mut parts) = (0f64, 0., vec![]);
            for i in 0..1200 { let was = r.now; let held = (i as f64) < hold * 240.; if held { before = v.speed(); } r.step(held, true, &mut b, &mut v, STEP); if r.now != was { parts.push((r.now, (i as f64 * STEP * 100.).round() / 100., (v.speed() * 3.6).round())); } v.step(&Flat, Input { gas: 1., ..Input::default() }); most = most.max(v.speed()); }
            println!("held {hold} s: {:.0} km/h before, {:.0} at most, {parts:?}, points left {:.0}", before * 3.6, most * 3.6, b.points); assert!(most > before + least - 2. && most < before + least + 3. && r.now == Now::Idle && parts.len() == 4, "{parts:?}"); assert!((b.points - (80. - 8. * hold)).abs() < 0.2);
        }
        let mut v = Vehicle::new(&c.drive, &Flat); v.rolling(20., 2); v.vel = mulk(v.z, 20.); let mut b = Boost::default(); b.points = 19.; let mut r = Ram::default(); r.step(true, true, &mut b, &mut v, STEP); assert!(r.now == Now::Idle);
    }
    struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    /// Gears by hand: nothing changes by itself, too low a gear is refused, none lets the car roll, reverse only when it nearly stands. Needs the game
    #[test] fn gears_by_hand() {
        use crate::vehicle::*; let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap(); let gas = Input { gas: 1., ..Input::default() }; let go = |v: &mut Vehicle, i: Input, s: f64| for _ in 0..(s * 240.) as usize { v.step(&Flat, i); };
        let mut v = Vehicle::new(&c.drive, &Flat); v.place(&Flat, [0.; 3], 0.); assert!(!v.next_gear(1)); v.by_hand(true); go(&mut v, gas, 9.); let first = v.speed(); assert!(v.gear == 1 && v.rpm < v.p(42) * 1.12 && first > 8., "{} {} {first}", v.gear, v.rpm);
        assert!(v.next_gear(1)); go(&mut v, gas, 5.); let second = v.speed(); assert!(v.gear == 2 && second > first + 3., "{first} {second}"); assert!(!v.next_gear(-1)); v.set_gear(-1); go(&mut v, gas, 0.5); assert_eq!(v.gear, 2); v.set_gear(1); go(&mut v, Input::default(), 0.2); assert_eq!(v.gear, 2);
        v.set_gear(0); let was = v.speed(); go(&mut v, gas, 1.5); assert!(v.speed() < was && v.rpm > 0.8 * v.p(42), "{was} {} {}", v.speed(), v.rpm); v.set_gear(2); go(&mut v, gas, 1.); assert!(v.gear == 2 && v.clutch > 0.5);
        go(&mut v, Input { brake: 1., ..Input::default() }, 8.); assert!(v.speed().abs() < 0.3 && v.gear == 2, "{} {}", v.speed(), v.gear); v.set_gear(-1); go(&mut v, gas, 3.); assert!(v.gear == -1 && v.speed() < -2., "{}", v.speed()); go(&mut v, Input { brake: 1., ..Input::default() }, 5.); assert!(v.speed().abs() < 0.3 && v.gear == -1);
        v.by_hand(false); go(&mut v, gas, 6.); assert!(v.gear > 1); // the automatic goes on where it was
        let mut slow = Vehicle::new(&c.drive, &Flat); slow.place(&Flat, [0.; 3], 0.); slow.by_hand(true); slow.set_gear(4); go(&mut slow, gas, 3.); let mut quick = Vehicle::new(&c.drive, &Flat); quick.place(&Flat, [0.; 3], 0.); go(&mut quick, gas, 3.); assert!(slow.gear == 4 && slow.speed() < 0.7 * quick.speed(), "{} {}", slow.speed(), quick.speed());
        let mut v = Vehicle::new(&c.drive, &Flat); v.place(&Flat, [0.; 3], 0.); go(&mut v, gas, 4.); for side in [1., -1.] { v.direct = true; go(&mut v, Input { gas: 0.5, steer: 0.3 * side, ..Input::default() }, 1.); let a = v.aligning(); println!("force of the wheel at {:.0} km/h, steering {side}: {a:.2}", v.speed() * 3.6); assert!(a * side < -0.05 && v.stick == 0.3 * side, "{a}"); }
    }
    /// The same car with and without the boost. Needs the game
    #[test] fn faster() {
        use crate::vehicle::*; let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap();
        let run = |boost: bool, worn: f64| { let mut v = Vehicle::new(&c.drive, &Flat); v.rolling(20., 2); v.vel = [0., 0., 20.]; v.worn = worn; for _ in 0..396 { v.step(&Flat, Input { gas: 1., boost, ..Input::default() }); } v.speed() * 3.6 };
        let (a, b, tired, dead) = (run(false, 0.), run(true, 0.), run(false, 0.95), run(false, 1.)); println!("72 km/h, 1.65 s later: {a:.1}, with boost {b:.1}, damaged {tired:.1}, a wreck {dead:.1}"); assert!(b > a + 10. && tired < a - 1. && dead < 72.);
    }
    /// How much of the car's state a head-on crash into a house takes, and a scrape. Needs the game
    #[test] fn crashes() {
        let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap(); let mut was = 0.;
        for kmh in [20., 50., 100., 160.] { let mut d = crate::damage::Damage::new(&[], &c.drive); d.blow([0., 0.3, 2.3], [0., 0., -1.], kmh / 3.6, false, None); println!("into a wall at {kmh} km/h: {:.0} % of the car", d.total * 100.); assert!(d.total > was && d.total < 0.8); was = d.total; }
    }
}
