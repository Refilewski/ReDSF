//! One simulation. During a driver's turn the ordinary driving code sees that
//! driver's state. The inactive driver's fields live here, never a second city.
use crate::*;

macro_rules! driver {
    ($($field:ident: $ty:ty),* $(,)?) => {
        pub struct Driver { $(pub $field: $ty,)* }
        impl Driver {
            fn exchange(&mut self, g: &mut Game) {
                $(std::mem::swap(&mut self.$field, &mut g.$field);)*
            }
        }
    };
}

driver! {
    id: u32, body: usize, drive: data::Drive, seat: Option<Seat>, model: Model,
    large: bool, finer: Option<dsf::carmodel::Finer>, car: Vehicle, damage: Damage,
    boost: Boost, ram: Ram, towing: towing::Towing, crash: dsf::crash::Crash,
    stunts: dsf::stunts::Stunts, met: Vec<(u64, f64, V3, V3)>, jolt: f64,
    righting: dsf::righting::Righting, unhurt: f64, wreck: f64, brake: f64,
    honk: bool, wail: Option<f64>, blink: (i8, f64, f64), lit: bool,
    chase: Chase, shots: [Pose; 2], half: bool, camera: usize, look: Look,
    thrill: dsf::thrill::Thrill, held: (V3, V3, f64), halfway: (V3, V3, f64),
    sight: (V3, V3), tip: f64, toast: (String, f64),
}

pub struct Local {
    pub driver: Driver,
    pub views: views::Pair,
    /// The game's own page over both halves. None: it could not be read, ours are shown
    pub panels: Option<dsf::splitui::Panels>,
    /// The whole window, in pixels
    pub window: (i32, i32),
    pub input: Input,
    pub seats: seats::Seats,
    second: bool,
    // One active chase. Until it ends, its first offender remains the target.
    chase_second: bool,
}

impl Game {
    pub fn local_start(&mut self) -> Res<()> { self.local_begin(None) }
    /// panels: those that were there before
    pub fn local_begin(&mut self, panels: Option<dsf::splitui::Panels>) -> Res<()> {
        if self.local.is_some() { return Ok(()); }
        if self.net.is_some() || self.vr || self.in_event() || self.in_mission() || self.above.is_some() ||
            self.fly.is_some() || self.studio.is_some() || self.photo.is_some() {
            return Err(dsf::lang::say("Split screen requires free play"));
        }
        let c = self.garage.load(self.id, self.body)?;
        let mut car = Vehicle::new(&c.drive, &*self.world);
        car.player();
        // Keep both cars in the same lane. Avoid starting inside traffic.
        let gap = (self.car.hi[2] - self.car.lo[2] + 3.).max(8.);
        let at = [-1., 1., -2., 2.].into_iter().map(|k| add(self.car.pos, self.car.z, k * gap))
            .find(|p| self.world.ground(p[0], p[2], p[1] + 3.).is_some_and(|g| (g.h - p[1]).abs() < 4.) &&
                self.traffic.cars.iter().all(|o| len(sub(*p, o.pos)) > gap * 0.8))
            .ok_or_else(|| dsf::lang::say("No room for another car"))?;
        car.place(&*self.world, at, self.car.heading());
        let damage = Damage::new(&c.panels, &c.drive);
        let mut model = Model::load(&c, self.large)?;
        model.paint = (self.model.paint + 1) % model.paints.len().max(1);
        let driver = Driver {
            id: self.id, body: self.body, seat: c.seat(), drive: c.drive, model,
            large: self.large, finer: None, chase: Chase::new(&car),
            shots: [snap(&car, &damage), snap(&car, &damage)], car, damage,
            boost: Boost::of(self.boost.level), ram: Default::default(), towing: Default::default(),
            crash: Default::default(), stunts: Default::default(), met: vec![], jolt: 0.,
            righting: Default::default(), unhurt: 0., wreck: 0., brake: 0.,
            honk: false, wail: None, blink: (0, 0., 0.), lit: false,
            half: false, camera: 0, look: Default::default(), thrill: Default::default(),
            sight: (at, self.car.z), held: self.held, halfway: self.halfway,
            tip: 0., toast: Default::default(),
        };
        let views = views::Pair::new(self)?;
        let panels = panels.or_else(|| match data::need_game().and_then(|game| dsf::splitui::Panels::read(&game)) {
            Ok(p) => Some(p),
            Err(e) => { dsf::log::note(&format!("the panels of split screen: {e}")); None }
        });
        self.local = Some(Box::new(Local { panels, window: (0, 0), views, driver, seats: Default::default(), input: Input::default(), second: false, chase_second: false }));
        Ok(())
    }

