//! A headset, through OpenXR 1.0 (Khronos): Meta Quest over Link or Steam Link, Index, Pico and so on. The runtime of the headset's maker is asked directly, so there is no loader to carry along.
//! The structures are written by hand from openxr.h and openxr_platform.h (Apache-2.0 OR MIT), see tests/xr_layout.rs and `layouts`.
//! Order of a frame: `wait` (the runtime says when to begin, and where the eyes will be), `take` for each picture, `gpu().end`, `done`.
use crate::{system::{Library, Reach}, controls::LEVELS, gpu::{gpu, Image}, json::Json, math::*, pad::{self, Edges, Feel, Levels}, vk::*, win::Event};
use std::{ffi::{c_char, c_void, CStr, CString}, mem::zeroed, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::OnceLock, time::Instant};

type P = *const c_void; type M = *mut c_void;
macro_rules! say { ($($(#[$a:meta])* $n:ident { $($f:ident: $t:ty),* $(,)? })*) => { $($(#[$a])* #[repr(C)] #[derive(Clone, Copy)] pub struct $n { $(pub $f: $t),* } impl Default for $n { fn default() -> $n { /* numbers, addresses and lists of them: zero is a value of each */ unsafe { zeroed() } } })*
    /// Name, size and where each field lies, to compare with the headers
    pub fn layouts() -> String { let mut o = String::new(); $( o += &format!("{} {}{}\n", stringify!($n), size_of::<$n>(), [$(std::mem::offset_of!($n, $f)),*].map(|x| format!(" {x}")).concat()); )* o } } }
say! {
    Posef { turn: [f32; 4], at: [f32; 3] } Fovf { left: f32, right: f32, up: f32, down: f32 }
    LoaderInfo { kind: i32, version: u32, size: usize, low: u32, high: u32, api_low: u64, api_high: u64 } RuntimeRequest { kind: i32, version: u32, size: usize, interface: u32, api: u64, get: P }
    ApplicationInfo { name: [u8; 128], version: u32, engine: [u8; 128], engine_version: u32, api: u64 } InstanceCreateInfo { ty: i32, next: P, flags: u64, app: ApplicationInfo, layers_n: u32, layers: P, ext_n: u32, ext: *const *const c_char }
    SystemGetInfo { ty: i32, next: P, form: i32 } SystemProperties { ty: i32, next: M, system: u64, vendor: u32, name: [u8; 256], most: [u32; 3], tracking: [u32; 2] }
    GraphicsRequirements { ty: i32, next: M, least: u64, most: u64 } GraphicsBinding { ty: i32, next: P, instance: VkInstance, phys: VkPhysicalDevice, dev: VkDevice, family: u32, queue: u32 }
    SessionCreateInfo { ty: i32, next: P, flags: u64, system: u64 } SessionBeginInfo { ty: i32, next: P, views: i32 } SpaceCreateInfo { ty: i32, next: P, kind: i32, pose: Posef }
    ConfigurationView { ty: i32, next: M, w: u32, w_most: u32, h: u32, h_most: u32, samples: u32, samples_most: u32 }
    SwapchainCreateInfo { ty: i32, next: P, flags: u64, usage: u64, format: i64, samples: u32, w: u32, h: u32, faces: u32, layers: u32, levels: u32 } SwapchainImage { ty: i32, next: M, image: VkImage } ImageWaitInfo { ty: i32, next: P, timeout: i64 }
    /// For everything that has only a type and a next
    Bare { ty: i32, next: P }
    FrameState { ty: i32, next: M, time: i64, period: i64, draw: u32 } FrameEndInfo { ty: i32, next: P, time: i64, blend: i32, n: u32, layers: *const P }
    ViewLocateInfo { ty: i32, next: P, views: i32, time: i64, space: u64 } ViewState { ty: i32, next: M, flags: u64 } View { ty: i32, next: M, pose: Posef, fov: Fovf }
    SubImage { chain: u64, rect: [i32; 4], layer: u32 } ProjectionView { ty: i32, next: P, pose: Posef, fov: Fovf, sub: SubImage } LayerProjection { ty: i32, next: P, flags: u64, space: u64, n: u32, views: *const ProjectionView }
    LayerQuad { ty: i32, next: P, flags: u64, space: u64, eyes: i32, sub: SubImage, pose: Posef, size: [f32; 2] }
    EventBuffer { ty: i32, next: P, data: [u64; 500] } EventState { ty: i32, next: P, session: u64, state: i32, time: i64 }
    ActionSetCreateInfo { ty: i32, next: P, name: [u8; 64], shown: [u8; 128], priority: u32 } ActionCreateInfo { ty: i32, next: P, name: [u8; 64], kind: i32, paths_n: u32, paths: *const u64, shown: [u8; 128] }
    Binding { action: u64, path: u64 } ProfileBindings { ty: i32, next: P, profile: u64, n: u32, all: *const Binding } AttachInfo { ty: i32, next: P, n: u32, sets: *const u64 } ActiveSet { set: u64, path: u64 } SyncInfo { ty: i32, next: P, n: u32, sets: *const ActiveSet }
    ActionInfo { ty: i32, next: P, action: u64, path: u64 } StateBoolean { ty: i32, next: M, now: u32, changed: u32, time: i64, on: u32 } StateFloat { ty: i32, next: M, now: f32, changed: u32, time: i64, on: u32 } StateVector { ty: i32, next: M, now: [f32; 2], changed: u32, time: i64, on: u32 }
    HapticVibration { ty: i32, next: P, long: i64, frequency: f32, much: f32 }
}
macro_rules! calls { ($($n:ident($($t:ty),*);)*) => { #[allow(non_snake_case)] #[derive(Clone, Copy)] pub struct Calls { $($n: unsafe extern "system" fn($($t),*) -> i32),* }
    impl Calls { fn load(get: Get, at: u64) -> Result<Calls, String> { unsafe { Ok(Calls { $($n: { let mut f: P = null(); if get(at, concat!("xr", stringify!($n), "\0").as_ptr().cast(), &mut f) < 0 || f.is_null() { return Err(format!("the headset's program does not know xr{}", stringify!($n))); } std::mem::transmute::<P, unsafe extern "system" fn($($t),*) -> i32>(f) }),* }) } } } } }
type Get = unsafe extern "system" fn(u64, *const c_char, *mut P) -> i32;
calls! {
    DestroyInstance(u64); GetSystem(u64, *const SystemGetInfo, *mut u64); GetSystemProperties(u64, u64, *mut SystemProperties); PollEvent(u64, *mut EventBuffer);
    GetVulkanInstanceExtensionsKHR(u64, u64, u32, *mut u32, *mut u8); GetVulkanDeviceExtensionsKHR(u64, u64, u32, *mut u32, *mut u8); GetVulkanGraphicsDeviceKHR(u64, u64, VkInstance, *mut VkPhysicalDevice); GetVulkanGraphicsRequirementsKHR(u64, u64, *mut GraphicsRequirements);
    CreateSession(u64, *const SessionCreateInfo, *mut u64); DestroySession(u64); BeginSession(u64, *const SessionBeginInfo); EndSession(u64); CreateReferenceSpace(u64, *const SpaceCreateInfo, *mut u64); DestroySpace(u64);
    EnumerateViewConfigurationViews(u64, u64, i32, u32, *mut u32, *mut ConfigurationView); EnumerateSwapchainFormats(u64, u32, *mut u32, *mut i64); CreateSwapchain(u64, *const SwapchainCreateInfo, *mut u64); DestroySwapchain(u64); EnumerateSwapchainImages(u64, u32, *mut u32, *mut SwapchainImage);
    AcquireSwapchainImage(u64, *const Bare, *mut u32); WaitSwapchainImage(u64, *const ImageWaitInfo); ReleaseSwapchainImage(u64, *const Bare); WaitFrame(u64, *const Bare, *mut FrameState); BeginFrame(u64, *const Bare); EndFrame(u64, *const FrameEndInfo); LocateViews(u64, *const ViewLocateInfo, *mut ViewState, u32, *mut u32, *mut View);
    StringToPath(u64, *const c_char, *mut u64); CreateActionSet(u64, *const ActionSetCreateInfo, *mut u64); CreateAction(u64, *const ActionCreateInfo, *mut u64); SuggestInteractionProfileBindings(u64, *const ProfileBindings); AttachSessionActionSets(u64, *const AttachInfo); SyncActions(u64, *const SyncInfo);
    GetActionStateBoolean(u64, *const ActionInfo, *mut StateBoolean); GetActionStateFloat(u64, *const ActionInfo, *mut StateFloat); GetActionStateVector2f(u64, *const ActionInfo, *mut StateVector); ApplyHapticFeedback(u64, *const ActionInfo, *const HapticVibration);
}
const STEREO: i32 = 2; const API: u64 = 1 << 48; const NONE: P = null(); const FOREVER: i64 = i64::MAX;
fn ok(r: i32, what: &str) -> Result<(), String> { if r >= 0 { Ok(()) } else { Err(match r { -35 => "no headset is connected, or its program is not running".into(), -51 => "the headset's program does not answer".into(), _ => format!("OpenXR: {what} failed ({r})") }) } }
fn put<const N: usize>(s: &str) -> [u8; N] { let mut o = [0; N]; o[..s.len()].copy_from_slice(s.as_bytes()); o }

// ---- which runtime
#[cfg(windows)] #[link(name = "advapi32", kind = "raw-dylib")] extern "system" { fn RegGetValueW(root: isize, key: *const u16, value: *const u16, how: u32, kind: *mut u32, to: *mut u16, size: *mut u32) -> i32; fn RegOpenKeyExW(root: isize, key: *const u16, zero: u32, how: u32, to: *mut isize) -> i32; fn RegEnumValueW(key: isize, i: u32, name: *mut u16, n: *mut u32, none: M, kind: *mut u32, data: *mut u32, size: *mut u32) -> i32; fn RegCloseKey(key: isize) -> i32; }
#[cfg(windows)] fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
/// The descriptions of the runtimes this computer knows, the one that is set first. Those whose file is gone stay in the list, to be named in the message
#[cfg(unix)] fn known() -> Vec<PathBuf> { // the places of the specification of the loader
    if let Some(p) = std::env::var_os("XR_RUNTIME_JSON") { return vec![p.into()]; } let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default(); let own = std::env::var_os("XDG_CONFIG_HOME").map_or(home.join(".config"), PathBuf::from);
    [own, "/etc/xdg".into(), "/usr/local/share".into(), "/usr/share".into(), "/etc".into()].into_iter().map(|d| d.join("openxr/1/active_runtime.json")).filter(|p| p.is_file()).collect()
}
#[cfg(windows)] fn known() -> Vec<PathBuf> {
    if let Some(p) = std::env::var_os("XR_RUNTIME_JSON") { return vec![p.into()]; } const MACHINE: isize = 0x80000002u32 as i32 as isize; let key = wide("SOFTWARE\\Khronos\\OpenXR\\1"); let mut all: Vec<PathBuf> = vec![];
    unsafe {
        let mut b = [0u16; 1024]; let mut n = 2048; if RegGetValueW(MACHINE, key.as_ptr(), wide("ActiveRuntime").as_ptr(), 2, null_mut(), b.as_mut_ptr(), &mut n) == 0 { all.push(String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]).into()); }
        let mut k = 0; if RegOpenKeyExW(MACHINE, wide("SOFTWARE\\Khronos\\OpenXR\\1\\AvailableRuntimes").as_ptr(), 0, 0x20019, &mut k) == 0 { for i in 0.. { let (mut n, mut off, mut size) = (1024, 0u32, 4); if RegEnumValueW(k, i, b.as_mut_ptr(), &mut n, null_mut(), null_mut(), &mut off, &mut size) != 0 { break; } let p = PathBuf::from(String::from_utf16_lossy(&b[..n as usize])); if off == 0 && !all.contains(&p) { all.push(p); } } RegCloseKey(k); }
    } all
}
fn open(json: &Path) -> Result<Get, String> {
    let t = std::fs::read_to_string(json).map_err(|_| format!("{} is gone", json.display()))?; let j = Json::parse(t.trim_start_matches('\u{feff}')).map_err(|e| format!("{}: {e}", json.display()))?; let lib = j["runtime"]["library_path"].str().replace(['/', '\\'], std::path::MAIN_SEPARATOR_STR); if lib.is_empty() { return Err("the description names no library".into()); }
    let p = if lib.contains(std::path::MAIN_SEPARATOR) { json.parent().unwrap_or(Path::new("")).join(&lib) } else { lib.into() };
    unsafe {
        let f = Library::open(p.as_os_str(), if p.is_absolute() { Reach::Beside } else { Reach::Any })?.get(c"xrNegotiateLoaderRuntimeInterface"); if f.is_null() { return Err("not a runtime of OpenXR".into()); }
        let f: unsafe extern "system" fn(*const LoaderInfo, *mut RuntimeRequest) -> i32 = std::mem::transmute(f); let i = LoaderInfo { kind: 1, version: 1, size: size_of::<LoaderInfo>(), low: 1, high: 1, api_low: API, api_high: API | 0xFFFF_FFFF_FFFF }; let mut r = RuntimeRequest { kind: 3, version: 1, size: size_of::<RuntimeRequest>(), ..Default::default() };
        ok(f(&i, &mut r), "the first question")?; if r.get.is_null() { return Err("the runtime gives no functions".into()); } Ok(std::mem::transmute::<P, Get>(r.get))
    }
}

