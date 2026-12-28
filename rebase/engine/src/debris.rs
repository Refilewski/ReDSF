//! What flies off when something is hit: bits of metal and wood, splinters of glass, newspapers, rubbish. Pictures, sizes, lives, weights and colours are the game's own, from its effects in `Media/SfxParticles.fchunk` (`docs/FORMATS.md`, "Effects").
//! Ours: how many of them, which material gets which effect, and that they bounce once on the ground.
use crate::{gpu::*, math::*, pack::*, smoke::Random, spv}; use std::collections::VecDeque;
/// An effect: its picture by number, columns and rows of it (a row is one thing that turns over, or, still, every field another thing), life, half its size, pull in m/s², spread of the speed, colour, seconds for one turn
struct Kind { pic: u64, cut: (u32, u32), still: bool, life: [f64; 2], size: [f64; 2], pull: f64, wide: V3, colour: V3, turn: f64 }
const METAL: usize = 0; const WOOD: usize = 1; const GLASS: usize = 2; const PAPER: usize = 3; const RUBBISH: usize = 4; const LAMP: usize = 5; const GLINT: usize = 6;
const SHARDS: u64 = 0x24EEB69AB01D1200; const SPLINTERS: u64 = 0x2A7ADB892F70F490;
const KINDS: [Kind; 7] = [
    /* Collision_Car_Shrapnel, Collision_Bin_Sharpnel_Frags */ Kind { pic: SHARDS, cut: (16, 4), still: false, life: [2., 1.], size: [0.06, 0.03], pull: 9.8, wide: [5., 5., 4.], colour: [0.302; 3], turn: 0.5 },
    /* wood_frags */ Kind { pic: SHARDS, cut: (16, 4), still: false, life: [1.6, 0.8], size: [0.09, 0.04], pull: 9.8, wide: [4., 4., 4.], colour: [0.32, 0.247, 0.18], turn: 0.7 },
    /* propglass_Shard */ Kind { pic: SPLINTERS, cut: (8, 1), still: true, life: [5., 0.5], size: [0.05, 0.03], pull: 10., wide: [4., 4., 4.], colour: [0.55, 0.62, 0.62], turn: 0. },
    /* Collision_NewsPaper_Frags */ Kind { pic: 0x268ADC9938721200, cut: (32, 1), still: false, life: [2.4, 1.], size: [0.3, 0.1], pull: 6., wide: [4., 4., 4.], colour: [1.; 3], turn: 1.2 },
    /* Collision_Bin_Rubbish_Frags */ Kind { pic: 0x29F8FA470DA8F8C0, cut: (4, 2), still: true, life: [4., 0.], size: [0.1, 0.04], pull: 15., wide: [6., 6., 6.], colour: [1.; 3], turn: 0. },
    /* headlight_glass */ Kind { pic: SPLINTERS, cut: (8, 1), still: true, life: [1.5, 0.5], size: [0.02, 0.01], pull: 10., wide: [2., 2., 2.], colour: [0.9, 0.95, 0.9], turn: 0. },
    /* propglass_Sparkle */ Kind { pic: 0x29E114296FA8F800, cut: (1, 1), still: true, life: [0.7, 0.6], size: [0.02, 0.018], pull: 10., wide: [2., 2., 2.], colour: [1.; 3], turn: 0. },
];
/// The pictures out of the file of the effects, in the order of `KINDS`
pub fn pictures(file: &[u8]) -> Res<Vec<Dds>> { KINDS.iter().map(|k| { let d = Dds::after(file, find(file, &k.pic.to_le_bytes(), 0).ok_or("no picture of an effect")?)?; if (d.w() as u32) < k.cut.0 * 8 { return Err("the picture of an effect has an unknown size".into()); } Ok(d) }).collect() }

