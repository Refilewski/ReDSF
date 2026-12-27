//! Tests without the window. test.py reads the numbers from the output.
//!   check game                beat by beat against driving recorded in the game (physics/logs), and the road under its wheels
//!   check beat FILE 62        every beat of one recording, the game next to ours (compare writes such files)
//!   check hits 62 FILES       blows against walls in such recordings, the game next to ours
//!   check track 62            measurements on a flat plane
//!   check city 62 1           15 minutes of random driving, seed 1
//!   check turn 62 171         turns on a flat plane
//!   check kerb 62             rocking on kerbs
//!   check cars                every car of the game: does it drive
//!   check textures FOLDER     every texture of the city and the cars, with a list of what uses them, for hd.py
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
const NONE: Input = Input { gas: 0., brake: 0., steer: 0., hand: false };
fn slide(c: &Vehicle) -> f64 { (c.vel[0] * c.x[0] + c.vel[2] * c.x[2]).atan2(c.speed()).abs() }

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
        let mut i = 0.; while i < 60. / STEP {
            let t = i * STEP; i += 1.;
            if t > until { until = t + 0.3 + r.rnd() * 1.5; let q = r.rnd(); input = Input { gas: (q < 0.85) as i32 as f64, brake: (q > 0.92) as i32 as f64, steer: if r.rnd() < 0.5 { 0. } else { r.rnd() * 2. - 1. }, hand: r.rnd() < 0.08 }; }
            c.step(w, input);
            let l = (c.pos[0] - prev[0]).hypot(c.pos[2] - prev[2]); if l < 2. { dist += l; } prev = c.pos; top = top.max(c.speed() * 3.6); let [x, y, z] = c.pos;
            if w.wall(x, y, z).is_some_and(|q| q.solid || q.depth < 0.8) { in_wall += 1; }
            if w.solids(x, z, 0.).iter().any(|b| b.lo < y && b.hi > y && inside(&b.hull, x, z) && !(b.thin() && b.slab(x, z).is_some_and(|s| s.0 < y))) { in_box += 1; }
            if !c.pos.iter().all(|v| v.is_finite()) { bad += 1; }
            if c.down == 0 { air += STEP; }
            let mut again = |c: &mut Vehicle| { let at = start(&mut r); c.place(w, at, r.rnd() * 360.); c.pos };
            if c.rescues > 0 { c.rescues = 0; back.push(c.pos.map(|v| f(v, 0)).join(",")); prev = again(&mut c); }
            still = if c.speed().abs() < 1. { still + STEP } else { 0. };
            if still > 2. { if c.y[1] < 0.5 { roof += 1; } else { stuck += 1; } still = 0.; hits += c.hits; prev = again(&mut c); }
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
    stand(c, a); c.steer = -fl(a, 0xBC) * RAW; c.hold = fl(a, 0xA0); c.bal = fl(a, 0xD20); c.side = fl(a, 0xD24); c.react = fl(a, 0xD30); c.gx = fl(a, 0xD54); c.push = [fl(a, 0xD64), fl(a, 0xD68)]; c.was = v3(a, 0xD34); c.shoe = [fl(a, 0x84), fl(a, 0x88)];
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
        let w = World::new(m.collision(|c| near.contains(&cell_key(c.min[0] + 1., c.min[1] + 1.)))?); let mut c = Vehicle::new(d, &Flat); let mine = pairs(&c, r[0].a); let input = |i: usize| Input { gas: fl(r[i].a, 0xC8).max(0.), brake: fl(r[i].a, 0xCC).max(0.), steer: -fl(r[i].a, 0xDC), hand: r[i].b[0xD0] != 0 };
        println!("{}", name.rsplit(['/', '\\']).next().unwrap_or("")); let mut i = 1; let mut last = 0;
        while i + 5 < r.len() {
            let (a, next) = (r[i].a, r[i + 1].a); if len(v3(a, 0x40)) < 0.5 { i += 1; continue; } recall(&mut c, a, r[i].b, &mine); c.forces(input(i)); let own = |v: V3| [dot(v, c.x), dot(v, c.y), dot(v, c.z)];
            let (jump, turn) = (own(sub(v3(next, 0x40), c.vel)), dot(sub(v3(next, 0x50), c.ang), c.y)); if jump[0].hypot(jump[2]) < 0.4 { i += 1; continue; }
            // where the push crosses the front of the car, from what it did to the turning
            let iy = c.p(16) * c.p(26) / c.mass; let at = (jump[0] * c.hi[2] - turn * iy) / jump[2]; let h = c.heading(); let push = (c.x[0] * jump[0] + c.z[0] * jump[2]).atan2(c.x[2] * jump[0] + c.z[2] * jump[2]) * D;
            print!("  {i:3} {:5.1} km/h side {:5.1} heading {h:6.1} turning {:6.1} | game: dv {:6.2} {:6.2} dw {:7.1} push {push:6.1} deg place x {at:5.2} (car {:.2} {:.2})", dot(v3(a, 0x40), c.z) * 3.6, dot(v3(a, 0x40), c.x) * 3.6, dot(v3(a, 0x50), c.y) * D, jump[0], jump[2], turn * D, c.hi[0], c.hi[2]);
            if i > last + 4 || last == 0 { // from two beats before to three after
                let s = i - 1; recall(&mut c, r[s].a, r[s].b, &mine); let e = i + 4; let mut seen = vec![];
                c.q = quat(c.x, c.y, c.z); for k in s..e { if k > s { let u = input(k); c.stick = u.steer; c.beat(&w, u); } else { c.forces(input(k)); } for _ in 0..10 { c.go(&w, TICK / 10.); if let Some(b) = c.blows.first() { seen.push(format!("[{:.2} {:.2} n {:.0} v {:.1}]", b.0[0] - c.com[0], b.0[2] - c.com[2], { let n = add(mulk(c.x, b.1[0]), c.z, b.1[2]); n[0].atan2(n[2]) * D }, b.2)); } } }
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
fn beat_by_beat(name: &str, d: &Drive, r: &[Beat], bad: &mut Vec<String>, show: bool) {
    let mut c = Vehicle::new(d, &Flat); let mine = pairs(&c, r[0].a); let mut e: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
    for i in 1..r.len() - 1 {
        let (a, b, next) = (r[i].a, r[i].b, r[i + 1].a); let vel = v3(a, 0x40); if vel[0] == 0. && vel[2] == 0. { continue; }
        let mut err = |k: String, ours: f64, game: f64| e.entry(k).or_default().push(((ours - game).abs(), game.abs()));
        recall(&mut c, a, b, &mine);
        c.forces(Input { gas: fl(a, 0xC8).max(0.), brake: fl(a, 0xCC).max(0.), steer: -fl(a, 0xDC), hand: b[0xD0] != 0 });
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
            tilt(&mut road, i, Some(c.pos)); track(&mut c, i); let stick = -fl(r[i + 1].a, 0xDC); c.stick = stick; c.beat(&road, Input { gas: gas(i), brake: fl(r[i].b, 0xCC), steer: stick, hand: r[i].b[0xD0] != 0 });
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
fn dump(g: &dsf::cars::Garage, m: &Map, dir: &str, step: usize) -> Res {
    use dsf::{gpu::bytes, map::Shells}; let dir = std::path::Path::new(dir); std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; let save = |n: String, b: Vec<u8>| std::fs::write(dir.join(&n), b).map_err(|e| format!("{n}: {e}")); let one = |b: &mut Vec<u8>, x: &[u8]| { b.extend((x.len() as u32).to_le_bytes()); b.extend(x); };
    let words = |v: &[f64]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(); let step = step.max(1);
    for r in dsf::jobs::all(g.list.len().div_ceil(step), |i| -> Result<(), String> {
        let id = g.list[i * step].id; let c = g.load(id, dsf::cars::ALL)?; let mut b = vec![]; let d = &c.drive; one(&mut b, &words(&d.params)); one(&mut b, &words(&d.wheels.iter().flat_map(|w| [w.0[0], w.0[1], w.0[2], w.1]).chain([d.hub_y]).chain(d.min).chain(d.max).collect::<Vec<_>>()));
        one(&mut b, &words(&c.paints.iter().flat_map(|p| p.c2.into_iter().chain(p.c3).chain([p.power, p.bias, p.reflect, p.reflect_power, p.sheen, p.sheen_power])).collect::<Vec<_>>())); one(&mut b, &(c.materials.len() as u32).to_le_bytes());
        for m in &c.materials {
            one(&mut b, format!("{}|{:?}|{:?}|{}|{}|{:?}", m.name, m.kind, m.mask, m.packed, m.inside, m.groups).as_bytes()); one(&mut b, &words(&[m.spec, m.spec_power, m.reflect, m.f0, m.fresnel, m.colour[0], m.colour[1], m.colour[2]])); one(&mut b, bytes(&m.verts));
            match m.tex { Some(t) => { let p = c.textures[t].1.rgba()?; one(&mut b, &bytes(&[p.w as u32, p.h as u32]).iter().copied().chain(p.px).collect::<Vec<u8>>()); } None => one(&mut b, &[]) }
        }
        save(format!("car-{id}"), b)
    }) { r?; }
    for r in dsf::jobs::all(m.cells.len().div_ceil(step), |i| -> Result<(), String> {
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
fn sheets(g: &dsf::cars::Garage, m: &Map, dir: &str) -> Res {
    let dir = std::path::Path::new(dir); std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; let mut list: BTreeMap<u64, [String; 4]> = BTreeMap::new(); let save = |u: u64, d: &dsf::pack::Dds| std::fs::write(dir.join(format!("{u:016x}.dds")), &d.bytes).map_err(|e| e.to_string());
    for q in m.materials.iter().filter(|q| q.light != dsf::map::light::FAR) { for (k, slot) in dsf::city::SLOTS.iter().enumerate() { let u = q.texture(slot); let Some(e) = m.textures.get(&u) else { continue }; let cut = q.number("g_hAlphaTestRefValue", -1.);
        let l = list.entry(u).or_insert_with(|| ["city".into(), String::new(), String::new(), q.path.clone()]); if l[1].is_empty() { save(u, &m.texture(*e)?)?; } for (i, x) in [(1, format!("{k}{}{}{}", if q.leaf { "l" } else { "" }, if q.blend() { "b" } else { "" }, if q.atlas() { "a" } else { "" })), (2, format!("{cut}"))] { if !l[i].split(' ').any(|y| y == x) { if !l[i].is_empty() { l[i].push(' '); } l[i] += &x; } } } }
    for r in dsf::jobs::all(g.list.len(), |i| g.load(g.list[i].id, dsf::cars::ALL)) { let c = r?; for (i, (u, d)) in c.textures.iter().enumerate() { if list.contains_key(u) { continue; } save(*u, d)?; let q: Vec<&dsf::cars::Material> = c.materials.iter().filter(|q| q.tex == Some(i)).collect();
        list.insert(*u, ["car".into(), (if q.iter().any(|q| q.packed) { "channels" } else { "picture" }).into(), String::new(), q[0].name.clone()]); } }
    let text: String = list.iter().map(|(u, l)| format!("{u:016x}\t{}\n", l.join("\t"))).collect(); std::fs::write(dir.join("list.tsv"), text).map_err(|e| e.to_string())?; println!("textures: {}", list.len()); Ok(true)
}

/// The file with the two looks: read back as written, and one from before them is all modern
fn looks() -> bool {
    use dsf::render::{Looks, Style}; let mut a = Looks::new(); a.change(Style { edges: 0, sync: 2, lag: false, ..a.style() }); a.now = 0; a.change(Style { film: 1, ..a.style() }); let mut b = Looks::new(); b.read(&a.text());
    let mut old = Looks::new(); old.read(&Style { paths: true, mood: 3, ..Style::new() }.text()); let new = Looks::new();
    let ok = [a == b, a.all[2].edges == 0 && a.all[0].edges == 1, a.all[2].sync == 2 && a.all[0].sync == 2, old.now == 2 && old.style().paths && old.all[0] == new.all[0]]; println!("looks: {}", if ok.iter().all(|x| *x) { "written and read back the same".into() } else { format!("{ok:?}") }); ok.iter().all(|x| *x)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let arg = |i: usize| a.get(i).map(|s| s.as_str()).unwrap_or(""); let id = |i: usize| arg(i).parse().unwrap_or(62);
    let go = || -> Res {
        let game = data::need_game()?; let garage = data::garage(&game)?; let drive = |id| -> Result<Drive, String> { Ok(garage.load(id, 0)?.drive) }; let world = || -> Result<World, String> { Ok(World::new(nine(&data::map(&game)?)?)) };
        match arg(0) {
            "track" => track(&drive(id(1))?),
            "city" => city(&drive(id(1))?, &world()?, arg(2).parse().unwrap_or(1)),
            "turn" => { for i in 1..a.len().max(2) { turns(id(i), garage.list.iter().find(|c| c.id == id(i)).map_or("", |c| c.class.as_str()), &drive(id(i))?); } Ok(true) }
            "kerb" => { let c = nine(&data::map(&game)?)?; let mins: Vec<P2> = c.iter().map(|c| c.min).collect(); kerb(&drive(id(1))?, &World::new(c), &mins) }
            "cars" => cars(&garage),
            "looks" => Ok(looks()),
            "textures" => sheets(&garage, &data::map(&game)?, arg(1)),
            "dump" => { dump(&garage, &data::map(&game)?, arg(1), arg(2).parse().unwrap_or(1))?; for q in &dsf::media::Media::load(&game)?.skies { let b = q.turn.to_le_bytes().iter().chain(dsf::gpu::bytes(&q.px)).copied().collect::<Vec<u8>>(); std::fs::write(std::path::Path::new(arg(1)).join(format!("sky-{}", q.name)), b).map_err(|e| e.to_string())?; } Ok(true) }
            "beat" => { let file = std::fs::read(arg(1)).map_err(|e| format!("{}: {e}", arg(1)))?; beat_by_beat("beat", &drive(id(2))?, &beats(&file)?, &mut vec![], true); Ok(true) }
            "hits" => blows(&drive(id(1))?, &data::map(&game)?, &a[2..]),
            "game" => recorded(&drive, &data::map(&game)?),
            _ => Err("check game | beat FILE [car] | hits CAR FILES | track [car] | city [car] [seed] | turn [cars] | kerb [car] | cars | looks | textures FOLDER | dump FOLDER [n]".into()),
        }
    };
    match go() { Ok(true) => {} Ok(false) => std::process::exit(1), Err(e) => { eprintln!("Error: {e}"); std::process::exit(2) } }
}
