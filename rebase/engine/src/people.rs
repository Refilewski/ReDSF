//! People on the pavements. Their shapes, faces, clothes and simple skeletons of 16 bones come from Install/character_global.fchunk (../../FORMATS.md, "People"); where they walk from the game's roads (lanes of the kind 3).
//! The movement is ours: the game's animations lie in the same file (AGRA), packed in a way nobody here has read yet. As in the game nobody can be run over: they jump aside.
use crate::{cars::Seat, collision::Land, damage::around, math::*, pack::{f32_, from_half, root, u16_, u32_, Dds, Pack, Res}, png::Image, roads::{right, Roads}, smoke::Random, traffic::Thing};
use std::{collections::HashMap, path::Path};

/// Somebody as he is in the file. verts: position, normal, uv, two bones and the share of the first one. bones: the one it hangs on and the place of the joint, standing
pub struct Figure { pub verts: Vec<([f32; 3], [f32; 3], [f32; 2], [u8; 2], u8)>, pub tris: Vec<u32>, pub skin: Image, pub bones: Vec<(i32, V3)>, pub leg: f64, /* the hands of the joints 4 and 7 */ pub hands: [Hand; 2], /* how far the sole is under the ankle, the toes ahead of it, and the top of the head over the neck */ pub fit: [f64; 3] }
fn fit(verts: &[([f32; 3], [f32; 3], [f32; 2], [u8; 2], u8)], bones: &[(i32, V3)]) -> [f64; 3] { verts.iter().fold([0.; 3], |a: [f64; 3], v| { let k = v.3[(v.4 < 128) as usize] as usize; let d = sub(v.0.map(|x| x as f64), bones[k.min(15)].1); match k { 12 | 15 => [a[0].max(-d[1]), a[1].max(d[2]), a[2]], HEAD | 9 => [a[0], a[1], a[2].max(v.0[1] as f64 - bones[HEAD].1[1])], _ => a } }) }
/// A hand of the standing figure: where the fingers point, where the thumb is, which way the palm looks, and how far from the wrist the fingers begin
#[derive(Clone, Copy)] pub struct Hand { f: V3, a: V3, n: V3, palm: f64 }
impl Hand {
    fn new(left: bool, f: V3, thumb: V3, palm: f64) -> Hand { let f = norm(f); let a = norm(sub(thumb, mulk(f, dot(thumb, f)))); Hand { f, a, n: if left { cross(f, a) } else { cross(a, f) }, palm } }
    /// Fingers bent by so much
    fn curl(&self, k: f64) -> V3 { add(mulk(self.f, k.cos()), self.n, k.sin()) }
}
const HIPS: usize = 0; const SPINE: usize = 1; const HEAD: usize = 8;

