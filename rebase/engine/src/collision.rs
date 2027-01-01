//! City collision straight from the game's data (read by map.rs). From the former web version.
//! GRTD: 24x24 grid per 512 m cell -> fields halved (x and z in turn) -> tree of lines -> plane. GEPM: solid boxes.
use crate::math::*;
use std::collections::HashMap;

const CELL: f64 = 512.; const GRID: f64 = 24.; const VOID: i16 = 16000; const STEEP: f64 = 0.5; const BOX_CELL: f64 = 16.;
const ROAD: i32 = 5; pub const WALL: i32 = 64;
pub type P2 = [f64; 2];

/// Collision of one cell of the map. boxes: kind, centre, three axes, half sizes
pub struct CellData { pub min: P2, pub terrain: Vec<u8>, pub boxes: Vec<[f64; 16]>, /* boxes that a mission can take away: which, and the bit of their kind (map/hotspot.rs, DOORS) */ pub doors: Vec<(usize, u8)> }
/// A surface at a point: height, normal, type (-1: top of a box)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface { pub h: f64, pub n: V3, pub kind: i32 }
/// The wall a point is inside of. solid: no ground behind it, or the edge of the map
#[derive(Clone, Copy, Debug)]
pub struct Wall { pub depth: f64, pub n: V3, pub solid: bool }

pub struct Solid { /* the bit of its kind when a mission can take it away, else 0 */ pub door: u8, pub hull: Vec<P2>, pub lo: f64, pub hi: f64, c: V3, ax: [V3; 3], h: V3, pub top: Option<usize> } // top: the axis closest to vertical
impl Solid {
    /// Height of the top above a point, normal, and vertical thickness
    pub fn slab(&self, x: f64, z: f64) -> Option<(f64, V3, f64)> {
        let k = self.top?; let n = mulk(self.ax[k], sign(self.ax[k][1])); let p = add(self.c, n, self.h[k]);
        Some((p[1] - (n[0] * (x - p[0]) + n[2] * (z - p[2])) / n[1], n, 2. * self.h[k] / n[1]))
    }
    /// From which height to which it stands at one place
    pub fn column(&self, x: f64, z: f64) -> Option<(f64, f64)> {
        let d = [x - self.c[0], -self.c[1], z - self.c[2]]; let (mut lo, mut hi) = (-1e9f64, 1e9f64);
        for k in 0..3 { let (n, h) = (self.ax[k], self.h[k]); let at = d[0] * n[0] + d[1] * n[1] + d[2] * n[2]; if n[1].abs() < 1e-6 { if at.abs() > h { return None; } continue; } let (a, b) = ((-h - at) / n[1], (h - at) / n[1]); lo = lo.max(a.min(b)); hi = hi.min(a.max(b)); } (lo < hi).then_some((lo, hi))
    }
    /// How far a ball of radius r rolls along a line (d: 1 m long) until it touches. None: not within `long`, or it touches from the start
    fn stops(&self, from: V3, d: V3, long: f64, r: f64) -> Option<f64> {
        let q = sub(from, self.c); let (at, by) = (self.ax.map(|a| dot(q, a)), self.ax.map(|a| dot(d, a))); let mut t = 0.;
        for _ in 0..64 { let off = [0, 1, 2].map(|k| ((at[k] + by[k] * t).abs() - self.h[k]).max(0.)); let gap = len(off) - r; if gap < 1e-3 { return (t > 0.).then_some(t); } t += gap; if t >= long { return None; } }
        Some(t)
    }
    /// Is it in the way of something between two heights, at a place at its edge? A leaning box is not a column: under the ends of bridges lie blocks 30 m thick whose top is the road itself, and the sides of tunnels lean over it
    pub fn blocks(&self, x: f64, z: f64, floor: f64, roof: f64) -> bool {
        if self.hi < floor || self.lo > roof { return false; } if self.ax.iter().any(|a| a[1].abs() > 0.9999) { return true; } let (dx, dz) = (self.c[0] - x, self.c[2] - z); let l = dx.hypot(dz).max(1e-6);
        [0.02f64, 0.15, 0.4].iter().any(|k| self.column(x + dx / l * k.min(l), z + dz / l * k.min(l)).is_some_and(|(a, b)| b >= floor && a <= roof))
    }
    /// How steep its top is where one can drive up it: metres up for a metre along; 0 for a level one
    pub fn rise(&self) -> f64 { self.top.map_or(0., |k| { let y = self.ax[k][1].abs().min(1.); if y > 0.9999 { 0. } else { (1. - y * y).sqrt() / y } }) }
    /// A thin sloping slab, like a ramp
    pub fn thin(&self) -> bool { self.top.is_some_and(|k| self.h[k] < 2.) }
}

