//! Physics and traffic as seen by the game's scoring callbacks.
use super::{all, Car, Missions, Res, Value, Vehicle};
use crate::{handling, math::*, stunts::Feat, traffic::{Deck, Other, RAMP, ROUGH}};

/// Driver.exe 0x652E50, four comparisons after 0x8CE590. The script in
/// scoresystemcore.lua:74 chooses how many wheels make the car off-road.
pub(super) fn off_road(car: &Vehicle) -> usize {
    car.wheels.iter().take(4).filter(|w| {
        w.touch && w.ground.is_some_and(|s| !matches!(s.kind, -2 | 0 | 4 | 5))
    }).count()
}

impl Car {
    pub(super) fn pose(&self) -> Vec<Value> {
        // daregoals.lua:14-41. All three of the fixed views count as first person.
        let camera = ["Normal", "Bonnet", "Bumper", "DriverEye", "ThrillCam"].get(self.camera).copied().unwrap_or("FreeCam");
        // 0x653B90 -> 0x8D6A70 -> 0x8994F0. displayedTopSpeed (0x654130)
        // uses the same curve. Both are still in m/s.
        let mut a = all(self.at);
        a.extend([self.heading.into(), self.speed.into(), self.damage.into(),
            handling::shown(self.speed.abs()).into(), handling::shown(self.top).into(),
            (self.off_road as f64).into(), camera.into(), self.with_flow.into()]);
        a
    }
}

impl Missions {
    /// Resolve prop groups from the player's scripts against GEGR model ids.
    /// Nothing is guessed from material, shape or position. Refresh on start
    /// because a square of the city may have been reloaded since the last run.
    pub fn targets(&mut self, props: &crate::props::Props) -> Res<()> {
        let types = self.vm.call("mission_prop_types", &[])?;
        let mut names = std::collections::HashMap::new();
        for pair in types.list() {
            let [Value::Text(name), Value::Text(uid)] = pair.list() else {
                return Err("unreadable prop group in the dare scripts".into());
            };
            let model = u64::from_str_radix(uid.trim_start_matches("0x"), 16)
                .map_err(|_| format!("invalid model UID for prop {name}"))?;
            names.insert(model, name.as_str());
        }
        for (i, s) in props.spots().iter().enumerate() {
            if let Some(&name) = names.get(&s.model_uid()) {
                let [x,y,z] = s.m[3];
                self.vm.call("mission_prop", &[(i as f64).into(), name.into(), (s.cell as f64).into(),
                    x.into(), y.into(), z.into(), props.standing(i as u32).into()])?;
            }
        }
        Ok(())
    }

    /// Only wheel contacts on the actual moving deck count. Use the same
    /// vertical tolerance as Decks::moves. Merely flying above it is not riding.
    pub fn traffic(&mut self, car: &Vehicle, others: &[Other], model: impl Fn(usize) -> Option<(u32, f64)>) -> Res<()> {
        for i in (0..self.away.len()).rev() {
            let id = self.away[i];
            if !others.iter().any(|o| o.id == id) {
                self.away.swap_remove(i);
                self.vm.call("mission_gone", &[Value::Text(id.to_string())])?;
            }
        }
        let contact = car.wheels.iter().filter(|w| w.touch && w.ground.is_some_and(|s| s.kind == ROUGH))
            .filter_map(|w| w.contact).find_map(|p| others.iter().find(|o| {
                let Some((RAMP, hub)) = model(o.model) else { return false };
                Deck::of(o, hub).over(p[0], p[2]).is_some_and(|(h, _)| (p[1] - h).abs() < 0.05)
            }));
        if self.deck.map(|d| d.0) != contact.map(|o| o.id) {
            self.leave_deck(Some(car))?;
            if let Some(o) = contact {
                self.vm.call("mission_board", &[Value::Text(o.id.to_string()), (RAMP as f64).into()])?;
            }
        }
        self.deck = contact.map(|o| (o.id, o.vel()));
        Ok(())
    }

    pub(super) fn leave_deck(&mut self, car: Option<&Vehicle>) -> Res<()> {
        if let Some((_, vel)) = self.deck.take() {
            let (flying, speed, relative) = car.map_or((false, 0., 0.), |c|
                (c.down == 0, len(c.vel), len(sub(c.vel, vel))));
            self.vm.call("mission_leave_deck", &[flying.into(), speed.into(), relative.into()])?;
        }
        Ok(())
    }

    /// What hangs on the player's car: its number, its model, and is it the trailer of a tractor. Told when it changes
    pub fn tow(&mut self, now: Option<(u64, u32, bool)>) -> Res<()> {
        if self.tow == Some(now.map(|t| t.0)) { return Ok(()); }
        self.tow = Some(now.map(|t| t.0));
        let (id, model, artic) = now.map_or((Value::Nil, 0., false), |t| (Value::Text(t.0.to_string()), t.1 as f64, t.2));
        self.vm.call("mission_tow", &[id, model.into(), artic.into()]).map(|_| ())
    }

    /// Deliver once, even when two physics steps fall in one Lua tick. The
    /// traffic model slot is local to this session, VehicleID is a game model.
    pub fn feats(&mut self, car: &Car, events: &[Feat], model: impl Fn(usize) -> Option<u32>, /* the model of a car of the traffic */ trailers: impl Fn(u64) -> Option<u32>) -> Res<()> {
        if events.is_empty() { return Ok(()); }
        self.vm.call("mission_pose", &car.pose())?;
        for &event in events {
            match event {
                Feat::Pass { speed, same_way, aside } => {
                    self.vm.call("mission_pass", &[speed.into(), same_way.into(), aside.into()])?;
                }
                Feat::Under { lead } => {
                    let id = trailers(lead).unwrap_or_default();
                    self.vm.call("mission_under", &[Value::Text(lead.to_string()), (id as f64).into()])?;
                }
                Feat::Out => { self.vm.call("mission_out", &[])?; }
                Feat::Over { model: slot } => {
                    let id = model(slot).ok_or_else(|| format!("unknown traffic model slot {slot}"))?;
                    self.vm.call("mission_over", &[(id as f64).into()])?;
                }
                Feat::Roll { radians, wheels } => {
                    self.vm.call("mission_roll", &[radians.to_degrees().into(), (wheels as f64).into()])?;
                }
            }
        }
        Ok(())
    }
}
