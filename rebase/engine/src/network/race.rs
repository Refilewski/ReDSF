//! A race over the network in the city. The rules are in `dsf::online::race`; the courses, the gates and the cars are the
//! game's. Not there yet: what races of split screen lack too (`playing/contest.rs`), and the game's own pages and score list.
use super::*;
use crate::menu::{Board, Duty, EndCard};
use dsf::{missions::markers::Signs, online::race::{self, Match, News, Phase, Seen, State}, race::{Gate, Kind, HURT}};

pub struct Played {
    /// As the host told it last, or as it is here
    state: State,
    /// When he said it, by his clock, and when it came
    told: u32,
    heard: Instant,
    gates: Vec<Gate>,
    /// What stands at each gate
    signs: Vec<Signs>,
    /// Only the host judges
    rules: Option<Match>,
    /// Courses already driven in this race
    driven: Vec<usize>,
}
impl Played {
    /// Between two messages the time goes on here, so that everybody starts in the same moment
    fn clock(&self) -> f64 { self.state.clock + self.heard.elapsed().as_secs_f64().min(1.) }
    fn runs(&self) -> bool { self.state.phase == Phase::Run || self.state.phase == Phase::Count && self.clock() >= 0. }
    fn held(&self, me: usize) -> bool { self.state.seats[me].here && self.state.phase != Phase::Over && (!self.runs() || self.state.seats[me].done) }
    fn next(&self, me: usize) -> Option<usize> { self.state.next(me).filter(|_| !matches!(self.state.phase, Phase::Ends | Phase::Over)) }
}

/// "3rd place" and so on, as words.txt has them
const PLACES: [&str; PLAYERS] = ["1st place", "2nd place", "3rd place", "4th place", "5th place", "6th place", "7th place", "8th place"];

/// The drivers in their order as one number, for tests: the same on every computer when all agree
fn order(q: &State) -> f64 { q.standing().iter().fold(0., |n, k| n * 10. + *k as f64 + 1.) }

impl Session {
    fn me(&self) -> usize { self.room.slot().unwrap_or(0) as usize }
}

impl Game {
    fn drawn<T: Copy>(&mut self, all: &[T]) -> T { all[((self.rnd.next() * all.len() as f64) as usize).min(all.len() - 1)] }
    /// A course that was not driven yet, and one of its cars for everybody
    fn net_draw(&mut self, kind: Kind, driven: &[usize], which: Option<usize>) -> (usize, u32) {
        let left: Vec<usize> = race::courses(kind).filter(|n| !driven.contains(n)).collect();
        let n = which.unwrap_or_else(|| self.drawn(&left));
        (n, self.drawn(race::cars(kind, n)))
    }
    fn net_course(&mut self, kind: Kind, n: usize) -> Res<(Vec<Gate>, Vec<Signs>, (V3, f64))> {
        self.open_dares()?;
        let now = dsf::missions::Car::of(&self.car, 0., None, None);
        let [file, name, start] = kind.names(n);
        self.playing.missions.as_mut().ok_or("no scripts")?.race_course(self.id, &now, "scriptscompetitive", [&file, &name, &start])
    }
    /// The own car to its place on the line
    fn net_grid(&mut self, (at, heading): (V3, f64), car: u32, place: u8, me: usize) -> Res<()> {
        self.stand_down();
        if self.id != car || self.body != 0 { self.choose(car, 0)?; }
        // one car for all, each in another paint
        self.model.paint = me % self.model.paints.len().max(1);
        self.put(race::spot(at, heading, place as usize), heading.to_degrees())?;
        let guest = self.guest();
        self.traffic.cars.retain(|c| !guest && len(sub(c.pos, at)) > 80.);
        Ok(())
    }

