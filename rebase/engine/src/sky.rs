//! Sun, sky and light of the modern look for a chosen hour: light scattered in the air, worked out once on the processor (a few ms) and kept in one small picture.
//! The numbers of the air and the way of adding light scattered many times: S. Hillaire, "A Scalable and Production Ready Sky and Atmosphere Rendering Technique", 2020. The code is our own.
use crate::math::*;

/// Name in the file, in the menu, how high the sun stands (degrees)
pub const HOURS: [(&str, &str, f64); 5] = [("day", "Day", 49.), ("afternoon", "Afternoon", 31.), ("golden", "Golden hour", 17.), ("sunset", "Sunset", 6.), ("night", "Night", 34.)]; // at night it is the moon
pub const NIGHT: usize = 4;
/// The sun of the game stands over the same place of the horizon at every hour, so the light baked into the city still fits
const SIDE: [f64; 2] = [0.25, -0.6];
pub const W: usize = 128; pub const H: usize = 64;
/// sun: its light on a surface turned to it; around: light of the whole sky on the ground; px: the sky, rows from the horizon up (the square root of the angle), columns from the sun around
pub struct Air { pub dir: V3, pub sun: V3, pub around: V3, pub px: Vec<V3> }

const GROUND: f64 = 6360e3; const TOP: f64 = 6460e3; const BLUE: V3 = [5.802e-6, 13.558e-6, 33.1e-6]; const DUST: f64 = 9e-6; const DUST_LOST: f64 = 10e-6; const OZONE: V3 = [0.65e-6, 1.881e-6, 0.085e-6]; const LEAN: f64 = 0.76;
/// How strong the sun is above the air, in the units of the game (its own sun is about 3)
const POWER: f64 = 4.6;

