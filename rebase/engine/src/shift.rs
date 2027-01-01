//! Shift: out of the car, up over the city and down into another one. Here is what needs neither the window nor the graphics card: the heights, the camera that flies, which car is meant, and hands for the car nobody drives. What it does to the game: above.rs.
//! Heights, speeds and distances are the game's (WORLD.md, "Shift"). How the camera gets there and back is ours.
use crate::{collision::{inside, Land}, math::*, roads::{right, Bow, Next, Roads}, traffic::{turn, Thing}, vehicle::{Input, Vehicle}};
use std::f64::consts::PI;

/// What a camera sees: from where, a point in the middle of the picture, vertical angle in degrees
pub type View = (V3, V3, f64);
/// up: metres above the ground, back: metres behind the place in the middle; near, far: a car so close to the middle of the picture is meant, and stays so until it is that far (0: too high to choose one)
pub struct Level { pub up: f64, pub back: f64, pub speed: f64, pub near: f64, pub far: f64 }
/// Read in the running game on 2026-12-28 (table at +0xB58 of `shift`: Height, DistanceFromTarget, angle) and measured there at seven places: the eye stands so high over the place in the middle and so far behind it (25, 100, 835 and 3100 m) and looks right at it. The angle of the game is across, on a 16:9 picture: 90, 65, 75 and 70 degrees.
/// The four that the single game opens. Its fifth one, at 75 m, stays shut there
/// Which of the game's heights these are, counted from 0
const GAME: [f64; 4] = [0., 2., 3., 4.];
pub const LEVELS: [Level; 4] = [
    Level { up: 6., back: 25., speed: 64.8208, near: 9.6, far: 19.2 }, Level { up: 380., back: 100., speed: 116.2304, near: 35., far: 50. },
    Level { up: 2000., back: 835.073, speed: 357.632, near: 0., far: 0. }, Level { up: 3500., back: 3100., speed: 1341.12, near: 0., far: 0. },
];
/// The same for all six heights of the game (0 is the car, 2 stays shut): metres, angle of view across a 16:9 picture [degrees], m/s
const TABLE: [(f64, f64, f64); 6] = [(0., 90., 64.8208), (6., 90., 64.8208), (75., 75., 71.5264), (380., 65., 116.2304), (2000., 75., 357.632), (3500., 70., 1341.12)];
/// So slowly time runs while the player is above
pub const PACE: f64 = 0.2;
/// So far the place in the middle stays inside of the outline of the roads at the street, in metres (0xF2E844)
pub const ROOM: f64 = 3.;
/// The eye behind an edge of the roads stands so far inside of it (0x5B9340, +0x4DC of the camera is 5, half of it), also when it is nearer than EDGE to one (0xF2E1F8); at a corner it goes round the place in the middle by at most ROUND metres a step (0xF2E1FC). NEAR: so much of its distance decides how high it stands when it is close
const IN: f64 = 2.5; const EDGE: f64 = 1.5; const ROUND: f64 = 3.; const NEAR: f64 = 0.4;
/// The camera of the game (0x7B6970, 0x7B6D20, 0x7BF900, 0x5B9BF0; its step is 1/120 s, here as rates per second): a flight to the side turns it, at full speed by TURN [rad/s] (`RotationSpeed` 0.12, used twice in each step), and at the street it leans by up to LEAN [rad] (`RollMultiplier`)
pub const TURN: f64 = 0.12 * 0.12 * 120.; const LEAN: f64 = 0.2;
/// The camera goes in steps of 1/120 s. In each it gathers GAIN (`MomentumMultiplier` 3) of the speed, or keeps 0.95 of it once nobody steers; the eye goes 0.05 of the way to where it belongs, and looks at the place in the middle itself. All of it confirmed on recordings of the running game (2026-12-28, `compare/`, tests `shift` and so on)
const TICK: f64 = 1. / 120.; const GAIN: f64 = 3. / 120.; const LOSE: f64 = 0.05; const EYE: f64 = 0.05;
/// A flight ahead at the street lifts the eye by so many metres for each m/s, gathered with SOON of the way in each step (0x7B61B0, 0x7B6170). A change of height goes CLIMB of the way in each step
const LIFT: f64 = 0.12; const SOON: f64 = 0.07; const CLIMB: f64 = 10. / 120.;
/// The looks for a deck begin so far past the place in the middle, as seen from the eye (0xF2E060 + 0.2)
const AHEAD: f64 = 1.2;
/// Higher up the ground under the middle is followed with so much of the way in each step, and where there is none the last height stays (0x7C0E00)
const CALM: f64 = 0.01;
/// On the way up from the street the eye follows the height only so fast until it is halfway to the second one (measured 0.024-0.026 instead of 0.05 a step; the game does it with the ground under the eye, 0x7B61B0)
const LEAVE: f64 = 0.52;
/// Steps that the eye takes from the car to its place, and between the two greatest heights: up (it slows down) and down (it gets faster)
const RISE: f64 = 17.; const TO_TOP: f64 = 240.; const FROM_TOP: f64 = 300.;
/// The player's own car in the list to choose from. Those of the traffic have numbers from 100 on
pub const OWN: u64 = 0;

