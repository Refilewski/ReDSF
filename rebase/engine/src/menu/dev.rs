//! The makers' own menu, with right Alt ("Beyond the original", off by default). One list of entries for both looks: the pages come out of the player's copy (missions/devmenu.rs), `does` says what an entry does here or which system is missing. Nothing pretends: what does nothing is grey and says why.
//! Look of Original: places, sizes and colours from the same script, compared with a picture the user gave (2027-01-01); the blue panel is only on that picture, not in the game's script, and measured there.
use super::*; use dsf::{data, missions::devmenu::Pages, shift::Hands, traffic::Thing, vehicle::Input, math::*}; use std::sync::OnceLock;

/// What was switched in this menu; gone with the program
#[derive(Default)] pub struct Dev { /* no damage */ pub solid: bool, pub still_pads: bool, pub no_cars: bool, pub no_people: bool, /* 30 pictures a second */ pub half: bool, pub fps: bool, /* somebody else drives the player's car, and what they do now */ hands: Option<Hands>, pub auto: Option<Input> }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Deed { Solid(bool), Pads, Cars(bool), People, Half, Fps, Skids, Hide(bool), Shoot, Free(bool), Drive(bool), Chase(usize), Scene(usize), Repair, Dare, Act(Plain) }
/// Actions of the other menus
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Plain { Music, Effects, Hud, Police, Keys }

