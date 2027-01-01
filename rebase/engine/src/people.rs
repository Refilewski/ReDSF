//! People on the pavements. Their shapes, faces, clothes and simple skeletons of 16 bones come from Install/character_global.fchunk (docs/FORMATS.md, "People"); where they walk from the game's roads (lanes of the kind 3).
//! They walk, run, jump aside and stand with the game's own animations from the same file (moves.rs). As in the game nobody can be run over: they jump or run aside, but never through a wall, and shout.
use crate::{cars::Seat, collision::{overlap, Land}, damage::around, math::*, moves::{Clip, Frame, Gait, Steps, SCOLD}, pack::{f32_, from_half, root, u16_, u32_, Dds, Pack, Res}, png::Image, roads::{right, On, Roads}, smoke::Random, traffic::Thing};
use std::{collections::{HashMap, HashSet}, path::Path, sync::Arc};

/// Somebody as he is in the file. verts: position, normal, uv, two bones and the share of the first one. bones: the one it hangs on and the place of the joint, standing
pub struct Figure { pub verts: Vec<([f32; 3], [f32; 3], [f32; 2], [u8; 2], u8)>, pub tris: Vec<u32>, pub skin: Image, pub bones: Vec<(i32, V3)>, /* how he walks: only the people on the street have it */ pub gait: Option<Arc<Gait>>, /* the hands of the joints 4 and 7 */ pub hands: [Hand; 2], /* what is heard when he has to run: an event of the bank Pedestrian */ pub cry: u32, /* a person of the story: all his bones, and for each of them the nearest that the rays know */ pub story: Option<Arc<Story>>, /* how far the sole is under the ankle, the toes ahead of it, and the top of the head over the neck */ pub fit: [f64; 3] }
/// frame: his skeleton. near: for the rays a figure has 16 stiff pieces, not 60. row: his place in the game's list of people. idle: what he does in a car when the scene says nothing: at the wheel, and on another seat
pub struct Story { pub row: usize, pub frame: Frame, pub near: Vec<u8>, pub idle: [Option<Arc<Clip>>; 2], /* a bird: what it does by itself */ pub graph: Option<crate::moves::Graph> }
fn fit(verts: &[([f32; 3], [f32; 3], [f32; 2], [u8; 2], u8)], bones: &[(i32, V3)]) -> [f64; 3] { verts.iter().fold([0.; 3], |a: [f64; 3], v| { let k = v.3[(v.4 < 128) as usize] as usize; let d = sub(v.0.map(|x| x as f64), bones[k.min(15)].1); match k { 12 | 15 => [a[0].max(-d[1]), a[1].max(d[2]), a[2]], HEAD | 9 => [a[0], a[1], a[2].max(v.0[1] as f64 - bones[HEAD].1[1])], _ => a } }) }
/// A hand of the standing figure: where the fingers point, where the thumb is, which way the palm looks, and how far from the wrist the fingers begin
#[derive(Clone, Copy)] pub struct Hand { f: V3, a: V3, n: V3, palm: f64 }
impl Hand {
    pub fn plain() -> Hand { Hand { f: [0., -1., 0.], a: [0., 0., 1.], n: [1., 0., 0.], palm: 0.085 } }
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
        let (skin, stride, data, ix, q) = worn(&s, top)?; let q = &q; if stride != 24 { return Err(format!("points of {stride} bytes")); }
        let (base, first, count) = (u32_(q, 0x20) as usize, u32_(q, 0x38) as usize, u32_(q, 0x3C) as usize); let (mut verts, mut tris) = (vec![], vec![]); let mut new: HashMap<usize, u32> = HashMap::new();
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
        let fit = fit(&verts, &bones); return Ok(Figure { story: None, cry: 0, fit, verts, tris, skin, bones, gait: None, hands });
    } Err("he is not in Challenges.sp".into()) }) }
/// The row of the list of people (PDMD) with the first of the story, Tanner. The scenes count the people in their cars from him on
pub const TANNER: usize = 73;
/// The raven of the cutscenes, which stands in no list of people: a row of ours, beyond theirs
pub const RAVEN: usize = 1000;
/// Which row a name of a scene means (the texts of 0xF311A0; the clones of the street are the same figures)
pub fn row(name: &str, list: &[(String, usize)]) -> Option<usize> {
    let n = name.split_whitespace().next()?; let n = n.split("_Clone").next()?; if let Some(r) = list.iter().find(|r| r.0 == n) { return Some(r.1); }
    if n == "RavenHigh_Perched" { return Some(RAVEN); } let k = |from: usize| n[1..].parse::<usize>().ok().filter(|k| (1..=9).contains(k)).map(|k| from + k - 1);
    match n { "convict_02" => Some(41), "FWt2069" => Some(186), "FWt2070" => Some(187), "spook1" => Some(189), "spook2" => Some(190), "f8" => Some(36), "f9" => Some(38), _ if n.starts_with('f') => k(0).filter(|r| *r < 7), _ if n.starts_with('m') => k(7).filter(|r| *r < 15), _ => None }
}
/// Names and rows of everybody in the list
pub fn rows(game: &Path) -> Res<Vec<(String, usize)>> { let s = Pack::open(&game.join("Install/character_global.fchunk"))?; let l = root(&s)?.iter().find(|e| e.is("PCKG")).ok_or("no characters")?.down(&s, &["NONR", "PDMD"])?.read(&s)?.into_owned(); Ok(l[u32_(&l, 0) as usize..].chunks_exact(72).take(191).enumerate().skip(TANNER).map(|(i, r)| (crate::pack::text(&r[..24]).to_string(), i)).filter(|r| !r.0.is_empty()).collect()) }
/// People of the story as they are in the game, with all their bones: their shapes in Challenges.sp, their skeletons in character_global. rows: which of the list. Who cannot be read is left out
pub fn story(game: &Path, rows: &[usize]) -> Res<Vec<Figure>> { crate::pack::guarded("People of the story", || {
    let s = Pack::open(&game.join("Install/character_global.fchunk"))?; let nonr = root(&s)?.iter().find(|e| e.is("PCKG")).ok_or("no characters")?.down(&s, &["NONR"])?; let list = nonr.down(&s, &["PDMD"])?.read(&s)?.into_owned(); let u = nonr.down(&s, &["UPCB"])?.read(&s)?.into_owned(); let moves = nonr.down(&s, &["AGRA"])?.read(&s)?.into_owned();
    // both skeletons of the story, and what their people do in a car
    let mut kinds = vec![]; for name in ["skel_gm", "skel_gf"] { let a = crate::pack::find(&u, format!("{name}\0").as_bytes(), 0).ok_or("no skeleton")?; let hang = hung(&u, name, 60)?; let mut all = Clip::fitting(&moves, &hang, 2); let idle = ["car_idle", "Idle_Stationary"].map(|n| all.iter().position(|c| c.0 == n).map(|i| Arc::new(all.swap_remove(i).1))); kinds.push((u[a + 0x28..a + 0x2C].to_vec(), joints(&u, name, 60)?, hang, idle)); }
    let mut want: Vec<(usize, &[u8])> = vec![]; let first = u32_(&list, 0) as usize; for r in rows { if let Some(l) = list.get(first + r * 72..first + r * 72 + 72) { want.push((*r, l)); } }
    let people = Pack::open(&game.join("Install/Challenges.sp"))?; let (s0, s) = (s, people); let mut out = vec![]; for top in root(&s)?.iter().filter(|e| e.is("CHAR")) {
        let m = top.down(&s, &["NONR", "MODL"])?.read(&s)?.into_owned(); let Some(&(row, l)) = want.iter().find(|w| m.get(0x50..0x58) == Some(&w.1[24..32])) else { continue }; let Some((_, named, hang, idle)) = kinds.iter().find(|k| k.0 == l[32..36]) else { continue }; let (skin, stride, data, ix, q) = worn(&s, top)?;
        if stride != 24 { return Err(format!("points of {stride} bytes")); } let (base, first, count) = (u32_(&q, 0x20) as usize, u32_(&q, 0x38) as usize, u32_(&q, 0x3C) as usize); let (verts, tris) = pinned(&data, &ix, (base, first, count), 59)?;
        let mut near: Vec<u8> = vec![]; for (i, (n, up, _)) in named.iter().enumerate() { let own = BIG.contains(&n.as_str()); near.push(if own { i as u8 } else { usize::try_from(*up).ok().and_then(|u| near.get(u).copied()).unwrap_or(0) }); }
        out.push(Figure { story: Some(Arc::new(Story { row, frame: Frame::new(hang), near, idle: idle.clone(), graph: None })), cry: 0, fit: [0.; 3], verts, tris, skin, bones: named.iter().map(|j| (j.1, j.2)).collect(), gait: None, hands: [Hand { f: [0., -1., 0.], a: [0., 0., 1.], n: [1., 0., 0.], palm: 0.085 }; 2] });
    } if rows.contains(&RAVEN) { match bird(&s0) { Ok(f) => out.push(f), Err(e) => crate::log!("the raven: {e}") } } Ok(out) }) }
