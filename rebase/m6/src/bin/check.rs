//! Tests without the window. The output is in the same words as in m4/check_*.js, so sprawdz.py reads both.
//!   check kroki               the same steps as in the web version (runs kroki.js in Node; or: check kroki file.json)
//!   check tor 62              measurements on a flat plane
//!   check miasto 62 1         15 minutes of random driving, seed 1
//!   check turn 62 171         turns on a flat plane
//!   check kerb 62             rocking on kerbs
//!   check auta                every car of the game: does it drive
//!   check zrzut FOLDER [n]    what was read from the game's files, every n-th car and cell, for dane.py
use dsf::{camera::Chase, collision::*, data::{self, Drive}, json::Json, map::Map, math::*, vehicle::*};
use std::{collections::{BTreeMap, HashMap}, time::Instant};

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

fn tor(d: &Drive) -> Res {
    let new = || { let mut c = Vehicle::new(d, &Flat); run(&mut c, &Flat, 2., |_| NONE, |_, _| {}); c };
    let c = new();
    println!("spoczynek: prędkość {} m/s, koła względem pozycji z gry [mm]: {}", f(len(c.vel), 4), c.wheels.iter().zip(&d.wheels).map(|(w, q)| f(1000. * (w.up + d.hub_y - q.0[1]), 1)).collect::<Vec<_>>().join(" "));
    let mut c = new(); let (mut t, mut shifts, mut last) = ([0.; 3], vec![], 1);
    run(&mut c, &Flat, 40., |_| Input { gas: 1., ..NONE }, |s, k| {
        for (i, v) in [50., 100., 150.].into_iter().enumerate() { if t[i] == 0. && k.speed() * 3.6 >= v { t[i] = s; } }
        if k.gear != last { shifts.push(format!("{last}->{} przy {}", k.gear, f(k.speed() * 3.6, 0))); last = k.gear; }
    });
    println!("pełny gaz: do 50/100/150 km/h {} ; maks. {} km/h (limit z gry {}), licznik {}; biegi: {}", t.map(|t| if t > 0. { f(t, 2) + " s" } else { "-".into() }).join(", "),
        f(c.speed() * 3.6, 1), f(c.p(160) * 0.447019 * 3.6, 1), f(c.shown(), 0), shifts.join(", "));
    let mut b = new(); b.vel = [0., 0., 26.82]; b.rolling(26.82, 3); let (q0, mut q1) = (b.pos[2], 0.);
    run(&mut b, &Flat, 3., |_| Input { brake: 1., ..NONE }, |_, k| if q1 == 0. && k.speed() < 0.1 { q1 = k.pos[2]; });
    println!("hamowanie z 60 mph: {} m", f(q1 - q0, 1));
    let (z0, v0, mut ts, mut stop) = (c.pos[2], c.speed(), 0., 0.);
    run(&mut c, &Flat, 10., |_| Input { brake: 1., ..NONE }, |s, k| if ts == 0. && k.speed() < 0.5 { ts = s; stop = k.pos[2]; });
    println!("hamowanie z {} km/h: {} s, {} m; potem wsteczny {} km/h", f(v0 * 3.6, 0), f(ts, 2), f(stop - z0, 1), f(c.speed() * 3.6, 1));
    for gas in [0., 1.] { for kmh in [30., 55., 80., 140.] {
        let mut c = new(); c.vel = [0., 0., kmh / 3.6]; c.rolling(kmh / 3.6, 3); let (mut yaw, mut slip, mut n) = (0., 0f64, 0.);
        run(&mut c, &Flat, 4., |_| Input { steer: 1., gas, ..NONE }, |s, k| if s > 2. { yaw += k.ang[1]; slip = slip.max(slide(k)); n += 1.; });
        println!("pełny skręt od {kmh} km/h, gaz {gas}: obrót {} st./s, kąt poślizgu do {} st., prędkość po 4 s {}, przechył Y {}", f(yaw / n * D, 1), f(slip * D, 1), f(c.speed() * 3.6, 0), f(c.y[1], 2));
    } }
    let on = |b: bool| b as i32 as f64;
    for i in 0..3 {
        let mut c = new(); let name = ["hamulec ręczny ze skrętem 1 s od 80", "skręt 0,3 s od 113 km/h", "pełny gaz ze skrętem od startu"][i];
        if i == 0 { c.vel = [0., 0., 80. / 3.6]; c.rolling(22., 2); } if i == 1 { c.vel = [0., 0., 31.4]; c.rolling(31.4, 3); }
        let (mut a, mut slip, mut peak) = (0., 0f64, 0f64);
        run(&mut c, &Flat, 5., |s| match i { 0 => Input { steer: on(s < 1.), hand: s < 1., ..NONE }, 1 => Input { steer: on(s < 0.3), gas: 0.3, ..NONE }, _ => Input { steer: 1., gas: 1., ..NONE } },
            |_, k| { a += k.ang[1] * STEP; peak = peak.max(k.ang[1]); if k.speed() > 3. { slip = slip.max(slide(k)); } });
        println!("{name}: obrót razem {} st., szczyt {} st./s, poślizg do {} st., na końcu {} km/h", f(a * D, 0), f(peak * D, 1), f(slip * D, 0), f(c.speed() * 3.6, 0));
    }
    Ok(true)
}

