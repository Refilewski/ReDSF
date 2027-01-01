//! The actors of a film (cast.rs) in the game: loads their cars, works out where everybody is at a second and lays them among the traffic and the people of the take. Also what `--drive --with` needs to drive beside takes that are there already.
use super::*;
use dsf::{cast::{self, Actor, Cue, Role, Spot}, film::Film, take::{Moment, Take, PERSON}, traffic::Other};

/// Numbers of actors among the cars and people: beyond every other
pub const FIRST: u64 = 1 << 32;
/// A car: what it is, its drive on the clock of the film's take, and how it stands now. The wheels, the springs and the sounds are worked out as for the player's car
pub struct Extra { pub id: u64, pub name: String, pub take: Arc<Take>, pub car: Vehicle, pub damage: Damage, pub pose: Pose, /* does somebody sit in it */ pub driver: bool, /* of a cutscene: its track, for the siren and who sits in it */ pub track: Option<dsf::cutscene::Track>, brake: f64, kind: usize, paint: usize, size: traffic::Size }
/// Somebody of a cutscene as he is drawn now: a number of his own, his figure, his bones, where
pub struct Posed { pub id: u64, pub look: usize, pub places: Vec<M4>, pub mid: V3 }
/// Numbers of people of a cutscene who are on foot
const STORY: u64 = FIRST + (1 << 20);
pub struct Foot { id: u64, name: String, look: usize, at: Spot, take: Arc<Take> }
/// made: from what, so that it is made anew after a change in the editor
#[derive(Default)] pub struct Troupe { made: Option<(Vec<Actor>, Vec<Cue>, String)>, pub cars: Vec<Extra>, people: Vec<Foot>, /* the cutscene, the tracks of the car of its take, and its people on foot */ scene: Option<Arc<dsf::cutscene::Scene>>, /* numbers of its cars that are never seen */ absent: Vec<i32>, lead: Vec<dsf::cutscene::Track>, story: Vec<(i32, usize)>, /* birds: from when to when, and every step of theirs */ birds: HashMap<i32, Vec<(f64, f64, Vec<dsf::moves::Beat>)>>, /* the things of the cutscene */ pub things: Option<dsf::props::Set>, /* with places of the city, for people */ cues: Vec<Cue> }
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
pub fn doors(cues: &[Cue], who: &str, d: &Damage, t: f64, pose: &mut Pose) { if cues.iter().any(|c| c.who == who || matches!(&c.deed, cast::Deed::Enter(n) if n==who)) { for (_, q) in cast::DOORS { let k = cast::door(cues, who, q, t); if k <= 0. { continue; } if let Some((i, a)) = cast::swing(d.panels(), q) { if let Some(p) = pose.panels.get_mut(i).filter(|p| !matches!(p, damage::Place::Away(..))) { *p = damage::Place::Turned(a * k); } } } } }