type Pinned = (Vec<([f32; 3], [f32; 3], [f32; 2], [u8; 2], u8)>, Vec<u32>);
/// Points of 24 bytes that hang on up to four bones. last: the highest number of a bone
fn pinned(data: &[u8], ix: &[u8], (base, first, count): (usize, usize, usize), last: u8) -> Res<Pinned> {
    let (mut verts, mut tris) = (vec![], vec![]); let mut new: HashMap<usize, u32> = HashMap::new(); if (first + count) * 2 > ix.len() { return Err("points without an order".into()); }
    for i in first..first + count { let v = base + u16_(ix, i * 2) as usize; let o = v * 24; if o + 24 > data.len() { return Err("a point is missing".into()); } let k = *new.entry(v).or_insert_with(|| { let h = |k: usize| from_half(u16_(data, o + 2 * k)); let mut w: Vec<(u8, u32)> = vec![]; for b in 0..4 { let (k, m) = (data[o + 16 + b].min(last), data[o + 20 + b] as u32); match w.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 += m, None => w.push((k, m)) } }
        // the shader mixes two bones, the file has four: the two strongest
        w.sort_by_key(|x| std::cmp::Reverse(x.1)); let (a, b) = (w[0], w.get(1).copied().unwrap_or(w[0])); verts.push(([h(0), h(1), h(2)], [h(4), h(5), h(6)], [h(3), h(7)], [a.0, b.0], (a.1 * 255 / (a.1 + if a.0 == b.0 { 0 } else { b.1 }).max(1)) as u8)); verts.len() as u32 - 1 }); tris.push(k); }
    Ok((verts, tris))
}
/// The bones that move large parts of a body
const BIG: [&str; 16] = ["Hips", "Spine1", "Spine2", "RightArm", "RightForearm", "RightHand", "LeftArm", "LeftForearm", "LeftHand", "Neck", "LeftUpleg", "LeftLeg", "LeftFoot", "RightUpleg", "RightLeg", "RightFoot"];
/// The raven that sits, `RavenHigh_Perched`: which shape, skeleton and graph stands in the program (0xDA86E0, record 195 of 0xF31720). Everything lies in character_global
fn bird(s: &Pack) -> Res<Figure> {
    const SHAPE: [u8; 8] = [0x00, 0x12, 0x51, 0x8C, 0x56, 0xB0, 0xA6, 0x26]; const BONES: usize = 59; const LARGE: [&str; 15] = ["Raven_Hip_ROOT", "RvnA_R_Wing_upper", "RvnA_R_Wing_lower", "RvnA_R_finger01_02", "RvnA_R_finger04_2", "RvnA_Spine_lower", "RvnA_L_Wing_upper", "RvnA_L_Wing_lower", "RvnA_L_finger01_02", "RvnA_L_finger04_02", "RvnA_Neck", "RvnA_R_leg_Upper", "RvnA_R_leg_Lower", "RvnA_L_leg_Upper", "RvnA_L_leg_Lower"];
    let top = *root(s)?.iter().find(|e| e.is("PCKG")).ok_or("no characters")?; let nonr = top.down(s, &["NONR"])?; let m = nonr.down(s, &["MODL"])?.read(s)?.into_owned(); let r = (0..u32_(&m, 0) as usize).map(|p| 0x10 + p * 0x60).find(|r| m.get(r + 0x40..r + 0x48) == Some(&SHAPE[..])).ok_or("no shape")?;
    // the finest of its three levels is 4, as with the people
    let at = u32_(&m, r + 0x4C) as usize; let l = (0..u32_(&m, r + 0x48) as usize).map(|k| at + k * 16).find(|o| u32_(&m, *o) == 4).ok_or("no level")?; let l = u32_(&m, l + 8) as usize; let piece = m.get(l..l + 8).ok_or("no piece")?.to_vec();
    let mut all = vec![]; for d in top.down(s, &["MDXN"])?.kids(s)? { all.extend(d.kids(s)?); } let find = |tag: &str, head: &str, id: &[u8]| -> Res<(crate::pack::Entry, Vec<u8>)> { for e in all.iter().filter(|e| e.is(tag)) { let h = e.down(s, &[head])?.read(s)?.into_owned(); if h.get(..8) == Some(id) { return Ok((*e, h)); } } Err(format!("no {tag}")) };
    let q = find("SBMC", "SBBH", &piece)?.1; let (e, h) = find("VXCK", "VXHD", &q[16..24])?; if u32_(&h, 12) != 24 { return Err("points of another size".into()); } let data = e.down(s, &["VXDT"])?.read(s)?.into_owned(); let ix = find("IXCK", "IXHD", &q[0x30..0x38])?.0.down(s, &["IXDT"])?.read(s)?.into_owned();
    let mut skin = None; find("MACO", "MAHE", &q[8..16])?.0.walk(s, "MARP", &mut |p| { let b = p.read(s)?; if crate::pack::text(&b[..32]) == "g_texDiffuseMap" && u32_(&b, 48) == 9 { skin = Some(b[32..40].to_vec()); } Ok(()) })?; let skin = Dds { bytes: find("TEXC", "UIDC", &skin.ok_or("no picture")?)?.0.down(s, &["DXTC"])?.read(s)?.into_owned() }.rgba()?;
    let (verts, tris) = pinned(&data, &ix, (u32_(&q, 0x20) as usize, u32_(&q, 0x38) as usize, u32_(&q, 0x3C) as usize), BONES as u8 - 1)?; let u = nonr.down(s, &["UPCB"])?.read(s)?.into_owned(); let name = "ravenh_skeleton"; let a = crate::pack::find(&u, b"ravenh_skeleton\0", 0).ok_or("no skeleton")?; let named = joints(&u, name, BONES)?;
    let mut near: Vec<u8> = vec![]; for (i, (n, up, _)) in named.iter().enumerate() { near.push(if LARGE.contains(&n.as_str()) { i as u8 } else { usize::try_from(*up).ok().and_then(|u| near.get(u).copied()).unwrap_or(0) }); }
    let graph = crate::moves::Graph::read(&nonr.down(s, &["AGRA"])?.read(s)?, "Perched", u32_(&u, a + 0x28))?;
    Ok(Figure { story: Some(Arc::new(Story { row: RAVEN, frame: Frame::new(&hung(&u, name, BONES)?), near, idle: [None, None], graph: Some(graph) })), cry: 0, fit: [0.; 3], verts, tris, skin, bones: named.iter().map(|j| (j.1, j.2)).collect(), gait: None, hands: [Hand { f: [0., -1., 0.], a: [0., 0., 1.], n: [1., 0., 0.], palm: 0.085 }; 2] })
}
/// Clothes, size of a point, points, their order and the largest piece of somebody in Challenges.sp
type Worn = (Image, usize, Vec<u8>, Vec<u8>, Vec<u8>);
fn worn(s: &Pack, top: &crate::pack::Entry) -> Res<Worn> {
    let (mut skin, mut points, mut order, mut subs) = (None, None, None, vec![]); for d in top.down(s, &["MDXN"])?.kids(s)? { for e in d.kids(s)? {
        if e.is("TEXC") { skin = Some(Dds { bytes: e.down(s, &["DXTC"])?.read(s)?.into_owned() }.rgba()?); } else if e.is("VXCK") { points = Some((u32_(&e.down(s, &["VXHD"])?.read(s)?, 12) as usize, e.down(s, &["VXDT"])?.read(s)?.into_owned())); }
        else if e.is("IXCK") { order = Some(e.down(s, &["IXDT"])?.read(s)?.into_owned()); } else if e.is("SBMC") { subs.push(e.down(s, &["SBBH"])?.read(s)?.into_owned()); } } }
    let (Some(skin), Some((stride, data)), Some(ix)) = (skin, points, order) else { return Err("a part of him is missing".into()) }; Ok((skin, stride, data, ix, subs.into_iter().max_by_key(|q| u32_(q, 0x3C)).ok_or("no pieces")?))
}
/// The bones as the file has them: the parent, then turn and place seen from it
fn hung(u: &[u8], name: &str, n: usize) -> Res<Vec<(i32, [f64; 4], V3)>> { let a = crate::pack::find(u, format!("{name}\0").as_bytes(), 0).ok_or("no skeleton")?; Ok((0..n).map(|i| { let o = a + 0x30 + i * 0x70; (u32_(u, o + 0x24) as i32, [0, 4, 8, 12].map(|k| f32_(u, o + 0x30 + k) as f64), [0, 4, 8].map(|k| f32_(u, o + 0x40 + k) as f64)) }).collect()) }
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
    let u = nonr.down(&s, &["UPCB"])?.read(&s)?.into_owned(); let mut bones: HashMap<[u8; 4], (Vec<(i32, V3)>, Vec<Arc<Gait>>)> = HashMap::new(); let moves = nonr.down(&s, &["AGRA"])?.read(&s)?.into_owned();
    for name in ["skel_if", "skel_im"] {
        let a = crate::pack::find(&u, format!("{name}\0").as_bytes(), 0).ok_or("no skeleton")?; let hang = hung(&u, name, 16)?; let more = Arc::new(crate::moves::Clip::all(&moves, &hang)); let gaits = (0..3).map(|k| Gait::new(&moves, &hang, name == "skel_if", k, more.clone()).map(Arc::new)).collect::<Res<Vec<_>>>()?; bones.insert(u[a + 0x28..a + 0x2C].try_into().unwrap(), (joints(&u, name, 16)?.into_iter().map(|q| (q.1, q.2)).collect(), gaits));
    }
    let list = nonr.down(&s, &["PDMD"])?.read(&s)?.into_owned(); let (n, mut out) = (list.len().min(u32_(&list, 8) as usize), vec![]); let mut at = u32_(&list, 0) as usize;
    while at + 72 <= n && out.len() < most {
        let r = &list[at..at + 72]; at += 72; let (Some(parts), Some((b, gaits))) = (shapes.get(&id(r, 24)), bones.get(&r[32..36])) else { continue }; let palette = pictures.get(&id(r, 48)); let row = (f32_(r, 56) * 2048.) as usize; let (mut verts, mut tris) = (vec![], vec![]); let mut cloth = None;
        for p in parts { let q = subs.get(p).ok_or("a piece is missing")?; let (stride, data) = pools.get(&id(q, 16)).ok_or("no points")?; if *stride != 20 { continue; } let ix = index.get(&id(q, 0x30)).ok_or("no order of points")?; let (base, first, count) = (u32_(q, 0x20) as usize, u32_(q, 0x38) as usize, u32_(q, 0x3C) as usize); cloth = Some(id(q, 8)); let mut new: HashMap<usize, u32> = HashMap::new();
            for i in first..first + count { let v = base + u16_(ix, i * 2) as usize; let o = v * stride; let k = *new.entry(v).or_insert_with(|| { let h = |k: usize| from_half(u16_(data, o + 2 * k)); verts.push(([h(0), h(1), h(2)], [h(4), h(5), h(6)], [h(3), h(7)], [data[o + 16].min(15), data[o + 17].min(15)], data[o + 18])); verts.len() as u32 - 1 }); tris.push(k); } }
        let Some(cloth) = cloth.filter(|_| !tris.is_empty()) else { continue }; if !atlases.contains_key(&cloth) { let Ok(a) = atlas(cloth) else { continue }; atlases.insert(cloth, a); } let a = &atlases[&cloth];
        // a sixteenth of the sheet is his, and some have the head of somebody else, from another field: all fields he uses, and what lies between them. The alpha says which of the 16 colours of his row of the palette goes over it
        let mut used = [[0; 4]; 4]; let at_ = |x: f32| (x.rem_euclid(1.) * 4.) as usize & 3; for v in &verts { used[at_(v.2[1])][at_(v.2[0])] += 1; } let (mut lo, mut hi) = ([3; 2], [0; 2]); for (y, r) in used.iter().enumerate() { for (x, n) in r.iter().enumerate() { if *n > 2 { lo = [lo[0].min(x), lo[1].min(y)]; hi = [hi[0].max(x), hi[1].max(y)]; } } }
        let many = [0, 1].map(|k| (hi[k] + 1).saturating_sub(lo[k]).max(1)); let (w, h) = (a.w / 4 * many[0], a.h / 4 * many[1]); let mut px = Vec::with_capacity(w * h * 4);
        for y in 0..h { for x in 0..w { let o = ((lo[1] * a.h / 4 + y) * a.w + lo[0] * a.w / 4 + x) * 4; let q = &a.px[o..o + 4]; let tint = palette.and_then(|p| p.get(128 + (row * 128 + q[3] as usize / 2) * 4..)).filter(|t| t.len() > 3).map_or([255; 3], |t| [t[2], t[1], t[0]]); px.extend([0, 1, 2].map(|k| (q[k] as u32 * tint[k] as u32 / 255) as u8)); px.push(0); } } // the alpha is how much he shines: the shader of the people on the street has no highlight at all
        for v in &mut verts { for k in 0..2 { v.2[k] = ((v.2[k].rem_euclid(1.) * 4. - lo[k] as f32) / many[k] as f32).clamp(0.002, 0.998); } } let hands = [4, 7].map(|k: usize| Hand::new(b[k].1[0] > 0., sub(b[k].1, b[k - 1].1), [0., 0., 1.], 0.085)); out.push(Figure { story: None, cry: u32_(r, 64), fit: fit(&verts, b), verts, tris, skin: Image { w, h, px }, bones: b.clone(), gait: Some(gaits[out.len() % 3].clone()), hands });
    }
    if out.is_empty() { return Err("nobody in the file".into()); } Ok(out)
}

