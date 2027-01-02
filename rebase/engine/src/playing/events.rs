//! A campaign or activity session owns the car while its card is active.
//! Free-drive Lua stays separate so it cannot change the event's targets.
use super::*;
use dsf::locks::{Border, Crossed, Lock, ROOM};
use dsf::missions::{
    campaign::{Campaign, Phase, BUILT, CAST},
    markers::Signs,
};

pub(super) enum Event {
    Checkpoint(Box<super::blue::Attempt>),
    Campaign(Box<Drama>),
}

/// RETURNING TO UNLOCKED AREA, and the sound with it (0x7A83D0)
const RETURNS: u32 = 236676;

/// The story. elapsed, speaking, clean: of its film; clean is how the screen was before it
pub(super) struct Drama {
    pub(super) play: Campaign,
    elapsed: f64,
    speaking: bool,
    clean: bool,
    border: Border,
    /// his own camera, while the scripts hold it at the driver's eyes
    camera: Option<usize>,
    /// light trails of the cars he is after, by their number in the scripts
    beams: Vec<(u32, [dsf::target::Trail; 2], [f64; 4])>,
}

impl Playing {
    pub(super) fn event_signs(&self) -> Option<&Signs> {
        match self.event.as_ref()? {
            Event::Campaign(d) => Some(d.play.signs()),
            Event::Checkpoint(a) => Some(a.trial.signs()),
        }
    }
}

impl Game {
    pub fn in_event(&self) -> bool {
        self.playing.event.is_some()
    }
    pub fn in_intro(&self) -> bool {
        matches!(&self.playing.event, Some(Event::Campaign(d)) if d.play.phase == Phase::Scene)
    }

    /// On with the story, or again from its beginning when everything that is built was played
    pub fn begin_story(&mut self) -> Res<()> {
        let step = if self.goals.got.story < BUILT { self.goals.got.story + 1 } else { 1 };
        self.story_step(step, true)
    }
    fn story_step(&mut self, step: u32, film: bool) -> Res<()> {
        let miles = self.playing.word(183840).to_lowercase().contains("mph");
        let mut play = Campaign::open(&data::need_game()?, self.world.clone(), miles, step)?;
        self.open_dares()?;
        if self.playing.walls.is_none() {
            self.playing.walls = Some(dsf::hud::Walls::open(&data::need_game()?)?);
        }
        self.stop_mission();
        if std::mem::take(&mut self.playing.furnished) {
            self.city.bare();
        }
        self.ashore();
        self.police.end();
        self.menu.open = false;
        if !film {
            play.shown()?;
        }
        let drama = Box::new(Drama { play, elapsed: 0., speaking: false, clean: self.clean, border: Border::default(), camera: None, beams: vec![] });
        self.playing.event = Some(Event::Campaign(drama));
        self.story_goes()
    }
    /// The film or the next car, when the scripts ask for one
    fn story_goes(&mut self) -> Res<()> {
        let Some(Event::Campaign(d)) = &mut self.playing.event else { return Ok(()) };
        match d.play.phase {
            Phase::Scene => {
                (d.elapsed, d.speaking, d.clean) = (0., false, self.clean);
                self.clean = true;
                self.story_frame(0.);
            }
            Phase::Seat => {
                let t = d.play.seat().ok_or("the story has no car for the player")?.clone();
                self.traffic.lock = d.play.lock().cloned();
                d.border = Border::default();
                self.choose(t.model, 0)?;
                self.put(t.at, t.heading.to_degrees())?;
                self.car.vel = t.vel;
                self.know();
                if let Some(Event::Campaign(d)) = &mut self.playing.event {
                    d.play.begin();
                }
            }
            Phase::Over => {
                self.camera = d.camera.unwrap_or(self.camera);
                self.playing.event = None;
                self.toast = ("The story goes no further yet".into(), 5.);
            }
            _ => {}
        }
        Ok(())
    }

