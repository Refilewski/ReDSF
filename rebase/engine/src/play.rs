//! The game played after a script instead of by a person, and recorded: with the instruments, Shift, the menu and the sounds. A film (studio.rs) shows a take again and knows nothing of them.
//!   ReDSF.exe --play x.play --out x.mp4 [--still 1,4.5] [--from 2] [--draft]     --still: only pictures x-1.png ... of these seconds; --from: recorded from this second on, played from the beginning. Needs ffmpeg
//! First how it begins, one thing a line: size 2560x1080 | fps 60 | blend 1 (2 with fps 120: a film of 60, blended) | samples 1, shutter 180 (as in a film) | style look=modern2 quality=best | car 62 | paint 0 | at x,z,heading | plate 1000 (flat asphalt without an end at that height, for measuring; traffic 0, people 0) | traffic 36 | people 36 | police 1 | steps 240 (of the physics, before the first picture) | long 12 | keep NAME (the drive also becomes a take)
//!   ReDSF.exe --try a.play b.play ...     tried instead of recorded: without a graphics card, a driver or a window (blank.rs), as fast as the processor can. Drawn is nothing, everything else runs as for the player.
//!   There `3 want speed > 40` says what must be true at that second (names: `Game::now`; > < >= <= or = with a tolerance: `want speed = 40 2`), and `1.5 tell speed siren` writes values down.
//! Then what happens, by the second (`3.5 boost 1`), and it stays so until it is said again:
//!   gas, brake, steer (left above 0), hand, boost, ram, horn: 0-1 | pilot 0.5 (it drives by itself, as wild as that; pilot off) | speed 30 (at once, m/s) | camera 0-3 (3: the driver's eyes) | look 1.57 (left above 0; 3.1416: back) | stick 0 -1 (the right stick of a pad: right, up above 0) | mouse 300 -80 (counts to the right and down, 1200 a second) | beyond free-mouse (what the original does not have, `beyond.rs`; nothing after it: all off) | hud 0 | pad xbox, sony, off (whose signs the hints carry) | hint | dare 402 (begins it) | won 201 (as if that dare had been won before) | style ... | fuel 100 | bar 3 (the upgrade of the boost, 0-3, full) | map 1 | police 2 (so many come from behind)
//!   shift (up, or into the car that is meant) | home | climb 1 | fly ahead right | turn right down (radians a second) | seek 1 (flies to the nearest other car and stays above it)
//!   behind D V [truck] (the player D metres behind the nearest other car, at V m/s) | aim 1 (steers after that car until it is passed) | prop D V tall nth [hydrant] (before something on the street) | chase 2 (so many police cars come from behind) | menu main (menu off) | key 150 (scan code, hexadecimal; in the menu too)
//!   script ../sdk/scripts/ui (runs the script of a folder, from rebase/engine), told U (it hears of this key), click 1000 330 (the mouse on its menus, 1280 x 720); `want forms, form, formrow, taken`: pieces, open menus, chosen row, whether they have the keys
//!   choose Start again (that row of the menu that is open; `want row:Start_again = 1`: is there such a row)
//!   story 3 (begins that mission of the story, with its film; without a number the next one) | edge 15 (in a mission: 42 m before the nearest pink barrier, towards it) | sign 10 (to the blue sign with this number, 1-9 checkpoints, 10-13 smash; key 29 opens it) | follow 23 (drives along the roads of the mission or course at hand, at most so many m/s; 0: no more; a mission of the story that is lost it tries again)
use super::*; use studio::{takes_dir, wav, Coded, Mix, Writer}; use dsf::{pilot::Pilot, wwise::RATE};

/// `speed > 40`, `x = 12.5 0.1`: name, sign, number, how far off it may be
fn wish(t: &str) -> Res<(String, String, f64, f64)> {
    let w: Vec<&str> = t.split_whitespace().collect(); let bad = || format!("want {t}: a name, one of > < >= <= =, a number, and after = how far off it may be"); if !(3..=4).contains(&w.len()) || !matches!(w[1], ">" | "<" | ">=" | "<=" | "=") { return Err(bad()); }
    Ok((w[0].into(), w[1].into(), w[2].parse().map_err(|_| bad())?, w.get(3).map_or(Ok(1e-6), |x| x.parse()).map_err(|_| bad())?))
}
fn holds(is: f64, sign: &str, n: f64, off: f64) -> bool { match sign { ">" => is > n, "<" => is < n, ">=" => is >= n, "<=" => is <= n, _ => (is - n).abs() <= off } }

