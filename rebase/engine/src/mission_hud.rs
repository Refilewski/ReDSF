impl NativeMissions {
    /// Text identifiers and numeric substitutions requested by the game's HUD scripts.
    pub fn hud_prompts(&mut self) -> Res<Vec<(String, Option<f64>)>> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"mission_hud_prompts\0".as_ptr() as _);
            if lua_pcall(l, 0, 1, 0) != 0 { return Err(self.vm.error()); }
            let mut prompts = Vec::new();
            for i in 1..=lua_objlen(l, -1) {
                lua_rawgeti(l, -1, i as c_int);
                lua_rawgeti(l, -1, 1);
                let mut len = 0;
                let ptr = lua_tolstring(l, -1, &mut len);
                let text = if ptr.is_null() { String::new() } else {
                    String::from_utf8_lossy(std::slice::from_raw_parts(ptr as *const u8, len)).into_owned()
                };
                lua_settop(l, -2);
                lua_rawgeti(l, -1, 2);
                let value = (lua_type(l, -1) == 3).then(|| lua_tonumber(l, -1) as f64);
                lua_settop(l, -3);
                if !text.is_empty() { prompts.push((text, value)); }
            }
            lua_settop(l, 0);
            Ok(prompts)
        }
    }

    /// Resolve the active HUD text from the installed game's language files.
    pub fn hud_text(&mut self) -> Res<Option<String>> {
        let prompts = self.hud_prompts()?;
        if prompts.is_empty() { return Ok(None); }
        static GAME: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
        static WORDS: std::sync::Mutex<Option<(usize, HashMap<u32, String>)>> = std::sync::Mutex::new(None);
        let game = GAME.get_or_init(|| crate::data::need_game().ok());
        let lang = crate::lang::now();
        let mut words = WORDS.lock().unwrap();
        if words.as_ref().is_none_or(|(l, _)| *l != lang) {
            let map = game.as_ref().and_then(|p| crate::media::strings(p, lang).ok()).unwrap_or_default();
            *words = Some((lang, map));
        }
        let map = &words.as_ref().unwrap().1;
        let mut lines = Vec::new();
        for (text, value) in prompts {
            let mut text = text.strip_prefix("ID:").and_then(|s| s.parse::<u32>().ok())
                .and_then(|id| map.get(&id)).cloned().unwrap_or(text);
            if let Some(value) = value {
                let value = if value.fract() == 0. { format!("{value:.0}") } else { value.to_string() };
                for hole in ["%s", "%d", "%i", "{#}", "{}"] {
                    if text.contains(hole) {
                        text = text.replacen(hole, &value, 1);
                        break;
                    }
                }
            }
            if !text.is_empty() && !lines.contains(&text) { lines.push(text); }
        }
        Ok((!lines.is_empty()).then(|| lines.join(" ")))
    }
}

#[cfg(test)]
mod hud_tests {
    use super::*;

    #[test]
    fn original_tutorial_shows_a_prompt() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut missions = NativeMissions::new(Path::new(&game)).unwrap();
        missions.start("Tutorial Mission 01 Boost").unwrap();
        let (pos, heading, _) = missions.spawn().unwrap().unwrap();
        let mut found = false;
        for _ in 0..1200 {
            missions.step(1. / 120., pos, heading, 0., 0.).unwrap();
            if !missions.hud_prompts().unwrap().is_empty() {
                found = true;
                break;
            }
        }
        assert!(found, "tutorial did not publish its HUD prompt");
    }
}
