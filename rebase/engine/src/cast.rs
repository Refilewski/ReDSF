//! Actors of a film (film.rs): other cars with drives of their own, parked cars and people, and what they do at which second. Only the thinking; studio.rs puts them into the picture.
//!   actor blue take=NAME [late=1.5]                                 a car with a drive of its own (`--drive NAME --with THE_FIRST` makes one that fits); late: begins so many seconds later, below 0 earlier
//!   actor red car=171 at=x,z,heading [y=12] [paint=1] [body=0] [driver=1]      a parked car, empty unless driver=1; y: about how high, where one road lies over another
//!   actor ann person=3 at=x,z,heading [y=12]                        somebody on foot
//!     by=second,left,ahead,turn instead of at=       beside the car of the film's take as it is at that second (metres, degrees; 0: the same way, 90: to its left). For somebody on foot walk x,z and face then count the same way: left,ahead of that place of the car
//!   cue 3.5 blue open left 0.8          a door: left, right, rearleft, rearright, bonnet, boot; how many seconds it takes. shut: the same
//!   cue 2 blue blink left               right, both, off    | cue 2 blue siren on | brake on | horn
//!   cue 1 ann walk x,z x,z speed=1.4    from where she is through these points | face 90 (heading) | act NAME (an animation of the game, `ReDSF.exe --cast` lists them)
//!   cue 0 joe enter ride left        staged approach and entry into a parked, empty car. The cue controls its door.
//! Seconds are those of the film's own take, so everything keeps its place when shots are cut. `car` is the car of that take: it knows open, shut and blink. Actors are not in shots with a take of their own.
use crate::{cars::Panel, math::*, moves::Gait}; use std::f64::consts::{PI, TAU};

#[derive(Clone, PartialEq, Debug)] pub enum Role { /* a take, and how much later it begins */ Drives(String, f64), Parked { car: u32, body: usize, paint: Option<usize>, driver: bool, at: Spot }, Person { look: usize, at: Spot } }
/// heading in degrees, 0 along the third axis
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Spot { pub x: f64, pub z: f64, pub heading: f64, pub y: Option<f64>, /* counted from the car at this second of the take: x left of it, z ahead, heading from its own */ pub by: Option<f64> }
#[derive(Clone, PartialEq, Debug)] pub struct Actor { pub name: String, pub role: Role }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Door { Left, Right, RearLeft, RearRight, Bonnet, Boot }
pub const DOORS: [(&str, Door); 6] = [("left", Door::Left), ("right", Door::Right), ("rearleft", Door::RearLeft), ("rearright", Door::RearRight), ("bonnet", Door::Bonnet), ("boot", Door::Boot)];
#[derive(Clone, PartialEq, Debug)] pub enum Deed { /* open or shut, in so many seconds */ Door(Door, bool, f64), Blink(i8), Siren(bool), Brake(bool), Horn, Walk(Vec<[f64; 2]>, f64), Face(f64), Enter(String), Act(String) }
#[derive(Clone, PartialEq, Debug)] pub struct Cue { pub t: f64, pub who: String, pub deed: Deed }
/// The car of the film's take
pub const CAR: &str = "car";
const BLINKS: [(&str, i8); 4] = [("left", -1), ("right", 1), ("both", 2), ("off", 0)];

