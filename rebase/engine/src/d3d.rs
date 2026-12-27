//! AMD's networks of the FSR SDK run only in Direct3D 12, so there is a small Direct3D 12 device beside Vulkan in this program: pictures and fences are shared on the graphics card. Used by regen.rs (denoiser) and fsr.rs (upscaler, frame generation).
//! The libraries are AMD's own signed ones. They do not belong to the engine or its repository: they are taken from the folder "nr" (they come with OptiScaler).
use crate::{gpu::*, nr, pack::Res, vk::*};
use std::{ffi::{c_char, c_void, CStr}, mem::transmute, os::windows::ffi::OsStrExt, path::PathBuf, ptr::{null, null_mut}};

pub type P = *mut c_void; type Id = [u8; 16];
#[link(name = "kernel32")] extern "system" { fn LoadLibraryExW(n: *const u16, none: P, how: u32) -> P; fn GetProcAddress(m: P, n: *const c_char) -> *const c_void; }
const fn id(a: u32, b: u16, c: u16, d: [u8; 8]) -> Id { let (a, b, c) = (a.to_le_bytes(), b.to_le_bytes(), c.to_le_bytes()); [a[0], a[1], a[2], a[3], b[0], b[1], c[0], c[1], d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]] }
const FACTORY: Id = id(0x1bc6ea02, 0xef36, 0x464f, [0xbf, 0x0c, 0x21, 0xca, 0x39, 0xe5, 0x16, 0x8a]); const ADAPTER: Id = id(0x29038f61, 0x3839, 0x4626, [0x91, 0xfd, 0x08, 0x68, 0x79, 0x01, 0x1a, 0x05]);
const DEVICE: Id = id(0x189819f1, 0x1db6, 0x4b57, [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7]); const QUEUE: Id = id(0x0ec870a6, 0x5d7e, 0x4c22, [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed]); const ALLOCATOR: Id = id(0x6102dee4, 0xaf59, 0x4b09, [0xb9, 0x99, 0xb4, 0x4d, 0x73, 0xf0, 0x9b, 0x24]);
const LIST: Id = id(0x5b160d0f, 0xac1b, 0x4185, [0x8b, 0xa8, 0xb3, 0xae, 0x42, 0xa5, 0xa4, 0x55]); const FENCE: Id = id(0x0a753dcf, 0xc4d8, 0x4b91, [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76]); const RESOURCE: Id = id(0x696442be, 0xa72e, 0x4059, [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad]);

