//! All that is heard: the cars, tyres, wind and hits with the game's own sounds (wwise.rs), the city around, the menu; rain and thunder are made from noise on the spot.
//! What the game tells its sounds, and with which formulas, is read from Driver.exe: 0x8B2370 (engine speed, slip), 0x552920 (load, backfires), 0x553AF0 (tyres), 0x5519A0 and 0x54FD50 (bumps), 0x48E930 (hits). Files: ../../FORMATS.md, "Sounds".
//! Played by winmm.dll of Windows; without a sound card nothing happens. The window only says what happens (`Scene`); a thread of its own turns it into sound.
use crate::{cars::Garage, damage::Damage, math::{add, dot, len, norm, cross, V3}, pack::{f32_, u32_, u64_, Pack, Res, Source as _}, smoke::Random, vehicle::Vehicle, vorbis::Books, wwise::{self, *}};
use std::{collections::{HashMap, HashSet}, ffi::{c_char, c_void}, path::{Path, PathBuf}, sync::{atomic::{AtomicU32, Ordering::Relaxed}, mpsc::{sync_channel, Receiver, SyncSender, TrySendError}, Arc, Mutex}};

#[repr(C)] struct Format { tag: u16, channels: u16, rate: u32, bytes: u32, block: u16, bits: u16, extra: u16 }
#[repr(C)] struct Header { data: *mut i16, size: u32, got: u32, user: usize, flags: u32, loops: u32, next: *mut c_void, spare: usize }
#[link(name = "kernel32")] extern "system" { fn LoadLibraryA(n: *const c_char) -> *mut c_void; fn GetProcAddress(m: *mut c_void, n: *const c_char) -> *const c_void; }
const PIECE: usize = 2; // blocks of wwise.rs in one buffer of Windows
const BEAT: f32 = 1. / 30.; // the game changes its sounds 30 times a second

// events of the bank all cars share (Install/dngvehicles.sp, SSIC, VSCH), start and stop
const ROLL: [u32; 2] = [0xB1794254, 0x148FE92E]; const SKID: [u32; 2] = [0x043806F8, 0x91A0B34A]; const KNOCK: u32 = 0x6B2E752F; const WIND: [u32; 2] = [0x9000F40F, 0x34758B0D];
/// The engine and the exhaust of cars made of grains (bank HUD)
const GRAIN: [u32; 2] = [0xCFEE29BA, 0x0FFE57A9]; const AMBIENCE: u32 = 0x0E520DB1;
pub const MOVE: u32 = hash("Menu_move"); pub const SELECT: u32 = hash("Menu_select"); pub const BACK: u32 = hash("Menu_back");
/// Who listens: the player's own car and all the others
const PLAYER: u32 = hash("PLAYER"); const OTHERS: u32 = 0xA34E9EB1;
const FRONT_REAR: u32 = 0xD2D77B8F; const DISTRICT: [u32; 4] = [0xC34E8574, 0x78DB9AA2, 0x1EB039C1, 0xB84168CC];
const UI: u64 = 1; const CITY: u64 = 2; const HIT: u64 = 1 << 40;
/// The mask of every car in the table of hits, and that of the ground and walls
const CAR: u64 = 1 << 9; const WORLD: u64 = 1 << 1;

/// The sounds of one car: its table of events, its bank, its grains
pub struct Voice { head: Vec<u32>, bank: Arc<Bank>, grains: [Option<Arc<Grains>>; 2] }
impl Voice {
    pub fn read(head: &[u8], bank: &[u8], grains: Option<&[u8]>) -> Res<Voice> {
        let mut b = Bank::read(bank)?; b.ready(None, None); let g = match grains { Some(g) => wwise::grains(g)?.into_iter().map(|g| Some(Arc::new(g))).collect::<Vec<_>>(), None => vec![] }; let mut g = g.into_iter();
        Ok(Voice { head: head.chunks_exact(4).map(|c| u32_(c, 0)).chain(std::iter::repeat(0)).take(39).collect(), bank: Arc::new(b), grains: [g.next().flatten(), g.next().flatten()] })
    }
    pub fn granular(&self) -> bool { self.grains[0].is_some() }
}

