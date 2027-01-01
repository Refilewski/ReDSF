//! The game's own sounds, played by its own rules: a small player of the banks of Wwise, version 48. A bank says which loop plays at which engine speed, how loud and how high, on which ground, from which camera.
//! Layout of the banks from driversf-forza (MIT, Copyright (c) 2026 xob0t): formats/wwise_bank.py; confirmed on the files. What the numbers mean and who sets them: docs/FORMATS.md, "Sounds".
//! Nothing here knows about cars: `sound.rs` plays events and sets parameters.
use crate::{pack::{f32_, u16_, u32_, Res}, smoke::Random, vorbis::{self, Books}};
use std::{collections::{HashMap, HashSet}, sync::Arc};

pub const RATE: f32 = 44100.; pub const BLOCK: usize = 256;
const STEP: f32 = BLOCK as f32 / RATE;
/// Parameters and switches of the game (hashes of names)
pub const RPM: u32 = 0x9C4D0121; pub const LOAD: u32 = 0x623BCC90; pub const SPEED: u32 = 0x5979CECB; pub const GEAR: u32 = 0x2324D4E3; pub const DAMAGE: u32 = 0x70D23559; pub const RPM_PART: u32 = 0xD70E7AE8; pub const SPEED_PART: u32 = 0x6114A57A; pub const SIDE_SLIP: u32 = 0xB4FE0658; pub const LONG_SLIP: u32 = 0x8815DF72; pub const BUMP: u32 = 0x556A58A0; pub const IMPULSE: u32 = 0xDD846A12;
pub const GRANULAR_LOAD: u32 = 0xBE567793; pub const PLAYER_RPM: u32 = 0x453DD047; pub const PLAYER_LOAD: u32 = 0x654A9706; pub const PLAYER_SPEED: u32 = 0x651A92C1; pub const PLAYER_CAR: u32 = 0xB1A08B47;
/// From 0x84C450 of Driver.exe: how fast a sound goes away from the ears as a part of the speed of sound (330 m/s; below 0 it comes closer, and its pitch rises), and how fast the two pass each other, m/s up to 75
const APPROACH: u32 = 0xC0DFB1CD; const PASSING: u32 = 0xD4E9EA67; const DISTANCE: u32 = 0x83449B11;
pub const CAMERA: u32 = 0x99405A28; pub const WHOSE: u32 = 0xBF71C30C; pub const GROUND: u32 = 0x2914C481; pub const ENGINE: u32 = 0x24B047F7; pub const PLACE: u32 = 0x82D838CD;
/// The hash Wwise makes of a name
pub const fn hash(s: &str) -> u32 { let b = s.as_bytes(); let mut h = 2166136261u32; let mut i = 0; while i < b.len() { h = h.wrapping_mul(16777619) ^ b[i].to_ascii_lowercase() as u32; i += 1; } h }

// ------------------------------------------------------------------------------------------------ reading

struct Read<'a> { b: &'a [u8], at: usize }
impl Read<'_> {
    fn u8(&mut self) -> u32 { self.at += 1; self.b[self.at - 1] as u32 } fn u16(&mut self) -> u32 { self.at += 2; u16_(self.b, self.at - 2) as u32 } fn u32(&mut self) -> u32 { self.at += 4; u32_(self.b, self.at - 4) } fn f32(&mut self) -> f32 { self.at += 4; f32_(self.b, self.at - 4) }
    fn skip(&mut self, n: usize) { self.at += n; } fn bytes(&mut self) -> Vec<u8> { let n = self.u32() as usize; self.at += n; self.b[self.at - n..self.at].to_vec() } fn list(&mut self) -> Vec<u32> { (0..self.u32()).map(|_| self.u32()).collect() }
}
/// Points: x, y, the shape up to the next one. db: y is a share of loudness (-96.3 silence, 0 full)
pub struct Curve { pts: Vec<(f32, f32, u32)>, db: bool }
impl Curve {
    fn read(r: &mut Read, db: bool, n: u32) -> Curve { Curve { pts: (0..n).map(|_| (r.f32(), r.f32(), r.u32())).collect(), db } }
    fn at(&self, x: f32) -> f32 {
        let Some(last) = self.pts.last() else { return 0. }; let i = self.pts.partition_point(|p| p.0 <= x); let y = if i == 0 { self.pts[0].1 } else if i == self.pts.len() { last.1 } else {
            let (a, b) = (self.pts[i - 1], self.pts[i]); let t = (x - a.0) / (b.0 - a.0); let q = std::f32::consts::FRAC_PI_2;
            let s = match a.2 { 0 => 1. - (1. - t).powi(3), 1 => (t * q).sin(), 2 => t * (3. - t) * 0.5, 3 => if t < 0.5 { 2. * t * (1. - t) } else { 1. - 2. * t * (1. - t) }, 5 => t * t * (3. - 2. * t), 6 => t * (t + 1.) * 0.5, 7 => 1. - (t * q).cos(), 8 => t * t * t, 9 => 0., _ => t }; a.1 + (b.1 - a.1) * s
        };
        if !self.db { y } else if y <= -96.29 { -200. } else if y < 0. { 20. * ((96.3 + y) / 96.3).log10() } else if y > 0. { -20. * ((96.3 - y.min(96.2)) / 96.3).log10() } else { 0. }
    }
}
/// fx: 0, or the effect or the generator whose number it changes; param: 0 loudness, 2 pitch, 3 dullness, 4 time between sounds
struct Rule { fx: u32, by: u32, param: u32, curve: Curve }
fn rules(r: &mut Read) -> Vec<Rule> { (0..r.u16()).map(|_| { let fx = r.u32(); r.u8(); let (by, param) = (r.u32(), r.u32()); r.u32(); let db = r.u8() == 2; let n = r.u16(); Rule { fx, by, param, curve: Curve::read(r, db, n) } }).collect() }
/// What every node has. own_fx, far: Some when the node has its own and does not take those of its parent
#[derive(Default)] struct Base { bus: u32, parent: u32, volume: f32, pitch: f32, dull: f32, fx: Option<Vec<(u32, Vec<u8>)>>, far: Option<Option<u32>>, rules: Vec<Rule> }
fn base(r: &mut Read, more: bool) -> Base {
    let own = r.u8() == 1; let n = r.u8(); let mut fx = vec![]; if n > 0 { r.u8(); for _ in 0..n { r.u8(); let id = r.u32(); r.u8(); let b = r.bytes(); fx.push((id, b)); let k = r.u32() as usize; r.skip(8 * k); } }
    let (bus, parent) = (r.u32(), r.u32()); r.skip(4); let v: Vec<f32> = (0..12).map(|_| r.f32()).collect(); r.skip(4); let mut far = None;
    if r.u8() & 1 == 1 { r.skip(12); far = Some(None); if r.u8() == 0 { r.u8(); } else { let kind = r.u32(); far = Some(Some(r.u32())); r.u8(); if kind == 2 { r.skip(10); let n = r.u32() as usize; r.skip(16 * n); let n = r.u32() as usize; r.skip(16 * n); } else if kind == 3 { r.u8(); } } }
    r.skip(8); let n = r.u16() as usize; r.skip(9 * n); let rules = rules(r); if more && r.u32() != 0 { r.skip(24); }
    Base { bus, parent, volume: v[0], pitch: v[6], dull: v[9], fx: (own || !fx.is_empty()).then_some(fx), far, rules }
}
enum Kind {
    Sound { plugin: u32, media: u32, blob: Vec<u8>, loops: u32 },
    /// goes: one after another until loops runs out (0: without end), otherwise one each time. every: seconds between beginnings, when mode is 5; the overlap in the modes 1 and 2
    List { goes: bool, in_order: bool, shuffle: bool, loops: u32, every: f32, mode: u32, items: Vec<(u32, u32)> },
    Switch { group: u32, normal: u32, follows: bool, cases: Vec<(u32, Vec<u32>)> },
    Layers { kids: Vec<u32>, layers: Vec<Layer> }, Mixer,
}
struct Layer { rules: Vec<Rule>, by: u32, fades: Vec<(u32, Curve)> }
struct Node { base: Base, kind: Kind }
/// uses: which curve gives the loudness, the dullness and how wide the sound is with distance
struct Far { uses: [Option<usize>; 3], curves: Vec<Curve> }
/// Stop: after how many seconds; until then it fades, as the bank does it with a second deed that turns it down
#[derive(Clone, Copy)] enum Deed { Play(u32), Stop(u32, f32) }
pub struct Clip { rate: f32, ch: usize, data: Vec<i16> }

