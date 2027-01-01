//! Fuller streets, the bay: sailing boats, motor boats, jet skis, a ferry, tugs, container ships at anchor, sea lions on their floats and in the water, gulls and pelicans. What is there in the real bay: docs/tasks/picture.md. The shapes are ours (shapes/sea.py).
//! Everything follows from the place on the map and the time, nothing is remembered but where there is room.
use crate::{collision::Land, math::*, people::Figure, smoke::Random, water};
use std::collections::HashMap;

pub const SLOOP: usize = 0; pub const SCHOONER: usize = 1; pub const CRUISER: usize = 2; pub const JETSKI: usize = 3; pub const FERRY: usize = 4; pub const TUG: usize = 5; pub const SHIP: usize = 6; pub const LIONS: usize = 7; pub const SWIMMER: usize = 8; pub const GULL: usize = 9; pub const PELICAN: usize = 10;
/// How far a shape reaches: to the right, up, ahead, m
pub const SIZES: [[f64; 3]; 11] = [[2., 19., 7.39], [2.82, 23., 17.01], [1.4, 3.21, 4.7], [0.6, 1.82, 1.82], [5.57, 13.02, 21.07], [5.17, 12.01, 14.4], [14.55, 47., 94.06], [2.91, 2.18, 5.], [0.28, 0.42, 1.11], [0.7, 0.09, 0.45], [1.05, 0.14, 0.96]];
/// One kind: a square of the map (m), how often it holds one, its round (m), speed (m/s), how much water it wants around, how many go together, how far it is drawn
struct Kind { kind: usize, field: f64, often: f64, round: [f64; 2], speed: f64, room: f64, many: [usize; 2], sight: f64 }
/// The large ones first: a smaller one gives way to them
const KINDS: [Kind; 11] = [
    Kind { kind: SHIP, field: 1100., often: 0.5, round: [0., 0.], speed: 0., room: 150., many: [1, 1], sight: 2600. },
    Kind { kind: FERRY, field: 750., often: 0.5, round: [110., 180.], speed: 11., room: 30., many: [1, 1], sight: 1900. },
    Kind { kind: TUG, field: 620., often: 0.4, round: [60., 110.], speed: 4.5, room: 22., many: [1, 1], sight: 1500. },
    Kind { kind: SCHOONER, field: 480., often: 0.35, round: [50., 90.], speed: 4., room: 22., many: [1, 1], sight: 1300. },
    Kind { kind: SLOOP, field: 210., often: 0.4, round: [28., 55.], speed: 3.4, room: 14., many: [1, 1], sight: 1000. },
    Kind { kind: CRUISER, field: 290., often: 0.35, round: [35., 75.], speed: 10., room: 10., many: [1, 1], sight: 700. },
    Kind { kind: JETSKI, field: 260., often: 0.35, round: [20., 42.], speed: 13., room: 8., many: [1, 3], sight: 450. },
    Kind { kind: LIONS, field: 190., often: 0.5, round: [0., 0.], speed: 0., room: 9., many: [1, 1], sight: 350. },
    Kind { kind: SWIMMER, field: 120., often: 0.4, round: [4., 9.], speed: 1.6, room: 4., many: [1, 4], sight: 160. },
    Kind { kind: PELICAN, field: 330., often: 0.4, round: [50., 90.], speed: 11., room: 0., many: [3, 6], sight: 330. },
    Kind { kind: GULL, field: 130., often: 0.5, round: [12., 30.], speed: 8.5, room: 0., many: [2, 5], sight: 260. },
];
/// At most so many at once, the nearest. Sea lions lie no further from the shore than this
pub const MOST: usize = 90; const SHORE: f64 = 70.; const WATER_BIRDS: usize = GULL;