/// What a car does now, as the game tells its sounds. slip: across, spinning, locked, for the front and the rear axle; press: how far the springs are pressed; ground: kinds under the front and the rear, -2 in the air
#[derive(Clone)] pub struct Motion { pub model: u32, pub at: V3, pub vel: V3, pub ahead: V3, pub nose: f64, pub tail: f64, pub rpm: f32, pub idle: f32, pub top: f32, pub gas: f32, pub speed: f32, pub fastest: f32, pub gear: i32, pub slip: [[f32; 3]; 2], pub press: [f32; 2], pub ground: [i32; 2], pub damage: f32, pub rub: f32 }
impl Motion {
    pub fn of(model: u32, c: &Vehicle, d: &Damage) -> Motion {
        let p = |i: usize| c.p(i); let bend = c.rpm / p(42); let rpm = c.rpm + p(596) * (bend * bend * p(42) - c.rpm); // 0x8B2370
        let axle = |front: bool| {
            let w: Vec<_> = c.wheels.iter().filter(|w| w.front == front).collect(); let n = w.len().max(1) as f64; let mean = |f: &dyn Fn(&crate::vehicle::Wheel) -> f64| w.iter().map(|w| f(w)).sum::<f64>() / n; let down = w.iter().any(|w| w.touch);
            let least = p(368) / (p(367) * if front { 1. } else { p(517) }); let (across, along) = (mean(&|w| w.slip).abs(), mean(&|w| w.ratio).abs()); let full = p(368) / (p(369) * 4.); let spins = mean(&|w| w.rim).abs() > mean(&|w| w.roll).abs();
            let slip = if !down { [0.; 3] } else if spins || along > 1. { [across / least, along / full, 0.] } else { [across / least, 0., along] }; let press = w.iter().map(|w| w.up / p(3)).fold(0f64, f64::max); let ground = w.iter().filter(|w| w.touch).find_map(|w| w.ground).map_or(-2, |g| g.kind); (slip.map(|x| x as f32), press as f32, ground)
        }; let (f, r) = (axle(true), axle(false));
        let rub = if c.time - c.bump < 0.05 { len(c.vel) as f32 } else { 0. };
        Motion { model, at: c.pos, vel: c.vel, ahead: c.z, nose: c.hi[2] * 0.7, tail: c.lo[2] * 0.95, rpm: rpm as f32, idle: p(40) as f32, top: p(42) as f32, gas: c.pedal[0] as f32, speed: len(c.vel) as f32, fastest: (p(160) * 0.44701925) as f32, gear: c.gear, slip: [f.0, r.0], press: [f.1, r.1], ground: [f.2, r.2], damage: d.total as f32, rub }
    }
}
/// Where the ears are. inside: 0 behind the car, 1 bonnet, 2 bumper
#[derive(Clone, Copy, Default)] pub struct Ears { pub at: V3, pub ahead: V3, pub vel: V3, pub inside: usize }
/// What the window says. cars: the first is the player's. hits: place, how hard (N·s), with another car
#[derive(Default)] struct Scene { ears: Ears, cars: Vec<(u64, Motion)>, hits: Vec<(V3, f32, bool)>, ui: Vec<u32>, voices: Vec<(u32, Arc<Voice>)>, banks: Vec<(usize, Arc<Bank>)>, pairs: Option<Vec<Pair>>, horns: Vec<u64>, claps: Vec<f64>, still: bool }
/// A song of the game's own music: where its samples lie in media/WWiseDefault.pck
#[derive(Clone)] pub struct Song { at: u64, size: usize, pub seconds: u32, pub artist: String, pub title: String }
/// The music player. turn: grows with every change, so that what was read for the song before is thrown away
#[derive(Clone, Default)] pub struct Deck { pub songs: Vec<Song>, pub now: usize, pub on: bool, pub mixed: bool, pub turn: u32 }
#[derive(Default)] struct Shared { deck: Mutex<Deck>, music: AtomicU32, rain: AtomicU32, loud: AtomicU32, off: AtomicU32, scene: Mutex<Scene>, news: Mutex<String> }
pub struct Sound { s: Arc<Shared>, had: HashSet<u32>, /* for films: not to the loudspeakers, see `take` */ own: Option<Box<Mix>>, left: Vec<i16> }
impl Drop for Sound { fn drop(&mut self) { self.s.off.store(1, Relaxed); } }
impl Sound {
    pub fn deck(&self) -> Deck { self.s.deck.lock().map(|d| d.clone()).unwrap_or_default() }
    pub fn music(&self, much: f64) { self.s.music.store((much * 1000.) as u32, Relaxed); }
    /// Plays a song from its beginning
    pub fn song(&self, i: usize) { if let Ok(mut d) = self.s.deck.lock() { if i < d.songs.len() { (d.now, d.on, d.turn) = (i, true, d.turn + 1); } } }
    /// The next song or the one before
    pub fn skip(&self, by: i32) { if let Ok(mut d) = self.s.deck.lock() { d.step(by); d.on = !d.songs.is_empty(); } }
    pub fn pause(&self) { if let Ok(mut d) = self.s.deck.lock() { d.on = !d.on && !d.songs.is_empty(); } }
    pub fn mixed(&self) { if let Ok(mut d) = self.s.deck.lock() { d.mixed = !d.mixed; } }
    /// Starts the sound; the game's banks come a moment later, from a thread of their own
    pub fn new(game: &Path, loud: f64) -> Sound {
        let s = Arc::new(Shared::default()); s.loud.store((loud * 1000.) as u32, Relaxed); let (t, u, game) = (s.clone(), s.clone(), game.to_path_buf()); let (send, tape) = sync_channel(6); std::thread::spawn(move || play(&t, tape)); let (t, file) = (s.clone(), game.join("media/WWiseDefault.pck")); std::thread::spawn(move || if let Ok(l) = songs(&file) { if let Ok(mut d) = t.deck.lock() { d.songs = l; } reel(&t, &file, send); });
        std::thread::spawn(move || { let (banks, pairs, news) = shared(&game); if let Ok(mut q) = u.scene.lock() { q.banks = banks; q.pairs = Some(pairs); } if let Ok(mut n) = u.news.lock() { *n = news; } }); Sound { s, had: HashSet::new(), own: None, left: vec![] }
    }
    /// One that only gives its samples. The game's songs stay out of it
    pub fn quiet(game: &Path) -> Sound { let s = Arc::new(Shared::default()); s.loud.store(1000, Relaxed); let (banks, pairs, news) = shared(game); { let mut q = s.scene.lock().unwrap(); q.banks = banks; q.pairs = Some(pairs); } if let Ok(mut n) = s.news.lock() { *n = news; } Sound { s, had: HashSet::new(), own: Some(Box::new(Mix::new())), left: vec![] } }
    /// The next n samples (left and right count as one) of a quiet one, RATE in a second
    pub fn take(&mut self, n: usize) -> Vec<i16> {
        let Some(m) = &mut self.own else { return vec![] }; while self.left.len() < n * 2 { m.hear(&self.s); let mut b = [0i16; BLOCK * 2]; m.fill(&mut b, self.s.rain.load(Relaxed) as f64 / 1000., self.s.loud.load(Relaxed) as f32 / 1000.); self.left.extend(b); } self.left.drain(..n * 2).collect()
    }
    /// How loud the rain is, 0-1
    pub fn rain(&self, much: f64) { self.s.rain.store((much * 1000.) as u32, Relaxed); }
    /// A lightning so many metres away: heard later, 343 m each second
    pub fn thunder(&self, far: f64) { self.tell(|s| s.claps.push(far)); }
    pub fn loud(&self, much: f64) { self.s.loud.store((much * 1000.) as u32, Relaxed); }
    fn tell(&self, f: impl FnOnce(&mut Scene)) { if let Ok(mut s) = self.s.scene.lock() { f(&mut s); } }
    pub fn ui(&self, event: u32) { self.tell(|s| if s.ui.len() < 8 { s.ui.push(event); }); }
    pub fn hit(&self, at: V3, how: f64, car: bool) { self.tell(|s| if s.hits.len() < 16 { s.hits.push((at, how as f32, car)); }); }
    pub fn horn(&self, car: u64) { self.tell(|s| s.horns.push(car)); }
    /// The sounds of a kind of car, read once
    pub fn know(&mut self, g: &Garage, model: u32) { if self.had.insert(model) { if let Ok(v) = g.voice(model) { let v = Arc::new(v); self.tell(|s| s.voices.push((model, v))); } } }
    /// Once a frame. still: the game stands, only the menu is heard
    pub fn now(&self, ears: Ears, cars: Vec<(u64, Motion)>, still: bool) { self.tell(|s| { s.ears = ears; s.cars = cars; s.still = still; }); }
    pub fn about(&self) -> String { self.s.news.lock().map(|n| n.clone()).unwrap_or_default() }
}

