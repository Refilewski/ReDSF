//! The roads the game's own traffic drives on: media/san_franciscoAI.fchunk, AIRT/NONR/AIEX. Layout: docs/FORMATS.md, "Roads for traffic"; read from Driver.exe (0x906DC0-0x907490, 0x910AE0), confirmed on the file (`check roads`).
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
/// A pavement along a road: how far from its middle line it begins (right of it above 0), at both ends, and the link at each end
struct Walk { road: u32, x: [f64; 2], link: [Option<usize>; 2] }
/// How two pavements go on into each other at a crossing: the line in eight pieces, and for each end the road, which end of it and on which side
pub struct Link { pub line: Vec<V3>, pub ends: [(u32, u8, f64); 2] }
/// A piece of pavement: one curve of a road from s to s, or one of the eight pieces of a link
pub struct Slab { pub a: V3, pub b: V3, pub on: On, /* the roads it belongs to */ pub of: [u32; 2] }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum On { Road { r: u32, s: [f64; 2], x: f64 }, Link { k: usize, part: usize } }
/// corner: for each end of each road the number of the crossing and which of its two directions it belongs to; none: no lights
#[derive(Default)] pub struct Roads { pub roads: Vec<Road>, sets: Vec<Vec<Lane>>, corner: HashMap<(u32, u8), (u32, u8)>, /* the times of each crossing with lights, by its number: lengths of the four phases, where in the round it begins */ clock: Vec<([f64; 4], f64)>, /* the crossings with lights: number, middle, first direction */ signs: Vec<(u32, V3, V3)>, near: HashMap<(i32, i32), Vec<(u32, f32)>>, /* which cars drive on a road: for each road a table of model and weight */ fast: Vec<f64>, mix: Vec<u8>, odds: Vec<Vec<(u32, f64)>>, outline: Outline, walks: Vec<Walk>, pub links: Vec<Link>, /* all pavements in pieces, as the game counts them */ pub slabs: Vec<Slab> }
const FIELD: f64 = 60.;
/// The outline of all roads, as the game keeps it for Shift and people: a grid of CELL metres; in each field the roads that touch it (crossings have numbers from 0x8000 on), their edges and the roads whose edges count with them
#[derive(Default)] pub struct Outline { from: [f64; 2], size: [usize; 2], cells: Vec<HashMap<u16, Side>> }
/// An edge goes from a to b: x, z, and the way in at that corner
#[derive(Default)] struct Side { edges: Vec<([f64; 4], [f64; 4])>, with: Vec<u16> }
const CELL: f64 = 350.;
impl Outline {
    /// AIEX, from +0x20 on: the least and the greatest corner, +0x40 the list of fields (offset, size), +0x48 how many of them. A field: +0x20 its corners, +0x24 its roads (0x20 bytes each: +0x10 edges, +0x14 the roads with it, +0x1A number, +0x1C how many of both). An edge of 8 bytes: what it is, two corners; those with 0x18 lie between two roads
    fn read(d: &[u8]) -> Outline {
        let f = |o: usize| f32_(d, o) as f64; let u = |o: usize| u32_(d, o) as usize; let (size, list) = ([d[0x48] as usize, d[0x49] as usize], u(0x40)); let corner = |o: usize| [0, 4, 8, 12].map(|k| f(o + k));
        let cells = (0..size[0] * size[1]).map(|i| { let o = u(list + i * 8); if o == 0 { return HashMap::new(); } (0..d[o + 0x29] as usize).map(|k| { let q = o + u(o + 0x24) + k * 0x20; let (corners, edges, with) = (o + u(o + 0x20), o + u(q + 0x10), o + u(q + 0x14)); let of = |e: usize, j: usize| corner(corners + d[e + j] as usize * 16);
            (u16_(d, q + 0x1A) as u16, Side { edges: (0..d[q + 0x1C] as usize).map(|j| edges + j * 8).filter(|e| d[*e] & 0x18 == 0).map(|e| (of(e, 1), of(e, 2))).collect(), with: (0..d[q + 0x1D] as usize).map(|j| u16_(d, with + j * 2) as u16).collect() }) }).collect() }).collect();
        Outline { from: [f(0x20), f(0x28)], size, cells }
    }
    /// The edges that count for a place on this road
    fn edges(&self, road: u16, x: f64, z: f64) -> Vec<&([f64; 4], [f64; 4])> {
        let near = |v: f64, k: usize| { let i = (((v - 174. - self.from[k]) / CELL).max(0.) as usize).min(self.size[k] - 1); [i, if i + 1 < self.size[k] { i + 1 } else { i.saturating_sub(1) }] }; if self.cells.is_empty() { return vec![]; } let (a, b) = (near(x, 0), near(z, 1));
        let cells = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| &self.cells[b[j] * self.size[0] + a[i]]); let Some(with) = cells.iter().find_map(|c| c.get(&road)).map(|s| &s.with) else { return vec![] };
        cells.iter().flat_map(|c| with.iter().filter_map(|r| c.get(r))).flat_map(|s| &s.edges).collect()
    }
    /// The nearest edge seen from a place on this road: metres to it (less than 0 outside), the place on it, the way in
    fn edge(&self, road: u16, x: f64, z: f64) -> Option<(f64, [f64; 2], [f64; 2])> {
        let mut best = f64::MAX; let mut out = None;
        for (a, b) in self.edges(road, x, z) {
            let d = [b[0] - a[0], b[1] - a[1]]; let l = d[0] * d[0] + d[1] * d[1]; let t = if l > 0. { ((x - a[0]) * d[0] + (z - a[1]) * d[1]) / l } else { 0. }; let k = clamp(t, 0., 1.); let q = [a[0] + d[0] * k, a[1] + d[1] * k]; let far = (x - q[0]).hypot(z - q[1]);
            if far < best { best = far; let n = if t < 0. { [a[2], a[3]] } else if t > 1. { [b[2], b[3]] } else { [d[1], -d[0]] }; let m = n[0].hypot(n[1]).max(1e-9); let n = [n[0] / m, n[1] / m]; out = Some((if (x - q[0]) * n[0] + (z - q[1]) * n[1] > 0. { far } else { -far }, q, n)); }
        } out
    }
}