/// The program of the headset, before the graphics card is opened
pub struct Runtime { c: Calls, instance: u64, system: u64, pub name: String, pub pretend: bool }
static HERE: OnceLock<Runtime> = OnceLock::new();
pub fn here() -> Option<&'static Runtime> { HERE.get() }
/// Has to come before `gpu::start`: the headset says which extensions of Vulkan it wants. pretend: no headset, see `mod pretend`
pub fn begin(pretend: bool) -> Result<(), String> {
    if pretend { let _ = HERE.set(Runtime::new(pretend::get, true)?); return Ok(()); } let all = known(); if all.is_empty() { return Err("this computer has no program for a headset (OpenXR). For a Quest: Meta Horizon Link or SteamVR".into()); }
    let mut why = vec![]; for p in &all { match open(p).and_then(|g| Runtime::new(g, false)) { Ok(r) => { crate::log::note(&format!("headset: {} through {}", r.name, p.display())); let _ = HERE.set(r); return Ok(()); } Err(e) => why.push(e) } } Err(why.join("\n"))
}
impl Runtime {
    fn new(get: Get, pretend: bool) -> Result<Runtime, String> { unsafe {
        let mut f: P = null(); ok(get(0, c"xrCreateInstance".as_ptr(), &mut f), "starting")?; if f.is_null() { return Err("OpenXR: no xrCreateInstance".into()); } let create: unsafe extern "system" fn(*const InstanceCreateInfo, *mut u64) -> i32 = std::mem::transmute(f);
        let ext = [c"XR_KHR_vulkan_enable".as_ptr()]; let app = ApplicationInfo { name: put("ReDSF"), version: 1, engine: put("ReDSF"), engine_version: 1, api: API }; let mut instance = 0; ok(create(&InstanceCreateInfo { ty: 3, app, ext_n: 1, ext: ext.as_ptr(), ..Default::default() }, &mut instance), "starting")?;
        let c = Calls::load(get, instance)?; let mut system = 0; if let Err(e) = ok((c.GetSystem)(instance, &SystemGetInfo { ty: 4, form: 1, ..Default::default() }, &mut system), "looking for the headset") { (c.DestroyInstance)(instance); return Err(e); }
        let mut p = SystemProperties { ty: 5, ..Default::default() }; (c.GetSystemProperties)(instance, system, &mut p); let name = String::from_utf8_lossy(p.name.split(|b| *b == 0).next().unwrap_or(&[])).into_owned(); Ok(Runtime { c, instance, system, name, pretend })
    } }
    fn list(&self, f: unsafe extern "system" fn(u64, u64, u32, *mut u32, *mut u8) -> i32) -> Vec<CString> { unsafe { let mut n = 0; if f(self.instance, self.system, 0, &mut n, null_mut()) < 0 { return vec![]; } let mut b = vec![0u8; n as usize + 1]; f(self.instance, self.system, n, &mut n, b.as_mut_ptr()); b.split(|c| *c == 0 || *c == b' ').filter(|w| !w.is_empty()).filter_map(|w| CString::new(w).ok()).collect() } }
    /// Extensions for the instance and for the device
    pub fn wants(&self) -> [Vec<CString>; 2] { [self.list(self.c.GetVulkanInstanceExtensionsKHR), self.list(self.c.GetVulkanDeviceExtensionsKHR)] }
    /// The card the headset hangs on
    pub fn card(&self, vk: VkInstance) -> Option<VkPhysicalDevice> { let mut p = Default::default(); (unsafe { (self.c.GetVulkanGraphicsDeviceKHR)(self.instance, self.system, vk, &mut p) } >= 0).then_some(p) }
}

