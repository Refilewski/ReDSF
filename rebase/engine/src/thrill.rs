//! Thrill Cam: the camera an upgrade of the garage adds (244003). It stands beside the road, follows the car with the lens and cuts from place to place. In the game it is `dsf_IntelligentCamera` (0x5BC000-0x5CACC0), which also films missions; here only what it does while the player drives: its settings "Default" and, in the air, "Jump".
//! Left out: the cameras on other cars (off in both settings), the shake (off too), slow motion after a crash (off). Ours: the order in which the roads around are looked at, the edge of a road taken from its lanes, the size of a car from its box, and that a view is tried against the walls ten times a second instead of in every step.
use crate::{collision::Land, math::*, roads::{right, Roads}, vehicle::Vehicle};

const PI: f64 = std::f64::consts::PI; const RAD: f64 = PI / 180.;
/// The settings, 0xDC bytes each from 0xF09208. step: metres between places along a road; reach: how far from the car; high: above the road; ring, rise: eight places around the car, how far and how high above its middle; hold: seconds before a better place may win, before any place wins, and how long a bad one stays; line, alike: does not cross the line of the car's way, does not cut to nearly the same view. Then how much is thought of each size in the picture, each side of the car and each height
#[derive(Clone, Copy, Debug)] struct Rules { step: f64, reach: f64, high: [f64; 2], ring: f64, rise: [f64; 2], hold: [f64; 3], line: bool, alike: bool, size: [f64; 7], side: [f64; 5], tall: [f64; 5] }
const NORMAL: Rules = Rules { step: 20., reach: 125., high: [1., 4.], ring: 10., rise: [0., 1.5], hold: [3., 6., 1.], line: true, alike: true, size: [0., 0., 0., 0.2, 1., 0.1, 0.], side: [1., 1., 0.75, 0.25, 0.1], tall: [1., 1., 0.1, 0., 0.] };
const JUMP: Rules = Rules { step: 16., reach: 60., high: [2., 4.], ring: 10., rise: [-1.5, -0.5], hold: [3., 6., 3.], line: false, alike: false, size: [0., 0., 0., 1., 0.5, 0., 0.], side: [1., 1., 1., 0., 0.], tall: [0., 0., 1., 1., 1.] };
/// The part of the picture that half the car fills, for each of the sizes (0xDE569C)
const FILLS: [f64; 7] = [0.01, 0.05, 0.1, 0.25, 0.5, 0.75, 2.];
pub const TICK: f64 = 1. / 120.;
const MOVED: f64 = 15.; const PLACES: usize = 64; const KEPT: usize = 12; // 0x5C61A0, 0x5C6640, 0x5BD300
const CHANCE: f64 = 0.0012; // in every step: the next shot is from the bonnet (0x5BCE70)

/// eye: none on the bonnet, where the car carries the camera
#[derive(Clone, Copy, Debug)] struct Shot { eye: Option<V3>, age: f64, score: f64, size: usize, fov: f64, dir: V3, up: V3, off: [f64; 2], rules: Rules, hidden: bool }
#[derive(Clone, Copy, Debug)] pub struct Sight { pub eye: Option<V3>, pub dir: V3, pub up: V3, /* across the picture, in degrees */ pub fov: f64 }
#[derive(Default)] pub struct Thrill { shot: Option<Shot>, was: Option<Shot>, rules: Option<Rules>, /* places to cut to, the best first */ list: Vec<(f64, V3)>, from: Option<V3>, /* seconds since the car left the ground */ air: Option<f64>, bonnet: bool, seed: u32, tick: u32, /* the picture jumped since this was last asked */ cut: bool }

