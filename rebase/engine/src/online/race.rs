//! Pure Race and Sprint Race over the network, for two to eight drivers, as the game's own scripts judge them
//! (ScriptsCompetitive, read 2027-01-02). The host judges, by where he sees the cars; the guests only show what he tells them
//! (`State`, the whole of it each time, so a lost one costs nothing). Nothing here knows the engine or a socket.
//! Other than in split screen (`race.rs`) everybody is ranked: who is not through the last gate goes by gates, then by distance.
use super::{Reader, PLAYERS};
use crate::{math::*, race::{Gate, Kind}};

/// From the call for the cars to GO (countdownstate.lua: gameStartTime)
pub const COUNTDOWN: f64 = 3.6;
/// How long the result of a round stays, and the one of the whole race. Ours: the game's own pages are not built
pub const PAUSE: f64 = 5.;
pub const LAST: f64 = 12.;
/// Nobody waits longer than this for a car that does not come to the line. Ours
const PATIENCE: f64 = 15.;
/// Farther between two looks at a car than any car goes: it was put there and has passed nothing
const MOVED: f64 = 40.;
/// So near to his place on the grid a driver is ready
const READY: f64 = 6.;
const MOST_GATES: u8 = 200;

/// Points of a round by drivers and place (multiplayersprintracelogic.lua, mpSprintRaceScoreTable)
const POINTS: [&[u8]; PLAYERS] = [&[10], &[10, 5], &[10, 5, 3], &[10, 5, 3, 2], &[10, 7, 4, 2, 2], &[10, 7, 5, 4, 2, 2],
    &[10, 8, 6, 4, 3, 2, 2], &[10, 8, 6, 5, 4, 3, 2, 2]];
/// Who passed less than half of the gates gets only a part of them
pub fn points(drivers: usize, place: usize, passed: usize, gates: usize) -> u8 {
    let Some(all) = POINTS.get(drivers.wrapping_sub(1)) else { return 0 };
    let base = all[place.clamp(1, drivers) - 1];
    let share = passed as f64 / gates.max(1) as f64;
    if share >= 0.5 { base } else { (base as f64 * share * 2.).ceil() as u8 }
}

/// Seconds from GO until a round ends whatever happens, and seconds for the others after the first one is through
/// (mpPureRaceTimeLimit, mpPureRaceEndTimeLimit and the same two of Sprint Race)
pub fn limits(kind: Kind) -> (f64, f64) { match kind { Kind::Pure => (480., 5.), Kind::Sprint => (45., 15.) } }
/// Every course is driven online, not only those of split screen (usableRouteIndicies)
pub fn courses(kind: Kind) -> std::ops::RangeInclusive<usize> { 1..=kind.most() }
/// The cars of a course; the sets are those of split screen but for one
pub fn cars(kind: Kind, course: usize) -> &'static [u32] { kind.cars(if kind == Kind::Sprint && course == 12 { 6 } else { course }) }

