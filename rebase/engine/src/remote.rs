//! ReDSF.exe --remote: no window, orders come line by line on the standard input, one line of answer each. Made for comparing with the real game (compare/).
//!   place x y z heading | car id [body [paint]] | pose <axes x, y, z and the middle of the car: 12 numbers> | eye <from: 3> <where to: 3> <vertical degrees> | eye off | camera 0-4 | look RADIANS | grain x y | style look=original ... | light all, nosun or even
//!   key 0x24 ... (what the keys do in the window: J, the film editor and so on) | film 0.5 (so many seconds of it) | open NAME (another film in the editor) | menu film | language polish
//!   steps n [gas brake steer hand] | drive in.raw out.raw [engine speed at the start] (every 0.04 s: gas, brake, steer, hand -> what the bridge in the game writes) | fly in.raw out.raw [new] (Shift, every 1/120 s: ahead, side, turn, height 0-3 -> eye, where to, vertical degrees, lean, height; new: up from the car, otherwise it goes on) | shot 2560x1440 prefix [hud] | where | cars | others (the traffic within 200 m: number, model, place, direction, speed) | by NUMBER right ahead degrees (beside one of them) | into MODEL (Shift into the nearest of these) | towed (what hangs on what: number, model, place, direction, the car ahead or 0 for the player, the gap in metres) | live 3 (so many seconds of the city as in the window) | rows | row TEXT (Enter on a row of the menu) | quit
use super::*;
use std::io::BufRead;

const TICK: f64 = 0.04;

/// The same file as the bridge in the game makes: "DSFO", size, format of Direct3D 9, bytes per pixel, rows
fn save(name: &str, kind: u32, img: &gpu::Image) -> Res<()> {
    let px = img.read()?; let each = px.len() as u32 / (img.w * img.h); let mut out: Vec<u8> = [0x4F465344, img.w, img.h, kind, each].iter().flat_map(|x: &u32| x.to_le_bytes()).collect(); out.extend(px); std::fs::write(name, out).map_err(|e| format!("{name}: {e}"))
}
fn row(v: &[f64]) -> String { v.iter().map(|x| format!("{x:.5}")).collect::<Vec<_>>().join(" ") }

