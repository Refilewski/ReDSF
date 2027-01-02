//! The whole city from Install/san_francisco.dngc: 532 cells of 512 m with everything that stands in them, the plain shapes for the distance, light maps and collision.
//! Rewritten from dsf-enhanced (MIT, Copyright (c) 2026 xob0t), tools/worldlod: formats/{archive,gebi,modl}.py, materials.py, plus our former exporters.
//! `check_data.py` compares every cell with those programs.
//!
//! Vertex, 32 bytes:  +0 f32 x3 place in the world   +12 f16 x4 uv, uv2   +20 f16 x2 uv3   +24 i8 x4 normal; w: height of the leaf in the crown
//!                    +28 u8 x4 depends on the material: sky light, sun, atlas tile x, y or blend weight
use crate::{collision::CellData, math::{V3, add, len}, pack::*};
use std::{collections::HashMap, path::Path, sync::Arc};

pub const CELL: f64 = 512.;
/// The map of the sea: metres of a square, how many of them on a side
pub const WET: f64 = 4.; pub const WET_N: usize = 2560;
const ATLAS: Uid = 0x000000C80003FFFC; // the only 4096 texture: 32 x 32 facade tiles
const POSITION: u32 = 0; const NORMAL: u32 = 5; const UV0: u32 = 8; const UV1: u32 = 9; const LIGHT_UV: u32 = 11; const COLOUR: u32 = 19; // what a number in a vertex means
/// Where a material takes its light from: read from the names of the constants in its GPU program
pub mod light { pub const VERTEX: i32 = 0; pub const WALLS: i32 = 1; pub const TOP: i32 = 2; pub const ONE_SAMPLE: i32 = 3; pub const UNLIT: i32 = 4; pub const OPEN_SKY: i32 = 5; pub const FAR: i32 = 6; } // FAR: the hills and the sea around the city, with one light map of their own

pub mod gates;
pub struct Material { pub uid: Uid, pub path: String, pub light: i32, pub leaf: bool, pub shadowed: bool, pub window: bool, pub stained: bool, pub even: bool, pub masked: bool, pub shaped: bool, values: Values } // leaf: leaves turned towards the camera; shadowed, window, stained: the game's program for it uses the shadow map, reflects a picture, has spots of the size of a street; even: does not look at where the sun is, only at the light; masked: the texture says where the fine detail lies; shaped: its alpha is only the shape, the shine and the mask are in red map (grass)
impl Material {
    /// The first number of a value
    pub fn number(&self, n: &str, or: f64) -> f64 { self.values.get(n).map_or(or, |(k, b)| if matches!(k, 1 | 3) { f32_(b, 0) as f64 } else { u32_(b, 0) as f64 }) }
    pub fn four(&self, n: &str, or: [f64; 4]) -> [f64; 4] { self.values.get(n).map_or(or, |(_, b)| [0, 4, 8, 12].map(|o| f32_(b, o) as f64)) }
    pub fn texture(&self, n: &str) -> Uid { self.values.get(n).filter(|v| v.0 == 9).map_or(0, |(_, b)| u64_(b, 0)) }
    /// How the game reads a picture, set apart for each: 0 the first, 1 the second one. Anisotropy, and how much sharper it is (a level)
    pub fn filter(&self, k: usize) -> (u32, f32) { let id = ["fdb50002", "f4266a21"][k]; let get = |n: &str| self.values.get(&format!("{n} {id}")).map_or(0, |(_, b)| u32_(b, 8)); (get("ss_maxanisotropy"), get("ss_mipmaplodbias") as i32 as f32 / 65536.) }
    /// Is the fine pattern (g_texClosedupDetailedMap) laid by the place in the world, seen from above, or by the uv of the shape. Read from the programs of all materials of the city
    pub fn detail_from_above(&self) -> bool {
        const SIDES: [&str; 6] = ["roads/freeway_concrete_side/", "roads/road_kerbs/", "terrain/gen_concrete_freewayside_new/", "terrain/road_concrete_freewayside/", "terrain/terr_freeway_concrete_01", "terrain/terr_kerbs/decal"];
        let p = self.path.as_str(); p.contains("rooftop_") || p == "trees/tree_branch_01.matxml" || (p.starts_with("roads/") || p.starts_with("terrain/")) && (self.light == light::TOP || p.contains("overpass") || p.contains("underbridge")) && !SIDES.iter().any(|s| p.starts_with(s))
    }
    /// The points carry a colour that the picture is multiplied by
    pub fn tinted(&self) -> bool { self.values.contains_key("g_vec4TintColour1_Alpha") && (self.light == light::WALLS || self.light == light::TOP) }
    /// The plain ground of the cells far away
    pub fn plain_ground(&self) -> bool { self.path == "terrain/vertcolourlowpolyterrrain.matxml" }
    /// Which picture is in one of the SLOTS of city.rs. Water has no lines and marks: its two maps of waves go there
    pub fn slot(&self, i: usize) -> Uid { self.texture(match i { 2 if self.wet() => "g_texNormalMap", 3 if self.wet() => "g_texNormalMap2", _ => crate::city::SLOTS[i] }) }
    /// The sea and the ponds
    pub fn wet(&self) -> bool { self.path.starts_with("water/") || self.path.contains("lowpolysea") }
    pub fn atlas(&self) -> bool { self.texture("g_texDiffuseMap") == ATLAS }
    pub fn blend(&self) -> bool { self.values.get("rs_alphablendenable").is_some_and(|(k, b)| if matches!(k, 1 | 3) { f32_(b, 4) == 1. } else { u32_(b, 4) == 1 }) && !self.path.contains("trafficlight") }
}
/// Lower case, without the folder of the level
fn short(path: &str) -> String {
    let p = path.replace('\\', "/").to_lowercase();
    for kind in ["materials", "textures"] { for perm in ["permanent/", ""] { if let Some(q) = p.strip_prefix(&format!("r:/resources/levels/san_francisco/{kind}/{perm}")) { return q.into(); } } } p
}
/// Names of constants in a GPU program: g_... and s_...
fn names(b: &[u8]) -> Vec<&[u8]> {
    let word = |c: u8| c == b'_' || c.is_ascii_alphanumeric(); let (mut out, mut i) = (vec![], 0);
    while i + 2 < b.len() { if matches!(b[i], b'g' | b's') && b[i + 1] == b'_' && word(b[i + 2]) { let n = b[i..].iter().take_while(|c| word(**c)).count(); out.push(&b[i..i + n]); i += n; } else { i += 1; } } out
}

struct Buffer { count: usize, stride: usize, parts: Vec<(u32, usize, u32, usize)>, data: Vec<u8> } // parts: semantic, how many numbers, type, offset
/// Numbers of one kind for every vertex
#[derive(Clone, Copy)]
struct Attr<'a> { b: &'a Buffer, n: usize, kind: u32, at: usize }
impl Buffer { fn attr(&self, semantic: u32) -> Option<Attr<'_>> { self.parts.iter().find(|p| p.0 == semantic).map(|p| Attr { b: self, n: p.1, kind: p.2, at: p.3 }) } }
impl Attr<'_> {
    fn get(&self, i: usize) -> [f32; 4] {
        let mut out = [0.; 4]; let (o, d) = (i * self.b.stride + self.at, &self.b.data);
        for (k, x) in out.iter_mut().enumerate().take(self.n) { *x = match self.kind { 1 => u16_(d, o + k * 2) as i16 as f32, 8 => from_half(u16_(d, o + k * 2)), 9 => f32_(d, o + k * 4), _ => d[o + k] as f32 }; } out
    }
    fn float(&self) -> bool { matches!(self.kind, 8 | 9) }
    fn bytes(&self) -> bool { matches!(self.kind, 2 | 6) }
}
struct Sub { material: Uid, vb: Uid, vb2: Uid, base: usize, base2: usize, ib: Uid, first: usize, count: usize }
struct Part { subs: Vec<Uid>, trailer: u32 } // subs: at every level of detail except 1, the replacement for far away; the others complement each other (trunk in one, crown in another)
#[derive(Default)]
struct Library { parts: HashMap<Uid, Part>, subs: HashMap<Uid, Sub>, vbs: HashMap<Uid, Buffer>, ibs: HashMap<Uid, Vec<u32>> }
impl Library {
    fn read(s: &impl Source, region: Entry) -> Res<Library> {
        let mut l = Library::default();
        if let Some(m) = region.down(s, &["NONR"])?.kid(s, "MODL")? {
            let d = m.read(s)?;
            for p in 0..u32_(&d, 0) as usize {
                let o = 0x10 + p * 0x60; let (lods, at) = (u32_(&d, o + 0x48) as usize, u32_(&d, o + 0x4C) as usize); let mut subs = vec![];
                for k in 0..lods { let q = at + k * 16; let (mask, n, list) = (u32_(&d, q), u32_(&d, q + 4) as usize, u32_(&d, q + 8) as usize); if mask != 1 { subs.extend((0..n).map(|i| u64_(&d, list + i * 8))); } }
                l.parts.insert(u64_(&d, o + 0x40), Part { subs, trailer: u32_(&d, o + 0x5C) });
            }
        }
        region.walk(s, "SBMC", &mut |e| { let d = e.down(s, &["SBBH"])?; let d = d.read(s)?;
            l.subs.insert(u64_(&d, 0), Sub { material: u64_(&d, 8), vb: u64_(&d, 16), vb2: u64_(&d, 24), base: u32_(&d, 32) as usize, base2: u32_(&d, 36) as usize, ib: u64_(&d, 48), first: u32_(&d, 56) as usize, count: u32_(&d, 60) as usize }); Ok(()) })?;
        region.walk(s, "VXCK", &mut |e| {
            let (h, d) = (e.down(s, &["VXHD"])?, e.down(s, &["VDCL"])?); let (h, d) = (h.read(s)?, d.read(s)?); let (mut parts, mut at) = (vec![], 0);
            for i in 0..u32_(&d, 0) as usize { let o = 4 + i * 16; let (n, kind) = (u32_(&d, o + 4) as usize, u32_(&d, o + 8)); parts.push((u32_(&d, o), n, kind, at)); at += n * match kind { 1 | 8 => 2, 9 => 4, 2 | 6 => 1, k => return Err(format!("numbers of an unknown type {k}")) }; }
            l.vbs.insert(u64_(&h, 0), Buffer { count: u32_(&h, 8) as usize, stride: u32_(&h, 12) as usize, parts, data: e.down(s, &["VXDT"])?.read(s)?.into_owned() }); Ok(())
        })?;
        region.walk(s, "IXCK", &mut |e| {
            let h = e.down(s, &["IXHD"])?; let h = h.read(s)?; let (n, size) = (u32_(&h, 8) as usize, u32_(&h, 12) as usize); let d = e.down(s, &["IXDT"])?; let d = d.read(s)?;
            l.ibs.insert(u64_(&h, 0), d[..n * size].chunks_exact(size).map(|b| if size == 2 { u16_(b, 0) as u32 } else { u32_(b, 0) }).collect()); Ok(())
        })?;
        Ok(l)
    }
}

