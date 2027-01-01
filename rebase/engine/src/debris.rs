//! What flies off when something is hit: rubbish, newspapers, splinters, glass, leaves, sparks and their dust. Which effects those are and all of their numbers are the game's (`effects.rs`); how bits are born, fly and bounce here is what `Driver.exe` does (`docs/FORMATS.md`, "How a bit flies").
//! What a car loses in a crash: `crash.rs`. Ours: how the trail of a spark looks, and that a few effects which the game lets collide with everything meet only the ground, as all the others do.
use crate::{collision::Land, effects::{Effect, Effects}, gpu::*, math::*, pack::*, smoke::Random, spv}; use std::collections::HashMap;
/// An event of a thing that was hit, in the world. to: which way it throws; go: a speed that all of it has besides
#[derive(Clone, Debug)] pub struct Blast { pub event: u32, pub at: V3, pub to: V3, pub go: V3, /* times the file's: how many bits, how fast by themselves */ pub many: f64, pub fast: f64, /* colour instead of the file's, only for the last effect of the event */ pub tint: Option<V3>, /* not 0: the source of this one goes on */ pub owner: u64 }
impl Blast { pub fn new(event: u32, at: V3, to: V3, go: V3) -> Blast { Blast { event, at, to, go, many: 1., fast: 1., tint: None, owner: 0 } } }
/// The ground as the bits of a source know it: a plane under it, and a second one where they fly to. ridge: the two stand like a roof, not like a ditch
#[derive(Clone, Copy, Debug, Default)] struct Floor { one: Option<(V3, V3)>, two: Option<(V3, V3)>, ridge: bool }
impl Floor {
    fn under(land: &dyn Land, at: V3, go: V3) -> Floor {
        let below = |p: V3| land.ground(p[0], p[2], p[1] + 0.6).map(|g| ([p[0], g.h, p[2]], g.n)); let Some(one) = below(at) else { return Floor::default() }; let far = len(go); let there = add(at, go, if far > REACH { REACH / far } else { 1. });
        let two = below(there).filter(|t| dot(t.1, one.1) < 0.999 || dot(sub(t.0, one.0), one.1).abs() > 0.05); Floor { one: Some(one), two, ridge: two.is_some_and(|t| dot(sub(t.0, one.0), one.1) < 0.) }
    }
    /// How far above it a place is, and which way is up there
    fn height(&self, p: V3) -> Option<(f64, V3)> { let of = |q: (V3, V3)| (dot(sub(p, q.0), q.1), q.1); let a = of(self.one?); Some(match self.two.map(of) { Some(b) if (b.0 > a.0) == self.ridge => b, _ => a }) }
}
/// So far (m) the second plane may lie away
const REACH: f64 = 17.5;
/// How long the trail of a spark is, in seconds; its width and colour in `shown`: ours, near the numbers of 0x515550. In pictures of the game there are only single orange dots
const TRAIL: f64 = 0.1;
/// Which way a source points: z along the blow, y as far up as that allows (0xBA8240)
fn axes(to: V3) -> [V3; 3] { let z = norm(to); let hint = if z[1].abs() > 0.999 { [1., 0., 0.] } else { [0., 1., 0.] }; let y = norm(add(hint, z, -dot(hint, z))); [cross(y, z), y, z] }
struct Source { kind: usize, at: V3, axes: [V3; 3], /* the four speeds with the turn and the speed of the blow in them */ speed: [V3; 4], off: [V3; 4], pull: V3, t: f64, /* seconds for which it still owes bits, and how many it has made */ owes: f64, made: usize, floor: Floor, many: f64, tint: Option<V3>, owner: u64 }
struct Bit { kind: usize, p: V3, v: V3, t: f64, life: f64, size: f64, mass: f64, pull: V3, /* where between their ends all of its values are, -1 to 1 */ luck: f64, floor: Floor, touched: bool, lies: bool, tint: Option<V3> }
/// Ours: more bits than this are not drawn at once, the oldest go
const MOST: usize = 6000;
pub struct Debris { /* beyond the original: pictures of light shine */ pub shines: bool, pipe: Pipe, tex: Vec<Image>, now: Flying }
/// Everything in the air, without the graphics card
struct Flying { all: Vec<Effect>, events: HashMap<u32, Vec<usize>>, sources: Vec<Source>, bits: Vec<Bit>, rnd: Random, time: f64 }
impl Flying {
    fn new(e: &Effects) -> Flying { Flying { all: e.all.clone(), events: e.events.clone(), sources: vec![], bits: vec![], rnd: Random(0x9E3779B97F4A7C15), time: 0. } }
    fn blast(&mut self, b: &Blast, land: &dyn Land) {
        let x = axes(b.to); let turned = |v: V3| add(add(mulk(x[0], v[0]), x[1], v[1]), x[2], v[2]);
        let kinds = self.events.get(&b.event); let last = kinds.and_then(|l| l.last().copied());
        for &kind in kinds.into_iter().flatten() { let e = &self.all[kind]; let speed = e.speed.to.map(|v| add(turned(mulk(v, b.fast)), b.go, 1.)); let off = e.speed.off.map(|v| turned(mulk(v, b.fast)));
            if let Some(s) = self.sources.iter_mut().find(|s| b.owner != 0 && s.owner == b.owner && s.kind == kind) { (s.at, s.axes, s.speed, s.off, s.many, s.t, s.made) = (b.at, x, speed, off, b.many, 0., 0); continue; }
            self.sources.push(Source { many: b.many, tint: b.tint.filter(|_| last == Some(kind)), owner: b.owner, kind, at: b.at, axes: x, speed, off, pull: add(e.pull, turned(e.push), 1.), t: 0., /* the first one comes at once (0xBDA5C0) */ owes: 1. / (e.rate.to[0][0] * b.many).max(1e-3) - 1e-5, made: 0, floor: if e.bounce.is_some() { Floor::under(land, b.at, speed[0]) } else { Floor::default() } }); }
    }
    fn any(&mut self) -> f64 { self.rnd.next() * 2. - 1. }
    fn about(&mut self, [mid, off]: [f64; 2]) -> f64 { mid + off * self.any() }
    fn add(&mut self, kind: usize, p: V3, v: V3, pull: V3, floor: Floor, tint: Option<V3>) { let (life, mass, size) = { let e = &self.all[kind]; (e.life, e.mass, e.size) }; let (life, mass, size, luck) = (self.about(life).max(0.01), self.about(mass).max(0.001), self.about(size), self.any()); if size > 0. { self.bits.push(Bit { kind, p, v, t: 0., life, size, mass, pull, luck, floor, touched: false, lies: false, tint }); } }
    /// One new bit of a source (0xBE16E0, 0xBE14D0). part: how much of the source's life is over
    fn born(&mut self, s: &Source, part: f64, n: usize, of: usize) {
        let e = &self.all[s.kind]; let (place, ball, out, keys) = (e.place, e.ball, e.out, e.speed); let mut p = s.at; for k in 0..3 { p = add(p, s.axes[k], place[k] * self.any()); }
        if let Some(b) = ball { let mut c: V3 = std::array::from_fn(|k| b.at[k] + b.off[k] * if b.even && k == 1 { (n as f64 + 0.5) / of.max(1) as f64 * 2. - 1. } else { self.any() }); let z = s.axes[2]; c[1] -= z[0].atan2(z[2]); c[2] -= clamp(z[1], -1., 1.).asin(); p = add(p, [c[2].sin() * c[1].cos(), c[2].cos(), c[2].sin() * c[1].sin()], c[0]); }
        let four: [V3; 4] = std::array::from_fn(|i| std::array::from_fn(|k| s.speed[i][k] + s.off[i][k] * self.any())); let mut v = keys.between(&four, part); if let Some(o) = out { v = add(v, norm(sub(p, s.at)), self.about(o)); }
        self.add(s.kind, p, v, s.pull, s.floor, s.tint);
    }
    fn step(&mut self, dt: f64, eye: V3) { if dt <= 0. { return; } let n = (dt * 60.).ceil().max(1.); for _ in 0..n as usize { self.beat(dt / n, eye); } }
    fn beat(&mut self, dt: f64, eye: V3) {
        let mut sources = std::mem::take(&mut self.sources);
        sources.retain_mut(|s| { // 0xBE1BD0
            let e = &self.all[s.kind]; let (most, part) = ((e.most as f64 * s.many) as usize, s.t / e.lasts.max(1e-6)); let (lasts, seen, rate) = (e.lasts, e.seen, e.rate); let all = ((rate.to[0][0] * s.many * lasts) as usize + 1).min(most); let rate = rate.at(part, self.any())[0] * s.many;
            if rate > 1e-5 && len(sub(s.at, eye)) <= seen { let n = ((s.owes + dt) * rate).round_ties_even(); s.owes += dt - n / rate; for _ in 0..n as usize { if s.made < most { self.born(s, part.min(1.), s.made, all); s.made += 1; } } } s.t += dt; s.t <= lasts && s.made < most });
        self.sources = sources; self.time += dt; let t = self.time; let wind = [1.3 * t.cos() + (0.01 * t).sin(), 0.1 * ((0.003 * t).sin() + 1.), (0.008 * t).cos()]; let (all, rnd) = (&self.all, &mut self.rnd);
        self.bits.retain_mut(|b| { b.t += dt; let e = &all[b.kind]; if !b.lies { b.step(e, wind, dt, rnd); } b.t < b.life }); if self.bits.len() > MOST { self.bits.drain(..self.bits.len() - MOST); }
    }
}
impl Bit {
    /// 0xBDC4C0 and, where it meets the ground, 0xBDC990
    fn step(&mut self, e: &Effect, wind: V3, dt: f64, rnd: &mut Random) {
        let gust = [2, 1, 0].map(|k: usize| self.p[k] - self.p[k].floor()); let force: V3 = std::array::from_fn(|k| self.pull[k] * self.mass - e.drag * self.v[k] + e.wind[0] * wind[k] + e.wind[1] * gust[k]);
        self.v = add(self.v, force, dt / self.mass); self.p = add(self.p, self.v, dt); let Some(keeps) = e.bounce else { return }; let Some((h, n)) = self.floor.height(self.p) else { return }; let h = h - self.size / 2. - 0.02; if h >= 0. { self.touched = false; return; }
        let along = |v: V3| dot(norm(v), n); if self.touched && along(force) < -0.95 && along(self.v) <= -0.95 { self.lies = true; self.v = [0.; 3]; self.p = add(self.p, n, -h); return; }
        let into = dot(self.v, n); if into < 0. { let v = mulk(add(self.v, n, -2. * into), keeps); let off = 0.15 * len(v); self.v = v.map(|x| x + off * (rnd.next() * 2. - 1.)); } self.p = add(self.p, n, -h); self.touched = true;
    }
}
impl Debris {
    pub fn new(e: &Effects) -> Res<Debris> { Ok(Debris { shines: false, pipe: gpu().graphics(&Look { vs: spv!("debris.vert"), fs: spv!("debris.frag"), colours: &[HALF], cull: false, blend: true, write: false, strip: true, cover: true, ..Look::default() })?, tex: e.pics.iter().map(|d| { let i = d.rgba()?; Image::picture(i.w, i.h, &i.px, SRGB8, true) }).collect::<Res<Vec<_>>>()?, now: Flying::new(e) }) }
    pub fn clear(&mut self) { self.now.sources.clear(); self.now.bits.clear(); }
    /// A thing on the street is hit (`Props::blasts`)
    pub fn blast(&mut self, all: &[Blast], land: &dyn Land) { for b in all { self.now.blast(b, land); } }
    pub fn step(&mut self, dt: f64, eye: V3) { self.now.step(dt, eye); }
    pub fn draw(&self, eye: V3, f: u64) {
        let q = &self.now; if q.bits.is_empty() { return; } let mut order: Vec<(f64, &Bit)> = q.bits.iter().map(|b| (len(sub(b.p, eye)), b)).collect(); order.sort_by(|a, b| b.0.total_cmp(&a.0));
        #[repr(C)] #[derive(Clone, Copy)] struct One { p: [f32; 3], kind: u32, size: [f32; 2], turn: f32, /* the field now, the next one, how far on the way there */ field: [f32; 2], row: f32, next: f32, tint: [f32; 4], v: [f32; 3] }
        #[repr(C)] #[derive(Clone, Copy)] struct Kind { tex: u32, cut: [u32; 2], how: u32, shade: [f32; 2] }
        let kinds: Vec<Kind> = q.all.iter().map(|e| Kind { tex: self.tex[e.pic].tex, cut: e.cut, how: (e.axial || e.trail) as u32 | (e.lit as u32) << 1 | (e.soft as u32) << 2 | ((self.shines && e.shines) as u32) << 3, shade: shade(e.shade) }).collect(); let all: Vec<One> = order.iter().map(|(_, b)| { let e = &q.all[b.kind]; let s = b.shown(e); One { p: b.p.map(|v| v as f32), kind: b.kind as u32, size: s.size.map(|v| v as f32), turn: s.turn as f32, field: s.field.map(|v| v as f32), row: s.row as f32, next: s.next as f32, tint: s.tint.map(|v| v as f32), v: b.v.map(|v| v as f32) } }).collect();
        #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, bits: u64, kinds: u64 } let g = gpu(); g.bind(&self.pipe); g.push(&Push { f, bits: g.put(bytes(&all)).2, kinds: g.put(bytes(&kinds)).2 }); g.draw(4, all.len() as u32);
    }
}
/// How the program hands the shadow of a lit effect to its shader: range and factor of the file (0x520F60)
fn shade([range, factor]: [f64; 2]) -> [f32; 2] { [((1. - range) * 4. - 2.) as f32, (1. - factor) as f32] }
struct Shown { size: [f64; 2], turn: f64, field: [f64; 2], row: f64, next: f64, tint: [f64; 4] }
impl Bit {
    /// How it looks now, as the game's shader works it out (basicParticles.fx): one number for all that differs between bits
    fn shown(&self, e: &Effect) -> Shown {
        let (x, r) = (self.t / self.life, self.luck); let goes = !self.lies || e.restless; let [cols, rows] = e.cut.map(|n| n as f64); let start = if e.any { cols * rows * r.abs() } else { 0. }; let field = start + if goes { e.field.at(x, r)[0] } else { 0. }; let of = |f: f64| f.rem_euclid(cols).floor();
        let turn = if goes { e.turn.at(x, r)[0] } else { e.turn.off[0][0] * r } * r.signum(); let glow = if e.lit { e.glow.at(x, 0.)[0] } else { 1. }; let mut c = e.tint.at(x, r); if let Some(t) = self.tint { c[..3].copy_from_slice(&t); } let c = c.map(|v| clamp(v, 0., 1.));
        if e.trail { let far = len(self.v) * self.t.min(TRAIL); return Shown { size: [far / 2., 0.015], turn: 0., field: [0.; 2], row: 0., next: 0., tint: [1., 0.47, 0.13, 1. - x] }; }
        Shown { size: [e.wide.at(x, r)[0] * self.size, e.tall.at(x, r)[0] * self.size], turn, field: [of(field), of(field + goes as u8 as f64)], row: (r.abs() * rows).floor().min(rows - 1.), next: field.rem_euclid(1.), tint: [c[0] * glow, c[1] * glow, c[2] * glow, c[3]] }
    }
}

