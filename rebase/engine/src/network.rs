//! Free play and races. Guests render the host's traffic and never spawn a second
//! set. Local collision response does not give a peer write access to our AI.
mod race;
mod skills;
use super::*;
use dsf::online::{blow::{Blow, Felt, Moved, Struck, MOST}, Beacon, Car as Pose, Endpoint, Identity, Room, LEFT, LIMIT, MOST_LEFT, PLAYERS, PORTS, Search};
use dsf::traffic::{self, Other};

pub struct Session {
    room: Room,
    placed: bool,
    pub others: Vec<Other>,
    /// Of a game on the local network
    beacon: Option<Beacon>,
    pub race: Option<race::Played>,
    pub skills: skills::Skills,
    /// How many races there were
    games: u16,
    /// How the last race ended: the order of all, the own points, its rounds. For tests
    ended: [f64; 3],
    /// Of a test: seconds from gate to gate, and the last one
    jumps: Option<(f64, Instant)>,
    felt: Felt,
    struck: Struck,
    /// Cars that this one struck, by the numbers of their drivers
    moved: [Moved; PLAYERS],
    /// Since when this session is there, and when blows were told last
    since: Instant,
    told: f64,
    /// So many blows were sent, and taken from others
    blows: [u32; 2],
}
impl Session {
    /// The cars of the other players
    fn players(&self) -> impl Iterator<Item = &Other> { self.others.iter().filter(|o| o.id >> 32 == 128) }
}

/// number: the one of its car in the game
fn street(o: &Other, number: u32) -> Option<Pose> {
    if !(100..=0x7fff_ffff).contains(&o.id) { return None; }
    let (model, drives) = if o.model < traffic::FIXED { (o.model as u8 + 1, 0) } else { (LEFT, number as u16) };
    Some(Pose { id: o.id as u32, model, paint: o.paint as u8,
        lamps: o.brake as u8 | (o.siren.is_some() as u8) << 2, pos: o.pos, vel: o.vel(),
        z: o.z, up: o.y, steer: o.steer, spin: wrap(o.spin), drives })
}

impl Game {
    pub fn network_start(&mut self, endpoint: Endpoint) -> Res<()> {
        if self.local.is_some() || self.in_event() || self.in_mission() || self.vr || self.net.is_some() {
            return Err("Direct connections require free play".into());
        }
        let identity = Identity::active()?;
        let own = self.id;
        if self.id != 62 || self.body != 0 { self.choose(62, 0)?; }
        // the courses of the races need the scripts; to read them later would take too long for the others
        if let Err(e) = self.open_dares() { dsf::log::note(&format!("no races in this game: {e}")); }
        let room = Room::open(endpoint, identity)?;
        if !room.host() {
            self.stand_down();
            self.traffic.cars.clear();
        }
        self.net = Some(Session { placed: room.host(), room, others: vec![], beacon: None, race: None, skills: skills::Skills::of(own), games: 0, ended: [0.; 3], jumps: None,
            felt: Felt::default(), struck: Struck::default(), moved: Default::default(), since: Instant::now(), told: 0., blows: [0; 2] });
        Ok(())
    }

    /// A game for the local network: others find it in their menus
    pub fn lan_host(&mut self) -> Res<()> {
        let beacon = Beacon::open(&PORTS)?;
        self.network_start(Endpoint::Host((std::net::Ipv4Addr::UNSPECIFIED, 0).into()))?; // the answer names the port
        if let Some(s) = &mut self.net { s.room.near = true; s.beacon = Some(beacon); }
        Ok(())
    }
    pub fn lan_join(&mut self, id: u32) -> Res<()> {
        let at = self.lan.as_ref().and_then(|l| l.games.iter().find(|g| g.id == id)).map(|g| g.at);
        self.network_start(Endpoint::Join(at.ok_or_else(|| dsf::lang::say("This game is no longer there"))?))
    }
    /// How many play, with this one
    pub fn together(&self) -> usize {
        self.net.as_ref().map_or(1, |s| if s.room.host() { s.room.connected() + 1 } else {
            s.players().count() + 1 })
    }

    pub fn guest(&self) -> bool { self.net.as_ref().is_some_and(|s| !s.room.host()) }