const BARE: f64 = -1000.;
/// bare: without the light map of the street, for things on flyovers (a bit in the file, checked against the running game).
/// A placed model: rows of the matrix are the axes, the last one the place. light: ambient light and sun for the whole of it, for trees and bushes
struct Instance { model: Uid, m: [[f64; 3]; 4], light: Option<[f32; 2]>, bare: bool, /* its number in the list */ n: u32 }
fn instances(b: &[u8]) -> Vec<Instance> {
    let (at, count, uids) = (u32_(b, 4) as usize, u16_(b, 12) as usize & 0x7FFF, u32_(b, 0x20) as usize); let ten = f32::from_bits(0x3AB53234) as f64; let nine = f32::from_bits(0x3B141743) as f64; let step = f32::from_bits(0x3AC0300C) as f64; // constants of Driver.exe
    // the light follows the list, 32 bytes for each one with bit 23 beside its x: an id, zeros, then the two numbers. Checked against the running game
    let (mut lit, bright) = (0, u32_(b, 0x28) as usize);
    (0..count).map(|i| {
        let o = at + i * 20; let (r0, r4, y, model, rc, r10) = (u32_(b, o), u32_(b, o + 4), u16_(b, o + 8), u16_(b, o + 10) as usize, u32_(b, o + 12), u32_(b, o + 16));
        let rot = if r4 >> 31 != 0 { // only turned to a side
            let (hi, lo) = (r0 >> 16, r0 & 0xFFFF); if hi == 0xFFFE { [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] } else { let f = |v: u32| (v as i32 - 0x7FFF) as f64 / 32767.; let (c, s) = (f(hi), f(lo)); [[c, 0., s], [0., 1., 0.], [-s, 0., c]] }
        } else { // the three smallest numbers of a quaternion
            let mut q = [0f64; 4]; let (big, t) = ((r0 >> 30) as usize, (r0 >> 28 & 3) as usize); q[t] = ((r0 >> 18 & 0x3FF) as i32 - 0x1FF) as f64 * ten; let mut total = q[t] * q[t]; let mut shift = 9;
            for (i, v) in q.iter_mut().enumerate() { if i != big && i != t { *v = ((r0 >> shift & 0x1FF) as i32 - 0xFF) as f64 * nine; total += *v * *v; shift = 0; } } q[big] = (1. - total).max(0.).sqrt(); let [x, y, z, w] = q;
            [[1. - 2. * (y * y + z * z), 2. * (x * y + z * w), 2. * (x * z - y * w)], [2. * (x * y - z * w), 1. - 2. * (x * x + z * z), 2. * (y * z + x * w)], [2. * (x * z + y * w), 2. * (y * z - x * w), 1. - 2. * (x * x + y * y)]]
        };
        let size = |s: u32| (r10 >> s & 0x3FF) as f64 * step + 0.5; let k = [size(22) * (1 - (r10 & 2) as i32) as f64, size(12), size(2)]; let place = |v: u32| ((v & 0xFFFFF) as i32 - 0x5A000) as f64 / 64.;
        let light = if r4 >> 23 & 1 != 0 { lit += 1; let l = bright + lit * 32 - 32; (bright > 0 && l + 32 <= b.len()).then(|| [f32_(b, l + 16), f32_(b, l + 20)]) } else { None };
        Instance { n: i as u32, light, bare: r4 >> 25 & 1 != 0, model: u64_(b, uids + model * 8), m: [rot[0].map(|x| x * k[0]), rot[1].map(|x| x * k[1]), rot[2].map(|x| x * k[2]), [place(r4), (y as i32 - 0x3200) as f64 / 128., place(rc)]] }
    }).collect()
}

/// Triangles of one material in a cell. first, count: indices
pub struct Group { pub material: usize, pub first: usize, pub count: usize, pub min: [f32; 3], pub max: [f32; 3] }
/// spans: which points belong to which thing that can fall over: its number, the first point, how many
#[derive(Default)]
pub struct Mesh { pub verts: Vec<u8>, pub index: Vec<u32>, pub groups: Vec<Group>, pub spans: Vec<(u32, u32, u32)> }
/// A thing that can be knocked over. m: rows are its axes, the last one its place; lo, hi: its size in them; foot: the part near the ground (x from, to, z from, to)
#[derive(Clone)] pub struct Spot { model: Uid, pub cell: usize, pub n: u32, pub m: [[f64; 3]; 4], pub lo: [f64; 3], pub hi: [f64; 3], pub foot: [f64; 4], /* the game's material, for the sound: 31 solid metal, 41 solid plastic and so on (FORMATS.md, "Props"); 0 unknown */ pub kind: u8, /* a hydrant */ pub wet: bool, /* what it breaks into; empty: it stays whole */ pub bits: Arc<Vec<Bit>>, /* what it throws when it is hit */ pub shots: Arc<Vec<Shot>>, /* kg, the game's: how hard a blow on it counts (`props.rs`) */ pub weight: f64, /* its own light from the list of its cell */ light: Option<[f32; 2]>, bare: bool }
/// A piece that a thing breaks into, from the game's own list (`breaks`). m: its place in the thing before it broke; stays: the stump that is left in the ground
#[derive(Clone)] pub struct Bit { model: Uid, pub m: [[f64; 3]; 4], pub lo: [f64; 3], pub hi: [f64; 3], pub kind: u8, pub stays: bool }
/// Something that a thing throws when it is hit (`effects.rs`, `debris.rs`). level: 0 to 2, for a light, a middling or a hard blow and only for that one; rides: it goes along with the car that hits; at, to: from where in the thing, and which way
#[derive(Clone, Debug, PartialEq)] pub struct Shot { pub event: u32, pub level: u32, pub rides: bool, pub at: [f64; 3], pub to: [f64; 3] }
/// Marks an instance that is a piece of a broken thing
const WRECK: u32 = 1 << 31;
/// The two models of a hydrant, recognised by eye
const HYDRANTS: [Uid; 2] = [0x2576be4e810f1200, 0x2b12a3468d4912c0];
impl Spot {
    pub(crate) fn model_uid(&self) -> Uid { self.model }
    pub fn world(&self, p: [f64; 3]) -> [f64; 3] { [0, 1, 2].map(|k| p[0] * self.m[0][k] + p[1] * self.m[1][k] + p[2] * self.m[2][k] + self.m[3][k]) }
    pub fn middle(&self) -> [f64; 3] { self.world([0, 1, 2].map(|k| (self.lo[k] + self.hi[k]) / 2.)) }
    #[cfg(test)] pub fn plain(m: [[f64; 3]; 4], lo: [f64; 3], hi: [f64; 3], foot: [f64; 4]) -> Spot { Spot { model: 0, cell: 0, n: 0, m, lo, hi, foot, kind: 0, wet: false, bits: Default::default(), shots: Default::default(), weight: LIGHT, light: None, bare: false } }
    #[cfg(test)] pub fn breaking(mut self, all: &[([f64; 3], [f64; 3], [f64; 3], bool)]) -> Spot { self.bits = Arc::new(all.iter().map(|&(at, lo, hi, stays)| Bit { model: 0, m: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], at], lo, hi, kind: 0, stays }).collect()); self }
    /// A piece in the world: its axes, the last one its place
    pub fn placed(&self, b: &Bit) -> [[f64; 3]; 4] { let turn = |v: [f64; 3]| -> [f64; 3] { std::array::from_fn(|k| v[0] * self.m[0][k] + v[1] * self.m[1][k] + v[2] * self.m[2][k]) }; [turn(b.m[0]), turn(b.m[1]), turn(b.m[2]), self.world(b.m[3])] }
    /// Its foot seen from above
    pub fn foot(&self) -> Vec<[f64; 2]> { let [a, b, c, d] = self.foot; crate::collision::hull([[a, c], [b, c], [b, d], [a, d]].map(|[x, z]| { let p = self.world([x, self.lo[1], z]); [p[0], p[2]] }).to_vec()) }
    /// kg for how it flies and rolls, from its size: a bollard 15, a bin 30, a lamp post 250. A guess; `weight` is the game's
    pub fn mass(&self) -> f64 { (12. + 55. * (0..3).map(|k| self.hi[k] - self.lo[k]).product::<f64>()).clamp(10., 250.) }
}
/// Size and foot of a model that can fall over
type Shape = ([f64; 3], [f64; 3], [f64; 4]);

/// top: light seen from above, walls: light baked onto the walls
pub struct Cell { pub name: String, pub min: [f64; 2], entry: Entry, pub top: Option<Entry>, pub walls: Option<Entry>, detail: bool, shells: Vec<usize>, /* only plain shapes: the file has no cell here (open sea east of the city) */ pub lone: bool }
#[derive(Clone, Copy, PartialEq)]
pub enum Shells { All, Always, Far } // Far: only where the full detail is not loaded (low quality terrain and the like)