pub fn figures() -> Result<Vec<Figure>, String> {
    let mut all = crate::street::read(include_bytes!("../shapes/sea.bin"), include_bytes!("../shapes/sea.png"))?; if all.len() != SIZES.len() { return Err("sea.bin has other shapes".into()); }
    // a wing is a bone of its own
    for (f, s) in all.iter_mut().zip(SIZES).skip(WATER_BIRDS) { let edge = s[0] as f32 * 0.07; for t in f.tris.clone().chunks_exact(3) { let x = t.iter().map(|i| f.verts[*i as usize].0[0]).sum::<f32>() / 3.; let bone = if x > edge { 1 } else if x < -edge { 2 } else { 0 }; for i in t { f.verts[*i as usize].3 = [bone; 2]; } } } Ok(all)
}
/// One of them in this moment: where each of its bones is
pub struct One { pub id: u64, pub kind: usize, pub at: V3, pub places: Vec<M4> }
/// A place for a group: its middle, its round, which way, where on the round it began, how many
#[derive(Clone, Copy)] struct Group { mid: [f64; 2], round: f64, way: f64, from: f64, many: usize, seed: u64 }
#[derive(Default)] pub struct Bay { known: HashMap<(usize, i32, i32), Option<Group>> }
impl Bay {
    pub fn clear(&mut self) { self.known.clear(); }
    /// What a square holds, before the larger ones were asked
    fn group(&mut self, n: usize, i: i32, j: i32, land: &dyn Land) -> Option<Group> {
        if let Some(g) = self.known.get(&(n, i, j)) { return *g; } let k = &KINDS[n]; let seed = (i as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as i64 as u64).wrapping_mul(0xD134_2543_DE82_EF95) ^ (k.kind as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407); let mut r = Random(seed | 1); for _ in 0..8 { r.next(); }
        let open = |x: f64, z: f64| land.wet(x, z) && land.ground(x, z, 14.).is_none_or(|g| g.h < -0.4) && land.wall(x, 1.5, z).is_none();
        let found = (|| { if r.next() > k.often { return None; } let (round, way, from) = (k.round[0] + (k.round[1] - k.round[0]) * r.next(), if r.next() < 0.5 { 1. } else { -1. }, r.next() * 6.283); let many = k.many[0] + (r.next() * (k.many[1] - k.many[0] + 1) as f64) as usize;
            // a few tries: a square at the shore has water somewhere
            for _ in 0..if k.kind == LIONS { 24 } else { 4 } { let mid = [(i as f64 + r.next()) * k.field, (j as f64 + r.next()) * k.field]; if !open(mid[0], mid[1]) { continue; } let ring = |q: f64, f: &dyn Fn(f64, f64) -> bool| { let steps = ((q * 0.35) as usize).clamp(8, 40); (0..steps).all(|s| { let a = s as f64 / steps as f64 * 6.2832; f(mid[0] + q * a.cos(), mid[1] + q * a.sin()) }) };
                if k.room > 0. && ![round, round + k.room, (round - k.room).max(k.room * 0.5), round + k.room * 0.5].iter().all(|q| ring(*q, &open)) { continue; } if k.kind == LIONS && ring(SHORE, &|x, z| land.wet(x, z)) { continue; }
                return Some(Group { mid, round, way, from, many, seed }); } None })();
        self.known.insert((n, i, j), found); found
    }
    /// The same after the larger ones had their turn
    fn free(&mut self, n: usize, i: i32, j: i32, land: &dyn Land) -> Option<Group> {
        let g = self.group(n, i, j, land)?; if KINDS[n].kind >= WATER_BIRDS { return Some(g); }
        for m in 0..n { let k = &KINDS[m]; let far = k.round[1] + k.room + g.round + KINDS[n].room; let c = |v: f64| (v / k.field).floor() as i32; for a in c(g.mid[0] - far)..=c(g.mid[0] + far) { for b in c(g.mid[1] - far)..=c(g.mid[1] + far) { if let Some(o) = self.group(m, a, b, land) { if (o.mid[0] - g.mid[0]).hypot(o.mid[1] - g.mid[1]) < o.round + k.room + g.round + KINDS[n].room { return None; } } } } } Some(g)
    }
    /// Everything near the eye at this time, the nearest first
    pub fn now(&mut self, land: &dyn Land, eye: V3, t: f64, rough: f64) -> Vec<One> {
        let mut all: Vec<(f64, One)> = vec![]; for n in 0..KINDS.len() { let k = &KINDS[n]; let c = |v: f64| (v / k.field).floor() as i32; for i in c(eye[0] - k.sight)..=c(eye[0] + k.sight) { for j in c(eye[2] - k.sight)..=c(eye[2] + k.sight) {
            let Some(g) = self.free(n, i, j, land) else { continue }; for m in 0..g.many { let one = place(k, &g, m, t, rough); let d = len(sub(one.at, eye)); if d < k.sight { all.push((d, One { id: 1 << 44 | 1 << 43 | (k.kind as u64) << 34 | (m as u64) << 28 | ((i & 0x3FFF) as u64) << 14 | (j & 0x3FFF) as u64, ..one })); } }
        } } } all.sort_by(|a, b| a.0.total_cmp(&b.0)); all.truncate(MOST); all.into_iter().map(|q| q.1).collect()
    }
}
fn place(k: &Kind, g: &Group, m: usize, t: f64, rough: f64) -> One {
    let mut r = Random(g.seed ^ (m as u64 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1); for _ in 0..6 { r.next(); } let (r1, r2, r3) = (r.next(), r.next(), r.next()); let flies = k.kind >= WATER_BIRDS; let gull = k.kind == GULL;
    // gulls each on a round of their own, pelicans in a line behind each other, the others spread over the round
    let round = (g.round * if gull { 0.6 + 0.8 * r1 } else { 1. } + if k.kind == PELICAN { m as f64 * 1.6 } else { 0. }).max(0.01); let gap = if gull { r2 * 6.283 } else if k.kind == PELICAN { m as f64 * 3.4 / g.round } else { m as f64 * 6.283 / g.many as f64 };
    let a = if k.speed > 0. { g.from - g.way * gap + g.way * t * k.speed / round } else { g.from }; let (x, z) = if k.speed > 0. { (g.mid[0] + round * a.cos(), g.mid[1] + round * a.sin()) } else { (g.mid[0], g.mid[1]) }; let f = [-a.sin() * g.way, 0., a.cos() * g.way]; let side = cross([0., 1., 0.], f);
    let (at, ahead, lean) = if flies { let y = if gull { 9. + 16. * r3 + 2. * (t * 0.35 + r1 * 6.).sin() } else { 4.5 + 1.2 * (t * 0.25 + g.from - m as f64 * 0.3).sin() }; ([x, y, z], f, k.speed * k.speed / round / 9.81) } else {
        // on the water: the bow and the stern each on their wave. A long ship feels only what is left of them
        let half = SIZES[k.kind][2] * 0.7; let calm = (6. / half).min(1.); let h = |u: f64| water::height(x + f[0] * u, z + f[2] * u, t, rough); let (b, c, s) = (h(half), h(0.), h(-half)); let plane = match k.kind { JETSKI => 0.10, CRUISER => 0.07, _ => 0. }; let bounce = if k.kind == JETSKI { 0.08 * (t * 5. + r1 * 6.).sin() } else { 0. };
        // a swimmer comes up and goes down again
        let dive = if k.kind == SWIMMER { let w = (t * 0.35 + r2 * 6.283).sin(); if w < -0.1 { (w + 0.1) * 1.4 } else { 0. } } else { 0. }; let y = (b + c + s) / 3. * calm + dive + bounce; let rise = (b - s) / (2. * half) * calm + plane + dive * 0.25;
        ([x, y, z], norm([f[0], rise, f[2]]), match k.kind { SLOOP => -0.2, SCHOONER => -0.13, JETSKI => 0.35, CRUISER => 0.12, _ => 0. } + 0.025 * calm * (t * 0.9 + r3 * 6.).sin()) };
    // lean above nought: into the turn, as on two wheels. Boats with sails lean out of it
    let into = mulk(side, if dot(side, [g.mid[0] - x, 0., g.mid[1] - z]) >= 0. { 1. } else { -1. }); let up = norm(add([0., 1., 0.], into, lean)); let x2 = norm(cross(up, ahead)); let up = cross(ahead, x2); let body = matrix(x2, up, ahead, at); let mut places = vec![body; 16];
    if flies { // a few beats, then a glide
        let (beat, glide) = if gull { (2.6, 0.45) } else { (1.9, 0.6) }; let part = ((t + r1 * 9. + m as f64 * 0.5) * 0.17).fract(); let much = if part < 1. - glide { ((part / (1. - glide)) * std::f64::consts::PI).sin().sqrt() } else { 0. }; let w = 0.10 + much * (0.48 * (t * beat * 6.283 + r2 * 6.).sin()); let hinge = SIZES[k.kind][0] * 0.07;
        for (n, s) in [(1, 1.), (2, -1.)] { let (sin, cos) = w.sin_cos(); let wx = add(mulk(x2, cos), up, sin * s); let wy = add(mulk(up, cos), x2, -sin * s); let p = add(at, x2, hinge * s); places[n] = matrix(wx, wy, ahead, add(p, wx, -hinge * s)); } }
    One { id: 0, kind: k.kind, at, places }
}

#[cfg(test)] mod tests { use super::*; use crate::collision::*;
    /// A straight shore: water where x is above nought
    struct Coast; impl Land for Coast { fn ground(&self, x: f64, _: f64, _: f64) -> Option<Surface> { (x <= 0.).then_some(Surface { h: 2., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } fn wet(&self, x: f64, _: f64) -> bool { x > 0. } }
    #[test] fn shapes_have_their_sizes() { let all = figures().unwrap(); for (k, (f, s)) in all.iter().zip(SIZES).enumerate() { for (c, s) in s.iter().enumerate() { let far = f.verts.iter().map(|v| if c == 1 { v.0[c] } else { v.0[c].abs() }).fold(0f32, f32::max) as f64; assert!((far - s).abs() < 0.02, "{k}, {c}: {far}"); } assert!(f.skin.w <= 1024 && f.tris.len() < 20000); } for f in &all[GULL..] { for b in 0..3 { assert!(f.verts.iter().any(|v| v.3[0] == b)); } } }
    /// All kinds come, none touches the land, none goes through another, and each moves ahead, at its speed
    #[test] fn they_keep_to_the_water_and_apart() { let mut bay = Bay::default(); let mut seen = [0; 11]; for q in 0..12 { let eye = [150., 3., q as f64 * 900.]; let a = bay.now(&Coast, eye, 50., 1.); let b = bay.now(&Coast, eye, 50.1, 1.); for o in &a { seen[o.kind] += 1; let reach = if o.kind >= GULL { 0. } else { SIZES[o.kind][0] }; assert!(o.at[0] > reach || o.kind >= GULL, "{} on land: {:?}", o.kind, o.at);
            if let Some(n) = b.iter().find(|n| n.id == o.id) { let k = KINDS.iter().find(|k| k.kind == o.kind).unwrap(); let v = mulk(sub(n.at, o.at), 10.); assert!((v[0].hypot(v[2]) - k.speed).abs() < k.speed * 0.45 + 0.01, "{}: {v:?}", o.kind); let m = &o.places[0]; if k.speed > 0. { assert!(v[0] * m[8] + v[2] * m[10] > 0.9 * v[0].hypot(v[2]), "{} goes backwards", o.kind); } } }
        for (n, o) in a.iter().enumerate() { for p in &a[n + 1..] { if o.kind < GULL && p.kind < GULL { let d = (o.at[0] - p.at[0]).hypot(o.at[2] - p.at[2]); assert!(d > 1.5 && (o.kind != SHIP || d > 90.), "{} and {} at {d:.1} m", o.kind, p.kind); } } } } assert!(seen.iter().all(|n| *n > 0), "{seen:?}"); }
}
