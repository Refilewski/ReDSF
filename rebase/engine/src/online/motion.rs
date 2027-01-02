//! One bounded, complete snapshot. Player IDs are assigned by the host.
//! Traffic models are indices in the fixed engine table, never paths or
//! arbitrary model numbers. No received count drives an unbounded allocation.
use super::{Reader, MAX};
use crate::{math::*, traffic};
use std::collections::VecDeque;

pub const PLAYERS: usize = 8;
pub const LIMIT: usize = 128;
const RECORD: usize = 63;
/// The number of a car in the game; what does not exist is refused where the cars are known
const CARS: u16 = 1000;
/// The model of a car in the streets that is none of the traffic's own
pub const LEFT: u8 = 255;
/// Of those no more are told
pub const MOST_LEFT: usize = 24;
#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub id: u32, pub model: u8, pub paint: u8, pub lamps: u8,
    pub pos: V3, pub vel: V3, pub z: V3, pub up: V3, pub steer: f64, pub spin: f64,
    /// Of a player, and of a car that one of them left (`LEFT`): its number in the game. Of the traffic 0, there `model` says it
    pub drives: u16,
}
impl Car {
    fn named(&self) -> bool { self.model == 0 || self.model == LEFT }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        let (id, model, paint, lamps) = (r.word()?, r.byte()?, r.byte()?, r.byte()?);
        if lamps > 7 || (model == 0 && id >= PLAYERS as u32)
            || (model != 0 && (!(100..=0x7fff_ffff).contains(&id) || model != LEFT && model as usize > traffic::FIXED)) { return None; }
        let mut v = |max| Some([r.number(max)?, r.number(max)?, r.number(max)?]);
        let (pos, vel, z, up) = (v(12000.)?, v(300.)?, v(1.01)?, v(1.01)?);
        if pos[1].abs() > 3000. || (len(z) - 1.).abs() > 0.02 || (len(up) - 1.).abs() > 0.02 || dot(z, up).abs() > 0.02 { return None; }
        let z = norm(z);
        let up = norm(cross(z, cross(up, z)));
        Some(Self { id, model, paint, lamps, pos, vel, z, up, steer: r.number(4.)?, spin: r.number(7.)?, drives: 0 })
    }
    fn write(&self, b: &mut Vec<u8>) {
        b.extend(self.id.to_le_bytes());
        b.extend([self.model, self.paint, self.lamps]);
        for v in self.pos.into_iter().chain(self.vel).chain(self.z).chain(self.up).chain([self.steer, self.spin]) {
            b.extend((v as f32).to_le_bytes());
        }
    }

    fn between(self, b: Self, t: f64) -> Self {
        if (self.model, self.drives) != (b.model, b.drives) || len(sub(self.pos, b.pos)) > 60. { return b; }
        let z = norm(ease(self.z, b.z, t));
        let x = norm(cross(ease(self.up, b.up, t), z));
        if len(x) < 0.9 || len(z) < 0.9 { return b; }
        Self { pos: ease(self.pos, b.pos, t), vel: ease(self.vel, b.vel, t), z, up: cross(z, x),
            spin: self.spin + wrap(b.spin - self.spin) * t, steer: mix(self.steer, b.steer, t), ..b }
    }
}

#[derive(Clone, Debug)]
pub struct Snapshot { pub ms: u32, pub cars: Vec<Car> }
impl Snapshot {
    pub fn packet(&self) -> Option<Vec<u8>> {
        if self.cars.len() > LIMIT || self.cars.is_empty() { return None; }
        let mut out = vec![2];
        out.extend(self.ms.to_le_bytes());
        out.push(self.cars.len() as u8);
        for c in &self.cars { c.write(&mut out); }
        // behind the cars, so that 128 of them still fit into a message
        for c in self.cars.iter().filter(|c| c.named()) { out.extend(c.drives.to_le_bytes()); }
        Some(out)
    }
    // A client may only speak for its own one car. A host must include itself.
    pub fn parse(b: &[u8], from: u8) -> Option<Self> {
        let mut r = Reader(b);
        if b.len() > MAX || r.byte()? != 2 { return None; }
        let ms = r.word()?;
        let count = r.byte()? as usize;
        if count == 0 || count > LIMIT || !(count * RECORD..=count * RECORD + 2 * (PLAYERS + MOST_LEFT)).contains(&r.0.len()) || from != 0 && count != 1 { return None; }
        let mut cars = Vec::with_capacity(count);
        for _ in 0..count {
            let c = Car::read(&mut r)?;
            if cars.iter().any(|old: &Car| old.id == c.id) { return None; }
            cars.push(c);
        }
        for c in cars.iter_mut().filter(|c| c.named()) {
            c.drives = u16::from_le_bytes(r.bytes(2)?.try_into().ok()?);
            if c.drives >= CARS { return None; }
        }
        if !r.0.is_empty() { return None; }
        (cars[0].id == from as u32 && cars[0].model == 0).then_some(Self { ms, cars })
    }
}

