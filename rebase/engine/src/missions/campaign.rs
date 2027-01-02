//! The story, run by the game's own challenge system (campaign.lua). Here: its scenes as films, the cars its scripts put out and who
//! drives them. It has scripts of its own, apart from those of free driving. What is not built stops it with its name.
use super::{chauffeur::{streets, Chauffeur, Course}, trial::objects::{self, Objects}, *};
use crate::{cutscene::{Scene, WORD}, film::Film, locks::Lock, map::hotspot::door, righting::Righting, roads::Roads};

/// Steps of the story that were driven to their end here. The next one is not begun
pub const BUILT: u32 = 3;
/// From this number on a blow names a car of the scripts by its own number there (host.lua)
pub const CAST: u64 = 1 << 40;
/// Loading and fading between a scene and the car, in steps of the scripts
const WAIT: usize = 20 * 120;

/// What the scripts say about one of their cars
#[derive(Clone, Debug, PartialEq)]
pub struct Told { pub uid: u32, pub model: u32, pub at: V3, pub heading: f64, pub vel: V3, heavy: bool, pub siren: bool, pub safe: bool, what: String, to: Option<V3>, way: Vec<(String, bool)>, prey: u32, top: f64, lead: Option<f64>, /* how hard blows hit it */ pub scale: f64, /* it comes back on its wheels by itself */ rights: bool, /* its light trail: colour and alpha, how long, 1 in metres or 2 in seconds */ pub beam: Option<[f64; 6]> }
/// A car of the mission that the player does not sit in. id: for the caller, its number in the traffic
pub struct Actor { pub uid: u32, pub id: u64, pub car: Vehicle, pub input: Input, hands: Chauffeur, /* a place ahead of where it was put out, for wandering */ ahead: V3, /* where it drove, a point every 4 m: whoever is after it drives there too */ trail: Vec<V3>, righting: Righting, /* the chase in the alley: None before it has begun, does he catch up */ charges: Option<bool> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase { /* the film at hand */ Scene, /* the player's car waits for its place: `seat` */ Seat, Drive, Lost, /* the last step that is built is over */ Over }

pub struct Campaign { session: Missions, world: Arc<World>, game: PathBuf, roads: Arc<Roads>, pub film: Film, pub phase: Phase, /* the step being played, from 1 */ pub step: u32, /* the script lets the player drive */ pub free: bool, /* the look of the picture it asks for, a number in MOODS */ pub mood: Option<usize>, /* good driving earns willpower (blockWillpower in missionprogression.lua) */ pub pays: bool, mine: u32, told: Vec<Told>, pub cast: Vec<Actor>, hands: Chauffeur, /* lines of the routes, by their streets */ lines: Vec<(Vec<(String, bool)>, Vec<V3>)>, /* cars left to the traffic */ left: Vec<u32>, /* the text that says why it was lost */ pub reason: u32, guide: Chauffeur, /* the part of the city that is open, and its name */ lock: Option<(String, Arc<Lock>)>, /* the alley of a chase: its street, the middle of it as the player drives */ alley: Option<(u32, Vec<V3>)>, /* boxes, bins and bags of the mission, and which of its sets they are */ pub objects: Option<Objects>, set: u32, /* the scripts want the camera at the driver's eyes */ pub eyes: bool, /* a speed the scripts gave his car, until it is taken */ pub kick: Option<V3>, /* the text in the middle, 0: none */ pub prompt: u32 }

/// "LOOK BACK" in the list of keys
pub const LOOK: u32 = 236725;
/// AlleyChaser puts its car so far behind the player (0x81AB50)
const CLOSE: f64 = 10.;
/// How fast the car behind the player drives in the alley (0x81A500; the numbers: 0xF305EC). v: how fast the player is. It rushes at him, lets him go, and comes again
fn chasing(charges: &mut bool, gap: f64, v: f64) -> f64 {
    if !*charges { *charges = gap >= 10.; return (v - 10.).max(0.); }
    if gap <= 3. { *charges = false; return 0.; }
    if gap <= 6. && v > 35. { *charges = false; }
    (2. * v).max(40.)
}

impl Campaign {
    pub fn open(game: &Path, world: Arc<World>, miles: bool, step: u32) -> Res<Self> {
        if !(1..=BUILT).contains(&step) { return Err(format!("step {step} of the story is not built")); }
        let mut session = Missions::read(game, world.clone(), miles)?;
        session.vm.run(include_bytes!("objects.lua"), "objects.lua")?;
        session.vm.run(include_bytes!("campaign.lua"), "campaign.lua")?;
        session.vm.call("campaign_open", &[(step as f64).into()])?;
        let mut c = Self { session, world, game: game.into(), roads: Arc::new(Roads::read(game)?), film: Film::default(), phase: Phase::Drive, step, free: false, mood: None, pays: false, mine: 0, told: vec![], cast: vec![], hands: Chauffeur::default(), lines: vec![], left: vec![], reason: 0, guide: Chauffeur::default(), lock: None, alley: None, objects: None, set: 0, eyes: false, kick: None, prompt: 0 };
        c.wait()?;
        Ok(c)
    }
    /// The part of the city that is open in this step. None: all of it
    pub fn lock(&self) -> Option<&Arc<Lock>> { self.lock.as_ref().map(|l| &l.1) }
    /// The first three missions show only the small map and have no abilities (showHUDElements in localplayer.lua, hintBlockedInMissions, blockAbilities)
    pub fn bare(&self) -> bool { self.step <= 3 }
    pub fn signs(&self) -> &Signs { &self.session.signs }
    /// The player's car as the scripts want it
    pub fn seat(&self) -> Option<&Told> { self.told.iter().find(|t| t.uid == self.mine) }
    pub fn told(&self, uid: u32) -> Option<&Told> { self.told.iter().find(|t| t.uid == uid) }
    /// Cars that stand for the scripts and not in the city yet
    pub fn fresh(&self) -> Vec<Told> {
        if self.phase != Phase::Drive { return vec![]; }
        self.told.iter().filter(|t| t.uid != self.mine && !self.cast.iter().any(|a| a.uid == t.uid)).cloned().collect()
    }
    pub fn join(&mut self, t: &Told, id: u64, mut car: Vehicle, world: &World) {
        car.place(world, t.at, t.heading.to_degrees());
        car.vel = t.vel;
        car.rolling(car.speed(), 1);
        let ahead = add(car.pos, car.z, 200.);
        self.cast.push(Actor { uid: t.uid, id, car, input: Input::default(), hands: Chauffeur::default(), ahead, trail: vec![], righting: Righting::default(), charges: None });
    }
    /// Cars that the scripts gave up, and whether they stay in the traffic
    pub fn gone(&mut self) -> Vec<(Actor, bool)> {
        let (told, mine, left) = (&self.told, self.mine, std::mem::take(&mut self.left));
        self.cast.extract_if(.., |a| a.uid == mine || !told.iter().any(|t| t.uid == a.uid)).map(|a| { let stays = left.contains(&a.uid); (a, stays) }).collect()
    }