impl Roads {
    pub fn read(game: &Path) -> Res<Roads> { crate::pack::guarded("Roads", || Roads::parse(&game.join("media/san_franciscoAI.fchunk"))) }
    fn parse(file: &Path) -> Res<Roads> {
        let s = Pack::open(file)?; let r = root(&s)?; let d = r.iter().find(|e| e.is("AIRT")).ok_or("no roads")?.down(&s, &["NONR", "AIEX"])?.read(&s)?; let d = &d[..]; let list = |slot: usize| (u32_(d, slot) as usize, u32_(d, slot + 4) as usize);
        let (n, at) = list(0x50); let (_, segs) = list(0x58); let (_, curves) = list(0x60); let (_, points) = list(0x68); let (_, along) = list(0x70); let (n_sets, sets) = list(0x108); let (_, lanes) = list(0x110); let (_, names) = list(0x178); let (_, plain) = list(0xC0); let (_, met) = list(0xC8);
        let v = |o: usize| [0, 4, 8].map(|k| f32_(d, o + k) as f64);
        // the lights (0x100, 64 bytes each; 0x90B650 adds up the phases): one for each end of a road that has one, the end at +0x34 (a connection), the four phases at +0x20, where its round begins at +0x30.
        // In the file all 1908 have 10, 3, 10, 3 s; +0x30 is 0 or -13, and the ends of one crossing mix both: it is the direction, not a delay of the crossing (2026-12-31)
        let lights: HashMap<(u32, u8), ([f64; 4], f64)> = { let (n, at) = list(0x100); (0..n).map(|i| { let o = at + i * 64; let c = u16_(d, o + 0x34); (((c & 0x7FFF) as u32, (c >> 15) as u8), ([0, 4, 8, 12].map(|k| f32_(d, o + 0x20 + k) as f64), f32_(d, o + 0x30) as f64)) }).collect() };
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
        // and the tractors and tow trucks by the set "Chapter 1" (its name as a number): that of free driving has none
        let heavy = (0..n_kinds).find(|i| u32_(d, kinds + i * 28) == 0xAE88E83B).map(|i| d[kinds + i * 28 + 24] as usize); let table = |k: u8| { let o = ranges + k as usize * 12; let first = u32_(d, o) as usize; (0..u32_(d, o + 4) as usize).map(|j| pairs + (first + j) * 8).map(|o| (u32_(d, o), f32_(d, o + 4) as f64)).filter(|q| q.1 > 0.).collect::<Vec<_>>() };
        let mut votes: Vec<std::collections::BTreeMap<u8, usize>> = vec![Default::default(); n]; let mut large: Vec<std::collections::BTreeMap<u8, usize>> = votes.clone(); for i in 0..n_ways { let o = ways + i * 0x24; if let Some(v) = votes.get_mut(u16_(d, o + 4) as usize) { let first = u16_(d, groups + u16_(d, o + 0x12) as usize * 12 + 8) as usize; *v.entry(d[records + (first + kind) * 0x14 + 0xD]).or_default() += 1; if let Some(h) = heavy { *large[u16_(d, o + 4) as usize].entry(d[records + (first + h) * 0x14 + 0xD]).or_default() += 1; } } }
        let (n_fast, speeds) = list(0x80); let mut quick: Vec<std::collections::BTreeMap<u8, usize>> = vec![Default::default(); n]; for i in 0..n_ways { let o = ways + i * 0x24; let k = u32_(d, o + 0x14) as usize + kind; if let Some(v) = quick.get_mut(u16_(d, o + 4) as usize) { if k < n_fast { *v.entry(d[speeds + k]).or_default() += 1; } } }
        let fast = quick.iter().map(|v| v.iter().max_by_key(|q| q.1).map_or(15., |q| *q.0 as f64)).collect();
        let mut used: Vec<(u8, Option<u8>)> = vec![]; let mix: Vec<u8> = votes.iter().zip(&large).map(|(v, h)| { let best = v.iter().max_by_key(|q| q.1).map_or_else(|| used.first().copied().unwrap_or((0, None)), |q| (*q.0, h.iter().max_by_key(|q| q.1).map(|q| *q.0))); used.iter().position(|u| *u == best).unwrap_or_else(|| { used.push(best); used.len() - 1 }) as u8 }).collect();
        let odds = used.iter().map(|(k, h)| { let mut l = table(*k); let h = h.map_or(vec![], table); let (sum, all) = (l.iter().map(|q| q.1).sum::<f64>(), h.iter().map(|q| q.1).sum::<f64>()); let big: Vec<_> = h.into_iter().filter(|q| crate::traffic::HEAVY.contains(&q.0)).collect(); let part = big.iter().map(|q| q.1).sum::<f64>() / all.max(1e-9); if part < 0.5 { l.extend(big.iter().map(|q| (q.0, q.1 / all * sum / (1. - part)))); } l }).collect();
        let mut r = Roads { roads, sets, corner: HashMap::new(), clock: vec![], signs: vec![], near: HashMap::new(), mix, odds, fast, outline: Outline::read(d), walks: vec![], links: vec![], slabs: vec![] }; r.pavements(d); r.crossings(&lights); for i in 0..n { let mut s = 0.; while s < r.roads[i].long { let p = r.at(i as u32, s).0; r.near.entry(((p[0] / FIELD).floor() as i32, (p[2] / FIELD).floor() as i32)).or_default().push((i as u32, s as f32)); s += 12.; } } Ok(r)
    }
    /// The game's own list of pavements (0xA8: 0x1C bytes: +0 the edge towards the road [cm], to the left of its middle line above 0, +4 road, +6 and +8 further edges in 0x78, +0x10 and +0x14 links at both ends) and of how they go on (0xB8: a pavement and the one it goes on into, each with 0x8000 for its far end)
    fn pavements(&mut self, d: &[u8]) {
        let list = |slot: usize| (u32_(d, slot) as usize, u32_(d, slot + 4) as usize); let ((n, at), (m, pairs), (_, edges)) = (list(0xA8), list(0xB8), list(0x78));
        // 1 m outside of the edge, 0x56DCA0
        let out = |x: f64| x + if x < 0. { -1. } else { 1. };
        let mut onto = vec![]; self.walks = (0..n).map(|i| { let o = at + i * 0x1C; let x = u16_(d, o) as i16 as f64 * 0.01; let more = d[o + 8] as usize; let y = if more > 0 { f32_(d, edges + (more - 1 + u16_(d, o + 6) as usize) * 8) as f64 } else { x };
            for e in [0, 1] { if let Some(l) = [0x10, 0x14].iter().map(|l| u16_(d, o + l + e * 2) as usize).find(|l| *l < m) { let q = [0, 2].map(|k| { let v = u16_(d, pairs + l * 4 + k); ((v & 0x7FFF) as usize, (v >> 15) as u8) }); let a = (i, e as u8); let b = if q[0] == a { q[1] } else { q[0] }; if b.0 < n && b != a { onto.push((a.min(b), a.max(b))); } } } Walk { road: u16_(d, o + 4) as u32, x: [-out(x), -out(y)], link: [None; 2] } }).collect();
        for w in &self.walks { let long = self.roads[w.road as usize].long; let side = |s: f64| w.x[0] + (w.x[1] - w.x[0]) * s / long; for k in self.roads[w.road as usize].knots.windows(2) { let s = [k[0].s, k[1].s]; self.slabs.push(Slab { a: self.beside(w.road, s[0], side(s[0])).0, b: self.beside(w.road, s[1], side(s[1])).0, on: On::Road { r: w.road, s, x: w.x[0] }, of: [w.road; 2] }); } }
        onto.sort(); onto.dedup(); for (k, ends) in onto.into_iter().map(|q| [q.0, q.1]).enumerate() {
            for (i, e) in ends { self.walks[i].link[e as usize] = Some(k); }
            let q = ends.map(|(i, e)| { let w = &self.walks[i]; let (p, t) = self.beside(w.road, if e == 0 { 0. } else { self.roads[w.road as usize].long }, w.x[e as usize]); (p, if e == 1 { t } else { mulk(t, -1.) }, (w.road, e, w.x[e as usize])) });
            // 0x56D400: the handles are as long as the way between their ends
            let (gap, turn) = (sub(q[0].0, q[1].0), sub(q[0].1, q[1].1)); let flat = |a: V3, b: V3| a[0] * b[0] + a[2] * b[2]; let (a, b, c) = (flat(turn, turn) - 1., 2. * flat(turn, gap), flat(gap, gap)); let root = b * b - 4. * a * c;
            let l = if a.abs() <= 1e-5 { [-c / b; 2] } else if root < 0. { [-1.; 2] } else { [(-b - root.sqrt()) / (2. * a), (-b + root.sqrt()) / (2. * a)] }; let (lo, hi) = (l[0].min(l[1]), l[0].max(l[1])); let t = if lo >= 0. { lo } else if hi >= 0. { hi } else { c.sqrt() * 0.65 };
            let c = [q[0].0, add(q[0].0, q[0].1, t), add(q[1].0, q[1].1, t), q[1].0]; let line: Vec<V3> = (0..=8).map(|i| { let u = i as f64 / 8.; let v = 1. - u; let w = [v * v * v, 3. * v * v * u, 3. * v * u * u, u * u * u]; std::array::from_fn(|j| (0..4).map(|i| c[i][j] * w[i]).sum()) }).collect();
            for part in 0..8 { if len(sub(line[part], line[part + 1])) > 1e-3 { self.slabs.push(Slab { a: line[part], b: line[part + 1], on: On::Link { k, part }, of: [q[0].2.0, q[1].2.0] }); } } self.links.push(Link { line, ends: q.map(|e| e.2) });
        }
    }
    /// Where the pavement on this side of a road goes on behind its end: which link, and whether it is walked from its last point to its first
    pub fn onward(&self, r: u32, e: u8, x: f64) -> Option<(usize, bool)> { let k = self.walks.iter().find(|w| w.road == r && (w.x[0] > 0.) == (x > 0.))?.link[e as usize]?; let l = &self.links[k]; let same = |q: &(u32, u8, f64)| q.0 == r && q.1 == e && (q.2 > 0.) == (x > 0.); if same(&l.ends[0]) { Some((k, false)) } else { same(&l.ends[1]).then_some((k, true)) } }
    /// Ends of roads that know of one another make a crossing. With three or more it gets lights: those that lie along the first one, and the rest
    fn crossings(&mut self, lights: &HashMap<(u32, u8), ([f64; 4], f64)>) {
        let n = self.roads.len(); let mut group: Vec<usize> = (0..2 * n).collect(); fn top(g: &mut [usize], mut i: usize) -> usize { while g[i] != i { g[i] = g[g[i]]; i = g[i]; } i }
        for (i, r) in self.roads.iter().enumerate() { for e in 0..2 { for q in &r.met[e] { let (a, b) = (top(&mut group, 2 * i + e), top(&mut group, 2 * q.0 as usize + q.1 as usize)); group[a] = b; } } }
        let mut all: HashMap<usize, Vec<usize>> = HashMap::new(); for i in 0..2 * n { if !self.roads[i / 2].met[i % 2].is_empty() { all.entry(top(&mut group, i)).or_default().push(i); } }
        for (_, ends) in all { let ends: Vec<usize> = ends.into_iter().filter(|e| self.drives(*e as u32 / 2)).collect(); let key = |e: usize| ((e / 2) as u32, (e % 2) as u8); let lit: Vec<usize> = ends.iter().copied().filter(|e| lights.contains_key(&key(*e))).collect(); if lit.is_empty() { continue; } // lights where the game has them
            let way = |e: usize| { let r = (e / 2) as u32; let t = self.at(r, if e % 2 == 0 { 0. } else { self.roads[e / 2].long }).1; norm([t[0], 0., t[2]]) }; let side = |e: usize| (lights[&key(e)].1 != 0.) as u8; let first = way(lit.iter().copied().find(|e| side(*e) == 0).unwrap_or(lit[0])); let mid = mulk(ends.iter().map(|e| self.at((e / 2) as u32, if e % 2 == 0 { 0. } else { self.roads[e / 2].long }).0).fold([0.; 3], |a, p| add(a, p, 1.)), 1. / ends.len() as f64);
            let k = self.clock.len() as u32; self.clock.push((lights[&key(lit[0])].0, 0.)); self.signs.push((k, mid, first)); for e in lit { self.corner.insert(key(e), (k, side(e))); } }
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
    /// What the light shows to one of the two directions: 0 red, 1 green, 2 yellow. Phase 0 green and 1 yellow for the first direction, 2 and 3 for the other (the game's times, `clock`)
    fn shows(&self, k: u32, side: u8, time: f64) -> u32 { let (p, from) = self.clock[k as usize]; let t = (time - from).rem_euclid(p.iter().sum::<f64>().max(1.)) - if side == 1 { p[0] + p[1] } else { 0. }; if (0. ..p[side as usize * 2]).contains(&t) { 1 } else if (0. ..p[side as usize * 2] + p[side as usize * 2 + 1]).contains(&t) { 2 } else { 0 } }
    /// Green for this end of a road?
    pub fn green(&self, r: u32, end: u8, time: f64) -> bool { self.corner.get(&(r, end)).is_none_or(|(k, side)| self.shows(*k, *side, time) == 1) }
    /// The crossings around a place for the shaders: x, z, the first direction, what it shows and what the other one shows
    pub fn signs(&self, at: V3, time: f64) -> Vec<f32> { let mut near: Vec<_> = self.signs.iter().map(|s| (len(sub(s.1, at)), s)).filter(|s| s.0 < 420.).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); near.iter().take(24).flat_map(|(_, (k, p, d))| [p[0] as f32, p[2] as f32, d[0] as f32, d[2] as f32, self.shows(*k, 0, time) as f32, self.shows(*k, 1, time) as f32]).collect() }
    /// Seconds of green left for this end of a road: 0 while it is closed, infinite without lights
    pub fn open(&self, r: u32, end: u8, time: f64) -> f64 { let Some((k, side)) = self.corner.get(&(r, end)) else { return f64::INFINITY }; let (p, from) = self.clock[*k as usize]; let t = (time - from).rem_euclid(p.iter().sum::<f64>().max(1.)) - if *side == 1 { p[0] + p[1] } else { 0. }; if (0. ..p[*side as usize * 2]).contains(&t) { p[*side as usize * 2] - t } else { 0. } }
    pub fn lights(&self, r: u32, end: u8) -> bool { self.corner.contains_key(&(r, end)) }
    /// Points of roads around a place
    pub fn around(&self, x: f64, z: f64, reach: f64) -> Vec<(u32, f64)> { let c = |v: f64| (v / FIELD).floor() as i32; let mut all = vec![]; for i in c(x - reach)..=c(x + reach) { for j in c(z - reach)..=c(z + reach) { if let Some(l) = self.near.get(&(i, j)) { all.extend(l.iter().map(|q| (q.0, q.1 as f64))); } } } all }
    /// The road a place lies on: of those at its height the one whose middle line is nearest
    pub fn under(&self, p: V3) -> Option<u32> { let mut all: Vec<(u32, f64)> = vec![]; for (r, s) in self.around(p[0], p[2], 60.) { let q = self.at(r, s).0; if (q[1] - p[1]).abs() < 8. { match all.iter_mut().find(|a| a.0 == r) { Some(a) => if len(sub(q, p)) < len(sub(self.at(r, a.1).0, p)) { a.1 = s; }, None => all.push((r, s)) } } }
        all.into_iter().filter_map(|(r, s)| { let q = self.at(r, clamp(self.along(r, s, p).0, 0., self.roads[r as usize].long)).0; ((q[1] - p[1]).abs() < 5.).then(|| (r, (q[0] - p[0]).hypot(q[2] - p[2]))) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0) }
    /// So many metres inside of the outline of the roads (0x7DD430): the same place when it is there already, otherwise beside the nearest edge
    pub fn within(&self, road: u32, p: V3, room: f64) -> V3 { let Some((far, q, n)) = self.outline.edge(road as u16, p[0], p[2]) else { return p }; if far > room { return p; } let n = if far.abs() < 0.0032 { n } else { [(p[0] - q[0]) / far, (p[2] - q[1]) / far] }; [q[0] + n[0] * room, p[1], q[1] + n[1] * room] }
    /// The first edge between two places on roads (0x7DDA70): the place on it and the way in
    pub fn sight(&self, (ra, a): (u32, V3), (rb, b): (u32, V3)) -> Option<([f64; 2], [f64; 2])> {
        let v = [b[0] - a[0], b[2] - a[2]]; let mut best = f64::MAX; let mut out = None;
        for (p, q) in self.outline.edges(ra as u16, a[0], a[2]).into_iter().chain(self.outline.edges(rb as u16, b[0], b[2])) {
            let d = [q[0] - p[0], q[1] - p[1]]; let c = d[1] * v[0] - v[1] * d[0]; if c.abs() < 1e-5 { continue; } let w = [a[0] - p[0], a[2] - p[1]]; let (s, k) = ((w[1] * d[0] - w[0] * d[1]) / c, (w[1] * v[0] - w[0] * v[1]) / c);
            if s < best && (0. ..=1.).contains(&s) && (0. ..=1.).contains(&k) { best = s; let l = d[0].hypot(d[1]); out = Some(([a[0] + v[0] * s, a[2] + v[1] * s], [d[1] / l, -d[0] / l])); }
        } out
    }
    /// The corner of the roads that hides one place from the other, and from there FREE metres into the road (0x7B6E90). None: nothing hides it, or only one straight edge
    pub fn corner(&self, a: (u32, V3), b: (u32, V3)) -> Option<[f64; 2]> {
        const FREE: f64 = 3.5; let (p, n) = self.sight(a, b)?; let (q, m) = self.sight(b, a)?; let c = n[0] * m[1] - n[1] * m[0]; if c.abs() < 1e-5 { return None; }
        let u = ((q[0] - p[0]) * m[0] + (q[1] - p[1]) * m[1]) / c; let at = [p[0] - n[1] * u, p[1] + n[0] * u]; let s = [n[0] + m[0], n[1] + m[1]]; let l = s[0].hypot(s[1]); let k = FREE / if l > 1e-3 { l } else { 1. }; Some([at[0] + s[0] * k, at[1] + s[1] * k])
    }
    /// A place beside the nearest edge when it is not at least `room` metres inside of the roads: the place on the edge and the way in
    pub fn beyond(&self, road: u32, p: V3, room: f64) -> Option<([f64; 2], [f64; 2])> { let (far, q, n) = self.outline.edge(road as u16, p[0], p[2])?; (far <= room).then(|| (q, if far.abs() < 0.0032 { n } else { [(p[0] - q[0]) / far, (p[2] - q[1]) / far] })) }
    /// Metres to the nearest edge of the roads, less than 0 outside
    pub fn room(&self, road: u32, p: V3) -> Option<f64> { self.outline.edge(road as u16, p[0], p[2]).map(|e| e.0) }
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
#[cfg(test)] mod tests { use super::*;
    /// A street 20 m wide that turns once: its inner corner is at 80, 20
    fn bent() -> Roads {
        let p = [[100., 0.], [0., 0.], [0., 20.], [80., 20.], [80., 100.], [100., 100.]]; let edges = (0..6).map(|i| { let (a, b) = (p[i], p[(i + 1) % 6]); let l = f64::hypot(b[0] - a[0], b[1] - a[1]); let n = [(b[1] - a[1]) / l, (a[0] - b[0]) / l]; ([a[0], a[1], n[0], n[1]], [b[0], b[1], n[0], n[1]]) }).collect();
        Roads { outline: Outline { from: [-500., -500.], size: [1, 1], cells: vec![HashMap::from([(7u16, Side { edges, with: vec![7] })])] }, ..Default::default() }
    }
    fn near(a: [f64; 2], b: [f64; 2]) { assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6, "{a:?} {b:?}"); }
    #[test] fn stays_inside_of_the_outline() {
        let r = bent(); let at = |x: f64, z: f64| { let p = r.within(7, [x, 5., z], 3.); assert_eq!(p[1], 5.); [p[0], p[2]] };
        near(at(40., 10.), [40., 10.]); near(at(40., 1.), [40., 3.]); near(at(40., -6.), [40., 3.]); near(at(40., 25.), [40., 17.]); assert!(r.room(7, [40., 0., 10.]) == Some(10.) && r.room(7, [40., 0., -6.]) == Some(-6.)); near(r.within(9, [1., 0., -9.], 3.).first_chunk::<2>().map(|c| [c[0], -9.]).unwrap(), [1., -9.]);
    }
    #[test] fn finds_the_corner_that_hides() {
        let r = bent(); let (a, b) = ((7, [60., 0., 10.]), (7, [90., 0., 60.])); let k = 80. + 3.5 * 0.5f64.sqrt(); near(r.corner(a, b).unwrap(), [k, 100. - k]); near(r.corner(b, a).unwrap(), [k, 100. - k]); near(r.sight(a, b).unwrap().0, [66., 20.]);
        assert!(r.corner(a, (7, [20., 0., 10.])).is_none() && r.sight(a, (7, [20., 0., 10.])).is_none(), "nothing between"); let out = (7, [60., 0., -10.]); assert!(r.corner(a, out).is_none(), "one straight edge"); near(r.sight(a, out).unwrap().1, [0., 1.]);
    }
}

