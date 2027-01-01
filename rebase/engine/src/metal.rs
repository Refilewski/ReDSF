//! Metal on a Mac, in place of gpu.rs: the same names, so the rest of the engine does not know which of the two it uses (lib.rs chooses; `--features vulkan` takes gpu.rs with MoltenVK there).
//! What talks to Apple's frameworks is in metal.m. Formats keep Vulkan's numbers (vk.rs), handles are addresses of Objective-C objects.
//! The same simple idea as in gpu.rs: one list of pictures, buffers found by address, one barrier for everything. The shaders are the same too: build.rs translates them.
use crate::vk::*; use winit::raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use std::{collections::BTreeMap, ffi::{c_char, c_void, CStr, CString}, ptr::null_mut, sync::{Mutex, MutexGuard, OnceLock}, time::{Duration, Instant}};

pub const FRAMES: usize = 2; const ARENA: u64 = 48 << 20; const TEXTURES: u32 = 16384; const STORES: u32 = 512; const MARKS: usize = 64; pub const PUSH: usize = 128;
type Obj = *mut c_void; const NONE: Obj = null_mut();
/// A translated shader: a first line "// x y z" with the size of its groups, then the text for Metal
#[macro_export] macro_rules! spv { ($n:literal) => { &include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/target/msl/", $n, ".metal"))[..] }; }

#[repr(C)] struct Buf { obj: Obj, at: u64, map: *mut u8 }
#[repr(C)] struct How { depth: bool, test: bool, write: bool, cull: bool, blend: bool, strip: bool, cover: bool, samples: i32 }
#[repr(C)] struct RawShape { points: Obj, points_at: u64, stride: u64, index: Obj, index_at: u64, count: u32, solid: bool }
/// One frame for MetalFX, as in metal.m
#[repr(C)] struct View { colour: Obj, depth: Obj, motion: Obj, out: Obj, before: Obj, jitter: [f32; 2], near: f32, angle: f32, ms: f32, fresh: bool, at: [f32; 3], up: [f32; 3], right: [f32; 3], ahead: [f32; 3] }
extern "C" {
    fn mt_fault() -> *const c_char; fn mt_start(name: *mut c_char, room: usize, rays: *mut i32, memory: *mut u64, fx: *mut bool) -> bool; fn mt_memory() -> u64; fn mt_lists(tex: Obj, store: Obj);
    fn mt_buffer(size: u64) -> Buf; fn mt_free(o: Obj, kind: i32); fn mt_picture(w: u32, h: u32, d: u32, levels: u32, samples: u32, format: i32, target: bool, store: bool, id: *mut u64) -> Obj; fn mt_level(p: Obj, level: u32, id: *mut u64) -> Obj;
    fn mt_compute(src: *const u8, len: usize, spec: *const u32, n: i32, threads: *const u32) -> Obj; fn mt_graphics(vs: *const u8, vn: usize, fs: *const u8, fln: usize, colours: *const i32, n: i32, how: *const How) -> Obj;
    fn mt_open(frame: i32, first: bool); fn mt_send() -> Obj; fn mt_done(c: Obj) -> bool; fn mt_mark() -> u32; fn mt_times(frame: i32, marks: *const u32, out: *mut u64, n: i32); fn mt_wait();
    fn mt_bind(p: Obj); fn mt_push(v: *const c_void, n: usize); fn mt_dispatch(x: u32, y: u32, z: u32); fn mt_pass(colours: *const Obj, clear: *const bool, n: i32, depth: Obj, far: bool); fn mt_pass_end();
    fn mt_draw(first: u32, points: u32, times: u32); fn mt_draw_indexed(index: Obj, at: u64, count: u32, first: u32, base: u32); fn mt_draw_list(index: Obj, at: u64, list: Obj, from: u64, n: u32, stride: u32);
    fn mt_copy(from: Obj, a: u64, to: Obj, b: u64, n: u64); fn mt_fill_picture(from: Obj, at: u64, to: Obj, level: u32, x: u32, y: u32, w: u32, h: u32, d: u32); fn mt_pixel(p: Obj) -> i32; fn mt_read(from: Obj, to: Obj); fn mt_shrink(p: Obj); fn mt_stretch(from: Obj, part: *const f32, to: Obj) -> bool;
    fn mt_stood(longest: *mut f64) -> u32; fn mt_show(layer: Obj, from: Obj, w: u32, h: u32, wait: bool, more: bool) -> bool;
    fn mt_shapes(s: *const RawShape, n: i32, quick: bool, size: *mut u64, work: *mut u64); fn mt_stands(list: Obj, at: u64, n: i32, kinds: *const Obj, k: i32, size: *mut u64, work: *mut u64); fn mt_build(size: u64, work: Obj, at: u64) -> Obj; fn mt_world(a: Obj); fn mt_measure(a: Obj, to: Obj, at: u64); fn mt_press(a: Obj, size: u64) -> Obj;
    fn mt_fx_larger(w: u32, h: u32, to_w: u32, to_h: u32, colour: i32, depth: i32, motion: i32, out: i32) -> Obj; fn mt_fx_larger_go(p: Obj, v: *const View); fn mt_fx_between(larger: Obj, w: u32, h: u32, to_w: u32, to_h: u32, colour: i32, depth: i32, motion: i32) -> Obj; fn mt_fx_between_go(p: Obj, v: *const View);
}
fn fault() -> String { unsafe { CStr::from_ptr(mt_fault()) }.to_string_lossy().into_owned() }
fn made(o: Obj) -> Result<u64, String> { if o.is_null() { Err(fault()) } else { Ok(o as u64) } }

