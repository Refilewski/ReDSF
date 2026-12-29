//! NVIDIA DLSS (Super Resolution): a neural network that smooths edges and makes a smaller picture larger, on GeForce cards. Runs in our Vulkan, through NVIDIA's NGX.
//! Two files of NVIDIA, neither in the repository (licence "NVIDIA RTX SDKs", see docs/SYSTEMS.md): nr/sdk/nvsdk_ngx_s.lib is needed to build it in (build.rs; without it this part is left out),
//! nvngx_dlss.dll next to the program or in its folder nr is the network itself. Both are on github.com/NVIDIA/DLSS. Structures and names are written after its headers (310.9).
//! Never tried on a GeForce: on a Radeon only that it refuses, and that the engine goes on without it (DSF_DLSS=1 asks also there).
use crate::{fsr::Eye, pack::Res};
/// The network's own file
pub const FILE: &str = if cfg!(windows) { "nvngx_dlss.dll" } else { "libnvidia-ngx-dlss.so.310.9.1" };
/// Is NVIDIA's part in this program at all
pub const BUILT: bool = cfg!(ngx);
/// NVIDIA's number among the makers of cards
pub const NVIDIA: u32 = 0x10DE;
/// How much smaller the drawn picture is, as DLSS counts it: from Ultra Performance to DLAA, which only smooths
fn level(scale: f64) -> i32 { if scale >= 0.99 { 5 } else if scale >= 0.62 { 2 } else if scale >= 0.54 { 1 } else if scale >= 0.42 { 0 } else { 3 } }

