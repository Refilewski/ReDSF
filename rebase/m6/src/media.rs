//! Small things from the game's media folder: fonts, car names and plates, garages, the picture's colour table and grain, smoke and the map's arrow.
//! Fonts, texts and scripts: formats from driversf-forza (MIT, Copyright (c) 2026 xob0t), game/{gui_assets,game_data}.py and formats/lua_scripts.py; the rest from m1/export_hud.py and export_car.py.
use crate::{pack::*, png::Image};
use std::{collections::HashMap, fs, path::Path};

/// A letter or a picture on a sheet: x, y, width, height; where it stands on the line and the step to the next one
#[derive(Clone, Copy, Debug)]
pub struct Glyph { pub from: [f64; 4], pub at: [f64; 2], pub step: f64 }
pub struct Font { pub sheet: Image, pub glyphs: HashMap<u32, Glyph> }
#[derive(Clone, Default, Debug)]
pub struct Label { pub make: String, pub model: String, pub year: String, pub badge: Option<Glyph>, pub plate: Option<Glyph> }
/// lut: colour table 16^3, blue slowest; noise: 128 x 128, one channel
pub struct Media { pub lut: Vec<u8>, pub noise: Vec<u8>, pub digits: Font, pub letters: Font, pub plates: Image, pub arrows: Image, pub smoke: Image, pub garages: Vec<(String, [f64; 2])>, pub labels: HashMap<u32, Label> }

fn fonts(game: &Path) -> Res<HashMap<String, Font>> {
    let s = Pack::open(&game.join("media/Fonts.fchunk"))?; let mut out = HashMap::new();
    for e in root(&s)?.iter().filter(|e| e.is("PCKG")) {
        let f = e.down(&s, &["NONR", "FNTD"])?; let d = f.read(&s)?; let base = 0x20 + 16 * u32_(&d, 0) as usize; let sheet = Dds { bytes: e.down(&s, &["MDXN", "DRSP", "TEXC", "DXTC"])?.read(&s)?.into_owned() }.rgba()?;
        let glyphs = (0..u32_(&d, 4) as usize).map(|i| { let q = |k: usize| u16_(&d, base + i * 20 + k * 2) as f64; (q(0) as u32, Glyph { from: [q(1), q(2), q(3), q(4)], at: [q(5), q(6)], step: q(7) }) }).collect(); out.insert(f.name(&s)?, Font { sheet, glyphs });
    }
    Ok(out)
}
/// Texts of the game in English, by number
fn strings(game: &Path) -> Res<HashMap<u32, String>> {
    let s = Pack::open(&game.join("Locale/English/global.fchunk"))?; let r = root(&s)?[0].down(&s, &["NONR", "SLRR"])?; let (list, all) = (r.down(&s, &["SLRC"])?, r.down(&s, &["SLRS"])?); let (list, all) = (list.read(&s)?, all.read(&s)?);
    Ok(list.chunks_exact(8).map(|q| (u32_(q, 4), char::decode_utf16(all[u32_(q, 0) as usize..].chunks_exact(2).map(|c| u16_(c, 0)).take_while(|c| *c != 0)).map(|c| c.unwrap_or('?')).collect())).collect())
}

/// A script that only builds a table of constants: the values of `name[number].key`, as text
fn table(b: &[u8], name: &str) -> Res<HashMap<u32, HashMap<String, String>>> {
    #[derive(Clone)] enum Value { Nil, Text(String), Table(usize) }
    if !b.starts_with(b"\x1bLuaQ") || b[6] != 1 || b[7..11] != [4, 4, 4, 4] { return Err("not a compiled script of the game".into()); }
    let mut at = 12; let string = |at: &mut usize| { let n = u32_(b, *at) as usize; *at += 4 + n; if n == 0 { String::new() } else { text(&b[*at - n..*at]) } };
    string(&mut at); at += 8; let stack = b[at + 3] as usize; at += 4; let n = u32_(b, at) as usize; let code: Vec<u32> = (0..n).map(|i| u32_(b, at + 4 + i * 4)).collect(); at += 4 + n * 4; let n = u32_(b, at); at += 4; let mut k = vec![];
    for _ in 0..n {
        let kind = b[at]; at += 1;
        k.push(match kind { 0 => Value::Nil, 1 => { at += 1; Value::Text((b[at - 1] != 0).to_string()) } 3 => { at += b[10] as usize; Value::Text(if b[10] == 4 { f32_(b, at - 4).to_string() } else { f64::from_bits(u64_(b, at - 8)).to_string() }) } 4 => Value::Text(string(&mut at)), t => return Err(format!("a constant of an unknown type {t}")) });
    }
    let mut r = vec![Value::Nil; stack.max(2)]; let mut tables: Vec<Vec<(String, Value)>> = vec![]; let mut found = None;
    for i in code {
        let (op, a, c, b, bx) = (i & 63, (i >> 6 & 255) as usize, (i >> 14 & 511) as usize, (i >> 23) as usize, (i >> 14) as usize); let rk = |r: &[Value], x: usize| if x & 256 != 0 { k[x & 255].clone() } else { r[x].clone() };
        match op {
            0 => r[a] = r[b].clone(), 1 => r[a] = k[bx].clone(), 2 => r[a] = Value::Text((b != 0).to_string()), 3 => r[a..=b].fill(Value::Nil), 7 => if let (Value::Text(n), Value::Table(t)) = (&k[bx], &r[a]) { if n == name { found = Some(*t); } },
            9 => { let (Value::Table(t), Value::Text(n)) = (&r[a], rk(&r, b)) else { return Err("a script that is not only constants".into()) }; let v = rk(&r, c); tables[*t].push((n, v)); } 10 => { tables.push(vec![]); r[a] = Value::Table(tables.len() - 1); } 30 => break,
            _ => return Err(format!("instruction {op} in a table of constants")),
        }
    }
    let plain = |t: usize| tables[t].iter().filter_map(|(n, v)| if let Value::Text(v) = v { Some((n.clone(), v.clone())) } else { None }).collect();
    Ok(tables[found.ok_or(format!("no {name}"))?].iter().filter_map(|(n, v)| if let Value::Table(t) = v { Some((n.parse().ok()?, plain(*t))) } else { None }).collect())
}
/// Names and places (x, z) of the garages: constants of the compiled script garages/data/data.lua, in order. A value used before is not repeated, hence the choice of z.
fn garages(b: &[u8]) -> Res<Vec<(String, [f64; 2])>> {
    let bad = "no garages in the scripts"; let mut at = find(b, b"FISHERMANS WHARF\0", 0).ok_or(bad)?; let end = find(b, b"willpowerRewards\0", at).ok_or(bad)?; let (mut out, mut run, mut name): (Vec<(String, Vec<f64>)>, Vec<f64>, _) = (vec![], vec![], String::new());
    while at < end { // first the text we stand in, then typed constants: 0 nil, 1 bool, 3 number, 4 text
        let word = text(&b[at..]); if !run.is_empty() { out.push((name.clone(), std::mem::take(&mut run))); } at += word.len() + 1; let title = word.chars().any(|c| c.is_ascii_uppercase()) && !word.chars().any(|c| c.is_ascii_lowercase()); if title { name = word.clone(); }
        loop { match b[at] { 0 => at += 1, 1 => at += 2, 3 => { if title || word == "vector" { run.push(f32_(b, at + 1) as f64); } at += 5; } _ => break } } at += 5; // type 4 and the length of the next text
    }
    Ok(out.into_iter().filter(|r| r.1.len() > 1).map(|(n, r)| (n, [r[0], if r.len() > 2 && (0. ..=200.).contains(&r[1]) { r[2] } else { r[1] }])).collect())
}