// ---- places
/// What an eye sees: where it is, how it is turned (x, y, z, w), and the slopes of the edges of its picture to the left, right, up and down. Metres from the place that counts as the middle, x right, y up, z back
#[derive(Clone, Copy, Debug)] pub struct Eye { pub at: V3, pub turn: [f64; 4], pub edges: [f64; 4] }
pub fn rotate(q: [f64; 4], v: V3) -> V3 { let u = [q[0], q[1], q[2]]; let t = mulk(cross(u, v), 2.); add(add(v, t, q[3]), cross(u, t), 1.) }
fn times(a: [f64; 4], b: [f64; 4]) -> [f64; 4] { let (u, v) = ([a[0], a[1], a[2]], [b[0], b[1], b[2]]); let w = add(add(cross(u, v), v, a[3]), u, b[3]); [w[0], w[1], w[2], a[3] * b[3] - dot(u, v)] }
/// Where the middle of the headset's room is in the city: its place and its axes to the right, up and back
#[derive(Clone, Copy, Debug)] pub struct Base { pub at: V3, pub x: V3, pub y: V3, pub z: V3 }
impl Base {
    /// Standing level, looking along `dir`
    pub fn level(at: V3, dir: V3) -> Base { let z = norm([-dir[0], 0., -dir[2]]); Base { at, x: cross([0., 1., 0.], z), y: [0., 1., 0.], z } }
    pub fn out(&self, v: V3) -> V3 { add(add(mulk(self.x, v[0]), self.y, v[1]), self.z, v[2]) }
    pub fn inward(&self, v: V3) -> V3 { [dot(v, self.x), dot(v, self.y), dot(v, self.z)] }
    /// The camera of an eye. Its picture is not symmetrical, so rz is not the middle of the picture but still the way the eye looks, plus what the picture is moved by
    pub fn camera(&self, e: &Eye, near: f64) -> Cam {
        let [x, y, z] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|a| self.out(rotate(e.turn, a))); let [l, r, u, d] = e.edges; let (w, h) = (r - l, u - d); let col = |i: usize| [(x[i] * 2. + z[i] * (r + l)) / w, (y[i] * 2. + z[i] * (u + d)) / h, 0., -z[i]];
        let (a, b, c) = (col(0), col(1), col(2)); Cam { vp: [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3], c[0], c[1], c[2], c[3], 0., 0., near, 0.], rx: mulk(x, w / 2.), ry: mulk(y, h / 2.), rz: add(add(mulk(z, -1.), x, (r + l) / 2.), y, (u + d) / 2.), right: x, up: y, eye: add(self.at, self.out(e.at), 1.) }
    }
}
/// A flat picture in the room: how far away, its slopes from the middle to the edge across and up, and the way to its middle, seen from the middle of the room
#[derive(Clone, Copy, Debug)] pub struct Sheet { pub far: f64, pub wide: f64, pub tall: f64, pub dir: V3 }
impl Sheet { fn pose(&self) -> Posef { let d = norm(self.dir); let (yaw, pitch) = ((-d[0]).atan2(-d[2]) / 2., d[1].clamp(-1., 1.).asin() / 2.); let q = times([0., yaw.sin(), 0., yaw.cos()], [pitch.sin(), 0., 0., pitch.cos()]); Posef { turn: q.map(|x| x as f32), at: mulk(d, self.far).map(|x| x as f32) } } }