/// An object of Direct3D 12. Its functions are called by their number in the table of d3d12.h
struct Com(P);
impl Com { fn at(&self, i: usize) -> *const c_void { unsafe { *(*(self.0 as *const *const *const c_void)).add(i) } } }
impl Drop for Com { fn drop(&mut self) { if !self.0.is_null() { unsafe { transmute::<_, extern "system" fn(P) -> u32>(self.at(2))(self.0); } } } }
macro_rules! call { ($o:expr, $i:expr, ($($t:ty),*) -> $r:ty, $($a:expr),*) => {{ #[allow(unused_unsafe)] unsafe { transmute::<*const c_void, extern "system" fn(P $(, $t)*) -> $r>($o.at($i))($o.0 $(, $a)*) } }}; }
fn good(r: i32, what: &str) -> Res<()> { if r < 0 { Err(format!("{what}: {r:#x}")) } else { Ok(()) } }
fn made(what: &str, f: impl FnOnce(*mut P) -> i32) -> Res<Com> { let mut p = null_mut(); good(f(&mut p), what)?; Ok(Com(p)) }

#[repr(C)] #[derive(Clone, Copy)] pub struct Head { pub kind: u64, pub next: *const c_void }
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Pic { at: usize, kind: u32, format: u32, w: u32, h: u32, depth: u32, levels: u32, flags: u32, usage: u32, state: u32 }
#[repr(C)] struct Backend { head: Head, device: P }
#[repr(C)] struct Desc { dimension: u32, align: u64, w: u64, h: u32, layers: u16, levels: u16, format: u32, samples: [u32; 2], layout: u32, flags: u32 }
#[repr(C)] struct Barrier { kind: u32, flags: u32, at: P, part: u32, from: u32, to: u32 }
#[repr(C)] struct Version { head: Head, id: u64, name: *const c_char }
const READ: u32 = 0xC0; const WRITE: u32 = 0x8;

type Make = extern "C" fn(*mut P, *const c_void, *const c_void) -> u32; type Do = extern "C" fn(*mut P, *const c_void) -> u32;
#[derive(Clone, Copy)] struct Lib { make: Make, end: Do, set: Do, ask: Do, go: Do }
pub fn file(name: &str) -> Option<PathBuf> { let d = nr::folder()?; [d.join("OptiScaler"), d].into_iter().map(|d| d.join(name)).find(|f| f.is_file()) }
fn load(name: &std::ffi::OsStr, how: u32) -> Res<P> { let w: Vec<u16> = name.encode_wide().chain([0]).collect(); let m = unsafe { LoadLibraryExW(w.as_ptr(), null_mut(), how) }; if m.is_null() { Err(format!("{} does not load", name.to_string_lossy())) } else { Ok(m) } }
fn find(m: P, n: &CStr) -> Res<*const c_void> { let f = unsafe { GetProcAddress(m, n.as_ptr()) }; if f.is_null() { Err(format!("no {}", n.to_string_lossy())) } else { Ok(f) } }

/// Formats of shared pictures: Vulkan's, Direct3D's, AMD's
#[derive(Clone, Copy, PartialEq)] pub enum Kind { Half, Ten, Two, One }
impl Kind { fn of(self) -> (VkFormat, u32, u32) { match self { Kind::Half => (VK_FORMAT_R16G16B16A16_SFLOAT, 10, 4), Kind::Ten => (VK_FORMAT_A2B10G10R10_UNORM_PACK32, 24, 17), Kind::Two => (VK_FORMAT_R16G16_SFLOAT, 34, 18), Kind::One => (VK_FORMAT_R32_SFLOAT, 41, 28) } } }
/// A shared picture; out: the network writes it
#[derive(Clone, Copy)] pub struct Want { pub w: u32, pub h: u32, pub kind: Kind, pub out: bool }
const RING: usize = 4;
/// Fields are dropped in this order: first everything of Vulkan, the device of Direct3D 12 last. own: what the engine fills, and where the finished pictures come
pub struct Side { shared: Vec<Shared>, gates: [Gate; 2], pub own: Vec<Image>, want: Vec<Want>, lib: Lib, context: P, pics: Vec<Com>, fences: [Com; 2], lists: Vec<(Com, Com)>, queue: Com, device: Com, n: u64, name: &'static str, bad: bool }
impl Side {
    pub fn new(name: &'static str, dll: &str, want: &[Want]) -> Res<Side> {
        let g = gpu(); if !g.share { return Err("this graphics card cannot share pictures".into()); } let f = file(dll).ok_or(format!("no {dll} in the folder \"nr\""))?; let system = 0x800; // only from Windows' own folder
        let (dxgi, d3d, ffx) = (load("dxgi.dll".as_ref(), system)?, load("d3d12.dll".as_ref(), system)?, load(f.as_os_str(), 0x1100)?); let of = |n| -> Res<Do> { Ok(unsafe { transmute::<*const c_void, Do>(find(ffx, n)?) }) };
        let lib = Lib { make: unsafe { transmute::<*const c_void, Make>(find(ffx, c"ffxCreateContext")?) }, end: of(c"ffxDestroyContext")?, set: of(c"ffxConfigure")?, ask: of(c"ffxQuery")?, go: of(c"ffxDispatch")? };
        let factory = made("DXGI", |p| unsafe { transmute::<*const c_void, extern "system" fn(u32, *const Id, *mut P) -> i32>(find(dxgi, c"CreateDXGIFactory2").unwrap_or(null()))(0, &FACTORY, p) })?;
        let card = made("the same card in Direct3D", |p| call!(factory, 26, (u64, *const Id, *mut P) -> i32, u64::from_le_bytes(g.luid), &ADAPTER, p))?; let create = find(d3d, c"D3D12CreateDevice")?;
        let device = made("Direct3D 12", |p| unsafe { transmute::<*const c_void, extern "system" fn(P, u32, *const Id, *mut P) -> i32>(create)(card.0, 0xc000, &DEVICE, p) })?;
        let queue = made("a queue", |p| call!(device, 8, (*const [u32; 4], *const Id, *mut P) -> i32, &[0; 4], &QUEUE, p))?; let handle = |o: &Com| -> Res<usize> { let mut h = null_mut(); good(call!(device, 31, (P, *const c_void, u32, *const u16, *mut P) -> i32, o.0, null(), 0x1000_0000, null(), &mut h), "a shared handle")?; Ok(h as usize) };
        let fence = || made("a fence", |p| call!(device, 36, (u64, u32, *const Id, *mut P) -> i32, 0, 1, &FENCE, p)); let fences = [fence()?, fence()?]; let gates = [Gate::new(handle(&fences[0])?)?, Gate::new(handle(&fences[1])?)?];
        let (mut pics, mut shared, mut own) = (vec![], vec![], vec![]);
        for q in want { let (vk, dx, _) = q.kind.of(); let d = Desc { dimension: 3, align: 0, w: q.w as u64, h: q.h, layers: 1, levels: 1, format: dx, samples: [1, 0], layout: 0, flags: 0x21 | if q.out { 4 } else { 0 } }; // a target, used by two sides at once, also written by a shader
            let c = made("a shared picture", |p| call!(device, 27, (*const [u32; 5], u32, *const Desc, u32, *const c_void, *const Id, *mut P) -> i32, &[1, 0, 0, 0, 0], 1, &d, 0, null(), &RESOURCE, p))?; shared.push(Shared::new(handle(&c)?, q.w, q.h, vk)?); pics.push(c); own.push(Image::target(q.w, q.h, 1, if q.kind == Kind::Ten { VK_FORMAT_R16G16B16A16_SFLOAT } else { vk })?); }
        let mut lists = vec![]; for _ in 0..RING { let a = made("a list", |p| call!(device, 9, (u32, *const Id, *mut P) -> i32, 0, &ALLOCATOR, p))?; let l = made("a list", |p| call!(device, 12, (u32, u32, P, P, *const Id, *mut P) -> i32, 0, 0, a.0, null_mut(), &LIST, p))?; good(call!(l, 9, () -> i32,), "a list")?; lists.push((a, l)); }
        Ok(Side { shared, gates, own, want: want.to_vec(), lib, context: null_mut(), pics, fences, lists, queue, device, n: 0, name, bad: false })
    }
    /// Makes the network. desc: AMD's description of it, its `next` is set here
    pub fn make<T>(&mut self, desc: &mut T, head: fn(&mut T) -> &mut Head) -> Res<()> {
        let back = Backend { head: Head { kind: 2, next: head(desc).next }, device: self.device.0 }; head(desc).next = (&raw const back).cast();
        match (self.lib.make)(&mut self.context, (&raw const *desc).cast(), null()) { 0 => {} e => { self.context = null_mut(); return Err(format!("this graphics card or driver does not have {} ({e})", self.name)); } }
        if std::env::var_os("DSF_FSR").is_some() { let mut v = Version { head: Head { kind: 6, next: null() }, id: 0, name: null() }; let r = (self.lib.ask)(&mut self.context, (&raw mut v).cast::<c_void>()); crate::log!("{}: {}", self.name, if r == 0 && !v.name.is_null() { unsafe { CStr::from_ptr(v.name) }.to_string_lossy().into_owned() } else { format!("version not known ({r})") }); } Ok(())
    }
    pub fn pic(&self, i: usize) -> Pic { let q = self.want[i]; Pic { at: self.pics[i].0 as usize, kind: 2, format: q.kind.of().2, w: q.w, h: q.h, depth: 1, levels: 1, flags: 0, usage: if q.out { 2 } else { 0 }, state: if q.out { 2 } else { 12 } } }
    /// One call of AMD's library: an order for the graphics card, or a setting
    pub fn order<T>(&self, d: &T) -> Res<()> { let mut c = self.context; match (self.lib.go)(&mut c, (&raw const *d).cast()) { 0 => Ok(()), r => Err(format!("error {r}")) } }
    pub fn set<T>(&self, d: &T) -> Res<()> { let mut c = self.context; match (self.lib.set)(&mut c, (&raw const *d).cast()) { 0 => Ok(()), r => Err(format!("error {r} in the settings")) } }
    /// `own` is filled; `write` puts the work into the list. Afterwards the finished picture is in `to`, or in its own one. False: it did not work, `to` is as it was
    pub fn go(&mut self, to: Option<&Image>, write: impl FnOnce(&Side, P) -> Res<()>) -> bool {
        if self.bad { return false; } let g = gpu(); g.wait(); for (i, q) in self.want.iter().enumerate() { if !q.out { self.shared[i].fill(&self.own[i]); } } self.n += 1; let n = self.n;
        if let Err(e) = self.write(write) { crate::log!("{}: {e}", self.name); self.bad = true; return false; } let (_, l) = &self.lists[n as usize % RING];
        g.hand(&self.gates[0], n); call!(self.queue, 15, (P, u64) -> i32, self.fences[0].0, n); call!(self.queue, 10, (u32, *const P) -> (), 1, &l.0); // Vulkan has just been sent, and Direct3D tells when it is done in every case, so nobody waits for ever
        if call!(self.queue, 14, (P, u64) -> i32, self.fences[1].0, n) < 0 { self.bad = true; return false; } g.after(&self.gates[1], n); for (i, q) in self.want.iter().enumerate() { if q.out { self.shared[i].read(to.unwrap_or(&self.own[i])); } } true
    }
    fn write(&self, write: impl FnOnce(&Side, P) -> Res<()>) -> Res<()> {
        let (a, l) = &self.lists[self.n as usize % RING]; if self.n > RING as u64 { good(call!(self.fences[1], 9, (u64, P) -> i32, self.n - RING as u64, null_mut()), "waiting")?; } good(call!(a, 8, () -> i32,), "a list")?; good(call!(l, 10, (P, P) -> i32, a.0, null_mut()), "a list")?;
        let turn = |back: bool| { let b: Vec<Barrier> = self.want.iter().zip(&self.pics).map(|(q, p)| { let s = if q.out { WRITE } else { READ }; Barrier { kind: 0, flags: 0, at: p.0, part: !0, from: if back { s } else { 0 }, to: if back { 0 } else { s } } }).collect(); call!(l, 26, (u32, *const Barrier) -> (), b.len() as u32, b.as_ptr()); };
        turn(false); let r = write(self, l.0); turn(true); good(call!(l, 9, () -> i32,), "a list")?; r
    }
}
/// After a panic the other side may never answer, and waiting for it would hide the mistake behind a window that hangs
impl Drop for Side { fn drop(&mut self) { if std::thread::panicking() { return; } let g = gpu(); g.d.vkQueueWaitIdle(g.queue); if self.n > 0 && !self.bad { call!(self.fences[1], 9, (u64, P) -> i32, self.n, null_mut()); } if !self.context.is_null() { (self.lib.end)(&mut self.context, null()); } } }
