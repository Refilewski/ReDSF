//! Shift inside the game: what happens to the cars, the streets and the time while the player is above. The camera and which car is meant: shift.rs. What of it is the game's and what is ours: WORLD.md, "Shift".
use crate::*; use dsf::{carmodel::Finer, data::Drive, shift::{Hands, Shift, Stage, View, OWN}, traffic::Other};

/// free: seconds without damage after coming back, wreck: how long the car has been a wreck
pub struct Above { pub shift: Shift, hands: Hands, /* what they do with the own car now */ pub auto: Input, /* how brightly the car that is meant is lit, 0-1 */ glow: f64, was: Option<u64> }
/// A thing on the screen: where, in parts of its width and height, and does it lie ahead
pub struct Spot { pub at: [f64; 2], pub ahead: bool }
/// What the screen shows while the player is above. pick: the model of the car that is meant; own: where the own car is; home: the key back to it; keys: higher, lower, as far as there is one
pub struct Sheet { pub level: usize, pub much: f64, pub pick: Option<u32>, pub own: Option<Spot>, pub home: String, pub keys: [Option<String>; 2] }

/// How much the camera of the card narrows, against half the height of the picture. This, the place and the turn of the car were measured in the running game (2026-12-28: its matrix, and six points on the picture that all fit within 3 of 2560 pixels). The same as in car.vert
const SEEN: f64 = 2.;

/// A car that drives calmly is pushed on when the player takes it: at 10 m/s it goes on at 20, at 40 m/s as before (the game's rule)
fn livelier(v: f64) -> f64 { v * (1. + clamp(1. - (v - 10.) / 30., 0., 1.)) }

