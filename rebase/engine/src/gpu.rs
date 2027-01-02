//! Vulkan 1.3: device, memory, buffers, pictures, pipelines, ray tracing structures, frames and the window's surface. Nothing here knows about the game.
//! Kept simple on purpose. One set of descriptors holds every picture, shaders find buffers by address, pictures always stay in the GENERAL layout,
//! and passes are separated by one barrier for everything (`wait`). Used only from the main thread.
use crate::vk::*; use winit::raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use std::{ffi::{c_char, c_void, CStr, CString}, fs, path::PathBuf, ptr::{null, null_mut}, sync::{atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}, Mutex, MutexGuard, OnceLock}, time::{Duration, Instant}};

pub const FRAMES: usize = 2; const ARENA: u64 = 48 << 20; const SMALL: u64 = 1 << 20; const BLOCK: u64 = 128 << 20; const TEXTURES: u32 = 16384; const STORES: u32 = 512; const MARKS: u32 = 256; /* kept free of the marks of single shaders, for the parts of the picture */ const NAMED: u32 = 64; pub const PUSH: usize = 128;
const ALL: u64 = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT;
/// A compiled shader, put in the exe by build.ps1
#[macro_export] macro_rules! spv { ($n:literal) => { $crate::safe::named($n, &include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/target/spv/", $n, ".spv"))[..]) }; }

pub fn bytes<T: Copy>(v: &[T]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) } }
/// VK_ERROR_DEVICE_LOST
const LOST: VkResult = -4; static GONE: AtomicBool = AtomicBool::new(false);
/// The driver has given the card up: nothing can be drawn any more in this start
pub fn gone() -> bool { GONE.load(Relaxed) }
/// DSF_BREAK=card, for check_safe.py: the card counts as lost with the first picture of the city
fn broken() -> bool { static ON: OnceLock<bool> = OnceLock::new(); *ON.get_or_init(|| std::env::var("DSF_BREAK").is_ok_and(|s| s == "card")) }
pub fn ok(r: VkResult, what: &str) -> Result<(), String> { if r == LOST { GONE.store(true, Relaxed); } if r >= 0 { Ok(()) } else { Err(format!("Vulkan: {what} failed ({r})")) } }

/// Where something lies in a block of memory
#[derive(Clone, Copy, Default)] struct Place { block: usize, at: u64, size: u64 }
/// Pictures and buffers may be neighbours in memory when the card needs no more than this between them
const NEAR: u64 = 1024;
struct Block { memory: VkDeviceMemory, kind: u32, picture: bool, map: usize, free: Vec<(u64, u64)>, size: u64 }
enum Trash { Buffer(VkBuffer, Place), Image(VkImage, Vec<VkImageView>, Place, u32, Vec<u32>), Accel(VkAccelerationStructureKHR), Pipe(VkPipeline) }
#[derive(Default)] struct Frame { pool: VkCommandPool, cmds: Vec<VkCommandBuffer>, part: usize, fence: VkFence, ready: [VkSemaphore; 2], sent: bool, trash: Vec<Trash>, arena: (VkBuffer, u64, usize), used: u64, queries: VkQueryPool, marks: Vec<&'static str>, /* bytes in the arena */ room: u64 }
#[derive(Default)] struct Inner { blocks: Vec<Block>, /* FRAMES of the program and as many of a second thread that draws, see `aside` */ frames: Vec<Frame>, nows: [usize; 2], slots: [(u32, Vec<u32>); 2], times: Vec<(&'static str, f64)>, /* the compute shader bound last, and pictures whose times were written down */ runs: &'static str, listed: u32, scratch: Option<Buffer>, scratch_used: u64, late: Option<Flat>, fault: Option<String>, gate: Vec<(VkSemaphore, u64)>, shown: Option<Instant>, every: Duration }
impl Inner { /// The frame this thread writes now
    fn now(&self) -> usize { let l = LINE.get(); l * FRAMES + self.nows[l] } }
thread_local! { /* 1: this thread draws the loading screen while the program loads */ static LINE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
/// What has to end before the program itself shows a picture: the loading screen, which has the window until then
type Curtain = Box<dyn FnOnce() + Send>; static CURTAIN: Mutex<Option<Curtain>> = Mutex::new(None);
pub fn curtain(f: Curtain) { *CURTAIN.lock().unwrap_or_else(|e| e.into_inner()) = Some(f); }
pub fn raise() { let f = CURTAIN.lock().unwrap_or_else(|e| e.into_inner()).take(); if let Some(f) = f { f(); } }
/// A picture to be shown in the window
#[derive(Clone, Copy)] struct Flat { image: VkImage, w: u32, h: u32, tex: u32 }
/// The card and its driver in words, once there is one. Also after a mistake, when nothing may be asked of the card any more
static ABOUT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
pub fn about() -> String { ABOUT.get().cloned().unwrap_or_default() }
/// NVIDIA and Intel (on Windows) put the numbers of a driver together in their own way
fn driver(vendor: u32, v: u32) -> String { match vendor { 0x10DE => format!("{}.{:02}", v >> 22, v >> 14 & 0xFF), 0x8086 if cfg!(windows) => format!("{}.{}", v >> 14, v & 0x3FFF), _ => format!("{}.{}.{}", v >> 22, v >> 12 & 0x3FF, v & 0xFFF) } }

pub struct Gpu {
    pub i: Instance, pub d: Device, pub vk: VkInstance, pub phys: VkPhysicalDevice, /* who made the card */ pub vendor: u32, pub dev: VkDevice, pub queue: VkQueue, family: u32, types: VkPhysicalDeviceMemoryProperties, pub about: String, pub ray: bool, /* the card can take many draws at once from a buffer (cull.rs) */ pub many: bool, /* and how many from there too */ pub counted: bool, pub lag: bool, pub share: bool, /* can a window have the screen alone */ whole: bool, pub luid: [u8; 8], /* which bits of its clock count */ clock: u64, /* pictures and buffers may not lie in the same block of memory */ apart: bool, tick: f64, align: u64, /* sizes of ray structures, see Accel::measure */ press: [VkQueryPool; 2],
    pub layout: VkPipelineLayout, set: VkDescriptorSet, ready: (VkPipelineCache, AtomicUsize), /* bytes of shaders kept from the last start */ born: usize, inner: Mutex<Inner>, /* only one thread at a time may give the card work. Not `inner`: showing a picture can wait for the screen */ lane: Mutex<()>, /* says that the screen has let go of a picture */ free: VkFence, window: Mutex<Option<Surface>>, /* how large it is, said without waiting for who draws in it */ space: std::sync::atomic::AtomicU64,
}
static GPU: OnceLock<Gpu> = OnceLock::new();
static WRONG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Mistakes reported by the checking layer (only with DSF_CHECK=1)
pub fn mistakes() -> usize { WRONG.load(std::sync::atomic::Ordering::Relaxed) }
/// Panics when used before `start`
pub fn gpu() -> &'static Gpu { GPU.get().expect("Vulkan is not started") }
#[cfg(target_os = "android")] pub fn started() -> Option<&'static Gpu> { GPU.get() }

unsafe extern "system" fn told(_: i32, _: u32, d: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> u32 {
    if WRONG.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 20 { crate::log!("Vulkan: {}\n", CStr::from_ptr((*d).pMessage).to_string_lossy()); } 0
}
fn text(b: &[c_char]) -> String { b.iter().take_while(|c| **c != 0).map(|c| *c as u8 as char).collect() }

/// The numbers of Vulkan 1.2 and 1.3, as a card says them
const V12: u32 = 2 << 12 | 1 << 22; const V13: u32 = 3 << 12 | 1 << 22;
/// DSF_VULKAN=1.2: every card is treated as one whose driver has only that, to try the second way below here
fn before() -> bool { std::env::var("DSF_VULKAN").is_ok_and(|v| v == "1.2") }
/// What the engine takes from Vulkan 1.3. Drivers that stop at 1.2 (GeForce 600 and 700, older ones for newer cards) have the same as extensions, and their functions end in KHR
const LATER: [&CStr; 3] = [VK_KHR_SYNCHRONIZATION_2_EXTENSION_NAME, VK_KHR_DYNAMIC_RENDERING_EXTENSION_NAME, VK_EXT_SHADER_DEMOTE_TO_HELPER_INVOCATION_EXTENSION_NAME];
/// The switches of these three, one structure hanging on the other
struct Later { sync: VkPhysicalDeviceSynchronization2Features, draw: VkPhysicalDeviceDynamicRenderingFeatures, drop: VkPhysicalDeviceShaderDemoteToHelperInvocationFeatures }
impl Later {
    fn new(on: u32) -> Box<Later> { Box::new(Later { sync: VkPhysicalDeviceSynchronization2Features { synchronization2: on, ..Default::default() }, draw: VkPhysicalDeviceDynamicRenderingFeatures { dynamicRendering: on, ..Default::default() }, drop: VkPhysicalDeviceShaderDemoteToHelperInvocationFeatures { shaderDemoteToHelperInvocation: on, ..Default::default() } }) }
    /// The first of the chain; next comes behind the last. Holds as long as the box does
    fn chain(&mut self, next: *mut c_void) -> *mut c_void { self.drop.pNext = next; self.draw.pNext = (&raw mut self.drop).cast(); self.sync.pNext = (&raw mut self.draw).cast(); (&raw mut self.sync).cast() }
}
const NO_DRIVER: VkResult = -9; // VK_ERROR_INCOMPATIBLE_DRIVER
const LATER_CALLS: [&CStr; 5] = [c"vkQueueSubmit2", c"vkCmdPipelineBarrier2", c"vkCmdWriteTimestamp2", c"vkCmdBeginRendering", c"vkCmdEndRendering"];
/// What a card has to be able to do besides Vulkan 1.3, and does not. Every name is one of the specification, so that it can be looked up
fn lacks(i: &Instance, p: VkPhysicalDevice, old: bool) -> Vec<&'static str> {
    let mut v13 = VkPhysicalDeviceVulkan13Features::default(); let mut later = Later::new(0); let mut v12 = VkPhysicalDeviceVulkan12Features { pNext: if old { later.chain(null_mut()) } else { (&raw mut v13).cast() }, ..Default::default() }; let mut v11 = VkPhysicalDeviceVulkan11Features { pNext: (&raw mut v12).cast(), ..Default::default() }; let mut f = VkPhysicalDeviceFeatures2 { pNext: (&raw mut v11).cast(), ..Default::default() }; i.vkGetPhysicalDeviceFeatures2(p, &mut f); let f = f.features;
    let mut l = VkPhysicalDeviceVulkan12Properties::default(); let mut a = VkPhysicalDeviceProperties2 { pNext: (&raw mut l).cast(), ..Default::default() }; i.vkGetPhysicalDeviceProperties2(p, &mut a);
    if old { (v13.synchronization2, v13.dynamicRendering, v13.shaderDemoteToHelperInvocation) = (later.sync.synchronization2, later.draw.dynamicRendering, later.drop.shaderDemoteToHelperInvocation); }
    macro_rules! no { ($($of:ident: $($n:ident)*;)*) => { vec![$($((stringify!($n), $of.$n > 0)),*),*] } }
    let mut all = no! { f: samplerAnisotropy textureCompressionBC independentBlend shaderStorageImageWriteWithoutFormat shaderStorageImageExtendedFormats fragmentStoresAndAtomics; v11: shaderDrawParameters; v13: synchronization2 dynamicRendering shaderDemoteToHelperInvocation;
        v12: bufferDeviceAddress timelineSemaphore descriptorIndexing runtimeDescriptorArray scalarBlockLayout shaderSampledImageArrayNonUniformIndexing shaderStorageImageArrayNonUniformIndexing descriptorBindingPartiallyBound descriptorBindingSampledImageUpdateAfterBind descriptorBindingStorageImageUpdateAfterBind descriptorBindingUpdateUnusedWhilePending; };
    all.push(("16384 pictures at once", l.maxPerStageDescriptorUpdateAfterBindSampledImages.min(l.maxDescriptorSetUpdateAfterBindSampledImages) >= TEXTURES)); all.push(("512 pictures to write at once", l.maxPerStageDescriptorUpdateAfterBindStorageImages.min(l.maxDescriptorSetUpdateAfterBindStorageImages) >= STORES)); all.push(("so many pictures in one step", l.maxPerStageUpdateAfterBindResources >= TEXTURES + STORES));
    all.into_iter().filter(|a| !a.1).map(|a| a.0).collect()
}
/// Which extension of Vulkan draws into a window of this kind
fn kind_of(window: RawDisplayHandle) -> Result<&'static CStr, String> {
    Ok(match window { RawDisplayHandle::Windows(_) => VK_KHR_WIN32_SURFACE_EXTENSION_NAME, RawDisplayHandle::Wayland(_) => VK_KHR_WAYLAND_SURFACE_EXTENSION_NAME, RawDisplayHandle::Xlib(_) => VK_KHR_XLIB_SURFACE_EXTENSION_NAME, RawDisplayHandle::Xcb(_) => VK_KHR_XCB_SURFACE_EXTENSION_NAME, RawDisplayHandle::AppKit(_) => VK_EXT_METAL_SURFACE_EXTENSION_NAME, RawDisplayHandle::Android(_) => VK_KHR_ANDROID_SURFACE_EXTENSION_NAME, w => return Err(format!("Vulkan cannot draw into such a window: {w:?}")) })
}

