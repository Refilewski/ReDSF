//! Bind the master page's focus prompt or Shift preview. Variable names in
//! feedbacksystempreviewscreen.lua differ from the actual names on the page.
use super::*;

impl Hud {
    /// The same scene invites to a dare: its kind, what the key does and the key. After `garage_prompt`, which takes it away
    pub fn dare_prompt(&mut self, kind: &str, look: &str, key: &str) { if let Some(s) = &mut self.stage { dare_prompt(s, kind, look, key); } }
    /// stays: the scene is wanted for a dare
    pub fn garage_prompt(&mut self, prompt: Option<(&progress::Depot, bool, bool, u32)>, stays: bool, key: &str) {
        let Some(s) = &mut self.stage else { return };
        garage_prompt(s, prompt, stays, self.card.0.is_some(), key);
    }
}

fn dare_prompt(s: &mut Stage, kind: &str, look: &str, key: &str) {
    if !s.plays("dare_prompt") { s.play("dare_prompt"); }
    s.say("Text.dare_prompt_plus", ""); s.say("Text.dare_prompt_value", kind); s.say("dare_preview_text", look); s.say("dare_prompt_button", key);
}

fn garage_prompt(s: &mut Stage, prompt: Option<(&progress::Depot, bool, bool, u32)>, stays: bool, card: bool, key: &str) {
    for name in ["dare_prompt", "activity_preview", "activity_toggle_intro", "activity_toggle_select_top"] {
        if prompt.is_some_and(|(_, shift, ..)| shift == (name != "dare_prompt")) {
            if !s.plays(name) { s.play(name); }
        } else if !(stays && name == "dare_prompt" || card && name != "dare_prompt") { s.stop(name); }
    }
    let Some((depot, shift, owned, money)) = prompt else { return };
    let title = crate::data::plain(&depot.name);
    let action = if owned { 244010 } else if money < depot.price { 246466 } else { 243856 };
    if shift {
        s.say_text("preview_mission_type", 246689);
        s.say("preview_mission_title", &title);
        s.say_text("preview_mission_description", if owned { 246472 } else { 246471 });
        s.say_text("activity_preview_reward", 246690);
        s.say("activity_preview_willpower", &progress::money(depot.price));
        s.say("activity_preview_+", "");
        for n in ["activity_preview_reward", "activity_preview_willpower"] { s.hide(n, owned); }
        for n in ["activity_toggle_text_top_black", "activity_toggle_text_top_white"] { s.say_text(n, action); }
        preview::buttons(s, preview::Pick::One, false);
        s.say("activity_toggle_button_top", key);
    } else {
        s.say("Text.dare_prompt_plus", "");
        s.say("Text.dare_prompt_value", &title);
        s.say_text("dare_preview_text", action);
        s.say("dare_prompt_button", key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garage_prompt_switches_scenes_without_leaving_the_old_one() {
        let Ok(game) = crate::data::need_game() else { return };
        let mut s = Stage::new(scenes::Page::read(&game, "SinglePlayer", "Master", "Master").unwrap());
        let d = progress::Depot { id: 1, name: "Test".into(), at: [0.;3], out: [1.;3], heading: 0., price: 500 };
        garage_prompt(&mut s, Some((&d, false, false, 0)), false, false, "F");
        assert!(s.plays("dare_prompt"));
        assert!(s.text(246466).is_some());
        garage_prompt(&mut s, Some((&d, true, true, 0)), false, false, "F");
        assert!(s.plays("activity_preview") && !s.plays("dare_prompt"));
        dare_prompt(&mut s, "Speed", "Look", "F"); garage_prompt(&mut s, None, true, false, "F");
        assert!(s.plays("dare_prompt") && !s.plays("activity_preview"));
        garage_prompt(&mut s, None, false, false, "F"); assert!(!s.plays("dare_prompt"));
        assert!(!s.plays("activity_preview") && !s.plays("activity_toggle_intro"));
    }
}

impl Hud {
    /// Reuse the street renderer for TakeARide's square minimap_Garage sprite.
    /// The scale still needs a capture. The pause map and this sprite never coincide.
    pub fn garage_map(&mut self, at: V3) -> Res<()> {
        if let Some(s) = &mut self.streets {
            s.paint([-304.,-304.,608.,608.], 1., at, [0.,-1.], [1800., 1350., 0.], 1500., ALLEY)?;
        }
        Ok(())
    }
    pub fn garage_texture(&self) -> Option<u32> { self.streets.as_ref()?.tex() }
}
