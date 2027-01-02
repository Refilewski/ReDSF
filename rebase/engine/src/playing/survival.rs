//! Survival of split screen in the city: the police, the cars of the stages and what is said. The rules are in `dsf::survival`,
//! the courses are the game's. Not there yet: its own score bar, its time of day and its traffic set.
use super::*;
use crate::menu::{Board, Duty, EndCard};
use dsf::{missions::markers::Signs, police::{Cop, Police}, survival::{self, News, Survival}};

/// The game's own texts: the name of the mode, what to do, a new stage, a car that will not last, wait for the next stage
const TITLE: u32 = 245432;
const ORDER: u32 = 245890;
const RISEN: u32 = 246651;
const WORN: u32 = 246054;
const WAIT: u32 = 247182;

/// A police car. patience: of one that still drives on along its street, 1 for those after a driver (`survival::joins`)
#[derive(Clone, Copy)]
struct Slot { id: u64, patience: u32 }

pub struct Pack {
    pub rules: Survival,
    /// What stands at each gate of each stage
    signs: Vec<Vec<Signs>>,
    /// Where the cars start in each stage
    starts: Vec<(V3, f64)>,
    /// At most eight; the odd ones (0, 2...) are after the second driver
    slots: [Option<Slot>; 8],
    /// Of each driver: those who are after him
    hunters: [Police; 2],
    /// Until the next look for a new one, for each driver
    wait: f64,
    warned: [bool; 2],
    rnd: dsf::smoke::Random,
}
impl Pack {
    /// Whom that one is after: the other driver when his own is out
    fn prey(&self, i: usize) -> usize { let k = 1 - i % 2; if self.rules.out[k] { 1 - k } else { k } }
}

impl Game {
    pub fn survival_start(&mut self, course: usize) -> Res<()> {
        if self.local.is_none() { return Err(dsf::lang::say("Split screen requires free play")); }
        if course >= survival::COURSES { return Err("there is no such course".into()); }
        self.contest_end();
        self.open_dares()?;
        let now = dsf::missions::Car::of(&self.car, 0., None, None);
        let m = self.playing.missions.as_mut().ok_or("no scripts")?;
        let (mut stages, mut signs, mut start) = (vec![], vec![], None);
        for l in 0..survival::LEVELS {
            let [file, name, from] = survival::names(course, l);
            let (g, s, at) = m.race_course(self.id, &now, "scriptssplitscreen", [&file, &name, &from])?;
            stages.push((g, at));
            signs.push(s);
            start.get_or_insert(at);
        }
        let (at, heading) = start.ok_or("no start")?;
        // read now, not in the middle of the chase
        for id in survival::MODELS { self.kind(id, 0)?; }
        self.grid(at, heading, Some(survival::FIRST))?;
        let (gates, starts): (Vec<_>, Vec<_>) = stages.into_iter().unzip();
        let hunters = [0, 1].map(|_| { let mut p = Police::new(); p.rams = survival::rams(0); p });
        let rnd = dsf::smoke::Random((self.rnd.next() * 1e15) as u64 | 1);
        dsf::log::note(&format!("Survival: course {}", course + 1));
        self.survival = Some(Box::new(Pack { rules: Survival::new(course, gates), signs, starts, slots: [None; 8], hunters, wait: 1., warned: [false; 2], rnd }));
        self.tell_both(ORDER);
        Ok(())
    }