fn num(s: &str) -> Result<f64, String> { s.parse::<f64>().ok().filter(|x| x.is_finite()).ok_or_else(|| format!("{s} is not a number")) }
fn show(x: f64) -> String { let s = format!("{x:.4}"); s.trim_end_matches('0').trim_end_matches('.').to_string() }
impl Spot { fn text(&self) -> String { format!("{}{},{},{}{}", self.by.map_or("at=".into(), |t| format!("by={},", show(t))), show(self.x), show(self.z), show(self.heading), self.y.map_or(String::new(), |y| format!(" y={}", show(y)))) } }
impl Actor {
    pub fn read(rest: &str) -> Result<Actor, String> {
        let mut w = rest.split_whitespace(); let name = w.next().ok_or("actor: a name first")?.to_string(); if name == CAR || name.contains('=') { return Err(format!("actor {name}: another name")); }
        let mut by = None; let (mut take, mut late, mut car, mut person, mut at, mut y, mut paint, mut body, mut driver) = (None, 0., None, None, None, None, None, 0, false); let whole = |v: &str| v.parse::<u32>().map_err(|_| format!("{v}: a whole number"));
        for p in w { let (k, v) = p.split_once('=').ok_or_else(|| format!("{p}: name=value"))?; match k { "take" => { crate::guard::drive(v)?; take = Some(v.to_string()); } "late" => late = num(v)?, "car" => car = Some(whole(v)?), "person" => person = Some(whole(v)? as usize), "paint" => paint = Some(whole(v)? as usize), "body" => body = whole(v)? as usize, "driver" => driver = v == "1", "y" => y = Some(num(v)?), "by" => { let n = v.split(',').map(num).collect::<Result<Vec<_>, _>>()?; let [t, l, a, turn] = n[..] else { return Err("by: second,left,ahead,turn".into()) }; (by, at) = (Some(t), Some([l, a, turn])); } "at" => { let n = v.split(',').map(num).collect::<Result<Vec<_>, _>>()?; at = Some(<[f64; 3]>::try_from(n).map_err(|_| "at: x,z,heading")?); } _ => return Err(format!("an actor has no {k}")) } }
        let spot = || at.map(|[x, z, heading]| Spot { x, z, heading, y, by }).ok_or(format!("actor {name}: at=x,z,heading or by=second,left,ahead,turn is missing"));
        let role = match (take, car, person) { (Some(t), None, None) => Role::Drives(t, late), (None, Some(car), None) => Role::Parked { car, body, paint, driver, at: spot()? }, (None, None, Some(look)) => Role::Person { look, at: spot()? }, _ => return Err(format!("actor {name}: one of take=, car= and person=")) }; Ok(Actor { name, role })
    }
    pub fn text(&self) -> String { format!("actor {} {}\n", self.name, match &self.role { Role::Drives(t, l) => format!("take={t}{}", if *l != 0. { format!(" late={}", show(*l)) } else { String::new() }), Role::Parked { car, body, paint, driver, at } => format!("car={car} {}{}{}{}", at.text(), paint.map_or(String::new(), |p| format!(" paint={p}")), if *body > 0 { format!(" body={body}") } else { String::new() }, if *driver { " driver=1" } else { "" }), Role::Person { look, at } => format!("person={look} {}", at.text()) }) }
}
impl Cue {
    pub fn read(rest: &str) -> Result<Cue, String> {
        let w: Vec<&str> = rest.split_whitespace().collect(); let [t, who, what, more @ ..] = &w[..] else { return Err("cue: second, who, what".into()) }; let first = more.first().copied().unwrap_or("");
        let few = |n: usize| if more.len() > n { Err(format!("cue: too much after {what}")) } else { Ok(()) }; let on = || match first { "on" | "1" => Ok(true), "off" | "0" => Ok(false), _ => Err(format!("{what}: on or off")) };
        let deed = match *what {
            "open" | "shut" => { few(2)?; let d = DOORS.iter().find(|d| d.0 == first).ok_or_else(|| format!("{what}: one of {}", DOORS.map(|d| d.0).join(", ")))?.1; Deed::Door(d, *what == "open", more.get(1).map_or(Ok(0.8), |s| num(s))?.clamp(0.05, 30.)) }
            "blink" => { few(1)?; Deed::Blink(BLINKS.iter().find(|b| b.0 == first).ok_or("blink: left, right, both or off")?.1) } "siren" => { few(1)?; Deed::Siren(on()?) } "brake" => { few(1)?; Deed::Brake(on()?) } "horn" => { few(0)?; Deed::Horn } "face" => { few(1)?; Deed::Face(num(first)?) } "act" => { few(1)?; if first.is_empty() { return Err("act: which one".into()); } Deed::Act(first.into()) }
            "enter" => { if more.len() != 2 || more[1] != "left" { return Err("enter: parked car and left".into()); } Deed::Enter(first.into()) }
            "walk" => { let (mut to, mut speed) = (vec![], 1.4); for p in more { if let Some(v) = p.strip_prefix("speed=") { speed = num(v)?; if !(0.3..=8.).contains(&speed) { return Err("walk: speed 0.3 to 8".into()); } continue; } let (x, z) = p.split_once(',').ok_or("walk: points as x,z")?; to.push([num(x)?, num(z)?]); } if to.is_empty() { return Err("walk: where to".into()); } Deed::Walk(to, speed) }
            _ => return Err(format!("cue: nobody can {what}")) }; Ok(Cue { t: num(t)?, who: who.to_string(), deed })
    }
    pub fn text(&self) -> String { let on = |b: bool| if b { "on" } else { "off" }; format!("cue {} {} {}\n", show(self.t), self.who, match &self.deed { Deed::Door(d, open, s) => format!("{} {} {}", if *open { "open" } else { "shut" }, DOORS.iter().find(|x| x.1 == *d).unwrap().0, show(*s)), Deed::Blink(b) => format!("blink {}", BLINKS.iter().find(|x| x.1 == *b).unwrap().0), Deed::Siren(b) => format!("siren {}", on(*b)), Deed::Brake(b) => format!("brake {}", on(*b)), Deed::Horn => "horn".into(), Deed::Walk(p, v) => format!("walk {} speed={}", p.iter().map(|p| format!("{},{}", show(p[0]), show(p[1]))).collect::<Vec<_>>().join(" "), show(*v)), Deed::Face(h) => format!("face {}", show(*h)), Deed::Enter(n) => format!("enter {n} left"), Deed::Act(n) => format!("act {n}") }) }
}
/// Does everybody exist, and can they do what they are told
pub fn check(cast: &[Actor], cues: &[Cue]) -> Result<(), String> {
    for (i, a) in cast.iter().enumerate() { if cast[..i].iter().any(|b| b.name == a.name) { return Err(format!("two actors are called {}", a.name)); } }
    for c in cues {
        if let Deed::Enter(name) = &c.deed {
            if !cast.iter().any(|a| a.name == *name && matches!(a.role, Role::Parked { driver: false, .. })) { return Err("enter needs an empty parked car".into()); }
            if cues.iter().any(|q| !std::ptr::eq(q,c) && (q.who == c.who || matches!(&q.deed, Deed::Enter(n) if n==name) || q.who == *name && matches!(q.deed,Deed::Door(Door::Left,..)))) { return Err("enter controls this actor and door".into()); }
        }
        let foot = matches!(c.deed, Deed::Enter(_) | Deed::Walk(..) | Deed::Face(_) | Deed::Act(_)); if c.who == CAR { if !matches!(c.deed, Deed::Door(..) | Deed::Blink(_)) { return Err("cue: the car of the take knows open, shut and blink".into()); } continue; } let a = cast.iter().find(|a| a.name == c.who).ok_or_else(|| format!("cue: no actor {}", c.who))?; if matches!(a.role, Role::Person { .. }) != foot { return Err(format!("cue: {} cannot do that", c.who)); } } Ok(())
}