    /// The scripts alone, without the city, until they show a scene or put the player into a car
    fn wait(&mut self) -> Res<()> {
        let was = std::mem::replace(&mut self.mine, 0);
        for _ in 0..WAIT {
            self.session.vm.call("campaign_step", &[])?;
            self.look()?;
            if self.phase == Phase::Scene || self.phase == Phase::Over { return Ok(()); }
            if self.mine != 0 && self.mine != was { self.phase = Phase::Seat; return Ok(()); }
        }
        Err("the story did not go on after loading".into())
    }
    /// The film was shown, or skipped
    pub fn shown(&mut self) -> Res<()> {
        if self.phase != Phase::Scene { return Ok(()); }
        self.phase = Phase::Drive;
        self.session.vm.call("campaign_scene_over", &[])?;
        self.wait()
    }
    /// The player's car stands where `seat` says
    pub fn begin(&mut self) { if self.phase == Phase::Seat { self.phase = Phase::Drive; self.hands = Chauffeur::default(); } }

    fn look(&mut self) -> Res<()> {
        let v = self.session.vm.call("campaign_state", &[])?;
        let [scene, free, step, lost, mine, cars, left, doors, reason, lock, set, eyes, kick, prompt, moods, pays] = v.list() else { return Err("a state of the story that cannot be read".into()) };
        let whole = |v: &Value| v.number().filter(|n| *n >= 0.).map(|n| n as u32).ok_or("a state of the story that cannot be read");
        (self.free, self.step, self.mine, self.eyes) = (free.yes(), whole(step)?, whole(mine)?, eyes.yes());
        let text = |v: &Value| v.text().and_then(|t| t.trim_start_matches("ID:").parse().ok());
        if let Ok(v) = numbers(kick).try_into() { self.kick = Some(v); }
        self.prompt = text(prompt).unwrap_or(0);
        self.pays = pays.yes();
        self.mood = moods.text().and_then(|t| t.split(' ').rev().find_map(|n| crate::media::MOODS.iter().position(|m| m.0 == n)));
        self.told = cars.list().iter().map(Told::read).collect::<Option<_>>().ok_or("a car of the story that cannot be read")?;
        self.world.open(doors.list().iter().filter_map(|d| u64::from_str_radix(d.text()?.trim_start_matches("0x"), 16).ok()).fold(0, |a, d| a | door(d)));
        if let Some(n) = text(reason) { self.reason = n; }
        let lock = lock.text().unwrap_or("");
        if self.lock.as_ref().map_or("", |l| &l.0) != lock {
            self.lock = if lock.is_empty() { None } else { Some((lock.into(), Arc::new(Lock::read(&self.game, lock)?))) };
        }
        let set = whole(set)?;
        if set != self.set {
            self.objects = if set == 0 { None } else { Some(Objects::new(objects::read(&mut self.session.vm, "campaign_objects", &self.game, None)?)) };
            self.set = set;
        }
        self.left.extend(numbers(left).iter().map(|n| *n as u32));
        for t in &self.told { if !t.way.is_empty() && !self.lines.iter().any(|l| l.0 == t.way) { self.lines.push((t.way.clone(), streets(&self.roads, &t.way).ok_or("a route of the story over a street that is not on the map")?)); } }
        if lost.yes() { self.phase = Phase::Lost; } else if self.step > BUILT { self.phase = Phase::Over; }
        else if let Some(id) = scene.text().filter(|t| !t.is_empty() && self.phase != Phase::Scene) {
            let s = Scene::open(&self.game, id)?;
            if let Some(m) = s.movie() { crate::data::film_of(&self.game, &m.file)?; }
            let mut f = Film { take: format!("{WORD}{id}"), ..Default::default() };
            s.fill(&mut f)?;
            if f.shots.is_empty() || f.long() <= 0. { return Err(format!("the scene {id} has no pictures")); }
            (self.film, self.phase) = (f, Phase::Scene);
            self.session.signs.clear();
        }
        Ok(())
    }

