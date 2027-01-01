//! Beyond the original: things that the game of 2011 does not do, as measured or read in its program, and that somebody may still want. Each is a switch of its own in the menu (Mods, "Beyond the original") and **off until the player turns it on**, so that ReDSF without them stays the game's.
//! Kept beside the program in `config/beyond.txt`, a name in every line for what is on. Pictures, plays and comparisons with the game do not read it.
use crate::data;

/// Numbers in `ALL`
pub const MOUSE: usize = 0; pub const PANEL: usize = 1; pub const SUN: usize = 2; pub const HEAVY: usize = 3; pub const SHINE: usize = 4; pub const DARK: usize = 5; pub const CROWD: usize = 6; pub const SPARKS: usize = 7; pub const DEV: usize = 8; pub const FELONY: usize = 9; pub const BLOCKS: usize = 10; pub const COPTER: usize = 11; pub const HIDDEN: usize = 12; pub const FULLER: usize = 13;
/// Name in the file and in a play, name in the menu, what it does. The first five are ideas of naymapl, from pull requests that were closed: 7, 6, 3, 3, 4; the sixth a player's wish in Discord (2026-12-30)
pub const ALL: [(&str, &str, &str); 14] = [
    ("free-mouse", "Free mouse camera", "Up and down too, and no jump. The original only turns aside"),
    ("clear-panel", "Clearer panel of film tokens", "Does not say too early that a film challenge is open"),
    ("sunny-start", "Start in the sun", "40 m down the street, out of the shadow of the houses"),
    ("heavy-things", "Things on the street slow the car", "Lamp posts and bins take some speed, in the original none"),
    ("shining-bits", "Shining sparks and splinters", "They add light. In the original they only cover"),
    ("own-lights-off", "Your own headlights off", "Your car throws no light ahead at night. In the original the game turns them on itself"),
    ("more-people", "More people", "Allows the People slider above 100%. The original caps density at 100%"),
    ("more-sparks", "More sparks in a crash", "A burst of sparks at every hard blow. In the original only scraping makes a few"),
    ("dev-menu", "Dev menu", "Right Alt: the menu that the makers of the game left in it"),
    // the first two after the mod Felony Rework (heat.rs)
    ("felony-levels", "Felony levels", "A chase has six levels: more police, and an escape pays more. They also follow who speeds past them"),
    ("roadblocks", "Police roadblocks", "Police cars across the street ahead of you. In the original only in missions"),
    ("police-helicopter", "Police helicopter", "It joins a longer chase. While it sees you, you do not get away: hide under a bridge"),
    // a player's question (2027-01-01): the three ASYM Desanne of the game's files, made for the cutscenes and hidden from the player (vehiclestats.lua, Selectable = false)
    ("hidden-cars", "Hidden cars in traffic", "The ASYM Desanne, plain and as a taxi. The original shows them only in cutscenes"),
    ("fuller-streets", "Fuller streets", "Benches, plants, bins and cafe tables on the pavements, boats, sea lions and birds on the bay"),
];
#[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Beyond([bool; ALL.len()]);
impl Beyond {
    pub fn on(&self, i: usize) -> bool { self.0[i] }
    pub fn flip(&mut self, i: usize) { self.0[i] = !self.0[i]; }
    /// The ordinary slider ends at 100%; the optional range reaches 167%.
    pub fn people_step(&self) -> usize { if self.on(CROWD) { 10 } else { 6 } }
    pub fn people_level(&self, level: f64) -> f64 { level.clamp(0., self.people_step() as f64 / 10.) }
    pub fn many(&self) -> usize { self.0.iter().filter(|b| **b).count() }
    /// Names between spaces or lines; one that is not known (from a later version) is passed over
    pub fn read(text: &str) -> Beyond { let mut b = Beyond::default(); for w in text.split_whitespace() { if let Some(i) = ALL.iter().position(|a| a.0 == w) { b.0[i] = true; } } b }
    fn text(&self) -> String { ALL.iter().zip(self.0).filter(|a| a.1).map(|a| format!("{}\n", a.0.0)).collect() }
    /// What the player has chosen; nothing without the file
    pub fn open() -> Beyond { data::own("beyond.txt").and_then(|f| std::fs::read_to_string(f).ok()).map_or(Beyond::default(), |t| Beyond::read(&t)) }
    pub fn keep(&self) { if let Some(f) = data::own("beyond.txt") { if let Err(e) = std::fs::write(f, self.text()) { crate::log!("beyond.txt cannot be written: {e}"); } } }
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn people_range_is_opt_in() {
        let mut b = Beyond::default(); assert_eq!(b.people_step(), 6); assert_eq!(b.people_level(1.), 0.6);
        b.flip(CROWD); assert_eq!(b.people_step(), 10); assert_eq!(b.people_level(1.), 1.);
        b.flip(CROWD); assert_eq!(b.people_level(0.4), 0.4); assert_eq!(b.people_level(1.), 0.6);
    }
    #[test] fn all_are_off_until_chosen() {
        assert_eq!(Beyond::default().many(), 0); assert_eq!(Beyond::read(""), Beyond::default()); assert_eq!(Beyond::read("something-later\n"), Beyond::default());
        for i in 0..ALL.len() { let mut b = Beyond::default(); b.flip(i); assert!(b.on(i) && b.many() == 1); assert_eq!(Beyond::read(&b.text()), b); b.flip(i); assert_eq!(b, Beyond::default()); }
        let all = Beyond::read(&ALL.map(|a| a.0).join("\r\n")); assert_eq!(all.many(), ALL.len()); assert_eq!(Beyond::read(&all.text()), all);
    }
}
