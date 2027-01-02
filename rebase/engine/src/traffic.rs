//! Other cars: they keep to the lanes of the game's roads (roads.rs), leave room, stop at crossings, and slide away when they are hit. Which models: the game's own list for free driving.
//! How they drive is ours, not the game's: following is the "intelligent driver" model of M. Treiber (2000).
use crate::{collision::{hull, overlap, Land, Solid, Surface, Wall, P2}, damage::Part, math::*, roads::{right, Bow, Next, Roads}, smoke::Random, trailer::{self, Rig, Tie}};

/// Models of the traffic in free driving (san_franciscoAI.fchunk, set "Free Drive")
pub const MODELS: [u32; 14] = [128, 143, 148, 167, 176, 179, 227, 231, 251, 255, 258, 272, 281, 298];
/// Marked police cars, from the slowest to the fastest: three of the five of the game's chases. In the lists of models they come right after those of the traffic
pub const COPS: [u32; 3] = [271, 269, 265];
/// A tractor unit, a tow truck and the trailer every tractor pulls. The set "Free Drive" has none of them, the sets of the chapters do: how many there are on which road is from "Chapter 1" (roads.rs). No set names a trailer, then the game takes 123 (0x8D9660)
pub const HEAVY: [u32; 3] = [286, 287, 123]; pub const FIXED: usize = MODELS.len() + COPS.len() + HEAVY.len();
/// Where the police cars are in the lists of models
pub const POLICE: std::ops::Range<usize> = MODELS.len()..MODELS.len() + COPS.len();
/// Bits for the lamps of a car (Stands::back). blink: -1 left, 1 right, 2 both; beats: flashes since it was turned on
/// The lamps of a car in one number for the shader (`lamp` in surface.glsl): those of `flash`, reversing, 32 when the siren's are on, and behind the point where they are in their round of 6 s, into which every rhythm of the game fits
pub fn word(bits: u8, siren: Option<f64>) -> f32 { bits as f32 + siren.map_or(0., |t| 32. + (t / 6.).fract() as f32 * 0.9999) }
pub fn flash(blink: i8, beats: f64) -> u8 { let side = match blink { -1 => 1, 1 => 2, 2 => 3, _ => 0u8 }; side << 3 | if beats.fract() < 0.55 { side << 1 } else { 0 } }
/// The truck one can jump from: the tops of the boxes with which the game collides there (its file, UPVH, record 0, boxes 8, 4, 5 and 6: 18.4, 19.9, 11.2 and 0 degrees), above its own origin (z, y), and half their width. The foot touches the road
pub const RAMP: u32 = 298; const DECK: [(f64, f64); 5] = [(-8.332, -1.05), (-4.825, 0.117), (0.184, 1.926), (1.387, 2.163), (3.74, 2.163)]; const DECK_WIDE: f64 = 1.315;
/// Its material, "CarRough": a sliding tyre holds twice as well on it
pub const ROUGH: i32 = 22;
/// The deck of one such truck, where it stands now
#[derive(Clone, Copy)] pub struct Deck { at: V3, x: V3, y: V3, z: V3, vel: V3 }
impl Deck {
    pub fn of(c: &Other, hub_y: f64) -> Deck { Deck { at: add(c.pos, c.y, c.size.wheel - hub_y), x: c.x, y: c.y, z: c.z, vel: c.vel() } }
    /// A truck that stands at a known place, for the comparison with the game
    pub fn put(at: V3, x: V3, y: V3, z: V3) -> Deck { Deck { at, x, y, z, vel: [0.; 3] } }
    /// The deck over a place, if there is one: its height and its slope
    pub fn over(&self, x: f64, z: f64) -> Option<(f64, V3)> {
        let d = [x - self.at[0], 0., z - self.at[2]]; let mut up = 0.; let mut found = None; // the truck may lean: the height is found in three passes
        for _ in 0..3 { let q = [d[0], up, d[2]]; let (a, b) = (dot(q, self.x), dot(q, self.z)); if a.abs() > DECK_WIDE { return None; } let w = DECK.windows(2).find(|w| b >= w[0].0 && b <= w[1].0)?; let k = (w[1].1 - w[0].1) / (w[1].0 - w[0].0); let h = w[0].1 + (b - w[0].0) * k; let p = add(add(mulk(self.x, a), self.z, b), self.y, h); up = p[1]; found = Some((self.at[1] + p[1], norm(add(self.y, self.z, -k)))); }
        found
    }
    /// Is the player on it, or just driving up? points: around the car, at the height of its underside. Whoever comes from the side or the front hits the truck instead
    pub fn carries(&self, points: &[V3]) -> bool { let mid = mulk(points.iter().fold([0.; 3], |a, p| add(a, *p, 1.)), 1. / points.len().max(1) as f64); let d = sub(mid, self.at); if dot(d, self.z) < DECK[0].0 && dot(d, self.x).abs() < 0.9 && !points.iter().any(|p| self.over(p[0], p[2]).is_some()) { return true; } /* its nose is just about to be on */ if dot(d, self.z) > DECK[3].0 && dot(d, self.y) > 0.8 { return true; } // tipping over its front edge
        let mut on = points.iter().filter_map(|p| self.over(p[0], p[2]).map(|q| p[1] - q.0)).peekable(); on.peek().is_some() && on.all(|d| d > -0.6) }
}
/// The city together with the decks of the ramp trucks near the car
pub struct Decks<'a> { pub land: &'a dyn Land, pub all: Vec<Deck> }
impl Land for Decks<'_> {
    fn ground(&self, x: f64, z: f64, top: f64) -> Option<Surface> { let mut best = self.land.ground(x, z, top); for d in &self.all { if let Some((h, n)) = d.over(x, z) { if h <= top && best.is_none_or(|b| h > b.h) { best = Some(Surface { h, n, kind: ROUGH }); } } } best }
    fn known(&self, x: f64, z: f64) -> bool { self.land.known(x, z) }
    fn wall(&self, x: f64, y: f64, z: f64) -> Option<Wall> { self.land.wall(x, y, z) }
    fn solids(&self, x: f64, z: f64, r: f64) -> Vec<&Solid> { self.land.solids(x, z, r) }
    fn wet(&self, x: f64, z: f64) -> bool { self.land.wet(x, z) }
    fn shore(&self, x: f64, z: f64) -> V3 { self.land.shore(x, z) }
    fn narrow(&self) -> bool { !self.all.is_empty() }
    fn moves(&self, x: f64, z: f64, h: f64) -> V3 { self.all.iter().find(|d| d.over(x, z).is_some_and(|q| (q.0 - h).abs() < 0.05)).map_or([0.; 3], |d| d.vel) }
}
/// What the traffic needs to know of a model. base: from its nose to its tail wheels
#[derive(Clone, Copy, Debug)] pub struct Size { pub lo: V3, pub hi: V3, pub front: f64, pub rear: f64, pub wheel: f64, pub mass: f64 }
/// The size of a car from its handling data
pub fn size(d: &crate::data::Drive) -> Size { let (mut f, mut r) = ((0., 0.), (0., 0.)); let mid = (d.min[2] + d.max[2]) / 2.; for w in &d.wheels { let q = if w.0[2] > mid { &mut f } else { &mut r }; q.0 += w.0[2]; q.1 += 1.; } let front = if f.1 > 0. { f.0 / f.1 } else { d.max[2] * 0.6 }; let rear = if r.1 > 0. { r.0 / r.1 } else { d.min[2] * 0.6 }; Size { lo: d.min, hi: d.max, front, rear: rear.min(front - 1.), wheel: d.wheels.first().map_or(0.35, |w| w.1), mass: d.params[0] } }
/// On a road: which, how far, how far to the right; dir: along (1) or against it (-1). Between two roads, or back onto one: the way and what comes after; into: how many metres behind the beginning of that road it ends
#[derive(Clone)] enum Where { Road { r: u32, s: f64, x: f64, dir: f64 }, Turn { bow: Bow, s: f64, to: Next, x: f64, into: f64 }, /* pushed off its way: how long it has stood still */ Loose { still: f64 } }
#[derive(Clone)] pub struct Other { pub id: u64, pub model: usize, pub paint: usize, at: Where, next: Option<Next>, pub pos: V3, pub x: V3, pub y: V3, pub z: V3, pub speed: f64, pub steer: f64, pub spin: f64, pub brake: bool, pub gas: f64, vel: V3, turn: f64, hold: f64, /* metres to the first thing in the way, in the last beat */ free: f64, own: f64, pub horn: bool, pub size: Size,
    /* where the next crossing takes it: -1 left, 1 right */ way: i8, /* has overtaken and wants back */ over: bool, /* whom it goes round, until it is past; it has left the middle of its lane for that */ dodge: Option<u64>, aside: bool, /* before it thinks about its lane again */ wait: f64, /* the lane it changes to, and for how long it has been signalling */ aim: Option<(f64, f64)>, /* light touches from the side that have not pushed it off its lane yet: speed and turn */ nudge: (f64, f64), /* how far to the right it moves, per metre */ slope: f64,
    /// Indicators: -1 left, 1 right, 2 both
    pub blink: i8, /* blows since the last look: where, which way it was pushed, how fast */ pub hits: Vec<(V3, V3, f64, bool)>, /* what went along it: where, which way it was pushed, how fast */ pub rubs: Vec<(V3, V3, V3)>, /* its panels, empty when it is whole */ pub parts: Vec<Part>, /* a wreck: it never drives on */ pub dead: bool, /* a police car after the player, driven by police.rs; how long the lamps of its siren have been on, s */ pub led: bool, pub siren: Option<f64>, /* what it hangs on (trailer.rs) */ pub tow: Option<Tie>, given: V3 }