pub fn bytes<T: Copy>(v: &[T]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) } }
/// Metal does not tell it
pub fn gone() -> bool { false }
pub fn ok(r: VkResult, what: &str) -> Result<(), String> { if r >= 0 { Ok(()) } else { Err(format!("{what} failed ({r})")) } }

enum Trash { Resource(u64), Buffer(u64, u64), Image(Vec<u64>, u32, Vec<u32>), Other(u64) }
#[derive(Default)] struct Frame { sent: Vec<u64>, trash: Vec<Trash>, arena: (u64, u64, usize), used: u64, marks: Vec<(&'static str, u32)> }
#[derive(Default)] struct Inner { frames: Vec<Frame>, now: usize, slots: [(u32, Vec<u32>); 2], times: Vec<(&'static str, f64)>, scratch: Option<Buffer>, scratch_used: u64, late: Option<Flat>, fault: Option<String>, shown: Option<Instant>, every: Duration, index: (u64, u64), /* buffers by address, for what takes no addresses */ places: BTreeMap<u64, (u64, u64)>, press: [Option<Buffer>; 2] }
#[derive(Clone, Copy)] struct Flat { image: u64 }
/// Fields that Metal has no use for are there for the code shared with gpu.rs
pub struct Gpu { pub about: String, pub vendor: u32, pub ray: bool, pub many: bool, pub counted: bool, pub lag: bool, pub share: bool, pub luid: [u8; 8], pub dev: VkDevice, /* MetalFX can make pictures larger */ pub fx: bool, lists: [(u64, usize); 2], inner: Mutex<Inner>, window: Mutex<Option<Surface>> }
static GPU: OnceLock<Gpu> = OnceLock::new();
pub fn mistakes() -> usize { 0 }
/// The card in words, once there is one
pub fn about() -> String { GPU.get().map(|g| g.about.clone()).unwrap_or_default() }
/// Panics when used before `start`
pub fn gpu() -> &'static Gpu { GPU.get().expect("Metal is not started") }

/// See gpu.rs: here the loading screen has no thread of its own
pub fn raise() {}
pub fn start(_: Option<RawDisplayHandle>) -> Result<(), String> {
    let mut name = [0 as c_char; 128]; let (mut rays, mut memory, mut fx) = (0, 0, false); if !unsafe { mt_start(name.as_mut_ptr(), name.len(), &mut rays, &mut memory, &mut fx) } { return Err(fault()); }
    let list = |n: u32| { let b = unsafe { mt_buffer(n as u64 * 8) }; (b.obj as u64, b.map as usize) }; let lists = [list(TEXTURES), list(STORES)]; if lists.iter().any(|l| l.0 == 0) { return Err("no memory".into()); } unsafe { mt_lists(lists[0].0 as Obj, lists[1].0 as Obj); }
    // only from the M3 on the card has parts made for rays; before, they take so long that Modern is better without. DSF_RAYS=1: all the same
    let ray = std::env::var_os("DSF_NO_RAYS").is_none() && (rays == 2 || rays == 1 && std::env::var_os("DSF_RAYS").is_some()); let name = unsafe { CStr::from_ptr(name.as_ptr()) }.to_string_lossy().into_owned();
    let about = format!("{name}, Metal{}, {:.1} GB", if ray { ", ray tracing" } else { "" }, memory as f64 / 1e9); let _ = GPU.set(Gpu { about, vendor: 0x106B, ray, many: true, counted: false, lag: false, share: false, luid: [0; 8], dev: Default::default(), fx, lists, inner: Mutex::default(), window: Mutex::default() });
    let g = gpu(); for _ in 0..FRAMES { let a = Buffer::host(ARENA)?; let arena = (a.buf, a.at, a.map); std::mem::forget(a); g.lock().frames.push(Frame { arena, ..Default::default() }); } g.begin(); Ok(())
}

impl Gpu {
    /// macOS keeps compiled shaders by itself
    pub fn keep(&self) {}
    fn lock(&self) -> MutexGuard<'_, Inner> { self.inner.lock().unwrap_or_else(|e| e.into_inner()) }
    fn trash(&self, t: Trash) { let mut l = self.lock(); let n = l.now; l.frames[n].trash.push(t); }
    /// Megabytes taken from the system; how much of them is used is not known apart
    pub fn memory(&self) -> (u64, u64) { let m = unsafe { mt_memory() } >> 20; (m, m) }
    fn slot(&self, kind: usize, id: u64) -> u32 {
        let n = { let mut l = self.lock(); let s = &mut l.slots[kind]; s.1.pop().unwrap_or_else(|| { s.0 += 1; s.0 - 1 }) }; assert!(n < [TEXTURES, STORES][kind], "too many pictures"); unsafe { *(self.lists[kind].1 as *mut u64).add(n as usize) = id; } n
    }

