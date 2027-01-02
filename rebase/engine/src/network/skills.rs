//! What a player can do online only, in the city: another car on the spot, an impulse from Shift against another player, a
//! new car where he looks; and Shift itself into a car of the host's traffic. The rules are in `dsf::online::skills`. A guest
//! asks first: the host keeps his own count of everybody's charge and knows which cars there are. In free play only: the
//! races lock Shift and, in Sprint Race, the others too. Not there: taking a player's car, which no level opens, and the
//! levels themselves: until they are there, the three others are open to everybody.
use super::*;
use crate::menu::{Board, Duty};
use dsf::{boost::Online, online::{skills::{self, bar, Ask, Charge, Lock, Push, Say, Skill, Wish}}, shift::Stage};

/// m/s of an impulse of full strength, and how much of it lifts the car. Both are in the engine: a guess
const PUSH: f64 = 18.;
const LIFT: f64 = 0.25;
/// A player so near to the middle of the view is meant, metres on the ground. A guess
const AIM: f64 = 9.;
/// The host's count for a guest may be so much behind
const SLACK: f64 = 2.;
/// Longer nobody waits for an answer
const WAIT: f64 = 3.;
/// Two cars to change between. The game lets the player choose some in its garage; the page is not there
const OTHER: [u32; 2] = [62, 173];

#[derive(Default)]
pub struct Skills {
    /// By the number in the room; a guest has only his own
    charge: [Charge; PLAYERS],
    lock: Lock,
    /// A wish that was not answered yet, and for how long
    asked: Option<(Ask, f64)>,
    n: u8,
    last: Option<Instant>,
    /// How often somebody pushed this player
    pushed: u32,
    /// Cars of the traffic that changed hands: taken here, or given to a guest
    taken: u32,
    /// What he drove alone
    own: u32,
}
impl Skills { pub fn of(own: u32) -> Self { Skills { own, ..Default::default() } } }

impl Game {
    /// Shift is there alone, and online in free play with enough in the bar
    pub fn net_up(&self) -> bool { self.net.as_ref().is_none_or(|s| s.placed && s.race.is_none() && self.boost.points >= bar::RISE) }
    fn net_high(&self) -> Option<&dsf::shift::Shift> { self.above.as_ref().map(|a| &a.shift).filter(|s| s.stage == Stage::Above) }
    /// The player under the cross: only from the lowest height (zapattack.lua: level 1)
    fn net_aimed(&self) -> Option<u8> {
        let (s, a) = (self.net.as_ref()?, self.net_high().filter(|a| a.level == 0)?);
        let far = |o: &&Other| (o.pos[0] - a.spot[0]).hypot(o.pos[2] - a.spot[2]);
        s.players().filter(|o| far(o) < AIM).min_by(|a, b| far(a).total_cmp(&far(b))).map(|o| (o.id & 0xff) as u8)
    }

