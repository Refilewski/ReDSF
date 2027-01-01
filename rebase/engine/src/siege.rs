//! What a chase may have beyond the original: felony levels, roadblocks (rules: heat.rs) and the helicopter (copter.rs). Each is a switch of beyond.rs, off at first.
use crate::*; use dsf::{beyond, copter::{self, Copter}, heat::{self, Block, Heat}, police};

/// The helicopter in the sky and its number among the shapes of `folk`. ID: its number for the drawing
#[derive(Default)] pub struct Siege { pub heat: Heat, pub blocks: Vec<Block>, pub copter: Option<Copter>, pub shape: Option<usize>, /* how long the chase lasts, and the helicopter stays */ time: f64, stays: f64, /* hits on other cars since the last picture */ pub hits: u32 }
pub const COPTER: u64 = 1 << 43 | 1;
/// The helicopter comes so long after the start, with levels from this one on; its fuel lasts so long; it comes again after that
const COMES: f64 = 40.; const LEVEL: u8 = 3; const STAYS: f64 = 75.; const AGAIN: f64 = 60.;
/// The van that helps from level 4 on (the mod's number)
const VAN: u32 = 118;
/// ASYM Desanne, plain and as a taxi (vehiclestats.lua: not for the player)
const HIDDEN_CARS: [u32; 2] = [266, 268];

