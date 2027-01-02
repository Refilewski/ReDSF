//! Pure Race and Sprint Race of split screen in the city. The rules are in `dsf::race`; the courses, the gates and the cars
//! are the game's. Not there yet: the props and the closed streets of a course, its time of day, and the game's own score bar.
use super::*;
use crate::menu::{Board, Duty, EndCard};
use dsf::{missions::markers::Signs, race::{self, Gate, Kind, News, Race}};

pub struct Contest {
    pub race: Race,
    /// What stands at each gate
    signs: Vec<Signs>,
    /// Courses already driven in this race
    driven: Vec<usize>,
}

impl Game {
    /// Another course each round, as long as there are any. which: this one instead
    fn next_course(&mut self, kind: Kind, driven: &[usize], which: Option<usize>) -> usize {
        if let Some(n) = which { return n; }
        let left: Vec<usize> = kind.courses().iter().copied().filter(|n| !driven.contains(n)).collect();
        left[((self.rnd.next() * left.len() as f64) as usize).min(left.len() - 1)]
    }

    /// Both cars on the line of that course. Returns its gates
    fn to_course(&mut self, kind: Kind, n: usize, car: Option<u32>) -> Res<(Vec<Gate>, Vec<Signs>)> {
        self.open_dares()?;
        let now = dsf::missions::Car::of(&self.car, 0., None, None);
        let [file, name, start] = kind.names(n);
        let m = self.playing.missions.as_mut().ok_or("no scripts")?;
        let (gates, signs, (at, heading)) = m.race_course(self.id, &now, "scriptssplitscreen", [&file, &name, &start])?;
        self.grid(at, heading, car.map(|id| [id; 2]))?;
        Ok((gates, signs))
    }

    /// which: the number of the course; None: drawn, as the game does
    pub fn contest_start(&mut self, kind: Kind, which: Option<usize>) -> Res<()> {
        if self.local.is_none() { return Err(dsf::lang::say("Split screen requires free play")); }
        if which.is_some_and(|n| !(1..=kind.most()).contains(&n)) { return Err("there is no such course".into()); }
        self.contest_end();
        let n = self.next_course(kind, &[], which);
        let cars = kind.cars(n);
        let car = cars[((self.rnd.next() * cars.len() as f64) as usize).min(cars.len() - 1)];
        let (gates, signs) = self.to_course(kind, n, Some(car))?;
        dsf::log::note(&format!("{}: course {n}, {} gates, car {car}", kind.title(), gates.len()));
        self.contest = Some(Contest { race: Race::new(kind, gates), signs, driven: vec![n] });
        Ok(())
    }

    /// The next round of this race
    fn contest_next(&mut self) -> Res<()> {
        let Some(mut c) = self.contest.take() else { return Ok(()) };
        let n = self.next_course(c.race.kind, &c.driven, None);
        let (gates, signs) = self.to_course(c.race.kind, n, None)?;
        c.driven.push(n);
        c.signs = signs;
        c.race.again(gates);
        self.contest = Some(c);
        Ok(())
    }

    /// Something of split screen is played, not free driving
    pub fn contested(&self) -> bool { self.contest.is_some() || self.survival.is_some() || self.target.is_some() }

    pub fn contest_input(&self, input: Input) -> Input {
        match &self.contest {
            Some(c) if c.race.held() => Input { hand: true, ..Default::default() },
            // the scripts of split screen turn the ram off
            Some(_) => Input { ram: false, ..input },
            None if self.target.is_some() => self.target_input(input),
            None => self.survival_input(input),
        }
    }

    /// After both cars have moved
    pub fn contest_step(&mut self) {
        self.survival_step();
        self.target_step();
        let (Some(c), Some(l)) = (&mut self.contest, &mut self.local) else { return };
        for d in [&mut self.damage, &mut l.driver.damage] { d.total = d.total.min(race::HURT); }
        for n in c.race.step([self.car.pos, l.driver.car.pos], STEP) {
            let Some(s) = &self.sound else { continue };
            match n {
                News::Gate(_) => s.ui(dsf::sound::CHECKPOINT),
                News::Round(_) | News::Over(_) => s.ui(dsf::sound::DARE[0]),
                News::Go => {}
            }
        }
        if !c.race.over() && c.race.ended.is_some_and(|e| e.1 >= race::PAUSE) {
            if let Err(e) = self.contest_next() { self.contest_end(); self.broken(&e); }
        }
    }