    /// The host begins a race for everybody in the room. which: the number of the course; None: drawn
    pub fn net_race(&mut self, kind: Kind, which: Option<usize>) -> Res<()> {
        let Some(s) = &self.net else { return Err("a race over the network needs a game".into()) };
        if !s.room.host() { return Err(dsf::lang::say("Only the host can begin a race")); }
        if s.room.connected() == 0 { return Err(dsf::lang::say("A race needs at least two players")); }
        if which.is_some_and(|n| !race::courses(kind).contains(&n)) { return Err("there is no such course".into()); }
        let mut here = s.room.seen().map(|s| s.is_some());
        here[0] = true;
        let game = s.games.wrapping_add(1);
        let (n, car) = self.net_draw(kind, &[], which);
        let (gates, signs, start) = self.net_course(kind, n)?;
        dsf::log::note(&format!("online {}: course {n}, {} gates, car {car}", kind.title(), gates.len()));
        let rules = Match::new(game, kind, n, car, gates.clone(), start, here)?;
        self.net_grid(start, car, rules.state.seats[0].grid, 0)?;
        if let Some(s) = &mut self.net {
            s.games = game;
            s.race = Some(Played { state: rules.state.clone(), told: 0, heard: Instant::now(), gates, signs, rules: Some(rules), driven: vec![n] });
        }
        Ok(())
    }
    /// The next round on another course
    fn net_round(&mut self) -> Res<()> {
        let Some(mut p) = self.net.as_mut().and_then(|s| s.race.take()) else { return Ok(()) };
        let kind = p.state.kind;
        let (n, car) = self.net_draw(kind, &p.driven, None);
        let (gates, signs, start) = self.net_course(kind, n)?;
        if let Some(m) = &mut p.rules {
            m.again(n, car, gates.clone(), start)?;
            p.state = m.state.clone();
        }
        self.net_grid(start, car, p.state.seats[0].grid, 0)?;
        p.driven.push(n);
        (p.gates, p.signs, p.heard) = (gates, signs, Instant::now());
        if let Some(s) = &mut self.net { s.race = Some(p); }
        Ok(())
    }
    /// The host ends it for all
    pub fn net_race_end(&mut self) { if let Some(s) = self.net.as_mut().filter(|s| s.room.host()) { s.race = None; s.room.race = None; } }

    /// Once a picture, by the real time: a menu that is open stops nobody else. own: the place the others see
    pub(super) fn net_race_turn(&mut self, own: V3) -> Res<()> {
        if self.guest() { self.net_race_guest()?; } else { self.net_race_host(own); }
        if let Some(s) = self.net.as_mut() {
            let me = s.me();
            if let Some(q) = s.race.as_ref().map(|p| &p.state).filter(|q| q.phase == Phase::Over) { s.ended = [order(q), q.seats[me].points as f64, q.round as f64]; }
        }
        self.net_jump();
        Ok(())
    }
    fn net_race_host(&mut self, own: V3) {
        let id = self.id;
        let Some(s) = &mut self.net else { return };
        let Some(p) = &mut s.race else { s.room.race = None; return };
        let Some(m) = &mut p.rules else { return };
        let mut seen = s.room.seen();
        seen[0] = Some(Seen { at: own, car: id });
        let news = m.step(&seen, p.heard.elapsed().as_secs_f64());
        (p.state, p.heard) = (m.state.clone(), Instant::now());
        s.room.race = Some(p.state.clone());
        for n in &news {
            match n {
                News::Gate(0) => self.net_rings(dsf::sound::CHECKPOINT),
                News::Round | News::Over => self.net_rings(dsf::sound::DARE[0]),
                News::Next => if let Err(e) = self.net_round() { self.net_race_end(); dsf::log::note(&format!("the race stopped: {e}")); },
                News::End => self.net_race_end(),
                _ => {}
            }
        }
    }
    fn net_race_guest(&mut self) -> Res<()> {
        let Some(s) = &mut self.net else { return Ok(()) };
        let me = s.me();
        let Some((ms, state)) = s.room.told() else { s.race = None; return Ok(()) };
        if !state.seats[me].here { s.race = None; return Ok(()); }
        match &mut s.race {
            Some(p) if (p.state.game, p.state.round) == (state.game, state.round) => {
                if ms <= p.told { return Ok(()); }
                let was = std::mem::replace(&mut p.state, state.clone());
                (p.told, p.heard) = (ms, Instant::now());
                let over = |s: &State| matches!(s.phase, Phase::Ends | Phase::Over);
                let (gate, ends) = (p.state.seats[me].passed > was.seats[me].passed, over(&p.state) && !over(&was));
                if gate { self.net_rings(dsf::sound::CHECKPOINT); }
                if ends { self.net_rings(dsf::sound::DARE[0]); }
            }
            _ => {
                let (state, heard) = (state.clone(), Instant::now());
                let (gates, signs, start) = self.net_course(state.kind, state.course)?;
                if gates.len() != state.gates as usize { return Err("the host has another course".into()); }
                self.net_grid(start, state.car, state.seats[me].grid, me)?;
                if let Some(s) = &mut self.net { s.race = Some(Played { state, told: ms, heard, gates, signs, rules: None, driven: vec![] }); }
            }
        }
        Ok(())
    }
    fn net_rings(&self, id: u32) { if let Some(s) = &self.sound { s.ui(id); } }

