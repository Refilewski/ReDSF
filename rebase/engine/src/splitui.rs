//! The game's own panels of split screen: one page for the whole window (GUI_SplitScreen, `Online`), blue for the first
//! driver on the left, orange for the second on the right. Which scene runs when, and what its frame means, was read in
//! feedbacksystemsplitscreensupport.lua, countdownstate.lua, ssresultscreen.lua and the two result screens (2027-01-02).
//! Nothing here knows the engine or the card: `step` is told what is going on, `half` gives what one driver sees.
use crate::{pack::Res, scenes::{Book, Form, Sheet, Stage}};
use std::path::Path;

const PACKAGE: &str = "SplitScreen";
/// Frames of the countdown: GO comes at 180, the bars when it has run out
const COUNTDOWN: f64 = 242.5;
/// The name of the winner comes when the cup has been seen so long (frames)
const WINNER: f64 = 100.;
/// Seconds from the end of a round to the page with the medals, or to the next round
pub const RESULT: f64 = 5.;
/// Seconds in which a bar of the last page fills
const FILLS: f64 = 2.;
/// A text of the game at one of its drivers stays so long
pub const PROMPT: f64 = 3.5;
const MPH: [&str; 2] = ["Msh.2d_car_mph.gck", "Msh.2d_car_mph.gck (2)"];
/// What stands at the lower edge, also when the window is higher than 16:9
const LOW: [&str; 5] = ["speedo_display", "cardamage_display", "cardamage_anim", "ability_display", "ability_anim"];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Bars {
    #[default]
    None,
    /// Each his own, 0 to 100; first: who leads
    Versus { score: [f64; 2], first: usize },
    /// Both the same, with the number of the stage
    Together { score: f64, level: usize },
}

#[derive(Clone, Default, Debug)]
pub struct End {
    /// None: a draw, or both together
    pub who: Option<usize>,
    /// Seconds since it ended
    pub t: f64,
    pub title: String,
    pub line: String,
    /// In the middle instead of a winner
    pub draw: String,
    /// What comes next, and the words before its seconds
    pub number: String,
    pub next: String,
    pub last: bool,
    /// For the last page: 0 to 100 of each, where bronze, silver and gold lie, and what the keys do
    pub score: [f64; 2],
    pub medals: [f64; 3],
    pub keys: String,
    /// Both together: the number in the disc, and the title of the last page
    pub team: Option<(usize, String)>,
}

#[derive(Clone, Default, Debug)]
pub struct Show {
    /// Seconds since GO, before it negative. None: free driving
    pub clock: Option<f64>,
    /// In the unit that is shown
    pub speed: [f64; 2],
    pub mph: bool,
    /// What is left of the cars, and of the bar of the boost, 0 to 1
    pub whole: [f64; 2],
    pub fuel: [f64; 2],
    pub words: [Option<String>; 2],
    pub bars: Bars,
    /// Rounds won
    pub rounds: Option<[usize; 2]>,
    pub end: Option<End>,
    /// WINS, 1st, 2nd
    pub names: [String; 3],
    /// Each driver has a display of his own, with the instruments of a single player
    pub apart: bool,
}

/// What is heard with it
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ring { Leads, Medal, Count(bool) }

pub struct Panels {
    hud: Stage,
    menus: Book,
    /// The page has only MPH; km/h is a single player's
    units: [Option<Form>; 2],
    over: Option<(usize, Stage)>,
    was: Show,
    medals: [usize; 2],
    sheet: Sheet,
}

fn of(k: usize, what: &str) -> String { format!("ss_p{}_{what}", k + 1) }
fn team(k: usize, what: &str) -> String { format!("ss_coop_p{}_{what}", k + 1) }
/// A scene runs, or it does not
fn on(s: &mut Stage, scene: &str, yes: bool) {
    if yes != s.plays(scene) { if yes { s.play(scene); } else { s.stop(scene); } }
}
fn frame(s: &mut Stage, scene: &str, f: Option<f64>) { match f { Some(f) => s.set(scene, f), None => s.stop(scene) } }