    /// Good driving earns nothing: in the prologue of the story, and with two players (splitscreenlaunch.lua)
    pub fn unpaid(&self) -> bool {
        self.local.is_some() || matches!(&self.playing.event, Some(Event::Campaign(d)) if !d.play.pays)
    }
    /// The picture as the mission wants it: its own look, by day and dry, whatever was chosen for free driving. Called once a
    /// picture. False: the player's own weather
    pub fn mission_weather(&mut self) -> bool {
        let mood = match &self.playing.event { Some(Event::Campaign(d)) => d.play.mood, _ => None };
        let Some(mood) = mood.filter(|_| self.studio.is_none() && self.photo.is_none()) else {
            if std::mem::take(&mut self.playing.dressed) && self.studio.is_none() { self.screen.look = self.looks.style(); }
            return false;
        };
        self.playing.dressed = true;
        self.screen.sun = None;
        self.screen.look = dsf::render::Style { mood, hour: 0, ..self.screen.look.with_weather(0) };
        true
    }
    /// The part of the city that is open: only missions of the story close any of it
    /// A mission that shows only the small map
    pub fn bare(&self) -> bool {
        matches!(&self.playing.event, Some(Event::Campaign(d)) if d.play.bare())
    }
    pub fn lock(&self) -> Option<&std::sync::Arc<Lock>> {
        match &self.playing.event {
            Some(Event::Campaign(d)) => d.play.lock(),
            _ => None,
        }
    }
    /// Is this place in the open part?
    pub fn opened(&self, p: V3) -> bool {
        self.lock().is_none_or(|l| l.room(p) > 0.)
    }
    /// May the player go to what stands there: garages, tokens, other things to do. Not while an event runs
    pub fn leads(&self, p: V3) -> bool {
        !self.in_event() && self.opened(p)
    }
    /// The buttons of the game's pause menu for what is being played (setPauseMenu)
    pub fn pause_layout(&self) -> u32 {
        use dsf::scenes::{ACTIVITY, DARE, FREE, STORY};
        match &self.playing.event {
            Some(Event::Campaign(_)) => STORY,
            Some(Event::Checkpoint(_)) => ACTIVITY,
            None if self.in_mission() => DARE,
            None => FREE,
        }
    }
    /// The pause menu, with the rows for what is being played
    pub fn pause(&mut self) {
        if self.net.is_some() || self.local.is_some() { self.menu.show(Page::Split); return; }
        self.menu.layout = self.pause_layout();
        self.menu.show(Page::Main);
    }
    /// What runs begins again: the mission, the activity, the dare
    pub fn restart_event(&mut self) -> Res<()> {
        self.menu.open = false;
        match &self.playing.event {
            Some(Event::Campaign(d)) => self.story_step(d.play.step, false),
            Some(Event::Checkpoint(_)) => {
                self.blue_begin();
                Ok(())
            }
            None => self.dare_now().map_or(Ok(()), |id| self.start_dare(id)),
        }
    }
    /// The pink barriers that are seen from here
    pub(super) fn border_lights(&self, (eye, at, fov): (V3, V3, f64), depth: Option<u32>) {
        let (Some(lock), Some(art)) = (self.lock(), &self.playing.walls) else { return };
        let all = lock.shown(eye);
        if all.is_empty() {
            return;
        }
        let (w, h) = self.screen.desk();
        let roll = if self.eyes.is_some() { 0. } else { self.screen.roll };
        let cam = tilted(eye, at, fov.to_radians(), w as f64 / h as f64, dsf::render::NEAR, roll);
        self.hud.walls(art, &all, &cam, depth);
    }
    /// How black the picture is at the edge of the open part
    pub fn border_dark(&self) -> f64 {
        match &self.playing.event {
            Some(Event::Campaign(d)) => d.border.dark(),
            _ => 0.,
        }
    }
    /// 0x7A83D0: who leaves the open part comes back on the street, the other way round. What is broken stays broken
    fn story_edge(&mut self, d: &mut Drama) {
        let Some(lock) = d.play.lock().cloned() else { return };
        if d.play.phase != Phase::Drive {
            return;
        }
        match d.border.step(&lock, self.car.pos, self.car.heading(), STEP) {
            Crossed::Nothing => {}
            Crossed::Begins => {
                self.unhurt = self.unhurt.max(dsf::righting::SAFE);
                self.toast = (self.playing.word(RETURNS), 2.);
                self.play(dsf::sound::RETURNS);
            }
            Crossed::Back(out) => {
                let free = |p: V3| !self.traffic.cars.iter().any(|c| len(sub(c.pos, p)) < ROOM);
                let long = self.car.hi[2] - self.car.lo[2];
                let street = self.roads.as_ref().and_then(|r| lock.back(out, long, r, &free));
                if let Some((at, heading)) = street.or_else(|| d.border.good()) {
                    self.car.place(&*self.world, at, heading);
                    self.restart();
                    self.look.reset();
                    self.stays();
                }
            }
        }
    }

