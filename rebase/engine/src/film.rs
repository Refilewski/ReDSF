//! Films: shots cut from takes, each with its own camera and pace, and two styles side by side with a line that moves. A film is a short text file, written by the editor in the game (studio.rs), by hand, or by the MCP server (rebase/film).
//!   size 1920x1080 | fps 60 | blend 1 (2 with fps 120: a film of 60, each picture blended of three) | samples 1 (16 with quality=film: so many moments make one picture) | shutter 180 (degrees, for samples) | take NAME | style look=modern2 quality=best | against look=original | split sweep  or  split 0:1:18 2:0.5:18 5:0:18 (second : part of the left picture 0-1 : tilt in degrees) | labels 1 | sound 1 | hud 0 | movies 1 (a cutscene with the game's own Bink film over it) | apart 0 | music file.mp3 0.8
//!   shot from=3 to=6.5 speed=1,0.3,1 cam=side [angle=80,110 far=5 high=0.8 fov=40 aim=0.2,0.5 loose=0 shake=0.3 follow=0 take=NAME]
//!     and like a film camera: [lens=35,85 (mm, instead of fov) stop=2.8 (the aperture: smaller is softer behind and in front) focus=car,12,car (what is sharp: the car or metres; it rests at each and is pulled to the next) roll=0,8 (leans, degrees) slide=-3,3 (metres along the road, for cameras by the road) hand=1 (held by a person) hold=1 (the car keeps its size while the camera moves: dolly zoom) ease=1 (starts and stops gently)]
//!     on=NAME: the camera follows this actor instead of the car (not chase, bonnet and bumper)
//!   drive NAME ...     how a take of this film is made when it is not there: recipe.rs. With these the film is a whole scene in one file
//!   take scene:66 (or its name)     a cutscene of the game instead of a drive, read from the player's copy (cutscene.rs; --scenes lists them): cam=game is the game's own camera, the other cars are actors called car9 and so on. No shot at all: the whole scene
//!   actor NAME ... | cue 3.5 NAME ...     other cars and people in the picture and what they do: cast.rs
//!   change 4 fade 1.5 hour=night weather=rain dlss5=0      (from second 4 of the film; cut, fade or wipe; how long it takes; anything the graphics settings know. A fade of nothing but the hour moves the sun)
//!   key 3.5 x y z yaw pitch fov      (of the shot above, with cam=free; seconds of the take)
use crate::{cast::{self, Actor, Cue}, math::*, recipe::{self, Recipe}, render::Style, sky, take::{Good, Take, What}}; const RAD: f64 = std::f64::consts::PI / 180.;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Chase, Bonnet, Bumper, /* goes round the car */ Around, /* stands by the road and turns after the car */ Stand, /* along the user's own points */ Free, /* fixed to the body, leans and shakes with it */ Mount, /* the cameras of a cutscene of the game (cutscene.rs); in other films as Chase */ Game }
/// Around: angle (degrees, 0: in front of the car, 90: left of it), far (from its middle) and high (above its middle), each a list of values the shot goes through; aim: how far above and ahead of the middle it looks; loose: does not turn with the car.
/// Stand: far and high by the road, angle above 0: left. fov: vertical degrees, 0: zooms by itself
#[derive(Clone, PartialEq, Debug)] pub struct Cam { pub kind: Kind, pub angle: Vec<f64>, pub far: Vec<f64>, pub high: Vec<f64>, pub fov: Vec<f64>, pub aim: [f64; 2], pub loose: bool, pub shake: f64, /* Free: looks at the car, whatever the points say */ pub follow: bool,
    /* the aperture (f-number), empty: everything sharp */ pub stop: Vec<f64>, /* metres, CAR: the car */ pub focus: Vec<f64>, pub roll: Vec<f64>, /* metres along the road from where it stands */ pub slide: Vec<f64>, pub hand: f64, pub hold: bool, pub ease: bool }
/// In `focus`: the car, wherever it is
pub const CAR: f64 = 0.;
/// A picture of 24 mm height, as on 35 mm film for photographs: focal length in mm <-> vertical degrees
pub fn lens(mm: f64) -> f64 { 2. * (12. / mm).atan() / RAD } pub fn mm(fov: f64) -> f64 { 12. / (fov * RAD / 2.).tan() }
/// What the glass does at a moment. wide: as in lens.comp, the largest circle of blur as part of the height (its radius); sharp: metres along the view
#[derive(Clone, Copy, PartialEq, Debug, Default)] pub struct Optics { pub roll: f64, pub wide: f64, pub sharp: f64 }
type Preset = (&'static str, &'static str, Kind, &'static [f64], &'static [f64], &'static [f64], &'static [f64], [f64; 2], bool);
/// Name in the file, in the menu, kind, angle, far, high, fov, aim, loose
pub const CAMS: [Preset; 23] = [("chase", "Behind the car", Kind::Chase, &[], &[], &[], &[], [0.; 2], false), ("bonnet", "Bonnet", Kind::Bonnet, &[], &[], &[], &[], [0.; 2], false), ("bumper", "Bumper", Kind::Bumper, &[], &[], &[], &[], [0.; 2], false),
    ("orbit", "Round the car", Kind::Around, &[150., 390.], &[6.2], &[1.1, 1.6], &[40.], [0.1, 0.], false), ("side", "Beside it", Kind::Around, &[82., 104.], &[5.6, 5.0], &[0.45], &[36.], [0.05, 0.1], false), ("front", "In front of it", Kind::Around, &[22., -14.], &[6.4, 5.4], &[0.5], &[34.], [0.1, 0.], false),
    ("wheel", "Low by the wheel", Kind::Around, &[143., 137.], &[3.3, 3.0], &[-0.05, 0.02], &[50.], [-0.1, 1.7], false), ("nose", "Low by the nose", Kind::Around, &[38., 30.], &[3.5, 3.2], &[-0.1, 0.05], &[50.], [0., -0.6], false), ("quarter", "Rear quarter", Kind::Around, &[205., 215.], &[6.4, 5.4], &[0.8, 0.5], &[36.], [0.1, 0.5], false),
    ("crane", "Up over the city", Kind::Around, &[188., 172.], &[6., 9., 17.], &[0.9, 3.5, 11.], &[46.], [0.2, 2.], false), ("dive", "Down to the car", Kind::Around, &[160., 200.], &[19., 9., 5.8], &[13., 4., 0.8], &[44.], [0.2, 1.], false), ("top", "From above", Kind::Around, &[180.], &[1.5, 3.], &[17., 21.], &[42.], [0., 2.], false),
    ("drone", "Drone behind", Kind::Around, &[172., 190.], &[12., 10.], &[4.2, 3.4], &[40.], [0.3, 4.], false), ("stand", "By the road", Kind::Stand, &[], &[5.5], &[0.75], &[0.], [0.1, 0.], false), ("tele", "From afar", Kind::Stand, &[], &[16.], &[1.4], &[0.], [0.1, 0.], false), ("rail", "On rails by the road", Kind::Stand, &[], &[4.5], &[0.6], &[28.], [0.1, 0.], false), ("lift", "Crane by the road", Kind::Stand, &[], &[7.], &[0.6, 6.], &[34.], [0.1, 0.], false), ("hand", "Held in the hand", Kind::Stand, &[], &[6.], &[1.65], &[0.], [0.1, 0.], false),
    ("door", "On the door", Kind::Mount, &[118.], &[1.95], &[0.25], &[46.], [0.1, 3.], false), ("hub", "On the body, by the wheel", Kind::Mount, &[97.], &[1.75], &[0.], &[62.], [-0.35, 1.5], false), ("driver", "On the bonnet, at the driver", Kind::Mount, &[8.], &[2.3], &[0.85], &[40.], [0.55, 0.], false),
    ("free", "My own points", Kind::Free, &[], &[], &[], &[], [0.1, 0.], false), ("game", "As in the game", Kind::Game, &[], &[], &[], &[], [0.; 2], false)];
