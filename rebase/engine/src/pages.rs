//! Pages of the game's own interface for scripts of mods (`ui.page` and what follows): read from the player's own files, moved by the scenes that are in them. Nothing of them is in this project.
//! Without the card: the game draws what `draw` gives (main.rs), `--mod check` only tries the names.
use crate::{pack::{guarded, Res}, scenes::{Book, Sheet, Stage}, script::Order};
use std::{collections::HashSet, path::{Path, PathBuf}, sync::{mpsc, Arc}};

/// Pages a mod can have at once; blocks that are kept in memory although nobody shows a page of them
pub const PAGES: usize = 8;
const BOOKS: usize = 2;
/// Orders that wait for a page that is still being read
const LATE: usize = 512;
/// What `ui.put` can give: its name, the number of the channel, and what one of ours is in the game's measure
pub const PUT: [(&str, u32, f64); 11] = [("x", 0, 1. / 1280.), ("y", 1, 1. / 720.), ("width", 2, 1. / 1280.), ("height", 3, 1. / 720.), ("turn", 25, std::f64::consts::PI / 180.), ("wide", 34, 1.), ("high", 35, 1.), ("red", 59, 1.), ("green", 60, 1.), ("blue", 61, 1.), ("cover", 58, 1.)];

enum Load { Comes(mpsc::Receiver<Res<Book>>), Here(Arc<Book>), Bad(String) }
struct Open { key: String, name: String, block: (String, String), page: String, stage: Option<(Stage, Arc<Book>)>, late: Vec<Order>, /* None: in the middle */ at: Option<[f64; 2]>, size: f64, colour: [f32; 4], touch: HashSet<String>, sheet: Sheet }
#[derive(Default)] pub struct Pages { open: Vec<Open>, books: Vec<((String, String), Load)>, told: HashSet<String>, language: usize, /* for tests: reads at once */ pub at_once: bool }

/// PACKAGE/BLOCK/PAGE
pub fn address(t: &str) -> Res<(&str, &str, &str)> {
    let mut l = t.splitn(3, '/'); let (Some(p), Some(b), Some(s)) = (l.next(), l.next(), l.next()) else { return Err(format!("{t}: a page is PACKAGE/BLOCK/PAGE, --mod pages lists them")) };
    if !crate::scenes::PACKAGES.contains(&p) { return Err(format!("{t}: no package {p}; there are {}", crate::scenes::PACKAGES.join(", "))); } Ok((p, b, s))
}
fn read(game: &Path, b: &(String, String)) -> Res<Book> { guarded(&format!("the interface, {}/{}", b.0, b.1), || Book::open(game, &b.0, &b.1)) }

