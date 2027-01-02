//! Missions in the game: starts a dare, feeds the scripts with what happened in every step of the physics, shows its task, its gates and its result. What a mission is and decides: dsf::missions.
//! Only the dares whose every condition is built can be chosen. The panel, the question after a loss and the screen of the end are the game's (hud/dare.rs); without its page the task stands in a line under the map.
use super::*; use dsf::{hud::{dare::{Task, Won}, gates::{self, Gates}, Mark}, missions::{Blow, Car as At, Dare, End, Missions}};
use std::collections::HashMap;
mod events;
mod blue;
mod board; pub mod contest; pub mod survival; pub mod target; mod panels;
/// Farther in one step than any car goes: it was put somewhere else
const MOVED: f64 = 20.;
#[derive(Default)] pub struct Playing { /* the picture is the mission's, not the player's */ dressed: bool, city: Option<blue::City>, /* the pink barriers, for missions of the story */ walls: Option<dsf::hud::Walls>, /* the city carries things of a mission of the story */ furnished: bool, event: Option<events::Event>, pub(crate) missions: Option<Missions>, gates: Option<Gates>, icons: Vec<(i32, Image, f64)>, /* with the task in words */ pub dares: Vec<(Dare, String)>, texts: (usize, HashMap<u32, String>), /* blows with other cars in this step */ pub met: Vec<Blow>, smashed: Vec<u32>, transfer: Option<(u64, Option<u64>)>, /* the car the scripts know, was the player above, where the car was */ car: u32, above: bool, was: V3, through: usize, /* the second on the clock that was heard; the end of a dare is shown */ second: Option<i64>, ends: bool, /* for pictures of it: 1 the question, 2 the end */ pose: u8, /* the hardest blow so far, N s: for tests (play.rs, `blow`) */ pub hardest: f64 }
impl Playing {
    /// The discs of the scripts' own targets; Driver.exe lays them only within 500 m of the camera (0x52AD70)
    pub fn discs(&self, eye: V3) -> Vec<dsf::map::hotspot::Disc> { self.missions.iter().flat_map(|m| m.discs.iter().copied()).filter(|d| len(sub(d.at, eye)) < 500.).collect() }
    pub fn entering(&mut self, id: u64) { self.transfer = Some((id, None)); }
    pub fn departed(&mut self, id: u64) { if let Some(t) = &mut self.transfer { t.1 = Some(id); } }
    /// Props::car_from reports NOTHING for a piece or something already down.
    pub fn hit_prop(&mut self, which: u32) {
        if which != dsf::props::NOTHING && self.missions.is_some() { self.smashed.push(which); }
    }
}
/// The game's text with the numbers in its holes, in turn
fn filled(text: &str, numbers: &[f64]) -> String {
    let (mut out, mut rest, mut n) = (String::new(), text, numbers.iter());
    while let Some((at, hole)) = ["%s", "%d", "{#}", "{}"].iter().filter_map(|h| rest.find(h).map(|i| (i, h.len()))).min() { out += &rest[..at]; if let Some(v) = n.next() { out += &v.to_string(); } rest = &rest[at + hole..]; } out + rest
}
impl Playing { /// One of the game's texts, empty when it has none or the scripts were not read yet
    pub fn shows_end(&self) -> bool { self.missions.as_ref().is_some_and(|m| m.screen) || self.pose == 2 }
    pub fn word(&self, id: u32) -> String { self.texts.1.get(&id).cloned().unwrap_or_default() }
    /// The language of these texts
    pub fn speaks(&self) -> usize { self.texts.0 } }
