//! Tests without the window. test.py reads the numbers from the output.
//!   check surfaces | sand     city grid survey | four drives per surface and at the trial site
//!   check game                beat by beat against driving recorded in the game (physics/logs), and the road under its wheels
//!   check beat FILE 62        every beat of one recording, the game next to ours (compare writes such files)
//!   check pressure            full gas against a wall and a car for 10 s costs no health, one blow at 50 km/h costs what the game takes
//!   check hits 62 FILES       blows against walls in such recordings, the game next to ours
//!   check jump FILE and 12 numbers  onto the ramp truck and off it, the game next to ours: place and axes of the truck in the game
//!   check track 62            measurements on a flat plane
//!   check specs FOLDER         the handling made for cars of other games, against the maker's: NUMBER.specs of cars that the game has too
//!   check city 62 1           15 minutes of random driving, seed 1
//!   check turn 62 171         turns on a flat plane
//!   check kerb 62             rocking on kerbs
//!   check cars                every car of the game: does it drive
//!   check crowd   pedestrian spacing at fill and after a minute
//!   check roads [picture.png]  the game's roads, and two minutes of traffic in five places without a picture
//!   check shift               Shift in the whole city without a picture: the eye among the houses, the car that is left, cars that change hands
//!   check sounds [car.wav]    the sounds of all cars and what car 62 sounds like: loudness in each situation, optionally a recording
//!   check textures FOLDER [part of the path]  every texture of the city and the cars, with a list of what uses them, for hd.py
//!   check walls FOLDER [drives]  when the car is inside a wall during kept drives, for films
//!   check dump FOLDER [n]     what was read from the game's files, every n-th car and cell, for check_data.py
use dsf::{collision::*, data::{self, Drive}, map::Map, math::*, vehicle::*};
use std::{collections::BTreeMap, f64::consts::PI, time::Instant};

type Res = Result<bool, String>;
/// Like JS toFixed: no "-0"
fn f(x: f64, n: usize) -> String { format!("{:.n$}", if x == 0. { 0. } else { x }) }
const D: f64 = 57.3;
struct Lcg(u64, u64);
impl Lcg { fn rnd(&mut self) -> f64 { self.0 = self.0 * self.1 % 2147483647; self.0 as f64 / 2147483647. } }

struct Flat;
impl Land for Flat {
    fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) }
    fn known(&self, _: f64, _: f64) -> bool { true }
    fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None }
    fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] }
}
/// A 15 cm step in one quarter of a flat plane
struct Kerb;
impl Land for Kerb {
    fn ground(&self, x: f64, z: f64, top: f64) -> Option<Surface> { Some(Surface { h: if x > 0. && z > 0. && top >= 0.15 { 0.15 } else { 0. }, n: [0., 1., 0.], kind: 5 }) }
    fn known(&self, _: f64, _: f64) -> bool { true }
    fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None }
    fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] }
}

fn run(c: &mut Vehicle, land: &dyn Land, s: f64, mut input: impl FnMut(f64) -> Input, mut see: impl FnMut(f64, &mut Vehicle)) {
    let mut i = 0.; while i < s / STEP { let t = i * STEP; c.step(land, input(t)); see(t, c); i += 1.; }
}
const NONE: Input = Input { gas: 0., brake: 0., steer: 0., hand: false, boost: false, ram: false };
fn slide(c: &Vehicle) -> f64 { (c.vel[0] * c.x[0] + c.vel[2] * c.x[2]).atan2(c.speed()).abs() }

/// Seconds from standing to 60 and to 100 mph on the speedometer, the top speed there in km/h, metres to stop from 60 mph, turning at full lock from 80 km/h in deg/s
fn dash(d: &Drive) -> [f64; 5] {
    let mut o = [0.; 5]; let mut c = Vehicle::new(d, &Flat); run(&mut c, &Flat, 2., |_| NONE, |_, _| {}); run(&mut c, &Flat, 60., |_| Input { gas: 1., ..NONE }, |s, k| for (i, v) in [60., 100.].into_iter().enumerate() { if o[i] == 0. && dsf::handling::shown(k.speed()) * 2.23694 >= v { o[i] = s; } }); o[2] = dsf::handling::shown(c.speed()) * 3.6;
    let start = |v: f64| { let mut c = Vehicle::new(d, &Flat); run(&mut c, &Flat, 2., |_| NONE, |_, _| {}); c.vel = [0., 0., v]; c.rolling(v, 3); c };
    let mut c = start(26.82); let from = c.pos[2]; run(&mut c, &Flat, 5., |_| Input { brake: 1., ..NONE }, |_, k| if o[3] == 0. && k.speed() < 0.1 { o[3] = k.pos[2] - from; }); let mut c = start(80. / 3.6); let mut n = 0.; run(&mut c, &Flat, 3., |_| Input { steer: 1., ..NONE }, |s, k| if s > 1.5 { o[4] += k.ang[1].abs() * D; n += 1.; }); o[4] /= n; o
}
/// dir: files NUMBER.specs with the real numbers of cars that the game has too (uni-ReDSF writes them; they come from another game, so they are not in the repository and test.py does not run this). Each is worked out without its own car being known and then held against the maker's numbers, and driven beside it
fn specs(dir: &str) -> Res {
    use dsf::handling::*; let g = dsf::data::garage(&dsf::data::need_game()?)?; let mut l: Vec<_> = std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "specs")).collect(); l.sort();
    let what = [0usize, 1, 13, 16, 18, 42, 160, 298, 30, 32, 361, 366, 367, 368, 369, 276, 277, 278, 279]; let mut off: Vec<Vec<f64>> = vec![vec![]; what.len()]; let mut runs: Vec<[Vec<f64>; 5]> = vec![Default::default(); 2]; let mut wrong = 0;
    for f in &l {
        let Some(id) = f.file_stem().and_then(|n| n.to_str()).and_then(|n| n.parse::<u32>().ok()) else { continue }; let s = match Specs::beside(f) { Some(Ok(s)) => s, e => { println!("{id}: {e:?}"); wrong += 1; continue; } }; let own = g.load(id, 0)?.drive; if own.wheels.len() != 4 { continue; }
        let fleet: Vec<_> = g.fleet().iter().filter(|c| c.0 != id && (c.1[0] - own.params[0]).abs() + (c.1[18] - own.params[18]).abs() > 1e-3).cloned().collect(); let under = nearest(&s, &fleet).ok_or("no car to stand on")?; let mut d = own.clone(); d.params = fleet.iter().find(|c| c.0 == under).unwrap().1.clone();
        let z = |i: fn(f64, f64) -> f64, a: f64| own.wheels.iter().map(|w| w.0[2]).fold(a, i); let (a, b) = (z(f64::min, 99.), z(f64::max, -99.)); let plain = d.clone(); make(&s, &mut d.params, &fleet, b - a, (a + b) / 2., own.hub_y); if !d.params.iter().all(|x| x.is_finite()) { println!("{id}: a number without sense"); wrong += 1; continue; }
        for (k, &i) in what.iter().enumerate() { let (x, y) = (d.params[i], own.params[i]); off[k].push(if i == 32 || i == 30 { x - y } else if y != 0. { x / y - 1. } else { 0. }); } let (x, y, n) = (dash(&d), dash(&own), dash(&plain)); let show = |v: [f64; 5]| v.map(|v| f1(v)).join(" ");
        println!("{id:4} on {under:4}: worked out {} | the game {} | the car under it {} | real 0-60 {} 0-100 {}", show(x), show(y), show(n), f1(s.to_60.unwrap_or(0.)), f1(s.to_100.unwrap_or(0.))); for k in 0..5 { if y[k] > 0. && x[k] > 0. && n[k] > 0. { runs[0][k].push((x[k] / y[k] - 1.).abs()); runs[1][k].push((n[k] / y[k] - 1.).abs()); } else { println!("  {id}: run {k} did not end"); } }
    }
    let mid = |v: &[f64], q: f64| { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); v.get(((v.len() as f64 - 1.) * q) as usize).copied().unwrap_or(0.) };
    println!("numbers against the game's own: the middle, and how far off nine of ten are"); for (k, &i) in what.iter().enumerate() { let far: Vec<f64> = off[k].iter().map(|x| x.abs()).collect(); println!("  p{i}: {:+.3} {:.3}", mid(&off[k], 0.5), mid(&far, 0.9)); }
    for (k, n) in ["0-60 mph", "0-100 mph", "top speed", "braking", "turning"].iter().enumerate() { println!("{n}: off by {:.1} % (nine of ten {:.1} %), without the conversion {:.1} % ({:.1} %)", 100. * mid(&runs[0][k], 0.5), 100. * mid(&runs[0][k], 0.9), 100. * mid(&runs[1][k], 0.5), 100. * mid(&runs[1][k], 0.9)); } println!("{} cars", runs[0][0].len()); Ok(wrong == 0)
}
fn f1(x: f64) -> String { f(x, 1) }

fn track(d: &Drive) -> Res {
    let new = || { let mut c = Vehicle::new(d, &Flat); run(&mut c, &Flat, 2., |_| NONE, |_, _| {}); c };
    let c = new();
    println!("at rest: speed {} m/s, wheels against their place in the game [mm]: {}", f(len(c.vel), 4), c.wheels.iter().zip(&d.wheels).map(|(w, q)| f(1000. * (w.up + d.hub_y - q.0[1]), 1)).collect::<Vec<_>>().join(" "));
    let mut c = new(); let (mut t, mut shifts, mut last) = ([0.; 3], vec![], 1);
    run(&mut c, &Flat, 40., |_| Input { gas: 1., ..NONE }, |s, k| {
        for (i, v) in [50., 100., 150.].into_iter().enumerate() { if t[i] == 0. && k.speed() * 3.6 >= v { t[i] = s; } }
        if k.gear != last { shifts.push(format!("{last}->{} at {}", k.gear, f(k.speed() * 3.6, 0))); last = k.gear; }
    });
    println!("full throttle: to 50/100/150 km/h {} ; top {} km/h (limit in the game {}), speedometer {}; gears: {}", t.map(|t| if t > 0. { f(t, 2) + " s" } else { "-".into() }).join(", "),
        f(c.speed() * 3.6, 1), f(c.p(160) * 0.447019 * 3.6, 1), f(c.shown(), 0), shifts.join(", "));
    let mut b = new(); b.vel = [0., 0., 26.82]; b.rolling(26.82, 3); let (q0, mut q1) = (b.pos[2], 0.);
    run(&mut b, &Flat, 3., |_| Input { brake: 1., ..NONE }, |_, k| if q1 == 0. && k.speed() < 0.1 { q1 = k.pos[2]; });
    println!("braking from 60 mph: {} m", f(q1 - q0, 1));
    let (z0, v0, mut ts, mut stop) = (c.pos[2], c.speed(), 0., 0.);
    run(&mut c, &Flat, 10., |_| Input { brake: 1., ..NONE }, |s, k| if ts == 0. && k.speed() < 0.5 { ts = s; stop = k.pos[2]; });
    println!("braking from {} km/h: {} s, {} m; then reverse {} km/h", f(v0 * 3.6, 0), f(ts, 2), f(stop - z0, 1), f(c.speed() * 3.6, 1));
    for gas in [0., 1.] { for kmh in [30., 55., 80., 140.] {
        let mut c = new(); c.vel = [0., 0., kmh / 3.6]; c.rolling(kmh / 3.6, 3); let (mut yaw, mut slip, mut n) = (0., 0f64, 0.);
        run(&mut c, &Flat, 4., |_| Input { steer: 1., gas, ..NONE }, |s, k| if s > 2. { yaw += k.ang[1]; slip = slip.max(slide(k)); n += 1.; });
        println!("full lock from {kmh} km/h, throttle {gas}: turning {} deg/s, slip up to {} deg, speed after 4 s {}, lean Y {}", f(yaw / n * D, 1), f(slip * D, 1), f(c.speed() * 3.6, 0), f(c.y[1], 2));
    } }
    let on = |b: bool| b as i32 as f64;
    for i in 0..3 {
        let mut c = new(); let name = ["handbrake with full lock 1 s from 80", "turn 0.3 s from 113 km/h", "full throttle and full lock from the start"][i];
        if i == 0 { c.vel = [0., 0., 80. / 3.6]; c.rolling(22., 2); } if i == 1 { c.vel = [0., 0., 31.4]; c.rolling(31.4, 3); }
        let (mut a, mut slip, mut peak) = (0., 0f64, 0f64);
        run(&mut c, &Flat, 5., |s| match i { 0 => Input { steer: on(s < 1.), hand: s < 1., ..NONE }, 1 => Input { steer: on(s < 0.3), gas: 0.3, ..NONE }, _ => Input { steer: 1., gas: 1., ..NONE } },
            |_, k| { a += k.ang[1] * STEP; peak = peak.max(k.ang[1]); if k.speed() > 3. { slip = slip.max(slide(k)); } });
        println!("{name}: turned {} deg in all, peak {} deg/s, slip up to {} deg, {} km/h at the end", f(a * D, 0), f(peak * D, 1), f(slip * D, 0), f(c.speed() * 3.6, 0));
    }
    Ok(true)
}

/// Does the car pass through walls or fall out of the map
fn city(d: &Drive, w: &World, seed: u64) -> Res {
    let mut r = Lcg(11 + 7919 * seed, 48271);
    let start = |r: &mut Lcg| loop { // a point on a road (type 5) with 5 m of road around it
        let (x, z) = (-1000. + r.rnd() * 1200., 1300. + r.rnd() * 1400.); let Some(g) = w.ground(x, z, 200.) else { continue };
        if g.kind == 5 && (0..8).all(|k| { let a = k as f64 * 0.785; w.ground(x + 5. * a.sin(), z + 5. * a.cos(), g.h + 1.5).is_some_and(|q| q.kind == 5 && (q.h - g.h).abs() < 1.5) }) { return [x, g.h, z]; }
    };
    let (mut in_wall, mut in_box, mut bad, mut dist, mut top, mut hits, mut roof, mut stuck, mut air) = (0, 0, 0, 0., 0f64, 0, 0, 0, 0.); let mut back = vec![]; const N: usize = 15; let cpu = Instant::now();
    for _ in 0..N {
        let mut c = Vehicle::new(d, w); let at = start(&mut r); c.place(w, at, r.rnd() * 360.); let (mut input, mut until, mut prev, mut still) = (Input { gas: 1., ..NONE }, 0., c.pos, 0.);
        let (mut tries, mut spot) = (0, c.pos); let mut i = 0.; while i < 60. / STEP {
            let t = i * STEP; i += 1.;
            if t > until { until = t + 0.3 + r.rnd() * 1.5; let q = r.rnd(); input = Input { gas: (q < 0.85) as i32 as f64, brake: (q > 0.92) as i32 as f64, steer: if r.rnd() < 0.5 { 0. } else { r.rnd() * 2. - 1. }, hand: r.rnd() < 0.08, boost: false, ram: false }; }
            // whoever stands tries back and forth like a person would; only a car that comes out neither way is stuck
            if still > 0.8 { input = if tries % 2 == 0 { Input { brake: 1., steer: input.steer, ..NONE } } else { Input { gas: 1., steer: -input.steer, ..NONE } }; until = t + 2.; still = 0.; tries += 1; if tries == 1 { spot = c.pos; } } else if tries > 0 && len(sub(c.pos, spot)) > 2.5 { tries = 0; }
            c.step(w, input);
            let l = (c.pos[0] - prev[0]).hypot(c.pos[2] - prev[2]); if l < 2. { dist += l; } prev = c.pos; top = top.max(c.speed() * 3.6); let [x, y, z] = c.pos;
            if w.wall(x, y, z).is_some_and(|q| q.solid || q.depth < 0.8) { in_wall += 1; }
            if w.solids(x, z, 0.).iter().any(|b| b.lo < y && b.hi > y && inside(&b.hull, x, z) && !(b.thin() && b.slab(x, z).is_some_and(|s| s.0 < y))) { in_box += 1; }
            if !c.pos.iter().all(|v| v.is_finite()) { bad += 1; }
            if c.down == 0 { air += STEP; }
            let mut again = |c: &mut Vehicle| { let at = start(&mut r); c.place(w, at, r.rnd() * 360.); c.pos };
            if c.rescues > 0 { c.rescues = 0; back.push(c.pos.map(|v| f(v, 0)).join(",")); prev = again(&mut c); }
            still = if c.speed().abs() < 1. { still + STEP } else { 0. };
            if tries > 6 { if c.y[1] < 0.5 { roof += 1; } else { stuck += 1; } (still, tries) = (0., 0); hits += c.hits; prev = again(&mut c); }
        }
        hits += c.hits;
    }
    println!("city: {N} min of random driving, {} km, up to {} km/h, hard hits {hits}, in the air {} s", f(dist / 1000., 1), f(top, 0), f(air, 0));
    println!("  steps with the middle of the car in a wall: {in_wall}, in a solid: {in_box}; returns from the void: {}; roof: {roof}; stuck at an obstacle: {stuck}; NaN: {bad}; {} ms for a second of driving",
        back.len(), f(cpu.elapsed().as_secs_f64() * 1000. / N as f64 / 60., 2));
    if !back.is_empty() { println!("  returns: {}", back.join(" | ")); }
    Ok(bad == 0)
}

struct Point { t: f64, yaw: f64, slip: f64, v: f64, turn: f64, wheel: f64 }
fn turns(id: u32, name: &str, d: &Drive) {
    const D: f64 = 180. / std::f64::consts::PI; let g = |x: f64, n: usize| format!("{:>4}", f(x, n));
    let run = |kmh: f64, s: f64, input: &dyn Fn(f64) -> Input| {
        let mut c = Vehicle::new(d, &Flat); run(&mut c, &Flat, 1., |_| NONE, |_, _| {}); let v = kmh / 3.6; let mut out = vec![]; let mut turn = 0.;
        let gear = c.gears.iter().position(|g| v / c.conv / g < 0.8 * c.p(42)).map_or(0, |i| i as i32 + 1).max(1); c.vel = [0., 0., v]; c.rolling(v, gear);
        self::run(&mut c, &Flat, s, input, |t, c| { turn += c.ang[1] * STEP * D; let v = len(c.vel); out.push(Point { t, yaw: c.ang[1] * D, slip: if v > 2. { slide(c) * D } else { 0. }, v: v * 3.6, turn, wheel: c.steer * D }); });
        out
    };
    let part = |o: &[Point], a: f64, b: f64, k: fn(&Point) -> f64| { let q: Vec<f64> = o.iter().filter(|x| x.t >= a && x.t <= b).map(k).collect(); q.iter().sum::<f64>() / q.len() as f64 };
    let top = |o: &[Point]| o.iter().map(|x| x.slip).fold(f64::MIN, f64::max); let end = |o: &[Point]| o.len() - 1;
    println!("== {id} {}", name.split('|').next().unwrap_or(""));
    for gas in [1., 0.] { let o = run(69., 1., &|_| Input { gas, steer: 1., ..NONE }); println!("turn 1 s from 69 km/h, throttle {gas}: {} deg/s (game: cars 55-61, pickup 43), slip {}, speed at the end {}", g(part(&o, 0.4, 0.9, |x| x.yaw), 0), g(top(&o), 0), g(o[end(&o)].v, 0)); }
    for kmh in [40., 55., 80., 120.] { let o = run(kmh, 5., &|_| Input { gas: 1., steer: 1., ..NONE });
        println!("throttle and full lock 5 s from {}: {} deg/s, slip up to {}, wheels {} deg, speed {}", g(kmh, 0), g(part(&o, 2., 5., |x| x.yaw), 0), g(top(&o), 0), g(part(&o, 2., 5., |x| x.wheel), 0), g(o[end(&o)].v, 0)); }
    let o = run(74., 4., &|t| Input { steer: (t < 1.) as i32 as f64, hand: t < 0.6, ..NONE }); println!("handbrake 0.6 s with full lock from 74: turned {} deg (game: Charger 45, 370Z 52, CTS-V 49, Mito 88), slip up to {}", g(o[end(&o)].turn, 0), g(top(&o), 0));
    let o = run(97., 10., &|t| Input { gas: 1., steer: if t < 1.2 { -1. } else if t < 2.4 { 1. } else { 0. }, hand: t < 0.6, ..NONE }); let last = o.iter().rfind(|x| x.slip > 5. || x.yaw.abs() > 10.);
    println!("drift on throttle from 97, way out: {} s (game: 2.3-5.6), slip up to {}", last.map_or("0".into(), |x| g(x.t, 1)), g(top(&o), 0));
    let o = run(100., 3., &|t| Input { gas: 1., steer: if t < 0.5 { 1. } else if t < 1. { -1. } else { 0. }, ..NONE }); println!("slalom on throttle from 100: slip up to {}, after 3 s turning {} deg/s, speed {}", g(top(&o), 0), g(o[end(&o)].yaw, 0), g(o[end(&o)].v, 0));
}