    // ---- frames
    /// Starts writing commands. Waits for the frame before the last one
    pub fn begin(&self) {
        let (now, sent, marks) = { let mut l = self.lock(); let now = l.now; let f = &mut l.frames[now]; f.used = 0; (now, std::mem::take(&mut f.sent), std::mem::take(&mut f.marks)) };
        let stopped = sent.into_iter().fold(false, |bad, c| !unsafe { mt_done(c as Obj) } || bad); if stopped { let e = fault(); self.lock().fault.get_or_insert(e); }
        let mut times = vec![]; if marks.len() > 1 { let at: Vec<u32> = marks.iter().map(|m| m.1).collect(); let mut t = vec![0u64; at.len()]; unsafe { mt_times(now as i32, at.as_ptr(), t.as_mut_ptr(), at.len() as i32); } if t.iter().all(|t| *t > 0) { times = (1..t.len()).map(|i| (marks[i].0, t[i].saturating_sub(t[i - 1]) as f64 / 1e6)).collect(); } }
        let trash = { let mut l = self.lock(); if !times.is_empty() { l.times = times; } std::mem::take(&mut l.frames[now].trash) };
        for t in trash { match t {
            Trash::Resource(o) => unsafe { mt_free(o as Obj, 1) }, Trash::Other(o) => unsafe { mt_free(o as Obj, 0) }, Trash::Buffer(o, at) => { self.lock().places.remove(&at); unsafe { mt_free(o as Obj, 1) } }
            Trash::Image(all, tex, store) => { for (i, o) in all.into_iter().enumerate().rev() { unsafe { mt_free(o as Obj, (i == 0) as i32); } } let mut l = self.lock(); if tex != !0 { l.slots[0].1.push(tex); } l.slots[1].1.extend(store); }
        } }
        unsafe { mt_open(now as i32, true); }
    }
    fn submit(&self, last: bool) -> Result<(), String> { let c = unsafe { mt_send() } as u64; let mut l = self.lock(); let now = l.now; l.frames[now].sent.push(c); drop(l); if !last { unsafe { mt_open(now as i32, false); } } Ok(()) }
    /// Sends what is written so far and waits until it is done
    pub fn flush(&self) -> Result<(), String> { self.submit(true)?; { let mut l = self.lock(); let n = l.now; l.frames[n].marks.clear(); } self.begin(); self.lock().fault.take().map_or(Ok(()), Err) }
    pub fn idle(&self) { let now = self.lock().now; let all: Vec<u64> = { let mut l = self.lock(); (0..FRAMES).filter(|i| *i != now).flat_map(|i| std::mem::take(&mut l.frames[i].sent)).collect() }; for c in all { unsafe { mt_done(c as Obj); } } }
    /// Are the shaders still to be translated? Here the system keeps them by itself
    pub fn cold(&self) -> bool { false }
    /// For loading: `flush`, but only when a lot waits to be sent
    pub fn breathe(&self) -> Result<(), String> { let full = { let l = self.lock(); l.frames[l.now].used > ARENA / 2 }; if full { self.flush() } else { Ok(()) } }
    /// The window that `end` shows pictures in
    pub fn window(&self, s: Surface) { *self.window.lock().unwrap_or_else(|e| e.into_inner()) = Some(s); }
    /// How large the window is now; has to be said before every picture for it
    pub fn room(&self, w: u32, h: u32) { if let Some(s) = self.window.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { s.room = (w, h); } }
    /// The window goes: nothing is shown in it any more
    pub fn shut(&self) { self.window.lock().unwrap_or_else(|e| e.into_inner()).take(); self.idle(); }
    /// twice: two pictures come in every frame. paper: HDR, not written for Metal yet
    pub fn sync(&self, sync: Sync, twice: bool, _paper: u32) { if let Some(s) = self.window.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { s.sync = (sync, twice); } }
    pub fn bright(&self) -> bool { false }
    fn show(&self, i: Flat, last: bool) -> Result<(), String> {
        if let Some(s) = self.window.lock().unwrap_or_else(|e| e.into_inner()).as_ref() { if s.room.0 > 0 && s.room.1 > 0 { unsafe { mt_show(s.layer as Obj, i.image as Obj, s.room.0, s.room.1, s.sync.0 == Sync::Screen, s.sync.1); } } } self.submit(last)
    }
    /// Shows the picture that waits for its turn. What the graphics card has to do is cut in two there, so the picture appears between the two halves
    pub fn second(&self) { let late = self.lock().late.take(); if let Some(i) = late { self.mark("until the real picture"); if let Err(e) = self.submit(false).and_then(|_| self.show(i, false)) { self.lock().fault = Some(e); } } }
    /// How long the picture that waits for its turn still has to wait
    pub fn due(&self) -> Option<Duration> { let l = self.lock(); l.late?; Some((l.shown? + l.every * 9 / 20).saturating_duration_since(Instant::now())) }
    pub fn hand(&self, _: &Gate, _: u64) {}
    pub fn after(&self, _: &Gate, _: u64) {}
    /// Ends the frame, shows the picture in the window, starts the next one. With a picture made between the last one and this: that one is shown now, the real one when the graphics card is halfway through the next frame
    pub fn end(&self, show: Option<(&Image, Option<&Image>)>) -> Result<(), String> {
        self.second(); if let Some(e) = self.lock().fault.take() { return Err(e); } let flat = |i: &Image| Flat { image: i.image };
        match show { None => self.submit(true)?, Some((i, None)) => self.show(flat(i), true)?, Some((i, Some(between))) => { self.show(flat(between), true)?; let mut l = self.lock(); l.late = Some(flat(i)); let t = Instant::now(); if let Some(s) = l.shown.replace(t) { let d = (t - s).min(Duration::from_millis(200)); l.every = if l.every.is_zero() { d } else { (l.every * 7 + d) / 8 }; } } }
        { let mut l = self.lock(); l.now = (l.now + 1) % FRAMES; } self.begin(); crate::log::alive(); Ok(())
    }
    pub fn fresh(&self, _: bool, _: bool, _: u64) {}
    /// There are no headsets for a Mac
    pub fn root(&self) -> (VkInstance, VkPhysicalDevice, u32) { Default::default() }
    pub fn over(&self, _: &Image, _: VkImage) {}
    /// Since the last question: how many pictures stood much longer on the screen than usual, and the longest in ms
    pub fn stood(&self) -> (u32, f64) { let mut l = 0.; let n = unsafe { mt_stood(&mut l) }; (n, l) }
    /// How long the parts of a finished frame took on the graphics card, in ms
    pub fn times(&self) -> Vec<(&'static str, f64)> { self.lock().times.clone() }
    /// Everything since the last mark counts as `name`
    pub fn mark(&self, name: &'static str) {
        let n = { let l = self.lock(); let f = &l.frames[l.now]; if f.marks.len() == MARKS { return; } f.marks.len() }; let at = unsafe { mt_mark() }; { let mut l = self.lock(); let now = l.now; l.frames[now].marks.push((name, at)); }
        let half = { let l = self.lock(); let sum = |n: usize| l.times.iter().take(n).map(|t| t.1).sum::<f64>(); l.late.is_some() && sum(n) * 2. >= sum(MARKS) }; if half { self.second(); }
    }
    /// Everything written before is finished and can be seen by everything after
    pub fn wait(&self) { unsafe { mt_wait(); } }

    // ---- data on its way to the graphics card
    /// Bytes for this frame only: buffer, offset, address
    pub fn put(&self, data: &[u8]) -> (VkBuffer, u64, u64) {
        let mut l = self.lock(); let now = l.now; let f = &mut l.frames[now]; let at = f.used.next_multiple_of(256);
        if at + data.len() as u64 <= ARENA { f.used = at + data.len() as u64; unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), (f.arena.2 + at as usize) as *mut u8, data.len()); } return (f.arena.0, at, f.arena.1 + at); }
        drop(l); let b = Buffer::host(data.len() as u64).expect("no memory"); b.fill(0, data); (b.buf, 0, b.at) // thrown away with this frame
    }
    pub fn write(&self, to: &Buffer, at: u64, data: &[u8]) { if data.is_empty() { return; } assert!(at + data.len() as u64 <= to.size.max(16)); let (b, o, _) = self.put(data); if data.len() % 4 != 0 { crate::log::note("bytes for a buffer are no multiple of 4"); } unsafe { mt_copy(b as Obj, o, to.buf as Obj, at, data.len() as u64); } }
    /// All of a buffer into another
    pub fn copy(&self, from: &Buffer, to: &Buffer) { unsafe { mt_copy(from.buf as Obj, 0, to.buf as Obj, 0, from.size.min(to.size)); } }

    // ---- drawing
    pub fn compute(&self, code: &[u8], spec: &[u32]) -> Result<Pipe, String> {
        let n: Vec<u32> = code.split(|b| *b == b'\n').next().and_then(|l| std::str::from_utf8(l).ok()).map(|l| l.split_whitespace().skip(1).filter_map(|n| n.parse().ok()).collect()).unwrap_or_default(); let [x, y, z] = n[..] else { return Err("a shader without the size of its groups".into()) };
        made(unsafe { mt_compute(code.as_ptr(), code.len(), spec.as_ptr(), spec.len() as i32, [x, y, z].as_ptr()) }).map(Pipe)
    }
    pub fn graphics(&self, l: &Look) -> Result<Pipe, String> {
        let h = How { depth: l.test || l.write, test: l.test, write: l.write, cull: l.cull, blend: l.blend, strip: l.strip, cover: l.cover, samples: l.samples }; made(unsafe { mt_graphics(l.vs.as_ptr(), l.vs.len(), l.fs.as_ptr(), l.fs.len(), l.colours.as_ptr(), l.colours.len() as i32, &h) }).map(Pipe)
    }
    pub fn bind(&self, p: &Pipe) { unsafe { mt_bind(p.0 as Obj); } }
    pub fn push<T: Copy>(&self, v: &T) { assert!(size_of::<T>() <= PUSH); unsafe { mt_push((v as *const T).cast(), size_of::<T>()); } }
    /// So many points, so many times
    pub fn draw(&self, points: u32, times: u32) { unsafe { mt_draw(0, points, times); } }
    /// So many points, from this one on
    pub fn draw_from(&self, first: u32, points: u32) { unsafe { mt_draw(first, points, 1); } }
    /// The numbers of the points for the draws that follow, 32 bits each
    pub fn index(&self, from: VkBuffer, at: u64) { self.lock().index = (from, at); }
    /// base: what the shader sees as the number of the instance
    pub fn draw_indexed(&self, count: u32, first: u32, base: u32) { let (b, at) = self.lock().index; unsafe { mt_draw_indexed(b as Obj, at, count, first, base); } }
    /// n draws from a buffer, `stride` bytes apart
    /// Not here (`counted`): the commands behind the last one draw nothing, so all of them may be taken
    pub fn draw_counted(&self, from: VkBuffer, at: u64, _: u64, n: u32, stride: u32) { self.draw_list(from, at, n, stride); }
    pub fn draw_list(&self, from: VkBuffer, start: u64, n: u32, stride: u32) { let (b, at) = self.lock().index; unsafe { mt_draw_list(b as Obj, at, from as Obj, start, n, stride); } }
    pub fn part(&self, x: u32, y: u32, z: u32) { self.dispatch(x, y, z); }
    pub fn dispatch(&self, x: u32, y: u32, z: u32) { if x * y * z > 0 { unsafe { mt_dispatch(x, y, z); } } }
    /// A compute pass over so many pixels, in groups of 8x8, with a barrier after it
    pub fn run<T: Copy>(&self, p: &Pipe, v: &T, w: u32, h: u32) { self.bind(p); self.push(v); self.dispatch(w.div_ceil(8), h.div_ceil(8), 1); self.wait(); }
    /// Draws into pictures. The colours are cleared to zero where asked, the depth to far away
    pub fn pass(&self, colours: &[(&Image, bool)], depth: Option<(&Image, bool)>, draw: impl FnOnce()) {
        let c: Vec<Obj> = colours.iter().map(|c| c.0.image as Obj).collect(); let clear: Vec<bool> = colours.iter().map(|c| c.1).collect(); unsafe { mt_pass(c.as_ptr(), clear.as_ptr(), c.len() as i32, depth.map_or(NONE, |d| d.0.image as Obj), depth.is_some_and(|d| d.1)); } draw(); unsafe { mt_pass_end(); }
    }
}

