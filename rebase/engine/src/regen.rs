//! AMD FSR Ray Regeneration: a neural network that takes the noise out of the light from rays. It needs a Radeon RX 9000 and Windows 11 and runs in Direct3D 12 (d3d.rs).
//! The library is AMD's own signed amd_fidelityfx_denoiser_dx12.dll (1.2.1, FSR SDK 2.4). Without it `calm.comp` does the work.
//! The structures are written after AMD's documentation (gpuopen.com/manuals/fsr_sdk/techniques/denoising) and the headers of the SDK (MIT).
use crate::{d3d::*, gpu::*, pack::Res};
use std::{ptr::null, sync::OnceLock};

#[repr(C)] struct Create { head: Head, version: u32, size: [u32; 2], signals: u32, checker: u32, flags: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct Signal { head: Head, from: Pic, to: Pic, origin: u32 }
#[repr(C)] struct Dispatch { head: Head, list: P, depth: Pic, motion: Pic, normals: Pic, specular: Pic, diffuse: Pic, scale: [f32; 3], jitter: [f32; 2], moved: [f32; 3], view: [f32; 16], projection: [f32; 16], bounds: [f32; 2], size: [u32; 2], frame: u32, flags: u32 }
const DENOISER: u64 = 0x0005_0000; const VERSION: u32 = 1 << 22 | 2 << 12 | 1; const DIFFUSE: u32 = 1 << 4; // light from around, with the length of the ray in alpha
const DLL: &str = "amd_fidelityfx_denoiser_dx12.dll";
/// Is the library on this computer at all
pub fn there() -> bool { static T: OnceLock<bool> = OnceLock::new(); *T.get_or_init(|| !crate::safe::on() && file(DLL).is_some()) }

/// What the network is told about the camera. view, projection: rows, a point is a row in front of them; jitter in pixels; moved: old place minus new
pub struct Eye { pub view: [f32; 16], pub projection: [f32; 16], pub jitter: [f32; 2], pub moved: [f32; 3], pub frame: u32, pub fresh: bool }
/// Pictures: distance, movement, normals, colour of the surface, the light as it comes, the finished light
pub struct Regen { pub side: Side, w: u32, h: u32 }
impl Regen {
    pub fn new(w: u32, h: u32) -> Res<Regen> {
        let p = |i| Want { w, h, kind: if i == 0 { Kind::One } else { Kind::Half }, out: i == 5 }; let mut side = Side::new("FSR Ray Regeneration", DLL, &[0, 1, 2, 3, 4, 5].map(p))?;
        side.make(&mut Create { head: Head { kind: DENOISER | 1, next: null() }, version: VERSION, size: [w, h], signals: DIFFUSE, checker: 0, flags: 0 }, |c| &mut c.head)?; Ok(Regen { side, w, h })
    }
    /// `own` is filled; afterwards the finished light is in `to`. False: it did not work, `to` is as it was
    pub fn go(&mut self, eye: &Eye, to: &Image) -> bool {
        let size = [self.w, self.h]; self.side.go(Some(to), |q, list| { let s = Signal { head: Head { kind: DENOISER | 0x47, next: null() }, from: q.pic(4), to: q.pic(5), origin: 0 };
            q.order(&Dispatch { head: Head { kind: DENOISER | 0x41, next: (&raw const s).cast() }, list, depth: q.pic(0), motion: q.pic(1), normals: q.pic(2), specular: q.pic(3), diffuse: q.pic(3), scale: [1.; 3], jitter: eye.jitter, moved: eye.moved, view: eye.view, projection: eye.projection, bounds: [0., 5000.], size, frame: eye.frame, flags: 2 | eye.fresh as u32 }) }) // 2: the colours are not square roots
    }
}
