//! The game's own interface, played from its files (media/GUI_*.fchunk; docs/FORMATS.md, "Interface"). Nothing here is drawn after pictures: places, sizes, colours, texts and movement are the game's.
//! A page has objects (pictures, flat meshes, texts, one hanging on another) and scenes: curves that move them, 60 frames a second. The game starts scenes, gives texts to objects and sets some scenes to a frame (a bar is a scene as long as the bar).
//! The same in Python, slower, as a pattern: ../ui/draw.py. The layout of the records was described by the makers of MenusMaster (no licence: facts only, none of their code) and checked on all six packages (../ui/check.py).
use crate::{gpu::*, media, pack::*, progress::Prize, spv};
use std::{collections::{HashMap, HashSet}, path::Path, sync::Arc};

/// Pixels in a unit of a screen 1280 x 720: all of the page is seen, or it covers all of the window and its edge is cut off
fn unit(w: i32, h: i32, cover: bool) -> f64 { let (a, b) = (w as f64 / WIDE, h as f64 / TALL); if cover { a.max(b) } else { a.min(b) } }
pub mod garage; pub mod atlas; mod list; mod pause; pub mod starting; pub mod title;
pub use list::{Around, Hit, Line, List}; pub use pause::{Pause, ACTIVITY, DARE, FREE, STORY};

const NONE: u32 = u32::MAX; pub const WIDE: f64 = 1280.; pub const TALL: f64 = 720.;
type V2 = [f64; 2]; type M2 = [f64; 4]; // a turn: a point is a row in front of it
fn by(p: V2, m: M2) -> V2 { [p[0] * m[0] + p[1] * m[2], p[0] * m[1] + p[1] * m[3]] }
fn after(a: M2, b: M2) -> M2 { let (x, y) = (by([a[0], a[1]], b), by([a[2], a[3]], b)); [x[0], x[1], y[0], y[1]] }
fn turn(a: f64) -> M2 { let (s, c) = a.sin_cos(); [c, -s, s, c] }

/// A block of records that point at each other: SDF4
struct Block { b: Vec<u8>, /* for every four bytes: 0 nothing, 1 a pointer, from 2 on the class of the record that begins here */ marks: Vec<u8>, classes: Vec<String>, root: usize }
impl Block {
    fn new(d: &[u8]) -> Res<Block> {
        if &d[..4] != b"SDF4" || ![171, 173].contains(&u32_(d, 4)) { // 171 is GUI_SplitScreen: only the end of its texts is shorter, and that is not read
            return Err("an unknown block of the interface".into()); } let size = u32_(d, 16) as usize; let b = d[20..20 + size].to_vec(); let end = 20 + size;
        let (pointers, records, classes) = (u32_(d, end + 4) as usize, u32_(d, end + 8) as usize, u32_(d, end + 12) as usize); if classes > 250 { return Err("too many classes".into()); }
        let mut marks = vec![0; size / 4 + 1]; let at = end + 20; for i in 0..pointers { marks[u32_(d, at + 4 * i) as usize / 4] = 1; } let at = at + 4 * pointers; for i in 0..records { let r = u32_(d, at + 4 * i) as usize; marks[r / 4] = u32_(&b, r) as u8 + 2; } let at = at + 4 * records;
        let classes = (0..classes).map(|i| { let t = text(&d[at + 64 * i..at + 64 * i + 64]); t.strip_prefix("MmDk::").map(String::from).unwrap_or(t) }).collect::<Vec<_>>(); let mut s = Block { b, marks, root: 0, classes: vec![] }; let end = at + 64 * classes.len(); s.classes = classes; s.root = s.ptr(u32_(d, end) as usize).ok_or("no menu")?; Ok(s)
    }
    fn u(&self, a: usize) -> u32 { u32_(&self.b, a) }
    fn f(&self, a: usize) -> f64 { f32_(&self.b, a) as f64 }
    fn ptr(&self, a: usize) -> Option<usize> { (self.marks[a / 4] == 1).then(|| self.u(a) as usize) }
    fn need(&self, a: usize) -> Res<usize> { self.ptr(a).ok_or_else(|| format!("no pointer at {a:#x}")) }
    fn kind(&self, a: usize) -> &str { self.marks[a / 4].checked_sub(2).and_then(|k| self.classes.get(k as usize)).map_or("", |s| s) }
    fn text(&self, a: Option<usize>) -> String { a.map_or(String::new(), |a| text(&self.b[a..])) }
    fn chain(&self, first: Option<usize>, step: usize) -> Vec<usize> { std::iter::successors(first, |a| self.ptr(a + step)).take(100_000).collect() }
    /// Two numbers behind a pointer, `skip` bytes into the record
    fn two(&self, a: usize, kind: &str, skip: usize) -> Option<V2> { self.ptr(a).filter(|q| self.kind(*q) == kind).map(|q| [self.f(q + skip), self.f(q + skip + 4)]) }
    fn resource(&self, a: usize) -> Option<usize> { self.ptr(a).filter(|q| self.kind(*q) == "IResNode").and_then(|q| self.ptr(q + 0x1c)) }
}

fn argb(c: u32) -> [f64; 4] { [16, 8, 0, 24].map(|s| (c >> s & 255) as f64 / 255.) }
#[derive(Clone)] enum What { Nothing, Picture { uid: Option<u64>, uv: [f32; 8], colours: [[f64; 4]; 4], light: bool }, Shape(u64), Words { font: String, text: String, colour: [f64; 4], side: f64, scale: V2 } }
#[derive(Clone)] struct Object { name: String, parent: Option<usize>, link: u32, place: V2, anchor: Option<V2>, lean: f64, angle: f64, scale: V2, size: V2, part: Option<V2>, beside: V2, tint: [f64; 4], op: u32, fixed: Option<([f64; 4], u32)>, what: What }
struct Step { object: usize, /* the mask it is a part of, or is seen through */ writes: u32, through: u32, /* the box it is seen in */ inside: Option<usize> }

