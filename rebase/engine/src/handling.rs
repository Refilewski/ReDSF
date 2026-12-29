//! How a car of another game drives here. The importer writes what the car is like for real beside it (`cars/x.specs`: weight, engine, gears); this turns it into the numbers of Driver: San Francisco.
//! The way is that of driversf-forza (MIT, (c) 2026 xob0t; build/handling_dsf.py and research/handling.md), written anew: everything stays as in the nearest car of the game, only what the real numbers ask for is changed.
//! Nothing of the game is kept here: the nearest car comes from the player's own copy every time. The constants are fits of that project over the 45 cars that both games have.
use crate::pack::Res;
use std::{f64::consts::PI, path::Path};

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Pull { Front, Rear, All }
impl Pull { /// 371: how much of the drive goes to the front
    pub fn of(p: &[f64]) -> Pull { if p[371] > 0.95 { Pull::Front } else if p[371] < 0.05 { Pull::Rear } else { Pull::All } } }
/// See `specs.rs` of uni-ReDSF, which writes them. What is not known stays as in the car it is based on
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Specs { pub mass: f64, pub front: Option<f64>, pub height: Option<f64>, pub box_: Option<[f64; 3]>, pub pull: Option<Pull>, pub radius: Option<f64>, pub curve: Vec<(f64, f64)>, pub redline: Option<f64>, pub gears: Vec<f64>, pub last: Option<f64>, pub reverse: Option<f64>, pub shift: Option<f64>, pub top: Option<f64>, pub lock: Option<f64>, pub to_60: Option<f64>, pub to_100: Option<f64> }

impl Specs {
    pub fn read(t: &str) -> Res<Specs> {
        let mut s = Specs::default();
        for (n, l) in t.trim_start_matches('\u{feff}').lines().enumerate() {
            let l = l.split('#').next().unwrap_or("").trim(); if l.is_empty() { continue; } let bad = || format!("line {}: {l}: not understood", n + 1);
            let (k, v) = l.split_once('=').map(|(k, v)| (k.trim(), v.trim())).ok_or_else(bad)?;
            let within = |lo: f64, hi: f64| v.parse::<f64>().ok().filter(|x| (lo..=hi).contains(x)).ok_or_else(|| format!("line {}: {k} has to be a number from {lo} to {hi}", n + 1)); let many = || v.split_whitespace().map(|x| x.parse::<f64>().ok().filter(|x| (0.1..=30.).contains(x))).collect::<Option<Vec<_>>>().ok_or_else(bad);
            match k {
                "mass" => s.mass = within(150., 30_000.)?, "front" => s.front = Some(within(0.2, 0.8)?), "height" => s.height = Some(within(0.1, 2.)?), "radius" => s.radius = Some(within(0.1, 1.)?), "redline" => s.redline = Some(within(1000., 25_000.)?), "last" => s.last = Some(within(0.3, 20.)?), "reverse" => s.reverse = Some(within(0.3, 20.)?), "shift" => s.shift = Some(within(0.01, 3.)?), "top" => s.top = Some(within(30., 600.)?), "lock" => s.lock = Some(within(10., 75.)?), "to_60" => s.to_60 = Some(within(0.5, 60.)?), "to_100" => s.to_100 = Some(within(1., 200.)?), "front_share" => { within(0., 1.)?; } // the game's four-wheel drives share as they do
                "drive" => s.pull = Some(match v { "front" => Pull::Front, "rear" => Pull::Rear, "all" => Pull::All, _ => return Err(bad()) }), "box" => s.box_ = Some(many()?.try_into().map_err(|_| bad())?), "gears" => { s.gears = many()?; if !(1..=12).contains(&s.gears.len()) { return Err(bad()); } }
                "torque" => { s.curve = v.split_whitespace().map(|q| { let (a, b) = q.split_once(':')?; Some((a.parse().ok().filter(|x| (0. ..=25_000.).contains(x))?, b.parse().ok().filter(|x| (0. ..=20_000.).contains(x))?)) }).collect::<Option<_>>().ok_or_else(bad)?; }
                _ => return Err(bad()),
            }
        }
        if s.mass == 0. { Err("no line with the mass".into()) } else { Ok(s) }
    }
    /// The one that lies beside a car. None: there is none
    pub fn beside(car: &Path) -> Option<Res<Specs>> { let f = car.with_extension("specs"); f.is_file().then(|| std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|t| Specs::read(&t)).map_err(|e| format!("{}: {e}", f.file_name().unwrap_or_default().to_string_lossy()))) }
    /// The most torque in Nm and the most power in kW, up to the red line
    fn peaks(&self) -> Option<(f64, f64)> { let red = self.redline.unwrap_or(f64::MAX); let l = || self.curve.iter().filter(|q| q.0 <= red); let (t, p) = (l().map(|q| q.1).fold(0., f64::max), l().map(|q| q.0 * q.1 * PI / 30_000.).fold(0., f64::max)); (t > 0. && p > 0.).then_some((t, p)) }
    /// 18: how strong the engine is in the game
    fn power(&self) -> Option<f64> { self.peaks().map(|(t, p)| (3.2354 + 0.1211 * t.ln() + 0.4497 * p.ln()).exp()) }
    /// The world's speed at which the game's speedometer shows the real top speed. m/s
    fn limit(&self) -> Option<f64> { self.top.map(|t| world(t / 3.6)) }
}

