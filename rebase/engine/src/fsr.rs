//! AMD FSR 4: a neural network that smooths edges and makes a smaller picture larger (4.1), and one that makes the frame in between (4.0). Both run in Direct3D 12 (d3d.rs); an older Radeon gets FSR 3.1 from the same libraries.
//! The structures are written after the headers of the FSR SDK 2.4 (MIT).
use crate::{d3d::*, gpu::*, pack::Res};
use std::{ffi::c_void, ptr::{null, null_mut}, sync::OnceLock};

const UPSCALER: &str = "amd_fidelityfx_upscaler_dx12.dll"; const FRAMES: &str = "amd_fidelityfx_framegeneration_dx12.dll"; const UP: u64 = 0x0001_0000; const GEN: u64 = 0x0002_0000;
/// Are the libraries on this computer at all: the upscaler, the frame generation
pub fn there() -> (bool, bool) { static T: OnceLock<(bool, bool)> = OnceLock::new(); *T.get_or_init(|| { let on = !crate::safe::on(); (on && file(UPSCALER).is_some(), on && file(FRAMES).is_some()) }) }

/// The camera of this frame. jitter in pixels, y down; angle: the field of view from top to bottom, radians; ms: since the last frame
#[derive(Clone, Copy)] pub struct Eye { pub jitter: [f32; 2], pub near: f32, pub angle: f32, pub ms: f32, pub fresh: bool, pub at: [f32; 3], pub up: [f32; 3], pub right: [f32; 3], pub ahead: [f32; 3] }

#[repr(C)] struct CreateUp { head: Head, flags: u32, most: [u32; 2], full: [u32; 2], say: usize }
#[repr(C)] struct Version { head: Head, version: u32 }
#[repr(C)] struct DoUp { head: Head, list: P, colour: Pic, depth: Pic, motion: Pic, exposure: Pic, reactive: Pic, mixed: Pic, out: Pic, jitter: [f32; 2], scale: [f32; 2], size: [u32; 2], full: [u32; 2], sharpen: bool, sharp: f32, ms: f32, exposed: f32, reset: bool, near: f32, far: f32, angle: f32, metres: f32, flags: u32 }
const HDR: u32 = 1; const DEEP: u32 = 1 << 3 | 1 << 4; const EXPOSURE: u32 = 1 << 5; // DEEP: 1 is near, 0 is endlessly far
/// Pictures: colour, depth, movement, the finished one
pub struct Upscale { pub side: Side, size: [u32; 2], full: [u32; 2] }
impl Upscale {
    pub fn new(size: (u32, u32), full: (u32, u32)) -> Res<Upscale> {
        let small = |kind| Want { w: size.0, h: size.1, kind, out: false }; let mut side = Side::new("FSR 4", UPSCALER, &[small(Kind::Half), small(Kind::One), small(Kind::Two), Want { w: full.0, h: full.1, kind: Kind::Half, out: true }])?; let (size, full) = ([size.0, size.1], [full.0, full.1]);
        let v = Version { head: Head { kind: UP | 0xb, next: null() }, version: 4 << 22 | 1 << 12 | 2 }; side.make(&mut CreateUp { head: Head { kind: UP, next: (&raw const v).cast() }, flags: HDR | DEEP | EXPOSURE, most: size, full, say: 0 }, |c| &mut c.head)?; Ok(Upscale { side, size, full })
    }
    pub fn go(&mut self, e: &Eye, to: &Image) -> bool {
        let (size, full) = (self.size, self.full); self.side.go(Some(to), |q, list| q.order(&DoUp { head: Head { kind: UP | 1, next: null() }, list, colour: q.pic(0), depth: q.pic(1), motion: q.pic(2), exposure: Pic::default(), reactive: Pic::default(), mixed: Pic::default(), out: q.pic(3), jitter: e.jitter, scale: size.map(|x| x as f32), size, full, sharpen: false, sharp: 0., ms: e.ms, exposed: 1., reset: e.fresh, near: f32::MAX, far: e.near, angle: e.angle, metres: 1., flags: 0 }))
    }
}

/// format 17: 10 bits a colour
#[repr(C)] struct CreateGen { head: Head, flags: u32, full: [u32; 2], most: [u32; 2], format: u32 }
#[repr(C)] struct SetGen { head: Head, chain: P, show: usize, show_with: P, make: usize, make_with: P, on: bool, aside: bool, clean: Pic, flags: u32, only: bool, rect: [i32; 4], frame: u64 }
#[repr(C)] struct Prepare { head: Head, frame: u64, flags: u32, list: P, size: [u32; 2], jitter: [f32; 2], scale: [f32; 2], ms: f32, reset: bool, near: f32, far: f32, angle: f32, metres: f32, depth: Pic, motion: Pic, at: [f32; 3], up: [f32; 3], right: [f32; 3], ahead: [f32; 3] }
#[repr(C)] struct DoGen { head: Head, list: P, from: Pic, to: [Pic; 4], count: u32, reset: bool, curve: u32, light: [f32; 2], rect: [i32; 4], frame: u64 }
const ALONE: u32 = 1 << 3; // no window of Direct3D: the engine shows the picture itself
/// Pictures: the finished frame as it is on a screen, depth, movement, the frame in between
pub struct Between { pub side: Side, size: [u32; 2], full: [u32; 2], n: u64 }
impl Between {
    pub fn new(size: (u32, u32), full: (u32, u32)) -> Res<Between> {
        let small = |kind| Want { w: size.0, h: size.1, kind, out: false }; let large = |out| Want { w: full.0, h: full.1, kind: Kind::Ten, out }; let mut side = Side::new("FSR frame generation", FRAMES, &[large(false), small(Kind::One), small(Kind::Two), large(true)])?; let (size, full) = ([size.0, size.1], [full.0, full.1]);
        let v = Version { head: Head { kind: GEN | 0xe, next: null() }, version: 4 << 22 | 2 }; side.make(&mut CreateGen { head: Head { kind: GEN | 1, next: (&raw const v).cast() }, flags: DEEP, full, most: size, format: 17 }, |c| &mut c.head)?; Ok(Between { side, size, full, n: 0 })
    }
    /// Has to be called in every frame, the network remembers the last one. The finished picture is in `side.own[3]`
    pub fn go(&mut self, e: &Eye) -> bool {
        self.n += 1; let (size, full, frame) = (self.size, self.full, self.n); let rect = [0, 0, full[0] as i32, full[1] as i32]; self.side.go(None, |q, list| {
            q.set(&SetGen { head: Head { kind: GEN | 2, next: null() }, chain: null_mut(), show: 0, show_with: null_mut::<c_void>(), make: 0, make_with: null_mut(), on: true, aside: false, clean: Pic::default(), flags: ALONE, only: false, rect, frame })?;
            q.order(&Prepare { head: Head { kind: GEN | 0xc, next: null() }, frame, flags: 0, list, size, jitter: e.jitter, scale: size.map(|x| x as f32), ms: e.ms, reset: e.fresh, near: f32::MAX, far: e.near, angle: e.angle, metres: 1., depth: q.pic(1), motion: q.pic(2), at: e.at, up: e.up, right: e.right, ahead: e.ahead })?;
            let none = Pic::default(); q.order(&DoGen { head: Head { kind: GEN | 3, next: null() }, list, from: q.pic(0), to: [q.pic(3), none, none, none], count: 1, reset: e.fresh, curve: 0, light: [0., 200.], rect, frame }) })
    }
}