impl Game {
    /// Supply the original mission goals with the current physical Shift camera.
    fn mission_shift_view(&mut self) {
        let Some(m) = self.missions.as_mut().filter(|m| m.active.is_some()) else { return };
        let (level, stage, eye, target) = self.above.as_ref().map_or((None, 0, [0.; 3], [0.; 3]), |a| {
            let (eye, target, _) = a.shift.view();
            let stage = match a.shift.stage { Stage::Up => 1, Stage::Above => 0, Stage::Down => 2 };
            (Some(a.shift.level), stage, eye, target)
        });
        if let Err(e) = m.shift_view(level, stage, eye, target) {
            static REPORTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !REPORTED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                dsf::log::note(&format!("Mission Shift view: {e}"));
            }
        }
    }
    /// How fast time runs in the city
    pub fn pace(&self) -> f64 { self.above.as_ref().map_or(1., |a| a.shift.pace()) }
    fn seen_now(&mut self) -> View { let s = self.between(); self.watch(&s) }
    /// The key: up, or into the car that is meant. Without one it goes a step lower
    pub fn shift(&mut self) -> Res<()> {
        let Some(a) = &self.above else { return self.rise() }; if a.shift.stage == Stage::Down { return Ok(()); } let (pick, level) = (a.shift.pick, a.shift.level);
        match pick { Some(OWN) => self.home(), Some(id) => self.take_over(id), None if level > 0 => { self.climb(-1); Ok(()) } None => { if let Some(s) = &self.sound { s.ui(dsf::wwise::hash("ZAP_ZapIn_Unavailable")); } self.toast = (format!("Point at a car, or go back to yours with {}", self.controls.name(Action::Home)), 2.5); Ok(()) } }
    }
    /// Where the model of the own car begins: the place the game looks at, 1.4 m from the centre of mass on the Challenger
    pub fn origin(&self) -> V3 { self.car.world(mulk(self.car.com, -1.)) }
    pub fn rise(&mut self) -> Res<()> {
        if self.roads.is_none() { self.toast = ("Shift needs the roads of the game, and they could not be read".into(), 4.); return Ok(()); } if self.fly.is_some() || self.studio.is_some() || self.above.is_some() { return Ok(()); }
        let from = self.seen_now(); let own = self.origin(); self.above = Some(Above { shift: Shift::new(from, own, &*self.world), hands: Hands::default(), auto: Input::default(), glow: 0., was: None }); self.wreck = 0.; self.blink = (0, 0., 0.); self.mission_shift_view(); Ok(())
    }
    pub fn climb(&mut self, by: i32) {
        let Some(a) = &mut self.above else { return }; let was = a.shift.level; if !a.shift.climb(by, self.roads.as_ref(), &*self.world) { return; } let (now, spot) = (a.shift.level, a.shift.spot); if let Some(s) = &self.sound { let top = dsf::shift::LEVELS.len() - 1; s.ui(if now == top { sound::UP_TOP } else if now > was { sound::UP } else if was == top { sound::DOWN_TOP } else { sound::DOWN }); }
        if was > 1 && now == 1 { let hub = self.traffic.hub.unwrap_or(self.car.pos); if len(sub(hub, spot)) > 120. { self.streets(Some(spot)); } } // from higher up nobody sees the cars: the streets are filled where the player comes down
    }
    /// The middle of the living city: None is the player's car. Fills the streets there
    pub fn streets(&mut self, at: Option<V3>) { self.traffic.hub = at; if let Some(w) = &mut self.walkers { w.hub = at; } self.crowd(); }
    pub fn hub_at(&mut self, at: Option<V3>) { self.traffic.hub = at; if let Some(w) = &mut self.walkers { w.hub = at; } }
    /// Once a frame, dt in real seconds. go, side: ahead and to the right, -1 to 1. Returns how fast the city's time runs
    pub fn hover(&mut self, dt: f64, go: f64, side: f64) -> Res<f64> {
        let Some(mut a) = self.above.take() else { return Ok(1.) }; a.shift.after(self.origin()); a.shift.step(dt, go, side, &*self.world, self.roads.as_ref()); if a.shift.over() { self.screen.roll = 0.; self.mission_shift_view(); return Ok(1.); } self.screen.roll = a.shift.bank();
        if a.shift.stage != Stage::Down {
            let mut cars: Vec<(u64, V3)> = self.traffic.cars.iter().filter(|c| !c.dead && self.hurt.get(&c.id).is_none_or(|d| d.total < 1.)).map(|c| (c.id, add(add(c.pos, c.z, (c.size.lo[2] + c.size.hi[2]) / 2.), [0., 0.7, 0.], 1.))).collect(); cars.push((OWN, add(self.me().at, [0., 0.2, 0.], 1.)));
            let eye = a.shift.eye; a.shift.choose(&cars, &|p| { let d = sub(p, eye); let l = len(d); l < 4. || self.free(eye, mulk(d, 1. / l), l - 2.5) >= l - 3.3 }); if a.shift.level < 2 { let spot = a.shift.spot; self.hub_at(Some(spot)); }
        }
        if a.shift.pick != a.was { a.was = a.shift.pick; a.glow = 0.; if let (Some(_), Some(s)) = (a.was, &self.sound) { s.ui(sound::MOVE); } } a.glow = (a.glow + dt * 5.).min(1.);
        if let Some(r) = &self.roads { let near = self.car.pos; let things: Vec<Thing> = self.traffic.cars.iter().filter(|c| len(sub(c.pos, near)) < 80.).map(|c| Thing { at: add(c.pos, c.z, (c.size.hi[2] + c.size.lo[2]) / 2.), long: (c.size.hi[2] - c.size.lo[2]) / 2., wide: c.wide(), z: c.z, vel: c.vel() }).chain(self.walkers.iter().flat_map(|w| w.things()).filter(|t| len(sub(t.at, near)) < 40.)).collect(); a.auto = if self.damage.total < 1. { a.hands.drive(r, &self.car, &things, self.traffic.time()) } else { Input { brake: 1., ..Default::default() } }; }
        for (i, q) in self.screen.aloft.iter_mut().enumerate() { let to = if i == a.shift.level { a.shift.much() as f32 } else { 0. }; *q += (to - *q) * (1. - (-dt as f32 * 6.).exp()); } if let Some(i) = &mut self.iris { i.motion.card = a.shift.pick.is_some() && a.shift.stage != Stage::Down; i.motion.step((a.shift.stage != Stage::Down).then_some(a.shift.level), a.shift.steer, dt); } let pace = a.shift.pace(); self.above = Some(a); self.mission_shift_view(); Ok(pace)
    }
    /// The place around which the city is read in full detail: on the way down it is already the car
    pub fn near(&self, eye: V3, car: V3) -> V3 { match &self.above { Some(a) if a.shift.stage == Stage::Down && a.shift.much() < 0.7 => car, _ => eye } }
    /// Who drives now: the player, or on the way down for a moment still nobody
    pub fn driver(&self, own: Input) -> Input { self.other().unwrap_or(own) }
    /// What someone else does with the car while the player is above the city
    pub fn other(&self) -> Option<Input> { self.above.as_ref().filter(|a| a.shift.stage != Stage::Down || a.shift.much() > 0.45).map(|a| a.auto) }
    /// Back into the own car. A wreck, or a car on its roof, is whole again
    pub fn home(&mut self) -> Res<()> {
        let Some(mut a) = self.above.take() else { return Ok(()) }; if a.shift.stage == Stage::Down { self.above = Some(a); return Ok(()); } self.above = Some(a); let from = self.seen_now(); a = self.above.take().unwrap();
        if self.damage.total >= 1. || self.car.y[1] < 0.4 { self.flip(); } let car = self.car.pos; a.shift.down(from, car); let far = self.traffic.hub.is_none_or(|h| len(sub(h, car)) > 100.); if far { self.streets(None); } else { self.hub_at(None); } self.above = Some(a); self.unhurt = 1.; self.look = Default::default(); if let Some(s) = &self.sound { s.ui(dsf::wwise::hash("ZAP_ZapIn_OneShot")); } Ok(())
    }
    /// Ends it at once, without a flight: before something else begins that moves the car or the camera
    pub fn ashore(&mut self) { if self.above.take().is_some() { self.screen.roll = 0.; let far = self.traffic.hub.is_none_or(|h| len(sub(h, self.car.pos)) > 100.); if far { self.streets(None); } else { self.hub_at(None); } self.restart(); self.mission_shift_view(); } }

    /// Into a car of the traffic. The one the player leaves drives on by itself
    pub fn take_over(&mut self, id: u64) -> Res<()> {
        let Some(o) = self.traffic.cars.iter().find(|c| c.id == id).cloned() else { return Ok(()) }; let from = self.seen_now(); let (car, body) = (self.kinds[o.model].0, self.makes[o.model].1); let drive = self.makes[o.model].0.clone(); let (seat, whole) = (self.kinds[o.model].3, self.kinds[o.model].4.clone());
        let mut model = match self.twins.remove(&id) { Some(m) => m, None => self.kinds[o.model].1.twin()? }; let finer = if self.large { Finer::new(&model) } else { None }; /* reading them here stopped the picture for 70 ms */ model.paint = o.paint.min(model.paints.len() - 1); model.dust = 0.12; (model.snow, model.drops) = (-1., -1.);
        let mission_shift = if let Some(m) = &mut self.missions {
            let damage = self.hurt.get(&id).map_or(0., |d| d.total);
            m.shift(super::mission_world::mission_car_id(id),car,o.pos,
                o.z[0].atan2(o.z[2]),o.speed,damage)?;
            true
        } else { false };
        self.traffic.release(id); let damage = self.hurt.remove(&id).unwrap_or(whole); let next = self.seated(&drive, &o);
        // everything of the player's car changes hands
        let wail = self.wail.take(); let old = (std::mem::replace(&mut self.model, model), std::mem::replace(&mut self.car, next), std::mem::replace(&mut self.damage, damage), std::mem::replace(&mut self.drive, drive), std::mem::replace(&mut self.id, car), std::mem::replace(&mut self.body, body), std::mem::replace(&mut self.seat, seat));
        self.finer = finer; self.stand_down(); self.hub_at(None); if !mission_shift { self.leave(old, wail); } self.wail = o.siren.filter(|_| !o.led); self.city.set_car(&self.model.entries()); self.begin(); self.was = self.car.pos; self.past.forget(); (self.blink, self.ram, self.look, self.unhurt, self.brake) = ((0, 0., 0.), Ram::default(), Default::default(), 1., 0.);
        let to = self.car.pos; if let Some(a) = &mut self.above { a.shift.down(from, to); a.hands = Hands::default(); a.auto = Input { gas: 0.3, ..Default::default() }; } if let Some(s) = &self.sound { s.ui(dsf::wwise::hash("ZAP_ZapIn_OneShot")); } self.toast = (self.name(), 2.5); Ok(())
    }
    /// A car of the traffic as one that is really driven: the same place, direction, speed and turn
    pub fn seated(&self, d: &Drive, o: &Other) -> Vehicle {
        let land = &*self.world; let mut c = Vehicle::new(d, land); let at = add(add(o.pos, o.x, c.com[0]), o.z, c.com[2]); let floor = land.ground(at[0], at[2], at[1] + 2.).map_or(at[1], |g| g.h); c.place(land, at, o.z[0].atan2(o.z[2]) / RAD); let up = c.pos[1] - floor;
        c.pos = add(at, o.y, up); (c.x, c.y, c.z) = (o.x, o.y, o.z); c.q = remote::quaternion(o.x, o.y, o.z); c.settle(land); let v = o.vel(); let fast = len(v); c.vel = if fast > 0.1 { mulk(v, livelier(fast) / fast) } else { [0.; 3] };
        let v = c.speed(); if v > 1. { for gear in 1..=c.gears.len() as i32 { c.rolling(v, gear); if c.rpm < c.p(42) * 0.72 { break; } } } c.rough = self.car.rough; c
    }
    /// The car that was left joins the traffic, when it is near enough to be seen there at all
    #[allow(clippy::type_complexity)] fn leave(&mut self, (model, car, damage, drive, id, body, seat): (Model, Vehicle, Damage, Drive, u32, usize, Option<Seat>), wail: Option<f64>) {
        let Some(r) = &self.roads else { return }; if len(sub(car.pos, self.car.pos)) > 260. || self.traffic.cars.len() + 1 >= dsf::city::CROWD / 4 { return; }
        let size = traffic::size(&drive); let at = add(car.world(mulk(car.com, -1.)), car.y, model.hub_y - size.wheel); let hurt = damage.parts.iter().any(|p| !p.whole()); let paint = model.paint;
        let known = (0..traffic::FIXED.min(self.kinds.len())).find(|&i| self.kinds[i].0 == id && self.makes[i].1 == body); let kind = known.unwrap_or_else(|| (traffic::FIXED..self.kinds.len()).find(|i| !self.traffic.cars.iter().any(|c| c.model == *i)).unwrap_or(self.kinds.len()));
        let new = self.traffic.adopt(r, &*self.world, (kind, paint, size), at, car.z, car.vel, if hurt { damage.parts.clone() } else { vec![] }, damage.total >= 1.);
        if known.is_some() { if hurt { self.twins.insert(new, model); } } else {
            let one = (id, model, [drive.params[40], drive.params[42]], seat, Damage::new(damage.panels(), &drive)); if kind < self.kinds.len() { (self.kinds[kind], self.makes[kind]) = (one, (drive, body)); } else { self.kinds.push(one); self.makes.push((drive, body)); }
        }
        if let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == new) { o.siren = wail; } if hurt || damage.total > 0. { self.hurt.insert(new, damage); }
    }

    /// For the picture: the light on the car that is meant: where, how bright, and how far it reaches
    pub fn marks(&self) -> ([f32; 4], f32) {
        let Some(a) = &self.above else { return Default::default() }; let much = a.shift.much(); let f = |p: V3, k: f64| [p[0] as f32, p[1] as f32, p[2] as f32, k as f32]; let high = a.shift.high(); let rest = if self.frozen { 0. } else { self.traffic.rest() };
        let pick = a.shift.pick.and_then(|id| if id == OWN { Some(self.me().at) } else { self.traffic.cars.iter().find(|c| c.id == id).map(|c| add(add(c.pos, c.vel(), rest), c.z, (c.size.lo[2] + c.size.hi[2]) / 2.)) }).map_or([0.; 4], |p| f(p, much * a.glow));
        (pick, mix(6., 13., clamp(high / 350., 0., 1.)) as f32)
    }
    /// For the game's own signs in Shift: is it so low that cars are chosen, and which model is meant. None: not above
    pub fn aimed(&self) -> Option<(bool, Option<u32>)> {
        let a = self.above.as_ref().filter(|a| a.shift.stage != Stage::Down && a.shift.much() > 0.5)?; Some((a.shift.level < 2, a.shift.pick.and_then(|id| if id == OWN { Some(self.id) } else { self.traffic.cars.iter().find(|c| c.id == id).map(|c| self.kinds[c.model].0) })))
    }
    /// The car that is meant, large on its card in the lower right corner. The game puts the real model before the camera of its interface (0x6D6850, 0x71C790); so do we, stretched so that the city's camera shows what that one would
    pub fn card(&self, cam: &Cam) -> Option<(u64, Vec<M4>, V3)> {
        let id = self.above.as_ref().filter(|a| a.shift.stage != Stage::Down)?.shift.pick?; let at = self.hud.card()?;
        let (model, loose) = if id == OWN { (&self.model, vec![]) } else { let c = self.traffic.cars.iter().find(|c| c.id == id)?; (self.twins.get(&id).unwrap_or(&self.kinds[c.model].1), c.parts.iter().map(|p| p.place()).collect()) };
        let (w, h) = self.screen.desk(); let tall = 1. / len([cam.vp[1], cam.vp[5], cam.vp[9]]); let r = SEEN * tall; let back = cross(cam.right, cam.up); let (wide, long) = if id == OWN { (self.drive.max[0] - self.drive.min[0], self.drive.max[2] - self.drive.min[2]) } else { let c = self.traffic.cars.iter().find(|c| c.id == id)?; (c.size.hi[0] - c.size.lo[0], c.size.hi[2] - c.size.lo[2]) };
        let size = (0.4 / (1.11 * wide)).min(1. / long); // all cars nearly as wide; the game takes the box for collisions, which on the Challenger is 1.11 times as wide as what is seen
        let put = |[x, y, z]: V3| add(add(mulk(cam.right, x * r), cam.up, y * r), back, z); let spot = [0.8 * at[0] - 0.18 + (w as f64 / h as f64 - 16. / 9.) * 0.8 * at[2] / SEEN, 0.8 * at[1] + 0.9, -0.8 * at[2]];
        let body = matrix(put(mulk([0.4615, 0.06527, 0.88474], size)), put(mulk([0.06527, 0.99209, -0.10724], size)), put(mulk([-0.88473, 0.10724, 0.4536], size)), add(cam.eye, put(spot), 1.));
        let places = model.plain([0.; 3], [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], 0., 0., model.hub_y, &loose).iter().map(|m| mul(&body, m)).collect(); Some((id, places, add(cam.eye, put(spot), 1.)))
    }
    /// For the letters on the screen: where things are in the picture that is being drawn
    pub fn sheet(&self, (eye, at, fov): View) -> Option<Sheet> {
        let a = self.above.as_ref()?; let d = norm(sub(at, eye)); let x = roads::right(norm([d[0], 0., d[2]])); let y = cross(x, d); let y = if y[1] < 0. { mulk(y, -1.) } else { y }; let tall = (fov * RAD / 2.).tan(); let (w, h) = self.screen.desk(); let wide = tall * w as f64 / h as f64;
        let on = |p: V3| { let q = sub(p, eye); let z = dot(q, d); let k = z.abs().max(0.1); Spot { at: [0.5 + dot(q, x) / k / wide / 2., 0.5 - dot(q, y) / k / tall / 2.], ahead: z > 0.1 } }; let above = a.shift.stage != Stage::Down; let n = |a| self.controls.name(a); let level = a.shift.level;
        let pick = a.shift.pick.and_then(|id| if id == OWN { Some(self.id) } else { self.traffic.cars.iter().find(|c| c.id == id).map(|c| self.kinds[c.model].0) });
        let own = above.then(|| on(add(self.me().at, [0., 1.4, 0.], 1.))); Some(Sheet { level, much: a.shift.much(), pick, own, home: n(Action::Home), keys: [(level + 1 < dsf::shift::LEVELS.len()).then(|| n(Action::Higher)), (level > 0).then(|| n(Action::Lower))] })
    }
    /// What the keys do up here, for the hint
    pub fn above_help(&self) -> String { let n = |a| self.controls.name(a); let level = self.above.as_ref().map_or(0, |a| a.shift.level); format!("{} to fly. {} and {} to turn. {} and {} for the height. {} {}. {} goes back to your car.", if self.controls.pad.is_some() { "Left stick".into() } else { [Action::Ahead, Action::AsideLeft, Action::Back, Action::AsideRight].map(n).join(" ") + " or the mouse" }, n(Action::TurnLeft), n(Action::TurnRight), n(Action::Higher), n(Action::Lower), n(Action::Shift), if level > 1 { "goes down to the street" } else { "takes the car" }, n(Action::Home)) }
}