impl Other {
    /// For the takes (take.rs): what is seen and heard of it, not where it wants to go
    pub fn write(&self, o: &mut crate::take::Put) { o.id(self.id); o.n(self.model as f64); o.n(self.paint as f64); o.p(self.pos); for v in [self.x, self.y, self.z, self.vel()] { o.v(v); } for x in [self.speed, self.steer, self.spin, self.gas] { o.n(x); } o.b(self.brake); o.b(self.horn); o.b(self.loose()); for v in [self.size.lo, self.size.hi, [self.size.front, self.size.rear, self.size.wheel]] { o.v(v); }
        o.n(self.blink as f64); o.n(self.parts.len() as f64); let hurt: Vec<_> = self.parts.iter().enumerate().filter(|p| !p.1.whole()).collect(); o.n(hurt.len() as f64); for (i, p) in hurt { o.n(i as f64); p.write(o); } }
    pub fn read(r: &mut crate::take::Get) -> Other { let (id, model, paint, pos) = (r.id(), r.n() as usize, r.n() as usize, r.p()); let [x, y, z, vel] = [r.v(), r.v(), r.v(), r.v()]; let [speed, steer, spin, gas] = [r.n(), r.n(), r.n(), r.n()]; let (brake, horn, loose) = (r.b(), r.b(), r.b()); let (lo, hi, [front, rear, wheel]) = (r.v(), r.v(), r.v());
        let (mut blink, mut parts) = (0, vec![]); if !r.old { blink = r.n() as i8; parts = vec![Part::default(); r.many()]; for _ in 0..r.many() { let i = r.n() as usize; let p = Part::read(r); if let Some(q) = parts.get_mut(i) { *q = p; } } }
        Other { led: false, siren: None, tow: None, given: [0.; 3], dead: false, way: 0, over: false, dodge: None, aside: false, wait: 2., aim: None, nudge: (0., 0.), slope: 0., blink, hits: vec![], rubs: vec![], parts, id, model, paint, at: if loose { Where::Loose { still: 0. } } else { Where::Road { r: 0, s: 0., x: 0., dir: 1. } }, next: None, pos, x, y, z, speed, steer, spin, brake, gas, vel, turn: 0., hold: 0., free: 99., own: 1., horn, size: Size { lo, hi, front, rear, wheel, mass: 1500. } } }
    /// One that drives straight on, along (1) or against (-1) the third axis. For the tests of others
    #[cfg(test)] pub fn stands(id: u64, pos: V3, dir: f64, speed: f64, size: Size) -> Other { Other { led: false, siren: None, tow: None, given: [0.; 3], dead: false, way: 0, over: false, dodge: None, aside: false, wait: 2., aim: None, nudge: (0., 0.), slope: 0., blink: 0, hits: vec![], rubs: vec![], parts: vec![], id, model: 0, paint: 0, at: Where::Loose { still: 0. }, next: None, pos, x: [dir, 0., 0.], y: [0., 1., 0.], z: [0., 0., dir], speed, steer: 0., spin: 0., brake: false, gas: 0., vel: [0., 0., dir * speed], turn: 0., hold: 0., free: 99., own: 1., horn: false, size } }
    /// A car of a film (cast.rs), put there anew for every picture. pos: its middle on the ground
    pub fn acts(id: u64, (model, paint, size): (usize, usize, Size), pos: V3, [x, y, z]: [V3; 3], vel: V3, parts: Vec<Part>) -> Other { Other { led: true, siren: None, tow: None, given: [0.; 3], dead: false, way: 0, over: false, dodge: None, aside: false, wait: 2., aim: None, nudge: (0., 0.), slope: 0., blink: 0, hits: vec![], rubs: vec![], parts, id, model, paint, at: Where::Loose { still: 0. }, next: None, pos, x, y, z, speed: dot(vel, z), steer: 0., spin: 0., brake: false, gas: 0., vel, turn: 0., hold: 0., free: 99., own: 1., horn: false, size } }
    /// How much room it takes, for the pilot
    pub fn thing(&self) -> Thing { let s = &self.size; Thing { at: add(self.pos, self.z, (s.hi[2] + s.lo[2]) / 2.), long: (s.hi[2] - s.lo[2]) / 2., wide: (s.hi[0] - s.lo[0]) / 2., z: self.z, vel: self.vel() } }
    /// Moved on by its speed
    pub fn later(&self, dt: f64) -> Other { let mut c = self.clone(); c.pos = add(c.pos, c.vel(), dt); c.spin += c.speed * dt / c.size.wheel; c }
    /// A moment between this one and the next
    pub fn between(&self, next: &Other, part: f64) -> Other { let mut c = self.clone(); if len(sub(next.pos, self.pos)) > 8. { return c; } c.pos = ease(self.pos, next.pos, part); (c.x, c.y, c.z) = (norm(ease(self.x, next.x, part)), norm(ease(self.y, next.y, part)), norm(ease(self.z, next.z, part))); (c.steer, c.spin) = (mix(self.steer, next.steer, part), mix(self.spin, next.spin, part)); c }
    pub fn vel(&self) -> V3 { if let Where::Loose { .. } = self.at { self.vel } else { mulk(self.z, self.speed) } }
    /// How fast a place on it moves
    pub fn vel_at(&self, at: V3) -> V3 { let r = sub(at, self.pos); add(self.vel(), [self.turn * r[2], 0., -self.turn * r[0]], 1.) }
    /// For the tests: what it is doing
    pub fn tell(&self) -> String { format!("{} {} next {:?} speed {:.1} hold {:.1} free {:.1} at {:.0?}", self.id, match &self.at { Where::Road { r, s, x, dir } => format!("road {r} at {s:.1} side {x:.1} dir {dir}"), Where::Turn { bow, s, to, .. } => format!("turn {s:.1} of {:.1} to {to:?}", bow.long), Where::Loose { still } => format!("loose {still:.0}") }, self.next, self.speed, self.hold, self.free, self.pos) }
    /// Off its way and sliding. One that is towed is not: it goes where the one in front goes
    /// The road it drives on, if it is on one
    pub fn road(&self) -> Option<u32> { match self.at { Where::Road { r, .. } => Some(r), _ => None } }
    pub fn loose(&self) -> bool { self.tow.is_none() && matches!(self.at, Where::Loose { .. }) }
    /// Moved by what it hangs on: speed and turn
    pub fn follow(&mut self, vel: V3, turn: f64, dt: f64) { (self.vel, self.turn, self.at) = (vel, turn, Where::Loose { still: 0. }); self.speed = dot(vel, self.z); self.spin += self.speed * dt / self.size.wheel; self.steer = 0.; }
    pub fn spin_rate(&self) -> f64 { self.turn }
    /// Lets go of what pulls it: it rolls on by itself
    pub fn unhook(&mut self) { self.tow = None; self.vel[1] = 0.; self.at = Where::Loose { still: 0. }; }
    /// Its outline from above
    pub fn hull(&self) -> Vec<P2> { let (l, h) = (self.size.lo, self.size.hi); hull([[l[0], l[2]], [h[0], l[2]], [h[0], h[2]], [l[0], h[2]]].map(|[a, b]| { let p = add(add(self.pos, self.x, a), self.z, b); [p[0], p[2]] }).to_vec()) }
    /// Remembers a blow for the dents
    /// fast: its share of the speed at which they met; other: it was a car
    pub fn hurt(&mut self, at: V3, n: V3, fast: f64, other: bool) { if fast > 1. && self.hits.len() < 16 { self.hits.push((at, n, fast, other)); } }
    /// Half its width
    pub fn wide(&self) -> f64 { (self.size.hi[0] - self.size.lo[0]) / 2. }
    /// What the indicators show now: lit left 2, right 4, blinking there 8, 16
    pub fn lamps(&self, time: f64) -> f32 { word(flash(self.blink, time * 1.45 + (self.id % 7) as f64 * 0.31), self.siren) }
    /// Driven from outside: it stands where this car stands. up: from the hubs of its shape to where the traffic measures
    pub fn lead(&mut self, c: &crate::vehicle::Vehicle, up: f64, input: crate::vehicle::Input) { self.at = Where::Loose { still: 0. }; self.pos = add(c.world(mulk(c.com, -1.)), c.y, up); (self.x, self.y, self.z, self.vel, self.given, self.turn) = (c.x, c.y, c.z, c.vel, c.vel, 0.); self.speed = c.speed(); self.steer = c.steer; self.spin += self.speed * crate::vehicle::STEP / self.size.wheel; (self.brake, self.gas, self.blink, self.horn) = (input.brake > 0.1, input.gas, 0, false); }
    /// What others have pushed it since then: speed and turn
    pub fn shoved(&self) -> (V3, f64) { if self.given == [0.; 3] { ([0.; 3], 0.) } else { (sub(self.vel, self.given), self.turn) } }
    /// No longer driven from outside: it rolls to a stop and goes back to the traffic
    pub fn free(&mut self) { (self.led, self.siren, self.given) = (false, None, [0.; 3]); self.vel[1] = 0.; self.at = Where::Loose { still: 0. }; }
    /// It stands there on purpose: nobody takes it away because it has stood for long
    pub fn waits(&mut self) { if let Where::Loose { still } = &mut self.at { *still = still.min(1.); } }
    /// A push (N·s) at a place: off its way it goes, sliding and turning
    /// A light touch leaves it on its lane, only faster or slower; many of them from the side add up
    pub fn push(&mut self, at: V3, j: V3) {
        if let Some(t) = &mut self.tow { t.kick = add(t.kick, j, 1.); return; }
        if !self.loose() { let r = sub(at, self.pos); let (long, wide) = (self.size.hi[2] - self.size.lo[2], self.size.hi[0] - self.size.lo[0]); let dv = mulk(j, 1. / self.size.mass); let turn = (r[2] * j[0] - r[0] * j[2]) / (self.size.mass * (long * long + wide * wide) / 12.); self.nudge.0 += dot(dv, right(self.z)); self.nudge.1 += turn;
            if self.nudge.0.abs() < 1. && self.nudge.1.abs() < 0.35 && !self.dead { self.speed = (self.speed + dot(dv, self.z)).max(0.); return; } let (side, turn) = (self.nudge.0 - dot(dv, right(self.z)), self.nudge.1 - turn); self.nudge = (0., 0.); self.vel = add(self.vel(), right(self.z), side); self.turn = turn; self.at = Where::Loose { still: 0. }; }
        self.vel = add(self.vel(), [j[0], 0., j[2]], 1. / self.size.mass); let r = sub(at, self.pos); let long = self.size.hi[2] - self.size.lo[2]; let wide = self.size.hi[0] - self.size.lo[0];
        self.turn = clamp(self.turn + (r[2] * j[0] - r[0] * j[2]) / (self.size.mass * (long * long + wide * wide) / 12.), -4., 4.); self.at = Where::Loose { still: -0.3 }; (self.aim, self.over, self.slope) = (None, false, 0.);
    }
}
/// Something that others must not drive into: middle, half length, half width, direction, speed
#[derive(Clone, Copy)] pub struct Thing { pub at: V3, pub long: f64, pub wide: f64, pub z: V3, pub vel: V3 }

