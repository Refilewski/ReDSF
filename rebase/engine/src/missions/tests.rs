//! Dares driven by the game's own scripts, with our real car and the real city, without a window, other cars or people. Nothing is measured against the running game here
use super::*; use crate::{pilot::Pilot, roads::Roads, stunts::Stunts, traffic::Traffic, vehicle::STEP};
struct Drive { m: Missions, world: Arc<World>, roads: Roads, car: Vehicle, stunts: Stunts }
/// None without the game. Dare `id` begun in a Dodge Challenger (62) at the place the game gives
fn begin(id: u32) -> Option<Drive> { start(id, false) }
fn start(id: u32, miles: bool) -> Option<Drive> {
    let game = crate::data::need_game().ok()?; let map = crate::data::map(&game).unwrap(); let world = Arc::new(World::new(map.collision(|_| true).unwrap())); let mut m = Missions::new(&game, world.clone(), miles).unwrap();
    let d = m.dares().unwrap().into_iter().find(|d| d.id == id).unwrap(); let drive = crate::data::garage(&game).unwrap().load(62, 0).unwrap().drive; let mut car = Vehicle::new(&drive, &*world); car.place(&*world, d.at, d.heading.to_degrees()); for _ in 0..240 { car.step(&*world, Input::default()); }
    m.dare(id, 62, &Car::of(&car, 0., None, None)).unwrap(); Some(Drive { m, world, roads: Roads::read(&game).unwrap(), car, stunts: Stunts::default() })
}
impl Drive {
    /// One step of the physics and what the scripts hear of it
    fn step(&mut self, input: Input) -> Vec<Blow> { self.car.step(&*self.world, input); self.stunts.step(&self.car, &[], input.boost, STEP); self.m.driving(self.stunts.earned(), &[]).unwrap(); let [drift, jump] = self.stunts.running(self.car.pos); let blows = Blow::walls(&self.car); self.m.step(STEP, input, &Car::of(&self.car, 0., drift, jump), &blows).unwrap(); blows }
    /// Along the streets, at most so fast (m/s), until the dare ends or the time is over. Returns the metres driven and the seconds
    fn along(&mut self, fast: f64, seconds: f64) -> (f64, f64) {
        let mut p = Pilot::new(0., "dare"); p.limit = Some(fast); let empty = Traffic::new(vec![], vec![], 0); let (mut far, mut t, mut input, mut beat) = (0., 0., Input::default(), 0);
        while t < seconds && self.m.ends.is_empty() { if beat % 12 == 0 { input = p.drive(&self.roads, &*self.world, &self.car, &empty, &[]); } beat += 1; let was = self.car.pos; self.step(input); far += len(sub(self.car.pos, was)); t += STEP; } (far, t)
    }
    fn percent(&self) -> f64 { self.m.now().unwrap().percent }
}

/// Run at the same pose for a while, through the ordinary protected entry points.
fn hold(m: &mut Missions, car: &Car, input: Input, ticks: usize) {
    for _ in 0..ticks {
        m.step(TICK, input, car, &[]).unwrap();
        if !m.ends.is_empty() { break; }
    }
}

#[test] fn camera_and_boost_conditions_reset() {
    use crate::boost::Boost;
    let Some(mut d) = begin(201) else { return };
    let mut c = Car::of(&d.car, 0., None, None);
    c.speed = 70.;
    hold(&mut d.m, &c, Input::default(), 120);
    assert!(d.m.ends.is_empty());
    c.camera = 1;
    hold(&mut d.m, &c, Input::default(), 120);
    assert!(matches!(&d.m.ends[..], [(201, End::Won(_))]), "{:?}", d.m.now());
    for (id, level, camera, win) in [(103,0,0,false), (103,1,0,true), (108,2,0,true), (217,3,0,false), (217,3,3,true)] {
        c.camera = camera;
        d.m.dare(id, 62, &c).unwrap();
        let mut boost = Boost::of(level);
        for _ in 0..120*7 {
            let on = boost.step(true, true, true, None, TICK);
            hold(&mut d.m, &c, Input { boost: on, ..Default::default() }, 1);
            if !d.m.ends.is_empty() { break; }
        }
        println!("{id} level {level} camera {camera}: {:?}", d.m.ends);
        assert_eq!(matches!(&d.m.ends[..], [(_, End::Won(_))]), win, "{id}: {:?}", d.m.now());
    }
}

#[test] fn overtakes_come_from_passing_traffic() {
    use crate::traffic::{Other, size};
    let Some(mut d) = begin(401) else { return };
    let game = crate::data::need_game().unwrap();
    let shape = size(&crate::data::garage(&game).unwrap().load(62, 0).unwrap().drive);
    let road = World::new(vec![]);
    road.plate.set(0.).unwrap();
    d.car.place(&road, [0.;3], 0.);
    let mut c = Car::of(&d.car, 0., None, None);
    c.camera = 2;
    d.m.dare(401, 62, &c).unwrap();
    let cars: Vec<_> = (0..15).map(|i| Other::stands(i, [3.,0.,30.+12.*i as f64],
        if i % 2 == 0 { 1. } else { -1. }, 0., shape)).collect();
    let input = Input { gas: 1., ..Default::default() };
    let mut passed = 0;
    for _ in 0..240*25 {
        d.car.step(&road, input);
        d.stunts.step(&d.car, &cars, false, STEP);
        c = Car { camera: 2, ..Car::of(&d.car, 0., None, None) };
        let events = d.stunts.feats();
        passed += events.len();
        d.m.feats(&c, &events, |_| Some(62), |_| None).unwrap();
        d.m.step(STEP, input, &c, &[]).unwrap();
        if !d.m.ends.is_empty() { break; }
    }
    println!("401: {passed} passes, {:?} {:?}", d.m.ends, d.m.now());
    assert_eq!(passed, 15);
    assert!(matches!(&d.m.ends[..], [(401, End::Won(_))]));
}

#[test] fn oncoming_requires_an_actual_lane_and_resets() {
    let Some(mut d) = begin(101) else { return };
    let mut c = Car::of(&d.car, 0., None, None);
    let (r, road) = d.roads.roads.iter().enumerate().find(|(i,r)| {
        r.long > 120. && d.roads.lanes(*i as u32, r.long/2.).iter().any(|l| l.way == 1)
    }).unwrap();
    let r = r as u32;
    let s = road.long / 2.;
    let (_, z) = d.roads.at(r, s);
    let lane = d.roads.lanes(r, s).iter().find(|l| l.way == 1).unwrap();
    c.at = d.roads.beside(r, s, lane.mid).0;
    c.speed = 35.;
    for (direction, off, seconds, win) in [(1.,0,22,false), (-1.,4,22,false), (-1.,0,12,false), (1.,0,3,false), (-1.,0,12,false), (-1.,0,10,true)] {
        c.with_flow = crate::traffic::own_side(&d.roads, c.at, mulk(z, direction));
        assert_eq!(c.with_flow, direction > 0.);
        c.off_road = off;
        hold(&mut d.m, &c, Input::default(), seconds * 120);
        assert_eq!(matches!(&d.m.ends[..], [(101, End::Won(_))]), win, "direction {direction} off {off} {:?}", d.m.now());
    }
}

