//! Takes: everything that moved during a drive, written down about 60 times a second, so that the drive can be shown again from any side, slower or faster, and in another style.
//! Nothing is simulated again. A file holds only places and numbers of cars and people, nothing from the game.
use crate::{collision::Surface, damage::{Damage, Part}, math::*, pack::Res, people::Walker, traffic::Other, vehicle::Vehicle};
use std::path::Path;

/// Numbers one after another, and the way back
#[derive(Default)] pub struct Put(pub Vec<f32>);
impl Put {
    pub fn n(&mut self, x: f64) { self.0.push(x as f32); } pub fn b(&mut self, x: bool) { self.0.push(x as u8 as f32); } pub fn v(&mut self, v: V3) { for x in v { self.n(x); } }
    /// A place in the city: whole blocks of 64 m and the rest, because an f32 alone would tremble by half a millimetre
    pub fn p(&mut self, v: V3) { for x in v { let k = (x / 64.).floor(); self.n(k); self.n(x - k * 64.); } }
    /// A number of up to 48 bits
    pub fn id(&mut self, x: u64) { self.n((x >> 24) as f64); self.n((x & 0xFFFFFF) as f64); }
}
pub struct Get<'a> { d: &'a [f32], at: usize, pub short: bool, /* written before 2026-12-27: other cars without dents and indicators */ pub old: bool }
impl<'a> Get<'a> {
    pub fn new(d: &'a [f32]) -> Get<'a> { Get { d, at: 0, short: false, old: false } }
    pub fn n(&mut self) -> f64 { let x = self.d.get(self.at); self.short |= x.is_none(); self.at += 1; x.copied().unwrap_or(0.) as f64 } pub fn b(&mut self) -> bool { self.n() > 0.5 } pub fn v(&mut self) -> V3 { [self.n(), self.n(), self.n()] }
    pub fn p(&mut self) -> V3 { std::array::from_fn(|_| self.n() * 64. + self.n()) } pub fn id(&mut self) -> u64 { (self.n() as u64) << 24 | self.n() as u64 }
    /// How many things follow. A damaged file must not ask for all the memory
    pub fn many(&mut self) -> usize { (self.n() as usize).min(4096) }
}

/// flex: how far the tyre is bent sideways
#[derive(Clone, Copy, Default)] pub struct Rolls { pub up: f64, pub spin: f64, pub flex: f64, pub smoke: f64, pub touch: bool, pub ground: Option<Surface>, pub spot: Option<V3>, pub slip: f64, pub ratio: f64, pub rim: f64, pub roll: f64 }
/// Something was hit: where, how hard (for the sound), was it a car
#[derive(Clone, Copy)] pub struct Hit { pub at: V3, pub how: f64, pub car: bool, /* the material of a prop, 0: none, and its number (props.rs). Not kept in files */ pub prop: u8, pub which: u32 }
/// brake: how bright the brake lights are; dust: on the paint
#[derive(Clone, Default)] pub struct Moment { pub t: f64, pub pos: V3, pub x: V3, pub y: V3, pub z: V3, pub vel: V3, pub ang: V3, pub steer: f64, pub stick: f64, pub gear: i32, pub rpm: f64, pub pedal: [f64; 2], pub time: f64, pub bump: f64, pub afloat: f64, pub rough: f64, pub brake: f64, pub dust: f64, pub lights: f64, pub walked: f64, pub total: f64,
    pub wheels: Vec<Rolls>, pub parts: Vec<Part>, pub hits: Vec<Hit>, pub others: Vec<Other>, pub people: Vec<Walker>, /* what was knocked over (props.rs, `poses`) */ pub fallen: Vec<(u32, V3, V3, V3)> }