    /// What the player's hands do, or what the scripts do with his car
    pub fn input(&mut self, car: &Vehicle, own: Input) -> Input {
        if self.phase != Phase::Drive { return Input { hand: true, ..Default::default() }; }
        let Some(t) = self.seat().filter(|t| !t.what.is_empty()).cloned() else { return if self.free { Input { boost: false, ram: false, ..own } } else { Input::default() } };
        let mut hands = std::mem::take(&mut self.hands);
        let input = self.order(&t, car).map_or(Input::default(), |(way, top)| hands.drive(&self.roads, car, way, top));
        self.hands = hands;
        input
    }
    /// Where to and how fast at most. The player is part of it: the game keeps some cars near him (rubberBand)
    fn order(&self, t: &Told, me: &Vehicle) -> Option<(Course<'_>, f64)> {
        let car = |uid: u32| if uid == self.mine { Some(me) } else { self.cast.iter().find(|a| a.uid == uid).map(|a| &a.car) };
        Some(match t.what.as_str() {
            "FollowRoute" | "GetToPosition" => {
                // ours, a guess at its rubberBand: faster the closer the player is to the distance asked for, slower the further he is behind
                let top = match t.lead { Some(d) => { let gap = len(sub(car(t.uid)?.pos, me.pos)); t.top.min((me.speed() + 0.4 * (d.abs().max(20.) - gap)).max(t.top.min(18.))) } None => t.top };
                (match self.lines.iter().position(|l| l.0 == t.way) { Some(k) => Course::Along(k as u64, &self.lines[k].1), None => Course::To(t.to?) }, top)
            }
            "Chase" => { let c = car(t.prey)?; let gap = len(sub(c.pos, car(t.uid)?.pos)); (self.behind(t.prey).unwrap_or(Course::To(c.pos)), t.top.min(c.speed().max(5.) + 0.3 * (gap - 12.)).max(0.)) }
            "Wander" => (Course::To(self.cast.iter().find(|a| a.uid == t.uid)?.ahead), t.top.min(15.)),
            _ => return None,
        })
    }
    /// After a car of the scripts, where it drove
    fn behind(&self, uid: u32) -> Option<Course<'_>> { self.cast.iter().find(|a| a.uid == uid && a.trail.len() > 5).map(|a| Course::Along(1000 + uid as u64, &a.trail)) }