/// 403 drift, 405 flight, 412 a thousand metres without a blow: only through the Thrill Cam, which the scripts ask for when it is owned
#[test] fn thrill_cam_has_to_be_owned_and_on() {
    let Some(mut d) = begin(402) else { return };
    for id in [403, 405, 412] { for (own, camera, win) in [(false, 0, false), (true, 0, false), (true, 3, false), (true, 4, true)] {
        let mut c = Car { speed: 20., ..Car::of(&d.car, 0., None, None) }; c.camera = camera; d.m.owns(own, 0, false).unwrap(); assert_eq!(d.m.dare(id, 62, &c).unwrap(), if own && camera != 4 { Some(4) } else { None }, "{id}");
        hold(&mut d.m, &c, Input::default(), 30); let z = [c.heading.sin(), 0., c.heading.cos()]; if id == 412 && win { d.m.step(TICK, Input::default(), &c, &[Blow { car: Some((1, 62)), force: 3900., up: 0., along: 0., side: "Front", towed: false }]).unwrap(); }
        for i in 0..120 * 52 { c.at = add(c.at, z, 20. * TICK); let far = (i as f64 - 60.) * 20. * TICK; let now = (0. ..35.).contains(&far).then_some(far); match id { 403 => c.drift = now, 405 => c.jump = now, _ => {} } d.m.step(TICK, Input { gas: 1., ..Default::default() }, &c, &[]).unwrap(); if !d.m.ends.is_empty() { break; } }
        assert_eq!(matches!(&d.m.ends[..], [(_, End::Won(_))]), win, "{id} owned {own} camera {camera}: {:?} {:?}", d.m.ends, d.m.now());
    } }
}

#[test] fn repeated_collision_with_one_car_is_one_tag() {
    let Some(mut d) = begin(106) else { return };
    let c = Car::of(&d.car, 0., None, None);
    hold(&mut d.m, &c, Input::default(), 60);
    for (id, model) in [(1,62), (2,268), (2,268), (3,268), (4,268), (5,268), (6,268)] {
        let b = Blow { car: Some((id,model)), force: 1500., up: 0., along: 0., side: "Front", towed: false };
        d.m.step(TICK, Input::default(), &c, &[b]).unwrap();
        hold(&mut d.m, &c, Input::default(), 60);
        assert_eq!(matches!(&d.m.ends[..], [(106, End::Won(_))]), id == 6, "car {id}, {:?}", d.m.now());
    }
}

/// Conditions in the compiled scripts, isolated from the drive. These
/// samples test the rules and callbacks, not the feasibility of the stunt.
#[test] fn jumps_roll_and_handbrake_need_their_events() {
    use crate::stunts::Feat;
    let Some(mut d) = begin(107) else { return };
    let mut c = Car::of(&d.car, 0., None, None);
    c.speed = 35.;
    for (id, count) in [(107,5), (207,1), (311,1), (320,3), (419,1), (308,1), (316,1)] {
        c.camera = 3;
        d.m.dare(id, 62, &c).unwrap();
        hold(&mut d.m, &c, Input::default(), 60);
        assert!(d.m.ends.is_empty());
        for n in 1..=count {
            c.jump = Some(2.);
            hold(&mut d.m, &c, Input::default(), 36);
            let event = match id {
                207 | 311 | 320 => Some(Feat::Over { model: 0 }),
                419 => Some(Feat::Roll { radians: std::f64::consts::TAU, wheels: 4 }),
                _ => None,
            };
            d.m.feats(&c, event.as_slice(), |_| Some(62), |_| None).unwrap();
            c.jump = Some(85.);
            hold(&mut d.m, &c, Input::default(), 36);
            c.jump = None;
            hold(&mut d.m, &c, Input::default(), 72);
            assert_eq!(matches!(&d.m.ends[..], [(_, End::Won(_))]), n == count, "{id} after {n}: {:?}", d.m.now());
        }
    }
    d.m.dare(203, 62, &c).unwrap();
    for (gas, hand) in [(1.,true), (0.,false), (0.,true)] {
        for _ in 0..400 {
            c.at[2] += c.speed * TICK;
            hold(&mut d.m, &c, Input { gas, hand, ..Default::default() }, 1);
        }
        assert_eq!(matches!(&d.m.ends[..], [(203, End::Won(_))]), hand && gas == 0., "{:?}", d.m.now());
    }
}

#[test] fn speed_and_model_filters_use_the_instruments() {
    let Some(mut d) = begin(204) else { return };
    let mut c = Car::of(&d.car, 0., None, None);
    c.speed = 45.;
    hold(&mut d.m, &c, Input::default(), 22*120);
    assert!(d.m.ends.is_empty(), "wrong model");
    d.m.rise().unwrap();
    d.m.take(167, &c).unwrap();
    hold(&mut d.m, &c, Input::default(), 22*120);
    assert!(matches!(&d.m.ends[..], [(204, End::Won(_))]), "{:?}", d.m.now());
    for id in [206, 212, 220] {
        c.speed = 0.;
        c.camera = 3;
        d.m.dare(id, 62, &c).unwrap();
        hold(&mut d.m, &c, Input::default(), 60);
        assert!(d.m.ends.is_empty());
        c.speed = 71.; // the speedometer curve is needed even at this speed
        hold(&mut d.m, &c, Input::default(), 32*120);
        assert!(matches!(&d.m.ends[..], [(_, End::Won(_))]), "{id}: {:?}", d.m.now());
    }
}

#[test] fn a_car_below_the_flight_is_not_a_car_to_the_side() {
    use crate::traffic::{Other, size};
    let Some(mut d) = begin(207) else { return };
    let game = crate::data::need_game().unwrap();
    let shape = size(&crate::data::garage(&game).unwrap().load(62, 0).unwrap().drive);
    let road = World::new(vec![]);
    road.plate.set(0.).unwrap();
    for aside in [4., 0.] {
        d.car.place(&road, [0.;3], 0.);
        d.stunts.forget();
        let cars = [Other::stands(1, [aside,0.,20.], 1., 0., shape)];
        hold(&mut d.m, &Car::of(&d.car, 0., None, None), Input::default(), 60);
        d.car.pos[1] += 1.5;
        d.car.vel = [0., 6., 32.];
        for _ in 0..240*3 {
            d.car.step(&road, Input::default());
            d.stunts.step(&d.car, &cars, false, STEP);
            let [drift, jump] = d.stunts.running(d.car.pos);
            let c = Car::of(&d.car, 0., drift, jump);
            d.m.feats(&c, &d.stunts.feats(), |_| Some(62), |_| None).unwrap();
            d.m.step(STEP, Input::default(), &c, &[]).unwrap();
            if !d.m.ends.is_empty() { break; }
        }
        assert_eq!(matches!(&d.m.ends[..], [(207, End::Won(_))]), aside == 0.);
    }
}