impl Moment {
    /// late: how long ago the last step of the car was
    pub fn of(t: f64, late: f64, c: &Vehicle, d: &Damage) -> Moment {
        Moment { t, pos: add(c.pos, c.vel, late), x: c.x, y: c.y, z: c.z, vel: c.vel, ang: c.ang, steer: c.steer, stick: c.stick, gear: c.gear, rpm: c.rpm, pedal: c.pedal, time: c.time, bump: c.bump, afloat: c.afloat, rough: c.rough, total: d.total, parts: d.parts.clone(),
            wheels: c.wheels.iter().enumerate().map(|(i, w)| Rolls { up: w.up, spin: w.spin, flex: c.flex(i), smoke: w.smoke, touch: w.touch, ground: w.ground, spot: w.spot, slip: w.slip, ratio: w.ratio, rim: w.rim, roll: w.roll }).collect(), ..Moment::default() }
    }
    pub fn write(&self) -> Vec<f32> {
        let mut o = Put::default(); o.n(self.t); o.p(self.pos); for v in [self.x, self.y, self.z, self.vel, self.ang] { o.v(v); } for x in [self.steer, self.stick, self.gear as f64, self.rpm, self.pedal[0], self.pedal[1], self.time, self.bump, self.afloat, self.rough, self.brake, self.dust, self.lights, self.walked, self.total] { o.n(x); }
        o.n(self.wheels.len() as f64); for w in &self.wheels { for x in [w.up, w.spin, w.flex, w.smoke, w.slip, w.ratio, w.rim, w.roll] { o.n(x); } o.b(w.touch); o.b(w.ground.is_some()); if let Some(g) = w.ground { o.n(g.h); o.v(g.n); o.n(g.kind as f64); } o.b(w.spot.is_some()); if let Some(s) = w.spot { o.p(s); } }
        o.n(self.parts.len() as f64); let hurt: Vec<_> = self.parts.iter().enumerate().filter(|p| !p.1.whole()).collect(); o.n(hurt.len() as f64); for (i, p) in hurt { o.n(i as f64); p.write(&mut o); }
        o.n(self.hits.len() as f64); for h in &self.hits { o.p(h.at); o.n(h.how); o.b(h.car); } o.n(self.others.len() as f64); for c in &self.others { c.write(&mut o); } o.n(self.people.len() as f64); for w in &self.people { w.write(&mut o); } o.n(self.fallen.len() as f64); for (i, at, x, y) in &self.fallen { o.id(*i as u64); o.p(*at); o.v(*x); o.v(*y); } o.0
    }
    pub fn read(d: &[f32], old: bool) -> Option<Moment> {
        let r = &mut Get::new(d); r.old = old; let mut m = Moment { t: r.n(), pos: r.p(), x: r.v(), y: r.v(), z: r.v(), vel: r.v(), ang: r.v(), steer: r.n(), stick: r.n(), gear: r.n() as i32, rpm: r.n(), pedal: [r.n(), r.n()], time: r.n(), bump: r.n(), afloat: r.n(), rough: r.n(), brake: r.n(), dust: r.n(), lights: r.n(), walked: r.n(), total: r.n(), ..Moment::default() };
        for _ in 0..r.many() { let mut w = Rolls { up: r.n(), spin: r.n(), flex: r.n(), smoke: r.n(), slip: r.n(), ratio: r.n(), rim: r.n(), roll: r.n(), touch: r.b(), ground: None, spot: None }; if r.b() { w.ground = Some(Surface { h: r.n(), n: r.v(), kind: r.n() as i32 }); } if r.b() { w.spot = Some(r.p()); } m.wheels.push(w); }
        m.parts = vec![Part::default(); r.many()]; for _ in 0..r.many() { let i = r.n() as usize; let p = Part::read(r); *m.parts.get_mut(i)? = p; }
        for _ in 0..r.many() { m.hits.push(Hit { at: r.p(), how: r.n(), car: r.b(), prop: 0, which: crate::props::NOTHING }); } for _ in 0..r.many() { m.others.push(Other::read(r)); } for _ in 0..r.many() { m.people.push(Walker::read(r)); } if r.at < d.len() { for _ in 0..r.many() { m.fallen.push((r.id() as u32, r.p(), r.v(), r.v())); } } /* takes before 2026-12-28 end here */ if r.short { None } else { Some(m) }
    }
}

