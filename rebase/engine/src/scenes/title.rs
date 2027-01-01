//! The main menu of the game (GUI_FrontEnd, page Main Menu) and its legal screen (GUI_Permanent, page loading, scene legal_screen). On a PC the game leaves out the split screen and moves the rows below it up, seen in the running game (2026-12-31).
use super::{pause::Layer, *};

/// What a row stands for, its text on the page, its number in the names of the bars. The page has a row of its own for the settings called Media
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Door { Story, Online, Challenges, Settings, Extras, Quit }
const DOORS: [(Door, &str); 6] = [(Door::Story, "Text.MainMenu_StoryMode"), (Door::Online, "Text.MainMenu_Multiplayer"), (Door::Challenges, "Text.MainMenu_Challenges"), (Door::Settings, "Text.MainMenu_Media"), (Door::Extras, "Text.MainMenu_Extras"), (Door::Quit, "Text.QUIT GAME")];
/// The numbers of their bars in the names of the scenes
const BARS: [usize; 6] = [1, 2, 4, 5, 7, 8];
/// How far the rows below the split screen move
const UP: V2 = [-0.003, -0.0495];
/// Nothing of ReDSF is behind these two
fn shut(d: Door) -> bool { matches!(d, Door::Online | Door::Challenges) }

const LOGO: u64 = 0x29288E83082B1200;
/// How large the longer name is, so that it ends where the game's does and begins inside the screen
const NAME: f64 = 0.82;
/// How much wider and higher the picture gets with two letters more
const MORE: [usize; 2] = [166, 18];
/// The game's name with RE before it, the user's wish. The two letters are taken out of the game's own picture on the player's computer and put on the line the others stand on; the sign of a registered trademark goes, this name is none. None: another picture than the one of 1.04
fn redriver(p: &crate::png::Image) -> Option<crate::png::Image> {
    let (w, h) = (p.w, p.h); if (w, h) != (512, 128) { return None; } let a = |x: usize, y: usize| p.px[(y * w + x) * 4 + 3];
    let mut part = vec![0u16; w * h]; let mut all: Vec<[usize; 5]> = vec![]; // left, right, top, bottom, how many
    for i in 0..w * h {
        if part[i] > 0 || a(i % w, i / w) < 128 { continue; } let n = all.len() as u16 + 1; let mut q = vec![i]; part[i] = n; let mut b = [w, 0, h, 0, 0];
        while let Some(i) = q.pop() { let (x, y) = (i % w, i / w); b = [b[0].min(x), b[1].max(x), b[2].min(y), b[3].max(y), b[4] + 1]; for (u, v) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] { if u < w && v < h && part[v * w + u] == 0 && a(u, v) >= 128 { part[v * w + u] = n; q.push(v * w + u); } } } all.push(b);
    }
    let mut big: Vec<usize> = (0..all.len()).filter(|i| all[*i][3] - all[*i][2] > h / 2).collect(); big.sort_by_key(|i| all[*i][0]); let [d, r, _, _, e, last] = big[..] else { return None };
    // whose is a soft edge: of the part next to it
    let own = |x: usize, y: usize| -> usize { if part[y * w + x] > 0 { return part[y * w + x] as usize; } let near = |s: usize| (y.saturating_sub(s)..(y + s + 1).min(h)).flat_map(move |v| (x.saturating_sub(s)..(x + s + 1).min(w)).map(move |u| v * w + u)).map(|i| part[i]).find(|n| *n > 0); near(1).or(near(2)).map_or(0, usize::from) };
    let foot = |i: usize| [all[i][0] as f64, all[i][3] as f64]; let lean = (foot(d)[1] - foot(e)[1]) / (foot(e)[0] - foot(d)[0]); let step = |i: usize, next: usize| foot(next)[0] - foot(i)[0];
    let x = foot(d)[0] - step(e, last); let places = [(e, x), (r, x - step(r, big[2]))]; let mut out = crate::png::Image { w: w + MORE[0], h: h + MORE[1], px: vec![0; (w + MORE[0]) * (h + MORE[1]) * 4] };
    let mut put = |i: usize, by: [i32; 2]| { for y in 0..h { for x in 0..w { if a(x, y) == 0 || own(x, y) != i + 1 { continue; } let (u, v) = (x as i32 + by[0] + MORE[0] as i32, y as i32 + by[1]); if u < 0 || v < 0 || u as usize >= out.w || v as usize >= out.h { continue; } let (from, to) = ((y * w + x) * 4, (v as usize * out.w + u as usize) * 4); if out.px[to + 3] < p.px[from + 3] { out.px[to..to + 4].copy_from_slice(&p.px[from..from + 4]); } } } };
    for i in (0..all.len()).filter(|i| all[*i][0] < all[last][1] || all[*i][3] > h / 4) { put(i, [0, 0]); } for (i, x) in places { let by = x - foot(i)[0]; put(i, [by.round() as i32, (-by * lean).round() as i32]); } Some(out)
}

