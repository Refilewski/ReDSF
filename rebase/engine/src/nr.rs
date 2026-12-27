//! DLSS 5. On a GeForce RTX 50 with nvngx_dlssnr.dll it is NVIDIA's own. That one does not start on a Radeon, so there it is OpenNR, a neural network that redraws the picture, followed by FSR 4.
//! It works in a program of its own, dsf-dlss5-helper.exe from dsf-enhanced (MIT, xob0t, protocol 2): pictures and fences are shared on the graphics card, short messages go through a pipe.
//! None of it belongs to the engine or its repository: the user's own copy lies in the folder "nr". Without it, or when something in it fails, the picture stays as it is.
use crate::{gpu::*, log::note, pack::Res, vk::*};
use std::{env, ffi::c_void, fs::{File, OpenOptions}, io::{Read, Write}, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Child, Command, Stdio}, ptr::null_mut, sync::{mpsc::*, Arc, Mutex, MutexGuard, OnceLock}, thread, time::{Duration, Instant}};

const PROGRAM: &str = "dsf-dlss5-helper.exe"; const MAGIC: u32 = 0x3546_5344; const NVIDIA: u32 = 0; const FSR: u32 = 2; // what the program can do: NVIDIA's DLSS 5; FSR, the feature OpenNR hooks into
const OWN: &str = "nvngx_dlssnr.dll";
const FORMATS: [(u32, VkFormat); 4] = [(10, VK_FORMAT_R16G16B16A16_SFLOAT), (10, VK_FORMAT_R16G16B16A16_SFLOAT), (41, VK_FORMAT_R32_SFLOAT), (34, VK_FORMAT_R16G16_SFLOAT)]; // colour, result, distance, movement: numbers of DXGI and Vulkan
const PATIENCE: Duration = Duration::from_secs(20); // the network is built in the first frames

/// DSF_NR_DIR or a folder "nr" next to the program or above it
pub fn folder() -> Option<PathBuf> { env::var_os("DSF_NR_DIR").map(PathBuf::from).or_else(|| env::current_exe().ok()?.ancestors().skip(1).map(|d| d.join("nr")).find(|d| d.is_dir())).filter(|d| d.join(PROGRAM).is_file()) }

pub fn there() -> bool { static T: OnceLock<bool> = OnceLock::new(); *T.get_or_init(|| folder().is_some()) }

enum Ask { Size(u32, u32), Frame(u64, bool, (u32, u32)) }
enum Told { Size([usize; 6], u32), Frame(Option<f32>), Over(String) }
type Program = Arc<Mutex<Option<Child>>>;
fn open(p: &Program) -> MutexGuard<'_, Option<Child>> { p.lock().unwrap_or_else(|e| e.into_inner()) }

