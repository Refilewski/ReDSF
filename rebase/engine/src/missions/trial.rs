//! A checkpoint event owns a private VM, the car binding and its signs.
//! A script error terminates the attempt. Drop the session on error.
use super::*;
pub(super) mod objects;
pub use objects::Objects;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spawn {
    pub model: u32,
    pub at: V3,
    pub heading: f64,
    pub damage_scale: f64,
}
impl Spawn {
    pub fn place(&self, car: &mut Vehicle, world: &World) {
        car.place(world, self.at, self.heading.to_degrees());
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    pub locked: bool,
    pub can_pause: bool,
    pub passed: usize,
    pub total: usize,
    pub points: u32,
    pub left: f64,
    pub result: Option<End>,
    pub reason: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Course { Checkpoint(u32), Smash(u32) }

pub struct Trial {
    session: Missions,
    pub spawn: Spawn,
    pub title: u32,
    pub description: u32,
    pub score: Score,
    running: bool,
    scenery: Vec<crate::map::Spot>,
    pub objects: Option<Objects>,
    guide: super::chauffeur::Chauffeur,
}

impl Trial {
    pub fn read(game: &Path, world: Arc<World>, miles: bool, number: u32, model: u32) -> Res<Self> {
        Self::on_map(game, world, miles, Course::Checkpoint(number), model, None)
    }
    pub fn on_map(
        game: &Path,
        world: Arc<World>,
        miles: bool,
        course: Course,
        model: u32,
        map: Option<&crate::map::Map>,
    ) -> Res<Self> {
        let mut session = Missions::new(game, world, miles)?;
        let vm = &mut session.vm;
        let (number,smash)=match course { Course::Checkpoint(n)=>(n,false), Course::Smash(n)=>(n,true) };
        if number == 9 || smash {
            vm.run(include_bytes!("objects.lua"), "objects.lua")?;
        }
        vm.run(include_bytes!("race.lua"), "race.lua")?;
        vm.run(include_bytes!("trial.lua"), "trial.lua")?;
        let v = vm.call("trial_read", &[(number as f64).into(),smash.into()])?;
        let [x, y, z, h, k, title, description] = v.list() else {
            return Err("invalid activity card".into());
        };
        let num = |v: &Value| {
            v.number()
                .filter(|n| n.is_finite())
                .ok_or("invalid activity spawn")
        };
        let spawn = Spawn {
            model,
            at: [num(x)?, num(y)?, num(z)?],
            heading: num(h)?,
            damage_scale: num(k)?,
        };
        Ok(Self {
            scenery: objects::read(vm, "trial_objects", game, map)?,
            objects: None,
            guide: Default::default(),
            session,
            spawn,
            title: id(title.text().ok_or("no title")?),
            description: id(description.text().ok_or("no description")?),
            running: false,
            score: Score::default(),
        })
    }

    /// The caller places the physical vehicle at spawn before start and retry.
    pub fn start(&mut self, model: u32, car: &Car) -> Res<()> {
        self.quit()?;
        if model != self.spawn.model || len(sub(car.at, self.spawn.at)) > 4. {
            return Err("wrong car or start position for this activity".into());
        }
        self.session.take(model, car)?;
        self.session.vm.call("trial_start", &[])?;
        if !self.scenery.is_empty() {
            if self.session.vm.call("runtime_count", &[])?.number()
                != Some(self.scenery.len() as f64)
            {
                return Err("PropSystem.AddWatch: not all props were created".into());
            }
            self.objects = Some(Objects::new(self.scenery.clone()));
        }
        self.score = Score {
            locked: true,
            ..Default::default()
        };
        self.session.rest = 0.;
        self.guide = Default::default();
        self.running = true;
        Ok(())
    }

    /// A player who drives from gate to gate, or to the finish, for scripts of play.rs
    pub fn guide(&mut self, roads: &crate::roads::Roads, car: &Vehicle, top: f64) -> Res<Input> {
        let gates = self.session.vm.call("trial_route", &[])?;
        let all: Vec<V3> = gates.list().iter().filter_map(|g| numbers(g).get(..3)?.try_into().ok()).collect();
        let next = if all.len() == self.score.total { self.score.passed } else { 0 };
        Ok(all.get(next).map_or(Input { hand: true, ..Default::default() }, |g| self.guide.drive(roads, car, super::chauffeur::Course::To(*g), top)))
    }

    pub fn signs(&self) -> &Signs {
        &self.session.signs
    }

    pub fn quit(&mut self) -> Res<()> {
        if self.running {
            self.running = false;
            self.objects = None;
            self.session.signs.clear();
            self.session.vm.call("trial_stop", &[])?;
            if self.score.result.is_none() {
                self.score.result = Some(End::Left);
            }
        }
        Ok(())
    }

    pub fn step(&mut self, dt: f64, car: &Car) -> Res<()> {
        if !self.running || self.score.result.is_some() {
            return Ok(());
        }
        if !(0. ..1.).contains(&dt) {
            return Err("bad activity time step".into());
        }
        self.session.rest += dt;
        while self.session.rest + 1e-9 >= TICK {
            self.session.rest -= TICK;
            if let Err(e) = self.tick(car) {
                self.running = false;
                self.session.signs.clear();
                return Err(e);
            }
            if self.score.result.is_some() {
                self.quit()?;
                break;
            }
        }
        Ok(())
    }

    fn tick(&mut self, car: &Car) -> Res<()> {
        let vm = &mut self.session.vm;
        let v = vm.call("trial_step", &car.pose())?;
        let [state, passed, total, points, left, pay, reason, pause] = v.list() else {
            return Err("invalid activity score".into());
        };
        let num = |v: &Value| {
            v.number()
                .filter(|n| n.is_finite())
                .ok_or("invalid counter")
        };
        let result = match state.text() {
            Some("won") => Some(End::Won(num(pay)? as u32)),
            Some("lost") => Some(End::Lost),
            Some("wait" | "go") => None,
            _ => return Err("unrecognised activity state".into()),
        };
        let passed = num(passed)? as usize;
        self.session
            .signs
            .tell(&vm.call("mission_markers", &[])?, TICK)?;
        self.score = Score {
            result,
            can_pause: pause.yes(),
            passed,
            total: num(total)? as usize,
            points: num(points)? as u32,
            left: num(left)?.max(0.),
            locked: state.text() == Some("wait"),
            reason: id(reason.text().unwrap_or_default()),
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data, vehicle::STEP};

    /// Follow the card's road list. Only steering, gas and brake change after
    /// spawn. No writing positions, checkpoint numbers, time or the purse.
    #[test]
    fn drive_the_checkpoint_course() {
        let Ok(game) = data::need_game() else { return };
        let world = Arc::new(World::new(
            data::map(&game).unwrap().collision(|_| true).unwrap(),
        ));
        let mut t = Trial::read(&game, world.clone(), true, 1, 62).unwrap();
        let car = data::garage(&game).unwrap().load(62, 0).unwrap();
        let mut v = Vehicle::new(&car.drive, &*world);
        let mut damage = crate::damage::Damage::new(&car.panels, &car.drive);
        t.spawn.place(&mut v, &world);
        t.start(62, &Car::of(&v, 0., None, None)).unwrap();
        let roads = crate::roads::Roads::read(&game).unwrap();
        let mut path = vec![];
        for item in t.session.vm.call("trial_roads", &[]).unwrap().list() {
            let name = item.list()[0].text().unwrap();
            let forward = item.list()[1].text() == Some("with");
            let (id, road) = roads
                .roads
                .iter()
                .enumerate()
                .find(|(_, r)| r.name.eq_ignore_ascii_case(name))
                .unwrap_or_else(|| panic!("no road {name}, example {}", roads.roads[0].name));
            let steps = (road.long / 2.).ceil() as usize;
            for k in 0..steps {
                let s = road.long * k as f64 / steps as f64;
                let (p, dir) = roads.at(id as u32, if forward { s } else { road.long - s });
                let side = if forward { 1. } else { -1. };
                path.push(add(p, crate::roads::right(dir), 2.5 * side));
            }
        }
        let mut i = (0..path.len())
            .min_by(|&a, &b| len(sub(v.pos, path[a])).total_cmp(&len(sub(v.pos, path[b]))))
            .unwrap();
        let mut input = Input::default();
        for beat in 0..150 * 240 {
            let was = t.score.passed;
            if !t.score.locked {
                if beat % 4 == 0 {
                    i = (i..path.len().min(i + 15))
                        .min_by(|&a, &b| {
                            len(sub(v.pos, path[a])).total_cmp(&len(sub(v.pos, path[b])))
                        })
                        .unwrap();
                    let at = |j: usize| path[(i + j).min(path.len() - 1)];
                    let speed = v.speed();
                    let q = sub(at((4. + 0.26 * speed) as usize), v.pos);
                    let angle = dot(q, v.x).atan2(dot(q, v.z));
                    let mut top: f64 = 38.;
                    for j in (0..42).step_by(2) {
                        let a = sub(at(j + 4), at(j));
                        let b = sub(at(j + 8), at(j + 4));
                        if len(a) < 3. || len(b) < 3. {
                            break;
                        }
                        let curve = len(sub(norm(b), norm(a))) / 8.;
                        top = top.min((8. / curve.max(0.001) + 24. * j as f64).sqrt());
                    }
                    input = Input {
                        steer: (3. * angle - 0.12 * v.ang[1]).clamp(-1., 1.),
                        gas: if speed < top { 1. } else { 0. },
                        brake: ((speed - top - 1.) / 6.).clamp(0., 1.),
                        ..Default::default()
                    };
                }
                v.step(&*world, input);
                damage.step(&v, &*world);
            }
            t.step(STEP, &Car::of(&v, damage.total, None, None))
                .unwrap();
            if t.score.passed != was || t.score.result.is_some() {
                println!(
                    "{:.1}s #{i} {:.1?} {:.1}m/s dmg {:.2} gates {} WP {} {:?}",
                    beat as f64 * STEP,
                    v.pos,
                    v.speed(),
                    damage.total,
                    t.score.passed,
                    t.score.points,
                    t.score.result
                );
            }
            if t.score.result.is_some() {
                break;
            }
        }
        assert_eq!(t.score.passed, 10);
        assert!(t.score.points > 0);
        // The two HUD tasks have separate numeric fields. A final timer
        // tick can change the live bar after the gate has locked in the pay.
        assert!(
            matches!(t.score.result, Some(End::Won(pay)) if pay > 0 && pay <= 2000 && pay.abs_diff(t.score.points) <= 50)
        );
        let win = t.score;
        t.step(0.5, &Car::of(&v, 1., None, None)).unwrap();
        assert_eq!(t.score, win);
        t.spawn.place(&mut v, &world);
        t.start(62, &Car::of(&v, 0., None, None)).unwrap();
        for _ in 0..60 * 240 {
            let go = !t.score.locked && t.score.passed == 0;
            let controls = Input {
                gas: if go { 1. } else { 0. },
                hand: !go,
                ..Default::default()
            };
            v.step(&*world, controls);
            t.step(STEP, &Car::of(&v, 0., None, None)).unwrap();
            if t.score.result.is_some() {
                break;
            }
        }
        println!("Stopped after the first gate: {:?}", t.score);
        assert_eq!((t.score.passed, t.score.result), (1, Some(End::Lost)));
    }

    #[test]
    fn smash_uses_impacts_and_a_separate_finish() {
        let Ok(game)=data::need_game() else{return};
        let map=data::map(&game).unwrap();
        let world=Arc::new(World::new(map.collision(|_|true).unwrap()));
        let mut car=Vehicle::new(&data::garage(&game).unwrap().load(62,0).unwrap().drive,&*world);
        for n in 1..=4 {
            let mut t=Trial::on_map(&game,world.clone(),true,Course::Smash(n),62,Some(&map)).unwrap();
            t.spawn.place(&mut car,&world);
            let start=Car::of(&car,0.,None,None);
            t.start(62,&start).unwrap();
            for _ in 0..650 {t.step(TICK,&start).unwrap();}
            println!("smash {n} {:?}, markers {}",t.score,t.signs().list().count());
            assert!(!t.score.locked && t.score.result.is_none());
            assert_eq!(t.score.passed,0);
            let obj=t.objects.as_mut().unwrap();
            let shown=obj.moved();
            assert_eq!(shown.len(),t.score.total);
            let target=shown[0].at;
            let marks=t.signs().list().filter(|s|s.gadget==75).count();
            assert_eq!(marks,t.score.total);
            let before=t.score.points;
            let spot=&t.scenery[0];
            println!("foot {:?} dimensions {:?} from {:?} at {:?}",spot.foot(),sub(spot.hi,spot.lo),car.z,target);
            car.pos=add(target,car.z,-7.);
            car.vel=mulk(car.z,20.);
            let to=add(target,car.z,7.);
            let steps=(len(sub(to,car.pos))/(len(car.vel)*STEP)).ceil() as usize;
            for _ in 0..steps {
                let from=car.pos;
                car.pos=add(from,car.vel,STEP);
                t.hit_objects(&mut car,from,false,&world,STEP).unwrap();
            }
            println!("watched {:?}", t.session.vm.call("runtime_count",&[]).unwrap().number());
            for _ in 0..12 { t.step(TICK,&Car::of(&car,0.,None,None)).unwrap(); }
            assert!(t.score.passed>0 && t.score.points>before,"{n} before {before} {:?}",t.score);
            assert!(t.signs().list().filter(|s|s.gadget==75).count()<marks);
            assert!(t.score.result.is_none());
            let route=t.session.vm.call("trial_route",&[]).unwrap();
            let end=route.list()[0].list();
            let finish=Car{at:std::array::from_fn(|i|end[i].number().unwrap()),..start};
            for _ in 0..120 { t.step(TICK,&finish).unwrap(); }
            assert!(matches!(t.score.result,Some(End::Won(pay)) if pay>0),"{n} {:?}",t.score);
            assert!(t.objects.is_none());
            t.start(62,&start).unwrap();
            for _ in 0..120*180 { t.step(TICK,&start).unwrap(); if t.score.result.is_some(){break;} }
            assert_eq!(t.score.result,Some(End::Lost));
            assert_eq!(t.score.passed,0);
        }
    }

    #[test]
    fn temporary_props_report_real_contacts_and_reset() {
        let Ok(game) = data::need_game() else { return };
        let map = data::map(&game).unwrap();
        let world = Arc::new(World::new(map.collision(|_| true).unwrap()));
        let mut t = Trial::on_map(&game, world.clone(), true, Course::Checkpoint(9), 62, Some(&map)).unwrap();
        let mut car = Vehicle::new(
            &data::garage(&game).unwrap().load(62, 0).unwrap().drive,
            &*world,
        );
        t.spawn.place(&mut car, &world);
        let start = Car::of(&car, 0., None, None);
        t.start(62, &start).unwrap();
        let o = t.objects.as_mut().unwrap();
        assert_eq!(o.spots().len(), 2);
        let shown = o.moved();
        assert_eq!(shown.len(), 2);
        assert!(o.moved().is_empty());
        for s in o.spots() {
            assert!(!map.wreck(s, true).unwrap().spans.is_empty());
        }
        let aim = shown[1].at;
        // A controlled swept impact at the position read from the package.
        let from = add(aim, car.z, -6.);
        car.pos = add(aim, car.z, -1.);
        car.vel = mulk(car.z, 20.);
        t.hit_objects(&mut car, from, false, &world, STEP).unwrap();
        let changes = t.objects.as_mut().unwrap().moved();
        assert!(changes.iter().any(|m| m.spot == 1 && m.bit > 0));
        assert_eq!(
            t.session.vm.call("runtime_count", &[]).unwrap().number(),
            Some(1.)
        );
        t.quit().unwrap();
        assert!(t.objects.is_none());
        assert_eq!(
            t.session.vm.call("runtime_count", &[]).unwrap().number(),
            Some(0.)
        );
        t.start(62, &start).unwrap();
        assert_eq!(t.objects.as_mut().unwrap().moved().len(), 2);
        t.quit().unwrap();
    }

    // Feed the real callbacks with short segments. This checks ordering,
    // rejection of a premature finish, and payouts, not route drivability.
    #[test]
    fn each_supported_card_can_win_then_lose() {
        let Ok(game) = data::need_game() else { return };
        let world = Arc::new(World::new(
            data::map(&game).unwrap().collision(|_| true).unwrap(),
        ));
        let mut v = Vehicle::new(
            &data::garage(&game).unwrap().load(62, 0).unwrap().drive,
            &*world,
        );
        for n in 1..=9 {
            let mut t = Trial::read(&game, world.clone(), true, n, 62).unwrap();
            t.spawn.place(&mut v, &world);
            let start = Car::of(&v, 0., None, None);
            t.start(62, &start).unwrap();
            let gates = t.session.vm.call("trial_route", &[]).unwrap();
            let mut c = start;
            for _ in 0..600 {
                t.step(TICK, &c).unwrap();
                if !t.score.locked {
                    break;
                }
            }
            assert!(!t.score.locked && !gates.list().is_empty());
            assert_eq!(t.score.total, gates.list().len());
            for (i, g) in gates.list().iter().enumerate() {
                let value = |k: usize| g.list()[k].number().unwrap();
                let (s, cos) = value(3).sin_cos();
                let p = [value(0), value(1), value(2)];
                for sign in [-1., 1.] {
                    let goal = add(p, [s, 0., cos], sign * 2.);
                    let from = c.at;
                    let by = sub(goal, from);
                    let count = (len(by) / 7.).ceil().max(1.) as usize;
                    for k in 1..=count {
                        c.at = add(from, by, k as f64 / count as f64);
                        t.step(TICK, &c).unwrap();
                    }
                }
                assert_eq!(t.score.passed, i + 1, "card {n} {:?}", t.score);
                if i + 1 < gates.list().len() {
                    assert_eq!(t.score.result, None);
                }
            }
            // The finish task runs after the checkpoint callback.
            for _ in 0..120 {
                if t.score.result.is_some() {
                    break;
                }
                t.step(TICK, &c).unwrap();
            }
            assert!(
                matches!(t.score.result,Some(End::Won(pay)) if pay > 0),
                "{n} {:?}",
                t.score
            );
            println!(
                "checkpoint {n} {:?} after {} gates",
                t.score.result, t.score.total
            );
            t.start(62, &start).unwrap();
            for _ in 0..1200 {
                t.step(
                    TICK,
                    &Car {
                        damage: 1.,
                        ..start
                    },
                )
                .unwrap();
                if t.score.result.is_some() {
                    break;
                }
            }
            assert_eq!(t.score.result, Some(End::Lost));
        }
        assert!(Trial::read(&game, world, true, 10, 62).is_err());
    }

    #[test]
    fn countdown_gates_loss_retry_and_quit() {
        let Ok(game) = data::need_game() else { return };
        let world = Arc::new(World::new(
            data::map(&game).unwrap().collision(|_| true).unwrap(),
        ));
        let mut t = Trial::read(&game, world.clone(), true, 1, 62).unwrap();
        let mut v = Vehicle::new(
            &data::garage(&game).unwrap().load(62, 0).unwrap().drive,
            &*world,
        );
        t.spawn.place(&mut v, &world);
        let mut c = Car::of(&v, 0., None, None);
        t.start(62, &c).unwrap();
        for _ in 0..350 {
            t.step(TICK, &c).unwrap();
        }
        assert!(t.score.locked && !t.score.can_pause && t.signs().list().count() == 0);
        for _ in 0..20 {
            t.step(TICK, &c).unwrap();
        }
        assert!(
            !t.score.locked && t.signs().list().any(|g| g.number == [1, 10]),
            "{:?}",
            t.score
        );
        assert_eq!(t.score.points, 2000);
        for _ in 0..5000 {
            t.step(TICK, &c).unwrap();
        }
        assert_eq!(t.score.result, Some(End::Lost));
        assert_eq!(t.score.passed, 0);
        let timeout = t.score.reason;
        let old = t
            .session
            .vm
            .run(b"return RaceManager.AddRacer(1, mission_car())", "expired")
            .unwrap_err();
        assert!(old.contains("expired race"), "{old}");
        t.start(62, &c).unwrap();
        c.damage = 1.;
        for _ in 0..800 {
            t.step(STEP, &c).unwrap();
        }
        assert_eq!(t.score.result, Some(End::Lost));
        assert_ne!(t.score.reason, timeout);
        c.damage = 0.;
        t.start(62, &c).unwrap();
        let duplicate = t
            .session
            .vm
            .run(
                b"return RaceManager.AddRacer(3, mission_car())",
                "duplicate",
            )
            .unwrap_err();
        assert!(
            duplicate.contains("RaceManager.AddRacer with opponents"),
            "{duplicate}"
        );
        t.quit().unwrap();
        assert_eq!(t.score.result, Some(End::Left));
        assert_eq!(t.signs().list().count(), 0);
    }
}
