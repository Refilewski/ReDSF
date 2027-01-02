//! A car that lies on its roof or its side comes back on its wheels by itself, as in the game (0x7F2970; the times: singlePlayer in
//! vehicleselfrightingsupport.lua). For the player behind a black picture, for cars of the missions at once.
use crate::{collision::Land, math::*, vehicle::Vehicle};

/// How long it may slide on its roof, and how long it lies still before it is put back (s)
const SLIDES: f64 = 4.;
const LIES: f64 = 1.;
/// fadeTime: the picture goes black, then comes back
const FADE: f64 = 1.;
/// addTemporaryInvulnerability
pub const SAFE: f64 = 3.;

/// 0x8CE5B0. With half of the wheels on something it may lean a little further
fn over(c: &Vehicle) -> bool { c.y[1] < 0.5 - 0.15 * c.down as f64 / c.wheels.len() as f64 }
/// 0x7F22C0: 2 m/s and a third of a radian per second
fn still(c: &Vehicle) -> bool { dot(c.vel, c.vel) <= 4. && dot(c.ang, c.ang) <= 0.125 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Lies { #[default] No, /* since so many seconds */ Slides(f64), Still(f64) }
#[derive(Clone, Copy, Debug, Default)]
pub struct Righting { lies: Lies, /* of the black picture, 0: none */ fade: f64 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Now { Nothing, /* the picture begins to go black: nothing hurts the car for `SAFE` */ Begins, /* now it has to be put on its wheels */ Turn }
impl Righting {
    /// Is it time to put the car back?
    fn due(&mut self, c: &Vehicle, dt: f64) -> bool {
        self.lies = match self.lies {
            _ if !over(c) => Lies::No,
            Lies::No => Lies::Slides(0.),
            Lies::Slides(t) if still(c) || t + dt >= SLIDES => Lies::Still(0.),
            Lies::Slides(t) => Lies::Slides(t + dt),
            Lies::Still(t) => Lies::Still(t + dt),
        };
        let due = matches!(self.lies, Lies::Still(t) if t >= LIES);
        if due { self.lies = Lies::No; }
        due
    }
    /// The player's car
    pub fn step(&mut self, c: &Vehicle, dt: f64) -> Now {
        if self.fade > 0. {
            let was = self.fade;
            self.fade = if was + dt >= 2. * FADE { 0. } else { was + dt };
            return if was < FADE && was + dt >= FADE { Now::Turn } else { Now::Nothing };
        }
        if !self.due(c, dt) { return Now::Nothing; }
        self.fade = dt;
        Now::Begins
    }
    /// A car without a player
    pub fn alone(&mut self, c: &mut Vehicle, land: &dyn Land, dt: f64) { if self.due(c, dt) { c.flip(land); } }
    /// While the picture is black he cannot leave the car
    pub fn busy(&self) -> bool { self.fade > 0. }
    /// 0 to 1: how black the picture is
    pub fn dark(&self) -> f64 { if self.fade <= 0. { 0. } else { 1. - ((self.fade - FADE) / FADE).abs() } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::Surface;
    struct Flat;
    impl Land for Flat {
        fn ground(&self, _: f64, _: f64, top: f64) -> Option<Surface> { (top >= 0.).then_some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) }
        fn known(&self, _: f64, _: f64) -> bool { true }
        fn wall(&self, _: f64, _: f64, _: f64) -> Option<crate::collision::Wall> { None }
        fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&crate::collision::Solid> { vec![] }
    }
    fn on_its_roof() -> Option<Vehicle> {
        let game = crate::data::need_game().ok()?;
        let garage = crate::data::garage(&game).ok()?;
        let mut c = Vehicle::new(&garage.load(62, 0).ok()?.drive, &Flat);
        c.place(&Flat, [0.; 3], 30.);
        let (q, h) = (c.q, std::f64::consts::FRAC_1_SQRT_2);
        // half a turn about its long axis
        c.q = [q[1], -q[0], q[3], -q[2]].map(|v| v * (2. * h * h));
        c.turn();
        c.pos[1] += 1.5;
        Some(c)
    }
    #[test]
    fn a_car_on_its_roof_comes_back_after_a_second_of_rest() {
        let Some(mut c) = on_its_roof() else { return };
        assert!(c.y[1] < -0.9, "{:?}", c.y);
        let (mut r, mut log, mut heading) = (Righting::default(), vec![], 0.);
        for i in 0..1200 {
            c.step(&Flat, Default::default());
            match r.step(&c, 1. / 120.) {
                Now::Nothing => {}
                now => {
                    log.push((i as f64 / 120., now));
                    if now == Now::Turn { assert!(r.dark() > 0.98); heading = c.heading(); c.flip(&Flat); }
                }
            }
        }
        let [(a, Now::Begins), (b, Now::Turn)] = log[..] else { panic!("{log:?}") };
        assert!((1. ..5.1).contains(&a) && (b - a - 1.).abs() < 0.02, "{a} {b}");
        assert!(c.y[1] > 0.99 && !r.busy() && r.dark() == 0. && (c.heading() - heading).abs() < 1., "{:?}", c.y);
    }
    /// While it still rocks on its roof the second does not begin; after 4 s it begins all the same
    #[test]
    fn a_car_that_rocks_is_waited_for() {
        let Some(mut c) = on_its_roof() else { return };
        for (rocks, begins) in [(2., 3.), (10., 5.)] {
            let mut r = Righting::default();
            let first = (0..1200).find(|i| {
                let t = *i as f64 / 120.;
                (c.vel, c.ang) = ([0.; 3], [0., 0., if t < rocks { 0.5 } else { 0. }]);
                r.step(&c, 1. / 120.) == Now::Begins
            });
            let t = first.expect("never turned") as f64 / 120.;
            assert!((t - begins).abs() < 0.05, "rocked for {rocks} s: turned after {t} s");
        }
    }
    #[test]
    fn a_car_on_its_wheels_is_left_alone() {
        let Some(mut c) = on_its_roof() else { return };
        c.place(&Flat, [0.; 3], 30.);
        let mut r = Righting::default();
        for _ in 0..1200 { c.step(&Flat, Default::default()); assert_eq!(r.step(&c, 1. / 120.), Now::Nothing); }
    }
}
