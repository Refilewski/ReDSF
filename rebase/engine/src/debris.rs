//! What flies off when something is hit: bits of metal and wood, splinters of glass, newspapers, rubbish, leaves, water, sparks and their dust. All of it is the game's: its effects in `Media/SfxParticles.fchunk`, the events there that name several of them, and the table that gives each thing of the street its events (`map.rs`, `Shot`; `docs/FORMATS.md`, "Effects" and "What is thrown when a thing is hit").
//! A guess: which effects shine instead of covering what is behind them (`SHINES`), how the angles of `ball` are meant, and that a thing that comes to rest stops turning over.
//! Ours: how many bits a car loses when it hits a wall or another car.
use crate::{gpu::*, map::Shot, math::*, pack::*, smoke::Random, spv}; use std::collections::{HashMap, HashSet, VecDeque};
type Four = [f64; 4];
/// A value that changes over the life of a bit: four places, when they are reached (0 to 1)
#[derive(Clone, Copy, Debug)] struct Way { to: Four, when: Four }
impl Way { fn at(&self, x: f64) -> f64 { for i in 1..4 { if x < self.when[i] { let (a, b) = (self.when[i - 1], self.when[i]); return if b > a { mix(self.to[i - 1], self.to[i], clamp((x - a) / (b - a), 0., 1.)) } else { self.to[i] }; } } self.to[3] } }
/// An effect. Two numbers side by side are a middle and how far it may be off
#[derive(Clone, Debug)] pub struct Kind {
    #[cfg(test)] name: String, pic: usize, /* columns and rows of the picture */ cut: (u32, u32), glow: bool, /* a streak that points where it flies */ axial: bool,
    /* so many a second, for so many seconds, at most */ many: (f64, f64, f64), life: [f64; 2], size: [f64; 2], pull: V3, speed: [V3; 2], place: [V3; 2], /* out of one point instead: angles around and up, speed */ ball: Option<[[f64; 3]; 2]>,
    turn: [Way; 2], field: [Way; 2], any: bool, wide: [Way; 2], tint: [Way; 4], pale: f64, /* how much of its speed it keeps when it bounces; None: it falls through the ground */ bounce: Option<f64>, awake: bool,
}
/// The effects that are needed, which of them belong to an event, their pictures, and the two a car loses in a crash
pub struct Effects { kinds: Vec<Kind>, events: HashMap<u32, Vec<usize>>, pics: Vec<Dds>, own: [usize; 2] }
const NAME: [u8; 8] = [0x4F, 0x46, 0xA0, 0xD1, 0x15, 0, 0, 0]; /* two of them are called EParticle_Event */ const EVENT: &[u8] = b"EParticle";
/// Pictures of light: a star, a spark, a streak, a flash
const SHINES: [u64; 4] = [0x29E114296FA8F800, 0x2972C74521771200, 0x2976A4492A771200, 0x2973015127771200];
/// The water of a hydrant (`smoke.rs` and `props.rs` have it)
const HYDRANT: u32 = 0x99618321;
impl Effects {
    /// wanted: the numbers of the events that things of the street have
    pub fn read(file: &[u8], wanted: &HashSet<u32>) -> Res<Effects> {
        // every effect: its number stands right before its name, the rest are records {key, length, value}
        let mut at = 0; let mut all: HashMap<u64, (String, HashMap<u32, &[u8]>)> = HashMap::new(); let mut first: HashMap<String, u64> = HashMap::new();
        while let Some(o) = find(file, &NAME, at) {
            if o < 8 { break; } let id = u64_(file, o - 8); let name = text(&file[o + 8..o + 29]); at = o + 29; let mut has = HashMap::new();
            while at + 8 <= file.len() { let (key, n) = (u32_(file, at), u32_(file, at + 4) as usize); if key == 0xD1A0464F || n == 0 || n > 0x100 || at + 8 + n > file.len() { break; } has.insert(key, &file[at + 8..at + 8 + n]); at += 8 + n; }
            first.entry(name.clone()).or_insert(id); all.insert(id, (name, has));
        }
        // the events: how many effects, the event's number, 16 bytes for each, and only then the name
        let mut events: HashMap<u32, Vec<u64>> = HashMap::new(); at = 0;
        while let Some(o) = find(file, EVENT, at) {
            at = o + EVENT.len(); let Some((id, l)) = (1..20).filter(|n| o >= 16 * n + 8 && u32_(file, o - 16 * n - 8) as usize == *n).find_map(|n| { let h = o - 16 * n - 8; let l: Vec<u64> = (0..n).map(|k| u64_(file, h + 8 + 16 * k)).collect(); l.iter().all(|i| all.contains_key(i)).then(|| (u32_(file, h + 4), l)) }) else { continue };
            if wanted.contains(&id) && id != HYDRANT { events.insert(id, l); }
        }
        let (mut kinds, mut pics, mut have, mut sheets, mut cuts) = (vec![], vec![], HashMap::new(), HashMap::new(), HashMap::new());
        let mut take = |id: u64| -> Res<usize> {
            if let Some(&k) = have.get(&id) { return Ok(k); } let (_name, has) = &all[&id]; let v = |key: u32| has.get(&key).filter(|b| b.len() % 4 == 0).map(|b| b.chunks_exact(4).map(|q| f32_(q, 0) as f64).collect::<Vec<_>>());
            let one = |key: u32, or: f64| v(key).and_then(|v| v.first().copied()).filter(|x| x.is_finite()).unwrap_or(or); let on = |key: u32| has.get(&key).is_some_and(|b| b.iter().any(|x| *x != 0)); let three = |key: u32| v(key).filter(|v| v.len() >= 3).map_or([0.; 3], |v| [v[0], v[1], v[2]]);
            let four = |key: u32, k: usize, step: usize, or: f64| -> Four { v(key).filter(|v| v.len() > k + 3 * step).map_or([or; 4], |v| std::array::from_fn(|i| v[k + i * step])) }; let way = |key: u32, when: u32, k: usize, step: usize, or: f64| Way { to: four(key, k, step, or), when: v(when).filter(|v| v.len() >= 4).map_or([0., 1., 1., 1.], |v| [v[0], v[1], v[2], v[3]]) };
            let uid = |key: u32| has.get(&key).filter(|b| b.len() == 8).map(|b| u64_(b, 0)).ok_or("an effect without a picture"); let sheet = uid(0x9F43D599)?; let stuff = uid(0xD40D63C0)?;
            let pic = match sheets.get(&sheet) { Some(p) => *p, None => { let mut o = 0; let d = loop { let i = find(file, &sheet.to_le_bytes(), o).ok_or("no picture of an effect")?; if find(&file[i..(i + 64).min(file.len())], b"DDS ", 0).is_some() { break Dds::after(file, i)?; } o = i + 8; }; pics.push(d); sheets.insert(sheet, pics.len() - 1); pics.len() - 1 } };
            let cut = match cuts.get(&stuff) { Some(c) => *c, None => { let mut o = 0; let c = loop { let i = find(file, &stuff.to_le_bytes(), o).ok_or("no material of an effect")?; let near = &file[i..(i + 0x1000).min(file.len())]; if find(&near[..near.len().min(200)], b"Material Header", 0).is_some() { let n = |w: &[u8]| find(near, w, 0).filter(|a| a + 36 <= near.len()).map(|a| f32_(near, a + 32)).filter(|n| (1. ..=64.).contains(n)).map_or(1, |n| n as u32); break (n(b"g_numFramesX"), n(b"g_numFramesY")); } o = i + 8; }; cuts.insert(stuff, c); c } };
            let ball = on(0xAE77ECC6).then(|| { let (a, b) = (three(0x8A1AE4D3), three(0x9DDF7A45)); [[a[1], a[2], one(0x2C8802B1, 0.)], [b[1], b[2], one(0xC0A893D0, 0.)]] });
            kinds.push(Kind { #[cfg(test)] name: _name.clone(), pic, cut, glow: SHINES.contains(&sheet), axial: on(0x5EA2A71E), many: (one(0x8D594B8F, 0.), one(0xBDAAB647, 0.1).max(0.), has.get(&0x956BB1FA).filter(|b| b.len() == 4).map_or(1000., |b| u32_(b, 0) as f64)), life: [one(0x0A73172B, 1.), one(0x7ADABBFE, 0.)], size: [one(0x38B47E33, 0.1), one(0x1CA65DBC, 0.)], pull: three(0x22295116), speed: [three(0xC9EE6D46), three(0x76611667)], place: [[0.; 3], three(0x4F444454)], ball,
                turn: [way(0xB3A1B867, 0x476E38F7, 0, 1, 0.), way(0xF72A189A, 0x476E38F7, 0, 1, 0.)], field: [way(0x95563A1D, 0x28AD4566, 0, 1, 0.), way(0x93259D1C, 0x28AD4566, 0, 1, 0.)], any: on(0x6A65ADA0) || !has.contains_key(&0x95563A1D), wide: [way(0x13B6690B, 0x69800835, 0, 1, 1.), way(0x64B1599D, 0x54E02185, 0, 1, 1.)],
                tint: [0, 1, 2, 3].map(|k| way(0x5F8B400B, 0x4B9E305F, k, 4, 1.)), pale: v(0x6CECD55E).map_or(0., |v| v[0].min(0.3)), bounce: on(0xFB571F44).then(|| one(0x80D05041, 0.3).clamp(0., 0.6)), awake: on(0xDD118AAA) });
            have.insert(id, kinds.len() - 1); Ok(kinds.len() - 1)
        };
        let mut out = HashMap::new(); for (e, l) in &events { out.insert(*e, l.iter().map(|i| take(*i)).collect::<Res<Vec<_>>>()?); }
        let mut own = [0; 2]; for (o, n) in own.iter_mut().zip(["Collision_Car_Shrapn", "headlight_glass"]) { *o = take(*first.get(n).ok_or_else(|| format!("no effect {n}"))?)?; }
        Ok(Effects { kinds, events: out, pics, own })
    }
}