/// A text of the game with a number in it
pub fn with(text: &str, n: usize) -> String {
    let n = n.to_string();
    ["%d", "%i", "%s", "%u"].iter().find(|k| text.contains(**k)).map_or_else(|| text.into(), |k| text.replacen(k, &n, 1))
}

impl Panels {
    pub fn read(game: &Path) -> Res<Panels> {
        let mut hud = Stage::new(Book::open(game, PACKAGE, "Splitscreen")?.page("Online")?);
        hud.play("Main");
        let own = Stage::new(Book::open(game, "SinglePlayer", "Master")?.page("Master")?);
        let units = [own.form("2d_car_kmh"), hud.form(MPH[0])];
        Ok(Panels { hud, units, menus: Book::open(game, PACKAGE, "SplitscreenMenus")?, over: None, was: Show { mph: true, ..Show::default() }, medals: [0; 2], sheet: Sheet::default() })
    }
    pub fn speak(&mut self, all: &std::collections::HashMap<u32, String>) { self.hud.speak(all); self.over = None; }

    pub fn step(&mut self, s: Show, dt: f64) -> Vec<Ring> {
        let mut rings = vec![];
        let h = &mut self.hud;
        h.step(dt);
        if let Some(f) = &self.units[s.mph as usize] { if s.mph != self.was.mph { for o in MPH { h.reform(o, f); } } }
        // the instruments go when the result comes
        let drives = s.end.is_none();
        for k in 0..2 {
            let here = drives && !s.apart;
            on(h, &of(k, "speedo_display"), here);
            on(h, &of(k, "cardamage_display"), here);
            on(h, &of(k, "ability_display"), here);
            frame(h, &of(k, "cardamage_anim"), here.then_some(100. * s.whole[k].clamp(0., 1.)));
            frame(h, &of(k, "ability_anim"), here.then_some(100. * s.fuel[k].clamp(0., 1.)));
            h.say(["Text.speedometer_number", "Text.speedometer_number_p2"][k], &format!("{}", (s.speed[k] + 0.5).floor().clamp(0., 999.)));
            on(h, &of(k, "instruct"), here && s.words[k].is_some());
            if let Some(t) = &s.words[k] { h.say(&format!("Text.{}", of(k, "instruct")), &t.to_uppercase()); }
        }
        let count = s.clock.map(|t| (t + crate::race::COUNTDOWN) * 60.).filter(|f| drives && (0. ..COUNTDOWN).contains(f));
        frame(h, "ss_racemode_countdown", count);
        let bars = if drives && s.clock.is_some() && count.is_none() { s.bars } else { Bars::None };
        let (mut versus, mut together) = (None, None);
        match bars { Bars::Versus { score, first } => versus = Some((score, first)), Bars::Together { score, level } => together = Some((score, level)), Bars::None => {} }
        for k in 0..2 {
            on(h, &of(k, "progress_display"), versus.is_some());
            for n in ["progress_anim", "position_indicator_anim"] { frame(h, &of(k, n), versus.map(|v| v.0[k].clamp(0., 100.))); }
            if let Some((_, first)) = versus { h.say(&of(k, "comp_progress_counter"), &s.names[1 + (first != k) as usize]); }
            on(h, &team(k, "progress_display"), together.is_some());
            for n in ["progress_anim", "progress_counter"] { frame(h, &team(k, n), together.map(|t| t.0.clamp(0., 100.))); }
            if let Some((_, level)) = together { h.say(&team(k, "progress_counter"), &level.to_string()); }
            on(h, &of(k, "rounds_display"), versus.is_some() && s.rounds.is_some());
            for n in 1..=3 { on(h, &of(k, &format!("round_{n}")), versus.is_some() && s.rounds.is_some_and(|r| r[k] >= n)); }
        }
        match (self.was.bars, bars) {
            (Bars::Versus { first: a, .. }, Bars::Versus { first: b, .. }) if a != b => { for k in 0..2 { h.play(&of(k, "position_flare")); } rings.push(Ring::Leads); }
            (Bars::Together { level: a, .. }, Bars::Together { level: b, .. }) if b > a => for k in 0..2 { h.play(&team(k, "progress_level_up")); },
            _ => {}
        }
        if bars == Bars::None { for k in 0..2 { h.stop(&of(k, "position_flare")); h.stop(&team(k, "progress_level_up")); } }
        self.ends(&s, dt, &mut rings);
        self.was = Show { bars, ..s };
        rings
    }