pub struct Map { pack: Pack, pub cells: Vec<Cell>, pub materials: Vec<Material>, by: HashMap<Uid, usize>, pub textures: HashMap<Uid, Entry>, lib: Library, shells: Vec<Instance>, around: (Pack, Library), falls: HashMap<Uid, Shape>, breaks: HashMap<Uid, Arc<Vec<Bit>>> } // textures: a place after the end of `pack` is one in the file of what lies around the city
const AROUND: f64 = 100.; // how much larger the game draws it (its world matrix), from the middle of the world
pub const ABOVE: [Uid; 2] = [0x2AC6B99EF4491250, 0x2AC6B924F2491250]; // the whole city seen from above: colour and light, for the plain ground far away
const AROUND_LIGHT: Uid = 0x2CAEB5C068491250; // its light map: red the light from around, green the sun
impl Map {
    pub fn open(path: &Path, around: &Path) -> Res<Map> {
        let s = Pack::open(path)?; let root = root(&s)?; let all = *root.iter().find(|e| e.is("GEGR")).ok_or("not a map of the city")?;
        let mut textures = HashMap::new(); all.walk(&s, "TEXC", &mut |t| { textures.insert(u64_(&t.down(&s, &["UIDC"])?.read(&s)?, 0), t.down(&s, &["DXTC"])?); Ok(()) })?;
        let mut programs = HashMap::new(); all.walk(&s, "GPCH", &mut |g| { programs.insert(u64_(&g.down(&s, &["GPCI"])?.read(&s)?, 0), g); Ok(()) })?;
        let mut materials = vec![];
        all.walk(&s, "MACO", &mut |m| {
            let (marc, uid, path, values) = material(&s, m)?;
            let program = programs.get(&u64_(&marc.down(&s, &["MARH"])?.read(&s)?, 16)).ok_or("a material without its program")?.down(&s, &["GPPM"])?; let program = program.read(&s)?; let used = names(&program); let masked = program.windows(15).any(|w| w == b"detailedMapMask"); let has = |n: &str| used.contains(&n.as_bytes());
            let light = if has("g_vLightMapSingleSample") { light::ONE_SAMPLE } else if has("g_samLightMap") { if has("g_vLightMapOffsetScale") { light::TOP } else { light::WALLS } }
                else if has("s_LightDirectionalDirection") { light::OPEN_SKY } else if has("s_LightDirectionalColour") { light::VERTEX } else { light::UNLIT }; // OPEN_SKY: flyovers, water, far terrain; the sun from the normal, no map
            materials.push(Material { uid, path, light, leaf: false, shadowed: has("g_sPSSM"), window: has("g_samCubeMap") && has("g_samNormalPerturbation"), stained: has("g_samMacroLevelDetailMap"), even: !has("s_LightDirectionalDirection"), masked, shaped: masked && has("g_hAlphaTestRefValue"), values }); Ok(())
        })?;
        materials.sort_by_key(|m| m.uid);
        let far = Pack::open(around)?; let mut own = Library::default(); // MegaMesh.sp: Marin and the sea
        for e in crate::pack::root(&far)?.iter().filter(|e| e.is("SPOI")) {
            e.walk(&far, "TEXC", &mut |t| { let mut d = t.down(&far, &["DXTC"])?; d.at += s.size; textures.insert(u64_(&t.down(&far, &["UIDC"])?.read(&far)?, 0), d); Ok(()) })?; if e.kid(&far, "NONR")?.is_none() { continue; }
            e.walk(&far, "MACO", &mut |m| { let (_, uid, path, values) = material(&far, m)?; materials.push(Material { uid, path, light: light::FAR, leaf: false, shadowed: false, window: false, stained: false, even: true, masked: false, shaped: false, values }); Ok(()) })?;
            let l = Library::read(&far, *e)?; own.parts.extend(l.parts); own.subs.extend(l.subs); own.vbs.extend(l.vbs); own.ibs.extend(l.ibs);
        }
        let by = materials.iter().enumerate().map(|(i, m)| (m.uid, i)).collect();
        let lib = Library::read(&s, all)?; let shells = instances(&all.down(&s, &["NONR", "GEBI"])?.read(&s)?); let mut cells = vec![];
        for r in root.iter().filter(|e| e.is("GEIR")) {
            let nonr = r.down(&s, &["NONR"])?; let Some(place) = nonr.kid(&s, "SCND")? else { continue }; let place = place.read(&s)?; let min = [f32_(&place, 0x18) as f64, f32_(&place, 0x1C) as f64]; let (mut top, mut walls) = (None, None); // the ones without SCND are empty
            r.walk(&s, "TEXC", &mut |t| { let t = t.down(&s, &["DXTC"])?; match u32_(&s.get(t.at + 16, 4)?, 0) { 528 => top = Some(t), 512 => walls = Some(t), _ => {} } Ok(()) })?;
            let here = (0..shells.len()).filter(|&i| (0..2).all(|k| (shells[i].m[3][k * 2] - min[k] - CELL / 2.).abs() < 1.)).collect();
            cells.push(Cell { name: r.name(&s)?, min, entry: *r, top, walls, detail: nonr.kid(&s, "GEBI")?.is_some(), shells: here, lone: false });
        }
        let mut left: Vec<bool> = vec![true; shells.len()]; for &i in cells.iter().flat_map(|c| &c.shells) { left[i] = false; } // without these eight there was a hole in the sea, seen from high above
        for (i, q) in shells.iter().enumerate().filter(|q| left[q.0]) { cells.push(Cell { name: format!("lone-{i}"), min: [q.m[3][0] - CELL / 2., q.m[3][2] - CELL / 2.], entry: all, top: None, walls: None, detail: false, shells: vec![i], lone: true }); }
        let mut m = Map { pack: s, cells, materials, by, textures, lib, shells, around: (far, own), falls: HashMap::new(), breaks: HashMap::new() }; m.breaks = m.breaking().unwrap_or_else(|e| { crate::log!("What things break into: {e}"); HashMap::new() }); m.falls = m.falling(); for i in 0..m.materials.len() { m.materials[i].leaf = m.leaves(&m.lib, m.materials[i].uid); } Ok(m)
    }
    /// Is this the material of flat leaves: the buffers say so
    fn leaves(&self, lib: &Library, uid: Uid) -> bool { lib.subs.values().any(|s| s.material == uid && lib.vbs.get(&s.vb).is_some_and(leafy)) }
    pub fn texture(&self, mut t: Entry) -> Res<Dds> { let s = if t.at < self.pack.size { &self.pack } else { t.at -= self.pack.size; &self.around.0 }; Ok(Dds { bytes: t.read(s)?.into_owned() }) }
    /// The hills and the sea around the city, and their light map
    pub fn around(&self) -> Res<(Mesh, Entry)> {
        let all: Vec<_> = self.around.1.parts.keys().map(|&model| Instance { model, m: [[AROUND, 0., 0.], [0., AROUND, 0.], [0., 0., AROUND], [0.; 3]], light: None, bare: false, n: 0 }).collect();
        guarded("MegaMesh.sp", || Ok((self.bake([0.; 2], &mut all.iter(), &self.around.1)?, *self.textures.get(&AROUND_LIGHT).ok_or("no light map")?)))
    }

