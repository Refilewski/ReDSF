//! All that is heard: the cars, tyres, wind and hits with the game's own sounds (wwise.rs), the city around, the menu; rain and thunder are made from noise on the spot.
//! What the game tells its sounds, and with which formulas, is read from Driver.exe: 0x8B2370 (engine speed, slip), 0x552920 (load, backfires), 0x553AF0 (tyres), 0x5519A0 and 0x54FD50 (bumps), 0x48E930 (hits). Files: docs/FORMATS.md, "Sounds".
//! Played by winmm.dll of Windows, elsewhere by SDL3; without a sound card nothing happens. The window only says what happens (`Scene`); a thread of its own turns it into sound.
use crate::{cars::Garage, damage::Damage, math::{add, dot, len, norm, cross, sub, V3}, pack::{f32_, u32_, u64_, Pack, Res, Source as _}, smoke::Random, system, vehicle::Vehicle, vorbis::Books, wwise::{self, *}};
#[cfg(not(target_os = "android"))] use std::ffi::c_void;
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{atomic::{AtomicU32, Ordering::Relaxed}, mpsc::{sync_channel, Receiver, SyncSender, TrySendError}, Arc, Mutex}};

#[cfg(windows)] #[repr(C)] struct Format { tag: u16, channels: u16, rate: u32, bytes: u32, block: u16, bits: u16, extra: u16 }
#[cfg(windows)] #[repr(C)] struct Header { data: *mut i16, size: u32, got: u32, user: usize, flags: u32, loops: u32, next: *mut c_void, spare: usize }
pub mod garage;
const PIECE: usize = 2; // blocks of wwise.rs in one buffer of the system
const BEAT: f32 = 1. / 30.; // the game changes its sounds 30 times a second