    fn leave_scene(&mut self, clean: bool) {
        if let Some(s) = &self.sound {
            s.film(vec![]);
        }
        self.unshow();
        self.props.show(&[]);
        self.clean = clean;
        self.camera = 0;
    }

    pub fn story_frame(&mut self, dt: f64) {
        let Some(mut event) = self.playing.event.take() else { return };
        let Event::Campaign(d) = &mut event else {
            self.playing.event = Some(event);
            return;
        };
        let clean = d.clean;
        let result = (|| -> Res<bool> {
            d.elapsed += dt;
            if d.elapsed < d.play.film.long() {
                let (w, h) = self.screen.desk();
                self.show(&d.play.film, d.elapsed, w as f64 / h.max(1) as f64)?;
                if self.stage.movie.is_some() && !d.speaking {
                    self.scene_audio()?;
                    d.speaking = true;
                } else if self.stage.movie.is_none() && d.speaking {
                    if let Some(s) = &self.sound {
                        s.film(vec![]);
                    }
                    d.speaking = false;
                }
                return Ok(false);
            }
            self.leave_scene(clean);
            d.play.shown()?;
            Ok(true)
        })();
        let result = result.and_then(|over| {
            self.playing.event = Some(event);
            if over { self.story_goes() } else { Ok(()) }
        });
        if let Err(e) = result {
            self.playing.event = None;
            self.leave_scene(clean);
            self.broken(&e);
        }
    }