    /// For tests and scripts of play.rs: a player who stays behind the car that is marked, or drives to the sign
    pub fn guide(&mut self, me: &Vehicle, most: f64) -> Input {
        // the sign on the road, not the one that floats over it
        let goal = self.signs().list().filter(|s| s.gadget == 5 || s.gadget == 15).map(|s| s.at).min_by(|a, b| a[1].total_cmp(&b[1]));
        if let (Phase::Drive, Some((_, line)), true) = (self.phase, &self.alley, self.eyes) {
            return self.guide.drive(&self.roads, me, Course::Along(2, line), most);
        }
        let Some(goal) = goal.filter(|_| self.phase == Phase::Drive) else { return Input { hand: true, ..Default::default() } };
        let prey = self.cast.iter().find(|a| len(sub(a.car.pos, goal)) < 6.);
        let mut hands = std::mem::take(&mut self.guide);
        let input = match prey {
            Some(a) => hands.drive(&self.roads, me, self.behind(a.uid).unwrap_or(Course::To(a.car.pos)), most.min(a.car.speed().max(5.) + 0.3 * (len(sub(a.car.pos, me.pos)) - 15.))),
            None => hands.drive(&self.roads, me, Course::To(goal), most.min(35.)),
        };
        self.guide = hands;
        input
    }

    /// AlleyChaser: along the middle of the alley the player is in. Driver.exe moves the car along it without physics, here it drives
    fn chase(&mut self, i: usize, world: &World, me: &Vehicle) -> Option<f64> {
        if let Some(r) = self.roads.under(me.pos).filter(|r| !self.roads.drives(*r) && self.alley.as_ref().is_none_or(|a| a.0 != *r)) {
            let long = self.roads.roads[r as usize].long;
            let n = (long / 4.).ceil().max(1.);
            let mut line: Vec<V3> = (0..=n as usize).map(|k| self.roads.at(r, long * k as f64 / n).0).collect();
            if dot(self.roads.at(r, self.roads.along(r, 0., me.pos).0).1, me.z) < 0. { line.reverse(); }
            self.alley = Some((r, line));
        }
        let (r, line) = self.alley.as_ref()?;
        let a = &mut self.cast[i];
        if a.charges.is_none() {
            let (p, t) = { let s = self.roads.along(*r, 0., me.pos).0; let t = self.roads.at(*r, s).1; let way = if dot(t, me.z) < 0. { -1. } else { 1. }; let long = self.roads.roads[*r as usize].long; let (p, t) = self.roads.at(*r, clamp(s - way * CLOSE, 0., long)); (p, mulk(t, way)) };
            a.car.place(world, p, t[0].atan2(t[2]).to_degrees());
            a.car.vel = mulk(a.car.z, me.speed());
            a.car.rolling(me.speed(), 1);
            a.charges = Some(true);
        }
        // at its end nobody drives on
        if line.last().is_some_and(|e| len(sub(*e, a.car.pos)) < 12.) { return Some(0.); }
        Some(chasing(a.charges.as_mut()?, len(sub(a.car.pos, me.pos)), me.speed()))
    }

