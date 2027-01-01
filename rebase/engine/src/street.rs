//! Fuller streets, a switch of beyond.rs: benches, plants, bins, tables of cafes and other things on the pavements where the game leaves them bare. The bay: sea.rs. The models are from Poly Haven (CC0), the plants our own (shapes/street.py).
//! Where something stands follows from the number of the road alone, so it is the same every time.
use crate::{collision::{hull, inside, overlap, Land, P2}, math::*, people::{Figure, Hand}, png, roads::Roads, roads::right, smoke::Random};

/// The models in street.bin, in its order. Their size: to the right, up, ahead (half, whole, half), m
pub const SIZES: [[f64; 3]; 9] = [[0.58, 0.89, 0.25], [0.46, 0.94, 0.28], [0.46, 1.39, 0.36], [0.89, 0.91, 0.29], [0.26, 0.57, 0.24], [0.37, 0.86, 0.86], [0.46, 1.51, 0.38], [0.46, 1.12, 0.22], [0.27, 0.46, 0.59]];
const BENCH: usize = 0; const PLANT: usize = 1; const TREE: usize = 2; const CANS: usize = 3; const BAG: usize = 4; const TABLE: usize = 5; const BOARD: usize = 6; const POWER: usize = 7; const CRATE: usize = 8;
/// The game's materials for the sound of a blow (FORMATS.md, "Props"): 31 solid metal, 41 solid plastic
pub const SOUNDS: [u8; 9] = [31, 41, 41, 31, 41, 31, 41, 31, 41];
/// Groups of things that stand beside each other, and how often of ten
const SETS: [(&[usize], usize); 6] = [(&[BENCH], 2), (&[PLANT, PLANT], 2), (&[TREE], 2), (&[CANS, BAG, BAG], 2), (&[BOARD, TABLE, TABLE], 1), (&[POWER, CRATE], 1)];
/// A group every so many metres; at most so many are drawn, the nearest ones, within so many metres
const EVERY: f64 = 13.; pub const MOST: usize = 64; pub const FAR: f64 = 110.;

pub fn figures() -> Result<Vec<Figure>, String> { let all = read(include_bytes!("../shapes/street.bin"), include_bytes!("../shapes/street.png"))?; if all.len() != SIZES.len() { return Err("street.bin has other shapes".into()); } Ok(all) }
/// The shapes of a file made by shapes/*.py. Each keeps only its own part of the picture: every model has a copy on the card
pub fn read(b: &[u8], picture: &[u8]) -> Result<Vec<Figure>, String> {
    let skin = png::read(picture)?; let mut at = 0; let mut u = || { let v = b.get(at..at + 4).map(|q| u32::from_le_bytes([q[0], q[1], q[2], q[3]])); at += 4; v.ok_or("a file of shapes is too short") }; let count = u()?; let mut all = vec![];
    for _ in 0..count { let (n, m) = (u()?, u()?); let mut raw: Vec<[f32; 8]> = vec![]; for _ in 0..n { let mut f = [0f32; 8]; for q in &mut f { *q = f32::from_bits(u()?); } raw.push(f); } let mut tris = vec![]; for _ in 0..m { tris.push(u()?); }
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]); for f in &raw { for c in 0..2 { lo[c] = lo[c].min(f[6 + c]); hi[c] = hi[c].max(f[6 + c]); } } let size = [skin.w as usize, skin.h as usize]; let cell = [size[0] / 8, size[1] / 8].map(|q| q.max(1)); let from: [usize; 2] = std::array::from_fn(|c| (lo[c].max(0.) * size[c] as f32) as usize / cell[c] * cell[c]); let to: [usize; 2] = std::array::from_fn(|c| (((hi[c] * size[c] as f32).ceil() as usize).div_ceil(cell[c]) * cell[c]).clamp(from[c] + 1, size[c]));
        let (w, h) = (to[0] - from[0], to[1] - from[1]); let px: Vec<u8> = (from[1]..to[1]).flat_map(|y| skin.px[(y * size[0] + from[0]) * 4..(y * size[0] + to[0]) * 4].iter().copied()).collect(); let own = png::Image { w: w as _, h: h as _, px };
        let verts = raw.iter().map(|f| ([f[0], f[1], f[2]], [f[3], f[4], f[5]], [(f[6] * size[0] as f32 - from[0] as f32) / w as f32, (f[7] * size[1] as f32 - from[1] as f32) / h as f32], [0, 0], 255)).collect();
        all.push(Figure { verts, tris, skin: own, bones: vec![(-1, [0.; 3]); 16], gait: None, hands: [Hand::plain(); 2], cry: 0, story: None, fit: [0.; 3] }); } Ok(all)
}