/// Is this place inside a house or a wall. floor: the ground there. The walls that stop cars are often lower than the house behind them, so it is asked at the height of a car; inside a house there is no ground at all, but narrow cracks are everywhere
pub fn blocked(land: &dyn Land, [x, y, z]: V3, floor: f64) -> bool { let y = y.min(floor + 1.6); let ground = |a: f64, b: f64| land.ground(x + a, z + b, floor + 4.).is_some(); !ground(0., 0.) && !land.wet(x, z) && ![(0.7, 0.), (-0.7, 0.), (0., 0.7), (0., -0.7)].iter().any(|d| ground(d.0, d.1)) || land.wall(x, y, z).is_some_and(|w| w.solid || w.depth < 1.2) || land.solids(x, z, 0.).iter().any(|b| b.lo < y && b.hi > y && inside(&b.hull, x, z) && b.slab(x, z).is_none_or(|q| q.0 > y)) }
fn soft(x: f64) -> f64 { let x = clamp(x, 0., 1.); x * x * (3. - 2. * x) }
/// Which height this is, 0-5 and what lies between, as the game counts it (+0x3BC): straight between the metres of its table. Close to a height it is that one
fn rank(up: f64) -> f64 { let i = (1..5).find(|&i| up < TABLE[i].0).unwrap_or(5) - 1; i as f64 + clamp((up - TABLE[i].0) / (TABLE[i + 1].0 - TABLE[i].0), 0., 1.) }
/// The vertical angle of view [degrees] and the speed at a rank
fn shape(f: f64) -> (f64, f64) { let i = (f as usize).min(4); let k = f - i as f64; let (a, b) = (TABLE[i], TABLE[i + 1]); (((mix(a.1, b.1, k) * PI / 360.).tan() * 9. / 16.).atan() * 360. / PI, mix(a.2, b.2, k)) }
/// From one view to another: going down it is first over the place and then sinks, going up the other way round; across the city it flies over the houses
fn flight(a: View, b: View, k: f64) -> View {
    let (flat, tall) = if b.0[1] > a.0[1] { (soft(k), soft(k * 1.25)) } else { (soft(k * 1.3), soft(k)) }; let far = (b.0[0] - a.0[0]).hypot(b.0[2] - a.0[2]); let arc = if far > 150. && (a.0[1] - b.0[1]).abs() < 100. { (far * 0.25).min(140.) * (PI * soft(k)).sin() } else { 0. };
    let eye = [mix(a.0[0], b.0[0], flat), mix(a.0[1], b.0[1], tall) + arc, mix(a.0[2], b.0[2], flat)]; let way = |v: &View| { let d = norm(sub(v.1, v.0)); (d[0].atan2(d[2]), clamp(d[1], -1., 1.).asin()) }; let ((ya, pa), (yb, pb)) = (way(&a), way(&b)); let t = soft(k);
    (eye, add(eye, ahead(ya + wrap(yb - ya) * t, mix(pa, pb, t)), 1.), mix(a.2, b.2, t))
}
/// yaw 0: along z; pitch above 0: up
fn ahead(yaw: f64, pitch: f64) -> V3 { let c = pitch.cos(); [yaw.sin() * c, pitch.sin(), yaw.cos() * c] }