struct Bit { kind: usize, p: V3, v: V3, /* below 0: it is still to come */ t: f64, life: f64, size: f64, /* where between its two ends each of its values is, -1 to 1 */ off: [f64; 3], start: f64, floor: f64, /* since when it lies still, 0 to 1 of its life */ lies: Option<f64> }
const MOST: usize = 5000; const FAR: f64 = 200.;
pub struct Debris { pipe: Pipe, tex: Vec<Image>, all: VecDeque<Bit>, rnd: Random, kinds: Vec<Kind>, events: HashMap<u32, Vec<usize>>, own: [usize; 2] }
impl Debris {
    pub fn new(e: &Effects) -> Res<Debris> { Ok(Debris { pipe: gpu().graphics(&Look { vs: spv!("debris.vert"), fs: spv!("debris.frag"), colours: &[HALF], cull: false, blend: true, write: false, strip: true, cover: true, ..Look::default() })?, tex: e.pics.iter().map(|d| { let i = d.rgba()?; Image::picture(i.w, i.h, &i.px, SRGB8, true) }).collect::<Res<Vec<_>>>()?, all: VecDeque::new(), rnd: Random(0x9E3779B97F4A7C15), kinds: e.kinds.clone(), events: e.events.clone(), own: e.own }) }
    pub fn clear(&mut self) { self.all.clear(); }
    fn bit(&mut self, kind: usize, p: V3, v: V3, after: f64, floor: f64) {
        if self.all.len() >= MOST { self.all.pop_front(); } let k = &self.kinds[kind]; let r = &mut self.rnd; let mut w = |a: [f64; 2]| a[0] + (r.next() - 0.5) * 2. * a[1]; let (life, size) = (w(k.life).max(0.03), w(k.size).max(k.size[0] * 0.1)); let off = [0; 3].map(|_| w([0., 1.]));
        let start = if k.any { (r.next() * (k.cut.0 * k.cut.1) as f64).floor() } else { 0. }; self.all.push_back(Bit { kind, p, v, t: -after, life, size, off, start, floor, lies: None });
    }
    /// A thing on the street is hit: everything its events have, from the places and into the directions the game gives them (`Props::thrown`)
    pub fn thrown(&mut self, all: &[(Shot, V3, [V3; 3])], floor: f64) {
        for (s, at, x) in all { let Some(l) = self.events.get(&s.event).cloned() else { continue }; for i in l {
            let k = self.kinds[i].clone(); let n = (k.many.0 * k.many.1).max(1.).min(k.many.2) as usize; let turned = |v: V3| add(add(mulk(x[0], v[0]), x[1], v[1]), x[2], v[2]);
            for q in 0..n {
                let r = &mut self.rnd; let mut w = |a: f64, b: f64| a + (r.next() - 0.5) * 2. * b; let p: V3 = std::array::from_fn(|c| w(k.place[0][c], k.place[1][c]));
                let v = match &k.ball { Some([a, b]) => { let (round, up, fast) = (w(a[0], b[0]), w(a[1], b[1]), w(a[2], b[2])); [fast * up.cos() * round.sin(), fast * up.sin(), fast * up.cos() * round.cos()] } None => std::array::from_fn(|c| w(k.speed[0][c], k.speed[1][c])) };
                let p = add(*at, turned(p), 1.); let p = if k.bounce.is_some() { [p[0], p[1].max(floor + 0.05), p[2]] } else { p }; self.bit(i, p, turned(v), q as f64 / n as f64 * k.many.1, floor);
            }
        } }
    }
    fn burst(&mut self, kind: usize, n: usize, wide: V3, at: V3, along: V3, floor: f64) {
        for _ in 0..n { let r = &mut self.rnd; let mut w = |a: f64| (r.next() - 0.5) * 2. * a; let go = 0.55 + w(0.3); let v = add([w(wide[0]), wide[1] * 0.45 + w(wide[1] * 0.55), w(wide[2])], along, go); let p = add(at, [w(0.35), w(0.3), w(0.35)], 1.); self.bit(kind, [p[0], p[1].max(floor + 0.05), p[2]], v, 0., floor); }
    }
    /// The car hits a wall or another car
    pub fn crash(&mut self, how: f64, at: V3, along: V3, floor: f64) { if how < 1800. { return; } let much = (how / 6000.).min(1.8); self.burst(self.own[0], (5. * much).ceil() as usize, [5., 5., 4.], at, along, floor); if how > 5000. { self.burst(self.own[1], (22. * much) as usize, [2.; 3], at, along, floor); } }
    pub fn step(&mut self, dt: f64) {
        for q in &mut self.all {
            q.t += dt; if q.t < 0. { continue; } let k = &self.kinds[q.kind]; let on = k.bounce.is_some() && q.p[1] <= q.floor + 0.02; if on && q.v[1] <= 0. { let slow = (-5. * dt).exp(); q.v = [q.v[0] * slow, 0., q.v[2] * slow]; if q.lies.is_none() { q.lies = Some(q.t / q.life); } } else { q.v = add(q.v, k.pull, dt); }
            q.p = add(q.p, q.v, dt); if let Some(b) = k.bounce { if q.p[1] < q.floor + 0.02 { q.p[1] = q.floor + 0.02; q.v[1] = if q.v[1] < -1.5 { -q.v[1] * b } else { 0. }; } }
        }
        self.all.retain(|q| q.t < q.life);
    }
    pub fn draw(&self, eye: V3, f: u64) {
        if self.all.is_empty() { return; } let g = gpu(); g.bind(&self.pipe); let mut of: Vec<Vec<f32>> = vec![vec![]; self.kinds.len()];
        for q in self.all.iter().filter(|q| q.t >= 0. && len(sub(q.p, eye)) < FAR) {
            let k = &self.kinds[q.kind]; let x = q.t / q.life; let still = if k.awake { x } else { q.lies.unwrap_or(x).min(x) }; let n = (k.cut.0 * k.cut.1) as f64; let field = (q.start + k.field[0].at(still) + q.off[0] * k.field[1].at(still)).floor().rem_euclid(n); let turn = k.turn[0].at(still) + q.off[1] * k.turn[1].at(still); let pale = q.off[2] * k.pale; let c = [0, 1, 2].map(|i| (k.tint[i].at(x) + pale).max(0.));
            of[q.kind].extend([q.p[0], q.p[1], q.p[2], q.size * k.wide[0].at(x), q.size * k.wide[1].at(x), turn, field, c[0], c[1], c[2], k.tint[3].at(x), q.v[0], q.v[1], q.v[2]].map(|v| v as f32));
        }
        // what covers comes first, what shines over it
        for glow in [false, true] { for (k, d) in self.kinds.iter().zip(&of).filter(|(k, d)| k.glow == glow && !d.is_empty()) {
            #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, at: u64, tex: u32, cols: u32, rows: u32, glow: u32, axial: u32 } g.push(&Push { f, at: g.put(bytes(d)).2, tex: self.tex[k.pic].tex, cols: k.cut.0, rows: k.cut.1, glow: glow as u32, axial: k.axial as u32 }); g.draw(4, d.len() as u32 / 14);
        } }
    }
}

