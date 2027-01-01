//! The game's own cutscenes: which camera when, how it moves, and where every car is. Read from the player's copy (Install/cutscenes.sp) each time, never written anywhere.
//! Read in Driver.exe and confirmed on all 88 scenes; the layout: docs/FORMATS.md, "Cutscenes". Only the thinking; troupe.rs puts the cars into the picture.
use crate::{follow::{Follower, Way}, data::Drive, collision::{Land, Solid, Surface, Wall}, damage::Damage, film::{Film, Shot}, math::*, pack::*, take::{Moment, Take}, moves::Clip, vehicle::{Input, Vehicle}}; use std::{path::Path, sync::Arc};

/// Numbers a key can hold, for each kind of track in the order of their numbers (0x81E7B0): how many channels, and how many numbers a key of each has (the tables from 0xE31078 on)
const TRACKS: [&[usize]; 20] = [&[3, 3, 1, 2, 1, 3, 1, 2, 12, 6, 2], &[1], &[4], &[1, 2], &[1], &[3, 1, 4, 0, 1, 1], &[1, 1], &[1], &[1], &[1, 1, 1, 0, 1, 0, 0, 0, 0, 0, 4, 1, 1, 1, 3, 1, 3], &[1, 3, 3, 1, 1, 1, 1, 3, 2, 1, 1, 1, 1, 2, 3, 5, 9, 2, 5, 4, 4, 3, 2, 1], &[1], &[3], &[1], &[1, 0], &[1, 2, 3, 3, 1, 1, 1, 1], &[1, 0, 3, 3, 1], &[0, 3, 3, 1, 1, 3, 1], &[1, 1, 1, 3, 1], &[9]];
const CAMERA: u32 = 0; const CHOICE: u32 = 1; const CAR: u32 = 10; const RIDER: u32 = 12; const PERSON: u32 = 15; const PROP: u32 = 16; const MOVIE: u32 = 5;
/// Channels of a camera and of a car
mod eye { pub const POS: usize = 0; pub const ROT: usize = 1; pub const ZOOM: usize = 2; pub const TARGET: usize = 4; pub const AIM: usize = 5; pub const SHAKE: usize = 8; pub const SHARE: usize = 9; pub const FORCE: usize = 10; }
mod prop { pub const THERE: usize = 0; pub const BREAK: usize = 1; pub const POS: usize = 2; pub const ROT: usize = 3; }
mod car { pub const ACTIVE: usize = 0; pub const POS: usize = 1; pub const ROT: usize = 2; pub const MODE: usize = 3; pub const GAS: usize = 4; pub const BRAKE: usize = 5; pub const STEER: usize = 6; pub const HAND: usize = 7; pub const ENGINE: usize = 8; pub const GEAR: usize = 9; pub const VISIBLE: usize = 10; pub const LAMPS: usize = 13; }

mod person { pub const THERE: usize = 0; pub const ACT: usize = 1; pub const POS: usize = 2; pub const ROT: usize = 3; pub const WHO: usize = 4; /* seen or not: a scene has the same person twice and changes over from one to the other (looked at: scene 79) */ pub const SEEN: usize = 5; }

/// how: the way to the next key, 0 stays, 1 and 3-5 straight, 2 and 6-8 a curve; 3 and 6 begin gently, 4 and 7 end gently, 5 and 8 both (0x822990, 0x8229D0)
#[derive(Clone, Debug)] struct Key { t: f64, how: u32, v: Vec<u32> }
impl Key { fn f(&self, i: usize) -> f64 { f32::from_bits(self.v[i]) as f64 } }
#[derive(Clone, Default, Debug)] pub struct Line(Vec<Key>);
impl Line {
    /// Its keys: the second, and the words
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = (f64, &[u32])> { self.0.iter().map(|k| (k.t, &k.v[..])) }
    /// The key that counts at this second, and how far it is to the next, eased. None after it: stays
    fn at(&self, t: f64) -> Option<(usize, Option<f64>)> {
        let n = self.0.len(); if n == 0 { return None; } let i = self.0.partition_point(|k| k.t <= t); if i == 0 { return Some((0, None)); } let i = i - 1; if i + 1 == n || self.0[i].how == 0 { return Some((i, None)); }
        let k = (t - self.0[i].t) / (self.0[i + 1].t - self.0[i].t).max(1e-9); Some((i, Some(match self.0[i].how { 3 | 6 => k * k * k, 4 | 7 => 1. - (1. - k).powi(3), 5 | 8 => k * k * (3. - 2. * k), _ => k })))
    }
    fn curved(&self, i: usize) -> bool { matches!(self.0[i].how, 2 | 6..=8) }
    pub fn whole(&self, i: usize, t: f64) -> Option<i32> { self.at(t).map(|(k, _)| self.0[k].v[i] as i32) }
    pub fn num(&self, i: usize, t: f64) -> Option<f64> {
        let (k, part) = self.at(t)?; let (a, Some(x)) = (&self.0[k], part) else { return Some(self.0[k].f(i)) }; let b = &self.0[k + 1]; if !self.curved(k) { return Some(mix(a.f(i), b.f(i), x)); }
        let (p, q) = (&self.0[k.saturating_sub(1)], &self.0[(k + 2).min(self.0.len() - 1)]); Some(through([p.f(i), a.f(i), b.f(i), q.f(i)], [p.t, a.t, b.t, q.t], mix(a.t, b.t, x)))
    }
    pub fn place(&self, t: f64) -> Option<V3> { Some([self.num(0, t)?, self.num(1, t)?, self.num(2, t)?]) }
    /// Three angles as a turn
    fn turn(&self, t: f64) -> Option<Q> {
        let (k, part) = self.at(t)?; let q = |i: usize| { let k = &self.0[i]; turn([k.f(0), k.f(1), k.f(2)]) }; let a = q(k); let Some(x) = part else { return Some(a) }; let b = facing(a, q(k + 1)); if !self.curved(k) { return Some(slerp(a, b, x)); }
        let p = facing(a, q(k.saturating_sub(1))); let c = facing(b, q((k + 2).min(self.0.len() - 1))); Some(slerp(slerp(a, b, x), slerp(bend(p, a, b), bend(a, b, c), x), 2. * x * (1. - x)))
    }
    pub fn len(&self) -> usize { self.0.len() } pub fn is_empty(&self) -> bool { self.0.is_empty() }
    /// Is this second more than `far` away from every key
    pub fn sparse(&self, t: f64, far: f64) -> bool { !self.0.iter().any(|k| (k.t - t).abs() < far) }
}
/// The line of the third degree through four points at uneven times (0x8230D0); doubled points at an end count as slope 0
fn through(p: [f64; 4], t: [f64; 4], x: f64) -> f64 {
    let div = |a: f64, b: f64| if b == 0. { 0. } else { a / b }; let part = |a: usize| { let s = div(p[a + 1] - p[a], t[a + 1] - t[a]); (s, div(div(p[a + 2] - p[a], t[a + 2] - t[a]) - s, t[a + 2] - t[a + 1])) };
    let ((s, c), (r, d)) = (part(0), part(1)); let low = p[0] + (x - t[0]) * (s + (x - t[1]) * c); let high = p[1] + (x - t[1]) * (r + (x - t[2]) * d); div((t[3] - x) * low + (x - t[0]) * high, t[3] - t[0])
}
type Q = [f64; 4];
fn times(a: Q, b: Q) -> Q { [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]] }
/// Nose down, heading, lean: the lean first, the heading last (0x822BD0)
fn turn(a: V3) -> Q { let h = |i: usize| (a[i] / 2.).sin_cos(); let ((sx, cx), (sy, cy), (sz, cz)) = (h(0), h(1), h(2)); times(times([0., sy, 0., cy], [sx, 0., 0., cx]), [0., 0., sz, cz]) }
fn facing(a: Q, b: Q) -> Q { if (0..4).map(|i| a[i] * b[i]).sum::<f64>() < 0. { b.map(|x| -x) } else { b } }
fn slerp(a: Q, b: Q, k: f64) -> Q { let c = clamp((0..4).map(|i| a[i] * b[i]).sum(), -1., 1.); let w = c.acos(); let (p, q) = if w.sin().abs() < 1e-5 { (1. - k, k) } else { (((1. - k) * w).sin() / w.sin(), (k * w).sin() / w.sin()) }; let r: Q = std::array::from_fn(|i| a[i] * p + b[i] * q); let l = r.iter().map(|x| x * x).sum::<f64>().sqrt(); r.map(|x| x / l) }
/// The point beside q that makes the curve of turns smooth there
fn bend(p: Q, q: Q, r: Q) -> Q {
    let back = [-q[0], -q[1], -q[2], q[3]]; let log = |a: Q| { let s = len([a[0], a[1], a[2]]); let w = s.atan2(a[3]); if s < 1e-9 { [0.; 3] } else { mulk([a[0], a[1], a[2]], w / s) } }; let v = mulk(add(log(times(back, p)), log(times(back, r)), 1.), -0.25); let w = len(v); let k = if w < 1e-9 { 1. } else { w.sin() / w }; times(q, [v[0] * k, v[1] * k, v[2] * k, w.cos()])
}
/// Left, up and ahead of a turn
pub fn axes([x, y, z, w]: Q) -> [V3; 3] { [[1. - 2. * (y * y + z * z), 2. * (x * y + z * w), 2. * (x * z - y * w)], [2. * (x * y - z * w), 1. - 2. * (x * x + z * z), 2. * (y * z + x * w)], [2. * (x * z + y * w), 2. * (y * z - x * w), 1. - 2. * (x * x + y * y)]] }
/// The turn that has these axes
fn quat(a: &[V3; 3]) -> Q {
    let d = [a[0][0], a[1][1], a[2][2]]; let sum = d[0] + d[1] + d[2]; if sum > 0. { let s = (sum + 1.).sqrt() * 2.; return [(a[1][2] - a[2][1]) / s, (a[2][0] - a[0][2]) / s, (a[0][1] - a[1][0]) / s, s / 4.]; }
    let i = if d[0] >= d[1] && d[0] >= d[2] { 0 } else if d[1] >= d[2] { 1 } else { 2 }; let (j, k) = ((i + 1) % 3, (i + 2) % 3); let s = (1. + d[i] - d[j] - d[k]).max(0.).sqrt() * 2.; let mut q = [0.; 4]; (q[i], q[j], q[k], q[3]) = (s / 4., (a[i][j] + a[j][i]) / s, (a[i][k] + a[k][i]) / s, (a[j][k] - a[k][j]) / s); q
}
fn out(p: V3, a: &[V3; 3], l: V3) -> V3 { add(add(add(p, a[0], l[0]), a[1], l[1]), a[2], l[2]) }

