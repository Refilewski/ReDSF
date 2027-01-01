//! The panel of a dare, its question after a loss and the screen of its end: the game's own scenes on the page "Master".
//! Which scene, text, picture and colour belongs to what is written in the expressions of that page (the slots of the types 15, 12 and 1, iPrompt_Primary_Display, iActivity_Complete) and in feedbacksystemfunctions.lua.
use super::*;
/// Names of the page's scenes: the task, the bar, how far the bar is, the clock, its flashing, the question, the end and how it goes away
const TASK: &str = "mission_panel_1_dare_description"; const BAR: [&str; 2] = ["mission_panel_2_damage_bar", "mission_panel_2_damage_bar_animation"]; const CLOCK: [&str; 2] = ["mission_panel_3_timer", "mission_panel_3_timer_flash"];
/// The reward that runs down during a chase: type 14 of slot 1 (updateFelonyReward)
const ESCAPE: &str = "mission_panel_1_escape";
/// What the game says in a chase (felony_getaway.lua): at its start, getting away in, caught in, too far from the car, over in
pub const CHASE: [u32; 5] = [242126, 231167, 231169, 245232, 245235];
const ASK: &str = "prompt_primary_entrance"; const END: [&str; 2] = ["activity_complete", "activity_complete_outro"];
/// "PROGRESS", OBJECTIVE and HINT beside the key
const PROGRESS: u32 = 245954; pub const LABELS: [u32; 2] = [235713, 236645];
/// What is asked after a loss; %S is the key
const RETRY: u32 = 245955;
/// Texts the page does not have on an object of its own
pub const TEXTS: [u32; 7] = [PROGRESS, RETRY, 245807, 245808, 245809, LABELS[0], LABELS[1]];
/// Activity_FontColourList for all kinds but Tanner's
pub(super) const BLUE: [f64; 3] = [0., 0.694, 1.];

/// What the panel shows. asks: the key beside the question; says: a hint in the same place, such as which car it takes
#[derive(Clone, Default, Debug, PartialEq)] pub struct Task { pub text: String, pub percent: f64, pub left: Option<f64>, pub limit: Option<f64>, pub counts: bool, pub asks: Option<String>, pub says: Option<String>, /* the police are after him: what an escape pays now */ pub pays: Option<u32> }
/// What was won: speed, stunt or control; the picture it has; willpower
#[derive(Clone, Debug, PartialEq)] pub struct Won { pub kind: String, pub icon: String, pub pays: u32 }
#[derive(Default)] pub struct Panel { /* how far the text has run, in units of the screen */ run: f64, won: Option<Won>, /* the end is shown */ shown: bool }

/// Minutes, seconds and hundredths as formatTime writes them
fn clock(t: f64) -> [String; 3] { let t = t.max(0.); [(t / 60.).floor(), (t % 60.).floor(), (100. * (t - t.floor())).round().min(99.)].map(|n| format!("{n:02.0}")) }
/// As setWillpowerComma writes it
pub(super) fn comma(n: u32) -> String { if n < 1000 { n.to_string() } else { format!("{},{:03}", comma(n / 1000), n % 1000) } }
/// Dare_IconList: the picture of a kind
pub(super) fn picture(icon: &str) -> &'static str { match icon { "dareStunt" => "2d_activity_stunt_dare", "dareAction" => "2d_activity_icon_action", _ => "2d_activity_icon_speed_dare" } }
/// From here on the clock flashes: the last number of missionTimes.Dare10, Dare30 and Dare40
pub fn hurry(limit: f64) -> f64 { if limit <= 10. { 3. } else if limit <= 30. { 5. } else { 10. } }
/// Where a text stands in its box after running so far: out to the left, then in from the right (0x71FBB0). wide: the text, room: the box
fn along(run: f64, wide: f64, room: f64) -> f64 { let text = wide + 10.; if text <= room || run <= 0. { 5. } else if run <= text { 5. - run } else { 5. + room - (run - text) } }

