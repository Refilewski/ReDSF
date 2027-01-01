//! Focus enters the garage selected on the road or in Shift (controllerinterface.lua,
//! focusButtonCallback). PauseMenu.triggergarage, 0x638A50, passes its ID to the menu.
use super::*;
use crate::menu::GaragePage;
use dsf::progress::{service, Depot};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Visit {
    pub index: usize,
    pub from_shift: bool,
    pub buying: bool,
}

impl Visit {
    fn choose(depots: &[Depot], got: &progress::Progress, point: V3, from_shift: bool, blocked: bool) -> Option<Self> {
        if blocked { return None; }
        let index = service::nearest(depots, point, service::ENTRY)?;
        Some(Self { index, from_shift, buying: !got.garages.contains(&depots[index].id) })
    }

    fn destination(self, selected: bool) -> bool { !self.buying && (!self.from_shift || selected) }
}

impl Game {
    pub(crate) fn garage_target(&self) -> Option<Visit> {
        let point = match &self.above {
            Some(a) if a.shift.still() => a.shift.spot,
            Some(_) => return None,
            None => self.car.pos,
        };
        Visit::choose(&self.media.depots, &self.goals.got, point, self.above.is_some(),
            self.goals.departure.is_some() || self.previews() || self.studio.is_some() || self.fly.is_some() || self.photo.is_some())
    }

    pub fn garage_prompt(&mut self, dt: f64) {
        if self.blue_prompt(dt) { return; }
        if self.in_event() { self.hud.garage_prompt(None, false, ""); self.hud.preview(None, false); return; }
        let target = self.garage_target().filter(|_| !self.asked() && !self.dare_ends());
        if self.goals.air.prompted(target.filter(|v| !v.from_shift).map(|v| v.index)) { self.play(sound::NOTE[3]); }
        let (key, dare) = (self.controls.name(Action::Hint), self.invited()); // none beside a garage
        let (dare, aloft) = if self.above.is_some() { (None, dare.map(|d| d.0)) } else { (dare, None) };
        let prompt = target.map(|v| {
            let d = &self.media.depots[v.index];
            (d, v.from_shift, !v.buying, self.goals.got.money)
        });
        self.hud.garage_prompt(prompt, dare.is_some(), &key); self.dare_prompt(dare, &key); let card = self.preview_card(aloft, dt); self.hud.preview(card, self.waits());
    }

    pub fn focus_garage(&mut self) -> bool {
        let Some(v) = self.garage_target() else { return false };
        self.goals.card = None;
        self.goals.held = None;
        self.goals.visit = Some(v);
        if v.buying {
            self.menu.visit(GaragePage::Buy);
            if v.from_shift { self.play(sound::SELECT); } // on the road the prompt goes without a sound
        } else { self.enter_garage(); }
        let rows = self.menu.rows(self);
        self.menu.settle(&rows);
        true
    }

    pub fn confirm_garage(&mut self, i: usize) -> Result<(), String> {
        let Some(mut v) = self.goals.visit else { return Ok(()) };
        let Some(depot) = self.media.depots.get(i) else { return Ok(()) };
        if v.buying {
            if i != v.index || self.goals.got.buy_garage(depot).is_err() { return Ok(()); }
            self.write_goals();
            v.buying = false;
            self.goals.visit = Some(v);
            self.enter_garage();
        } else if self.goals.got.garages.contains(&depot.id) {
            v.index = i;
            self.goals.visit = Some(v);
            self.close_garage(false)?;
        }
        Ok(())
    }

    pub fn close_garage(&mut self, selected: bool) -> Result<(), String> {
        let Some(v) = self.goals.visit.take() else { self.menu.open = false; return Ok(()) };
        self.menu.open = false;
        if v.buying { return Ok(()); } // Esc must never buy or move a car.
        let d = &self.media.depots[v.index];
        let (at, heading) = (d.out, d.heading);
        self.goals.last = None;
        self.goals.at = None;
        self.goals.service = Default::default();
        // garagesystem.lua, teleportVehicleAfterFade: if there was no driver,
        // point Shift at the exit instead of moving a car across the city.
        if v.destination(selected) {
            let id = d.id;
            self.police.end(); // Chase.StopAll: being hunted does not lock the door, leaving ends the hunt
            self.put(at, heading)?;
            self.depart(id, selected);
        } else if let Some(a) = &mut self.above {
            a.shift.garage_exit(at, heading);
            self.hub_at(Some(at));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garage_focus_before_and_after_a_purchase() {
        let d = [Depot { id: 8, name: String::new(), at: [3.,0.,12.], out: [1.,0.,2.], heading: 10., price: 500 }];
        let mut got = progress::Progress::default();
        let target = |g: &_, shift, blocked| Visit::choose(&d, g, [0.;3], shift, blocked);
        assert!(target(&got, true, true).is_none());
        let v = target(&got, true, false).unwrap();
        assert!(v.buying && !v.destination(true));
        assert_eq!(got.buy_garage(&d[0]), Err(500));
        assert!(target(&got, false, false).unwrap().buying);
        got.money = 500;
        got.buy_garage(&d[0]).unwrap();
        let v = target(&got, true, false).unwrap();
        assert!(!v.buying && !v.destination(false) && v.destination(true));
        assert!(target(&got, false, false).unwrap().destination(false));
        assert!(Visit::choose(&d, &got, d[0].out.map(|x| x + 40.), false, false).is_none());
    }
}