/// How something is drawn. Everything is triangles; cover: blended without changing the fourth channel
pub struct Look<'a> { pub vs: &'a [u8], pub fs: &'a [u8], pub colours: &'a [VkFormat], pub test: bool, pub write: bool, pub cull: bool, pub blend: bool, pub strip: bool, pub samples: i32, pub cover: bool }
impl Default for Look<'_> { fn default() -> Self { Look { vs: &[], fs: &[], colours: &[], test: true, write: true, cull: true, blend: false, strip: false, samples: 1, cover: false } } }
pub struct Pipe(u64);
impl Drop for Pipe { fn drop(&mut self) { gpu().trash(Trash::Other(self.0)); } }

/// Shaders made by others (nrd.rs): not on a Mac
pub enum Bound {}
#[derive(Clone, Copy)] pub struct Places { pub smooth: u32, pub constants: u32, pub write: (u32, u32), pub read: (u32, u32), pub pictures: usize }
impl Bound {
    pub fn new(_: &[&[u8]], _: &CStr, _: Places) -> Result<Bound, String> { Err("not written for Metal".into()) }
    pub fn begin(&mut self) { match *self {} } pub fn end(&self) { match *self {} }
    pub fn run(&self, _: usize, _: &[&Image], _: &[&Image], _: &[u8], _: (u32, u32)) -> Result<(), String> { match *self {} }
}
/// Pictures and fences shared with Direct3D (nr.rs, d3d.rs): not on a Mac
pub enum Shared {}
impl Shared { pub fn new(_: usize, _: u32, _: u32, _: VkFormat) -> Result<Shared, String> { Err("there is no Direct3D on a Mac".into()) } pub fn fill(&self, _: &Image) { match *self {} } pub fn read(&self, _: &Image) { match *self {} } }
pub enum Gate {}
impl Gate { pub fn new(_: usize) -> Result<Gate, String> { Err("there is no Direct3D on a Mac".into()) } }