// ---- the session
struct Chain { h: u64, images: Vec<VkImage>, w: u32, h_: u32, held: bool }
/// The parts of the controllers, in the order of the actions: name, kind (1 button, 2 trigger, 3 stick), path for Touch
const PARTS: [(&str, i32, &str); 14] = [("stick_left", 3, "left/input/thumbstick"), ("stick_right", 3, "right/input/thumbstick"), ("trigger_left", 2, "left/input/trigger/value"), ("trigger_right", 2, "right/input/trigger/value"), ("grip_left", 2, "left/input/squeeze/value"), ("grip_right", 2, "right/input/squeeze/value"),
    ("a", 1, "right/input/a/click"), ("b", 1, "right/input/b/click"), ("x", 1, "left/input/x/click"), ("y", 1, "left/input/y/click"), ("menu", 1, "left/input/menu/click"), ("press_left", 1, "left/input/thumbstick/click"), ("press_right", 1, "right/input/thumbstick/click"), ("shake", 100, "left/output/haptic")];
/// Touch as a pad: sticks and triggers as they are (up is up in OpenXR and down for SDL), the grips as the shoulder buttons, the one menu button as Start. There is no cross
fn touch(sticks: [[f32; 2]; 2], pulls: [f32; 4], buttons: [bool; 7]) -> Levels {
    let i = |x: f32| (x.clamp(-1., 1.) * 32767.) as i16; let [a, b, x, y, menu, left, right] = buttons; let mut bits = 0; for (on, k) in [(a, 0), (b, 1), (x, 2), (y, 3), (menu, 6), (left, 7), (right, 8), (pulls[2] > 0.5, 9), (pulls[3] > 0.5, 10)] { bits |= (on as u32) << k; }
    pad::levels([i(sticks[0][0]), i(-sticks[0][1]), i(sticks[1][0]), i(-sticks[1][1]), i(pulls[0]), i(pulls[1])], bits)
}
// Both eyes use one renderer size. Honour the smaller maximum on asymmetric displays.
fn stereo_size([a, b]: [ConfigurationView; 2]) -> Result<(u32, u32), String> {
    let w = a.w.max(b.w).min(a.w_most).min(b.w_most);
    let h = a.h.max(b.h).min(a.h_most).min(b.h_most);
    if w < 16 || h < 16 { return Err("OpenXR: unusable view size".into()); }
    Ok((w, h))
}

