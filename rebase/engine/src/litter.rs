//! Small things on the road that the game does not have, only for the Modern look: marks of sliding tyres, and leaves and scraps of paper that the wind and passing cars move.
use crate::{collision::Land, gpu::*, math::*, pack::Res, render::PARTS, smoke::Random, spv, vehicle::Vehicle};
use std::collections::{HashMap, VecDeque};

/// One piece of a mark: both ends, half of its width at each, how dark, how far along it is
#[derive(Clone, Copy)] struct Strip { a: V3, b: V3, sa: V3, sb: V3, ka: f64, kb: f64, s: f64 }
/// Where a mark is being drawn now: its last end
#[derive(Clone, Copy)] struct Open { at: V3, side: V3, k: f64, s: f64, fresh: bool }
pub struct Marks { pipe: Pipe, all: VecDeque<Strip>, open: HashMap<(u64, usize), Open> }
const MOST: usize = 3000; const STEP: f64 = 0.35;
impl Marks {
    pub fn new() -> Res<Marks> { Ok(Marks { pipe: gpu().graphics(&Look { vs: spv!("mark.vert"), fs: spv!("mark.frag"), colours: &[HALF], cull: false, blend: true, write: false, strip: true, ..Look::default() })?, all: VecDeque::new(), open: HashMap::new() }) }
    pub fn clear(&mut self) { self.all.clear(); self.open.clear(); }
    /// A tyre (who: the car, i: which of its wheels) touches the road at this place. k: 0-1 how dark a mark it leaves
    fn touch(&mut self, who: u64, i: usize, at: V3, n: V3, half: f64, k: f64) {
        let key = (who, i); if k <= 0. { self.open.remove(&key); return; }
        let Some(o) = self.open.get(&key).copied() else { self.open.insert(key, Open { at, side: [0.; 3], k: 0., s: 0., fresh: true }); return };
        let way = sub(at, o.at); let far = len(way); if far > 6. { self.open.remove(&key); return; } if far < STEP { return; }
        let side = mulk(norm(cross(n, way)), half); let from = if o.fresh { side } else { o.side };
        if self.all.len() >= MOST { self.all.pop_front(); } self.all.push_back(Strip { a: o.at, b: at, sa: from, sb: side, ka: o.k, kb: k, s: o.s }); self.open.insert(key, Open { at, side, k, s: o.s + far, fresh: false });
    }
    /// The player's wheels. The game marks the road where the tyre smokes: more than 0.1 of its own number
    pub fn wheels(&mut self, car: &Vehicle, snow: bool) { // in snow every wheel leaves a track, a deeper one when it slides
        for (i, w) in car.wheels.iter().enumerate() { let k = if snow { if w.touch && w.ground.is_some() { 0.55 + 0.45 * clamp(w.smoke, 0., 1.) } else { 0. } } else { match w.ground { Some(g) if w.touch && g.kind == 5 && w.smoke > 0.1 => 0.25 + 0.75 * w.smoke, _ => 0. } }; self.touch(0, i, w.spot.unwrap_or(car.pos), w.ground.map_or([0., 1., 0.], |g| g.n), 0.105, if w.spot.is_some() { k } else { 0. }); }
    }
    /// Another car that slides after a hit
    pub fn slide(&mut self, land: &dyn Land, c: &crate::traffic::Other) {
        let fast = len(c.vel()); let k = if c.loose() && fast > 2.5 { clamp(fast / 14., 0.2, 0.8) } else { 0. }; if k <= 0. { for i in 0..4 { self.open.remove(&(c.id, i)); } return; }
        for i in 0..4 { let l = [if i & 1 == 0 { c.size.lo[0] } else { c.size.hi[0] } * 0.8, if i < 2 { c.size.front } else { c.size.rear }]; let p = add(add(c.pos, c.x, l[0]), c.z, l[1]); let g = land.ground(p[0], p[2], p[1] + 1.2); self.touch(c.id, i, [p[0], g.map_or(p[1], |g| g.h), p[2]], g.map_or([0., 1., 0.], |g| g.n), 0.1, if g.is_some_and(|g| g.kind == 5) { k } else { 0. }); }
    }
    pub fn draw(&self, eye: V3, f: u64) {
        let n = self.all.len(); let d: Vec<f32> = self.all.iter().enumerate().filter(|(_, q)| len(sub(q.a, eye)) < 220.).flat_map(|(i, q)| { let old = if n > MOST - 400 { clamp((i + MOST - n) as f64 / 400., 0., 1.) } else { 1. }; [q.a[0], q.a[1], q.a[2], q.ka * old, q.b[0], q.b[1], q.b[2], q.kb * old, q.sa[0], q.sa[1], q.sa[2], q.s, q.sb[0], q.sb[1], q.sb[2], q.s + len(sub(q.b, q.a))].map(|v| v as f32) }).collect();
        if d.is_empty() { return; } let g = gpu(); g.bind(&self.pipe); g.push(&[f, g.put(bytes(&d)).2]); g.d.vkCmdDraw(g.cmd(), 4, d.len() as u32 / 16, 0, 0);
    }
}