impl Media {
    pub fn load(game: &Path) -> Res<Media> { guarded("The game's media", || Media::read(game)) }
    fn read(game: &Path) -> Res<Media> {
        let file = |n: &str| { let p = game.join("media").join(n); fs::read(&p).map_err(|e| format!("{}: {e}", p.display())) }; let mut fonts = fonts(game)?; let mut font = |n: &str| { let k = fonts.keys().find(|k| k.starts_with(n)).cloned().ok_or(format!("no font {n}"))?; fonts.remove(&k).ok_or(format!("no font {n}")) };
        let misc = file("SfxMisc.fchunk")?; let at = |id: [u8; 8]| find(&misc, &id, 0).and_then(|o| find(&misc, b"DDS ", o)).ok_or("no colour table or grain in SfxMisc.fchunk"); // found by the ids Driver.exe asks for
        let lut = misc.get(at([0x00, 0x12, 0xe1, 0x09, 0xa4, 0xd8, 0x8c, 0x2d])? + 128..).and_then(|b| b.get(..16384)).ok_or("the colour table ends too early")?.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
        let noise = Dds::after(&misc, at([0x00, 0x13, 0x12, 0x03, 0x6e, 0xd5, 0x22, 0x2b])?)?.rgba()?; if (noise.w, noise.h) != (128, 128) { return Err("the film grain has an unknown size".into()); }
        let gui = file("GUI_SinglePlayer.fchunk")?; let mut o = 0; let arrows = loop { let q = find(&gui, b"DDS \x7c\0\0\0", o).ok_or("no arrow for the map")?; if (u32_(&gui, q + 12), u32_(&gui, q + 16)) == (128, 256) { break Dds::after(&gui, q)?.rgba()?; } o = q + 4; };
        let puffs = file("SfxParticles.fchunk")?; let smoke = Dds::after(&puffs, find(&puffs, b"TemplateFrame4x1burnout", 0).ok_or("no smoke")?)?.rgba()?;
        let scripts = file("ScriptsLuaScripts.fchunk")?; let mut o = 0; let stats = loop { let q = find(&scripts, b"vehiclestats\\vehiclestats.lua\0", o).ok_or("no list of cars in the scripts")?; let head = scripts[..q].windows(5).rposition(|w| w == b"\x1bLuaQ"); if let Some(h) = head.filter(|h| q - h < 400) { break table(&scripts[h..], "vehicleStats")?; } o = q + 4; };
        let (plates, texts) = (font("vehicles_font")?, strings(game)?);
        let labels = stats.into_iter().map(|(id, s)| {
            let said = |k: &str| s.get(k).and_then(|v| v.strip_prefix("ID:")).and_then(|n| n.parse().ok()).and_then(|n: u32| texts.get(&n)).cloned().unwrap_or_default(); let plate = |k: &str| s.get(k).and_then(|v| v.parse().ok()).and_then(|n: u32| plates.glyphs.get(&n)).copied().filter(|g| g.from[2] > 0. && g.from[3] > 0.);
            (id, Label { make: said("ManufacturerName"), model: said("ModelName"), year: s.get("Year").cloned().unwrap_or_default(), badge: plate("Manufacturer"), plate: plate("Model") })
        }).collect();
        Ok(Media { lut, noise: noise.px.chunks_exact(4).map(|p| p[1]).collect(), digits: font("digital")?, letters: font("Agency")?, plates: plates.sheet, arrows, smoke, garages: garages(&scripts)?, labels })
    }
}