impl Game {
    /// Which of `kinds` this car is; reads it from the game when it is not there yet
    pub fn kind(&mut self, id: u32, body: usize) -> Res<usize> {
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
        let old = if self.stage.troupe.made.as_ref().is_some_and(|m| m.2 == f.take) { std::mem::take(&mut self.stage.troupe) } else { Troupe::default() }; let (mut kept, absent) = (old.cars, old.absent); /* the cars of a cutscene stay as they are when only the user's own change */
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
        for cue in &cues {
            if let cast::Deed::Enter(n) = &cue.deed {
                let car = t.cars.iter_mut().find(|e| e.name == *n).ok_or("enter: missing car")?;
                if self.kinds[car.kind].3.is_none() || cast::swing(car.damage.panels(),cast::Door::Left).is_none() { return Err("enter: no seat or door".into()); }
                car.driver = true;
            }
        }
        if let Some(s) = f.scene() { let s = self.scene(s)?; for (i, c) in s.casts().1.into_iter().enumerate() { if absent.contains(&c.id) { t.absent.push(c.id); continue; } if let Some(k) = kept.iter().position(|e| e.track.as_ref().is_some_and(|q| q.id == c.id)) { t.cars.push(Extra { id: FIRST + (cast.len() + i) as u64, ..kept.swap_remove(k) }); continue; } let take = self.ridden(&s, &[c])?; if take.all.iter().all(|m| m.pos[1] < -400.) { t.absent.push(c.id); continue; } t.cars.push(Extra { driver: c.car().3, track: Some(c.clone()), ..self.extra(cast.len() + i, &format!("car{}", c.id), take)? }); } }
        if let Some(s) = f.scene() { self.hire(s, &mut t); let s = self.scene(s)?; let l: Vec<_> = s.things().cloned().collect(); t.things = dsf::props::Set::new(&data::need_game()?, &self.city.map(), &l, &mut |id, key| dsf::log!("thing {id} of the scene: the city has no model {key:08x}")).map_err(|e| dsf::log!("{e}")).ok(); }
        self.stage.troupe = t; Ok(())
    }
    /// The people of a cutscene: those who are not there yet are read. Who is missing in the player's copy is missing in the picture
    fn hire(&mut self, name: &str, t: &mut Troupe) {
        let Ok(s) = self.scene(name) else { return }; let Some(game) = data::need_game().map_err(|e| dsf::log!("{e}")).ok() else { return }; let foot = s.people(); let list = if foot.is_empty() { vec![] } else { people::rows(&game).unwrap_or_default() };
        let foot: Vec<(i32, usize)> = foot.into_iter().filter_map(|(id, n)| Some((id, people::row(&n, &list)?))).collect(); let mut want: Vec<usize> = s.cars().flat_map(|c| c.crew()).flatten().map(|p| people::TANNER + p).chain(foot.iter().map(|f| f.1)).filter(|r| *r >= people::TANNER && !self.story.contains_key(r)).collect(); want.sort(); want.dedup();
        if !want.is_empty() { match people::story(&game, &want) { Ok(l) => for f in l { let Some(row) = f.story.as_ref().map(|s| s.row) else { continue }; match Model::person(&f) { Ok(m) => { self.story.insert(row, self.folk.len()); self.folk.push((f, m)); } Err(e) => dsf::log!("person {row}: {e}") } }, Err(e) => dsf::log!("{e}") } let _ = gpu().flush(); }
        t.story = foot.into_iter().filter_map(|(id, r)| Some((id, if r >= people::TANNER { *self.story.get(&r)? } else { Some(r).filter(|r| *r < self.tanner.unwrap_or(self.folk.len()))? }))).collect(); 
        for (id, look) in &t.story { let Some(w) = self.folk[*look].0.story.clone() else { continue }; let Some(g) = &w.graph else { continue }; let told = s.told(*id); let all = s.comes(*id).into_iter().map(|(from, to)| { let own: Vec<_> = told.iter().filter(|q| q.0 >= from - 1e-6 && q.0 < to).map(|q| (q.0 - from, q.1)).collect(); (from, to, g.run(*id as u32, to - from, &own, &|t| s.walks(*id, from + t).and_then(|q| q.2).is_some_and(|a| a.over.is_none()))) }).collect(); t.birds.insert(*id, all); }
        t.lead = s.casts().0.into_iter().cloned().collect(); t.scene = Some(s);
    }
    /// Does a cutscene say who sits in this car (1: the car of the take)
    pub fn crewed(stage: &studio::Stage, who: u64) -> bool { let t = &stage.troupe; stage.second().is_some() && t.find(who).is_some_and(|e| t.entry(&e.name).is_some()) || t.scene.is_some() && stage.second().is_some() && (who == 1 || t.find(who).is_some_and(|e| e.track.is_some())) }
    /// Everybody of a cutscene in the cars of `cabs` (number, place of the body, marked seats, middle) and on foot
    pub fn posed(stage: &studio::Stage, folk: &[(Figure, Model)], story: &HashMap<usize, usize>, cabs: &[(u64, M4, Seat, f64, V3)], eye: V3) -> Vec<Posed> {
        let t = &stage.troupe; let Some(now) = stage.second() else { return vec![] }; let mut out = vec![];
        for (who,body,seat,_,mid) in cabs {
            let Some(car) = t.find(*who) else { continue };
            let Some((actor,start)) = t.entry(&car.name) else { continue };
            let f = &folk[actor.look].0;
            let open = cast::door(&t.cues,&car.name,cast::Door::Left,now);
            let places = entering(f,body,seat,car,now-start,open,actor.take.pos(0.)[1]-1.);
            out.push(Posed { id:actor.id, look:actor.look, places, mid:*mid });
        }
        let Some(s) = t.scene.as_ref() else { return out };
        for (who, body, seat, _, mid) in cabs {
            let Some(c) = (if *who == 1 { t.lead.iter().find(|c| c.there(now)) } else { t.find(*who).and_then(|e| e.track.as_ref()) }) else { continue };
            for (k, p) in c.crew().into_iter().enumerate() {
                let (Some(p), Some(at)) = (p, seat.chairs[k].or_else(|| if k == 1 { seat.chairs[0].map(|q| [-q[0], q[1], q[2]]) } else { None })) else { continue }; let Some(&look) = story.get(&(people::TANNER + p)) else { continue }; let Some(w) = &folk[look].0.story else { continue }; let act = s.rides(c.id, k, now).filter(|a| w.frame.plays(&a.clip));
                // when the animation is over he goes on as people in cars of the game do
                let idle = w.idle[(k > 0) as usize].as_ref(); let quiet = |i: &Arc<dsf::moves::Clip>| (now + (*who % 97) as f64 * 0.37).rem_euclid(i.long); let own = match (&act, idle) {
                    (Some(a), Some(i)) if a.over.is_some() => { let k = 1. - a.over.unwrap_or(0.) / 0.2; /* 0x567DE0 */ w.frame.pose((i, quiet(i)), (k > 0.).then_some((&a.clip, a.t, k))) }
                    (Some(a), _) => w.frame.pose((&a.clip, a.t), a.was.as_ref().filter(|q| w.frame.plays(&q.0)).map(|q| (&*q.0, q.1, q.2))), (None, Some(i)) => w.frame.pose((i, quiet(i)), None), _ => continue };
                let to = mul(body, &matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], at)); out.push(Posed { id: 1 << 42 | who << 3 | k as u64, look, places: own.iter().map(|m| mul(&to, m)).collect(), mid: *mid });
            }
        }
        for (id, look) in &t.story {
            let Some((at, a, act)) = s.walks(*id, now) else { continue }; if len(sub(at, eye)) > 300. { continue; } let f = &folk[*look].0; let to = matrix(a[0], a[1], a[2], at);
            // a raven: the clip of the scene as long as it lasts, otherwise what it does by itself, and how far it has flown
            if let Some((w, g)) = f.story.as_ref().and_then(|w| Some((w, w.graph.as_ref()?))) {
                let Some((from, _, all)) = t.birds.get(id).and_then(|l| l.iter().rfind(|q| q.0 <= now + 1e-6)) else { continue }; let n = ((now - from) / dsf::moves::BEAT).max(0.); let Some(b) = all.get(n as usize).or(all.last()) else { continue }; let k = n.fract();
                let part = |i: usize, p: [f64; 2]| { let p = [p[0], if p[1] < p[0] { p[1] + 1. } else { p[1] }]; mix(p[0], p[1], k).rem_euclid(1.0 + 1e-9) * g.clip(i).long }; let way = ease(b.way[0], b.way[1], k); let to = matrix(a[0], a[1], a[2], [0, 1, 2].map(|i| at[i] + a[0][i] * way[0] + a[1][i] * way[1] + a[2][i] * way[2]));
                let own = match act.filter(|q| q.over.is_none() && w.frame.plays(&q.clip)) { Some(q) => w.frame.pose((&q.clip, q.t), None), None => w.frame.pose((g.clip(b.state), part(b.state, b.part)), b.was.map(|(i, p, much)| (g.clip(i), part(i, p), mix(much[0], much[1], k)))) };
                let places: Vec<M4> = own.iter().map(|m| mul(&to, m)).collect(); let mid = [to[12], to[13] + 0.2, to[14]]; out.push(Posed { id: STORY + *id as u64, look: *look, places, mid }); continue;
            }
            let places = match &f.story { Some(w) => { /* before the first clip its first pose, after the last one its last: the graph that the game names for them, Vehicle Default, is not in the file */ let Some(act) = act.or_else(|| s.first(*id)).filter(|q| w.frame.plays(&q.clip)) else { continue }; w.frame.pose((&act.clip, act.t), None) } None => { let Some(g) = &f.gait else { continue }; match act { Some(q) if q.over.is_none() && g.frame().plays(&q.clip) => g.frame().pose((&q.clip, q.t), None), _ => g.pose(0., 0., now + *id as f64) } } }; let places: Vec<M4> = places.iter().map(|m| mul(&to, m)).collect(); let h = &places[0]; let mid = [0, 1, 2].map(|k| h[12 + k] + h[4 + k] * 0.9);
            out.push(Posed { id: STORY + *id as u64, look: *look, places, mid });
        } out
    }
    /// Nobody is there any more, and nothing of them stays in the picture
    pub fn dismiss(&mut self) { self.city.bare(); self.stage.troupe = Troupe::default(); self.twins.retain(|k, _| *k < FIRST); for s in &mut self.slots { if *s >= FIRST { *s = 0; } } }
    /// Where the cars are at second t of the film's take. was: the picture before, for horns
    pub fn play_cars(&mut self, cues: &[Cue], t: f64, was: f64) -> Vec<Other> {
        let mut out = vec![]; for e in &mut self.stage.troupe.cars {
            e.brake = wear(&mut e.car, &e.take, t); let c = &mut e.car; if t < e.take.begin() || t > e.take.end() { (c.vel, c.ang) = ([0.; 3], [0.; 3]); for w in &mut c.wheels { w.smoke = 0.; } } let a = e.take.at(t).0; e.damage.total = a.total; e.damage.parts.clone_from(&a.parts); e.pose = Game::pose_at(&e.take, t, 0.); doors(cues, &e.name, &e.damage, t, &mut e.pose);
            let model = &self.kinds[e.kind].1; let at = add(c.world(mulk(c.com, -1.)), c.y, model.hub_y - e.size.wheel); let hurt = a.parts.iter().any(|p| !p.whole()); let mut o = Other::acts(e.id, (e.kind, e.paint, e.size), at, [c.x, c.y, c.z], c.vel, if hurt { a.parts.clone() } else { vec![] });
            (o.steer, o.spin, o.gas) = (c.steer, c.wheels.first().map_or(0., |w| w.spin), c.pedal[0]); o.brake = e.brake > 0.5 || cast::brake(cues, &e.name, t); o.blink = cast::blink(cues, &e.name, t).0; if cast::siren(cues, &e.name, t) || e.track.as_ref().and_then(|c| c.ride(t)).is_some_and(|r| r.siren) { o.siren = Some(t); } o.horn = cast::horn(cues, &e.name, was, t); out.push(o);
        } out
    }
    pub fn play_people(&self, t: f64) -> Vec<people::Walker> { self.stage.troupe.people.iter().filter(|p| !self.stage.troupe.cues.iter().any(|q| q.who == p.name && matches!(q.deed,cast::Deed::Enter(_)))).map(|p| people::Walker::acts(p.id, p.look, p.take.pos(t)[1] - 1., &cast::person(&p.at, &self.stage.troupe.cues, &p.name, self.folk[p.look].0.gait.as_deref(), t))).collect() }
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