/// What the car and the camera ask about the world. The tests put in a flat plane or a single kerb.
pub trait Land {
    fn ground(&self, x: f64, z: f64, top: f64) -> Option<Surface>;
    /// Is there any collision data at this point
    fn known(&self, x: f64, z: f64) -> bool;
    fn wall(&self, x: f64, y: f64, z: f64) -> Option<Wall>;
    fn solids(&self, x: f64, z: f64, r: f64) -> Vec<&Solid>;
    /// Is there sea, and the way from the shore to it
    fn wet(&self, _x: f64, _z: f64) -> bool { false }
    fn shore(&self, _x: f64, _z: f64) -> V3 { [0.; 3] }
    /// How fast the ground at this place and height moves by itself: the deck of a truck
    fn moves(&self, _x: f64, _z: f64, _h: f64) -> V3 { [0.; 3] }
    /// How far a ball of 1 m gets from one point towards another until a box stops it; what stops it within the first metre does not count (0x7B5350)
    fn hit(&self, _from: V3, _to: V3) -> Option<f64> { None }
    /// Is there something narrow to drive onto near the car: then its whole underside is looked at, not only the corners
    fn narrow(&self) -> bool { false }
}

struct Cell { data: Vec<u8>, x: f64, z: f64, leaves: usize }
impl Cell {
    fn u16(&self, o: usize) -> u16 { u16::from_le_bytes([self.data[o], self.data[o + 1]]) }
    fn i16(&self, o: usize) -> i16 { self.u16(o) as i16 }
}
pub struct World { cells: HashMap<(i32, i32), Cell>, pub boxes: Vec<Solid>, grid: HashMap<(i32, i32), Vec<u32>>, pub sea: Option<std::sync::Arc<crate::water::Sea>>,
    /// For measurements only (`plate 1000` in a script): flat dry asphalt without an end at this height, the same as compare/plate.py puts into the original
    pub plate: std::sync::OnceLock<f64>,
    /// The kinds of doors that are away now
    open: std::sync::atomic::AtomicU8 }

/// Column and row of the 512 m cell; its corner is at 512 * key - 256
pub fn cell_key(x: f64, z: f64) -> (i32, i32) { (((x + 256.) / CELL).floor() as i32, ((z + 256.) / CELL).floor() as i32) }
fn slope(a: u16) -> f64 { let s = a as f64 / 65535.; if a & 1 == 1 { -s * s } else { s * s } } // component of the normal, sign in bit 0

impl World {
    pub fn new(cells: Vec<CellData>) -> World {
        let mut w = World { cells: HashMap::new(), boxes: vec![], grid: HashMap::new(), sea: None, plate: Default::default(), open: Default::default() };
        for c in cells {
            let nodes = u32::from_le_bytes(c.terrain[8..12].try_into().unwrap()) as usize; let [x, z] = c.min;
            w.cells.insert(cell_key(x, z), Cell { data: c.terrain, x, z, leaves: 0x2c + nodes * 2 }); let first = w.boxes.len(); for f in &c.boxes { w.add_box(f); } for (i, door) in &c.doors { w.boxes[first + i].door = *door; }
        }
        w
    }
    /// What the missions ask of PropSystem.DisablePropTypes: these kinds of doors are away, all others stand
    pub fn open(&self, kinds: u8) { self.open.store(kinds, std::sync::atomic::Ordering::Relaxed); }
    pub fn opened(&self) -> u8 { self.open.load(std::sync::atomic::Ordering::Relaxed) }
    pub fn has(&self, key: (i32, i32)) -> bool { self.cells.contains_key(&key) }

    /// The box projected on the ground as a rectangle or hull, plus its height range
    fn add_box(&mut self, f: &[f64; 16]) {
        let c = [f[1], f[2], f[3]]; let ax = [[f[4], f[5], f[6]], [f[7], f[8], f[9]], [f[10], f[11], f[12]]]; let h = [f[13], f[14], f[15]];
        let (mut pts, mut lo, mut hi) = (vec![], 1e9f64, -1e9f64);
        for s in 0..8 {
            let p = [0, 1, 2].map(|i| c[i] + (0..3).fold(0., |t, k| t + ax[k][i] * h[k] * if s >> k & 1 == 1 { 1. } else { -1. }));
            pts.push([p[0], p[2]]); lo = lo.min(p[1]); hi = hi.max(p[1]);
        }
        let edge = |i: usize| { let q = pts.iter().map(|p: &P2| p[i]); let (a, b) = (q.clone().fold(f64::MAX, f64::min), q.fold(f64::MIN, f64::max)); (a / BOX_CELL).floor() as i32..=(b / BOX_CELL).floor() as i32 };
        let id = self.boxes.len() as u32;
        for x in edge(0) { for z in edge(1) { self.grid.entry((x, z)).or_default().push(id); } }
        self.boxes.push(Solid { door: 0, hull: hull(pts), lo, hi, c, ax, h, top: (0..3).find(|&k| ax[k][1].abs() > 0.7) });
    }