    /// Points of a model of the library, with everything that belongs to it
    fn points(&self, part: &Part, good: &dyn Fn(&Material, &Sub) -> bool) -> Option<Vec<[f32; 3]>> {
        let own = Library::default(); let mut out = vec![]; for u in &part.subs { let sub = self.lib.subs.get(u)?; let m = &self.materials[*self.by.get(&sub.material)?]; if !good(m, sub) { return None; } out.extend(self.local(&own, sub, m).ok()?.0.iter().map(|v| v.pos)); } (!out.is_empty()).then_some(out)
    }
    /// Models of things a car knocks over: small, on the ground, made only of the materials for props; or in the game's list with pieces they break into, which are also the masts with traffic lights over the street
    fn falling(&self) -> HashMap<Uid, Shape> {
        let mut out = HashMap::new();
        for (uid, part) in &self.lib.parts {
            let breaks = self.breaks.contains_key(uid); let Some(pts) = self.points(part, &|m, sub| (breaks || m.path.contains("/prop_") || m.path.contains("trafficlight")) && sub.count <= 9000) else { continue };
            let side = |k: usize, top: f32| pts.iter().filter(|p| p[1] <= top).fold([f32::MAX, f32::MIN], |a, p| [a[0].min(p[k]), a[1].max(p[k])]).map(|x| x as f64); let [x, y, z] = [0, 1, 2].map(|k| side(k, f32::MAX));
            if (x[1] - x[0]).max(z[1] - z[0]) > if breaks { 10.5 } else { 7. } || !(0.25..15.).contains(&(y[1] - y[0])) || y[0].abs() > 0.35 { continue; } let low = y[0] as f32 + 0.8; let (a, b) = (side(0, low), side(2, low)); out.insert(*uid, ([x[0], y[0], z[0]], [x[1], y[1], z[1]], [a[0], a[1], b[0], b[1]]));
        } out
    }
    /// What the things in the game's list PROP break into. After its header of 0x20 bytes come 155 things and a few more, 0x70 each, then the pieces, 0x60 each: a matrix, the model, the place of its shape in GEPM; at 0x54 1: it stays in the ground.
    /// A thing has at 0x5C the number of its first piece and at 0x60 how many. Read from the files; that the matrix stands before the model is seen in where the pieces land
    fn breaking(&self) -> Res<HashMap<Uid, Arc<Vec<Bit>>>> {
        let top = root(&self.pack)?; let n = top.iter().find(|e| e.is("GEGR")).ok_or("no GEGR")?.down(&self.pack, &["NONR"])?; let (p, g) = (n.down(&self.pack, &["PROP"])?.read(&self.pack)?.into_owned(), n.down(&self.pack, &["GEPM"])?.read(&self.pack)?.into_owned());
        guarded("Pieces of the props", || {
            let (things, from) = (u32_(&p, 8) as usize, u32_(&p, 16) as usize); let mut out = HashMap::new();
            for i in 0..u32_(&p, 4) as usize {
                let r = things + i * 0x70; let (first, many) = (u16_(&p, r + 0x5C) as usize, p[r + 0x60] as usize); if many == 0 { continue; }
                let bits: Vec<Bit> = (first..first + many).filter_map(|k| { let o = from + k * 0x60; let model = u64_(&p, o + 0x40); let pts = self.points(self.lib.parts.get(&model)?, &|_, _| true)?; let end = |k: usize, f: fn(f32, f32) -> f32, a: f32| pts.iter().fold(a, |a, q| f(a, q[k])) as f64;
                    Some(Bit { model, m: std::array::from_fn(|a| std::array::from_fn(|b| f32_(&p, o + a * 16 + b * 4) as f64)), lo: [0, 1, 2].map(|k| end(k, f32::min, f32::MAX)), hi: [0, 1, 2].map(|k| end(k, f32::max, f32::MIN)), kind: material_of(&g, u32_(&p, o + 0x48) as usize).unwrap_or(0), stays: p[o + 0x54] == 1 }) }).collect();
                if bits.iter().any(|b| !b.stays) { out.insert(u64_(&p, r + 0x40), Arc::new(bits)); }
            } Ok(out)
        })
    }
    /// The pieces of a broken thing as a picture of their own; the number of a span is the number of the piece
    /// whole: also the thing itself, behind its pieces
    pub fn wreck(&self, s: &Spot, whole: bool) -> Res<Mesh> {
        let mut all: Vec<Instance> = s.bits.iter().enumerate().map(|(i, b)| Instance { model: b.model, m: s.placed(b), light: s.light, bare: s.bare, n: WRECK | i as u32 }).collect(); if whole { all.push(Instance { model: s.model, m: s.m, light: s.light, bare: s.bare, n: WRECK | s.bits.len() as u32 }); } let mut m = self.bake(self.cells[s.cell].min, &mut all.iter(), &Library::default())?; for q in &mut m.spans { q.0 &= !WRECK; } Ok(m)
    }
    /// Models of the whole city put somewhere by a cutscene (`props::Set`): the model, its axes and its place. None: the city has no such model
    pub fn dressing(&self, all: &[(Uid, [[f64; 3]; 4])]) -> Vec<Option<Spot>> {
        let kinds = self.prop_kinds().unwrap_or_default(); let weights = weights(&self.pack).unwrap_or_default(); let shots = thrown(&self.pack).unwrap_or_default();
        all.iter().enumerate().map(|(n, (model, m))| {
            let pts = self.points(self.lib.parts.get(model)?, &|_, _| true)?; let end = |k: usize, f: fn(f32, f32) -> f32, a: f32| pts.iter().fold(a, |a, q| f(a, q[k])) as f64; let (lo, hi) = ([0, 1, 2].map(|k| end(k, f32::min, f32::MAX)), [0, 1, 2].map(|k| end(k, f32::max, f32::MIN)));
            let far = |c: &Cell| (0..2).map(|k| (m[3][k * 2] - c.min[k] - CELL / 2.).abs()).fold(0., f64::max); let cell = (0..self.cells.len()).min_by(|a, b| far(&self.cells[*a]).total_cmp(&far(&self.cells[*b])))?;
            Some(Spot { model: *model, cell, n: n as u32, m: *m, lo, hi, foot: [lo[0], hi[0], lo[2], hi[2]], kind: kinds.get(model).copied().unwrap_or(0), wet: false, bits: self.breaks.get(model).cloned().unwrap_or_default(), shots: shots.get(model).cloned().unwrap_or_default(), weight: weights.get(model).copied().unwrap_or(LIGHT), light: None, bare: false })
        }).collect()
    }
    /// The material of every prop: the block PROP lists them (0x70 bytes each: model, shape), GEPM beside it holds the shapes with their type, whose upper byte is the material
    fn prop_kinds(&self) -> Res<HashMap<Uid, u8>> { prop_kinds(&self.pack) }
    /// Everything in the city that can be knocked over
    pub fn spots(&self) -> Res<Vec<Spot>> {
        let kinds = self.prop_kinds().unwrap_or_default(); let weights = weights(&self.pack).unwrap_or_default(); let shots = thrown(&self.pack).unwrap_or_else(|e| { crate::log!("What things throw: {e}"); HashMap::new() }); let mut out = vec![]; for (cell, c) in self.cells.iter().enumerate().filter(|c| c.1.detail) { for q in instances(&c.entry.down(&self.pack, &["NONR", "GEBI"])?.read(&self.pack)?) { if let Some(&(lo, hi, foot)) = self.falls.get(&q.model) { out.push(Spot { model: q.model, cell, n: q.n, m: q.m, lo, hi, foot, kind: kinds.get(&q.model).copied().unwrap_or(0), wet: HYDRANTS.contains(&q.model), bits: self.breaks.get(&q.model).cloned().unwrap_or_default(), shots: shots.get(&q.model).cloned().unwrap_or_default(), weight: weights.get(&q.model).copied().unwrap_or(LIGHT), light: q.light, bare: q.bare }); } } } Ok(out)
    }
    /// The same as `detail` in two parts: what stays, and what can be knocked over
    pub fn parted(&self, cell: usize) -> Res<(Mesh, Mesh)> {
        let c = &self.cells[cell]; if !c.detail { return Ok(Default::default()); }
        guarded(&c.name, || { let s = self.pack.part(&c.entry)?; let own = Library::read(&s, c.entry)?; let (falls, stays): (Vec<_>, Vec<_>) = instances(&c.entry.down(&s, &["NONR", "GEBI"])?.read(&s)?).into_iter().partition(|q| q.model == hotspot::GATE || hotspot::door(q.model) > 0 || self.falls.contains_key(&q.model)); Ok((self.bake(c.min, &mut stays.iter(), &own)?, self.bake(c.min, &mut falls.iter(), &own)?)) })
    }
    /// Everything that stands in a cell, in full detail
    pub fn detail(&self, cell: usize) -> Res<Mesh> {
        let c = &self.cells[cell]; if !c.detail { return Ok(Mesh::default()); }
        guarded(&c.name, || { let s = self.pack.part(&c.entry)?; let own = Library::read(&s, c.entry)?; let list = instances(&c.entry.down(&s, &["NONR", "GEBI"])?.read(&s)?); self.bake(c.min, &mut list.iter(), &own) })
    }
    /// The plain shapes of a cell, for the distance. A lone one has nothing better for close by: there they always stay
    pub fn plain(&self, cell: usize, which: Shells) -> Res<Mesh> {
        let c = &self.cells[cell]; let own = Library::default();
        guarded(&c.name, || self.bake(c.min, &mut c.shells.iter().map(|&i| &self.shells[i]).filter(|i| which == Shells::All || (which == Shells::Always) == (c.lone ||  self.lib.parts.get(&i.model).is_some_and(|p| p.trailer == 9))), &own))
    }
    /// Heads of the street lamps, for the night. The file does not say what a lamp is; taken are the models that look like one: a slim post of 6.5-14 m made of the material of small metal things, with an arm to one side or to both; a post of 6-7.5 m with a lantern on top; a mast of traffic lights that goes on above them and carries an arm up there (all three seen in pictures, 2027-01-01).
    /// The light hangs at the end of the arm (seen in the pictures: right for the common ones)
    pub fn lamps(&self) -> Res<Vec<[f32; 3]>> {
        let mut heads: HashMap<Uid, Vec<[f64; 3]>> = HashMap::new(); let own = Library::default();
        for (uid, part) in &self.lib.parts {
            let mut pts: Vec<[f32; 3]> = vec![]; let mut good = !part.subs.is_empty(); let mut signal = false;
            for u in &part.subs { let Some(sub) = self.lib.subs.get(u) else { good = false; break }; let Some(&n) = self.by.get(&sub.material) else { good = false; break }; let mat = &self.materials[n]; if mat.path.contains("trafficlight") { signal = true; continue; } if signal && mat.path.contains("detail_specular") { continue; } if !mat.path.contains("prop_specular") || sub.count > 6000 { good = false; break; } let Ok(v) = self.local(&own, sub, mat) else { good = false; break }; pts.extend(v.0.iter().map(|v| v.pos)); }
            if !good || pts.is_empty() { continue; } if signal { let top = pts.iter().fold(0f32, |a, p| a.max(p[1])); if top < 8. { continue; } pts.retain(|p| p[1] > 0.85 * top); } let side = |k: usize| pts.iter().fold([f32::MAX, f32::MIN], |a, p| [a[0].min(p[k]), a[1].max(p[k])]); let (x, y, z) = (side(0), side(1), side(2)); let wide = |a: [f32; 2]| a[1] - a[0];
            let (thin, long) = (wide(x).min(wide(z)), wide(x).max(wide(z))); if !signal && y[0].abs() > 0.5 { continue; }
            if !signal && (6. ..7.5).contains(&y[1]) && thin > 0.6 && long < 1.2 { heads.insert(*uid, vec![[0., y[1] as f64 - 0.72, 0.]]); continue; } // a lantern
            if !(6.5..14.).contains(&y[1]) || thin > 1.2 || !(1.05..6.6).contains(&long) { continue; }
            let k = if wide(x) > wide(z) { 0 } else { 2 }; let a = if k == 0 { x } else { z }; let mut l = vec![];
            for e in a.into_iter().filter(|e| e.abs() > 0.8) { let end: Vec<_> = pts.iter().filter(|p| (p[k] - e).abs() < 0.35).collect(); let mid = |j: usize| end.iter().map(|p| p[j] as f64).sum::<f64>() / end.len() as f64; l.push([mid(0), end.iter().fold(f32::MAX, |a, p| a.min(p[1])) as f64, mid(2)]); } if !l.is_empty() && l.iter().all(|p| p[1] > 4.5) { heads.insert(*uid, l); }
        }
        let mut out = vec![]; for c in self.cells.iter().filter(|c| c.detail) { for q in instances(&c.entry.down(&self.pack, &["NONR", "GEBI"])?.read(&self.pack)?) { for h in heads.get(&q.model).into_iter().flatten() { out.push([0, 1, 2].map(|k| (h[0] * q.m[0][k] + h[1] * q.m[1][k] + h[2] * q.m[2][k] + q.m[3][k]) as f32)); } } } Ok(out)
    }
    /// Every slim upright thing of 3 to 30 m in the city, for `check posts`: its model, how often it stands there, its box, its materials and up to three places
    pub fn posts(&self) -> Res<Vec<(Uid, usize, [[f32; 2]; 3], Vec<String>, Vec<[f64; 3]>)>> {
        let own = Library::default(); let mut found: HashMap<Uid, ([[f32; 2]; 3], Vec<String>)> = HashMap::new();
        for (uid, part) in &self.lib.parts { let mut b = [[f32::MAX, f32::MIN]; 3]; let mut names = vec![];
            for u in &part.subs { let Some(sub) = self.lib.subs.get(u) else { continue }; let Some(&n) = self.by.get(&sub.material) else { continue }; let mat = &self.materials[n]; if sub.count > 20000 { continue; } let Ok(v) = self.local(&own, sub, mat) else { continue }; names.push(mat.path.rsplit(['/', '\\']).next().unwrap_or("").to_string()); for p in v.0.iter().map(|v| v.pos) { for k in 0..3 { b[k] = [b[k][0].min(p[k]), b[k][1].max(p[k])]; } } }
            let w = b.map(|a| a[1] - a[0]); if names.is_empty() || !(3. ..30.).contains(&w[1]) || b[1][0].abs() > 1. || w[0].min(w[2]) > 2. || w[0].max(w[2]) > 12. { continue; } found.insert(*uid, (b, names)); }
        let mut at: HashMap<Uid, Vec<[f64; 3]>> = HashMap::new(); for c in self.cells.iter().filter(|c| c.detail) { for q in instances(&c.entry.down(&self.pack, &["NONR", "GEBI"])?.read(&self.pack)?) { if found.contains_key(&q.model) { at.entry(q.model).or_default().push([0, 1, 2].map(|k| q.m[3][k] as f64)); } } }
        let mut out: Vec<_> = at.into_iter().map(|(u, l)| { let (b, n) = found[&u].clone(); (u, l.len(), b, n, l) }).collect(); out.sort_by_key(|o| std::cmp::Reverse(o.1)); Ok(out)
    }
    /// The bay seen from above: is there sea (its level is 0) in each square of WET metres, from the plain shapes of the city. Where land stands over it (the flat sea goes on under the coast) there is none
    pub fn sea(&self) -> Res<Vec<bool>> {
        let mut out = vec![false; WET_N * WET_N]; let mut land = out.clone(); let wet: Vec<bool> = self.materials.iter().map(|m| m.wet()).collect(); let at = |x: f64| (x / WET + WET_N as f64 / 2.) as i64;
        for i in 0..self.cells.len() { for which in [Shells::Always, Shells::Far] {
            let m = self.plain(i, which)?; for g in m.groups.iter().filter(|g| wet[g.material] || !self.materials[g.material].leaf && g.min[1] < 14.) { let sea = wet[g.material]; for t in m.index[g.first..g.first + g.count].chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| [0, 4, 8].map(|k| f32_(&m.verts, i as usize * 32 + k) as f64)); if sea && [a, b, c].iter().any(|p| p[1].abs() > 0.6) || !sea && (a[1].min(b[1]).min(c[1]) > 14. || a[1].max(b[1]).max(c[1]) < 0.4) { continue; } let area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]); if area.abs() < 0.5 { continue; } let area_ = area.abs();
                let span = |k: usize| (at(a[k].min(b[k]).min(c[k])).max(0), at(a[k].max(b[k]).max(c[k])).min(WET_N as i64 - 1)); let (x, z) = (span(0), span(2));
                for j in z.0..=z.1 { for i in x.0..=x.1 { let p = [i, j].map(|v| (v as f64 + 0.5 - WET_N as f64 / 2.) * WET); let side = |a: [f64; 3], b: [f64; 3]| ((b[0] - a[0]) * (p[1] - a[2]) - (b[2] - a[2]) * (p[0] - a[0])) * area.signum(); let (u, v, w) = (side(b, c), side(c, a), side(a, b)); if u.min(v).min(w) < 0. { continue; } let o = j as usize * WET_N + i as usize; if sea { out[o] = true; } else if (0.4..14.).contains(&((u * a[1] + v * b[1] + w * c[1]) / area_)) { land[o] = true; } } }
            } }
        } } for (o, l) in out.iter_mut().zip(land) { *o &= !l; } Ok(out)
    }
    fn bake(&self, corner: [f64; 2], list: &mut dyn Iterator<Item = &Instance>, own: &Library) -> Res<Mesh> {
        struct Pile { material: usize, verts: Vec<u8>, index: Vec<u32>, min: [f32; 3], max: [f32; 3] }
        let mut piles: Vec<Pile> = vec![]; let mut known: HashMap<usize, usize> = HashMap::new(); let mut cache: HashMap<Uid, (Vec<V>, Vec<u32>, bool)> = HashMap::new(); let mut spans = vec![];
        for q in list {
            let Some(part) = own.parts.get(&q.model).or_else(|| self.lib.parts.get(&q.model)) else { continue }; let m = &q.m; let t = m.map(|r| r.map(|x| x as f32));
            let cof = |a: usize, b: usize| -> [f64; 3] { [m[a][1] * m[b][2] - m[a][2] * m[b][1], m[a][2] * m[b][0] - m[a][0] * m[b][2], m[a][0] * m[b][1] - m[a][1] * m[b][0]] };
            let side = [cof(1, 2), cof(2, 0), cof(0, 1)]; let det: f64 = (0..3).map(|k| m[0][k] * side[0][k]).sum(); let normal = side.map(|r| r.map(|x| (x / det) as f32)); // the inverse, turned over
            let origin = [0, 2].map(|k| to_half((m[3][k] - corner[k / 2] + 44.) / 600.)); let tall = (0..3).map(|k| m[1][k] * m[1][k]).sum::<f64>().sqrt();
            for uid in &part.subs {
                let Some(sub) = own.subs.get(uid).or_else(|| self.lib.subs.get(uid)) else { continue }; let &n = self.by.get(&sub.material).ok_or("a shape without its material")?; let mat = &self.materials[n]; if mat.path.starts_with("occluder") { continue; }
                if !cache.contains_key(uid) { cache.insert(*uid, self.local(own, sub, mat)?); } let (verts, tri, leaf) = &cache[uid];
                let slot = *known.entry(n).or_insert_with(|| { piles.push(Pile { material: n, verts: vec![], index: vec![], min: [f32::MAX; 3], max: [f32::MIN; 3] }); piles.len() - 1 }); let p = &mut piles[slot]; let base = (p.verts.len() / 32) as u32; if q.n & WRECK != 0 || q.model == hotspot::GATE || hotspot::door(q.model) > 0 || self.falls.contains_key(&q.model) { spans.push((slot, q.n, base, verts.len() as u32)); }
                let centre = if *leaf { mat.number("g_fTreeCenterAltitude", 0.) } else { 0. }; let middle: [f32; 3] = std::array::from_fn(|k| (m[3][k] + centre * m[1][k]) as f32); let wide = from_half(to_half(tall));
                let shade = mat.four("g_vec4ColourVariation", [0.; 4]).map(|x| x as f32); let tree = (t[3][0] + 10. * t[3][1] + t[3][2]).rem_euclid(1.); let turn = mat.four("g_vec4GeomVariation", [0.; 4]).map(|x| x as f32); let bend = mat.number("g_fQuadRotationCompensation", 0.) as f32;
                // leaves: from the middle of the crown, in a tree of size 1, and the largest of these numbers in whole metres
                let from = |at: [f32; 3]| -> [f32; 3] { std::array::from_fn(|k| (at[k] - middle[k]) / wide) }; let reach = if *leaf { verts.iter().flat_map(|v| from(std::array::from_fn(|k| v.pos[0] * t[0][k] + v.pos[1] * t[1][k] + v.pos[2] * t[2][k] + t[3][k]))).fold(0f32, |a, x| a.max(x.abs())).ceil().clamp(1., 127.) } else { 1. };
                p.verts.reserve(verts.len() * 32);
                for v in verts {
                    let mut v = *v; let seed: [f32; 3] = std::array::from_fn(|k| v.pos[k] + t[3][k]); let at: [f32; 3] = std::array::from_fn(|k| v.pos[0] * t[0][k] + v.pos[1] * t[1][k] + v.pos[2] * t[2][k] + t[3][k]); 
                    if *leaf {
                        v.uv[3] = to_half((from_half(v.uv[3]) * wide) as f64); let d = from(at).map(|x| (x / reach * 127.).round() as i8 as u8); v.packed = [d[0], d[1], d[2], reach as u8];
                        // its own shade, from the place, as in the game: red, then green and blue
                        let leaf = (0..3).map(|k| (at[k] + middle[k]) * 100.).sum::<f32>().rem_euclid(1.); v.light[..2].copy_from_slice(&[(1. - leaf * shade[1]) * (1. - tree * shade[3]), (1. - leaf * (shade[0] + shade[1])) * (1. - tree * (shade[2] + shade[3]))].map(|x| (x * 255.).round() as u8));
                    } else { let n = v.nrm; v.packed = oct(std::array::from_fn(|k| n[0] * normal[0][k] + n[1] * normal[1][k] + n[2] * normal[2][k])); }
                    if *leaf || mat.light == light::ONE_SAMPLE {
                        // leaves do not need the place on the light map: there is how much each one is turned and enlarged
                        v.uv3 = if *leaf { let random = |x: f32| x.rem_euclid(1.) * 2. - 1.; [random(seed.iter().map(|x| x * 100.).sum()) * turn[0] - bend, 1. + random(seed[0] + 10. * seed[1] + seed[2]) * turn[1]].map(|x| to_half(x as f64)) } else { origin };
                        if let Some(l) = q.light { v.light[2..].copy_from_slice(&l.map(|x| (x.clamp(0., 1.) * 255.).round() as u8)); }
                    } if q.bare && mat.light == light::TOP { v.uv[2] = to_half(BARE); } // these materials (small things on the road) do not use it
                    v.pos = at; for k in 0..3 { p.min[k] = p.min[k].min(at[k]); p.max[k] = p.max[k].max(at[k]); } v.write(&mut p.verts);
                }
                if *leaf && !spans.last().is_some_and(|s: &(usize, u32, u32, u32)| s.0 == slot && s.2 == base) { let n = verts.len(); more_leaves(&mut p.verts, base as usize * 32, reach, wide); let base = base + n as u32; if det < 0. { p.index.extend(tri.chunks_exact(3).flat_map(|t| [t[2] + base, t[1] + base, t[0] + base])); } else { p.index.extend(tri.iter().map(|i| i + base)); } }
                if det < 0. { p.index.extend(tri.chunks_exact(3).flat_map(|t| [t[2] + base, t[1] + base, t[0] + base])); } else { p.index.extend(tri.iter().map(|i| i + base)); }
            }
        }
        let mut out = Mesh::default(); out.verts.reserve_exact(piles.iter().map(|p| p.verts.len()).sum()); out.index.reserve_exact(piles.iter().map(|p| p.index.len()).sum());
        for (slot, p) in piles.into_iter().enumerate() { let base = (out.verts.len() / 32) as u32; out.spans.extend(spans.iter().filter(|s| s.0 == slot).map(|s| (s.1, s.2 + base, s.3))); out.groups.push(Group { material: p.material, first: out.index.len(), count: p.index.len(), min: p.min, max: p.max }); out.verts.extend(p.verts); out.index.extend(p.index.into_iter().map(|i| i + base)); } Ok(out)
    }

    /// One shape in its own axes: the vertices it uses, its triangles, is it leaves
    fn local(&self, own: &Library, sub: &Sub, mat: &Material) -> Res<(Vec<V>, Vec<u32>, bool)> {
        let buffer = |u: &Uid| own.vbs.get(u).or_else(|| self.lib.vbs.get(u)); let vb = buffer(&sub.vb).ok_or("a shape without vertices")?; let ib = own.ibs.get(&sub.ib).or_else(|| self.lib.ibs.get(&sub.ib)).ok_or("a shape without indices")?;
        let ib = ib.get(sub.first..sub.first + sub.count / 3 * 3).ok_or("a shape outside its indices")?; if ib.is_empty() { return Ok((vec![], vec![], false)); } let (lo, hi) = ib.iter().fold((u32::MAX, 0), |(a, b), &i| (a.min(i), b.max(i)));
        let mut to = vec![u32::MAX; (hi - lo + 1) as usize]; for &i in ib { to[(i - lo) as usize] = 0; } let mut used = vec![]; for (i, t) in to.iter_mut().enumerate() { if *t == 0 { *t = used.len() as u32; used.push(i + lo as usize); } }
        let tri: Vec<u32> = ib.iter().map(|i| to[(i - lo) as usize]).collect(); if used.last().is_some_and(|i| i + sub.base >= vb.count) { return Err("a shape outside its vertices".into()); }
        let (pos, uv, nrm, uv1) = (vb.attr(POSITION).ok_or("no positions")?, vb.attr(UV0), vb.attr(NORMAL), vb.attr(UV1)); let half = |v: [f32; 4]| v.map(|x| to_half(x as f64)); let leaf = leafy(vb);
        let colour = vb.attr(COLOUR).map(|a| (a, sub.base)).or_else(|| buffer(&sub.vb2).and_then(|b| b.attr(COLOUR)).map(|a| (a, sub.base2))); let lines = mat.values.contains_key("g_vec4LinesRepeatingUV").then(|| mat.four("g_vec4LinesRepeatingUV", [0.; 4]).map(|x| x as f32)); let (atlas, tinted) = (mat.atlas(), mat.tinted());
        let verts = used.iter().map(|&i| {
            let n = i + sub.base; let mut v = V { pos: [0.; 3], uv: [0; 4], uv3: [0; 2], nrm: [0.; 3], packed: [0; 4], light: [0; 4] }; let p = pos.get(n);
            if leaf { let c = nrm.unwrap().get(n); v.pos = [c[1], c[2], c[3]]; v.uv = half(p); return v; } // a flat leaf: "position" is uv, angle and size, "normal" the middle
            v.pos = if pos.kind == 1 { [p[0] / 64., p[1] / 64., p[2] / 64.] } else { [p[0], p[1], p[2]] }; let t = uv.map(|a| a.get(n)); if let Some(t) = t { v.uv = half(t); if !t.iter().all(|x| x.is_finite()) { for (k, x) in t.iter().enumerate() { if !x.is_finite() { v.uv[k] = 0; } } } }
            if mat.light == light::FAR { if let Some(a) = vb.attr(LIGHT_UV).or(uv) { let q = half(a.get(n)); v.uv[2] = q[0]; v.uv[3] = q[1]; } }
            if let Some(a) = uv1 { let q = half(a.get(n)); v.uv3 = [q[0], q[1]]; } else if let (Some(k), Some(t)) = (lines, t) { v.uv3 = [0, 1].map(|i| to_half(((t[i] + k[i + 2]) * k[i]) as f64)); } // lines on the road: uv moved and scaled
            match nrm { Some(a) if a.bytes() => { let q = a.get(n); for k in 0..3 { v.nrm[k] = q[k] / 127.5 - 1.; } v.light[2] = q[3] as u8; } None => v.nrm[1] = 1., _ => {} } // light: blend weight of two terrain textures. Hedges have no normals: the game lights the whole bush evenly
            if mat.light == light::VERTEX {
                let c = colour.map_or([255., 128., 128., 128.], |(a, base)| a.get(i + base)); let f = c.map(|x| x / 127.5 - 1.); for k in 0..2 { v.light[k] = (f[k].abs() * 255.).round() as u8; }
                let y = (1. - f[2] * f[2] - f[3] * f[3]).max(0.).min(1.).sqrt() * if f[0] > 0. { 1. } else if f[0] < 0. { -1. } else { 0. }; v.nrm = [f[2], y, f[3]];
            }
            if tinted { let c = colour.map_or([255.; 4], |(a, base)| a.get(i + base)); v.light[0] = c[0] as u8; v.light[1] = c[2] as u8; } // red, the same as green in the whole city, and blue
            if atlas { let t = p[3] as i32; v.light[2] = (t >> 8 & 31) as u8; v.light[3] = (t & 31) as u8; } v
        }).collect();
        Ok((verts, tri, leaf))
    }

    /// Ground (GRTD) and solid boxes (GEPM) of the cells
    pub fn collision(&self, want: impl Fn(&Cell) -> bool) -> Res<Vec<CellData>> {
        let top = root(&self.pack)?; let shapes = top.iter().find(|e| e.is("GEGR")).ok_or("no GEGR")?.down(&self.pack, &["NONR", "GEPM"])?.read(&self.pack)?;
        self.cells.iter().filter(|c| !c.lone && want(c)).map(|c| guarded(&c.name, || {
            let n = c.entry.down(&self.pack, &["NONR"])?; let mut terrain = n.down(&self.pack, &["GRTD"])?.read(&self.pack)?.into_owned(); terrain.resize(terrain.len().next_multiple_of(4), 0); let (mut boxes, mut doors) = (vec![], vec![]);
            if let Some(b) = n.kid(&self.pack, "GEPM")? {
                let b = b.read(&self.pack)?; let mut at = 0x10 + u32_(&b, 0x1C) as usize; let middle = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [c.min[0] + 256., 0., c.min[1] + 256.]]; // relative to the middle of the cell
                for _ in 0..u32_(&b, 0x14) {
                    let size = solids(&b, at, &middle, &mut boxes)?;
                    at += size;
                }
            }
            // The things that stand here and cannot be knocked over: metal ramps, steps, containers. Their shapes lie in the common GEPM
            let shapes = &shapes; let own = instances(&n.down(&self.pack, &["GEBI"])?.read(&self.pack)?); let list = match n.kid(&self.pack, "JNR!")? { Some(j) => shaped(&j.read(&self.pack)?)?, None => vec![] };
            for (at, i) in list { let q = own.get(i).ok_or("a shape of a thing that is not there")?; if self.falls.contains_key(&q.model) { continue; } let first = boxes.len(); solids(shapes, at + 0x20, &q.m, &mut boxes)?; let door = hotspot::door(q.model); if door > 0 { doors.extend((first..boxes.len()).map(|i| (i, door))); } }
            Ok(CellData { min: c.min, terrain, boxes, doors })
        })).collect()
    }
}
/// A second bunch of leaves for every one of a tree, for the Modern look: beside the first, a little smaller and turned, so the crown gets thicker. All corners of a bunch have the same place, so they move together. Its size for the older looks is 0: there it folds up and the picture stays the game's.
/// from: where the leaves of the tree begin, reach and wide: in what their place in the crown is counted (see above)
fn more_leaves(verts: &mut Vec<u8>, from: usize, reach: f32, wide: f32) {
    let own = verts[from..].to_vec(); for v in own.chunks_exact(32) {
        let mut v: [u8; 32] = v.try_into().unwrap(); let at: [f32; 3] = std::array::from_fn(|k| f32::from_le_bytes(v[k * 4..][..4].try_into().unwrap())); let half = |o: usize| from_half(u16::from_le_bytes([v[o], v[o + 1]])); let (turn, size) = (half(16), half(18));
        let dice = |n: f32| ((at[0] * 12.9 + at[1] * 78.2 + at[2] * 37.7 + n * 19.3).sin() * 437.5).rem_euclid(1.); let go: [f32; 3] = std::array::from_fn(|k| (dice(k as f32) * 2. - 1.) * size as f32 * if k == 1 { 0.45 } else { 0.7 });
        for k in 0..3 { v[k * 4..][..4].copy_from_slice(&(at[k] + go[k]).to_le_bytes()); let d = v[24 + k] as i8 as f32 + go[k] / wide / reach * 127.; v[24 + k] = d.round().clamp(-127., 127.) as i8 as u8; }
        let put = |v: &mut [u8; 32], o: usize, x: f64| v[o..o + 2].copy_from_slice(&to_half(x).to_le_bytes()); put(&mut v, 16, turn as f64 + dice(5.) as f64 * 6.283); put(&mut v, 18, size as f64 * (0.72 + 0.2 * dice(6.) as f64)); put(&mut v, 22, 0.); verts.extend(v);
    }
}
/// The streets of the game's round map. verts: place and colour (white streets, grey alleys, brown tracks, black edges a little lower); order: three corners a triangle; cells: middle, first corner, how many
pub struct Streets { pub verts: Vec<[f32; 4]>, pub order: Vec<u32>, pub cells: Vec<([f64; 2], u32, u32)> }
/// They lie in media/NonCityGadgets.fchunk, one model for every 512 m of the city, drawn with the material MinimapRoad (0x7689C0 asks for them by number)
pub fn streets(game: &Path) -> Res<Streets> {
    let p = Pack::open(&game.join("media/NonCityGadgets.fchunk"))?; guarded("the streets of the map", || {
        let mut out = Streets { verts: vec![], order: vec![], cells: vec![] };
        for e in crate::pack::root(&p)? {
            if e.kid(&p, "NONR")?.is_none() { continue; } let mut own = vec![]; e.walk(&p, "MACO", &mut |m| { let (_, uid, path, _) = material(&p, m)?; if path.contains("minimaproad") { own.push(uid); } Ok(()) })?; if own.is_empty() { continue; }
            let l = Library::read(&p, e)?; let mut known: HashMap<(Uid, usize), u32> = HashMap::new(); let mut subs: Vec<&Sub> = l.parts.values().flat_map(|q| &q.subs).filter_map(|u| l.subs.get(u)).filter(|s| own.contains(&s.material)).collect(); subs.sort_by_key(|s| s.first);
            for s in subs {
                let (v, ix) = (l.vbs.get(&s.vb).ok_or("no corners")?, l.ibs.get(&s.ib).ok_or("no triangles")?); let (at, tint) = (v.attr(POSITION).ok_or("no places")?, v.attr(19).ok_or("no colours")?); let first = out.order.len(); let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
                for i in &ix[s.first..s.first + s.count] { let n = s.base + *i as usize; let k = *known.entry((s.vb, n)).or_insert_with(|| { let (p, c) = (at.get(n), tint.get(n).map(|x| x as u8)); out.verts.push([p[0], p[1], p[2], f32::from_bits(u32::from_le_bytes([c[0], c[1], c[2], 255]))]); out.verts.len() as u32 - 1 }); let p = out.verts[k as usize]; for (a, x) in [p[0], p[2]].into_iter().enumerate() { lo[a] = lo[a].min(x as f64); hi[a] = hi[a].max(x as f64); } out.order.push(k); }
                out.cells.push(([(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2.], first as u32, s.count as u32));
            }
        }
        if out.cells.is_empty() { return Err("no streets for the map".into()); } Ok(out)
    })
}
/// What is common to all materials: the list of its values, number, name, values
type Values = HashMap<String, (u32, [u8; 16])>;
fn material(s: &impl Source, m: Entry) -> Res<(Entry, Uid, String, Values)> {
    let mut values = HashMap::new(); let marc = m.down(s, &["MARC"])?; for p in marc.kids(s)?.iter().filter(|p| p.is("MARP")) { let b = p.read(s)?; let n = text(&b[..32]); let n = if n.starts_with("ss_") { format!("{n} {:x}", u32_(&b, 36)) } else { n }; values.insert(n, (u32_(&b, 48), b[32..48].try_into().unwrap())); }
    Ok((marc, u64_(&m.down(s, &["MAHE"])?.read(s)?, 0), short(&text(&m.down(s, &["MATX"])?.read(s)?)), values))
}
fn leafy(b: &Buffer) -> bool { b.attr(POSITION).is_some_and(|a| a.float()) && b.attr(NORMAL).is_some_and(|a| a.float()) }

/// A direction in 4 bytes: the ball laid out on a square (up in the middle), 16 bits for each side. Nothing at all becomes up
fn oct(d: [f32; 3]) -> [u8; 4] {
    let l = d.iter().map(|x| x.abs()).sum::<f32>(); if l < 1e-6 { return [0; 4]; } let [x, y, z] = d.map(|a| a / l); let side = |a: f32| if a < 0. { -1. } else { 1. };
    let [u, v] = (if y < 0. { [(1. - z.abs()) * side(x), (1. - x.abs()) * side(z)] } else { [x, z] }).map(|a| ((a * 32767.).round() as i16).to_le_bytes()); [u[0], u[1], v[0], v[1]]
}
/// The way back
fn unoct(b: [u8; 4]) -> [f64; 3] { let [x, z] = [[b[0], b[1]], [b[2], b[3]]].map(|a| i16::from_le_bytes(a) as f64 / 32767.); let y = 1. - x.abs() - z.abs(); let side = |a: f64| if a < 0. { -1. } else { 1. }; if y < 0. { [(1. - z.abs()) * side(x), y, (1. - x.abs()) * side(z)] } else { [x, y, z] } }
/// Points (32 bytes each) of a thing that was turned about `from` and moved to `at`. turn: where the axes of the world went
pub fn moved(points: &[u8], from: [f64; 3], at: [f64; 3], turn: [[f64; 3]; 3]) -> Vec<u8> {
    let mut out = points.to_vec(); let go = |v: [f64; 3]| -> [f64; 3] { std::array::from_fn(|k| v[0] * turn[0][k] + v[1] * turn[1][k] + v[2] * turn[2][k]) };
    for b in out.chunks_exact_mut(32) { let p = go(std::array::from_fn(|k| f32_(b, k * 4) as f64 - from[k])); for k in 0..3 { b[k * 4..][..4].copy_from_slice(&((p[k] + at[k]) as f32).to_le_bytes()); } let n = oct(go(unoct([b[24], b[25], b[26], b[27]])).map(|x| x as f32)); b[24..28].copy_from_slice(&n); } out
}
/// packed: what goes to the card as the normal; for a leaf its place in the crown
#[derive(Clone, Copy)]
struct V { pos: [f32; 3], uv: [u16; 4], uv3: [u16; 2], nrm: [f32; 3], packed: [u8; 4], light: [u8; 4] }
impl V {
    fn write(&self, out: &mut Vec<u8>) {
        let mut b = [0u8; 32]; for k in 0..3 { b[k * 4..][..4].copy_from_slice(&self.pos[k].to_le_bytes()); } for k in 0..4 { b[12 + k * 2..][..2].copy_from_slice(&self.uv[k].to_le_bytes()); b[24 + k] = self.packed[k]; b[28 + k] = self.light[k]; }
        for k in 0..2 { b[20 + k * 2..][..2].copy_from_slice(&self.uv3[k].to_le_bytes()); } out.extend(b);
    }
}

/// A sign of the game as a picture. reach: how far it goes from its middle, in units of its model
#[derive(Clone)] pub struct Emblem { pub image: crate::png::Image, pub reach: f64, pub veil: Option<Veil> }
/// The second layer of the big sign, 5.6 cm before it (hotspot.matxml): it draws what is behind it once more, bent by waves, with specks and a pale blue below. corners: three for each triangle, place (y up), colour and place on the pictures; pictures: colour, waves, specks
#[derive(Clone)] pub struct Veil { pub corners: Vec<[f32; 8]>, pub pictures: [crate::png::Image; 3] }
/// The game's two signs of a film token, over the street and on the small map (289 and 290 in targetstyles.lua): flat models with coloured corners
const TOKENS: [Uid; 2] = [0x2D48F77060211210, 0x2D48F8737A211210];
pub fn emblems(game: &Path) -> Res<[Emblem; 2]> { signs(game, &TOKENS)?.try_into().map_err(|_| "they are not there".into()) }
/// The picture of the whole city from above and its light, for the map of the pause menu. A pair of its own in MegaMesh.sp, beside the one of the far ground; no material names it, and compared with the running game's map it is this one. Every place: xz * 9.3005954e-5 + 0.5
pub struct Around { pub colour: Dds, pub light: Dds }
const FROM_ABOVE: [Uid; 2] = [0x2AC6B99EF4491250, 0x2AC6B924F2491250];
impl Around {
    pub fn read(game: &Path) -> Res<Around> {
        let p = Pack::open(&game.join("Install/MegaMesh.sp"))?; guarded("the picture of the city", || {
            let mut pictures = HashMap::new(); for e in root(&p)? { e.walk(&p, "TEXC", &mut |t| { pictures.insert(u64_(&t.down(&p, &["UIDC"])?.read(&p)?, 0), t.down(&p, &["DXTC"])?); Ok(()) })?; }
            let one = |uid: Uid| -> Res<Dds> { Ok(Dds { bytes: pictures.get(&uid).ok_or("a picture of the city is missing")?.read(&p)?.into_owned() }) }; Ok(Around { colour: one(FROM_ABOVE[0])?, light: one(FROM_ABOVE[1])? })
        })
    }
}
/// The models behind the numbers the scripts call gadgetID. The list "UID Lookup" in media/NonCityGadgets.fchunk: how many, 8 bytes, then the numbers (2 bytes each), then the models in the same order (8 bytes each). Confirmed: 289 and 290 are TOKENS
pub fn gadgets(game: &Path, numbers: &[u16]) -> Res<Vec<Emblem>> { let all = gadget_models(game)?; signs(game, &numbers.iter().map(|n| all.get(n).copied().ok_or_else(|| format!("the game has no sign {n}"))).collect::<Res<Vec<_>>>()?) }
pub mod hotspot;
fn gadget_models(game: &Path) -> Res<HashMap<u16, Uid>> {
    let b = std::fs::read(game.join("media/NonCityGadgets.fchunk")).map_err(|e| e.to_string())?; const HEAD: &[u8] = b"UID Lookup>>>>"; let at = b.windows(HEAD.len()).position(|w| w == HEAD).ok_or("no list of the signs")? + 40;
    guarded("The list of the signs", || { let n = u32_(&b, at) as usize; let (ids, models) = (at + 12, at + 12 + 2 * n); Ok((0..n).map(|i| (u16::from_le_bytes([b[ids + 2 * i], b[ids + 2 * i + 1]]), u64_(&b, models + 8 * i))).collect()) })
}
fn signs(game: &Path, wanted: &[Uid]) -> Res<Vec<Emblem>> {
    let p = Pack::open(&game.join("media/NonCityGadgets.fchunk"))?;
    guarded("The signs of the map", || {
        for e in root(&p)? {
            if e.kid(&p, "NONR")?.is_none() { continue; } let l = Library::read(&p, e)?; if wanted.iter().any(|t| !l.parts.contains_key(t)) { continue; } let (mut pictures, mut laid) = (HashMap::new(), HashMap::new());
            e.walk(&p, "TEXC", &mut |t| { pictures.insert(u64_(&t.down(&p, &["UIDC"])?.read(&p)?, 0), t.down(&p, &["DXTC"])?); Ok(()) })?; e.walk(&p, "MACO", &mut |m| { let (_, uid, _, v) = material(&p, m)?; laid.insert(uid, ["g_texDiffuseMap", "g_texNormalTex", "g_texNoiseTex"].map(|n| v.get(n).map_or(0, |v| u64_(&v.1, 0)))); Ok(()) })?;
            let one = |uid: &Uid| -> Res<Emblem> {
                let (mut all, mut reach, mut veil) = (vec![], 0f64, None);
                for s in l.parts[uid].subs.iter().filter_map(|u| l.subs.get(u)) {
                    let v = l.vbs.get(&s.vb).ok_or("no corners")?; let [at, tint, uv] = [POSITION, COLOUR, UV0].map(|k| v.attr(k)); let (Some(at), Some(tint), Some(uv)) = (at, tint, uv) else { return Err("other corners than expected".into()) };
                    let threes: Vec<[crate::canvas::Corner; 3]> = l.ibs.get(&s.ib).ok_or("no triangles")?[s.first..s.first + s.count].chunks_exact(3).map(|t| [0, 1, 2].map(|k| { let n = s.base + t[k] as usize; let (a, c, u) = (at.get(n), tint.get(n), uv.get(n)); ([a[0] as f64, a[1] as f64], c.map(|x| x / 255.), [u[0] as f64, u[1] as f64]) })).collect();
                    let deep = l.ibs[&s.ib][s.first..s.first + s.count].iter().map(|t| at.get(s.base + *t as usize)[2]).sum::<f32>() / s.count.max(1) as f32; if deep < -0.01 {
                        if let Some(names) = laid.get(&s.material) { let mut out = vec![]; for n in names { let t = pictures.get(n).ok_or("a picture of the veil is missing")?; out.push(Dds { bytes: t.read(&p)?.into_owned() }.rgba()?); } if let Ok(pictures) = out.try_into() { veil = Some(Veil { corners: threes.iter().flatten().map(|(p, c, t)| [p[0] as f32, p[1] as f32, c[0], c[1], c[2], c[3], t[0] as f32, t[1] as f32]).collect(), pictures }); } } continue;
                    } for c in threes.iter().flatten() { reach = reach.max(c.0[0].abs()).max(c.0[1].abs()); }
                    let pic = match laid.get(&s.material).and_then(|t| pictures.get(&t[0])) { Some(t) => Some(Dds { bytes: t.read(&p)?.into_owned() }.rgba()?), None => None }; all.push((deep, (threes, pic)));
                }
                all.sort_by(|a, b| a.0.total_cmp(&b.0)); let all: Vec<_> = all.into_iter().map(|a| a.1).collect(); Ok(Emblem { image: crate::canvas::models(256, reach, &all), reach, veil })
            }; return wanted.iter().map(one).collect();
        } Err("they are not there".into())
    })
}
/// The lightest of the game's weights for things, kg
const LIGHT: f64 = 10.;
/// How heavy the game takes each thing of its list PROP: a class at 0x63, or for the fourth class a number of its own at 0x54
fn weights(pack: &Pack) -> Res<HashMap<Uid, f64>> {
    let top = root(pack)?; let b = top.iter().find(|e| e.is("GEGR")).ok_or("no GEGR")?.down(pack, &["NONR", "PROP"])?.read(pack)?.into_owned(); let from = u32_(&b, 8) as usize;
    crate::pack::guarded("The weights of the props", || Ok((0..u32_(&b, 4) as usize).map(|i| from + i * 0x70).map(|r| (u64_(&b, r + 0x40), match b[r + 0x63] { 0 => LIGHT, 1 => 300., 2 => 1000., _ => f32_(&b, r + 0x54) as f64 })).collect()))
}
/// What every model of the street throws when it is hit, from the table ASRD (`docs/FORMATS.md`, "What a thing throws"). Of its two kinds of entries only the longer one, and of that only what answers to a blow
fn thrown(pack: &Pack) -> Res<HashMap<Uid, Arc<Vec<Shot>>>> {
    let top = root(pack)?; let b = top.iter().find(|e| e.is("GEGR")).ok_or("no GEGR")?.down(pack, &["NONR", "ASRD"])?.read(pack)?.into_owned();
    crate::pack::guarded("What things throw", || {
        let mut out = HashMap::new();
        for row in (0..u32_(&b, 4) as usize).map(|i| 0x10 + 0x10 * i) {
            let mut o = row + u32_(&b, row + 12) as usize; let mut all = vec![];
            for _ in 0..u32_(&b, row + 8) { match b[o + 7] >> 2 { 4 => o += 20, 5 => { let cause = u16_(&b, o + 24); if cause & 2 != 0 { all.push(Shot { event: u32_(&b, o + 8), level: u32_(&b, o + 28), rides: cause & 8 != 0, at: packed_place(&b[o..o + 8]), to: packed_way(u32_(&b, o + 12).rotate_left(16)) }); } o += 32; } k => return Err(format!("an entry of the unknown kind {k}")) } }
            out.insert(u64_(&b, row), Arc::new(all));
        } Ok(out)
    })
}
/// The same table by itself, for the effects that are needed
pub fn shots(game: &Path) -> Res<HashMap<Uid, Arc<Vec<Shot>>>> { thrown(&Pack::open(&crate::data::map_file(game))?) }
/// A place in 7 bytes (0x4892B0): steps of 1/22 m, for the height of 1/13, with two more bits for x and z in the upper ones of y; or, with a bit in the seventh byte, all three alike in steps of 1/42
fn packed_place(b: &[u8]) -> [f64; 3] {
    let [x, y, z] = [0, 2, 4].map(|k| u16_(b, k) as i32); if b[6] & 8 != 0 { return [x, y, z].map(|v| (v - 0x7E00) as f64 / 42.); }
    [((x | (y & 0x3000) << 4) - 0x1EF00) as f64 / 22., ((y & 0xFFF) - 0x514) as f64 / 13., ((z | (y & 0xC000) << 2) - 0x1EF00) as f64 / 22.]
}
/// The way a turn in 4 bytes looks (0xBA8AD0): the largest of the four numbers of a quaternion is left out, the upper two bits name it, the next two the one that has 10 bits; the others have 9
fn packed_way(w: u32) -> [f64; 3] {
    let (largest, fine) = ((w >> 30) as usize, (w >> 28 & 3) as usize); let mut rest = [w >> 9 & 0x1FF, w & 0x1FF].into_iter(); let mut q: [f64; 4] = std::array::from_fn(|i| if i == largest { 0. } else if i == fine { ((w >> 18 & 0x3FF) as f64 - 511.) * 0.001_382_416_6 } else { (rest.next().unwrap() as f64 - 255.) * 0.002_259_687_3 });
    q[largest] = (1. - q.iter().map(|v| v * v).sum::<f64>()).max(0.).sqrt(); let [x, y, z, w] = q; [2. * (x * z + w * y), 2. * (y * z - w * x), 1. - 2. * (x * x + y * y)]
}
#[cfg(test)] mod throw_tests { use super::*; use crate::math::len;
    #[test] fn the_city_from_above() { let Ok(game) = crate::data::need_game() else { return }; let a = Around::read(&game).unwrap(); let (c, l) = (a.colour.rgba().unwrap(), a.light.rgba().unwrap()); assert_eq!([c.w, c.h, l.w, l.h], [2048; 4]); let mean = |p: &crate::png::Image, k: usize| p.px.chunks_exact(4).map(|p| p[k] as f64).sum::<f64>() / (2048. * 2048. * 255.); assert!((mean(&c, 2) - 0.299).abs() < 0.01 && mean(&l, 2) < 0.01 && (mean(&l, 1) - 0.664).abs() < 0.01); }
    #[test] fn signs_have_their_numbers() { let Ok(game) = crate::data::need_game() else { return }; let all = gadget_models(&game).unwrap(); assert_eq!([289, 290].map(|n| all[&n]), TOKENS); }
    #[test] fn places_and_ways() { let b = |x: u16, y: u16, z: u16, h: u8| { let mut o = [x.to_le_bytes(), y.to_le_bytes(), z.to_le_bytes()].concat(); o.extend([h, 0]); o }; assert_eq!(packed_place(&b(0x7E00 + 42, 0x7E00 - 84, 0x7E00, 8)), [1., -2., 0.]); assert_eq!(packed_place(&b(0xEF00 + 22, 0x1000 | 0x514 + 26, 0xEF00, 0))[..2], [1., 2.]);
        let rest = 511 << 18 | 255 << 9 | 255; assert!((packed_way(3 << 30 | rest)[2] - 1.).abs() < 1e-9, "no turn looks along z"); assert!((packed_way(1 << 30 | rest)[2] + 1.).abs() < 1e-9, "half a turn around y looks back"); }
    /// The whole table: every place is in or near its thing and every way as long as 1. Needs the game
    #[test] fn what_things_throw() {
        let Ok(g) = crate::data::need_game() else { return }; let all = shots(&g).unwrap(); assert_eq!(all.len(), 246); let of = |u: Uid| all[&u].iter().map(|s| (s.event, s.level)).collect::<Vec<_>>(); assert_eq!(of(0x2572e62ba00f1200), [(0x23251D42, 2), (0xE83A7785, 1)]);
        let l: Vec<_> = all.values().flat_map(|l| l.iter()).collect(); assert_eq!((l.len(), l.iter().filter(|s| s.rides).count()), (299, 254)); for s in l { assert!(s.level < 3 && len(s.at) < 20. && (len(s.to) - 1.).abs() < 1e-6, "{s:?}"); }
        let w = weights(&Pack::open(&crate::data::map_file(&g)).unwrap()).unwrap(); let mut many = std::collections::BTreeMap::new(); for v in w.values() { *many.entry(*v as u32).or_insert(0) += 1; } println!("kg: {many:?}"); assert!(w.values().all(|v| (1. ..=20000.).contains(v)));
    }
}
#[cfg(test)] mod prop_tests { use super::*;
    /// The game's materials of the things on the street. Needs the game
    #[test] fn materials() { let Ok(g) = crate::data::need_game() else { return }; let pack = Pack::open(&g.join("Install/san_francisco.dngc")).unwrap(); let k = prop_kinds(&pack).unwrap(); println!("{} models", k.len()); assert!(k.len() >= 140 && k[&HYDRANTS[0]] == 36 && k[&0x2626de59996a1200] == 41 && k[&0x257ec550ce0f1200] == 13); }
}

