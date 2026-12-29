//! The game's own animations: AGRA in Install/character_global.fchunk (docs/FORMATS.md, "Animations"). Here for the people on the street; the drivers, passengers and birds lie in the same block.
//! Read from Driver.exe: a track 0xBC96B0, the time of a key 0xBC9F40, a turn 0xBCC0B0, a place 0xBCBC10, from joints to the figure 0xBCA840.
use crate::{math::*, pack::{f32_, find, u16_, u32_, Res}};
use std::f64::consts::TAU;

type Quat = [f64; 4];
/// What one bone does, seen from the one it hangs on: when [s] and how it is turned, when and where it is
#[derive(Debug)] struct Track { turns: Vec<(f64, Quat)>, places: Vec<(f64, V3)> }
/// long: seconds, far: how many metres ahead one round of it goes. The last track is the way of the whole figure over the ground
#[derive(Debug)] pub struct Clip { pub long: f64, pub far: f64, tracks: Vec<Track> }
/// How somebody of one skeleton walks, runs and stands. bones: the one it hangs on, and the way back from the standing figure to the joint
pub struct Gait { pub woman: bool, pub walk: Clip, pub run: Clip, stand: Clip, /* the eight jumps aside and SCOLD */ acts: Vec<Clip>, /* everything else its skeleton can play, for films */ more: std::sync::Arc<Vec<(String, Clip)>>, bones: Frame }
/// Out of the way of a car, ahead first and then round by the right hand; and what somebody does after it, with his arms up
const ACTS: [&str; 9] = ["Avoid_N", "Avoid_NE", "Avoid_E", "Avoid_SE", "Avoid_S", "Avoid_SW", "Avoid_W", "Avoid_NW", "post_avoid_react"]; pub const SCOLD: usize = 8;

/// pace: m/s as the walk was recorded. walk, run: metres of one round, two steps
#[derive(Clone, Copy)] pub struct Steps { pub pace: f64, pub walk: f64, pub run: f64 }
impl Steps { pub fn round(&self, fast: f64) -> f64 { mix(self.walk, self.run, running(fast)) } }
/// 0 walks, 1 runs
fn running(fast: f64) -> f64 { clamp((fast - 2.) / 1.5, 0., 1.) }

/// 3 numbers of 15 bits; the fourth, the largest, is left out, and the lowest bits say which one it is and its sign
fn turn(b: &[u8], o: usize) -> Quat {
    let [x, y, z] = [0, 2, 4].map(|k| u16_(b, o + k) as i16 as i32); let big = if z & 1 == 1 { -16383. } else { 16383. }; let [p, q, r] = [x >> 1, y >> 1, z >> 1].map(|v| v as f64);
    unit(match (y & 1) * 2 | (x & 1) { 0 => [big, p, q, r], 1 => [p, big, q, r], 2 => [p, q, big, r], _ => [p, q, r, big] })
}
fn unit(q: Quat) -> Quat { let l = q.iter().map(|v| v * v).sum::<f64>().sqrt(); q.map(|v| v / l) }
/// Between two turns, the short way round
fn blend(a: Quat, b: Quat, k: f64) -> Quat { let s = if (0..4).map(|i| a[i] * b[i]).sum::<f64>() < 0. { -k } else { k }; unit([0, 1, 2, 3].map(|i| a[i] * (1. - k) + b[i] * s)) }
fn stiff([x, y, z, w]: Quat, at: V3) -> M4 { matrix([1. - 2. * (y * y + z * z), 2. * (x * y + z * w), 2. * (x * z - y * w)], [2. * (x * y - z * w), 1. - 2. * (x * x + z * z), 2. * (y * z + x * w)], [2. * (x * z + y * w), 2. * (y * z - x * w), 1. - 2. * (x * x + y * y)], at) }
/// The times of keys: one byte each, in 1/30 s; they begin again after 255
fn times(b: &[u8]) -> Vec<f64> { let (mut round, mut last) = (0, -1); b.iter().map(|t| { let mut t = *t as i32 + round; if t <= last { round += 256; t += 256; } last = t; t as f64 / 30. }).collect() }
fn at<T: Copy>(keys: &[(f64, T)], t: f64, mix: impl Fn(T, T, f64) -> T) -> Option<T> {
    let i = keys.partition_point(|k| k.0 <= t); let Some(b) = keys.get(i) else { return keys.last().map(|k| k.1) }; let Some(a) = i.checked_sub(1).map(|i| keys[i]) else { return Some(b.1) }; Some(mix(a.1, b.1, (t - a.0) / (b.0 - a.0)))
}

