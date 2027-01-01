//! The game played after a script instead of by a person, and recorded: with the instruments, Shift, the menu and the sounds. A film (studio.rs) shows a take again and knows nothing of them.
//!   ReDSF.exe --play x.play --out x.mp4 [--still 1,4.5] [--from 2] [--draft]     --still: only pictures x-1.png ... of these seconds; --from: recorded from this second on, played from the beginning. Needs ffmpeg
//! First how it begins, one thing a line: size 2560x1080 | fps 60 | blend 1 (2 with fps 120: a film of 60, blended) | samples 1, shutter 180 (as in a film) | style look=modern2 quality=best | car 62 | paint 0 | at x,z,heading | plate 1000 (flat asphalt without an end at that height, for measuring; traffic 0, people 0) | traffic 36 | people 36 | police 1 | steps 240 (of the physics, before the first picture) | long 12 | keep NAME (the drive also becomes a take)
//!   ReDSF.exe --try a.play b.play ...     tried instead of recorded: without a graphics card, a driver or a window (blank.rs), as fast as the processor can. Drawn is nothing, everything else runs as for the player.
//!   There `3 want speed > 40` says what must be true at that second (names: `Game::now`; > < >= <= or = with a tolerance: `want speed = 40 2`), and `1.5 tell speed siren` writes values down.
//! Then what happens, by the second (`3.5 boost 1`), and it stays so until it is said again:
//!   gas, brake, steer (left above 0), hand, boost, ram, horn: 0-1 | pilot 0.5 (it drives by itself, as wild as that; pilot off) | speed 30 (at once, m/s) | camera 0-3 (3: the driver's eyes) | look 1.57 (left above 0; 3.1416: back) | stick 0 -1 (the right stick of a pad: right, up above 0) | mouse 300 -80 (counts to the right and down, 1200 a second) | beyond free-mouse (what the original does not have, `beyond.rs`; nothing after it: all off) | hud 0 | pad xbox, sony, off (whose signs the hints carry) | hint | style ... | fuel 100 | bar 3 (the upgrade of the boost, 0-3, full) | map 1 | police 2 (so many come from behind)
//!   shift (up, or into the car that is meant) | home | climb 1 | fly ahead right | turn right down (radians a second) | seek 1 (flies to the nearest other car and stays above it)
//!   behind D V [truck] (the player D metres behind the nearest other car, at V m/s) | aim 1 (steers after that car until it is passed) | prop D V tall nth [hydrant] (before something on the street) | chase 2 (so many police cars come from behind) | menu main (menu off) | key 150 (scan code, hexadecimal; in the menu too)
use super::*; use studio::{takes_dir, wav, Coded, Mix, Writer}; use dsf::{pilot::Pilot, wwise::RATE};

/// `speed > 40`, `x = 12.5 0.1`: name, sign, number, how far off it may be
fn wish(t: &str) -> Res<(String, String, f64, f64)> {
    let w: Vec<&str> = t.split_whitespace().collect(); let bad = || format!("want {t}: a name, one of > < >= <= =, a number, and after = how far off it may be"); if !(3..=4).contains(&w.len()) || !matches!(w[1], ">" | "<" | ">=" | "<=" | "=") { return Err(bad()); }
    Ok((w[0].into(), w[1].into(), w[2].parse().map_err(|_| bad())?, w.get(3).map_or(Ok(1e-6), |x| x.parse()).map_err(|_| bad())?))
}
fn holds(is: f64, sign: &str, n: f64, off: f64) -> bool { match sign { ">" => is > n, "<" => is < n, ">=" => is >= n, "<=" => is <= n, _ => (is - n).abs() <= off } }

