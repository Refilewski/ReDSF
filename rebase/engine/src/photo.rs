//! Photo mode: time stands still, the camera flies or goes round the car, and the picture is kept as PNG without instruments, also larger than the window. What is changed here is gone afterwards. The camera itself is `Fly`; how blurred things are is ours, not measured on a lens
use super::*;

/// What the menu and the keys do. Numbers are places on a slider
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Do { Open, Leave, Take, Round, Tilt(usize), Angle(usize), Sharp(usize), Far(usize), Soft(usize), Hour(usize), Size(usize), Folder }
pub const TILTS: usize = 37; pub const ANGLES: usize = 23; pub const FARS: usize = 41; pub const SOFTS: usize = 11; pub const HOURS: usize = 41; pub const SHARPS: [&str; 3] = ["The car", "Middle of the picture", "By hand"]; pub const SIZES: [&str; 3] = ["As the window", "2x", "3x"];
const TILT: f64 = 90.; const LARGEST: i32 = 7680;
pub fn tilt(i: usize) -> f64 { i as f64 * 5. - TILT } pub fn angle(i: usize) -> f64 { 10. + i as f64 * 5. } /* from 1 to 200 m */ pub fn far(i: usize) -> f64 { 200f64.powf(i as f64 / (FARS - 1) as f64) }
/// The place on a slider that is closest to a value
pub fn place(n: usize, v: f64, of: fn(usize) -> f64) -> usize { (0..n).min_by(|a, b| (of(*a) - v).abs().total_cmp(&(of(*b) - v).abs())).unwrap_or(0) }

/// round: the camera goes round the car: angle, height (both in radians), distance; tilt in degrees; sharp: one of SHARPS, at `far` metres by hand; soft: 0-10; sun: hour of the day, as in sky.rs; size: one of SIZES
pub struct Photo { pub round: Option<[f64; 3]>, pub tilt: f64, pub sharp: usize, pub far: f64, pub soft: usize, pub sun: Option<f64>, pub size: usize, pub help: bool, /* the picture is being made: nothing on it */ pub bare: bool, sort: usize, own: (Looks, f64, f64), news: Arc<std::sync::Mutex<Option<String>>>, jobs: Vec<std::thread::JoinHandle<()>> }
impl Drop for Photo { fn drop(&mut self) { for j in self.jobs.drain(..) { let _ = j.join(); } } } // no picture is lost
/// Twice or three times the window, but no side above LARGEST and never smaller than the window
fn size(w: i32, h: i32, i: usize) -> (i32, i32) { let k = (i as f64 + 1.).min(LARGEST as f64 / w.max(h).max(1) as f64).max(1.); ((w as f64 * k).round() as i32, (h as f64 * k).round() as i32) }
/// Where the camera is on its way round
fn way([a, h, _]: [f64; 3]) -> V3 { [a.sin() * h.cos(), h.sin(), a.cos() * h.cos()] }
fn looks(f: &mut Fly, at: V3) { let d = norm(sub(at, f.eye)); (f.yaw, f.pitch) = (d[0].atan2(d[2]), clamp(d[1], -1., 1.).asin()); }