    /// All surfaces above and below a point. None: off the map, or a hole.
    pub fn surfaces(&self, x: f64, z: f64, mut see: impl FnMut(Surface)) {
        let Some(c) = self.cells.get(&cell_key(x, z)) else { return };
        let (dx, dz) = (x - c.x, z - c.z);
        let (mut u, mut v) = (dx / CELL * GRID, dz / CELL * GRID); let mut i = (v.floor() * GRID + u.floor()) as usize;
        u %= 1.; v %= 1.;
        let mut across = false; let mut t;
        loop {
            t = c.u16(0x2c + i * 2);
            if t & 0x8000 == 0 { break; }
            let q = if across { &mut v } else { &mut u };
            *q *= 2.; let half = *q >= 1.; if half { *q -= 1.; }
            i += (t & 0x7fff) as usize + half as usize; across = !across;
        }
        if t == 0x7fff { return; }
        let leaf = c.leaves + t as usize * 64;
        for layer in 0..c.data[leaf + 17] as usize {
            let mut at = c.data[leaf + 20 + layer] as usize;
            loop {
                let o = leaf + at * 8;
                let side = c.i16(o + 2) as f64 * u + c.i16(o + 4) as f64 * v + c.i16(o + 6) as f64;
                let step = c.data[o + (side < 0.) as usize] as i8;
                at += step.unsigned_abs() as usize;
                if step <= 0 { break; }
            }
            let o = leaf + at * 8; let d = c.i16(o + 4);
            if d == VOID { continue; }
            let (gx, gz) = (slope(c.u16(o)), slope(c.u16(o + 2))); let ny = (1. - gx * gx - gz * gz).max(1e-6).sqrt();
            see(Surface { h: (-(d as f64) / 32. + gx * dx + gz * dz) / ny, n: [-gx, ny, -gz], kind: c.u16(o + 6) as i32 });
        }
    }
    fn at(&self, x: f64, z: f64) -> &[u32] { self.grid.get(&((x / BOX_CELL).floor() as i32, (z / BOX_CELL).floor() as i32)).map_or(&[], |v| v) }
}