struct Script { size: (i32, i32), fps: f64, blend: usize, samples: usize, shutter: f64, style: String, car: u32, paint: usize, at: Option<[f64; 3]>, plate: Option<f64>, traffic: f64, people: f64, police: f64, steps: usize, long: f64, keep: Option<String>, all: Vec<(f64, String, String)> }
fn read(text: &str) -> Res<Script> {
    let mut s = Script { size: (1920, 1080), fps: 60., blend: 1, samples: 1, shutter: 180., style: "look=modern2 quality=best".into(), car: 62, paint: 0, at: None, plate: None, traffic: 36., people: 36., police: 0., steps: 240, long: 10., keep: None, all: vec![] };
    for (i, l) in text.lines().enumerate() {
        let l = l.split('#').next().unwrap_or("").trim(); let Some((what, rest)) = l.split_once(' ').map(|(a, b)| (a, b.trim())) else { if l.is_empty() { continue; } return Err(format!("line {}: {l}: half a line", i + 1)) }; let bad = || format!("line {}: {l}", i + 1); let num = || rest.parse::<f64>().map_err(|_| bad());
        if let Ok(t) = what.parse::<f64>() { let (w, r) = rest.split_once(' ').unwrap_or((rest, "")); s.all.push((t, w.into(), r.trim().into())); continue; }
        match what {
            "size" => { let (w, h) = rest.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or_else(bad)?; s.size = (w, h); } "style" => s.style = rest.into(), "keep" => s.keep = Some(rest.into()),
            "at" => { let v: Vec<f64> = rest.split(',').filter_map(|x| x.parse().ok()).collect(); s.at = Some(v.try_into().map_err(|_| bad())?); }
            "plate" => { let h = num()?; if !(250. ..=5000.).contains(&h) { return Err(bad()); } s.plate = Some(h); }
            "fps" => s.fps = num()?, "blend" => { let n = num()?; if !(1. ..=8.).contains(&n) || n.fract() > 0. { return Err(bad()); } s.blend = n as usize; } "samples" => s.samples = dsf::film::samples(num()?)?, "shutter" => s.shutter = dsf::film::shutter(num()?)?, "car" => s.car = num()? as u32, "paint" => s.paint = num()? as usize, "traffic" => s.traffic = num()?, "people" => s.people = num()?, "police" => s.police = num()?, "steps" => s.steps = num()? as usize, "long" => s.long = num()?, _ => return Err(bad()),
        }
    } s.all.sort_by(|a, b| a.0.total_cmp(&b.0)); Ok(s)
}
#[derive(Default)] struct Hands { own: Input, pilot: Option<Pilot>, fly: [f64; 2], turn: [f64; 2], seek: bool, goal: Option<u64>, map: bool, ahead: Option<u64>, aim: bool, /* the right stick and the mouse, what is left of its move */ held: Option<Held>, mouse: [f64; 2] }