/// Something on the pavement. at: the middle of its foot while it stands. Knocked over it flies and lies
#[derive(Clone, Debug)] pub struct Item { pub id: u64, pub kind: usize, pub at: V3, pub turn: [V3; 3], vel: V3, spin: V3, /* 0 stands, 1 moves, 2 lies */ state: u8 }
impl Item {
    pub fn place(&self) -> M4 { matrix(self.turn[0], self.turn[1], self.turn[2], self.at) }
    fn mid(&self) -> V3 { add(self.at, self.turn[1], SIZES[self.kind][1] / 2.) }
    fn hull(&self) -> Vec<P2> { let [w, h, l] = SIZES[self.kind]; let m = self.mid(); let mut p = vec![]; for a in [-w, w] { for b in [-h / 2., h / 2.] { for c in [-l, l] { let q = add(add(add(m, self.turn[0], a), self.turn[1], b), self.turn[2], c); p.push([q[0], q[2]]); } } } hull(p) }
    /// How far its lowest corner is below its middle
    fn low(&self) -> f64 { let [w, h, l] = SIZES[self.kind]; (self.turn[0][1] * w).abs() + (self.turn[1][1] * h / 2.).abs() + (self.turn[2][1] * l).abs() }
    fn turned(&mut self, by: V3) { let a = len(by); if a < 1e-9 { return; } let n = mulk(by, 1. / a); let (s, c) = a.sin_cos(); for v in &mut self.turn { *v = add(add(mulk(*v, c), cross(n, *v), s), n, dot(n, *v) * (1. - c)); } let z = norm(self.turn[2]); let x = norm(cross(self.turn[1], z)); self.turn = [x, cross(z, x), z]; }
    /// A car at this speed goes into it
    fn hit(&mut self, vel: V3, from: V3) { let v = len(vel).min(30.); let d = sub(self.mid(), from); let d = norm([d[0], 0., d[2] + 1e-6]); self.vel = add(add(mulk(norm(vel), v * 0.85), d, v * 0.25), [0., 1., 0.], 1. + v * 0.16); self.spin = add(mulk(cross([0., 1., 0.], norm(vel)), v * 0.45), [0., 1., 0.], if self.id % 2 == 0 { v * 0.2 } else { -v * 0.2 }); self.state = 1; }
    fn fly(&mut self, land: &dyn Land, dt: f64) {
        let mut m = self.mid(); self.vel[1] -= 9.81 * dt; let next = add(m, self.vel, dt); if land.wall(next[0], next[1], next[2]).is_some() { (self.vel[0], self.vel[2]) = (-self.vel[0] * 0.3, -self.vel[2] * 0.3); } else { m = next; } self.turned(mulk(self.spin, dt));
        let floor = land.ground(m[0], m[2], m[1] + 0.6).map_or(-50., |g| g.h); let low = self.low(); if m[1] - low <= floor {
            m[1] = floor + low; if self.vel[1] < 0. { self.vel[1] *= -0.3; } let k = 1. - (dt * 3.5).min(1.); self.vel = [self.vel[0] * k, self.vel[1], self.vel[2] * k]; self.spin = mulk(self.spin, 1. - (dt * 4.).min(1.));
            // on to its nearest side
            let (i, _) = (0..3).map(|i| (i, self.turn[i][1].abs())).fold((0, 0.), |a, b| if b.1 > a.1 { b } else { a }); let up = mulk(self.turn[i], self.turn[i][1].signum()); let lean = cross(up, [0., 1., 0.]); self.spin = add(self.spin, lean, 14. * dt);
            if len(self.vel) < 0.35 && len(lean) < 0.05 && len(self.spin) < 0.6 { self.turned(lean); m[1] = floor + self.low(); self.state = 2; }
        }
        self.at = add(m, self.turn[1], -SIZES[self.kind][1] / 2.); if m[1] < -40. { self.state = 2; }
    }
}

