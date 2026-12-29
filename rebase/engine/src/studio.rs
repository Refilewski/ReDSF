//! Films in the game: keeping the last minute of driving, showing a take again with other cameras, the editor (J), and drawing a film into a file.
//!   ReDSF.exe --film x.film --out x.mp4 [--from 2 --to 5] [--draft]     needs ffmpeg; progress on the standard output
//!   ReDSF.exe --film x.film --still 1.5,4 --out picture                 picture-1.png ...: single moments, also with both styles
//!   ReDSF.exe --takes [name]                                            what is kept, and what in it is worth showing
//!   ReDSF.exe --drive name [--seconds 40] [--place 1 | --at x,z,heading] [--car 62] [--paint 0] [--wild 0.5] [--traffic 36] [--people 36]    a take driven by the program itself
use super::*;
use dsf::{film::{self, Change, Film, Key, Kind, Layer, Shot}, render::Style, take::{Hit, Moment, Take}, traffic::Other, wwise::RATE};
use std::{collections::HashMap, io::{BufRead, Read}, path::PathBuf, process::{Child, ChildStdin, ChildStdout, Command, Stdio}};

const KEPT: f64 = 90.; const BEAT: f64 = 1. / 60.;
/// The last minute and a half, always there
#[derive(Default)] pub struct Past { all: std::collections::VecDeque<(f64, Vec<f32>)>, clock: f64, pub hits: Vec<Hit> }
impl Past { pub fn forget(&mut self) { self.all.clear(); self.hits.clear(); } }
pub fn takes_dir() -> PathBuf { data::films().join("takes") }
/// Names of the files with this ending, the newest first
pub fn list(dir: &Path, end: &str) -> Vec<String> { let mut l: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|e| e == end)).filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path().file_stem()?.to_str()?.to_string()))).collect(); l.sort_by(|a, b| b.cmp(a)); l.into_iter().map(|f| f.1).collect() }
pub fn plain_name(n: &str) -> Res<()> { if n.is_empty() || n.contains(['/', '\\', ':', ' ']) || n.contains("..") { Err(format!("\"{n}\" cannot be a name: letters, digits, - and _ only")) } else { Ok(()) } }

/// What is being shown: the take, the shot and the time, so that the next picture can go on from there. chased: up to which 1/120 s the camera behind the car has been worked out
#[derive(Default)] pub struct Stage { takes: HashMap<String, Arc<Take>>, name: String, shot: Option<Shot>, t: f64, chased: i64, post: Option<V3> }

impl Game {
    /// Once a frame while driving: writes down where everything is, about 60 times a second
    pub fn keep(&mut self, dt: f64) { let p = &mut self.past; p.clock += dt; if p.all.back().is_some_and(|l| p.clock - l.0 < BEAT * 0.98) { return; } let t = p.clock; let m = self.moment(t); let p = &mut self.past; p.all.push_back((t, m.write())); while p.all.front().is_some_and(|f| t - f.0 > KEPT) { p.all.pop_front(); } }
    fn moment(&mut self, t: f64) -> Moment { let late = self.traffic.rest(); Moment { hits: std::mem::take(&mut self.past.hits), brake: self.brake, dust: self.model.dust, lights: self.traffic.time(), walked: self.walkers.as_ref().map_or(0., |w| w.time), others: self.traffic.cars.iter().filter(|c| c.model < dsf::traffic::FIXED).map(|c| c.later(late)).collect(), people: self.walkers.as_ref().map_or(vec![], |w| w.all.clone()), fallen: self.props.poses(self.car.pos), ..Moment::of(t, self.rest, &self.car, &self.damage) } }
    /// Saves the last seconds as a take. Returns its name
    pub fn keep_last(&mut self, seconds: f64) -> Res<String> {
        let t = system::now(); let name = format!("{}-{:02}-{:02}-{:02}{:02}{:02}", t.year, t.month, t.day, t.hour, t.minute, t.second); self.last(seconds)?.save(&takes_dir().join(format!("{name}.take")))?; Ok(name)
    }
    /// The last seconds of driving, the clock from 0
    pub fn last(&self, seconds: f64) -> Res<Take> {
        let from = self.past.clock - seconds; let all: Vec<Moment> = self.past.all.iter().filter(|m| m.0 >= from).filter_map(|m| Moment::read(&m.1, false)).collect(); if all.len() < 60 { return Err("Drive for a moment first: there is nothing to keep yet".into()); }
        let first = all[0].t; let take = Take { car: self.id, body: self.body, paint: self.model.paint, name: self.name(), all }; let end = take.end(); Ok(take.cut(first, end))
    }
    fn take(&mut self, name: &str) -> Res<Arc<Take>> { if let Some(t) = self.stage.takes.get(name) { return Ok(t.clone()); } plain_name(name)?; let t = Arc::new(Take::load(&takes_dir().join(format!("{name}.take")))?); self.stage.takes.insert(name.into(), t.clone()); Ok(t) }

    /// The car as it was, for the effects and the camera behind it
    fn wear(&mut self, take: &Take, t: f64) {
        let (a, b, k) = take.at(t); let c = &mut self.car; let n = |x: f64, y: f64| mix(x, y, k); c.pos = take.pos(t); (c.x, c.y, c.z) = (norm(ease(a.x, b.x, k)), norm(ease(a.y, b.y, k)), norm(ease(a.z, b.z, k))); (c.vel, c.ang) = (ease(a.vel, b.vel, k), ease(a.ang, b.ang, k)); (c.steer, c.stick, c.rpm, c.time) = (n(a.steer, b.steer), n(a.stick, b.stick), n(a.rpm, b.rpm), n(a.time, b.time)); (c.gear, c.pedal, c.bump, c.afloat, c.rough) = (a.gear, a.pedal, a.bump, a.afloat, a.rough);
        for (w, (p, q)) in c.wheels.iter_mut().zip(a.wheels.iter().zip(&b.wheels)) { (w.up, w.spin, w.smoke) = (n(p.up, q.up), n(p.spin, q.spin), n(p.smoke, q.smoke)); (w.touch, w.ground, w.slip, w.ratio, w.rim, w.roll) = (p.touch, p.ground, p.slip, p.ratio, p.rim, p.roll); w.spot = match (p.spot, q.spot) { (Some(x), Some(y)) if len(sub(x, y)) < 4. => Some(ease(x, y, k)), (x, _) => x }; } c.down = c.wheels.iter().filter(|w| w.touch).count();
        self.brake = n(a.brake, b.brake);
    }
    fn pose_at(take: &Take, t: f64, part: f64) -> Pose { let (a, b, k) = take.at(t); let axis = |p, q| norm(ease(p, q, k)); Pose { part, pos: take.pos(t), x: axis(a.x, b.x), y: axis(a.y, b.y), z: axis(a.z, b.z), steer: mix(a.steer, b.steer, k), wheels: a.wheels.iter().zip(&b.wheels).map(|(p, q)| [mix(p.up, q.up, k), mix(p.spin, q.spin, k), mix(p.flex, q.flex, k)]).collect(), panels: a.parts.iter().zip(&b.parts).map(|(p, q)| p.place().between(&q.place(), k)).collect() } }
    /// The camera behind the car lives in steps of 1/120 s: works them out up to this time, from a second and a half before when it does not go on
    fn follow(&mut self, take: &Take, t: f64, on: bool) -> f64 { let to = (t * 120.).floor() as i64 + 1; let from = if on && to >= self.stage.chased { self.stage.chased } else { let from = ((t - 1.5).max(take.begin()) * 120.) as i64; self.wear(take, from as f64 / 120.); self.chase = Chase::new(&self.car); from }; for i in from + 1..=to { self.wear(take, i as f64 / 120.); self.chase.step(&self.car, dsf::camera::Push::No); } self.stage.chased = to; t * 120. - (to - 1) as f64 }