#[derive(Clone, Debug)] pub struct Track { pub kind: u32, pub id: i32, pub props: Vec<u32>, pub lines: Vec<Line> }
#[derive(Clone, Debug, Default)] pub struct Scene { pub name: String, pub long: f64, pub tracks: Vec<Track>, /* names, one after the other with a 0 between, and the animations that lie in the scene */ texts: Vec<u8>, clips: Vec<(String, Arc<Clip>)>, /* where cars that drive by themselves really went, by number, once `drive` has driven them */ gone: std::sync::Arc<std::sync::RwLock<std::collections::HashMap<i32, Vec<(f64, V3, [V3; 3])>>>> }
/// Where a car is and what its driver does. at: the ground under the middle of the car. None of the pedals when the game steers it along its way by itself
#[derive(Clone, Copy, Debug)] pub struct Ride { pub at: V3, pub q: Q, pub hand: bool, pub pedals: Option<[f64; 3]>, pub rpm: Option<f64>, pub gear: i32, pub siren: bool }
/// vertical degrees; roll: leans to the right, in radians
#[derive(Clone, Copy, Debug)] pub struct View { pub eye: V3, pub look: V3, pub fov: f64, pub roll: f64 }

/// A Bink film over the picture. file: below Common/fmv; from, to: seconds of the scene; part: where on the screen, x, y, width and height in parts of it
#[derive(Clone, Debug, PartialEq)] pub struct Movie { pub file: String, pub from: f64, pub to: f64, pub part: [f64; 4] }

/// What somebody does then: an animation and its second; was: the one before, its second, and how much of it is still seen
pub struct Act { pub clip: Arc<Clip>, pub t: f64, pub was: Option<(Arc<Clip>, f64, f64)>, /* how long ago the animation came to its end */ pub over: Option<f64> }

