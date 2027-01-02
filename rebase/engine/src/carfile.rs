//! Cars of mods: `mods/<name>/cars/<name>.car`. One format for the cars of all games; the program that makes them has its own repository (uni-ReDSF), and this only reads them, so no format of another game is known here.
//! The file, byte by byte: docs/FORMATS.md. Axes are ours: +x left, +y up, +z front, metres.
//! Not there yet: panels that dent and come off, a driver, handling of its own (the car drives like the one it is based on, `handling.txt` changes that).
use crate::{cars::{Bend, Car, Kind, Mask, Material, Paint, NONE}, math::V3, pack::{guarded, Dds, Res}};
use std::{collections::BTreeMap, fs, path::Path};

/// Numbers one after another. Past the end it says so instead of stopping the program
struct Read<'a> { b: &'a [u8], at: usize }
impl<'a> Read<'a> {
    fn new(b: &'a [u8]) -> Self { Read { b, at: 0 } }
    fn take(&mut self, n: usize) -> Res<&'a [u8]> { let end = self.at.checked_add(n).ok_or("a length without sense")?; let r = self.b.get(self.at..end).ok_or("the file ends too early")?; self.at = end; Ok(r) }
    fn u8(&mut self) -> Res<u8> { Ok(self.take(1)?[0]) }
    fn u16(&mut self) -> Res<u16> { Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap())) }
    fn u32(&mut self) -> Res<u32> { Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    fn f32(&mut self) -> Res<f32> { Ok(f32::from_bits(self.u32()?)) }
    fn floats<const N: usize>(&mut self) -> Res<[f32; N]> { let mut o = [0.; N]; for x in &mut o { *x = self.f32()?; } Ok(o) }
    /// How many things follow. Each takes at least `size` bytes, so a broken file cannot ask for all the memory
    fn count(&mut self, size: usize) -> Res<usize> { let n = self.u32()? as usize; if n.saturating_mul(size) > self.b.len() - self.at { return Err("a number of things without sense".into()); } Ok(n) }
    fn text(&mut self) -> Res<String> { let n = self.count(1)?; Ok(String::from_utf8_lossy(self.take(n)?).into_owned()) }
}