impl Troupe {
    fn entry(&self, car: &str) -> Option<(&Foot, f64)> {
        let c = self.cues.iter().find(|c| matches!(&c.deed, cast::Deed::Enter(n) if n==car))?;
        Some((self.people.iter().find(|p| p.name==c.who)?, c.t))
    }
}

// Film blocking in the car's frame. Contact targets are in metres, relative to
// the driver's seat, the ground and the hinge of the moving front door.
fn entering(f:&Figure, body:&M4, seat:&Seat, car:&Extra, seconds:f64, open:f64, ground:f64) -> Vec<M4> {
    use dsf::{math::*,damage::around};
    let t=seconds.max(0.);
    let x=[1.,0.,0.]; let y=[0.,1.,0.]; let z=[0.,0.,1.];
    let still=matrix(x,y,z,[0.;3]);
    let seated=people::sit(f,&still,seat,0.);
    if t>=4.55 {return seated.iter().map(|m|mul(body,m)).collect()}
    let point=|m:&M4,p:V3| [0,1,2].map(|i|m[i]*p[0]+m[4+i]*p[1]+m[8+i]*p[2]+m[12+i]);
    let bone=|i:usize| f.bones[i].1;
    let target=|i:usize| point(&seated[i],bone(i));
    let ramp=|a:f64,b:f64| {let k=clamp((t-a)/(b-a),0.,1.); k*k*(3.-2.*k)};
    let (panel,angle)=cast::swing(car.damage.panels(),cast::Door::Left).unwrap();
    let door=&car.damage.panels()[panel];
    let (hinge,axis,_)=door.hinge.unwrap();
    let floor=ground-body[13];
    let latch=|along:f64,side:f64| add(hinge,around(sub([door.mid[0]+side, floor+0.93,door.mid[2]-along*door.half[2]],hinge),axis,angle*open),1.);
    let grip=latch(0.69,0.06);
    let at=door.mid[0];
    let hip=target(0);
    let walk=clamp(t/1.03,0.,1.);
    let start=door.mid[2]-0.73;
    let step=ramp(1.35,2.1);
    let sit=ramp(2.22,3.38);
    let turn=ramp(1.54,2.38)-ramp(2.65,3.63);
    let yaw=turn*1.04-0.42*(ramp(0.62,1.14)-ramp(1.2,1.8));
    let lean=0.26*(ramp(0.62,1.14)-ramp(1.3,1.9))+0.67*(ramp(2.02,2.77)-ramp(2.82,3.57));
    let root=ease([at+0.46+0.2*step, floor+bone(0)[1]-0.025*(walk*std::f64::consts::TAU).sin().abs()-0.15*ramp(2.,2.55), start-1.28*(1.-walk)+0.29*step],hip,sit);
    let rotate=|v|around(around(v,x,lean),y,yaw);
    let torso=matrix(rotate(x),rotate(y),rotate(z),sub(root,rotate(bone(0))));
    let mut poses=vec![torso;16];
    let blend=|a:M4,b:M4,u:f64,p:V3| {
        let col=|i| ease([a[i],a[i+1],a[i+2]],[b[i],b[i+1],b[i+2]],u);
        let right=norm(col(0));let ahead=norm(cross(right,col(4)));let up=cross(ahead,right);
        let rot=matrix(right,up,ahead,[0.;3]);
        matrix(right,up,ahead,sub(ease(point(&a,p),point(&b,p),u),point(&rot,p)))
    };
    for k in [0,1,8,9] {poses[k]=blend(torso,seated[k],ramp(2.84,3.67),bone(k))}
    let direct=|p:V3,q:V3,a:V3,b:V3|{
        let v=norm(sub(q,p));let w=norm(sub(b,a));let axis=cross(v,w);
        let r=|n|around(n,if len(axis)<1e-6{x}else{norm(axis)},len(axis).atan2(dot(v,w)));
        matrix(r(x),r(y),r(z),sub(a,r(p)))
    };
    for k in [2,5,10,13] {
        let arm=k<10;
        let (p,q,r)=(bone(k),bone(k+1),bone(k+2));
        let s=p[0].signum();
        let a=point(&poses[if arm{1}else{0}],p);
        let last=if arm && s>0. {ramp(4.14,4.55)}else if arm {ramp(2.22,3.32)}else if s>0. {ramp(3.12,3.73)}else{ramp(2.2,3.02)};
        let end=if arm {
            let swing=(walk*std::f64::consts::TAU).sin()*s*0.23;
            let loose=add(a,rotate([s*0.08,-0.55,0.12+swing]),1.);
            if s<0. {ease(loose,grip,ramp(0.58,1.15)-ramp(1.61,2.07))}
            else {ease(loose,latch(0.04,-0.11),ramp(1.86,2.62))}
        } else {
            let (step1,step2)=if s>0. {(ramp(0.,0.46),ramp(0.86,1.19))}else{(ramp(0.4,0.91),0.)};
            let lift=|u:f64| 4.*u*(1.-u);
            let foot=[at+0.46+s*0.105+step*0.2,floor+f.fit[0]+0.08*(lift(step1)+lift(step2)),start-1.28+if s>0.{0.77*step1+0.51*step2}else{0.25+1.03*step1}];
            let pivot=ease(foot,[at+if s>0.{0.38}else{0.16},floor+f.fit[0]+0.09*lift(ramp(1.73,2.27)),hip[2]+if s>0.{0.08}else{0.28}],ramp(1.73,2.27));
            add(pivot,y,0.52*lift(last))
        };
        let goal=ease(end,target(k+2),last);
        let pole=if arm {[s*0.56,-1.,-0.3]}else{rotate([0.3*s,0.,1.])};
        let (b,c)=joint(a,goal,pole,len(sub(q,p)),len(sub(r,q)));
        poses[k]=direct(p,q,a,b);poses[k+1]=direct(q,r,b,c);
        poses[k+2]=if arm {poses[k+1]}else{matrix(rotate(x),rotate(y),rotate(z),sub(c,rotate(r)))};
        for j in k..k+3 {poses[j]=blend(poses[j],seated[j],clamp((last-0.7)/0.3,0.,1.),bone(j))}
    }
    poses.iter().map(|m|mul(body,m)).collect()
}

fn joint(a:V3,goal:V3,pole:V3,l:f64,r:f64)->(V3,V3) {
    use dsf::math::*;
    let way=sub(goal,a); let d=clamp(len(way),(l-r).abs()+1e-5,l+r-1e-5);
    let v=if len(way)<1e-6 {[0.,0.,1.]} else {norm(way)};
    let u=(d*d+l*l-r*r)/(2.*d);
    let mut n=cross(v,pole);
    if len(n)<1e-6 {n=cross(v,if v[0].abs()<0.8 {[1.,0.,0.]}else{[0.,1.,0.]})}
    (add(add(a,v,u),norm(cross(n,v)),(l*l-u*u).max(0.).sqrt()),add(a,v,d))
}
#[test]
fn entry_limb_lengths() {
    for i in 0..=100 {
        let (q,r)=joint([0.;3],[0.,0.,i as f64/100.],[0.,0.,1.],0.36,0.32);
        assert!((len(q)-0.36).abs()<1e-7 && (len(sub(r,q))-0.32).abs()<1e-7);
    }
}
