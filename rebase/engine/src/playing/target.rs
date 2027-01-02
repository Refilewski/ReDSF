//! Tag and Trail Blazer of split screen in the city: the car everybody is after, its light trails and its sign. The rules are
//! in `dsf::target`, the courses are the game's. Ours: how fast that car drives, how wide a trail is, and that a wrecked
//! driver gets his car back (the game has Shift for it). Not there yet: the time of day, the colours on the players' cars.
use super::*;
use crate::menu::{Board, Duty, EndCard};
use dsf::{missions::{chauffeur::{Chauffeur, Course}, markers::{facing, Shown}}, police::Cop, target::{self, Case, Mode, News, Now, Target, Trail}};

/// Nobody has it, the first driver, the second one (onlinemodesettings.lua)
const RED: V3 = [0.8039, 0.1451, 0.1961];
const SIDES: [V3; 2] = [[0.2235, 0.5882, 0.7686], [1., 0.698, 0.]];
/// m/s at most
const FAST: f64 = 27.;
/// So near to a driver it is among the cars of the city
const NEAR: f64 = 250.;
/// Measured on the user's picture of the prison van in the original: about 3 pixels beside a van of 55
const WIDE: f64 = 0.11;
/// How much of what is behind a whole trail covers: by eye
pub(super) const SHINE: f64 = 0.85;
/// Of the sign over the car (`radius` in the scripts)
const RADIUS: f64 = 45.;
const TOOK: u32 = 245814;
const LOST: u32 = 246717;

pub struct Hunted {
    pub rules: Target,
    course: usize,
    /// The car of the game. None: one of the drivers has the tag
    lead: Option<(Cop, Chauffeur)>,
    kind: usize,
    /// Its way, for Trail Blazer; in Tag it goes where it likes
    line: Vec<V3>,
    to: V3,
    /// It has come from the start to its way
    near: bool,
    trails: [Trail; 2],
    /// How strong they shine
    glow: f64,
    /// Of each driver, since he was wrecked
    wreck: [f64; 2],
    beat: usize,
}

fn case(c: &Vehicle) -> Case {
    let (l, h) = c.shell;
    Case { at: c.world(mulk(add(l, h, 1.), 0.5)), axes: [c.x, c.y, c.z], half: mulk(sub(h, l), 0.5) }
}

/// A strip that turns its face to the eye and fades to its end
pub(super) fn ribbon(all: &[V3], c: V3, shine: f64, eye: V3, out: &mut Vec<(V3, [f64; 4])>) {
    if shine <= 0. { return; }
    let n = all.len().max(2) - 1;
    let edge = |i: usize| {
        let (a, b) = (all[i.saturating_sub(1)], all[(i + 1).min(all.len() - 1)]);
        let side = cross(sub(b, a), sub(eye, all[i]));
        let side = if len(side) > 1e-6 { mulk(norm(side), WIDE / 2.) } else { [0.; 3] };
        let k = i as f64 / n as f64;
        (add(all[i], side, 1.), add(all[i], side, -1.), [c[0], c[1], c[2], shine * (1. - k * k)])
    };
    for i in 1..all.len() {
        let ((a, b, c0), (d, e, c1)) = (edge(i - 1), edge(i));
        out.extend([(a, c0), (b, c0), (d, c1), (d, c1), (b, c0), (e, c1)]);
    }
}

impl Game {
    /// course: the number of the game; None: drawn
    pub fn target_start(&mut self, mode: Mode, course: Option<usize>) -> Res<()> {
        if self.local.is_none() { return Err(dsf::lang::say("Split screen requires free play")); }
        let all = mode.courses();
        let n = course.unwrap_or_else(|| all[((self.rnd.next() * all.len() as f64) as usize).min(all.len() - 1)]);
        if !all.contains(&n) { return Err("there is no such course".into()); }
        self.contest_end();
        self.open_dares()?;
        let kind = self.kind(mode.car(), 0)?;
        let [file, start, way] = mode.names(n);
        let (m, roads) = (self.playing.missions.as_mut().ok_or("no scripts")?, self.roads.as_ref().ok_or("no roads")?);
        let (places, _) = m.course_line(roads, "scriptssplitscreen", &file, &start)?;
        let [(at, heading), (ahead, to), ..] = places[..] else { return Err("a course without a start".into()) };
        let (gates, mut line) = if way.is_empty() { (vec![], vec![]) } else { m.course_line(roads, "scriptssplitscreen", &file, &way)? };
        // the way ends where it began: round and round
        if !line.is_empty() { let once = line.clone(); for _ in 0..5 { line.extend(&once); } }
        self.grid(at, heading, Some(target::CARS))?;
        let z = [to.sin(), 0., to.cos()];
        self.traffic.cars.retain(|c| len(sub(c.pos, ahead)) > 15.);
        let mut car = Vehicle::new(&self.makes[kind].0, &*self.world);
        car.place(&*self.world, ahead, to.to_degrees());
        let id = self.target_shown(kind, mode, &car).ok_or("no roads")?;
        dsf::log::note(&format!("{}: course {n}", mode.title()));
        self.target = Some(Box::new(Hunted { rules: Target::new(mode), course: n, kind, lead: Some((Cop::new(id, car), Chauffeur::default())), line, near: gates.is_empty(), to: gates.first().map_or(add(ahead, z, 250.), |g| g.0), trails: Default::default(), glow: 0., wreck: [0.; 2], beat: 0 }));
        self.tell(0, mode.order());
        self.tell(1, mode.order());
        Ok(())
    }

