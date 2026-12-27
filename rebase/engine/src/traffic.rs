//! Other cars: they keep to the lanes of the game's roads (roads.rs), leave room, stop at crossings, and slide away when they are hit. Which models: the game's own list for free driving.
//! How they drive is ours, not the game's: following is the "intelligent driver" model of M. Treiber (2000).
use crate::{collision::{hull, Land, P2}, math::*, roads::{right, Bow, Next, Roads}, smoke::Random};

/// Models of the traffic in free driving (san_franciscoAI.fchunk, set "Free Drive")
pub const MODELS: [u32; 14] = [128, 143, 148, 167, 176, 179, 227, 231, 251, 255, 258, 272, 281, 298];
/// What the traffic needs to know of a model. base: from its nose to its tail wheels
#[derive(Clone, Copy, Debug)] pub struct Size { pub lo: V3, pub hi: V3, pub front: f64, pub rear: f64, pub wheel: f64, pub mass: f64 }
/// The size of a car from its handling data
pub fn size(d: &crate::data::Drive) -> Size { let (mut f, mut r) = ((0., 0.), (0., 0.)); let mid = (d.min[2] + d.max[2]) / 2.; for w in &d.wheels { let q = if w.0[2] > mid { &mut f } else { &mut r }; q.0 += w.0[2]; q.1 += 1.; } let front = if f.1 > 0. { f.0 / f.1 } else { d.max[2] * 0.6 }; let rear = if r.1 > 0. { r.0 / r.1 } else { d.min[2] * 0.6 }; Size { lo: d.min, hi: d.max, front, rear: rear.min(front - 1.), wheel: d.wheels.first().map_or(0.35, |w| w.1), mass: d.params[0] } }
/// On a road: which, how far, how far to the right; dir: along (1) or against it (-1). Between two roads: the way and what comes after
#[derive(Clone)] enum Where { Road { r: u32, s: f64, x: f64, dir: f64 }, Turn { bow: Bow, s: f64, to: Next, x: f64 }, /* pushed off its way: how long it has stood still */ Loose { still: f64 } }
#[derive(Clone)] pub struct Other { pub id: u64, pub model: usize, pub paint: usize, at: Where, next: Option<Next>, pub pos: V3, pub x: V3, pub y: V3, pub z: V3, pub speed: f64, pub steer: f64, pub spin: f64, pub brake: bool, pub gas: f64, vel: V3, turn: f64, hold: f64, /* metres to the first thing in the way, in the last beat */ free: f64, own: f64, pub horn: bool, pub size: Size }
impl Other {
    /// For the takes (take.rs): what is seen and heard of it, not where it wants to go
    pub fn write(&self, o: &mut crate::take::Put) { o.id(self.id); o.n(self.model as f64); o.n(self.paint as f64); o.p(self.pos); for v in [self.x, self.y, self.z, self.vel()] { o.v(v); } for x in [self.speed, self.steer, self.spin, self.gas] { o.n(x); } o.b(self.brake); o.b(self.horn); o.b(self.loose()); for v in [self.size.lo, self.size.hi, [self.size.front, self.size.rear, self.size.wheel]] { o.v(v); } }
    pub fn read(r: &mut crate::take::Get) -> Other { let (id, model, paint, pos) = (r.id(), r.n() as usize, r.n() as usize, r.p()); let [x, y, z, vel] = [r.v(), r.v(), r.v(), r.v()]; let [speed, steer, spin, gas] = [r.n(), r.n(), r.n(), r.n()]; let (brake, horn, loose) = (r.b(), r.b(), r.b()); let (lo, hi, [front, rear, wheel]) = (r.v(), r.v(), r.v()); Other { id, model, paint, at: if loose { Where::Loose { still: 0. } } else { Where::Road { r: 0, s: 0., x: 0., dir: 1. } }, next: None, pos, x, y, z, speed, steer, spin, brake, gas, vel, turn: 0., hold: 0., free: 99., own: 1., horn, size: Size { lo, hi, front, rear, wheel, mass: 1500. } } }
    /// Moved on by its speed
    pub fn later(&self, dt: f64) -> Other { let mut c = self.clone(); c.pos = add(c.pos, c.vel(), dt); c.spin += c.speed * dt / c.size.wheel; c }
    /// A moment between this one and the next
    pub fn between(&self, next: &Other, part: f64) -> Other { let mut c = self.clone(); if len(sub(next.pos, self.pos)) > 8. { return c; } c.pos = ease(self.pos, next.pos, part); (c.x, c.y, c.z) = (norm(ease(self.x, next.x, part)), norm(ease(self.y, next.y, part)), norm(ease(self.z, next.z, part))); (c.steer, c.spin) = (mix(self.steer, next.steer, part), mix(self.spin, next.spin, part)); c }
    pub fn vel(&self) -> V3 { if let Where::Loose { .. } = self.at { self.vel } else { mulk(self.z, self.speed) } }
    /// For the tests: what it is doing
    pub fn tell(&self) -> String { format!("{} {} next {:?} speed {:.1} hold {:.1} free {:.1} at {:.0?}", self.id, match &self.at { Where::Road { r, s, x, dir } => format!("road {r} at {s:.1} side {x:.1} dir {dir}"), Where::Turn { bow, s, to, .. } => format!("turn {s:.1} of {:.1} to {to:?}", bow.long), Where::Loose { still } => format!("loose {still:.0}") }, self.next, self.speed, self.hold, self.free, self.pos) }
    pub fn loose(&self) -> bool { matches!(self.at, Where::Loose { .. }) }
    /// Its outline from above
    pub fn hull(&self) -> Vec<P2> { let (l, h) = (self.size.lo, self.size.hi); hull([[l[0], l[2]], [h[0], l[2]], [h[0], h[2]], [l[0], h[2]]].map(|[a, b]| { let p = add(add(self.pos, self.x, a), self.z, b); [p[0], p[2]] }).to_vec()) }
    /// A push (N·s) at a place: off its way it goes, sliding and turning
    pub fn push(&mut self, at: V3, j: V3) {
        self.vel = add(self.vel(), [j[0], 0., j[2]], 1. / self.size.mass); let r = sub(at, self.pos); let long = self.size.hi[2] - self.size.lo[2]; let wide = self.size.hi[0] - self.size.lo[0];
        if !self.loose() { self.turn = 0.; } self.turn = clamp(self.turn + (r[2] * j[0] - r[0] * j[2]) / (self.size.mass * (long * long + wide * wide) / 12.), -4., 4.); self.at = Where::Loose { still: 0. };
    }
}
/// Something that others must not drive into: middle, half length, half width, direction, speed
#[derive(Clone, Copy)] pub struct Thing { pub at: V3, pub long: f64, pub wide: f64, pub z: V3, pub vel: V3 }