/// The longer name in the place of the game's: its right end stays, and the two yellow lines below go on to where SAN begins now. Gives the picture that belongs there
fn rename(s: &mut Stage, logo: &str, uid: u64) -> Option<(u64, crate::png::Image)> {
    let n = s.page.pictures.get(&uid)?.rgba().ok().and_then(|p| redriver(&p))?; let o = &mut s.page.objects[*s.page.names.get(logo)?]; let old = o.size; let size = [n.w as f64 * NAME, n.h as f64 * NAME]; o.size = size; if o.part.is_some() { o.part = Some([size[0] / WIDE, size[1] / TALL]); }
    let a = o.anchor.unwrap_or_default(); let corner = [old[0] - size[0], 128. * (1. - NAME) * 0.95 - 8.]; s.nudge(logo, [(corner[0] + a[0] * (size[0] - old[0])) / WIDE, (corner[1] + a[1] * (size[1] - old[1])) / TALL]);
    for bar in ["Msh.yellowBarUnderline", "yellowBar_logoUnderline"] { s.nudge(bar, [46. / WIDE, -4.6 / TALL]); } Some((uid, n))
}
fn named(s: &mut Stage, name: &mut Option<(u64, crate::png::Image)>) -> Res<()> { if let Some((uid, n)) = name.take() { s.tex.insert(uid, Image::picture(n.w, n.h, &n.px, RGBA8, true)?); } Ok(()) }

