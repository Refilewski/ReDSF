//! The eye the player looks through in Shift: rings of light around the picture that bend it, brighten it and split into streaks. Meshes and pictures are the game's (media/SfxMisc.fchunk, "zap_flare"), so are the numbers of the rings
//! (0x5E21A0), how they move (0x5E35A0), where they are drawn (0x5E3D30), and what the two programs of theirs do with the picture ("soapBubble", with and without distortion). How they turn and change was recorded in the running game on 2026-12-30; ours: the last height is reached like the others.
use crate::{gpu::*, math::clamp, spv, pack::{f32_, guarded, root, u16_, u32_, u64_, Dds, Pack, Res}};
use std::{collections::HashMap, path::Path};

/// scale, brightness, how fast it turns [rad/s], how fast its picture runs across and along [1/s]
type State = [f64; 5];
/// follow: how fast it gives way to the steering; pulse: how it swells once while the height changes: from which part of the way on, how fast [1/s], how much larger and how much brighter; both: also on the way down
struct Ring { model: u64, bends: Option<Bend>, follow: f64, pulse: [f64; 4], both: bool, /* at the heights of shift::LEVELS, and in a car */ at: [State; 4], car: State }
/// numbers of the material: how far the picture is bent, how bright it is, the ring's own colours, the sparks; how often the bumps and the sparks repeat; how fast both run
struct Bend { by: [f32; 4], often: [f32; 4], run: [f64; 4] }
const fn id(b: [u8; 8]) -> u64 { u64::from_le_bytes(b) }
const RINGS: [Ring; 5] = [
    Ring { model: id([0x00, 0x1f, 0xcf, 0x3e, 0x3b, 0xbb, 0xdc, 0x2c]), bends: Some(Bend { by: [0.05, 1.5, 1.25, 4.], often: [2., 2., 3., 3.], run: [1., 1., 1.75, 0.5] }), follow: 0.08, pulse: [0.5, 1., 0., 0.], both: false, at: [[0.95, 1., 0.1, 0., 0.], [1.05, 1., 0., 0., 0.], [1.125, 0.7, 0., 0., 0.], [1.22, 0.5, 0., 0., 0.]], car: [2., 0., 0., 0., 0.] },
    Ring { model: id([0x00, 0x1f, 0xcf, 0xb0, 0x9f, 0xe8, 0x02, 0x2d]), bends: None, follow: 0.1, pulse: [0.5, 1.125, 0.075, 0.], both: false, at: [[1., 2., 0., 0.35, 0.], [1.1, 1.5, 0., 0.35, 0.], [1.25, 1., 0., 0.3, 0.], [1.5, 0.5, 0., 0.2, 0.]], car: [2.5, 0., 0., 0., 0.] },
    Ring { model: id([0x00, 0x1f, 0xcf, 0xe7, 0x30, 0xe9, 0x02, 0x2d]), bends: Some(Bend { by: [0.05, 1., 1.25, 10.], often: [1.; 4], run: [0.; 4] }), follow: 0.05, pulse: [0.5, 1.125, 0.05, 0.], both: true, at: [[2., 0.6, 0.1, 0., 0.], [2.5, 0.4, -0.1, 0., 0.], [3., 0.25, -0.3, 0., 0.], [4., 0.125, -0.5, 0., 0.]], car: [4., 0., 0.1, 0., 0.] },
    Ring { model: id([0x30, 0x1f, 0xcf, 0xd3, 0xbb, 0xab, 0x26, 0x2d]), bends: None, follow: 0., pulse: [0.5, 1., 0., 0.], both: false, at: [[0.5, 0., 0., 0., 0.], [1.5, 0., 0., 0., 0.], [1.55, 0.25, 0., -0.2, 0.], [1.35, 2., 0., -0.3, 0.]], car: [2., 0., 0., 0., 0.] },
    Ring { model: id([0x50, 0x1f, 0xcf, 0x54, 0xbb, 0x9b, 0x36, 0x2d]), bends: None, follow: 0., pulse: [0., 0.92, 7., 1.], both: true, at: [[0.1, 0., 5., 0., 0.]; 4], car: [0.1, 0., 5., 0., 0.] },
];
/// One unit of a mesh in half heights of the picture; how far a ring gives way at full steering; how long a change of the height takes [s]
/// While a car is meant, a piece in the lower right corner is taken out of two of the rings, so that the car on its card is seen (0x5E3340, 0x5E3D30: a mesh 1.035 times as large as the picture, with this picture in its alpha); the sparks give way to 0.9 besides. In 0.35 s
const HOLE: u64 = id([0x90, 0x1f, 0xcf, 0x1d, 0x66, 0xae, 0x58, 0x2d]); const HOLED: [usize; 2] = [0, 2]; const OPENS: f64 = 1. / 0.35;
const UNIT: f64 = 0.32; const GIVE: f64 = 0.1; /* into and out of a car [s] (0x5E3380) */ const LONG: f64 = 0.25; /* between the heights it goes as the camera's height does (0x5E35A0; `CLIMB` and `EYE` in shift.rs): 120 times a second these parts of what is left, the second after the first */ const EASE: [f64; 2] = [10. / 120., 0.05];