/// What the speedometer shows at a speed, m/s (0x8994F0): above 22 m/s more and more, at most 1.3 times as much
pub fn shown(v: f64) -> f64 { if v <= 22. { v } else { v * (1. + ((v - 22.) * 0.00995).powf(1.7)).min(1.3) } }
/// The other way round
fn world(v: f64) -> f64 { let (mut lo, mut hi) = (0., v); for _ in 0..60 { let mid = (lo + hi) / 2.; if shown(mid) < v { lo = mid; } else { hi = mid; } } (lo + hi) / 2. }

/// A car of the game: its number and its numbers. Only those with four wheels and an engine
pub type Fleet = [(u32, Vec<f64>)];
/// The car of the game that is nearest: the same wheels driven if there is one, then weight, engine, speed
pub fn nearest(s: &Specs, fleet: &Fleet) -> Option<u32> {
    let far = |p: &[f64]| { let d = |a: Option<f64>, b: f64, k: f64| a.map_or(0., |a| ((a / b).ln() * k).powi(2)); d(Some(s.mass), p[0], 2.) + d(s.power(), p[18], 2.) + d(s.limit(), p[160] * 0.447, 1.) + if s.pull.is_some_and(|d| d != Pull::of(p)) { 100. } else { 0. } };
    fleet.iter().filter(|c| [0, 18, 160].iter().all(|&i| c.1[i] > 0.)).map(|c| (far(&c.1), c.0)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1)
}
/// Which numbers belong to the way a car is driven; they come together from one car
const TRAIN: [usize; 18] = [371, 497, 517, 519, 520, 521, 525, 526, 529, 530, 531, 24, 166, 239, 365, 393, 355, 358];

/// p: the numbers of the car it is based on, changed here. base: distance between the axles, mid: the middle between them, hub: height of the hubs, all in the game's axes
pub fn make(s: &Specs, p: &mut [f64], fleet: &Fleet, base: f64, mid: f64, hub: f64) {
    let was = p.to_vec(); let heavier = s.mass / was[0]; if !heavier.is_finite() || p.len() < 700 { return; }
    // springs, dampers, grip and air: a heavier car needs as much more, then it lies, turns and coasts as before. driversf-forza fits 13, 366, 367 and 369 to the fleet instead; measured over 28 cars (2026-12-29) that was no nearer to the game than this
    p[0] = s.mass; for i in [1, 2, 13, 367, 368, 369, 509] { p[i] = was[i] * heavier; }
    if let Some([w, h, l]) = s.box_ { for (i, k, b) in [(15, 2.30, h * h + l * l), (16, 2.36, w * w + l * l), (17, 2.70, w * w + h * h)] { p[i] = k * s.mass * b / 12.; } } else { for i in [15, 16, 17] { p[i] = was[i] * heavier; } }
    let pull = s.pull.unwrap_or(Pull::of(&was));
    if pull != Pull::of(&was) { if let Some(d) = nearest(s, fleet).and_then(|n| fleet.iter().find(|c| c.0 == n)).filter(|c| Pull::of(&c.1) == pull) { for i in TRAIN { p[i] = d.1[i]; } for i in [355, 358] { p[i] *= was[18] / d.1[18]; } } else { p[371] = match pull { Pull::Front => 1., Pull::Rear => 0., Pull::All => 0.3 }; } }
    if let Some(power) = s.power() {
        p[18] = power; let mut l: Vec<f64> = fleet.iter().filter(|c| c.1[18] > 0. && c.1[355] > 0.).map(|c| c.1[355] / c.1[18]).collect(); l.sort_by(f64::total_cmp); p[355] = l.get(l.len() / 2).map_or(p[355] * power / was[18], |m| m * power); p[358] *= power / was[18];
    }
    if let Some(r) = s.redline { p[42] = r; } if let Some(t) = s.shift { p[516] = t; } if let Some(l) = s.lock { p[298] = l; } if let Some(v) = s.limit() { p[160] = v * 2.23694; } if let Some(r) = s.radius { p[360] = r; } p[392] = base;
    if let Some(f) = s.front { let f = f.clamp(0.42, 0.58); p[32] = mid + (f - 0.5) * base; p[345] = 0.9448 - 0.8298 * f; p[505] = 3.035 - 3.812 * f; } else { p[32] += mid - was[32].clamp(mid - base, mid + base); p[32] = p[32].clamp(mid - 0.1 * base, mid + 0.1 * base); }
    if let (Some(h), Some(r)) = (s.height, s.radius) { p[30] = hub + h - r + 0.052; if was[599] != 0. { p[599] = p[30]; } }
    // the game has room for six gears: of more the first five and the last. Each runs as far as the speedometer would show the real speed at the red line
    if let (false, Some(last)) = (s.gears.is_empty(), s.last) {
        let (red, r) = (p[42], p[360]); let near = s.gears.iter().copied().min_by(|a, b| (a - 1.).abs().total_cmp(&(b - 1.).abs())).unwrap(); let one = |g: f64| { let v = red * PI / 30. * r / (g * last); near / g * world(v) / v };
        let l: Vec<f64> = if s.gears.len() > 6 { s.gears[..5].iter().chain(s.gears.last()).copied().collect() } else { s.gears.clone() }; for (i, g) in l.iter().enumerate() { p[276 + i] = one(*g); } p[282] = l.len() as f64; p[361] = 1. / (last * near); p[275] = -one(s.reverse.unwrap_or(s.gears[0]));
    }
}

