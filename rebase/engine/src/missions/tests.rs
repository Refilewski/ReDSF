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
    fn step(&mut self, input: Input) -> Vec<Blow> { self.car.step(&*self.world, input); self.stunts.step(&self.car, &[], false, STEP); let [drift, jump] = self.stunts.running(self.car.pos); let blows = Blow::walls(&self.car); self.m.step(STEP, input, &Car::of(&self.car, 0., drift, jump), &blows).unwrap(); blows }
    /// Along the streets, at most so fast (m/s), until the dare ends or the time is over. Returns the metres driven and the seconds
    fn along(&mut self, fast: f64, seconds: f64) -> (f64, f64) {
        let mut p = Pilot::new(0., "dare"); p.limit = Some(fast); let empty = Traffic::new(vec![], vec![], 0); let (mut far, mut t, mut input, mut beat) = (0., 0., Input::default(), 0);
        while t < seconds && self.m.ends.is_empty() { if beat % 12 == 0 { input = p.drive(&self.roads, &*self.world, &self.car, &empty, &[]); } beat += 1; let was = self.car.pos; self.step(input); far += len(sub(self.car.pos, was)); t += STEP; } (far, t)
    }
    fn percent(&self) -> f64 { self.m.now().unwrap().percent }
}

/// 402: 800 m in 45 s without a crash
#[test] fn dare_402_is_won_by_driving() { let Some(mut d) = begin(402) else { return }; assert_eq!((d.m.now().unwrap().text, &d.m.now().unwrap().numbers[..]), (183886, &[800., 45.][..])); let (far, t) = d.along(30., 90.); println!("402: {far:.1} m in {t:.2} s"); assert_eq!(d.m.ends, [(402, End::Won(1000))]); assert!((800. ..806.).contains(&far), "{far}"); d.step(Input::default()); assert!(d.m.now().is_none(), "it is over"); }
#[test] fn dare_402_is_lost_by_dawdling() { let Some(mut d) = begin(402) else { return }; let (far, t) = d.along(8., 90.); println!("402 slowly: {far:.1} m in {t:.2} s"); assert_eq!(d.m.ends, [(402, End::Lost)]); assert!(far < 800. && (45. ..46.).contains(&t), "{far} {t}"); assert!(d.m.now().unwrap().percent < 1., "the first one begins again by itself"); }
#[test] fn a_wall_takes_the_metres_away() {
    let Some(mut d) = begin(402) else { return }; let (mut best, mut hardest) = (0f64, 0f64); for _ in 0..(20. / STEP) as u32 { let before = d.percent(); let hit = d.step(Input { gas: 1., ..Default::default() }).iter().fold(0f64, |m, b| m.max(b.force)); best = best.max(before); hardest = hardest.max(hit); if hit >= 4000. { for _ in 0..30 { d.step(Input::default()); } println!("{before:.1} % before a wall of {hit:.0} N s, {:.1} % after", d.percent()); assert!(before > 3. && d.percent() < 1.); return; } } panic!("no wall in 20 s: {best} % {hardest}");
}
/// A blow on the car, the limit of 402 is 4000
#[test] fn only_hard_blows_count() {
    let Some(mut d) = begin(402) else { return }; d.along(25., 6.); let c = Car::of(&d.car, 0., None, None); let before = d.percent(); let mut hit = |force, car| { let b = Blow { car, force, up: 0., along: -1., side: "Front" }; d.m.step(STEP, Input::default(), &c, &[b]).unwrap(); for _ in 0..60 { d.m.step(STEP, Input::default(), &c, &[]).unwrap(); } d.m.now().unwrap().percent };
    assert!(before > 5.); assert!(hit(3900., Some((7, 17))) >= before); assert!(hit(4100., Some((7, 17))) < 1.);
}
#[test] fn standing_wins_nothing() { let Some(mut d) = begin(402) else { return }; for _ in 0..(50. / STEP) as u32 { d.step(Input::default()); } assert!(d.m.ends.is_empty()); assert_eq!((d.percent(), d.m.now().unwrap().left), (0., None)); d.m.stop().unwrap(); assert_eq!(d.m.ends, [(402, End::Left)]); assert!(d.m.now().is_none()); }
/// 301: a jump of 30 m. The car is thrown, the rest is its own flight
#[test] fn dare_301_wants_the_whole_jump() {
    for (fast, won) in [(14., false), (40., true)] { let Some(mut d) = begin(301) else { return }; d.car.pos[1] += 1.5; d.car.vel = add([0., 6., 0.], d.car.z, fast); let from = d.car.pos; let mut far = 0.; for _ in 0..(6. / STEP) as u32 { d.step(Input::default()); if d.car.down == 0 { far = len(sub(d.car.pos, from)); } if !d.m.ends.is_empty() { break; } } println!("{fast} m/s: {far:.1} m {:?}", d.m.ends); assert_eq!(d.m.ends == [(301, End::Won(1000))], won); assert_eq!(far >= 30., won); }
}
#[test] fn what_is_not_built_says_so() {
    let Some(mut d) = begin(402) else { return }; let list = d.m.dares().unwrap(); assert_eq!(list.len(), 80); let open: Vec<u32> = list.iter().filter(|d| d.lacks.is_empty()).map(|d| d.id).collect(); println!("{} of 80 dares: {open:?}", open.len()); assert!(open.contains(&402) && !open.contains(&401));
    let c = Car::of(&d.car, 0., None, None); assert!(d.m.dare(401, 62, &c).unwrap_err().contains("is not built")); assert!(d.m.dare(9999, 62, &c).is_err()); assert!(d.m.step(f64::NAN, Input::default(), &c, &[]).is_err());
    let e = d.m.vm.run(b"Spawn.CreateNothing()", "test").unwrap_err(); assert!(e.contains("nil value") || e.contains("not built in ReDSF"), "{e}"); let e = d.m.vm.run(b"Chase.Start(1)", "test").unwrap_err(); assert!(e.contains("not built in ReDSF"), "{e}"); assert!(!d.m.missing().unwrap().is_empty());
}
/// 409: a drift of 50 m. Only what the scripts do with the metres: no drift so long is driven here
#[test] fn dare_409_wants_the_whole_drift() {
    for (metres, won) in [(45, false), (55, true)] { let Some(mut d) = begin(409) else { return }; let mut c = Car::of(&d.car, 0., None, None); c.speed = 20.; for m in 0..metres * 12 { c.drift = Some(m as f64 / 12.); d.m.step(TICK, Input::default(), &c, &[]).unwrap(); } c.drift = None; for _ in 0..120 { d.m.step(TICK, Input::default(), &c, &[]).unwrap(); } println!("{metres} m: {:?}", d.m.ends); assert_eq!(d.m.ends.first().map(|e| e.0), won.then_some(409)); }
}