    /// Puts the whole scene at a second of the film. Returns how many seconds of the take have passed since the last picture, or None after a cut
    pub fn show(&mut self, f: &Film, s: f64, asp: f64) -> Res<Option<f64>> {
        let (i, at) = f.at(s); let shot = &f.shots[i]; let name = shot.take.clone().unwrap_or_else(|| f.take.clone()); let take = self.take(&name)?; let t = clamp(shot.time(at), take.begin(), take.end());
        if (take.car, take.body) != (self.id, self.body) { self.choose(take.car, take.body)?; } self.model.paint = take.paint.min(self.model.paints.len() - 1);
        if self.stage.name != name { self.slots.clear(); } // every take counts its cars from the start: the same number is another model there
        let same = self.stage.name == name && self.stage.shot.as_ref() == Some(shot); let was = self.stage.t; let on = same && t >= was && t - was < 0.5; let part = self.follow(&take, t, on);
        if !on { // tyre marks of the last 20 s and the smoke that is still in the air
            self.smoke.clear(); self.debris.clear(); self.marks.clear(); let look = self.screen.look; let dry = !look.wet() || look.snow; let n = (((t - take.begin()).min(20.)) * 30.) as i64; for k in (0..n).rev() { self.wear(&take, t - k as f64 / 30.); if dry { self.marks.wheels(&self.car, look.snow); } if k < 90 { self.smoke.step(&self.car, 1. / 30.); } }
        }
        self.wear(&take, t); let (a, b, k) = take.at(t); self.damage.total = a.total; self.damage.parts.clone_from(&a.parts); self.model.dust = a.dust; self.rest = 0.; let pose = Game::pose_at(&take, t, part);
        if self.stage.post.is_none() || !same { let (g, w) = (&*self, &self.world); self.stage.post = if shot.cam.kind == Kind::Stand { Some(shot.post(&take, asp < 1., &|p| w.ground(p[0], p[2], p[1]).map(|g| g.h), &|b, d, far| g.free(b, d, far))) } else { None }; }
        self.camera = match shot.cam.kind { Kind::Bonnet => 1, Kind::Bumper => 2, _ => 0 }; self.view = None; self.around = None; self.look = Default::default(); self.pose = None;
        let view = if let Some(f) = &self.fly { (f.eye, add(f.eye, f.dir(), 1.), f.fov) } else if matches!(shot.cam.kind, Kind::Chase | Kind::Bonnet | Kind::Bumper) { let (e, l, fov) = self.watch(&pose); (e, l, if asp < 1. { 2. * ((fov * RAD / 2.).tan() * 1.6).atan() / RAD } else { fov }) } else { shot.eye(&take, at, s, asp, self.stage.post, &|b, d, far| self.free(b, d, far)) }; self.view = Some(view);
        // a car of the traffic with the camera inside it would fill the whole picture
        let near = |c: &Other| { let d = sub(view.0, c.pos); let l = [dot(d, c.x), d[1], dot(d, c.z)]; (0..3).all(|k| l[k] > c.size.lo[k] - 0.25 && l[k] < c.size.hi[k] + 0.25) }; let cars: Vec<Other> = a.others.iter().map(|o| { let mut c = b.others.iter().find(|p| p.id == o.id).map_or(o.clone(), |p| o.between(p, k)); c.horn = o.horn && a.t > was; c }).filter(|c| !near(c)).collect(); self.props.show(&a.fallen); self.traffic.show(cars, mix(a.lights, b.lights, k));
        if let Some(w) = &mut self.walkers { w.all = a.people.iter().map(|p| b.people.iter().find(|q| q.id == p.id).map_or(p.clone(), |q| p.between(q, k))).collect(); w.time = mix(a.walked, b.walked, k); }
        if on { let floor = self.car.under_wheels(); for h in take.hits(was, t) { if h.prop == 0 { self.smoke.strike(h.at, h.how, self.car.vel, floor); self.debris.crash(h.how, h.at, self.car.vel, floor); } else { self.debris.blast(&self.props.blasts(h.which, self.car.vel, self.car.mass), &*self.world); } } }
        if on { if let Some(q) = &self.sound { for h in take.hits(was, t) { q.hit(h.at, h.how, h.car, h.prop); } } } self.pose = Some(pose); self.stage.name = name; self.stage.shot = Some(shot.clone()); self.stage.t = t; self.screen.wind = Some(t as f32);
        if on { Ok(Some(t - was)) } else { self.screen.cut(); self.painter.cut(); self.was = self.car.pos; Ok(None) }
    }
    /// Back to driving
    fn unshow(&mut self) { self.slow = 1.; self.pose = None; self.view = None; self.stage = Stage::default(); self.screen.wind = None; self.screen.sun = None; self.past.all.clear(); }
}

// ---- a film into a file
pub fn trouble(e: std::io::Error) -> String { if e.kind() == std::io::ErrorKind::NotFound { "ffmpeg was not found. Install it (for example: winget install Gyan.FFmpeg) and start the program again".into() } else { e.to_string() } }
pub fn ffmpeg() -> Command { let mut c = Command::new("ffmpeg"); c.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y"]); dsf::system::quiet(&mut c); c } // no black window
/// Lays pictures over each other as a long exposure does: in linear light, with a weight for each
fn exposure(v: &[(&[u8], u32)]) -> Vec<u8> {
    static LIGHT: std::sync::OnceLock<(Vec<u32>, Vec<u8>)> = std::sync::OnceLock::new();
    let (to, back) = LIGHT.get_or_init(|| ((0..256).map(|i| { let x = i as f64 / 255.; ((if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }) * 65535.).round() as u32 }).collect(), (0..65536).map(|i| { let x = i as f64 / 65535.; ((if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1. / 2.4) - 0.055 }) * 255.).round() as u8 }).collect()));
    let all: u32 = v.iter().map(|x| x.1).sum(); let mut sum = vec![all / 2; v[0].0.len()]; for (px, k) in v { for (s, p) in sum.iter_mut().zip(*px) { *s += to[*p as usize] * k; } } sum.iter().map(|s| back[(s / all) as usize]).collect()
}
/// Makes one picture of every n, with those before and after it: weights 1 2 1 for n = 2, 1 2 3 2 1 for 3. A picture of another shot never gets in
struct Blend { n: usize, held: std::collections::VecDeque<(usize, usize, Vec<u8>)>, seen: usize, next: usize }
impl Blend {
    fn new(n: usize) -> Blend { Blend { n: n.max(1), held: Default::default(), seen: 0, next: 0 } }
    fn made(&mut self) -> Option<Vec<u8>> {
        let (n, mid) = (self.n, self.next); let shot = self.held.iter().find(|h| h.0 == mid)?.1; self.next += n;
        let v: Vec<(&[u8], u32)> = self.held.iter().filter(|h| h.1 == shot && h.0.abs_diff(mid) < n).map(|h| (&h.2[..], (n - h.0.abs_diff(mid)) as u32)).collect(); Some(exposure(&v))
    }
    fn put(&mut self, px: Vec<u8>, shot: usize) -> Option<Vec<u8>> {
        if self.n == 1 { return Some(px); } self.held.push_back((self.seen, shot, px)); self.seen += 1; while self.held.front().is_some_and(|h| h.0 + self.n <= self.next) { self.held.pop_front(); }
        if self.seen >= self.next + self.n { self.made() } else { None }
    }
    fn end(&mut self) -> Option<Vec<u8>> { if self.n > 1 { self.made() } else { None } }
}

