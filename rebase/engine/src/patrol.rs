//! Police in the city: patrol cars in the traffic, and what a chase does to them, the sound and the screen. The rules and the driving: police.rs.
use crate::*; use dsf::police::{self, Cop, News};

/// One step of a police car that is led: what pushed it in the traffic, its own driving, and back into the traffic
pub fn goes(o: &mut dsf::traffic::Other, c: &mut Cop, input: Input, world: &World, hub: f64) {
    let (push, turn) = o.shoved(); c.car.vel = add(c.car.vel, push, 1.); c.car.ang = add(c.car.ang, c.car.y, turn);
    c.car.step(world, input); for b in &c.car.blows { let way = add(add(mulk(c.car.x, b.1[0]), c.car.y, b.1[1]), c.car.z, b.1[2]); o.hurt(c.car.world(add(b.0, c.car.com, -1.)), way, b.2 * 0.5, b.3); } o.lead(&c.car, hub - o.size.wheel, input); o.siren.get_or_insert(0.);
}
impl Game {
    /// Every step of the physics
    pub fn pursue(&mut self) {
        if self.in_event() { self.met.clear(); self.police.told = None; self.police.seized = false; return; }
        // caught: the car is gone (busted in felony_getaway.lua: SetZapLevel, AddLockedVehicle). The game shows it with a camera of its own first, ours waits these 3 s
        if self.above.is_none() { self.police.seized = self.police.told.is_some_and(|t| t.0 == News::Caught); } /* in another car all is well again */ if self.police.tell(STEP) && self.above.is_none() && self.studio.is_none() { if let Err(e) = self.rise() { self.toast = (e, 4.); } if self.above.is_none() { self.police.seized = false; } }
        for (id, force, at, vel) in std::mem::take(&mut self.met) {
            let c = &self.car; let front = dot(sub(at, c.pos), c.z) > (c.hi[2] - c.lo[2]) * 0.28; let news = self.police.crash(force, front, len(c.vel) > len(vel)); if news == Some(News::Chase) { self.join(id); } self.tell_news(news);
        }
        // the circle of 500 m: the player has left the hunted car with Shift (WORLD.md). shortcut: the car left is the first one adopted after it (`leave` in above.rs), when that adds none it stays where the chase was
        if let Some(m) = self.police.seek.take() { if let Some(o) = self.traffic.cars.iter().filter(|c| c.id > m).min_by_key(|c| c.id) { self.police.hunted = Some((o.id, o.pos)); } } if let Some((id, _)) = self.police.hunted { if let Some(o) = self.traffic.cars.iter().find(|c| c.id == id) { self.police.hunted = Some((id, o.pos)); } }
        let left = self.police.hunted.map(|h| h.1).or(self.above.as_ref().map(|_| self.car.pos)).filter(|_| self.studio.is_none()); let me = self.above.as_ref().map_or(self.car.pos, |a| a.shift.spot);
        if let Some(h) = left { let high = self.above.as_ref().is_some_and(|a| a.shift.level + 1 == dsf::shift::LEVELS.len()); /* the game's level 4 is our top one (`GAME` in shift.rs) */ let news = self.police.circle(len([me[0] - h[0], 0., me[2] - h[2]]), high, STEP); if news.is_some() { self.stand_down(); } self.tell_news(news); }
        else if self.studio.is_none() { let news = self.police.watch(self.car.pos, self.car.speed().abs(), STEP); if news == Some(News::Escaped) { self.goals.got.money = self.goals.got.money.saturating_add(self.police.pays()); self.write_goals(); } /* caught: nothing (felony_getaway.lua) */ if news.is_some() { self.stand_down(); } self.tell_news(news); }
        for t in self.traffic.cars.iter_mut().filter_map(|c| c.siren.as_mut()).chain(self.wail.as_mut()) { *t += STEP; }
        if self.police.cops.is_empty() { return; } let Some(roads) = &self.roads else { return }; let seat; /* whom they chase: the hunted car, also when the player has left it */ let prey = match self.police.hunted.and_then(|h| self.traffic.cars.iter().find(|c| c.id == h.0)) { Some(o) => { seat = self.seated(&self.makes[o.model].0, o); &seat } None => &self.car }; let mut out = self.police.lost(prey.pos);
        for i in 0..self.police.cops.len() {
            let id = self.police.cops[i].id; let Some(o) = self.traffic.cars.iter_mut().find(|c| c.id == id) else { out.push(id); continue }; if self.hurt.get(&id).is_some_and(|d| d.total >= 1.) { o.dead = true; out.push(id); continue; }
            let input = self.police.drive(i, roads, prey); let c = &mut self.police.cops[i]; if c.over > 3. { out.push(id); continue; } goes(o, c, input, &self.world, self.kinds[o.model].1.hub_y);
        }
        for id in out { self.police.cops.retain(|c| c.id != id); if let Some(o) = self.traffic.cars.iter_mut().find(|c| c.id == id) { o.free(); } }
    }
    pub fn join(&mut self, id: u64) { let Some(o) = self.traffic.cars.iter().find(|c| c.id == id).cloned() else { return }; if self.police.cops.iter().any(|c| c.id == id) { return; } let drive = self.makes[o.model].0.clone(); let car = self.seated(&drive, &o); self.police.cops.push(Cop::new(id, car)); if let Some(o) = self.traffic.cars.iter_mut().find(|c| c.id == id) { o.led = true; } }
    /// The police cars become ordinary ones again
    /// Leaving the hunted car with Shift does not end it (the circle of 500 m), going back into it ends the circle
    pub fn stand_down(&mut self) {
        if self.police.chase && self.above.is_some() { match self.police.hunted { None => { self.police.hunted = Some((0, self.police.cops.first().map_or(self.car.pos, |c| c.car.pos))); self.police.seek = self.traffic.cars.iter().map(|c| c.id).max().or(Some(0)); } Some((id, at)) => if !self.traffic.cars.iter().any(|c| c.id == id) && len(sub(at, self.car.pos)) < 10. { self.police.hunted = None; } } return; }
        self.police.end(); for c in std::mem::take(&mut self.police.cops) { if let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == c.id) { o.free(); } } }
    pub fn tell_news(&mut self, news: Option<News>) {
        let Some(n) = news else { return }; let text = match n { News::Warned => "The police warn you", News::Chase => "The police are after you: get 100 m away for 10 s", News::Escaped => "You got away", News::Caught => "Caught", News::Left => "You left the chase" }; if matches!(n, News::Escaped | News::Caught) { self.police.told = Some((n, 3.)); } if !matches!(n, News::Warned | News::Chase | News::Caught) || !self.hud.tasks() { self.toast = (text.into(), 4.); } /* the game only sounds the siren, and gives its order on its panel (`hunt`) */ if n == News::Escaped { self.toast.0 += &format!("    +{}", dsf::progress::money(self.police.pays())); } // what pursue() has just paid
        if let (News::Warned, Some(s)) = (n, &self.sound) { s.ui(dsf::wwise::hash("Veh_Cop_Siren_Warning_Oneshot")); }
    }
    /// What the player's car is to the city: `cars::Info::duty`
    pub fn duty(&self) -> u8 { self.duty_of(self.id) }
    pub fn duty_of(&self, id: u32) -> u8 { self.garage.list.iter().find(|i| i.id == id).map_or(0, |i| i.duty) }
    /// The key of the horn. A car with a siren has no horn: there each press switches the siren and its lamps, on or off, on a tow truck only the lamps (0x8735D0, 0x873150). Nobody switches it off when the player leaves the car: `leave` hands it over
    pub fn horn(&mut self, down: bool) {
        let news = down != std::mem::replace(&mut self.honk, down); let siren = self.duty() > 0; if news && down && siren { self.wail = if self.wail.is_some() { None } else { Some(0.) }; }
        if let Some(s) = &self.sound { s.honk(down && !siren); }
    }
    /// Once a picture: new cars, sirens, the map
    pub fn patrol(&mut self) {
        let on = self.loud[5] > 0. && self.kinds.len() >= traffic::FIXED; self.traffic.cops = if on { traffic::COPS.len() } else { 0 }; if !on && self.police.chase { self.police.end(); self.stand_down(); }
        let known = traffic::POLICE; let me = self.car.pos;
        // a patrol car close by joins first, only when there is none is a new one made (shortcut: straight distance, the game also wants it within twice that by road)
        if self.police.due() && self.above.is_none() { let close = self.traffic.cars.iter().filter(|c| known.contains(&c.model) && !c.led && !c.dead && len(sub(c.pos, me)) < police::NEAR).min_by(|a, b| len(sub(a.pos, me)).total_cmp(&len(sub(b.pos, me)))).map(|c| c.id); if let Some(id) = close { self.join(id); self.police.came(); } }
        if self.police.chase && self.above.is_none() { let (eye, dir) = self.sight; let seen = |p: V3| { let d = sub(p, eye); dot(d, dir) > len(d) * 0.5 }; if let (Some(r), true) = (&self.roads, self.traffic.cars.len() < dsf::city::CROWD / 4) { if let Some((at, z)) = self.police.wants(r, self.car.pos, self.damage.total, &seen) { let van = self.helper(); let Some(r) = &self.roads else { return };
            // the faster the player's car, the faster theirs: Crown Victoria, Charger, Corvette
            let top = self.car.p(42); let k = van.unwrap_or(traffic::MODELS.len() + if top > 280. { 2 } else if top > 210. { 1 } else { 0 }); let size = traffic::size(&self.makes[k].0); let id = self.traffic.adopt(r, &*self.world, (k, 0, size), at, z, mulk(z, police::FRESH), vec![], false); self.join(id);
        } } }
        self.hud.patrols = self.traffic.cars.iter().filter(|c| known.contains(&c.model) && !c.led && !c.dead).map(|c| c.pos).collect(); self.hud.cops = self.police.cops.iter().map(|c| c.car.pos).collect(); self.wails();
    }
    /// All sirens that are heard now
    pub fn wails(&mut self) {
        let mut cars: Vec<sound::Wail> = self.traffic.cars.iter().filter(|c| c.siren.is_some()).map(|c| (c.id, c.pos, c.vel(), self.duty_of(self.kinds[c.model].0))).collect(); if let Some(h) = &self.siege.copter { cars.push((siege::COPTER, h.pos, h.vel, 4)); } if self.wail.is_some() { cars.push((1, self.car.pos, self.car.vel, self.duty())); } if let Some(s) = &self.sound { s.sirens(cars); }
    }
    /// What is said during a chase, in the game's words: the order for its first 7 s, then only a countdown (getting away, caught, too far from the car left with Shift). Which of `CHASE`, and its number
    fn said(&self) -> Option<(usize, f64)> { let p = &self.police; if !p.chase { return None; } let left = |k: f64| (10. * (1. - k)).ceil().max(1.); let (gap, out) = p.outside(); let [held, away] = p.state(); if out > 0. { Some((4, left(out))) } else if gap > police::CLOSE { Some((3, 0.)) } else if away > 0. { Some((1, left(away))) } else if held > 0. { Some((2, left(held))) } else { p.orders().then_some((0, 0.)) } }
    /// Beyond the original: the level the chase has just reached
    fn risen(&self) -> Option<String> { (self.siege.heat.news > 0.).then(|| dsf::lang::say(&format!("Felony level {}", self.siege.heat.level))) }
    /// The same on the game's own panels, with what an escape pays now; away from the car the game takes that number off
    pub fn hunt(&self) -> Option<dsf::hud::dare::Task> { if let Some((n, _)) = self.police.told { let id = if n == News::Caught { 231166 } else { 231165 }; return Some(dsf::hud::dare::Task { says: Some(self.playing.word(id)), pays: (n == News::Escaped).then(|| self.police.pays()), ..Default::default() }); } if !self.police.chase { return None; } let says = self.said().map(|(k, n)| self.playing.word(dsf::hud::dare::CHASE[k]).replace("%d", &n.to_string()).replace("%S", &n.to_string())).or_else(|| self.risen()); Some(dsf::hud::dare::Task { says, pays: Some(self.police.pays()).filter(|_| self.police.outside().1 == 0.), ..Default::default() }) }
    /// In a line of ours, when the game's page cannot be read
    pub fn pressing(&self) -> Option<String> { if self.hud.tasks() { return None; } let (k, n) = self.said()?; Some(match k { 0 => "LOSE THE COPS".into(), 1 => format!("LEAVING THE CHASE IN {n}"), 2 => format!("CAUGHT IN {n}"), 3 => "BACK TO THE CHASE".into(), _ => format!("BACK TO THE CHASE: OVER IN {n}") }) }
    /// For pictures: so many police cars at once, close behind
    /// far: so many metres behind instead, standing, as the original makes them (chase.py)
    pub fn call_police(&mut self, n: usize, far: f64) {
        self.loud[5] = 1.; self.police.begin(); for i in 0..n { let k = traffic::MODELS.len() + i % traffic::COPS.len(); let Some(r) = &self.roads else { return }; let c = &self.car; let at = add(add(c.pos, c.z, if far > 0. { -far - 20. * i as f64 } else { -9. - 7. * (i / 2) as f64 }), c.x, if i % 2 == 0 { 2.2 } else { -2.2 }); let (z, vel) = (c.z, if far > 0. { [0.; 3] } else { c.vel }); let id = self.traffic.adopt(r, &*self.world, (k, 0, traffic::size(&self.makes[k].0)), at, z, vel, vec![], false); self.join(id); }
    }
}
