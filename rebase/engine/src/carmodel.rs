//! Draws the car and its shadow. Shaders: car.vert, car.frag, surface.glsl; blob for the shadow of the original look. Lighting and material formulas: the game's shaders as described in
//! driversf-forza (MIT), research/paint-re.md, "ClearDay" constants. The sky in the reflections and the shadow under the car are mine.
use std::sync::Arc;
use crate::{cull::{Body, Cmd, Cull, CMD}, cars::{Rim, Bend, Car, Kind, Mask, Paint, Panel, NONE}, damage::{around, Part, Place}, city::{Draw, Entry}, collision::Land, gpu::*, hd::Slow, math::*, pack::{to_half, Dds, Res, Uid}, render::*, spv, vehicle::Vehicle};

/// How the car stands at the drawn moment, between two steps of the physics
#[derive(Clone)] pub struct Pose { pub part: f64, pub pos: V3, pub x: V3, pub y: V3, pub z: V3, pub steer: f64, pub wheels: Vec<[f64; 3]>, pub panels: Vec<Place> } // wheels: height, turn, how far the tyre is bent sideways

/// The same as CarMaterial in common.glsl
#[repr(C)] #[derive(Clone, Copy)] struct Material { tex: u32, prog: u32, packed: u32, inside: u32, spec: [f32; 4], reflect: [f32; 3], push: f32, base: [f32; 3], lamp: u32, shine: [f32; 4], sharp: [f32; 4], filters: u32, sharper: f32, c2: [f32; 3], cell: u32, c3: [f32; 3], marks: u32, paint: [f32; 4], coat: [f32; 4], soil: [f32; 4], grime: u32 }
/// solid: how many of the draws, the first ones, cannot be seen through. parts: the body, the wheels and the loose panels for the rays, with their lists of draws. shape, bend, glass: for each draw what is needed to dent it
pub struct Model { rim: Rim, /* see `glasses` */ glasses: [Option<[V3; 2]>; 3], gauges: Vec<crate::cars::Gauge>, data: Buffer, split: u64, materials: Vec<Material>, draws: Vec<Draw>, /* where the numbers of the points begin, and for each draw its part of them: whole, coarser, coarsest */ index: u64, lods: Vec<[(u32, u32); 3]>, solid: usize, cabin: Vec<bool>, shade: Option<Arc<Accel>>, /* the same simple body for drawing: where its corners are, how many */ simple: (u64, u32), parts: Vec<(u32, u64, Arc<Accel>)>, _textures: Arc<Vec<Image>>, /* their names in the files, that of the scratches last (0: none); the larger ones that came later; are they the larger ones */ uids: Arc<Vec<Uid>>, _finer: Arc<Vec<Image>>, fine: bool, pub paints: Vec<Paint>, pub paint: usize, pub bodies: usize, pub max: V3, min: V3, /* the player's: how dusty it is */ pub dust: f64, /* snow that lies on it (0.5: as much as while driving, 1.2: snowed under) and drops of water (0-1); below 0: as the weather has it */ pub snow: f64, pub drops: f64, low: f64, pub hub_y: f64, /* the headlights, worked out once (headlights) */ lamps: std::sync::OnceLock<Option<V3>>, hubs: Vec<V3>, /* how far a dented wheel arch took each wheel with it */ away: Vec<V3>, panels: Vec<Panel>, whole: Arc<Vec<Whole>>, shown: Vec<Part>, /* the next dents, worked out by another thread */ next: Option<std::sync::mpsc::Receiver<Dents>>, scratches: Option<Arc<Image>>, grime: Option<Arc<Image>> }
/// The larger textures of a car that is already on the road: read by a thread of their own, sent a bit in every picture, put on all at once
pub struct Finer { back: std::sync::mpsc::Receiver<(usize, Dds)>, now: Option<(usize, Slow)>, done: Vec<(usize, Image)> }
impl Finer {
    /// None: the car has them, or there are none
    pub fn new(m: &Model) -> Option<Finer> {
        let dir = crate::hd::wanted().filter(|_| !m.fine)?; let uids = m.uids.clone(); let (send, back) = std::sync::mpsc::sync_channel(2);
        std::thread::spawn(move || for (i, &u) in uids.iter().enumerate() { if u == 0 || crate::mods::texture(u).is_some() { continue; } if let Some(d) = crate::hd::ours(&dir, u).filter(|d| d.mips() > 1) { if send.send((i, d)).is_err() { return; } } });
        Some(Finer { back, now: None, done: vec![] })
    }
    /// True: they are on the car. all: wait until they are
    pub fn step(&mut self, m: &mut Model, all: bool) -> Res<bool> {
        use std::sync::mpsc::TryRecvError::*; let mut room = 4 << 20; let last = m.uids.len() - 1;
        loop {
            if self.now.is_none() { match if all { self.back.recv().map_err(|_| Disconnected) } else { self.back.try_recv() } { Ok((i, d)) => { self.now = Slow::new(d, i != last)?.map(|s| (i, s)); if self.now.is_none() { continue; } } Err(Empty) => return Ok(false), Err(Disconnected) => break } }
            if all { gpu().breathe()?; room = 4 << 20; } let (_, s) = self.now.as_mut().unwrap(); if s.go(&mut room) { let (i, s) = self.now.take().unwrap(); self.done.push((i, s.image)); } else if !all { return Ok(false); }
        }
        gpu().wait(); let mut new = vec![]; for (i, t) in self.done.drain(..) { if i == last { m.scratches = Some(Arc::new(t)); continue; } let old = m._textures[i].tex; for q in m.materials.iter_mut().filter(|q| q.tex == old) { q.tex = t.tex; } new.push(t); }
        m._finer = Arc::new(new); m.fine = true; Ok(true)
    }
}
/// The state of the panels, how far the wheels went, new points of the draws that changed
struct Dents { shown: Vec<Part>, away: Vec<V3>, new: Vec<(usize, Vec<u32>)> }
/// In the window dents may come a few pictures late, so that a blow does not stop the picture; films and tests wait for them
pub static LATER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn dents(whole: &[Whole], hubs: &[V3], now: Vec<Part>, before: &[Part], wide: f64) -> Dents {
    let changed: Vec<usize> = (0..whole.len()).filter(|&i| whole[i].touches(&now, before)).collect(); let new = crate::jobs::all(changed.len(), |j| whole[changed[j]].points(&now, wide)); let away = crate::jobs::all(hubs.len(), |i| arch(whole, hubs[i], &now, wide)); Dents { shown: now, away, new: changed.into_iter().zip(new).collect() }
}
/// Undamaged points of one draw. bend: empty for wheels
struct Whole { verts: Vec<f32>, bend: Vec<Bend>, glass: bool }
impl Whole {
    fn touches(&self, new: &[Part], old: &[Part]) -> bool { let mut last = (NONE, NONE); self.bend.iter().any(|b| { let now = (b.panel, b.bulb.0); if now == last { return false; } last = now; [now.0, now.1].iter().any(|p| new.get(*p as usize).zip(old.get(*p as usize)).is_some_and(|(a, b)| a.looks() != b.looks())) }) }
    /// As the shaders read them: position, normal, uv, uv of the scratches, sky light (8 bits) with the lamp (8, 0 when it is broken), the damage (8) and the scraped paint (8). The maths is the game's own vertex shader's (driversf-forza, research/damage.md)
    fn points(&self, parts: &[Part], wide: f64) -> Vec<u32> {
        let half = |a: f32, b: f32| to_half(a as f64) as u32 | (to_half(b as f64) as u32) << 16; let part = |x: f32| (x.clamp(0., 1.) * 255. + 0.5) as u32; let mut out = Vec::with_capacity(self.verts.len());
        for (i, v) in self.verts.chunks_exact(9).enumerate() {
            let (mut p, mut n, mut hurt, mut bare, mut lower, mut scratch, mut lamp) = ([v[0], v[1], v[2]], [v[3], v[4], v[5]], 0f32, 0f32, 0f32, [0f32; 2], 0);
            if let Some(b) = self.bend.get(i) {
                (scratch, lamp) = (b.scratch, b.lamp as u32); if parts.get(b.bulb.0 as usize).is_some_and(|q| q.dark(b.bulb.1 as f64 / wide)) || parts.get(b.part as usize).is_some_and(|q| q.state == crate::damage::state::OFF) { lamp = 0; }
                if let Some(q) = parts.get(b.panel as usize) { if self.glass { lower = q.crack as f32 * 0.25; } hurt = q.at(p[0] as f64 / wide) as f32; bare = q.bare(p[0] as f64 / wide) as f32; if hurt > 0. { p = std::array::from_fn(|k| p[k] + (b.to[k] - p[k]) * hurt); let (a, c) = (b.turn[0] + b.turn[2] * hurt, b.turn[1] + b.turn[3] * hurt); if b.turn != [0.; 4] { n = [a.sin() * c.sin(), a.cos(), a.sin() * c.cos()]; } } }
            }
            out.extend(p.map(f32::to_bits)); out.extend(n.map(f32::to_bits)); out.extend([half(v[6], v[7] + lower), half(scratch[0], scratch[1]), (v[8].clamp(0., 1.) * 255. + 0.5) as u32 | lamp << 8 | part(hurt) << 16 | part(bare) << 24]);
        }
        out
    }
}