pub struct Traffic { pub cars: Vec<Other>, sizes: Vec<Size>, paints: Vec<usize>, pub most: usize, time: f64, next: u64, rnd: Random, tick: f64 }
const NEAR: f64 = 70.; const FAR: f64 = 230.; const GONE: f64 = 280.; const BEAT: f64 = 1. / 60.;
impl Traffic {
    pub fn new(sizes: Vec<Size>, paints: Vec<usize>, most: usize) -> Traffic { Traffic { cars: vec![], sizes, paints, most, time: 0., next: 100, rnd: Random(0x5DEECE66D1234567), tick: 0. } }
    pub fn clear(&mut self) { self.cars.clear(); }
    /// Shows a moment of a take. time: for the lights at the crossings
    pub fn show(&mut self, cars: Vec<Other>, time: f64) { (self.cars, self.time, self.tick) = (cars, time, 0.); }
    /// Seconds since the last beat, for drawing between two
    pub fn rest(&self) -> f64 { self.tick }
    pub fn time(&self) -> f64 { self.time }
    /// Moves everything. me: the player's car, seen: does the camera see a place
    pub fn step(&mut self, roads: &Roads, land: &dyn Land, me: Thing, walkers: &[Thing], seen: &dyn Fn(V3) -> bool, dt: f64) {
        self.tick += dt; let mut n = 0; while self.tick >= BEAT && n < 6 { self.tick -= BEAT; n += 1; self.beat(roads, land, me, walkers); } if n == 6 { self.tick = 0.; } if n == 0 { return; }
        self.cars.retain(|c| { let d = len(sub(c.pos, me.at)); d < GONE && (c.pos[1] > -20.) && !(matches!(c.at, Where::Loose { still } if still > 25.) && d > 60. && !seen(c.pos)) }); let most = self.most; for _ in 0..3 { if self.cars.len() < most { self.add(roads, land, me, seen, NEAR); } }
    }
    /// Fills the streets at once, also those that are seen: after a jump to another place
    pub fn fill(&mut self, roads: &Roads, land: &dyn Land, me: Thing) { self.cars.clear(); for _ in 0..self.most * 12 { if self.cars.len() < self.most { self.add(roads, land, me, &|_| false, 22.); } } }
    /// The traffic of the next moments, for the pilot: where every car within `reach` metres will be, every `every` beats. mine: the player's car in each beat
    pub fn foretell(&self, roads: &Roads, land: &dyn Land, mine: &[Thing], walkers: &[Thing], every: usize, reach: f64) -> Vec<Vec<Thing>> {
        let Some(me) = mine.first() else { return vec![vec![]] }; let mut t = Traffic { cars: self.cars.iter().filter(|c| len(sub(c.pos, me.at)) < reach).cloned().collect(), sizes: vec![], paints: vec![], most: 0, time: self.time, next: self.next, rnd: Random(self.rnd.0), tick: 0. }; let mut out = vec![];
        for (k, me) in mine.iter().enumerate() { t.beat(roads, land, *me, walkers); if k % every == every - 1 { out.push(t.cars.iter().map(|c| Thing { at: add(c.pos, c.z, (c.size.hi[2] + c.size.lo[2]) / 2.), long: (c.size.hi[2] - c.size.lo[2]) / 2., wide: (c.size.hi[0] - c.size.lo[0]) / 2., z: c.z, vel: c.vel() }).collect()); } } out
    }
    fn add(&mut self, roads: &Roads, land: &dyn Land, me: Thing, seen: &dyn Fn(V3) -> bool, near: f64) {
        let all = roads.around(me.at[0], me.at[2], FAR); if all.is_empty() { return; } let pick = |r: &mut Random, n: usize| ((r.next() * n as f64) as usize).min(n - 1); let (r, s) = all[pick(&mut self.rnd, all.len())]; let lanes: Vec<_> = roads.lanes(r, s).iter().filter(|l| matches!(l.way, 1 | 2) && l.wide > 2.4).collect(); if lanes.is_empty() { return; }
        let l = lanes[pick(&mut self.rnd, lanes.len())]; let dir = if l.way == 1 { 1. } else { -1. }; let left = if dir > 0. { roads.roads[r as usize].long - s } else { s }; if left < 12. { return; } let (p, t) = roads.beside(r, s, l.mid); let d = len(sub(p, me.at)); if d < near || d > FAR || (p[1] - me.at[1]).abs() > 60. || d < 160. && seen(p) { return; }
        if self.cars.iter().any(|c| len(sub(c.pos, p)) < 14.) { return; } let model = pick(&mut self.rnd, self.sizes.len()); let paint = pick(&mut self.rnd, self.paints[model].max(1)); let own = 0.85 + 0.3 * self.rnd.next(); let z = mulk(t, dir); self.next += 1;
        let mut c = Other { id: self.next, model, paint, at: Where::Road { r, s, x: l.mid, dir }, next: None, pos: p, x: mulk(right(z), -1.), y: [0., 1., 0.], z, speed: roads.speed(r) * own * 0.8, steer: 0., spin: 0., brake: false, gas: 0.2, vel: [0.; 3], turn: 0., hold: 0., free: 99., own, horn: false, size: self.sizes[model] };
        if !stand(&mut c, land, p, z, 6.) { return; } self.cars.push(c);
    }
    fn beat(&mut self, roads: &Roads, land: &dyn Land, me: Thing, walkers: &[Thing]) {
        self.time += BEAT; let time = self.time; let things: Vec<(u64, Thing)> = self.cars.iter().map(|c| (c.id, Thing { at: add(c.pos, c.z, (c.size.hi[2] + c.size.lo[2]) / 2.), long: (c.size.hi[2] - c.size.lo[2]) / 2., wide: (c.size.hi[0] - c.size.lo[0]) / 2., z: c.z, vel: c.vel() })).chain([(0, me)]).chain(walkers.iter().map(|w| (1, *w))).collect();
        // the ways across crossings that are being driven now: who, from where, the points still ahead
        let mut taken: Vec<(u64, V3, Vec<V3>)> = self.cars.iter().filter_map(|c| match &c.at { Where::Turn { bow, s, .. } => Some((c.id, bow.at(0.).0, points(bow, *s - 3.))), _ => None }).collect();
        // whoever has waited long at a crossing is let through: nobody new starts across its way
        let wish: Vec<(u64, f64, V3, Vec<V3>)> = self.cars.iter().filter(|c| c.hold > 10. && c.free > 8.).filter_map(|c| { let (Where::Road { r, s, x, dir }, Some(n)) = (&c.at, c.next) else { return None }; let long = roads.roads[*r as usize].long; if (if *dir > 0. { long - s } else { *s }) > c.size.hi[2] + 7. || !roads.green(*r, (*dir > 0.) as u8, time) { return None; } let (p, t) = roads.beside(*r, if *dir > 0. { long } else { 0. }, *x); turn(roads, p, mulk(t, *dir), n, *x * dir).map(|b| (c.id, c.hold, p, points(&b.0, 0.))) }).collect();
        for c in &mut self.cars {
            c.horn = false; if c.loose() { slide(c, roads, land); continue; }
            if c.next.is_none() { if let Where::Road { r, dir, .. } = c.at { let end = (dir > 0.) as u8; let ways = roads.ways(r, end); if !ways.is_empty() { // straight on more often than round a corner
                let from = mulk(roads.at(r, if end == 1 { roads.roads[r as usize].long } else { 0. }).1, dir); let w: Vec<f64> = ways.iter().map(|q| { let t = mulk(roads.at(q.0, if q.1 == 0 { 0. } else { roads.roads[q.0 as usize].long }).1, if q.1 == 0 { 1. } else { -1. }); let k = dot(from, t); if q.0 == r || k < -0.6 { 1e-6 } else if k > 0.8 { 3. } else { 1. } }).collect(); let mut x = self.rnd.next() * w.iter().sum::<f64>(); c.next = ways.iter().zip(&w).find(|q| { x -= q.1; x < 0. }).map(|q| *q.0).or(ways.first().copied()); } } }
            // how fast: the road, the bends ahead, the lights
            let nose = c.size.hi[2]; let (mut want, mut gap, mut lead) = (0f64, 1e9f64, 0f64); let mut path: Vec<(V3, V3)> = vec![]; let brake = c.speed * c.speed / 5. + 14.; let ahead = |d: f64| place(roads, c, d);
            let mut d = 0.; while d < brake.min(70.) { path.push(ahead(d + nose)); d += 2.5; }
            match &c.at { Where::Road { r, s, dir, .. } => { want = roads.speed(*r) * c.own; let left = if *dir > 0. { roads.roads[*r as usize].long - s } else { *s }; let end = (*dir > 0.) as u8; let stop = left - nose - 1.; if (roads.lights(*r, end) && !roads.green(*r, end, time) && stop > -1.5 && stop > c.speed * c.speed / 14. - 1.) || c.next.is_none() { if stop < gap { gap = stop.max(0.); lead = 0.; } } } Where::Turn { to, .. } => want = roads.speed(to.0) * c.own, _ => {} }
            // a crossing is entered only when nobody is on a way that cuts ours. Those from the same lane may follow, and whoever is already past the line goes on
            if let (Where::Road { r, s, x, dir }, Some(n)) = (&c.at, c.next) { let long = roads.roads[*r as usize].long; let stop = if *dir > 0. { long - s } else { *s } - nose - 1.; if stop > -0.8 && stop < brake { let (p, t) = roads.beside(*r, if *dir > 0. { long } else { 0. }, *x); if let Some((bow, _)) = turn(roads, p, mulk(t, *dir), n, *x * dir) { if bow.long > 7. {
                let mine = points(&bow, 0.); let cuts = |from: V3, way: &[V3]| len(sub(from, p)) > 2.5 && way.iter().any(|a| mine.iter().any(|b| { let d = sub(*a, *b); d[0] * d[0] + d[2] * d[2] < 8.5 && d[1].abs() < 4. })); if taken.iter().any(|q| q.0 != c.id && cuts(q.1, &q.2)) || wish.iter().any(|q| q.0 != c.id && q.1 > c.hold && cuts(q.2, &q.3)) { if stop < gap { gap = stop.max(0.); lead = 0.; } } else if stop < 5. && gap > stop + 2. && c.free > stop + 6. && !taken.iter().any(|q| q.0 == c.id) { taken.push((c.id, p, mine)); }
            } } } }
            for w in path.windows(2) { let bend = len(sub(w[1].1, w[0].1)) / 2.5; if bend > 0.004 { want = want.min((2.6 / bend).sqrt().max(3.)); } }
            // the first thing on the way
            let mut who = 0; c.free = 99.; for (id, t) in things.iter().filter(|t| t.0 != c.id && dot(sub(t.1.at, c.pos), sub(t.1.at, c.pos)) < 6400.) {
                let half = (c.size.hi[0] - c.size.lo[0]) / 2. + 0.35; for (i, (p, z)) in path.iter().enumerate() {
                    let q = sub(t.at, *p); if q[1].abs() > 4. { continue; } let (l, m) = (dot(q, t.z), dot(q, right(t.z))); let same = dot(*z, t.z).abs(); let grow = half * same + 1.2 * (1. - same); if l.abs() < t.long + 1.25 + half * (1. - same) && m.abs() < t.wide + grow {
                        let cross = dot(*z, t.z) < 0.5; if *id > 1 && cross && c.id < *id && len(t.vel) > 0.5 { break; } // of two that cross, the older one goes first
                        let g = i as f64 * 2.5 - 1.2; c.free = c.free.min(g); if g < gap { gap = g.max(0.); lead = dot(t.vel, *z).max(0.); who = *id; } break; } } }
            let (most, soft) = (2.2 * c.own, 3.2); let safe = 2.2 + (c.speed * 1.1 + c.speed * (c.speed - lead) / (2. * (most * soft).sqrt())).max(0.); let mut a = most * (1. - (c.speed / want.max(0.5)).powi(4) - if gap < 1e8 { (safe / gap.max(0.4)).powi(2) } else { 0. }); a = clamp(a, -9., most);
            c.hold = if c.speed < 0.5 && gap < 6. { c.hold + BEAT } else { 0. }; if c.hold > 9. && who > 1 { a = 1.; } /* nobody waits for ever */ if who == 0 && gap < 1e8 && c.hold > 2.5 && (c.hold % 4.) < BEAT { c.horn = true; }
            c.speed = (c.speed + a * BEAT).max(0.); c.brake = a < -0.6 || c.speed < 0.3; c.gas = clamp(a / most, 0., 1.) * 0.6; let go = c.speed * BEAT; let z = c.z; advance(roads, c, go); let (p, t) = place(roads, c, 0.); let bend = dot(sub(t, z), right(z)); c.steer += (clamp(-bend / go.max(0.02) * (c.size.front - c.size.rear), -0.6, 0.6) - c.steer) * 0.12; c.spin += go / c.size.wheel; if !stand(c, land, p, t, 2.5) { c.pos = p; }
        }
        for i in 0..self.cars.len() { for j in 0..i { let (a, b) = self.cars.split_at_mut(i); let (a, b) = (&mut a[j], &mut b[0]); if !a.loose() && !b.loose() || len(sub(a.pos, b.pos)) > 7. { continue; } if let Some(o) = crate::collision::overlap(&a.hull(), &b.hull()) { let n = [o.n[0], 0., o.n[1]]; let v = dot(sub(a.vel(), b.vel()), n); if v < -0.8 { let k = -v / (1. / a.size.mass + 1. / b.size.mass) * 1.1; let at = [o.at[0], a.pos[1], o.at[1]]; a.push(at, mulk(n, k)); b.push(at, mulk(n, -k)); } } } }
    }
}
fn points(b: &Bow, from: f64) -> Vec<V3> { let mut s = from.max(0.); let mut out = vec![]; while s < b.long { out.push(b.at(s).0); s += 2.; } out.push(b.at(b.long).0); out }
/// Where a car will be so many metres further on its way: place and direction
fn place(roads: &Roads, c: &Other, d: f64) -> (V3, V3) {
    let on = |to: Next, x: f64, d: f64| { let long = roads.roads[to.0 as usize].long; let (s, k) = if to.1 == 0 { (d, 1.) } else { (long - d, -1.) }; let (p, t) = roads.beside(to.0, clamp(s, 0., long), x); let t = mulk(t, k); (if d > long { add(p, t, d - long) } else { p }, t) };
    match &c.at {
        Where::Road { r, s, x, dir } => { let long = roads.roads[*r as usize].long; let q = s + dir * d; let over = if *dir > 0. { q - long } else { -q }; let (p, t) = roads.beside(*r, clamp(q, 0., long), *x); let t = mulk(t, *dir); if over <= 0. { return (p, t); }
            let Some(n) = c.next else { return (add(p, t, over), t) }; let Some((bow, x)) = turn(roads, p, t, n, *x * dir) else { return (add(p, t, over), t) }; if over < bow.long { bow.at(over) } else { on(n, x, over - bow.long) } }
        Where::Turn { bow, s, to, x } => { if s + d < bow.long { bow.at(s + d) } else { on(*to, *x, s + d - bow.long) } } Where::Loose { .. } => (add(c.pos, c.z, d), c.z),
    }
}
/// The way across a crossing into the lane that fits: side is how far right of the middle the car was, seen its own way
pub fn turn(roads: &Roads, p: V3, t: V3, to: Next, side: f64) -> Option<(Bow, f64)> { let (s, way, k) = if to.1 == 0 { (0., 1, 1.) } else { (roads.roads[to.0 as usize].long, 2, -1.) }; let l = roads.lane(to.0, if to.1 == 0 { 1. } else { s - 1. }, way, side * k)?; let (q, z) = roads.beside(to.0, s, l.mid); Some((Bow::new(p, t, q, mulk(z, k)), l.mid)) }
fn advance(roads: &Roads, c: &mut Other, go: f64) {
    let mut now = std::mem::replace(&mut c.at, Where::Loose { still: 0. });
    match &mut now {
        Where::Road { r, s, x, dir } => { *s += *dir * go; let long = roads.roads[*r as usize].long; if let Some(l) = roads.lane(*r, clamp(*s, 0., long), if *dir > 0. { 1 } else { 2 }, *x) { *x += clamp(l.mid - *x, -0.06 * go, 0.06 * go); } // the lanes shift: the car follows slowly
            let over = if *dir > 0. { *s - long } else { -*s }; if over > 0. { let (p, t) = roads.beside(*r, clamp(*s, 0., long), *x); if let Some((bow, side)) = c.next.and_then(|n| turn(roads, p, mulk(t, *dir), n, *x * *dir)) { c.at = Where::Turn { bow, s: over, to: c.next.unwrap_or((0, 0)), x: side }; return; } *s = clamp(*s, 0., long); c.speed = 0.; } }
        Where::Turn { bow, s, to, x } => { *s += go; if *s >= bow.long { let long = roads.roads[to.0 as usize].long; let over = *s - bow.long; c.next = None; c.at = if to.1 == 0 { Where::Road { r: to.0, s: over, x: *x, dir: 1. } } else { Where::Road { r: to.0, s: long - over, x: *x, dir: -1. } }; return; } } _ => {}
    } c.at = now;
}
/// Puts the car on the ground under its wheels. False: there is no ground there
fn stand(c: &mut Other, land: &dyn Land, p: V3, z: V3, reach: f64) -> bool {
    let side = right(z); let h = |f: f64, s: f64| { let q = add(add(p, z, f), side, s); land.ground(q[0], q[2], p[1] + reach).filter(|g| (g.h - p[1]).abs() < reach).map(|g| g.h) }; let w = c.size.hi[0] * 0.8;
    let (Some(a), Some(b)) = (h(c.size.front, 0.), h(c.size.rear, 0.)) else { return false }; let (l, r) = (h(0., -w).unwrap_or((a + b) / 2.), h(0., w).unwrap_or((a + b) / 2.)); let base = c.size.front - c.size.rear;
    let y = b + (a - b) * (-c.size.rear) / base; let z = norm([z[0], (a - b) / base * z[0].hypot(z[2]), z[2]]); let flat = norm([side[0], clamp((r - l) / (2. * w), -0.3, 0.3), side[2]]); let up = norm(cross(flat, z)); let up = if up[1] < 0. { mulk(up, -1.) } else { up }; // springs smooth out the small steps
    let k = if reach > 5. || len(sub(c.pos, [p[0], y, p[2]])) > 3. { 1. } else { 0.35 }; c.pos = [p[0], c.pos[1] + (y - c.pos[1]) * k, p[2]]; c.y = norm(ease(c.y, up, k)); c.z = norm(add(z, c.y, -dot(z, c.y))); c.x = cross(c.y, c.z); true
}
/// Pushed away: the tyres drag it to a stop. When it stands near its lane and more or less along it, it drives on
fn slide(c: &mut Other, roads: &Roads, land: &dyn Land) {
    let v = len(c.vel); let drag = (8. * BEAT).min(v); if v > 0. { c.vel = mulk(c.vel, 1. - drag / v); } c.turn *= 1. - 1.8 * BEAT; if v < 0.4 { c.turn *= 0.8; } let (sin, cos) = (c.turn * BEAT).sin_cos(); let z = [c.z[0] * cos + c.z[2] * sin, c.z[1], c.z[2] * cos - c.z[0] * sin];
    let mut p = add(c.pos, c.vel, BEAT); let front = add(p, norm([c.vel[0], 0., c.vel[2] + 1e-9]), 1.6); if v > 0.3 && land.wall(front[0], p[1] + 0.6, front[2]).is_some_and(|w| w.solid || w.depth < 0.4) { c.vel = mulk(c.vel, -0.2); c.turn *= 0.5; p = c.pos; } c.speed = v; c.brake = true; c.gas = 0.; c.steer *= 0.97; c.spin += dot(c.vel, c.z) * BEAT / c.size.wheel; if !stand(c, land, p, norm([z[0], 0., z[2]]), 3.) { c.pos = add(p, [0., -4. * BEAT, 0.], 1.); }
    let Where::Loose { still } = &mut c.at else { return }; *still = if v < 0.3 { *still + BEAT } else { 0. }; let ready = *still > 3. && (*still % 1.) < BEAT; if !ready { return; }
    let best = roads.around(c.pos[0], c.pos[2], 14.).into_iter().filter_map(|(r, s)| { let mut s = s; for _ in 0..4 { let (p, t) = roads.at(r, s); s = clamp(s + dot(sub(c.pos, p), t), 0., roads.roads[r as usize].long); } let (p, t) = roads.at(r, s); let x = dot(sub(c.pos, p), right(t)); let dir = if dot(t, c.z) > 0. { 1. } else { -1. }; let l = roads.lane(r, s, if dir > 0. { 1 } else { 2 }, x)?; let off = (l.mid - x).abs(); (off < 2.2 && dot(t, c.z).abs() > 0.94 && (p[1] - c.pos[1]).abs() < 2.).then_some((off, r, s, x, dir)) }).min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, r, s, x, dir)) = best { c.at = Where::Road { r, s, x, dir }; c.next = None; c.speed = 0.; }
}