/// window: of which kind it is; None: pictures are only kept or sent on, so this also works without any screen
pub fn start(window: Option<RawDisplayHandle>) -> Result<(), String> {
    let check = std::env::var_os("DSF_CHECK").is_some(); if check { crate::system::modest(); }
    let get = if crate::blank::on() { crate::blank::get as *const c_void } else { crate::system::vulkan() }; if get.is_null() { return Err(if cfg!(target_os = "macos") { "This Mac has no Vulkan. Install the Vulkan SDK (vulkan.lunarg.com), or put libMoltenVK.dylib next to the program." } else { return Err(crate::drivers::stopped(&[])) }.into()); }
    // SAFETY: the signature is the one of the specification; every structure lives until the end of the call it is passed to
    let get: unsafe extern "system" fn(VkInstance, *const c_char) -> *const c_void = unsafe { std::mem::transmute(get) };
    let create: unsafe extern "system" fn(*const VkInstanceCreateInfo, *const c_void, *mut VkInstance) -> VkResult = unsafe { std::mem::transmute(get(0, c"vkCreateInstance".as_ptr())) };
    let app = VkApplicationInfo { pApplicationName: c"dsf".as_ptr(), apiVersion: if before() { V12 } else { V13 }, ..Default::default() };
    let mut ext = vec![]; if let Some(w) = window { ext.extend([VK_KHR_SURFACE_EXTENSION_NAME.as_ptr(), kind_of(w)?.as_ptr()]); } let mut layers = vec![]; if check { ext.push(VK_EXT_DEBUG_UTILS_EXTENSION_NAME.as_ptr()); layers.push(c"VK_LAYER_KHRONOS_validation".as_ptr()); }
    { // overlays and recorders sit between the program and the driver (RivaTuner, OBS, Steam); some crashes are theirs
        #[repr(C)] #[derive(Clone, Copy)] struct Layer { name: [c_char; 256], spec: u32, made: u32, about: [c_char; 256] } let all: unsafe extern "system" fn(*mut u32, *mut Layer) -> VkResult = unsafe { std::mem::transmute(get(0, c"vkEnumerateInstanceLayerProperties".as_ptr())) };
        let mut n = 0; let mut l = vec![]; unsafe { if all(&mut n, null_mut()) >= 0 && n > 0 { l = vec![Layer { name: [0; 256], spec: 0, made: 0, about: [0; 256] }; n as usize]; all(&mut n, l.as_mut_ptr()); l.truncate(n as usize); } } crate::log::note(&format!("Vulkan layers installed here (overlays and the like, not all have to be active): {}", if l.is_empty() { "none".into() } else { l.iter().map(|x| text(&x.name)).collect::<Vec<_>>().join(", ") }));
    }
    let offers = { let all: unsafe extern "system" fn(*const c_char, *mut u32, *mut VkExtensionProperties) -> VkResult = unsafe { std::mem::transmute(get(0, c"vkEnumerateInstanceExtensionProperties".as_ptr())) }; let mut n = 0; unsafe { all(null(), &mut n, null_mut()); let mut l = vec![VkExtensionProperties::default(); n as usize]; all(null(), &mut n, l.as_mut_ptr()); l.truncate(n as usize); l.iter().map(|e| text(&e.extensionName)).collect::<Vec<_>>() } }; let offers = |n: &CStr| offers.iter().any(|e| e.as_bytes() == n.to_bytes());
    let more = window.is_some() && offers(VK_KHR_GET_SURFACE_CAPABILITIES_2_EXTENSION_NAME); /* needed to have the screen alone, see ALONE */ if more { ext.push(VK_KHR_GET_SURFACE_CAPABILITIES_2_EXTENSION_NAME.as_ptr()); } if window.is_some() && offers(VK_EXT_SWAPCHAIN_COLOR_SPACE_EXTENSION_NAME) { ext.push(VK_EXT_SWAPCHAIN_COLOR_SPACE_EXTENSION_NAME.as_ptr()); } // for HDR
    let foreign = offers(VK_KHR_PORTABILITY_ENUMERATION_EXTENSION_NAME); if foreign { ext.push(VK_KHR_PORTABILITY_ENUMERATION_EXTENSION_NAME.as_ptr()); } // a Mac: Vulkan on top of Metal shows itself only to who asks for it
    let head = if crate::blank::on() { None } else { crate::xr::here() }; let [for_all, for_card] = head.map_or([vec![], vec![]], |h| h.wants()); ext.extend(for_all.iter().map(|e| e.as_ptr())); // what a headset needs
    let info = VkInstanceCreateInfo { flags: if foreign { VK_INSTANCE_CREATE_ENUMERATE_PORTABILITY_BIT_KHR as u32 } else { 0 }, pApplicationInfo: &app, enabledLayerCount: layers.len() as u32, ppEnabledLayerNames: layers.as_ptr(), enabledExtensionCount: ext.len() as u32, ppEnabledExtensionNames: ext.as_ptr(), ..Default::default() };
    let mut vk = 0; let r = unsafe { create(&info, null(), &mut vk) }; if r == NO_DRIVER { return Err(crate::drivers::stopped(&[])); } ok(r, "starting")?;
    let i = Instance::load(&|n| unsafe { let f = get(vk, n.as_ptr()); if f.is_null() && (n == c"vkCreateDebugUtilsMessengerEXT" || n.to_bytes().windows(7).any(|w| w == b"Surface")) { 1 as *const c_void } else { f } })?;
    if check { let m = VkDebugUtilsMessengerCreateInfoEXT { messageSeverity: VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT as u32 | VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT as u32, messageType: VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT as u32, pfnUserCallback: told as *const c_void, ..Default::default() }; let mut h = 0; i.vkCreateDebugUtilsMessengerEXT(vk, &m, null(), &mut h); }

    // the card: the one asked for with DSF_GPU (a part of its name), a real one before the one inside the processor, one with rays, the one with the most memory
    let mut n = 0; i.vkEnumeratePhysicalDevices(vk, &mut n, null_mut()); let mut all = vec![0; n as usize]; i.vkEnumeratePhysicalDevices(vk, &mut n, all.as_mut_ptr());
    let props = |p| { let mut a = VkPhysicalDeviceProperties2::default(); i.vkGetPhysicalDeviceProperties2(p, &mut a); a.properties };
    let has = |p| { let mut n = 0; i.vkEnumerateDeviceExtensionProperties(p, null(), &mut n, null_mut()); let mut l = vec![VkExtensionProperties::default(); n as usize]; i.vkEnumerateDeviceExtensionProperties(p, null(), &mut n, l.as_mut_ptr()); l.iter().map(|e| text(&e.extensionName)).collect::<Vec<_>>() };
    let ray = [VK_KHR_ACCELERATION_STRUCTURE_EXTENSION_NAME, VK_KHR_RAY_QUERY_EXTENSION_NAME, VK_KHR_DEFERRED_HOST_OPERATIONS_EXTENSION_NAME]; let rays = |p| { let e = has(p); ray.iter().all(|r| e.iter().any(|e| e.as_bytes() == r.to_bytes())) && { // the name alone is not enough: older cards may have it switched off
        let mut q = VkPhysicalDeviceRayQueryFeaturesKHR::default(); let mut a = VkPhysicalDeviceAccelerationStructureFeaturesKHR { pNext: (&raw mut q).cast(), ..Default::default() }; let mut f = VkPhysicalDeviceFeatures2 { pNext: (&raw mut a).cast(), ..Default::default() }; i.vkGetPhysicalDeviceFeatures2(p, &mut f); q.rayQuery & a.accelerationStructure == 1 } };
    let old = |p: VkPhysicalDevice| before() || props(p).apiVersion < V13; let fits = |p: VkPhysicalDevice| !old(p) || props(p).apiVersion >= V12 && { let e = has(p); LATER.iter().all(|l| e.iter().any(|e| e.as_bytes() == l.to_bytes())) }; let room = |p| { let mut m = VkPhysicalDeviceMemoryProperties::default(); i.vkGetPhysicalDeviceMemoryProperties(p, &mut m); m.memoryHeaps[..m.memoryHeapCount as usize].iter().filter(|h| h.flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT as u32 != 0).map(|h| h.size).max() }; let asked = std::env::var("DSF_GPU").unwrap_or_default().to_lowercase();
    for a in all.iter().map(|&p| props(p)) { crate::log::note(&format!("a card: {}, Vulkan {}.{}.{}", text(&a.deviceName), a.apiVersion >> 22, a.apiVersion >> 12 & 0x3FF, a.apiVersion & 0xFFF)); }
    let card = |p| { let a = props(p); crate::drivers::Card { name: text(&a.deviceName), vendor: a.vendorID, api: a.apiVersion, driver: driver(a.vendorID, a.driverVersion), kind: a.deviceType, rays: rays(p), room: room(p).unwrap_or(0) >> 20 } }; let them: Vec<_> = all.iter().map(|&p| card(p)).collect(); let phys = all.into_iter().rev().filter(|&p| fits(p)).max_by_key(|&p| { let a = props(p); (!asked.is_empty() && text(&a.deviceName).to_lowercase().contains(&asked), lacks(&i, p, old(p)).is_empty(), !old(p), a.deviceType == VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU, rays(p), room(p)) }).ok_or_else(|| crate::drivers::stopped(&them))?; let phys = head.and_then(|h| h.card(vk)).filter(|p| fits(*p)).unwrap_or(phys); // the headset hangs on one card
    let old = old(phys); let no = lacks(&i, phys, old); if !no.is_empty() { return Err(format!("{} or its driver cannot do what ReDSF needs: {}. A newer driver may help.", text(&props(phys).deviceName), no.join(", "))); }
    crate::drivers::seen(card(phys)); let (p, exts) = (props(phys), has(phys));
    let have = |n: &CStr| exts.iter().any(|e| e.as_bytes() == n.to_bytes()); let safe = crate::safe::on() || old; /* the extras of the makers want 1.3 */ let can = rays(phys) && !safe && std::env::var_os("DSF_NO_RAYS").is_none(); let lag = have(VK_AMD_ANTI_LAG_EXTENSION_NAME) && !safe && std::env::var_os("DSF_NO_AMD").is_none(); let other = [VK_KHR_EXTERNAL_MEMORY_WIN32_EXTENSION_NAME, VK_KHR_EXTERNAL_SEMAPHORE_WIN32_EXTENSION_NAME];
    let mut v = VkPhysicalDeviceVulkan11Properties::default(); let mut a = VkPhysicalDeviceProperties2 { pNext: (&raw mut v).cast(), ..Default::default() }; i.vkGetPhysicalDeviceProperties2(phys, &mut a); let (share, luid) = (!safe && v.deviceLUIDValid != 0 && other.iter().all(|e| have(e)), v.deviceLUID); // pictures shared with another program, see nr.rs
    let mut n = 0; i.vkGetPhysicalDeviceQueueFamilyProperties(phys, &mut n, null_mut()); let mut q = vec![VkQueueFamilyProperties::default(); n as usize]; i.vkGetPhysicalDeviceQueueFamilyProperties(phys, &mut n, q.as_mut_ptr());
    let family = q.iter().position(|q| q.queueFlags & 3 == 3).ok_or("The graphics card has no queue for drawing")? as u32; let clock = match q[family as usize].timestampValidBits { 64.. => !0, b => (1u64 << b) - 1 }; // Intel counts in 36 bits; 0: not at all

    let mut anti = VkPhysicalDeviceAntiLagFeaturesAMD { antiLag: 1, ..Default::default() }; let mut query = VkPhysicalDeviceRayQueryFeaturesKHR { rayQuery: 1, ..Default::default() }; let mut accel = VkPhysicalDeviceAccelerationStructureFeaturesKHR { accelerationStructure: 1, pNext: (&raw mut query).cast(), ..Default::default() };
    let mut v13 = VkPhysicalDeviceVulkan13Features { synchronization2: 1, dynamicRendering: 1, shaderDemoteToHelperInvocation: 1, ..Default::default() }; let mut later = Later::new(1);
    if can { v13.pNext = (&raw mut accel).cast(); } if lag { anti.pNext = v13.pNext; v13.pNext = (&raw mut anti).cast(); }
    let mut v12 = VkPhysicalDeviceVulkan12Features { pNext: if old { later.chain(null_mut()) } else { (&raw mut v13).cast() }, bufferDeviceAddress: 1, timelineSemaphore: 1, descriptorIndexing: 1, runtimeDescriptorArray: 1, scalarBlockLayout: 1, shaderSampledImageArrayNonUniformIndexing: 1, shaderStorageImageArrayNonUniformIndexing: 1, descriptorBindingPartiallyBound: 1,
        descriptorBindingSampledImageUpdateAfterBind: 1, descriptorBindingStorageImageUpdateAfterBind: 1, descriptorBindingUpdateUnusedWhilePending: 1, ..Default::default() };
    let many = { let mut a = VkPhysicalDeviceFeatures2::default(); i.vkGetPhysicalDeviceFeatures2(phys, &mut a); a.features.multiDrawIndirect & a.features.drawIndirectFirstInstance };
    let counted = { let mut c = VkPhysicalDeviceVulkan12Features::default(); let mut a = VkPhysicalDeviceFeatures2 { pNext: (&raw mut c).cast(), ..Default::default() }; i.vkGetPhysicalDeviceFeatures2(phys, &mut a); c.drawIndirectCount & many }; v12.drawIndirectCount = counted;
    let mut v11 = VkPhysicalDeviceVulkan11Features { pNext: (&raw mut v12).cast(), shaderDrawParameters: 1, ..Default::default() };
    let f = VkPhysicalDeviceFeatures2 { pNext: (&raw mut v11).cast(), features: VkPhysicalDeviceFeatures { samplerAnisotropy: 1, textureCompressionBC: 1, independentBlend: 1, shaderStorageImageWriteWithoutFormat: 1, shaderStorageImageExtendedFormats: 1, fragmentStoresAndAtomics: 1, multiDrawIndirect: many, drawIndirectFirstInstance: many, ..Default::default() }, ..Default::default() };
    let mut ext = vec![]; if window.is_some() { ext.push(VK_KHR_SWAPCHAIN_EXTENSION_NAME.as_ptr()); } if old { ext.extend(LATER.map(|e| e.as_ptr())); } if have(c"VK_KHR_portability_subset") { ext.push(c"VK_KHR_portability_subset".as_ptr()); } if can { ext.extend(ray.iter().map(|e| e.as_ptr())); } if lag { ext.push(VK_AMD_ANTI_LAG_EXTENSION_NAME.as_ptr()); } if share { ext.extend(other.iter().map(|e| e.as_ptr())); } let whole = more && !safe && have(VK_EXT_FULL_SCREEN_EXCLUSIVE_EXTENSION_NAME); if whole { ext.push(VK_EXT_FULL_SCREEN_EXCLUSIVE_EXTENSION_NAME.as_ptr()); }
    let mut fault = Fault { on: 1, ..Fault::default() }; let tells = have(FAULT) && { let mut q = Fault::default(); let mut a = VkPhysicalDeviceFeatures2 { pNext: (&raw mut q).cast(), ..Default::default() }; i.vkGetPhysicalDeviceFeatures2(phys, &mut a); q.on == 1 }; if tells { ext.push(FAULT.as_ptr()); fault.next = f.pNext; } if have(BUDGET) { ext.push(BUDGET.as_ptr()); }
    let f = VkPhysicalDeviceFeatures2 { pNext: if tells { (&raw mut fault).cast() } else { f.pNext }, ..f };
    let for_dlss: Vec<_> = if old { vec![] } else { crate::dlss::wants(vk, phys, p.vendorID).into_iter().filter(|e| have(e)).collect() }; for e in for_card.iter().chain(&for_dlss) { if !ext.iter().any(|x| unsafe { CStr::from_ptr(*x) } == e.as_c_str()) { ext.push(e.as_ptr()); } }
    let q = VkDeviceQueueCreateInfo { queueFamilyIndex: family, queueCount: 1, pQueuePriorities: &1., ..Default::default() };
    let info = VkDeviceCreateInfo { pNext: (&raw const f).cast(), queueCreateInfoCount: 1, pQueueCreateInfos: &q, enabledExtensionCount: ext.len() as u32, ppEnabledExtensionNames: ext.as_ptr(), ..Default::default() }; let mut dev = 0;
    crate::safe::detail(|| { let mut m = VkPhysicalDeviceMemoryProperties::default(); i.vkGetPhysicalDeviceMemoryProperties(phys, &mut m); let l = &p.limits; let names = |l: &[*const c_char]| l.iter().map(|e| unsafe { CStr::from_ptr(*e) }.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ");
        format!("the card: {}, driver {}, Vulkan {}.{}.{}; ray tracing: {}, used: {can}\nmemory: {}\nlimits: a buffer of {} MB, alignment {}, {} allocations, clock of {} bits and {} ns\nswitched on: {}\nit offers: {}", text(&p.deviceName), driver(p.vendorID, p.driverVersion), p.apiVersion >> 22, p.apiVersion >> 12 & 0x3FF, p.apiVersion & 0xFFF, rays(phys), m.memoryHeaps[..m.memoryHeapCount as usize].iter().map(|h| format!("{} MB{}", h.size >> 20, if h.flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT as u32 != 0 { " of the card" } else { "" })).collect::<Vec<_>>().join(", "), l.maxStorageBufferRange >> 20, l.minStorageBufferOffsetAlignment, l.maxMemoryAllocationCount, clock.count_ones(), l.timestampPeriod, names(&ext), exts.join(" ")) });
    ok(i.vkCreateDevice(phys, &info, null(), &mut dev), "opening the graphics card")?;
    let proc: unsafe extern "system" fn(VkDevice, *const c_char) -> *const c_void = unsafe { std::mem::transmute(get(vk, c"vkGetDeviceProcAddr".as_ptr())) };
    let d = Device::load(&|n| unsafe { let mut f = proc(dev, n.as_ptr()); if old && (f.is_null() || LATER_CALLS.contains(&n)) { let named = [n.to_bytes(), b"KHR\0"].concat(); let own = proc(dev, named.as_ptr().cast()); if !own.is_null() { f = own; } } if f.is_null() && (n.to_bytes().windows(12).any(|w| w == b"Acceleration") || n.to_bytes().windows(5).any(|w| w == b"Win32") || n.to_bytes().windows(9).any(|w| w == b"Swapchain") || [c"vkAntiLagUpdateAMD", c"vkAcquireNextImageKHR", c"vkQueuePresentKHR"].contains(&n)) { 1 as *const c_void } else { f } })?;
    let mut queue = 0; d.vkGetDeviceQueue(dev, family, 0, &mut queue); let mut types = VkPhysicalDeviceMemoryProperties::default(); i.vkGetPhysicalDeviceMemoryProperties(phys, &mut types);

    // the one set of descriptors: samplers, pictures to read, pictures to write
    let modes = [(true, true, 16., 1000.), (false, true, 16., 1000.), (false, true, 0., 0.), (false, false, 0., 0.), (true, true, 0., 1000.), (true, false, 0., 0.), (true, true, 4., 1000.), (true, true, 8., 1000.), (true, true, 4., 0.), (true, true, 8., 0.)]; // repeats, smooth, anisotropy, smaller versions
    let smp = modes.map(|(repeat, smooth, aniso, lod)| {
        let edge = if repeat { VK_SAMPLER_ADDRESS_MODE_REPEAT } else { VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE }; let f = if smooth { VK_FILTER_LINEAR } else { VK_FILTER_NEAREST };
        let s = VkSamplerCreateInfo { magFilter: f, minFilter: f, mipmapMode: if lod > 0. { VK_SAMPLER_MIPMAP_MODE_LINEAR } else { VK_SAMPLER_MIPMAP_MODE_NEAREST }, addressModeU: edge, addressModeV: edge, addressModeW: edge, anisotropyEnable: (aniso > 0.) as u32, maxAnisotropy: aniso, maxLod: if lod > 0. { lod } else { 16. }, ..Default::default() };
        let mut h = 0; d.vkCreateSampler(dev, &s, null(), &mut h); h });
    let kinds = [(VK_DESCRIPTOR_TYPE_SAMPLER, smp.len() as u32), (VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, TEXTURES), (VK_DESCRIPTOR_TYPE_STORAGE_IMAGE, STORES)];
    let binds: Vec<_> = kinds.iter().enumerate().map(|(i, &(t, n))| VkDescriptorSetLayoutBinding { binding: i as u32, descriptorType: t, descriptorCount: n, stageFlags: VK_SHADER_STAGE_ALL as u32, pImmutableSamplers: if i == 0 { smp.as_ptr() } else { null() } }).collect();
    let late = (VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT | VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT | VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT) as u32; let how = [0, late, late]; let how = VkDescriptorSetLayoutBindingFlagsCreateInfo { bindingCount: 3, pBindingFlags: how.as_ptr(), ..Default::default() };
    let info = VkDescriptorSetLayoutCreateInfo { pNext: (&raw const how).cast(), flags: VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT as u32, bindingCount: 3, pBindings: binds.as_ptr(), ..Default::default() }; let mut sl = 0; ok(d.vkCreateDescriptorSetLayout(dev, &info, null(), &mut sl), "descriptors")?;
    let sizes = kinds.map(|(t, n)| VkDescriptorPoolSize { type_: t, descriptorCount: n }); let info = VkDescriptorPoolCreateInfo { flags: VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT as u32, maxSets: 1, poolSizeCount: 3, pPoolSizes: sizes.as_ptr(), ..Default::default() }; let mut pool = 0; ok(d.vkCreateDescriptorPool(dev, &info, null(), &mut pool), "descriptors")?;
    let info = VkDescriptorSetAllocateInfo { descriptorPool: pool, descriptorSetCount: 1, pSetLayouts: &sl, ..Default::default() }; let mut set = 0; ok(d.vkAllocateDescriptorSets(dev, &info, &mut set), "descriptors")?;
    let push = VkPushConstantRange { stageFlags: VK_SHADER_STAGE_ALL as u32, offset: 0, size: PUSH as u32 }; let info = VkPipelineLayoutCreateInfo { setLayoutCount: 1, pSetLayouts: &sl, pushConstantRangeCount: 1, pPushConstantRanges: &push, ..Default::default() }; let mut layout = 0; ok(d.vkCreatePipelineLayout(dev, &info, null(), &mut layout), "pipelines")?;

    let ready = ready(&d, dev); let v = p.driverVersion; let about = format!("{}, Vulkan {}.{}.{}{}", text(&p.deviceName), p.apiVersion >> 22, p.apiVersion >> 12 & 0x3FF, p.apiVersion & 0xFFF, if can { ", ray tracing" } else { "" }) + &format!(", driver {}", driver(p.vendorID, v)); let _ = ABOUT.set(about.clone());
    let press = [0; 2].map(|_: u64| { let mut q = 0; if can { d.vkCreateQueryPool(dev, &VkQueryPoolCreateInfo { queryType: VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR, queryCount: Accel::PRESS as u32, ..Default::default() }, null(), &mut q); } q });
    if !clock > 0 && clock > 0 || p.limits.bufferImageGranularity > NEAR { crate::log::note(&format!("the card: clock of {} bits, pictures and buffers {} bytes apart", clock.count_ones(), p.limits.bufferImageGranularity)); }
    crate::log::note(&format!("the card draws from lists it fills itself: {}, with their length from there too: {}", many > 0, counted > 0));
    let mut free = 0; d.vkCreateFence(dev, &VkFenceCreateInfo::default(), null(), &mut free);
    let g = Gpu { clock, apart: p.limits.bufferImageGranularity > NEAR, press, i, d, vk, phys, dev, queue, family, types, about, vendor: p.vendorID, ray: can, many: many > 0, counted: counted > 0, lag, share, whole, luid, tick: p.limits.timestampPeriod as f64, align: p.limits.minStorageBufferOffsetAlignment.max(256), layout, set, born: ready.1.load(Relaxed), ready, inner: Mutex::default(), lane: Mutex::default(), free, window: Mutex::default(), space: Default::default() };
    if have(BUDGET) { let p = unsafe { get(vk, c"vkGetPhysicalDeviceMemoryProperties2".as_ptr()) }; if !p.is_null() { let _ = ROOM.set((unsafe { std::mem::transmute::<*const c_void, AskRoom>(p.cast()) }, phys)); } }
    if tells { let p = unsafe { proc(dev, c"vkGetDeviceFaultInfoEXT".as_ptr()) }; if !p.is_null() { let _ = ASK.set(unsafe { std::mem::transmute::<*const c_void, AskFault>(p) }); } }
    let _ = GPU.set(g); let g = gpu();
    for i in 0..FRAMES * 2 {
        let mut f = Frame { room: if i < FRAMES { ARENA } else { SMALL }, ..Frame::default() }; let info = VkCommandPoolCreateInfo { queueFamilyIndex: family, ..Default::default() }; ok(g.d.vkCreateCommandPool(dev, &info, null(), &mut f.pool), "commands")?;
        g.more(&mut f)?;
        g.d.vkCreateFence(dev, &VkFenceCreateInfo::default(), null(), &mut f.fence); f.ready = [g.semaphore(), g.semaphore()]; let info = VkQueryPoolCreateInfo { queryType: VK_QUERY_TYPE_TIMESTAMP, queryCount: MARKS, ..Default::default() }; g.d.vkCreateQueryPool(dev, &info, null(), &mut f.queries);
        let a = Buffer::host(f.room)?; f.arena = (a.buf, a.at, a.map); std::mem::forget(a); g.lock().frames.push(f);
    }
    g.begin()
}

// ---- shaders made ready by the driver, kept for the next start: without them the first start of a new version takes 8 s instead of 1
const MOST: usize = 96 << 20; // a file larger than this is full of old versions
/// Next to the program (DSF_CACHE: another folder; "0": nothing is kept)
fn kept() -> Option<PathBuf> { match std::env::var_os("DSF_CACHE") { Some(d) if d == "0" => None, Some(d) => Some(PathBuf::from(d)), None => Some(crate::system::program().ok()?.with_file_name("cache")) }.map(|d| d.join("shaders.bin")) }
/// So that a file cut short or changed never reaches the driver. Whether it fits the card and the driver, Vulkan sees by itself
fn seal(b: &[u8]) -> [u8; 16] { let mut h = 0xcbf2_9ce4_8422_2325u64; for c in b.chunks(8) { let mut w = [0; 8]; w[..c.len()].copy_from_slice(c); h = (h ^ u64::from_le_bytes(w)).wrapping_mul(0x0100_0000_01b3).rotate_left(29); } let mut s = [0; 16]; s[..8].copy_from_slice(b"ReDSF 1\0"); s[8..].copy_from_slice(&(h ^ b.len() as u64).to_le_bytes()); s }
fn unseal(b: &[u8]) -> Option<&[u8]> { let (s, b) = b.split_at_checked(16)?; (b.len() <= MOST && seal(b) == s).then_some(b) }
fn ready(d: &Device, dev: VkDevice) -> (VkPipelineCache, AtomicUsize) {
    let file = kept().and_then(|f| fs::read(f).ok()); let old = file.as_deref().and_then(unseal).unwrap_or(&[]); if file.is_some() && old.is_empty() { crate::log::note("the kept shaders are damaged or too many, they are made anew"); }
    let make = |b: &[u8]| { let mut c = 0; let r = d.vkCreatePipelineCache(dev, &VkPipelineCacheCreateInfo { initialDataSize: b.len(), pInitialData: b.as_ptr().cast(), ..Default::default() }, null(), &mut c); if r < 0 { 0 } else { c } };
    let c = match make(old) { 0 => make(&[]), c => c }; (c, AtomicUsize::new(old.len()))
}

// ---- how much memory of the card this program may have now. VK_EXT_memory_budget: other programs take their part, and what goes over is moved to the slow memory of the computer, which is seen as jerks
const BUDGET: &CStr = c"VK_EXT_memory_budget"; type AskRoom = unsafe extern "system" fn(VkPhysicalDevice, *mut Rooms); static ROOM: OnceLock<(AskRoom, VkPhysicalDevice)> = OnceLock::new();
#[repr(C)] struct Rooms { kind: VkStructureType, next: *mut c_void, heaps: VkPhysicalDeviceMemoryProperties }
#[repr(C)] struct Budget { kind: VkStructureType, next: *mut c_void, may: [u64; 16], has: [u64; 16] }
/// Of the card's own largest memory in MB: what this program uses, and what the system lets it have. None: the driver does not tell
pub fn budget() -> Option<(u64, u64)> {
    let (ask, card) = ROOM.get()?; let mut b = Budget { kind: 1_000_237_000, next: null_mut(), may: [0; 16], has: [0; 16] }; let mut r = Rooms { kind: 1_000_059_006, next: (&raw mut b).cast(), heaps: Default::default() }; unsafe { ask(*card, &mut r); }
    let i = (0..r.heaps.memoryHeapCount as usize).filter(|&i| r.heaps.memoryHeaps[i].flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT as u32 != 0).max_by_key(|&i| r.heaps.memoryHeaps[i].size)?; (b.may[i] > 0).then_some((b.has[i] >> 20, b.may[i] >> 20))
}
// ---- why the card stopped, for the log. VK_EXT_device_fault: the driver names the address that was read or written wrongly
const FAULT: &CStr = c"VK_EXT_device_fault"; static ASK: OnceLock<AskFault> = OnceLock::new(); static TOLD: AtomicBool = AtomicBool::new(false);
type AskFault = unsafe extern "system" fn(VkDevice, *mut FaultCounts, *mut FaultInfo) -> VkResult;
#[repr(C)] struct Fault { kind: VkStructureType, next: *mut c_void, on: u32, more: u32 }
impl Default for Fault { fn default() -> Self { Fault { kind: 1_000_341_000, next: null_mut(), on: 0, more: 0 } } }
#[repr(C)] struct FaultCounts { kind: VkStructureType, next: *mut c_void, places: u32, makers: u32, bytes: u64 }
#[repr(C)] #[derive(Clone, Copy, Default)] struct FaultPlace { kind: i32, at: u64, exact: u64 }
#[repr(C)] #[derive(Clone, Copy)] struct FaultMaker { text: [c_char; 256], code: u64, data: u64 }
#[repr(C)] struct FaultInfo { kind: VkStructureType, next: *mut c_void, text: [c_char; 256], places: *mut FaultPlace, makers: *mut FaultMaker, bytes: *mut c_void }

impl Gpu {
    // Never reset a fence, reuse a command pool or free a frame's images after a failed wait.
    fn completed(&self, l: &Inner, r: VkResult, what: &str) -> Result<(), String> {
        if r == 0 { return Ok(()); }
        if r == LOST { GONE.store(true, Relaxed); } if r < 0 { self.lost(l, r); }
        Err(format!("Vulkan: {what} failed ({r})"))
    }
    /// The card does not answer any more: writes down once which part of a picture it did not finish, and what the driver says about it
    fn lost(&self, l: &Inner, result: VkResult) {
        if TOLD.swap(true, Relaxed) { return; } let note = |t: String| crate::log::note(&t);
        for (i, f) in l.frames.iter().enumerate().filter(|f| self.clock > 0 && !f.1.marks.is_empty()) {
            let n = f.marks.len(); let mut t = vec![[0u64; 2]; n]; self.d.vkGetQueryPoolResults(self.dev, f.queries, 0, n as u32, n * 16, t.as_mut_ptr().cast(), 16, (VK_QUERY_RESULT_64_BIT as u32) | 4); // 4: with whether each is there
            let done = t.iter().take_while(|t| t[1] != 0).count(); note(format!("the graphics card stopped; frame {i}: {}", match (done, f.marks.get(done)) { (_, None) => "finished".into(), (0, Some(m)) => format!("nothing finished, before the end of \"{m}\""), (k, Some(m)) => format!("finished up to \"{}\", stopped in \"{m}\"", f.marks[k - 1]) }));
        }
        // vkGetDeviceFaultInfoEXT is valid only after VK_ERROR_DEVICE_LOST.
        if result != -4 { return; }
        let Some(ask) = ASK.get() else { note("the driver cannot say why (no VK_EXT_device_fault)".into()); return }; let mut n = FaultCounts { kind: 1_000_341_001, next: null_mut(), places: 0, makers: 0, bytes: 0 }; if unsafe { ask(self.dev, &mut n, null_mut()) } < 0 { note("the driver does not say why".into()); return; }
        let mut places = vec![FaultPlace::default(); n.places as usize]; let mut makers = vec![FaultMaker { text: [0; 256], code: 0, data: 0 }; n.makers as usize]; n.bytes = 0; let mut info = FaultInfo { kind: 1_000_341_002, next: null_mut(), text: [0; 256], places: places.as_mut_ptr(), makers: makers.as_mut_ptr(), bytes: null_mut() }; if unsafe { ask(self.dev, &mut n, &mut info) } < 0 { note("the driver does not say why".into()); return; }
        note(format!("the driver says: {}", text(&info.text))); for p in places.iter().take(n.places as usize) { note(format!("  {} at {:#x}, within {} bytes", ["nothing", "wrong read", "wrong write", "wrong execution", "instruction unknown", "instruction not valid", "instruction with a fault"].get(p.kind as usize).unwrap_or(&"something"), p.at, p.exact)); for l in whose(p.at, p.exact) { note(format!("    {l}")); } } for m in makers.iter().take(n.makers as usize) { note(format!("  {} ({:#x}, {:#x})", text(&m.text), m.code, m.data)); }
    }
    /// Keeps the shaders for the next start, when there are new ones. Another copy of the program may do the same at that moment
    pub fn keep(&self) {
        let Some(f) = kept() else { return }; let mut n = 0; if self.ready.0 == 0 || self.d.vkGetPipelineCacheData(self.dev, self.ready.0, &mut n, null_mut()) < 0 || self.ready.1.swap(n, Relaxed) == n { return; }
        let mut b = vec![0u8; n + 16]; if self.d.vkGetPipelineCacheData(self.dev, self.ready.0, &mut n, b[16..].as_mut_ptr().cast()) != 0 { return; } b.truncate(n + 16); let s = seal(&b[16..]); b[..16].copy_from_slice(&s);
        let new = f.with_extension(format!("{}.new", std::process::id())); let done = f.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| fs::write(&new, &b)).and_then(|_| fs::rename(&new, &f));
        match done { Ok(()) => crate::log::note(&format!("the shaders are kept, {} KB", n >> 10)), Err(e) => { let _ = fs::remove_file(&new); crate::log::note(&format!("the shaders cannot be kept: {e}")); } }
    }
    fn lock(&self) -> MutexGuard<'_, Inner> { self.inner.lock().unwrap_or_else(|e| e.into_inner()) }
    fn semaphore(&self) -> VkSemaphore { let mut s = 0; self.d.vkCreateSemaphore(self.dev, &VkSemaphoreCreateInfo::default(), null(), &mut s); s }
    /// Room for one more part of a frame. How many there are depends on the settings: FSR, DLSS 5, a generated picture and the picture that waits for its turn each cut the frame
    fn more(&self, f: &mut Frame) -> Result<(), String> { let info = VkCommandBufferAllocateInfo { commandPool: f.pool, commandBufferCount: 1, ..Default::default() }; let mut c = Default::default(); ok(self.d.vkAllocateCommandBuffers(self.dev, &info, &mut c), "commands")?; f.cmds.push(c); Ok(()) }
    pub fn cmd(&self) -> VkCommandBuffer { let l = self.lock(); let f = &l.frames[l.now()]; f.cmds[f.part] }

    // ---- memory
    /// back: the processor reads from it. Only cached memory is quick for that, from the ordinary kind a picture of 1080p took 29 ms
    fn take(&self, need: &VkMemoryRequirements, host: bool, picture: bool, back: bool) -> Result<(Place, VkDeviceMemory, usize), String> {
        let t = &self.types; let want = if host { VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT } else { VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT } as u32; let cached = want | VK_MEMORY_PROPERTY_HOST_CACHED_BIT as u32; let fits = |i: &u32, w: u32, not: u32| need.memoryTypeBits >> i & 1 == 1 && t.memoryTypes[*i as usize].propertyFlags & w == w && t.memoryTypes[*i as usize].propertyFlags & not == 0;
        let kind = (0..t.memoryTypeCount).find(|i| back && fits(i, cached, 0)).or((0..t.memoryTypeCount).find(|i| fits(i, want, if host { VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT as u32 } else { VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT as u32 }))).or((0..t.memoryTypeCount).find(|i| fits(i, want, 0))).or((0..t.memoryTypeCount).find(|i| fits(i, 0, 0))).ok_or("No memory of the right kind")?;
        let mut l = self.lock(); let (al, size) = (need.alignment.max(NEAR), need.size.next_multiple_of(NEAR)); let picture = picture && self.apart;
        for (b, k) in l.blocks.iter_mut().enumerate().filter(|b| b.1.kind == kind && b.1.picture == picture && (b.1.map > 0 || !host)) {
            for j in 0..k.free.len() { let (at, room) = k.free[j]; let start = at.next_multiple_of(al); if start + size <= at + room { k.free.remove(j); if start > at { k.free.push((at, start - at)); } if start + size < at + room { k.free.push((start + size, at + room - start - size)); } return Ok((Place { block: b, at: start, size }, k.memory, if k.map > 0 { k.map + start as usize } else { 0 })); } }
        }
        let all = VkMemoryAllocateFlagsInfo { flags: VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT as u32, ..Default::default() }; let info = VkMemoryAllocateInfo { pNext: (&raw const all).cast(), allocationSize: size.max(BLOCK), memoryTypeIndex: kind, ..Default::default() }; let mut memory = 0;
        if self.d.vkAllocateMemory(self.dev, &info, null(), &mut memory) < 0 { return Err(format!("The graphics card has no more memory ({} MB more were needed)", size >> 20)); }
        let mut map = null_mut(); if host { ok(self.d.vkMapMemory(self.dev, memory, 0, !0, 0, &mut map), "memory")?; } let free = if size < BLOCK { vec![(size, BLOCK - size)] } else { vec![] };
        l.blocks.push(Block { memory, kind, picture, map: map as usize, free, size: size.max(BLOCK) }); Ok((Place { block: l.blocks.len() - 1, at: 0, size }, memory, map as usize))
    }
    fn give(l: &mut Inner, p: Place) {
        let f = &mut l.blocks[p.block].free; f.push((p.at, p.size)); f.sort(); let mut out: Vec<(u64, u64)> = vec![]; for &(a, n) in f.iter() { match out.last_mut() { Some(q) if q.0 + q.1 == a => q.1 += n, _ => out.push((a, n)) } } *f = out;
    }
    /// Megabytes taken from the driver, and used of them
    pub fn memory(&self) -> (u64, u64) { let l = self.lock(); let all: u64 = l.blocks.iter().map(|b| b.size).sum(); let free: u64 = l.blocks.iter().flat_map(|b| &b.free).map(|f| f.1).sum(); (all >> 20, (all - free) >> 20) }
    fn slot(&self, kind: usize, view: VkImageView) -> u32 {
        let n = { let mut l = self.lock(); let s = &mut l.slots[kind]; s.1.pop().unwrap_or_else(|| { s.0 += 1; s.0 - 1 }) }; assert!(n < [TEXTURES, STORES][kind], "too many pictures");
        let i = VkDescriptorImageInfo { sampler: 0, imageView: view, imageLayout: VK_IMAGE_LAYOUT_GENERAL }; let w = VkWriteDescriptorSet { dstSet: self.set, dstBinding: kind as u32 + 1, dstArrayElement: n, descriptorCount: 1, descriptorType: [VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, VK_DESCRIPTOR_TYPE_STORAGE_IMAGE][kind], pImageInfo: &i, ..Default::default() };
        self.d.vkUpdateDescriptorSets(self.dev, 1, &w, 0, null()); n
    }

    /// Does the card take pictures of this kind? Asked before one is made: a driver may answer a wrong wish with nonsense
    fn able(&self, format: VkFormat, usage: u32) -> Result<(), String> {
        let mut p = VkFormatProperties::default(); self.i.vkGetPhysicalDeviceFormatProperties(self.phys, format, &mut p); let need = [(VK_IMAGE_USAGE_SAMPLED_BIT, VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT), (VK_IMAGE_USAGE_STORAGE_BIT, VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT), (VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT, VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT), (VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT, VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT)].into_iter().filter(|n| usage & n.0 as u32 != 0).fold(0, |a, n| a | n.1 as u32);
        if p.optimalTilingFeatures & need == need { Ok(()) } else { Err(format!("This graphics card cannot use pictures of the format {format} as ReDSF needs them ({need:#x}, it has {:#x})", p.optimalTilingFeatures)) }
    }

    // ---- frames
    /// Starts writing commands. Waits for the frame before the last one
    fn begin(&self) -> Result<(), String> {
        let mut l = self.lock(); let now = l.now();
        if l.frames[now].sent {
            let fence = l.frames[now].fence; drop(l); let r = self.d.vkWaitForFences(self.dev, 1, &fence, 1, !0); l = self.lock(); // another thread may go on meanwhile
            self.completed(&l, r, "waiting for a frame")?;
            ok(self.d.vkResetFences(self.dev, 1, &fence), "resetting a frame fence")?;
            l.frames[now].sent = false;
        }
        let f = &mut l.frames[now];
        let mut times = vec![]; let n = if self.clock > 0 { f.marks.len() } else { 0 }; let mut t = vec![0u64; n]; if n > 1 && self.d.vkGetQueryPoolResults(self.dev, f.queries, 0, n as u32, n * 8, t.as_mut_ptr().cast(), 8, VK_QUERY_RESULT_64_BIT as u32) == 0 { /* else some of them are missing, and the difference would be nonsense */ times = (1..n).map(|i| (f.marks[i], (t[i].wrapping_sub(t[i - 1]) & self.clock) as f64 * self.tick / 1e6)).collect(); }
        f.marks.clear(); f.used = 0; let trash = std::mem::take(&mut f.trash); f.part = 0; let (pool, queries) = (f.pool, f.queries); if !times.is_empty() && LINE.get() == 0 { l.times = times; if crate::safe::detailed() && l.listed < 5 { l.listed += 1; let t = format!("picture {} on the card, ms: {}", l.listed, l.times.iter().map(|t| format!("{} {:.2}", t.0, t.1)).collect::<Vec<_>>().join(", ")); crate::log::note(&t); } }
        for t in trash { match t {
            Trash::Buffer(b, p) => { self.d.vkDestroyBuffer(self.dev, b, null()); Self::give(&mut l, p); } Trash::Accel(a) => self.d.vkDestroyAccelerationStructureKHR(self.dev, a, null()), Trash::Pipe(p) => self.d.vkDestroyPipeline(self.dev, p, null()),
            Trash::Image(i, views, p, tex, store) => { for v in views { self.d.vkDestroyImageView(self.dev, v, null()); } self.d.vkDestroyImage(self.dev, i, null()); Self::give(&mut l, p); if tex != !0 { l.slots[0].1.push(tex); } l.slots[1].1.extend(store); }
        } }
        drop(l); ok(self.d.vkResetCommandPool(self.dev, pool, 0), "resetting the command pool")?;
        self.open(); self.d.vkCmdResetQueryPool(self.cmd(), queries, 0, MARKS); Ok(())
    }
    fn open(&self) {
        let cmd = self.cmd(); let b = VkCommandBufferBeginInfo { flags: VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT as u32, ..Default::default() }; self.d.vkBeginCommandBuffer(cmd, &b);
        self.own(cmd);
    }
    /// last: of this frame, else more commands follow
    fn submit(&self, wait: Option<VkSemaphore>, tell: Option<(VkSemaphore, u64)>, last: bool) -> Result<(), String> {
        let mut l = self.lock(); let gate = std::mem::take(&mut l.gate); let now = l.now(); let f = &mut l.frames[now]; let cmd = f.cmds[f.part]; self.d.vkEndCommandBuffer(cmd); let c = VkCommandBufferSubmitInfo { commandBuffer: cmd, ..Default::default() }; let s = |(s, value)| VkSemaphoreSubmitInfo { semaphore: s, value, stageMask: ALL, ..Default::default() }; let (w, t): (Vec<_>, Vec<_>) = (wait.map(|w| (w, 0)).into_iter().chain(gate).map(s).collect(), tell.into_iter().map(s).collect());
        let info = VkSubmitInfo2 { waitSemaphoreInfoCount: w.len() as u32, pWaitSemaphoreInfos: w.as_ptr(), commandBufferInfoCount: 1, pCommandBufferInfos: &c, signalSemaphoreInfoCount: t.len() as u32, pSignalSemaphoreInfos: t.as_ptr(), ..Default::default() };
        let fence = if last { f.fence } else { 0 }; drop(l); let r = { let _l = self.lane(); self.d.vkQueueSubmit2(self.queue, 1, &info, fence) }; l = self.lock();
        let r = if broken() && l.frames[now].marks.contains(&"shapes") { LOST } else { r };
        self.completed(&l, r, "drawing (the graphics driver stopped)")?;
        let f = &mut l.frames[now]; if last { f.sent = true; } else { f.part += 1; if f.part == f.cmds.len() { self.more(f)?; } drop(l); self.open(); } Ok(())
    }
    /// Sends what is written so far and waits until it is done
    pub fn flush(&self) -> Result<(), String> {
        self.submit(None, None, true)?;
        { let mut l = self.lock(); let n = l.now(); l.frames[n].marks.clear(); }
        self.begin()?; /* waits for the fence, which comes after everything sent before it */ if LINE.get() == 0 { TURNS.fetch_add(FRAMES as u32, Relaxed); } Ok(())
    }
    /// No shaders were kept from an earlier start: the first ones take seconds
    pub fn cold(&self) -> bool { self.born == 0 }
    /// What f draws goes into frames of their own, so this thread may show pictures while the program's thread loads. One such thread at a time; until it returns only it may show pictures (`curtain`)
    pub fn aside(&self, f: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        LINE.set(1); let r = self.begin().and_then(|_| f()).and_then(|_| (0..FRAMES).try_for_each(|_| self.end(None))); LINE.set(0); r
    }
    /// For loading: `flush`, but only when a lot waits to be sent
    pub fn breathe(&self) -> Result<(), String> { let full = { let l = self.lock(); l.frames[l.now()].used > ARENA / 2 }; if full { self.flush() } else { Ok(()) } }
    /// The window that `end` shows pictures in
    pub fn window(&self, s: Surface) { *self.window.lock().unwrap_or_else(|e| e.into_inner()) = Some(s); }
    /// How large the window is now; has to be said before every picture for it
    pub fn room(&self, w: u32, h: u32) { self.space.store((w as u64) << 32 | h as u64, Relaxed); }
    /// The window goes: nothing is shown in it any more
    pub fn shut(&self) { let s = self.window.lock().unwrap_or_else(|e| e.into_inner()).take(); if let Some(s) = s { self.idle(); if s.chain != 0 { self.d.vkDestroySwapchainKHR(self.dev, s.chain, null()); } self.i.vkDestroySurfaceKHR(self.vk, s.s, null()); } }
    /// twice: two pictures come in every frame. paper: how bright white is on a screen in HDR, 0: an ordinary picture
    pub fn sync(&self, sync: Sync, twice: bool, paper: u32) { if let Some(s) = self.window.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { if (s.sync.2 > 0) != (paper > 0) { s.made = None; } s.sync = (sync, twice, paper); } }
    /// Does the window show light in HDR now? Windows has to have it on for that screen
    pub fn bright(&self) -> bool { self.window.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|s| s.wide) }
    /// Sends what is written so far together with a picture for the window
    fn show(&self, i: Flat, last: bool) -> Result<(), String> {
        let ready = { let l = self.lock(); l.frames[l.now()].ready[last as usize] }; let mut w = self.window.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(s) = w.as_mut() { let q = self.space.load(Relaxed); if q > 0 { s.room = ((q >> 32) as u32, q as u32); } if let Some(n) = s.next(ready)? { s.copy(n, i)?; self.stamp("to the window", MARKS); self.submit(Some(ready), Some((s.done[n as usize], 0)), last)?; return s.present(n); } } self.submit(None, None, last)
    }
    /// Shows the picture that waits for its turn. What the graphics card has to do is cut in two there, so the picture appears between the two halves
    pub fn second(&self) { let late = self.lock().late.take(); if let Some(i) = late { self.mark("until the real picture"); if let Err(e) = self.submit(None, None, false).and_then(|_| self.show(i, false)) { self.lock().fault = Some(e); } } }
    /// How long the picture that waits for its turn still has to wait
    pub fn due(&self) -> Option<Duration> { let l = self.lock(); l.late?; Some((l.shown? + l.every * 9 / 20).saturating_duration_since(Instant::now())) }
    /// Sends what is written so far; when it is done, the other program is told that n is ready
    pub fn hand(&self, to: &Gate, n: u64) { if let Err(e) = self.submit(None, Some((to.0, n)), false) { self.lock().fault = Some(e); } }
    /// What is written from now on waits for n of the other program
    pub fn after(&self, from: &Gate, n: u64) { self.lock().gate.push((from.0, n)); }
    /// Ends the frame, shows the picture in the window, starts the next one. With a picture made between the last one and this: that one is shown now, the real one when the graphics card is halfway through the next frame
    pub fn end(&self, show: Option<(&Image, Option<&Image>)>) -> Result<(), String> {
        let main = LINE.get() == 0; if main { if show.is_some() { raise(); } self.second(); if let Some(e) = self.lock().fault.take() { return Err(e); } } let flat = |i: &Image| Flat { image: i.image, w: i.w, h: i.h, tex: i.tex };
        match show { None => self.submit(None, None, true)?, Some((i, None)) => self.show(flat(i), true)?, Some((i, Some(between))) => { self.show(flat(between), true)?; let mut l = self.lock(); l.late = Some(flat(i)); let t = Instant::now(); if let Some(s) = l.shown.replace(t) { let d = (t - s).min(Duration::from_millis(200)); l.every = if l.every.is_zero() { d } else { (l.every * 7 + d) / 8 }; } } }
        { let mut l = self.lock(); let i = LINE.get(); l.nows[i] = (l.nows[i] + 1) % FRAMES; } self.begin()?; if main { TURNS.fetch_add(1, Relaxed); crate::log::alive(); } Ok(())
    }
    /// Radeon Anti-Lag 2: the driver waits a little before the keys are read, so that they are as fresh as possible. input: just before reading the keys, else just before showing the picture
    pub fn fresh(&self, on: bool, input: bool, frame: u64) {
        if !self.lag { return; } let p = VkAntiLagPresentationInfoAMD { stage: if input { VK_ANTI_LAG_STAGE_INPUT_AMD } else { VK_ANTI_LAG_STAGE_PRESENT_AMD }, frameIndex: frame, ..Default::default() };
        self.d.vkAntiLagUpdateAMD(self.dev, &VkAntiLagDataAMD { mode: if on { VK_ANTI_LAG_MODE_ON_AMD } else { VK_ANTI_LAG_MODE_OFF_AMD }, pPresentationInfo: &p, ..Default::default() });
    }
    /// For the program of a headset: the instance, the card, the number of our queue's family
    pub fn root(&self) -> (VkInstance, VkPhysicalDevice, u32) { (self.vk, self.phys, self.family) }
    /// A finished picture into one of the headset's, of the same size: the bytes as they are, since ours are already bent for the eye and the headset's say so by their format
    pub fn over(&self, from: &Image, to: VkImage) {
        self.wait(); self.change(to, 0, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL); let part = VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: 0, baseArrayLayer: 0, layerCount: 1 };
        let c = VkImageCopy { srcSubresource: part, dstSubresource: part, extent: VkExtent3D { width: from.w, height: from.h, depth: 1 }, ..Default::default() }; self.d.vkCmdCopyImage(self.cmd(), from.image, VK_IMAGE_LAYOUT_GENERAL, to, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &c); self.change(to, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
    }
    /// How long the parts of a finished frame took on the graphics card, in ms
    pub fn times(&self) -> Vec<(&'static str, f64)> { self.lock().times.clone() }
    /// Writes the card's clock when everything so far is done. None: there is no more room in this frame
    fn stamp(&self, name: &'static str, most: u32) -> Option<u32> { let (cmd, q, n) = { let mut l = self.lock(); let now = l.now(); let f = &mut l.frames[now]; if f.marks.len() as u32 >= most { return None; } f.marks.push(name); (f.cmds[f.part], f.queries, f.marks.len() as u32 - 1) }; if self.clock > 0 { self.d.vkCmdWriteTimestamp2(cmd, ALL, q, n); } Some(n) }
    /// For the detailed log: the shader that runs now gets a mark of its own, so `lost` can name it
    fn step(&self) { if crate::safe::detailed() { let name = self.lock().runs; self.stamp(name, MARKS - NAMED); } }
    /// Everything since the last mark counts as `name`
    pub fn mark(&self, name: &'static str) {
        let Some(n) = self.stamp(name, MARKS) else { return };
        let half = { let l = self.lock(); let sum = |n: usize| l.times.iter().take(n).map(|t| t.1).sum::<f64>(); l.late.is_some() && sum(n as usize) * 2. >= sum(MARKS as usize) }; if half { self.second(); }
    }
    /// Everything written before is finished and can be seen by everything after
    pub fn wait(&self) { let b = VkMemoryBarrier2 { srcStageMask: ALL, srcAccessMask: VK_ACCESS_2_MEMORY_WRITE_BIT, dstStageMask: ALL, dstAccessMask: VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT, ..Default::default() }; let d = VkDependencyInfo { memoryBarrierCount: 1, pMemoryBarriers: &b, ..Default::default() }; self.d.vkCmdPipelineBarrier2(self.cmd(), &d); }
    pub fn change(&self, image: VkImage, from: VkImageLayout, to: VkImageLayout) {
        let b = VkImageMemoryBarrier2 { srcStageMask: ALL, srcAccessMask: VK_ACCESS_2_MEMORY_WRITE_BIT, dstStageMask: ALL, dstAccessMask: VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT, oldLayout: from, newLayout: to, image, srcQueueFamilyIndex: !0, dstQueueFamilyIndex: !0, subresourceRange: VkImageSubresourceRange { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, baseMipLevel: 0, levelCount: !0, baseArrayLayer: 0, layerCount: !0 }, ..Default::default() };
        let d = VkDependencyInfo { imageMemoryBarrierCount: 1, pImageMemoryBarriers: &b, ..Default::default() }; self.d.vkCmdPipelineBarrier2(self.cmd(), &d);
    }

    // ---- data on its way to the graphics card
    /// Bytes for this frame only: buffer, offset, address
    pub fn put(&self, data: &[u8]) -> (VkBuffer, u64, u64) {
        let mut l = self.lock(); let now = l.now(); let f = &mut l.frames[now]; let at = f.used.next_multiple_of(self.align);
        if at + data.len() as u64 <= f.room { f.used = at + data.len() as u64; unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), (f.arena.2 + at as usize) as *mut u8, data.len()); } return (f.arena.0, at, f.arena.1 + at); }
        drop(l); let b = Buffer::host(data.len() as u64).expect("no memory"); b.fill(0, data); (b.buf, 0, b.at) // thrown away with this frame
    }
    pub fn write(&self, to: &Buffer, at: u64, data: &[u8]) { if data.is_empty() { return; } let (b, o, _) = self.put(data); let c = VkBufferCopy { srcOffset: o, dstOffset: at, size: data.len() as u64 }; self.d.vkCmdCopyBuffer(self.cmd(), b, to.buf, 1, &c); }

    /// The one list of pictures. Also after shaders that brought their own (Bound)
    pub fn own(&self, cmd: VkCommandBuffer) { for p in [VK_PIPELINE_BIND_POINT_GRAPHICS, VK_PIPELINE_BIND_POINT_COMPUTE] { self.d.vkCmdBindDescriptorSets(cmd, p, self.layout, 0, 1, &self.set, 0, null()); } }

    // ---- drawing
    pub fn compute(&self, code: &[u8], spec: &[u32]) -> Result<Pipe, String> {
        let m = self.module(code)?; let e: Vec<_> = (0..spec.len() as u32).map(|i| VkSpecializationMapEntry { constantID: i, offset: i * 4, size: 4 }).collect(); let s = VkSpecializationInfo { mapEntryCount: e.len() as u32, pMapEntries: e.as_ptr(), dataSize: spec.len() * 4, pData: spec.as_ptr().cast() };
        let info = VkComputePipelineCreateInfo { stage: VkPipelineShaderStageCreateInfo { stage: VK_SHADER_STAGE_COMPUTE_BIT, module: m, pName: c"main".as_ptr(), pSpecializationInfo: &s, ..Default::default() }, layout: self.layout, ..Default::default() }; let mut p = 0; let r = self.d.vkCreateComputePipelines(self.dev, self.ready.0, 1, &info, null(), &mut p); self.d.vkDestroyShaderModule(self.dev, m, null()); ok(r, "a shader")?; Ok(Pipe(p, VK_PIPELINE_BIND_POINT_COMPUTE, crate::safe::name(code)))
    }
    fn module(&self, code: &[u8]) -> Result<VkShaderModule, String> { let c: Vec<u32> = code.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(); let i = VkShaderModuleCreateInfo { codeSize: code.len(), pCode: c.as_ptr(), ..Default::default() }; let mut m = 0; ok(self.d.vkCreateShaderModule(self.dev, &i, null(), &mut m), "a shader")?; Ok(m) }
    pub fn graphics(&self, l: &Look) -> Result<Pipe, String> {
        let (v, f) = (self.module(l.vs)?, self.module(l.fs)?); let stage = |s, m| VkPipelineShaderStageCreateInfo { stage: s, module: m, pName: c"main".as_ptr(), ..Default::default() }; let stages = [stage(VK_SHADER_STAGE_VERTEX_BIT, v), stage(VK_SHADER_STAGE_FRAGMENT_BIT, f)];
        let input = VkPipelineVertexInputStateCreateInfo::default(); let shape = VkPipelineInputAssemblyStateCreateInfo { topology: if l.strip { VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP } else { VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST }, ..Default::default() }; let port = VkPipelineViewportStateCreateInfo { viewportCount: 1, scissorCount: 1, ..Default::default() };
        let raster = VkPipelineRasterizationStateCreateInfo { cullMode: if l.cull { VK_CULL_MODE_BACK_BIT as u32 } else { 0 }, frontFace: VK_FRONT_FACE_COUNTER_CLOCKWISE, lineWidth: 1., ..Default::default() }; let multi = VkPipelineMultisampleStateCreateInfo { rasterizationSamples: l.samples, ..Default::default() };
        let depth = VkPipelineDepthStencilStateCreateInfo { depthTestEnable: l.test as u32, depthWriteEnable: l.write as u32, depthCompareOp: VK_COMPARE_OP_GREATER_OR_EQUAL, ..Default::default() }; // 1 is near, 0 is endlessly far
        let b = VkPipelineColorBlendAttachmentState { blendEnable: l.blend as u32, srcColorBlendFactor: VK_BLEND_FACTOR_ONE, dstColorBlendFactor: VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, srcAlphaBlendFactor: if l.cover { 0 } else { VK_BLEND_FACTOR_ONE }, dstAlphaBlendFactor: VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, colorWriteMask: 15, ..Default::default() }; let blends = vec![b; l.colours.len()]; let blend = VkPipelineColorBlendStateCreateInfo { attachmentCount: blends.len() as u32, pAttachments: blends.as_ptr(), ..Default::default() };
        let live = [VK_DYNAMIC_STATE_VIEWPORT, VK_DYNAMIC_STATE_SCISSOR]; let live = VkPipelineDynamicStateCreateInfo { dynamicStateCount: 2, pDynamicStates: live.as_ptr(), ..Default::default() }; let to = VkPipelineRenderingCreateInfo { colorAttachmentCount: l.colours.len() as u32, pColorAttachmentFormats: l.colours.as_ptr(), depthAttachmentFormat: if l.test || l.write { DEPTH } else { 0 }, ..Default::default() };
        let info = VkGraphicsPipelineCreateInfo { pNext: (&raw const to).cast(), stageCount: 2, pStages: stages.as_ptr(), pVertexInputState: &input, pInputAssemblyState: &shape, pViewportState: &port, pRasterizationState: &raster, pMultisampleState: &multi, pDepthStencilState: &depth, pColorBlendState: &blend, pDynamicState: &live, layout: self.layout, ..Default::default() };
        let mut p = 0; let r = self.d.vkCreateGraphicsPipelines(self.dev, self.ready.0, 1, &info, null(), &mut p); for m in [v, f] { self.d.vkDestroyShaderModule(self.dev, m, null()); } ok(r, "a shader")?; Ok(Pipe(p, VK_PIPELINE_BIND_POINT_GRAPHICS, ""))
    }
    /// Everything that was sent is done
    fn lane(&self) -> MutexGuard<'_, ()> { self.lane.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn idle(&self) { let _l = self.lane(); self.d.vkQueueWaitIdle(self.queue); }
    /// So many points, so many times
    pub fn draw(&self, points: u32, times: u32) { self.d.vkCmdDraw(self.cmd(), points, times, 0, 0); }
    /// So many points, from this one on
    pub fn draw_from(&self, first: u32, points: u32) { self.d.vkCmdDraw(self.cmd(), points, 1, first, 0); }
    /// The numbers of the points for the draws that follow, 32 bits each
    pub fn index(&self, from: VkBuffer, at: u64) { self.d.vkCmdBindIndexBuffer(self.cmd(), from, at, VK_INDEX_TYPE_UINT32); }
    /// base: what the shader sees as the number of the instance
    pub fn draw_indexed(&self, count: u32, first: u32, base: u32) { self.d.vkCmdDrawIndexed(self.cmd(), count, 1, first, 0, base); }
    /// n draws from a buffer, `stride` bytes apart
    pub fn draw_list(&self, from: VkBuffer, at: u64, n: u32, stride: u32) { self.d.vkCmdDrawIndexedIndirect(self.cmd(), from, at, n, stride); }
    /// The same with how many of them there are from a buffer too, no more than n
    pub fn draw_counted(&self, from: VkBuffer, at: u64, count: u64, n: u32, stride: u32) { self.d.vkCmdDrawIndexedIndirectCount(self.cmd(), from, at, from, count, n, stride); }
    pub fn dispatch(&self, x: u32, y: u32, z: u32) { self.part(x, y, z); self.step(); }
    /// One of many of the same shader without a barrier between them: together they get one mark in the detailed log, from a `dispatch` at the end
    pub fn part(&self, x: u32, y: u32, z: u32) { self.d.vkCmdDispatch(self.cmd(), x, y, z); }
    /// All of a buffer into another
    pub fn copy(&self, from: &Buffer, to: &Buffer) { let c = VkBufferCopy { srcOffset: 0, dstOffset: 0, size: from.size.min(to.size) }; self.d.vkCmdCopyBuffer(self.cmd(), from.buf, to.buf, 1, &c); }
    pub fn bind(&self, p: &Pipe) { if crate::safe::detailed() && !p.2.is_empty() { self.lock().runs = p.2; } self.d.vkCmdBindPipeline(self.cmd(), p.1, p.0); }
    pub fn push<T: Copy>(&self, v: &T) { assert!(size_of::<T>() <= PUSH); self.d.vkCmdPushConstants(self.cmd(), self.layout, VK_SHADER_STAGE_ALL as u32, 0, size_of::<T>() as u32, (v as *const T).cast()); }
    /// A compute pass over so many pixels, in groups of 8x8, with a barrier after it
    pub fn run<T: Copy>(&self, p: &Pipe, v: &T, w: u32, h: u32) { self.bind(p); self.push(v); self.d.vkCmdDispatch(self.cmd(), w.div_ceil(8), h.div_ceil(8), 1); self.step(); self.wait(); }
    /// Draws into pictures. The colours are cleared to zero where asked, the depth to far away
    pub fn pass(&self, colours: &[(&Image, bool)], depth: Option<(&Image, bool)>, draw: impl FnOnce()) {
        let (w, h) = colours.first().map(|c| (c.0.w, c.0.h)).or(depth.map(|d| (d.0.w, d.0.h))).unwrap(); let part = |i: &Image, clear| VkRenderingAttachmentInfo { imageView: i.view, imageLayout: VK_IMAGE_LAYOUT_GENERAL, loadOp: if clear { VK_ATTACHMENT_LOAD_OP_CLEAR } else { VK_ATTACHMENT_LOAD_OP_LOAD }, storeOp: VK_ATTACHMENT_STORE_OP_STORE, ..Default::default() };
        let c: Vec<_> = colours.iter().map(|c| part(c.0, c.1)).collect(); let d = depth.map(|d| part(d.0, d.1)); let area = VkRect2D { offset: VkOffset2D { x: 0, y: 0 }, extent: VkExtent2D { width: w, height: h } };
        let r = VkRenderingInfo { renderArea: area, layerCount: 1, colorAttachmentCount: c.len() as u32, pColorAttachments: c.as_ptr(), pDepthAttachment: d.as_ref().map_or(null(), |d| d), ..Default::default() }; let cmd = self.cmd(); self.d.vkCmdBeginRendering(cmd, &r);
        let v = VkViewport { x: 0., y: h as f32, width: w as f32, height: -(h as f32), minDepth: 0., maxDepth: 1. }; self.d.vkCmdSetViewport(cmd, 0, 1, &v); self.d.vkCmdSetScissor(cmd, 0, 1, &area); draw(); self.d.vkCmdEndRendering(cmd); self.wait();
    }
}