/// Does the car pass through walls or fall out of the map
fn miasto(d: &Drive, w: &World, seed: u64) -> Res {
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
    println!("miasto: {N} min losowej jazdy, {} km, do {} km/h, mocnych uderzeń {hits}, w powietrzu {} s", f(dist / 1000., 1), f(top, 0), f(air, 0));
    println!("  kroki ze środkiem auta w ścianie: {in_wall}, w bryle: {in_box}; powroty z pustki: {}; dach: {roof}; utknięcia przy przeszkodzie: {stuck}; NaN: {bad}; {} ms na sekundę jazdy",
        back.len(), f(cpu.elapsed().as_secs_f64() * 1000. / N as f64 / 60., 2));
    if !back.is_empty() { println!("  powroty: {}", back.join(" | ")); }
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
    for gas in [1., 0.] { let o = run(69., 1., &|_| Input { gas, steer: 1., ..NONE }); println!("skręt 1 s od 69 km/h, gaz {gas}: {} st./s (gra: 55-61 osobowe, 43 pickup), poślizg {}, prędkość na końcu {}", g(part(&o, 0.4, 0.9, |x| x.yaw), 0), g(top(&o), 0), g(o[end(&o)].v, 0)); }
    for kmh in [40., 55., 80., 120.] { let o = run(kmh, 5., &|_| Input { gas: 1., steer: 1., ..NONE });
        println!("gaz i pełny skręt 5 s od {}: {} st./s, poślizg do {}, koła {} st., prędkość {}", g(kmh, 0), g(part(&o, 2., 5., |x| x.yaw), 0), g(top(&o), 0), g(part(&o, 2., 5., |x| x.wheel), 0), g(o[end(&o)].v, 0)); }
    let o = run(74., 4., &|t| Input { steer: (t < 1.) as i32 as f64, hand: t < 0.6, ..NONE }); println!("ręczny 0,6 s ze skrętem od 74: obrót {} st. (gra: Charger 45, 370Z 52, CTS-V 49, Mito 88), poślizg do {}", g(o[end(&o)].turn, 0), g(top(&o), 0));
    let o = run(97., 10., &|t| Input { gas: 1., steer: if t < 1.2 { -1. } else if t < 2.4 { 1. } else { 0. }, hand: t < 0.6, ..NONE }); let last = o.iter().rfind(|x| x.slip > 5. || x.yaw.abs() > 10.);
    println!("drift na gazie od 97, wyjście: {} s (gra: 2,3-5,6), poślizg do {}", last.map_or("0".into(), |x| g(x.t, 1)), g(top(&o), 0));
    let o = run(100., 3., &|t| Input { gas: 1., steer: if t < 0.5 { 1. } else if t < 1. { -1. } else { 0. }, ..NONE }); println!("slalom na gazie od 100: poślizg do {}, po 3 s obrót {} st./s, prędkość {}", g(top(&o), 0), g(o[end(&o)].yaw, 0), g(o[end(&o)].v, 0));
}

