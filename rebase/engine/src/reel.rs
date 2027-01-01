//! The game's Bink films that lie over its cutscenes (cutscene.rs, `movie`): pictures and sound come out of the player's own files each time, through ffmpeg, and nothing of them is kept.
//! Checked on the files (2026-12-29): the colours are already multiplied by how much of the picture is there. Which sound track holds the voices stands in the game's gameconfig.txt.
use super::*; use dsf::scenes::title::Legal;
use dsf::{cutscene::Movie, hud::{put, Push}, wwise::RATE};
use std::{io::Read, path::PathBuf, process::{Child, Stdio}, sync::mpsc::{sync_channel, Receiver, TryRecvError}};

/// What the beginning of the file says. tracks: number of each and whether it has two sides
struct Head { size: (usize, usize), fps: f64, frames: usize, tracks: Vec<(u32, bool)> }
impl Head {
    fn read(b: &[u8]) -> Option<Head> {
        let w = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?)); if b.get(..3)? != b"BIK" { return None; } let n = w(40)? as usize; if n > 64 { return None; }
        let h = Head { size: (w(20)? as usize, w(24)? as usize), fps: w(28)? as f64 / w(32)? as f64, frames: w(8)? as usize, tracks: (0..n).map(|i| Some((w(44 + 8 * n + 4 * i)?, w(44 + 4 * n + 4 * i)? >> 29 & 1 == 1))).collect::<Option<_>>()? };
        (h.size.0 > 0 && h.size.1 > 0 && h.size.0 * h.size.1 <= 1 << 24 && h.fps.is_finite() && h.fps > 1.).then_some(h)
    }
}
/// The track with the voices of a language, by the game's own list. A language without voices gets those of the game's default
fn voice(config: &str, language: &str) -> u32 {
    let of = |code: &str| config.lines().filter_map(|l| l.trim().strip_prefix("VIDEOVOCALID=")?.split_once(':')).find(|l| l.0 == code).and_then(|l| l.1.trim().parse().ok()); let code: String = match language { "Spanish" => "SPA".into(), l => l.chars().take(3).collect::<String>().to_uppercase() };
    of(&code).or_else(|| of(config.lines().find_map(|l| l.trim().strip_prefix("DEFAULTAUDIO="))?.trim())).unwrap_or(0)
}
/// How loud the game plays the track of music and noises, and that of the voices (0x8501E0)
const LOUD: [f64; 2] = [0.708, 0.891]; const NOISES: u32 = 1;

