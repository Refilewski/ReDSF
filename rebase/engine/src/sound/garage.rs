//! What is heard at the garages. All of it lies in the bank HUD of media/WWiseDefault.pck.
//! The names were found by their hash; the last two have none yet.
use super::hash;
use crate::cutscene::Scene;

/// Into the garage: posted by 0x794540, the state that opens the page. Leaving posts
/// HUD_Garage_Exit_Play (0x7944F0), an event of that bank without any action: nothing is heard.
pub const ENTER: u32 = hash("HUD_Garage_Enter_Play");
/// garagesystem.lua, garageRepairVehicle
pub const REPAIR: u32 = hash("HUD_Garage_Vehicle_Repair");
/// The barrier of the exit: up with its motor, and down, which also ends the motor.
/// Both stand in the sound track of all twenty exit scenes.
pub const GATE: [u32; 2] = [0xEA629D9C, 0x9DA0D206];
pub const EVENTS: [u32; 4] = [ENTER, REPAIR, GATE[0], GATE[1]];

/// What the bus of the music is told. No filter: only decibels, and the seconds they take.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Air {
    Free,
    /// 0xB400F7C7, posted by music.pause (0x5445C0) because 0x7944C0 set +0xC; undone by 0xA4516BB0
    Inside,
    /// Simulation_Pause and Simulation_Resume around the question whether to buy a garage
    Asked,
    /// The songs wait while a scene plays (0x84E400, 0x84E430)
    Scene,
    /// Activity_Preview_Fade_Intro and _Outro: silent and back at once
    Preview,
    /// Dare_Complete_Fade_Intro and _Outro: silent in 0.2 s, back in 2
    Won,
}
impl Air {
    fn goal(self) -> (f64, f64) {
        match self { Air::Free => (0., 0.5), Air::Inside => (-6., 0.5), Air::Asked => (-12., 0.25), Air::Scene | Air::Preview => (f64::NEG_INFINITY, 0.), Air::Won => (-60., 0.2) }
    }
}
/// How loud the songs are now; rate: decibels a second on the way to where `air` wants them
pub struct Songs { db: f64, air: Air, rate: f64 }
impl Default for Songs { fn default() -> Self { Songs { db: 0., air: Air::Free, rate: 0. } } }
impl Songs {
    /// The share of the chosen loudness, 0 to 1. At 0 the deck stands still and goes on from there
    pub fn step(&mut self, air: Air, dt: f64) -> f64 {
        let (to, long) = match (self.air, air.goal()) { (Air::Won, (to, _)) if air == Air::Free => (to, 2.), g => g.1 };
        if air != self.air {
            // Simulation_Resume gives the loudness back at once, and after a scene it comes back with everything else
            if long == 0. || !self.db.is_finite() || self.air == Air::Asked && air == Air::Free { self.db = to; }
            self.rate = if long > 0. { (to - self.db).abs() / long } else { 0. };
            self.air = air;
        }
        if self.db != to { self.db += (to - self.db).clamp(-self.rate * dt, self.rate * dt); }
        if (self.db - to).abs() < 1e-6 { self.db = to; }
        10f64.powf(self.db / 20.)
    }
}

