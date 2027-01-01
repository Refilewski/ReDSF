//! Small things from the game's media folder: fonts, car names and plates, garages, the picture's colour tables and grain, the moods, smoke and the map's arrow.
//! Fonts, texts and scripts: formats from driversf-forza (MIT, Copyright (c) 2026 xob0t), game/{gui_assets,game_data}.py and formats/lua_scripts.py; the rest from our former exporters.
use crate::{pack::*, png::Image, progress::{Depot, Offer, Token}, render::Air};
use std::{collections::HashMap, path::Path};

/// A letter or a picture on a sheet: x, y, width, height; where it stands on the line and the step to the next one
#[derive(Clone, Copy, Debug)]
pub struct Glyph { pub from: [f64; 4], pub at: [f64; 2], pub step: f64 }
pub struct Font { pub sheet: Image, pub glyphs: HashMap<u32, Glyph> }
#[derive(Clone, Default, Debug)]
pub struct Label { pub card: Option<String>, pub make: String, pub model: String, pub year: String, pub badge: Option<Glyph>, pub plate: Option<Glyph>, /* the same two as letters of the font of badges */ pub signs: [String; 2], /* speed, strength, drift: 0-1, shown in Shift */ pub rates: [f64; 3] }
/// Moods of the game: name in its scripts; for the menu, when the game uses it (chaptermoods.lua, missionmoods.lua); its sky (moodgroups.lua)
pub const MOODS: [(&str, &str, &str); 19] = [("Coma", "Story: most of the game", "Dreamy"), ("ClearDay", "Before the crash: clear day", "ClearDay2"), ("JericohLite", "Chapter 8: Jericho", "Dreamy"), ("JericohFull", "Jericho takes over", "Dreamy"), ("Frozen", "Something weird: frozen city", "Chapter62"), ("LastChapter", "Epilogue", "ClearDay2"), ("Fog", "Fog", "ClearDay2"),
    ("Challenge_Escape", "Challenge: escape", "Desert2"), ("Challenge_WhiteStripe", "Challenge: white stripe", "Chapter6"), ("Challenge_Bullitt", "Challenge: Bullitt", "Chapter6"), ("Challenge_LAConnexion", "Challenge: LA connection", "Chapter6"), ("Challenge_Blues", "Challenge: Blues", "Dreamy"), ("Challenge_Cannonball", "Challenge: Cannonball", "Chapter6"),
    ("Challenge_Dukes", "Challenge: Dukes", "Chapter62"), ("Challenge_Vanishing", "Challenge: vanishing", "Orange"), ("Challenge_TheDriver", "Challenge: The Driver", "Sunset"), ("Challenge_LuckyBandit", "Challenge: lucky bandit", "Chapter6"), ("Challenge_BelViaggio", "Challenge: bel viaggio", "Desert3"), ("Challenge_RufStuff", "Challenge: Ruf stuff", "Chapter62")];
/// Colour tables in SfxMisc.fchunk by the number in a mood: the three bytes of the id that differ, from the list in Driver.exe (file offset 0x9E42F0). 1 and 3 checked on pictures of the game
const TABLES: [[u8; 3]; 29] = [[0x07, 0xcd, 0xd7], [0x09, 0xa4, 0xd8], [0x35, 0x0a, 0xdd], [0x25, 0x43, 0xdc], [0x1f, 0xc7, 0xdb], [0x1d, 0x7b, 0xdb], [0x1b, 0xca, 0xda], [0x19, 0x97, 0xda], [0x17, 0x5f, 0xda], [0x15, 0x37, 0xda], [0x0b, 0xcd, 0xd8], [0x0d, 0xf2, 0xd8], [0x45, 0xe8, 0xdd], [0x43, 0xd6, 0xdd], [0x41, 0xb9, 0xdd],
    [0x3f, 0xa6, 0xdd], [0x3d, 0x90, 0xdd], [0x3b, 0x76, 0xdd], [0x39, 0x57, 0xdd], [0x37, 0x37, 0xdd], [0x33, 0xf0, 0xdc], [0x31, 0xda, 0xdc], [0x2f, 0xc2, 0xdc], [0x2d, 0xa4, 0xdc], [0x2b, 0x8e, 0xdc], [0x29, 0x73, 0xdc], [0x27, 0x57, 0xdc], [0x13, 0x13, 0xda], [0x11, 0xf4, 0xd9]];