struct Bit { kind: usize, p: V3, v: V3, t: f64, life: f64, size: f64, turn: f64, spin: f64, field: u32, floor: f64 }
const MOST: usize = 700;
pub struct Debris { pipe: Pipe, tex: Vec<Image>, all: VecDeque<Bit>, rnd: Random }
impl Debris {
    pub fn new(all: &[Dds]) -> Res<Debris> { Ok(Debris { pipe: gpu().graphics(&Look { vs: spv!("debris.vert"), fs: spv!("debris.frag"), colours: &[HALF], cull: false, blend: true, write: false, strip: true, cover: true, ..Look::default() })?, tex: all.iter().map(|d| { let i = d.rgba()?; Image::picture(i.w, i.h, &i.px, SRGB8, true) }).collect::<Res<Vec<_>>>()?, all: VecDeque::new(), rnd: Random(0x9E3779B97F4A7C15) }) }
    pub fn clear(&mut self) { self.all.clear(); }
    fn burst(&mut self, kind: usize, n: usize, at: V3, along: V3, floor: f64) {
        let k = &KINDS[kind]; let r = &mut self.rnd; for _ in 0..n {
            if self.all.len() >= MOST { self.all.pop_front(); } let mut w = |a: f64| (r.next() - 0.5) * 2. * a; let go = 0.55 + w(0.3); let v = add([w(k.wide[0]), k.wide[1] * 0.45 + w(k.wide[1] * 0.55), w(k.wide[2])], along, go); let p = add(at, [w(0.35), w(0.3), w(0.35)], 1.);
            let (life, size, turn, spin) = (k.life[0] + w(k.life[1]), k.size[0] + w(k.size[1]), w(3.14), w(5.)); let field = (r.next() * (k.cut.0 * k.cut.1) as f64) as u32; self.all.push_back(Bit { kind, p: [p[0], p[1].max(floor + 0.05), p[2]], v, t: 0., life: life.max(0.1), size: size.max(0.008), turn, spin, field, floor });
        }
    }
    /// A thing on the street is hit. what: its material (`Spot::kind`); how: the push in N s; along: the speed of the car
    pub fn prop(&mut self, what: u8, how: f64, at: V3, along: V3, floor: f64) {
        let much = clamp(how / 5000., 0.35, 1.6); let mut go = |k: usize, n: f64| self.burst(k, (n * much).ceil() as usize, at, along, floor);
        match what { 18 | 44 => { go(GLASS, 60.); go(GLINT, 25.); go(METAL, 8.); } 6 | 39 | 40 | 45 | 46 => go(WOOD, 22.), 20 => { go(PAPER, 8.); go(WOOD, 6.); } 33 | 34 => { go(PAPER, 16.); go(METAL, 8.); } 41..=43 | 52 | 53 => { go(RUBBISH, 7.); go(METAL, 5.); } 11 | 13 | 14 | 31..=38 | 51 | 54 => go(METAL, 14.), _ => go(METAL, 6.) }
    }
    /// The car hits a wall or another car
    pub fn crash(&mut self, how: f64, at: V3, along: V3, floor: f64) { if how < 1800. { return; } let much = (how / 6000.).min(1.8); self.burst(METAL, (5. * much).ceil() as usize, at, along, floor); if how > 5000. { self.burst(LAMP, (22. * much) as usize, at, along, floor); } }
    pub fn step(&mut self, dt: f64) {
        for q in &mut self.all { q.t += dt; let k = &KINDS[q.kind]; if q.p[1] <= q.floor + 0.02 && q.v[1] <= 0. { let slow = (-5. * dt).exp(); q.v = [q.v[0] * slow, 0., q.v[2] * slow]; q.spin *= slow; } else { q.v[1] -= k.pull * dt; let air = (-if q.kind == PAPER { 1.6 } else { 0.35 } * dt).exp(); q.v = mulk(q.v, air); }
            q.p = add(q.p, q.v, dt); q.turn += q.spin * dt; if q.p[1] < q.floor + 0.02 { q.p[1] = q.floor + 0.02; q.v[1] = if q.v[1] < -1.5 { -q.v[1] * 0.3 } else { 0. }; } }
        self.all.retain(|q| q.t < q.life);
    }
    pub fn draw(&self, eye: V3, f: u64) {
        if self.all.is_empty() { return; } let g = gpu(); g.bind(&self.pipe);
        for (i, k) in KINDS.iter().enumerate() {
            let d: Vec<f32> = self.all.iter().filter(|q| q.kind == i && len(sub(q.p, eye)) < 90.).flat_map(|q| {
                let still = q.v[1] == 0. && q.p[1] <= q.floor + 0.03; let field = if k.still { q.field } else { let (c, n) = (k.cut.0, (q.t / k.turn * k.cut.0 as f64) as u32); q.field / c * c + (q.field % c + if still { 0 } else { n }) % c }; let x = q.t / q.life;
                [q.p[0], q.p[1], q.p[2], q.size, q.turn, field as f64, k.colour[0], k.colour[1], k.colour[2], (1. - (x - 0.8).max(0.) * 5.).min(1.)].map(|v| v as f32) }).collect(); if d.is_empty() { continue; }
            #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, at: u64, tex: u32, cols: u32, rows: u32, glow: u32 } g.push(&Push { f, at: g.put(bytes(&d)).2, tex: self.tex[i].tex, cols: k.cut.0, rows: k.cut.1, glow: (i == GLINT) as u32 }); g.draw(4, d.len() as u32 / 10);
        }
    }
}
