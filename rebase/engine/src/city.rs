//! Draws the whole city: full detail around the camera, read while driving, and the game's plain shapes farther away. Shaders: city.vert, city.frag, surface.glsl.
//! The reach of the fog is mine. The world is right-handed (mirrored, the shop signs would read backwards).
use crate::{collision::cell_key, cull::{self, Chunk, Cull, CHUNK, CMD}, gpu::*, jobs::{self, Jobs}, hd::{self, Slow}, map::{light, Map, ABOVE, Mesh, Shells, CELL}, math::*, pack::{from_half, Dds, Res, Uid}, relief, render::{f3, Go, PARTS}, spv, vk::*};
use std::{collections::HashMap, sync::{mpsc::{channel, sync_channel, Receiver, Sender}, Arc}};

pub const REACH: f64 = 900.; const KEEP: f64 = 300.; // full detail: read closer than this (City::reach), thrown away when so much farther
pub const PIECES: usize = 32; /// How many cars and people there can be besides the player's car
pub const CROWD: usize = 384;
const CARS: usize = (CROWD + 1) * PIECES / 3 + 1; // room for the cars and their parts in the list of pieces, three times
const LARGE: usize = 8 << 20; const PER_FRAME: usize = 3 << 20; // bytes sent to the graphics card in one frame, so that reading does not stop the picture
pub const SLOTS: [&str; 5] = ["g_texDiffuseMap", "g_texDiffuseMap2", "g_texLines", "g_texRoadMarkings", "g_texClosedupDetailedMap"];
const SLOT: [usize; 5] = [0, 1, 2, 3, 4];

/// The same as Material in common.glsl
#[repr(C)] #[derive(Clone, Copy, Default)]
struct Material { tex: [u32; 5], flags: u32, light: i32, alpha_ref: f32, detail_uv: [f32; 4], tint: [f32; 3], push: f32, spec: [f32; 3], shine: f32, fade: [f32; 2], height: u32, lines2: u32, filters: u32, sharper: f32, map: u32, kinds: u32, often: f32 }
const WATER: u32 = 65536; const SIGNAL: u32 = 131072; const LEAF: u32 = 1; const ATLAS: u32 = 2; const TWO: u32 = 4; const BLEND: u32 = 8; const GROUND: u32 = 16; const SHADOWED: u32 = 32; const WINDOW: u32 = 64; const STAINED: u32 = 128; const TINTED: u32 = 256; const WORLD: u32 = 512; const ABOVE_: u32 = 1024; const EVEN: u32 = 2048; const DULL: u32 = 4096; const MASKED: u32 = 8192; const SHAPED: u32 = 16384; const FACING: u32 = 32768; // GROUND: the fine detail lies on the ground and not on the texture
/// Number of the sampler in common.glsl with this much anisotropy
pub fn sampler(aniso: u32) -> u32 { match aniso { 0 | 1 => 4, 2..=4 => 6, _ => 7 } }
/// The same as Draw, Piece and Cell there. first and count are in numbers of points. part: a moving part on a car, the depth bias flag on a city draw
#[repr(C)] #[derive(Clone, Copy)] pub struct Draw { pub material: u32, pub first: u32, pub part: u32, pub count: u32 }
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Entry { pub verts: u64, pub index: u64, pub draws: u64, pub cell: u32, pub car: u32 }
/// What city.vert.whole is told
#[repr(C)] #[derive(Clone, Copy)] struct Close { go: Go, verts: u64, draws: u64 }
#[repr(C)] #[derive(Clone, Copy)] struct Lit { top: u32, walls: u32, corner: [f32; 2] }

/// What one place in a buffer has for one cell: points, numbers of points, draws. solid: how many of the draws, the first ones, have no holes; holes: how many come after them.
/// split: where the numbers, the draws and the chunks begin. After the chunks there is room for their commands, twice, and for how many each group of them has, twice. base: address of the buffer. cuts: how many chunks of solid draws (whole groups, see cull::fill) and of ones with holes
/// leaves: where the triangles of a draw for the rays are, 0: the same as for drawing, !0: nowhere. decks: heights of what lies flat and is lit without a map, every 4 m from min, and how many in a row
#[derive(Default)]
struct Piece { buf: VkBuffer, base: u64, at: u64, split: [u64; 3], cuts: [usize; 2], draws: Vec<Draw>, boxes: Vec<(V3, V3)>, solid: usize, holes: usize, min: V3, max: V3, leaves: Vec<u64>, decks: (usize, Vec<f32>), accel: Option<Accel> }
const DECK: f64 = 4.;
impl Piece {
    /// Does a car stand on a flyover here
    fn deck(&self, p: V3) -> bool { let (w, d) = &self.decks; let (x, z) = ((p[0] - self.min[0]) / DECK, (p[2] - self.min[2]) / DECK); x >= 0. && z >= 0. && (x as usize) < *w && d.get(z as usize * w + x as usize).is_some_and(|h| (p[1] - *h as f64).abs() < 3.) }
}
/// Ready to be sent: triangles sorted into solid ones, ones with holes, transparent ones, and by material
struct Baked { data: Vec<u8>, piece: Piece, loose: Option<Loose>, chunks: Vec<Chunk> }
/// What can be knocked over in a cell, a piece of its own in the same buffer: its points as they were, and which are whose. stale: the rays do not know yet how it lies
/// chunks: as the graphics card has them, until something moves; then their boxes grow (`FLY`)
struct Loose { piece: Piece, points: Vec<u8>, spans: Vec<(u32, u32, u32)>, stale: bool, chunks: Vec<Chunk> }
/// The pieces of a broken thing, a picture of their own that is made when it breaks. seen: which of them are there
struct Wreck { spot: u32, cell: usize, buf: Buffer, loose: Loose, seen: Vec<bool> }
/// So many of them at once
pub const WRECKS: usize = 48;
/// Room for the things of a cutscene behind them (the fullest one has 49)
const GUESTS: usize = 64;
enum Near { None, Asked, Sending(Baked, Buffer, usize), Ready(Buffer, Piece, Option<Loose>) }
/// So many squares of 512 m the game holds at once: a byte in the head of the grid of `san_francisco.dngc` (FORMATS.md)
const HELD: usize = 18;
/// The nearest squares stay. A new one takes the place of the farthest only when there is no room left; what is closer than 200 m counts as here. Gives the ones that dropped out
fn hold(held: &mut Vec<usize>, far: &[f64]) -> Vec<usize> {
    let rank = |i: usize| (far[i] - 200.).max(0.); let mut out = vec![]; let mut new: Vec<usize> = (0..far.len()).filter(|i| far[*i] < 2.51 * CELL && !held.contains(i)).collect(); new.sort_by(|a, b| far[*a].total_cmp(&far[*b]));
    for i in new { if held.len() >= HELD { let k = (0..held.len()).max_by(|a, b| far[held[*a]].total_cmp(&far[held[*b]])).unwrap(); if rank(held[k]) <= rank(i) { break; } out.push(held.swap_remove(k)); } held.push(i); } out
}
struct Cell { min: [f64; 2], plain: [Piece; 2], near: Near } // plain: always there, only without the full detail

