//! Police in the city: patrol cars in the traffic, and what a chase does to them, the sound and the screen. The rules and the driving: police.rs.
use crate::*; use dsf::police::{self, Cop, News};

impl Game {
    /// Every step of the physics
    pub fn pursue(&mut self) {
        for (id, force, at, vel) in std::mem::take(&mut self.met) {
            let c = &self.car; let front = dot(sub(at, c.pos), c.z) > (c.hi[2] - c.lo[2]) * 0.28; let news = self.police.crash(force, front, len(c.vel) > len(vel)); if news == Some(News::Chase) { self.join(id); } self.tell_news(news);
        }
        if self.above.is_none() && self.studio.is_none() { let news = self.police.watch(self.car.pos, self.car.speed().abs(), STEP); if news.is_some() { self.stand_down(); } self.tell_news(news); }
        for t in self.traffic.cars.iter_mut().filter_map(|c| c.siren.as_mut()).chain(self.wail.as_mut()) { *t += STEP; }
        if self.police.cops.is_empty() { return; } let Some(roads) = &self.roads else { return }; let mut out = self.police.lost(self.car.pos);
        for i in 0..self.police.cops.len() {
            let id = self.police.cops[i].id; let Some(o) = self.traffic.cars.iter_mut().find(|c| c.id == id) else { out.push(id); continue }; if self.hurt.get(&id).is_some_and(|d| d.total >= 1.) { o.dead = true; out.push(id); continue; }
            let input = self.police.drive(i, roads, &self.car); let c = &mut self.police.cops[i]; if c.over > 3. { out.push(id); continue; } let (push, turn) = o.shoved(); c.car.vel = add(c.car.vel, push, 1.); c.car.ang = add(c.car.ang, c.car.y, turn);
            c.car.step(&*self.world, input); for b in &c.car.blows { let way = add(add(mulk(c.car.x, b.1[0]), c.car.y, b.1[1]), c.car.z, b.1[2]); o.hurt(c.car.world(add(b.0, c.car.com, -1.)), way, b.2 * 0.5, b.3); } let up = self.kinds[o.model].1.hub_y - o.size.wheel; o.lead(&c.car, up, input); o.siren.get_or_insert(0.);
        }
        for id in out { self.police.cops.retain(|c| c.id != id); if let Some(o) = self.traffic.cars.iter_mut().find(|c| c.id == id) { o.free(); } }
    }
    fn join(&mut self, id: u64) { let Some(o) = self.traffic.cars.iter().find(|c| c.id == id).cloned() else { return }; if self.police.cops.iter().any(|c| c.id == id) { return; } let drive = self.makes[o.model].0.clone(); let car = self.seated(&drive, &o); self.police.cops.push(Cop::new(id, car)); if let Some(o) = self.traffic.cars.iter_mut().find(|c| c.id == id) { o.led = true; } }
    /// The police cars become ordinary ones again
    pub fn stand_down(&mut self) { self.police.end(); for c in std::mem::take(&mut self.police.cops) { if let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == c.id) { o.free(); } } }
    fn tell_news(&mut self, news: Option<News>) {
        let Some(n) = news else { return }; let text = match n { News::Warned => "The police warn you", News::Chase => "The police are after you: get 100 m away for 10 s", News::Escaped => "You got away", News::Caught => "Caught" }; self.toast = (text.into(), 4.);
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
        let on = self.loud[5] > 0. && self.kinds.len() >= traffic::FIXED; self.traffic.cops = if on { traffic::COPS.len() } else { 0 }; if !on && self.police.chase { self.stand_down(); }
        if self.police.chase && self.above.is_none() { let (eye, dir) = self.sight; let seen = |p: V3| { let d = sub(p, eye); dot(d, dir) > len(d) * 0.5 }; if let (Some(r), true) = (&self.roads, self.traffic.cars.len() < dsf::city::CROWD / 2) { if let Some((at, z)) = self.police.wants(r, self.car.pos, self.damage.total, &seen) {
            // the faster the player's car, the faster theirs: Crown Victoria, Charger, Corvette
            let top = self.car.p(42); let k = traffic::MODELS.len() + if top > 280. { 2 } else if top > 210. { 1 } else { 0 }; let size = traffic::size(&self.makes[k].0); let id = self.traffic.adopt(r, &*self.world, (k, 0, size), at, z, mulk(z, police::FRESH), vec![], false); self.join(id);
        } } }
        let known = traffic::MODELS.len()..traffic::FIXED; self.hud.patrols = self.traffic.cars.iter().filter(|c| known.contains(&c.model) && !c.led && !c.dead).map(|c| c.pos).collect(); self.hud.cops = self.police.cops.iter().map(|c| c.car.pos).collect(); let mut cars: Vec<sound::Wail> = self.traffic.cars.iter().filter(|c| c.siren.is_some()).map(|c| (c.id, c.pos, c.vel(), self.duty_of(self.kinds[c.model].0))).collect(); if self.wail.is_some() { cars.push((1, self.car.pos, self.car.vel, self.duty())); } if let Some(s) = &self.sound { s.sirens(cars); }
    }
    /// What stands under the map during a chase; far enough from everybody it counts down
    pub fn pressing(&self) -> Option<String> { if !self.police.chase { return None; } let away = self.police.state()[1]; Some(if away > 0. { format!("LEAVING THE CHASE IN {}", (10. * (1. - away)).ceil().max(1.)) } else { "LOSE THE COPS".into() }) }
    /// For pictures: so many police cars at once, close behind
    pub fn call_police(&mut self, n: usize) {
        self.loud[5] = 1.; self.police.begin(); for i in 0..n { let k = traffic::MODELS.len() + i % traffic::COPS.len(); let Some(r) = &self.roads else { return }; let c = &self.car; let at = add(add(c.pos, c.z, -9. - 7. * (i / 2) as f64), c.x, if i % 2 == 0 { 2.2 } else { -2.2 }); let (z, vel) = (c.z, c.vel); let id = self.traffic.adopt(r, &*self.world, (k, 0, traffic::size(&self.makes[k].0)), at, z, vel, vec![], false); self.join(id); }
    }
}
