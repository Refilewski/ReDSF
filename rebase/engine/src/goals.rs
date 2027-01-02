//! Tokens, garages and hints while driving: what the player finds, what it does to the game, and where the signs stand on the screen. The rules and the file: progress.rs.
use crate::Game; use dsf::{controls::Action, hud::Sign, math::*, media::Kind, scenes::atlas::wanted, progress::{self, money}, sound};

/// The game's event for a token
const PICKED: u32 = dsf::wwise::hash("HUD_Gen_TokenPickup_OneShot");
/// After so many seconds HINT shines again
const AGAIN: f64 = 181.;
/// How far away the signs in the city are seen
const FAR: [f64; 2] = [300., progress::DRAW]; // tokens: the game's (0x845C50)
/// The game draws the sign of a token at this size of its model (targetstyles.lua)
const SIGN: f64 = 0.7;
/// Nearer than this the sign of a token gets clear, in a straight line down to nothing at the eye [m]: measured in the running game from 1.5 to 8 m (2026-12-30). From a car it is always further away
const CLEAR: f64 = 4.5;
pub(crate) mod visit;
mod departure;
mod air;
mod dares;
mod preview;
mod fresh;
pub struct Goals { pub air: air::Around, /* what missions take out of the way (map/hotspot.rs, DOORS), and which kinds are away in the picture */ doors: Vec<(u8, dsf::props::Moved)>, open: u8, gate: Option<departure::Gate>, pub departure: Option<departure::Departure>, pub visit: Option<visit::Visit>, pub service: progress::service::Service, pub got: progress::Progress, /* is it written to the disk: not in tests and pictures */ pub kept: bool, last: Option<V3>, /* the garage the car stands in */ pub at: Option<usize>, hint: usize, /* title, text, seconds left */ pub card: Option<(String, String, f64)>, /* the key that holds the hint open, and for how long it has */ pub held: Option<(u16, f64)>, /* while HINT may shine: seconds until it does so again */ call: Option<f64>, /* the money shown last, and how many seconds it still stands in the corner */ pub purse: (u32, f64), /* the dare that invites; the scripts of the dares could not be read */ invited: Option<u32>, no_dares: bool, /* the panel before a dare; the picture comes back from black for so long; the dare the player is above in Shift, and for how long */ preview: Option<preview::Preview>, light: f64, /* seconds until the reward of a dare won for the first time is told, and how much */ pub reward: Option<(f64, u32)>, aloft: Option<(u32, f64)> }
impl Goals { pub fn new() -> Goals { Goals { air: Default::default(), doors: vec![], open: 0, gate: None, departure: None, visit: None, service: Default::default(), got: Default::default(), kept: false, last: None, at: None, hint: 0, card: None, held: None, call: None, purse: (0, 0.), invited: None, no_dares: false, preview: None, light: 0., reward: None, aloft: None } }
    /// Time goes by for the hint. As in the game it stays as long as its key is down; one that came by itself goes after its seconds. True: it went just now
    pub fn wait(&mut self, dt: f64) -> bool { let Some(c) = &mut self.card else { self.held = None; return false }; c.2 = (c.2 - dt).max(0.); if let Some(h) = &mut self.held { h.1 += dt; return false; } if c.2 > 0. { return false; } self.card = None; true }
    /// Does HINT begin to shine now: when a chase begins, for then the hint is a new one, and every 180 s during it, counted anew when the hint was read (hintButtonReminder in the game's scripts, which wait 1 s before they count). Never while the hint is open
    pub fn calls(&mut self, chase: bool, dt: f64) -> bool { if !chase { self.call = None; return false; } let open = self.held.is_some(); let t = self.call.map(|t| t - dt); if open || t.is_none_or(|t| t <= 0.) { self.call = Some(AGAIN); return !open; } self.call = t; false }
    /// A key is let go, or with None all of them: the hint that it held folds up. Gives its sound: another one within the first half second, while the panel still opens (focusHintPromptState in the game's scripts)
    pub fn release(&mut self, k: Option<u16>) -> Option<u32> { let (_, long) = self.held.take_if(|h| k.is_none_or(|k| k == h.0))?; self.card.take()?; Some(sound::NOTE[if long < 0.5 { 2 } else { 1 }]) }
}