/// at: address for the shaders. The memory of a Mac is one for both, so the processor reaches every buffer
pub struct Buffer { pub buf: VkBuffer, pub at: u64, pub size: u64, map: usize }
impl Buffer {
    pub fn new(size: u64) -> Result<Buffer, String> { let b = unsafe { mt_buffer(size) }; if b.obj.is_null() { return Err(format!("The graphics card has no more memory ({} MB more were needed)", size >> 20)); } gpu().lock().places.insert(b.at, (size.max(16), b.obj as u64)); Ok(Buffer { buf: b.obj as u64, at: b.at, size, map: b.map as usize }) }
    /// Written straight by the processor
    pub fn host(size: u64) -> Result<Buffer, String> { Buffer::new(size) }
    pub fn fill(&self, at: u64, data: &[u8]) { assert!(at + data.len() as u64 <= self.size); unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), (self.map + at as usize) as *mut u8, data.len()); } }
    pub fn read(&self) -> &[u8] { unsafe { std::slice::from_raw_parts(self.map as *const u8, self.size as usize) } }
}
impl Drop for Buffer { fn drop(&mut self) { gpu().trash(Trash::Buffer(self.buf, self.at)); } }

pub const DEPTH: VkFormat = VK_FORMAT_D32_SFLOAT; pub const HALF: VkFormat = VK_FORMAT_R16G16B16A16_SFLOAT; pub const RGBA8: VkFormat = VK_FORMAT_R8G8B8A8_UNORM; pub const SRGB8: VkFormat = VK_FORMAT_R8G8B8A8_SRGB; pub const R8: VkFormat = VK_FORMAT_R8_UNORM;
/// tex: its number for reading in shaders; store: numbers for writing, one for each smaller version
pub struct Image { pub image: VkImage, pub tex: u32, pub store: Vec<u32>, pub w: u32, pub h: u32, pub levels: u32, views: Vec<u64>, format: VkFormat }
impl Image {
    /// A picture only for reading
    pub fn still(w: u32, h: u32, depth: u32, levels: u32, format: VkFormat) -> Result<Image, String> { Image::make([w, h, depth], levels, format, 1, false) }
    /// A picture drawn into or written by compute shaders
    pub fn target(w: u32, h: u32, levels: u32, format: VkFormat) -> Result<Image, String> { Image::make([w, h, 1], levels, format, 1, true) }
    /// A picture that is only drawn into and read: the card packs it, which it cannot when a shader may write into it
    pub fn drawn(w: u32, h: u32, format: VkFormat) -> Result<Image, String> { Image::made([w, h, 1], 1, format, 1, true, false) }
    pub fn volume(w: u32, h: u32, d: u32, format: VkFormat) -> Result<Image, String> { Image::make([w, h, d], 1, format, 1, true) }
    pub fn multi(w: u32, h: u32, format: VkFormat, samples: i32) -> Result<Image, String> { Image::make([w, h, 1], 1, format, samples, true) }
    fn make(size: [u32; 3], levels: u32, format: VkFormat, samples: i32, target: bool) -> Result<Image, String> { Image::made(size, levels, format, samples, target, target) }
    fn made([w, h, d]: [u32; 3], levels: u32, format: VkFormat, samples: i32, target: bool, store: bool) -> Result<Image, String> {
        let g = gpu(); let store = store && format != DEPTH && samples == 1 && format != SRGB8; let mut id = 0; let image = made(unsafe { mt_picture(w, h, d, levels, samples as u32, format, target, store, &mut id) })?; let tex = if samples == 1 { g.slot(0, id) } else { !0 }; let mut views = vec![];
        let store = if store { (0..levels).map(|l| { let mut one = id; if levels > 1 { views.push(unsafe { mt_level(image as Obj, l, &mut one) } as u64); } g.slot(1, one) }).collect() } else { vec![] }; Ok(Image { image, tex, store, w, h, levels, views, format })
    }
    /// Sends the pixels of some versions, the largest first: offsets into data. `wait` is up to the caller
    pub fn send(&self, data: &[u8], levels: &[usize], part: [u32; 5]) { let (b, o, _) = gpu().put(data); self.copied(b, o, levels, part); }
    pub fn lay(&self, from: &Buffer) { self.copied(from.buf, 0, &[0], [0, 0, self.w, self.h, 1]); }
    fn copied(&self, b: VkBuffer, o: u64, levels: &[usize], [x, y, w, h, d]: [u32; 5]) { for (l, at) in levels.iter().enumerate() { unsafe { mt_fill_picture(b as Obj, o + *at as u64, self.image as Obj, l as u32, x, y, (w >> l).max(1), (h >> l).max(1), d); } } }
    /// Everything into another picture, also of another size
    pub fn copy(&self, to: &Image) { self.cut([0, 0, self.w, self.h], to); }
    /// A part of it into the whole of another picture. from: x, y, width, height
    pub fn cut(&self, from: [u32; 4], to: &Image) { if !unsafe { mt_stretch(self.image as Obj, from.map(|x| x as f32).as_ptr(), to.image as Obj) } { crate::log!("Metal: {}\n", fault()); } gpu().wait(); }
    /// Smaller versions made by halving
    pub fn shrink(&self) { unsafe { mt_shrink(self.image as Obj); } gpu().wait(); }
    /// An RGBA picture with 8 bits a channel and all the smaller versions
    pub fn picture(w: usize, h: usize, px: &[u8], format: VkFormat, small: bool) -> Result<Image, String> {
        assert_eq!(px.len(), w * h * 4); let i = Image::still(w as u32, h as u32, 1, if small { w.max(h).ilog2() + 1 } else { 1 }, format)?; i.send(px, &[0], [0, 0, w as u32, h as u32, 1]); i.shrink(); Ok(i)
    }
    /// A picture for a compressed texture, still empty, and where in the file each of its versions is and how long. None: not DXT1 or DXT5
    pub fn empty(d: &crate::pack::Dds, srgb: bool) -> Result<Option<(Image, Vec<(usize, usize)>)>, String> {
        let (w, h) = (d.w() as u32, d.h() as u32); let (format, block) = match (d.kind(), srgb) { (b"DXT1", true) => (VK_FORMAT_BC1_RGBA_SRGB_BLOCK, 8), (b"DXT1", _) => (VK_FORMAT_BC1_RGBA_UNORM_BLOCK, 8), (b"DXT5", true) => (VK_FORMAT_BC3_SRGB_BLOCK, 16), (b"DXT5", _) => (VK_FORMAT_BC3_UNORM_BLOCK, 16), _ => return Ok(None) };
        let (mut at, mut levels) = (128, vec![]); while levels.len() < d.mips().max(1).min(w.max(h).ilog2() as usize + 1) { let l = levels.len(); let size = ((w >> l).max(1).div_ceil(4) * (h >> l).max(1).div_ceil(4)) as usize * block; if at + size > d.bytes.len() { break; } levels.push((at, size)); at += size; } if levels.is_empty() { return Ok(None); }
        Ok(Some((Image::still(w, h, 1, levels.len() as u32, format)?, levels)))
    }
    /// As it is in the game's files, with its smaller versions
    pub fn compressed(d: &crate::pack::Dds, srgb: bool) -> Result<Option<Image>, String> {
        let Some((i, levels)) = Image::empty(d, srgb)? else { return Ok(None) }; let at: Vec<usize> = levels.iter().map(|l| l.0 - 128).collect(); let end = levels.iter().map(|l| l.0 + l.1).max().unwrap_or(128); i.send(&d.bytes[128..end], &at, [0, 0, i.w, i.h, 1]); Ok(Some(i))
    }
    /// Some rows of one version. `wait` is up to the caller
    pub fn rows(&self, level: u32, y: u32, h: u32, data: &[u8]) { let (b, o, _) = gpu().put(data); let (w, all) = ((self.w >> level).max(1), (self.h >> level).max(1)); unsafe { mt_fill_picture(b as Obj, o, self.image as Obj, level, 0, y, w, h.min(all - y), 1); } }
    /// Pixels read back. Slow
    pub fn read(&self) -> Result<Vec<u8>, String> { let g = gpu(); let _ = self.format; let b = Buffer::host(self.w as u64 * self.h as u64 * unsafe { mt_pixel(self.image as Obj) } as u64)?; g.wait(); unsafe { mt_read(self.image as Obj, b.buf as Obj); } g.flush()?; Ok(b.read().to_vec()) }
}
impl Drop for Image { fn drop(&mut self) { { let mut l = gpu().lock(); if l.late.is_some_and(|f| f.image == self.image) { l.late = None; } } // new settings replace the pictures: this one must not be shown afterwards
    let all = [self.image].into_iter().chain(std::mem::take(&mut self.views)).collect(); gpu().trash(Trash::Image(all, self.tex, std::mem::take(&mut self.store))); } }

