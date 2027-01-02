//! Blows between two players. Each computer moves only its own car, and sees the others a little late, so both may feel
//! the same blow, or only one of them. Each tells the owner of the other car what that one has to take; the owner takes what
//! he has not felt himself (`Felt`). Nobody moves a car that is not his.
use super::{Reader, PLAYERS};
use crate::math::*;

/// The place: metres from the middle of the struck car, along its own axes. The push in the units of Vehicle::bump
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    /// On the way to the host: whom it is for. From the host: whose car it was
    pub other: u8,
    pub at: V3,
    pub push: V3,
    /// Of the car that struck
    pub mass: f64,
}
/// A heavy truck at full speed. What is stronger is not a blow
const HARDEST: f64 = 250_000.;
/// Faster than this nobody is made by one blow, m/s
pub const MOST: f64 = 25.;
/// At the place where the host sees both, they have to be this near to each other
pub const NEAR: f64 = 25.;
pub(super) const SIZE: usize = 30;

impl Blow {
    pub(super) fn packet(&self) -> Vec<u8> {
        let mut b = vec![4, self.other];
        for v in self.at.into_iter().chain(self.push).chain([self.mass]) { b.extend((v as f32).to_le_bytes()); }
        b
    }
    pub(super) fn parse(b: &[u8]) -> Option<Self> {
        let mut r = Reader(b);
        if b.len() != SIZE || r.byte()? != 4 { return None; }
        let other = r.byte()?;
        let mut v = |max| Some([r.number(max)?, r.number(max)?, r.number(max)?]);
        let (at, push) = (v(12.)?, v(HARDEST)?);
        let mass = r.number(60_000.)?;
        ((other as usize) < PLAYERS && mass >= 100. && len(push) <= HARDEST).then_some(Self { other, at, push, mass })
    }
}

/// What the own car has felt of each player in the last moment
#[derive(Default)]
pub struct Felt([(V3, f64); PLAYERS]);
/// So long after his own blow somebody hears of the same one: two ways and the 100 ms that the others are shown late
const WHILE: f64 = 0.45;
impl Felt {
    /// The own car got this push from that player
    pub fn add(&mut self, who: u8, push: V3, now: f64) {
        let Some(f) = self.0.get_mut(who as usize) else { return };
        if now - f.1 > WHILE { f.0 = [0.; 3]; }
        *f = (add(f.0, push, 1.), now);
    }
    /// What is left of a push that somebody else has seen; what is used up is not counted twice
    pub fn rest(&mut self, who: u8, push: V3, now: f64) -> Option<V3> {
        let f = self.0.get_mut(who as usize)?;
        let how = len(push);
        if how < 1. { return None; }
        let way = mulk(push, 1. / how);
        let had = if now - f.1 > WHILE { 0. } else { dot(f.0, way).clamp(0., how) };
        f.0 = add(f.0, way, -had);
        (how - had > how * 0.05).then(|| mulk(way, how - had))
    }
}

/// The struck car is shown late: for a while it still stands where it was. Without this it was a wall meanwhile, and who
/// struck it gave it all of his speed instead of his share. Until the truth comes it moves as it has to after the blow
#[derive(Clone, Copy, Default)]
pub struct Moved { vel: V3, off: V3, since: f64, on: bool }
/// So long the guess stands at most, and then its place goes back to the shown one
const GUESS: f64 = 0.5;
impl Moved {
    /// shown: the speed it is shown with; push, mass: what it got just now
    pub fn push(&mut self, shown: V3, push: V3, mass: f64, now: f64) {
        let from = self.vel(shown, now);
        *self = Moved { vel: add(from, push, 1. / mass), off: self.off, since: now, on: true };
    }
    pub fn vel(&self, shown: V3, now: f64) -> V3 {
        if !self.on || now - self.since > GUESS { return shown; }
        // the truth is there as soon as it is shown at least as fast that way
        let d = sub(self.vel, shown);
        if dot(d, self.vel) <= 0. { shown } else { self.vel }
    }
    /// Once a step: how far from the shown place it is taken to be
    pub fn step(&mut self, shown: V3, now: f64, dt: f64) -> V3 {
        if !self.on { return [0.; 3]; }
        self.off = add(self.off, sub(self.vel(shown, now), shown), dt);
        if now - self.since > GUESS { self.off = mulk(self.off, (1. - 4. * dt).max(0.)); if len(self.off) < 0.01 { *self = Moved::default(); } }
        self.off
    }
}

