//! The player's car and what hangs on it: pulling, catching a car with a tow truck, shaking it off again, and driving under trailers. The rules are in dsf::trailer
use super::*; use dsf::{trailer::{self, Rig, Tie, TRACTOR, TRAILER, TRUCK}, vehicle::STEP};
/// The lead of a trailer while the player changes over from one car to the next
const WAITS: u64 = u64::MAX;
/// What is known of the player's own car. id and body: which car this is for
#[derive(Default)] pub struct Towing { of: Option<(u32, usize)>, pub rig: Rig, shake: Shake, time: f64, /* under this one's trailer now */ pub below: Option<(u64, bool)> }
/// unhookPlayerVehicleWithWaggle (vehiclemanagercore.lua:541): the stick goes over half its way from side to side ten times within 1.5 s
#[derive(Default)] struct Shake { side: i8, at: std::collections::VecDeque<f64> }
impl Shake { fn step(&mut self, steer: f64, time: f64) -> bool {
    let side = if steer > 0.5 { 1 } else if steer < -0.5 { -1 } else { return false }; if side == self.side { return false; } self.side = side; self.at.push_back(time); if self.at.len() < 10 { return false; } let first = self.at.pop_front().unwrap_or(time); if time >= first + 1.5 { return false; } *self = Shake::default(); true
} }
impl Game {
    /// After every step of the physics, before the blows
    pub fn tow(&mut self, input: Input) {
        let t = &mut self.towing; t.time += STEP; if t.of != Some((self.id, self.body)) { *t = Towing { of: Some((self.id, self.body)), rig: Rig::of(&self.drive), time: t.time, ..Default::default() }; }
        let own = &t.rig; let Some(c) = self.traffic.cars.iter_mut().find(|c| c.tow.is_some_and(|t| t.lead == 0)) else { t.shake = Shake::default(); return }; let Some(rig) = self.traffic.rigs.get(c.model) else { return };
        // a trailer stays on its tractor (0x8D4290), a tow truck lets go when it is shaken or a wreck (0x8D9A90)
        let fits = own.hook.is_some() && (own.kind == TRACTOR) == (rig.kind == TRAILER); let off = own.kind == TRUCK && (t.shake.step(input.steer, t.time) || self.damage.total >= 1.); if !fits || off { c.unhook(); return; }
        let brake = if self.car.speed() > 0.5 { input.brake } else { 0. }; trailer::pull(&mut self.car, own, c, rig, brake, &*self.world, STEP);
    }
    /// A car the player has just touched: does his tow truck catch it?
    pub fn catch(&mut self, id: u64) {
        if self.traffic.towed(0).is_some() || self.traffic.towed(id).is_some() || self.damage.total >= 1. { return; } let rigs = self.traffic.rigs.clone(); let Some(c) = self.traffic.cars.iter_mut().find(|c| c.id == id && !c.led) else { return }; let Some(rig) = rigs.get(c.model) else { return }; let Some(off) = trailer::catches(&self.car, &self.towing.rig, c, rig) else { return };
        c.tow = Some(Tie { lead: 0, off, left: 1., run: dot(c.vel(), c.z), ..Tie::default() }); if let Some(s) = &self.sound { s.ui(0xA7A94167); } // 0x8D93A0
    }
    /// Where the hook of the car is in the picture that is drawn
    pub fn hook_shown(&self, s: &Pose) -> Option<V3> { let r = &self.towing.rig; let h = sub([r.hook?[0], r.hook?[1] - r.up, r.hook?[2]], self.car.com); Some(add(add(add(s.pos, s.x, h[0]), s.y, h[1]), s.z, h[2])) }
    /// Is the player under a trailer now? Who pulls it, and is he through already. Not his own (0x870EE0)
    pub fn below(&self) -> Option<(u64, bool)> { let rigs = &self.traffic.rigs; self.traffic.cars.iter().filter(|c| len(sub(c.pos, self.car.pos)) < 14. && c.tow.is_none_or(|t| t.lead != 0)).filter_map(|c| { let (under, through) = trailer::under(&self.car, &self.towing.rig, c, rigs.get(c.model)?); under.then_some((c.tow.map_or(c.id, |t| t.lead), through)) }).next() }
    /// The player gets into this car: what he pulled stays with the old one, what hangs on the new one is his. And when it is itself being towed, it is let go
    pub fn change_over(&mut self, id: u64) { for c in &mut self.traffic.cars { if let Some(t) = &mut c.tow { if t.lead == 0 { t.lead = WAITS; } else if t.lead == id { let run = dot(c.vel(), c.z); if let Some(t) = &mut c.tow { (t.lead, t.run, t.side) = (0, run, 0.); } } } } }
    /// The car he left has its number now; None: it is gone
    pub fn left_behind(&mut self, id: Option<u64>) { for c in &mut self.traffic.cars { if c.tow.is_some_and(|t| t.lead == WAITS) { match (id, &mut c.tow) { (Some(id), Some(t)) => t.lead = id, _ => c.unhook() } } } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn ten_times_in_a_second_and_a_half() { let go = |every: f64| { let mut s = Shake::default(); (0..24).any(|k| s.step(if k % 2 == 0 { 1. } else { -1. }, k as f64 * every)) }; assert!(go(0.14) && !go(0.2)); let mut s = Shake::default(); assert!(!(0..400).any(|k| s.step(1., k as f64 * 0.01))); }
}