/// Keys: frame, value, shape (0 tension, 1 Hermite, 2 straight, 3 step, 4 Bezier), four numbers of the shape. Outside of them: 0 nothing, 1 stays, 2 again, 3 to and fro, 4 again and further, 5 goes straight on
pub struct Curve { keys: Vec<(f64, f64, u32, [f64; 4])>, before: u32, after: u32 }
impl Curve {
    /// How it leaves key i, or how it comes to the next one, times the frames between them
    fn slope(&self, i: usize, out: bool) -> f64 {
        let k = &self.keys; let (a, b) = (&k[i], &k[i + 1]); let own = if out { a } else { b }; let far = if out { i.checked_sub(1).map(|j| &k[j]) } else { k.get(i + 2) }; let [p, q, r, w] = own.3; let (d, dt) = (b.1 - a.1, b.0 - a.0);
        let part = far.map_or(1., |f| dt / if out { b.0 - f.0 } else { f.0 - a.0 }.abs()); let side = far.map_or(0., |f| if out { a.1 - f.1 } else { f.1 - b.1 });
        match own.2 {
            0 => { let s = if out { r } else { -r }; let (near, away) = ((1. - p) * (1. - q) * (1. - s), (1. - p) * (1. + q) * (1. + s)); if far.is_some() { part * (near * d + away * side) } else { near * d } }
            1 => (if out { q } else { p }) * part, 2 => if far.is_some() { part * (side + d) } else { d }, 4 => { let (x, y) = if out { (r, w) } else { (p, q) }; dt * y * if x.abs() > 1e-5 { 1. / x } else { 1e5 } } _ => 0.,
        }
    }
    pub fn at(&self, mut f: f64) -> f64 {
        let k = &self.keys; let (Some(a), Some(b)) = (k.first(), k.last()) else { return 0. }; if k.len() == 1 { return a.1; } let mut more = 0.; let long = b.0 - a.0;
        if f < a.0 || f > b.0 {
            let early = f < a.0; match if early { self.before } else { self.after } {
                0 => return 0., how @ 2..=4 if long > 0. => { let n = ((f - a.0) / long).floor(); f -= n * long; if how == 3 && n.rem_euclid(2.) == 1. { f = a.0 + b.0 - f; } if how == 4 { more = n * (b.1 - a.1); } }
                5 => { let j = k.len() - 2; return if early { a.1 + (f - a.0) * self.slope(0, true) / (k[1].0 - a.0) } else { b.1 + (f - b.0) * self.slope(j, false) / (b.0 - k[j].0) } } _ => return if early { a.1 } else { b.1 },
            }
        }
        let i = k.partition_point(|q| q.0 <= f).saturating_sub(1); let a = &k[i]; let Some(b) = k.get(i + 1).filter(|_| f > a.0) else { return a.1 + more }; let dt = b.0 - a.0; let mut u = (f - a.0) / dt;
        more + match b.2 {
            3 => a.1, 2 => a.1 + u * (b.1 - a.1),
            4 => {
                let (x, y) = if a.2 == 4 { (a.3[2], a.3[3]) } else { (dt / 3., a.3[1] * dt / 3.) }; let on = |p: [f64; 4], u: f64| { let v = 1. - u; p[0] * v * v * v + 3. * p[1] * v * v * u + 3. * p[2] * v * u * u + p[3] * u * u * u };
                let (xs, ys) = ([a.0, a.0 + x, b.0 + b.3[0], b.0], [a.1, a.1 + y, b.1 + b.3[1], b.1]); let (mut lo, mut hi) = (0., 1.); for _ in 0..40 { u = (lo + hi) / 2.; if on(xs, u) < f { lo = u; } else { hi = u; } } on(ys, u)
            }
            _ => { let (u2, u3) = (u * u, u * u * u); (2. * u3 - 3. * u2 + 1.) * a.1 + (3. * u2 - 2. * u3) * b.1 + (u3 - 2. * u2 + u) * self.slope(i, true) + (u3 - u2) * self.slope(i, false) }
        }
    }
}
struct Scene { first: f64, last: f64, members: Vec<usize>, tracks: Vec<(usize, u32, Curve)> }

type Glyph = [f64; 7]; // place and size in the sheet, distance from the pen, step
struct Font { gap: f64, lead: f64, tall: f64, space: f64, sheet: u64, glyphs: HashMap<u32, Glyph>, pairs: HashMap<(u16, u16), f64> }
impl Font {
    fn new(d: &[u8]) -> Font {
        let (sheets, n, pairs) = (u32_(d, 0) as usize, u32_(d, 4) as usize, u32_(d, 8) as usize); let i = |a: usize| u16_(d, a) as i16 as f64; let at = 32 + 16 * sheets;
        let glyphs = (0..n).map(|g| { let q = at + 20 * g; let w = |k: usize| u16_(d, q + 2 * k) as f64; (u16_(d, q) as u32, [w(1), w(2), w(3), w(4), i(q + 10), i(q + 12), i(q + 14)]) }).collect(); let at = at + 20 * n;
        Font { gap: i(16), lead: i(18), tall: i(20), space: i(22), sheet: u64_(d, 32), glyphs, pairs: (0..pairs).map(|p| { let q = at + 6 * p; ((u16_(d, q), u16_(d, q + 2)), i(q + 4)) }).collect() }
    }
    /// Letters with their places, and how long the line is
    fn line(&self, t: &str) -> (Vec<(Glyph, V2)>, f64) {
        let (mut pen, mut last, mut out) = (0., 0u16, vec![]);
        for c in t.encode_utf16() { if let Some(n) = (c as u32).checked_sub(crate::media::ICONS).filter(|n| *n < crate::media::SIGNS) { let s = self.tall; out.push(([-1. - n as f64, 0., s, s, 0., 0., s], [pen, 0.])); pen += s + self.gap; } else if c == 32 || c == 160 { pen += self.space; } else if let Some(g) = self.glyphs.get(&(c as u32)).or_else(|| self.glyphs.get(&95)) { pen += self.pairs.get(&(last, c)).unwrap_or(&0.); out.push((*g, [pen + g[4], g[5]])); pen += g[6] + self.gap; } last = c; }
        let long = if out.is_empty() { pen } else { (pen - self.gap).max(0.) }; (out, long)
    }
    fn lay(&self, t: &str, scale: V2, wide: Option<f64>) -> (Vec<(Vec<(Glyph, V2)>, f64)>, V2) {
        let mut rows = vec![]; let t = t.replace("\r\n", "\n").replace('\r', "\n"); /* some of the game's texts end a line with \r alone */ for part in t.lines() { let mut now = String::new(); for word in part.split(' ') { let new = if now.is_empty() { word.to_string() } else { format!("{now} {word}") }; if wide.is_some_and(|w| !now.is_empty() && self.line(&new).1 * scale[0] > w) { rows.push(self.line(&now)); now = word.into(); } else { now = new; } } rows.push(self.line(&now)); }
        let n = rows.len() as f64; let long = rows.iter().map(|r| r.1).fold(0., f64::max); (rows, [long * scale[0], (n * self.tall + (n - 1.).max(0.) * self.lead) * scale[1]])
    }
}

