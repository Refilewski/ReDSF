use super::*;

#[path = "mission_shift_view.rs"]
mod shift_view;

extern "C" {
    #[link_name="redsf51_lua_rawgeti"]
    fn lua_rawgeti(l: *mut State, i: c_int, n: c_int);
    #[link_name="redsf51_lua_objlen"]
    fn lua_objlen(l: *mut State, i: c_int) -> usize;
    #[link_name="redsf51_lua_rawseti"]
    fn lua_rawseti(l: *mut State, i: c_int, n: c_int);
}

#[derive(Clone, Copy, Debug)]
pub struct MissionVehicle {
    pub id: u32,
    pub model: u32,
    pub position: [f64; 3],
    pub heading: f64,
    pub speed: f64,
    pub damage: f64,
    pub damage_disabled: bool,
}

/// Runs the original script loader, challenge system and progression callbacks.
pub struct NativeMissions {
    vm: Missions,
    // The Lua callbacks hold a pointer to this allocation.
    _roads: Box<crate::roads::Roads>,
    land: Option<std::sync::Arc<crate::collision::World>>,
    pub active: Option<String>,
    pub markers: Vec<[f64; 3]>,
    elapsed: f64,
    ticked: bool,
    profile_path: Option<std::path::PathBuf>,
    profile_saved: String,
    profile_elapsed: f64,
}

impl NativeMissions {
    fn set_bytes(vm: &mut Missions, key: &'static [u8], bytes: &[u8]) {
        unsafe {
            lua_pushlstring(vm.lua, bytes.as_ptr() as _, bytes.len());
            lua_setfield(vm.lua, -10002, key.as_ptr() as _);
        }
    }

    pub fn new(game: &Path) -> Res<Self> {
        let mut vm = Missions::raw_with_fields(game, true)?;
        Self::set_bytes(&mut vm, b"missionApi\0", include_bytes!("../../lib/driversf-forza/research/lua-api.tsv"));
        vm.execute(include_bytes!("mission_preload.lua"), "mission preload")?;
        vm.execute(include_bytes!("../../missions/vec.lua"), "mission vectors")?;
        vm.execute(include_bytes!("../../missions/engine.lua"), "mission engine")?;
        vm.execute(include_bytes!("../../missions/world.lua"), "mission world")?;
        let garage = crate::cars::Garage::open(&game.join("Install/dngvehicles.sp"))?;
        unsafe {
            lua_getfield(vm.lua,-10002,b"vehiclesAvailable\0".as_ptr() as _);
            for car in &garage.list {
                lua_createtable(vm.lua,0,1);
                lua_pushlstring(vm.lua,car.model.as_ptr() as _,car.model.len());
                lua_setfield(vm.lua,-2,b"name\0".as_ptr() as _);
                lua_rawseti(vm.lua,-2,car.id as c_int);
            }
            lua_settop(vm.lua,0);
        }
        let roads = Box::new(crate::roads::Roads::read(game)?);
        super::mission_roads::install(&mut vm, &roads);
        vm.execute(include_bytes!("mission_native.lua"), "mission bridge")?;
        vm.execute(include_bytes!("mission_damage.lua"), "mission damage")?;
        vm.execute(include_bytes!("mission_checkpoint.lua"), "mission checkpoints")?;
        vm.execute(include_bytes!("mission_ai.lua"), "mission vehicle AI")?;
        vm.execute(include_bytes!("mission_online_ss.lua"), "mission split-screen")?;
        vm.execute(include_bytes!("mission_online_extra.lua"), "mission online modes")?;
        vm.execute(include_bytes!("mission_dares.lua"), "mission dares")?;
        vm.execute(include_bytes!("mission_abilities.lua"), "mission abilities")?;
        vm.execute(include_bytes!("mission_outcomes.lua"), "mission outcomes")?;
        vm.execute(include_bytes!("mission_hud.lua"), "mission HUD")?;
        vm.execute(include_bytes!("mission_shift_view.lua"), "mission Shift view")?;
        Ok(Self { vm, _roads: roads, land: None, active: None, markers: Vec::new(), elapsed: 0., ticked: false,
            profile_path: None, profile_saved: String::new(), profile_elapsed: 0. })
    }