pub struct Title { /* the name, until it is on the graphics card */ name: Option<(u64, crate::png::Image)>, page: Layer, cursor: Layer, lit: Option<usize> }
impl Title {
    pub fn read(game: &Path) -> Res<Self> {
        guarded("the main menu of the game", || {
            let book = Book::open(game, "FrontEnd", "Main")?; let mut page = Layer::new(&book, "Main Menu")?; let cursor = Layer::new(&book, "PC_mouse_cursor")?; let s = &mut page.stage;
            for (_, n) in DOORS { if !s.page.names.contains_key(n) { return Err(format!("no row {n}")); } }
            for n in ["Text.Split_Screen", "Text.dev_menu", "Text.MainMenu_Uplay", "Spr.Radio_Icon", "Text.NewsTickerScroller", "Text.MainMenu_Link", "Text.MainMenu_XboxLiveParty", "story_new", "challenge_new"] { s.hide(n, true); }
            for n in 1..7 { s.hide(&format!("button{n}_null_select"), true); s.hide(&format!("button{n}_null_deselect"), true); } s.lay("SplitScreenToggleHolder", UP); s.say("Text.Txt.PC_VersionNumber", concat!("ReDSF ", env!("CARGO_PKG_VERSION")));
            let name = rename(s, "logo", LOGO);
            Ok(Self { name, page, cursor, lit: None })
        })
    }
    pub fn speak(&mut self, words: &HashMap<u32, String>) { self.page.stage.speak(words); }
    /// The texts as they stand on the page; the settings get theirs from ReDSF
    pub fn rows(&self) -> impl Iterator<Item = (Door, String, bool)> + '_ { let p = &self.page.stage.page; DOORS.iter().map(move |(d, n)| (*d, match &p.objects[p.names[*n]].what { What::Words { text, .. } => text.clone(), _ => String::new() }, shut(*d))) }
    pub fn open(&mut self) { self.lit = None; let s = &mut self.page.stage; s.on.clear(); s.play("Main"); s.play("in_start"); for n in 1..7 { s.hide(&format!("button{n}_null_select"), true); s.hide(&format!("button{n}_null_deselect"), true); } }
    /// x, y in units of a screen 1280 x 720
    pub fn hit(&self, x: f64, y: f64) -> Option<usize> { let p = &self.page.stage.page; DOORS.iter().position(|(d, n)| { let mut q = p.objects[p.names[*n]].place; if !matches!(d, Door::Story | Door::Online) { for k in 0..2 { q[k] += UP[k]; } } x < (q[0] + 0.025) * WIDE && x > (q[0] - 0.21) * WIDE && (y / TALL - q[1]).abs() < 0.0245 }) }
    /// The bar fades away from the old row and comes to this one
    fn choose(&mut self, at: usize) {
        let s = &mut self.page.stage;
        if self.lit != Some(at) { if let Some(old) = self.lit { s.hide(&format!("button{}_null_select", old + 1), true); s.stop(&format!("button{}_select", BARS[old])); s.hide(&format!("button{}_null_deselect", old + 1), false); s.play(&format!("button{}_deselect", BARS[old])); } s.hide(&format!("button{}_null_deselect", at + 1), true); s.stop(&format!("button{}_deselect", BARS[at])); s.hide(&format!("button{}_null_select", at + 1), false); s.repeat(&format!("button{}_select", BARS[at])); /* it begins and ends at the same brightness: a breath that goes on, as in the pause menu */ self.lit = Some(at); }
    }
    pub fn ready(&mut self, dt: f64, at: usize, settings: &str, point: Option<V2>) -> Res<()> {
        let s = &mut self.page.stage; named(s, &mut self.name)?; s.say("Text.MainMenu_Media", settings); self.choose(at); let s = &mut self.page.stage;
        for (i, (d, n)) in DOORS.iter().enumerate() { let o = s.page.names[*n]; let c = if shut(*d) { 0.4 } else if i == at { 0. } else { 1. }; for k in 59..=61 { s.channels.insert((o, k), c); } }
        s.step(dt * self.page.fps / 60.); self.page.ready()?; let c = &mut self.cursor.stage; c.hide("Spr.PC_mouse", point.is_none()); if let Some([x, y]) = point { c.lay("Spr.PC_mouse", [x / WIDE, y / TALL]); } self.cursor.ready()
    }
    /// For a picture: the rows and the bar have come in
    pub fn still(&mut self, at: usize) { let s = &mut self.page.stage; s.hide(&format!("button{}_null_select", at + 1), false); self.lit = Some(at); s.step(2.); s.repeat(&format!("button{}_select", BARS[at])); s.step(0.3); }
    pub fn draw(&self, w: i32, h: i32) { self.page.draw(w, h); self.cursor.draw(w, h); }
}
/// The game's loading screen: the number plate, the name, what is being loaded, the arrow that runs down. It stands at once as the game shows it after its first second, because here a picture comes only with every step of the loading
pub struct Loading { page: Layer, name: Option<(u64, crate::png::Image)>, last: std::time::Instant }
const PLATE: u64 = 0x2CD72DDB487C1220;
impl Loading {
    pub fn read(game: &Path) -> Res<Self> { guarded("the loading screen of the game", || { let words = crate::media::strings(game, crate::lang::now())?; let book = Book::open(game, "Permanent", "loading")?; let mut page = Layer::new(&book, "loading")?; let s = &mut page.stage; for n in ["loading_screen", "loading_solo"] { if !s.has(n) { return Err(format!("no scene {n}")); } } let name = rename(s, "Spr.logo", PLATE); s.speak(&words); s.on.clear(); s.play("loading_screen"); s.step(2.); s.stop("loading_solo"); s.repeat("loading_solo"); Ok(Self { page, name, last: std::time::Instant::now() }) }) }
    /// what: the part that is loaded now; more: a line below it
    pub fn ready(&mut self, what: &str, more: &str, (w, h): (i32, i32)) -> Res<()> {
        let dt = self.last.elapsed().as_secs_f64().min(0.5); self.last = std::time::Instant::now(); let s = &mut self.page.stage; named(s, &mut self.name)?; s.say("Hint_title", what); s.say("Text.dummy string", more); let k = unit(w, h, false); let by = [(w as f64 / k - WIDE) / 2., (h as f64 / k - TALL) / 2.]; for n in ["loading_screen", "loading_solo"] { s.shift(n, by); } s.step(dt); self.page.ready()
    }
    pub fn draw(&self, w: i32, h: i32) { self.page.draw(w, h); }
}
/// Pictures of the game for ReDSF's own menu and its loading screens: the longer name, the sign that turns while the game saves. For the first start also what is left on the PC of the installation screen of the consoles
pub struct Parts { pub name: Option<crate::png::Image>, pub ring: Option<crate::png::Image>, pub dot: Option<crate::png::Image>, pub car: Option<crate::png::Image>, /* INSTALLING, in the player's language */ pub word: Option<String> }
const RING: u64 = 0x292CCDB11E211200; const DOT: u64 = 0x29D0F41B10601250; const CAR: u64 = 0x2D76B1531A5F1260; const INSTALLING: u32 = 221018;
impl Parts {
    /// The PC version has neither the page nor the photo of the console's screen, only its word and its sign. The car is the one of the pause menu, in nearly the same view, made silver here
    pub fn read(game: &Path, first: bool) -> Res<Self> {
        guarded("the pictures for the menu", || {
            let book = Book::open(game, "Permanent", "loading")?; let of = |b: &Book, id: u64| b.pictures.get(&id).and_then(|p| p.rgba().ok());
            let car = if first { Book::open(game, "SinglePlayer", "Pause").map_err(|e| crate::log::note(&e)).ok().and_then(|b| of(&b, CAR)).map(silver) } else { None }; let word = if first { crate::media::strings(game, crate::lang::now())?.remove(&INSTALLING) } else { None };
            Ok(Self { name: of(&book, PLATE).and_then(|p| redriver(&p)), ring: of(&book, RING), dot: of(&book, DOT), car, word })
        })
    }
}
/// Without its colour, brighter in the dark parts, a little blue
fn silver(mut p: crate::png::Image) -> crate::png::Image { for q in p.px.chunks_exact_mut(4) { let l = (0.3 * q[0] as f64 + 0.59 * q[1] as f64 + 0.11 * q[2] as f64) / 255.; let l = 0.1 + 0.9 * l.powf(0.62); for (c, k) in q.iter_mut().zip([0.82, 0.92, 1.]) { *c = (l * k * 255.) as u8; } } p }
/// The page with the disclaimer and the copyright, which the game shows for 5 s (0x799B70)
pub struct Legal { page: Layer }
impl Legal {
    pub fn read(game: &Path, words: &HashMap<u32, String>) -> Res<Self> { guarded("the legal screen of the game", || { let book = Book::open(game, "Permanent", "loading")?; let mut page = Layer::new(&book, "loading")?; if !page.stage.has("legal_screen") { return Err("it is not there".into()); } page.stage.speak(words); page.stage.on.clear(); page.stage.play("legal_screen"); Ok(Self { page }) }) }
    pub fn ready(&mut self, dt: f64, (w, h): (i32, i32)) -> Res<()> { let k = unit(w, h, false); self.page.stage.shift("legal_screen", [(w as f64 / k - WIDE) / 2., (h as f64 / k - TALL) / 2.]); self.page.stage.step(dt * self.page.fps / 60.); self.page.ready() }
    pub fn draw(&self, w: i32, h: i32) { self.page.draw(w, h); }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn the_name_has_two_letters_more() {
        let Ok(game) = crate::data::need_game() else { return }; let book = Book::open(&game, "FrontEnd", "Main").unwrap(); let old = book.pictures[&LOGO].rgba().unwrap(); let new = redriver(&old).unwrap(); let ink = |p: &crate::png::Image, from: usize, to: usize| (0..p.h).flat_map(|y| (from..to).map(move |x| (x, y))).filter(|(x, y)| p.px[(y * p.w + x) * 4 + 3] > 127).count();
        if let Ok(f) = std::env::var("DSF_NAME") { std::fs::write(f, crate::png::write(&new)).unwrap(); }
        let (was, now) = (ink(&old, 0, 512), ink(&new, 0, new.w)); assert!(now > was * 5 / 4 && now < was * 3 / 2, "{was} {now}"); assert!((ink(&new, MORE[0] + 14, new.w) as f64 / ink(&old, 14, 512) as f64 - 0.99).abs() < 0.02); assert_eq!(ink(&new, 0, 3), 0); assert!(ink(&new, 3, 90) > 3000);
    }
    #[test] fn the_loading_screen_has_its_parts() { let Ok(game) = crate::data::need_game() else { return }; let l = Loading::read(&game).unwrap(); assert!(l.name.is_some(), "the name on it"); for n in ["Hint_title", "Text.dummy string", "LoadingConnectingString", "Spr.Img.Loading_BG"] { assert!(l.page.stage.page.names.contains_key(n), "{n}"); } }
    #[test] fn the_first_start_has_its_parts() {
        let Ok(game) = crate::data::need_game() else { return }; let p = Parts::read(&game, true).unwrap(); let size = |p: &Option<crate::png::Image>| p.as_ref().map(|p| (p.w, p.h)); assert_eq!((size(&p.ring), size(&p.dot), size(&p.car)), (Some((64, 64)), Some((32, 32)), Some((1024, 512)))); assert!(p.name.is_some()); assert!(p.word.is_some_and(|w| !w.is_empty())); assert_eq!(crate::media::strings(&game, 0).unwrap()[&INSTALLING], "INSTALLING");
        let p = Parts::read(&game, false).unwrap(); assert!(p.name.is_some() && p.car.is_none() && p.word.is_none());
    }
    /// The arrow runs for as long as it takes
    #[test] fn the_loading_goes_on_moving() {
        let Ok(game) = crate::data::need_game() else { return }; let mut l = Loading::read(&game).unwrap(); let s = &mut l.page.stage; let mut still = 0; let mut last = s.sheet().corners; for _ in 0..300 { s.step(1. / 30.); let now = s.sheet().corners; still += (bytes(&now) == bytes(&last)) as u32; last = now; } assert!(still < 150, "{still} of 300 pictures as the one before");
    }
    /// It gets dark and bright again, and not only once
    #[test] fn the_bar_of_the_main_menu_breathes() {
        let Ok(game) = crate::data::need_game() else { return }; let mut t = Title::read(&game).unwrap(); t.open(); t.page.stage.step(2.); t.choose(0); t.choose(1);
        let mut seen = vec![]; for _ in 0..120 { t.page.stage.step(1. / 30.); seen.push(t.page.stage.value("button2_select", "button2_select", 58).unwrap()); } for part in seen.chunks(60) { assert!(part.iter().any(|v| *v > 0.95) && part.iter().any(|v| *v < 0.5), "{part:?}"); } assert_eq!(t.page.stage.value("button1_deselect", "button1_deselect", 58), Some(0.));
    }
    #[test] fn the_main_menu_has_its_rows() {
        let Ok(game) = crate::data::need_game() else { return }; let mut t = Title::read(&game).unwrap(); t.speak(&crate::media::strings(&game, 0).unwrap());
        for (n, s) in &t.page.stage.page.scenes { if n.starts_with("button") || n == "in_start" { println!("{n}: {:?}", s.tracks.iter().map(|k| (&t.page.stage.page.objects[k.0].name, k.1)).collect::<Vec<_>>()); } }
        let rows: Vec<_> = t.rows().collect(); println!("{rows:?}"); assert_eq!(rows.iter().filter(|r| !r.2).map(|r| r.0).collect::<Vec<_>>(), [Door::Story, Door::Settings, Door::Extras, Door::Quit]);
        assert_eq!((t.hit(480., 0.398 * TALL), t.hit(480., 0.55 * TALL), t.hit(900., 300.)), (Some(0), Some(3), None)); let l = Legal::read(&game, &crate::media::strings(&game, 0).unwrap()).unwrap(); let i = l.page.stage.page.names["legal_screen"]; assert_eq!(l.page.stage.rows(i, &|_, _, d| d).unwrap().0.len(), 2, "the copyright in two lines, as in the game"); assert!(l.page.stage.plays("legal_screen"));
    }
}