impl Track {
    /// Who sits in the car, by seat: the driver, beside him, behind; counted from Tanner on in the game's list of people
    pub fn crew(&self) -> [Option<usize>; 4] { std::array::from_fn(|i| self.props.get(4 + i).map(|p| *p as i32).filter(|p| (0..1000).contains(p)).map(|p| p as usize)) }
    /// Number of the car, paint and body, counted from 0; does somebody drive
    pub fn car(&self) -> (u32, usize, usize, bool) { let p = |i: usize| self.props.get(i).copied().unwrap_or(1); (p(0), (p(1) as usize).saturating_sub(1), (p(2) as usize).saturating_sub(1), p(4) != u32::MAX) }
    pub fn hero(&self) -> bool { self.kind == CAR && self.props.get(9) == Some(&1) }
    /// How the game leads the car then: 0 along the track, 1 and 2 it drives behind it, 3 only pedals
    fn mode(&self, t: f64) -> i32 { self.lines[car::MODE].whole(0, t).unwrap_or(0) }
    pub fn free(&self) -> bool { self.kind == CAR && self.lines[car::MODE].0.iter().any(|k| matches!(k.v[0], 1..=3)) }
    /// How fast a car drives when it appears (0x82FF20): property 13 times the speed between the next two keys of its place; property 13 itself, in m/s, when the place jumps there
    fn thrown(&self, t: f64) -> f64 {
        let k = self.props.get(13).map_or(0., |p| f32::from_bits(*p) as f64); let l = &self.lines[car::POS].0; let i = l.partition_point(|q| q.t < t - 1e-6); let (Some(a), Some(b)) = (l.get(i), l.get(i + 1)) else { return k };
        if b.t <= a.t { k } else { k * len(sub([b.f(0), b.f(1), b.f(2)], [a.f(0), a.f(1), a.f(2)])) / (b.t - a.t) }
    }
    /// The way of the next half second for a car that drives by itself (0x82EEA0). Property 12: it points where it goes
    fn way(&self, t: f64) -> Option<Way> {
        let end = self.lines[car::POS].0.last()?.t; let mut l: Vec<(V3, [V3; 3])> = vec![]; for i in 0..32 { let s = t + i as f64 / 64.; if i > 0 && s > end { break; } let Some(r) = self.ride(s) else { break }; l.push((r.at, axes(r.q))); } if l.len() < 2 { return None; }
        if self.props.get(12).is_some_and(|p| *p != 0) { let up = l[0].1[1]; let n = l.len(); for i in 0..n - 1 { let d = sub(l[i + 1].0, l[i].0); if len(d) > 0. { let z = norm(d); let x = norm(cross(up, z)); l[i].1 = [x, cross(z, x), z]; } } l[n - 1].1 = l[n - 2].1; } Some(Way { t, at: l })
    }
    /// A thing of the scene (kind 16, 0x82C850): where it is, and None while it is not there
    pub fn put(&self, t: f64) -> Option<(V3, [V3; 3])> { let l = &self.lines; if l[prop::THERE].whole(0, t) != Some(1) { return None; } Some((l[prop::POS].place(t)?, axes(l[prop::ROT].turn(t)?))) }
    /// Since when it has been broken. It comes whole whenever it is put there anew (0x82C560). Two of them break a hair before they come: in the game both happen in one step
    pub fn broken(&self, t: f64) -> Option<f64> { let on = &self.lines[prop::THERE].0; let i = on.partition_point(|k| k.t <= t); let from = on[..i].iter().rposition(|k| k.v[0] != 1).map_or(0, |i| i + 1); let from = on[..i].get(from)?.t; self.lines[prop::BREAK].0.iter().map(|k| k.t).find(|b| *b >= from - 1. / 60. && *b <= t).map(|b| b.max(from)) }
    /// The first second it is there
    pub fn comes(&self) -> Option<f64> { let l = &self.lines[prop::THERE].0; l.iter().enumerate().find(|(i, k)| k.v[0] == 1 && l.get(i + 1).is_none_or(|n| n.t > k.t)).map(|k| k.1.t) }
    /// The game's key for its model, and what breaks it: a speed in the world (properties 1 to 3, 0x82CB90)
    pub fn thing(&self) -> (u32, V3) { let p = |i: usize| self.props.get(i).copied().unwrap_or(0); (p(0), [1, 2, 3].map(|i| f32::from_bits(p(i)) as f64)) }
    pub fn there(&self, t: f64) -> bool { self.lines[car::ACTIVE].whole(0, t) == Some(1) && self.lines[car::VISIBLE].whole(0, t) != Some(0) }
    pub fn ride(&self, t: f64) -> Option<Ride> {
        let l = &self.lines; let n = |c: usize, i: usize| l[c].num(i, t); let free = l[car::MODE].whole(0, t) != Some(2);
        let lamp = l[car::LAMPS].0.iter().rfind(|k| k.t <= t && k.v[0] == 5).is_some_and(|k| k.v[1] == 1);
        Some(Ride { at: l[car::POS].place(t)?, q: l[car::ROT].turn(t)?, hand: free && l[car::HAND].whole(0, t) == Some(1), pedals: if free && l[car::STEER].len() > 1 { Some([n(car::GAS, 0)?, n(car::BRAKE, 0)?, -n(car::STEER, 0)?]) } else { None }, rpm: if free && l[car::ENGINE].len() > 1 { n(car::ENGINE, 0) } else { None }, gear: l[car::GEAR].whole(0, t).unwrap_or(1), siren: lamp })
    }
}
/// The names the game's scripts use for its scenes, and their numbers; read from the player's copy
pub fn names(game: &Path) -> Res<Vec<(String, i32)>> { let mut l = crate::media::numbers(game, "enginecutscenedirectory.lua", "CutsceneDirectory")?; l.sort_by_key(|n| n.1); Ok(l) }
/// What stands before the name of a scene where a film says which take: `take scene:66`
pub const WORD: &str = "scene:";