/// Turns places beside the car into places of the city. car: where it is at a second and which way it looks
pub fn settle(cast: &[Actor], cues: &[Cue], car: &dyn Fn(f64) -> (V3, V3)) -> (Vec<Actor>, Vec<Cue>) {
    let (mut cast, mut cues) = (cast.to_vec(), cues.to_vec());
    for a in &mut cast {
        let (Role::Parked { at, .. } | Role::Person { at, .. }) = &mut a.role else { continue }; let Some(t) = at.by else { continue }; let (p, z) = car(t); let own = z[0].atan2(z[2]); let (sin, cos) = own.sin_cos(); let put = |l: f64, f: f64| [p[0] + cos * l + sin * f, p[2] - sin * l + cos * f];
        let [x, z] = put(at.x, at.z); *at = Spot { x, z, heading: own.to_degrees() + at.heading, y: at.y.or(Some(p[1])), by: None };
        for c in cues.iter_mut().filter(|c| c.who == a.name) { match &mut c.deed { Deed::Walk(to, _) => for q in to { *q = put(q[0], q[1]); }, Deed::Face(h) => *h += own.to_degrees(), _ => {} } }
    } (cast, cues)
}

/// The way back: a place of the city as it is said for this spot, beside the car or in the city
pub fn beside(at: &Spot, car: &dyn Fn(f64) -> (V3, V3), to: [f64; 2]) -> [f64; 2] { let Some(t) = at.by else { return to }; let (p, z) = car(t); let (sin, cos) = z[0].atan2(z[2]).sin_cos(); let (x, z) = (to[0] - p[0], to[1] - p[2]); [cos * x - sin * z, sin * x + cos * z] }