/// Two materials that meet, the event, the least and the largest push; rubs: for scraping, not for a hit
struct Pair { a: u64, b: u64, event: u32, least: f32, most: f32, rubs: bool }
/// media/WWiseCollisions.fchunk: the bank of hits and which event belongs to which two materials
fn hits(file: &Path) -> Res<(Bank, Vec<Pair>)> {
    let s = Pack::open(file)?; let root = crate::pack::root(&s)?; let top = root.iter().find(|e| e.is("CSRT")).ok_or("no table of hits")?; let bank = Bank::read(&top.down(&s, &["SBAK"])?.read(&s)?)?;
    let mut pairs = vec![]; for e in top.down(&s, &["CPRT"])?.kids(&s)? { let b = e.read(&s)?; pairs.push(Pair { a: u64_(&b, 0), b: u64_(&b, 8), event: u32_(&b, 16), least: f32_(&b, 20), most: f32_(&b, 24), rubs: u32_(&b, 28) != 0 }); } Ok((bank, pairs))
}
/// Banks from media/WWiseDefault.pck: header, languages, then the list: number, alignment, size, 0, block, language
fn package(file: &Path, want: &[u32]) -> Res<Vec<Bank>> {
    let s = Pack::open(file)?; let h = s.get(0, 24)?; if &h[..4] != b"AKPK" { return Err("not a sound package".into()); } let (names, size) = (u32_(&h, 12) as u64, u32_(&h, 16) as usize); let t = s.get(24 + names, size)?;
    want.iter().map(|w| { let e = t[4..].chunks_exact(24).find(|e| u32_(e, 0) == *w).ok_or("a bank is missing")?; Bank::read(&s.get(u32_(e, 16) as u64 * u32_(e, 4) as u64, u32_(e, 8) as usize)?) }).collect()
}
/// Everything that does not belong to one car. A file that is not there only takes its own sounds away; the text says what is missing
fn shared(game: &Path) -> (Vec<(usize, Arc<Bank>)>, Vec<Pair>, String) {
    let (mut out, mut pairs, mut news) = (vec![], vec![], vec![]); let file = |f: &str| -> PathBuf { game.join(f) }; let books = std::fs::read(file("Driver.exe")).map_err(|e| e.to_string()).and_then(Books::read); if let Err(e) = &books { news.push(format!("Driver.exe: {e}")); } let books = books.ok();
    match Garage::common_voice(&file("Install/dngvehicles.sp")).and_then(|b| Bank::read(&b)) { Ok(mut b) => { b.ready(None, None); out.push((1, Arc::new(b))); } Err(e) => news.push(e) }
    match package(&file("media/WWiseDefault.pck"), &[1355168291, 646625284]) { Ok(b) => { for (i, mut b) in b.into_iter().enumerate() { let want = [AMBIENCE, MOVE, SELECT, BACK, GRAIN[0], GRAIN[1]]; let bad = b.ready(if i == 1 { Some(&want) } else { None }, books.as_ref()); if bad > 0 { news.push(format!("{bad} sounds could not be read")); } out.push((if i == 0 { 0 } else { 2 }, Arc::new(b))); } } Err(e) => news.push(e) }
    match hits(&file("media/WWiseCollisions.fchunk")) { Ok((mut b, p)) => { b.ready(None, books.as_ref()); out.push((3, Arc::new(b))); pairs = p; } Err(e) => news.push(e) } (out, pairs, news.join("; "))
}