/// More than any car needs (the heaviest tried: 303,000 triangles), and little enough that a small file cannot fill the memory
const TRIANGLES: usize = 3_000_000; const SURFACES: usize = 1000; const PICTURES: usize = 1000;
const MAGIC: &[u8; 8] = b"RDSFCAR2"; const KINDS: [Kind; 9] = [Kind::Paint, Kind::Glass, Kind::Trim, Kind::Tyre, Kind::Chrome, Kind::Lights, Kind::Gloss, Kind::Chassis, Kind::Decal];
/// light: 0 in a dark corner. lamp: as in `Bend`
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Dot { pub p: [f32; 3], pub n: [f32; 3], pub uv: [f32; 2], pub light: f32, pub lamp: u8 }
/// colour: without a picture; paint and glass read it as the shaders do (paint: how much light, how glossy, how much of it is paint; glass: light, reflection, how dark)
#[derive(Clone, PartialEq, Debug)] pub struct Surface { pub name: String, pub kind: Kind, pub inside: bool, pub picture: Option<u32>, pub colour: [f32; 3], pub spec: f32, pub power: f32, pub reflect: f32, pub f0: f32 }
/// Triangles of one surface that move together. wheel: -1 the body, else the number in `Port::wheels`
#[derive(Clone, PartialEq, Debug)] pub struct Pile { pub surface: u32, pub wheel: i32, pub dots: Vec<Dot>, pub index: Vec<u32> }
/// wheels: hub and radius; left front, right front, left rear, right rear. like: the number of the car it is based on (handling, sound). shade: a simple body that throws the shadow
#[derive(Clone, Default)] pub struct Port { pub name: String, pub from: String, pub like: u32, pub paints: Vec<([f32; 3], bool)>, pub wheels: Vec<([f32; 3], f32)>, pub pipes: Vec<[f32; 3]>, pub shade: Vec<f32>, pub pictures: Vec<Dds>, pub surfaces: Vec<Surface>, pub piles: Vec<Pile> }
/// How much light from around reaches a surface, when the file does not say: means by area of cars 62 and 150 of the game (2026-12-29), a little more on what looks up. Without it cabins and chrome shine in the Original look
fn shade(k: Kind, inside: bool, up: f32) -> f32 { let l = match (k, inside) { (Kind::Paint, _) => 0.54, (Kind::Glass, _) => 0.72, (Kind::Lights, _) => 0.44, (Kind::Chrome, _) => 0.4, (Kind::Gloss, false) => 0.3, (Kind::Decal, false) => 0.5, _ => 0.2 }; (l * (1. + 0.35 * up)).clamp(0.05, 1.) }
impl Surface {
    fn material(&self) -> Material {
        let c: V3 = self.colour.map(|x| x as f64); let [spec, power, reflect, f0] = [self.spec, self.power, self.reflect, self.f0].map(|x| x as f64); let shine = match self.kind { Kind::Chrome => [1., 1., 0., 1.], Kind::Glass => [0.25, 0.2, -0.1, 1.], Kind::Gloss | Kind::Lights => [reflect, f0, 0., 5.], _ => [0.; 4] };
        let c = if self.kind == Kind::Chrome { c.map(|x| x * 0.15) } else { c }; /* the picture of the game's chrome is that dark, the rest is reflection */ Material { name: self.name.clone(), kind: self.kind, tex: self.picture.map(|p| p as usize), packed: false, inside: self.inside, spec, spec_power: power, mask: Mask::None, reflect, f0, fresnel: 5., shine, filter: (8, true, 0.), sharp: (spec * 0.2, power, Mask::None) /* the Original look: the game holds the highlight back with the green of its pictures, which these do not have */, colour: c, verts: vec![], groups: vec![], bend: vec![] }
    }
}
impl Port {
    /// Everything is checked here, so nothing in a mod can reach past an end later
    pub fn read(b: &[u8]) -> Res<Port> {
        let mut r = Read::new(b); if r.take(8)? != MAGIC { return Err("not a car of ReDSF, or one of another version: import it again".into()); } let mut c = Port { name: r.text()?, from: r.text()?, like: r.u32()?, ..Default::default() }; let good = |v: &[f32]| if v.iter().all(|x| x.is_finite() && x.abs() < 1000.) { Ok(()) } else { Err("a number without sense") };
        for _ in 0..r.count(13)? { let p = (r.floats()?, r.u8()? != 0); good(&p.0)?; c.paints.push(p); } for _ in 0..r.count(16)? { let w = (r.floats()?, r.f32()?); good(&w.0)?; if !(0.05..2.).contains(&w.1) { return Err("a wheel of a wrong size".into()); } c.wheels.push(w); } for _ in 0..r.count(12)? { let p = r.floats()?; good(&p)?; c.pipes.push(p); } let n = r.count(4)?; for _ in 0..n { c.shade.push(r.f32()?); } good(&c.shade)?; if n % 9 != 0 { return Err("half a triangle".into()); }
        for _ in 0..r.count(4)? { let n = r.count(1)?; let d = Dds { bytes: r.take(n)?.to_vec() }; if n < 128 || !d.bytes.starts_with(b"DDS ") || ![&b"DXT1"[..], b"DXT5"].contains(&d.kind()) || !(1..=8192).contains(&d.w()) || !(1..=8192).contains(&d.h()) { return Err("a picture that cannot be used".into()); } let block = if d.kind() == b"DXT1" { 8 } else { 16 }; if n < 128 + d.w().div_ceil(4) * d.h().div_ceil(4) * block { return Err("a picture ends too early".into()); } c.pictures.push(d); }
        for _ in 0..r.count(38)? { let name = r.text()?; let kind = *KINDS.get(r.u8()? as usize).ok_or("a surface of an unknown kind")?; let inside = r.u8()? != 0; let picture = Some(r.u32()?).filter(|p| *p != u32::MAX); if picture.is_some_and(|p| p as usize >= c.pictures.len()) { return Err("a surface without its picture".into()); } let colour = r.floats()?; good(&colour)?; let [spec, power, reflect, f0]: [f32; 4] = r.floats()?; if ![spec, power, reflect, f0].iter().all(|x| x.is_finite()) { return Err("a number without sense".into()); } c.surfaces.push(Surface { name, kind, inside, picture, colour, spec, power, reflect, f0 }); }
        for _ in 0..r.count(13)? {
            let (surface, wheel) = (r.u32()?, r.u8()? as i8 as i32); if surface as usize >= c.surfaces.len() || wheel < -1 || wheel >= c.wheels.len() as i32 { return Err("a part that belongs nowhere".into()); } let mut p = Pile { surface, wheel, dots: vec![], index: vec![] };
            for _ in 0..r.count(28)? { let at = r.floats()?; good(&at)?; let mut n = [0.; 3]; for x in &mut n { *x = r.u16()? as i16 as f32 / 32767.; } let uv = r.floats()?; good(&uv)?; p.dots.push(Dot { p: at, n, uv, light: r.u8()? as f32 / 255., lamp: r.u8()? }); } for _ in 0..r.count(4)? { p.index.push(r.u32()?); } if p.index.len() % 3 != 0 || p.index.iter().any(|&i| i as usize >= p.dots.len()) { return Err("a triangle without its corners".into()); } c.piles.push(p);
        }
        if c.wheels.len() != 4 { return Err(format!("{} wheels", c.wheels.len())); } if c.triangles() > TRIANGLES || c.shade.len() / 9 > TRIANGLES || c.surfaces.len() > SURFACES || c.pictures.len() > PICTURES { return Err("too large".into()); } let wide = |k: usize| { let l = c.wheels.iter().map(|w| w.0[k]); l.clone().fold(f32::MIN, f32::max) - l.fold(f32::MAX, f32::min) }; if !(0.3..8.).contains(&wide(0)) || !(0.5..20.).contains(&wide(2)) { return Err("wheels in unusual places".into()); } if r.at != b.len() { return Err("something stands behind the end".into()); } Ok(c)
    }
    pub fn triangles(&self) -> usize { self.piles.iter().map(|p| p.index.len() / 3).sum() }