    pub(super) fn net_skills_turn(&mut self) -> Res<()> {
        let (aimed, up) = (self.net_aimed(), self.above.is_some());
        let Some(s) = &mut self.net else { return Ok(()) };
        let dt = s.skills.last.replace(Instant::now()).map_or(0., |t| t.elapsed().as_secs_f64()).min(1.);
        self.boost.online = match self.boost.online { o @ Online::Up(_) if up => o, _ if up => Online::Up(0.), _ => Online::Drives };
        let (host, me) = (s.room.host(), s.room.slot().unwrap_or(0) as usize);
        let here = s.room.seen();
        for (k, c) in s.skills.charge.iter_mut().enumerate() {
            if k != me && here[k].is_none() { *c = Charge::default(); } else if s.race.is_none() { c.step(dt); }
        }
        s.skills.lock.step(aimed, dt);
        let (asks, says) = (s.room.asked(), s.room.said());
        if host { for (k, a) in asks { let yes = self.net_grants(k, a.what)?; if let Some(s) = &mut self.net { s.room.say(k, Say::Answer { n: a.n, yes }); } } }
        for say in says {
            match say {
                Say::Pushed(p) => self.net_pushed(p),
                Say::Answer { n, yes } => {
                    let Some(s) = &mut self.net else { return Ok(()) };
                    let Some((a, _)) = s.skills.asked.take_if(|a| a.0.n == n) else { continue };
                    if yes { self.net_does(a.what)?; } else { if !matches!(a.what, Wish::Into { .. }) { s.skills.charge[me].fill(); } self.net_refused("That is not possible now"); }
                }
            }
        }
        let Some(s) = &mut self.net else { return Ok(()) };
        if let Some(a) = &mut s.skills.asked { a.1 += dt; if a.1 > WAIT { s.skills.asked = None; } }
        // from Shift a guest looks at the host's cars like at his own: there they are chosen and lit
        if !host {
            self.traffic.cars.clear();
            if up { self.traffic.cars.extend(s.others.extract_if(.., |o| o.id >> 32 != 128)); }
        }
        // the bar is empty: back into the own car
        if self.net_high().is_some() && self.boost.points <= 0. { self.home()?; }
        Ok(())
    }

    /// The host: may that guest do it? What others have to notice is done at once
    fn net_grants(&mut self, k: u8, what: Wish) -> Res<bool> {
        let Some(s) = &mut self.net else { return Ok(false) };
        let here = s.room.seen();
        let charge = &mut s.skills.charge[k as usize];
        let skill = match what { Wish::Swap => Some(Skill::Swap), Wish::Impulse { .. } => Some(Skill::Impulse), Wish::Spawn { .. } => Some(Skill::Spawn), Wish::Into { .. } => None };
        if s.race.is_some() || skill.is_some() && !charge.ready_in(SLACK) { return Ok(false); }
        match what {
            Wish::Swap => {}
            Wish::Impulse { to, .. } if to == k || to != 0 && here[to as usize].is_none() => return Ok(false),
            Wish::Impulse { to, lock, way } => {
                let (power, hurt) = skills::impulse(lock);
                let p = Push { from: k, power, hurt, way };
                charge.fire(Skill::Impulse, false);
                if to == 0 { self.net_pushed(p); } else { s.room.say(to, Say::Pushed(p)); }
                return Ok(true);
            }
            Wish::Spawn { .. } => self.net_left(k)?,
            Wish::Into { car } => {
                let free = |o: &&Other| o.id == car as u64 && !o.led && !o.dead && o.siren.is_none() && o.tow.is_none();
                let Some(id) = self.traffic.cars.iter().find(free).map(|o| o.id) else { return Ok(false) };
                self.net_left(k)?;
                self.traffic.release(id);
                if let Some(s) = &mut self.net { s.skills.taken += 1; }
            }
        }
        if let (Some(w), Some(s)) = (skill, &mut self.net) { s.skills.charge[k as usize].fire(w, false); }
        Ok(true)
    }
    /// The car that a guest leaves joins the traffic where he was last
    fn net_left(&mut self, k: u8) -> Res<()> {
        let Some(c) = self.net.as_ref().and_then(|s| s.room.latest(k)) else { return Ok(()) };
        let Ok(kind) = self.kind(c.drives as u32, 0) else { return Ok(()) };
        let drive = &self.makes[kind].0;
        let (size, paint) = (traffic::size(drive), (c.paint as usize).min(self.kinds[kind].1.paints.len().saturating_sub(1)));
        if kind >= traffic::FIXED { self.traffic.learn(kind, drive); }
        if let Some(r) = self.roads.as_ref().filter(|_| self.traffic.cars.len() + 1 < dsf::city::CROWD / 4) {
            self.traffic.adopt(r, &*self.world, (kind, paint, size), c.pos, c.z, c.vel, vec![], false);
        }
        Ok(())
    }