pub struct City { pub partner: Option<V3>, /* the picture of the whole city from above */ pub tone: u32, /* how far away the full detail begins to be read */ pub reach: f64, /* solid things and ones with holes, for the maps of the sun */ cast: [Pipe; 2], /* cells whose ray structures the card measures, to press them */ press: Option<Vec<usize>>, loosened: Vec<usize>, wrecks: Vec<Option<Wreck>>, /* the squares the game would hold: `hold` */ held: Vec<usize>, /* cells read since the last look */ pub fresh: Vec<usize>, /* the street lamps */ heads: Vec<[f32; 3]>, beat: u32, cube: Option<Image>, solid: Pipe, /* the same for what is near in the light of the original game, see city.frag */ whole: Pipe, holes: Pipe, clear: Pipe, cells: Vec<Cell>, at: HashMap<(i32, i32), usize>, map: Arc<Map>, jobs: Arc<Jobs>, send: Sender<(usize, Baked)>, back: Receiver<(usize, Baked)>, asked: usize, kinds: Arc<Vec<Kind>>, pieces: Buffer, lit: Buffer, materials: Buffer, list: Vec<Material>, own: Vec<[(Uid, u32); 5]>, srgb: HashMap<Uid, bool>, fine: Option<Fine>, large: bool, heights: Option<std::thread::JoinHandle<Res<(Vec<u8>, Vec<u8>)>>>, lamps: Buffer, rooms: u32, lamps_at: u32, lamps_n: u32, glow: Pipe, sea_id: u32, around: Piece, _around: Buffer, _plain: Buffer, _pictures: Vec<Image> }

/// The larger textures: read by a thread of their own, the one being sent, the ones already there
struct Fine { back: Receiver<(Uid, Dds)>, now: Option<(Uid, Slow)>, tex: HashMap<Uid, u32> }

/// 0 solid, 1 with holes, 2 transparent; is it made of leaves; is it lit without a map; does it lie on a wall and so throws no shadow
#[derive(Clone, Copy, Default)] struct Kind { layer: u8, leaf: bool, deck: bool, decal: bool, push: bool }
/// Where the draws of a piece begin, and the next piece in the same buffer, is a multiple of this. The shaders promise the card such addresses (`buffer_reference_align`); until 2026-12-29 half of them were only multiples of 4, which a Radeon forgives and other cards need not
const ROOM: usize = 16;
fn bake(m: Mesh, kinds: &[Kind], rays: bool) -> Baked {
    let mut order: Vec<_> = m.groups.iter().filter(|g| g.count > 0).collect(); order.sort_by_key(|g| { let k = kinds[g.material]; (k.layer, k.leaf, k.deck, k.decal, g.material) }); let mut p = Piece { min: [f64::MAX; 3], max: [f64::MIN; 3], ..Piece::default() }; let mut data = m.verts; p.split[0] = data.len() as u64; let mut first = 0; let (mut index, mut chunks): (Vec<u32>, Vec<Chunk>) = (vec![], vec![]);
    for g in order {
        let (min, max) = (g.min.map(|x| x as f64), g.max.map(|x| x as f64)); for k in 0..3 { p.min[k] = p.min[k].min(min[k]); p.max[k] = p.max[k].max(max[k]); } match kinds[g.material].layer { 0 => p.solid += 1, 1 => p.holes += 1, _ => {} }
        p.draws.push(Draw { material: g.material as u32, first, part: kinds[g.material].push as u32, count: g.count as u32 }); p.boxes.push((min, max)); first += g.count as u32;
        let own = &m.index[g.first..g.first + g.count]; let Kind { layer: kind, leaf, .. } = kinds[g.material]; if kind == 1 && p.cuts[1] == 0 { cull::fill(&mut chunks); p.cuts[0] = chunks.len(); } if kind == 2 { index.extend(own); continue; } // what is seen through keeps its order
        let t = own.chunks_exact(3).map(|t| { let mut b = cull::Tri { lo: [f32::MAX; 3], hi: [f32::MIN; 3], at: [t[0], t[1], t[2]] }; for &i in t { let v = &data[i as usize * 32..][..32]; let h = |o: usize| from_half(u16::from_le_bytes([v[o], v[o + 1]])) as f32; let wide = if leaf { h(18).abs() * h(22).abs().max(1.) + SWAY } else { 0. }; for k in 0..3 { let x = f32::from_le_bytes(v[k * 4..][..4].try_into().unwrap()); b.lo[k] = b.lo[k].min(x - wide); b.hi[k] = b.hi[k].max(x + wide); } } b }).collect();
        cull::cut(t, p.draws.len() as u32 - 1, 0, &mut index, &mut chunks); p.cuts[kind as usize] = chunks.len() - if kind == 1 { p.cuts[0] } else { 0 };
    }
    data.extend(bytes(&index)); data.resize(data.len().next_multiple_of(ROOM), 0); p.split[1] = data.len() as u64; data.extend(bytes(&p.draws));
    let wide = ((p.max[0] - p.min[0]) / DECK).ceil().max(0.) as usize; let point = |i: u32| -> V3 { std::array::from_fn(|k| f32::from_le_bytes(data[i as usize * 32 + k * 4..][..4].try_into().unwrap()) as f64) };
    for t in m.groups.iter().filter(|g| kinds[g.material].deck).flat_map(|g| m.index[g.first..g.first + g.count].chunks_exact(3)) {
        let [a, b, c] = [point(t[0]), point(t[1]), point(t[2])]; let n = cross(sub(b, a), sub(c, a)); if n[1].abs() < 0.7 * len(n) || n[1] == 0. { continue; } if p.decks.1.is_empty() { p.decks = (wide, vec![f32::MIN; wide * ((p.max[2] - p.min[2]) / DECK).ceil() as usize]); }
        let cells = |k: usize| { let (lo, hi) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k])); ((lo - p.min[k]) / DECK) as usize..=((hi - p.min[k]) / DECK) as usize };
        for j in cells(2) { for i in cells(0) {
            let q = [p.min[0] + (i as f64 + 0.5) * DECK, 0., p.min[2] + (j as f64 + 0.5) * DECK]; let side = |a: V3, b: V3| ((b[2] - a[2]) * (q[0] - a[0]) - (b[0] - a[0]) * (q[2] - a[2])) * n[1].signum(); if side(a, b).min(side(b, c)).min(side(c, a)) < 0. { continue; }
            if let Some(h) = p.decks.1.get_mut(j * wide + i) { *h = h.max((a[1] - (n[0] * (q[0] - a[0]) + n[2] * (q[2] - a[2])) / n[1]) as f32); }
        } }
    }
    // leaves turn towards the camera; for the rays they stand still, turned towards the sun, so that their shadows are whole
    let (sun, at) = (norm([0.25, 0.76, -0.6]), p.split[0] as usize); let a = norm(cross([0., 1., 0.], sun)); let b = cross(sun, a);
    for d in if rays { &p.draws[..] } else { &[] } {
        let k = kinds[d.material as usize]; p.leaves.push(if k.leaf { data.len() as u64 } else if k.decal { !0 } else { 0 }); if !k.leaf { continue; }
        for i in d.first..d.first + d.count {
            let i = u32::from_le_bytes(data[at + i as usize * 4..][..4].try_into().unwrap()) as usize * 32; let f = |o: usize| f32::from_le_bytes(data[i + o..][..4].try_into().unwrap()) as f64; let h = |o: usize| from_half(u16::from_le_bytes(data[i + o..][..2].try_into().unwrap())) as f64;
            let (pos, turn, r) = ([f(0), f(4), f(8)], h(16), if h(22) == 0. { 0. } else { h(18) }); /* the added leaves of Modern throw no shadow: the rays are the same for every look */ let q = f3(add(add(pos, a, r * turn.cos()), b, r * turn.sin())); data.extend(bytes(&q));
        }
    }
    p.split[2] = data.len() as u64; data.extend(bytes(&chunks)); data.resize((data.len() + chunks.len() * 2 * CMD as usize + chunks.len().div_ceil(cull::GROUP) * 8).next_multiple_of(ROOM), 0); Baked { data, piece: p, loose: None, chunks }
}
/// Points of a thing where it is now; of a hidden one all in one place, so nothing of it is drawn
fn placed(points: &[u8], m: &crate::props::Moved) -> Vec<u8> { if !m.hidden { return crate::map::moved(points, m.from, m.at, m.turn); } let mut out = points.to_vec(); for v in out.chunks_exact_mut(32) { v[..12].copy_from_slice(bytes(&f3(m.from))); } out }
/// Both parts of a cell in one buffer
fn both((stays, mut falls): (Mesh, Mesh), kinds: &[Kind], rays: bool) -> Baked {
    let mut b = bake(stays, kinds, rays); if falls.index.is_empty() { return b; } let (points, spans) = (falls.verts.clone(), std::mem::take(&mut falls.spans)); let mut f = bake(falls, kinds, rays); b.data.resize(b.data.len().next_multiple_of(64), 0); let at = b.data.len() as u64; b.data.extend(&f.data);
    let p = &mut f.piece; p.at = at; p.split = p.split.map(|s| s + at); for k in 0..3 { p.min[k] -= FLY; p.max[k] += FLY; } for q in &mut p.boxes { q.0 = q.0.map(|x| x - FLY); q.1 = q.1.map(|x| x + FLY); } b.loose = Some(Loose { piece: f.piece, points, spans, stale: false, chunks: f.chunks }); b
}
const SWAY: f32 = 1.; // how far the wind may move a leaf [m]
const FLY: f64 = 60.; // how far a thing may be from where it stood and still be drawn
/// Six sides of a cube in one row, RGBA
fn sides(d: &Dds) -> Res<(usize, usize, Vec<u8>)> {
    let (n, block) = (d.w(), if d.kind() == b"DXT1" { 8 } else { 16 }); let one: usize = (0..d.mips()).map(|l| (n >> l).max(1).div_ceil(4).pow(2) * block).sum(); let mut px = vec![0; n * n * 24];
    for i in 0..6 { let mut b = d.bytes[..128].to_vec(); b.extend(d.bytes.get(128 + i * one..128 + (i + 1) * one).ok_or("the picture for the windows is not a cube")?); let s = Dds { bytes: b }.rgba()?; for y in 0..n { px[(y * 6 + i) * n * 4..][..n * 4].copy_from_slice(&s.px[y * n * 4..][..n * 4]); } } Ok((n * 6, n, px))
}
/// Planes around what is seen, from the matrix (row 4 ± row k); the last two: in front of the camera
pub struct Planes([[f64; 4]; 6]);
impl Planes {
    fn new(c: &Cam) -> Planes {
        let row = |r: usize| [c.vp[r], c.vp[4 + r], c.vp[8 + r]]; let w = row(3);
        Planes(std::array::from_fn(|i| { let q = if i < 4 { row(i / 2) } else { [0.; 3] }; let s = if i % 2 == 0 { 1. } else { -1. }; let n: V3 = std::array::from_fn(|k| w[k] + s * q[k]); [n[0], n[1], n[2], -dot(n, c.eye) + c.vp[15] + if i < 4 { s * c.vp[12 + i / 2] } else { 0. }] })) // the last ones are 0 except in the sun's view, where nothing gets smaller with the distance
    }
    fn see(&self, min: &V3, max: &V3) -> bool { self.0.iter().all(|q| q[3] + (0..3).map(|i| q[i] * if q[i] > 0. { max[i] } else { min[i] }).sum::<f64>() > 0.) }
}

