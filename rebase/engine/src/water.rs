//! The sea: its waves and a car that floats on them. The game has none of it (a car that leaves the road is put back), so all of this is our own.
//! The waves are the same as in waves.glsl: every one has a length, a height and a way to go, all more or less with the wind. Only the long ones move the car
use crate::{collision::Land, gpu::*, map::{WET, WET_N}, math::*, pack::Res, render::PARTS, spv, vehicle::Vehicle};

const LONG: usize = 10; const G: f64 = 9.81; const WIND: f64 = 0.9;
/// How high the water stands at a point; rough: 1 on a calm day
pub fn height(x: f64, z: f64, t: f64, rough: f64) -> f64 {
    let (x, z) = (x + (z * 0.011 + t * 0.05).sin() * 6., z + (x * 0.013 - t * 0.04).sin() * 6.);
    (0..LONG).map(|i| { let n = i as f64; let len = 47. * 0.775f64.powf(n) * (1. + 0.08 * (n * 5.3).sin()); let k = 6.2832 / len; let w = WIND + (0.20 + 0.045 * n) * (n * 2.4 + 0.7).sin(); let h = 0.031 * (len / 38.).powf(0.16) * rough;
        (1.6 * (((w.cos() * x + w.sin() * z) * k + t * (G * k).sqrt() + n * 4.1).sin() - 1.).exp() - 0.7453) * h / k }).sum()
}

/// Where the sea is, in squares of WET metres
pub struct Sea { pub at: Vec<bool> }
impl Sea {
    fn cell(x: f64, z: f64) -> Option<(usize, usize)> { let f = |v: f64| (v / WET + WET_N as f64 / 2.).floor(); let (i, j) = (f(x), f(z)); let r = 1. ..WET_N as f64 - 1.; (r.contains(&i) && r.contains(&j)).then_some((i as usize, j as usize)) }
    pub fn wet(&self, x: f64, z: f64) -> bool { Sea::cell(x, z).is_some_and(|(i, j)| self.at[j * WET_N + i]) }
    /// Away from the shore
    pub fn out(&self, x: f64, z: f64) -> V3 {
        let Some((i, j)) = Sea::cell(x, z) else { return [0.; 3] }; let mut d = [0.; 3]; for b in -4..=4i32 { for a in -4..=4i32 { let (p, q) = (i as i32 + a, j as i32 + b); if p >= 0 && q >= 0 && (p as usize) < WET_N && (q as usize) < WET_N && self.at[q as usize * WET_N + p as usize] { d[0] += a as f64; d[2] += b as f64; } } } if len(d) > 0. { norm(d) } else { d }
    }
    /// Is there any within so many metres
    pub fn near(&self, x: f64, z: f64, far: f64) -> bool { (0..=8).any(|r| (0..16).any(|k| { let (r, a) = (far * r as f64 / 8., k as f64 * 0.3927); self.wet(x + r * a.cos(), z + r * a.sin()) })) }
}

