//! The roads the game's own traffic drives on: media/san_franciscoAI.fchunk, AIRT/NONR/AIEX. Layout: ../../FORMATS.md, "Roads for traffic"; read from Driver.exe (0x906DC0-0x907490, 0x910AE0), confirmed on the file (`check roads`).
use crate::{math::*, pack::{f32_, u16_, u32_, root, Pack, Res}};
use std::{collections::HashMap, path::Path};

/// A strip along the road. mid: metres to the right of its middle line, way: 1 cars along the road, 2 cars against it, 3 people on foot, 0 anything else
#[derive(Clone, Copy, Debug)] pub struct Lane { pub mid: f64, pub wide: f64, pub way: u8 }
/// A point of the middle line: how far along, place, and the curve that leads to the next one
struct Knot { s: f64, p: V3, c: [V3; 3] }
/// Where the road ends: which road is next and which end of it (0 its beginning, 1 its end)
pub type Next = (u32, u8);
/// parts: from which metre which lanes. plain: roads that simply go on; met: roads behind a crossing
pub struct Road { pub name: String, pub long: f64, knots: Vec<Knot>, parts: Vec<(f64, u32)>, pub plain: [Vec<Next>; 2], pub met: [Vec<Next>; 2], pub tunnel: bool }
/// corner: for each end of each road the number of the crossing and which of its two directions it belongs to; none: no lights
#[derive(Default)] pub struct Roads { pub roads: Vec<Road>, sets: Vec<Vec<Lane>>, corner: HashMap<(u32, u8), (u32, u8)>, /* the crossings with lights: number, middle, first direction */ signs: Vec<(u32, V3, V3)>, near: HashMap<(i32, i32), Vec<(u32, f32)>>, /* which cars drive on a road: for each road a table of model and weight */ fast: Vec<f64>, mix: Vec<u8>, odds: Vec<Vec<(u32, f64)>> }
const FIELD: f64 = 60.;