#[cfg(test)] mod tests {
    use super::*;
    const CAR: &str = "# made by hand\nmass = 1500 # kg\nfront = 0.53\nheight = 0.49\nradius = 0.33\nredline = 7000\nlast = 3.7\nreverse = 3.4\nshift = 0.2\ntop = 250\nlock = 40\ndrive = rear\nbox = 1.8 1.1 4.3\ngears = 3.8 2.3 1.6 1.2 1 0.8 0.7\ntorque = 1000:200 4000:350 7000:300\n";
    /// Cars that are not of the game, but go by a rule
    fn fleet() -> Vec<(u32, Vec<f64>)> { (0..20).map(|i| { let mut p = vec![0.; 700]; let (m, t) = (900. + 90. * i as f64, 300. + 23. * ((i * 7) % 20) as f64); for (k, v) in [(0, m), (1, m * 50.), (2, m * 4.), (13, 2. * m.powf(0.3)), (18, t), (160, 110. + i as f64), (366, m.powf(0.9)), (367, 3. * m), (368, 0.65 * m), (369, m), (371, [0., 1., 0.3][i % 3]), (509, 0.4), (355, t / 100.), (358, t / 50.), (42, 6000.), (360, 0.3), (32, 0.1), (298, 35.), (345, 0.5), (505, 1.)] { p[k] = v; } (i as u32, p) }).collect() }
    #[test] fn reads_what_the_importer_writes() {
        let s = Specs::read(CAR).unwrap(); assert_eq!((s.mass, s.pull, s.gears.len(), s.curve[1]), (1500., Some(Pull::Rear), 7, (4000., 350.)));
        for bad in ["mass = 5", "mass = x", "mass", "front = 2\nmass = 1000", "wings = 2", "drive = left", "torque = 1000", "box = 1 2", "gears = ", "front = 0.5", "mass = NaN", ""] { assert!(Specs::read(bad).is_err(), "{bad}"); }
    }
    #[test] fn the_speedometer_there_and_back() { for v in [5., 22., 30., 50., 71., 90., 120.] { assert!((shown(world(v)) - v).abs() < 1e-6, "{v}"); } }
    #[test] fn a_car_of_another_game() {
        let (f, s) = (fleet(), Specs::read(CAR).unwrap()); let n = nearest(&s, &f).unwrap(); let base = &f[n as usize].1; assert_eq!(Pull::of(base), Pull::Rear); let mut p = base.clone(); make(&s, &mut p, &f, 2.6, 0.05, 0.3);
        assert!(p.iter().all(|x| x.is_finite())); assert_eq!((p[0], p[42], p[298], p[282], p[516], p[392]), (1500., 7000., 40., 6., 0.2, 2.6)); assert!((p[1] / p[0] - 50.).abs() < 1e-9 && (p[368] / p[0] - 0.65).abs() < 1e-9); // rides as before
        assert_eq!(p[366], base[366]); assert!((p[32] - (0.05 + 0.03 * 2.6)).abs() < 1e-9 && (p[30] - (0.3 + 0.49 - 0.33 + 0.052)).abs() < 1e-9);
        // at the red line the speedometer shows in every gear what the real car does there
        for (i, g) in [3.8, 2.3, 1.6, 1.2, 1., 0.7].into_iter().enumerate() { let v = p[276 + i] * p[361] * p[360] * p[42] * PI / 30.; let real = 7000. * PI / 30. * 0.33 / (g * 3.7); assert!((shown(v) - real).abs() < 1e-6, "gear {i}: {} {real}", shown(v)); } assert!(p[275] < 0.);
        // with another car under it the driven wheels are still the right ones
        let mut p = f[1].1.clone(); make(&s, &mut p, &f, 2.6, 0., 0.3); assert_eq!(p[371], 0.); // only the weight known: nothing else moves away
        let mut p = base.clone(); make(&Specs { mass: base[0], ..Default::default() }, &mut p, &f, 2.6, 0.1, 0.3); for i in [1, 15, 18, 42, 160, 282, 361, 368, 371] { assert_eq!(p[i], base[i], "p{i}"); }
    }
}