fn smooth(k: f64) -> f64 { let k = clamp(k, 0., 1.); k * k * (3. - 2. * k) }
/// Cues of one actor up to this second, in the order of time (film.rs keeps them sorted)
fn till<'a>(cues: &'a [Cue], who: &'a str, t: f64) -> impl Iterator<Item = &'a Cue> + 'a { cues.iter().filter(move |c| c.who == who && c.t <= t) }
/// How far a door is open, 0 to 1
pub fn door(cues: &[Cue], who: &str, which: Door, t: f64) -> f64 {
    if which == Door::Left {
        if let Some(c) = cues.iter().find(|c| matches!(&c.deed, Deed::Enter(n) if n == who)) {
            let u = t - c.t;
            return smooth((u - 1.18) / 0.88) * (1. - smooth((u - 3.74) / 0.74));
        }
    }
    let mut now: (f64, f64, f64, f64) = (0., 0., 0., 1.); let at = |n: (f64, f64, f64, f64), t: f64| mix(n.0, n.1, smooth((t - n.2) / n.3)); for c in till(cues, who, t) { if let Deed::Door(d, open, long) = c.deed { if d == which { now = (at(now, c.t), open as u8 as f64, c.t, long); } } } at(now, t) }
/// The indicators, and for how long
pub fn blink(cues: &[Cue], who: &str, t: f64) -> (i8, f64) { till(cues, who, t).filter_map(|c| if let Deed::Blink(b) = c.deed { Some((b, t - c.t)) } else { None }).last().unwrap_or((0, 0.)) }
pub fn siren(cues: &[Cue], who: &str, t: f64) -> bool { till(cues, who, t).filter_map(|c| if let Deed::Siren(b) = c.deed { Some(b) } else { None }).last().unwrap_or(false) }
pub fn brake(cues: &[Cue], who: &str, t: f64) -> bool { till(cues, who, t).filter_map(|c| if let Deed::Brake(b) = c.deed { Some(b) } else { None }).last().unwrap_or(false) }
/// Did it sound its horn between these two seconds
pub fn horn(cues: &[Cue], who: &str, from: f64, to: f64) -> bool { till(cues, who, to).any(|c| c.deed == Deed::Horn && c.t > from) }

/// Which panel a door is and the angle at which it stands wide open. The point and the axis of the hinge are the game's (in the game no door opens: its limit is 0), how far is ours: 63 degrees, bonnet and boot as far as the game lets them swing, at least 40
pub fn swing(panels: &[Panel], d: Door) -> Option<(usize, f64)> {
    let (i, q) = panels.iter().enumerate().find(|(_, q)| q.hinge.is_some() && match d { Door::Left => q.role == 31, Door::Right => q.role == 32, Door::Bonnet => q.role == 4, Door::Boot => q.role == 5, Door::RearLeft => matches!(q.role, 52..=57) && q.mid[0] > 0., Door::RearRight => matches!(q.role, 52..=57) && q.mid[0] < 0. })?;
    let (at, axis, limit) = q.hinge?; let lid = matches!(d, Door::Bonnet | Door::Boot); let much: f64 = if lid { limit.abs().max(0.7) } else { 1.1 }; let out = |a: f64| { let v = add(at, crate::damage::around(sub(q.mid, at), axis, a), 1.); if lid { v[1] } else { v[0].abs() + v[1].max(q.mid[1]) - q.mid[1] } }; Some((i, if out(0.3) >= out(-0.3) { much } else { -much })) // the way that leads out of the car
}