/// What takes longest of the city's shaders, for `render::warm`
pub fn looks() -> [Look<'static>; 2] { let vs = spv!("city.vert"); [Look { vs, fs: spv!("city.frag"), colours: &PARTS, ..Look::default() }, Look { vs, fs: spv!("city.frag.forward"), colours: &[HALF], cull: false, blend: true, write: false, ..Look::default() }] }
impl City {
    /// tell: hears how much of the textures is done, 0-1, then (true) of the shapes
    pub fn load(map: Arc<Map>, jobs: Arc<Jobs>, tell: &mut dyn FnMut(bool, f64)) -> Res<City> {
        let g = gpu(); let n = map.cells.len();
        // every texture of the city, about 220 MB: read on several threads, sent to the graphics card on this one
        let mut srgb: HashMap<u64, bool> = HashMap::new(); for m in &map.materials { for (i, k) in SLOTS.into_iter().enumerate() { let t = m.slot(i); if t != 0 { *srgb.entry(t).or_default() |= k.starts_with("g_texDiffuse"); } } }
        srgb.extend([(ABOVE[0], true), (ABOVE[1], false)]); let mut want: Vec<_> = map.textures.iter().filter_map(|(u, e)| Some((*u, *e, *srgb.get(u)?))).collect(); for (u, _) in srgb.iter().filter(|s| !s.1) { if let Some(e) = map.textures.get(u) { if map.materials.iter().any(|m| !m.wet() && m.texture(SLOTS[2]) == *u) { want.push((!u, *e, true)); } } } let shared = want.len(); for (i, c) in map.cells.iter().enumerate() { for (k, e) in [c.top, c.walls].into_iter().enumerate() { if let Some(e) = e { want.push(((i * 2 + k) as u64, e, false)); } } }
        let (around, sun) = map.around()?; want.push(((n * 2 + 3) as u64, sun, false)); let white = Image::picture(1, 1, &[255, 128, 255, 255], RGBA8, false)?; let mut lit: Vec<Lit> = map.cells.iter().map(|c| Lit { top: white.tex, walls: white.tex, corner: c.min.map(|x| x as f32) }).collect(); lit.extend([Lit { top: white.tex, walls: white.tex, corner: [0.; 2] }; 2]); // full light, and what lies around the city
        let (mut tex, mut pictures) = (HashMap::new(), vec![white]); let (send, files) = sync_channel::<(usize, Res<Dds>)>(32); let mut bad = None;
        std::thread::scope(|s| {
            for t in 0..8 { let (send, want, map) = (send.clone(), &want, &map); s.spawn(move || for i in (t..want.len()).step_by(8) { if send.send((i, if i < shared { crate::mods::texture(want[i].0.min(!want[i].0)) } else { None }.map_or_else(|| map.texture(want[i].1), Ok))).is_err() { break; } }); } drop(send);
            for (done, (i, d)) in files.into_iter().enumerate() { if done % (want.len() / 120 + 1) == 0 { tell(false, done as f64 / want.len() as f64); } match d.and_then(|d| { g.breathe()?; Image::compressed(&d, want[i].2) }) { Err(e) => bad = Some(e), Ok(None) => {} Ok(Some(t)) => { if i < shared { tex.insert(want[i].0, t.tex); } else { let l = &mut lit[want[i].0 as usize / 2]; *if want[i].0 % 2 == 0 { &mut l.top } else { &mut l.walls } = t.tex; } pictures.push(t); } } }
        });
        if let Some(e) = bad { return Err(e); }
        let maps = crate::maps::Maps::new()?;
        let materials: Vec<Material> = map.materials.iter().map(|m| {
            let v = |k: &str, or| m.four(k, or).map(|x| x as f32); let n = |k: &str, or| m.number(k, or) as f32; let t = v("g_vec3LinesTint", [1.; 4]); let alpha_ref = n("g_hAlphaTestRefValue", -1.);
            Material { tex: SLOT.map(|i| tex.get(&m.slot(i)).copied().unwrap_or(!0)), light: m.light, flags: m.leaf as u32 * LEAF | m.atlas() as u32 * ATLAS | m.blend() as u32 * BLEND | (m.leaf || alpha_ref >= 0. || m.blend()) as u32 * TWO | (m.light == light::TOP || m.path.contains("overpass") || m.path.contains("underbridge")) as u32 * GROUND | m.shadowed as u32 * SHADOWED | m.window as u32 * WINDOW | m.stained as u32 * STAINED | m.tinted() as u32 * TINTED | m.detail_from_above() as u32 * WORLD | m.plain_ground() as u32 * ABOVE_ | (m.leaf && m.even) as u32 * EVEN | m.path.contains("gen_sign_billboard_0") as u32 * DULL | m.masked as u32 * MASKED | m.shaped as u32 * SHAPED | (m.shadowed && m.even && !m.leaf) as u32 * FACING | m.wet() as u32 * WATER | m.path.contains("trafficlight") as u32 * SIGNAL, alpha_ref, detail_uv: if m.leaf { let (centre, low) = (n("g_fTreeCenterAltitude", 0.), n("g_fLeavesAltitude", 0.)); [centre, if (centre - low).abs() < 1e-3 { 1e-3 } else { centre - low }, n("g_hMoveFreq", 0.), n("g_hMoveScale", 0.)] } else { v("g_vecClosedupDetailedMapParams", [1., 1., 1., 0.]) }, tint: [t[0], t[1], t[2]],
                spec: ["g_hSpecularPower", "g_hSecondSpecularIntensity", "g_hSecondSpecularPower"].map(|k| n(k, 0.)), shine: n("g_hSpecularIntensity", 1.), fade: ["g_fadeDistanceMin", "g_fadeDistanceMax"].map(|k| n(k, 0.)), push: if m.path.contains("zbias") { 1e-5 } else { 0. }, height: !0, lines2: Some(m.texture(SLOTS[2])).filter(|u| *u != 0).and_then(|u| tex.get(&!u).or_else(|| tex.get(&u))).copied().unwrap_or(!0), filters: sampler(m.filter(0).0) | sampler(m.filter(1).0) << 8, sharper: m.filter(0).1, map: maps.of(m).0, kinds: maps.of(m).1, often: maps.of(m).2, ..Material::default() }
        }).collect();
        let above = ABOVE.map(|u| tex.get(&u).copied().unwrap_or(!0)); let materials: Vec<Material> = materials.into_iter().map(|m| if m.flags & ABOVE_ > 0 { Material { lines2: above[0], filters: above[1], ..m } } else { m }).collect();
        let mirrored = |own: &dyn Fn(&crate::map::Material) -> bool| map.materials.iter().find(|m| own(m)).and_then(|m| map.textures.get(&m.texture("g_texCubeMap")).copied()).map(|e| -> Res<Image> { let (w, h, px) = sides(&map.texture(e)?)?; Ok(Image::picture(w, h, &px, SRGB8, false)?) }).transpose();
        let cube = mirrored(&|m| m.window)?; let clouds = mirrored(&|m| m.wet() && map.textures.contains_key(&m.texture("g_texCubeMap")))?; let materials: Vec<Material> = materials.into_iter().zip(&map.materials).map(|(mut m, q)| { if let (true, Some(c)) = (q.wet(), &clouds) { m.tex[4] = c.tex; } m }).collect(); // what the water mirrors lies where others have their fine pattern
        let kinds: Arc<Vec<Kind>> = Arc::new(materials.iter().zip(&map.materials).map(|(m, q)| Kind { layer: if m.flags & BLEND > 0 { 2 } else { (m.flags & TWO > 0) as u8 }, leaf: m.flags & LEAF > 0, deck: m.light == light::OPEN_SKY, decal: m.flags & BLEND > 0 && (q.path.contains("decal") || q.path.contains("stain")), push: m.push > 0. }).collect());

        let own = map.materials.iter().map(|m| SLOT.map(|i| { let u = m.slot(i); (u, if let (4, true, Some(c)) = (i, m.wet(), &clouds) { c.tex } else { tex.get(&u).copied().unwrap_or(!0) }) })).collect();

        tell(true, 0.);
        pictures.extend(clouds); pictures.extend(maps.pictures);
        // the plain shapes of the whole city, in one buffer. Places in the list of pieces: n for the full detail, 2n for these, the car
        let rays = g.ray; let baked = jobs::all(n * 2, |i| map.plain(i / 2, if i % 2 == 0 { Shells::Always } else { Shells::Far }).map(|m| bake(m, &kinds, rays))).into_iter().collect::<Res<Vec<_>>>()?; let all = Buffer::new(baked.iter().map(|b| b.data.len() as u64).sum())?; tell(true, 0.4);
        let (pieces, lit_buf, mats) = (Buffer::new(((n + CARS) * 3 + 1 + n + WRECKS + GUESTS) as u64 * size_of::<Entry>() as u64)?, Buffer::new(size_of_val(&lit[..]) as u64)?, Buffer::new(size_of_val(&materials[..]) as u64)?); g.write(&lit_buf, 0, bytes(&lit)); g.write(&mats, 0, bytes(&materials));
        let (mut at, mut entries, mut plain) = (0, vec![Entry::default(); (n + CARS) * 3 + 1], vec![]);
        for (i, b) in baked.into_iter().enumerate() { let mut p = b.piece; (p.buf, p.base) = (all.buf, all.at); p.at = at; p.split = p.split.map(|s| s + at); g.breathe()?; g.write(&all, at, &b.data); entries[n + i] = p.entry(all.at, i / 2); at += b.data.len() as u64; plain.push(p); }
        let b = bake(around, &kinds, false); let hills = Buffer::new(b.data.len() as u64)?; g.write(&hills, 0, &b.data); let mut around = b.piece; (around.buf, around.base) = (hills.buf, hills.at); entries[(n + CARS) * 3] = around.entry(hills.at, n + 1); g.write(&pieces, 0, bytes(&entries)); g.wait(); if g.ray { 
            // in portions of a few ms: in one piece it held the card for 260 ms, and the loading screen with it
            let (each, mut sent) = (at / 48 + 1, 0); for p in &mut plain { p.build(all.at)?; if p.at > sent + each { sent = p.at; g.flush()?; tell(true, 0.4 + 0.5 * sent as f64 / at as f64); } } g.wait(); Accel::press(&mut plain.iter_mut().filter_map(|p| p.accel.as_mut()).collect::<Vec<_>>())?; }
        let mut plain = plain.into_iter(); let cells: Vec<Cell> = map.cells.iter().map(|c| Cell { min: c.min, plain: [plain.next().unwrap(), plain.next().unwrap()], near: Near::None }).collect();
        let at = cells.iter().enumerate().map(|(i, c)| (cell_key(c.min[0] + 1., c.min[1] + 1.), i)).collect(); let (send, back) = channel(); let (vs, fs) = (spv!("city.vert"), spv!("city.frag")); let [solid, clear] = looks();
        // the street lamps for the night, in squares of 32 m: for each square where its list starts, the lists of all that reach it, then the places
        let list_ = map.lamps()?; let heads = list_.clone(); const N: usize = 320; let mut squares: Vec<Vec<u32>> = vec![vec![]; N * N]; for (i, p) in list_.iter().enumerate() { let at = |x: f32, d: f32| ((x + d) / 32.).floor() as i32 + 160; for z in at(p[2], -30.)..=at(p[2], 30.) { for x in at(p[0], -30.)..=at(p[0], 30.) { if (0..N as i32).contains(&x) && (0..N as i32).contains(&z) { squares[z as usize * N + x as usize].push(i as u32); } } } }
        let mut words: Vec<u32> = vec![]; let mut from = (N * N + 1) as u32; for s in &squares { words.push(from); from += s.len() as u32; } words.push(from); words.extend(squares.iter().flatten()); let lamps_at = words.len() as u32; words.extend(list_.iter().flatten().map(|x| x.to_bits())); let lamps = Buffer::new(words.len() as u64 * 4)?; g.write(&lamps, 0, bytes(&words)); g.wait();
        let sea_id = map.materials.iter().position(|m| m.path.starts_with("water/lowpolysea")).unwrap_or(0) as u32;
        Ok(City { partner: None, tone: above[0], reach: REACH, cast: { let own = |fs| g.graphics(&Look { vs: spv!("cast.vert"), fs, cull: false, ..Look::default() }); [own(spv!("cast.frag.solid"))?, own(spv!("cast.frag"))?] }, press: None, loosened: vec![], wrecks: (0..WRECKS + GUESTS).map(|_| None).collect(), held: vec![], fresh: vec![], heads, beat: 0, rooms: !0, lamps, lamps_at, lamps_n: list_.len() as u32, sea_id, glow: g.graphics(&Look { vs: spv!("glow.vert"), fs: spv!("glow.frag"), colours: &[HALF], cull: false, blend: true, write: false, strip: true, ..Look::default() })?, cube, solid: g.graphics(&solid)?, whole: g.graphics(&Look { vs: spv!("city.vert.whole"), fs: spv!("city.frag.whole"), colours: &PARTS, ..Look::default() })?, holes: g.graphics(&Look { vs, fs, colours: &PARTS, cull: false, ..Look::default() })?, clear: g.graphics(&clear)?,
            heights: map.materials.iter().find(|m| m.atlas()).and_then(|m| map.textures.get(&m.texture("g_texDiffuseMap")).copied()).map(|e| { let map = map.clone(); std::thread::spawn(move || relief::heights(&map.texture(e)?)) }), list: materials, own, srgb, fine: None, large: false, cells, at, map, jobs, send, back, asked: 0, kinds, pieces, lit: lit_buf, materials: mats, around, _around: hills, _plain: all, _pictures: pictures })
    }
    pub fn map(&self) -> Arc<Map> { self.map.clone() }
    pub fn about(&self) -> String {
        let near: Vec<&Piece> = self.cells.iter().filter_map(|c| if let Near::Ready(_, p, _) = &c.near { Some(p) } else { None }).collect(); let tri = |p: &mut dyn Iterator<Item = &Piece>| thousands(p.flat_map(|p| &p.draws).map(|d| d.count as usize / 3).sum());
        format!("The whole city: {} cells of 512 m\nIn full detail now: {} cells, {} triangles\nPlain shapes for the distance: {} triangles", self.cells.len(), near.len(), tri(&mut near.iter().copied()), tri(&mut self.cells.iter().flat_map(|c| &c.plain)))
    }
    /// Whose light map is for a car here; behind the last cell there is one with full light. The maps describe the street, and the game lights its flyovers without them
    pub fn light_at(&self, p: V3) -> u32 { if self.cells.iter().any(|c| matches!(&c.near, Near::Ready(_, q, _) if q.deck(p))) { self.cells.len() as u32 } else { self.cell_at(p[0], p[2]) } }
    /// Number of the cell a place is in; behind the last one there is one with nothing in it
    pub fn cell_at(&self, x: f64, z: f64) -> u32 { self.at.get(&cell_key(x, z)).copied().unwrap_or(self.cells.len()) as u32 }
    /// Place of the car in the list of pieces
    pub fn car(&self) -> u32 { self.cells.len() as u32 * 3 }
    /// The lamps themselves, at night
    pub fn glow(&self, f: u64) { let g = gpu(); g.bind(&self.glow); g.push(&[f, self.lamps.at + self.lamps_at as u64 * 4]); g.draw(4, self.lamps_n); }
    pub fn set_car(&self, e: &[Entry]) { gpu().wait(); gpu().write(&self.pieces, self.car() as u64 * size_of::<Entry>() as u64, bytes(e)); gpu().wait(); }
    /// The same for another car or somebody on foot, number k from 0. Its materials begin at 64 (k + 1) in the frame's list
    pub fn set_other(&self, k: usize, e: &[Entry]) { let e: Vec<Entry> = e.iter().take(PIECES).map(|e| Entry { car: 1 + 64 * (k as u32 + 1), ..*e }).collect(); gpu().wait(); gpu().write(&self.pieces, self.other(k) as u64 * size_of::<Entry>() as u64, bytes(&e)); gpu().wait(); }
    pub fn other(&self, k: usize) -> u32 { self.car() + ((k + 1) * PIECES) as u32 }
    pub fn fill(&self, f: &mut crate::render::Frame) { f.pieces = self.pieces.at; f.cells = self.lit.at; f.materials = self.materials.at; f.rooms = self.rooms; (f.lamps, f.lamps_at, f.sea_id) = (self.lamps.at, self.lamps_at, self.sea_id); f.cube = self.cube.as_ref().map_or(!0, |c| c.tex); }

    /// Distance to a cell, 0 inside
    fn far(&self, i: usize, eye: V3) -> f64 { let c = &self.cells[i].min; let d = |k: usize| (c[k] - eye[k * 2]).max(eye[k * 2] - c[k] - CELL).max(0.); d(0).hypot(d(1)) }
    // Streaming and prop lifetime follow both players. Visibility and LOD still use the current eye.
    fn nearest(&self, i: usize, eye: V3) -> f64 {
        let d = self.far(i, eye);
        self.partner.map_or(d, |other| d.min(self.far(i, other)))
    }
    /// Every frame: asks for the cells that came close, sends a bit of what was read, throws away what is far behind
    pub fn stream(&mut self, eye: V3) -> Res<()> { if self.heights.as_ref().is_some_and(|h| h.is_finished()) { self.raise()?; } self.ask(eye); while let Ok((i, b)) = self.back.try_recv() { self.take(i, b)?; } self.send(PER_FRAME)?; self.tidy() }
    /// The ray structures of new cells give back the room they did not need, a few frames later. A cell that was read anew in the meantime waits for the next round
    fn tidy(&mut self) -> Res<()> {
        if !gpu().ray { return Ok(()); } if let Some(all) = &self.press {
            /* a wrong size leaves holes in the city for the rays (2026-12-28) or stops the card (2027-01-01, compare/split_card.py): `sizes` itself waits long enough */ let Some(sizes) = Accel::sizes(all.len(), 0) else { return Ok(()) }; let all = self.press.take().unwrap();
            for (i, s) in all.into_iter().zip(sizes) { if self.loosened.contains(&i) { continue; } if let Near::Ready(_, p, _) = &mut self.cells[i].near { if let Some(a) = &mut p.accel { *a = a.pressed(s)?; } } } gpu().wait(); return Ok(());
        }
        let all: Vec<usize> = self.loosened.drain(..).filter(|&i| matches!(&self.cells[i].near, Near::Ready(_, p, _) if p.accel.is_some())).take(Accel::PRESS).collect(); if all.is_empty() { return Ok(()); }
        Accel::measure(&all.iter().filter_map(|&i| if let Near::Ready(_, p, _) = &self.cells[i].near { p.accel.as_ref() } else { None }).collect::<Vec<_>>(), 0); self.press = Some(all); Ok(())
    }
    /// Waits until everything closer than this is there. For the start and for jumps to another place
    pub fn settle(&mut self, eye: V3, reach: f64) -> Res<()> {
        if reach > self.reach { self.raise()?; }
        self.stream(eye)?; while (0..self.cells.len()).any(|i| self.nearest(i, eye) < reach.min(self.reach) && !matches!(self.cells[i].near, Near::Ready(..))) { if self.asked > 0 { let Ok((i, b)) = self.back.recv() else { break }; self.take(i, b)?; } self.send(usize::MAX)?; self.ask(eye); } Ok(())
    }
    /// The squares the game itself would hold now. Things broken in one that drops out stand again: the game keeps what is broken only as long as the square (`Driver.exe` 0x5A4830, 0x5A2F50, 0x582C70)
    pub fn hold(&mut self, eye: V3) -> Vec<usize> { let far: Vec<f64> = (0..self.cells.len()).map(|i| self.nearest(i, eye)).collect(); hold(&mut self.held, &far) }
    fn ask(&mut self, eye: V3) {
        for i in 0..self.cells.len() { if matches!(self.cells[i].near, Near::Ready(..)) && self.nearest(i, eye) > self.reach + KEEP { self.cells[i].near = Near::None; } }
        while self.asked < 6 {
            let next = (0..self.cells.len()).filter(|&i| matches!(self.cells[i].near, Near::None)).map(|i| (self.nearest(i, eye), i)).filter(|q| q.0 < self.reach).min_by(|a, b| a.0.total_cmp(&b.0)); let Some((_, i)) = next else { return }; self.cells[i].near = Near::Asked; self.asked += 1;
            let (map, send, kinds, rays) = (self.map.clone(), self.send.clone(), self.kinds.clone(), gpu().ray); self.jobs.add(move || { let m = map.parted(i).unwrap_or_else(|e| { crate::log!("{e}"); Default::default() }); let _ = send.send((i, both(m, &kinds, rays))); });
        }
    }
    fn take(&mut self, i: usize, b: Baked) -> Res<()> { self.asked -= 1; let to = Buffer::new(b.data.len() as u64)?; self.cells[i].near = Near::Sending(b, to, 0); Ok(()) }
    fn send(&mut self, mut room: usize) -> Res<()> {
        let g = gpu(); let calm = room == usize::MAX; let mut any = false; let loose = (self.cells.len() + CARS) * 3 + 1;
        for (i, c) in self.cells.iter_mut().enumerate() {
            let Near::Sending(b, to, done) = &mut c.near else { continue }; if room == 0 { break; }
            while *done < b.data.len() && room > 0 { if calm { g.breathe()?; } if !any { g.wait(); any = true; } let n = (b.data.len() - *done).min(room).min(8 << 20); g.write(to, *done as u64, &b.data[*done..*done + n]); *done += n; room -= n; }
            if *done == b.data.len() { let Near::Sending(mut b, to, _) = std::mem::replace(&mut c.near, Near::None) else { unreachable!() }; let mut p = b.piece; (p.buf, p.base) = (to.buf, to.at); g.write(&self.pieces, (i * size_of::<Entry>()) as u64, bytes(&[p.entry(to.at, i)])); if let Some(l) = &b.loose { g.write(&self.pieces, (loose + i) as u64 * size_of::<Entry>() as u64, bytes(&[l.piece.entry(to.at, i)])); } if g.ray { g.wait(); p.build(to.at)?; if let Some(l) = &mut b.loose { l.piece.build(to.at)?; } } if let Some(l) = &mut b.loose { (l.piece.buf, l.piece.base) = (to.buf, to.at); } self.fresh.push(i); if !self.loosened.contains(&i) { self.loosened.push(i); } c.near = Near::Ready(to, p, b.loose); }
        }
        if any { g.wait(); } Ok(())
    }

    /// Every frame: the game's own textures or the larger ones from hd.py. Those come a bit at a time, each is used as soon as all of it is there. all: wait for them
    pub fn larger(&mut self, on: bool, all: bool) -> Res<()> {
        let mut dress = on != self.large; self.large = on; let g = gpu();
        if on && self.fine.is_none() {
            let (send, back) = sync_channel(4); self.fine = Some(Fine { back, now: None, tex: HashMap::new() });
            if let Some(dir) = hd::wanted() { let mut want: Vec<Uid> = self.srgb.keys().copied().collect(); want.sort(); std::thread::spawn(move || for u in want { if crate::mods::texture(u).is_some() { continue; } if let Some(d) = hd::ours(&dir, u) { if send.send((u, d)).is_err() { return; } } }); }
        }
        if let Some(f) = self.fine.as_mut().filter(|_| on) { let mut room = LARGE; loop {
            if f.now.is_none() { let next = if all { f.back.recv().ok() } else { f.back.try_recv().ok() }; let Some((u, d)) = next else { break }; f.now = Slow::new(d, self.srgb[&u]).unwrap_or_else(|e| { crate::log!("{e}"); None }).map(|s| (u, s)); }
            if let Some((_, s)) = &mut f.now { if all { g.breathe()?; room = LARGE; } if s.go(&mut room) { let (u, s) = f.now.take().unwrap(); f.tex.insert(u, s.image.tex); self._pictures.push(s.image); dress = true; } else if !all { break; } }
        } }
        if dress { let f = self.fine.as_ref().filter(|_| on); for (m, own) in self.list.iter_mut().zip(&self.own) { m.tex = own.map(|(u, t)| f.and_then(|f| f.tex.get(&u)).copied().unwrap_or(t)); } g.wait(); g.write(&self.materials, 0, bytes(&self.list)); g.wait(); }
        Ok(())
    }
    /// The relief of the walls is worked out after the start; here it gets into the materials
    fn raise(&mut self) -> Res<()> {
        let Some(h) = self.heights.take() else { return Ok(()) }; let h = h.join().map_err(|_| "The relief of the walls could not be made")??; let g = gpu(); g.breathe()?; let i = relief::picture(&h.0)?; let r = Image::still(32, 32, 1, 1, R8)?; r.send(&h.1, &[0], [0, 0, 32, 32, 1]); self.rooms = r.tex; self._pictures.push(r); for m in &mut self.list { if m.flags & ATLAS > 0 { m.height = i.tex; } } self._pictures.push(i);
        g.wait(); g.write(&self.materials, 0, bytes(&self.list)); g.wait(); Ok(())
    }
    /// The city for the rays: the same pieces as for drawing, but everywhere
    /// close: only what is so near this place; enough where rays only make shadows, which reach 425 m
    pub fn stand(&self, close: Option<V3>, all: &mut Vec<Stand>) {
        let n = self.cells.len(); let mut put = |id: usize, p: &Piece| if let Some(a) = &p.accel { all.push(Stand { m: [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.], id: id as u32, mask: 1, at: a.at }); };
        for (i, c) in self.cells.iter().enumerate() { if close.is_some_and(|p| self.far(i, p) > 700.) { continue; } match &c.near { Near::Ready(_, p, l) => { put(i, p); if let Some(l) = l { put(self.loose(i), &l.piece); } } _ => put(n + i * 2 + 1, &c.plain[1]) } put(n + i * 2, &c.plain[0]); }
        for (k, w) in self.wrecks.iter().enumerate() { if let Some(w) = w { if close.is_none_or(|p| self.far(w.cell, p) <= 700.) { put(self.loose(n) + k, &w.loose.piece); } } }
    }
    /// Place of the loose things of a cell in the list of pieces
    fn loose(&self, i: usize) -> usize { (self.cells.len() + CARS) * 3 + 1 + i }
    /// Every frame, after `stream`: things that were knocked over get to where they are now. A street lamp goes out, and is lit again when its cell is read anew
    pub fn shove(&mut self, all: &[crate::props::Moved], spots: &[crate::map::Spot]) -> Res<()> {
        let g = gpu(); self.beat += 1; let mut any = false; let lamp = |i: usize, v: [f32; 3]| g.write(&self.lamps, (self.lamps_at as usize + i * 3) as u64 * 4, bytes(&v));
        for &i in &self.fresh { let c = self.cells[i].min; for (k, h) in self.heads.iter().enumerate() { if cell_key(h[0] as f64, h[2] as f64) == cell_key(c[0] + 1., c[1] + 1.) { if !any { g.wait(); any = true; } lamp(k, *h); } } } let mut out: Vec<usize> = vec![];
        for w in &mut self.wrecks[..WRECKS] { if w.as_ref().is_some_and(|w| self.fresh.contains(&w.cell) || !matches!(self.cells[w.cell].near, Near::Ready(..))) { if !any { g.wait(); any = true; } *w = None; } }
        for m in all {
            if m.bit > 0 { continue; }
            let Near::Ready(buf, _, Some(l)) = &mut self.cells[m.cell].near else { continue }; if !any { g.wait(); any = true; } if !l.chunks.is_empty() { for c in &mut l.chunks { c.lo = c.lo.map(|x| x - FLY as f32); c.hi = c.hi.map(|x| x + FLY as f32); } g.write(buf, l.piece.split[2], bytes(&l.chunks)); l.chunks = vec![]; } l.stale = true; if m.rests { out.push(m.cell); }
            for s in l.spans.iter().filter(|s| s.0 == m.n) { let (a, b) = (s.1 as usize * 32, (s.1 + s.2) as usize * 32); g.write(buf, l.piece.at + a as u64, &placed(&l.points[a..b], m)); }
            if m.hidden || m.from[1] - m.at[1] > 1.5 || m.turn[1][1] < 0.8 { for (k, h) in self.heads.iter().enumerate() { let d = [h[0] as f64 - m.from[0], h[2] as f64 - m.from[2]]; if d[0].hypot(d[1]) < 2.2 && (h[1] as f64 - m.from[1]).abs() < 9. { lamp(k, [h[0], -9999., h[2]]); } } }
            else if m.rests && len(sub(m.at, m.from)) < 1e-3 { for (k, h) in self.heads.iter().enumerate() { let d = [h[0] as f64 - m.from[0], h[2] as f64 - m.from[2]]; if d[0].hypot(d[1]) < 2.2 && (h[1] as f64 - m.from[1]).abs() < 9. { lamp(k, *h); } } } // stands again: its light too
        }
        for m in all.iter().filter(|m| m.bit > 0) { if !any { g.wait(); any = true; } self.strew(m, &spots[m.spot as usize], false)?; }
        if any { g.wait(); } if !g.ray { return Ok(()); } let mut built = false; // the rays: every other frame while something moves
        for (i, c) in self.cells.iter_mut().enumerate() { if let Near::Ready(buf, _, Some(l)) = &mut c.near { if l.stale && (self.beat % 2 == 0 || out.contains(&i)) { l.stale = false; l.piece.build(buf.at)?; built = true; } } }
        for w in self.wrecks.iter_mut().flatten() { if w.loose.stale && self.beat % 2 == 0 { w.loose.stale = false; w.loose.piece.build(w.buf.at)?; built = true; } }
        if built { g.wait(); } Ok(())
    }
    /// The things of a cutscene get to where they are now
    pub fn furnish(&mut self, all: &[crate::props::Moved], spots: &[crate::map::Spot]) -> Res<()> {
        if all.is_empty() { return Ok(()); } let g = gpu(); g.wait(); for m in all { self.strew(m, &spots[m.spot as usize], true)?; } g.wait(); if !g.ray { return Ok(()); }
        for w in self.wrecks[WRECKS..].iter_mut().flatten() { if w.loose.stale { w.loose.stale = false; w.loose.piece.build(w.buf.at)?; } } g.wait(); Ok(())
    }
    /// The cutscene is over
    pub fn bare(&mut self) { if self.wrecks[WRECKS..].iter().any(|w| w.is_some()) { gpu().wait(); for w in &mut self.wrecks[WRECKS..] { *w = None; } } }
    /// The picture of a thing's pieces, none of them to be seen yet
    fn wrecked(&self, k: usize, m: &crate::props::Moved, s: &crate::map::Spot) -> Res<Option<Wreck>> {
        let g = gpu(); let b = both((Mesh::default(), self.map.wreck(s, k >= WRECKS)?), &self.kinds, g.ray); let Some(mut l) = b.loose else { return Ok(None) }; let buf = Buffer::new(b.data.len() as u64)?; (l.piece.buf, l.piece.base) = (buf.buf, buf.at);
        for c in &mut l.chunks { c.lo = c.lo.map(|x| x - FLY as f32); c.hi = c.hi.map(|x| x + FLY as f32); } let mut data = b.data; let at = l.piece.split[2] as usize; data[at..][..size_of_val(&l.chunks[..])].copy_from_slice(bytes(&l.chunks)); l.chunks = vec![]; let from = l.piece.at as usize; for v in data[from..from + l.points.len()].chunks_exact_mut(32) { v[..12].copy_from_slice(bytes(&f3(m.from))); }
        g.write(&buf, 0, &data); g.write(&self.pieces, (self.loose(self.cells.len()) + k) as u64 * size_of::<Entry>() as u64, bytes(&[l.piece.entry(buf.at, if k < WRECKS { m.cell } else { self.light_at(m.from) as usize })])); l.stale = true; if g.ray { g.wait(); l.piece.build(buf.at)?; } Ok(Some(Wreck { spot: m.spot, cell: m.cell, buf, loose: l, seen: vec![false; s.bits.len() + (k >= WRECKS) as usize] }))
    }
    /// A piece of a broken thing to its place. The first one of a thing makes the picture of all of them; when none is left it goes away
    fn strew(&mut self, m: &crate::props::Moved, s: &crate::map::Spot, guest: bool) -> Res<()> {
        let g = gpu(); let room = if guest { WRECKS..WRECKS + GUESTS } else { 0..WRECKS }; let from = room.start; if !guest && !matches!(self.cells[m.cell].near, Near::Ready(..)) { return Ok(()); }
        let k = match self.wrecks[room.clone()].iter().position(|w| w.as_ref().is_some_and(|w| w.spot == m.spot)) { Some(k) => k + from, None => {
            if m.hidden { return Ok(()); } let Some(k) = self.wrecks[room].iter().position(|w| w.is_none()).map(|k| k + from) else { return Ok(()) };
            self.wrecks[k] = self.wrecked(k, m, s)?; if self.wrecks[k].is_none() { return Ok(()); } k
        } };
        let w = self.wrecks[k].as_mut().unwrap(); w.loose.stale = true; if let Some(q) = w.seen.get_mut(m.bit - 1) { *q = !m.hidden; }
        for q in w.loose.spans.iter().filter(|q| q.0 as usize + 1 == m.bit) { let (a, b) = (q.1 as usize * 32, (q.1 + q.2) as usize * 32); g.write(&w.buf, w.loose.piece.at + a as u64, &placed(&w.loose.points[a..b], m)); }
        if !w.seen.contains(&true) { self.wrecks[k] = None; } Ok(())
    }
    /// Pieces of the city that are seen, the closest first, with their places in the list
    fn seen(&self, c: &Cam, around: bool) -> View<'_> {
        let planes = Planes::new(c); let eye = c.eye;
        let n = self.cells.len(); let mut all = Vec::with_capacity(n);
        for (i, c) in self.cells.iter().enumerate() { let far = self.far(i, eye); if let Near::Ready(_, _, Some(l)) = &c.near { if planes.see(&l.piece.min, &l.piece.max) { all.push((far + 0.5, self.loose(i) as u32, &l.piece)); } } let near = match &c.near { Near::Ready(_, p, _) => (i, p), _ => (n + i * 2 + 1, &c.plain[1]) }; for (k, p) in [near, (n + i * 2, &c.plain[0])] { if !p.draws.is_empty() && planes.see(&p.min, &p.max) { all.push((far, k as u32, p)); } } }
        for (k, w) in self.wrecks.iter().enumerate() { if let Some(w) = w { if planes.see(&w.loose.piece.min, &w.loose.piece.max) { all.push((self.far(w.cell, eye) + 0.6, (self.loose(n) + k) as u32, &w.loose.piece)); } } }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let city = all.len();
        if around { all.push((f64::MAX, ((n + CARS) * 3) as u32, &self.around)); }
        View { planes, pieces: all, city }
    }
    /// The pieces for `sift` and `sifted`: everything solid
    pub fn view(&self, c: &Cam) -> View<'_> { self.seen(c, true) }
    /// Before each of the two rounds of `sifted`: the graphics card looks which chunks are seen. hiz: see `Cull::chunks`
    pub fn sift(&self, cull: &Cull, v: &View, f: u64, hiz: u32) { cull.chunks(v.pieces.iter().filter(|q| q.2.cuts != [0; 2]).map(|(_, _, p)| (p.base + p.split[2], p.base + p.commands(hiz != !0), p.base + p.counts(hiz != !0), p.cuts[0] + p.cuts[1])), f, hiz); }
    /// The pieces that throw a shadow into one of the sun's maps
    pub fn sunlit(&self, c: &Cam) -> View<'_> { self.seen(c, false) }
    /// Draws them there. sifted: `sift` with `cull::ALL` has been over them
    pub fn cast(&self, v: &View, f: u64, sifted: bool) {
        let g = gpu(); let planes = &v.planes; for (kind, pipe) in self.cast.iter().enumerate() { g.bind(pipe); for (_, k, p) in &v.pieces { if p.cuts[kind] == 0 { continue; } g.push(&Go { f, piece: *k, pad: 0 }); g.index(p.buf, p.split[0]);
            if sifted { p.list(kind, true); } else { for i in if kind == 0 { 0..p.solid } else { p.solid..p.solid + p.holes } { if planes.see(&p.boxes[i].0, &p.boxes[i].1) { let d = &p.draws[i]; g.draw_indexed(d.count, d.first, i as u32); } } }
        } }
    }
    /// Everything solid that `sift` has left
    /// plain: where the camera is, only in the light of the original game
    pub fn sifted(&self, v: &View, f: u64, second: bool, plain: Option<V3>) {
        let g = gpu();
        for (kind, pipe) in [&self.solid, &self.holes].into_iter().enumerate() { let mut on = None; for (_, k, p) in v.pieces.iter().filter(|q| q.2.cuts[kind] > 0) {
            let near = kind == 0 && plain.is_some_and(|e| p.within(e, 8000.)); if on != Some(near) { g.bind(if near { &self.whole } else { pipe }); on = Some(near); }
            if near { let e = p.entry(p.base, 0); g.push(&Close { go: Go { f, piece: *k, pad: 0 }, verts: e.verts, draws: e.draws }); } else { g.push(&Go { f, piece: *k, pad: 0 }); } g.index(p.buf, p.split[0]); p.list(kind, second);
        } }
    }
    /// blend: false: everything solid; true: what is transparent, like marks on the walls. f: address of the frame's numbers
    /// Reuse the solid pass's order in reverse for glass, excluding the hills and sea around the city.
    pub fn draw(&self, v: &View, f: u64, blend: bool) {
        let g = gpu(); let planes = &v.planes; let seen = if blend { &v.pieces[..v.city] } else { &v.pieces[..] };
        for (kind, pipe) in [(0, &self.solid), (1, &self.holes), (2, &self.clear)] {
            if (kind == 2) != blend { continue; } g.bind(pipe);
            for j in 0..seen.len() {
                let (_, k, p) = &seen[if blend { seen.len() - 1 - j } else { j }]; let range = match kind { 0 => 0..p.solid, 1 => p.solid..p.solid + p.holes, _ => p.solid + p.holes..p.draws.len() }; if range.is_empty() { continue; }
                g.push(&Go { f, piece: *k, pad: 0 }); g.index(p.buf, p.split[0]); for i in range { if planes.see(&p.boxes[i].0, &p.boxes[i].1) { let d = &p.draws[i]; g.draw_indexed(d.count, d.first, i as u32); } }
            }
        }
    }
}
/// Pieces of the city on the screen, the closest first
pub struct View<'a> { planes: Planes, pieces: Vec<(f64, u32, &'a Piece)>, city: usize }
impl Piece {
    fn commands(&self, second: bool) -> u64 { let n = (self.cuts[0] + self.cuts[1]) as u64; self.split[2] + n * (CHUNK + second as u64 * CMD) }
    /// Is all of it closer than this, seen from above
    fn within(&self, eye: V3, far: f64) -> bool { let d = |k: usize| (eye[k] - self.min[k]).abs().max((eye[k] - self.max[k]).abs()); d(0).hypot(d(2)) < far }
    fn counts(&self, second: bool) -> u64 { let n = self.cuts[0] + self.cuts[1]; self.split[2] + n as u64 * (CHUNK + 2 * CMD) + second as u64 * n.div_ceil(cull::GROUP) as u64 * 4 }
    /// What `sift` has left of the draws without (0) or with holes (1)
    fn list(&self, kind: usize, second: bool) {
        let g = gpu(); let (from, n) = (kind * self.cuts[0], self.cuts[kind]); let at = self.commands(second) + from as u64 * CMD; if !g.counted { g.draw_list(self.buf, at, n as u32, CMD as u32); return; }
        for i in 0..n.div_ceil(cull::GROUP) { g.draw_counted(self.buf, at + (i * cull::GROUP) as u64 * CMD, self.counts(second) + (from / cull::GROUP + i) as u64 * 4, (n - i * cull::GROUP).min(cull::GROUP) as u32, CMD as u32); }
    }
    /// For the rays: everything, also wires and wire fences, except marks on the walls. The number of a shape is the number of the draw
    fn build(&mut self, buf: u64) -> Res<()> {
        let n = self.draws.len(); if n == 0 { return Ok(()); } let points = ((self.split[0] - self.at) / 32) as u32;
        let s: Vec<Shape> = (0..n).map(|i| { let d = &self.draws[i]; let solid = i < self.solid; match self.leaves[i] { l @ (0 | u64::MAX) => Shape { points: buf + self.at, stride: 32, last: points - 1, index: buf + self.split[0] + d.first as u64 * 4, count: if l == 0 { d.count } else { 0 }, solid }, l => Shape { points: buf + self.at + l, stride: 12, last: d.count - 1, index: 0, count: d.count, solid } } }).collect();
        self.accel = Some(Accel::shapes(&s, false)?); Ok(())
    }
    fn entry(&self, buf: u64, cell: usize) -> Entry { Entry { verts: buf + self.at, index: buf + self.split[0], draws: buf + self.split[1], cell: cell as u32, car: 0 } }
}
fn thousands(n: usize) -> String { let s = n.to_string(); s.bytes().enumerate().flat_map(|(i, c)| (i > 0 && (s.len() - i) % 3 == 0).then_some(',').into_iter().chain([c as char])).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_phone_without_rays_skips_the_second_set_of_leaves() {
        let kinds = [Kind { push: true, ..Kind::default() }, Kind::default(), Kind { layer: 1, leaf: true, ..Kind::default() }];
        let mesh = || Mesh {
            verts: vec![0; 3 * 32], index: [0, 1, 2].repeat(3),
            groups: (0..3).rev().map(|material| crate::map::Group { material, first: 3 * material, count: 3, min: [0.; 3], max: [1.; 3] }).collect(),
            ..Mesh::default()
        };
        let phone = bake(mesh(), &kinds, false); let full = bake(mesh(), &kinds, true);
        assert!(phone.piece.leaves.is_empty());
        assert_eq!(full.piece.leaves, [0, 0, phone.piece.split[2]]);
        assert_eq!(full.piece.split[2] - phone.piece.split[2], 3 * 12);
        assert_eq!(phone.piece.draws.iter().map(|d| (d.material, d.part)).collect::<Vec<_>>(), [(0, 1), (1, 0), (2, 0)]);
        let at = phone.piece.split[2] as usize;
        assert_eq!(phone.data[..at], full.data[..at]);
        assert_eq!(bytes(&phone.chunks), bytes(&full.chunks));
    }
    /// A drive straight on over a plain of squares: 18 are held, the ones around the car always, and a square drops out 0.8 to 1.1 km behind it, not sooner
    #[test] fn holds_as_the_game() {
        let at = |i: usize, p: f64| { let (x, z) = ((i % 21) as f64 * CELL - 10. * CELL, (i / 21) as f64 * CELL - 10. * CELL); let d = |a: f64, e: f64| (a - e).max(e - a - CELL).max(0.); d(x, p).hypot(d(z, 200.)) }; let mut held = vec![]; let mut out = 0;
        for k in 0..400 { let far: Vec<f64> = (0..441).map(|i| at(i, k as f64 * 10. - 2000.)).collect(); for i in hold(&mut held, &far) { out += 1; assert!((750. ..1200.).contains(&far[i]), "a square dropped out at {:.0} m", far[i]); } assert_eq!(held.len(), HELD); assert!((0..441).all(|i| far[i] > 500. || held.contains(&i))); }
        assert!(out > 20, "{out}"); let far = vec![0.; 5]; let mut few = vec![]; assert!(hold(&mut few, &far).is_empty() && few.len() == 5); // a small city: nothing ever drops out
    }
}