/// A car standing with a wheel on the corner of a kerb must not rock
fn kerb(d: &Drive, w: &World, cells: &[P2]) -> Res {
    // biggest swing in seconds 3-6: height [mm], pitch, roll and heading [deg]; then how far the car moved
    let swing = |land: &dyn Land, at: V3, yaw: f64, hold: bool| {
        let mut c = Vehicle::new(d, land); c.place(land, at, yaw); let (mut lo, mut hi, p0) = ([1e9f64; 4], [-1e9f64; 4], c.pos);
        run(&mut c, land, 6., |_| Input { hand: hold, ..NONE }, |t, c| if t >= 3. { for (k, x) in [c.pos[1] * 1000., c.z[1] * D, c.x[1] * D, c.z[0].atan2(c.z[2]) * D].into_iter().enumerate() { lo[k] = lo[k].min(x); hi[k] = hi[k].max(x); } });
        [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2], hi[3] - lo[3], (c.pos[0] - p0[0]).hypot(c.pos[2] - p0[2])]
    };
    let mut out: [(&str, Vec<([f64; 5], String)>); 2] = [("made up", vec![]), ("city", vec![])];
    for k in 0..4 { for yaw in [0., 20., 45., 90., 200.] { for e in [-0.06, -0.02, 0.02, 0.06] { for hold in [false, true] {
        let a: f64 = yaw / 57.2958; let h = d.wheels[k].0; let (x, z) = (h[0] * a.cos() + h[2] * a.sin(), -h[0] * a.sin() + h[2] * a.cos());
        out[0].1.push((swing(&Kerb, [e - x, 0.2, e / 2. - z], yaw, hold), format!("wheel {k} heading {yaw} offset {e} handbrake {}", hold as i32)));
    } } } }
    let mut r = Lcg(7, 16807); let (mut n, mut t) = (0, 0.);
    while n < 150 && t < 4e5 { // places where the height changes by 8-25 cm within 8 cm, not on a roof or stairs
        t += 1.; let c = &cells[(r.rnd() * cells.len() as f64) as usize]; let (x, z) = (c[0] + r.rnd() * 512., c[1] + r.rnd() * 512.);
        let Some(g) = w.ground(x, z, 1e4) else { continue }; let Some(q) = w.ground(x + 0.08, z + 0.03, g.h + 0.5) else { continue }; let step = (g.h - q.h).abs();
        if step < 0.08 || step > 0.25 || g.n[1] < 0.95 || q.n[1] < 0.95 || (0..8).any(|k| { let a = k as f64 * 0.785; w.ground(x + 6. * a.sin(), z + 6. * a.cos(), g.h + 2.).is_none_or(|e| (e.h - g.h).abs() > 0.6) }) { continue; }
        let yaw = r.rnd() * 360.; let a = yaw / 57.2958; let h = d.wheels[n % 4].0;
        out[1].1.push((swing(w, [x - h[0] * a.cos() - h[2] * a.sin(), g.h, z + h[0] * a.sin() - h[2] * a.cos()], yaw, n & 1 == 1), format!("{},{} heading {} wheel {}", f(x, 2), f(z, 2), f(yaw, 0), n % 4))); n += 1;
    }
    let mut ok = true;
    for (k, q) in &out {
        if q.is_empty() { continue; }
        let m = |i: usize, p: f64| { let mut a: Vec<f64> = q.iter().map(|r| r.0[i]).collect(); a.sort_by(f64::total_cmp); f(a[(a.len() - 1).min((a.len() as f64 * p) as usize)], if i > 0 { 2 } else { 1 }) };
        let mut rocking: Vec<_> = q.iter().filter(|r| r.0[0] > 5. || r.0[1] > 0.3 || r.0[2] > 0.3).collect(); if *k == "made up" { ok = rocking.is_empty(); }
        println!("{k:<9} tries {} | swing after 3 s: height {} / {} / {} mm, pitch {} / {} deg, roll {} / {} deg (median / worst) | rocking: {}", q.len(), m(0, 0.5), m(0, 0.95), m(0, 1.), m(1, 0.5), m(1, 1.), m(2, 0.5), m(2, 1.), rocking.len());
        rocking.sort_by(|a, b| b.0[2].total_cmp(&a.0[2])); for r in rocking.iter().take(4) { println!("    {} {}", r.0.map(|x| f(x, 2)).join(" "), r.1); }
    }
    Ok(ok)
}

// --- against driving recorded in the game (physics/logs, made by the logger)

/// One recorded beat: the car before it (obj0) and after it (obj). The offsets are those of the game's own structures
struct Beat<'a> { a: &'a [u8], b: &'a [u8], t: f64 }
const WHEEL: usize = 0x164; const RAW: f64 = PI / 2048.; // the game's unit of the steering angle
fn fl(m: &[u8], o: usize) -> f64 { let x = f32::from_le_bytes(m[o..o + 4].try_into().unwrap()) as f64; if x.is_nan() { 0. } else { x } }
fn v3(m: &[u8], o: usize) -> V3 { [fl(m, o), fl(m, o + 4), fl(m, o + 8)] }
fn int(m: &[u8], o: usize) -> i32 { i32::from_le_bytes(m[o..o + 4].try_into().unwrap()) }
fn at(k: usize, o: usize) -> usize { 0x1AC + k * WHEEL + o }
fn beats(file: &[u8]) -> Result<Vec<Beat<'_>>, String> {
    let mut out = vec![]; let (mut p, mut hz, mut zero) = (0, 0., 0u64); let word = |p: usize| u32::from_le_bytes(file[p..p + 4].try_into().unwrap()) as usize;
    while p + 24 <= file.len() && word(p) == 0x52465344 {
        let (kind, own, size, clock) = (word(p + 4) & 0xFFFF, word(p + 4) >> 16, word(p + 8), u64::from_le_bytes(file[p + 16..p + 24].try_into().unwrap())); if size < 24 || p + size > file.len() { break; }
        if kind == 1 { let s = String::from_utf8_lossy(&file[p + 24..p + size]); let n = s.split("\"qpc_hz\":").nth(1).ok_or("no clock in the recording")?; hz = n.trim_start().split(|c: char| !c.is_ascii_digit()).next().unwrap_or("").parse().map_err(|_| "no clock in the recording")?; zero = clock; }
        if kind == 2 && own == 1 { out.push(Beat { a: &file[p + 40..p + 40 + 0x1400], b: &file[p + 40 + 0x1500..p + 40 + 0x2900], t: (clock - zero) as f64 / hz }); }
        p += size;
    }
    if out.is_empty() { Err("no driving in the recording".into()) } else { Ok(out) }
}
/// Which of the game's wheels is which of ours: the nearest one
fn pairs(c: &Vehicle, m: &[u8]) -> Vec<usize> { c.wheels.iter().map(|w| (0..4).min_by(|&i, &j| { let d = |k| { let q = v3(m, at(k, 0xE8)); (q[0] - w.at[0]).hypot(q[2] - w.at[2]) }; d(i).total_cmp(&d(j)) }).unwrap()).collect() }

fn gear(m: &[u8]) -> i32 { match int(m, 0x178) { 0 => -1, g => g } }
fn stand(c: &mut Vehicle, m: &[u8]) { c.pos = v3(m, 0x30); c.x = v3(m, 0); c.y = v3(m, 0x10); c.z = v3(m, 0x20); c.vel = v3(m, 0x40); c.ang = v3(m, 0x50); c.stick = -fl(m, 0xDC); }
/// The whole state of the car before a beat (a) and where its wheels touched the road in that beat (b)
fn recall(c: &mut Vehicle, a: &[u8], b: &[u8], mine: &[usize]) {
    stand(c, a); c.steer = -fl(a, 0xBC) * RAW; c.hold = fl(a, 0xA0); c.help = fl(a, 0xA4); c.bump = if c.help > 0. { c.time - 2. + clamp((c.hold - 1.) / 0.33 / c.help, 0., 1.) } else { -9. }; c.bal = fl(a, 0xD20); c.side = fl(a, 0xD24); c.react = fl(a, 0xD30); c.gx = fl(a, 0xD54); c.push = [fl(a, 0xD64), fl(a, 0xD68)]; c.was = v3(a, 0xD34); c.shoe = [fl(a, 0x84), fl(a, 0x88)];
    c.clutch = fl(a, 0x170); c.rpm = fl(a, 0x174); c.shaft = fl(a, 0x17C); c.axle = c.shaft * c.conv; c.gear = gear(a); c.open = a[0x16D] != 0; c.auto = a[0x1A4] != 0; c.shift = int(a, 0x194) as f64;
    for (w, &k) in c.wheels.iter_mut().zip(mine) {
        let f = |o| fl(a, at(k, o)); let q = v3(a, at(k, 0xE8)); w.at = [q[0], w.at[1], q[2]]; w.refp = q; w.rim = f(0x134); w.lag = [-f(0x130), f(0x13C)]; w.heat = f(0x140); w.slip = f(0x12C); w.ratio = f(0x138); w.slide = 0.;
        let kind = int(b, at(k, 0x3C)); w.c = fl(b, at(k, 0xE4)); w.touch = kind != -2 && w.c > -0.3; w.contact = w.touch.then(|| v3(b, at(k, 0x1C))); w.ground = w.touch.then(|| Surface { h: fl(b, at(k, 0x20)), n: v3(b, at(k, 0x2C)), kind }); w.brush = v3(b, at(k, 0x118));
    }
}

/// Blows against walls in recordings: what the game did to the car, and what our `collide` does from the same place two beats earlier
fn blows(d: &Drive, m: &Map, files: &[String]) -> Res {
    let (mut all, mut n) = ([0.; 3], 0.);
    for name in files {
        let file = std::fs::read(name).map_err(|e| format!("{name}: {e}"))?; let r = beats(&file)?; let near: std::collections::HashSet<_> = r.iter().flat_map(|q| { let p = v3(q.a, 0x30); let (x, z) = cell_key(p[0], p[2]); (-1..2).flat_map(move |i| (-1..2).map(move |j| (x + i, z + j))) }).collect();
        let w = World::new(m.collision(|c| near.contains(&cell_key(c.min[0] + 1., c.min[1] + 1.)))?); let mut c = Vehicle::new(d, &Flat); let mine = pairs(&c, r[0].a); let input = |i: usize| Input { gas: fl(r[i].a, 0xC8).max(0.), brake: fl(r[i].a, 0xCC).max(0.), steer: -fl(r[i].a, 0xDC), hand: r[i].b[0xD0] != 0, boost: false, ram: false };
        println!("{}", name.rsplit(['/', '\\']).next().unwrap_or("")); let mut i = 1; let mut last = 0;
        while i + 5 < r.len() {
            let (a, next) = (r[i].a, r[i + 1].a); if len(v3(a, 0x40)) < 0.5 { i += 1; continue; } recall(&mut c, a, r[i].b, &mine); c.forces(input(i)); let own = |v: V3| [dot(v, c.x), dot(v, c.y), dot(v, c.z)];
            let (jump, turn) = (own(sub(v3(next, 0x40), c.vel)), dot(sub(v3(next, 0x50), c.ang), c.y)); if jump[0].hypot(jump[2]) < 0.4 { i += 1; continue; }
            // where the push crosses the front of the car, from what it did to the turning
            let iy = c.p(16) * c.p(26) / c.mass; let at = (jump[0] * c.hi[2] - turn * iy) / jump[2]; let h = c.heading(); let push = (c.x[0] * jump[0] + c.z[0] * jump[2]).atan2(c.x[2] * jump[0] + c.z[2] * jump[2]) * D;
            print!("  {i:3} {:5.1} km/h side {:5.1} heading {h:6.1} turning {:6.1} | game: dv {:6.2} {:6.2} dw {:7.1} push {push:6.1} deg place x {at:5.2} (car {:.2} {:.2})", dot(v3(a, 0x40), c.z) * 3.6, dot(v3(a, 0x40), c.x) * 3.6, dot(v3(a, 0x50), c.y) * D, jump[0], jump[2], turn * D, c.hi[0], c.hi[2]);
            // the same beat with our walls, from the same place
            let (v0, w0) = (c.vel, c.ang); c.q = quat(c.x, c.y, c.z); let was = [c.x, c.y, c.z]; let mut hits = vec![]; for _ in 0..10 { c.go(&w, TICK / 10.); hits.push(c.blows.iter().map(|b| format!("{:.1}/{:.1}:{:.1}", b.0[0] - c.com[0], b.0[2] - c.com[2], b.2)).collect::<Vec<_>>().join(",")); } let dv = sub(c.vel, v0);
            print!(" | ours dv {:6.2} {:6.2} dw {:7.1} {}", dot(dv, was[0]), dot(dv, was[2]), dot(sub(c.ang, w0), was[1]) * D, hits.join(" "));
            if i > last + 4 || last == 0 { // from two beats before to three after
                let s = i - 1; recall(&mut c, r[s].a, r[s].b, &mine); let e = i + 4; let mut seen = vec![];
                c.q = quat(c.x, c.y, c.z); for k in s..e { if k > s { let u = input(k); c.direct = true; c.beat(&w, u); } else { c.forces(input(k)); } for _ in 0..10 { c.go(&w, TICK / 10.); if let Some(b) = c.blows.first() { seen.push(format!("[{:.2} {:.2} n {:.0} v {:.1}]", b.0[0] - c.com[0], b.0[2] - c.com[2], { let n = add(mulk(c.x, b.1[0]), c.z, b.1[2]); n[0].atan2(n[2]) * D }, b.2)); } } }
                let (gv, gw) = (v3(r[e].a, 0x40), dot(v3(r[e].a, 0x50), v3(r[e].a, 0x10)) * D); let (ov, ow) = (c.vel, dot(c.ang, c.y) * D); let own = |v: V3| [dot(v, v3(r[e].a, 0)) * 3.6, dot(v, v3(r[e].a, 0x20)) * 3.6]; let (g, o) = (own(gv), own(ov));
                print!("\n      after 4 beats game {:5.1} {:5.1} turning {gw:6.1} | ours {:5.1} {:5.1} turning {ow:6.1} | {}", g[1], g[0], o[1], o[0], seen.iter().take(5).cloned().collect::<Vec<_>>().join(" ")); all[0] += (g[0] - o[0]).hypot(g[1] - o[1]); all[1] += (gw - ow).abs(); n += 1.; last = i;
            }
            println!(); i += 1;
        }
    }
    println!("hits: {n}, mean error of speed {:.1} km/h, of rotation {:.1} deg/s", all[0] / n, all[1] / n); Ok(true)
}
fn quat(x: V3, y: V3, z: V3) -> [f64; 4] {
    let t = [x[0] - y[1] - z[2], y[1] - x[0] - z[2], z[2] - x[0] - y[1], x[0] + y[1] + z[2]]; let i = (0..4).max_by(|&a, &b| t[a].total_cmp(&t[b])).unwrap(); let s = (t[i] + 1.).max(0.).sqrt() / 2.; let k = 0.25 / s; let (a, b, c) = (y[2] - z[1], z[0] - x[2], x[1] - y[0]); let (d, e, f) = (x[1] + y[0], x[2] + z[0], y[2] + z[1]);
    match i { 0 => [s, d * k, e * k, a * k], 1 => [d * k, s, f * k, b * k], 2 => [e * k, f * k, s, c * k], _ => [a * k, b * k, c * k, s] }
}