#[test] fn shift_remembers_individual_cars_even_of_the_same_model() {
    let Some(mut d) = begin(202) else { return };
    let mut c = Car::of(&d.car, 0., None, None);
    c.speed = 60.;
    // A, A again without changing, B, A returning from traffic, then C, D and E.
    // Adjacent ids above 2^24 would alias if passed through Lua as floats.
    let k = 1u64 << 32;
    for id in [202, 211, 213, 216] {
        d.m.dare(id, 62, &c).unwrap();
        hold(&mut d.m, &c, Input::default(), 90);
        let first = d.percent();
        assert!(first > 0. && first < 30., "{id} first {first}");
        for (i, change) in [None, Some((1,2)), Some((3,1)), Some((4,5)), Some((6,7)), Some((8,9))].into_iter().enumerate() {
            d.m.rise().unwrap();
            hold(&mut d.m, &c, Input::default(), 30);
            match change {
                Some((old,new)) => d.m.switch(62, &c, Some(k+old), Some(k+new)).unwrap(),
                None => d.m.take(62, &c).unwrap(),
            }
            hold(&mut d.m, &c, Input::default(), 90);
            assert_eq!(matches!(&d.m.ends[..], [(_, End::Won(_))]), i == 5, "{id} change {i}: {:?}", d.m.now());
            if i < 5 { assert!((d.percent() - first * [1.,2.,2.,3.,4.][i]).abs() < 0.1, "{id} change {i}: {:?}", d.m.now()); }
        }
    }
}

#[test] fn jump_total_belongs_to_one_car() {
    let Some(mut d) = begin(112) else { return };
    let mut c = Car::of(&d.car, 0., None, None);
    c.speed = 35.;
    for i in 0..3 {
        if i == 1 { d.m.rise().unwrap(); d.m.switch(62, &c, Some(10), Some(11)).unwrap(); }
        hold(&mut d.m, &c, Input::default(), 120);
        c.jump = Some(155.);
        hold(&mut d.m, &c, Input::default(), 120);
        c.jump = None;
        hold(&mut d.m, &c, Input::default(), 120);
        assert_eq!(matches!(&d.m.ends[..], [(112, End::Won(_))]), i == 2, "{i}: {:?}", d.m.now());
    }
}

#[test] fn jumps_off_a_ramp_need_deck_contact() {
    use crate::traffic::{self, Deck, Decks, Other, RAMP};
    let Some(mut d) = begin(303) else { return };
    let game = crate::data::need_game().unwrap();
    let ramp = crate::data::garage(&game).unwrap().load(RAMP, 0).unwrap().drive;
    let road = World::new(vec![]);
    road.plate.set(0.).unwrap();
    let input = Input { gas: 0.6, ..Default::default() };
    for (n, start) in [12., 46., 46., 46.].into_iter().enumerate() {
        let truck = Other::stands(n as u64, [0.;3], 1., 0., traffic::size(&ramp));
        let land = Decks { land: &road, all: vec![Deck::of(&truck, ramp.hub_y)] };
        d.car.place(&land, [0.,0.,-20.], 0.);
        d.car.vel = mulk(d.car.z, start);
        d.car.rolling(start, if start > 20. { 4 } else { 2 });
        if n >= 2 { d.m.rise().unwrap(); d.m.switch(62, &Car::of(&d.car, 0., None, None), Some(100+n as u64), Some(200+n as u64)).unwrap(); }
        let mut touched = false;
        for _ in 0..900 {
            d.car.step(&land, input);
            let was = d.m.deck.is_some();
            d.m.traffic(&d.car, std::slice::from_ref(&truck), |_| Some((RAMP, ramp.hub_y))).unwrap();
            if was != d.m.deck.is_some() { println!("deck {} wheels {} v {:.1} pos {:.2?}", !was, d.car.down, len(d.car.vel), d.car.pos); }
            touched |= d.m.deck.is_some();
            d.m.step(STEP, input, &Car::of(&d.car, 0., None, None), &[]).unwrap();
            if !d.m.ends.is_empty() { break; }
        }
        println!("303: {start} m/s, contact {touched}, {:?} {:?}", d.m.now(), d.m.ends);
        assert!(touched);
        assert_eq!(matches!(&d.m.ends[..], [(303, End::Won(_))]), n == 3);
        if n == 0 { assert_eq!(d.percent(), 0.); }
    }
}

#[test] fn ramp_jump_rules_check_relative_speed_and_each_driver() {
    let Some(mut d) = begin(305) else { return };
    let mut c = Car::of(&d.car, 0., None, None);
    c.speed = 32.;
    for (id, count) in [(305, 4), (307, 4), (314, 6)] {
        d.m.dare(id, 272, &c).unwrap();
        for i in 0..=count {
            if i > 1 { d.m.rise().unwrap(); d.m.switch(272, &c, Some(i), Some(100+i)).unwrap(); }
            hold(&mut d.m, &c, Input::default(), 60);
            d.m.vm.call("mission_board", &["17".into(), (crate::traffic::RAMP as f64).into()]).unwrap();
            d.m.vm.call("mission_leave_deck", &[true.into(), 32f64.into(), (if i == 0 { 9. } else { 11. }).into()]).unwrap();
            hold(&mut d.m, &c, Input::default(), 60);
            if i == 0 { assert_eq!(d.percent(), 0.); }
            assert_eq!(matches!(&d.m.ends[..], [(_, End::Won(_))]), i == count, "{id} jump {i}: {:?}", d.m.now());
        }
    }
}

#[test] fn time_on_a_ramp_is_continuous() {
    let Some(mut d) = begin(114) else { return };
    let c = Car::of(&d.car, 0., None, None);
    hold(&mut d.m, &c, Input::default(), 60);
    for n in 0..2 {
        d.m.vm.call("mission_board", &["17".into(), (crate::traffic::RAMP as f64).into()]).unwrap();
        hold(&mut d.m, &c, Input::default(), 120*6);
        assert!(d.m.ends.is_empty(), "time combined across contacts");
        if n == 0 { d.m.vm.call("mission_leave_deck", &[false.into(), 0f64.into(), 0f64.into()]).unwrap(); }
    }
    hold(&mut d.m, &c, Input::default(), 120*5);
    assert!(matches!(&d.m.ends[..], [(114, End::Won(_))]), "{:?}", d.m.now());
}