/// What the file has: for each ring the corners (place x, z; place in the picture; colour) and its pictures: colours, bumps, sparks
pub struct Eye { rings: Vec<(Vec<f32>, [Option<usize>; 3])>, pictures: Vec<Dds>, hole: usize }
impl Eye {
    pub fn read(game: &Path) -> Res<Eye> { guarded("the rings of Shift", || Eye::open(game)) }
    fn open(game: &Path) -> Res<Eye> {
        let s = Pack::open(&game.join("media/SfxMisc.fchunk"))?; let (mut pictures, mut subs, mut vertices, mut indices, mut paints, mut models) = (HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new(), vec![]);
        for e in root(&s)? {
            let p = s.part(&e)?;
            e.walk(&p, "TEXC", &mut |t| { if let (Some(u), Some(d)) = (t.kid(&p, "UIDC")?, t.kid(&p, "DXTC")?) { pictures.insert(u64_(&u.read(&p)?, 0), Dds { bytes: d.read(&p)?.into_owned() }); } Ok(()) })?;
            e.walk(&p, "SBBH", &mut |t| { let d = t.read(&p)?; subs.insert(u64_(&d, 0), (u64_(&d, 8), u64_(&d, 16), u32_(&d, 32) as usize, u64_(&d, 48), u32_(&d, 56) as usize, u32_(&d, 60) as usize)); Ok(()) })?;
            for (tag, head, body, out) in [("VXCK", "VXHD", "VXDT", &mut vertices), ("IXCK", "IXHD", "IXDT", &mut indices)] { e.walk(&p, tag, &mut |c| { let h = c.down(&p, &[head])?.read(&p)?; out.insert(u64_(&h, 0), (u32_(&h, 12), c.down(&p, &[body])?.read(&p)?.into_owned())); Ok(()) })?; }
            e.walk(&p, "MACO", &mut |m| { let u = u64_(&m.down(&p, &["MAHE"])?.read(&p)?, 0); let d = m.down(&p, &["MARC"])?; let mut named = vec![]; d.walk(&p, "MARP", &mut |q| { let b = q.read(&p)?; named.push(b.into_owned()); Ok(()) })?; paints.insert(u, named); Ok(()) })?;
            e.walk(&p, "MODL", &mut |m| { models.push(m.read(&p)?.into_owned()); Ok(()) })?;
        }
        let mut out = Eye { rings: vec![], pictures: vec![pictures.get(&HOLE).ok_or("the hole for the card is not in the file")?.clone()], hole: 0 };
        for r in &RINGS {
            let bad = || format!("the ring {:016x} is not in the file", r.model); let (d, at) = models.iter().flat_map(|d| (0..u32_(d, 0) as usize).map(move |i| (d, 80 + 96 * i))).find(|(d, at)| u64_(d, *at) == r.model).ok_or_else(bad)?; let link = u32_(d, u32_(d, at + 12) as usize + 8) as usize;
            let &(paint, v, base, ix, first, n) = subs.get(&u64_(d, link)).ok_or_else(bad)?; let (Some((44, v)), Some((_, ix))) = (vertices.get(&v), indices.get(&ix)) else { return Err(bad()) };
            let corners = (first..first + n).flat_map(|j| { let a = (base + u16_(ix, 2 * j) as usize) * 44; let c = |k: usize| v[a + 16 + k] as f32 / 255.; [f32_(v, a), f32_(v, a + 8), f32_(v, a + 20), f32_(v, a + 24), c(0), c(1), c(2), c(3)] }).collect();
            let own = paints.get(&paint).ok_or_else(bad)?; let mut find = |name: &str| -> Option<usize> { let b = own.iter().find(|b| b.starts_with(name.as_bytes()))?; let k = b.len().checked_sub(20)?; let u = (k.saturating_sub(12)..=k).find_map(|o| pictures.get(&u64_(b, o)))?; out.pictures.push(u.clone()); Some(out.pictures.len() - 1) };
            let tex = [find("g_texDiffuseMap"), find("g_texNormalTex"), find("g_texNoiseTex")]; if tex[0].is_none() || r.bends.is_some() && tex.contains(&None) { return Err(bad()); } out.rings.push((corners, tex));
        }
        Ok(out)
    }
}

