//! Time that passes by itself while driving, in Modern: from the day through the sunset to the night and back. The light of the next moment is worked out by another thread, so that no picture waits for it.
use dsf::{math::*, sky::{self, Air}}; use std::sync::{mpsc::{channel, Receiver}, Arc}; use crate::Game;

/// Seconds for the whole way from the day to the night; both stay for a while. Ours, the game has one hour for each mission
const HALF: f64 = 900.; const STAY: f64 = 300.;
/// The steps of the light: small enough that none is seen
const STEP: f64 = 0.008;
#[derive(Default)] pub struct Clock { /* 0 the day, 4 the night, as in sky.rs */ at: f64, back: bool, wait: f64, shown: Option<f64>, night: Option<Arc<Air>>, next: Option<Receiver<(f64, Air, f64, Arc<Air>)>> }
impl Clock {
    /// Moves on; at both ends it waits and turns round
    fn go(&mut self, dt: f64) { let end = sky::NIGHT as f64; if self.wait > 0. { self.wait -= dt; return; } self.at = clamp(self.at + if self.back { -dt } else { dt } * end / HALF, 0., end); if self.at == if self.back { 0. } else { end } { self.back = !self.back; self.wait = STAY; } }
}
impl Game {
    /// Once a picture while driving
    pub fn tick(&mut self, dt: f64) {
        let look = self.looks.style(); if self.loud[6] == 0. || !look.rich || self.studio.is_some() || self.photo.is_some() { if self.clock.shown.take().is_some() && self.studio.is_none() { self.screen.sun = None; } return; }
        let c = &mut self.clock; if c.shown.is_none() || sky::nearest(c.at) != look.hour { (c.at, c.wait, c.shown) = (look.hour as f64, 0., Some(-1.)); self.screen.sun = None; } // begun, or another hour chosen in the menu
        c.go(dt); let mut now = None; if let Some(Ok((x, air, lamps, night))) = c.next.as_ref().map(|r| r.try_recv()) { (c.next, c.night) = (None, Some(night)); now = Some((x, air, lamps)); }
        if c.next.is_none() && now.is_none() && (c.at - c.shown.unwrap_or(-1.)).abs() >= STEP { let (send, back) = channel(); let (x, night) = (c.at, c.night.clone()); c.next = Some(back); std::thread::spawn(move || { let night = night.unwrap_or_else(|| Arc::new(Air::new(sky::NIGHT))); let (a, lamps) = Air::between(x, &night); let _ = send.send((x, a, lamps, night)); }); }
        if let Some((x, air, lamps)) = now { if let Err(e) = self.screen.sunrise(x, air, lamps) { dsf::log::note(&format!("the light of the hour: {e}")); return; } self.clock.shown = Some(x); }
        let hour = sky::nearest(self.clock.at); if hour != look.hour { self.looks.all[self.looks.now].hour = hour; self.screen.look.hour = hour; } // for the menu, the lamps of the cars and the sounds
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn a_day_and_a_night() { let mut c = Clock::default(); let (mut most, mut t) = (0f64, 0.); while t < HALF + STAY / 2. { c.go(0.1); t += 0.1; most = most.max(c.at); } assert_eq!((most, c.at, c.back), (4., 4., true)); while t < 2. * HALF + 1.5 * STAY { c.go(0.1); t += 0.1; } assert_eq!((c.at, c.back), (0., false)); }
}