struct Live { shared: Vec<Shared>, fences: [Gate; 2], depth: Image, motion: Image, out: Image, coded: Option<Image>, n: u64 }
pub struct Nr { ask: Sender<Ask>, told: Receiver<Told>, program: Program, size: (u32, u32), live: Option<Live>, over: Option<String>, ms: f32 }
impl Nr {
    pub fn new() -> Nr {
        let (ask, asks) = channel(); let (tell, told) = channel(); let program = Program::default(); let p = program.clone(); let g = gpu(); let luid = g.luid;
        let over = if !g.share { Some("this graphics card cannot share pictures".into()) } else { match folder() { None => Some(format!("no folder \"nr\" with {PROGRAM}")), Some(dir) => { thread::spawn(move || { if let Err(e) = talk(&dir, luid, &asks, &tell, &p) { let _ = tell.send(Told::Over(e)); } }); None } } };
        Nr { ask, told, program, size: (0, 0), live: None, over, ms: 0. }
    }
    /// For the title of the window and the log
    pub fn text(&self) -> String { match (&self.over, &self.live) { (Some(e), _) => format!("DLSS 5 off: {e}"), (_, None) => "DLSS 5 starts".into(), _ => format!("DLSS 5 {:.1} ms", self.ms) } }
    pub fn waits(&self) -> bool { self.over.is_none() && self.live.is_none() }
    fn stop(&mut self, why: String) { crate::log!("DLSS 5: {why}"); if let Some(c) = open(&self.program).as_mut() { let _ = c.kill(); } self.live = None; self.over = Some(why); }
    /// kind: what the program does. NVIDIA's DLSS 5 gets the picture as on a screen (tone.comp); DSF_NR_TONE=1 does the same without it, to check the way there and back
    fn start(&mut self, h: [usize; 6], kind: u32) -> Res<()> {
        let (w, t) = self.size; note(&format!("DLSS 5: pictures of {w}x{t} are shared, {}", if kind == NVIDIA { "NVIDIA's own" } else { "OpenNR" })); let shared: Vec<_> = (0..4).map(|i| Shared::new(h[i], w, t, FORMATS[i].1)).collect(); let fences = [Gate::new(h[4]), Gate::new(h[5])]; let [a, b] = fences; let new = |f| Image::target(w, t, 1, f); // every handle is closed by these, also after a mistake
        self.live = Some(Live { shared: shared.into_iter().collect::<Res<_>>()?, fences: [a?, b?], depth: new(FORMATS[2].1)?, motion: new(FORMATS[3].1)?, out: new(FORMATS[0].1)?, coded: if kind == NVIDIA || env::var_os("DSF_NR_TONE").is_some() { Some(new(FORMATS[0].1)?) } else { None }, n: 0 }); Ok(())
    }
    /// The size of the window. True: ready for a frame
    pub fn ready(&mut self, size: (u32, u32)) -> bool {
        if self.over.is_some() { return false; }
        if self.size != size { if self.size != (0, 0) && self.live.is_none() { match self.told.recv_timeout(PATIENCE) { Ok(Told::Size(h, k)) => { if let Err(e) = self.start(h, k) { self.stop(e); return false; } } Ok(Told::Over(e)) => { self.stop(e); return false; } _ => { self.stop("no answer".into()); return false; } } } self.live = None; self.size = size; let _ = self.ask.send(Ask::Size(size.0, size.1)); }
        if self.live.is_none() { match self.told.try_recv() { Ok(Told::Size(h, k)) => if let Err(e) = self.start(h, k) { self.stop(e); }, Ok(Told::Over(e)) => self.stop(e), Err(TryRecvError::Disconnected) => self.stop("it ended".into()), _ => {} } }
        self.live.is_some()
    }
    /// Only after `ready`. The finished picture without the picture effects goes in, a redrawn one comes out. fresh: nothing of the last picture is good for this one; power: how much of its change is kept; tone, mean: there and back for `coded`, the average brightness
    pub fn go(&mut self, f: u64, send: &Pipe, tone: &[Pipe; 3], mean: u32, from: &Image, fresh: bool, power: f32) -> Option<&Image> {
        let g = gpu(); let why = { let l = self.live.as_mut()?; #[repr(C)] #[derive(Clone, Copy)] struct Send { f: u64, depth: u32, motion: u32 } let code = |way: usize, a: &Image, b: &Image| g.run(&tone[way], &[a.tex, b.store[0], mean], b.w, b.h);
            let first = from; let from = match &l.coded { Some(c) => { code(0, from, c); c } None => from };
            g.run(send, &Send { f, depth: l.depth.store[0], motion: l.motion.store[0] }, l.depth.w, l.depth.h); for (i, p) in [(0, from), (2, &l.depth), (3, &l.motion)] { l.shared[i].fill(p); }
            l.n += 1; let n = l.n; if n == 1 { note("DLSS 5: the first frame goes there"); } g.hand(&l.fences[0], n); let _ = self.ask.send(Ask::Frame(n, fresh || n == 1, (l.out.w, l.out.h))); let begun = Instant::now();
            loop { let due = g.due(); match self.told.recv_timeout(due.map_or(PATIENCE, |_| Duration::ZERO)) { // the graphics card is told to wait only for what is known to be done, so it cannot hang
                Ok(Told::Frame(ms)) => { if n == 1 { note(&format!("DLSS 5: the first frame is back, {ms:?} ms")); } if let Some(ms) = ms { self.ms += (ms - self.ms) * if n < 3 { 1. } else { 0.05 }; g.after(&l.fences[1], n); l.shared[1].read(&l.out); if let Some(c) = &l.coded { code(1, &l.out, c); } if power != 1. { let to = l.coded.as_ref().unwrap_or(&l.out); g.run(&tone[2], &[first.tex, to.store[0], power.to_bits()], to.w, to.h); } } break None; }
                Ok(Told::Over(e)) => break Some(e), Ok(_) => {} Err(RecvTimeoutError::Disconnected) => break Some("it ended".into()), Err(_) if begun.elapsed() >= PATIENCE => break Some("no answer".into()), Err(_) => match due { Some(Duration::ZERO) => g.second(), Some(d) => thread::sleep(d.min(Duration::from_micros(300))), None => {} }, // sleeping is exact, waiting for a message is not
            } } };
        match why { Some(e) => { self.stop(e); None } None => self.live.as_ref().map(|l| l.coded.as_ref().unwrap_or(&l.out)) }
    }
}