/// kind: 0-2 leaves, 3 paper. up: which way its flat side looks
#[derive(Clone, Copy)] struct Bit { p: V3, v: V3, up: V3, turn: f64, spin: f64, size: f64, kind: u32, seed: f64, rest: f64, floor: f64, old: V3 }
pub struct Litter { pipe: Pipe, all: Vec<Bit>, rnd: Random, time: f64, most: usize }
const REACH: f64 = 42.;
/// The wind over the city: a light breeze with gusts that wander
fn wind(p: V3, t: f64) -> V3 { let g = (0.5 + 0.5 * (p[0] * 0.031 + t * 0.37).sin()) * (0.5 + 0.5 * (p[2] * 0.027 - t * 0.29 + 1.7).sin()); [1.0 + 4.2 * g * g, 0., 0.5 + 2.2 * g * (t * 0.21).sin()] }
impl Litter {
    pub fn new(most: usize) -> Res<Litter> { Ok(Litter { pipe: gpu().graphics(&Look { vs: spv!("leaf.vert"), fs: spv!("leaf.frag"), colours: &PARTS, cull: false, strip: true, ..Look::default() })?, all: vec![], rnd: Random(0x5851F42D4C957F2D), time: 0., most }) }
    pub fn clear(&mut self) { self.all.clear(); }
    /// cars: place and speed of everything that drives nearby. wet: it rains, everything sticks to the ground
    pub fn step(&mut self, land: &dyn Land, eye: V3, ahead: V3, cars: &[(V3, V3)], wet: bool, dt: f64) {
        self.all.retain(|b| { let d = sub(b.p, eye); (d[0] * d[0] + d[2] * d[2]).sqrt() < REACH + 6. }); let first = self.all.is_empty(); let r = &mut self.rnd;
        for _ in 0..if first { self.most * 3 } else { 12 } {
            if self.all.len() >= self.most { break; } let a = r.next() * std::f64::consts::TAU; let far = if first { REACH * r.next().sqrt() } else { REACH * (0.8 + 0.2 * r.next()) }; let (x, z) = (eye[0] + a.sin() * far, eye[2] + a.cos() * far);
            if !first && far < REACH * 0.95 && a.sin() * ahead[0] + a.cos() * ahead[2] > 0.3 && r.next() < 0.7 { continue; } let Some(g) = land.ground(x, z, eye[1] + 1.) else { continue }; if g.n[1] < 0.8 || (g.h - eye[1]).abs() > 14. || land.wet(x, z) { continue; }
            let kind = if r.next() < 0.13 { 3 } else { (r.next() * 3.) as u32 }; let p = [x, g.h + 0.012, z]; let mut w = |a: f64| (r.next() - 0.5) * 2. * a; let up = norm([w(0.25), 1., w(0.25)]); let (turn, spin, big, seed) = (w(3.1), w(3.), w(1.), w(0.5) + 0.5);
            self.all.push(Bit { p, v: [0.; 3], up, turn, spin, size: if kind == 3 { 0.085 + 0.035 * big } else { 0.048 + 0.016 * big }, kind, seed, rest: seed * 6., floor: g.h, old: p });
        }
        self.time += dt; for b in &mut self.all {
            b.old = b.p; if dt <= 0. { continue; } let mut air = mulk(wind(b.p, self.time), if wet { 0.15 } else { 1. }); let mut lift = 0.;
            for (at, v) in cars { let d = sub(b.p, *at); let fast = len(*v); if fast < 3. || d[1].abs() > 2.5 { continue; } let far = (d[0] * d[0] + d[2] * d[2]).sqrt(); let near = clamp(1. - (far - 1.2) / 2.6, 0., 1.); if near <= 0. { continue; } let k = near * clamp(fast / 16., 0., 1.) * if wet { 0.3 } else { 1. }; air = add(add(air, *v, 0.55 * k), mulk([d[0], 0., d[2]], 1. / far.max(0.3)), 2.4 * k); lift += 5.5 * k * (0.5 + b.seed); }
            let low = b.p[1] <= b.floor + 0.02; let blow = len(air); b.rest -= dt;
            if low && lift < 0.6 && (blow < 2.6 + 2.2 * b.seed || b.rest > 0.) { b.v = mulk(b.v, (-6. * dt).exp()); if len(b.v) < 0.05 { b.v = [0.; 3]; continue; } } // lies still until a gust or a car
            else if low && lift < 0.6 { lift += 1.4 * b.seed; if self.rnd.next() < dt * 0.5 { b.rest = 2. + 5. * b.seed; } }
            let hold = 1. - (-(if low { 1.2 } else { 2.6 }) * dt).exp(); let flutter = (self.time * (5. + 4. * b.seed) + b.seed * 40.).sin();
            b.v[0] += (air[0] + flutter * 0.4 - b.v[0]) * hold; b.v[2] += (air[2] - flutter * 0.3 - b.v[2]) * hold; b.v[1] += (lift * 2.6 - 3.2) * dt; b.v[1] = clamp(b.v[1], -0.9 - 0.3 * flutter, 3.4); b.p = add(b.p, b.v, dt);
            if let Some(g) = land.ground(b.p[0], b.p[2], b.p[1] + 0.6) { b.floor = g.h; } if b.p[1] < b.floor + 0.012 { b.p[1] = b.floor + 0.012; b.v[1] = 0.; }
            let go = clamp(len(b.v) / 2., 0., 1.); b.turn += b.spin * go * 2.2 * dt; let t = self.time * (3. + 5. * b.seed) + b.seed * 20.; let high = clamp((b.p[1] - b.floor) * 6., 0., 1.); b.up = norm(add([0.12 * (b.seed - 0.5), 1., 0.1 * (0.5 - b.seed)], [t.sin(), 0., (t * 0.83).cos()], (0.25 + 1.6 * high) * go));
        }
    }
    /// skin: number of the material that things without a picture of their own have
    pub fn draw(&self, f: u64, skin: u32) {
        if self.all.is_empty() { return; } let d: Vec<f32> = self.all.iter().flat_map(|b| [b.p[0], b.p[1], b.p[2], b.size, b.old[0], b.old[1], b.old[2], b.turn, b.up[0], b.up[1], b.up[2], b.kind as f64 + b.seed * 0.99].map(|v| v as f32)).collect();
        #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, at: u64, skin: u32, pad: u32 } let g = gpu(); g.bind(&self.pipe); g.push(&Push { f, at: g.put(bytes(&d)).2, skin, pad: 0 }); g.d.vkCmdDraw(g.cmd(), 4, self.all.len() as u32, 0, 0);
    }
}