pub fn cam(name: &str) -> Option<Cam> { let c = CAMS.iter().find(|c| c.0 == name)?; Some(Cam { kind: c.2, angle: c.3.into(), far: c.4.into(), high: c.5.into(), fov: c.6.into(), aim: c.7, loose: c.8, shake: match c.0 { "chase" | "bonnet" | "bumper" | "top" | "orbit" => 0., "wheel" | "nose" | "stand" | "side" => 0.35, "rail" | "lift" | "hand" | "door" | "hub" | "driver" | "game" => 0., _ => 0.2 }, follow: false, stop: vec![], focus: vec![CAR], roll: vec![0.], slide: match c.0 { "rail" => vec![-3., 3.], _ => vec![0.] }, hand: (c.0 == "hand") as u8 as f64, hold: false, ease: matches!(c.0, "rail" | "lift") }) }
/// Where the focus is: it rests at each value and is pulled to the next. In between by 1/metres, as the ring of a lens turns
fn pull(v: &[f64], at: f64) -> f64 { let n = v.len(); if n < 2 { return v.first().copied().unwrap_or(10.); } let x = clamp(at, 0., 1.) * (n - 1) as f64; let i = (x as usize).min(n - 2); 1. / mix(1. / v[i], 1. / v[i + 1], smooth(x - i as f64)) }

/// The values a shot goes through, evenly spread over it, as one smooth line. at: 0-1
pub fn curve(v: &[f64], at: f64) -> f64 { let n = v.len(); if n < 2 { return v.first().copied().unwrap_or(0.); } let x = clamp(at, 0., 1.) * (n - 1) as f64; let i = (x as usize).min(n - 2); let k = x - i as f64; let p = |j: i64| v[(i as i64 + j).clamp(0, n as i64 - 1) as usize]; let (a, b) = (p(0), p(1)); let (ta, tb) = ((b - p(-1)) / 2., (p(2) - a) / 2.); if n == 2 { return mix(a, b, k); } hermite(a, ta, b, tb, k) }
fn hermite(a: f64, ta: f64, b: f64, tb: f64, k: f64) -> f64 { let (k2, k3) = (k * k, k * k * k); a * (2. * k3 - 3. * k2 + 1.) + ta * (k3 - 2. * k2 + k) + b * (3. * k2 - 2. * k3) + tb * (k3 - k2) }
fn smooth(k: f64) -> f64 { let k = clamp(k, 0., 1.); k * k * (3. - 2. * k) }

/// A point of the user's own camera: when (seconds of the take), where, which way, field of view in degrees
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Key { pub t: f64, pub at: V3, pub yaw: f64, pub pitch: f64, pub fov: f64 }
#[derive(Clone, PartialEq, Debug)] pub struct Shot { pub take: Option<String>, /* the actor that the camera follows */ pub on: Option<String>, pub from: f64, pub to: f64, pub speed: Vec<f64>, pub name: String, pub cam: Cam, pub keys: Vec<Key> }
impl Shot {
    pub fn new(from: f64, to: f64, name: &str) -> Shot { Shot { take: None, on: None, from, to, speed: vec![1.], name: name.into(), cam: cam(name).unwrap_or_else(|| cam("chase").unwrap()), keys: vec![] } }
    pub fn dress(&mut self, name: &str) { if let Some(c) = cam(name) { self.cam = c; self.name = name.into(); } }
    fn pace(&self, u: f64) -> f64 { curve(&self.speed, u).max(0.05) }
    const PARTS: usize = 128;
    /// Seconds of the film that pass until a part of the shot (0-1), for each of PARTS steps
    fn clock(&self) -> Vec<f64> { let step = (self.to - self.from).max(0.02) / Shot::PARTS as f64; let mut s = 0.; std::iter::once(0.).chain((0..Shot::PARTS).map(|i| { s += step / self.pace((i as f64 + 0.5) / Shot::PARTS as f64); s })).collect() }
    pub fn long(&self) -> f64 { *self.clock().last().unwrap() }
    /// Seconds since the beginning of the shot -> how much of it is over, 0-1
    pub fn part(&self, s: f64) -> f64 { let c = self.clock(); let i = c.partition_point(|x| *x <= s).clamp(1, Shot::PARTS) - 1; clamp((i as f64 + (s - c[i]) / (c[i + 1] - c[i])) / Shot::PARTS as f64, 0., 1.) }
    pub fn time(&self, part: f64) -> f64 { mix(self.from, self.to, part) }
    /// The other way round: a time of the take -> seconds since the beginning of the shot
    pub fn when(&self, t: f64) -> f64 { let c = self.clock(); let x = clamp((t - self.from) / (self.to - self.from).max(1e-6), 0., 1.) * Shot::PARTS as f64; let i = (x as usize).min(Shot::PARTS - 1); mix(c[i], c[i + 1], x - i as f64) }