impl Scene {
    /// b: from "CTSN" on. The second result: how many bytes the tracks took
    pub fn read(b: &[u8]) -> Res<(i32, Scene, usize)> {
        let word = |at: usize| b.get(at..at + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).ok_or_else(|| "the scene ends too early".to_string()); if b.get(..4) != Some(b"CTSN") { return Err("not a scene".into()); }
        let (id, long, many) = (word(4)? as i32, f32::from_bits(word(8)?) as f64, word(12)?); let mut p = 16; let mut next = || { let x = word(p); p += 4; x }; let mut tracks = vec![];
        for _ in 0..many {
            let (kind, own, n) = (next()?, next()? as i32, next()?); let form = TRACKS.get(kind as usize).ok_or_else(|| format!("a track of the unknown kind {kind}"))?; let props = (0..n).map(|_| next()).collect::<Res<Vec<_>>>()?; let mut lines = vec![];
            for &c in *form { let n = next()?; let mut l = vec![]; for _ in 0..n { let (t, how) = (f32::from_bits(next()?) as f64, next()?); let k = Key { t, how, v: (0..c).map(|_| next()).collect::<Res<_>>()? }; if l.last().is_none_or(|q: &Key| q.t <= t) { l.push(k); } /* two cars have one stray key at the end, before the last one */ } lines.push(Line(l)); } tracks.push(Track { kind, id: own, props, lines });
        } Ok((id, Scene { name: String::new(), long, tracks, ..Scene::default() }, p))
    }
    /// name: as in the scripts, or the number. The four of media/CutScenesPreloaded.bin (tests of the makers) are written in another way and are not read
    pub fn open(game: &Path, name: &str) -> Res<Scene> {
        let id = match name.parse::<i32>() { Ok(n) => n, Err(_) => names(game)?.iter().find(|n| n.0.eq_ignore_ascii_case(name)).ok_or_else(|| format!("the game has no scene {name}; `ReDSF.exe --scenes` lists them"))?.1 }; let none = || format!("the game has no scene {id}");
        let p = Pack::open(&game.join("Install/cutscenes.sp"))?; let e = root(&p)?.into_iter().filter(|e| e.is("CUTR")).nth(usize::try_from(id).map_err(|_| none())?).ok_or_else(none)?; let b = e.read(&p)?; let at = find(&b, b"CTSN", 0).ok_or_else(none)?;
        let (own, s) = guarded(&format!("scene {name}"), || { let (own, mut s, p) = Scene::read(&b[at..])?; s.cargo(&b[at..], p)?; Ok((own, s)) })?; if own != id { return Err(format!("scene {name}: the file has number {own} there")); } Ok(Scene { name: name.into(), ..s })
    }
    /// What follows the tracks: the texts, then each animation: name, size, and from the next 32 bytes on 16 bytes and the clip
    fn cargo(&mut self, b: &[u8], mut p: usize) -> Res<()> {
        let bad = || "the scene ends too early".to_string(); let word = |p: usize| b.get(p..p + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize).ok_or_else(bad); let n = word(p)?; self.texts = b.get(p + 4..(p + 4).saturating_add(n)).ok_or_else(bad)?.to_vec(); p += 4 + n; let end = b.windows(21).rposition(|w| w == b"Cutscene Data (Win32)").ok_or_else(bad)?;
        while p < end { let l = b[p..end].iter().position(|c| *c == 0).ok_or_else(bad)?; let name = String::from_utf8_lossy(&b[p..p + l]).to_string(); p += l + 1; let n = word(p)?; p = (p + 4).next_multiple_of(32); if n < 16 || n > end.saturating_sub(p) { return Err(bad()); } self.clips.push((name, Arc::new(Clip::read(b, p + 16)?))); p += n; } Ok(())
    }
    pub fn clips(&self) -> usize { self.clips.len() }
    fn text(&self, at: i32) -> Option<String> { let l = self.texts.get(usize::try_from(at).ok()?..)?; Some(text(l)) }
    /// The animation of a line of keys at a second. A key says -1, where the name stands, and for people in cars how many seconds it takes to go over to it; another number than -1 is a state of the game's own, which the scene does not hold
    fn act(&self, l: &Line, t: f64) -> Option<Act> {
        let n = l.0.partition_point(|k| k.t <= t); let clip = |i: usize| -> Option<(Arc<Clip>, f64)> { let k = l.0.get(i)?; if k.v[0] as i32 != -1 || k.v[1] == 0 { return None; } let name = self.text(k.v[1] as i32)?; Some((self.clips.iter().find(|c| c.0 == name)?.1.clone(), k.t)) };
        let i = n.checked_sub(1)?; let (c, from) = clip(i)?; let soft = l.0[i].v.get(2).map_or(0., |v| f32::from_bits(*v) as f64); let was = (soft > 0. && t - from < soft).then(|| i.checked_sub(1).and_then(clip)).flatten().map(|(w, s)| { let u = (t - s).min(w.long); (w, u, 1. - (t - from) / soft) });
        let u = t - from; let over = (u > c.long).then(|| u - c.long); Some(Act { t: u.min(c.long), clip: c, was, over })
    }
    /// What the scene lets somebody in a car do. car: the number of its track, seat: as in `crew`
    pub fn rides(&self, car: i32, seat: usize, t: f64) -> Option<Act> {
        let l = self.tracks.iter().filter(|k| k.kind == RIDER && k.props.first() == Some(&(car as u32)) && k.props.get(1) == Some(&(seat as u32))); l.filter_map(|k| { let i = k.lines[0].0.partition_point(|k| k.t <= t).checked_sub(1)?; Some((k.lines[0].0[i].t, k)) }).max_by(|a, b| a.0.total_cmp(&b.0)).and_then(|k| self.act(&k.1.lines[0], t))
    }
    /// People on foot: the number of the track and the name of the figure
    pub fn people(&self) -> Vec<(i32, String)> { self.tracks.iter().filter(|k| k.kind == PERSON).filter_map(|k| Some((k.id, self.text(k.lines[person::WHO].0.first()?.v[0] as i32)?))).collect() }
    /// Where one of them is at a second and what he does; None: not there
    pub fn walks(&self, id: i32, t: f64) -> Option<(V3, [V3; 3], Option<Act>)> {
        let k = self.tracks.iter().find(|k| k.kind == PERSON && k.id == id)?; let l = &k.lines; if l[person::THERE].whole(0, t) != Some(1) || l[person::SEEN].whole(0, t) == Some(0) { return None; } let from = self.comes(id).iter().rfind(|q| q.0 <= t)?.0; Some((l[person::POS].place(from)?, axes(l[person::ROT].turn(from)?), self.act(&l[person::ACT], t)))
    }
    /// How somebody on foot stands at the start of his first animation
    pub fn first(&self, id: i32) -> Option<Act> { let l = &self.tracks.iter().find(|k| k.kind == PERSON && k.id == id)?.lines[person::ACT]; l.0.iter().find_map(|k| self.act(l, k.t)).map(|a| Act { t: 0., was: None, over: None, ..a }) }
    /// When somebody on foot comes: from then until he goes he is one and the same. The game puts him at his place then, and never again (0x8295DC)
    pub fn comes(&self, id: i32) -> Vec<(f64, f64)> {
        let Some(k) = self.tracks.iter().find(|k| k.kind == PERSON && k.id == id) else { return vec![] }; let mut o: Vec<(f64, f64)> = vec![]; let mut on = false;
        for q in &k.lines[person::THERE].0 { let now = q.v[0] == 1; if now && !on { o.push((q.t, self.long)); } if !now && on { if let Some(l) = o.last_mut() { l.1 = q.t; } } on = now; } o.retain(|q| q.1 > q.0); o
    }
    /// The states of the game's own graph that somebody is told to go to: seconds, and the event as the graph knows it (names: 0xF31080). Those of the scenes only
    pub fn told(&self, id: i32) -> Vec<(f64, u32)> {
        let Some(k) = self.tracks.iter().find(|k| k.kind == PERSON && k.id == id) else { return vec![] }; k.lines[person::ACT].0.iter().filter_map(|q| Some((q.t, crate::moves::sum(match q.v[0] as i32 { 2 => "TRIGGER_IDLE", 50 => "TRIGGER_SPRINT", 67 => "TRIGGER_TAKEOFF", _ => return None })))).collect()
    }
    pub fn cars(&self) -> impl Iterator<Item = &Track> { self.tracks.iter().filter(|t| t.kind == CAR) }
    pub fn things(&self) -> impl Iterator<Item = &Track> { self.tracks.iter().filter(|t| t.kind == PROP) }
    /// The film that lies over the scene: it begins when it is switched on, and is on once in every scene (0x82A430, 0x82A330)
    pub fn movie(&self) -> Option<Movie> {
        let l = &self.tracks.iter().find(|t| t.kind == MOVIE)?.lines; let from = l[1].0.iter().rfind(|k| k.v[0] != 0)?.t; let to = l[1].0.iter().find(|k| k.t > from && k.v[0] == 0).map_or(self.long, |k| k.t); let at = |i| l[2].num(i, from); Some(Movie { file: self.text(l[0].0.first()?.v[0] as i32)?, from, to, part: [at(0)?, at(1)?, at(2)?, at(3)?] })
    }
    fn camera(&self, id: i32) -> Option<&Track> { self.tracks.iter().find(|t| t.kind == CAMERA && t.id == id) }
    fn choice(&self) -> Option<&Line> { self.tracks.iter().find(|t| t.kind == CHOICE).map(|t| &t.lines[0]) }
    /// The camera that is on, and the one it goes over into with how far, eased (0x827F60)
    fn on(&self, t: f64) -> Option<(i32, Option<(i32, f64)>)> {
        let Some(l) = self.choice() else { return Some((self.tracks.iter().find(|t| t.kind == CAMERA)?.id, None)) }; let (i, part) = l.at(t)?; let id = |i: usize| l.0[i].v[0] as i32; Some((id(i), part.filter(|k| *k > 0. && id(i + 1) != id(i)).map(|k| (id(i + 1), k))))
    }
    /// When which camera is on: from, to, number. A camera that is reached by a blend is no new cut, in the game neither: it goes on under the number of the first
    pub fn cuts(&self) -> Vec<(f64, f64, i32)> {
        let mut o: Vec<(f64, f64, i32)> = vec![]; let Some(l) = self.choice() else { return self.tracks.iter().find(|t| t.kind == CAMERA).map(|c| vec![(0., self.long, c.id)]).unwrap_or_default() };
        for (i, k) in l.0.iter().enumerate() { let to = l.0.get(i + 1).map_or(self.long, |n| n.t).min(self.long); let id = k.v[0] as i32; if to <= k.t { continue; } let blended = i > 0 && l.0[i - 1].how != 0 && l.0[i - 1].t < k.t; if let Some(q) = o.last_mut().filter(|q| blended || q.2 == id) { q.1 = to; } else { o.push((k.t, to, id)); } } o
    }
    /// The camera that is on at second t. whose: a car of the scene by its number, place and axes. asp: width by height
    pub fn view(&self, t: f64, asp: f64, whose: &dyn Fn(i32) -> Option<(V3, [V3; 3])>) -> Option<View> {
        let (id, next) = self.on(t)?; let (mut at, mut a, mut wide) = self.lens(id, t, whose)?;
        // two cameras at once, each with its own shaking: place and angle in a straight line, the turn the shortest way (0x828150)
        if let Some((to, k)) = next { if let Some((p, b, w)) = self.lens(to, t, whose) { let q = quat(&a); (at, a, wide) = (ease(at, p, k), axes(slerp(q, facing(q, quat(&b)), k)), mix(wide, w, k)); } }
        // the angle of the game is that of the width of a picture of 16:9 (0x823710)
        let half = (wide / 2.).tan() * 9. / 16. * if asp < 1. { 1.75 } else { 1. }; let x = norm(cross([0., 1., 0.], mulk(a[2], -1.))); let y = cross(mulk(a[2], -1.), x);
        Some(View { eye: at, look: add(at, a[2], 10.), fov: 2. * half.atan().to_degrees(), roll: dot(a[1], x).atan2(dot(a[1], y)) })
    }
    /// One camera of the scene by itself: place, axes, angle of view
    fn lens(&self, id: i32, t: f64, whose: &dyn Fn(i32) -> Option<(V3, [V3; 3])>) -> Option<(V3, [V3; 3], f64)> {
        let c = self.camera(id)?; let l = &c.lines; let mut at = l[eye::POS].place(t)?; let mut a = axes(l[eye::ROT].turn(t)?);
        // hangs on a car, with its turns or without (0x821F30)
        if let Some((p, w)) = c.props.get(1).filter(|p| **p != 0).and_then(|p| whose(*p as i32)) { if c.props.get(2) == Some(&1) { at = add(p, at, 1.); } else { at = out(p, &w, at); a = a.map(|v| out([0.; 3], &w, v)); } }
        // looks at a car, or at a point beside it (0x828DF0)
        if let Some((p, w)) = l[eye::TARGET].whole(0, t).filter(|i| *i != 0).and_then(whose) { let to = out(p, &w, l[eye::AIM].place(t).unwrap_or([0.; 3])); let z = norm(sub(to, at)); let x = norm(cross([0., 1., 0.], z)); a = [x, cross(z, x), z]; }
        // it shakes: three waves of three axes, sideways or as turns (0x828620, 0x8287B0)
        let (force, round) = l[eye::FORCE].num(0, t).zip(l[eye::FORCE].num(1, t)).map_or((0., false), |f| (f.0 * 0.02, f.1 != 0.)); let share: Vec<f64> = (0..6).map(|i| l[eye::SHARE].num(i, t).unwrap_or(0.) * 0.01).collect(); let (mut by, mut lean) = ([0.; 3], [0.; 3]);
        for w in 0..3 { let n = |i: usize| l[eye::SHAKE].num(w * 4 + i, t).unwrap_or(0.); let much = n(2) * 0.01 * force; if much == 0. { continue; } let turns = n(3) != 0.; for k in 0..3 { let x = self.phase(l, w, k, t).sin() * much; if turns { lean[k] += x * share[3 + k] * 0.0628319; } else { by[k] += x * share[k] * 0.5; } } }
        if by != [0.; 3] || lean != [0.; 3] { let s = axes(turn(lean)); if round { at = add(at, by, 1.); a = a.map(|v| out([0.; 3], &s, v)); } else { at = out(at, &a, by); a = s.map(|v| out([0.; 3], &a, v)); } }
        Some((at, a, l[eye::ZOOM].num(0, t).unwrap_or(1.18)))
    }
    /// Where a car, a person or another camera of the scene is, for a camera that hangs on it or looks at it (measured in the running game: compare/scenes.py)
    pub fn stands(&self, id: i32, t: f64) -> Option<(V3, [V3; 3])> { self.spot(id, t, 4) }
    fn spot(&self, id: i32, t: f64, deep: usize) -> Option<(V3, [V3; 3])> {
        let c = self.tracks.iter().find(|c| c.id == id)?; let (pos, rot) = match c.kind { CAR => { if let Some(g) = self.gone.read().ok().and_then(|g| { let l = g.get(&id)?; let i = l.partition_point(|m| m.0 <= t); let (a, b) = (l.get(i.checked_sub(1)?)?, l.get(i)?); let k = (t - a.0) / (b.0 - a.0); if b.0 - a.0 > 0.02 || len(sub(b.1, a.1)) > 1.5 { return Some((a.1, a.2)); } Some((ease(a.1, b.1, k), std::array::from_fn(|j| norm(ease(a.2[j], b.2[j], k))))) }) { return Some(g); } let r = c.ride(t)?; return Some((r.at, axes(r.q))); } CAMERA => (eye::POS, eye::ROT), PERSON => (person::POS, person::ROT), _ => return None };
        let (at, a) = (c.lines[pos].place(t)?, axes(c.lines[rot].turn(t)?)); let Some((p, w)) = (c.kind == CAMERA && deep > 0).then(|| c.props.get(1).filter(|p| **p != 0)).flatten().and_then(|p| self.spot(*p as i32, t, deep - 1)) else { return Some((at, a)) };
        Some(if c.props.get(2) == Some(&1) { (add(p, at, 1.), a) } else { (out(p, &w, at), a.map(|v| out([0.; 3], &w, v))) })
    }
    /// The car the player would sit in, in all its tracks, then every other
    pub fn casts(&self) -> (Vec<&Track>, Vec<&Track>) {
        let on = |c: &Track| (0..(self.long * 10.) as usize).filter(|i| c.there(*i as f64 / 10.)).count(); let lead = self.cars().filter(|c| c.hero()).max_by_key(|c| on(c)).or_else(|| self.cars().filter(|c| c.lines[car::POS].len() > 4).max_by_key(|c| on(c))).or_else(|| self.cars().next());
        let Some(lead) = lead else { return (vec![], vec![]) }; self.cars().filter(|c| c.lines[car::POS].len() > 0).partition(|c| std::ptr::eq(*c, lead) || c.hero() && c.car() == lead.car())
    }
    /// The whole scene as shots of a film, one for each camera
    pub fn shots(&self) -> Vec<Shot> { self.cuts().iter().filter(|c| c.1 > c.0 + 0.05).map(|c| Shot::new(c.0, c.1, "game")).collect() }
    /// What a film leaves out: no shot at all means the whole scene; a shot with the game's camera is cut where the game cuts
    pub fn fill(&self, f: &mut Film) -> Res<()> {
        if f.shots.is_empty() { f.shots = self.shots(); return Ok(()); } let cuts = self.cuts(); let mut o = vec![];
        for s in std::mem::take(&mut f.shots) { let l: Vec<f64> = cuts.iter().map(|c| c.0).filter(|c| s.name == "game" && s.take.is_none() && *c > s.from + 1e-6 && *c < s.to - 0.05).collect(); if l.is_empty() { o.push(s); continue; } if s.speed.len() > 1 { return Err(format!("the shot from {} to {}: the game changes its camera in it, so its speed must be one number", s.from, s.to)); } let mut from = s.from; for to in l.into_iter().chain([s.to]) { o.push(Shot { from, to, ..s.clone() }); from = to; } } f.shots = o; Ok(())
    }
    /// The drive of one car, as if it had been recorded: places and turns are the scene's; wheels, springs, slip and smoke come from our car that is led along them, with the pedals and the steering of the scene
    pub fn drive(&self, tracks: &[&Track], drive: &Drive, damage: &Damage, land: &dyn Land, head: Take) -> Take {
        const H: f64 = 1. / 120.; const JUST: f64 = 1e-5; let mut v = Vehicle::new(drive, land); v.direct = true; let mut all: Vec<Moment> = vec![]; let n = (self.long / H).ceil() as usize; let mut now: Option<i32> = None; let (mut alone, mut new): (Option<Follower>, bool) = (None, false); let mut went: std::collections::HashMap<i32, Vec<(f64, V3, [V3; 3])>> = Default::default(); let com = add(v.com, [0., high(drive), 0.], 1.);
        // cars come, go and jump at the moments of keys, which are not our steps: a moment just before and one at the key
        let mut beats: Vec<(f64, bool)> = (0..=n).map(|i| (i as f64 * H, true)).collect(); for t in tracks { for l in [car::ACTIVE, car::VISIBLE, car::POS] { let q = &t.lines[l].0; for (i, k) in q.iter().enumerate().filter(|(i, k)| l != car::POS || *i > 0 && (q[i - 1].how == 0 || k.t - q[i - 1].t < 0.002)) { beats.extend([(if i > 0 { q[i - 1].t.max(k.t - JUST) } else { k.t - JUST }, false), (k.t, false)]); } } } beats.retain(|t| t.0 >= 0.); beats.sort_by(|a, b| a.0.total_cmp(&b.0)); beats.dedup_by(|a, b| { let same = a.0 - b.0 < 1e-7; b.1 |= same && a.1; same });
        for (t, whole) in beats {
            let Some((c, r)) = tracks.iter().find(|c| c.there(t)).and_then(|c| Some((c, c.ride(t)?))) else { now = None; alone = None; let mut m = Moment::of(t, 0., &v, damage); (m.pos, m.vel, m.ang, m.pedal, m.brake) = (add([v.pos[0], 0., v.pos[2]], [0., 1., 0.], -500.), [0.; 3], [0.; 3], [0.; 2], 0.); for w in &mut m.wheels { (w.smoke, w.touch, w.spot) = (0., false, None); } all.push(m); continue; };
            let near = |s: f64| c.ride(s).filter(|q| c.there(s) && len(sub(q.at, r.at)) < 0.9).map_or((r, t), |q| (q, s)); let ((a, ta), (b, tb)) = (near((t - H).max(0.)), near(t + H)); let span = (tb - ta).max(1e-9);
            let vel = mulk(sub(b.at, a.at), 1. / span); let d = times(facing(a.q, b.q), [-a.q[0], -a.q[1], -a.q[2], a.q[3]]); let s = len([d[0], d[1], d[2]]); let ang = if s < 1e-9 { [0.; 3] } else { mulk([d[0], d[1], d[2]], 2. * s.atan2(d[3]) / s / span) };
            let ax = axes(r.q); let put = |v: &mut Vehicle| { (v.q, v.vel, v.ang) = (r.q, add(vel, cross(ang, out([0.; 3], &ax, com)), 1.), ang); v.pos = out(r.at, &ax, com); v.turn(); };
            let gear = r.gear.clamp(-1, v.gears.len() as i32); let fresh = now != Some(c.id) || alone.is_none() && len(sub(out(r.at, &ax, com), v.pos)) > 3.; if fresh { alone = None; new = true; v.place(land, r.at, ax[2][0].atan2(ax[2][2]).to_degrees()); put(&mut v); let on = v.speed(); if on.abs() > 1. { v.rolling(on, if gear == 0 { 1 } else { gear }); } v.settle(land); now = Some(c.id); }
            let mode = c.mode(t); let way = if whole && matches!(mode, 1 | 2) { c.way(t) } else { None };
            if mode == 0 || mode > 3 || matches!(mode, 1 | 2) && whole && way.is_none() { alone = None; (v.lead, v.pace) = (false, None); } else if alone.is_none() && whole { alone = Some(Follower::default()); if new { new = false; put(&mut v); (v.vel, v.ang) = (mulk(v.z, c.thrown(t)), [0.; 3]); v.launched(); v.settle(land); } }
            if let Some(f) = alone.as_mut() {
                if whole { let input = if let Some(w) = &way { v.hands = None; f.step(&mut v, w, t, mode == 1, com) } else { (v.lead, v.pace) = (false, None); let p = r.pedals.unwrap_or([0.; 3]); Input { gas: p[0], brake: p[1], steer: p[2], hand: r.hand, ..Input::default() } }; for _ in 0..2 { v.step(land, input); } /* ours are half as long */ v.blows.clear(); }
                let m = Moment::of(t, 0., &v, damage); if c.free() { went.entry(c.id).or_default().push((t, out(v.pos, &[v.x, v.y, v.z], mulk(com, -1.)), [v.x, v.y, v.z])); } all.push(m); continue;
            }
            if whole { new = false; }
            if c.free() { went.entry(c.id).or_default().push((t, r.at, ax)); }
            put(&mut v); if whole { let p = r.pedals.unwrap_or([0.; 3]); if r.pedals.is_some() { v.hands = Some(if gear == 0 { 1 } else { gear }); } v.lost = 0.; v.step(land, Input { gas: p[0], brake: p[1], steer: p[2], hand: r.hand, ..Input::default() }); v.blows.clear(); put(&mut v); }
            let mut m = Moment::of(t, 0., &v, damage); if let Some(x) = r.rpm { m.rpm = x; } m.gear = if r.pedals.is_some() { gear } else { m.gear }; m.brake = r.pedals.is_some_and(|p| p[1] > 0.02) as u8 as f64; all.push(m);
        } if let Ok(mut g) = self.gone.write() { g.extend(went); } Take { all, ..head }
    }
    /// How far a wave of the shaking has come. The game adds chance to it 120 times a second; here the chance is the same every time, so that a film can be drawn twice
    fn phase(&self, l: &[Line], w: usize, k: usize, t: f64) -> f64 {
        let n = (t * 120.) as usize; let (mut p, mut seed) = (0., (w * 3 + k) as u32 * 7919 + 1); for i in 0..n { let s = i as f64 / 120.; let q = |j: usize| l[eye::SHAKE].num(w * 4 + j, s).unwrap_or(0.); let pace = (100.531 - 0.392699) * q(0) * 0.01 + 0.392699; seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); let chance = (seed >> 8) as f64 / 16777216.; p += pace / 120. * (1. + q(1) * 0.01 * chance); } p + (t - n as f64 / 120.) * ((100.531 - 0.392699) * l[eye::SHAKE].num(w * 4, t).unwrap_or(0.) * 0.01 + 0.392699)
    }
}