// events of the bank all cars share (Install/dngvehicles.sp, SSIC, VSCH), start and stop
const ROLL: [u32; 2] = [0xB1794254, 0x148FE92E]; const SKID: [u32; 2] = [0x043806F8, 0x91A0B34A]; const KNOCK: u32 = 0x6B2E752F; const WIND: [u32; 2] = [0x9000F40F, 0x34758B0D];
/// The engine and the exhaust of cars made of grains (bank HUD)
const GRAIN: [u32; 2] = [0xCFEE29BA, 0x0FFE57A9]; const AMBIENCE: u32 = 0x0E520DB1;
pub const MOVE: u32 = hash("Menu_move"); pub const SELECT: u32 = hash("Menu_select"); pub const BACK: u32 = hash("Menu_back");
/// The map of the pause menu: nearer, farther, another filter, the streets. The last one is a guess: its name speaks of a legend
pub const CHART: [u32; 4] = [hash("HUD_PauseMenu_MapZoomIn"), hash("HUD_PauseMenu_MapZoomOut"), hash("HUD_PauseMenu_Rotate_Events"), hash("HUD_PauseMenu_Legend_OnOff")];
pub const PAUSE_IN: u32 = hash("HUD_PauseMenu_Enter_Play");
pub const PAUSE_OUT: u32 = hash("HUD_PauseMenu_Exit_Play");
pub const POPUP: u32 = hash("HUD_Menu_Generic_PopUp");
/// From one car to another in the garage of the game (compared with a recording of it, 2026-12-28)
pub const SHUFFLE: u32 = hash("HUD_CursorAdd_Shuffle_OneShot");
/// The song of the main menu, a stream. The game starts it with `Mus_FrontEnd_Play` (bank Bootup); `FrontEnd_State` says which of two: `MainMenu_Light` (285233557, 3:05) in the first chapters, from the second on `MainMenu_Dark`, this one (6:08)
const THEME: u32 = 688383439;
/// Who listens: the player's own car and all the others
const PLAYER: u32 = hash("PLAYER"); const OTHERS: u32 = 0xA34E9EB1;
const FRONT_REAR: u32 = 0xD2D77B8F; const DISTRICT: [u32; 4] = [0xC34E8574, 0x78DB9AA2, 0x1EB039C1, 0xB84168CC];
const SIREN: u64 = 1 << 50; /// The sirens of a fire engine, the police and an ambulance, on and off (0x54E600). The key of the fire engine's horn: every 5 or 6 s the game gives it another number from 0 to 99 (0x54E230)
/* a helicopter, in the bank of missions */ pub const LEAVES: u32 = hash("Mis_Helicopter_Exterior_Leaving_Play"); const MISSIONS: u32 = 3290931351; const WAILS: [[u32; 2]; 4] = [[hash("Veh_FireTruck_Siren_Play"), hash("Veh_FireTruck_Siren_Stop")], WAIL, [hash("Veh_Ambulance_Siren_Play"), hash("Veh_Ambulance_Siren_Stop")], [hash("Mis_Helicopter_Exterior_Play"), hash("Mis_Helicopter_Exterior_Stop")]]; const TUNE: u32 = 0x8FEE3E5A;
const WAIL: [u32; 2] = [hash("Veh_Cop_Siren_Play"), hash("Veh_Cop_Siren_Stop")];
/// Of each kind of siren only the nearest three are heard (0x54E930, numbers at 0xDE3708)
const AT_ONCE: usize = 3;
/// Who sounds a siren: number, place, speed, which one (`cars::Info::duty`)
pub type Wail = (u64, V3, V3, u8);
/// Single sounds of the bank with everything small, by the game's own names
/// The counter of metres in a drift or a jump: on and off; a car was passed (stunts.rs)
pub const COUNT: [u32; 2] = [hash("HUD_Gen_Currency_Increase_Play"), hash("HUD_Gen_Currency_Increase_Stop")]; pub const PASSED: u32 = 0x45AE19CF;
/// The panel of the hint opens, goes away, goes away before it was open; HINT shines
pub const NOTE: [u32; 4] = [hash("HUD_Gen_HintPanel_In_Play"), hash("HUD_Gen_HintPanel_Out"), hash("HUD_Gen_HintPanel_In_Stop"), hash("HUD_Gen_HintPanel_Reminder")];
/// A gate of a mission is driven through (targetstyles.lua)
pub const CHECKPOINT: u32 = hash("HUD_Play_Checkpoint");
/// The end of a won dare: its picture, its willpower, both go away; a lost one
pub const DARE: [u32; 4] = [hash("HUD_Mission_Complete_Intro"), hash("HUD_Mission_Complete_Intro_WP"), hash("HUD_Mission_Complete_Outro"), hash("HUD_Bar_Progress_Reset")];
/// The clock of a dare: every second, and while it flashes. HUD_Online_Timer_10Seconds and _0Seconds, which the scripts play as well, are not in the sounds read here
pub const CLOCK: [u32; 2] = [hash("HUD_Gen_Timer_01_OneShot"), hash("HUD_Gen_Timer_03_OneShot")];
/// The tune while the end of a won dare is shown begins and fades out; its recording lies beside the banks
pub const TUNES: [u32; 2] = [hash("Dare_Complete_Fade_Intro"), hash("Dare_Complete_Fade_Outro")]; const TUNE_MEDIA: u32 = 0x2438D269;
/// The panel of a dare comes and goes
pub const PREVIEW: [u32; 2] = [hash("HUD_Mission_Preview_Intro"), hash("HUD_Mission_Preview_Outro")];
/// He is taken back to the open part of the city (0x54BA60)
pub const RETURNS: u32 = 0x8292AB57;
pub const SINGLE: [u32; 32] = [RETURNS, TUNES[0], TUNES[1], PREVIEW[0], PREVIEW[1], DARE[0], DARE[1], DARE[2], DARE[3], CLOCK[0], CLOCK[1], CHECKPOINT, WAIL[0], WAIL[1], SHUFFLE, hash("Veh_Cop_Siren_Warning_Oneshot"), hash("HUD_Gen_TokenPickup_OneShot"), hash("HUD_MiniMap_Open_OneShot"), hash("HUD_MiniMap_Close_OneShot"), hash("ZAP_ZapIn_OneShot"), hash("ZAP_ZapOut_OneShot"), hash("ZAP_ZapIn_Unavailable"), UP, UP_TOP, DOWN, DOWN_TOP, ALOFT[0], COUNT[0], PASSED, NOTE[0], NOTE[1], NOTE[3]];
/// Shift, from 0x54BBB0 to 0x54CC60 of Driver.exe: a step higher, to the top, lower, from the top; what is heard all the time above (it begins with ZapOut) and its end; the flight itself, louder the faster it goes
pub const UP: u32 = 0x08222E4E; pub const UP_TOP: u32 = 0x795B11BA; pub const DOWN: u32 = 0x34516EB3; pub const DOWN_TOP: u32 = 0x55F50607; const ALOFT: [u32; 2] = [0xBAD29893, 0xF1161FCF]; const FLIGHT: [u32; 2] = [0xD782C7DF, 0xB92F3BFD];
/// Its parameters: the height 0-4, a fifth of the height from 1 on, the speed and the metres above the ground (both up to 2500)
const ZOOM: [u32; 4] = [hash("ZAP_Zoom_Level"), 0xABDCACE7, 0x3D8374A2, 0x07DE8284];
const UI: u64 = 1; const CITY: u64 = 2; const SHIFT: u64 = 3; const HIT: u64 = 1 << 40; /* the sounds of the district, and somebody who shouts */ const QUARTER: u64 = 1 << 51; const SHOUT: u64 = 1 << 52;
/// The bank Pedestrian, and how many people shout at once, the nearest ones: 0x81B490 of Driver.exe
const PEOPLE: u32 = hash("Pedestrian"); /* the glass of a car bursts, and its bank (0x540060) */ const SMASH: [u32; 2] = [0xC949864D, 824618274]; const PANE: u64 = 1 << 53; const SHOUTS: usize = 3;
/// Why a driver sounds his horn. The game rolls dice for each (0x5422F0): the share of the times that he does it. Whether he does or not, the next reason counts only after 0.3 to 0.8 s, and so long is the horn
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Why { /* somebody drove into him */ Hit, /* passed by one who keeps to his side of the road */ Passed, /* by one on the wrong side */ Wrong, /* he goes round somebody, or is held up by one who cuts in: as long as it lasts and 0.4 s more (0x54FBD0) */ Dodges }
impl Why { fn share(self) -> f64 { match self { Why::Hit => 0.8, Why::Passed => 0.06, Why::Wrong => 0.8, Why::Dodges => 0.7 } } }
/// A part of the city with sounds of its own (AMBV in san_francisco.dngc): from x, z to x, z, the events that start and end them. Where two lie over each other the higher rank counts
#[derive(Clone)] struct Quarter { from: [f32; 2], to: [f32; 2], start: u32, stop: u32, rank: u8, bank: Arc<Bank> }
fn quarter(all: &[Quarter], x: f64, z: f64) -> Option<usize> { (0..all.len()).filter(|i| { let q = &all[*i]; let p = [x as f32, z as f32]; (0..2).all(|k| q.from[k] < p[k] && p[k] < q.to[k]) }).max_by_key(|i| (all[*i].rank, std::cmp::Reverse(*i))) }
/// The parts of the city and their banks, Install/WWiseAmbient.sp. Several have the same bank under another number: it is kept once
fn quarters(game: &Path, books: Option<&Books>) -> Res<Vec<Quarter>> {
    let s = Pack::open(&crate::data::map_file(game))?; let list = crate::pack::root(&s)?.iter().find(|e| e.is("GEGR")).ok_or("no GEGR")?.down(&s, &["NONR", "AMBV"])?.read(&s)?.into_owned();
    let b = Pack::open(&system::real(&game.join("Install/WWiseAmbient.sp")))?; let mut banks: Vec<Arc<Bank>> = vec![]; for e in crate::pack::root(&b)?.iter().filter(|e| e.is("AMBR")) { let mut b = Bank::read(&e.down(&b, &["NONR", "SBAK"])?.read(&b)?)?; b.ready(None, books); banks.push(Arc::new(b)); }
    let mut out: Vec<Quarter> = vec![]; for q in list.chunks_exact(32).take(128) { let (start, stop) = (u32_(q, 16), u32_(q, 20)); if start == 0 { continue; } let Some(bank) = out.iter().find(|o| o.start == start).map(|o| o.bank.clone()).or_else(|| banks.iter().find(|b| b.has(start)).cloned()) else { continue }; out.push(Quarter { from: [f32_(q, 0), f32_(q, 4)], to: [f32_(q, 8), f32_(q, 12)], start, stop, rank: q[26], bank }); }
    if out.is_empty() { return Err("no sounds of the districts".into()); } Ok(out)
}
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
#[derive(Default)] struct Scene { ears: Ears, honk: bool, cars: Vec<(u64, Motion)>, hits: Vec<(V3, f32, bool, u8)>, /* ticks of the indicator: does it light up; broken hydrants */ ticks: Vec<bool>, water: Vec<V3>, /* Shift: the height 0-4, m/s, metres */ aloft: Option<[f32; 3]>, ui: Vec<u32>, voices: Vec<(u32, Arc<Voice>)>, banks: Vec<(usize, Arc<Bank>)>, pairs: Option<Vec<Pair>>, quarters: Option<Vec<Quarter>>, horns: Vec<(u64, Why)>, /* who shouts, where, with which event */ cries: Vec<(u64, V3, u32)>, /* glass that bursts */ panes: Vec<V3>, claps: Vec<f64>, still: bool, /* police cars with the siren on: number, place, speed */ sirens: Vec<Wail> }
/// A song of the game's own music: where its samples lie in media/WWiseDefault.pck
#[derive(Clone)] pub struct Song { at: u64, size: usize, pub seconds: u32, pub artist: String, pub title: String }
/// The music player. turn: grows with every change, so that what was read for the song before is thrown away
#[derive(Clone, Default)] pub struct Deck { pub songs: Vec<Song>, pub now: usize, pub on: bool, pub mixed: bool, pub turn: u32 }
#[derive(Default)] struct Shared { deck: Mutex<Deck>, /* the song of the menu: 1 while it should play, and its samples once they are unpacked */ first: AtomicU32, theme: Mutex<Option<Arc<Vec<i16>>>>, /* the sound of a film, once from its beginning; an empty one ends it */ film: Mutex<Option<Vec<i16>>>, music: AtomicU32, rain: AtomicU32, rush: AtomicU32, gale: AtomicU32, dull: AtomicU32, /* the world is turned down by so much, and how fast: decibels and decibels a second, times 100 */ low: [AtomicU32; 2], loud: AtomicU32, off: AtomicU32, scene: Mutex<Scene>, news: Mutex<String> }
/// This start makes no sound, whatever the sliders say (`--mute`, flags.rs)
pub static MUTE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub struct Sound { s: Arc<Shared>, had: HashSet<u32>, /* for films: not to the loudspeakers, see `take` */ own: Option<Box<Mix>>, left: Vec<i16> }
impl Drop for Sound { fn drop(&mut self) { self.s.off.store(1, Relaxed); } }
impl Sound {
    pub fn deck(&self) -> Deck { self.s.deck.lock().map(|d| d.clone()).unwrap_or_default() }
    pub fn music(&self, much: f64) { self.s.music.store((much * 1000.) as u32, Relaxed); }
    /// Plays a song from its beginning
    pub fn song(&self, i: usize) { if let Ok(mut d) = self.s.deck.lock() { if i < d.songs.len() { (d.now, d.on, d.turn) = (i, true, d.turn + 1); } } self.calm(); }
    /// The next song or the one before
    pub fn skip(&self, by: i32) { if let Ok(mut d) = self.s.deck.lock() { d.step(by); d.on = !d.songs.is_empty(); } self.calm(); }
    pub fn pause(&self) { if let Ok(mut d) = self.s.deck.lock() { d.on = !d.on && !d.songs.is_empty(); } self.calm(); }
    /// The song of the main menu, over and over, in place of the songs of free driving. It takes a second to unpack, on a thread of its own
    pub fn theme(&self, game: &Path) {
        self.s.first.store(1, Relaxed); let (s, game) = (self.s.clone(), game.to_path_buf()); std::thread::spawn(move || match theme(&game) { Ok(t) => if s.first.load(Relaxed) == 1 { if let Ok(mut q) = s.theme.lock() { *q = Some(Arc::new(t)); } }, Err(e) => { s.first.store(0, Relaxed); crate::log::note(&format!("the song of the menu: {e}")); } });
    }
    /// The sound of a film in front of the menu, left and right in turn; an empty one ends it
    pub fn film(&self, all: Vec<i16>) { if let Ok(mut f) = self.s.film.lock() { *f = Some(all); } }
    /// Driving begins, or the player chose a song: the one of the menu fades out
    pub fn calm(&self) { self.s.first.store(0, Relaxed); }
    pub fn mixed(&self) { if let Ok(mut d) = self.s.deck.lock() { d.mixed = !d.mixed; } }
    /// Goes on as it was when the program ended: does it play, which song, in random order. The songs themselves may come later
    pub fn resume(&self, (on, now, mixed): (bool, usize, bool)) { if let Ok(mut d) = self.s.deck.lock() { (d.on, d.now, d.mixed, d.turn) = (on, now, mixed, d.turn + 1); } }
    /// Starts the sound; the game's banks come a moment later, from a thread of their own
    pub fn new(game: &Path, loud: f64) -> Sound {
        let s = Arc::new(Shared::default()); s.loud.store(if MUTE.load(Relaxed) { 0 } else { (loud * 1000.) as u32 }, Relaxed); let (t, u, game) = (s.clone(), s.clone(), game.to_path_buf()); let (send, tape) = sync_channel(6); std::thread::spawn(move || play(&t, tape)); let (t, file) = (s.clone(), game.join("media/WWiseDefault.pck")); std::thread::spawn(move || if let Ok(l) = songs(&file) { if let Ok(mut d) = t.deck.lock() { if d.now >= l.len() { d.now = 0; } d.songs = l; } reel(&t, &file, send); });
        std::thread::spawn(move || { let (banks, pairs, quarters, news) = shared(&game); if let Ok(mut q) = u.scene.lock() { q.banks = banks; q.pairs = Some(pairs); q.quarters = Some(quarters); } if let Ok(mut n) = u.news.lock() { *n = news; } }); Sound { s, had: HashSet::new(), own: None, left: vec![] }
    }
    /// One that only gives its samples. The game's songs stay out of it
    pub fn quiet(game: &Path) -> Sound { let s = Arc::new(Shared::default()); s.loud.store(1000, Relaxed); let (banks, pairs, quarters, news) = shared(game); { let mut q = s.scene.lock().unwrap(); q.banks = banks; q.pairs = Some(pairs); q.quarters = Some(quarters); } if let Ok(mut n) = s.news.lock() { *n = news; } Sound { s, had: HashSet::new(), own: Some(Box::new(Mix::new())), left: vec![] } }
    /// The next n samples (left and right count as one) of a quiet one, RATE in a second
    pub fn take(&mut self, n: usize) -> Vec<i16> {
        let Some(m) = &mut self.own else { return vec![] }; while self.left.len() < n * 2 { m.hear(&self.s); let mut b = [0i16; BLOCK * 2]; m.fill(&mut b, self.s.rain.load(Relaxed) as f64 / 1000., self.s.loud.load(Relaxed) as f32 / 1000.); self.left.extend(b); } self.left.drain(..n * 2).collect()
    }
    /// How loud the rain is, 0-1
    pub fn rain(&self, much: f64) { self.s.rain.store((much * 1000.) as u32, Relaxed); }
    /// How loud the wind howls, 0-1
    pub fn rush(&self, much: f64) { self.s.rush.store((much * 1000.) as u32, Relaxed); }
    /// Everything of the world that is no music and no button: so many decibels down, and in how many seconds
    pub fn lower(&self, db: f64, rate: f64) { self.s.low[1].store((rate * 100.) as u32, Relaxed); self.s.low[0].store((db * 100.) as u32, Relaxed); }
    /// Shift: how far away the street sounds, 0-1
    pub fn dull(&self, much: f64) { self.s.dull.store((much * 1000.) as u32, Relaxed); }
    pub fn gale(&self, much: f64) { self.s.gale.store((much * 1000.) as u32, Relaxed); }
    /// A lightning so many metres away: heard later, 343 m each second
    pub fn thunder(&self, far: f64) { self.tell(|s| s.claps.push(far)); }
    pub fn loud(&self, much: f64) { self.s.loud.store(if MUTE.load(Relaxed) { 0 } else { (much * 1000.) as u32 }, Relaxed); }
    fn tell(&self, f: impl FnOnce(&mut Scene)) { if let Ok(mut s) = self.s.scene.lock() { f(&mut s); } }
    pub fn ui(&self, event: u32) { self.tell(|s| if s.ui.len() < 8 { s.ui.push(event); }); }
    /// prop: the material of a thing on the street, 0 if it was none. A car hits it, or (car false) it falls on the ground
    pub fn hit(&self, at: V3, how: f64, car: bool, prop: u8) { self.tell(|s| if s.hits.len() < 16 { s.hits.push((at, how as f32, car, prop)); }); }
    /// The glass of a car bursts
    pub fn glass(&self, at: V3) { self.tell(|s| if s.panes.len() < 8 { s.panes.push(at); }); }
    /// The relay of the indicators. No such sound was found in the game's banks: ours
    pub fn tick(&self, on: bool) { self.tell(|s| if s.ticks.len() < 4 { s.ticks.push(on); }); }
    /// Where water shoots out of the ground now
    pub fn water(&self, at: Vec<V3>) { self.tell(|s| s.water = at); }
    /// Shift: the height 0-4, how fast it flies [m/s], metres above the ground. None: in a car
    pub fn aloft(&self, how: Option<[f32; 3]>) { self.tell(|s| s.aloft = how); }
    pub fn sirens(&self, all: Vec<Wail>) { self.tell(|s| s.sirens = all); }
    /// The horn of the player's car sounds as long as the key is held (0x5516A0)
    pub fn honk(&self, on: bool) { self.tell(|s| s.honk = on); }
    /// A driver may sound his horn: he does it as often as the game's drivers do
    pub fn horn(&self, car: u64, why: Why) { self.tell(|s| if s.horns.len() < 16 { s.horns.push((car, why)); }); }
    /// Somebody on the street shouts: number, place, the event of his voice
    pub fn cry(&self, who: u64, at: V3, event: u32) { self.tell(|s| if s.cries.len() < 16 { s.cries.push((who, at, event)); }); }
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
fn shared(game: &Path) -> (Vec<(usize, Arc<Bank>)>, Vec<Pair>, Vec<Quarter>, String) {
    let (mut out, mut pairs, mut news) = (vec![], vec![], vec![]); let file = |f: &str| -> PathBuf { crate::system::real(&game.join(f)) }; let books = crate::bundle::read(&file("Driver.exe")).map_err(|e| e.to_string()).and_then(Books::read); if let Err(e) = &books { news.push(format!("Driver.exe: {e}")); } let books = books.ok();
    match Garage::common_voice(&file("Install/dngvehicles.sp")).and_then(|b| Bank::read(&b)) { Ok(mut b) => { b.ready(None, None); out.push((1, Arc::new(b))); } Err(e) => news.push(e) }
    match package(&file("media/WWiseDefault.pck"), &[1355168291, 646625284]) { Ok(b) => { for (i, mut b) in b.into_iter().enumerate() { let mut want = vec![AMBIENCE, MOVE, SELECT, BACK, PAUSE_IN, PAUSE_OUT, POPUP, GRAIN[0], GRAIN[1]]; want.extend(CHART); want.extend(SINGLE); want.extend(garage::EVENTS); want.extend(WAILS.into_iter().flatten()); want.extend([ALOFT[1], FLIGHT[0], COUNT[1], NOTE[2]]); if i == 1 { match beside(&file("media/WWiseDefault.pck"), TUNE_MEDIA) { Ok(t) => b.add(TUNE_MEDIA, t), Err(e) => news.push(format!("the tune of a won dare: {e}")) } } let bad = b.ready(if i == 1 { Some(&want) } else { None }, books.as_ref()); if bad > 0 { news.push(format!("{bad} sounds could not be read")); } out.push((if i == 0 { 0 } else { 2 }, Arc::new(b))); } } Err(e) => news.push(e) }
    match hits(&file("media/WWiseCollisions.fchunk")) { Ok((mut b, p)) => { b.ready(None, books.as_ref()); out.push((3, Arc::new(b))); pairs = p; } Err(e) => news.push(e) }
    match package(&file("media/WWiseDefault.pck"), &[PEOPLE]) { Ok(b) => for mut b in b { let bad = b.ready(None, books.as_ref()); if bad > 0 { news.push(format!("{bad} voices could not be read")); } out.push((4, Arc::new(b))); }, Err(e) => news.push(e) }
    match package(&file("media/WWiseDefault.pck"), &[SMASH[1]]) { Ok(b) => for mut b in b { let bad = b.ready(Some(&[SMASH[0]]), books.as_ref()); if bad > 0 { news.push(format!("{bad} sounds of glass could not be read")); } out.push((1000, Arc::new(b))); }, Err(e) => news.push(e) } // 5 to 7 are the districts, from 8 on the cars
    match package(&file("media/WWiseDefault.pck"), &[MISSIONS]) { Ok(b) => for mut b in b { let bad = b.ready(Some(&[WAILS[3][0], LEAVES]), books.as_ref()); if bad > 0 { news.push(format!("{bad} sounds of the helicopter could not be read")); } out.push((1001, Arc::new(b))); }, Err(e) => news.push(e) }
    let quarters = quarters(game, books.as_ref()).unwrap_or_else(|e| { news.push(e); vec![] }); (out, pairs, quarters, news.join("; "))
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
/// A recording that stands in the package by itself, not in a bank
fn beside(file: &Path, id: u32) -> Res<Vec<u8>> {
    let s = Pack::open(file)?; let h = s.get(0, 24)?; let t = s.get(24 + u32_(&h, 12) as u64 + u32_(&h, 16) as u64, u32_(&h, 20) as usize)?;
    let e = t[4..].chunks_exact(24).find(|e| u32_(e, 0) == id).ok_or("not in the package")?; Ok(s.get(u32_(e, 16) as u64 * u32_(e, 4) as u64, u32_(e, 8) as usize)?.to_vec())
}
/// The song of the main menu, unpacked: about 65 MB, only while the first screen is there
pub fn theme(game: &Path) -> Res<Vec<i16>> {
    let file = |f: &str| system::real(&game.join(f)); let books = Books::read(crate::bundle::read(&file("Driver.exe")).map_err(|e| e.to_string())?)?;
    match wwise::whole(&beside(&file("media/WWiseDefault.pck"), THEME)?, &books)? { (rate, 2, d) if rate == RATE && !d.is_empty() => Ok(d), (rate, ch, _) => Err(format!("{ch} channels, {rate} samples a second")) }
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

#[cfg(windows)] fn play(s: &Shared, tape: Receiver<(u32, Vec<i16>)>) {
    unsafe {
        let Ok(lib) = system::Library::open("winmm.dll".as_ref(), system::Reach::System) else { return }; let (open, ready, write, close) = (lib.get(c"waveOutOpen"), lib.get(c"waveOutPrepareHeader"), lib.get(c"waveOutWrite"), lib.get(c"waveOutReset")); if [open, ready, write, close].iter().any(|p| p.is_null()) { return; }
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

/// Everywhere else SDL3 plays it (SDL_audio.h of 3.x): it is given sound as long as less than the same six pieces wait
#[cfg(not(any(windows, target_os = "android")))] fn play(s: &Shared, tape: Receiver<(u32, Vec<i16>)>) {
    let Some(lib) = system::sdl() else { crate::log!("no SDL3: no sound"); return }; let get = [c"SDL_InitSubSystem", c"SDL_OpenAudioDeviceStream", c"SDL_ResumeAudioStreamDevice", c"SDL_GetAudioStreamQueued", c"SDL_PutAudioStreamData", c"SDL_DestroyAudioStream"].map(|n| lib.get(n)); if get.iter().any(|f| f.is_null()) { crate::log!("this SDL3 is too old: no sound"); return; }
    // SAFETY: the signatures and SDL_AudioSpec are those of SDL_init.h and SDL_audio.h
    unsafe {
        use std::mem::transmute as to; let begin: unsafe extern "C" fn(u32) -> bool = to(get[0]); let open: unsafe extern "C" fn(u32, *const [i32; 3], *const c_void, *const c_void) -> *mut c_void = to(get[1]); let go: unsafe extern "C" fn(*mut c_void) -> bool = to(get[2]); let waits: unsafe extern "C" fn(*mut c_void) -> i32 = to(get[3]); let give: unsafe extern "C" fn(*mut c_void, *const i16, i32) -> bool = to(get[4]); let close: unsafe extern "C" fn(*mut c_void) = to(get[5]);
        if !{ let _one = system::SDL_STARTS.lock().unwrap_or_else(|e| e.into_inner()); begin(0x10) } { crate::log!("SDL: no sound"); return; } let form = [if cfg!(target_endian = "big") { 0x9010 } else { 0x8010 }, 2, RATE as i32]; let h = open(!0, &form, std::ptr::null(), std::ptr::null()); if h.is_null() || !go(h) { crate::log!("SDL: no sound card"); return; } // 16 bits, two sides; the usual output of the system
        let mut data = vec![0i16; BLOCK * PIECE * 2]; let size = data.len() as i32 * 2; let mut mix = Mix::new(); mix.tape = Some(tape);
        while s.off.load(Relaxed) == 0 { while (0..size * 5).contains(&waits(h)) { mix.hear(s); for out in data.chunks_exact_mut(BLOCK * 2) { mix.fill(out, s.rain.load(Relaxed) as f64 / 1000., s.loud.load(Relaxed) as f32 / 1000.); } if !give(h, data.as_ptr(), size) { break; } } std::thread::sleep(std::time::Duration::from_millis(3)); } close(h);
    }
}

/// On a phone AAudio plays it. While another app is on the screen nothing is worked out and nothing is heard; pulled out headphones: it is opened again
#[cfg(target_os = "android")] fn play(s: &Shared, tape: Receiver<(u32, Vec<i16>)>) {
    use system::phone::{Out, AWAY}; let mut data = vec![0i16; BLOCK * PIECE * 2]; let mut mix = Mix::new(); mix.tape = Some(tape); let mut out: Option<Out> = None; let mut told = false; let nap = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
    while s.off.load(Relaxed) == 0 {
        let Some(o) = &out else { match Out::open(RATE as i32, (BLOCK * PIECE * 6) as i32) { Ok(o) => { out = Some(o); told = false; } Err(e) => { if !std::mem::replace(&mut told, true) { crate::log!("AAudio: no sound ({e})"); } nap(500); } } continue };
        if AWAY.load(Relaxed) { o.rest(); while AWAY.load(Relaxed) && s.off.load(Relaxed) == 0 { nap(50); } o.go_on(); }
        mix.hear(s); for b in data.chunks_exact_mut(BLOCK * 2) { mix.fill(b, s.rain.load(Relaxed) as f64 / 1000., s.loud.load(Relaxed) as f32 / 1000.); } if let Err(e) = o.write(&data) { crate::log::note(&format!("AAudio: opened again ({e})")); out = None; }
    }
}

/// One car as it is heard. load: how hard the engine pulls (it grows slowly and falls at once); popping: the gas has been let go, wait: until the next pop
struct Heard { model: u32, load: f32, idle: f32, was: f32, blown: bool, popping: bool, wait: f32, gear: i32, press: [f32; 2], knock: [f32; 2], rub: f32, grain: bool }
/// One thunder: seconds since it began (below 0: the sound is still on its way), metres from it
struct Clap { t: f64, far: f64, seed: f64 }
struct Mix { /* the sound of a film and how much of it was heard */ film: (Vec<i16>, usize), /* how dull the street sounds: wanted, now, and the filter of both sides */ dull: [f32; 4], /* decibels down: wanted, now, how many a second */ world: [f32; 3], /* the howling wind: how loud it should be and is, its filter */ gale: [f64; 2], howl: [f64; 4], /* the hiss of the boost: wanted, now, filter */ rush: [f64; 4], /* seconds since the last tick, does the lamp light up */ tick: (f64, bool), jets: Vec<V3>, /* Shift: now, and is it heard, does it fly */ aloft: (Option<[f32; 3]>, bool, bool), /* how loud the water is left and right, its filters */ flood: [f64; 2], froth: [f64; 3], rnd: Random, claps: Vec<Clap>, rain: f64, low: [f64; 4], hiss: [f64; 2], wave: f64, player: Player, voices: HashMap<u32, Arc<Voice>>, heard: HashMap<u64, Heard>, pairs: Vec<Pair>, cars: Vec<(u64, Motion)>, sirens: Vec<Wail>, wails: Vec<(u64, u8, f32)>, /* the player's horn: wanted, sounding in which car */ honk: (bool, Option<u32>), quarters: Vec<Quarter>, /* the one that is heard, and the place of its bank */ quarter: (Option<usize>, usize), /* drivers who have had a reason for their horn: seconds left, and does it sound */ horns: HashMap<u64, (f32, bool)>, cries: Vec<u64>, ears: Ears, still: bool, hush: f32, beat: f32, city: bool, next: u64, shut: f32, gain: f32, /* the music: what was read, how far it is played, how loud it is and should be */ tape: Option<Receiver<(u32, Vec<i16>)>>, part: Vec<i16>, played: usize, turn: u32, music: [f32; 2], /* the song of the menu, where it is, how loud it is and should be */ theme: Option<Arc<Vec<i16>>>, at: usize, tune: [f32; 2] }
impl Mix {
    fn new() -> Mix { let mut player = Player::new(); player.emitters.insert(UI, Emitter::default()); Mix { film: (vec![], 0), dull: [0.; 4], world: [0., 0., 1.], rush: [0.; 4], gale: [0.; 2], howl: [0.; 4], tick: (9., false), jets: vec![], aloft: (None, false, false), flood: [0.; 2], froth: [0.; 3], rnd: Random(0x9E3779B97F4A7C15), claps: vec![], rain: 0., low: [0.; 4], hiss: [0.; 2], wave: 0., player, voices: HashMap::new(), heard: HashMap::new(), pairs: vec![], cars: vec![], sirens: vec![], wails: vec![], honk: (false, None), quarters: vec![], quarter: (None, 0), horns: HashMap::new(), cries: vec![], ears: Ears::default(), still: true, hush: 0., beat: 0., city: false, next: HIT, shut: 1., gain: 1., tape: None, part: vec![], played: 0, turn: 0, music: [0.; 2], theme: None, at: 0, tune: [0.; 2] } }
    fn add(&mut self, far: f64) { let seed = self.rnd.next() * 100.; if self.claps.len() < 4 { self.claps.push(Clap { t: -far / 343., far, seed }); } }
    /// Takes the news from the window
    fn hear(&mut self, s: &Shared) {
        if let Some(f) = s.film.lock().ok().and_then(|mut f| f.take()) { self.film = (f, 0); }
        if let Ok(d) = s.deck.lock() { let first = s.first.load(Relaxed) == 1; let much = s.music.load(Relaxed) as f32 / 1000.; if first && self.theme.is_none() { self.theme = s.theme.lock().ok().and_then(|mut t| t.take()); self.at = 0; } self.tune[1] = if first { much } else { 0. }; if !first && self.tune[0] == 0. { self.theme = None; } self.music[1] = if d.on && !first && self.theme.is_none() { much } else { 0. }; if d.turn != self.turn { self.turn = d.turn; self.part.clear(); self.played = 0; } }
        let Ok(mut q) = s.scene.lock() else { return }; for (i, b) in q.banks.drain(..) { self.player.bank(i, Some(b)); } if let Some(p) = q.pairs.take() { self.pairs = p; } if let Some(p) = q.quarters.take() { self.quarters = p; } for (id, v) in q.voices.drain(..) { self.player.bank(8 + id as usize, Some(v.bank.clone())); self.voices.insert(id, v); }
        self.cars.clone_from(&q.cars); self.ears = q.ears; self.still = q.still; self.dull[0] = s.dull.load(Relaxed) as f32 / 1000.; (self.world[0], self.world[2]) = (s.low[0].load(Relaxed) as f32 / 100., s.low[1].load(Relaxed) as f32 / 100.); self.gale[0] = s.gale.load(Relaxed) as f64 / 1000.; self.rush[0] = s.rush.load(Relaxed) as f64 / 1000.; for on in q.ticks.drain(..) { self.tick = (0., on); } self.jets.clone_from(&q.water); self.aloft.0 = q.aloft; self.sirens.clone_from(&q.sirens); self.honk.0 = q.honk; let panes = std::mem::take(&mut q.panes); let (hits, ui, claps, horns, cries) = (std::mem::take(&mut q.hits), std::mem::take(&mut q.ui), std::mem::take(&mut q.claps), std::mem::take(&mut q.horns), std::mem::take(&mut q.cries)); drop(q);
        for far in claps { self.add(far); } for e in ui { self.player.event(UI, e, false, &mut self.rnd); } for h in hits { self.hit(h.0, h.1, h.2, h.3); } for at in panes { self.next += 1; let id = PANE | self.next & 0xFFFF_FFFF; let (p, _) = self.place(at, [0.; 3]); self.player.emitters.insert(id, Emitter { at: Some(p), ..Emitter::default() }); self.player.event(id, SMASH[0], false, &mut self.rnd); self.player.drop_later(id); }
for (id, why) in horns { self.horn(id, why); } self.shout(cries);
    }
    fn horn(&mut self, id: u64, why: Why) {
        if let Some(h) = self.horns.get_mut(&id) { if why == Why::Dodges { h.0 = h.0.max(0.4); } return; } let Some(v) = self.heard.get(&id).and_then(|h| self.voices.get(&h.model)) else { return }; let long = if why == Why::Dodges { 0.4 } else { 0.3 + 0.5 * self.rnd.next() as f32 }; let on = self.rnd.next() < why.share(); let e = v.head[0x54 / 4];
        if on { self.player.event(id * 4 + 1, e, false, &mut self.rnd); } self.horns.insert(id, (long, on));
    }
    /// The nearest few of those who want to shout, while no more than SHOUTS are heard at once
    fn shout(&mut self, mut all: Vec<(u64, V3, u32)>) {
        self.cries.retain(|c| self.player.emitters.contains_key(c)); if all.is_empty() || self.still { return; } let far = |p: &V3| len(add(*p, self.ears.at, -1.)); all.sort_by(|a, b| far(&a.1).total_cmp(&far(&b.1)));
        for (who, at, e) in all { if self.cries.len() >= SHOUTS { break; } let id = SHOUT | who & 0xFFFF_FFFF; if self.cries.contains(&id) || !self.player.knows(e) { continue; } let (p, _) = self.place(at, [0.; 3]); self.player.emitters.insert(id, Emitter { at: Some(p), ..Emitter::default() }); self.player.event(id, e, false, &mut self.rnd); self.player.drop_later(id); self.cries.push(id); }
    }
    /// The sounds of the part of the city where the ears are: 0x53B7D0. When it changes, the ones of the old part end and those of the new begin
    fn quarter(&mut self) {
        let now = quarter(&self.quarters, self.ears.at[0], self.ears.at[2]); let (was, slot) = self.quarter; let start = |i: Option<usize>| i.map(|i| self.quarters[i].start); if start(now) == start(was) { return; }
        self.player.emitters.entry(QUARTER).or_default(); if let Some(i) = was { let e = self.quarters[i].stop; self.player.event(QUARTER, e, false, &mut self.rnd); }
        let slot = (slot + 1) % 3; if let Some(i) = now { let q = self.quarters[i].clone(); self.player.bank(5 + slot, Some(q.bank)); self.player.event(QUARTER, q.start, true, &mut self.rnd); } self.quarter = (now, slot);
    }
    /// A place in the city as seen by the ears: right, up, ahead; and how fast it comes closer
    fn place(&self, at: V3, vel: V3) -> ([f32; 3], f32) { let e = &self.ears; let d = add(at, e.at, -1.); let ahead = norm(e.ahead); let right = norm(cross(ahead, [0., 1., 0.])); let far = len(d).max(0.1); ([dot(d, right) as f32, d[1] as f32, dot(d, ahead) as f32], (-dot(add(vel, e.vel, -1.), d) / far) as f32) }
    /// How fast something moves against the ears, m/s
    fn passing(&self, vel: V3) -> f32 { len(add(vel, self.ears.vel, -1.)) as f32 }
    fn event_for(&self, other: u64, how: f32, rubs: bool) -> Option<u32> { self.pairs.iter().find(|p| p.rubs == rubs && (p.a & CAR != 0 && p.b & other != 0 || p.b & CAR != 0 && p.a & other != 0) && how >= p.least && how <= p.most).map(|p| p.event) }
    fn hit(&mut self, at: V3, how: f32, car: bool, prop: u8) {
        let how = how.min(64000.); let with = if car { CAR } else { WORLD }; let known = (1..64).contains(&prop).then(|| 1u64 << prop).and_then(|k| self.pairs.iter().find(|p| !p.rubs && (p.a & with != 0 && p.b & k != 0 || p.b & with != 0 && p.a & k != 0) && how >= p.least && how <= p.most).map(|p| p.event));
        if prop > 0 && known.is_none() && !car { return; } let Some(e) = known.or_else(|| self.event_for(with, how, false)) else { return }; self.next += 1; let (place, _) = self.place(at, [0.; 3]);
        self.player.emitters.insert(self.next, Emitter { at: Some(place), values: [(IMPULSE, how)].into(), ..Emitter::default() }); self.player.event(self.next, e, false, &mut self.rnd); self.player.drop_later(self.next);
    }
    /// Shift: the city itself sounds different from higher up, too
    fn above(&mut self) {
        let (now, was, flew) = self.aloft; let [zoom, fast, high] = now.unwrap_or_default(); self.player.globals.extend([(ZOOM[0], zoom), (ZOOM[1], if now.is_some() { (zoom + 1.) / 5. } else { 0. }), (ZOOM[2], fast.min(2500.)), (ZOOM[3], high.clamp(0., 2500.))]);
        if now.is_none() && !was { return; } let flies = now.is_some() && fast > 0.8; self.player.emitters.entry(SHIFT).or_default(); let mut post = |e: u32, hold: bool| self.player.event(SHIFT, e, hold, &mut self.rnd);
        if now.is_some() && !was { post(ALOFT[0], false); } if flies && !flew { post(FLIGHT[0], true); } if !flies && flew { post(FLIGHT[1], false); } if now.is_none() { post(ALOFT[1], false); } self.aloft = (now, now.is_some(), flies);
    }
    /// 30 times a second: what the cars do becomes numbers and events
    fn beat(&mut self) {
        self.above(); self.quarter();
        let over: Vec<(u64, bool)> = self.horns.iter_mut().filter_map(|(id, h)| { h.0 -= BEAT; (h.0 <= 0.).then_some((*id, h.1)) }).collect(); for (id, on) in over { self.horns.remove(&id); if let (true, Some(v)) = (on, self.heard.get(&id).and_then(|h| self.voices.get(&h.model))) { let e = v.head[0x5C / 4]; self.player.event(id * 4 + 1, e, false, &mut self.rnd); } }
        let cars = std::mem::take(&mut self.cars); let gone: Vec<u64> = self.heard.iter().filter(|h| !cars.iter().any(|c| c.0 == *h.0 && c.1.model == h.1.model)).map(|h| *h.0).collect(); for id in gone { self.heard.remove(&id); for k in 0..3 { self.player.drop(id * 4 + k); } }
        for (i, (id, m)) in cars.iter().enumerate() {
            let own = i == 0; let Some(v) = self.voices.get(&m.model).cloned() else { continue }; let id = *id; let [a, b, c] = [id * 4, id * 4 + 1, id * 4 + 2]; let ear = [hash("Chase"), hash("Bonnet"), hash("Bumper")][self.ears.inside.min(2)]; let mut post: Vec<(u64, u32, bool)> = vec![];
            if !self.heard.contains_key(&id) { if self.player.busy(a) || self.player.busy(b) { continue; } }
            let first = !self.heard.contains_key(&id); let n = if own { PLAYER } else { OTHERS };
            for (k, e) in [a, b, c].into_iter().enumerate() { let at = add(m.at, m.ahead, [m.nose, m.tail, 0.][k]); let ((p, near), pass) = (self.place(at, m.vel), self.passing(m.vel)); let inside = own && self.ears.inside > 0; let e = self.player.emitters.entry(e).or_default(); e.at = Some(if inside { [0., 0., if k == 1 { -1.5 } else { 1. }] } else { p }); (e.nearing, e.passing) = if own { (0., 0.) } else { (near, pass) };
                if first { e.grains = if k < 2 { v.grains[k].clone() } else { None }; e.switches.extend([(WHOSE, n), (FRONT_REAR, if k == 1 { hash("rear") } else { hash("front") }), (ENGINE, engine(v.head[0x4C / 4]))]); } e.switches.insert(CAMERA, if own { ear } else { hash("Chase") }); }
            let h = self.heard.entry(id).or_insert(Heard { model: m.model, load: 0., idle: 0., was: -1., blown: false, popping: false, wait: 0., gear: m.gear, press: m.press, knock: [0.; 2], rub: 0., grain: v.granular() }); let e = |o: usize| v.head[o / 4]; let ef = |o: usize| f32::from_bits(v.head[o / 4]);
            if first {
                if h.grain { post.extend([(a, GRAIN[0], true), (b, GRAIN[1], true)]); } else { post.extend([(a, e(0x04), true), (b, e(0x0C), true)]); }
                // the player's car: 0x5535C0; any other one: 0x551E20, with the air that is heard when two cars pass each other
                if own { post.extend([(a, e(0x24), true), (a, e(0x34), true), (a, e(0x68), true), (a, ROLL[0], true), (a, if e(0x7C) != 0 { e(0x7C) } else { WIND[0] }, true), (b, SKID[0], true)]); } else { post.push((a, e(0x44), true)); } post.push((a, SKID[0], true));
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
        let mut near: Vec<&Wail> = self.sirens.iter().filter(|w| (1..5).contains(&w.3)).collect(); near.sort_by(|a, b| len(sub(a.1, self.ears.at)).total_cmp(&len(sub(b.1, self.ears.at)))); let mut n = [0; 5]; near.retain(|w| { n[w.3 as usize] += 1; n[w.3 as usize] <= AT_ONCE }); let on: Vec<_> = near.into_iter().map(|(id, at, vel, duty)| (SIREN | id, self.place(*at, *vel), self.passing(*vel), *duty)).collect(); for w in std::mem::take(&mut self.wails) { if on.iter().any(|q| (q.0, q.3) == (w.0, w.1)) { self.wails.push(w); } else { self.player.event(w.0, WAILS[w.1 as usize - 1][1], false, &mut self.rnd); self.player.drop(w.0); } }
        for (id, (at, nearing), passing, duty) in on { let e = self.player.emitters.entry(id).or_default(); (e.at, e.nearing, e.passing) = (Some(at), nearing, passing); if let Some(w) = self.wails.iter_mut().find(|w| w.0 == id) { w.2 -= BEAT; if w.2 < 0. { w.2 = 5. + (self.rnd.next() * 2.).floor() as f32; if duty == 1 { e.values.insert(TUNE, (self.rnd.next() * 100.).floor() as f32); } } } else { self.wails.push((id, duty, 5. + (self.rnd.next() * 2.).floor() as f32)); self.player.event(id, WAILS[duty as usize - 1][0], true, &mut self.rnd); } }
        // the player's horn: an event of its own, one long sound; the drivers of the traffic have another, which also gives short ones (0x5422F0)
        let mine = self.heard.get(&1).map(|h| h.model); let want = mine.filter(|_| self.honk.0); if want != self.honk.1 { if let Some(v) = self.honk.1.filter(|m| Some(*m) == mine).and_then(|m| self.voices.get(&m)) { let e = v.head[0x5C / 4]; self.player.event(5, e, false, &mut self.rnd); } if let Some(v) = want.and_then(|m| self.voices.get(&m)) { let e = v.head[0x58 / 4]; self.player.event(5, e, false, &mut self.rnd); } self.honk.1 = want; }
        // the city: the four kinds are the game's, where each of them plays is a guess
        if self.player.knows(AMBIENCE) { let p = self.ears.at; let far = (p[0] + 400.).hypot(p[2] - 2000.); let kind = if p[0] < -3300. && p[2] < -1500. { 3 } else if far < 1300. { 0 } else if far < 3200. { 1 } else { 2 }; let e = self.player.emitters.entry(CITY).or_default(); e.switches.insert(PLACE, DISTRICT[kind]); e.values.extend([(0x798F9FB1, 0.), (0x5201E4BD, 0.)]); if !self.city { self.city = true; self.player.event(CITY, AMBIENCE, true, &mut self.rnd); } }
    }
    fn fill(&mut self, out: &mut [i16], rain: f64, loud: f32) {
        let mut sum = [0f32; BLOCK * 2]; let mut game = [0f32; BLOCK * 2]; let from = self.hush; let goal: f32 = if self.still || self.cars.is_empty() { 0. } else { 1. }; self.hush += (goal - self.hush).clamp(-0.04, 0.04);
        if self.hush > 0. { self.beat += BLOCK as f32 / RATE; if self.beat >= BEAT { self.beat = (self.beat - BEAT).min(BEAT); self.beat(); } } self.player.fill(&mut game, &mut sum, UI, (SHIFT, self.hush), self.hush > 0. || from > 0., &mut self.rnd);
        if self.world != [0., 0., self.world[2]] { let db = |d: f32| 10f32.powf(-d / 20.); let was = self.world[1]; let most = self.world[2] * BLOCK as f32 / RATE; self.world[1] += (self.world[0] - was).clamp(-most, most); let (a, b) = (db(was), db(self.world[1])); for i in 0..BLOCK { let k = a + (b - a) * i as f32 / BLOCK as f32; game[2 * i] *= k; game[2 * i + 1] *= k; } }
        self.menu_song(&mut sum); self.song(&mut sum); let gain = self.gain; self.gain += (loud - self.gain).clamp(-0.05, 0.05);
        let mut flood = [0f64; 2]; for j in &self.jets { let (p, _) = self.place(*j, [0.; 3]); let far = (p[0].hypot(p[2]).hypot(p[1]) as f64).max(1.); let side = p[0] as f64 / far * 0.6; let much = 0.30 / (1. + (far / 7.).powi(2)); flood[0] += much * (1. - side); flood[1] += much * (1. + side); }
        for i in 0..BLOCK {
            let n = self.rnd.next() * 2. - 1.; let step = 1. / RATE as f64; self.rain += (rain - self.rain) * 5e-5; self.wave += step; let mut y = 0.;
            if self.rain > 1e-4 || !self.claps.is_empty() { y = self.weather(n, step); } let k = i as f32 / BLOCK as f32; let (h, g) = (from + (self.hush - from) * k, gain + (self.gain - gain) * k);
            let mut wet = [0f64; 2]; for c in 0..2 { self.flood[c] += (flood[c] - self.flood[c]) * 1e-4; }
            if self.flood[0] + self.flood[1] > 1e-4 { let q = &mut self.froth; q[0] += (n - q[0]) * 0.42; q[1] += (q[0] - q[1]) * 0.02; q[2] += (n - q[2]) * 0.03; let s = (q[0] - q[1]) * (0.8 + 0.2 * (self.wave * 11.).sin() * (self.wave * 3.7).sin()) + q[2] * 0.9; wet = self.flood.map(|k| k * s); }
            self.gale[1] += (self.gale[0] - self.gale[1]) * 3e-5; if self.gale[1] > 1e-4 { // two whistling notes in the noise that wander up and down
                let t = self.wave; let q = &mut self.howl; let gust = 0.55 + 0.45 * (t * 0.43).sin() * (t * 0.17 + 1.).sin(); for (k, f) in [(0, 260. + 150. * (t * 0.31).sin() + 90. * gust), (2, 520. + 210. * (t * 0.23 + 2.).sin())] { let w = 6.283 * f * step; q[k] += w * q[k + 1]; q[k + 1] += w * (n * 0.30 - q[k] - 0.16 * q[k + 1]); }
                let s = (q[1] * 0.75 + q[3] * 0.35) * gust * self.gale[1] * 0.30; wet = wet.map(|w| w + s); }
            { let q = &mut self.rush; q[1] += (q[0] - q[1]) * if q[0] > q[1] { 6e-4 } else { 1.2e-4 }; if q[1] > 1e-4 { // air through a narrow pipe, higher as it builds up
                let w = 6.283 * (700. + 1500. * q[1]) * step; q[2] += w * q[3]; q[3] += w * (n * 0.5 - q[2] - 0.55 * q[3]); let s = q[3] * q[1] * 0.16; wet = wet.map(|w| w + s); } }
            if self.tick.0 < 0.03 { let (t, on) = self.tick; let (f, a) = if on { (2450., 0.055) } else { (1900., 0.042) }; let s = ((t * f * 6.283).sin() + 0.5 * (t * f * 2.71 * 6.283).sin() + n * 0.7) * (-t * 330.).exp() * a; wet = wet.map(|w| w + s); } self.tick.0 += step;
            let q = &mut self.dull; q[1] += (q[0] - q[1]) * 1.2e-4; if q[1] > 1e-3 { let open = 1. - 0.93 * q[1]; for c in 0..2 { let s = &mut game[2 * i + c]; q[2 + c] += (*s - q[2 + c]) * open; *s = q[2 + c] * (1. - 0.35 * q[1]); } } else { for c in 0..2 { q[2 + c] = game[2 * i + c]; } }
            // the loudest moment sets how far everything is turned down, so that a crash does not tear
            let pair = [0, 1].map(|c| sum[2 * i + c] + game[2 * i + c] * h * 0.8 + y as f32 + wet[c] as f32 * h); let top = pair[0].abs().max(pair[1].abs()); if top * self.shut > 0.9 { self.shut = 0.9 / top; } else { self.shut += (1. - self.shut) * 2e-5; }
            for c in 0..2 { out[2 * i + c] = (pair[c] * self.shut * g * 32000.).clamp(-32767., 32767.) as i16; }
        }
    }
    /// Adds the song of the menu, which begins again at its end. It fades out in about a second
    fn menu_song(&mut self, out: &mut [f32]) {
        let (all, at) = &mut self.film; for (o, s) in out.iter_mut().zip(all.get(*at..).unwrap_or_default()) { *o += *s as f32 / 32768.; } *at = (*at + out.len()).min(all.len());
        let Some(t) = &self.theme else { return }; for o in out.chunks_exact_mut(2) { self.tune[0] += (self.tune[1] - self.tune[0]).clamp(-2e-5, 1e-4); if self.at + 1 >= t.len() { self.at = 0; } for c in 0..2 { o[c] += t[self.at + c] as f32 / 32768. * self.tune[0]; } self.at += 2; }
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
    let s = Shared::default(); let (banks, pairs, quarters, mut news) = shared(game); { let mut q = s.scene.lock().unwrap(); q.banks = banks; q.pairs = Some(pairs); if city { q.quarters = Some(quarters); } q.voices = vec![(model, Arc::new(g.voice(model)?))]; } let mut m = Mix::new(); let mut out = vec![]; let mut most = 0;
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
        let (turn, now) = { let mut d = s.deck.lock().unwrap(); d.step(-1); (d.turn, d.now) }; /* at once: the reader soon goes on to the next song */ loop { let (t, p) = get.recv_timeout(wait).unwrap(); if t == turn { assert_eq!(p[0] / 1000, now as i16 + 1); break; } } s.off.store(1, Relaxed); drop(get); h.join().unwrap(); let _ = std::fs::remove_file(file);
    }
    /// The song of the menu plays over and over, the songs of driving wait for it, and it lets go of its memory
    #[test] fn a_film_is_heard_once() {
        let (s, mut m) = (Shared::default(), Mix::new()); *s.film.lock().unwrap() = Some([3000i16; BLOCK * 3].to_vec()); let mut run = |s: &Shared| { m.hear(s); let mut out = [0i16; BLOCK * 2]; m.fill(&mut out, 0., 1.); out };
        let first = run(&s); assert!(first.iter().all(|x| *x > 2000), "{:?}", &first[..4]); let last = run(&s); assert!(last[0] > 2000 && last[BLOCK * 2 - 1] == 0); assert!(run(&s).iter().all(|x| *x == 0));
        *s.film.lock().unwrap() = Some([3000i16; BLOCK * 8].to_vec()); run(&s); *s.film.lock().unwrap() = Some(vec![]); assert!(run(&s).iter().all(|x| *x == 0), "skipped");
    }
    #[test] fn menu_song() {
        let (s, mut m) = (Shared::default(), Mix::new()); s.music.store(500, Relaxed); s.first.store(1, Relaxed); { let mut d = s.deck.lock().unwrap(); d.on = true; } *s.theme.lock().unwrap() = Some(Arc::new([3000i16; 3000].to_vec()));
        let run = |m: &mut Mix, k: usize| { let mut b = [0i16; BLOCK * 2]; for _ in 0..k { m.hear(&s); m.fill(&mut b, 0., 1.); } b.iter().map(|v| (*v as i32).abs()).max().unwrap() }; let full = run(&mut m, 60); assert!((1400..1520).contains(&full), "{full}"); assert_eq!(m.music[1], 0., "both at once");
        s.first.store(0, Relaxed); let less = run(&mut m, 20); assert!(less > 0 && less < full, "cut off: {less}"); assert_eq!(run(&mut m, 200), 0); assert!(m.theme.is_none()); assert_eq!(m.music[1], 0.5);
    }
    #[test] fn names() { assert_eq!((hash("IMPULSE"), hash("vehicle_rpm"), hash("front"), hash("rear")), (IMPULSE, RPM, 0x4B21A032, 0x99C183C7)); assert_eq!((engine(2), engine(8), surface(5), surface(4)), (0x5B770C73, 0x218871DE, 0x7DD0624F, 0x5848E08E)); }
}
#[cfg(test)] mod street { use super::*;
    /// The tune of a won dare stands outside the bank: it is heard, and the second event fades it out in 3 s
    #[test] fn the_tune_of_a_won_dare() {
        let Ok(game) = crate::data::need_game() else { return }; let s = Shared::default(); let (banks, _, _, news) = shared(&game); assert!(!news.contains("tune"), "{news}"); { let mut q = s.scene.lock().unwrap(); q.banks = banks; q.ui.push(TUNES[0]); } let mut m = Mix::new();
        let mut run = |seconds: f32| { let mut most = 0; for _ in 0..(seconds * RATE) as usize / BLOCK { m.hear(&s); let mut b = [0i16; BLOCK * 2]; m.fill(&mut b, 0., 1.); most = most.max(b.iter().map(|n| n.unsigned_abs()).max().unwrap()); } most };
        let loud = run(3.); println!("{loud}"); assert!(loud > 300, "{loud}"); s.scene.lock().unwrap().ui.push(TUNES[1]); let (fades, gone) = { let a = run(1.); run(2.5); (a, run(0.5)) }; assert!(fades > 0 && gone == 0, "{fades} {gone}");
        for e in PREVIEW { s.scene.lock().unwrap().ui.push(e); let n = run(1.5); println!("{n}"); assert!(n > 100, "{e:08x} {n}"); }
    }
    /// The world gets quieter in the time the game gives it, and comes back whole
    #[test] fn the_world_is_turned_down() {
        let (s, mut m) = (Shared::default(), Mix::new()); let mut run = |db: u32, rate: u32, seconds: f32| { s.low[0].store(db * 100, Relaxed); s.low[1].store(rate * 100, Relaxed); for _ in 0..(seconds * RATE) as usize / BLOCK { m.hear(&s); m.fill(&mut [0i16; BLOCK * 2], 0., 1.); } m.world[1] };
        assert!((run(12, 48, 0.125) - 6.).abs() < 0.5); assert_eq!(run(12, 48, 0.2), 12.); assert!((run(0, 12, 0.5) - 6.).abs() < 0.5); assert_eq!(run(0, 12, 0.6), 0.);
    }
    /// The same filtered HUD bank and mixer as the menu, without opening a device.
    #[test]
    fn pause_events() {
        let Ok(game) = crate::data::need_game() else { return };
        let (banks, _, _, _) = shared(&game);
        // The exit event only stops sounds. Compare the same entrance with and without it.
        let roots = |leave: bool| {
            let s = Shared::default();
            let mut mixer = Mix::new();
            s.scene.lock().unwrap().banks = banks.clone();
            s.scene.lock().unwrap().ui.push(PAUSE_IN);
            mixer.hear(&s);
            assert!(mixer.player.knows(PAUSE_OUT));
            if leave { s.scene.lock().unwrap().ui.push(PAUSE_OUT); }
            for _ in 0..18 { // 104 ms, past the 60 ms minimum fade in the mixer
                mixer.hear(&s);
                mixer.fill(&mut [0i16; BLOCK * 2], 0., 1.);
            }
            mixer.player.roots_of(UI)
        };
        let (entered, left) = (roots(false), roots(true));
        println!("pause roots {entered} vs {left}");
        assert!(left < entered);
        for event in [PAUSE_IN, MOVE, SELECT, BACK, POPUP] {
            assert!(banks.iter().any(|(_, bank)| bank.has(event)), "missing {event:08x}");
            let s = Shared::default();
            {
                let mut scene = s.scene.lock().unwrap();
                scene.banks = banks.clone();
                scene.ui.push(event);
                scene.still = true;
            }
            let mut mixer = Mix::new();
            let mut peak = 0;
            let mut buffer = [0i16; BLOCK * 2];
            for _ in 0..90 {
                mixer.hear(&s);
                mixer.fill(&mut buffer, 0., 1.);
                peak = peak.max(buffer.iter().map(|n| n.unsigned_abs()).max().unwrap());
            }
            println!("{event:08x} peak {peak}");
            assert!(peak > 0, "silent {event:08x}");
        }
    }
    /// The sirens, the map, a token and Shift: each is heard, and a siren ends with the chase. Needs the game
    #[test] fn single_ones() {
        let Some(game) = crate::data::find_game() else { println!("no game here"); return }; let (banks, _, _, news) = shared(&game); assert_eq!(news, ""); let mut silent = vec![];
        let run = |s: &Shared, m: &mut Mix, k: usize| { let mut e = 0f64; let mut b = [0i16; BLOCK * 2]; for _ in 0..k { m.hear(s); m.still = false; m.hush = 1.; m.fill(&mut b, 0., 1.); e += b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>(); } (e / (k * BLOCK * 2) as f64).sqrt() };
        { let s = Shared::default(); { let mut q = s.scene.lock().unwrap(); q.banks = banks.clone(); q.panes = vec![[0., 0., 5.]]; } let mut m = Mix::new(); m.city = true; let l = run(&s, &mut m, 60); println!("glass: {l:.0}"); if l < 5. { silent.push("glass".into()); } }
        for e in SINGLE.iter().filter(|e| !WAIL.contains(e) && **e != TUNES[1] /* it only fades the tune out: the_tune_of_a_won_dare */) { let s = Shared::default(); { let mut q = s.scene.lock().unwrap(); q.banks = banks.clone(); q.ui = vec![*e]; } let mut m = Mix::new(); m.city = true; let l = run(&s, &mut m, 60); println!("{e:08x}: {l:.0}, later {:.0}", { run(&s, &mut m, 240); run(&s, &mut m, 60) }); if l < 5. { silent.push(format!("{e:08x}")); } }
        for duty in 1..5 { let s = Shared::default(); { let mut q = s.scene.lock().unwrap(); q.banks = banks.clone(); q.sirens = vec![(7, [0., 0., 12.], [0.; 3], duty)]; } let mut m = Mix::new(); m.city = true; let on = run(&s, &mut m, 160); s.scene.lock().unwrap().sirens.clear(); run(&s, &mut m, 200); let off = run(&s, &mut m, 40); println!("siren {duty}: {on:.0}, after it {off:.0}"); if on < 20. { silent.push(format!("siren {duty}")); } assert!(off < on * 0.05, "the siren goes on: {off}"); } assert!(silent.is_empty(), "silent: {silent:?}");
    }
    /// What is heard on the street: people who shout, at most three at once; horns as often as in the game and only for a moment; other sounds in other parts of the city; and a car that is passed fast stands out. Needs the game
    #[test] fn street_life() {
        let Some(game) = crate::data::find_game() else { println!("no game here"); return }; let g = crate::data::garage(&game).unwrap(); let (banks, _, quarters, news) = shared(&game); assert_eq!(news, ""); assert!(quarters.len() > 10);
        let run = |s: &Shared, m: &mut Mix, secs: f32| { let mut e = 0f64; let n = (secs * RATE / BLOCK as f32) as usize; for _ in 0..n { m.hear(s); m.still = false; m.hush = 1.; let mut b = [0i16; BLOCK * 2]; m.fill(&mut b, 0., 1.); e += b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>(); } (e / (n * BLOCK * 2) as f64).sqrt() };
        let world = |city: bool| { let s = Shared::default(); { let mut q = s.scene.lock().unwrap(); q.banks = banks.clone(); if city { q.quarters = Some(quarters.clone()); } q.ears = Ears { at: [-400., 12., 2000.], ahead: [0., 0., 1.], ..Ears::default() }; } let mut m = Mix::new(); m.city = !city; (s, m) };
        // voices
        let (s, mut m) = world(false); run(&s, &mut m, 0.2); m.still = false; s.scene.lock().unwrap().cries = (0..5).map(|k| (k, [-400. + k as f64, 11., 2005.], if k % 2 == 0 { 0x738809FB } else { 0x8E98046A })).collect(); run(&s, &mut m, 0.02); let many = m.cries.len(); let loud = run(&s, &mut m, 0.7); run(&s, &mut m, 5.); let after = run(&s, &mut m, 0.5); println!("{many} shout: {loud:.0}, after them {after:.0}"); assert!(many == SHOUTS && loud > 100. && after < 5.);
        // the districts: each is heard, and one takes the place of the other
        for (name, at, start) in [("downtown", [-400., 12., 2000.], 0x30DB1C6Fu32), ("the Golden Gate park", [-2900., 12., 3000.], 0xDD596219), ("the rest", [2000., 12., 3000.], 0xCECF5364)] { let (s, mut m) = world(true); s.scene.lock().unwrap().ears.at = at; run(&s, &mut m, 2.); let a = run(&s, &mut m, 6.); assert_eq!(m.quarters[m.quarter.0.unwrap()].start, start, "{name}"); let own = m.player.roots_of(QUARTER); m.player.drop(CITY); run(&s, &mut m, 2.); let b = run(&s, &mut m, 6.); println!("{name}: {a:.0}, only the district {b:.0}, {own} at once"); assert!(b > 3., "{name} is silent"); }
        { let (s, mut m) = world(true); run(&s, &mut m, 2.); s.scene.lock().unwrap().ears.at = [2000., 12., 3000.]; run(&s, &mut m, 12.); assert_eq!(m.quarters[m.quarter.0.unwrap()].start, 0xCECF5364); }
        // horns
        let voice = |id: u32| (id, Arc::new(g.voice(id).unwrap())); let car = |model: u32, at: V3, v: f64, gas: f32| { let c = g.load(model, 0).unwrap(); let p = |i: usize| c.drive.params[i] as f32; let speed = v as f32; let gear = (speed / 8.).floor(); Motion { model, at, vel: [0., 0., v], ahead: [0., 0., 1.], nose: 1.6, tail: -2.2, rpm: p(40) + (p(42) - p(40)) * ((speed - gear * 8.) / 8. * 0.45 + if gear > 0. { 0.2 } else { 0. }), idle: p(40), top: p(42), gas, speed, fastest: 60., gear: gear as i32 + 1, slip: [[0.; 3]; 2], press: [0.3; 2], ground: [5; 2], damage: 0., rub: 0. } };
        // the player's: as long as the key is held, in every car; trailers have none
        { let mut dumb = vec![]; for id in g.list.iter().filter(|i| i.duty == 0).map(|i| i.id) { if voice(id).1.head[0x58 / 4] == 0 { continue; } let (s, mut m) = world(false); { let mut q = s.scene.lock().unwrap(); q.voices = vec![voice(id)]; q.cars = vec![(1, car(id, [-400., 11., 2000.], 0., 0.))]; } run(&s, &mut m, 0.5); m.player.silence(); let before = run(&s, &mut m, 0.3); s.scene.lock().unwrap().honk = true; run(&s, &mut m, 2.5); let on = run(&s, &mut m, 0.3); s.scene.lock().unwrap().honk = false; run(&s, &mut m, 1.); let after = run(&s, &mut m, 0.3); if before > 1. || on < 300. || after > 1. { dumb.push(id); } } assert!(dumb.is_empty(), "the player's horn: {dumb:?}"); }
        let mut dumb = vec![]; for id in crate::traffic::MODELS { let (s, mut m) = world(false); { let mut q = s.scene.lock().unwrap(); q.voices = vec![voice(id)]; q.cars = vec![(9, car(id, [-400., 11., 2000.], 0., 0.)), (10, car(id, [-398., 11., 2006.], 0., 0.))]; } run(&s, &mut m, 0.5); m.player.silence(); let before = run(&s, &mut m, 0.3); /* seven drivers of ten use it */ while !m.horns.get(&10).is_some_and(|h| h.1) { m.horns.clear(); m.horn(10, Why::Dodges); } let on = run(&s, &mut m, 0.3); run(&s, &mut m, 1.5); let after = run(&s, &mut m, 0.3); println!("car {id}: {before:.0}, horn {on:.0}, after it {after:.0}"); if before > 1. || on < 300. || after > 1. { dumb.push(id); } } assert!(dumb.is_empty(), "no horn, or one without end: {dumb:?}");
        let (s, mut m) = world(false); { let mut q = s.scene.lock().unwrap(); q.voices = vec![voice(62)]; q.cars = vec![(9, car(62, [-400., 11., 2000.], 0., 0.)), (10, car(62, [-398., 11., 2006.], 0., 0.))]; } run(&s, &mut m, 0.2); let mut share = |why: Why| { let mut n = 0; for _ in 0..2000 { m.horns.clear(); m.horn(10, why); n += m.horns[&10].1 as u32; } n as f64 / 2000. }; let (right, wrong, dodges) = (share(Why::Passed), share(Why::Wrong), share(Why::Dodges)); assert!((dodges - 0.7).abs() < 0.05); println!("horns when passed: {right:.2} on the right side, {wrong:.2} on the wrong one"); assert!((right - 0.06).abs() < 0.03 && (wrong - 0.8).abs() < 0.05);
        // passing: the player at 45 m/s, others at 13 m/s two and a half metres beside him, and one that comes towards him
        for (name, v, side, least) in [("overtaken", 13., 2.9, 1500.), ("towards", -13., 3.5, 2000.)] {
            let (s, mut m) = world(false); let o = crate::traffic::MODELS[0]; s.scene.lock().unwrap().voices = vec![voice(62), voice(o)]; let mut out = vec![];
            for i in 0..150 { let t = i as f64 / 30. - 2.5; { let mut q = s.scene.lock().unwrap(); let z = 2000. + 45. * t; q.ears = Ears { at: [-400., 13., z - 6.], ahead: [0., -0.1, 1.], vel: [0., 0., 45.], inside: 0 }; let mut c = car(o, [-400. - side, 11., 2000. + v * t], v, 0.4); if v < 0. { c.ahead = [0., 0., -1.]; c.speed = 13.; } q.cars = vec![(9, car(62, [-400., 11., z], 45., 0.7)), (10, c)]; } if i == 3 { for e in 36..39 { m.player.hush(e); } } out.push(run(&s, &mut m, 1. / 30.)); }
            let part: Vec<i32> = (4..23).map(|k| { let l = &out[k * 5..k * 5 + 5]; (l.iter().map(|x| x * x).sum::<f64>() / 5.).sqrt() as i32 }).collect(); println!("{name}: {part:?}"); let top = *part.iter().max().unwrap() as f64; assert!(top > least && (part[0] as f64) < top * 0.1 && (part[18] as f64) < top * 0.1, "{name}: a car that is passed does not stand out");
        }
    }
    /// Going up in Shift is heard, stays, gets louder in flight, and ends in the car. Needs the game
    #[test] fn aloft() {
        let Some(game) = crate::data::find_game() else { println!("no game here"); return }; let (banks, ..) = shared(&game); let s = Shared::default(); s.scene.lock().unwrap().banks = banks; let mut m = Mix::new(); m.city = true;
        let mut run = |how: Option<[f32; 3]>, secs: f32| { s.scene.lock().unwrap().aloft = how; let n = (secs * RATE / BLOCK as f32) as usize; let mut e = 0f64; for _ in 0..n { m.hear(&s); m.still = false; m.hush = 1.; let mut b = [0i16; BLOCK * 2]; m.fill(&mut b, 0., 1.); e += b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>(); } ((e / (n * BLOCK * 2) as f64).sqrt(), m.player.count()) };
        let before = run(None, 0.5); let up = run(Some([0., 0., 6.]), 1.); run(Some([0., 0., 6.]), 4.); let stay = run(Some([0., 0., 6.]), 2.); let high = run(Some([4., 0., 3500.]), 3.); run(Some([0., 60., 6.]), 1.); let fly = run(Some([0., 60., 6.]), 2.); let top = run(Some([4., 1300., 3500.]), 2.); let down = run(None, 1.); run(None, 5.); let after = run(None, 1.);
        println!("before {before:?} up {up:?} stays {stay:?} high {high:?} flies {fly:?} at the top {top:?} down {down:?} after {after:?}"); assert!(before.0 < 1. && up.0 > 50. && stay.0 > 5. && fly.0 > stay.0 && down.0 > 50. && after.0 < 3.);
    }
    /// Every material of the game's things on the street is heard when a car hits it and when it falls; water, the ticking and the wind too, and silence without them. Needs the game
    #[test] fn heard() {
        let Ok(g) = crate::data::need_game() else { return }; let s = Shared::default(); let (banks, pairs, ..) = shared(&g); { let mut q = s.scene.lock().unwrap(); q.banks = banks; q.pairs = Some(pairs); q.ears = Ears { at: [0., 1.5, -5.], ahead: [0., 0., 1.], ..Ears::default() }; } let mut m = Mix::new(); m.city = true; m.hear(&s); m.still = false; m.hush = 1.;
        let run = |m: &mut Mix, secs: f32| { let mut top = 0; let mut e = 0f64; let n = (secs * RATE / BLOCK as f32) as usize; for _ in 0..n { m.still = false; m.hush = 1.; let mut b = [0i16; BLOCK * 2]; m.fill(&mut b, 0., 1.); top = top.max(b.iter().map(|x| x.unsigned_abs()).max().unwrap()); e += b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>(); } (top, (e / (n * BLOCK * 2) as f64).sqrt()) };
        let quiet = run(&mut m, 0.3); assert!(quiet.0 < 3, "not silent before: {quiet:?}"); let mut bad = vec![];
        for k in [13u8, 15, 20].into_iter().chain(31..=53).chain([55]) { let mut row = vec![]; for (how, car) in [(800., true), (4000., true), (30., false), (300., false)] { m.hit([0., 0.5, 2.], how, car, k); row.push(run(&mut m, 0.5).0); run(&mut m, 2.2); } println!("material {k}: car 800 {:5} 4000 {:5}, falls 30 {:5} 300 {:5}", row[0], row[1], row[2], row[3]); if row[1] < 300 { bad.push(k); } }
        m.hit([0., 0.5, 2.], 4000., true, 0); println!("a car: {:?}", run(&mut m, 0.5)); run(&mut m, 3.); m.tick = (0., true); let t = run(&mut m, 0.1); m.jets = vec![[0., 0., 3.]]; run(&mut m, 1.); let w = run(&mut m, 1.); m.jets.clear(); run(&mut m, 4.); m.gale = [1., 1.]; let v = run(&mut m, 6.); println!("tick {t:?} water {w:?} wind {v:?}"); assert!(bad.is_empty(), "not heard: {bad:?}"); run(&mut m, 0.1); m.gale = [0.; 2]; run(&mut m, 5.); m.rush[0] = 1.; let r = run(&mut m, 1.); m.rush[0] = 0.; run(&mut m, 3.); let after = run(&mut m, 0.5); println!("boost {r:?}, after it {after:?}"); assert!(r.1 > 300. && after.1 < 30.); assert!(t.0 > 300 && w.1 > 300. && v.1 > 150.);
    }
}