/// How much coarser the two simpler shapes are [m]. A shape is used where this is less than a pixel
const COARSE: [f32; 2] = [0.03, 0.08];
/// A quick sum for the tables of points: the usual one of Rust guards against chosen keys and took most of the time of loading a car
#[derive(Default, Clone, Copy)] pub struct Quick(u64);
impl std::hash::Hasher for Quick {
    fn write(&mut self, b: &[u8]) { for c in b.chunks(8) { let mut w = [0; 8]; w[..c.len()].copy_from_slice(c); self.write_u64(u64::from_le_bytes(w)); } }
    fn write_u64(&mut self, x: u64) { self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517C_C1B7_2722_0A95); }
    fn finish(&self) -> u64 { self.0 ^ self.0 >> 32 }
}
pub type Table<K> = std::collections::HashMap<K, u32, std::hash::BuildHasherDefault<Quick>>;
/// The numbers of the points of one draw: equal points become one, and for the distance points that lie close together too. The points stay where they are, so a dent shows in every shape
/// v: 9 numbers a point. own: what else has to be equal; side: what may not be mixed even from afar (panel, bones). first: number of the first point
fn weave(v: &[u32], own: impl Fn(usize) -> [u32; 8], side: impl Fn(usize) -> u32, first: u32, index: &mut Vec<u32>) -> [(u32, u32); 3] {
    let n = v.len() / 9; let mut out = [(0, 0); 3]; let mut same: Table<([u32; 9], [u32; 8])> = Table::with_capacity_and_hasher(n, Default::default()); let whole: Vec<u32> = (0..n).map(|i| *same.entry((v[i * 9..][..9].try_into().unwrap(), own(i))).or_insert(i as u32)).collect();
    for (k, o) in out.iter_mut().enumerate() {
        let at = index.len() as u32; if k == 0 { index.extend(whole.iter().map(|i| i + first)); } else {
            let size = COARSE[k - 1]; let mut near: Table<([i32; 3], [i8; 3], [i32; 2], u32)> = Table::default(); let to: Vec<u32> = (0..n).map(|i| { if whole[i] != i as u32 { return 0; } let p = &v[i * 9..][..9]; let f = |j: usize| f32::from_bits(p[j]); let uv = [p[6] & 65535, p[6] >> 16].map(|h| (crate::pack::from_half(h as u16) as f32 * 16.).floor() as i32); *near.entry((std::array::from_fn(|j| (f(j) / size).floor() as i32), std::array::from_fn(|j| (f(3 + j) * 1.5).round() as i8), uv, side(i))).or_insert(i as u32) }).collect();
            for t in whole.chunks_exact(3) { let [a, b, c] = [0, 1, 2].map(|j| to[t[j] as usize]); if a != b && b != c && c != a { index.extend([a, b, c].map(|i| i + first)); } }
        }
        *o = (at, index.len() as u32 - at);
    }
    out
}

/// How far the body around a wheel is dented: the mean way of the points of its arch, along and across the car. Mine: whether the game moves the wheel is not known, but its arch goes back by up to a third of a metre, and a wheel left behind sticks out of the wing
fn arch(whole: &[Whole], hub: V3, parts: &[Part], wide: f64) -> V3 {
    let (mut sum, mut n) = ([0f64; 3], 0.);
    for w in whole.iter().filter(|w| !w.glass) { for (v, b) in w.verts.chunks_exact(9).zip(&w.bend) {
        let p = [v[0], v[1], v[2]].map(|x| x as f64); let (dy, dz) = (p[1] - hub[1], p[2] - hub[2]); let far = dy.hypot(dz); if dy < 0. || !(0.3..0.5).contains(&far) || (p[0] - hub[0]).abs() > 0.3 { continue; }
        let Some(q) = parts.get(b.panel as usize) else { continue }; let much = q.at(p[0] / wide); for k in 0..3 { sum[k] += (b.to[k] as f64 - p[k]) * much; } n += 1.;
    } }
    if n == 0. { return [0.; 3]; } [clamp(sum[0] / n, -0.15, 0.15), 0., clamp(sum[2] / n, -0.4, 0.4)]
}

/// The sheets of scratches and of dirt, which the cars share: each is on the card once, for as long as a car has it. Until 2027-01-01 every car unpacked and sent its own
static SHEETS: std::sync::Mutex<Vec<(Uid, std::sync::Weak<Image>)>> = std::sync::Mutex::new(vec![]);
fn shared(u: Uid) -> Option<Arc<Image>> { SHEETS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|s| s.0 == u).and_then(|s| s.1.upgrade()) }
fn share(u: Uid, i: &Arc<Image>) { let mut l = SHEETS.lock().unwrap_or_else(|e| e.into_inner()); l.retain(|s| s.0 != u && s.1.strong_count() > 0); l.push((u, Arc::downgrade(i))); }
/// What of a car is worked out without the card: textures that have to be unpacked, the draws, their points and the numbers of these. `Garage` readers do it ahead (`Car::ahead`), otherwise `Model::load` does
pub struct Ready { pictures: Vec<Option<crate::png::Image>>, rim: Option<Rim>, draws: Vec<Draw>, solid: usize, whole: Vec<Whole>, woven: Vec<(Vec<u32>, [(u32, u32); 3], Vec<u32>)> }
/// The materials as they are drawn, transparent ones last, with the number of their program
fn order(c: &Car) -> Vec<(u32, &crate::cars::Material)> { let mut order: Vec<_> = c.materials.iter().map(|m| (match m.kind { Kind::Paint => 0, Kind::Glass => 1, Kind::Decal => 3, _ => 2 }, m)).collect(); order.sort_by_key(|m| match m.0 { 3 => 1, 1 => 2, _ => 0 }); order }
impl Car { pub fn ahead(self) -> Car { let r = ready(&self); *self.ready.lock().unwrap_or_else(|e| e.into_inner()) = Some(r); self } }
fn ready(c: &Car) -> Ready {
    let pictures = c.textures.iter().map(|(u, t)| if t.mips() > 1 || crate::mods::texture(*u).is_some() { None } else { t.rgba().ok() }).collect();
    let (mut draws, mut solid, mut whole, mut first) = (vec![], 0, vec![], 0u32); let wheels = c.drive.wheels.len() as u32; let rim = c.rim(); let wide = (c.drive.max[0] - c.drive.min[0]) / 2.; // the parts: body, wheels, panels
    for (i, (prog, m)) in order(c).into_iter().enumerate() {
        for &(wheel, from, count) in &m.groups {
            let mut piles: Vec<(u32, Whole)> = vec![]; let new = || Whole { verts: vec![], bend: vec![], glass: prog == 1 };
            if wheel >= 0 { let mut w = new(); w.verts.extend(&m.verts[from as usize * 9..(from + count) as usize * 9]); piles.push((wheel as u32 + 1, w)); } else { let held = rim.as_ref().map(|r| r.own(&m.verts[..count as usize * 9])); for t in (0..count as usize).step_by(3) { // each loose panel on its own
                let b = Some(m.bend[t].part).filter(|b| *b != crate::cars::STILL).unwrap_or(NONE); let k = if b == NONE && held.as_ref().is_some_and(|h| h[t / 3]) { wheels + 1 + c.panels.len() as u32 } else if b == NONE { 0 } else if b >= crate::cars::NEEDLE { wheels + 2 + c.panels.len() as u32 + (b - crate::cars::NEEDLE) as u32 } else { wheels + 1 + b as u32 }; let j = piles.iter().position(|p| p.0 == k).unwrap_or_else(|| { piles.push((k, new())); piles.len() - 1 }); piles[j].1.verts.extend(&m.verts[t * 9..t * 9 + 27]); piles[j].1.bend.extend(&m.bend[t..t + 3]);
            } }
            for (part, w) in piles { draws.push(Draw { material: i as u32, first, part, count: w.verts.len() as u32 / 9 }); first += w.verts.len() as u32 / 9; whole.push(w); }
        }
        if prog == 0 || prog == 2 { solid = draws.len(); }
    }
    // the points and their numbers: every draw by itself, on four threads
    let turn = std::sync::atomic::AtomicUsize::new(0); let mut woven: Vec<_> = std::thread::scope(|s| { let work = || { let mut out = vec![]; loop { let k = turn.fetch_add(1, std::sync::atomic::Ordering::Relaxed); let Some(w) = whole.get(k) else { return out }; let v = w.points(&[], wide); let b = |i: usize| w.bend.get(i); let mut own = vec![];
        let l = weave(&v, |i| b(i).map_or([0; 8], |b| { let (p, t) = (b.to.map(f32::to_bits), b.turn.map(f32::to_bits)); [p[0], p[1], p[2], t[0], t[1], t[2], t[3], b.panel as u32] }), |i| b(i).map_or(0, |b| b.panel as u32), draws[k].first, &mut own); out.push((k, v, l, own)); } };
        let all: Vec<_> = (0..4).map(|_| s.spawn(work)).collect(); all.into_iter().flat_map(|t| t.join().expect("the points of a car")).collect() });
    woven.sort_by_key(|w| w.0); Ready { pictures, rim, draws, solid, whole, woven: woven.into_iter().map(|(_, v, l, own)| (v, l, own)).collect() }
}