/// One beat with the whole state of the car taken from the recording; every result next to that of the game
/// Over a ramp truck in the game and in ours: the same start, pedals and wheel, the truck at the place where the game had it. truck: its place and its axes x, y, z
fn jump(d: &Drive, up: f64, m: &Map, r: &[Beat], truck: &[f64]) -> Res {
    use dsf::traffic::{Deck, Decks}; if truck.len() != 12 { return Err("jump FILE x y z and the axes x, y, z of the truck: 12 numbers".into()); } let t = |i: usize| [truck[i], truck[i + 1], truck[i + 2]]; let deck = Deck::put(add(t(0), t(6), up), t(3), t(6), t(9)); // the game gives the place on the road under the truck, its boxes count from above that
    // from the last beat before the nose reaches the truck: what happened on the way there does not count
    let r = &r[r.iter().position(|b| dot(sub(v3(b.a, 0x30), t(0)), t(9)) > -12.5).ok_or("the game's car never came near the truck")?..];
    let world = World::new(m.collision(|_| true)?); let land = Decks { land: &world, all: vec![deck] }; let mut c = Vehicle::new(d, &land); let mine = pairs(&c, r[0].a); recall(&mut c, r[0].a, r[0].b, &mine); c.q = quat(c.x, c.y, c.z); c.direct = true; let mut far = 0f64; let mut top = [f64::MIN; 2];
    println!("  time | metres behind the truck | height | up m/s | nose up, degrees | turning of the nose, degrees a second | springs front, rear, cm; each time game, ours | apart, m");
    for (i, b) in r.iter().enumerate() {
        let input = Input { gas: fl(b.a, 0xC8).max(0.), brake: fl(b.a, 0xCC).max(0.), steer: -fl(b.a, 0xDC), hand: b.b[0xD0] != 0, boost: false, ram: false }; if i > 0 { c.beat(&land, input); } else { c.forces(input); } for _ in 0..10 { c.go(&land, TICK / 10.); }
        let Some(n) = r.get(i + 1) else { break }; let g = n.a; let (p, z, v, w, x) = (v3(g, 0x30), v3(g, 0x20), v3(g, 0x40), v3(g, 0x50), v3(g, 0)); let gap = len(sub(p, c.pos)); far = far.max(gap); top = [top[0].max(p[1]), top[1].max(c.pos[1])]; let along = |q: V3| dot(sub(q, t(0)), t(9)); let nose = |z: V3| z[1].asin() * D;
        let springs = |f: bool| { let s: Vec<_> = c.wheels.iter().zip(&mine).filter(|w| w.0.front == f).collect(); (s.iter().map(|w| fl(g, at(*w.1, 0xE4))).sum::<f64>() * 50., s.iter().map(|w| w.0.c).sum::<f64>() * 50.) }; let (a, b) = (springs(true), springs(false));
        if i % 2 == 0 && (-14. ..45.).contains(&along(p)) { println!("{:6.2} | {:6.2} {:6.2} | {:6.2} {:6.2} | {:5.2} {:5.2} | {:5.1} {:5.1} | {:6.1} {:6.1} | {:4.0} {:4.0}, {:4.0} {:4.0} | {gap:.2} | beside {:.2} {:.2}", i as f64 * TICK, along(p), along(c.pos), p[1], c.pos[1], v[1], c.vel[1], nose(z), nose(c.z), -dot(w, x) * D, -dot(c.ang, c.x) * D, a.0, a.1, b.0, b.1, dot(sub(p, t(0)), t(3)), dot(sub(c.pos, t(0)), t(3))); }
    }
    println!("highest: game {:.2}, ours {:.2} m; farthest apart {far:.2} m", top[0], top[1]); Ok(true)
}
/// Off a ramp in the game and in ours: a recording of car.step by code/record.py, ours begins with the game's whole state in each of some beats before the car reaches the place x, and drives on with the game's pedals. How far apart after so many beats
fn leap(d: &Drive, m: &Map, file: &[u8], x: f64, beats: usize) -> Res {
    let end = file.iter().position(|b| *b == b'\n').ok_or("not a recording of code/record.py")?; let head = dsf::json::Json::parse(std::str::from_utf8(&file[..end]).map_err(|e| e.to_string())?)?; let word = |p: usize| u32::from_le_bytes(file[p..p + 4].try_into().unwrap());
    let kinds: Vec<(bool, Vec<(String, usize)>)> = head["functions"].arr().iter().map(|f| (f["name"].str() == "car.step", f["fields"].arr().iter().map(|x| (format!("{} {}", x["name"].str(), x["when"].str()), x["size"].f() as usize)).collect())).collect();
    let mut runs: BTreeMap<u32, Vec<Beat>> = BTreeMap::new(); let mut p = end + 1;
    while p + 24 <= file.len() {
        let (step, fields) = kinds.get(word(p) as usize).ok_or("the recording is broken")?; let run = word(p + 12); p += 24; let start = p; p += fields.iter().map(|f| f.1).sum::<usize>(); if p > file.len() { return Err("the recording is cut off".into()); } if !step { continue; }
        let find = |what: &str| { let mut q = start; for (n, size) in fields { if n == what { return Ok(&file[q..q + size]); } q += size; } Err(format!("the recording has no {what}")) }; let l = runs.entry(run).or_default(); l.push(Beat { a: find("this before")?, b: find("this after")?, t: l.len() as f64 * TICK });
    }
    let near: std::collections::HashSet<_> = runs.values().flatten().flat_map(|q| { let p = v3(q.a, 0x30); let (x, z) = cell_key(p[0], p[2]); (-1..2).flat_map(move |i| (-1..2).map(move |j| (x + i, z + j))) }).collect(); let world = World::new(m.collision(|c| near.contains(&cell_key(c.min[0] + 1., c.min[1] + 1.)))?);
    println!("run, beats before | km/h slowest, at the end | highest | turned, degrees | apart at the end, m, each time game, ours"); let (mut n, mut sum, mut worst) = (0., [0f64; 4], 0f64);
    for (run, r) in &runs { let Some(edge) = r.iter().position(|b| v3(b.a, 0x30)[0] < x && len(v3(b.a, 0x40)) > 5.) else { continue }; if edge == 0 || edge + beats >= r.len() || r[edge - 1..=edge + beats].windows(2).any(|q| len(sub(v3(q[1].a, 0x30), v3(q[0].a, 0x30))) > 3.) { continue; }
        for early in 1..=6usize { if early > edge { continue; } let l = &r[edge - early..=edge + beats]; let mut c = Vehicle::new(d, &world); let mine = pairs(&c, l[0].a); recall(&mut c, l[0].a, l[0].b, &mine); c.q = quat(c.x, c.y, c.z); c.direct = true; let nose = |z: V3| z[0].atan2(z[2]) * D; let round = |a: f64| (a + 540.).rem_euclid(360.) - 180.;
            let (mut slow, mut top) = ([f64::MAX; 2], [f64::MIN; 2]); let turn = [nose(v3(l[0].a, 0x20)), c.heading()];
            for (i, b) in l[..l.len() - 1].iter().enumerate() {
                let input = Input { gas: fl(b.a, 0xC8).max(0.), brake: fl(b.a, 0xCC).max(0.), steer: -fl(b.a, 0xDC), hand: b.b[0xD0] != 0, boost: false, ram: false }; if i > 0 { c.beat(&world, input); } else { c.forces(input); } for _ in 0..10 { c.go(&world, TICK / 10.); }
                let g = l[i + 1].a; let (p, v) = (v3(g, 0x30), len(v3(g, 0x40)) * 3.6); slow = [slow[0].min(v), slow[1].min(len(c.vel) * 3.6)]; top = [top[0].max(p[1]), top[1].max(c.pos[1])];
                if std::env::var("LEAP").is_ok() && early == 1 { println!("   {i:3} x {:8.2} {:8.2} y {:5.2} {:5.2} km/h {:5.1} {:5.1} nose {:5.1} {:5.1} lean {:5.1} {:5.1} turning {:?} {:?}", p[0], c.pos[0], p[1], c.pos[1], v, len(c.vel) * 3.6, v3(g, 0x20)[1].asin() * D, c.z[1].asin() * D, v3(g, 0)[1].asin() * D, c.x[1].asin() * D, v3(g, 0x50).map(|x| (x * 100.).round() / 100.), c.ang.map(|x| (x * 100.).round() / 100.)); }
            }
            let g = l[l.len() - 1].a; let turned = [round(nose(v3(g, 0x20)) - turn[0]), round(c.heading() - turn[1])]; let far = len(sub(v3(g, 0x30), c.pos)); let v = [len(v3(g, 0x40)) * 3.6, len(c.vel) * 3.6];
            println!("{run} {early} | {:5.1} {:5.1}  {:5.1} {:5.1} | {:.2} {:.2} | {:5.1} {:5.1} | {far:.2}", slow[0], slow[1], v[0], v[1], top[0], top[1], turned[0], turned[1]); n += 1.; worst = worst.max(far); for (s, x) in sum.iter_mut().zip([v[1] - v[0], top[1] - top[0], round(turned[1] - turned[0]).abs(), far]) { *s += x; }
        } }
    if n == 0. { return Err("no drive in the recording passes that place".into()); } let s = sum.map(|x| x / n); println!("{n} starts, on the average: speed at the end {:+.1} km/h, highest point {:+.2} m, turned differently by {:.1} degrees, {:.2} m apart", s[0], s[1], s[2], s[3]);
    Ok(s[0].abs() < 4.2 && s[1].abs() < 0.2 && s[2] < 8.5 && s[3] < 1. && worst < 2.) // two drives of the game itself end up to 8.3 degrees apart
}
fn beat_by_beat(name: &str, d: &Drive, r: &[Beat], bad: &mut Vec<String>, show: bool) {
    let mut c = Vehicle::new(d, &Flat); let mine = pairs(&c, r[0].a); let mut e: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
    for i in 1..r.len() - 1 {
        let (a, b, next) = (r[i].a, r[i].b, r[i + 1].a); let vel = v3(a, 0x40); if vel[0] == 0. && vel[2] == 0. { continue; }
        let mut err = |k: String, ours: f64, game: f64| e.entry(k).or_default().push(((ours - game).abs(), game.abs()));
        recall(&mut c, a, b, &mine);
        c.forces(Input { gas: fl(a, 0xC8).max(0.), brake: fl(a, 0xCC).max(0.), steer: -fl(a, 0xDC), hand: b[0xD0] != 0, boost: false, ram: false });
        err("balance".into(), c.bal, fl(b, 0xD20)); err("sides".into(), c.side, fl(b, 0xD24)); err("engine".into(), c.rpm, fl(b, 0x174)); err("shaft".into(), c.shaft, fl(b, 0x17C)); err("clutch".into(), c.clutch, fl(b, 0x170)); err("gear".into(), c.gear as f64, gear(b) as f64);
        for (w, &k) in c.wheels.iter().zip(&mine) {
            let end = if w.front { "front" } else { "rear" }; let v = |o| v3(b, at(k, o)); err(format!("wheel speed {end}"), w.rim, fl(b, at(k, 0x134))); err(format!("lock {end}"), w.lock, fl(b, at(k, 0x158))); if !w.touch { continue; }
            let f = add(v(0xC0), v(0xB0), 1.); let fwd = w.fwd.unwrap_or_default(); let turn = |q: V3| dot(q, c.x).atan2(dot(q, c.z)) * D;
            err(format!("spring {end}"), w.out[0], len(v(0xA0))); err(format!("tyre along {end}"), w.out[1], dot(f, v(0x44))); err(format!("tyre side {end}"), w.out[2], dot(f, w.side)); err(format!("direction {end}"), turn(fwd), turn(v(0x44)));
        }
        if r[i + 1].t - r[i].t > 0.06 { continue; }
        let (dv, our) = (sub(v3(next, 0x40), vel), sub(c.vel, vel)); let axes = [c.x, c.y, c.z];
        if show { // the game | ours: change of speed across and along [m/s], turning [deg/s] before and its change, what the pedals became, driven wheels, engine
            let w0 = v3(a, 0x50); let row = |dv: V3, w: V3, m: [f64; 7]| format!("{:7.3}{:7.3} {:7.2} | {:4.2} {:4.2} {:3}{:6.0}{:6.2} |{:7.2} {:5.3}", dot(dv, axes[0]), dot(dv, axes[2]), dot(sub(w, w0), axes[1]) * D, m[0], m[1], m[2], m[3], m[4], m[5], m[6]); let back = mine.iter().zip(&c.wheels).position(|(_, w)| !w.front).unwrap_or(0);
            println!("{i:4}{:7.1}{:7.1}{:7.1} | {} || {}", dot(vel, axes[2]) * 3.6, dot(vel, axes[0]) * 3.6, dot(w0, axes[1]) * D, row(dv, v3(next, 0x50), [fl(b, 0xD4), fl(b, 0xD8), gear(b) as f64, fl(b, 0x174), fl(b, 0x170), fl(b, at(mine[back], 0x134)), fl(b, 0xD20)]), row(our, c.ang, [c.pedal[0], c.pedal[1], c.gear as f64, c.rpm, c.clutch, c.wheels[back].rim, c.bal]));
        }
        if len(sub(dv, our)) < 0.6 { // more is a collision
            for (n, q) in ["side", "up", "forward"].iter().zip(axes) { err(format!("dV {n}"), dot(our, q), dot(dv, q)); }
            if fl(next, 0xA4) == 0. { let (dw, ow) = (sub(v3(next, 0x50), v3(a, 0x50)), sub(c.ang, v3(a, 0x50))); let fly = if c.down < c.wheels.len() { " in the air" } else { "" }; for (n, q) in ["pitch", "turning", "roll"].iter().zip(axes) { err(format!("{n}{fly}"), dot(ow, q) * D * 25., dot(dw, q) * D * 25.); } }
        }
        stand(&mut c, next); c.steer = -fl(b, 0xBC) * RAW;
        for (w, &k) in c.wheels.iter_mut().zip(&mine) { let v = v3(b, at(k, 0xF8)); w.vel = Some(v); w.slide = (fl(b, at(k, 0x128)) - fl(b, at(k, 0x134))).hypot(dot(v, v3(b, at(k, 0x54)))); }
        let slip = dot(c.vel, c.x).atan2(c.speed().abs().max(0.5)); c.steering(slip, TICK); err("steering deg".into(), c.steer * D, -fl(next, 0xBC) * RAW * D);
    }
    println!("\n{name:<22} samples  error: median      90%      97%      99% | usual value (90%)");
    for (k, mut q) in e {
        let n = q.len(); let pick = |q: &[(f64, f64)], p: f64| q[(n - 1).min((n as f64 * p) as usize)]; q.sort_by(|a, b| a.1.total_cmp(&b.1)); let usual = pick(&q, 0.9).1; q.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{k:<22} {n:>6}          {:>9.4}{:>9.4}{:>9.4}{:>9.4} | {usual:.3}", pick(&q, 0.5).0, pick(&q, 0.9).0, pick(&q, 0.97).0, pick(&q, 0.99).0);
        if let Some(l) = LIMITS.iter().find(|l| l.0 == k) { if !(pick(&q, 0.9).0 <= l.1) { bad.push(format!("{name}: {k} {:.4}, limit {}", pick(&q, 0.9).0, l.1)); } }
    }
}
/// Largest error allowed in 90% of the beats
const LIMITS: [(&str, f64); 14] = [("balance", 0.003), ("sides", 0.0001), ("engine", 1.), ("shaft", 1.), ("wheel speed front", 0.02), ("wheel speed rear", 0.02), ("spring front", 0.002), ("spring rear", 0.002), ("tyre along rear", 3.), ("tyre side rear", 3.), ("dV side", 0.008), ("dV forward", 0.006), ("turning", 3.5), ("roll", 10.)];

/// The road under the car of the recording: a plane
struct Plane { x: f64, z: f64, h: f64, n: V3, kind: i32 }
impl Plane { fn at(&self, x: f64, z: f64) -> f64 { self.h - (self.n[0] * (x - self.x) + self.n[2] * (z - self.z)) / self.n[1] } }
impl Land for Plane {
    fn ground(&self, x: f64, z: f64, _: f64) -> Option<Surface> { Some(Surface { h: self.at(x, z), n: self.n, kind: self.kind }) }
    fn known(&self, _: f64, _: f64) -> bool { true }
    fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None }
    fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] }
}

/// Stretches of 1.5 s driven by themselves from a recorded start with the recorded pedals and steering
fn stretches(name: &str, d: &Drive, r: &[Beat]) {
    const N: usize = 37; let mut out: BTreeMap<&str, Vec<[f64; 7]>> = BTreeMap::new(); let vel = |i: usize| v3(r[i].a, 0x40); let z = |i: usize| v3(r[i].a, 0x20);
    let head = |z: V3| z[0].atan2(z[2]); let slip = |v: V3, x: V3, z: V3| dot(v, x).atan2(dot(v, z).abs()); let mine = pairs(&Vehicle::new(d, &Flat), r[0].a); let kinds = |i: usize| (0..4).map(move |k| int(r[i].b, at(k, 0x3C)));
    let mut a = 0; while a + N < r.len() {
        let s = a; a += 8; if len(vel(s)) < 8. { continue; }
        if (s..=s + N).any(|i| int(r[i].b, 0xDB0) < 4 || z(i)[1].abs() > 0.1 || fl(r[i].a, 0x14) < 0.98 || i > s && (len(sub(vel(i), vel(i - 1))) > 1.6 || r[i].t - r[i - 1].t > 0.09)) { continue; }
        let mut road = Plane { x: 0., z: 0., h: 0., n: [0., 1., 0.], kind: 0 };
        let tilt = |road: &mut Plane, i: usize, pos: Option<V3>| { // the plane goes on under the car, tilted as in the recording
            let (x, z) = pos.map_or((0., 0.), |p| (p[0], p[2])); road.h = if pos.is_some() { road.at(x, z) } else { 0. }; road.x = x; road.z = z; road.kind = int(r[i].b, at(1, 0x3C)).max(0);
            let n = mulk((0..4).fold([0.; 3], |s, k| add(s, v3(r[i].a, at(k, 0x2C)), 1.)), 0.25); road.n = if n[1] > 0.5 { norm(n) } else { [0., 1., 0.] };
        };
        let track = |c: &mut Vehicle, i: usize| { for (w, &k) in c.wheels.iter_mut().zip(&mine) { let q = v3(r[i].a, at(k, 0xE8)); w.at[0] = q[0]; w.at[2] = q[2]; w.refp[0] = q[0]; w.refp[2] = q[2]; } // an axle may be bent after a collision
            let help = fl(r[i].a, 0xA4); c.bump = if help > 0. { c.time - 2. + clamp((fl(r[i].a, 0xA0) - 1.) / 0.33 / help, 0., 1.) } else { -9. }; };
        tilt(&mut road, s, None); let mut c = Vehicle::new(d, &road); c.place(&road, [0.; 3], head(z(s)) * 180. / PI); for _ in 0..240 { c.step(&road, Input { brake: 1., ..NONE }); }
        let m = r[s].a; let gear = match int(m, 0x178) { 0 => -1, g => g }; let gas = |i: usize| fl(r[i].b, 0xC8);
        c.vel = vel(s); c.was = c.vel; c.ang = v3(m, 0x50); c.rolling(fl(m, 0x17C) * c.conv, gear); c.steer = -fl(m, 0xBC) * RAW; c.stick = -fl(m, 0xDC); c.bal = fl(m, 0xD20); c.side = fl(m, 0xD24); c.gx = fl(m, 0xD54); c.react = fl(m, 0xD30); c.shoe = [fl(m, 0x84), fl(m, 0x88)]; c.help = fl(m, 0xA4); c.tick = 0.;
        c.rpm = fl(m, 0x174); c.clutch = fl(m, 0x170); c.open = c.clutch < 1. && gas(s) == 0.; track(&mut c, s);
        for (i, &k) in mine.iter().enumerate() {
            let q = c.wheels[i].at; let v = c.vel_at(add(mulk(c.z, q[2]), c.x, q[0])); let turn = if c.wheels[i].front { c.steer } else { 0. }; let (along, across) = (dot(v, c.z), dot(v, c.x)); let side = across * turn.cos() - along * turn.sin(); let f = |o| fl(m, at(k, o));
            let w = &mut c.wheels[i]; w.roll = along * turn.cos() + across * turn.sin(); w.rim = f(0x134); w.slip = side.atan2(w.roll.abs().max(5.)); w.ratio = (w.rim - w.roll) / w.roll.abs().max(1.5); w.slide = side.hypot(w.rim - w.roll); w.vel = Some(v); w.lag = [-f(0x130), f(0x13C)]; w.heat = f(0x140); w.brush = v3(m, at(k, 0x118));
        }
        let (mut game, mut ours) = (0f64, 0f64);
        for i in s..s + N {
            tilt(&mut road, i, Some(c.pos)); track(&mut c, i); let stick = -fl(r[i + 1].a, 0xDC); c.direct = true; c.beat(&road, Input { gas: gas(i), brake: fl(r[i].b, 0xCC), steer: stick, hand: r[i].b[0xD0] != 0, boost: false, ram: false });
            let go = if len(sub(v3(r[i + 1].a, 0x30), v3(r[i].a, 0x30))) / len(vel(i + 1)).max(0.5) < 0.0375 { 1. / 30. } else { 1. / 24. }; for _ in 0..10 { c.go(&road, go / 10.); } // the game shares its frames out like this
            let (g, o) = (slip(vel(i + 1), v3(r[i + 1].a, 0), z(i + 1)), slip(c.vel, c.x, c.z)); if g.abs() > game.abs() { game = g; } if o.abs() > ours.abs() { ours = o; }
        }
        let (yaw, own) = (wrap(head(z(s + N)) - head(z(s))) * D, wrap(head(c.z) - head(z(s))) * D); let (vg, vo) = (len(vel(s + N)) * 3.6, len(c.vel) * 3.6);
        let kind = if (s..=s + N).any(|i| kinds(i).any(|k| ![1, 3, 5, 21].contains(&k))) { "other road" } else if (s..=s + N).any(|i| r[i].b[0xD0] != 0) { "handbrake" } else if game.abs() > 0.35 { "drift" } else if (s..=s + N).any(|i| fl(r[i].a, 0xDC).abs() > 0.3) { "turn" } else { "straight" };
        out.entry(kind).or_default().push([yaw.abs(), own.abs(), (wrap((yaw - own) / D) * D).abs(), game.abs() * D, ours.abs() * D, (game - ours).abs() * D, vo - vg]);
    }
    for (k, q) in out { let m = |i: usize| { let mut a: Vec<f64> = q.iter().map(|r| r[i]).collect(); a.sort_by(f64::total_cmp); a[a.len() / 2] };
        println!("{name:<4} {k:<9} n {} | turned in 1.5 s |game| {} ours {} error {} | top slip game {} ours {} error {} | speed error {}", q.len(), f(m(0), 0), f(m(1), 0), f(m(2), 1), f(m(3), 0), f(m(4), 0), f(m(5), 1), f(m(6), 1)); }
}

/// The road where the wheels of the recorded car touched it, against our own collision data
fn road(name: &str, m: &Map, r: &[Beat], bad: &mut Vec<String>) -> Result<(), String> {
    let near: std::collections::HashSet<_> = r.iter().flat_map(|q| { let p = v3(q.a, 0x30); let (x, z) = cell_key(p[0], p[2]); (-1..2).flat_map(move |i| (-1..2).map(move |j| (x + i, z + j))) }).collect();
    let w = World::new(m.collision(|c| near.contains(&cell_key(c.min[0] + 1., c.min[1] + 1.)))?); let (mut off, mut lean, mut kind, mut none, mut all) = (vec![], vec![], 0, 0, 0);
    for q in r { for k in 0..4 {
        let sort = int(q.b, at(k, 0x3C)); if sort == -2 || fl(q.b, at(k, 0xE4)) <= 0. { continue; } all += 1; let p = v3(q.b, at(k, 0x1C));
        match w.ground(p[0], p[2], p[1] + 0.3) { Some(g) if (g.h - p[1]).abs() < 0.5 => { off.push((g.h - p[1]).abs() * 1000.); lean.push(clamp(dot(g.n, v3(q.b, at(k, 0x2C))), -1., 1.).acos() * D); kind += (g.kind & 127 == sort & 127) as usize; } _ => none += 1 }
    } }
    off.sort_by(f64::total_cmp); lean.sort_by(f64::total_cmp); if off.is_empty() { return Err(format!("{name}: no road under the recording")); } let n = off.len(); let share = 100. * kind as f64 / n as f64;
    println!("{name:<5} road under the wheels: {all} points, missing {none}; height: median {} mm, 90% {}, 99% {}; slope 90% {} deg; same surface {}%", f(off[n / 2], 2), f(off[n * 9 / 10], 2), f(off[n * 99 / 100], 2), f(lean[n * 9 / 10], 2), f(share, 1));
    if off[n * 9 / 10] > 5. || none * 100 > all || share < 99. { bad.push(format!("{name}: road")); } Ok(())
}

fn recorded(drive: &dyn Fn(u32) -> Result<Drive, String>, map: &Map) -> Res {
    let (mut bad, mut done) = (vec![], vec![]);
    for (name, id, file) in [("62", 62, "20261225-014342"), ("62-2", 62, "20261225-022952"), ("276", 276, "20261225-013610")] { // 62-2: a later drive, not used when the formulas were written
        let file = data::logs().join(format!("{file}.dsflog")); let file = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?; let d = drive(id)?; beat_by_beat(name, &d, &beats(&file)?, &mut bad, false); done.push((name, d, file));
    }
    println!("\nStretches of 1.5 s"); for (name, d, file) in &done { stretches(name, d, &beats(file)?); }
    println!(); for (name, _, file) in &done { road(name, map, &beats(file)?, &mut bad)?; }
    for b in &bad { println!("  {b}"); } println!("{}", if bad.is_empty() { "Agrees with the recordings of the game" } else { "DIFFERENCES" }); Ok(bad.is_empty())
}

/// Nine cells in the middle of the city
fn nine(m: &Map) -> Result<Vec<CellData>, String> { let (a, b) = cell_key(-432.667, 2009.081); m.collision(|c| { let (x, z) = cell_key(c.min[0] + 1., c.min[1] + 1.); (x - a).abs() < 2 && (z - b).abs() < 2 }) }