#[cfg(test)]
mod lights {
    use super::*; use std::collections::HashSet;
    /// The game's phases: 10 s green and 3 s yellow for one direction, then the same for the other; a crossing that begins at -13 is half a round further
    #[test] fn phases_take_turns() {
        let mut r = Roads::default(); r.clock = vec![([10., 3., 10., 3.], 0.), ([10., 3., 10., 3.], -13.)];
        let at = |k, side, t| r.shows(k, side, t); assert_eq!([at(0, 0, 0.), at(0, 0, 9.9), at(0, 0, 10.), at(0, 0, 12.9), at(0, 0, 13.), at(0, 0, 25.9)], [1, 1, 2, 2, 0, 0]);
        assert_eq!([at(0, 1, 0.), at(0, 1, 13.), at(0, 1, 22.9), at(0, 1, 23.), at(0, 1, 25.9), at(0, 1, 26.)], [0, 1, 1, 2, 2, 0]);
        assert_eq!((at(1, 0, 0.), at(1, 1, 0.)), (0, 1), "begun 13 s earlier, the other direction has green");
        r.corner.insert((0, 1), (0, 1)); assert_eq!([r.open(0, 1, 13.), r.open(0, 1, 20.), r.open(0, 1, 23.), r.open(0, 1, 0.)], [10., 3., 0., 0.], "green left"); assert!(r.open(5, 0, 0.).is_infinite());
    }
    /// The lights stand where the game has them, and most crossings have both directions. Needs the game
    #[test] fn lights_where_the_game_has_them() {
        let Ok(game) = crate::data::need_game() else { return }; let r = Roads::read(&game).unwrap(); let both = (0..r.clock.len() as u32).filter(|k| { let s: HashSet<u8> = r.corner.values().filter(|c| c.0 == *k).map(|c| c.1).collect(); s.len() == 2 }).count();
        println!("{} crossings with lights, {} ends, {both} with both directions", r.clock.len(), r.corner.len()); assert!(r.corner.len() == 1362 && both * 10 > r.clock.len() * 7, "{} ends, {both} of {}", r.corner.len(), r.clock.len()); // 1362 of the 1908 are on roads for cars; each sits exactly on its end (checked 2026-12-31); the rest are on roads ours does not drive
    }
}