/// How a pipeline for drawing works. cover: the alpha of the picture then says how much is still seen through what was drawn (smoke). colours: formats of the pictures drawn into
pub struct Look<'a> { pub vs: &'a [u8], pub fs: &'a [u8], pub colours: &'a [VkFormat], pub test: bool, pub write: bool, pub cull: bool, pub blend: bool, pub strip: bool, pub samples: i32, pub cover: bool }
impl Default for Look<'_> { fn default() -> Self { Look { vs: &[], fs: &[], colours: &[], test: true, write: true, cull: true, blend: false, strip: false, samples: 1, cover: false } } }
pub struct Pipe(VkPipeline, VkPipelineBindPoint, /* what a compute shader is called */ &'static str);
impl Drop for Pipe { fn drop(&mut self) { let mut l = gpu().lock(); let n = l.now(); l.frames[n].trash.push(Trash::Pipe(self.0)); } }

/// at: address for the shaders
/// Shaders made by others (nrd.rs). They do not know the one list: their pictures are bound one by one, before each of them
pub struct Bound { sets: [VkDescriptorSetLayout; 2], layout: VkPipelineLayout, smp: [VkSampler; 2], pools: [VkDescriptorPool; Bound::ROUND], now: usize, pipes: Vec<VkPipeline>, at: Places }
/// Where they look for what: the numbers of two samplers (sharp, smooth) and of their constants, the first number of the pictures to write and to read and how many there are; the constants are in the other one of two sets than the pictures
#[derive(Clone, Copy)] pub struct Places { pub smooth: u32, pub constants: u32, pub write: (u32, u32), pub read: (u32, u32), pub pictures: usize }
impl Bound {
    const ROUND: usize = FRAMES * 2; /* both eyes of a headset */ const MOST: u32 = 64; // shaders in one go
    pub fn new(codes: &[&[u8]], entry: &CStr, at: Places) -> Result<Bound, String> {
        let g = gpu(); let d = &g.d; let mut b = Bound { sets: [0; 2], layout: 0, smp: [0; 2], pools: [0; Bound::ROUND], now: 0, pipes: vec![], at };
        for (s, f) in b.smp.iter_mut().zip([VK_FILTER_NEAREST, VK_FILTER_LINEAR]) { let e = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE; let i = VkSamplerCreateInfo { magFilter: f, minFilter: f, mipmapMode: VK_SAMPLER_MIPMAP_MODE_NEAREST, addressModeU: e, addressModeV: e, addressModeW: e, maxLod: 16., ..Default::default() }; ok(d.vkCreateSampler(g.dev, &i, null(), s), "a sampler")?; }
        let one = |binding, kind, smp: *const VkSampler| VkDescriptorSetLayoutBinding { binding, descriptorType: kind, descriptorCount: 1, stageFlags: VK_SHADER_STAGE_COMPUTE_BIT as u32, pImmutableSamplers: smp };
        let pictures: Vec<_> = (0..at.write.1).map(|i| one(at.write.0 + i, VK_DESCRIPTOR_TYPE_STORAGE_IMAGE, null())).chain((0..at.read.1).map(|i| one(at.read.0 + i, VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, null()))).collect(); let rest = vec![one(at.smooth, VK_DESCRIPTOR_TYPE_SAMPLER, &b.smp[0]), one(at.smooth + 1, VK_DESCRIPTOR_TYPE_SAMPLER, &b.smp[1]), one(at.constants, VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, null())];
        for (i, l) in [pictures, rest].iter().enumerate() { let how = vec![VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT as u32; l.len()]; let how = VkDescriptorSetLayoutBindingFlagsCreateInfo { bindingCount: l.len() as u32, pBindingFlags: how.as_ptr(), ..Default::default() }; let info = VkDescriptorSetLayoutCreateInfo { pNext: (&raw const how).cast(), bindingCount: l.len() as u32, pBindings: l.as_ptr(), ..Default::default() }; ok(d.vkCreateDescriptorSetLayout(g.dev, &info, null(), &mut b.sets[if i == 0 { at.pictures } else { 1 - at.pictures }]), "descriptors")?; }
        let info = VkPipelineLayoutCreateInfo { setLayoutCount: 2, pSetLayouts: b.sets.as_ptr(), ..Default::default() }; ok(d.vkCreatePipelineLayout(g.dev, &info, null(), &mut b.layout), "pipelines")?;
        let sizes = [(VK_DESCRIPTOR_TYPE_STORAGE_IMAGE, at.write.1), (VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, at.read.1), (VK_DESCRIPTOR_TYPE_SAMPLER, 2), (VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, 1)].map(|(t, n)| VkDescriptorPoolSize { type_: t, descriptorCount: n.max(1) * Bound::MOST }); for p in &mut b.pools { let info = VkDescriptorPoolCreateInfo { maxSets: Bound::MOST * 2, poolSizeCount: 4, pPoolSizes: sizes.as_ptr(), ..Default::default() }; ok(d.vkCreateDescriptorPool(g.dev, &info, null(), p), "descriptors")?; }
        for c in codes { let m = g.module(c)?; let info = VkComputePipelineCreateInfo { stage: VkPipelineShaderStageCreateInfo { stage: VK_SHADER_STAGE_COMPUTE_BIT, module: m, pName: entry.as_ptr(), ..Default::default() }, layout: b.layout, ..Default::default() }; let mut p = 0; let r = d.vkCreateComputePipelines(g.dev, g.ready.0, 1, &info, null(), &mut p); d.vkDestroyShaderModule(g.dev, m, null()); ok(r, "a shader")?; b.pipes.push(p); }
        Ok(b)
    }
    /// Before the first shader of a frame. The places of the pictures used a round ago are free again: that frame is finished
    pub fn begin(&mut self) { self.now = (self.now + 1) % Bound::ROUND; let g = gpu(); g.d.vkResetDescriptorPool(g.dev, self.pools[self.now], 0); }
    pub fn run(&self, pipe: usize, write: &[&Image], read: &[&Image], constants: &[u8], groups: (u32, u32)) -> Result<(), String> {
        let g = gpu(); let mut sets = [0; 2]; let info = VkDescriptorSetAllocateInfo { descriptorPool: self.pools[self.now], descriptorSetCount: 2, pSetLayouts: self.sets.as_ptr(), ..Default::default() }; ok(g.d.vkAllocateDescriptorSets(g.dev, &info, sets.as_mut_ptr()), "descriptors")?;
        let see: Vec<_> = write.iter().chain(read).map(|i| VkDescriptorImageInfo { imageView: i.view, imageLayout: VK_IMAGE_LAYOUT_GENERAL, ..Default::default() }).collect(); let to = sets[self.at.pictures];
        let mut all: Vec<_> = see.iter().enumerate().map(|(i, s)| { let (first, i, t) = if i < write.len() { (self.at.write.0, i, VK_DESCRIPTOR_TYPE_STORAGE_IMAGE) } else { (self.at.read.0, i - write.len(), VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE) }; VkWriteDescriptorSet { dstSet: to, dstBinding: first + i as u32, descriptorCount: 1, descriptorType: t, pImageInfo: s, ..Default::default() } }).collect();
        let (buffer, offset, _) = if constants.is_empty() { (0, 0, 0) } else { g.put(constants) }; let b = VkDescriptorBufferInfo { buffer, offset, range: constants.len() as u64 }; if !constants.is_empty() { all.push(VkWriteDescriptorSet { dstSet: sets[1 - self.at.pictures], dstBinding: self.at.constants, descriptorCount: 1, descriptorType: VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, pBufferInfo: &b, ..Default::default() }); }
        g.d.vkUpdateDescriptorSets(g.dev, all.len() as u32, all.as_ptr(), 0, null()); let c = g.cmd(); let p = VK_PIPELINE_BIND_POINT_COMPUTE; g.d.vkCmdBindPipeline(c, p, self.pipes[pipe]); g.d.vkCmdBindDescriptorSets(c, p, self.layout, 0, 2, sets.as_ptr(), 0, null()); g.d.vkCmdDispatch(c, groups.0, groups.1, 1); g.wait(); Ok(())
    }
    /// After the last one
    pub fn end(&self) { let g = gpu(); g.own(g.cmd()); }
}
impl Drop for Bound { fn drop(&mut self) { let g = gpu(); let (d, v) = (&g.d, g.dev); g.idle(); for &p in &self.pipes { d.vkDestroyPipeline(v, p, null()); } for p in self.pools { d.vkDestroyDescriptorPool(v, p, null()); } d.vkDestroyPipelineLayout(v, self.layout, null()); for s in self.sets { d.vkDestroyDescriptorSetLayout(v, s, null()); } for s in self.smp { d.vkDestroySampler(v, s, null()); } } }

pub struct Buffer { pub buf: VkBuffer, pub at: u64, pub size: u64, place: Place, map: usize }
/// Which buffers there are and which were just given back, with the place in the source that made them: a wrong address says nothing by itself
#[derive(Default)] struct Known { live: std::collections::BTreeMap<u64, (u64, &'static std::panic::Location<'static>)>, gone: std::collections::VecDeque<(u64, u64, &'static std::panic::Location<'static>)> }
/// Pictures this thread of the program has sent, counted after the wait for the one before the last; `flush` waits for all of them. What was written FRAMES turns ago is done. And the turn of the last question of `Accel::measure`, for each of its two lists
static TURNS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); static ASKED: [std::sync::atomic::AtomicU32; 2] = [const { std::sync::atomic::AtomicU32::new(0) }; 2];
fn answered(now: u32, asked: u32) -> bool { now.wrapping_sub(asked) >= FRAMES as u32 }
static KNOWN: Mutex<Known> = Mutex::new(Known { live: std::collections::BTreeMap::new(), gone: std::collections::VecDeque::new() });
fn whose(at: u64, exact: u64) -> Vec<String> { let k = KNOWN.lock().unwrap_or_else(|e| e.into_inner()); near(&k, at, exact) }
fn near(k: &Known, at: u64, exact: u64) -> Vec<String> {
    let e = exact.max(1); let (lo, hi) = if e.is_power_of_two() { (at & !(e - 1), (at & !(e - 1)).saturating_add(e)) } else { (at, at.saturating_add(e)) }; let mut out = vec![];
    for (a, (n, l)) in k.live.range(..hi).rev().take(3) { out.push(if a + n > lo { format!("in the buffer of {l}, {n} bytes from {a:#x}") } else { format!("{} bytes behind the end of the buffer of {l}, {n} bytes from {a:#x}", lo - (a + n)) }); }
    if let Some((a, (n, l))) = k.live.range(hi..).next() { out.push(format!("{} bytes before the buffer of {l}, {n} bytes from {a:#x}", a - lo)); }
    for (a, n, l) in k.gone.iter().rev().filter(|g| g.0 < hi && g.0 + g.1 > lo).take(3) { out.push(format!("in a buffer GIVEN BACK, of {l}, {n} bytes from {a:#x}")); } out
}
impl Buffer {
    #[track_caller] pub fn new(size: u64) -> Result<Buffer, String> { Buffer::make(size, false, false) }
    /// Written straight by the processor
    #[track_caller] pub fn host(size: u64) -> Result<Buffer, String> { Buffer::make(size, true, false) }
    /// Written by the card, read by the processor
    #[track_caller] pub fn back(size: u64) -> Result<Buffer, String> { Buffer::make(size, true, true) }
    #[track_caller] fn make(size: u64, host: bool, back: bool) -> Result<Buffer, String> {
        let g = gpu(); let mut usage = (VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT | VK_BUFFER_USAGE_STORAGE_BUFFER_BIT | VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT | VK_BUFFER_USAGE_INDEX_BUFFER_BIT | VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT | VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT) as u32;
        if g.ray { usage |= (VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR | VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR) as u32; }
        let i = VkBufferCreateInfo { size: size.max(16), usage, ..Default::default() }; let mut buf = 0; ok(g.d.vkCreateBuffer(g.dev, &i, null(), &mut buf), "a buffer")?;
        let mut need = VkMemoryRequirements::default(); g.d.vkGetBufferMemoryRequirements(g.dev, buf, &mut need); let (place, memory, map) = g.take(&need, host, false, back)?; ok(g.d.vkBindBufferMemory(g.dev, buf, memory, place.at), "a buffer")?;
        let a = VkBufferDeviceAddressInfo { buffer: buf, ..Default::default() }; let at = g.d.vkGetBufferDeviceAddress(g.dev, &a); KNOWN.lock().unwrap_or_else(|e| e.into_inner()).live.insert(at, (size, std::panic::Location::caller())); Ok(Buffer { buf, at, size, place, map })
    }
    pub fn fill(&self, at: u64, data: &[u8]) { assert!(self.map > 0 && at + data.len() as u64 <= self.size); unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), (self.map + at as usize) as *mut u8, data.len()); } }
    pub fn read(&self) -> &[u8] { assert!(self.map > 0); unsafe { std::slice::from_raw_parts(self.map as *const u8, self.size as usize) } }
}
impl Drop for Buffer { fn drop(&mut self) { { let mut k = KNOWN.lock().unwrap_or_else(|e| e.into_inner()); if let Some((n, l)) = k.live.remove(&self.at) { if k.gone.len() == 2048 { k.gone.pop_front(); } k.gone.push_back((self.at, n, l)); } } let mut l = gpu().lock(); let n = l.now(); l.frames[n].trash.push(Trash::Buffer(self.buf, self.place)); } }

