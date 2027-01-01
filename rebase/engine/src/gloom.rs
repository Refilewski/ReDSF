//! Light where the sky does not reach, only for the Modern look: the headlights go on by themselves in a tunnel, and the beacons of the police light the walls. The 2011 game does neither.
use crate::{collision::Land, math::*};

/// How dark it is around the car, 0 to 1: it follows slowly, so that a bridge over the street does not switch the headlights
#[derive(Default, Clone, Copy)] pub struct Gloom { pub dark: f64, over: f64 }
/// Something over the car that is higher than it and wide: ahead, behind and at both sides
fn covered(land: &dyn Land, p: V3, z: V3) -> bool {
    let x = [z[2], 0., -z[0]]; [(0., 0.), (14., 0.), (-14., 0.), (0., 4.), (0., -4.), (28., 0.)].iter().filter(|(a, b)| { let q = add(add(p, z, *a), x, *b); land.ground(q[0], q[2], 500.).is_some_and(|g| g.h > p[1] + 3.) }).count() >= 5
}
impl Gloom { pub fn step(&mut self, land: &dyn Land, p: V3, z: V3, dt: f64) -> f64 { self.over = clamp(self.over + if covered(land, p, norm([z[0], 0., z[2]])) { dt } else { -dt }, 0., 0.5); let to = if self.over > 0.25 { 1. } else { 0. }; self.dark += clamp(to - self.dark, -dt * 1.5, dt * 4.); self.dark } }

/// A beacon is two lamps on the roof, red on the left and blue on the right, in the rhythm their glass has in the game (BEATS 12 and 13 of surface.glsl: a round of 2 s in 20 parts). Gives the one that is lit at time t: where, and its colour with its strength
pub fn beacon(at: V3, x: V3, t: f64) -> Vec<[f32; 6]> {
    let part = (t.rem_euclid(2.) * 10.) as u32; let c: [f32; 3] = if 0x115 >> part & 1 > 0 { [0.10, 0.34, 2.4] } else if 0x45400 >> part & 1 > 0 { [1., 0.04, 0.03] } else { return vec![] };
    let p = add(at, x, if c[2] > c[0] { 0.42 } else { -0.42 }); vec![[p[0] as f32, p[1] as f32, p[2] as f32, c[0], c[1], c[2]]]
}

#[cfg(test)] mod tests { use super::*; use crate::collision::{Solid, Surface, Wall};
    /// A street at 0 with a roof 6 m above it where z is between the two numbers
    struct Roof(f64, f64); impl Land for Roof { fn ground(&self, _: f64, z: f64, top: f64) -> Option<Surface> { Some(Surface { h: if z > self.0 && z < self.1 && top > 6. { 6. } else { 0. }, n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    /// Drives 20 m/s along z and tells where the headlights were fully on
    fn drive(r: Roof) -> (f64, f64) { let mut g = Gloom::default(); let (mut first, mut last) = (1e9, -1e9); for i in 0..1200 { let z = i as f64 / 60. * 20. - 100.; if g.step(&r, [0., 0.5, z], [0., 0., 1.], 1. / 60.) > 0.9 { first = z.min(first); last = z.max(last); } } assert!(g.dark == 0.); (first, last) }
    #[test] fn headlights_go_on_in_a_tunnel() { let (a, b) = drive(Roof(0., 150.)); assert!(a > 0. && a < 40. && b > 110. && b < 160., "{a} {b}"); }
    #[test] fn a_bridge_does_not_switch_them() { assert!(drive(Roof(0., 14.)).0 > 1e8); }
    #[test] fn a_beacon_flashes_in_two_colours() { let all: Vec<_> = (0..100).map(|i| beacon([0.; 3], [1., 0., 0.], i as f64 / 50.)).collect(); let lit = |k: usize| all.iter().filter(|l| l.iter().any(|b| b[k] > 0.9)).count(); assert!(lit(3) == 20 && lit(5) == 20 && all.iter().filter(|l| l.is_empty()).count() > 20); }
}