/// One page of a package with everything its objects need
pub struct Page { objects: Vec<Object>, names: HashMap<String, usize>, order: Vec<Step>, scenes: HashMap<String, Scene>, meshes: Arc<HashMap<u64, Vec<[f32; 6]>>>, fonts: Arc<HashMap<String, Font>>, pictures: Arc<HashMap<u64, Dds>>, /* the number of the game's text on an object */ ids: HashMap<usize, u32>, /* texts that the program gives to objects itself */ texts: HashMap<u32, String>, /* shapes by the name of their resource */ shapes: Arc<HashMap<String, u64>>, beside: [String; 2] }
// A menu can stack several pages from a single block. Read the models, fonts and textures only once.
pub struct Book { block: Block, said: HashMap<u32, String>, meshes: Arc<HashMap<u64, Vec<[f32; 6]>>>, fonts: Arc<HashMap<String, Font>>, pictures: Arc<HashMap<u64, Dds>> }
impl Page {
    pub fn read(game: &Path, package: &str, block: &str, page: &str) -> Res<Page> {
        guarded(&format!("the interface, {page}"), || Book::open(game, package, block)?.page(page))
    }
}
/// Where a package lies. TakeARide is the garage
fn file(game: &Path, package: &str) -> std::path::PathBuf { if package == "TakeARide" { game.join("Install/menusmaster.sp") } else { game.join(format!("media/GUI_{package}.fchunk")) } }
pub const PACKAGES: [&str; 7] = ["SinglePlayer", "FrontEnd", "Permanent", "SplitScreen", "Online", "FilmDirector", "TakeARide"];
/// What is in a page, for whoever makes a mod. objects: name, what it is, its words; scenes: name, first and last frame
pub struct Inside { /* pages that the game shows together with it, below and above */ pub behind: String, pub before: String, pub objects: Vec<(String, &'static str, String)>, pub scenes: Vec<(String, f64, f64)>, pub shapes: Vec<String> }
impl Page {
    pub fn inside(&self) -> Inside {
        let objects = self.objects.iter().map(|o| { let (kind, words) = match &o.what { What::Nothing => ("group", String::new()), What::Picture { .. } => ("picture", String::new()), What::Shape(_) => ("shape", String::new()), What::Words { text, .. } => ("text", text.clone()) }; (o.name.clone(), kind, words) }).collect();
        let mut scenes: Vec<_> = self.scenes.iter().map(|(n, s)| (n.clone(), s.first, s.last)).collect(); scenes.sort_by(|a, b| a.0.cmp(&b.0)); let mut shapes: Vec<String> = self.shapes.keys().cloned().collect(); shapes.sort(); let [behind, before] = self.beside.clone(); Inside { behind, before, objects, scenes, shapes }
    }
}
impl Book {
    /// The names of the blocks of a package
    pub fn blocks(game: &Path, package: &str) -> Res<Vec<String>> { let s = Pack::open(&file(game, package))?; let mut l = vec![]; for e in crate::pack::root(&s)? { let p = s.part(&e)?; e.walk(&p, "SDFD", &mut |q| { l.push(q.name(&p)?); Ok(()) })?; } Ok(l) }
    pub fn pages(&self) -> Vec<String> { let s = &self.block; let Some(list) = s.ptr(s.root + 0x1b4) else { return vec![] }; (0..s.u(s.root + 0x1b0) as usize).filter_map(|i| s.ptr(list + 4 * i)).map(|p| s.text(s.ptr(p))).collect() }
    /// One of the game's texts in the player's language
    pub fn text(&self, id: u32) -> Option<&String> { self.said.get(&id) }
    pub fn open(game: &Path, package: &str, block: &str) -> Res<Book> {
        let path = file(game, package);
        let s = Pack::open(&path)?; let said = media::strings(game, crate::lang::now())?; let mut sdf = None; let mut pictures = HashMap::new(); let (mut subs, mut vertices, mut indices, mut models) = (HashMap::new(), HashMap::new(), HashMap::new(), vec![]);
        for e in crate::pack::root(&s)? {
            let p = s.part(&e)?; e.walk(&p, "SDFD", &mut |q| { if q.name(&p)? == block { sdf = Some(Block::new(&q.read(&p)?)?); } Ok(()) })?;
            e.walk(&p, "TEXC", &mut |t| { if let (Some(u), Some(d)) = (t.kid(&p, "UIDC")?, t.kid(&p, "DXTC")?) { pictures.insert(u64_(&u.read(&p)?, 0), Dds { bytes: d.read(&p)?.into_owned() }); } Ok(()) })?;
            e.walk(&p, "SBBH", &mut |t| { let d = t.read(&p)?; subs.insert(u64_(&d, 0), (u64_(&d, 16), u32_(&d, 32) as usize, u64_(&d, 48), u32_(&d, 56) as usize, u32_(&d, 60) as usize)); Ok(()) })?;
            for (tag, head, body, out) in [("VXCK", "VXHD", "VXDT", &mut vertices), ("IXCK", "IXHD", "IXDT", &mut indices)] { e.walk(&p, tag, &mut |c| { let h = c.down(&p, &[head])?.read(&p)?; out.insert(u64_(&h, 0), (u32_(&h, 12), c.down(&p, &[body])?.read(&p)?.into_owned())); Ok(()) })?; }
            e.walk(&p, "MODL", &mut |m| { models.push(m.read(&p)?.into_owned()); Ok(()) })?;
        }
        let mut meshes = HashMap::new();
        for d in &models { for i in 0..u32_(d, 0) as usize {
            let at = 80 + 96 * i; let link = u32_(d, u32_(d, at + 12) as usize + 8) as usize; let Some(&(v, base, ix, first, n)) = subs.get(&u64_(d, link)) else { continue }; let (Some((24, v)), Some((_, ix))) = (vertices.get(&v), indices.get(&ix)) else { continue };
            meshes.insert(u64_(d, at), (first..first + n).map(|j| { let a = (base + u16_(ix, 2 * j) as usize) * 24; std::array::from_fn(|k| f32_(v, a + 4 * k)) }).collect());
        } }
        let f = Pack::open(&game.join("media/Fonts.fchunk"))?; let mut fonts = HashMap::new();
        for e in crate::pack::root(&f)?.iter().filter(|e| e.is("PCKG")) { let t = e.down(&f, &["MDXN", "DRSP", "TEXC"])?; pictures.insert(u64_(&t.down(&f, &["UIDC"])?.read(&f)?, 0), Dds { bytes: t.down(&f, &["DXTC"])?.read(&f)?.into_owned() }); let k = e.down(&f, &["NONR", "FNTD"])?; let d = k.read(&f)?; fonts.insert(format!("{:08x}", u32_(&d, 12)), Font::new(&d)); }
        Ok(Book { block: sdf.ok_or_else(|| format!("no block {block}"))?, said, meshes: Arc::new(meshes), fonts: Arc::new(fonts), pictures: Arc::new(pictures) })
    }
    fn address(&self, page: &str) -> Res<usize> {
        let s = &self.block;
        let list = s.need(s.root + 0x1b4)?; (0..s.u(s.root + 0x1b0) as usize).filter_map(|i| s.ptr(list + 4 * i)).find(|p| s.text(s.ptr(*p)) == page).ok_or_else(|| format!("no page {page}"))
    }
    pub fn page(&self, page: &str) -> Res<Page> {
        let s = &self.block;
        let said = &self.said;
        let at = self.address(page)?;
        let mut ids = HashMap::new();
        // objects
        let places: Vec<usize> = (0..s.b.len() / 4).map(|i| i * 4).filter(|a| s.marks[a / 4] > 1 && s.kind(*a).starts_with("CObject") && !s.kind(*a).contains("::") && a + 0x118 < s.b.len() && s.ptr(a + 0x10) == Some(at)).collect(); let number: HashMap<usize, usize> = places.iter().enumerate().map(|(i, a)| (*a, i)).collect();
        let objects: Vec<Object> = places.iter().map(|&a| {
            let kind = s.kind(a); let words = kind == "CObjectText"; let solid = words || kind == "CObjectSprite" || kind == "CObjectMesh2D"; let res = if solid { s.resource(a + 0xbc) } else { None }; let place = s.two(a + 0x7c, "CMatrix2D", 0x1c);
            let what = match (kind, res) {
                ("CObjectSprite", Some(r)) => What::Picture { uid: s.resource(r + 0x2c).and_then(|i| s.ptr(i + 0x10)).map(|q| u64_(&s.b, q)), uv: std::array::from_fn(|i| s.f(r + 0x30 + 4 * i) as f32), colours: std::array::from_fn(|i| argb(s.u(r + 0x50 + 4 * i))), light: s.u(a + 0x6c) == 0 },
                ("CObjectMesh2D", Some(r)) => s.ptr(r + 0x10).map_or(What::Nothing, |q| What::Shape(u64_(&s.b, q + 8))),
                ("CObjectText", Some(r)) => { let t = s.ptr(r + 0x34).map_or(String::new(), |q| if s.u(r + 0x2c) == 1 { char::decode_utf16(s.b[q..].chunks_exact(2).map(|c| u16_(c, 0)).take_while(|c| *c != 0)).map(|c| c.unwrap_or('?')).collect() } else { text(&s.b[q..]) }); let id = t.strip_prefix("ID:").and_then(|n| n.trim().parse::<u32>().ok()); if let Some(id) = id { ids.insert(number[&a], id); } let t = id.and_then(|n| said.get(&n)).cloned().unwrap_or(t);
                    What::Words { font: format!("{:08x}", font_number(&s.text(s.ptr(a + 0xc0).and_then(|n| s.ptr(n + 4))))), text: t, colour: argb(s.u(a + 0xc4)), side: match s.u(a + 0xc8) { 1 => 0.5, 2 => 1., _ => 0. }, scale: s.two(a + 0xd4, "CSizeBase2D<1>", 4).unwrap_or([1.; 2]) } }
                _ => What::Nothing,
            };
            Object { name: s.text(s.ptr(a + 4)), parent: s.ptr(a + 0x3c).and_then(|p| number.get(&p).copied()), link: s.u(a + 0x40), place: place.unwrap_or_default(), anchor: s.two(a + 0x80, "CMatrix2D", 0x1c).filter(|_| place.is_some() && s.b[a + 0x77] != 0), angle: if place.is_some() { s.f(a + 0x98) } else { 0. }, lean: if place.is_some() { s.f(a + 0x9c) } else { 0. }, scale: s.two(a + 0x94, "CSizeBase2D<1>", 4).filter(|_| place.is_some()).unwrap_or([1.; 2]),
                size: if solid { s.two(a + if words { 0xd0 } else { 0xc0 }, "CSizeBase2D<0>", 4).unwrap_or_default() } else { [0.; 2] }, part: if (solid || boxed(s, a)) && s.u(a + 0xac) != 0 { s.two(a + 0xb0, "CSizeBase2D<0>", 4) } else { None }, beside: [s.f(a + 0x44), s.f(a + 0x48)], tint: argb(s.u(a + 0x54)), op: s.u(a + 0x58), fixed: Some(s.u(a + 0x60)).filter(|o| *o != 0).map(|o| (argb(s.u(a + 0x5c)), o)), what }
        }).collect();
        // what is drawn after what
        let mut order = vec![]; let top = s.need(at + 0xac)?;
        fn add(s: &Block, number: &HashMap<usize, usize>, a: usize, writes: u32, inside: Option<usize>, deep: u32, order: &mut Vec<Step>) -> Res<()> {
            let Some(&object) = number.get(&a) else { return Ok(()) }; if s.kind(a) != "CObjectZone3D" { let m = s.u(a + 0x20) >> 24; order.push(Step { object, writes, through: if writes > 0 || m == 0 { 0 } else { 1 << m.ilog2() }, inside }); return Ok(()); }
            if s.ptr(a + 0xe8).is_some() || deep > 8 { return Ok(()); } /* a camera of its own: 3D, not drawn yet */ let mode = s.u(a + 0x118); let writes = if (3..=10).contains(&mode) { 1 << (mode - 3) } else { 0 }; let inside = if boxed(s, a) { Some(object) } else { inside };
            for slot in if s.u(a + 0x14) & 0x400 != 0 { [0xe0, 0xe4] } else { [0xd8, 0xdc] } { let l = s.need(s.need(a + slot)? + 8)?; for n in s.chain(s.ptr(l + 4), 4) { add(s, number, s.need(n + 8)?, writes, inside, deep + 1, order)?; } } Ok(())
        }
        for g in s.chain(s.ptr(top + 4), 12) { if s.text(s.ptr(g)) == "D" { for sub in s.chain(s.ptr(g + 8), 24) { for n in s.chain(s.ptr(sub + 4), 4) { add(s, &number, s.need(n + 8)?, 0, None, 0, &mut order)?; } } } }
        // what the program can put on an object in place of its own shape (SetObjectResource), by name
        let shapes = Arc::new((0..s.b.len() / 4).map(|i| i * 4).filter(|a| s.marks[a / 4] > 1 && s.kind(*a) == "IResNode" && a + 0x20 < s.b.len()).filter_map(|a| { let r = s.ptr(a + 0x1c).filter(|r| s.kind(*r) == "CResMesh2D")?; Some((s.text(Some(s.ptr(a + 4)?)), u64_(&s.b, s.ptr(r + 0x10)? + 8))) }).collect());
        // animations
        let mut scenes = HashMap::new();
        for a in s.ptr(at + 0xc4).map_or(vec![], |q| s.chain(s.ptr(q + 12), 0x28)) {
            let mut scene = Scene { first: s.f(a + 0x4c), last: s.f(a + 0x50), members: vec![], tracks: vec![] };
            for m in s.chain(s.ptr(a + 0x40), 12) {
                let Some(&o) = s.ptr(m + 4).and_then(|o| number.get(&o)) else { continue }; scene.members.push(o);
                for t in s.chain(s.ptr(m + 8), 20) {
                    let form = s.u(t + 16); let key = |f: f64, v: f64, shape: u32, n: [f64; 4]| (f, v, shape, n);
                    let curve = match (s.ptr(t + 4), s.ptr(t + 8)) {
                        (None, Some(v)) if form == 5 || form == 6 => Curve { keys: vec![key(0., if form == 6 { s.f(v) } else { s.u(v) as f64 }, 3, [0.; 4])], before: 1, after: 1 },
                        (Some(m), _) if matches!(s.kind(m), "CChannelAnimatorSingleValue" | "CChannelAnimatorInt") => { let whole = s.kind(m) == "CChannelAnimatorInt"; let e = s.need(s.need(m + 0x14)? + 12)?; Curve { keys: s.chain(s.ptr(e + 4), 4).iter().map(|&q| key(s.f(q + 12), if whole { s.u(q + 24) as f64 } else { s.f(q + 24) }, s.u(q + 20), if whole { [0.; 4] } else { std::array::from_fn(|i| s.f(q + 28 + 4 * i)) })).collect(), before: s.u(e + 16), after: s.u(e + 20) } }
                        // Named keys need a resource lookup. Pause checks its constant names against the bindings below.
                        _ => continue,
                    }; scene.tracks.push((o, s.u(t + 12), curve));
                }
            }
            scenes.entry(s.text(s.ptr(a))).or_insert(scene);
        }
        let names = objects.iter().enumerate().rev().map(|(i, o)| (o.name.clone(), i)).collect(); let texts = Prize::texts().chain(crate::progress::CHASED).chain([244010, 246466, 243856, 246689, 246472, 246471, 246690]).chain(crate::hud::dare::TEXTS).chain(crate::hud::preview::TEXTS).filter_map(|t| Some((t, said.get(&t)?.clone()))).collect(); Ok(Page { objects, names, order, scenes, meshes: self.meshes.clone(), fonts: self.fonts.clone(), pictures: self.pictures.clone(), ids, texts, shapes, beside: [0x40, 0x48].map(|k| s.text(s.ptr(at + k))) })
    }
}
/// A box that cuts off what goes over its edges: a zone with a size of its own, less than the screen
fn boxed(s: &Block, a: usize) -> bool { s.kind(a) == "CObjectZone3D" && s.u(a + 0x118) == 1 && s.ptr(a + 0xe8).is_none() && s.u(a + 0xac) != 0 && s.two(a + 0xb0, "CSizeBase2D<0>", 4).is_some_and(|p| p[0] < 1. && p[1] < 1.) }
/// The number of a font is made of its name: CRC-32 that begins with 0
fn font_number(name: &str) -> u32 { !name.bytes().fold(0u32, |c, b| (0..8).fold(c ^ b as u32, |c, _| c >> 1 ^ if c & 1 != 0 { 0xedb88320 } else { 0 })) }

/// The picture of the pads' buttons (assets/pads.png) among the game's own
const SIGNS: u64 = u64::MAX;
struct On { name: String, frame: f64, goes: bool, again: bool, shift: V2 }
#[derive(Clone)] struct Spot { turn: M2, scale: V2, at: V2, /* for drawing */ dturn: M2, corner: V2, size: V2 }
#[repr(C)] #[derive(Clone, Copy)] struct Push { at: u64, masks: u64, screen: [f32; 2], k: f32, tex: u32, count: u32, light: u32 }
/// How many corners of which picture; the masks it is seen through
#[derive(PartialEq, Clone, Default)] struct Draw { from: usize, n: usize, uid: Option<u64>, light: bool, masks: Vec<usize> }
#[derive(Default)] pub struct Sheet { corners: Vec<[f32; 8]>, draws: Vec<Draw>, /* 10 numbers and its picture */ masks: Vec<([f32; 10], Option<u64>)>, /* the corners around the objects of Stage::watch: left, top, right, bottom */ seen: HashMap<usize, [f32; 4]> }
impl Sheet {
    /// All of it moved and made larger, and its colours multiplied
    pub fn place(&mut self, at: V2, size: f64, colour: [f32; 4]) {
        let (x, y, k) = (at[0] as f32, at[1] as f32, size as f32); for c in &mut self.corners { c[0] = c[0] * k + x; c[1] = c[1] * k + y; for i in 0..4 { c[4 + i] *= colour[i]; } }
        // a mask leads from the screen to its picture, so the other way round
        for (m, _) in &mut self.masks { for r in [0, 3] { m[r] /= k; m[r + 1] /= k; m[r + 2] -= m[r] * x + m[r + 1] * y; } } for b in self.seen.values_mut() { *b = [b[0] * k + x, b[1] * k + y, b[2] * k + x, b[3] * k + y]; }
    }
    pub fn empty(&self) -> bool { self.draws.is_empty() }
}

#[cfg(test)] impl Sheet { /* every number can be drawn */ pub fn fine(&self) -> bool { self.corners.iter().flatten().all(|x| x.is_finite() && x.abs() < 1e6) && self.masks.iter().all(|m| m.0.iter().all(|x| x.is_finite())) } /* what a box cuts off: its corners in parts of the box */ pub fn boxed(&self) -> Vec<V2> { self.draws.iter().filter_map(|d| { let (m, _) = &self.masks[*d.masks.iter().find(|m| self.masks[**m].1.is_none())?]; Some(self.corners[d.from..d.from + d.n].iter().map(move |c| [(m[0] * c[0] + m[2]) as f64, (m[4] * c[1] + m[5]) as f64])) }).flatten().collect() } }
/// Plays the scenes of a page. A scene that came to its end stays as it is until it is stopped
/// A shape with its size
#[derive(Clone)] pub struct Form(u64, V2, Vec<[f32; 6]>);
pub struct Stage { page: Page, on: Vec<On>, said: HashMap<usize, String>, hidden: HashSet<usize>, /* hidden themselves, but not what hangs on them */ bare: HashSet<usize>, channels: HashMap<(usize, u32), f64>, pipe: Option<Pipe>, tex: HashMap<u64, Image>, watch: HashSet<usize> }
impl Stage {
    pub fn knows(&self, object: &str) -> bool { self.page.names.contains_key(object) }
    /// From now on every sheet says where this object is, with all that hangs on it
    pub fn watch(&mut self, object: &str) { if let Some(&o) = self.page.names.get(object) { self.watch.insert(o); } }
    /// x, y, width and height of a watched object. None: it is not seen
    pub fn place_of(&self, s: &Sheet, object: &str) -> Option<[f64; 4]> { let b = s.seen.get(self.page.names.get(object)?)?.map(f64::from); Some([b[0], b[1], b[2] - b[0], b[3] - b[1]]) }
    pub fn new(page: Page) -> Stage { Stage { page, on: vec![], said: HashMap::new(), hidden: HashSet::new(), bare: HashSet::new(), channels: HashMap::new(), pipe: None, tex: HashMap::new(), watch: HashSet::new() } }
    pub fn has(&self, scene: &str) -> bool { self.page.scenes.contains_key(scene) }
    pub fn plays(&self, scene: &str) -> bool { self.on.iter().any(|o| o.name == scene) }
    fn put(&mut self, scene: &str, frame: f64, goes: bool, again: bool) { let shift = self.on.iter().find(|o| o.name == scene).map_or([0.; 2], |o| o.shift); self.stop(scene); if self.has(scene) { self.on.push(On { name: scene.into(), frame, goes, again, shift }); } }
    /// From the beginning
    pub fn play(&mut self, scene: &str) { let f = self.page.scenes.get(scene).map_or(0., |s| s.first); self.put(scene, f, true, false); }
    pub fn repeat(&mut self, scene: &str) { let f = self.page.scenes.get(scene).map_or(0., |s| s.first); self.put(scene, f, true, true); }
    /// Stands at a frame: a bar
    pub fn set(&mut self, scene: &str, frame: f64) { if let Some(o) = self.on.iter_mut().find(|o| o.name == scene) { o.frame = frame; } else { self.put(scene, frame, false, false); } }
    /// The value a playing scene gives to a channel of an object
    pub fn value(&self, scene: &str, object: &str, channel: u32) -> Option<f64> { let o = self.on.iter().find(|o| o.name == scene)?; let i = self.page.names.get(object)?; self.page.scenes[scene].tracks.iter().find(|t| t.0 == *i && t.1 == channel).map(|t| t.2.at(o.frame)) }
    /// A text as this object breaks it, so many lines at a time
    pub fn parts(&self, object: &str, text: &str, lines: usize) -> Vec<String> {
        let whole = || vec![text.to_string()]; let Some(o) = self.page.names.get(object).map(|i| &self.page.objects[*i]) else { return whole() }; let (What::Words { font, scale, .. }, Some(p)) = (&o.what, o.part) else { return whole() }; let Some(f) = self.page.fonts.get(font) else { return whole() };
        let mut rows: Vec<String> = vec![]; for w in text.split([' ', '\n']).filter(|w| !w.is_empty()) { match rows.last_mut() { Some(l) if f.line(&format!("{l} {w}")).1 * scale[0] <= p[0] * WIDE => { l.push(' '); l.push_str(w); } _ => rows.push(w.into()) } } if rows.is_empty() { return whole(); } rows.chunks(lines).map(|c| c.join("\n")).collect()
    }
    /// A copy of an object of another page of the same block, by itself and seen whenever "Main" is. The last one is drawn on top
    fn borrow(&mut self, from: &Page, object: &str, name: &str) -> Res<()> {
        let mut o = from.names.get(object).map(|i| from.objects[*i].clone()).ok_or_else(|| format!("no {object}"))?; o.name = name.into(); o.parent = None; let i = self.page.objects.len(); self.page.objects.push(o); self.page.names.insert(name.into(), i); self.page.order.push(Step { object: i, writes: 0, through: 0, inside: None });
        self.page.scenes.get_mut("Main").ok_or("no Main")?.members.push(i); Ok(())
    }
    /// The shape of an object, for an object of another package
    pub fn form(&self, object: &str) -> Option<Form> { let o = &self.page.objects[*self.page.names.get(object)?]; let What::Shape(m) = o.what else { return None }; Some(Form(m, o.size, self.page.meshes.get(&m)?.clone())) }
    pub fn reform(&mut self, object: &str, f: &Form) { if let Some(&o) = self.page.names.get(object) { Arc::make_mut(&mut self.page.meshes).entry(f.0).or_insert_with(|| f.2.clone()); let o = &mut self.page.objects[o]; /* its left edge stays */ o.place[0] += (f.1[0] - o.size[0]) / 2. / 1280.; (o.what, o.size) = (What::Shape(f.0), f.1); } }
    /// Another shape of the page on an object, by the name of its resource. false: there is none
    pub fn wear(&mut self, object: &str, shape: &str) -> bool { let (Some(&o), Some(&s)) = (self.page.names.get(object), self.page.shapes.get(shape)) else { return false }; self.page.objects[o].what = What::Shape(s); true }
    /// A value the program gives to a channel of an object, over what its scenes say: 0, 1 the place in parts of the screen, 59 to 61 the colour
    pub fn give(&mut self, object: &str, channel: u32, value: f64) { if let Some(&o) = self.page.names.get(object) { self.channels.insert((o, channel), value); } }
    /// How large the text of an object is, its box, both in units of the 1280x720 screen, and how far the text leans upwards
    pub fn boxed(&self, text: &str, within: &str) -> Option<(V2, V2, f64)> { let n = &self.page.names; let t = *n.get(text)?; let p = self.page.objects[*n.get(within)?].part?; Some((self.words(t, &|i, c, other| self.channels.get(&(i, c)).copied().unwrap_or(other))?.2, [p[0] * WIDE, p[1] * TALL], self.page.objects[t].angle)) }
    /// How wide the text of an object is now
    fn wide(&self, i: usize) -> f64 { self.words(i, &|i, c, other| self.channels.get(&(i, c)).copied().unwrap_or(other)).map_or(0., |w| w.2[0]) }
    pub fn stop(&mut self, scene: &str) { self.on.retain(|o| o.name != scene); }
    /// Moves what a scene shows, in units of the 1280x720 screen: the corners of a wider window
    pub fn shift_all(&mut self, by: V2) { for o in &mut self.on { o.shift = by; } }
    pub fn shift(&mut self, scene: &str, by: V2) { if let Some(o) = self.on.iter_mut().find(|o| o.name == scene) { o.shift = by; } }
    /// The game's own texts in another language
    pub fn speak(&mut self, all: &HashMap<u32, String>) { for (id, t) in &mut self.page.texts { if let Some(n) = all.get(id) { *t = n.clone(); } } for (o, id) in &self.page.ids { if let (What::Words { text, .. }, Some(t)) = (&mut self.page.objects[*o].what, all.get(id)) { *text = t.clone(); } } }
    pub fn say(&mut self, object: &str, text: &str) { if let Some(&o) = self.page.names.get(object) { if self.said.get(&o).is_none_or(|t| t != text) { self.said.insert(o, text.into()); } } }
    /// One of the game's texts by its number, as its program does it ("ID:...")
    pub fn text(&self, id: u32) -> Option<String> { self.page.texts.get(&id).cloned() }
    pub fn say_text(&mut self, object: &str, id: u32) { if let Some(t) = self.page.texts.get(&id).cloned() { self.say(object, &t); } }
    /// An object and all that hangs on it
    pub fn hide(&mut self, object: &str, hidden: bool) { if let Some(&o) = self.page.names.get(object) { if hidden { self.hidden.insert(o); } else { self.hidden.remove(&o); } } }
    /// SetObjectVisible without its third number: what hangs on the object stays
    pub fn hide_alone(&mut self, object: &str, hidden: bool) { if let Some(&o) = self.page.names.get(object) { if hidden { self.bare.insert(o); } else { self.bare.remove(&o); } } }
    /// All objects whose names begin so: the same thing for another length of a bar
    pub fn hide_all(&mut self, begin: &str) { for (i, o) in self.page.objects.iter().enumerate() { if o.name.starts_with(begin) { self.hidden.insert(i); } } }
    /// Another place for an object, where the files alone do not give the game's picture
    pub fn lay(&mut self, object: &str, place: V2) { if let Some(&o) = self.page.names.get(object) { self.page.objects[o].place = place; } }
    /// Moves an object in every scene, also where its place is on a curve; in parts of the page
    pub fn nudge(&mut self, object: &str, by: V2) {
        let Some(&o) = self.page.names.get(object) else { return }; for k in 0..2 { self.page.objects[o].place[k] += by[k]; }
        for s in self.page.scenes.values_mut() { for (i, c, k) in &mut s.tracks { if *i == o && *c < 2 { for q in &mut k.keys { q.1 += by[*c as usize]; } } } }
    }
    /// Place, size and turn of an object that the program moves and no scene does
    pub fn pose(&mut self, object: &str, place: V2, scale: f64, angle: f64) { if let Some(&o) = self.page.names.get(object) { let o = &mut self.page.objects[o]; (o.place, o.scale, o.angle) = (place, [scale; 2], angle); } }
    /// How bright an object is, 1: as in the file. Only for what no scene colours
    pub fn dim(&mut self, object: &str, much: f64) { if let Some(&o) = self.page.names.get(object) { let o = &mut self.page.objects[o]; for t in &mut o.tint[..3] { *t = much; } if let Some((t, _)) = &mut o.fixed { for t in &mut t[..3] { *t = much; } } } }
    pub fn step(&mut self, dt: f64) { for o in self.on.iter_mut().filter(|o| o.goes) { let s = &self.page.scenes[&o.name]; o.frame += dt * 60.; if o.frame > s.last { o.frame = if o.again && s.last > s.first { s.first + (o.frame - s.first) % (s.last - s.first) } else { s.last }; } } }

    /// Everything that is seen now, in the order it is drawn
    pub fn sheet(&self) -> Sheet {
        let p = &self.page; let mut values = HashMap::new(); let mut shown: HashMap<usize, V2> = HashMap::new();
        for o in &self.on { let s = &p.scenes[&o.name]; for m in &s.members { shown.insert(*m, o.shift); } for (i, c, k) in &s.tracks { values.insert((*i, *c), k.at(o.frame)); } }
        // Menu actions run after scene evaluation. A placement or selection colour can replace even a fixed key.
        values.extend(self.channels.iter().map(|(&k, &v)| (k, v)));
        let of = |o: usize, c: u32, other: f64| values.get(&(o, c)).copied().unwrap_or(other); let mut spots: Vec<Option<Spot>> = vec![None; p.objects.len()]; let mut out = Sheet::default(); let mut masks: HashMap<u32, Vec<usize>> = HashMap::new();
        for s in &p.order {
            let i = s.object; let Some(&shift) = shown.get(&i) else { continue }; let o = &p.objects[i]; if of(i, 62, 1.) == 0. || self.bare.contains(&i) || std::iter::successors(Some(i), |i| p.objects[*i].parent).take(99).any(|i| self.hidden.contains(&i)) { continue; }
            // what stands in a box is counted from the box's corner
            let boxed = s.inside.map(|b| { let z = self.spot(b, &of, &mut spots, 0); ([z.corner[0] + shift[0], z.corner[1] + shift[1]], [z.size[0] * z.scale[0], z.size[1] * z.scale[1]]) }); let shift = boxed.map_or(shift, |b| b.0);
            let spot = self.spot(i, &of, &mut spots, 0); let put = |v: V2| { let q = by([v[0] * spot.scale[0], v[1] * spot.scale[1]], spot.dturn); [q[0] + spot.corner[0] + shift[0], q[1] + spot.corner[1] + shift[1]] };
            let mut tint = o.tint; for (k, c) in [59, 60, 61, 58].into_iter().enumerate() { tint[k] = of(i, c, tint[k]).clamp(0., 1.); } let (tint, op) = o.fixed.unwrap_or((tint, of(i, 57, o.op as f64) as u32));
            let mixed = |c: [f64; 4]| -> [f64; 4] { std::array::from_fn(|k| { let (a, b) = (c[k], tint[k]); match op { 0 => a, 1 => a + b, 2 => a - b, 3 => a * b, 4 => (a + b) / 2., _ => b }.clamp(0., 1.) }) };
            let corner = |v: V2, uv: [f32; 2], c: [f64; 4]| { let q = put(v); [q[0] as f32, q[1] as f32, uv[0], uv[1], c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32] }; let [w, h] = spot.size; let through = if s.through > 0 { masks.get(&s.through).cloned() } else { Some(vec![]) };
            // the box is a mask without a picture; nothing in the files is in both at once
            let through = match boxed.filter(|_| s.through == 0) { None => through, Some((at, size)) => { if size[0] <= 0. || size[1] <= 0. { continue; } out.masks.push(([1. / size[0], 0., -at[0] / size[0], 0., 1. / size[1], -at[1] / size[1], 0., 0., 1., 1.].map(|x| x as f32), None)); Some(vec![out.masks.len() - 1]) } }; let from = out.corners.len(); const QUAD: [usize; 6] = [0, 1, 2, 1, 3, 2]; let (mut signs, mut dark) = (vec![], vec![]);
            let (uid, light) = match &o.what {
                What::Picture { uid, uv, .. } if s.writes > 0 => {
                    // from the screen to the mask: the other way round than `put`
                    let (a, b, c) = (put([0.; 2]), put([w, 0.]), put([0., h])); let (x, y) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]); let det = x[0] * y[1] - x[1] * y[0]; if det.abs() < 1e-9 { continue; }
                    let (m, n) = ([y[1] / det, -y[0] / det], [-x[1] / det, x[0] / det]); let q = [m[0], m[1], -(m[0] * a[0] + m[1] * a[1]), n[0], n[1], -(n[0] * a[0] + n[1] * a[1])]; masks.entry(s.writes).or_default().push(out.masks.len());
                    out.masks.push((std::array::from_fn(|i| if i < 6 { q[i] as f32 } else { [uv[0], uv[1], uv[6], uv[7]][i - 6] }), *uid)); continue;
                }
                What::Picture { uid, uv, colours, light } => { for q in QUAD { out.corners.push(corner([if q & 1 > 0 { w } else { 0. }, if q > 1 { h } else { 0. }], [uv[2 * q], uv[2 * q + 1]], mixed(colours[q]))); } (*uid, *light) }
                What::Shape(m) => { let Some(v) = p.meshes.get(m) else { continue }; let lim = |k: usize| v.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q[k]), a.1.max(q[k]))); let (x, y) = (lim(0), lim(1)); if x.1 <= x.0 || y.1 <= y.0 { continue; }
                    for q in v { out.corners.push(corner([((q[0] - x.0) / (x.1 - x.0)) as f64 * w, ((y.1 - q[1]) / (y.1 - y.0)) as f64 * h], [0.; 2], mixed([q[2], q[3], q[4], q[5]].map(f64::from)))); } (None, false) }
                What::Words { font, colour, side, .. } => {
                    let Some(f) = p.fonts.get(font) else { continue }; let Some(d) = p.pictures.get(&f.sheet) else { continue }; let (rows, scale) = self.rows(i, &of).unwrap(); let c = mixed(*colour);
                    for (n, (letters, long)) in rows.iter().enumerate() { for (g, at) in letters { let own = g[0] < 0.; let (sheet, g) = if own { let n = -1. - g[0]; ([576., 384.], [(n % 9.) * 64., (n / 9.).floor() * 64., 64., 64., g[2] / 64., g[3] / 64.]) } else { ([d.w() as f64, d.h() as f64], [g[0], g[1], g[2], g[3], 1., 1.]) }; let a = [at[0] * scale[0] + (w - long * scale[0]) * side, (n as f64 * (f.tall + f.lead) + at[1]) * scale[1]];
                        for q in QUAD { let (x, y) = ((q & 1) as f64, (q >> 1) as f64); let q = corner([a[0] + x * g[2] * g[4] * scale[0], a[1] + y * g[3] * g[5] * scale[1]], [((g[0] + x * g[2]) / sheet[0]) as f32, ((g[1] + y * g[3]) / sheet[1]) as f32], if own { [1., 1., 1., c[3]] } else { c }); if own { let mut s = q; s[0] += (x as f32 - 0.5) * 3.; s[1] += (y as f32 - 0.5) * 3.; (s[4], s[5], s[6], s[7]) = (0., 0., 0., 0.6 * q[7]); dark.push(s); signs.push(q); } else { out.corners.push(q); } } } }
                    (Some(f.sheet), false)
                }
                What::Nothing => continue,
            };
            let Some(through) = through else { out.corners.truncate(from); continue }; if signs.is_empty() && out.corners[from..].iter().all(|c| c[7] == 0.) { out.corners.truncate(from); continue; } let n = out.corners.len() - from;
            if !self.watch.is_empty() { for a in std::iter::successors(Some(i), |i| p.objects[*i].parent).take(99).filter(|a| self.watch.contains(a)) { let b = out.seen.entry(a).or_insert([f32::MAX, f32::MAX, f32::MIN, f32::MIN]); for c in out.corners[from..].iter().chain(&signs) { *b = [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[0]), b[3].max(c[1])]; } } }
            if let Some(d) = out.draws.last_mut().filter(|d| (d.uid, d.light) == (uid, light) && d.masks == through) { d.n += n; } else if n > 0 { out.draws.push(Draw { from, n, uid, light, masks: through.clone() }); }
            if !signs.is_empty() { let from = out.corners.len(); let n = signs.len() * 2; out.corners.append(&mut dark); out.corners.append(&mut signs); out.draws.push(Draw { from, n, uid: Some(SIGNS), light: false, masks: through }); }
        }
        out
    }
    fn rows(&self, i: usize, of: &impl Fn(usize, u32, f64) -> f64) -> Option<(Vec<(Vec<(Glyph, V2)>, f64)>, V2)> { self.words(i, of).map(|(r, s, _)| (r, s)) }
    #[allow(clippy::type_complexity)]
    fn words(&self, i: usize, of: &impl Fn(usize, u32, f64) -> f64) -> Option<(Vec<(Vec<(Glyph, V2)>, f64)>, V2, V2)> {
        let o = &self.page.objects[i]; let What::Words { font, text, scale, .. } = &o.what else { return None }; let scale = [of(i, 107, scale[0]), of(i, 108, scale[1])]; let (rows, size) = self.page.fonts.get(font)?.lay(self.said.get(&i).unwrap_or(text), scale, o.part.map(|p| of(i, 2, p[0]) * WIDE)); Some((rows, scale, size))
    }
    fn spot(&self, i: usize, of: &impl Fn(usize, u32, f64) -> f64, done: &mut [Option<Spot>], deep: usize) -> Spot {
        if let Some(s) = &done[i] { return s.clone(); } let o = &self.page.objects[i]; let (mut pt, mut ps, mut pa, mut full) = (turn(0.), [1.; 2], [0.; 2], [0.; 2]);
        if let Some(up) = o.parent.filter(|_| deep < 64) { let u = self.spot(up, of, done, deep + 1); full = [u.size[0] * u.scale[0], u.size[1] * u.scale[1]]; if o.link & 0x40 != 0 { pt = u.turn; } for k in 0..2 { if o.link & (0x100 << k) != 0 { ps[k] = u.scale[k]; } if o.link & (1 << k) != 0 { pa[k] = u.at[k]; } } }
        let (mut scale, mut size) = (o.scale, o.size); if let Some((_, _, s)) = self.words(i, of) { size = s; } else if let Some(p) = o.part { let p = [of(i, 2, p[0]) * WIDE, of(i, 3, p[1]) * TALL]; if size[0] > 0. && size[1] > 0. { scale = [p[0] / size[0], p[1] / size[1]]; } else { size = p; } }
        let mut at = [of(i, 0, o.place[0]) * WIDE, of(i, 1, o.place[1]) * TALL]; for k in 0..2 { if o.link >> 16 & (1 << k) != 0 && ps[k] != 0. { at[k] = o.beside[k] * full[k] / ps[k]; } } // a place counted from the parent's size
        let t = after(turn(of(i, 25, o.angle)), pt); let scale = [of(i, 34, scale[0]) * ps[0], of(i, 35, scale[1]) * ps[1]]; let q = by([at[0] * ps[0], at[1] * ps[1]], pt); let at = [q[0] + pa[0], q[1] + pa[1]]; let (mut dturn, mut corner) = (t, at);
        if let Some(a) = o.anchor { dturn = after(turn(-o.lean), t); let q = by([of(i, 4, a[0]) * size[0] * scale[0], of(i, 5, a[1]) * size[1] * scale[1]], dturn); corner = [at[0] - q[0], at[1] - q[1]]; }
        let s = Spot { turn: t, scale, at, dturn, corner, size }; done[i] = Some(s.clone()); s
    }

    /// Sends the pictures that are needed for the first time. Outside of drawing
    pub fn ready(&mut self, s: &Sheet) -> Res<()> {
        if self.pipe.is_none() { self.pipe = Some(gpu().graphics(&Look { vs: spv!("scene.vert"), fs: spv!("scene.frag"), colours: &[RGBA8], test: false, write: false, cull: false, blend: true, ..Look::default() })?); }
        let mut new = false; for u in s.draws.iter().filter_map(|d| d.uid).chain(s.masks.iter().filter_map(|m| m.1)) { if u == SIGNS && !self.tex.contains_key(&u) { let p = crate::media::icons()?; self.tex.insert(u, Image::picture(p.w, p.h, &p.px, RGBA8, true)?); new = true; } if !self.tex.contains_key(&u) { if let Some(d) = self.page.pictures.get(&u) { let i = match if crate::sharp::on() && d.w().max(d.h()) <= 1024 { None } else { Image::compressed(d, false)? } { Some(i) => i, None => match d.rgba().map(crate::sharp::picture) { Ok(p) => Image::picture(p.w, p.h, &p.px, RGBA8, true)?, Err(e) => { crate::log::note(&format!("the interface: {e}")); Image::picture(1, 1, &[0; 4], RGBA8, false)? } } }; self.tex.insert(u, i); new = true; } } } if new { gpu().wait(); } Ok(())
    }
    /// On the current target, over the finished picture
    pub fn draw(&self, s: &Sheet, w: i32, h: i32) { self.draw_as(s, w, h, unit(w, h, false)); }
    pub fn draw_as(&self, s: &Sheet, w: i32, h: i32, k: f64) {
        self.draw_bound(s, w, h, k, None);
    }
    fn draw_bound(&self, s: &Sheet, w: i32, h: i32, k: f64, surface: Option<(u64,u32)>) {
        let Some(pipe) = &self.pipe else { return }; if s.draws.is_empty() { return; } let g = gpu(); g.bind(pipe); let k = k as f32; let number = |u: Option<u64>| u.map_or(Some(NONE), |u| surface.filter(|p| p.0 == u).map(|p| p.1).or_else(|| self.tex.get(&u).map(|i| i.tex))); let (_, _, at) = g.put(bytes(&s.corners));
        for d in &s.draws { let Some(tex) = number(d.uid) else { continue }; let masks: Vec<f32> = d.masks.iter().filter_map(|m| { let (n, u) = &s.masks[*m]; Some((n, number(*u)?)) }).flat_map(|(n, t)| n.iter().copied().chain([f32::from_bits(t)])).collect(); let m = if masks.is_empty() { at } else { g.put(bytes(&masks)).2 };
            g.push(&Push { at, masks: m, screen: [w as f32, h as f32], k, tex, count: masks.len() as u32 / 11, light: d.light as u32 }); g.draw_from(d.from as u32, d.n as u32); }
    }
}