impl Thrill {
    fn chance(&mut self) -> f64 { let mut x = self.seed.max(1); x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.seed = x; x as f64 / u32::MAX as f64 }
    /// 0x5BC330, 0x5C8260: chance weighs the likings anew after every cut, so that the shots differ
    fn mix(&mut self) -> Rules { let mut r = if self.air.is_some() { JUMP } else { NORMAL }; if self.air.is_none() { for l in [&mut r.size[..], &mut r.side[..], &mut r.tall[..]] { for x in l.iter_mut() { *x *= self.chance(); } let all: f64 = l.iter().sum(); for x in l.iter_mut() { *x /= all.max(1e-9); } } } self.rules = Some(r); self.list.clear(); self.from = None; self.bonnet = false; r }
    /// Is this a new shot: then nothing of the last picture can be used for the next
    pub fn cuts(&mut self) -> bool { std::mem::take(&mut self.cut) }
    pub fn stop(&mut self) { let seed = self.seed; *self = Thrill { seed, ..Default::default() }; }
    /// Between the last two steps
    pub fn sight(&self, part: f64) -> Option<Sight> { let b = self.shot?; let a = self.was.unwrap_or(b); let m = |p: V3, q: V3| norm(add(mulk(p, 1. - part), q, part)); Some(Sight { eye: b.eye, dir: m(a.dir, b.dir), up: m(a.up, b.up), fov: (a.fov + (b.fov - a.fov) * part) / RAD }) }
    /// One step of 1/120 s (0x5BE6B0)
    pub fn step(&mut self, car: &Vehicle, roads: Option<&Roads>, world: &dyn Land) {
        self.tick = self.tick.wrapping_add(1); let mid = add(car.world(mulk(car.com, -1.)), [0., 1., 0.], 1.); let size = len(sub(car.hi, car.lo)) / 2.;
        // 0x5BCB00: in the air, and for 2 s after it began
        match self.air { None if car.down == 0 => { self.air = Some(0.); self.mix(); if let Some(s) = &mut self.shot { let t = s.age.max(0.5); s.rules.hold = [t, t + 0.5, s.rules.hold[2]]; } } Some(t) if car.down > 0 && t >= 2. => { self.air = None; self.mix(); self.shot = None; } Some(t) => self.air = Some(t + TICK), _ => {} }
        let rules = match self.rules { Some(r) => r, None => self.mix() };
        if self.from.is_none_or(|p| len(sub(p, mid)) > MOVED) { self.from = Some(mid); self.list = self.look(&rules, mid, size, car, roads); }
        if self.due() { self.choose(&rules, mid, size, car, world); self.mix(); }
        self.was = if self.cut && self.shot.is_some_and(|s| s.age == 0.) { None } else { self.shot }; let Some(mut s) = self.shot else { return }; s.age += TICK;
        if let Some(eye) = s.eye {
            // 0x5C4140: how good it still is
            s.score = liking(&s.rules, eye, mid, car); if self.tick % 12 == 0 { s.hidden = hidden(world, eye, mid); } if s.hidden { s.score = 0.; } let far = len(sub(eye, mid)); if far > 200. || far <= size { s.score = -0.5; } else if far > 125. { s.score = 0.; }
            s.fov += (lens(size, far, s.size) - s.fov) * 0.01; let (dir, off) = aim(&s, eye, mid, car); s.off = off; s.dir = norm(add(s.dir, sub(dir, s.dir), 0.04)); s.up = [0., 1., 0.]; // 0x5C3570; 0xF099E4
        } else { s.dir = norm(add(s.dir, sub(car.z, s.dir), 0.04)); s.up = norm(add(s.up, sub(car.y, s.up), 0.04)); }
        self.shot = Some(s);
    }
    /// 0x5BCE70: is it time to cut
    fn due(&mut self) -> bool {
        let Some(s) = self.shot else { return true }; let [least, most, bad] = s.rules.hold; if s.score <= -0.5 { return true; } if s.score <= 0. { return s.age >= bad && !self.list.is_empty(); }
        if s.age < least { return false; } if s.eye.is_some() && self.air.is_none() && !self.bonnet && self.chance() < CHANCE { self.bonnet = true; }
        let t = clamp((s.age - least) / (most - least), 0., 1.); self.list.first().map_or(-1., |b| b.0) * t > (1. - t) * s.score
    }
    /// All places around the car, the best twelve (0x5BC100, 0x5BDE10)
    fn look(&self, r: &Rules, mid: V3, size: f64, car: &Vehicle, roads: Option<&Roads>) -> Vec<(f64, V3)> {
        let soon = add(mid, car.vel, 0.5); let mut all: Vec<V3> = vec![]; let round = r.ring.max(size + 1.);
        for k in 0..8 { let (s, c) = (k as f64 * PI / 4.).sin_cos(); all.extend(r.rise.map(|h| add(mid, [c * round, h, s * round], 1.))); }
        if let Some(q) = roads { let own = q.under(car.pos); let mut near: Vec<(f64, u32)> = vec![]; for (k, s) in q.around(mid[0], mid[2], r.reach) { let d = if Some(k) == own { -1. } else { len(sub(q.at(k, s).0, mid)) }; match near.iter_mut().find(|n| n.1 == k) { Some(n) => n.0 = n.0.min(d), None => near.push((d, k)) } } near.sort_by(|a, b| a.0.total_cmp(&b.0));
            'all: for &(_, k) in near.iter().take(32) { let long = q.roads[k as usize].long; let n = (long / r.step).floor() as usize; for s in (0..=n).map(|i| i as f64 * r.step).chain([long]) {
                let lanes = q.lanes(k, s); let (lo, hi) = lanes.iter().filter(|l| matches!(l.way, 1 | 2)).fold((f64::MAX, f64::MIN), |a, l| (a.0.min(l.mid - l.wide / 2.), a.1.max(l.mid + l.wide / 2.))); if lo > hi { continue; } let half = (hi - lo) / 2.; let (p, t) = q.beside(k, s, (lo + hi) / 2.); let (side, off) = (right(t), sub(soon, p));
                // 0x5C9350: where the road points at the car; of the car's own road also what is near (0x5C14F0)
                let along = dot(off, side).abs() <= half + 2. && off[1].abs() <= 8.; for x in [0., -half, half] { let at = add(p, side, x); let d = len(sub(at, soon)); if d <= r.reach && (along || Some(k) == own && d * d <= r.reach * r.reach * 0.1) { if all.len() == PLACES { break 'all; } all.push(at); } }
            } } }
        let mut out: Vec<(f64, V3)> = all.into_iter().flat_map(|p| r.high.map(|h| add(p, [0., h, 0.], 1.))).map(|p| (self.worth(r, p, soon, car), p)).collect(); out.sort_by(|a, b| b.0.total_cmp(&a.0)); out.truncate(KEPT); out
    }
    /// 0x5C3D30
    fn worth(&self, r: &Rules, p: V3, soon: V3, car: &Vehicle) -> f64 {
        let view = norm(sub(soon, p)); if let Some(s) = self.shot.filter(|s| s.eye.is_some()) {
            let (z, flat) = (car.z, [-car.z[2], car.z[1], car.z[0]]); // 0x5BFF60: both look across the car's way, from different sides
            if r.line && car.speed().abs() >= 2.78 && dot(s.dir, z).abs() < 100f64.to_radians().sin() && dot(view, z).abs() < 100f64.to_radians().sin() && dot(view, flat) * dot(s.dir, flat) < 0. { return 0.; }
            if r.alike && dot(view, s.dir) >= 120f64.to_radians().sin() { return 0.; } // 0x5C0230
            if s.eye.is_some_and(|e| len(sub(e, p)) < 1.) { return 0.; }
        } liking(r, p, soon, car)
    }
    /// 0x5BBDD0: the best place that sees the car and has a metre of room on both sides, or else the bonnet
    fn choose(&mut self, r: &Rules, mid: V3, size: f64, car: &Vehicle, world: &dyn Land) {
        let bonnet = self.bonnet || self.list.is_empty(); let eye = (!bonnet).then(|| self.list.iter().map(|q| q.1).find(|&p| !hidden(world, p, mid) && !hidden(world, add(p, [1., 0., 0.], -1.), add(p, [1., 0., 0.], 1.)))).flatten();
        let k = (0..7).rev().max_by(|&a, &b| r.size[a].total_cmp(&r.size[b])).unwrap(); let mut s = Shot { eye, age: 0., score: 0.01, size: k, fov: PI / 2., dir: car.z, up: car.y, off: [0.; 2], rules: *r, hidden: false };
        if let Some(e) = eye { s.fov = lens(size, len(sub(e, mid)), k); s.up = [0., 1., 0.]; (s.dir, s.off) = aim(&s, e, mid, car); s.score = liking(r, e, mid, car); } self.shot = Some(s); self.cut = true;
    }
}
/// How much a place is liked: the side of the car it sees (0x5BFE00) and its height (0x5BFB00)
fn liking(r: &Rules, eye: V3, at: V3, car: &Vehicle) -> f64 {
    let d = sub(eye, at); let c = dot(norm(d), car.z); let side = [67.5f64, 22.5, -22.5, -67.5].iter().position(|a| c >= (a * RAD).sin()).unwrap_or(4);
    let a = d[1].atan2(d[0].hypot(d[2])) / RAD; let tall = if a.abs() < 4. { 1 } else if a >= 25. { 3 } else if a > 0. { 2 } else if a > -15. { 0 } else { 4 }; (r.side[side] + r.tall[tall]) / 2.
}
/// The angle across the picture in which the car has its size, 10 to 90 degrees (0x5C31D0)
fn lens(size: f64, far: f64, k: usize) -> f64 { clamp(2. * (size / (far.max(0.01) * FILLS[k])).atan(), 10. * RAD, PI / 2.) }
/// 0x5C4470: where the car will be in 0.2 s, a third below the middle, with room ahead of it when it is seen from the side (0x5C3990)
fn aim(s: &Shot, eye: V3, mid: V3, car: &Vehicle) -> (V3, [f64; 2]) {
    let d = norm(sub(add(mid, car.vel, 0.2), eye)); let side = norm(cross(d, [0., 1., 0.])); let up = cross(side, d); let across = clamp((car.ang[1].abs() - 2.268928) * -0.95492965, 0., 1.) * (1. - dot(d, car.z).powi(2)) * 0.4;
    let want = [if dot(d, [-car.z[2], car.z[1], car.z[0]]) < 0. { across } else { -across }, car.y[1] * 0.3333]; let off = if s.age == 0. { want } else { [0, 1].map(|i| s.off[i] * 0.95 + want[i] * 0.05) };
    let wide = (s.fov / 2.).tan(); (norm(add(add(d, side, off[0] * wide), up, off[1] * wide * 9. / 16.)), off)
}
/// Does something of the city stand between two places (0x5C8CF0)
fn hidden(world: &dyn Land, a: V3, b: V3) -> bool {
    let d = sub(b, a); let n = (len(d) / 0.5).ceil().max(1.) as usize; (0..=n).any(|i| { let [x, y, z] = add(a, d, i as f64 / n as f64);
        world.wall(x, y, z).is_some_and(|w| w.solid || w.depth < 1.) || world.solids(x, z, 0.).iter().any(|b| b.lo < y && b.hi > y && crate::collision::inside(&b.hull, x, z) && b.slab(x, z).is_none_or(|q| q.0 > y)) || world.ground(x, z, y + 3.).is_some_and(|g| g.h > y) })
}

#[cfg(test)] mod tests { use super::*; use crate::collision::*;
    struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    fn car() -> Option<Vehicle> { let g = crate::data::garage(&crate::data::need_game().ok()?).ok()?; let mut c = Vehicle::new(&g.load(62, 0).unwrap().drive, &Flat); c.place(&Flat, [0.; 3], 0.); c.down = 4; Some(c) }
    /// A minute at 20 m/s: it cuts, no shot is shorter than a second, and the car stays in the picture
    #[test] fn films_the_car() {
        let Some(mut c) = car() else { return }; c.vel = mulk(c.z, 20.); let mut t = Thrill::default(); let (mut shots, mut age, mut out, mut kinds) = (0, 0., 0, [0; 2]);
        for i in 0..120 * 60 { c.pos = add(c.pos, c.vel, TICK); t.step(&c, None, &Flat); if t.cuts() { assert!(i == 0 || age >= 0.99, "{age}"); shots += 1; age = 0.; kinds[t.shot.unwrap().eye.is_none() as usize] += 1; } age += TICK;
            let s = t.sight(1.).unwrap(); assert!((10. - 1e-6..=90. + 1e-6).contains(&s.fov)); if let Some(e) = s.eye { assert!(len(sub(e, c.pos)) < 201.); out += (dot(s.dir, norm(sub(c.pos, e))) < (s.fov * RAD / 2.).cos()) as i32; } }
        println!("{shots} shots, {kinds:?}, {out} steps without the car"); assert!((8..=61).contains(&shots)); assert!(out < 720, "{out}");
    }
    #[test] fn another_shot_in_the_air() { let Some(mut c) = car() else { return }; let mut t = Thrill::default(); for _ in 0..60 { t.step(&c, None, &Flat); } t.cuts(); c.down = 0; let mut n = 0; for _ in 0..130 { t.step(&c, None, &Flat); n += t.cuts() as i32; } assert_eq!(n, 1); assert_eq!(t.shot.unwrap().rules.reach, 60.); c.down = 4; for _ in 0..240 { t.step(&c, None, &Flat); } assert_eq!(t.shot.unwrap().rules.reach, 125.); }
    #[test] fn likings() { let Some(c) = car() else { return }; let at = [0., 1., 0.]; let l = |p: V3| liking(&NORMAL, add(at, p, 1.), at, &c); assert_eq!(l([0., 0., 9.]), 1.); assert_eq!(l([9., 0., 0.]), 0.875); assert_eq!(l([0., 0., -9.]), 0.55); assert_eq!(l([0., 9., 9.]), 0.5); assert!((lens(2.6, 20., 4) / RAD - 29.1).abs() < 0.2); }
}
