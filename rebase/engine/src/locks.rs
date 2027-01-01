//! The parts of the city that a mission of the story opens, and the pink barriers around them: Install/citylocking.sp. Nothing here
//! needs the window. Layout: docs/FORMATS.md, "Locked districts"; what the game does at the edge: 0x7A83D0, 0x7D1000, 0x7D18E0.
//! Free driving has no lock: the whole city is open there.
use crate::{math::*, pack::{f32_, root, u16_, u32_, Pack, Res}, roads::{right, Roads}};
use std::path::Path;

/// MaxDistanceAllowedOutsideOfArea of zapsettings.lua: so far inside (m) a place is remembered as a good one
const GOOD: f64 = 100.;
/// 0x7D18E0: metres between the barrier and the car's tail, how often it looks further along the street, and how near another car may be
const BEHIND: f64 = 7.;
const TRIES: usize = 20;
pub const ROOM: f64 = 5.;
/// 0x7CFD00: a barrier is seen from so near (m), whole within the smaller distance; so many at once
const SEEN: f64 = 80.;
const WHOLE: f64 = 8.;
const MOST: usize = 12;
/// The two models of a barrier, with their colour, how wide they are for a metre of street, and how high they stand (0x7CFD00, 0x7D0900)
pub const WALL: i32 = 0x66;
const MODELS: [(i32, [f64; 3], f64, f64); 2] = [(WALL, [0.8627, 0.0392, 0.], 0.17, -0.333333), (0x67, [2.8235, 0.1176, 0.], 0.17, -0.5)];

/// A barrier over a street: its middle, which way it runs, how wide it is
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Barrier { pub at: V3, pub along: V3, pub wide: f64 }
pub struct Lock { edge: Vec<[f64; 2]>, pub barriers: Vec<Barrier>, /* a bit for each road that may be driven on */ roads: Vec<u8>, /* seen from above, `ACROSS` metres around the middle: 255 inside, 0 outside */ pub mask: Vec<u8> }
/// The mask has so many points on a side
pub const MASK: usize = 512;
/// Metres from one side of the mask to the other, 29 m a point: measured, with it the outline lies within 4 m of the edge in 41 of 42 locks. The same in street.vert
#[cfg(test)]
const ACROSS: f64 = 14848.;

/// How the program names a lock: both halves of a CRC-32 that begins with 0 (0xBA6E10, 0x649DF0)
fn key(name: &str) -> u16 {
    let c = !name.bytes().fold(0u32, |c, b| (0..8).fold(c ^ b as u32, |c, _| c >> 1 ^ if c & 1 == 1 { 0xEDB88320 } else { 0 }));
    (c >> 16 ^ c) as u16
}

/// Every lock of the file with its key
fn all(game: &Path) -> Res<Vec<(u16, Lock)>> {
    let p = Pack::open(&game.join("Install/citylocking.sp"))?;
    crate::pack::guarded("The locked districts", || {
        let mut out = vec![];
        for e in root(&p)?.iter().filter(|e| e.is("CTYE")) {
            let n = e.down(&p, &["NONR"])?;
            let (s, r) = (n.down(&p, &["CTYS"])?.read(&p)?.into_owned(), n.down(&p, &["CTYR"])?.read(&p)?.into_owned());
            let d = crate::pack::Dds { bytes: e.down(&p, &["MDXN", "DRSP", "TEXC", "DXTC"])?.read(&p)?.into_owned() };
            if (d.w(), d.h(), d.kind(), u32_(&d.bytes, 88)) != (MASK, MASK, &[0; 4][..], 8) { return Err("a mask of an unknown kind".into()); }
            let mask = d.bytes.get(128..128 + MASK * MASK).ok_or("a mask ends too early")?.to_vec();
            let v = |o: usize| [0, 4, 8].map(|k| f32_(&s, o + k) as f64);
            let (points, walls) = (u32_(&s, 8) as usize, u32_(&s, 12) as usize);
            let edge = (0..u16_(&s, 16) as usize).map(|i| v(points + 16 * i)).map(|q| [q[0], q[2]]).collect();
            let barriers = (0..u16_(&s, 18) as usize).map(|i| walls + 48 * i).map(|o| Barrier { at: v(o), along: v(o + 16), wide: f32_(&s, o + 32) as f64 }).collect();
            out.push((u32_(&s, 20) as u16, Lock { edge, barriers, roads: r[u32_(&r, 4) as usize..].to_vec(), mask }));
        }
        Ok(out)
    })
}