/// How a ring stands now
#[derive(Clone, Copy, Default)] struct Now { scale: f64, light: f64, turn: f64, run: [f64; 2], give: [f64; 2], swell: f64 }
/// The rings as they move: from where to where they change and how far they are
pub struct Motion { was: [State; 5], to: Option<usize>, part: f64, down: bool, /* from one height to another, not from or into a car */ rides: bool, /* the first of the two parts, and steps not yet made */ ahead: f64, owed: f64, time: f64, now: [Now; 5], /* is a car meant, and how far the hole for it is open */ pub card: bool, hole: f64 }
impl Default for Motion { fn default() -> Self { Motion { was: std::array::from_fn(|i| RINGS[i].car), to: None, part: 1., down: true, rides: false, ahead: 0., owed: 0., time: 0., now: Default::default(), card: false, hole: 0. } } }
fn state(i: usize, to: Option<usize>) -> State { to.map_or(RINGS[i].car, |l| RINGS[i].at[l.min(3)]) }
impl Motion {
    fn between(&self, i: usize) -> State { let b = state(i, self.to); std::array::from_fn(|k| self.was[i][k] + (b[k] - self.was[i][k]) * self.part) }
    /// Whether anything of it can be seen
    pub fn seen(&self) -> bool { self.to.is_some() || self.part < 1. }
    /// level: the height (shift::LEVELS), None in a car or on the way into one; steer: to the right and ahead, -1 to 1; dt: real seconds
    pub fn step(&mut self, level: Option<usize>, steer: [f64; 2], dt: f64) {
        if level != self.to { let was = std::array::from_fn(|i| self.between(i)); let rank = |l: Option<usize>| l.map_or(0, |l| l + 1); self.down = rank(level) < rank(self.to); self.rides = level.is_some() && self.to.is_some(); (self.was, self.to, self.part, self.ahead, self.owed) = (was, level, 0., 0., 0.); for n in &mut self.now { n.swell = if self.down { 1. } else { 0. }; } }
        self.part = if self.rides { self.owed += dt * 120.; while self.owed >= 1. - 1e-9 { self.owed -= 1.; self.ahead += (1. - self.ahead) * EASE[0]; self.part += (self.ahead - self.part) * EASE[1]; } if self.part > 0.997 { 1. } else { self.part } } else { (self.part + dt / LONG).min(1.) }; self.time = (self.time + dt * 0.2) % 1000.; let near = |a: f64, b: f64, by: f64| a + clamp(b - a, -by, by);
        self.hole = near(self.hole, self.card as u8 as f64, OPENS * dt);
        for i in 0..RINGS.len() {
            let (r, [scale, light, turn, u, v]) = (&RINGS[i], self.between(i)); let n = &mut self.now[i]; if (!self.down || r.both) && self.part > r.pulse[0] { n.swell = near(n.swell, if self.down { 0. } else { 1. }, r.pulse[1] * dt); }
            let k = (n.swell * std::f64::consts::PI).sin().max(0.); n.scale = scale * (1. + r.pulse[2] * k); n.light = light + r.pulse[3] * k; n.turn = (n.turn - turn * dt) % std::f64::consts::TAU; n.run = [(n.run[0] + u * dt) % 1., (n.run[1] + v * dt) % 1.]; for (g, s) in n.give.iter_mut().zip(steer) { *g = near(*g, -GIVE * s, r.follow * dt); }
        }
    }
    /// The change is over at once: for a picture without a window
    pub fn settle(&mut self) { self.part = 1.; self.hole = self.card as u8 as f64; for n in &mut self.now { n.swell = if self.down { 0. } else { 1. }; } }
}

