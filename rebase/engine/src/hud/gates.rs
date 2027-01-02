//! Draws the signs of the missions in the city: the gates of the checkpoints, their numbers. The same shader as the lights of a garage, which are of the same material (in_world.matxml): blended, lit by nothing, hidden by what stands in front.
use super::*; use crate::{map::gates::{Corner, Shapes}, missions::markers::Shown}; use std::collections::HashMap;
pub struct Gates { pipe: Pipe, picture: Image, own: HashMap<i32, Image>, shapes: HashMap<i32, Vec<Corner>>, /* where the picture is white and full */ white: [f32; 2] }
/// The same as in hotspot.vert
#[repr(C)] #[derive(Clone, Copy)] struct Draw { vp: [f32; 16], corners: u64, textures: [u32; 3], depth: u32, time: f32, alpha: f32, scroll: [f32; 4], effect: [f32; 4] }
/// hotspot.vert makes every model this much larger: the size of a garage's light
const SHADER: f64 = 9.;
/// From a model with these axes and its middle at `at`, seen from `eye`, to the screen
pub(super) fn placed(vp: &M4, axes: &[V3; 3], at: V3) -> M4 { let mut m = *vp; for j in 0..4 { let c = [vp[j], vp[4 + j], vp[8 + j]]; for k in 0..3 { m[4 * k + j] = dot(c, axes[k]) / SHADER; } m[12 + j] = vp[12 + j] + dot(c, at); } m }
/// A flat sign as a picture for the map, and how far it goes from its middle in units of its model
pub fn icon(s: &Shapes, id: i32) -> Res<(Image, f64)> { let v = s.shapes.get(&id).ok_or("no such sign")?; let reach = v.iter().fold(0f64, |m, c| m.max(c[0].abs() as f64).max(c[1].abs() as f64)); let all = v.chunks_exact(3).map(|t| [0, 1, 2].map(|k| { let c = t[k]; ([c[0] as f64, c[1] as f64], [c[3], c[4], c[5], c[6]], [c[7] as f64, c[8] as f64]) })).collect(); let i = models(256, reach, &[(all, Some(s.own.get(&id).unwrap_or(&s.picture).clone()))]); Ok((upload(i.w, i.h, &premultiplied(&i.px))?, reach)) }
impl Gates {
    pub fn new(s: Shapes) -> Res<Gates> { let p = &s.picture; let best = (0..p.w * p.h).max_by_key(|i| p.px[4 * *i as usize..][..4].iter().map(|v| *v as u32).sum::<u32>()).unwrap_or(0); let white = [((best % p.w) as f32 + 0.5) / p.w as f32, ((best / p.w) as f32 + 0.5) / p.h as f32]; let pipe = gpu().graphics(&Look { vs: spv!("hotspot.vert"), fs: spv!("hotspot.frag"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, ..Look::default() })?; let own = s.own.iter().map(|(id, p)| Ok((*id, Image::picture(p.w, p.h, &p.px, RGBA8, true)?))).collect::<Res<_>>()?; Ok(Gates { pipe, own, picture: Image::picture(s.picture.w, s.picture.h, &s.picture.px, RGBA8, true)?, shapes: s.shapes, white }) }
    /// Trails of light: three corners a triangle, place and colour
    pub fn strips(&self, all: &[(V3, [f64; 4])], cam: &Cam, depth: Option<u32>) {
        let corners: Vec<Corner> = all.iter().map(|(p, c)| { let p = sub(*p, cam.eye); [p[0] as f32, p[1] as f32, p[2] as f32, c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32, self.white[0], self.white[1]] }).collect();
        gpu().bind(&self.pipe);
        gpu().push(&Draw { vp: f(placed(&cam.vp, &[[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], [0.; 3])), corners: gpu().put(bytes(&corners)).2, textures: [self.picture.tex, 0, 0], depth: depth.map_or(0, |d| d + 1), time: 0., alpha: 1., scroll: [0.; 4], effect: [0.; 4] });
        gpu().draw(corners.len() as u32, 1);
    }
    /// all: the farthest first. depth: how near everything in the picture is, in `Image::tex`
    pub fn draw(&self, all: &[Shown], cam: &Cam, depth: Option<u32>) {
        gpu().bind(&self.pipe);
        for s in all { let Some(shape) = self.shapes.get(&s.gadget) else { continue }; let c = s.colour.map(|v| v as f32); let corners: Vec<Corner> = shape.iter().map(|v| { let mut v = *v; for k in 0..3 { v[3 + k] *= c[k]; } v }).collect();
            gpu().push(&Draw { vp: f(placed(&cam.vp, &s.axes, sub(s.at, cam.eye))), corners: gpu().put(bytes(&corners)).2, textures: [self.own.get(&s.gadget).unwrap_or(&self.picture).tex, 0, 0], depth: depth.map_or(0, |d| d + 1), time: 0., alpha: c[3], scroll: [0.; 4], effect: [0.; 4] }); gpu().draw(corners.len() as u32, 1); }
    }
}
#[cfg(test)] mod tests { use super::*;
    /// A corner of a gate lands where the camera sees that place
    #[test] fn a_gate_stands_where_it_is() {
        let cam = camera([10., 3., 20.], [12., 2., 60.], 1., 1.6, 0.1); let see = |m: &M4, p: V3| { let q: [f64; 4] = std::array::from_fn(|j| m[j] * p[0] + m[4 + j] * p[1] + m[8 + j] * p[2] + m[12 + j]); [q[0] / q[3], q[1] / q[3]] };
        let (s, c) = 0.4f64.sin_cos(); let axes = [[2. * c, 0., -2. * s], [0., 2., 0.], [2. * s, 0., 2. * c]]; let at = [14., 0., 70.]; let p = [3., 1., 0.]; let m = placed(&cam.vp, &axes, sub(at, cam.eye)); let real = add(add(add(at, axes[0], 3.), axes[1], 1.), axes[2], 0.);
        let (a, b) = (see(&m, p.map(|v| v * SHADER)), see(&cam.vp, sub(real, cam.eye))); assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "{a:?} {b:?}");
    }
}