#[derive(Default)] pub struct Bank { nodes: HashMap<u32, Node>, far: HashMap<u32, Far>, events: HashMap<u32, Vec<Deed>>, clips: HashMap<u32, Arc<Clip>>, raw: HashMap<u32, Vec<u8>>, /* bus: loudness with all the ones above it */ buses: HashMap<u32, f32>, /* switches that follow a parameter */ follow: HashMap<u32, (u32, Vec<(f32, u32)>)>, normal: HashMap<u32, f32> }
impl Bank {
    pub fn read(b: &[u8]) -> Res<Bank> { crate::pack::guarded("Sounds", || Bank::parse(b)) }
    fn parse(b: &[u8]) -> Res<Bank> {
        let mut parts: HashMap<&[u8], &[u8]> = HashMap::new(); let mut at = 0; while at + 8 <= b.len() { let n = u32_(b, at + 4) as usize; parts.insert(&b[at..at + 4], b.get(at + 8..at + 8 + n).ok_or("a sound bank ends too early")?); at += 8 + n; }
        let head = parts.get(&b"BKHD"[..]).ok_or("not a sound bank")?; if u32_(head, 0) != 48 { return Err(format!("sound bank version {}", u32_(head, 0))); } let more = u32_(head, 12) != 0; let mut k = Bank::default();
        if let (Some(i), Some(d)) = (parts.get(&b"DIDX"[..]), parts.get(&b"DATA"[..])) { for e in i.chunks_exact(12) { let (o, n) = (u32_(e, 4) as usize, u32_(e, 8) as usize); k.raw.insert(u32_(e, 0), d.get(o..o + n).ok_or("a sound outside the bank")?.to_vec()); } }
        let mut acts: HashMap<u32, Deed> = HashMap::new(); let mut events = vec![]; let mut buses: HashMap<u32, (u32, f32)> = HashMap::new();
        if let Some(h) = parts.get(&b"HIRC"[..]) { let mut at = 4; for _ in 0..u32_(h, 0) {
            let (t, n, id) = (u32_(h, at), u32_(h, at + 4) as usize, u32_(h, at + 8)); let mut r = Read { b: &h[at + 12..at + 8 + n], at: 0 }; at += 8 + n; let r = &mut r;
            match t {
                2 => { let (plugin, stream, media) = (r.u32(), r.u32(), r.u32()); r.u32(); if stream != 1 { r.skip(8); } r.u8(); let blob = if matches!(plugin & 15, 2 | 5) { r.bytes() } else { vec![] }; let base = base(r, more); let loops = r.u16(); k.nodes.insert(id, Node { base, kind: Kind::Sound { plugin, media, blob, loops } }); }
                3 => { let (what, to) = (r.u32(), r.u32()); if what >> 12 == 4 { acts.insert(id, Deed::Play(to)); } else if what >> 12 == 1 { acts.insert(id, Deed::Stop(to, if r.b.len() >= 12 { r.u32() as f32 / 1000. } else { 0. })); } }
                4 => events.push((id, r.list())),
                5 => { let base = base(r, more); let loops = r.u16(); let every = r.f32() / 1000.; r.skip(10); let (mode, shuffle, order) = (r.u8(), r.u8() == 1, r.u8() == 1); r.skip(3); let goes = r.u8() == 1; r.u8(); r.list(); let items = (0..r.u16()).map(|_| (r.u32(), r.u8())).collect(); k.nodes.insert(id, Node { base, kind: Kind::List { goes, in_order: order, shuffle, loops, every, mode, items } }); }
                6 => { let base = base(r, more); r.u32(); let (group, normal, follows) = (r.u32(), r.u32(), r.u8() == 1); r.list(); let cases = (0..r.u32()).map(|_| (r.u32(), r.list())).collect(); k.nodes.insert(id, Node { base, kind: Kind::Switch { group, normal, follows, cases } }); }
                7 => { let base = base(r, more); k.nodes.insert(id, Node { base, kind: Kind::Mixer }); }
                8 => { buses.insert(id, (r.u32(), r.f32())); }
                9 => { let base = base(r, more); let kids = r.list(); let layers = (0..r.u32()).map(|_| { r.u32(); let rules = rules(r); let by = r.u32(); r.f32(); Layer { rules, by, fades: (0..r.u32()).map(|_| { let kid = r.u32(); let n = r.u32(); (kid, Curve::read(r, false, n)) }).collect() } }).collect(); k.nodes.insert(id, Node { base, kind: Kind::Layers { kids, layers } }); }
                14 => { if r.u8() & 1 == 1 { r.skip(16); } let u: Vec<i8> = (0..5).map(|_| r.u8() as i8).collect(); let curves = (0..r.u8()).map(|_| { let db = r.u8() == 2; let n = r.u16(); Curve::read(r, db, n) }).collect(); k.far.insert(id, Far { uses: [u[0], u[3], u[4]].map(|i| usize::try_from(i).ok()), curves }); }
                _ => {}
            }
        } }
        k.events = events.into_iter().map(|(id, a)| (id, a.iter().filter_map(|a| acts.get(a).copied()).collect())).collect();
        for &b in buses.keys() { let (mut sum, mut at) = (0., b); for _ in 0..32 { let Some(q) = buses.get(&at) else { break }; sum += q.1; at = q.0; } k.buses.insert(b, sum); }
        if let Some(s) = parts.get(&b"STMG"[..]) { // states, then the switches that follow a parameter, then what a parameter is before anybody sets it
            let mut r = Read { b: s, at: 4 }; for _ in 0..r.u32() { r.skip(8); for _ in 0..r.u32() { r.skip(8); let n = r.u32() as usize; r.skip(n); } let n = r.u32() as usize; r.skip(12 * n); }
            for _ in 0..r.u32() { let (g, by) = (r.u32(), r.u32()); let p = (0..r.u32()).map(|_| { let q = (r.f32(), r.u32()); r.u32(); q }).collect(); if by != 0 { k.follow.insert(g, (by, p)); } } for _ in 0..r.u32() { let id = r.u32(); k.normal.insert(id, r.f32()); }
        } Ok(k)
    }
    /// Unpacks what the events need (none given: everything) and forgets the rest. Returns how many could not be read
    pub fn ready(&mut self, events: Option<&[u32]>, books: Option<&Books>) -> usize {
        let mut want: HashSet<u32> = HashSet::new(); let mut list: Vec<u32> = match events { Some(e) => e.iter().flat_map(|e| self.events.get(e).into_iter().flatten()).filter_map(|d| match d { Deed::Play(n) => Some(*n), _ => None }).collect(), None => self.nodes.keys().copied().collect() }; let mut seen = HashSet::new();
        while let Some(n) = list.pop() { if !seen.insert(n) { continue; } match self.nodes.get(&n).map(|n| &n.kind) { Some(Kind::Sound { media, .. }) => { want.insert(*media); } Some(Kind::List { items, .. }) => list.extend(items.iter().map(|i| i.0)), Some(Kind::Switch { cases, .. }) => list.extend(cases.iter().flat_map(|c| &c.1)), Some(Kind::Layers { kids, .. }) => list.extend(kids), _ => {} } }
        /* without a list all of it: the bank all cars share holds 36 recordings (horns, pops, turbo) that only the banks of the cars ask for */ let mut bad = 0; for (id, b) in std::mem::take(&mut self.raw) { if events.is_none() || want.contains(&id) { match crate::pack::guarded("a sound", || clip(&b, books)) { Ok(c) => { self.clips.insert(id, Arc::new(c)); } Err(_) => bad += 1 } } } bad
    }
    /// A recording that the package keeps outside the bank. Before `ready`
    pub fn add(&mut self, id: u32, b: Vec<u8>) { self.raw.insert(id, b); }
    /// The one sound an event plays
    pub fn plays(&self, event: u32) -> Option<u32> { self.events.get(&event)?.iter().find_map(|d| match d { Deed::Play(n) => match self.nodes.get(n)?.kind { Kind::Sound { media, .. } => Some(media), _ => None }, _ => None }) }
    pub fn has(&self, event: u32) -> bool { self.events.contains_key(&event) }
    pub fn counts(&self) -> (usize, usize, usize) { (self.nodes.len(), self.events.len(), self.clips.len()) }
}
const STEPS: [i32; 89] = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];
fn nibble(n: u8, x: &mut i32, i: &mut i32) { let d = ((n as i32 & 7) * 2 + 1) * STEPS[*i as usize] >> 3; *x = (if n & 8 != 0 { *x - d } else { *x + d }).clamp(-32768, 32767); *i = (*i + [-1, -1, -1, -1, 2, 4, 6, 8][n as usize & 7]).clamp(0, 88); }
/// Blocks of 36 bytes for each channel: the first sample, the step, 63 differences
pub fn ima(b: &[u8], ch: usize) -> Vec<i16> {
    let mut out = vec![0i16; b.len() / (36 * ch) * 64 * ch]; for (k, p) in b.chunks_exact(36).enumerate().take(out.len() / 64) { let (c, from) = (k % ch, k / ch * 64); let (mut x, mut i) = (u16_(p, 0) as i16 as i32, (p[2] as i32).min(88)); out[from * ch + c] = x as i16; for j in 0..63 { nibble(p[4 + j / 2] >> (4 * (j & 1)) & 15, &mut x, &mut i); out[(from + j + 1) * ch + c] = x as i16; } } out
}
/// A whole recording: samples in a second, channels, samples
pub fn whole(b: &[u8], books: &Books) -> Res<(f32, usize, Vec<i16>)> { crate::pack::guarded("a recording", || clip(b, Some(books)).map(|c| (c.rate, c.ch, c.data))) }
fn clip(b: &[u8], books: Option<&Books>) -> Res<Clip> {
    let mut parts: HashMap<&[u8], &[u8]> = HashMap::new(); let mut at = 12; while at + 8 <= b.len() { let n = u32_(b, at + 4) as usize; parts.insert(&b[at..at + 4], &b[at + 8..(at + 8 + n).min(b.len())]); at += 8 + n + (n & 1); }
    let (f, d) = (parts.get(&b"fmt "[..]).ok_or("no format")?, parts.get(&b"data"[..]).ok_or("no data")?); let (kind, ch, rate) = (u16_(f, 0), u16_(f, 2) as usize, u32_(f, 4) as f32); if !(1..=2).contains(&ch) { return Err(format!("{ch} channels")); }
    let data = match kind { 2 => ima(d, ch), 0xFFFE | 1 => d.chunks_exact(2).map(|b| u16_(b, 0) as i16).collect(), 0xFFFF => vorbis::decode(parts.get(&b"vorb"[..]).ok_or("no head")?, d, ch, books.ok_or("no codebooks")?)?, k => return Err(format!("sounds of the kind {k:#x}")) }; Ok(Clip { rate, ch, data })
}