impl Scene {
    /// The sounds of a scene: when, and which event (track 18, channel 3: how, bank, event)
    pub fn noises(&self) -> Vec<(f64, u32)> {
        self.tracks.iter().filter(|t| t.kind == 18).flat_map(|t| t.lines[3].keys()).map(|(t, v)| (t, v[2])).collect()
    }
    /// 0 to 1: how black the picture is. Track 2 (0x829C70): 1 clears it, 0 darkens it, and the seconds that takes
    pub fn dark(&self, t: f64) -> f64 {
        let Some(track) = self.tracks.iter().find(|t| t.kind == 2) else { return 0. };
        track.lines[0].keys().filter(|(at, _)| *at <= t).last().map_or(0., |(at, v)| {
            let long = f32::from_bits(v[1]) as f64;
            let k = if long > 0. { ((t - at) / long).min(1.) } else { 1. };
            if v[0] == 0 { k } else { 1. - k }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    #[test]
    fn garage_songs_get_quieter_and_come_back() {
        let mut s = Songs::default();
        let mut run = |air, n| { let mut k = 0.; for _ in 0..n { k = s.step(air, 0.05); } k };
        let half = run(Air::Inside, 5);
        assert!((0.70..0.72).contains(&half), "{half}"); // -3 dB after a quarter of a second
        assert!((run(Air::Inside, 9) - 0.501).abs() < 0.001);
        assert!(run(Air::Free, 5) < 0.72);
        assert_eq!(run(Air::Free, 6), 1.);
        assert!((run(Air::Asked, 6) - 0.251).abs() < 0.001);
        assert_eq!(run(Air::Free, 1), 1.);
        assert_eq!(run(Air::Scene, 1), 0.);
        assert_eq!(run(Air::Free, 2), 1.);
    }

    /// Each event is in the game's bank and not silent; the barrier's second one ends the motor of the first
    #[test]
    fn garage_events_are_heard() {
        let Ok(game) = crate::data::need_game() else { assert!(std::env::var_os("DSF_GAME_DIR").is_none()); return };
        let (banks, ..) = shared(&game);
        let listen = |events: &[u32]| {
            let s = Shared::default();
            { let mut q = s.scene.lock().unwrap(); q.banks = banks.clone(); q.ui.extend(events); }
            let (mut m, mut peak, mut b) = (Mix::new(), 0, [0i16; BLOCK * 2]);
            for _ in 0..90 { m.hear(&s); m.fill(&mut b, 0., 1.); peak = peak.max(b.iter().map(|x| x.unsigned_abs()).max().unwrap()); }
            (peak, m.player.roots_of(UI))
        };
        for e in EVENTS {
            assert!(banks.iter().any(|(_, b)| b.has(e)), "no {e:08X}");
            let (peak, _) = listen(&[e]);
            println!("{e:08X} peak {peak}");
            assert!(peak > 50, "{e:08X} is silent");
        }
        let (up, both) = (listen(&GATE[..1]).1, listen(&GATE).1);
        println!("barrier: {up} sounds going up, {both} once it is told to close");
        assert!(both < up + listen(&GATE[1..]).1);
    }

    /// The twenty exits: black at first, clear in the middle, black at the end; the barrier opens before it shuts
    #[test]
    fn garage_exits_have_a_barrier_and_fades() {
        let Ok(game) = crate::data::need_game() else { assert!(std::env::var_os("DSF_GAME_DIR").is_none()); return };
        for id in 39..59 {
            let s = crate::cutscene::Scene::open(&game, &id.to_string()).unwrap();
            let n = s.noises();
            assert_eq!(n.iter().map(|n| n.1).collect::<Vec<_>>(), GATE, "scene {id}");
            assert!(0. < n[0].0 && n[0].0 < n[1].0 && n[1].0 < s.long, "scene {id}: {n:?}");
            assert_eq!((s.dark(0.1), s.dark(s.long / 2.)), (1., 0.), "scene {id}");
            assert!(s.dark(s.long - 0.01) > 0.9, "scene {id}");
        }
    }

    /// The barrier itself: it stands still until its motor is heard, is turned up when the car
    /// passes, and is on its way back when the second sound comes
    #[test]
    fn garage_barrier_moves_with_its_sound() {
        let Ok(game) = crate::data::need_game() else { assert!(std::env::var_os("DSF_GAME_DIR").is_none()); return };
        for id in 39..59 {
            let s = crate::cutscene::Scene::open(&game, &id.to_string()).unwrap();
            let gate = s.things().next().unwrap();
            let arm = |t: f64| gate.put(t).unwrap().1;
            let turned = |a: f64, b: f64| { let (a, b) = (arm(a), arm(b)); let trace: f64 = (0..3).map(|i| dot(a[i], b[i])).sum(); ((trace - 1.) / 2.).clamp(-1., 1.).acos().to_degrees() };
            let n = s.noises();
            let most = (0..=60).map(|i| turned(0., s.long * i as f64 / 60.)).fold(0., f64::max);
            println!("barrier {id}: {most:.0} degrees; at its sounds ({:.2} s, {:.2} s) {:.1} and {:.1}", n[0].0, n[1].0, turned(0., n[0].0), turned(0., n[1].0));
            assert!(most > 60., "scene {id}: {most}");
            assert!(turned(0., n[0].0) < 10., "scene {id} moves before it is heard");
            assert!(turned(0., n[1].0) > 45., "scene {id} closes before it is heard");
        }
    }
}