impl Pages {
    pub fn any(&self) -> bool { !self.open.is_empty() }
    pub fn count(&self) -> usize { self.open.iter().filter(|o| o.stage.is_some()).count() }
    /// An order of `script::SET` that is about pages. None: it is not
    pub fn carry(&mut self, game: &Path, key: &str, o: &Order) -> Option<Res<()>> {
        Some(match o.what {
            "ui.page" => self.page(game, key, &o.t(0), &o.t(1)),
            "ui.place" | "ui.play" | "ui.frame" | "ui.stop" | "ui.say" | "ui.show" | "ui.put" | "ui.wear" => {
                let Some(p) = self.open.iter_mut().find(|p| p.key == key && p.name == o.t(0)) else { return Some(Err(format!("{}: no page {} is open", o.what, o.t(0)))) };
                if p.stage.is_some() { p.obey(o) } else if p.late.len() < LATE { p.late.push(o.clone()); Ok(()) } else { Err(format!("more than {LATE} orders for a page that is still being read")) }
            }
            _ => return None,
        })
    }
    fn page(&mut self, game: &Path, key: &str, name: &str, path: &str) -> Res<()> {
        let (p, b, s) = address(path)?; let block = (p.to_string(), b.to_string());
        // the same again, as a script does it in every step: it stays as it is
        if self.open.iter().any(|o| o.key == key && o.name == name && o.block == block && o.page == s) { return Ok(()); } self.open.retain(|o| !(o.key == key && o.name == name));
        if self.open.iter().filter(|o| o.key == key).count() >= PAGES { return Err(format!("more than {PAGES} pages")); }
        if !self.books.iter().any(|l| l.0 == block) {
            let load = if self.at_once { match read(game, &block) { Ok(b) => Load::Here(Arc::new(b)), Err(e) => Load::Bad(e) } } else { let (to, from) = mpsc::channel(); let (game, block): (PathBuf, _) = (game.into(), block.clone()); std::thread::spawn(move || { let _ = to.send(read(&game, &block)); }); Load::Comes(from) };
            self.books.push((block.clone(), load));
        }
        self.open.push(Open { key: key.into(), name: name.into(), block, page: s.into(), stage: None, late: vec![], at: None, size: 1., colour: [1.; 4], touch: HashSet::new(), sheet: Sheet::default() }); Ok(())
    }
    /// The page with this name, and all whose name begins with it and a dot
    pub fn away(&mut self, key: &str, name: &str) { self.open.retain(|o| !(o.key == key && o.name.strip_prefix(name).is_some_and(|r| r.is_empty() || r.starts_with('.')))); self.tidy(); }
    pub fn off(&mut self, key: &str) { self.open.retain(|o| o.key != key); self.tidy(); }
    /// The last blocks stay, for a page that is opened again and again
    fn tidy(&mut self) { let mut spare = self.books.iter().filter(|b| !self.open.iter().any(|o| o.block == b.0)).count(); let open = &self.open; self.books.retain(|b| { let used = open.iter().any(|o| o.block == b.0); if !used && spare > BOOKS { spare -= 1; return false; } used || !matches!(b.1, Load::Bad(_)) }); }
    pub fn colour(&mut self, key: &str, name: &str, c: [f32; 4]) { for o in self.open.iter_mut().filter(|o| o.key == key && o.name == name) { o.colour = c; } }
    /// This object is a button: its place is to be known
    pub fn touch(&mut self, key: &str, name: &str, object: &str) -> Res<()> { let o = self.open.iter_mut().find(|o| o.key == key && o.name == name).ok_or_else(|| format!("ui.touch: no page {name} is open"))?; if let Some((s, _)) = &mut o.stage { if !s.knows(object) { return Err(format!("{}: no object {object}", o.page)); } s.watch(object); } o.touch.insert(object.into()); Ok(()) }
    /// Where an object is on a screen 720 high. None: it is not seen
    pub fn place_of(&self, key: &str, name: &str, object: &str) -> Option<[f64; 4]> { let o = self.open.iter().find(|o| o.key == key && o.name == name)?; o.stage.as_ref()?.0.place_of(&o.sheet, object) }
    /// Time goes on. wide: of a screen 720 high. What did not work out, with the mod it belongs to; the same thing only once
    pub fn step(&mut self, game: &Path, wide: f64, dt: f64) -> Vec<(String, String)> {
        let mut bad = vec![]; if self.open.is_empty() { return bad; }
        for (_, l) in &mut self.books { if let Load::Comes(from) = l { match from.try_recv() { Ok(Ok(b)) => *l = Load::Here(Arc::new(b)), Ok(Err(e)) => *l = Load::Bad(e), Err(mpsc::TryRecvError::Empty) => {} Err(_) => *l = Load::Bad("the interface could not be read".into()) } } }
        let now = crate::lang::now(); if std::mem::replace(&mut self.language, now) != now { if let Ok(all) = crate::media::strings(game, now) { for o in &mut self.open { if let Some((s, _)) = &mut o.stage { s.speak(&all); } } } }
        let books = &self.books; self.open.retain_mut(|o| {
            if o.stage.is_none() {
                match books.iter().find(|b| b.0 == o.block).map(|b| &b.1) {
                    Some(Load::Comes(_)) => return true, None => return false, Some(Load::Bad(e)) => { bad.push((o.key.clone(), e.clone())); return false; }
                    Some(Load::Here(b)) => match guarded(&format!("the interface, {}", o.page), || b.page(&o.page)) { Err(e) => { bad.push((o.key.clone(), e)); return false; } Ok(p) => { let mut s = Stage::new(p); s.play("Main"); for t in &o.touch { if !s.knows(t) { bad.push((o.key.clone(), format!("{}: no object {t}", o.page))); } s.watch(t); } o.stage = Some((s, b.clone())); for l in std::mem::take(&mut o.late) { if let Err(e) = o.obey(&l) { bad.push((o.key.clone(), e)); } } } }
                }
            }
            if let Some((s, _)) = &mut o.stage { s.step(dt); o.sheet = s.sheet(); o.sheet.place(o.at.unwrap_or([(wide - 1280. * o.size) / 2., 360. * (1. - o.size)]), o.size, o.colour); } true
        });
        if self.told.len() > 500 { self.told.clear(); } bad.retain(|(k, e)| self.told.insert(format!("{k} {e}"))); bad
    }
    /// What is to be drawn, the first page lowest
    pub fn draw(&mut self) -> impl Iterator<Item = (&mut Stage, &Sheet)> { self.open.iter_mut().filter(|o| !o.sheet.empty()).filter_map(|o| Some((&mut o.stage.as_mut()?.0, &o.sheet))) }
}
impl Open {
    fn obey(&mut self, o: &Order) -> Res<()> {
        let Some((s, book)) = &mut self.stage else { return Ok(()) }; let (one, n) = (o.t(1), o.n(2));
        match o.what { "ui.play" | "ui.frame" | "ui.stop" if !s.has(&one) => return Err(format!("{}: no scene {one}", self.page)), "ui.say" | "ui.show" | "ui.put" | "ui.wear" if !s.knows(&one) => return Err(format!("{}: no object {one}", self.page)), _ => {} }
        match o.what {
            "ui.place" => { self.at = Some([o.n(1), o.n(2)].map(|x| x.clamp(-4000., 8000.))); self.size = o.n(3).clamp(0.02, 20.); }
            "ui.play" => if n > 0.5 { s.repeat(&one) } else { s.play(&one) }, "ui.frame" => s.set(&one, n), "ui.stop" => s.stop(&one), "ui.show" => s.hide(&one, n < 0.5),
            "ui.say" => { let t = o.t(2); let t: String = match t.strip_prefix("ID:").and_then(|i| i.trim().parse().ok()) { Some(id) => book.text(id).ok_or_else(|| format!("the game has no text {id}"))?.clone(), None => t.chars().take(1000).collect() }; s.say(&one, &t); }
            "ui.put" => { let what = o.t(2); let (_, c, k) = PUT.iter().find(|p| p.0 == what).ok_or_else(|| format!("ui.put: no {what}; there are {}", PUT.map(|p| p.0).join(", ")))?; s.give(&one, *c, o.n(3) * k); }
            _ => { let t = o.t(2); if !s.wear(&one, &t) { return Err(format!("{}: no shape {t}", self.page)); } }
        } Ok(())
    }
}

