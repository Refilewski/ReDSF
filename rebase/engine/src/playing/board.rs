//! What the Modern instruments say about the event at hand (menu/duty.rs draws it).
use super::{events::Event, *};
use crate::menu::{Board, Duty, EndCard};
use dsf::missions::campaign::{Phase, LOOK};

/// MISSION FAILED
const FAILED: u32 = 245918;

impl Game {
    /// The key that says yes, and the one that leaves
    fn two_keys(&self, yes: &str, no: &str) -> [(String, String); 2] {
        let leaves = self.controls.pad.map_or("Esc".into(), |k| dsf::controls::icon(dsf::controls::PAD + 1, k));
        [(self.controls.accept(), yes.into()), (leaves, no.into())]
    }
    pub fn at_hand(&self) -> Duty {
        let mut d = Duty::default();
        match &self.playing.event {
            Some(Event::Campaign(c)) => match c.play.phase {
                Phase::Lost => {
                    d.end = Some(EndCard { won: false, title: self.playing.word(FAILED), text: self.playing.word(c.play.reason), pays: 0, keys: self.two_keys("Try again", "Leave the mission") })
                }
                Phase::Drive if c.play.free && c.play.prompt != 0 => {
                    // the third mission asks for a text that the game has in no language
                    let text = self.playing.word(c.play.prompt);
                    d.word = Some(if text.is_empty() { (self.controls.name(Action::LookBack), self.playing.word(LOOK)) } else { (String::new(), text) });
                }
                Phase::Drive if !c.play.free => d.word = Some((String::new(), "Automatic driving".into())),
                _ => {}
            },
            Some(Event::Checkpoint(a)) if a.preview.is_some() => {
                if !self.hud.previews() {
                    d.end = Some(EndCard { won: true, title: self.playing.word(a.place.title), text: self.playing.word(a.place.description), pays: a.place.reward, keys: self.two_keys("Start", "Leave") });
                }
            }
            Some(Event::Checkpoint(a)) => {
                let (s, title) = (a.trial.score, self.playing.word(a.place.title));
                match s.result {
                    Some(End::Won(pays)) => d.end = Some(EndCard { won: true, title, text: if s.reason == 0 { "Won".into() } else { self.playing.word(s.reason) }, pays, keys: self.two_keys("Play again", "Leave the activity") }),
                    Some(_) => d.end = Some(EndCard { won: false, title, text: if s.reason == 0 { "Lost".into() } else { self.playing.word(s.reason) }, pays: 0, keys: self.two_keys("Try again", "Leave the activity") }),
                    None => {
                        d.starts = s.locked.then_some(s.left);
                        d.board = Some(Board {
                            title,
                            left: (!s.locked).then_some(s.left),
                            count: Some((s.passed, s.total)),
                            bar: Some((s.passed as f64 / s.total.max(1) as f64, false)),
                            pays: (!s.locked).then_some(s.points),
                            ..Default::default()
                        });
                    }
                }
            }
            None => {
                let dare = self.panel();
                if let Some(line) = self.pressing() {
                    let (held, away, out) = (self.police.state()[0], self.police.state()[1], self.police.outside().1);
                    let cars = match self.police.cops.len() { 1 => "1 police car".into(), n => format!("{n} police cars") };
                    d.board = Some(Board { title: line, text: cars, bar: Some(if held > 0. { (held, true) } else { (away.max(out), false) }), pays: Some(self.police.pays()), low: dare.is_some(), ..Default::default() });
                } else if let (Some(t), false) = (dare, self.hud.tasks()) {
                    // the game's own panel could not be read
                    d.board = Some(Board { title: t.text, left: t.left, bar: Some((t.percent / 100., false)), ..Default::default() });
                }
            }
        }
        d
    }
}