impl Deck { fn step(&mut self, by: i32) { let n = self.songs.len(); if n == 0 { return; } self.turn += 1; self.now = if self.mixed && by > 0 && n > 1 { (self.now + 1 + (self.turn as usize).wrapping_mul(2654435761) % (n - 1)) % n } else { (self.now as i64 + by as i64).rem_euclid(n as i64) as usize }; } }
/// The songs of free driving in the game's order: Play_Music_Light_00 to 39, then Dark (0x542590), from the banks Music_01 to Music_08. Who sings and the title stand in the recording itself, as a mark "Mus_artist_title"
fn songs(file: &Path) -> Res<Vec<Song>> {
    let banks = package(file, &[1973439780, 1973439783, 1973439782, 1973439777, 1973439776, 1973439779, 1973439778, 1973439789])?; let ids = ["Light", "Dark"].iter().flat_map(|k| (0..40).map(move |n| hash(&format!("Play_Music_{k}_{n:02}")))).filter_map(|e| banks.iter().find_map(|b| b.plays(e)));
    let s = Pack::open(file)?; let h = s.get(0, 24)?; let from = 24 + u32_(&h, 12) as u64 + u32_(&h, 16) as u64; let t = s.get(from, u32_(&h, 20) as usize)?; let mut out = vec![];
    for id in ids {
        let Some(e) = t[4..].chunks_exact(24).find(|e| u32_(e, 0) == id) else { continue }; let at = u32_(e, 16) as u64 * u32_(e, 4) as u64; let b = s.get(at, 4096)?; let (mut o, mut good, mut mark) = (12, false, String::new());
        while o + 24 <= b.len() { let n = u32_(&b, o + 4) as usize; match &b[o..o + 4] { b"fmt " => good = u32_(&b, o + 8) == 2 << 16 | 2 && u32_(&b, o + 12) == RATE as u32, b"LIST" => { let l = &b[o + 8..(o + 8 + n).min(b.len())]; if let Some(i) = crate::pack::find(l, b"Mus_", 0) { mark = crate::pack::text(&l[i + 4..]); } }
            b"data" => { if good { let (artist, title) = mark.split_once('_').unwrap_or(("", if mark.is_empty() { "Unknown" } else { &mark })); out.push(Song { at: at + o as u64 + 8, size: n, seconds: (n / 72 * 64) as u32 / RATE as u32, artist: artist.trim().into(), title: title.trim().into() }); } break; } _ => {} } o += 8 + n + (n & 1); }
    } Ok(out)
}
/// Reads the song a third of a second at a time and goes on to the next one at its end
fn reel(s: &Shared, file: &Path, send: SyncSender<(u32, Vec<i16>)>) {
    const PART: usize = 72 * 230; let Ok(f) = Pack::open(file) else { return }; let (mut turn, mut done) = (0, 0); let mut next: Option<(u32, Vec<i16>)> = None;
    while s.off.load(Relaxed) == 0 {
        let d = match s.deck.lock() { Ok(d) if d.on => d.songs.get(d.now).cloned().map(|q| (q, d.turn)), Ok(_) => None, Err(_) => return }; let Some((song, now)) = d else { std::thread::sleep(std::time::Duration::from_millis(20)); continue }; if now != turn { (turn, done, next) = (now, 0, None); }
        if next.is_none() { let n = PART.min(song.size - done) / 72 * 72; match if n > 0 { f.get(song.at + done as u64, n).ok() } else { None } { Some(b) => { done += n; next = Some((turn, wwise::ima(&b, 2))); } None => { if let Ok(mut d) = s.deck.lock() { if d.turn == turn { d.step(1); } } continue; } } }
        if let Some(q) = next.take() { match send.try_send(q) { Ok(()) => {} Err(TrySendError::Full(q)) => { next = Some(q); std::thread::sleep(std::time::Duration::from_millis(20)); } Err(_) => return } }
    }
}

fn play(s: &Shared, tape: Receiver<(u32, Vec<i16>)>) {
    unsafe {
        let lib = LoadLibraryA(c"winmm.dll".as_ptr()); if lib.is_null() { return; } let get = |n: *const c_char| GetProcAddress(lib, n); let (open, ready, write, close) = (get(c"waveOutOpen".as_ptr()), get(c"waveOutPrepareHeader".as_ptr()), get(c"waveOutWrite".as_ptr()), get(c"waveOutReset".as_ptr())); if [open, ready, write, close].iter().any(|p| p.is_null()) { return; }
        let open: unsafe extern "system" fn(*mut *mut c_void, u32, *const Format, usize, usize, u32) -> u32 = std::mem::transmute(open); let give: [unsafe extern "system" fn(*mut c_void, *mut Header, u32) -> u32; 2] = [std::mem::transmute(ready), std::mem::transmute(write)]; let stop: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(close);
        let f = Format { tag: 1, channels: 2, rate: RATE as u32, bytes: RATE as u32 * 4, block: 4, bits: 16, extra: 0 }; let mut h = std::ptr::null_mut(); if open(&mut h, !0, &f, 0, 0, 0) != 0 { return; }
        let mut data = vec![vec![0i16; BLOCK * PIECE * 2]; 6]; let mut heads: Vec<Header> = data.iter_mut().map(|d| Header { data: d.as_mut_ptr(), size: d.len() as u32 * 2, got: 0, user: 0, flags: 0, loops: 0, next: std::ptr::null_mut(), spare: 0 }).collect();
        let size = std::mem::size_of::<Header>() as u32; for q in &mut heads { give[0](h, q, size); q.flags |= 1; } let mut mix = Mix::new(); mix.tape = Some(tape); let mut turn = 0;
        while s.off.load(Relaxed) == 0 {
            while std::ptr::read_volatile(&heads[turn].flags) & 1 != 0 { mix.hear(s); for out in data[turn].chunks_exact_mut(BLOCK * 2) { mix.fill(out, s.rain.load(Relaxed) as f64 / 1000., s.loud.load(Relaxed) as f32 / 1000.); } heads[turn].flags &= !1; give[1](h, &mut heads[turn], size); turn = (turn + 1) % heads.len(); }
            std::thread::sleep(std::time::Duration::from_millis(3));
        } stop(h);
    }
}