    /// Puts the shape on the car it is based on: that one gives the handling, the sheets of dirt and scratches and the numbers of the paint
    pub fn on(&self, mut c: Car) -> Res<Car> {
        if c.drive.wheels.len() != 4 { return Err(format!("car {} has {} wheels, an imported one needs a base with 4", self.like, c.drive.wheels.len())); }
        // the hubs meet the ones of the base in height, the middle between the axles in length: the springs and the centre of mass are given from there
        let base = [1, 2].map(|k| c.drive.wheels.iter().map(|w| w.0[k]).sum::<f64>() / 4.); let own = [1, 2].map(|k| self.wheels.iter().map(|w| w.0[k] as f64).sum::<f64>() / 4.); let (up, on) = ((base[0] - own[0]) as f32, (base[1] - own[1]) as f32); let put = |p: [f32; 3]| [p[0], p[1] + up, p[2] + on]; let wide = |v: [f32; 3]| v.map(|x| x as f64);
        let mut which = vec![]; for w in &c.drive.wheels { let (left, front) = (w.0[0] > 0., w.0[2] > base[1]); which.push(self.wheels.iter().position(|q| (q.0[0] > 0., q.0[2] as f64 > own[1]) == (left, front)).ok_or("wheels in unusual places")?); } let number = |w: i32| if w < 0 { -1 } else { which.iter().position(|q| *q as i32 == w).map_or(-1, |i| i as i32) };
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]); let mut looks: BTreeMap<u32, BTreeMap<i32, Vec<&Pile>>> = BTreeMap::new(); for p in &self.piles { looks.entry(p.surface).or_default().entry(number(p.wheel)).or_default().push(p); } c.materials.clear();
        let open = self.piles.iter().flat_map(|p| &p.dots).all(|d| d.light > 0.99); // Assetto Corsa has nothing about dark corners: then the means of the game's own cars (`shade`)
        for (surface, by) in looks {
            let mut m = self.surfaces[surface as usize].material(); for (wheel, piles) in by { let from = m.verts.len() / 9; for p in piles { for &i in &p.index { let d = &p.dots[i as usize]; let q = put(d.p); for k in 0..3 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); } m.verts.extend([q[0], q[1], q[2], d.n[0], d.n[1], d.n[2], d.uv[0], d.uv[1], if open { shade(m.kind, m.inside, d.n[1]) } else { d.light }]); if wheel < 0 { m.bend.push(Bend { to: q, turn: [0.; 4], scratch: [0.; 2], panel: NONE, part: NONE, lamp: d.lamp, bulb: (NONE, 0.) }); } } } m.groups.push((wheel, from as i32, (m.verts.len() / 9 - from) as i32)); }
            if !m.verts.is_empty() { c.materials.push(m); }
        }
        if c.materials.is_empty() { return Err("a car without a shape".into()); } if (0..3).any(|k| hi[k] - lo[k] > 60.) { return Err("a car of more than 60 m".into()); } let key = self.name.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01B3)) | 1 << 63; /* numbers no texture of the game has */ c.textures = self.pictures.iter().enumerate().map(|(i, d)| (key.wrapping_add(i as u64) | 1 << 63, d.clone())).collect(); (c.panels, c.bodies, c.seats, c.gauges) = (vec![], 1, [None; 5], vec![]); c.shade = self.shade.chunks_exact(3).flat_map(|p| put([p[0], p[1], p[2]])).collect();
        let coat = c.paints.first().copied().unwrap_or(Paint { c2: [0.3, 0.02, 0.02], c3: [0.3, 0.02, 0.02], power: 1., bias: 0., reflect: 0.5, reflect_power: 1., sheen: 0.1, sheen_power: 5. }); if !self.paints.is_empty() { c.paints = self.paints.iter().map(|(c, metal)| { let c = wide(*c); Paint { c2: c, c3: c.map(|x| x * if *metal { 0.45 } else { 0.8 }), ..coat } }).collect(); }
        let (lo, hi) = (wide(lo), wide(hi)); let hubs = which.iter().map(|&i| (wide(put(self.wheels[i].0)), self.wheels[i].1 as f64)).collect(); let d = &mut c.drive; (d.wheels, d.min, d.max) = (hubs, lo, hi);
        // what the car collides with: a box around it that begins above the road, a cabin on it, and points under the floor
        let low = d.wheels.iter().map(|w| w.0[1]).fold(f64::MAX, f64::min) - 0.1; let low = low.max(lo[1]).min(hi[1] - 0.3); let half = low + (hi[1] - low) * 0.6; d.shell = Some(([lo[0], low, lo[2]], hi)); d.hull.clear();
        for x in [lo[0], hi[0]] { for z in [lo[2], hi[2]] { d.hull.extend([[x, low, z], [x, half, z]]); } for z in [-0.5, 0., 0.5] { d.hull.push([x, low, (lo[2] + hi[2]) / 2. + (hi[2] - lo[2]) / 2. * z]); } } for x in [lo[0] * 0.7, hi[0] * 0.7] { for z in [lo[2] * 0.45, hi[2] * 0.2] { d.hull.push([x, hi[1], z]); } }
        if !self.pipes.is_empty() { d.pipes = self.pipes.iter().take(4).map(|p| (wide(put(*p)), [0., 0., -1.])).collect(); } Ok(c)
    }
}