impl Lock {
    /// By its name in the game's scripts (cityLocking in missionprogression.lua)
    pub fn read(game: &Path, name: &str) -> Res<Lock> {
        all(game)?.into_iter().find(|l| l.0 == key(name)).map(|l| l.1).ok_or_else(|| format!("no locked district {name}"))
    }
    /// Metres to the edge, above 0 inside. Heights do not count
    pub fn room(&self, p: V3) -> f64 { self.border(p).0 }
    /// The same, and the nearest place on the edge (0x7D15A0)
    fn border(&self, p: V3) -> (f64, [f64; 2]) {
        let (mut far, mut at, mut inside) = (f64::INFINITY, [p[0], p[2]], false);
        for (i, a) in self.edge.iter().enumerate() {
            let b = self.edge[(i + 1) % self.edge.len()];
            let (d, q) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[2] - a[1]]);
            let t = clamp((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-9), 0., 1.);
            let l = (q[0] - d[0] * t).hypot(q[1] - d[1] * t);
            if l < far { (far, at) = (l, [a[0] + d[0] * t, a[1] + d[1] * t]); }
            if (a[1] > p[2]) != (b[1] > p[2]) && q[0] < d[0] * q[1] / d[1] { inside = !inside; }
        }
        (if inside { far } else { -far }, at)
    }
    /// The place in the middle of Shift stays so far inside (0x7C0500)
    pub fn within(&self, p: V3, least: f64) -> V3 {
        let (room, at) = self.border(p);
        if room >= least { return p; }
        let d = mulk([p[0] - at[0], 0., p[2] - at[1]], if room < 0. { -1. } else { 1. });
        let l = len(d);
        if l < 1e-3 { return p; }
        add([at[0], p[1], at[1]], d, least / l)
    }
    /// May Shift go into this car? Not when it is outside, or drives out within 2 s (0x7C2D90)
    pub fn takes(&self, p: V3, ahead: V3, speed: f64) -> bool {
        let (room, at) = self.border(p);
        if room <= 0. { return false; }
        let to = dot([at[0] - p[0], 0., at[1] - p[2]], ahead) / room * speed;
        to <= 0. || room / to > 2.
    }
    /// Does traffic drive on this road?
    pub fn opens(&self, road: u32) -> bool { self.roads.get(road as usize / 8).is_some_and(|b| b >> (road % 8) & 1 == 1) }
    /// 0x7D0660
    fn nearest(&self, p: V3) -> Option<&Barrier> { self.barriers.iter().min_by(|a, b| a.far(p).total_cmp(&b.far(p))) }

    /// 0x7D18E0: behind the barrier nearest to where the car went out, on the street, with its tail to the barrier. Place and heading in degrees
    pub fn back(&self, out: V3, long: f64, roads: &Roads, free: &dyn Fn(V3) -> bool) -> Option<(V3, f64)> {
        let b = self.nearest(out)?;
        let way = { let n = right(b.along); if self.room(add(b.at, n, 2.)) > self.room(add(b.at, n, -2.)) { n } else { mulk(n, -1.) } };
        let street = |q: &(u32, f64)| { let p = roads.at(q.0, q.1).0; (p[1] - b.at[1]).abs() < 8. };
        let (mut r, near) = roads.around(b.at[0], b.at[2], 40.).into_iter().filter(street).min_by(|a, c| len(sub(roads.at(a.0, a.1).0, b.at)).total_cmp(&len(sub(roads.at(c.0, c.1).0, b.at))))?;
        let mut s = clamp(roads.along(r, near, b.at).0, 0., roads.roads[r as usize].long);
        let mut dir = if dot(roads.at(r, s).1, way) > 0. { 1. } else { -1. };
        let mut last = None;
        for _ in 0..TRIES {
            (r, s, dir) = further(roads, (r, s, dir), long / 2. + BEHIND)?;
            // the lane of his own side; on a one-way street the one that there is, against the traffic; in an alley its middle
            let (own, other) = if dir > 0. { (1, 2) } else { (2, 1) };
            let lane = roads.lane(r, s, own, 0.).or_else(|| roads.lane(r, s, other, 0.));
            let (p, t) = roads.beside(r, s, lane.map_or(0., |l| l.mid));
            last = Some((p, (t[0] * dir).atan2(t[2] * dir).to_degrees()));
            if self.room(p) > 0. && free(p) { return last; }
        }
        last.filter(|l| self.room(l.0) > 0.)
    }

    /// The barriers that are seen from here, with both models: fainter the further away they are (0x7D0B40), at most twelve
    pub fn shown(&self, eye: V3) -> Vec<(i32, [V3; 3], V3, [f64; 4])> {
        let mut near: Vec<_> = self.barriers.iter().map(|b| (b.far(eye), b)).filter(|b| b.0 < SEEN).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(MOST);
        near.iter().rev().flat_map(|(far, b)| MODELS.map(|(id, c, wide, up)| {
            let alpha = 1. - ((far * far - WHOLE * WHOLE).abs() / (SEEN * SEEN)).min(1.);
            let axes = [mulk(b.along, wide * b.wide), [0., 1., 0.], mulk(right(b.along), -1.)];
            (id, axes, add(b.at, [0., 1., 0.], up), [c[0], c[1], c[2], alpha])
        })).collect()
    }
}
impl Barrier {
    fn far(&self, p: V3) -> f64 { let t = clamp(dot(sub(p, self.at), self.along), -self.wide / 2., self.wide / 2.); len(sub(add(self.at, self.along, t), p)) }
}