/// The names in what a script did, tried on the player's own game: for `--mod check`
pub fn trial(game: &Path, orders: &[Order]) -> Vec<String> {
    let mut p = Pages { at_once: true, language: crate::lang::now(), ..Pages::default() }; let mut bad = vec![];
    for o in orders { let done = match o.what { "ui.away" => { p.away("", &o.t(0)); continue } "ui.touch" => p.touch("", &o.t(1), &o.t(2)), _ => match p.carry(game, "", o) { Some(r) => r, None => continue } }; bad.extend(done.err()); bad.extend(p.step(game, 1280., 0.).into_iter().map(|b| b.1)); } let mut met = HashSet::new(); bad.retain(|e| met.insert(e.clone())); bad
}
/// Every page there is: PACKAGE/BLOCK/PAGE and what is in it. A package that this game does not have is left out
pub fn all(game: &Path, mut f: impl FnMut(&str, &crate::scenes::Page)) -> Res<()> {
    for p in crate::scenes::PACKAGES { let blocks = match Book::blocks(game, p) { Ok(b) => b, Err(e) => { crate::log::note(&format!("the interface, {p}: {e}")); continue } }; for b in blocks { let book = read(game, &(p.into(), b.clone()))?; for s in book.pages() { f(&format!("{p}/{b}/{s}"), &book.page(&s)?); } } } Ok(())
}
/// The list for a script of a mod, as a file of Lua: made from the player's own game on their own computer
pub fn lua(game: &Path) -> Res<String> {
    let q = |t: &str| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"").replace(['\n', '\r'], " ")); let mut t = String::from("-- Every page of the game's interface and its scenes, read from the game on this computer. Belongs to the game: do not pass it on\nreturn {\n");
    all(game, |n, p| { t.push_str(&format!("{{ {}, {{ {} }} }},\n", q(n), p.inside().scenes.iter().map(|s| q(&s.0)).collect::<Vec<_>>().join(", "))); })?; t.push_str("}\n"); Ok(t)
}