impl Game {
    /// Exactly there and exactly so: axes x, y, z and the middle of the car
    pub fn stand(&mut self, n: &[f64]) -> Res<()> {
        if n.len() != 12 { return Err("pose: 12 numbers".into()); } let v = |i: usize| [n[i], n[i + 1], n[i + 2]]; self.put(v(9), v(6)[0].atan2(v(6)[2]) / RAD)?;
        let c = &mut self.car; (c.x, c.y, c.z, c.pos) = (v(0), v(3), v(6), v(9)); c.q = quaternion(c.x, c.y, c.z); c.settle(&*self.world); self.restart(); Ok(())
    }
    /// All that a newer program needs to go on from here: car, body, paint, camera, place, miles, the axes and the middle of the car, its speed
    pub fn state(&self) -> String { let c = &self.car; [&[self.id as f64, self.body as f64, self.model.paint as f64, self.camera as f64, self.place as f64, self.hud.mph as u8 as f64][..], &c.x, &c.y, &c.z, &c.pos, &c.vel].concat().iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>().join(",") }
    pub fn go_on(&mut self, n: &[f64]) -> Res<()> { self.model.paint = (n[2] as usize).min(self.model.paints.len() - 1); self.camera = n[3] as usize % 5; self.hud.mph = n[5] > 0.; self.stand(&n[6..18])?; let c = &mut self.car; c.vel = [n[18], n[19], n[20]]; let v = c.speed(); if v > 1. { c.rolling(v, 1); } self.restart(); Ok(()) }
    fn whereabouts(&mut self) -> String {
        let s = self.between(); let held = self.view.take(); let look = |v: (V3, V3, f64)| { let d = norm(sub(v.1, v.0)); row(&[v.0[0], v.0[1], v.0[2], d[0], d[1], d[2], v.2]) }; let own = look(self.watch(&s)); self.view = held; let c = &self.car;
        format!("car {} body {} paint {} pose {} speed {:.3} heading {:.4} eye {own} name {}", self.id, self.body, self.model.paint, row(&[c.x, c.y, c.z, c.pos].concat()), c.speed(), c.heading(), self.name())
    }
    fn order(&mut self, line: &str) -> Res<String> {
        let (what, rest) = line.split_once(' ').unwrap_or((line, "")); let words: Vec<&str> = rest.split_whitespace().collect(); let n: Vec<f64> = words.iter().map_while(|w| w.parse().ok()).collect(); let num = |i: usize| n.get(i).copied().unwrap_or(0.);
        match what {
            "place" => { let [x, y, z, h] = n[..] else { return Err("place x y z heading".into()) }; self.put([x, y, z], h)?; }
            "road" => { let (p, h) = crate::road(&self.world, num(0), num(1)).ok_or("no road there")?; self.put(p, h)?; } // the closest one, along it
            "car" => { self.choose(num(0) as u32, num(1) as usize)?; self.model.paint = (num(2) as usize).min(self.model.paints.len() - 1); }
            "pose" => self.stand(&n)?,
            "eye" => { self.view = if words == ["off"] { None } else { let [x, y, z, a, b, c, fov] = n[..] else { return Err("eye: 7 numbers".into()) }; Some(([x, y, z], add([x, y, z], [a, b, c], 1.), fov)) }; }
            // Shift into the nearest car of this model, and what hangs on what: number, model, place, direction, who pulls it (0 the player), how far nose and hook are apart
            "into" => { let p = self.car.pos; let id = self.traffic.cars.iter().filter(|c| self.kinds[c.model].0 == num(0) as u32 && !c.dead).min_by(|a, b| len(sub(a.pos, p)).total_cmp(&len(sub(b.pos, p)))).map(|c| c.id).ok_or("no such car here")?; self.rise()?; self.take_over(id)?; self.ashore(); }
            // beside a car of the traffic without filling the streets anew: its number, metres to the right of it and ahead, turned by so many degrees
            "by" => { let (p, a) = { let c = self.traffic.cars.iter().find(|c| c.id == num(0) as u64).ok_or("no such car here")?; (add(add(c.pos, roads::right(c.z), num(1)), c.z, num(2)), c.z[0].atan2(c.z[2]) / RAD) }; self.car.place(&*self.world, p, a + num(3)); self.restart(); }
            "others" => return Ok(format!("others {}", self.traffic.cars.iter().filter(|c| len(sub(c.pos, self.car.pos)) < 200.).map(|c| format!("{} {} {}", c.id, self.kinds[c.model].0, row(&[c.pos, c.z, c.vel()].concat()))).collect::<Vec<_>>().join(" | "))),
            "towed" => return Ok(format!("towed {}", self.traffic.cars.iter().filter_map(|c| { let t = c.tow?; let r = self.traffic.rigs.get(c.model)?; let hook = if t.lead == 0 { dsf::trailer::hitch(&self.car, &self.towing.rig)? } else { let l = self.traffic.cars.iter().find(|l| l.id == t.lead)?; dsf::trailer::spot(l, self.traffic.rigs.get(l.model)?.hook?) }; Some(format!("{} {} {} {} {:.3}", c.id, self.kinds[c.model].0, row(&[c.pos, c.z].concat()), t.lead, len(sub(hook, dsf::trailer::spot(c, r.nose))))) }).collect::<Vec<_>>().join(" | "))),
            "wind" => self.screen.wind = n.first().map(|x| *x as f32),
            "grain" => self.still_grain = [num(0), num(1)], // where the film grain starts
            "camera" => { self.camera = num(0) as usize % 5; self.look.reset(); }
            "look" => self.look.set(num(0)), // radians, left above 0; above 3 it is looking back
            "style" => { self.screen.look.read(rest); }
            "light" => { self.screen.part = match rest { "all" => render::Part::All, "nosun" => render::Part::NoSun, "even" => render::Part::Even, _ => return Err("light all, nosun or even".into()) }; }
            "steps" => { let input = Input { gas: num(1), brake: num(2), steer: num(3), hand: num(4) > 0., boost: num(5) > 0., ram: false }; for i in 0..num(0) as usize { self.step(input); if i % 4 == 3 { self.keep(4. * STEP); } } }
            // seconds of the city as in the window, the car driven by whoever drives now; answers how far it went, and what is there
            "live" => { let was = self.car.pos; let mut far = 0.; for _ in 0..(num(0) * 60.) as usize { self.dev_drive(); let input = self.driver(Input::default()); for _ in 0..(1. / 60. / STEP).round() as usize { self.step(input); } self.live(1. / 60.); far += self.car.speed().abs() / 60.; } return Ok(format!("live far {far:.1} off {:.1} damage {:.4} cars {} police {} people {} chase {} solid {} film {}", len(sub(self.car.pos, was)), self.damage.total, self.traffic.cars.len(), self.traffic.cars.iter().filter(|c| c.led).count(), self.walkers.as_ref().map_or(0, |w| w.all.len()), self.police.chase, self.dev.solid, self.studio.as_ref().map_or("none".into(), |s| format!("{} {}", s.name, s.play)))); }
            "people" => { let game = dsf::data::need_game()?; self.people(&game, &|_, _| ())?; } // the start leaves them out, a film may need them
            "open" => self.open_film(words.first().ok_or("open: which film")?)?,
            "key" => for w in &words { let k = u16::from_str_radix(w.trim_start_matches("0x"), 16).map_err(|_| "key: scan codes in hexadecimal")?; let a = self.key(k); self.act(a)?; }
            "film" => { let asp = self.screen.w as f64 / self.screen.h as f64; for _ in 0..((num(0) * 30.).round() as usize).max(1) { self.edit(1. / 30., asp)?; } let s = self.studio.as_ref().ok_or("the editor is not open")?; return Ok(format!("film at {:.2} of {:.2}, shot {}, drive {:.2}, busy {}, {}", s.s, s.film.long(), s.sel, self.screen.wind.unwrap_or(0.), s.busy().unwrap_or("no".into()), s.film.text().replace('\n', " | "))); }
            "thing" => { let p = self.car.pos; let mut all: Vec<_> = self.props.spots().iter().filter(|s| s.hi[1] - s.lo[1] >= num(1) && self.world.ground(s.m[3][0], s.m[3][2], s.m[3][1] + 1.).is_some_and(|q| (q.h - s.m[3][1]).abs() < 0.4)).collect(); all.sort_by(|a, b| len(sub(a.m[3], p)).total_cmp(&len(sub(b.m[3], p)))); let s = all.get(num(0) as usize).ok_or("no such thing")?; return Ok(format!("thing {} {:.2} {}", row(&s.m[3]), s.hi[1] - s.lo[1], s.kind)); } // the nth closest thing on the street, at least so tall: place, height, material
            "hurt" => return Ok(format!("hurt {:.7} {} {:.3}", self.damage.total, self.props.fallen(), self.car.speed())),
            "language" => self.speak(dsf::lang::named(rest).ok_or("no such language")?)?,
            "rows" => return Ok(format!("rows {}{}", self.menu.told_rows(self), self.studio.as_ref().and_then(|s| s.note()).map_or(String::new(), |n| format!(" || {n}")))),
            "row" => { let (way, text) = match rest.split_once(' ') { Some(("<", t)) => (-1, t), Some((">", t)) => (1, t), _ => (0, rest) }; let a = self.menu.does(self, text, way).ok_or_else(|| format!("no row {text}"))?; self.act(a)?; } // a row of the menu: Enter, or < and > before its text
            "menu" => { if words.is_empty() { self.menu.open = false; } else { self.leaf(words[0])?; } }
            "drive" => {
                let [from, to, ref idle @ ..] = words[..] else { return Err("drive in out [rpm]".into()) }; let plan = std::fs::read(from).map_err(|e| e.to_string())?; let mut out: Vec<u8> = vec![]; self.ram = Default::default(); self.boost.points = self.boost.full();
                for _ in 0..25 { let c = &mut self.car; c.beat(&*self.world, Input::default()); for _ in 0..10 { c.go(&*self.world, TICK / 10.); } } // first one second of standing, as the car in the game did
                if let Some(rpm) = idle.first().and_then(|x| x.parse().ok()) { self.car.rpm = rpm; } // idling goes up and down, so both start from the same place
                for r in plan.chunks_exact(16) {
                    let v = |i: usize| f32::from_le_bytes(r[i * 4..i * 4 + 4].try_into().unwrap()) as f64; let keys = u32::from_le_bytes(r[12..16].try_into().unwrap()); /* bits: 1 handbrake, 2 boost, 4 ram */ let c = &mut self.car;
                    // One beat of the physics for each one of the game. Its steering wheel turns the other way than ours; the plan already moves it at the pace of the keyboard
                    let input = Input { gas: v(0), brake: v(1), steer: -v(2), hand: keys & 1 > 0, boost: keys & 2 > 0, ram: false }; c.direct = true; c.beat(&*self.world, input); for _ in 0..10 { self.ram.step(keys & 4 > 0, true, &mut self.boost, c, TICK / 10.); c.go(&*self.world, TICK / 10.); }
                    let line = [&c.x[..], &[-c.stick], &c.y, &[input.gas], &c.z, &[input.brake], &c.pos, &[c.rpm], &c.vel, &[c.gear as f64], &c.ang, &[-c.steer * 2048. / PI]].concat(); out.extend(line.iter().flat_map(|x| (*x as f32).to_le_bytes()));
                } self.restart(); std::fs::write(to, out).map_err(|e| e.to_string())?;
            }
            "fly" => {
                let [from, to, ref new @ ..] = words[..] else { return Err("fly in out [new]".into()) }; let plan = std::fs::read(from).map_err(|e| e.to_string())?; if !new.is_empty() { self.ashore(); self.rise()?; } let Some(mut a) = self.above.take() else { return Err("not in Shift (the roads were not read?)".into()) }; let mut out: Vec<u8> = vec![];
                for r in plan.chunks_exact(16) { let v = |i: usize| f32::from_le_bytes(r[i * 4..i * 4 + 4].try_into().unwrap()) as f64; let by = v(3) as i32 - a.shift.level as i32; if by != 0 { a.shift.climb(by.signum(), self.roads.as_ref(), &*self.world); } a.shift.after(self.origin()); a.shift.turn(v(2) * dsf::shift::TURN / 120., 0.); a.shift.step(1. / 120., v(0), v(1), &*self.world, self.roads.as_ref()); let (e, at, fov) = a.shift.now(); let d = norm(sub(at, e)); out.extend([e[0], e[1], e[2], d[0], d[1], d[2], fov, /* above 0 to the left, like `tip` and the game */ -a.shift.bank(), a.shift.high(), a.shift.spot[0], a.shift.spot[1], a.shift.spot[2]].iter().flat_map(|x| (*x as f32).to_le_bytes())); }
                self.above = Some(a); std::fs::write(to, out).map_err(|e| e.to_string())?;
            }
            "gaze" => { // the cameras of the car, fed with the motion of the game's car: rows of 80 floats from the bridge (`Pair.gaze` in compare/pair.py puts the blows into 56-58) -> eye, direction, angle of view (up and down), up, how far it looks aside. 0 behind the car, 1 bonnet, 2 bumper, 3 the driver's eyes
                let [from, to, kind] = words[..] else { return Err("gaze in out camera".into()) }; let rows = std::fs::read(from).map_err(|e| e.to_string())?; let was = (self.car.clone(), self.camera, self.damage.clone()); self.camera = kind.parse().map_err(|_| "gaze: which camera")?; self.look.reset(); let mut out: Vec<u8> = vec![]; let way = [dsf::camera::Way::Behind, dsf::camera::Way::OnCar, dsf::camera::Way::OnCar, dsf::camera::Way::Eyes][self.camera.min(3)];
                for (i, r) in rows.chunks_exact(320).enumerate() { let v = |i: usize| f32::from_le_bytes(r[i * 4..i * 4 + 4].try_into().unwrap()) as f64; let v3 = |i: usize| [v(i), v(i + 1), v(i + 2)];
                    let c = &mut self.car; (c.x, c.y, c.z, c.pos) = (v3(18), v3(22), v3(26), v3(30)); (c.vel, c.ang, c.boost) = (v3(34), v3(37), v(55)); c.down = v(40) as _; if c.down > 2 { let n = norm(v3(41)); for w in &mut c.wheels { if let Some(g) = &mut w.ground { g.n = n; } } } c.knock = v3(56); if i == 0 { self.chase = Chase::new(&self.car); self.look.beat = (v(78) as u8 + 1) % 7; } if self.camera == 2 { self.damage.push_front(v(79)); }
                    self.chase.step(&self.car, dsf::camera::Push::No); self.look.step(way, [v(52), v(53)], v(54) > 0., self.chase.aside(&self.car), &self.car, dsf::camera::CAM_STEP * (1. + 1e-9)); if let Some(how) = self.look.loose.take() { self.chase.let_go(&self.car, how); } self.look.arrive(); let mut s = snap(&self.car, &self.damage); s.part = 1.; let (e, at, fov) = self.watch_car(&s); let d = norm(sub(at, e)); out.extend([e[0], e[1], e[2], d[0], d[1], d[2], fov, self.tip, self.chase.sure, self.chase.fast, self.look.yaw(), self.chase.shot.yaw].iter().flat_map(|x| (*x as f32).to_le_bytes()));
                } (self.car, self.camera, self.damage) = was; self.look.reset(); self.restart(); std::fs::write(to, out).map_err(|e| e.to_string())?;
            }
            "ashore" => self.ashore(),
            "air" => { let at = self.view.map_or(self.car.pos, |v| v.0); for _ in 0..(num(0) * 30.) as usize { self.exhausts(at, 1. / 30.); } } // so many seconds of smoke behind the standing cars
            "shot" => {
                let (Some((w, h)), Some(to)) = (words.first().and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))), words.get(1)) else { return Err("shot 1280x720 prefix".into()) };
                self.clean = words.get(2) != Some(&"hud"); self.screen.resize(w, h)?; self.rest = 0.; self.textures(true)?; let eye = self.view.map_or(self.car.pos, |v| v.0); self.city.settle(eye, 1e9)?; self.screen.settle(); self.screen.anew(); for _ in 0..12 { self.draw(0., self.still_grain)?; gpu().end(None)?; } self.screen.blink(); /* the first pictures are not whole yet, the average brightness is taken from this one */ self.draw(0., self.still_grain)?;
                for (name, kind, img) in self.screen.pieces() { save(&format!("{to}-{name}.raw"), kind, img)?; } gpu().end(None)?; if gpu::mistakes() > 0 { return Err(format!("Vulkan: {} mistakes", gpu::mistakes())); }
            }
            "cars" => return Ok(format!("name {}", self.cars.iter().map(|c| format!("{}={}", c.id, c.full())).collect::<Vec<_>>().join("; "))),
            "where" => {}
            _ => return Err(format!("unknown order {what}")),
        }
        Ok(self.whereabouts())
    }
}
/// From the axes of the car, the opposite of Vehicle::turn
pub fn quaternion(x: V3, y: V3, z: V3) -> [f64; 4] {
    let t = [x[0] - y[1] - z[2], y[1] - x[0] - z[2], z[2] - x[0] - y[1], x[0] + y[1] + z[2]]; let i = (0..4).max_by(|&a, &b| t[a].total_cmp(&t[b])).unwrap(); let s = (t[i] + 1.).max(0.).sqrt() / 2.; let k = 0.25 / s; let (a, b, c) = (y[2] - z[1], z[0] - x[2], x[1] - y[0]); let (d, e, f) = (x[1] + y[0], x[2] + z[0], y[2] + z[1]);
    match i { 0 => [s, d * k, e * k, a * k], 1 => [d * k, s, f * k, b * k], 2 => [e * k, f * k, s, c * k], _ => [a * k, b * k, c * k, s] }
}

pub fn run(game: &Path) -> Res<()> {
    gpu::start(None)?; let mut g = Game::load(game, 62, 0, 0)?; g.screen.look = render::Style::original(); g.screen.resize(1280, 720)?; println!("ok {}", g.whereabouts()); std::io::stdout().flush().map_err(|e| e.to_string())?;
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?; let line = line.trim(); if line == "quit" { break; }
        if line.starts_with("fly ") && g.roads.is_none() { g.roads = Some(Roads::read(game)?); }
        match g.order(line) { Ok(s) => println!("ok {s}"), Err(e) => println!("error {}", e.replace('\n', " ")) } if std::io::stdout().flush().is_err() { break; }
    }
    Ok(())
}