/// Somebody on foot at a moment. act: an animation and its seconds
#[derive(Clone, Copy, Debug)] pub struct Stand { pub x: f64, pub z: f64, /* heading, radians */ pub way: f64, pub fast: f64, pub phase: f64, pub act: Option<(usize, f64)> }
const GAIN: f64 = 2.5; // m/s², how a walk begins and ends
/// Metres and speed after u seconds of a walk over `long` metres
fn stride(long: f64, v: f64, u: f64) -> (f64, f64) { let v = v.min((long * GAIN).sqrt()); let up = v / GAIN; let all = long / v + up; if u >= all { (long, 0.) } else if u < up { (GAIN * u * u / 2., GAIN * u) } else if u < all - up { (v * (u - up / 2.), v) } else { let r = all - u; (long - GAIN * r * r / 2., GAIN * r) } }
fn along(p: &[[f64; 2]], s: f64) -> [f64; 2] { let mut s = s.max(0.); for w in p.windows(2) { let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]); if s < l { return [mix(w[0][0], w[1][0], s / l), mix(w[0][1], w[1][1], s / l)]; } s -= l; } p[p.len() - 1] }
fn turn(from: f64, to: f64, k: f64) -> f64 { from + ((to - from + PI).rem_euclid(TAU) - PI) * k }
/// Where somebody is at second t: everything told so far, one after the other
pub fn person(at: &Spot, cues: &[Cue], who: &str, gait: Option<&Gait>, t: f64) -> Stand {
    let mut s = Stand { x: at.x, z: at.z, way: at.heading.to_radians(), fast: 0., phase: 0., act: None }; let all: Vec<&Cue> = till(cues, who, t).collect();
    for (i, c) in all.iter().enumerate() {
        let u = all.get(i + 1).map_or(t, |n| n.t) - c.t; (s.fast, s.act) = (0., None);
        match &c.deed {
            Deed::Walk(to, v) => {
                let p: Vec<[f64; 2]> = std::iter::once([s.x, s.z]).chain(to.iter().copied()).collect(); let long: f64 = p.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum(); if long < 0.05 { continue; }
                let (far, fast) = stride(long, *v, u); let [x, z] = along(&p, far); let (a, b) = (along(&p, (far - 0.4).min(long - 0.8).max(0.)), along(&p, (far + 0.4).max(0.8).min(long))); let dir = if (b[0] - a[0]).hypot(b[1] - a[1]) > 1e-3 { (b[0] - a[0]).atan2(b[1] - a[1]) } else { s.way };
                s.phase = (s.phase + far / gait.map_or(1.5, |g| g.steps().round(*v)) * TAU) % TAU; s = Stand { x, z, way: turn(s.way, dir, smooth(u / 0.6)), fast, ..s };
            }
            Deed::Face(h) => { let to = h.to_radians(); let long = 0.3 + ((to - s.way + PI).rem_euclid(TAU) - PI).abs() / 3.5; s.way = turn(s.way, to, smooth(u / long)); }
            Deed::Act(n) => if let Some((g, k)) = gait.and_then(|g| Some((g, g.named(n)?))) { let end = g.long(k); let (p, q) = (g.way(k, 0.).0, g.way(k, u.min(end))); let d = sub(q.0, p); let (sin, cos) = s.way.sin_cos(); s.x += cos * d[0] + sin * d[2]; s.z += -sin * d[0] + cos * d[2]; s.way += q.1[0].atan2(q.1[2]); if u < end { s.act = Some((k, u)); } },
            _ => {}
        }
    } s
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn beside_the_car_and_back() { let car = |_: f64| ([10., 3., -4.], [0.6, 0., 0.8]); let at = Spot { x: 2.5, z: -7., heading: 0., y: None, by: Some(1.) }; let (cast, _) = settle(&[Actor { name: "a".into(), role: Role::Person { look: 0, at } }], &[], &car); let Role::Person { at: to, .. } = cast[0].role.clone() else { panic!() }; let q = beside(&at, &car, [to.x, to.z]); assert!((q[0] - 2.5).abs() < 1e-9 && (q[1] + 7.).abs() < 1e-9 && (to.x - 10.).hypot(to.z + 4.) > 7.); assert_eq!(beside(&to, &car, [1., 2.]), [1., 2.]); }
    fn cues(t: &str) -> Vec<Cue> { t.split(';').map(|l| Cue::read(l.trim()).unwrap()).collect() }
    #[test] fn words_come_back() {
        for l in ["blue take=n-01 late=-1.5", "red car=171 at=1.5,-20,90 y=12 paint=2 body=1 driver=1", "ann person=3 at=0,0,180", "ann person=3 by=4.5,-3,10,90"] { let a = Actor::read(l).unwrap(); assert_eq!(a.text(), format!("actor {l}\n")); }
        for l in ["3.5 blue open left 0.8", "4 blue shut boot 1", "1 blue blink both", "0 blue siren on", "2 blue brake off", "2 blue horn", "1 ann walk 1,2 3,-4.5 speed=2", "5 ann face -90", "6 ann act Avoid_N"] { assert_eq!(Cue::read(l).unwrap().text(), format!("cue {l}\n")); }
        for bad in ["blue", "blue take=a car=3", "car take=a", "ann person=1", "ann person=1 at=1,2", "red car=x at=1,2,3", "red car=3 by=1,2,3"] { assert!(Actor::read(bad).is_err(), "{bad}"); } for bad in ["1 blue", "x blue horn", "1 blue open window", "1 ann walk", "1 ann walk 5", "1 ann walk 1,2 speed=50", "1 blue siren maybe", "1 blue fly"] { assert!(Cue::read(bad).is_err(), "{bad}"); }
        let cast = [Actor::read("blue take=a").unwrap(), Actor::read("ann person=1 at=0,0,0").unwrap()]; assert!(check(&cast, &cues("1 blue horn; 1 ann face 3; 1 car open left")).is_ok()); for bad in ["1 blue face 3", "1 ann horn", "1 bob horn", "1 car siren on"] { assert!(check(&cast, &cues(bad)).is_err(), "{bad}"); } assert!(check(&[cast[0].clone(), cast[0].clone()], &[]).is_err());
    }
    #[test] fn enter_owns_the_door() {
        let q = cues("0 joe enter ride left");
        let actors = [Actor::read("joe person=1 at=0,0,0").unwrap(), Actor::read("ride car=62 at=0,0,0").unwrap()];
        check(&actors,&q).unwrap();
        assert_eq!(q[0].text().trim(),"cue 0 joe enter ride left");
        assert!(check(&actors,&cues("0 joe enter ride left; 1 ride open left 1")).is_err());
        assert!(Cue::read("0 joe enter ride right").is_err());
        let d = |t| door(&q,"ride",Door::Left,t);
        assert_eq!((d(1.),d(2.1),d(3.7),d(4.5)),(0.,1.,1.,0.));
        for i in 1..500 { let t=i as f64/100.; assert!((d(t)-d(t-0.01)).abs()<0.022); }
    }
    #[test] fn doors_and_lamps() { let c = cues("1 a open left 1; 1.5 a shut left 1; 3 a blink left; 5 a blink off; 4 a horn"); let d = |t| door(&c, "a", Door::Left, t); assert_eq!((d(0.9), d(9.), door(&c, "a", Door::Right, 9.)), (0., 0., 0.)); assert!((d(1.4999) - 0.5).abs() < 0.01 && (d(1.5001) - 0.5).abs() < 0.01, "no jump when it is shut half open"); assert_eq!((blink(&c, "a", 4.), blink(&c, "a", 6.).0), ((-1, 1.), 0)); assert!(horn(&c, "a", 3.9, 4.) && !horn(&c, "a", 4., 4.1)); }
    #[test] fn walks_without_jumps() {
        let at = Spot { x: 0., z: 0., heading: 180., y: None, by: None }; let c = cues("1 a walk 0,5 5,5 speed=1.5; 6 a walk 5,0; 14 a face 0"); let p = |t| person(&at, &c, "a", None, t); assert!((p(0.).way - PI).abs() < 1e-9); let e = p(13.); assert!((e.x - 5.).abs() < 1e-9 && e.z.abs() < 1e-9 && e.fast == 0., "{e:?}"); assert!(p(20.).way.sin().abs() < 1e-9 && p(20.).way.cos() > 0.99);
        let mut was = p(0.); for i in 1..1200 { let q = p(i as f64 / 60.); let step = (q.x - was.x).hypot(q.z - was.z); assert!(step < 1.5 / 60. + 1e-6, "{i} {step}"); let round = (q.way - was.way + PI).rem_euclid(TAU) - PI; assert!(round.abs() < 0.2, "{i} turns by {round}"); was = q; }
        for (l, v) in [(10., 1.4), (0.3, 3.)] { let mut w = 0.; for i in 0..2000 { let (d, s) = stride(l, v, i as f64 / 100.); assert!(d >= w - 1e-9 && d <= l + 1e-9 && s <= v + 1e-9); w = d; } assert_eq!(w, l); }
    }
    #[test] fn places_beside_the_car() {
        let cast = [Actor::read("ann person=1 by=2,3,10,90").unwrap(), Actor::read("red car=1 at=5,6,7").unwrap(), Actor::read("bob person=1 at=0,0,0").unwrap()]; let all = cues("1 ann walk 0,0 -1,4; 2 ann face 0; 1 bob walk 1,2"); let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let (c, q) = settle(&cast, &all, &|t| { assert_eq!(t, 2.); ([100., 7., 200.], [1., 0., 0.]) }); // it looks along the first axis: its left is against the third
        let Role::Person { at, .. } = &c[0].role else { panic!() }; assert!(near(at.x, 110.) && near(at.z, 197.) && near(at.heading, 180.) && at.y == Some(7.) && at.by.is_none(), "{at:?}"); let left = cross([0., 1., 0.], [1., 0., 0.]); assert!(near(left[2], -1.));
        assert!(matches!(&q[0].deed, Deed::Walk(p, _) if near(p[0][0], 100.) && near(p[0][1], 200.) && near(p[1][0], 104.) && near(p[1][1], 201.)), "{:?}", q[0]); assert!(matches!(q[1].deed, Deed::Face(h) if near(h, 90.))); assert_eq!((&c[1..], &q[2]), (&cast[1..], &all[2]));
    }
    #[test] fn doors_swing_out() {
        let q = |role, hinge, mid| Panel { role, over: None, flags: 3, hinge: Some(hinge), mid, half: [0.1, 0.3, 0.7], bulbs: vec![], glass: None }; let p = [q(32, ([-0.96, -0.08, 0.76], [0., 1., 0.], 0.), [-0.86, -0.17, 0.04]), q(31, ([0.96, -0.08, 0.76], [0., -1., 0.], 0.), [0.86, -0.17, 0.04]), q(4, ([0., 0.14, 0.71], [-1., 0., 0.], 0.57), [0., 0.08, 1.57])];
        for (d, k) in [(Door::Left, 0), (Door::Right, 0), (Door::Bonnet, 1)] { let (i, a) = swing(&p, d).unwrap(); let (at, axis, _) = p[i].hinge.unwrap(); let v = add(at, crate::damage::around(sub(p[i].mid, at), axis, a), 1.); assert!(v[k].abs() > p[i].mid[k].abs() + 0.3, "{d:?} {v:?}"); } assert!(swing(&p, Door::Boot).is_none());
    }
}
