//! Small pictures of all cars for the menu. The game has its own cards for 146 of the 150 (`gui.sp`), with a grey background and the maker's sign; these are cut out, all of them, and taken by the engine itself: each car in the open air above the city, in the sun, in the paint of its card (`cars::first_paint`).
//! Made once, on the loading screen of the first start (`pictures`), and kept in one file next to the program. When that did not come to its end, the menu lets another copy of the program make them (`ReDSF.exe --icons`). Made from the game's files, so never in the repository.
use crate::{ahead::Step, Game}; use dsf::{data::Name, gpu::*, math::*, pack::Res, png, render::Style};
use std::{path::{Path, PathBuf}, sync::{Arc, atomic::Ordering::Relaxed, mpsc::sync_channel}};

pub const W: usize = 256; pub const H: usize = 144; pub const ROW: usize = 10; const LARGE: (i32, i32) = (1280, 720);
/// So many cars are read at once, each on a thread of its own, and no more than twice as many wait in the memory: reading was more than half of the time
const READERS: usize = 4;
/// The number of cars is in the name: another list of cars, other pictures. Until 2026-12-28 it was `car-icons`, with every car in its paint 0, mostly black and grey
pub fn file(cars: &[Name]) -> Option<PathBuf> { dsf::data::own(&format!("car-colours-{}.png", cars.len())) }
/// Were they made already, for any number of cars
pub fn taken() -> bool { dsf::data::own("x").and_then(|f| std::fs::read_dir(f.parent()?).ok()).is_none_or(|d| d.flatten().any(|f| f.file_name().to_string_lossy().starts_with("car-colours-"))) }
/// Where in the file the picture of a car is, as parts of the whole
pub fn part(i: usize, n: usize) -> [f64; 4] { let rows = n.div_ceil(ROW) as f64; [(i % ROW) as f64 / ROW as f64, (i / ROW) as f64 / rows, 1. / ROW as f64, 1. / rows] }

