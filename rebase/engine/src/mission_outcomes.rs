include!("mission_collision.rs");

impl NativeMissions {
    pub fn is_dare(&self) -> bool {
        self.active.as_deref().and_then(|s| s.strip_prefix("Dare "))
            .is_some_and(|id| id.parse::<u32>().is_ok())
    }

    pub fn start_dare(&mut self, uid: u32) -> Res<()> {
        self.vm.execute(format!("native_dare_start({uid})").as_bytes(), "start dare")?;
        self.active = Some(format!("Dare {uid}"));
        Ok(())
    }

    pub fn dare_telemetry(&mut self, t: crate::missions::DareTelemetry) -> Res<()> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_dare_telemetry\0".as_ptr() as _);
            lua_pushnumber(l, t.speed as f32);
            lua_pushboolean(l, t.drift as c_int);
            lua_pushboolean(l, t.jump as c_int);
            lua_pushnumber(l, t.distance as f32);
            lua_pushnumber(l, t.overtakes as f32);
            lua_pushnumber(l, t.collision as f32);
            lua_pushnumber(l, t.offroad_wheels as f32);
            if lua_pcall(l, 7, 0, 0) != 0 { return Err(self.vm.error()); }
        }
        Ok(())
    }

    pub fn dare_status(&mut self) -> Res<Option<String>> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_dare_status\0".as_ptr() as _);
            if lua_pcall(l, 0, 1, 0) != 0 { return Err(self.vm.error()); }
            let mut len = 0;
            let ptr = lua_tolstring(l, -1, &mut len);
            let status = if ptr.is_null() { None } else {
                Some(String::from_utf8_lossy(std::slice::from_raw_parts(ptr as *const u8, len)).into_owned())
            };
            lua_settop(l, 0);
            Ok(status)
        }
    }

    /// Consume a result reported by the original mission completion callbacks.
    pub fn take_notice(&mut self) -> Res<Option<String>> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_outcomes_notice\0".as_ptr() as _);
            if lua_pcall(l, 0, 1, 0) != 0 { return Err(self.vm.error()); }
            let mut len = 0;
            let ptr = lua_tolstring(l, -1, &mut len);
            let notice = if ptr.is_null() { None } else {
                Some(String::from_utf8_lossy(std::slice::from_raw_parts(ptr as *const u8, len)).into_owned())
            };
            lua_settop(l, 0);
            Ok(notice)
        }
    }
}
