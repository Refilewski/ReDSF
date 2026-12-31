//! The game's particle effects out of `media/SfxParticles.fchunk`: what each of them says, and which effects belong to an event. How they are read and what each number does: `docs/FORMATS.md`, "Effects". What a file does not say has the program's own value (`Driver.exe`, 0x519CF0).
use crate::{math::*, pack::*}; use std::collections::{HashMap, HashSet};
/// A value with four places in a life, and when each is reached (0 to 1)
#[derive(Clone, Copy, Debug)] pub struct Keys<const N: usize> { pub to: [[f64; N]; 4], /* how far off it may be, either way */ pub off: [[f64; N]; 4], pub when: [f64; 4] }
impl<const N: usize> Keys<N> {
    /// Between the places, one after the other, as the game's shader does it
    pub fn between(&self, all: &[[f64; N]; 4], x: f64) -> [f64; N] { let mut v = all[0]; for i in 1..4 { let k = clamp((x - self.when[i - 1]) / (self.when[i] - self.when[i - 1]), 0., 1.); for n in 0..N { v[n] = mix(v[n], all[i][n], k); } } v }
    /// luck: -1 to 1, the same one for the whole life of a bit
    pub fn at(&self, x: f64, luck: f64) -> [f64; N] { self.between(&std::array::from_fn(|i| std::array::from_fn(|n| self.to[i][n] + self.off[i][n] * luck)), x) }
}
/// Bits that start on a ball around the place. at, off: how far out, the angle around, the angle down from straight up; even: spread around by their number
/// Pictures of light: a star, a spark, a streak, a flash (chosen by naymapl, pull request 4), and up to how many metres wide: the flashes of 2 to 3 m hid the whole car in light
const SHINES: [u64; 4] = [0x29E114296FA8F800, 0x2972C74521771200, 0x2976A4492A771200, 0x2973015127771200]; const SMALL: f64 = 0.7;
#[derive(Clone, Copy, Debug)] pub struct Ball { pub at: V3, pub off: V3, pub even: bool }
/// Two numbers side by side: the middle, and how far it may be off either way
#[derive(Clone, Debug)] pub struct Effect {
    pub name: String, /* its picture in `Effects::pics`, columns and rows of it */ pub pic: usize, pub cut: [u32; 2],
    /* bits in a second over the life of the source, how long that is, how many at most */ pub rate: Keys<1>, pub lasts: f64, pub most: usize,
    pub life: [f64; 2], pub mass: [f64; 2], pub size: [f64; 2], pub place: V3, pub ball: Option<Ball>, /* away from the middle so fast */ pub out: Option<[f64; 2]>, pub speed: Keys<3>,
    /* m/s², and a push that turns with the blow */ pub pull: V3, pub push: V3, /* N for each m/s */ pub drag: f64, /* how much of the wind of the city, of gusts of its own */ pub wind: [f64; 2], /* the speed it keeps when it bounces; None: it falls through the ground */ pub bounce: Option<f64>, /* no new bits when the eye is further away */ pub seen: f64,
    pub tint: Keys<4>, /* times this, only with `lit` */ pub glow: Keys<1>, pub turn: Keys<1>, pub wide: Keys<1>, pub tall: Keys<1>, pub field: Keys<1>, /* starts at any field */ pub any: bool, /* turns over also when it lies still */ pub restless: bool,
    /* a streak along its way */ pub axial: bool, /* the light of the city falls on it, darker below: how much */ pub lit: bool, pub shade: [f64; 2], /* no hard line where it meets the ground */ pub soft: bool,
    /* its picture is one of light: counts only for `beyond.rs`, in the game it covers */ pub shines: bool, /* only the trail it leaves is seen (0x514EA0) */ pub trail: bool,
}
pub struct Effects { pub all: Vec<Effect>, pub events: HashMap<u32, Vec<usize>>, pub pics: Vec<Dds> }
/// Before every name: its key and its length
const NAME: [u8; 8] = [0x4F, 0x46, 0xA0, 0xD1, 21, 0, 0, 0];
type Raw<'a> = HashMap<u32, &'a [u8]>;