/// Which shape belongs to which thing of a cell (block JNR!: a tree of fields, then pairs of a place in GEPM and the number of the thing in GEBI, then FFFE). Bit 24: a shape of the cell itself, those are read whole.
/// Confirmed on all files: every pair names a thing that is there, and the running game answers the wheels with these shapes (docs/FORMATS.md)
fn shaped(j: &[u8]) -> Res<Vec<(usize, usize)>> {
    if j.len() < 16 { return Err("JNR! too short".into()); } let (end, many) = (u32_(j, 4) as usize, u32_(j, 12) as usize); if end > j.len() || end < 8 + many * 8 { return Err("JNR! of an unknown size".into()); }
    Ok((end - 8 - many * 8..end - 8).step_by(8).filter(|&o| u32_(j, o) >> 24 == 0).map(|o| (u32_(j, o) as usize, u32_(j, o + 4) as usize)).collect())
}
/// The solids of the shape at `at`, put where the thing with the matrix m stands; numbers as in `CellData::boxes`. Says how long the shape is.
/// Confirmed on all 33 746 shapes: when there are several solids, the first one only encloses the others. Type 1 is a cylinder along its y: half its height, then its radius; here a box of the same area
fn solids(g: &[u8], at: usize, m: &[V3; 4], out: &mut Vec<[f64; 16]>) -> Res<usize> {
    if at + 16 > g.len() { return Err("a shape past the end".into()); } let (size, body) = (u32_(g, at) as usize, u32_(g, at + 4) as usize); if size != body + 16 || body == 0 || body % 0x60 != 0 || at + size > g.len() { return Err("a shape of an unknown size".into()); }
    for o in (at + 16..at + size).step_by(0x60).skip((body > 0x60) as usize) {
        let f = |k: usize| f32_(g, o + k * 4) as f64; let turned = |k: usize| (0..3).fold([0.; 3], |a, i| add(a, m[i], f(k + i))); let c = add(turned(12), m[3], 1.); let ax = [0, 4, 8].map(turned); let long = ax.map(len); let kind = u32_(g, o + 0x44); let round = f(21) * 0.886; let h = if kind & 255 == 1 { [round, f(20), round] } else { [f(20), f(21), f(22)] };
        let mut b = [kind as f64, c[0], c[1], c[2], 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.]; for i in 0..3 { let l = long[i].max(1e-9); for k in 0..3 { b[4 + i * 3 + k] = ax[i][k] / l; } b[13 + i] = h[i] * long[i]; } out.push(b);
    } Ok(size)
}
/// The game's material of a shape in GEPM: the upper byte of its type
fn material_of(g: &[u8], at: usize) -> Option<u8> { let at = at + 0x20; if at + 16 > g.len() { return None; } let (size, body) = (u32_(g, at) as usize, u32_(g, at + 4) as usize); if size != body + 16 || at + size > g.len() { return None; } (at + 16..at + size).step_by(0x60).map(|o| u32_(g, o + 0x44) >> 8).find(|k| (1..64).contains(k)).map(|k| k as u8) }
fn prop_kinds(pack: &Pack) -> Res<HashMap<Uid, u8>> {
        let top = crate::pack::root(pack)?; let n = top.iter().find(|e| e.is("GEGR")).ok_or("no GEGR")?.down(pack, &["NONR"])?; let (p, g) = (n.down(pack, &["PROP"])?.read(pack)?.into_owned(), n.down(pack, &["GEPM"])?.read(pack)?.into_owned());
        crate::pack::guarded("Props", || { let mut out = HashMap::new(); for i in 0..u32_(&p, 4) as usize { let r = 0x60 + i * 0x70; if let Some(k) = material_of(&g, u32_(&p, r + 24) as usize) { out.insert(crate::pack::u64_(&p, r), k); } } Ok(out) })
    }