/// The route of the challenge "Speed": the game's own style makes the gate, its number and the signs on the map, one gate after another
#[test] fn the_gates_of_a_route_come_one_after_another() {
    use markers::{Kind, Sign}; let Some(mut d) = begin(402) else { return }; d.m.stop().unwrap(); let mut c = Car::of(&d.car, 0., None, None); let gates = d.m.course(62, &c, "scriptschallenges", "SpeedRoute").unwrap(); println!("{} gates", gates.len()); assert!(gates.len() > 10);
    let find = |m: &Missions, k: Kind| -> Vec<Sign> { m.signs.list().filter(|s| s.kind == k && s.visible).cloned().collect() };
    for (i, (at, heading)) in gates.iter().enumerate() {
        let (s, k) = heading.sin_cos(); let along = |far: f64, side: f64| [at[0] + s * far + k * side, at[1], at[2] + k * far - s * side]; let mut go = |p: V3| { c.at = p; d.m.step(TICK, Input::default(), &c, &[]).unwrap(); d.m.gates().unwrap() };
        assert_eq!(go(along(-10., 0.)), i); assert_eq!(go(along(-10., 200.)), i); assert_eq!(go(along(10., 200.)), i, "past it, far to the side"); assert_eq!(go(along(-10., 200.)), i); assert_eq!(go(along(-10., 0.)), i); let last = i + 1 == gates.len();
        let w = find(&d.m, Kind::World); let gate = w.iter().find(|s| !s.facing).unwrap(); let wide = [56, 57, 58, 59, 60, 259, 247, 261, 250]; let end = [61, 62, 63, 64, 65, 260, 249, 262, 248]; assert!(if last { &end } else { &wide }.contains(&gate.gadget), "{i}: {}", gate.gadget); assert!(len(sub(gate.at, *at)) < 0.01 && (gate.heading - heading).abs() < 1e-3); assert_eq!((gate.fade, gate.moves[0]), ([120., 0., 1.], (markers::Move::Fade, 0.5)));
        let n = find(&d.m, Kind::Checkpoint); assert_eq!((n.len(), n[0].number), (1, [i as u32 + 1, gates.len() as u32])); let mut map = find(&d.m, Kind::Minimap); map.retain(|s| s.gadget != 288  /* the sign of the dare */); assert_eq!(map.len(), if last { 1 } else { 2 }, "{i} {map:?}"); assert!(map.iter().any(|s| s.gadget == if last { 111 } else { 73 }));
        { let mut c2 = c; c2.at = along(10., 0.); d.m.step(TICK, Input::default(), &c2, &[]).unwrap(); } assert_eq!(d.m.gates(), Some(i + 1)); c.at = along(10., 0.);
    }
    assert!(d.m.signs.list().all(|s| !s.visible || s.gadget == 288)); assert!(d.m.course(62, &c, "scriptschallenges", "NoRoute").is_err());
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