/// Takes pictures one after another, fps of them a second, and writes one for every `blend`. rough: a working copy, nearly without loss.
/// Blending and ffmpeg have a thread of their own, so the next picture is drawn meanwhile; at most three wait
pub struct Writer { to: Option<std::sync::mpsc::SyncSender<(Vec<u8>, usize)>>, work: Option<std::thread::JoinHandle<Res<()>>> }
impl Writer {
    pub fn new(file: &Path, (w, h): (i32, i32), fps: f64, blend: usize, rough: bool) -> Res<Writer> {
        let fps = fps / blend.max(1) as f64; let mut c = ffmpeg(); c.args(["-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{w}x{h}"), "-r", &fps.to_string(), "-i", "-"]);
        if rough { c.args(["-c:v", "libx264rgb", "-preset", "ultrafast", "-crf", "6", "-g", "30"]); } else { c.args(["-vf", "scale=out_color_matrix=bt709:out_range=tv", "-c:v", "libx264", "-preset", "fast", "-crf", "14", "-pix_fmt", "yuv420p", "-profile:v", "high", "-bf", "2", "-g", &format!("{}", (fps / 2.).ceil()), "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv", "-movflags", "+faststart"]); }
        let mut child: Child = c.arg(file).stdin(Stdio::piped()).spawn().map_err(trouble)?; let mut out: ChildStdin = child.stdin.take().unwrap(); let (to, from) = std::sync::mpsc::sync_channel::<(Vec<u8>, usize)>(3);
        let work = std::thread::spawn(move || {
            let mut b = Blend::new(blend); let mut all = || -> std::io::Result<()> { while let Ok((px, shot)) = from.recv() { if let Some(p) = b.put(px, shot) { out.write_all(&p)?; } } if let Some(p) = b.end() { out.write_all(&p)?; } Ok(()) }; let done = all(); drop(all); drop(out);
            let ok = child.wait().map_err(|e| e.to_string())?.success(); done.map_err(|e| format!("ffmpeg stopped: {e}"))?; if ok { Ok(()) } else { Err("ffmpeg could not write the film".into()) }
        }); Ok(Writer { to: Some(to), work: Some(work) })
    }
    /// shot: its number, so that nothing is blended over a cut
    pub fn put(&mut self, px: Vec<u8>, shot: usize) -> Res<()> { if self.to.as_ref().is_some_and(|t| t.send((px, shot)).is_ok()) { Ok(()) } else { self.close()?; Err("ffmpeg stopped".into()) } }
    fn close(&mut self) -> Res<()> { drop(self.to.take()); self.work.take().map_or(Ok(()), |w| w.join().unwrap_or_else(|_| Err("writing the film broke off".into()))) }
    pub fn end(mut self) -> Res<()> { self.close() }
}
impl Drop for Writer { fn drop(&mut self) { let _ = self.close(); } }
struct Reader { child: Child, from: ChildStdout, px: Vec<u8> }
impl Reader {
    fn new(file: &Path, (w, h): (i32, i32)) -> Res<Reader> { let mut child = ffmpeg().arg("-i").arg(file).args(["-f", "rawvideo", "-pix_fmt", "rgba", "-"]).stdin(Stdio::null()).stdout(Stdio::piped()).spawn().map_err(trouble)?; let from = child.stdout.take().unwrap(); Ok(Reader { child, from, px: vec![0; (w * h * 4) as usize] }) }
    fn next(&mut self) -> Res<()> { self.from.read_exact(&mut self.px).map_err(|e| format!("a working copy ends too early: {e}")) }
}
impl Drop for Reader { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }

/// Lays the drawn layers over each other: first those of each style, then the two styles beside each other
fn together(f: &Film, layers: &[Layer], keys: &[[f64; 3]], s: f64, px: &mut dyn FnMut(usize) -> Vec<u8>) -> Vec<u8> {
    let (w, h) = (f.size.0 as usize, f.size.1 as usize); let mut side = |left: bool| { let mut out: Option<Vec<u8>> = None; for (i, l) in layers.iter().enumerate().filter(|l| l.1.left == left && l.1.on(s)) { let mut top = px(i); if let Some(below) = &out { film::cover(below, &mut top, w, h, l, s); } out = Some(top); } out.unwrap_or_default() };
    let mut right = side(false); if f.against.is_some() { let left = side(true); film::join(&left, &mut right, w, h, film::line(keys, s)); } right
}
pub fn wav(file: &Path, d: &[i16]) -> Res<()> { let n = d.len() as u32 * 2; let r = RATE as u32; let mut o = b"RIFF".to_vec(); o.extend((36 + n).to_le_bytes()); o.extend(b"WAVEfmt "); for x in [16u32, 2 << 16 | 1, r, r * 4, 16 << 16 | 4] { o.extend(x.to_le_bytes()); } o.extend(b"data"); o.extend(n.to_le_bytes()); o.extend(d.iter().flat_map(|x| x.to_le_bytes())); std::fs::write(file, o).map_err(|e| format!("{}: {e}", file.display())) }

