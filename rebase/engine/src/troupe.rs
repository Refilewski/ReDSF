//! The actors of a film (cast.rs) in the game: loads their cars, works out where everybody is at a second and lays them among the traffic and the people of the take. Also what `--drive --with` needs to drive beside takes that are there already.
use super::*;
use dsf::{cast::{self, Actor, Cue, Role, Spot}, film::Film, take::{Moment, Take, PERSON}, traffic::Other};

/// Numbers of actors among the cars and people: beyond every other
pub const FIRST: u64 = 1 << 32;
/// A car: what it is, its drive on the clock of the film's take, and how it stands now. The wheels, the springs and the sounds are worked out as for the player's car
pub struct Extra { pub id: u64, pub name: String, pub take: Arc<Take>, pub car: Vehicle, pub damage: Damage, pub pose: Pose, /* does somebody sit in it */ pub driver: bool, /* of a cutscene: its track, for the siren */ track: Option<dsf::cutscene::Track>, brake: f64, kind: usize, paint: usize, size: traffic::Size }
pub struct Foot { id: u64, name: String, look: usize, at: Spot, take: Arc<Take> }
/// made: from what, so that it is made anew after a change in the editor
#[derive(Default)] pub struct Troupe { made: Option<(Vec<Actor>, Vec<Cue>, String)>, pub cars: Vec<Extra>, people: Vec<Foot>, /* with places of the city, for people */ cues: Vec<Cue> }
impl Troupe {
    pub fn find(&self, id: u64) -> Option<&Extra> { if id < FIRST { None } else { self.cars.iter().find(|e| e.id == id) } }
    /// What the camera follows
    pub fn take(&self, name: &str) -> Option<Arc<Take>> { self.cars.iter().find(|e| e.name == name).map(|e| e.take.clone()).or_else(|| self.people.iter().find(|p| p.name == name).map(|p| p.take.clone())) }
}
/// Puts a car where it was at a second of a take. Returns how bright its brake lights are
pub fn wear(c: &mut Vehicle, take: &Take, t: f64) -> f64 {
    let (a, b, k) = take.at(t); let n = |x: f64, y: f64| mix(x, y, k); c.pos = take.pos(t); (c.x, c.y, c.z) = (norm(ease(a.x, b.x, k)), norm(ease(a.y, b.y, k)), norm(ease(a.z, b.z, k))); (c.vel, c.ang) = (ease(a.vel, b.vel, k), ease(a.ang, b.ang, k)); (c.steer, c.stick, c.rpm, c.time) = (n(a.steer, b.steer), n(a.stick, b.stick), n(a.rpm, b.rpm), n(a.time, b.time)); (c.gear, c.pedal, c.bump, c.afloat, c.rough) = (a.gear, a.pedal, a.bump, a.afloat, a.rough);
    for (w, (p, q)) in c.wheels.iter_mut().zip(a.wheels.iter().zip(&b.wheels)) { (w.up, w.spin, w.smoke) = (n(p.up, q.up), n(p.spin, q.spin), n(p.smoke, q.smoke)); (w.touch, w.ground, w.slip, w.ratio, w.rim, w.roll) = (p.touch, p.ground, p.slip, p.ratio, p.rim, p.roll); w.spot = match (p.spot, q.spot) { (Some(x), Some(y)) if len(sub(x, y)) < 4. => Some(ease(x, y, k)), (x, _) => x }; } c.down = c.wheels.iter().filter(|w| w.touch).count();
    n(a.brake, b.brake)
}
/// Opens the doors of a car as its cues say
pub fn doors(cues: &[Cue], who: &str, d: &Damage, t: f64, pose: &mut Pose) { if cues.iter().any(|c| c.who == who) { for (_, q) in cast::DOORS { let k = cast::door(cues, who, q, t); if k <= 0. { continue; } if let Some((i, a)) = cast::swing(d.panels(), q) { if let Some(p) = pose.panels.get_mut(i).filter(|p| !matches!(p, damage::Place::Away(..))) { *p = damage::Place::Turned(a * k); } } } } }