    /// Camera of Around, Stand and Free: eye, the point it looks at, vertical degrees. at: 0-1; s: seconds of the film, for the hand that holds it; asp: width by height; stand: where the camera of Stand is; clear: how far the way is free from a point in a direction
    pub fn eye(&self, take: &Take, at: f64, s: f64, asp: f64, stand: Option<V3>, clear: &dyn Fn(V3, V3, f64) -> f64) -> (V3, V3, f64) {
        let c = &self.cam; let on = |at: f64| if c.ease { smooth(at) } else { at }; let t = self.time(at); let car = take.pos(t); let tall = asp < 1.; let wide = |fov: f64| 2. * ((fov * RAD / 2.).tan() * if tall { 1.75 } else { 1. }).atan() / RAD;
        let (eye, look, fov) = match c.kind {
            Kind::Free => { let (eye, yaw, pitch, fov) = self.rail(t); let d = [yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()]; (eye, if c.follow { add(car, [0., 1., 0.], c.aim[0]) } else { add(eye, d, 10.) }, wide(fov)) }
            Kind::Stand => { let eye = stand.unwrap_or(add(car, [6., 1., 0.], 1.)); let way = take.way(self.time(0.5), 0.4); let track = |at: f64| add(mulk(way, curve(&c.slide, on(at))), [0., 1., 0.], curve(&c.high, on(at)) - curve(&c.high, 0.5));
                let eye = if c.slide.iter().all(|x| *x == 0.) && c.high.len() < 2 { eye } else { let k = (0..=4).map(|i| { let d = track(i as f64 / 4.); let l = len(d); if l < 0.05 { 1. } else { clamp((clear(eye, mulk(d, 1. / l), l + 0.5) - 0.5) / l, 0., 1.) } }).fold(1., f64::min); add(eye, track(at), k) }; // as much of the way as is free, the same share all along
                let look = add(car, [0., 1., 0.], c.aim[0]); let far = len(sub(look, eye)); let fov = curve(&c.fov, on(at)); let fov = if fov > 0. { wide(fov) } else { let room = if tall { 7.4 } else { 11.5 }; 2. * (room / asp / (2. * far.max(1.))).atan() / RAD }; (eye, look, clamp(fov, 5., if tall { 88. } else { 62. })) }
            Kind::Mount => { let [_, y, z] = axes(take, t); let left = cross(y, z); let a = curve(&c.angle, on(at)) * RAD; let far = curve(&c.far, on(at)); let mid = add(car, y, 0.35); (add(add(add(mid, z, a.cos() * far), left, a.sin() * far), y, curve(&c.high, on(at))), add(add(car, z, c.aim[1]), y, 0.35 + c.aim[0]), wide(curve(&c.fov, on(at)))) }
            _ => {
                let hang = |at: f64| { let t = self.time(at); let car = take.pos(t); let way = if c.loose { take.way(self.from, 0.5) } else { take.way(t, 0.55) }; let a = curve(&c.angle, on(at)) * RAD; let left = cross([0., 1., 0.], way); let out = add(mulk(way, a.cos()), left, a.sin()); let far = curve(&c.far, on(at)) * if tall { 1.2 + 0.65 * a.sin().abs() } else { 1. }; /* an upright picture is narrow: a car from the side needs more room */ let line = add(mulk(out, far), [0., 1., 0.], curve(&c.high, on(at))); let look = add(add(car, way, c.aim[1]), [0., 1., 0.], c.aim[0]); (add(car, [0., 1., 0.], 0.35), line, look) };
                let (base, line, look) = hang(at); let free = |at: f64| { let (b, l, _) = hang(at); let far = len(l); (clear(b, mulk(l, 1. / far), far) / far).min(1.) }; // walls in the way: the camera comes closer already before them, not at once
                let span = 0.5 / (self.to - self.from).max(0.1); let near: Vec<f64> = (-6..=6).map(|i| free(clamp(at + span * i as f64 / 6., 0., 1.))).collect(); let mean = near.iter().sum::<f64>() / near.len() as f64; let k = mean.min(near[6]); let far = len(line); let k = k.max((1.3 / far).min(1.)); (add(base, line, k), look, wide(curve(&c.fov, on(at))))
            }
        };
        let fov = if c.hold && at > 0. { let mut q = self.clone(); (q.cam.hold, q.cam.shake, q.cam.hand) = (false, 0., 0.); let (e, _, first) = q.eye(take, 0., s, asp, stand, clear); let away = |t: f64, e: V3| (len(sub(take.pos(t), e)) - skin(take, t, e)).max(0.5); let size = away(self.from, e) * (first * RAD / 2.).tan(); clamp(2. * (size / away(t, eye)).atan() / RAD, 3., 110.) } else { fov };
        let (eye, look) = if c.hand > 0. { self.held(take, t, s, eye, look, fov) } else { (eye, look) };
        let k = c.shake * fov / 45. * 0.012; if k <= 0. { return (eye, look, fov); } let w = |a: f64, b: f64, c: f64| (s * a + b).sin() + 0.6 * (s * a * 2.3 + c).sin() + 0.25 * (s * a * 5.1 + b * c).sin(); let d = sub(look, eye); let far = len(d); let x = norm(cross([0., 1., 0.], d)); let y = norm(cross(d, x)); (eye, add(add(look, x, far * k * w(1.7, 0.3, 1.9) * 0.6), y, far * k * w(2.1, 2.2, 0.7) * 0.6), fov)
    }
    /// A person holds the camera: it sways with the breath and the feet, and the eye follows the car a little late
    fn held(&self, take: &Take, t: f64, s: f64, eye: V3, look: V3, fov: f64) -> (V3, V3) {
        let k = self.cam.hand; let w = |hz: f64, p: f64| { let a = s * hz * 6.28318; (a + p).sin() * 0.6 + (a * 1.618 + p * 2.3).sin() * 0.3 + (a * 2.71 + p * 3.7).sin() * 0.1 };
        let d = sub(look, eye); let far = len(d).max(0.1); let x = norm(cross([0., 1., 0.], d)); let eye_ = add(add(eye, x, 0.035 * k * w(0.45, 0.4)), [0., 1., 0.], 0.025 * k * w(0.7, 1.7));
        let late = sub(take.pos((t - 0.07 * k * (1. + 0.6 * w(0.35, 2.9))).max(take.begin())), take.pos(t)); let most = far * (fov * RAD / 2.).tan() * 0.3; let l = len(late); let late = if l > most { mulk(late, most / l) } else { late };
        let tremble = far * fov / 45. * k; let y = norm(cross(d, x)); (eye_, add(add(add(look, late, 1.), x, tremble * (0.009 * w(0.5, 5.1) + 0.0012 * w(5.3, 0.9))), y, tremble * (0.007 * w(0.62, 3.3) + 0.0012 * w(6.1, 2.2))))
    }
    /// How the camera leans and what is sharp. eye, look, fov: from `eye`, or of a camera of the game
    pub fn optics(&self, take: &Take, at: f64, eye: V3, look: V3, fov: f64) -> Optics {
        let c = &self.cam; let on = if c.ease { smooth(at) } else { at }; let dir = norm(sub(look, eye)); let t = self.time(at); let ax = axes(take, t);
        let own = if c.kind == Kind::Mount { let x = norm(cross([0., 1., 0.], mulk(dir, -1.))); dot(ax[1], x).atan2(dot(ax[1], cross(mulk(dir, -1.), x))) } else { 0. }; let roll = own + curve(&c.roll, on) * RAD; if c.stop.is_empty() { return Optics { roll, ..Optics::default() }; }
        let to = sub(take.pos(t), eye); let car = if c.kind == Kind::Mount { len(sub(look, eye)) } else { dot(to, dir) - 0.7 * skin(take, t, eye) }.max(0.3); // a camera on the car: what it looks at. Elsewhere a little behind the nearest side, so that more of the car is sharp
        let v: Vec<f64> = c.focus.iter().map(|x| if *x == CAR { car } else { *x }).collect(); let sharp = pull(&v, at); let f = mm(fov) / 1000.; let wide = 0.5 * f / curve(&c.stop, on).max(0.5) * f / (sharp - f).max(0.05) / 0.024; Optics { roll, wide: wide.min(0.08), sharp }
    }
    /// Along the user's own points: place, yaw, pitch, field of view
    pub fn rail(&self, t: f64) -> (V3, f64, f64, f64) {
        let k = &self.keys; let n = k.len(); if n == 0 { return ([0., 50., 0.], 0., 0., 45.); } let all = |k: &Key| [k.at[0], k.at[1], k.at[2], k.yaw, k.pitch, k.fov]; let mut v: Vec<[f64; 6]> = k.iter().map(all).collect(); for i in 1..n { v[i][3] = v[i - 1][3] + wrap(v[i][3] - v[i - 1][3]); }
        if n == 1 || t <= k[0].t { let q = v[0]; return ([q[0], q[1], q[2]], q[3], q[4], q[5]); } if t >= k[n - 1].t { let q = v[n - 1]; return ([q[0], q[1], q[2]], q[3], q[4], q[5]); }
        let i = k.partition_point(|q| q.t <= t).clamp(1, n - 1) - 1; let h = (k[i + 1].t - k[i].t).max(1e-6); let x = (t - k[i].t) / h; let way = |i: usize, j: usize| if i == 0 || i == n - 1 { 0. } else { (v[i + 1][j] - v[i - 1][j]) / (k[i + 1].t - k[i - 1].t).max(1e-6) }; // it starts and ends gently
        let q: [f64; 6] = std::array::from_fn(|j| hermite(v[i][j], way(i, j) * h, v[i + 1][j], way(i + 1, j) * h, x)); ([q[0], q[1], q[2]], q[3], q[4], q[5])
    }
    /// Where a camera by the road sees the car longest. ground: height below a point; clear as above
    pub fn post(&self, take: &Take, tall: bool, ground: &dyn Fn(V3) -> Option<f64>, clear: &dyn Fn(V3, V3, f64) -> f64) -> V3 {
        let c = &self.cam; let far = curve(&c.far, 0.5) * if tall { 1.6 } else { 1. }; let high = curve(&c.high, 0.5); let want = c.angle.first().copied().unwrap_or(0.); let mut best = (f64::MIN, take.pos(self.time(0.5)));
        for at in [0.55, 0.7, 0.4, 0.85, 0.25] { let t = self.time(at); let car = take.pos(t); let way = take.way(t, 0.4); let left = cross([0., 1., 0.], way); for side in [1., -1.] { if want * side < 0. { continue; } for k in [1., 1.35, 0.75, 1.8] {
            let p = add(car, left, side * far * k); let Some(h) = ground([p[0], car[1] + 1.5, p[2]]) else { continue }; if (h - car[1]).abs() > 3.5 { continue; } let eye = [p[0], h + high, p[2]]; if [[1., 0., 0.], [-1., 0., 0.], [0., 0., 1.], [0., 0., -1.]].iter().any(|d| clear(eye, *d, 0.8) < 0.7) { continue; }
            let seen = (0..12).filter(|i| { let car = add(take.pos(self.time((*i as f64 + 0.5) / 12.)), [0., 0.3, 0.], 1.); let d = sub(car, eye); let l = len(d); l > 1.8 && clear(eye, mulk(d, 1. / l), l) >= l - 0.5 && !take.at(self.time((*i as f64 + 0.5) / 12.)).0.others.iter().any(|o| { let q = sub(o.pos, eye); let along = clamp(dot(q, d) / (l * l), 0., 0.9); len(sub(add(q, [0., 0.7, 0.], 1.), mulk(d, along))) < 1.9 }) }).count(); let near = (0..24).map(|i| len(sub(take.pos(self.time(i as f64 / 23.)), eye))).fold(f64::MAX, f64::min); if near < if tall { 3.4 } else { 1.9 } { continue; }
            let worth = seen as f64 - (k - 1.).abs() * 0.8 - (at - 0.55).abs(); if worth > best.0 { best = (worth, eye); }
        } } } if best.0 == f64::MIN { best.1 = add(add(best.1, cross([0., 1., 0.], take.way(self.time(0.5), 0.4)), 3.), [0., 1., 0.], 1.5); } best.1
    }
}