/// Up: from the car, Down: into a car, Above: the player flies
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Stage { Up, Above, Down }
pub struct Shift {
    pub stage: Stage, pub level: usize, pub eye: V3, yaw: f64, /* what the mouse and the place in the middle add to the look down */ nod: f64, /* metres above the ground now, the ground under it, how much the street ahead climbs [rad] */ up: f64, floor: f64, lean: f64, /* m/s along x and z */ go: [f64; 2], /* to the right and ahead, as the player steers now */ pub steer: [f64; 2], /* how fast the mouse pushes, to the right and ahead, 1: as fast as it goes */ push: [f64; 2],
    /* the place in the middle of the picture; it stays there while the height changes */ hold: Option<V3>, /* the road it is over */ road: Option<u32>, /* the edge of the roads that hides the eye: the place on it and the way in */ edge: Option<([f64; 2], [f64; 2])>, /* until the player flies off, the car he left stays in the middle */ follow: bool, /* how far it leans to the right [rad] */ bank: f64, /* the eye as it is shown: it comes after the real one */ late: Option<V3>, /* how far a flight ahead lifts it: now, and what it goes up to */ lift: f64, soar: f64, /* metres behind the place in the middle */ back: f64, /* between the two greatest heights: where it began, how many steps ago */ ride: Option<(f64, f64, f64)>, /* it has come to its height (the game: within 0.1 of it); from then on a flight ahead that lifts the eye does not change the angle of view */ there: bool, /* time that is not a whole step yet; what was seen one step ago */ rest: f64, last: Option<(View, f64)>, /* how fast the arrows turn it [rad], in this picture */ hand: f64, /* the direction it turns to by itself */ aim: Option<f64>, /* the flight up or down: 0-1, how many seconds it takes, where it began */ part: f64, long: f64, from: View,
    /// The place on the ground in the middle of the picture; the car that is meant
    pub spot: V3, pub pick: Option<u64>,
    /// The part of the city that is open, in a mission of the story
    pub lock: Option<std::sync::Arc<crate::locks::Lock>>,
}
impl Shift {
    /// from: what is seen from the car now
    pub fn new(from: View, car: V3, land: &dyn Land) -> Shift {
        let d = norm(sub(from.1, from.0)); let floor = land.ground(car[0], car[2], car[1] + 1.).map_or(car[1], |g| g.h); let at = [car[0], floor, car[2]];
        let mut s = Shift { lock: None, stage: Stage::Up, level: 0, eye: from.0, yaw: d[0].atan2(d[2]), nod: 0., up: LEVELS[0].up, floor, lean: 0., go: [0.; 2], steer: [0.; 2], push: [0.; 2], hold: Some(at), road: None, edge: None, follow: true, bank: 0., late: Some(from.0), lift: 0., soar: 0., back: len([from.0[0] - car[0], 0., from.0[2] - car[2]]), ride: None, there: false, rest: 0., last: None, hand: 0., aim: None, part: 0., long: RISE * TICK, from, spot: at, pick: None }; if let Some(g) = s.place(land) { s.floor = g; } s.settle(); s
    }
    /// 1 at the street, 0 from 46 m on: there are houses down here
    fn low(&self) -> f64 { clamp(1. - (self.up - 6.) / 40., 0., 1.) }
    fn tilt(&self) -> f64 { let low = self.low(); clamp(self.slope() - self.lean * low + self.nod, mix(0.75, -0.12, low), 1.52) }
    pub fn dir(&self) -> V3 { if self.edge.is_some() { if let Some(h) = self.hold { return norm(sub(h, self.eye)); } } ahead(self.yaw, -self.tilt()) }
    /// Metres above the ground
    pub fn high(&self) -> f64 { self.up }
    /// For the sound: the game's height 0-4 (ours have no second one) as a number that goes through all between, and how fast it flies [m/s]
    pub fn air(&self) -> [f32; 3] { let h = self.up.ln(); let i = (1..LEVELS.len()).find(|i| h <= LEVELS[*i].up.ln()).unwrap_or(LEVELS.len() - 1); let (a, b) = (LEVELS[i - 1].up.ln(), LEVELS[i].up.ln()); [mix(GAME[i - 1], GAME[i], clamp((h - a) / (b - a), 0., 1.)) as f32, self.go[0].hypot(self.go[1]) as f32, self.up as f32] }
    /// How far down it looks on flat ground
    fn slope(&self) -> f64 { self.up.atan2(self.back.max(1.)) }
    /// The height that is shown: it comes after the wanted one
    fn shown(&self) -> f64 { self.late.map_or(self.up, |l| (self.up + l[1] - self.eye[1]).max(0.)) }
    /// Action point set by teleportVehicleAfterFade. The requested level 2
    /// is absent in free driving here. Use the first open aerial level.
    pub fn garage_exit(&mut self, at: V3, heading: f64) {
        self.level = 1;
        self.stage = Stage::Above;
        self.follow = false;
        self.pick = None;
        self.yaw = heading.to_radians();
        self.up = LEVELS[1].up;
        self.back = LEVELS[1].back;
        self.hold = Some(at);
        self.spot = at;
        self.floor = at[1];
        self.eye = add(at, ahead(self.yaw, 0.), -self.back);
        self.go = [0.; 2];
        self.steer = [0.; 2];
        self.push = [0.; 2];
        self.ride = None;
        self.road = None;
        self.edge = None;
        self.aim = None;
        self.last = None;
        self.late = None;
        self.lean = 0.;
        self.lift = 0.;
        self.settle();
        self.there = true;
    }
    pub fn still(&self) -> bool { self.stage == Stage::Above && self.there }
    fn count(&self) -> f64 { rank(if self.there || self.ride.is_some() { self.up } else { self.shown() }) }
    /// The place it looks at
    fn middle(&self) -> V3 { if let (Some(h), Stage::Above, 0) = (self.hold, self.stage, self.level) { return h; } let far = self.reach(); let z = ahead(self.yaw, 0.); let e = self.eye; [e[0] + z[0] * far, e[1] - self.tilt().tan() * far, e[2] + z[2] * far] }
    /// Without the time that is not a whole step yet, so exactly what the game would have after this step
    pub fn now(&self) -> View { (self.late.unwrap_or(self.eye), self.middle(), shape(self.count()).0) }
    pub fn view(&self) -> View { let v = self.now(); let Some((w, _)) = self.last.filter(|w| len(sub(w.0.0, v.0)) < 60.) else { return v }; let k = clamp(self.rest / TICK, 0., 1.); let at = |a: V3, b: V3| add(mulk(a, 1. - k), b, k); (at(w.0, v.0), at(w.1, v.1), mix(w.2, v.2, k)) }
    /// How far ahead the place in the middle is, along the ground
    fn reach(&self) -> f64 { self.hold.map_or(self.back, |h| (h[0] - self.eye[0]).hypot(h[2] - self.eye[2])).max(if self.hold.is_some() { 0.5 } else { 3. }) }
    /// Does a flight to the side turn it: 1, only at the top 0 (its `RotationSpeed` is 0)
    fn free(&self) -> f64 { clamp(5. - rank(self.up), 0., 1.) }
    /// How far the picture leans to the right [rad]
    pub fn bank(&self) -> f64 { let b = self.last.map_or(self.bank, |w| mix(w.1, self.bank, clamp(self.rest / TICK, 0., 1.))); if self.stage == Stage::Down { b * (1. - soft(self.part * 2.)) } else { b } }
    /// Where the car is that was left: it stays in the middle until the player flies off, as in the game (0x7CA480, 0x7BFE00)
    pub fn after(&mut self, car: V3) { if self.follow && self.stage != Stage::Down { self.hold = Some(car); } }
    /// Street lift must clear the ground by 3 m even in reverse (0x7B61B0).
    fn minimum(&self, land: &dyn Land, p: V3) -> f64 {
        land.ground(p[0], p[2], self.spot[1] + 1.).map_or(self.spot[1], |g| g.h) + 3.
    }
    /// How high over the place in the middle the eye may be at the street, when a deck is over it or between it and that place (0x7B56C0). Not built: its third look, from behind the car that was left, which counts only for cars longer than 6 m
    fn capped(&self, rise: f64, land: &dyn Land) -> Option<f64> {
        if self.level != 0 || self.low() <= 0.5 { return None; } let h = self.hold?; let e = add(self.late?, [0., 1., 0.], rise); let floor = self.minimum(land, e) - 3.;
        let y = h[1] + norm(sub(h, e))[1] * AHEAD; let look = |from: V3, to: V3| land.hit(from, to).map(|t| add(from, norm(sub(to, from)), t)[1] - 0.1).filter(|y| *y > floor).map(|at| at - y);
        [look([h[0], y + 2., h[2]], e), look([e[0], y, e[2]], [e[0], e[1] + 12.5, e[2]])].into_iter().flatten().min_by(f64::total_cmp)
    }
    /// The eye as it is shown comes after the real one, so that it swings into a turn
    fn trail(&mut self, land: &dyn Land) {
        let mut e = add(self.eye, [0., 1., 0.], self.lift);
        if self.low() > 0.5 && self.lift < 0. { e[1] = e[1].max(self.minimum(land, e)); }
        let Some(mut l) = self.late else { self.late = Some(e); return }; let slow = !self.there && self.level > 0 && self.ride.is_none() && rank(self.shown()) < 1.5 && self.stage == Stage::Above; let d = sub(e, l); l = add(l, [d[0], d[1] * if slow { LEAVE } else { 1. }, d[2]], EYE);
        if self.low() > 0.5 && self.stage == Stage::Above { l[1] = l[1].max(self.minimum(land, l)); } self.late = Some(l);
    }
    /// What is seen now. car: what would be seen from the car
    pub fn seen(&self, car: View) -> View { match self.stage { Stage::Above => self.view(), Stage::Up => self.view(), Stage::Down => flight(self.from, car, self.part) } }
    /// How fast time runs
    pub fn pace(&self) -> f64 { match self.stage { Stage::Above => PACE, Stage::Up => PACE, Stage::Down => mix(PACE, 1., clamp((self.part - 0.45) / 0.55, 0., 1.)) } }
    /// 0 in the car, 1 above: for what is drawn and heard
    pub fn much(&self) -> f64 { match self.stage { Stage::Above => if self.level > 0 { 1. } else { rank(self.shown()).min(1.) }, Stage::Up => rank(self.shown()).min(1.), Stage::Down => 1. - self.part } }
    /// The cosine of the angle from the middle of the picture to its corner: what lies further out is not seen
    pub fn edge(&self, wide: f64) -> f64 { if self.stage != Stage::Above { return 0.55; } let t = (shape(self.count()).0.to_radians() / 2.).tan() * wide.hypot(1.); 1. / (1. + t * t).sqrt() - 0.02 }
    /// How far away the street sounds, 0-1
    pub fn dull(&self) -> f64 { self.much() * clamp(0.45 + 0.45 * (self.up / 6.).ln() / 4., 0., 0.95) }
    /// Back in a car
    pub fn over(&self) -> bool { self.stage == Stage::Down && self.part >= 1. }