pub const DEPTH: VkFormat = VK_FORMAT_D32_SFLOAT; pub const HALF: VkFormat = VK_FORMAT_R16G16B16A16_SFLOAT; pub const RGBA8: VkFormat = VK_FORMAT_R8G8B8A8_UNORM; pub const SRGB8: VkFormat = VK_FORMAT_R8G8B8A8_SRGB; pub const R8: VkFormat = VK_FORMAT_R8_UNORM;
/// tex: its number for reading in shaders; store: numbers for writing, one for each smaller version
pub struct Image { pub image: VkImage, pub view: VkImageView, pub tex: u32, pub store: Vec<u32>, pub w: u32, pub h: u32, pub levels: u32, views: Vec<VkImageView>, place: Place, format: VkFormat }
impl Image {
    /// A picture only for reading
    pub fn still(w: u32, h: u32, depth: u32, levels: u32, format: VkFormat) -> Result<Image, String> { Image::make([w, h, depth], levels, format, 1, false) }
    /// A picture drawn into or written by compute shaders
    pub fn target(w: u32, h: u32, levels: u32, format: VkFormat) -> Result<Image, String> { Image::make([w, h, 1], levels, format, 1, true) }
    /// A picture that is only drawn into and read. The same here; Metal packs it only when no shader may write into it
    pub fn drawn(w: u32, h: u32, format: VkFormat) -> Result<Image, String> { Image::target(w, h, 1, format) }
    pub fn volume(w: u32, h: u32, d: u32, format: VkFormat) -> Result<Image, String> { Image::make([w, h, d], 1, format, 1, true) }
    pub fn multi(w: u32, h: u32, format: VkFormat, samples: i32) -> Result<Image, String> { Image::make([w, h, 1], 1, format, samples, true) }
    fn make([w, h, d]: [u32; 3], levels: u32, format: VkFormat, samples: i32, target: bool) -> Result<Image, String> {
        let g = gpu(); let deep = format == DEPTH; let flat = d == 1; let store = target && !deep && samples == 1 && format != SRGB8; let mut usage = VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VK_IMAGE_USAGE_SAMPLED_BIT; if target && flat { usage |= if deep { VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT } else { VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT }; } if store { usage |= VK_IMAGE_USAGE_STORAGE_BIT; }
        let i = VkImageCreateInfo { imageType: if flat { VK_IMAGE_TYPE_2D } else { VK_IMAGE_TYPE_3D }, format, extent: VkExtent3D { width: w, height: h, depth: d }, mipLevels: levels, arrayLayers: 1, samples, usage: usage as u32, ..Default::default() }; let mut image = 0; g.able(format, usage as u32)?; ok(g.d.vkCreateImage(g.dev, &i, null(), &mut image), "a picture")?;
        let mut need = VkMemoryRequirements::default(); g.d.vkGetImageMemoryRequirements(g.dev, image, &mut need); let (place, memory, _) = g.take(&need, false, true, false)?; ok(g.d.vkBindImageMemory(g.dev, image, memory, place.at), "a picture")?;
        let aspect = if deep { VK_IMAGE_ASPECT_DEPTH_BIT } else { VK_IMAGE_ASPECT_COLOR_BIT } as u32; let see = |first, count| { let v = VkImageViewCreateInfo { image, viewType: if flat { VK_IMAGE_VIEW_TYPE_2D } else { VK_IMAGE_VIEW_TYPE_3D }, format, subresourceRange: VkImageSubresourceRange { aspectMask: aspect, baseMipLevel: first, levelCount: count, baseArrayLayer: 0, layerCount: 1 }, ..Default::default() }; let mut h = 0; g.d.vkCreateImageView(g.dev, &v, null(), &mut h); h };
        let view = see(0, levels); let mut views = vec![view]; let b = VkImageMemoryBarrier2 { srcStageMask: ALL, dstStageMask: ALL, dstAccessMask: VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT, newLayout: VK_IMAGE_LAYOUT_GENERAL, image, srcQueueFamilyIndex: !0, dstQueueFamilyIndex: !0, subresourceRange: VkImageSubresourceRange { aspectMask: aspect, baseMipLevel: 0, levelCount: levels, baseArrayLayer: 0, layerCount: 1 }, ..Default::default() };
        let dep = VkDependencyInfo { imageMemoryBarrierCount: 1, pImageMemoryBarriers: &b, ..Default::default() }; g.d.vkCmdPipelineBarrier2(g.cmd(), &dep);
        if store { let zero = VkClearColorValue::default(); g.d.vkCmdClearColorImage(g.cmd(), image, VK_IMAGE_LAYOUT_GENERAL, &zero, 1, &b.subresourceRange); g.wait(); }
        let tex = if samples == 1 { g.slot(0, view) } else { !0 }; let store = if store { (0..levels).map(|l| { let v = if levels == 1 { view } else { let v = see(l, 1); views.push(v); v }; g.slot(1, v) }).collect() } else { vec![] };
        Ok(Image { image, view, tex, store, w, h, levels, views, place, format })
    }
    /// Sends the pixels of some versions, the largest first: offsets into data. `wait` is up to the caller
    pub fn send(&self, data: &[u8], levels: &[usize], part: [u32; 5]) { let (b, o, _) = gpu().put(data); self.copied(b, o, levels, part); }
    /// The whole picture from a buffer that is filled already, by any thread: nothing waits for the copying here. The buffer may be dropped at once
    pub fn lay(&self, from: &Buffer) { self.copied(from.buf, 0, &[0], [0, 0, self.w, self.h, 1]); }
    fn copied(&self, b: VkBuffer, o: u64, levels: &[usize], [x, y, w, h, d]: [u32; 5]) {
        let g = gpu(); let r: Vec<_> = levels.iter().enumerate().map(|(l, at)| VkBufferImageCopy { bufferOffset: o + *at as u64, bufferRowLength: 0, bufferImageHeight: 0, imageSubresource: VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: l as u32, baseArrayLayer: 0, layerCount: 1 }, imageOffset: VkOffset3D { x: x as i32, y: y as i32, z: 0 }, imageExtent: VkExtent3D { width: (w >> l).max(1), height: (h >> l).max(1), depth: d } }).collect();
        g.d.vkCmdCopyBufferToImage(g.cmd(), b, self.image, VK_IMAGE_LAYOUT_GENERAL, r.len() as u32, r.as_ptr());
    }
    /// Everything into another picture, also of another size
    pub fn copy(&self, to: &Image) {
        let g = gpu(); let part = VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: 0, baseArrayLayer: 0, layerCount: 1 }; let all = [VkOffset3D::default(), VkOffset3D { x: self.w as i32, y: self.h as i32, z: 1 }]; let there = [VkOffset3D::default(), VkOffset3D { x: to.w as i32, y: to.h as i32, z: 1 }];
        g.d.vkCmdBlitImage(g.cmd(), self.image, VK_IMAGE_LAYOUT_GENERAL, to.image, VK_IMAGE_LAYOUT_GENERAL, 1, &VkImageBlit { srcSubresource: part, srcOffsets: all, dstSubresource: part, dstOffsets: there }, VK_FILTER_LINEAR); g.wait();
    }
    /// A part of it into the whole of another picture. from: x, y, width, height
    pub fn cut(&self, from: [u32; 4], to: &Image) {
        let g = gpu(); let part = VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: 0, baseArrayLayer: 0, layerCount: 1 }; let at = |x: u32, y: u32, z| VkOffset3D { x: x as i32, y: y as i32, z }; let [x, y, w, h] = from;
        g.d.vkCmdBlitImage(g.cmd(), self.image, VK_IMAGE_LAYOUT_GENERAL, to.image, VK_IMAGE_LAYOUT_GENERAL, 1, &VkImageBlit { srcSubresource: part, srcOffsets: [at(x, y, 0), at(x + w, y + h, 1)], dstSubresource: part, dstOffsets: [at(0, 0, 0), at(to.w, to.h, 1)] }, VK_FILTER_LINEAR); g.wait();
    }
    /// Smaller versions made by halving
    pub fn shrink(&self) {
        let g = gpu(); let part = |l| VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: l, baseArrayLayer: 0, layerCount: 1 }; let end = |l: u32| VkOffset3D { x: (self.w >> l).max(1) as i32, y: (self.h >> l).max(1) as i32, z: 1 };
        for l in 1..self.levels { g.wait(); let b = VkImageBlit { srcSubresource: part(l - 1), srcOffsets: [VkOffset3D::default(), end(l - 1)], dstSubresource: part(l), dstOffsets: [VkOffset3D::default(), end(l)] }; g.d.vkCmdBlitImage(g.cmd(), self.image, VK_IMAGE_LAYOUT_GENERAL, self.image, VK_IMAGE_LAYOUT_GENERAL, 1, &b, VK_FILTER_LINEAR); } g.wait();
    }
    /// An RGBA picture with 8 bits a channel and all the smaller versions
    pub fn picture(w: usize, h: usize, px: &[u8], format: VkFormat, small: bool) -> Result<Image, String> { Image::sheet(w, h, px, format, if small { w.max(h).ilog2() + 1 } else { 1 }) }
    /// A picture of tiles that must not run into each other when it gets small: with so many versions, each half the one before
    pub fn sheet(w: usize, h: usize, px: &[u8], format: VkFormat, levels: u32) -> Result<Image, String> {
        assert_eq!(px.len(), w * h * 4); let i = Image::still(w as u32, h as u32, 1, levels.min(w.max(h).ilog2() + 1), format)?; i.send(px, &[0], [0, 0, w as u32, h as u32, 1]); i.shrink(); Ok(i)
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
    pub fn rows(&self, level: u32, y: u32, h: u32, data: &[u8]) {
        let g = gpu(); let (b, o, _) = g.put(data); let (w, all) = ((self.w >> level).max(1), (self.h >> level).max(1));
        let r = VkBufferImageCopy { bufferOffset: o, imageSubresource: VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: level, baseArrayLayer: 0, layerCount: 1 }, imageOffset: VkOffset3D { x: 0, y: y as i32, z: 0 }, imageExtent: VkExtent3D { width: w, height: h.min(all - y), depth: 1 }, ..Default::default() };
        g.d.vkCmdCopyBufferToImage(g.cmd(), b, self.image, VK_IMAGE_LAYOUT_GENERAL, 1, &r);
    }
    /// Pixels read back, for pictures with 8 bits a channel. Slow
    pub fn read(&self) -> Result<Vec<u8>, String> {
        let g = gpu(); let each = match self.format { HALF | VK_FORMAT_R16G16B16A16_SNORM => 8, _ => 4 }; let b = Buffer::back((self.w * self.h * each) as u64)?; g.wait(); let r = VkBufferImageCopy { imageSubresource: VkImageSubresourceLayers { aspectMask: if self.format == DEPTH { VK_IMAGE_ASPECT_DEPTH_BIT } else { VK_IMAGE_ASPECT_COLOR_BIT } as u32, mipLevel: 0, baseArrayLayer: 0, layerCount: 1 }, imageExtent: VkExtent3D { width: self.w, height: self.h, depth: 1 }, ..Default::default() };
        g.d.vkCmdCopyImageToBuffer(g.cmd(), self.image, VK_IMAGE_LAYOUT_GENERAL, b.buf, 1, &r); g.wait(); crate::log::spent(crate::log::Spent::Card, || g.flush())?; Ok(crate::log::spent(crate::log::Spent::Copy, || b.read().to_vec()))
    }
}
impl Drop for Image { fn drop(&mut self) { let mut l = gpu().lock(); let n = l.now(); if l.late.as_ref().is_some_and(|f| f.image == self.image) { l.late = None; crate::log::note("the picture that waited for its turn went with the old ones"); } // new settings replace the pictures: showing this one afterwards crashed in the driver
    let t = Trash::Image(self.image, std::mem::take(&mut self.views), self.place, self.tex, std::mem::take(&mut self.store)); l.frames[n].trash.push(t); } }