#[cfg(test)] mod leaves { use super::*;
    #[test] fn added_leaves_fold_up_in_the_older_looks() {
        let mut v = vec![]; for a in [0.8f64, 2.4, 3.9, 5.5] { let mut b = [0u8; 32]; for (k, x) in [10f32, 20., 30.].iter().enumerate() { b[k * 4..][..4].copy_from_slice(&x.to_le_bytes()); } for (o, x) in [(16, a), (18, 0.9), (22, 1.1)] { b[o..o + 2].copy_from_slice(&to_half(x).to_le_bytes()); } b[25] = 60; v.extend(b); }
        let own = v.clone(); more_leaves(&mut v, 0, 1., 5.); assert_eq!((v.len(), &v[..128]), (256, &own[..])); let f = |i: usize, o: usize| f32::from_le_bytes(v[i * 32 + o..][..4].try_into().unwrap()); let h = |i: usize, o: usize| from_half(u16::from_le_bytes([v[i * 32 + o], v[i * 32 + o + 1]])) as f32;
        for i in 4..8 { assert_eq!(h(i, 22), 0.); assert!((0.6..0.9).contains(&h(i, 18))); for o in [0, 4, 8] { assert_eq!(f(i, o), f(4, o)); assert!((f(i, o) - f(0, o)).abs() <= 0.7); } assert!((h(i, 16) - h(i - 4, 16) - h(4, 16) + h(0, 16)).abs() < 0.02); }
    }
}