// ---- ray tracing
/// Triangles of one material: addresses of the points (three f32 first) and of the numbers of the points. solid: without holes
#[derive(Clone, Copy)] pub struct Shape { pub points: u64, pub stride: u64, pub last: u32, pub index: u64, pub count: u32, pub solid: bool }
/// Something rays can hit. at: its handle
pub struct Accel { pub at: u64 }
impl Drop for Accel { fn drop(&mut self) { gpu().trash(Trash::Resource(self.at)); } }
/// Where a thing stands (rows of a 3x4 matrix), its number for the shaders, which rays see it
#[derive(Clone, Copy)] pub struct Stand { pub m: [f32; 12], pub id: u32, pub mask: u8, pub at: u64 }
#[repr(C)] #[derive(Clone, Copy)] struct RawStand { m: [f32; 12], options: u32, mask: u32, table: u32, kind: u32, id: u32 }

impl Accel {
    /// quick: made fast instead of being fast for the rays, for what changes while driving
    pub fn shapes(s: &[Shape], quick: bool) -> Result<Accel, String> { Ok(Accel::many(&[s.to_vec()], quick)?.remove(0)) }
    pub fn many(all: &[Vec<Shape>], quick: bool) -> Result<Vec<Accel>, String> {
        let find = |at: u64| -> Result<(Obj, u64), String> { let l = gpu().lock(); let (from, (size, b)) = l.places.range(..=at).next_back().ok_or("points for rays outside every buffer")?; if at - from < *size { Ok((*b as Obj, at - from)) } else { Err("points for rays outside every buffer".into()) } };
        all.iter().map(|s| { let raw: Vec<RawShape> = s.iter().map(|s| { let (points, points_at) = find(s.points)?; let (index, index_at) = if s.index > 0 { find(s.index)? } else { (NONE, 0) }; Ok(RawShape { points, points_at, stride: s.stride, index, index_at, count: s.count, solid: s.solid }) }).collect::<Result<_, String>>()?; let (mut size, mut work) = (0, 0); unsafe { mt_shapes(raw.as_ptr(), raw.len() as i32, quick, &mut size, &mut work); } Accel::build(size, work, false) }).collect()
    }
    /// Everything that is in the world now. Built again for each frame
    pub fn world(all: &[Stand]) -> Result<Accel, String> {
        let mut kinds: Vec<u64> = vec![]; let mut known = std::collections::HashMap::new(); let list: Vec<RawStand> = all.iter().map(|s| { let kind = *known.entry(s.at).or_insert_with(|| { kinds.push(s.at); kinds.len() as u32 - 1 }); RawStand { m: std::array::from_fn(|i| s.m[i % 3 * 4 + i / 3]), options: 1, mask: s.mask as u32, table: 0, kind, id: s.id } }).collect(); // columns there, rows here; options 1: both sides are hit
        let (b, o, _) = gpu().put(bytes(&list)); let (mut size, mut work) = (0, 0); unsafe { mt_stands(b as Obj, o, list.len() as i32, kinds.as_ptr().cast(), kinds.len() as i32, &mut size, &mut work); } let a = Accel::build(size, work, true)?; unsafe { mt_world(a.at as Obj); } Ok(a)
    }
    /// Most structures that `measure` takes at once
    pub const PRESS: usize = 64;
    /// Asks the card how small these could be. who: 0 while driving, 1 while loading, so that the two do not mix
    pub fn measure(all: &[&Accel], who: usize) {
        if all.is_empty() { return; } assert!(all.len() <= Accel::PRESS); let g = gpu(); g.wait(); if g.lock().press[who].is_none() { let b = Buffer::host(Accel::PRESS as u64 * 8).ok(); g.lock().press[who] = b; } let l = g.lock(); let Some(b) = &l.press[who] else { return }; b.fill(0, &[0; Accel::PRESS * 8]); for (i, a) in all.iter().enumerate() { unsafe { mt_measure(a.at as Obj, b.buf as Obj, i as u64 * 8); } }
    }
    /// The answers, when the frame with the question is done; None: not yet
    pub fn sizes(n: usize, who: usize) -> Option<Vec<u64>> { let l = gpu().lock(); let v: Vec<u64> = l.press[who].as_ref()?.read().chunks_exact(8).take(n).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect(); v.iter().all(|s| *s > 0).then_some(v) }
    /// The same without the room that the build did not need: about half. A barrier has to follow before rays use it
    pub fn pressed(&self, size: u64) -> Result<Accel, String> { made(unsafe { mt_press(self.at as Obj, size) }).map(|at| Accel { at }) }
    /// For loading: presses them all and waits for the card
    pub fn press(all: &mut [&mut Accel]) -> Result<(), String> {
        for part in all.chunks_mut(Accel::PRESS) { Accel::measure(&part.iter().map(|a| &**a).collect::<Vec<_>>(), 1); gpu().flush()?; let Some(s) = Accel::sizes(part.len(), 1) else { continue }; for (a, s) in part.iter_mut().zip(s) { **a = a.pressed(s)?; } gpu().wait(); } Ok(())
    }
    /// What metal.m was asked about last. Room to work in is shared: builds take pieces of it one after another and wait when it is full
    fn build(size: u64, work: u64, top: bool) -> Result<Accel, String> {
        let g = gpu(); let need = work + 256; let small = g.lock().scratch.as_ref().is_none_or(|s| s.size < need); if small { let new = Buffer::new(need.max(32 << 20))?; let old = { let mut l = g.lock(); l.scratch_used = 0; l.scratch.replace(new) }; drop(old); g.wait(); }
        let (b, at, turn) = { let mut l = g.lock(); let s = l.scratch.as_ref().unwrap(); let (b, all) = (s.buf, s.size); let turn = l.scratch_used + need > all; if turn { l.scratch_used = 0; } let at = l.scratch_used.next_multiple_of(256); l.scratch_used += need.next_multiple_of(256); (b, at, turn) }; if turn || top { g.wait(); } made(unsafe { mt_build(size, b as Obj, at) }).map(|at| Accel { at })
    }
}