impl Game {
    /// The nearest other car: how far, its number
    fn nearest(&self, from: V3, truck: bool) -> Option<u64> { self.traffic.cars.iter().filter(|c| !c.dead && truck == (self.kinds[c.model].0 == traffic::RAMP)).min_by(|a, b| len(sub(a.pos, from)).total_cmp(&len(sub(b.pos, from)))).map(|c| c.id) }
    fn told(&mut self, h: &mut Hands, what: &str, rest: &str) -> Res<()> {
        let n: Vec<f64> = rest.split_whitespace().map_while(|w| w.parse().ok()).collect(); let num = |i: usize, d: f64| n.get(i).copied().unwrap_or(d); let one = num(0, 1.);
        match what {
            "gas" => h.own.gas = one, "brake" => h.own.brake = one, "steer" => h.own.steer = one, "hand" => h.own.hand = one > 0., "boost" => h.own.boost = one > 0., "ram" => h.own.ram = one > 0., "pilot" => h.pilot = if rest == "off" { None } else { Some(Pilot::new(num(0, 0.5), "play")) },
            "speed" => { let c = &mut self.car; c.vel = mulk(c.z, one); c.rolling(one, 1); } "camera" => self.camera = one as usize % 4, "hud" => self.clean = one <= 0., "style" => { self.screen.look.read(rest); } "fuel" => self.boost.points = one, "bar" => self.boost = dsf::boost::Boost::of(one as usize), "map" => h.map = one > 0., "aim" => h.aim = one > 0., "police" => self.call_police(one as usize),
            "pad" => self.controls.pad = match rest { "xbox" => Some(Kind::Xbox), "sony" => Some(Kind::Sony5), _ => None }, "hint" => self.give_hint(), "horn" => self.horn(one > 0.), "chase" => self.call_police(one as usize), "look" => self.look.set(num(0, 0.)), "stick" => { let (x, y) = (num(0, 0.), num(1, 0.)); let k = h.held.get_or_insert_default(); let at = controls::STICKS; k.pad[at + 4] = (-x).max(0.); k.pad[at + 5] = x.max(0.); k.pad[at + 6] = y.max(0.); k.pad[at + 7] = (-y).max(0.); } "beyond" => { self.beyond = dsf::beyond::Beyond::read(rest); if self.beyond.many() != rest.split_whitespace().filter(|w| *w != "off").count() { return Err(format!("beyond {rest}: no such thing")); } self.go_beyond(); } "mouse" => { h.mouse = [one, num(1, 0.)]; h.held.get_or_insert_default(); } "shift" => self.act(Act::Shift)?, "home" => self.home()?, "climb" => self.climb(one as i32), "fly" => h.fly = [num(0, 0.), num(1, 0.)], "turn" => h.turn = [num(0, 0.), num(1, 0.)], "seek" => (h.seek, h.goal) = (one > 0., None),
            "behind" => { let truck = rest.ends_with("truck"); let id = self.nearest(self.car.pos, truck).ok_or("behind: no such car here")?; h.ahead = Some(id); let c = self.traffic.cars.iter().find(|c| c.id == id).unwrap(); let (at, z) = (add(c.pos, c.z, -num(0, 12.)), c.z); self.car.place(&*self.world, at, z[0].atan2(z[2]) / RAD); self.car.vel = mulk(z, num(1, 20.)); self.car.rolling(num(1, 20.), 1); self.restart(); }
            "prop" => { let near = self.car.pos; let mut all: Vec<_> = self.props.spots().iter().filter(|s| s.hi[1] - s.lo[1] >= num(2, 0.) && (s.wet || !rest.ends_with("hydrant")) && self.world.ground(s.m[3][0], s.m[3][2], s.m[3][1] + 1.).is_some_and(|q| (q.h - s.m[3][1]).abs() < 0.4)).map(|s| s.m[3]).collect(); all.sort_by(|a, b| len(sub(*a, near)).total_cmp(&len(sub(*b, near)))); let p = *all.get(num(3, 0.) as usize).ok_or("prop: nothing like that here")?; let z = self.car.z; self.car.place(&*self.world, add(add(p, z, -num(0, 20.)), self.car.x, 0.35), z[0].atan2(z[2]) / RAD); self.car.vel = mulk(z, num(1, 20.)); self.car.rolling(num(1, 20.), 1); self.restart(); }
            "ui" => self.menu.original = rest == "original", "menu" => if rest == "off" { self.menu.open = false; } else { self.leaf(rest)?; }, "key" => { let k = u16::from_str_radix(rest, 16).map_err(|_| "key: a scan code in hexadecimal")?; let a = if self.menu.open { let rows = self.menu.rows(self); self.menu.key(k, &rows) } else { self.key(k) }; if let Some(s) = &self.sound { if let Some(e) = self.menu.heard() { s.ui(e); } } if matches!(a, Act::Set(_) | Act::Look(_) | Act::Level(_) | Act::Custom | Act::Reset | Act::Best | Act::Loud(..) | Act::Gears | Act::Depth | Act::Force(_) | Act::Beyond(_) | Act::Ui(_) | Act::Sharper(_) | Act::Logs(_) | Act::SendLog | Act::LogFolder) { return Err("key: this would change the user's settings; use style".into()); } self.act(a)?; }
            _ => return Err(format!("{what}: no such thing")),
        } Ok(())
    }
    /// What a test may ask for. Another car: `271.siren`, the nearest one with this number; without such a car 271.there is 0 and the rest is a mistake
    fn now(&self, what: &str) -> Res<f64> {
        let yes = |b: bool| b as u8 as f64; let c = &self.car;
        if let Some((id, of)) = what.split_once('.') { if let Ok(id) = id.parse::<u32>() {
            let o = self.traffic.cars.iter().filter(|o| self.kinds[o.model].0 == id).min_by(|a, b| len(sub(a.pos, c.pos)).total_cmp(&len(sub(b.pos, c.pos)))); if of == "there" { return Ok(yes(o.is_some())); } let o = o.ok_or_else(|| format!("{what}: no other car with this number"))?;
            return Ok(match of { "siren" => yes(o.siren.is_some()), "lamps" => (o.lamps(self.traffic.time()) as i32) as f64, "far" => len(sub(o.pos, c.pos)), "speed" => len(o.vel()) * 3.6, "brake" => yes(o.brake), "horn" => yes(o.horn), "dead" => yes(o.dead), _ => return Err(format!("{what}: no such value of another car")) });
        } }
        Ok(match what {
            "car" => self.id as f64, "speed" => c.speed() * 3.6, "x" => c.pos[0], "y" => c.pos[1], "z" => c.pos[2], "heading" => c.heading(), "gear" => c.gear as f64, "wheels" => c.down as f64, "damage" => self.damage.total, "boost" => self.boost.points, "boosting" => yes(self.boost.on), "ram" => yes(self.ram.now == dsf::boost::Now::Charge),
            "siren" => yes(self.wail.is_some()), "horn" => yes(self.honk && self.duty() == 0), "lamps" => (self.painter.blink as i32) as f64, "blink" => self.painter.blink as f64, "sirens" => self.traffic.cars.iter().filter(|o| o.siren.is_some()).count() as f64 + yes(self.wail.is_some()),
            "shift" => yes(self.above.is_some()), "level" => self.above.as_ref().map_or(0., |a| a.shift.level as f64), "aimed" => self.aimed().and_then(|a| a.1).map_or(0., f64::from),
            "traffic" => self.traffic.cars.len() as f64, "people" => self.walkers.as_ref().map_or(0, |w| w.all.len()) as f64, "chase" => yes(self.police.chase), "cops" => self.police.cops.len() as f64, "hint" => yes(!self.toast.0.is_empty() && self.toast.1 > 0.), "menu" => yes(self.menu.open), "look" => self.look.yaw() / RAD, "over" => self.look.over() / RAD, _ => return Err(format!("{what}: no such value")),
        })
    }
    /// One picture of the game: what the loop of the window does (`play` in main.rs), at an even pace
    fn beat(&mut self, h: &mut Hands, dt: f64, grain: [f64; 2]) -> Res<()> {
        if let Some(k) = &h.held { let most = 1200. * dt; let part = h.mouse.map(|m| m.clamp(-most, most)); if part != [0.; 2] { self.look.moved(part[0], part[1], 0.5); h.mouse = [h.mouse[0] - part[0], h.mouse[1] - part[1]]; } self.glance(k, dt); }
        self.frozen = self.menu.open; self.around = if self.menu.cars() { Some(self.around.unwrap_or(self.car.heading() * RAD + 0.6) + dt * 0.22) } else { None }; self.hud.opens = h.map; self.hud.open = clamp(self.hud.open + if h.map { dt } else { -dt } * 4., 0., 1.);
        let mut go = h.fly; if let (true, Some(a)) = (h.seek, &self.above) { let spot = a.shift.spot; let d = a.shift.dir(); let z = norm([d[0], 0., d[2]]); let there = |g: &Game, id| g.traffic.cars.iter().any(|c| c.id == id); if !h.goal.is_some_and(|id| there(self, id)) { h.goal = self.nearest(add(spot, z, 25.), false); } if let Some(c) = h.goal.and_then(|id| self.traffic.cars.iter().find(|c| c.id == id)) { let to = sub(add(c.pos, c.vel(), 0.3), spot); go = [dot(to, z), dot(to, roads::right(z))].map(|x| clamp(x / 14., -1., 1.)); } }
        if let Some(a) = &mut self.above { a.shift.turn(h.turn[0] * dt, h.turn[1] * dt); } let pace = if self.above.is_none() || self.frozen { 1. } else { self.hover(dt, go[0], go[1])? };
        let own = match &mut h.pilot { Some(p) => { let i = self.roads.as_ref().map(|r| p.drive(r, &*self.world, &self.car, &self.traffic, &self.walkers.as_ref().map_or(vec![], |w| w.things()))).unwrap_or_default(); Input { boost: h.own.boost, ram: h.own.ram, ..i } } None => h.own }; let mut own = own; if let Some(c) = h.ahead.filter(|_| h.aim).and_then(|id| self.traffic.cars.iter().find(|c| c.id == id)) { let d = sub(self.car.pos, c.pos); if dot(d, c.z) < 0. { own.steer = clamp(-0.22 * dot(d, c.x) - 2.6 * dot(self.car.z, c.x), -1., 1.); } } let input = self.driver(own);
        if !self.frozen { let dt = dt * pace; self.rest += dt; while self.rest >= STEP { self.step(input); self.rest -= STEP; } self.live(dt); self.keep(dt); } self.toast.1 -= dt; if !self.menu.open { self.hint_time(dt); }
        let eye = self.above.as_ref().map_or(self.car.pos, |a| a.shift.eye); self.city.settle(eye, 1e9)?; self.draw(dt, grain)
    }
}

