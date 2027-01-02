//! What a player can do online only: another car on the spot, an impulse against another player, a new car out of Shift, and
//! the taking of a player's car. All share one charge. The numbers are those of the scripts zapweaponsupport, zapattack,
//! zapswap, abilityconstants and zapmultiplayersettings (read 2027-01-02). Nothing here knows the engine or a socket.
use super::{Reader, PLAYERS};
use crate::math::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skill { Swap, Impulse, Spawn, Take }
impl Skill {
    pub const ALL: [Skill; 4] = [Skill::Swap, Skill::Impulse, Skill::Spawn, Skill::Take];
    /// How much of the full charge it takes, when it worked and when it did not (onlineWeaponCosts). Only the impulse can fail
    pub fn cost(self, failed: bool) -> f64 {
        match self { Skill::Swap | Skill::Spawn => 0.5, Skill::Impulse if failed => 0.5, Skill::Impulse | Skill::Take => 1. }
    }
    /// The level of a player that opens it (onlineprogressionleveldata). The table names none for the last one
    pub fn level(self) -> Option<u8> { match self { Skill::Swap => Some(5), Skill::Impulse => Some(8), Skill::Spawn => Some(14), Skill::Take => None } }
    /// Where it can be used: in the car, and in Shift
    pub fn place(self) -> [bool; 2] { match self { Skill::Swap => [true, true], _ => [false, true] } }
}

/// Seconds until the charge is full, and with the upgrade of level 38
pub const FULL: [f64; 2] = [45., 40.];
/// So long after a use the charging begins
const DELAY: f64 = 1.;
/// The common charge of one player. It begins empty
#[derive(Clone, Copy, Default, Debug)]
pub struct Charge { pub upgraded: bool, fuel: f64, used: Option<(f64, f64)> }
impl Charge {
    fn full(&self) -> f64 { FULL[self.upgraded as usize] }
    pub fn part(&self) -> f64 { self.fuel / self.full() }
    pub fn step(&mut self, dt: f64) {
        match &mut self.used {
            Some((left, rest)) => { *left -= dt; if *left <= 0. { self.fuel = *rest; self.used = None; } }
            None => self.fuel = (self.fuel + dt).min(self.full()),
        }
    }
    pub fn ready(&self) -> bool { self.ready_in(0.) }
    /// Or nearly: the host's clock for a guest began a little later than the guest's own
    pub fn ready_in(&self, slack: f64) -> bool { self.used.is_none() && self.fuel + slack >= self.full() }
    pub fn fire(&mut self, what: Skill, failed: bool) { self.used = Some((DELAY, self.full() * (1. - what.cost(failed)))); }
    /// For tests
    pub fn fill(&mut self) { (self.fuel, self.used) = (self.full(), None); }
}

/// Seconds on the target for a full lock, and how long it may be lost meanwhile (zapattack.lua)
pub const LOCK: f64 = 1.25;
const LOST: f64 = 2.;
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Lock { pub on: Option<u8>, time: f64, off: f64 }
impl Lock {
    /// aimed: the player under the cross now. Time off the target is not counted, and too much of it ends the lock
    pub fn step(&mut self, aimed: Option<u8>, dt: f64) {
        match aimed {
            Some(k) if self.on == Some(k) => { self.time += dt; self.off = 0.; }
            Some(k) => *self = Lock { on: Some(k), ..Default::default() },
            None => { self.off += dt; if self.off >= LOST { *self = Lock::default(); } }
        }
    }
    pub fn much(&self) -> f64 { (self.time / LOCK).min(1.) }
}
/// What an impulse of this lock does: its strength, and the part of the car it breaks
pub fn impulse(lock: f64) -> (f64, f64) {
    if lock < 0.4 { return (0.4, 0.); }
    ((0.4 + (lock - 0.4)).min(1.), ((lock - 0.4) * 0.833).min(0.5))
}