    /// That car among the others of the city
    fn target_shown(&mut self, kind: usize, mode: Mode, car: &Vehicle) -> Option<u64> {
        let drive = &self.makes[kind].0;
        let size = traffic::size(drive);
        let paint = self.kinds[kind].1.paints.len().saturating_sub(1).min((mode == Mode::Tag) as usize);
        let at = add(car.world(mulk(car.com, -1.)), car.y, self.kinds[kind].1.hub_y - size.wheel);
        let id = self.traffic.adopt(self.roads.as_ref()?, &*self.world, (kind, paint, size), at, car.z, car.vel, vec![], false);
        // nobody pushes the one that leads (setInfiniteMass)
        if let Some(o) = self.traffic.cars.last_mut() { o.led = true; if mode == Mode::Trail { o.size.mass *= 1000.; } }
        Some(id)
    }

    pub(super) fn target_end(&mut self) {
        let Some(t) = self.target.take() else { return };
        if let Some((c, _)) = t.lead { self.let_go(c.id); }
    }
    fn let_go(&mut self, id: u64) {
        let Some(o) = self.traffic.cars.iter_mut().find(|o| o.id == id) else { return };
        o.size.mass = traffic::size(&self.makes[o.model].0).mass;
        o.free();
    }

    pub(super) fn tell(&mut self, k: usize, id: u32) {
        let text = (self.playing.word(id), dsf::splitui::PROMPT);
        if k == self.is_second() as usize { self.toast = text; } else if let Some(l) = &mut self.local { l.driver.toast = text; }
    }

    /// After both cars have moved
    pub(super) fn target_step(&mut self) {
        let Some(mut t) = self.target.take() else { return };
        self.target_go(&mut t);
        self.target = Some(t);
    }
    fn target_go(&mut self, t: &mut Hunted) {
        self.target_drive(t);
        let Some(l) = &mut self.local else { return };
        // a wreck stands for a while, then it is whole again
        for (k, d) in [&mut self.damage, &mut l.driver.damage].into_iter().enumerate() {
            t.wreck[k] = if d.total >= 1. { t.wreck[k] + STEP } else { 0. };
            if t.wreck[k] >= target::MEND { d.repair(); t.wreck[k] = 0.; }
        }
        let wrecked = t.wreck.map(|w| w > 0.);
        let both = [case(&self.car), case(&l.driver.car)];
        let near = match t.rules.mode {
            Mode::Tag => {
                let holder = match t.rules.owner { Some(k) => both[k], None => match &t.lead { Some(q) => case(&q.0.car), None => return } };
                [0, 1].map(|k| t.rules.owner != Some(k) && target::touch(&both[k], &holder))
            }
            Mode::Trail => {
                t.beat += 1;
                if t.beat % 3 == 0 { for q in &mut t.trails { q.meets(&both); } }
                [0, 1].map(|k| t.trails.iter().any(|q| q.cut.is_some_and(|c| c.0 == k)))
            }
        };
        for n in t.rules.step(Now { near, wrecked }, STEP) {
            let sound = match n {
                News::Go => None,
                News::Point(_) => Some("HUD_Online_TagScore_Player_OneShot"),
                News::Took(k, from) => {
                    if from.is_none() { if let Some((c, _)) = t.lead.take() { self.let_go(c.id); } }
                    for q in &mut t.trails { q.clear(); }
                    self.tell(k, TOOK);
                    if let Some(f) = from { self.tell(f, LOST); }
                    Some("MP_Player_Positive")
                }
                News::Into(_) => Some("HUD_Online_TrailBlazer_EnterStream"),
                News::OutOf(_) => Some("HUD_Online_TrailBlazer_ExitStream"),
                News::Over(_) => Some("HUD_Gen_Positive"),
            };
            if let (Some(name), Some(s)) = (sound, &self.sound) { s.ui(dsf::wwise::hash(name)); }
        }
        // the trail comes from the car that has the tag
        let Some(l) = &self.local else { return };
        let (car, drive) = match (t.rules.owner, &t.lead) {
            (Some(0), _) => (&self.car, &self.drive),
            (Some(_), _) => (&l.driver.car, &l.driver.drive),
            (None, Some((c, _))) => (&c.car, &self.makes[t.kind].0),
            _ => return,
        };
        let long = t.rules.mode.long();
        for (q, lamp) in t.trails.iter_mut().zip(target::lamps(drive)) { q.step(car.world(add(lamp, car.com, -1.)), long, STEP); }
        t.glow = if matches!(long, target::Long::Metres(_)) { target::glow(car.speed()) } else { 1. };
    }