/// How high the origin of a car's model is over a level road when it stands on its springs. The scenes give the place on the road (measured: 14 cars of a scene, 0 to 3 cm)
pub fn high(drive: &Drive) -> f64 {
    struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    let mut v = Vehicle::new(drive, &Flat); v.place(&Flat, [0.; 3], 0.); for _ in 0..360 { v.step(&Flat, Input { hand: true, ..Input::default() }); } v.world(mulk(v.com, -1.))[1]
}

#[cfg(test)] mod tests {
    use super::*;
    fn line(k: &[(f64, u32, [f64; 3])]) -> Line { Line(k.iter().map(|(t, how, v)| Key { t: *t, how: *how, v: v.iter().map(|x| (*x as f32).to_bits()).collect() }).collect()) }
    #[test] fn keys_are_joined_as_in_the_game() {
        let k = |how| line(&[(0., how, [0.; 3]), (1., how, [8., 0., 0.]), (3., how, [16., 0., 0.])]); let x = |how, t| k(how).num(0, t).unwrap(); assert_eq!((x(0, 0.9), x(1, 0.5), x(3, 0.5), x(5, 0.5), x(1, 9.), x(1, -1.)), (0., 4., 1., 4., 16., 0.)); assert!((x(4, 0.5) - 7.).abs() < 1e-9);
        // a curve goes through its keys, and through a line of the third degree exactly
        let c = |t: f64| t * t * t - 2. * t * t + 3.; let l = line(&[0., 1., 2.5, 3.].map(|t| (t, 2, [c(t), 0., 0.]))); for t in [1., 1.7, 2.2, 2.4999] { assert!((l.num(0, t).unwrap() - c(t)).abs() < 1e-5, "{t}"); }
    }
    #[test] fn angles_mean_the_same() {
        for a in [[0.3, 1.1, -0.2], [-0.7, -2.9, 0.9]] { let ((sp, cp), (sy, cy), (sz, cz)) = (f64::sin_cos(a[0]), f64::sin_cos(a[1]), f64::sin_cos(a[2])); let m = axes(turn(a)); let to = [[sy * sp * sz + cz * cy, sz * cp, cy * sp * sz - cz * sy], [sy * sp * cz - sz * cy, cz * cp, cy * sp * cz + sz * sy], [sy * cp, -sp, cy * cp]]; for i in 0..3 { assert!(len(sub(m[i], to[i])) < 1e-9); } }
        let l = line(&[(0., 2, [0., 3.1, 0.]), (1., 2, [0., -3.1, 0.]), (2., 2, [0., -3.0, 0.])]); assert!(axes(l.turn(0.5).unwrap())[2][2] < -0.99, "the short way round"); assert!(len(sub(axes(l.turn(1.).unwrap())[2], axes(turn([0., -3.1, 0.]))[2])) < 1e-6);
    }
    /// Needs the game
    #[test] fn every_scene_is_read_to_its_end() {
        let Some(game) = crate::data::find_game() else { return }; let p = Pack::open(&game.join("Install/cutscenes.sp")).unwrap(); let all: Vec<Entry> = root(&p).unwrap().into_iter().filter(|e| e.is("CUTR")).collect(); let named = names(&game).unwrap(); assert_eq!(named.iter().map(|n| n.1).collect::<Vec<_>>(), (0..all.len() as i32).collect::<Vec<_>>()); let mut cars = 0; let list = crate::people::rows(&game).unwrap(); let (mut crew, mut foot, mut clips) = (0, 0, 0);
        for (i, e) in all.iter().enumerate() {
            let b = e.read(&p).unwrap(); let at = find(&b, b"CTSN", 0).unwrap(); let (id, mut s, n) = Scene::read(&b[at..]).unwrap(); assert_eq!(id, i as i32); let more = u32_(&b, at + n) as usize; assert!(at + n + 4 + more <= b.len(), "{}", named[i].0); assert!(s.long > 1. && s.long < 300.); cars += s.cars().count();
            for (from, to, _) in s.cuts() { let m = (from + to) / 2.; assert!(s.view(m, 1.8, &|_| None).is_some_and(|v| v.fov > 0.5 && v.fov < 130.), "{} at {m}", named[i].0); } for t in s.tracks.iter().flat_map(|t| &t.lines) { assert!(t.0.windows(2).all(|w| w[0].t <= w[1].t), "{}: keys in order", named[i].0); }
            // who sits in the cars, who is on foot and with which animations
            s.name = i.to_string(); s.cargo(&b[at..], n).unwrap(); clips += s.clips(); for c in s.cars() { for p in c.crew().into_iter().flatten() { assert!(list.iter().any(|r| r.1 == crate::people::TANNER + p), "{}: person {p}", named[i].0); crew += 1; } }
            for (id, who) in s.people() { assert!(crate::people::row(&who, &list).is_some(), "{}: nobody is called {who}", named[i].0); foot += 1; let mut t = 0.; while t < s.long { if let Some((at, a, _)) = s.walks(id, t) { assert!(at.iter().all(|x| x.is_finite()) && a.iter().all(|v| (len(*v) - 1.).abs() < 1e-3), "{} at {t}", named[i].0); } t += 1.; } }
        } assert_eq!(clips, 236); assert!(crew > 100 && foot > 50, "{crew} in cars, {foot} on foot"); println!("{crew} in cars, {foot} on foot, {clips} animations"); assert!(cars > 700, "{cars}"); for n in ["none", "-1", "88"] { assert!(Scene::open(&game, n).is_err()); } let s = Scene::open(&game, &named[66].0.to_uppercase()).unwrap(); assert_eq!((s.cuts().len(), s.casts().0.len(), s.casts().1.len()), (10, 3, 11)); let mut f = Film { shots: vec![Shot::new(1., 10., "game"), Shot::new(1., 10., "side")], ..Film::default() }; s.fill(&mut f).unwrap(); assert_eq!(f.shots.len(), 5); assert!(f.shots.windows(2).take(3).all(|w| w[0].to == w[1].from));
        // cameras that look at another camera or a person point at it (71 and 65, measured in the running game)
        for (scene, t, to) in [("71", 5., 40), ("71", 9., 40), ("65", 5., 2)] { let s = Scene::open(&game, scene).unwrap(); let v = s.view(t, 1.8, &|id| s.stands(id, t)).unwrap(); let (p, _) = s.stands(to, t).unwrap(); let c = dot(norm(sub(v.look, v.eye)), norm(sub(p, v.eye))); assert!(c > 0.9, "scene {scene} at {t}: {c}"); }
        // a damaged file is refused, it does not crash
        let b = all[66].read(&p).unwrap(); let b = &b[find(&b, b"CTSN", 0).unwrap()..]; for n in (0..5000).step_by(7) { assert!(Scene::read(&b[..n]).is_err()); } let mut b = b.to_vec(); b[16] = 99; assert!(Scene::read(&b).is_err());
    }
    #[test] fn axes_give_their_turn_back() { for i in 0..2000 { let q = turn([i as f64 * 0.37, i as f64 * 1.13, i as f64 * 2.71]); let b = facing(q, quat(&axes(q))); assert!((0..4).all(|k| (q[k] - b[k]).abs() < 1e-6), "{i}: {q:?} {b:?}"); } }
    /// Needs the game: every raven of the scenes sits, looks about and flies off when it is told to, never by itself
    #[test] fn ravens_fly_when_they_are_told() {
        let Some(game) = crate::data::find_game() else { return }; let f = crate::people::story(&game, &[crate::people::RAVEN]).unwrap(); let w = f[0].story.clone().unwrap(); let g = w.graph.as_ref().unwrap(); assert_eq!((f.len(), w.frame.len(), f[0].tris.len()), (1, 59, 5358)); let (off, mut n, mut flew, mut seen) = (crate::moves::sum("TRIGGER_TAKEOFF"), 0, 0, [0; 14]);
        for (_, i) in names(&game).unwrap() { let s = Scene::open(&game, &i.to_string()).unwrap(); for (id, _) in s.people().into_iter().filter(|p| p.1.starts_with("Raven")) { n += 1; let told = s.told(id); for (from, to) in s.comes(id) {
            let own: Vec<_> = told.iter().filter(|q| q.0 >= from - 1e-6 && q.0 < to).map(|q| (q.0 - from, q.1)).collect(); let up = own.iter().find(|q| q.1 == off).map(|q| q.0); let all = g.run(id as u32, to - from, &own, &|_| false);
            for (k, b) in all.iter().enumerate() { seen[b.state] += 1; let t = k as f64 * 0.05; let far = len(b.way[1]); match up { Some(u) if t > u + 0.1 => { let gone = t - u; assert!(gone < 3. || far > 4. * gone, "scene {i} raven {id}: {far:.1} m in {gone:.1} s") } _ => assert!(far == 0. && (b.state == 0 || b.state > 5) || t + 0.1 > up.unwrap_or(1e9), "scene {i} raven {id} moves at {t}") } }
            if let Some(u) = up { flew += 1; if let Some(b) = all.last() { println!("scene {i} raven {id}: off at {u:.1} s, {:.0} m far and {:.1} m up after {:.1} s", b.way[1][2], b.way[1][1], to - from - u); } }
            for b in &all { let p = w.frame.pose((g.clip(b.state), b.part[1] * g.clip(b.state).long), None); assert!(p.iter().flatten().all(|x| x.is_finite())); }
        } } }
        println!("{n} ravens, {flew} fly off, states {seen:?}"); assert_eq!(n, 50); assert!(flew > 30 && seen[6..13].iter().all(|x| *x > 0));
    }
    /// Needs the game: where one camera goes over into the next the picture never jumps, begins with the first and ends with the second
    #[test] fn cameras_go_over_into_each_other() {
        let Some(game) = crate::data::find_game() else { return }; let mut n = 0;
        for (name, i) in names(&game).unwrap() { let s = Scene::open(&game, &i.to_string()).unwrap(); let Some(l) = s.choice() else { continue }; for w in l.0.windows(2).filter(|w| w[0].how != 0 && w[0].v[0] != w[1].v[0] && w[1].t > w[0].t) {
            n += 1; let (a, b) = (w[0].t, w[1].t.min(s.long)); let (one, two) = (w[0].v[0] as i32, w[1].v[0] as i32); let see = |t: f64| s.view(t, 1.8, &|id| s.stands(id, t)).unwrap(); let lens = |id: i32, t: f64| s.lens(id, t, &|k| s.stands(k, t)).unwrap();
            let m = (a + b) / 2.; let k = s.on(m).unwrap().1.unwrap().1; let (p, q, v) = (lens(one, m), lens(two, m), see(m)); assert!(len(sub(v.eye, ease(p.0, q.0, k))) < 1e-9); println!("{i} {name}: {a:.2}-{b:.2} s, camera {one} to {two}, how {}, {:.2} m and {:.1} degrees apart", w[0].how, len(sub(p.0, q.0)), clamp(dot(p.1[2], q.1[2]), -1., 1.).acos().to_degrees());
            let e = 1e-4; for (t, id) in [(a + e, one), (b - e, two)] { let (v, c) = (see(t), lens(id, t)); assert!(len(sub(v.eye, c.0)) < 0.02 && dot(norm(sub(v.look, v.eye)), c.1[2]) > 0.99999, "{name} at {t}"); }
            if b + e < s.long { assert!(len(sub(see(b - e).eye, see(b + e).eye)) < 0.02, "{name}: a jump at {b}"); } assert!(!s.cuts().iter().any(|c| (c.0 - b).abs() < 1e-6), "{name}: a cut at {b}");
        } } assert_eq!(n, 5);
    }
    /// Needs the game: the scene's place of a car is the road under it, and our car led along it keeps its wheels there
    #[test] fn cars_stand_on_the_ground() {
        let Some(game) = crate::data::find_game() else { return }; let s = Scene::open(&game, "66").unwrap(); let g = crate::data::garage(&game).unwrap(); let land = crate::collision::World::new(crate::data::map(&game).unwrap().collision(|_| true).unwrap()); let (own, rest) = s.casts(); let mut all = vec![]; let mut touch = (0, 0);
        for l in std::iter::once(own).chain(rest.into_iter().map(|c| vec![c])) {
            let (id, _, body, _) = l[0].car(); let m = g.load(id, body).unwrap(); let t = s.drive(&l, &m.drive, &Damage::new(&m.panels, &m.drive), &land, Take { car: id, ..Take::default() }); assert!(t.all.windows(2).all(|w| w[0].t < w[1].t)); let mut far: Vec<f64> = vec![];
            for c in &l { let mut t = 0.; while t < s.long { if let Some(r) = c.ride(t).filter(|_| c.there(t)) { if let Some(h) = land.ground(r.at[0], r.at[2], r.at[1] + 1.5) { far.push(r.at[1] - h.h); } } t += 0.1; } } far.sort_by(f64::total_cmp); let seen: Vec<&Moment> = t.all.iter().filter(|m| m.pos[1] > -400.).collect(); let n = seen.iter().map(|m| m.wheels.iter().filter(|w| w.touch).count()).sum::<usize>();
            let top = seen.iter().map(|m| len(m.vel)).fold(0., f64::max) * 3.6; let smoke = seen.iter().flat_map(|m| &m.wheels).map(|w| w.smoke).sum::<f64>() / seen.len() as f64 / 4.; assert!(top < 200., "no speed out of a jump: {top}"); assert!(smoke < 0.3, "the wheels roll: {smoke}"); println!("car{} number {id}: {:.3} m over the ground, wheels that touch {:.0} %, up to {top:.0} km/h, smoke {smoke:.2}", l[0].id, far[far.len() / 2], n as f64 / seen.len() as f64 / l.len().max(1) as f64 * 25. * l.len() as f64); all.push(far[far.len() / 2].abs()); touch = (touch.0 + n, touch.1 + seen.len() * 4);
        } all.sort_by(f64::total_cmp); println!("the middle one {:.3} m", all[all.len() / 2]); assert!(all[all.len() / 2] < 0.05, "{all:?}"); assert!(touch.0 as f64 > touch.1 as f64 * 0.8, "{touch:?}");
    }
    /// Cars of modes 1 and 2 drive with their own physics and stay near their way. How near the game's own cars are: compare/scenes.py
    #[test] fn cars_drive_behind_their_points() {
        let Some(game) = crate::data::find_game() else { return }; let g = crate::data::garage(&game).unwrap(); let land = crate::collision::World::new(crate::data::map(&game).unwrap().collision(|_| true).unwrap()); let mut all = vec![];
        for n in ["60", "65", "66"] { let s = Scene::open(&game, n).unwrap(); for c in s.cars().filter(|c| c.free()) {
            let (id, _, body, _) = c.car(); let m = g.load(id, body).unwrap(); s.drive(&[c], &m.drive, &Damage::new(&m.panels, &m.drive), &land, Take { car: id, ..Take::default() });
            let l = s.gone.read().unwrap(); let mut far: Vec<f64> = l[&c.id].iter().filter(|p| matches!(c.mode(p.0), 1 | 2)).map(|p| len(sub(p.1, c.ride(p.0).unwrap().at))).collect(); assert!(far.iter().all(|d| d.is_finite())); if far.is_empty() { continue; } far.sort_by(f64::total_cmp); println!("scene {n} car{}: middle {:.2} m, worst {:.2}", c.id, far[far.len() / 2], far[far.len() - 1]); all.push(far[far.len() / 2]);
        } } all.sort_by(f64::total_cmp); assert!(all.len() > 12 && all[all.len() / 2] < 1. && all[all.len() / 2] > 0.001, "behind the points, but not nailed to them: {all:?}");
    }
}