/// A car standing with a wheel on the corner of a kerb must not rock
fn kerb(d: &Drive, w: &World, cells: &[P2]) -> Res {
    // biggest swing in seconds 3-6: height [mm], pitch, roll and heading [deg]; then how far the car moved
    let swing = |land: &dyn Land, at: V3, yaw: f64, hold: bool| {
        let mut c = Vehicle::new(d, land); c.place(land, at, yaw); let (mut lo, mut hi, p0) = ([1e9f64; 4], [-1e9f64; 4], c.pos);
        run(&mut c, land, 6., |_| Input { hand: hold, ..NONE }, |t, c| if t >= 3. { for (k, x) in [c.pos[1] * 1000., c.z[1] * D, c.x[1] * D, c.z[0].atan2(c.z[2]) * D].into_iter().enumerate() { lo[k] = lo[k].min(x); hi[k] = hi[k].max(x); } });
        [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2], hi[3] - lo[3], (c.pos[0] - p0[0]).hypot(c.pos[2] - p0[2])]
    };
    let mut out: [(&str, Vec<([f64; 5], String)>); 2] = [("sztuczny", vec![]), ("miasto", vec![])];
    for k in 0..4 { for yaw in [0., 20., 45., 90., 200.] { for e in [-0.06, -0.02, 0.02, 0.06] { for hold in [false, true] {
        let a: f64 = yaw / 57.2958; let h = d.wheels[k].0; let (x, z) = (h[0] * a.cos() + h[2] * a.sin(), -h[0] * a.sin() + h[2] * a.cos());
        out[0].1.push((swing(&Kerb, [e - x, 0.2, e / 2. - z], yaw, hold), format!("kolo {k} obrot {yaw} odsuniecie {e} reczny {}", hold as i32)));
    } } } }
    let mut r = Lcg(7, 16807); let (mut n, mut t) = (0, 0.);
    while n < 150 && t < 4e5 { // places where the height changes by 8-25 cm within 8 cm, not on a roof or stairs
        t += 1.; let c = &cells[(r.rnd() * cells.len() as f64) as usize]; let (x, z) = (c[0] + r.rnd() * 512., c[1] + r.rnd() * 512.);
        let Some(g) = w.ground(x, z, 1e4) else { continue }; let Some(q) = w.ground(x + 0.08, z + 0.03, g.h + 0.5) else { continue }; let step = (g.h - q.h).abs();
        if step < 0.08 || step > 0.25 || g.n[1] < 0.95 || q.n[1] < 0.95 || (0..8).any(|k| { let a = k as f64 * 0.785; w.ground(x + 6. * a.sin(), z + 6. * a.cos(), g.h + 2.).is_none_or(|e| (e.h - g.h).abs() > 0.6) }) { continue; }
        let yaw = r.rnd() * 360.; let a = yaw / 57.2958; let h = d.wheels[n % 4].0;
        out[1].1.push((swing(w, [x - h[0] * a.cos() - h[2] * a.sin(), g.h, z + h[0] * a.sin() - h[2] * a.cos()], yaw, n & 1 == 1), format!("{},{} obrot {} kolo {}", f(x, 2), f(z, 2), f(yaw, 0), n % 4))); n += 1;
    }
    let mut ok = true;
    for (k, q) in &out {
        if q.is_empty() { continue; }
        let m = |i: usize, p: f64| { let mut a: Vec<f64> = q.iter().map(|r| r.0[i]).collect(); a.sort_by(f64::total_cmp); f(a[(a.len() - 1).min((a.len() as f64 * p) as usize)], if i > 0 { 2 } else { 1 }) };
        let mut rocking: Vec<_> = q.iter().filter(|r| r.0[0] > 5. || r.0[1] > 0.3 || r.0[2] > 0.3).collect(); if *k == "sztuczny" { ok = rocking.is_empty(); }
        println!("{k:<9} prob {} | wahniecie po 3 s: wysokosc {} / {} / {} mm, pochylenie {} / {} st., przechyl {} / {} st. (mediana / najgorsze) | buja sie: {}", q.len(), m(0, 0.5), m(0, 0.95), m(0, 1.), m(1, 0.5), m(1, 1.), m(2, 0.5), m(2, 1.), rocking.len());
        rocking.sort_by(|a, b| b.0[2].total_cmp(&a.0[2])); for r in rocking.iter().take(4) { println!("    {} {}", r.0.map(|x| f(x, 2)).join(" "), r.1); }
    }
    Ok(ok)
}