impl Land for World {
    fn wet(&self, x: f64, z: f64) -> bool { self.sea.as_ref().is_some_and(|s| s.wet(x, z)) }
    fn shore(&self, x: f64, z: f64) -> V3 { self.sea.as_ref().map_or([0.; 3], |s| s.out(x, z)) }
    /// The highest drivable surface not above `top`
    fn ground(&self, x: f64, z: f64, top: f64) -> Option<Surface> {
        if let Some(&h) = self.plate.get() { if top >= h { return Some(Surface { h, n: [0., 1., 0.], kind: 5 }); } }
        let mut best: Option<Surface> = None;
        self.surfaces(x, z, |s| if (s.kind != WALL || s.n[1] > STEEP) && s.h <= top && best.is_none_or(|b| s.h > b.h) { best = Some(s); });
        for &i in self.at(x, z) { // top of a box: landings, ramps
            let b = &self.boxes[i as usize]; if b.door & self.opened() > 0 { continue; }
            if b.lo > top || best.is_some_and(|q| b.hi < q.h) { continue; }
            let Some((h, n, _)) = b.slab(x, z) else { continue };
            if h <= top && best.is_none_or(|q| h > q.h) && inside(&b.hull, x, z) { best = Some(Surface { h, n, kind: -1 }); }
        }
        best
    }
    fn hit(&self, from: V3, to: V3) -> Option<f64> {
        let way = sub(to, from); let long = len(way); if !(1e-5..=300.).contains(&long) { return None; } let d = mulk(way, 1. / long); let mut best = long; let n = (way[0].hypot(way[2]) / BOX_CELL).ceil().max(1.);
        for i in 0..n as usize { let p = add(from, way, (i as f64 + 0.5) / n); for b in self.solids(p[0], p[2], 1. + BOX_CELL / 2.) { if let Some(t) = b.stops(from, d, best, 1.) { if t > 1. { best = t; } } } }
        (best < long).then_some(best)
    }
    fn known(&self, x: f64, z: f64) -> bool { let mut any = false; self.surfaces(x, z, |_| any = true); any }
    /// GRTD walls are almost vertical (n.y = 0.1), so their upper part overlaps what is behind them
    fn wall(&self, x: f64, y: f64, z: f64) -> Option<Wall> {
        if self.plate.get().is_some_and(|h| y > h - 2.) { return None; }
        // the edge of the map: a cell with nothing beside it. A point outside looks from the closest cell
        const GAP: f64 = 3.; let (i, j) = cell_key(x, z);
        if let Some((i, j)) = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].map(|(a, b)| (i + a, j + b)).into_iter().find(|c| self.has(*c)) {
            let (x0, z0) = (i as f64 * CELL - 256., j as f64 * CELL - 256.);
            for (a, b, d, n) in [(-1, 0, x0 + GAP - x, [1., 0., 0.]), (1, 0, x - (x0 + CELL) + GAP, [-1., 0., 0.]), (0, -1, z0 + GAP - z, [0., 0., 1.]), (0, 1, z - (z0 + CELL) + GAP, [0., 0., -1.])] {
                if d > 0. && !self.has((i + a, j + b)) { return Some(Wall { depth: d, n, solid: true }); }
            }
        }
        let (mut best, mut solid): (Option<Wall>, bool) = (None, true);
        self.surfaces(x, z, |s| {
            if s.n[1] > STEEP && (s.h - y).abs() < 3. { solid = false; }
            if s.kind != WALL || s.n[1] > STEEP || s.h <= y { return; }
            let l = s.n[0].hypot(s.n[2]); let depth = (s.h - y) * s.n[1] / l;
            if best.is_none_or(|b| depth < b.depth) { best = Some(Wall { depth, n: [s.n[0] / l, 0., s.n[2] / l], solid: false }); }
        });
        // a wall over a road, like the face above the mouth of a tunnel: its plane goes on down to the asphalt, the wall itself does not. Looked for only on the road, so that no real wall is lost
        if let Some(b) = best.filter(|b| !solid && b.depth < 1.) { let mut road = false; self.surfaces(x, z, |s| road |= s.kind == ROAD && s.n[1] > STEEP && (s.h - y).abs() < 1.);
            if road && ![0.5, 0.9, 1.05].iter().any(|k| { let mut on = false; self.surfaces(x + b.n[0] * b.depth * k, z + b.n[2] * b.depth * k, |s| on |= s.kind == WALL && s.n[1] <= STEEP && s.h < y + 3.); on }) { return None; } }
        best.map(|b| Wall { solid, ..b })
    }
    fn solids(&self, x: f64, z: f64, r: f64) -> Vec<&Solid> {
        let span = |c: f64| ((c - r) / BOX_CELL).floor() as i32..=((c + r) / BOX_CELL).floor() as i32;
        let mut ids: Vec<u32> = vec![];
        for i in span(x) { for j in span(z) { for id in self.grid.get(&(i, j)).into_iter().flatten() { if !ids.contains(id) { ids.push(*id); } } } }
        let open = self.opened(); ids.iter().map(|&i| &self.boxes[i as usize]).filter(|b| b.door & open == 0).collect()
    }
}

pub fn hull(mut p: Vec<P2>) -> Vec<P2> {
    let turn = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let half = |list: &[P2]| {
        let mut h: Vec<P2> = vec![];
        for &q in list { while h.len() > 1 && turn(h[h.len() - 2], h[h.len() - 1], q) <= 1e-6 { h.pop(); } h.push(q); }
        h.pop(); h
    };
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let mut out = half(&p); p.reverse(); out.extend(half(&p)); out
}
pub fn inside(h: &[P2], x: f64, z: f64) -> bool {
    (0..h.len()).all(|i| { let (p, q) = (h[i], h[(i + 1) % h.len()]); (q[0] - p[0]) * (z - p[1]) - (q[1] - p[1]) * (x - p[0]) >= 0. })
}