impl Game {
    /// Before the first screen: makes the pictures when there are none. An empty file: none are wanted (the tests). A half file: the last try was cut off, so the menu does it in a program of its own, and a card that cannot do it does not stop every start.
    /// Afterwards the car is the one from before; the place and the look are up to the caller
    pub fn pictures(&mut self, tell: &dyn Fn(Step, Option<f64>)) -> Res<()> {
        let Some(to) = file(&self.cars) else { return Ok(()) }; let half = to.with_extension("part"); if to.exists() || half.exists() || dsf::safe::on() || std::fs::write(&half, b"").is_err() { return Ok(()); }
        let (id, body, paint, look, from) = (self.id, self.body, self.model.paint, self.screen.look, std::time::Instant::now()); let later = dsf::carmodel::LATER.swap(false, Relaxed);
        let made = self.icons(&to, &|part| tell(Step::Photos, Some(part))); dsf::carmodel::LATER.store(later, Relaxed); (self.view, self.clean, self.screen.look) = (None, false, look);
        if gone() { return made; } // the card does not come back, and every later step would fail with a message that leads astray
        dsf::log::note(&match made { Ok(()) => format!("pictures of {} cars in {:.1} s", self.cars.len(), from.elapsed().as_secs_f64()), Err(e) => format!("the pictures of the cars: {e}") }); self.choose(id, body)?; self.model.paint = paint; Ok(())
    }
    /// tell: hears how much is done, 0-1
    pub fn icons(&mut self, to: &Path, tell: &dyn Fn(f64)) -> Res<()> {
        let n = self.cars.len(); let mut all = png::Image { w: ROW * W, h: n.div_ceil(ROW) * H, px: vec![0; ROW * W * n.div_ceil(ROW) * H * 4] };
        let card = if cfg!(metal) { None } else { dsf::drivers::card().map(|c| dsf::drivers::Card { rays: gpu().ray, ..c.clone() }) }; let quality = dsf::drivers::photos(card.as_ref(), crate::system::fingers(), dsf::safe::on());
        self.screen.look = Style { scale: 1., auto: false, edges: 0, large: false, clouds: false, shafts: false, blur: false, flare: false, frame: false, ..Style::new().with_quality(quality) }; self.screen.resize(LARGE.0, LARGE.1)?; self.clean = true;
        let turn = 0.25f64.atan2(-0.6) + 0.45; let at = self.places[1].at; // the camera has the sun behind its shoulder
        let ids: Arc<Vec<u32>> = Arc::new(self.cars.iter().map(|c| c.id).collect()); let read: Vec<_> = (0..READERS).map(|k| { let (send, back) = sync_channel(1); let (ids, garage) = (ids.clone(), self.garage.clone()); std::thread::spawn(move || for &id in ids.iter().skip(k).step_by(READERS) { if send.send(garage.load(id, 0).map(dsf::cars::Car::ahead)).is_err() { return; } }); back }).collect();
        for i in 0..n {
            { tell(i as f64 / n as f64); } let id = ids[i]; let Ok(Ok(c)) = read[i % READERS].recv() else { continue }; self.put(at, (turn - 0.62) * 180. / std::f64::consts::PI)?; if self.change(id, 0, &c, None).is_err() { continue; } self.model.paint = dsf::cars::first_paint(id, self.model.paints.len()); self.car.pos[1] += 300.; self.restart(); self.screen.anew();
            let (lo, hi) = (self.car.lo, self.car.hi); let long = (hi[2] - lo[2]).max(3.); let mid = add(self.car.pos, [0., 1., 0.], (lo[1] + hi[1]) / 2.); self.view = Some((add(mid, [turn.sin(), 0.24, turn.cos()], long * 3.4), mid, 20.));
            for _ in 0..6 { self.draw(0., [0.5; 2])?; gpu().end(None)?; } self.draw(0., [0.5; 2])?; let img = self.screen.picture(false)?;
            let depth = self.screen.pieces().into_iter().find(|p| p.0 == "depth").ok_or("no depth")?.2.read()?; gpu().end(None)?; let far = (dsf::render::NEAR / (long * 6.)) as f32; let near = |x: usize, y: usize| { let o = (y * img.w + x) * 4; f32::from_le_bytes(depth[o..o + 4].try_into().unwrap()) > far };
            shrink(&img, near, &mut all, (i % ROW * W, i / ROW * H));
        }
        let half = to.with_extension("part"); std::fs::write(&half, png::write(&all)).and_then(|_| std::fs::rename(&half, to)).map_err(|e| format!("{}: {e}", to.display()))
    }
}
/// The part of the picture the car covers, as large as fits into its place, a little brighter, because the menu is dark
fn shrink(img: &png::Image, car: impl Fn(usize, usize) -> bool, to: &mut png::Image, at: (usize, usize)) {
    let mut b = [img.w, img.h, 0, 0]; for y in 0..img.h { for x in 0..img.w { if car(x, y) { b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)]; } } } if b[2] <= b[0] { return; }
    let (w, h) = ((b[2] - b[0]) as f64, (b[3] - b[1]) as f64); let k = (w / (W - 8) as f64).max(h / (H - 8) as f64); let (x0, y0) = ((b[0] + b[2]) as f64 / 2. - W as f64 / 2. * k, (b[1] + b[3]) as f64 / 2. - H as f64 / 2. * k);
    for y in 0..H { for x in 0..W {
        let (mut c, mut on, mut all) = ([0f64; 3], 0., 0.); let run = |a: f64| (a.floor() as i64, ((a + k).ceil() as i64).max(a.floor() as i64 + 1)); let ((i0, i1), (j0, j1)) = (run(x0 + x as f64 * k), run(y0 + y as f64 * k));
        for j in j0..j1 { for i in i0..i1 { all += 1.; if i < 0 || j < 0 || i >= img.w as i64 || j >= img.h as i64 || !car(i as usize, j as usize) { continue; } on += 1.; let o = (j as usize * img.w + i as usize) * 4; for q in 0..3 { c[q] += img.px[o + q] as f64; } } }
        if on > 0. { let o = ((at.1 + y) * to.w + at.0 + x) * 4; for q in 0..3 { to.px[o + q] = ((c[q] / on / 255.).powf(0.72) * 255.) as u8; } to.px[o + 3] = (255. * on / all) as u8; }
    } }
}