/// A picture of a film, already where the card can take it: its number, its pixels, how much of its edges is there (`rims`)
struct Still { n: usize, px: gpu::Buffer, rims: [f32; 4] }
struct Tape { child: Child, from: Receiver<Still>, next: usize, end: bool }
impl Drop for Tape { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }
pub struct Reel { /* the second of a film that plays by itself */ t: f64, name: String, file: PathBuf, /* a sharper copy of its pictures (sharp.rs) */ sharp: Option<PathBuf>, head: Head, tape: Option<Tape>, now: Option<Still>, sent: Option<usize>, tex: Option<Image>, white: Option<Image>, sound: Option<Vec<i16>>, cursor: Option<usize> }
impl Reel {
    fn open(game: &Path, name: &str) -> Res<Reel> {
        let file = data::film_of(game, name)?;
        let mut b = vec![]; File::open(&file).and_then(|f| f.take(1024).read_to_end(&mut b)).map_err(|e| format!("{}: {e}", file.display()))?; let head = Head::read(&b).ok_or_else(|| format!("{name}: not a Bink film"))?; Ok(Reel { t: 0., name: name.into(), file, sharp: dsf::sharp::film(name), head, tape: None, now: None, sent: None, tex: None, white: None, sound: None, cursor: None })
    }
    /// How large its pictures are now
    fn size(&self) -> (usize, usize) { if self.sharp.is_some() { dsf::sharp::SIZE } else { self.head.size } }
    fn start(&mut self, n: usize) -> Res<()> {
        self.tape = None; let mut c = studio::ffmpeg(); if n > 0 { c.args(["-ss", &format!("{:.6}", (n as f64 - 0.25) / self.head.fps)]); } let shape = self.size(); let size = shape.0 * shape.1 * 4;
        let mut child = c.arg("-i").arg(self.sharp.as_ref().unwrap_or(&self.file)).args(["-map", "0:v", "-fps_mode", "passthrough", "-f", "rawvideo", "-pix_fmt", "rgba", "-"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(studio::trouble)?; let mut out = child.stdout.take().unwrap(); let (to, from) = sync_channel(4);
        std::thread::spawn(move || { let mut i = n; let mut px = vec![0; size]; loop { if out.read_exact(&mut px).is_err() { break; } let Ok(b) = gpu::Buffer::host(size as u64) else { break }; b.fill(0, &px); if to.send(Still { n: i, px: b, rims: rims(&px, shape) }).is_err() { break; } i += 1; } }); self.tape = Some(Tape { child, from, next: n, end: false }); Ok(())
    }
    /// The picture of a second of the film. wait: until it is there; otherwise the last one stays until then. False: nothing to show
    fn at(&mut self, t: f64, wait: bool) -> Res<bool> {
        let n = (t * self.head.fps + 1e-6).floor().max(0.) as usize; if n >= self.head.frames { return Ok(false); } if self.now.as_ref().is_some_and(|x| x.n == n) { return Ok(true); }
        if self.tape.as_ref().is_none_or(|q| n < q.next || n > q.next + 90) { self.now = None; self.start(n)?; } let q = self.tape.as_mut().unwrap();
        while q.next <= n && !q.end { let got = if wait { q.from.recv().map_err(|_| TryRecvError::Disconnected) } else { q.from.try_recv() }; match got { Ok(p) => { q.next = p.n + 1; self.now = Some(p); } Err(TryRecvError::Empty) => break, Err(_) => q.end = true } }
        if self.now.is_none() && q.end && self.sharp.is_some() { dsf::log::note(&format!("{}: the sharper copy gives no pictures, the game's own is shown", self.name)); (self.sharp, self.tex, self.sent) = (None, None, None); self.start(n)?; return if wait { self.at(t, true) } else { Ok(false) }; } let end = self.tape.as_ref().is_some_and(|q| q.end); if self.now.is_none() && end { return Err(format!("{}: ffmpeg gives no pictures", self.name)); } Ok(self.now.is_some())
    }
    /// The picture of now to the graphics card
    fn send(&mut self) -> Res<()> {
        let Some(s) = &self.now else { return Ok(()) }; let size = self.size(); if self.tex.is_none() { self.tex = Some(Image::still(size.0 as u32, size.1 as u32, 1, 1, gpu::RGBA8)?); self.white = Some(Image::picture(1, 1, &[255; 4], gpu::RGBA8, false)?); self.sent = None; }
        if self.sent != Some(s.n) { gpu().wait(); self.tex.as_ref().unwrap().lay(&s.px); gpu().wait(); self.sent = Some(s.n); } Ok(())
    }
    fn long(&self) -> f64 { self.head.frames as f64 / self.head.fps }
    /// Over the whole window; what its shape leaves over is black, or cover: the film is cut off there. Its pictures have no gaps. Between two rounds of a film the last picture stays
    fn fill(&self, (w, h): (i32, i32), cover: bool) {
        let (Some(tex), Some(white), Some(_)) = (&self.tex, &self.white, self.sent) else { return }; let (w, h) = (w as f64, h as f64); let k = [w / self.head.size.0 as f64, h / self.head.size.1 as f64]; let k = if cover { k[0].max(k[1]) } else { k[0].min(k[1]) }; let (wide, tall) = (self.head.size.0 as f64 * k, self.head.size.1 as f64 * k);
        for (tex, [x, y, a, b], tint) in [(white.tex, [0., 0., w, h], [0., 0., 0., 1.]), (tex.tex, [(w - wide) / 2., (h - tall) / 2., wide, tall], [1.; 4])] { put(&Push { tex, screen: [w as f32, h as f32], at: [x as f32, y as f32], turn: [a as f32, 0., 0., b as f32], part: [0., 0., 1., 1.], tint, ..Push::default() }); }
    }
    /// The whole sound, left and right in turn
    fn heard(&mut self, game: &Path) -> Res<&[i16]> {
        if self.sound.is_none() {
            let config = std::fs::read_to_string(game.join("gameconfig.txt")).unwrap_or_default(); let own = [NOISES, voice(&config, dsf::lang::ALL[dsf::lang::now()].0)]; let mut f = String::new(); let mut all = String::new(); let mut n = 0;
            for (id, loud) in own.into_iter().zip(LOUD) { if let Some(i) = self.head.tracks.iter().position(|t| t.0 == id) { f += &format!("[0:a:{i}]pan=stereo|c0=c0|c1=c{},volume={loud}[a{n}];", self.head.tracks[i].1 as u8); all += &format!("[a{n}]"); n += 1; } }
            self.sound = Some(if n == 0 { vec![] } else { f += &format!("{all}amix=inputs={n}:normalize=0[a]"); let o = studio::ffmpeg().arg("-i").arg(&self.file).args(["-filter_complex", &f, "-map", "[a]", "-ar", &format!("{RATE}"), "-f", "s16le", "-"]).output().map_err(studio::trouble)?; if !o.status.success() { return Err(format!("{}: {}", self.name, String::from_utf8_lossy(&o.stderr).trim())); } o.stdout.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect() });
        } Ok(self.sound.as_deref().unwrap_or_default())
    }
    /// Lays the sound over `to`, which begins at second t of the film. What follows on the last piece goes on without a seam
    fn mix(&mut self, game: &Path, t: f64, to: &mut [i16]) -> Res<()> {
        let want = (t * RATE as f64).round().max(0.) as usize; let from = self.cursor.filter(|c| c.abs_diff(want) < RATE as usize / 50).unwrap_or(want); self.cursor = Some(from + to.len() / 2); let all = self.heard(game)?; for (o, s) in to.iter_mut().zip(all.get(from * 2..).unwrap_or_default()) { *o = o.saturating_add(*s); } Ok(())
    }
}
/// Where a picture of 16:9 stands in one of another shape so that it fits the camera of the scene (`Scene::view`): x, y, width, height
fn lies((w, h): (f64, f64), part: [f64; 4]) -> [f64; 4] { let tall = if w < h { h / 1.75 } else { h }; let wide = tall * 16. / 9.; [(w - wide) / 2. + part[0] * wide, (h - tall) / 2. + part[1] * tall, part[2] * wide, part[3] * tall] }
/// How much of the edges of a picture is there: left, right, top, bottom
fn rims(px: &[u8], (w, h): (usize, usize)) -> [f32; 4] { let a = |x: usize, y: usize| px[(y * w + x) * 4 + 3] as f32 / 255.; let col = |x| (0..h).map(|y| a(x, y)).sum::<f32>() / h as f32; let row = |y| (0..w).map(|x| a(x, y)).sum::<f32>() / w as f32; [col(0), col(w - 1), row(0), row(h - 1)] }

/// What the original shows before its menu: the film of Ubisoft and Reflections, then 5 s of the legal screen (0x799B70). Any key goes on to the next one. What cannot be read is left out
pub struct Intro { film: Option<Reel>, sound: Vec<i16>, legal: Option<Legal>, since: Option<Instant>, t: f64 }
const LEGAL: f64 = 5.;
impl Intro {
    pub fn new(game: &Path) -> Intro {
        let film = Reel::open(game, "ubisoft.bik").and_then(|mut r| { r.at(0., true)?; let sound = r.heard(game)?.to_vec(); Ok((r, sound)) }).map_err(|e| dsf::log::note(&format!("the film before the menu: {e}"))).ok(); let (film, sound) = film.map_or((None, vec![]), |(r, s)| (Some(r), s));
        let legal = dsf::media::strings(game, dsf::lang::now()).and_then(|w| Legal::read(game, &w)).map_err(|e| dsf::log::note(&e)).ok(); Intro { film, sound, legal, since: None, t: 0. }
    }
    fn draw(&self, out: &Image, pipe: &gpu::Pipe, size: (i32, i32)) { gpu().wait(); gpu().pass(&[(out, true)], None, || match (&self.film, &self.legal) { (Some(r), _) => { gpu().bind(pipe); r.fill(size, false); } (_, Some(l)) => l.draw(size.0, size.1), _ => {} }); }
    /// For a picture: the film at its fourth second, or the legal screen
    pub fn picture(game: &Path, size: (i32, i32), film: bool) -> Res<Vec<u8>> { let mut i = Self::new(game); if film { let r = i.film.as_mut().ok_or("no film")?; r.at(4., true)?; r.send()?; } else { i.film = None; i.legal.as_mut().ok_or("no legal screen")?.ready(2., size)?; } let out = Image::target(size.0 as u32, size.1 as u32, 1, gpu::RGBA8)?; i.draw(&out, &dsf::hud::flat()?, size); out.read() }
    /// Shows it all in the window, until it is over or was skipped
    pub fn show(mut self, win: &Window, pads: &mut Pads, s: &Sound) -> Res<()> {
        let pipe = dsf::hud::flat()?; let mut out: Option<Image> = None; let mut last = Instant::now(); dsf::log::note("the intro begins");
        while !self.over() {
            for e in win.events().into_iter().chain(pads.step(win.front())) { match e { Event::Close => { dsf::log::note("the window was closed"); system::leave(0) } Event::Down(_) | Event::Grab(true, ..) => self.skip(Some(s)), _ => {} } }
            let (size, dt) = (win.size(), last.elapsed().as_secs_f64()); last = Instant::now(); dsf::log::beat();
            if size.0 >= 16 && size.1 >= 16 {
                self.ready(dt, Some(s), size)?; if self.over() { break; } let (w, h) = (size.0 as u32, size.1 as u32); if out.as_ref().is_none_or(|o| (o.w, o.h) != (w, h)) { out = Some(Image::target(w, h, 1, gpu::RGBA8)?); }
                let o = out.as_ref().unwrap(); self.draw(o, &pipe, size); gpu().end(Some((o, None)))?;
            } std::thread::sleep(std::time::Duration::from_millis(8).saturating_sub(last.elapsed()));
        } dsf::log::note("the intro is over"); Ok(())
    }
    /// On to what comes next
    pub fn skip(&mut self, s: Option<&Sound>) { dsf::log::note("a key: on in the intro"); if self.film.take().is_some() { if let Some(s) = s { s.film(vec![]); } } else { self.legal = None; } }
    pub fn over(&self) -> bool { self.film.is_none() && self.legal.is_none() }
    fn ready(&mut self, dt: f64, s: Option<&Sound>, size: (i32, i32)) -> Res<()> {
        if let Some(r) = &mut self.film {
            // by the clock, as its sound
            let since = *self.since.get_or_insert_with(|| { if let Some(s) = s { s.film(std::mem::take(&mut self.sound)); } Instant::now() }); let t = since.elapsed().as_secs_f64(); let on = t < r.long() && r.at(t, false).is_ok(); if on { return r.send(); } dsf::log::note("the film before the menu was shown to its end"); self.film = None;
        }
        if let Some(l) = &mut self.legal { self.t += dt; if self.t < LEGAL { return l.ready(dt, size); } self.legal = None; } Ok(())
    }
}
impl Game {
    /// Before drawing: the film behind the menu
    pub fn films(&mut self, dt: f64) -> Res<()> {
        if !self.menu.filmed() { return Ok(()); }
        if self.film.is_none() { self.film = Some(Reel::open(&data::need_game()?, "cinematics\\menus_bg.bik").map_err(|e| dsf::log::note(&format!("the film behind the menu: {e}"))).ok()); }
        let still = self.sound.is_none(); let Some(Some(r)) = &mut self.film else { return Ok(()) }; let wait = still || r.sent.is_none(); /* its first picture is waited for: the city would show until ffmpeg has begun (the user, 2027-01-01) */ r.t = (r.t + dt) % r.long(); let t = r.t;
        if let Err(e) = r.at(t, wait) { dsf::log::note(&format!("the film behind the menu: {e}")); self.film = Some(None); return Ok(()); } r.send()
    }
    /// The film behind the main menu, on the current target
    pub fn backdrop(&self, size: (i32, i32)) { if let (true, Some(Some(r))) = (self.menu.filmed(), &self.film) { self.hud.bind(); r.fill(size, true); } }
    /// Is the city wholly behind that film? Then it is not drawn. Its first pictures are: what the card has to get ready for it is ready before somebody drives
    fn covered(&self) -> bool { self.drawn > 12 && self.menu.filmed() && self.eyes.is_none() && self.screen.sheets.is_none() && self.photo.is_none() && self.studio.is_none() && matches!(&self.film, Some(Some(r)) if r.sent.is_some()) }
    /// `draw` for that: the film and the menu, nothing else. False: the city is needed
    pub fn only_menu(&mut self, dt: f64) -> Res<bool> {
        if !self.covered() { if std::mem::take(&mut self.hidden) { self.screen.cut(); } self.drawn += 1; return Ok(false); } self.hidden = true;
        let s = self.between(); self.held = self.watch(&s); self.listen(self.held, dt); let (w, h) = self.screen.desk();
        self.hud.ready(&self.media, self.id, w, h)?; self.menu.prepare(); let plan = self.menu.plan(self); self.menu.ready((w, h), plan, dt, self.goals.got.money)?; self.menu.badges(&self.media, (w, h), false)?; self.films(dt)?;
        self.screen.flat(|| self.backdrop((w, h))); self.menu.look_through(self.screen.out()); self.screen.flat(|| { self.hud.bind(); self.menu.draw(self, &self.media.letters, (w, h)); }); Ok(true)
    }
    pub(crate) fn scene_audio(&mut self) -> Res<()> {
        if self.sound.is_none() { return Ok(()); }
        let Some((movie, time)) = self.stage.movie.clone() else { return Ok(()) };
        let pcm = self.reel(&movie.file)?.heard(&data::need_game()?)?;
        let from = (time.max(0.) * RATE as f64) as usize * 2;
        let samples = pcm.get(from..).unwrap_or_default().to_vec();
        if let Some(s) = &self.sound { s.film(samples); }
        Ok(())
    }
    fn reel(&mut self, name: &str) -> Res<&mut Reel> { if self.stage.reel.as_ref().is_none_or(|r| r.name != name) { self.stage.reel = Some(Reel::open(&data::need_game()?, name)?); } Ok(self.stage.reel.as_mut().unwrap()) }
    /// The film of the scene over the finished picture. While a film is recorded every picture is waited for, in the editor not
    pub fn project(&mut self) -> Res<()> {
        let Some((m, t)) = self.stage.movie.clone() else { return Ok(()) }; let wait = self.studio.is_none();
        let r = match self.reel(&m.file) { Ok(r) => r, Err(e) => return self.torn(e, wait) }; match r.at(t, wait) { Ok(true) => {} Ok(false) => return Ok(()), Err(e) => return self.torn(e, wait) }
        r.send()?; let rims = r.now.as_ref().unwrap().rims; let r = self.stage.reel.as_ref().unwrap(); let (Some(tex), Some(white)) = (&r.tex, &r.white) else { return Ok(()) }; let (w, h) = self.screen.desk(); let (w, h) = (w as f64, h as f64); let [x, y, wide, tall] = lies((w, h), m.part);
        let one = |tex: u32, [x, y, wide, tall]: [f64; 4], tint: [f32; 4]| if wide > 0.5 && tall > 0.5 { put(&Push { tex, screen: [w as f32, h as f32], at: [x as f32, y as f32], turn: [wide as f32, 0., 0., tall as f32], part: [0., 0., 1., 1.], tint, ..Push::default() }); };
        self.screen.flat(|| { self.hud.bind(); if m.part == [0., 0., 1., 1.] { for (at, a) in [[0., 0., x, h], [x + wide, 0., w - x - wide, h], [0., 0., w, y], [0., y + tall, w, h - y - tall]].into_iter().zip(rims) { if a > 0. { one(white.tex, at, [0., 0., 0., a]); } } } one(tex.tex, [x, y, wide, tall], [1.; 4]); }); Ok(())
    }
    /// A recording without the film would be wrong; the editor says so and goes on without it
    fn torn(&mut self, e: String, stop: bool) -> Res<()> { if stop { return Err(e); } self.stage.movie = None; self.stage.mute = true; self.note(format!("The game's film is not shown: {e}")); Ok(()) }
    /// The sound of the scene's film over samples that begin at the moment shown
    pub fn voices(&mut self, game: &Path, to: &mut [i16]) -> Res<()> { let Some((m, t)) = self.stage.movie.clone() else { return Ok(()) }; self.reel(&m.file)?.mix(game, t, to) }
}
/// What of the scene's film is on at a second of the scene, and which second of it
pub fn on(m: Option<Movie>, t: f64) -> Option<(Movie, f64)> { m.filter(|m| t >= m.from && t < m.to).map(|m| { let s = t - m.from; (m, s) }) }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn voices_follow_the_games_own_list() {
        let c = "# x\r\nVIDEOVOCALID=ENG:0\r\nVIDEOVOCALID=FRE:5\r\nVIDEOVOCALID=GER:7\r\nDEFAULTAUDIO=FRE\r\n"; assert_eq!(["English", "German", "French", "Polish"].map(|l| voice(c, l)), [0, 7, 5, 5]); assert_eq!(voice("", "German"), 0);
    }
    #[test] fn lies_as_the_camera_of_the_scene_sees() {
        assert_eq!(lies((1920., 1080.), [0., 0., 1., 1.]), [0., 0., 1920., 1080.]); assert_eq!(lies((2560., 1080.), [0., 0., 1., 1.]), [320., 0., 1920., 1080.]); assert_eq!(lies((1920., 1080.), [0., 0., 0.25, 0.25]), [0., 0., 480., 270.]);
        let v = lies((1080., 1920.), [0., 0., 1., 1.]); assert!((v[3] - 1920. / 1.75).abs() < 1e-9 && (v[1] * 2. + v[3] - 1920.).abs() < 1e-9 && v[0] < 0.);
    }
    #[test] fn a_head_is_read_and_a_broken_one_is_not() {
        let mut b = b"BIKi".to_vec(); for x in [0u32, 10, 0, 0, 1280, 720, 30, 1, 0, 2, 9, 9, 0x5000_BB80, 0x7000_BB80, 0, 1] { b.extend(x.to_le_bytes()); } let h = Head::read(&b).unwrap(); assert_eq!((h.size, h.fps, h.frames, h.tracks), ((1280, 720), 30., 10, vec![(0, false), (1, true)])); assert!(Head::read(&b[..66]).is_none() && Head::read(b"RIFF").is_none());
    }
    /// All films of the player's scenes are there, can be read and last as long as their track says, except the one that is known to be shorter
    #[test] fn every_scene_finds_its_film() {
        let Some(game) = data::find_game() else { return }; let (mut n, mut short) = (0, vec![]); for i in 0..88 { let s = dsf::cutscene::Scene::open(&game, &i.to_string()).unwrap(); if let Some(m) = s.movie() { let r = Reel::open(&game, &m.file).unwrap(); n += 1; let rest = r.head.frames as f64 / r.head.fps - (m.to - m.from); if rest < -0.5 { short.push((i, (rest * 100.).round() / 100.)); } } } assert_eq!(n, 46); assert_eq!(short.iter().map(|s| s.0).collect::<Vec<i32>>(), [12, 19, 21, 37, 76], "films that end before their track");
    }
}