/// First contact of a translating convex polygon with another polygon.
/// The moving polygon is supplied at its final position, with its displacement.
pub fn sweep(end: &[P2], other: &[P2], delta: P2) -> Option<(f64, Overlap)> {
    if end.len() < 3 || other.len() < 3 || delta[0].hypot(delta[1]) < 1e-8 { return None; }
    let span = |h: &[P2], n: P2| h.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
        let d = p[0] * n[0] + p[1] * n[1]; (lo.min(d), hi.max(d))
    });
    let (mut enter, mut leave) = (0f64, 1f64);
    for h in [end, other] { for i in 0..h.len() {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]); if l < 1e-8 { continue; }
        let n = [(b[1] - a[1]) / l, (a[0] - b[0]) / l];
        let ((a0, a1), (b0, b1)) = (span(end, n), span(other, n));
        let v = delta[0] * n[0] + delta[1] * n[1];
        // Shift the final projection back to the start of the movement.
        if v.abs() < 1e-10 { if a1 <= b0 || a0 >= b1 { return None; } continue; }
        let (u, w) = ((b0 - (a1 - v)) / v, (b1 - (a0 - v)) / v);
        enter = enter.max(u.min(w)); leave = leave.min(u.max(w));
        if enter >= leave { return None; }
    } }
    // Existing overlaps are handled by the ordinary contact solver.
    if enter <= 0. || enter >= 1. { return None; }
    let t = enter + (leave - enter).min(1e-5) * 0.5;
    let at: Vec<_> = end.iter().map(|p| [p[0] - (1. - t) * delta[0], p[1] - (1. - t) * delta[1]]).collect();
    overlap(&at, other).map(|o| (t, o))
}

pub struct Overlap { pub depth: f64, pub n: P2, pub at: P2 } // n: from b to a
/// Shallowest way out of polygon a from b
pub fn overlap(a: &[P2], b: &[P2]) -> Option<Overlap> {
    let span = |h: &[P2], n: P2| h.iter().fold((1e9f64, -1e9f64), |(l, g), p| { let d = p[0] * n[0] + p[1] * n[1]; (l.min(d), g.max(d)) });
    let mut best: Option<(f64, P2)> = None;
    for h in [a, b] { for i in 0..h.len() {
        let (p, q) = (h[i], h[(i + 1) % h.len()]); let l = (q[0] - p[0]).hypot(q[1] - p[1]);
        if l < 1e-4 { continue; }
        let n = [(q[1] - p[1]) / l, (p[0] - q[0]) / l]; let ((a0, a1), (b0, b1)) = (span(a, n), span(b, n));
        let (plus, minus) = (b1 - a0, a1 - b0); // way out towards +n or -n
        if plus <= 0. || minus <= 0. { return None; }
        let (d, m) = if plus <= minus { (plus, n) } else { (minus, [-n[0], -n[1]]) };
        if best.is_none_or(|b| d < b.0) { best = Some((d, m)); }
    } }
    let (depth, n) = best?;
    // point of contact: the corner deepest inside the other shape
    let deep = |h: &[P2], s: f64| h.iter().fold((-1e9, [0.; 2]), |m, p| { let d = s * (p[0] * n[0] + p[1] * n[1]); if d > m.0 { (d, *p) } else { m } }).1;
    let (pa, pb) = (deep(a, -1.), deep(b, 1.));
    let at = if inside(b, pa[0], pa[1]) { pa } else if inside(a, pb[0], pb[1]) { pb } else { [(pa[0] + pb[0]) / 2., (pa[1] + pb[1]) / 2.] };
    Some(Overlap { depth, n, at })
}

#[cfg(test)]
mod sweep_tests {
    use super::*;
    fn box_at(x: f64, z: f64, r: f64) -> Vec<P2> {
        vec![[x-r, z-r], [x+r, z-r], [x+r, z+r], [x-r, z+r]]
    }
    #[test] fn crossing_without_endpoint_overlap() {
        let end = box_at(0., 4., 0.5); let prop = box_at(0., 0., 0.1);
        assert!(overlap(&end, &prop).is_none());
        let (t, contact) = sweep(&end, &prop, [0., 8.]).unwrap();
        assert!((t - 0.425).abs() < 1e-5);
        assert!(contact.n[1] < -0.99 && contact.depth > 0.);
        assert!(sweep(&end, &box_at(2., 0., 0.1), [0., 8.]).is_none());
        assert!(sweep(&end, &prop, [0., 0.]).is_none());
    }
    #[test] fn diagonal_broad_phase_is_not_a_hit() {
        let end = box_at(4., 4., 0.5);
        assert!(sweep(&end, &box_at(0., 3., 0.1), [8., 8.]).is_none());
        assert!(sweep(&end, &box_at(0., 0., 0.1), [8., 8.]).is_some());
    }
}