impl Vehicle {
    /// The water carries the car: pushes up every part of the floor that is under it, slows it down, and the wheels row a little. After the step of the car itself
    pub fn float(&mut self, land: &dyn Land, dt: f64) {
        self.afloat = 0.; if self.pos[1] > 4. || self.pos[1] < -8. || !land.wet(self.pos[0], self.pos[2]) { return; }
        let (lo, hi) = (self.lo, self.hi); let tall = hi[1] - lo[1]; let deep = tall * 0.46; const NX: usize = 3; const NZ: usize = 5; let n = (NX * NZ) as f64; let mut in_ = 0.;
        for i in 0..NX { for j in 0..NZ {
            let l = [lo[0] + (hi[0] - lo[0]) * (i as f64 + 0.5) / NX as f64, lo[1], lo[2] + (hi[2] - lo[2]) * (j as f64 + 0.5) / NZ as f64]; let q = self.world(l); let r = sub(q, self.pos); let h = height(q[0], q[2], self.time, self.rough); let d = h - q[1]; if d <= 0. { continue; }
            let rise = (height(q[0], q[2], self.time + 0.05, self.rough) - h) / 0.05; let v = self.vel_at(r); let wet = (d / deep).min(1.) / n; in_ += wet; let up = v[1] - rise; let (side, along) = (dot(v, self.x), dot(v, self.z)); let lift = -self.p(141) * (d / deep).min(2.) / n; // a car sinks to a bit less than a half
            let mut f = add([0., lift - wet * (2.4 * up + 0.9 * up * up.abs()), 0.], self.x, -wet * (1.1 * side + 0.35 * side * side.abs())); f = add(f, self.z, -wet * (0.16 * along + 0.035 * along * along.abs()));
            self.vel = add(self.vel, f, dt); self.ang = add(self.ang, self.inv_inertia(cross(r, f)), dt * self.mass);
        } }
        self.afloat = in_; if in_ <= 0. { return; } let w = &self.want; let flat = norm([self.z[0], 0., self.z[2]]); let on = self.speed(); let push = 2.6 * w.gas - 1.8 * w.brake; self.vel = add(self.vel, flat, push * in_ * dt);
        let turn = w.steer * clamp(on / 4. + 0.25 * push.signum() * (push != 0.) as u8 as f64, -1., 1.) * 0.55; let yaw = dot(self.ang, self.y); self.ang = add(self.ang, self.y, (turn - yaw) * 1.8 * in_ * dt);
        // it always turns the right way up again: a game, not a shipwreck
        let mut lean = cross(self.y, [0., 1., 0.]); if self.y[1] < 0. { lean = mulk(if len(lean) > 0.05 { norm(lean) } else { self.z }, 1.); } let up = dot(self.ang, self.y); let tilt = add(self.ang, self.y, -up); self.ang = add(add(self.ang, lean, 5. * in_ * dt), tilt, -1.6 * in_ * dt);
        // the shore: the game has no shape for it, so the car stops at the edge of the water unless there is ground to drive onto
        for (a, b) in [(lo[0], lo[2]), (hi[0], lo[2]), (hi[0], hi[2]), (lo[0], hi[2])] { let q = self.world([a, 0., b]); if land.wet(q[0], q[2]) || land.ground(q[0], q[2], self.pos[1] + 2.).is_some() { continue; } let n = land.shore(q[0], q[2]); if len(n) > 0. { self.solve([q[0], self.pos[1], q[2]], n, 0.02); } }
    }
}

/// Draws the sea around the camera with real waves; farther away it stays the flat shape of the game
pub struct Waves(Pipe);
const RINGS: u32 = 280; const SECTORS: u32 = 400;
impl Waves {
    pub fn new() -> Res<Waves> { Ok(Waves(gpu().graphics(&Look { vs: spv!("sea.vert"), fs: spv!("sea.frag"), colours: &PARTS, cull: false, ..Look::default() })?)) }
    pub fn draw(&self, f: u64) { let g = gpu(); g.bind(&self.0); g.push(&f); g.d.vkCmdDraw(g.cmd(), SECTORS * 6, RINGS, 0, 0); }
}
#[cfg(test)] mod tests { use super::*; use crate::{collision::{Solid, Surface, Wall}, data::Drive};
    struct Bay; impl Land for Bay { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { None } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } fn wet(&self, _: f64, _: f64) -> bool { true } }
    /// A car thrown into the bay comes to rest on the water, the right way up, and moves when asked to. Needs the game
    #[test] fn floats() {
        let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(62, 0).unwrap(); let d: &Drive = &c.drive; let mut v = Vehicle::new(d, &Bay); v.place(&Bay, [0., 3., 0.], 0.); v.vel = [0., 0., 15.]; let input = |gas| crate::vehicle::Input { gas, ..Default::default() };
        for _ in 0..240 * 12 { v.step(&Bay, input(0.)); } let (mut lo, mut hi) = (9f64, -9f64); for _ in 0..240 * 20 { v.step(&Bay, input(0.)); lo = lo.min(v.pos[1]); hi = hi.max(v.pos[1]); assert!(v.y[1] > 0.9, "{:?}", v.y); }
        println!("middle of the car between {lo:.2} and {hi:.2} m, still moving at {:.2} m/s", len(v.vel)); assert!(lo > -1. && hi < 1.2 && len(v.vel) < 1.5 && v.rescues == 0); let from = v.pos; for _ in 0..240 * 10 { v.step(&Bay, input(1.)); } println!("after 10 s of gas {:.1} m, {:.1} km/h", len(sub(v.pos, from)), v.speed() * 3.6); assert!(v.speed() > 3.);
    }
}