/// The car of a mod
pub fn open(file: &Path) -> Res<Port> { guarded(&file.display().to_string(), || Port::read(&fs::read(file).map_err(|e| e.to_string())?)) }
/// Only its name, for the list
pub fn title(file: &Path) -> Option<String> { use std::io::Read as _; let mut b = [0u8; 12]; let mut f = fs::File::open(file).ok()?; f.read_exact(&mut b).ok()?; if &b[..8] != MAGIC { return None; } let mut t = vec![0; u32::from_le_bytes(b[8..].try_into().unwrap()).min(200) as usize]; f.read_exact(&mut t).ok()?; Some(crate::guard::tame(&String::from_utf8_lossy(&t), 60)) }

#[cfg(test)] mod tests {
    use super::*;
    /// The smallest whole car, written by hand as FORMATS.md says
    fn small() -> Vec<u8> {
        let mut o = MAGIC.to_vec(); let n = |o: &mut Vec<u8>, x: u32| o.extend(x.to_le_bytes()); let f = |o: &mut Vec<u8>, l: &[f32]| for x in l { o.extend(x.to_le_bytes()); }; for t in ["Test", "by hand"] { n(&mut o, t.len() as u32); o.extend(t.as_bytes()); } n(&mut o, 62);
        n(&mut o, 1); f(&mut o, &[0.5, 0.1, 0.]); o.push(1); n(&mut o, 4); for (x, z) in [(0.7, 1.3), (-0.7, 1.3), (0.7, -1.2), (-0.7, -1.2)] { f(&mut o, &[x, 0.1, z, 0.3]); } n(&mut o, 1); f(&mut o, &[0.4, 0., -2.]); n(&mut o, 9); f(&mut o, &[0.; 9]);
        let mut d = vec![0u8; 136]; d[..4].copy_from_slice(b"DDS "); d[12] = 4; d[16] = 4; d[84..88].copy_from_slice(b"DXT1"); n(&mut o, 1); n(&mut o, 136); o.extend(&d); n(&mut o, 2); for (k, p) in [(0u8, 0u32), (3, u32::MAX)] { n(&mut o, 1); o.push(b'x'); o.extend([k, 0]); n(&mut o, p); f(&mut o, &[0.1, 0.2, 0.3, 1., 9., 0.5, 0.1]); }
        n(&mut o, 2); for (s, w, at) in [(0u32, 0xFFu8, [0., 0.5, 0.]), (1, 0, [0.7, 0.1, 1.3])] { n(&mut o, s); o.push(w); n(&mut o, 3); for (x, y) in [(0f32, 0f32), (0.1, 0.), (0., 0.1)] { f(&mut o, &[at[0] + x, at[1] + y, at[2]]); for v in [0i16, 0, 32767] { o.extend(v.to_le_bytes()); } f(&mut o, &[x, y]); o.extend([255, 24]); } n(&mut o, 3); for i in 0..3 { n(&mut o, i); } } o
    }
    #[test] fn a_car_is_read() {
        let b = small(); let p = Port::read(&b).unwrap(); assert_eq!((p.name.as_str(), p.like, p.triangles(), p.surfaces[0].kind, p.surfaces[1].picture), ("Test", 62, 2, Kind::Paint, None)); assert_eq!((p.piles[0].dots[1].uv, p.piles[0].dots[0].n, p.piles[0].dots[0].lamp), ([0.1, 0.], [0., 0., 1.], 24));
        for n in 0..b.len() { assert!(Port::read(&b[..n]).is_err(), "{n}"); let mut c = b.clone(); c[n] ^= 0xFF; let _ = Port::read(&c); } // cut or damaged: a message, never a crash
    }
    /// 200,000 damaged cars: read or refused, and what is read fits on a car of the game without a number that is none
    #[test] fn damaged_cars() { let b = small(); let mut d = crate::guard::tests::Dice(1); let mut good = 0; for _ in 0..200_000 { let c = crate::guard::tests::hurt(&b, &mut d); if let Ok(p) = Port::read(&c) { if let Ok(c) = p.on(base()) { good += 1; assert!(c.materials.iter().all(|m| m.verts.iter().all(|x| x.is_finite())) && c.drive.hull.iter().flatten().all(|x| x.is_finite())); } } } assert!(good > 1000, "{good}"); }
    /// A base with its wheels in another order, higher and further back than the ones of the shape
    fn base() -> Car { let wheels = [(-0.8, -1.4), (0.8, 1.2), (0.8, -1.4), (-0.8, 1.2)].map(|(x, z)| ([x, 0.35, z], 0.33)).to_vec(); let drive = crate::data::Drive { params: vec![0.; 607], wheels, hub_y: 0.3, min: [-1.; 3], max: [1.; 3], shell: None, hull: vec![], pipes: vec![], tails: vec![], tow: Default::default() }; Car { ready: Default::default(), wheel: Default::default(), shade: vec![], panels: vec![], scratches: None, grime: None, materials: vec![], textures: vec![], paints: vec![], bodies: 2, drive, seats: [Some([0.; 3]); 5], gauges: vec![] } }
    fn fits(p: &Port) {
        let c = p.on(base()).unwrap(); assert_eq!(c.textures.len(), p.pictures.len()); assert!(c.materials.iter().all(|m| m.tex.is_none_or(|t| t < c.textures.len()))); assert_eq!((c.drive.wheels.len(), c.drive.hub_y, c.bodies), (4, 0.3, 1)); assert!((c.drive.wheels.iter().map(|w| w.0[1]).sum::<f64>() / 4. - 0.35).abs() < 1e-6 && (c.drive.wheels.iter().map(|w| w.0[2]).sum::<f64>() / 4. + 0.1).abs() < 1e-6); assert!(c.materials.len() <= 64);
        for (a, b) in c.drive.wheels.iter().zip(&base().drive.wheels) { assert_eq!((a.0[0] > 0., a.0[2] > 0.), (b.0[0] > 0., b.0[2] > 0.)); }
        for m in &c.materials { let mut n = 0; for (i, g) in m.groups.iter().enumerate() { assert!(g.1 == n && g.2 > 0 && g.2 % 3 == 0 && (g.0 >= 0 || i == 0)); n += g.2; let mid = if g.0 >= 0 { c.drive.wheels[g.0 as usize].0 } else { continue }; for v in m.verts[g.1 as usize * 9..n as usize * 9].chunks(9) { assert!((v[1] as f64 - mid[1]).hypot(v[2] as f64 - mid[2]) < 0.45, "{}: a point far from its wheel", m.name); } } assert_eq!((m.verts.len(), m.bend.len() as i32), (n as usize * 9, m.groups.first().filter(|g| g.0 < 0).map_or(0, |g| g.2))); }
        let mut three = base(); three.drive.wheels.pop(); assert!(p.on(three).is_err());
    }
    #[test] fn the_shape_sits_on_its_base() { fits(&Port::read(&small()).unwrap()); }
    /// Cars made by uni-ReDSF, when there are some here: DSF_CARS=folder with .car files
    #[test] fn real_cars() { let Some(d) = std::env::var_os("DSF_CARS") else { return }; for f in fs::read_dir(d).unwrap().flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "car")) { let p = open(&f).unwrap(); println!("{}: {} triangles, {} surfaces", title(&f).unwrap(), p.triangles(), p.surfaces.len()); fits(&p); } }
}