#[test] fn marked_props_match_real_instances_and_disappear_on_impact() {
    let Some(mut d) = begin(105) else { return };
    d.m.stop().unwrap();
    let game = crate::data::need_game().unwrap();
    let shapes = crate::map::gates::read(&game).unwrap();
    assert!(!shapes.shapes[&75].is_empty());
    let props = crate::props::Props::new(crate::data::map(&game).unwrap().spots().unwrap());
    d.m.targets(&props).unwrap();
    let list = d.m.dares().unwrap();
    let target = list.iter().find(|d| d.id == 407).unwrap();
    assert!(target.lacks.is_empty(), "{:?}", target.lacks);
    assert_eq!(list.iter().filter(|d| d.lacks.is_empty()).count(), 80);
    let c = Car { at: target.at, ..Car::of(&d.car, 0., None, None) };
    d.m.dare(407, 62, &c).unwrap();
    hold(&mut d.m, &c, Input::default(), 60);
    let signs = |m: &Missions| m.signs.list().filter(|s| s.gadget == 75 && s.visible).map(|s| s.at).collect::<Vec<_>>();
    let marked = signs(&d.m);
    println!("407: {} targets near the start", marked.len());
    assert!(marked.len() >= 15);
    let hits: Vec<_> = marked.iter().map(|pos| {
        let at = add(*pos, [0.,1.,0.], -4.);
        assert!(len(sub(at, c.at)) <= 1000.1);
        props.spots().iter().position(|p| len(sub(p.m[3], at)) < 0.01).unwrap() as u32
    }).collect();
    let other = props.spots().iter().position(|s| len(sub(s.m[3], c.at)) < 50. && !hits.iter().any(|i| props.spots()[*i as usize].model_uid() == s.model_uid())).unwrap();
    d.m.driving(0, &[other as u32]).unwrap();
    hold(&mut d.m, &c, Input::default(), 30);
    assert_eq!(d.percent(), 0.);
    for (i, hit) in hits.iter().take(15).enumerate() {
        d.m.driving(0, &[*hit]).unwrap();
        hold(&mut d.m, &c, Input::default(), 30);
        if i < 14 { assert_eq!(signs(&d.m).len(), marked.len() - i - 1); }
    }
    assert!(matches!(&d.m.ends[..], [(407, End::Won(_))]), "{:?}", d.m.now());
}

/// A row of standing bollards on a test strip. Only first impacts go to the
/// watch, even when the car then shoves the loose bodies along the strip.
#[test] fn props_count_once_and_the_clock_can_beat_the_car() {
    use crate::{map::Spot, props::Props};
    let Some(mut d) = begin(105) else { return };
    let strip = World::new(vec![]);
    strip.plate.set(0.).unwrap();
    for n in [29, 30] {
        d.car.place(&strip, [0.; 3], 0.);
        d.m.dare(105, 62, &Car::of(&d.car, 0., None, None)).unwrap();
        let mut props = Props::new((0..n).map(|k| Spot::plain(
            [[1.,0.,0.], [0.,1.,0.], [0.,0.,1.], [0.2,0.,10. + k as f64 * 4.]],
            [-0.08,0.,-0.08], [0.08,0.91,0.08], [-0.08,0.08,-0.08,0.08])).collect());
        let input = Input { gas: 1., ..Input::default() };
        for _ in 0..(50. / STEP) as usize {
            let from = d.car.pos;
            d.car.step(&strip, input);
            props.step(&strip, STEP);
            let hits: Vec<_> = props.car_from(&mut d.car, from, false).iter().map(|h| h.3).collect();
            d.m.driving(0, &hits).unwrap();
            d.m.step(STEP, input, &Car::of(&d.car, 0., None, None), &[]).unwrap();
            if !d.m.ends.is_empty() { break; }
        }
        println!("105: {} down, {:?}", props.fallen(), d.m.ends);
        assert_eq!(props.fallen(), n);
        assert_eq!(d.m.ends.len(), 1);
        assert_eq!(d.m.ends[0].1 == End::Lost, n < 30);
        assert_eq!(matches!(d.m.ends[0].1, End::Won(_)), n == 30);
    }
}

/// 318 uses the player's closest road, not the prop's coordinates. Exercise
/// the filter separately from car/prop contact, on both kinds of AIEX road.
#[test] fn only_alleys_count_in_318() {
    let Some(mut d) = begin(318) else { return };
    let mut c = Car::of(&d.car, 0., None, None);
    for driving in [true, false] {
        let (i, road) = d.roads.roads.iter().enumerate().find(|(i,r)| {
            r.long > 40. && d.roads.lanes(*i as u32, r.long/2.).iter().any(|l| matches!(l.way, 1 | 2)) == driving
        }).unwrap();
        c.at = d.roads.at(i as u32, road.long / 2.).0;
        for _ in 0..60 { d.m.step(TICK, Input::default(), &c, &[]).unwrap(); }
        d.m.driving(0, &[i as u32]).unwrap();
        for _ in 0..60 { d.m.step(TICK, Input::default(), &c, &[]).unwrap(); }
        assert_eq!(d.percent() > 0., !driving, "road {i}, {}%", d.percent());
    }
}

/// Real flight and landing. Taking money out for the
/// save and showing a film token must neither lose nor double the earnings.
#[test] fn only_driving_income_wins_306() {
    let Some(mut d) = begin(306) else { return };
    d.stunts.tell(crate::stunts::TOKEN, crate::progress::WORTH);
    for _ in 0..240 { d.step(Input::default()); }
    assert_eq!((d.percent(), d.m.now().unwrap().left), (0., None));
    let mut total = 0;
    for _ in 0..5 {
        d.car.pos[1] += 1.5;
        d.car.vel = add([0., 6., 0.], d.car.z, 30.);
        for _ in 0..(3. / STEP) as usize {
            d.step(Input::default());
            total += d.stunts.paid();
            if !d.m.ends.is_empty() { break; }
        }
        if total < 100 { assert!(d.m.ends.is_empty()); } else { break; }
    }
    println!("306: {total} earned, {:?}", d.m.ends);
    assert!(total >= 100);
    assert!(matches!(&d.m.ends[..], [(306, End::Won(_))]));
}