// ---- ray tracing
/// Triangles of one material: addresses of the points (three f32 first) and of the numbers of the points. solid: without holes
#[derive(Clone, Copy)] pub struct Shape { pub points: u64, pub stride: u64, pub last: u32, pub index: u64, pub count: u32, pub solid: bool }
/// Something rays can hit. at: address
pub struct Accel { pub at: u64, handle: VkAccelerationStructureKHR, _buf: Buffer }
impl Drop for Accel { fn drop(&mut self) { let mut l = gpu().lock(); let n = l.now(); l.frames[n].trash.push(Trash::Accel(self.handle)); } }
/// Where a thing stands (rows of a 3x4 matrix), its number for the shaders, which rays see it
#[derive(Clone, Copy)] pub struct Stand { pub m: [f32; 12], pub id: u32, pub mask: u8, pub at: u64 }

impl Accel {
    /// quick: made fast instead of being fast for the rays, for what changes while driving
    pub fn shapes(s: &[Shape], quick: bool) -> Result<Accel, String> { Ok(Accel::many(&[s.to_vec()], quick)?.remove(0)) }
    /// Several at once: the card builds them side by side, which takes a fraction of the time
    pub fn many(all: &[Vec<Shape>], quick: bool) -> Result<Vec<Accel>, String> {
        let geo: Vec<Vec<_>> = all.iter().map(|s| s.iter().map(|s| VkAccelerationStructureGeometryKHR { geometryType: VK_GEOMETRY_TYPE_TRIANGLES_KHR, flags: if s.solid { VK_GEOMETRY_OPAQUE_BIT_KHR } else { VK_GEOMETRY_NO_DUPLICATE_ANY_HIT_INVOCATION_BIT_KHR } as u32,
            geometry: VkAccelerationStructureGeometryDataKHR { triangles: VkAccelerationStructureGeometryTrianglesDataKHR { vertexFormat: VK_FORMAT_R32G32B32_SFLOAT, vertexData: VkDeviceOrHostAddressConstKHR { deviceAddress: s.points }, vertexStride: s.stride, maxVertex: s.last, indexType: if s.index > 0 { VK_INDEX_TYPE_UINT32 } else { VK_INDEX_TYPE_NONE_KHR }, indexData: VkDeviceOrHostAddressConstKHR { deviceAddress: s.index }, ..Default::default() } }, ..Default::default() }).collect()).collect();
        let count: Vec<Vec<u32>> = all.iter().map(|s| s.iter().map(|s| s.count / 3).collect()).collect(); Accel::build(VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR, &geo, &count, quick)
    }
    /// Everything that is in the world now. Built again for each frame
    pub fn world(all: &[Stand]) -> Result<Accel, String> {
        let list: Vec<_> = all.iter().map(|s| { let mut t = VkTransformMatrixKHR::default(); for r in 0..3 { t.matrix[r].copy_from_slice(&s.m[r * 4..r * 4 + 4]); } VkAccelerationStructureInstanceKHR { transform: t, instanceCustomIndex_mask: s.id | (s.mask as u32) << 24, instanceShaderBindingTableRecordOffset_flags: (VK_GEOMETRY_INSTANCE_TRIANGLE_FACING_CULL_DISABLE_BIT_KHR as u32) << 24, accelerationStructureReference: s.at } }).collect();
        let (_, _, at) = gpu().put(bytes(&list)); let geo = VkAccelerationStructureGeometryKHR { geometryType: VK_GEOMETRY_TYPE_INSTANCES_KHR, geometry: VkAccelerationStructureGeometryDataKHR { instances: VkAccelerationStructureGeometryInstancesDataKHR { data: VkDeviceOrHostAddressConstKHR { deviceAddress: at }, ..Default::default() } }, ..Default::default() };
        Ok(Accel::build(VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR, &[vec![geo]], &[vec![list.len() as u32]], false)?.remove(0))
    }
    /// Most structures that `measure` takes at once
    pub const PRESS: usize = 64;
    /// Asks the card how small these could be; they have to be made with quick: false and not pressed yet. who: 0 while driving, 1 while loading, so that the two do not mix
    pub fn measure(all: &[&Accel], who: usize) {
        let g = gpu(); let pool = g.press[who]; let h: Vec<_> = all.iter().map(|a| a.handle).collect(); if h.is_empty() { return; } assert!(h.len() <= Accel::PRESS); ASKED[who].store(TURNS.load(Relaxed), Relaxed); g.wait(); g.d.vkCmdResetQueryPool(g.cmd(), pool, 0, h.len() as u32);
        g.d.vkCmdWriteAccelerationStructuresPropertiesKHR(g.cmd(), h.len() as u32, h.as_ptr(), VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR, pool, 0);
    }
    /// The answers, when the frame with the question is done; None: not yet. The card empties the list only when it comes to the question: until then the driver hands out the numbers of the last one, a structure gets too little room and the card stops. So the turns are counted here and not by the caller, who cannot know them: one picture may draw the city twice (split screen, headset) or not at all (menu). Both stopped the card on 2027-01-01
    pub fn sizes(n: usize, who: usize) -> Option<Vec<u64>> { if !answered(TURNS.load(Relaxed), ASKED[who].load(Relaxed)) { return None; } let g = gpu(); let mut v = vec![0u64; n]; (g.d.vkGetQueryPoolResults(g.dev, g.press[who], 0, n as u32, n * 8, v.as_mut_ptr().cast(), 8, VK_QUERY_RESULT_64_BIT as u32) == 0).then_some(v) }
    /// The same without the room that the build did not need: about half. A barrier has to follow before rays use it
    pub fn pressed(&self, size: u64) -> Result<Accel, String> {
        let g = gpu(); let buf = Buffer::new(size)?; let c = VkAccelerationStructureCreateInfoKHR { buffer: buf.buf, size, type_: VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR, ..Default::default() }; let mut h = 0; ok(g.d.vkCreateAccelerationStructureKHR(g.dev, &c, null(), &mut h), "a structure for rays")?;
        g.d.vkCmdCopyAccelerationStructureKHR(g.cmd(), &VkCopyAccelerationStructureInfoKHR { src: self.handle, dst: h, mode: VK_COPY_ACCELERATION_STRUCTURE_MODE_COMPACT_KHR, ..Default::default() });
        let a = VkAccelerationStructureDeviceAddressInfoKHR { accelerationStructure: h, ..Default::default() }; Ok(Accel { at: g.d.vkGetAccelerationStructureDeviceAddressKHR(g.dev, &a), handle: h, _buf: buf })
    }
    /// For loading: presses them all and waits for the card
    pub fn press(all: &mut [&mut Accel]) -> Result<(), String> {
        for part in all.chunks_mut(Accel::PRESS) { Accel::measure(&part.iter().map(|a| &**a).collect::<Vec<_>>(), 1); gpu().flush()?; let Some(s) = Accel::sizes(part.len(), 1) else { continue }; for (a, s) in part.iter_mut().zip(s) { **a = a.pressed(s)?; } gpu().wait(); } Ok(())
    }
    fn build(kind: i32, geo: &[Vec<VkAccelerationStructureGeometryKHR>], count: &[Vec<u32>], quick: bool) -> Result<Vec<Accel>, String> {
        let g = gpu(); let (mut out, mut infos, mut ranges) = (vec![], vec![], vec![]);
        let go = |infos: &mut Vec<VkAccelerationStructureBuildGeometryInfoKHR>, ranges: &mut Vec<Vec<VkAccelerationStructureBuildRangeInfoKHR>>| { if infos.is_empty() { return; } let p: Vec<_> = ranges.iter().map(|r| r.as_ptr()).collect(); g.d.vkCmdBuildAccelerationStructuresKHR(g.cmd(), infos.len() as u32, infos.as_ptr(), p.as_ptr()); infos.clear(); ranges.clear(); };
        for (geo, count) in geo.iter().zip(count) {
            let mut info = VkAccelerationStructureBuildGeometryInfoKHR { type_: kind, flags: if quick { VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT_KHR } else if kind == VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR { VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR | VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT_KHR } else { VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR } as u32, geometryCount: geo.len() as u32, pGeometries: geo.as_ptr(), ..Default::default() }; let mut size = VkAccelerationStructureBuildSizesInfoKHR::default();
            g.d.vkGetAccelerationStructureBuildSizesKHR(g.dev, VK_ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR, &info, count.as_ptr(), &mut size); let buf = Buffer::new(size.accelerationStructureSize)?;
            let c = VkAccelerationStructureCreateInfoKHR { buffer: buf.buf, size: size.accelerationStructureSize, type_: kind, ..Default::default() }; let mut h = 0; ok(g.d.vkCreateAccelerationStructureKHR(g.dev, &c, null(), &mut h), "a structure for rays")?; info.dstAccelerationStructure = h;
            // room to work in, shared: builds take pieces of it one after another and wait when it is full
            let need = size.buildScratchSize + 256; let mut l = g.lock(); if l.scratch.as_ref().is_none_or(|s| s.size < need) { let old = l.scratch.take(); drop(l); go(&mut infos, &mut ranges); drop(old); let new = Buffer::new(need.max(32 << 20))?; l = g.lock(); l.scratch = Some(new); l.scratch_used = 0; }
            let turn = l.scratch_used + need > l.scratch.as_ref().unwrap().size; if turn { l.scratch_used = 0; } info.scratchData.deviceAddress = (l.scratch.as_ref().unwrap().at + l.scratch_used).next_multiple_of(256); l.scratch_used += need; drop(l); if turn || kind == VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR { go(&mut infos, &mut ranges); g.wait(); }
            ranges.push(count.iter().map(|&n| VkAccelerationStructureBuildRangeInfoKHR { primitiveCount: n, ..Default::default() }).collect()); infos.push(info);
            let a = VkAccelerationStructureDeviceAddressInfoKHR { accelerationStructure: h, ..Default::default() }; out.push(Accel { at: g.d.vkGetAccelerationStructureDeviceAddressKHR(g.dev, &a), handle: h, _buf: buf });
        }
        go(&mut infos, &mut ranges); Ok(out)
    }
}

