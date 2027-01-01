//! What the garages do to sound and picture from one frame to the next: the songs, the sounds
//! that belong to no button, and the black at the ends of the exit scene.
use super::*;
use crate::menu::GaragePage;
use dsf::sound::garage::{self as noise, Air, Songs};

/// After the exit scene picture and sound come back within a second (garagesystem.lua)
const DAWN: f64 = 1.;

pub struct Around { songs: Songs, sent: f64, prompt: Option<usize>, pub dawn: f64 }
impl Default for Around {
    fn default() -> Self { Self { songs: Songs::default(), sent: 1., prompt: None, dawn: 0. } }
}
impl Around {
    /// true once when the prompt comes up on the road; that of Shift is silent
    pub fn prompted(&mut self, now: Option<usize>) -> bool {
        let new = now.is_some() && now != self.prompt;
        self.prompt = now;
        new
    }
    fn songs(&mut self, now: Air, dt: f64) -> Option<f64> {
        let k = self.songs.step(now, dt);
        (k != self.sent).then(|| { self.sent = k; k })
    }
    pub fn arrive(&mut self) { self.dawn = DAWN; }
}

impl Game {
    pub fn play(&self, event: u32) { if let Some(s) = &self.sound { s.ui(event); } }

    /// Once a frame
    pub fn garage_air(&mut self, dt: f64) {
        let air = match (self.goals.departure.is_some(), self.goals.visit) {
            (true, _) => Air::Scene,
            (_, Some(v)) if self.menu.open => if v.buying { Air::Asked } else { Air::Inside },
            _ => Air::Free,
        };
        let songs = self.goals.air.songs(air, dt);
        let dawn = self.goals.air.dawn;
        self.goals.air.dawn = (dawn - dt).max(0.);
        let Some(s) = &self.sound else { return };
        if let Some(k) = songs { s.music(self.loud[1] * k); }
        if dawn > 0. { s.loud(self.loud[0] * (1. - self.goals.air.dawn / DAWN)); }
    }

    /// 0 to 1: how black the picture is
    pub fn garage_dark(&self) -> f64 {
        self.goals.departure.as_ref().map_or(self.goals.air.dawn / DAWN, |d| d.dark())
    }

    pub fn enter_garage(&mut self) {
        self.menu.visit(GaragePage::Inside);
        self.play(noise::ENTER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garage_prompt_sounds_once() {
        let mut a = Around::default();
        assert_eq!([None, Some(2), Some(2), None, Some(2), Some(3)].map(|n| a.prompted(n)), [false, true, false, false, true, true]);
    }
    #[test]
    fn garage_songs_are_told_only_when_they_change() {
        let mut a = Around::default();
        assert_eq!(a.songs(Air::Free, 0.1), None);
        assert!(a.songs(Air::Inside, 0.1).is_some_and(|k| k < 1. && k > 0.8));
        for _ in 0..9 { a.songs(Air::Inside, 0.1); }
        assert_eq!(a.songs(Air::Inside, 0.1), None);
        assert_eq!(a.songs(Air::Scene, 0.1), Some(0.));
        assert_eq!(a.songs(Air::Free, 0.1), Some(1.));
    }
}