// --- step by step against the web version

enum Slot<'a> { F(&'a mut f64), A(&'a mut [f64]), B(&'a mut bool), I(&'a mut i32), U(&'a mut usize), N(&'a mut u32), O(&'a mut Option<V3>), G(&'a mut Option<Surface>), S(&'a mut Option<Safe>) }
use Slot::*;
impl Slot<'_> {
    fn set(&mut self, j: &Json) {
        match self {
            F(x) => **x = j.f(), A(a) => for (i, x) in a.iter_mut().enumerate() { *x = j[i].f(); }, B(b) => **b = j.b(), I(i) => **i = j.f() as i32, U(i) => **i = j.f() as usize, N(i) => **i = j.f() as u32,
            O(o) => **o = (!j.is_null()).then(|| j.v3()), G(g) => **g = (!j.is_null()).then(|| Surface { h: j["h"].f(), n: j["n"].v3(), kind: j["type"].f() as i32 }), S(s) => **s = (!j.is_null()).then(|| safe(j)),
        }
    }
    /// Biggest difference
    fn off(&self, j: &Json) -> f64 {
        let list = |a: &[f64], j: &Json| a.iter().enumerate().map(|(i, x)| off(*x, j[i].f())).fold(0., f64::max); let either = |some: bool| if some == j.is_null() { f64::INFINITY } else { 0. };
        match self {
            F(x) => off(**x, j.f()), A(a) => list(a, j), B(b) => off(**b as i32 as f64, j.f()), I(i) => off(**i as f64, j.f()), U(i) => off(**i as f64, j.f()), N(i) => off(**i as f64, j.f()),
            O(o) => o.map_or(either(false), |v| either(true).max(list(&v, j))), G(g) => g.map_or(either(false), |g| either(true).max(off(g.h, j["h"].f())).max(list(&g.n, &j["n"])).max(off(g.kind as f64, j["type"].f()))),
            S(s) => s.map_or(either(false), |s| either(true).max(list(&s.pos, &j["pos"])).max(list(&s.q, &j["q"]))),
        }
    }
}
/// Relative for big numbers
fn off(a: f64, b: f64) -> f64 { let d = (a - b).abs() / b.abs().max(1.); if d.is_nan() { f64::INFINITY } else { d } }
fn safe(j: &Json) -> Safe { Safe { pos: j["pos"].v3(), q: [0, 1, 2, 3].map(|i| j["q"][i].f()) } }