    /// The mouse or the arrows: to the right and down are above 0 [rad]
    pub fn turn(&mut self, x: f64, y: f64) {
        if self.stage == Stage::Down || x == 0. && y == 0. { return; } self.round(x); self.hand += x; self.aim = None; if y != 0. { self.follow = false; } 
        let before = self.nod; self.nod += y; let free = self.slope() - self.lean * self.low() + self.nod; let to = self.tilt(); if (free - to).abs() > 1e-9 { self.nod += to - free; if (self.nod - before) * y < 0. { self.nod = before; } } // it does not wind up behind its end
    }
    /// Round the place in the middle, to the right [rad]
    fn round(&mut self, x: f64) { self.yaw = wrap(self.yaw - x); }
    /// The mouse moves the player over the city, as in the game, and so it turns him too. x, y: how far it went in this picture, to the right and down, in pixels; dt: how long the picture took. How much a pixel is worth is ours
    pub fn push(&mut self, x: f64, y: f64, dt: f64) { let k = 1. - (-dt * 14.).exp(); for (p, d) in self.push.iter_mut().zip([x, -y]) { *p += (clamp(d / dt.max(1e-3) / 1100., -1., 1.) - *p) * k; if p.abs() < 1e-3 { *p = 0.; } } }
    /// Higher or lower by one. False: there is no such height, or it is on its way into a car
    pub fn climb(&mut self, by: i32, roads: Option<&Roads>, land: &dyn Land) -> bool {
        let to = (self.level as i32 + by).clamp(0, LEVELS.len() as i32 - 1) as usize; if self.stage == Stage::Down || to == self.level { return false; }
        self.ride = matches!((self.level, to), (2, 3) | (3, 2)).then_some((self.up, self.back, 0.)); self.level = to; self.there = false; self.pick = None; self.follow = false; if let (0, Some(r)) = (to, roads) { self.street(r, land); } true
    }
    /// Down among the houses. The game stays over the same place, and is stuck when that is a house; so only then ours goes onto the nearest street, and looks along it when a house stands in the way otherwise
    fn street(&mut self, roads: &Roads, land: &dyn Land) {
        let at = self.hold.unwrap_or(self.spot); if land.ground(at[0], at[2], at[1] + 2.).is_some_and(|g| (g.h - at[1]).abs() < 3. && !(0..9).any(|i| { let d = if i < 8 { ahead(i as f64 * PI / 4., 0.) } else { [0.; 3] }; blocked(land, add([at[0], g.h + 6., at[2]], d, 3.), g.h) })) { return; } let near = roads.around(at[0], at[2], 90.).into_iter().filter(|q| roads.drives(q.0)).map(|(r, s)| roads.at(r, s)).min_by(|a, b| (a.0[0] - at[0]).hypot(a.0[2] - at[2]).total_cmp(&(b.0[0] - at[0]).hypot(b.0[2] - at[2]))); let Some((p, t)) = near else { return }; self.hold = Some(p);
        let free = |yaw: f64| (1..=36).all(|k| { let d = k as f64 * 0.8; !blocked(land, add([p[0], p[1] + 2. + 4. * d / 28.8, p[2]], ahead(yaw, 0.), -d), p[1]) }); if free(self.yaw) { return; }
        let a = t[0].atan2(t[2]); let mut ways = [a, a + PI]; if wrap(ways[0] - self.yaw).abs() > wrap(ways[1] - self.yaw).abs() { ways.swap(0, 1); } self.aim = ways.into_iter().find(|y| free(*y)).or(Some(ways[0]));
    }
    /// The eye from the place that is held in the middle. Like the game's it goes through houses, only the place in the middle keeps to the road. Returns the ground under it, followed from that place on, so that it does not jump onto a bridge above
    fn place(&mut self, land: &dyn Land) -> Option<f64> {
        let h = self.hold?; let back = mulk(ahead(self.yaw, 0.), -1.); let far = self.back; if self.low() < 0.5 { let e = add(h, back, far); (self.eye[0], self.eye[2]) = (e[0], e[2]); return None; }
        let (mut d, mut g) = (0., h[1]); while d < far { let next = (d + 0.7).min(far); let p = add(h, back, next); if let Some(q) = land.ground(p[0], p[2], g + 1.5) { g = q.h; } d = next; }
        let e = add(h, back, d); (self.eye[0], self.eye[2]) = (e[0], e[2]); Some(g)
    }
    /// Where the eye belongs without the edges of the roads
    fn free_eye(&self, h: V3) -> V3 { add(h, ahead(self.yaw, 0.), -self.back) }
    /// Would a corner of the roads hide the eye now? While an edge does so already, it may turn (0x7B7960)
    fn hidden(&self, roads: Option<&Roads>) -> bool { let (Some(r), Some(h), Some(road), None, 0) = (roads, self.hold, self.road, self.edge, self.level) else { return false }; let e = self.free_eye(h); r.corner((road, h), (r.under(e).unwrap_or(road), e)).is_some() }
    /// The eye at the street (0x5B9340, 0x7B7330, 0x7B61B0): behind the place in the middle; what an edge of the roads hides stands before it, higher the closer it is, and a corner is passed by turning
    fn behind(&mut self, h: V3, r: &Roads, land: &dyn Land) {
        let e = self.free_eye(h); let road = self.road.or_else(|| r.under(h)).unwrap_or(0); let other = r.under(e).unwrap_or(road); let tall = (self.up + self.lift).max(self.minimum(land, e) - h[1]);
        let mut at = e; if let Some((q, n)) = self.edge { at = [q[0] + n[0] * IN, 0., q[1] + n[1] * IN]; } let off = (at[0] - h[0]).hypot(at[2] - h[2]); let k = (self.back * self.back + tall * tall) * NEAR - off * off; let y = (h[1] + if k > 0. { k.sqrt() } else { tall }).max(self.minimum(land, at)); self.eye = [at[0], y - self.lift, at[2]]; self.floor = self.eye[1] - self.up;
        self.edge = if let Some(c) = r.corner((road, h), (other, e)) { let (d, was) = ([c[0] - h[0], c[1] - h[2]], [e[0] - h[0], e[2] - h[2]]); let l = d[0].hypot(d[1]).max(1e-9); let mut to = [d[0] / l * self.back, d[1] / l * self.back]; let go = [to[0] - was[0], to[1] - was[1]]; let g = go[0].hypot(go[1]); if g >= ROUND { to = [was[0] + go[0] / g * ROUND, was[1] + go[1] / g * ROUND]; }
            self.back = clamp(to[0].hypot(to[1]), self.back * 0.9, self.back * 1.1); self.yaw = (-to[0]).atan2(-to[1]); r.beyond(other, e, EDGE) } else { r.sight((road, h), (other, e)).or_else(|| r.beyond(other, e, EDGE)) };
    }
    /// Its height, and where it looks as long as a place is held in the middle
    fn settle(&mut self) { self.eye[1] = self.floor + self.up; if let Some(h) = self.hold { let far = (self.eye[0] - h[0]).hypot(self.eye[2] - h[2]); self.nod = (self.eye[1] - h[1]).atan2(far.max(0.5)) - (self.slope() - self.lean * self.low()); } }
    /// The height goes to its level, and the distance behind the middle with it
    fn climbing(&mut self) {
        let l = &LEVELS[self.level]; if self.stage == Stage::Up { let left = (RISE - self.part * RISE).max(0.) + 1.; self.up = l.up; self.back += (l.back - self.back) / left.max(1.); return; }
        if let Some((up, back, n)) = &mut self.ride { *n += 1.; let k = if self.level == 3 { let q = 1. - (*n / TO_TOP).min(1.); 1. - q * q } else { (*n / FROM_TOP).min(1.).powi(2) }; (self.up, self.back) = (mix(*up, l.up, k), mix(*back, l.back, k)); if k >= 1. { self.ride = None; } return; }
        let go = |a: f64, b: f64, near: f64| if (a - b).abs() <= near { b } else { a + (b - a) * CLIMB }; self.up = go(self.up, l.up, 1.); if !self.there { self.back = go(self.back, l.back, 0.01); }
    }
    /// dt: real seconds, time in the city does not matter here. go, side: ahead and to the right, -1 to 1
    pub fn step(&mut self, dt: f64, go: f64, side: f64, land: &dyn Land, roads: Option<&Roads>) {
        if self.stage == Stage::Down { self.part = (self.part + dt / self.long).min(1.); return; }
        let hand = std::mem::take(&mut self.hand) / (dt / TICK).max(1e-3); self.rest += dt; while self.rest > TICK - 1e-9 { self.rest = (self.rest - TICK).max(0.); self.last = Some((self.now(), self.bank)); self.tick(go, side, hand, land, roads); }
    }
    /// One step of the game's camera. hand: how far the arrows turn it in this step [rad], already done
    fn tick(&mut self, go: f64, side: f64, hand: f64, land: &dyn Land, roads: Option<&Roads>) {
        let dt = TICK; if self.stage == Stage::Up { self.climbing(); self.part = (self.part + dt / self.long).min(1.); if self.part >= 1. - 1e-9 { self.part = 1.; self.stage = Stage::Above; self.back = LEVELS[0].back; } } else { self.climbing(); } let goal = LEVELS[self.level].up;
        if let Some(a) = self.aim { let d = wrap(a - self.yaw); self.yaw = wrap(self.yaw + d * (1. - (-dt * 6.).exp())); if d.abs() < 0.01 { self.aim = None; } }
        // it gathers speed slowly and loses it fast: a short press moves it a little. The mouse is followed at once
        let quick = self.push != [0.; 2]; let (go, side) = (clamp(go + self.push[1], -1., 1.), clamp(side + self.push[0], -1., 1.)); self.steer = [side, go];
        let low = self.low(); let (z, look) = { let v = self.now(); let d = sub(v.1, v.0); let l = d[0].hypot(d[2]); if l < 1e-3 { (ahead(self.yaw, 0.), 0.) } else { ([d[0] / l, 0., d[2] / l], l / len(d)) } }; let x = right(z); // the way of the picture that is shown, which comes a little after the real one; the more it looks down, the less a flight turns it
         let most = shape(rank(self.up)).1; let want = add(mulk(z, go * most), x, side * most); let soon = if quick { 8. * dt } else { GAIN }; for (v, w) in self.go.iter_mut().zip([want[0], want[2]]) { *v = if go == 0. && side == 0. { *v * (1. - LOSE) } else { (*v + w * soon) * (1. - soon) }; } let v = self.go[0].hypot(self.go[1]); if v > most { for q in &mut self.go { *q *= most / v; } } // both ways at once gather speed faster, but it does not fly faster
        if go != 0. || side != 0. { self.follow = false; } else if self.go[0].hypot(self.go[1]) < 0.36 { self.go = [0.; 2]; }
        let way = [self.go[0] * dt, 0., self.go[1] * dt]; if let (Some(h), 0, Stage::Above, Some(r)) = (self.hold, self.level, self.stage, roads) { // at the street the place in the middle keeps 3 m inside of the roads (0x7C0500), also with the car that was left; what the edge takes is gone, and all of it when it takes much (0x7C0180)
            let want = if self.follow { h } else { add(h, way, 1.) }; self.road = r.under(want).or(self.road); let mut to = self.road.map_or(want, |q| r.within(q, want, ROOM)); let off = [to[0] - want[0], to[2] - want[2]]; if off != [0.; 2] && !self.follow { self.go = [(to[0] - h[0]) / TICK, (to[2] - h[2]) / TICK]; let v = self.go[0].hypot(self.go[1]); if v > most { for q in &mut self.go { *q *= most / v; } } if off[0] * off[0] + off[1] * off[1] > 0.15 { self.go = [0.; 2]; } }
            if let Some(g) = land.ground(to[0], to[2], h[1] + 2.) { to[1] = g.h; } self.hold = Some(to);
        } else if let Some(h) = &mut self.hold { *h = add(*h, way, 1.); if !self.follow { if low > 0.5 { if let Some(g) = land.ground(h[0], h[2], h[1] + 2.) { h[1] = g.h; } } else if let Some(g) = land.ground(h[0], h[2], h[1] + 25.) { h[1] += (g.h - h[1]) * CALM; } } }
        if let (Some(l), Some(h)) = (&self.lock, &mut self.hold) { *h = l.within(*h, ROOM); }
        let (aside, on) = ((self.go[0] * x[0] + self.go[1] * x[2]) / most, self.go[0] * z[0] + self.go[1] * z[2]);
        let yaw = wrap(self.yaw + hand); if self.aim.is_none() { let by = aside * look * TURN * self.free() * dt; if by.abs() > hand.abs() { self.round(by - hand); } if self.yaw != yaw && self.hidden(roads) { self.yaw = yaw; } } let fast = self.go[0].hypot(self.go[1]) >= 1.; self.bank += (if fast { LEAN * aside * low } else { 0. } - self.bank) * EYE;
        let rise = LIFT * (on * look).abs() * low; /* it rises on the way back too: 0x416220 takes the sign away, measured with pair.py shift shift-back */ let cap = self.capped(rise, land); self.soar += (cap.map_or(2. * rise, |c| c - LEVELS[0].up) - self.soar) * SOON; self.lift = if cap.is_some() { 0. } else { rise }.min(self.soar);
        if self.stage == Stage::Above && self.level == 0 && rank(self.up) < 1.2 { if let (Some(r), Some(h)) = (roads, self.hold) { self.behind(h, r, land); self.spot = h; self.settle(); self.trail(land); if self.up == goal && (rank(self.shown()) - rank(goal)).abs() < 0.1 { self.there = true; } return; } } self.edge = None;
        for k in [0, 2] { self.eye[k] = clamp(self.eye[k], -8000., 8000.); } let e = self.eye; let under = self.place(land).or_else(|| if low > 0.5 { land.ground(e[0], e[2], self.floor + self.up - 0.4).or_else(|| land.ground(e[0], e[2], 1e4)).map(|g| g.h) } else { Some(self.hold.unwrap_or(self.spot)[1]) /* so high over the place in the middle, not over what lies under the eye */ }).unwrap_or(if low > 0.5 { self.floor } else { 0. }).max(0.);
        let soon = if low > 0.5 { land.ground(e[0] + self.go[0] * 0.09, e[2] + self.go[1] * 0.09, self.floor + self.up).map_or(under, |g| g.h.max(under)) } else { under }; self.floor += (soon - self.floor) * (1. - (-dt * mix(1.5, if soon > self.floor { 14. } else { 7. }, low)).exp()); let on = add([e[0], self.floor, e[2]], z, 22.); let rise = land.ground(on[0], on[2], self.floor + 9.).map_or(0., |g| clamp(((g.h - self.floor) / 22.).atan(), -0.4, 0.4)); self.lean += (rise - self.lean) * (1. - (-dt * 3.).exp());
        self.spot = self.hold.unwrap_or(self.spot);
        if low > 0.5 { self.floor = self.floor.max(self.minimum(land, self.eye) - self.up); }
        self.settle(); self.trail(land); if self.up == goal && self.stage == Stage::Above && (rank(self.shown()) - rank(goal)).abs() < 0.1 { self.there = true; }
    }
    /// Which car is meant, as in the game (0x7C3670): the one in the very middle of the picture, else the one nearest to the place in the middle, else the last one until it is too far off. sees: is nothing between the eye and a place
    pub fn choose(&mut self, cars: &[(u64, V3)], sees: &dyn Fn(V3) -> bool) {
        let l = &LEVELS[self.level]; if !self.still() || l.near == 0. { self.pick = None; return; } let (e, d, m) = (self.eye, self.dir(), self.spot);
        let mut near: Vec<(f64, u64, V3, bool)> = cars.iter().filter_map(|&(id, p)| { let off = (p[0] - m[0]).hypot(p[2] - m[2]); let q = sub(p, e); let s = dot(q, d); (off < l.near && s > 3.).then(|| (off, id, p, len(add(q, d, -s)) < 1.2)) }).collect(); near.sort_by(|a, b| b.3.cmp(&a.3).then(a.0.total_cmp(&b.0)));
        if let Some(c) = near.iter().find(|c| self.level > 0 || sees(c.2)) { self.pick = Some(c.1); return; } if !self.pick.and_then(|id| cars.iter().find(|c| c.0 == id)).is_some_and(|c| (c.1[0] - m[0]).hypot(c.1[2] - m[2]) < l.far) { self.pick = None; }
    }
    /// Into a car. from: what is seen now, to: where the car is
    pub fn down(&mut self, from: View, to: V3) { (self.from, self.stage, self.part, self.pick) = (from, Stage::Down, 0., None); self.long = (0.6 + len(sub(to, from.0)) / 900.).min(1.8); }
}