/// The engines of 19 cars are made of single turns of the shaft, played one after another. The game makes them so much louder before its rules quieten them (0x546B20, 0x546C70); without it only the low tone under the engine was heard
const GRAIN_GAIN: f32 = 8.;
pub struct Grains(pub Vec<(f32, f32, Vec<i16>)>); // rpm, samples per second; in the order of rpm

// ------------------------------------------------------------------------------------------------ playing

/// Where a sound comes from. at: metres to the right, up and ahead of the listener; None: from everywhere. nearing: how fast it comes closer, passing: how fast the two move against each other, m/s
#[derive(Default)] pub struct Emitter { pub at: Option<[f32; 3]>, pub nearing: f32, pub passing: f32, pub values: HashMap<u32, f32>, pub switches: HashMap<u32, u32>, pub grains: Option<Arc<Grains>> }
/// The state of one filter (two poles)
#[derive(Clone, Copy, Default)] struct Pole { x: [f32; 2], y: [f32; 2] }
impl Pole { fn go(&mut self, c: &[f32; 5], v: f32) -> f32 { let y = c[0] * v + c[1] * self.x[0] + c[2] * self.x[1] - c[3] * self.y[0] - c[4] * self.y[1]; self.x = [v, self.x[0]]; self.y = [y, self.y[0]]; y } }
/// The filters of the parametric equaliser (kinds of Wwise: 0 low pass, 1 high pass, 2 band, 3 notch, 4 low shelf, 5 high shelf, 6 bell); the formulas of R. Bristow-Johnson
fn filter(kind: u32, db: f32, hz: f32, q: f32) -> [f32; 5] {
    let w = std::f32::consts::TAU * hz.clamp(20., RATE * 0.45) / RATE; let (s, c) = w.sin_cos(); let a = 10f32.powf(db / 40.); let al = s / (2. * q.max(0.1)); let r = 2. * a.sqrt() * al;
    let (b, d) = match kind {
        0 => ([(1. - c) / 2., 1. - c, (1. - c) / 2.], [1. + al, -2. * c, 1. - al]), 1 => ([(1. + c) / 2., -1. - c, (1. + c) / 2.], [1. + al, -2. * c, 1. - al]), 2 => ([al, 0., -al], [1. + al, -2. * c, 1. - al]), 3 => ([1., -2. * c, 1.], [1. + al, -2. * c, 1. - al]),
        4 => ([a * (a + 1. - (a - 1.) * c + r), 2. * a * (a - 1. - (a + 1.) * c), a * (a + 1. - (a - 1.) * c - r)], [a + 1. + (a - 1.) * c + r, -2. * (a - 1. + (a + 1.) * c), a + 1. + (a - 1.) * c - r]),
        5 => ([a * (a + 1. + (a - 1.) * c + r), -2. * a * (a - 1. + (a + 1.) * c), a * (a + 1. + (a - 1.) * c - r)], [a + 1. - (a - 1.) * c + r, 2. * (a - 1. - (a + 1.) * c), a + 1. - (a - 1.) * c - r]), _ => ([1. + al * a, -2. * c, 1. - al * a], [1. + al / a, -2. * c, 1. - al / a]),
    }; [b[0] / d[0], b[1] / d[0], b[2] / d[0], d[1] / d[0], d[2] / d[0]]
}
enum Source { Clip(Arc<Clip>, f64, u32), Tone { phase: f32, t: f32 }, Wind([f32; 5]), Quiet(f32), Grain { now: usize, pos: f32, old: Option<(usize, f32)> }, Over }
struct Voice { node: u32, src: Source, gain: [f32; 2], fresh: bool, eq: [[Pole; 2]; 3], low: [f32; 2], side: f32 }
/// One playing node. dying: fades out, 1 to 0, and in how many seconds
enum Play { Voice(Box<Voice>), Many(u32, Vec<Play>), Switch { node: u32, case: u32, kids: Vec<Play>, old: Vec<Play>, fade: f32 }, List { node: u32, kids: Vec<Play>, left: u32, order: Vec<usize>, wait: f32 }, Over }
const FADE: f32 = 0.06;
struct Root { from: u64, target: u32, play: Play, hold: bool, dying: Option<(f32, f32)> }
/// What the nodes above have added up
#[derive(Clone, Copy, Default)] struct Sum { db: f32, cents: f32, dull: f32, fx: Option<u32>, far: Option<u32> }
struct Space<'a> { banks: &'a [Option<Arc<Bank>>], globals: &'a HashMap<u32, f32>, e: &'a Emitter }

