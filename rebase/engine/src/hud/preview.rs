//! The panel of a dare before it begins: the scenes "activity_preview" and "activity_toggle_*" of the page "Master". Which object belongs to what is written in the
//! expressions of that page (iActivity_Preview, iActivity_Toggle, iActivity_Toggle_Type, iActivity_Toggle_Select, iDare_Warning) and in feedbacksystempreviewscreen.lua.
use super::{*, dare::{comma, picture, BLUE}};
const PANEL: [&str; 2] = ["activity_preview", "activity_preview_outro"]; const ASK: &str = "activity_toggle_intro"; const TAKE: [&str; 2] = ["activity_toggle_select_top", "activity_toggle_select_bottom"]; const LEAVE: [&str; 2] = ["activity_toggle_deselect_top", "activity_toggle_deselect_bottom"];
pub(super) const ALL: [&str; 7] = [PANEL[0], PANEL[1], ASK, TAKE[0], TAKE[1], LEAVE[0], LEAVE[1]];
/// "DARE", "REWARD", the warning that the dare that runs is given up
const WHAT: u32 = 245244; const PAYS: u32 = 245865; const WARNS: u32 = 245866;
pub const TEXTS: [u32; 9] = [WHAT, PAYS, WARNS, 236158, 245227, 245228, 242358, 216901, 220948];

/// No buttons yet, one, two (true: the lower one is chosen), one of two was taken
#[derive(Clone, Copy, Default, PartialEq, Debug)] pub enum Pick { #[default] None, One, Two(bool), Taken(bool) }
/// kind, yes, no: numbers of the game's texts; text: what is to be done
#[derive(Clone, PartialEq, Debug)] pub struct Card { pub id: u32, pub kind: u32, pub text: String, pub icon: String, pub pays: u32, pub warns: bool, pub pick: Pick, pub yes: u32, pub no: u32, pub key: String }

/// Which of the buttons' objects are to be seen: each has a white and a black face, a black and a white text, and the key
pub(super) fn buttons(s: &mut Stage, pick: Pick, warns: bool) {
    let (two, low) = match pick { Pick::None | Pick::One => (false, false), Pick::Two(l) | Pick::Taken(l) => (true, l) };
    for (place, there, lit) in [("top", true, !low), ("bottom", two, low)] { for (n, yes) in [(format!("white_{place}"), lit), (format!("text_{place}_black"), lit), (format!("button_{place}"), lit), (format!("black_{place}"), !lit), (format!("text_{place}_white"), !lit)] { s.hide_alone(&format!("activity_toggle_{n}"), !(there && yes)); } }
    for n in ["dare_warning", "icon_dare_warning", "dare_warning_bg"] { s.hide(n, !warns); } s.hide("preview_lock", true);
}
pub(super) fn step(s: &mut Stage, was: &mut Option<(u32, Pick)>, card: Option<&Card>) {
    let Some(c) = card else { if was.take().is_some() { s.stop(PANEL[0]); s.stop(ASK); for n in LEAVE { s.stop(n); } s.play(PANEL[1]); } return };
    let old = was.filter(|w| w.0 == c.id).map(|w| w.1);
    if old.is_none() {
        s.say_text("preview_mission_type", WHAT); s.say_text("preview_mission_title", c.kind); for (k, v) in BLUE.iter().enumerate() { s.give("preview_mission_title", 59 + k as u32, *v); }
        s.say("preview_mission_description", &c.text); s.say_text("activity_preview_reward", PAYS); s.say("activity_preview_+", "+"); s.say("activity_preview_willpower", &comma(c.pays)); for n in ["activity_preview_reward", "activity_preview_willpower", "activity_preview_+"] { s.hide(n, false); }
        let p = picture(&c.icon); s.wear("activity_preview_icon", p); s.wear("activity_preview_icon_ghost", p); s.wear("activity_preview_stripes", "2d_activity_stripes_speed");
        for n in TAKE.into_iter().chain(LEAVE).chain([PANEL[1], ASK]) { s.stop(n); } s.stop(PANEL[0]); s.play(PANEL[0]);
    }
    if old != Some(c.pick) {
        for (place, t) in [("top", c.yes), ("bottom", c.no)] { for n in ["black", "white"] { s.say_text(&format!("activity_toggle_text_{place}_{n}"), t); } s.say(&format!("activity_toggle_button_{place}"), &c.key); } s.say_text("dare_warning", WARNS);
        buttons(s, c.pick, c.warns);
        match (old, c.pick) { (_, Pick::None) => {} (Some(Pick::Two(_)), Pick::Two(low)) => { let n = LEAVE[!low as usize]; s.stop(n); s.play(n); } (_, Pick::Taken(low)) => { s.stop(ASK); s.play(TAKE[low as usize]); } _ => s.play(ASK) }
    }
    *was = Some((c.id, c.pick));
}

#[cfg(test)] mod tests {
    use super::*;
    fn stage() -> Option<Stage> { Some(Stage::new(scenes::Page::read(&crate::data::need_game().ok()?, "SinglePlayer", "Master", "Master").unwrap())) }
    fn card(pick: Pick) -> Card { Card { id: 402, kind: 236158, text: "DRIVE 800m IN 45s".into(), icon: "dareSpeed".into(), pays: 1000, warns: false, pick, yes: 242358, no: 216901, key: "Enter".into() } }
    #[test] fn the_panel_asks_and_goes() {
        let Some(mut s) = stage() else { return }; let mut was = None; for n in ALL { assert!(s.has(n), "{n}"); } for t in TEXTS { assert!(s.text(t).is_some_and(|t| !t.is_empty()), "{t}"); }
        step(&mut s, &mut was, None); assert!(!s.plays(PANEL[1]), "nothing was there"); step(&mut s, &mut was, Some(&card(Pick::None))); assert!(s.plays(PANEL[0]) && !s.plays(ASK));
        step(&mut s, &mut was, Some(&card(Pick::Two(false)))); assert!(s.plays(ASK)); step(&mut s, &mut was, Some(&card(Pick::Two(true)))); assert!(s.plays(LEAVE[0]) && !s.plays(LEAVE[1]));
        step(&mut s, &mut was, Some(&card(Pick::Taken(true)))); assert!(!s.plays(ASK) && s.plays(TAKE[1])); step(&mut s, &mut was, None); assert!(!s.plays(PANEL[0]) && s.plays(PANEL[1]));
    }
    #[test] fn another_dare_has_its_own_panel() { let Some(mut s) = stage() else { return }; let mut was = None; step(&mut s, &mut was, Some(&card(Pick::One))); let mut c = card(Pick::None); c.id = 201; step(&mut s, &mut was, Some(&c)); assert!(s.plays(PANEL[0]) && !s.plays(ASK)); assert_eq!(was, Some((201, Pick::None))); }
}
