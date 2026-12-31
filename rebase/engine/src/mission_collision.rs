impl NativeMissions {
    /// Dispatch a physical vehicle impact to the scripts registered for the player car.
    pub fn collision(&mut self, id: u64, script_id: u32, model: u32, force: f64, side: &str) -> Res<()> {
        unsafe {
            let l = self.vm.lua;
            lua_getfield(l, -10002, b"native_mission_collision\0".as_ptr() as _);
            let id = id.to_string();
            lua_pushlstring(l, id.as_ptr() as _, id.len());
            for value in [script_id as f64, model as f64, force] {
                lua_pushnumber(l, value as f32);
            }
            lua_pushlstring(l, side.as_ptr() as _, side.len());
            if lua_pcall(l, 5, 0, 0) != 0 { return Err(self.vm.error()); }
        }
        Ok(())
    }
}

#[cfg(test)]
mod collision_tests {
    use super::*;

    #[test]
    #[ignore = "runs original cards with simulated driving against installed game data"]
    fn audit_mission_motion() {
        let game = std::env::var_os("DSF_GAME_DIR").expect("DSF_GAME_DIR");
        let (names, _) = NativeMissions::new(Path::new(&game)).unwrap().catalog_names().unwrap();
        let map = crate::data::map(Path::new(&game)).unwrap();
        let world = std::sync::Arc::new(crate::collision::World::new(map.collision(|_| true).unwrap()));
        let mut failed = Vec::new();
        let mut stubs = std::collections::HashMap::<String, usize>::new();
        let mut models = std::collections::HashSet::<u32>::new();
        let trace = std::env::var_os("DSF_MISSION_TRACE").is_some();
        for name in &names {
            if std::env::var_os("DSF_MISSION_SINGLE_PLAYER").is_some()
                && (name.starts_with("MP ") || name.starts_with("SS ")) { continue; }
            let result = (|| -> Res<()> {
                let mut m = NativeMissions::new(Path::new(&game))?;
                m.attach_world(world.clone());
                m.start(name)?;
                let (mut p, mut heading, _) = m.spawn()?.ok_or("mission has no player vehicle")?;
                for tick in 0..1200 {
                    let speed = (tick as f64 / 120. * 5.).min(24.);
                    let steer = (tick as f64 / 120. * 0.7).sin() * 0.4;
                    heading += steer / 120.;
                    p[0] += heading.sin() * speed / 120.;
                    p[2] += heading.cos() * speed / 120.;
                    m.input(crate::vehicle::Input { gas: 0.8, steer, ..Default::default() })?;
                    m.step(1./120., p, heading, speed, 0.)?;
                    if tick % 30 == 0 {
                        let vehicles = m.vehicles()?;
                        if trace { models.extend(vehicles.iter().map(|v| v.model)); }
                        m.update_markers()?;
                    }
                }
                if trace {
                    m.vm.execute(b"local names={} for n in pairs(engine.stubbed or {}) do names[#names+1]=n end for n in pairs(engine.unknown or {}) do names[#names+1]='unknown: '..n end missionTrace=table.concat(names,'\\n')", "collect native trace")?;
                    unsafe {
                        let l = m.vm.lua;
                        lua_getfield(l, -10002, b"missionTrace\0".as_ptr() as _);
                        let mut len = 0;
                        let p = lua_tolstring(l, -1, &mut len);
                        if !p.is_null() {
                            let names = String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len));
                            for n in names.lines() { *stubs.entry(n.to_owned()).or_default() += 1; }
                        }
                        lua_settop(l, 0);
                    }
                }
                Ok(())
            })();
            match result {
                Ok(()) => println!("PASS {name}"),
                Err(e) => { println!("FAIL {name}: {}", e.lines().next().unwrap_or(&e)); failed.push(name); }
            }
        }
        if trace {
            let garage = crate::cars::Garage::open(&Path::new(&game).join("Install/dngvehicles.sp")).unwrap();
            for model in models {
                if !garage.list.iter().any(|car| car.id == model) { println!("MISSING MODEL {model}"); }
            }
            let mut stubs: Vec<_> = stubs.into_iter().collect();
            stubs.sort_by(|a,b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            for (name, count) in stubs { println!("NATIVE {count} {name}"); }
        }
        assert!(failed.is_empty(), "{failed:?}");
    }

    #[test]
    fn physical_impacts_reach_registered_goals() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut missions = NativeMissions::new(Path::new(&game)).unwrap();
        missions.start("ChaseActivity1").unwrap();
        missions.vm.execute(b"local hit={gameVehicle=localPlayer.currentVehicle.gameVehicle, minimumForce=1000, typeOfHit='Vehicle', callbackFunction=function(d) collision_test=d end}; GameVehicleResource.RegisterCollisionCallback(hit)", "register collision").unwrap();
        missions.collision(123, 0, 62, 999., "Front").unwrap();
        missions.vm.execute(b"assert(collision_test == nil)", "collision threshold").unwrap();
        missions.collision(123, 0, 62, 1200., "Front").unwrap();
        missions.vm.execute(b"assert(collision_test and collision_test.CollidedGameVehicle.model_id == 62 and collision_test.Force == 1200)", "collision result").unwrap();
    }

    #[test]
    fn original_dare_uses_physical_distance() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut missions = NativeMissions::new(Path::new(&game)).unwrap();
        missions.start_dare(301).unwrap();
        let (pos, heading, _) = missions.spawn().unwrap().expect("dare vehicle");
        for _ in 0..100 {
            missions.dare_telemetry(crate::missions::DareTelemetry {
                speed: 20., jump: true, distance: 1., ..Default::default()
            }).unwrap();
            missions.step(1./120., pos, heading, 20., 0.).unwrap();
        }
        for _ in 0..10 {
            missions.dare_telemetry(Default::default()).unwrap();
            missions.step(1./120., pos, heading, 0., 0.).unwrap();
        }
        assert!(missions.active.is_none());
        assert_eq!(missions.take_notice().unwrap().as_deref(), Some("Dare complete"));
    }

    #[test]
    #[ignore = "runs all 80 original dare cards against installed game data"]
    fn audit_dare_startup() {
        let game = std::env::var_os("DSF_GAME_DIR").expect("DSF_GAME_DIR");
        let mut failed = Vec::new();
        let (_, dares) = NativeMissions::new(Path::new(&game)).unwrap().catalog_names().unwrap();
        for (id, _) in dares {
            let result = (|| -> Res<()> {
                let mut m = NativeMissions::new(Path::new(&game))?;
                m.start_dare(id)?;
                let (p, h, _) = m.spawn()?.ok_or("dare has no player vehicle")?;
                for _ in 0..600 {
                    m.dare_telemetry(Default::default())?;
                    m.step(1./120., p, h, 0., 0.)?;
                }
                Ok(())
            })();
            match result {
                Ok(()) => println!("PASS {id}"),
                Err(e) => { println!("FAIL {id}: {e}"); failed.push(id); }
            }
        }
        assert!(failed.is_empty(), "{failed:?}");
    }
}