pub struct Headset { r: &'static Runtime, session: u64, space: u64, placed: ([f64; 4], V3), centred: bool, state: i32, running: bool, chains: Vec<Chain>, pub size: (u32, u32), time: i64, open: bool, seen: [View; 2], set: u64, actions: Vec<u64>, hands: [u64; 2], edges: Edges, began: Instant, felt: Instant, pub levels: Levels, /* the headset's program asked us to go */ pub over: bool, /* are the controllers in the hands */ pub touch: bool }
impl Headset {
    /// After the graphics card. sheet: size of the picture for menu and instruments
    pub fn new(sheet: (u32, u32)) -> Result<Headset, String> { unsafe {
        let r = here().ok_or("no headset")?; let c = &r.c; let (at, sys) = (r.instance, r.system); let mut q = GraphicsRequirements { ty: 1000025002, ..Default::default() }; ok((c.GetVulkanGraphicsRequirementsKHR)(at, sys, &mut q), "asking for the version of Vulkan")?;
        let g = gpu(); let (instance, phys, family) = g.root(); let b = GraphicsBinding { ty: 1000025000, instance, phys, dev: g.dev, family, ..Default::default() }; let mut session = 0; ok((c.CreateSession)(at, &SessionCreateInfo { ty: 8, next: (&raw const b).cast(), system: sys, ..Default::default() }, &mut session), "opening the headset")?;
        let mut h = Headset { r, session, space: 0, placed: ([0., 0., 0., 1.], [0.; 3]), centred: false, state: 0, running: false, chains: vec![], size: (0, 0), time: 0, open: false, seen: Default::default(), set: 0, actions: vec![], hands: [0; 2], edges: Edges::default(), began: Instant::now(), felt: Instant::now(), levels: [0.; LEVELS], over: false, touch: false }; h.place(Posef { turn: [0., 0., 0., 1.], at: [0.; 3] })?;
        let mut n = 0; ok((c.EnumerateViewConfigurationViews)(at, sys, STEREO, 0, &mut n, null_mut()), "asking for the size of the picture")?; if n != 2 { return Err(format!("the headset wants {n} pictures instead of two")); } let mut v = [ConfigurationView { ty: 41, ..Default::default() }; 2]; ok((c.EnumerateViewConfigurationViews)(at, sys, STEREO, 2, &mut n, v.as_mut_ptr()), "asking for the size of the picture")?;
        h.size = stereo_size(v)?; let mut n = 0; ok((c.EnumerateSwapchainFormats)(session, 0, &mut n, null_mut()), "asking for the format")?; let mut f = vec![0i64; n as usize]; ok((c.EnumerateSwapchainFormats)(session, n, &mut n, f.as_mut_ptr()), "asking for the format")?;
        if !f.contains(&(VK_FORMAT_R8G8B8A8_SRGB as i64)) { return Err(format!("the headset takes no pictures in R8G8B8A8 sRGB, only {f:?}")); } for (w, t) in [h.size, h.size, sheet] { let k = h.chain(w, t)?; h.chains.push(k); }
        if let Err(e) = h.controllers() { crate::log!("the controllers: {e}"); } crate::log::note(&format!("headset {}: {}x{} for each eye", r.name, h.size.0, h.size.1)); Ok(h)
    } }
    fn chain(&self, w: u32, h: u32) -> Result<Chain, String> { unsafe {
        let c = &self.r.c; let i = SwapchainCreateInfo { ty: 9, usage: 1 | 16, format: VK_FORMAT_R8G8B8A8_SRGB as i64, samples: 1, w, h, faces: 1, layers: 1, levels: 1, ..Default::default() }; let mut k = 0; ok((c.CreateSwapchain)(self.session, &i, &mut k), "making the pictures")?;
        let mut n = 0; ok((c.EnumerateSwapchainImages)(k, 0, &mut n, null_mut()), "making the pictures")?; let mut l = vec![SwapchainImage { ty: 1000025001, ..Default::default() }; n as usize]; ok((c.EnumerateSwapchainImages)(k, n, &mut n, l.as_mut_ptr()), "making the pictures")?; Ok(Chain { h: k, images: l.iter().map(|i| i.image).collect(), w, h_: h, held: false })
    } }
    fn controllers(&mut self) -> Result<(), String> { unsafe {
        let c = &self.r.c; let at = self.r.instance; let path = |s: &str| { let s = CString::new(s).unwrap_or_default(); let mut p = 0; ok((c.StringToPath)(at, s.as_ptr(), &mut p), "a path").map(|_| p) }; self.hands = [path("/user/hand/left")?, path("/user/hand/right")?];
        ok((c.CreateActionSet)(at, &ActionSetCreateInfo { ty: 28, name: put("driving"), shown: put("Driving"), ..Default::default() }, &mut self.set), "the actions")?; let mut all = vec![];
        for (name, kind, to) in PARTS { let mut a = 0; let i = ActionCreateInfo { ty: 29, name: put(name), kind, shown: put(&name.replace('_', " ")), paths_n: if kind == 100 { 2 } else { 0 }, paths: self.hands.as_ptr(), ..Default::default() }; ok((c.CreateAction)(self.set, &i, &mut a), name)?; self.actions.push(a); all.push(Binding { action: a, path: path(&format!("/user/hand/{to}"))? }); }
        all.push(Binding { action: self.actions[13], path: path("/user/hand/right/output/haptic")? }); ok((c.SuggestInteractionProfileBindings)(at, &ProfileBindings { ty: 51, profile: path("/interaction_profiles/oculus/touch_controller")?, n: all.len() as u32, all: all.as_ptr(), ..Default::default() }), "the buttons")?;
        ok((c.AttachSessionActionSets)(self.session, &AttachInfo { ty: 60, n: 1, sets: &self.set, ..Default::default() }), "the actions")
    } }
    /// Another middle of the room
    fn place(&mut self, pose: Posef) -> Result<(), String> { let c = &self.r.c; let mut s = 0; ok(unsafe { (c.CreateReferenceSpace)(self.session, &SpaceCreateInfo { ty: 37, kind: 2, pose, ..Default::default() }, &mut s) }, "the room")?; if self.space != 0 { unsafe { (c.DestroySpace)(self.space); } } self.space = s; Ok(()) }
    /// From the next picture on the head is in the middle and looks ahead
    pub fn centre(&mut self) { self.centred = false; }
    /// News from the headset, and what the controllers do
    pub fn step(&mut self) -> Vec<Event> { unsafe {
        let c = &self.r.c; loop { let mut e = EventBuffer { ty: 16, ..Default::default() }; if (c.PollEvent)(self.r.instance, &mut e) != 0 { break; }
            match e.ty { 17 => self.over = true, 18 => { let s: &EventState = &*(&raw const e).cast(); self.state = s.state; crate::log::note(&format!("headset: state {}", s.state));
                match s.state { 2 => { self.running = (c.BeginSession)(self.session, &SessionBeginInfo { ty: 10, views: STEREO, ..Default::default() }) >= 0; } 6 => { (c.EndSession)(self.session); self.running = false; } 7 | 8 => { self.running = false; self.over = true; } _ => {} } } _ => {} } }
        self.levels = [0.; LEVELS]; self.touch = false; if self.running && self.actions.len() == PARTS.len() { let a = ActiveSet { set: self.set, path: 0 }; if (c.SyncActions)(self.session, &SyncInfo { ty: 61, n: 1, sets: &a, ..Default::default() }) == 0 {
            let of = |k: usize| ActionInfo { ty: 58, action: self.actions[k], ..Default::default() }; let mut on = false; let mut sticks = [[0.; 2]; 2]; let mut pulls = [0.; 4]; let mut buttons = [false; 7];
            for (k, s) in sticks.iter_mut().enumerate() { let mut v = StateVector { ty: 25, ..Default::default() }; if (c.GetActionStateVector2f)(self.session, &of(k), &mut v) >= 0 && v.on != 0 { on = true; *s = v.now; } }
            for (k, s) in pulls.iter_mut().enumerate() { let mut v = StateFloat { ty: 24, ..Default::default() }; if (c.GetActionStateFloat)(self.session, &of(k + 2), &mut v) >= 0 && v.on != 0 { *s = v.now; } }
            for (k, s) in buttons.iter_mut().enumerate() { let mut v = StateBoolean { ty: 23, ..Default::default() }; if (c.GetActionStateBoolean)(self.session, &of(k + 6), &mut v) >= 0 && v.on != 0 { *s = v.now != 0; } } self.touch = on; self.levels = touch(sticks, pulls, buttons);
        } } self.edges.step(&self.levels, self.began.elapsed().as_secs_f64())
    } }
    pub fn feel(&mut self, f: &Feel) { let much = f.low.max(f.high).clamp(0., 1.) as f32; if !self.touch || much < 0.02 || self.felt.elapsed().as_millis() < 40 { return; } self.felt = Instant::now(); for path in self.hands { unsafe { (self.r.c.ApplyHapticFeedback)(self.session, &ActionInfo { ty: 59, action: self.actions[13], path, ..Default::default() }, &HapticVibration { ty: 13, long: 60_000_000, much, ..Default::default() }); } } }
    /// Is the headset on somebody's head, so far as its program shows our pictures
    pub fn running(&self) -> bool { self.running }
    /// Waits for the right moment to begin a frame. Where the eyes will be; None: nothing to draw now
    pub fn wait(&mut self) -> Result<Option<[Eye; 2]>, String> { unsafe {
        if !self.running { return Ok(None); } let c = &self.r.c; let mut f = FrameState { ty: 44, ..Default::default() }; ok((c.WaitFrame)(self.session, &Bare { ty: 33, next: NONE }, &mut f), "waiting for the frame")?; ok((c.BeginFrame)(self.session, &Bare { ty: 46, next: NONE }), "beginning the frame")?; self.time = f.time; self.open = true;
        let eyes = if f.draw != 0 { self.eyes()? } else { None }; if eyes.is_none() { self.show(&[])?; } Ok(eyes)
    } }
    fn eyes(&mut self) -> Result<Option<[Eye; 2]>, String> {
        for _ in 0..2 {
            let mut s = ViewState { ty: 11, ..Default::default() }; let mut v = [View { ty: 7, ..Default::default() }; 2]; let mut n = 0; ok(unsafe { (self.r.c.LocateViews)(self.session, &ViewLocateInfo { ty: 6, views: STEREO, time: self.time, space: self.space, ..Default::default() }, &mut s, 2, &mut n, v.as_mut_ptr()) }, "asking where the eyes are")?; if s.flags & 3 != 3 || n != 2 { return Ok(None); }
            self.seen = v; let e = v.map(|v| Eye { at: v.pose.at.map(|x| x as f64), turn: v.pose.turn.map(|x| x as f64), edges: [v.fov.left, v.fov.right, v.fov.up, v.fov.down].map(|a| (a as f64).tan()) }); if !self.centred {
                // the first time, or asked for: the head becomes the middle of the room, turned the way it looks but level
                let (was, from) = self.placed; let mid = mulk(add(e[0].at, e[1].at, 1.), 0.5); let back = rotate(e[0].turn, [0., 0., 1.]); let yaw = back[0].atan2(back[2]) / 2.; let new = (times(was, [0., yaw.sin(), 0., yaw.cos()]), add(from, rotate(was, mid), 1.)); self.place(Posef { turn: new.0.map(|x| x as f32), at: new.1.map(|x| x as f32) })?; self.placed = new; self.centred = true; continue; } return Ok(Some(e));
        } Ok(None)
    }
    /// Copies a finished picture for the headset: 0 and 1 the eyes, 2 the sheet
    pub fn take(&mut self, i: usize, from: &Image) -> Result<(), String> {
        let c = &self.r.c; let k = &mut self.chains[i]; if (from.w, from.h) != (k.w, k.h_) { return Err(format!("a picture of {}x{} for {}x{}", from.w, from.h, k.w, k.h_)); } let mut n = 0;
        unsafe { ok((c.AcquireSwapchainImage)(k.h, &Bare { ty: 55, next: NONE }, &mut n), "taking a picture")?; k.held = true; ok((c.WaitSwapchainImage)(k.h, &ImageWaitInfo { ty: 56, timeout: FOREVER, ..Default::default() }), "waiting for a picture")?; } let image = k.images.get(n as usize).ok_or("OpenXR: invalid swapchain index")?; gpu().over(from, *image); Ok(())
    }
    /// The size of the window changed, so does the sheet
    pub fn sheet(&mut self, w: u32, h: u32) -> Result<(), String> { if (self.chains[2].w, self.chains[2].h_) == (w, h) { return Ok(()); } let g = gpu(); g.flush()?; let replacement = self.chain(w, h)?; unsafe { (self.r.c.DestroySwapchain)(self.chains[2].h); } self.chains[2] = replacement; Ok(()) }
    /// After the graphics card got its work: shows the pictures
    pub fn done(&mut self, sheet: Option<Sheet>) -> Result<(), String> {
        let c = &self.r.c; for k in self.chains.iter_mut().filter(|k| k.held) { ok(unsafe { (c.ReleaseSwapchainImage)(k.h, &Bare { ty: 57, next: NONE }) }, "giving a picture back")?; k.held = false; } if !self.open { return Ok(()); }
        let sub = |k: &Chain| SubImage { chain: k.h, rect: [0, 0, k.w as i32, k.h_ as i32], layer: 0 }; let views = [0, 1].map(|i| ProjectionView { ty: 48, pose: self.seen[i].pose, fov: self.seen[i].fov, sub: sub(&self.chains[i]), ..Default::default() }); let world = LayerProjection { ty: 35, space: self.space, n: 2, views: views.as_ptr(), ..Default::default() };
        let quad = sheet.map(|s| LayerQuad { ty: 36, flags: 2, space: self.space, sub: sub(&self.chains[2]), pose: s.pose(), size: [2. * s.far * s.wide, 2. * s.far * s.tall].map(|x| x as f32), ..Default::default() }); let mut all: Vec<P> = vec![(&raw const world).cast()]; if let Some(q) = &quad { all.push((q as *const LayerQuad).cast()); } self.show(&all)
    }
    fn show(&mut self, all: &[P]) -> Result<(), String> { self.open = false; ok(unsafe { (self.r.c.EndFrame)(self.session, &FrameEndInfo { ty: 12, time: self.time, blend: 1, n: all.len() as u32, layers: all.as_ptr(), ..Default::default() }) }, "showing the pictures") }
}
impl Drop for Headset { fn drop(&mut self) { let (g, c) = (gpu(), &self.r.c); g.idle(); unsafe { if self.open { let _ = self.show(&[]); } /* EndSession is only legal on STOPPING, handled by step. */ for k in &self.chains { (c.DestroySwapchain)(k.h); } (c.DestroySession)(self.session); (c.DestroyInstance)(self.r.instance); } } }

