//! The installed preview panel also serves standard checkpoint activities.
use super::{
    preview::{Card, Pick},
    *,
};
use crate::missions::{activities::Place, trial::Course};

/// previewColour 2 and iconType 3 or 4 in feedbacksystempreviewscreen.lua
fn artwork(s: &mut Stage, course: Course, kind: &str, title: &str) -> bool {
    let icon = match course {
        Course::Checkpoint(_) => "2d_activity_stunt_checkpoints",
        Course::Smash(_) => "2d_activity_icon_stunt",
    };
    s.say("preview_mission_type", kind);
    s.say("preview_mission_title", title);
    s.wear("activity_preview_icon", icon)
        && s.wear("activity_preview_icon_ghost", icon)
        && s.wear("activity_preview_stripes", "2d_activity_stripes_stunt")
}
impl Hud {
    pub fn activity_card(
        &mut self,
        p: &Place,
        pick: Pick,
        key: String,
        word: impl Fn(u32) -> String,
    ) {
        let c = Card {
            id: 100000 + p.network,
            kind: p.title,
            text: word(p.description),
            icon: String::new(),
            pays: p.reward,
            warns: false,
            pick,
            yes: if pick == Pick::One { 220948 } else { 242358 },
            no: 216901,
            key,
        };
        self.preview(Some(c), pick != Pick::One);
        if let Some(s) = &mut self.stage {
            artwork(s, p.course, &word(245246), &word(p.title));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_course_has_its_own_image() {
        let Ok(game) = crate::data::need_game() else {
            return;
        };
        let mut s =
            Stage::new(scenes::Page::read(&game, "SinglePlayer", "Master", "Master").unwrap());
        for c in [Course::Checkpoint(1), Course::Smash(1)] {
            assert!(artwork(&mut s, c, "activity", "test"));
        }
    }
}