/// The bar of boost, ram and Shift online (abilityconstants "multiplayer", zapmultiplayersettings level 1)
pub mod bar {
    /// Needed for a start of boost or ram, and what it takes at once. Holding costs nothing
    pub const START: f64 = 51.;
    pub const COST: f64 = 25.;
    /// The boost ends at this many points, and after so many seconds
    pub const LOW: f64 = 25.;
    pub const LONG: f64 = 5.;
    /// Shift needs as much as it costs
    pub const RISE: f64 = 25.;
    /// Seconds in Shift before it takes points
    pub const FREE: f64 = 1.;
    pub fn back(points: f64) -> f64 { if points >= 25. { 2.73 } else { 3.85 } }
    pub fn drain(points: f64) -> f64 { if points >= 25. { 2. } else { 1.82 } }
}

/// What a guest asks the host for. n: his number for it, which the answer names
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ask { pub n: u8, pub what: Wish }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wish {
    /// Another car on the spot
    Swap,
    /// Against this player, with so much of a lock; away from where the attacker looks from
    Impulse { to: u8, lock: f64, way: V3 },
    /// A new car there. His old one stays in the streets
    Spawn { at: V3 },
    /// Shift into that car of the traffic. His old one stays in the streets
    Into { car: u32 },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push { pub from: u8, pub power: f64, pub hurt: f64, pub way: V3 }
/// From the host to a guest
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Say { Answer { n: u8, yes: bool }, Pushed(Push) }

fn put(b: &mut Vec<u8>, all: &[f64]) { for v in all { b.extend((*v as f32).to_le_bytes()); } }
fn way(r: &mut Reader<'_>) -> Option<V3> {
    let v = [r.number(1.01)?, r.number(1.01)?, r.number(1.01)?];
    ((len(v) - 1.).abs() < 0.02).then(|| norm(v))
}
impl Ask {
    pub(super) fn packet(&self) -> Vec<u8> {
        let mut b = vec![5, self.n];
        match self.what {
            Wish::Swap => b.push(1),
            Wish::Impulse { to, lock, way } => { b.extend([2, to]); put(&mut b, &[lock, way[0], way[1], way[2]]); }
            Wish::Spawn { at } => { b.push(3); put(&mut b, &at); }
            Wish::Into { car } => { b.push(4); b.extend(car.to_le_bytes()); }
        }
        b
    }
    pub(super) fn parse(b: &[u8]) -> Option<Self> {
        let mut r = Reader(b);
        if r.byte()? != 5 { return None; }
        let n = r.byte()?;
        let what = match r.byte()? {
            1 => Wish::Swap,
            2 => {
                let (to, lock) = (r.byte()?, r.number(1.)?);
                if to as usize >= PLAYERS || lock < 0. { return None; }
                Wish::Impulse { to, lock, way: way(&mut r)? }
            }
            3 => Wish::Spawn { at: [r.number(12000.)?, r.number(3000.)?, r.number(12000.)?] },
            4 => Wish::Into { car: r.word()? },
            _ => return None,
        };
        r.0.is_empty().then_some(Self { n, what })
    }
}
impl Say {
    pub(super) fn packet(&self) -> Vec<u8> {
        match self {
            Say::Answer { n, yes } => vec![6, *n, *yes as u8],
            Say::Pushed(p) => { let mut b = vec![7, p.from]; put(&mut b, &[p.power, p.hurt, p.way[0], p.way[1], p.way[2]]); b }
        }
    }
    pub(super) fn parse(b: &[u8]) -> Option<Self> {
        let mut r = Reader(b);
        let say = match r.byte()? {
            6 => Say::Answer { n: r.byte()?, yes: match r.byte()? { 0 => false, 1 => true, _ => return None } },
            7 => {
                let (from, power, hurt) = (r.byte()?, r.number(1.)?, r.number(0.5)?);
                if from as usize >= PLAYERS || power < 0. || hurt < 0. { return None; }
                Say::Pushed(Push { from, power, hurt, way: way(&mut r)? })
            }
            _ => return None,
        };
        r.0.is_empty().then_some(say)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_charge_is_shared_and_comes_back_by_time() {
        let mut c = Charge::default();
        assert!(!c.ready() && c.part() == 0.);
        for _ in 0..449 { c.step(0.1); }
        assert!(!c.ready() && c.ready_in(0.5));
        c.step(0.2);
        assert!(c.ready());
        c.fire(Skill::Swap, false);
        assert!(!c.ready() && !c.ready_in(99.), "nothing else in the same moment");
        c.step(0.9);
        assert_eq!(c.part(), 1., "the charge falls after the second is over");
        c.step(0.2);
        assert_eq!(c.part(), 0.5);
        for _ in 0..224 { c.step(0.1); }
        assert!(!c.ready());
        c.step(0.2);
        assert!(c.ready());
        c.fire(Skill::Impulse, false);
        c.step(1.1);
        assert_eq!(c.part(), 0.);
        let mut c = Charge { upgraded: true, ..Default::default() };
        for _ in 0..401 { c.step(0.1); }
        assert!(c.ready());
        assert_eq!((Skill::Impulse.cost(true), Skill::Take.cost(false)), (0.5, 1.));
        assert_eq!(Skill::ALL.map(|s| s.level()), [Some(5), Some(8), Some(14), None]);
    }
    #[test]
    fn a_lock_needs_its_time_on_one_target() {
        let mut l = Lock::default();
        for _ in 0..6 { l.step(Some(3), 0.25); }
        assert_eq!((l.on, l.much()), (Some(3), 1.));
        // lost for a moment: it stays; on another one it begins again
        for _ in 0..7 { l.step(None, 0.25); }
        assert_eq!(l.on, Some(3));
        l.step(Some(3), 0.25);
        for _ in 0..8 { l.step(None, 0.25); }
        assert_eq!(l, Lock::default());
        l.step(Some(1), 0.25);
        l.step(Some(1), 0.25);
        assert!((l.much() - 0.2).abs() < 1e-9);
        l.step(Some(2), 0.25);
        assert_eq!(l.much(), 0.);
    }
    #[test]
    fn strength_and_damage_of_an_impulse() {
        assert_eq!(impulse(0.), (0.4, 0.));
        assert_eq!(impulse(0.39), (0.4, 0.));
        let (a, b) = impulse(1.);
        assert!((a - 1.).abs() < 1e-9 && (b - 0.4998).abs() < 1e-9);
        let (a, b) = impulse(0.7);
        assert!((a - 0.7).abs() < 1e-9 && (b - 0.2499).abs() < 1e-9);
    }
    #[test]
    fn only_possible_wishes_are_read() {
        let z = [0., 0., 1.];
        for what in [Wish::Swap, Wish::Impulse { to: 7, lock: 0.5, way: z }, Wish::Spawn { at: [100., 5., -2000.] }, Wish::Into { car: 4711 }] {
            let b = Ask { n: 9, what }.packet();
            assert_eq!(Ask::parse(&b), Some(Ask { n: 9, what }));
            for n in 0..b.len() { assert!(Ask::parse(&b[..n]).is_none()); }
            let mut long = b.clone();
            long.push(0);
            assert!(Ask::parse(&long).is_none());
        }
        for what in [Wish::Impulse { to: 8, lock: 0.5, way: z }, Wish::Impulse { to: 1, lock: 1.5, way: z }, Wish::Impulse { to: 1, lock: -0.1, way: z },
            Wish::Impulse { to: 1, lock: 0.5, way: [0.; 3] }, Wish::Impulse { to: 1, lock: f64::NAN, way: z }, Wish::Spawn { at: [f64::INFINITY, 0., 0.] }, Wish::Spawn { at: [0., 4000., 0.] }] {
            assert!(Ask::parse(&Ask { n: 0, what }.packet()).is_none(), "{what:?}");
        }
        assert!(Ask::parse(&[5, 0, 9]).is_none());
        for s in [Say::Answer { n: 3, yes: true }, Say::Pushed(Push { from: 2, power: 0.5, hurt: 0.25, way: z })] {
            let b = s.packet();
            assert_eq!(Say::parse(&b), Some(s));
            for n in 0..b.len() { assert!(Say::parse(&b[..n]).is_none()); }
        }
        for s in [Push { from: 8, power: 0.5, hurt: 0., way: z }, Push { from: 1, power: 2., hurt: 0., way: z }, Push { from: 1, power: 1., hurt: 0.9, way: z }, Push { from: 1, power: 1., hurt: 0., way: [9., 0., 0.] }] {
            assert!(Say::parse(&Say::Pushed(s).packet()).is_none(), "{s:?}");
        }
        assert!(Say::parse(&[6, 0, 2]).is_none());
    }
}