    /// The own wish: the host does it, a guest asks
    fn net_wishes(&mut self, what: Wish) -> Res<()> {
        let host = !self.guest();
        let Some(s) = &mut self.net else { return Ok(()) };
        if host { return self.net_does(what); }
        if s.skills.asked.is_some() { return Ok(()); }
        s.skills.n = s.skills.n.wrapping_add(1);
        let a = Ask { n: s.skills.n, what };
        s.skills.asked = Some((a, 0.));
        s.room.ask(a);
        Ok(())
    }
    /// What changes here when it is allowed
    fn net_does(&mut self, what: Wish) -> Res<()> {
        match what {
            Wish::Swap => {
                let own = self.net.as_ref().map_or(0, |s| s.skills.own);
                let to = [own, OTHER[0], OTHER[1]].into_iter().find(|id| *id != 0 && *id != self.id).unwrap_or(OTHER[0]);
                let (vel, ang, fast) = (self.car.vel, self.car.ang, self.car.speed());
                // in Shift it goes on above, with another car below
                let above = self.above.take();
                let done = self.choose(to, 0);
                self.above = above;
                done?;
                (self.car.vel, self.car.ang) = (vel, ang);
                if fast > 1. { self.car.rolling(fast, 1); self.car.launched(); self.car.vel = vel; }
                self.net_sound("ZAP_ZapIn_OneShot");
                Ok(())
            }
            Wish::Impulse { to, lock, way } => {
                // a guest's impulse is on its way already
                if self.guest() { return Ok(()); }
                let (power, hurt) = skills::impulse(lock);
                if let Some(s) = &mut self.net { s.room.say(to, Say::Pushed(Push { from: 0, power, hurt, way })); }
                Ok(())
            }
            Wish::Spawn { at } => {
                let Some(way) = self.above.as_ref().map(|a| a.shift.dir()) else { return Ok(()) };
                let id = self.net.as_ref().map(|s| s.skills.own).filter(|k| *k != 0).unwrap_or(OTHER[1]);
                let kind = self.kind(id, 0)?;
                let drive = &self.makes[kind].0;
                if kind >= traffic::FIXED { self.traffic.learn(kind, drive); }
                let Some(r) = &self.roads else { return Ok(()) };
                let new = self.traffic.adopt(r, &*self.world, (kind, 0, traffic::size(drive)), at, norm([way[0], 0., way[2]]), [0.; 3], vec![], false);
                self.take_over(new)
            }
            Wish::Into { car } => {
                let id = self.traffic.cars.iter().find(|o| o.id & 0x7fff_ffff == car as u64).map(|o| o.id);
                let Some(id) = id else { return Ok(()) };
                if let Some(s) = &mut self.net { s.skills.taken += 1; }
                self.take_over(id)
            }
        }
    }
    fn net_pushed(&mut self, p: Push) {
        let Some(s) = self.net.as_mut().filter(|s| s.race.is_none()) else { return };
        s.skills.pushed += 1;
        let to = norm(add([p.way[0], 0., p.way[2]], [0., 1., 0.], LIFT));
        self.car.vel = add(self.car.vel, to, p.power * PUSH);
        self.damage.total = (self.damage.total + p.hurt).min(1.);
        self.jolt = 1.;
        self.net_sound("HUD_Online_ZapAttack_PlayerPush");
        self.toast = (format!("Player {} pushed you", p.from + 1), 3.);
    }
    fn net_sound(&self, name: &str) { if let Some(s) = &self.sound { s.ui(dsf::wwise::hash(name)); } }
    fn net_refused(&mut self, why: &str) { self.net_sound("HUD_Online_Weapons_Unavailable"); self.toast = (why.into(), 2.); }
    /// Is the charge there? It is used from now on
    fn net_fires(&mut self, what: Skill, failed: bool) -> bool {
        let Some(s) = self.net.as_mut().filter(|s| s.race.is_none() && s.skills.asked.is_none()) else { return false };
        let me = s.room.slot().unwrap_or(0) as usize;
        let c = &mut s.skills.charge[me];
        let ready = c.ready();
        if ready { c.fire(what, failed); } else { self.net_refused("Not charged yet"); }
        ready
    }

