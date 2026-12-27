//! Draws the car and its shadow. Shaders: car.vert, car.frag, surface.glsl; blob for the shadow of the original look. Lighting and material formulas: the game's shaders as described in
//! driversf-forza (MIT), research/paint-re.md, "ClearDay" constants. The sky in the reflections and the shadow under the car are mine.
use crate::{cars::{Rim, Bend, Car, Kind, Mask, Paint, Panel, NONE}, damage::{around, Damage, Part, Place}, city::{Draw, Entry}, collision::Land, gpu::*, math::*, pack::{to_half, Res}, render::*, spv, vehicle::Vehicle, vk::*};

/// How the car stands at the drawn moment, between two steps of the physics
#[derive(Clone)] pub struct Pose { pub part: f64, pub pos: V3, pub x: V3, pub y: V3, pub z: V3, pub steer: f64, pub wheels: Vec<[f64; 3]>, pub panels: Vec<Place> } // wheels: height, turn, how far the tyre is bent sideways

/// The same as CarMaterial in common.glsl
#[repr(C)] #[derive(Clone, Copy)] struct Material { tex: u32, prog: u32, packed: u32, inside: u32, spec: [f32; 4], reflect: [f32; 3], push: f32, base: [f32; 3], lamp: u32, shine: [f32; 4], sharp: [f32; 4], filters: u32, sharper: f32, c2: [f32; 3], cell: u32, c3: [f32; 3], marks: u32, paint: [f32; 4], coat: [f32; 4], soil: [f32; 2] }
/// solid: how many of the draws, the first ones, cannot be seen through. parts: the body, the wheels and the loose panels for the rays, with their lists of draws. shape, bend, glass: for each draw what is needed to dent it
pub struct Model { rim: Rim, data: Buffer, split: u64, materials: Vec<Material>, draws: Vec<Draw>, solid: usize, cabin: Vec<bool>, shade: Option<Accel>, parts: Vec<(u32, u64, Accel)>, _textures: Vec<Image>, pub paints: Vec<Paint>, pub paint: usize, pub bodies: usize, pub max: V3, /* the player's: how dusty it is */ pub dust: f64, low: f64, pub hub_y: f64, hubs: Vec<V3>, panels: Vec<Panel>, whole: Vec<Whole>, shown: Vec<Part>, scratches: Option<Image> }
/// Undamaged points of one draw. bend: empty for wheels
struct Whole { verts: Vec<f32>, bend: Vec<Bend>, glass: bool }
impl Whole {
    fn touches(&self, new: &[Part], old: &[Part]) -> bool { let mut last = NONE; self.bend.iter().any(|b| { if b.panel == last { return false; } last = b.panel; new.get(b.panel as usize).zip(old.get(b.panel as usize)).is_some_and(|(a, b)| (a.low, a.high, a.crack) != (b.low, b.high, b.crack)) }) }
    /// As the shaders read them: position, normal, uv, uv of the scratches, sky light (8 bits) with the lamp (8) and the damage (16). The maths is the game's own vertex shader's (driversf-forza, research/damage.md)
    fn points(&self, parts: &[Part], wide: f64) -> Vec<u32> {
        let half = |a: f32, b: f32| to_half(a as f64) as u32 | (to_half(b as f64) as u32) << 16; let part = |x: f32| (x.clamp(0., 1.) * 65535. + 0.5) as u32; let mut out = Vec::with_capacity(self.verts.len());
        for (i, v) in self.verts.chunks_exact(9).enumerate() {
            let (mut p, mut n, mut hurt, mut lower, mut scratch, mut lamp) = ([v[0], v[1], v[2]], [v[3], v[4], v[5]], 0f32, 0f32, [0f32; 2], 0);
            if let Some(b) = self.bend.get(i) {
                (scratch, lamp) = (b.scratch, b.lamp as u32);
                if let Some(q) = parts.get(b.panel as usize) { if self.glass { lower = q.crack as f32 * 0.25; } hurt = q.at(p[0] as f64 / wide) as f32; if hurt > 0. { p = std::array::from_fn(|k| p[k] + (b.to[k] - p[k]) * hurt); let (a, c) = (b.turn[0] + b.turn[2] * hurt, b.turn[1] + b.turn[3] * hurt); if b.turn != [0.; 4] { n = [a.sin() * c.sin(), a.cos(), a.sin() * c.cos()]; } } }
            }
            out.extend(p.map(f32::to_bits)); out.extend(n.map(f32::to_bits)); out.extend([half(v[6], v[7] + lower), half(scratch[0], scratch[1]), (v[8].clamp(0., 1.) * 255. + 0.5) as u32 | lamp << 8 | part(hurt) << 16]);
        }
        out
    }
}