impl Game {
    /// Reads the scripts when they are wanted first
    pub fn open_dares(&mut self) -> Res<()> {
        let game = data::need_game()?; let now = dsf::lang::now(); let busy = self.in_mission(); let p = &mut self.playing; let other = p.texts.0 != now && !busy; if other || p.texts.1.is_empty() { p.texts = (now, dsf::media::strings(&game, now)?); p.missions = None; }
        // the game counts in miles where its texts do, in English: 183840 is "Stay above ..."
        if p.missions.is_none() { let miles = p.texts.1.get(&183840).is_some_and(|t| t.to_lowercase().contains("mph")); let mut m = Missions::new(&game, self.world.clone(), miles)?;
            m.targets(&self.props)?;
            p.city = blue::City::read(&game, &mut m).map_err(|why| dsf::log::note(&format!("Activity signs unavailable: {why}"))).ok();
            p.missions = Some(m); p.dares.clear(); }
        if p.dares.is_empty() { let all = p.missions.as_mut().unwrap().dares()?; p.dares = all.into_iter().filter(|d| d.lacks.is_empty()).map(|d| { let t = p.texts.1.get(&d.text).map_or_else(|| format!("Dare {}", d.id), |t| filled(t, &d.numbers)); (d, t) }).collect(); }
        if p.gates.is_none() { let s = dsf::map::gates::read(&game)?; p.icons = [73, 111, 15, dsf::missions::marked::SPOT, 255, 256, 257, 3, 5].iter().map(|id| gates::icon(&s, *id).map(|(i, r)| (*id, i, r))).collect::<Res<_>>()?; p.gates = Some(Gates::new(s)?); } Ok(())
    }
    /// Puts the car to the dare's place and begins it
    pub fn start_dare(&mut self, id: u32) -> Res<()> {
        self.open_dares()?; self.stop_mission(); let d = self.playing.dares.iter().find(|d| d.0.id == id).ok_or_else(|| format!("Dare {id} cannot be played yet"))?.0.clone(); self.put(d.at, d.heading.to_degrees())?;
        let mut at = At::of(&self.car, self.damage.total, None, None);
        at.camera = self.camera;
        self.know();
        let m = self.playing.missions.as_mut().ok_or("no scripts")?;
        m.targets(&self.props)?;
        let got = &self.goals.got; m.owns(got.extras[2] > 0, got.bar[0], got.cars.contains(&298))?; if !self.goals.got.dares.is_empty() { m.has_won()?; }
        if let Some(k) = m.dare(id, self.id, &at)? { self.camera = if k == 3 && self.seat.is_none() { 1 } else { k }; }
        Ok(())
    }
    /// The gates of one of the game's routes, to look at. Puts the car so many metres before the first one, or the one with that number
    pub fn start_course(&mut self, name: &str, nth: usize, far: f64, open: bool) -> Res<()> {
        self.open_dares()?; self.stop_mission(); let (car, now) = (self.id, At::of(&self.car, self.damage.total, None, None)); let all = self.playing.missions.as_mut().ok_or("no scripts")?.course(car, &now, "scriptschallenges", name, open)?; let (at, h) = *all.get(nth).ok_or("this route has fewer gates")?;
        for (p, a) in &all[..nth] { let q = [a.sin(), 0., a.cos()]; for s in [-2., 2.] { let c = At { at: add(*p, q, s), heading: *a, speed: 0., ..now }; self.playing.missions.as_mut().unwrap().step(1. / 60., Input::default(), &c, &[])?; } }
        self.put(add(at, [h.sin(), 0., h.cos()], -far), h.to_degrees())?; self.know(); self.playing.through = nth; Ok(())
    }
    fn know(&mut self) { let p = &mut self.playing; (p.car, p.above, p.was, p.through) = (self.id, self.above.is_some(), self.car.pos, 0); p.transfer = None; p.met.clear(); self.traffic.shocks.clear(); p.smashed.clear(); self.stunts.earned(); }
    pub fn stop_mission(&mut self) { self.quit_event(); if let Some(m) = &mut self.playing.missions { if let Err(e) = m.stop() { self.broken(&e); } } }
    /// The key beside the question after a loss. false: nothing is asked
    pub fn try_again(&mut self) -> bool {
        if !self.asked() { return false; } let Some(m) = &mut self.playing.missions else { return false };
        match m.again() { Ok(true) => { self.play(dsf::sound::SELECT); self.stunts.earned(); } Ok(false) => {} Err(e) => self.broken(&e) } true
    }
    /// The scripts ask whether to try the dare again
    pub fn asked(&self) -> bool { self.playing.missions.as_ref().and_then(|m| m.now()).is_some_and(|n| n.again) }
    /// The scripts show the end of a won dare
    pub fn dare_ends(&self) -> bool { self.playing.shows_end() }
    /// The question after a loss (1) or the end (2) of the dare that runs, without playing it: for a picture
    pub fn pose_dare(&mut self, pose: u8) { if let (2, Some((d, _))) = (pose, self.playing.dares.iter().find(|d| Some(d.0.id) == self.dare_now())) { self.hud.won(Won { kind: d.kind.clone(), icon: d.icon.clone(), pays: d.pays }); } self.playing.pose = pose; }
    pub fn in_mission(&self) -> bool { self.in_event() || self.playing.missions.as_ref().is_some_and(|m| m.now().is_some() || m.gates().is_some()) }
    pub fn dare_now(&self) -> Option<u32> { self.playing.missions.as_ref().and_then(|m| m.now()).map(|n| n.id) }
    /// The scripts cannot go on after an error: they are read anew for the next dare
    fn broken(&mut self, e: &str) { dsf::log::note(&format!("The mission stopped: {e}")); self.toast = (format!("The mission stopped: {}", e.lines().next().unwrap_or("")), 8.); self.playing.missions = None; }
    /// For a picture: the car was put somewhere else, the dare goes on
    pub fn stays(&mut self) { self.playing.was = self.car.pos; }
    /// After every step of the physics
    pub fn mission(&mut self, mut input: Input) {
        input.ram = self.ram.busy();
        let feats = self.stunts.feats();
        let earned = self.stunts.earned(); let smashed = std::mem::take(&mut self.playing.smashed);
        let met = std::mem::take(&mut self.playing.met); if self.in_event() { self.event_step(input, met); return; } if !self.in_mission() && !self.dare_ends() { return; } let above = self.above.is_some(); let p = &mut self.playing; let Some(m) = &mut p.missions else { return };
        let [drift, jump] = if above { [None; 2] } else { self.stunts.running(self.car.pos) }; let mut at = At::of(&self.car, self.damage.total, drift, jump);
        at.camera = if self.fly.is_some() || self.view.is_some() || self.around.is_some() { usize::MAX } else if self.camera == 3 && self.seat.is_none() { 0 } else { self.camera };
        at.with_flow = self.roads.as_ref().is_none_or(|r| traffic::own_side(r, self.car.pos, self.car.z));
        let mut blows = Blow::walls(&self.car); blows.extend(met);
        for (id, at_, j) in std::mem::take(&mut self.traffic.shocks) { let c = &self.traffic.cars; if let (Some(t), Some(k)) = (c.iter().find(|c| c.tow.is_some_and(|t| t.lead == 0)), c.iter().find(|c| c.id == id).and_then(|c| self.kinds.get(c.model))) { blows.push(Blow::behind(t, id, k.0, at_, j)); } }
        let far = len(sub(self.car.pos, p.was)) > MOVED; p.was = self.car.pos;
        let done = (|| {
            if above {
                if !p.above { m.rise()?; }
            } else {
                if let Some((new, old)) = p.transfer.take() { m.switch(self.id, &at, old, Some(new))?; }
                else if p.above || p.car != self.id { m.take(self.id, &at)?; }
                else if far { return m.stop(); }
                m.traffic(&self.car, &self.traffic.cars, |i| self.kinds.get(i).map(|k| (k.0, k.1.hub_y)))?;
                m.driving(earned, &smashed)?;
                m.tow(self.traffic.towed(0).and_then(|c| Some((c.id, self.kinds.get(c.model)?.0, self.towing.rig.kind == dsf::trailer::TRACTOR))))?;
                m.feats(&at, &feats, |i| self.kinds.get(i).map(|k| k.0), |id| self.traffic.cars.iter().find(|c| c.id == id).and_then(|c| self.kinds.get(c.model)).map(|k| k.0))?;
            }
            (p.above, p.car) = (above, self.id);
            m.step(STEP, input, &at, &blows)
        })();
        if let Err(e) = done { return self.broken(&e); }
        let through = m.gates().unwrap_or(0); if through > p.through { if let Some(s) = &self.sound { s.ui(dsf::sound::CHECKPOINT); } } p.through = through;
        let n = m.now().filter(|n| n.counts); let limit = n.and_then(|n| n.limit).unwrap_or(40.); let second = n.and_then(|n| n.left).map(|l| l.ceil() as i64); let was = std::mem::replace(&mut p.second, second); let gone = std::mem::replace(&mut p.ends, m.screen) && !m.screen;
        let mut heard = vec![]; if gone { heard.push(dsf::sound::DARE[2]); } let hurry = |s: i64| s as f64 <= dsf::hud::dare::hurry(limit);
        if let Some(s) = second.filter(|s| was != Some(*s)) { heard.push(dsf::sound::CLOCK[hurry(s) as usize]); }
        if let Some(s) = &self.sound { for e in heard { s.ui(e); } }
        for (id, end) in std::mem::take(&mut m.ends) { let Some((dare, name)) = self.playing.dares.iter().find(|d| d.0.id == id).cloned() else { continue }; let panel = self.hud.tasks(); match end {
            End::Won(pay) => { if pay > 0 && !self.goals.got.dares.contains(&id) { self.goals.reward = Some((2., pay)); } self.goals.got.won(id, pay); self.write_goals(); if panel { self.hud.won(Won { kind: dare.kind, icon: dare.icon, pays: dare.pays }); for e in [dsf::sound::DARE[0], dsf::sound::DARE[1]] { self.play(e); } } else { self.toast = (format!("Won: {name}"), 6.); } }
            End::Lost => if panel { self.play(dsf::sound::DARE[3]); } else { self.toast = (format!("Lost: {name}"), 4.); }, End::Left => {}
        } }
    }
    /// What the game's panel says now
    pub fn panel(&self) -> Option<Task> { let n = self.playing.missions.as_ref()?.now()?; Some(Task { text: self.playing.texts.1.get(&n.text).map_or(String::new(), |t| filled(t, &n.numbers)), percent: n.percent, left: n.left.filter(|_| n.counts), limit: n.limit, counts: n.counts && self.playing.pose == 0, asks: (n.again || self.playing.pose == 1).then(|| self.controls.name(Action::Hint)), says: n.prompt.filter(|_| !n.again).map(|t| self.playing.word(t).replace("%S", &self.controls.name(Action::View))), ..Default::default() }) }
    /// OBJECTIVE, which stands in the place of HINT meanwhile, and what it says
    pub fn objective(&self) -> Option<(String, String)> { let p = &self.playing; let n = p.missions.as_ref()?.now()?; let d = &p.dares.iter().find(|d| d.0.id == n.id)?.0; let t = p.texts.1.get(&n.hint.unwrap_or(d.hint))?; Some((p.word(dsf::hud::dare::LABELS[1]), filled(t, &n.numbers))) }
    /// The signs over what the mission is about, each of one size however far it is, and how far that is. Outside of the
    /// picture they wait at its edge
    pub fn draw_targets(&self, (eye, at, fov): (V3, V3, f64)) {
        let p = &self.playing;
        let Some(signs) = p.event_signs().or(p.missions.as_ref().map(|m| &m.signs)) else { return };
        let (w, h) = self.screen.desk();
        let cam = tilted(eye, at, fov.to_radians(), w as f64 / h as f64, dsf::render::NEAR, if self.eyes.is_some() { 0. } else { self.screen.roll });
        let page = dsf::hud::unit(w, h, None);
        for (id, place, r, c) in signs.targets() {
            let Some(icon) = p.icons.iter().find(|i| i.0 == id) else { continue };
            // the scripts take every car for 1.5 m high
            let roof = self.traffic.cars.iter().find(|o| { let d = sub(place, o.pos); d[0].hypot(d[2]) < 2. }).map(|o| o.pos[1] + (o.size.hi[1] - o.size.lo[1]) * 0.5 + 1.);
            let place = [place[0], roof.map_or(place[1], |y| y.max(place[1])), place[2]];
            let Some(spot) = dsf::missions::markers::on_screen(&cam, place, [w as f64 / page, h as f64 / page], r) else { continue };
            self.hud.bind();
            self.menu.afar(&self.media.letters, (w, h), page, (icon.1.tex, r * icon.2), spot, len(sub(place, self.around())), c);
        }
    }
    /// The gates in the city, from here
    pub fn draw_gates(&self, (eye, at, fov): (V3, V3, f64), depth: Option<u32>) { self.blue_lights((eye, at, fov), depth); self.border_lights((eye, at, fov), depth); let p = &self.playing; let (Some(m), Some(g)) = (&p.missions, &p.gates) else { return }; let mut all = p.event_signs().unwrap_or(&m.signs).world(eye, sub(at, eye)); if let Some(s) = self.contest_gate().or_else(|| self.net_gate()) { all.extend(s.world(eye, sub(at, eye))); }
        all.extend(m.marked.world(&self.traffic.cars, |c| Some((self.kinds.get(c.model)?.0, self.traffic.rigs.get(c.model).cloned())), self.around(), sub(at, eye))); all.sort_by(|a, b| len(sub(b.at, eye)).total_cmp(&len(sub(a.at, eye)))); let trails = self.target_trails(eye); if all.is_empty() && trails.is_empty() && self.target.is_none() { return; } let (w, h) = self.screen.desk(); let cam = tilted(eye, at, fov.to_radians(), w as f64 / h as f64, dsf::render::NEAR, if self.eyes.is_some() { 0. } else { self.screen.roll }); if !trails.is_empty() { g.strips(&trails, &cam, depth); } g.draw(&all, &cam, depth); g.draw(&self.target_sign((eye, at, fov), h as f64).into_iter().collect::<Vec<_>>(), &cam, None); }
    /// Where the player is: his car, or the place he looks at in Shift
    fn around(&self) -> V3 { self.above.as_ref().map_or(self.car.pos, |a| a.shift.spot) }
    /// And on the map. A sign whose picture is not read here is left out
    pub fn mark_map(&mut self) { let me = self.around(); let p = &self.playing; self.hud.marks = p.missions.iter().flat_map(|m| p.event_signs().unwrap_or(&m.signs).map().into_iter().chain(m.marked.map(&self.traffic.cars, |c| Some(self.kinds.get(c.model)?.0), me).into_iter().map(|(i, at, r, c)| (i, at, r, c, None)))).chain(self.contest_gate().or_else(|| self.net_gate()).into_iter().flat_map(|s| s.map())).chain(self.target_spots()).filter_map(|(id, at, r, colour, front)| { let i = p.icons.iter().find(|i| i.0 == id)?; Some(Mark { tex: i.1.tex, at, r: r * i.2, colour, rim: true, front }) }).collect(); self.blue_map(); }
}
#[cfg(test)] mod tests { #[test] fn numbers_stand_in_their_holes() { assert_eq!(super::filled("Drive %s m in {#} seconds", &[800., 45.]), "Drive 800 m in 45 seconds"); assert_eq!(super::filled("%d of {}", &[1.5]), "1.5 of "); assert_eq!(super::filled("none", &[3.]), "none"); } }