/// Every effect by its number: its name and its settings, still as bytes. The number stands before the name, the settings follow as {key, length, value}
fn settings(file: &[u8]) -> HashMap<Uid, (String, Raw<'_>)> {
    let mut out = HashMap::new(); let mut from = 8;
    while let Some(o) = find(file, &NAME, from) {
        let mut p = o + 8 + 21; if p > file.len() { break; } let mut raw = Raw::new();
        while let Some(head) = file.get(p..p + 8) { let (key, n) = (u32_(head, 0), u32_(head, 4) as usize); if key == u32_(&NAME, 0) || !(1..=0x100).contains(&n) { break; } let Some(v) = file.get(p + 8..p + 8 + n) else { break }; raw.insert(key, v); p += 8 + n; }
        out.insert(u64_(file, o - 8), (text(&file[o + 8..o + 29]), raw)); from = p;
    } out
}
/// Which effects an event starts: {how many, its number, 16 bytes for each that begin with the effect's number}, and only then its name. Only those asked for
fn events(file: &[u8], known: &HashMap<Uid, (String, Raw)>, wanted: &HashSet<u32>) -> HashMap<u32, Vec<Uid>> {
    let mut out = HashMap::new(); let mut from = 0;
    while let Some(name) = find(file, b"EParticle", from) {
        from = name + 9; for n in 1..20 { let Some(head) = name.checked_sub(8 + 16 * n) else { break }; if u32_(file, head) as usize != n { continue; }
            let l: Vec<Uid> = (0..n).map(|k| u64_(file, head + 8 + 16 * k)).collect(); if l.iter().all(|u| known.contains_key(u)) { let id = u32_(file, head + 4); if wanted.contains(&id) { out.insert(id, l); } break; } }
    } out
}
/// EParticleEvent_glassSmash: glass of a car that bursts, number 3 of the list at 0x523E80
pub const GLASS: u32 = 0x7E3C82A1;
/// smallCollision (1): bits of a car that hits something; sparks (4): a car that scrapes. See `crash.rs`
pub const BITS: u32 = 0x8D7EB214; pub const SPARKS: u32 = 0x39D103F5;
/// lightSmash (23): the glass of a lamp
pub const LAMP: u32 = 0x72F8CD12;
/// Columns and rows of the pictures of a material
fn cut(file: &[u8], material: Uid) -> Res<[u32; 2]> {
    let mut from = 0; while let Some(o) = find(file, &material.to_le_bytes(), from) { from = o + 8; let near = &file[o..file.len().min(o + 0x1000)]; if find(&near[..near.len().min(200)], b"Material Header", 0).is_none() { continue; }
        return Ok([&b"g_numFramesX"[..], b"g_numFramesY"].map(|w| find(near, w, 0).and_then(|a| near.get(a + 32..a + 36)).map_or(1, |b| f32_(b, 0).clamp(1., 64.) as u32))); }
    Err("an effect without its material".into())
}
fn picture(file: &[u8], uid: Uid) -> Res<Dds> { let mut from = 0; while let Some(o) = find(file, &uid.to_le_bytes(), from) { from = o + 8; if find(&file[o..file.len().min(o + 64)], b"DDS ", 0).is_some() { return Dds::after(file, o); } } Err("an effect without its picture".into()) }