    pub fn network_turn(&mut self) -> Res<()> {
        // Games are looked for only while the list is on the screen
        if self.net.is_none() && self.menu.seeking() {
            if self.lan.is_none() { self.lan = Some(Search::open(&PORTS)?); }
            if let Some(l) = &mut self.lan { l.turn(); }
        } else { self.lan = None; }
        let own = self.net_pose();
        let Some(s) = &mut self.net else { return Ok(()) };
        if let (Some(b), Some(at)) = (&mut s.beacon, s.room.bound()) { b.turn(at.port(), s.room.connected() as u8 + 1); }
        let now = s.since.elapsed().as_secs_f64();
        if now - s.told >= 0.05 {
            s.told = now;
            for b in s.struck.take() { s.room.strike(b); s.blows[0] += 1; }
        }
        // nothing is felt behind a menu
        if self.frozen { s.room.blows.clear(); }
        let mut street_cars = Vec::new();
        if s.room.host() && s.room.connected() != 0 {
            let (cars, mut left) = (&self.traffic.cars, 0);
            street_cars.extend(cars.iter().filter(|o| o.siren.is_some())
                .chain(cars.iter().filter(|o| o.siren.is_none())).filter(|o| { let usual = o.model < traffic::FIXED; left += !usual as usize; usual || left <= MOST_LEFT })
                .filter_map(|o| street(o, self.kinds.get(o.model)?.0)).take(LIMIT - PLAYERS));
        }
        let poses = s.room.turn(own, &street_cars)?;
        if !s.placed {
            let Some(slot) = s.room.slot() else { return Ok(()) };
            s.placed = true;
            let at = add(self.car.pos, self.car.z, -8. * slot as f64);
            self.car.place(&*self.world, at, self.car.heading());
            self.past.forget();
        }
        // a car that is not in this game looks like the first one
        let first = self.kind(62, 0)?;
        let models: Vec<usize> = poses.iter().map(|p| match (p.model, p.drives) {
            (0, 62) => first,
            (0 | LEFT, id) => self.kind(id as u32, 0).unwrap_or(first),
            (m, _) => m as usize - 1,
        }).collect();
        let Some(s) = &mut self.net else { return Ok(()) };
        s.others.clear();
        for (p, model) in poses.into_iter().zip(models) {
            let (Some(kind), Some(make)) = (self.kinds.get(model), self.makes.get(model)) else { continue };
            let paint = (p.paint as usize).min(kind.1.paints.len().saturating_sub(1));
            // Include the model in the render key so slot reuse updates GPU geometry.
            let key = (1u64 << 39) | ((p.model as u64) << 32) | ((p.drives as u64) << 16) | p.id as u64;
            let mut o = Other::acts(key, (model, paint, traffic::size(&make.0)), p.pos,
                [norm(cross(p.up, p.z)), p.up, p.z], p.vel, vec![]);
            o.spin = p.spin;
            o.steer = p.steer;
            o.brake = p.lamps & 1 != 0;
            o.siren = (p.lamps & 4 != 0).then_some(self.car.time);
            s.others.push(o);
        }
        self.net_race_turn(own.pos)?;
        self.net_skills_turn()
    }
    /// The own car as the others get it
    fn net_pose(&self) -> Pose {
        let (c, hub) = (&self.car, self.drive.hub_y);
        Pose { id: 0, model: 0, paint: self.model.paint as u8, lamps: (self.brake > 0.1) as u8,
            pos: add(c.world(mulk(c.com, -1.)), c.y, hub - traffic::size(&self.drive).wheel),
            vel: c.vel, z: c.z, up: c.y, steer: c.steer, spin: wrap(c.wheels[0].spin), drives: self.id as u16 }
    }

    /// The others stand in the way like walls that move. What another player gets of it, his computer is told
    pub fn net_contacts(&mut self) {
        if self.net.is_none() { return; }
        let pose = self.net_pose();
        let Some(s) = &mut self.net else { return };
        let (now, mass) = (s.since.elapsed().as_secs_f64(), self.car.mass);
        for b in std::mem::take(&mut s.room.blows) {
            // as much of it as was not felt here, and never more than a car can take
            let most = MOST * mass;
            let Some(push) = s.felt.rest(b.other, b.push, now) else { continue };
            let push = mulk(push, (most / len(push)).min(1.));
            let at = add(add(add(pose.pos, self.car.x, b.at[0]), pose.up, b.at[1]), pose.z, b.at[2]);
            self.car.struck(at, push, b.mass);
            s.blows[1] += 1;
        }
        for o in &s.others {
            if len(sub(o.pos, self.car.pos)) > 16. { continue; }
            let (mut vel, mut off) = (o.vel(), [0.; 3]);
            let who = (o.id & 0xff) as u8;
            let moved = if o.id >> 32 == 128 { s.moved.get_mut(who as usize) } else { None };
            if let Some(m) = &moved { vel = m.vel(vel, now); }
            let moved = moved.map(|m| { off = m.step(o.vel(), now, STEP); m });
            let hull: Vec<_> = o.hull().iter().map(|p| [p[0] + off[0], p[1] + off[2]]).collect();
            let hit = self.car.bump(&hull, o.pos[1] + 0.2, o.pos[1] + o.size.hi[1] - o.size.lo[1], vel, o.size.mass);
            let (Some((at, push, _)), Some(moved)) = (hit, moved) else { continue };
            moved.push(o.vel(), push, o.size.mass, now);
            let d = sub(sub(at, off), o.pos);
            s.felt.add(who, mulk(push, -1.), now);
            s.struck.add(Blow { other: who, at: [dot(d, o.x), dot(d, o.y), dot(d, o.z)], push, mass });
        }
        self.net_hurt();
    }

    pub fn net_stat(&self, key: &str) -> Option<f64> {
        if key == "games" { return Some(self.lan.as_ref().map_or(0., |l| l.games.len() as f64)); }
        let s = self.net.as_ref()?;
        let players = s.players();
        Some(match key {
            "slot" => s.room.slot().map_or(-1., |i| i as f64),
            "players" => players.count() as f64,
            "traffic" => (s.others.len() - players.count()) as f64,
            "speed" => players.map(|o| len(o.vel()) * 3.6).fold(0., f64::max),
            // the car of the first of them
            "drives" => s.players().next().map_or(0., |o| self.kinds[o.model].0 as f64),
            "struck" => s.blows[0] as f64,
            "blows" => s.blows[1] as f64,
            _ => return self.net_race_stat(key).or_else(|| self.net_skill_stat(key)),
        })
    }
}
