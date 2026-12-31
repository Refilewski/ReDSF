use super::*;

impl NativeMissions {
    pub fn shift_view(&mut self, level: Option<usize>, stage: u8, eye: [f64; 3], target: [f64; 3]) -> Res<()> {
        // The original game skips its locked street level when climbing.
        let level = level.and_then(|i| [1, 3, 4, 5].get(i).copied()).unwrap_or(0);
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_shift_view\0".as_ptr() as _);
            lua_pushnumber(l, level as f32);
            lua_pushnumber(l, stage as f32);
            for n in eye.into_iter().chain(target) { lua_pushnumber(l, n as f32); }
            if lua_pcall(l, 8, 0, 0) != 0 { return Err(self.vm.error()); }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_view_updates_original_goals_and_camera() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.start("Exposition pre crash chase").unwrap();
        let (pos, heading, model) = m.spawn().unwrap().expect("mission vehicle");
        let check = |m: &mut NativeMissions, code: &[u8]| {
            m.vm.execute(code, "check Shift state").unwrap();
        };
        check(&mut m, b"assert(not localPlayer.inZap)");

        m.shift_view(Some(0), 1, [10., 20., 30.], [11., 19., 31.]).unwrap();
        check(&mut m, b"assert(localPlayer.inZap and localPlayer.zapTransition and zap.getZapLevel()==1); assert(engine.impl.zapcontroller.getTargetZapLevel()==1); local p=game_camera.matrix[3]; assert(p[0]==10 and p[1]==20 and p[2]==30); local d=game_camera.matrix[2]; assert(math.abs(d[0]-1/math.sqrt(3))<0.001 and d[1]<0)");

        for (index, level) in [(1, 3), (2, 4), (3, 5)] {
            m.shift_view(Some(index), 0, [20., 30., 40.], [21., 29., 41.]).unwrap();
            check(&mut m, format!("assert(localPlayer.inZap and not localPlayer.zapTransition and zap.getZapLevel()=={level}); assert(engine.impl.zapcontroller.getZapLevel()=={level})").as_bytes());
        }
        m.shift_view(Some(3), 2, [20., 30., 40.], [21., 29., 41.]).unwrap();
        check(&mut m, b"assert(localPlayer.zapTransition and engine.impl.zapcontroller.getTargetZapLevel()==0)");
        m.shift_view(None, 0, [0.; 3], [0.; 3]).unwrap();
        check(&mut m, b"assert(not localPlayer.inZap and not localPlayer.zapTransition and zap.getZapLevel()==0)");

        // The native vehicle handoff must still work after returning to driving.
        m.shift(None, model, pos, heading, 0., 0.).unwrap();
        check(&mut m, b"assert(localPlayer.currentVehicle and not localPlayer.inZap)");
    }

}