// ---- MetalFX (fx.rs)
/// Pictures and the camera of one frame. jitter in pixels of the small picture; ms: since the last frame; angle: from top to bottom, radians
pub struct Seen<'a> { pub colour: &'a Image, pub depth: &'a Image, pub motion: &'a Image, pub out: &'a Image, pub before: Option<&'a Image>, pub jitter: [f32; 2], pub near: f32, pub angle: f32, pub ms: f32, pub fresh: bool, /* where the camera is and its three directions, each 1 long */ pub at: [f32; 3], pub up: [f32; 3], pub right: [f32; 3], pub ahead: [f32; 3] }
impl Seen<'_> { fn raw(&self) -> View { let o = |i: &Image| i.image as Obj; View { colour: o(self.colour), depth: o(self.depth), motion: o(self.motion), out: o(self.out), before: self.before.map_or(NONE, o), jitter: self.jitter, near: self.near, angle: self.angle, ms: self.ms, fresh: self.fresh, at: self.at, up: self.up, right: self.right, ahead: self.ahead } } }
/// Makes a small picture larger, from several frames
pub struct Larger(u64);
impl Larger {
    /// formats: colour, depth, motion, the finished one
    pub fn new(size: (u32, u32), full: (u32, u32), f: [VkFormat; 4]) -> Result<Larger, String> { made(unsafe { mt_fx_larger(size.0, size.1, full.0, full.1, f[0], f[1], f[2], f[3]) }).map(Larger) }
    pub fn go(&self, v: &Seen) { unsafe { mt_fx_larger_go(self.0 as Obj, &v.raw()); } }
}
impl Drop for Larger { fn drop(&mut self) { gpu().trash(Trash::Other(self.0)); } }
/// Makes the picture between the last frame and this one
pub struct Middle(u64);
impl Middle {
    pub fn new(size: (u32, u32), full: (u32, u32), f: [VkFormat; 3]) -> Result<Middle, String> { made(unsafe { mt_fx_between(NONE, size.0, size.1, full.0, full.1, f[0], f[1], f[2]) }).map(Middle) }
    pub fn go(&self, v: &Seen) { unsafe { mt_fx_between_go(self.0 as Obj, &v.raw()); } }
}
impl Drop for Middle { fn drop(&mut self) { gpu().trash(Trash::Other(self.0)); } }

// ---- the window
#[derive(Clone, Copy, PartialEq)] pub enum Sync { Screen, Newest, Now } // wait for the screen, show the newest picture, do not wait
pub static ALONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub struct Surface { layer: usize, room: (u32, u32), sync: (Sync, bool) }
impl Surface {
    /// scale: how many pixels of the screen are one of the desktop
    pub fn new(_: RawDisplayHandle, window: RawWindowHandle, scale: f64) -> Result<Surface, String> { let RawWindowHandle::AppKit(w) = window else { return Err("Metal cannot draw into such a window".into()) }; let l = crate::system::metal(w.ns_view.as_ptr(), scale); if l.is_null() { return Err("the window has no layer for Metal".into()); } Ok(Surface { layer: l as usize, room: (0, 0), sync: (Sync::Screen, false) }) }
    pub fn sized(mut self, room: (u32, u32)) -> Surface { self.room = room; self }
}
pub fn cstring(s: &str) -> CString { CString::new(s).unwrap_or_default() }