impl Model {
    /// Colour of a paint, for the bits that a blow knocks off
    pub fn colour(&self, paint: usize) -> V3 { self.paints.get(paint).or(self.paints.first()).map_or([0.2; 3], |p| p.c2) }
    /// The headlights (the game's lamps 0x01, 0x0A and 0x1D, driversf-forza research/lights-re.md): how far each is from the middle, their height and how far ahead, as the body is drawn. None: the car has none marked
    pub fn headlights(&self) -> Option<V3> { *self.lamps.get_or_init(|| {
        let (mut n, mut s) = (0., [0.; 3]); for w in self.whole.iter() { for (v, b) in w.verts.chunks_exact(9).zip(&w.bend) { if b.lamp < 192 && matches!(b.lamp & 31, 0x01 | 0x0A | 0x1D) { n += 1.; s = add(s, [v[0].abs() as f64, v[1] as f64, v[2] as f64], 1.); } } }
        (n > 0.).then(|| mulk(s, 1. / n))
    }) }
    /// large: with the textures from hd.py, where they are there
    pub fn load(c: &Car, large: bool) -> Res<Model> {
        let ready = c.ready.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_else(|| ready(c)); let mut textures = vec![]; let dir = if large { crate::hd::wanted() } else { None };
        for ((u, t), plain) in c.textures.iter().zip(&ready.pictures) { // the ones without smaller versions get them here
            let more = crate::mods::texture(*u).or_else(|| dir.as_ref().and_then(|d| crate::hd::ours(d, *u))); let t = more.as_ref().unwrap_or(t); gpu().breathe()?; textures.push(match if t.mips() > 1 { Image::compressed(t, true)? } else { None } { Some(t) => t, None => match plain.as_ref().filter(|_| more.is_none()) { Some(i) => Image::picture(i.w, i.h, &i.px, SRGB8, true)?, None => { let i = t.rgba()?; Image::picture(i.w, i.h, &i.px, SRGB8, true)? } } });
        }
        let sheet = |(u, t): &(Uid, Dds), larger: bool| -> Res<Arc<Image>> {
            let more = if larger { crate::mods::texture(*u).or_else(|| dir.as_ref().and_then(|d| crate::hd::ours(d, *u))) } else { None }; let own = more.is_none(); if let Some(i) = shared(*u).filter(|_| own) { return Ok(i); }
            let t = more.as_ref().unwrap_or(t); let i = Arc::new(match if t.mips() > 1 { Image::compressed(t, false)? } else { None } { Some(i) => i, None => { let i = t.rgba()?; Image::picture(i.w, i.h, &i.px, RGBA8, true)? } }); if own { share(*u, &i); } Ok(i)
        };
        let scratches = c.scratches.as_ref().map(|s| sheet(s, true)).transpose()?; let grime = c.grime.as_ref().map(|s| sheet(s, false)).transpose()?;
        let order = order(c); let cabin = order.iter().map(|m| m.1.inside).collect(); let Ready { rim, draws, solid, whole, woven, .. } = ready; let (mut data, mut materials, mut index, mut lods) = (vec![], vec![], vec![], vec![]); let wheels = c.drive.wheels.len() as u32;
        for (prog, m) in order {
            materials.push(Material { tex: m.tex.map_or(!0, |t| textures[t].tex), prog, packed: m.packed as u32, inside: if looking_glass(m) { 2 } else { m.inside as u32 }, spec: [m.spec as f32, m.spec_power as f32, match m.mask { Mask::Green => 1., Mask::Alpha => 2., Mask::None => 0. }, 0.], reflect: f3([m.reflect, m.f0, m.fresnel]),
                push: if m.inside { 0.06 } else if prog == 3 { -0.004 } else { 0. }, base: f3(m.colour), lamp: (m.kind == Kind::Lights) as u32, shine: m.shine.map(|x| x as f32), sharp: [m.sharp.0 as f32, m.sharp.1 as f32, match m.sharp.2 { Mask::Green => 1., Mask::Alpha => 2., Mask::None => 0. }, (m.kind == Kind::Chrome) as u32 as f32], filters: match m.filter { (0 | 1, ..) => 4, (a, true, _) => crate::city::sampler(a), (a, ..) => crate::city::sampler(a) + 2 }, sharper: m.filter.2, c2: [0.; 3], cell: 0, c3: [0.; 3], marks: !0, paint: [0.; 4], coat: [0.; 4], soil: [0.; 4], grime: !0 }); // interior 6 cm farther, decals 4 mm closer
        }
        for (v, l, own) in woven { let from = index.len() as u32; lods.push(l.map(|(at, n)| (at + from, n))); index.extend(own); data.extend(bytes(&v)); }
        data.resize(data.len().next_multiple_of(16), 0); let a = data.len() as u64; data.extend(bytes(&draws)); if materials.len() > 64 { return Err(format!("{} materials in a car, there is room for 64", materials.len())); }
        let mut own = vec![]; for k in 0..=wheels + 1 + c.panels.len() as u32 { let d: Vec<Draw> = draws[..solid].iter().filter(|d| d.part == k).copied().collect(); if !d.is_empty() { own.push((k, data.len() as u64, d.clone())); data.extend(bytes(&d)); } }
        let low = data.len() as u64; data.extend(bytes(&c.shade)); let numbers = data.len() as u64; data.extend(bytes(&index)); let points = c.shade.len() as u32 / 3;
        let to = Buffer::new(data.len() as u64)?; gpu().breathe()?; gpu().write(&to, 0, &data); gpu().wait(); let low_ = to.at + low; let (mut parts, mut shade) = (vec![], None);
        if gpu().ray { if points > 0 { shade = Some(Arc::new(Accel::shapes(&[Shape { points: to.at + low, stride: 12, last: points - 1, index: 0, count: points, solid: true }], false)?)); } let all: Vec<_> = own.iter().map(|o| shapes(&to, o.2.iter())).collect(); for ((k, at, _), a) in own.iter().zip(Accel::many(&all, false)?) { parts.push((*k, to.at + at, Arc::new(a))); } gpu().wait(); press(&mut shade, &mut parts)?; }
        let red = Paint { c2: [0.3, 0.02, 0.02], c3: [0.3, 0.02, 0.02], power: 1., bias: 0., reflect: 0.5, reflect_power: 1., sheen: 0.1, sheen_power: 5. };
        Ok(Model { next: None, glasses: glasses(c), index: numbers, lods, data: to, split: a, materials, draws, solid, shade, simple: (low_, points), parts, _textures: Arc::new(textures), uids: Arc::new(c.textures.iter().map(|t| t.0).chain([c.scratches.as_ref().map_or(0, |s| s.0)]).collect()), _finer: Default::default(), fine: large, paints: if c.paints.is_empty() { vec![red] } else { c.paints.clone() }, paint: 0, cabin, bodies: c.bodies, max: c.drive.max, min: c.drive.min, dust: 0.12, snow: -1., drops: -1., low: c.drive.min[1], hub_y: c.drive.hub_y, lamps: Default::default(), hubs: c.drive.wheels.iter().map(|w| w.0).collect(), away: vec![[0.; 3]; c.drive.wheels.len()], panels: c.panels.clone(), rim: rim.unwrap_or_else(|| Rim::usual([0.; 3])), gauges: c.gauges.clone(), whole: Arc::new(whole), shown: vec![Part::default(); c.panels.len()], scratches, grime })
    }
    /// Somebody on foot. For drawing he is one shape with bones; for the rays each bone has its own stiff piece
    pub fn person(f: &crate::people::Figure) -> Res<Model> {
        gpu().breathe()?; let skin = Image::sheet(f.skin.w, f.skin.h, &f.skin.px, SRGB8, if f.gait.is_none() && f.story.is_none() { 5 } else { 99 })?; let half = |a: f32, b: f32| to_half(a as f64) as u32 | (to_half(b as f64) as u32) << 16; let mut by: Vec<Vec<u32>> = vec![vec![]; f.bones.len()];
        for t in f.tris.chunks_exact(3) { let mut much = [0u32; 64]; let near = |b: u8| f.story.as_ref().map_or(b, |s| s.near[b as usize]) as usize & 63; for &i in t { let v = &f.verts[i as usize]; much[near(v.3[0])] += v.4 as u32; much[near(v.3[1])] += 255 - v.4 as u32; } let b = (0..f.bones.len()).max_by_key(|&b| much[b]).unwrap_or(0); for &i in t { let v = &f.verts[i as usize]; by[b].extend(v.0.map(f32::to_bits)); by[b].extend(v.1.map(f32::to_bits)); by[b].extend([half(v.2[0], v.2[1]), v.3[0] as u32 | (v.3[1] as u32) << 8 | (v.4 as u32) << 16, 255]); } }
        let mut data: Vec<u8> = vec![]; let mut pieces = vec![]; for (k, w) in by.iter().enumerate().filter(|b| !b.1.is_empty()) { pieces.push(Draw { material: 0, first: (data.len() / 36) as u32, part: k as u32, count: w.len() as u32 / 9 }); data.extend(bytes(w)); } let draws = vec![Draw { material: 0, first: 0, part: 0, count: data.len() as u32 / 36 }];
        data.resize(data.len().next_multiple_of(16), 0); let split = data.len() as u64; data.extend(bytes(&draws)); let own = data.len() as u64; data.extend(bytes(&pieces)); let numbers = data.len() as u64; let mut index = vec![]; let v = by.concat(); let lods = vec![weave(&v, |_| [0; 8], |i| v[i * 9 + 7] & 65535, 0, &mut index)]; data.extend(bytes(&index)); let to = Buffer::new(data.len() as u64)?; gpu().write(&to, 0, &data); gpu().wait(); let mut parts = vec![]; if gpu().ray { let all: Vec<_> = pieces.iter().map(|d| shapes(&to, [d].into_iter())).collect(); for ((i, d), a) in pieces.iter().enumerate().zip(Accel::many(&all, false)?) { parts.push((d.part, to.at + own + i as u64 * size_of::<Draw>() as u64, Arc::new(a))); } gpu().wait(); press(&mut None, &mut parts)?; }
        let materials = vec![Material { tex: skin.tex, filters: crate::city::sampler(4), ..BARE}];
        let none = Paint { c2: [0.; 3], c3: [0.; 3], power: 1., bias: 0., reflect: 0., reflect_power: 1., sheen: 0., sheen_power: 5. }; Ok(Model { next: None, glasses: [None; 3], dust: 0., snow: 0., drops: 0., low: 0., index: numbers, lods, data: to, split, materials, draws, solid: 1, shade: None, simple: (0, 0), parts, _textures: Arc::new(vec![skin]), uids: Default::default(), _finer: Default::default(), fine: true, paints: vec![none], paint: 0, cabin: vec![false], bodies: 1, max: [0.3, 1.8, 0.3], min: [-0.3, 0., -0.3], hub_y: 0., lamps: Default::default(), hubs: vec![], away: vec![], panels: vec![], rim: Rim::usual([0.; 3]), gauges: vec![], whole: Arc::new(vec![]), shown: vec![], scratches: None, grime: None })
    }
    /// How far it reaches, when it is not a person
    pub fn reaches(&mut self, min: V3, max: V3) { (self.min, self.max) = (min, max); }
    /// The same undamaged car once more, to be dented on its own: only the points are copied, the pictures are shared
    pub fn twin(&self) -> Res<Model> {
        let g = gpu(); g.breathe()?; let data = Buffer::new(self.data.size)?; g.wait(); g.copy(&self.data, &data); g.wait();
        let parts = self.parts.iter().map(|p| (p.0, p.1 - self.data.at + data.at, p.2.clone())).collect();
        let simple = (self.simple.0.wrapping_sub(self.data.at).wrapping_add(data.at), self.simple.1); Ok(Model { next: None, glasses: self.glasses, index: self.index, lods: self.lods.clone(), rim: self.rim, gauges: self.gauges.clone(), data, split: self.split, materials: self.materials.clone(), draws: self.draws.clone(), solid: self.solid, cabin: self.cabin.clone(), shade: self.shade.clone(), simple, parts, _textures: self._textures.clone(), uids: self.uids.clone(), _finer: self._finer.clone(), fine: self.fine, paints: self.paints.clone(), paint: self.paint, bodies: self.bodies, max: self.max, min: self.min, dust: self.dust, snow: self.snow, drops: self.drops, low: self.low, hub_y: self.hub_y, lamps: self.lamps.clone(), hubs: self.hubs.clone(), away: self.away.clone(), panels: self.panels.clone(), whole: self.whole.clone(), shown: self.shown.clone(), scratches: self.scratches.clone(), grime: self.grime.clone() })
    }
    /// Dents the car after a blow: new points for what changed, also for the rays. wide: half its width
    pub fn dent(&mut self, now: &[Part], wide: f64) -> Res<()> {
        let got = match self.next.take() { Some(r) => match r.try_recv() { Ok(d) => d, Err(std::sync::mpsc::TryRecvError::Empty) => { self.next = Some(r); return Ok(()); } Err(_) => return Ok(()) }, None => {
            if now.iter().zip(&self.shown).all(|(a, b)| a.looks() == b.looks()) { return Ok(()); }
            if LATER.load(std::sync::atomic::Ordering::Relaxed) { let (whole, hubs, now, before) = (self.whole.clone(), self.hubs.clone(), now.to_vec(), self.shown.clone()); let (send, back) = std::sync::mpsc::channel(); crate::jobs::aside(move || { let _ = send.send(dents(&whole, &hubs, now, &before, wide)); }); self.next = Some(back); return Ok(()); }
            dents(&self.whole, &self.hubs, now.to_vec(), &self.shown, wide)
        } };
        (self.shown, self.away) = (got.shown, got.away); if got.new.is_empty() { return Ok(()); } let changed: Vec<usize> = got.new.iter().map(|n| n.0).collect(); gpu().wait(); for (i, v) in &got.new { gpu().write(&self.data, self.draws[*i].first as u64 * 36, bytes(v)); } gpu().wait();
        let hit: Vec<usize> = (0..self.parts.len()).filter(|&p| changed.iter().any(|&i| i < self.solid && self.draws[i].part == self.parts[p].0)).collect(); if hit.is_empty() || !gpu().ray { return Ok(()); }
        let own: Vec<_> = hit.iter().map(|&p| shapes(&self.data, self.draws[..self.solid].iter().filter(|d| d.part == self.parts[p].0))).collect(); for (p, a) in hit.into_iter().zip(Accel::many(&own, true)?) { self.parts[p].2 = Arc::new(a); } gpu().wait(); Ok(())
    }
    /// For the list of pieces: the whole car, then its parts for the rays
    pub fn entries(&self) -> Vec<Entry> { let e = |draws| Entry { verts: self.data.at, index: 0, draws, cell: 0, car: 1 }; [e(self.data.at + self.split)].into_iter().chain(self.parts.iter().map(|p| e(p.1))).collect() }
    /// The same for a car of the traffic: whole, on level springs. pos: the ground under the middle of the car
    pub fn plain(&self, pos: V3, [x, y, z]: [V3; 3], steer: f64, spin: f64, wheel: f64, loose: &[Place]) -> Vec<M4> {
        let up = wheel - self.hub_y; let body = matrix(x, y, z, add(pos, y, up)); let mut all = vec![body]; let (s, c) = spin.sin_cos(); let roll = matrix([1., 0., 0.], [0., c, s], [0., -s, c], [0.; 3]);
        // the axles of a trailer hang at different heights in its file, up to 0.4 m: the springs, which are not calculated here, put all of them on the road
        let (low, high) = self.hubs.iter().fold((f64::MAX, f64::MIN), |a, h| (a.0.min(h[1]), a.1.max(h[1]))); let level = high - low > 0.2;
        for (h, gone) in self.hubs.iter().zip(&self.away) { let on = if level { [h[0], self.hub_y, h[2]] } else { *h }; let (s, c) = if h[2] > 0. { steer } else { 0. }.sin_cos(); let turn = matrix([c, 0., -s], [0., 1., 0.], [s, 0., c], add(on, *gone, 1.)); all.push(mul(&mul(&mul(&body, &turn), &roll), &matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], mulk(*h, -1.)))); } self.hang(&body, loose, &mut all); all.push(mul(&body, &self.rim.turned(steer))); all.extend(self.gauges.iter().map(|g| if g.kind == crate::wipers::WIPER { mul(&body, &g.turned(g.angle(0., 0., [0.; 4]))) } else { body })); all
    }
    /// Places of the body, the wheels and the panels
    pub fn poses(&self, c: &Vehicle, s: &Pose) -> Vec<M4> {
        let body = matrix(s.x, s.y, s.z, sub(s.pos, add(add(mulk(s.x, c.com[0]), s.y, c.com[1]), s.z, c.com[2])));
        // As in the game (0x873B00). Left out: it also lifts a leaning wheel, by up to 9 cm in some cars, and then the wheel hangs above the road
        let p = |i: usize| c.p(i); let wheels = s.wheels.iter().zip(&self.hubs).enumerate().map(|(i, (&[up, spin, flex], &h))| { let gone = self.away[i];
            let side = if h[0] < 0. { -1. } else { 1. }; let (arm, gain, level) = if h[2] < 0. { (p(591), p(592), p(593)) } else { (p(588), p(589), p(590)) };
            // the wheel leans as the spring gives way; a negative number means a solid axle, which leans as a whole
            let lean = if gain >= 0. { (up - level) * gain * side } else { ((up - c.mate(i).map_or(up, |m| s.wheels[m][0]) - level) * side).atan2(2. * h[0].abs()) }; let (sin, cos) = lean.sin_cos();
            // it is steered around a leaning axis a little towards the middle of the car
            let (a, axis, off) = (c.aim(i, s.steer), norm([-p(586) * side, 1., -p(587)]), [p(585) * side, 0., 0.]); let about = |v: V3| add(add(mulk(v, a.cos()), cross(axis, v), a.sin()), axis, dot(axis, v) * (1. - a.cos()));
            let at = add(add([h[0] + p(595) * flex + gone[0], self.hub_y + up, h[2] + gone[2]], sub(about(off), off), 1.), about([(cos - 1.) * arm * side, 0., 0.]), 1.);
            let turn = matrix(about([cos, sin, 0.]), about([-sin, cos, 0.]), about([0., 0., 1.]), at); let k = spin; let roll = matrix([1., 0., 0.], [0., k.cos(), k.sin()], [0., -k.sin(), k.cos()], [0.; 3]);
            mul(&mul(&mul(&body, &turn), &roll), &matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], mulk(h, -1.)))
        });
        let mut all = vec![body]; all.extend(wheels); self.hang(&body, &s.panels, &mut all); all.push(mul(&body, &self.rim.turned(s.steer * 2.))); let ends = [40, 42, 606, 605].map(|i| c.p(i)); all.extend(self.gauges.iter().map(|g| mul(&body, &g.turned(g.angle(c.rpm, c.speed(), ends))))); all
    }
    /// Adds the places of the panels: shut, turned on their hinges or lying somewhere
    fn hang(&self, body: &M4, loose: &[Place], all: &mut Vec<M4>) {
        let first = all.len(); for (i, q) in self.panels.iter().enumerate() { // the one it hangs on comes before it
            let on = q.over.map_or(*body, |o| all[first + o]); all.push(match (loose.get(i), q.hinge) {
                (Some(&Place::Turned(a)), Some((at, axis, _))) => mul(&on, &matrix(around([1., 0., 0.], axis, a), around([0., 1., 0.], axis, a), around([0., 0., 1.], axis, a), sub(at, around(at, axis, a)))),
                (Some(&Place::Away(at, [x, y, z])), _) => matrix(x, y, z, sub(at, add(add(mulk(x, q.mid[0]), y, q.mid[1]), z, q.mid[2]))), _ => on,
            });
        }
    }
}

