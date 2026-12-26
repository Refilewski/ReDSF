//! Draws the car and its shadow. Shaders: car.vert, car.frag, surface.glsl; blob for the shadow of the original look. Lighting and material formulas: the game's shaders as described in
//! driversf-forza (MIT), research/paint-re.md, "ClearDay" constants. The sky in the reflections and the shadow under the car are mine.
use crate::{cars::{Car, Kind, Mask, Paint}, city::{Draw, Entry}, collision::Land, gpu::*, math::*, pack::Res, render::*, spv, vehicle::Vehicle, vk::*};

/// How the car stands at the drawn moment, between two steps of the physics
pub struct Pose { pub part: f64, pub pos: V3, pub x: V3, pub y: V3, pub z: V3, pub steer: f64, pub wheels: Vec<[f64; 2]> } // wheels: height, turn

/// The same as CarMaterial in common.glsl
#[repr(C)] #[derive(Clone, Copy)] struct Material { tex: u32, prog: u32, packed: u32, inside: u32, spec: [f32; 4], reflect: [f32; 3], push: f32, base: [f32; 3], lamp: u32 }
/// solid: how many of the draws, the first ones, cannot be seen through. parts: the body and the wheels for the rays, with their lists of draws
pub struct Model { data: Buffer, split: [u64; 2], draws: Vec<Draw>, solid: usize, parts: Vec<(u32, u64, Accel)>, _textures: Vec<Image>, pub paints: Vec<Paint>, pub paint: usize, pub bodies: usize, pub max: V3, pub hub_y: f64, hubs: Vec<V3> }

impl Model {
    pub fn load(c: &Car) -> Res<Model> {
        let mut textures = vec![];
        for t in &c.textures { // the ones without smaller versions get them here
            gpu().breathe()?; textures.push(match if t.mips() > 1 { Image::compressed(t, true)? } else { None } { Some(t) => t, None => { let i = t.rgba()?; Image::picture(i.w, i.h, &i.px, SRGB8, true)? } });
        }
        let mut order: Vec<_> = c.materials.iter().map(|m| (match m.kind { Kind::Paint => 0, Kind::Glass => 1, Kind::Decal => 3, _ => 2 }, m)).collect(); order.sort_by_key(|m| match m.0 { 3 => 1, 1 => 2, _ => 0 }); // transparent ones last
        let (mut data, mut draws, mut materials, mut solid) = (vec![], vec![], vec![], 0);
        for (i, (prog, m)) in order.into_iter().enumerate() {
            let first = (data.len() / 36) as u32; data.extend(bytes(&m.verts)); draws.extend(m.groups.iter().map(|g| Draw { material: i as u32, first: first + g.1 as u32, part: (g.0 + 1) as u32, count: g.2 as u32 })); if prog == 0 || prog == 2 { solid = draws.len(); }
            materials.push(Material { tex: m.tex.map_or(!0, |t| textures[t].tex), prog, packed: m.packed as u32, inside: m.inside as u32, spec: [m.spec as f32, m.spec_power as f32, match m.mask { Mask::Green => 1., Mask::Alpha => 2., Mask::None => 0. }, 0.], reflect: f3([m.reflect, m.f0, m.fresnel]),
                push: if m.inside { 0.06 } else if prog == 3 { -0.004 } else { 0. }, base: f3(m.colour), lamp: (m.kind == Kind::Lights) as u32 }); // interior 6 cm farther, decals 4 mm closer
        }
        data.resize(data.len().next_multiple_of(16), 0); let a = data.len() as u64; data.extend(bytes(&draws)); let b = data.len() as u64; data.extend(bytes(&materials)); 
        let mut own = vec![]; for k in 0..=c.drive.wheels.len() as u32 { let d: Vec<Draw> = draws[..solid].iter().filter(|d| d.part == k).copied().collect(); if !d.is_empty() { own.push((k, data.len() as u64, d.clone())); data.extend(bytes(&d)); } }
        let to = Buffer::new(data.len() as u64)?; gpu().breathe()?; gpu().write(&to, 0, &data); gpu().wait(); let mut parts = vec![];
        if gpu().ray { for (k, at, d) in own { let s: Vec<Shape> = d.iter().map(|d| Shape { points: to.at + d.first as u64 * 36, stride: 36, last: d.count - 1, index: 0, count: d.count, solid: true }).collect(); parts.push((k, to.at + at, Accel::shapes(&s)?)); } gpu().wait(); }
        let red = Paint { c2: [0.3, 0.02, 0.02], c3: [0.3, 0.02, 0.02], power: 1., bias: 0., reflect: 0.5, reflect_power: 1., sheen: 0.1, sheen_power: 5. };
        Ok(Model { data: to, split: [a, b], draws, solid, parts, _textures: textures, paints: if c.paints.is_empty() { vec![red] } else { c.paints.clone() }, paint: 0, bodies: c.bodies, max: c.drive.max, hub_y: c.drive.hub_y, hubs: c.drive.wheels.iter().map(|w| w.0).collect() })
    }
    /// For the list of pieces: the whole car, then its parts for the rays
    pub fn entries(&self) -> Vec<Entry> { let e = |draws| Entry { verts: self.data.at, index: 0, draws, cell: 0, car: 1 }; [e(self.data.at + self.split[0])].into_iter().chain(self.parts.iter().map(|p| e(p.1))).collect() }
    /// Places of the body and the wheels
    fn poses(&self, c: &Vehicle, s: &Pose) -> (M4, Vec<M4>) {
        let body = matrix(s.x, s.y, s.z, sub(s.pos, add(add(mulk(s.x, c.com[0]), s.y, c.com[1]), s.z, c.com[2])));
        let wheels = c.wheels.iter().zip(&s.wheels).zip(&self.hubs).map(|((w, &[up, spin]), &h)| {
            let (a, k) = (if w.front { s.steer } else { 0. }, spin);
            let turn = matrix([a.cos(), 0., -a.sin()], [0., 1., 0.], [a.sin(), 0., a.cos()], [h[0], self.hub_y + up, h[2]]); let roll = matrix([1., 0., 0.], [0., k.cos(), k.sin()], [0., -k.sin(), k.cos()], [0.; 3]);
            mul(&mul(&mul(&body, &turn), &roll), &matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], mulk(h, -1.)))
        }).collect();
        (body, wheels)
    }
}