impl Roads {
    pub fn read(game: &Path) -> Res<Roads> { crate::pack::guarded("Roads", || Roads::parse(&game.join("media/san_franciscoAI.fchunk"))) }
    fn parse(file: &Path) -> Res<Roads> {
        let s = Pack::open(file)?; let r = root(&s)?; let d = r.iter().find(|e| e.is("AIRT")).ok_or("no roads")?.down(&s, &["NONR", "AIEX"])?.read(&s)?; let d = &d[..]; let list = |slot: usize| (u32_(d, slot) as usize, u32_(d, slot + 4) as usize);
        let (n, at) = list(0x50); let (_, segs) = list(0x58); let (_, curves) = list(0x60); let (_, points) = list(0x68); let (_, along) = list(0x70); let (n_sets, sets) = list(0x108); let (_, lanes) = list(0x110); let (_, names) = list(0x178); let (_, plain) = list(0xC0); let (_, met) = list(0xC8);
        let v = |o: usize| [0, 4, 8].map(|k| f32_(d, o + k) as f64);
        let sets: Vec<Vec<Lane>> = (0..n_sets).map(|i| { let o = sets + i * 8; (0..u16_(d, o + 2) as usize).map(|k| { let o = lanes + (u16_(d, o) as usize + k) * 16; let (a, b) = (f32_(d, o) as f64, f32_(d, o + 4) as f64); Lane { mid: (a + b) / 2., wide: b - a, way: d[o + 8] } }).collect() }).collect();
        let mut roads = vec![];
        for i in 0..n {
            let o = at + i * 0x34; let first = u16_(d, o + 0x18) as usize; let (mut knots, mut parts, mut s): (Vec<Knot>, Vec<(f64, u32)>, f64) = (vec![], vec![], 0.);
            for k in 0..d[o + 0x26] as usize {
                let q = segs + (first + k) * 0x50; let (curve, point, dist, n) = (u16_(d, q + 0x38) as usize, u16_(d, q + 0x3A) as usize, u16_(d, q + 0x3C) as usize, d[q + 0x40] as usize); parts.push((s, u16_(d, q + 0x34) as u32)); let from = s;
                for j in 0..=n { s = from + f32_(d, along + (dist + j) * 4) as f64 - f32_(d, along + dist * 4) as f64; let c = if j < n { let q = curves + (curve + j) * 0x30; [v(q), v(q + 16), v(q + 32)] } else { [[0.; 3]; 3] }; if j < n || k + 1 == d[o + 0x26] as usize { knots.push(Knot { s, p: v(points + (point + j) * 16), c }); } }
            }
            if knots.len() < 2 { return Err(format!("road {i} without a shape")); }
            let next = |list: usize, first: usize, count: usize| [0, 1].map(|e| (0..d[o + count + e] as usize).map(|k| { let x = u16_(d, list + (u16_(d, o + first + 2 * e) as usize + k) * 4); ((x & 0x7FFF) as u32, (x >> 15) as u8) }).filter(|q| (q.0 as usize) < n).collect::<Vec<_>>());
            roads.push(Road { name: crate::pack::text(&d[names + u16_(d, o + 0x1C) as usize..]), long: s, knots, parts, plain: next(plain, 4, 0x1E), met: next(met, 8, 0x20), tunnel: d[o + 0x2A] & 2 == 0 });
        }
        // the set of free driving is known by its models; for each stretch of a road it names a table of weights (0x916510, 0x916870)
        let ((n_kinds, kinds), (_, spool), (n_ways, ways), (_, groups), (_, records), (_, ranges), (_, pairs)) = (list(0x118), list(0x120), list(0x88), list(0xE8), list(0x128), list(0x158), list(0x160));
        let kind = (0..n_kinds).find(|i| { let o = kinds + i * 28; let mut l: Vec<u32> = (0..u16_(d, o + 14) as usize).map(|k| u16_(d, spool + 2 * (u16_(d, o + 4) as usize + k)) as u32).collect(); l.sort(); l == crate::traffic::MODELS }).ok_or("no traffic for free driving")?; let kind = d[kinds + kind * 28 + 24] as usize;
        let mut votes: Vec<std::collections::BTreeMap<u8, usize>> = vec![Default::default(); n]; for i in 0..n_ways { let o = ways + i * 0x24; if let Some(v) = votes.get_mut(u16_(d, o + 4) as usize) { let first = u16_(d, groups + u16_(d, o + 0x12) as usize * 12 + 8) as usize; *v.entry(d[records + (first + kind) * 0x14 + 0xD]).or_default() += 1; } }
        let (n_fast, speeds) = list(0x80); let mut quick: Vec<std::collections::BTreeMap<u8, usize>> = vec![Default::default(); n]; for i in 0..n_ways { let o = ways + i * 0x24; let k = u32_(d, o + 0x14) as usize + kind; if let Some(v) = quick.get_mut(u16_(d, o + 4) as usize) { if k < n_fast { *v.entry(d[speeds + k]).or_default() += 1; } } }
        let fast = quick.iter().map(|v| v.iter().max_by_key(|q| q.1).map_or(15., |q| *q.0 as f64)).collect();
        let mut used: Vec<u8> = vec![]; let mix: Vec<u8> = votes.iter().map(|v| { let best = v.iter().max_by_key(|q| q.1).map_or_else(|| used.first().copied().unwrap_or(0), |q| *q.0); used.iter().position(|u| *u == best).unwrap_or_else(|| { used.push(best); used.len() - 1 }) as u8 }).collect();
        let odds = used.iter().map(|k| { let o = ranges + *k as usize * 12; let first = u32_(d, o) as usize; (0..u32_(d, o + 4) as usize).map(|j| pairs + (first + j) * 8).map(|o| (u32_(d, o), f32_(d, o + 4) as f64)).filter(|q| q.1 > 0.).collect() }).collect();
        let mut r = Roads { roads, sets, corner: HashMap::new(), signs: vec![], near: HashMap::new(), mix, odds, fast }; r.crossings(); for i in 0..n { let mut s = 0.; while s < r.roads[i].long { let p = r.at(i as u32, s).0; r.near.entry(((p[0] / FIELD).floor() as i32, (p[2] / FIELD).floor() as i32)).or_default().push((i as u32, s as f32)); s += 12.; } } Ok(r)
    }
    /// Ends of roads that know of one another make a crossing. With three or more it gets lights: those that lie along the first one, and the rest
    fn crossings(&mut self) {
        let n = self.roads.len(); let mut group: Vec<usize> = (0..2 * n).collect(); fn top(g: &mut [usize], mut i: usize) -> usize { while g[i] != i { g[i] = g[g[i]]; i = g[i]; } i }
        for (i, r) in self.roads.iter().enumerate() { for e in 0..2 { for q in &r.met[e] { let (a, b) = (top(&mut group, 2 * i + e), top(&mut group, 2 * q.0 as usize + q.1 as usize)); group[a] = b; } } }
        let mut all: HashMap<usize, Vec<usize>> = HashMap::new(); for i in 0..2 * n { if !self.roads[i / 2].met[i % 2].is_empty() { all.entry(top(&mut group, i)).or_default().push(i); } }
        for (k, ends) in all { let ends: Vec<usize> = ends.into_iter().filter(|e| self.drives(*e as u32 / 2)).collect(); if ends.len() < 3 { continue; } let way = |e: usize| { let r = (e / 2) as u32; let t = self.at(r, if e % 2 == 0 { 0. } else { self.roads[e / 2].long }).1; norm([t[0], 0., t[2]]) }; let first = way(ends[0]); let mid = mulk(ends.iter().map(|e| self.at((e / 2) as u32, if e % 2 == 0 { 0. } else { self.roads[e / 2].long }).0).fold([0.; 3], |a, p| add(a, p, 1.)), 1. / ends.len() as f64); let sides: Vec<u8> = ends.iter().map(|e| (dot(way(*e), first).abs() < 0.7) as u8).collect(); self.signs.push((k as u32, mid, first)); for (e, s) in ends.iter().zip(sides) { self.corner.insert(((e / 2) as u32, (e % 2) as u8), (k as u32, s)); } }
    }
    /// Which models drive on a road, and how often each
    pub fn odds(&self, r: u32) -> &[(u32, f64)] { self.mix.get(r as usize).and_then(|k| self.odds.get(*k as usize)).map_or(&[], |v| v) }
    pub fn drives(&self, r: u32) -> bool { self.roads[r as usize].parts.iter().any(|p| self.sets[p.1 as usize].iter().any(|l| matches!(l.way, 1 | 2))) }
    /// Place and direction of the middle line
    pub fn at(&self, r: u32, s: f64) -> (V3, V3) {
        let k = &self.roads[r as usize].knots; let i = k.partition_point(|q| q.s <= s).clamp(1, k.len() - 1) - 1; let q = &k[i]; let t = clamp(s, 0., k[k.len() - 1].s) - q.s; let [a, b, c] = q.c;
        (std::array::from_fn(|j| q.p[j] + t * (a[j] + t * (b[j] + t * c[j]))), norm(std::array::from_fn(|j| a[j] + t * (2. * b[j] + 3. * t * c[j]))))
    }
    /// The same, so many metres to the right of the middle line
    pub fn beside(&self, r: u32, s: f64, x: f64) -> (V3, V3) { let (p, t) = self.at(r, s); (add(p, right(t), x), t) }
    /// How far along a road a place is and how far to the right, near s. Before the beginning it is less than 0
    pub fn along(&self, r: u32, s: f64, p: V3) -> (f64, f64) { let long = self.roads[r as usize].long; let mut s = clamp(s, 0., long); let mut out = (s, 0.); for _ in 0..4 { let (q, t) = self.at(r, s); let d = sub(p, q); out = (s + dot(d, t), dot(d, right(t))); s = clamp(out.0, 0., long); } out }
    pub fn lanes(&self, r: u32, s: f64) -> &[Lane] { let p = &self.roads[r as usize].parts; &self.sets[p[p.partition_point(|q| q.0 <= s).max(1) - 1].1 as usize] }
    /// The lane of this kind closest to a place across the road
    pub fn lane(&self, r: u32, s: f64, way: u8, x: f64) -> Option<Lane> { self.lanes(r, s).iter().filter(|l| l.way == way && l.wide > 1.2).min_by(|a, b| (a.mid - x).abs().total_cmp(&(b.mid - x).abs())).copied() }
    /// What cars may do at the end of a road: every next road with a lane that leads away
    pub fn ways(&self, r: u32, end: u8) -> Vec<Next> { let q = &self.roads[r as usize]; q.plain[end as usize].iter().chain(&q.met[end as usize]).copied().filter(|n| self.lane(n.0, if n.1 == 0 { 1. } else { self.roads[n.0 as usize].long - 1. }, if n.1 == 0 { 1 } else { 2 }, 0.).is_some()).collect() }
    /// What the light shows to one of the two directions: 0 red, 1 green, 2 yellow. They take turns, with a moment for clearing between them
    fn shows(k: u32, side: u8, time: f64) -> u32 { let t = (time + (k % 97) as f64 * 0.7 - side as f64 * 13.).rem_euclid(26.); if t < 10. { 1 } else if t < 12. { 2 } else { 0 } }
    /// Green for this end of a road?
    pub fn green(&self, r: u32, end: u8, time: f64) -> bool { self.corner.get(&(r, end)).is_none_or(|(k, side)| Roads::shows(*k, *side, time) == 1) }
    /// The crossings around a place for the shaders: x, z, the first direction, what it shows and what the other one shows
    pub fn signs(&self, at: V3, time: f64) -> Vec<f32> { let mut near: Vec<_> = self.signs.iter().map(|s| (len(sub(s.1, at)), s)).filter(|s| s.0 < 420.).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); near.iter().take(24).flat_map(|(_, (k, p, d))| [p[0] as f32, p[2] as f32, d[0] as f32, d[2] as f32, Roads::shows(*k, 0, time) as f32, Roads::shows(*k, 1, time) as f32]).collect() }
    pub fn lights(&self, r: u32, end: u8) -> bool { self.corner.contains_key(&(r, end)) }
    /// Points of roads around a place
    pub fn around(&self, x: f64, z: f64, reach: f64) -> Vec<(u32, f64)> { let c = |v: f64| (v / FIELD).floor() as i32; let mut all = vec![]; for i in c(x - reach)..=c(x + reach) { for j in c(z - reach)..=c(z + reach) { if let Some(l) = self.near.get(&(i, j)) { all.extend(l.iter().map(|q| (q.0, q.1 as f64))); } } } all }
    /// How fast people drive here, m/s: the game's own table (0x90D9C0), 59 speeds for each stretch, one for every set of traffic
    pub fn speed(&self, r: u32) -> f64 { self.fast.get(r as usize).copied().unwrap_or(15.) }
}
/// Level, to the right of a direction
pub fn right(t: V3) -> V3 { norm([-t[2], 0., t[0]]) }
/// A smooth way from one place and direction to another
#[derive(Clone)] pub struct Bow { p: [V3; 4], pub long: f64 }
impl Bow {
    pub fn new(a: V3, ta: V3, b: V3, tb: V3) -> Bow { let k = len(sub(b, a)) * 0.4; let mut q = Bow { p: [a, add(a, ta, k), add(b, tb, -k), b], long: 0. }; let mut last = a; for i in 1..=16 { let p = q.point(i as f64 / 16.).0; q.long += len(sub(p, last)); last = p; } q.long = q.long.max(0.1); q }
    fn point(&self, t: f64) -> (V3, V3) { let u = 1. - t; let p = &self.p; let w = [u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t]; let v = [u * u, 2. * u * t, t * t]; (std::array::from_fn(|k| (0..4).map(|i| p[i][k] * w[i]).sum()), norm(std::array::from_fn(|k| (0..3).map(|i| (p[i + 1][k] - p[i][k]) * v[i]).sum::<f64>() + if k == 2 { 1e-9 } else { 0. }))) }
    pub fn at(&self, s: f64) -> (V3, V3) { self.point(clamp(s / self.long, 0., 1.)) }
}