#[derive(Default)]
pub struct History {
    frames: VecDeque<Snapshot>,
    origin: Option<i64>,
}
impl History {
    pub fn push(&mut self, frame: Snapshot, arrival_ms: u32) -> bool {
        if self.frames.back().is_some_and(|s| s.ms >= frame.ms) { return false; }
        let offset = arrival_ms as i64 - frame.ms as i64;
        if let Some(old) = self.origin {
            if offset < old - 5000 { return false; }
        }
        self.origin = Some(self.origin.map_or(offset, |prev| prev.min(offset)));
        if self.frames.len() == 8 { self.frames.pop_front(); }
        self.frames.push_back(frame);
        true
    }

    pub fn sample(&self, now: u32) -> Vec<Car> {
        let Some(last) = self.frames.back() else { return vec![] };
        let when = now as i64 - self.origin.unwrap_or_default() - 100;
        let mut a = &self.frames[0];
        if when <= a.ms as i64 { return a.cars.clone(); }
        for b in self.frames.iter().skip(1) {
            if when <= b.ms as i64 {
                let t = (when - a.ms as i64) as f64 / (b.ms - a.ms) as f64;
                return b.cars.iter().map(|&next| a.cars.iter().find(|c| c.id == next.id)
                    .map_or(next, |c| c.between(next, t))).collect();
            }
            a = b;
        }
        let dt = (when - last.ms as i64).clamp(0, 150) as f64 / 1000.;
        last.cars.iter().map(|c| Car { pos: add(c.pos, c.vel, dt), ..*c }).collect()
    }
}

#[cfg(test)]
pub(super) fn example(id: u32, ms: u32) -> Snapshot {
    Snapshot { ms, cars: vec![Car { id, model: 0, paint: 0, lamps: 0,
        pos: [ms as f64 * 0.01, 0., 0.], vel: [10., 0., 0.],
        z: [0., 0., 1.], up: [0., 1., 0.], steer: 0., spin: 0., drives: 62 }] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_bad_wire_values_and_wrong_owner() {
        let pkt = example(2, 100).packet().unwrap();
        assert!(Snapshot::parse(&pkt, 2).is_some());
        for i in 0..pkt.len() { assert!(Snapshot::parse(&pkt[..i], 2).is_none()); }
        assert!(Snapshot::parse(&pkt, 3).is_none());
        // the places and speeds end before the two bytes of the car's number
        for off in (13..pkt.len() - 2).step_by(4) {
            for n in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30] {
                let mut bad = pkt.clone();
                bad[off..off+4].copy_from_slice(&n.to_le_bytes());
                assert!(Snapshot::parse(&bad, 2).is_none());
            }
        }
        for (off, v) in [(0, 255), (5, 255), (6, 8), (10, 200), (12, 8)] {
            let mut bad = pkt.clone(); bad[off] = v;
            assert!(Snapshot::parse(&bad, 2).is_none());
        }
        let mut bad = pkt.clone(); let n = bad.len(); bad[n - 1] = 0xff;
        assert!(Snapshot::parse(&bad, 2).is_none(), "a car of that number");
        let mut bad = pkt.clone(); bad.push(0);
        assert!(Snapshot::parse(&bad, 2).is_none());
        let mut bad = example(0, 0);
        bad.cars.push(bad.cars[0]);
        assert!(Snapshot::parse(&bad.packet().unwrap(), 0).is_none());
    }
    #[test]
    fn a_full_message_fits() {
        let mut s = example(0, 5);
        for id in 1..PLAYERS as u32 { s.cars.push(Car { id, drives: 200 + id as u16, ..s.cars[0] }); }
        for id in 0..MOST_LEFT as u32 { s.cars.push(Car { id: 5000 + id, model: LEFT, drives: 300, ..s.cars[0] }); }
        while s.cars.len() < LIMIT { let id = 100 + s.cars.len() as u32; s.cars.push(Car { id, model: 3, drives: 0, ..s.cars[0] }); }
        let b = s.packet().unwrap();
        assert!(b.len() <= MAX);
        let got = Snapshot::parse(&b, 0).unwrap().cars;
        assert_eq!((got.len(), got[0].drives, got[7].drives, got[8].drives, got[40].drives), (LIMIT, 62, 207, 300, 0));
    }
    #[test]
    fn loss_disorder_delay_and_stall() {
        let mut h = History::default();
        for (t, arrival) in [(0, 35), (50, 90), (150, 200), (200, 240)] {
            assert!(h.push(example(1, t), arrival));
        }
        assert!(!h.push(example(1, 100), 245));
        assert!(!h.push(example(1, 200), 250));
        assert!((h.sample(245)[0].pos[0] - 1.1).abs() < 1e-6);
        assert!((h.sample(2000)[0].pos[0] - 3.5).abs() < 1e-6);
        for i in 5..2000 { h.push(example(1, i*50), i*50 + 50); }
        assert_eq!(h.frames.len(), 8);
    }
}