    fn ends(&mut self, s: &Show, dt: f64, rings: &mut Vec<Ring>) {
        let (h, e) = (&mut self.hud, s.end.as_ref());
        on(h, "ss_sprintGP_win", e.is_some());
        if let Some(e) = e {
            h.stop("ss_sprintGP_win_out");
            let left = (RESULT - e.t).ceil().max(0.);
            if self.was.end.as_ref().is_some_and(|w| (RESULT - w.t).ceil().max(0.) != left) && left > 0. { rings.push(Ring::Count(true)); }
            h.say("Text.ss_sprint_you_win", &e.title);
            h.say("Text.ss_sprint_win_description", &e.line);
            h.say("Text.ss_sprint_number", &e.number);
            h.say("Text.ss_sprint_countdown", &e.next);
            h.say("Text.ss_sprint_countdown_timer", &if left > 0. { format!("{left}") } else { String::new() });
            h.say("Text.ss_p1_p2_draw", &e.draw);
            for n in ["Text.ss_p2_win", "Text.ss_p2_win (2)"] { h.say(n, &s.names[0]); }
        } else if self.was.end.is_some() { h.play("ss_sprintGP_win_out"); }
        let named = e.filter(|e| e.t * 60. >= WINNER);
        for k in 0..2 { on(h, &of(k, "win_anim"), named.is_some_and(|e| e.who == Some(k))); }
        on(h, "ss_match_draw_anim", named.is_some_and(|e| e.who.is_none()));
        // the page with the medals
        let Some(e) = e.filter(|e| e.last && e.t >= RESULT) else { self.over = None; return };
        let which = if e.team.is_some() { 2 } else { e.who.unwrap_or(0) };
        if self.over.as_ref().is_none_or(|o| o.0 != which) {
            let page = ["SS_06_end_stat_tanner_win", "SS_07_end_stat_jericho_win", "SS_20_menu_cooperative_results"][which];
            let Ok(page) = self.menus.page(page) else { return };
            let mut o = Stage::new(page);
            o.play("Main");
            o.play("menu_in");
            o.hide("Text.ButtonACross", true);
            for (m, at) in ["bronze", "silver", "gold"].iter().zip(e.medals) { o.set(&format!("{}_{m}_position", ["ss_06", "ss_07", "ss_20"][which]), at); }
            self.medals = [0; 2];
            self.over = Some((which, o));
        }
        let Some((_, o)) = &mut self.over else { return };
        o.step(dt);
        let now = ((e.t - RESULT) / FILLS).clamp(0., 1.);
        for (k, full) in e.score.iter().enumerate().take(if e.team.is_some() { 1 } else { 2 }) {
            let much = full.clamp(0., 100.) * now;
            let bar: &[&str] = match (which, k) { (0, 0) => &["ss_06_tanner_anim"], (0, _) => &["ss_06_jericho_anim"], (1, 0) => &["ss_07_tanner_lose_anim"], (1, _) => &["ss_07_jericho_win_anim"], _ => &["ss_team_win_bar_anim", "ss_team_level_bar_anim"] };
            for n in bar { o.set(n, much); }
            while self.medals[k] < 3 && much > 0. && much + 1e-9 >= e.medals[self.medals[k]] {
                let m = ["bronze", "silver", "gold"][self.medals[k]];
                o.play(&if which == 2 { format!("ss_20_{m}_flare") } else { format!("ss_0{}_{}_{m}_flare", 6 + which, ["tanner", "jericho"][k]) });
                self.medals[k] += 1;
                rings.push(Ring::Medal);
            }
        }
        match &e.team {
            Some((level, title)) => { o.say("SS_20_team_level_counter", &level.to_string()); o.say("SS_20_coop_results_title", title); o.say("SS_20_coop_results_line_1", &e.keys); }
            None => o.say(["SS_06_end_stat_tanner_win_prompt", "SS_07_end_stat_jericho_win_prompt"][which], &e.keys),
        }
    }