struct Script { size: (i32, i32), fps: f64, blend: usize, samples: usize, shutter: f64, style: String, car: u32, paint: usize, at: Option<[f64; 3]>, /* the ground is looked for from this height down: for tunnels */ from: f64, plate: Option<f64>, traffic: f64, people: f64, police: f64, steps: usize, long: f64, keep: Option<String>, all: Vec<(f64, String, String)> }
fn read(text: &str) -> Res<Script> {
    let mut s = Script { size: (1920, 1080), fps: 60., blend: 1, samples: 1, shutter: 180., style: "look=modern2 quality=best".into(), car: 62, paint: 0, at: None, from: 1e4, plate: None, traffic: 36., people: 36., police: 0., steps: 240, long: 10., keep: None, all: vec![] };
    for (i, l) in text.lines().enumerate() {
        let l = l.split('#').next().unwrap_or("").trim(); let Some((what, rest)) = l.split_once(' ').map(|(a, b)| (a, b.trim())) else { if l.is_empty() { continue; } return Err(format!("line {}: {l}: half a line", i + 1)) }; let bad = || format!("line {}: {l}", i + 1); let num = || rest.parse::<f64>().map_err(|_| bad());
        if let Ok(t) = what.parse::<f64>() { let (w, r) = rest.split_once(' ').unwrap_or((rest, "")); s.all.push((t, w.into(), r.trim().into())); continue; }
        match what {
            "size" => { let (w, h) = rest.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or_else(bad)?; s.size = (w, h); } "style" => s.style = rest.into(), "keep" => s.keep = Some(rest.into()),
            "from" => s.from = rest.parse().map_err(|_| bad())?,
            "at" => { let v: Vec<f64> = rest.split(',').filter_map(|x| x.parse().ok()).collect(); s.at = Some(v.try_into().map_err(|_| bad())?); }
            "plate" => { let h = num()?; if !(250. ..=5000.).contains(&h) { return Err(bad()); } s.plate = Some(h); }
            "fps" => s.fps = num()?, "blend" => { let n = num()?; if !(1. ..=8.).contains(&n) || n.fract() > 0. { return Err(bad()); } s.blend = n as usize; } "samples" => s.samples = dsf::film::samples(num()?)?, "shutter" => s.shutter = dsf::film::shutter(num()?)?, "car" => s.car = num()? as u32, "paint" => s.paint = num()? as usize, "traffic" => s.traffic = num()?, "people" => s.people = num()?, "police" => s.police = num()?, "steps" => s.steps = num()? as usize, "long" => s.long = num()?, _ => return Err(bad()),
        }
    } s.all.sort_by(|a, b| a.0.total_cmp(&b.0)); Ok(s)
}
#[derive(Default)] struct Hands { own: Input, /* along the roads of the mission, at most so fast, m/s */ follow: Option<f64>, pilot: Option<Pilot>, fly: [f64; 2], turn: [f64; 2], seek: bool, goal: Option<u64>, map: bool, ahead: Option<u64>, aim: bool, /* the right stick and the mouse, what is left of its move */ held: Option<Held>, mouse: [f64; 2] }