impl Game {
    /// What the picture is made with at this second. After a change it needs a few pictures to settle
    fn dress_up(&mut self, (look, sun): (Style, Option<f64>)) -> bool { let was = self.screen.look; self.screen.look = look; self.screen.sun = sun; self.screen.steps = true; let hour = if sun.is_some() { was.hour } else { look.hour }; Style { hour, ..look } != was }
    /// One picture of the film in one style. dt: how long after the last one; None: the first after a cut
    fn frame(&mut self, f: &Film, l: &Layer, s: f64, grain: [f64; 2]) -> Res<()> {
        let new = self.dress_up(l.look(s)); let (w, h) = f.size; self.screen.resize(w, h)?; let asp = w as f64 / h as f64;
        if self.stage.shot.is_none() && s - f.begin(f.at(s).0) > 13. / f.fps { // a stretch that begins in the middle of a shot: a run-up that nobody sees
            for k in (1..=12).rev() { let step = self.show(f, s - k as f64 / f.fps, asp)?; let eye = self.view.unwrap().0; if step.is_none() { self.textures(true)?; self.screen.settle(); } self.city.settle(eye, 1e9)?; if step.is_none() { self.screen.blink(); for _ in 0..4 { self.draw(0., grain)?; gpu().end(None)?; } self.screen.blink(); } self.draw(step.unwrap_or(0.), grain)?; gpu().end(None)?; }
        }
        let step = self.show(f, s, asp)?; self.slow = step.map_or(f.shots[f.at(s).0].speed[0], |d| d * f.fps).clamp(0.02, 1.); let new = new && step.is_none(); let eye = self.view.map_or(self.car.pos, |v| v.0); self.city.settle(eye, 1e9)?;
        self.words = if f.labels && f.against.is_some() { let (r, t) = (self.screen.look, l.left); Some((render::LOOKS[if r.rich { render::MODERN } else if r.film < 2 { 1 } else { 0 }].1.to_uppercase(), t)) } else { None };
        if new || step.is_none() { self.textures(true)?; self.city.settle(eye, 1e9)?; self.screen.settle(); if step.is_none() { self.screen.blink(); } for _ in 0..14 { self.draw(0., grain)?; gpu().end(None)?; } if step.is_none() { self.screen.blink(); } } self.draw(step.unwrap_or(0.), grain)
    }
    pub fn pixels(&mut self) -> Res<Vec<u8>> { let mut px = self.screen.out().read()?; for p in px.chunks_exact_mut(4) { p[3] = 255; } gpu().end(None)?; Ok(px) }
    /// The sound of the whole film. In slow motion it gets deeper, as a tape that runs slower
    fn noise(&mut self, game: &Path, f: &Film, from: usize, to: usize) -> Res<Vec<i16>> {
        self.sound = Some(Sound::quiet(game)); let mut raw: Vec<i16> = vec![0; 2]; let mut out: Vec<i16> = vec![]; let (mut need, mut asked) = (0f64, 0f64); let (w, h) = f.size; self.stage.shot = None;
        for i in from..to { let s = i as f64 / f.fps; self.dress_up(f.look(s)); let step = self.show(f, s, w as f64 / h as f64)?; let dt = step.unwrap_or(f.shots[f.at(s).0].speed[0] / f.fps); let v = self.view.unwrap(); if step.is_none() { self.ear = v.0; } self.listen(v, dt);
            need += dt * RATE as f64; let q = self.sound.as_mut().unwrap(); let more = need as usize; need -= more as f64; let first = raw.len() / 2 - 1; raw.extend(q.take(more)); asked += RATE as f64 / f.fps; let n = asked as usize; asked -= n as f64; // so many samples of the film from so many of the take
            for k in 0..n { let x = (k + 1) as f64 / n as f64 * more as f64; let j = first + x as usize; let e = x.fract(); for c in 0..2 { let p = raw[(j * 2 + c).min(raw.len() - 2 + c)] as f64; let q = raw[(j * 2 + 2 + c).min(raw.len() - 2 + c)] as f64; out.push(mix(p, q, e) as i16); } } let keep = raw.len() - 2; raw.drain(..keep); }
        let n = out.len() / 2; let soft = (RATE as usize / 20).min(n / 2); for k in 0..soft { for c in 0..2 { let g = k as f64 / soft as f64; for j in [k, n - 1 - k] { out[j * 2 + c] = (out[j * 2 + c] as f64 * g) as i16; } } } self.sound = None; Ok(out)
    }
}

/// For the tests and the MCP server too: draws a film, or single moments of it
pub fn run(game: &Path, a: &[String]) -> Res<()> {
    let get = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)); let file = get("--film").ok_or("--film needs a file name")?; let out = get("--out").ok_or("--out needs a file name")?; let num = |n: &str| get(n).map(|s| s.parse::<f64>().map_err(|_| format!("{n}: {s} is not a number"))).transpose();
    let mut f = Film::read(&std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?).map_err(|e| format!("{file}: {e}"))?; if a.iter().any(|x| x == "--draft") { f.size = (f.size.0 / 4 * 2, f.size.1 / 4 * 2); f.fps = (f.fps / f.blend as f64).min(30.); f.blend = 1; for s in [Some(&mut f.style), f.against.as_mut()].into_iter().flatten() { *s += " dlss5=0"; } }
    gpu::start(None)?; let first = f.shots[0].take.clone().unwrap_or_else(|| f.take.clone()); plain_name(&first)?; let t = Take::load(&takes_dir().join(format!("{first}.take")))?; let mut g = Game::load(game, t.car, t.body, 0)?; g.loud[2] = 0.; g.loud[3] = 0.; g.people(game, &|_, _| ())?; g.clean = !f.hud; g.stage.takes.insert(first, Arc::new(t)); let long = f.long(); let keys = if f.against.is_some() { f.keys()? } else { vec![] };
    let layers: Vec<Layer> = f.layers(false).into_iter().chain(if f.against.is_some() { f.layers(true) } else { vec![] }).collect(); let say = |t: String| { println!("{t}"); let _ = std::io::stdout().flush(); };
    if let Some(t) = get("--still") {
        for (n, t) in t.split(',').enumerate() { let s: f64 = t.parse().map_err(|_| format!("--still: {t} is not a number"))?; let s = clamp(s, 0., long - 1e-3); let mut all: HashMap<usize, Vec<u8>> = HashMap::new(); for (i, l) in layers.iter().enumerate().filter(|l| l.1.on(s)) { g.stage.shot = None; g.frame(&f, l, (s - 0.1).max(0.), [0.5; 2])?; gpu().end(None)?; for k in (0..4).rev() { g.frame(&f, l, (s - k as f64 / 60.).max(0.), [0.5; 2])?; if k > 0 { gpu().end(None)?; } } all.insert(i, g.pixels()?); }
            let px = together(&f, &layers, &keys, s, &mut |i| all.remove(&i).unwrap_or_default()); let to = format!("{out}-{}.png", n + 1); std::fs::write(&to, png::write(&png::Image { w: f.size.0 as usize, h: f.size.1 as usize, px })).map_err(|e| format!("{to}: {e}"))?; say(format!("picture {to}")); }
        return if gpu::mistakes() > 0 { Err(format!("Vulkan: {} mistakes", gpu::mistakes())) } else { Ok(()) };
    }
    let out = Path::new(out); let (from, to) = (num("--from")?.unwrap_or(0.), num("--to")?.unwrap_or(long).min(long)); let (from, to) = ((from * f.fps).round() as usize, ((to * f.fps).round() as usize).max(1)); if from >= to { return Err("--from and --to: nothing between them".into()); } let part = |n: &str| out.with_extension(format!("{n}.part.mkv")); let begun = Instant::now();
    let sound = out.with_extension("part.wav"); let loud = f.sound; if loud { let d = g.noise(game, &f, from, to)?; wav(&sound, &d)?; say("sound ready".into()); }
    // each stretch with its own settings is drawn alone, so that everything that remembers the last pictures (light, edges, DLSS 5) has a past of its own
    let works: Vec<(usize, usize, usize)> = layers.iter().enumerate().map(|(i, l)| (i, ((l.from * f.fps).ceil().max(0.) as usize).max(from), if l.to == f64::MAX { to } else { ((l.to * f.fps).ceil() as usize).min(to) })).filter(|w| w.1 < w.2).collect(); let one = works.len() == 1; let all: usize = works.iter().map(|w| w.2 - w.1).sum(); let mut done = 0; let video = out.with_extension("part.mp4"); let mut rnd = Random(0x9E3779B97F4A7C15);
    for &(i, a, b) in &works {
        let to = if one { video.clone() } else { part(&i.to_string()) }; let mut w = Writer::new(&to, f.size, f.fps, if one { f.blend } else { 1 }, !one)?; g.stage.shot = None; for k in a..b { g.frame(&f, &layers[i], k as f64 / f.fps, [rnd.next(), rnd.next()])?; w.put(g.pixels()?, f.at(k as f64 / f.fps).0)?; done += 1; if done % 10 == 0 || done == all { let s = begun.elapsed().as_secs_f64(); say(format!("frame {done} of {all}, {:.0} s left", s / done as f64 * (all - done) as f64)); } } w.end()?;
    } if gpu::mistakes() > 0 { return Err(format!("Vulkan: {} mistakes", gpu::mistakes())); }
    if !one {
        say("putting it together".into()); let mut w = Writer::new(&video, f.size, f.fps, f.blend, false)?; let mut open: HashMap<usize, Reader> = HashMap::new();
        for k in from..to { let s = k as f64 / f.fps; for &(i, a, b) in &works { if k == a { open.insert(i, Reader::new(&part(&i.to_string()), f.size)?); } if k >= b { open.remove(&i); } } for r in open.values_mut() { r.next()?; } w.put(together(&f, &layers, &keys, s, &mut |i| open.get(&i).map_or(vec![0; (f.size.0 * f.size.1 * 4) as usize], |r| r.px.clone())), f.at(s).0)?; } w.end()?; drop(open);
        if f.apart { for left in [false, true] { let own: Vec<_> = works.iter().filter(|w| layers[w.0].left == left).collect(); if own.is_empty() { continue; } let alone = Film { against: None, ..f.clone() }; let to_ = out.with_extension(if left { "left.mp4" } else { "right.mp4" }); let mut w = Writer::new(&to_, f.size, f.fps, f.blend, false)?; let mut open: HashMap<usize, Reader> = HashMap::new();
            for k in from..to { let s = k as f64 / f.fps; for &&(i, a, b) in &own { if k == a { open.insert(i, Reader::new(&part(&i.to_string()), f.size)?); } if k >= b { open.remove(&i); } } for r in open.values_mut() { r.next()?; } let mine: Vec<Layer> = layers.iter().enumerate().map(|(i, l)| { let mut l = l.clone(); l.left = own.iter().all(|w| w.0 != i); l }).collect(); w.put(together(&alone, &mine, &[], s, &mut |i| open.get(&i).map_or(vec![], |r| r.px.clone())), f.at(s).0)?; } w.end()?; } }
        for w in &works { let _ = std::fs::remove_file(part(&w.0.to_string())); }
    }
    let mut c = ffmpeg(); c.arg("-i").arg(&video); let mut mixed = vec![]; let mut n = 1; if loud { c.arg("-i").arg(&sound); mixed.push((n, 1.)); n += 1; } if let Some((m, k)) = &f.music { c.args(["-ss", &(from as f64 / f.fps).to_string(), "-i", m]); mixed.push((n, *k)); } let secs = (to - from) as f64 / f.fps;
    if !mixed.is_empty() { let mut t: String = mixed.iter().map(|(i, k)| format!("[{i}:a]volume={k},aresample=48000[a{i}];")).collect(); t += &mixed.iter().map(|m| format!("[a{}]", m.0)).collect::<String>(); t += &format!("amix=inputs={}:duration=longest:normalize=0,alimiter=limit=0.95,apad,atrim=0:{secs}[a]", mixed.len()); c.args(["-filter_complex", &t, "-map", "0:v", "-map", "[a]", "-c:a", "aac", "-b:a", "320k"]); }
    let ok = c.args(["-c:v", "copy", "-movflags", "+faststart"]).arg(out).status().map_err(trouble)?.success(); let _ = std::fs::remove_file(&sound); if !ok { return Err("ffmpeg could not add the sound (is the music file right?)".into()); } let _ = std::fs::remove_file(&video);
    say(format!("film {} ({secs:.1} s, {}x{}, {} frames a second) in {:.0} s", out.display(), f.size.0, f.size.1, f.fps / f.blend as f64, begun.elapsed().as_secs_f64())); Ok(())
}

