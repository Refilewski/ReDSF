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

// cull.comp stops when the whole box fits in 4 by 4 texels. No query can reach smaller levels.
fn pyramid(w: u32, h: u32) -> (u32, u32, u32) {
    let (w, h) = (w.div_ceil(4).next_power_of_two(), h.div_ceil(4).next_power_of_two());
    (w, h, w.max(h).ilog2().saturating_sub(2) + 1)
}

// One entry per workgroup, with the addresses already advanced to the group's first chunk.
// Each piece keeps its own last (possibly short) group and draw counts. See Group in cull.comp.
#[repr(C)] #[derive(Clone, Copy)] struct Group { list: u64, cmds: u64, counts: u64, n: u32, pad: u32 }
fn groups(out: &mut Vec<Group>, (list, cmds, counts, n): (u64, u64, u64, usize)) {
    for i in (0..n).step_by(GROUP) {
        out.push(Group { list: list + i as u64 * CHUNK, cmds: cmds + i as u64 * CMD, counts: counts + (i / GROUP) as u64 * 4, n: (n - i).min(GROUP) as u32, pad: 0 });
    }
}
pub struct Cull { chunks: Pipe, bodies: Pipe, hiz: Pipe, together: Option<std::cell::RefCell<Vec<Group>>> }
impl Cull {
    /// None: not possible here, or not wanted
    pub fn new() -> Result<Option<Cull>, String> {
        let g = gpu(); if !g.many || std::env::var_os("DSF_NO_CULL").is_some() { return Ok(None); }
        let together = crate::system::fingers() && !cfg!(metal) && std::env::var_os("DSF_NO_BATCH").is_none();
        Ok(Some(Cull { chunks: g.compute(spv!("cull.comp"), &[if together { 2 } else { 0 }, g.counted as u32])?, bodies: g.compute(spv!("cull.comp"), &[1, 0])?, hiz: g.compute(spv!("hiz.comp"), &[])?, together: together.then(Default::default) }))
    }
    /// Room for the smaller and smaller depth of a picture of this size
    pub fn room(w: u32, h: u32) -> Result<Image, String> { let (w, h, levels) = pyramid(w, h); Image::target(w, h, levels, VK_FORMAT_R32_SFLOAT) }
    pub fn shrink(&self, depth: &Image, to: &Image) {
        // A group of 8 by 8 also owns the next three levels, down to one texel.
        for i in (0..to.store.len()).step_by(4) {
            let levels = (to.store.len() - i).min(4);
            let src = if i == 0 { depth.tex } else { to.store[i - 1] };
            let mut push = [src, (i == 0) as u32, levels as u32, 0, 0, 0, 0];
            push[3..3 + levels].copy_from_slice(&to.store[i..i + levels]);
            gpu().run(&self.hiz, &push, (to.w >> i).max(1), (to.h >> i).max(1));
        }
    }
    fn go(&self, p: &Pipe, all: impl Iterator<Item = (u64, u64, u64, usize)>, f: u64, hiz: u32) { let g = gpu(); g.bind(p); let mut all = all.peekable(); while let Some((list, cmds, counts, n)) = all.next() { g.push(&Push { f, list, cmds, n: n as u32, hiz, counts }); let n = n.div_ceil(GROUP) as u32; if all.peek().is_some() { g.part(n, 1, 1); } else { g.dispatch(n, 1, 1); } } }
    /// (address of the chunks, of the commands, of how many each group has, how many chunks). hiz: !0 in the first round. A barrier has to follow
    pub fn chunks(&self, all: impl Iterator<Item = (u64, u64, u64, usize)>, f: u64, hiz: u32) {
        let Some(table) = &self.together else { return self.go(&self.chunks, all, f, hiz) };
        // On the phone hundreds of small dispatches can be one. No group reads another piece's triangles.
        let mut table = table.borrow_mut(); table.clear();
        for piece in all { groups(&mut table, piece); }
        let g = gpu(); g.bind(&self.chunks);
        for part in table.chunks(65535) { // the smallest maximum x dispatch size of Vulkan
            let list = g.put(bytes(part)).2;
            g.push(&Push { f, list, cmds: 0, n: 0, hiz, counts: 0 });
            g.dispatch(part.len() as u32, 1, 1);
        }
    }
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

// Run inside the single Vulkan test: the device and command buffer are shared by the process.
#[cfg(all(test, not(metal)))]
pub(crate) fn check_on_card() {
    let g = gpu();
    let Some(cull) = Cull::new().unwrap() else { return };
    // Narrow, odd depth image: partial 4x4 squares, a second dispatch and levels one texel high.
    let (w, h) = (257, 13);
    let src: Vec<_> = (0..w*h).map(|i| (i * 727 % 1021) as f32 / 1024.).collect();
    let depth = Image::still(w, h, 1, 1, VK_FORMAT_R32_SFLOAT).unwrap();
    depth.send(bytes(&src), &[0], [0, 0, w, h, 1]); g.wait();
    let to = Cull::room(w, h).unwrap(); cull.shrink(&depth, &to);
    let mut expected = vec![];
    let mut copies = vec![];
    for level in 0..to.levels {
        let (width, height) = ((to.w >> level).max(1), (to.h >> level).max(1));
        copies.push(VkBufferImageCopy {
            bufferOffset: expected.len() as u64 * 4,
            imageSubresource: VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: level, baseArrayLayer: 0, layerCount: 1 },
            imageExtent: VkExtent3D { width, height, depth: 1 }, ..Default::default()
        });
        let mut next = vec![1f32; (width * height) as usize];
        for y in 0..h { for x in 0..w {
            let i = ((y >> (level + 2)) * width + (x >> (level + 2))) as usize;
            next[i] = next[i].min(src[(y*w+x) as usize]);
        } }
        expected.extend(next);
    }
    let read = Buffer::back(expected.len() as u64 * 4).unwrap();
    g.d.vkCmdCopyImageToBuffer(g.cmd(), to.image, VK_IMAGE_LAYOUT_GENERAL, read.buf, copies.len() as u32, copies.as_ptr());
    g.wait(); g.flush().unwrap();
    assert_eq!(read.read(), bytes(&expected));