// ---- shared with another program (nr.rs)
/// A picture made by another program with Direct3D 12. handle: closed here in every case
pub struct Shared { image: VkImage, memory: VkDeviceMemory, w: u32, h: u32 }
impl Shared {
    pub fn new(handle: usize, w: u32, h: u32, format: VkFormat) -> Result<Shared, String> {
        let (g, h_) = (gpu(), handle as *mut c_void); let kind = VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT; let mut s = Shared { image: 0, memory: 0, w, h };
        let from = VkExternalMemoryImageCreateInfo { handleTypes: kind as u32, ..Default::default() }; let i = VkImageCreateInfo { pNext: (&raw const from).cast(), imageType: VK_IMAGE_TYPE_2D, format, extent: VkExtent3D { width: w, height: h, depth: 1 }, mipLevels: 1, arrayLayers: 1, samples: 1, usage: (VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_SAMPLED_BIT) as u32, ..Default::default() };
        let r = (|| { ok(g.d.vkCreateImage(g.dev, &i, null(), &mut s.image), "a shared picture")?; let mut need = VkMemoryRequirements::default(); g.d.vkGetImageMemoryRequirements(g.dev, s.image, &mut need); let mut p = VkMemoryWin32HandlePropertiesKHR::default(); ok(g.d.vkGetMemoryWin32HandlePropertiesKHR(g.dev, kind, h_, &mut p), "a shared picture")?;
            let bits = need.memoryTypeBits & p.memoryTypeBits; let fits = |f: i32| (0..g.types.memoryTypeCount).find(|&t| bits >> t & 1 == 1 && g.types.memoryTypes[t as usize].propertyFlags & f as u32 == f as u32); let t = fits(VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT).or(fits(0)).ok_or("no memory for a shared picture")?;
            let own = VkMemoryDedicatedAllocateInfo { image: s.image, ..Default::default() }; let import = VkImportMemoryWin32HandleInfoKHR { pNext: (&raw const own).cast(), handleType: kind, handle: h_, ..Default::default() }; let a = VkMemoryAllocateInfo { pNext: (&raw const import).cast(), allocationSize: need.size, memoryTypeIndex: t, ..Default::default() };
            ok(g.d.vkAllocateMemory(g.dev, &a, null(), &mut s.memory), "a shared picture")?; ok(g.d.vkBindImageMemory(g.dev, s.image, s.memory, 0), "a shared picture") })();
        crate::system::close(h_); r.map(|_| s)
    }
    /// Between the engine and the other program. take: it becomes ours
    fn change(&self, from: VkImageLayout, to: VkImageLayout, take: bool) {
        let g = gpu(); let (a, b) = if take { (VK_QUEUE_FAMILY_EXTERNAL, g.family) } else { (g.family, VK_QUEUE_FAMILY_EXTERNAL) }; let part = VkImageSubresourceRange { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, baseMipLevel: 0, levelCount: 1, baseArrayLayer: 0, layerCount: 1 };
        let b = VkImageMemoryBarrier2 { srcStageMask: ALL, srcAccessMask: if take { 0 } else { VK_ACCESS_2_MEMORY_WRITE_BIT }, dstStageMask: ALL, dstAccessMask: if take { VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT } else { 0 }, oldLayout: from, newLayout: to, image: self.image, srcQueueFamilyIndex: a, dstQueueFamilyIndex: b, subresourceRange: part, ..Default::default() };
        g.d.vkCmdPipelineBarrier2(g.cmd(), &VkDependencyInfo { imageMemoryBarrierCount: 1, pImageMemoryBarriers: &b, ..Default::default() });
    }
    fn blit(&self, i: &Image, into: bool) {
        let g = gpu(); let part = VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: 0, baseArrayLayer: 0, layerCount: 1 }; let all = |w: u32, h: u32| [VkOffset3D::default(), VkOffset3D { x: w as i32, y: h as i32, z: 1 }]; let (here, there) = (all(self.w, self.h), all(i.w, i.h)); let way = |a, b| VkImageBlit { srcSubresource: part, srcOffsets: a, dstSubresource: part, dstOffsets: b }; g.wait();
        if into { g.d.vkCmdBlitImage(g.cmd(), i.image, VK_IMAGE_LAYOUT_GENERAL, self.image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &way(there, here), if (i.w, i.h) == (self.w, self.h) { VK_FILTER_NEAREST } else { VK_FILTER_LINEAR }); } else { g.d.vkCmdBlitImage(g.cmd(), self.image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, i.image, VK_IMAGE_LAYOUT_GENERAL, 1, &way(here, there), VK_FILTER_NEAREST); }
        g.wait();
    }
    pub fn fill(&self, from: &Image) { self.change(VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, true); self.blit(from, true); self.change(VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_GENERAL, false); }
    pub fn read(&self, to: &Image) { self.change(VK_IMAGE_LAYOUT_GENERAL, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, true); self.blit(to, false); self.change(VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, VK_IMAGE_LAYOUT_GENERAL, false); }
}
impl Drop for Shared { fn drop(&mut self) { let g = gpu(); g.idle(); g.d.vkDestroyImage(g.dev, self.image, null()); g.d.vkFreeMemory(g.dev, self.memory, null()); } }
/// A fence of Direct3D 12: it counts up, each side waits for a number of the other
pub struct Gate(VkSemaphore);
impl Gate {
    pub fn new(handle: usize) -> Result<Gate, String> {
        let g = gpu(); let t = VkSemaphoreTypeCreateInfo { semaphoreType: VK_SEMAPHORE_TYPE_TIMELINE, ..Default::default() }; let i = VkSemaphoreCreateInfo { pNext: (&raw const t).cast(), ..Default::default() }; let mut s = Gate(0); let h = handle as *mut c_void;
        let r = ok(g.d.vkCreateSemaphore(g.dev, &i, null(), &mut s.0), "a shared fence").and_then(|_| ok(g.d.vkImportSemaphoreWin32HandleKHR(g.dev, &VkImportSemaphoreWin32HandleInfoKHR { semaphore: s.0, handleType: VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_D3D12_FENCE_BIT, handle: h, ..Default::default() }), "a shared fence")); crate::system::close(h); r.map(|_| s)
    }
}
impl Drop for Gate { fn drop(&mut self) { let g = gpu(); g.idle(); g.d.vkDestroySemaphore(g.dev, self.0, null()); } }

