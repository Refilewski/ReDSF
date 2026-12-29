//! NVIDIA NRD (Real-Time Denoisers), of it RELAX: takes the noise out of the light from rays, over time and between neighbours. Works on every card with rays, not only NVIDIA's.
//! The library is a file of its own, NRD.dll or libNRD.so (4.x, built from github.com/NVIDIA-RTX/NRD; licence "NVIDIA RTX SDKs", see docs/SYSTEMS.md). Without it `calm.comp` does the work.
//! It says which of its shaders to run with which pictures and numbers, gpu::Bound runs them. The structures are written after its public headers NRDDescs.h and NRDSettings.h; their sizes were measured with the C++ compiler.
use crate::{gpu::*, pack::Res, system, vk::*};
use std::{ffi::{c_char, c_void, CStr}, ptr::{null, null_mut}, sync::OnceLock};

type P = *const c_void;
#[repr(C)] struct Library { samplers: u32, textures: u32, constants: u32, stores: u32, kinds: *const u32, kinds_n: u32, version: [u8; 3], normals: u8, rough: u8 }
#[repr(C)] struct Denoiser { id: u32, kind: u32 }
#[repr(C)] struct Create { memory: [P; 4], denoisers: *const Denoiser, n: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct Texture { format: u32, smaller: u16 }
#[repr(C)] #[derive(Clone, Copy)] struct Resource { write: u32, kind: u32, at: u16 }
#[repr(C)] struct Code { at: *const u8, size: u64 }
#[repr(C)] struct Pipeline { dxbc: Code, dxil: Code, spirv: Code, ranges: P, ranges_n: u32, constants: bool, name: [c_char; 256] }
#[repr(C)] struct Instance { constants_set: u32, pictures_set: u32, constants_at: u32, samplers_at: u32, pictures_at: u32, constants_most: u32, samplers: P, samplers_n: u32, entry: *const c_char, pipelines: *const Pipeline, pipelines_n: u32, keeps: *const Texture, keeps_n: u32, works: *const Texture, works_n: u32, most: [u32; 5] }
#[repr(C)] struct Dispatch { name: *const c_char, id: u32, pictures: *const Resource, pictures_n: u32, constants: *const u8, constants_n: u32, same: bool, pipeline: u16, w: u16, h: u16 }
#[repr(C)] #[derive(Clone, Copy)] struct Common {
    projection: [f32; 16], projection_old: [f32; 16], view: [f32; 16], view_old: [f32; 16], world: [f32; 16], motion_scale: [f32; 3], motion_more: [f32; 3], jitter: [f32; 2], jitter_old: [f32; 2],
    size: [u16; 2], size_old: [u16; 2], part: [u16; 2], part_old: [u16; 2], depth_scale: f32, ms: f32, far: f32, apart: f32, apart_other: f32, own: f32, hair: f32, other: f32, hair_wide: f32, split: f32, print: [u16; 2], debug: f32, from: [u32; 2], to: [u32; 2],
    frame: u32, start: u8, in_world: bool, trust: bool, mix: bool, check: bool,
}
#[repr(C)] struct Relax {
    lag: [f32; 4], most: [u32; 2], fast: [u32; 2], fix: [u32; 3], fix_normal: f32, clamp: f32, before: [f32; 2], near: f32, spread_from: u32, bright: [f32; 2], lobe: f32, rough: f32, more: f32, slack: f32, rounds: u32, least: [f32; 2], depth: f32, trust: [f32; 3], relaxed: [f32; 3], checker: u8, distances: u8, kinds: [f32; 2], specks: bool, by_rough: bool,
}
const RELAX_DIFFUSE: u32 = 10; const IN_MOTION: u32 = 0; const IN_NORMAL: u32 = 1; const IN_DEPTH: u32 = 2; const IN_LIGHT: u32 = 6; const OUT_LIGHT: u32 = 18; const WORKS: u32 = 30; const KEEPS: u32 = 31;
/// Its formats in the order of nrd::Format
const FORMATS: [VkFormat; 44] = [VK_FORMAT_R8_UNORM, VK_FORMAT_R8_SNORM, VK_FORMAT_R8_UINT, VK_FORMAT_R8_SINT, VK_FORMAT_R8G8_UNORM, VK_FORMAT_R8G8_SNORM, VK_FORMAT_R8G8_UINT, VK_FORMAT_R8G8_SINT, VK_FORMAT_R8G8B8A8_UNORM, VK_FORMAT_R8G8B8A8_SNORM, VK_FORMAT_R8G8B8A8_UINT, VK_FORMAT_R8G8B8A8_SINT, VK_FORMAT_R8G8B8A8_SRGB,
    VK_FORMAT_R16_UNORM, VK_FORMAT_R16_SNORM, VK_FORMAT_R16_UINT, VK_FORMAT_R16_SINT, VK_FORMAT_R16_SFLOAT, VK_FORMAT_R16G16_UNORM, VK_FORMAT_R16G16_SNORM, VK_FORMAT_R16G16_UINT, VK_FORMAT_R16G16_SINT, VK_FORMAT_R16G16_SFLOAT, VK_FORMAT_R16G16B16A16_UNORM, VK_FORMAT_R16G16B16A16_SNORM, VK_FORMAT_R16G16B16A16_UINT, VK_FORMAT_R16G16B16A16_SINT, VK_FORMAT_R16G16B16A16_SFLOAT,
    VK_FORMAT_R32_UINT, VK_FORMAT_R32_SINT, VK_FORMAT_R32_SFLOAT, VK_FORMAT_R32G32_UINT, VK_FORMAT_R32G32_SINT, VK_FORMAT_R32G32_SFLOAT, VK_FORMAT_R32G32B32_UINT, VK_FORMAT_R32G32B32_SINT, VK_FORMAT_R32G32B32_SFLOAT, VK_FORMAT_R32G32B32A32_UINT, VK_FORMAT_R32G32B32A32_SINT, VK_FORMAT_R32G32B32A32_SFLOAT, VK_FORMAT_A2B10G10R10_UNORM_PACK32, VK_FORMAT_A2B10G10R10_UINT_PACK32, VK_FORMAT_B10G11R11_UFLOAT_PACK32, VK_FORMAT_E5B9G9R9_UFLOAT_PACK32];