    pub fn net_input(&self, input: Input) -> Input {
        match self.net.as_ref().and_then(|s| Some(s.race.as_ref()?.held(s.me()))) {
            Some(true) => Input { hand: true, ..Default::default() },
            _ => input,
        }
    }
    /// A race does not end in a wreck
    pub(super) fn net_hurt(&mut self) { if self.net.as_ref().is_some_and(|s| s.race.is_some()) { self.damage.total = self.damage.total.min(HURT); } }

    /// As `contest_ahead`, `contest_gate` and `contest_duty` of split screen
    pub fn net_ahead(&self) -> Option<f64> {
        let s = self.net.as_ref()?;
        let p = s.race.as_ref()?;
        let d = sub(p.gates.get(p.next(s.me())?)?.at, self.car.pos);
        Some(d[0].atan2(d[2]).to_degrees())
    }
    pub fn net_gate(&self) -> Option<&Signs> {
        let s = self.net.as_ref()?;
        let p = s.race.as_ref()?;
        p.signs.get(p.next(s.me())?)
    }
    pub fn net_duty(&self) -> Option<Duty> {
        let s = self.net.as_ref()?;
        let Some(p) = &s.race else { return Some(self.net_skills_duty(self.at_hand())) };
        let me = s.me();
        let (q, seat) = (&p.state, &p.state.seats[me]);
        let (say, sprint) = (dsf::lang::say, q.kind == Kind::Sprint);
        let place = |n: usize| say(PLACES[n.clamp(1, PLAYERS) - 1]);
        let mut d = Duty::default();
        let points = if sprint { format!("   {}", say(&format!("{} points", seat.points))) } else { String::new() };
        if matches!(q.phase, Phase::Ends | Phase::Over) {
            let over = q.phase == Phase::Over;
            let at = if over { q.standing().iter().position(|k| *k == me).map_or(1, |i| i + 1) } else { seat.place as usize };
            let won = at == 1;
            let title = if over && won { say("You won") } else { place(at) };
            d.end = Some(EndCard { won, title, text: say(q.kind.title()) + &points, pays: 0, keys: Default::default() });
            return Some(d);
        }
        let clock = p.clock();
        d.starts = (q.phase == Phase::Count && clock < 0.).then_some(-clock);
        if q.phase == Phase::Grid { d.word = Some((String::new(), "Waiting for the other players".into())); }
        let (passed, all) = (seat.passed as usize, p.gates.len());
        d.board = Some(Board {
            title: q.kind.title().into(),
            text: place(seat.place as usize) + &points,
            left: q.left,
            count: Some((passed, all)),
            bar: Some((passed as f64 / all.max(1) as f64, false)),
            ..Default::default()
        });
        Some(d)
    }
    pub(super) fn net_race_stat(&self, key: &str) -> Option<f64> {
        let s = self.net.as_ref()?;
        let (p, me) = (s.race.as_ref(), s.me());
        let seat = p.map(|p| p.state.seats[me]).unwrap_or_default();
        Some(match key {
            "race" => p.is_some() as u8 as f64,
            "round" => p.map_or(0., |p| p.state.round as f64),
            "gates" => p.map_or(0., |p| p.gates.len() as f64),
            "racers" => p.map_or(0., |p| p.state.drivers() as f64),
            "phase" => p.map_or(-1., |p| p.state.phase as u8 as f64),
            "held" => p.is_some_and(|p| p.held(me)) as u8 as f64,
            "passed" => seat.passed as f64,
            "place" => seat.place as f64,
            "points" => seat.points as f64,
            "grid" => seat.grid as f64,
            "standing" => p.map_or(0., |p| order(&p.state)),
            "ended" => s.ended[0],
            "score" => s.ended[1],
            "rounds" => s.ended[2],
            _ => return None,
        })
    }

    /// For scripts of play.rs: from here on the car is put before its next gate every so many seconds, rolling through it
    pub fn net_jumps(&mut self, every: f64) { if let Some(s) = &mut self.net { s.jumps = Some((every.max(0.2), Instant::now())); } }
    fn net_jump(&mut self) {
        let Some(s) = &mut self.net else { return };
        let me = s.me();
        let (Some(p), Some((every, last))) = (&s.race, &mut s.jumps) else { return };
        let Some(g) = p.next(me).filter(|_| p.runs() && last.elapsed().as_secs_f64() > *every).map(|i| p.gates[i]) else { return };
        *last = Instant::now();
        let to = [g.heading.sin(), 0., g.heading.cos()];
        self.car.place(&*self.world, add(g.at, to, -4.), g.heading.to_degrees());
        self.car.vel = mulk(self.car.z, 15.);
        self.car.rolling(15., 1);
        self.restart();
    }
}