/// The axes of the car: right or left, up, ahead
fn axes(take: &Take, t: f64) -> [V3; 3] { let (a, b, k) = take.at(t); [norm(ease(a.x, b.x, k)), norm(ease(a.y, b.y, k)), norm(ease(a.z, b.z, k))] }

/// How much nearer the side of the car is that a camera sees than its middle; about, for a car of usual size
fn skin(take: &Take, t: f64, eye: V3) -> f64 { if take.car == crate::take::PERSON { return 0.3; } let ax = axes(take, t); let d = norm(sub(take.pos(t), eye)); (0.95 / dot(d, ax[0]).abs().max(1e-3)).min(2.2 / dot(d, ax[2]).abs().max(1e-3)) }

/// How the line between the two styles moves: name in the file and in the menu
pub const SPLITS: [(&str, &str); 7] = [("slant", "On a slant"), ("half", "Upright"), ("sweep", "Slant, sweeps across"), ("swing", "Slant, back and forth"), ("reveal", "First one, then the other"), ("spin", "Turns round"), ("level", "One above the other")];
/// Second of the film, how much of the picture belongs to the left one (0-1), tilt in degrees: 0 upright, above 0 like "/"
pub fn split(name: &str, long: f64) -> Option<Vec<[f64; 3]>> {
    const T: f64 = 18.; let l = long; Some(match name { "slant" => vec![[0., 0.5, T]], "half" => vec![[0., 0.5, 0.]], "level" => vec![[0., 0.5, 90.]], "sweep" => vec![[0., 1., T], [l * 0.15, 1., T], [l * 0.85, 0., T], [l, 0., T]], "swing" => vec![[0., 1., T], [l * 0.08, 1., T], [l * 0.3, 0.3, T], [l * 0.55, 0.72, T], [l * 0.78, 0.28, T], [l, 0.5, T]],
        "reveal" => vec![[0., 1., T], [(l * 0.5 - 0.45).max(0.), 1., T], [l * 0.5 + 0.45, 0., T]], "spin" => vec![[0., 0.5, 0.], [l * 0.12, 0.5, 0.], [l * 0.5, 0.5, 180.], [l * 0.88, 0.5, 360.], [l, 0.5, 360.]], _ => return None })
}
pub fn line(keys: &[[f64; 3]], s: f64) -> [f64; 2] { let i = keys.partition_point(|k| k[0] <= s); let (Some(a), b) = (keys.get(i.max(1) - 1), keys.get(i)) else { return [0.5, 0.] }; match b { Some(b) if i > 0 => { let k = smooth((s - a[0]) / (b[0] - a[0]).max(1e-6)); [mix(a[1], b[1], k), mix(a[2], b[2], k)] } _ => [a[1], a[2]] } }
/// Distance of a pixel from the line, in pixels: below 0 is the left picture. place: from `line`
pub fn beside(w: usize, h: usize, place: [f64; 2]) -> (f64, f64, f64) { let (s, c) = (place[1] * RAD).sin_cos(); let (hw, hh) = (w as f64 / 2., h as f64 / 2.); let reach = hw * c.abs() + hh * s.abs() + 0.004 * (w + h) as f64; (c, s, -(c * hw + s * hh) - (2. * place[0] - 1.) * reach) }
/// Puts the left picture over the right one, up to the line, which is drawn too. Both RGBA of the same size
pub fn join(left: &[u8], right: &mut [u8], w: usize, h: usize, place: [f64; 2]) {
    let (cx, cy, off) = beside(w, h, place); let half = (w.min(h) as f64 / 1080. * 2.2).max(0.8); let soft = half * 7.; let rows = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8); let each = h.div_ceil(rows);
    std::thread::scope(|t| for (k, (out, from)) in right.chunks_mut(each * w * 4).zip(left.chunks(each * w * 4)).enumerate() { t.spawn(move || for (y, (out, from)) in out.chunks_exact_mut(w * 4).zip(from.chunks_exact(w * 4)).enumerate() {
        let base = off + cy * ((k * each + y) as f64 + 0.5); for x in 0..w { let d = base + cx * (x as f64 + 0.5); let i = x * 4; if d > soft { if cx >= 0. && d > soft { if cx > 0. { break; } continue; } continue; } let own = clamp(0.5 - d, 0., 1.); let bar = clamp(half + 0.5 - d.abs(), 0., 1.); let shade = 1. - 0.35 * clamp(1. - (d.abs() - half) / (soft - half), 0., 1.).powi(2);
            for c in 0..3 { let p = mix(out[i + c] as f64, from[i + c] as f64, own) * shade; out[i + c] = (mix(p, 250., bar) + 0.5) as u8; } } }); });
}

/// How a change of the picture comes in. Wipe: along a slanted line that crosses the picture
#[derive(Clone, Copy, PartialEq, Debug)] pub enum How { Cut, Fade, Wipe } pub const HOWS: [(&str, &str, How); 3] = [("cut", "At once", How::Cut), ("fade", "Slowly", How::Fade), ("wipe", "Along a slanted line", How::Wipe)];
#[derive(Clone, PartialEq, Debug)] pub struct Change { pub at: f64, pub how: How, pub long: f64, pub text: String }
/// A stretch of the film drawn with one set of settings. how, long: how it comes over the one before; suns: from, to (seconds of the film), from which hour, to which
#[derive(Clone, Debug)] pub struct Layer { pub from: f64, pub to: f64, pub how: How, pub long: f64, pub left: bool, style: Style, suns: Vec<[f64; 4]> }
impl Layer {
    pub fn on(&self, s: f64) -> bool { s >= self.from - 1e-9 && s < self.to }
    /// The settings at a second of the film, and the moment between the hours when the sun has moved
    pub fn look(&self, s: f64) -> (Style, Option<f64>) { if self.suns.is_empty() { return (self.style, None); } let mut x = self.style.hour as f64; for q in &self.suns { if s >= q[0] { x = mix(q[2], q[3], smooth((s - q[0]) / (q[1] - q[0]).max(1e-6))); } } (Style { hour: sky::nearest(x), ..self.style }, Some(x)) }
    /// How much of the one before is still there: 1 at the start, 0 when this one is all
    pub fn before(&self, s: f64) -> f64 { if self.how == How::Cut || self.long <= 0. { 0. } else { 1. - smooth((s - self.from) / self.long) } }
}
/// Lays a later picture over an earlier one
pub fn cover(below: &[u8], top: &mut [u8], w: usize, h: usize, l: &Layer, s: f64) { let k = l.before(s); if k <= 0. { return; } if l.how == How::Wipe { return join(below, top, w, h, [k, 18.]); } let k = (k * 256.) as u32; for (t, b) in top.iter_mut().zip(below) { *t = ((*t as u32 * (256 - k) + *b as u32 * k + 128) >> 8) as u8; } }