    /// Out of whatever is played on split screen; the police go back to the traffic
    pub fn contest_end(&mut self) {
        self.contest = None;
        self.target_end();
        let Some(s) = self.survival.take() else { return };
        for slot in s.slots.iter().flatten() {
            if let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == slot.id) { o.free(); }
        }
        self.hud.cops.clear();
        if let Some(l) = &mut self.local { l.views.hud.cops.clear(); }
    }

    fn tell_both(&mut self, id: u32) {
        let text = self.playing.word(id);
        if let Some(l) = &mut self.local { l.driver.toast = (text.clone(), dsf::splitui::PROMPT); }
        self.toast = (text, dsf::splitui::PROMPT);
    }

    /// Both cars on the line, side by side. cars: what they drive from here on
    pub(super) fn grid(&mut self, at: V3, heading: f64, cars: Option<[u32; 2]>) -> Res<()> {
        let (two, windows) = self.local.as_ref().map_or((false, false), |l| (l.seats.two, l.views.windows));
        let panels = self.local.as_mut().and_then(|l| l.panels.take());
        self.local_stop();
        self.stand_down();
        if let Some([id, _]) = cars.filter(|c| c[0] != self.id) { self.choose(id, 0)?; }
        // nobody stands on the grid
        self.traffic.cars.retain(|c| len(sub(c.pos, at)) > 80.);
        self.put(at, heading.to_degrees())?;
        self.local_begin(panels)?;
        // The game spaces its grid by 10 m, but how it lays the cars out is in the engine: a guess
        let side = self.car.x;
        let places = [-2.2, 2.2].map(|d| add(at, side, d));
        self.car.place(&*self.world, places[0], heading.to_degrees());
        (self.boost, self.ram) = (Boost::of(self.boost.level), Ram::default());
        self.restart();
        self.as_second(|g| {
            if let Some([_, id]) = cars.filter(|c| c[1] != g.id) { g.choose(id, 0)?; }
            g.car.place(&*g.world, places[1], heading.to_degrees());
            g.restart();
            Ok(())
        })?;
        if let Some(l) = &mut self.local { (l.seats.two, l.views.windows) = (two, windows); }
        Ok(())
    }

    /// Does something to the second driver, as if he were the first
    fn as_second(&mut self, what: impl FnOnce(&mut Game) -> Res<()>) -> Res<()> {
        self.exchange();
        let done = what(self);
        self.exchange();
        // `choose` has put the other car into the list of the city
        self.city.set_car(&self.model.entries());
        if let Some(l) = &mut self.local { l.views.screen.cut(); }
        done
    }

    /// The car of the next stage. near: it takes the place of the one he drives, in full motion; otherwise it waits at the start
    fn next_car(&mut self, id: u32, near: bool, other: V3, (at, heading): (V3, f64)) -> Res<()> {
        let (vel, v) = (self.car.vel, self.car.speed());
        if id != self.id { self.choose(id, 0)?; }
        if near {
            self.car.vel = vel;
            if v > 1. { for gear in 1..=self.car.gears.len() as i32 { self.car.rolling(v, gear); if self.car.rpm < self.car.p(42) * 0.72 { break; } } }
            self.car.vel = vel;
        } else {
            self.traffic.cars.retain(|c| c.led || len(sub(c.pos, at)) > 15.);
            self.car.place(&*self.world, at, heading.to_degrees());
            self.city.partner = Some(other);
            self.city.settle(at, 300.)?;
            self.restart();
        }
        self.damage.repair();
        (self.boost, self.ram, self.unhurt) = (Boost::of(self.boost.level), Ram::default(), 1.);
        self.look.reset();
        Ok(())
    }

    /// The next stage: cars for both, and faster ones for the police that are there
    fn survival_rise(&mut self, s: &mut Pack) -> Res<()> {
        let (course, level) = (s.rules.course, s.rules.level);
        let last = s.rules.last().ok_or("no gate behind them")?;
        let start = *s.starts.get(level).ok_or("no start")?;
        let at = self.both();
        let broken = [self.damage.total, self.local.as_ref().map_or(1., |l| l.driver.damage.total)].map(|d| d >= 1.);
        let near = [0, 1].map(|k| !broken[k] && len(sub(at[k], last)) <= survival::NEAR);
        self.next_car(survival::car(course, level, 0), near[0], at[1], start)?;
        let first = self.car.pos;
        // two who both wait at the start stand side by side
        let side = if near[0] { 0. } else { 4.4 };
        let beside = (add(start.0, [start.1.cos(), 0., -start.1.sin()], side), start.1);
        self.as_second(|g| g.next_car(survival::car(course, level, 1), near[1], first, beside))?;
        let models = survival::cops(course, level);
        for h in &mut s.hunters { h.rams = survival::rams(level); }
        for (i, id) in models.iter().enumerate() {
            let Some(slot) = s.slots[i] else { continue };
            s.slots[i] = self.turned(slot.id, *id, &mut s.hunters)?.map(|id| Slot { id, ..slot });
        }
        s.warned = [false; 2];
        self.tell_both(RISEN);
        Ok(())
    }

    /// A car of the traffic becomes a police car of that model where it drives. None: it is gone or a wreck
    fn turned(&mut self, id: u64, model: u32, hunters: &mut [Police; 2]) -> Res<Option<u64>> {
        let kind = self.kind(model, 0)?;
        for h in hunters { h.cops.retain(|c| c.id != id); }
        if self.hurt.get(&id).is_some_and(|d| d.total >= 1.) { return Ok(None); }
        let (Some(o), Some(roads)) = (self.traffic.release(id), &self.roads) else { return Ok(None) };
        let size = traffic::size(&self.makes[kind].0);
        let new = self.traffic.adopt(roads, &*self.world, (kind, 0, size), o.pos, o.z, o.vel(), vec![], false);
        if let Some(o) = self.traffic.cars.last_mut() { o.siren = Some(0.); }
        Ok(Some(new))
    }

    fn both(&self) -> [V3; 2] { [self.car.pos, self.local.as_ref().map_or(self.car.pos, |l| l.driver.car.pos)] }

    /// After both cars have moved
    pub fn survival_step(&mut self) {
        let Some(mut s) = self.survival.take() else { return };
        let done = self.survival_go(&mut s);
        self.survival = Some(s);
        if let Err(e) = done { self.contest_end(); self.broken(&e); }
    }

    fn survival_go(&mut self, s: &mut Pack) -> Res<()> {
        let at = self.both();
        let worn = [self.damage.total, self.local.as_ref().map_or(1., |l| l.driver.damage.total)];
        let was = s.rules.out;
        for n in s.rules.step(at, worn, STEP) {
            let sound = match n {
                News::Go => None,
                News::Gate => Some(dsf::sound::CHECKPOINT),
                News::Level => { self.survival_rise(s)?; Some(dsf::wwise::hash("HUD_Gen_Positive")) }
                News::Over(_) => Some(dsf::sound::DARE[0]),
            };
            if let (Some(id), Some(q)) = (sound, &self.sound) { q.ui(id); }
        }
        for k in 0..2 {
            let text = if s.rules.out[k] && !was[k] { WAIT } else if worn[k] >= 0.8 && worn[k] < 1. && !std::mem::replace(&mut s.warned[k], true) { WORN } else { continue };
            let text = (self.playing.word(text), dsf::splitui::PROMPT);
            if k == 0 { self.toast = text; } else if let Some(l) = &mut self.local { l.driver.toast = text; }
        }
        if s.rules.held() { return Ok(()); }
        s.wait -= STEP;
        if s.wait <= 0. { s.wait += 1.; for k in 0..2 { self.survival_more(s, k)?; } }
        self.survival_drive(s);
        Ok(())
    }

    /// Once a second: one more police car after that driver, when one is missing or too far behind
    fn survival_more(&mut self, s: &mut Pack, k: usize) -> Res<()> {
        let models = survival::cops(s.rules.course, s.rules.level);
        for i in (1 - k..models.len()).step_by(2) {
            let prey = s.prey(i);
            let (at, z, fast) = { let c = if prey == 0 { &self.car } else { &self.local.as_ref().ok_or("no second driver")?.driver.car }; (c.pos, c.z, c.speed()) };
            if let Some(o) = s.slots[i].and_then(|q| self.traffic.cars.iter().find(|o| o.id == q.id)) {
                if len(sub(o.pos, at)) <= survival::FAR { continue; }
            }
            let free: Vec<(u64, V3, V3)> = self.traffic.cars.iter()
                .filter(|o| !o.led && !o.dead && o.tow.is_none() && !s.slots.iter().flatten().any(|q| q.id == o.id)
                    && self.traffic.rigs.get(o.model).is_none_or(|r| r.kind != dsf::trailer::TRAILER && r.kind != dsf::trailer::TRACTOR))
                .map(|o| (o.id, o.pos, o.z)).collect();
            let places: Vec<_> = free.iter().map(|o| (o.1, o.2)).collect();
            let found = survival::pick((at, z, fast), &places, &mut s.rnd);
            // the one that was left behind goes, also when there is nobody new
            if let Some(old) = s.slots[i].take() {
                for h in &mut s.hunters { h.cops.retain(|c| c.id != old.id); }
                if self.both().iter().all(|p| self.traffic.cars.iter().find(|o| o.id == old.id).is_none_or(|o| len(sub(o.pos, *p)) > survival::FAR)) { self.traffic.release(old.id); }
                else if let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == old.id) { o.free(); }
            }
            if let Some(p) = found {
                let patience = survival::patience(p.how, &mut s.rnd);
                s.slots[i] = self.turned(free[p.i].0, models[i], &mut s.hunters)?.map(|id| Slot { id, patience });
            }
            break;
        }
        Ok(())
    }

    /// Every police car one step on, and who has got close enough joins
    fn survival_drive(&mut self, s: &mut Pack) {
        for t in self.traffic.cars.iter_mut().filter_map(|c| c.siren.as_mut()) { *t += STEP; }
        let Some(l) = &self.local else { return };
        let cars = [&self.car, &l.driver.car];
        for i in 0..s.slots.len() {
            let (prey, Some(slot)) = (s.prey(i), s.slots[i]) else { continue };
            let me = cars[prey];
            let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == slot.id) else {
                s.slots[i] = None;
                for h in &mut s.hunters { h.cops.retain(|c| c.id != slot.id); }
                continue;
            };
            // a wreck stays where it is until he is far away from it
            if self.hurt.get(&slot.id).is_some_and(|d| d.total >= 1.) {
                if !o.dead { o.free(); o.dead = true; for h in &mut s.hunters { h.cops.retain(|c| c.id != slot.id); } }
                continue;
            }
            if let Some(n) = s.hunters[1 - prey].cops.iter().position(|c| c.id == slot.id) {
                let c = s.hunters[1 - prey].cops.remove(n);
                s.hunters[prey].cops.push(c);
            } else if !s.hunters[prey].cops.iter().any(|c| c.id == slot.id) && survival::joins(slot.patience, (me.pos, me.z, me.speed()), o.pos) {
                let other = o.clone();
                o.led = true;
                let car = self.seated(&self.makes[other.model].0, &other);
                s.hunters[prey].cops.push(Cop::new(slot.id, car));
                s.slots[i] = Some(Slot { patience: 1, ..slot });
            }
        }
        let Some(roads) = &self.roads else { return };
        for (h, me) in s.hunters.iter_mut().zip(cars) {
            h.trace(me.pos);
            for i in 0..h.cops.len() {
                let input = h.drive(i, roads, me);
                let c = &mut h.cops[i];
                // they get back on their wheels (selfRightVehicleList)
                if c.over > 3. { c.car.flip(&*self.world); c.over = 0.; }
                let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == c.id) else { continue };
                patrol::goes(o, c, input, &self.world, self.kinds[o.model].1.hub_y);
            }
        }
    }

    /// Once a picture, in place of `patrol`. Each driver sees those who are after him
    pub fn survival_patrol(&mut self) -> bool {
        let Some(s) = &self.survival else { return false };
        let shown = s.hunters.each_ref().map(|h| h.cops.iter().map(|c| c.car.pos).collect::<Vec<_>>());
        let [first, second] = shown;
        self.traffic.cops = 0;
        self.hud.patrols.clear();
        self.hud.cops = first;
        if let Some(l) = &mut self.local { l.views.hud.patrols.clear(); l.views.hud.cops = second; }
        self.wails();
        true
    }

    /// How much of a blow counts: for the drivers, and for the police that are after them
    pub fn survival_tough(&self) -> [f64; 2] { self.survival.as_ref().map_or([1.; 2], |s| [survival::TOUGH[s.rules.level], survival::WEAK[s.rules.level]]) }

    /// Who is wrecked looks at what the other one sees
    pub fn looks_on(&self) -> Option<(V3, V3, f64)> {
        let out = self.survival.as_ref()?.rules.out;
        let me = self.is_second() as usize;
        (out[me] && !out[1 - me]).then(|| self.local.as_ref().map(|l| l.driver.held))?
    }

    pub fn survival_input(&self, input: Input) -> Input { if self.survival.as_ref().is_some_and(|s| s.rules.held()) { Input { hand: true, ..Default::default() } } else { input } }

    pub fn survival_gate(&self) -> Option<&Signs> { let s = self.survival.as_ref()?; s.rules.next()?; s.signs[s.rules.level].get(s.rules.passed) }

    pub fn survival_ahead(&self) -> Option<f64> { let d = sub(self.survival.as_ref()?.rules.next()?.at, self.car.pos); Some(d[0].atan2(d[2]).to_degrees()) }

    pub fn survival_duty(&self) -> Option<Duty> {
        if self.paneled() { return self.survival.as_ref().map(|_| Duty::default()); }
        let r = &self.survival.as_ref()?.rules;
        let title = self.playing.word(TITLE);
        let mut d = Duty::default();
        if let Some(won) = r.ended {
            let medal = ["", "Gold medal", "Silver medal", "Bronze medal"][r.medal()];
            let text = format!("{} / {}", r.done(), survival::LEVELS) + &if medal.is_empty() { String::new() } else { format!("    {}", dsf::lang::say(medal)) };
            d.end = Some(EndCard { won, title, text, pays: 0, keys: self.two_keys("Play again", "Leave") });
            return Some(d);
        }
        d.starts = (r.clock < 1.).then_some(1. - r.clock);
        d.board = Some(Board {
            title,
            text: format!("{} {} / {}", dsf::lang::say("Stage"), r.level + 1, survival::LEVELS),
            count: Some((r.passed, r.gates())),
            bar: Some(((r.level as f64 + r.passed as f64 / r.gates().max(1) as f64) / survival::LEVELS as f64, false)),
            ..Default::default()
        });
        Some(d)
    }

    pub fn survival_now(&self, what: &str) -> Option<f64> {
        let Some(s) = &self.survival else { return (what == "on").then_some(0.) };
        let r = &s.rules;
        Some(match what {
            "on" => 1.,
            "held" => r.held() as u8 as f64,
            "level" => r.level as f64 + 1.,
            "passed" => r.passed as f64,
            "gates" => r.gates() as f64,
            "out" => r.out[0] as u8 as f64,
            "out2" => r.out[1] as u8 as f64,
            "over" => r.ended.is_some() as u8 as f64,
            "won" => (r.ended == Some(true)) as u8 as f64,
            "cops" => s.slots.iter().flatten().count() as f64,
            "after" => s.hunters[0].cops.len() as f64,
            "after2" => s.hunters[1].cops.len() as f64,
            "near" => s.hunters[0].cops.iter().map(|c| len(sub(c.car.pos, self.car.pos))).fold(999., f64::min),
            "car2" => self.local.as_ref().map_or(0., |l| l.driver.id as f64),
            // how far the second driver's picture is from the first one's
            "eyes" => self.local.as_ref().map_or(999., |l| len(sub(self.held.0, l.driver.held.0))),
            _ => return None,
        })
    }

    /// For scripts of play.rs: driver k through the next n gates, one after another
    pub fn survival_skip(&mut self, k: usize, n: usize) -> Res<()> {
        for _ in 0..n {
            let Some(g) = self.survival.as_ref().and_then(|s| s.rules.next()) else { return Ok(()) };
            let to = |c: &mut Vehicle, w: &World| { c.place(w, add(g.at, [g.heading.sin(), 0., g.heading.cos()], -4.), g.heading.to_degrees()); c.vel = mulk(c.z, 15.); c.rolling(15., 1); };
            let world = self.world.clone();
            if k == 0 { to(&mut self.car, &world); } else if let Some(l) = &mut self.local { to(&mut l.driver.car, &world); }
            for _ in 0..100 { self.step(Input::default()); if self.survival.as_ref().is_none_or(|s| s.rules.next().is_none_or(|q| q.at != g.at)) { break; } }
        }
        Ok(())
    }
}