#[cfg(test)] mod tests { use super::*; use crate::{collision::{Solid, Surface, Wall}, effects::Keys};
    /// Flat to x = 5, from there on it falls at half a right angle
    struct Edge; impl Land for Edge { fn ground(&self, x: f64, _: f64, _: f64) -> Option<Surface> { Some(if x < 5. { Surface { h: 0., n: [0., 1., 0.], kind: 5 } } else { let k = 0.5f64.sqrt(); Surface { h: 5. - x, n: [k, k, 0.], kind: 5 } }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    fn same<const N: usize>(v: [f64; N]) -> Keys<N> { Keys { to: [v; 4], off: [[0.; N]; 4], when: [0., 0.33, 0.66, 1.] } }
    fn plain() -> Effect { Effect { name: String::new(), pic: 0, cut: [4, 2], rate: same([1000.]), lasts: 0.1, most: 768, life: [4., 0.], mass: [1., 0.], size: [0.1, 0.], place: [0.; 3], ball: None, out: None, speed: same([0., 0., 3.]), pull: [0., -9.8, 0.], push: [0.; 3], drag: 0., wind: [0.; 2], bounce: None, seen: 256., tint: same([1.; 4]), glow: same([1.]), turn: same([0.]), wide: same([1.]), tall: same([1.]), field: same([0.]), any: false, restless: false, axial: false, lit: false, shade: [1., 0.], soft: false, shines: false, trail: false } }
    fn throw(e: Effect, at: V3, to: V3, go: V3, t: f64) -> Flying { let mut f = Flying { all: vec![e], events: [(7, vec![0])].into(), sources: vec![], bits: vec![], rnd: Random(5), time: 0. }; f.blast(&Blast::new(7, at, to, go), &Edge); f.step(t, at); f }
    #[test] fn it_flies_as_thrown() {
        let f = throw(plain(), [0., 50., 0.], [0., 1., 0.], [2., 0., 0.], 0.5); assert!((100..=118).contains(&f.bits.len()), "a thousand in a second, for a tenth and the step it ends in: {}", f.bits.len()); assert!(f.sources.is_empty()); for b in &f.bits { assert!((b.v[0] - 2.).abs() < 1e-9 && (b.v[1] - 3. + 9.8 * b.t).abs() < 0.2, "{:?}", b.v); }
        let [x, y, z] = axes([0., 0., 5.]); assert_eq!((x, y, z), ([1., 0., 0.], [0., 1., 0.], [0., 0., 1.])); assert_eq!(throw(Effect { most: 30, ..plain() }, [0.; 3], [0., 1., 0.], [0.; 3], 0.3).bits.len(), 30);
        let mut f = throw(plain(), [0.; 3], [0., 1., 0.], [0.; 3], 0.); f.step(0.3, [300., 0., 0.]); assert!(f.bits.is_empty(), "nobody is there to see it"); let f = throw(Effect { drag: 1., ..plain() }, [0., 50., 0.], [1., 0., 0.], [0.; 3], 1.); assert!(f.bits.iter().all(|b| b.v[0] < 1.3 && b.v[0] > 1.), "the air slows it");
    }
    /// The pair that the card held in the running game for glass (range 1, factor 0), and the one of a lamp's glass
    #[test] fn shade_as_on_the_card() { assert_eq!(shade([1., 0.]), [-2., 1.]); let [x, y] = shade([0.8, 0.2]); assert!((x + 1.2).abs() < 1e-6 && (y - 0.8).abs() < 1e-6); }
    /// The scale of a blow holds for how many and for the most of them; the last effect takes the colour; a scrape that goes on stays one source
    #[test] fn a_blow_has_its_scale() {
        let mut f = throw(plain(), [0., 50., 0.], [0., 1., 0.], [0.; 3], 0.); f.all.push(plain()); f.events.insert(8, vec![0, 1]); f.sources.clear(); let b = Blast { many: 0.067, tint: Some([0.5; 3]), fast: 2., ..Blast::new(8, [0., 50., 0.], [0., 1., 0.], [0.; 3]) }; f.blast(&b, &Edge); f.step(0.05, [0., 50., 0.]);
        let of = |k: usize| f.bits.iter().filter(|b| b.kind == k).collect::<Vec<_>>(); assert!((3..=6).contains(&of(0).len()), "{}", of(0).len()); assert!(of(0).iter().all(|b| b.tint.is_none() && b.v[1] > 5.4) && of(1).iter().all(|b| b.tint == Some([0.5; 3])));
        let mut f = throw(Effect { rate: same([100.]), ..plain() }, [0., 50., 0.], [0., 1., 0.], [0.; 3], 0.); f.sources.clear(); for i in 0..240 { f.blast(&Blast { owner: 3, ..Blast::new(7, [0., 50., i as f64 / 100.], [0., 1., 0.], [0.; 3]) }, &Edge); assert_eq!(f.sources.len(), 1); f.step(1. / 240., [0., 50., 0.]); } assert!((95..=105).contains(&f.bits.len()), "{}", f.bits.len());
    }
    #[test] fn it_bounces_and_lies() {
        let f = throw(Effect { bounce: Some(0.3), ..plain() }, [0., 1., 0.], [0., 1., 0.], [0.; 3], 3.5); assert!(f.bits.iter().filter(|b| b.lies).count() > 50, "most lie"); for b in &f.bits { assert!(b.p[1] > 0.06 && b.p[1] < 0.3, "{:?}", b.p); }
        let floor = Floor::under(&Edge, [2., 0.5, 0.], [8., 0., 0.]); assert!(floor.ridge); let h = |x: f64, y: f64| floor.height([x, y, 0.]).unwrap(); assert!((h(0., 1.).0 - 1.).abs() < 1e-9 && (h(10., -5.).0).abs() < 1e-9 && h(10., -5.).1[0] > 0.7);
    }
    /// Every event of the street with the game's own numbers, at 50 km/h: nothing is lost, flies off or stays forever. Needs the game
    #[test] fn the_games_own() {
        let Ok(g) = crate::data::need_game() else { return }; let shots = crate::map::shots(&g).unwrap(); let e = Effects::read(&std::fs::read(g.join("media/SfxParticles.fchunk")).unwrap(), &shots.values().flat_map(|l| l.iter().map(|s| s.event)).chain([crate::effects::BITS, crate::effects::SPARKS]).collect()).unwrap(); let mut f = Flying::new(&e); let mut all: Vec<u32> = e.events.keys().copied().filter(|n| *n != 0x99618321).collect(); /* without the hydrant, which runs for 20 s */ all.sort();
        for n in all { f.blast(&Blast::new(n, [0., 0.6, 0.], [0., 1., 0.], [7., 0., 0.]), &Edge); let (mut most, mut high, mut far, mut s) = (0, 0f64, 0f64, 0); while !(f.sources.is_empty() && f.bits.is_empty()) { f.step(1. / 60., [0.; 3]); most = most.max(f.bits.len()); for b in &f.bits { assert!(b.p.iter().chain(&b.v).all(|x| x.is_finite())); high = high.max(b.p[1]); far = far.max(b.p[0].hypot(b.p[2])); } s += 1; assert!(s < 60 * 30, "{n:x} never ends"); }
            println!("{n:08x} {:3} bits, {high:5.1} m high, {far:5.1} m far, {:4.1} s: {}", most, s as f64 / 60., e.events[&n].iter().map(|k| e.all[*k].name.as_str()).collect::<Vec<_>>().join(", ")); assert!(most > 0 && far < 400., "{n:x}"); }
    }
}
