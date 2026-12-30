//! Apple's MetalFX in the places of FSR (fsr.rs has the same names): it smooths edges and makes a smaller picture larger, and it makes the frame in between. Part of macOS, for every Mac with Apple silicon.
//! The pictures it gets are written by the same shader as for FSR (fsr.comp).
use crate::{gpu::*, pack::Res, vk::*};
use std::sync::OnceLock;

extern "C" { fn mt_fx_there(between: bool) -> bool; }
/// Can this Mac do it: larger pictures, the frame in between
pub fn there() -> (bool, bool) { static T: OnceLock<(bool, bool)> = OnceLock::new(); *T.get_or_init(|| if crate::safe::on() { (false, false) } else { unsafe { (mt_fx_there(false), mt_fx_there(true)) } }) }

/// The camera of this frame. jitter in pixels, y down; angle: the field of view from top to bottom, radians; ms: since the last frame
#[derive(Clone, Copy)] pub struct Eye { pub jitter: [f32; 2], pub near: f32, pub angle: f32, pub ms: f32, pub fresh: bool, pub at: [f32; 3], pub up: [f32; 3], pub right: [f32; 3], pub ahead: [f32; 3] }
impl Eye { fn seen<'a>(&self, colour: &'a Image, depth: &'a Image, motion: &'a Image, out: &'a Image, before: Option<&'a Image>) -> Seen<'a> { Seen { colour, depth, motion, out, before, jitter: self.jitter, near: self.near, angle: self.angle, ms: self.ms, fresh: self.fresh, at: self.at, up: self.up, right: self.right, ahead: self.ahead } } }

/// Only so that the pictures are found under the same name as in fsr.rs
pub struct Side { pub own: Vec<Image> }
/// Pictures: colour, depth, movement
pub struct Upscale { pub side: Side, it: Larger }
impl Upscale {
    pub fn new(size: (u32, u32), full: (u32, u32)) -> Res<Upscale> {
        let t = |f| Image::target(size.0, size.1, 1, f); let own = vec![t(HALF)?, t(VK_FORMAT_R32_SFLOAT)?, t(VK_FORMAT_R16G16_SFLOAT)?]; Ok(Upscale { side: Side { own }, it: Larger::new(size, full, [HALF, VK_FORMAT_R32_SFLOAT, VK_FORMAT_R16G16_SFLOAT, HALF])? })
    }
    pub fn go(&mut self, e: &Eye, to: &Image) -> bool { gpu().wait(); let o = &self.side.own; self.it.go(&e.seen(&o[0], &o[1], &o[2], to, None)); gpu().wait(); true }
}
/// Pictures: the finished frame as it is on a screen, depth, movement, the frame in between, the last finished frame
pub struct Between { pub side: Side, it: Middle, first: bool }
impl Between {
    pub fn new(size: (u32, u32), full: (u32, u32)) -> Res<Between> {
        let small = |f| Image::target(size.0, size.1, 1, f); let large = || Image::target(full.0, full.1, 1, HALF); let own = vec![large()?, small(VK_FORMAT_R32_SFLOAT)?, small(VK_FORMAT_R16G16_SFLOAT)?, large()?, large()?]; Ok(Between { side: Side { own }, it: Middle::new(size, full, [HALF, VK_FORMAT_R32_SFLOAT, VK_FORMAT_R16G16_SFLOAT])?, first: true })
    }
    /// Has to be called in every frame, the last one is needed too. The finished picture is in `side.own[3]`
    pub fn go(&mut self, e: &Eye) -> bool { let o = &self.side.own; gpu().wait(); if std::mem::replace(&mut self.first, false) { o[0].copy(&o[4]); } self.it.go(&e.seen(&o[0], &o[1], &o[2], &o[3], Some(&o[4]))); gpu().wait(); o[0].copy(&o[4]); true }
}