#[cfg(test)] mod tests { use super::*;
    /// Everything the things of the street throw is there, with its pictures, and has sensible numbers. Needs the game
    #[test] fn every_event_of_the_street_has_its_effects() {
        let Ok(g) = crate::data::need_game() else { return }; let wanted = crate::map::events(&g).unwrap(); let e = Effects::read(&std::fs::read(g.join("media/SfxParticles.fchunk")).unwrap(), &wanted).unwrap(); println!("{} events, {} effects, {} pictures", e.events.len(), e.kinds.len(), e.pics.len());
        let gone: Vec<_> = wanted.iter().filter(|w| !e.events.contains_key(w) && **w != HYDRANT).map(|w| format!("{w:x}")).collect(); assert!(gone.is_empty(), "{gone:?}"); let of = |n: u32| e.events[&n].iter().map(|k| e.kinds[*k].name.as_str()).collect::<Vec<_>>();
        assert_eq!(of(0xC038C1E0).len(), 4, "wood"); assert!(of(0xC038C1E0).contains(&"wood_frags") && of(0x23251D42).contains(&"Collision_Bin_Rubbis") && of(0x78A81617).contains(&"propglass"));
        for k in &e.kinds { let d = &e.pics[k.pic]; println!("{k:?}"); assert!(k.life[0] > 0. && k.life[0] < 20. && k.size[0] > 0. && k.size[0] < 10. && d.w() as u32 >= k.cut.0 && k.many.0 >= 0., "{}", k.name); }
        let w = Way { to: [0., 10., 20., 20.], when: [0., 0.5, 1., 1.] }; assert_eq!([0., 0.25, 0.5, 0.75, 1.].map(|x| w.at(x)), [0., 5., 10., 15., 20.]);
    }
}