#[cfg(test)] mod tests {
    use super::*;
    fn curve(keys: Vec<(f64, f64, u32, [f64; 4])>, after: u32) -> Curve { Curve { keys, before: 1, after } }
    #[test] fn curves() {
        let z = [0.; 4]; let c = curve(vec![(0., 0., 2, z), (10., 5., 2, z)], 1); assert_eq!((c.at(-1.), c.at(5.), c.at(12.)), (0., 2.5, 5.)); let c = curve(vec![(0., 0., 2, z), (10., 5., 2, z)], 3); assert_eq!(c.at(12.), 4.); let c = curve(vec![(0., 1., 3, z), (10., 5., 3, z)], 2); assert_eq!((c.at(9.), c.at(10.)), (1., 5.));
        let c = curve(vec![(0., 0., 0, z), (10., 1., 0, z)], 1); assert!((c.at(5.) - 0.5).abs() < 1e-12); let c = curve(vec![(0., 0., 4, [0., 0., 3., 0.]), (10., 1., 4, [-3., 0., 0., 0.])], 1); assert!((c.at(5.) - 0.5).abs() < 1e-6 && c.at(1.) < 0.1);
    }
    #[test] fn fonts() { assert!([0x671481df, 0xa406ed7, 0x6ffb8415].contains(&font_number("Agency FB 30pt"))); }
    #[test] fn turns() { let q = by([1., 0.], after(turn(0.3), turn(-0.3))); assert!((q[0] - 1.).abs() < 1e-12 && q[1].abs() < 1e-12); }
}