/// The first `most` different people, and then the same in other clothes
pub fn figures(game: &Path, most: usize) -> Res<Vec<Figure>> { crate::pack::guarded("People", || read(&game.join("Install/character_global.fchunk"), most)) }
/// John Tanner as he is in the game: his clothes and face are in the first pieces of Challenges.sp, his 60 bones in character_global. Fingers and face stay stiff here, so the 16 joints of the people on the street are enough
pub fn tanner(game: &Path) -> Res<Figure> { crate::pack::guarded("Tanner", || {
    let s = Pack::open(&game.join("Install/character_global.fchunk"))?; let nonr = root(&s)?.iter().find(|e| e.is("PCKG")).ok_or("no characters")?.down(&s, &["NONR"])?; let list = nonr.down(&s, &["PDMD"])?.read(&s)?.into_owned(); let at = crate::pack::find(&list, b"DriTanner\0", 0).ok_or("no DriTanner")?; let shape = list.get(at + 24..at + 32).ok_or("no shape")?.to_vec();
    let u = nonr.down(&s, &["UPCB"])?.read(&s)?.into_owned(); let named = joints(&u, "skel_gm", 60)?; let find = |n: &str| named.iter().find(|j| j.0 == n).map(|j| j.2).ok_or(format!("no bone {n}"));
    const NAMES: [(&str, i32); 16] = [("Hips", -1), ("Spine1", 0), ("RightArm", 1), ("RightForearm", 2), ("RightHand", 3), ("LeftArm", 1), ("LeftForearm", 5), ("LeftHand", 6), ("Neck", 1), ("Jaw_C", 8), ("LeftUpleg", 0), ("LeftLeg", 10), ("LeftFoot", 11), ("RightUpleg", 0), ("RightLeg", 13), ("RightFoot", 14)];
    let mut bones = vec![]; for (n, up) in NAMES { bones.push((up, find(n)?)); }
    // every one of his bones moves with the nearest of the 16 above it
    let mut onto: Vec<u8> = vec![]; for (i, (n, up, _)) in named.iter().enumerate() { let own = NAMES.iter().position(|q| q.0 == n && n != "Jaw_C").or(if n == "Spine2" { Some(1) } else { None }); let above = usize::try_from(*up).ok().filter(|u| *u < i).map_or(0, |u| onto[u]); onto.push(own.map_or(above, |k| k as u8)); }
    let s = Pack::open(&game.join("Install/Challenges.sp"))?; for top in root(&s)?.iter().filter(|e| e.is("CHAR")) {
        let m = top.down(&s, &["NONR", "MODL"])?.read(&s)?.into_owned(); if m.get(0x50..0x58) != Some(&shape[..]) { continue; }
        let (mut skin, mut points, mut order, mut subs) = (None, None, None, vec![]); for d in top.down(&s, &["MDXN"])?.kids(&s)? { for e in d.kids(&s)? {
            if e.is("TEXC") { skin = Some(Dds { bytes: e.down(&s, &["DXTC"])?.read(&s)?.into_owned() }.rgba()?); } else if e.is("VXCK") { points = Some((u32_(&e.down(&s, &["VXHD"])?.read(&s)?, 12) as usize, e.down(&s, &["VXDT"])?.read(&s)?.into_owned())); }
            else if e.is("IXCK") { order = Some(e.down(&s, &["IXDT"])?.read(&s)?.into_owned()); } else if e.is("SBMC") { subs.push(e.down(&s, &["SBBH"])?.read(&s)?.into_owned()); } } }
        let (Some(mut skin), Some((stride, data)), Some(ix)) = (skin, points, order) else { return Err("a part of him is missing".into()) }; if stride != 24 { return Err(format!("points of {stride} bytes")); } for p in skin.px.chunks_exact_mut(4) { p[3] = 255; }
        let q = subs.iter().max_by_key(|q| u32_(q, 0x3C)).ok_or("no pieces")?; let (base, first, count) = (u32_(q, 0x20) as usize, u32_(q, 0x38) as usize, u32_(q, 0x3C) as usize); let (mut verts, mut tris) = (vec![], vec![]); let mut new: HashMap<usize, u32> = HashMap::new();
        // his fingers hold a steering wheel for good: he does nothing else here
        let (mut hands, mut held) = (vec![], vec![None::<Bent>; named.len()]); for side in ["Right", "Left"] {
            // where a finger ends: the points of its last bone that lie farthest from the joint. The skeleton has no bone there
            let end = |n: &str, o: V3| -> V3 { let k = named.iter().position(|j| j.0 == format!("{side}Hand{n}")).unwrap_or(usize::MAX); let mut l: Vec<(f64, V3)> = (first..first + count).map(|i| (base + u16_(&ix, i * 2) as usize) * stride).filter(|v| (0..4).any(|b| data[v + 16 + b] as usize == k && data[v + 20 + b] > 127)).map(|v| { let p = [0, 1, 2].map(|c| from_half(u16_(&data, v + 2 * c)) as f64); (len(sub(p, o)), p) }).collect(); l.sort_by(|a, b| b.0.total_cmp(&a.0)); l.truncate(8); let n = l.len().max(1) as f64; if l.is_empty() { return add(o, [0., -1., 0.], 0.04); } l.iter().fold([0.; 3], |s, p| add(s, p.1, 1. / n)) };
            let at = |n: &str| find(&format!("{side}Hand{n}")); let wrist = at("")?; let mid = at("Middle1")?; let h = Hand::new(side == "Left", sub(mid, wrist), sub(at("Index1")?, at("Pinky1")?), len(sub(mid, wrist))); hands.push(h);
            // seen from the wrist, in f and n: the middle of the rim's tube, and how far from it the bones of a finger stay. The hand crosses the rim aslant (LEAN), so the tube lies elsewhere under every finger
            let (tube, round) = ([h.palm - GRIP, 0.013 + PALM], 0.013 + 0.0085); let mut keep = |name: &str, m: Bent| if let Some(k) = named.iter().position(|j| j.0 == format!("{side}Hand{name}")) { held[k] = Some(m); };
            for finger in ["Index", "Middle", "Ring", "Pinky"] { // each bone lies along the tube: a tangent to a circle. The figure has one bone for the last two, so the mesh bends once more in the middle of it
                let (a, b) = (at(&format!("{finger}1"))?, at(&format!("{finger}2"))?); let (way, l) = (sub(b, a), len(sub(b, a))); let last = sub(end(&format!("{finger}2"), b), b); let l2 = len(last) - 0.004;
                let next = |p: V3, l: f64| { let d = sub(p, wrist); let t = dot(d, h.a) / LEAN.cos(); let c = [tube[0] + t * LEAN.sin() - dot(d, h.f), tube[1] + t * t / 0.35 - dot(d, h.n)]; let much = c[0].hypot(c[1]); let k = c[1].atan2(c[0]) - (round / much).min(1.).asin(); (h.curl(k), add(p, h.curl(k), l)) };
                let (d1, p2) = next(a, l); let (d2, p3) = next(p2, l2 * 0.52); let (d3, _) = next(p3, l2 * 0.48); let m2 = swing(last, d2, b, p2); let old = add(b, norm(last), l2 * 0.52); keep(&format!("{finger}1"), Bent { m: swing(way, d1, a, a), more: None }); keep(&format!("{finger}2"), Bent { m: m2, more: Some((swing(last, d3, old, p3), old, norm(last))) });
            }
            // the thumb lies across the side of the rim that looks at the driver and points at the middle of the wheel
            let ((ts, tc), (ls, lc)) = (TILT.sin_cos(), LEAN.sin_cos()); let (fwd, up) = (add(mulk(h.f, lc), h.a, -ls), add(mulk(h.a, lc), h.f, ls)); let base = add(add(wrist, h.f, tube[0]), h.n, tube[1]);
            let on = |t: f64, out: f64, near: f64| { let out = out - t * t / 0.35; add(add(add(base, up, t), fwd, out * ts - near * tc), h.n, -out * tc - near * ts) };
            let p = [at("Thumb1")?, at("Thumb2")?, at("Thumb3")?]; let mut from = p[0]; let mut a = dot(sub(p[0], base), up); for (i, (out, near)) in [(0.004, 0.0270), (-0.022, 0.0250), (-0.044, 0.0190)].into_iter().enumerate() { let way = if i < 2 { sub(p[i + 1], p[i]) } else { sub(end("Thumb3", p[2]), p[2]) }; a += len(way) * 0.35; let d = sub(on(a, out, near), from); keep(&format!("Thumb{}", i + 1), Bent { m: swing(way, d, p[i], from), more: None }); from = add(from, norm(d), len(way)); }
            } let hands = [hands[0], hands[1]];
        for i in first..first + count { let v = base + u16_(&ix, i * 2) as usize; let o = v * stride; let k = *new.entry(v).or_insert_with(|| { let h = |k: usize| from_half(u16_(&data, o + 2 * k)); let mut much = [0u32; 16]; for b in 0..4 { much[onto.get(data[o + 16 + b] as usize).map_or(0, |k| *k as usize)] += data[o + 20 + b] as u32; }
            let a = (0..16).max_by_key(|k| much[*k]).unwrap_or(0); let b = (0..16).filter(|k| *k != a).max_by_key(|k| much[*k]).unwrap_or(0); let share = (much[a] * 255 / (much[a] + much[b]).max(1)) as u8;
            let (p, n) = ([h(0), h(1), h(2)].map(|x| x as f64), [h(4), h(5), h(6)].map(|x| x as f64)); let (mut q, mut t, mut all) = ([0.; 3], [0.; 3], 0.); for b in 0..4 { let w = data[o + 20 + b] as f64; if w == 0. { continue; } let m = held.get(data[o + 16 + b] as usize).copied().flatten(); let (c, d) = m.map_or((p, n), |m| m.at(p, n)); q = add(q, c, w); t = add(t, d, w); all += w; } let (q, t) = if all > 0. { (mulk(q, 1. / all), norm(t)) } else { (p, n) };
            verts.push((q.map(|x| x as f32), t.map(|x| x as f32), [h(3), h(7)], [a as u8, b as u8], share)); verts.len() as u32 - 1 }); tris.push(k); }
        let leg = bones[10].1[1] - bones[12].1[1]; let fit = fit(&verts, &bones); return Ok(Figure { fit, verts, tris, skin, bones, leg, hands });
    } Err("he is not in Challenges.sp".into()) }) }