    pub(super) fn quit_event(&mut self) {
        let event = self.playing.event.take();
        if let Some(Event::Checkpoint(a)) = event {
            self.leave_blue(a);
            return;
        }
        if let Some(Event::Campaign(mut d)) = event {
            if d.play.phase == Phase::Scene {
                self.leave_scene(d.clean);
            }
            self.camera = d.camera.unwrap_or(self.camera);
            // its cars drive on as traffic
            for a in d.play.cast.drain(..) {
                self.story_leaves(a.id, true);
            }
        }
    }
    fn story_leaves(&mut self, id: u64, stays: bool) {
        if !stays {
            self.traffic.release(id);
            self.hurt.remove(&id);
        } else if let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == id) {
            o.free();
        }
    }
    /// Cars of the scripts come into the traffic, and go
    fn story_cast(&mut self, play: &mut Campaign) -> Res<()> {
        for (a, stays) in play.gone() {
            self.story_leaves(a.id, stays);
        }
        for t in play.fresh() {
            let kind = self.kind(t.model, 0)?;
            let drive = self.makes[kind].0.clone();
            self.traffic.learn(kind, &drive);
            let roads = self.roads.as_ref().ok_or("no streets")?;
            let z = [t.heading.sin(), 0., t.heading.cos()];
            let id = self.traffic.adopt(roads, &*self.world, (kind, 0, traffic::size(&drive)), t.at, z, t.vel, vec![], false);
            play.join(&t, id, Vehicle::new(&drive, &*self.world), &self.world);
            if let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == id) {
                o.led = true;
            }
        }
        Ok(())
    }
    /// One step of the physics for them, as for a police car (patrol.rs)
    fn story_drive(&mut self, play: &mut Campaign) {
        for a in &play.cast.iter().map(|a| a.id).collect::<Vec<_>>() {
            if let Some(o) = self.traffic.cars.iter().find(|o| o.id == *a) {
                let (push, turn) = o.shoved();
                play.pushed(*a, push, turn);
            }
        }
        play.drive(&self.world, &self.car);
        for a in &play.cast {
            let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == a.id) else { continue };
            let told = play.told(a.uid);
            let c = &a.car;
            if !told.is_some_and(|t| t.safe) {
                for b in &c.blows {
                    let way = add(add(mulk(c.x, b.1[0]), c.y, b.1[1]), c.z, b.1[2]);
                    o.hurt(c.world(add(b.0, c.com, -1.)), way, b.2 * 0.5, b.3);
                }
            }
            let up = self.kinds[o.model].1.hub_y - o.size.wheel;
            o.lead(c, up, a.input);
            o.siren = told.filter(|t| t.siren).map(|_| o.siren.unwrap_or(0.) + STEP);
        }
    }

    pub fn story_lost(&self) -> bool {
        matches!(&self.playing.event, Some(Event::Campaign(d)) if d.play.phase == Phase::Lost)
    }

    pub fn event_key(&mut self, key: u16) -> bool {
        if self.contest_key(key) { return true; }
        if self.net.is_some() || self.local.is_some() { return false; }
        if !self.in_event() {
            return self.controls.is(Action::Hint, key) && self.focus_blue();
        }
        if key == key::ESC || self.controls.is(Action::Pause, key) {
            // while it is played the pause menu comes; questions, results and the film are left
            if !self.blue_wait() && !self.in_intro() {
                return false;
            }
            self.quit_event();
            return true;
        }
        if self.blue_key(key) {
            return true;
        }
        let focus = self.controls.is(Action::Hint, key);
        if self.story_lost() {
            if focus || matches!(key, key::ENTER | key::ENTER2) {
                if let Some(Event::Campaign(d)) = &self.playing.event {
                    let step = d.play.step;
                    if let Err(e) = self.story_step(step, false) {
                        self.quit_event();
                        self.broken(&e);
                    }
                }
            }
            return true;
        }
        if self.in_intro() {
            if focus || matches!(key, key::ENTER | key::ENTER2) {
                self.story_frame(f64::INFINITY);
            }
            return true;
        }
        let held = matches!(&self.playing.event, Some(Event::Campaign(d)) if d.camera.is_some());
        focus || self.controls.is(Action::Shift, key) || held && self.controls.is(Action::View, key)
    }

    pub fn event_damage(&self) -> f64 {
        match &self.playing.event {
            Some(Event::Campaign(d)) => d.play.seat().map_or(1., |t| if t.safe { 0. } else { t.scale }),
            Some(Event::Checkpoint(a)) => a.trial.spawn.damage_scale,
            None => 1.,
        }
    }
    pub fn event_input(&mut self, input: Input) -> Input {
        match &mut self.playing.event {
            Some(Event::Campaign(d)) => {
                let input = d.play.input(&self.car, input);
                if d.border.busy() { Input::default() } else if d.play.bare() { Input { boost: false, ram: false, ..input } } else { input }
            }
            Some(Event::Checkpoint(a))
                if a.trial.score.locked
                    || a.preview.is_some()
                    || a.trial.score.result.is_some() =>
            {
                Input {
                    hand: true,
                    ..Default::default()
                }
            }
            _ => input,
        }
    }
    /// For scripts of play.rs: drives along the roads of the card
    pub fn event_guide(&mut self, top: f64) -> Res<Input> {
        match (&mut self.playing.event, &self.roads) {
            (Some(Event::Campaign(d)), _) => Ok(d.play.guide(&self.car, top)),
            (Some(Event::Checkpoint(a)), Some(r)) => a.trial.guide(r, &self.car, top),
            _ => Ok(Input::default()),
        }
    }
    /// For scripts of play.rs: 42 m before the nearest pink barrier, towards it at so many m/s
    pub fn to_edge(&mut self, speed: f64) -> Res<()> {
        let lock = self.lock().cloned().ok_or("edge: the whole city is open")?;
        let roads = self.roads.as_ref().ok_or("no streets")?;
        let (at, heading) = lock.back(self.car.pos, 70., roads, &|_| true).ok_or("edge: no street at the barrier")?;
        self.car.place(&*self.world, at, heading + 180.);
        self.car.vel = mulk(self.car.z, speed);
        self.car.rolling(speed, 1);
        self.restart();
        self.stays();
        Ok(())
    }
    /// For scripts of play.rs: what the event at hand says
    pub fn event_now(&self, what: &str) -> Option<f64> {
        let yes = |b: bool| b as u8 as f64;
        let blue = match &self.playing.event {
            Some(Event::Checkpoint(a)) => Some(a),
            _ => None,
        };
        let score = blue.map(|a| a.trial.score).unwrap_or_default();
        Some(match what {
            "event" => yes(self.in_event()),
            "intro" => yes(self.in_intro()),
            "asks" => yes(blue.is_some_and(|a| a.preview.is_some())),
            "countdown" => yes(score.locked),
            "passed" => score.passed as f64,
            "gates" => score.total as f64,
            "points" => score.points as f64,
            // 0 still going, 1 won, 2 lost
            "result" => match score.result {
                None => 0.,
                Some(End::Won(_)) => 1.,
                Some(_) => 2.,
            },
            "activities" => self.goals.got.activities.len() as f64,
            "story" => self.goals.got.story as f64,
            "step" => match &self.playing.event {
                Some(Event::Campaign(d)) => d.play.step as f64,
                _ => 0.,
            },
            "cast" => match &self.playing.event {
                Some(Event::Campaign(d)) => d.play.cast.len() as f64,
                _ => 0.,
            },
            "mood" => self.screen.look.mood as f64,
            "hour" => self.screen.look.hour as f64,
            "weather" => self.screen.look.sort() as f64,
            "pays" => yes(!self.unpaid()),
            // light trails of the cars he is after, and how long the first is
            "streaks" => match &self.playing.event { Some(Event::Campaign(d)) => d.beams.len() as f64, _ => 0. },
            "streak" => match &self.playing.event { Some(Event::Campaign(d)) => d.beams.first().map_or(0., |b| b.1[0].line().collect::<Vec<_>>().windows(2).map(|w| len(sub(w[1], w[0]))).sum()), _ => 0. },
            "lost" => yes(self.story_lost()),
            "reason" => match &self.playing.event {
                Some(Event::Campaign(d)) if d.play.phase == Phase::Lost => d.play.reason as f64,
                _ => 0.,
            },
            "bars" => yes(!self.bare()),
            "prompt" => match &self.playing.event {
                Some(Event::Campaign(d)) => d.play.prompt as f64,
                _ => 0.,
            },
            // beside the instruments: a board, a line under the map, the card of the end (1 won, 2 lost), 3 2 1
            "board" => yes(self.menu.duty.now.board.is_some()),
            "word" => yes(self.menu.duty.now.word.is_some()),
            "end" => self.menu.duty.now.end.as_ref().map_or(0., |e| if e.won { 1. } else { 2. }),
            "starts" => self.menu.duty.now.starts.unwrap_or(0.),
            "camera" => self.camera as f64,
            // metres to the edge of the open part, below 0 outside; without a lock the whole city is open
            "room" => self.lock().map_or(f64::INFINITY, |l| l.room(self.car.pos)),
            "returning" => yes(self.border_dark() > 0.),
            // cars on streets that are closed
            "strays" => self.lock().map_or(0., |l| self.traffic.cars.iter().filter(|c| c.road().is_some_and(|r| !l.opens(r))).count() as f64),
            _ => return None,
        })
    }
    pub(super) fn event_step(&mut self, input: Input, met: Vec<Blow>) {
        self.traffic.shocks.clear();
        let p = &mut self.playing;
        if self.id != p.car || len(sub(self.car.pos, p.was)) > MOVED {
            self.quit_event();
            return;
        }
        p.was = self.car.pos;
        let at = At::of(&self.car, self.damage.total, None, None);
        match p.event.take() {
            Some(Event::Campaign(mut d)) => {
                let over = self.story_moves(&mut d.play, &at, input, met);
                self.story_beams(&mut d);
                self.story_edge(&mut d);
                if d.play.eyes && d.camera.is_none() {
                    d.camera = Some(self.camera);
                    self.camera = if self.seat.is_none() { 1 } else { 3 };
                } else if !d.play.eyes {
                    self.camera = d.camera.take().unwrap_or(self.camera);
                }
                self.playing.event = Some(Event::Campaign(d));
                if let Err(e) = over.and_then(|_| self.story_goes()) {
                    self.quit_event();
                    self.broken(&e);
                }
            }
            other => {
                p.event = other;
                self.blue_step(&at);
            }
        }
    }
    /// Trails behind the lamps of the cars that the scripts gave one
    fn story_beams(&self, d: &mut Drama) {
        use dsf::target::{glow, lamps, Long};
        let play = &d.play;
        d.beams.retain(|b| play.cast.iter().any(|a| a.uid == b.0) && play.told(b.0).is_some_and(|t| t.beam.is_some()));
        for a in &play.cast {
            let Some(t) = play.told(a.uid) else { continue };
            let Some([r, g, b, clear, long, style]) = t.beam else { continue };
            let Some(kind) = self.kinds.iter().position(|k| k.0 == t.model) else { continue };
            let k = d.beams.iter().position(|b| b.0 == a.uid).unwrap_or_else(|| { d.beams.push((a.uid, Default::default(), [0.; 4])); d.beams.len() - 1 });
            let (long, shine) = if style == 2. { (Long::Seconds(long), 1.) } else { (Long::Metres(long), glow(a.car.speed())) };
            for (q, lamp) in d.beams[k].1.iter_mut().zip(lamps(&self.makes[kind].0)) { q.step(a.car.world(add(lamp, a.car.com, -1.)), long, STEP); }
            d.beams[k].2 = [r, g, b, if clear > 0. { shine } else { 0. }];
        }
    }
    pub(super) fn story_trails(&self, eye: V3) -> Vec<(V3, [f64; 4])> {
        let mut out = vec![];
        if let Some(Event::Campaign(d)) = &self.playing.event {
            for (_, two, c) in &d.beams { for q in two { super::target::ribbon(&q.shown(), [c[0], c[1], c[2]], c[3] * super::target::SHINE, eye, &mut out); } }
        }
        out
    }
    fn story_moves(&mut self, play: &mut Campaign, at: &At, input: Input, met: Vec<Blow>) -> Res<()> {
        if play.phase != Phase::Drive {
            return Ok(());
        }
        self.story_cast(play)?;
        self.story_drive(play);
        let mut blows = Blow::walls(&self.car);
        blows.extend(met.into_iter().map(|mut b| {
            if let Some((id, _)) = &mut b.car {
                if let Some(a) = play.cast.iter().find(|a| a.id == *id) {
                    *id = CAST + a.uid as u64;
                }
            }
            b
        }));
        let hurt = &self.hurt;
        play.step(STEP, at, input, self.look.back, &blows, &|id| hurt.get(&id).map_or(0., |d| d.total))?;
        if let Some(v) = play.kick.take() {
            self.car.vel = v;
            self.car.rolling(self.car.speed(), 1);
        }
        let done = play.step - 1;
        if done > self.goals.got.story {
            self.goals.got.story = done;
            self.write_goals();
        }
        if play.phase != Phase::Drive {
            for (a, stays) in play.cast.drain(..).map(|a| (a, play.phase == Phase::Over)).collect::<Vec<_>>() {
                self.story_leaves(a.id, stays);
            }
        }
        Ok(())
    }
}