    /// How many pixels one of the page's 1280 by 720 is
    pub fn unit((w, h): (i32, i32)) -> f64 { (w as f64 / 1280.).min(h as f64 / 720.) }
    /// From the window's left edge in its pixels to the first driver's or the second one's side of the page
    pub fn start(window: (i32, i32), from: i32) -> f64 { let k = Self::unit(window); (window.0 as f64 / k - 1280.) / 2. - from as f64 / k }
    /// What is seen in the part of the window that begins `from` pixels from its left edge
    pub fn half(&mut self, window: (i32, i32), from: i32) -> (&mut Stage, &Sheet) {
        let (x, tall) = (Self::start(window, from), window.1 as f64 / Self::unit(window) - 720.);
        let over = self.over.is_some();
        let s = self.over.as_mut().map_or(&mut self.hud, |o| &mut o.1);
        s.shift_all([x, tall / 2.]);
        if !over { for k in 0..2 { for n in LOW { s.shift(&of(k, n), [x, tall]); } } }
        self.sheet = s.sheet();
        (s, &self.sheet)
    }
    /// What `half` gave last
    pub fn seen(&self) -> (&Stage, &Sheet) { (self.over.as_ref().map_or(&self.hud, |o| &o.1), &self.sheet) }
    pub fn plays(&self, scene: &str) -> bool { self.hud.plays(scene) || self.over.as_ref().is_some_and(|o| o.1.plays(scene)) }
    pub fn medals(&self) -> bool { self.over.is_some() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn panels() -> Option<Panels> { Panels::read(&crate::data::need_game().ok()?).ok() }
    fn show(clock: f64, bars: Bars) -> Show { Show { clock: Some(clock), bars, whole: [1.; 2], names: ["WINS", "1st", "2nd"].map(String::from), ..Show::default() } }
    /// Every scene and every object that is named here is in the page of the player's game: a wrong name would be silent
    #[test]
    fn the_page_has_what_is_asked_of_it() {
        let Ok(game) = crate::data::need_game() else { return };
        assert!(Panels::read(&game).unwrap().units.iter().all(|u| u.is_some()));
        let g = Stage::new(Book::open(&game, PACKAGE, "Splitscreen").unwrap().page("Online").unwrap());
        for k in 0..2 {
            for n in LOW.iter().chain(&["instruct", "progress_display", "progress_anim", "position_indicator_anim", "position_flare", "rounds_display", "round_1", "round_2", "round_3", "win_anim"]) { assert!(g.has(&of(k, n)), "{n}"); }
            for n in ["progress_display", "progress_anim", "progress_counter", "progress_level_up"] { assert!(g.has(&team(k, n)), "{n}"); }
            for n in [of(k, "comp_progress_counter"), format!("Text.{}", of(k, "instruct"))] { assert!(g.knows(&n), "{n}"); }
            assert!(g.knows(&team(k, "progress_counter")) && g.form(MPH[k]).is_some());
        }
        for n in ["ss_racemode_countdown", "ss_sprintGP_win", "ss_sprintGP_win_out", "ss_match_draw_anim"] { assert!(g.has(n), "{n}"); }
        for n in ["speedometer_number", "speedometer_number_p2", "ss_sprint_you_win", "ss_sprint_win_description", "ss_sprint_number", "ss_sprint_countdown", "ss_sprint_countdown_timer", "ss_p1_p2_draw", "ss_p2_win", "ss_p2_win (2)"].map(|n| format!("Text.{n}")) { assert!(g.knows(&n), "{n}"); }
    }
    #[test]
    fn the_bars_come_after_the_countdown() {
        let Some(mut p) = panels() else { return };
        let bars = Bars::Versus { score: [20., 40.], first: 1 };
        p.step(show(-1., bars), 0.1);
        assert!(p.plays("ss_racemode_countdown") && !p.plays("ss_p1_progress_display"));
        assert!(p.step(show(2., bars), 0.1).is_empty());
        assert!(!p.plays("ss_racemode_countdown") && p.plays("ss_p1_progress_display") && p.plays("ss_p2_position_indicator_anim") && !p.plays("ss_p1_rounds_display"));
        assert_eq!(p.step(show(2.1, Bars::Versus { score: [50., 40.], first: 0 }), 0.1), [Ring::Leads]);
        p.step(Show { rounds: Some([2, 1]), ..show(2.2, bars) }, 0.1);
        assert!(p.plays("ss_p1_round_2") && !p.plays("ss_p1_round_3") && p.plays("ss_p2_round_1") && !p.plays("ss_p2_round_2"));
        p.step(show(2.3, Bars::Together { score: 10., level: 2 }), 0.1);
        assert!(!p.plays("ss_p1_progress_display") && p.plays("ss_coop_p2_progress_display"));
        p.step(Show::default(), 0.1);
        assert!(!p.plays("ss_coop_p2_progress_display") && p.plays("ss_p1_speedo_display"));
    }
    #[test]
    fn the_winner_and_then_the_medals() {
        let Some(mut p) = panels() else { return };
        let end = |t, last| Show { end: Some(End { who: Some(1), t, last, score: [50., 100.], medals: [60., 75., 90.], ..End::default() }), ..show(60., Bars::None) };
        p.step(end(0.5, false), 0.1);
        assert!(p.plays("ss_sprintGP_win") && !p.plays("ss_p2_win_anim") && !p.plays("ss_p1_speedo_display"));
        p.step(end(2., false), 0.1);
        assert!(p.plays("ss_p2_win_anim") && !p.plays("ss_p1_win_anim"));
        p.step(end(6., false), 0.1);
        assert!(!p.medals(), "another round follows");
        p.step(end(6., true), 0.1);
        assert!(p.medals());
        let rings = p.step(end(8., true), 0.1);
        assert_eq!(rings.iter().filter(|r| **r == Ring::Medal).count(), 3, "gold for one, nothing for the other");
        assert!(p.plays("ss_07_jericho_gold_flare") && !p.plays("ss_07_tanner_bronze_flare"));
        p.step(show(-3., Bars::None), 0.1);
        assert!(!p.medals() && !p.plays("ss_p2_win_anim"));
    }
    /// Both halves together are the page: the same picture, only moved
    #[test]
    fn the_halves_meet() {
        assert_eq!(Panels::start((1280, 720), 0), 0.);
        assert_eq!(Panels::start((1920, 1080), 960), -640.);
        // wider than 16:9: the page stays in the middle
        assert_eq!(Panels::start((2560, 1080), 0), (2560. / 1.5 - 1280.) / 2.);
        let Some(mut p) = panels() else { return };
        p.hud.watch("Text.speedometer_number");
        for _ in 0..2 { p.step(Show { speed: [88.; 2], ..Show::default() }, 1.); }
        let mut at = |from| { let (s, t) = p.half((1280, 720), from); s.place_of(t, "Text.speedometer_number").unwrap()[0] };
        assert!((at(0) - at(640) - 640.).abs() < 0.01);
    }
    #[test]
    fn a_number_in_a_text() { assert_eq!(with("ROUND %d WON", 3), "ROUND 3 WON"); assert_eq!(with("WON", 3), "WON"); }
}