struct Api { create: unsafe extern "system" fn(*const Create, *mut *mut c_void) -> u32, destroy: unsafe extern "system" fn(*mut c_void), about: unsafe extern "system" fn(P) -> *const Instance, common: unsafe extern "system" fn(*mut c_void, *const Common) -> u32, settings: unsafe extern "system" fn(*mut c_void, u32, P) -> u32, go: unsafe extern "system" fn(*mut c_void, *const u32, u32, *mut *const Dispatch, *mut u32) -> u32, at: [u32; 4] }
fn api() -> Option<&'static Api> {
    static A: OnceLock<Option<Api>> = OnceLock::new(); A.get_or_init(|| {
        let l = system::near(if cfg!(windows) { &["NRD.dll"] } else if cfg!(target_os = "macos") { &["libNRD.dylib"] } else { &["libNRD.so"] })?; let get = |n: &CStr| Some(l.get(n)).filter(|f| !f.is_null());
        // SAFETY: the names and what they take as in NRD.h; references of C++ are addresses
        unsafe {
            let library: unsafe extern "system" fn() -> *const Library = std::mem::transmute(get(c"GetLibraryDesc")?); let d = &*library(); if d.version[0] != 4 || (d.normals, d.rough) != (2, 1) { crate::log!("NRD {}.{}: only version 4 with normals in 10 bits is known here", d.version[0], d.version[1]); return None; } crate::log::note(&format!("NRD {}.{}.{}", d.version[0], d.version[1], d.version[2]));
            Some(Api { create: std::mem::transmute(get(c"CreateInstance")?), destroy: std::mem::transmute(get(c"DestroyInstance")?), about: std::mem::transmute(get(c"GetInstanceDesc")?), common: std::mem::transmute(get(c"SetCommonSettings")?), settings: std::mem::transmute(get(c"SetDenoiserSettings")?), go: std::mem::transmute(get(c"GetComputeDispatches")?), at: [d.samplers, d.constants, d.stores, d.textures] })
        }
    }).as_ref()
}
/// Is the library on this computer
pub fn there() -> bool { !crate::safe::on() && api().is_some() }

