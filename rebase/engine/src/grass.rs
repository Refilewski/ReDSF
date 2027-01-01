//! Blades of grass around the camera, only for the Modern look: wherever the game's collision says that the ground is grass (3). Each tuft is one instance without a buffer of points (grass.vert); the squares of ground near the camera are kept and looked up a few in a frame.
use crate::{collision::Land, gpu::*, math::*, pack::Res, render::PARTS, smoke::Random, spv};
use std::collections::HashMap;

/// A square of ground, m; a tuft stands every so many metres; how far they are drawn; the blades of one tuft, each so many points of a strip
const SIDE: f64 = 4.; const EVERY: f64 = 0.235; pub const FAR: f64 = 52.; const POINTS: u32 = 10 * 8; const GRASS: i32 = 3;
/// Place, which way the ground looks (x, z), height of its blades, a number of its own
type Tuft = [f32; 7];
pub struct Grass { pipe: Pipe, squares: HashMap<(i32, i32), Vec<Tuft>>, pub drawn: usize }
/// The tufts of one square: none where the ground is something else or steep, shorter at the edge of a lawn
pub fn square(land: &dyn Land, i: i32, j: i32, near: f64) -> Vec<Tuft> {
    let (x0, z0) = (i as f64 * SIDE, j as f64 * SIDE); let at = |x: f64, z: f64| land.ground(x, z, near + 3.).filter(|g| g.kind & 127 == GRASS && g.kind >= 0 && g.n[1] > 0.6); let n = (SIDE / EVERY).round() as i32;
    // most squares are streets: a few looks tell
    if ![(0.1, 0.1), (0.9, 0.1), (0.5, 0.5), (0.1, 0.9), (0.9, 0.9), (0.5, 0.05), (0.05, 0.5), (0.95, 0.5), (0.5, 0.95)].iter().any(|(a, b)| at(x0 + a * SIDE, z0 + b * SIDE).is_some()) { return vec![]; }
    let mut r = Random((i as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as i64 as u64).wrapping_mul(0xD134_2543_DE82_EF95) | 1); for _ in 0..8 { r.next(); } let step = SIDE / n as f64; let mut all = vec![];
    for a in 0..n { for b in 0..n { let (x, z) = (x0 + (a as f64 + r.next()) * step, z0 + (b as f64 + r.next()) * step); let (tall, seed) = (r.next(), r.next()); let Some(g) = at(x, z) else { continue }; let edge = [(0.16, 0.), (-0.16, 0.), (0., 0.16), (0., -0.16)].iter().filter(|(u, v)| at(x + u, z + v).is_none()).count(); if edge > 1 { continue; }
        // a lawn is not even: it grows higher in some places
        let wild = 0.5 + 0.5 * (x * 0.19 + (z * 0.11).sin() * 2.).sin() * (z * 0.17 + (x * 0.07).sin() * 2.).cos(); let h = (0.055 + 0.05 * tall + 0.11 * wild * wild) * if edge > 0 { 0.6 } else { 1. }; all.push([x as f32, (g.h - 0.01) as f32, z as f32, g.n[0] as f32, g.n[2] as f32, h as f32, seed as f32]); } } all
}
impl Grass {
    pub fn new() -> Res<Grass> { Ok(Grass { pipe: gpu().graphics(&Look { vs: spv!("grass.vert"), fs: spv!("grass.frag"), colours: &PARTS, cull: false, strip: true, ..Look::default() })?, squares: HashMap::new(), drawn: 0 }) }
    pub fn clear(&mut self) { self.squares.clear(); }
    /// Looks up the squares that came near, the nearest first. quick: this many in a frame, all at once after a jump
    pub fn step(&mut self, land: &dyn Land, eye: V3, feet: f64) {
        let c = |v: f64| (v / SIDE).floor() as i32; let n = (FAR / SIDE).ceil() as i32; let far = |k: &(i32, i32)| ((k.0 as f64 + 0.5) * SIDE - eye[0]).hypot((k.1 as f64 + 0.5) * SIDE - eye[2]); self.squares.retain(|k, _| far(k) < FAR + 14.); let first = self.squares.is_empty();
        let mut want: Vec<(f64, (i32, i32))> = (c(eye[0]) - n..=c(eye[0]) + n).flat_map(|i| (c(eye[2]) - n..=c(eye[2]) + n).map(move |j| (i, j))).filter(|k| !self.squares.contains_key(k)).map(|k| (far(&k), k)).filter(|q| q.0 < FAR + 4.).collect(); want.sort_by(|a, b| a.0.total_cmp(&b.0)); if !first { want.truncate(14); } for (_, k) in want { self.squares.insert(k, square(land, k.0, k.1, feet)); }
    }
    /// skin: the material of things without a picture of their own. tone: the picture of the whole city from above, for the colour
    pub fn draw(&mut self, f: u64, skin: u32, tone: u32, eye: V3, ahead: V3) {
        let mut d: Vec<f32> = vec![]; for (k, all) in &self.squares { if all.is_empty() { continue; } let mid = [(k.0 as f64 + 0.5) * SIDE - eye[0], (k.1 as f64 + 0.5) * SIDE - eye[2]]; let far = mid[0].hypot(mid[1]); if far > FAR || far > 9. && mid[0] * ahead[0] + mid[1] * ahead[2] < far * 0.25 * ahead[0].hypot(ahead[2]) { continue; }
            // further away fewer tufts, and wider ones (grass.vert knows the same number)
            let keep = thin(far); for t in all { if t[6] as f64 <= keep { d.extend(t); d.push(keep as f32); } } }
        self.drawn = d.len() / 8; if d.is_empty() { return; } #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, at: u64, skin: u32, tone: u32 } let g = gpu(); g.bind(&self.pipe); g.push(&Push { f, at: g.put(bytes(&d)).2, skin, tone }); g.draw(POINTS, self.drawn as u32);
    }
}
/// Which share of the tufts is drawn at this distance
fn thin(far: f64) -> f64 { clamp(1.15 - far / 32., 0.22, 1.) }

#[cfg(test)] mod tests { use super::*; use crate::collision::{Solid, Surface, Wall};
    /// Grass where x is above nought, a road elsewhere
    struct Lawn; impl Land for Lawn { fn ground(&self, x: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 1., n: [0., 1., 0.], kind: if x > 0. { 3 } else { 5 } }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    #[test] fn grass_grows_only_on_grass() { assert!(square(&Lawn, -1, 0, 1.).is_empty()); let a = square(&Lawn, 0, 0, 1.); assert!(a.len() > 200 && a.iter().all(|t| t[0] > 0. && (0.02..0.25).contains(&t[5]) && (t[1] - 0.99).abs() < 1e-3)); assert_eq!(a, square(&Lawn, 0, 0, 1.)); }
}
