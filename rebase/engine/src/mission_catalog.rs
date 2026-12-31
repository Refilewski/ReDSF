impl NativeMissions {
    /// Read the installed game's catalog without shipping extracted card data.
    pub fn catalog_names(&mut self) -> Res<(Vec<String>, Vec<(u32, u32)>)> {
        self.vm.execute(br#"
            native_mission_boot()
            missionCatalogNames = native_mission_names()
            missionCatalogDares = {}
            for uid, dare in pairs(daresByUID or {}) do
                local text = type(dare.objective) == 'string' and dare.objective:match('^ID:(%d+)')
                if type(uid) == 'number' then
                    missionCatalogDares[#missionCatalogDares+1] = {uid, tonumber(text) or 0}
                end
            end
        "#, "mission catalog")?;
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"missionCatalogNames\0".as_ptr() as _);
            let mut names = Vec::with_capacity(lua_objlen(l, -1));
            for i in 1..=lua_objlen(l, -1) {
                lua_rawgeti(l, -1, i as c_int);
                let mut len = 0;
                let p = lua_tolstring(l, -1, &mut len);
                if !p.is_null() {
                    names.push(String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned());
                }
                lua_settop(l, -2);
            }
            lua_settop(l, 0);
            lua_getfield(l, -10002, b"missionCatalogDares\0".as_ptr() as _);
            let mut dares = Vec::with_capacity(lua_objlen(l, -1));
            for i in 1..=lua_objlen(l, -1) {
                lua_rawgeti(l, -1, i as c_int);
                lua_rawgeti(l, -1, 1);
                let uid = lua_tonumber(l, -1) as u32;
                lua_settop(l, -2);
                lua_rawgeti(l, -1, 2);
                let text = lua_tonumber(l, -1) as u32;
                lua_settop(l, -3);
                dares.push((uid, text));
            }
            lua_settop(l, 0);
            dares.sort_unstable();
            dares.dedup_by_key(|d| d.0);
            Ok((names, dares))
        }
    }
}

#[cfg(test)]
mod catalog_tests {
    use super::*;
    #[test]
    fn installed_game_catalog_is_available() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let (names, dares) = NativeMissions::new(Path::new(&game)).unwrap().catalog_names().unwrap();
        assert_eq!(names.len(), 180);
        assert_eq!(dares.len(), 80);
        assert!(dares.iter().all(|(_, text)| *text > 0));
    }
}