/// The joints of a skeleton in UPCB: 0x70 bytes each: name, parent at 0x24, turn at 0x30 and place at 0x40, both seen from the parent. Gives the name, the parent and the place in the standing figure
fn joints(u: &[u8], name: &str, n: usize) -> Res<Vec<(String, i32, V3)>> {
    let a = crate::pack::find(u, format!("{name}\0").as_bytes(), 0).ok_or("no skeleton")?; let mut all: Vec<([V3; 3], i32, V3)> = vec![];
        let mut out = vec![]; for i in 0..n { let o = a + 0x30 + i * 0x70; if o + 0x70 > u.len() { return Err("a skeleton ends too early".into()); } let up = u32_(u, o + 0x24) as i32; let [x, y, z, w] = [0, 4, 8, 12].map(|k| f32_(u, o + 0x30 + k) as f64); let t = [0, 4, 8].map(|k| f32_(u, o + 0x40 + k) as f64);
            let own: [V3; 3] = [[1. - 2. * (y * y + z * z), 2. * (x * y + z * w), 2. * (x * z - y * w)], [2. * (x * y - z * w), 1. - 2. * (x * x + z * z), 2. * (y * z + x * w)], [2. * (x * z + y * w), 2. * (y * z - x * w), 1. - 2. * (x * x + y * y)]]; // columns
            let turn = |m: &[V3; 3], v: V3| add(add(mulk(m[0], v[0]), m[1], v[1]), m[2], v[2]); all.push(match usize::try_from(up).ok().and_then(|p| all.get(p)) { Some((m, _, at)) => (own.map(|c| turn(m, c)), up, add(turn(m, t), *at, 1.)), None => (own, -1, t) }); }
    for (i, q) in all.iter().enumerate() { let o = a + 0x30 + i * 0x70; out.push((u[o..o + 0x24].iter().take_while(|c| **c > 0).map(|c| *c as char).collect(), q.1, q.2)); } Ok(out)
}
fn read(file: &Path, most: usize) -> Res<Vec<Figure>> {
    let s = Pack::open(file)?; let top = *root(&s)?.iter().find(|e| e.is("PCKG")).ok_or("no characters")?; let nonr = top.down(&s, &["NONR"])?; type Id = [u8; 8]; let id = |b: &[u8], o: usize| -> Id { b[o..o + 8].try_into().unwrap() };
    let (mut pictures, mut subs, mut pools, mut index): (HashMap<Id, Vec<u8>>, HashMap<Id, Vec<u8>>, HashMap<Id, (usize, Vec<u8>)>, HashMap<Id, Vec<u8>>) = Default::default(); let mut looks: HashMap<Id, Option<Id>> = HashMap::new();
    for d in top.down(&s, &["MDXN"])?.kids(&s)? { for e in d.kids(&s)? {
        if e.is("TEXC") { pictures.insert(id(&e.down(&s, &["UIDC"])?.read(&s)?, 0), e.down(&s, &["DXTC"])?.read(&s)?.into_owned()); } else if e.is("SBMC") { let b = e.down(&s, &["SBBH"])?.read(&s)?.into_owned(); subs.insert(id(&b, 0), b); }
        else if e.is("VXCK") { let h = e.down(&s, &["VXHD"])?.read(&s)?.into_owned(); pools.insert(id(&h, 0), (u32_(&h, 12) as usize, e.down(&s, &["VXDT"])?.read(&s)?.into_owned())); } else if e.is("IXCK") { index.insert(id(&e.down(&s, &["IXHD"])?.read(&s)?, 0), e.down(&s, &["IXDT"])?.read(&s)?.into_owned()); }
        else if e.is("MACO") { let mut skin = None; e.walk(&s, "MARP", &mut |p| { let b = p.read(&s)?; if crate::pack::text(&b[..32]) == "g_texDiffuseMap" && u32_(&b, 48) == 9 { skin = Some(id(&b, 32)); } Ok(()) })?; looks.insert(id(&e.down(&s, &["MAHE"])?.read(&s)?, 0), skin); }
    } }
    let atlas = |m: Id| -> Res<Image> { let t = looks.get(&m).copied().flatten().and_then(|t| pictures.get(&t)).ok_or("clothes without a picture")?; Dds { bytes: t.clone() }.rgba() }; let mut atlases: HashMap<Id, Image> = HashMap::new();
    // shapes: which pieces belong to whom, at the level of detail 4
    let m = nonr.down(&s, &["MODL"])?.read(&s)?.into_owned(); let mut shapes: HashMap<Id, Vec<Id>> = HashMap::new();
    for p in 0..u32_(&m, 0) as usize { let r = 0x10 + p * 0x60; let (n, at) = (u32_(&m, r + 0x48) as usize, u32_(&m, r + 0x4C) as usize); for k in 0..n { let o = at + k * 16; if u32_(&m, o) == 4 { let l = u32_(&m, o + 8) as usize; shapes.insert(id(&m, r + 0x40), (0..u32_(&m, o + 4) as usize).map(|i| id(&m, l + 8 * i)).collect()); } } }
    // skeletons
    let u = nonr.down(&s, &["UPCB"])?.read(&s)?.into_owned(); let mut bones: HashMap<[u8; 4], Vec<(i32, V3)>> = HashMap::new();
    for name in ["skel_if", "skel_im"] {
        let a = crate::pack::find(&u, format!("{name}\0").as_bytes(), 0).ok_or("no skeleton")?; bones.insert(u[a + 0x28..a + 0x2C].try_into().unwrap(), joints(&u, name, 16)?.into_iter().map(|q| (q.1, q.2)).collect());
    }
    let list = nonr.down(&s, &["PDMD"])?.read(&s)?.into_owned(); let (n, mut out) = (list.len().min(u32_(&list, 8) as usize), vec![]); let mut at = u32_(&list, 0) as usize;
    while at + 72 <= n && out.len() < most {
        let r = &list[at..at + 72]; at += 72; let (Some(parts), Some(b)) = (shapes.get(&id(r, 24)), bones.get(&r[32..36])) else { continue }; let palette = pictures.get(&id(r, 48)); let row = (f32_(r, 56) * 2048.) as usize; let (mut verts, mut tris) = (vec![], vec![]); let mut cloth = None;
        for p in parts { let q = subs.get(p).ok_or("a piece is missing")?; let (stride, data) = pools.get(&id(q, 16)).ok_or("no points")?; if *stride != 20 { continue; } let ix = index.get(&id(q, 0x30)).ok_or("no order of points")?; let (base, first, count) = (u32_(q, 0x20) as usize, u32_(q, 0x38) as usize, u32_(q, 0x3C) as usize); cloth = Some(id(q, 8)); let mut new: HashMap<usize, u32> = HashMap::new();
            for i in first..first + count { let v = base + u16_(ix, i * 2) as usize; let o = v * stride; let k = *new.entry(v).or_insert_with(|| { let h = |k: usize| from_half(u16_(data, o + 2 * k)); verts.push(([h(0), h(1), h(2)], [h(4), h(5), h(6)], [h(3), h(7)], [data[o + 16].min(15), data[o + 17].min(15)], data[o + 18])); verts.len() as u32 - 1 }); tris.push(k); } }
        let Some(cloth) = cloth.filter(|_| !tris.is_empty()) else { continue }; if !atlases.contains_key(&cloth) { let Ok(a) = atlas(cloth) else { continue }; atlases.insert(cloth, a); } let a = &atlases[&cloth];
        // a sixteenth of the sheet is his. The alpha says which of the 16 colours of his row of the palette goes over it
        let mid = |k: usize| { let mut c: Vec<f32> = verts.iter().map(|v: &([f32; 3], [f32; 3], [f32; 2], [u8; 2], u8)| v.2[k]).collect(); c.sort_by(f32::total_cmp); (c[c.len() / 2].rem_euclid(1.) * 4.).floor() }; let field = [mid(0), mid(1)]; let (w, h) = (a.w / 4, a.h / 4); let mut px = Vec::with_capacity(w * h * 4);
        for y in 0..h { for x in 0..w { let o = ((field[1] as usize * h + y) * a.w + field[0] as usize * w + x) * 4; let q = &a.px[o..o + 4]; let tint = palette.and_then(|p| p.get(128 + (row * 128 + q[3] as usize / 2) * 4..)).filter(|t| t.len() > 3).map_or([255; 3], |t| [t[2], t[1], t[0]]); px.extend([0, 1, 2].map(|k| (q[k] as u32 * tint[k] as u32 / 255) as u8)); px.push(255); } }
        for v in &mut verts { for k in 0..2 { v.2[k] = (v.2[k].rem_euclid(1.) * 4. - field[k]).clamp(0.002, 0.998); } } let hands = [4, 7].map(|k: usize| Hand::new(b[k].1[0] > 0., sub(b[k].1, b[k - 1].1), [0., 0., 1.], 0.085)); out.push(Figure { fit: fit(&verts, b), verts, tris, skin: Image { w, h, px }, bones: b.clone(), leg: b[10].1[1] - b[12].1[1], hands });
    }
    if out.is_empty() { return Err("nobody in the file".into()); } Ok(out)
}

