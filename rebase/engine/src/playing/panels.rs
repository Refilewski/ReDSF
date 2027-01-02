//! What the game's panels of split screen are told each picture, and where they are drawn. The page is `dsf::splitui`.
use super::*;
use dsf::splitui::{self, Bars, End, Panels, Ring, Show};

/// WINS, 1st, 2nd
const NAMES: [u32; 3] = [233109, 246521, 246522];
/// "New page in", before the seconds of the last round
const AFTER: u32 = 248689;
const COUNT: u32 = dsf::wwise::hash("HUD_Online_GameStart_Timer_Countdown");
const LEADS: u32 = dsf::wwise::hash("HUD_Mis_PositionChange_Positive_OneShot");
const MEDAL: u32 = dsf::wwise::hash("HUD_Gen_Positive_Lite");

/// What is longer stays with our own writing
const LONG: usize = 90;

impl Game {
    /// The page says what would stand in our line of text
    pub fn panels_say(&self) -> bool { self.panels_on() && self.toast.0.chars().count() < LONG }
    /// Does the game's page stand for our panels now
    pub fn paneled(&self) -> bool { self.split_visible() && self.local.as_ref().is_some_and(|l| l.panels.is_some()) }
    fn halves(&self) -> bool { self.paneled() && !self.windows() }

    /// Once a picture, before both halves are drawn. window: the whole one
    pub fn panels_step(&mut self, window: (i32, i32), dt: f64) {
        let Some(mut p) = self.local.as_mut().and_then(|l| l.panels.take()) else { return };
        let apart = self.windows();
        let show = self.panels_show(apart);
        for r in p.step(show, dt) {
            let id = match r { Ring::Leads => LEADS, Ring::Medal => MEDAL, Ring::Count(_) => COUNT };
            if let Some(s) = &self.sound { s.ui(id); }
        }
        if let Some(l) = &mut self.local {
            l.window = window;
            l.panels = Some(p);
            self.hud.halved((!apart).then_some((window, 0, false)));
            l.views.hud.halved((!apart).then_some((window, window.0 / 2, true)));
        }
    }

    fn panels_show(&self, apart: bool) -> Show {
        let Some(l) = &self.local else { return Show::default() };
        let d = &l.driver;
        let mph = self.hud.mph;
        let speed = [&self.car, &d.car].map(|c| c.shown().abs() * if mph { 1. / 1.609344 } else { 1. });
        let words = [&self.toast, &d.toast].map(|t| (t.1 > 0. && t.0.chars().count() < LONG).then(|| t.0.clone()));
        let (bars, rounds, clock) = self.panels_score();
        Show {
            clock, speed, mph, words, bars, rounds, apart,
            whole: [1. - self.damage.total, 1. - d.damage.total],
            fuel: [self.boost.points / self.boost.full(), d.boost.points / d.boost.full()],
            end: self.panels_end(),
            names: NAMES.map(|id| self.playing.word(id)),
        }
    }

    fn panels_score(&self) -> (Bars, Option<[usize; 2]>, Option<f64>) {
        let Some(l) = &self.local else { return Default::default() };
        let at = [self.car.pos, l.driver.car.pos];
        if let Some(c) = &self.contest {
            let r = &c.race;
            let all = r.gates.len().max(1) as f64;
            let bars = Bars::Versus { score: r.runners.map(|k| 100. * k.passed as f64 / all), first: r.first(at) };
            return (bars, (r.kind.rounds() > 1).then(|| r.runners.map(|k| k.won)), Some(r.clock));
        }
        if let Some(s) = &self.survival { return (Bars::Together { score: s.rules.score(at), level: s.rules.level + 1 }, None, Some(s.rules.clock)); }
        if let Some(t) = &self.target {
            let r = &t.rules;
            return (Bars::Versus { score: r.score.map(|s| 100. * s as f64 / dsf::target::LIMIT as f64), first: r.first() }, None, Some(r.clock));
        }
        Default::default()
    }

    /// The result, until the next round or until somebody goes on
    fn panels_end(&self) -> Option<End> {
        let word = |id| self.playing.word(id);
        let keys = || self.two_keys("Play again", "Leave").map(|(k, t)| format!("{k}: {}", dsf::lang::say(&t))).join("      ");
        if let Some(c) = &self.contest {
            let r = &c.race;
            let (who, t) = r.ended?;
            let rounds = r.kind.rounds() > 1;
            let [title, line] = r.kind.result().map(word);
            return Some(End {
                who: Some(who), t, title: splitui::with(&title, r.round), line, last: r.over(), keys: keys(),
                number: if r.over() { String::new() } else { splitui::with(&word(220240), r.round + 1) },
                next: word(if r.over() { AFTER } else { 220615 }),
                score: r.scores(), medals: if rounds { [200. / 3., 80., 90.] } else { [60., 75., 90.] },
                ..Default::default()
            });
        }
        if let Some(t) = &self.target {
            let r = &t.rules;
            let (who, t) = r.ended?;
            let [title, line] = r.mode.result().map(word);
            return Some(End { who: Some(who), t, title, line, last: true, keys: keys(), next: word(AFTER), score: r.score.map(f64::from), medals: [60., 75., 90.], ..Default::default() });
        }
        let r = &self.survival.as_ref()?.rules;
        let won = r.ended?;
        let [title, line] = if won { [245916, 247231] } else { [245918, 247228] }.map(word);
        let done = r.done();
        Some(End {
            t: r.since, title: title.clone(), line, draw: splitui::with(&word(245968), done), next: word(AFTER), last: true, keys: keys(),
            score: [10. * done as f64; 2], medals: [50., 70., 90.], team: Some((done, title)), ..Default::default()
        })
    }

    /// The side of the page that belongs to the half that is being drawn
    pub fn panels_ready(&mut self) -> Res<()> {
        if !self.paneled() { return Ok(()); }
        let (halves, second, (w, h)) = (self.halves(), self.is_second(), (self.screen.w, self.screen.h));
        let Some(l) = &mut self.local else { return Ok(()) };
        let (window, from) = if halves { (l.window, if second { l.window.0 / 2 } else { 0 }) } else { ((w, h), 0) };
        let Some(p) = &mut l.panels else { return Ok(()) };
        let (s, t) = p.half(window, from);
        s.ready(t)
    }
    pub fn panels_draw(&self) {
        if !self.paneled() { return; }
        let Some(l) = &self.local else { return };
        let size = (self.screen.w, self.screen.h);
        let window = if self.halves() { l.window } else { size };
        if let Some(p) = &l.panels { let (s, t) = p.seen(); s.draw_as(t, size.0, size.1, Panels::unit(window)); }
    }
    /// The page lies over both halves and has their instruments
    pub fn panels_on(&self) -> bool { self.halves() }
    /// A result is shown: no small map, no instruments
    pub fn panels_end_shown(&self) -> bool { self.paneled() && self.panels_end().is_some() }
}