    /// Enable persistence explicitly so headless tests and tools never modify a player's save.
    /// A malformed save is left untouched and persistence remains disabled.
    pub fn open_profile(&mut self, path: &Path) -> Res<()> {
        self.profile_path = None;
        match std::fs::metadata(path) {
            Ok(meta) => {
                if meta.len() > 1_048_576 { return Err("mission profile is too large".into()); }
                let data = std::fs::read(path).map_err(|e| format!("read mission profile: {e}"))?;
                unsafe {
                    let l = self.vm.lua;
                    lua_getfield(l, -10002, b"native_mission_profile_import\0".as_ptr() as _);
                    lua_pushlstring(l, data.as_ptr() as _, data.len());
                    if lua_pcall(l, 1, 0, 0) != 0 { return Err(self.vm.error()); }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(format!("open mission profile: {e}")),
        }
        self.profile_path = Some(path.to_owned());
        self.profile_saved.clear();
        self.profile_elapsed = 0.;
        Ok(())
    }

    pub fn save_profile(&mut self) -> Res<()> {
        let Some(path) = self.profile_path.clone() else { return Ok(()) };
        let data = unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_profile_export\0".as_ptr() as _);
            if lua_pcall(l, 0, 1, 0) != 0 { return Err(self.vm.error()); }
            let mut len = 0;
            let ptr = lua_tolstring(l, -1, &mut len);
            if ptr.is_null() { lua_settop(l, 0); return Err("invalid mission profile".into()); }
            let s = String::from_utf8_lossy(std::slice::from_raw_parts(ptr as *const u8, len)).into_owned();
            lua_settop(l, 0);
            s
        };
        if data == self.profile_saved { return Ok(()); }
        let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
        std::fs::write(&tmp, data.as_bytes()).map_err(|e| format!("write mission profile: {e}"))?;
        if let Err(e) = std::fs::rename(&tmp, &path) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("replace mission profile: {e}"));
        }
        self.profile_saved = data;
        Ok(())
    }

    /// Resume the next story checkpoint. None means the story is complete.
    pub fn resume_story(&mut self) -> Res<Option<String>> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_resume\0".as_ptr() as _);
            if lua_pcall(l, 0, 1, 0) != 0 { return Err(self.vm.error()); }
            let mut len = 0;
            let p = lua_tolstring(l, -1, &mut len);
            let name = if p.is_null() { None } else {
                Some(String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned())
            };
            lua_settop(l, 0);
            Ok(name)
        }
    }

    pub fn start(&mut self, name: &str) -> Res<()> {
        let quoted = name.bytes().map(|b| format!("\\{b:03}")).collect::<String>();
        self.vm.execute(format!("native_mission_select(\"{quoted}\")").as_bytes(), "select mission")?;
        // Qualified catalog entries identify the package while the game reports
        // the original card name in its challenge callbacks.
        let active = name.rsplit_once(" [scripts").filter(|(_, suffix)| {
            suffix.strip_suffix(']').is_some_and(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        }).map_or(name, |(card, _)| card);
        self.active = Some(active.into());
        Ok(())
    }

    pub fn spawn(&mut self) -> Res<Option<([f64; 3], f64, u32)>> {
        unsafe {
            lua_getfield(self.vm.lua, -10002, b"native_mission_spawn\0".as_ptr() as _);
            if lua_pcall(self.vm.lua, 0, 5, 0) != 0 { return Err(self.vm.error()); }
            let result = if lua_type(self.vm.lua, -5) == 3 {
                Some(([lua_tonumber(self.vm.lua, -5) as f64, lua_tonumber(self.vm.lua, -4) as f64,
                       lua_tonumber(self.vm.lua, -3) as f64], lua_tonumber(self.vm.lua, -2) as f64,
                       lua_tonumber(self.vm.lua, -1) as u32))
            } else { None };
            lua_settop(self.vm.lua, 0);
            Ok(result)
        }
    }

    pub fn input(&mut self, input: crate::vehicle::Input) -> Res<()> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"mission_input\0".as_ptr() as _);
            lua_pushnumber(l, input.gas as f32);
            lua_pushnumber(l, input.brake as f32);
            lua_pushnumber(l, input.steer as f32);
            lua_pushboolean(l, input.hand as c_int);
            lua_pushboolean(l, input.boost as c_int);
            lua_pushboolean(l, input.ram as c_int);
            if lua_pcall(l, 6, 0, 0) != 0 { return Err(self.vm.error()); }
        }
        Ok(())
    }

    pub fn ticked(&self) -> bool { self.ticked }
    fn update_markers(&mut self) -> Res<()> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l,-10002,b"native_mission_markers\0".as_ptr() as _);
            if lua_pcall(l,0,1,0) != 0 { return Err(self.vm.error()); }
            self.markers.clear();
            for i in 1..=lua_objlen(l,-1) {
                lua_rawgeti(l,-1,i as c_int);
                let mut p = [0.;3];
                for j in 0..3 {
                    lua_rawgeti(l,-1,j as c_int+1);
                    p[j] = lua_tonumber(l,-1) as f64;
                    lua_settop(l,-2);
                }
                lua_settop(l,-2);
                self.markers.push(p);
            }
            lua_settop(l,0);
        }
        Ok(())
    }
    pub fn vehicles(&mut self) -> Res<Vec<MissionVehicle>> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_vehicles\0".as_ptr() as _);
            if lua_pcall(l, 0, 1, 0) != 0 { return Err(self.vm.error()); }
            let mut result = Vec::with_capacity(lua_objlen(l, -1));
            for i in 1..=lua_objlen(l, -1) {
                lua_rawgeti(l, -1, i as c_int);
                let mut row = [0.; 9];
                for j in 0..9 {
                    lua_rawgeti(l, -1, j as c_int + 1);
                    row[j] = lua_tonumber(l, -1) as f64;
                    lua_settop(l, -2);
                }
                lua_settop(l, -2);
                result.push(MissionVehicle { id: row[0] as u32, model: row[1] as u32,
                    position: [row[2],row[3],row[4]], heading: row[5], speed: row[6], damage: row[7], damage_disabled: row[8] != 0. });
            }
            lua_settop(l, 0);
            Ok(result)
        }
    }
    pub fn vehicle_damage(&mut self, id: u32, damage: f64) -> Res<()> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_vehicle_damage\0".as_ptr() as _);
            lua_pushnumber(l,id as f32); lua_pushnumber(l,damage as f32);
            if lua_pcall(l,2,0,0) != 0 { return Err(self.vm.error()); }
        }
        Ok(())
    }
    pub fn shift(&mut self, id: Option<u32>, model: u32, pos: [f64; 3],
                 heading: f64, speed: f64, damage: f64) -> Res<()> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_shift\0".as_ptr() as _);
            for n in [id.unwrap_or(0) as f64,model as f64,pos[0],pos[1],pos[2],heading,speed,damage] {
                lua_pushnumber(l,n as f32);
            }
            if lua_pcall(l,8,0,0) != 0 { return Err(self.vm.error()); }
        }
        Ok(())
    }
    /// The Lua host uses a fixed 120 Hz clock. Return a newly started mission, if any.
    pub fn step(&mut self, dt: f64, pos: [f64; 3], heading: f64, speed: f64, damage: f64) -> Res<Option<String>> {
        if self.profile_path.is_some() {
            self.profile_elapsed += dt;
            if self.profile_elapsed >= 5. {
                self.profile_elapsed = 0.;
                if let Err(e) = self.save_profile() { crate::log::note(&e); }
            }
        }
        self.elapsed += dt;
        self.ticked = false;
        let mut changed = None;
        while self.elapsed + 1e-9 >= 1. / 120. {
            self.elapsed -= 1. / 120.;
            self.ticked = true;
            unsafe {
                lua_getfield(self.vm.lua, -10002, b"native_mission_step\0".as_ptr() as _);
                for n in [pos[0], pos[1], pos[2], heading, speed, damage] {
                    lua_pushnumber(self.vm.lua, n as f32);
                }
                if lua_pcall(self.vm.lua, 6, 2, 0) != 0 { return Err(self.vm.error()); }
                let restarted = lua_toboolean(self.vm.lua, -1) != 0;
                let mut len = 0;
                let p = lua_tolstring(self.vm.lua, -2, &mut len);
                let name = if p.is_null() { None } else {
                    Some(String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned())
                };
                lua_settop(self.vm.lua, 0);
                if restarted && name.is_none() {
                    self.active = None;
                }
                if name.is_some() && (name != self.active || restarted) {
                    self.active = name.clone();
                    changed = name;
                }
            }
        }
        if self.ticked {
            self.update_markers()?;
            if self.is_dare() {
                if let Some(status) = self.dare_status()? {
                    self.active = None;
                    let msg = if status == "complete" { "Dare complete" } else { "Dare failed" };
                    self.vm.execute(format!("native_outcomes_publish('{msg}')").as_bytes(), "dare result")?;
                }
            }
        }
        Ok(changed)
    }
}