    /// The car of the game one step on
    fn target_drive(&mut self, t: &mut Hunted) {
        let eyes = [self.car.pos, self.local.as_ref().map_or(self.car.pos, |l| l.driver.car.pos)];
        let trail = t.rules.mode == Mode::Trail;
        let Some((c, hands)) = &mut t.lead else { return };
        // the traffic forgets who is far away from both; this one drives on and is seen again when they come near
        if !self.traffic.cars.iter().any(|o| o.id == c.id) && eyes.iter().any(|e| len(sub(*e, c.car.pos)) < NEAR) {
            if let Some(id) = self.target_shown(t.kind, t.rules.mode, &c.car) { c.id = id; }
        }
        let Some(roads) = &self.roads else { return };
        let mut seen = self.traffic.cars.iter_mut().find(|o| o.id == c.id);
        let dead = !trail && self.hurt.get(&c.id).is_some_and(|d| d.total >= 1.);
        if let Some(o) = seen.as_ref().filter(|_| !trail) { let (push, turn) = o.shoved(); c.car.vel = add(c.car.vel, push, 1.); c.car.ang = add(c.car.ang, c.car.y, turn); }
        let input = if t.rules.held() || t.rules.ended.is_some() || dead { Input { hand: true, ..Default::default() } } else {
            t.near |= len(sub(t.to, c.car.pos)) < 20.;
            // in Tag on along the streets: near a place it looks for the next one ahead
            if !trail && len(sub(t.to, c.car.pos)) < 90. {
                let (s, k) = ((self.rnd.next() - 0.5) * 2.).sin_cos();
                let z = c.car.z;
                t.to = add(c.car.pos, norm([z[0] * k + z[2] * s, 0., z[2] * k - z[0] * s]), 350.);
            }
            hands.drive(roads, &c.car, if trail && t.near { Course::Along(1, &t.line) } else { Course::To(t.to) }, FAST)
        };
        c.over = if c.car.y[1] < 0.4 { c.over + STEP } else { 0. };
        if c.over > 3. { c.car.flip(&*self.world); c.over = 0.; }
        c.car.step(&*self.world, input);
        if let Some(o) = &mut seen { o.lead(&c.car, self.kinds[o.model].1.hub_y - o.size.wheel, input); }
    }

    /// Whose sign it is, his car and how high it is
    fn hunted(&self) -> Option<(Option<usize>, &Vehicle, f64)> {
        let t = self.target.as_ref().filter(|t| t.rules.ended.is_none())?;
        let (c, drive) = match t.rules.owner {
            Some(k) if k == self.is_second() as usize => (&self.car, &self.drive),
            Some(_) => { let d = &self.local.as_ref()?.driver; (&d.car, &d.drive) }
            None => (&t.lead.as_ref()?.0.car, &self.makes[t.kind].0),
        };
        Some((t.rules.owner, c, drive.max[1]))
    }
    fn target_colour(&self) -> V3 {
        let Some(t) = &self.target else { return RED };
        t.rules.owner.filter(|k| t.wreck[*k] <= 0.).map_or(RED, |k| SIDES[k])
    }
    /// The sign over it, drawn over everything and always of one size: `radius` units of the page of 1280 x 720
    pub(super) fn target_sign(&self, (eye, to, fov): (V3, V3, f64), tall: f64) -> Option<Shown> {
        let (owner, c, top) = self.hunted()?;
        if owner == Some(self.is_second() as usize) { return None; }
        let look = norm(sub(to, eye));
        let at = add(c.world(mulk(c.com, -1.)), [0., top + 1., 0.], 1.);
        let far = dot(sub(at, eye), look);
        if far < 1. { return None; }
        // a unit of the page as large as it is that far away
        let page = self.local.as_ref().filter(|_| self.panels_on()).map_or(dsf::hud::unit(self.screen.w, self.screen.h, None), |l| dsf::splitui::Panels::unit(l.window));
        let size = RADIUS * page / tall.max(1.) * 2. * (fov.to_radians() / 2.).tan() * far;
        let c = self.target_colour();
        Some(Shown { gadget: self.target.as_ref()?.rules.mode.signs()[0], axes: facing(look, [size; 3]), at: add(at, [0., size / 2., 0.], 1.), colour: [c[0], c[1], c[2], 1.] })
    }
    /// On the map: where it points, and its sign
    #[allow(clippy::type_complexity)]
    pub(super) fn target_spots(&self) -> Vec<(i32, V3, f64, [f64; 4], Option<V3>)> {
        let Some((owner, car, _)) = self.hunted() else { return vec![] };
        let Some(t) = self.target.as_ref().filter(|_| owner != Some(self.is_second() as usize)) else { return vec![] };
        let c = self.target_colour();
        let c = [c[0], c[1], c[2], 1.];
        vec![(257, car.pos, 40., c, Some(car.z)), (t.rules.mode.signs()[1], car.pos, 40., c, None)]
    }
    /// Both trails as strips towards the eye: three corners a triangle, place and colour
    pub(super) fn target_trails(&self, eye: V3) -> Vec<(V3, [f64; 4])> {
        let Some(t) = &self.target else { return self.story_trails(eye) };
        let own = self.target_colour();
        let mut out = vec![];
        for q in &t.trails {
            let c = match q.cut { Some((k, ..)) if t.rules.mode == Mode::Trail => SIDES[k], _ => own };
            ribbon(&q.shown(), c, SHINE * t.glow, eye, &mut out);
        }
        out
    }