impl Game {
    fn middle(&self) -> V3 { add(self.car.pos, [0., 1., 0.], 0.25 * (self.car.hi[1] - self.car.lo[1])) }
    /// Puts the camera on its way round the car. Walls and the ground stop it
    fn round(&mut self) { let Some(r) = self.photo.as_ref().and_then(|p| p.round) else { return }; let mid = self.middle(); let eye = self.clear(mid, way(r), r[2]); if let Some(f) = &mut self.fly { f.eye = eye; looks(f, mid); } }
    /// turn: right and down in radians; go: ahead, right, up, times seconds; zoom: 1 is as it was; tilt in degrees
    pub fn aim(&mut self, turn: [f64; 2], go: [f64; 3], zoom: f64, tilt: f64) {
        let (Some(p), Some(f)) = (&mut self.photo, &mut self.fly) else { return }; p.tilt = clamp(p.tilt + tilt, -TILT, TILT);
        if let Some(r) = &mut p.round { *r = [(r[0] - turn[0] + go[1] * 0.12) % (2. * PI), clamp(r[1] + turn[1] + go[2] * 0.08, -0.2, 1.45), clamp(r[2] * (-go[0] * 0.12).exp() * zoom, 1.2, 60.)]; self.round(); }
        else { f.fov = clamp(f.fov * zoom, 5., 110.); f.turn(turn[0], turn[1]); f.go(go[0], go[1], go[2], 1.); }
    }
    /// What this mode changes in the picture on top of the settings
    pub fn overlay(&mut self) {
        let Some(p) = &mut self.photo else { return }; let s = &mut self.screen; s.look.focus = p.soft > 0; s.wide = p.soft as f32 * 0.0025; s.roll = p.tilt * RAD; s.sun = p.sun.filter(|_| s.look.rich); if let Some(x) = s.sun { s.look.hour = dsf::sky::nearest(x); }
        let sort = s.look.sort(); if sort != p.sort { p.sort = sort; (self.model.snow, self.model.drops) = (if s.look.snow { 0.5 } else { 0. }, if s.look.wet() { 1. } else { 0. }); } // time stands still, so nothing could gather on the car
    }
    /// How far away the picture is sharp; below 0: whatever is in its middle
    pub fn focus(&self, eye: V3, dir: V3) -> Option<f64> { self.photo.as_ref().map(|p| match p.sharp { 0 => dot(sub(self.middle(), eye), dir).max(0.3), 1 => -1., _ => p.far }) }
    pub fn photo_do(&mut self, d: Do) -> Res<()> {
        if d == Do::Open {
            if self.photo.is_some() || self.studio.is_some() || self.vr { return Ok(()); } self.menu.open = false; self.around = None; if self.fly.is_none() { self.fly(); } if let Some(f) = &mut self.fly { f.go = false; f.speed = 4.; } self.toast.1 = 0.;
            self.photo = Some(Photo { round: None, tilt: 0., sharp: 0, far: 5., soft: 0, sun: None, size: 0, help: true, bare: false, sort: self.screen.look.sort(), own: (self.looks, self.model.snow, self.model.drops), news: Default::default(), jobs: vec![] }); self.screen.wind = Some(self.screen.f.time); self.overlay(); return Ok(());
        }
        if d == Do::Leave { let Some(p) = self.photo.take() else { return Ok(()) }; (self.looks, self.model.snow, self.model.drops) = p.own; drop(p); let s = &mut self.screen; (s.wind, s.sun, s.wide, s.roll) = (None, None, 0., 0.); s.look = self.looks.style(); self.menu.open = false; self.fly = None; self.screen.cut(); return Ok(()); }
        if d == Do::Take { return self.shoot(); } let mid = self.middle(); let Some(p) = &mut self.photo else { return Ok(()) };
        match d {
            Do::Round => { p.round = match (p.round, &self.fly) { (None, Some(f)) => { let v = sub(f.eye, mid); let l = len(v).max(0.1); Some([v[0].atan2(v[2]), clamp((v[1] / l).asin(), -0.2, 1.45), clamp(l, 1.2, 60.)]) } _ => None }; self.round(); }
            Do::Tilt(i) => p.tilt = tilt(i), Do::Angle(i) => if let Some(f) = &mut self.fly { f.fov = angle(i); }, Do::Sharp(i) => p.sharp = i, Do::Far(i) => (p.sharp, p.far) = (2, far(i)), Do::Soft(i) => p.soft = i, Do::Hour(i) => p.sun = Some(i as f64 / 10.), Do::Size(i) => p.size = i,
            Do::Folder => { let to = data::photos(); let _ = std::fs::create_dir_all(&to); dsf::system::browse(to); } Do::Open | Do::Leave | Do::Take => {}
        }
        self.screen.look = self.looks.style(); self.overlay(); Ok(())
    }
    /// The picture without instruments, in the size that was chosen. The light gathers for 40 pictures, as in --shot
    pub fn still(&mut self) -> Res<png::Image> {
        let (w, h) = self.screen.desk(); let Some(p) = &mut self.photo else { return Err("no photo mode".into()) }; p.bare = true; let to = size(w, h, p.size); let was = self.screen.look; let larger = to != (w, h);
        self.screen.look = render::Style { twice: false, scale: if larger { 1. } else { was.scale.max(1.) }, ..was };
        let got = (|| { self.screen.resize(to.0, to.1)?; let eye = self.fly.as_ref().map_or(self.car.pos, |f| f.eye); self.city.settle(eye, 1e9)?; self.screen.settle(); for _ in 0..40 { dsf::log::beat(); self.draw(0., [0.5; 2])?; gpu().end(None)?; if larger { std::thread::sleep(std::time::Duration::from_millis(4)); } } self.screen.fine = true; self.draw(0., [0.5; 2])?; let i = self.screen.picture(false); gpu().end(None)?; i })();
        if let Some(p) = &mut self.photo { p.bare = false; } self.screen.fine = false; self.screen.look = was; self.screen.resize(w, h)?; got
    }
    fn shoot(&mut self) -> Res<()> {
        let img = match self.still() { Ok(i) => i, Err(e) => { dsf::log!("photo: {e}"); self.toast = (format!("No picture: {e}"), 8.); return Ok(()); } };
        let dir = data::photos(); std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?; let t = system::now(); let name = format!("ReDSF {:04}-{:02}-{:02} {:02}-{:02}-{:02}", t.year, t.month, t.day, t.hour, t.minute, t.second); let to = (1..).map(|i| dir.join(if i == 1 { format!("{name}.png") } else { format!("{name} ({i}).png") })).find(|f| !f.exists()).unwrap();
        self.toast = (format!("Keeping {}x{}...", img.w, img.h), 60.); if let Some(p) = &mut self.photo { p.jobs.retain(|j| !j.is_finished()); let news = p.news.clone(); std::fs::write(&to, []).map_err(|e| format!("{}: {e}", to.display()))?; // the name is taken
            p.jobs.push(std::thread::spawn(move || { let say = match dsf::pad::keep(&to, &img) { Ok(()) => format!("Kept: {}", to.display()), Err(e) => format!("Not kept: {e}") }; dsf::log::note(&say); if let Ok(mut n) = news.lock() { *n = Some(say); } })); } Ok(())
    }
    /// Once a picture: has a file been written
    pub fn news(&mut self) { if let Some(t) = self.photo.as_ref().and_then(|p| p.news.lock().ok()?.take()) { self.toast = (t, 5.); } }
    pub fn photo_key(&mut self, k: u16) -> Act {
        match k { key::ENTER | key::ENTER2 | PAD => Act::Photo(Do::Take), key::SPACE | 0x403 => Act::Photo(Do::Round), 0x401 | key::ESC => Act::Photo(Do::Leave), key::TAB => { self.menu.show(Page::Photo); Act::None } key::H => { if let Some(p) = &mut self.photo { p.help = !p.help; } Act::None } _ if self.controls.is(Action::View, k) => Act::Photo(Do::Leave), _ => Act::None }
    }
    /// The line at the bottom
    pub fn photo_help(&self) -> String {
        let Some(p) = &self.photo else { return String::new() }; let round = p.round.is_some();
        if self.controls.pad.is_some() { let b = |i: u16| controls::icon(PAD + i, self.controls.pad.unwrap()); return format!("{}: take    {}: {}    sticks: camera    cross: tilt, {}    {}: menu    {}: back to the car", b(0), b(3), if round { "fly" } else { "round the car" }, if round { "distance" } else { "angle" }, b(6), b(1)); }
        format!("Enter or click: take    Space: {}    W A S D, C, Ctrl, mouse: camera    wheel: {}    Z, X: tilt    H: hide this    Tab: settings    {}: back to the car", if round { "fly" } else { "round the car" }, if round { "distance" } else { "angle" }, if system::fingers() { self.controls.name(Action::View) } else { "Esc".into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sizes() { assert_eq!((size(1920, 1080, 0), size(1920, 1080, 1), size(2560, 1440, 2)), ((1920, 1080), (3840, 2160), (7680, 4320))); assert_eq!(size(3840, 2160, 2), (7680, 4320)); assert_eq!(size(9000, 1000, 2), (9000, 1000)); }
    #[test] fn sliders() { assert_eq!((tilt(18), angle(0), angle(ANGLES - 1), far(0)), (0., 10., 120., 1.)); assert!((far(FARS - 1) - 200.).abs() < 1e-9); for i in 0..FARS { assert_eq!(place(FARS, far(i), far), i); } for i in 0..TILTS { assert_eq!(place(TILTS, tilt(i), tilt), i); } }
    /// Round the car and looking at it: the same place comes back
    #[test] fn round_and_back() { let r = [2.1, 0.4, 6.]; let mid = [10., 3., -4.]; let mut f = Fly { eye: add(mid, way(r), r[2]), yaw: 0., pitch: 0., fov: 50., speed: 1., go: false }; looks(&mut f, mid); assert!(len(sub(add(f.eye, f.dir(), r[2]), mid)) < 1e-9); }
}