/// A blow that pushes up more than aside: the car came down after a jump, it did not run into anything
fn landed(t: &Take, at: f64) -> bool { let (a, b) = (t.at(at - 0.05).0.vel, t.at(at + 0.05).0.vel); (b[1] - a[1]).abs() > (b[0] - a[0]).hypot(b[2] - a[2]) }
pub fn tell(name: Option<&String>) -> Res<()> {
    let Some(n) = name.filter(|n| !n.starts_with("--")) else { for n in list(&takes_dir(), "take") { println!("{n}"); } return Ok(()); }; plain_name(n)?; let t = Take::load(&takes_dir().join(format!("{n}.take")))?; let top = t.all.iter().map(|m| len(m.vel)).fold(0., f64::max) * 3.6; println!("{}: {:.1} s, up to {top:.0} km/h, {} cars and {} people around", t.name, t.end(), t.all[0].others.len(), t.all[0].people.len());
    let mut hits: Vec<(f64, f64, bool)> = vec![]; for m in &t.all { for h in &m.hits { match hits.last_mut() { Some(q) if m.t - q.0 < 0.5 && q.2 == h.car => q.1 = q.1.max(h.how), _ if h.car || !landed(&t, m.t) => hits.push((m.t, h.how, h.car)), _ => {} } } } println!("touches: {}", if hits.is_empty() { "nothing".into() } else { hits.iter().map(|h| format!("{} at {:.1} s ({:.0} N s)", if h.2 { "a car" } else { "a wall" }, h.0, h.1)).collect::<Vec<_>>().join(", ") });
    for g in t.good() { println!("{:.1}-{:.1} s {} {:.2}", g.from, g.to, g.what.name(), g.much); } let mut s = 0.; while s < t.end() { let (m, ..) = t.at(s); println!("at {s:.0} s: x {:.0} y {:.0} z {:.0}, {:.0} km/h", m.pos[0], m.pos[1], m.pos[2], len(m.vel) * 3.6); s += 5.; } Ok(())
}