    pub(super) fn target_input(&self, input: Input) -> Input {
        let Some(t) = &self.target else { return input };
        if t.rules.held() { Input { hand: true, ..Default::default() } } else { Input { ram: false, ..input } }
    }
    pub(super) fn target_over(&self) -> Option<Mode> { self.target.as_ref().filter(|t| t.rules.ended.is_some()).map(|t| t.rules.mode) }

    /// Our own board, when the page of the game cannot be read
    pub(super) fn target_duty(&self) -> Option<Duty> {
        let r = &self.target.as_ref()?.rules;
        if self.paneled() { return Some(Duty::default()); }
        let me = self.is_second() as usize;
        let mut d = Duty::default();
        let text = format!("{} : {}", r.score[me], r.score[1 - me]);
        if let Some((k, _)) = r.ended {
            d.end = Some(EndCard { won: k == me, title: if k == me { "You won" } else { "You lost" }.into(), text, pays: 0, keys: self.two_keys("Play again", "Leave") });
            return Some(d);
        }
        d.starts = (r.clock < 1.).then_some(1. - r.clock);
        d.board = Some(Board { title: r.mode.title().into(), text, left: None, count: Some((r.score[me] as usize, target::LIMIT as usize)), bar: Some((r.score[me] as f64 / target::LIMIT as f64, false)), ..Default::default() });
        Some(d)
    }

    pub fn target_now(&self, what: &str) -> Option<f64> {
        let Some(t) = &self.target else { return (what == "on").then_some(0.) };
        let r = &t.rules;
        let lead = t.lead.as_ref().map(|q| &q.0.car);
        Some(match what {
            "on" => 1.,
            "course" => t.course as f64,
            "held" => r.held() as u8 as f64,
            "score" => r.score[0] as f64,
            "score2" => r.score[1] as f64,
            // 0: the car of the game
            "owner" => r.owner.map_or(0., |k| k as f64 + 1.),
            "inside" => r.inside[0] as u8 as f64,
            "inside2" => r.inside[1] as u8 as f64,
            "over" => r.ended.is_some() as u8 as f64,
            "won" => r.ended.map_or(0., |e| e.0 as f64 + 1.),
            "fast" => lead.map_or(0., |c| c.speed()),
            "far" => lead.map_or(0., |c| len(sub(c.pos, self.car.pos))),
            "line" => lead.map_or(0., |c| t.line.iter().map(|p| len(sub(*p, c.pos))).fold(999., f64::min)),
            "trail" => t.trails[0].points.back().map_or(0., |p| len(sub(*p, t.trails[0].lamp))),
            _ => return None,
        })
    }

    /// For scripts of play.rs: driver k so many metres behind the car everybody is after, at its speed
    pub fn target_behind(&mut self, k: usize, far: f64) -> Res<()> {
        let t = self.target.as_ref().ok_or("nothing to be behind")?;
        let Some((c, _)) = &t.lead else { return Err("it has been taken".into()) };
        let (pos, z, vel) = (c.car.pos, c.car.z, c.car.vel);
        if k == 1 { self.exchange(); }
        self.car.place(&*self.world, add(pos, z, -far), z[0].atan2(z[2]).to_degrees());
        self.car.vel = vel;
        self.car.rolling(len(vel), 2);
        self.restart();
        if k == 1 { self.exchange(); }
        Ok(())
    }
    /// The same: so many points for him
    pub fn target_points(&mut self, k: usize, n: u32) { if let Some(t) = &mut self.target { t.rules.score[k] = n; } }
}
