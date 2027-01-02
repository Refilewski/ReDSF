//! The shapes of the missions' signs, the yellow gate of a checkpoint above all: models in NonCityGadgets.fchunk, with the yellow and the black in their corners and one small picture for all. Nothing of them is drawn by us.
use super::*;
/// Three for each triangle: place in metres, colour, place on the picture. The same order as in hotspot.vert
pub type Corner = [f32; 9];
pub struct Shapes { pub picture: crate::png::Image, /* signs of another material with a picture of their own (online and split screen: 177, 178, 255 to 257) */ pub own: HashMap<i32, crate::png::Image>, pub shapes: HashMap<i32, Vec<Corner>> }
/// Gates from narrow to wide and the last one of each width (targetstyles.lua), the column, the digits with their line, the two on the map and the prop target (daregoals.lua:877), the column of light at a place to go to, near and far, with its picture on the map (style "Hotspot")
/// At the end: the exclamation mark and the sign on the map of the cars a task asks for (minimapsupport.lua:244, Driver.exe 0x75F9C0), the arrow beside a trailer to drive under (goals.lua)
pub const ALL: [i32; 46] = [56, 57, 58, 59, 60, 259, 247, 261, 250, 61, 62, 63, 64, 65, 260, 249, 262, 248, 79, 96, 92, 95, 94, 90, 88, 86, 93, 87, 91, 89, 73, 111, 75, 8, 173, 15, 174, 4, 78, 177, 178, 255, 256, 257, 3, 5];
pub fn read(game: &Path) -> Res<Shapes> {
    let file = std::fs::read(game.join("media/NonCityGadgets.fchunk")).map_err(|e| e.to_string())?; const HEAD: &[u8] = b"UID Lookup>>>>"; let at = file.windows(HEAD.len()).position(|w| w == HEAD).ok_or("no list of the signs")? + 40;
    guarded("The signs of the missions", || {
        let n = u32_(&file, at) as usize; let (ids, models) = (at + 12, at + 12 + 2 * n); let uids: HashMap<i32, Uid> = (0..n).map(|i| (u16::from_le_bytes([file[ids + 2 * i], file[ids + 2 * i + 1]]) as i32, u64_(&file, models + 8 * i))).collect();
        let p = Pack::open(&game.join("media/NonCityGadgets.fchunk"))?;
        for e in root(&p)? {
            if e.kid(&p, "NONR")?.is_none() { continue; } let l = Library::read(&p, e)?; if uids.get(&ALL[0]).is_none_or(|u| !l.parts.contains_key(u)) { continue; }
            let (mut of, mut shapes, mut made) = (None, HashMap::new(), HashMap::new());
            for id in ALL {
                let part = uids.get(&id).and_then(|u| l.parts.get(u)).ok_or_else(|| format!("the game has no sign {id}"))?; let mut all = vec![];
                for s in &part.subs { let s = l.subs.get(s).ok_or("a part is missing")?; let v = l.vbs.get(&s.vb).ok_or("no corners")?; let [Some(at), Some(c), Some(t)] = [POSITION, COLOUR, UV0].map(|k| v.attr(k)) else { return Err("other corners than expected".into()) }; of.get_or_insert(s.material); made.entry(id).or_insert(s.material);
                    all.extend(l.ibs.get(&s.ib).ok_or("no triangles")?[s.first..s.first + s.count].iter().map(|i| { let i = s.base + *i as usize; let (p, c, t) = (at.get(i), c.get(i), t.get(i)); [p[0], p[1], p[2], c[0] / 255., c[1] / 255., c[2] / 255., c[3] / 255., t[0], t[1]] })); }
                shapes.insert(id, all);
            }
            let (mut pictures, mut names) = (HashMap::new(), HashMap::new()); e.walk(&p, "TEXC", &mut |t| { pictures.insert(u64_(&t.down(&p, &["UIDC"])?.read(&p)?, 0), t.down(&p, &["DXTC"])?); Ok(()) })?; e.walk(&p, "MACO", &mut |m| { let (_, uid, _, v) = material(&p, m)?; if let Some(v) = v.get("g_texDiffuseMap") { names.insert(uid, u64_(&v.1, 0)); } Ok(()) })?;
            let main = of.and_then(|m| names.get(&m)); let picture = |n: Option<&u64>| -> Res<crate::png::Image> { Dds { bytes: n.and_then(|n| pictures.get(n)).ok_or("the signs have no picture")?.read(&p)?.into_owned() }.rgba() };
            let mut own = HashMap::new(); for (id, m) in made { let n = names.get(&m); if n != main { own.insert(id, picture(n)?); } }
            return Ok(Shapes { picture: picture(main)?, own, shapes });
        } Err("they are not there".into())
    })
}
#[cfg(test)] mod tests {
    /// The gate of a street 18 to 26 m wide stands on the ground, as wide as the street, yellow with a black edge; the last one is deeper
    #[test] fn a_gate_is_as_wide_as_its_street() {
        let Ok(game) = crate::data::need_game() else { return }; let s = super::read(&game).unwrap(); let size = |id: i32, k: usize| s.shapes[&id].iter().fold((f32::MAX, f32::MIN), |m, c| (m.0.min(c[k]), m.1.max(c[k])));
        let wide: Vec<f32> = super::ALL[..9].iter().map(|id| size(*id, 0).1).collect(); assert!(wide.windows(2).all(|w| w[0] < w[1]), "{wide:?}"); let (x, y) = (size(58, 0), size(58, 1)); assert!((x.1 - 13.1).abs() < 0.1 && (x.0 + x.1).abs() < 0.1 && y.0.abs() < 0.2 && (y.1 - 6.).abs() < 0.1, "{x:?} {y:?}"); assert!(size(58, 2).1 < 0.01 && size(63, 2).1 > 0.5);
        let has = |r: u8, g: u8, b: u8| s.shapes[&58].iter().any(|c| [c[3], c[4], c[5]].map(|v| (v * 255.).round() as u8) == [r, g, b]); assert!(has(241, 136, 8) && has(10, 10, 10)); assert_eq!((s.picture.w, s.picture.h), (32, 4));
        // the signs of Tag and Trail Blazer are of another material: bright where the scripts colour them
        for id in [177, 178, 255, 256, 257] { let p = &s.own[&id]; assert_eq!((p.w, p.h), (8, 8)); let bright = s.shapes[&id].iter().filter(|c| c[3] > 0.9).map(|c| p.px[((c[8] * 8.) as usize * 8 + (c[7] * 8.) as usize) * 4]).max(); assert!(bright > Some(200), "{id}: {bright:?}"); } assert!(!s.own.contains_key(&58));
    }
}