    /// Enter on the last card: the same kind of race again
    pub fn contest_key(&mut self, key: u16) -> bool {
        let kind = self.contest.as_ref().filter(|c| c.race.over()).map(|c| c.race.kind);
        let course = self.survival.as_ref().filter(|s| s.rules.ended.is_some()).map(|s| s.rules.course);
        let mode = self.target_over();
        if kind.is_none() && course.is_none() && mode.is_none() { return false; }
        if matches!(key, key::ENTER | key::ENTER2) {
            let again = match (kind, course, mode) { (Some(k), ..) => self.contest_start(k, None), (_, Some(c), _) => self.survival_start(c), (.., Some(m)) => self.target_start(m, None), _ => Ok(()) };
            if let Err(e) = again { self.contest_end(); self.broken(&e); }
            return true;
        }
        if key == key::ESC || self.controls.is(Action::Pause, key) { self.contest_end(); return true; }
        false
    }

    /// Where the next gate lies from the car, in degrees: a car on its roof comes back facing it (vehicleselfrightingsupport.lua)
    pub fn contest_ahead(&self) -> Option<f64> {
        if self.survival.is_some() { return self.survival_ahead(); }
        let c = self.contest.as_ref().filter(|c| c.race.ended.is_none())?;
        let d = sub(c.race.gates[c.race.next(self.is_second() as usize)?].at, self.car.pos);
        Some(d[0].atan2(d[2]).to_degrees())
    }

    /// The signs at the next gate of the one who is drawn now
    pub fn contest_gate(&self) -> Option<&Signs> {
        if self.survival.is_some() { return self.survival_gate(); }
        let c = self.contest.as_ref().filter(|c| c.race.ended.is_none())?;
        c.signs.get(c.race.next(self.is_second() as usize)?)
    }

    pub fn contest_duty(&self) -> Option<Duty> {
        if self.survival.is_some() { return self.survival_duty(); }
        if self.target.is_some() { return self.target_duty(); }
        let c = self.contest.as_ref()?;
        let (r, me) = (&c.race, self.is_second() as usize);
        let mut d = Duty::default();
        // the game's own page says it all
        if self.paneled() { return Some(d); }
        let score = format!("{} : {}", r.runners[0].won, r.runners[1].won);
        if let Some((k, _)) = r.ended {
            let won = k == me;
            let title = if won { "You won" } else { "You lost" };
            let text = if r.kind.rounds() > 1 { score } else { dsf::lang::say(r.kind.title()) };
            let keys = if r.over() { self.two_keys("Play again", "Leave") } else { Default::default() };
            d.end = Some(EndCard { won, title: title.into(), text, pays: 0, keys });
            return Some(d);
        }
        d.starts = (r.clock < 1.).then_some(1. - r.clock);
        let at = self.local.as_ref().map(|l| { let (a, b) = (self.car.pos, l.driver.car.pos); if me == 0 { [a, b] } else { [b, a] } })?;
        let (passed, all) = (r.runners[me].passed, r.gates.len());
        d.board = Some(Board {
            title: r.kind.title().into(),
            text: dsf::lang::say(if r.first(at) == me { "1st place" } else { "2nd place" }) + &if r.kind.rounds() > 1 { format!("   {score}") } else { String::new() },
            left: None,
            count: Some((passed, all)),
            bar: Some((passed as f64 / all.max(1) as f64, false)),
            ..Default::default()
        });
        Some(d)
    }

    pub fn contest_now(&self, what: &str) -> Option<f64> {
        let c = self.contest.as_ref();
        let of = |k: usize| c.map_or(0., |c| c.race.runners[k].passed as f64);
        Some(match what {
            "on" => c.is_some() as u8 as f64,
            "gates" => c.map_or(0., |c| c.race.gates.len() as f64),
            "held" => c.is_some_and(|c| c.race.held()) as u8 as f64,
            "round" => c.map_or(0., |c| c.race.round as f64),
            "passed" => of(0),
            "passed2" => of(1),
            "won" => c.map_or(0., |c| c.race.runners[0].won as f64),
            "won2" => c.map_or(0., |c| c.race.runners[1].won as f64),
            // how far the cars look away from their next gates, in degrees
            "aside" => self.contest_ahead().map_or(0., |to| wrap((to - self.car.heading()).to_radians()).to_degrees().abs()),
            "over" => c.is_some_and(|c| c.race.over()) as u8 as f64,
            _ => return None,
        })
    }

    /// For scripts of play.rs: driver k (0, 1) to so many metres before his next gate, rolling through it
    pub fn contest_skip(&mut self, k: usize, n: usize) -> Res<()> {
        for _ in 0..n {
            let Some(g) = self.contest.as_ref().and_then(|c| c.race.next(k).map(|i| c.race.gates[i])) else { return Ok(()) };
            if k == 1 { self.exchange(); }
            let to = [g.heading.sin(), 0., g.heading.cos()];
            self.car.place(&*self.world, add(g.at, to, -4.), g.heading.to_degrees());
            self.car.vel = mulk(self.car.z, 15.);
            self.car.rolling(15., 1);
            self.restart();
            if k == 1 { self.exchange(); }
            for _ in 0..160 { self.step(Input::default()); }
        }
        Ok(())
    }
}