#[repr(C)] #[derive(Clone, Copy)] struct Push { at: u64, turn: [f32; 4], give: [f32; 2], run: [f32; 2], by: [f32; 4], often: [f32; 4], time: [f32; 4], light: f32, seen: u32, tex: [u32; 3], bends: u32, mask: u32, hole: f32 }
/// The one picture of these that the game reads as sRGB: the sparks of the iris (seen in the running game, 2026-12-28)
const SPARKS: usize = 2;
/// On the graphics card
pub struct Iris { eye: Eye, tex: Vec<Image>, pipe: Pipe, /* the picture as it was before the rings */ seen: Option<Image>, pub motion: Motion }
impl Iris {
    pub fn new(eye: Eye) -> Res<Iris> {
        let sparks = eye.rings[SPARKS].1[2]; let tex = eye.pictures.iter().enumerate().map(|(i, d)| Image::compressed(d, Some(i) == sparks)?.ok_or_else(|| "a ring of Shift has a picture of another kind".to_string())).collect::<Res<Vec<_>>>()?;
        Ok(Iris { eye, tex, pipe: gpu().graphics(&Look { vs: spv!("iris.vert"), fs: spv!("iris.frag"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, ..Look::default() })?, seen: None, motion: Motion::default() })
    }
    /// Over the finished picture, under everything that is written on it. light: what is bent, in the game the light of the scene before its tone curve; None: the finished picture itself
    pub fn draw(&mut self, on: &Image, light: Option<&Image>) -> Res<()> {
        if light.is_none() { if self.seen.as_ref().is_none_or(|s| (s.w, s.h) != (on.w, on.h)) { self.seen = Some(Image::target(on.w, on.h, 1, RGBA8)?); } on.copy(self.seen.as_ref().unwrap()); } let seen = light.or(self.seen.as_ref()).unwrap().tex; let g = gpu(); let wide = on.h as f64 / on.w as f64; let t = self.motion.time;
        g.pass(&[(on, false)], None, || { g.bind(&self.pipe); for (i, ((r, (corners, tex)), n)) in RINGS.iter().zip(&self.eye.rings).zip(&self.motion.now).enumerate() {
            if n.light <= 1e-3 { continue; } let k = UNIT * n.scale; let (s, c) = n.turn.sin_cos(); let number = |i: usize| tex[i].map_or(!0, |i| self.tex[i].tex); let b = r.bends.as_ref();
            let time = b.map_or([0.; 4], |b| [0.05 * t * b.run[0], 0.1 * t * b.run[1], 0.1 * t * b.run[2], 0.1 * (0.5 * t).cos() * b.run[3]]).map(|x| x as f32); // 0x49DC90
            g.push(&Push { at: g.put(bytes(corners)).2, turn: [c * k * wide, -s * k * wide, s * k, c * k].map(|x| x as f32), give: n.give.map(|x| x as f32), run: n.run.map(|x| x as f32), by: b.map_or([0.; 4], |b| b.by), often: b.map_or([1.; 4], |b| b.often), time, light: (n.light * if i == SPARKS { 1. - 0.1 * self.motion.hole } else { 1. }) as f32, seen, tex: [number(0), number(1), number(2)], bends: b.is_some() as u32, mask: self.tex[self.eye.hole].tex, hole: if HOLED.contains(&i) { self.motion.hole as f32 } else { 0. } });
            g.draw(corners.len() as u32 / 8, 1);
        } }); Ok(())
    }
}

#[cfg(test)] mod tests {
    use super::*;
    /// Every height has its own rings after the change, nothing is left in a car, and the bright ring runs over the picture once on every change
    /// From one height to another as recorded in the running game (2026-12-30): how many steps of 1/120 s, how far
    #[test] fn the_rings_follow_the_height() {
        let mut m = Motion::default(); m.step(Some(0), [0.; 2], 1.); m.settle(); let mut n = 0;
        for (to, part) in [(6, 0.07), (15, 0.272), (27, 0.537), (39, 0.725), (59, 0.893), (83, 0.968)] { while n < to { m.step(Some(1), [0.; 2], 1. / 120.); n += 1; } assert!((m.part - part).abs() < 0.002, "{n}: {} {part}", m.part); }
    }
    #[test] fn the_eye_opens_and_closes() {
        let mut m = Motion::default(); assert!(!m.seen()); let mut most: f64 = 0.; for _ in 0..180 { m.step(Some(0), [0.; 2], 1. / 60.); most = most.max(m.now[4].light); } assert!(most > 0.95 && m.now[4].light < 0.01, "{most}"); assert!((m.now[0].scale - 0.95).abs() < 1e-9 && (m.now[1].light - 2.).abs() < 1e-9);
        most = 0.; for _ in 0..180 { m.step(Some(3), [1., 0.], 1. / 60.); most = most.max(m.now[4].light); } assert!(most > 0.95 && (m.now[0].light - 0.5).abs() < 1e-9 && (m.now[0].give[0] + 0.1).abs() < 1e-9); most = 0.; for _ in 0..180 { m.step(None, [0.; 2], 1. / 60.); most = most.max(m.now[4].light); } assert!(most > 0.95 && !m.seen() && m.now.iter().all(|n| n.light < 0.01));
    }
}