/// Is there level ground and nothing else for a thing of this size. Returns the height
fn room(land: &dyn Land, p: V3, x: V3, z: V3, size: [f64; 3]) -> Option<f64> { fits(land, p, x, z, size).ok() }
/// The same, or why not: 0 no ground, 1 not level, 2 a wall, 3 a house or a thing
pub fn fits(land: &dyn Land, p: V3, x: V3, z: V3, [w, h, l]: [f64; 3]) -> Result<f64, usize> {
    let g = land.ground(p[0], p[2], p[1] + 1.).ok_or(0usize)?.h; if (g - p[1]).abs() > 0.5 { return Err(0); } let c: Vec<V3> = [[-w, -l], [w, -l], [w, l], [-w, l], [0., 0.]].iter().map(|q| add(add([p[0], g, p[2]], x, q[0] * 1.1), z, q[1] * 1.1)).collect();
    // a slope is level enough, a step is not: opposite corners lie as far above the middle as below it
    let Some(e) = c.iter().map(|q| land.ground(q[0], q[2], g + 1.).map(|k| k.h - g)).collect::<Option<Vec<f64>>>() else { return Err(1) }; if (e[0] + e[2]).abs() > 0.05 || (e[1] + e[3]).abs() > 0.05 || e.iter().any(|d| d.abs() > 0.22) { return Err(1); } let low = e.iter().copied().fold(0., f64::min); if c.iter().any(|q| [0.3, 0.9].iter().any(|y| land.wall(q[0], g + y, q[2]).is_some_and(|w| w.solid || w.depth < 1.2))) { return Err(2); }
    let own = hull(c[..4].iter().map(|q| [q[0], q[2]]).collect()); if land.solids(p[0], p[2], w.max(l) + 1.).iter().any(|b| b.hi > g + 0.1 && b.lo < g + h && (overlap(&own, &b.hull).is_some() || inside(&b.hull, p[0], p[2]))) { return Err(3); } Ok(g + low)
}
/// What stands on the pavements of a road. taken: is there already a thing of the game
pub fn along(roads: &Roads, land: &dyn Land, road: u32, taken: &dyn Fn(V3) -> bool) -> Vec<Item> {
    let long = roads.roads[road as usize].long; let mut all: Vec<Item> = vec![]; let mut rnd = Random(0x9E37_79B9_7F4A_7C15 ^ (road as u64 + 1).wrapping_mul(0xD134_2543_DE82_EF95)); for _ in 0..8 { rnd.next(); } let mut n = 0u64;
    for side in [-1., 1.] { let mut s = 9. + rnd.next() * EVERY; while s < long - 9. {
        let roll = (rnd.next() * 10.) as usize; let mut left = roll; let set = SETS.iter().find(|q| { if left < q.1 { true } else { left -= q.1; false } }).map_or(SETS[0].0, |q| q.0); let Some(l) = roads.lanes(road, s).iter().filter(|l| l.way == 3 && l.wide > 2.6 && l.mid * side > 0.).max_by(|a, b| a.mid.abs().total_cmp(&b.mid.abs())).copied() else { s += EVERY; continue };
        // as far from the street as there is room, with its back to the houses
        let mut a = s; for &kind in set { let size = SIZES[kind]; let Some((p, x, z)) = (0..8).find_map(|k| { let off = l.mid.abs() + l.wide / 2. + 0.9 - k as f64 * 0.25 - size[2]; if off - size[2] < l.mid.abs() + 0.75 { return None; } let (mut p, t) = roads.beside(road, a + size[0], off * side); let z = norm(mulk(right(t), -side)); let z = [z[0], 0., z[2]]; let x = cross([0., 1., 0.], z); p[1] = room(land, p, x, z, size)?; (!taken(p) && all.iter().all(|i| len(sub(i.at, p)) > SIZES[i.kind][0].max(SIZES[i.kind][2]) + size[0].max(size[2]) * 0.6)).then_some((p, x, z)) }) else { continue };
            a += size[0] * 2. + 0.25; n += 1; let mut item = Item { id: 1 << 44 | (road as u64) << 12 | n, kind, at: p, turn: [x, [0., 1., 0.], z], vel: [0.; 3], spin: [0.; 3], state: 0 }; item.turned([0., (rnd.next() - 0.5) * if matches!(kind, BAG | BOARD | CRATE | TABLE) { 0.7 } else { 0.05 }, 0.]); all.push(item); }
        s = a.max(s) + EVERY * (0.6 + 0.8 * rnd.next());
    } } all
}