/// Tanner in every car, and everybody else in the cars of the traffic: nothing of him may come out under the car, through the floor, a door or the roof, and his hands reach the wheel
fn legs(game: &std::path::Path, g: &dsf::cars::Garage) -> Res {
    let mut folk = vec![dsf::people::tanner(game)?]; folk.extend(dsf::people::figures(game, 99)?); let mut pairs: Vec<(usize, usize)> = (0..g.list.len()).map(|i| (i, 0)).collect(); for (i, _) in g.list.iter().enumerate().filter(|c| dsf::traffic::MODELS.contains(&c.1.id)) { pairs.extend((1..folk.len()).step_by(3).map(|k| (i, k))); } let one = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
    let all = dsf::jobs::all(pairs.len(), |i| { let (i, who) = pairs[i]; let him = &folk[who]; let id = g.list[i].id; dsf::pack::guarded(&format!("{id} {}", g.list[i].class), || {
        let car = g.load(id, 0)?; let Some(seat) = car.seat() else { return Ok(None) }; let m = dsf::people::sit(him, &one, &seat, 0.); let (mut deep, mut far, mut knee) = (9f64, -9f64, -9f64); let mut crown = -9f64; let mut limbs = vec![]; let mut soles = vec![];
        for v in him.verts.iter().filter(|v| v.3[0] >= 8 || v.3[0] == 0) { let p = v.0.map(|x| x as f64); let at = |k: usize| { let m = &m[v.3[k] as usize]; [0, 1, 2].map(|c| m[c] * p[0] + m[c + 4] * p[1] + m[c + 8] * p[2] + m[c + 12]) }; let s = v.4 as f64 / 255.; let q = add(mulk(at(0), s), at(1), 1. - s); if v.3[0] == 0 { soles.push(q); continue; } if v.3[0] < 10 { crown = crown.max(q[1]); continue; } if [12, 15].contains(&v.3[0]) { deep = deep.min(q[1]); } far = far.max(q[2]); knee = knee.max(q[1]); limbs.push(q); if [12, 15].contains(&v.3[0]) { soles.push(q); } }
        // the lowest sheet of the car over the shoes: what is under it is seen from outside
        soles.sort_by(|a, b| a[1].total_cmp(&b[1])); let out = soles.iter().step_by(soles.len() / 40 + 1).filter_map(|q| Some(q[1] - car.layers(q[0], q[2]).last()?)).fold(9f64, f64::min);
        Ok(Some((seat.floor - car.seats[0].map_or(0., |s| s[1]), seat.front - seat.at[2], deep - seat.floor, far - seat.front, knee - (seat.rim.mid[1] - seat.rim.r), out, limbs.iter().step_by(limbs.len() / 60 + 1).filter_map(|q| { let l = car.across(q[1], q[2]); Some((l.first()? - q[0]).min(q[0] - l.last()?)) }).fold(9f64, f64::min), crown - seat.roof, [4, 7].map(|k| len(sub([0, 1, 2].map(|c| { let p = him.bones[k].1; m[k][c] * p[0] + m[k][c + 4] * p[1] + m[k][c + 8] * p[2] + m[k][c + 12] }), seat.rim.mid)) - seat.rim.r), seat.at[1] - car.seats[0].map_or(0., |s| s[1]))))
    }) }); let mut bad = 0; let mut n = 0; let mut worst = [9f64, 9.];
    for ((i, who), r) in pairs.iter().map(|p| (&g.list[p.0], p.1)).zip(&all) { match r { Ok(Some(q)) => { n += 1; worst = [worst[0].min(q.2), worst[1].min(q.5)]; let wrong = q.2 < -0.02 || q.3 > 0.03 || q.5 < 0. || q.7 > 0.01 || q.6 < 0. || q.8.iter().any(|d| *d > 0.12); bad += wrong as usize; if wrong { println!("{} {}, person {who}: floor {:.2}, room {:.2}; shoes over the floor {:.3}, past the front {:.3}, knees over the lower rim {:.3}, over the belly {:.3}, head over the roof {:.3}, wrists from the rim {:.3?}, raised {:.2}, inside the doors {:.3}", i.id, i.class, q.0, q.1, q.2, q.3, q.4, q.5, q.7, q.8, q.9, q.6); } } Ok(None) => {} Err(e) => { bad += 1; println!("{e}"); } } }
    println!("legs: {n} drivers, {bad} with something outside; lowest over the floor {:.3} m, over the belly {:.3} m", worst[0], worst[1]); Ok(bad == 0 && n > 100)
}

/// Every car: ten seconds of full gas, then turning and braking, on a flat plane
fn cars(g: &dsf::cars::Garage) -> Res {
    let all = dsf::jobs::all(g.list.len(), |i| { let id = g.list[i].id; let go = || -> Result<(usize, usize, f64, f64), String> {
        let car = g.load(id, 0)?; let mut c = Vehicle::new(&car.drive, &Flat); run(&mut c, &Flat, 12., |t| Input { gas: (t > 1.) as i32 as f64, ..NONE }, |_, _| {}); let fast = c.speed() * 3.6; run(&mut c, &Flat, 6., |t| Input { steer: 1., brake: (t > 3.) as i32 as f64, ..NONE }, |_, _| {});
        if !c.pos.iter().chain(&c.vel).all(|v| v.is_finite()) { return Err("NaN".into()); } if c.pos[1].abs() > 3. || c.y[1] < 0.5 { return Err(format!("lies on its side or flew away: height {}, upright {}", f(c.pos[1], 1), f(c.y[1], 2))); } Ok((car.drive.wheels.len(), c.gears.len(), fast, c.speed() * 3.6))
    }; dsf::pack::guarded(&format!("{id} {}", g.list[i].class), go) });
    let bad: Vec<&String> = all.iter().filter_map(|r| r.as_ref().err()).collect(); let good: Vec<_> = g.list.iter().zip(&all).filter_map(|(i, r)| r.as_ref().ok().map(|r| (i, r))).collect(); let slow: Vec<String> = good.iter().filter(|q| q.1.2 < 30.).map(|q| format!("{} {}", q.0.id, q.0.class)).collect();
    println!("cars: {} of {} drive, fastest after 11 s {} km/h; on 6 wheels: {}; almost standing (trailers): {}", good.len(), all.len(), f(good.iter().map(|q| q.1.2).fold(0., f64::max), 0), good.iter().filter(|q| q.1.0 == 6).count(), if slow.is_empty() { "none".into() } else { slow.join(", ") });
    for b in &bad { println!("  {b}"); } Ok(bad.is_empty())
}

/// Files for check_data.py: every number as it goes to the graphics card and to the physics
/// Without the needles of the instruments: the Python parsers leave them out
fn dump(g: &dsf::cars::Garage, m: &Map, dir: &str, step: usize) -> Res {
    if dir.is_empty() { return Err("dump: the folder for the files is missing".into()); } use dsf::{gpu::bytes, map::Shells}; let dir = std::path::Path::new(dir); std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; let save = |n: String, b: Vec<u8>| std::fs::write(dir.join(&n), b).map_err(|e| format!("{n}: {e}")); let one = |b: &mut Vec<u8>, x: &[u8]| { b.extend((x.len() as u32).to_le_bytes()); b.extend(x); };
    let words = |v: &[f64]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(); let step = step.max(1);
    for r in dsf::jobs::all(g.list.len().div_ceil(step), |i| -> Result<(), String> {
        let id = g.list[i * step].id; let c = g.load(id, dsf::cars::ALL)?; let mut b = vec![]; let d = &c.drive; one(&mut b, &words(&d.params)); one(&mut b, &words(&d.wheels.iter().flat_map(|w| [w.0[0], w.0[1], w.0[2], w.1]).chain([d.hub_y]).chain(d.min).chain(d.max).collect::<Vec<_>>()));
        one(&mut b, &words(&c.paints.iter().flat_map(|p| p.c2.into_iter().chain(p.c3).chain([p.power, p.bias, p.reflect, p.reflect_power, p.sheen, p.sheen_power])).collect::<Vec<_>>())); let bare: Vec<(&dsf::cars::Material, Vec<f32>)> = c.materials.iter().map(|m| (m, m.verts.chunks_exact(27).enumerate().filter(|(i, _)| !m.bend.get(i * 3).is_some_and(|b| dsf::cars::needle(b.part) && !dsf::wipers::on(&c.gauges, b.part))).flat_map(|(_, t)| t).copied().collect())).filter(|m: &(_, Vec<f32>)| !m.1.is_empty()).collect(); one(&mut b, &(bare.len() as u32).to_le_bytes());
        for (m, verts) in &bare {
            one(&mut b, format!("{}|{:?}|{:?}|{}|{}|{:?}", m.name, m.kind, m.mask, m.packed, m.inside, m.groups).as_bytes()); one(&mut b, &words(&[m.spec, m.spec_power, m.reflect, m.f0, m.fresnel, m.colour[0], m.colour[1], m.colour[2]])); one(&mut b, bytes(verts));
            match m.tex { Some(t) => { let p = c.textures[t].1.rgba()?; one(&mut b, &bytes(&[p.w as u32, p.h as u32]).iter().copied().chain(p.px).collect::<Vec<u8>>()); } None => one(&mut b, &[]) }
        }
        save(format!("car-{id}"), b)
    }) { r?; }
    for r in dsf::jobs::all(m.cells.iter().filter(|c| !c.lone).count().div_ceil(step), |i| -> Result<(), String> {
        let n = i * step; let c = &m.cells[n]; let mut b = vec![]; one(&mut b, &words(&c.min));
        for q in [m.detail(n)?, m.plain(n, Shells::All)?] { one(&mut b, &q.groups.iter().flat_map(|g| m.materials[g.material].uid.to_le_bytes().into_iter().chain((g.first as u32).to_le_bytes()).chain((g.count as u32).to_le_bytes())).collect::<Vec<u8>>()); one(&mut b, &q.verts); one(&mut b, bytes(&q.index)); }
        save(format!("cell-{}", c.name), b)
    }) { r?; }
    let mut b = vec![]; for q in m.materials.iter().filter(|q| q.light != dsf::map::light::FAR) { let v = |n: &str, or| q.four(n, or); one(&mut b, format!("{:016x}|{}|{}|{}", q.uid, q.path, q.light, q.leaf).as_bytes());
        one(&mut b, &words(&[q.number("g_hAlphaTestRefValue", -1.), q.blend() as i32 as f64, q.atlas() as i32 as f64, q.number("g_hSpecularPower", 0.)].into_iter().chain(v("g_vecClosedupDetailedMapParams", [1., 1., 1., 0.])).chain(v("g_vec3LinesTint", [1.; 4])).collect::<Vec<_>>())); } save("materials".into(), b)?;
    for c in m.collision(|_| true)?.iter().step_by(step) { let mut b = vec![]; one(&mut b, &words(&c.min)); one(&mut b, &c.terrain); one(&mut b, &words(c.boxes.concat().as_slice())); save(format!("collision-{}-{}", c.min[0], c.min[1]), b)?; }
    println!("saved: every {step}. of {} cars and {} cells", g.list.len(), m.cells.len()); Ok(true)
}

/// Files for hd.py: the textures as they are in the game and list.tsv: number, where from, kind of use, smallest alpha that is drawn, which material
fn sheets(g: &dsf::cars::Garage, m: &Map, dir: &str, only: &str) -> Res {
    let dir = std::path::Path::new(dir); std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; let mut list: BTreeMap<u64, [String; 4]> = BTreeMap::new(); let save = |u: u64, d: &dsf::pack::Dds| std::fs::write(dir.join(format!("{u:016x}.dds")), &d.bytes).map_err(|e| e.to_string());
    for q in m.materials.iter().filter(|q| q.light != dsf::map::light::FAR && q.path.contains(only)) { if !only.is_empty() { println!("{} light {} leaf {} atlas {}", q.path, q.light, q.leaf, q.atlas()); } for (k, slot) in dsf::city::SLOTS.iter().enumerate() { let u = q.texture(slot); let Some(e) = m.textures.get(&u) else { continue }; let cut = q.number("g_hAlphaTestRefValue", -1.);
        let l = list.entry(u).or_insert_with(|| ["city".into(), String::new(), String::new(), q.path.clone()]); if l[1].is_empty() { save(u, &m.texture(*e)?)?; } for (i, x) in [(1, format!("{k}{}{}{}", if q.leaf { "l" } else { "" }, if q.blend() { "b" } else { "" }, if q.atlas() { "a" } else { "" })), (2, format!("{cut}"))] { if !l[i].split(' ').any(|y| y == x) { if !l[i].is_empty() { l[i].push(' '); } l[i] += &x; } } } }
    if !only.is_empty() { return Ok(true); } for r in dsf::jobs::all(g.list.len(), |i| g.load(g.list[i].id, dsf::cars::ALL)) { let c = r?; for (i, (u, d)) in c.textures.iter().enumerate() { if list.contains_key(u) { continue; } save(*u, d)?; let q: Vec<&dsf::cars::Material> = c.materials.iter().filter(|q| q.tex == Some(i)).collect();
        list.insert(*u, ["car".into(), (if q.iter().any(|q| q.packed) { "channels" } else { "picture" }).into(), String::new(), q[0].name.clone()]); } }
    let text: String = list.iter().map(|(u, l)| format!("{u:016x}\t{}\n", l.join("\t"))).collect(); std::fs::write(dir.join("list.tsv"), text).map_err(|e| e.to_string())?; println!("textures: {}", list.len()); Ok(true)
}