/// One car as it is heard. load: how hard the engine pulls (it grows slowly and falls at once); popping: the gas has been let go, wait: until the next pop
struct Heard { model: u32, load: f32, idle: f32, was: f32, blown: bool, popping: bool, wait: f32, gear: i32, press: [f32; 2], knock: [f32; 2], rub: f32, grain: bool }
/// One thunder: seconds since it began (below 0: the sound is still on its way), metres from it
struct Clap { t: f64, far: f64, seed: f64 }
struct Mix { rnd: Random, claps: Vec<Clap>, rain: f64, low: [f64; 4], hiss: [f64; 2], wave: f64, player: Player, voices: HashMap<u32, Arc<Voice>>, heard: HashMap<u64, Heard>, pairs: Vec<Pair>, cars: Vec<(u64, Motion)>, ears: Ears, still: bool, hush: f32, beat: f32, city: bool, next: u64, shut: f32, gain: f32, /* the music: what was read, how far it is played, how loud it is and should be */ tape: Option<Receiver<(u32, Vec<i16>)>>, part: Vec<i16>, played: usize, turn: u32, music: [f32; 2] }
impl Mix {
    fn new() -> Mix { let mut player = Player::new(); player.emitters.insert(UI, Emitter::default()); Mix { rnd: Random(0x9E3779B97F4A7C15), claps: vec![], rain: 0., low: [0.; 4], hiss: [0.; 2], wave: 0., player, voices: HashMap::new(), heard: HashMap::new(), pairs: vec![], cars: vec![], ears: Ears::default(), still: true, hush: 0., beat: 0., city: false, next: HIT, shut: 1., gain: 1., tape: None, part: vec![], played: 0, turn: 0, music: [0.; 2] } }
    fn add(&mut self, far: f64) { let seed = self.rnd.next() * 100.; if self.claps.len() < 4 { self.claps.push(Clap { t: -far / 343., far, seed }); } }
    /// Takes the news from the window
    fn hear(&mut self, s: &Shared) {
        if let Ok(d) = s.deck.lock() { self.music[1] = if d.on { s.music.load(Relaxed) as f32 / 1000. } else { 0. }; if d.turn != self.turn { self.turn = d.turn; self.part.clear(); self.played = 0; } }
        let Ok(mut q) = s.scene.lock() else { return }; for (i, b) in q.banks.drain(..) { self.player.bank(i, Some(b)); } if let Some(p) = q.pairs.take() { self.pairs = p; } for (id, v) in q.voices.drain(..) { self.player.bank(8 + id as usize, Some(v.bank.clone())); self.voices.insert(id, v); }
        self.cars.clone_from(&q.cars); self.ears = q.ears; self.still = q.still; let (hits, ui, claps, horns) = (std::mem::take(&mut q.hits), std::mem::take(&mut q.ui), std::mem::take(&mut q.claps), std::mem::take(&mut q.horns)); drop(q);
        for far in claps { self.add(far); } for e in ui { self.player.event(UI, e, false, &mut self.rnd); } for h in hits { self.hit(h.0, h.1, h.2); }
        for id in horns { if let Some(v) = self.heard.get(&id).and_then(|h| self.voices.get(&h.model)) { let e = v.head[0x54 / 4]; self.player.event(id * 4 + 1, e, false, &mut self.rnd); } }
    }
    /// A place in the city as seen by the ears: right, up, ahead; and how fast it comes closer
    fn place(&self, at: V3, vel: V3) -> ([f32; 3], f32) { let e = &self.ears; let d = add(at, e.at, -1.); let ahead = norm(e.ahead); let right = norm(cross(ahead, [0., 1., 0.])); let far = len(d).max(0.1); ([dot(d, right) as f32, d[1] as f32, dot(d, ahead) as f32], (-dot(add(vel, e.vel, -1.), d) / far) as f32) }
    fn event_for(&self, other: u64, how: f32, rubs: bool) -> Option<u32> { self.pairs.iter().find(|p| p.rubs == rubs && (p.a & CAR != 0 && p.b & other != 0 || p.b & CAR != 0 && p.a & other != 0) && how >= p.least && how <= p.most).map(|p| p.event) }
    fn hit(&mut self, at: V3, how: f32, car: bool) {
        let how = how.min(64000.); let Some(e) = self.event_for(if car { CAR } else { WORLD }, how, false) else { return }; self.next += 1; let (place, _) = self.place(at, [0.; 3]);
        self.player.emitters.insert(self.next, Emitter { at: Some(place), values: [(IMPULSE, how)].into(), ..Emitter::default() }); self.player.event(self.next, e, false, &mut self.rnd); self.player.drop_later(self.next);
    }
    /// 30 times a second: what the cars do becomes numbers and events
    fn beat(&mut self) {
        let cars = std::mem::take(&mut self.cars); let gone: Vec<u64> = self.heard.iter().filter(|h| !cars.iter().any(|c| c.0 == *h.0 && c.1.model == h.1.model)).map(|h| *h.0).collect(); for id in gone { self.heard.remove(&id); for k in 0..3 { self.player.drop(id * 4 + k); } }
        for (i, (id, m)) in cars.iter().enumerate() {
            let own = i == 0; let Some(v) = self.voices.get(&m.model).cloned() else { continue }; let id = *id; let [a, b, c] = [id * 4, id * 4 + 1, id * 4 + 2]; let ear = [hash("Chase"), hash("Bonnet"), hash("Bumper")][self.ears.inside.min(2)]; let mut post: Vec<(u64, u32, bool)> = vec![];
            if !self.heard.contains_key(&id) { if self.player.busy(a) || self.player.busy(b) { continue; } }
            let first = !self.heard.contains_key(&id); let n = if own { PLAYER } else { OTHERS };
            for (k, e) in [a, b, c].into_iter().enumerate() { let at = add(m.at, m.ahead, [m.nose, m.tail, 0.][k]); let (p, near) = self.place(at, m.vel); let inside = own && self.ears.inside > 0; let e = self.player.emitters.entry(e).or_default(); e.at = Some(if inside { [0., 0., if k == 1 { -1.5 } else { 1. }] } else { p }); e.nearing = if own { 0. } else { near };
                if first { e.grains = if k < 2 { v.grains[k].clone() } else { None }; e.switches.extend([(WHOSE, n), (FRONT_REAR, if k == 1 { hash("rear") } else { hash("front") }), (ENGINE, engine(v.head[0x4C / 4]))]); } e.switches.insert(CAMERA, if own { ear } else { hash("Chase") }); }
            let h = self.heard.entry(id).or_insert(Heard { model: m.model, load: 0., idle: 0., was: -1., blown: false, popping: false, wait: 0., gear: m.gear, press: m.press, knock: [0.; 2], rub: 0., grain: v.granular() }); let e = |o: usize| v.head[o / 4]; let ef = |o: usize| f32::from_bits(v.head[o / 4]);
            if first {
                if h.grain { post.extend([(a, GRAIN[0], true), (b, GRAIN[1], true)]); } else { post.extend([(a, e(0x04), true), (b, e(0x0C), true)]); }
                if own { post.extend([(a, e(0x24), true), (a, e(0x34), true), (a, e(0x68), true), (a, ROLL[0], true), (a, WIND[0], true), (b, SKID[0], true)]); } post.push((a, SKID[0], true));
            }
            // the engine speed goes from idle..top of the car to the range of its recording
            let part = (m.rpm - m.idle) / (m.top - m.idle).max(1.); let (lo, hi) = (e(0x94), e(0x98)); let rpm = if lo > 0 && lo < 5000 && hi > 0 && hi < 15000 { (lo as f32).max(lo as f32 + part * (hi as f32 - lo as f32)) } else { m.rpm.max(m.idle * 0.7) };
            let gas = m.gas.clamp(0., 1.); let pull = gas * 2. - 1.; h.load = if gas < h.load { gas } else { (gas / 10. + h.load).min(1.) }; h.idle = if m.rpm < m.idle * 1.1 { (h.idle + BEAT).min(1.) } else { 0. }; let load = (h.load + h.idle).min(1.);
            if own { // letting the gas go: pops until it comes back
                let step = pull - h.was; if step < -0.1 && !h.popping { h.popping = true; h.wait = 0.; } if step > 0. && h.popping { h.popping = false; post.extend([(b, e(0x60), false), (b, e(0x70), false)]); }
                if h.popping { h.wait -= BEAT; if h.wait <= 0. { if part < 0.02 { h.popping = false; } else { post.extend([(b, e(0x64), false), (b, e(0x74), false)]); h.wait = 0.25 + (1. - part.clamp(0., 1.)) * 0.8 + self.rnd.next() as f32 * 0.4; } } }
                if h.was <= ef(0x18) && pull > ef(0x18) && !h.blown { post.push((a, e(0x14), false)); h.blown = true; } else if h.was > ef(0x20) && pull < ef(0x20) { if h.blown { post.push((a, e(0x1C), false)); h.blown = false; } post.push((a, e(0x2C), false)); }
                if m.gear != h.gear { if m.gear > 0 && h.gear > 0 { post.push((a, e(if m.gear > h.gear { 0x3C } else { 0x40 }), false)); } h.gear = m.gear; }
                for k in 0..2 { let jump = (m.press[k] - h.press[k]).clamp(0., 1.); h.press[k] = m.press[k]; if (h.knock[k] == 0. || h.knock[k] - jump < 0.06) && jump >= 0.15 { post.push(([a, b][k], KNOCK, false)); } h.knock[k] = jump; }
            } h.was = pull; let (knock, was_rub) = (h.knock, h.rub); h.rub = if m.rub > 1. { 20. } else { (h.rub - 1.).max(0.) }; let rub = h.rub;
            for (k, em) in [a, b].into_iter().enumerate() {
                let ground = surface(m.ground[k]); let s = m.slip[k]; let e = self.player.emitters.entry(em).or_default(); let along = s[1].min(100.) - s[2].clamp(0., 1.) * 100.; // drive and brake on one scale: 100 to -100
                e.values.extend([(RPM, rpm), (LOAD, load), (GRANULAR_LOAD, load), (SPEED, m.speed.min(183.)), (GEAR, m.gear as f32), (DAMAGE, m.damage.clamp(0., 1.) * 100.), (RPM_PART, part.clamp(0., 1.)), (SPEED_PART, (m.speed / m.fastest).clamp(0., 1.)), (SIDE_SLIP, if m.speed > 0.5 { (s[0] * 10.).min(100.) } else { 0. }), (LONG_SLIP, if m.speed > 0.5 || s[1] > 0. { along } else { 0. }), (BUMP, knock[k])]); e.switches.insert(GROUND, ground);
            }
            if own { self.player.globals.extend([(PLAYER_RPM, rpm), (PLAYER_LOAD, pull), (PLAYER_SPEED, m.speed), (PLAYER_CAR, m.model as f32)]); }
            if rub > 0. && was_rub == 0. { if let Some(e) = self.event_for(WORLD, 50., true) { post.push((c, e, true)); } } else if rub == 0. && was_rub > 0. { self.player.drop(c); } if let Some(e) = self.player.emitters.get_mut(&c) { e.values.insert(IMPULSE, (m.speed * 2.5).min(60.)); }
            for (em, e, hold) in post { if e != 0 { self.player.event(em, e, hold, &mut self.rnd); } }
        } self.cars = cars;
        // the city: the four kinds are the game's, where each of them plays is a guess
        if self.player.knows(AMBIENCE) { let p = self.ears.at; let far = (p[0] + 400.).hypot(p[2] - 2000.); let kind = if p[0] < -3300. && p[2] < -1500. { 3 } else if far < 1300. { 0 } else if far < 3200. { 1 } else { 2 }; let e = self.player.emitters.entry(CITY).or_default(); e.switches.insert(PLACE, DISTRICT[kind]); e.values.extend([(0x446AE38B, 0.), (0x798F9FB1, 0.), (0x5201E4BD, 0.)]); if !self.city { self.city = true; self.player.event(CITY, AMBIENCE, true, &mut self.rnd); } }
    }
    fn fill(&mut self, out: &mut [i16], rain: f64, loud: f32) {
        let mut sum = [0f32; BLOCK * 2]; let mut game = [0f32; BLOCK * 2]; let from = self.hush; let goal: f32 = if self.still || self.cars.is_empty() { 0. } else { 1. }; self.hush += (goal - self.hush).clamp(-0.04, 0.04);
        if self.hush > 0. { self.beat += BLOCK as f32 / RATE; if self.beat >= BEAT { self.beat = (self.beat - BEAT).min(BEAT); self.beat(); } } self.player.fill(&mut game, &mut sum, UI, self.hush > 0. || from > 0., &mut self.rnd);
        self.song(&mut sum); let gain = self.gain; self.gain += (loud - self.gain).clamp(-0.05, 0.05);
        for i in 0..BLOCK {
            let n = self.rnd.next() * 2. - 1.; let step = 1. / RATE as f64; self.rain += (rain - self.rain) * 5e-5; self.wave += step; let mut y = 0.;
            if self.rain > 1e-4 || !self.claps.is_empty() { y = self.weather(n, step); } let k = i as f32 / BLOCK as f32; let (h, g) = (from + (self.hush - from) * k, gain + (self.gain - gain) * k);
            // the loudest moment sets how far everything is turned down, so that a crash does not tear
            let pair = [0, 1].map(|c| sum[2 * i + c] + game[2 * i + c] * h * 0.8 + y as f32); let top = pair[0].abs().max(pair[1].abs()); if top * self.shut > 0.9 { self.shut = 0.9 / top; } else { self.shut += (1. - self.shut) * 2e-5; }
            for c in 0..2 { out[2 * i + c] = (pair[c] * self.shut * g * 32000.).clamp(-32767., 32767.) as i16; }
        }
    }
    /// Adds the music. Paused, it fades out and waits where it is
    fn song(&mut self, out: &mut [f32]) {
        for o in out.chunks_exact_mut(2) {
            if self.music == [0.; 2] { return; } self.music[0] += (self.music[1] - self.music[0]).clamp(-1e-4, 1e-4);
            if self.played + 1 >= self.part.len() { self.played = 0; self.part.clear(); while let Some(Ok((turn, p))) = self.tape.as_ref().map(|t| t.try_recv()) { if turn == self.turn { self.part = p; break; } } if self.part.is_empty() { return; } }
            for c in 0..2 { o[c] += self.part[self.played + c] as f32 / 32768. * self.music[0]; } self.played += 2;
        }
    }
    fn weather(&mut self, n: f64, step: f64) -> f64 {
        // rain: high noise without its lowest part, a little uneven
        self.hiss[0] += (n - self.hiss[0]) * 0.33; self.hiss[1] += (self.hiss[0] - self.hiss[1]) * 0.046; let mut y = (self.hiss[0] - self.hiss[1]) * self.rain * 0.10 * (1. + 0.2 * (self.wave * 0.7).sin() * (self.wave * 0.23).sin());
        // thunder: the same noise, but only its low part; a near one begins with a crack, a far one only rolls
        if !self.claps.is_empty() {
            let (mut roll, mut crack) = (0., 0.); for c in &mut self.claps { c.t += step; if c.t < 0. { continue; } let near = (1200. / c.far).min(1.2); let long = 2.2 + c.far / 1500.; let beat = 0.55 + 0.45 * (c.t * 5.1 + c.seed).sin() * (c.t * 2.3 + c.seed * 1.7).sin(); roll += near.sqrt() * (1. - (-c.t * 9.).exp()) * (-c.t / long).exp() * beat; crack += (near - 0.45).max(0.) * ((-c.t * 14.).exp() + 0.5 * (-(c.t - 0.18).abs() * 30.).exp()); }
            self.low[0] += (n - self.low[0]) * 0.015; self.low[1] += (self.low[0] - self.low[1]) * 0.015; self.low[2] += (n - self.low[2]) * 0.134; y += self.low[1] * roll * 7.3 + self.low[2] * crack * 0.9; self.claps.retain(|c| c.t < 12. + c.far / 1000.);
        } (y * 0.8).tanh()
    }
}
/// The kind of engine in the table of a car, 0x550300
fn engine(k: u32) -> u32 { hash(match k { 1 => "v6", 3 => "v10", 4 => "v12", 5 => "vr6", 6 => "h4", 7 => "h6", 8 => "il4", 9 | 10 => "il5", _ => "v8" }) }
/// The ground of the game's surfaces, from WWiseCollisions.fchunk (SFAD): road, grass, gravel and so on
fn surface(kind: i32) -> u32 { if kind == -2 { return 0x3E9C273B; } match kind.max(0) & 127 { 16 | 21 | 30 | 56 => 0xA8AFEEBB, 4 | 7 => 0x5848E08E, 2 | 3 => 0xFD3D2ED9, 6 => 0x7AAB588A, 8 => 0x7FD0653A, 29 => 0x8B1541C9, 57 => 0xA0BF8BAB, _ => 0x7DD0624F } }