#[derive(Clone, PartialEq, Debug)] pub struct Film { pub size: (i32, i32), pub fps: f64, /* so many drawn pictures make one of the film */ pub blend: usize, /* so many moments while the shutter is open make one picture, and how long it is open, in degrees of the time between two */ pub samples: usize, pub shutter: f64, pub take: String, pub style: String, /* the left picture, when two styles are compared */ pub against: Option<String>, pub split: String, pub labels: bool, pub sound: bool, pub hud: bool, /* the Bink films of the game over its cutscenes */ pub movies: bool, /* also a file for each style alone */ pub apart: bool, pub music: Option<(String, f64)>, pub changes: Vec<Change>, pub shots: Vec<Shot>, pub cast: Vec<Actor>, pub cues: Vec<Cue>, pub drives: Vec<Recipe> }
impl Default for Film { fn default() -> Film { Film { size: (1920, 1080), fps: 60., blend: 1, samples: 1, shutter: 180., take: String::new(), style: "look=modern2 quality=best".into(), against: None, split: "slant".into(), labels: true, sound: true, hud: false, movies: true, apart: false, music: None, changes: vec![], shots: vec![], cast: vec![], cues: vec![], drives: vec![] } } }
pub fn samples(n: f64) -> Result<usize, String> { if (1. ..=256.).contains(&n) && n.fract() == 0. { Ok(n as usize) } else { Err("samples: a whole number from 1 to 256".into()) } }
pub fn shutter(n: f64) -> Result<f64, String> { if (1. ..=360.).contains(&n) { Ok(n) } else { Err("shutter: 1 to 360 degrees".into()) } }
fn list(v: &[f64]) -> String { v.iter().map(|x| { let s = format!("{x:.4}"); s.trim_end_matches('0').trim_end_matches('.').to_string() }).collect::<Vec<_>>().join(",") }
impl Film {
    /// The cutscene of the game this film shows, when it is one
    pub fn scene(&self) -> Option<&str> { self.take.strip_prefix(crate::cutscene::WORD) }
    pub fn text(&self) -> String {
        let mut o = format!("size {}x{}\nfps {}\ntake {}\nstyle {}\n", self.size.0, self.size.1, self.fps, self.take, self.style); if self.blend > 1 { o += &format!("blend {}\n", self.blend); } if self.samples > 1 { o += &format!("samples {}\nshutter {}\n", self.samples, list(&[self.shutter])); } if let Some(a) = &self.against { o += &format!("against {a}\n"); } o += &format!("split {}\nlabels {}\nsound {}\nhud {}\napart {}\n", self.split, self.labels as u8, self.sound as u8, self.hud as u8, self.apart as u8); if !self.movies { o += "movies 0\n"; } if let Some((f, k)) = &self.music { o += &format!("music {f} {k}\n"); }
        for c in &self.changes { o += &format!("change {} {} {} {}\n", list(&[c.at]), HOWS[c.how as usize].0, list(&[c.long]), c.text); }
        for r in &self.drives { o += &r.text(); } for a in &self.cast { o += &a.text(); } for c in &self.cues { o += &c.text(); }
        for s in &self.shots {
            o += &format!("shot from={} to={} speed={} cam={}", list(&[s.from]), list(&[s.to]), list(&s.speed), s.name); let c = &s.cam; let Some(d) = cam(&s.name) else { continue }; for (n, a, b) in [("angle", &c.angle, &d.angle), ("far", &c.far, &d.far), ("high", &c.high, &d.high), ("fov", &c.fov, &d.fov)] { if a != b { o += &format!(" {n}={}", list(a)); } }
            if c.aim != d.aim { o += &format!(" aim={}", list(&c.aim)); } if c.loose != d.loose { o += &format!(" loose={}", c.loose as u8); } if c.shake != d.shake { o += &format!(" shake={}", list(&[c.shake])); } if c.follow { o += " follow=1"; } for (n, a, b) in [("stop", &c.stop, &d.stop), ("roll", &c.roll, &d.roll), ("slide", &c.slide, &d.slide)] { if a != b { o += &format!(" {n}={}", if a.is_empty() { "0".into() } else { list(a) }); } } if c.focus != d.focus { o += &format!(" focus={}", c.focus.iter().map(|x| if *x == CAR { "car".into() } else { list(&[*x]) }).collect::<Vec<_>>().join(",")); } if c.hand != d.hand { o += &format!(" hand={}", list(&[c.hand])); } for (n, a, b) in [("hold", c.hold, d.hold), ("ease", c.ease, d.ease)] { if a != b { o += &format!(" {n}={}", a as u8); } } if let Some(t) = &s.take { o += &format!(" take={t}"); } if let Some(n) = &s.on { o += &format!(" on={n}"); } o += "\n"; for k in &s.keys { o += &format!("key {} {} {} {} {} {} {}\n", list(&[k.t]), list(&k.at[..1]), list(&k.at[1..2]), list(&k.at[2..]), list(&[k.yaw]), list(&[k.pitch]), list(&[k.fov])); }
        } o
    }
    /// What is wrong is said with the number of the line
    pub fn read(text: &str) -> Result<Film, String> {
        let mut f = Film::default(); for (i, l) in text.lines().enumerate() { let l = l.trim(); if l.is_empty() || l.starts_with('#') { continue; } f.read_line(l).map_err(|e| format!("line {}: {e}", i + 1))?; }
        if f.shots.is_empty() && f.scene().is_none() { return Err("no shot in the film".into()); } if f.against.is_some() { f.keys()?; } recipe::check(&f.drives)?; cast::check(&f.cast, &f.cues)?; for (i, s) in f.shots.iter().enumerate() { if let Some(n) = &s.on { if s.take.is_some() || !f.cast.iter().any(|a| a.name == *n) { return Err(format!("shot {}: no actor {n} in it", i + 1)); } } } if f.samples > 1 && f.blend > 1 { return Err("samples and blend do the same: only one of them".into()); } Ok(f)
    }
    fn read_line(&mut self, l: &str) -> Result<(), String> {
        let (what, rest) = l.split_once(' ').map_or((l, ""), |(a, b)| (a, b.trim())); let num = |s: &str| s.parse::<f64>().ok().filter(|x| x.is_finite()).ok_or_else(|| format!("{s} is not a number")); let nums = |s: &str| s.split(',').map(num).collect::<Result<Vec<f64>, _>>(); let yes = |s: &str| matches!(s, "1" | "on" | "yes");
        match what {
            "size" => { let (w, h) = rest.split_once('x').ok_or("size: for example 1920x1080")?; let (w, h) = (num(w)? as i32, num(h)? as i32); if !(64..=7680).contains(&w) || !(64..=7680).contains(&h) || w % 2 + h % 2 > 0 { return Err("size: even numbers from 64 to 7680".into()); } self.size = (w, h); } "fps" => { self.fps = num(rest)?; if !(1. ..=240.).contains(&self.fps) { return Err("fps: 1 to 240".into()); } } "blend" => { let n = num(rest)?; if !(1. ..=8.).contains(&n) || n.fract() > 0. { return Err("blend: a whole number from 1 to 8".into()); } self.blend = n as usize; } "samples" => self.samples = samples(num(rest)?)?, "shutter" => self.shutter = shutter(num(rest)?)?,
            "take" => { crate::guard::drive(rest)?; self.take = rest.into(); } "style" => self.style = rest.into(), "against" => self.against = if rest.is_empty() || rest == "off" { None } else { Some(rest.into()) }, "split" => self.split = rest.into(), "labels" => self.labels = yes(rest), "sound" => self.sound = yes(rest), "hud" => self.hud = yes(rest), "movies" => self.movies = yes(rest), "apart" => self.apart = yes(rest),
            "music" => { let (f, k) = rest.rsplit_once(' ').and_then(|(f, k)| Some((f, k.parse::<f64>().ok()?))).unwrap_or((rest, 1.)); self.music = if f.is_empty() { None } else { crate::guard::here(f)?; Some((f.into(), k)) }; }
            "shot" => {
                let of = |n: &str| rest.split_whitespace().find_map(|w| w.split_once('=').filter(|w| w.0 == n).map(|w| w.1)); let name = of("cam").unwrap_or("chase"); let mut s = Shot::new(0., 4., name); if cam(name).is_none() { return Err(format!("no camera {name}; there are {}", CAMS.map(|c| c.0).join(", "))); }
                for w in rest.split_whitespace() { let (k, v) = w.split_once('=').ok_or_else(|| format!("{w}: name=value"))?; let c = &mut s.cam; match k { "cam" => {} "take" => { crate::guard::drive(v)?; s.take = Some(v.into()); } "on" => s.on = Some(v.into()), "from" => s.from = num(v)?, "to" => s.to = num(v)?, "speed" => { s.speed = nums(v)?; if s.speed.iter().any(|x| !(0.05..=8.).contains(x)) { return Err("speed: 0.05 to 8".into()); } } "angle" => c.angle = nums(v)?, "far" => c.far = nums(v)?, "high" => c.high = nums(v)?, "fov" => { c.fov = nums(v)?; if c.fov.iter().any(|x| !(0. ..=120.).contains(x)) { return Err("fov: 0 to 120".into()); } }
                    "aim" => { let a = nums(v)?; c.aim = [a[0], a.get(1).copied().unwrap_or(0.)]; } "loose" => c.loose = yes(v), "shake" => c.shake = num(v)?.clamp(0., 5.), "follow" => c.follow = yes(v),
                    "lens" => { let l = nums(v)?; if l.iter().any(|x| !(7. ..=600.).contains(x)) { return Err("lens: 7 to 600 mm".into()); } c.fov = l.into_iter().map(lens).collect(); } "stop" => { c.stop = if v == "0" { vec![] } else { nums(v)? }; if c.stop.iter().any(|x| !(0.5..=32.).contains(x)) { return Err("stop: 0.5 to 32, or 0 for everything sharp".into()); } } "focus" => { c.focus = v.split(',').map(|x| if x == "car" { Ok(CAR) } else { num(x).and_then(|x| if (0.2..=5000.).contains(&x) { Ok(x) } else { Err("focus: car, or 0.2 to 5000 metres".into()) }) }).collect::<Result<_, String>>()?; }
                    "roll" => c.roll = nums(v)?, "slide" => { c.slide = nums(v)?; if c.slide.iter().any(|x| x.abs() > 60.) { return Err("slide: -60 to 60 metres".into()); } } "hand" => c.hand = num(v)?.clamp(0., 5.), "hold" => c.hold = yes(v), "ease" => c.ease = yes(v), _ => return Err(format!("a shot has no {k}")) } }
                if s.to <= s.from + 0.05 { return Err("a shot must end after it begins".into()); } self.shots.push(s);
            }
            "drive" => self.drives.push(Recipe::read(rest)?), "actor" => self.cast.push(Actor::read(rest)?), "cue" => { self.cues.push(Cue::read(rest)?); self.cues.sort_by(|a, b| a.t.total_cmp(&b.t)); }
            "change" => { let mut w = rest.split_whitespace(); let at = num(w.next().unwrap_or(""))?; let how = w.next().unwrap_or(""); let how = HOWS.iter().find(|h| h.0 == how).ok_or("change: second, then cut, fade or wipe, then how long")?.2; let long = num(w.next().unwrap_or(""))?.max(0.); let text = w.collect::<Vec<_>>().join(" "); if text.is_empty() || text.split(' ').any(|w| !w.contains('=')) { return Err("change: at the end what changes, for example hour=night weather=rain".into()); } self.changes.push(Change { at, how, long, text }); self.changes.sort_by(|a, b| a.at.total_cmp(&b.at)); }
            "key" => { let n = rest.split_whitespace().map(num).collect::<Result<Vec<f64>, _>>()?; let [t, x, y, z, yaw, pitch, fov] = n[..] else { return Err("key: t x y z yaw pitch fov".into()) }; let s = self.shots.last_mut().ok_or("a key belongs under its shot")?; s.keys.push(Key { t, at: [x, y, z], yaw, pitch, fov: fov.clamp(3., 120.) }); s.keys.sort_by(|a, b| a.t.total_cmp(&b.t)); }
            _ => return Err(format!("{what} is not known")),
        } Ok(())
    }
    /// Everything that has to be drawn, one after another; left: for the left one of two compared styles, which only follows the hour, the weather and the mood
    pub fn layers(&self, left: bool) -> Vec<Layer> {
        let of = |t: &str| { let mut s = Style::new(); s.read(t); s }; let fit = |s: Style| Style { twice: false, scale: if s.rich { s.scale.max(1.) } else { s.scale }, ..s }; let mut now = of(if left { self.against.as_deref().unwrap_or("look=original") } else { &self.style }); let mut all = vec![Layer { from: 0., to: f64::MAX, how: How::Cut, long: 0., left, style: fit(now), suns: vec![] }];
        for c in &self.changes {
            let text: String = c.text.split(' ').filter(|w| !left || ["hour=", "weather=", "rain=", "storm=", "snow=", "mood="].iter().any(|k| w.starts_with(k))).collect::<Vec<_>>().join(" "); let was = now; now.read(&text); if now == was { continue; } let last = all.last_mut().unwrap();
            if was.rich && c.how == How::Fade && c.long > 0. && now.hour != was.hour && (Style { hour: was.hour, ..now }) == was { last.suns.push([c.at, c.at + c.long, was.hour as f64, now.hour as f64]); continue; }
            let long = if c.how == How::Cut { 0. } else { c.long }; last.to = c.at + long; all.push(Layer { from: c.at, to: f64::MAX, how: c.how, long, left, style: fit(now), suns: vec![] });
        } all
    }
    /// The settings at a second of the film, without the way from one to the other
    pub fn look(&self, s: f64) -> (Style, Option<f64>) { let l = self.layers(false); l.iter().rev().find(|l| l.on(s)).unwrap_or(&l[0]).look(s) }
    /// Does any shot need the blur of a lens
    pub fn glass(&self) -> bool { self.shots.iter().any(|s| !s.cam.stop.is_empty()) }
    pub fn long(&self) -> f64 { self.shots.iter().map(|s| s.long()).sum() }
    /// The points of the line between the styles
    pub fn keys(&self) -> Result<Vec<[f64; 3]>, String> { let long = self.long(); if let Some(k) = split(&self.split, long) { return Ok(k); } let mut k = self.split.split_whitespace().map(|w| { let n: Vec<f64> = w.split(':').filter_map(|x| x.parse().ok()).collect(); if n.len() >= 2 && n.len() == w.split(':').count() { Ok([n[0], n[1], n.get(2).copied().unwrap_or(18.)]) } else { Err(format!("split: {w} is neither second:part:tilt nor one of {}", SPLITS.map(|s| s.0).join(", "))) } }).collect::<Result<Vec<_>, _>>()?; if k.is_empty() { return Err("split: nothing given".into()); } k.sort_by(|a, b| a[0].total_cmp(&b[0])); Ok(k) }
    /// A second of the film -> number of the shot, how much of it is over (0-1)
    pub fn at(&self, s: f64) -> (usize, f64) { let mut s = s.max(0.); let n = self.shots.len(); for (i, q) in self.shots.iter().enumerate() { let long = q.long(); if s < long - 1e-9 || i + 1 == n { return (i, q.part(s)); } s -= long; } (0, 0.) }
    /// When a shot begins
    pub fn begin(&self, i: usize) -> f64 { self.shots.iter().take(i).map(|s| s.long()).sum() }