/// How the bones stand: for each a matrix from the standing figure to the city. at: the ground under it, phase: of the step, fast: m/s, calm: 0-1 how much it just stands
pub fn pose(f: &Figure, at: V3, z: V3, phase: f64, fast: f64, time: f64) -> Vec<M4> {
    let x = norm(cross([0., 1., 0.], z)); let body = matrix(x, [0., 1., 0.], z, at); let go = clamp(fast / 1.2, 0., 1.); let run = clamp((fast - 2.2) / 2., 0., 1.); let swing = stride(fast) * go; let breath = (time * 1.7).sin() * 0.012;
    let leg = |p: f64| { let hip = swing * p.sin() + 0.12 * run; let knee = 0.06 + go * (0.62 + 0.8 * run) * (p + 0.45).cos().max(0.).powf(1.4) + 0.25 * run; (hip, knee, clamp(knee - hip, -0.5, 0.5) * 0.7 * go) }; let (l, r) = (leg(phase), leg(phase + std::f64::consts::PI)); let arm = |p: f64| (swing * (0.75 + 0.5 * run) * p.sin(), 0.18 + go * 0.22 + 1.1 * run);
    let ((la, le), (ra, re)) = (arm(phase + std::f64::consts::PI), arm(phase)); let hang = 0.50; let mut turns: Vec<Vec<(V3, f64)>> = vec![vec![]; 16]; let (side, up, ahead) = ([1., 0., 0.], [0., 1., 0.], [0., 0., 1.]);
    turns[HIPS] = vec![(up, 0.10 * go * phase.sin()), (side, 0.05 * go + 0.12 * run)]; turns[SPINE] = vec![(up, -0.22 * go * phase.sin()), (side, breath)]; turns[HEAD] = vec![(up, 0.12 * go * phase.sin()), (side, -0.04 * go - 0.12 * run)]; let female = f.bones[2].1[0] > 0.; // the two skeletons list their arms the other way round
    let (left, right_) = if female { (2, 5) } else { (5, 2) }; turns[left] = vec![(ahead, -hang), (side, -la)]; turns[left + 1] = vec![(side, -le)]; turns[right_] = vec![(ahead, hang), (side, -ra)]; turns[right_ + 1] = vec![(side, -re)]; turns[10] = vec![(side, -l.0)]; turns[11] = vec![(side, l.1)]; turns[12] = vec![(side, -l.2)]; turns[13] = vec![(side, -r.0)]; turns[14] = vec![(side, r.1)]; turns[15] = vec![(side, -r.2)];
    let all = bend(f, &turns);
    // the lower foot stands on the ground
    let foot = |k: usize| { let (m, p) = (&all[k], f.bones[k].1); m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13] }; let low = foot(12).min(foot(15)) - f.bones[12].1[1]; let lift = matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [0., -low + 0.05 * run * (2. * phase).cos().max(0.), 0.]); let whole = mul(&body, &lift); all.iter().map(|m| mul(&whole, m)).collect()
}
/// Every joint turned: about which axis of the standing figure and how far, one after another
fn bend(f: &Figure, turns: &[Vec<(V3, f64)>]) -> Vec<M4> {
    let mut all: Vec<M4> = Vec::with_capacity(16);
    for (i, (up, p)) in f.bones.iter().enumerate() { let t = |v: V3| turns[i].iter().fold(v, |v, (a, k)| around(v, *a, *k)); let (x, y, z) = (t([1., 0., 0.]), t([0., 1., 0.]), t([0., 0., 1.])); let own = matrix(x, y, z, sub(*p, t(*p))); all.push(match usize::try_from(*up).ok().and_then(|u| all.get(u)) { Some(m) => mul(m, &own), None => own }); } all
}
/// Turned the shortest way from one direction to another, about a joint: `at` where it stands, `to` where it goes
fn swing(from: V3, dir: V3, at: V3, to: V3) -> M4 {
    let (a, b) = (norm(from), norm(dir)); let c = cross(a, b); let much = len(c).atan2(dot(a, b)); let axis = if len(c) > 1e-6 { norm(c) } else { [1., 0., 0.] }; let t = |v: V3| around(v, axis, much);
    matrix(t([1., 0., 0.]), t([0., 1., 0.]), t([0., 0., 1.]), sub(to, t(at)))
}
/// How far from the knuckles towards the wrist the tube of the rim lies in the hand, how deep the palm is under its bones; TILT: how far the palm looks to the driver, LEAN: how much lower the wrist is than the knuckles
const GRIP: f64 = 0.034; const PALM: f64 = 0.021; const TILT: f64 = -0.55; const LEAN: f64 = 0.36;
/// How high on the rim the hands are, in radians over the middle: about ten and two o'clock
const HIGH: f64 = 0.65;
/// How a bone of a finger has been moved. more: the same past a second joint, where that is and which way the finger goes there
#[derive(Clone, Copy)] struct Bent { m: M4, more: Option<(M4, V3, V3)> }
impl Bent { fn at(&self, p: V3, n: V3) -> (V3, V3) { let by = |m: &M4| (place(m, p), sub(place(m, n), place(m, [0.; 3]))); let a = by(&self.m); let Some((m, o, d)) = &self.more else { return a }; let k = clamp(dot(sub(p, *o), *d) / 0.016 + 0.5, 0., 1.); let b = by(m); (add(mulk(a.0, 1. - k), b.0, k), add(mulk(a.1, 1. - k), b.1, k)) } }
fn place(m: &M4, v: V3) -> V3 { [0, 1, 2].map(|k| m[k] * v[0] + m[k + 4] * v[1] + m[k + 8] * v[2] + m[k + 12]) }
/// How much the shoes are tilted, toes up on the pedals, and how far the heel is behind the ankle
const TOES: f64 = 0.45; const HEEL: f64 = 0.07;
/// Somebody who sits in a car and holds the steering wheel. body: the place of the car. wheel: how far it is turned, -1 to 1
/// The hands hold the rim as in the game (the user's pictures of it, 2026-12-27): at ten and two, the wrist lower and outside, the fingers over the far side towards the middle, the thumb across the near one
/// The heels stand on the floor of this car and the toes on the pedals; the knees go up and out as far as the room between them and the seat asks for
pub fn sit(f: &Figure, body: &M4, seat: &Seat, wheel: f64) -> Vec<M4> {
    let mut turns: Vec<Vec<(V3, f64)>> = vec![vec![]; 16]; let (side, up) = ([1., 0., 0.], [0., 1., 0.]); let w = clamp(wheel, -1., 1.);
    // under a low roof he leans back until his head is under it; the back bends, the head stays upright and the hips slide ahead, so that the hands still reach the wheel
    let (mut all, mut lean) = (vec![], 0.); for k in 0..=14 { lean = 0.05 * k as f64; turns[HIPS] = vec![(side, -0.22 - lean)]; turns[SPINE] = vec![(side, 0.06 + 0.35 * lean)]; turns[HEAD] = vec![(up, 0.25 * w), (side, 0.12 + 0.6 * lean)]; all = bend(f, &turns); if seat.at[1] + 0.06 - f.bones[HIPS].1[1] + place(&all[SPINE], f.bones[HEAD].1)[1] + f.fit[2] < seat.roof - 0.02 { break; } } let to = sub(add(seat.at, [0., 0.06, (0.3 * lean).min(0.12)], 1.), f.bones[HIPS].1); let rim = &seat.rim; let (mid, near) = (sub(rim.mid, to), rim.axis); let high = cross(side, near); let high = if high[1] < 0. { mulk(high, -1.) } else { high };
    for (k, own) in [(2, f.hands[0]), (5, f.hands[1])] {
        let [arm, elbow, hand] = [0, 1, 2].map(|i| f.bones[k + i].1); let s = arm[0].signum(); let (sin, cos) = (HIGH + crate::cars::TURN * w * s).sin_cos(); let out = add(mulk(side, s * cos), high, sin); let along = add(mulk(side, -s * sin), high, cos); let (ts, tc) = TILT.sin_cos();
        let (n, fwd) = (add(mulk(out, -tc), near, -ts), add(mulk(near, -tc), out, ts)); let (ls, lc) = LEAN.sin_cos(); let (point, thumb) = (add(mulk(fwd, lc), along, ls), add(mulk(along, lc), fwd, -ls));
        let wrist = add(add(add(mid, out, rim.r), n, -(rim.thick + PALM)), point, GRIP - own.palm - (rim.thick - 0.013));
        // two bones reach for the wrist: the elbow points down and out
        let from = place(&all[SPINE], arm); let (l1, l2) = (len(sub(elbow, arm)), len(sub(hand, elbow))); let way = sub(wrist, from); let far = clamp(len(way), 0.15, (l1 + l2) * 0.995); let way = norm(way); let x = (l1 * l1 - l2 * l2 + far * far) / (2. * far); let h = (l1 * l1 - x * x).max(0.).sqrt();
        let pole = [0.55 * s, -1., -0.1]; let pole = norm(sub(pole, mulk(way, dot(pole, way)))); let bent = add(add(from, way, x), pole, h); let end = add(from, way, far);
        all[k] = swing(sub(elbow, arm), sub(bent, from), arm, from); all[k + 1] = swing(sub(hand, elbow), sub(end, bent), elbow, bent);
        let t = |v: V3| add(add(mulk(point, dot(own.f, v)), thumb, dot(own.a, v)), n, dot(own.n, v)); all[k + 2] = matrix(t([1., 0., 0.]), t([0., 1., 0.]), t([0., 0., 1.]), sub(end, t(hand)));
    }
    for k in [10, 13] {
        let [hip, knee, foot] = [0, 1, 2].map(|i| f.bones[k + i].1); let s = hip[0].signum(); let from = place(&all[HIPS], hip); let (l1, l2) = (len(sub(knee, hip)), len(sub(foot, knee))); let (sin, cos) = TOES.sin_cos(); let [sole, toe, _] = f.fit;
        // the ankle over the heel, which stands on the floor; if the leg is too short for the pedals, the foot comes nearer
        let high = seat.floor + 0.01 + sole * cos + HEEL * sin - to[1]; let most = (l1 + l2) * 0.985; let ahead = (seat.front - 0.02 - toe * cos - to[2]).min(from[2] + (most * most - (high - from[1]).powi(2)).max(0.).sqrt());
        let end = [from[0] + 0.03 * s, high, ahead]; let way = sub(end, from); let far = clamp(len(way), 0.15, (l1 + l2) * 0.995); let way = norm(way); let x = (l1 * l1 - l2 * l2 + far * far) / (2. * far); let h = (l1 * l1 - x * x).max(0.).sqrt();
        // the knee stays under the steering wheel: what does not fit goes out,
        let up = norm(sub([0., 1., 0.], mulk(way, way[1]))); let out = norm(cross(way, up)); let out = if out[0] * s < 0. { mulk(out, -1.) } else { out }; let low = rim.mid[1] - to[1] - rim.r - 0.09; let c = clamp((low - (from[1] + way[1] * x)) / (h * up[1]).max(1e-6), 0.55, 0.97); let wide = (seat.side - 0.09 - (from[0] + way[0] * x + to[0]).abs()).max(0.); // and not through the door
        let c = if s == seat.at[0].signum() && h * (1. - c * c).sqrt() > wide { (1. - (wide / h).powi(2)).max(0.).sqrt() } else { c }; let pole = add(mulk(up, c), out, (1. - c * c).sqrt());
        let bent = add(add(from, way, x), pole, h); let end = add(from, way, far); all[k] = swing(sub(knee, hip), sub(bent, from), hip, from); all[k + 1] = swing(sub(foot, knee), sub(end, bent), knee, bent);
        let t = |v: V3| around(v, side, -TOES); all[k + 2] = matrix(t([1., 0., 0.]), t([0., 1., 0.]), t([0., 0., 1.]), sub(end, t(foot)));
    }
    let to = mul(body, &matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], to)); all.iter().map(|m| mul(&to, m)).collect()
}
/// How far a leg swings, in radians, and with it how long a step is
fn stride(fast: f64) -> f64 { clamp(0.26 + 0.13 * fast, 0.2, 0.85) }