include!("mission_outcomes.rs");
include!("mission_hud.rs");
include!("mission_raycast.rs");
include!("mission_catalog.rs");
include!("mission_abilities.rs");
include!("mission_catalog_tests.rs");

impl Drop for NativeMissions {
    fn drop(&mut self) {
        if let Err(e) = self.save_profile() { crate::log::note(&e); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resume_story_uses_saved_progression() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.vm.execute(b"profile.Progression=10", "set progression").unwrap();
        assert_eq!(m.resume_story().unwrap().as_deref(), Some("1 Downtown race"));
        m.vm.execute(b"for _,kind in ipairs({'missions','tannerMission','tutorials'}) do for _,m in ipairs(challengeProgressionTable[10][kind] or {}) do local id=cards.ReverseMissionNetworkLookup[m.ID]; if id then ProfileSettings.SetMissionCompleted(id) end end end", "complete chapter prerequisites").unwrap();
        assert_eq!(m.resume_story().unwrap().as_deref(), Some("Trunked"));
        m.start("Trunked").unwrap();
        assert!(m.spawn().unwrap().is_some());
        m.vm.execute(b"profile.Progression=9", "set tutorial progression").unwrap();
        assert_eq!(m.resume_story().unwrap().as_deref(), Some("Tutorial Mission 04 Aerial Jump"));
        m.vm.execute(b"profile.Progression=22", "set completed progression").unwrap();
        assert_eq!(m.resume_story().unwrap(), None);
    }
    #[test]
    fn mission_profile_round_trip() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let path = std::env::temp_dir().join(format!("redsf-profile-{}-{}.txt",
            std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        {
            let mut m = NativeMissions::new(Path::new(&game)).unwrap();
            m.open_profile(&path).unwrap();
            m.vm.execute(b"profile.TestFlag=true; profile.TestNumber=42; profile.TestText='line1\\nline2'", "test profile").unwrap();
            m.save_profile().unwrap();
        }
        {
            let mut m = NativeMissions::new(Path::new(&game)).unwrap();
            m.open_profile(&path).unwrap();
            m.vm.execute(b"assert(profile.TestFlag==true and profile.TestNumber==42 and profile.TestText=='line1\\nline2')", "check profile").unwrap();
        }
        std::fs::write(&path, b"invalid save").unwrap();
        {
            let mut m = NativeMissions::new(Path::new(&game)).unwrap();
            assert!(m.open_profile(&path).is_err());
        }
        assert_eq!(std::fs::read(&path).unwrap(), b"invalid save");
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn original_story_loader_and_selection() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.start("Exposition pre crash chase").unwrap();
        let (pos, heading, _) = m.spawn().unwrap().expect("mission vehicle");
        for _ in 0..240 { m.step(1./120., pos, heading, 0., 0.).unwrap(); }
        assert_eq!(m.active.as_deref(), Some("Exposition pre crash chase"));
    }
    #[test]
    fn original_activity_and_vehicle_shift() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.start("ChaseActivity1").unwrap();
        let v = m.vehicles().unwrap().into_iter().next().expect("activity opponent");
        m.shift(Some(v.id),v.model,v.position,v.heading,v.speed,v.damage).unwrap();
        assert!(!m.vehicles().unwrap().iter().any(|x| x.id == v.id));
    }
    #[test]
    fn native_controls_reach_lua() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.input(crate::vehicle::Input { gas: 0.75, steer: -0.5, hand: true,
            boost: true, ..Default::default() }).unwrap();
        m.vm.execute(b"local p=engine.impl.controller.getPad(); local s,v=p:status('Vehicle_Steer'); assert(s=='Pressed' and v==-0.5); assert(p:status('Vehicle_HandBrake')=='Pressed'); assert(p:status('Activate_Boost')=='Pressed'); assert(p:status('Vehicle_Reverse')=='NotPressed')", "test controls").unwrap();
    }
    #[test]
    fn shift_to_ambient_vehicle() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.start("ChaseActivity1").unwrap();
        let (pos, heading, model) = m.spawn().unwrap().unwrap();
        let target = [pos[0]+50.,pos[1],pos[2]+50.];
        m.shift(None,model,target,heading,12.,0.).unwrap();
        let (actual, _, _) = m.spawn().unwrap().unwrap();
        assert!((actual[0]-target[0]).abs() < 0.1);
        assert!((actual[2]-target[2]).abs() < 0.1);
    }
    #[test]
    #[ignore = "requires DSF_GAME_DIR and runs every installed mission name"]
    fn audit_mission_startup() {
        let game = std::env::var_os("DSF_GAME_DIR").expect("DSF_GAME_DIR");
        let (names, _) = NativeMissions::new(Path::new(&game)).unwrap().catalog_names().unwrap();
        let mut failed = Vec::new();
        let mut passed = 0;
        for name in &names {
            let result = (|| -> Res<()> {
                let mut m = NativeMissions::new(Path::new(&game))?;
                m.start(name)?;
                let (pos, heading, _) = m.spawn()?.ok_or("mission has no player vehicle")?; {
                    for _ in 0..600 {
                        m.step(1./120.,pos,heading,0.,0.)?;
                        if m.ticked() { let _ = m.vehicles()?; }
                    }
                }
                Ok(())
            })();
            match result {
                Ok(()) => { passed += 1; println!("PASS {name}"); }
                Err(e) => { println!("FAIL {name}: {}",e.lines().next().unwrap_or(&e));
                    failed.push(name.to_owned()); }
            }
        }
        println!("Startup audit: {passed} passed, {} failed",failed.len());
        assert!(failed.is_empty(),"{failed:?}");
    }
}

include!("mission_outcome_tests.rs");