// The systems that are missing, in the words the player reads; docs/tasks/menu.md says what each of them needs
const STORY: &str = "missions of the story"; const ACTIVITIES: &str = "activities"; const CHALLENGES: &str = "challenges"; const TUTORIALS: &str = "tutorials"; const RESULTS: &str = "winning and losing at a word"; const BOARD: &str = "the evidence board"; const ONLINE: &str = "online play"; const VOICES: &str = "what Tanner and Jones say while driving";
const KINDS: &str = "boost for each kind of car"; const RANGES: &str = "ranges of Shift"; const WILLPOWER: &str = "the list of earned willpower"; const ADVERTS: &str = "the list of adverts"; const DRIVERS: &str = "more kinds of drivers"; const TRAILS: &str = "light trails and flashes"; const INSETS: &str = "pictures within the picture"; const KEPT: &str = "the test scenes kept loaded"; const SIGNS: &str = "signs of the postcards"; const TOOLS: &str = "the makers' measuring tools"; const FORCE: &str = "a new start of force feedback"; const TRUCKS: &str = "traffic of the cutscenes";
/// The entry does this, and how it stands now; or it is missing; or it needs nothing
enum Does { It(Act, Option<bool>), Lacks(&'static str), Has }
/// n of "Spawn n Chasers"
fn count(name: &str) -> Option<usize> { name.strip_prefix("Spawn ")?.split(' ').next()?.parse().ok() }
fn pages() -> Result<&'static Pages, &'static str> { static ALL: OnceLock<Result<Pages, String>> = OnceLock::new(); ALL.get_or_init(|| data::need_game().and_then(|g| Pages::read(&g)).inspect_err(|e| dsf::log::note(&format!("the makers' menu: {e}")))).as_ref().map_err(|e| e.as_str()) }
fn scenes() -> &'static [(String, i32)] { static ALL: OnceLock<Vec<(String, i32)>> = OnceLock::new(); ALL.get_or_init(|| data::need_game().and_then(|g| dsf::cutscene::names(&g)).unwrap_or_default()) }
pub fn first() -> usize { pages().ok().and_then(|p| p.find("Pause")).unwrap_or(0) }
pub fn named(n: &str) -> Option<usize> { pages().ok()?.0.iter().position(|p| p.0.eq_ignore_ascii_case(n)) }
pub fn title(i: usize, old: bool) -> String { let n = pages().ok().and_then(|p| p.0.get(i)).map_or("Pause", |p| p.0.as_str()); match n { "Pause" if old => "/Dev".into(), "Pause" => "Dev menu".into(), n if old => format!("/{n}"), n => n.into() } }

/// What is switched now, as far as the entries show it
struct Now { dev: [bool; 6], clean: bool, effects: bool, police: bool, music: bool, free: bool, dare: bool, drives: bool }
fn now(g: &Game) -> Now { let d = &g.dev; Now { dev: [d.solid, d.still_pads, d.no_cars, d.no_people, d.half, d.fps], clean: g.clean, effects: g.effects, police: g.loud[5] > 0., music: g.sound.as_ref().is_some_and(|s| s.deck().on), free: g.fly.is_some(), dare: g.in_mission(), drives: d.hands.is_some() } }
fn does(page: &str, name: &str, n: &Now) -> Does {
    use Does::*; let it = |d: Deed| It(Act::Dev(d), None); let on = |d: Deed, on: bool| It(Act::Dev(d), Some(on)); let plain = |p: Plain| Act::Dev(Deed::Act(p)); let [solid, still, no_cars, no_people, half, fps] = n.dev;
    if page.starts_with("CutScenePage") { return scenes().iter().position(|s| s.0 == name).map_or(Lacks(KEPT), |i| it(Deed::Scene(i))); }
    if page.starts_with("EvidenceBoard") { return Lacks(BOARD); } if page.starts_with("Online") || page == "NetworkDebug" { return Lacks(ONLINE); } if page.starts_with("LIAB") || page.contains("Commentary") { return Lacks(VOICES); } if page.starts_with("nitro") { return Lacks(KINDS); }
    match (page, name) {
        ("ZapRadius", _) => return Lacks(RANGES), ("Preloaded", _) => return Lacks(KEPT), ("Tutorial missions", _) => return Lacks(TUTORIALS), ("willPowerOptionMenu", _) => return Lacks(WILLPOWER), ("SpawnChasers", t) => return count(t).map_or(Lacks(TOOLS), |n| it(Deed::Chase(n))), _ => {}
    }
    match name.to_lowercase().as_str() {
        "resume" => It(Act::Close, None), "quit to frontend" => It(Act::Go(Page::Start), None), "quit to dash" => It(Act::Exit, None), "advert preview" => Lacks(ADVERTS), "skip current game" | "return to party bus" => Lacks(ONLINE),
        "restart current mission" => if n.dare { it(Deed::Dare) } else { Lacks(STORY) }, "quit current mission" => if n.dare { It(Act::EndDare, None) } else { Lacks(STORY) },
        "missions" | "chapter select for dev only" => Lacks(STORY), "activities" => Lacks(ACTIVITIES), "challenges" => Lacks(CHALLENGES), "dare selection" => It(Act::Go(Page::Dares), None),
        "complete current mission" | "fail current mission" | "complete current dare" => Lacks(RESULTS), "unlock boost ability" | "unlock ram ability" => Has, "ability options" => Lacks(KINDS), "load cutscene traffic" => Lacks(TRUCKS),
        "toggle hud" => It(plain(Plain::Hud), Some(!n.clean)), "screenshot" => It(plain(Plain::Hud), None), "toggle post process" => It(plain(Plain::Effects), Some(n.effects)), "toggle fps" => on(Deed::Fps, fps), "toggle 30hz" => on(Deed::Half, half), "remove skid marks" => it(Deed::Skids),
        "remove light trails" | "enable light trails" | "disable overtake flash" | "enable overtake flash" => Lacks(TRAILS), "toggle pips" | "toggle icam overlay" => Lacks(INSETS),
        "forcefeedback reset" => Lacks(FORCE), "controls reset" => It(plain(Plain::Keys), None), "toggle rumble" => on(Deed::Pads, !still), "toggle music" => It(plain(Plain::Music), Some(n.music)), "toggle felony" => It(plain(Plain::Police), Some(n.police)), "toggle pedestrians" => on(Deed::People, !no_people), "toggle postcard locations" => Lacks(SIGNS),
        "toggle commentary debug" | "toggle commentary logging" => Lacks(VOICES),
        "perfect combination for video footage" => it(Deed::Shoot), "hide all feedback/damage" => on(Deed::Hide(true), n.clean && solid), "show all feedback/damage" => on(Deed::Hide(false), !n.clean && !solid), "enable free cam" => on(Deed::Free(true), n.free), "disable free cam" => on(Deed::Free(false), !n.free),
        "disable traffic" => on(Deed::Cars(false), no_cars), "enable traffic" => on(Deed::Cars(true), !no_cars), "make car invulnerable" => on(Deed::Solid(true), solid), "make car vulnerable" => on(Deed::Solid(false), !solid), "reset vehicle damage" => it(Deed::Repair),
        "start civ ai" => on(Deed::Drive(true), n.drives), "resume player control" => on(Deed::Drive(false), !n.drives), t if t.starts_with("start ") && page == "AI" => Lacks(DRIVERS), _ => Lacks(TOOLS),
    }
}
pub fn rows(i: usize, g: &Game) -> Vec<Row> {
    let all = match pages() { Ok(p) => p, Err(e) => return vec![info("The game's menu could not be read", ""), info(e, "")] }; let Some((page, list)) = all.0.get(i) else { return vec![] }; let n = now(g);
    list.iter().map(|e| {
        if let Some(to) = all.find(&e.to) { return row(&e.name, "", Act::Go(Page::Dev(to))).tip(&e.info); }
        match does(page, &e.name, &n) { Does::It(a, None) => row(&e.name, "", a).tip(&e.info), Does::It(a, Some(on)) => row(&e.name, if on { "On" } else { "Off" }, a).tip(&e.info), Does::Lacks(what) => locked(&e.name, "Not available").tip(&format!("Not in ReDSF yet: {what}")), Does::Has => locked(&e.name, "Always").tip("Needs no unlocking in ReDSF") }
    }).collect()
}

// Parts of the screen, from the script; the feet of the letters and their size measured on the picture
const X: f64 = 0.65; const TITLE: f64 = 0.10; const FROM: f64 = 0.15; const PITCH: f64 = 0.04; const INFO: f64 = 0.90; const SHOWN: usize = 18; const FOOT: [f64; 2] = [0.0487, 0.0406]; const TALL: [f64; 2] = [0.0375, 0.0281]; const PANEL: f64 = 0.626; const GAP: f64 = 0.082;
/// The blue: full in the upper left and the lower right corner of the panel, nothing in between. A small picture, the card smooths it
pub fn blue() -> dsf::png::Image { const N: usize = 64; let mut px = vec![]; for y in 0..N { for x in 0..N { let s = (x + y) as f64 / (N - 1) as f64; let a = ((0.87 - s.min(2. - s)) / 0.7).clamp(0., 1.); px.extend([1, 65, 254, (a * 255.).round() as u8]); } } dsf::png::Image { w: N, h: N, px } }
/// The first row that is shown
fn above(at: usize, n: usize) -> usize { if n <= SHOWN { 0 } else { at.saturating_sub(SHOWN / 2).min(n - SHOWN) } }
impl Menu {
    /// Opens it from driving
    pub fn dev(&mut self) { self.classic = false; (self.open, self.page, self.at, self.top) = (true, Page::Dev(first()), 0, None); self.before.clear(); self.last = (self.page, 0); }
    pub fn in_dev(&self) -> bool { self.open && matches!(self.page, Page::Dev(_)) }
    pub fn old_dev(&self) -> bool { self.original && self.in_dev() }
    pub(super) fn dev_hit(&self, x: f64, y: f64, size: (i32, i32), n: usize) -> Option<usize> { let k = unit(size); let (x, y) = (x * k / size.0 as f64, y * k / size.1 as f64); let i = ((y - FROM - 0.0055) / PITCH).floor(); (x >= PANEL && i >= 0. && i < SHOWN as f64).then(|| above(self.at, n) + i as usize).filter(|i| *i < n) }
    pub(super) fn draw_dev(&self, g: &Game, p: &Pen) {
        let Page::Dev(i) = self.page else { return }; let (w, h) = (p.screen[0] as f64 / p.k, p.screen[1] as f64 / p.k); let rows = rows(i, g); p.put(self.blue.tex, [w * PANEL, 0.], [w * (1. - PANEL), 0., 0., h], [0.5 / 64., 0.5 / 64., 63. / 64., 63. / 64.], white(1.));
        let say = |t: &str, y: f64, big: usize, c: [f32; 4]| { // the letters stand wider apart than in the menus of the game
            let (tall, gap) = (h * TALL[big], h * TALL[big] * GAP); let k = (w * (1. - X - 0.01) / (p.wide(t, tall) + gap * t.chars().count() as f64)).min(1.); let mut x = w * X; for c0 in t.chars() { let one = c0.to_string(); p.text(&one, x, h * (y + FOOT[big]), tall * k, 1e4, c); x += p.wide(&one, tall * k) + gap * k; } }; say(&title(i, true), TITLE, 0, white(1.)); let top = above(self.at, rows.len());
        for (k, r) in rows.iter().enumerate().skip(top).take(SHOWN) { say(&r.text, FROM + PITCH * (k - top) as f64, 1, if k == self.at { [1., 0., 0., 1.] } else if r.dim { [0.25, 0.25, 0.25, 1.] } else { white(1.) }); }
        if let Some(r) = rows.get(self.at) { let now = if r.dim || r.value.is_empty() { String::new() } else { format!(" ({})", r.value) }; if !(r.tip.is_empty() && now.is_empty()) { say(&format!("Info: {}{now}", r.tip), INFO, 1, white(1.)); } }
    }
    /// Pictures a second while driving
    pub fn rate(&self, letters: &Font, size: (i32, i32), text: &str) { let p = self.pen(letters, size); let t = text.split("    ").next().unwrap_or(""); p.text(t, 41., 41., 14., 300., [0., 0., 0., 0.7]); p.text(t, 40., 40., 14., 300., white(1.)); }
}
impl Game {
    /// Does right Alt open it: not where it is somebody's own key for something else
    pub fn dev_key(&self, k: u16) -> bool { k == RIGHT_ALT && self.beyond.on(dsf::beyond::DEV) && self.studio.is_none() && self.photo.is_none() && !self.controls.list().iter().any(|a| self.controls.is(a.0, k)) }
    pub fn dev_do(&mut self, d: Deed) -> Result<(), String> {
        let stays = matches!(d, Deed::Solid(_) | Deed::Pads | Deed::Cars(_) | Deed::People | Deed::Half | Deed::Fps | Deed::Skids | Deed::Hide(_) | Deed::Repair | Deed::Act(_)) && !self.menu.original;
        match d {
            Deed::Solid(on) => self.dev.solid = on, Deed::Pads => self.dev.still_pads = !self.dev.still_pads, Deed::Cars(on) => { self.dev.no_cars = !on; self.crowd(); } Deed::People => { self.dev.no_people = !self.dev.no_people; self.crowd(); } Deed::Half => self.dev.half = !self.dev.half, Deed::Fps => self.dev.fps = !self.dev.fps,
            Deed::Skids => self.marks.clear(), Deed::Hide(on) => (self.clean, self.dev.solid) = (on, on), Deed::Repair => self.damage.repair(),
            Deed::Shoot => { (self.clean, self.dev.solid) = (true, true); if let Some(s) = self.sound.as_ref().filter(|s| s.deck().on) { s.pause(); } if self.fly.is_none() { self.act(Act::Fly)?; } }
            Deed::Free(on) => if on != self.fly.is_some() { self.act(Act::Fly)?; }, Deed::Drive(on) => { self.dev.hands = on.then(Hands::default); self.dev.auto = None; } Deed::Chase(n) => { self.fly = None; self.dev.no_cars = false; self.call_police(n, 0.); }
            Deed::Scene(i) => { self.act(Act::Film(Do::Open))?; self.act(Act::Film(Do::Cast(Part::Scene(i))))?; if let Some(s) = &mut self.studio { s.play = true; } }
            Deed::Dare => if let Some(id) = self.dare_now() { self.start_dare(id)?; },
            Deed::Act(p) => { let a = match p { Plain::Music => Act::Pause, Plain::Effects => Act::Effects, Plain::Hud => Act::Bare, Plain::Police => Act::Loud(5, if self.loud[5] > 0. { 0 } else { 10 }), Plain::Keys => Act::Keys }; self.act(a)?; }
        }
        if !stays { self.menu.open = false; } Ok(())
    }
    /// Once a frame: what somebody else does with the player's car
    pub fn dev_drive(&mut self) { let Some(mut h) = self.dev.hands.take() else { return }; if let Some(i) = self.by_itself(&mut h) { self.dev.auto = Some(i); } self.dev.hands = Some(h); }
    /// The car driven on along its street, for Shift and for this menu. None: no roads
    pub fn by_itself(&self, h: &mut Hands) -> Option<Input> {
        let r = self.roads.as_ref()?; let near = self.car.pos; if self.damage.total >= 1. { return Some(Input { brake: 1., ..Default::default() }); }
        let things: Vec<Thing> = self.traffic.cars.iter().filter(|c| len(sub(c.pos, near)) < 80.).map(|c| Thing { at: add(c.pos, c.z, (c.size.hi[2] + c.size.lo[2]) / 2.), long: (c.size.hi[2] - c.size.lo[2]) / 2., wide: c.wide(), z: c.z, vel: c.vel() }).chain(self.walkers.iter().flat_map(|w| w.things()).filter(|t| len(sub(t.at, near)) < 40.)).collect(); Some(h.drive(r, &self.car, &things, self.traffic.time()))
    }
}
pub const RIGHT_ALT: u16 = 0x138;

#[cfg(test)] mod tests {
    use super::*;
    fn calm() -> Now { Now { dev: [false; 6], clean: false, effects: true, police: false, music: false, free: false, dare: false, drives: false } }
    /// Against the player's own copy: the pages seen in the running original on 2027-01-01, and no entry that is white without doing something
    #[test] fn the_makers_menu_is_whole() {
        let Ok(all) = pages() else { assert!(data::need_game().is_err(), "the game is here, its menu is not read: {:?}", pages().err()); return }; let size = |n: &str| all.0[all.find(n).unwrap_or_else(|| panic!("no page {n}"))].1.len();
        for (n, k) in [("Pause", 18), ("OptionsMenu", 25), ("Visuals", 16), ("marketingMenu", 19), ("CheatMenu", 6), ("DebugCommands", 7), ("AI", 14), ("SpawnChasers", 17), ("ZapRadius", 5), ("carAbilities", 7), ("CutScenes", 11), ("CutScenePage 1", 11), ("CutScenePage 9", 9), ("NetworkDebug", 19), ("LIABChapters", 8)] { assert_eq!(size(n), k, "{n}"); }
        let (mut can, mut cannot, mut played) = (0, 0, 0); for (page, list) in &all.0 { for e in list { assert!(!e.name.is_empty(), "an entry without a name on {page}"); if all.find(&e.to).is_some() { continue; } match does(page, &e.name, &calm()) { Does::It(a, _) => { assert!(a != Act::None, "{page}: {}", e.name); can += 1; if matches!(a, Act::Dev(Deed::Scene(_))) { played += 1; } } Does::Lacks(w) => { assert!(!w.is_empty()); cannot += 1; } Does::Has => can += 1 } } }
        println!("{} pages, {can} entries do something, {cannot} do not, {played} cutscenes", all.0.len()); assert_eq!(played, scenes().len()); assert!(played >= 80 && can >= 120, "{can}, {played}");
        // what leads nowhere in the game leads nowhere here, except the dares, which ReDSF has
        assert!(matches!(does("marketingMenu", "Ability Options", &calm()), Does::Lacks(_)) && matches!(does("marketingMenu", "Dare Selection", &calm()), Does::It(Act::Go(Page::Dares), _)));
    }
    #[test] fn a_missing_thing_is_never_white() { for (p, n) in [("Pause", "Missions"), ("Pause", "Restart Current Mission"), ("AI", "Start COP AI"), ("OptionsMenu", "Something new"), ("SpawnChasers", "Spawn all")] { assert!(matches!(does(p, n, &calm()), Does::Lacks(_)), "{n}"); } assert!(matches!(does("Pause", "quit Current Mission", &Now { dare: true, ..calm() }), Does::It(Act::EndDare, _))); assert_eq!((count("Spawn 1 Chaser"), count("Spawn 25 Chasers")), (Some(1), Some(25))); }
    /// Every row of a long page can be seen while it is chosen
    #[test] fn a_long_page_rolls() { for n in [1, 18, 19, 25, 60] { for at in 0..n { let t = above(at, n); assert!(at >= t && at < t + SHOWN && t + SHOWN.min(n) <= n, "{at} of {n}"); } } }
    #[test] fn the_blue_fades_to_the_middle() { let b = blue(); let a = |x: usize, y: usize| b.px[(y * b.w + x) * 4 + 3]; assert_eq!((a(0, 0), a(63, 63), a(63, 0), a(0, 63), a(32, 32)), (255, 255, 0, 0, 0)); assert!((a(16, 10) as i32 - 166).abs() < 12, "{}", a(16, 10)); }
}