/// So many metres on along the street, straight ahead at a crossing (0x7CEC30)
fn further(roads: &Roads, (mut r, mut s, mut dir): (u32, f64, f64), by: f64) -> Option<(u32, f64, f64)> {
    let mut left = by;
    for _ in 0..50 {
        let q = &roads.roads[r as usize];
        let rest = if dir > 0. { q.long - s } else { s };
        if left < rest { return Some((r, s + dir * left, dir)); }
        left -= rest;
        let end = (dir > 0.) as u8;
        let (p, t) = roads.at(r, if end == 1 { q.long } else { 0. });
        let t = mulk(t, dir);
        let next = |n: &(u32, u8)| {
            let long = roads.roads[n.0 as usize].long;
            let (a, h) = roads.at(n.0, if n.1 == 0 { 0. } else { long });
            let (d, h) = (sub(a, p), mulk(h, if n.1 == 0 { 1. } else { -1. }));
            (len(d), dot(if len(d) > 5. { norm(d) } else { h }, t))
        };
        let on = if q.plain[end as usize].is_empty() { &q.met[end as usize] } else { &q.plain[end as usize] };
        let (n, gap) = on.iter().map(|n| (*n, next(n))).max_by(|a, b| a.1 .1.total_cmp(&b.1 .1)).map(|(n, k)| (n, k.0))?;
        left = (left - gap).max(0.);
        r = n.0;
        (s, dir) = if n.1 == 0 { (0., 1.) } else { (roads.roads[r as usize].long, -1.) };
    }
    None
}