    pub fn local_stop(&mut self) {
        if self.local.as_ref().is_some_and(|l| l.chase_second) { self.stand_down(); }
        self.contest_end();
        self.local = None;
        self.traffic.partner = None;
        self.city.partner = None;
        self.hud.display(None);
        self.hud.halved(None);
    }

    pub fn is_second(&self) -> bool { self.local.as_ref().is_some_and(|l| l.second) }

    pub(super) fn exchange(&mut self) {
        if let Some(mut l) = self.local.take() {
            l.driver.exchange(self);
            l.second = !l.second;
            self.local = Some(l);
        }
    }

    pub fn step(&mut self, input: Input) {
        if let Some(l) = &mut self.local {
            if !self.police.chase && self.police.told.is_none() { l.chase_second = false; }
        }
        let first = self.advance(self.contest_input(input));
        if let Some(second) = self.local.as_ref().map(|l| self.contest_input(l.input)) {
            self.exchange();
            let next = self.advance(if self.caught_here() { Input { hand: true, ..Default::default() } } else { second });
            if let Some(l) = &mut self.local { meet(&mut l.driver.car, &mut self.car); }
            self.contacts(next);
            self.exchange();
        }
        self.contacts(first);
        self.contest_step();
    }

    pub fn caught_here(&self) -> bool {
        self.police.told.is_some_and(|t| t.0 == dsf::police::News::Caught)
            && self.local.as_ref().is_none_or(|l| l.second == l.chase_second)
    }

    pub fn local_pursuit(&mut self) {
        // nobody is chased in a race, and Survival has its own police
        if self.contested() { self.met.clear(); return; }
        if let Some(l) = &mut self.local {
            if l.second && !self.police.chase && self.police.told.is_none() && !self.met.is_empty() {
                l.chase_second = l.second;
            }
            if l.chase_second != l.second {
                self.met.clear();
                if let Some(t) = &mut self.wail { *t += STEP; }
                return;
            }
        }
        self.pursue();
    }

    pub fn local_patrol(&mut self) {
        if self.survival_patrol() { return; }
        let other = self.local.as_ref().is_some_and(|l| l.chase_second);
        if other { self.exchange(); }
        self.patrol();
        if other { self.exchange(); }
    }
}

// Both collision queries see the pre-impact velocities and outlines. Each
// applies only its own share of the impulse, including its angular response.
fn meet(a: &mut Vehicle, b: &mut Vehicle) {
    if len(sub(a.pos, b.pos)) > a.hi[2] - a.lo[2] + b.hi[2] - b.lo[2] { return; }
    let outline = |c: &Vehicle| {
        let (l, h) = c.shell;
        hull([[l[0], l[2]], [h[0], l[2]], [h[0], h[2]], [l[0], h[2]]].map(|[x, z]| {
            let p = c.world([x, 0., z]); [p[0], p[2]]
        }).to_vec())
    };
    let (old, y, vel) = (outline(a), a.pos[1], a.vel);
    a.bump(&outline(b), b.pos[1] + b.lo[1], b.pos[1] + b.hi[1], b.vel, b.mass);
    b.bump(&old, y + a.lo[1], y + a.hi[1], vel, a.mass);
}