impl Panel {
    fn step(&mut self, s: &mut Stage, task: Option<&Task>, dt: f64) {
        let on = task.filter(|t| t.counts);
        let show = |s: &mut Stage, name: &str, yes: bool| if !yes { s.stop(name); } else if !s.plays(name) { s.play(name); };
        if on.is_some() && !s.plays(TASK) { self.run = 0.; }
        show(s, TASK, on.is_some()); show(s, BAR[0], on.is_some());
        if let Some(t) = on {
            s.say("dare_panel_description", &t.text);
            if let Some(([wide, tall], [room, high], lean)) = s.boxed("dare_panel_description", "dare_description_textbox") {
                // one unit in every frame of the page; it starts again at once (0x71E900)
                if wide + 10. > room { self.run = if self.run > wide + 10. + room { 0. } else { self.run + 60. * dt }; } else { self.run = 0.; }
                let x = along(self.run, wide, room); let low = if lean.sin() > 0. { high - 5. - tall } else { 5. }; s.give("dare_panel_description", 0, x / 1280.); s.give("dare_panel_description", 1, (low - lean.tan() * (x - 5.)) / 720.);
            }
            for n in ["MP2_damage_bar_P_red", "mp_2_wp_icon", "MP2_panel_icon", "MP2_panel_icon_points", "mission_panel_2_bar_percentage", "mission_panel_2_bar_percentage_mark", "mission_panel_2_bar_number"] { s.hide(n, true); }
            s.say_text("mission_panel_2_bar_text", PROGRESS); s.say("mission_panel_2_bar_title", ""); s.set(BAR[1], clamp(t.percent, 0., 100.));
        } else { s.stop(BAR[1]); }
        let pays = task.and_then(|t| t.pays); show(s, ESCAPE, pays.is_some()); if let Some(n) = pays { s.say("mission_panel_1_escape_counter", &comma(n)); }
        let time = on.and_then(|t| t.left); show(s, CLOCK[0], time.is_some());
        show(s, CLOCK[1], time.is_some_and(|l| l > 0. && l <= hurry(on.and_then(|t| t.limit).unwrap_or(40.))));
        if let Some(l) = time {
            for n in ["mp3_timer_lb_icon", "mp3_timer_target_icon"] { s.hide(n, true); }
            for (n, t) in ["mins", "secs", "milli"].iter().zip(clock(l)) { s.say(&format!("mission_panel_3_timer_{n}"), &t); } s.say("mission_panel_3_timer_colon", ":"); s.say("mission_panel_3_timer_dot", ".");
        }
        let asks = task.and_then(|t| t.asks.as_ref()); let says = task.and_then(|t| t.says.as_ref()).filter(|t| !t.is_empty()); show(s, ASK, asks.or(says).is_some()); if let Some(t) = says { s.say("prompt_primary", t); }
        if let (Some(key), Some(t)) = (asks, s.text(RETRY)) { s.say("prompt_primary", &t.replace("%S", key)); }
        s.say_text("hint_text", LABELS[task.is_some_and(|t| t.pays.is_none()) as usize]);
    }
    /// The screen of a won dare comes, stays and goes. won: it is to be seen
    fn end(&mut self, s: &mut Stage, seen: bool) {
        let seen = seen && self.won.is_some();
        if seen && !self.shown {
            let w = self.won.as_ref().unwrap(); let (picture, text) = (picture(&w.icon), match w.kind.as_str() { "stunt" => 245808, "control" => 245809, _ => 245807 });
            s.wear("activity_preview_icon", picture); s.wear("activity_preview_icon_ghost", picture); s.wear("activity_preview_stripes", "2d_activity_stripes_speed");
            s.say_text("mission_complete_description", text); for (k, c) in BLUE.iter().enumerate() { s.give("mission_complete_description", 59 + k as u32, *c); }
            s.say("complete_plus", "+"); s.say("activity_complete_willpower", &comma(w.pays));
            s.stop(END[1]); s.play(END[0]);
        } else if !seen && self.shown { s.stop(END[0]); s.play(END[1]); self.won = None; }
        self.shown = seen;
    }
}
impl Hud {
    /// Once in every frame before `live`. seen: the scripts show the end of a won dare
    pub fn dare(&mut self, task: Option<&Task>, seen: bool, dt: f64, (w, h): (i32, i32)) {
        let Some(s) = &mut self.stage else { return }; self.task.step(s, task, dt); self.task.end(s, seen);
        let k = (w as f64 / 1280.).min(h as f64 / 720.); let (right, down) = (w as f64 / k - 1280., h as f64 / k - 720.); s.shift(ASK, [right / 2., 0.]); for n in END.into_iter().chain(super::preview::ALL) { s.shift(n, [0., down / 2.]); }
    }
    /// A dare was won: what its screen says
    pub fn won(&mut self, w: Won) { self.task.won = Some(w); }
    /// The instruments are away while the end of a dare is shown
    pub fn ends(&self) -> bool { self.task.shown || self.card.1 }
    /// Before `dare`. alone: nothing else is to be seen
    pub fn preview(&mut self, card: Option<super::preview::Card>, alone: bool) { self.card.1 = alone; if let Some(s) = &mut self.stage { super::preview::step(s, &mut self.card.0, card.as_ref()); } }
    /// Does the page have that panel; is it there now
    pub fn previews(&self) -> bool { self.stage.as_ref().is_some_and(|s| super::preview::ALL.iter().all(|n| s.has(n))) }
    pub fn previewed(&self) -> bool { self.card.0.is_some() }
    /// Does the game's own page show the panel
    pub fn tasks(&self) -> bool { self.stage.as_ref().is_some_and(|s| [TASK, BAR[0], CLOCK[0], ASK, END[0]].iter().all(|n| s.has(n))) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stage() -> Option<Stage> { Some(Stage::new(scenes::Page::read(&crate::data::need_game().ok()?, "SinglePlayer", "Master", "Master").unwrap())) }
    fn run(p: &mut Panel, s: &mut Stage, t: Option<&Task>, seconds: f64) { for _ in 0..(seconds * 60.) as u32 { p.step(s, t, 1. / 60.); s.step(1. / 60.); } }
    #[test] fn the_clock_reads_as_in_the_game() { assert_eq!([500, 1000, 1250007].map(comma), ["500", "1,000", "1,250,007"]); assert_eq!(clock(42.24), ["00", "42", "24"]); assert_eq!(clock(75.999), ["01", "15", "99"]); assert_eq!(clock(-1.), ["00", "00", "00"]); assert_eq!([8., 10., 30., 45.].map(hurry), [3., 3., 5., 10.]); }
    #[test] fn a_chase_shows_what_an_escape_pays() {
        let Some(mut s) = stage() else { return }; assert!(s.has(ESCAPE)); let all = crate::media::strings(&crate::data::need_game().unwrap(), 0).unwrap(); for t in CHASE { println!("{t} {:?}", all.get(&t)); assert!(all.contains_key(&t)); }
        let mut p = Panel::default(); let t = Task { pays: Some(987), says: Some("X".into()), ..Default::default() }; run(&mut p, &mut s, Some(&t), 1.); assert!(s.plays(ESCAPE) && s.plays(ASK) && !s.plays(TASK));
        run(&mut p, &mut s, Some(&Task { says: None, ..t }), 1.); assert!(s.plays(ESCAPE) && !s.plays(ASK), "the order goes, the reward stays"); run(&mut p, &mut s, None, 1.); assert!(!s.plays(ESCAPE));
    }
    #[test] fn a_long_text_runs_through_its_box() { assert_eq!(along(50., 100., 192.), 5.); assert_eq!(along(0., 300., 192.), 5.); assert_eq!(along(310., 300., 192.), -305.); assert_eq!(along(311., 300., 192.), 196.); assert_eq!(along(502., 300., 192.), 5.); }
    #[test] fn the_panel_comes_counts_and_goes() {
        let Some(mut s) = stage() else { return }; let mut p = Panel::default(); let mut t = Task { text: "DRIVE 800m IN 45s - NO HITS, AND SOME MORE WORDS".into(), counts: true, limit: Some(45.), ..Default::default() };
        run(&mut p, &mut s, Some(&t), 2.); assert!(s.plays(TASK) && s.plays(BAR[0]) && !s.plays(CLOCK[0]) && !s.plays(ASK)); let ([wide, _], [room, _], lean) = s.boxed("dare_panel_description", "dare_description_textbox").unwrap(); println!("leans {lean}"); assert!((room - 192.).abs() < 0.01 && wide > room && p.run > 100., "{wide} {room} {}", p.run);
        // the letters stand in their box all the way through it, and are cut off at its edges
        p.run = 0.; for i in 0..((wide + room) as usize / 20) { p.run = 20. * i as f64; run(&mut p, &mut s, Some(&t), 1. / 60.); let all = s.sheet().boxed(); let seen: Vec<_> = all.iter().filter(|c| c[0] > 0. && c[0] < 1.).collect(); println!("{:.0}: {:?} {}", p.run, all.iter().fold([9f64, -9., 9., -9.], |a, c| [a[0].min(c[0]), a[1].max(c[0]), a[2].min(c[1]), a[3].max(c[1])]), seen.len()); assert!(!all.is_empty() && seen.iter().all(|c| c[1] > -0.1 && c[1] < 1.1), "at {}", p.run); }
        t.left = Some(42.24); t.percent = 5.; run(&mut p, &mut s, Some(&t), 0.1); assert!(s.plays(CLOCK[0]) && !s.plays(CLOCK[1])); t.left = Some(9.); run(&mut p, &mut s, Some(&t), 0.1); assert!(s.plays(CLOCK[1]));
        let lost = Task { asks: Some("F".into()), counts: false, left: None, ..t.clone() }; run(&mut p, &mut s, Some(&lost), 0.1); assert!(s.plays(ASK) && !s.plays(TASK) && !s.plays(BAR[0]) && !s.plays(BAR[1]) && !s.plays(CLOCK[0]) && !s.plays(CLOCK[1]));
        run(&mut p, &mut s, None, 0.1); assert!(!s.plays(ASK));
    }
    #[test] fn the_end_has_the_picture_of_its_kind() {
        let Some(mut s) = stage() else { return }; let mut p = Panel::default(); p.end(&mut s, true); assert!(!s.plays(END[0]), "nothing was won");
        for n in ["2d_activity_stunt_dare", "2d_activity_icon_action", "2d_activity_icon_speed_dare"] { assert!(s.wear("activity_preview_icon", n), "{n}"); } assert!(!s.wear("activity_preview_icon", "no such shape"));
        p.won = Some(Won { kind: "stunt".into(), icon: "dareStunt".into(), pays: 1000 }); p.end(&mut s, true); assert!(s.plays(END[0]) && p.shown); p.end(&mut s, false); assert!(!s.plays(END[0]) && s.plays(END[1]) && !p.shown && p.won.is_none());
    }
    #[test] fn every_text_is_in_the_game() { let Some(s) = stage() else { return }; for t in TEXTS { println!("{t} {:?}", s.text(t)); assert!(s.text(t).is_some_and(|t| !t.is_empty()), "{t}"); } assert!(s.text(RETRY).unwrap().contains("%S"), "{:?}", s.text(RETRY)); assert!(s.has(TASK) && s.has(BAR[0]) && s.has(BAR[1]) && s.has(CLOCK[0]) && s.has(CLOCK[1]) && s.has(ASK) && s.has(END[0]) && s.has(END[1])); }
}