// ---- the window
const PHONE: bool = cfg!(target_os = "android");
#[derive(Clone, Copy, PartialEq)] pub enum Sync { Screen, Newest, Now } // wait for the screen, show the newest picture, do not wait
/// Fullscreen: the driver may give the whole screen to the window, past the one who draws the desktop. Otherwise it may not
pub static ALONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false); fn alone() -> bool { ALONE.load(Relaxed) }
#[cfg(windows)] #[path = "present_pair.rs"] mod present_pair;
pub struct Surface { s: VkSurfaceKHR, chain: VkSwapchainKHR, images: Vec<VkImage>, done: Vec<VkSemaphore>, size: (u32, u32), /* how large the window is, for systems where only the window knows */ room: (u32, u32), sync: (Sync, bool, u32), made: Option<(Sync, bool, bool)>, /* does the picture decide how large the window is */ free: bool, wide: bool, light: Option<(Pipe, Image)> }
impl Surface {
    /// scale: how many pixels of the screen are one of the desktop, only for a Mac
    pub fn new(display: RawDisplayHandle, window: RawWindowHandle, scale: f64) -> Result<Surface, String> {
        let g = gpu(); let mut s = 0; use {RawDisplayHandle as D, RawWindowHandle as W}; let _ = scale; ok(match (display, window) {
            (_, W::Win32(w)) => g.i.vkCreateWin32SurfaceKHR(g.vk, &VkWin32SurfaceCreateInfoKHR { hinstance: w.hinstance.map_or(null_mut(), |h| h.get() as *mut c_void), hwnd: w.hwnd.get() as *mut c_void, ..Default::default() }, null(), &mut s),
            (D::Wayland(d), W::Wayland(w)) => g.i.vkCreateWaylandSurfaceKHR(g.vk, &VkWaylandSurfaceCreateInfoKHR { display: d.display.as_ptr(), surface: w.surface.as_ptr(), ..Default::default() }, null(), &mut s),
            (D::Xlib(d), W::Xlib(w)) => g.i.vkCreateXlibSurfaceKHR(g.vk, &VkXlibSurfaceCreateInfoKHR { dpy: d.display.map_or(null_mut(), |d| d.as_ptr()), window: w.window, ..Default::default() }, null(), &mut s),
            (D::Xcb(d), W::Xcb(w)) => g.i.vkCreateXcbSurfaceKHR(g.vk, &VkXcbSurfaceCreateInfoKHR { connection: d.connection.map_or(null_mut(), |d| d.as_ptr()), window: w.window.get(), ..Default::default() }, null(), &mut s),
            (_, W::AndroidNdk(w)) => g.i.vkCreateAndroidSurfaceKHR(g.vk, &VkAndroidSurfaceCreateInfoKHR { window: w.a_native_window.as_ptr(), ..Default::default() }, null(), &mut s),
            #[cfg(target_os = "macos")] (_, W::AppKit(w)) => g.i.vkCreateMetalSurfaceEXT(g.vk, &VkMetalSurfaceCreateInfoEXT { pLayer: crate::system::metal(w.ns_view.as_ptr(), scale), ..Default::default() }, null(), &mut s),
            _ => return Err("Vulkan cannot draw into such a window".into()) }, "the window")?; let mut yes = 0; g.i.vkGetPhysicalDeviceSurfaceSupportKHR(g.phys, g.family, s, &mut yes); if yes == 0 { return Err("The graphics card cannot draw in this window".into()); }
        Ok(Surface { s, chain: 0, images: vec![], done: vec![], size: (0, 0), room: (0, 0), sync: (Sync::Screen, false, 0), made: None, free: false, wide: false, light: None })
    }
    pub fn sized(mut self, room: (u32, u32)) -> Surface { self.room = room; self }
    fn make(&mut self) -> Result<bool, String> {
        #[cfg(target_os = "android")] crate::system::phone::prefer_sixty(self.sync.0 == Sync::Screen && !self.sync.1);
        let g = gpu(); let mut c = VkSurfaceCapabilitiesKHR::default(); ok(g.i.vkGetPhysicalDeviceSurfaceCapabilitiesKHR(g.phys, self.s, &mut c), "the window")?; let mut e = c.currentExtent; if e.width == u32::MAX { let (a, b) = (c.minImageExtent, c.maxImageExtent); self.free = true; e = VkExtent2D { width: self.room.0.clamp(a.width, b.width), height: self.room.1.clamp(a.height, b.height) }; } /* Wayland: the picture decides how large the window is */ if PHONE { self.free = true; } /* nobody says when the size is another one, so it is compared */ if self.room.0 == 0 || e.width == 0 || e.height == 0 { return Ok(false); }
        let mut n = 0; g.i.vkGetPhysicalDeviceSurfacePresentModesKHR(g.phys, self.s, &mut n, null_mut()); let mut modes = vec![0; n as usize]; g.i.vkGetPhysicalDeviceSurfacePresentModesKHR(g.phys, self.s, &mut n, modes.as_mut_ptr());
        let want = match self.sync.0 { Sync::Screen => VK_PRESENT_MODE_FIFO_KHR, Sync::Newest => VK_PRESENT_MODE_MAILBOX_KHR, Sync::Now => VK_PRESENT_MODE_IMMEDIATE_KHR }; let mode = if modes.contains(&want) { want } else { VK_PRESENT_MODE_FIFO_KHR };
        let mut n = 0; g.i.vkGetPhysicalDeviceSurfaceFormatsKHR(g.phys, self.s, &mut n, null_mut()); let mut f = vec![VkSurfaceFormatKHR::default(); n as usize]; g.i.vkGetPhysicalDeviceSurfaceFormatsKHR(g.phys, self.s, &mut n, f.as_mut_ptr()); let light = f.iter().find(|f| self.sync.2 > 0 && f.format == HALF && f.colorSpace == VK_COLOR_SPACE_EXTENDED_SRGB_LINEAR_EXT).copied(); self.wide = light.is_some(); if self.wide { crate::log!("the window shows HDR"); } let f = light.or(f.iter().find(|f| [VK_FORMAT_B8G8R8A8_UNORM, VK_FORMAT_R8G8B8A8_UNORM].contains(&f.format) && f.colorSpace == VK_COLOR_SPACE_SRGB_NONLINEAR_KHR).or(f.first()).copied()).ok_or("The window has no picture format")?;
        let most = if c.maxImageCount == 0 { 8 } else { c.maxImageCount }; let old = self.chain; let only = alone(); let whole = VkSurfaceFullScreenExclusiveInfoEXT { fullScreenExclusive: if only { VK_FULL_SCREEN_EXCLUSIVE_ALLOWED_EXT } else { VK_FULL_SCREEN_EXCLUSIVE_DISALLOWED_EXT }, ..Default::default() }; let i = VkSwapchainCreateInfoKHR { pNext: if g.whole { (&raw const whole).cast() } else { null() }, surface: self.s, minImageCount: ((c.minImageCount + 1).max(3) + self.sync.1 as u32).min(most), imageFormat: f.format, imageColorSpace: f.colorSpace, imageExtent: e, imageArrayLayers: 1, imageUsage: VK_IMAGE_USAGE_TRANSFER_DST_BIT as u32, preTransform: if PHONE && c.supportedTransforms & VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR as u32 != 0 { VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR } else { c.currentTransform }, /* a phone that is held across turns the picture itself */ compositeAlpha: if c.supportedCompositeAlpha & VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR as u32 != 0 { VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR } else { 1 << c.supportedCompositeAlpha.trailing_zeros() }, presentMode: mode, clipped: 1, oldSwapchain: old, ..Default::default() };
        g.idle(); let mut h = 0; ok(g.d.vkCreateSwapchainKHR(g.dev, &i, null(), &mut h), "the window")?; if old != 0 { g.d.vkDestroySwapchainKHR(g.dev, old, null()); } self.chain = h; self.size = (e.width, e.height); self.made = Some((self.sync.0, self.sync.1, only)); crate::log::note(&format!("the window: {}x{}, way of showing {mode}, twice {}, HDR {}, the screen alone {}", e.width, e.height, self.sync.1, self.wide, only && g.whole));
        let mut n = 0; g.d.vkGetSwapchainImagesKHR(g.dev, h, &mut n, null_mut()); self.images = vec![0; n as usize]; g.d.vkGetSwapchainImagesKHR(g.dev, h, &mut n, self.images.as_mut_ptr()); while self.done.len() < n as usize { self.done.push(g.semaphore()); } Ok(true)
    }
    fn next(&mut self, ready: VkSemaphore) -> Result<Option<u32>, String> {
        for _ in 0..3 { if (self.chain == 0 || self.made != Some((self.sync.0, self.sync.1, alone())) || self.free && self.size != self.room) && !self.make()? { return Ok(None); } let mut n = 0; let g = gpu(); let fence = if LINE.get() == 1 { g.free } else { 0 }; match g.d.vkAcquireNextImageKHR(g.dev, self.chain, !0, ready, fence, &mut n) { VK_ERROR_OUT_OF_DATE_KHR => self.made = None, VK_ERROR_SURFACE_LOST_KHR if PHONE => return Ok(None), r => { ok(r, "the window")?;
            // the one queue does everything in its order: work that waits for the screen would hold up all that the loading sends behind it, 40 ms each time. So the thread waits, not the card
            if fence != 0 { ok(g.d.vkWaitForFences(g.dev, 1, &fence, 1, !0), "waiting for the window")?; ok(g.d.vkResetFences(g.dev, 1, &fence), "waiting for the window")?; } return Ok(Some(n)); } } } Ok(None)
    }
    fn copy(&mut self, n: u32, mut from: Flat) -> Result<(), String> {
        let g = gpu(); if self.wide {
            if self.light.as_ref().is_none_or(|l| (l.1.w, l.1.h) != (from.w, from.h)) { self.light = Some((g.compute(crate::spv!("hdr.comp"), &[])?, Image::target(from.w, from.h, 1, HALF)?)); } let Some((pipe, to)) = &self.light else { return Ok(()) };
            #[repr(C)] #[derive(Clone, Copy)] struct Light { src: u32, to: u32, paper: f32, most: f32 } g.wait(); g.run(pipe, &Light { src: from.tex, to: to.store[0], paper: self.sync.2 as f32, most: 900. }, to.w, to.h); from = Flat { image: to.image, ..from };
        } let to = self.images[n as usize]; g.wait(); g.change(to, 0, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL); let part = VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: 0, baseArrayLayer: 0, layerCount: 1 }; let end = |w, h| VkOffset3D { x: w as i32, y: h as i32, z: 1 };
        let b = VkImageBlit { srcSubresource: part, srcOffsets: [VkOffset3D::default(), end(from.w, from.h)], dstSubresource: part, dstOffsets: [VkOffset3D::default(), end(self.size.0, self.size.1)] }; g.d.vkCmdBlitImage(g.cmd(), from.image, VK_IMAGE_LAYOUT_GENERAL, to, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &b, VK_FILTER_LINEAR); g.change(to, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR); Ok(())
    }
    fn present(&mut self, n: u32) -> Result<(), String> { let g = gpu(); let p = VkPresentInfoKHR { waitSemaphoreCount: 1, pWaitSemaphores: &self.done[n as usize], swapchainCount: 1, pSwapchains: &self.chain, pImageIndices: &n, ..Default::default() }; let r = { let _l = g.lane(); g.d.vkQueuePresentKHR(g.queue, &p) }; match r { VK_SUBOPTIMAL_KHR | VK_ERROR_SURFACE_LOST_KHR if PHONE => Ok(()), /* it says so because of the turning, always; a window that is gone comes back in win.rs */ VK_ERROR_OUT_OF_DATE_KHR | VK_SUBOPTIMAL_KHR => { self.made = None; Ok(()) } r => ok(r, "the window") } }
}
#[cfg(test)] mod tests {
    use super::*;
    /// Where there is a card: it starts, takes the shaders of the rays, draws nothing for a few frames, and the note about a card that stopped can be written
    #[test] fn a_card_that_is_there() {
        if let Err(e) = start(None) { println!("no card here: {e}"); return; } let g = gpu(); println!("{}, says why it stops: {}", g.about, ASK.get().is_some());
        crate::cull::check_on_card();
        if g.ray { for code in [spv!("bounce.comp"), spv!("light.comp.trace"), spv!("shade.comp")] { g.compute(code, &[0]).unwrap(); } }
        for _ in 0..4 { for m in ["one", "two", "three"] { g.mark(m); g.wait(); } g.end(None).unwrap(); } assert!(g.times().iter().all(|t| (0. ..1e5).contains(&t.1)), "{:?}", g.times()); if g.clock > 0 { assert_eq!(g.times().len(), 2); }
        two_threads_draw(); if g.ray { sizes_come_late(); }
        // the detailed log knows each shader by its name
        let p = g.compute(spv!("calm.comp"), &[0, 0, 0]).unwrap(); crate::safe::DETAIL.store(true, Relaxed); for _ in 0..4 { g.mark("one"); g.bind(&p); g.dispatch(0, 0, 0); g.mark("two"); g.end(None).unwrap(); } crate::safe::DETAIL.store(false, Relaxed); if g.clock > 0 { assert_eq!(g.times().iter().map(|t| t.0).collect::<Vec<_>>(), ["calm.comp", "two"]); }
        // hundreds of small shaders leave room for the names of the parts, and many of the same kind together get one mark
        crate::safe::DETAIL.store(true, Relaxed); for _ in 0..4 { g.mark("one"); g.bind(&p); for _ in 0..1000 { g.dispatch(0, 0, 0); } g.mark("shapes"); g.end(None).unwrap(); } if g.clock > 0 { assert_eq!(g.times().last().unwrap().0, "shapes"); }
        for _ in 0..4 { g.mark("one"); g.bind(&p); for _ in 0..1000 { g.part(0, 0, 0); } g.dispatch(0, 0, 0); g.mark("two"); g.end(None).unwrap(); } crate::safe::DETAIL.store(false, Relaxed); if g.clock > 0 { assert_eq!(g.times().iter().map(|t| t.0).collect::<Vec<_>>(), ["calm.comp", "two"]); }
        g.mark("sent"); g.d.vkEndCommandBuffer(g.cmd());
        assert!(g.completed(&g.lock(), 2, "wait").is_err()); // timeout
        assert_eq!(g.completed(&g.lock(), -1, "wait").unwrap_err(), "Vulkan: wait failed (-1)");
        assert!(!gone()); assert!(g.completed(&g.lock(), LOST, "wait").is_err() && gone()); GONE.store(false, Relaxed); assert!(ok(LOST, "the window").is_err() && gone()); GONE.store(false, Relaxed);
        assert!(TOLD.load(Relaxed)); assert_eq!(mistakes(), 0);
    }
    /// How small a structure could be is known two pictures after the question, or after `flush`, and never earlier, also when older answers lie in the list
    fn sizes_come_late() {
        let g = gpu(); let corners = Buffer::new(36).unwrap(); g.write(&corners, 0, bytes(&[[0f32, 0., 0.], [1., 0., 0.], [0., 1., 0.]])); g.wait(); let one = Accel::shapes(&[Shape { points: corners.at, stride: 12, last: 2, index: 0, count: 3, solid: true }], false).unwrap(); g.wait();
        for _ in 0..3 { Accel::measure(&[&one], 0); assert!(Accel::sizes(1, 0).is_none()); for _ in 1..FRAMES { g.end(None).unwrap(); assert!(Accel::sizes(1, 0).is_none()); } g.end(None).unwrap(); assert!(Accel::sizes(1, 0).unwrap()[0] > 0); }
        Accel::measure(&[&one], 1); assert!(Accel::sizes(1, 1).is_none()); g.flush().unwrap(); assert!(Accel::sizes(1, 1).unwrap()[0] > 0); assert!(!answered(0, u32::MAX) && answered(1, u32::MAX)); assert_eq!(mistakes(), 0);
    }
    /// A second thread draws while the first one sends and throws away: neither waits for the other, nothing is mixed up
    fn two_threads_draw() {
        let g = gpu(); let over = AtomicBool::new(false); let n = AtomicUsize::new(0);
        std::thread::scope(|s| {
            s.spawn(|| g.aside(|| { let out = Image::target(64, 64, 1, RGBA8)?; while !over.load(Relaxed) { g.pass(&[(&out, true)], None, || {}); let (b, o, _) = g.put(&[7; 64]); let to = Buffer::new(64)?; g.d.vkCmdCopyBuffer(g.cmd(), b, to.buf, 1, &VkBufferCopy { srcOffset: o, dstOffset: 0, size: 64 }); g.end(None)?; n.fetch_add(1, Relaxed); } Ok(()) }).unwrap());
            for i in 0..200u32 { let px: Vec<u8> = (0..64 * 64 * 4).map(|k| (k as u32 * 31 + i) as u8).collect(); let p = Image::picture(64, 64, &px, RGBA8, false).unwrap(); if i % 3 == 0 { g.flush().unwrap(); } if i % 20 == 0 { assert_eq!(p.read().unwrap(), px); } } while n.load(Relaxed) < 50 { std::thread::yield_now(); } over.store(true, Relaxed);
        }); assert_eq!(mistakes(), 0);
    }
    /// A file of shaders that is whole is taken, one that is cut short, changed, empty or from something else is not
    #[test] fn only_a_whole_file() {
        let b: Vec<u8> = (0..1000u32).flat_map(|i| (i * 7919).to_le_bytes()).collect(); let mut f = seal(&b).to_vec(); f.extend(&b); assert_eq!(unseal(&f), Some(&b[..]));
        for n in [0, 5, 16, 17, 999, f.len() - 1] { assert!(unseal(&f[..n]).is_none(), "{n}"); } for i in [0, 9, 16, 700, f.len() - 1] { let mut g = f.clone(); g[i] ^= 1; assert!(unseal(&g).is_none(), "{i}"); }
    }
}
pub fn cstring(s: &str) -> CString { CString::new(s).unwrap_or_default() }

#[cfg(test)] mod whose_tests {
    use super::*;
    #[test] fn a_wrong_address_gets_a_name() {
        let l = std::panic::Location::caller(); let mut k = Known::default(); k.live.insert(0x10000, (0x100, l)); k.live.insert(0x20000, (0x100, l)); k.gone.push_back((0x18000, 0x1000, l));
        assert!(near(&k, 0x10000, 4096)[0].starts_with("in the buffer")); let a = near(&k, 0x18000, 4096); assert!(a[0].starts_with("32512 bytes behind"), "{a:?}"); assert!(a.iter().any(|x| x.contains("before the buffer"))); assert!(a.last().unwrap().contains("GIVEN BACK")); assert!(!near(&k, 0x1a000, 4096).iter().any(|x| x.contains("GIVEN BACK")));
    }
}