impl Clip {
    /// The clip of a state, by its name, in the graph `graph`. The name stands 0x40 bytes after the beginning of the state, and there how far on its clip is
    pub fn find(b: &[u8], graph: &str, name: &str) -> Res<Clip> {
        let mut o = find(b, format!("{graph}\0").as_bytes(), 0).ok_or(format!("no animations {graph}"))?; let what = format!("{name}\0");
        while let Some(n) = find(b, what.as_bytes(), o + 1) { o = n; if n % 16 == 0 && n >= 0x40 { let s = n - 0x40; if let Ok(c) = Clip::read(b, s + u32_(b, s) as usize) { return Ok(c); } } } Err(format!("no animation {graph}, {name}"))
    }
    /// Every clip in the file that this skeleton can play and that has a name, for films. Those with the name of an earlier one are left out
    pub fn all(b: &[u8], bones: &[(i32, Quat, V3)]) -> Vec<(String, Clip)> { Clip::fitting(b, bones, 0) }
    /// most: how many bones may be of another length. In many clips of the men of the story it is one
    pub fn fitting(b: &[u8], bones: &[(i32, Quat, V3)], most: usize) -> Vec<(String, Clip)> {
        let mut out: Vec<(String, Clip)> = vec![]; for n in (0x40..b.len().saturating_sub(64)).step_by(16) {
            let l = b[n..n + 48].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count(); if l < 3 || b[n + l] != 0 { continue; } let s = n - 0x40; let far = u32_(b, s) as usize; if far == 0 || far > b.len() - s { continue; }
            let name = String::from_utf8_lossy(&b[n..n + l]).to_string(); if out.iter().any(|q| q.0 == name) { continue; } let Ok(c) = Clip::read(b, s + far) else { continue }; if c.tracks.len() == bones.len() + 1 && bones.iter().enumerate().skip(1).filter(|(i, q)| (len(c.joint(*i, 0.).1) - len(q.2)).abs() >= 0.01).count() <= most { out.push((name, c)); }
        } out
    }
    /// One that lies by itself in a file, from its head on
    pub fn read(b: &[u8], o: usize) -> Res<Clip> {
        let bad = || "not a clip".to_string(); if o + 0x50 > b.len() { return Err(bad()); } let (long, size, n) = (f32_(b, o + 0x24) as f64, u32_(b, o + 0x34) as usize, u16_(b, o + 0x3A) as usize); let end = o.saturating_add(size); let up = |n: usize| n.next_multiple_of(4); let mut t = o + 0x50 + b[o + 0x3E] as usize * 8; let mut tracks = vec![];
        if !(1..=64).contains(&n) || !(long > 0. && long < 600.) || end > b.len() { return Err(bad()); }
        for _ in 0..n {
            if t + 24 > end { return Err(bad()); } let (q, p) = (u16_(b, t) as usize, u16_(b, t + 2) as usize); let [pt, qs, qt, ps] = [8, 12, 16, 20].map(|k| t + u32_(b, t + k) as usize); let next = t + 24 + up(q * 6) + 2 * up(p) * 3 + up(q + p);
            // keys that are not packed (+4 is 1) are in the program, but in no clip of this file
            if u16_(b, t + 4) != 0 || next > end || pt + p > next || qt + q > next || qs + q * 6 > next || ps + p * 6 > next { return Err(bad()); }
            tracks.push(Track { turns: times(&b[qt..qt + q]).into_iter().enumerate().map(|(i, s)| (s, turn(b, qs + 6 * i))).collect(), places: times(&b[pt..pt + p]).into_iter().enumerate().map(|(i, s)| (s, [0, 2, 4].map(|k| u16_(b, ps + 6 * i + k) as i16 as f64 / 4096.))).collect() }); t = next;
        }
        if t != end { return Err(bad()); } let mut c = Clip { long, far: 0., tracks }; c.far = c.joint(n - 1, long).1[2] - c.joint(n - 1, 0.).1[2]; Ok(c)
    }
    /// How far it takes the whole figure, seen from where it began
    pub fn whole(&self) -> V3 { let n = self.tracks.len() - 1; sub(self.joint(n, self.long).1, self.joint(n, 0.).1) }
    fn joint(&self, i: usize, t: f64) -> (Quat, V3) { let k = &self.tracks[i]; (at(&k.turns, t, blend).unwrap_or([0., 0., 0., 1.]), at(&k.places, t, ease).unwrap_or_default()) }
}