/// A dome of the sky as light: half precision RGBA, 2048 x 512, from 72 degrees above the horizon (`dome` in common.glsl) down to it. turn: where it starts, in turns; sun: direction of its brightest place; clear: 64 x 64, the same light without the painted clouds, from the horizon up to 90 degrees
pub struct Sky { pub name: &'static str, pub px: Vec<u16>, pub clear: Vec<u16>, pub turn: f32, pub sun: [f32; 3] }
/// moods: in the order of MOODS, with the colour table (16^3, RGBA, blue slowest); noise: 128 x 128, one channel; spots: how much each window pane differs, spots on the ground
mod departures;
pub struct Media { pub departures: departures::Departures, pub spots: [Dds; 2], /* the shadow under a car */ pub blob: Dds, pub moods: Vec<(Air, Vec<u8>)>, /* in Shift, for each of its heights (shift::LEVELS); empty when the game has none */ pub heights: Vec<(Air, Vec<u8>)>, pub skies: Vec<Sky>, pub noise: Vec<u8>, pub digits: Font, pub letters: Font, pub plates: Image, pub arrows: Image, pub smoke: Image, /* what comes out of an exhaust */ pub fumes: Image, /* what flies off hit things: debris.rs */ pub bits: crate::effects::Effects, pub garages: Vec<(String, [f64; 2])>, pub tokens: Vec<Token>, pub depots: Vec<Depot>, pub markers: Option<[crate::map::hotspot::Layer; 4]>, /* what lies on the road under a place to go to */ pub disc: Option<Image>, pub events: Vec<Event>, /* their signs, in the order of ON_MAP; empty when the game has none */ pub badges: Vec<crate::map::Emblem>, pub offers: Vec<Offer>, /* the game's signs of a token: over the street, on the small map */ pub token: [crate::map::Emblem; 2], /* how far shadows are thrown from: 20 rows (z) of 20 fields (x) */ pub shades: Vec<f32>, pub labels: HashMap<u32, Label> }

/// The pictures of a pad's buttons as letters of every font, from here on: "Input Prompts" by Kenney (CC0, www.kenney.nl), 9 beside each other, 64 x 64
pub const ICONS: u32 = 0xE000; pub const SIGNS: u32 = 54; pub const SIGN: f64 = 64.;
pub fn icon(c: char) -> Option<u32> { (c as u32).checked_sub(ICONS).filter(|n| *n < SIGNS) }
pub fn icons() -> Res<Image> { crate::png::read(include_bytes!("../assets/pads.png")) }
/// Puts them under the letters of a sheet. at: a letter as high as M, from its middle on; the step in the font's own units
fn signed(mut f: Font) -> Res<Font> {
    let p = icons()?; if p.w > f.sheet.w { return Err("the font's sheet is too narrow".into()); } let (w, top) = (f.sheet.w, f.sheet.h); f.sheet.px.resize(w * (top + p.h) * 4, 0); f.sheet.h += p.h; for y in 0..p.h { let to = (top + y) * w * 4; f.sheet.px[to..to + p.w * 4].copy_from_slice(&p.px[y * p.w * 4..(y + 1) * p.w * 4]); }
    let step = f.glyphs.get(&('M' as u32)).map_or(64., |m| m.from[3] * 2.); for n in 0..SIGNS { f.glyphs.insert(ICONS + n, Glyph { from: [(n % 9) as f64 * SIGN, top as f64 + (n / 9) as f64 * SIGN, SIGN, SIGN], at: [0.; 2], step }); } Ok(f)
}
fn fonts(game: &Path) -> Res<HashMap<String, Font>> {
    let s = Pack::open(&game.join("media/Fonts.fchunk"))?; let mut out = HashMap::new();
    for e in root(&s)?.iter().filter(|e| e.is("PCKG")) {
        let f = e.down(&s, &["NONR", "FNTD"])?; let d = f.read(&s)?; let base = 0x20 + 16 * u32_(&d, 0) as usize; let sheet = Dds { bytes: e.down(&s, &["MDXN", "DRSP", "TEXC", "DXTC"])?.read(&s)?.into_owned() }.rgba()?;
        let glyphs = (0..u32_(&d, 4) as usize).map(|i| { let q = |k: usize| u16_(&d, base + i * 20 + k * 2) as f64; (q(0) as u32, Glyph { from: [q(1), q(2), q(3), q(4)], at: [q(5), q(6)], step: q(7) }) }).collect(); out.insert(f.name(&s)?, Font { sheet, glyphs });
    }
    Ok(out)
}
/// Only the letters of the menu: for the picture that is shown while everything else is read
pub fn letters(game: &Path) -> Res<Font> { let mut f = fonts(game)?; let k = f.keys().find(|k| k.starts_with("Agency")).cloned().ok_or("no font Agency")?; signed(f.remove(&k).ok_or("no font Agency")?) }
/// Where the game keeps its texts in a language (lang::ALL)
pub fn locale(l: usize) -> String { format!("Locale/{}/global.fchunk", crate::lang::ALL[l].0) }
/// Can the game itself speak this language: its files are there
pub fn speaks(game: &Path, l: usize) -> bool { let p = game.join(locale(l)); crate::bundle::has(&p) || crate::system::real(&p).is_file() }
/// Texts of the game by number, in a language of lang::ALL. What it has not is English
pub fn strings(game: &Path, l: usize) -> Res<HashMap<u32, String>> {
    let mut all = tongue(game, 0)?; if l > 0 && speaks(game, l) { match tongue(game, l) { Ok(t) => all.extend(t), Err(e) => crate::log::note(&format!("{}: {e}", locale(l))) } } Ok(all)
}
fn tongue(game: &Path, l: usize) -> Res<HashMap<u32, String>> {
    let s = Pack::open(&game.join(locale(l)))?; let r = root(&s)?[0].down(&s, &["NONR", "SLRR"])?; let (list, all) = (r.down(&s, &["SLRC"])?, r.down(&s, &["SLRS"])?); let (list, all) = (list.read(&s)?, all.read(&s)?);
    Ok(list.chunks_exact(8).map(|q| (u32_(q, 4), char::decode_utf16(all[u32_(q, 0) as usize..].chunks_exact(2).map(|c| u16_(c, 0)).take_while(|c| *c != 0)).map(|c| c.unwrap_or('?')).collect())).collect())
}

#[derive(Clone)] enum Value { Nil, Text(String), Table(usize) }
/// What a script made: its tables and which of them has a name
struct Made { tables: Vec<Vec<(String, Value)>>, names: HashMap<String, usize> }
impl Made {
    fn get(&self, t: usize, key: &str) -> Option<&Value> { self.tables[t].iter().rev().find(|e| e.0 == key).map(|e| &e.1) }
    /// A value in the table or in the tables inside it
    fn deep(&self, t: usize, key: &str) -> Option<&Value> { self.get(t, key).or_else(|| self.tables[t].iter().find_map(|e| if let Value::Table(t) = e.1 { self.deep(t, key) } else { None })) }
}
/// Runs a script that only builds tables of constants. Numbers become text, vector(x, y, z, w) a table with the keys 1 to 4
fn script(b: &[u8]) -> Res<Made> { made(b, false) }
/// loose: other calls count for nothing, and it ends without a mistake where the tables end and a real program begins
fn constants(b: &[u8]) -> Res<(usize,Vec<u32>,Vec<Value>)> {
    if !b.starts_with(b"\x1bLuaQ") || b[6] != 1 || b[7..11] != [4, 4, 4, 4] { return Err("not a compiled script of the game".into()); }
    let mut at = 12; let string = |at: &mut usize| { let n = u32_(b, *at) as usize; *at += 4 + n; if n == 0 { String::new() } else { text(&b[*at - n..*at]) } };
    string(&mut at); at += 8; let stack = b[at + 3] as usize; at += 4; let n = u32_(b, at) as usize; let code: Vec<u32> = (0..n).map(|i| u32_(b, at + 4 + i * 4)).collect(); at += 4 + n * 4; let n = u32_(b, at); at += 4; let mut k = vec![];
    for _ in 0..n {
        let kind = b[at]; at += 1;
        k.push(match kind { 0 => Value::Nil, 1 => { at += 1; Value::Text((b[at - 1] != 0).to_string()) } 3 => { at += b[10] as usize; Value::Text(if b[10] == 4 { f32_(b, at - 4).to_string() } else { f64::from_bits(u64_(b, at - 8)).to_string() }) } 4 => Value::Text(string(&mut at)), t => return Err(format!("a constant of an unknown type {t}")) });
    }
    Ok((stack,code,k))
}
fn made(b: &[u8], loose: bool) -> Res<Made> {
    let (stack,code,k) = constants(b)?;
    let mut r = vec![Value::Nil; stack.max(2)]; let mut tables: Vec<Vec<(String, Value)>> = vec![]; let mut names = HashMap::new();
    for i in code {
        let (op, a, c, b, bx) = (i & 63, (i >> 6 & 255) as usize, (i >> 14 & 511) as usize, (i >> 23) as usize, (i >> 14) as usize); let rk = |r: &[Value], x: usize| if x & 256 != 0 { k[x & 255].clone() } else { r[x].clone() };
        match op {
            0 => r[a] = r[b].clone(), 1 => r[a] = k[bx].clone(), 2 => r[a] = Value::Text((b != 0).to_string()), 3 => r[a..=b].fill(Value::Nil), 7 => if let (Value::Text(n), Value::Table(t)) = (&k[bx], &r[a]) { names.insert(n.clone(), *t); },
            5 => { let Value::Text(n) = &k[bx] else { return Err("a global without a name".into()) }; r[a] = names.get(n).map_or(Value::Text(n.clone()), |t| Value::Table(*t)); } 6 => r[a] = match (&r[b], rk(&r, c)) { (Value::Table(t), Value::Text(n)) => tables[*t].iter().rev().find(|e| e.0 == n).map_or(Value::Nil, |e| e.1.clone()), (_, n) => n },
            28 if loose && !matches!(&r[a], Value::Text(n) if n == "vector") => r[a] = Value::Nil,
            28 => { if b == 0 || !matches!(&r[a], Value::Text(n) if n == "vector") { return Err("a script that is not only constants".into()); } tables.push((1..b).map(|i| (i.to_string(), r[a + i].clone())).collect()); r[a] = Value::Table(tables.len() - 1); }
            9 => { let (Value::Table(t), Value::Text(n)) = (&r[a], rk(&r, b)) else { return Err("a script that is not only constants".into()) }; let v = rk(&r, c); tables[*t].push((n, v)); } 10 => { tables.push(vec![]); r[a] = Value::Table(tables.len() - 1); } 36 => r[a] = Value::Nil, 30 => break,
            34 => { let Value::Table(t) = r[a] else { return Err("a list outside a table".into()) }; if b == 0 || c == 0 || a + b >= r.len() { return Err("a list of unknown length".into()); } for i in 1..=b { let v = r[a + i].clone(); tables[t].push((((c - 1) * 50 + i).to_string(), v)); } }
            _ if loose => break,
            _ => return Err(format!("instruction {op} in a table of constants")),
        }
    }
    Ok(Made { tables, names })
}
/// A table of the game's scripts that gives names to whole numbers. file: the end of the script's name
pub fn numbers(game: &Path, file: &str, table: &str) -> Res<Vec<(String, i32)>> {
    let b = Pack::open(&game.join("media/ScriptsLuaScripts.fchunk"))?.whole()?; let mut o = 0; let one = loop { let q = find(&b, format!("{file}\0").as_bytes(), o).ok_or(format!("no {file} in the scripts"))?; let from = q.saturating_sub(400); if let Some(h) = b[from..q].windows(5).rposition(|w| w == b"\x1bLuaQ") { break &b[from + h..]; } o = q + 4; };
    guarded(file, || { let m = made(one, true)?; let t = *m.names.get(table).ok_or(format!("no {table}"))?; Ok(m.tables[t].iter().filter_map(|(k, v)| match v { Value::Text(v) => Some((k.clone(), v.parse().ok()?)), _ => None }).collect()) })
}
/// Shadows.lua: how much farther than 75 m towards the sun the game's shadow map starts, for every field of a grid over the city. More where tall buildings stand
fn shades(b: &[u8]) -> Res<Vec<f32>> {
    let made = script(b)?; let t = *made.names.get("lightOffsetsTable").ok_or("no lightOffsetsTable")?; let mut out = vec![];
    for i in 1..=20 { let Some(Value::Table(row)) = made.get(t, &i.to_string()) else { return Err("a table of shadows of an unknown size".into()) }; for j in 1..=20 { let Some(Value::Text(v)) = made.get(*row, &j.to_string()) else { return Err("a table of shadows of an unknown size".into()) }; out.push(v.parse().map_err(|_| "a table of shadows without numbers")?); } }
    Ok(out)
}
/// Tokens and garages from the game's scripts. A table without what it needs is a mistake: then the program does without, but says so in the log
fn point(m: &Made, t: usize, key: &str) -> Option<[f64; 3]> { let Some(Value::Table(v)) = m.get(t, key) else { return None }; let n = |k: &str| match m.get(*v, k) { Some(Value::Text(s)) => s.parse::<f64>().ok(), _ => None }; Some([n("1")?, n("2")?, n("3")?]) }
fn tokens(b: &[u8]) -> Res<Vec<Token>> {
    let m = made(b, true)?; let all = *m.names.get("collectableLookupTable").ok_or("no list of tokens")?; let mut out = vec![];
    for (_, v) in &m.tables[all] { let Value::Table(chapter) = v else { continue }; for (id, v) in &m.tables[*chapter] { if let Value::Table(t) = v { out.push(Token { id: id.parse().map_err(|_| "a token without a number")?, at: point(&m, *t, "position").ok_or("a token without a place")? }); } } }
    out.sort_by_key(|t| t.id); if out.windows(2).any(|w| w[0].id == w[1].id) { return Err("two tokens with one number".into()); } if out.is_empty() { return Err("no tokens".into()); } Ok(out)
}
/// What stands on the map to be done. The game shows those the player has unlocked, white when done; here every one is open and none is done
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Challenge, Activity, Dare }
/// The filter of the game's map: activityFilterID 1 to 3 in targetstyles.lua
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Way { Speed, Chase, Stunt }
#[derive(Clone, Debug)] pub struct Event { pub at: [f64; 3], pub kind: Kind, pub way: Way }
/// The pictures of what is not done yet (newGadgetID, gadgetID in targetstyles.lua), in the order of `Event::sign`
pub const ON_MAP: [u16; 9] = [300, 301, 302, 285, 282, 287, 288, 200, 251];
impl Event {
    /// iconType of the game's scripts. The scripts know no other
    fn named(icon: &str, at: [f64; 3]) -> Option<Event> {
        let (kind, rest) = [("challenge", Kind::Challenge), ("movie", Kind::Challenge), ("standard", Kind::Activity), ("dare", Kind::Dare)].into_iter().find_map(|(n, k)| Some((k, icon.strip_prefix(n)?)))?;
        let way = match rest { "Race" | "TeamRace" | "TimeTrial" | "Speed" => Way::Speed, "Escape" | "Getaway" | "Action" | "Takedown" => Way::Chase, "Drift" | "Stunt" | "CheckpointTrial" => Way::Stunt, _ => return None }; Some(Event { at, kind, way })
    }
    pub fn sign(&self) -> usize { match self.kind { Kind::Challenge => self.way as usize, Kind::Activity => 3 + self.way as usize, Kind::Dare => 6 } }
}
/// Everything with a place in one of the game's three lists. A challenge of a film has none: it is started in a garage
fn events(b: &[u8], name: &str) -> Res<Vec<Event>> {
    let m = made(b, true)?; let mut left = vec![*m.names.get(name).ok_or_else(|| format!("no {name}"))?]; let mut out = vec![];
    while let Some(t) = left.pop() {
        if let (Some(Value::Text(icon)), Some(at)) = (m.get(t, "iconType"), point(&m, t, "position")) { out.push(Event::named(icon, at).ok_or_else(|| format!("{name}: an unknown sign {icon}"))?); continue; }
        left.extend(m.tables[t].iter().filter_map(|(_, v)| if let Value::Table(t) = v { Some(*t) } else { None }));
    }
    if out.is_empty() { Err(format!("{name} is empty")) } else { Ok(out) }
}
fn depots(b: &[u8]) -> Res<Vec<Depot>> {
    let m = made(b, true)?; let all = *m.names.get("locations").ok_or("no list of garages")?;
    let out = m.tables[all].iter().filter_map(|(_, v)| if let Value::Table(t) = v { Some(*t) } else { None }).map(|t| { let said = |k: &str| match m.get(t, k) { Some(Value::Text(s)) => Some(s.clone()), _ => None }; let n = |k: &str| said(k)?.parse::<f64>().ok(); Some(Depot { id: n("ID")? as u32, name: said("name")?, at: point(&m, t, "position")?, out: point(&m, t, "spawnPosition")?, heading: n("heading")?.to_degrees(), price: n("price")? as u32 }) }).collect::<Option<Vec<_>>>().ok_or("a garage without its numbers")?;
    if out.is_empty() { Err("no garages".into()) } else { Ok(out) }
}
/// The values of `name[number].key`, as text
fn table(b: &[u8], name: &str) -> Res<HashMap<u32, HashMap<String, String>>> {
    let Made { tables, names } = script(b)?; let plain = |t: usize| tables[t].iter().filter_map(|(n, v)| if let Value::Text(v) = v { Some((n.clone(), v.clone())) } else { None }).collect();
    Ok(tables[*names.get(name).ok_or(format!("no {name}"))?].iter().filter_map(|(n, v)| if let Value::Table(t) = v { Some((n.parse().ok()?, plain(*t))) } else { None }).collect())
}
/// One of the game's moods and the number of its colour table. The names are the game's
fn mood(m: &Made, name: &str) -> Res<(Air, usize)> {
    let Some(Value::Table(t)) = m.names.get("moodList").and_then(|l| m.get(*l, name)) else { return Err(format!("the game has no mood {name}")) }; let said = |k: &str| format!("the mood {name} has no {k}"); let number = |v: Option<&Value>| if let Some(Value::Text(s)) = v { s.parse::<f32>().ok() } else { None };
    let n = |k: &str| number(m.deep(*t, k)).ok_or_else(|| said(k)); let c = |k: &str| if let Some(Value::Table(v)) = m.deep(*t, k) { let p = ["1", "2", "3"].map(|i| number(m.get(*v, i))); if let [Some(x), Some(y), Some(z)] = p { Ok([x, y, z]) } else { Err(said(k)) } } else { Err(said(k)) };
    let (lo, hi, fog) = (c("ambientColourLowerBound")?, c("ambientColourUpperBound")?, c("fogColour")?); let both = |f: fn(f32, f32) -> f32| [0, 1, 2].map(|i| f(lo[i], hi[i]));
    // the running game gives the glow one number for all three colours (Fog and LastChapter have different ones in the file)
    // of the reflection on cars 3/4 depends on the light: shared between the sun and the sky by how bright they are (the numbers of the clear day in the running game: 0.6383, 0.1117)
    let bright = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; let (sun, all) = (bright(c("directionalLightColour")?), bright(both(|a, b| (a + b) / 2.))); let part = 0.75 / (sun + all).max(1e-6);
    Ok((Air { mirror: [sun * part, all * part, n("vehEnvmapmultiplier")?], boost: c("vehColourBoost")?[0], pane: n("envmapmultiplier")?, sun: c("directionalLightColour")?, sky_up: n("SkyParameters_fDbgExposureControl")?.exp2(), sky_grey: number(m.deep(*t, "saturationDesatScale")).unwrap_or(0.), sky: 0, sky_turn: 0., sky_sun: [0.; 3], clear: 0, spec: c("specularLightColour")?, sky_mix: n("SkyParameters_fBlendingLevel")?, car_spec: c("vehSpecularLightColour")?, haze_near: 1000. / n("fogFarDistance")?.max(1.), around: both(|a, b| (a + b) / 2.), haze_most: n("fogFarValue")? / 100., half: both(|a, b| (b - a) / 2.),
        lut: 0, haze: fog, grain: n("ppeFilmGrain")? / 2., sky_to: c("SkyParameters_vBlendingTargetColour")?, grain_from: n("ppeFilmGrainThreshold")?, bloom: [c("bloomTintColour")?[0]; 3], glow_from: n("bloomThreshold")?, tone: [n("middlegrey")?, n("PostProcessParameters_HDRTonemapOffset")?, n("PostProcessParameters_HDRTonemapClampMax")?, n("maxluminance")?], border: [n("ppeEdgeVignette")?, n("ppeEdgeVignetteBorder")?.max(1.)] }, n("idColourGrading")? as usize))
}
/// The skies the moods use, from Install/skies.sp. One item is a dome of 149 points with two pictures: colour (DXT1) and brightness (one channel). Light = (4 x colour x brightness)^2, as in its shader Sky_PS
fn skies(game: &Path) -> Res<Vec<Sky>> {
    let mut names: Vec<&'static str> = MOODS.iter().map(|m| m.2).collect(); names.sort(); names.dedup(); let s = Pack::open(&game.join("Install/skies.sp"))?; let mut found = vec![];
    for e in root(&s)?.iter().filter(|e| e.is("SPOI")) { let r = e.down(&s, &["MDXN", "DRSP"])?; let path = text(&r.down(&s, &["MACO", "MATX"])?.read(&s)?); if let Some(n) = names.iter().find(|n| path.rsplit(['\\', '/']).nth(1) == Some(**n)) { found.push((*n, r)); } }
    if found.len() != names.len() { return Err("some of the skies are not there".into()); }
    let light: Vec<u16> = (0..=65025u32).map(|p| to_half((p as f64 / 65025. * 4.).powi(2))).collect(); let (s, light) = (&s, &light);
    std::thread::scope(|t| found.into_iter().map(|(name, r)| t.spawn(move || {
        let mut two = vec![]; for e in r.kids(s)?.iter().filter(|e| e.is("TEXC")) { two.push(Dds { bytes: e.down(s, &["DXTC"])?.read(s)?.into_owned() }); }
        let [colour, bright] = &two[..] else { return Err("a sky without two pictures".into()) }; let (c, b) = (colour.rgba()?, &bright.bytes[128..]); if (c.w, c.h, bright.w(), bright.h()) != (2048, 512, 2048, 512) || b.len() < 2048 * 512 { return Err("a sky of an unknown size".into()); }
        let px: Vec<u16> = c.px.chunks_exact(4).zip(b).flat_map(|(c, &b)| { let l = |i: usize| light[c[i] as usize * b as usize]; [l(0), l(1), l(2), 0x3C00] }).collect();
        let v = r.down(s, &["VXCK", "VXDT"])?.read(s)?; let (x, z, u) = v.chunks_exact(20).map(|p| (f32_(p, 0), f32_(p, 8), f32_(p, 12))).find(|p| p.0.hypot(p.1) > 1.).ok_or("a sky without a shape")?; let turn = (u - x.atan2(z) / std::f32::consts::TAU).rem_euclid(1.);
        let mut best = (0., 0, 0); for by in 0..32 { for bx in 0..64 { let sum: f32 = (0..256).map(|i| { let p = &px[((by * 16 + i / 16) * 2048 + bx * 32 + i % 16 * 2) * 4..]; from_half(p[0]) + from_half(p[1]) + from_half(p[2]) }).sum(); if sum > best.0 { best = (sum, bx, by); } } }
        let (a, v) = (((best.1 as f32 + 0.5) / 64. - turn) * std::f32::consts::TAU, (best.2 as f32 + 0.5) / 32.); let k = RINGS.windows(2).position(|w| v < w[1].1).unwrap_or(RINGS.len() - 2); let (p, q) = (RINGS[k], RINGS[k + 1]); let up = (p.0 + (q.0 - p.0) * (v - p.1) / (q.1 - p.1)).to_radians();
        // between the clouds: the darker part of a wide piece of the sky around each point, then smoothed
        let mut clear: Vec<[f32; 3]> = (0..64 * 64).map(|i| {
            let (x, up) = (i % 64 * 32 + 16, (i / 64) as f32 * 90. / 64. + 0.7); let row = if up >= 72. { 0. } else { let k = RINGS.windows(2).position(|w| up >= w[1].0).unwrap_or(3); let (p, q) = (RINGS[k], RINGS[k + 1]); (p.1 + (q.1 - p.1) * (up - p.0) / (q.0 - p.0)) * 511. } as usize;
            let mut near: Vec<[f32; 3]> = (0..256).map(|k| { let p = &px[((row + k / 32 * 4).saturating_sub(14).min(500) * 2048 + (x + 2048 + k % 32 * 12 - 192) % 2048) * 4..]; [from_half(p[0]), from_half(p[1]), from_half(p[2])] }).collect(); let y = |c: &[f32; 3]| 0.2125 * c[0] + 0.7154 * c[1] + 0.0721 * c[2];
            near.sort_by(|a, b| y(a).total_cmp(&y(b))); [0, 1, 2].map(|j| near[20..110].iter().map(|c| c[j]).sum::<f32>() / 90.)
        }).collect();
        for _ in 0..3 { clear = (0..64 * 64usize).map(|i| [0, 1, 2].map(|j| (0..35).map(|k| clear[(i / 64 + k / 7).saturating_sub(2).min(63) * 64 + (i % 64 + 61 + k % 7) % 64][j]).sum::<f32>() / 35.)).collect(); }
        let clear = clear.iter().flat_map(|c| [to_half(c[0] as f64), to_half(c[1] as f64), to_half(c[2] as f64), 0x3C00]).collect();
        Ok(Sky { name, px, clear, turn, sun: [a.sin() * up.cos(), up.sin(), a.cos() * up.cos()] })
    })).collect::<Vec<_>>().into_iter().map(|t| t.join().map_err(|_| "a damaged sky".to_string())?).collect())
}
/// Rings of the dome: degrees above the horizon and the row of the picture. The same for all of them
const RINGS: [(f32, f32); 5] = [(72., 0.), (54., 0.1917), (36., 0.4127), (18., 0.6912), (-0.573, 1.)];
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
        let file = |n: &str| { let p = game.join("media").join(n); Pack::open(&p)?.whole() }; let mut fonts = fonts(game)?; let mut font = |n: &str| { let k = fonts.keys().find(|k| k.starts_with(n)).cloned().ok_or(format!("no font {n}"))?; fonts.remove(&k).ok_or(format!("no font {n}")) };
        let misc = file("SfxMisc.fchunk")?; let at = |id: [u8; 8]| find(&misc, &id, 0).and_then(|o| find(&misc, b"DDS ", o)).ok_or("no colour table or grain in SfxMisc.fchunk"); // found by the ids Driver.exe asks for
        let colours = |i: usize| -> Res<Vec<u8>> { let [a, b, c] = *TABLES.get(i).ok_or("a mood with an unknown colour table")?; Ok(misc.get(at([0x00, 0x12, 0xe1, a, b, c, 0x8c, 0x2d])? + 128..).and_then(|b| b.get(..16384)).ok_or("the colour table ends too early")?.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 255]).collect()) };
        let noise = Dds::after(&misc, at([0x00, 0x13, 0x12, 0x03, 0x6e, 0xd5, 0x22, 0x2b])?)?.rgba()?; if (noise.w, noise.h) != (128, 128) { return Err("the film grain has an unknown size".into()); }
        let spots = |id: [u8; 8], n: usize| -> Res<Dds> { let d = Dds::after(&misc, at(id)?)?; if (d.w(), d.h()) == (n, n) { Ok(d) } else { Err("the spots of the windows or the ground have an unknown size".into()) } }; let spots = [spots([0x00, 0x13, 0x0b, 0x03, 0xdf, 0xe5, 0x5a, 0x29], 32)?, spots([0x60, 0x13, 0x0b, 0x96, 0xd7, 0x0d, 0x8b, 0x2a], 64)?];
        let blob = Dds::after(&misc, at([0x00, 0x12, 0x25, 0x26, 0x41, 0x99, 0xae, 0x21])?)?; if (blob.w(), blob.h()) != (128, 256) { return Err("the shadow under a car has an unknown size".into()); }
        let gui = file("GUI_SinglePlayer.fchunk")?; let mut o = 0; let arrows = loop { let q = find(&gui, b"DDS \x7c\0\0\0", o).ok_or("no arrow for the map")?; if (u32_(&gui, q + 12), u32_(&gui, q + 16)) == (128, 256) { break Dds::after(&gui, q)?.rgba()?; } o = q + 4; };
        let puffs = file("SfxParticles.fchunk")?; let smoke = Dds::after(&puffs, find(&puffs, b"TemplateFrame4x1burnout", 0).ok_or("no smoke")?)?.rgba()?; let fumes = Dds::after(&puffs, find(&puffs, &[0x00, 0x12, 0x1a, 0x6b, 0x7b, 0x94, 0xca, 0x20], 0).ok_or("no exhaust smoke")?)?.rgba()?; let wanted = crate::map::shots(game).unwrap_or_else(|e| { crate::log!("What things throw: {e}"); HashMap::new() }); let bits = crate::effects::Effects::read(&puffs, &wanted.values().flat_map(|l| l.iter().map(|s| s.event)).chain([crate::effects::GLASS, crate::effects::BITS, crate::effects::SPARKS, crate::effects::LAMP]).collect())?;
        let scripts = file("ScriptsLuaScripts.fchunk")?; let part = |name: &str| -> Res<&[u8]> { let mut o = 0; loop { let q = find(&scripts, format!("{name}\0").as_bytes(), o).ok_or(format!("no {name} in the scripts"))?; if let Some(h) = scripts[q.saturating_sub(400)..q].windows(5).rposition(|w| w == b"\x1bLuaQ") { return Ok(&scripts[q.saturating_sub(400) + h..]); } o = q + 4; } };
        let stats = table(part("vehiclestats\\vehiclestats.lua")?, "vehicleStats")?; let made = script(part("moods\\data\\moods.lua")?)?; let moods = MOODS.iter().map(|m| { let (air, i) = mood(&made, m.0)?; Ok((air, colours(i)?)) }).collect::<Res<Vec<_>>>()?;
        let (plates, texts, skies) = (font("vehicles_font")?, strings(game, 0)?, /* the names of cars stay English: their order is the one of the small pictures (icons.rs) */ skies(game).map_err(|e| format!("skies.sp: {e}"))?);
        let or = |what: &str, e: String| crate::log::note(&format!("{what}: {e}")); let tokens = part("collectableprogression.lua").and_then(tokens).unwrap_or_else(|e| { or("tokens", e); vec![] }); let events = [("activitiesprogression.lua", "activitiesLookupTable"), ("challengeprogression.lua", "challengeLookupTable"), ("dareprogression.lua", "dareLookupTable")].into_iter().flat_map(|(file, name)| part(file).and_then(|b| events(b, name)).unwrap_or_else(|e| { or("what stands on the map", e); vec![] })).collect(); let depots = part("garages\\data\\data.lua").and_then(depots).unwrap_or_else(|e| { or("garages", e); vec![] });
        let mut offers: Vec<Offer> = stats.iter().filter_map(|(id, s)| { let n = |k: &str| s.get(k)?.parse::<f64>().ok(); (s.get("Selectable").is_some_and(|v| v == "true")).then_some(())?; Some(Offer { car: *id, price: n("Price").filter(|p| *p > 0.)? as u32, garage: n("UnlockedInGarage").unwrap_or(0.) as u32 }) }).collect(); offers.sort_by_key(|o| (o.price, o.car)); let token = crate::map::emblems(game).unwrap_or_else(|e| { or("the signs of a token", e); [0, 1].map(|_| crate::map::Emblem { image: Image { w: 1, h: 1, px: vec![0; 4] }, reach: 1., veil: None }) });
        let labels = stats.into_iter().map(|(id, s)| {
            let said = |k: &str| s.get(k).and_then(|v| v.strip_prefix("ID:")).and_then(|n| n.parse().ok()).and_then(|n: u32| texts.get(&n)).cloned().unwrap_or_default(); let plate = |k: &str| s.get(k).and_then(|v| v.parse().ok()).and_then(|n: u32| plates.glyphs.get(&n)).copied().filter(|g| g.from[2] > 0. && g.from[3] > 0.);
            (id, Label { card: s.get("Picture1").cloned(), make: said("ManufacturerName"), model: said("ModelName"), year: s.get("Year").cloned().unwrap_or_default(), badge: plate("Manufacturer"), plate: plate("Model"), signs: ["Manufacturer", "Model"].map(|k| s.get(k).and_then(|v| v.parse().ok()).and_then(char::from_u32).map(String::from).unwrap_or_default()), rates: ["Speed", "Strength", "Drift"].map(|k| s.get(k).and_then(|v| v.parse().ok()).unwrap_or(0.)) })
        }).collect();
        let heights = ["Zap", "TopZap2", "TopZap3", "TopZap4"].iter().map(|m| { let (air, i) = mood(&made, m)?; Ok((air, colours(i)?)) }).collect::<Res<Vec<_>>>().unwrap_or_else(|e| { or("moods of Shift", e); vec![] });
        let departures = part("garages\\data\\data.lua").and_then(|loc| departures::Departures::read(loc,part("garagesystem.lua")?,part("challengeprogression.lua")?))
            .unwrap_or_else(|e| { #[cfg(test)] eprintln!("Garage exit bindings: {e}"); or("garage exits",e); Default::default() });
        Ok(Media { departures, spots, blob, moods, heights, skies, noise: noise.px.chunks_exact(4).map(|p| p[1]).collect(), digits: font("digital")?, letters: signed(font("Agency")?)?, plates: plates.sheet, arrows, smoke, fumes, bits, garages: garages(&scripts)?, tokens, depots, disc: crate::map::hotspot::disc(game).map_err(|e| or("the disc on the road", e)).ok(), markers: crate::map::hotspot::read(game).map_err(|e| or("garage lights", e)).ok(), events, badges: crate::map::gadgets(game, &ON_MAP).unwrap_or_else(|e| { or("the signs on the map", e); vec![] }), offers, token, shades: shades(part("common\\\\shadows.lua")?).map_err(|e| format!("shadows.lua: {e}"))?, labels })
    }
}
#[cfg(test)] mod tests {
    use super::*;
    /// 37 places of challenges and films are not all of them: those of films without a place are left out
    #[test] fn what_stands_on_the_map() {
        let Ok(game) = crate::data::need_game() else { return }; let m = Media::load(&game).unwrap(); let n = |k: Kind| m.events.iter().filter(|e| e.kind == k).count();
        assert_eq!(n(Kind::Activity), 50); assert_eq!(n(Kind::Dare), 80); assert_eq!(m.badges.len(), ON_MAP.len()); println!("{} challenges", n(Kind::Challenge));
        let e = |s: &str| Event::named(s, [0.; 3]).map(|e| (e.way, ON_MAP[e.sign()])); assert_eq!(e("standardTakedown"), Some((Way::Chase, 282))); assert_eq!(e("movieStunt"), Some((Way::Stunt, 302))); assert_eq!(e("dareSpeed"), Some((Way::Speed, 288))); assert_eq!(e("story"), None);
    }
}