/// Light sent aside by the clean air, by the dust, and all that is lost, in a metre at this height
fn air(h: f64) -> (V3, f64, V3) {
    let (a, d, o) = ((-h / 8000.).exp(), (-h / 1200.).exp(), (1. - (h - 25e3).abs() / 15e3).max(0.)); let s = mulk(BLUE, a);
    (s, DUST * d, [0, 1, 2].map(|i| s[i] + DUST_LOST * d + OZONE[i] * o))
}
/// The way to the end of the air or to the ground (true), from the height h, mu: cosine of the angle from straight up
fn way(h: f64, mu: f64) -> (f64, bool) {
    let r = GROUND + h; let b = r * mu; let ground = b * b - r * r + GROUND * GROUND; if mu < 0. && ground > 0. { return (-b - ground.sqrt(), true); } (-b + (b * b - r * r + TOP * TOP).sqrt(), false)
}
/// Height and cosine after t metres
fn along(h: f64, mu: f64, t: f64) -> (f64, f64) { let r = GROUND + h; let q = (r * r + t * t + 2. * r * mu * t).sqrt(); (q - GROUND, (r * mu + t) / q) }
fn through(h: f64, mu: f64) -> V3 {
    let (far, ground) = way(h, mu); if ground { return [0.; 3]; } let mut sum = [0.; 3]; let mut from = 0.;
    for i in 0..40 { let to = far * ((i + 1) as f64 / 40.).powi(2); sum = add(sum, air(along(h, mu, (from + to) / 2.).0.max(0.)).2, to - from); from = to; } sum.map(|x| (-x).exp())
}
/// A table over the height (0-100 km, finer below) and a cosine
struct Table { px: Vec<V3>, w: usize, h: usize, low: f64 }
impl Table {
    fn new(w: usize, h: usize, low: f64, f: impl Fn(f64, f64) -> V3 + Sync) -> Table {
        let f = &f; let px = std::thread::scope(|s| (0..h).map(|y| s.spawn(move || (0..w).map(|x| f((y as f64 / (h - 1) as f64).powi(2) * 99e3, low + (1. - low) * x as f64 / (w - 1) as f64)).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect()); Table { px, w, h, low }
    }
    fn at(&self, h: f64, mu: f64) -> V3 {
        let x = clamp((mu - self.low) / (1. - self.low), 0., 1.) * (self.w - 1) as f64; let y = clamp(h / 99e3, 0., 1.).sqrt() * (self.h - 1) as f64; let (i, j) = ((x as usize).min(self.w - 2), (y as usize).min(self.h - 2)); let p = |i: usize, j: usize| self.px[j * self.w + i];
        ease(ease(p(i, j), p(i + 1, j), x - i as f64), ease(p(i, j + 1), p(i + 1, j + 1), x - i as f64), y - j as f64)
    }
}
fn each(a: V3, b: V3) -> V3 { [a[0] * b[0], a[1] * b[1], a[2] * b[2]] }
/// Light that comes along a ray. c: cosine of the angle between it and the sun, None: the same to all sides; the second result: how much of an even light all around would be sent this way
fn gather(sun: &Table, more: Option<&Table>, h: f64, d: V3, s: V3, c: Option<f64>, steps: usize) -> (V3, V3) {
    let (far, ground) = way(h, d[1]); let (mut l, mut even, mut left) = ([0.; 3], [0.; 3], [1.; 3]); let mut from = 0.; let r = GROUND + h; let same = 1. / (4. * std::f64::consts::PI);
    let (pa, pd) = c.map_or((same, same), |c| (3. / 16. / std::f64::consts::PI * (1. + c * c), same * (1. - LEAN * LEAN) / (1. + LEAN * LEAN - 2. * LEAN * c).powf(1.5)));
    for i in 0..steps {
        let to = far * ((i + 1) as f64 / steps as f64).powi(2); let t = (from + to) / 2.; let p = [d[0] * t, r + d[1] * t, d[2] * t]; let q = len(p); let (high, mu) = ((q - GROUND).max(0.), dot(p, s) / q); let (a, b, lost) = air(high); let pass = lost.map(|x| (-x * (to - from)).exp()); let lit = sun.at(high, mu);
        let mut got = [0, 1, 2].map(|k| lit[k] * (a[k] * pa + b * pd)); if let Some(m) = more { let m = m.at(high, mu); got = [0, 1, 2].map(|k| got[k] + m[k] * (a[k] + b)); }
        let part = |x: V3| -> V3 { [0, 1, 2].map(|k| left[k] * x[k] * (1. - pass[k]) / lost[k].max(1e-12)) }; let (one, two) = (part(got), part(a.map(|x| (x + b) * same))); l = add(l, one, 1.); even = add(even, two, 1.); left = each(left, pass); from = to;
    }
    if ground { let e = add([0., r, 0.], d, far); let mu = dot(e, s) / len(e); l = add(l, each(left, sun.at(0., mu)), 0.2 / std::f64::consts::PI * mu.max(0.)); } (l, even)
}
/// How bright the street lamps are at such a moment: they come on while the sun is setting
fn lamps(x: f64) -> f64 { let k = clamp((x - 3.15) / 0.3, 0., 1.); k * k * (3. - 2. * k) }
/// The hour of HOURS that has everything such a moment needs
pub fn nearest(x: f64) -> usize { if lamps(x) > 0. { NIGHT } else { (x.round().max(0.) as usize).min(NIGHT - 1) } }
impl Air {
    pub fn new(hour: usize) -> Air { let day = Air::sun(HOURS[hour].2); if hour == NIGHT { day.moon() } else { day } }
    /// Any moment from the day (0) through the sunset (3) and dusk to the night (4), for films in which time runs. night: that light, worked out before. The second result: how bright the lamps of the city are
    pub fn between(hour: f64, night: &Air) -> (Air, f64) {
        let x = clamp(hour, 0., NIGHT as f64); let lamps = lamps(x); if x <= 3. { let i = (x as usize).min(2); return (Air::sun(mix(HOURS[i].2, HOURS[i + 1].2, x - i as f64)), lamps); }
        let low = -5.; if x < 3.5 { return (Air::sun(mix(HOURS[3].2, low, (x - 3.) * 2.)), lamps); } let k = (x - 3.5) * 2.; let dusk = Air::sun(low); // first the sun goes down, then the moon comes out
        (Air { dir: night.dir, sun: mulk(night.sun, k), around: ease(dusk.around, night.around, k), px: dusk.px.iter().zip(&night.px).map(|(a, b)| ease(*a, *b, k)).collect() }, lamps)
    }
    /// up: how high the sun stands, in degrees; also a little below the horizon
    fn sun(up: f64) -> Air {
        let up = up.to_radians(); let k = up.cos() / SIDE[0].hypot(SIDE[1]); let dir = [SIDE[0] * k, up.sin(), SIDE[1] * k]; let pi = std::f64::consts::PI;
        let sun = Table::new(128, 32, -0.2, through);
        // light scattered again and again: two times worked out, the rest as a row of ever smaller parts
        let more = Table::new(24, 12, -0.2, |h, mu| { let s = [(1. - mu * mu).max(0.).sqrt(), mu, 0.]; let (mut l, mut e) = ([0.; 3], [0.; 3]); const N: usize = 64; for i in 0..N { let y = 1. - (i as f64 + 0.5) * 2. / N as f64; let (r, a) = ((1. - y * y).sqrt(), i as f64 * 2.399963); let q = gather(&sun, None, h.max(1.), [r * a.cos(), y, r * a.sin()], s, None, 16); l = add(l, q.0, 1. / N as f64); e = add(e, q.1, 4. * pi / N as f64); } [0, 1, 2].map(|k| l[k] / (1. - e[k]).max(0.1)) });
        let s = [up.cos(), up.sin(), 0.]; let half: Vec<V3> = std::thread::scope(|t| { let (sun, more) = (&sun, &more); (0..H).map(|y| t.spawn(move || (0..=W / 2).map(|x| { let (e, a) = (((y as f64 + 0.5) / H as f64).powi(2) * pi / 2., (x as f64 + 0.5) / W as f64 * 2. * pi); let d = [e.cos() * a.cos(), e.sin(), e.cos() * a.sin()]; mulk(gather(sun, Some(more), 60., d, s, Some(dot(d, s)), 32).0, POWER * pi) }).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect() }); // times pi: the engine leaves out the 1/pi of matt surfaces
        let px: Vec<V3> = (0..H * W).map(|i| half[i / W * (W / 2 + 1) + (i % W).min(W - 1 - i % W)]).collect();
        let (mut around, mut all) = ([0.; 3], 0.); for (i, c) in px.iter().enumerate() { let v = ((i / W) as f64 + 0.5) / H as f64; let e = v * v * pi / 2.; let w = e.sin() * e.cos() * v; around = add(around, *c, w); all += w; }
        Air { dir, sun: mulk(sun.at(60., up.sin()), POWER), around: mulk(around, 1. / all), px }
    }
    fn moon(self) -> Air { let (dir, day) = (self.dir, self);
        // the moon: the same light, only very weak and blue (weak for the eye, in truth 400 000 times); low in the sky the lamps of the city light up the haze
        let moon = |c: V3, k: f64| [c[0] * k * 0.80, c[1] * k * 0.95, c[2] * k * 1.05]; let px = day.px.iter().enumerate().map(|(i, c)| { let v = ((i / W) as f64 + 0.5) / H as f64; add(moon(*c, 0.007), [0.020, 0.013, 0.007], (-v * v * 9.).exp()) }).collect(); Air { dir, sun: moon(day.sun, 0.014), around: add(moon(day.around, 0.024), [0.005, 0.004, 0.003], 1.), px }
    }
}
#[cfg(test)] mod tests { use super::*;
    /// Time that runs: no jump on the way, and at the whole hours the same as in the menu
    #[test] fn time_runs() {
        let night = Air::new(NIGHT); let y = |c: V3| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; let of = |x: f64| { let a = Air::between(x, &night).0; (y(a.around), y(a.sun)) }; for h in 0..=NIGHT { let (a, b) = (Air::new(h), of(h as f64)); assert!((y(a.around) - b.0).abs() < 1e-6 && (y(a.sun) - b.1).abs() < 1e-6, "{h}"); }
        let mut was = of(2.6); for i in 1..=56 { let now = of(2.6 + i as f64 * 0.025); assert!((now.0 - was.0).abs() < 0.05 && (now.1 - was.1).abs() < 0.35, "{i}: {was:?} {now:?}"); was = now; } assert_eq!((nearest(0.4), nearest(3.), nearest(3.4), nearest(4.)), (0, 3, NIGHT, NIGHT));
    }
    #[test] fn hours() {
        let night = Air::new(NIGHT); assert!(night.sun.iter().chain(&night.around).all(|x| *x > 0. && *x < 0.2)); let all: Vec<Air> = (0..NIGHT).map(Air::new).collect(); let y = |c: V3| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        for a in &all { assert!(a.px.iter().flatten().chain(&a.sun).chain(&a.around).all(|x| x.is_finite() && *x > 0.)); assert!((len(a.dir) - 1.).abs() < 1e-9); println!("sun {:.2?} around {:.2?}", a.sun, a.around); }
        for w in all.windows(2) { assert!(y(w[0].sun) > y(w[1].sun) && w[0].sun[0] / w[0].sun[2] < w[1].sun[0] / w[1].sun[2]); } // lower: weaker and redder
        let top = all[0].px[(H - 1) * W + W / 2]; assert!(top[2] > 1.5 * top[0], "{top:?}"); // blue above
    }
}