fn car_slots(c: &mut Vehicle) -> Vec<(&'static str, Slot<'_>)> {
    vec![("pos", A(&mut c.pos)), ("q", A(&mut c.q)), ("vel", A(&mut c.vel)), ("ang", A(&mut c.ang)), ("X", A(&mut c.x)), ("Y", A(&mut c.y)), ("Z", A(&mut c.z)), ("steer", F(&mut c.steer)), ("stick", F(&mut c.stick)),
        ("gear", I(&mut c.gear)), ("shift", F(&mut c.shift)), ("rpm", F(&mut c.rpm)), ("shaft", F(&mut c.shaft)), ("clutch", F(&mut c.clutch)), ("open", B(&mut c.open)), ("auto", B(&mut c.auto)), ("tick", F(&mut c.tick)),
        ("react", F(&mut c.react)), ("axle", F(&mut c.axle)), ("bal", F(&mut c.bal)), ("level", F(&mut c.level)), ("push", A(&mut c.push)), ("gx", F(&mut c.gx)), ("side", F(&mut c.side)), ("hits", N(&mut c.hits)), ("hit", F(&mut c.hit)),
        ("time", F(&mut c.time)), ("lost", F(&mut c.lost)), ("was", A(&mut c.was)), ("shoe", A(&mut c.shoe)), ("help", F(&mut c.help)), ("hold", F(&mut c.hold)), ("bump", F(&mut c.bump)), ("rear", F(&mut c.rear)), ("front", F(&mut c.front)),
        ("down", U(&mut c.down)), ("older", S(&mut c.older)), ("safeAt", F(&mut c.safe_at)), ("rescues", N(&mut c.rescues))]
}
fn wheel_slots(w: &mut Wheel) -> Vec<(&'static str, Slot<'_>)> {
    vec![("up", F(&mut w.up)), ("spin", F(&mut w.spin)), ("c", F(&mut w.c)), ("load", F(&mut w.load)), ("heat", F(&mut w.heat)), ("smoke", F(&mut w.smoke)), ("roll", F(&mut w.roll)), ("rim", F(&mut w.rim)), ("over", F(&mut w.over)),
        ("lock", F(&mut w.lock)), ("slip", F(&mut w.slip)), ("ratio", F(&mut w.ratio)), ("slide", F(&mut w.slide)), ("brush", A(&mut w.brush)), ("lag", A(&mut w.lag)), ("touch", B(&mut w.touch)), ("ground", G(&mut w.ground)),
        ("contact", O(&mut w.contact)), ("spot", O(&mut w.spot)), ("vel", O(&mut w.vel)), ("fwd", O(&mut w.fwd)), ("axle", A(&mut w.axle)), ("side", A(&mut w.side))]
}
fn cam_slots(c: &mut Chase) -> Vec<(&'static str, Slot<'_>)> {
    vec![("shift", F(&mut c.shift)), ("up", A(&mut c.up)), ("head", A(&mut c.head)), ("pull", A(&mut c.pull)), ("fast", F(&mut c.fast)), ("sure", F(&mut c.sure)), ("turn", F(&mut c.turn)), ("rate", F(&mut c.rate)), ("vel", A(&mut c.vel)),
        ("jolt", F(&mut c.jolt)), ("back", A(&mut c.back))]
}
fn shot_slots(s: &mut dsf::camera::Shot) -> Vec<(&'static str, Slot<'_>)> {
    vec![("base", A(&mut s.base)), ("dir", A(&mut s.dir)), ("up", A(&mut s.up)), ("yaw", F(&mut s.yaw)), ("rate", F(&mut s.rate)), ("from", A(&mut s.from)), ("to", A(&mut s.to))]
}
/// Calls f for every value of the car and the camera together with its value from the web version
fn all(c: &mut Vehicle, cam: &mut Chase, j: &Json, f: &mut dyn FnMut(&str, &mut Slot, &Json)) {
    for (n, mut s) in car_slots(c) { f(n, &mut s, &j["car"][n]); }
    for (i, w) in c.wheels.iter_mut().enumerate() { for (n, mut s) in wheel_slots(w) { f(&format!("koło {n}"), &mut s, &j["car"]["wheels"][i][n]); } }
    for (n, mut s) in cam_slots(cam) { f(&format!("kamera {n}"), &mut s, &j["cam"][n]); }
    for i in 0..5 { f("kamera trail", &mut A(&mut cam.trail[i]), &j["cam"]["trail"][i]); }
    for (k, shot) in [("last", &mut cam.last), ("shot", &mut cam.shot)] { for (n, mut s) in shot_slots(shot) { f(&format!("kamera {k}.{n}"), &mut s, &j["cam"][k][n]); } }
}