/// Something worth showing. much: how good it is, about 1 for a nice one
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Good { pub from: f64, pub to: f64, pub what: What, pub much: f64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum What { Hit, Jump, Drift, Near, Fast }
impl What { pub fn name(self) -> &'static str { match self { What::Hit => "crash", What::Jump => "jump", What::Drift => "drift", What::Near => "near miss", What::Fast => "speed" } } }

/// Take::car of somebody on foot, in a film
pub const PERSON: u32 = u32::MAX;
/// car, body, paint: which car it was; name: how it is called on the screen
#[derive(Clone, Default)] pub struct Take { pub car: u32, pub body: usize, pub paint: usize, pub name: String, pub all: Vec<Moment> }
impl Take {
    pub fn begin(&self) -> f64 { self.all.first().map_or(0., |m| m.t) } pub fn end(&self) -> f64 { self.all.last().map_or(0., |m| m.t) }
    /// The two moments around a time, and where between them
    pub fn at(&self, t: f64) -> (&Moment, &Moment, f64) { let n = self.all.len(); let i = self.all.partition_point(|m| m.t <= t).clamp(1, (n - 1).max(1)) - 1; let (a, b) = (&self.all[i], &self.all[(i + 1).min(n - 1)]); (a, b, if b.t > a.t { clamp((t - a.t) / (b.t - a.t), 0., 1.) } else { 0. }) }
    /// The middle of the car: a curve through both moments with their speeds, so that slow motion does not run in short straight lines
    pub fn pos(&self, t: f64) -> V3 { let (a, b, k) = self.at(t); let h = b.t - a.t; if len(sub(b.pos, a.pos)) > 6. { return a.pos; } let (k2, k3) = (k * k, k * k * k); add(add(mulk(a.pos, 2. * k3 - 3. * k2 + 1.), a.vel, (k3 - 2. * k2 + k) * h), add(mulk(b.pos, 3. * k2 - 2. * k3), b.vel, (k3 - k2) * h), 1.) }
    /// Where the car heads, level, as the mean over `wide` seconds before and after: cameras that hang on the car do not twitch with it
    pub fn way(&self, t: f64, wide: f64) -> V3 { let mut s = [0.; 3]; for i in -8..=8 { let (a, b, k) = self.at(clamp(t + wide * i as f64 / 8., self.begin(), self.end())); let z = ease(a.z, b.z, k); s = add(s, [z[0], 0., z[2]], 1. - (i as f64 / 9.).abs()); } if len(s) < 1e-6 { [0., 0., 1.] } else { norm(s) } }
    pub fn hits(&self, from: f64, to: f64) -> impl Iterator<Item = &Hit> { let i = self.all.partition_point(|m| m.t <= from); self.all[i..].iter().take_while(move |m| m.t <= to).flat_map(|m| &m.hits) }
    /// The part between two times; the clock starts anew
    pub fn cut(&self, from: f64, to: f64) -> Take { Take { all: self.all.iter().filter(|m| m.t >= from && m.t <= to).map(|m| Moment { t: m.t - from, ..m.clone() }).collect(), ..self.clone_head() } }
    /// Only the car itself, `late` seconds later: an actor beside another take
    pub fn alone(&self, late: f64) -> Take { Take { all: self.all.iter().map(|m| Moment { t: m.t + late, others: vec![], people: vec![], fallen: vec![], pos: m.pos, x: m.x, y: m.y, z: m.z, vel: m.vel, ang: m.ang, wheels: m.wheels.clone(), parts: m.parts.clone(), hits: m.hits.clone(), ..*m }).collect(), ..self.clone_head() } }
    fn clone_head(&self) -> Take { Take { car: self.car, body: self.body, paint: self.paint, name: self.name.clone(), all: vec![] } }

    /// What is worth showing, in the order of time. The limits are mine, set by looking at a few drives
    pub fn good(&self) -> Vec<Good> {
        let mut out: Vec<Good> = vec![]; let mut run = |what: What, much: &dyn Fn(usize) -> f64, gap: f64, least: f64, worth: &dyn Fn(f64, f64) -> f64| { // stretches where much > 0
            let mut open: Option<(f64, f64, f64)> = None; let mut close = |o: (f64, f64, f64)| if o.1 - o.0 >= least { out.push(Good { from: o.0, to: o.1, what, much: worth(o.1 - o.0, o.2) }); };
            for (i, m) in self.all.iter().enumerate() { let k = much(i); if k <= 0. { continue; } match &mut open { Some(o) if m.t - o.1 <= gap => { o.1 = m.t; o.2 = o.2.max(k); } _ => { if let Some(o) = open.replace((m.t, m.t, k)) { close(o); } } } } if let Some(o) = open { close(o); }
        };
        let speed = |i: usize| len(self.all[i].vel); let a = &self.all;
        run(What::Hit, &|i| a[i].hits.iter().fold(0., |s, h| h.how.max(s)) - 4000., 0.8, 0., &|_, k| (k / 12000.).min(2.5));
        run(What::Jump, &|i| if speed(i) > 6. && a[i].afloat <= 0. && !a[i].wheels.is_empty() && a[i].wheels.iter().all(|w| !w.touch) { 1. } else { 0. }, 0.12, 0.3, &|long, _| (long * 1.6).min(2.5));
        run(What::Drift, &|i| { let m = &a[i]; let v = speed(i); if v < 7. || m.wheels.iter().filter(|w| w.touch).count() < 2 { return 0. } let side = dot(m.vel, m.x).abs() / v; if side > 0.26 && dot(m.vel, m.z) > 0. { side * v } else { 0. } }, 0.35, 0.35, &|long, k| (k / 9.).min(1.6) * (0.5 + long / 2.).min(1.5));
        let half = |m: &Moment| m.wheels.len() as f64 * 0.25; // about one metre from the middle of a car to its side
        run(What::Near, &|i| { let m = &a[i]; let v = speed(i); if v < 11. || a[i.saturating_sub(30)..(i + 30).min(a.len())].iter().any(|m| m.hits.iter().any(|h| h.car)) { return 0. } m.others.iter().map(|o| { let d = sub(o.pos, m.pos); if d[1].abs() > 3. { return 0. } let (side, long) = (dot(d, m.x).abs() - half(m) - 0.95, dot(d, m.z).abs()); let fast = len(sub(o.vel(), m.vel)); if long < 3.5 && side < 1.3 && fast > 11. { fast * (1.6 - side.max(0.)) / 30. } else { 0. } }).fold(0., f64::max) }, 0.5, 0., &|_, k| k.min(1.4));
        let top = (0..a.len()).map(speed).fold(0., f64::max); if top > 18. { run(What::Fast, &|i| if speed(i) > top * 0.94 { speed(i) } else { 0. }, 1., 0.5, &|_, k| (k / 60.).min(1.)); }
        out.sort_by(|p, q| p.from.total_cmp(&q.from)); out
    }

    pub fn save(&self, to: &Path) -> Res<()> {
        let mut o = format!("DSFT2 {} {} {} {} {}\n", self.car, self.body, self.paint, self.all.len(), self.name.replace('\n', " ")).into_bytes(); for m in &self.all { let d = m.write(); o.extend((d.len() as u32).to_le_bytes()); o.extend(d.iter().flat_map(|x| x.to_le_bytes())); }
        if let Some(d) = to.parent() { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; } std::fs::write(to, o).map_err(|e| format!("{}: {e}", to.display()))
    }
    pub fn load(from: &Path) -> Res<Take> {
        let bad = || format!("{}: not a take, or a damaged one", from.display()); let b = std::fs::read(from).map_err(|e| format!("{}: {e}", from.display()))?; let end = b.iter().position(|x| *x == b'\n').ok_or_else(bad)?; let head = String::from_utf8_lossy(&b[..end]).to_string(); let w: Vec<&str> = head.splitn(6, ' ').collect();
        if w.len() < 6 || !matches!(w[0], "DSFT1" | "DSFT2") { return Err(bad()); } let n = |i: usize| w[i].parse::<usize>().map_err(|_| bad()); let mut t = Take { car: n(1)? as u32, body: n(2)?, paint: n(3)?, name: w[5].into(), all: vec![] }; let mut at = end + 1;
        for _ in 0..n(4)? { let k = b.get(at..at + 4).ok_or_else(bad)?; let k = u32::from_le_bytes(k.try_into().unwrap()) as usize * 4; let d = b.get(at + 4..at + 4 + k).ok_or_else(bad)?; let d: Vec<f32> = d.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(); t.all.push(Moment::read(&d, w[0] == "DSFT1").ok_or_else(bad)?); at += 4 + k; }
        if t.all.len() < 2 { return Err(format!("{}: an empty take", from.display())); } Ok(t)
    }
}

#[cfg(test)] pub mod tests {
    use super::*;
    /// A drive along z at 20 m/s that slides between the seconds 3 and 4, flies at 6 and hits something at 8
    pub fn drive(seconds: f64) -> Take {
        let all = (0..(seconds * 60.) as usize).map(|i| { let t = i as f64 / 60.; let slide = (3. ..4.).contains(&t); let vel = if slide { [9., 0., 18.] } else { [0., 0., 20.] }; let wheel = Rolls { touch: !(6. ..6.6).contains(&t), ground: Some(Surface { h: 1., n: [0., 1., 0.], kind: 5 }), spot: Some([3000.123, 1., t * 20.]), spin: t * 60., ..Rolls::default() };
            Moment { t, pos: [3000.123, 1.5, t * 20.], x: [1., 0., 0.], y: [0., 1., 0.], z: [0., 0., 1.], vel, wheels: vec![wheel; 4], parts: vec![{ let mut p = Part::default(); p.low = 0.5; p }, Part::default()], hits: if i == 480 { vec![Hit { at: [3000., 1., 160.], how: 20000., car: false, prop: 0, which: crate::props::NOTHING }] } else { vec![] }, ..Moment::default() } }).collect();
        Take { car: 62, body: 0, paint: 1, name: "Dodge Challenger R/T".into(), all }
    }
    #[test] fn comes_back_from_the_disk() {
        let t = drive(2.); let f = std::env::temp_dir().join(format!("dsf-take-{}.take", std::process::id())); t.save(&f).unwrap(); let u = Take::load(&f).unwrap(); assert_eq!((u.car, u.paint, u.name.as_str(), u.all.len()), (62, 1, "Dodge Challenger R/T", 120));
        for (a, b) in t.all.iter().zip(&u.all) { assert!(len(sub(a.pos, b.pos)) < 2e-5, "{:?} {:?}", a.pos, b.pos); assert_eq!(b.wheels.len(), 4); assert_eq!(b.wheels[3].ground.unwrap().kind, 5); assert!((b.parts[0].low, b.parts[1].low) == (0.5, 0.)); }
        let mut b = std::fs::read(&f).unwrap(); b.truncate(b.len() - 9); std::fs::write(&f, b).unwrap(); assert!(Take::load(&f).is_err()); std::fs::remove_file(&f).unwrap();
    }
    #[test] fn finds_what_is_good() { let g = drive(12.).good(); let at = |w: What| g.iter().find(|g| g.what == w).map(|g| (g.from * 10.).round() / 10.); assert_eq!((at(What::Drift), at(What::Jump), at(What::Hit), at(What::Near)), (Some(3.), Some(6.), Some(8.), None)); }
    #[test] fn runs_evenly_between_moments() { let t = drive(3.); for i in 0..200 { let s = 0.5 + i as f64 * 0.0071; assert!((t.pos(s)[2] - s * 20.).abs() < 1e-6); } }
}
