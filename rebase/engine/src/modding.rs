//! The game's side of the scripts of mods (script.rs): what they read, what has happened, and what their orders do. Once a picture, only while the player plays: not in the menu, a photo or the film editor.
//! Nothing here is written into the player's settings or progress.
pub mod forms; use forms::{Forms, Kind, Line}; use super::*; use dsf::script::{Event, Order, Room, State, Value}; use std::{collections::BTreeMap, rc::Rc};

pub struct Note { pub at: [f64; 2], pub size: f64, pub colour: [f32; 4], pub text: String }
/// What was so in the last step, to see what is new
#[derive(Default, Clone, Copy)] struct Was { id: u32, wreck: bool, up: bool, chase: bool, tokens: usize, money: u32, air: f64 }
#[derive(Default)] pub struct Scripts { rooms: Vec<Room>, time: f64, was: Option<Was>, pub news: Vec<Event>, /* what they have changed; None: as the player has it */ pub pace: Option<f64>, pub most: [Option<usize>; 2], style: Vec<(String, String, String)>, input: Vec<(String, f64)>, view: bool, bare: bool, pub notes: BTreeMap<(String, String), Note>, /* panels, buttons and menus */ pub forms: Forms, /* pages of the game */ pub pages: dsf::pages::Pages }
impl Scripts {
    pub fn any(&self) -> bool { !self.rooms.is_empty() }
    /// Something happened. What nobody listens to is not kept
    pub fn tell(&mut self, name: &'static str, with: Vec<(&'static str, Value)>) { if self.any() && self.news.len() < 32 { self.news.push(Event { name, with }); } }
    pub fn dress(&self, s: &mut render::Style) { for (_, k, v) in &self.style { s.read(&format!("{k}={v}")); } }
}
/// The folder of the game, looked for once: pages ask for it in every step
fn here() -> Res<&'static std::path::Path> { static GAME: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new(); if GAME.get().is_none() { let _ = GAME.set(data::need_game()?); } Ok(GAME.get().ok_or("no game")?) }
fn name_of(key: &str) -> String { dsf::mods::on().iter().find(|m| m.key == key).map_or(key.into(), |m| m.name.clone()) }