/// How the bones stand: for each a matrix from the standing figure to the city. at: the ground under it, phase: of the two steps, fast: m/s
pub fn pose(f: &Figure, at: V3, z: V3, phase: f64, fast: f64, time: f64) -> Vec<M4> { acting(f, at, z, phase, fast, time, None) }
/// Somebody of the crowd as he is now
pub fn stands(f: &Figure, w: &Walker, time: f64) -> Vec<M4> { acting(f, w.pos, w.z, w.phase, w.fast, time + w.id as f64, w.act.as_ref().map(|a| (a.k, a.t))) }
fn acting(f: &Figure, at: V3, z: V3, phase: f64, fast: f64, time: f64, act: Option<(usize, f64)>) -> Vec<M4> {
    let body = matrix(norm(cross([0., 1., 0.], z)), [0., 1., 0.], z, at); match &f.gait { Some(g) => g.acting(phase, fast, time, act).iter().map(|m| mul(&body, m)).collect(), None => vec![body; 16] }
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
/// On the way: along a road on one side, or straight to a corner nearby
#[derive(Clone)] enum Way { Road { r: u32, s: f64, x: f64, dir: f64 }, Across { from: V3, to: V3, s: f64, next: (u32, u8, f64) }, /* the game's own way around a corner or over a crossing */ Link { k: usize, s: f64, dir: f64 } }
impl Way { fn at(&self, roads: &Roads, off: f64) -> V3 { match self { Way::Road { r, s, x, .. } => roads.beside(*r, *s, *x + off).0, Way::Across { from, to, s, .. } => { let d = sub(*to, *from); add(*from, d, clamp(*s / len(d).max(0.01), 0., 1.)) } Way::Link { k, s, .. } => { let (p, t) = bent(&roads.links[*k].line, *s); add(p, right(t), off) } } }
    /// Which way he walks there
    fn along(&self, roads: &Roads) -> V3 { match self { Way::Road { r, s, dir, .. } => mulk(roads.at(*r, *s).1, *dir), Way::Across { from, to, .. } => sub(*to, *from), Way::Link { k, s, dir } => mulk(bent(&roads.links[*k].line, *s).1, *dir) } } }
/// So many metres along a line of points: the place and the direction
fn bent(line: &[V3], s: f64) -> (V3, V3) { let mut left = s.max(0.); for (i, l) in line.windows(2).enumerate() { let d = sub(l[1], l[0]); let n = len(d); if left <= n || i + 2 == line.len() { return (add(l[0], d, (left / n.max(1e-6)).min(1.)), mulk(d, 1. / n.max(1e-6))); } left -= n; } ([0.; 3], [0., 0., 1.]) }
/// One of the game's animations that takes the whole figure along. k: which (moves.rs), t: its seconds, rate: how fast it goes, z: where he looked at its beginning, was: how far it has taken him
#[derive(Clone)] struct Act { k: usize, t: f64, rate: f64, z: V3, was: V3 }
/// aside: runs away for so many seconds, that way (flee); think: until he looks again where to; upset: has just got away from the player; said: before he shouts again; stuck: how long something has been in his way
#[derive(Clone)] pub struct Walker { pub id: u64, pub look: usize, way: Way, pub pos: V3, pub z: V3, pub fast: f64, pub phase: f64, own: f64, off: f64, slip: V3, act: Option<Act>, aside: f64, flee: V3, think: f64, upset: bool, said: f64, stuck: f64, /* goes past somebody: for so many seconds still, on which side of him */ past: (f64, f64), /* goes round a car that stands or creeps: for so many seconds still, 1 to the right of his way, -1 to the left */ round: (f64, f64) }
impl Walker {
    pub fn pavement_bin(&self) -> Option<(u32, bool, i32)> {
        match self.way { Way::Road { r, s, x, .. } => Some((r, x >= 0., (s / 10.).floor() as i32)), _ => None }
    }
    /// For the takes (take.rs)
    pub fn write(&self, o: &mut crate::take::Put) { o.id(self.id); o.n(self.look as f64); o.p(self.pos); o.v(self.z); o.n(self.fast); o.n(self.phase); }
    pub fn read(r: &mut crate::take::Get) -> Walker { Walker { round: (0., 0.), id: r.id(), look: r.n() as usize, way: Way::Road { r: 0, s: 0., x: 0., dir: 1. }, pos: r.p(), z: r.v(), fast: r.n(), phase: r.n(), own: 1., off: 0., slip: [0.; 3], act: None, aside: 0., flee: [0.; 3], think: 0., upset: false, said: 0., stuck: 0., past: (0., 1.) } }
    /// Somebody in a film (cast.rs), put there anew for every picture
    pub fn acts(id: u64, look: usize, y: f64, s: &crate::cast::Stand) -> Walker { let z = [s.way.sin(), 0., s.way.cos()]; Walker { round: (0., 0.), id, look, way: Way::Road { r: 0, s: 0., x: 0., dir: 1. }, pos: [s.x, y, s.z], z, fast: s.fast, phase: s.phase, own: 1., off: 0., slip: [0.; 3], act: s.act.map(|(k, t)| Act { k, t, rate: 1., z, was: [0.; 3] }), aside: 0., flee: [0.; 3], think: 0., upset: false, said: 0., stuck: 0., past: (0., 1.) } }
    pub fn between(&self, next: &Walker, part: f64) -> Walker { let mut w = self.clone(); if len(sub(next.pos, self.pos)) > 3. { return w; } w.pos = ease(self.pos, next.pos, part); w.z = norm(ease(self.z, next.z, part)); w.fast = mix(self.fast, next.fast, part); w.phase += (next.phase - self.phase).rem_euclid(std::f64::consts::TAU) * part; w }
}
/// How full the pavements are at a place: a grid of 32 x 32 over the city in ninths, 0xF07B30 in the player's own Driver.exe
pub struct Density(Vec<u8>); /// More than that the game never had: 209 at the most in eleven places
pub const FULL: usize = 250;
impl Density {
    pub fn read(game: &Path) -> Res<Density> { let l = crate::props::table(game, 0xF07B30, 1024)?; if l.iter().any(|v| *v > 9) || l.iter().all(|v| *v == 0) { return Err("Driver.exe is not the version 1.04 whose list of densities we know".into()); } Ok(Density(l)) }
    /// 0x55E960: squares of 512 m from the corner -7424, 7424 on, z backwards, blended from middle to middle
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let part = |g: f64| { let low = (g - 0.5).floor().clamp(0., 31.); (low as usize, (g + 0.5).floor().clamp(0., 31.) as usize, (g - low - 0.5).clamp(0., 1.)) };
        let ((a, b, u), (c, d, v)) = (part((x + 7424.) / 512.), part((7424. - z) / 512.)); let cell = |x: usize, z: usize| self.0[z * 32 + x] as f64 / 9.;
        mix(mix(cell(a, c), cell(b, c), u), mix(cell(a, d), cell(b, d), u), v)
    }
}
/// The game caps the multiplied density at one. An optional share above one raises the cap.
fn density_share(density: f64, share: f64) -> f64 { (density * share).clamp(0., share.max(1.)) }
pub struct Crowd { pub all: Vec<Walker>, /// As in Traffic
    pub hub: Option<V3>, pub most: usize, /* against the game's number */ share: f64, /* seconds until the next top-up (0x55E960: every 1.5 s, measured) */ wait: f64, /* who shouts, where, and the event; the sound takes them away */ pub cries: Vec<(u64, V3, u32)>, looks: usize, gaits: Vec<Steps>, moves: Vec<Option<Arc<Gait>>>, voices: Vec<u32>, next: u64, rnd: Random, pub time: f64, /* the middle when nobody flies about, see ahead */ pub gaze: Option<V3>, active: HashSet<usize>, long: f64, area: Option<(V3, f64)>, dense: Option<Density>, ends: HashMap<(i32, i32), Vec<(u32, u8, f64, V3)>> }