/// The player at the edge: text, black picture, and back on the street the other way
#[derive(Clone, Copy, Debug, Default)]
pub struct Border { fade: f64, /* where he went out */ out: V3, good: Option<(V3, f64)> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Crossed { Nothing, /* the picture begins to go black */ Begins, /* it is black: put him back from here */ Back(V3) }
/// fadeOut and fadeIn of spoolingsystem.lua last this long when nobody says otherwise
const FADE: f64 = 1.;
impl Border {
    /// 0x7A83D0, after every step
    pub fn step(&mut self, lock: &Lock, at: V3, heading: f64, dt: f64) -> Crossed {
        if self.fade > 0. {
            let was = self.fade;
            self.fade = if was + dt >= 2. * FADE { 0. } else { was + dt };
            return if was < FADE && was + dt >= FADE { Crossed::Back(self.out) } else { Crossed::Nothing };
        }
        let room = lock.room(at);
        if room >= GOOD || self.good.is_none() && room > 0. { self.good = Some((at, heading)); }
        if room > 0. { return Crossed::Nothing; }
        (self.out, self.fade) = (at, dt);
        Crossed::Begins
    }
    /// When no street is found at the barrier: the last good place, the other way round
    pub fn good(&self) -> Option<(V3, f64)> { self.good.map(|(p, h)| (p, h + 180.)) }
    pub fn busy(&self) -> bool { self.fade > 0. }
    /// 0 to 1: how black the picture is
    pub fn dark(&self) -> f64 { if self.fade <= 0. { 0. } else { 1. - ((self.fade - FADE) / FADE).abs() } }
}

/// 400 m wide, for tests
#[cfg(test)]
pub fn square() -> Lock { Lock { edge: vec![[-200., -200.], [200., -200.], [200., 200.], [-200., 200.]], barriers: vec![], roads: vec![0b101], mask: vec![] } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data;
    const STORY: [&str; 9] = ["Level11_Exposition_Part1", "Level12_Exposition_Part2", "Level1", "Level2", "Level3", "Level4", "Level_Ambulance", "Level_WAKEUP", "Level_Epilogue"];
    /// The picture for the map shows the same part as the edge
    #[test]
    fn the_mask_is_the_same_part() {
        let Ok(game) = data::need_game() else { return };
        for n in STORY {
            let l = Lock::read(&game, &named(n)).unwrap();
            // the whole city: nothing is darker, not even the sea
            if n == "Level4" { assert!(l.mask.iter().all(|m| *m == 255)); continue; }
            let (mut seen, mut wrong) = (0, 0);
            for (i, m) in l.mask.iter().enumerate() {
                let at = |k: usize| (k as f64 + 0.5) / MASK as f64 * ACROSS - ACROSS / 2.;
                let room = l.room([at(i % MASK), 0., at(i / MASK)]);
                if room.abs() > 64. { seen += (room > 0.) as u32; wrong += ((*m > 127) != (room > 0.)) as u32; }
            }
            assert!(seen > 100 && wrong == 0, "{n}: {wrong} wrong, {seen} inside");
        }
    }
    #[test]
    fn shift_stays_inside_and_takes_no_car_that_leaves() {
        let l = square();
        assert_eq!(l.within([50., 7., 0.], 3.), [50., 7., 0.]);
        for x in [199., 200.5, 260.] { let q = l.within([x, 7., 20.], 3.); assert!(len(sub(q, [197., 7., 20.])) < 1e-9, "{q:?}"); }
        let east = [1., 0., 0.];
        assert!(l.takes([150., 0., 0.], east, 20.) && !l.takes([170., 0., 0.], east, 20.) && l.takes([170., 0., 0.], [-1., 0., 0.], 20.) && !l.takes([201., 0., 0.], east, 0.));
    }
    fn named(n: &str) -> String { format!("CityLocking{n}") }

    #[test]
    fn every_lock_of_the_story_is_in_the_file() {
        let Ok(game) = data::need_game() else { return };
        let file = all(&game).unwrap();
        assert_eq!(file.len(), 49);
        let sizes = STORY.map(|n| { let l = Lock::read(&game, &named(n)).unwrap(); (l.edge.len(), l.barriers.len()) });
        assert_eq!(sizes, [(34, 20), (37, 35), (77, 31), (92, 24), (48, 2), (34, 0), (40, 29), (44, 40), (24, 20)]);
        assert!(Lock::read(&game, "CityLockingLevel9").is_err());
        // each barrier stands on the edge (the races of the online game have a few that do not)
        for n in STORY { let l = Lock::read(&game, &named(n)).unwrap(); for b in &l.barriers {
            assert!(l.room(b.at).abs() < 0.1, "{n} {b:?}");
            assert!((len(b.along) - 1.).abs() < 1e-3 && b.wide > 0., "{n} {b:?}");
        } }
    }
    /// Level 1 to 4 each open more of the city, and the mask of the roads says the same as the edge
    #[test]
    fn the_roads_inside_are_the_open_ones() {
        let Ok(game) = data::need_game() else { return };
        let roads = Roads::read(&game).unwrap();
        let mut last = 0;
        for n in ["Level1", "Level2", "Level3", "Level4"] {
            let l = Lock::read(&game, &named(n)).unwrap();
            let (mut open, mut wrong, mut count) = (0, 0, 0);
            for r in (0..roads.roads.len() as u32).filter(|r| roads.drives(*r)) {
                let long = roads.roads[r as usize].long;
                let inside = [0., 0.25, 0.5, 0.75, 1.].map(|k| l.room(roads.at(r, long * k).0) > 0.);
                open += l.opens(r) as u32;
                if inside.iter().all(|i| *i == inside[0]) { count += 1; wrong += (inside[0] != l.opens(r)) as u32; }
            }
            println!("{n}: {open} roads open, {wrong} of {count} other than the edge says");
            assert!(open > last && wrong * 50 < count, "{n}: {wrong} of {count}");
            last = open;
        }
    }
    /// At every barrier of the story he comes back inside, on the street, looking into the open part
    #[test]
    fn whoever_goes_out_comes_back_the_other_way() {
        let Ok(game) = data::need_game() else { return };
        let roads = Roads::read(&game).unwrap();
        let (mut n, mut lost) = (0, vec![]);
        for name in STORY {
            let l = Lock::read(&game, &named(name)).unwrap();
            for b in &l.barriers {
                let Some((p, h)) = l.back(b.at, 4.6, &roads, &|_| true) else { lost.push((name, b.at)); continue };
                n += 1;
                let z = [h.to_radians().sin(), 0., h.to_radians().cos()];
                assert!(l.room(p) > 0., "{name} {b:?} {p:?}");
                assert!(roads.under(p).is_some(), "{name}: no street at {p:?}");
                // away from the barrier, not towards it
                assert!(len(sub(add(p, z, 1.), b.at)) > len(sub(p, b.at)) - 0.3, "{name} {b:?} {p:?} {h}");
            }
        }
        println!("{n} come back, no street: {lost:?}");
        assert!(lost.is_empty() && n > 200, "{n} {lost:?}");
    }
    #[test]
    fn a_car_in_the_way_moves_him_on() {
        let Ok(game) = data::need_game() else { return };
        let roads = Roads::read(&game).unwrap();
        let l = Lock::read(&game, "CityLockingLevel1").unwrap();
        let b = l.barriers[1];
        let first = l.back(b.at, 4.6, &roads, &|_| true).unwrap().0;
        assert!((5. ..25.).contains(&len(sub(first, b.at))), "{}", len(sub(first, b.at)));
        let next = l.back(b.at, 4.6, &roads, &|p| len(sub(p, first)) > ROOM).unwrap().0;
        assert!((7. ..14.).contains(&len(sub(next, first))), "{}", len(sub(next, first)));
    }
    #[test]
    fn the_edge_makes_the_picture_black_once() {
        let square = square();
        assert_eq!([0, 1, 2, 9].map(|r| square.opens(r)), [true, false, true, false]);
        assert_eq!((square.room([0., 9., 0.]), square.room([190., 0., 0.]), square.room([230., 0., 240.])), (200., 10., -50.));
        let (mut b, mut log) = (Border::default(), vec![]);
        for i in 0..1200 {
            let x = if log.len() < 2 { i as f64 } else { 150. };
            match b.step(&square, [x, 0., 0.], 90., 1. / 120.) { Crossed::Nothing => {} c => { if let Crossed::Back(_) = c { assert!(b.dark() > 0.98); } log.push(c); } }
        }
        assert_eq!(log, [Crossed::Begins, Crossed::Back([200., 0., 0.])]);
        assert!(!b.busy() && b.dark() == 0.);
        let (p, h) = b.good().unwrap();
        assert_eq!((p[0], h), (100., 270.));
    }
    #[test]
    fn barriers_fade_with_the_distance() {
        let at = [0., 5., 0.];
        let l = Lock { edge: vec![], barriers: vec![Barrier { at, along: [1., 0., 0.], wide: 20. }], roads: vec![], mask: vec![] };
        let alpha = |z: f64| l.shown([0., 5., z]).first().map(|s| s.3[3]);
        assert_eq!((l.shown(at).len(), alpha(8.), alpha(81.)), (2, Some(1.), None));
        assert!((alpha(40.).unwrap() - 0.76).abs() < 0.01);
    }
}