impl Model {
    /// large: with the textures from hd.py, where they are there
    pub fn load(c: &Car, large: bool) -> Res<Model> {
        let mut textures = vec![]; let dir = if large { crate::hd::folder() } else { None };
        for (u, t) in &c.textures { // the ones without smaller versions get them here
            let more = dir.as_ref().and_then(|d| crate::hd::read(d, *u)); let t = more.as_ref().unwrap_or(t); gpu().breathe()?; textures.push(match if t.mips() > 1 { Image::compressed(t, true)? } else { None } { Some(t) => t, None => { let i = t.rgba()?; Image::picture(i.w, i.h, &i.px, SRGB8, true)? } });
        }
        let scratches = match &c.scratches { Some((u, t)) => { let more = dir.as_ref().and_then(|d| crate::hd::read(d, *u)); let t = more.as_ref().unwrap_or(t); Some(match if t.mips() > 1 { Image::compressed(t, false)? } else { None } { Some(t) => t, None => { let i = t.rgba()?; Image::picture(i.w, i.h, &i.px, RGBA8, true)? } }) } None => None };
        let mut order: Vec<_> = c.materials.iter().map(|m| (match m.kind { Kind::Paint => 0, Kind::Glass => 1, Kind::Decal => 3, _ => 2 }, m)).collect(); order.sort_by_key(|m| match m.0 { 3 => 1, 1 => 2, _ => 0 }); let cabin = order.iter().map(|m| m.1.inside).collect(); // transparent ones last
        let (mut data, mut draws, mut materials, mut solid, mut whole) = (vec![], vec![], vec![], 0, vec![]); let wheels = c.drive.wheels.len() as u32; let rim = c.rim(); let wide = (c.drive.max[0] - c.drive.min[0]) / 2.; // the parts: body, wheels, panels
        for (i, (prog, m)) in order.into_iter().enumerate() {
            for &(wheel, from, count) in &m.groups {
                let mut piles: Vec<(u32, Whole)> = vec![]; let new = || Whole { verts: vec![], bend: vec![], glass: prog == 1 };
                if wheel >= 0 { let mut w = new(); w.verts.extend(&m.verts[from as usize * 9..(from + count) as usize * 9]); piles.push((wheel as u32 + 1, w)); } else { let held = rim.as_ref().map(|r| r.own(&m.verts[..count as usize * 9])); for t in (0..count as usize).step_by(3) { // each loose panel on its own
                    let b = m.bend[t].part; let k = if b == NONE && held.as_ref().is_some_and(|h| h[t / 3]) { wheels + 1 + c.panels.len() as u32 } else if b == NONE { 0 } else { wheels + 1 + b as u32 }; let j = piles.iter().position(|p| p.0 == k).unwrap_or_else(|| { piles.push((k, new())); piles.len() - 1 }); piles[j].1.verts.extend(&m.verts[t * 9..t * 9 + 27]); piles[j].1.bend.extend(&m.bend[t..t + 3]);
                } }
                for (part, w) in piles { draws.push(Draw { material: i as u32, first: (data.len() / 36) as u32, part, count: w.verts.len() as u32 / 9 }); data.extend(bytes(&w.points(&[], wide))); whole.push(w); }
            }
            if prog == 0 || prog == 2 { solid = draws.len(); }
            materials.push(Material { tex: m.tex.map_or(!0, |t| textures[t].tex), prog, packed: m.packed as u32, inside: m.inside as u32, spec: [m.spec as f32, m.spec_power as f32, match m.mask { Mask::Green => 1., Mask::Alpha => 2., Mask::None => 0. }, 0.], reflect: f3([m.reflect, m.f0, m.fresnel]),
                push: if m.inside { 0.06 } else if prog == 3 { -0.004 } else { 0. }, base: f3(m.colour), lamp: (m.kind == Kind::Lights) as u32, shine: m.shine.map(|x| x as f32), sharp: [m.sharp.0 as f32, m.sharp.1 as f32, match m.sharp.2 { Mask::Green => 1., Mask::Alpha => 2., Mask::None => 0. }, (m.kind == Kind::Chrome) as u32 as f32], filters: match m.filter { (0 | 1, ..) => 4, (a, true, _) => crate::city::sampler(a), (a, ..) => crate::city::sampler(a) + 2 }, sharper: m.filter.2, c2: [0.; 3], cell: 0, c3: [0.; 3], marks: !0, paint: [0.; 4], coat: [0.; 4], soil: [0.; 2] }); // interior 6 cm farther, decals 4 mm closer
        }
        data.resize(data.len().next_multiple_of(16), 0); let a = data.len() as u64; data.extend(bytes(&draws)); if materials.len() > 64 { return Err(format!("{} materials in a car, there is room for 64", materials.len())); }
        let mut own = vec![]; for k in 0..=wheels + 1 + c.panels.len() as u32 { let d: Vec<Draw> = draws[..solid].iter().filter(|d| d.part == k).copied().collect(); if !d.is_empty() { own.push((k, data.len() as u64, d.clone())); data.extend(bytes(&d)); } }
        let low = data.len() as u64; data.extend(bytes(&c.shade)); let points = c.shade.len() as u32 / 3;
        let to = Buffer::new(data.len() as u64)?; gpu().breathe()?; gpu().write(&to, 0, &data); gpu().wait(); let (mut parts, mut shade) = (vec![], None);
        if gpu().ray { if points > 0 { shade = Some(Accel::shapes(&[Shape { points: to.at + low, stride: 12, last: points - 1, index: 0, count: points, solid: true }])?); } for (k, at, d) in own { parts.push((k, to.at + at, trace(&to, &d)?)); } gpu().wait(); }
        let red = Paint { c2: [0.3, 0.02, 0.02], c3: [0.3, 0.02, 0.02], power: 1., bias: 0., reflect: 0.5, reflect_power: 1., sheen: 0.1, sheen_power: 5. };
        Ok(Model { data: to, split: a, materials, draws, solid, shade, parts, _textures: textures, paints: if c.paints.is_empty() { vec![red] } else { c.paints.clone() }, paint: 0, cabin, bodies: c.bodies, max: c.drive.max, dust: 0.12, low: c.drive.min[1], hub_y: c.drive.hub_y, hubs: c.drive.wheels.iter().map(|w| w.0).collect(), panels: c.panels.clone(), rim: rim.unwrap_or_else(|| Rim::usual([0.; 3])), whole, shown: vec![Part::default(); c.panels.len()], scratches })
    }
    /// Somebody on foot. For drawing he is one shape with bones; for the rays each bone has its own stiff piece
    pub fn person(f: &crate::people::Figure) -> Res<Model> {
        gpu().breathe()?; let skin = Image::picture(f.skin.w, f.skin.h, &f.skin.px, SRGB8, true)?; let half = |a: f32, b: f32| to_half(a as f64) as u32 | (to_half(b as f64) as u32) << 16; let mut by: Vec<Vec<u32>> = vec![vec![]; f.bones.len()];
        for t in f.tris.chunks_exact(3) { let mut much = [0u32; 16]; for &i in t { let v = &f.verts[i as usize]; much[v.3[0] as usize & 15] += v.4 as u32; much[v.3[1] as usize & 15] += 255 - v.4 as u32; } let b = (0..f.bones.len().min(16)).max_by_key(|&b| much[b]).unwrap_or(0); for &i in t { let v = &f.verts[i as usize]; by[b].extend(v.0.map(f32::to_bits)); by[b].extend(v.1.map(f32::to_bits)); by[b].extend([half(v.2[0], v.2[1]), v.3[0] as u32 | (v.3[1] as u32) << 8 | (v.4 as u32) << 16, 255]); } }
        let mut data: Vec<u8> = vec![]; let mut pieces = vec![]; for (k, w) in by.iter().enumerate().filter(|b| !b.1.is_empty()) { pieces.push(Draw { material: 0, first: (data.len() / 36) as u32, part: k as u32, count: w.len() as u32 / 9 }); data.extend(bytes(w)); } let draws = vec![Draw { material: 0, first: 0, part: 0, count: data.len() as u32 / 36 }];
        data.resize(data.len().next_multiple_of(16), 0); let split = data.len() as u64; data.extend(bytes(&draws)); let own = data.len() as u64; data.extend(bytes(&pieces)); let to = Buffer::new(data.len() as u64)?; gpu().write(&to, 0, &data); gpu().wait(); let mut parts = vec![]; if gpu().ray { for (i, d) in pieces.iter().enumerate() { parts.push((d.part, to.at + own + i as u64 * size_of::<Draw>() as u64, trace(&to, &[*d])?)); } gpu().wait(); }
        let materials = vec![Material { tex: skin.tex, filters: crate::city::sampler(4), ..BARE}];
        let none = Paint { c2: [0.; 3], c3: [0.; 3], power: 1., bias: 0., reflect: 0., reflect_power: 1., sheen: 0., sheen_power: 5. }; Ok(Model { dust: 0., low: 0., data: to, split, materials, draws, solid: 1, shade: None, parts, _textures: vec![skin], paints: vec![none], paint: 0, cabin: vec![false], bodies: 1, max: [0.3, 1.8, 0.3], hub_y: 0., hubs: vec![], panels: vec![], rim: Rim::usual([0.; 3]), whole: vec![], shown: vec![], scratches: None })
    }
    /// Dents the car after a blow: new points for what changed, also for the rays
    pub fn dent(&mut self, d: &Damage) -> Res<()> {
        if d.parts.iter().zip(&self.shown).all(|(a, b)| (a.low, a.high, a.crack) == (b.low, b.high, b.crack)) { return Ok(()); }
        let changed: Vec<usize> = (0..self.draws.len()).filter(|&i| self.whole[i].touches(&d.parts, &self.shown)).collect(); self.shown.clone_from(&d.parts); if changed.is_empty() { return Ok(()); }
        gpu().wait(); for &i in &changed { gpu().write(&self.data, self.draws[i].first as u64 * 36, bytes(&self.whole[i].points(&d.parts, d.wide()))); } gpu().wait();
        for (k, _, a) in &mut self.parts { if changed.iter().any(|&i| i < self.solid && self.draws[i].part == *k) { let own: Vec<Draw> = self.draws[..self.solid].iter().filter(|d| d.part == *k).copied().collect(); *a = trace(&self.data, &own)?; } } gpu().wait(); Ok(())
    }
    /// For the list of pieces: the whole car, then its parts for the rays
    pub fn entries(&self) -> Vec<Entry> { let e = |draws| Entry { verts: self.data.at, index: 0, draws, cell: 0, car: 1 }; [e(self.data.at + self.split)].into_iter().chain(self.parts.iter().map(|p| e(p.1))).collect() }
    /// The same for a car of the traffic: whole, on level springs. pos: the ground under the middle of the car
    pub fn plain(&self, pos: V3, [x, y, z]: [V3; 3], steer: f64, spin: f64, wheel: f64) -> Vec<M4> {
        let up = wheel - self.hub_y; let body = matrix(x, y, z, add(pos, y, up)); let mut all = vec![body]; let (s, c) = spin.sin_cos(); let roll = matrix([1., 0., 0.], [0., c, s], [0., -s, c], [0.; 3]);
        for h in &self.hubs { let (s, c) = if h[2] > 0. { steer } else { 0. }.sin_cos(); let turn = matrix([c, 0., -s], [0., 1., 0.], [s, 0., c], *h); all.push(mul(&mul(&mul(&body, &turn), &roll), &matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], mulk(*h, -1.)))); } all.extend(self.panels.iter().map(|_| body)); all.push(mul(&body, &self.rim.turned(steer))); all
    }
    /// Places of the body, the wheels and the panels
    fn poses(&self, c: &Vehicle, s: &Pose) -> Vec<M4> {
        let body = matrix(s.x, s.y, s.z, sub(s.pos, add(add(mulk(s.x, c.com[0]), s.y, c.com[1]), s.z, c.com[2])));
        // As in the game (0x873B00). Left out: it also lifts a leaning wheel, by up to 9 cm in some cars, and then the wheel hangs above the road
        let p = |i: usize| c.p(i); let wheels = s.wheels.iter().zip(&self.hubs).enumerate().map(|(i, (&[up, spin, flex], &h))| {
            let side = if h[0] < 0. { -1. } else { 1. }; let (arm, gain, level) = if h[2] < 0. { (p(591), p(592), p(593)) } else { (p(588), p(589), p(590)) };
            // the wheel leans as the spring gives way; a negative number means a solid axle, which leans as a whole
            let lean = if gain >= 0. { (up - level) * gain * side } else { ((up - c.mate(i).map_or(up, |m| s.wheels[m][0]) - level) * side).atan2(2. * h[0].abs()) }; let (sin, cos) = lean.sin_cos();
            // it is steered around a leaning axis a little towards the middle of the car
            let (a, axis, off) = (c.aim(i, s.steer), norm([-p(586) * side, 1., -p(587)]), [p(585) * side, 0., 0.]); let about = |v: V3| add(add(mulk(v, a.cos()), cross(axis, v), a.sin()), axis, dot(axis, v) * (1. - a.cos()));
            let at = add(add([h[0] + p(595) * flex, self.hub_y + up, h[2]], sub(about(off), off), 1.), about([(cos - 1.) * arm * side, 0., 0.]), 1.);
            let turn = matrix(about([cos, sin, 0.]), about([-sin, cos, 0.]), about([0., 0., 1.]), at); let k = spin; let roll = matrix([1., 0., 0.], [0., k.cos(), k.sin()], [0., -k.sin(), k.cos()], [0.; 3]);
            mul(&mul(&mul(&body, &turn), &roll), &matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], mulk(h, -1.)))
        });
        let mut all = vec![body]; all.extend(wheels); let first = all.len();
        for (i, q) in self.panels.iter().enumerate() { // the one it hangs on comes before it
            let on = q.over.map_or(body, |o| all[first + o]); all.push(match (s.panels.get(i), q.hinge) {
                (Some(&Place::Turned(a)), Some((at, axis, _))) => mul(&on, &matrix(around([1., 0., 0.], axis, a), around([0., 1., 0.], axis, a), around([0., 0., 1.], axis, a), sub(at, around(at, axis, a)))),
                (Some(&Place::Away(at, [x, y, z])), _) => matrix(x, y, z, sub(at, add(add(mulk(x, q.mid[0]), y, q.mid[1]), z, q.mid[2]))), _ => on,
            });
        }
        all.push(mul(&body, &self.rim.turned(s.steer * 2.))); all
    }
}