/// 402: 800 m in 45 s without a crash
#[test] fn dare_402_is_won_by_driving() { let Some(mut d) = begin(402) else { return }; assert_eq!((d.m.now().unwrap().text, &d.m.now().unwrap().numbers[..]), (183886, &[800., 45.][..])); let (far, t) = d.along(30., 90.); println!("402: {far:.1} m in {t:.2} s"); assert_eq!(d.m.ends, [(402, End::Won(1000))]); assert!((800. ..806.).contains(&far), "{far}"); d.step(Input::default()); assert!(d.m.now().is_none(), "it is over"); }
#[test] fn dare_402_is_lost_by_dawdling() { let Some(mut d) = begin(402) else { return }; let (far, t) = d.along(8., 90.); println!("402 slowly: {far:.1} m in {t:.2} s"); assert_eq!(d.m.ends, [(402, End::Lost)]); assert!(far < 800. && (45. ..46.).contains(&t), "{far} {t}"); assert!(d.m.now().unwrap().percent < 1., "the first one begins again by itself"); }
#[test] fn a_wall_takes_the_metres_away() {
    let Some(mut d) = begin(402) else { return }; let (mut best, mut hardest) = (0f64, 0f64); for _ in 0..(20. / STEP) as u32 { let before = d.percent(); let hit = d.step(Input { gas: 1., ..Default::default() }).iter().fold(0f64, |m, b| m.max(b.force)); best = best.max(before); hardest = hardest.max(hit); if hit >= 4000. { for _ in 0..30 { d.step(Input::default()); } println!("{before:.1} % before a wall of {hit:.0} N s, {:.1} % after", d.percent()); assert!(before > 3. && d.percent() < 1.); return; } } panic!("no wall in 20 s: {best} % {hardest}");
}
/// A blow on the car, the limit of 402 is 4000
#[test] fn only_hard_blows_count() {
    let Some(mut d) = begin(402) else { return }; d.along(25., 6.); let c = Car::of(&d.car, 0., None, None); let before = d.percent(); let mut hit = |force, car| { let b = Blow { car, force, up: 0., along: -1., side: "Front", towed: false }; d.m.step(STEP, Input::default(), &c, &[b]).unwrap(); for _ in 0..60 { d.m.step(STEP, Input::default(), &c, &[]).unwrap(); } d.m.now().unwrap().percent };
    assert!(before > 5.); assert!(hit(3900., Some((7, 17))) >= before); assert!(hit(4100., Some((7, 17))) < 1.);
}
#[test] fn standing_wins_nothing() { let Some(mut d) = begin(402) else { return }; for _ in 0..(50. / STEP) as u32 { d.step(Input::default()); } assert!(d.m.ends.is_empty()); assert_eq!((d.percent(), d.m.now().unwrap().left), (0., None)); d.m.stop().unwrap(); assert_eq!(d.m.ends, [(402, End::Left)]); assert!(d.m.now().is_none()); }
/// 301: a jump of 30 m. The car is thrown, the rest is its own flight
#[test] fn dare_301_wants_the_whole_jump() {
    for (fast, won) in [(14., false), (40., true)] { let Some(mut d) = begin(301) else { return }; d.car.pos[1] += 1.5; d.car.vel = add([0., 6., 0.], d.car.z, fast); let from = d.car.pos; let mut far = 0.; for _ in 0..(6. / STEP) as u32 { d.step(Input::default()); if d.car.down == 0 { far = len(sub(d.car.pos, from)); } if !d.m.ends.is_empty() { break; } } println!("{fast} m/s: {far:.1} m {:?}", d.m.ends); assert_eq!(d.m.ends == [(301, End::Won(1000))], won); assert_eq!(far >= 30., won); }
}
#[test] fn what_is_not_built_says_so() {
    let Some(mut d) = begin(402) else { return }; let list = d.m.dares().unwrap(); assert_eq!(list.len(), 80); let open: Vec<u32> = list.iter().filter(|d| d.lacks.is_empty()).map(|d| d.id).collect(); println!("{} of 80 dares: {open:?}", open.len());
    for d in list.iter().filter(|d| !d.lacks.is_empty()) { println!("{}: {:?}", d.id, d.lacks); }
    assert_eq!(open.len(), 79); assert!(open.contains(&402) && !open.contains(&407));
    let c = Car::of(&d.car, 0., None, None); assert!(d.m.dare(407, 62, &c).unwrap_err().contains("is not built")); assert!(d.m.dare(9999, 62, &c).is_err()); assert!(d.m.step(f64::NAN, Input::default(), &c, &[]).is_err());
    let e = d.m.vm.run(b"Spawn.CreateNothing()", "test").unwrap_err(); assert!(e.contains("nil value") || e.contains("not built in ReDSF"), "{e}"); let e = d.m.vm.run(b"Chase.Start(1)", "test").unwrap_err(); assert!(e.contains("not built in ReDSF"), "{e}"); assert!(!d.m.missing().unwrap().is_empty());
}
/// 409: a drift of 50 m. Only what the scripts do with the metres: no drift so long is driven here
#[test] fn dare_409_wants_the_whole_drift() {
    for (metres, won) in [(45, false), (55, true)] { let Some(mut d) = begin(409) else { return }; let mut c = Car::of(&d.car, 0., None, None); c.speed = 20.; for m in 0..metres * 12 { c.drift = Some(m as f64 / 12.); d.m.step(TICK, Input::default(), &c, &[]).unwrap(); } c.drift = None; for _ in 0..120 { d.m.step(TICK, Input::default(), &c, &[]).unwrap(); } println!("{metres} m: {:?}", d.m.ends); assert_eq!(d.m.ends.first().map(|e| e.0), won.then_some(409)); }
}