fn steps(drive: &dyn Fn(u32) -> Result<Drive, String>, w: &World, file: &str) -> Res {
    const MOST: f64 = 1e-6; let j = Json::parse(&std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?)?; let mut ok = true;
    let mut worst = 0f64; let mut wrong = 0;
    for p in j["points"].arr() {
        let (x, y, z) = (p["x"].f(), p["y"].f(), p["z"].f()); let mut got = vec![]; w.surfaces(x, z, |s| got.push([s.h, s.n[0], s.n[1], s.n[2], s.kind as f64]));
        let mut e = if got.len() == p["all"].arr().len() { got.iter().enumerate().flat_map(|(i, s)| { let q = &p["all"][i]; (0..5).map(move |k| off(s[k], q[k].f())) }).fold(0., f64::max) } else { f64::INFINITY };
        e = e.max(G(&mut w.ground(x, z, y)).off(&p["ground"]));
        e = e.max(match w.wall(x, y, z) { None if p["wall"].is_null() => 0., Some(q) if !p["wall"].is_null() => A(&mut [q.depth, q.n[0], q.n[1], q.n[2], q.solid as i32 as f64]).off(&p["wall"]), _ => f64::INFINITY });
        if w.solids(x, z, 3.).len() != p["near"].f() as usize { e = f64::INFINITY; }
        worst = worst.max(e); wrong += (e > MOST) as usize; if e > MOST && wrong < 6 { println!("  inny punkt: {x} {y} {z}"); }
    }
    println!("kolizje: {} punktów, różnych {wrong}, największa różnica {worst:.1e}", j["points"].arr().len()); ok &= wrong == 0;

    let mut cars: HashMap<u32, Drive> = HashMap::new(); let mut errors: BTreeMap<String, (f64, usize, usize)> = BTreeMap::new(); let (mut bad, mut hit, mut fly) = (0, 0, 0); let cases = j["cases"].arr();
    for (i, q) in cases.iter().enumerate() {
        let id = q["id"].f() as u32; if !cars.contains_key(&id) { cars.insert(id, drive(id)?); }
        let mut c = Vehicle::new(&cars[&id], w); let mut cam = Chase::new(&c);
        all(&mut c, &mut cam, &q["before"], &mut |_, s, j| s.set(j)); c.safe = safe(&q["before"]["car"]["safe"]);
        let input = Input { gas: q["input"]["gas"].f(), brake: q["input"]["brake"].f(), steer: q["input"]["steer"].f(), hand: q["input"]["hand"].b() };
        for k in 0..10 { c.step(w, input); if k & 1 == 1 { cam.step(&c); } }
        hit += (c.bump == c.time || c.hit > 0.3) as usize; fly += (c.down < 4) as usize;
        let mut most = 0f64; let mut note = |n: &str, e: f64| { let q = errors.entry(n.into()).or_insert((0., 0, 0)); if e > q.0 { q.0 = e; q.2 = i; } q.1 += (e > MOST) as usize; most = most.max(e); };
        all(&mut c, &mut cam, &q["after"], &mut |n, s, j| note(n, s.off(j)));
        let v = cam.view(&c, 0.3, 0.2, 0.1); note("obraz kamery", A(&mut [v.eye[0], v.eye[1], v.eye[2], v.at[0], v.at[1], v.at[2], v.fov]).off(&q["view"])); note("licznik", off(c.shown(), q["shown"].f()));
        bad += (most > MOST) as usize;
    }
    println!("jazda: {} odcinków po 10 kroków ({hit} ze zderzeniem, {fly} z kołem w powietrzu), różnych {bad} (próg {MOST:.0e})", cases.len()); ok &= bad == 0 && !cases.is_empty();
    let mut list: Vec<_> = errors.into_iter().collect(); list.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    for (n, (e, over, at)) in list.iter().take(if bad > 0 { 25 } else { 5 }) { println!("  {n:<22} do {e:.1e}, ponad próg {over}, najgorszy odcinek {at}"); }
    println!("{}", if ok { "Zgodne z wersją web" } else { "ROZNICE" });
    Ok(ok)
}

/// The nine cells used by the web version, so that the numbers of both can be compared
fn nine(m: &Map) -> Result<Vec<CellData>, String> { let (a, b) = cell_key(-432.667, 2009.081); m.collision(|c| { let (x, z) = cell_key(c.min[0] + 1., c.min[1] + 1.); (x - a).abs() < 2 && (z - b).abs() < 2 }) }