/// Drives the car that nobody drives: along the nearest lane at the pace of the street, straight on at crossings, and it stops before what is in its way. Ours; the game says only that such a car drives on by itself
#[derive(Default)] pub struct Hands { road: Option<u32>, /* over a crossing: the way, how far along it, the road behind it, how far to the right there */ turn: Option<(Bow, f64, Next, f64)> }
impl Hands {
    /// For the tests: on which road, how far, how much is left, and whether there is a way on
    pub fn tell(&self, roads: &Roads, c: &Vehicle, time: f64) -> String { let Some(r) = self.road else { return "no road".into() }; let (a, x) = roads.along(r, 0., c.pos); let long = roads.roads[r as usize].long; let (_, t) = roads.at(r, a); let end = (dot(t, c.z) > 0.) as u8; format!("road {r} at {a:.0} of {long:.0}, side {x:.1}, ways on {}, light {} {}", roads.ways(r, end).len(), roads.lights(r, end), roads.green(r, end, time)) }
    /// things: what it must not drive into; time: for the lights at the crossings
    pub fn drive(&mut self, roads: &Roads, c: &Vehicle, things: &[Thing], time: f64) -> Input {
        let v = c.speed(); let flat = norm([c.z[0], 0., c.z[2]]); let stop = Input { brake: if v > 0.3 { 0.5 } else { 0. }, hand: v.abs() < 1., ..Default::default() }; if c.y[1] < 0.5 || c.afloat > 0. { return stop; }
        if let Some((bow, s, n, _)) = &mut self.turn { let off = |s: f64| { let q = sub(bow.at(s).0, c.pos); q[0].hypot(q[2]) }; while *s < bow.long && off(*s + 0.5) < off(*s) { *s += 0.5; } if *s >= bow.long - 0.5 || off(*s) > 6. { self.road = Some(n.0); self.turn = None; } }
        let best = if let Some((_, s, n, x)) = &self.turn { Some((0., n.0, -s, 1., *x)) } else { roads.around(c.pos[0], c.pos[2], 25.).into_iter().filter(|q| roads.drives(q.0)).filter_map(|(r, s)| {
            let (a, x) = roads.along(r, s, c.pos); let long = roads.roads[r as usize].long; if a < -4. || a > long + 4. { return None; } let (p, t) = roads.at(r, a); if (p[1] - c.pos[1]).abs() > 4. { return None; }
            let k = dot(norm([t[0], 0., t[2]]), flat); let dir = if k >= 0. { 1. } else { -1. }; let l = roads.lane(r, clamp(a, 0., long), if dir > 0. { 1 } else { 2 }, x)?; let off = (l.mid - x).abs(); (off < 14.).then_some((off + 10. * (1. - k.abs()) + if self.road == Some(r) { 0. } else { 2. }, r, a, dir, l.mid))
        }).min_by(|a, b| a.0.total_cmp(&b.0)) }; let Some((_, r, a, dir, mid)) = best else { self.road = None; return stop }; let over = self.turn.is_some(); if !over { self.road = Some(r); }
        // the way ahead: this lane, then the road that goes most straight on
        let long = roads.roads[r as usize].long; let left = if over { a } else { (if dir > 0. { long - a } else { a }).max(0.) }; let end = (dir > 0.) as u8; let (p1, t1) = roads.beside(r, if dir > 0. { long } else { 0. }, mid); let t1 = mulk(t1, dir);
        let next = if let Some((bow, _, n, x)) = &self.turn { Some((*n, bow.clone(), *x)) } else { roads.ways(r, end).into_iter().filter(|n| n.0 != r).map(|n| { let t = roads.at(n.0, if n.1 == 0 { 0. } else { roads.roads[n.0 as usize].long }).1; (dot(t1, mulk(t, if n.1 == 0 { 1. } else { -1. })), n) }).max_by(|a, b| a.0.total_cmp(&b.0)).and_then(|n| turn(roads, p1, t1, n.1, mid * dir).map(|b| (n.1, b.0, b.1))) }; if let (false, true, Some((n, bow, x))) = (over, left < 0.4, &next) { self.turn = Some((bow.clone(), 0., *n, *x)); }
        let at = |d: f64| if d <= left { let s = clamp(a + dir * d, 0., long); let m = roads.lane(r, s, if dir > 0. { 1 } else { 2 }, mid).map_or(mid, |l| l.mid); let (p, t) = roads.beside(r, s, m); (p, mulk(t, dir)) } else { match &next {
            Some((_, bow, _)) if d - left < bow.long => bow.at(d - left), None => (add(p1, t1, d - left), t1),
            Some((n, bow, x)) => { let long = roads.roads[n.0 as usize].long; let d = (d - left - bow.long).min(long); let (p, t) = roads.beside(n.0, if n.1 == 0 { d } else { long - d }, *x); (p, mulk(t, if n.1 == 0 { 1. } else { -1. })) }
        } };
        // how fast: the street, the bends, whatever stands or drives ahead, a red light
        let mut want = roads.speed(r); let room = |far: f64, lead: f64| (lead * lead + 9. * far.max(0.)).sqrt(); let mut d = 4.; let mut was = at(0.).1; while d < v * v / 9. + 16. { let t = at(d).1; let bend = len(sub(t, was)) / 4.; if bend > 0.004 { want = want.min(((3. / bend) + 6. * (d - 4.)).sqrt().max(3.)); } was = t; d += 4.; }
        for t in things { let q = sub(t.at, c.pos); let far = dot(q, flat); if !(0. ..70.).contains(&far) || q[1].abs() > 3. { continue; } let (p, z) = at(far); let side = dot(sub(t.at, p), right(z)).abs(); if side < t.wide + 1.3 { want = want.min(room(far - t.long - c.hi[2] - 2.5, dot(t.vel, z).max(0.))); } }
        if !over && (next.is_none() || roads.lights(r, end) && !roads.green(r, end, time)) && left > c.hi[2] * next.is_some() as u8 as f64 { want = want.min(room(left - c.hi[2] - 1., 0.)); }
        let q = sub(at(5. + v.max(0.) * 0.6).0, c.pos); let side = dot(q, c.x).atan2(dot(q, c.z)); if side.abs() > 1. { want = want.min(5.); }
        Input { gas: clamp((want - v) * 0.2, 0., 0.55 + clamp(c.z[1] * 2., 0., 0.45)), brake: if want < 0.5 && v < 0.5 { 0.3 + c.z[1].abs() * 2.5 } else { clamp((v - want - 0.6) * 0.16, 0., 1.) }, steer: clamp(side * 2.4, -1., 1.), ..Default::default() }
    }
}