struct Of<'a>(&'a Raw<'a>);
impl Of<'_> {
    fn many(&self, key: u32) -> Option<Vec<f64>> { self.0.get(&key).filter(|b| b.len() % 4 == 0).map(|b| b.chunks_exact(4).map(|q| f32_(q, 0) as f64).collect()) }
    fn one(&self, key: u32, or: f64) -> f64 { self.many(key).and_then(|v| v.first().copied()).filter(|v| v.is_finite()).unwrap_or(or) }
    fn on(&self, key: u32, or: bool) -> bool { self.0.get(&key).map_or(or, |b| b.iter().any(|x| *x != 0)) }
    fn way(&self, key: u32, or: V3) -> V3 { self.many(key).filter(|v| v.len() > 2).map_or(or, |v| [v[0], v[1], v[2]]) }
    /// step: how many numbers a place has in the file
    fn four<const N: usize>(&self, key: u32, step: usize, or: f64) -> [[f64; N]; 4] { self.many(key).filter(|v| v.len() >= 4 * step).map_or([[or; N]; 4], |v| std::array::from_fn(|i| std::array::from_fn(|n| v[i * step + n]))) }
    /// The program keeps the four moments at least 0.01 apart (0x519C10)
    fn keys<const N: usize>(&self, [to, off, when]: [u32; 3], step: usize, or: f64) -> Keys<N> { let mut w = self.many(when).filter(|v| v.len() > 3).map_or([0., 0.33, 0.66, 1.], |v| [v[0], v[1], v[2], v[3]]); for i in 1..4 { w[i] = w[i].max(w[i - 1] + 0.01); } Keys { to: self.four(to, step, or), off: self.four(off, step, 0.), when: w } }
}
impl Effects {
    /// wanted: the numbers of the events that things of the street have
    pub fn read(file: &[u8], wanted: &HashSet<u32>) -> Res<Effects> {
        let known = settings(file);
        let named = events(file, &known, wanted); let mut uids: Vec<Uid> = named.values().flatten().copied().collect(); uids.sort(); uids.dedup();
        let (mut all, mut pics, mut sheets, mut cuts) = (vec![], vec![], HashMap::new(), HashMap::new());
        for u in &uids {
            let (name, raw) = &known[u]; let q = Of(raw); let uid = |key: u32| raw.get(&key).filter(|b| b.len() == 8).map(|b| u64_(b, 0)).ok_or_else(|| format!("{name}: no picture")); let (sheet, stuff) = (uid(0x9F43D599)?, uid(0xD40D63C0)?);
            let pic = match sheets.get(&sheet) { Some(p) => *p, None => { pics.push(picture(file, sheet)?); sheets.insert(sheet, pics.len() - 1); pics.len() - 1 } }; let cut = match cuts.get(&stuff) { Some(c) => *c, None => { let c = cut(file, stuff)?; cuts.insert(stuff, c); c } };
            let pair = |a: u32, b: u32, or: [f64; 2]| [q.one(a, or[0]), q.one(b, or[1])];
            all.push(Effect { name: name.clone(), pic, cut, rate: q.keys([0x8D594B8F, 0x15599B99, 0xFE23EAB7], 1, 100.), lasts: q.one(0x9D83CB86, 0.).max(0.), most: raw.get(&0x956BB1FA).filter(|b| b.len() == 4).map_or(0x300, |b| u32_(b, 0) as usize),
                life: pair(0x0A73172B, 0x7ADABBFE, [4., 0.]), mass: pair(0xA377013F, 0x6083922A, [1., 0.]), size: pair(0x38B47E33, 0x1CA65DBC, [0.1, 0.]), place: q.way(0x4F444454, [0.; 3]), ball: q.on(0xDC1F226B, false).then(|| Ball { at: q.way(0x8A1AE4D3, [0.; 3]), off: q.way(0x9DDF7A45, [0.; 3]), even: q.on(0x510B568E, true) }),
                out: q.on(0xAE77ECC6, false).then(|| pair(0x2C8802B1, 0xC0A893D0, [0., 0.])), speed: q.keys([0xC9EE6D46, 0x76611667, 0x1393CC9F], 4, 0.), pull: q.way(0x22295116, [0., -9.8, 0.]), push: q.way(0x0D34A6E1, [0.; 3]), drag: q.one(0x9A8AD3A3, 0.5), wind: pair(0x2B952E7C, 0x32BB820B, [1., 0.1]), bounce: q.on(0xFB571F44, false).then(|| q.one(0x80D05041, 0.3)), seen: q.one(0x1E46EF49, 256.),
                tint: q.keys([0x5F8B400B, 0x6CECD55E, 0x4B9E305F], 4, 1.), glow: { let mut g = q.keys([0xF04453C3, 0, 0x4B9E305F], 1, 1.); g.off = [[0.]; 4]; g }, turn: q.keys([0xB3A1B867, 0xF72A189A, 0x476E38F7], 1, 0.), wide: q.keys([0x13B6690B, 0x132E082A, 0x69800835], 1, 1.), tall: q.keys([0x64B1599D, 0x04551C69, 0x54E02185], 1, 1.), field: q.keys([0x95563A1D, 0x93259D1C, 0x28AD4566], 1, 0.),
                any: q.on(0x6A65ADA0, true), restless: q.on(0xDD118AAA, false), axial: q.on(0x5EA2A71E, false), lit: q.on(0xEFFC64BD, false), shade: pair(0xBA0B370A, 0x02C47047, [1., 0.]), soft: q.on(0xD4C10A35, false), trail: q.on(0x8F03D4A9, false) && q.four::<4>(0x5F8B400B, 4, 1.).iter().all(|c| c[3] <= 0.), shines: SHINES.contains(&sheet) && q.one(0x38B47E33, 0.1) * q.keys::<1>([0x13B6690B, 0x132E082A, 0x69800835], 1, 1.).to.iter().fold(0f64, |a, v| a.max(v[0])) < SMALL });
        }
        let place = |u: &Uid| uids.binary_search(u).unwrap(); Ok(Effects { events: named.iter().map(|(e, l)| (*e, l.iter().map(place).collect())).collect(), all, pics })
    }
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn keys_go_from_place_to_place() {
        let k = Keys::<1> { to: [[0.], [10.], [20.], [20.]], off: [[1.], [0.], [0.], [0.]], when: [0., 0.5, 1., 1.01] }; assert_eq!([0., 0.25, 0.5, 0.75, 1.].map(|x| k.at(x, 0.)[0]), [0., 5., 10., 15., 20.]); assert_eq!(k.at(0., -1.)[0], -1.);
    }
    /// What a car throws when it hits and when it scrapes, with the file's own numbers. Needs the game
    #[test] fn the_events_of_a_crash() {
        let Ok(g) = crate::data::need_game() else { return }; let e = Effects::read(&std::fs::read(g.join("media/SfxParticles.fchunk")).unwrap(), &[BITS, SPARKS, LAMP].into()).unwrap(); let of = |n: u32| e.events[&n].iter().map(|k| { let q = &e.all[*k]; (q.name.as_str(), q.rate.to[0][0], q.most, q.trail) }).collect::<Vec<_>>();
        assert_eq!(of(BITS), [("collision_frags_larg", 5000., 300, false), ("collision_frags_smal", 5000., 500, false)]); assert_eq!(of(SPARKS), [("sparks", 250., 334, true), ("sparks_cloud", 100., 100, false)]); assert_eq!(of(LAMP), [("headlight_glass", 1500., 500, false)]);
    }
    /// Everything the things of the street throw is in the file, with pictures and sensible numbers. Needs the game
    #[test] fn every_event_of_the_street() {
        let Ok(g) = crate::data::need_game() else { return }; let wanted: HashSet<u32> = crate::map::shots(&g).unwrap().values().flat_map(|l| l.iter().map(|s| s.event)).collect(); let e = Effects::read(&std::fs::read(g.join("media/SfxParticles.fchunk")).unwrap(), &wanted).unwrap();
        println!("{} events, {} effects, {} pictures", e.events.len(), e.all.len(), e.pics.len()); for w in &wanted { assert!(e.events.contains_key(w), "{w:x}"); } let of = |n: u32| e.events[&n].iter().map(|k| e.all[*k].name.as_str()).collect::<Vec<_>>();
        assert!(of(0xC038C1E0).contains(&"wood_frags") && of(0x23251D42).contains(&"Collision_Bin_Rubbis") && of(0x78A81617).contains(&"propglass"));
        for q in e.all.iter().filter(|q| q.shines) { println!("light: {} pic {} size {:?} wide {:?} life {:?} axial {} lit {} tint {:?}", q.name, q.pic, q.size, q.wide.to, q.life, q.axial, q.lit, q.tint.to[0]); }
        for q in &e.all { let d = &e.pics[q.pic]; assert!(q.life[0] > 0. && q.life[0] < 20. && q.size[0] > 0. && q.size[0] < 10. && q.mass[0] > 0. && (0. ..=20.).contains(&q.lasts) && q.bounce.is_none_or(|b| (0. ..=1.).contains(&b)) && d.w() as u32 >= q.cut[0], "{q:?}"); }
    }
}