impl Game {
    /// The nearest other car: how far, its number
    fn nearest(&self, from: V3, truck: bool) -> Option<u64> { self.traffic.cars.iter().filter(|c| !c.dead && truck == (self.kinds[c.model].0 == traffic::RAMP)).min_by(|a, b| len(sub(a.pos, from)).total_cmp(&len(sub(b.pos, from)))).map(|c| c.id) }
    fn told(&mut self, h: &mut Hands, what: &str, rest: &str) -> Res<()> {
        let n: Vec<f64> = rest.split_whitespace().map_while(|w| w.parse().ok()).collect(); let num = |i: usize, d: f64| n.get(i).copied().unwrap_or(d); let one = num(0, 1.);
        match what {
            // Synthetic SDL devices in a play only. They go through the same
            // seat assignment, trigger dead zones and bindings as live pads.
            "pads" => {
                self.pad_count = n.len().min(2);
                if self.local.is_some() {
                    let samples = n.iter().take(2).enumerate().map(|(i, v)| {
                        let axes = [0, 0, 0, 0, 0, (v.clamp(0., 1.) * 32767.) as i16];
                        (i as u32 + 1, dsf::pad::levels(axes, 0))
                    });
                    let held = h.held.get_or_insert_default();
                    self.route_pads(held, samples);
                    h.own = seats::drive(&self.controls, held);
                    self.partner_controls(0.);
                }
            }
            // Off-screen display probe. No OS windows or swapchains.
            "panels" => {
                if n.len() != 6 || self.local.is_none() { return Err("panels: split first, then two sets of w h scale".into()); }
                for v in n.chunks_exact(3) {
                    if !(32.0..=4096.0).contains(&v[0]) || !(32.0..=2160.0).contains(&v[1]) || !(0.5..=4.0).contains(&v[2]) {
                        return Err("panels: invalid size or scale".into());
                    }
                }
                self.local.as_mut().unwrap().views.windows = true;
                for (i, v) in n.chunks_exact(3).enumerate() {
                    let display = monitors::Display { size: (v[0] as i32, v[1] as i32), scale: v[2], hz: 60. };
                    self.draw_display(i == 1, display, 0., [0.5; 2])?;
                }
                self.local.as_mut().unwrap().views.windows = false;
            }
            "split" => if one > 0. { self.local_start()?; } else { self.local_stop(); },
            "p2" => {
                let l = self.local.as_mut().ok_or("no second driver")?;
                l.input = Input { gas: num(0, 0.), brake: num(1, 0.), steer: num(2, 0.), hand: num(3, 0.) > 0., boost: num(4, 0.) > 0., ram: num(5, 0.) > 0. };
            }
            "gas" => h.own.gas = one, "brake" => h.own.brake = one, "steer" => h.own.steer = one, "hand" => h.own.hand = one > 0., "boost" => h.own.boost = one > 0., "ram" => h.own.ram = one > 0., "follow" => h.follow = Some(one).filter(|v| *v > 0.), "pilot" => h.pilot = if rest == "off" { None } else { Some(Pilot::new(num(0, 0.5), "play")) },
            "speed" => { let c = &mut self.car; c.vel = mulk(c.z, one); c.rolling(one, 1); } "camera" => self.camera = one as usize % 5, "hud" => self.clean = one <= 0., "style" => { self.screen.look.read(rest); } "fuel" => self.boost.points = one, "bar" => self.boost = dsf::boost::Boost::of(one as usize), "map" => h.map = one > 0., "aim" => h.aim = one > 0., "police" => self.call_police(one as usize, num(1, 0.)),
            "pad" => self.controls.pad = match rest { "xbox" => Some(Kind::Xbox), "sony" => Some(Kind::Sony5), _ => None }, "hint" => self.give_hint(), /* eye x y z dx dy dz fov: the camera stands there. eye bay KIND TIMES: beside the nearest one on the bay (sea.rs), so many of its sizes away */ "eye" => self.view = if rest == "off" { None } else if let Some(r) = rest.strip_prefix("bay ") { let (k, far) = r.split_once(' ').and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<f64>().ok()?))).ok_or("eye bay KIND TIMES")?; let o = self.extras.bay.now(&*self.world, self.car.pos, self.car.time, self.car.rough).into_iter().find(|o| o.kind == k).ok_or(format!("none of the kind {k} is near"))?; let s = dsf::sea::SIZES[k]; let mid = add(o.at, [0., s[1] * 0.4, 0.], 1.); let m = &o.places[0]; let to = add(mulk([m[0], m[1], m[2]], 0.8), [m[8], m[9], m[10]], 0.6); Some((add(add(mid, norm([to[0], 0., to[2]]), far * s[0].max(s[1]).max(s[2])), [0., s[1] * 0.25 + 0.6, 0.], 1.), mid, 45.)) } else { let n: Vec<f64> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect(); let [x, y, z, a, b, c, fov] = n[..] else { return Err("eye x y z dx dy dz fov".into()) }; Some(([x, y, z], add([x, y, z], [a, b, c], 1.), fov)) }, "script" => self.script_open(Path::new(rest))?, "click" => { self.forms_point(one as i32, num(1, 0.) as i32, (1280, 720), true); } "told" => self.scripts.tell("key", vec![("name", rest.into())]), "dare" => self.start_dare(one as u32)?, "won" => { self.goals.got.dares.insert(one as u32); } "horn" => self.horn(one > 0.), "chase" => self.call_police(one as usize, num(1, 0.)), "look" => self.look.set(num(0, 0.)), "stick" => { let (x, y) = (num(0, 0.), num(1, 0.)); let k = h.held.get_or_insert_default(); let at = controls::STICKS; k.pad[at + 4] = (-x).max(0.); k.pad[at + 5] = x.max(0.); k.pad[at + 6] = y.max(0.); k.pad[at + 7] = (-y).max(0.); } "beyond" => { self.beyond = dsf::beyond::Beyond::read(rest); if self.beyond.many() != rest.split_whitespace().filter(|w| *w != "off").count() { return Err(format!("beyond {rest}: no such thing")); } self.go_beyond(); } "mouse" => { h.mouse = [one, num(1, 0.)]; h.held.get_or_insert_default(); } "shift" => self.act(Act::Shift)?, "home" => self.home()?, "climb" => self.climb(one as i32), "fly" => h.fly = [num(0, 0.), num(1, 0.)], "turn" => h.turn = [num(0, 0.), num(1, 0.)], "seek" => (h.seek, h.goal) = (one > 0., None),
            "behind" => { let truck = rest.ends_with("truck"); let id = self.nearest(self.car.pos, truck).ok_or("behind: no such car here")?; h.ahead = Some(id); let c = self.traffic.cars.iter().find(|c| c.id == id).unwrap(); let (at, z) = (add(c.pos, c.z, -num(0, 12.)), c.z); self.car.place(&*self.world, at, z[0].atan2(z[2]) / RAD); self.car.vel = mulk(z, num(1, 20.)); self.car.rolling(num(1, 20.), 1); self.restart(); }
            "prop" => { let near = self.car.pos; let mut all: Vec<_> = self.props.spots().iter().filter(|s| s.hi[1] - s.lo[1] >= num(2, 0.) && (s.wet || !rest.ends_with("hydrant")) && self.world.ground(s.m[3][0], s.m[3][2], s.m[3][1] + 1.).is_some_and(|q| (q.h - s.m[3][1]).abs() < 0.4)).map(|s| s.m[3]).collect(); all.sort_by(|a, b| len(sub(*a, near)).total_cmp(&len(sub(*b, near)))); let p = *all.get(num(3, 0.) as usize).ok_or("prop: nothing like that here")?; let z = self.car.z; self.car.place(&*self.world, add(add(p, z, -num(0, 20.)), self.car.x, 0.35), z[0].atan2(z[2]) / RAD); self.car.vel = mulk(z, num(1, 20.)); self.car.rolling(num(1, 20.), 1); self.restart(); }
            // turned about its long axis by so many degrees, a metre higher
            "roll" => { let a = one.to_radians() / 2.; let (q, s, c) = (self.car.q, a.sin(), a.cos()); let [x, y, z, w] = q; self.car.q = [x * c + y * s, y * c - x * s, z * c + w * s, w * c - z * s]; self.car.pos[1] += 1.; self.car.turn(); self.stays(); }
            "story" => { if !rest.is_empty() { self.goals.got.story = (one as u32).max(1) - 1; } self.act(Act::Story)? } "edge" => self.to_edge(one)?, "roadblock" => if !self.block((one as usize).clamp(1, 2)) { return Err("roadblock: no place for one ahead".into()); }, "helicopter" => { let c = (self.car.pos, self.car.vel); self.fly_in(c.0, c.1); if let (true, Some(h)) = (!rest.trim().is_empty(), &mut self.siege.copter) { h.still = true; h.pos = add(add(add(self.car.pos, self.car.z, one), [0., 1., 0.], num(1, 3.)), self.car.x, num(2, 0.)); h.z = norm([self.car.z[0] * 0.5 + self.car.x[0], 0., self.car.z[2] * 0.5 + self.car.x[2]]); } } "felony" => { self.siege.heat.level = 1; self.police.worth = one; } "sign" => self.to_sign(one as usize)?, "ui" => self.menu.original = rest == "original", "menu" => if rest == "off" { self.menu.open = false; } else { self.leaf(rest)?; }, "key" => { let k = u16::from_str_radix(rest, 16).map_err(|_| "key: a scan code in hexadecimal")?; let a = if self.menu.open { let rows = self.menu.rows(self); self.menu.key(k, &rows) } else if self.forms_key(k) || self.event_key(k) || self.preview_key(k) { Act::None } else if k == key::ESC && self.studio.is_none() && self.photo.is_none() { self.pause(); Act::None } else { self.key(k) }; if let Some(s) = &self.sound { if let Some(e) = self.menu.heard() { s.ui(e); } } if matches!(a, Act::Set(_) | Act::Look(_) | Act::Level(_) | Act::Custom | Act::Reset | Act::Best | Act::Loud(..) | Act::Gears | Act::Depth | Act::Force(_) | Act::Beyond(_) | Act::Ui(_) | Act::Sharper(_) | Act::Logs(_) | Act::SendLog | Act::LogFolder) { return Err("key: this would change the user's settings; use style".into()); } self.act(a)?; }
            // race sprint 3: that course of split screen, without a number any; gate 1 5: driver 1 or 2 through his next five gates
            "race" => { let kind = match rest.split_whitespace().next() { Some("pure") => dsf::race::Kind::Pure, Some("sprint") => dsf::race::Kind::Sprint, _ => return Err("race: pure or sprint, and the number of the course".into()) }; let which = rest.split_whitespace().nth(1).and_then(|n| n.parse().ok()); if self.net.is_some() { self.net_race(kind, which)?; } else { self.contest_start(kind, which)?; } }
            // tag 2, trail 5: that course of the game; follows 1 12: driver 1 so far behind the car everybody is after; points 1 99
            "tag" | "trail" => { let mode = if what == "tag" { dsf::target::Mode::Tag } else { dsf::target::Mode::Trail }; self.target_start(mode, n.first().map(|n| *n as usize))? }
            "follows" => self.target_behind((one as usize).clamp(1, 2) - 1, num(1, 12.))?,
            "points" => self.target_points((one as usize).clamp(1, 2) - 1, num(1, 99.) as u32),
            // survival 2: that course; gate works as in a race
            "survival" => self.survival_start((one as usize).clamp(1, 3) - 1)?,
            "gate" if self.survival.is_some() => self.survival_skip((one as usize).clamp(1, 2) - 1, num(1, 1.) as usize)?,
            "wreck" => if one == 2. { self.local.as_mut().ok_or("no second driver")?.driver.damage.total = 1.; } else { self.damage.total = 1.; },
            // over the network: before the next gate every so many seconds
            // skill: the key of the abilities online; impulse 1: that player, with a full lock
            "skill" => self.net_skill()?,
            "impulse" => { let way = self.car.z; self.net_impulse(one as u8, 1., way)?; }
            "gate" if self.net.is_some() => self.net_jumps(one),
            "gate" => self.contest_skip((one as usize).clamp(1, 2) - 1, num(1, 1.) as usize)?,
            // the first game in the list of the local network: its address is another one on each computer
            "join" => { let id = self.lan.as_ref().and_then(|l| l.games.first()).ok_or("join: no game was found")?.id; self.act(Act::Join(id))?; }
            "choose" => { let a = self.menu.does(self, rest, 0).ok_or_else(|| format!("choose {rest}: no such row: {}", self.menu.told_rows(self)))?; if !matches!(a, Act::Go(_) | Act::Close | Act::Pair(_) | Act::Race(_) | Act::Survival(_) | Act::EndRace | Act::Host | Act::Join(_) | Act::MendBoth | Act::Solo | Act::Again | Act::EndDare | Act::Dare(_) | Act::Story | Act::Shift | Act::Flip) { return Err(format!("choose {rest}: not in a script")); } self.act(a)?; }
            _ => return Err(format!("{what}: no such thing")),
        } Ok(())
    }
    /// What a test may ask for. Another car: `271.siren`, the nearest one with this number; without such a car 271.there is 0 and the rest is a mistake
    fn now(&self, what: &str) -> Res<f64> {
        let yes = |b: bool| b as u8 as f64; let c = &self.car;
        if what == "width" { return Ok(self.screen.w as f64); }
        if what == "ui_scale" { return Ok(self.hud.unit_at(self.screen.w, self.screen.h)); }
        if let Some(k) = what.strip_prefix("survival.") { return self.survival_now(k).ok_or("no such value of Survival".into()); }
        if let Some(k) = what.strip_prefix("target.") { return self.target_now(k).ok_or("no such value of Tag and Trail Blazer".into()); }
        if let Some(k) = what.strip_prefix("race.") { return self.contest_now(k).ok_or("no such value of a race".into()); }
        if let Some(k) = what.strip_prefix("net.") { return self.net_stat(k).ok_or("no such network value".into()); }
        if what == "split" { return Ok(yes(self.local.is_some())); }
        if what == "traffic_time" { return Ok(self.traffic.time()); }
        if let Some(key) = what.strip_prefix("p2.") {
            let d = &self.local.as_ref().ok_or("no second driver")?.driver;
            return Ok(match key {
                "speed" => d.car.speed() * 3.6, "time" => d.car.time,
                "distance" => len(sub(c.pos, d.car.pos)), "eyes" => len(sub(self.held.0, d.held.0)),
                "ui_scale" => { let p = &self.local.as_ref().unwrap().views; p.hud.unit_at(p.screen.w, p.screen.h) }
                "width" => self.local.as_ref().unwrap().views.screen.w as f64, "damage" => d.damage.total,
                "boost" => yes(d.boost.on), "steer" => d.car.steer,
                _ => return Err(format!("unknown second driver value: {key}")),
            });
        }
        // the police car after the player with this number, from 1, seen from the player's car: cop1.along, cop1.across
        if let Some((k, of)) = what.strip_prefix("cop").and_then(|w| w.split_once('.')) { if let Ok(k) = k.parse::<usize>() { let p = self.police.cops.get(k.wrapping_sub(1)).map(|p| &p.car); if of == "there" { return Ok(yes(p.is_some())); } let p = p.ok_or_else(|| format!("{what}: no such police car"))?; let d = sub(p.pos, c.pos); return Ok(match of { "along" => dot(d, c.z), "across" => dot(d, c.x), "far" => len(d), "speed" => len(p.vel) * 3.6, _ => return Err(format!("{what}: no such value of a police car")) }); } }
        if let Some((id, of)) = what.split_once('.') { if let Ok(id) = id.parse::<u32>() {
            let o = self.traffic.cars.iter().filter(|o| self.kinds[o.model].0 == id).min_by(|a, b| len(sub(a.pos, c.pos)).total_cmp(&len(sub(b.pos, c.pos)))); if of == "there" { return Ok(yes(o.is_some())); } let o = o.ok_or_else(|| format!("{what}: no other car with this number"))?;
            return Ok(match of { "siren" => yes(o.siren.is_some()), "lamps" => (o.lamps(self.traffic.time()) as i32) as f64, "far" => len(sub(o.pos, c.pos)), "speed" => len(o.vel()) * 3.6, "brake" => yes(o.brake), "horn" => yes(o.horn), "dead" => yes(o.dead), _ => return Err(format!("{what}: no such value of another car")) });
        } }
        if let Some(x) = self.event_now(what) { return Ok(x); } if let Some(t) = what.strip_prefix("row:") { let t = t.replace('_', " "); return Ok(yes(self.menu.open && self.menu.told_rows(self).split(" | ").any(|r| r == t || r.strip_prefix(&t).is_some_and(|r| r.starts_with(": "))))); }
        Ok(match what {
            "car" => self.id as f64, "speed" => c.speed() * 3.6, "x" => c.pos[0], "y" => c.pos[1], "z" => c.pos[2], "heading" => c.heading(), "gear" => c.gear as f64, "wheels" => c.down as f64, "up" => c.y[1], "righting" => yes(self.righting.busy()), "damage" => self.damage.total, "blow" => self.playing.hardest, "boost" => self.boost.points, "boosting" => yes(self.boost.on), "ram" => yes(self.ram.now == dsf::boost::Now::Charge),
            "siren" => yes(self.wail.is_some()), "horn" => yes(self.honk && self.duty() == 0), "lamps" => (self.painter.blink as i32) as f64, "blink" => self.painter.blink as f64, "sirens" => self.traffic.cars.iter().filter(|o| o.siren.is_some()).count() as f64 + yes(self.wail.is_some()),
            "shift" => yes(self.above.is_some()), "level" => self.above.as_ref().map_or(0., |a| a.shift.level as f64), "aimed" => self.aimed().and_then(|a| a.1).map_or(0., f64::from),
            "traffic" => self.traffic.cars.len() as f64, "afloat" => self.extras.afloat[..dsf::sea::GULL].iter().sum::<usize>() as f64, "birds" => self.extras.afloat[dsf::sea::GULL..].iter().sum::<usize>() as f64, "wipers" => dsf::wipers::stroke(), "beam" => self.gloom.dark.max(self.screen.f.beam as f64), "beacons" => self.screen.f.beacons_n as f64, "grass" => self.grass.drawn as f64, "things" => self.extras.street.count()[0] as f64, "fallen" => self.extras.street.count()[1] as f64, "hidden" => self.traffic.cars.iter().filter(|c| self.traffic.guests.iter().any(|g| g.0 == c.model)).count() as f64, "people" => self.walkers.as_ref().map_or(0, |w| w.all.len()) as f64, "chase" => yes(self.police.chase), "felony" => self.siege.heat.level as f64, "copter.high" => self.siege.copter.as_ref().map_or(-1., |c| c.pos[1] - self.car.pos[1]), "roadblocks" => self.siege.blocks.iter().map(|b| b.cars.len()).sum::<usize>() as f64, "roadblock.far" => self.siege.blocks.first().map_or(-1., |b| len(sub(b.at, self.car.pos))), "copter" => yes(self.siege.copter.is_some()), "copter.far" => self.siege.copter.as_ref().map_or(-1., |c| len(sub(c.pos, self.car.pos))), "copter.sees" => yes(self.police.eye), "copter.inside" => yes(self.siege.copter.as_ref().is_some_and(|c| self.world.wall(c.pos[0], c.pos[1], c.pos[2]).is_some())), "cops" => self.police.cops.len() as f64, "hint" => yes(!self.toast.0.is_empty() && self.toast.1 > 0.), "menu" => yes(self.menu.open), "forms" => self.scripts.forms.pieces.len() as f64, "form" => self.scripts.forms.menus.len() as f64, "pages" => self.scripts.pages.count() as f64, "touch" => self.scripts.forms.pieces.iter().filter(|p| matches!(p.kind, modding::forms::Kind::Touch(..)) && p.at[2] > 0.).count() as f64, "formrow" => self.scripts.forms.menus.last().map_or(-1., |m| m.at as f64), "taken" => yes(self.forms_take()), "scripts" => yes(self.scripts.any()), "pace" => self.scripts.pace.unwrap_or(1.), "dare" => self.dare_now().unwrap_or(0) as f64, "counts" => yes(self.panel().is_some_and(|t| t.counts)), "clock" => self.panel().and_then(|t| t.left).unwrap_or(-1.), "done" => self.panel().map_or(0., |t| t.percent), "asked" => yes(self.asked()), "ends" => yes(self.dare_ends()), "previews" => yes(self.previews()), "waits" => yes(self.waits()), "card" => yes(self.hud.previewed()), "dark" => self.garage_dark(), "won" => self.goals.got.dares.len() as f64, "money" => self.goals.got.money as f64, "purse" => self.goals.purse.0 as f64, "look" => self.look.yaw() / RAD, "over" => self.look.over() / RAD, _ => return Err(format!("{what}: no such value")),
        })
    }
    /// One picture of the game: what the loop of the window does (`play` in main.rs), at an even pace
    fn beat(&mut self, h: &mut Hands, dt: f64, grain: [f64; 2], size: (i32, i32)) -> Res<()> {
        if let Some(k) = &h.held { let most = 1200. * dt; let part = h.mouse.map(|m| m.clamp(-most, most)); if part != [0.; 2] { self.look.moved(part[0], part[1], 0.5); h.mouse = [h.mouse[0] - part[0], h.mouse[1] - part[1]]; } self.glance(k, dt); }
        self.frozen = self.menu.open; self.around = if self.menu.cars() { Some(self.around.unwrap_or(self.car.heading() * RAD + 0.6) + dt * 0.22) } else { None }; self.hud.opens = h.map; self.hud.open = clamp(self.hud.open + if h.map { dt } else { -dt } * 4., 0., 1.);
        let mut go = h.fly; if let (true, Some(a)) = (h.seek, &self.above) { let spot = a.shift.spot; let d = a.shift.dir(); let z = norm([d[0], 0., d[2]]); let there = |g: &Game, id| g.traffic.cars.iter().any(|c| c.id == id); if !h.goal.is_some_and(|id| there(self, id)) { h.goal = self.nearest(add(spot, z, 25.), false); } if let Some(c) = h.goal.and_then(|id| self.traffic.cars.iter().find(|c| c.id == id)) { let to = sub(add(c.pos, c.vel(), 0.3), spot); go = [dot(to, z), dot(to, roads::right(z))].map(|x| clamp(x / 14., -1., 1.)); } }
        if let Some(a) = &mut self.above { a.shift.turn(h.turn[0] * dt, h.turn[1] * dt); } let pace = if self.above.is_none() || self.frozen { 1. } else { self.hover(dt, go[0], go[1])? };
        let own = match &mut h.pilot { Some(p) => { let i = self.roads.as_ref().map(|r| p.drive(r, &*self.world, &self.car, &self.traffic, &self.walkers.as_ref().map_or(vec![], |w| w.things()))).unwrap_or_default(); Input { boost: h.own.boost, ram: h.own.ram, ..i } } None => match h.follow.filter(|_| self.in_event()) { Some(top) => { /* who loses by chance tries again, as a player would */ if self.story_lost() { self.event_key(key::ENTER); } self.event_guide(top)? } None => h.own } }; let mut own = own; if let Some(c) = h.ahead.filter(|_| h.aim).and_then(|id| self.traffic.cars.iter().find(|c| c.id == id)) { let d = sub(self.car.pos, c.pos); if dot(d, c.z) < 0. { own.steer = clamp(-0.22 * dot(d, c.x) - 2.6 * dot(self.car.z, c.x), -1., 1.); } } let input = self.driver(own);
        if self.in_intro() { if !self.frozen { self.story_frame(dt); } } else if !self.frozen && !self.blue_wait() { let input = self.script_step(input, dt); let dt = dt * pace * self.scripts.pace.unwrap_or(1.); self.rest += dt; while self.rest >= STEP { self.step(input); self.rest -= STEP; } self.live(dt); self.keep(dt); } self.toast.1 -= dt; if let Some(l) = &mut self.local { l.driver.toast.1 -= dt; } if !self.menu.open { self.hint_time(dt); }
        let eye = self.above.as_ref().map(|a| a.shift.eye).or(self.view.filter(|_| self.in_intro()).map(|v| v.0)).unwrap_or(self.car.pos); self.city.settle(eye, 1e9)?;
        if self.split_visible() { self.draw_pair(size, dt, grain) }
        else { if (self.screen.w, self.screen.h) != size { self.screen.resize(size.0, size.1)?; } self.draw(dt, grain) }
    }
}