/// The route of the challenge "Speed": the game's own style makes the gate, its number and the signs on the map, one gate after another
#[test] fn the_gates_of_a_route_come_one_after_another() {
    use markers::{Kind, Sign}; let Some(mut d) = begin(402) else { return }; d.m.stop().unwrap(); let mut c = Car::of(&d.car, 0., None, None); let gates = d.m.course(62, &c, "scriptschallenges", "SpeedRoute", false).unwrap(); println!("{} gates", gates.len()); assert!(gates.len() > 10);
    let find = |m: &Missions, k: Kind| -> Vec<Sign> { m.signs.list().filter(|s| s.kind == k && s.visible).cloned().collect() };
    for (i, (at, heading)) in gates.iter().enumerate() {
        let (s, k) = heading.sin_cos(); let along = |far: f64, side: f64| [at[0] + s * far + k * side, at[1], at[2] + k * far - s * side]; let mut go = |p: V3| { c.at = p; d.m.step(TICK, Input::default(), &c, &[]).unwrap(); d.m.gates().unwrap() };
        assert_eq!(go(along(-10., 0.)), i); assert_eq!(go(along(-10., 200.)), i); assert_eq!(go(along(10., 200.)), i, "past it, far to the side"); assert_eq!(go(along(-10., 200.)), i); assert_eq!(go(along(-10., 0.)), i); let last = i + 1 == gates.len();
        let w = find(&d.m, Kind::World); let gate = w.iter().find(|s| !s.facing).unwrap(); let wide = [56, 57, 58, 59, 60, 259, 247, 261, 250]; let end = [61, 62, 63, 64, 65, 260, 249, 262, 248]; assert!(if last { &end } else { &wide }.contains(&gate.gadget), "{i}: {}", gate.gadget); assert!(len(sub(gate.at, *at)) < 0.01 && (gate.heading - heading).abs() < 1e-3); assert_eq!((gate.fade, gate.moves[0]), ([120., 0., 1.], (markers::Move::Fade, 0.5)));
        let n = find(&d.m, Kind::Checkpoint); assert_eq!((n.len(), n[0].number), (1, [i as u32 + 1, gates.len() as u32])); let mut map = find(&d.m, Kind::Minimap); map.retain(|s| s.gadget != 288  /* the sign of the dare */); assert_eq!(map.len(), if last { 1 } else { 2 }, "{i} {map:?}"); assert!(map.iter().any(|s| s.gadget == if last { 111 } else { 73 }));
        { let mut c2 = c; c2.at = along(10., 0.); d.m.step(TICK, Input::default(), &c2, &[]).unwrap(); } assert_eq!(d.m.gates(), Some(i + 1)); c.at = along(10., 0.);
    }
    assert!(d.m.signs.list().all(|s| !s.visible || s.gadget == 288)); assert!(d.m.course(62, &c, "scriptschallenges", "NoRoute", false).is_err());
}
/// Up into Shift and down into another car with the boost on; then won twice and lost: the second time the scripts ask whether to try again and give up after a while
#[test] fn a_dare_lives_through_shift_and_comes_back() {
    let Some(mut d) = begin(402) else { return }; let mut c = Car::of(&d.car, 0., None, None); let on = Input { boost: true, ram: true, gas: 1., ..Default::default() };
    let go = |m: &mut Missions, c: &mut Car, speed: f64, seconds: f64| { c.speed = speed; for _ in 0..(seconds / TICK) as u32 { c.at[2] += speed * TICK; m.step(TICK, on, c, &[]).unwrap(); if !m.ends.is_empty() { break; } } m.ends.drain(..).collect::<Vec<_>>() };
    assert_eq!(go(&mut d.m, &mut c, 20., 5.), []); let was = d.m.now().unwrap().percent; d.m.rise().unwrap(); assert_eq!(go(&mut d.m, &mut c, 20., 3.), []); println!("{was} % -> in Shift {:?}", d.m.now()); assert!(was > 10. && d.m.now().unwrap().percent < 1., "no metres from above");
    d.m.take(17, &c).unwrap(); assert_eq!(go(&mut d.m, &mut c, 30., 40.), [(402, End::Won(1000))]); assert_eq!(go(&mut d.m, &mut c, 0., 15.), []); assert!(d.m.now().is_none());
    d.m.dare(402, 17, &c).unwrap(); assert_eq!(go(&mut d.m, &mut c, 30., 40.), [(402, End::Won(0))], "paid once"); d.m.dare(402, 17, &c).unwrap(); assert_eq!(go(&mut d.m, &mut c, 5., 60.), [(402, End::Lost)]); assert!(!d.m.now().unwrap().counts); let after = go(&mut d.m, &mut c, 5., 15.); println!("after: {after:?} {:?}", d.m.now()); assert_eq!(after, [(402, End::Left)]); assert!(d.m.now().is_none());
}
/// 102: 60 miles an hour for 20 s. In km/h the scripts round that down to 95, 59.03 miles, and count whole miles: 26.5 m/s are 59, 27 are 60
#[test] fn dare_102_counts_in_miles() { for (speed, won) in [(26.5, false), (27., true)] { let Some(mut d) = begin(102) else { return }; let mut c = Car::of(&d.car, 0., None, None); c.speed = speed; for _ in 0..25 * 120 { c.at[2] += speed * TICK; d.m.step(TICK, Input::default(), &c, &[]).unwrap(); } println!("{speed} m/s: {:?} {:?}", d.m.ends, d.m.now()); assert_eq!(!d.m.ends.is_empty(), won); } assert_eq!([false, true].map(|miles| start(102, miles).unwrap().m.now().unwrap().numbers[0]), [95., 60.]); }
/// The column of light of an open race (style "Hotspot"): the near model within 400 m, the far one beyond, and the next place as the car comes within 20 m from any side
#[test] fn a_column_of_light_leads_from_place_to_place() {
    use markers::{Kind, Sign}; let Some(mut d) = begin(402) else { return }; d.m.stop().unwrap(); let mut c = Car::of(&d.car, 0., None, None); let gates = d.m.course(62, &c, "scriptschallenges", "SpeedRoute", true).unwrap(); let first = gates[0].0;
    let mut stand = |m: &mut Missions, x: f64| { c.at = [first[0] + x, first[1], first[2]]; c.speed = 0.; for _ in 0..30 { m.step(1. / 60., Input::default(), &c, &[]).unwrap(); } m.gates() };
    let seen = |m: &Missions| { let mut l: Vec<i32> = m.signs.list().filter(|s| s.visible && s.kind == Kind::World).map(|s| s.gadget).collect(); l.sort(); l }; let place = |s: &Sign| [s.at[0], s.at[2]];
    assert_eq!(stand(&mut d.m, 500.), Some(0)); assert_eq!(seen(&d.m), [173]); assert_eq!(stand(&mut d.m, 300.), Some(0)); assert_eq!(seen(&d.m), [8]);
    assert!(d.m.signs.map().iter().any(|q| q.0 == 15 && len(sub(q.1, first)) < 0.1), "not on the map"); let s = d.m.signs.list().find(|s| s.gadget == 8).unwrap(); assert!((place(s)[0] - first[0]).abs() < 0.01 && s.facing);
    assert_eq!(stand(&mut d.m, 21.), Some(0)); assert_eq!(stand(&mut d.m, 19.), Some(1)); assert!(d.m.signs.list().filter(|s| s.gadget == 8 || s.gadget == 173).all(|s| (place(s)[0] - gates[1].0[0]).abs() < 0.01), "the next one");
}

/// Five cars of his own once each under a trailer; the same one twice counts once. And with a clock: ten of them within a minute
#[test] fn trailers_count_every_car_once() {
    use crate::stunts::Feat;
    let Some(mut d) = begin(411) else { return }; let c = Car::of(&d.car, 0., None, None);
    for (dare, n) in [(411, 5), (417, 10)] {
        d.m.take(62, &c).unwrap(); d.m.dare(dare, 62, &c).unwrap(); hold(&mut d.m, &c, Input::default(), 60);
        for k in 0..n { if k > 0 { d.m.rise().unwrap(); hold(&mut d.m, &c, Input::default(), 30); d.m.switch(62, &c, Some(1000 + k), Some(2000 + k)).unwrap(); }
            for lead in [7, 8] { assert!(d.m.ends.is_empty(), "{dare} after {k}"); d.m.feats(&c, &[Feat::Under { lead }], |_| None, |_| Some(286)).unwrap(); hold(&mut d.m, &c, Input::default(), 20); d.m.feats(&c, &[Feat::Out], |_| None, |_| None).unwrap(); if k + 1 == n { break; } hold(&mut d.m, &c, Input::default(), 20); } }
        hold(&mut d.m, &c, Input::default(), 60); assert!(matches!(&d.m.ends[..], [(_, End::Won(_))]), "{dare}: {:?}", d.m.now());
    }
}
/// A tow truck at 85 mph counts only with a car behind it; the Haulier at 90 for half a minute only with its trailer
#[test] fn towing_needs_something_behind() {
    let Some(mut d) = begin(205) else { return }; let mut c = Car::of(&d.car, 0., None, None); c.speed = 45.;
    d.m.rise().unwrap(); d.m.take(287, &c).unwrap(); d.m.tow(None).unwrap(); hold(&mut d.m, &c, Input::default(), 240); assert!(d.m.ends.is_empty(), "alone"); c.speed = 20.; d.m.tow(Some((9, 272, false))).unwrap(); hold(&mut d.m, &c, Input::default(), 60); assert!(d.m.ends.is_empty(), "slow"); d.m.tow(None).unwrap(); c.speed = 45.; hold(&mut d.m, &c, Input::default(), 60); assert!(d.m.ends.is_empty(), "let go"); d.m.tow(Some((9, 272, false))).unwrap(); hold(&mut d.m, &c, Input::default(), 60); assert!(matches!(&d.m.ends[..], [(205, End::Won(_))]), "{:?}", d.m.now());
    for (model, behind, win) in [(286, None, false), (62, Some((9, 272, false)), false), (286, Some((11, 123, true)), true)] { d.m.take(62, &c).unwrap(); d.m.dare(118, 62, &c).unwrap(); d.m.rise().unwrap(); hold(&mut d.m, &c, Input::default(), 30); d.m.take(model, &c).unwrap(); d.m.tow(behind).unwrap(); c.speed = 45.; hold(&mut d.m, &c, Input::default(), 33 * 120); assert_eq!(matches!(&d.m.ends[..], [(118, End::Won(_))]), win, "{model} {behind:?}: {:?}", d.m.now()); }
}