#[derive(Default)] pub struct Player { banks: Vec<Option<Arc<Bank>>>, pub emitters: HashMap<u64, Emitter>, pub globals: HashMap<u32, f32>, roots: Vec<Root>, last: HashMap<u32, usize>, noise: Vec<f32> }
fn find<'a, T>(banks: &'a [Option<Arc<Bank>>], f: impl Fn(&'a Bank) -> Option<T>) -> Option<T> { banks.iter().flatten().find_map(|b| f(b)) }
impl Space<'_> {
    fn node(&self, id: u32) -> Option<&Node> { find(self.banks, |b| b.nodes.get(&id)) }
    fn value(&self, id: u32) -> f32 {
        if let Some(v) = self.e.values.get(&id).or_else(|| self.globals.get(&id)) { return *v; } let far = self.e.at.map_or(0., |a| a.iter().map(|x| x * x).sum::<f32>().sqrt());
        match id { APPROACH => (-self.e.nearing / 330.).clamp(-4., 4.), PASSING => self.e.passing.min(75.), DISTANCE => far.min(200.), _ => find(self.banks, |b| b.normal.get(&id).copied()).unwrap_or(0.) }
    }
    fn switch(&self, group: u32, normal: u32) -> u32 { if let Some((by, p)) = find(self.banks, |b| b.follow.get(&group)).filter(|f| self.e.values.contains_key(&f.0)) { let v = self.value(*by); return p.iter().rev().find(|q| v >= q.0).or(p.first()).map_or(normal, |q| q.1); } self.e.switches.get(&group).copied().unwrap_or(normal) }
    fn rule(&self, rules: &[Rule], fx: u32, param: u32) -> f32 { rules.iter().filter(|r| r.fx == fx && r.param == param).map(|r| r.curve.at(self.value(r.by))).sum() }
    fn add(&self, s: Sum, id: u32, n: &Node) -> Sum { let b = &n.base; Sum { db: s.db + b.volume + self.rule(&b.rules, 0, 0), cents: s.cents + b.pitch + self.rule(&b.rules, 0, 2), dull: s.dull + b.dull + self.rule(&b.rules, 0, 3), fx: if b.fx.is_some() { Some(id) } else { s.fx }, far: match b.far { Some(f) => f, None => s.far } } }
}
impl Player {
    pub fn new() -> Player { let mut r = Random(0x9E3779B97F4A7C15); Player { noise: (0..65536).map(|_| r.next() as f32 * 2. - 1.).collect(), ..Player::default() } }
    /// slot: a new bank takes the place of the old one there; its sounds end
    pub fn bank(&mut self, slot: usize, b: Option<Arc<Bank>>) { if self.banks.len() <= slot { self.banks.resize(slot + 1, None); } self.banks[slot] = b; let banks = &self.banks; self.roots.retain(|r| find(banks, |b| b.nodes.get(&r.target)).is_some()); }
    pub fn knows(&self, event: u32) -> bool { find(&self.banks, |b| b.events.get(&event)).is_some() }
    pub fn count(&self) -> usize { self.roots.len() }
    #[cfg(test)] pub fn hush(&mut self, from: u64) { self.roots.retain(|r| r.from != from); }
    #[cfg(test)] pub fn silence(&mut self) { self.roots.clear(); }
    #[cfg(test)] pub fn roots_of(&self, from: u64) -> usize { self.roots.iter().filter(|r| r.from == from).count() }
    /// hold: a sound that lasts until it is stopped, also when it is silent now (a tyre in the air)
    pub fn event(&mut self, from: u64, event: u32, hold: bool, rnd: &mut Random) {
        let Some(e) = self.emitters.get(&from) else { return }; let Some(acts) = find(&self.banks, |b| b.events.get(&event)) else { return }; let s = Space { banks: &self.banks, globals: &self.globals, e };
        for a in acts { match *a { Deed::Play(n) => { let play = start(&s, n, &mut self.last, rnd); if self.roots.len() < 400 { self.roots.push(Root { from, target: n, play, hold, dying: None }); } } Deed::Stop(n, after) => for r in self.roots.iter_mut().filter(|r| r.from == from && r.target == n && r.dying.is_none()) { r.dying = Some((1., after.max(FADE))); } } }
    }
    /// Ends everything one emitter plays, and forgets it
    pub fn drop(&mut self, from: u64) { for r in self.roots.iter_mut().filter(|r| r.from == from && r.dying.is_none()) { r.dying = Some((1., FADE)); } if !self.roots.iter().any(|r| r.from == from) { self.emitters.remove(&from); } else { self.emitters.entry(from).or_default().values.insert(0, 1.); } }
    /// The same, but what it plays now may end first
    pub fn drop_later(&mut self, from: u64) { if let Some(e) = self.emitters.get_mut(&from) { e.values.insert(0, 1.); } }
    pub fn busy(&self, from: u64) -> bool { self.emitters.get(&from).is_some_and(|e| e.values.contains_key(&0)) }
    /// Adds BLOCK samples, left and right in turns: those of the emitter `apart` to `other`, the rest to `out`, unless everything else stands still. clear: one more for `other`, and how loud; it stands still with the rest
    pub fn fill(&mut self, out: &mut [f32], other: &mut [f32], apart: u64, clear: (u64, f32), go: bool, rnd: &mut Random) {
        for r in &mut self.roots {
            let out = if r.from == apart || go && r.from == clear.0 { &mut *other } else if go { &mut *out } else { continue };
            let Some(e) = self.emitters.get(&r.from) else { r.play = Play::Over; continue }; let s = Space { banks: &self.banks, globals: &self.globals, e };
            let mut above = vec![]; let mut at = s.node(r.target).map_or(0, |n| n.base.parent); while let Some(n) = s.node(at) { above.push((at, n)); at = n.base.parent; if above.len() > 32 { break; } }
            let mut bus = above.iter().map(|a| a.1).chain(s.node(r.target)).map(|n| n.base.bus).find(|b| *b != 0).unwrap_or(0); if bus == 0 { bus = 1; } let mut sum = Sum { db: find(&self.banks, |b| b.buses.get(&bus).copied()).unwrap_or(0.), ..Sum::default() }; for (id, n) in above.iter().rev() { sum = s.add(sum, *id, n); }
            let k = r.dying.map_or(1., |d| d.0) * if r.from == clear.0 { clear.1 } else { 1. }; let live = run(&mut r.play, &s, sum, k, out, &self.noise, &mut self.last, rnd); if let Some((d, long)) = &mut r.dying { *d -= STEP / *long; if *d <= 0. { r.play = Play::Over; } } else if !live && !r.hold { r.play = Play::Over; }
        }
        self.roots.retain(|r| !matches!(r.play, Play::Over)); let roots = &self.roots; self.emitters.retain(|id, e| !e.values.contains_key(&0) || roots.iter().any(|r| r.from == *id));
    }
}
fn start(s: &Space, id: u32, last: &mut HashMap<u32, usize>, rnd: &mut Random) -> Play {
    let Some(n) = s.node(id) else { return Play::Over };
    match &n.kind {
        Kind::Mixer => Play::Over, Kind::Layers { kids, .. } => Play::Many(id, kids.iter().map(|k| start(s, *k, last, rnd)).collect()),
        Kind::Switch { group, normal, cases, .. } => { let case = s.switch(*group, *normal); Play::Switch { node: id, case, kids: chosen(cases, case).iter().map(|k| start(s, *k, last, rnd)).collect(), old: vec![], fade: 0. } }
        Kind::List { loops, .. } => { let mut p = Play::List { node: id, kids: vec![], left: *loops, order: vec![], wait: 0. }; next(&mut p, s, last, rnd); p }
        Kind::Sound { plugin, media, blob, loops } => {
            let f = |o: usize| if o + 4 <= blob.len() { f32_(blob, o) } else { 0. };
            let src = match plugin { 0x650002 => Source::Quiet((f(0) + f(4) + (f(8) - f(4)) * rnd.next() as f32).max(0.)), 0x640002 | 0x660002 => Source::Tone { phase: 0., t: 0. }, 0x770002 => Source::Wind([rnd.next() as f32 * 60000., 0., 0., 0., 0.]), 0xC80652 => Source::Grain { now: 0, pos: 0., old: None },
                _ => match find(s.banks, |b| b.clips.get(media)) { Some(c) => Source::Clip(c.clone(), 0., *loops), None => return Play::Over } };
            Play::Voice(Box::new(Voice { node: id, src, gain: [0.; 2], fresh: true, eq: Default::default(), low: [0.; 2], side: rnd.next() as f32 - 0.5 }))
        }
    }
}
fn chosen(cases: &[(u32, Vec<u32>)], case: u32) -> &[u32] { cases.iter().find(|c| c.0 == case).map_or(&[], |c| &c.1) }
/// The next sound of a list
fn next(p: &mut Play, s: &Space, last: &mut HashMap<u32, usize>, rnd: &mut Random) {
    let Play::List { node, kids, order, .. } = p else { return }; let Some(Kind::List { goes, in_order, shuffle, items, .. }) = s.node(*node).map(|n| &n.kind) else { return }; if items.is_empty() { return; } let was = last.get(node).copied();
    let i = if *in_order { if *goes { if order.is_empty() { order.extend((0..items.len()).rev()); } order.pop().unwrap_or(0) } else { was.map_or(0, |w| (w + 1) % items.len()) } }
        else if *shuffle && *goes { if order.is_empty() { order.extend(0..items.len()); for i in (1..order.len()).rev() { order.swap(i, (rnd.next() * (i + 1) as f64) as usize); } } order.pop().unwrap_or(0) }
        else { if *goes { if order.is_empty() { order.extend(0..items.len()); } order.pop(); } let free = |i: usize| items.len() < 3 || was != Some(i); let all: u32 = items.iter().enumerate().filter(|q| free(q.0)).map(|q| q.1.1).sum(); let mut x = rnd.next() * all as f64; items.iter().enumerate().filter(|q| free(q.0)).find(|q| { x -= q.1.1 as f64; x < 0. }).map_or(0, |q| q.0) };
    last.insert(*node, i); kids.push(start(s, items[i].0, last, rnd));
}
/// Seconds until a single sound ends, if it is known
fn left(p: &Play) -> Option<f32> { match p { Play::Voice(v) => match &v.src { Source::Clip(c, at, 1) => Some(((c.data.len() / c.ch) as f64 - at) as f32 / c.rate), _ => None }, Play::Many(_, k) if k.len() == 1 => left(&k[0]), _ => None } }
/// Plays one block. False: it is over
fn run(p: &mut Play, s: &Space, sum: Sum, k: f32, out: &mut [f32], noise: &[f32], last: &mut HashMap<u32, usize>, rnd: &mut Random) -> bool {
    match p {
        Play::Over => false,
        Play::Many(id, kids) => {
            let Some(n) = s.node(*id) else { return false }; let sum = s.add(sum, *id, n); let Kind::Layers { kids: ids, layers } = &n.kind else { return false }; let mut live = false;
            for (kid, id) in kids.iter_mut().zip(ids) { let (mut sum, mut k) = (sum, k); for l in layers { if let Some((_, c)) = l.fades.iter().find(|f| f.0 == *id) { k *= (c.at(s.value(l.by)) / 255.).clamp(0., 1.); sum.db += s.rule(&l.rules, 0, 0); sum.cents += s.rule(&l.rules, 0, 2); sum.dull += s.rule(&l.rules, 0, 3); } } live |= run(kid, s, sum, k, out, noise, last, rnd); } live
        }
        Play::Switch { node, case, kids, old, fade } => {
            let Some(n) = s.node(*node) else { return false }; let sum = s.add(sum, *node, n); let Kind::Switch { group, normal, follows, cases } = &n.kind else { return false }; let now = s.switch(*group, *normal);
            if *follows && now != *case { let same = chosen(cases, now) == chosen(cases, *case); *case = now; if !same { *old = std::mem::take(kids); *fade = 1.; *kids = chosen(cases, now).iter().map(|q| start(s, *q, last, rnd)).collect(); } }
            if *fade > 0. { for o in old.iter_mut() { run(o, s, sum, k * *fade, out, noise, last, rnd); } *fade -= STEP / 0.06; if *fade <= 0. { old.clear(); } } let mut live = false; for q in kids { live |= run(q, s, sum, k, out, noise, last, rnd); } live
        }
        Play::List { node, .. } => {
            let id = *node; let Some(n) = s.node(id) else { return false }; let sum = s.add(sum, id, n); let Kind::List { goes, loops, every, mode, .. } = &n.kind else { return false }; let Play::List { kids, left: rest, order, wait, .. } = p else { return false }; kids.retain_mut(|q| run(q, s, sum, k, out, noise, last, rnd)); *wait += STEP;
            if !goes { return !kids.is_empty(); } let due = match mode { 5 => *wait >= (every + s.rule(&n.base.rules, 0, 4)).max(0.02), 1 | 2 => kids.last().is_none_or(|q| left(q).is_some_and(|l| l < every * 0.5)), 3 => kids.is_empty() && *wait >= *every, _ => kids.is_empty() }; if !due { if *mode == 3 && !kids.is_empty() { *wait = 0.; } return true; }
            if order.is_empty() && *loops > 0 { if *rest <= 1 { return !kids.is_empty(); } *rest -= 1; } *wait = 0.; next(p, s, last, rnd); true
        }
        Play::Voice(v) => voice(v, s, sum, k, out, noise),
    }
}
fn voice(v: &mut Voice, s: &Space, sum: Sum, k: f32, out: &mut [f32], noise: &[f32]) -> bool {
    let Some(n) = s.node(v.node) else { return false }; let mut sum = s.add(sum, v.node, n); let Kind::Sound { plugin, blob, .. } = &n.kind else { return false }; let own = |p: u32| s.rule(&n.base.rules, *plugin, p); let has = |p: u32| n.base.rules.iter().any(|r| r.fx == *plugin && r.param == p); let f = |o: usize| if o + 4 <= blob.len() { f32_(blob, o) } else { 0. };
    // where it is: loudness and dullness with distance, left and right
    let mut pan = 0f32; let far = s.e.at.map_or(0., |a| a.iter().map(|x| x * x).sum::<f32>().sqrt());
    if let (Some(a), Some(id)) = (s.e.at, sum.far) { if let Some(q) = find(s.banks, |b| b.far.get(&id)) { let c = |i: usize| q.uses[i].and_then(|u| q.curves.get(u)).map(|c| c.at(far)); sum.db += c(0).unwrap_or(0.); sum.dull += c(1).unwrap_or(0.); pan = (a[0] / far.max(1.)).clamp(-1., 1.) * (1. - (c(2).unwrap_or(0.) / 100.).clamp(0., 1.)); } }
    if matches!(v.src, Source::Wind(_)) { pan = (pan + v.side).clamp(-1., 1.); }
    let amp = if sum.db < -90. { 0. } else { 10f32.powf(sum.db.min(12.) / 20.) } * k; let turn = (pan * 0.8 + 1.) * std::f32::consts::FRAC_PI_4; let goal = [amp * turn.cos() * 1.414, amp * turn.sin() * 1.414]; if v.fresh { v.gain = goal; v.fresh = false; }
    let from = v.gain; v.gain = goal; let quiet = from[0].max(from[1]).max(goal[0]).max(goal[1]) < 1e-4; let speed = 2f32.powf(sum.cents.clamp(-4800., 4800.) / 1200.);
    // the raw sound, one or two channels
    let mut raw = [[0f32; BLOCK]; 2]; let mut two = false; let mut live = true;
    match &mut v.src {
        Source::Over => return false, Source::Quiet(t) => { *t -= STEP; if *t <= 0. { v.src = Source::Over; return false; } return true; }
        Source::Clip(c, at, loops) => {
            let len = c.data.len() / c.ch; if len < 2 { return false; } let step = (c.rate / RATE * speed) as f64; two = c.ch == 2;
            if quiet { *at += step * BLOCK as f64; while *at >= len as f64 { if *loops == 1 { return false; } if *loops > 1 { *loops -= 1; } *at -= len as f64; } return true; }
            for i in 0..BLOCK { let a = *at as usize; if a >= len { live = false; break; } let t = (*at - a as f64) as f32; let b = if a + 1 < len { a + 1 } else if *loops == 1 { a } else { 0 }; for ch in 0..c.ch { let (x, y) = (c.data[a * c.ch + ch] as f32, c.data[b * c.ch + ch] as f32); raw[ch][i] = (x + (y - x) * t) / 32768.; } *at += step; if *at >= len as f64 { if *loops == 1 { live = false; break; } if *loops > 1 { *loops -= 1; } *at -= len as f64; } }
        }
        Source::Tone { phase, t } => {
            let (hz, hz2, gain, attack, decay, steady) = if *plugin == 0x640002 { (if has(0) { own(0) } else { f(0) }, None, f(4), 0., 0., true) } else { let once = blob.len() >= 65 && u32_(blob, 37) == 1; let one = blob.get(20) == Some(&1); (if has(1) { own(1) } else { f(4) }, (one && once).then(|| f(8)), f(0), f(45), f(49).max(0.01), !once || !one) };
            let g = 10f32.powf(gain / 20.); for x in &mut raw[0] { let e = if steady { 1. } else if *t < attack { *t / attack } else { let q = 1. - (*t - attack) / decay; if q <= 0. { live = false; break; } q * q }; let h = match hz2 { Some(b) if !steady => hz * (b.max(1.) / hz.max(1.)).powf((*t / (attack + decay)).min(1.)), _ => hz }; *phase = (*phase + h * speed / RATE).fract(); *t += 1. / RATE; *x = (*phase * std::f32::consts::TAU).sin() * e * g * 0.5; }
        }
        Source::Wind(w) => { // the game has a model of air around a body (SoundSeed Air); here: noise around a pitch that rises with speed
            /* the air between two cars that pass each other, or around the car */ let passed = n.base.rules.iter().any(|r| r.by == PASSING); /* how loud this noise is next to the recordings is ours */ let (v, loud) = if passed { (s.value(PASSING), 2.7) } else { (s.value(SPEED).abs(), 0.9) }; let hz = (90. + v * 9.) * speed; let a = 1. - (-std::f32::consts::TAU * hz / RATE).exp(); let b = 1. - (-std::f32::consts::TAU * hz * 0.25 / RATE).exp(); if quiet { return true; }
            for x in &mut raw[0] { let q = noise[w[0] as usize % noise.len()]; w[0] = (w[0] + 1.) % 65536.; w[1] += (q - w[1]) * a; w[2] += (w[1] - w[2]) * a; w[3] += (w[2] - w[3]) * b; *x = (w[2] - w[3]) * loud; }
        }
        Source::Grain { now, pos, old } => {
            let Some(g) = &s.e.grains else { return false }; let list = &g.0; if list.len() < 2 { return false; } if quiet { return true; } let rpm = s.value(RPM);
            let get = |i: usize, p: f32| { let d = &list[i].2; let a = p as usize; if a + 1 >= d.len() { 0. } else { let t = p - a as f32; (d[a] as f32 * (1. - t) + d[a + 1] as f32 * t) / 32768. * GRAIN_GAIN } }; const JOIN: f32 = 96.;
            for x in &mut raw[0] {
                let (own, rate, d) = &list[*now]; let step = rate / RATE * (rpm / own.max(1.)).clamp(0.5, 2.) * speed; let mix = (*pos / JOIN).min(1.); *x = get(*now, *pos) * mix; if let Some((i, p)) = old { *x += get(*i, *p) * (1. - mix); *p += step; if mix >= 1. { *old = None; } } *pos += step;
                if *pos + JOIN >= d.len() as f32 { *old = Some((*now, *pos)); *pos = 0.; let best = list.partition_point(|g| g.0 < rpm).min(list.len() - 1); let jump = [0i32, 1, -1, 2, -2][(noise[(*now * 7919 + d.len()) % noise.len()].abs() * 4.99) as usize]; *now = (best as i32 + jump).clamp(0, list.len() as i32 - 1) as usize; if old.is_some_and(|o| o.0 == *now) { *now = if *now + 1 < list.len() { *now + 1 } else { now.saturating_sub(1) }; } }
            }
        }
    }
    // effects of the nearest node that has them
    if let Some(m) = sum.fx.and_then(|i| s.node(i)) { for (id, b) in m.base.fx.iter().flatten().filter(|x| x.0 == 0x690003 && x.1.len() >= 55) { for band in 0..3 {
        let o = band * 17; let get = |p: u32, d: f32| if m.base.rules.iter().any(|r| r.fx == *id && r.param == p + 5 * band as u32) { s.rule(&m.base.rules, *id, p + 5 * band as u32) } else { d }; let (db, hz) = (get(1, f32_(b, o + 4)).clamp(-24., 24.), get(2, f32_(b, o + 8)));
        if b[o + 16] == 0 && db == f32_(b, o + 4) { continue; } let c = filter(u32_(b, o), db, hz, f32_(b, o + 12)); for ch in 0..1 + two as usize { for x in &mut raw[ch] { *x = v.eq[band][ch].go(&c, *x); } }
    } } }
    if sum.dull > 1. { let hz = 20000. * (-sum.dull.min(100.) * 0.052).exp(); let a = 1. - (-std::f32::consts::TAU * hz / RATE).exp(); for ch in 0..1 + two as usize { for x in &mut raw[ch] { v.low[ch] += (*x - v.low[ch]) * a; *x = v.low[ch]; } } }
    for i in 0..BLOCK { let t = i as f32 / BLOCK as f32; let (l, r) = (raw[0][i], if two { raw[1][i] } else { raw[0][i] }); out[2 * i] += l * (from[0] + (goal[0] - from[0]) * t); out[2 * i + 1] += r * (from[1] + (goal[1] - from[1]) * t); } live
}