/// Of the one who strikes: pushes of the same moment go as one
#[derive(Default)]
pub struct Struck([Option<Blow>; PLAYERS]);
impl Struck {
    pub fn add(&mut self, b: Blow) {
        let Some(s) = self.0.get_mut(b.other as usize) else { return };
        match s {
            Some(o) => { o.at = mulk(add(mulk(o.at, len(o.push)), b.at, len(b.push)), 1. / (len(o.push) + len(b.push)).max(1e-9)); o.push = add(o.push, b.push, 1.); }
            None => *s = Some(b),
        }
    }
    pub fn take(&mut self) -> Vec<Blow> { self.0.iter_mut().filter_map(|s| s.take()).filter(|b| len(b.push) >= 1. && len(b.push) <= HARDEST).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn blow() -> Blow { Blow { other: 2, at: [0.5, 0., -2.], push: [0., 0., 9000.], mass: 1500. } }
    #[test]
    fn only_possible_blows_are_read() {
        let b = blow().packet();
        assert_eq!((b.len(), Blow::parse(&b)), (SIZE, Some(blow())));
        for n in 0..b.len() { assert!(Blow::parse(&b[..n]).is_none()); }
        for off in (2..b.len()).step_by(4) { for v in [f32::NAN, f32::INFINITY, -1e30] {
            let mut bad = b.clone();
            bad[off..off + 4].copy_from_slice(&v.to_le_bytes());
            assert!(Blow::parse(&bad).is_none());
        } }
        for bad in [Blow { other: 8, ..blow() }, Blow { at: [13., 0., 0.], ..blow() }, Blow { push: [2e5, 2e5, 0.], ..blow() }, Blow { mass: 0., ..blow() }, Blow { mass: -900., ..blow() }] {
            assert!(Blow::parse(&bad.packet()).is_none(), "{bad:?}");
        }
    }
    #[test]
    fn what_was_felt_is_not_taken_twice() {
        let (mut f, push) = (Felt::default(), [0., 0., 1000.]);
        // not felt: all of it
        assert_eq!(f.rest(1, push, 0.), Some(push));
        // felt in two steps, 800 of 1000
        f.add(1, [0., 0., 300.], 1.);
        f.add(1, [0., 0., 500.], 1.01);
        assert!((f.rest(1, push, 1.1).unwrap()[2] - 200.).abs() < 1e-9);
        assert_eq!(f.rest(1, push, 1.1), Some(push), "it is used up");
        // felt stronger than told, from another player, the other way, or long ago
        f.add(1, [0., 0., 5000.], 2.);
        assert_eq!(f.rest(1, push, 2.1), None);
        f.add(3, [0., 0., 5000.], 3.);
        assert_eq!(f.rest(1, [0., 0., 1000.], 4.), Some(push));
        f.add(1, [0., 0., -5000.], 5.);
        assert_eq!(f.rest(1, push, 5.1), Some(push));
        f.add(1, push, 6.);
        assert_eq!(f.rest(1, push, 7.), Some(push));
        assert_eq!(f.rest(200, push, 7.), None);
    }
    #[test]
    fn a_struck_car_is_no_wall_until_it_is_shown_to_move() {
        let (dt, still) = (1. / 120., [0.; 3]);
        let mut m = Moved::default();
        assert_eq!((m.vel(still, 0.), m.step(still, 0., dt)), (still, still));
        m.push(still, [0., 0., 7500.], 1000., 1.);
        assert_eq!(m.vel(still, 1.05), [0., 0., 7.5]);
        let mut off = still;
        for i in 0..12 { off = m.step(still, 1. + i as f64 * dt, dt); }
        assert!((off[2] - 0.75).abs() < 1e-9);
        // shown as fast, or faster: the truth counts
        assert_eq!(m.vel([0., 0., 8.], 1.2), [0., 0., 8.]);
        // never shown to move (it was not believed): the shown place counts again
        assert_eq!(m.vel(still, 1.6), still);
        for i in 0..240 { off = m.step(still, 1.6 + i as f64 * dt, dt); }
        assert_eq!(off, still);
    }
    #[test]
    fn pushes_of_one_moment_go_as_one() {
        let mut s = Struck::default();
        s.add(Blow { push: [0., 0., 3000.], at: [1., 0., 0.], ..blow() });
        s.add(Blow { push: [0., 0., 1000.], at: [-1., 0., 0.], ..blow() });
        s.add(Blow { other: 5, ..blow() });
        s.add(Blow { other: 99, ..blow() });
        let all = s.take();
        assert_eq!((all.len(), all[0].push, all[0].at), (2, [0., 0., 4000.], [0.5, 0., 0.]));
        assert!(s.take().is_empty());
    }
}