/// How somebody of a story stands: the parent of every bone and the way back from the standing figure to the joint
pub struct Frame { bones: Vec<(i32, M4)> }
impl Frame {
    pub fn new(bones: &[(i32, Quat, V3)]) -> Frame { Frame { bones: rest(bones) } }
    pub fn len(&self) -> usize { self.bones.len() } pub fn is_empty(&self) -> bool { self.bones.is_empty() }
    pub fn plays(&self, c: &Clip) -> bool { c.tracks.len() == self.bones.len() + 1 }
    /// For every bone a matrix from the standing figure to the posed one. The hips stand where the clip says: over the ground, or beside the marked place of a seat. was: what is still seen of the clip before, 0 to 1
    pub fn pose(&self, now: (&Clip, f64), was: Option<(&Clip, f64, f64)>) -> Vec<M4> {
        let mut all: Vec<M4> = Vec::with_capacity(self.bones.len());
        for (i, (up, _)) in self.bones.iter().enumerate() { let mut j = now.0.joint(i, now.1); if let Some((c, t, much)) = was { let o = c.joint(i, t); j = (blend(j.0, o.0, much), ease(j.1, o.1, much)); } let own = stiff(j.0, j.1); all.push(match usize::try_from(*up).ok().and_then(|u| all.get(u)) { Some(m) => mul(m, &own), None => own }); }
        all.iter().zip(&self.bones).map(|(m, b)| mul(m, &b.1)).collect()
    }
}