/// New ray structures give back the room they did not need
fn press(shade: &mut Option<Arc<Accel>>, parts: &mut [(u32, u64, Arc<Accel>)]) -> Res<()> { Accel::press(&mut shade.iter_mut().chain(parts.iter_mut().map(|p| &mut p.2)).filter_map(Arc::get_mut).collect::<Vec<_>>()) }
fn shapes<'a>(to: &Buffer, d: impl Iterator<Item = &'a Draw>) -> Vec<Shape> { d.map(|d| Shape { points: to.at + d.first as u64 * 36, stride: 36, last: d.count - 1, index: 0, count: d.count, solid: true }).collect() }

/// Something without a picture of its own: people and litter
const BARE: Material = Material { tex: !0, prog: 4, packed: 0, inside: 0, spec: [0.05, 12., 2., 0.], reflect: [0., 0., 5.], push: 0., base: [0.5; 3], lamp: 0, shine: [0.; 4], sharp: [1., 32., 2., 0.], filters: 0, sharper: 0., c2: [0.; 3], cell: 0, c3: [0.; 3], marks: !0, paint: [0.; 4], coat: [0.; 4], soil: [0.; 4], grime: !0 };
/// The materials of one car with its own paint, lights and place, at their numbers in the frame's list
fn dress(table: &mut Vec<Material>, at: usize, m: &Model, paint: usize, d: f64, lights: [f32; 2], cell: u32, [dust, snow, drops]: [f64; 3]) {
    let k = &m.paints[paint.min(m.paints.len() - 1)]; let marks = m.scratches.as_ref().map_or(!0, |t| t.tex); if table.len() < at + m.materials.len() { if let Some(q) = m.materials.first() { table.resize(at + m.materials.len(), *q); } }
    for (i, q) in m.materials.iter().enumerate() { table[at + i] = Material { push: q.push * d as f32, c2: f3(k.c2), c3: f3(k.c3), paint: [k.power, k.bias, k.reflect, k.reflect_power].map(|x| x as f32), coat: [k.sheen as f32, k.sheen_power as f32, lights[0], lights[1]], cell, marks, soil: [dust as f32, m.low as f32, snow as f32, drops as f32], grime: m.grime.as_ref().map_or(!0, |t| t.tex), ..*q }; }
}
/// The number of the material `BARE` in the frame's list: the last one of the player's car
pub const LITTER: u32 = 63;
const NX: usize = 7; const NZ: usize = 11;
/// moves: where the body, the wheels and the panels were in the last frame, seen from its camera
/// The same as Push in blob.vert
#[repr(C)] #[derive(Clone, Copy)] struct Blot { f: u64, sheet: u64, push: f32, half: [f32; 2], sweep: [f32; 2], soft: u32, wide: f32, from: f32, to: f32, sunny: u32, pad: u32 }
pub struct CarPainter { /* the driver's eyes in the car, while the player looks through them */ pub sits: Option<V3>, /* the player's car and those within 30 m, see boxed */ pub near: Vec<[f32; 16]>, /* cars and people for the maps of the sun, and where the camera is */ cast: [Pipe; 2], eye: V3, /* indicators of the player's car, as in Stands::back */ pub blink: f32, /* frames in between are made: the movement of a wheel is then that of its hub, see hubbed */ pub calm: bool, /* snow and drops on the cars of the traffic */ pub fallen: [f64; 2], solid: Pipe, clear: [Pipe; 2], blob: Pipe, soft: Image, sheet: Buffer, moves: Vec<[f32; 16]>, places: Vec<M4>, d: f64, table: Vec<Material>, all: Vec<[f32; 16]>, others: Vec<Shown>, /* draws of the others, and a box around each of them; `cmds`: the same on the graphics card */ list: Vec<Cmd>, boxes: Vec<Body>, cmds: Buffer, was: std::collections::HashMap<u64, Vec<[f32; 16]>>, /* a headset: the same two for the other eye */ spare: (Vec<[f32; 16]>, std::collections::HashMap<u64, Vec<[f32; 16]>>), /* the player looks out of his car: what is inside it is drawn in every style */ pub within: bool }
/// Another car in the frame: its number in the list, where its places begin, the places themselves, does the camera see it
/// own: its draws in the list, from where, how many solid ones, how many seen through
struct Shown { k: usize, card: bool, first: u32, places: Vec<M4>, seen: bool, own: [usize; 3] }
/// Another car or somebody on foot as it is now. who: the same number in the next frame
#[derive(Clone)] pub struct Stands<'a> { pub who: u64, pub k: usize, pub model: &'a Model, pub paint: usize, pub places: Vec<M4>, pub mid: V3, pub brake: f64, /// reversing (1), indicators: lit on the left (2), on the right (4), blinking there (8, 16), the siren (`traffic::word`)
    pub back: f32, pub cell: u32 }