/// Every car: ten seconds of full gas, then turning and braking, on a flat plane
fn cars(g: &dsf::cars::Garage) -> Res {
    let all = dsf::jobs::all(g.list.len(), |i| { let id = g.list[i].id; let go = || -> Result<(usize, usize, f64, f64), String> {
        let car = g.load(id, 0)?; let mut c = Vehicle::new(&car.drive, &Flat); run(&mut c, &Flat, 12., |t| Input { gas: (t > 1.) as i32 as f64, ..NONE }, |_, _| {}); let fast = c.speed() * 3.6; run(&mut c, &Flat, 6., |t| Input { steer: 1., brake: (t > 3.) as i32 as f64, ..NONE }, |_, _| {});
        if !c.pos.iter().chain(&c.vel).all(|v| v.is_finite()) { return Err("NaN".into()); } if c.pos[1].abs() > 3. || c.y[1] < 0.5 { return Err(format!("leży albo odleciało: wysokość {}, pion {}", f(c.pos[1], 1), f(c.y[1], 2))); } Ok((car.drive.wheels.len(), c.gears.len(), fast, c.speed() * 3.6))
    }; dsf::pack::guarded(&format!("{id} {}", g.list[i].class), go) });
    let bad: Vec<&String> = all.iter().filter_map(|r| r.as_ref().err()).collect(); let good: Vec<_> = g.list.iter().zip(&all).filter_map(|(i, r)| r.as_ref().ok().map(|r| (i, r))).collect(); let slow: Vec<String> = good.iter().filter(|q| q.1.2 < 30.).map(|q| format!("{} {}", q.0.id, q.0.class)).collect();
    println!("auta: {} z {} jeździ, najszybsze po 11 s {} km/h; na 6 kołach: {}; prawie stoi (przyczepy): {}", good.len(), all.len(), f(good.iter().map(|q| q.1.2).fold(0., f64::max), 0), good.iter().filter(|q| q.1.0 == 6).count(), if slow.is_empty() { "nic".into() } else { slow.join(", ") });
    for b in &bad { println!("  {b}"); } Ok(bad.is_empty())
}

