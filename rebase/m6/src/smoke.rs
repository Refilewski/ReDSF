//! Tyre smoke. From m1/viewer/smoke.js. The picture is the game's (SfxParticles.fchunk, the texture of its burnout material, 4 variants side by side).
//! How much smoke there is and how it moves is mine: the game's particle settings are not decoded.
use crate::{gpu::*, math::*, pack::Res, png, spv, vehicle::Vehicle};
use std::collections::VecDeque;

const MAX: usize = 420;
pub struct Random(pub u64);
impl Random { pub fn next(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } }

struct Puff { p: V3, v: V3, t: f64, life: f64, r: f64, grow: f64, turn: f64, spin: f64, kind: f64, a: f64 }
pub struct Smoke { pipe: Pipe, tex: Image, list: VecDeque<Puff>, owed: Vec<f64>, rnd: Random }
impl Smoke {
    pub fn new(img: &png::Image) -> Res<Smoke> {
        let pipe = gpu().graphics(&Look { vs: spv!("smoke.vert"), fs: spv!("smoke.frag"), colours: &[HALF], cull: false, blend: true, write: false, strip: true, ..Look::default() })?;
        Ok(Smoke { pipe, tex: Image::picture(img.w, img.h, &img.px, RGBA8, false)?, list: VecDeque::new(), owed: vec![], rnd: Random(0x2545F4914F6CDD1D) })
    }
    pub fn clear(&mut self) { self.list.clear(); }
    /// Wheels carry `smoke` (0-1, the game's own formula) and `spot`, the point of contact
    pub fn step(&mut self, car: &Vehicle, dt: f64) {
        if dt <= 0. { return; }
        let r = &mut self.rnd; self.owed.resize(car.wheels.len(), 0.);
        for (w, owed) in car.wheels.iter().zip(&mut self.owed) {
            let much = if w.touch && w.ground.is_some_and(|g| g.kind == 5) && w.smoke > 0.1 { w.smoke } else { 0. }; let Some(spot) = w.spot.filter(|_| much > 0.) else { *owed = 0.; continue };
            *owed += dt * (14. + 46. * much);
            while *owed >= 1. {
                *owed -= 1.; if self.list.len() >= MAX { self.list.pop_front(); }
                let mut wide = |a: f64| (r.next() - 0.5) * 2. * a; let (px, pz, vx, vz, spin) = (wide(0.12), wide(0.12), wide(0.5), wide(0.5), wide(0.7)); let back = r.next() * dt; // spread along the way travelled during the frame
                let p = add(spot, car.vel, -back);
                self.list.push_back(Puff { p: [p[0] + px, p[1] + 0.12, p[2] + pz], v: [car.vel[0] * 0.16 + vx, 0.5 + r.next() * 0.5, car.vel[2] * 0.16 + vz], t: 0., life: 1.1 + r.next() * 1.1, r: 0.22 + r.next() * 0.12, grow: 1. + r.next() * 0.7,
                    turn: r.next() * 6.3, spin, kind: (r.next() * 4.).floor(), a: 0.1 + 0.3 * much });
            }
        }
        let drag = (-1.6 * dt).exp();
        for q in &mut self.list { q.t += dt; q.turn += q.spin * dt; q.v[0] *= drag; q.v[2] *= drag; q.p = add(q.p, q.v, dt); }
        self.list.retain(|q| q.t < q.life);
    }
    pub fn draw(&self, eye: V3, f: u64) {
        if self.list.is_empty() { return; }
        let mut all: Vec<(f64, &Puff)> = self.list.iter().map(|q| (len(sub(q.p, eye)), q)).collect(); all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let d: Vec<f32> = all.iter().flat_map(|(far, q)| {
            let x = q.t / q.life; let near = clamp((far - 0.6) / 2., 0., 1.); // no big sheet of smoke right in front of the lens
            [q.p[0], q.p[1], q.p[2], q.r + q.grow * x.sqrt(), q.turn, q.kind, q.a * (x * 8.).min(1.) * (1. - x).powf(1.4) * near].map(|v| v as f32)
        }).collect();
        #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, puffs: u64, tex: u32, pad: u32 } let g = gpu(); g.bind(&self.pipe); g.push(&Push { f, puffs: g.put(bytes(&d)).2, tex: self.tex.tex, pad: 0 }); g.d.vkCmdDraw(g.cmd(), 4, all.len() as u32, 0, 0);
    }
}