/// --direct TAKE --out x.film [--seconds 20] [--set "size 1080x1920;against look=original"]: a film cut from the best moments
pub fn direct(a: &[String]) -> Res<()> {
    let get = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)); let (n, out) = (get("--direct").ok_or("--direct needs a take")?, get("--out").ok_or("--out needs a file name")?); plain_name(n)?; let t = Take::load(&takes_dir().join(format!("{n}.take")))?; let secs = get("--seconds").map_or(Ok(20.), |s| s.parse::<f64>()).map_err(|_| "--seconds: not a number")?;
    let mut text = Film::direct(n, &t, clamp(secs, 1., 300.), Film::default()).text(); if let Some(s) = get("--set") { let (head, shots) = text.split_at(text.find("shot ").unwrap_or(0)); text = format!("{head}{}\n{shots}", s.split(';').map(str::trim).collect::<Vec<_>>().join("\n")); } let f = Film::read(&text)?; std::fs::write(out, f.text()).map_err(|e| format!("{out}: {e}"))?; print!("{}", f.text()); Ok(())
}
/// --check x.film: is it written well, and when each shot begins and ends
pub fn check(a: &[String]) -> Res<()> {
    let file = a.iter().position(|x| x == "--check").and_then(|i| a.get(i + 1)).ok_or("--check needs a file name")?; let f = Film::read(&std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?)?; if f.against.is_some() { f.keys()?; } for t in [Some(&f.style), f.against.as_ref()].into_iter().flatten().chain(f.changes.iter().map(|c| &c.text)) { if let Some(w) = Style::odd(t) { return Err(format!("{w}: no such setting or value")); } } let mut s = 0.;
    for (i, q) in f.shots.iter().enumerate() { let n = q.take.as_ref().unwrap_or(&f.take); plain_name(n)?; let t = Take::load(&takes_dir().join(format!("{n}.take")))?; if q.from < t.begin() - 0.01 || q.to > t.end() + 0.05 { return Err(format!("shot {}: from {} to {}, but the take {n} has {:.1} to {:.1} s", i + 1, q.from, q.to, t.begin(), t.end())); } println!("shot {}: {s:.2}-{:.2} s of the film, {}-{} s of {n}, {}", i + 1, s + q.long(), q.from, q.to, q.name); s += q.long(); } for c in f.changes.iter().filter(|c| c.at >= s) { println!("note: the change at {} s comes after the end", c.at); } println!("good: {s:.2} s, {}x{}", f.size.0, f.size.1); Ok(())
}
/// The program drives along the streets by itself. wild: 0 calm, 1 fast and sideways
pub fn drive(game: &Path, a: &[String]) -> Res<()> {
    let get = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)); let num = |n: &str, d: f64| get(n).map_or(Ok(d), |s| s.parse::<f64>().map_err(|_| format!("{n}: {s} is not a number"))); let name = get("--drive").ok_or("--drive needs a name")?; plain_name(name)?; let (seconds, wild) = (num("--seconds", 40.)?.clamp(2., 600.), clamp(num("--wild", 0.5)?, 0., 1.));
    gpu::start(None)?; let mut g = Game::load(game, num("--car", 62.)? as u32, num("--body", 0.)? as usize, num("--place", 1.)? as usize)?; if let Some(p) = get("--at") { let p: Vec<f64> = p.split(',').filter_map(|x| x.parse().ok()).collect(); let [x, z, h] = p[..] else { return Err("--at: x,z,heading".into()) }; g.put([x, 1e4, z], h)?; } g.model.paint = (num("--paint", 0.)? as usize).min(g.model.paints.len() - 1); g.loud[2] = num("--traffic", 36.)? / 60.; g.loud[3] = num("--people", 36.)? / 60.; g.people(game, &|_, _| ())?;
    let mut all = vec![]; let mut pilot = dsf::pilot::Pilot::new(wild, name); for i in 0..(seconds * 60.) as usize { let input = g.roads.as_ref().map(|r| pilot.drive(r, &*g.world, &g.car, &g.traffic, &g.walkers.as_ref().map_or(vec![], |w| w.things()))).unwrap_or_default(); for _ in 0..4 { g.step(input); } let eye = add(g.car.pos, g.car.z, -6.); g.sight = (eye, g.car.z); g.live(BEAT); all.push(g.moment(i as f64 / 60.)); }
    let t = Take { car: g.id, body: g.body, paint: g.model.paint, name: g.name(), all }; t.save(&takes_dir().join(format!("{name}.take")))?; println!("thought {:.1} s, corners {}, sideways {}", pilot.spent, pilot.corners[0], pilot.corners[1]); tell(Some(name))
}
// ---- the editor
/// What a row of the menu or a key does in the editor
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Do { Keep, Open, Leave, Play, Go(i32), Pick(i32), Cam(usize), Pace(usize), From(i32), To(i32), Turn(i32), Far(i32), High(i32), Fov(i32), Shake(i32), Follow, Cut, Drop, Add, Hand, Key, NoKeys, Take(i32), Auto(usize), Format(usize), Rate, Against(usize), Split(usize), Labels, Sound, Hud, How(usize), Slow(i32), Forget, Record, Stop, Folder, Undo, New, File(i32) }
/// Paces of a shot: how it is called, the values it goes through
pub const PACES: [(&str, &[f64]); 10] = [("As it was", &[1.]), ("75 %", &[0.75]), ("50 %", &[0.5]), ("30 %", &[0.3]), ("15 %", &[0.15]), ("Slow in the middle", &[1., 0.25, 1.]), ("Slows down", &[1.2, 0.3]), ("Speeds up", &[0.3, 1.2]), ("Twice as fast", &[2.]), ("Time lapse", &[6.])];
pub const FORMATS: [(&str, (i32, i32)); 6] = [("YouTube, 1080p", (1920, 1080)), ("YouTube, 1440p", (2560, 1440)), ("YouTube, 4K", (3840, 2160)), ("TikTok, upright", (1080, 1920)), ("Square", (1080, 1080)), ("Cinema, 21:9", (2560, 1080))];
pub const LENGTHS: [f64; 5] = [10., 15., 30., 45., 60.];
/// news: the last line the drawing program has said
struct Job { child: Child, news: Arc<std::sync::Mutex<String>>, out: PathBuf }
impl Drop for Job { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }
/// s: second of the film, where the head stands; own: the user's settings and car, for the way back; how, long: how changes of the picture come in
pub struct Studio { pub film: Film, pub name: String, pub s: f64, pub play: bool, pub sel: usize, pub how: usize, pub long: f64, pub takes: Vec<String>, past: Vec<Film>, job: Option<Job>, note: (String, f64), own: (String, Looks, usize, bool), good: Vec<dsf::take::Good> }
impl Studio {
    pub fn shot(&self) -> &Shot { &self.film.shots[self.sel.min(self.film.shots.len() - 1)] }
    pub fn busy(&self) -> Option<String> { self.job.as_ref().map(|j| j.news.lock().map(|n| n.clone()).unwrap_or_default()) } pub fn note(&self) -> Option<&str> { if self.note.1 > 0. { Some(&self.note.0) } else { None } }
    pub fn pace(&self) -> Option<usize> { PACES.iter().position(|p| p.1 == self.shot().speed.as_slice()) } pub fn cam(&self) -> usize { film::CAMS.iter().position(|c| c.0 == self.shot().name).unwrap_or(0) }
    /// Marks for the line of time: seconds of the film where something good happens
    pub fn marks(&self) -> Vec<(f64, &'static str)> { let mut from = 0.; let mut o = vec![]; for q in &self.film.shots { if q.take.is_none() { for g in &self.good { let t = (g.from + g.to) / 2.; if t > q.from && t < q.to { o.push((from + q.when(t), g.what.name())); } } } from += q.long(); } o }
}

impl Game {
    fn note(&mut self, t: String) { if let Some(s) = &mut self.studio { s.note = (t, 5.); } else { self.toast = (t, 5.); } }
    fn store(&self) -> Res<PathBuf> { let s = self.studio.as_ref().ok_or("no film")?; let d = data::films(); std::fs::create_dir_all(&d).map_err(|e| e.to_string())?; let f = d.join(format!("{}.film", s.name)); std::fs::write(&f, s.film.text()).map_err(|e| format!("{}: {e}", f.display()))?; Ok(f) }
    fn load_good(&mut self) { let Some(n) = self.studio.as_ref().map(|s| s.film.take.clone()) else { return }; let good = self.take(&n).map(|t| t.good()).unwrap_or_default(); if let Some(s) = &mut self.studio { s.good = good; } }
    /// The studio works with a copy of the user's settings, made of what the film says
    fn open_studio(&mut self) -> Res<()> {
        if self.studio.is_some() { return Ok(()); } let mut takes = list(&takes_dir(), "take"); if takes.is_empty() { let n = self.keep_last(60.)?; takes.insert(0, n); }
        let name = takes[0].clone(); let take = self.take(&name)?; let mine = self.looks.all[render::MODERN]; let base = format!("look=modern2 quality=best {}", Style::new().best().towards(Style { scale: 1., ..mine.best() })); let f = data::films().join(format!("{name}.film")); let film = std::fs::read_to_string(&f).ok().and_then(|t| Film::read(&t).ok()).unwrap_or_else(|| Film::direct(&name, &take, 20., Film { style: base.trim().into(), ..Film::default() }));
        let own = (self.state(), self.looks, self.camera, self.clean); self.fly = None; self.studio = Some(Studio { film, name, s: 0., play: false, sel: 0, how: 1, long: 1.5, takes, past: vec![], job: None, note: ("Space: play    Esc: everything that can be set".into(), 8.), own, good: vec![] }); self.load_good(); self.store()?; Ok(())
    }
    pub fn leave_studio(&mut self) -> Res<()> {
        let Some(s) = self.studio.take() else { return Ok(()) }; self.fly = None; self.unshow(); self.props.show(&[]); self.looks = s.own.1; self.screen.look = self.looks.style(); self.screen.steps = false; self.clean = s.own.3; self.frozen = false; let n: Vec<f64> = s.own.0.split(',').filter_map(|x| x.parse().ok()).collect(); if (n[0] as u32, n[1] as usize) != (self.id, self.body) { self.choose(n[0] as u32, n[1] as usize)?; } self.damage.repair(); self.go_on(&n)?; self.camera = s.own.2; self.crowd(); Ok(())
    }
    /// The picture settings changed while the editor is open: from the menu or with a key. At the beginning it is how the film starts, later a change at this second
    pub fn restyle(&mut self, to: Style) {
        let Some(s) = &mut self.studio else { return }; s.past.push(s.film.clone()); let f = &mut s.film; let at = s.s; if at < 0.05 { let mut base = Style::new(); base.read(&f.style); let t = base.towards(Style { twice: false, ..to }); for w in t.split(' ').filter(|w| !w.is_empty()) { let k = w.split('=').next().unwrap(); let mut l: Vec<&str> = f.style.split(' ').filter(|x| x.split('=').next() != Some(k)).collect(); l.push(w); f.style = l.join(" "); } return; }
        let old = f.changes.iter().position(|c| (c.at - at).abs() < 0.06).map(|i| f.changes.remove(i)); let from = f.look(at).0; let text = from.towards(Style { scale: from.scale, twice: false, ..to }); // one change at a time and place: the new one says all of it
        if !text.is_empty() { f.changes.push(match old { Some(c) => Change { text, ..c }, None => Change { at: (at * 100.).round() / 100., how: film::HOWS[s.how].2, long: s.long, text } }); } f.changes.sort_by(|a, b| a.at.total_cmp(&b.at));
    }
    /// Once a frame instead of driving
    pub fn edit(&mut self, dt: f64, asp: f64) -> Res<()> {
        let Some(s) = &mut self.studio else { return Ok(()) }; s.note.1 -= dt; let long = s.film.long(); if s.play { s.s += dt; if s.s >= long { s.s = 0.; } } s.s = clamp(s.s, 0., long); let (film, at, play) = (s.film.clone(), s.s, s.play); if play || s.film.shots.len() <= s.sel { s.sel = film.at(at).0; }
        let ended = s.job.as_mut().and_then(|j| j.child.try_wait().ok().flatten().map(|e| (e.success(), j.news.lock().map(|n| n.clone()).unwrap_or_default(), j.out.clone()))); if let Some((ok, news, out)) = ended { s.job = None; s.note = (if ok { format!("Ready: {}", out.display()) } else { format!("Not recorded: {news}") }, 20.); }
        let (look, sun) = film.look(at); let sun = sun.map(|x| (x * 50.).round() / 50.); let mine = self.looks.style(); let look = Style { scale: mine.scale, sync: mine.sync, lag: mine.lag, hdr: mine.hdr, twice: false, ..look }; self.screen.look = look; self.screen.sun = sun; self.frozen = !play; self.clean = true; let shape = film.size.0 as f64 / film.size.1 as f64; self.show(&film, at, shape)?; if let Some(v) = &mut self.view { if shape > asp && self.fly.is_none() { v.2 = 2. * ((v.2.to_radians() / 2.).tan() * shape / asp).atan().to_degrees(); } } /* the window shows just what the film will */ self.city.settle(self.view.map_or(self.car.pos, |v| v.0), 120.)?; self.looks.now = if look.rich { render::MODERN } else if look.film < 2 { 1 } else { 0 }; self.looks.all[self.looks.now] = look; Ok(())
    }
    pub fn film_do(&mut self, d: Do) -> Res<()> {
        match d { Do::Keep => { let n = self.keep_last(60.)?; self.note(format!("The last minute is kept: {n}    J: make a film of it")); return Ok(()); } Do::Open => { self.menu.open = false; return self.open_studio(); } Do::Leave => { self.menu.open = false; return self.leave_studio(); } _ => {} }
        let view = self.view; if self.studio.is_none() { return Ok(()); } let s = self.studio.as_mut().unwrap(); let before = s.film.clone(); let long = s.film.long(); let sel = s.sel.min(s.film.shots.len() - 1); s.sel = sel; let steps = |v: &mut Vec<f64>, by: f64, lo: f64, hi: f64| for x in v { *x = clamp(((*x + by) * 100.).round() / 100., lo, hi); };
        let (now, part) = s.film.at(s.s); let t = s.film.shots[now].time(part); let q = &mut s.film.shots[sel]; let ends = self.stage.takes.get(q.take.as_ref().unwrap_or(&s.film.take)).map_or((0., 1e9), |t| (t.begin(), t.end()));
        match d {
            Do::Play => { if s.s >= long - 0.01 { s.s = 0.; } s.play = !s.play; self.fly = None; } Do::Go(by) => { s.play = false; s.s = clamp(s.s + by as f64 / 60., 0., long - 1e-3); s.sel = s.film.at(s.s).0; }
            Do::Pick(by) => { s.sel = (sel as i32 + by).clamp(0, s.film.shots.len() as i32 - 1) as usize; s.s = s.film.begin(s.sel) + 1e-4; s.play = false; self.fly = None; }
            Do::Cam(i) => { q.dress(film::CAMS[i % film::CAMS.len()].0); self.fly = None; if q.cam.kind == Kind::Free && q.keys.is_empty() { if let Some((e, a, fov)) = view { let d = norm(sub(a, e)); q.keys.push(Key { t, at: e, yaw: d[0].atan2(d[2]), pitch: d[1].asin(), fov }); } } } Do::Pace(i) => q.speed = PACES[i % PACES.len()].1.into(),
            Do::From(by) => q.from = clamp(q.from + by as f64 * 0.1, ends.0, q.to - 0.3), Do::To(by) => q.to = clamp(q.to + by as f64 * 0.1, q.from + 0.3, ends.1), Do::Turn(by) => steps(&mut q.cam.angle, by as f64 * 10., -1080., 1080.), Do::Far(by) => steps(&mut q.cam.far, by as f64 * 0.4, 1.2, 80.), Do::High(by) => steps(&mut q.cam.high, by as f64 * 0.2, -0.6, 60.), Do::Fov(by) => steps(&mut q.cam.fov, by as f64 * 3., 0., 100.), Do::Shake(by) => q.cam.shake = clamp(((q.cam.shake + by as f64 * 0.1) * 10.).round() / 10., 0., 3.), Do::Follow => q.cam.follow = !q.cam.follow,
            Do::Cut => { let q = &s.film.shots[now]; if t > q.from + 0.2 && t < q.to - 0.2 { let mut b = q.clone(); b.from = t; b.dress(film::CAMS[(film::CAMS.iter().position(|c| c.0 == q.name).unwrap_or(0) + 1) % 15].0); b.keys.clear(); s.film.shots[now].to = t; s.film.shots.insert(now + 1, b); s.sel = now + 1; s.s = s.film.begin(now + 1) + 1e-4; } }
            Do::Drop => if s.film.shots.len() > 1 { s.film.shots.remove(sel); s.sel = sel.min(s.film.shots.len() - 1); s.s = s.film.begin(s.sel) + 1e-4; }, Do::Add => { let from = q.to.min(ends.1 - 0.5); let n = Shot::new(from, (from + 3.).min(ends.1), "side"); s.film.shots.insert(sel + 1, n); s.sel = sel + 1; s.s = s.film.begin(s.sel) + 1e-4; }
            Do::Hand => { s.play = false; self.fly = if self.fly.is_some() { None } else { view.map(|(e, a, fov)| { let d = norm(sub(a, e)); Fly { eye: e, yaw: d[0].atan2(d[2]), pitch: d[1].asin(), fov, speed: 8., go: false } }) }; }
            Do::Key => if let Some((e, a, fov)) = view { let q = &mut s.film.shots[now]; if q.cam.kind != Kind::Free { q.dress("free"); q.keys.clear(); } let d = norm(sub(a, e)); q.keys.retain(|k| (k.t - t).abs() > 0.05); q.keys.push(Key { t: (t * 1000.).round() / 1000., at: e, yaw: d[0].atan2(d[2]), pitch: d[1].asin(), fov }); q.keys.sort_by(|a, b| a.t.total_cmp(&b.t)); let n = q.keys.len(); s.note = (format!("Point {n} of the camera at {t:.1} s. Move on in time, fly on and press K again"), 6.); }, Do::NoKeys => { let k = q.keys.first().copied(); q.keys.clear(); q.keys.extend(k); }
            Do::Take(by) => if !s.takes.is_empty() { let i = s.takes.iter().position(|n| *n == s.film.take).unwrap_or(0) as i32; let n = s.takes[(i + by).rem_euclid(s.takes.len() as i32) as usize].clone(); let take = self.take(&n)?; let s = self.studio.as_mut().unwrap(); let secs = s.film.long().min(60.); s.film = Film::direct(&n, &take, secs, Film { changes: vec![], ..s.film.clone() }); (s.s, s.sel, s.play) = (0., 0, false); self.load_good(); }
            Do::Auto(i) => { let n = s.film.take.clone(); let take = self.take(&n)?; let s = self.studio.as_mut().unwrap(); s.film = Film::direct(&n, &take, LENGTHS[i % LENGTHS.len()], s.film.clone()); (s.s, s.sel, s.play) = (0., 0, false); }
            Do::Format(i) => s.film.size = FORMATS[i % FORMATS.len()].1, Do::Rate => s.film.fps = if s.film.fps == 60. { 30. } else if s.film.fps == 30. { 24. } else { 60. }, Do::Against(i) => s.film.against = [None, Some("look=original"), Some("look=console")][i % 3].map(String::from), Do::Split(i) => s.film.split = film::SPLITS[i % film::SPLITS.len()].0.into(), Do::Labels => s.film.labels = !s.film.labels, Do::Sound => s.film.sound = !s.film.sound, Do::Hud => s.film.hud = !s.film.hud,
            Do::How(i) => { s.how = i % 3; let at = s.s; if let Some(c) = s.film.changes.iter_mut().find(|c| (c.at - at).abs() < 0.06) { c.how = film::HOWS[s.how].2; } } Do::Slow(by) => { s.long = clamp(s.long + by as f64 * 0.5, 0.5, 30.); let (at, l) = (s.s, s.long); if let Some(c) = s.film.changes.iter_mut().find(|c| (c.at - at).abs() < 0.06) { c.long = l; } } Do::Forget => { let at = s.s; if let Some(i) = s.film.changes.iter().rposition(|c| c.at <= at + 0.06) { s.film.changes.remove(i); } }
            Do::Undo => { if let Some(f) = s.past.pop() { s.film = f; s.sel = s.sel.min(s.film.shots.len() - 1); } self.store()?; return Ok(()); } Do::New => { let n = (2..).map(|i| format!("{}-{i}", s.film.take)).find(|n| !data::films().join(format!("{n}.film")).exists()).unwrap(); s.note = (format!("A copy of the film: {n}"), 5.); s.name = n; }
            Do::File(by) => { let l = list(&data::films(), "film"); if l.is_empty() { return Ok(()); } let i = l.iter().position(|n| *n == s.name).unwrap_or(0) as i32; let n = l[(i + by).rem_euclid(l.len() as i32) as usize].clone(); let f = Film::read(&std::fs::read_to_string(data::films().join(format!("{n}.film"))).map_err(|e| e.to_string())?).map_err(|e| format!("{n}: {e}"))?; s.film = f; s.name = n; s.past.clear(); (s.s, s.sel, s.play) = (0., 0, false); self.load_good(); return Ok(()); }
            Do::Folder => { let _ = Command::new("explorer").arg(data::films()).spawn(); } Do::Stop => { s.job = None; s.note = ("Stopped".into(), 4.); }
            Do::Record => if s.job.is_none() { s.play = false; let film = self.store()?; let t = system::now(); let s = self.studio.as_mut().unwrap(); let out = data::films().join(format!("{}-{:02}{:02}{:02}.mp4", s.name, t.hour, t.minute, t.second)); let mut c = Command::new(std::env::current_exe().map_err(|e| e.to_string())?); let mut child = system::quiet(&mut c).arg("--film").arg(film).arg("--out").arg(&out).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
                let news = Arc::new(std::sync::Mutex::new("starting".to_string())); let pipes: [Option<Box<dyn Read + Send>>; 2] = [child.stdout.take().map(|p| Box::new(p) as _), child.stderr.take().map(|p| Box::new(p) as _)]; for p in pipes.into_iter().flatten() { let n = news.clone(); std::thread::spawn(move || for l in std::io::BufReader::new(p).lines().map_while(Result::ok) { if !l.trim().is_empty() { if let Ok(mut n) = n.lock() { *n = l; } } }); } s.job = Some(Job { child, news, out }); },
            Do::Keep | Do::Open | Do::Leave => {}
        }
        if let Some(s) = &mut self.studio { if s.film != before { let long = s.film.long(); s.s = s.s.min(long - 1e-3); s.past.push(before); if s.past.len() > 100 { s.past.remove(0); } self.stage.post = None; self.store()?; } } Ok(())
    }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn blends_as_an_exposure_and_never_over_a_cut() {
        assert_eq!(exposure(&[(&[0, 128, 255], 1), (&[0, 128, 255], 2)]), [0, 128, 255]); assert_eq!(exposure(&[(&[0], 1), (&[255], 1)]), [188]); // half the light, not half the number
        let run = |n: usize, v: &[(u8, usize)]| { let mut b = Blend::new(n); let mut o: Vec<u8> = v.iter().filter_map(|&(p, s)| b.put(vec![p], s)).map(|p| p[0]).collect(); o.extend(b.end().map(|p| p[0])); o };
        assert_eq!(run(1, &[(7, 0), (9, 0), (11, 0)]), [7, 9, 11]); assert_eq!(run(2, &[(50, 0); 6]), [50; 3]); assert_eq!(run(2, &[(50, 0); 5]), [50; 3]); assert_eq!(run(4, &[(50, 0); 16]), [50; 4]);
        assert_eq!(run(2, &[(0, 0), (0, 0), (0, 0), (255, 1), (255, 1), (255, 1)]), [0, 0, 255]); assert_eq!(run(2, &[(0, 0), (255, 0), (0, 0), (255, 0)]), [exposure(&[(&[0], 2), (&[255], 1)])[0], 188]);
    }
}