const NX: usize = 7; const NZ: usize = 11;
/// moves: where the body and the wheels were in the last frame, seen from its camera
pub struct CarPainter { solid: Pipe, clear: [Pipe; 2], blob: Pipe, sheet: Buffer, moves: Vec<[f32; 16]>, places: Vec<M4>, d: f64 }
impl CarPainter {
    pub fn new() -> Res<CarPainter> {
        let g = gpu(); let mut t: Vec<u32> = vec![]; for j in 0..NZ - 1 { for i in 0..NX - 1 { let a = (j * NX + i) as u32; let n = NX as u32; t.extend([a, a + 1, a + n, a + 1, a + n + 1, a + n]); } } let sheet = Buffer::new(t.len() as u64 * 4)?; g.write(&sheet, 0, bytes(&t)); g.wait();
        let vs = spv!("car.vert"); let clear = Look { colours: &[HALF], cull: false, blend: true, write: false, ..Look::default() };
        Ok(CarPainter { solid: g.graphics(&Look { vs, fs: spv!("car.frag"), colours: &PARTS, cull: false, ..Look::default() })?, clear: [g.graphics(&Look { vs, fs: spv!("car.frag.forward"), ..clear })?, g.graphics(&Look { vs, fs: if g.ray { spv!("car.frag.rays") } else { spv!("car.frag.forward") }, ..clear })?], blob: g.graphics(&Look { vs: spv!("blob.vert"), fs: spv!("blob.frag"), ..clear })?, sheet, moves: vec![], places: vec![], d: 1. })
    }
    pub fn cut(&mut self) { self.moves.clear(); }
    /// The car's part of the frame's numbers. cell: the light map under the car
    pub fn fill(&mut self, f: &mut Frame, model: &Model, car: &Vehicle, pose: &Pose, cam: &Cam, cell: u32) {
        let (body, wheels) = model.poses(car, pose); self.places = [body].into_iter().chain(wheels).collect(); let now: Vec<[f32; 16]> = self.places.iter().map(|m| { let mut m = *m; for k in 0..3 { m[12 + k] -= cam.eye[k]; } f16(&m) }).collect(); if self.moves.len() != now.len() { self.moves = now.clone(); }
        let both: Vec<[f32; 16]> = now.iter().zip(&self.moves).flat_map(|(a, b)| [*a, *b]).collect(); f.moves = gpu().put(bytes(&both)).2; self.moves = now; f.car_materials = model.data.at + model.split[1]; f.car_cell = cell; let d = len(sub(cam.eye, pose.pos)); self.d = NEAR / (d * d);
        let k = &model.paints[model.paint]; f.c2 = f3(k.c2); f.c3 = f3(k.c3); f.paint = [k.power, k.bias, k.reflect, k.reflect_power].map(|x| x as f32); f.coat = [k.sheen, k.sheen_power, self.d, 0.].map(|x| x as f32);
    }
    /// The car for the rays, after `fill`. first: place of the car in the list
    pub fn stand(&self, model: &Model, first: u32, all: &mut Vec<Stand>) { for (i, (k, _, a)) in model.parts.iter().enumerate() { let m = &self.places[*k as usize]; all.push(Stand { m: std::array::from_fn(|j| m[j % 4 * 4 + j / 4] as f32), id: first + 1 + i as u32, mask: 2, at: a.at }); } }
    /// clear: only what can be seen through, else only the rest. piece: place of the car in the list, rich: glass shows what rays find
    pub fn draw(&self, model: &Model, f: u64, piece: u32, clear: bool, rich: bool) {
        let g = gpu(); g.bind(if clear { &self.clear[rich as usize] } else { &self.solid }); g.push(&Go { f, piece, pad: 0 }); let cmd = g.cmd();
        for i in if clear { model.solid..model.draws.len() } else { 0..model.solid } { let d = &model.draws[i]; g.d.vkCmdDraw(cmd, d.count, 1, d.first, i as u32); }
    }
    /// The shadow of the original look
    pub fn draw_shadow(&self, land: &dyn Land, c: &Vehicle, s: &Pose, cam: &Cam, f: u64) {
        let (hx, hz, mz) = ((c.hi[0] - c.lo[0]) / 2., (c.hi[2] - c.lo[2]) / 2., (c.hi[2] + c.lo[2]) / 2.); let q = norm([s.z[0], 0., s.z[2]]); let l = [q[2], 0., -q[0]]; let tall = c.hi[1] - c.lo[1] - 0.3; let pos = s.pos;
        let sun = [-0.25 / 0.76 * tall, 0., 0.6 / 0.76 * tall]; let mut out: Vec<f32> = vec![]; // how far the roof's shadow moves along the ground
        for j in 0..NZ { for i in 0..NX {
            let a = (i as f64 / (NX - 1) as f64 * 2. - 1.) * (hx + tall + 0.5); let b = (j as f64 / (NZ - 1) as f64 * 2. - 1.) * (hz + tall + 0.5);
            let (x, z) = (pos[0] + l[0] * a + q[0] * (b + mz), pos[2] + l[2] * a + q[2] * (b + mz)); let h = land.ground(x, z, pos[1] + 0.4).filter(|g| pos[1] - g.h < 4.).map_or(pos[1] + c.lo[1], |g| g.h);
            out.extend([x - cam.eye[0], h + 0.012 - cam.eye[1], z - cam.eye[2], a, b].map(|v| v as f32));
        } }
        #[repr(C)] #[derive(Clone, Copy)] struct Push { f: u64, sheet: u64, push: f32, half: [f32; 2], sweep: [f32; 2], pad: f32 } let two = |a: [f64; 2]| a.map(|x| x as f32);
        let g = gpu(); g.bind(&self.blob); g.push(&Push { f, sheet: g.put(bytes(&out)).2, push: (self.d * 0.12) as f32, half: two([hx, hz]), sweep: two([dot(sun, l), dot(sun, q)]), pad: 0. }); // 12 cm closer: the shadow mesh cuts through kerbs
        g.d.vkCmdBindIndexBuffer(g.cmd(), self.sheet.buf, 0, VK_INDEX_TYPE_UINT32); g.d.vkCmdDrawIndexed(g.cmd(), ((NX - 1) * (NZ - 1) * 6) as u32, 1, 0, 0, 0);
    }
}