/// What he tows counts for the blows as his own car does (daregoals.lua:904)
#[test] fn a_blow_on_the_trailer_counts() {
    let Some(mut d) = begin(315) else { return }; let c = Car::of(&d.car, 0., None, None); let blow = |id, towed| Blow { car: Some((id, 62)), force: 1500., up: 0., along: 0., side: "Side", towed }; hold(&mut d.m, &c, Input::default(), 60);
    let hit = |d: &mut Drive, id, towed| { d.m.step(TICK, Input::default(), &c, &[blow(id, towed)]).unwrap(); hold(&mut d.m, &c, Input::default(), 3); d.m.now().map_or(-1., |n| n.percent) };
    assert_eq!(hit(&mut d, 1, true), 0., "nothing hangs on the car"); let one = hit(&mut d, 2, false); assert!(one > 0.);
    d.m.rise().unwrap(); d.m.take(286, &c).unwrap(); d.m.tow(Some((11, 123, true))).unwrap(); hold(&mut d.m, &c, Input::default(), 30); let was = d.m.now().unwrap().percent; let now = hit(&mut d, 3, true); assert!(now > was, "{was} {now}"); assert_eq!(hit(&mut d, 3, true), now, "the same car twice");
}
/// Cars a dare asks for are marked from as near as in the game, trailers get their four arrows, and both go with the dare
#[test] fn marked_cars_and_trailers() {
    use crate::{traffic::{Other, Size}, trailer::Rig}; let size = Size { lo: [-1.2, 0., -6.], hi: [1.2, 4., 6.], front: 4., rear: -4., wheel: 0.5, mass: 9000. };
    let Some(mut d) = begin(411) else { return }; let c = Car::of(&d.car, 0., None, None); hold(&mut d.m, &c, Input::default(), 10);
    let cars: Vec<Other> = [(1, 90.), (2, 120.), (3, 160.), (4, 310.)].map(|(id, z)| Other::stands(id, [0., 2., z], 1., 0., size)).into(); let kind = |_: &Other| Some((123, Some(Rig { up: 0.6, ..Default::default() })));
    let all = d.m.marked.world(&cars, kind, [0.; 3], [0., 0., 1.]); let of = |id: i32| all.iter().filter(|s| s.gadget == id).collect::<Vec<_>>(); let (signs, arrows) = (of(174), of(78)); assert_eq!((signs.len(), arrows.len(), all.len()), (1, 8, 9));
    assert_eq!((signs[0].at, signs[0].colour.map(|c| c as f32)), ([0., 7., 90.], [1., 0.8, 0., 1.])); assert!(arrows.iter().all(|a| (1.39..1.66).contains(&a.at[0].abs()) && (a.at[1] - 2.1).abs() < 1e-6 && (len(a.axes[0]) - 0.3).abs() < 1e-6), "{arrows:?}");
    // they point to the sides of the trailer, two of them to each
    assert!(arrows.iter().all(|a| a.axes[2][0].abs() > 0.299)); assert_eq!(arrows.iter().filter(|a| a.axes[2][0] > 0.).count(), 4);
    assert_eq!(d.m.marked.map(&cars, |_| Some(123), [0.; 3]).iter().map(|m| m.0).collect::<Vec<_>>(), [4; 3]); assert!(d.m.marked.world(&cars, |_| Some((62, None)), [0.; 3], [0., 0., 1.]).is_empty());
    d.m.stop().unwrap(); hold(&mut d.m, &c, Input::default(), 2); assert!(d.m.marked.nothing(), "{:?}", d.m.marked);
    // who drives a tractor himself sees none (goals.lua, checkForTrailer)
    d.m.take(286, &c).unwrap(); d.m.tow(Some((2, 123, true))).unwrap(); d.m.dare(411, 286, &c).unwrap(); hold(&mut d.m, &c, Input::default(), 10); let n = d.m.marked.world(&cars, |_| Some((123, None)), [0., 0., 40.], [0., 0., 1.]).iter().filter(|s| s.gadget == 78).count(); assert_eq!(n, 0);
}
/// Seconds in the same place, until something ends or the time is over
fn wait(d: &mut Drive, c: &Car, seconds: f64, until: impl Fn(&Missions) -> bool) -> f64 { let mut t = 0.; while t < seconds && !until(&d.m) { d.m.step(TICK, Input::default(), c, &[]).unwrap(); t += TICK; } t }
/// Loses 402: a few metres so that its clock begins, then nothing
fn lose(d: &mut Drive) -> Car { let mut c = Car::of(&d.car, 0., None, None); c.speed = 10.; for _ in 0..120 { let a = c.heading; c.at = add(c.at, [a.sin(), 0., a.cos()], 10. * TICK); d.m.step(TICK, Input::default(), &c, &[]).unwrap(); } assert!(d.m.now().unwrap().left.is_some(), "no clock"); c.speed = 1.; while d.m.ends.is_empty() { let a = c.heading; c.at = add(c.at, [a.sin(), 0., a.cos()], 1. * TICK); d.m.step(TICK, Input::default(), &c, &[]).unwrap(); } assert_eq!(std::mem::take(&mut d.m.ends), [(402, End::Lost)]); c }
#[test] fn a_lost_dare_asks_and_the_key_begins_it_again() {
    let Some(mut d) = begin(402) else { return }; d.m.has_won().unwrap(); let c = lose(&mut d); let n = d.m.now().unwrap().clone(); assert!(n.again && !n.counts, "{n:?}");
    assert!(d.m.again().unwrap()); let n = d.m.now().unwrap(); assert!(n.counts && !n.again && n.percent == 0. && n.left.is_none() && n.text > 0, "{n:?}"); assert!(d.m.ends.is_empty()); assert!(!d.m.again().unwrap(), "asked once");
    wait(&mut d, &c, 12., |_| false); assert!(d.m.now().is_some_and(|n| n.counts), "the old question ended the new try");
}
/// What a dare needs is written in the middle and behind HINT while the player lacks it ("Prompt upgrade", daregoals.lua)
#[test] fn the_scripts_say_what_is_missing() {
    let Some(mut d) = begin(402) else { return }; let c = Car::of(&d.car, 0., None, None); let all = d.m.dares().unwrap(); let mut seen = std::collections::BTreeSet::new();
    let mut told = |poor: bool, n: &mut usize| for e in all.iter().filter(|e| e.lacks.is_empty()) {
        if poor { d.m.owns(false, 0, false).unwrap(); } else { d.m.owns(true, 3, true).unwrap(); } d.m.dare(e.id, 62, &c).unwrap(); d.m.step(TICK, Input::default(), &c, &[]).unwrap(); let now = d.m.now().unwrap().clone();
        if let Some(t) = now.prompt { println!("{} {t} {:?} {:?}", e.id, now.hint, e.hint); *n += 1; if poor { seen.insert(t); } else { assert!(![248621, 246537, 247187].contains(&t), "{} asks for what he has", e.id); } } else { assert!(!poor || ![403, 405, 412].contains(&e.id), "{} says nothing", e.id); } };
    let (mut poor, mut rich) = (0, 0); told(true, &mut poor); told(false, &mut rich); println!("{poor} {rich} {seen:?}"); assert!(poor > rich && rich > 0); for t in [248621, 246537, 246534, 246532] { assert!(seen.contains(&t), "{t}"); }
}
/// Every dare has a camera for its preview: near its place, and it looks somewhere
#[test] fn previews_look_at_something() {
    let Some(mut d) = begin(402) else { return }; let all = d.m.dares().unwrap(); let own = all.iter().filter(|e| e.wide != 1.3).count(); println!("{own} of {}", all.len()); assert!(own >= all.len() - 3);
    let far = |e: &Dare| len(add(e.from, e.at, -1.)); for e in &all { if far(e) > 150. { println!("{} {:.0} m", e.id, far(e)); } assert!(far(e) < 1000. && len(add(e.look, e.from, -1.)) > 1. && (0.3..2.2).contains(&e.wide), "{} {} {}", e.id, far(e), e.wide); } assert!(all.iter().filter(|e| far(e) < 150.).count() > all.len() / 2);
}
#[test] fn without_an_answer_it_is_given_up() {
    let Some(mut d) = begin(402) else { return }; d.m.has_won().unwrap(); let c = lose(&mut d); let t = wait(&mut d, &c, 30., |m| m.now().is_none()); println!("asked for {t:.2} s"); assert!(t < 30. && t > 4., "{t}"); assert_eq!(std::mem::take(&mut d.m.ends), [(402, End::Left)]); assert!(!d.m.again().unwrap());
    // stopped in the middle of the question: nothing of it is left
    d.m.dare(402, 62, &c).unwrap(); d.m.has_won().unwrap(); lose(&mut d); d.m.stop().unwrap(); assert!(d.m.now().is_none() && !d.m.again().unwrap());
}
#[test] fn before_the_first_win_it_begins_again_by_itself() { let Some(mut d) = begin(402) else { return }; lose(&mut d); let n = d.m.now().unwrap(); assert!(n.counts && !n.again, "{n:?}"); }
#[test] fn the_end_stands_five_seconds_and_leaves_the_next_dare_alone() {
    let Some(mut d) = begin(402) else { return }; let mut c = Car::of(&d.car, 0., None, None); let go = |d: &mut Drive, c: &mut Car| { c.speed = 30.; let mut t = 0.; while d.m.ends.is_empty() && t < 60. { let a = c.heading; c.at = add(c.at, [a.sin(), 0., a.cos()], 30. * TICK); d.m.step(TICK, Input::default(), c, &[]).unwrap(); t += TICK; } assert!(matches!(std::mem::take(&mut d.m.ends)[..], [(402, End::Won(_))])); };
    assert!(!d.m.screen); go(&mut d, &mut c); assert!(d.m.screen && d.m.now().is_none()); let t = wait(&mut d, &c, 20., |m| !m.screen); assert!((t - 5.).abs() < 0.1, "{t}");
    d.m.dare(402, 62, &c).unwrap(); go(&mut d, &mut c); wait(&mut d, &c, 2., |_| false); assert!(d.m.screen); d.m.dare(402, 62, &c).unwrap(); assert!(!d.m.screen); wait(&mut d, &c, 6., |_| false); let n = d.m.now().unwrap(); assert!(n.counts && n.text > 0, "the old screen took the panel away: {n:?}");
}