/// A camera as it was in one frame. axes: right, up, ahead; angle: half of the picture's width and height at a distance of 1
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Eye { pub at: [f32; 3], pub axes: [[f32; 3]; 3], pub angle: [f32; 2], pub near: f32, pub jitter: [f32; 2] }
impl Eye {
    /// Columns; a point is a column behind it. Seen from the place `from`, so that nothing gets lost in large numbers
    fn view(&self, from: [f32; 3]) -> [f32; 16] { let mut m = [0.; 16]; m[15] = 1.; for (j, a) in self.axes.iter().enumerate() { for i in 0..3 { m[i * 4 + j] = a[i]; } m[12 + j] = (0..3).map(|i| a[i] * (from[i] - self.at[i])).sum(); } m }
    fn projection(&self) -> [f32; 16] { let mut m = [0.; 16]; m[0] = 1. / self.angle[0]; m[5] = 1. / self.angle[1]; m[10] = FAR / (FAR - self.near); m[11] = 1.; m[14] = -self.near * FAR / (FAR - self.near); m }
}
const FAR: f32 = 20000.;
/// Pictures given to it: movement, normals, distance, the light as it comes
pub struct Nrd { it: *mut c_void, shaders: Bound, pub given: [Image; 4], works: Vec<Image>, keeps: Vec<Image>, last: Option<Eye>, size: [u16; 2], frame: u32 }
impl Nrd {
    pub fn new(w: u32, h: u32) -> Res<Nrd> {
        let a = api().ok_or("its file is not here")?; let mut it = null_mut(); let one = Denoiser { id: 0, kind: RELAX_DIFFUSE };
        // SAFETY: the addresses are valid during the calls; what `about` gives lives as long as the instance
        unsafe {
            let r = (a.create)(&Create { memory: [null(); 4], denoisers: &one, n: 1 }, &mut it); if r != 0 || it.is_null() { return Err(format!("it does not start ({r})")); }
            let make = || -> Res<Nrd> {
                let i = &*(a.about)(it); let list = |p: *const Texture, n: u32| -> Res<Vec<Image>> { std::slice::from_raw_parts(p, n as usize).iter().map(|t| { let k = t.smaller.max(1) as u32; Image::target(w.div_ceil(k), h.div_ceil(k), 1, *FORMATS.get(t.format as usize).ok_or("a picture of an unknown kind")?) }).collect() };
                let codes: Vec<&[u8]> = std::slice::from_raw_parts(i.pipelines, i.pipelines_n as usize).iter().map(|p| if p.spirv.at.is_null() { &[][..] } else { std::slice::from_raw_parts(p.spirv.at, p.spirv.size as usize) }).collect(); if codes.iter().any(|c| c.is_empty()) || i.constants_set == i.pictures_set || i.constants_set.max(i.pictures_set) > 1 { return Err("it was built without shaders for Vulkan, or in another way".into()); }
                let at = Places { smooth: a.at[0] + i.samplers_at, constants: a.at[1] + i.constants_at, write: (a.at[2] + i.pictures_at, i.most[1]), read: (a.at[3] + i.pictures_at, i.most[0]), pictures: i.pictures_set as usize };
                let t = |f| Image::target(w, h, 1, f); Ok(Nrd { it, shaders: Bound::new(&codes, CStr::from_ptr(i.entry), at)?, given: [t(HALF)?, t(VK_FORMAT_A2B10G10R10_UNORM_PACK32)?, t(VK_FORMAT_R32_SFLOAT)?, t(HALF)?], works: list(i.works, i.works_n)?, keeps: list(i.keeps, i.keeps_n)?, last: None, size: [w as u16, h as u16], frame: 0 })
            }; make().inspect_err(|_| (a.destroy)(it))
        }
    }
    /// `given` is filled; afterwards the finished light is in `to`. fresh: nothing of the past is good any more; ms: how long a frame takes. False: it did not work
    pub fn go(&mut self, eye: Eye, fresh: bool, ms: f64, to: &Image) -> bool {
        let Some(a) = api() else { return false }; let first = self.last.is_none(); let old = self.last.replace(eye).unwrap_or(eye); let same = |x: f32| { let mut m = [0.; 16]; for i in 0..4 { m[i * 5] = x; } m };
        let c = Common { projection: eye.projection(), projection_old: old.projection(), view: eye.view(eye.at), view_old: old.view(eye.at), world: same(1.), motion_scale: [1., 1., 0.], motion_more: [0.; 3], jitter: eye.jitter, jitter_old: old.jitter, size: self.size, size_old: self.size, part: self.size, part_old: self.size, depth_scale: 1., ms: ms as f32, far: FAR, apart: 0.01, apart_other: 0.05, own: 999., hair: 999., other: 999., hair_wide: 80e-6, split: 0., print: [9999; 2], debug: 0., from: [0; 2], to: [0; 2], frame: self.frame, start: if first { 2 } else { fresh as u8 }, in_world: false, trust: false, mix: false, check: false };
        let most = (KEPT * 1000. / ms.max(1.)).clamp(12., 120.) as u32; let s = Relax { lag: [0.3, 4.5, 0.5, 0.5], most: [most; 2], fast: [most / 5; 2], fix: [3, 14, 14], fix_normal: 8., clamp: 2., before: [30., 50.], near: 0.1, spread_from: 3, bright: [2., 1.], lobe: 0.5, rough: 0.15, more: 0., slack: 0.15, rounds: 5, least: [0.; 2], depth: 0.003, trust: [0.; 3], relaxed: [0.5, 0.3, 1.], checker: 0, distances: 0, kinds: [0.; 2], specks: true, by_rough: true };
        self.frame = self.frame.wrapping_add(1); self.shaders.begin();
        // SAFETY: the list lives until the next call; every number of a picture is looked up in lists of ours
        let done = unsafe {
            let (mut list, mut n) = (null(), 0); if (a.common)(self.it, &c) != 0 || (a.settings)(self.it, 0, (&raw const s).cast()) != 0 || (a.go)(self.it, &0, 1, &mut list, &mut n) != 0 { false } else {
                std::slice::from_raw_parts(list, n as usize).iter().all(|d| { let all = std::slice::from_raw_parts(d.pictures, d.pictures_n as usize); let find = |r: &Resource| match r.kind { IN_MOTION => Some(&self.given[0]), IN_NORMAL => Some(&self.given[1]), IN_DEPTH => Some(&self.given[2]), IN_LIGHT => Some(&self.given[3]), OUT_LIGHT => Some(to), WORKS => self.works.get(r.at as usize), KEEPS => self.keeps.get(r.at as usize), _ => None };
                    let of = |w: u32| all.iter().filter(|r| r.write == w).map(find).collect::<Option<Vec<_>>>(); let (Some(write), Some(read)) = (of(1), of(0)) else { return false }; let numbers = if d.constants_n > 0 { std::slice::from_raw_parts(d.constants, d.constants_n as usize) } else { &[] }; self.shaders.run(d.pipeline as usize, &write, &read, numbers, (d.w as u32, d.h as u32)).is_ok() })
            }
        }; self.shaders.end(); if !done { self.last = None; crate::log!("NRD: a frame did not work"); } done
    }
}
const KEPT: f64 = 0.65; // s of the past
impl Drop for Nrd { fn drop(&mut self) { if let Some(a) = api() { unsafe { (a.destroy)(self.it) } } } }