/// The file with the two looks: read back as written, and one from before them is all modern
fn looks() -> bool {
    use dsf::render::{Looks, Style}; let mut a = Looks::new(); a.change(Style { auto: false, edges: 0, sync: 2, lag: false, ..a.style() }); a.now = 0; a.change(Style { film: 1, ..a.style() }); let mut b = Looks::new(); b.read(&a.text());
    let mut old = Looks::new(); old.read(&Style { paths: true, mood: 3, ..Style::new() }.text()); let new = Looks::new();
    let ok = [a == b, a.all[2].edges == 0 && a.all[0].edges == 1, a.all[2].sync == 2 && a.all[0].sync == 2, old.now == 2 && old.style().paths && old.all[0] == new.all[0]]; println!("looks: {}", if ok.iter().all(|x| *x) { "written and read back the same".into() } else { format!("{ok:?}") }); ok.iter().all(|x| *x)
}
/// Into the barriers of the motorways from every lane at 108 km/h: they must stop the car, not lift it onto themselves. How often it comes higher than 0.9 m above the road
fn barriers(d: &Drive, w: &World, r: &dsf::roads::Roads) -> bool {
    let (mut hits, mut high) = (0, 0);
    for (i, q) in r.roads.iter().enumerate().filter(|q| q.1.name.contains("highway") && r.drives(q.0 as u32)) { let mut s = 20.; while s < q.long - 20. { for l in r.lanes(i as u32, s).iter().filter(|l| matches!(l.way, 1 | 2)) { for a in [-30f64, -10., 10., 30.] {
        let (p, t) = r.beside(i as u32, s, l.mid); let mut c = Vehicle::new(d, w); c.place(w, p, t[0].atan2(t[2]) * D + a + if l.way == 1 { 0. } else { 180. }); if (c.pos[1] - p[1]).abs() > 1.2 { continue; } c.vel = mulk(c.z, 30.); let (mut hit, mut top) = (false, 0f64);
        for _ in 0..360 { c.step(w, Input { gas: 1., ..NONE }); hit |= !c.blows.is_empty(); if hit { let mut g = 99f64; w.surfaces(c.pos[0], c.pos[2], |q| if q.kind != 64 && q.h < c.pos[1] + 0.3 { g = g.min(c.pos[1] - q.h); }); if g < 5. { top = top.max(g); } } if c.rescues > 0 { break; } } hits += hit as usize; high += (top > 0.9) as usize;
    } } s += 200.; } }
    println!("barriers: {hits} hits, {high} times lifted"); hits > 1000 && high * 50 < hits
}
/// Do the roads fit together, do they lie on the ground, and does the traffic flow: nobody may stand for ever, leave the ground or drive through another
/// Nobody travels with the bumper: a car drives along a pavement into one person at 1, 2, 3, 15 and 40 m/s, 60 pictures a second (after Timmy's probe, ../ReDSF-timmy4/avoid_probe.rs).
/// The game only ever moves people aside (`docs/WORLD.md`, "How people give way"); counted is how far he goes the car's way while he is just ahead of it, and how often he is inside it
fn bumper(game: &std::path::Path, world: &World, r: &dsf::roads::Roads) -> Res {
    use dsf::{people::*, traffic::Thing}; let folk = figures(game, 12)?; let p = [-1000., world.ground(-1000., 976.9, 1e4).map_or(0., |g| g.h), 976.9];
    let me = Thing { at: p, z: [0., 0., 1.], long: 2.4, wide: 1., vel: [0.; 3] }; let mut c = Crowd::new(r, &folk.iter().collect::<Vec<_>>(), FULL, Density::read(game).ok()); c.hub = Some(p); c.fill(r, world, me);
    let seed = c.all.iter().find(|w| len(sub(w.pos, p)) > 12. && len(sub(w.pos, p)) < 80.).ok_or("bumper: nobody to walk into")?.clone(); let mut good = true; let mut said = vec![];
    for speed in [1f64, 2., 3., 15., 40.] {
        c.all = vec![seed.clone()]; c.most = 1; c.hub = Some(seed.pos); let d = mulk(seed.z, -1.); let side = [d[2], 0., -d[0]]; let start = add(seed.pos, d, -10.); let dt = 1. / 60.; let (mut last, mut carried, mut inside) = (seed.pos, 0f64, 0);
        for i in 0..(14. / speed / dt).ceil() as usize {
            let car = Thing { at: add(add(start, d, i as f64 * dt * speed), [0., 0.5, 0.], 1.), z: d, vel: mulk(d, speed), long: 2.4, wide: 1. }; c.step(r, world, car, &[], &|_| true, dt);
            let Some(w) = c.all.iter().find(|w| w.id == seed.id) else { break }; let q = sub(w.pos, car.at); let (a, b) = (dot(q, d), dot(q, side)); let went = dot(sub(w.pos, last), d); last = w.pos;
            if a.abs() < 2.4 && b.abs() < 1. && q[1].abs() < 2. { inside += 1; } if a > 2. && a < 3.8 && b.abs() < 1.5 && went > 0. { carried += went; }
        }
        good &= carried < 2. && inside == 0; said.push(format!("{speed} m/s: {carried:.1} m along, inside {inside}"));
    }
    println!("bumper: {}", said.join(", ")); Ok(good)
}
fn roads_(game: &std::path::Path, g: &dsf::cars::Garage, map: &Map, file: &str) -> Res {
    use dsf::{roads::*, traffic::*}; let t = Instant::now(); let r = Roads::read(game)?; let read = t.elapsed().as_secs_f64(); let n = r.roads.len() as u32; let long: f64 = (0..n).filter(|i| r.drives(*i)).map(|i| r.roads[i as usize].long).sum(); let end = |i: u32, e: u8| r.at(i, if e == 0 { 0. } else { r.roads[i as usize].long }).0;
    let mut gaps: Vec<f64> = vec![]; for i in 0..n { for e in 0..2u8 { for q in &r.roads[i as usize].plain[e as usize] { gaps.push(len(sub(end(i, e), end(q.0, q.1)))); } } } gaps.sort_by(f64::total_cmp); let dead = (0..n).filter(|i| r.drives(*i)).flat_map(|i| [(i, 0u8), (i, 1)]).filter(|(i, e)| r.lane(*i, if *e == 0 { 1. } else { r.roads[*i as usize].long - 1. }, if *e == 0 { 2 } else { 1 }, 0.).is_some() && r.ways(*i, *e).is_empty()).count();
    let world = World::new(map.collision(|_| true)?); let mut off = vec![]; let mut asphalt = 0; for i in (0..n).filter(|i| r.drives(*i)) { let mut s = 5.; while s < r.roads[i as usize].long { for l in r.lanes(i, s).iter().filter(|l| matches!(l.way, 1 | 2)) { let p = r.beside(i, s, l.mid).0; if let Some(q) = world.ground(p[0], p[2], p[1] + 2.) { off.push((q.h - p[1]).abs()); asphalt += (q.kind == 5) as usize; } else { off.push(99.); } } s += 40.; } } off.sort_by(f64::total_cmp);
    // people walk beside the road: is there pavement where the file says, and is it not there when left and right are swapped
    let side = |k: f64| { let (mut yes, mut all) = (0, 0); for i in (0..n).filter(|i| r.drives(*i)) { let s = r.roads[i as usize].long / 2.; let l = r.lanes(i, s); let sum: f64 = l.iter().filter(|l| l.way == 3).map(|l| l.mid).sum(); if sum.abs() < 2. { continue; } for l in l.iter().filter(|l| l.way == 3) { let p = r.beside(i, s, l.mid * k).0; all += 1; yes += world.ground(p[0], p[2], p[1] + 2.).is_some_and(|g| g.kind == 21) as usize; } } yes as f64 * 100. / (all as f64).max(1.) }; println!("lopsided roads: people on the pavement {:.1} %, with left and right swapped {:.1} %", side(1.), side(-1.));
    let mut kinds: std::collections::BTreeMap<i32, usize> = Default::default(); for i in 0..n { let s = r.roads[i as usize].long / 2.; for l in r.lanes(i, s).iter().filter(|l| l.way == 3) { let p = r.beside(i, s, l.mid).0; *kinds.entry(world.ground(p[0], p[2], p[1] + 2.).map_or(-1, |g| g.kind)).or_default() += 1; } } println!("ground under the lanes for people (kind: how many): {kinds:?}; how wide: {:?}", { let mut w: std::collections::BTreeMap<i32, usize> = Default::default(); for i in 0..n { for l in r.lanes(i, 1.).iter().filter(|l| l.way == 3) { *w.entry((l.wide * 10.).round() as i32).or_default() += 1; } } w });
    println!("{n} roads read in {read:.2} s, {:.0} km for cars; gap to the next road: median {:.2} m, 95 % {:.1} m; ends without a way on: {dead}", long / 1000., gaps[gaps.len() / 2], gaps[gaps.len() * 95 / 100]); println!("lanes above the ground: median {:.3} m, 95 % {:.2} m, on asphalt {:.1} %", off[off.len() / 2], off[off.len() * 95 / 100], asphalt as f64 * 100. / off.len() as f64);
    let sizes: Vec<Size> = MODELS.iter().map(|m| Ok(size(&g.load(*m, 0)?.drive))).collect::<Result<_, String>>()?; let mut good = true; let mut dots = vec![];
    let mut changes = [0; 2]; for (name, x, z) in [("downtown", -432., 2009.), ("freeway", -1706., -4090.), ("Golden Gate", -3045., -978.), ("hills", -4264., 1248.), ("ramp", -972., 1324.)] {
        let h = world.ground(x, z, 1e4).map_or(0., |g| g.h); let far = Thing { at: [x, h + 15., z], long: 2., wide: 1., z: [0., 0., 1.], vel: [0.; 3] }; let mut t = Traffic::new(sizes.clone(), vec![1; sizes.len()], std::env::args().skip_while(|a| a != "--cars").nth(1).and_then(|n| n.parse().ok()).unwrap_or(40)); t.fill(&r, &world, far); let begun = t.cars.len(); let clock = Instant::now(); let mut stood = std::collections::HashMap::new(); let (mut longest, mut inside, mut loose, mut speed, mut count) = (0f64, 0, 0, 0., 0.);
        for k in 0..120 * 60 { t.step(&r, &world, far, &[], &|_| false, 1. / 60.); for c in &t.cars { let q = stood.entry(c.id).or_insert(0f64); if c.speed < 0.3 { *q += 1. / 60.; longest = longest.max(*q); } else { *q = 0.; } speed += c.speed; count += 1.; }
            if k % 6 == 0 { loose = loose.max(t.cars.iter().filter(|c| c.loose()).count()); for i in 0..t.cars.len() { for j in 0..i { let (a, b) = (&t.cars[i], &t.cars[j]); if len(sub(a.pos, b.pos)) < 8. && (a.pos[1] - b.pos[1]).abs() < 2. && overlap(&a.hull(), &b.hull()).is_some_and(|o| o.depth > 0.25) { inside += 1; } } } if name == "downtown" { dots.extend(t.cars.iter().map(|c| c.pos)); } } }
        for c in &t.cars { if stood.get(&c.id).is_some_and(|s| *s > 45.) { println!("  stands: {}", c.tell()); for q in t.cars.iter().filter(|q| q.id != c.id && len(sub(q.pos, c.pos)) < 25.) { println!("      near: {}", q.tell()); } } }
        // every car is thrown across the road at 108 km/h: how often is the middle of one inside a building or a wall. Deeper than 1 m is the place behind a wall, which leans over it
        let ms = clock.elapsed().as_secs_f64() * 1e3 / 7200.; let (mut through, mut fell) = (0, 0); for (i, c) in t.cars.iter_mut().enumerate() { let j = mulk(c.x, if i % 2 == 0 { 30. } else { -30. } * c.size.mass); let at = add(c.pos, c.z, 0.5); c.push(at, j); }
        for _ in 0..180 { t.step(&r, &world, far, &[], &|_| true, 1. / 60.); for c in t.cars.iter().filter(|c| c.loose()) { let (p, y) = (c.pos, c.pos[1] + 0.5); through += (world.wall(p[0], y, p[2]).is_some_and(|w| w.solid || w.depth < 1.) || world.solids(p[0], p[2], 1.).iter().any(|b| b.column(p[0], p[2]).is_some_and(|(lo, hi)| hi > y && lo < y + 0.5))) as usize; fell += world.ground(p[0], p[2], y + 1.).is_none() as usize; } }
        for k in 0..2 { changes[k] += t.changes[k]; } println!("{name:12} lanes changed {}, to overtake {}", t.changes[0], t.changes[1]); println!("{name:12} thrown at the walls: moments inside one {through}, without ground {fell}"); good &= through + fell == 0;
        // the lights take 26 s in turns and a queue may need two greens: a minute is no jam yet
        println!("{name:12} {begun:2} -> {:2} cars, mean {:4.1} km/h, longest stop {longest:5.1} s, into one another {inside}, pushed off {loose}, {ms:.3} ms a step", t.cars.len(), speed / count * 3.6); good &= t.cars.len() > 15 && speed / count > 2.5 && longest < 60. && inside < 60;
    }
    good &= changes[1] > 20;
    // the player stands in the way: the others go round and do not touch
    let (mut round, mut touched, mut held, mut tried) = (0, 0, 0f64, 0); for i in (0..n).filter(|i| { let q = &r.roads[*i as usize]; let p = r.at(*i, q.long / 2.).0; q.long > 200. && (p[0] + 400.).hypot(p[2] - 2000.) < 900. && r.lanes(*i, q.long / 2.).iter().filter(|l| l.way == 1 && l.wide > 2.4).count() > 1 }).take(8) {
        let s = r.roads[i as usize].long / 2.; let l = *r.lanes(i, s).iter().find(|l| l.way == 1 && l.wide > 2.4).unwrap(); let (p, z) = r.beside(i, s, l.mid); let me = Thing { at: p, long: 2.4, wide: 0.95, z, vel: [0.; 3] }; let mut t = Traffic::new(sizes.clone(), vec![1; sizes.len()], 40); t.fill(&r, &world, me); tried += 1; let x = right(z); let c = |a: f64, b: f64| { let q = add(add(p, x, a), z, b); [q[0], q[2]] }; let own = hull(vec![c(-0.95, -2.4), c(0.95, -2.4), c(0.95, 2.4), c(-0.95, 2.4)]);
        let mut behind = std::collections::HashSet::new(); for _ in 0..60 * 60 { t.step(&r, &world, me, &[], &|_| false, 1. / 60.); for c in t.cars.iter().filter(|c| (c.pos[1] - p[1]).abs() < 3. && dot(c.z, z) > 0.8) { let (a, b) = r.along(i, s, c.pos); if (b - l.mid).abs() < 1. && a > s - 60. && a < s - 4. { behind.insert(c.id); if a > s - 16. { if std::env::var("DSF_WAIT").is_ok() && c.tell().split("hold ").nth(1).is_some_and(|h| ["12.0","20.0","28.0","36.0"].iter().any(|k| h.starts_with(k))) { println!("   lane {i} d {:.1} {}", a - s, c.tell()); } held = held.max(c.tell().split("hold ").nth(1).and_then(|h| h.split(' ').next()).and_then(|h| h.parse().ok()).unwrap_or(0.)); } } if a > s + 6. && a < s + 60. && behind.remove(&c.id) { round += 1; } touched += overlap(&c.hull(), &own).is_some_and(|o| o.depth > 0.1) as usize; } } }
    println!("standing in the way on {tried} streets: {round} went round, touched in {touched} moments, longest wait behind {held:.0} s"); good &= round > 5 && touched == 0;
    for (name, aside, turned) in [("between two lanes", 0.5, 0.), ("across the street", 0.5, 1.4), ("across its middle", -0.2, 1.4)] {
        let (mut round, mut touched, mut tried, mut sounded, mut jam) = (0, 0, 0, 0, 0); for i in (0..n).filter(|i| { let q = &r.roads[*i as usize]; let p = r.at(*i, q.long / 2.).0; q.long > 200. && (p[0] + 400.).hypot(p[2] - 2000.) < 900. && r.lanes(*i, q.long / 2.).iter().filter(|l| l.way == 1 && l.wide > 2.4).count() > 1 }).take(4) {
            let s = r.roads[i as usize].long / 2.; let l: Vec<_> = r.lanes(i, s).iter().filter(|l| l.way == 1 && l.wide > 2.4).map(|l| l.mid).collect(); let (lo, hi) = (l.iter().copied().fold(f64::MAX, f64::min), l.iter().copied().fold(f64::MIN, f64::max)); let (p, z) = r.beside(i, s, lo + (hi - lo) * aside); let x = right(z); let (c, e) = (f64::cos(turned), f64::sin(turned)); let z2 = add(mulk(z, c), x, e); let x2 = right(z2); let me = Thing { at: p, long: 2.4, wide: 0.95, z: z2, vel: [0.; 3] }; let k = |a: f64, b: f64| { let q = add(add(p, x2, a), z2, b); [q[0], q[2]] }; let own = hull(vec![k(-0.95, -2.4), k(0.95, -2.4), k(0.95, 2.4), k(-0.95, 2.4)]);
            let mut t = Traffic::new(sizes.clone(), vec![1; sizes.len()], 50); t.fill(&r, &world, me); tried += 1; let (mut behind, mut horns) = (std::collections::HashSet::new(), std::collections::HashSet::new()); for _ in 0..60 * 50 { t.step(&r, &world, me, &[], &|_| false, 1. / 60.); for c in t.cars.iter().filter(|c| (c.pos[1] - p[1]).abs() < 3. && dot(c.z, z) > 0.6) { let (a, _) = r.along(i, s, c.pos); let d = a - s; if d < -4. && d > -50. { behind.insert(c.id); } if c.horn { horns.insert(c.id); } if std::env::var("DSF_WAIT").is_ok() && d < 0. && d > -16. { let h: f64 = c.tell().split("hold ").nth(1).and_then(|h| h.split(' ').next()).and_then(|h| h.parse().ok()).unwrap_or(0.); if h > 12. && (h * 60.) as i64 % 240 == 0 { println!("   {name} street {i} d {d:.1} {}", c.tell()); } } if d > 8. && d < 60. && behind.remove(&c.id) { round += 1; } touched += overlap(&c.hull(), &own).is_some_and(|o| o.depth > 0.1) as usize; } } sounded += horns.len(); jam += behind.len();
        }
        println!("standing {name} on {tried} streets: {round} went past, {sounded} sounded the horn, {jam} still behind, touched in {touched} moments"); good &= round * 2 > jam * 3 && touched == 0;
    }
    // cars that are hit drive on, and the player who cuts in from the side is braked for. In the game a car that was hit drives again after a second
    { let start = Thing { at: r.at(0, 5.).0, long: 2.4, wide: 0.95, z: [0., 0., 1.], vel: [0.; 3] }; let far = Thing { at: [-400., 40., 2000.], ..start }; let mut t = Traffic::new(sizes.clone(), vec![1; sizes.len()], 60); t.fill(&r, &world, far); let away = Thing { at: add(far.at, [0., 60., 0.], 1.), ..far }; for _ in 0..5 * 60 { t.step(&r, &world, away, &[], &|_| false, 1. / 60.); }
      let hit: Vec<u64> = t.cars.iter().filter(|c| c.speed > 5.).map(|c| c.id).collect(); for (i, c) in t.cars.iter_mut().filter(|c| hit.contains(&c.id)).enumerate() { let a = i as f64 * 0.9; let to = add(mulk(c.z, a.cos()), right(c.z), a.sin()); let at = add(add(c.pos, c.z, -2. * a.cos()), right(c.z), -0.9 * a.sin()); c.push(at, mulk(to, c.size.mass * (2. + (i % 4) as f64 * 2.))); }
      let mut still = vec![]; for k in 1..=15 * 60 { t.step(&r, &world, away, &[], &|_| true, 1. / 60.); if [2, 5, 15].contains(&(k / 60)) && k % 60 == 0 { let all: Vec<_> = t.cars.iter().filter(|c| hit.contains(&c.id)).collect(); still.push((all.iter().filter(|c| c.loose()).count(), all.iter().map(|c| c.speed).sum::<f64>() / all.len().max(1) as f64 * 3.6)); } }
      println!("{} cars hit at 2 to 8 m/s: off the road after 2, 5 and 15 s {:?}, mean km/h {:.0?}", hit.len(), still.iter().map(|q| q.0).collect::<Vec<_>>(), still.iter().map(|q| q.1).collect::<Vec<_>>()); good &= hit.len() > 20 && still[0].0 * 2 < hit.len() && still[2].0 * 12 < hit.len();
      let (mut tried, mut hits, mut hard) = (0, 0, 0f64); for d in [16., 24., 34.] { let mut t = Traffic::new(sizes.clone(), vec![1; sizes.len()], 60); t.fill(&r, &world, far); for _ in 0..5 * 60 { t.step(&r, &world, away, &[], &|_| false, 1. / 60.); } let some: Vec<u64> = t.cars.iter().filter(|c| c.speed > 8. && c.speed < 16. && c.tell().contains("road")).map(|c| c.id).take(12).collect();
        for id in some { let mut u = Traffic::new(sizes.clone(), vec![1; sizes.len()], 0); let Some(c) = t.cars.iter().find(|c| c.id == id) else { continue }; u.cars.push(c.clone()); let (z, x) = (c.z, right(c.z)); let at = add(add(c.pos, z, d + 2.4), x, 7.); tried += 1; let (mut met, mut was) = (false, c.speed); for k in 0..4 * 60 { let s = k as f64 / 60.; let go = s < 1.75; let me = Thing { at: add(at, x, -4. * s.min(1.75)), long: 2.4, wide: 0.95, z: mulk(x, -1.), vel: if go { mulk(x, -4.) } else { [0.; 3] } }; u.step(&r, &world, me, &[], &|_| true, 1. / 60.); let Some(c) = u.cars.first() else { break }; hard = hard.max((was - c.speed) * 60.); was = c.speed; let c4 = |a: f64, b: f64| { let q = add(add(me.at, right(me.z), a), me.z, b); [q[0], q[2]] }; met |= overlap(&c.hull(), &hull(vec![c4(-0.95, -2.4), c4(0.95, -2.4), c4(0.95, 2.4), c4(-0.95, 2.4)])).is_some_and(|o| o.depth > 0.1); } hits += met as usize; } }
      println!("the player cuts in 16, 24 and 34 m ahead: {tried} tries, {hits} run into him, hardest braking {hard:.1} m/s²"); good &= tried > 15 && hits * 6 < tried; }
    // which side of the road somebody drives on, for the horns of the others
    let (mut right_side, mut wrong_side, mut lanes) = (0, 0, 0); for i in 0..n { let s = r.roads[i as usize].long / 2.; for l in r.lanes(i, s).iter().filter(|l| matches!(l.way, 1 | 2) && l.wide > 2.4) { let (p, t) = r.beside(i, s, l.mid); let z = if l.way == 1 { t } else { mulk(t, -1.) }; lanes += 1; right_side += dsf::traffic::own_side(&r, p, z) as usize; wrong_side += !dsf::traffic::own_side(&r, p, mulk(z, -1.)) as usize; } }
    println!("the side of the road: right in {right_side} and wrong in {wrong_side} of {lanes} lanes"); good &= right_side * 100 > lanes * 97 && wrong_side * 100 > lanes * 97;
    // nothing may stand across a lane
    let mut shut: Vec<(String, V3)> = vec![]; for i in 0..n { let mut s = 1.; while s < r.roads[i as usize].long { for l in r.lanes(i, s).iter().filter(|l| matches!(l.way, 1 | 2)) { let (p, t) = r.beside(i, s, l.mid); let Some(g) = world.ground(p[0], p[2], p[1] + 1.).filter(|g| (g.h - p[1]).abs() < 1.) else { continue }; let bad = world.wall(p[0], g.h + 0.5, p[2]).is_some_and(|w| w.solid || w.depth < 1.) || world.solids(p[0], p[2], 1.).iter().any(|b| dsf::collision::inside(&b.hull, p[0], p[2]) && b.blocks(p[0], p[2], g.h + 0.35 + 2. * t[1].abs(), g.h + 1.4)); if bad && !shut.last().is_some_and(|q| len(sub(q.1, p)) < 25.) { shut.push((r.roads[i as usize].name.clone(), p)); } } s += 1.; } }
    println!("lanes with something across them: {} {:.0?}", shut.len(), shut.iter().take(6).collect::<Vec<_>>()); good &= shut.is_empty();
    // people: a car goes along their pavement at 54 km/h for a minute. Nobody may be under it, and nobody may sink or float
    let folk = dsf::people::figures(game, 99)?; let mut crowd = dsf::people::Crowd::new(&r, &folk.iter().collect::<Vec<_>>(), 60, Some(dsf::people::Density::read(game)?)); let (mut under, mut ran, mut high, mut many, mut walled, mut seen, mut shouts) = (0, 0, 0f64, 0, 0usize, 0usize, 0); let in_wall = |p: V3| world.wall(p[0], p[1] + 0.8, p[2]).is_some_and(|w| w.solid || w.depth < 1.2) || world.solids(p[0], p[2], 0.1).iter().any(|b| dsf::collision::inside(&b.hull, p[0], p[2]) && b.blocks(p[0], p[2], p[1] + 0.4, p[1] + 1.7)); let ends: Vec<u32> = (0..n).filter(|i| r.roads[*i as usize].long > 120. && r.lane(*i, 60., 3, 9.).is_some() && { let p = r.at(*i, 60.).0; (p[0] + 400.).hypot(p[2] - 2000.) < 700. }).take(6).chain((0..n).filter(|i| r.roads[*i as usize].long > 120. && r.lane(*i, 60., 3, 9.).is_some()).step_by(40)).take(24).collect(); let began = std::time::Instant::now();
    for i in &ends { let x = r.lane(*i, 60., 3, 9.).unwrap().mid; let at = |s: f64| { let (p, t) = r.beside(*i, s, x); Thing { at: add(p, [0., 0.5, 0.], 1.), long: 2.4, wide: 1., z: t, vel: mulk(t, 15.) } }; crowd.fill(&r, &world, at(0.)); let mut s = 0.; while s < r.roads[*i as usize].long { s += 0.25; let me = at(s); crowd.step(&r, &world, me, &[], &|_| true, 1. / 60.); many = many.max(crowd.all.len()); for w in &crowd.all { let q = sub(w.pos, me.at); let (a, b) = (dot(q, me.z), dot(q, right(me.z))); under += (a.abs() < 2.3 && b.abs() < 0.8 && q[1].abs() < 2.) as usize; ran += (w.fast > 3.) as usize; if let Some(g) = world.ground(w.pos[0], w.pos[2], w.pos[1] + 0.8) { high = high.max((w.pos[1] - g.h).abs()); } walled += in_wall(w.pos) as usize; seen += 1; } shouts += crowd.cries.drain(..).count(); } }
    // the player stands on a pavement, along it and across it: nobody marches on the spot, nobody in the car
    { let (mut inside, mut marching, mut near, mut round, mut most) = (0usize, 0f64, 0f64, 0, 0f64); for (n, i) in ends.iter().step_by(ends.len() / 8 + 1).enumerate() { let s = r.roads[*i as usize].long / 2.; let Some(l) = r.lane(*i, s, 3, 9.) else { continue }; let (p, t) = r.beside(*i, s, l.mid); let me = Thing { at: add(p, [0., 0.5, 0.], 1.), long: 2.4, wide: 0.95, z: if n % 2 == 0 { t } else { right(t) }, vel: [0.; 3] }; crowd.fill(&r, &world, me); let mut was: std::collections::HashMap<u64, (V3, f64, f64, f64)> = Default::default();
        for _ in 0..60 * 40 { crowd.step(&r, &world, me, &[], &|_| true, 1. / 60.); for w in &crowd.all { let q = sub(w.pos, me.at); if q[1].abs() > 2.5 || q[0].hypot(q[2]) > 5. { was.remove(&w.id); continue; } let (a, b) = (dot(q, me.z).abs(), dot(q, right(me.z)).abs()); inside += (a < me.long && b < me.wide) as usize; near += 1. / 60.; let along = dot(q, t); let e = was.entry(w.id).or_insert((w.pos, 0., along, 0.)); e.1 += 1. / 60.; if e.1 >= 1. { let went = len(sub(w.pos, e.0)); if went < 0.3 { marching += 1.; e.3 += 1.; most = most.max(e.3); } else { e.3 = 0.; } *e = (w.pos, 0., e.2, e.3); } if e.2.abs() > 2.5 && along * e.2 < 0. && along.abs() > 2.5 { round += 1; e.2 = along; } } } }
      println!("a car standing on the pavement: {round} people went past it, {inside} moments inside, {:.1} % of the time near it on the spot, longest {most:.0} s", 100. * marching / near.max(1.)); good &= inside == 0 && round > 3 && marching < near * 0.05; }
    let low = folk.iter().map(|f| { let m = dsf::people::pose(f, [0.; 3], [0., 0., 1.], 1., 1.3, 0.); f.verts.iter().map(|v| { let p = v.0.map(|x| x as f64); let at = |k: usize| { let m = &m[v.3[k] as usize]; m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13] }; let s = v.4 as f64 / 255.; at(0) * s + at(1) * (1. - s) }).fold(9., f64::min) }).fold((9f64, -9f64), |a, y| (a.0.min(y), a.1.max(y)));
    // the foot that carries stays where it is on the ground: how far it slides in one round of the walk, in metres, and how high the lower foot gets
    let slide = folk.iter().filter_map(|f| f.gait.as_ref()).map(|g| { let q = g.steps(); let foot = |k: usize| { let m = g.pose(k as f64 / 60. * std::f64::consts::TAU, q.pace, 0.); let at = |b: usize| { let p = folk.iter().find(|f| f.gait.as_ref().is_some_and(|h| std::sync::Arc::ptr_eq(h, g))).unwrap().bones[b].1; let m = &m[b]; [1, 2].map(|c| m[c] * p[0] + m[c + 4] * p[1] + m[c + 8] * p[2] + m[c + 12]) }; let (a, b) = (at(12), at(15)); (a[0] < b[0], a, b) }; (0..60).map(|k| { let (a, b) = (foot(k), foot(k + 1)); if a.0 != b.0 { return 0.; } let d = if a.0 { b.1[1] - a.1[1] } else { b.2[1] - a.2[1] }; (d + q.walk / 60.).abs() }).sum::<f64>() }).fold(0., f64::max);
    println!("the foot on the ground slides {slide:.2} m in a round of two steps at most"); good &= slide < 0.45;
    let took = began.elapsed().as_secs_f64() * 1e6 / seen as f64; println!("{took:.1} us a person and picture, in a wall or a house {walled} of {seen} moments, {shouts} shouts"); good &= walled == 0 && shouts > 5; println!("{} people from the file, {many} at once on {} pavements; under the car {under}, running {ran}, off the ground at most {high:.2} m; lowest point of a walking figure {:.3} to {:.3} m", folk.len(), ends.len(), low.0, low.1); good &= folk.len() > 40 && many > 20 && under == 0 && ran > 0 && low.0 > -0.08 && low.1 < 0.05;
    // a blow: what one car loses the other one gains
    let mut t = Traffic::new(sizes, vec![1; 14], 1); t.fill(&r, &world, Thing { at: r.at(ends[0], 60.).0, long: 2., wide: 1., z: [0., 0., 1.], vel: [0.; 3] }); let mut o = t.cars.first().ok_or("no car for the blow")?.clone(); let d = g.load(62, 0)?.drive; let mut c = Vehicle::new(&d, &Flat); c.place(&Flat, [0.; 3], 0.); c.vel = [0., 0., 15.]; o.speed = 0.; (o.pos, o.x, o.y, o.z) = ([0.4, 0., 4.6], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]); let (before, mut met, mut closing) = (c.vel[2] * c.mass, 0., 99f64); let still = o.vel();
    if let Some((at, j, fast)) = c.bump(&o.hull(), 0.2, 1.5, still, o.size.mass) { o.push(at, j); met = fast; closing = c.vel_at(sub(at, c.pos))[2] - o.vel_at(at)[2]; } let after = c.vel[2] * c.mass + o.vel()[2] * o.size.mass; println!("a blow at {met:.1} m/s: push {before:.0} -> {after:.0} N s, ours {:.1} m/s, theirs {:.1} m/s, where they touch still {closing:.1} m/s into one another", c.vel[2], o.vel()[2]); good &= met > 14. && (after / before - 1.).abs() < 0.01 && o.loose() && closing.abs() < 0.15 * met; // the game's cars do not bounce off one another (0.001): in the place where they touch they go on together, their middles need not
    if !file.is_empty() { let w = 1200usize; let (x0, z0) = (-1032., 1409.); let mut px = vec![24u8; w * w * 4]; let mut dot = |x: f64, z: f64, c: [u8; 3]| { let (i, j) = ((x - x0) as i64, (z - z0) as i64); if (0..w as i64).contains(&i) && (0..w as i64).contains(&j) { let o = (j as usize * w + i as usize) * 4; px[o..o + 3].copy_from_slice(&c); } };
        for i in 0..n { let mut s = 0.; while s < r.roads[i as usize].long { for l in r.lanes(i, s) { let p = r.beside(i, s, l.mid).0; if l.way > 0 { dot(p[0], p[2], [[0; 3], [60, 160, 255], [255, 120, 60], [90, 220, 90]][l.way as usize & 3]); } } s += 1.; } } for p in dots { dot(p[0], p[2], [255; 3]); } for p in px.chunks_exact_mut(4) { p[3] = 255; } std::fs::write(file, dsf::png::write(&dsf::png::Image { w, h: w, px })).map_err(|e| e.to_string())?; }
    good &= barriers(&g.load(62, 0)?.drive, &world, &r);
    good &= bumper(game, &world, &r)?;
    let good = good && dead < 60 && side(1.) > side(-1.) + 20.; println!("roads: {}", if good { "cars and people get along" } else { "something is wrong" }); Ok(good)
}
/// Shift in the real city: the eye at its lowest height stays out of the houses and above the ground, the car that was left keeps to its lane, a car that joins the traffic drives on
/// Chases of 40 s over the whole city by the game's rules: the player drives along the streets at 20 m/s, up to three police cars come from behind, ahead or beside, lost ones are replaced, and an escape ends it. Does one get there, and do they stay on the road
fn chase(game: &std::path::Path, g: &dsf::cars::Garage, map: &Map) -> Res {
    use dsf::{police::*, roads::*, shift::Hands, traffic::COPS}; let r = Roads::read(game)?; let world = World::new(map.collision(|_| true)?); let streets: Vec<u32> = (0..r.roads.len() as u32).filter(|i| r.drives(*i) && r.roads[*i as usize].long > 60.).collect(); let own = g.load(62, 0)?.drive; let cops = COPS.iter().map(|m| Ok(g.load(*m, 0)?.drive)).collect::<Result<Vec<_>, String>>()?;
    const N: usize = 48; let clock = Instant::now(); let all = dsf::jobs::all(N, |i| { let q = streets[i * streets.len() / N]; let s = r.roads[q as usize].long / 2.; let l = r.lanes(q, s).iter().find(|l| matches!(l.way, 1 | 2) && l.wide > 2.4).copied()?; let (p, t) = r.beside(q, s, l.mid); let z = mulk(t, if l.way == 1 { 1. } else { -1. });
        let mut me = Vehicle::new(&own, &world); me.place(&world, p, z[0].atan2(z[2]) * 180. / PI); me.vel = mulk(me.z, 18.); me.settle(&world); let mut hands = Hands::default(); let mut input = NONE; let mut law = Police::new(); law.begin(); let mut from = None; let (mut again, mut came, mut ended) = (0, 0u64, None); let (mut met, mut close, mut idle, mut n, mut cost) = (None, 0, 0, 0, 0f64);
        for k in 0..(40. / STEP) as usize { if k % 4 == 0 { input = hands.drive(&r, &me, &[], 0.); if input.brake < 0.1 && me.speed() < 20. { input.gas = 1.; } } me.step(&world, input); if let Some(news) = law.watch(me.pos, 20., STEP) { ended = Some(news); break; } let gone = law.lost(me.pos); again += gone.len(); law.cops.retain(|c| !gone.contains(&c.id));
            if let Some((at, z)) = law.wants(&r, me.pos, 0., &|_| false) { if from.is_none() { from = Some((k, len(sub(at, me.pos)))); } came += 1; law.cops.push(chaser(came, &cops[i % 3], &world, at, z)); }
            for q in 0..law.cops.len() { let t = Instant::now(); let input = law.drive(q, &r, &me); let c = &mut law.cops[q].car; c.step(&world, input); cost += t.elapsed().as_secs_f64(); let d = len(sub(c.pos, me.pos)); n += 1; close += (d < 25.) as usize; idle += (c.speed().abs() < 1.) as usize; if d < 15. && met.is_none() { met = Some((k - from.unwrap().0) as f64 * STEP); } if d < 4.5 { c.vel = me.vel; } } }
        let left = law.cops.iter().map(|c| len(sub(c.car.pos, me.pos))).fold(f64::INFINITY, f64::min); Some((from.map(|f| (again, f.1)), met, close as f64 / n.max(1) as f64, idle as f64 / n.max(1) as f64, cost / n.max(1) as f64, p, left, ended)) }); let all: Vec<_> = all.into_iter().flatten().collect();
    let mut times: Vec<f64> = all.iter().filter_map(|q| q.1).collect(); times.sort_by(f64::total_cmp); let mean = |f: fn(&(Option<(usize, f64)>, Option<f64>, f64, f64, f64, V3, f64, Option<News>)) -> f64| all.iter().map(f).sum::<f64>() / all.len().max(1) as f64;
    for q in all.iter().filter(|q| q.1.is_none()) { println!("  never there: from {:.0?}, at the end the nearest {:.0} m away, standing {:.0} %, {:?}", q.5, q.6, q.3 * 100., q.7); }
    println!("chases: {} of {} reached the player, median after {:.1} s; within 25 m {:.0} % of the time, standing {:.1} %; {:.3} ms a step, {} replaced ({:.0} s)", times.len(), all.len(), times.get(times.len() / 2).copied().unwrap_or(0.), mean(|q| q.2) * 100., mean(|q| q.3) * 100., mean(|q| q.4) * 1e3, all.iter().filter_map(|q| q.0).map(|q| q.0).sum::<usize>(), clock.elapsed().as_secs_f64()); let good = all.len() > 40 && times.len() * 5 >= all.len() * 4; println!("police: {}", if good { "they catch up" } else { "TOO MANY GET LOST" }); Ok(good)
}
/// Shift at the street under decks: at every place where a box lies over the eye it must stay out of the box, and lower than on an open street where the box is low (0x7B56C0). `decks list`: the places, for a flight in the running game
fn decks(game: &std::path::Path, map: &Map) -> Res {
    use dsf::shift::Shift; let r = dsf::roads::Roads::read(game)?; let world = World::new(map.collision(|_| true)?); let list = std::env::args().any(|a| a == "list"); let (mut last, mut places, mut within, mut low, mut lowered) = ([0.; 3], 0, 0, 0, 0);
    for i in (0..r.roads.len() as u32).filter(|i| r.drives(*i)) { let mut s = 30.; while s + 5. < r.roads[i as usize].long { let (e, _) = r.at(i, s - 25.); let (p, t) = r.at(i, s); s += 5.; if len(sub(p, last)) < 60. { continue; }
        let Some(g) = world.ground(e[0], e[2], e[1] + 1.) else { continue }; let Some(c) = world.hit([e[0], g.h, e[2]], [e[0], g.h + 14., e[2]]) else { continue }; last = p; let c = c + 1.; if list { println!("{:.1} {:.2} {:.1} {:.0} {c:.1}", p[0], p[1], p[2], t[0].atan2(t[2]).to_degrees()); }
        let up = |h: f64| add(p, [0., 1., 0.], h); let mut s = Shift::new((add(up(2.), t, -6.), up(1.), 45.), up(0.4), &world); for _ in 0..240 { s.step(1. / 120., 0., 0., &world, Some(&r)); }
        let v = s.view().0; let Some(over) = world.hit([v[0], s.spot[1], v[2]], [v[0], v[1] + 12.5, v[2]]).map(|t| s.spot[1] + t + 1.) else { continue }; places += 1; if v[1] > over && v[1] > world.ground(v[0], v[2], s.spot[1] + 1.).map_or(s.spot[1], |g| g.h) + 3.05 /* so much above the ground it stays in any case */ { within += 1; println!("  in the box: from {p:.1?}, eye {v:.2?}, middle {:.2?}, underside {over:.2}", s.spot); } if over - s.spot[1] < 6. { low += 1; lowered += (v[1] - s.spot[1] < 5.5) as usize; } } }
    println!("decks: {places} places with a box over the eye, in the box {within}; the box lower than 6 m at {low}, the eye lowered at {lowered}"); Ok(places > 80 && within == 0 && low > 0 && lowered == low)
}
fn shift(game: &std::path::Path, g: &dsf::cars::Garage, map: &Map) -> Res {
    use dsf::{roads::*, shift::*, traffic::*}; let r = Roads::read(game)?; let world = World::new(map.collision(|_| true)?); let n = r.roads.len() as u32; let streets: Vec<u32> = (0..n).filter(|i| r.drives(*i) && r.roads[*i as usize].long > 60.).collect(); let mut good = true;
    // the eye: from the middle of a street in six directions, three seconds as fast as it goes, straight on and in a bend to either side; seen: pictures from inside of a house, the shown eye comes after the real one. Looked at every 0.1 m of its way, finer than it looks itself
    let clock = Instant::now(); let (mut asked, mut outside) = (0, 0); let (mut flights, mut moments, mut void, mut house, mut low, mut stuck, mut far, mut high, mut frames, mut tight, mut seen) = (0, 0, 0, 0, 0, 0, 0., 0f64, 0, 0, 0); let mut bad: Vec<(V3, f64, V3, &str)> = vec![];
    for i in (0..streets.len()).step_by((streets.len() / 120).max(1)) { let (p, _) = r.at(streets[i], r.roads[streets[i] as usize].long / 2.); for k in 0..6 {
        let yaw = 0.3 + k as f64 * PI / 3.; let d = [yaw.sin(), 0., yaw.cos()]; let up = |h: f64| add(p, [0., 1., 0.], h); let mut s = Shift::new((add(up(2.), d, -6.), up(1.), 45.), up(0.4), &world); for _ in 0..60 { s.step(1. / 60., 0., 0., &world, Some(&r)); }
        let mut was = s.view().0; let (begun, mut path, mut wrong) = (was, 0., 0); let (mut a, mut b) = (0, 0); let side = [0., 0.6, -0.6][(i + k) % 3]; for _ in 0..180 { s.step(1. / 60., 1., side, &world, Some(&r)); frames += 1; let v = s.view().0; seen += world.ground(v[0], v[2], v[1]).is_some_and(|g| world.wall(v[0], g.h + 1., v[2]).is_some_and(|w| w.solid)) as usize; if let Some(m) = r.under(s.spot).and_then(|q| r.room(q, s.spot)) { asked += 1; outside += (m < ROOM - 0.1) as usize; } if let Some(g) = world.ground(v[0], v[2], v[1]) { tight += (0..12).any(|i| { let a = i as f64 * PI / 6.; blocked(&world, [v[0] + 0.9 * a.sin(), v[1], v[2] + 0.9 * a.cos()], g.h) }) as usize; } let way = sub(v, was); let l = way[0].hypot(way[2]); path += l; let m = (l / 0.1).ceil().max(1.) as usize;
            for j in 1..=m { let e = add(was, way, j as f64 / m as f64); moments += 1; match world.ground(e[0], e[2], e[1]) { None => { b = 0; a = if world.wet(e[0], e[2]) || [(0.7, 0.), (-0.7, 0.), (0., 0.7), (0., -0.7)].iter().any(|d| world.ground(e[0] + d.0, e[2] + d.1, e[1]).is_some()) { 0 } else { a + 1 }; if a > 4 { void += 1; wrong += 1; if wrong == 1 { bad.push((begun, yaw, e, "no ground")); } } } Some(g) => { a = 0; low += (e[1] - g.h < 1.5 && g.h < s.spot[1] + 1.) as usize; /* a deck above the road does not count: `decks` looks after it */ high = high.max(e[1] - g.h); b = if world.wall(e[0], g.h + 1., e[2]).is_some_and(|w| w.solid) { b + 1 } else { 0 }; if b > 4 { house += 1; wrong += 1; if wrong == 1 { bad.push((begun, yaw, e, "in a wall")); } } } } } was = v; }
        flights += 1; far += path; stuck += (path < 10.) as usize;
    } }
    println!("the eye: {flights} flights of 3 s, {:.0} m each; moments {moments}: without ground {void}, in a house {house}, lower than 1.5 m {low}; at most {high:.0} m above the ground; {stuck} came less than 10 m; closer than 0.9 m to a house in {:.1} % of the pictures; shown from inside of one {seen} of {frames}; the middle nearer than 3 m to the edge of the roads in {outside} of {asked}; {:.3} ms a frame", far / flights as f64, tight as f64 * 100. / frames as f64, clock.elapsed().as_secs_f64() * 1e3 / frames as f64);
    if !bad.is_empty() { println!("  wrong in {} flights", bad.len()); for (from, yaw, at, what) in bad.iter().take(8) { let q = [-1.2, -0.8, -0.4, 0., 0.4, 0.8].map(|d| { let (x, z) = (at[0] + yaw.sin() * d, at[2] + yaw.cos() * d); let g = world.ground(x, z, at[1]); format!("{}{}", g.map_or("-".into(), |g| format!("{:.1}", at[1] - g.h)), if world.wall(x, at[1] - 4.4, z).is_some() { "w" } else { "" }) }); println!("    from {from:.0?} towards {yaw:.1}: {what} at {at:.1?}; depth of the ground on the way {q:?}, highest ground {:.1?}, known {}", world.ground(at[0], at[2], 1e4).map(|g| g.h), world.known(at[0], at[2])); } } good &= flights > 500 && (void + house) * 1000 < moments && asked * 10 > frames * 9 && outside * 200 < asked && seen * 1000 < frames && tight * 5 < frames && low * 10_000 < moments && stuck * 20 < flights && far / flights as f64 > 60.;
    for (go, side) in [(-1., 0.), (0., -1.), (0., 1.)] {
        let (mut count, mut uphill, mut under) = (0, 0, 0);
        for i in (0..streets.len()).step_by((streets.len() / 120).max(1)) {
            let (p, t) = r.at(streets[i], r.roads[streets[i] as usize].long / 2.);
            let along = mulk(t, if t[1] < 0. { -1. } else { 1. });
            let d = if go < 0. { mulk(along, -1.) } else { mulk(right(along), -side) };
            let up = |h| add(p, [0., 1., 0.], h);
            let mut s = Shift::new((add(up(2.), d, -6.), up(1.), 45.), up(0.4), &world);
            for _ in 0..60 { s.step(1. / 60., 0., 0., &world, Some(&r)); }
            let start = s.eye;
            for _ in 0..180 {
                s.step(1. / 60., go, side, &world, Some(&r));
                for [x, y, z] in [s.view().0] {
                    if world.ground(x, z, y).is_none() && world.ground(x, z, s.spot[1] + 1.).is_some_and(|g| g.h > y) {
                        if under < 2 { println!("  below from {start:.2?} at {x:.2} {y:.2} {z:.2}, top {:?}", world.ground(x,z,s.spot[1]+1.).unwrap().h); }
                        under += 1;
                    }
                }
            }
            count += 1; uphill += (s.eye[1] > start[1]) as usize;
        }
        println!("go {go} side {side}: {count} flights, {uphill} uphill, {under} eye samples below ground");
        good &= count > 0 && uphill > 0 && under == 0;
    }
    // the car that was left: 25 s from the middle of a lane
    let drive = g.load(62, 0)?.drive; let (mut tried, mut off, mut hits, mut stood, mut run, mut wide, mut all) = (0, 0, 0, 0, 0., vec![], 0); let mut why: Vec<(String, V3)> = vec![]; let mut idle = 0;
    for i in (0..streets.len()).step_by((streets.len() / 60).max(1)) { let q = streets[i]; let s = r.roads[q as usize].long / 2.; let Some(l) = r.lanes(q, s).iter().find(|l| matches!(l.way, 1 | 2) && l.wide > 2.4).copied() else { continue }; let (p, t) = r.beside(q, s, l.mid); let z = mulk(t, if l.way == 1 { 1. } else { -1. });
        let mut c = Vehicle::new(&drive, &world); c.place(&world, p, z[0].atan2(z[2]) * 180. / PI); c.vel = mulk(c.z, 15.); c.settle(&world); let mut hands = Hands::default(); let mut input = NONE; let (mut was, mut long) = (c.pos, 0.); tried += 1;
        for k in 0..(25. / STEP) as usize { if k % 4 == 0 { input = hands.drive(&r, &c, &[], k as f64 * STEP); } c.step(&world, input); let l = len(sub(c.pos, was)); long += l; was = c.pos; if k % 24 != 0 { continue; } all += 1; if c.speed() < 0.5 { stood += 1; let now = k as f64 * STEP; let red = r.around(c.pos[0], c.pos[2], 25.).into_iter().filter(|q| r.drives(q.0)).any(|(i, s)| { let (a, _) = r.along(i, s, c.pos); let long = r.roads[i as usize].long; (r.lights(i, 1) && !r.green(i, 1, now) && long - a < 14.) || (r.lights(i, 0) && !r.green(i, 0, now) && a < 14.) }); if !red { idle += 1; if why.last().is_none_or(|w| len(sub(w.1, c.pos)) > 3.) { why.push((format!("{} {}", r.roads[q as usize].name, hands.tell(&r, &c, now)), c.pos)); } } } off += world.ground(c.pos[0], c.pos[2], c.pos[1] + 0.5).is_none_or(|g| g.kind != 5) as usize;
            if let Some(d) = r.around(c.pos[0], c.pos[2], 25.).into_iter().filter(|q| r.drives(q.0)).filter_map(|(i, s)| { let (a, x) = r.along(i, s, c.pos); let (p, t) = r.at(i, a); if (p[1] - c.pos[1]).abs() > 4. { return None; } r.lane(i, clamp(a, 0., r.roads[i as usize].long), if dot(t, c.z) > 0. { 1 } else { 2 }, x).map(|l| (l.mid - x).abs()) }).min_by(f64::total_cmp) { wide.push(d); } }
        hits += c.hits; run += long;
    }
    wide.sort_by(f64::total_cmp); println!("the car that was left: {tried} streets, 25 s each, {:.0} m on average; from the middle of its lane: median {:.2} m, 95 % {:.2} m; off the asphalt {:.1} %, standing {:.1} %, without a red light {:.1} %, hard hits {hits}", run / tried as f64, wide[wide.len() / 2], wide[wide.len() * 95 / 100], off as f64 * 100. / all as f64, stood as f64 * 100. / all as f64, idle as f64 * 100. / all as f64); if !why.is_empty() { println!("  stands without a red light at {} places: {:.0?}", why.len(), why.iter().take(8).collect::<Vec<_>>()); }
    good &= tried > 40 && run / tried as f64 > 200. && wide[wide.len() * 95 / 100] < 1.5 && idle * 50 < all && hits * 20 < tried;
    // cars change hands: one leaves the traffic, another one joins it, turned a little and beside its lane, as a player leaves it
    let sizes: Vec<Size> = MODELS.iter().map(|m| Ok(size(&g.load(*m, 0)?.drive))).collect::<Result<_, String>>()?; let me = Thing { at: [-432., 60., 2009.], long: 2., wide: 1., z: [0., 0., 1.], vel: [0.; 3] }; let (mut joined, mut gone, mut jump, mut lazy, mut lanes, mut usual) = (0, 0, 0f64, 0, 0, [0; 2]); let keeps = |p: V3| r.around(p[0], p[2], 25.).into_iter().any(|(i, s)| { let (a, x) = r.along(i, s, p); let a = clamp(a, 0., r.roads[i as usize].long); [1, 2].iter().any(|w| r.lane(i, a, *w, x).is_some_and(|l| (l.mid - x).abs() < 1.2)) });
    for k in 0..24 { let mut t = Traffic::new(sizes.clone(), vec![1; sizes.len()], 40); t.fill(&r, &world, me); let mut near: Vec<(f64, u64)> = t.cars.iter().map(|c| (len(sub(c.pos, me.at)), c.id)).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); let id = near[k % 12.min(near.len())].1; /* not the far ones: they leave the picture */ let o = t.release(id).ok_or("no car to take")?; gone += t.cars.iter().all(|c| c.id != id) as usize; let turn = (k as f64 - 11.5) * 0.05; let z = add(mulk(o.z, turn.cos()), o.x, turn.sin());
        let new = t.adopt(&r, &world, (o.model, o.paint, sizes[o.model]), add(o.pos, o.x, (k % 5) as f64 * 0.4 - 0.8), z, mulk(z, 12.), vec![], false); let begun = t.cars.iter().find(|c| c.id == new).map(|c| c.pos); let mut was = begun; let mut long = 0.;
        for _ in 0..600 { t.step(&r, &world, me, &[], &|_| true, 1. / 60.); let now = t.cars.iter().find(|c| c.id == new); if let (Some(a), Some(c)) = (was, now) { let l = len(sub(c.pos, a)); long += l; jump = jump.max(l - c.speed.abs() / 60.); } was = now.map(|c| c.pos); }
        joined += was.is_some() as usize; lazy += (long < 8.) as usize; if let Some(c) = t.cars.iter().find(|c| c.id == new) { lanes += keeps(c.pos) as usize; } for c in t.cars.iter().filter(|c| c.id != new) { usual[0] += keeps(c.pos) as usize; usual[1] += 1; } }
    println!("cars that change hands: 24 left the traffic ({gone}) and joined it ({joined}); in a lane again after 10 s: {lanes} (of the other cars {:.0} %); largest jump in a step {jump:.2} m; {lazy} came less than 8 m", usual[0] as f64 * 100. / usual[1] as f64); good &= gone == 24 && joined == 24 && jump < 0.6 && lazy < 4 && lanes > 21;
    println!("shift: {}", if good { "the eye stays outside, cars change hands" } else { "something is wrong" }); Ok(good)
}
/// Every bank is read, then a car goes through situations of 3 s each. Something must be heard in each, and the right things must be louder than others
fn sounds(game: &std::path::Path, g: &dsf::cars::Garage, file: &str, car: u32, city: bool) -> Res {
    use dsf::sound::{trial, Ears, Motion}; let t = Instant::now(); let mut bad = 0; let mut grains = 0; for c in &g.list { match g.voice(c.id) { Ok(v) => grains += v.granular() as u32, Err(e) => { println!("{e}"); bad += 1; } } } println!("sounds of {} cars in {:.1} s, {grains} made of grains, {bad} not read", g.list.len(), t.elapsed().as_secs_f64());
    const LIST: [&str; 10] = ["idle", "full gas", "gas let go", "wind and road", "skid", "wheelspin", "gravel", "grass", "scrape", "bumps"]; const LONG: f32 = 3.;
    let drive = |t: f32| { let k = (t / LONG) as usize; let part = (t % LONG) / LONG; let mut m = Motion { model: car, at: [0.; 3], vel: [0.; 3], ahead: [0., 0., 1.], nose: 1.6, tail: -2.2, rpm: 750., idle: 750., top: 6000., gas: 0., speed: 0., fastest: 60., gear: 1, slip: [[0.; 3]; 2], press: [0.3; 2], ground: [5; 2], damage: 0., rub: 0. };
        match k { 1 => { m.gas = 1.; m.rpm = 1500. + 4300. * part; m.speed = 10. + 20. * part; } 2 => { m.rpm = 5500. - 3500. * part; m.speed = 25.; } 3 => { m.speed = 55.; m.rpm = 2500.; } 4 => { m.speed = 20.; m.rpm = 2500.; m.slip = [[5., 0., 0.]; 2]; } 5 => { m.speed = 3.; m.gas = 1.; m.rpm = 5000.; m.slip[1] = [0., 60., 0.]; } 6 | 7 => { m.speed = 20.; m.rpm = 2500.; m.ground = [if k == 6 { 2 } else { 4 }; 2]; } 8 => { m.speed = 20.; m.rpm = 2500.; m.rub = 20.; } 9 => { m.speed = 15.; m.rpm = 2000.; if t % 0.7 < 0.1 { m.press = [0.9; 2]; } } _ => {} }
        (m, Ears { at: [0., 2.2, -6.], ahead: [0., -0.1, 1.], vel: [0.; 3], inside: 0 }) };
    let t = Instant::now(); let (all, news) = trial(game, g, car, LONG * LIST.len() as f32, city, &drive)?; println!("{:.1} s of sound in {:.2} s with reading.{news}", all.len() as f64 / 88200., t.elapsed().as_secs_f64()); let n = (LONG * 88200.) as usize; let mut loud = vec![];
    for (i, name) in LIST.iter().enumerate() { let b = &all[(i * n + n / 6)..((i + 1) * n).min(all.len())]; let rms = (b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / b.len() as f64).sqrt(); let top = b.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0); let turns = b.chunks_exact(2).map(|c| c[0]).collect::<Vec<_>>().windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count() as f64 / (b.len() as f64 / 88200.) / 2.; println!("{name:14} loudness {rms:6.0}  peak {top:6}  about {turns:5.0} Hz"); loud.push(rms); }
    if !file.is_empty() { let mut w = vec![]; let size = all.len() as u32 * 2; w.extend(b"RIFF"); w.extend((36 + size).to_le_bytes()); w.extend(b"WAVEfmt "); for v in [16u32, 2 << 16 | 1, 44100, 176400, 16 << 16 | 4] { w.extend(v.to_le_bytes()); } w.extend(b"data"); w.extend(size.to_le_bytes()); w.extend(all.iter().flat_map(|x| x.to_le_bytes())); std::fs::write(file, w).map_err(|e| format!("{file}: {e}"))?; }
    // a car made of grains: its engine must stand out of the low tone that all cars have
    let grain = g.list.iter().find(|c| g.voice(c.id).is_ok_and(|v| v.granular())).ok_or("no car made of grains")?.id; let (b, _) = trial(game, g, grain, LONG * 2., false, &|t| { let (mut m, e) = drive(t); m.model = grain; (m, e) })?; let b = &b[n + n / 6..]; let pull = (b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / b.len() as f64).sqrt(); println!("car {grain}, made of grains, with full gas: loudness {pull:.0}");
    let (songs, long, least, names) = dsf::sound::trial_songs(game)?; let named = names.lines().count(); println!("{named} with a title, the first: {}", names.lines().next().unwrap_or("none")); println!("{songs} songs, {} minutes, the quietest has {least:.0} in the middle", long / 60);
    let t = Instant::now(); let tune = dsf::sound::theme(game)?; let (much, spent) = ((tune.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / tune.len() as f64).sqrt(), t.elapsed().as_secs_f64()); println!("the song of the menu: {:.1} s, loudness {much:.0}, unpacked in {spent:.1} s", tune.len() as f64 / 88200.);
    let good = pull > 3000. && songs > 50 && named == songs && least > 100. && much > 500. && tune.len() > 88200 * 300 && bad == 0 && news.starts_with(" at") && loud.iter().all(|l| *l > 100.) && loud[1] > loud[0] * 1.3 && loud[4] > loud[0]; println!("sounds: {}", if good { "every situation is heard" } else { "something is wrong" }); Ok(good)
}

