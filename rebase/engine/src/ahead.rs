//! What the start reads and works out without the graphics card. It begins before the film of Ubisoft, so that only the rest is left for the loading screen.
use super::*; use dsf::map::Map; use std::thread::{spawn, JoinHandle};
use std::cell::{Cell, RefCell};
type Later<T> = JoinHandle<Res<T>>;
/// The parts of the loading, in their order
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Step { Read, Textures, Shapes, Ground, Car, Photos, Traffic, People, Ready }
/// What is said about each, and how many seconds it took here: with the shaders kept from the last start, and without them
const STEPS: [(&str, [f64; 2]); 9] = [("Reading the cars, the sky and the map", [0.5, 0.6]), ("Building the city", [0.15, 0.2]), ("Building the city", [0.2, 1.9]), ("Reading the ground", [0.05, 0.25]), ("Getting the car ready", [0.2, 0.9]), ("Taking pictures of the cars, only this once", [0., 0.]), ("Letting the traffic out", [0.55, 0.55]), ("Letting the traffic out", [0.06, 0.1]), ("Letting the traffic out", [0.25, 0.5])];
const PHOTOS: f64 = 6.;
impl Step { pub fn text(self) -> &'static str { STEPS[self as usize].0 } }
/// How much of the loading is done: the work that is finished, each part worth the time it took at the last start of this kind. What cannot be counted fills up slowly with the time and never claims its end
pub struct Way { long: [f64; 9], /* were the shaders kept */ cold: bool, now: Cell<usize>, since: Cell<Instant>, took: RefCell<[f64; 9]>, most: Cell<f64> }
impl Way {
    pub fn new(cold: bool, photos: bool) -> Way { Way::of(&dsf::data::own("loading.txt").and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default(), cold, photos) }
    /// kept: two lines, the seconds of every part after "warm" and "cold"
    fn of(kept: &str, cold: bool, photos: bool) -> Way {
        let mut long = STEPS.map(|s| s.1[cold as usize]); if let Some(v) = line(kept, cold) { for (i, (l, v)) in long.iter_mut().zip(v).enumerate() { if i != Step::Photos as usize { *l = v; } } } if photos { long[Step::Photos as usize] = PHOTOS; }
        Way { long, cold, now: Cell::new(0), since: Cell::new(Instant::now()), took: Default::default(), most: Cell::new(0.) }
    }
    /// part: how much of this step is done, 0-1, as counted. Returns what all of it is, 0-1, never less than before; and for a step that cannot be counted (None) where it will end and how long it takes
    pub fn at(&self, step: Step, part: Option<f64>) -> (f64, f64, f64) {
        let i = step as usize; if i > self.now.get() { let t = Instant::now(); self.took.borrow_mut()[self.now.get()] += (t - self.since.get()).as_secs_f64(); self.now.set(i); self.since.set(t); }
        let all: f64 = self.long.iter().sum(); let before: f64 = self.long[..i].iter().sum(); let to = |p: f64| ((before + self.long[i] * p.clamp(0., 1.)) / all).clamp(0., 1.); let now = to(part.unwrap_or(0.)).max(self.most.get()); self.most.set(now); (now, if part.is_none() { to(0.95).max(now) } else { now }, self.long[i])
    }
    /// For the next start
    pub fn keep(&self) {
        self.took.borrow_mut()[self.now.get()] += self.since.get().elapsed().as_secs_f64(); let Some(f) = dsf::data::own("loading.txt") else { return }; let old = std::fs::read_to_string(&f).unwrap_or_default(); let _ = std::fs::write(f, self.text(&old));
    }
    fn text(&self, old: &str) -> String { [false, true].into_iter().filter_map(|c| { let v = if c == self.cold { *self.took.borrow() } else { line(old, c)? }; Some(format!("{}{}\n", NAMES[c as usize], v.map(|x| format!(" {x:.3}")).concat())) }).collect() }
}
const NAMES: [&str; 2] = ["warm", "cold"];
/// A line that is damaged counts as none
fn line(t: &str, cold: bool) -> Option<[f64; 9]> { let v: Vec<f64> = t.lines().find_map(|l| l.strip_prefix(NAMES[cold as usize]))?.split_whitespace().map(|x| x.parse().ok().filter(|x: &f64| (0. ..600.).contains(x))).collect::<Option<_>>()?; let v: [f64; 9] = v.try_into().ok()?; (v.iter().sum::<f64>() > 0.05).then_some(v) }
/// How many of the files that `Ahead` reads are there, and how many of the shaders
static READ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn read<T>(r: Res<T>) -> Res<T> { READ.fetch_add(1, std::sync::atomic::Ordering::Relaxed); r }
pub fn counted() -> f64 { (READ.load(std::sync::atomic::Ordering::Relaxed) as f64 / 6.).min(1.) }
pub fn translated() -> f64 { let (n, all) = render::warmed(); if all > 0 { n as f64 / all as f64 } else { 0. } }
/// The streets: roads, every kind of car in the traffic, the people, Tanner
pub struct Streets { pub roads: Later<Roads>, pub cars: Vec<(u32, Later<Car>)>, pub figures: Later<Vec<Figure>>, pub tanner: Later<Figure> }
pub struct Ahead { pub garage: Later<Arc<Garage>>, pub media: Later<Media>, pub map: Later<(Arc<Map>, Later<World>, Later<Vec<bool>>)>, pub page: Later<dsf::scenes::Page>, pub shaders: Later<()> }
impl Ahead {
    pub fn new(game: &Path) -> Ahead {
        let own = || game.to_path_buf(); let (a, b, c, d) = (own(), own(), own(), own());
        Ahead { shaders: spawn(|| { let t = Instant::now(); render::warm(); dsf::log::note(&format!("the shaders are ready after {:.1} s", t.elapsed().as_secs_f64())); Ok(()) }), garage: spawn(move || read(data::garage(&a).map(Arc::new))), media: spawn(move || read(Media::load(&b))), page: spawn(move || read(dsf::scenes::Page::read(&d, "SinglePlayer", "Master", "Master"))),
            map: spawn(move || { let map = Arc::new(read(data::map(&c))?); let (m, n) = (map.clone(), map.clone()); Ok((map, spawn(move || read(m.collision(|_| true).map(World::new))), spawn(move || read(n.sea())))) }) }
    }
}
impl Streets {
    pub fn new(game: &Path, garage: &Arc<Garage>) -> Streets {
        let own = || game.to_path_buf(); let (a, b, c) = (own(), own(), own());
        Streets { roads: spawn(move || Roads::read(&a)), figures: spawn(move || people::figures(&b, 40)), tanner: spawn(move || people::tanner(&c)), cars: traffic::MODELS.into_iter().chain(traffic::COPS).chain(traffic::HEAVY).map(|id| { let g = garage.clone(); (id, spawn(move || g.load(id, 0).map(Car::ahead))) }).collect() }
    }
}
/// The result of a thread; tell is asked again and again until it is there, so that the loading screen goes on moving
pub fn wait<T>(h: Later<T>, tell: &dyn Fn()) -> Res<T> { while !h.is_finished() { tell(); std::thread::sleep(std::time::Duration::from_millis(2)); } h.join().map_err(|_| "a part of the game could not be read".to_string())? }
#[cfg(test)] mod tests {
    use super::*;
    const ALL: [Step; 9] = [Step::Read, Step::Textures, Step::Shapes, Step::Ground, Step::Car, Step::Photos, Step::Traffic, Step::People, Step::Ready];
    /// The bar only ever rises, whatever the parts say, begins empty and is nearly full when the last one begins
    #[test] fn the_bar_only_rises() {
        for (cold, photos) in [(false, false), (true, false), (true, true)] {
            let w = Way::of("", cold, photos); let mut last = 0.; assert_eq!(w.at(Step::Read, Some(0.)).0, 0.);
            for s in ALL { for p in [0., 0.3, 0.2, 1., 7.] { let (now, to, _) = w.at(s, Some(p)); assert!(now >= last && to == now && now <= 1., "{s:?}"); last = now; } let (now, to, long) = w.at(s, None); assert!(now >= last && to >= now && to <= 1. && long >= 0.); }
            assert!(Way::of("", cold, photos).at(Step::Ready, None).0 > 0.85); // the last step is 0.25 of 1.86 s
        }
    }
    /// Half of the time of the last start is half of the bar, and the other kind of start keeps its own
    #[test] fn worth_what_it_took() {
        let kept = "warm 1 1 0 0 0 0 2 0 0\ncold 9 1 0 0 0 0 0 0 0\n"; let w = Way::of(kept, false, false); assert_eq!(w.at(Step::Traffic, Some(0.)).0, 0.5); assert_eq!(w.at(Step::Traffic, Some(0.5)).0, 0.75); assert_eq!(Way::of(kept, true, false).at(Step::Textures, Some(0.)).0, 0.9);
        let t = w.text(kept); assert!(t.starts_with("warm ") && t.contains("cold 9.000 1.000 0.000")); assert!(line(&t, true).is_some());
        for bad in ["", "warm", "warm 1 2", "warm 0 0 0 0 0 0 0 0 0", "warm x 1 0 0 0 0 2 0 0", "warm 1 1 0 0 0 0 NaN 0 0", "warm 1 1 0 0 0 0 1e9 0 0"] { assert!(line(bad, false).is_none(), "{bad}"); assert_eq!(Way::of(bad, false, false).long, STEPS.map(|s| s.1[0])); }
    }
}