/// The courses of split screen: every route of both races can be read, with one gate across the road for each checkpoint
#[test]
fn the_courses_of_split_screen() {
    use markers::Kind;
    let Some(mut d) = begin(402) else { return };
    d.m.stop().unwrap();
    let c = Car::of(&d.car, 0., None, None);
    for kind in [crate::race::Kind::Pure, crate::race::Kind::Sprint] {
        for n in 1..=kind.most() {
            let [file, name, start] = kind.names(n);
            let (gates, signs, (at, _)) = d.m.race_course(62, &c, "scriptssplitscreen", [&file, &name, &start]).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(gates.len() > 3 && gates.len() == signs.len(), "{name}");
            assert!(len(sub(at, gates[0].at)) < 700., "{name}: the start is far from the first gate");
            for (i, (g, s)) in gates.iter().zip(&signs).enumerate() {
                let world: Vec<_> = s.list().filter(|s| s.kind == Kind::World && s.visible).collect();
                assert!(!world.is_empty() && world.iter().all(|s| len(sub(s.at, g.at)) < 1.), "{name}, gate {i}");
                let map = s.map();
                assert!(map.iter().any(|m| [73, 111].contains(&m.0) && len(sub(m.1, g.at)) < 1.), "{name}, gate {i}: not on the map: {map:?}");
                // the widest, 82 m, is the average width of the road on course 4
                assert!((6. ..100.).contains(&g.wide), "{name}, gate {i}: {} m wide", g.wide);
            }
        }
    }
}
/// Online all 9 and 25 courses are driven, from a package of their own (online/race.rs)
#[test]
fn the_courses_of_online() {
    let Some(mut d) = begin(402) else { return };
    d.m.stop().unwrap();
    let c = Car::of(&d.car, 0., None, None);
    for kind in [crate::race::Kind::Pure, crate::race::Kind::Sprint] {
        for n in crate::online::race::courses(kind) {
            let [file, name, start] = kind.names(n);
            let (gates, signs, (at, _)) = d.m.race_course(62, &c, "scriptscompetitive", [&file, &name, &start]).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!((4..=200).contains(&gates.len()) && gates.len() == signs.len(), "{name}");
            assert!(len(sub(at, gates[0].at)) < 700., "{name}: the start is far from the first gate");
            println!("{name}: {} gates", gates.len());
        }
    }
}