fn trace(to: &Buffer, d: &[Draw]) -> Res<Accel> { let s: Vec<Shape> = d.iter().map(|d| Shape { points: to.at + d.first as u64 * 36, stride: 36, last: d.count - 1, index: 0, count: d.count, solid: true }).collect(); Accel::shapes(&s) }

/// Something without a picture of its own: people and litter
const BARE: Material = Material { tex: !0, prog: 4, packed: 0, inside: 0, spec: [0.05, 12., 0., 0.], reflect: [0., 0., 5.], push: 0., base: [0.5; 3], lamp: 0, shine: [0.; 4], sharp: [0.05, 12., 0., 0.], filters: 0, sharper: 0., c2: [0.; 3], cell: 0, c3: [0.; 3], marks: !0, paint: [0.; 4], coat: [0.; 4], soil: [0.; 2] };
/// The materials of one car with its own paint, lights and place, at their numbers in the frame's list
fn dress(table: &mut Vec<Material>, at: usize, m: &Model, paint: usize, d: f64, lights: [f32; 2], cell: u32, dust: f64) {
    let k = &m.paints[paint.min(m.paints.len() - 1)]; let marks = m.scratches.as_ref().map_or(!0, |t| t.tex); if table.len() < at + m.materials.len() { if let Some(q) = m.materials.first() { table.resize(at + m.materials.len(), *q); } }
    for (i, q) in m.materials.iter().enumerate() { table[at + i] = Material { push: q.push * d as f32, c2: f3(k.c2), c3: f3(k.c3), paint: [k.power, k.bias, k.reflect, k.reflect_power].map(|x| x as f32), coat: [k.sheen as f32, k.sheen_power as f32, lights[0], lights[1]], cell, marks, soil: [dust as f32, m.low as f32], ..*q }; }
}
/// The number of the material `BARE` in the frame's list: the last one of the player's car
pub const LITTER: u32 = 63;
const NX: usize = 7; const NZ: usize = 11;
/// moves: where the body, the wheels and the panels were in the last frame, seen from its camera
pub struct CarPainter { solid: Pipe, clear: [Pipe; 2], blob: Pipe, soft: Image, sheet: Buffer, moves: Vec<[f32; 16]>, places: Vec<M4>, d: f64, table: Vec<Material>, all: Vec<[f32; 16]>, others: Vec<Shown>, was: std::collections::HashMap<u64, Vec<[f32; 16]>> }
/// Another car in the frame: its number in the list, where its places begin, the places themselves, is it near enough for the cabin, does the camera see it
struct Shown { k: usize, first: u32, places: Vec<M4>, near: bool, seen: bool }
/// Another car or somebody on foot as it is now. who: the same number in the next frame
pub struct Stands<'a> { pub who: u64, pub k: usize, pub model: &'a Model, pub paint: usize, pub places: Vec<M4>, pub mid: V3, pub brake: f64, pub back: bool, pub cell: u32 }
impl CarPainter {
    pub fn new(soft: &crate::pack::Dds) -> Res<CarPainter> {
        let g = gpu(); let mut t: Vec<u32> = vec![]; for j in 0..NZ - 1 { for i in 0..NX - 1 { let a = (j * NX + i) as u32; let n = NX as u32; t.extend([a, a + 1, a + n, a + 1, a + n + 1, a + n]); } } let sheet = Buffer::new(t.len() as u64 * 4)?; g.write(&sheet, 0, bytes(&t)); g.wait();
        let vs = spv!("car.vert"); let clear = Look { colours: &[HALF], cull: false, blend: true, write: false, ..Look::default() };
        Ok(CarPainter { solid: g.graphics(&Look { vs, fs: spv!("car.frag"), colours: &PARTS, cull: false, ..Look::default() })?, clear: [g.graphics(&Look { vs, fs: spv!("car.frag.forward"), ..clear })?, g.graphics(&Look { vs, fs: if g.ray { spv!("car.frag.rays") } else { spv!("car.frag.forward") }, ..clear })?], soft: Image::compressed(soft, true)?.ok_or("the shadow under a car is in an unknown format")?, blob: g.graphics(&Look { vs: spv!("blob.vert"), fs: spv!("blob.frag"), ..clear })?, sheet, moves: vec![], places: vec![], d: 1., table: vec![], all: vec![], others: vec![], was: Default::default() })
    }
    pub fn cut(&mut self) { self.moves.clear(); self.was.clear(); }
    /// The car's part of the frame's numbers. cell: the light map under the car
    pub fn fill(&mut self, f: &mut Frame, model: &Model, car: &Vehicle, pose: &Pose, cam: &Cam, cell: u32) {
        self.places = model.poses(car, pose); let now: Vec<[f32; 16]> = self.places.iter().map(|m| { let mut m = *m; for k in 0..3 { m[12 + k] -= cam.eye[k]; } f16(&m) }).collect(); if self.moves.len() != now.len() { self.moves = now.clone(); }
        let both: Vec<[f32; 16]> = now.iter().zip(&self.moves).flat_map(|(a, b)| [*a, *b]).collect(); self.all = both; self.moves = now; self.others.clear(); f.car_cell = cell; let d = len(sub(cam.eye, pose.pos)); self.d = NEAR / (d * d);
        let k = &model.paints[model.paint]; f.c2 = f3(k.c2); f.c3 = f3(k.c3); f.paint = [k.power, k.bias, k.reflect, k.reflect_power].map(|x| x as f32); f.coat = [k.sheen as f32, k.sheen_power as f32, self.d as f32, f32::from_bits(model.scratches.as_ref().map_or(!0, |t| t.tex))]; self.table.clear(); dress(&mut self.table, 0, model, model.paint, self.d, [f.set[1][0], f.set[1][2]], cell, model.dust); self.table.resize(64, BARE); self.table[LITTER as usize] = BARE;
    }
    /// Every other car, after `fill`
    pub fn others(&mut self, all: Vec<Stands>, cam: &Cam) {
        let ahead = mulk(norm(cross(cam.right, cam.up)), -1.); let mut was = std::collections::HashMap::new();
        for s in all { let away = sub(s.mid, cam.eye); let far = len(away); dress(&mut self.table, 64 * (s.k + 1), s.model, s.paint, NEAR / (far * far).max(1.), [s.brake as f32, s.back as u8 as f32], s.cell, ((s.who.wrapping_mul(0x9E3779B97F4A7C15) >> 40) & 255) as f64 / 255. * 0.75); let now: Vec<[f32; 16]> = s.places.iter().map(|m| { let mut m = *m; for k in 0..3 { m[12 + k] -= cam.eye[k]; } f16(&m) }).collect();
            let old = self.was.get(&s.who).filter(|o| o.len() == now.len()).cloned().unwrap_or_else(|| now.clone()); let first = self.all.len() as u32 / 2; self.all.extend(now.iter().zip(&old).flat_map(|(a, b)| [*a, *b])); was.insert(s.who, now); let d = dot(away, ahead); let seen = d > -5. && (far < 12. || d > far * 0.3) && far < 420.; self.others.push(Shown { k: s.k, first, places: s.places, near: far < 45., seen }); } self.was = was;
    }
    /// The place of the player's car
    pub fn body(&self) -> Option<M4> { self.places.first().copied() }
    /// Sends the materials and the places of all cars to the card
    pub fn send(&self, f: &mut Frame) { f.moves = gpu().put(bytes(&self.all)).2; f.car_materials = gpu().put(bytes(&self.table)).2; }
    /// Draws the others. model: by the number in the list
    pub fn draw_others<'a>(&self, model: &dyn Fn(usize) -> Option<&'a Model>, f: u64, piece: &dyn Fn(usize) -> u32, clear: bool, rich: bool) {
        let g = gpu(); g.bind(if clear { &self.clear[rich as usize] } else { &self.solid }); for o in self.others.iter().filter(|o| o.seen) { let Some(m) = model(o.k) else { continue }; g.push(&Go { f, piece: piece(o.k), pad: o.first }); for i in if clear { m.solid..m.draws.len() } else { 0..m.solid } { let d = &m.draws[i]; if (!rich || !o.near) && m.cabin[d.material as usize] { continue; } g.d.vkCmdDraw(g.cmd(), d.count, 1, d.first, i as u32); } }
    }
    pub fn stand_others<'a>(&self, model: &dyn Fn(usize) -> Option<&'a Model>, piece: &dyn Fn(usize) -> u32, rich: bool, all: &mut Vec<Stand>) { for o in &self.others { let Some(m) = model(o.k) else { continue }; let first = piece(o.k); let mut put = |at: u64, id: u32, m: &M4| all.push(Stand { m: std::array::from_fn(|j| m[j % 4 * 4 + j / 4] as f32), id, mask: 2, at }); if let (false, Some(a)) = (rich, &m.shade) { put(a.at, first, &o.places[0]); continue; } for (i, (k, _, a)) in m.parts.iter().enumerate().take(crate::city::PIECES - 1) { put(a.at, first + 1 + i as u32, &o.places[*k as usize]); } } }
    /// The car for the rays, after `fill`. first: place of the car in the list, rich: as it is, else the simpler body that throws the game's shadow
    pub fn stand(&self, model: &Model, first: u32, rich: bool, all: &mut Vec<Stand>) { if let (false, Some(a)) = (rich, &model.shade) { let m = &self.places[0]; all.push(Stand { m: std::array::from_fn(|j| m[j % 4 * 4 + j / 4] as f32), id: first, mask: 2, at: a.at }); return; } for (i, (k, _, a)) in model.parts.iter().enumerate() { let m = &self.places[*k as usize]; all.push(Stand { m: std::array::from_fn(|j| m[j % 4 * 4 + j / 4] as f32), id: first + 1 + i as u32, mask: 2, at: a.at }); } }
    /// clear: only what can be seen through, else only the rest. piece: place of the car in the list, rich: glass shows what rays find, else no cabin: seen from outside the game draws only the outer shape, which has simple seats of its own
    pub fn draw(&self, model: &Model, f: u64, piece: u32, clear: bool, rich: bool) {
        let g = gpu(); g.bind(if clear { &self.clear[rich as usize] } else { &self.solid }); g.push(&Go { f, piece, pad: 0 }); let cmd = g.cmd();
        for i in if clear { model.solid..model.draws.len() } else { 0..model.solid } { let d = &model.draws[i]; if !rich && model.cabin[d.material as usize] { continue; } g.d.vkCmdDraw(cmd, d.count, 1, d.first, i as u32); }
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
        #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, sheet: u64, push: f32, half: [f32; 2], sweep: [f32; 2], soft: u32, wide: f32, from: f32, to: f32, sunny: u32, pad: u32 } let two = |a: [f64; 2]| a.map(|x| x as f32);
        let g = gpu(); g.bind(&self.blob); g.push(&Push { f, sheet: g.put(bytes(&out)).2, push: (self.d * 0.12) as f32, half: two([hx, hz]), sweep: two([dot(sun, l), dot(sun, q)]), soft: self.soft.tex, wide: ((half * 2. - 0.128) / 0.4965) as f32, from: from as f32, to: (from + long) as f32, sunny: sunny as u32, pad: 0 }); // 12 cm closer: the shadow mesh cuts through kerbs
        g.d.vkCmdBindIndexBuffer(g.cmd(), self.sheet.buf, 0, VK_INDEX_TYPE_UINT32); g.d.vkCmdDrawIndexed(g.cmd(), ((NX - 1) * (NZ - 1) * 6) as u32, 1, 0, 0, 0);
    }
}
