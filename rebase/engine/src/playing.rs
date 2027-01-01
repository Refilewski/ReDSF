//! Missions in the game: starts a dare, feeds the scripts with what happened in every step of the physics, shows its task, its gates and its result. What a mission is and decides: dsf::missions.
//! Only the dares whose every condition is built can be chosen. The game's own panel for a dare and its screen of the result are not built: the task stands in a line under the map.
use super::*; use dsf::{hud::{gates::{self, Gates}, Mark}, missions::{Blow, Car as At, Dare, End, Missions}};
use std::collections::HashMap;
/// Farther in one step than any car goes: it was put somewhere else
const MOVED: f64 = 20.;
#[derive(Default)] pub struct Playing { missions: Option<Missions>, gates: Option<Gates>, icons: Vec<(i32, Image, f64)>, /* with the task in words */ pub dares: Vec<(Dare, String)>, texts: (usize, HashMap<u32, String>), /* blows with other cars in this step */ pub met: Vec<Blow>, /* the car the scripts know, was the player above, where the car was */ car: u32, above: bool, was: V3, through: usize }
/// The game's text with the numbers in its holes, in turn
fn filled(text: &str, numbers: &[f64]) -> String {
    let (mut out, mut rest, mut n) = (String::new(), text, numbers.iter());
    while let Some((at, hole)) = ["%s", "%d", "{#}", "{}"].iter().filter_map(|h| rest.find(h).map(|i| (i, h.len()))).min() { out += &rest[..at]; if let Some(v) = n.next() { out += &v.to_string(); } rest = &rest[at + hole..]; } out + rest
}
impl Game {
    /// Reads the scripts when they are wanted first
    pub fn open_dares(&mut self) -> Res<()> {
        let game = data::need_game()?; let now = dsf::lang::now(); let busy = self.in_mission(); let p = &mut self.playing; let other = p.texts.0 != now && !busy; if other || p.texts.1.is_empty() { p.texts = (now, dsf::media::strings(&game, now)?); p.missions = None; }
        // the game counts in miles where its texts do, in English: 183840 is "Stay above ..."
        if p.missions.is_none() { let miles = p.texts.1.get(&183840).is_some_and(|t| t.to_lowercase().contains("mph")); p.missions = Some(Missions::new(&game, self.world.clone(), miles)?); p.dares.clear(); }
        if p.dares.is_empty() { let all = p.missions.as_mut().unwrap().dares()?; p.dares = all.into_iter().filter(|d| d.lacks.is_empty()).map(|d| { let t = p.texts.1.get(&d.text).map_or_else(|| format!("Dare {}", d.id), |t| filled(t, &d.numbers)); (d, t) }).collect(); }
        if p.gates.is_none() { let s = dsf::map::gates::read(&game)?; p.icons = [73, 111].iter().map(|id| gates::icon(&s, *id).map(|(i, r)| (*id, i, r))).collect::<Res<_>>()?; p.gates = Some(Gates::new(s)?); } Ok(())
    }
    /// Puts the car to the dare's place and begins it
    pub fn start_dare(&mut self, id: u32) -> Res<()> {
        self.open_dares()?; self.stop_mission(); let d = self.playing.dares.iter().find(|d| d.0.id == id).ok_or_else(|| format!("Dare {id} cannot be played yet"))?.0.clone(); self.put(d.at, d.heading.to_degrees())?;
        let at = At::of(&self.car, self.damage.total, None, None); self.know(); self.playing.missions.as_mut().ok_or("no scripts")?.dare(id, self.id, &at)
    }
    /// The gates of one of the game's routes, to look at. Puts the car so many metres before the first one, or the one with that number
    pub fn start_course(&mut self, name: &str, nth: usize, far: f64) -> Res<()> {
        self.open_dares()?; self.stop_mission(); let (car, now) = (self.id, At::of(&self.car, self.damage.total, None, None)); let all = self.playing.missions.as_mut().ok_or("no scripts")?.course(car, &now, "scriptschallenges", name)?; let (at, h) = *all.get(nth).ok_or("this route has fewer gates")?;
        for (p, a) in &all[..nth] { let q = [a.sin(), 0., a.cos()]; for s in [-2., 2.] { let c = At { at: add(*p, q, s), heading: *a, speed: 0., damage: 0., drift: None, jump: None }; self.playing.missions.as_mut().unwrap().step(1. / 60., Input::default(), &c, &[])?; } }
        self.put(add(at, [h.sin(), 0., h.cos()], -far), h.to_degrees())?; self.know(); self.playing.through = nth; Ok(())
    }
    fn know(&mut self) { let p = &mut self.playing; (p.car, p.above, p.was, p.through) = (self.id, self.above.is_some(), self.car.pos, 0); p.met.clear(); }
    pub fn stop_mission(&mut self) { if let Some(m) = &mut self.playing.missions { if let Err(e) = m.stop() { self.broken(&e); } } }
    pub fn in_mission(&self) -> bool { self.playing.missions.as_ref().is_some_and(|m| m.now().is_some() || m.gates().is_some()) }
    /// The scripts cannot go on after an error: they are read anew for the next dare
    fn broken(&mut self, e: &str) { dsf::log::note(&format!("The mission stopped: {e}")); self.toast = (format!("The mission stopped: {}", e.lines().next().unwrap_or("")), 8.); self.playing.missions = None; }
    /// After every step of the physics
    pub fn mission(&mut self, input: Input) {
        let met = std::mem::take(&mut self.playing.met); if !self.in_mission() { return; } let above = self.above.is_some(); let p = &mut self.playing; let Some(m) = &mut p.missions else { return };
        let [drift, jump] = if above { [None; 2] } else { self.stunts.running(self.car.pos) }; let at = At::of(&self.car, self.damage.total, drift, jump); let mut blows = Blow::walls(&self.car); blows.extend(met); let far = len(sub(self.car.pos, p.was)) > MOVED; p.was = self.car.pos;
        let done = (|| { if above && !p.above { m.rise()?; } else if !above && (p.above || p.car != self.id) { m.take(self.id, &at)?; } else if far { m.stop()?; } (p.above, p.car) = (above, self.id); m.step(STEP, input, &at, &blows) })();
        if let Err(e) = done { return self.broken(&e); }
        let through = m.gates().unwrap_or(0); if through > p.through { if let Some(s) = &self.sound { s.ui(dsf::sound::CHECKPOINT); } } p.through = through;
        for (id, end) in std::mem::take(&mut m.ends) { let name = self.playing.dares.iter().find(|d| d.0.id == id).map_or(String::new(), |d| d.1.clone()); match end { End::Won(pay) => { self.goals.got.won(id, pay); self.write_goals(); self.toast = (format!("Won: {name}"), 6.); } End::Lost => self.toast = (format!("Lost: {name}"), 4.), End::Left => {} } }
    }
    /// The task, how much of it is done and how long there is
    pub fn task(&self) -> Option<String> { let n = self.playing.missions.as_ref()?.now()?; let t = self.playing.texts.1.get(&n.text).map_or(String::new(), |t| filled(t, &n.numbers)); let left = n.left.filter(|_| n.counts).map_or(String::new(), |s| format!("   {s:.0} s")); Some(format!("{t}   {:.0} %{left}", n.percent)) }
    /// The gates in the city, from here
    pub fn draw_gates(&self, (eye, at, fov): (V3, V3, f64), depth: Option<u32>) { let p = &self.playing; let (Some(m), Some(g)) = (&p.missions, &p.gates) else { return }; let all = m.signs.world(eye, sub(at, eye)); if all.is_empty() { return; } let (w, h) = self.screen.desk(); g.draw(&all, &tilted(eye, at, fov.to_radians(), w as f64 / h as f64, dsf::render::NEAR, if self.eyes.is_some() { 0. } else { self.screen.roll }), depth); }
    /// And on the map. A sign whose picture is not read here is left out
    pub fn mark_map(&mut self) { let p = &self.playing; self.hud.marks = p.missions.iter().flat_map(|m| m.signs.map()).filter_map(|(id, at, r, colour)| { let i = p.icons.iter().find(|i| i.0 == id)?; Some(Mark { tex: i.1.tex, at, r: r * i.2, colour }) }).collect(); }
}
#[cfg(test)] mod tests { #[test] fn numbers_stand_in_their_holes() { assert_eq!(super::filled("Drive %s m in {#} seconds", &[800., 45.]), "Drive 800 m in 45 seconds"); assert_eq!(super::filled("%d of {}", &[1.5]), "1.5 of "); assert_eq!(super::filled("none", &[3.]), "none"); } }
