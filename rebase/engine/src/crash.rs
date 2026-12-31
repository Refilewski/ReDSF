//! What flies off a car that hits or scrapes something, by the rules of `Driver.exe` (0x886370, 0x883D20; `docs/tasks/crash.md`): either bits of the car or sparks, never both. The effects themselves: `effects.rs`, how they fly: `debris.rs`.
use crate::{debris::Blast, effects::{BITS, LAMP, SPARKS}, math::*};
/// Two things that touched in a step. fast: how fast they met along n; slide: how one goes past the other. n points to the car
#[derive(Clone, Copy, Debug)] pub struct Touch { pub at: V3, pub n: V3, pub fast: f64, pub slide: V3, /* the other is a car */ pub car: bool, /* sand, grass, earth: no sparks */ pub soft: bool }
/// From here on a blow, below it only scraping (m/s)
pub const BLOW: f64 = 5.75; const SLIDES: f64 = 2.;
/// Ours: seconds in which a second blow against the same is still the first one. Our cars need a few steps to part
const ONCE: f64 = 0.1;
/// Bits of a blow (event 1). vel: the speed of the car after it; mass: with `vehicle::BODY`
pub fn bits(at: V3, fast: f64, mass: f64, vel: V3, away: V3, paint: V3) -> Blast { Blast { many: 3.8 * (fast / mass).min(1000.) + 0.05, tint: Some(mulk(paint, 2.)), ..Blast::new(BITS, at, vel, mulk(away, 0.425)) } }
/// The glass of a lamp that breaks (event 0x17): in its colour, and with the car's speed
pub fn lamp(b: &crate::cars::Bulb, vel: V3) -> Blast { Blast { tint: Some(b.tint), ..Blast::new(LAMP, b.at, b.to, vel) } }
/// A blow in a drive that was kept: only its place and its push (N s, see `Hit`) are known, so there is no scraping and nothing is turned back
pub fn kept(at: V3, how: f64, mass: f64, vel: V3, paint: V3) -> Option<Blast> { let fast = how / (mass * 0.5); (fast >= BLOW).then(|| bits(at, fast, mass * crate::vehicle::BODY, vel, vel, paint)) }
/// Where the bits go besides. Against what stands the speed is turned back at n, which the game takes in the axes of the car while the speed is the world's: its own mistake, kept
pub fn away(vel: V3, n: V3, axes: [V3; 3], car: bool) -> V3 { if car { return vel; } let n = axes.map(|a| dot(a, n)); add(vel, n, -2. * dot(vel, n)) }
/// Sparks of scraping (event 4). The same owner goes on with the same source
pub fn sparks(at: V3, slide: V3, vel: V3, owner: u64) -> Blast { let k = 0.02 * len(vel) + 0.5; Blast { many: 0.015 * len(slide) + 0.05, fast: k, owner, ..Blast::new(SPARKS, at, mulk(add(norm(vel), norm(slide), 1.), -1.), [0.; 3]) } }
/// What a step of one car throws: of all its touches the strongest, for walls and for cars
#[derive(Clone, Default)] pub struct Crash { calm: [f64; 2] }
impl Crash {
    pub fn step(&mut self, all: &[Touch], vel: V3, mass: f64, axes: [V3; 3], paint: V3, owner: u64, dt: f64) -> Vec<Blast> {
        let mut out = vec![]; for car in [false, true] {
            let calm = &mut self.calm[car as usize]; *calm -= dt; let some = || all.iter().filter(|t| t.car == car);
            if let Some(t) = some().filter(|t| t.fast >= BLOW).max_by(|a, b| a.fast.total_cmp(&b.fast)) { if *calm <= 0. { out.push(bits(t.at, t.fast, mass, vel, away(vel, t.n, axes, car), paint)); } *calm = ONCE; }
            else if let Some(t) = some().filter(|t| !t.soft && dot(t.slide, t.slide) >= SLIDES).max_by(|a, b| len(a.slide).total_cmp(&len(b.slide))) { out.push(sparks(t.at, t.slide, vel, owner * 2 + car as u64)); }
        } out
    }
}
#[cfg(test)] mod tests { use super::*;
    const AXES: [V3; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    fn touch(fast: f64, slide: V3) -> Touch { Touch { at: [0.; 3], n: [1., 0., 0.], fast, slide, car: false, soft: false } }
    /// Numbers recorded in the running game (fx_wall.calls)
    #[test] fn as_recorded() {
        let b = sparks([0.; 3], [0., 0., 12.45595], [0., 0., 10.], 1); assert!((b.many * 250. - 59.189).abs() < 0.03, "{}", b.many * 250.); assert_eq!([334., 100.].map(|n| (n * b.many).floor()), [79., 23.]); assert!((b.fast - 0.7).abs() < 1e-9 && b.to[2] < -1.9);
        let b = bits([0.; 3], 13.4, 2993., [1., 0., 0.], [0.; 3], [0.1, 0.2, 0.3]); assert!((b.many * 5000. - 335.).abs() < 1., "{}", b.many * 5000.); assert_eq!([300., 500.].map(|n| (n * b.many).floor()), [20., 33.]); assert_eq!(b.tint, Some([0.2, 0.4, 0.6]));
        let v = away([10.12, 0.085, -6.637], [0.221, -0.011, 0.975], AXES, false); for (a, b) in v.iter().zip([12.0, -0.007, 1.633]) { assert!((a - b).abs() < 0.03, "{v:?}"); } assert_eq!(away([1., 2., 3.], [1., 0., 0.], AXES, true), [1., 2., 3.]);
    }
    #[test] fn either_bits_or_sparks() {
        let run = |t: &[Touch]| Crash::default().step(t, [0., 0., 10.], 2993., AXES, [1.; 3], 1, 1. / 240.).iter().map(|b| b.event).collect::<Vec<_>>();
        assert_eq!(run(&[touch(5.8, [0., 0., 20.])]), [BITS]); assert_eq!(run(&[touch(5.7, [0., 0., 20.])]), [SPARKS]); assert!(run(&[touch(5.7, [0., 0., 1.4])]).is_empty(), "a weak blow alone throws nothing"); assert!(run(&[Touch { soft: true, ..touch(1., [0., 0., 20.]) }]).is_empty());
        let mut c = Crash::default(); let mut n = 0; for _ in 0..10 { n += c.step(&[touch(9., [0.; 3])], [0.; 3], 2993., AXES, [1.; 3], 1, 1. / 240.).len(); } assert_eq!(n, 1, "one blow, one event");
    }
}