#[derive(Default)] pub struct Street { roads: std::collections::HashMap<u32, Vec<Item>> }
impl Street {
    pub fn clear(&mut self) { self.roads.clear(); }
    pub fn count(&self) -> [usize; 2] { let all = self.roads.values().flatten(); [all.clone().count(), all.filter(|i| i.state > 0).count()] }
    /// Once a picture: a road that came near gets its things (one a picture), and what is hit flies. Returns where the player's car hit something, and what
    pub fn step(&mut self, roads: &Roads, land: &dyn Land, hub: V3, taken: &dyn Fn(V3) -> bool, cars: &[(V3, V3, Vec<P2>)], dt: f64) -> Vec<(V3, usize)> {
        let near = roads.around(hub[0], hub[2], FAR + 30.); if let Some(q) = near.iter().find(|q| !self.roads.contains_key(&q.0)) { self.roads.insert(q.0, along(roads, land, q.0, taken)); } if self.roads.len() > 60 { self.roads.retain(|r, _| near.iter().any(|q| q.0 == *r)); }
        let mut out = vec![]; for i in self.roads.values_mut().flatten() {
            if i.state == 1 { i.fly(land, dt.min(0.05)); if len(i.vel) > 3. { continue; } } for (k, (at, vel, body)) in cars.iter().enumerate() { let d = sub(i.at, *at); let v = vel[0].hypot(vel[2]); if d[0].hypot(d[2]) > 12. || d[1].abs() > 2.5 || v < 0.4 { continue; } if overlap(&i.hull(), body).is_some() { if k == 0 && i.state != 1 && v > 1.5 { out.push((i.mid(), i.kind)); } i.hit(*vel, *at); break; } }
        } out
    }
    /// The nearest ones, for the picture
    pub fn near(&self, eye: V3) -> Vec<&Item> { let mut l: Vec<(f64, &Item)> = self.roads.values().flatten().map(|i| (len(sub(i.at, eye)), i)).filter(|q| q.0 < FAR).collect(); l.sort_by(|a, b| a.0.total_cmp(&b.0)); l.truncate(MOST); l.into_iter().map(|q| q.1).collect() }
}

#[cfg(test)] mod tests { use super::*; use crate::collision::*;
    struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    #[test] fn shapes_have_their_sizes() { let all = figures().unwrap(); assert_eq!(all.len(), SIZES.len()); for (k, f) in all.iter().enumerate() { let lo = |c: usize| f.verts.iter().map(|v| v.0[c]).fold(9f32, f32::min) as f64; let hi = |c: usize| f.verts.iter().map(|v| v.0[c]).fold(-9f32, f32::max) as f64; let s = SIZES[k]; assert!(lo(1).abs() < 0.01, "{k} stands"); assert!((hi(0) - s[0]).abs() < 0.12 && (hi(2) - s[2]).abs() < 0.25 && ((hi(1) - s[1]).abs() < 0.03), "{k}: {} {} {}", hi(0), hi(1), hi(2)); assert!(f.tris.len() < 9000 && f.tris.iter().all(|i| (*i as usize) < f.verts.len())); } }
    #[test] fn what_is_hit_flies_and_lies_still() { for kind in 0..SIZES.len() { for v in [3., 12., 40.] { let mut i = Item { id: kind as u64, kind, at: [0.; 3], turn: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], vel: [0.; 3], spin: [0.; 3], state: 0 }; i.hit([0., 0., v], [0., 0., -3.]); let mut t = 0.; while i.state == 1 && t < 20. { i.fly(&Flat, 1. / 60.); t += 1. / 60.; } let m = i.mid(); assert!(i.state == 2 && m[1] > 0.05 && m[1] < 1.2 && m[2] > 0.5 && m[2] < 90., "{kind} at {v}: {m:?} after {t:.1} s"); assert!((i.low() - m[1]).abs() < 0.02); } } }
}