    /// One step of the physics for the cars of the scripts
    pub fn drive(&mut self, world: &World, me: &Vehicle) {
        for i in 0..self.cast.len() {
            let Some(t) = self.told(self.cast[i].uid).cloned() else { continue };
            let chase = if t.what == "Alley" { self.chase(i, world, me) } else { None };
            let mut hands = std::mem::take(&mut self.cast[i].hands);
            let input = match chase.and_then(|top| Some((Course::Along(1, &self.alley.as_ref()?.1), top))).or_else(|| self.order(&t, me)) { Some((way, top)) => hands.drive(&self.roads, &self.cast[i].car, way, top), None => Input { hand: true, ..Default::default() } };
            let a = &mut self.cast[i];
            (a.hands, a.input) = (hands, input);
            if a.trail.last().is_none_or(|p| len(sub(*p, a.car.pos)) > 4.) { a.trail.push(a.car.pos); }
            a.car.step(world, a.input);
            if t.rights { a.righting.alone(&mut a.car, world, 1. / 120.); }
        }
    }
    /// The player's car against the things of the mission
    pub fn touch(&mut self, car: &mut Vehicle, from: V3, slows: bool, world: &World, dt: f64) -> Res<()> {
        if self.phase != Phase::Drive { return Ok(()); }
        self.objects.as_mut().map_or(Ok(()), |o| o.hit(&mut self.session.vm, car, from, slows, world, dt))
    }
    /// A push from the traffic; a car with "infinite mass" does not feel it
    pub fn pushed(&mut self, id: u64, push: V3, turn: f64) {
        let Some(k) = self.cast.iter().position(|a| a.id == id) else { return };
        if self.told(self.cast[k].uid).is_some_and(|t| t.heavy) { return; }
        let c = &mut self.cast[k].car;
        (c.vel, c.ang) = (add(c.vel, push, 1.), add(c.ang, c.y, turn));
    }