impl Gait {
    /// b: AGRA. bones: parent, turn and place of every bone of the skeleton, seen from the parent. which: another one of the three ways to walk
    pub fn new(b: &[u8], bones: &[(i32, Quat, V3)], female: bool, which: usize, more: std::sync::Arc<Vec<(String, Clip)>>) -> Res<Gait> {
        let (graph, walks, run) = if female { ("PedsFemale", ["walk_casual_01", "walk_casual_02", "walk_swagger_01"], "PHSprint") } else { ("PedsMale", ["walk_reg", "walk_swag", "walk_fast"], "Sprint") };
        let [walk, run, stand] = [walks[which % 3], run, "pause"].map(|n| Clip::find(b, graph, n)); let acts = ACTS.iter().map(|n| Clip::find(b, graph, n)).collect::<Res<Vec<_>>>()?; let g = Gait { woman: female, walk: walk?, run: run?, stand: stand?, acts, more, bones: Frame::new(bones) };
        // the bones of the clip have to be the bones of the skeleton: just as long
        for c in [&g.walk, &g.run, &g.stand].into_iter().chain(&g.acts) { if c.tracks.len() != bones.len() + 1 { return Err(format!("{graph}: an animation of {} bones", c.tracks.len())); } for (i, q) in bones.iter().enumerate().skip(1) { let off = (len(c.joint(i, 0.).1) - len(q.2)).abs(); if off > 0.01 { return Err(format!("{graph}: bone {i} is {off:.3} m too long")); } } }
        if g.walk.far < 0.5 || g.run.far < 1. { return Err(format!("{graph}: nobody gets ahead")); } Ok(g)
    }
    /// For films: the number of an animation, for `long`, `way` and `acting`
    pub fn named(&self, name: &str) -> Option<usize> { ACTS.iter().position(|a| *a == name).or_else(|| self.more.iter().position(|m| m.0 == name).map(|i| i + ACTS.len())) }
    /// Names and seconds of all of them
    pub fn names(&self) -> Vec<(String, f64)> { ACTS.iter().zip(&self.acts).map(|(n, c)| (n.to_string(), c.long)).chain(self.more.iter().filter(|m| !ACTS.contains(&m.0.as_str())).map(|m| (m.0.clone(), m.1.long))).collect() }
    fn act(&self, i: usize) -> &Clip { if i < self.acts.len() { &self.acts[i] } else { &self.more[i - self.acts.len()].1 } }
    pub fn steps(&self) -> Steps { Steps { pace: self.walk.far / self.walk.long, walk: self.walk.far, run: self.run.far } }
    /// For every bone a matrix from the standing figure to the moving one, over the point on the ground where it is. phase: 0 to TAU, one round
    pub fn pose(&self, phase: f64, fast: f64, time: f64) -> Vec<M4> { self.acting(phase, fast, time, None) }
    pub fn frame(&self) -> &Frame { &self.bones }
    /// How long one of ACTS takes
    pub fn long(&self, act: usize) -> f64 { self.act(act).long }
    /// How far it has taken the figure, as seen from its beginning, and where it looks now
    pub fn way(&self, act: usize, t: f64) -> (V3, V3) { let c = self.act(act); let (q, p) = c.joint(c.tracks.len() - 1, t); let m = stiff(q, p); ([p[0], 0., p[2]], [m[8], 0., m[10]]) }
    /// act: one of ACTS and its seconds, over the walk from which it comes and into which it ends
    pub fn acting(&self, phase: f64, fast: f64, time: f64, act: Option<(usize, f64)>) -> Vec<M4> {
        let k = (phase / TAU).rem_euclid(1.); let (run, go) = (running(fast), clamp(fast / 0.8, 0., 1.)); let mut all: Vec<M4> = Vec::with_capacity(self.bones.bones.len());
        for (i, (up, _)) in self.bones.bones.iter().enumerate() {
            let mut j = self.walk.joint(i, k * self.walk.long); let mut with = |c: &Clip, t: f64, much: f64| if much > 0. { let o = c.joint(i, t); j = (blend(j.0, o.0, much), ease(j.1, o.1, much)); };
            with(&self.run, k * self.run.long, run); with(&self.stand, time.rem_euclid(self.stand.long), 1. - go); if let Some((a, t)) = act { let c = self.act(a); with(c, t, clamp((t / 0.12).min((c.long - t) / 0.2), 0., 1.)); } let own = stiff(j.0, j.1); all.push(match usize::try_from(*up).ok().and_then(|u| all.get(u)) { Some(m) => mul(m, &own), None => own });
        }
        all.iter().zip(&self.bones.bones).map(|(m, b)| mul(m, &b.1)).collect()
    }
}
/// The game's name of an event of a graph: the bytes of the text added up in four places (0xBC9340)
pub fn sum(name: &str) -> u32 { let mut s = [0u8; 4]; for (i, c) in name.bytes().enumerate() { s[i & 3] = s[i & 3].wrapping_add(c); } u32::from_le_bytes(s) }
/// A way from one state to another. event: what sets it off, otherwise the part of the clip from which on it is open
struct Link { event: Option<u32>, open: [f64; 2], odds: f64, goal: usize, soft: f64 }
struct State { clip: Clip, turns: bool, soft: f64, out: Vec<usize> }
/// A graph whose states are single clips, such as that of the ravens: which clip follows which is drawn by lot
pub struct Graph { states: Vec<State>, links: Vec<Link>, events: Vec<Link>, begin: usize }
/// One step of a graph. Every pair is the value before the step and after it. was: the state before, while it is still seen, and how much of it is
#[derive(Clone, Copy, Debug)] pub struct Beat { pub state: usize, pub part: [f64; 2], pub was: Option<(usize, [f64; 2], [f64; 2])>, pub way: [V3; 2] }
/// The game works graphs out 20 times a second (0x573C00)
pub const BEAT: f64 = 0.05;
impl Graph {
    /// skeleton: the four bytes at 0x28 of the skeleton, because birds near and far have graphs of one name
    pub fn read(b: &[u8], name: &str, skeleton: u32) -> Res<Graph> {
        let bad = || format!("the graph {name} is damaged"); let what = format!("{name}\0"); let word = |o: usize| -> Res<u32> { if o + 4 > b.len() { Err(bad()) } else { Ok(u32_(b, o)) } }; let real = |o: usize| word(o).map(|w| f32::from_bits(w) as f64);
        let mut from = 0; let n = loop { let o = find(b, what.as_bytes(), from).ok_or(format!("no graph {name}"))?; if o % 16 == 0 && word(o + 0x40)? == 0x80 && word(o + 0x3C)? == skeleton { break o; } from = o + 1; };
        let count = |k: usize| -> Res<usize> { let c = word(n + k)? as usize; if c > 256 { Err(bad()) } else { Ok(c) } }; let (many, ways, calls) = (count(0x24)?, count(0x28)?, count(0x2C)?);
        let links = |from: usize, count: usize| -> Res<Vec<Link>> { (0..count).map(|k| { let o = from + k * 0x40; let event = match word(o)? { 0 => None, 1 => Some(word(o + 8)?), k => return Err(format!("the graph {name} has a condition {k}, not read")) }; let goal = word(o + 0x28)? as usize; if goal >= many { return Err(bad()); } Ok(Link { event, open: if event.is_some() { [0.; 2] } else { [real(o + 8)?, real(o + 12)?] }, odds: real(o + 0x20)?, goal, soft: real(o + 0x30)? }) }).collect() };
        let (links, events) = (links(n + word(n + 0x44)? as usize, ways)?, links(n + word(n + 0x48)? as usize, calls)?); let (mut states, mut begin, mut o) = (vec![], None, n + 0x80);
        for k in 0..many {
            let at = o + word(o)? as usize; let clip = Clip::read(b, at)?; if word(o + 4)? != 0 && word(o + 8)? != 0 { return Err(format!("the graph {name} mixes clips, not read")); } if word(o + 0x60)? & 2 != 0 && begin.is_none() { begin = Some(k); }
            let out = (0..(word(o + 0x68)? as usize).min(64)).map(|j| word(o + 0x80 + 4 * j).and_then(|l| if l as usize >= ways { Err(bad()) } else { Ok(l as usize) })).collect::<Res<Vec<_>>>()?; states.push(State { clip, turns: b[at + 0x38] & 2 != 0, soft: real(at + 0x28)?, out }); o += word(o + 0x70)? as usize;
        } Ok(Graph { states, links, events, begin: begin.ok_or_else(bad)? })
    }
    pub fn clip(&self, i: usize) -> &Clip { &self.states[i].clip }
    /// All steps from the moment somebody appears. events: seconds from then on and what happens; still: is a clip of a scene played instead, so that he does not get ahead. The game's lots are not known: these are the same every time, so that a film can be drawn twice
    pub fn run(&self, seed: u32, long: f64, events: &[(f64, u32)], still: &dyn Fn(f64) -> bool) -> Vec<Beat> {
        let mut dice = seed.wrapping_mul(2654435761) ^ 0x5DEECE66; let mut lot = || { dice = dice.wrapping_mul(1664525).wrapping_add(1013904223); (dice >> 8) as f64 / 16777216. };
        let step = |i: usize, p: f64| { let s = &self.states[i]; let q = p + BEAT / s.clip.long; if q <= 1. { q } else if s.turns { q - 1. } else { 1. } };
        let (mut now, mut part, mut was, mut since, mut soft, mut way) = (self.begin, 0., None::<(usize, f64)>, f64::MAX, 0., [0.; 3]); let mut out = vec![]; let mut next = 0; for _ in 0..3 { lot(); }
        for k in 0..(long / BEAT).ceil() as usize + 1 {
            let t = k as f64 * BEAT; let mut beat = Beat { state: now, part: [part; 2], was: None, way: [way; 2] }; part = step(now, part); beat.part[1] = part; let share = |s: f64| if soft > 0. { clamp(1. - s / soft, 0., 1.) } else { 0. };
            if let Some((i, p)) = was { let q = step(i, p); beat.was = (since < soft).then(|| (i, [p, q], [share(since), share(since + BEAT)])); was = Some((i, q)); } since += BEAT;
            if !still(t) { let c = &self.states[now].clip; way = add(way, c.whole(), BEAT / c.long); } beat.way[1] = way; out.push(beat);
            // an event goes before the end of a clip (0x860790)
            let from = next; while next < events.len() && events[next].0 <= t + BEAT { next += 1; } let heard = |l: &&Link| l.odds > 0. && match l.event { Some(e) => events[from..next].iter().any(|q| q.1 == e), None => part >= l.open[0] && part <= l.open[1] };
            let mut open: Vec<&Link> = self.events.iter().filter(|l| l.goal != now).filter(heard).collect(); if open.is_empty() { open = self.states[now].out.iter().map(|i| &self.links[*i]).filter(heard).collect(); }
            let much: f64 = open.iter().map(|l| l.odds).sum(); let shrink = if open.len() > 1 && much > 1. { 1. / much } else { 1. }; let (luck, mut sum) = (lot(), 0.); let Some(l) = open.into_iter().find(|l| { sum += l.odds * shrink; luck <= sum }) else { continue };
            let both = self.states[now].turns && self.states[l.goal].turns; was = Some((now, part)); (soft, since) = (if l.soft < 0. { self.states[l.goal].soft } else { l.soft }, 0.); if !both { part = 0.; } now = l.goal;
        } out
    }
}
fn rest(bones: &[(i32, Quat, V3)]) -> Vec<(i32, M4)> {
    let mut all: Vec<M4> = vec![]; for (up, q, p) in bones { let own = stiff(*q, *p); all.push(match usize::try_from(*up).ok().and_then(|u| all.get(u)) { Some(m) => mul(m, &own), None => own }); }
    all.iter().zip(bones).map(|(m, b)| { let row = |k: usize| [m[k], m[k + 4], m[k + 8]]; let t = [m[12], m[13], m[14]]; let c = [0, 1, 2].map(|k| [m[k * 4], m[k * 4 + 1], m[k * 4 + 2]]); (b.0, matrix(row(0), row(1), row(2), c.map(|c| -dot(c, t)))) }).collect()
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn times_begin_again() { assert_eq!(times(&[0, 200, 10, 250, 5]).iter().map(|t| (t * 30.).round() as i32).collect::<Vec<_>>(), [0, 200, 266, 506, 517]); }
    #[test] fn the_largest_part_of_a_turn_is_left_out() {
        for (bits, want) in [([0i16, 0, 0], [1., 0., 0., 0.]), ([1, 0, 0], [0., 1., 0., 0.]), ([0, 1, 0], [0., 0., 1., 0.]), ([1, 1, 0], [0., 0., 0., 1.]), ([1, 1, 1], [0., 0., 0., -1.])] { let b: Vec<u8> = bits.iter().flat_map(|v| v.to_le_bytes()).collect(); assert_eq!(turn(&b, 0), want); }
    }
    /// As the skeleton stands, nothing of the figure moves
    #[test] fn a_standing_figure_stays() {
        let bones = [(-1, unit([0.1, 0.2, 0.3, 0.9]), [0., 0.9, 0.1]), (0, unit([0.5, -0.1, 0., 0.8]), [0.1, 0.3, 0.]), (1, unit([0., 0.7, 0.1, 0.7]), [0., 0.2, 0.2])]; let back = rest(&bones); let mut all: Vec<M4> = vec![];
        for (i, (up, q, p)) in bones.iter().enumerate() { let own = stiff(*q, *p); all.push(if *up < 0 { own } else { mul(&all[*up as usize], &own) }); let m = mul(&all[i], &back[i].1); for (k, v) in m.iter().enumerate() { assert!((v - (k % 5 == 0) as u8 as f64).abs() < 1e-9, "{m:?}"); } }
    }
}