    // Empty group, 64 separate commands, then runs crossing bit 31 and a partial final group.
    let mut frame = crate::render::Frame::default(); frame.vp[15] = 1.;
    let list: Vec<_> = (0..177).map(|i| Chunk { first: i*3, count: if i<64 || i==169 { 0 } else { 3 },
        draw: if i<128 { i } else if i<165 { 8 } else { 9 }, ..Chunk::default() }).collect();
    for counted in [false, true] {
        let pipe = g.compute(spv!("cull.comp"), &[0, counted as u32]).unwrap();
        let cmds = Buffer::back(list.len() as u64 * CMD).unwrap(); cmds.fill(0, &vec![255; cmds.size as usize]);
        let counts = Buffer::back(12).unwrap(); counts.fill(0, &[255; 12]);
        cull.go(&pipe, [(g.put(bytes(&list)).2, cmds.at, counts.at, list.len())].into_iter(), g.put(bytes(&[frame])).2, ALL);
        g.wait(); g.flush().unwrap();
        if counted { assert_eq!(counts.read(), bytes(&[0u32, 64, 3])); }
        let mut wanted = vec![Cmd::default(); list.len()];
        for i in 64..128 { wanted[i] = Cmd { count: 3, many: 1, first: list[i].first, off: 0, base: list[i].draw }; }
        for (i, start, end, draw) in [(128,128,165,8), (129,165,169,9), (130,170,177,9)] {
            wanted[i] = Cmd { count: (end-start)*3, many: 1, first: start*3, off: 0, base: draw };
        }
        for (i, cmd) in wanted.iter().enumerate() {
            if !counted || cmd.many > 0 { assert_eq!(&cmds.read()[i*CMD as usize..(i+1)*CMD as usize], bytes(&[*cmd]), "counted {counted}, command {i}"); }
        }
    }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn depth_covers_every_box_but_stops_at_four() {
        for (w, h) in [(1, 1), (4, 17), (31, 33), (1133, 637), (1920, 1080), (3840, 2160), (97, 4097)] {
            let (x, y, levels) = pyramid(w, h);
            let mut hi = ((w - 1) >> 2).max((h - 1) >> 2);
            let mut k = 0;
            while hi > 3 { hi >>= 1; k += 1; }
            assert_eq!(levels, k + 1);
            for i in 0..levels {
                assert!(((w - 1) >> (2 + i)) < (x >> i).max(1));
                assert!(((h - 1) >> (2 + i)) < (y >> i).max(1));
            }
        }
        assert_eq!(pyramid(1920, 1080).2.div_ceil(4), 2);
        assert_eq!(pyramid(3840, 2160).2.div_ceil(4), 3);
    }
    #[test] fn batches_keep_the_commands_and_counts_of_each_piece() {
        assert_eq!(size_of::<Group>(), 32);
        let mut v = vec![];
        for n in [0, 1, 63, 64, 65, 130] { groups(&mut v, (100, 200, 300, n)); }
        assert_eq!(v.iter().map(|g| g.n).collect::<Vec<_>>(), [1, 63, 64, 64, 1, 64, 64, 2]);
        for (g, i) in v.iter().zip([0, 0, 0, 0, 1, 0, 1, 2]) {
            assert_eq!((g.list, g.cmds, g.counts), (100 + i * 64 * CHUNK, 200 + i * 64 * CMD, 300 + i * 4));
        }
    }
    #[test] fn chunks_keep_every_triangle() {
        let t: Vec<Tri> = (0..3000u32).map(|i| { let p = [(i * 37 % 500) as f32, (i % 7) as f32, (i * 91 % 300) as f32]; Tri { lo: p, hi: p.map(|x| x + 1.), at: [i * 3, i * 3 + 1, i * 3 + 2] } }).collect(); let boxes: Vec<_> = t.iter().map(|t| (t.lo, t.hi)).collect();
        let (mut index, mut out) = (vec![], vec![]); cut(t, 5, 12, &mut index, &mut out); let mut all = index.clone(); all.sort(); assert_eq!(all, (0..9000).collect::<Vec<_>>()); let mut at = 12;
        for c in &out { assert_eq!((c.first, c.draw, c.seen), (at, 5, 0)); at += c.count; assert!(c.count as usize <= MOST * 12); for i in index[(c.first - 12) as usize..][..c.count as usize].chunks(3) { let b = boxes[i[0] as usize / 3]; assert!((0..3).all(|k| c.lo[k] <= b.0[k] && c.hi[k] >= b.1[k])); } } assert_eq!(at, 9012); assert!(out.len() > 10);
        let same = |i| Tri { lo: [1.; 3], hi: [1.; 3], at: [i; 3] }; let mut out = vec![]; cut((0..5000).map(same).collect(), 0, 0, &mut vec![], &mut out); assert_eq!(out.len(), 1); // all in one point: no endless cutting
    }
}