/// These bits of `who` mean the car on Shift's card: no rays see it, and it has a camera of its own (car.vert)
pub const CARD: u64 = 3;
/// Where the parts were in the last picture, but the wheels without their turning: between two pictures a wheel turns by a large part of a circle, and a frame in between drawn along that way tears it apart. After the body come the wheels, in the order of the hubs
fn hubbed(now: &[[f32; 16]], old: &[[f32; 16]], hubs: &[V3]) -> Vec<[f32; 16]> {
    let mut all = old.to_vec(); for ((n, o), h) in now.iter().zip(&mut all).skip(1).zip(hubs) {
        let axis = |m: &[f32; 16], i: usize| [0, 1, 2].map(|k| m[4 * i + k] as f64); let at = |m: &[f32; 16]| (0..3).fold(axis(m, 3), |p, i| add(p, axis(m, i), h[i])); let hub = at(o); let x = axis(o, 0);
        let y = add(axis(n, 1), x, -dot(axis(n, 1), x) / dot(x, x)); if dot(y, y) < 0.25 { continue; } let y = norm(y); let z = cross(norm(x), y); for (i, v) in [x, y, z].iter().enumerate() { for k in 0..3 { o[4 * i + k] = v[k] as f32; } } for k in 0..3 { o[12 + k] = 0.; } let p = sub(hub, at(o)); for k in 0..3 { o[12 + k] = p[k] as f32; }
    } all
}
/// A car as a box for the frames in between (between.comp): its middle now and in the last picture, each from the camera of its picture, half its size, the ways ahead and up, how far it has turned
fn boxed(m: &Model, now: &[f32; 16], old: &[f32; 16]) -> [f32; 16] {
    let (mid, half) = (mulk(add(m.min, m.max, 1.), 0.5), mulk(sub(m.max, m.min), 0.5)); let at = |q: &[f32; 16]| [0, 1, 2].map(|k| q[12 + k] + (0..3).map(|i| q[4 * i + k] * mid[i] as f32).sum::<f32>()); let (a, b) = (at(now), at(old));
    let yaw = |q: &[f32; 16]| q[8].atan2(q[10]); let mut turn = yaw(now) - yaw(old); if turn.abs() > 0.5 { turn = 0.; } [a[0], a[1], a[2], b[0], b[1], b[2], half[0] as f32, half[1] as f32, half[2] as f32, now[8], now[9], now[10], now[4], now[5], now[6], turn]
}
/// The glass of a mirror as seen from the seat: one material in every interior of the game (driversf-forza, research/cockpit.md, INTERIOR_MIRROR). The rays from it pass through the player's own car
fn looking_glass(m: &crate::cars::Material) -> bool { m.inside && m.kind == Kind::Chrome && m.name.starts_with("GLOBAL_Chassis_Chrome") }
/// The mirrors of the cabin, right, middle and left: the middle of the glass and where it faces, by the area of the triangles that look back
fn glasses(c: &Car) -> [Option<[V3; 2]>; 3] {
    let mut all = [(0., [0.; 3], [0.; 3]); 3];
    for m in c.materials.iter().filter(|m| looking_glass(m)) { let Some(g) = m.groups.first() else { continue }; for t in m.verts[..g.2 as usize * 9].chunks_exact(27) {
        let p = |k: usize| -> V3 { [t[k] as f64, t[k + 1] as f64, t[k + 2] as f64] }; let (a, b, d) = (p(0), p(9), p(18)); let mut n = cross(sub(b, a), sub(d, a)); let size = len(n); if dot(n, p(3)) < 0. { n = mulk(n, -1.); } let mid = mulk(add(add(a, b, 1.), d, 1.), 1. / 3.); if size < 1e-9 || n[2] > -0.7 * size { continue; }
        let q = &mut all[if mid[0] < -0.45 { 0 } else if mid[0] > 0.45 { 2 } else { 1 }]; q.0 += size; q.1 = add(q.1, mid, size); q.2 = add(q.2, n, 1.);
    } } all.map(|(size, at, n)| (size > 1e-3).then(|| [mulk(at, 1. / size), norm(n)]))
}
/// What turns a mirror so that the driver sees the street behind in it: added to its direction. The game leaves many straight (the Challenger's), for its mirrors show no street. Only for the modern look
fn aim(at: V3, n: V3, eye: V3) -> V3 { let out = if at[0].abs() < 0.45 { 0. } else { 0.14 * at[0].signum() }; /* those at the doors: along the car and a little outwards */ sub(norm(sub(norm([out, -0.03, -1.]), norm(sub(at, eye)))), n) }
/// `CarPainter::shows`. furnished: the car has an interior of its own, inside: the material belongs to it
fn visible(within: bool, rich: bool, furnished: bool, inside: bool, glass: bool) -> bool { if within { !glass && (inside || !furnished) } else { rich || !inside } }
/// How the body, its glass and the glass with rays are drawn: the shaders that take longest here, so `render::warm` has them translated ahead
pub fn looks() -> [Look<'static>; 3] { let clear = |fs| Look { vs: spv!("car.vert"), fs, colours: &[HALF], cull: false, blend: true, write: false, ..Look::default() }; [Look { vs: spv!("car.vert"), fs: spv!("car.frag"), colours: &PARTS, cull: false, ..Look::default() }, clear(spv!("car.frag.forward")), clear(if gpu().ray { spv!("car.frag.rays") } else { spv!("car.frag.forward") })] }
impl CarPainter {
    pub fn new(soft: &crate::pack::Dds) -> Res<CarPainter> {
        let g = gpu(); let mut t: Vec<u32> = vec![]; for j in 0..NZ - 1 { for i in 0..NX - 1 { let a = (j * NX + i) as u32; let n = NX as u32; t.extend([a, a + 1, a + n, a + 1, a + n + 1, a + n]); } } let sheet = Buffer::new(t.len() as u64 * 4)?; g.write(&sheet, 0, bytes(&t)); g.wait();
        let [body, glass, rays] = looks(); let vs = spv!("car.vert"); let clear = Look { colours: &[HALF], cull: false, blend: true, write: false, ..Look::default() };
        Ok(CarPainter { sits: None, near: vec![], cast: { let own = |vs| g.graphics(&Look { vs, fs: spv!("cast.frag.solid"), cull: false, ..Look::default() }); [own(spv!("cast.vert.body"))?, own(vs)?] }, eye: [0.; 3], blink: 0., calm: false, fallen: [0.; 2], solid: g.graphics(&body)?, clear: [g.graphics(&glass)?, g.graphics(&rays)?], soft: Image::compressed(soft, true)?.ok_or("the shadow under a car is in an unknown format")?, blob: g.graphics(&Look { vs: spv!("blob.vert"), fs: spv!("blob.frag"), ..clear })?, sheet, moves: vec![], places: vec![], d: 1., table: vec![], all: vec![], others: vec![], list: vec![], boxes: vec![], cmds: Buffer::new((crate::city::CROWD * 64) as u64 * CMD)?, was: Default::default(), spare: Default::default(), within: false })
    }
    pub fn cut(&mut self) { self.moves.clear(); self.was.clear(); self.spare = Default::default(); }
    /// The other eye: where everything was in its last picture
    pub fn swap(&mut self) { std::mem::swap(&mut self.moves, &mut self.spare.0); std::mem::swap(&mut self.was, &mut self.spare.1); }
    /// The car's part of the frame's numbers. cell: the light map under the car
    pub fn fill(&mut self, f: &mut Frame, model: &Model, car: &Vehicle, pose: &Pose, cam: &Cam, cell: u32) {
        self.eye = cam.eye; self.places = model.poses(car, pose); let now: Vec<[f32; 16]> = self.places.iter().map(|m| { let mut m = *m; for k in 0..3 { m[12 + k] -= cam.eye[k]; } f16(&m) }).collect(); if self.moves.len() != now.len() { self.moves = now.clone(); }
        let last = if self.calm { hubbed(&now, &self.moves, &model.hubs) } else { self.moves.clone() }; self.near.clear(); if let (Some(a), Some(b)) = (now.first(), last.first()) { self.near.push(boxed(model, a, b)); } let both: Vec<[f32; 16]> = now.iter().zip(&last).flat_map(|(a, b)| [*a, *b]).collect(); self.all = both; self.moves = now; self.others.clear(); f.car_cell = cell; f.aim = model.glasses.map(|g| match (g, self.sits) { (Some([at, n]), Some(eye)) => f3(aim(at, n, eye)), _ => [0.; 3] }); let d = len(sub(cam.eye, pose.pos)); self.d = NEAR / (d * d);
        let k = &model.paints[model.paint]; f.c2 = f3(k.c2); f.c3 = f3(k.c3); f.paint = [k.power, k.bias, k.reflect, k.reflect_power].map(|x| x as f32); f.coat = [k.sheen as f32, k.sheen_power as f32, self.d as f32, f32::from_bits(model.scratches.as_ref().map_or(!0, |t| t.tex))]; self.table.clear(); dress(&mut self.table, 0, model, model.paint, self.d, [f.set[1][0], f.set[1][2] + self.blink], cell, [model.dust, model.snow.max(0.), model.drops.max(0.)]); if self.within { for q in &mut self.table { if q.inside != 0 { q.push = 0.; } } } /* nothing of the outer shape is there that it would have to lie behind */ self.table.resize(64, BARE); self.table[LITTER as usize] = BARE;
    }
    /// Every other car, after `fill`. rich: with the cabin, close by. tall: height of the picture in pixels
    pub fn others(&mut self, all: Vec<Stands>, cam: &Cam, rich: bool, tall: f64) -> Res<()> {
        self.list.clear(); self.boxes.clear(); let pixel = 2. / (tall * len([cam.vp[1], cam.vp[5], cam.vp[9]])); // how large a pixel is, 1 m away
        let ahead = mulk(norm(cross(cam.right, cam.up)), -1.); let mut was = std::collections::HashMap::new();
        for s in all { let away = sub(s.mid, cam.eye); let far = len(away); dress(&mut self.table, 64 * (s.k + 1), s.model, s.paint, NEAR / (far * far).max(1.), [s.brake as f32, s.back as f32], s.cell, { let k = ((s.who.wrapping_mul(0x9E3779B97F4A7C15) >> 40) & 255) as f64 / 255.; [k * 0.75, self.fallen[0] * (0.7 + 0.8 * k), self.fallen[1]] }); let now: Vec<[f32; 16]> = s.places.iter().map(|m| { let mut m = *m; for k in 0..3 { m[12 + k] -= cam.eye[k]; } f16(&m) }).collect();
            let old = self.was.get(&s.who).filter(|o| o.len() == now.len()).cloned().unwrap_or_else(|| now.clone()); let old = if self.calm { hubbed(&now, &old, &s.model.hubs) } else { old }; if far < 30. && !s.model.hubs.is_empty() && s.who >> 40 != CARD && self.near.len() < 9 { if let (Some(a), Some(b)) = (now.first(), old.first()) { self.near.push(boxed(s.model, a, b)); } } let first = self.all.len() as u32 / 2; self.all.extend(now.iter().zip(&old).flat_map(|(a, b)| [*a, *b])); was.insert(s.who, now); let d = dot(away, ahead); let seen = d > -5. && (far < 12f64.max(len(s.model.max) * 1.5) || d > far * 0.3) && far < /* a car at 420 m is a few pixels; a ship is not */ 420f64.max(len(s.model.max) * 60.); 
            let start = self.list.len(); let mut own = [start, 0, 0]; if seen {
                let m = s.model; let lod = COARSE.iter().rposition(|c| (*c as f64) < far * pixel * 0.8).map_or(0, |i| i + 1);
                for i in 0..m.draws.len() { if (!rich || far >= 45.) && m.cabin[m.draws[i].material as usize] { continue; } let (at, count) = m.lods[i][lod]; if count == 0 { continue; } own[1 + (i >= m.solid) as usize] += 1; self.list.push(Cmd { count, many: 1, first: at, off: 0, base: i as u32 }); }
                // a ball around the body in every place it may be; the wheels lie within the one of the body
                let (h, r) = (m.max[1] / 2., len([m.max[0], m.max[1] / 2., m.max[2]]) + 0.7); let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]); for (_, p) in s.places.iter().enumerate().filter(|p| p.0 == 0 || p.0 > m.hubs.len()) { for k in 0..3 { let c = p[12 + k] + p[4 + k] * h; lo[k] = lo[k].min(c - r); hi[k] = hi[k].max(c + r); } }
                self.boxes.push(Body { lo: f3(lo), first: start as u32, hi: f3(hi), count: (self.list.len() - start) as u32 });
            }
            self.others.push(Shown { k: s.k, card: s.who >> 40 == CARD, first, places: s.places, seen, own }); } self.was = was;
        let need = self.list.len() as u64 * CMD; if need > self.cmds.size { self.cmds = Buffer::new(need * 2)?; } Ok(())
    }
    /// The place of the player's car
    pub fn body(&self) -> Option<M4> { self.places.first().copied() }
    /// Sends the materials and the places of all cars to the card
    /// Only the first block belongs to the player. Keep rear-view mirrors
    /// on their existing reflection path, even in a headset.
    pub fn headset_light(&mut self) {
        if self.within {
            for m in self.table.iter_mut().take(64) {
                if m.inside != 2 && m.lamp == 0 { m.inside = 3; }
            }
        }
    }
    pub fn send(&self, f: &mut Frame) { f.moves = gpu().put(bytes(&self.all)).2; f.car_materials = gpu().put(bytes(&self.table)).2; }
    /// The graphics card takes the others out that cannot be seen. hiz: see `Cull::chunks`
    pub fn sift(&self, cull: &Cull, f: u64, hiz: u32) { let g = gpu(); g.wait(); g.write(&self.cmds, 0, bytes(&self.list)); g.wait(); if !self.boxes.is_empty() { cull.bodies(g.put(bytes(&self.boxes)).2, self.cmds.at, self.boxes.len(), f, hiz); } }
    /// Draws the others. model: by the number in the list. sifted: after `sift`, with its commands
    pub fn draw_others<'a>(&self, model: &dyn Fn(usize) -> Option<&'a Model>, f: u64, piece: &dyn Fn(usize) -> u32, clear: bool, rich: bool, sifted: bool) {
        let g = gpu(); g.bind(if clear { &self.clear[rich as usize] } else { &self.solid }); for o in self.others.iter().filter(|o| o.seen) { let Some(m) = model(o.k) else { continue }; g.push(&Go { f, piece: piece(o.k), pad: o.first | (o.card as u32) << 31 }); let [start, solid, glass] = o.own; let (from, n) = if clear { (start + solid, glass) } else { (start, solid) }; if n == 0 { continue; } g.index(m.data.buf, m.index);
            if sifted { g.draw_list(self.cmds.buf, from as u64 * CMD, n as u32, CMD as u32); } else { for c in &self.list[from..from + n] { g.draw_indexed(c.count, c.first, c.base); } } }
    }
    pub fn stand_others<'a>(&self, model: &dyn Fn(usize) -> Option<&'a Model>, piece: &dyn Fn(usize) -> u32, rich: bool, close: Option<V3>, all: &mut Vec<Stand>) { /* close: only what is near this place. Shadows alone are seen up to 60 m in front of the camera */ for o in self.others.iter().filter(|o| !o.card) { if close.is_some_and(|eye| len(sub([o.places[0][12], o.places[0][13], o.places[0][14]], eye)) > 150.) { continue; } let Some(m) = model(o.k) else { continue }; let first = piece(o.k); let mut put = |at: u64, id: u32, m: &M4| all.push(Stand { m: std::array::from_fn(|j| m[j % 4 * 4 + j / 4] as f32), id, mask: 2 | 4, at }); if let (false, Some(a)) = (rich, &m.shade) { put(a.at, first, &o.places[0]); continue; } for (i, (k, _, a)) in m.parts.iter().enumerate().take(crate::city::PIECES - 1) { put(a.at, first + 1 + i as u32, &o.places[*k as usize]); } } }
    /// Everything that drives and walks into one of the sun's maps, after `send`. f: the frame of that map
    pub fn cast<'a>(&self, own: &Model, model: &dyn Fn(usize) -> Option<&'a Model>, piece: &dyn Fn(usize) -> u32, f: u64) {
        #[repr(C)] #[derive(Clone, Copy)] struct Body { f: u64, at: u64, place: u32, pad: u32 } let g = gpu(); g.bind(&self.cast[0]); if own.simple.1 > 0 { g.push(&Body { f, at: own.simple.0, place: 0, pad: 0 }); g.draw(own.simple.1, 1); }
        let near: Vec<_> = self.others.iter().filter(|o| !o.card && len([o.places[0][12] - self.eye[0], o.places[0][13] - self.eye[1], o.places[0][14] - self.eye[2]]) < 90.).filter_map(|o| Some((o, model(o.k)?))).collect();
        for (o, m) in near.iter().filter(|q| q.1.simple.1 > 0) { g.push(&Body { f, at: m.simple.0, place: o.first, pad: 0 }); g.draw(m.simple.1, 1); }
        g.bind(&self.cast[1]); for (o, m) in near.iter().filter(|q| q.1.simple.1 == 0) { g.push(&Go { f, piece: piece(o.k), pad: o.first }); g.index(m.data.buf, m.index); for i in 0..m.solid { let (at, count) = m.lods[i][0]; g.draw_indexed(count, at, i as u32); } }
    }
    /// The car for the rays, after `fill`. first: place of the car in the list, rich: as it is, else the simpler body that throws the game's shadow
    pub fn stand(&self, model: &Model, first: u32, rich: bool, all: &mut Vec<Stand>) { if let (false, Some(a)) = (rich, &model.shade) { let m = &self.places[0]; all.push(Stand { m: std::array::from_fn(|j| m[j % 4 * 4 + j / 4] as f32), id: first, mask: 2, at: a.at }); return; } for (i, (k, _, a)) in model.parts.iter().enumerate() { let m = &self.places[*k as usize]; all.push(Stand { m: std::array::from_fn(|j| m[j % 4 * 4 + j / 4] as f32), id: first + 1 + i as u32, mask: 2, at: a.at }); } }
    /// clear: only what can be seen through, else only the rest. piece: place of the car in the list, rich: glass shows what rays find, else no cabin: seen from outside the game draws only the outer shape, which has simple seats of its own
    pub fn draw(&self, model: &Model, f: u64, piece: u32, clear: bool, rich: bool) {
        let g = gpu(); g.bind(if clear { &self.clear[rich as usize] } else { &self.solid }); g.push(&Go { f, piece, pad: 0 }); g.index(model.data.buf, model.index);
        for i in if clear { model.solid..model.draws.len() } else { 0..model.solid } { let d = &model.draws[i]; let k = d.material as usize; if !self.shows(model, k, rich) { continue; } let (at, count) = model.lods[i][0]; g.draw_indexed(count, at, i as u32); }
    }
    /// Is this material of the player's car drawn. From the driver's seat the game draws the entry of the interior alone: it has a bonnet, doors, pillars and mirrors of its own, and the outer shape has simple seats, a dashboard and a wheel in the same places
    /// (driversf-forza, research/cockpit.md, "What DSF draws", seen there in the running game). A car from outside that brings no interior shows all it has. Left out: the glass, here it would be too dark to drive
    fn shows(&self, model: &Model, k: usize, rich: bool) -> bool { visible(self.within, rich, model.cabin.contains(&true), model.cabin[k], model.materials[k].prog == 1) }
    /// The same picture under the cars of the traffic (place on the ground, axes, size), flat between their wheels
    pub fn spots(&self, all: &[(V3, [V3; 3], crate::traffic::Size)], cam: &Cam, f: u64) {
        let g = gpu(); g.bind(&self.blob); for (pos, [x, y, z], s) in all {
            let (hx, hz, mz) = ((s.hi[0] - s.lo[0]) / 2., (s.hi[2] - s.lo[2]) / 2., (s.hi[2] + s.lo[2]) / 2.); let long = (s.front - s.rear) / 0.4594; let from = s.rear - 0.2872 * long - mz; let far = len(sub(*pos, cam.eye)); let mut out: Vec<f32> = vec![];
            for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., -1.), (1., 1.), (-1., 1.)] { let (a, b) = (a * (hx + 0.7), b * (hz + 0.7)); let p = sub(add(add(add(*pos, *x, a), *z, b + mz), *y, 0.012), cam.eye); out.extend([p[0], p[1], p[2], a, b, 1.].map(|v| v as f32)); }
            g.push(&Blot { f, sheet: g.put(bytes(&out)).2, push: (NEAR / (far * far).max(1.) * 0.12) as f32, half: [hx as f32, hz as f32], sweep: [0.; 2], soft: self.soft.tex, wide: ((hx * 1.64 - 0.128) / 0.4965) as f32, from: from as f32, to: (from + long) as f32, sunny: 0, pad: 0 }); g.draw(6, 1);
        }
    }
    /// The shadow of the original look: the game's picture of it (BlobShadowsHigh) laid on the ground, without rays also a simple shadow from the sun.
    /// Four darker spots of the picture lie under the wheels. The places of the spots measured in the game on cars 62, 184 and 280, the size from the wheels is mine: up to 8 cm off
    pub fn draw_shadow(&self, land: &dyn Land, c: &Vehicle, s: &Pose, cam: &Cam, f: u64, sunny: bool) {
        let (hx, hz, mz) = ((c.hi[0] - c.lo[0]) / 2., (c.hi[2] - c.lo[2]) / 2., (c.hi[2] + c.lo[2]) / 2.); let q = norm([s.z[0], 0., s.z[2]]); let l = [q[2], 0., -q[0]]; let tall = c.hi[1] - c.lo[1] - 0.3; let pos = s.pos;
        let sun = [-0.25 / 0.76 * tall, 0., 0.6 / 0.76 * tall]; let foot = c.wheels.iter().map(|w| w.at[1] - w.r).fold(0., f64::min); let (mut from, mut to, mut half) = (0f64, 0f64, 0.); for w in &c.wheels { from = from.min(w.at[2]); to = to.max(w.at[2]); half += w.at[0].abs() / c.wheels.len() as f64; } let long = (to - from) / 0.4594; let from = from - 0.2872 * long - mz; let mut out: Vec<f32> = vec![]; // how far the roof's shadow moves along the ground
        for j in 0..NZ { for i in 0..NX {
            let a = (i as f64 / (NX - 1) as f64 * 2. - 1.) * (hx + tall + 0.5); let b = (j as f64 / (NZ - 1) as f64 * 2. - 1.) * (hz + tall + 0.5);
            let (x, z) = (pos[0] + l[0] * a + q[0] * (b + mz), pos[2] + l[2] * a + q[2] * (b + mz)); let h = land.ground(x, z, pos[1] + 0.4).filter(|g| pos[1] - g.h < 4.).map_or(pos[1] + c.lo[1], |g| g.h);
            let up = foot - dot([x - pos[0], h - pos[1], z - pos[2]], s.y); out.extend([x - cam.eye[0], h + 0.012 - cam.eye[1], z - cam.eye[2], a, b, 1. - (up / 1.5).clamp(0., 1.)].map(|v| v as f32));
        } }
        let two = |a: [f64; 2]| a.map(|x| x as f32);
        let g = gpu(); g.bind(&self.blob); g.push(&Blot { f, sheet: g.put(bytes(&out)).2, push: (self.d * 0.12) as f32, half: two([hx, hz]), sweep: two([dot(sun, l), dot(sun, q)]), soft: self.soft.tex, wide: ((half * 2. - 0.128) / 0.4965) as f32, from: from as f32, to: (from + long) as f32, sunny: sunny as u32, pad: 0 }); // 12 cm closer: the shadow mesh cuts through kerbs
        g.index(self.sheet.buf, 0); g.draw_indexed(((NX - 1) * (NZ - 1) * 6) as u32, 0, 0);
    }
}