/// On the way: along a road on one side, or straight to a corner nearby. aside: jumps away for so many seconds, that way
#[derive(Clone)] enum Way { Road { r: u32, s: f64, x: f64, dir: f64 }, Across { from: V3, to: V3, s: f64, next: (u32, u8, f64) } }
#[derive(Clone)] pub struct Walker { pub id: u64, pub look: usize, way: Way, pub pos: V3, pub z: V3, pub fast: f64, pub phase: f64, own: f64, off: f64, slip: V3, aside: f64, flee: V3, rest: f64 }
impl Walker {
    /// For the takes (take.rs)
    pub fn write(&self, o: &mut crate::take::Put) { o.id(self.id); o.n(self.look as f64); o.p(self.pos); o.v(self.z); o.n(self.fast); o.n(self.phase); }
    pub fn read(r: &mut crate::take::Get) -> Walker { Walker { id: r.id(), look: r.n() as usize, way: Way::Road { r: 0, s: 0., x: 0., dir: 1. }, pos: r.p(), z: r.v(), fast: r.n(), phase: r.n(), own: 1., off: 0., slip: [0.; 3], aside: 0., flee: [0.; 3], rest: 0. } }
    pub fn between(&self, next: &Walker, part: f64) -> Walker { let mut w = self.clone(); if len(sub(next.pos, self.pos)) > 3. { return w; } w.pos = ease(self.pos, next.pos, part); w.z = norm(ease(self.z, next.z, part)); w.fast = mix(self.fast, next.fast, part); w.phase += (next.phase - self.phase).rem_euclid(std::f64::consts::TAU) * part; w }
}
pub struct Crowd { pub all: Vec<Walker>, /// As in Traffic
    pub hub: Option<V3>, pub most: usize, looks: usize, legs: Vec<f64>, next: u64, rnd: Random, pub time: f64, ends: HashMap<(i32, i32), Vec<(u32, u8, f64, V3)>> }