/// --host and --join for a script; --wait-peer: begins when the other one is there
fn connect(g: &mut Game, a: &[String], role: Option<dsf::online::Endpoint>) -> Res<()> {
    let Some(role) = role else { return Ok(()) }; g.network_start(role)?; println!("network ready"); let _ = std::io::stdout().flush();
    if a.iter().any(|a| a == "--wait-peer") {
        let since = Instant::now();
        while g.net_stat("players") == Some(0.) {
            g.network_turn()?;
            if since.elapsed().as_secs() >= 20 { return Err("peer did not start".into()); }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    Ok(())
}
/// Two programs that are connected have to play their scripts in real time
fn on_time(g: &mut Game, t: f64, started: Instant) -> Res<()> {
    if g.net.is_none() && !g.menu.seeking() { return Ok(()); } std::thread::sleep(std::time::Duration::from_secs_f64(t).saturating_sub(started.elapsed())); g.network_turn()
}
/// Plays scripts without a card and says which wishes did not come true. A script without a single wish is a mistake: it would always pass
pub fn trial(game: &Path, a: &[String]) -> Res<()> {
    let files: Vec<&String> = a.iter().skip_while(|x| *x != "--try").skip(1).take_while(|x| !x.starts_with("--")).collect(); if files.is_empty() { return Err("--try needs the names of scripts".into()); }
    let network = dsf::online::Endpoint::parse(a)?;
    if files.len() > 1 && network.is_some() { return Err("one script per network player".into()); }
    if files.len() > 1 { return many(&files, a); }
    let f = files[0]; #[cfg(not(metal))] dsf::blank::choose(); gpu::start(None)?;
    let s = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}")).and_then(|t| read(&t).map_err(|e| format!("{f}: {e}")))?; let clock = Instant::now(); let mut g = Game::load(game, s.car, 0, 1)?; if let Some(h) = s.plate { let _ = g.world.plate.set(h); } if let Some([x, z, h]) = s.at { g.put([x, s.from, z], h)?; } g.rnd = Random(0x9E3779B97F4A7C15); g.screen.look.read(&s.style); g.screen.resize(320, 180)?;
    g.loud[2] = s.traffic / dsf::traffic::FULL; g.folks = Some(s.people as usize); g.loud[5] = s.police; g.loud[6] = 0.; g.people(game, &|_, _| ())?; for _ in 0..s.steps { g.step(Input::default()); } g.rest = 0.; g.past.forget();
    connect(&mut g, a, network)?;
    let started = Instant::now();
    let loaded = clock.elapsed().as_secs_f64(); let (mut hands, mut next, mut n, mut wrong, dt) = (Hands::default(), 0, 0, 0, 1. / s.fps);
    for i in 0..=(s.long * s.fps).round() as usize {
        let t = i as f64 * dt; while let Some((_, what, rest)) = s.all.get(next).filter(|e| e.0 <= t + 1e-6).cloned() { next += 1; match what.as_str() {
            "want" => { let (name, sign, x, off) = wish(&rest)?; n += 1; let is = g.now(&name); if !is.as_ref().is_ok_and(|is| holds(*is, &sign, x, off)) { wrong += 1; println!("{f}: at {t:.2} s wanted {rest}, {}", match is { Ok(is) => format!("it is {is:.4}"), Err(e) => e }); } }
            "tell" => println!("{t:.2} s: {}", rest.split_whitespace().map(|w| format!("{w} {}", g.now(w).map_or_else(|e| e, |x| format!("{x:.4}")))).collect::<Vec<_>>().join(", ")), _ => g.told(&mut hands, &what, &rest).map_err(|x| format!("{f}: at {t:.2} s: {x}"))?,
        } }
        on_time(&mut g, t, started)?;
        g.beat(&mut hands, dt, [0.5; 2], (320, 180))?; gpu().end(None)?;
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
    gpu::start(None)?; let mut g = Game::load(game, s.car, 0, 1)?; if let Some(h) = s.plate { let _ = g.world.plate.set(h); } if let Some([x, z, h]) = s.at { g.put([x, s.from, z], h)?; } g.model.paint = s.paint.min(g.model.paints.len() - 1); g.screen.look.read(&s.style); let l = g.screen.look; g.looks.now = if l.rich { render::MODERN } else { (l.film < 2) as usize }; g.looks.all[g.looks.now] = l; let (w, h) = s.size; g.screen.resize(w, h)?; g.city.reach = studio::reach(&l);
    g.loud[2] = s.traffic / dsf::traffic::FULL; g.folks = Some(s.people as usize); g.loud[5] = s.police; g.loud[6] = 0.; g.people(game, &|_, _| ())?; for _ in 0..s.steps { g.step(Input::default()); } g.rest = 0.; g.sound = Some(Sound::quiet(game));
    let mut hands = Hands::default(); let mut next = 0; while s.all.get(next).is_some_and(|e| e.0 <= 0.) { let e = s.all[next].clone(); g.told(&mut hands, &e.1, &e.2)?; next += 1; } g.past.forget(); g.textures(true)?; g.city.settle(g.car.pos, 1e9)?; g.screen.settle(); for _ in 0..30 { if g.split_visible() { g.draw_pair(s.size, 0., [0.5; 2])?; } else { g.draw(0., [0.5; 2])?; } gpu().end(None)?; }
    connect(&mut g, a, dsf::online::Endpoint::parse(a)?)?;
    let (dt, all) = (1. / s.fps, (s.long * s.fps).round() as usize); let out_ = Path::new(out); let (video, sound) = (out_.with_extension(studio::part(out_)), out_.with_extension("part.wav")); let mut film = if stills.is_some() { None } else { Some(Writer::new(&video, s.size, s.fps, Mix::new(s.blend, s.samples), Coded::of(out_, s.samples))?) }; let mut rnd = Random(0x9E3779B97F4A7C15); let (mut heard, mut asked) = (vec![], 0f64); let begun = Instant::now(); let times = std::env::var_os("DSF_TIMES").is_some(); let mut told = String::new();
    for i in 0..all {
        let t = i as f64 * dt; on_time(&mut g, t, begun)?; let clock = Instant::now(); while s.all.get(next).is_some_and(|e| e.0 <= t + 1e-6) { let e = s.all[next].clone(); let one = Instant::now(); g.told(&mut hands, &e.1, &e.2).map_err(|x| format!("at {t:.2} s: {x}"))?; if times { println!("{t:.2} s: {} took {:.1} ms", e.1, one.elapsed().as_secs_f64() * 1e3); } next += 1; }
        let grain = [rnd.next(), rnd.next()]; for j in 0..s.samples { let (gap, open) = studio::gap(j, s.samples, s.shutter, s.fps); g.screen.open = open; g.beat(&mut hands, gap, grain, s.size)?; if j + 1 < s.samples { if let (Some(f), true) = (&mut film, t >= from - 1e-6) { f.put(g.pixels()?, 0, false)?; } else { gpu().end(None)?; } } } if times { println!("{t:.2} s: picture {:.1} ms, card {:.1}", clock.elapsed().as_secs_f64() * 1e3, gpu().times().iter().map(|t| t.1).sum::<f64>()); } asked += RATE as f64 * dt; let n = asked as usize; asked -= n as f64; let q = g.sound.as_mut().unwrap().take(n); if t >= from - 1e-6 { heard.extend(q); }
        let now = format!("{} {:?} pick {:?}", g.name(), g.above.as_ref().map(|a| (a.shift.stage, a.shift.level)), g.above.as_ref().and_then(|a| a.shift.pick)); if now != told || i % (s.fps as usize) == 0 { let c = &g.car; println!("{t:.2} s: {now}, {:.0} km/h, wheels {} damage {:.2} at {:.0},{:.0},{:.0}", c.speed() * 3.6, c.down, g.damage.total, c.pos[0], c.pos[2], c.heading()); let _ = std::io::stdout().flush(); told = now; }
        if let Some(v) = &stills { for (k, x) in v.iter().enumerate() { if (x * s.fps).round() as usize == i { let p = g.output_picture()?; let to = format!("{out}-{}.png", k + 1); std::fs::write(&to, png::write(&p)).map_err(|e| format!("{to}: {e}"))?; println!("picture {to}"); } } gpu().end(None)?; } else if t >= from - 1e-6 { film.as_mut().unwrap().put(g.pixels()?, 0, true)?; } else { gpu().end(None)?; }
    }
    if let Some(n) = &s.keep { studio::plain_name(n)?; g.last(1e9)?.save(&takes_dir().join(format!("{n}.take")))?; println!("take {n}"); } if gpu::mistakes() > 0 { return Err(format!("Vulkan: {} mistakes", gpu::mistakes())); }
    let Some(film) = film else { return Ok(()) }; film.end()?; wav(&sound, &heard)?; let ok = studio::ffmpeg().arg("-i").arg(&video).arg("-i").arg(&sound).args(["-c:v", "copy", "-c:a", "aac", "-b:a", "320k", "-movflags", "+faststart"]).arg(out_).status().map_err(studio::trouble)?.success(); let _ = std::fs::remove_file(&sound); if !ok { return Err("ffmpeg could not add the sound".into()); } let _ = std::fs::remove_file(&video);
    println!("film {out} ({:.1} s, {w}x{h}) in {:.0} s", s.long - from, begun.elapsed().as_secs_f64()); if times { println!("{}", dsf::log::told(all)); } Ok(())
}

#[cfg(test)] mod tests {
    #[test] fn reads_a_script() { let s = super::read("size 1280x540\nat 1,2,90 # there\nlong 4\n2 boost 1\n0.5 menu main\n3 shift\n").unwrap(); assert_eq!((s.size, s.at, s.long), ((1280, 540), Some([1., 2., 90.]), 4.)); assert_eq!(s.all.iter().map(|e| e.1.as_str()).collect::<Vec<_>>(), ["menu", "boost", "shift"]); assert!(super::read("fast 3").is_err()); assert!(super::read("fps x").is_err()); }
}