impl Game {
    /// From now on the player's own progress, and it is kept
    pub fn own_goals(&mut self) { if let Some(t) = dsf::data::progress().and_then(|p| std::fs::read_to_string(p).ok()) { self.goals.got = progress::Progress::read(&t); } self.goals.purse.0 = self.goals.got.money; self.goals.kept = true; }
    pub(crate) fn write_goals(&self) { if !self.goals.kept { return; } if let Some(p) = dsf::data::progress() { let new = p.with_extension("new"); if std::fs::write(&new, self.goals.got.text()).and_then(|_| std::fs::rename(&new, &p)).is_err() { dsf::log::note("the progress could not be written"); } } }
    /// Once a picture while the city's time runs
    pub fn seek(&mut self, dt: f64) {
        if self.in_event() { self.stunts.paid(); return; }
        let won = self.stunts.paid(); if won > 0 && !self.unpaid() { self.goals.got.money = self.goals.got.money.saturating_add(won); self.write_goals(); }
        if self.goals.kept { (self.boost.level, self.boost.fill) = (self.goals.got.bar[0], self.goals.got.bar[1]); } // the upgrades bought; also after a new start of the car, which gives both one level
        // scoresystemwillpower.lua: two seconds after the win, or when its screen goes before that
        if let Some((left, n)) = &mut self.goals.reward { *left -= dt; if *left <= 0. || *left < 1.9 && !self.playing.shows_end() { let n = *n; self.goals.reward = None; self.stunts.tell(dsf::stunts::DARE, n); } }
        if self.goals.reward.is_none() && self.goals.purse.0 != self.goals.got.money { self.goals.purse = (self.goals.got.money, 4.); } self.goals.purse.1 -= dt; if !self.stunts.lines.is_empty() { self.goals.purse.1 = self.goals.purse.1.max(1.); }
        if self.studio.is_some() || self.above.is_some() || self.fly.is_some() { self.goals.last = None; self.goals.at = None; self.goals.service = Default::default(); return; }
        let now = self.car.pos; let from = self.goals.last.filter(|p| len(sub(now, *p)) < 30.).unwrap_or(now); self.goals.last = Some(now);
        // their signs are hidden in split screen: nothing is picked up unseen
        if self.local.is_some() { return; }
        let n = self.goals.got.collect(&self.media.tokens, from, now);
        if n > 0 { if let Some(s) = &self.sound { s.ui(PICKED); } self.stunts.tell(dsf::stunts::TOKEN, progress::WORTH * n as u32); let prize = progress::Prize::after(self.goals.got.tokens.len() as u32); if !prize.is_some_and(|p| self.hud.wins(p)) { let g = &self.goals.got; self.toast = (format!("Film token {} of {}    + {}", g.tokens.len(), self.media.tokens.len(), money(progress::WORTH * n as u32)), 4.); } self.write_goals(); }
        if self.goals.got.earn(dt, self.media.offers.len(), self.police.chase) { self.goals.purse.0 = self.goals.got.money; self.write_goals(); } // the rent of the garages comes every 20 s: that is not shown
        self.goals.at = progress::service::nearest(&self.media.depots, now, progress::service::ENTRY);
        let inside = progress::service::nearest(&self.media.depots, now, progress::INSIDE)
            .filter(|&i| self.goals.got.garages.contains(&self.media.depots[i].id));
        if self.goals.service.tick(dt, inside, self.damage.total) {
            self.damage.repair();
            self.play(sound::garage::REPAIR);
        }
    }
    pub fn garage_lights(&self, (eye, at, fov): (V3, V3, f64), depth: Option<u32>) {
        let (w,h) = self.screen.desk();
        let cam = tilted(eye, at, fov.to_radians(), w as f64 / h as f64, dsf::render::NEAR, if self.eyes.is_some() { 0. } else { self.screen.roll });
        self.hud.garage_lights(&self.media, &self.goals.got, &cam, depth);
    }
    pub fn buy_garage(&mut self, i: usize) -> Result<(), String> {
        if self.goals.visit.is_some() { return self.confirm_garage(i); }
        let Some(d) = self.media.depots.get(i).cloned() else { return Ok(()) };
        if self.goals.got.garages.contains(&d.id) { self.menu.open = false; self.goals.at = Some(i); return self.put([d.out[0], d.out[1] + 1.5, d.out[2]], d.heading); }
        if self.goals.at != Some(i) { self.toast = ("Drive to this garage to buy it: the blue house on the map".into(), 4.); return Ok(()); }
        match self.goals.got.buy_garage(&d) { Ok(()) => { self.damage.repair(); self.toast = (format!("Garage {} is yours", dsf::data::plain(&d.name)), 4.); self.write_goals(); } Err(more) => self.toast = (format!("{} more is needed", money(more)), 4.) } Ok(())
    }
    /// A car of the shop: buys it, or takes the bought one. Past the cars: the upgrades of the bar. shortcut: they ride on Act::Offer, until main.rs has an Act of their own
    pub fn buy_car(&mut self, i: usize) -> Result<(), String> {
        if let Some(k) = i.checked_sub(self.media.offers.len()).filter(|k| *k < progress::UPGRADES.len()) { match self.goals.got.buy_upgrade(k) { Ok(()) => { self.toast = ("Upgrade bought".into(), 3.); self.write_goals(); self.menu.store_back(); } Err(more) => self.toast = (format!("{} more is needed", money(more)), 4.) } return Ok(()); }
        let Some(o) = self.media.offers.get(i).copied() else { return Ok(()) }; let had = self.goals.got.cars.contains(&o.car); if !had && !self.goals.got.offered(&o) { return Ok(()); }
        if !had {
            match self.goals.got.buy_car(&o) {
                Ok(()) => { self.write_goals(); self.menu.purchased(i); self.play(sound::POPUP); }
                Err(more) => self.toast = (format!("{} more is needed",money(more)),4.),
            }
        } else {
            self.choose(o.car,0)?;
            if self.goals.visit.is_some() { self.close_garage(true)?; }
            else { self.menu.finish_order(); }
        }
        Ok(())
    }
    /// The key: the next hint. What is near comes first
    pub fn give_hint(&mut self) {
        if self.above.is_some() { let t = self.above_help(); let long = 8f64.max(t.len() as f64 * 0.075); self.goals.card = Some(("Shift".into(), t, long)); self.unfold(); return; }
        if let (true, Some([t, l])) = (self.police.chase, self.hud.texts(progress::CHASED)) { self.goals.card = Some((t, l, 8.)); self.unfold(); return; }
        if let Some((t, l)) = self.objective() { self.goals.card = Some((t, l, 8.)); self.unfold(); return; }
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
    /// What the hint does by itself while time runs
    pub fn hint_time(&mut self, dt: f64) {
        let went = self.goals.wait(dt); let calls = self.goals.calls(self.police.chase, dt); if calls { self.hud.shine(); } if let Some(s) = &self.sound { if went { s.ui(sound::NOTE[1]); } if calls { s.ui(sound::NOTE[3]); } }
    }
    /// The key of the hint goes down, and up again
    pub fn hold_hint(&mut self, k: u16) { self.give_hint(); self.goals.held = Some((k, 0.)); }
    pub fn drop_hint(&mut self, k: Option<u16>) { if let (Some(e), Some(s)) = (self.goals.release(k), &self.sound) { s.ui(e); } }
    fn unfold(&self) { if let Some(s) = &self.sound { s.ui(sound::NOTE[0]); } }
    /// The garages seen from above in Shift, through everything and always as large
    pub fn landmarks(&self, (eye, at, fov): (V3, V3, f64)) -> Vec<Sign> {
        let Some(s) = self.above.as_ref() else { return vec![] }; let d = norm(sub(at, eye)); let x = dsf::roads::right(norm([d[0], 0., d[2]])); let y = cross(x, d); let y = if y[1] < 0. { mulk(y, -1.) } else { y }; let tall = (fov.to_radians() / 2.).tan(); let (w, h) = self.screen.desk(); let wide = tall * w as f64 / h as f64; let a = s.shift.much();
        let place = |p: V3, r: f64, event: Option<usize>| { let q = sub(p, eye); let z = dot(q, d); let (u, v) = (dot(q, x) / z / wide, dot(q, y) / z / tall); (z > 1. && u.abs() < 1.05 && v.abs() < 1.05).then_some(Sign { at: [0.5 + u / 2., 0.5 - v / 2.], r: r / 720., a, deep: 0., event }) };
        let kinds = [(Kind::Dare, 8.), (Kind::Activity, 14.), (Kind::Challenge, 16.)]; let events = kinds.into_iter().flat_map(|(kind, r)| self.media.events.iter().filter(move |e| e.kind == kind && wanted(self.hud.filter, e) && self.leads(e.at)).filter_map(move |e| Some((e.at, r, e.sign())))).filter_map(|(at, r, n)| place(at, r, Some(n)));
        events.filter(|_| s.shift.level > 0).chain(self.media.depots.iter().filter(|g| self.leads(g.at)).filter_map(|g| place(g.at, 30. * 0.8, Some(self.goals.got.garage_sign(g.id))))).collect()
    }
    /// Tokens and garages that are seen from here: a token hangs 1.5 m over its place (targetstyles.lua) as a thing of the city, so whatever is nearer covers it, also the player's own car (seen in the running original, 2026-12-30: the body of a car covers it, its windows do not), the sign of a garage stands eight metres over its door as in the game
    pub fn signs(&self, (eye, at, fov): (V3, V3, f64)) -> Vec<Sign> {
        let d = norm(sub(at, eye)); let x = dsf::roads::right(norm([d[0], 0., d[2]])); let y = cross(x, d); let y = if y[1] < 0. { mulk(y, -1.) } else { y }; let (lean, c) = if self.eyes.is_none() { self.screen.roll.sin_cos() } else { (0., 1.) }; let (x, y) = (add(mulk(x, c), y, -lean), add(mulk(y, c), x, lean)); /* the cameras on the car lean, as in math::tilted */ let tall = (fov.to_radians() / 2.).tan(); let (w, h) = self.screen.desk(); let wide = tall * w as f64 / h as f64;
        let place = |p: V3, size: f64, far: f64, thing: bool| { let q = sub(p, eye); let z = dot(q, d); let l = len(q); if z < 0.5 || l > far { return None; } let (a, b) = (dot(q, x) / z / wide, dot(q, y) / z / tall); if a.abs() > 1.1 || b.abs() > 1.1 || !thing && self.free(eye, mulk(q, 1. / l), l - 0.6) < l - 1.5 { return None; } Some(([0.5 + a / 2., 0.5 - b / 2.], size / z / tall / 2., clamp((far - l) / 25., 0., 1.) * if thing { (l / CLEAR).min(1.) } else { 1. }, if thing { z } else { 0. })) };
        let tokens = self.media.tokens.iter().filter(|t| !self.goals.got.tokens.contains(&t.id) && self.leads(t.at)).filter_map(|t| place(add(t.at, [0., 1.5, 0.], 1.), SIGN * self.media.token[0].reach, FAR[0], true)).map(|(at, r, a, deep)| Sign { at, r, a, deep, event: None });
        let mut all: Vec<Sign> = self.media.depots.iter().filter(|g| self.leads(g.at)).filter_map(|g| {
            let index = self.goals.got.garage_sign(g.id);
            let reach = self.media.badges.get(index)?.reach;
            let (at, r, a, deep) = place(add(g.at, [0., 7.9, 0.], 1.), 2. * reach, FAR[1], false)?;
            Some(Sign { at, r, a: a * 245. / 255., deep, event: Some(index) })
        }).chain(tokens).collect(); all.sort_by(|a, b| a.r.total_cmp(&b.r)); all
    }
}
#[cfg(test)] mod tests {
    use super::*;
    fn open(held: bool) -> Goals { let mut g = Goals::new(); g.card = Some(("Map".into(), "Hold Tab".into(), 8.)); if held { g.held = Some((41, 0.)); } g }
    /// The hint stays while its key is down, however long, and goes with it and with no other key
    #[test] fn a_hint_goes_with_its_key() {
        let mut g = open(true); for _ in 0..1200 { assert!(!g.wait(1. / 60.)); } assert!(g.card.is_some(), "gone after 20 s with the key down"); assert_eq!(g.release(Some(15)), None); assert!(g.card.is_some()); assert_eq!(g.release(Some(41)), Some(sound::NOTE[1])); assert!(g.card.is_none() && g.held.is_none());
        let mut g = open(true); g.wait(0.2); assert_eq!(g.release(None), Some(sound::NOTE[2])); assert!(g.card.is_none());
        let mut g = open(false); assert_eq!(g.release(Some(41)), None); assert!(!g.wait(7.9) && g.card.is_some()); assert!(g.wait(0.2) && g.card.is_none());
    }
    /// HINT shines when a chase begins and again after three minutes, not without a chase and not while the hint is open
    #[test] fn hint_shines_in_a_chase() {
        let mut g = Goals::new(); let run = |g: &mut Goals, chase: bool, s: f64| (0..(s * 10.) as usize).filter(|_| g.calls(chase, 0.1)).count();
        assert_eq!(run(&mut g, false, 400.), 0); assert_eq!(run(&mut g, true, 180.), 1); assert_eq!(run(&mut g, true, 2.), 1); g.held = Some((41, 0.)); assert_eq!(run(&mut g, true, 400.), 0); g.held = None; assert_eq!(run(&mut g, true, 180.), 0); assert_eq!(run(&mut g, true, 2.), 1); assert_eq!(run(&mut g, false, 1.), 0); assert_eq!(run(&mut g, true, 1.), 1);
    }
}