/// For the tests: a car alone, without a sound card. Returns the samples
pub fn trial(game: &Path, g: &Garage, model: u32, seconds: f32, city: bool, drive: &dyn Fn(f32) -> (Motion, Ears)) -> Res<(Vec<i16>, String)> {
    let s = Shared::default(); let (banks, pairs, mut news) = shared(game); { let mut q = s.scene.lock().unwrap(); q.banks = banks; q.pairs = Some(pairs); q.voices = vec![(model, Arc::new(g.voice(model)?))]; } let mut m = Mix::new(); let mut out = vec![]; let mut most = 0;
    m.city = !city; while (out.len() as f32) < seconds * RATE * 2. { let (c, e) = drive(out.len() as f32 / RATE / 2.); { let mut q = s.scene.lock().unwrap(); q.cars = vec![(9, c)]; q.ears = e; } m.hear(&s); let mut b = [0i16; BLOCK * 2]; m.fill(&mut b, 0., 1.); out.extend(b); most = most.max(m.player.count()); } news += &format!(" at most {most} at once"); Ok((out, news))
}
/// For the tests: how many songs there are and how loud the first seconds of each are, none may be silent
pub fn trial_songs(game: &Path) -> Res<(usize, u32, f64, String)> { let p = game.join("media/WWiseDefault.pck"); let l = songs(&p)?; let f = Pack::open(&p)?; let mut least = f64::MAX; for s in &l { let d = wwise::ima(&f.get(s.at + (s.size / 144 * 72) as u64, 72 * 1400)?, 2); least = least.min((d.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / d.len() as f64).sqrt()); } Ok((l.len(), l.iter().map(|s| s.seconds).sum(), least, l.iter().filter(|s| !s.artist.is_empty()).map(|s| format!("{}: {}", s.artist, s.title)).collect::<Vec<_>>().join("\n"))) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn thunder() { let mut m = Mix::new(); let run = |m: &mut Mix, k: usize| { let mut e = 0f64; let mut b = [0i16; BLOCK * 2]; for _ in 0..k { m.fill(&mut b, 0., 1.); e += b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>(); } (e / (k * BLOCK * 2) as f64).sqrt() }; assert_eq!(run(&mut m, 100), 0.); m.add(343.); let before = run(&mut m, 160); let after = run(&mut m, 172); run(&mut m, 2600); let end = run(&mut m, 10); println!("{before:.0} {after:.0} {end:.0}"); assert!(before == 0. && after > 1200. && end == 0. && m.claps.is_empty()); }
    /// The reader alone: it goes from the end of one song into the next, and throws away what was read before a skip
    #[test] fn reel_goes_on() {
        let file = std::env::temp_dir().join(format!("dsf-reel-{}.bin", std::process::id())); let block = |v: i16| { let mut b = vec![0u8; 36]; b[..2].copy_from_slice(&v.to_le_bytes()); b }; let mut all = vec![]; for v in [1000i16, 2000, 3000] { for _ in 0..600 { all.extend(block(v)); } } std::fs::write(&file, &all).unwrap();
        let s = Arc::new(Shared::default()); let song = |i: u64| Song { at: i * 21600, size: 21600, seconds: 0, artist: String::new(), title: String::new() }; *s.deck.lock().unwrap() = Deck { songs: (0..3).map(song).collect(), on: true, ..Deck::default() }; let (send, get) = sync_channel(6); let (t, f) = (s.clone(), file.clone()); let h = std::thread::spawn(move || reel(&t, &f, send));
        let mut seen: Vec<i16> = vec![]; let wait = std::time::Duration::from_secs(5); while seen.last() != Some(&3) { let k = get.recv_timeout(wait).unwrap().1[0] / 1000; if seen.last() != Some(&k) { seen.push(k); } } assert_eq!(seen, [1, 2, 3]);
        { let mut d = s.deck.lock().unwrap(); d.step(-1); } let turn = s.deck.lock().unwrap().turn; loop { let (t, p) = get.recv_timeout(wait).unwrap(); if t == turn { assert_eq!(p[0] / 1000, s.deck.lock().unwrap().now as i16 + 1); break; } } s.off.store(1, Relaxed); drop(get); h.join().unwrap(); let _ = std::fs::remove_file(file);
    }
    #[test] fn names() { assert_eq!((hash("IMPULSE"), hash("vehicle_rpm"), hash("front"), hash("rear")), (IMPULSE, RPM, 0x4B21A032, 0x99C183C7)); assert_eq!((engine(2), engine(8), surface(5), surface(4)), (0x5B770C73, 0x218871DE, 0x7DD0624F, 0x5848E08E)); }
}