#[cfg(test)] mod tests { use super::*;
    /// The needles are no body: in the open Buggy (293) a line from side to side met nothing but a needle, which then counted as its side. Needs the game
    #[test] fn a_needle_is_no_side_of_the_car() {
        let Ok(dir) = crate::data::need_game() else { return }; let c = crate::data::garage(&dir).unwrap().load(293, 0).unwrap(); let mut seen = 0;
        for m in &c.materials { for (k, t) in m.verts.chunks_exact(27).enumerate() { if !m.bend.get(k * 3).is_some_and(|b| crate::cars::needle(b.part)) { continue; } seen += 1; let at = |k: usize| (t[k] + t[k + 9] + t[k + 18]) as f64 / 3.; assert!(c.across(at(1), at(2)).iter().all(|x| (x - at(0)).abs() > 1e-4), "the needle at {:?}", [at(0), at(1), at(2)]); } } assert!(seen > 0);
    }
    /// From the driver's seat only the interior is drawn, and it is whole: a steering wheel that turns, a bonnet, needles. The user, 2027-01-01: the outer shape was drawn with it and its simple dashboard and wheel covered the real ones. Needs the game
    #[test] fn inside_is_the_interior_alone() {
        for rich in [false, true] { assert!(visible(true, rich, true, true, false) && !visible(true, rich, true, false, false), "the outer shape covers the cabin"); assert!(!visible(true, rich, true, true, true) && visible(true, rich, false, false, false)); assert!(visible(false, rich, true, false, true) && visible(false, rich, true, true, false) == rich); }
        let Ok(dir) = crate::data::need_game() else { return }; let g = crate::data::garage(&dir).unwrap();
        for id in [62, 130, 161, 181, 211, 213, 228, 259, 290, 292] {
            let c = g.load(id, 0).unwrap(); let (rim, seat) = (c.rim().unwrap(), c.seat().unwrap()); let furnished = c.materials.iter().any(|m| m.inside); let (mut wheel, mut ahead, mut needles) = (0, false, 0);
            for m in c.materials.iter().filter(|m| visible(true, false, furnished, m.inside, m.kind == Kind::Glass)) { assert!(m.inside, "{id}: {} is outside", m.name); let n = m.groups[0].2 as usize; wheel += rim.own(&m.verts[..n * 9]).iter().filter(|w| **w).count(); ahead |= m.verts.chunks_exact(9).any(|v| v[2] as f64 > seat.at[2] + 1.); needles += m.bend.iter().filter(|b| (crate::cars::NEEDLE..crate::cars::STILL).contains(&b.part)).count(); }
            println!("{id}: {wheel} triangles of the wheel, {needles} points of needles, {:?}", c.gauges); assert!(wheel > 60 && ahead && needles > 0, "{id}");
        }
    }
    /// The mirror over the windscreen: in every interior, and it looks back. Needs the game
    #[test] fn every_cabin_has_a_mirror() {
        let Ok(dir) = crate::data::need_game() else { return }; let g = crate::data::garage(&dir).unwrap();
        for id in [62, 161, 200, 213, 259, 292] { let c = g.load(id, 0).unwrap(); let back = c.materials.iter().filter(|m| looking_glass(m)).flat_map(|m| m.verts[..m.groups[0].2 as usize * 9].chunks_exact(9)).filter(|v| v[0].abs() < 0.3 && v[5] < -0.8).count(); assert!(back >= 3, "{id}: {back}"); assert!(c.materials.iter().all(|m| m.inside || !looking_glass(m)));
            let seat = c.seat().unwrap(); let eye = add(seat.at, [0., 0.65, 0.1], 1.); let [at, n] = glasses(&c)[1].unwrap(); let to = norm(sub(at, eye)); let seen = |n: V3| add(to, n, -2. * dot(to, n)); let now = seen(norm(add(n, aim(at, n, eye), 1.))); assert!(now[2] < -0.99 && now[0].abs() < 0.01, "{id}: {now:?}"); if id == 62 { assert!(seen(n)[0].abs() > 0.3, "it was straight"); for (k, out) in [(0, -1.), (2, 1.)] { let [at, n] = glasses(&c)[k].expect("a mirror at each door"); let to = norm(sub(at, eye)); let n = norm(add(n, aim(at, n, eye), 1.)); let d = add(to, n, -2. * dot(to, n)); assert!(d[2] < -0.98 && d[0] * out > 0.1, "{d:?}"); } } }
    }
    /// The needles by the game's rule: 95 degrees for 5000 a minute, 137 for 80 mph, between the ends of the dial
    #[test] fn needles_turn() {
        let ends = [800., 6000., 0., 255.]; let g = |kind, sweep| crate::cars::Gauge { at: [0.3, 0.8, 0.5], axis: [0., 0., 1.], kind, sweep }; let near = |a: f64, deg: f64| assert!((a.to_degrees() - deg).abs() < 1e-3, "{} {deg}", a.to_degrees());
        near(g(1, 95.).angle(5000., 0., ends), 95.); near(g(1, 95.).angle(0., 0., ends), 15.2); near(g(1, 95.).angle(9000., 0., ends), 114.); near(g(2, 137.).angle(0., -80. / 2.23704, ends), 137.); near(g(3, 90.).angle(5000., 50., ends), 0.);
        let m = g(2, 90.).turned(std::f64::consts::FRAC_PI_2); let p = |v: V3| [0, 1, 2].map(|k| m[k] * v[0] + m[k + 4] * v[1] + m[k + 8] * v[2] + m[k + 12]); let (a, b) = (p([0.3, 0.8, 0.5]), p([0.4, 0.8, 0.5])); assert!(len(sub(a, [0.3, 0.8, 0.5])) < 1e-9 && len(sub(b, [0.3, 0.9, 0.5])) < 1e-9, "{a:?} {b:?}");
    }
}
