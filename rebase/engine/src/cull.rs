//! What need not be drawn: chunks of the city and cars that are off the screen or behind houses. The graphics card decides (cull.comp) and fills in the commands itself.
//! Two rounds, so that nothing appears a frame late: what was seen in the last frame is drawn first, its depth is made smaller (hiz.comp), and then everything is held against it and the rest that can be seen is drawn.
//! Off with DSF_NO_CULL=1 or on a card without indirect drawing: then only the frustum on the processor. The picture has to be the same (compare/shots.py).
use crate::{gpu::*, spv, vk::*};

/// The same as in cull.comp
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Chunk { pub lo: [f32; 3], pub first: u32, pub hi: [f32; 3], pub count: u32, pub draw: u32, pub seen: u32 }
#[repr(C)] #[derive(Clone, Copy)] pub struct Body { pub lo: [f32; 3], pub first: u32, pub hi: [f32; 3], pub count: u32 }
/// VkDrawIndexedIndirectCommand
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Cmd { pub count: u32, pub many: u32, pub first: u32, pub off: i32, pub base: u32 }
pub const CHUNK: u64 = size_of::<Chunk>() as u64; pub const CMD: u64 = size_of::<Cmd>() as u64;
#[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, list: u64, cmds: u64, n: u32, hiz: u32, counts: u64 }
/// So many chunks are looked at together; the commands of each group are packed, and one number says how many there are
pub const GROUP: usize = 64;

/// Instead of the smaller depth: one round for everything in sight
pub const ALL: u32 = !1;

pub struct Cull { chunks: Pipe, bodies: Pipe, hiz: Pipe }
impl Cull {
    /// None: not possible here, or not wanted
    pub fn new() -> Result<Option<Cull>, String> { let g = gpu(); if !g.many || std::env::var_os("DSF_NO_CULL").is_some() { return Ok(None); } Ok(Some(Cull { chunks: g.compute(spv!("cull.comp"), &[0])?, bodies: g.compute(spv!("cull.comp"), &[1])?, hiz: g.compute(spv!("hiz.comp"), &[])? })) }
    /// Room for the smaller and smaller depth of a picture of this size
    pub fn room(w: u32, h: u32) -> Result<Image, String> { let (w, h) = (w.div_ceil(4).next_power_of_two(), h.div_ceil(4).next_power_of_two()); Image::target(w, h, w.max(h).ilog2() + 1, VK_FORMAT_R32_SFLOAT) }
    pub fn shrink(&self, depth: &Image, to: &Image) { for (i, s) in to.store.iter().enumerate() { gpu().run(&self.hiz, &[if i == 0 { depth.tex } else { to.store[i - 1] }, *s, (i == 0) as u32], (to.w >> i).max(1), (to.h >> i).max(1)); } }
    fn go(&self, p: &Pipe, all: impl Iterator<Item = (u64, u64, u64, usize)>, f: u64, hiz: u32) { let g = gpu(); g.bind(p); for (list, cmds, counts, n) in all { g.push(&Push { f, list, cmds, n: n as u32, hiz, counts }); g.dispatch(n.div_ceil(GROUP) as u32, 1, 1); } }
    /// (address of the chunks, of the commands, of how many each group has, how many chunks). hiz: !0 in the first round. A barrier has to follow
    pub fn chunks(&self, all: impl Iterator<Item = (u64, u64, u64, usize)>, f: u64, hiz: u32) { self.go(&self.chunks, all, f, hiz) }
    pub fn bodies(&self, list: u64, cmds: u64, n: usize, f: u64, hiz: u32) { self.go(&self.bodies, [(list, cmds, 0, n)].into_iter(), f, hiz) }
}

/// Most triangles in a chunk, and how small it may be with more of them [m]
const MOST: usize = 256; const SMALL: f32 = 16.;
/// A triangle with its box
pub struct Tri { pub lo: [f32; 3], pub hi: [f32; 3], pub at: [u32; 3] }
/// Cuts the triangles of one draw into chunks that lie together. Inside a chunk they keep their order
pub fn cut(t: Vec<Tri>, draw: u32, base: u32, index: &mut Vec<u32>, out: &mut Vec<Chunk>) {
    let (mut lo, mut hi, mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3], [f32::MAX; 3], [f32::MIN; 3]); let mid = |t: &Tri, k: usize| (t.lo[k] + t.hi[k]) / 2.;
    for t in &t { for k in 0..3 { lo[k] = lo[k].min(t.lo[k]); hi[k] = hi[k].max(t.hi[k]); a[k] = a[k].min(mid(t, k)); b[k] = b[k].max(mid(t, k)); } }
    let k = (0..3).max_by(|&i, &j| (b[i] - a[i]).total_cmp(&(b[j] - a[j]))).unwrap();
    if t.len() > MOST && (b[k] - a[k] > SMALL || t.len() > MOST * 4) && b[k] > a[k] {
        let mut m: Vec<f32> = t.iter().map(|t| mid(t, k)).collect(); let n = m.len() / 2; let half = *m.select_nth_unstable_by(n, f32::total_cmp).1; let half = if half > a[k] { half } else { (a[k] + b[k]) / 2. };
        let (x, y): (Vec<_>, Vec<_>) = t.into_iter().partition(|t| mid(t, k) < half); if x.is_empty() || y.is_empty() { return emit(if x.is_empty() { y } else { x }, lo, hi, draw, base, index, out); }
        cut(x, draw, base, index, out); return cut(y, draw, base, index, out);
    }
    emit(t, lo, hi, draw, base, index, out)
}
/// Empty chunks until a new group begins: a group has only draws with holes or only ones without
pub fn fill(out: &mut Vec<Chunk>) { out.resize(out.len().next_multiple_of(GROUP), Chunk::default()); }
fn emit(t: Vec<Tri>, lo: [f32; 3], hi: [f32; 3], draw: u32, base: u32, index: &mut Vec<u32>, out: &mut Vec<Chunk>) { out.push(Chunk { lo, hi, first: base + index.len() as u32, count: t.len() as u32 * 3, draw, seen: 0 }); index.extend(t.iter().flat_map(|t| t.at)); }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn chunks_keep_every_triangle() {
        let t: Vec<Tri> = (0..3000u32).map(|i| { let p = [(i * 37 % 500) as f32, (i % 7) as f32, (i * 91 % 300) as f32]; Tri { lo: p, hi: p.map(|x| x + 1.), at: [i * 3, i * 3 + 1, i * 3 + 2] } }).collect(); let boxes: Vec<_> = t.iter().map(|t| (t.lo, t.hi)).collect();
        let (mut index, mut out) = (vec![], vec![]); cut(t, 5, 12, &mut index, &mut out); let mut all = index.clone(); all.sort(); assert_eq!(all, (0..9000).collect::<Vec<_>>()); let mut at = 12;
        for c in &out { assert_eq!((c.first, c.draw, c.seen), (at, 5, 0)); at += c.count; assert!(c.count as usize <= MOST * 12); for i in index[(c.first - 12) as usize..][..c.count as usize].chunks(3) { let b = boxes[i[0] as usize / 3]; assert!((0..3).all(|k| c.lo[k] <= b.0[k] && c.hi[k] >= b.1[k])); } } assert_eq!(at, 9012); assert!(out.len() > 10);
        let same = |i| Tri { lo: [1.; 3], hi: [1.; 3], at: [i; 3] }; let mut out = vec![]; cut((0..5000).map(same).collect(), 0, 0, &mut vec![], &mut out); assert_eq!(out.len(), 1); // all in one point: no endless cutting
    }
}