    /// Cuts a film of about so many seconds from the best moments of a take, in the order of time
    pub fn direct(name: &str, take: &Take, seconds: f64, f: Film) -> Film {
        let (a, b) = (take.begin(), take.end()); let many = ((seconds / 3.2).round() as usize).clamp(1, 24); let mut good = take.good(); good.sort_by(|p, q| q.much.total_cmp(&p.much)); let mut picked: Vec<Good> = vec![]; const APART: f64 = 2.6; let mid = |g: &Good| (g.from + g.to) / 2.;
        for g in good { if picked.len() < many && picked.iter().all(|p| (mid(p) - mid(&g)).abs() > APART) { picked.push(g); } }
        for i in 0..64 { if picked.len() >= many { break; } let t = a + (b - a) * ((i as f64 + 1.) * 0.618034).fract(); let v = len(take.at(t).0.vel); if (v > 4. || i > 32) && picked.iter().all(|p| (mid(p) - t).abs() > APART) { picked.push(Good { from: t, to: t, what: What::Fast, much: 0.1 }); } } // nothing special: something on the way
        picked.sort_by(|p, q| p.from.total_cmp(&q.from)); let mut used: Vec<&str> = vec![]; let mut shots: Vec<Shot> = vec![]; let n = picked.len(); let each = seconds / n.max(1) as f64;
        for (i, g) in picked.iter().enumerate() {
            let own: &[&str] = match g.what { What::Hit => &["stand", "nose", "side", "orbit"], What::Jump => &["side", "stand", "nose"], What::Drift => &["stand", "wheel", "nose", "side", "top"], What::Near => &["wheel", "bonnet", "front", "chase"], What::Fast => &["front", "wheel", "tele", "drone", "side", "quarter", "chase"] };
            let name = if i == 0 && n > 2 && g.much < 0.9 { "dive" } else if i + 1 == n && n > 2 && g.much < 0.9 { "crane" } else { own.iter().min_by_key(|c| (used.iter().filter(|u| u == c).count() * 4 + (used.last() == Some(c)) as usize * 2, own.iter().position(|x| x == *c))).unwrap() }; used.push(name);
            let slow = matches!(g.what, What::Hit | What::Jump) && g.much > 0.5; let long = if slow { each * 0.62 } else { each }; let before = if g.what == What::Hit { 0.42 } else { 0.5 }; let from = (mid(g) - long * before).clamp(a, (b - long).max(a)); let to = (from + long).min(b); let from = shots.last().map_or(from, |s: &Shot| from.max(s.to)); if to - from < 0.7 { continue; }
            let mut s = Shot::new(from, to, name); if slow { s.speed = vec![1., 0.3, 0.45, 1.]; } if i % 2 == 1 && matches!(name, "side" | "wheel" | "nose" | "quarter") { for a in &mut s.cam.angle { *a = -*a; } } shots.push(s);
        } if shots.is_empty() { shots.push(Shot::new(a, b, "orbit")); } Film { take: name.into(), shots, ..f }
    }
}