#[cfg(ngx)] pub use real::*;
#[cfg(ngx)] mod real {
    use super::*; use crate::{gpu::*, vk::*}; use std::{ffi::{c_char, c_void, CStr}, path::PathBuf, ptr::{null, null_mut}, sync::OnceLock};
    type P = *const c_void; type Params = *mut c_void;
    #[repr(C)] struct Paths { list: *const *const u16, n: u32 }
    #[repr(C)] struct Log { say: extern "C" fn(*const c_char, i32, i32), level: i32, only: bool }
    #[repr(C)] struct Info { paths: Paths, own: P, log: Log }
    #[repr(C)] struct Who { kind: i32, project: *const c_char, engine: i32, version: *const c_char }
    #[repr(C)] struct Ask { version: i32, feature: i32, who: Who, folder: *const u16, info: *const Info }
    #[repr(C)] pub(super) struct Picture { view: VkImageView, image: VkImage, range: VkImageSubresourceRange, format: VkFormat, w: u32, h: u32, kind: i32, write: bool }
    #[link(name = "nvsdk_ngx_s", kind = "static")] unsafe extern "C" {
        fn NVSDK_NGX_VULKAN_Init_with_ProjectID(project: *const c_char, engine: i32, version: *const c_char, folder: *const u16, vk: VkInstance, card: VkPhysicalDevice, dev: VkDevice, get: P, get_dev: P, info: *const Info, sdk: i32) -> u32;
        fn NVSDK_NGX_VULKAN_GetFeatureDeviceExtensionRequirements(vk: VkInstance, card: VkPhysicalDevice, ask: *const Ask, n: *mut u32, list: *mut *const VkExtensionProperties) -> u32;
        fn NVSDK_NGX_VULKAN_GetCapabilityParameters(p: *mut Params) -> u32;
        fn NVSDK_NGX_VULKAN_AllocateParameters(p: *mut Params) -> u32;
        fn NVSDK_NGX_VULKAN_DestroyParameters(p: Params) -> u32;
        fn NVSDK_NGX_VULKAN_CreateFeature1(dev: VkDevice, cmd: VkCommandBuffer, feature: i32, p: Params, it: *mut *mut c_void) -> u32;
        fn NVSDK_NGX_VULKAN_EvaluateFeature_C(cmd: VkCommandBuffer, it: *const c_void, p: Params, progress: P) -> u32;
        fn NVSDK_NGX_VULKAN_ReleaseFeature(it: *mut c_void) -> u32;
        fn NVSDK_NGX_Parameter_SetUI(p: Params, name: *const c_char, v: u32);
        fn NVSDK_NGX_Parameter_SetI(p: Params, name: *const c_char, v: i32);
        fn NVSDK_NGX_Parameter_SetF(p: Params, name: *const c_char, v: f32);
        fn NVSDK_NGX_Parameter_SetVoidPointer(p: Params, name: *const c_char, v: P);
        fn NVSDK_NGX_Parameter_GetI(p: Params, name: *const c_char, v: *mut i32) -> u32;
    }
    const SDK: i32 = 0x15; const SUPER: i32 = 1; const OWN: i32 = 0; /* an engine of its own */ const PROJECT: &CStr = c"7f1d6a52-3c1e-4b0e-9d63-5a0c2e8b41d7"; /* made up for ReDSF, NVIDIA asks for one */ const VERSION: &CStr = c"0.1";
    fn bad(r: u32) -> bool { r & 0xFFF0_0000 == 0xBAD0_0000 }
    extern "C" fn told(text: *const c_char, _: i32, _: i32) { if !text.is_null() { crate::log::note(&format!("NGX: {}", unsafe { CStr::from_ptr(text) }.to_string_lossy().trim())); } }
    fn wide(p: &std::path::Path) -> Vec<u16> { p.to_string_lossy().encode_utf16().chain([0]).collect() }
    /// The folder with the network, and one where NGX may write
    fn places() -> (PathBuf, PathBuf) { let to = std::env::temp_dir(); (crate::system::path(&[FILE]).and_then(|f| Some(f.parent()?.to_path_buf())).unwrap_or(to.clone()), to) }
    fn with<T>(f: impl FnOnce(*const u16, *const Info) -> T) -> T { let (from, to) = places(); let (from, to) = (wide(&from), wide(&to)); let list = [from.as_ptr()]; f(to.as_ptr(), &Info { paths: Paths { list: list.as_ptr(), n: 1 }, own: null(), log: Log { say: told, level: 1, only: true } }) }
    /// Is it worth asking: a GeForce, and the network's file
    fn likely(vendor: u32) -> bool { !crate::safe::on() && (tried() || vendor == NVIDIA && crate::system::path(&[FILE]).is_some()) }
    fn tried() -> bool { std::env::var_os("DSF_DLSS").is_some() }
    /// What the card has to be opened with
    pub fn wants(vk: VkInstance, card: VkPhysicalDevice, vendor: u32) -> Vec<std::ffi::CString> {
        if !likely(vendor) { return vec![]; } let (mut n, mut list) = (0, null()); let r = with(|to, info| unsafe { NVSDK_NGX_VULKAN_GetFeatureDeviceExtensionRequirements(vk, card, &Ask { version: SDK, feature: SUPER, who: Who { kind: 1, project: PROJECT.as_ptr(), engine: OWN, version: VERSION.as_ptr() }, folder: to, info }, &mut n, &mut list) });
        if bad(r) || list.is_null() { crate::log::note(&format!("DLSS: the driver does not say what it needs ({r:#x})")); return vec![]; }
        // SAFETY: NGX gives the address and the length of a list of its own. Addresses of buffers are a part of Vulkan 1.3 and switched on there, the old way must not be asked for beside it
        unsafe { std::slice::from_raw_parts(list, n as usize) }.iter().filter_map(|e| CStr::from_bytes_until_nul(unsafe { &*((&raw const e.extensionName).cast::<[u8; 256]>()) }).ok().map(|n| n.to_owned())).filter(|n| !n.to_bytes().ends_with(b"_buffer_device_address")).collect()
    }
    /// Started once, for the whole program
    fn begun() -> Result<(), &'static str> {
        static S: OnceLock<Result<(), String>> = OnceLock::new(); S.get_or_init(|| {
            let g = gpu(); if g.vendor != NVIDIA && !tried() { return Err("needs a GeForce RTX".into()); } if !likely(g.vendor) { return Err(format!("{FILE} is not here")); }
            // SAFETY: every address is valid during the calls; the functions of Vulkan are the ones the engine itself uses
            unsafe {
                let get: unsafe extern "system" fn(VkInstance, *const c_char) -> P = std::mem::transmute(crate::system::vulkan()); let r = with(|to, info| NVSDK_NGX_VULKAN_Init_with_ProjectID(PROJECT.as_ptr(), OWN, VERSION.as_ptr(), to, g.vk, g.phys, g.dev, get as P, get(g.vk, c"vkGetDeviceProcAddr".as_ptr()), info, SDK)); if bad(r) { return Err(format!("NGX does not start ({r:#x})")); }
                let (mut p, mut yes) = (null_mut(), 0); let r = NVSDK_NGX_VULKAN_GetCapabilityParameters(&mut p); if bad(r) || p.is_null() { return Err(format!("NGX says nothing about this card ({r:#x})")); } NVSDK_NGX_Parameter_GetI(p, c"SuperSampling.Available".as_ptr(), &mut yes); NVSDK_NGX_VULKAN_DestroyParameters(p); if yes == 0 { return Err("this card or its driver cannot do it".into()); }
            } Ok(())
        }).as_ref().map(|_| ()).map_err(|e| e.as_str())
    }
    /// Can it be chosen
    pub fn there() -> bool { static T: OnceLock<bool> = OnceLock::new(); *T.get_or_init(|| begun().inspect_err(|e| if gpu().vendor == NVIDIA || tried() { crate::log!("DLSS: {e}") }).is_ok()) }
    /// Pictures given to it: colour, depth, movement
    pub struct Dlss { it: *mut c_void, p: Params, given: [Image; 3], size: [u32; 2] }
    const FORMATS: [VkFormat; 3] = [HALF, VK_FORMAT_R32_SFLOAT, VK_FORMAT_R16G16_SFLOAT];
    pub(super) fn see(i: &Image, format: VkFormat, write: bool) -> Picture { Picture { view: i.view, image: i.image, range: VkImageSubresourceRange { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, baseMipLevel: 0, levelCount: 1, baseArrayLayer: 0, layerCount: 1 }, format, w: i.w, h: i.h, kind: 0, write } }
    impl Dlss {
        pub fn new(size: (u32, u32), full: (u32, u32)) -> Res<Dlss> {
            begun()?; if size.0 > full.0 { return Err("it makes no picture smaller".into()); } let t = |f| Image::target(size.0, size.1, 1, f); let mut q = Dlss { it: null_mut(), p: null_mut(), given: [t(FORMATS[0])?, t(FORMATS[1])?, t(FORMATS[2])?], size: [size.0, size.1] }; let g = gpu();
            // SAFETY: as above; the commands go into the list that is open now, afterwards our own descriptors are bound again
            unsafe {
                let r = NVSDK_NGX_VULKAN_AllocateParameters(&mut q.p); if bad(r) || q.p.is_null() { return Err(format!("no parameters ({r:#x})")); }
                for (n, v) in [(c"CreationNodeMask", 1), (c"VisibilityNodeMask", 1), (c"Width", size.0), (c"Height", size.1), (c"OutWidth", full.0), (c"OutHeight", full.1)] { NVSDK_NGX_Parameter_SetUI(q.p, n.as_ptr(), v); }
                for (n, v) in [(c"PerfQualityValue", level(size.0 as f64 / full.0.max(1) as f64)), (c"DLSS.Feature.Create.Flags", FLAGS), (c"DLSS.Enable.Output.Subrects", 0)] { NVSDK_NGX_Parameter_SetI(q.p, n.as_ptr(), v); }
                g.wait(); let r = NVSDK_NGX_VULKAN_CreateFeature1(g.dev, g.cmd(), SUPER, q.p, &mut q.it); g.own(g.cmd()); g.wait(); if bad(r) || q.it.is_null() { return Err(format!("the network does not start ({r:#x})")); }
            } Ok(q)
        }
        /// Where the pictures are written to
        pub fn given(&self) -> [u32; 3] { self.given.each_ref().map(|i| i.store[0]) }
        pub fn go(&mut self, e: &Eye, to: &Image) -> bool {
            let g = gpu(); let [a, b, c] = &self.given; let read = VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL; let all = [see(a, FORMATS[0], false), see(b, FORMATS[1], false), see(c, FORMATS[2], false), see(to, HALF, true)]; g.wait(); for i in &self.given { g.change(i.image, VK_IMAGE_LAYOUT_GENERAL, read); }
            // SAFETY: the descriptions of the pictures live until the end of the call, the pictures themselves longer than the frame
            let r = unsafe {
                for (n, v) in [c"Color", c"Depth", c"MotionVectors", c"Output"].iter().zip(&all) { NVSDK_NGX_Parameter_SetVoidPointer(self.p, n.as_ptr(), (&raw const *v).cast()); } for (n, v) in [(c"DLSS.Render.Subrect.Dimensions.Width", self.size[0]), (c"DLSS.Render.Subrect.Dimensions.Height", self.size[1])] { NVSDK_NGX_Parameter_SetUI(self.p, n.as_ptr(), v); }
                for (n, v) in [(c"Jitter.Offset.X", e.jitter[0]), (c"Jitter.Offset.Y", e.jitter[1]), (c"MV.Scale.X", self.size[0] as f32), (c"MV.Scale.Y", self.size[1] as f32), (c"DLSS.Pre.Exposure", 1.), (c"DLSS.Exposure.Scale", 1.), (c"FrameTimeDeltaInMsec", e.ms)] { NVSDK_NGX_Parameter_SetF(self.p, n.as_ptr(), v); } NVSDK_NGX_Parameter_SetI(self.p, c"Reset".as_ptr(), e.fresh as i32);
                NVSDK_NGX_VULKAN_EvaluateFeature_C(g.cmd(), self.it, self.p, null())
            }; for i in &self.given { g.change(i.image, read, VK_IMAGE_LAYOUT_GENERAL); } g.own(g.cmd()); g.wait(); if bad(r) { crate::log!("DLSS: a frame did not work ({r:#x})"); } !bad(r)
        }
    }
    const FLAGS: i32 = 1 | 1 << 1 | 1 << 3 | 1 << 6; // light beyond white, movement as large as the drawn picture, 1 is near and 0 endlessly far, finds the exposure by itself
    impl Drop for Dlss { fn drop(&mut self) { unsafe { if !self.it.is_null() { let g = gpu(); g.d.vkQueueWaitIdle(g.queue); NVSDK_NGX_VULKAN_ReleaseFeature(self.it); } if !self.p.is_null() { NVSDK_NGX_VULKAN_DestroyParameters(self.p); } } } }
    /// Measured with the C++ compiler and NVIDIA's headers
    #[cfg(test)] #[test] fn as_large_as_in_c() { use std::mem::{offset_of, size_of}; assert_eq!([size_of::<Picture>(), offset_of!(Picture, format), offset_of!(Picture, kind), offset_of!(Picture, write), size_of::<Info>(), offset_of!(Info, own), offset_of!(Info, log), size_of::<Ask>(), offset_of!(Ask, who), offset_of!(Ask, folder)], SIZES); }
    #[cfg(test)] const SIZES: [usize; 10] = [56, 36, 48, 52, 40, 16, 24, 56, 8, 40];
}

/// Built without NVIDIA's library
#[cfg(not(ngx))] pub use none::*;
#[cfg(not(ngx))] mod none {
    use super::*; use crate::gpu::Image; pub enum Dlss {}
    impl Dlss { pub fn new(size: (u32, u32), full: (u32, u32)) -> Res<Dlss> { let _ = level(size.0 as f64 / full.0.max(1) as f64); Err("this ReDSF was built without it".into()) } pub fn go(&mut self, _: &Eye, _: &Image) -> bool { match *self {} } pub fn given(&self) -> [u32; 3] { match *self {} } }
    pub fn there() -> bool { false }
    pub fn wants(_: crate::vk::VkInstance, _: crate::vk::VkPhysicalDevice, _: u32) -> Vec<std::ffi::CString> { vec![] }
}

#[cfg(test)] #[test] fn levels() { assert_eq!([1., 0.77, 0.67, 0.59, 0.5, 0.33].map(level), [5, 2, 2, 1, 0, 3]); }
