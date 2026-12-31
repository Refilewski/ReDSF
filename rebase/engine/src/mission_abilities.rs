impl NativeMissions {
    /// Consume scripted player damage and read the current damage protection.
    pub fn damage_state(&mut self) -> Res<(bool, f64, f64)> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_damage_state\0".as_ptr() as _);
            if lua_pcall(l, 0, 3, 0) != 0 { return Err(self.vm.error()); }
            let state = (lua_toboolean(l, -3) != 0, lua_tonumber(l, -2) as f64, lua_tonumber(l, -1) as f64);
            lua_settop(l, 0);
            Ok(state)
        }
    }
    /// Publish the vehicle simulation's actual ability state to mission goals.
    pub fn abilities(&mut self, boost_on: bool, ram_stage: u8, ram_charge: f64, points: f64) -> Res<()> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_abilities\0".as_ptr() as _);
            lua_pushboolean(l, boost_on as c_int);
            for n in [ram_stage as f64, ram_charge, points] { lua_pushnumber(l, n as f32); }
            if lua_pcall(l, 4, 0, 0) != 0 { return Err(self.vm.error()); }
        }
        Ok(())
    }

    pub fn abilities_allowed(&mut self) -> Res<(bool, bool)> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_ability_allowed\0".as_ptr() as _);
            if lua_pcall(l, 0, 2, 0) != 0 { return Err(self.vm.error()); }
            let allowed = (lua_toboolean(l, -2) != 0, lua_toboolean(l, -1) != 0);
            lua_settop(l, 0);
            Ok(allowed)
        }
    }
}

#[cfg(test)]
mod ability_tests {
    use super::*;

    #[test]
    fn scripted_damage_and_protection_reach_host() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.start("Tutorial Mission 01 Boost").unwrap();
        m.vm.execute(b"local v=localPlayer.currentVehicle.gameVehicle; local r=engine.impl.GameVehicleResource; r.applyDamage({gameVehicle=v,damage=0.25}); r.setOverallDamageScalar(0.5); r.setDisableAllDamage(v,true)", "script damage").unwrap();
        let (protected, delta, scale) = m.damage_state().unwrap();
        assert!(protected && (delta - 0.25).abs() < 0.001 && (scale - 0.5).abs() < 0.001);
        assert_eq!(m.damage_state().unwrap().1, 0.);
    }

    #[test]
    fn physical_ability_state_reaches_original_goals() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.start("Tutorial Mission 01 Boost").unwrap();
        assert!(m.abilities_allowed().unwrap().0);
        m.abilities(true, 0, 0., 70.).unwrap();
        m.vm.execute(b"assert(AbilityController.isAbilityActive('nitro')); assert(not AbilityController.isAbilityActive('ram'))", "boost state").unwrap();
        m.vm.execute(b"abilities.ram.registerCallback(function() ram_hit_test=true end)", "register ram goal").unwrap();
        m.abilities(false, 1, 0.5, 60.).unwrap();
        m.collision(123, 0, 62, 1200., "Front").unwrap();
        m.vm.execute(b"assert(not ram_hit_test)", "charging is not a hit").unwrap();
        m.abilities(false, 2, 1., 60.).unwrap();
        m.collision(123, 0, 62, 1200., "Front").unwrap();
        m.vm.execute(b"assert(ram_hit_test)", "throw hit").unwrap();
    }
}