    /// The scripts, 120 times a second. back: does he look behind; hurt: how broken the car with this uid is
    pub fn step(&mut self, dt: f64, car: &Car, input: Input, back: bool, blows: &[Blow], hurt: &dyn Fn(u64) -> f64) -> Res<()> {
        if self.phase != Phase::Drive { return Ok(()); }
        for b in blows { self.session.blow(b)?; }
        self.session.rest += dt;
        while self.session.rest + 1e-9 >= TICK && self.phase == Phase::Drive {
            self.session.rest -= TICK;
            let vm = &mut self.session.vm;
            vm.call("mission_input", &[input.gas.into(), input.brake.into(), input.steer.into(), input.hand.into(), false.into(), false.into()])?;
            vm.call("mission_look", &[back.into()])?;
            vm.call("mission_pose", &car.pose())?;
            for a in &self.cast { let mut v = vec![(a.uid as f64).into()]; v.extend(all(a.car.pos)); v.extend([a.car.heading().to_radians(), a.car.speed(), hurt(a.id)].map(Value::from)); vm.call("campaign_pose", &v)?; }
            vm.call("campaign_step", &[])?;
            let was = self.mine;
            self.look()?;
            if self.phase == Phase::Drive && self.mine != was && self.mine != 0 { self.phase = Phase::Seat; }
            let list = self.session.vm.call("mission_markers", &[])?;
            self.session.signs.tell(&list, TICK)?;
        }
        Ok(())
    }
}

/// The city is whole again
impl Drop for Campaign { fn drop(&mut self) { self.world.open(0); } }

impl Told {
    fn read(v: &Value) -> Option<Told> {
        let v = v.list();
        let n = |i: usize| v.get(i)?.number().filter(|n| n.is_finite());
        Some(Told { uid: n(0)? as u32, model: n(1)? as u32, at: [n(2)?, n(3)?, n(4)?], heading: n(5)?, vel: [n(6)?, n(7)?, n(8)?], heavy: v.get(9)?.yes(), siren: v.get(10)?.yes(), safe: v.get(11)?.yes(), what: v.get(12)?.text()?.into(), to: numbers(v.get(13)?).try_into().ok(), way: v.get(14)?.list().iter().map(|p| Some((p.list().first()?.text()?.into(), p.list().get(1)?.yes()))).collect::<Option<_>>()?, prey: n(15)? as u32, top: n(16)?, lead: n(17), scale: n(18)?, rights: v.get(19)?.yes(), beam: numbers(v.get(20)?).try_into().ok() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data, vehicle::STEP};

    /// Plays a step in the empty city. Returns the phase at the end, the seconds, and how often the player lost sight of the second car
    fn play(step: u32, drives: bool) -> Option<(Campaign, f64)> {
        let game = data::need_game().ok()?;
        let world = Arc::new(World::new(data::map(&game).unwrap().collision(|_| true).unwrap()));
        let garage = data::garage(&game).unwrap();
        let mut c = Campaign::open(&game, world.clone(), true, step).unwrap();
        assert_eq!((c.phase, c.film.scene()), (Phase::Scene, Some(["8", "9", "2"][step as usize - 1])));
        c.shown().unwrap();
        assert_eq!(c.phase, Phase::Seat);
        let t = c.seat().unwrap().clone();
        assert_eq!(t.model, 62);
        let mut me = Vehicle::new(&garage.load(t.model, 0).unwrap().drive, &*world);
        me.player();
        me.place(&*world, t.at, t.heading.to_degrees());
        me.vel = t.vel;
        me.rolling(me.speed(), 1);
        println!("begins with {:.1} m/s", len(t.vel));
        c.begin();
        let (mut time, mut prompt) = (0f64, 0);
        while time < 150. {
            for t in c.fresh() { let car = Vehicle::new(&garage.load(t.model, 0).unwrap().drive, &*world); c.join(&t, t.uid as u64, car, &world); println!("{time:.1} s: car {} model {} at {:.0?}", t.uid, t.model, t.at); }
            for (a, stays) in c.gone() { println!("{time:.1} s: car {} is given up, stays {stays}", a.uid); }
            let own = if drives { c.guide(&me, if step == 3 { 20. } else { 60. }) } else { Input { hand: true, ..Default::default() } };
            let input = c.input(&me, own);
            me.step(&*world, input);
            c.drive(&world, &me);
            c.step(STEP, &Car::of(&me, 0., None, None), input, false, &[], &|_| 0.).unwrap();
            if let Some(v) = c.kick.take() { println!("{time:.2} s: the scripts give him {:.1} m/s", len(v)); me.vel = v; me.rolling(me.speed(), 1); }
            if c.prompt != prompt { prompt = c.prompt; println!("{time:.1} s: text {prompt}"); }
            if (time * 240.).round() as u64 % 1200 == 0 { println!("{time:.0} s: free {} me {:.0?} {:.0} m/s, others {:?}", c.free, me.pos, me.speed(), c.cast.iter().map(|a| (a.uid, a.car.pos.map(f64::round), a.car.speed().round())).collect::<Vec<_>>()); }
            time += STEP;
            if c.phase != Phase::Drive { break; }
        }
        println!("step {} {:?} after {time:.1} s, not built: {:?}", c.step, c.phase, c.session.missing().unwrap());
        Some((c, time))
    }
    #[test]
    fn the_first_drive_leads_to_the_second_scene() {
        let Some((mut c, time)) = play(1, true) else { return };
        assert_eq!((c.step, c.phase, c.film.scene()), (2, Phase::Scene, Some("9")));
        assert!(time < 120.);
        c.shown().unwrap();
        assert_eq!((c.phase, c.seat().unwrap().model), (Phase::Seat, 62));
    }
    #[test]
    fn jericho_leads_through_the_city_to_the_alley() {
        let Some((c, _)) = play(2, true) else { return };
        assert_eq!((c.step, c.phase, c.film.scene()), (3, Phase::Scene, Some("2")));
    }
    #[test]
    fn he_rushes_at_the_player_and_lets_him_go() {
        let mut c = true;
        assert_eq!((chasing(&mut c, 9., 15.), chasing(&mut c, 9., 30.), c), (40., 60., true));
        assert_eq!((chasing(&mut c, 3., 15.), c), (0., false));
        assert_eq!((chasing(&mut c, 5., 15.), c, chasing(&mut c, 10., 15.), c), (5., false, 5., true));
        assert_eq!((chasing(&mut c, 5., 36.), c), (72., false));
    }
    /// The third mission asks for a text the game has in no language: LOOK shows its own "LOOK BACK" instead
    #[test]
    fn the_text_to_look_back_is_not_in_the_game() {
        let Ok(game) = data::need_game() else { return };
        for l in (0..crate::lang::ALL.len()).filter(|l| *l == 0 || crate::media::speaks(&game, *l)) {
            let t = crate::media::strings(&game, l).unwrap();
            assert!(!t.contains_key(&170895) && t.get(&LOOK).is_some_and(|t| !t.is_empty()), "language {l}");
        }
    }
    /// Each step has the lock that the game's list of missions names, and its cars start inside
    #[test]
    fn each_step_opens_its_own_part_of_the_city() {
        let Ok(game) = data::need_game() else { return };
        let world = Arc::new(World::new(data::map(&game).unwrap().collision(|_| true).unwrap()));
        for (step, name) in [(1, "CityLockingLevel11_Exposition_Part1"), (2, "CityLockingLevel12_Exposition_Part2"), (3, "CityLockingLevel1")] {
            let mut c = Campaign::open(&game, world.clone(), true, step).unwrap();
            c.shown().unwrap();
            assert_eq!(c.lock.as_ref().map(|l| l.0.as_str()), Some(name));
            let l = c.lock().unwrap();
            assert!(c.told.iter().all(|t| l.room(t.at) > 0.), "{name}");
            for (_, line) in &c.lines { for p in line { assert!(l.room(*p) > 0., "{name}: the route leaves it at {p:?}, {} m", l.room(*p)); } }
        }
    }
    #[test]
    fn the_alley_goes_by_itself_to_its_end() {
        let Ok(game) = data::need_game() else { return };
        let roads = Roads::read(&game).unwrap();
        for p in [[249.62886, 24.252127, 1777.9122], [288.7191, 21.805239, 1755.4131]] { let u = roads.under(p).unwrap(); let q = &roads.roads[u as usize]; println!("{u} {} long {} ends {:?} {:?} drives {}", roads.along(u, 0., p).0, q.long, roads.at(u, 0.).0, roads.at(u, q.long).0, roads.drives(u)); }
        let Some((c, _)) = play(3, true) else { return };
        assert_eq!((c.step, c.phase), (4, Phase::Over));
    }
    #[test]
    fn who_stands_still_loses_him() {
        let Some((c, _)) = play(2, false) else { return };
        assert_eq!((c.step, c.phase), (2, Phase::Lost));
    }
    #[test]
    fn steps_that_are_not_built_are_not_begun() {
        let Ok(game) = data::need_game() else { return };
        let world = Arc::new(World::new(data::map(&game).unwrap().collision(|_| true).unwrap()));
        for n in [0, BUILT + 1] { assert!(Campaign::open(&game, world.clone(), true, n).is_err()); }
    }
}