#[cfg(test)] mod tests { use super::*; use crate::collision::{Solid, Surface, Wall};
    /// A plain that climbs along z, with a wall at x = 20
    struct Place; impl Land for Place {
        fn ground(&self, _: f64, z: f64, top: f64) -> Option<Surface> { let h = z * 0.1 + 100.; (h <= top).then_some(Surface { h, n: norm([0., 1., -0.1]), kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] }
        fn wall(&self, x: f64, _: f64, _: f64) -> Option<Wall> { let depth = x - 20.; (depth > 0.).then_some(Wall { depth, n: [-1., 0., 0.], solid: depth > 1. }) }
    }
    fn begun() -> Shift { let car = [0., 100.4, 0.]; let mut s = Shift::new(([0., 102., -6.], [0., 101., 0.], 40.), car, &Place); assert_eq!(s.pace(), PACE); for _ in 0..120 { s.step(1. / 60., 0., 0., &Place, None); } assert_eq!(s.stage, Stage::Above); s }
    /// The mouse pushes the player to the right and ahead, once it is still he stops, and a flight to the side turns and leans the camera that way and back
    #[test] fn the_mouse_moves_over_the_city() {
        let mut s = begun(); let (yaw, from) = (s.yaw, s.eye); for _ in 0..30 { s.push(0., -10., 1. / 60.); s.step(1. / 60., 0., 0., &Place, None); } let on = sub(s.eye, from); let (z, x) = (ahead(yaw, 0.), right(ahead(yaw, 0.))); assert!(dot(on, z) > 5. && dot(on, x).abs() < 0.5, "{on:.1?}");
        for _ in 0..60 { s.push(0., 0., 1. / 60.); s.step(1. / 60., 0., 0., &Place, None); } let rest = s.eye; for _ in 0..30 { s.push(0., 0., 1. / 60.); s.step(1. / 60., 0., 0., &Place, None); } assert!(len(sub(s.eye, rest)) < 0.1);
        for _ in 0..12 { s.push(10., 0., 1. / 60.); s.step(1. / 60., 0., 0., &Place, None); } assert!(wrap(s.yaw - yaw) < -0.05 && s.bank() > 0.02 && dot([s.go[0], 0., s.go[1]], x) > 1.); for _ in 0..90 { s.push(0., 0., 1. / 60.); s.step(1. / 60., 0., 0., &Place, None); } assert!(s.bank().abs() < 0.002 && s.go == [0.; 2]);
        let yaw = s.yaw; for _ in 0..12 { s.push(-10., 0., 1. / 60.); s.step(1. / 60., 0., 0., &Place, None); } assert!(wrap(s.yaw - yaw) > 0.05 && s.bank() < -0.02);
    }
    /// The car it left stays in the middle on the way up, and the same place at every height
    #[test] fn keeps_the_place_in_the_middle() {
        let mut s = begun(); let was = s.spot; assert!(len(sub(was, [0., 100., 0.])) < 2., "{was:.1?}"); assert!((s.eye[1] - (100. + s.eye[2] * 0.1) - 6.).abs() < 0.3, "{:.1?}", s.eye);
        for (by, up) in [(1, 380.), (1, 2000.), (1, 3500.), (-1, 2000.), (-1, 380.), (-1, 6.)] { assert!(s.climb(by, None, &Place)); for _ in 0..240 { s.step(1. / 60., 0., 0., &Place, None); } assert_eq!(s.high(), up); let off = len(sub(s.spot, was)); assert!(off < 3. + up * 0.02, "{off:.1} m off at {up} m"); } assert!(!s.climb(-1, None, &Place));
    }
    /// The car that was left stays in the middle while it drives on, also during a turn; the first push lets it go
    #[test] fn follows_the_car_until_the_player_flies() {
        let mut s = begun(); let mut car = [0., 100., 0.]; for i in 0..120 { car[2] += 0.05; car[1] = 100. + car[2] * 0.1; s.after(car); if i > 60 { s.turn(0.01, 0.); } s.step(1. / 60., 0., 0., &Place, None); } let off = len(sub(s.spot, car)); assert!(off < 1.5, "{off:.1}");
        for _ in 0..30 { s.after(car); s.step(1. / 60., -1., 0., &Place, None); } assert!(len(sub(s.spot, car)) > 5.); let from = s.spot; for _ in 0..60 { s.after([500., 100., 0.]); s.step(1. / 60., 0., 0., &Place, None); } assert!(len(sub(s.spot, from)) < 15.);
    }
    /// A turn goes round the place in the middle
    #[test] fn turns_round_the_middle() { let mut s = begun(); s.step(1. / 60., -1., 0., &Place, None); for _ in 0..90 { s.step(1. / 60., 0., 0., &Place, None); } let was = s.spot; for _ in 0..30 { s.turn(0.02, 0.); s.step(1. / 60., 0., 0., &Place, None); } let off = len(sub(s.spot, was)); assert!(off < 4., "{off:.1}"); }
    #[test] fn stays_in_the_open_part() {
        let mut s = begun(); s.lock = Some(std::sync::Arc::new(crate::locks::square())); for _ in 0..1200 { s.step(1. / 60., 1., 0., &Place, None); }
        let far = s.spot[0].abs().max(s.spot[2].abs()); assert!((196. ..197.1).contains(&far), "{:?}", s.spot);
    }
    #[test] fn stays_with_the_car_that_is_meant() {
        let mut s = begun(); let mid = add(s.spot, [0., 1., 0.], 0.5); let car = |x: f64| add(mid, [1., 0., 0.], x); let yes = |_: V3| true;
        s.choose(&[(101, car(5.)), (102, car(-14.))], &yes); assert_eq!(s.pick, Some(101)); s.choose(&[(101, car(5.)), (102, car(-4.))], &yes); assert_eq!(s.pick, Some(102), "the nearest"); s.choose(&[(101, car(5.)), (102, car(-1.))], &yes); assert_eq!(s.pick, Some(102));
        s.choose(&[(102, car(-15.))], &yes); assert_eq!(s.pick, Some(102), "let go too early"); s.choose(&[(102, car(-21.))], &yes); assert_eq!(s.pick, None); s.choose(&[(101, car(1.))], &|_| false); assert_eq!(s.pick, None, "behind a house");
    }
    /// It begins with what was seen and ends with what the car sees
    #[test] fn flies_from_view_to_view() {
        let (a, b) = (([0., 350., 0.], [0., 349., 0.3], 32.), ([200., 3., 90.], [200., 2.9, 96.], 45.)); for (k, v) in [(0., a), (1., b)] { let f = flight(a, b, k); assert!(len(sub(f.0, v.0)) < 1e-6 && len(sub(norm(sub(f.1, f.0)), norm(sub(v.1, v.0)))) < 1e-6 && (f.2 - v.2).abs() < 1e-9); }
        let mut s = begun(); s.down(s.view(), b.0); assert!(s.pace() == PACE && !s.over()); for _ in 0..120 { s.step(1. / 60., 0., 0., &Place, None); } assert!(s.over() && s.pace() == 1. && s.much() == 0. && len(sub(s.seen(b).0, b.0)) < 1e-6);
    }
}