/// A place on the grid, the first one in front. The game gives its engine 10 m of width and 6 m from car to car
/// (spawnvehiclesstate.lua); how that lays them out is in the engine: a guess
pub fn spot(at: V3, heading: f64, place: usize) -> V3 {
    let (s, c) = heading.sin_cos();
    let (back, side) = (-6. * place as f64, if place.is_multiple_of(2) { -2.5 } else { 2.5 });
    [at[0] + s * back + c * side, at[1], at[2] + c * back - s * side]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase { /** the cars come to the line */ Grid, Count, Run, /** the result of a round */ Ends, Over }
const PHASES: [Phase; 5] = [Phase::Grid, Phase::Count, Phase::Run, Phase::Ends, Phase::Over];

/// One driver. His number in the room is his place in the list
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Seat {
    pub here: bool,
    /// Through the last gate in this round
    pub done: bool,
    pub passed: u8,
    /// Now, and in the end of this round: 1 is the first
    pub place: u8,
    pub points: u8,
    /// In this round
    pub gained: u8,
    /// On the line, 0 is in front
    pub grid: u8,
}

/// All that a guest has to know
#[derive(Clone, PartialEq, Debug)]
pub struct State {
    /// Tells this race from the one before
    pub game: u16,
    pub kind: Kind,
    pub course: usize,
    pub car: u32,
    pub gates: u8,
    /// Counted from 1
    pub round: u8,
    pub phase: Phase,
    /// Seconds since GO, before it negative; in the other phases since they began
    pub clock: f64,
    /// Seconds until the round ends, once somebody is through
    pub left: Option<f64>,
    pub seats: [Seat; PLAYERS],
}
impl State {
    /// Nobody may drive yet, or any more
    pub fn held(&self, k: usize) -> bool { self.phase != Phase::Run || self.seats[k].done }
    pub fn drivers(&self) -> usize { self.seats.iter().filter(|s| s.here).count() }
    /// The gate that driver has to pass next
    pub fn next(&self, k: usize) -> Option<usize> {
        let s = &self.seats[k];
        (s.here && !s.done && s.passed < self.gates).then_some(s.passed as usize)
    }
    /// The drivers in the order of the whole race: by points in Sprint Race, and with as many by the last round
    pub fn standing(&self) -> Vec<usize> {
        let mut all: Vec<usize> = (0..PLAYERS).filter(|k| self.seats[*k].here).collect();
        all.sort_by_key(|k| { let s = &self.seats[*k]; (std::cmp::Reverse(if self.kind == Kind::Sprint { s.points } else { 0 }), s.place, *k) });
        all
    }

    pub(super) fn write(&self, b: &mut Vec<u8>) {
        b.extend([1 + (self.kind == Kind::Sprint) as u8, self.course as u8]);
        b.extend(self.game.to_le_bytes());
        b.extend((self.car as u16).to_le_bytes());
        b.extend([self.gates, self.round, PHASES.iter().position(|p| *p == self.phase).unwrap_or(0) as u8]);
        for v in [self.clock, self.left.unwrap_or(-1.)] { b.extend((v as f32).to_le_bytes()); }
        for s in &self.seats { b.extend([s.here as u8 | (s.done as u8) << 1, s.passed, s.place, s.points, s.gained, s.grid]); }
    }
    /// Only what a host of this version can have sent. The outer None: wrong; the inner one: nothing is played
    pub(super) fn read(r: &mut Reader<'_>) -> Option<Option<Self>> {
        let kind = match r.byte()? { 0 => return Some(None), 1 => Kind::Pure, 2 => Kind::Sprint, _ => return None };
        let course = r.byte()? as usize;
        let mut short = || Some(u16::from_le_bytes(r.bytes(2)?.try_into().ok()?));
        let (game, car) = (short()?, short()? as u32);
        if !courses(kind).contains(&course) || !cars(kind, course).contains(&car) { return None; }
        let (gates, round, phase) = (r.byte()?, r.byte()?, *PHASES.get(r.byte()? as usize)?);
        if !(1..=MOST_GATES).contains(&gates) || !(1..=kind.rounds() as u8).contains(&round) { return None; }
        let (clock, left) = (r.number(1000.)?, r.number(1000.)?);
        let mut seats = [Seat::default(); PLAYERS];
        for k in 0..PLAYERS {
            let b = r.bytes(6)?;
            let s = Seat { here: b[0] & 1 != 0, done: b[0] & 2 != 0, passed: b[1], place: b[2], points: b[3], gained: b[4], grid: b[5] };
            let good = if s.here { b[0] < 4 && s.passed <= gates && s.place as usize <= PLAYERS && s.points <= 50 && s.gained <= 10
                && (s.grid as usize) < PLAYERS && !seats[..k].iter().any(|o| o.here && o.grid == s.grid) } else { b.iter().all(|v| *v == 0) };
            if !good { return None; }
            seats[k] = s;
        }
        Some(Some(Self { game, kind, course, car, gates, round, phase, clock, left: (left >= 0.).then_some(left), seats }))
    }
}

/// What the host sees of a driver: the middle of his car, and which one it is
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Seen { pub at: V3, pub car: u32 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News { Go, Gate(usize), Done(usize), Round, /** the host has to choose the next course */ Next, Over, /** back to driving freely */ End }

/// The race as the host keeps it
pub struct Match {
    pub state: State,
    pub gates: Vec<Gate>,
    /// Where the line is, and where it looks
    pub start: (V3, f64),
    was: [Option<V3>; PLAYERS],
}
impl Match {
    /// here: who takes part. The grid of the first round goes by the numbers in the room
    pub fn new(game: u16, kind: Kind, course: usize, car: u32, gates: Vec<Gate>, start: (V3, f64), here: [bool; PLAYERS]) -> Result<Self, String> {
        if !(1..=MOST_GATES as usize).contains(&gates.len()) { return Err("this course has no gates".into()); }
        let mut seats = [Seat::default(); PLAYERS];
        for (i, k) in (0..PLAYERS).filter(|k| here[*k]).enumerate() {
            seats[k] = Seat { here: true, grid: i as u8, place: i as u8 + 1, ..Default::default() };
        }
        let state = State { game, kind, course, car, gates: gates.len() as u8, round: 1, phase: Phase::Grid, clock: 0., left: None, seats };
        Ok(Match { state, gates, start, was: [None; PLAYERS] })
    }
    /// The next round on another course: the last of this round stands in front (gridSortStyle reverseRnd)
    pub fn again(&mut self, course: usize, car: u32, gates: Vec<Gate>, start: (V3, f64)) -> Result<(), String> {
        if !(1..=MOST_GATES as usize).contains(&gates.len()) { return Err("this course has no gates".into()); }
        let s = &mut self.state;
        let mut order: Vec<usize> = (0..PLAYERS).filter(|k| s.seats[*k].here).collect();
        order.sort_by_key(|k| { let q = &s.seats[*k]; (q.gained, std::cmp::Reverse(q.place)) });
        for (i, k) in order.into_iter().enumerate() {
            s.seats[k] = Seat { here: true, points: s.seats[k].points, grid: i as u8, place: i as u8 + 1, ..Default::default() };
        }
        (s.course, s.car, s.gates, s.round) = (course, car, gates.len() as u8, s.round + 1);
        (s.phase, s.clock, s.left) = (Phase::Grid, 0., None);
        (self.gates, self.start, self.was) = (gates, start, [None; PLAYERS]);
        Ok(())
    }
    fn to(&mut self, phase: Phase, clock: f64) { (self.state.phase, self.state.clock) = (phase, clock); }

    /// Who came and who left. Nobody else notices: places on the grid and points stay. Who comes late starts at the line
    fn roll(&mut self, seen: &[Option<Seen>; PLAYERS]) {
        for k in 0..PLAYERS {
            let here = self.state.seats[k].here;
            if here == seen[k].is_some() { continue; }
            self.was[k] = None;
            let seats = &mut self.state.seats;
            seats[k] = Seat::default();
            // a result that is shown already is not changed by somebody new
            if here || matches!(self.state.phase, Phase::Ends | Phase::Over) { continue; }
            let grid = (0..PLAYERS as u8).find(|g| !seats.iter().any(|s| s.here && s.grid == *g)).unwrap_or(0);
            seats[k] = Seat { here: true, grid, ..Default::default() };
        }
    }
    /// Places of this moment. Who is through keeps the one he had at the line, unless somebody before him left
    fn rank(&mut self, seen: &[Option<Seen>; PLAYERS]) {
        let far = |k: usize| match (seen[k], self.gates.get(self.state.seats[k].passed as usize)) { (Some(s), Some(g)) => len(sub(g.at, s.at)), _ => 0. };
        let mut all: Vec<(usize, f64)> = (0..PLAYERS).filter(|k| self.state.seats[*k].here).map(|k| (k, far(k))).collect();
        let seats = &mut self.state.seats;
        all.sort_by(|a, b| {
            let (p, q) = (&seats[a.0], &seats[b.0]);
            q.done.cmp(&p.done).then_with(|| if p.done { p.place.cmp(&q.place) } else { q.passed.cmp(&p.passed).then(a.1.total_cmp(&b.1)).then(a.0.cmp(&b.0)) })
        });
        for (i, (k, _)) in all.into_iter().enumerate() { seats[k].place = i as u8 + 1; }
    }
    fn finish(&mut self, seen: &[Option<Seen>; PLAYERS], news: &mut Vec<News>) {
        self.rank(seen);
        let (n, gates, sprint) = (self.state.drivers(), self.gates.len(), self.state.kind == Kind::Sprint);
        for s in self.state.seats.iter_mut().filter(|s| s.here && sprint) {
            s.gained = points(n, s.place as usize, s.passed as usize, gates);
            s.points += s.gained;
        }
        self.state.left = None;
        // all five rounds are driven online, also when nobody can be caught any more
        let over = self.state.round as usize >= self.state.kind.rounds();
        self.to(if over { Phase::Over } else { Phase::Ends }, 0.);
        news.push(if over { News::Over } else { News::Round });
    }

    /// seen: by the number in the room, None: nobody has it
    pub fn step(&mut self, seen: &[Option<Seen>; PLAYERS], dt: f64) -> Vec<News> {
        let mut news = vec![];
        let dt = dt.clamp(0., 0.25);
        self.roll(seen);
        self.state.clock += dt;
        // one alone has nobody to race with (minPlayers)
        if self.state.drivers() < 2 && self.state.phase != Phase::Over {
            self.rank(seen);
            self.state.left = None;
            self.to(Phase::Over, 0.);
            news.push(News::Over);
            return news;
        }
        match self.state.phase {
            Phase::Grid => {
                let ready = (0..PLAYERS).filter(|k| self.state.seats[*k].here).all(|k| {
                    let to = spot(self.start.0, self.start.1, self.state.seats[k].grid as usize);
                    seen[k].is_some_and(|s| s.car == self.state.car && (s.at[0] - to[0]).hypot(s.at[2] - to[2]) < READY)
                });
                if ready || self.state.clock > PATIENCE { self.to(Phase::Count, -COUNTDOWN); }
            }
            Phase::Count => if self.state.clock >= 0. { self.state.phase = Phase::Run; news.push(News::Go); },
            Phase::Run => {
                if let Some(t) = &mut self.state.left { *t = (*t - dt).max(0.); }
                // two through in the same look: the one who led was there first
                self.rank(seen);
                let mut order: Vec<usize> = (0..PLAYERS).filter(|k| self.state.seats[*k].here).collect();
                order.sort_by_key(|k| self.state.seats[*k].place);
                for k in order {
                    let Some(s) = seen[k] else { continue };
                    let was = self.was[k].replace(s.at);
                    let (Some(a), Some(i)) = (was, self.state.next(k)) else { continue };
                    if len(sub(s.at, a)) > MOVED || s.car != self.state.car || !self.gates[i].through(a, s.at) { continue; }
                    self.state.seats[k].passed += 1;
                    news.push(News::Gate(k));
                    if self.state.next(k).is_none() {
                        self.state.seats[k].place = self.state.seats.iter().filter(|s| s.done).count() as u8 + 1;
                        self.state.seats[k].done = true;
                        news.push(News::Done(k));
                        self.state.left.get_or_insert(limits(self.state.kind).1);
                    }
                }
                self.rank(seen);
                let all = self.state.seats.iter().all(|s| !s.here || s.done);
                if all || self.state.left == Some(0.) || self.state.clock > limits(self.state.kind).0 { self.finish(seen, &mut news); }
            }
            Phase::Ends => if self.state.clock >= PAUSE { news.push(News::Next); },
            Phase::Over => if self.state.clock >= LAST { news.push(News::End); },
        }
        // where they stood on the line is where they were before GO
        if self.state.phase == Phase::Count { for k in 0..PLAYERS { self.was[k] = seen[k].map(|s| s.at); } }
        news
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CAR: u32 = 226;
    const DT: f64 = 0.05;
    fn course() -> Vec<Gate> { (1..=4).map(|i| Gate { at: [0., 0., 30. * i as f64], heading: 0., wide: 18. }).collect() }
    fn here(n: usize) -> [bool; PLAYERS] { std::array::from_fn(|k| k < n) }
    fn game(kind: Kind, n: usize) -> Match { Match::new(7, kind, 4, CAR, course(), ([0.; 3], 0.), here(n)).unwrap() }
    /// Drivers who stand on the grid until GO and then go straight on at so many m/s
    struct Drive { seen: [Option<Seen>; PLAYERS], fast: [f64; PLAYERS] }
    impl Drive {
        fn new(m: &Match, fast: &[f64]) -> Self {
            let mut d = Drive { seen: [None; PLAYERS], fast: std::array::from_fn(|k| fast.get(k).copied().unwrap_or(0.)) };
            for k in 0..fast.len() { d.stand(m, k); }
            d
        }
        fn stand(&mut self, m: &Match, k: usize) { self.seen[k] = Some(Seen { at: spot(m.start.0, m.start.1, m.state.seats[k].grid as usize), car: m.state.car }); }
        fn on(&mut self, m: &mut Match) -> Vec<News> {
            for k in 0..PLAYERS { if let Some(s) = &mut self.seen[k] { if !m.state.held(k) { s.at[2] += self.fast[k] * DT; } } }
            m.step(&self.seen, DT)
        }
        fn until(&mut self, m: &mut Match, what: News) -> Vec<News> {
            let mut all = vec![];
            for _ in 0..20000 { all.extend(self.on(m)); if all.contains(&what) { return all; } }
            panic!("never {what:?}: {all:?}")
        }
    }

    #[test]
    fn eight_are_ranked_by_who_was_through_first() {
        let mut m = game(Kind::Pure, 8);
        // 3 is the fastest, 5 stands still, and the rest come within the five seconds
        let mut d = Drive::new(&m, &[20., 23., 26., 40., 32., 0., 40., 45.]);
        let all = d.until(&mut m, News::Over);
        assert_eq!(all[0], News::Go);
        assert_eq!(all.iter().find(|n| matches!(n, News::Done(_))), Some(&News::Done(3)));
        assert_eq!(m.state.standing(), [3, 7, 6, 4, 2, 1, 0, 5]);
        assert_eq!((m.state.seats[5].passed, m.state.seats[5].done, m.state.seats[5].place), (0, false, 8));
        assert!(m.state.seats.iter().all(|s| s.points == 0), "Pure Race has no points");
    }
    #[test]
    fn nobody_starts_before_all_are_on_the_line() {
        let mut m = game(Kind::Pure, 2);
        let mut d = Drive::new(&m, &[20., 20.]);
        let there = d.seen[1];
        d.seen[1].as_mut().unwrap().at[0] += 300.;
        for _ in 0..100 { d.on(&mut m); }
        assert_eq!(m.state.phase, Phase::Grid);
        // there, but still in the car he had before
        d.seen[1] = Some(Seen { car: 62, ..there.unwrap() });
        d.on(&mut m);
        assert_eq!(m.state.phase, Phase::Grid);
        d.seen[1] = there;
        d.on(&mut m);
        assert_eq!((m.state.phase, m.state.clock), (Phase::Count, -COUNTDOWN));
        assert!(m.state.held(0) && m.state.held(1));
        // one who never comes holds the others up for a while only
        let mut m = game(Kind::Pure, 2);
        let mut d = Drive::new(&m, &[20., 20.]);
        d.seen[1].as_mut().unwrap().at[0] += 300.;
        d.until(&mut m, News::Go);
    }
    #[test]
    fn a_car_that_was_put_behind_a_gate_has_not_passed_it() {
        let mut m = game(Kind::Pure, 2);
        let mut d = Drive::new(&m, &[0., 0.]);
        d.until(&mut m, News::Go);
        d.seen[0].as_mut().unwrap().at = [0., 0., 29.];
        d.on(&mut m);
        d.seen[0].as_mut().unwrap().at = [0., 0., 31.];
        assert_eq!(d.on(&mut m), [News::Gate(0)]);
        d.seen[0].as_mut().unwrap().at = [0., 0., 95.];
        d.on(&mut m);
        assert_eq!(m.state.seats[0].passed, 1);
        // and not in another car
        d.seen[1] = Some(Seen { at: [0., 0., 29.], car: 62 });
        d.on(&mut m);
        d.seen[1].as_mut().unwrap().at[2] = 31.;
        d.on(&mut m);
        assert_eq!(m.state.seats[1].passed, 0);
    }
    #[test]
    fn a_sprint_has_five_rounds_and_counts_points() {
        let mut m = game(Kind::Sprint, 3);
        for n in 1..=5 {
            assert_eq!(m.state.round, n);
            let mut d = Drive::new(&m, &[30., 27., 0.5]);
            let all = d.until(&mut m, if n < 5 { News::Next } else { News::Over });
            assert_eq!(all.contains(&News::Round), n < 5);
            // driver 2 is not through the first gate after the 15 s: no gate, no points
            assert_eq!(m.state.seats.map(|s| s.gained)[..3], [10, 5, 0]);
            if n < 5 {
                m.again(6, 217, course(), ([5., 0., 5.], 1.)).unwrap();
                assert_eq!(m.state.seats.map(|s| s.grid)[..3], [2, 1, 0], "the last one stands in front");
            }
        }
        assert_eq!(m.state.seats.map(|s| s.points)[..3], [50, 25, 0]);
        assert_eq!(m.state.standing(), [0, 1, 2]);
    }
    #[test]
    fn points_as_in_the_table() {
        assert_eq!((1..=8).map(|p| points(8, p, 10, 10)).collect::<Vec<_>>(), [10, 8, 6, 5, 4, 3, 2, 2]);
        assert_eq!((points(2, 2, 5, 10), points(2, 2, 4, 10), points(3, 1, 0, 10)), (5, 4, 0));
        // wrong counts do not end the program
        assert_eq!((points(0, 1, 1, 1), points(9, 1, 1, 1), points(2, 7, 1, 1), points(2, 0, 1, 1)), (0, 0, 5, 10));
    }
    #[test]
    fn the_others_get_the_games_seconds() {
        for kind in [Kind::Pure, Kind::Sprint] {
            let mut m = game(kind, 2);
            let mut d = Drive::new(&m, &[30., 0.]);
            d.until(&mut m, News::Done(0));
            let n = (0..1000).take_while(|_| { d.on(&mut m); m.state.phase == Phase::Run }).count();
            assert!((n as f64 * DT - limits(kind).1).abs() < 0.2, "{kind:?}: {n} looks");
        }
        // and nobody through: the round ends by itself
        let mut m = game(Kind::Sprint, 2);
        let mut d = Drive::new(&m, &[1., 0.]);
        d.until(&mut m, News::Go);
        let n = (0..2000).take_while(|_| { d.on(&mut m); m.state.phase == Phase::Run }).count();
        assert!((n as f64 * DT - 45.).abs() < 0.2);
    }
    #[test]
    fn who_leaves_does_not_disturb_the_others() {
        let mut m = game(Kind::Sprint, 4);
        let mut d = Drive::new(&m, &[25., 34., 32., 27.]);
        d.until(&mut m, News::Done(1));
        // the winner of the round leaves: the others go on, everybody one place up, no number is mixed up
        d.seen[1] = None;
        let all = d.until(&mut m, News::Round);
        assert!(all.contains(&News::Done(2)) && all.contains(&News::Done(0)) && all.contains(&News::Done(3)));
        assert_eq!(m.state.seats.map(|s| (s.here, s.place, s.gained))[..4], [(true, 2, 5), (false, 0, 0), (true, 1, 10), (true, 3, 3)]);
        // one comes into the free place while the result is shown: he takes part from the next round on
        d.seen[1] = Some(Seen { at: [0.; 3], car: 62 });
        d.on(&mut m);
        assert!(!m.state.seats[1].here);
        d.until(&mut m, News::Next);
        m.again(4, CAR, course(), ([0.; 3], 0.)).unwrap();
        d.on(&mut m);
        assert_eq!((m.state.seats[1].here, m.state.seats[1].points), (true, 0));
        let mut grid: Vec<u8> = m.state.seats.iter().filter(|s| s.here).map(|s| s.grid).collect();
        grid.sort();
        assert_eq!(grid, [0, 1, 2, 3]);
        // and with one left there is no race
        for k in 1..4 { d.seen[k] = None; }
        assert_eq!(d.on(&mut m), [News::Over]);
        assert_eq!(m.state.standing(), [0]);
        d.until(&mut m, News::End);
    }
    #[test]
    fn one_who_comes_in_the_middle_starts_at_the_line() {
        let mut m = game(Kind::Pure, 2);
        let mut d = Drive::new(&m, &[10., 10.]);
        d.until(&mut m, News::Gate(0));
        d.seen[2] = Some(Seen { at: [500., 0., 0.], car: 62 });
        d.on(&mut m);
        assert_eq!((m.state.seats[2], m.state.phase), (Seat { here: true, grid: 2, place: 3, ..Default::default() }, Phase::Run));
        d.stand(&m, 2);
        d.fast[2] = 35.;
        d.until(&mut m, News::Over);
        assert_eq!(m.state.standing()[0], 2);
    }
    #[test]
    fn a_state_with_wrong_values_is_refused() {
        let mut m = game(Kind::Sprint, 3);
        m.state.car = cars(Kind::Sprint, 4)[0];
        let mut d = Drive::new(&m, &[30., 29., 2.]);
        d.until(&mut m, News::Done(1));
        let mut b = vec![];
        m.state.write(&mut b);
        let read = |b: &[u8]| { let mut r = Reader(b); let s = State::read(&mut r)?; r.0.is_empty().then_some(s) };
        let got = read(&b).unwrap().unwrap();
        assert!((got.clock - m.state.clock).abs() < 1e-4);
        assert_eq!(State { clock: 0., left: None, ..got }, State { clock: 0., left: None, ..m.state.clone() });
        for n in 0..b.len() { assert!(read(&b[..n]).is_none(), "{n} bytes"); }
        // kind, course, car, gates, round, phase, clock, left, then the first and the second driver
        for (at, v) in [(0, 3), (1, 0), (1, 26), (4, 1), (6, 0), (6, 201), (7, 0), (7, 6), (8, 5), (12, 0x7f), (16, 0x7f),
            (17, 4), (17, 0), (18, 5), (19, 9), (20, 51), (21, 11), (22, 8), (28, 0)] {
            let mut bad = b.clone();
            bad[at] = v;
            assert!(read(&bad).is_none(), "byte {at} = {v}");
        }
        assert_eq!(read(&[0]), Some(None));
    }
    #[test]
    fn every_course_has_cars() {
        for kind in [Kind::Pure, Kind::Sprint] { for n in courses(kind) { assert!(cars(kind, n).len() > 3); } }
        assert!(cars(Kind::Sprint, 12).contains(&293), "rally cars online, mixed ones in split screen");
    }
}
