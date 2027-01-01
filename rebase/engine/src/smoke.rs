//! Tyre smoke. From the former web version. The picture is the game's (SfxParticles.fchunk, the texture of its burnout material, 4 variants side by side).
//! How much smoke there is and how it moves is mine: the game's particle settings are not decoded.
use crate::{gpu::*, math::*, pack::Res, png, spv, vehicle::Vehicle};
use std::collections::VecDeque;

const MAX: usize = 1100;
pub struct Random(pub u64);
impl Random { pub fn next(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } }

struct Puff { p: V3, v: V3, t: f64, life: f64, r: f64, grow: f64, turn: f64, spin: f64, kind: f64, a: f64, /* pulled down, m/s² */ fall: f64 }
/// A spark: how long it glows, and how high the ground is under it
/// streak: it leaves its way in the air for a moment
struct Spark { p: V3, v: V3, t: f64, life: f64, floor: f64, streak: bool }
/// How long the way of a streak is seen, s
const TRAIL: f64 = 0.1;
/// The two effects behind an exhaust, from the game's own file (SfxParticles.fchunk, exhaust_smoke and exhaust_smoke_2; `code/effects.py` reads them): how many a second, their size and how much it differs, how many times larger they end and how much that differs, how long they live and how much that differs, how thick
const EXHAUST: [[f64; 8]; 2] = [[22., 0.06, 0.01, 2., 0.5, 0.3, 0.1, 0.149], [2., 0.10, 0.05, 4., 1., 1.2, 0.2, 0.0314]];
/// It is seen up to this far, m (visibleDistance)
pub const SEEN: f64 = 40.;
pub struct Smoke { /* from the exhausts: what is there, their picture and how much each pipe still owes */ gas: VecDeque<Puff>, haze: Image, owes: std::collections::HashMap<(u64, usize), [f64; 2]>, sparks: VecDeque<Spark>, line: Pipe, /* parts of a drop or a flake still owed: the hydrants, what falls off the car */ due: [f64; 3], pipe: Pipe, tex: Image, list: VecDeque<Puff>, owed: Vec<f64>, /* the same for other cars of a film */ others: std::collections::HashMap<u64, Vec<f64>>, rnd: Random, dry: bool, /* seconds without a wheel on the road, how fast it fell */ air: (f64, f64), wave: f64 }
/// For `render::warm` too
pub fn look() -> Look<'static> { Look { vs: if gpu().ray { spv!("smoke.vert.rays") } else { spv!("smoke.vert") }, fs: spv!("smoke.frag"), colours: &[HALF], cull: false, blend: true, write: false, strip: true, cover: true, ..Look::default() } }
impl Smoke {
    pub fn new(img: &png::Image, haze: &png::Image) -> Res<Smoke> {
        let pipe = gpu().graphics(&look())?;
        let line = gpu().graphics(&Look { vs: spv!("spark.vert"), fs: spv!("spark.frag"), colours: &[HALF], cull: false, blend: true, write: false, strip: true, cover: true, ..Look::default() })?;
        Ok(Smoke { gas: VecDeque::new(), haze: Image::picture(haze.w, haze.h, &haze.px, RGBA8, false)?, owes: Default::default(), sparks: VecDeque::new(), line, due: [0.; 3], pipe, tex: Image::picture(img.w, img.h, &img.px, RGBA8, false)?, list: VecDeque::new(), owed: vec![], others: Default::default(), rnd: Random(0x2545F4914F6CDD1D), dry: true, air: (0., 0.), wave: 0. })
    }
    pub fn clear(&mut self) { self.gas.clear(); self.owes.clear(); self.others.clear(); self.list.clear(); self.sparks.clear(); }
    /// Metal hits something: sparks fly from there. how: the push in N s, as for the sound; along: the speed of the thing that hits
    /// Two effects of the game together (`SfxParticles.fchunk`, both called Collision_Car_Sparks): orange drops that live 0.15 to 0.35 s and are pulled down with 20 m/s², and streaks of 0.02 to 0.06 s at 30 to 50 m/s whose dotted trail stays 0.1 s. How many and which way is ours, after a film of the game
    pub fn strike(&mut self, at: V3, how: f64, along: V3, floor: f64) {
        let hard = how / 750.; if hard < 1.6 { return; } let r = &mut self.rnd; let fast = len(along); let back = if fast > 3. { mulk(along, -1. / fast) } else { [0.; 3] };
        for _ in 0..((hard - 1.) * 6.).min(50.) as usize {
            if self.sparks.len() >= 420 { self.sparks.pop_front(); } let mut w = |a: f64| (r.next() - 0.5) * 2. * a; let far = 2. + hard.min(12.) * 0.45; let v = add([w(far), 1.2 + w(0.8) + far * 0.6 * (w(0.5) + 0.5), w(far)], along, 0.45 + w(0.3)); let (x, y, z) = (w(0.12), w(0.10), w(0.12));
            self.sparks.push_back(Spark { p: [at[0] + x, (at[1] + y).max(floor + 0.03), at[2] + z], v, t: 0., life: 0.25 + w(0.1), floor, streak: false });
        }
        for _ in 0..(4. + hard * 2.6).min(30.) as usize {
            if self.sparks.len() >= 420 { self.sparks.pop_front(); } let mut w = |a: f64| (r.next() - 0.5) * 2. * a; let v = add(add([w(13.), 9. + w(10.), w(13.)], back, 27. + w(15.)), along, 0.25); let (x, y, z) = (w(0.2), w(0.2), w(0.2));
            self.sparks.push_back(Spark { p: [at[0] + x, (at[1] + y).max(floor + 0.05), at[2] + z], v, t: 0., life: 0.04 + w(0.02), floor, streak: true });
        }
    }
    /// Dust from a place: a thing on the street breaks, a car comes down. The game has the effects prop_dust, collision_dust and Landing_dust; how much and how it moves is ours. much: 0 to 1
    pub fn dust(&mut self, at: V3, much: f64, wide: f64, along: V3) {
        let r = &mut self.rnd; for _ in 0..(3. + 7. * much) as usize {
            if self.list.len() >= MAX { self.list.pop_front(); } let mut w = |a: f64| (r.next() - 0.5) * 2. * a; let (x, z, vx, vz, spin) = (w(wide), w(wide), w(0.9 + much), w(0.9 + much), w(0.6)); let up = w(0.3) + 0.35;
            self.list.push_back(Puff { p: [at[0] + x, at[1] + 0.15 + up * 0.4, at[2] + z], v: [along[0] * 0.22 + vx, up, along[2] * 0.22 + vz], t: 0., life: 0.7 + r.next() * 0.9, r: 0.18 + r.next() * 0.18, grow: 0.7 + much * 0.8, turn: r.next() * 6.3, spin, kind: (r.next() * 4.).floor(), a: 0.10 + 0.16 * much, fall: 0.25 });
        }
    }
    /// The exhausts of one car (0x881DD0): all of it up to 5 m/s, none from 10 m/s on. How the speed of the engine changes it is not understood yet and left out
    pub fn exhaust(&mut self, id: u64, pipes: &[(V3, V3)], fast: f64, dt: f64) {
        let much = clamp((10. - fast.abs()) * 0.2, 0., 1.); if dt <= 0. || much <= 0. { return; }
        for (i, (p, d)) in pipes.iter().enumerate() { let mut owes = self.owes.get(&(id, i)).copied().unwrap_or_default(); for (k, e) in EXHAUST.iter().enumerate() {
            owes[k] += dt * e[0]; while owes[k] >= 1. {
                owes[k] -= 1.; if self.gas.len() >= MAX { self.gas.pop_front(); } let r = &mut self.rnd; let mut n = || (r.next() - 0.5) * 2.; let size = e[1] + e[2] * n(); let (v, late) = (1.8 + 0.2 * n(), dt * (n() + 1.) / 2.);
                self.gas.push_back(Puff { p: add(*p, *d, v * late), v: mulk(*d, v), t: late, life: e[5] + e[6] * n(), r: size, grow: size * (e[3] + e[4] * n() - 1.), turn: 0.5 * n(), spin: 0.6 + 0.2 * n(), kind: (n() * 2. + 2.).floor().clamp(0., 3.), a: e[7] * much, fall: 0. });
            } } self.owes.insert((id, i), owes); }
    }
    /// Time for what came out of the exhausts
    pub fn drift(&mut self, dt: f64) { for q in &mut self.gas { q.t += dt; q.p = add(q.p, q.v, dt); } self.gas.retain(|q| q.t < q.life); if self.owes.len() > 600 { self.owes.clear(); } }
    /// Wheels carry `smoke` (0-1, the game's own formula) and `spot`, the point of contact
    pub fn step(&mut self, car: &Vehicle, dt: f64) {
        if dt <= 0. { return; }
        if car.down == 0 { self.air = (self.air.0 + dt, car.vel[1]); } else { let (t, fell) = std::mem::take(&mut self.air); if t > 0.35 && fell < -2. && self.dry && car.afloat <= 0. { let much = clamp(-fell / 9., 0.2, 1.); let vel = car.vel; for p in car.wheels.iter().filter_map(|w| w.spot).collect::<Vec<_>>() { self.dust(p, much * 0.6, 0.3, vel); } } }
        self.tyres(car, dt); self.go_on(dt);
    }
    /// The tyres of another car, in a film
    pub fn also(&mut self, id: u64, car: &Vehicle, dt: f64) { if dt <= 0. { return; } let own = std::mem::replace(&mut self.owed, self.others.remove(&id).unwrap_or_default()); self.tyres(car, dt); let its = std::mem::replace(&mut self.owed, own); self.others.insert(id, its); }
    fn tyres(&mut self, car: &Vehicle, dt: f64) {
        let r = &mut self.rnd; self.owed.resize(car.wheels.len(), 0.);
        for (w, owed) in car.wheels.iter().zip(&mut self.owed) {
            let much = if w.touch && w.ground.is_some_and(|g| g.kind == 5) && w.smoke > 0.1 { w.smoke } else { 0. }; let Some(spot) = w.spot.filter(|_| much > 0.) else { *owed = 0.; continue };
            *owed += dt * (14. + 46. * much);
            while *owed >= 1. {
                *owed -= 1.; if self.list.len() >= MAX { self.list.pop_front(); }
                let mut wide = |a: f64| (r.next() - 0.5) * 2. * a; let (px, pz, vx, vz, spin) = (wide(0.12), wide(0.12), wide(0.5), wide(0.5), wide(0.7)); let back = r.next() * dt; // spread along the way travelled during the frame
                let p = add(spot, car.vel, -back);
                self.list.push_back(Puff { p: [p[0] + px, p[1] + 0.12, p[2] + pz], v: [car.vel[0] * 0.16 + vx, 0.5 + r.next() * 0.5, car.vel[2] * 0.16 + vz], t: 0., life: 1.1 + r.next() * 1.1, r: 0.22 + r.next() * 0.12, grow: 1. + r.next() * 0.7,
                    turn: r.next() * 6.3, spin, kind: (r.next() * 4.).floor(), a: 0.1 + 0.3 * much, fall: 0. });
            }
        }
    }
    /// What is in the air already
    fn go_on(&mut self, dt: f64) {
        let drag = (-1.6 * dt).exp();
        for q in &mut self.list { q.t += dt; q.turn += q.spin * dt; q.v[0] *= drag; q.v[2] *= drag; q.v[1] -= q.fall * dt; q.p = add(q.p, q.v, dt); }
        for q in &mut self.sparks { q.t += dt; if q.streak { continue; } q.v[1] -= 20. * dt; let k = (-0.9 * dt).exp(); q.v = mulk(q.v, k); q.p = add(q.p, q.v, dt); if q.p[1] < q.floor + 0.01 && q.v[1] < 0. { q.p[1] = q.floor + 0.01; q.v = [q.v[0] * 0.6, -q.v[1] * 0.42, q.v[2] * 0.6]; } }
        self.sparks.retain(|q| q.t < q.life + if q.streak { TRAIL } else { 0. });
        self.list.retain(|q| q.t < q.life);
    }
    /// A broken hydrant: a column of water about seven metres high that falls apart into drops and mist
    pub fn jet(&mut self, at: V3, age: f64, dt: f64) {
        if dt <= 0. { return; } let r = &mut self.rnd; self.due[0] += dt * 190.; let push = 9.6 + 1.1 * (age * 7.).sin() * (age * 2.3).cos();
        while self.due[0] >= 1. {
            self.due[0] -= 1.; if self.list.len() >= MAX { self.list.pop_front(); } let mut w = |a: f64| (r.next() - 0.5) * 2. * a; let mist = w(1.) > 0.55; let (x, z, vx, vz, up, back, turn, spin, size, k) = (w(0.08), w(0.08), w(0.75), w(0.75), w(1.4), (w(0.5) + 0.5) * dt, w(3.1), w(2.), w(0.04), (w(2.) + 2.).floor().clamp(0., 3.));
            let v = [vx, push + up, vz]; self.list.push_back(if mist { Puff { p: [at[0] + x, at[1] + 1. + 2. * back, at[2] + z], v: [vx * 1.6, push * 0.72 + up, vz * 1.6], t: 0., life: 2.1, r: 0.25, grow: 1.5, turn, spin, kind: k + 4., a: 0.06, fall: 6.5 } } else { Puff { p: [at[0] + x + v[0] * back, at[1] + 0.15 + v[1] * back, at[2] + z + v[2] * back], v, t: 0., life: 2.05, r: 0.10 + size, grow: 0.42, turn, spin, kind: k + 4., a: 0.30, fall: 9.8 } });
        }
    }
    /// A damaged engine smokes from under the bonnet, a wreck thick and dark
    pub fn fumes(&mut self, car: &Vehicle, worn: f64, dt: f64) {
        if dt <= 0. || worn < 0.75 || car.afloat > 0. { return; } let dead = worn >= 1.; self.due[2] += dt * if dead { 20. } else { 6. + (worn - 0.75) * 48. };
        while self.due[2] >= 1. {
            self.due[2] -= 1.; if self.list.len() >= MAX { self.list.pop_front(); } let r = &mut self.rnd; let mut n = || r.next(); let (a, b, c, d) = (n() - 0.5, n() - 0.5, n(), n());
            let p = car.world([a * car.hi[0], car.lo[1] + (car.hi[1] - car.lo[1]) * 0.62, car.hi[2] * (0.62 + 0.2 * b)]);
            self.list.push_back(Puff { p, v: add(mulk(car.vel, 0.35), [a * 0.7 + 0.35, 1.3 + 0.9 * c, b * 0.7], 1.), t: 0., life: if dead { 2.6 + d } else { 1.5 + 0.6 * d }, r: 0.16, grow: if dead { 1.1 } else { 0.8 }, turn: d * 6.3, spin: a * 1.6, kind: (c * 4.).floor().min(3.) + if dead { 8. } else { 0. }, a: if dead { 0.38 } else { 0.10 + (worn - 0.75) * 0.8 }, fall: 0. });
        }
    }
    /// What the wind takes off a car: flakes and clouds of snow, or drops. much: how many a second
    pub fn shed(&mut self, car: &Vehicle, much: f64, snow: bool, dt: f64) {
        if dt <= 0. || much <= 0. { return; } self.due[1] += dt * much;
        while self.due[1] >= 1. {
            self.due[1] -= 1.; if self.list.len() >= MAX { self.list.pop_front(); } let r = &mut self.rnd; let mut n = || r.next(); let l = [(n() - 0.5) * 1.5 * car.hi[0], car.hi[1] - 0.05 - 0.35 * n(), car.lo[2] * (0.1 + 0.9 * n())]; let p = car.world(l); let (a, b, c, d, e) = (n() - 0.5, n(), n() - 0.5, n(), n());
            self.list.push_back(Puff { p, v: add(mulk(car.vel, 0.55), [a * 1.6, 0.5 + b * 1.1, c * 1.6], 1.), t: 0., life: if snow { 0.8 + 0.7 * d } else { 0.5 }, r: if snow { 0.07 + 0.12 * e } else { 0.05 }, grow: if snow { 0.55 } else { 0.35 }, turn: b * 6.3, spin: a * 4., kind: (d * 4.).floor().min(3.) + 4., a: if snow { 0.42 } else { 0.12 }, fall: if snow { 1.8 } else { 5. } });
        }
    }
    /// Water thrown up: by a car that falls into the sea or swims in it, and by its wheels on a wet road
    pub fn spray(&mut self, car: &Vehicle, wet: bool, dt: f64) {
        if dt <= 0. { return; } let v = car.speed(); let r = &mut self.rnd; let mut puff = |list: &mut VecDeque<Puff>, p: V3, v: V3, big: f64, a: f64, life: f64| { if list.len() >= MAX { list.pop_front(); } let mut w = |a: f64| (r.next() - 0.5) * 2. * a; let (x, y, z, s, t, k) = (w(0.9), w(0.5), w(0.9), w(1.), w(3.1), (w(2.) + 2.).floor().clamp(0., 3.)); list.push_back(Puff { p: [p[0] + x * 0.3, p[1], p[2] + z * 0.3], v: [v[0] + x, v[1] + y, v[2] + z], t: 0., life, r: big, grow: big * 2.2, turn: t, spin: s, kind: k, a, fall: 0. }); };
        if car.afloat > 0. { // it falls in: the faster the more
            let fall = -car.vel[1]; let hard = clamp((fall - 1.5) / 6., 0., 1.); let n = if self.dry && fall > 1.5 { 40. + 80. * hard } else { (v.abs() - 1.).max(0.) * 6. * dt }; self.dry = false; self.wave += n;
            while self.wave >= 1. { self.wave -= 1.; let a = self.wave * 7.77 + self.list.len() as f64 * 2.4; let (s, c) = a.sin_cos(); let l = [c * (car.hi[0] + 0.1), 0., if hard > 0. { s * car.hi[2] } else { car.hi[2] * v.signum() }]; let p = car.world(l); puff(&mut self.list, [p[0], 0.2, p[2]], add(mulk(car.vel, 0.25), [c * 2.5 * hard, 1.2 + 5. * hard, s * 2.5 * hard], 1.), 0.3 + 0.5 * hard, 0.18 + 0.3 * hard, 0.7 + 0.8 * hard); }
        } else { self.dry = true; if wet && v.abs() > 7. { for w in car.wheels.iter().filter(|w| w.touch) { let Some(p) = w.spot else { continue }; self.wave += dt * (v.abs() - 6.).min(30.) * 0.8; if self.wave >= 1. { self.wave -= 1.; puff(&mut self.list, [p[0], p[1] + 0.2, p[2]], add(mulk(car.vel, 0.45), [0., 0.9, 0.], 1.), 0.25, 0.05 + 0.10 * clamp(v.abs() / 35., 0., 1.), 0.55); } } } }
    }
    fn puffs(&self, f: u64, d: &[f32], n: usize, tex: u32) { if n == 0 { return; } #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, puffs: u64, tex: u32, pad: u32 } let g = gpu(); g.bind(&self.pipe); g.push(&Push { f, puffs: g.put(bytes(d)).2, tex, pad: 0 }); g.draw(4, n as u32); }
    /// rich: the modern look, only there are sparks
    pub fn draw(&self, eye: V3, f: u64) {
        if !self.sparks.is_empty() {
            let d: Vec<f32> = self.sparks.iter().flat_map(|q| {
                if q.streak { let head = q.t.min(q.life).max(0.012); let v = mulk(q.v, head); let p = add(q.p, v, 0.5); return [p[0], p[1], p[2], v[0], v[1], v[2], 1. - (q.t - q.life).max(0.) / TRAIL, 1.].map(|v| v as f32); }
                let v = mulk(q.v, 0.024); [q.p[0], q.p[1], q.p[2], v[0], v[1], v[2], 1. - q.t / q.life, 0.].map(|v| v as f32) }).collect();
            #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, at: u64 } let g = gpu(); g.bind(&self.line); g.push(&Push { f, at: g.put(bytes(&d)).2 }); g.draw(4, self.sparks.len() as u32);
        }
        if !self.gas.is_empty() { // sizes and thickness follow the keys in the file: thickest at 0.3 of its life
            let mut all: Vec<(f64, &Puff)> = self.gas.iter().map(|q| (len(sub(q.p, eye)), q)).filter(|q| q.0 < SEEN + 5.).collect(); all.sort_by(|a, b| b.0.total_cmp(&a.0));
            let d: Vec<f32> = all.iter().flat_map(|(far, q)| { let x = q.t / q.life; [q.p[0], q.p[1], q.p[2], q.r + q.grow * x, q.turn + q.spin * x, q.kind, q.a * (x / 0.3).min((1. - x) / 0.7).max(0.) * clamp((far - 0.3) / 0.7, 0., 1.)].map(|v| v as f32) }).collect(); self.puffs(f, &d, all.len(), self.haze.tex);
        }
        if self.list.is_empty() { return; }
        let mut all: Vec<(f64, &Puff)> = self.list.iter().map(|q| (len(sub(q.p, eye)), q)).collect(); all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let d: Vec<f32> = all.iter().flat_map(|(far, q)| {
            let x = q.t / q.life; let near = clamp((far - 0.6) / 2., 0., 1.); // no big sheet of smoke right in front of the lens
            [q.p[0], q.p[1], q.p[2], q.r + q.grow * x.sqrt(), q.turn, q.kind, q.a * (x * 8.).min(1.) * (1. - x).powf(1.4) * near].map(|v| v as f32)
        }).collect();
        self.puffs(f, &d, all.len(), self.tex.tex);
    }
}