/// When the body of the car is inside a wall during the kept drives: such a place must not get into a film
fn in_walls(garage: &dsf::cars::Garage, w: &World, folder: &str, names: &[String]) -> Res {
    let mut files: Vec<_> = std::fs::read_dir(folder).map_err(|e| format!("{folder}: {e}"))?.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "take") && (names.is_empty() || names.iter().any(|n| p.file_stem().is_some_and(|s| s.to_string_lossy() == n.as_str())))).collect(); files.sort(); if files.is_empty() { return Err("no such drive".into()); }
    for f in files {
        let t = dsf::take::Take::load(&f)?; let d = garage.load(t.car, t.body)?.drive; let (l, h) = Vehicle::new(&d, w).shell; let mut found: Vec<(f64, f64, f64)> = vec![];
        for m in t.all.iter().step_by(3) {
            let y = m.pos[1]; let at = |a: f64, b: f64| add(add(m.pos, m.x, a), m.z, b); let c = [at(l[0], l[2]), at(h[0], l[2]), at(h[0], h[2]), at(l[0], h[2])]; let mut deep = 0f64;
            for i in 0..4 { for s in [0., 0.33, 0.67] { let q = add(add([0.; 3], c[i], 1. - s), c[(i + 1) % 4], s); if let Some(a) = w.wall(q[0], y, q[2]) { let behind = !a.solid && a.depth + dot(a.n, add(q, m.pos, -1.)) > 0.; if behind { deep = deep.max(1.); } else if a.solid || a.depth < 1. { deep = deep.max(a.depth); } } } }
            let body = hull(c.iter().map(|c| [c[0], c[2]]).collect()); for b in w.solids(m.pos[0], m.pos[2], 4.) { if b.hi < y + 0.35 || b.lo > y + 0.8 || b.thin() { continue; } if let Some(o) = overlap(&body, &b.hull) { deep = deep.max(o.depth); } }
            if deep > 0.12 { match found.last_mut() { Some(q) if m.t - q.1 < 0.35 => { q.1 = m.t; q.2 = q.2.max(deep); } _ => found.push((m.t, m.t, deep)) } }
        }
        println!("  {:12} {}", f.file_stem().unwrap().to_string_lossy(), if found.is_empty() { "never".into() } else { found.iter().map(|q| format!("{:.1}-{:.1} s ({:.2} m)", q.0, q.1, q.2)).collect::<Vec<_>>().join(", ") });
    }
    Ok(true)
}