pub struct Traffic { pub partner: Option<Thing>, /* what can be towed, by the number of the model; empty: nothing */ pub rigs: std::sync::Arc<Vec<Rig>>, pub cars: Vec<Other>, /// Blows on what the player tows since they were read last: the other car, where, the push on the towed one (N·s)
    pub shocks: Vec<(u64, V3, V3)>, /// Cars come and go around this place; None: around the player's car
    pub hub: Option<V3>, sizes: Vec<Size>, paints: Vec<usize>, /* how many of the last models are police cars that may be on patrol, 0: none */ pub cops: usize, civil: usize, pub most: usize, /* models beyond the game's lists that join the others, one car in nine (beyond.rs, `hidden-cars`) */ pub guests: Vec<(usize, Size, usize)>, /* for the tests: how often a lane was changed, and how often to overtake */ pub changes: [usize; 2], time: f64, next: u64, rnd: Random, tick: f64, /* the part of the city that is open, in a mission of the story */ pub lock: Option<std::sync::Arc<crate::locks::Lock>> }
/// Cars appear where nobody looks, or this far away (SIGHT), as in the game, where nobody sees them come: there a whole road is filled when it is 350 m away.
/// `most` counts those within 250 m, about 86 in the game; as many as belong to the ring beyond are added
const NEAR: f64 = 70.; const SIGHT: f64 = 300.; const FAR: f64 = 350.; const GONE: f64 = 400.; const RING: f64 = 250.; pub const FULL: f64 = 90.; const BEAT: f64 = 1. / 60.;
impl Traffic {
    pub fn new(sizes: Vec<Size>, paints: Vec<usize>, most: usize) -> Traffic { Traffic { partner: None, rigs: Default::default(), cars: vec![], shocks: vec![], hub: None, cops: 0, civil: sizes.len().min(MODELS.len()), sizes, paints, most, guests: vec![], changes: [0; 2], time: 0., next: 100, rnd: Random(0x5DEECE66D1234567), tick: 0., lock: None } }
    pub fn clear(&mut self) { self.cars.clear(); }
    /// How many there are in all, with those beyond the ring in which they are counted: the streets are about as many everywhere, so it goes by the area
    fn whole(&self) -> usize { (self.most as f64 * (FAR / RING).powi(2)).round() as usize }
    /// Shows a moment of a take. time: for the lights at the crossings
    pub fn show(&mut self, cars: Vec<Other>, time: f64) { (self.cars, self.time, self.tick) = (cars, time, 0.); }
    /// Seconds since the last beat, for drawing between two
    pub fn rest(&self) -> f64 { self.tick }
    pub fn time(&self) -> f64 { self.time }
    /// Moves everything. me: the player's car, seen: does the camera see a place
    pub fn step(&mut self, roads: &Roads, land: &dyn Land, me: Thing, walkers: &[Thing], seen: &dyn Fn(V3) -> bool, dt: f64) {
        self.tick += dt; let mut n = 0; while self.tick >= BEAT && n < 6 { self.tick -= BEAT; n += 1; self.beat(roads, land, me, walkers); } if n == 6 { self.tick = 0.; } if n == 0 { return; }
        let hub = self.hub.unwrap_or(me.at); /* 0x410680: no car stands on a closed road */ let lock = &self.lock; self.cars.retain(|c| c.led || c.tow.is_some() || c.road().is_none_or(|r| lock.as_ref().is_none_or(|l| l.opens(r)))); self.cars.retain(|c| { let d = len(sub(c.pos, hub)); let d = self.partner.map_or(d, |p| d.min(len(sub(c.pos, p.at)))); c.tow.is_some() || d < GONE && (c.pos[1] > -20.) && !(matches!(c.at, Where::Loose { still } if still > 25.) && d > 60. && !seen(c.pos)) }); self.orphans(); let most = self.whole(); /* seen from above few places are left where nobody looks */ for _ in 0..if self.hub.is_some() { 12 } else { 3 } { if self.cars.len() < most { self.add(roads, land, me, seen, NEAR); } }
    }
    /// Fills the streets at once, also those that are seen: after a jump to another place
    pub fn fill(&mut self, roads: &Roads, land: &dyn Land, me: Thing) { self.cars.retain(|c| c.tow.is_some_and(|t| t.lead == 0)); /* what hangs on the player's car comes along */ for _ in 0..self.whole() * 12 { if self.cars.len() < self.whole() { self.add(roads, land, me, &|_| false, 22.); } } }
    /// The traffic of the next moments, for the pilot: where every car within `reach` metres will be, every `every` beats. mine: the player's car in each beat
    pub fn foretell(&self, roads: &Roads, land: &dyn Land, mine: &[Thing], walkers: &[Thing], every: usize, reach: f64) -> Vec<Vec<Thing>> {
        let Some(me) = mine.first() else { return vec![vec![]] }; let mut t = Traffic { partner: None, rigs: self.rigs.clone(), cars: self.cars.iter().filter(|c| len(sub(c.pos, me.at)) < reach && c.tow.is_none_or(|t| t.lead != 0)).cloned().collect(), shocks: vec![], hub: None, cops: 0, civil: 0, sizes: vec![], paints: vec![], most: 0, guests: vec![], changes: [0; 2], time: self.time, next: self.next, rnd: Random(self.rnd.0), tick: 0., lock: self.lock.clone() }; let mut out = vec![];
        for (k, me) in mine.iter().enumerate() { t.beat(roads, land, *me, walkers); if k % every == every - 1 { out.push(t.cars.iter().map(|c| Thing { at: add(c.pos, c.z, (c.size.hi[2] + c.size.lo[2]) / 2.), long: (c.size.hi[2] - c.size.lo[2]) / 2., wide: (c.size.hi[0] - c.size.lo[0]) / 2., z: c.z, vel: c.vel() }).collect()); } } out
    }
    /// Is this road closed to the traffic?
    fn shut(&self, road: u32) -> bool { self.lock.as_ref().is_some_and(|l| !l.opens(road)) }
    fn add(&mut self, roads: &Roads, land: &dyn Land, me: Thing, seen: &dyn Fn(V3) -> bool, near: f64) {
        let around = self.partner.filter(|_| self.rnd.next() < 0.5).unwrap_or(me);
        let hub = self.hub.unwrap_or(around.at); let all = roads.around(hub[0], hub[2], FAR); if all.is_empty() { return; } let pick = |r: &mut Random, n: usize| ((r.next() * n as f64) as usize).min(n - 1); let (r, s) = all[pick(&mut self.rnd, all.len())]; if self.shut(r) { return; } let lanes: Vec<_> = roads.lanes(r, s).iter().filter(|l| matches!(l.way, 1 | 2) && l.wide > 2.4).collect(); if lanes.is_empty() { return; }
        let l = lanes[pick(&mut self.rnd, lanes.len())]; let dir = if l.way == 1 { 1. } else { -1. }; let left = if dir > 0. { roads.roads[r as usize].long - s } else { s }; if left < 12. { return; } let (p, t) = roads.beside(r, s, l.mid); let d = len(sub(p, hub)); if d < near || d > FAR || (p[1] - hub[1]).abs() > 60. || (d < SIGHT || self.hub.is_some()) && seen(p) || len(sub(p, me.at)) < 10. || self.partner.is_some_and(|q| len(sub(p, q.at)) < 10.) { return; }
        if self.cars.iter().any(|c| len(sub(c.pos, p)) < 14.) { return; } let odds = roads.odds(r); let mut x = self.rnd.next() * odds.iter().map(|q| q.1).sum::<f64>(); let heavy = self.rigs.len() >= FIXED; let mut model = odds.iter().find(|q| { x -= q.1; x < 0. }).and_then(|q| MODELS.iter().position(|m| *m == q.0).filter(|m| *m < self.civil).or_else(|| HEAVY.iter().position(|m| heavy && *m == q.0).map(|k| POLICE.end + k))).unwrap_or_else(|| pick(&mut self.rnd, self.civil)); let patrols: Vec<V3> = self.cars.iter().filter(|c| c.model >= self.civil && c.model < self.civil + self.cops).map(|c| c.pos).collect(); /* the game's: 5 patrol cars at most, at least 250 m from each other */ if self.cops > 0 && self.next % 6 == 0 && self.sizes.len() >= self.civil + self.cops && patrols.len() < 5 && patrols.iter().all(|q| len(sub(*q, p)) >= 250.) { model = self.civil + self.next as usize / 6 % self.cops; } let mut guest = None; if model < self.civil && !self.guests.is_empty() && self.next % 9 == 4 { guest = Some(self.guests[self.next as usize / 9 % self.guests.len()]); } let (model, size, paints) = guest.unwrap_or_else(|| (model, self.sizes[model], self.paints[model])); let paint = pick(&mut self.rnd, paints.max(1)); let own = 0.85 + 0.3 * self.rnd.next(); let z = mulk(t, dir); self.next += 1;
        let mut c = Other { led: false, siren: None, tow: None, given: [0.; 3], dead: false, way: 0, over: false, dodge: None, aside: false, wait: 2., aim: None, nudge: (0., 0.), slope: 0., blink: 0, hits: vec![], rubs: vec![], parts: vec![], id: self.next, model, paint, at: Where::Road { r, s, x: l.mid, dir }, next: None, pos: p, x: mulk(right(z), -1.), y: [0., 1., 0.], z, speed: roads.speed(r) * own * 0.8, steer: 0., spin: 0., brake: false, gas: 0.2, vel: [0.; 3], turn: 0., hold: 0., free: 99., own, horn: false, size };
        if !stand(&mut c, land, p, z, 6.) { return; } let (id, kind, back) = (c.id, self.rigs.get(model).map_or(0, |r| r.kind), add(p, z, -11.)); let free = !self.cars.iter().any(|c| len(sub(c.pos, back)) < 12.) && len(sub(back, me.at)) > 16. && self.partner.is_none_or(|q| len(sub(back, q.at)) > 16.); if kind == trailer::TRACTOR && !free { return; } self.cars.push(c);
        // 0x77ADA0: a tractor always has a trailer, a tow truck every fourth time another car of these streets
        if kind == trailer::TRACTOR { self.behind(id, FIXED - 1, 0, land); } else if kind == trailer::TRUCK && free && self.rnd.next() < 0.25 { let k = pick(&mut self.rnd, self.civil); if self.sizes[k].mass < 5000. { let paint = pick(&mut self.rnd, self.paints[k].max(1)); self.behind(id, k, paint, land); } }
    }
    /// A car of this model behind another one, straight and hitched up. Returns its number
    pub fn behind(&mut self, lead: u64, model: usize, paint: usize, land: &dyn Land) -> Option<u64> {
        let l = self.cars.iter().find(|c| c.id == lead)?; let (own, rig) = (self.rigs.get(l.model)?, self.rigs.get(model)?); let to = trailer::spot(l, own.hook?); let (z, vel) = (l.z, l.vel()); self.next += 1; let mut c = Other::acts(self.next, (model, paint, *self.sizes.get(model)?), add(to, z, -40.), [l.x, l.y, l.z], vel, vec![]); c.led = false; c.tow = Some(Tie { lead, ..Tie::default() }); trailer::hang(&mut c, rig, own, to, z, vel, land, BEAT); self.cars.push(c); Some(self.next)
    }
    /// What hangs on a car that is no longer there goes with it
    fn orphans(&mut self) { let all: Vec<u64> = self.cars.iter().map(|c| c.id).collect(); self.cars.retain(|c| c.tow.is_none_or(|t| t.lead == 0 || all.contains(&t.lead))); }
    /// What hangs on a car; 0: on the player's
    pub fn towed(&self, lead: u64) -> Option<&Other> { self.cars.iter().find(|c| c.tow.is_some_and(|t| t.lead == lead)) }
    /// A model the traffic did not know joins its list (above.rs)
    pub fn learn(&mut self, model: usize, d: &crate::data::Drive) { let all = std::sync::Arc::make_mut(&mut self.rigs); if all.len() <= model { all.resize(model + 1, Rig::default()); } all[model] = Rig::of(d); }
    /// Where a car is drawn, so long after the last beat. own: the hook of the player's car in this picture. Nose and hook stay together
    pub fn shown(&self, c: &Other, rest: f64, own: Option<V3>) -> V3 {
        let plain = add(c.pos, c.vel(), rest); let (Some(t), Some(rig)) = (c.tow, self.rigs.get(c.model)) else { return plain }; if t.left > 0. { return plain; } let to = if t.lead == 0 { own } else { self.cars.iter().find(|l| l.id == t.lead).and_then(|l| Some(add(trailer::spot(l, self.rigs.get(l.model)?.hook?), l.vel(), rest))) }; to.map_or(plain, |to| sub(to, sub(trailer::spot(c, rig.nose), c.pos)))
    }
    /// Everything towed by the traffic goes after the one in front; a push on it is felt there
    fn haul(&mut self, land: &dyn Land) {
        let rigs = self.rigs.clone(); for i in 0..self.cars.len() { let Some(t) = self.cars[i].tow.filter(|t| t.lead != 0) else { continue }; let (Some(k), Some(rig)) = (self.cars.iter().position(|c| c.id == t.lead), rigs.get(self.cars[i].model)) else { continue }; let m = self.cars[i].size.mass; let l = &mut self.cars[k]; let Some(own) = rigs.get(l.model) else { continue }; let Some(hook) = own.hook else { continue }; if l.dead && own.kind == trailer::TRUCK { self.cars[i].unhook(); continue; }
            if len(t.kick) > 1. { let (at, share) = (trailer::spot(l, hook), l.size.mass / (l.size.mass + m)); l.push(at, mulk(t.kick, share)); } let (to, z, vel, brake) = (trailer::spot(l, hook), l.z, l.vel(), l.brake); let c = &mut self.cars[i]; if let Some(t) = &mut c.tow { t.kick = [0.; 3]; } trailer::hang(c, rig, own, to, z, vel, land, BEAT); c.brake = brake; c.blink = 0; }
    }
    /// The car with this number, no longer one of them: the player takes it over (above.rs)
    pub fn release(&mut self, id: u64) -> Option<Other> { let i = self.cars.iter().position(|c| c.id == id)?; Some(self.cars.remove(i)) }
    /// A car that the player has left. Along a lane it drives on at once, anywhere else it first rolls to a stop, a wreck for good. model: its number among the models, pos: its own middle on the ground, z: where it points. Returns its number
    pub fn adopt(&mut self, roads: &Roads, land: &dyn Land, (model, paint, size): (usize, usize, Size), pos: V3, z: V3, vel: V3, parts: Vec<Part>, dead: bool) -> u64 {
        self.next += 1; let z = norm([z[0], 0., z[2]]); let fast = dot(vel, z); let calm = !dead && fast > -1. && dot(vel, right(z)).abs() < 3.; let at = if calm { back(roads, land, pos, z, fast.max(0.)) } else { None }.unwrap_or(Where::Loose { still: 0. });
        let mut c = Other { led: false, siren: None, tow: None, given: [0.; 3], dead, way: 0, over: false, dodge: None, aside: false, wait: 2., aim: None, nudge: (0., 0.), slope: 0., blink: 0, hits: vec![], rubs: vec![], parts, id: self.next, model, paint, at, next: None, pos, x: mulk(right(z), -1.), y: [0., 1., 0.], z, speed: fast.max(0.), steer: 0., spin: 0., brake: false, gas: 0.2, vel: [vel[0], 0., vel[2]], turn: 0., hold: 0., free: 99., own: 1., horn: false, size };
        if let Some(g) = land.ground(pos[0], pos[2], pos[1] + 1.) { c.pos[1] = g.h; } let p = c.pos; stand(&mut c, land, p, z, 1.5); self.cars.push(c); self.next
    }
    fn beat(&mut self, roads: &Roads, land: &dyn Land, me: Thing, walkers: &[Thing]) {
        self.time += BEAT; let time = self.time; let things: Vec<(u64, Thing)> = self.cars.iter().map(|c| (c.id, Thing { at: add(c.pos, c.z, (c.size.hi[2] + c.size.lo[2]) / 2.), long: (c.size.hi[2] - c.size.lo[2]) / 2., wide: (c.size.hi[0] - c.size.lo[0]) / 2., z: c.z, vel: c.vel() })).chain([(0, me)]).chain(self.partner.map(|q| (0, q))).chain(walkers.iter().map(|w| (1, *w))).collect();
        // the ways across crossings that are being driven now: who, from where, the points still ahead, how fast
        let mut taken: Vec<(u64, V3, Vec<V3>, f64)> = self.cars.iter().filter_map(|c| match &c.at { Where::Turn { bow, s, .. } => Some((c.id, bow.at(0.).0, points(bow, *s - 3.), c.speed)), _ => None }).collect();
        // whoever has waited long at a crossing is let through: nobody new starts across its way
        let wish: Vec<(u64, f64, V3, Vec<V3>)> = self.cars.iter().filter(|c| c.hold > 10. && c.free > 8.).filter_map(|c| { let (Where::Road { r, s, x, dir }, Some(n)) = (&c.at, c.next) else { return None }; let long = roads.roads[*r as usize].long; if (if *dir > 0. { long - s } else { *s }) > c.size.hi[2] + 7. || !roads.green(*r, (*dir > 0.) as u8, time) { return None; } let (p, t) = roads.beside(*r, if *dir > 0. { long } else { 0. }, *x); turn(roads, p, mulk(t, *dir), n, *x * dir).map(|b| (c.id, c.hold, p, points(&b.0, 0.))) }).collect();
        // which lanes the cars are in, and which they are moving to; and who has been pushed off its way
        let lanes: Vec<(u64, u32, f64)> = self.cars.iter().filter_map(|c| match (&c.at, c.aim) { (Where::Road { r, .. }, Some(a)) => Some((c.id, *r, a.0)), _ => None }).collect(); let off: Vec<u64> = self.cars.iter().filter(|c| c.loose()).map(|c| c.id).collect(); let changes = &mut self.changes; let tied: Vec<(u64, u64)> = self.cars.iter().filter_map(|c| c.tow.map(|t| (t.lead, c.id))).collect();
        for c in &mut self.cars {
            c.horn = false; if c.led || c.tow.is_some() { continue; } c.nudge.0 *= 1. - 3. * BEAT; c.nudge.1 *= 1. - 3. * BEAT; if c.loose() { slide(c, roads, land); c.blink = 2; continue; }
            if c.next.is_none() { if let Where::Road { r, dir, .. } = c.at { let end = (dir > 0.) as u8; let mut ways = roads.ways(r, end); if let Some(l) = &self.lock { if ways.iter().any(|q| l.opens(q.0)) { ways.retain(|q| l.opens(q.0)); } } if !ways.is_empty() { // straight on more often than round a corner
                let from = mulk(roads.at(r, if end == 1 { roads.roads[r as usize].long } else { 0. }).1, dir); let w: Vec<f64> = ways.iter().map(|q| { let t = mulk(roads.at(q.0, if q.1 == 0 { 0. } else { roads.roads[q.0 as usize].long }).1, if q.1 == 0 { 1. } else { -1. }); let k = dot(from, t); if q.0 == r || k < -0.6 { 1e-6 } else if k > 0.8 { 3. } else { 1. } }).collect(); let mut x = self.rnd.next() * w.iter().sum::<f64>(); c.next = ways.iter().zip(&w).find(|q| { x -= q.1; x < 0. }).map(|q| *q.0).or(ways.first().copied());
                c.way = c.next.map_or(0, |q| { let t = mulk(roads.at(q.0, if q.1 == 0 { 0. } else { roads.roads[q.0 as usize].long }).1, if q.1 == 0 { 1. } else { -1. }); let k = dot(right(from), t); if k > 0.5 { 1 } else if k < -0.5 { -1 } else { 0 } }); } } }
            // how fast: the road, the bends ahead, the lights
            let nose = c.size.hi[2]; let (mut want, mut gap, mut lead) = (0f64, 1e9f64, 0f64); let mut path: Vec<(V3, V3)> = vec![]; let brake = c.speed * c.speed / 5. + 14.; let ahead = |d: f64| place(roads, c, d);
            let mut d = 0.; while d < brake.min(70.) { path.push(ahead(d + nose)); d += 2.5; }
            match &c.at { Where::Road { r, s, dir, .. } => { want = roads.speed(*r) * c.own; let left = if *dir > 0. { roads.roads[*r as usize].long - s } else { *s }; let end = (*dir > 0.) as u8; let stop = left - nose - 1.; /* the game's: the stop is counted back from the end of green with the road's speed and braked for in every phase, so it lies further on while green lasts */ let wall = if c.next.is_none() { stop } else { stop + roads.open(*r, end, time) * roads.speed(*r) }; if (wall < 1e8 && stop > -1.5 && stop > c.speed * c.speed / 14. - 1.) || c.next.is_none() { if wall < gap { gap = wall.max(0.); lead = 0.; } } } Where::Turn { to, .. } => want = roads.speed(to.0) * c.own, _ => {} }
            // a crossing is entered only when nobody is on a way that cuts ours. Those from the same lane may follow, and whoever is already past the line goes on
            if let (Where::Road { r, s, x, dir }, Some(n)) = (&c.at, c.next) { let long = roads.roads[*r as usize].long; let stop = if *dir > 0. { long - s } else { *s } - nose - 1.; if stop > -0.8 && stop < brake { let (p, t) = roads.beside(*r, if *dir > 0. { long } else { 0. }, *x); if let Some((bow, _)) = turn(roads, p, mulk(t, *dir), n, *x * dir) { if bow.long > 7. {
                let mine = points(&bow, 0.); let cuts = |from: V3, way: &[V3]| len(sub(from, p)) > 2.5 && way.iter().any(|a| mine.iter().any(|b| { let d = sub(*a, *b); d[0] * d[0] + d[2] * d[2] < 8.5 && d[1].abs() < 4. })); 
                // on a wide crossing the ways meet only after many metres: it is enough when one of the two is through before the other one comes. Points lie 2 m apart, a standing car starts at about 2 m/s²
                let (now, go) = (c.speed, stop.max(0.)); let when = |d: f64| ((now * now + 4. * d).sqrt() - now) / 2.; let meets = |q: &(u64, V3, Vec<V3>, f64)| len(sub(q.1, p)) > 2.5 && q.2.iter().enumerate().any(|(i, a)| mine.iter().enumerate().any(|(k, b)| { let d = sub(*a, *b); if d[0] * d[0] + d[2] * d[2] >= 8.5 || d[1].abs() >= 4. { return false; } let (his, my) = ((i as f64 * 2. - 3.).max(0.), k as f64 * 2. + go); (his + 6.) / q.3.max(4.) + 1.5 > when(my) && when(my + 7.) + 1.5 > his / 14. }));
                if taken.iter().any(|q| q.0 != c.id && meets(q)) || wish.iter().any(|q| q.0 != c.id && q.1 > c.hold && cuts(q.2, &q.3)) { if stop < gap { gap = stop.max(0.); lead = 0.; } } else if stop < 5. && gap > stop + 2. && c.free > stop + 6. && !taken.iter().any(|q| q.0 == c.id) { taken.push((c.id, p, mine, c.speed)); }
            } } } }
            // two that are on ways that cut each other: whoever would come second to the place stops before it
            if let (Where::Turn { bow, s, .. }, true) = (&c.at, c.hold < 6.) { let (from, mine) = (bow.at(0.).0, points(bow, *s)); for q in taken.iter().filter(|q| q.0 != c.id && len(sub(q.1, from)) > 2.5) {
                let close = |a: &V3, b: &V3| { let d = sub(*a, *b); d[0] * d[0] + d[2] * d[2] < 8.5 && d[1].abs() < 4. }; let Some((k, i)) = mine.iter().enumerate().find_map(|(k, b)| q.2.iter().position(|a| close(a, b)).map(|i| (k, i))) else { continue }; let last = q.2.iter().rposition(|a| mine.iter().any(|b| close(a, b))).unwrap_or(i);
                let (my, his) = (k as f64 * 2. - nose, i as f64 * 2. - 3. - nose); if my < 0.5 { continue; } let (when, his_when) = (my / c.speed.max(2.), his / q.3.max(2.)); let first = his_when < when || his_when == when && q.0 < c.id;
                if first && (last as f64 * 2. + 1. + nose) / q.3.max(2.) + 0.5 > when && my - 1.5 < gap { gap = (my - 1.5).max(0.); lead = 0.; }
            } }
            for w in path.windows(2) { let bend = len(sub(w[1].1, w[0].1)) / 2.5; if bend > 0.004 { want = want.min((2.6 / bend).sqrt().max(3.)); } }
            // the first thing on the way
            let (mut who, mut block, mut room) = (0, None, 2.2); c.free = 99.; for (id, t) in things.iter().filter(|t| t.0 != c.id && !tied.contains(&(c.id, t.0)) && dot(sub(t.1.at, c.pos), sub(t.1.at, c.pos)) < 6400.) {
                let half = (c.size.hi[0] - c.size.lo[0]) / 2. + 0.35; for (i, (p, z)) in path.iter().enumerate() {
                    let q = sub(t.at, *p); if q[1].abs() > 4. { continue; } let (l, m) = (dot(q, t.z), dot(q, right(t.z))); let same = dot(*z, t.z).abs(); let grow = half * same + 1.2 * (1. - same); if l.abs() < t.long + 1.25 + half * (1. - same) && m.abs() < t.wide + grow {
                        let cross = dot(*z, t.z) < 0.5; if *id > 1 && cross && c.id < *id && len(t.vel) > 0.5 { break; } // of two that cross, the older one goes first
                        let g = i as f64 * 2.5 - 1.2; c.free = c.free.min(g); if g < gap { gap = g.max(0.); lead = dot(t.vel, *z).max(if *id == 0 { -15. } else { 0. }); who = *id; block = Some(*id); room = if off.contains(id) || *id == 0 && len(t.vel) < 0.5 { 5.5 } else { 2.2 }; } break; } } }
            // the player is watched where he will be in the next two seconds and a half: one who cuts in, crosses or comes the wrong way is braked for in time
            for me in [Some(me), self.partner].into_iter().flatten() { if len(me.vel) > 1. && dot(sub(me.at, c.pos), sub(me.at, c.pos)) < 14400. { let half = (c.size.hi[0] - c.size.lo[0]) / 2. + 0.35; for k in 1..=10 { let t = k as f64 * 0.25; let at = add(me.at, me.vel, t); let hit = path.iter().position(|(p, z)| { let q = sub(at, *p); let same = dot(*z, me.z).abs(); q[1].abs() < 4. && dot(q, me.z).abs() < me.long + 1.25 + half * (1. - same) && dot(q, right(me.z)).abs() < me.wide + half * same + 1.2 * (1. - same) }); let Some(i) = hit else { continue };
                let g = i as f64 * 2.5 - 1.2; let mine = c.speed * t; if g < mine - 6. || g > mine + 14. { continue; } if g < gap { gap = g.max(0.); lead = dot(me.vel, path[i].1).max(-15.); who = 0; block = Some(0); room = 2.2; } break; } } }
            let (most, soft) = (2.2 * c.own, 3.2); let safe = if c.aim.is_some_and(|a| a.1 > READY) { 2.2 } else { room } + (c.speed * 1.1 + c.speed * (c.speed - lead) / (2. * (most * soft).sqrt())).max(0.); let mut a = most * (1. - (c.speed / want.max(0.5)).powi(4) - if gap < 1e8 { (safe / gap.max(0.4)).powi(2) } else { 0. }); a = clamp(a, -9., most);
            if gap > 1e8 { block = None; }
            think(roads, c, &things, &lanes, changes, (want, gap, lead, block, room > 3.), &off);
            c.blink = match (&c.at, c.aim) { (Where::Road { x, dir, .. }, Some((m, _))) => if (m - x) * dir > 0. { 1 } else { -1 }, (Where::Turn { .. }, _) => c.way, (Where::Road { r, s, dir, .. }, None) if (if *dir > 0. { roads.roads[*r as usize].long - s } else { *s }) < 45. => c.way, _ => 0 };
            c.hold = if c.speed < 0.5 && gap < 6. { c.hold + BEAT } else { 0. }; if c.hold > 9. && who > 1 { a = 1.; } /* nobody waits for ever */ /* the game's two reasons (0x776670): somebody off his lane whom he goes round by more than 1 m, for as long as that lasts (0x774C60), and one who moves across at more than 2.5 m/s, or along at more than 10, and holds him below 10 m/s (0x774930). `Why::Dodges` */ if let Some(id) = c.dodge { match things.iter().find(|t| t.0 == id) { Some((_, t)) if dot(sub(t.at, c.pos), c.z) > -t.long && dot(sub(t.at, c.pos), sub(t.at, c.pos)) < 2500. => c.horn = c.speed > 1. && c.speed > dot(t.vel, c.z) && c.aim.is_none_or(|a| a.1 > READY), _ => c.dodge = None } }
            if let Some((_, t)) = things.iter().find(|t| Some(t.0) == block && (t.0 == 0 || off.contains(&t.0))) { if (dot(t.vel, right(c.z)).abs() > 2.5 || dot(t.vel, c.z).abs() > 10.) && gap < 15. && a < 0. { c.horn = true; } }
            c.speed = (c.speed + a * BEAT).max(0.); c.brake = a < -0.6 || c.speed < 0.3; c.gas = clamp(a / most, 0., 1.) * 0.6; let go = c.speed * BEAT; let z = c.z; advance(roads, c, go); let (p, t) = place(roads, c, 0.); if !matches!(c.at, Where::Road { .. }) { c.slope *= 1. - (go / 4.).min(1.); } let k = c.slope * if let Where::Road { dir, .. } = c.at { dir } else { 1. }; let t = norm(add(t, right(t), k)); let bend = dot(sub(t, z), right(z)); c.steer += (clamp(-bend / go.max(0.02) * (c.size.front - c.size.rear), -0.6, 0.6) - c.steer) * 0.12; c.spin += go / c.size.wheel; if !stand(c, land, p, t, 2.5) { c.pos = p; }
        }
        self.haul(land); for i in 0..self.cars.len() { for j in 0..i { let (a, b) = self.cars.split_at_mut(i); let (a, b) = (&mut a[j], &mut b[0]); let mine = |c: &Other| c.tow.is_some_and(|t| t.lead == 0); if !a.loose() && !b.loose() && !mine(a) && !mine(b) || a.tow.is_some_and(|t| t.lead == b.id) || b.tow.is_some_and(|t| t.lead == a.id) || len(sub(a.pos, b.pos)) > 7. + (a.size.hi[2] - 2.5).max(0.) + (b.size.hi[2] - 2.5).max(0.) { continue; }
            if let Some((at, j)) = knock(a, b) { if self.shocks.len() < 16 { if mine(a) { self.shocks.push((b.id, at, j)); } else if mine(b) { self.shocks.push((a.id, at, mulk(j, -1.))); } } } } }
    }
}
/// Two cars, one of them at least knocked off its way or towed by the player. Returns where they met and the push on the first one, when they came fast enough
fn knock(a: &mut Other, b: &mut Other) -> Option<(V3, V3)> {
    let mut met = None; if let Some(o) = crate::collision::overlap(&a.hull(), &b.hull()) { let n = [o.n[0], 0., o.n[1]]; let v = dot(sub(a.vel(), b.vel()), n); if v < -0.8 { let k = -v / (1. / a.size.mass + 1. / b.size.mass) * 1.1; let at = [o.at[0], a.pos[1], o.at[1]]; let part = b.size.mass / (a.size.mass + b.size.mass); a.hurt(at, n, -v * part, true); b.hurt(at, mulk(n, -1.), -v * (1. - part), true); a.push(at, mulk(n, k)); b.push(at, mulk(n, -k)); met = Some((at, mulk(n, k))); }
        // Whoever slides slowly into another one also stops there, and what stands inside of the other comes out again: until 2026-12-30 cars that were knocked stood up to 1.6 m deep in each other
        let (n, free) = ([o.n[0], 0., o.n[1]], [&*a, &*b].map(|c| c.loose() && !c.led)); let share = match free { [true, true] => b.size.mass / (a.size.mass + b.size.mass), [true, false] => 1., [false, true] => 0., _ => return met };
        let v = dot(sub(a.vel(), b.vel()), n).min(0.); let out = (o.depth - 0.01).clamp(0., 5. * BEAT); for (c, k) in [(a, share), (b, share - 1.)] { if k != 0. { c.vel = add(c.vel, n, -v * k); c.pos = add(c.pos, n, out * k); } }
    } met
}
/// How long a car signals before it changes the lane, s
const READY: f64 = 0.8;
/// Metres it takes to turn the wheel
fn reach(speed: f64) -> f64 { 1.5 + speed * 0.45 }
/// Would another lane be better? It goes over when somebody slower is ahead and there is room beside, and comes back to the right after overtaking.
/// now: how fast it wants to go, how far it is to the first thing in the way, how fast that goes, who it is, does it stand there for good
fn think(roads: &Roads, c: &mut Other, things: &[(u64, Thing)], lanes: &[(u64, u32, f64)], changes: &mut [usize; 2], (want, gap, lead, block, stuck): (f64, f64, f64, Option<u64>, bool), off: &[u64]) {
    let Where::Road { r, s, x, dir } = c.at else { return }; c.wait -= BEAT; let begins = c.aim.is_some_and(|a| a.1 <= READY && a.1 + BEAT > READY); if !begins && (c.aim.is_some() || c.wait > 0.) { return; }
    if !begins { c.wait = 0.4; } let left = if dir > 0. { roads.roads[r as usize].long - s } else { s }; let half = [c.wide(), (c.size.hi[2] - c.size.lo[2]) / 2.]; let mid = (c.size.hi[2] + c.size.lo[2]) / 2.;
    let slow = block.is_some() && lead < want * 0.85 && gap < 15. + c.speed * 2.; if !begins && (left < if stuck { 14. } else { 30. + c.speed * 2. } || !slow && !c.over) { return; }
    // everything on this road near the car: how far ahead, where across, half its length and width there, its speed
    let near: Vec<(f64, f64, f64, f64, f64, Option<f64>)> = things.iter().filter(|t| t.0 != c.id && len(sub(t.1.at, c.pos)) < 90. && (t.1.at[1] - c.pos[1]).abs() < 5.).map(|(id, t)| { let (a, b) = roads.along(r, s, t.at); let z = mulk(roads.at(r, a).1, dir); let (cos, sin) = (dot(z, t.z).abs(), dot(right(z), t.z).abs()); ((a - s) * dir - mid, b, t.long * cos + t.wide * sin, t.long * sin + t.wide * cos, dot(t.vel, z), lanes.iter().find(|l| l.0 == *id && l.1 == r).map(|l| l.2)) }).collect();
    // is there room at this place across the road, and how fast could one go there
    let look = |m: f64| { let (mut safe, mut fast) = (true, want); for (a, b, long, wide, v, to) in &near { if (b - m).abs() > wide + half[0] + 0.3 && to.is_none_or(|t| (t - m).abs() > 1.) { continue; } let far = a.abs() - long - half[1];
        if *a > 0. { safe &= far > 3. + (c.speed - v).max(0.) * 2.; fast = fast.min(v.max(0.) + (far - 10.).max(0.) * 0.12); } else { safe &= far > 3. + (v - c.speed).max(0.) * 2.5 + v.max(0.) * 0.3; } } (safe, fast) };
    if let (true, Some((m, _))) = (begins, c.aim) { if !look(m).0 { c.aim = None; c.wait = 2.; } else { changes[0] += 1; let out = (m - x) * dir < 0.; changes[1] += (slow && out) as usize; c.over = out; c.wait = 6.; } return; }
    let way = if dir > 0. { 1 } else { 2 }; let on = |s: f64, m: f64| roads.lanes(r, s).iter().any(|l| l.way == way && l.wide > 2.4 && (l.mid - m).abs() < 0.8); let here = want.min(lead + (gap - 10.).max(0.) * 0.12);
    let best = roads.lanes(r, s).iter().filter(|l| l.way == way && l.wide > 2.4 && (2. ..5.5).contains(&(l.mid - x).abs()) && on(s + dir * left.min(40.) * 0.9, l.mid)).filter_map(|l| { let (safe, fast) = look(l.mid); let back = (l.mid - x) * dir > 0. && c.over && !slow; (safe && (slow && fast > here + 1.5 || back && fast > want * 0.95)).then_some((fast, l.mid)) }).max_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, m)) = best { c.aim = Some((m, 0.)); c.aside = false; if slow { c.dodge = block.filter(|b| *b == 0 || off.contains(b)); } return; }
    let own = roads.lane(r, s, way, x); if c.aside && !slow { if let Some(l) = own { if look(l.mid).0 { c.aim = Some((l.mid, READY)); c.aside = false; } } return; }
    // no lane is free, and what stands there will not go away: round it on what is left of the street, over the middle line too when nobody comes (the game moves aside by metres, not by lanes, 0x774C60)
    let Some((_, t)) = things.iter().find(|t| stuck && slow && Some(t.0) == block && len(t.1.vel) < 1.) else { return }; let (lo, hi) = roads.lanes(r, s).iter().filter(|l| matches!(l.way, 1 | 2) && l.wide > 2.4).fold((f64::MAX, f64::MIN), |q, l| (q.0.min(l.mid - l.wide / 2.), q.1.max(l.mid + l.wide / 2.)));
    // a lane of its own way that is only busy now is worth waiting for
    let shut = |m: f64| near.iter().any(|(a, b, _, wide, v, _)| (0. ..25.).contains(a) && v.abs() < 1. && (b - m).abs() < wide + half[0] + 0.3); if c.hold < 8. && roads.lanes(r, s).iter().any(|l| l.way == way && l.wide > 2.4 && (2. ..5.5).contains(&(l.mid - x).abs()) && !shut(l.mid)) { return; }
    let (a, b) = roads.along(r, s, t.at); let z = roads.at(r, a).1; let wide = t.long * dot(right(z), t.z).abs() + t.wide * dot(z, t.z).abs(); let need = wide + half[0] + 0.6;
    let free = |m: f64| look(m).0 && near.iter().all(|(a, b, _, wide, v, _)| *a < -5. || *v > -1. || (b - m).abs() > wide + half[0] + 0.5);
    if let Some(m) = [b - need, b + need].into_iter().filter(|m| *m > lo + half[0] - 0.3 && *m < hi - half[0] + 0.3 && free(*m)).min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs())) { c.aim = Some((m, 0.)); (c.aside, c.over, c.dodge) = (true, true, block); }
}
fn points(b: &Bow, from: f64) -> Vec<V3> { let mut s = from.max(0.); let mut out = vec![]; while s < b.long { out.push(b.at(s).0); s += 2.; } out.push(b.at(b.long).0); out }
/// Where a car will be so many metres further on its way: place and direction
fn place(roads: &Roads, c: &Other, d: f64) -> (V3, V3) {
    let on = |to: Next, x: f64, d: f64| { let long = roads.roads[to.0 as usize].long; let (s, k) = if to.1 == 0 { (d, 1.) } else { (long - d, -1.) }; let (p, t) = roads.beside(to.0, clamp(s, 0., long), x); let t = mulk(t, k); (if d > long { add(p, t, d - long) } else { p }, t) };
    match &c.at {
        Where::Road { r, s, x, dir } => { let long = roads.roads[*r as usize].long; let q = s + dir * d; let over = if *dir > 0. { q - long } else { -q }; let (p, t) = roads.beside(*r, clamp(q, 0., long), *x); let t = mulk(t, *dir); if over <= 0. { if let Some((m, _)) = c.aim.filter(|a| a.1 > READY && d > 0.) { return (add(p, right(t), (m - x) * dir * (1. - (-d / (3.5 * reach(c.speed))).exp())), t); } return (p, t); }
            let Some(n) = c.next else { return (add(p, t, over), t) }; let Some((bow, x)) = turn(roads, p, t, n, *x * dir) else { return (add(p, t, over), t) }; if over < bow.long { bow.at(over) } else { on(n, x, over - bow.long) } }
        Where::Turn { bow, s, to, x, into } => { if s + d < bow.long { bow.at(s + d) } else { on(*to, *x, into + s + d - bow.long) } } Where::Loose { .. } => (add(c.pos, c.z, d), c.z),
    }
}
/// The way across a crossing into the lane that fits: side is how far right of the middle the car was, seen its own way
pub fn turn(roads: &Roads, p: V3, t: V3, to: Next, side: f64) -> Option<(Bow, f64)> { let (s, way, k) = if to.1 == 0 { (0., 1, 1.) } else { (roads.roads[to.0 as usize].long, 2, -1.) }; let l = roads.lane(to.0, if to.1 == 0 { 1. } else { s - 1. }, way, side * k)?; let (q, z) = roads.beside(to.0, s, l.mid); Some((Bow::new(p, t, q, mulk(z, k)), l.mid)) }
fn advance(roads: &Roads, c: &mut Other, go: f64) {
    let mut now = std::mem::replace(&mut c.at, Where::Loose { still: 0. });
    match &mut now {
        Where::Road { r, s, x, dir } => { *s += *dir * go; let long = roads.roads[*r as usize].long; let way = if *dir > 0. { 1 } else { 2 };
            if let Some((m, t)) = &mut c.aim { *t += BEAT; if *t > READY { let l = reach(c.speed); let most = if c.speed < 5. { 0.45 } else { 0.1 }; c.slope += (clamp((*m - *x) / (3.5 * l), -most, most) - c.slope) * (go / l).min(1.); *x += c.slope * go; if (*m - *x).abs() < 0.25 { c.aim = None; } } } // both follow the metres it drives: standing, it does not move aside
            else if c.aside {} else if let Some(l) = roads.lane(*r, clamp(*s, 0., long), way, *x) { let to = clamp((l.mid - *x) * 0.1, -0.06, 0.06); c.slope += (to - c.slope) * (go / 4.).min(1.); *x += c.slope * go; } // the lanes shift: the car follows slowly
            let over = if *dir > 0. { *s - long } else { -*s }; if over > 0. { c.aim = None; c.aside = false; c.slope *= *dir; let (p, t) = roads.beside(*r, clamp(*s, 0., long), *x); if let Some((bow, side)) = c.next.and_then(|n| turn(roads, p, mulk(t, *dir), n, *x * *dir)) { c.at = Where::Turn { bow, s: over, to: c.next.unwrap_or((0, 0)), x: side, into: 0. }; return; } *s = clamp(*s, 0., long); c.speed = 0.; } }
        Where::Turn { bow, s, to, x, into } => { *s += go; if *s >= bow.long { let long = roads.roads[to.0 as usize].long; let over = *into + *s - bow.long; c.next = None; if to.1 == 1 { c.slope = -c.slope; } c.at = if to.1 == 0 { Where::Road { r: to.0, s: over, x: *x, dir: 1. } } else { Where::Road { r: to.0, s: long - over, x: *x, dir: -1. } }; return; } } _ => {}
    } c.at = now;
}
/// Puts the car on the ground under its wheels. False: there is no ground there
fn stand(c: &mut Other, land: &dyn Land, p: V3, z: V3, reach: f64) -> bool {
    let side = right(z); let h = |f: f64, s: f64| { let q = add(add(p, z, f), side, s); land.ground(q[0], q[2], p[1] + reach).filter(|g| (g.h - p[1]).abs() < reach).map(|g| g.h) }; let w = c.size.hi[0] * 0.8;
    let (Some(a), Some(b)) = (h(c.size.front, 0.), h(c.size.rear, 0.)) else { return false }; let (l, r) = (h(0., -w).unwrap_or((a + b) / 2.), h(0., w).unwrap_or((a + b) / 2.)); let base = c.size.front - c.size.rear;
    let y = b + (a - b) * (-c.size.rear) / base; let z = norm([z[0], (a - b) / base * z[0].hypot(z[2]), z[2]]); let flat = norm([side[0], clamp((r - l) / (2. * w), -0.3, 0.3), side[2]]); let up = norm(cross(flat, z)); let up = if up[1] < 0. { mulk(up, -1.) } else { up }; // springs smooth out the small steps
    let k = if reach > 5. || len(sub(c.pos, [p[0], y, p[2]])) > 3. { 1. } else { 0.35 }; c.pos = [p[0], c.pos[1] + (y - c.pos[1]) * k, p[2]]; c.y = norm(ease(c.y, up, k)); c.z = norm(add(z, c.y, -dot(z, c.y))); c.x = cross(c.y, c.z); true
}
/// Takes a car that slides out of walls and buildings and lets it bounce. The same places round the body and the same rules as for the player's car (vehicle.rs, collide)
fn walls(c: &mut Other, land: &dyn Land) {
    let (l, h) = (c.size.lo, c.size.hi); let y = c.pos[1] + 0.5; let (floor, roof) = (c.pos[1] + 0.35, c.pos[1] + h[1] - l[1]); let mid = add(c.pos, c.z, (l[2] + h[2]) / 2.);
    let reach = (h[2] - l[2]).hypot(h[0] - l[0]) / 2. + 0.5;
    for b in land.solids(mid[0], mid[2], reach) {
        if b.hi < floor || b.lo > roof { continue; } let Some(o) = overlap(&c.hull(), &b.hull) else { continue };
        if !b.blocks(o.at[0], o.at[1], floor, roof) { continue; }
        bounce(c, [o.at[0], y, o.at[1]], [o.n[0], 0., o.n[1]], o.depth);
    }
    for i in 0..4 { for s in [0., 0.33, 0.67] {
        let corner = |k: usize| { let (a, b) = [(l[0], l[2]), (h[0], l[2]), (h[0], h[2]), (l[0], h[2])][k % 4]; add(add(c.pos, c.x, a), c.z, b) };
        let q = add(add([0.; 3], corner(i), 1. - s), corner(i + 1), s); let Some(w) = land.wall(q[0], y, q[2]) else { continue }; let mid = add(c.pos, c.z, (l[2] + h[2]) / 2.);
        let behind = !w.solid && w.depth + dot(w.n, sub(q, mid)) > 0.; // the middle of the car is on the other side
        if behind && w.depth < 0.3 { bounce(c, q, mulk(w.n, -1.), 0.3 - w.depth); } else if !behind && (w.solid || w.depth < 1.) { bounce(c, q, w.n, w.depth); }
    } }
}
/// Out of an obstacle by so many metres, and back from it with a part of the speed; a blow beside the middle turns the car
fn bounce(c: &mut Other, at: V3, n: V3, depth: f64) {
    let r = sub(at, c.pos); c.pos = add(c.pos, n, depth.min(0.3)); let v = [c.vel[0] + c.turn * r[2], 0., c.vel[2] - c.turn * r[0]]; let vn = dot(v, n); if vn >= 0. { return; } c.hurt(at, n, -vn, false);
    let (long, wide) = (c.size.hi[2] - c.size.lo[2], c.size.hi[0] - c.size.lo[0]); let round = (long * long + wide * wide) / 12.; let arm = |d: V3| r[2] * d[0] - r[0] * d[2]; let soft = |d: V3| 1. + arm(d) * arm(d) / round;
    let j = -vn * if vn < -1. { 1.2 } else { 1. } / soft(n); let t = add(v, n, -vn); let vt = len(t); let mut all = mulk(n, j); if vt > 0.01 { let t = mulk(t, 1. / vt); all = add(all, t, -(0.3 * j).min(vt / soft(t))); }
    c.vel = add(c.vel, all, 1.); c.turn = clamp(c.turn + arm(all) / round, -4., 4.);
}
/// Pushed away: the tyres drag it to a stop. When it stands near its lane and more or less along it, it drives on
fn slide(c: &mut Other, roads: &Roads, land: &dyn Land) {
    let v = len(c.vel); let drag = (if v > 11. { 14. } else { 8. } * BEAT).min(v); /* 14: measured, a car hit from behind goes from 90 to 40 km/h in a second */ if v > 0. { c.vel = mulk(c.vel, 1. - drag / v); } c.turn *= 1. - 3. * BEAT; if v < 0.4 { c.turn *= 0.8; } let (sin, cos) = (c.turn * BEAT).sin_cos(); let z = [c.z[0] * cos + c.z[2] * sin, c.z[1], c.z[2] * cos - c.z[0] * sin];
    (c.z, c.x) = { let z = norm(z); (z, norm(cross(c.y, z))) };
    // in steps shorter than a wall is thick: at 200 km/h a beat is almost a metre
    let n = (v * BEAT / 0.2).ceil().clamp(1., 12.); for _ in 0..n as usize { let was = c.pos; c.pos = add(c.pos, c.vel, BEAT / n); walls(c, land); let under = |p: V3| land.ground(p[0], p[2], p[1] + 1.5).is_some(); if !under(c.pos) && under(was) { c.pos = was; c.vel = mulk(c.vel, -0.2); } } // the edge of the map: there is nothing to fall on
    let (p, z) = (c.pos, c.z); c.speed = v; c.brake = true; c.gas = 0.; c.steer *= 0.97; c.spin += dot(c.vel, c.z) * BEAT / c.size.wheel; if !stand(c, land, p, norm([z[0], 0., z[2]]), 1.5) { c.pos[1] = (p[1] - 4. * BEAT).max(land.ground(p[0], p[2], p[1] + 0.3).map_or(f64::MIN, |g| g.h)); } // a corner over an edge: it sinks only down to the ground under its middle
    // In the game a car that was hit does not stop for good: 0.3 to 1 s later it steers back to its lane, at about 40 km/h, and drives on (measured on 2026-12-28)
    let (along, across) = (dot(c.vel, c.z), dot(c.vel, right(c.z)).abs()); let turn = c.turn.abs(); let Where::Loose { still } = &mut c.at else { return }; let was = *still; *still += BEAT; if v > 11.5 || across > 3. || turn > 0.9 || along < -1. { *still = was.min(0.); return; }
    if was < 0. || (was * 5.).floor() == (*still * 5.).floor() || c.dead { return; } let speed = if v < 0.5 { 0. } else { along.max(0.) };
    if let Some(at) = back(roads, land, c.pos, c.z, speed) { c.at = at; c.next = None; c.aim = None; c.speed = speed; }
}
/// Into the traffic again: on the lane under it, or along a curve to a place further on beside it, when nothing stands in between
fn back(roads: &Roads, land: &dyn Land, pos: V3, z: V3, speed: f64) -> Option<Where> {
    if let Some((r, s, x, dir)) = lane_under(roads, pos, z) { return Some(Where::Road { r, s, x, dir }); } let flat = norm([z[0], 0., z[2]]);
    roads.around(pos[0], pos[2], 25.).into_iter().filter(|q| roads.drives(q.0)).flat_map(|(r, s)| [(r, s, 1.), (r, s, -1.)]).filter_map(|(r, s, dir)| {
        let long = roads.roads[r as usize].long; let way = if dir > 0. { 1 } else { 2 }; let (a, side) = roads.along(r, s, pos); if !(0. ..=long).contains(&a) { return None; } let (p, t) = roads.at(r, a); let k = dot(norm([t[0], 0., t[2]]), flat) * dir; if k < 0. || (p[1] - pos[1]).abs() > 3. { return None; }
        let off = (roads.lane(r, a, way, side)?.mid - side).abs(); if off > 14. { return None; } let s = a + dir * (7. + off * 1.5 + speed + 12. * (1. - k)); if !(0. ..=long).contains(&s) { return None; } let l = roads.lane(r, s, way, side)?; let (q, t) = roads.beside(r, s, l.mid); let bow = Bow::new(pos, flat, q, mulk(t, dir));
        let mut y = pos[1]; for p in points(&bow, 1.) { let g = land.ground(p[0], p[2], y + 1.2)?; if (g.h - y).abs() > 1.2 || land.wall(p[0], g.h + 0.5, p[2]).is_some_and(|w| w.solid || w.depth < 1.) || land.solids(p[0], p[2], 1.).iter().any(|b| b.lo < g.h + 1.2 && b.hi > g.h + 0.4 && crate::collision::inside(&b.hull, p[0], p[2])) { return None; } y = g.h; }
        Some((off + 20. * (1. - k), Where::Turn { bow, s: 0., to: (r, (dir < 0.) as u8), x: l.mid, into: if dir > 0. { s } else { long - s } }))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1)
}
/// The lane that a car stands on, more or less along it: which road, how far, how far to the right, along it (1) or against it (-1)
/// Does somebody who drives here and looks along z keep to the side of the road that leads his way? Away from every lane: yes
pub fn own_side(roads: &Roads, pos: V3, z: V3) -> bool {
    roads.around(pos[0], pos[2], 14.).into_iter().filter_map(|(r, s)| { let (a, x) = roads.along(r, s, pos); let (p, t) = roads.at(r, a); let k = dot(t, z); if (p[1] - pos[1]).abs() > 2. || k.abs() < 0.7 { return None; } roads.lanes(r, a).iter().filter(|l| matches!(l.way, 1 | 2)).map(|l| ((l.mid - x).abs(), (l.way == 1) == (k > 0.), l.wide)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|l| l.0 < l.2 * 0.5 + 1.) }).min_by(|a, b| a.0.total_cmp(&b.0)).is_none_or(|l| l.1)
}
fn lane_under(roads: &Roads, pos: V3, z: V3) -> Option<(u32, f64, f64, f64)> {
    roads.around(pos[0], pos[2], 14.).into_iter().filter_map(|(r, s)| { let mut s = s; for _ in 0..4 { let (p, t) = roads.at(r, s); s = clamp(s + dot(sub(pos, p), t), 0., roads.roads[r as usize].long); } let (p, t) = roads.at(r, s); let x = dot(sub(pos, p), right(t)); let dir = if dot(t, z) > 0. { 1. } else { -1. }; let l = roads.lane(r, s, if dir > 0. { 1 } else { 2 }, x)?; let off = (l.mid - x).abs(); (off < 2.2 && dot(t, z).abs() > 0.94 && (p[1] - pos[1]).abs() < 2.).then_some((off, r, s, x, dir)) }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| (b.1, b.2, b.3, b.4))
}

#[cfg(test)] mod tests { use super::*; use crate::collision::{Solid, Surface, Wall};
    /// A flat place with a wall of the game's kind at x = 20: 5 m high, a tenth thinner at the top, and ground behind it
    struct Street; impl Land for Street {
        fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] }
        fn wall(&self, x: f64, y: f64, _: f64) -> Option<Wall> { let depth = x - 20.; (depth > 0. && y + depth * 10. < 5.).then_some(Wall { depth, n: [-1., 0., 0.], solid: false }) }
    }
    /// One drives up the back of a ramp truck and jumps off its front; from the side and the front one hits it. Needs the game
    #[test] fn ramp_truck() {
        let Ok(dir) = crate::data::need_game() else { return }; let garage = crate::data::garage(&dir).unwrap(); let c = garage.load(RAMP, 0).unwrap(); let size = size(&c.drive); let deck = Deck { at: [0., size.wheel - c.drive.hub_y, 0.], x: [1., 0., 0.], y: [0., 1., 0.], z: [0., 0., 1.], vel: [0.; 3] };
        let low = deck.over(0., -7.5).unwrap().0; assert!(low > 0. && low < 0.5, "the foot of the deck is {low:.2} m above the road"); let drive = garage.load(62, 0).unwrap().drive; let land = Decks { land: &Street, all: vec![deck] };
        for (from, heading, speed, up) in [([0., 0., -20.], 0., 12., true), ([0.3, 0., -20.], 0., 25., true), ([-12., 0., 0.], 90., 12., false), ([0., 0., 14.], 180., 12., false)] {
            let mut v = crate::vehicle::Vehicle::new(&drive, &Street); v.place(&land, from, heading); v.vel = mulk(v.z, speed); let (mut high, mut hit) = (0f64, false); let y = v.pos[1];
            for _ in 0..900 { v.step(&land, crate::vehicle::Input { gas: 0.6, ..Default::default() }); high = high.max(v.pos[1] - y); if !hull([[-1.49, -7.61], [1.61, -7.61], [1.61, 4.03], [-1.49, 4.03]].to_vec()).is_empty() && overlap(&hull(v.under().iter().map(|p| [p[0], p[2]]).collect()), &hull([[-1.49, -7.61], [1.61, -7.61], [1.61, 4.03], [-1.49, 4.03]].to_vec())).is_some() && !deck.carries(&v.under()) { hit = true; break; } }
            println!("from {from:?} at {speed} m/s: {high:.1} m up, hit {hit}, now {:.1?}", v.pos); assert!(hit != up && (high > 2.) == up, "{from:?}: hit {hit}, {high:.1} m up");
        }
    }
    /// Cars that were knocked into each other come apart again, and slowly pushed ones do not slide into each other
    #[test] fn come_apart() {
        let size = Size { lo: [-1.06, 0., -2.64], hi: [1.06, 1.4, 2.64], front: 1.4, rear: -1.4, wheel: 0.35, mass: 1500. }; let roads = Roads::default();
        let car = |id: u64, x: f64, speed: f64| { let (sin, cos, turn) = (1f64, 0f64, 0f64); let mut c = Other { led: false, siren: None, tow: None, given: [0.; 3], dead: false, way: 0, over: false, dodge: None, aside: false, wait: 2., aim: None, nudge: (0., 0.), slope: 0., blink: 0, hits: vec![], rubs: vec![], parts: vec![], id, model: 0, paint: 0, at: Where::Loose { still: 0. }, next: None, pos: [16., 0., 0.], x: [cos, 0., -sin], y: [0., 1., 0.], z: [sin, 0., cos], speed: 0., steer: 0., spin: 0., brake: false, gas: 0., vel: [speed, 0., speed * 0.3], turn, hold: 0., free: 99., own: 1., horn: false, size }; c.pos = [x, 0., 0.]; c.vel = [speed, 0., 0.]; c };
        for (far, speed) in [(5.6, 0.7), (5.6, 3.), (3.6, 0.)] { let (mut a, mut b) = (car(2, -far, speed), car(3, 0., 0.)); let mut deep = 0f64;
            for k in 0..120 { slide(&mut a, &roads, &Street); slide(&mut b, &roads, &Street); knock(&mut a, &mut b); if k > 60 || far > 5. { deep = deep.max(overlap(&a.hull(), &b.hull()).map_or(0., |o| o.depth)); } } assert!(deep < 0.12, "{far} m, {speed} m/s: {deep:.2} m deep"); }
    }
    /// What the player tows hits what it meets, and that is told once per blow; two that others tow do not
    #[test] fn a_towed_car_hits_others() {
        let size = Size { lo: [-1.06, 0., -2.64], hi: [1.06, 1.4, 2.64], front: 1.4, rear: -1.4, wheel: 0.35, mass: 1500. }; let roads = Roads::default(); let me = Thing { at: [60., 0., 0.], vel: [0.; 3], z: [0., 0., 1.], long: 2.5, wide: 1. };
        for (lead, n) in [(0, 1), (88, 0)] {
            let mut t = Traffic::new(vec![size], vec![0], 0); for (id, z, v, lead) in [(5, 0., 12., lead), (6, 5.2, 0., 77)] { let mut c = Other::stands(id, [0., 0., z], 1., v, size); c.tow = Some(trailer::Tie { lead, ..Default::default() }); t.cars.push(c); }
            t.step(&roads, &Street, me, &[], &|_| true, BEAT); assert_eq!(t.shocks.len(), n, "{:?}", t.shocks); if let Some((id, at, j)) = t.shocks.first() { assert!(*id == 6 && (2. ..3.).contains(&at[2]) && j[2] < -5000. && j[0].abs() < 1., "{at:?} {j:?}"); }
        }
    }
    /// However fast and at whatever angle a car is thrown at a wall, it stays on its side
    #[test] fn stays_out_of_walls() {
        let size = Size { lo: [-0.9, 0., -2.3], hi: [0.9, 1.4, 2.3], front: 1.4, rear: -1.4, wheel: 0.35, mass: 1500. }; let roads = Roads::default();
        for speed in [3., 15., 30., 60.] { for k in 0..12 { for turn in [-4., 0., 4.] {
            let (sin, cos) = (k as f64 * 0.5236f64).sin_cos(); let mut c = Other { led: false, siren: None, tow: None, given: [0.; 3], dead: false, way: 0, over: false, dodge: None, aside: false, wait: 2., aim: None, nudge: (0., 0.), slope: 0., blink: 0, hits: vec![], rubs: vec![], parts: vec![], id: 2, model: 0, paint: 0, at: Where::Loose { still: 0. }, next: None, pos: [16., 0., 0.], x: [cos, 0., -sin], y: [0., 1., 0.], z: [sin, 0., cos], speed: 0., steer: 0., spin: 0., brake: false, gas: 0., vel: [speed, 0., speed * 0.3], turn, hold: 0., free: 99., own: 1., horn: false, size };
            for _ in 0..240 { slide(&mut c, &roads, &Street); let far = c.hull().iter().map(|p| p[0]).fold(-1e9, f64::max); assert!(far < 20.35, "{speed} m/s, {k}, {turn}: {far:.2}"); }
        } } }
    }
}