impl Style { #[cfg(test)] fn after(mut self, t: &str) -> Style { self.read(t); self } }
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn the_picture_changes() {
        let mut f = Film::read("against look=original\nstyle look=modern2 hour=day\nchange 2 fade 4 hour=night\nchange 8 fade 1 weather=snow\nchange 10 wipe 2 dlss5power=4\nchange 12 cut 0 weather=rain\nshot to=15").unwrap(); let l = f.layers(false); assert_eq!(l.len(), 4); assert_eq!((l[0].to, l[1].from, l[1].to, l[2].from), (9., 8., 12., 10.)); assert_eq!((f.look(0.).1, f.look(4.).1, f.look(7.).1), (Some(0.), Some(2.), Some(4.)));
        assert!(l[1].look(9.).0.snow && l[1].look(9.).0.night() && l[3].look(13.).0.rain && !l[3].look(13.).0.snow); assert!((l[1].before(8.) - 1.).abs() < 1e-9 && l[1].before(8.5) == 0.5 && l[1].before(9.) == 0.); let o = f.layers(true); assert_eq!(o.len(), 4, "the older look has no moving sun, and nothing else than hour and weather changes in it"); assert!(o[1].look(5.).0.night() && !o[1].look(5.).0.rich); assert_eq!(Film::read(&f.text()).unwrap().text(), f.text());
        f.changes.clear(); assert_eq!(f.layers(false).len(), 1); let a = Style::new(); let b = Style { snow: true, hour: 3, nr: true, ..Style::original() }; assert!(a.after(&a.towards(b)) == b && b.after(&b.towards(a)) == a && a.towards(a).is_empty());
        let one = f.layers(false)[0].clone(); let l = Layer { from: 1., how: How::Fade, long: 2., ..one }; let (a, mut b) = (vec![200u8; 4 * 64], vec![100u8; 4 * 64]); cover(&a, &mut b, 8, 8, &l, 2.); assert!(b.iter().all(|x| *x == 150));
    } use crate::take::tests::drive;
    #[test] fn text_comes_back() {
        let mut f = Film::direct("a", &drive(20.), 15., Film { against: Some("look=original".into()), split: "0:1:18 2:0.5:-10".into(), music: Some(("C:/my music/a b.mp3".into(), 0.5)), ..Film::default() }); f.shots[0].dress("free"); f.shots[0].keys = vec![Key { t: 1., at: [1.5, 2., -3.], yaw: 0.5, pitch: -0.1, fov: 40. }]; f.shots[1].cam.angle = vec![10., 20., 15.5]; let g = Film::read(&f.text()).unwrap(); assert_eq!(f.text(), g.text()); assert_eq!(g.keys().unwrap()[1], [2., 0.5, -10.]);
        for (bad, line) in [("shot from=2 to=1", "line 1"), ("size 3x3", "line 1"), ("fps 60\nshot cam=nowhere", "line 2"), ("key 1 2 3", "line 1"), ("shot from=1 to=2 speed=0", "line 1"), ("shot to=nan", "line 1"), ("", "no shot")] { let e = Film::read(bad).unwrap_err(); assert!(e.contains(line), "{bad}: {e}"); } assert!(Film::read("against look=original\nsplit sideways\nshot to=2").is_err());
    }
    #[test] fn actors_come_back() {
        let t = "take a\ndrive a place=3 seconds=9\ndrive b after=a\nactor blue take=b late=1\nactor ann person=2 at=1,2,90\ncue 5 ann face 10\ncue 1 blue open left 1\nshot from=1 to=3 cam=side on=blue"; let f = Film::read(t).unwrap(); assert_eq!((f.cast.len(), f.cues[0].t, f.shots[0].on.as_deref()), (2, 1., Some("blue"))); assert_eq!(Film::read(&f.text()).unwrap(), f);
        for bad in ["shot to=2 on=blue", "actor a take=b\ncue 1 c horn\nshot to=2", "actor a take=b\nshot to=2 on=a take=c", "drive b after=a\ndrive a\nshot to=2"] { assert!(Film::read(bad).is_err(), "{bad}"); }
    }
    #[test] fn slow_motion_takes_longer() { let mut s = Shot::new(10., 14., "side"); assert!((s.long() - 4.).abs() < 1e-9); s.speed = vec![0.5]; assert!((s.long() - 8.).abs() < 1e-9 && (s.part(4.) - 0.5).abs() < 1e-9 && (s.when(12.) - 4.).abs() < 1e-9); s.speed = vec![1., 0.25, 1.]; let l = s.long(); assert!(l > 6. && l < 12.); let mut was = -1.; for i in 0..=100 { let p = s.part(l * i as f64 / 100.); assert!(p > was); was = p; assert!((s.when(s.time(p)) - l * i as f64 / 100.).abs() < 1e-6); } }
    #[test] fn finds_the_shot() { let mut f = Film::default(); f.shots = vec![Shot::new(0., 2., "side"), Shot::new(5., 6., "orbit")]; assert_eq!((f.at(0.), f.at(2.5), f.at(99.)), ((0, 0.), (1, 0.5), (1, 1.))); assert_eq!(f.begin(1), 2.); }
    #[test] fn directs() { let t = drive(20.); for s in [5., 15., 40.] { let f = Film::direct("a", &t, s, Film::default()); assert!(f.shots.windows(2).all(|w| w[1].from >= w[0].to - 1e-9)); assert!(f.shots.iter().all(|q| q.from >= 0. && q.to <= t.end() + 1e-9)); assert!(f.long() > s * 0.45 && f.long() < s * 1.8, "{s}: {}", f.long()); } let f = Film::direct("a", &t, 15., Film::default()); assert!(f.shots.iter().any(|s| s.speed.len() > 1 && s.from < 8. && s.to > 8.), "the crash is slow"); }
    /// "/" with the left picture on the left: at the top the line lies further right than at the bottom
    #[test] fn slants_like_a_slash() {
        let (w, h) = (160, 90); let left = vec![200u8; w * h * 4]; let run = |place| { let mut r = vec![20u8; w * h * 4]; join(&left, &mut r, w, h, place); r }; let edge = |r: &[u8], y: usize| (0..w).filter(|x| r[(y * w + x) * 4] > 150).count();
        let r = run([0.5, 18.]); assert!(edge(&r, 2) > edge(&r, 45) + 8 && edge(&r, 45) > edge(&r, 87) + 8, "{} {} {}", edge(&r, 2), edge(&r, 45), edge(&r, 87)); assert!((edge(&r, 45) as i32 - 80).abs() < 4); let r = run([0.5, 0.]); assert_eq!(edge(&r, 2), edge(&r, 87));
        for tilt in [0., 18., 90., 200., 315.] { assert!(run([0., tilt]).chunks_exact(4).all(|p| p[0] <= 20), "nothing of the left one at {tilt}"); assert!(run([1., tilt]).chunks_exact(4).all(|p| p[0] > 120), "only the left one at {tilt}"); }
        let r = run([0.5, 180.]); assert!(r[4 * (45 * w + 10)] < 30 && r[4 * (45 * w + 150)] > 150); // turned round: the sides change places
    }
    #[test] fn line_goes_from_point_to_point() { let k = split("sweep", 10.).unwrap(); assert_eq!((line(&k, 0.)[0], line(&k, 5.)[0], line(&k, 10.)[0]), (1., 0.5, 0.)); for (n, _) in SPLITS { let k = split(n, 4.).unwrap(); for i in 0..=40 { let p = line(&k, i as f64 / 10.); assert!((0. ..=1.).contains(&p[0])); } } }
    #[test] fn cameras_stay_near_and_out_of_walls() {
        let t = drive(12.); for c in CAMS.iter().filter(|c| matches!(c.2, Kind::Around | Kind::Stand | Kind::Mount)) { let s = Shot::new(2., 6., c.0); let post = s.post(&t, false, &|_| Some(0.9), &|_, _, f| f); for asp in [16. / 9., 9. / 16.] { let mut was: Option<V3> = None; for i in 0..=120 { let (eye, at, fov) = s.eye(&t, i as f64 / 120., i as f64 / 30., asp, Some(post), &|_, _, f| f); let d = len(sub(eye, t.pos(s.time(i as f64 / 120.)))); assert!(fov > 4. && fov < 100. && d > 1.5 && d < 90., "{} {fov} {d}", c.0); assert!(len(sub(at, eye)) > 0.5); if let Some(w) = was { assert!(len(sub(eye, w)) < 1.6, "{} jumps by {}", c.0, len(sub(eye, w))); } was = Some(eye); } } }
        let s = Shot::new(2., 6., "side"); let (eye, ..) = s.eye(&t, 0.5, 0., 1.8, None, &|_, _, _| 2.); assert!(len(sub(eye, t.pos(4.))) < 2.7);
    }
    #[test] fn own_points() { let mut s = Shot::new(0., 4., "free"); let k = |t: f64, x: f64, yaw: f64| Key { t, at: [x, 0., 0.], yaw, pitch: 0., fov: 40. }; s.keys = vec![k(0., 0., 3.), k(2., 10., -3.), k(4., 20., -2.9)]; assert_eq!((s.rail(0.).0[0], s.rail(2.).0[0], s.rail(9.).0[0]), (0., 10., 20.)); assert!((s.rail(1.).1 - 3.14).abs() < 0.2, "the short way round: {}", s.rail(1.).1); }
    #[test] fn a_film_camera() {
        assert!((lens(50.) - 26.99).abs() < 0.01 && (mm(lens(85.)) - 85.).abs() < 1e-9); let t = drive(12.); let read = |x: &str| Film::read(&format!("shot from=2 to=6 {x}")).unwrap().shots.remove(0); let asp = 16. / 9.; let open = |_: V3, _: V3, f: f64| f; let see = |s: &Shot, at: f64| s.eye(&t, at, at * 4., asp, None, &open);
        // the car keeps its size in a dolly zoom, and does not without it
        for (x, same) in [("hold=1", true), ("", false)] { let s = read(&format!("cam=side angle=180 far=4,14 high=0.5 fov=60 shake=0 aim=0,0 {x}")); let size = |at: f64| { let (e, _, fov) = see(&s, at); 1. / (len(sub(t.pos(s.time(at)), e)) - 2.2) / (fov * RAD / 2.).tan() }; let k = size(0.) / size(1.); assert_eq!((k - 1.).abs() < 0.03, same, "{x} {k}"); }
        // the circle of blur: 85 mm at f/1.4, sharp at 6 m, a light far away: 0.88 mm wide on the film
        let s = read("cam=side lens=85 stop=1.4 focus=6"); let (e, l, fov) = see(&s, 0.5); let o = s.optics(&t, 0.5, e, l, fov); assert!((o.sharp - 6.).abs() < 1e-9 && (o.wide * 2. * 24. - 0.8724).abs() < 0.002, "{o:?}"); let two = read("cam=side lens=85 stop=2.8 focus=6").optics(&t, 0.5, e, l, fov); assert!((o.wide / two.wide - 2.).abs() < 1e-6); assert_eq!(read("cam=side").optics(&t, 0.5, e, l, fov).wide, 0.);
        // the focus rests at the car, then goes to 40 m without passing by it
        let s = read("cam=side stop=2 focus=car,40"); let at = |k: f64| { let (e, l, f) = see(&s, k); s.optics(&t, k, e, l, f).sharp }; let near = at(0.); assert!(near > 2. && near < 6., "{near}"); let mut was = near - 0.7; for i in 0..=50 { let x = at(i as f64 / 50.); assert!(x > was - 0.7 && x < 40.01); was = x; } assert!((was - 40.).abs() < 1e-6);
        // rails: as far as is free, and starting gently
        let eye = [t.pos(4.)[0] + 5., 1.5, t.pos(4.)[2]]; let s = read("cam=rail slide=-3,3"); let go = |at: f64, c: &dyn Fn(V3, V3, f64) -> f64| s.eye(&t, at, 0., asp, Some(eye), c).0; assert!((len(sub(go(1., &open), go(0., &open))) - 6.).abs() < 1e-6); assert!(len(sub(go(0.05, &open), go(0., &open))) < 0.1); assert!((len(sub(go(1., &|_, _, _| 2.), eye)) - 1.5).abs() < 1e-6);
        let s = read("cam=lift high=1,5"); let up = |at: f64| s.eye(&t, at, 0., asp, Some(eye), &open).0[1]; assert!((up(1.) - up(0.) - 4.).abs() < 1e-6);
        // fixed to the car: always the same place on it
        let s = read("cam=door"); let on = |at: f64| { let (e, ..) = see(&s, at); let tt = s.time(at); let d = sub(e, t.pos(tt)); axes(&t, tt).map(|a| dot(d, a)) }; let (a, b) = (on(0.1), on(0.9)); assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-6) && a[2] < 0. && a[0].abs() > 1.5, "{a:?} {b:?}");
        // a hand moves the picture, but not far, and is the same every time
        let (a, b) = (read("cam=side shake=0"), read("cam=side shake=0 hand=1")); let mut most = 0f64; for i in 0..=80 { let k = i as f64 / 80.; let ((e, l, f), (e2, l2, _)) = (see(&a, k), see(&b, k)); assert!(len(sub(e, e2)) < 0.08); most = most.max(dot(norm(sub(l, e)), norm(sub(l2, e2))).min(1.).acos() / (f * RAD)); } assert!(most > 0.005 && most < 0.25, "{most}"); assert_eq!(see(&b, 0.3), see(&b, 0.3));
        let all = "cam=side stop=2,4 focus=car,12,car roll=0,-8 slide=1 hand=0.5 hold=1 ease=1"; let f = Film::read(&format!("shot to=3 {all}")).unwrap(); assert_eq!(Film::read(&f.text()).unwrap(), f); let f = Film::read("shot to=3 cam=rail slide=0 ease=0").unwrap(); assert_eq!(Film::read(&f.text()).unwrap(), f);
        for bad in ["stop=0.1", "focus=house", "lens=2", "slide=99", "focus=0"] { assert!(Film::read(&format!("shot to=2 {bad}")).is_err(), "{bad}"); }
    }
}