/// Calls of the original's functions recorded by code/record.py, asked of ours: the same input, how far the answers are apart. So far contact.solve (0xC05F90) against vehicle::law
fn calls(file: &[u8]) -> Res {
    let end = file.iter().position(|b| *b == b'\n').ok_or("not a recording of code/record.py")?; let head = dsf::json::Json::parse(std::str::from_utf8(&file[..end]).map_err(|e| e.to_string())?)?;
    let word = |p: usize| u32::from_le_bytes(file[p..p + 4].try_into().unwrap()); let real = |p: usize| f32::from_bits(word(p)) as f64;
    let functions: Vec<(String, Vec<(String, usize)>)> = head["functions"].arr().iter().map(|f| (f["name"].str().to_string(), f["fields"].arr().iter().map(|x| (format!("{} {}", x["name"].str(), x["when"].str()), x["size"].f() as usize)).collect())).collect();
    let (mut p, mut many, mut worst, mut off) = (end + 1, 0, 0f64, 0); let (mut slid, mut none) = (0, 0);
    while p + 24 <= file.len() {
        let (name, fields) = functions.get(word(p) as usize).ok_or("the recording is broken")?; p += 24; let start = p; p += fields.iter().map(|f| f.1).sum::<usize>(); if p > file.len() { return Err("the recording is cut off".into()); }
        if name != "contact.solve" { continue; }
        let at = |what: &str| { let mut q = start; for (n, size) in fields { if n == what { return Ok(q); } q += size; } Err(format!("the recording has no {what}")) };
        let three = |q: usize| [real(q), real(q + 4), real(q + 8)]; let (speed, mass) = (three(at("speed before")?), at("mass before")?);
        let whole = mulk(add(add(mulk(three(mass), speed[0]), three(mass + 16), speed[1]), three(mass + 32), speed[2]), -1.); let first = -speed[2] / real(at("inverse before")? + 0x28);
        let made = [real(at("friction before")?), real(at("bounce before")?), real(at("hold before")?)]; let (game, ours) = (three(at("out after")?), dsf::vehicle::law(whole, [0., 0., 1.], first, made));
        let apart = len(sub(game, ours)) / len(game).max(1.); many += 1; if len(game) == 0. { none += 1; } if len([game[0], game[1], 0.]) < made[2] * len([whole[0], whole[1], 0.]) * 0.999 { slid += 1; }
        if apart > 1e-3 { off += 1; if off <= 5 { println!("  call {many}: speed {speed:.4?}, friction, bounce, hold {made:.4?}: the original {game:.3?}, ours {ours:.3?}"); } } worst = worst.max(apart);
    }
    if many == 0 { return Err("no call of contact.solve in the recording".into()); }
    println!("contact.solve: {many} calls ({slid} at the limit of the friction, {none} without a push), {off} further apart than 0.1 %, the most {:.4} %", worst * 100.); Ok(off == 0)
}

fn pressure(d: &Drive) -> Res {
    let mut ok = true;
    // Same wall and start as pressure.play. The nose rocks between contacts.
    let w = World::new(data::map(&data::need_game()?)?.collision(|_| true)?);
    let mut c = Vehicle::new(d, &w);
    c.place(&w, [-417.39, 100., 1980.2], 209.1);
    let mut damage = dsf::damage::Damage::new(&[], d);
    let mut hits = 0;
    for i in 1..=2520 {
        c.step(&w, if i <= 120 { NONE } else { Input { gas: 1., ..NONE } });
        let before = damage.total;
        damage.step(&c, &w);
        if damage.total > before { hits += 1; }
        if i > 120 && (i-120)%240 == 0 {
            println!("street {}s blows {hits} damage {:.8}", (i-120)/240, damage.total);
        }
    }
    ok &= hits == 0 && c.bump > 9.;
    for name in ["wall", "car", "50 km/h", "corner"] {
        let mut c = Vehicle::new(d, &Flat);
        run(&mut c, &Flat, 2., |_| NONE, |_, _| {});
        let mut damage = dsf::damage::Damage::new(&[], d);
        let (l, h) = c.shell;
        let z = c.world([0., 0., h[2]])[2];
        let parked = [[l[0], z], [h[0], z], [h[0], z+h[2]-l[2]], [l[0], z+h[2]-l[2]]];
        let mut hits = 0;
        let mut contacts = 0;
        let press = name == "wall" || name == "car";
        for i in 1..=if press { 2400 } else { 1 } {
            if press { c.step(&Flat, Input { gas: 1., ..NONE }); }
            else { c.vel = [0., 0., if name == "corner" { 0.51 } else { 50./3.6 }]; c.ang = [0.; 3]; c.blows.clear(); }
            let v = c.vel;
            if name == "car" {
                if c.bump(&parked, 0., 2., [0.; 3], c.mass).is_some() { contacts += 1; }
            } else {
                let at = [c.pos[0] + if name == "corner" { h[0] } else { 0. }, c.pos[1], z];
                let depth = c.world([0., 0., h[2]])[2] - z;
                if depth >= 0. { c.solve(at, [0., 0., -1.], depth); contacts += 1; }
            }
            let before = damage.total;
            damage.step(&c, &Flat);
            if damage.total > before { hits += 1; }
            if !press || i % 240 == 0 {
                let dv = len(sub(c.vel, v));
                println!("{name} {:.3}s contacts {contacts} blows {hits} damage {:.8} dv {dv:.6}", i as f64 * STEP, damage.total);
                ok &= contacts > 0 && if name == "50 km/h" { hits == 1 && (damage.total - 0.025*0.074568*dv).abs() < 1e-8 } else { hits == 0 };
            }
        }
    }
    println!("pressure: {}", if ok { "pressing is free, a blow is not" } else { "something is wrong" }); Ok(ok)
}

/// Up the metal ramp on the dirt road at the harbour, which the original drives up as well (rebase/compare/plays/ramp.play)
fn ramp(d: &Drive, map: &Map) -> Res {
    let w = World::new(map.collision(|_| true)?); let mut c = Vehicle::new(d, &w); c.place(&w, [-2494., 2.58, -285.81], -90.); c.vel = mulk(c.z, 20.); let mut high = f64::MIN;
    for _ in 0..480 { c.step(&w, NONE); if (-2516.0..-2506.).contains(&c.pos[0]) { high = high.max(c.pos[1]); } }
    println!("ramp: over it at x {:.1}, highest {high:.2} m, its top 4.48 m", c.pos[0]); Ok(c.pos[0] < -2516. && high > 4.48)
}