const FIELD: f64 = 40.;
/// How thick somebody is, m; how fast he runs, m/s; how many seconds ahead he sees a car
// Approximate personal space from the crowd check. The original threshold is unknown.
const SPACE: f64 = 0.6;
/// So far beside his line somebody steps to let others pass, m
const WIDE: f64 = 0.55;
const BODY: f64 = 0.28; const RUN: f64 = 5.2; const AHEAD: f64 = 1.5;
/// d, given as seen by somebody who looks along z, in the city
fn turned(z: V3, d: V3) -> V3 { add(mulk(norm(cross([0., 1., 0.], z)), d[0]), z, d[2]) }
/// Does somebody who stands at p touch a wall, a house or an edge there: the way out of it. to: where he is going, r: how much room he needs
fn touch(land: &dyn Land, p: V3, to: V3, r: f64) -> Option<V3> {
    let (floor, roof) = (p[1] + 0.4, p[1] + 1.7); let own = [[-r, -r], [r, -r], [r, r], [-r, r]].map(|q| [p[0] + q[0], p[2] + q[1]]);
    for b in land.solids(p[0], p[2], r + 0.1) { if b.hi < floor || b.lo > roof { continue; } if let Some(o) = overlap(&own, &b.hull) { if b.blocks(o.at[0], o.at[1], floor, roof) { return Some([o.n[0], 0., o.n[1]]); } } }
    let side = right(to); for q in [p, add(p, to, r), add(p, side, r), add(p, side, -r)] { if let Some(w) = land.wall(q[0], p[1] + 0.8, q[2]).filter(|w| w.solid || w.depth < 1.2) { return Some(w.n); } if len(to) < 0.5 { break; } }
    // no ground, or a step that nobody takes
    let q = add(p, to, r); if land.known(p[0], p[2]) && land.ground(q[0], q[2], p[1] + 1.).is_none_or(|g| g.h < p[1] - 1.) { return Some(mulk(to, -1.)); } None
}
/// How far somebody can go that way, up to `far` metres
fn free(land: &dyn Land, p: V3, d: V3, far: f64) -> f64 { let (mut p, mut l) = (p, 0.); while l < far { let k = (far - l).min(0.15); let q = add(p, d, k); if touch(land, q, d, BODY).is_some_and(|n| dot(n, d) < 0.) { return l; } p = [q[0], land.ground(q[0], q[2], p[1] + 1.).map_or(p[1], |g| g.h), q[2]]; l += k; } far }
/// A car that stands or creeps, as the game sees it up to 3 m/s (0x57B1E0): its box and 0.75 m more. Whoever comes near walks round its corners
const CREEP: f64 = 2.5; const ROUND: f64 = 0.5; const MARGIN: f64 = 0.75;
/// From the nearest point of the car's box to p: which way, and how far (below 0: inside)
fn beside(c: &Thing, p: V3) -> (V3, f64) {
    let (z, r) = (norm([c.z[0], 0., c.z[2]]), right(c.z)); let q = sub(p, c.at); let (a, b) = (dot(q, z), dot(q, r)); let (da, db) = (a.abs() - c.long, b.abs() - c.wide); let (sa, sb) = (if a < 0. { -1. } else { 1. }, if b < 0. { -1. } else { 1. });
    if da <= 0. && db <= 0. { return if da > db { (mulk(z, sa), da) } else { (mulk(r, sb), db) }; } let (a, b) = (da.max(0.), db.max(0.)); let l = a.hypot(b); (add(mulk(z, sa * a / l), r, sb * b / l), l)
}
/// Does a way from p along d lead into the box within so many metres, with `more` around it
fn runs_into(c: &Thing, p: V3, d: V3, far: f64, more: f64) -> bool { (0..=(far / 0.2) as usize).any(|k| { let (n, l) = beside(c, add(p, d, k as f64 * 0.2)); l < more && dot(n, d) < -0.02 }) }
/// The next step of somebody whose way (along t) leads past such a car. side: 1 to the right of it, -1 to the left. back: where his line is, seen from him. None: the car is not in his way
fn skirt(c: &Thing, p: V3, t: V3, back: V3, side: f64) -> Option<V3> {
    if runs_into(c, p, t, 1.6, ROUND - 0.05) { let (n, l) = beside(c, p); if l > MARGIN { let to = norm(add(t, right(t), side * 0.8)); return Some(if runs_into(c, p, to, 0.6, ROUND - 0.05) { mulk(right(t), side) } else { to }); } let e = [n[2], 0., -n[0]]; let e = if dot(e, right(t)) * side + dot(e, t) * 0.01 >= 0. { e } else { mulk(e, -1.) }; return Some(norm(add(e, n, (ROUND - l) * 3.))); }
    let far = len(back); (far > 0.1 && runs_into(c, p, mulk(back, 1. / far), far, ROUND - 0.05)).then(|| { let (n, l) = beside(c, p); norm(add(t, n, (ROUND - l).max(0.) * 3.)) })
}
/// Goes there, and along a wall that is in the way
fn glide(land: &dyn Land, p: V3, d: V3) -> V3 {
    let l = d[0].hypot(d[2]); if l < 1e-6 { return p; } let n = (l / 0.12).ceil(); let d = [d[0] / n, 0., d[2] / n]; let mut p = p;
    for _ in 0..n as usize { let hit = |d: V3| { let z = norm(d); touch(land, add(p, d, 1.), z, BODY).filter(|n| dot(*n, z) < -1e-3) }; match hit(d) { None => p = add(p, d, 1.), Some(n) => { let e = add(d, n, -dot(d, n)); if len(e) < 1e-6 || hit(e).is_some() { break; } p = add(p, e, 1.); } } } p
}
impl Crowd {
    pub fn new(roads: &Roads, folk: &[&Figure], most: usize, dense: Option<Density>) -> Crowd {
        let mut ends: HashMap<(i32, i32), Vec<(u32, u8, f64, V3)>> = HashMap::new(); for r in 0..roads.roads.len() as u32 { for e in 0..2u8 { let s = if e == 0 { 0. } else { roads.roads[r as usize].long }; for l in roads.lanes(r, s).iter().filter(|l| l.way == 3) { let p = roads.beside(r, s, l.mid).0; ends.entry(((p[0] / FIELD).floor() as i32, (p[2] / FIELD).floor() as i32)).or_default().push((r, e, l.mid, p)); } } }
        Crowd { all: vec![], hub: None, most, share: 1., wait: 0., cries: vec![], moves: folk.iter().map(|f| f.gait.clone()).collect(), voices: folk.iter().map(|f| f.cry).collect(), looks: folk.len(), gaits: folk.iter().map(|f| f.gait.as_ref().map_or(Steps { pace: 1.3, walk: 1.5, run: 3. }, |g| g.steps())).collect(), next: 1 << 20, rnd: Random(0x2545F4914F6CDD1D), time: 0., gaze: None, active: HashSet::new(), long: 0., area: None, dense, ends }
    }
    pub fn things(&self) -> Vec<Thing> { self.all.iter().map(|w| Thing { at: add(w.pos, [0., 0.5, 0.], 1.), long: 0.35, wide: 0.35, z: w.z, vel: mulk(w.z, w.fast) }).collect() }
    pub fn fill(&mut self, roads: &Roads, land: &dyn Land, me: Thing) { self.area = None; self.gaze = None; self.active.clear(); self.all.clear(); self.reach(roads, land, me); }
    /// The middle of the streets that are filled: 82.5 m ahead of the camera, level (0x55E2B0, 110 * 0.75); measured 76.9 m ahead of a standing car
    pub fn ahead(eye: V3, dir: V3) -> V3 { let l = dir[0].hypot(dir[2]); if l < 0.01 { eye } else { [eye[0] + dir[0] / l * 82.5, eye[1], eye[2] + dir[2] / l * 82.5] } }
    /// Another share of the game's number: the streets are filled anew
    pub fn thin(&mut self, share: f64) { if self.share != share { self.share = share; self.area = None; self.active.clear(); self.all.clear(); } }
    /// Square metres of pavement in reach, 3.75 m wide as the original counts them
    pub fn pavement(&self) -> f64 { self.long * 3.75 }
    fn middle(&self, me: &Thing) -> V3 { self.hub.or(self.gaze).unwrap_or_else(|| Crowd::ahead(add(me.at, me.z, -5.6), me.z)) }
    /// Which pieces of pavement are in reach (0x56C2D0: 110 m to their nearest point, height does not count), and people at once on those that were not a moment ago, evenly along them (0x56CB80, 0x56B810)
    fn reach(&mut self, roads: &Roads, land: &dyn Land, me: Thing) {
        let hub = self.middle(&me); if self.area.is_some_and(|(p, _)| (p[0] - hub[0]).hypot(p[2] - hub[2]) < 5.) || self.looks == 0 { return; }
        let full = density_share(self.dense.as_ref().map_or(1., |d| d.at(hub[0], hub[2])), self.share) * 0.063 * 3.75;
        let (mut now, mut long, mut rest, mut fresh) = (HashSet::new(), 0., 0., vec![]);
        // only of roads whose middle line comes as near (0x56BB80)
        let mut close: HashMap<u32, bool> = HashMap::new(); for (r, s) in roads.around(hub[0], hub[2], 125.) { let near = close.entry(r).or_default(); if !*near { let p = roads.at(r, clamp(roads.along(r, s, [hub[0], roads.at(r, s).0[1], hub[2]]).0, 0., roads.roads[r as usize].long)).0; *near = (p[0] - hub[0]).hypot(p[2] - hub[2]) < 110.; } }
        for (i, l) in roads.slabs.iter().enumerate() {
            if !l.of.iter().any(|r| close.get(r) == Some(&true)) { continue; }
            if (l.a[0] - hub[0]).abs().min((l.b[0] - hub[0]).abs()) > 400. { continue; }
            let (d, q) = ([l.b[0] - l.a[0], l.b[2] - l.a[2]], [hub[0] - l.a[0], hub[2] - l.a[2]]); let k = clamp((d[0] * q[0] + d[1] * q[1]) / (d[0] * d[0] + d[1] * d[1]).max(0.01), 0., 1.);
            if (q[0] - d[0] * k).hypot(q[1] - d[1] * k) >= 110. { continue; } let span = d[0].hypot(d[1]); long += span; now.insert(i);
            if !self.active.contains(&i) { rest += span; let n = (rest * full).floor(); if n >= 1. { rest -= n / full; for j in 0..n as usize { fresh.push((l.on, j as f64 / n, if self.rnd.next() < 0.5 { 1. } else { -1. })); } } }
        }
        self.active = now; self.long = long; self.area = Some((hub, long * full));
        for (on, part, dir) in fresh { if self.all.len() >= self.most { break; } self.put(roads, land, me, on, part, dir); }
    }
    /// As many as the place still wants, at most one at each end of the filled pavement (0x56BB10, 0x56ED20, 0x56B4C0)
    fn add(&mut self, roads: &Roads, land: &dyn Land, me: Thing) {
        let Some((centre, target)) = self.area else { return }; if self.all.len() >= target.round() as usize || self.looks == 0 { return; }
        let inside = |p: V3| (p[0] - centre[0]).hypot(p[2] - centre[2]) < 110.; let on = |i: &usize| { let l = &roads.slabs[*i]; inside(l.a) != inside(l.b) };
        let edge: Vec<usize> = self.active.iter().filter(|i| on(i)).copied().collect(); if edge.is_empty() { return; }
        // the game lets them in at the end of a piece whose neighbour is not in reach, which may be 145 m long; here where the piece leaves the 110 m
        for i in edge { if self.all.len() >= target.round().min(self.most as f64) as usize { break; } let l = &roads.slabs[i]; let from = inside(l.a); let (mut lo, mut hi) = (0., 1.); for _ in 0..12 { let k = (lo + hi) / 2.; if inside(add(l.a, sub(l.b, l.a), k)) == from { lo = k; } else { hi = k; } }
            self.put(roads, land, me, l.on, lo, if from { -1. } else { 1. }); }
    }
    /// One more on this pavement, unless something stands there
    fn put(&mut self, roads: &Roads, land: &dyn Land, me: Thing, on: On, part: f64, dir: f64) {
        let (way, wide) = match on {
            On::Road { r, s, x } => { let s = s[0] + (s[1] - s[0]) * part; let x = roads.lane(r, s, 3, x).filter(|l| (l.mid > 0.) == (x > 0.)); let Some(l) = x else { return }; (Way::Road { r, s, x: l.mid, dir }, l.wide) }
            On::Link { k, part: n } => (Way::Link { k, s: roads.links[k].line[..=n].windows(2).map(|l| len(sub(l[1], l[0]))).sum::<f64>() + part * len(sub(roads.links[k].line[n + 1], roads.links[k].line[n])), dir }, 3.75)
        };
        let off = (self.rnd.next() - 0.5) * (wide - 1.8).clamp(0., 3.75); let p = way.at(roads, off); let t = way.along(roads); if len(sub(p, me.at)) < 4. { return; }
        let Some(g) = land.ground(p[0], p[2], p[1] + 1.5).filter(|g| (g.h - p[1]).abs() < 1.5) else { return }; if self.all.iter().any(|w| (w.pos[1] - g.h).abs() < 1.7 && (w.pos[0] - p[0]).hypot(w.pos[2] - p[2]) < SPACE) { return; }
        if touch(land, [p[0], g.h, p[2]], [0.; 3], BODY).is_some() { return; } self.next += 1; let look = ((self.rnd.next() * self.looks as f64) as usize).min(self.looks - 1); let own = self.gaits[look].pace * (0.88 + 0.27 * self.rnd.next()); let phase = self.rnd.next() * 6.28;
        self.all.push(Walker { round: (0., 0.), id: self.next, look, way, pos: [p[0], g.h, p[2]], z: norm([t[0], 0., t[2]]), fast: own, phase, own, off, slip: [0.; 3], act: None, aside: 0., flee: [0.; 3], think: 0., upset: false, said: 0., stuck: 0., past: (0., 1.) });
    }
    /// cars: what they run away from
    pub fn step(&mut self, roads: &Roads, land: &dyn Land, me: Thing, cars: &[Thing], seen: &dyn Fn(V3) -> bool, dt: f64) {
        let dt = dt.min(0.1); self.time += dt; let hub = self.middle(&me); self.all.retain(|w| { let d = (w.pos[0] - hub[0]).hypot(w.pos[2] - hub[2]); d < 150. && (d < 90. || seen(w.pos) || d < 135.) && !(w.stuck > 6. && d > 25. && !seen(w.pos)) }); self.reach(roads, land, me); self.wait -= dt; if self.wait <= 0. { self.wait = 1.5; self.add(roads, land, me); } self.all.truncate(self.most);
        let (ends, gaits, moves, voices, cries, rnd) = (&self.ends, &self.gaits, &self.moves, &self.voices, &mut self.cries, &mut self.rnd);
        for i in 0..self.all.len() {
            let (before, rest) = self.all.split_at_mut(i);
            let (w, after) = rest.split_first_mut().unwrap();
            w.said -= dt; w.think -= dt; let moves = moves[w.look].as_deref();
            // the car that would be here first
            let mut worst: Option<(f64, Thing, V3, f64, bool)> = None; for (mine, c) in cars.iter().map(|c| (false, c)).chain([(true, &me)]) {
                let q = sub(w.pos, c.at); if q[1].abs() > 3. || q[0].abs() > 60. || q[2].abs() > 60. { continue; } let v = c.vel[0].hypot(c.vel[2]); if v < 2.5 { continue; } let d = [c.vel[0] / v, 0., c.vel[2] / v]; let (ahead, off) = (dot(q, d), dot(q, right(d)));
                if ahead > -c.long - 0.5 && ahead < c.long + 1. + v * AHEAD && off.abs() < c.wide + if mine { 1.1 } else { 0.6 } { let t = ((ahead - c.long) / v).max(0.); if worst.is_none_or(|q| t < q.0) { worst = Some((t, *c, d, off, mine)); } }
            }
            let jumps = w.act.as_ref().is_some_and(|a| a.k != SCOLD);
            if let (Some((t, c, d, off, mine)), false) = (worst, jumps) {
                if w.aside <= 0. || w.think <= 0. {
                    // to the side where he already is; if a wall is there, across to the other one while there is time, and otherwise ahead of the car, close to the wall
                    let side = mulk(right(d), if off >= 0. { 1. } else { -1. }); let clear = c.wide + 0.6; let need = (clear - off.abs()).max(0.4); let room = free(land, w.pos, side, need + 2.); let far = clear + off.abs();
                    let way = if room >= need { Some((side, room)) } else if t * RUN > far + 0.5 && free(land, w.pos, mulk(side, -1.), far + 0.3) >= far { Some((mulk(side, -1.), far)) } else { None };
                    let first = w.aside <= 0.; w.flee = way.map_or_else(|| norm(add(d, side, 0.4)), |q| q.0); w.think = 0.3; w.act = None; if mine { w.upset = true; }
                    if let (Some((way, room)), Some(g), true, true) = (way, moves, first, t > 0.25) { if room > 1.3 {
                        let k = (0..SCOLD).max_by(|a, b| { let f = |k: usize| dot(norm(turned(w.z, g.way(k, 99.).0)), way); f(*a).total_cmp(&f(*b)) }).unwrap_or(0); w.act = Some(Act { k, t: 0., rate: clamp(1.1 / t, 1., 1.9), z: w.z, was: g.way(k, 0.).0 });
                    } }
                    if mine && w.said <= 0. && voices[w.look] != 0 && cries.len() < 16 { w.said = 4. + 3. * rnd.next(); cries.push((w.id, add(w.pos, [0., 1.6, 0.], 1.), voices[w.look])); }
                } w.aside = 0.5;
            } else if w.upset && !jumps && w.aside <= 0. { w.upset = false; if let (Some(g), true) = (moves, rnd.next() < 0.6) { w.act = Some(Act { k: SCOLD, t: 0., rate: 1., z: w.z, was: g.way(SCOLD, 0.).0 }); } }
            // where he goes in this moment
            let was = w.pos; let goal; let step; if let (Some(a), Some(g)) = (&mut w.act, moves) {
                a.t += dt * a.rate; let (p, z) = g.way(a.k, a.t); if a.k == SCOLD { let to = sub(me.at, w.pos); a.z = norm(add(a.z, norm([to[0], 0., to[2]]), 3. * dt)); } step = turned(a.z, sub(p, a.was)); a.was = p; w.z = norm(turned(a.z, z)); goal = w.z; let left = g.long(a.k) - a.t; w.fast += (if left < 0.3 || a.k == SCOLD { 0. } else { 2.5 } - w.fast) * (dt * 10.).min(1.); if left <= 0. { w.act = None; } 
            } else if w.aside > 0. { w.aside -= dt; w.fast += (RUN - w.fast) * (dt * 8.).min(1.); goal = w.flee; step = mulk(w.flee, w.fast.max(3.) * dt); } else {
                w.fast += (w.own - w.fast) * (dt * 3.).min(1.); let far = len(w.slip); let go = w.fast.min(1.9) * dt;
                let t = w.way.along(roads); let t = norm([t[0], 0., t[2] + 1e-9]); w.round.0 -= dt;
                let car = cars.iter().chain([&me]).filter(|c| { let q = sub(w.pos, c.at); q[1].abs() < 2.5 && q[0].hypot(q[2]) < c.long + 3. && c.vel[0].hypot(c.vel[2]) < CREEP }).find(|c| skirt(c, w.pos, t, mulk(w.slip, -1.), 1.).is_some());
                if let Some(c) = car { if w.round.0 <= 0. { // which side is shorter, and has room
                        let (z, r, x) = (c.z, right(c.z), right(t)); let (q, half) = (dot(sub(c.at, w.pos), x), (dot(z, x) * c.long).abs() + (dot(r, x) * c.wide).abs() + ROUND + 0.1); let need = [q + half, half - q]; let room = [1., -1.].map(|k| free(land, w.pos, mulk(x, k), 7.)); let cost = |k: usize| need[k] + if room[k] < need[k] { 50. } else { 0. }; w.round.1 = if cost(0) <= cost(1) { 1. } else { -1. };
                    } w.round.0 = 1.; }
                if let Some(d) = car.and_then(|c| skirt(c, w.pos, t, mulk(w.slip, -1.), w.round.1)) { step = mulk(d, go); goal = d; let on = dot(d, t) * go; match &mut w.way { Way::Road { s, dir, .. } | Way::Link { s, dir, .. } => *s += *dir * on, Way::Across { s, .. } => *s = (*s + on).max(0.) } }
                else if far > if w.past.0 > 0. { 1. } else { 0.6 } { step = mulk(w.slip, -go / far); goal = norm(step); } else { // first back to his way, then along it
                let mut new = None; let tangent = match &mut w.way {
                    Way::Road { r, s, x, dir } => { *s += *dir * go; let long = roads.roads[*r as usize].long; let q = clamp(*s, 0., long); if let Some(l) = roads.lane(*r, q, 3, *x) { *x += clamp(l.mid - *x, -go * 0.6, go * 0.6); } let (p, t) = roads.beside(*r, q, *x + w.off); let t = mulk(t, *dir);
                        if *s != q { // the end of the pavement: on to another one that begins nearby, now and then across the street, or back
                            let end = (*dir > 0.) as u8; if let Some((k, back)) = roads.onward(*r, end, *x) { let long: f64 = roads.links[k].line.windows(2).map(|l| len(sub(l[1], l[0]))).sum(); new = Some(Way::Link { k, s: if back { long } else { 0. }, dir: if back { -1. } else { 1. } }); if back == (*dir > 0.) { w.off = -w.off; } } else {
                            let c = |v: f64| (v / FIELD).floor() as i32; let mut near: Vec<(f64, (u32, u8, f64, V3))> = vec![]; for i in c(p[0] - 32.)..=c(p[0] + 32.) { for j in c(p[2] - 32.)..=c(p[2] + 32.) { for q in ends.get(&(i, j)).into_iter().flatten() { let d = len(sub(q.3, p)); if (q.0, q.1) != (*r, end) && d < 32. && (q.3[1] - p[1]).abs() < 4. { near.push((d, *q)); } } } }
                            // 0x56EC00/0x56EC90 follow links. Use road links as a proxy where available.
                            let road = &roads.roads[*r as usize];
                            let linked = |q: &(f64, (u32, u8, f64, V3))| road.plain[end as usize].iter().chain(&road.met[end as usize]).any(|&link| link == (q.1.0, q.1.1));
                            if near.iter().any(linked) { near.retain(linked); }
                            near.sort_by(|a, b| a.0.total_cmp(&b.0)); let to = |n: &(u32, u8, f64, V3)| roads.beside(n.0, if n.1 == 0 { 0. } else { roads.roads[n.0 as usize].long }, n.2 + w.off).0;
                            // only where no house stands between
                            let open: Vec<_> = near.iter().filter(|n| { let d = sub(to(&n.1), w.pos); let l = d[0].hypot(d[2]); free(land, w.pos, [d[0] / l.max(1e-6), 0., d[2] / l.max(1e-6)], l) >= l - 0.05 }).take(4).collect(); let pick = if open.len() > 1 && rnd.next() < 0.35 { 1 + (rnd.next() * (open.len() - 1) as f64) as usize } else { 0 }; match open.get(pick.min(open.len().max(1) - 1)) { Some((_, n)) => new = Some(Way::Across { from: p, to: to(n), s: 0., next: (n.0, n.1, n.2) }), None => { *dir = -*dir; *s = q; } } }
                        } t }
                    Way::Link { k, s, dir } => { *s += *dir * go; let l = &roads.links[*k]; let long: f64 = l.line.windows(2).map(|l| len(sub(l[1], l[0]))).sum(); let t = mulk(bent(&l.line, *s).1, *dir);
                        if *s < 0. || *s > long { let (r, e, x) = l.ends[(*dir > 0.) as usize]; let at = if e == 0 { 0.01 } else { roads.roads[r as usize].long - 0.01 }; match roads.lane(r, at, 3, x) { Some(l) if (l.mid > 0.) == (x > 0.) => { new = Some(Way::Road { r, s: at, x: l.mid, dir: if e == 0 { 1. } else { -1. } }); if (e == 0) != (*dir > 0.) { w.off = -w.off; } } _ => { *dir = -*dir; *s = clamp(*s, 0., long); } } } t }
                    Way::Across { from, to, s, next } => { *s += go; let d = sub(*to, *from); let long = len(d); if *s >= long { let (r, e, x) = *next; new = Some(Way::Road { r, s: if e == 0 { 0.01 } else { roads.roads[r as usize].long - 0.01 }, x, dir: if e == 0 { 1. } else { -1. } }); } norm([d[0], 0., d[2] + 1e-9]) }
                }; if let Some(n) = new { w.way = n; }
                let line = w.way.at(roads, w.off); let slip = if w.past.0 > 0. { w.slip } else { mulk(w.slip, 1. - (1.1 * dt / far.max(1e-6)).min(1.)) }; let d = add(sub(line, w.pos), slip, 1.); step = [d[0], 0., d[2]]; goal = tangent; }
            }
            let mut p = glide(land, w.pos, step);
            if w.act.is_none() && w.aside <= 0. {
                // Nearer to somebody than SPACE is not allowed, away from him always. Who goes past keeps his side and stays beside his line until he is past: going back in the next picture
                // made people tremble to and fro (measured 2026-12-30: 3.6 % of all steps went backwards)
                w.past.0 = (w.past.0 - dt).max(0.); let clear = |p: V3| !before.iter().chain(after.iter()).any(|v| { let (d, e) = (sub(p, v.pos), sub(was, v.pos)); let far = d[0].hypot(d[2]); d[1].abs() < 1.7 && far < SPACE && far < e[0].hypot(e[2]) });
                if !clear(p) {
                    // around the nearest one, on a bow about him: beside him that is straight on
                    let (side, go) = (right(goal), w.fast.min(1.9) * dt); let near = before.iter().chain(after.iter()).filter(|v| (v.pos[1] - was[1]).abs() < 1.7).map(|v| sub(was, v.pos)).min_by(|a, b| a[0].hypot(a[2]).total_cmp(&b[0].hypot(b[2]))).unwrap_or(side); let bow = right(norm([near[0], 0., near[2]]));
                    let held = [w.past.1]; let ways: &[f64] = if w.past.0 > 0. { &held } else { &[1., -1.] };
                    let way = ways.iter().map(|k| { let to = if dot(bow, side) * k >= 0. { bow } else { mulk(bow, -1.) }; let to = if dot(to, goal) < -0.1 { mulk(side, *k) } else { to }; (*k, glide(land, was, mulk(to, go))) }).find(|(k, q)| clear(*q) && len(sub(*q, was)) > go * 0.5 && dot(w.slip, side) * k < WIDE);
                    p = match way { Some((k, q)) => { w.past = (1.2, k); if len(w.slip) <= 1. { let left = go - dot(sub(q, was), goal); match &mut w.way { Way::Road { s, dir, .. } | Way::Link { s, dir, .. } => *s -= *dir * left, Way::Across { s, .. } => *s = (*s - left).max(0.) } } q } None => { w.fast *= 1. - (dt * 10.).min(1.); was } };
                }
            }
            // something is in the way: he waits on his line until he is past it, and turns back in the end
            if w.act.is_none() && w.aside <= 0. { let (got, want, go) = (len(sub(p, w.pos)), len(step), w.fast.min(1.9) * dt); if got < want * 0.4 && want > 1e-5 { w.stuck += dt; if w.round.0 > 0. && w.stuck > 0.8 && w.stuck - dt <= 0.8 { w.round = (2.5, -w.round.1); } let on = len(w.slip) <= 0.6 && w.round.0 <= 0.; match &mut w.way { Way::Road { s, dir, .. } => { if on { *s -= *dir * go; } if w.stuck > 2.5 && w.stuck - dt <= 2.5 { *dir = -*dir; } } Way::Link { s, dir, .. } => { if on { *s -= *dir * go; } if w.stuck > 2.5 && w.stuck - dt <= 2.5 { *dir = -*dir; } } Way::Across { s, .. } => if on { *s = (*s - go).max(0.); } } } else { w.stuck = (w.stuck - dt).max(0.); } }
            // whoever is still in the way is not hit: he is already beside the car, on the nearest side that is free
            { let q = sub(p, me.at); let r = right(me.z); let (a, b) = (dot(q, me.z), dot(q, r)); let (la, lb) = (me.long + 0.35, me.wide + 0.35); if q[1].abs() < 2.5 && a.abs() < la && b.abs() < lb {
                let mut ways = [(r, lb - b), (mulk(r, -1.), lb + b)]; ways.sort_by(|a, b| a.1.total_cmp(&b.1)); /* only aside, never ahead of the car or behind it, as in the game (0x57A3D0; WORLD.md, "How people give way"): ahead he travelled with the bumper (Timmy, ../ReDSF-timmy4) */ if let Some((d, l)) = ways.iter().map(|q| (norm([q.0[0], 0., q.0[2]]), q.1 + 0.02)).find(|q| free(land, p, q.0, q.1) >= q.1 - 0.01) { p = add(p, d, l); if len(me.vel) > 1.5 && w.act.is_none() { w.flee = d; w.aside = w.aside.max(0.5); w.upset = true; } }
            } }
            let h = land.ground(p[0], p[2], w.pos[1] + 1.2).map_or(w.pos[1], |g| g.h); let up = clamp(h - w.pos[1], -6. * dt, 2.5 * dt); w.pos = [p[0], if (h - w.pos[1]).abs() > 2. { h } else { w.pos[1] + up }, p[2]];
            // Sliding and car displacement can finish across a wall after ground height changes.
            let [x, y, z] = w.pos;
            if land.wall(x, y + 0.8, z).is_some_and(|wall| wall.solid || wall.depth < 1.2)
                || land.solids(x, z, BODY).iter().any(|b| crate::collision::inside(&b.hull, x, z) && b.blocks(x, z, y + 0.4, y + 1.7)) {
                w.pos = was;
            }
            let line = w.way.at(roads, w.off); w.slip = [w.pos[0] - line[0], 0., w.pos[2] - line[2]];
            let gone = [w.pos[0] - was[0], 0., w.pos[2] - was[2]]; let far = len(gone).min(8. * dt); if w.act.is_none() { /* along a wall he looks where he runs */ let goal = if w.aside > 0. && far > 2. * dt { norm(gone) } else { goal }; if w.aside > 0. && far < dt { w.fast *= 1. - (dt * 10.).min(1.); } let z = norm(add(w.z, goal, (dt * 7.).min(1.))); if len(z) > 0.5 { w.z = norm([z[0], 0., z[2]]); } }
            w.phase = (w.phase + far / gaits[w.look].round(w.fast) * std::f64::consts::TAU) % std::f64::consts::TAU;
        }
    }
}