    /// The key of the vehicle change: in the car another one, in Shift a new one where the player looks
    pub fn net_skill(&mut self) -> Res<()> {
        let Some(s) = &self.net else { return Ok(()) };
        if s.race.is_some() || !s.placed { return Ok(()); }
        if self.above.is_none() {
            if self.damage.total >= 1. { self.net_refused("That is not possible now"); return Ok(()); }
            return if self.net_fires(Skill::Swap, false) { self.net_wishes(Wish::Swap) } else { Ok(()) };
        }
        let Some(spot) = self.net_high().filter(|a| a.level < 2).map(|a| a.spot) else { return Ok(()) };
        let free = !self.traffic.cars.iter().chain(&self.net.as_ref().map_or(&[][..], |s| &s.others)[..]).any(|o| len(sub(o.pos, spot)) < 5.);
        let Some(g) = self.world.ground(spot[0], spot[2], spot[1] + 2.).filter(|_| free) else { self.net_refused("No room for another car"); return Ok(()) };
        if self.net_fires(Skill::Spawn, false) { self.net_wishes(Wish::Spawn { at: [spot[0], g.h, spot[2]] })?; }
        Ok(())
    }
    /// The key of Shift above the city. True: it has done something already
    pub fn net_shift(&mut self) -> Res<bool> {
        let Some(s) = &self.net else { return Ok(false) };
        let Some((way, pick)) = self.net_high().map(|a| (a.dir(), a.pick)) else { return Ok(false) };
        if let Some(to) = self.net_aimed() {
            let lock = s.skills.lock;
            self.net_impulse(to, if lock.on == Some(to) { lock.much() } else { 0. }, way)?;
            return Ok(true);
        }
        // the host's own cars are taken as alone
        match pick.filter(|id| self.guest() && *id != dsf::shift::OWN) {
            Some(id) => { self.net_wishes(Wish::Into { car: (id & 0x7fff_ffff) as u32 })?; Ok(true) }
            None => Ok(false),
        }
    }
    pub fn net_impulse(&mut self, to: u8, lock: f64, way: V3) -> Res<()> {
        if self.net_fires(Skill::Impulse, false) { self.net_wishes(Wish::Impulse { to, lock, way: norm(way) })?; }
        Ok(())
    }

    /// The charge beside what the city has to say otherwise
    pub(super) fn net_skills_duty(&self, mut d: Duty) -> Duty {
        let Some(s) = self.net.as_ref().filter(|s| s.placed) else { return d };
        let c = &s.skills.charge[s.room.slot().unwrap_or(0) as usize];
        if !c.ready() {
            if d.board.is_none() { d.board = Some(Board { title: "Abilities".into(), text: "Charging".into(), bar: Some((c.part(), false)), ..Default::default() }); }
        } else if d.word.is_none() {
            d.word = Some(match (self.net_aimed(), self.above.is_some()) {
                (Some(_), _) => (self.controls.name(Action::Shift), "Push this player".into()),
                (_, true) => (self.controls.name(Action::Hint), "A new car here".into()),
                _ => (self.controls.name(Action::Hint), "Change the car".into()),
            });
        }
        d
    }
    pub(super) fn net_skill_stat(&self, key: &str) -> Option<f64> {
        let s = self.net.as_ref()?;
        let me = s.room.slot().unwrap_or(0) as usize;
        Some(match key {
            "charge" => s.skills.charge[me].part(),
            "ready" => s.skills.charge[me].ready() as u8 as f64,
            "pushed" => s.skills.pushed as f64,
            "taken" => s.skills.taken as f64,
            "above" => self.above.is_some() as u8 as f64,
            "id" => self.id as f64,
            // cars that somebody left and that are none of the usual ones
            "left" => s.others.iter().chain(&self.traffic.cars).filter(|o| o.model >= traffic::FIXED && o.id >> 32 != 128).count() as f64,
            _ => return None,
        })
    }
}