impl Game {
    /// Once a picture, before new police cars are thought of
    pub fn siege(&mut self, dt: f64) {
        let on = |i| self.beyond.on(i) && self.loud[5] > 0. && self.kinds.len() >= traffic::FIXED && self.studio.is_none() && !self.in_event(); let (levels, blocks, fly) = (on(beyond::FELONY), on(beyond::BLOCKS), on(beyond::COPTER)); let hits = std::mem::take(&mut self.siege.hits);
        let me = self.car.pos; let down = self.above.is_none(); let chase = self.police.chase;
        if !levels { (self.police.most, self.siege.heat.level) = (0, 0); }
        else if chase {
            if self.siege.heat.level == 0 { self.police.worth = 0.; } let h = &mut self.siege.heat; for _ in 0..hits { h.hit(Some(&mut self.police.worth)); } let up = if down && self.police.state()[1] == 0. { h.grow(&mut self.police.worth, dt) } else { h.news = (h.news - dt).max(0.); false }; let l = h.level.max(1); h.level = l; self.police.most = heat::CARS[l as usize - 1];
            if up { if let Some(s) = &self.sound { s.ui(dsf::wwise::hash("Veh_Cop_Siren_Warning_Oneshot")); } }
        } else {
            self.police.most = 0; for _ in 0..hits { self.siege.heat.hit(None); } let fast = self.car.speed().abs(); let seen = self.traffic.cars.iter().any(|c| traffic::POLICE.contains(&c.model) && !c.led && !c.dead && len(sub(c.pos, me)) < heat::SEES);
            if down && !self.police.seized && self.police.told.is_none() && self.siege.heat.watch(seen && self.duty() == 0, fast, dt) { self.police.begin(); self.police.worth = 0.; self.tell_news(Some(police::News::Chase)); }
        }
        self.siege.time = if chase { self.siege.time + dt } else { 0. }; self.barricade(blocks && chase && down, levels, dt); self.above_him(fly && chase, levels, dt);
    }
    fn barricade(&mut self, on: bool, levels: bool, dt: f64) {
        let me = self.car.pos;
        for mut b in std::mem::take(&mut self.siege.blocks) {
            b.cars.retain(|id| self.traffic.cars.iter().any(|c| c.id == *id)); if on && !b.done(me, dt) { for c in self.traffic.cars.iter_mut().filter(|c| b.cars.contains(&c.id)) { c.waits(); } self.siege.blocks.push(b); continue; }
            // over: those who are still whole come after him, the others stay or drive away
            for id in b.cars { let hurt = self.hurt.get(&id).is_some_and(|d| d.total >= 1.); let Some(o) = self.traffic.cars.iter_mut().find(|c| c.id == id) else { continue }; if hurt { o.siren = None; continue; } o.dead = false; if on && len(sub(o.pos, me)) < 300. && self.police.cops.len() < self.police.cars() { self.join(id); } else { o.free(); } }
        }
        if !on || !self.siege.blocks.is_empty() || len([self.car.vel[0], 0., self.car.vel[2]]) < 8. { return; }
        if let Some(halves) = self.siege.heat.block(levels, dt) { if !self.block(halves) { self.siege.heat.again(); } }
    }
    /// Puts a roadblock before him. False: no place for it
    pub fn block(&mut self, halves: usize) -> bool {
        let Some(roads) = &self.roads else { return false }; let me = self.car.pos; let v = [self.car.vel[0], 0., self.car.vel[2]]; let way = if len(v) > 3. { v } else { self.car.z }; let Some((at, all)) = heat::places(roads, me, way, halves) else { return false }; if !(140. ..380.).contains(&len(sub(at, me))) { return false; } // closer, round a corner: he would see them appear; further the traffic takes cars away
        self.traffic.cars.retain(|c| c.led || c.tow.is_some() || len(sub(c.pos, at)) > heat::CLEAR); let fast = self.car.p(42) > 210.; let mut cars = vec![];
        for (i, (p, z)) in all.into_iter().enumerate() { let k = traffic::MODELS.len() + if fast && i % 2 == 0 { 1 } else { 0 }; let id = self.traffic.adopt(roads, &*self.world, (k, 0, traffic::size(&self.makes[k].0)), p, z, [0.; 3], vec![], true); if let Some(o) = self.traffic.cars.iter_mut().find(|c| c.id == id) { o.siren = Some(0.); } cars.push(id); }
        self.siege.blocks.push(Block::new(cars, at)); true
    }
    fn above_him(&mut self, on: bool, levels: bool, dt: f64) {
        // whom it looks for: the hunted car, also when he has left it with Shift
        let (he, v) = match self.police.hunted.and_then(|h| self.traffic.cars.iter().find(|c| c.id == h.0)) { Some(o) => (o.pos, o.vel()), None => (self.car.pos, self.car.vel) };
        let s = &mut self.siege; s.stays -= dt; let due = on && s.copter.is_none() && s.stays < -AGAIN.min(s.time) && if levels { s.heat.level >= LEVEL } else { s.time > COMES };
        if due { self.fly_in(he, v); }
        let s = &mut self.siege; if let Some(c) = &mut s.copter { if (!on || s.stays <= 0.) && !c.leaves { c.leaves = true; if on { self.toast = ("The helicopter is out of fuel".into(), 3.); } if let Some(s) = &self.sound { s.cry(COPTER, c.pos, sound::LEAVES); } } c.step(&*self.world, he, v, dt.min(0.05)); if c.gone(he) { s.copter = None; } }
        self.police.eye = on && self.siege.copter.as_ref().is_some_and(|c| !c.leaves && c.seen);
    }
    /// A helicopter for somebody at that place, from the side he comes from. Also for missions
    pub fn fly_in(&mut self, he: V3, v: V3) {
        if self.siege.shape.is_none() { match copter::figure().and_then(|f| Ok((dsf::carmodel::Model::person(&f)?, f))) { Ok((mut m, f)) => { m.reaches([-5., -1.4, -7.], [5., 2., 5.]); self.siege.shape = Some(self.folk.len()); self.folk.push((f, m)); } Err(e) => { dsf::log!("the helicopter: {e}"); return; } } }
        let from = if len(v) > 3. { norm([-v[0], 0., -v[2]]) } else { [0., 0., 1.] }; self.siege.copter = Some(Copter::new(he, from)); self.siege.stays = STAYS;
    }
    /// The hidden cars of the game's files among the traffic, or not. They are read when the switch is turned on
    pub fn guests(&mut self) {
        let on = self.beyond.on(beyond::HIDDEN) && self.kinds.len() >= traffic::FIXED && self.studio.is_none() && !self.in_event(); if on != self.traffic.guests.is_empty() { return; }
        let mut all = vec![]; if on { for car in HIDDEN_CARS { match self.kind(car, 0) { Ok(k) => { self.traffic.learn(k, &self.makes[k].0); all.push((k, traffic::size(&self.makes[k].0), self.kinds[k].1.paints.len())); } Err(e) => { dsf::log!("the hidden car {car}: {e}"); self.beyond.flip(beyond::HIDDEN); return; } } } } self.traffic.guests = all;
    }
    /// Which car comes next on a high level: now and then the van
    pub fn helper(&mut self) -> Option<usize> { if self.siege.heat.level < 4 || self.police.cops.len() % 3 != 2 { return None; } self.kind(VAN, 0).map_err(|e| dsf::log!("the van of the police: {e}")).ok() }
}