/// A headset that is not there: the same functions, answered by us. For the tests, and to see the pictures of both eyes without one (`--vr pretend`). It is strict about the order of the calls; every mistake is counted
pub mod pretend {
    use super::*; use std::sync::Mutex;
    #[derive(Default)] struct State { told: i32, states: Vec<i32>, chains: Vec<(Vec<Image>, usize, bool, bool)>, frame: u8, frames: u64, room: Vec<Posef>, wrong: Vec<String>, layers: Vec<i32>, sheet: Option<LayerQuad> }
    unsafe impl Send for State {} // the addresses in it are only looked at, never followed
    static S: Mutex<Option<State>> = Mutex::new(None);
    fn with<T>(f: impl FnOnce(&mut State) -> T) -> T { f(S.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(State::default)) }
    fn right(s: &mut State, yes: bool, what: &str) -> i32 { if yes { 0 } else { s.wrong.push(what.into()); -1 } }
    /// Frames shown, kinds of the layers of the last one, mistakes
    pub fn report() -> (u64, Vec<i32>, Vec<String>) { with(|s| (s.frames, s.layers.clone(), s.wrong.clone())) }
    pub fn sheet() -> Option<([f32; 3], [f32; 2])> { with(|s| s.sheet.map(|q| (q.pose.at, q.size))) }
    pub const SIZE: (u32, u32) = (2064, 2208); /* a Quest 3, from memory; so are the angles */ const ANGLES: [f32; 4] = [-54., 40., 44., -52.];
    // Every callback must have the signature the runtime advertised, even
    // where it has no work to do. Extra arguments are not allowed by Rust.
    unsafe extern "system" fn close(_: u64) -> i32 { 0 }
    unsafe extern "system" fn accept<T>(_: u64, _: *const T) -> i32 { 0 }
    unsafe extern "system" fn requirements(_: u64, _: u64, r: *mut GraphicsRequirements) -> i32 {
        (*r).least = API;
        (*r).most = API | 0xffff_ffff_ffff;
        with(|s| right(s, (*r).ty == 1000025002, "graphics requirements"))
    }
    unsafe extern "system" fn inactive<T>(_: u64, _: *const ActionInfo, _: *mut T) -> i32 { 0 }
    unsafe extern "system" fn vibrate(_: u64, _: *const ActionInfo, _: *const HapticVibration) -> i32 { 0 }
    unsafe extern "system" fn create(i: *const InstanceCreateInfo, o: *mut u64) -> i32 { *o = 1; let i = &*i; with(|s| right(s, i.ty == 3 && i.ext_n == 1 && CStr::from_ptr(*i.ext) == c"XR_KHR_vulkan_enable" && i.app.api >> 48 == 1, "instance")) }
    unsafe extern "system" fn system(_: u64, i: *const SystemGetInfo, o: *mut u64) -> i32 { *o = 2; with(|s| right(s, (*i).form == 1, "system")) }
    unsafe extern "system" fn about(_: u64, _: u64, o: *mut SystemProperties) -> i32 { (*o).name = put("a pretended headset"); 0 }
    unsafe extern "system" fn none(_: u64, _: u64, _: u32, n: *mut u32, o: *mut u8) -> i32 { *n = 1; if !o.is_null() { *o = 0; } 0 }
    unsafe extern "system" fn card(_: u64, _: u64, _: VkInstance, _: *mut VkPhysicalDevice) -> i32 { -1 } // the engine chooses
    unsafe extern "system" fn session(_: u64, i: *const SessionCreateInfo, o: *mut u64) -> i32 { *o = 3; let b = &*(*i).next.cast::<GraphicsBinding>(); with(|s| { s.states = vec![5, 4, 3, 2, 1]; right(s, b.ty == 1000025000 && b.dev != Default::default() && b.phys != Default::default(), "session") }) }
    unsafe extern "system" fn poll(_: u64, o: *mut EventBuffer) -> i32 { with(|s| match s.states.pop() { Some(n) => { s.told = n; *o.cast::<EventState>() = EventState { ty: 18, session: 3, state: n, ..Default::default() }; 0 } None => 4 }) }
    unsafe extern "system" fn start(_: u64, i: *const SessionBeginInfo) -> i32 { with(|s| right(s, (*i).views == STEREO && s.told == 2, "begin")) }
    unsafe extern "system" fn space(_: u64, i: *const SpaceCreateInfo, o: *mut u64) -> i32 { with(|s| { s.room.push((*i).pose); *o = 100 + s.room.len() as u64 - 1; right(s, (*i).kind == 2, "space") }) }
    unsafe extern "system" fn sizes(_: u64, _: u64, _: i32, n: u32, o: *mut u32, v: *mut ConfigurationView) -> i32 { *o = 2; for i in 0..n as usize { let v = &mut *v.add(i); (v.w, v.w_most, v.h, v.h_most) = (SIZE.0, 4096, SIZE.1, 4096); } 0 }
    unsafe extern "system" fn formats(_: u64, n: u32, o: *mut u32, v: *mut i64) -> i32 { *o = 1; if n > 0 { *v = VK_FORMAT_R8G8B8A8_SRGB as i64; } 0 }
    unsafe extern "system" fn chain(_: u64, i: *const SwapchainCreateInfo, o: *mut u64) -> i32 { let i = &*i; let l: Result<Vec<_>, _> = (0..3).map(|_| Image::target(i.w, i.h, 1, i.format as VkFormat)).collect(); let Ok(l) = l else { return -2 }; with(|s| { s.chains.push((l, 0, false, false)); *o = 200 + s.chains.len() as u64 - 1; right(s, i.usage & 17 == 17 && i.faces == 1 && i.layers == 1 && i.levels == 1 && i.samples == 1, "swapchain") }) }
    unsafe extern "system" fn away(c: u64) -> i32 { let l = with(|s| std::mem::take(&mut s.chains[c as usize - 200].0)); drop(l); 0 }
    unsafe extern "system" fn images(c: u64, n: u32, o: *mut u32, v: *mut SwapchainImage) -> i32 { with(|s| { let l = &s.chains[c as usize - 200].0; *o = l.len() as u32; for (i, k) in l.iter().enumerate().take(n as usize) { (*v.add(i)).image = k.image; } }); 0 }
    unsafe extern "system" fn acquire(c: u64, _: *const Bare, o: *mut u32) -> i32 { with(|s| { let k = &mut s.chains[c as usize - 200]; let free = !k.2; k.1 = (k.1 + 1) % 3; (k.2, k.3) = (true, false); *o = k.1 as u32; right(s, free, "a picture taken twice") }) }
    unsafe extern "system" fn ready(c: u64, _: *const ImageWaitInfo) -> i32 { with(|s| { let k = &mut s.chains[c as usize - 200]; let held = k.2; k.3 = true; right(s, held, "waited for a picture not taken") }) }
    unsafe extern "system" fn release(c: u64, _: *const Bare) -> i32 { with(|s| { let k = &mut s.chains[c as usize - 200]; let fine = k.2 && k.3; k.2 = false; right(s, fine, "gave back a picture not taken") }) }
    unsafe extern "system" fn wait(_: u64, _: *const Bare, o: *mut FrameState) -> i32 { let n = with(|s| { right(s, s.frame == 0, "waited twice"); s.frame = 1; s.frames }); if std::env::var_os("DSF_VR_FAST").is_none() { std::thread::sleep(std::time::Duration::from_millis(6)); } ((*o).time, (*o).period, (*o).draw) = (1 + n as i64 * 13_888_889, 13_888_889, 1); 0 }
    unsafe extern "system" fn frame(_: u64, _: *const Bare) -> i32 { with(|s| { let f = s.frame; s.frame = 2; right(s, f == 1, "began without waiting") }) }
    /// DSF_HEAD=x,y,z,yaw,pitch: the head is there, in metres and degrees; else it turns slowly. It starts beside the middle on purpose, turned by 30 degrees
    unsafe extern "system" fn views(_: u64, i: *const ViewLocateInfo, st: *mut ViewState, n: u32, o: *mut u32, v: *mut View) -> i32 {
        let i = &*i; *o = 2; (*st).flags = 15; let (room, first) = with(|s| (s.room[i.space as usize - 100], s.room.len() < 2)); let own: Vec<f64> = std::env::var("DSF_HEAD").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect(); let t = i.time as f64 / 1e9; let w = if first { [0.; 5] } else if let [a, b, c, d, e] = own[..] { [a, b, c, d, e] } else { [0.02 * t.sin(), 0., 0., 35. * (t * 0.5).sin(), 8. * (t * 0.8).sin()] };
        let about = |deg: f64, k: usize| { let h = deg.to_radians() / 2.; let mut q = [0., 0., 0., h.cos()]; q[k] = h.sin(); q }; let start = (about(30., 1), [0.3, 1.2, -0.4]); let turn = times(start.0, times(about(w[3], 1), about(w[4], 0))); let at = add(start.1, rotate(start.0, [w[0], w[1], w[2]]), 1.);
        let q = room.turn.map(|x| x as f64); let back = [-q[0], -q[1], -q[2], q[3]]; for k in 0..n.min(2) as usize { let side = [if k == 0 { -0.0315 } else { 0.0315 }, 0., 0.]; let p = rotate(back, sub(add(at, rotate(turn, side), 1.), room.at.map(|x| x as f64))); let v = &mut *v.add(k); v.pose = Posef { turn: times(back, turn).map(|x| x as f32), at: p.map(|x| x as f32) }; let [l, r, u, d] = ANGLES.map(|a| a.to_radians()); v.fov = if k == 0 { Fovf { left: l, right: r, up: u, down: d } } else { Fovf { left: -r, right: -l, up: u, down: d } }; } 0
    }
    unsafe extern "system" fn end(_: u64, i: *const FrameEndInfo) -> i32 { let i = &*i; with(|s| { let f = s.frame; s.frame = 0; s.frames += 1; right(s, f == 2, "ended a frame that was not begun"); right(s, i.blend == 1, "blend"); s.layers.clear(); s.sheet = None;
        for k in 0..i.n as usize { let l = *i.layers.add(k); let ty = *l.cast::<i32>(); s.layers.push(ty); match ty { 35 => { let p = &*l.cast::<LayerProjection>(); let mut fine = p.n == 2; for e in 0..p.n as usize { let v = &*p.views.add(e); fine &= v.ty == 48 && v.sub.chain == 200 + e as u64 && v.sub.rect[2] == SIZE.0 as i32 && !s.chains[e].2; } right(s, fine, "the pictures of the eyes"); } 36 => { let q = *l.cast::<LayerQuad>(); let held = s.chains[q.sub.chain as usize - 200].2; s.sheet = Some(q); right(s, q.flags == 2 && !held && q.size[0] > 0., "the sheet"); } _ => { right(s, false, "an unknown layer"); } } } 0 }) }
    unsafe extern "system" fn made<T>(_: u64, _: *const T, o: *mut u64) -> i32 { *o = 9; 0 }
    pub(super) unsafe extern "system" fn get(_: u64, n: *const c_char, o: *mut P) -> i32 {
        *o = match CStr::from_ptr(n).to_bytes() { b"xrCreateInstance" => create as P, b"xrGetSystem" => system as P, b"xrGetSystemProperties" => about as P, b"xrPollEvent" => poll as P, b"xrGetVulkanInstanceExtensionsKHR" | b"xrGetVulkanDeviceExtensionsKHR" => none as P, b"xrGetVulkanGraphicsDeviceKHR" => card as P, b"xrCreateSession" => session as P, b"xrBeginSession" => start as P, b"xrCreateReferenceSpace" => space as P,
            b"xrEnumerateViewConfigurationViews" => sizes as P, b"xrEnumerateSwapchainFormats" => formats as P, b"xrCreateSwapchain" => chain as P, b"xrDestroySwapchain" => away as P, b"xrEnumerateSwapchainImages" => images as P, b"xrAcquireSwapchainImage" => acquire as P, b"xrWaitSwapchainImage" => ready as P, b"xrReleaseSwapchainImage" => release as P, b"xrWaitFrame" => wait as P, b"xrBeginFrame" => frame as P, b"xrEndFrame" => end as P, b"xrLocateViews" => views as P,
            b"xrStringToPath" => made::<c_char> as P, b"xrCreateActionSet" => made::<ActionSetCreateInfo> as P,
            b"xrCreateAction" => made::<ActionCreateInfo> as P,
            b"xrDestroyInstance" | b"xrDestroySpace" | b"xrDestroySession" | b"xrEndSession" => close as P,
            b"xrGetVulkanGraphicsRequirementsKHR" => requirements as P,
            b"xrSuggestInteractionProfileBindings" => accept::<ProfileBindings> as P,
            b"xrAttachSessionActionSets" => accept::<AttachInfo> as P, b"xrSyncActions" => accept::<SyncInfo> as P,
            b"xrGetActionStateBoolean" => inactive::<StateBoolean> as P,
            b"xrGetActionStateFloat" => inactive::<StateFloat> as P,
            b"xrGetActionStateVector2f" => inactive::<StateVector> as P, b"xrApplyHapticFeedback" => vibrate as P,
            _ => { *o = null(); return -7; }
        }; 0
    }
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn asymmetric_recommendations() {
        let a = ConfigurationView { w: 2000, h: 2200, w_most: 2300, h_most: 2400, ..Default::default() };
        let b = ConfigurationView { w: 2100, h: 1900, w_most: 2200, h_most: 2000, ..Default::default() };
        assert_eq!(stereo_size([a, b]).unwrap(), (2100, 2000));
        assert!(stereo_size([a, Default::default()]).is_err());
    }
    #[test] fn typed_pretend_functions() {
        assert!(Calls::load(pretend::get, 1).is_ok());
        let mut f: P = null();
        assert!(unsafe { pretend::get(1, c"xrNoSuchFunction".as_ptr(), &mut f) } < 0 && f.is_null());
    }
    fn near(a: V3, b: V3) { assert!(len(sub(a, b)) < 1e-9, "{a:?} {b:?}"); }
    /// Where a point ends up in the picture
    fn on(c: &Cam, p: V3) -> [f64; 2] { let q = sub(p, c.eye); let m = &c.vp; let r = |i: usize| m[i] * q[0] + m[i + 4] * q[1] + m[i + 8] * q[2] + m[i + 12]; [r(0) / r(3), r(1) / r(3)] }
    #[test] fn a_plain_eye_is_the_old_camera() { let (eye, at) = ([10., 5., -3.], [14., 5., 9.]); let old = camera(eye, at, 0.9, 1.5, 0.2); let t = 0.45f64.tan(); let new = Base::level(eye, sub(at, eye)).camera(&Eye { at: [0.; 3], turn: [0., 0., 0., 1.], edges: [-1.5 * t, 1.5 * t, t, -t] }, 0.2); for (a, b) in old.vp.iter().zip(&new.vp) { assert!((a - b).abs() < 1e-9); } near(old.rx, new.rx); near(old.ry, new.ry); near(old.rz, new.rz); }
    /// The edges of a crooked picture lie where the headset says, and the ray of a pixel hits what is drawn there
    #[test] fn edges_and_rays_of_a_crooked_eye() {
        let b = Base::level([1., 2., 3.], [0.6, 0., 0.8]); let e = Eye { at: [0.03, 0.1, 0.], turn: { let h = 0.2f64; [h.sin() * 0.6, h.sin() * 0.8, 0., h.cos()] }, edges: [-1.4, 0.8, 0.9, -1.2] }; let c = b.camera(&e, 0.08);
        let at = |x: f64, y: f64| add(c.eye, b.out(rotate(e.turn, mulk([x, y, -1.], 7.))), 1.); for (p, want) in [(at(-1.4, 0.), -1.), (at(0.8, 0.), 1.)] { assert!((on(&c, p)[0] - want).abs() < 1e-9); } for (p, want) in [(at(0., 0.9), 1.), (at(0., -1.2), -1.)] { assert!((on(&c, p)[1] - want).abs() < 1e-9); }
        for (x, y) in [(-0.7, 0.3), (0.9, -0.8), (0., 0.)] { let q = on(&c, add(c.eye, add(add(mulk(c.rx, x), c.ry, y), c.rz, 1.), 12.)); assert!((q[0] - x).abs() < 1e-9 && (q[1] - y).abs() < 1e-9); }
    }
    #[test] fn two_eyes_see_near_things_apart() { let b = Base::level([0.; 3], [0., 0., 1.]); let e = |x: f64| b.camera(&Eye { at: [x, 0., 0.], turn: [0., 0., 0., 1.], edges: [-1., 1., 1., -1.] }, 0.1); let (l, r) = (e(-0.03), e(0.03)); let p = [0., 0., 1.]; assert!(on(&l, p)[0] > on(&r, p)[0] + 0.05); near(b.x, [-1., 0., 0.]); /* who looks along z has -x at the right hand */ }
    #[test] fn the_sheet_faces_the_middle() { for dir in [[0., 0., -1.], [0.5, -0.4, -0.8], [-1., 0.2, 0.3]] { let p = Sheet { far: 3., wide: 1., tall: 0.6, dir }.pose(); let q = p.turn.map(|x| x as f64); let front = rotate(q, [0., 0., -1.]); assert!(len(sub(front, norm(dir))) < 1e-6, "{front:?}"); assert!(rotate(q, [1., 0., 0.])[1].abs() < 1e-6); } }
    #[test] fn touch_is_a_pad() { use crate::controls::{LT, RT, STICKS}; let l = touch([[-1., 0.], [0., 1.]], [0., 1., 0., 1.], [true, false, false, false, true, false, false]); assert!(l[0] == 1. && l[6] == 1. && l[10] == 1. && l[9] == 0. && l[RT] == 1. && l[LT] == 0. && l[STICKS] == 1. && l[STICKS + 6] == 1. && l[STICKS + 7] == 0.); }
}