/// Plays scripts without a card and says which wishes did not come true. A script without a single wish is a mistake: it would always pass
pub fn trial(game: &Path, a: &[String]) -> Res<()> {
    let files: Vec<&String> = a.iter().skip_while(|x| *x != "--try").skip(1).take_while(|x| !x.starts_with("--")).collect(); if files.is_empty() { return Err("--try needs the names of scripts".into()); }
    if files.len() > 1 { return many(&files, a); }
    let f = files[0]; #[cfg(not(metal))] dsf::blank::choose(); gpu::start(None)?;
    let s = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}")).and_then(|t| read(&t).map_err(|e| format!("{f}: {e}")))?; let clock = Instant::now(); let mut g = Game::load(game, s.car, 0, 1)?; if let Some(h) = s.plate { let _ = g.world.plate.set(h); } if let Some([x, z, h]) = s.at { g.put([x, 1e4, z], h)?; } g.rnd = Random(0x9E3779B97F4A7C15); g.screen.look.read(&s.style); g.screen.resize(320, 180)?;
    g.loud[2] = s.traffic / dsf::traffic::FULL; g.folks = Some(s.people as usize); g.loud[5] = s.police; g.loud[6] = 0.; g.people(game, &|_, _| ())?; for _ in 0..s.steps { g.step(Input::default()); } g.rest = 0.; g.past.forget();
    let loaded = clock.elapsed().as_secs_f64(); let (mut hands, mut next, mut n, mut wrong, dt) = (Hands::default(), 0, 0, 0, 1. / s.fps);
    for i in 0..=(s.long * s.fps).round() as usize {
        let t = i as f64 * dt; while let Some((_, what, rest)) = s.all.get(next).filter(|e| e.0 <= t + 1e-6).cloned() { next += 1; match what.as_str() {
            "want" => { let (name, sign, x, off) = wish(&rest)?; n += 1; let is = g.now(&name); if !is.as_ref().is_ok_and(|is| holds(*is, &sign, x, off)) { wrong += 1; println!("{f}: at {t:.2} s wanted {rest}, {}", match is { Ok(is) => format!("it is {is:.4}"), Err(e) => e }); } }
            "tell" => println!("{t:.2} s: {}", rest.split_whitespace().map(|w| format!("{w} {}", g.now(w).map_or_else(|e| e, |x| format!("{x:.4}")))).collect::<Vec<_>>().join(", ")), _ => g.told(&mut hands, &what, &rest).map_err(|x| format!("{f}: at {t:.2} s: {x}"))?,
        } }
        g.beat(&mut hands, dt, [0.5; 2])?; gpu().end(None)?;
    }
    if n == 0 || next < s.all.len() { return Err(format!("{f}: {}", if n == 0 { "nothing is wanted, so it cannot fail" } else { "something is written for a time after the end (long)" })); }
    println!("{} {f}: {} of {n} wishes came true ({:.1} s, {loaded:.1} of them loading)", if wrong > 0 { "WRONG" } else { "good" }, n - wrong, clock.elapsed().as_secs_f64()); if wrong > 0 { Err(format!("{f}: {wrong} wishes did not come true")) } else { Ok(()) }
}
/// Every script in a program of its own, because the engine starts only once in each; four at a time (1 GB each)
fn many(files: &[&String], a: &[String]) -> Res<()> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?; let begun = Instant::now(); let next = std::sync::atomic::AtomicUsize::new(0); let wrong = std::sync::atomic::AtomicUsize::new(0); let mods = a.iter().position(|x| x == "--mods").and_then(|i| a.get(i + 1));
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| while let Some(f) = files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
        let mut c = std::process::Command::new(&me); c.arg("--try").arg(f); if let Some(m) = mods { c.arg("--mods").arg(m); }
        match c.output() { Ok(o) => { print!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)); if !o.status.success() { wrong.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } } Err(e) => { println!("{f}: {e}"); wrong.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
    }); });
    let wrong = wrong.into_inner(); println!("tried: {} scripts, {wrong} not as wanted, {:.1} s", files.len(), begun.elapsed().as_secs_f64()); if wrong > 0 { Err(format!("{wrong} scripts are not as wanted")) } else { Ok(()) }
}

