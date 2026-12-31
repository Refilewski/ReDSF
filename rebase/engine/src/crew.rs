//! Cars and people of a film in the editor (menu, "Cars and people"): who is there, where he stands and what he does at the second of the head. The thinking is in cast.rs, the picture in troupe.rs. Also opens the game's own cutscenes in the editor.
use crate::{Game, studio::{self, Do}};
use dsf::{cast::{self, Actor, Cue, Deed, Door, Role, Spot, CAR}, collision::Land, data, film::Film, math::*, pack::Res, recipe::Recipe, take::Take};

/// What a row does. Side, Ahead: left of and in front of the car of the drive, in steps
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Part { Car, Person, Behind, Who(usize), Kind(i32), Side(i32), Ahead(i32), Turn(i32), Paint(i32), Driver, Late(i32), Here, Star, Door(Door), Blink, Siren, Brake, Horn, Walk, Face, Which(i32), Act, /* moves in time */ Cue(usize, i32), Out(usize), Sack, Scene(usize) }
/// Names of the doors in the menu, in the order of cast::DOORS
pub const DOORS: [&str; 6] = ["Left door", "Right door", "Rear left door", "Rear right door", "Bonnet", "Boot"];
const STEP: f64 = 0.25; // metres
/// Name of a cue for the menu and the line of time, and what more there is to say
pub fn says(d: &Deed) -> (&'static str, String) { let on = |b: &bool| if *b { "On" } else { "Off" }.to_string(); match d { Deed::Door(d, open, _) => (DOORS[cast::DOORS.iter().position(|x| x.1 == *d).unwrap()], if *open { "Opens" } else { "Shuts" }.into()), Deed::Blink(b) => ("Indicators", ["Left", "Off", "Right", "Both"][(b + 1) as usize].into()), Deed::Siren(b) => ("Siren", on(b)), Deed::Brake(b) => ("Brake lights", on(b)), Deed::Horn => ("Horn", String::new()), Deed::Walk(..) => ("Walks", String::new()), Deed::Face(_) => ("Turns round", String::new()), Deed::Enter(n) => ("Enters", n.clone()), Deed::Act(n) => ("Animation", n.clone()) } }
/// Adds a cue. One of the same kind that the same actor has at this second goes away: somebody on foot does one thing at a time
fn put(f: &mut Film, q: Cue) {
    let foot = |d: &Deed| matches!(d, Deed::Walk(..) | Deed::Face(_) | Deed::Enter(_) | Deed::Act(_)); let same = |a: &Deed| match (a, &q.deed) { (Deed::Door(x, ..), Deed::Door(y, ..)) => x == y, (a, b) => foot(a) && foot(b) || std::mem::discriminant(a) == std::mem::discriminant(b) };
    f.cues.retain(|c| c.who != q.who || (c.t - q.t).abs() > 0.06 || !same(&c.deed)); f.cues.push(q); f.cues.sort_by(|a, b| a.t.total_cmp(&b.t));
}
fn free(f: &Film, stem: &str) -> String { (1..).map(|i| format!("{stem}{i}")).find(|n| f.cast.iter().all(|a| a.name != *n)).unwrap() }
fn cent(x: f64) -> f64 { (x * 100.).round() / 100. }

impl Game {
    /// The animations somebody can play
    pub fn acts(&self, look: usize) -> Vec<String> { self.folk.get(look).and_then(|q| q.0.gait.as_ref()).map_or(vec![], |g| g.names().into_iter().filter(|n| n.1 > 0.9).map(|n| n.0).collect()) }
    /// So many people can stand in a film: Tanner and those of the cutscenes come after them
    fn extras(&self) -> usize { self.tanner.unwrap_or(self.folk.len()) }
    /// The ground in the middle of the picture
    fn floor_aimed(&self) -> Option<V3> { let (e, a, _) = self.view?; let d = norm(sub(a, e)); let mut y = e[1]; for i in 1..400 { let p = add(e, d, i as f64 * 0.25); if let Some(g) = self.world.ground(p[0], p[2], y + 0.3) { if p[1] <= g.h { return Some([p[0], g.h, p[2]]); } } y = p[1]; } None }
    pub fn cast_do(&mut self, p: Part) -> Res<()> {
        if let Part::Scene(i) = p { return self.open_scene(i); } let Some(s) = &mut self.studio else { return Ok(()) }; let many = s.film.cast.len(); s.who = s.who.min(many); let n = s.who;
        match p { Part::Who(i) => { s.who = i.min(many); return Ok(()); } Part::Which(by) => { s.act = (s.act as i32 + by).max(0) as usize; return Ok(()); } _ => {} }
        let before = s.film.clone(); let mut f = before.clone(); let act = s.act; let (now, part) = f.at(s.s); if f.shots[now].take.is_some() { self.note("This shot has a drive of its own: nobody else is in it".into()); return Ok(()); }
        let t = cent(f.shots[now].time(part)); let take = self.take(&f.take)?; let car = |s: f64| (take.pos(s), take.way(s, 0.4)); let who = if n == 0 { CAR.to_string() } else { f.cast[n - 1].name.clone() };
        let aim = self.floor_aimed(); let spot = |a: &Actor| match &a.role { Role::Parked { at, .. } | Role::Person { at, .. } => Some(*at), _ => None }; let old = n.checked_sub(1).and_then(|i| spot(&f.cast[i])); let tell = |f: &mut Film, deed: Deed| put(f, Cue { t, who: who.clone(), deed });
        const FAR: &str = "The middle of the picture shows no ground. V: own camera, look at the street"; let (extras, kinds) = (self.extras(), self.cars.len());
        match p {
            Part::Car => { let id = self.cars.iter().find(|c| c.id == take.car).or(self.cars.first()).ok_or("no cars")?.id; let name = free(&f, "parked"); f.cast.push(Actor { name, role: Role::Parked { car: id, body: 0, paint: None, driver: false, at: Spot { x: -3.5, z: 8., heading: 0., y: None, by: Some(t) } } }); }
            Part::Person => { if extras == 0 { return Err("there are no people".into()); } let name = free(&f, "person"); f.cast.push(Actor { name, role: Role::Person { look: f.cast.len() % extras, at: Spot { x: 2.5, z: 2., heading: -90., y: None, by: Some(t) } } }); }
            Part::Behind => return self.behind_it(f, n, &take),
            Part::Sack if n > 0 => { f.cast.remove(n - 1); f.cues.retain(|c| c.who != who); for q in &mut f.shots { if q.on.as_ref() == Some(&who) { q.on = None; } } }
            Part::Star => { let q = &mut f.shots[now]; q.on = if n == 0 || q.on.as_ref() == Some(&who) { None } else { Some(who.clone()) }; }
            Part::Door(d) => { let open = f.cues.iter().filter(|c| c.who == who && c.t <= t).filter_map(|c| match c.deed { Deed::Door(q, o, _) if q == d => Some(o), _ => None }).last().unwrap_or(false); tell(&mut f, Deed::Door(d, !open, 0.8)); }
            Part::Blink => { let b = match cast::blink(&f.cues, &who, t).0 { 0 => -1, -1 => 1, 1 => 2, _ => 0 }; tell(&mut f, Deed::Blink(b)); } Part::Siren => { let b = cast::siren(&f.cues, &who, t); tell(&mut f, Deed::Siren(!b)); } Part::Brake => { let b = cast::brake(&f.cues, &who, t); tell(&mut f, Deed::Brake(!b)); } Part::Horn => tell(&mut f, Deed::Horn),
            Part::Cue(i, by) => if let Some(c) = f.cues.get_mut(i) { c.t = cent(c.t + by as f64 * 0.1).clamp(take.begin(), take.end()); f.cues.sort_by(|a, b| a.t.total_cmp(&b.t)); }, Part::Out(i) => if i < f.cues.len() { f.cues.remove(i); },
            Part::Act => if let Some(Role::Person { look, .. }) = n.checked_sub(1).map(|i| &f.cast[i].role) { let l = self.acts(*look); if let Some(a) = l.get(act % l.len().max(1)) { tell(&mut f, Deed::Act(a.clone())); } },
            Part::Walk => if let Some(at) = old { let Some(p) = aim else { self.note(FAR.into()); return Ok(()) }; let to = cast::beside(&at, &car, [p[0], p[2]]).map(cent); match f.cues.iter_mut().find(|c| c.who == who && (c.t - t).abs() < 0.06 && matches!(c.deed, Deed::Walk(..))) { Some(Cue { deed: Deed::Walk(l, _), .. }) => l.push(to), _ => tell(&mut f, Deed::Walk(vec![to], 1.4)) } },
            Part::Face => if let (Some(at), Some(me)) = (old, self.stage.troupe.take(&who)) { let Some(p) = aim else { self.note(FAR.into()); return Ok(()) }; let d = sub(p, me.pos(t)); let own = at.by.map_or(0., |s| { let z = car(s).1; z[0].atan2(z[2]).to_degrees() }); tell(&mut f, Deed::Face((d[0].atan2(d[2]).to_degrees() - own).round())); },
            Part::Kind(by) if n > 0 => { let takes = &self.studio.as_ref().unwrap().takes; let cars = &self.cars; match &mut f.cast[n - 1].role {
                Role::Drives(name, _) => if !takes.is_empty() { let i = takes.iter().position(|x| x == name).unwrap_or(0) as i32; *name = takes[(i + by).rem_euclid(takes.len() as i32) as usize].clone(); },
                Role::Parked { car, body, paint, .. } => { let i = cars.iter().position(|c| c.id == *car).unwrap_or(0) as i32; (*car, *body, *paint) = (cars[(i + by).rem_euclid(kinds as i32) as usize].id, 0, None); } Role::Person { look, .. } => *look = (*look as i32 + by).rem_euclid(extras.max(1) as i32) as usize } }
            Part::Paint(by) if n > 0 => if let Role::Parked { car, body, paint, .. } = &mut f.cast[n - 1].role { let all = self.kinds.iter().zip(&self.makes).find(|(k, m)| k.0 == *car && m.1 == *body).map_or(1, |(k, _)| k.1.paints.len().max(1)); let i = paint.unwrap_or_else(|| dsf::cars::first_paint(*car, all)); *paint = Some((i as i32 + by).rem_euclid(all as i32) as usize); },
            Part::Driver if n > 0 => if let Role::Parked { driver, .. } = &mut f.cast[n - 1].role { *driver = !*driver; }, Part::Late(by) if n > 0 => if let Role::Drives(_, late) = &mut f.cast[n - 1].role { *late = clamp(cent(*late + by as f64 * 0.1), -600., 600.); },
            Part::Side(_) | Part::Ahead(_) | Part::Turn(_) | Part::Here if n > 0 => {
                let Some(Role::Parked { at, .. } | Role::Person { at, .. }) = f.cast.get_mut(n - 1).map(|a| &mut a.role) else { return Ok(()) };
                let shove = |at: &mut Spot, l: f64, z: f64| if at.by.is_some() { (at.x, at.z) = (cent(at.x + l), cent(at.z + z)); } else { let w = car(t).1; let (s, c) = w[0].atan2(w[2]).sin_cos(); (at.x, at.z) = (cent(at.x + c * l + s * z), cent(at.z - s * l + c * z)); };
                match p { Part::Side(by) => shove(at, by as f64 * STEP, 0.), Part::Ahead(by) => shove(at, 0., by as f64 * STEP), Part::Turn(by) => at.heading = (at.heading + by as f64 * 15. + 180.).rem_euclid(360.) - 180., _ => { let Some(q) = aim else { self.note(FAR.into()); return Ok(()) }; [at.x, at.z] = cast::beside(at, &car, [q[0], q[2]]).map(cent); let level = at.by.map(|s| car(s).0[1] - 1.); at.y = level.is_none_or(|l| (l - q[1]).abs() > 1.5).then_some(cent(q[1])); } }
            }
            _ => return Ok(())
        }
        if f == before { return Ok(()); } if let Err(e) = cast::check(&f.cast, &f.cues).and_then(|_| self.gather(&f, &take)) { self.note(e); return Ok(()); } // nobody there: the old film stays, and gather makes its people ready again
        let s = self.studio.as_mut().unwrap(); s.who = if f.cast.len() > before.cast.len() { f.cast.len() } else { n.min(f.cast.len()) }; s.film = f; s.keep(before); self.stage.anew(); self.store()?; Ok(())
    }
    /// One more car that drives behind that of the film: the program makes the drive, then the film opens anew. A parked car that was chosen says which car
    fn behind_it(&mut self, mut f: Film, n: usize, take: &Take) -> Res<()> {
        if f.scene().is_some() { self.note("Not in a cutscene of the game".into()); return Ok(()); } let car = match n.checked_sub(1).map(|i| &f.cast[i].role) { Some(Role::Parked { car, .. }) => *car, _ => take.car }; let own = self.studio.as_ref().unwrap().name.clone(); let dir = data::films().join("takes");
        let short: String = own.chars().take(40).collect(); let name = (1..).map(|i| format!("{short}-behind{i}")).find(|n| !studio::list(&dir, "take").contains(n) && f.drives.iter().all(|d| d.name != *n)).unwrap(); let mut line = format!("{name} after={}", f.take); for a in &f.cast { if let Role::Drives(t, l) = &a.role { if *l == 0. && *t != f.take { line += &format!(",{t}"); } } }
        let r = Recipe::read(&format!("{line} car={car} seconds={} wild=0.3", clamp((take.end() - take.begin()).ceil(), 2., 600.)))?; let who = free(&f, "drive"); f.drives.push(r); f.cast.push(Actor { name: who, role: Role::Drives(name, 0.) }); let _ = Film::read(&f.text())?;
        let file = data::films().join(format!("{own}.film")); std::fs::write(&file, f.text()).map_err(|e| format!("{}: {e}", file.display()))?; let many = f.cast.len(); if let Err(e) = self.open_film(&own) { self.store()?; return Err(e); } if let Some(s) = &mut self.studio { s.who = many; } Ok(())
    }
    /// A cutscene of the player's own game as a film: its own cameras to begin with
    fn open_scene(&mut self, i: usize) -> Res<()> {
        let Some(s) = &self.studio else { return Ok(()) }; if s.busy().is_some() { self.film_do(Do::Stop)?; return Ok(()); } let Some((name, id)) = s.scenes.get(i).cloned() else { return Ok(()) }; let own = format!("scene-{id}-{}", name.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect::<String>()); let file = data::films().join(format!("{own}.film"));
        if !file.exists() { let f = Film { take: format!("{}{id}", dsf::cutscene::WORD), style: s.film.style.clone(), ..Film::default() }; std::fs::write(&file, f.text()).map_err(|e| format!("{}: {e}", file.display()))?; } self.open_film(&own)
    }
}
/// What is asked of an actor in the menu, for the row above everything
pub fn called(g: &Game, a: &Actor) -> String { match &a.role { Role::Drives(t, _) => t.clone(), Role::Parked { car, .. } => g.cars.iter().find(|c| c.id == *car).map_or(car.to_string(), |c| c.full()), Role::Person { look, .. } => format!("Person {}", look + 1) } }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn one_thing_at_a_time() {
        let mut f = Film::default(); let c = |l: &str| Cue::read(l).unwrap(); for l in ["2 a walk 1,1", "2.02 a face 90", "1 a horn", "2 a open left", "2 a open right", "2 b face 1", "2 a shut left"] { put(&mut f, c(l)); }
        assert_eq!(f.cues.iter().map(|c| c.text().trim().to_string()).collect::<Vec<_>>(), ["cue 1 a horn", "cue 2 a open right 0.8", "cue 2 b face 1", "cue 2 a shut left 0.8", "cue 2.02 a face 90"]);
    }
    #[test] fn everything_in_the_menu_is_translated() { let w = include_str!("words.txt"); let all = [Deed::Blink(0), Deed::Siren(true), Deed::Brake(true), Deed::Horn, Deed::Walk(vec![], 1.), Deed::Face(0.), Deed::Act(String::new())]; for t in DOORS.into_iter().chain(["Opens", "Shuts"]).chain(all.iter().map(|d| says(d).0)) { assert!(w.lines().any(|l| l.starts_with(&format!("{t} | "))), "{t}"); } }
}