impl Game {
    /// Which of `kinds` this car is; reads it from the game when it is not there yet
    fn kind(&mut self, id: u32, body: usize) -> Res<usize> {
        if let Some(i) = (0..self.kinds.len()).find(|&i| self.kinds[i].0 == id && self.makes[i].1 == body) { return Ok(i); }
        let c = self.garage.load(id, body)?; let m = Model::load(&c, false)?; self.kinds.push((id, m, [c.drive.params[40], c.drive.params[42]], c.seat(), Damage::new(&c.panels, &c.drive))); self.makes.push((c.drive, body)); gpu().flush()?; Ok(self.kinds.len() - 1)
    }
    fn extra(&mut self, i: usize, name: &str, take: Take) -> Res<Extra> {
        let kind = self.kind(take.car, take.body)?; let (drive, _) = &self.makes[kind]; let car = Vehicle::new(drive, &*self.world); let size = traffic::size(drive); let (_, model, _, _, whole) = &self.kinds[kind]; let paint = take.paint.min(model.paints.len().saturating_sub(1)); let damage = whole.clone(); let pose = snap(&car, &damage);
        Ok(Extra { id: FIRST + i as u64, name: name.into(), take: Arc::new(take), car, damage, pose, driver: true, track: None, brake: 0., kind, paint, size })
    }
    /// A cutscene of the player's own game
    pub fn scene(&mut self, name: &str) -> Res<Arc<dsf::cutscene::Scene>> { if let Some(s) = self.stage.scene.as_ref().filter(|s| s.name == name) { return Ok(s.clone()); } let s = Arc::new(dsf::cutscene::Scene::open(&data::need_game()?, name)?); self.stage.scene = Some(s.clone()); Ok(s) }
    /// The drive of one car of a cutscene: all its tracks. None: a scene without cars, so ours stays out of the picture
    pub fn ridden(&self, s: &dsf::cutscene::Scene, tracks: &[&dsf::cutscene::Track]) -> Res<Take> {
        let (car, paint, body, _) = tracks.first().map_or((62, 0, 0, false), |c| c.car()); let c = self.garage.load(car, 0)?; let body = body.min(c.bodies.max(1) - 1); let c = if body > 0 { self.garage.load(car, body)? } else { c }; let name = self.cars.iter().find(|n| n.id == car).map_or(String::new(), |n| n.full());
        Ok(s.drive(tracks, &c.drive, &Damage::new(&c.panels, &c.drive), &*self.world, Take { car, body, paint: paint.min(c.paints.len().max(1) - 1), name, all: vec![] }))
    }
    /// The ground there. y: about how high
    fn floor(&self, s: &Spot) -> Option<f64> { self.world.ground(s.x, s.z, s.y.map_or(1e4, |y| y + 2.)).map(|g| g.h) }
    /// A car that stands: let down on its springs
    fn parked(&self, id: u32, body: usize, paint: Option<usize>, s: &Spot) -> Res<Take> {
        let y = self.floor(s).ok_or("no ground there")?; let c = self.garage.load(id, body)?; let mut v = Vehicle::new(&c.drive, &*self.world); v.place(&*self.world, [s.x, y + 1., s.z], s.heading); for _ in 0..480 { v.step(&*self.world, Input { hand: true, ..Input::default() }); } (v.vel, v.ang) = ([0.; 3], [0.; 3]); for w in &mut v.wheels { w.smoke = 0.; }
        let m = Moment::of(0., 0., &v, &Damage::new(&c.panels, &c.drive)); Ok(Take { car: id, body, paint: paint.unwrap_or_else(|| dsf::cars::first_paint(id, c.paints.len())), name: String::new(), all: vec![Moment { t: -1e5, ..m.clone() }, Moment { t: 1e5, ..m }] })
    }
    /// Makes everybody ready, once for each film
    pub fn gather(&mut self, f: &Film, main: &Take) -> Res<()> {
        if f.cast.is_empty() && f.scene().is_none() { if self.stage.troupe.made.is_some() { self.dismiss(); } return Ok(()); } if self.stage.troupe.made.as_ref().is_some_and(|m| m.0 == f.cast && m.1 == f.cues && m.2 == f.take) { return Ok(()); }
        self.dismiss(); let (cast, cues) = cast::settle(&f.cast, &f.cues, &|s| (main.pos(s), main.way(s, 0.4))); let mut t = Troupe { made: Some((f.cast.clone(), f.cues.clone(), f.take.clone())), cues: cues.clone(), ..Troupe::default() };
        for (i, a) in cast.iter().enumerate() { let wrong = |e: String| format!("actor {}: {e}", a.name); match &a.role {
            Role::Drives(n, late) => { let take = self.take(n).map_err(wrong)?.alone(*late); t.cars.push(self.extra(i, &a.name, take).map_err(wrong)?); }
            Role::Parked { car, body, paint, driver, at } => { let take = self.parked(*car, *body, *paint, at).map_err(wrong)?; t.cars.push(Extra { driver: *driver, ..self.extra(i, &a.name, take).map_err(wrong)? }); }
            Role::Person { look, at } => {
                let gait = self.folk.get(*look).filter(|_| Some(*look) != self.tanner).and_then(|q| q.0.gait.clone()).ok_or_else(|| wrong(format!("person: 0 to {}", self.tanner.unwrap_or(self.folk.len()).saturating_sub(1))))?; for c in &cues { if let (true, dsf::cast::Deed::Act(n)) = (c.who == a.name, &c.deed) { if gait.named(n).is_none() { return Err(wrong(format!("no animation {n}; `ReDSF.exe --cast` lists them"))); } } }
                let mut y = self.floor(at).ok_or_else(|| wrong("no ground there".into()))?; let n = ((main.end() - main.begin()) * 30.).ceil() as usize + 1; let mut all: Vec<Moment> = Vec::with_capacity(n);
                for k in 0..n { let t = main.begin() + k as f64 / 30.; let s = cast::person(at, &cues, &a.name, Some(&gait), t); if let Some(g) = self.world.ground(s.x, s.z, y + 0.6) { y = g.h; } let z = [s.way.sin(), 0., s.way.cos()]; let x = cross([0., 1., 0.], z); all.push(Moment { t, pos: [s.x, y + 1., s.z], x, y: [0., 1., 0.], z, ..Moment::default() }); }
                for k in 1..n - 1 { all[k].vel = mulk(sub(all[k + 1].pos, all[k - 1].pos), 15.); } t.people.push(Foot { id: FIRST + i as u64, name: a.name.clone(), look: *look, at: *at, take: Arc::new(Take { car: PERSON, all, ..Take::default() }) });
            }
        } }
        if let Some(s) = f.scene() { let s = self.scene(s)?; for (i, c) in s.casts().1.into_iter().enumerate() { let take = self.ridden(&s, &[c])?; if take.all.iter().all(|m| m.pos[1] < -400.) { continue; } t.cars.push(Extra { driver: c.car().3, track: Some(c.clone()), ..self.extra(cast.len() + i, &format!("car{}", c.id), take)? }); } }
        self.stage.troupe = t; Ok(())
    }
    /// Nobody is there any more, and nothing of them stays in the picture
    pub fn dismiss(&mut self) { self.stage.troupe = Troupe::default(); self.twins.retain(|k, _| *k < FIRST); for s in &mut self.slots { if *s >= FIRST { *s = 0; } } }
    /// Where the cars are at second t of the film's take. was: the picture before, for horns
    pub fn play_cars(&mut self, cues: &[Cue], t: f64, was: f64) -> Vec<Other> {
        let mut out = vec![]; for e in &mut self.stage.troupe.cars {
            e.brake = wear(&mut e.car, &e.take, t); let c = &mut e.car; if t < e.take.begin() || t > e.take.end() { (c.vel, c.ang) = ([0.; 3], [0.; 3]); for w in &mut c.wheels { w.smoke = 0.; } } let a = e.take.at(t).0; e.damage.total = a.total; e.damage.parts.clone_from(&a.parts); e.pose = Game::pose_at(&e.take, t, 0.); doors(cues, &e.name, &e.damage, t, &mut e.pose);
            let model = &self.kinds[e.kind].1; let at = add(c.world(mulk(c.com, -1.)), c.y, model.hub_y - e.size.wheel); let hurt = a.parts.iter().any(|p| !p.whole()); let mut o = Other::acts(e.id, (e.kind, e.paint, e.size), at, [c.x, c.y, c.z], c.vel, if hurt { a.parts.clone() } else { vec![] });
            (o.steer, o.spin, o.gas) = (c.steer, c.wheels.first().map_or(0., |w| w.spin), c.pedal[0]); o.brake = e.brake > 0.5 || cast::brake(cues, &e.name, t); o.blink = cast::blink(cues, &e.name, t).0; if cast::siren(cues, &e.name, t) || e.track.as_ref().and_then(|c| c.ride(t)).is_some_and(|r| r.siren) { o.siren = dsf::police::beacon(t, e.id); } o.horn = cast::horn(cues, &e.name, was, t); out.push(o);
        } out
    }
    pub fn play_people(&self, t: f64) -> Vec<people::Walker> { self.stage.troupe.people.iter().map(|p| people::Walker::acts(p.id, p.look, p.take.pos(t)[1] - 1., &cast::person(&p.at, &self.stage.troupe.cues, &p.name, self.folk[p.look].0.gait.as_deref(), t))).collect() }
    /// Smoke and marks of their tyres
    pub fn play_tyres(&mut self, dt: f64, snow: bool, marks: bool) { for e in &self.stage.troupe.cars { self.smoke.also(e.id, &e.car, dt); if marks { self.marks.wheels(e.id, &e.car, snow); } } }
    /// Cars whose drives are there already, for `--drive --with`: the camera of the drive does not see them, the driver does
    pub fn company(&mut self, takes: &[Arc<Take>]) -> Res<()> { let mut t = Troupe::default(); for (i, q) in takes.iter().enumerate() { t.cars.push(self.extra(i, &format!("with{i}"), q.alone(0.))?); } self.stage.troupe = t; Ok(()) }
}

/// --cast: who and what can be in a film
pub fn list(game: &Path) -> Res<()> {
    let g = data::garage(game)?; println!("cars (car=):"); for n in data::names(&g, &HashMap::new()) { println!("  {} {}", n.id, n.full()); }
    let all = people::figures(game, 40)?; println!("people (person=):"); for (i, f) in all.iter().enumerate() { println!("  {i} {}", if f.gait.as_ref().is_some_and(|g| g.woman) { "woman" } else { "man" }); }
    for (who, woman) in [("women", true), ("men", false)] { if let Some(m) = all.iter().filter_map(|f| f.gait.as_ref()).find(|g| g.woman == woman) { println!("animations of {who} (act):"); for (n, s) in m.names() { println!("  {n} {s:.1} s"); } } } Ok(())
}