pub fn run(game: &Path, a: &[String]) -> Res<()> {
    let get = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)); let file = get("--play").ok_or("--play needs a file name")?; let out = get("--out").ok_or("--out needs a file name")?; let mut s = read(&std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?).map_err(|e| format!("{file}: {e}"))?;
    let stills: Option<Vec<f64>> = get("--still").map(|t| t.split(',').filter_map(|x| x.parse().ok()).collect()); if a.iter().any(|x| x == "--draft") { s.size = (s.size.0 / 4 * 2, s.size.1 / 4 * 2); s.style += " dlss5=0"; s.samples = 1; } if s.samples > 1 && s.blend > 1 { return Err("samples and blend do the same: only one of them".into()); } let from = get("--from").map_or(Ok(0.), |x| x.parse::<f64>()).map_err(|_| "--from: not a number")?;
    gpu::start(None)?; let mut g = Game::load(game, s.car, 0, 1)?; if let Some(h) = s.plate { let _ = g.world.plate.set(h); } if let Some([x, z, h]) = s.at { g.put([x, 1e4, z], h)?; } g.model.paint = s.paint.min(g.model.paints.len() - 1); g.screen.look.read(&s.style); let l = g.screen.look; g.looks.now = if l.rich { render::MODERN } else { (l.film < 2) as usize }; g.looks.all[g.looks.now] = l; let (w, h) = s.size; g.screen.resize(w, h)?; g.city.reach = studio::reach(&l);
    g.loud[2] = s.traffic / dsf::traffic::FULL; g.folks = Some(s.people as usize); g.loud[5] = s.police; g.loud[6] = 0.; g.people(game, &|_, _| ())?; for _ in 0..s.steps { g.step(Input::default()); } g.rest = 0.; g.sound = Some(Sound::quiet(game));
    let mut hands = Hands::default(); let mut next = 0; while s.all.get(next).is_some_and(|e| e.0 <= 0.) { let e = s.all[next].clone(); g.told(&mut hands, &e.1, &e.2)?; next += 1; } g.past.forget(); g.textures(true)?; g.city.settle(g.car.pos, 1e9)?; g.screen.settle(); for _ in 0..30 { g.draw(0., [0.5; 2])?; gpu().end(None)?; }
    let (dt, all) = (1. / s.fps, (s.long * s.fps).round() as usize); let out_ = Path::new(out); let (video, sound) = (out_.with_extension(studio::part(out_)), out_.with_extension("part.wav")); let mut film = if stills.is_some() { None } else { Some(Writer::new(&video, s.size, s.fps, Mix::new(s.blend, s.samples), Coded::of(out_, s.samples))?) }; let mut rnd = Random(0x9E3779B97F4A7C15); let (mut heard, mut asked) = (vec![], 0f64); let begun = Instant::now(); let times = std::env::var_os("DSF_TIMES").is_some(); let mut told = String::new();
    for i in 0..all {
        let t = i as f64 * dt; let clock = Instant::now(); while s.all.get(next).is_some_and(|e| e.0 <= t + 1e-6) { let e = s.all[next].clone(); let one = Instant::now(); g.told(&mut hands, &e.1, &e.2).map_err(|x| format!("at {t:.2} s: {x}"))?; if times { println!("{t:.2} s: {} took {:.1} ms", e.1, one.elapsed().as_secs_f64() * 1e3); } next += 1; }
        let grain = [rnd.next(), rnd.next()]; for j in 0..s.samples { let (gap, open) = studio::gap(j, s.samples, s.shutter, s.fps); g.screen.open = open; g.beat(&mut hands, gap, grain)?; if j + 1 < s.samples { if let (Some(f), true) = (&mut film, t >= from - 1e-6) { f.put(g.pixels()?, 0, false)?; } else { gpu().end(None)?; } } } if times { println!("{t:.2} s: picture {:.1} ms, card {:.1}", clock.elapsed().as_secs_f64() * 1e3, gpu().times().iter().map(|t| t.1).sum::<f64>()); } asked += RATE as f64 * dt; let n = asked as usize; asked -= n as f64; let q = g.sound.as_mut().unwrap().take(n); if t >= from - 1e-6 { heard.extend(q); }
        let now = format!("{} {:?} pick {:?}", g.name(), g.above.as_ref().map(|a| (a.shift.stage, a.shift.level)), g.above.as_ref().and_then(|a| a.shift.pick)); if now != told || i % (s.fps as usize) == 0 { let c = &g.car; println!("{t:.2} s: {now}, {:.0} km/h, wheels {} damage {:.2} at {:.0},{:.0},{:.0}", c.speed() * 3.6, c.down, g.damage.total, c.pos[0], c.pos[2], c.heading()); let _ = std::io::stdout().flush(); told = now; }
        if let Some(v) = &stills { for (k, x) in v.iter().enumerate() { if (x * s.fps).round() as usize == i { let p = g.screen.picture(false)?; let to = format!("{out}-{}.png", k + 1); std::fs::write(&to, png::write(&p)).map_err(|e| format!("{to}: {e}"))?; println!("picture {to}"); } } gpu().end(None)?; } else if t >= from - 1e-6 { film.as_mut().unwrap().put(g.pixels()?, 0, true)?; } else { gpu().end(None)?; }
    }
    if let Some(n) = &s.keep { studio::plain_name(n)?; g.last(1e9)?.save(&takes_dir().join(format!("{n}.take")))?; println!("take {n}"); } if gpu::mistakes() > 0 { return Err(format!("Vulkan: {} mistakes", gpu::mistakes())); }
    let Some(film) = film else { return Ok(()) }; film.end()?; wav(&sound, &heard)?; let ok = studio::ffmpeg().arg("-i").arg(&video).arg("-i").arg(&sound).args(["-c:v", "copy", "-c:a", "aac", "-b:a", "320k", "-movflags", "+faststart"]).arg(out_).status().map_err(studio::trouble)?.success(); let _ = std::fs::remove_file(&sound); if !ok { return Err("ffmpeg could not add the sound".into()); } let _ = std::fs::remove_file(&video);
    println!("film {out} ({:.1} s, {w}x{h}) in {:.0} s", s.long - from, begun.elapsed().as_secs_f64()); if times { println!("{}", dsf::log::told(all)); } Ok(())
}

#[cfg(test)] mod tests {
    #[test] fn reads_a_script() { let s = super::read("size 1280x540\nat 1,2,90 # there\nlong 4\n2 boost 1\n0.5 menu main\n3 shift\n").unwrap(); assert_eq!((s.size, s.at, s.long), ((1280, 540), Some([1., 2., 90.]), 4.)); assert_eq!(s.all.iter().map(|e| e.1.as_str()).collect::<Vec<_>>(), ["menu", "boost", "shift"]); assert!(super::read("fast 3").is_err()); assert!(super::read("fps x").is_err()); }
}