const FIELD: f64 = 40.;
impl Crowd {
    pub fn new(roads: &Roads, legs: Vec<f64>, most: usize) -> Crowd {
        let mut ends: HashMap<(i32, i32), Vec<(u32, u8, f64, V3)>> = HashMap::new(); for r in 0..roads.roads.len() as u32 { for e in 0..2u8 { let s = if e == 0 { 0. } else { roads.roads[r as usize].long }; for l in roads.lanes(r, s).iter().filter(|l| l.way == 3) { let p = roads.beside(r, s, l.mid).0; ends.entry(((p[0] / FIELD).floor() as i32, (p[2] / FIELD).floor() as i32)).or_default().push((r, e, l.mid, p)); } } }
        Crowd { all: vec![], hub: None, most, looks: legs.len(), legs, next: 1 << 20, rnd: Random(0x2545F4914F6CDD1D), time: 0., ends }
    }
    pub fn things(&self) -> Vec<Thing> { self.all.iter().map(|w| Thing { at: add(w.pos, [0., 0.5, 0.], 1.), long: 0.35, wide: 0.35, z: w.z, vel: mulk(w.z, w.fast) }).collect() }
    pub fn fill(&mut self, roads: &Roads, land: &dyn Land, me: Thing) { self.all.clear(); for _ in 0..self.most * 12 { if self.all.len() < self.most { self.add(roads, land, me, &|_| false, 4.); } } }
    fn add(&mut self, roads: &Roads, land: &dyn Land, me: Thing, seen: &dyn Fn(V3) -> bool, near: f64) {
        let hub = self.hub.unwrap_or(me.at); let all = roads.around(hub[0], hub[2], 110.); if all.is_empty() || self.looks == 0 { return; } let (r, s) = all[((self.rnd.next() * all.len() as f64) as usize).min(all.len() - 1)]; let lanes: Vec<_> = roads.lanes(r, s).iter().filter(|l| l.way == 3).copied().collect(); if lanes.is_empty() { return; }
        let l = lanes[((self.rnd.next() * lanes.len() as f64) as usize).min(lanes.len() - 1)]; let off = (self.rnd.next() - 0.5) * (l.wide - 1.8).max(0.); let dir = if self.rnd.next() < 0.5 { 1. } else { -1. }; let (p, t) = roads.beside(r, s, l.mid + off); let d = len(sub(p, hub)); if !(near..130.).contains(&d) || (p[1] - hub[1]).abs() > 30. || d < 75. && seen(p) { return; }
        let Some(g) = land.ground(p[0], p[2], p[1] + 1.5).filter(|g| (g.h - p[1]).abs() < 1.5) else { return }; self.next += 1; let look = ((self.rnd.next() * self.looks as f64) as usize).min(self.looks - 1); let own = 1.05 + 0.6 * self.rnd.next(); let phase = self.rnd.next() * 6.28;
        self.all.push(Walker { id: self.next, look, way: Way::Road { r, s, x: l.mid, dir }, pos: [p[0], g.h, p[2]], z: mulk(norm([t[0], 0., t[2]]), dir), fast: own, phase, own, off, slip: [0.; 3], aside: 0., flee: [0.; 3], rest: 0. });
    }
    /// cars: what they run away from
    pub fn step(&mut self, roads: &Roads, land: &dyn Land, me: Thing, cars: &[Thing], seen: &dyn Fn(V3) -> bool, dt: f64) {
        let dt = dt.min(0.1); self.time += dt; let hub = self.hub.unwrap_or(me.at); self.all.retain(|w| { let d = len(sub(w.pos, hub)); d < 150. && (d < 90. || seen(w.pos) || d < 135.) }); for _ in 0..3 { if self.all.len() < self.most { self.add(roads, land, me, seen, 35.); } } self.all.truncate(self.most);
        let (ends, legs, rnd) = (&self.ends, &self.legs, &mut self.rnd);
        for w in &mut self.all {
            // a car that comes this way: aside, away from its line
            for c in cars.iter().chain([&me]) { let q = sub(w.pos, c.at); if q[1].abs() > 3. || q[0].abs() > 30. || q[2].abs() > 30. { continue; } let v = len(c.vel); if v < 2.5 { continue; } let d = mulk(c.vel, 1. / v); let ahead = dot(q, d); let off = dot(q, right(d)); let reach = c.long + 1. + v * 1.1; if ahead > -c.long - 0.5 && ahead < reach && off.abs() < c.wide + 1.1 { w.flee = mulk(right(d), if off >= 0. { 1. } else { -1. }); w.aside = 0.9; } }
            // whoever is still in the way is not hit: he is already beside the car
            { let q = sub(w.pos, me.at); let (a, b) = (dot(q, me.z), dot(q, right(me.z))); let (la, lb) = (me.long + 0.35, me.wide + 0.35); if q[1].abs() < 2.5 && a.abs() < la && b.abs() < lb { let k = if b >= 0. { 1. } else { -1. }; w.slip = add(w.slip, right(me.z), k * (lb - b.abs())); if len(me.vel) > 1.5 { w.flee = mulk(right(me.z), k); w.aside = w.aside.max(0.7); } } }
            let goal; if w.aside > 0. { w.aside -= dt; w.slip = add(w.slip, w.flee, 5.2 * dt); w.fast += (5.2 - w.fast) * (dt * 8.).min(1.); goal = w.flee; } else {
                w.fast += (w.own - w.fast) * (dt * 3.).min(1.); let go = w.fast.min(1.9) * dt; let back = (1.1 * dt / len(w.slip).max(1e-6)).min(1.); w.slip = mulk(w.slip, 1. - back); let mut new = None;
                goal = match &mut w.way {
                    Way::Road { r, s, x, dir } => { *s += *dir * go; let long = roads.roads[*r as usize].long; let q = clamp(*s, 0., long); if let Some(l) = roads.lane(*r, q, 3, *x) { *x += clamp(l.mid - *x, -go * 0.6, go * 0.6); } let (p, t) = roads.beside(*r, q, *x + w.off); let t = mulk(t, *dir);
                        if *s != q { // the end of the pavement: on to another one that begins nearby, now and then across the street, or back
                            let end = (*dir > 0.) as u8; let c = |v: f64| (v / FIELD).floor() as i32; let mut near: Vec<(f64, (u32, u8, f64, V3))> = vec![]; for i in c(p[0] - 32.)..=c(p[0] + 32.) { for j in c(p[2] - 32.)..=c(p[2] + 32.) { for q in ends.get(&(i, j)).into_iter().flatten() { let d = len(sub(q.3, p)); if (q.0, q.1) != (*r, end) && d < 32. && (q.3[1] - p[1]).abs() < 4. { near.push((d, *q)); } } } }
                            near.sort_by(|a, b| a.0.total_cmp(&b.0)); let pick = if near.len() > 1 && rnd.next() < 0.35 { 1 + (rnd.next() * (near.len() - 1).min(3) as f64) as usize } else { 0 }; match near.get(pick.min(near.len().max(1) - 1)) { Some((_, n)) => new = Some(Way::Across { from: p, to: roads.beside(n.0, if n.1 == 0 { 0. } else { roads.roads[n.0 as usize].long }, n.2 + w.off).0, s: 0., next: (n.0, n.1, n.2) }), None => { *dir = -*dir; *s = q; } }
                        } t }
                    Way::Across { from, to, s, next } => { *s += go; let d = sub(*to, *from); let long = len(d); if *s >= long { let (r, e, x) = *next; new = Some(Way::Road { r, s: if e == 0 { 0.01 } else { roads.roads[r as usize].long - 0.01 }, x, dir: if e == 0 { 1. } else { -1. } }); } norm([d[0], 0., d[2] + 1e-9]) }
                }; if let Some(n) = new { w.way = n; }
            }
            let line = match &w.way { Way::Road { r, s, x, .. } => roads.beside(*r, *s, *x + w.off).0, Way::Across { from, to, s, .. } => { let d = sub(*to, *from); add(*from, d, clamp(*s / len(d).max(0.01), 0., 1.)) } };
            let p = add(line, w.slip, 1.); let h = land.ground(p[0], p[2], w.pos[1] + 1.2).map_or(w.pos[1], |g| g.h); let step = clamp(h - w.pos[1], -6. * dt, 2.5 * dt); let was = w.pos; w.pos = [p[0], if (h - w.pos[1]).abs() > 2. { h } else { w.pos[1] + step }, p[2]];
            let z = norm(add(w.z, goal, (dt * 7.).min(1.))); if len(z) > 0.5 { w.z = norm([z[0], 0., z[2]]); } let gone = len([w.pos[0] - was[0], 0., w.pos[2] - was[2]]).min(8. * dt); w.phase = (w.phase + gone / (4. * legs[w.look] * stride(w.fast).sin()) * std::f64::consts::TAU) % std::f64::consts::TAU; w.rest = 0.;
        }
    }
}