impl Game {
    /// The rooms of the mods that are on. The scripts themselves begin with the first step
    pub fn scripts_open(&mut self) {
        let state = Rc::new(self.script_state([0.; 6], 0.)); for m in dsf::mods::on().iter().filter(|m| m.script.is_some()) {
            let kept = data::own("mods-kept").map(|d| d.join(format!("{}.txt", m.key))); let done = dsf::pack::guarded(&m.key, || { let Some(r) = Room::open(&m.key, &m.dir, kept) else { return Ok(None) }; let mut r = r?; r.begin(&state)?; Ok(Some(r)) });
            match done { Ok(Some(mut r)) => { dsf::log::note(&format!("mod {}: its script runs ({})", m.key, r.language())); let l = r.orders(); let key = r.key.clone(); for t in r.lines() { dsf::log::note(&format!("mod {key} says: {t}")); } self.scripts.rooms.push(r); for o in l { self.obey(&key, o); } } Ok(None) => {} Err(e) => self.script_off(&m.key, &e) }
        }
    }
    /// A script made a mistake: it is out for this start, and what it had changed is gone
    fn script_off(&mut self, key: &str, why: &str) {
        dsf::log::note(&format!("mod {key}: its script is switched off: {why}")); self.toast = (format!("The script of {} is switched off, the log says why", name_of(key)), 6.); let s = &mut self.scripts; s.rooms.retain(|r| r.key != key); s.notes.retain(|k, _| k.0 != key); s.style.retain(|k| k.0 != key); s.input.clear(); s.forms.off(key); s.pages.off(key); self.menu.no_prints(key); (s.pace, s.most) = (None, [None; 2]);
        if std::mem::take(&mut s.view) { self.view = None; } if std::mem::take(&mut self.scripts.bare) { self.clean = false; } self.save_look();
    }
    /// For plays (play.rs): the script of a folder, without a mod around it
    pub fn script_open(&mut self, dir: &std::path::Path) -> Res<()> { self.scripts.pages.at_once = true; let state = Rc::new(self.script_state([0.; 6], 0.)); let mut r = Room::open("play", dir, None).ok_or_else(|| format!("{}: no script", dir.display()))??; r.begin(&state)?; let l = r.orders(); self.scripts.rooms.push(r); for o in l { self.obey("play", o); } Ok(()) }
    /// Panels and menus of scripts have the pointer and some keys. Not while the game itself asks something, and not where scripts stand still
    pub fn forms_take(&self) -> bool { self.scripts.forms.takes() && self.forms_seen() && self.fly.is_none() && !self.previews() && !self.blue_wait() && !self.in_intro() && self.goals.departure.is_none() }
    pub fn forms_seen(&self) -> bool { !self.menu.open && self.photo.is_none() && self.studio.is_none() }
    /// Whether the key was for them. The pad's as in the menus
    pub fn forms_key(&mut self, k: u16) -> bool { if !self.forms_take() { return false; } let k = if k >= PAD { match controls::in_menu(k) { Some(k) => k, None => return false } } else { k }; let done = self.scripts.forms.key(k); self.forms_sound(); done }
    /// In pixels of a window of this size
    pub fn forms_point(&mut self, x: i32, y: i32, size: (i32, i32), click: bool) -> bool { if !self.forms_take() { return false; } let k = menu::unit(size).max(f64::EPSILON); self.scripts.forms.point([x as f64 / k, y as f64 / k], click); self.forms_sound(); true }
    fn forms_sound(&mut self) { if let (Some(w), Some(s)) = (self.scripts.forms.sound.take(), &self.sound) { s.ui(match w { forms::Sound::Move => sound::MOVE, forms::Sound::Select => sound::SELECT, forms::Sound::Back => sound::BACK }); } }
    /// The picture as the player has it, with what the scripts change in it
    pub fn save_look(&mut self) { let mut s = self.looks.style(); self.scripts.dress(&mut s); self.screen.look = s; }
    /// Everything that can be read (script::GET)
    fn script_state(&self, input: [f64; 6], dt: f64) -> State {
        let c = &self.car; let mut s = State::with_capacity(400); let mut n = |k: &str, v: f64| { s.insert(k.into(), Value::Number(v)); };
        n("time", self.scripts.time); n("dt", dt); n("car.id", self.id as f64); n("car.x", c.pos[0]); n("car.y", c.pos[1]); n("car.z", c.pos[2]); n("car.heading", c.heading()); n("car.speed", c.speed()); n("car.vx", c.vel[0]); n("car.vy", c.vel[1]); n("car.vz", c.vel[2]); n("car.upright", c.y[1]); n("car.rpm", c.rpm); n("car.gear", c.gear as f64); n("car.wheels", c.down as f64); n("car.damage", self.damage.total.min(1.)); n("car.sea", (c.afloat > 0.) as u8 as f64); n("car.paint", self.model.paint as f64); n("car.paints", self.model.paints.len() as f64);
        for i in 0..c.numbers() { n(&format!("car.number.{i}"), c.p(i)); }
        n("boost.points", self.boost.points); n("boost.full", self.boost.full()); n("boost.on", self.boost.on as u8 as f64); n("ram.on", self.ram.busy() as u8 as f64); for (k, v) in ["gas", "brake", "steer", "hand", "boost", "ram"].iter().zip(input) { n(&format!("input.{k}"), v); }
        n("shift", self.above.is_some() as u8 as f64); n("police.chase", self.police.chase as u8 as f64); n("money", self.goals.got.money as f64); n("tokens", self.goals.got.tokens.len() as f64);
        let (eye, at, fov) = self.held; for (k, v) in ["x", "y", "z"].iter().zip(eye) { n(&format!("camera.{k}"), v); } for (k, v) in ["tx", "ty", "tz"].iter().zip(at) { n(&format!("camera.{k}"), v); } n("camera.fov", fov); n("ui.wide", self.scripts.forms.wide); n("ui.open", self.scripts.forms.takes() as u8 as f64); n("camera.mode", self.camera as f64); n("world.pace", self.scripts.pace.unwrap_or(1.)); let most = self.most(); n("world.traffic", most[0] as f64); n("world.people", most[1] as f64);
        let mut near: Vec<_> = self.traffic.cars.iter().map(|o| (len(sub(o.pos, c.pos)), o)).filter(|o| o.0 < 150.).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); near.truncate(16); n("cars", near.len() as f64);
        for (i, (far, o)) in near.iter().enumerate() { for (k, v) in [("id", o.id as f64), ("model", self.kinds.get(o.model).map_or(0., |k| k.0 as f64)), ("x", o.pos[0]), ("y", o.pos[1]), ("z", o.pos[2]), ("heading", o.z[0].atan2(o.z[2]) / RAD), ("speed", len(o.vel())), ("far", *far), ("wreck", o.dead as u8 as f64), ("police", o.led as u8 as f64)] { n(&format!("cars.{}.{k}", i + 1), v); } }
        s.insert("car.name".into(), Value::Text(self.name())); s.insert("car.all".into(), Value::Text(self.cars.iter().map(|c| c.id.to_string()).collect::<Vec<_>>().join(" "))); for l in self.screen.look.text().lines() { if let Some((k, v)) = l.split_once('=') { s.insert(format!("style.{k}"), v.parse().map_or_else(|_| Value::Text(v.into()), Value::Number)); } } s
    }
    /// What has changed since the last step
    fn happened(&mut self, dt: f64) {
        let now = Was { id: self.id, wreck: self.damage.total >= 1., up: self.above.is_some(), chase: self.police.chase, tokens: self.goals.got.tokens.len(), money: self.goals.got.money, air: if self.car.down == 0 && self.car.afloat <= 0. { self.scripts.was.map_or(0., |w| w.air) + dt } else { 0. } };
        let Some(was) = self.scripts.was.replace(now) else { return }; let name = self.name(); let s = &mut self.scripts; let f = |x: f64| Value::Number(x);
        if now.id != was.id { s.tell("car", vec![("id", f(now.id as f64)), ("name", name.into())]); } if now.wreck != was.wreck { s.tell(if now.wreck { "wreck" } else { "repaired" }, vec![]); } if now.up != was.up { s.tell(if now.up { "up" } else { "down" }, vec![]); } if now.chase != was.chase { s.tell(if now.chase { "chase" } else { "escape" }, vec![]); }
        if now.tokens > was.tokens { s.tell("token", vec![("count", f(now.tokens as f64))]); } if now.money != was.money { s.tell("money", vec![("now", f(now.money as f64)), ("by", f(now.money as f64 - was.money as f64))]); } if now.air > 0. && was.air == 0. { s.tell("air", vec![]); } if now.air == 0. && was.air > 0.25 { s.tell("landed", vec![("time", f(was.air))]); }
    }
    /// One step of every script; what the player does goes in, what is done comes out
    pub fn script_step(&mut self, input: Input, dt: f64) -> Input {
        if !self.scripts.any() { return input; } self.scripts.time += dt; self.scripts.input.clear(); self.happened(dt); let news = std::mem::take(&mut self.scripts.news); let pressed = std::mem::take(&mut self.scripts.forms.news); let b = |x: bool| x as u8 as f64; let state = Rc::new(self.script_state([input.gas, input.brake, input.steer, b(input.hand), b(input.boost), b(input.ram)], dt));
        let mut rooms = std::mem::take(&mut self.scripts.rooms); let mut off = vec![]; let mut all = vec![];
        rooms.retain_mut(|r| { let done = dsf::pack::guarded("script", || { let own: Vec<Event> = news.iter().chain(pressed.iter().filter(|p| p.0 == r.key).map(|p| &p.1)).cloned().collect(); r.step(&state, &own, dt) }); for t in r.lines() { dsf::log::note(&format!("mod {} says: {t}", r.key)); } match done { Ok(()) => { all.extend(r.orders().into_iter().map(|o| (r.key.clone(), o))); true } Err(e) => { off.push((r.key.clone(), e)); false } } });
        self.scripts.rooms = rooms; for (k, e) in off { self.script_off(&k, &e); } for (k, o) in all { self.obey(&k, o); }
        if self.scripts.pages.any() { if let Ok(game) = here() { let s = &mut self.scripts; for (k, e) in s.pages.step(game, s.forms.wide, dt) { dsf::log::note(&format!("mod {k}: {e}")); } let p = &s.pages; s.forms.follow(|k, page, object| p.place_of(k, page, object)); } }
        if self.scripts.time % 5. < dt { for r in &mut self.scripts.rooms { r.save(); } }
        // numbers of the handling can tear the physics apart
        if !self.car.pos.iter().chain(&self.car.vel).chain(&self.car.ang).all(|x| x.is_finite() && x.abs() < 1e6) { let l: Vec<String> = self.scripts.rooms.iter().map(|r| r.key.clone()).collect(); for k in l { self.script_off(&k, "the car left the world"); } let (id, body) = (self.id, self.body); if let Err(e) = self.choose(id, body).and_then(|_| self.respawn()) { dsf::log!("{e}"); } }
        let mut i = input; for (k, v) in &self.scripts.input { let on = *v > 0.5; match k.as_str() { "gas" => i.gas = v.clamp(0., 1.), "brake" => i.brake = v.clamp(0., 1.), "steer" => i.steer = v.clamp(-1., 1.), "hand" => i.hand = on, "boost" => i.boost = on, _ => i.ram = on } } i
    }
    /// Carries out an order. One that does not work out is written down, the script goes on
    fn obey(&mut self, key: &str, o: Order) { let what = o.what; if let Err(e) = dsf::pack::guarded(what, || self.carry(key, o)) { dsf::log::note(&format!("mod {key}: {e}")); } }
    fn carry(&mut self, key: &str, o: Order) -> Res<()> {
        let n = |i: usize| o.n(i); let up = self.above.is_some(); match o.what {
            "car.choose" if !up => { let id = n(0) as u32; if !self.cars.iter().any(|c| c.id == id) { return Err(format!("there is no car {id}")); } if id != self.id { self.choose(id, 0)?; } }
            "car.place" if !up => { let (x, z) = (n(0), n(1)); if !self.world.known(x, z) { return Err(format!("{x:.0}, {z:.0} is not in the city")); } self.put([x, 1e4, z], n(2))?; }
            "car.speed" if !up => { let v = n(0).clamp(-120., 120.); let c = &mut self.car; let ahead = dot(c.vel, c.z); c.vel = add(c.vel, c.z, v - ahead); } "car.push" if !up => { let v = [n(0), n(1), n(2)].map(|x| x.clamp(-120., 120.)); let v = add(self.car.vel, v, 1.); self.car.vel = mulk(v, (150. / len(v).max(1.)).min(1.)); } "car.spin" if !up => { let c = &mut self.car; let now = dot(c.ang, c.y); c.ang = add(c.ang, c.y, n(0).clamp(-720., 720.) * RAD - now); }
            "car.flip" if !up => self.flip(), "car.repair" => self.damage.repair(), "car.damage" => self.damage.total = n(0).clamp(0., 1.), "car.paint" => self.model.paint = (n(0).max(0.) as usize).min(self.model.paints.len().saturating_sub(1)), "car.blink" => { let k = n(0) as i8; self.blink = if (-1..=2).contains(&k) && k != 0 { (k, 0., self.car.heading()) } else { (0, 0., 0.) }; }
            "car.number" => { if n(0) < 0. || !self.car.set_number(n(0) as usize, n(1)) { return Err(format!("number {} cannot be {}", n(0), n(1))); } }
            "boost.points" => self.boost.points = n(0).clamp(0., self.boost.full()), "boost.level" => { let l = n(0).clamp(0., 3.) as usize; if l != self.boost.level { self.boost = Boost::of(l); } }
            "input" => { let k = o.t(0); if !["gas", "brake", "steer", "hand", "boost", "ram"].contains(&k.as_str()) { return Err(format!("no input {k}")); } self.scripts.input.push((k, n(1))); }
            "world.pace" => { let p = n(0).clamp(0.05, 4.); self.scripts.pace = (p != 1.).then_some(p); } "world.traffic" => self.scripts.most[0] = (n(0) >= 0.).then_some(n(0).min(120.) as usize), "world.people" => self.scripts.most[1] = (n(0) >= 0.).then_some(n(0).min(120.) as usize),
            "style" => { let (k, v) = (o.t(0), o.t(1)); if render::Style::odd(&format!("{k}={v}")).is_some() || v.contains(char::is_whitespace) { return Err(format!("the picture has no {k}={v}")); } let l = &mut self.scripts.style; if l.iter().any(|s| s.0 == key && s.1 == k && s.2 == v) { return Ok(()); } l.retain(|s| !(s.0 == key && s.1 == k)); l.push((key.into(), k, v)); self.save_look(); }
            "style.back" => { self.scripts.style.retain(|s| s.0 != key); self.save_look(); }
            "camera.place" if !up => { let (eye, at) = ([n(0), n(1), n(2)], [n(3), n(4), n(5)]); if len(sub(eye, at)) < 0.01 { return Err("the camera looks at itself".into()); } if self.view.is_none_or(|v| len(sub(v.0, eye)) > 20.) { self.screen.cut(); } self.view = Some((eye, at, n(6).clamp(5., 150.))); self.scripts.view = true; } "camera.back" => if std::mem::take(&mut self.scripts.view) { self.view = None; self.screen.cut(); }, "camera.mode" => self.camera = match n(0).max(0.) as usize { 4 if self.goals.got.extras[2] > 0 => 4, k => k.min(if self.seat.is_some() { 3 } else { 2 }) },
            "shift.up" if !up => { if std::mem::take(&mut self.scripts.view) { self.view = None; } self.rise()?; } "shift.home" if up => self.home()?,
            "traffic.push" => { let id = n(0) as u64; let v = [n(1), n(2), n(3)].map(|x| x.clamp(-60., 60.)); if let Some(c) = self.traffic.cars.iter_mut().find(|c| c.id == id && !c.led) { let at = add(c.pos, [0., 0.5, 0.], 1.); let j = mulk(v, c.size.mass); c.push(at, j); } }
            "traffic.blow" => { let id = n(0) as u64; if let Some(c) = self.traffic.cars.iter_mut().find(|c| c.id == id) { let (at, z) = (add(add(c.pos, c.z, c.size.hi[2]), [0., 0.5, 0.], 1.), mulk(c.z, -1.)); c.hurt(at, z, n(1).clamp(0., 60.), true); } }
            "text" => { let k = (key.to_string(), o.t(0)); if self.scripts.notes.len() >= 64 && !self.scripts.notes.contains_key(&k) { return Err("more than 64 texts".into()); } let colour = self.scripts.notes.get(&k).map_or([1.; 4], |q| q.colour); self.scripts.notes.insert(k, Note { at: [n(1).clamp(-2000., 4000.), n(2).clamp(-100., 2000.)], size: n(3).clamp(6., 200.), colour, text: o.t(4).chars().take(200).collect() }); }
            "text.colour" => if let Some(q) = self.scripts.notes.get_mut(&(key.to_string(), o.t(0))) { q.colour = [1, 2, 3, 4].map(|i| n(i).clamp(0., 1.) as f32); }, "text.away" => { self.scripts.notes.remove(&(key.to_string(), o.t(0))); } "message" => self.toast = (o.t(0).chars().take(160).collect(), n(1).clamp(0., 30.)),
            "ui.panel" => self.scripts.forms.piece(key, o.t(0), [n(1), n(2), n(3), n(4)], Kind::Panel)?, "ui.text" => self.scripts.forms.piece(key, o.t(0), [n(1), n(2), 0., 0.], Kind::Text(n(3).clamp(6., 200.), o.t(4).chars().take(200).collect()))?, "ui.bar" => self.scripts.forms.piece(key, o.t(0), [n(1), n(2), n(3), n(4)], Kind::Bar(n(5).clamp(0., 1.)))?, "ui.button" => self.scripts.forms.piece(key, o.t(0), [n(1), n(2), n(3), n(4)], Kind::Button(o.t(5).chars().take(80).collect()))?,
            "ui.picture" => { let dir = dsf::mods::on().iter().find(|m| m.key == key).map(|m| m.dir.clone()).ok_or("pictures need a mod")?; self.menu.print(key, &dir, &o.t(5))?; self.scripts.forms.piece(key, o.t(0), [n(1), n(2), n(3), n(4)], Kind::Picture(o.t(5)))?; }
            "ui.colour" => { let c = [1, 2, 3, 4].map(|i| n(i).clamp(0., 1.) as f32); self.scripts.forms.colour(key, &o.t(0), c); self.scripts.pages.colour(key, &o.t(0), c); } "ui.away" => { self.scripts.forms.away(key, &o.t(0)); self.scripts.pages.away(key, &o.t(0)); }
            "ui.area" => self.scripts.forms.piece(key, o.t(0), [n(1), n(2), n(3), n(4)], Kind::Area)?, "ui.touch" => { let (page, object) = (o.t(1), o.t(2)); self.scripts.pages.touch(key, &page, &object)?; let at = self.scripts.pages.place_of(key, &page, &object).unwrap_or_default(); self.scripts.forms.piece(key, o.t(0), at, Kind::Touch(page, object))?; } "ui.hold" => self.scripts.forms.hold(key, n(0) > 0.5), "ui.menu" => self.scripts.forms.menu(key, o.t(0), o.t(1).chars().take(80).collect())?, "ui.row" => self.scripts.forms.row(key, &o.t(0), Line { name: o.t(1), words: o.t(2).chars().take(80).collect(), value: o.t(3).chars().take(40).collect() })?,
            "hud" => { let off = n(0) < 0.5; if off != self.scripts.bare { self.scripts.bare = off; self.clean = off; } } "sound" => if let Some(s) = &self.sound { s.ui(dsf::wwise::hash(&o.t(0))); },
            "music" => if let Some(s) = &self.sound { match o.t(0).as_str() { "next" => s.skip(1), "previous" => s.skip(-1), "pause" => s.pause(), t => return Err(format!("music {t}: next, previous or pause")) } },
            _ if o.what.starts_with("ui.") => if let Some(r) = self.scripts.pages.carry(here()?, key, &o) { r?; },
            _ => {} // orders for the car while the player is above the city
        } Ok(())
    }
}