/// The bumps of soft ground: what the running original added under its wheels on the dirt at (-3494, -3004) on 2026-12-30 (0x8ABD00), then that every kind of ground has them that should
fn sand(d: &Drive, city: &World) -> Res {
    let mut failures = 0;
    for [x, z, game] in [[-3494.725, -3005.467, -0.0269], [-3494.726, -3005.469, -0.0268], [-3494.728, -3005.216, -0.0302], [-3494.72, -3003.418, 0.0312], [-3494.694, -2999.843, -0.059], [-3494.332, -2994.544, 0.0511], [-3492.278, -2987.927, 0.0148], [-3487.076, -2981.731, -0.0026]] { let ours = dsf::vehicle::surface_offset(3, [x, 0., z]); println!("bump at {x} {z}: game {game}, ours {ours:.4}"); if (ours - game).abs() > 0.007 { failures += 1; } }
    println!("kind action final_m/s peak_abs_ratio peak_abs_vy max_contact_offset_m contacts foreign");
    for kind in [-1,0,1,2,3,4,5,6,7,8,11,21,29,30,56,57,64,130,131,132,135,999] {
        let plane = Plane { x:0., z:0., h:0., n:[0.,1.,0.], kind };
        let site = kind == 999;
        let land: &dyn Land = if site { city } else { &plane };
        for action in ["launch","brake","bend","hand"] {
            let mut c = Vehicle::new(d,land);
            c.place(land,[-3494.,if site {125.} else {0.},-3004.],0.);
            run(&mut c,land,1.5, |_| NONE, |_,_| {});
            let (mut slip,mut vy,mut dy) = (0f64,0f64,0f64);
            let (mut n,mut foreign) = (0,0);
            run(&mut c,land,2.5, |t| {
                if t < 1.5 { return Input {gas:1.,..NONE}; }
                match action {
                    "brake" => Input {brake:1.,..NONE},
                    "bend" => Input {gas:1.,steer:0.5,..NONE},
                    "hand" => Input {hand:true,steer:0.5,..NONE},
                    _ => Input {gas:1.,..NONE},
                }
            }, |_,v| {
                vy = vy.max(v.vel[1].abs());
                for w in &v.wheels {
                    if let (Some(p),Some(g)) = (w.contact,w.ground) {
                        n += 1;
                        // A kerb side with no preceding road falls back to type 0 in Vehicle::cast.
                        if g.kind != if site {3} else if kind == 29 {0} else {kind} { foreign += 1; }
                        slip = slip.max(w.ratio.abs());
                        dy = dy.max((p[1]-g.h).abs());
                    }
                }
            });
            println!("{kind} {action} {:.4} {slip:.4} {vy:.4} {dy:.6} {n} {foreign}",c.speed());
            let rough = matches!(kind,2|3|4|8|11|21|30|56|130|131|132);
            if n == 0 || foreign > 0 || !c.speed().is_finite() || (!site && (dy > 1e-8) != rough) { failures += 1; }
        }
    }
    println!("{failures} failed");
    Ok(failures == 0)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let arg = |i: usize| a.get(i).map(|s| s.as_str()).unwrap_or(""); let id = |i: usize| arg(i).parse().unwrap_or(62);
    let go = || -> Res {
        let game = data::need_game()?; let garage = data::garage(&game)?; let drive = |id| -> Result<Drive, String> { Ok(garage.load(id, 0)?.drive) }; let world = || -> Result<World, String> { Ok(World::new(nine(&data::map(&game)?)?)) };
        match arg(0) {
            "ramp" => ramp(&drive(62)?, &data::map(&game)?),
            "sand" => sand(&drive(62)?, &World::new(data::map(&game)?.collision(|_| true)?)),
            "track" => track(&drive(id(1))?),
            "specs" => specs(&a[1]),
            "city" => city(&drive(id(1))?, &world()?, arg(2).parse().unwrap_or(1)),
            "pressure" => pressure(&drive(62)?),
            "turn" => { for i in 1..a.len().max(2) { turns(id(i), garage.list.iter().find(|c| c.id == id(i)).map_or("", |c| c.class.as_str()), &drive(id(i))?); } Ok(true) }
            "kerb" => { let c = nine(&data::map(&game)?)?; let mins: Vec<P2> = c.iter().map(|c| c.min).collect(); kerb(&drive(id(1))?, &World::new(c), &mins) }
            "cars" => cars(&garage),
            "looks" => Ok(looks()), "legs" => legs(&game, &garage), "seats" => { for id in [62].into_iter().chain(dsf::traffic::MODELS) { let c = garage.load(id, 0)?; { let r = c.rim(); let n: Vec<_> = c.materials.iter().filter_map(|m| { let g = m.groups.first()?; let v = &m.verts[..g.2 as usize * 9]; let o = r.as_ref()?.own(v); let far = v.chunks_exact(27).zip(&o).filter(|t| *t.1).map(|t| len(sub([t.0[0], t.0[1], t.0[2]].map(|x| x as f64), c.seats[2].unwrap_or([0.; 3])))).fold([9f64, 0.], |a, x| [a[0].min(x), a[1].max(x)]); let n = o.iter().filter(|x| **x).count(); (n > 0).then_some((n, (far[0] * 100.) as i32, (far[1] * 100.) as i32)) }).collect(); println!("{id} rim {:.3?} turns {n:?}", r.map(|r| (r.r, r.thick, r.axis[1].asin().to_degrees()))); } println!("{id} {:.2?} roof {:.2} hub {:.2} floor {:.2}", c.seats, c.drive.max[1], c.drive.hub_y, c.drive.min[1]); } Ok(true) } "crowd" => crowd(&game), "roads" => roads_(&game, &garage, &data::map(&game)?, if arg(1).starts_with("--") { "" } else { arg(1) }), "sounds" => sounds(&game, &garage, arg(1), id(2), arg(3) == "city"),
            "textures" => sheets(&garage, &data::map(&game)?, arg(1), arg(2)),
            "dump" => { dump(&garage, &data::map(&game)?, arg(1), arg(2).parse().unwrap_or(1))?; for q in &dsf::media::Media::load(&game)?.skies { let b = q.turn.to_le_bytes().iter().chain(dsf::gpu::bytes(&q.px)).copied().collect::<Vec<u8>>(); std::fs::write(std::path::Path::new(arg(1)).join(format!("sky-{}", q.name)), b).map_err(|e| e.to_string())?; } Ok(true) }
            "jump" => { let file = std::fs::read(arg(1)).map_err(|e| format!("{}: {e}", arg(1)))?; let t = drive(dsf::traffic::RAMP)?; println!("the truck stands {:.3} m above the road", dsf::traffic::size(&t).wheel - t.hub_y); jump(&drive(62)?, dsf::traffic::size(&t).wheel - t.hub_y, &data::map(&game)?, &beats(&file)?, &a[2..].iter().filter_map(|x| x.parse().ok()).collect::<Vec<f64>>()) }
            "calls" => calls(&std::fs::read(arg(1)).map_err(|e| format!("{}: {e}", arg(1)))?),
            "leap" => leap(&drive(id(4))?, &data::map(&game)?, &std::fs::read(arg(1)).map_err(|e| format!("{}: {e}", arg(1)))?, arg(2).parse().map_err(|_| "where the ramp begins: x")?, arg(3).parse().map_err(|_| "how many beats")?),
            "beat" => { let file = std::fs::read(arg(1)).map_err(|e| format!("{}: {e}", arg(1)))?; beat_by_beat("beat", &drive(id(2))?, &beats(&file)?, &mut vec![], true); Ok(true) }
            "hits" => blows(&drive(id(1))?, &data::map(&game)?, &a[2..]),
            "street" => street(&game), /* ids: loose pieces of a car that are long and thin and lie high in front: wipers */ "pieces" => { for id in &a[1..] { let car = garage.load(id.parse().map_err(|_| "a number")?, 0)?; for g in &car.gauges { println!("{g:.2?}"); } for (k, m) in car.materials.iter().enumerate() {
            let p: Vec<[f32; 3]> = m.verts.chunks_exact(9).map(|v| [v[0], v[1], v[2]]).collect(); let key = |v: [f32; 3]| v.map(|x| (x * 2000.).round() as i32); let mut names = std::collections::HashMap::new(); let n: Vec<usize> = p.iter().map(|v| { let l = names.len(); *names.entry(key(*v)).or_insert(l) }).collect(); let mut up: Vec<usize> = (0..names.len()).collect(); fn top(u: &mut [usize], mut i: usize) -> usize { while u[i] != i { u[i] = u[u[i]]; i = u[i]; } i }
            for t in n.chunks_exact(3) { let (a, b, c) = (top(&mut up, t[0]), top(&mut up, t[1]), top(&mut up, t[2])); up[b] = a; up[c] = a; let _ = (b, c); } let mut boxes: std::collections::HashMap<usize, ([f32; 3], [f32; 3], usize)> = Default::default(); for (v, i) in p.iter().zip(&n) { let e = boxes.entry(top(&mut up, *i)).or_insert((*v, *v, 0)); for q in 0..3 { e.0[q] = e.0[q].min(v[q]); e.1[q] = e.1[q].max(v[q]); } e.2 += 1; }
            for (lo, hi, n) in boxes.values() { let d = [0, 1, 2].map(|q| hi[q] - lo[q]); if d[0] > 0.1 && d[0] < 1.7 && d[1] < 0.4 && d[2] < 0.6 && lo[1] > 0. && lo[2] > 0.3 && lo[2] < 1.2 { println!("{id} {k} {} {:?} inside {} tex {:?}: x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}, {} triangles, moves {}", m.name, m.kind, m.inside, m.tex, lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], n / 3, p.iter().zip(&m.bend).filter(|(v, b)| b.part >= dsf::cars::NEEDLE && b.part < u16::MAX - 1 && (0..3).all(|q| v[q] >= lo[q] && v[q] <= hi[q])).count() / 3); } } } } Ok(true) } /* roads with something over them for more than 60 m */ /* every slim post of the city; "lit" before those that carry a lamp at night. Fails when one of the kinds seen to be lamps is dark */ "posts" => { let m = data::map(&game)?; let lit = m.lamps()?; println!("{} lamps", lit.len()); let mut dark = vec![0x25a6b7b0d76a1200u64, 0x257af81e3e0f1200, 0x29f6d1d5f95912b0, 0x26d2c9087a591200, 0x26d2c70738591200, 0x2538d910c30f1200, 0x2a50972c115512b0]; for (u, n, b, names, at) in m.posts()? { let near = at.iter().filter(|p| lit.iter().any(|l| (l[0] as f64 - p[0]).hypot(l[2] as f64 - p[2]) < if b[0][0] < -4. { 5.5 } else { 4. } && l[1] as f64 > p[1] + 3.)).count(); if near * 2 > n { dark.retain(|d| *d != u); } println!("{} {u:016x} {n} x {:.1}..{:.1} y {:.1}..{:.1} z {:.1}..{:.1} {} at {:.0?}", if near * 2 > n { "lit" } else { "---" }, b[0][0], b[0][1], b[1][0], b[1][1], b[2][0], b[2][1], names.join("+"), &at[..at.len().min(2)]); } if !dark.is_empty() { println!("lamps that stay dark: {dark:x?}"); } Ok(dark.is_empty()) }
        /* every height the ground has at x,z */ "decks_at" => { let w = World::new(data::map(&game)?.collision(|_| true)?); for p in &a[1..] { let v: Vec<f64> = p.split(',').filter_map(|q| q.parse().ok()).collect(); let (mut top, mut all) = (400., vec![]); while let Some(g) = dsf::collision::Land::ground(&w, v[0], v[1], top) { all.push((g.h, g.kind)); top = g.h - 0.3; if all.len() > 9 { break; } } println!("{p}: {all:.1?}"); } Ok(true) } /* x0,z0,x1,z1,step,from: the height of the ground under `from`, a letter for each place */ "plan" => { let w = World::new(data::map(&game)?.collision(|_| true)?); let v: Vec<f64> = a[1].split(',').filter_map(|q| q.parse().ok()).collect(); let mut z = v[1]; while z <= v[3] { let mut x = v[0]; let mut s = String::new(); while x <= v[2] { s += &dsf::collision::Land::ground(&w, x, z, v[5]).map_or("   .".into(), |g| format!("{:4.0}", (g.h - v[5]) * 10.)); x += v[4]; } println!("{z:6.0} {s}"); z += v[4] * 2.; } Ok(true) } "tunnels" => { use dsf::roads::*; let r = Roads::read(&game)?; let w = World::new(data::map(&game)?.collision(|_| true)?); for i in 0..r.roads.len() as u32 { let long = r.roads[i as usize].long; let n = (long / 10.) as usize; let over: Vec<f64> = (0..n).filter_map(|k| { let p = r.at(i, k as f64 * 10. + 5.).0; let g = dsf::collision::Land::ground(&w, p[0], p[2], 400.)?; (g.h > p[1] + 4.5).then_some(g.h - p[1]) }).collect(); if over.len() >= 6 { /* a place on a lane in the covered part */ let s = (0..n).map(|k| k as f64 * 10. + 5.).filter(|s| { let p = r.at(i, *s).0; dsf::collision::Land::ground(&w, p[0], p[2], 400.).is_some_and(|g| g.h > p[1] + 4.5) }).nth(over.len() / 2).unwrap_or(long / 2.); let lane = r.lanes(i, s).iter().find(|l| l.way == 1).map_or(0., |l| l.mid); let (p, t) = r.beside(i, s, lane); println!("road {i} {} long {long:.0}, covered {} of {n}, by {:.1} m: {:.0},{:.0},{:.0} y {:.1}", r.roads[i as usize].name, over.len(), over.iter().sum::<f64>() / over.len() as f64, p[0], p[2], t[0].atan2(t[2]).to_degrees(), p[1]); } } Ok(true) } /* what the ground is at places x,z */ "ground" => { let w = World::new(data::map(&game)?.collision(|_| true)?); for p in &a[1..] { let Some((x, z)) = p.split_once(',').and_then(|(x, z)| Some((x.parse::<f64>().ok()?, z.parse::<f64>().ok()?))) else { continue }; let n = |x: f64, z: f64| dsf::collision::Land::ground(&w, x, z, 400.); let mut kinds = std::collections::BTreeMap::new(); for i in -20..20 { for j in -20..20 { if let Some(g) = n(x + i as f64, z + j as f64) { *kinds.entry(g.kind).or_insert(0) += 1; } } } println!("{x},{z}: {:?}, around it {kinds:?}", n(x, z)); } Ok(true) } /* materials whose path holds a word: kind of light, pictures, how the fine one repeats */ "materials" => { let m = data::map(&game)?; for q in m.materials.iter().filter(|q| q.path.contains(arg(1))) { println!("{} light {} {:?}", q.path, q.light, [0, 1, 2, 3, 4].map(|k| q.slot(k) >> 32)); } Ok(true) } "walls" => in_walls(&garage, &World::new(data::map(&game)?.collision(|_| true)?), arg(1), &a[2.min(a.len())..]),
            "game" => recorded(&drive, &data::map(&game)?), "police" => chase(&game, &garage, &data::map(&game)?), "decks" => decks(&game, &data::map(&game)?), "shift" => shift(&game, &garage, &data::map(&game)?),
            _ => Err("check game | beat FILE [car] | leap FILE X BEATS [car] | hits CAR FILES | walls FOLDER [drives] | track [car] | city [car] [seed] | turn [cars] | kerb [car] | cars | looks | roads [PNG] | sounds [WAV] [car] [city] | textures FOLDER [PART] | dump FOLDER [n]".into()),
        }
    };
    match go() { Ok(true) => dsf::system::leave(0), Ok(false) => dsf::system::leave(1), Err(e) => { eprintln!("Error: {e}"); dsf::system::leave(2) } }
}

/// The things of "Fuller streets": how many, why there are not more, and none in a wall, in a lane or in one another
fn street(game: &std::path::Path) -> Res {
    use dsf::{roads::*, street::*}; let r = Roads::read(game)?; let map = data::map(game)?; let mut world = World::new(map.collision(|_| true)?); world.sea = Some(std::sync::Arc::new(dsf::water::Sea { at: map.sea()? })); let (mut all, mut why, mut roads, mut long, mut bad, mut time) = ([0usize; 9], [0usize; 5], 0, 0., [0usize; 2], 0f64);
    for i in (0..r.roads.len() as u32).step_by(4) { let t = Instant::now(); let l = along(&r, &world, i, &|_| false); time = time.max(t.elapsed().as_secs_f64()); roads += 1; long += r.roads[i as usize].long; for q in &l { all[q.kind] += 1; let (s, x) = r.along(i, r.roads[i as usize].long / 2., q.at); bad[0] += world.wall(q.at[0], q.at[1] + 0.5, q.at[2]).is_some_and(|w| w.solid) as usize; bad[1] += r.around(q.at[0], q.at[2], 12.).iter().any(|(o, s)| { let (_, x) = r.along(*o, *s, q.at); (r.at(*o, *s).0[1] - q.at[1]).abs() < 2. && r.lanes(*o, *s).iter().any(|l| matches!(l.way, 1 | 2) && (l.mid - x).abs() < l.wide / 2.) }) as usize; let _ = (s, x); }
        let mut s = 9.; while s < r.roads[i as usize].long - 9. { for l in r.lanes(i, s).iter().filter(|l| l.way == 3) { let (p, t) = r.beside(i, s, l.mid + l.mid.signum() * (l.wide / 2. - 0.3)); why[match fits(&world, p, right(t), t, [0.3, 1., 0.3]) { Ok(_) => 4, Err(k) => k }] += 1; } s += 13.; } }
    // the bay: what is near each road at the water, how long a look takes, and where one sees a kind best
    let mut bay = dsf::sea::Bay::default(); let (mut best, mut seen, mut slow) = ([(1e9, [0.; 3]); 11], [0usize; 11], 0f64); let mut shore = 0; for i in (0..r.roads.len() as u32).step_by(3) { let (p, t) = r.at(i, r.roads[i as usize].long / 2.); if !(0..16).any(|k| { let a = k as f64 * 0.3927; world.sea.as_ref().is_some_and(|s| s.wet(p[0] + 160. * a.cos(), p[2] + 160. * a.sin())) }) { continue; } shore += 1; bay.now(&world, p, 20., 1.); let s = Instant::now(); let l = bay.now(&world, p, 20., 1.); slow = slow.max(s.elapsed().as_secs_f64()); for o in l { let d = len(sub(o.at, p)); seen[o.kind] += 1; for (q, a) in [(t, 0.), (mulk(t, -1.), 180.)] { if dot(norm(sub(o.at, p)), q) > 0.9 && d / dsf::sea::SIZES[o.kind].iter().fold(0f64, |a, b| a.max(*b)) < best[o.kind].0 { best[o.kind] = (d / dsf::sea::SIZES[o.kind].iter().fold(0f64, |a, b| a.max(*b)), [p[0].round(), p[2].round(), (t[0].atan2(t[2]).to_degrees() + a).round()]); } } } }
    println!("bay: {shore} roads at the water, seen from them by kind {seen:?}, a look takes up to {:.2} ms", slow * 1000.); for (k, b) in best.iter().enumerate() { println!("   kind {k}: best from {:?}, {:.1} times its size away", b.1, b.0); }
    let n: usize = all.iter().sum(); println!("street: {n} things on {roads} roads of {:.0} km, by kind {all:?}; places without ground {}, not level {}, wall {}, something there {}, free {}; in a wall {}, in a lane for cars {}; the slowest road {:.1} ms", long / 1000., why[0], why[1], why[2], why[3], why[4], bad[0], bad[1], time * 1000.); Ok(n > roads * 2 && bad[0] == 0 && bad[1] * 100 <= n)
}
fn crowd(game: &std::path::Path) -> Res {
    use dsf::{roads::*, traffic::*};
    let r = Roads::read(game)?;
    let world = World::new(data::map(game)?.collision(|_| true)?);
    let folk = dsf::people::figures(game, 99)?;
    let mut c = dsf::people::Crowd::new(&r, &folk.iter().collect::<Vec<_>>(), dsf::people::FULL, Some(dsf::people::Density::read(game)?));
    let mut sites = std::collections::BTreeMap::new();
    for (i, road) in r.roads.iter().enumerate() {
        let s = road.long / 2.;
        if r.lane(i as u32, s, 3, 0.).is_none() { continue; }
        let (p, z) = r.at(i as u32, s);
        sites.entry(((p[0]/1000.).floor() as i32, (p[2]/1000.).floor() as i32))
            .or_insert(Thing { at: p, z, long: 2.4, wide: 1., vel: [0.; 3] });
    }
    // The middle of the original's crowd at these places on 2026-12-30 (game 1.04, by day): where, how full (0x55E960), square metres of pavement, people after 6 s
    let known = [(-4264.6, 1325.3, 0.2222, 2376., 33), (-1706.5, -4013.6, 0.2222, 0., 4), (-432.7, 2086.0, 0.7778, 3044., 149), (839.3, 2228.5, 0.6526, 2787., 113), (1500.0, 1876.9, 0.7778, 2708., 132), (2000.0, 2576.9, 0.2222, 0., 4), (1200.0, 1276.9, 0.7778, 3847., 188), (-1000.0, 976.9, 1.0, 3238., 204), (-1400.0, 1276.9, 0.592, 3613., 134), (-700.2, 1578.0, 0.9717, 3357., 205), (-1200.0, 576.9, 0.809, 2829., 144)];
    let dense = dsf::people::Density::read(game)?; let mut alike = true;
    for (x, z, full, area, people) in known {
        let y = world.ground(x, z, 1e4).map_or(0., |g| g.h); let me = Thing { at: [x, y, z], z: [0., 0., 1.], long: 2.4, wide: 1., vel: [0.; 3] };
        c.hub = Some(me.at); c.fill(&r, &world, me); let first = c.all.len(); for _ in 0..100 { c.step(&r, &world, me, &[], &|_| false, 0.1); } let n = c.all.len();
        let ok = (dense.at(x, z) - full).abs() < 0.002 && (n as f64 - people as f64).abs() <= 5. && (c.pavement() - area).abs() <= 5.; alike &= ok;
        println!("place {x} {z}: density {:.4} (game {full}), pavement {:.0} m2 (game {area}), people {first}, after 10 s {n} (game {people}){}", dense.at(x, z), c.pavement(), if ok { "" } else { "  NOT ALIKE" });
    } c.hub = None;
    println!("Original target at density factor 1: 2.3625 per 10 m of active pavement before rounding (0x55E960)");
    let mut totals = [(0usize, 0usize, 0usize, 0usize, 0usize); 2];
    for me in sites.values() {
        c.fill(&r, &world, *me);
        for (k, (people, pairs, bins, peak, moving)) in totals.iter_mut().enumerate() {
            let start: Vec<_> = c.all.iter().map(|w| (w.id, w.pos)).collect();
            if k == 1 { for _ in 0..600 { c.step(&r, &world, *me, &[], &|_| false, 0.1); } }
            let mut counts = std::collections::HashMap::new();
            *people += c.all.len();
            for (i, w) in c.all.iter().enumerate() {
                *pairs += c.all[..i].iter().filter(|v| len(sub(v.pos, w.pos)) < 0.6).count();
                if let Some(key) = w.pavement_bin() { *counts.entry(key).or_insert(0usize) += 1; }
                *moving += start.iter().any(|&(id,p)| id == w.id && len(sub(p,w.pos)) > 10.) as usize;
            }
            *bins += counts.values().sum::<usize>();
            *peak = (*peak).max(counts.values().copied().max().unwrap_or(0));
            if counts.len() == 0 { return Ok(false); }
            if k == 1 { println!("site {:?} t={} people={} occupied={} peak={}", me.at, k*60, c.all.len(), counts.len(), counts.values().max().unwrap_or(&0)); }
        }
    }
    for (k, (n, pairs, on, peak, moved)) in totals.iter().enumerate() {
        println!("{} sites {}s: {n} people {pairs} pairs <0.6m, {on} on pavement, max {peak}/10m, {moved} displaced >10m", sites.len(), k*60);
    }
    // Nobody trembles: steps that go against the one before, at 30 pictures a second (0.1.6: 3.6 of 100, people who made way for each other went back at once)
    let (mut steps, mut back) = (0usize, 0usize); for me in sites.values().step_by(4) {
        c.fill(&r, &world, *me); let mut last: std::collections::HashMap<u64, (V3, V3)> = Default::default();
        for _ in 0..450 { c.step(&r, &world, *me, &[], &|_| false, 1. / 30.); last = c.all.iter().map(|w| { let (at, was) = last.get(&w.id).copied().unwrap_or((w.pos, [0.; 3])); let d = sub(w.pos, at); let d = [d[0], 0., d[2]]; steps += 1; back += (len(d) > 0.008 && len(was) > 0.008 && dot(d, was) < 0.) as usize; (w.id, (w.pos, d)) }).collect(); }
    } let tremble = back as f64 * 100. / steps.max(1) as f64; println!("people going to and fro: {back} of {steps} steps, {tremble:.2} %");
    Ok(alike && sites.len() > 1 && totals.iter().all(|t| t.2 > 0 && t.1 == 0) && totals[1].4 > 0 && steps > 10000 && tremble < 0.3)
}