/// Files for dane.py: every number as it goes to the graphics card and to the physics
fn dump(g: &dsf::cars::Garage, m: &Map, dir: &str, step: usize) -> Res {
    use dsf::{gpu::bytes, map::Shells}; let dir = std::path::Path::new(dir); std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; let save = |n: String, b: Vec<u8>| std::fs::write(dir.join(&n), b).map_err(|e| format!("{n}: {e}")); let one = |b: &mut Vec<u8>, x: &[u8]| { b.extend((x.len() as u32).to_le_bytes()); b.extend(x); };
    let words = |v: &[f64]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(); let step = step.max(1);
    for r in dsf::jobs::all(g.list.len().div_ceil(step), |i| -> Result<(), String> {
        let id = g.list[i * step].id; let c = g.load(id, dsf::cars::ALL)?; let mut b = vec![]; let d = &c.drive; one(&mut b, &words(&d.params)); one(&mut b, &words(&d.wheels.iter().flat_map(|w| [w.0[0], w.0[1], w.0[2], w.1]).chain([d.hub_y]).chain(d.min).chain(d.max).collect::<Vec<_>>()));
        one(&mut b, &words(&c.paints.iter().flat_map(|p| p.c2.into_iter().chain(p.c3).chain([p.power, p.bias, p.reflect, p.reflect_power, p.sheen, p.sheen_power])).collect::<Vec<_>>())); one(&mut b, &(c.materials.len() as u32).to_le_bytes());
        for m in &c.materials {
            one(&mut b, format!("{}|{:?}|{:?}|{}|{}|{:?}", m.name, m.kind, m.mask, m.packed, m.inside, m.groups).as_bytes()); one(&mut b, &words(&[m.spec, m.spec_power, m.reflect, m.f0, m.fresnel, m.colour[0], m.colour[1], m.colour[2]])); one(&mut b, bytes(&m.verts));
            match m.tex { Some(t) => { let p = c.textures[t].rgba()?; one(&mut b, &bytes(&[p.w as u32, p.h as u32]).iter().copied().chain(p.px).collect::<Vec<u8>>()); } None => one(&mut b, &[]) }
        }
        save(format!("auto-{id}"), b)
    }) { r?; }
    for r in dsf::jobs::all(m.cells.len().div_ceil(step), |i| -> Result<(), String> {
        let n = i * step; let c = &m.cells[n]; let mut b = vec![]; one(&mut b, &words(&c.min));
        for q in [m.detail(n)?, m.plain(n, Shells::All)?] { one(&mut b, &q.groups.iter().flat_map(|g| m.materials[g.material].uid.to_le_bytes().into_iter().chain((g.first as u32).to_le_bytes()).chain((g.count as u32).to_le_bytes())).collect::<Vec<u8>>()); one(&mut b, &q.verts); one(&mut b, bytes(&q.index)); }
        save(format!("komorka-{}", c.name), b)
    }) { r?; }
    let mut b = vec![]; for q in &m.materials { let v = |n: &str, or| q.four(n, or); one(&mut b, format!("{:016x}|{}|{}|{}", q.uid, q.path, q.light, q.leaf).as_bytes());
        one(&mut b, &words(&[q.number("g_hAlphaTestRefValue", -1.), q.blend() as i32 as f64, q.atlas() as i32 as f64, q.number("g_hSpecularPower", 0.)].into_iter().chain(v("g_vecClosedupDetailedMapParams", [1., 1., 1., 0.])).chain(v("g_vec3LinesTint", [1.; 4])).collect::<Vec<_>>())); } save("materialy".into(), b)?;
    for c in m.collision(|_| true)?.iter().step_by(step) { let mut b = vec![]; one(&mut b, &words(&c.min)); one(&mut b, &c.terrain); one(&mut b, &words(c.boxes.concat().as_slice())); save(format!("kolizja-{}-{}", c.min[0], c.min[1]), b)?; }
    println!("zapisane: co {step}. z {} aut i {} komórek", g.list.len(), m.cells.len()); Ok(true)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let arg = |i: usize| a.get(i).map(|s| s.as_str()).unwrap_or(""); let id = |i: usize| arg(i).parse().unwrap_or(62);
    let go = || -> Res {
        let game = data::need_game()?; let garage = data::garage(&game)?; let drive = |id| -> Result<Drive, String> { Ok(garage.load(id, 0)?.drive) }; let world = || -> Result<World, String> { Ok(World::new(nine(&data::map(&game)?)?)) };
        match arg(0) {
            "tor" => tor(&drive(id(1))?),
            "miasto" => miasto(&drive(id(1))?, &world()?, arg(2).parse().unwrap_or(1)),
            "turn" => { for i in 1..a.len().max(2) { turns(id(i), garage.list.iter().find(|c| c.id == id(i)).map_or("", |c| c.class.as_str()), &drive(id(i))?); } Ok(true) }
            "kerb" => { let c = nine(&data::map(&game)?)?; let mins: Vec<P2> = c.iter().map(|c| c.min).collect(); kerb(&drive(id(1))?, &World::new(c), &mins) }
            "auta" => cars(&garage),
            "zrzut" => { dump(&garage, &data::map(&game)?, arg(1), arg(2).parse().unwrap_or(1))?; for q in &dsf::media::Media::load(&game)?.skies { let b = q.turn.to_le_bytes().iter().chain(dsf::gpu::bytes(&q.px)).copied().collect::<Vec<u8>>(); std::fs::write(std::path::Path::new(arg(1)).join(format!("niebo-{}", q.name)), b).map_err(|e| e.to_string())?; } Ok(true) }
            "kroki" if arg(1).is_empty() => {
                let file = std::env::temp_dir().join(format!("dsf-kroki-{}.json", std::process::id())); let path = file.to_string_lossy();
                let ran = std::process::Command::new("node").arg(concat!(env!("CARGO_MANIFEST_DIR"), "/kroki.js")).arg(&file).status().map_err(|e| format!("node: {e}"))?;
                let r = if ran.success() { steps(&drive, &world()?, &path) } else { Err("kroki.js nie przeszedł".into()) }; let _ = std::fs::remove_file(&file); r
            }
            "kroki" => steps(&drive, &world()?, arg(1)),
            _ => Err("check kroki [FILE] | tor [car] | miasto [car] [seed] | turn [cars] | kerb [car] | auta | zrzut FOLDER [n]".into()),
        }
    };
    match go() { Ok(true) => {} Ok(false) => std::process::exit(1), Err(e) => { eprintln!("Błąd: {e}"); std::process::exit(2) } }
}