#[cfg(test)] mod tests {
    use super::*; use crate::script::Value;
    fn order(what: &'static str, with: &[&str]) -> Order { Order { what, with: with.iter().map(|w| w.parse().map_or_else(|_| Value::Text(w.to_string()), Value::Number)).collect() } }
    const PAUSE: &str = "SinglePlayer/Pause/PauseMenu";
    #[test] fn names_of_pages() { for (t, is) in [(PAUSE, true), ("SinglePlayer/Pause/a/b", true), ("SinglePlayer/Pause", false), ("../x/y/z", false), ("Other/a/b", false)] { assert_eq!(address(t).is_ok(), is, "{t}"); } }
    /// Every page of the player's game is read, its first scene shows, and no page gives numbers that cannot be drawn
    #[test] fn every_page_of_the_game_plays() {
        let Ok(game) = crate::data::need_game() else { return }; let (mut n, mut seen, mut scenes) = (0, 0, 0); let mut packages = HashSet::new();
        for p in crate::scenes::PACKAGES { for b in Book::blocks(&game, p).unwrap() { let book = read(&game, &(p.into(), b.clone())).unwrap(); for s in book.pages() {
            let page = book.page(&s).unwrap(); let names: Vec<String> = page.inside().scenes.into_iter().map(|s| s.0).collect(); let mut g = Stage::new(page); assert!(g.has("Main"), "{p}/{b}/{s}"); n += 1; packages.insert(p); let mut shown = false;
            for name in names { g.play("Main"); g.play(&name); scenes += 1; for dt in [0., 0.25] { g.step(dt); let mut t = g.sheet(); t.place([10., 20.], 0.5, [1.; 4]); shown |= !t.empty(); assert!(t.fine(), "{p}/{b}/{s} {name}"); } if name != "Main" { g.stop(&name); } } seen += shown as usize;
        } } }
        println!("{n} pages, {seen} show something, {scenes} scenes"); assert_eq!(packages.len(), 7); assert!(n >= 311 && seen * 10 > n * 8, "{seen} of {n}");
    }
    #[test] fn a_script_shows_a_page_and_changes_it() {
        let Ok(game) = crate::data::need_game() else { return }; let mut p = Pages { at_once: true, language: crate::lang::now(), ..Pages::default() }; let go = |p: &mut Pages, w: &'static str, a: &[&str]| p.carry(&game, "a", &order(w, a)).unwrap();
        assert!(go(&mut p, "ui.say", &["m", "x", "y"]).is_err(), "not open"); go(&mut p, "ui.page", &["m", PAUSE]).unwrap();
        // what comes before the page is there waits for it
        let inside = Book::open(&game, "SinglePlayer", "Pause").unwrap().page("PauseMenu").unwrap().inside(); 
        let text = { let mut s = Stage::new(Book::open(&game, "SinglePlayer", "Pause").unwrap().page("PauseMenu").unwrap()); let texts: Vec<&String> = inside.objects.iter().filter(|o| o.1 == "text" && !o.2.is_empty()).map(|o| &o.0).collect(); for t in &texts { s.watch(t); } s.play("Main"); inside.scenes.iter().find_map(|n| { s.play(&n.0); s.step(2.1); let g = s.sheet(); let t = texts.iter().find(|t| s.place_of(&g, t).is_some()); s.stop(&n.0); t.map(|t| t.to_string()) }).expect("a scene with a text") };
        go(&mut p, "ui.say", &["m", &text, "hello"]).unwrap(); p.touch("a", "m", &text).unwrap(); assert!(p.step(&game, 1600., 0.1).is_empty()); assert_eq!(p.count(), 1);
        for (w, a) in [("ui.play", vec!["m", "none", "0"]), ("ui.say", vec!["m", "none", "x"]), ("ui.put", vec!["m", &text, "size", "1"]), ("ui.say", vec!["m", &text, "ID:1"]), ("ui.wear", vec!["m", &text, "none"]), ("ui.page", vec!["n", "SinglePlayer/Pause"])] { assert!(go(&mut p, w, &a).is_err(), "{w} {a:?}"); }
        // in the middle of a wide screen, then where the script wants it, half as large
        for s in &inside.scenes { if p.place_of("a", "m", &text).is_none() { go(&mut p, "ui.play", &["m", &s.0, "0"]).unwrap(); p.step(&game, 1600., 2.); } } let was = p.place_of("a", "m", &text).expect("the text shows in one of the scenes");
        go(&mut p, "ui.place", &["m", "100", "50", "0.5"]).unwrap(); p.step(&game, 1600., 0.); let now = p.place_of("a", "m", &text).unwrap(); assert!((now[0] - 100. - (was[0] - 160.) / 2.).abs() < 0.01 && (now[1] - 50. - was[1] / 2.).abs() < 0.01 && (now[2] - was[2] / 2.).abs() < 0.01, "{was:?} {now:?}");
        go(&mut p, "ui.show", &["m", &text, "0"]).unwrap(); p.step(&game, 1600., 0.); assert!(p.place_of("a", "m", &text).is_none());
        for i in 1..PAGES { go(&mut p, "ui.page", &[&format!("m.{i}"), PAUSE]).unwrap(); } assert!(go(&mut p, "ui.page", &["more", PAUSE]).is_err()); go(&mut p, "ui.page", &["m", PAUSE]).unwrap(); p.away("a", "m.1"); assert_eq!(p.open.len(), PAGES - 1); p.away("b", "m"); p.away("a", "m"); assert!(!p.any());
        // a page that is not there is told once and goes
        for _ in 0..2 { go(&mut p, "ui.page", &["m", "SinglePlayer/Pause/Nothing"]).unwrap(); let l = p.step(&game, 1280., 0.); assert!(!p.any()); assert_eq!(l.len(), (p.told.len() == 1 && l.len() == 1) as usize); } assert_eq!(p.told.len(), 1);
    }
    /// As in the game: another thread reads, the picture goes on, and orders given meanwhile are not lost
    #[test] fn a_page_comes_while_the_game_goes_on() {
        let Ok(game) = crate::data::need_game() else { return }; let mut p = Pages { language: crate::lang::now(), ..Pages::default() }; p.carry(&game, "a", &order("ui.page", &["m", "SplitScreen/SplitscreenMenus/SS_01_main_menu"])).unwrap().unwrap(); p.carry(&game, "a", &order("ui.play", &["m", "menu_in", "0"])).unwrap().unwrap();
        assert!(p.step(&game, 1280., 0.).is_empty()); let begin = std::time::Instant::now(); let mut longest = 0f64; while p.count() == 0 { let t = std::time::Instant::now(); assert!(p.step(&game, 1280., 0.).is_empty() && begin.elapsed().as_secs() < 30); longest = longest.max(t.elapsed().as_secs_f64()); std::thread::sleep(std::time::Duration::from_millis(2)); }
        println!("read in {:.0} ms, the longest step {:.1} ms", begin.elapsed().as_secs_f64() * 1e3, longest * 1e3); assert!(p.open[0].stage.as_ref().unwrap().0.plays("menu_in")); p.step(&game, 1280., 1.); assert_eq!(p.draw().count(), 1);
    }
    #[test] fn placing_a_sheet_moves_what_is_watched() {
        let Ok(game) = crate::data::need_game() else { return }; let book = Book::open(&game, "SinglePlayer", "Pause").unwrap(); let page = book.page("PauseMenu").unwrap(); let names: Vec<String> = page.inside().objects.into_iter().map(|o| o.0).collect(); let mut s = Stage::new(page); for n in &names { s.watch(n); } s.play("Main"); s.step(1.);
        let (a, mut b) = (s.sheet(), s.sheet()); b.place([100., 50.], 0.5, [1.; 4]); let mut n = 0; for k in &names { if let Some(was) = s.place_of(&a, k) { let now = s.place_of(&b, k).unwrap(); n += 1; for (i, add) in [100., 50., 0., 0.].into_iter().enumerate() { assert!((was[i] * 0.5 + add - now[i]).abs() < 0.01, "{k}"); } assert!(was[2] >= 0. && was[3] >= 0.); } } assert!(n > 3, "{n}"); assert!(a.boxed().iter().flatten().zip(b.boxed().iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-3), "what a box cuts off stays the same");
    }
}