#[cfg(test)] mod density_tests {
    use super::density_share;
    #[test] fn density_is_capped_after_the_multiplier() {
        assert_eq!(density_share(1., 0.5), 0.5);
        assert_eq!(density_share(1.5, 1.), 1.);
        assert_eq!(density_share(2., 0.75), 1.);
        assert!((density_share(0.8, 1.5) - 1.2).abs() < 1e-9);
        assert_eq!(density_share(2., 1.5), 1.5);
    }
}

#[cfg(test)] mod car_tests { use super::*;
    #[test] fn people_walk_round_a_standing_car() {
        for (turn, off) in [(0f64, 0.), (0.4, 0.3), (1.57, -0.2), (1.57, 1.5), (2.8, -0.5)] { let c = Thing { at: [0.; 3], long: 2.4, wide: 0.95, z: [turn.sin(), 0., turn.cos()], vel: [0.; 3] }; let t = [0., 0., 1.]; for side in [1., -1.] {
            let (mut p, mut line, mut near, mut time) = ([off, 0., -6.], -6., 9f64, 0.); while p[2] < 6. && time < 30. { time += 1. / 60.; let back = sub([off, 0., line], p); let d = skirt(&c, p, t, back, side).unwrap_or(if len(back) > 0.3 { norm(add(mulk(back, 1. / len(back)), t, 1.)) } else { t }); p = add(p, d, 1.4 / 60.); line += d[2] * 1.4 / 60.; near = near.min(beside(&c, p).1); }
            assert!(p[2] >= 6. && near > 0.3 && time < 16. && (p[0] - off).abs() < 0.5, "turn {turn} side {side}: {p:?}, nearest {near:.2}, {time:.1} s");
        } }
    }
}
