//! The dares stand in the city where the game has them; Focus beside one begins it. The rules: missions/places.rs.
//! Between the key and the start stands the preview (goals/preview.rs).
use super::*;
use dsf::{collision::Land, map::hotspot::Disc, missions::places};

impl Game {
    /// Reads the scripts while the loading screen stands (main.rs), so that nothing halts on the road (a player waited 1.3 s there, 2027-01-01), and again for another language. false: nothing stands here
    pub(crate) fn dares_here(&mut self) -> bool {
        if !self.goals.no_dares && (self.playing.dares.is_empty() || !self.in_mission() && self.playing.speaks() != dsf::lang::now()) {
            let from = std::time::Instant::now();
            if let Err(e) = self.open_dares() { self.goals.no_dares = true; dsf::log::note(&format!("the dares in the city: {e}")); }
            dsf::log!("{} dares in the city, read in {} ms", self.playing.dares.len(), from.elapsed().as_millis());
        }
        !self.playing.dares.is_empty()
    }
    /// The dare that invites: which, and what its kind is called
    pub(super) fn invited(&mut self) -> Option<(u32, u32)> {
        if !self.dares_here() || self.previews() || self.above.as_ref().is_some_and(|a| !a.shift.still()) || self.goals.departure.is_some() || self.studio.is_some() || self.fly.is_some() || self.photo.is_some() || self.above.is_none() && self.damage.total >= 1. || self.asked() || self.dare_ends() || self.garage_target().is_some() { return None; }
        let d = places::inviting(places::standing(self.playing.dares.iter().map(|d| &d.0), &self.goals.got.dares, self.dare_now()), self.above.as_ref().map_or(self.car.pos, |a| a.shift.spot))?;
        Some((d.id, places::called(&d.kind)?))
    }
    pub(super) fn dare_prompt(&mut self, dare: Option<(u32, u32)>, key: &str) {
        let Some((id, kind)) = dare else { self.goals.invited = None; return };
        if self.goals.invited.replace(id) != Some(id) { self.play(sound::NOTE[3]); }
        let word = |id: u32| self.playing.word(id); let (kind, look) = (word(kind), word(places::LOOK));
        self.hud.dare_prompt(&kind, &look, key);
    }
    pub fn focus_dare(&mut self) -> bool {
        let Some((id, _)) = self.invited() else { return false };
        self.goals.card = None; self.goals.held = None;
        if self.above.is_some() { self.play(sound::SELECT); }
        if self.hud.previews() { self.preview(id); } else if let Err(e) = self.start_dare(id) { self.toast = (e, 4.); }
        true
    }
    pub fn dare_lights(&self, (eye, at, fov): (V3, V3, f64), depth: Option<u32>) {
        if self.waits() || self.in_event() || self.local.is_some() { return; }
        let all = places::shown(places::standing(self.playing.dares.iter().map(|d| &d.0), &self.goals.got.dares, self.dare_now()), eye, sub(at, eye));
        let under = all.iter().filter(|s| s.gadget == places::COLUMN).map(|s| Disc::dare(s.at)).chain(self.playing.discs(eye)).collect::<Vec<_>>();
        let (w, h) = self.screen.desk();
        let cam = tilted(eye, at, fov.to_radians(), w as f64 / h as f64, dsf::render::NEAR, if self.eyes.is_some() { 0. } else { self.screen.roll });
        self.hud.discs(&under, &cam, depth, &|x, z, top| self.world.ground(x, z, top).map(|g| g.h));
        self.hud.dare_signs(&self.media, &all, &cam, depth);
    }
}