#[cfg(test)] mod tests { use super::*;
    #[test] fn as_large_as_in_c() { use std::mem::{offset_of, size_of}; assert_eq!([size_of::<Common>(), offset_of!(Common, depth_scale), offset_of!(Common, frame), offset_of!(Common, check), size_of::<Relax>(), offset_of!(Relax, rounds), offset_of!(Relax, checker), offset_of!(Relax, specks)], [452, 376, 440, 448, 148, 92, 132, 144]);
        assert_eq!([size_of::<Library>(), size_of::<Denoiser>(), size_of::<Create>(), size_of::<Resource>(), size_of::<Pipeline>(), size_of::<Instance>(), offset_of!(Instance, pipelines), offset_of!(Instance, keeps), offset_of!(Instance, most), size_of::<Dispatch>(), offset_of!(Dispatch, pipeline), size_of::<Texture>()], [40, 8, 48, 12, 320, 112, 48, 64, 92, 56, 46, 8]); }
    /// A point ahead of the camera lands in the middle, also seen from the place of the next frame
    #[test] fn views() { let e = Eye { at: [10., 2., 5.], axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], angle: [1., 0.5], near: 0.1, jitter: [0.; 2] }; let m = e.view([11., 2., 5.]); let p = [-1., 0., 7.]; let r: Vec<f32> = (0..3).map(|j| (0..3).map(|i| m[i * 4 + j] * p[i]).sum::<f32>() + m[12 + j]).collect(); assert_eq!(r, [0., 0., 7.]); let q = e.projection(); assert!((q[10] * 0.1 + q[14]).abs() < 1e-6 && (q[10] * FAR + q[14] - FAR).abs() < 1.); }
}
