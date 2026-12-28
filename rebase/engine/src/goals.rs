//! Tokens, garages and hints while driving: what the player finds, what it does to the game, and where the signs stand on the screen. The rules and the file: progress.rs.
use crate::Game; use dsf::{controls::Action, hud::Sign, math::*, progress::{self, money}, sound};

/// The game's event for a token
const PICKED: u32 = dsf::wwise::hash("HUD_Gen_TokenPickup_OneShot");
/// How far away the signs in the city are seen
const FAR: [f64; 2] = [160., 120.];
pub struct Goals { pub got: progress::Progress, /* is it written to the disk: not in tests and pictures */ pub kept: bool, last: Option<V3>, /* the garage the car stands in */ pub at: Option<usize>, hint: usize, /* title, text, seconds left */ pub card: Option<(String, String, f64)>, /* a token was found: the panel is still to be shown */ pub prize: bool, /* the money shown last, and how many seconds it still stands in the corner */ pub purse: (u32, f64) }
impl Goals { pub fn new() -> Goals { Goals { got: Default::default(), kept: false, last: None, at: None, hint: 0, card: None, prize: false, purse: (0, 0.) } } }

impl Game {
    /// From now on the player's own progress, and it is kept
    pub fn own_goals(&mut self) { if let Some(t) = dsf::data::progress().and_then(|p| std::fs::read_to_string(p).ok()) { self.goals.got = progress::Progress::read(&t); } self.goals.purse.0 = self.goals.got.money; self.goals.kept = true; }
    fn write_goals(&self) { if !self.goals.kept { return; } if let Some(p) = dsf::data::progress() { let new = p.with_extension("new"); if std::fs::write(&new, self.goals.got.text()).and_then(|_| std::fs::rename(&new, &p)).is_err() { dsf::log::note("the progress could not be written"); } } }
    /// Once a picture while the city's time runs
    pub fn seek(&mut self, dt: f64) {
        let won = self.stunts.paid(); if won > 0 { self.goals.got.money = self.goals.got.money.saturating_add(won); self.write_goals(); }
        if self.goals.purse.0 != self.goals.got.money { self.goals.purse = (self.goals.got.money, 4.); } self.goals.purse.1 -= dt; if !self.stunts.lines.is_empty() { self.goals.purse.1 = self.goals.purse.1.max(1.); }
        if self.studio.is_some() || self.above.is_some() || self.fly.is_some() { self.goals.last = None; return; }
        let now = self.car.pos; let from = self.goals.last.filter(|p| len(sub(now, *p)) < 30.).unwrap_or(now); self.goals.last = Some(now);
        let n = self.goals.got.collect(&self.media.tokens, from, now);
        if n > 0 { if let Some(s) = &self.sound { s.ui(PICKED); } self.stunts.token(progress::WORTH * n as u32); self.goals.prize = true; self.write_goals(); }
        if self.goals.got.earn(dt) { self.goals.purse.0 = self.goals.got.money; self.write_goals(); } // the rent of the garages comes every 20 s: that is not shown
        let at = self.media.depots.iter().position(|d| { let v = sub(d.at, now); v[0].hypot(v[2]) < progress::INSIDE && v[1].abs() < 6. });
        if at != self.goals.at { self.goals.at = at; if let Some(d) = at.map(|i| self.media.depots[i].clone()) {
            let name = dsf::data::plain(&d.name);
            if self.goals.got.garages.contains(&d.id) { if self.damage.total > 0. { self.damage.repair(); } self.toast = (format!("Garage {name}: the car is repaired    {}: cars and garages", self.controls.name(Action::Pause)), 5.); if let Some(s) = &self.sound { s.ui(sound::SELECT); } }
            else { self.toast = (format!("Garage {name} is for sale: {}    you have {}    {}: buy it", money(d.price), money(self.goals.got.money), self.controls.name(Action::Pause)), 6.); }
        } }
        if !self.goals.got.told && self.goals.kept { self.goals.got.told = true; self.write_goals(); self.give_hint(); }
    }
    /// The game's panel for a token, in the language of the menu; without the game's page a line of ours
    pub fn show_prize(&mut self) {
        if !std::mem::take(&mut self.goals.prize) { return; } let g = &self.goals.got; let words = dsf::stunts::PANEL.map(|t| self.feats.1.get(&t).cloned().unwrap_or_default());
        if !self.hud.won([g.in_set(), progress::SET], words) { self.toast = (format!("Film token {} of {}    + {}", g.tokens.len(), self.media.tokens.len(), money(progress::WORTH)), 4.); }
    }
    pub fn buy_garage(&mut self, i: usize) -> Result<(), String> {
        let Some(d) = self.media.depots.get(i).cloned() else { return Ok(()) };
        if self.goals.got.garages.contains(&d.id) { self.menu.open = false; self.goals.at = Some(i); return self.put([d.out[0], d.out[1] + 1.5, d.out[2]], d.heading); }
        if self.goals.at != Some(i) { self.toast = ("Drive to this garage to buy it: the blue house on the map".into(), 4.); return Ok(()); }
        match self.goals.got.buy_garage(&d) { Ok(()) => { self.damage.repair(); self.toast = (format!("Garage {} is yours", dsf::data::plain(&d.name)), 4.); self.write_goals(); } Err(more) => self.toast = (format!("{} more is needed", money(more)), 4.) } Ok(())
    }
    /// A car of the shop: buys it, or takes the bought one
    pub fn buy_car(&mut self, i: usize) -> Result<(), String> {
        let Some(o) = self.media.offers.get(i).copied() else { return Ok(()) }; let had = self.goals.got.cars.contains(&o.car); if !had && !self.goals.got.offered(&o) { return Ok(()); }
        match self.goals.got.buy_car(&o) { Ok(()) => { self.write_goals(); if !had { self.toast = ("The car is yours".into(), 3.); } self.choose(o.car, 0) } Err(more) => { self.toast = (format!("{} more is needed", money(more)), 4.); Ok(()) } }
    }
    /// The key: the next hint. What is near comes first
    pub fn give_hint(&mut self) {
        if self.above.is_some() { let t = self.above_help(); let long = 8f64.max(t.len() as f64 * 0.075); self.goals.card = Some(("Shift".into(), t, long)); self.unfold(); return; }
        let c = &self.controls; let k = |a| c.name(a); let me = self.car.pos; let ahead = self.car.z;
        let way = |p: V3| { let d = sub(p, me); let side = dot(d, dsf::roads::right(norm([ahead[0], 0., ahead[2]]))); let on = d[0] * ahead[0] + d[2] * ahead[2]; format!("{} m {}{}", (d[0].hypot(d[2]) / 10.).round() * 10., if on.abs() > side.abs() { if on > 0. { "ahead" } else { "behind you" } } else if side > 0. { "to the right" } else { "to the left" }, if d[1] > 8. { ", higher up" } else if d[1] < -8. { ", lower down" } else { "" }) };
        let near = |a: &V3, b: &V3| len(sub(*a, me)).total_cmp(&len(sub(*b, me)));
        let token = self.media.tokens.iter().filter(|t| !self.goals.got.tokens.contains(&t.id)).map(|t| t.at).min_by(near); let house = self.media.depots.iter().filter(|d| !self.goals.got.garages.contains(&d.id)).min_by(|a, b| near(&a.at, &b.at));
        let mut all: Vec<(&str, String)> = vec![("Map", format!("Hold {}: the map unfolds, with tokens and garages.", k(Action::Map)))];
        if let Some(p) = token { all.push(("Film tokens", format!("The closest one is {}. Each is worth {}.", way(p), money(progress::WORTH)))); }
        if let Some(d) = house { all.push(("Garage for sale", format!("{}, {}: {}. You have {}.", dsf::data::plain(&d.name), way(d.at), if d.price == 0 { "free".into() } else { money(d.price) }, money(self.goals.got.money)))); }
        all.extend([("Shift", format!("{}: up over the city, and down into another car.", k(Action::Shift))), ("Boost and ram", format!("Hold {} for the boost. Hold {} and let go to ram.", k(Action::Boost), k(Action::Ram))), ("Repair", "Drive into a garage of your own, or choose Repair the car in the menu.".into())]);
        let i = self.goals.hint % all.len(); self.goals.hint += 1; let (t, s) = all.swap_remove(i); self.goals.card = Some((t.into(), s, 8.)); self.unfold();
    }
    fn unfold(&self) { if let Some(s) = &self.sound { s.ui(sound::NOTE[0]); } }
    /// The garages seen from above in Shift, through everything and always as large
    pub fn landmarks(&self, (eye, at, fov): (V3, V3, f64)) -> Vec<Sign> {
        let Some(s) = self.above.as_ref().filter(|a| a.shift.level > 0) else { return vec![] }; let d = norm(sub(at, eye)); let x = dsf::roads::right(norm([d[0], 0., d[2]])); let y = cross(x, d); let y = if y[1] < 0. { mulk(y, -1.) } else { y }; let tall = (fov.to_radians() / 2.).tan(); let (w, h) = self.screen.desk(); let wide = tall * w as f64 / h as f64; let a = s.shift.much();
        self.media.depots.iter().filter_map(|g| { let q = sub(g.at, eye); let z = dot(q, d); let (u, v) = (dot(q, x) / z / wide, dot(q, y) / z / tall); (z > 1. && u.abs() < 1.05 && v.abs() < 1.05).then_some(Sign { at: [0.5 + u / 2., 0.5 - v / 2.], r: 16. / 720., a, house: true }) }).collect()
    }
    /// Tokens and garages that are seen from here: a token hangs 1.5 m over its place (targetstyles.lua) and goes behind houses, the sign of a garage stands eight metres over its door as in the game
    pub fn signs(&self, (eye, at, fov): (V3, V3, f64)) -> Vec<Sign> {
        let d = norm(sub(at, eye)); let x = dsf::roads::right(norm([d[0], 0., d[2]])); let y = cross(x, d); let y = if y[1] < 0. { mulk(y, -1.) } else { y }; let tall = (fov.to_radians() / 2.).tan(); let (w, h) = self.screen.desk(); let wide = tall * w as f64 / h as f64;
        let place = |p: V3, size: f64, far: f64| { let q = sub(p, eye); let z = dot(q, d); let l = len(q); if z < 0.5 || l > far { return None; } let (a, b) = (dot(q, x) / z / wide, dot(q, y) / z / tall); if a.abs() > 1.1 || b.abs() > 1.1 || self.free(eye, mulk(q, 1. / l), l - 0.6) < l - 1.5 { return None; } Some(([0.5 + a / 2., 0.5 - b / 2.], size / z / tall / 2., clamp((far - l) / 25., 0., 1.))) };
        let tokens = self.media.tokens.iter().filter(|t| !self.goals.got.tokens.contains(&t.id)).filter_map(|t| place(add(t.at, [0., 1.5, 0.], 1.), dsf::map::TOKEN, FAR[0])).map(|(at, r, a)| Sign { at, r, a, house: false });
        let mut all: Vec<Sign> = self.media.depots.iter().filter_map(|g| place(add(g.at, [0., 7.9, 0.], 1.), 2.6, FAR[1])).map(|(at, r, a)| Sign { at, r, a, house: true }).chain(tokens).collect(); all.sort_by(|a, b| a.r.total_cmp(&b.r)); all
    }
}