/// GRBK: a version, a few numbers, then two sets (engine, exhaust): what set, loops (below 20), grains; each: bytes, samples, the first sample, for grains also rpm and a mark; 4-bit differences, the higher half first
pub fn grains(b: &[u8]) -> Res<Vec<Grains>> {
    crate::pack::guarded("Engine grains", || {
        let int = |o: usize| u32_(b, o) as i32; let mut at = match int(0) { 40 | 50 => 24, 20 | 30 => 16, 10 => 8, v => return Err(format!("version {v}")) }; let mut out = vec![];
        while out.len() < 2 && at + 8 < b.len() {
            if !(0..=3).contains(&int(at)) { at += 4; continue; } let mut n = int(at + 4); at += 8; if n < 20 { let loops = n; n = int(at); at += 4; for _ in 0..loops { at += 10 + int(at) as usize; } } let mut g = vec![];
            for _ in 0..n { let (size, count) = (int(at) as usize, int(at + 4) as usize); let (mut x, mut i) = (u16_(b, at + 8) as i16 as i32, 0); let rpm = u16_(b, at + 10) as f32; let mut d = Vec::with_capacity(count); for q in b.get(at + 14..at + 14 + size).ok_or("grains end too early")? { for n in [q >> 4, q & 15] { nibble(n, &mut x, &mut i); d.push(x as i16); } } d.truncate(count); at += 14 + size; g.push((rpm, RATE, d)); }
            g.sort_by(|a, b| a.0.total_cmp(&b.0)); out.push(Grains(g));
        } if out.len() < 2 { return Err("no grains".into()); } Ok(out)
    })
}
#[cfg(test)] mod speeds { use super::*;
    /// The curve of every sound that knows it: -4 gives four octaves more. So what comes closer has to be below 0
    #[test] fn what_comes_closer_sounds_higher() {
        let curve = Curve { pts: vec![(-4., 4800., 4), (4., -4800., 4)], db: false }; let e = |nearing: f32, passing: f32| Emitter { at: Some([0., 0., 10.]), nearing, passing, ..Emitter::default() }; let globals = HashMap::new();
        let get = |e: &Emitter, id: u32| Space { banks: &[], globals: &globals, e }.value(id); let cents = |v: f32| curve.at(get(&e(v, v.abs()), APPROACH)); assert!(cents(33.) > 100. && cents(0.).abs() < 1. && cents(-33.) < -100., "{} {}", cents(33.), cents(-33.)); assert_eq!((get(&e(20., 40.), PASSING), get(&e(20., 400.), PASSING), get(&e(20., 40.), DISTANCE)), (40., 75., 10.));
    }
}