// ---- the other end of the pipe: a thread of its own, because messages may take long
fn send(p: &mut File, kind: u16, body: &[u8]) -> Res<()> { let mut m = vec![]; for x in [MAGIC, kind as u32 | 2 << 16, body.len() as u32, 0] { m.extend(x.to_le_bytes()); } m.extend(body); p.write_all(&m).map_err(|e| format!("the pipe: {e}")) }
fn hear(p: &mut File, kind: u32, size: usize) -> Res<Vec<u8>> {
    let mut h = [0; 16]; p.read_exact(&mut h).map_err(|e| format!("the pipe: {e}"))?; if u32_at(&h, 0) != MAGIC { return Err("an unknown answer".into()); } let mut b = vec![0; (u32_at(&h, 8) as usize).min(4096)]; p.read_exact(&mut b).map_err(|e| format!("the pipe: {e}"))?;
    match u32_at(&h, 4) & 0xFFFF { k if k == kind && b.len() == size => Ok(b), 8 => Err(words(&b[4..])), k => Err(format!("answer {k} instead of {kind}")) }
}
fn u32_at(b: &[u8], i: usize) -> u32 { u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) }
fn words(b: &[u8]) -> String { String::from_utf8_lossy(b.split(|&c| c == 0).next().unwrap_or(b)).into_owned() }
#[link(name = "kernel32")] extern "system" { fn GetCurrentProcess() -> *mut c_void; fn DuplicateHandle(from: *mut c_void, h: *mut c_void, to: *mut c_void, out: *mut *mut c_void, access: u32, inherit: i32, how: u32) -> i32; }
/// (Started in its own folder, OpenNR takes the program for a part of itself and does nothing, hence the working folder below.)
/// A handle of this program that the other one gets at its start: it puts the handles of the pictures here and ends when this program ends. It may do no more with it
fn own() -> usize { static H: OnceLock<usize> = OnceLock::new(); *H.get_or_init(|| unsafe { let mut h = null_mut(); let me = GetCurrentProcess(); DuplicateHandle(me, me, me, &mut h, 0x0010_0040, 1, 0); h as usize }) }
fn talk(dir: &Path, luid: [u8; 8], asks: &Receiver<Ask>, tell: &Sender<Told>, program: &Program) -> Res<()> {
    static ONE: Mutex<()> = Mutex::new(()); let _one = ONE.lock().unwrap_or_else(|e| e.into_inner()); let id = std::process::id(); // the pipe has one name, so the program before this one must be gone
    *open(program) = Some(Command::new(dir.join(PROGRAM)).arg("--game-pid").arg(id.to_string()).arg("--game-process").arg(own().to_string()).arg("--runtime").arg(if dir.join(OWN).is_file() { dir.to_path_buf() } else { dir.join("OptiScaler") }).arg("--log").arg(dir.join("helper.log")).current_dir(env::temp_dir()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn().map_err(|e| format!("{PROGRAM}: {e}"))?);
    note("DLSS 5: its program is started"); let r = speak(id, luid, asks, tell, program); let t = Instant::now(); note(&format!("DLSS 5: its program is let go: {r:?}"));
    loop { let mut c = open(program); let Some(p) = c.as_mut() else { break }; if !matches!(p.try_wait(), Ok(None)) { break; } if r.is_err() || t.elapsed() > Duration::from_secs(3) { let _ = p.kill(); let _ = p.wait(); break; } drop(c); thread::sleep(Duration::from_millis(20)); }
    r
}
fn speak(id: u32, luid: [u8; 8], asks: &Receiver<Ask>, tell: &Sender<Told>, program: &Program) -> Res<()> {
    let t = Instant::now(); let mut p = loop { match OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\dsf-dlss5.{id}")) { Ok(p) => break p, Err(e) if t.elapsed() > PATIENCE => return Err(format!("the pipe: {e}")), _ => {} } if let Some(Ok(Some(s))) = open(program).as_mut().map(|c| c.try_wait()) { return Err(format!("{PROGRAM} ended, {s}")); } thread::sleep(Duration::from_millis(20)); };
    let mut b = [id, 2].map(u32::to_le_bytes).concat(); b.extend(luid); send(&mut p, 1, &b)?; let a = hear(&mut p, 2, 360)?; let can = |k: u32| u32_at(&a, 344) >> k & 1 == 1; if u32_at(&a, 0) != 0 || !can(NVIDIA) && !can(FSR) { return Err(words(&a[88..344])); } let kind = if can(NVIDIA) { NVIDIA } else { FSR }; // 2: Vulkan
    for q in asks { match q {
        Ask::Size(w, h) => { let mut b: Vec<u8> = [w, h, FORMATS[0].0, FORMATS[1].0, FORMATS[2].0, FORMATS[3].0, 0, 2, if kind == NVIDIA { 2 } else { 0 }, kind].iter().flat_map(|x| x.to_le_bytes()).collect(); b.extend([0; 40]); send(&mut p, 3, &b)?; // 2: the nearest is 1; then the version of the network, the one RTX Remix uses
            let a = hear(&mut p, 4, 344)?; if u32_at(&a, 0) != 0 { return Err(words(&a[88..])); } let at = |i: usize| u64::from_le_bytes(a[i..i + 8].try_into().unwrap()) as usize; let _ = tell.send(Told::Size([at(32), at(40), at(48), at(56), at(72), at(80)], kind)); }
        Ask::Frame(n, fresh, (w, h)) => { let mut b = n.to_le_bytes().to_vec(); for x in [4 | fresh as u32, 0, 0, 0, (w as f32).to_bits(), (h as f32).to_bits(), 1f32.to_bits(), 0.3f32.to_bits(), 0.7f32.to_bits(), 0.5f32.to_bits(), kind, 0] { b.extend(x.to_le_bytes()); } send(&mut p, 5, &b)?;
            let a = hear(&mut p, 6, 24)?; let _ = tell.send(Told::Frame((u32_at(&a, 8) == 0).then(|| f32::from_bits(u32_at(&a, 16))))); }
    } }
    send(&mut p, 7, &[])
}
