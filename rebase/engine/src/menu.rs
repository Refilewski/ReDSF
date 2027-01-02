//! The menu inside the game: style and quality of the picture, cars, places, the free camera. Drawn like the instruments, over the finished picture, with the game's lettering.
//! Rows are made anew from the state of the game whenever they are needed, so nothing here can disagree with it.
use dsf::{progress::money, controls::{self, Action, GROUPS}, data, gpu::*, hud::{flat, premultiplied, put, Push}, lang::{self, say}, media::{self, Font, Glyph, Media, MOODS}, scenes::{atlas::Press, title::{Door, Loading, Parts, Title}, Around, Hit, Line, List}, render::{self, Style}, sky, telemetry::{self, Level}, update::{self, Can, Do as Renew, Step}, system, win::{self, key, Desk, Event, Show, Way, Window}}; use crate::{glass::{Glass, Pane}, install::{self, Setup, Spot}, Pads, crew::{self, Part}, icons, logo::Logo, photo, studio::{self, Do}, Game}; use dsf::{cast, film}; use std::{cell::Cell, sync::{Arc, Mutex}};

mod garage; pub use garage::GaragePage; mod dev; pub use dev::{Deed, Dev, RIGHT_ALT}; mod forms; mod duty; pub use duty::{Board, Duty, End as EndCard};
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Page { Garage(GaragePage), Start, /* how to play; the question before a new game, true: New Game+ */ Play, Split, /* games on the local network */ Lan, Fresh(bool), Main, Settings, /* what stands in the main menu of the game besides the settings */ Extras, /* the city's pages, for the first page of the game, which has no room for them */ City, Info, PauseMap, Quit, Create, Graphics, More, Resolution, Sizes, World, Cars, Make(usize), Garages, Shop, Mods, Beyond, Places, Dares, View, Controls, Keys, Buttons, Wheel, About, Language, Music, Film, Shot, Reel, New, Cast, Scenes, Photo, Tell, Update, Setup, Logs, /* of the makers' menu: its number in the game's script */ Dev(usize) }
impl Page {
    /// For --menu and --remote; a number is a make
    pub fn named(n: &str) -> Option<Page> { Some(match n { "garage" => Page::Garage(GaragePage::Inside), "garage-buy" => Page::Garage(GaragePage::Buy), "garage-makes" => Page::Garage(GaragePage::Makes), "garage-jump" => Page::Garage(GaragePage::Jump), "garage-upgrades" => Page::Garage(GaragePage::Upgrades), "start" => Page::Start, "play" => Page::Play, "split" => Page::Split, "lan" => Page::Lan, "new-game" => Page::Fresh(false), "new-game-plus" => Page::Fresh(true), "main" | "fly" => Page::Main, "settings" => Page::Settings, "city" => Page::City, "map" => Page::PauseMap, "extras" => Page::Extras, "info" => Page::Info, "create" => Page::Create, "graphics" => Page::Graphics, "more" => Page::More, "resolution" => Page::Resolution, "sizes" => Page::Sizes, "world" => Page::World, "cars" => Page::Cars, "garages" => Page::Garages, "shop" => Page::Shop, "mods" => Page::Mods, "beyond" => Page::Beyond, "places" => Page::Places, "dares" => Page::Dares, "view" => Page::View, "controls" => Page::Controls, "keys" => Page::Keys, "buttons" => Page::Buttons, "wheel" => Page::Wheel, "about" => Page::About, "logs" => Page::Logs, "music" => Page::Music, "language" => Page::Language, "film" => Page::Film, "shot" => Page::Shot, "reel" => Page::Reel, "new" => Page::New, "cast" => Page::Cast, "scenes" => Page::Scenes, "photo" => Page::Photo, "tell" => Page::Tell, "update" => Page::Update, "setup" => Page::Setup, "dev" => Page::Dev(dev::first()), n if n.starts_with("dev-") => Page::Dev(dev::named(&n[4..])?), n => Page::Make(n.parse().ok()?) }) }
    fn title(self, g: &Game) -> String { match self { Page::Garage(p) => p.title(), Page::Start | Page::Main => "ReDSF", Page::Play => "Play game", Page::Split if g.net.is_some() => "Online free play", Page::Split => "Split screen", Page::Lan => "Local network", Page::Fresh(false) => "New game", Page::Fresh(true) => "New Game+", Page::Settings => "Settings", Page::Extras => "Extras", Page::City => "Car and city", Page::Info => "Information", Page::PauseMap => "Map", Page::Quit => "Quit to main menu", Page::Logs => "Logs and crashes", Page::Create => "Photo and film", Page::Graphics => "Graphics", Page::More => "Advanced", Page::Resolution => "Resolution and window", Page::Sizes => "Resolution", Page::World if g.studio.is_some() => "Time and weather", Page::World => "Weather and traffic", Page::Cars => "Cars", Page::Make(i) => return makes(g).get(i).map_or(String::new(), |m| m.0.into()), Page::Dev(i) => return dev::title(i, false), Page::Garages => "Garages", Page::Shop => "Cars for sale", Page::Mods => "Mods", Page::Beyond => "Beyond the original", Page::Places => "Places", Page::Dares => "Dares", Page::View => "View and instruments", Page::Controls => "Controls", Page::Keys => "Keys", Page::Buttons => "Buttons of the pad", Page::Wheel => "Steering wheel", Page::About => "About", Page::Music => "Sound and music", Page::Language => "Language of the texts", Page::Film => "Film", Page::Shot => "This shot", Page::Reel => "Format and sound", Page::New => "New film", Page::Cast => "Cars and people", Page::Scenes => "Cutscenes of the game", Page::Photo => "Photo mode", Page::Tell => "Help ReDSF", Page::Update => "New version", Page::Setup => "First settings" }.into() }
}
/// What a row does. Carried out by Game::act and the main loop
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Act { None, Pair(bool), /* a race of split screen, and out of it */ Race(dsf::race::Kind), Survival(usize), Target(dsf::target::Mode), EndRace, /* a game on the local network, the one with this number in the list */ Host, Join(u32), Solo, MendBoth, Displays, Story, /* the mission, dare or activity that runs, from its start */ Again, /* a new game, true: New Game+ */ Fresh(bool), /* the films and pictures of the menus */ Sharper(bool), /* a key of the game's map */ Chart(Press), Close, Exit, Full, Twin, Vr, Centre, Go(Page), Look(usize), Level(usize), Custom, /* the first settings: what suits the card, and that they are done */ Advised, Settled, Set(Style), Wish(Show), Apply, Reset, Best, Keep, Car(usize), Depot(usize), Offer(usize), StoreBack, Mod(usize), Mods, /* `beyond::ALL` */ Beyond(usize), Paint(i32), Body(i32), Place(usize), /* its number */ Dare(u32), EndDare, Flip, Start, Blink(i8), Record, Folder, Safe, Detail, Logs(dsf::after::Logs), SendLog, LogFolder, Discord, Language(usize), Tell(Level), Renew(Renew), Fly, Shift, Camera, Mph, Gears, Gear(i32), Depth, Force(usize), /* the speed of the mouse, 1-100 % */ Mouse(usize), Teach, Untaught, /* a new key for an action: asked for, pressed, not wanted; all as they came */ Key(Action), Keyed(u16), Unkeyed, Keys, Effects, Map, Bare, /* the menu itself: 0 ReDSF's own, 1 as in the game */ Ui(usize), Loud(usize, usize), Song(usize), Skip(i32), Pause, Mixed, Film(Do), Photo(photo::Do), Dev(Deed) }
/// A row with a picture is a tile: the badge of a make, or a car by its number in the list
#[derive(Clone, Copy)] enum Pic { Badge(Option<Glyph>), Car(usize) }
/// side: what left and right do; fill: how far a slider is; head: only a title, without words a gap
pub struct Row { text: String, value: String, fill: Option<f64>, enter: Act, side: Option<[Act; 2]>, /* a slider: what each of its places does */ all: Vec<Act>, head: bool, /* only to be read */ info: bool, /* a switch */ on: Option<bool>, /* cannot be chosen now */ dim: bool, /* what it is for: stands below the list while the row is chosen */ tip: String, pic: Option<Pic> }
impl Row { fn tip(self, t: &str) -> Row { Row { tip: t.into(), ..self } } fn still(&self) -> bool { self.head || self.info } }
fn row(text: &str, value: &str, enter: Act) -> Row { Row { text: text.into(), value: value.into(), fill: None, enter, side: None, all: vec![], head: false, info: false, on: None, dim: false, tip: String::new(), pic: None } }
fn head(text: &str) -> Row { Row { head: true, ..row(text, "", Act::None) } }
fn gap() -> Row { head("") }
fn info(text: &str, value: &str) -> Row { Row { info: true, ..row(text, value, Act::None) } }
fn locked(text: &str, why: &str) -> Row { Row { dim: true, ..row(text, why, Act::None) } }
fn switch(text: &str, on: bool, act: Act) -> Row { Row { on: Some(on), side: Some([act; 2]), ..row(text, if on { "On" } else { "Off" }, act) } }
/// One of n things, i now. Enter takes the next one, and after the last the first
fn choice(text: &str, value: &str, i: usize, n: usize, act: impl Fn(usize) -> Act) -> Row { let n = n.max(1); Row { side: Some([act((i + n - 1) % n), act((i + 1) % n)]), ..row(text, value, act((i + 1) % n)) } }
/// The same with an end on both sides
fn slider(text: &str, value: &str, i: usize, n: usize, act: impl Fn(usize) -> Act) -> Row { Row { fill: Some(i as f64 / (n - 1) as f64), all: (0..n).map(&act).collect(), side: Some([act(i.saturating_sub(1)), act((i + 1).min(n - 1))]), ..row(text, value, act((i + 1).min(n - 1))) } }

/// The rows in the player's language; songs and languages keep their names
fn spoken(mut rows: Vec<Row>) -> Vec<Row> { for r in rows.iter_mut().filter(|r| !matches!(r.enter, Act::Song(_) | Act::Language(_))) { (r.text, r.value) = (say(&r.text), say(&r.value)); } for r in &mut rows { r.tip = say(&r.tip); if matches!(r.enter, Act::Language(_)) { r.value = say(&r.value); } } rows }
/// The same row for the list of the game
fn line(r: &Row) -> Line { Line { name: r.text.clone(), value: r.value.clone(), head: r.head, info: r.info, dim: r.dim, sides: r.side.is_some(), on: r.on } }
/// Which menu: it has nothing to do with the look of the city
fn sharper() -> Row { let on = dsf::sharp::on(); let i = !on as usize; choice("Films and pictures", ["Sharper", "As in the game"][i], i, 2, |i| Act::Sharper(i == 0)).tip("The game's films and menu pictures; counts from the next start") }
fn face(g: &Game) -> Row { let i = g.menu.original as usize; choice("Menu", ["Modern", "Original"][i], i, 2, Act::Ui).tip("Modern: made for ReDSF. Original: as in the game. The city stays as it is") }

/// The size that belongs to a way to stand on the screen
fn measure(s: Show, d: &Desk) -> String { match (s.way, s.size) { (_, Some((w, h))) => format!("{w} x {h}"), (Way::Window, None) => "Maximised".into(), _ => format!("{} x {}", d.size.0, d.size.1) } }
/// The same for the page before: always in numbers, so that it is seen where the resolution is set; now: the size of the picture
fn shown(s: Show, d: &Desk, now: (i32, i32)) -> String { (if (s.way, s.size) == (Way::Window, None) { format!("{} x {}", now.0, now.1) } else { measure(s, d) }) + match s.way { Way::Full => ", fullscreen", Way::Borderless => ", borderless", Way::Window => ", windowed" } }

/// How loud everything is, 0: silence
fn loud(g: &Game, name: &str, k: usize) -> Row { let i = (g.loud[k] * 10.).round() as usize; slider(name, &if i == 0 { "Off".into() } else { format!("{} %", i * 10) }, i, 11, |v| Act::Loud(k, v)) }

fn playing(g: &Game) -> String { match g.sound.as_ref().map(|s| s.deck()) { Some(d) if d.on => d.songs.get(d.now).map_or(String::new(), |s| s.title.clone()), _ => "Off".into() } }

/// Makes of the cars, each with the numbers of its cars
fn makes(g: &Game) -> Vec<(&str, Vec<usize>)> { let mut m: Vec<(&str, Vec<usize>)> = vec![]; for (i, c) in g.cars.iter().enumerate() { match m.iter_mut().find(|m| m.0 == c.make) { Some(m) => m.1.push(i), None => m.push((&c.make, vec![i])) } } m }

const SORTS: [&str; 5] = ["Dry", "Rain", "Storm", "Snow", "Blizzard"];
/// Weather, fog and mood: the same rows in the menu, the film editor and the photo mode
fn weather(s: Style) -> [Row; 3] { let set = |f: &dyn Fn(&mut Style)| { let mut s = s; f(&mut s); Act::Set(s) }; let w = s.sort(); [choice("Weather", SORTS[w], w, 5, |i| set(&|s| *s = s.with_weather(i))), slider("Fog", render::FOGS[s.fog].0, s.fog, render::FOGS.len(), |i| set(&|s| s.fog = i)), choice("Mood of the game", MOODS[s.mood].1, s.mood, MOODS.len(), |i| set(&|s| s.mood = i)).tip("The light of the original game in its chapters")] }
/// Dynamic resolution
fn holds(s: Style) -> Row { let at = render::HOLDS.iter().rposition(|h| *h <= s.hold).unwrap_or(0); choice("Dynamic resolution", &if s.hold == 0 { "Off".into() } else { format!("For {} fps", s.hold) }, at, render::HOLDS.len(), |i| Act::Set(Style { hold: render::HOLDS[i], ..s })).tip("Draws smaller while the graphics card is too slow for that many") }
/// Whose textures: the game's, or the ones hd.py has made, no larger than this screen shows
fn larger(s: Style) -> Row {
    if dsf::hd::folder().is_none() { return locked("Textures", "Of the game").tip("The larger ones are not here: the folder hd is missing"); } let n = dsf::hd::times(); if n < 2 { return locked("Textures", "Of the game").tip("Larger ones would not be seen on this screen or do not fit on the card"); }
    choice("Textures", &if s.large { format!("{n}x larger") } else { "Of the game".into() }, s.large as usize, 2, |i| Act::Set(Style { large: i == 1, ..s })).tip("Only as large as this screen and the graphics card can use")
}
/// Day and night in the styles that know nothing between
fn daylight(s: Style) -> Row { choice("Time of day", if s.night() { "Night" } else { "Day" }, s.night() as usize, 2, |i| { let mut s = s; s.hour = i * sky::NIGHT; Act::Set(s) }) }
/// The first screen and the menu while driving have the same pages in the same order: what to drive and where, then the settings
/// Where to drive and in what
fn city(g: &Game) -> Vec<Row> {
    let s = g.looks.style(); let hour = if s.rich { sky::HOURS[s.hour].1 } else if s.night() { "Night" } else { "Day" };
    let all = vec![row("Cars", &g.name(), Act::Go(Page::Cars)).tip(&format!("{} cars, their paint and body", g.cars.len())), row("Garages", &format!("{}, tokens {} / {}", money(g.goals.got.money), g.goals.got.tokens.len(), g.media.tokens.len()), Act::Go(Page::Garages)).tip("Your money, garages, bought cars, film tokens and the boost"), row("Places", "", Act::Go(Page::Places)).tip("Other parts of the city"), row("Dares", "", Act::Go(Page::Dares)).tip("Small tasks of the game, run by its own scripts"), row("Weather and traffic", &format!("{hour}, {}", SORTS[s.sort()].to_lowercase()), Act::Go(Page::World)).tip("Time of day, rain, snow, fog, cars and people")];
    // another car, garages, places and other dares are for free driving only
    if g.in_mission() { all.into_iter().filter(|r| r.enter == Act::Go(Page::World)).collect() } else { all }
}
/// What can be done with the mission, activity or dare that runs; nothing in free driving
fn task(g: &Game) -> Vec<Row> {
    if !g.in_mission() { return vec![]; }
    let leave = match g.pause_layout() { dsf::scenes::STORY => "Leave the mission", dsf::scenes::ACTIVITY => "Leave the activity", _ => "Leave the dare" };
    vec![row("Start again", "", Act::Again).tip("From the beginning, with a car without dents"), row(leave, "", Act::EndDare).tip("Back to free driving")]
}
/// What can be done with the car now
fn now(g: &Game) -> Vec<Row> {
    let mut r = task(g); if !r.is_empty() { return r; } if g.above.is_some() { r.push(row("Back to your car", &g.controls.name(Action::Home), Act::Flip).tip("Down from Shift, into the car you came from")); } else { r.extend([row("Shift", &g.controls.name(Action::Shift), Act::Shift).tip("Up over the city, and down into another car"), row("Repair the car", "", Act::Flip).tip("Back on its wheels and without dents")]); }
    r.push(row("Back to start", g.places.get(g.place).map_or("", |p| &p.name), Act::Start).tip("Puts the car back where this drive began")); r
}
fn others() -> Vec<Row> { vec![row("Mods", &match dsf::mods::on().len() { 0 => "None".into(), n => format!("{n} on") }, Act::Go(Page::Mods)).tip("Textures, driving and places made by others"), row("About", "", Act::Go(Page::About)).tip("The car, the city and this computer")] }
/// Everything that can be set, one row for a kind
fn settings(g: &Game) -> Vec<Row> {
    vec![row("Graphics", &format!("{}, {}", render::LOOKS[g.looks.now].1, g.looks.level().map_or("Custom", |q| render::QUALITY[q])), Act::Go(Page::Graphics)).tip("How the city looks and how fast it runs"),
        row("Resolution and window", &shown(g.shown, &g.desk, g.screen.desk()), Act::Go(Page::Resolution)).tip("Fullscreen, borderless or windowed, V-Sync, HDR"),
        row("Sound and music", &playing(g), Act::Go(Page::Music)).tip("How loud, and the songs of the game"), row("Controls", g.pad.as_ref().map_or("Keyboard", |p| &p.0), Act::Go(Page::Controls)).tip("Keys, pad, steering wheel, gears"),
        row("View and instruments", "", Act::Go(Page::View)).tip("Camera, speed, map, VR"), row("Language", lang::ALL[lang::now()].1, Act::Go(Page::Language)).tip("The texts of the menu and of the game"), sharper(), face(g)]
}
fn doors(g: &Game) -> Vec<Row> {
    let mut r = vec![gap()]; r.extend(city(g)); r.extend([gap(), row("Settings", "", Act::Go(Page::Settings)).tip("Graphics, sound, keys, camera, language, the menu itself")]); r.extend(others()); r.push(row("Exit", "", Act::Exit)); r
}
/// The keys or buttons, a part of the list after the other; more: what no action stands for
fn keys(all: Vec<(Action, &'static str, String)>, more: &[(&str, &str, &str)], one: impl Fn(Action, &str, &str) -> Row) -> Vec<Row> { GROUPS.iter().flat_map(|part| std::iter::once(head(part)).chain(all.iter().filter(|a| a.0.group() == *part).map(|a| one(a.0, a.1, &a.2))).chain(more.iter().filter(|m| m.0 == *part).map(|m| info(m.1, m.2))).collect::<Vec<_>>()).collect() }

const START: usize = 8; // gaps above the first screen's own rows, for the name
const FIRST: f64 = 132.; const STEP: f64 = 28.; const TALL: f64 = 504.; const WIDE: f64 = 468.; const LEFT: f64 = 40.; // in units of a screen 720 high
/// Rows end at END, values at VEND, whatever the leaning edge of the panel does; from VALUE on a click changes a value; BAR: the line of a slider, from where, how long
const END: f64 = 456.; const VEND: f64 = END - 18.; const VALUE: f64 = 262.; const BAR: (f64, f64) = (VALUE + 16., VEND - VALUE - 16.);
pub struct Menu { store: Option<Box<dsf::scenes::garage::Store>>, failed_store: Option<Page>, /* the panes of the Modern look; None inside: the card cannot */ glass: Option<Option<Glass>>, pub open: bool, /* the map is the game's own, with its keys */ pub chart: bool, pause: Option<Box<dsf::scenes::Pause>>, /* the game's main menu, and whether the first page is drawn with it now */ title: Option<Box<Title>>, main: Option<bool>, classic: bool, /* the player's choice: the menu as in the game, whatever the picture looks like */ pub original: bool, /* the one the first page was opened with */ root: Option<bool>, /* ButtonListLayout of the game's pause menu, by what is being played */ pub layout: u32, /* pictures of mods, by mod and file */ prints: std::collections::HashMap<(String, String), Image>, /* what has to be done now, beside the instruments */ pub duty: duty::Shown, /* every page but the first one in the look of the game */ list: Option<Box<List>>, /* the game's files could not be read: ReDSF's own menu */ broken: bool, page: Page, at: usize, before: Vec<(Page, usize)>, sheet: Image, white: Image, /* the panel of the old dev menu */ blue: Image, badges: Image, /* the user's own badges for this window: how many times the game's size, and the thread that still reads them */ large: (usize, Option<std::thread::JoinHandle<Result<dsf::png::Image, String>>>), icons: Option<Image>, /* the thread that reads them: width, height, pixels */ reading: Option<std::thread::JoinHandle<Result<(usize, usize, Vec<u8>), String>>>, /* the name in its two sizes: on the first screen, at the top of the menu */ logos: [Option<Logo>; 2], /* the name from the game's files; tried once */ brand: Option<Option<Image>>, /* the page that is open and for how long, in seconds */ fresh: (Option<Page>, f64), /* where the bar of the chosen row is, and where it goes: page, scrolled, y */ bar: Cell<Option<(Page, f64, f64)>>, goal: Cell<Option<(Page, f64, f64)>>, asked: bool, last: (Page, usize), /* how far the list is scrolled; None: a page just opened */ top: Option<f64>, mouse: (i32, i32) }
impl Menu {
    pub fn new(m: &Media) -> Result<Menu, String> { let sheet = |s: &dsf::png::Image| Image::picture(s.w, s.h, &premultiplied(&s.px), RGBA8, true); Ok(Menu { store: None, failed_store: None, glass: None, open: false, chart: false, pause: None, title: None, main: None, classic: false, original: false, root: None, layout: dsf::scenes::FREE, duty: Default::default(), prints: Default::default(), list: None, broken: false, page: Page::Main, at: 0, before: vec![], sheet: sheet(&m.letters.sheet)?, blue: sheet(&dev::blue())?, badges: sheet(&m.plates)?, large: (0, None), white: Image::picture(1, 1, &[255; 4], RGBA8, false)?, icons: None, reading: None, logos: [None, None], brand: None, fresh: (None, 1.), bar: Cell::new(None), goal: Cell::new(None), asked: false, last: (Page::Start, 0), top: None, mouse: (-1, -1) }) }
    /// Draws the name anew for another size of the window. Before `draw`, outside of drawing
    pub fn ready(&mut self, size: (i32, i32), plan: Option<(Around, Vec<Line>)>, dt: f64, money: u32) -> Result<(), String> {
        if !self.open { self.fresh = (None, 1.); self.bar.set(None); return Ok(()); }
        if let (Some((around, lines)), true) = (plan, self.listed()) {
            let point = self.page_cursor().then(|| { let k = unit(size).max(f64::EPSILON); [self.mouse.0 as f64 / k, self.mouse.1 as f64 / k] });
            if let Some(l) = &mut self.list { return l.ready(dt, &around, &lines, self.at, size, point); }
        }
        if self.titled() {
            let point = self.page_cursor().then(|| { let k = unit(size).max(f64::EPSILON); [self.mouse.0 as f64 / k, self.mouse.1 as f64 / k] });
            if let Some(t) = &mut self.title { return t.ready(dt, self.at, &say("Settings").to_uppercase(), point); }
        }
        if self.original_page() {
            let point = self.page_cursor().then(|| {
                let k = unit(size).max(f64::EPSILON);
                [self.mouse.0 as f64 / k, self.mouse.1 as f64 / k]
            });
            if let Some(p) = &mut self.pause { return p.ready(dt, self.at, money, point); }
        }
        // a page comes in from the left, the bar runs to the chosen row; on the first page that is seen both are there
        self.fresh = match self.fresh { (Some(p), t) if p == self.page => (Some(p), t + dt), (None, _) => (Some(self.page), 1.), _ => (Some(self.page), 0.) };
        if let Some(to) = self.goal.get() { let y = match self.bar.get() { Some(b) if (b.0, b.1) == (to.0, to.1) && (b.2 - to.2).abs() > 0.3 => b.2 + (to.2 - b.2) * (1. - (-dt * 28.).exp()), _ => to.2 }; self.bar.set(Some((to.0, to.1, y))); }
        if self.brand.is_none() { self.brand = Some(data::need_game().and_then(|g| Parts::read(&g, false)).map_err(|e| dsf::log::note(&e)).ok().and_then(|p| p.name).map(dsf::sharp::picture).and_then(|n| Image::picture(n.w, n.h, &premultiplied(&n.px), RGBA8, true).ok())); }
        let i = match self.page { Page::Start => 0, Page::Main => 1, _ => return Ok(()) }; let tall = NAME[i] * unit(size); if self.logos[i].as_ref().is_none_or(|l| !l.suits(tall)) { self.logos[i] = Some(Logo::new(tall)?); } Ok(()) }
    /// A sharper sheet of the makers' badges, when the user has one: `badges.png` among the program's own files, the game's sheet (1024 x 500) made larger, everything at its old place.
    /// It is brought to the size this window needs, on a thread of its own; until then, and without the file, the game's stand there. Before `draw`; wait: at once, for a picture
    pub fn badges(&mut self, m: &Media, size: (i32, i32), wait: bool) -> Result<(), String> {
        let k = ((unit(size) * 0.86 * 1.2).round() as usize).clamp(1, 4); let (w, h) = (m.plates.w, m.plates.h);
        if self.large.0 != k && self.large.1.is_none() { self.large.0 = k; if let Some(f) = data::own("badges.png").filter(|f| f.is_file()) { self.large.1 = Some(std::thread::spawn(move || {
            let p = std::fs::read(&f).map_err(|e| e.to_string()).and_then(|b| dsf::png::read(&b))?; if p.w < w || (p.w * h).abs_diff(p.h * w) > p.w { return Err(format!("{} x {} is not {w} x {h} made larger", p.w, p.h)); } let k = k.min(p.w / w); Ok(p.smaller(w * k, h * k)) })); } }
        if self.large.1.as_ref().is_some_and(|t| wait || t.is_finished()) { match self.large.1.take().map(|t| t.join()) { Some(Ok(Ok(p))) => self.badges = Image::picture(p.w, p.h, &premultiplied(&p.px), RGBA8, false)?, Some(Ok(Err(e))) => dsf::log::note(&format!("badges.png: {e}")), _ => {} } } Ok(())
    }
    /// Now and then: the small pictures of the cars are read from the disk on a thread of their own, as soon as they are there, and go to the card when cars are being chosen. wait: at once, for a picture.
    /// Without a file of them, or with a broken one, another copy of the program makes them (`Game::pictures` was cut off)
    pub fn fetch(&mut self, cars: &[data::Name], wait: bool) {
        if self.icons.is_some() || self.asked && self.reading.is_none() && !self.cars() { return; } let Some(f) = icons::file(cars) else { return };
        if self.reading.is_none() { match std::fs::metadata(&f) {
            Ok(m) if m.len() == 0 => return, // none are wanted
            Ok(_) => { let (w, h) = (icons::ROW * icons::W, cars.len().div_ceil(icons::ROW) * icons::H); self.reading = Some(std::thread::spawn(move || std::fs::read(&f).map_err(|e| e.to_string()).and_then(|b| dsf::png::read(&b)).and_then(|p| if (p.w, p.h) == (w, h) { Ok((w, h, premultiplied(&p.px))) } else { Err(format!("{} x {} is not {w} x {h}", p.w, p.h)) }))); }
            Err(_) => { if self.cars() { self.take(); } return; }
        } }
        if !self.cars() || !wait && !self.reading.as_ref().is_some_and(|r| r.is_finished()) { return; }
        match self.reading.take().map(|r| r.join()) { Some(Ok(Ok((w, h, px)))) => self.icons = Image::picture(w, h, &px, RGBA8, true).map_err(|e| dsf::log::note(&format!("the pictures of the cars: {e}"))).ok(), Some(Ok(Err(e))) => { if !self.asked { dsf::log::note(&format!("the pictures of the cars: {e}")); } self.take(); } _ => {} }
    }
    fn take(&mut self) { if !self.asked && !cfg!(target_os = "android") { self.asked = true; if let Some(Err(e)) = std::env::current_exe().ok().map(|exe| std::process::Command::new(exe).arg("--icons").spawn()) { dsf::log::note(&format!("the pictures of the cars: {e}")); } } }
    /// The first screen of the program, with the city behind it
    pub fn begin(&mut self) { self.classic = false; (self.open, self.page, self.at, self.top) = (true, Page::Start, 0, None); self.before.clear(); self.go(Page::Start, &[]); self.before.clear(); self.at = START; self.anew(); }
    /// The first screen begins again: the main menu of the game comes in
    pub fn anew(&mut self) { self.main = None; if self.titled() { self.at = 0; } }
    /// Is the page drawn in the Modern look, with glass
    fn modern(&self) -> bool { self.open && !self.old_dev() && !self.titled() && !self.listed() && !(self.original_page() && self.pause.is_some()) && self.page != Page::PauseMap }
    /// Before `draw`, outside of drawing: what the glass shows
    pub fn look_through(&mut self, from: &Image) { if !self.modern() { return; } let g = self.glass.get_or_insert_with(|| Glass::new().map_err(|e| dsf::log::note(&format!("the glass of the menu: {e}"))).ok()); if let Some(Err(e)) = g.as_mut().map(|g| g.take(from)) { dsf::log::note(&format!("the glass of the menu: {e}")); *g = None; } }
    /// Is this the main menu of the game
    pub fn titled(&self) -> bool { self.open && self.original && self.page == Page::Start && self.title.is_some() }
    /// Does the film of the game's own menu play behind this page? Not where the city shows what is being chosen
    pub fn filmed(&self) -> bool { self.starting() && matches!(self.page, Page::Start | Page::Play | Page::Split | Page::Lan | Page::Fresh(_) | Page::Main | Page::Settings | Page::Extras | Page::Info | Page::Quit | Page::Controls | Page::Keys | Page::Buttons | Page::Wheel | Page::About | Page::Language | Page::Music | Page::Tell | Page::Update | Page::Setup | Page::Logs) }
    /// Is the program still at its first screen: then the camera looks at the city, except while a car is being chosen
    /// The list of games on the local network is on the screen
    pub fn seeking(&self) -> bool { self.open && self.page == Page::Lan }
    pub fn starting(&self) -> bool { self.first() && !self.cars() }
    /// The first screen or a page opened from it, also the one with the cars: nobody has driven yet, and the game's song for the menu plays
    pub fn first(&self) -> bool { self.open && (self.page == Page::Start || self.before.first().is_some_and(|b| b.0 == Page::Start)) }
    /// Once a picture, before `plan`: reads the game's menu when it is wanted for the first time, and changes the first page when the player has chosen the other look
    pub fn prepare(&mut self) {
        if !self.open { return; }
        if self.original && self.list.is_none() && !self.broken {
            match data::need_game().and_then(|game| List::read(&game)) {
                Ok(l) => self.list = Some(Box::new(l)),
                Err(e) => { dsf::log::note(&e); self.broken = true; }
            }
            match data::need_game().and_then(|game| { let mut t = Title::read(&game)?; t.speak(&dsf::media::strings(&game, dsf::lang::now())?); Ok(t) }) { Ok(t) => self.title = Some(Box::new(t)), Err(e) => dsf::log::note(&e) }
        }
        if self.page == Page::Main && self.root != Some(self.original) { self.choose_root(); }
        if self.page == Page::Start && self.main != Some(self.titled()) { let now = self.titled(); self.main = Some(now); self.at = if now { 0 } else { START }; self.last = (self.page, self.at); if let Some(t) = &mut self.title { t.open(); } }
    }
    /// Is this page drawn as a list of the game
    fn listed(&self) -> bool { self.original && !self.in_dev() && self.garage_screen().is_none() && self.list.is_some() && !self.original_page() && !self.titled() && self.page != Page::PauseMap }
    /// What the list of the game has to show now, in the player's language
    pub fn plan(&self, g: &Game) -> Option<(Around, Vec<Line>)> {
        if !self.open || !self.listed() { return None; }
        let rows = spoken(self.rows(g));
        // where the choice is about the picture, the city behind it has to be seen
        let seen = matches!(self.page, Page::Start | Page::Graphics | Page::More | Page::Setup | Page::World | Page::Cars | Page::Make(_) | Page::Film | Page::Shot | Page::Reel | Page::New | Page::Cast | Page::Scenes | Page::Photo);
        let mut tip = rows.get(self.at).filter(|r| !r.still()).map_or(String::new(), |r| r.tip.clone());
        let more = if self.cars() { let c = &g.car; say(&format!("{:.0} kg    {} gears    {:.0} km/h", c.mass, c.gears.len(), c.p(160) * 1.609)) } else if matches!(self.page, Page::Graphics | Page::More | Page::Setup) { say(&g.fps) } else { String::new() };
        if !more.is_empty() { if !tip.is_empty() { tip += "    "; } tip += &more; }
        let around = Around { page: format!("{:?}", self.page), title: say(&self.page.title(g)), above: self.before.last().map_or(String::new(), |b| say(&b.0.title(g))), tip, back: !self.before.is_empty(), shade: seen.then_some(if matches!(self.page, Page::Film | Page::Shot | Page::Reel | Page::New | Page::Cast | Page::Scenes | Page::Photo) { 0.3 } else { 0.5 }) };
        Some((around, rows.iter().map(line).collect()))
    }
    /// Up or down in the list of the game. Text above the first choice and below the last one is scrolled to
    fn browse(&mut self, by: i32, rows: &[Row]) {
        let lines: Vec<Line> = rows.iter().map(line).collect(); let (page, at) = (format!("{:?}", self.page), self.at); let Some(l) = &mut self.list else { return };
        l.sync(&page, &lines, at); let end = !(if by < 0 { &rows[..at.min(rows.len())] } else { rows.get(at + 1..).unwrap_or(&[]) }).iter().any(|r| !r.still());
        if !l.seen(at) || end && l.more(by) { l.scroll(by); return; } self.step(by, rows);
    }
    fn choose_root(&mut self) {
        self.classic = false;
        self.root = Some(self.original);
        self.at = 0;
        self.top = None;
        if !self.original { return; }
        if self.pause.as_ref().is_none_or(|p| p.layout != self.layout) {
            let read = |game: std::path::PathBuf| { let mut p = dsf::scenes::Pause::read(&game, self.layout)?; p.speak(&dsf::media::strings(&game, lang::now())?); Ok(p) };
            self.pause = None;
            match data::need_game().and_then(read) {
                Ok(p) => self.pause = Some(Box::new(p)),
                Err(e) => { dsf::log::note(&e); return; }
            }
        }
        if let Some(p) = &mut self.pause {
            self.classic = true;
            self.mouse = (-1, -1);
            self.at = p.initial();
            p.open(false);
        }
    }
    fn original_page(&self) -> bool { self.classic && matches!(self.page, Page::Main | Page::Quit) }
    pub fn page_cursor(&self) -> bool {
        self.open && (self.original_page() || self.titled() || self.listed()) && self.mouse.0 >= 0 && self.mouse.1 >= 0 && !system::fingers()
    }
    pub fn pause_map(&self) -> bool { self.open && self.page == Page::PauseMap }
    pub fn classic(&self) -> bool { self.open && self.classic }
    pub fn speak(&mut self, words: &std::collections::HashMap<u32, String>) { self.store = None; self.failed_store = None; if let Some(p) = &mut self.pause { p.speak(words); } if let Some(l) = &mut self.list { l.speak(words); } if let Some(t) = &mut self.title { t.speak(words); } }
    /// For a picture: everything has come in
    pub fn still_title(&mut self) { if let Some(t) = &mut self.title { t.still(self.at); } }
    pub fn still_pause(&mut self, money: u32) {
        if self.original_page() { if let Some(p) = &mut self.pause { p.still(self.at, money); } }
    }
    pub fn show(&mut self, page: Page) { self.classic = false; (self.open, self.page, self.at, self.top) = (true, Page::Main, 0, None); self.before.clear(); if page == Page::Main { self.choose_root(); if self.classic { self.last = (self.page, self.at); } } if matches!(page, Page::Film | Page::Photo | Page::Split) { self.page = page; } else if page != Page::Main { self.go(page, &[]); } }
    pub fn go(&mut self, page: Page, rows: &[Row]) {
        if self.page == Page::Quit && page == Page::Main || matches!(self.page, Page::Fresh(_) | Page::Split | Page::Lan) && page == Page::Play { self.back(); return; }
        if (self.page == Page::Quit || self.in_dev()) && page == Page::Start { self.begin(); return; }
        if let (Page::Dev(_), Some(i)) = (page, self.before.iter().position(|b| b.0 == page)) { (self.page, self.at, self.top) = (page, if self.original { 0 } else { self.before[i].1 }, None); self.before.truncate(i); return; } // its entries "Back"
        if page == Page::Quit {
            if let Some(p) = &mut self.pause {
                self.before.push((self.page, self.at));
                p.confirm(true);
                self.page = page;
                self.at = p.rows().position(|(id, _)| id == "default").unwrap_or(0);
                self.last = (page, self.at);
            }
            return;
        }
        self.before.push((self.page, self.at)); self.page = page; self.top = None; let first = |f: &dyn Fn(&Row) -> bool| rows.iter().position(f); self.at = first(&|r| page == Page::Sizes && r.value == "Chosen").or_else(|| first(&|r| matches!(page, Page::Sizes | Page::Language) && r.value == "In use")).or_else(|| first(&|r| r.pic.is_some() && !r.value.is_empty())).or_else(|| first(&|r| r.pic.is_some())).or_else(|| first(&|r| !r.still())).unwrap_or(0); if self.classic || matches!(page, Page::Garage(_)) { self.last = (page, self.at); } } // among tiles: the car that is being driven
    /// Black over the whole picture, 0 to 1
    pub fn black(&self, (w, h): (i32, i32), much: f64) { put(&Push { tex: self.white.tex, screen: [w as f32, h as f32], turn: [w as f32, 0., 0., h as f32], part: [0., 0., 1., 1.], tint: [0., 0., 0., much as f32], ..Push::default() }); }
    pub fn closes(&self, escaped: bool) -> Option<u32> { garage::noise::close(self.page, escaped) }
    /// The sound of what has just changed: another row, or a page left
    pub fn heard(&mut self) -> Option<u32> { let (now, was) = ((self.page, self.at), self.last); self.last = now; if !self.open || now == was { None } else if let Some(e) = garage::noise::change(was.0, now.0) { Some(e) } else if now.0 == was.0 { Some(if matches!(now.0, Page::Make(_)) { dsf::sound::SHUFFLE } else { dsf::sound::MOVE }) } else { Some(dsf::sound::BACK) } }
    fn back(&mut self) -> Act { self.top = None; match self.before.pop() { Some((p, at)) => {
            if self.classic && p == Page::Main {
                if let Some(root) = &mut self.pause {
                    if self.page == Page::Quit { root.confirm(false); } else { root.open(true); }
                }
            }
            (self.page, self.at) = (p, at); Act::None } None => Act::Close } }
    /// A size was chosen from the list: back to the page before, on its Apply
    pub fn sized(&mut self) { if self.page == Page::Sizes { self.back(); self.at = 2; } }
    /// What may be sent was chosen: back to where the question came from
    pub fn told(&mut self) { if matches!(self.page, Page::Tell | Page::Update | Page::Setup | Page::Logs) { self.back(); } }
    /// Once at the first screen, when there is a new version. "No" is chosen, so an Enter that was meant for "Drive" downloads nothing
    pub fn renew(&mut self, g: &[Row]) { self.go(Page::Update, g); self.at = g.iter().position(|r| r.enter == Act::Renew(Renew::No)).unwrap_or(self.at); update::asked(); }
    pub fn waits(&self) -> bool { self.open && self.page == Page::Start }
    /// The first screen, or the question of the first start on it
    pub fn waits_or_tells(&self) -> bool { self.open && matches!(self.page, Page::Start | Page::Tell) }
    pub fn renewing(&self) -> bool { self.open && self.page == Page::Update }
    /// The page changes by itself while it downloads: the choice has to stand on a row that can be chosen
    pub fn settle(&mut self, rows: &[Row]) { if rows.get(self.at).is_none_or(Row::still) { self.at = rows.iter().position(|r| !r.still()).unwrap_or(0); } }
    /// Is a car being chosen: then the camera shows it from all sides
    pub fn cars(&self) -> bool { self.open && matches!(self.page, Page::Cars | Page::Make(_)) }

    pub fn rows(&self, g: &Game) -> Vec<Row> {
        if let (true, Some(t)) = (self.titled(), &self.title) { return t.rows().map(|(d, name, shut)| if shut { info(&name, "") } else { row(&name, "", match d { Door::Story => Act::Go(Page::Play), Door::Settings => Act::Go(Page::Settings), Door::Extras => Act::Go(Page::Extras), _ => Act::Exit }) }).collect(); }
        if self.original_page() {
            if let Some(p) = &self.pause {
                return p.rows().map(|(id, label)| {
                    let act = match id {
                        "Map" => Act::Go(Page::PauseMap),
                        "Resume" => Act::Close,
                        "Replays" => Act::Go(Page::Create),
                        "Options" => Act::Go(Page::Settings),
                        "RestartMission" => Act::Again,
                        "QuitMission" => Act::EndDare,
                        "QuitToMainMenu" => Act::Go(Page::Quit),
                        "default" => Act::Go(Page::Main),
                        "Text.PauseMenu_Popup_Yes" => Act::Go(Page::Start),
                        // No campaign investigation or online sharing in ReDSF.
                        _ => return info(label, ""),
                    };
                    row(label, "", act)
                }).collect();
            }
        }
        let mut rows = Menu::page(self.page, g); if self.listed() { for r in &mut rows { r.pic = None; } } rows
    }
    pub fn page(page: Page, g: &Game) -> Vec<Row> {
        let s = g.looks.style(); let all = &mut { s }; 
        match page {
            Page::Start => { let mut r: Vec<Row> = (0..START).map(|_| gap()).collect(); r.push(row("Play game", "", Act::Go(Page::Play)).tip("Free play, a new game or New Game+")); r.extend(doors(g)); r }
            Page::Play => { let q = &g.goals.got; let (none, plus) = (q.bare(), !q.again(true).bare());
                let mut rows = vec![row("Free play", &if none { String::new() } else { money(q.money) }, Act::Close).tip("Into the city, with everything you have earned"),
                    row("New game", "", if none { Act::Fresh(false) } else { Act::Go(Page::Fresh(false)) }).tip("Money, garages, cars, upgrades, film tokens and dares begin from nothing"),
                    if plus { row("New Game+", "", Act::Go(Page::Fresh(true))).tip("Tokens and dares to win again; money, garages, cars and upgrades stay") } else { locked("New Game+", "Nothing to take along yet") },
                    gap(), row(if q.story == 0 { "Begin story" } else if q.story < dsf::missions::campaign::BUILT { "Continue story" } else { "Replay the story" }, "", Act::Story).tip("The first three missions. Enter skips the scene. Esc leaves the mission")];
                if !cfg!(metal) && !g.vr && !system::fingers() && !g.in_mission() {
                    rows.push(row("Split screen", "Free play", Act::Go(Page::Split))); // last, so that New game stays where it was
                    rows.push(row("Local network", "Free play", Act::Go(Page::Lan)));
                }
                rows
            }
            Page::Split if g.net.is_some() => {
                let mut rows = vec![row("Resume", "", Act::Close), info("Players", &format!("{} / {}", g.together(), dsf::online::PLAYERS))];
                let races = g.net.as_ref().is_some_and(|s| s.race.is_some());
                if !races { rows.push(row("Repair the car", "", Act::Flip)); }
                if !g.guest() {
                    if races { rows.push(row("End the race", "", Act::EndRace)); }
                    for k in [dsf::race::Kind::Pure, dsf::race::Kind::Sprint] { rows.push(row(k.title(), if k == dsf::race::Kind::Pure { "One long course" } else { "Five short courses" }, if g.together() > 1 { Act::Race(k) } else { Act::None }).tip("A race needs at least two players")); }
                }
                rows.push(row("Disconnect", "", Act::Solo));
                rows
            }
            Page::Lan => {
                let mut rows = vec![row("Host a game", "", Act::Host).tip("Others in the same network see it in this list. Everybody needs the same version and the same mods"), gap()];
                let games = g.lan.as_ref().map_or(&[][..], |l| &l.games);
                if games.is_empty() { rows.push(info("Looking for games", "")); }
                rows.extend(games.iter().map(|f| row(&f.at.ip().to_string(), &format!("{} / {}", f.players, f.most), if f.players < f.most { Act::Join(f.id) } else { Act::None })));
                rows.extend([gap(), row("Back", "", Act::Go(Page::Play))]);
                rows
            }
            Page::Split if g.local.is_some() => {
                let mut rows = vec![row("Resume", "", Act::Close)];
                if g.contest.is_some() { rows.push(row("Leave the race", "", Act::EndRace)); }
                else if g.target.is_some() { rows.push(row("Leave the game", "", Act::EndRace)); }
                else if g.survival.is_some() { rows.push(row("Leave the chase", "", Act::EndRace)); }
                else { rows.push(row("Repair both cars", "", Act::MendBoth)); }
                for k in [dsf::race::Kind::Pure, dsf::race::Kind::Sprint] { rows.push(row(k.title(), if k == dsf::race::Kind::Pure { "One long course" } else { "Best of five" }, Act::Race(k))); }
                for k in 0..dsf::survival::COURSES { rows.push(row(&format!("Survival {}", k + 1), "Flee from the police together", Act::Survival(k))); }
                rows.push(row("Tag", "Hold the tag as long as you can", Act::Target(dsf::target::Mode::Tag)));
                rows.push(row("Trail Blazer", "Drive in the light trails", Act::Target(dsf::target::Mode::Trail)));
                if g.windows() { rows.push(row("Use one display", "", Act::Displays)); }
                else if g.another_display { rows.push(row("Use two displays", "", Act::Displays)); }
                rows.push(row("End split screen", "", Act::Solo));
                rows.push(row("Back to start menu", "", Act::Go(Page::Start)));
                rows
            }
            Page::Split => vec![
                if g.pad_count >= 1 { row("Keyboard + gamepad", "", Act::Pair(false)) }
                else { locked("Keyboard + gamepad", "Connect a gamepad") },
                if g.pad_count >= 2 { row("Two gamepads", "", Act::Pair(true)) }
                else { locked("Two gamepads", "Connect two gamepads") },
                gap(), row("Back", "", Act::Go(Page::Play)),
            ],
            Page::Fresh(plus) => vec![row("Back", "", Act::Go(Page::Play)), row("Begin anew", "", Act::Fresh(plus)).tip(if plus { "Tokens and dares to win again; money, garages, cars and upgrades stay" } else { "Money, garages, cars, upgrades, film tokens and dares begin from nothing" }), gap(), info("The old progress is kept in a file beside it", "")],
            Page::Extras => { let mut r = city(g); r.push(gap()); r.extend(others()); r }
            Page::PauseMap | Page::Quit => vec![],
            Page::Main => {
                let mut r = vec![row("Resume", "", Act::Close)]; if g.fly.is_some() { r.push(row("Back to the car", &g.controls.name(Action::View), Act::Fly).tip("Leaves the free camera")); }
                r.extend(now(g)); let mut d = doors(g); d.insert(1 + city(g).len(), row("Photo and film", if g.tape.is_some() { "Recording" } else { "" }, Act::Go(Page::Create)).tip("Photo mode, free camera, film editor")); r.extend(d); r
            }
            // the first page of the game has only this door: the rest stands behind the settings, so that switching the menu moves nothing above
            Page::Settings => { let mut r = settings(g); if g.menu.classic && g.in_mission() { r.extend(city(g)); r.extend(others()); } else if g.menu.classic { r.push(row("Car and city", "", Act::Go(Page::City)).tip("Shift, repair, cars, garages, places, weather")); r.extend(others()); } r }
            Page::City => { let mut r = vec![head("Now")]; r.extend(now(g)); r.push(head("City")); r.extend(city(g)); r }
            Page::Create => {
                let mut r = vec![if g.vr { locked("Photo mode", "Not in VR") } else { row("Photo mode", "", Act::Photo(photo::Do::Open)).tip("Time stands still: camera, blur, light and weather for a picture") }, row(if g.fly.is_some() { "Back from the free camera" } else { "Free camera" }, "", Act::Fly).tip(&format!("Flies through the city without the car; {} goes back", g.controls.name(Action::View))),
                    head("Film"), row("Film editor", "", Act::Film(Do::Open)).tip("Cameras, cuts and light for a drive that was kept"), row("Keep the last minute", "", Act::Film(Do::Keep)).tip("Saves the last minute of driving for the film editor"), head("Compare with the game"), Row { side: None, ..switch("Record the drive", g.tape.is_some(), Act::Record) }.tip("Writes how the car moves into a file, for tests")];
                if data::twin().is_some() { r.push(row("The same place in the real game", "", Act::Twin)); } r
            }
            Page::Graphics => {
                let film = g.studio.is_some(); let q = if film { g.looks.same(false) } else { g.looks.level() }; let set = |f: &dyn Fn(&mut Style)| { let mut s = s; f(&mut s); Act::Set(s) }; let n = render::QUALITY.len(); let ways = Style::ways();
                let level = slider("Quality", q.map_or("Custom", |q| render::QUALITY[q]), q.unwrap_or(n), n + 1, |i| if i == n { if film { Act::None } else { Act::Custom } } else if film { Act::Set(g.looks.at(i)) } else { Act::Level(i) }).tip("Potato is the fastest; for Max speed does not count");
                let free = q.is_none() || film; let mut r = vec![choice("Mode", render::LOOKS[g.looks.now].1, g.looks.now, 3, Act::Look).tip("Each mode keeps its own settings"), level, head("Speed")]; if !film { r.push(holds(s)); } r.push(switch("Frame generation", s.twice, set(&|s| s.twice = !s.twice)).tip("A made up picture between two real ones, for one more of delay"));
                r.extend([head("Picture"), choice("Anti-aliasing", &if s.auto { format!("Auto ({})", render::EDGES[s.edges]) } else { render::EDGES[s.edges].into() }, if s.auto { 0 } else { ways.iter().position(|w| *w == s.edges).map_or(0, |i| i + 1) }, ways.len() + 1, |i| set(&|s| { s.auto = i == 0; if i > 0 { s.edges = ways[i - 1]; } })).tip("Auto takes what suits the mode and the quality")]); if s.rich { r.push(switch("Natural car paint", s.lacquer, set(&|s| s.lacquer = !s.lacquer)).tip("Off: cars shine like metal in the shade too, as before")); } r.push(gap());
                r.push(if free { row("Advanced", "", Act::Go(Page::More)).tip("Every setting on its own") } else { locked("Advanced", "Only with Custom").tip("Choose Custom as the quality to open it") }); r
            }
            Page::Resolution => {
                let (w, all) = (g.wish, g.desk.sizes(g.wish.way)); let way = win::WAYS.iter().position(|x| x.0 == w.way).unwrap_or(0); let at = all.iter().position(|x| *x == w.size).unwrap_or(0); let set = |f: &dyn Fn(&mut Style)| { let mut s = s; f(&mut s); Act::Set(s) }; let size = measure(w, &g.desk);
                let mut r = vec![choice("Display mode", win::WAYS[way].2, way, 3, |i| Act::Wish(Show { way: win::WAYS[i].0, size: None })).tip("Fullscreen, borderless fullscreen or windowed; counts after Apply"), if all.len() > 1 { Row { enter: Act::Go(Page::Sizes), ..choice("Resolution", &size, at, all.len(), |i| Act::Wish(Show { size: all[i], ..w })) }.tip("Enter shows all of them; counts after Apply") } else { locked("Resolution", &size).tip("Borderless has the size of the desktop: choose Fullscreen or Windowed for another") }];
                r.push(if w == g.shown { locked("Apply", "In use") } else { row("Apply", "Not used yet", Act::Apply) });
                r.extend([head("Screen"), choice("V-Sync", render::SYNCS[s.sync].0, s.sync, 3, |i| set(&|s| s.sync = i)), slider("HDR, brightness of white", &match render::PAPERS[s.hdr] { 0 => "Off".into(), p if gpu().bright() => format!("{p} cd/m²"), _ => "First switch HDR on in Windows".to_string() }, s.hdr, render::PAPERS.len(), |i| set(&|s| s.hdr = i))]); r
            }
            Page::Sizes => { let w = g.wish; g.desk.sizes(w.way).into_iter().map(|size| { let s = Show { size, ..w }; row(&measure(s, &g.desk), if s == g.shown { "In use" } else if s == w { "Chosen" } else if size.is_none() && w.way == Way::Full { "As the desktop" } else { "" }, Act::Wish(s)) }).collect() }
            Page::World => {
                let hour = if s.rich { choice("Time of day", sky::HOURS[s.hour].1, s.hour, sky::HOURS.len(), |i| { let mut s = s; s.hour = i; Act::Set(s) }) } else { daylight(s) }; if g.studio.is_some() { return std::iter::once(hour).chain(weather(s)).collect(); }
                let many = |name: &str, k: usize, what: &str| { let level = if k == 3 { g.beyond.people_level(g.loud[k]) } else { g.loud[k] }; let end = if k == 3 { g.beyond.people_step() } else { 10 }; slider(name, &if level == 0. { "None".into() } else if k == 3 { format!("{:.0}%", level / 0.006) } else { format!("{}{what}", g.most()[k - 2]) }, (level * 10.).round() as usize, end + 1, |v| Act::Loud(k, v)) };
                let mut r = vec![head("Time and weather"), hour]; if s.rich { r.push(switch("Time passes", g.loud[6] > 0., Act::Loud(6, if g.loud[6] > 0. { 0 } else { 10 })).tip("From the day to the night in a quarter of an hour, and back")); } r.extend(weather(s)); r.extend([head("On the streets"), many("Traffic", 2, " cars").tip("Fewer cars are faster"), many("People", 3, "").tip("100%: as many as the original game has at that place. Fewer people are faster"), switch("Police", g.loud[5] > 0., Act::Loud(5, if g.loud[5] > 0. { 0 } else { 10 })).tip("Patrol cars. Hit one, and a chase begins")]); r
            }
            Page::More => {
                let set = |f: &dyn Fn(&mut Style)| { let mut s = s; f(&mut s); Act::Set(s) }; let q = g.looks.same(g.studio.is_none()); let n = render::QUALITY.len(); let size = render::SCALES.iter().enumerate().min_by(|a, b| (a.1 - s.scale).abs().total_cmp(&(b.1 - s.scale).abs())).map_or(0, |a| a.0); let gens = if dsf::fsr::there().1 { 4 } else { 3 };
                let mut r = vec![choice("Start from", q.map_or("My own", |q| render::QUALITY[q]), q.unwrap_or(n - 1), n, |i| Act::Set(g.looks.at(i))), head("Speed"), slider("Drawn size", &format!("{:.0} %", s.scale * 100.), size, render::SCALES.len(), |i| set(&|s| s.scale = render::SCALES[i])), slider("Full detail up to", &format!("{:.0} m", render::FAR[s.view]), s.view, render::FAR.len(), |i| set(&|s| s.view = i)).tip("Simple blocks stand behind it. 900 m: as in the game"), choice("Generated frames by", render::GENS[s.gen.min(gens - 1)], s.gen.min(gens - 1), gens, |i| set(&|s| s.gen = i))];
                let mut flips = |names: &[&str], r: &mut Vec<Row>| for name in names { let Some(i) = render::SWITCHES.iter().position(|w| w.0 == *name) else { continue }; if *name == "neural" && !dsf::regen::there() || *name == "nrd" && (!dsf::nrd::there() || s.simple) || !s.rich && !["rays", "antilag", "frame", "large", "simple"].contains(name) { continue; } let mut t = s; t.flip(i); let w = render::SWITCHES[i]; r.push(switch(w.1, *(w.2)(all), Act::Set(t))); };
                flips(&["antilag", "simple"], &mut r); r.push(head("Light")); flips(&["rays"], &mut r); r.push(slider("Number of rays", render::DETAILS[s.detail.min(3)], s.detail, 4, |i| set(&|s| s.detail = i))); flips(&["paths", "neural", "nrd", "shafts"], &mut r); if s.rich { r.push(head("Sky")); } flips(&["clouds", "finer"], &mut r); r.push(head("Surfaces")); flips(&["large", "maps", "relief"], &mut r);
                r.push(head("Picture")); if s.rich { r.push(choice("Colours", render::FILMS[s.film], s.film, render::FILMS.len(), |i| set(&|s| s.film = i))); if s.film == 3 { r.push(choice("Colour grade", render::GRADES[s.grade], s.grade, render::GRADES.len(), |i| set(&|s| s.grade = i))); } } flips(&["blur", "focus", "flare", "fringe", "sharp", "frame"], &mut r); r.push(switch("Exposure and glow", g.effects, Act::Effects));
                r.extend([head("DLSS 5"), switch("DLSS 5", s.nr, set(&|s| s.nr = !s.nr)), slider("Strength", &format!("{}x", render::POWERS[s.power]), s.power, render::POWERS.len(), |i| set(&|s| s.power = i))]);
                if g.studio.is_none() { r.extend([head("All of them at once"), row("Best settings", if s.rich && g.best(s) == s { "on" } else { "" }, Act::Best), row("Keep these as the best", "", Act::Keep), row("Everything as it came", "", Act::Reset)]); } r
            }
            Page::Cars | Page::Make(_) => {
                let (p, n) = (g.model.paint, g.model.paints.len()); let two = |t: &str, i: usize, n: usize, act: &dyn Fn(i32) -> Act| if n > 1 { Row { side: Some([act(-1), act(1)]), ..row(t, &format!("{} of {n}", i + 1), act(1)) } } else { locked(t, "Only one") };
                let mut r = vec![head("This car"), two("Paint", p, n, &Act::Paint), two("Body", g.body, g.model.bodies, &Act::Body)]; let makes = makes(g); let on = |m: &[usize]| if m.contains(&g.at_car()) { "on" } else { "" };
                if let Page::Make(i) = page { r.push(head("Another car")); r.extend(makes.get(i).iter().flat_map(|m| &m.1).map(|&c| Row { pic: Some(Pic::Car(c)), ..row(&g.cars[c].model, on(&[c]), Act::Car(c)) })); }
                else { let k = [0, -1, 1, 2].iter().position(|k| *k == g.blink.0).unwrap_or(0); r.extend([choice("Indicators", ["Off", "Left", "Right", "Both"][k], k, 4, |i| Act::Blink([0, -1, 1, 2][i])), head("Another car")]); r.extend(makes.iter().enumerate().map(|(i, m)| Row { pic: Some(Pic::Badge(m.1.iter().find_map(|&c| g.media.labels.get(&g.cars[c].id)?.badge))), ..row(m.0, on(&m.1), Act::Go(Page::Make(i))) })); } r
            }
            Page::Music => {
                let d = g.sound.as_ref().map(|s| s.deck()).unwrap_or_default(); let mut r = vec![head("Volume"), loud(g, "Sounds", 0), loud(g, "Music", 1)]; if d.songs.is_empty() { r.push(head("The game's music was not found")); return r; }
                r.extend([head("Music"), switch("Playing", d.on, Act::Pause), Row { side: Some([Act::Skip(-1), Act::Skip(1)]), ..row("Song", &format!("{} of {}", d.now + 1, d.songs.len()), Act::Skip(1)) }, switch("In random order", d.mixed, Act::Mixed), head("Songs")]);
                r.extend(d.songs.iter().enumerate().map(|(i, s)| row(&format!("{}: {}", s.artist, s.title), &format!("{}{}:{:02}", if d.on && i == d.now { ">  " } else { "" }, s.seconds / 60, s.seconds % 60), Act::Song(i)))); r
            }
            Page::Film => {
                let Some(e) = &g.studio else { return vec![row("Open the editor", "", Act::Film(Do::Open))] }; let f = &e.film; let d = Act::Film; let two = |t: &str, v: &str, f: &dyn Fn(i32) -> Do| Row { side: Some([d(f(-1)), d(f(1))]), ..row(t, v, d(f(1))) };
                let mut r = vec![row(if e.play { "Stop" } else { "Play" }, "Space", d(Do::Play)), if e.busy().is_some() { row("Stop recording", "", d(Do::Stop)) } else { row("Record the film", "Enter", d(Do::Record)).tip("Draws every picture in the best quality and writes an MP4") }, row("Undo", "Z", d(Do::Undo)), row("Back to driving", "J", d(Do::Leave)),
                    head(&format!("Shot {} of {}", e.sel + 1, f.shots.len())), row("This shot", film::CAMS[e.cam()].1, Act::Go(Page::Shot)).tip("Its camera, pace, beginning and end"), row("Cars and people", &if f.cast.is_empty() { String::new() } else { f.cast.len().to_string() }, Act::Go(Page::Cast)).tip("More cars and people in the picture, and what they do at which second"),
                    head(&format!("Picture from {:.1} s on", e.s)), row("Style, quality, effects", "", Act::Go(Page::Graphics)), row("Time and weather", "", Act::Go(Page::World)), choice("The change comes", film::HOWS[e.how].1, e.how, 3, |i| d(Do::How(i))), two("It takes", &format!("{:.1} s", e.long), &Do::Slow)];
                r.extend(f.changes.iter().map(|c| info(&c.text, &format!("{:.1} s", c.at)))); if !f.changes.is_empty() { r.push(row("Take the last change away", "", d(Do::Forget))); } let form = studio::FORMATS.iter().position(|q| q.1 == f.size);
                r.extend([head("Film"), two("This film", &e.name, &Do::File), two("The drive", &f.take, &Do::Take), row("Format and sound", &form.map_or(format!("{}x{}", f.size.0, f.size.1), |i| studio::FORMATS[i].0.into()), Act::Go(Page::Reel)).tip("Also two styles side by side"), row("New film", "", Act::Go(Page::New)).tip("Cut by itself from the best moments, or a copy of this one"), row("Cutscenes of the game", "", Act::Go(Page::Scenes)).tip("From your own copy, with its cameras; everything can be changed"), row("Folder with the films", "", d(Do::Folder))]); r
            }
            Page::Scenes => { let Some(e) = &g.studio else { return vec![row("Open the editor", "", Act::Film(Do::Open))] }; let now = e.film.scene().unwrap_or(""); e.scenes.iter().enumerate().map(|(i, s)| row(&s.0.replace('_', " "), if now == s.1.to_string() { "Now" } else { "" }, Act::Film(Do::Cast(Part::Scene(i))))).collect() }
            Page::Cast => {
                let Some(e) = &g.studio else { return vec![row("Open the editor", "", Act::Film(Do::Open))] }; let f = &e.film; let d = |p: Part| Act::Film(Do::Cast(p)); let two = |t: &str, v: &str, f: &dyn Fn(i32) -> Part| Row { side: Some([d(f(-1)), d(f(1))]), ..row(t, v, d(f(1))) }; let who = e.who.min(f.cast.len()); let me = who.checked_sub(1).map(|i| &f.cast[i]); let name = me.map_or(cast::CAR, |a| &a.name);
                let mut r = vec![choice("Who", &me.map_or("The car of the drive".into(), |a| crew::called(g, a)), who, f.cast.len() + 1, |i| d(Part::Who(i)))]; let (now, part) = f.at(e.s); let shot = &f.shots[now]; let t = shot.time(part); let mut foot = false;
                let place = |r: &mut Vec<Row>, at: &cast::Spot| { r.push(row("Put where the picture looks", "", d(Part::Here)).tip("The middle of the picture, on the ground. V: own camera")); let m = |x: f64| if at.by.is_some() { format!("{x:.2} m") } else { format!("{x:.1}") }; r.extend([two("To the left", &m(at.x), &Part::Side), two("Ahead", &m(at.z), &Part::Ahead), two("Turned", &format!("{:.0}°", at.heading), &Part::Turn)]); };
                match me.map(|a| &a.role) {
                    None => {} Some(cast::Role::Drives(_, late)) => r.extend([two("The drive", &crew::called(g, me.unwrap()), &Part::Kind), two("Begins later by", &format!("{late:.1} s"), &Part::Late)]),
                    Some(cast::Role::Parked { paint, driver, at, .. }) => { r.extend([two("Car", &crew::called(g, me.unwrap()), &Part::Kind), two("Paint", &paint.map_or("Usual".into(), |p| (p + 1).to_string()), &Part::Paint), switch("Somebody at the wheel", *driver, d(Part::Driver))]); place(&mut r, at); }
                    Some(cast::Role::Person { at, .. }) => { foot = true; r.push(two("Looks", &crew::called(g, me.unwrap()), &Part::Kind)); place(&mut r, at); }
                }
                if me.is_some() { r.extend([switch("The camera follows, in this shot", shot.on.as_deref() == Some(name), d(Part::Star)), row("Take out of the film", "", d(Part::Sack))]); }
                r.push(head(&format!("At {t:.1} s of the drive")));
                if foot { let l = if let Some(cast::Role::Person { look, .. }) = me.map(|a| &a.role) { g.acts(*look) } else { vec![] }; r.extend([row("Walks to where the picture looks", "", d(Part::Walk)).tip("Again at the same second: one more point of the way"), row("Turns to where the picture looks", "", d(Part::Face)), Row { enter: d(Part::Act), ..two("Plays an animation", &l.get(e.act % l.len().max(1)).cloned().unwrap_or_default(), &Part::Which) }.tip("Left and right: which one. Enter: from this second on")]); }
                else { r.extend(cast::DOORS.iter().zip(crew::DOORS).map(|(x, n)| { let is = f.cues.iter().filter(|c| c.who == name && c.t <= t).filter_map(|c| match c.deed { cast::Deed::Door(q, o, _) if q == x.1 => Some(o), _ => None }).last().unwrap_or(false); row(n, if is { "Shut it" } else { "Open it" }, d(Part::Door(x.1))) })); r.push(row("Indicators", ["Left", "Off", "Right", "Both"][(cast::blink(&f.cues, name, t).0 + 1) as usize], d(Part::Blink))); if me.is_some() { r.extend([switch("Siren", cast::siren(&f.cues, name, t), d(Part::Siren)), switch("Brake lights", cast::brake(&f.cues, name, t), d(Part::Brake)), row("Horn", "", d(Part::Horn))]); } }
                let own: Vec<(usize, &cast::Cue)> = f.cues.iter().enumerate().filter(|c| c.1.who == name).collect(); if !own.is_empty() { r.push(head("What happens")); } r.extend(own.into_iter().map(|(i, c)| { let (n, v) = crew::says(&c.deed); let at = format!("{:.1} s", c.t); Row { enter: d(Part::Out(i)), ..two(n, &if v.is_empty() { at } else { format!("{v}    {at}") }, &|by| Part::Cue(i, by)) }.tip("Left, right: earlier, later. Enter: take it out") }));
                r.extend([head("One more"), row("A parked car", "", d(Part::Car)), row("Somebody on foot", "", d(Part::Person)), row("A car that drives behind", "", d(Part::Behind)).tip("The program makes the drive, as long as the film's own. A parked car chosen above says which car"), row("Undo", "Z", Act::Film(Do::Undo))]); r
            }
            Page::Reel => {
                let Some(e) = &g.studio else { return vec![row("Open the editor", "", Act::Film(Do::Open))] }; let f = &e.film; let d = Act::Film; let form = studio::FORMATS.iter().position(|q| q.1 == f.size); let split = film::SPLITS.iter().position(|s| s.0 == f.split); let against = match f.against.as_deref() { None => 0, Some(s) if s.contains("console") => 2, _ => 1 };
                let mut r = vec![choice("Format", &form.map_or(format!("{}x{}", f.size.0, f.size.1), |i| studio::FORMATS[i].0.into()), form.unwrap_or(0), studio::FORMATS.len(), |i| d(Do::Format(i))), row("Pictures in a second", &format!("{:.0}", f.fps), d(Do::Rate)), switch("Sound of the game", f.sound, d(Do::Sound)), switch("Instruments", f.hud, d(Do::Hud)), switch("Films of the game over its cutscenes", f.movies, d(Do::Movies)), head("Two styles side by side"), choice("Compare with", ["Nothing", "Original", "Console"][against], against, 3, |i| d(Do::Against(i)))];
                if against > 0 { r.extend([choice("The line", split.map_or("Own", |i| film::SPLITS[i].1), split.unwrap_or(0), film::SPLITS.len(), |i| d(Do::Split(i))), switch("Names of the styles", f.labels, d(Do::Labels))]); } r
            }
            Page::New => { let mut r = vec![head("Cut by itself from the best moments")]; r.extend(studio::LENGTHS.iter().enumerate().map(|(i, l)| row(&format!("{l:.0} seconds"), "", Act::Film(Do::Auto(i))).tip("Takes the place of the shots of this film; Undo brings them back"))); r.extend([head("From this film"), row("A copy under a new name", "", Act::Film(Do::New))]); r }
            Page::Photo => {
                use photo::Do as D; let (Some(p), Some(f)) = (&g.photo, &g.fly) else { return vec![row("Open the photo mode", "", Act::Photo(D::Open))] }; let d = Act::Photo; let set = |f: &dyn Fn(&mut Style)| { let mut s = s; f(&mut s); Act::Set(s) };
                let mut r = vec![row("Take the picture", "Enter", d(D::Take)), choice("Size", photo::SIZES[p.size], p.size, 3, |i| d(D::Size(i))), row("Folder with the pictures", "", d(D::Folder)), row("Back to driving", &g.controls.name(Action::View), d(D::Leave)), head("Camera"), choice("Moves", if p.round.is_some() { "Round the car" } else { "Flies" }, 0, 2, |_| d(D::Round)), slider("Tilt", &format!("{:.0}°", p.tilt), photo::place(photo::TILTS, p.tilt, photo::tilt), photo::TILTS, |i| d(D::Tilt(i))), slider("Angle of view", &format!("{:.0}°", f.fov), photo::place(photo::ANGLES, f.fov, photo::angle), photo::ANGLES, |i| d(D::Angle(i))),
                    head("Depth of field"), slider("Blur", &if p.soft == 0 { "Off".into() } else { format!("{} %", p.soft * 10) }, p.soft, photo::SOFTS, |i| d(D::Soft(i))), choice("Sharp at", photo::SHARPS[p.sharp], p.sharp, 3, |i| d(D::Sharp(i)))]; if p.sharp == 2 { r.push(slider("Distance", &format!("{:.1} m", p.far), photo::place(photo::FARS, p.far, photo::far), photo::FARS, |i| d(D::Far(i)))); }
                r.extend([head("Picture"), choice("Mode", render::LOOKS[g.looks.now].1, g.looks.now, 3, Act::Look), choice("Colours", render::FILMS[s.film], s.film, render::FILMS.len(), |i| set(&|s| s.film = i)), if s.rich { let x = p.sun.unwrap_or(s.hour as f64); slider("Time of day", sky::HOURS[(x.round() as usize).min(sky::NIGHT)].1, (x * 10.).round() as usize, photo::HOURS, |i| d(D::Hour(i))) } else { daylight(s) }]); r.extend(weather(s)); r
            }
            Page::Shot => {
                let Some(e) = &g.studio else { return vec![row("Open the editor", "", Act::Film(Do::Open))] }; let q = e.shot(); let c = &q.cam; let d = Act::Film; let two = |t: &str, v: String, f: &dyn Fn(i32) -> Do| Row { side: Some([d(f(-1)), d(f(1))]), ..row(t, &v, d(f(1))) }; let range = |v: &[f64], n: usize, u: &str| v.iter().map(|x| format!("{x:.n$}")).collect::<Vec<_>>().join(", ") + u;
                let mut r = vec![two("Shot", format!("{} of {}", e.sel + 1, e.film.shots.len()), &Do::Pick), choice("Camera", film::CAMS[e.cam()].1, e.cam(), film::CAMS.len(), |i| d(Do::Cam(i))), choice("Pace", e.pace().map_or("Own", |i| studio::PACES[i].0), e.pace().unwrap_or(0), studio::PACES.len(), |i| d(Do::Pace(i))), two("Begins at", format!("{:.1} s", q.from), &Do::From), two("Ends at", format!("{:.1} s", q.to), &Do::To), head("Camera")];
                if matches!(c.kind, film::Kind::Around | film::Kind::Mount) { r.push(two("Turned", range(&c.angle, 0, "°"), &Do::Turn)); } if matches!(c.kind, film::Kind::Around | film::Kind::Stand | film::Kind::Mount) { r.extend([two("Distance", range(&c.far, 1, " m"), &Do::Far), two("Height", range(&c.high, 1, " m"), &Do::High), two("Field of view", if c.fov == [0.] { "Zooms by itself".into() } else { format!("{}, {} mm", range(&c.fov, 0, "°"), c.fov.iter().map(|x| format!("{:.0}", film::mm(*x))).collect::<Vec<_>>().join(", ")) }, &Do::Fov)]); }
                if c.kind == film::Kind::Free { r.extend([row("Points", &format!("{}, more with V and K", q.keys.len()), d(Do::Hand)), switch("Always looks at the car", c.follow, d(Do::Follow)), row("Only the first point", "", d(Do::NoKeys))]); } if !matches!(c.kind, film::Kind::Chase | film::Kind::Bonnet | film::Kind::Bumper) { r.push(two("Shake of the hand", if c.shake == 0. { "None".into() } else { format!("{:.0} %", c.shake * 100.) }, &Do::Shake)); }
                if c.kind == film::Kind::Stand { r.push(two("Rails along the road", if c.slide.iter().all(|x| *x == 0.) { "None".into() } else { range(&c.slide, 1, " m") }, &Do::Slide)); }
                r.extend([two("Aperture", if c.stop.is_empty() { "All sharp".into() } else { format!("f/{}", range(&c.stop, 1, "")) }, &Do::Glass), two("Leans", range(&c.roll, 0, "°"), &Do::Lean)]); if !matches!(c.kind, film::Kind::Chase | film::Kind::Bonnet | film::Kind::Bumper) { r.extend([two("Held in the hand", if c.hand == 0. { "No".into() } else { format!("{:.0} %", c.hand * 100.) }, &Do::Sway), switch("Starts and stops gently", c.ease, d(Do::Ease)), switch("The car keeps its size (dolly zoom)", c.hold, d(Do::Hold))]); }
                r.extend([head("Change the film"), row("Cut here in two", "X", d(Do::Cut)), row("A new shot after this one", "", d(Do::Add)), row("Take this shot out", "Del", d(Do::Drop)), row("Undo", "Z", d(Do::Undo))]); r
            }
            Page::Garage(p) => p.rows(g),
            Page::Garages => {
                let q = &g.goals.got; let mut r = vec![info("Money", &money(q.money)), info("Film tokens", &format!("{} of {}", q.tokens.len(), g.media.tokens.len())), row("Cars for sale", &if q.garages.is_empty() { "Needs a garage".into() } else { format!("{} yours", q.cars.len()) }, Act::Go(Page::Shop)).tip("The game's prices. Every garage brings more cars")];
                if !q.garages.is_empty() { r.push(row("Jump to garage", "", Act::Go(Page::Garage(GaragePage::Jump)))); }
                r.push(head("Upgrades")); r.extend(garage::upgrades(g)); r.push(head("Garages"));
                r.extend(g.media.depots.iter().enumerate().map(|(i, d)| { let (own, here) = (q.garages.contains(&d.id), g.goals.at == Some(i)); let price = if d.price == 0 { "Free".into() } else { money(d.price) }; row(&data::plain(&d.name), &if own { "Yours".into() } else if here { format!("Buy: {price}") } else { price }, Act::Depot(i)).tip(if own { "Go there: the car is repaired" } else if here { "You are here" } else { "Drive there to buy it" }) })); r
            }
            Page::Shop => { let q = &g.goals.got; let r: Vec<Row> = g.media.offers.iter().enumerate().filter(|(_, o)| q.cars.contains(&o.car) || q.offered(o)).filter_map(|(i, o)| { let c = g.cars.iter().find(|c| c.id == o.car)?; Some(row(&c.full(), &if q.cars.contains(&o.car) { "Yours".into() } else { money(o.price) }, garage::offer(g,i)).tip(&format!("You have {}", money(q.money)))) }).collect(); if r.is_empty() { vec![head("Buy a garage first")] } else { r } }
            Page::Mods => {
                let mut r = vec![row("Beyond the original", &match g.beyond.many() { 0 => "Off".into(), n => format!("{n} on") }, Act::Go(Page::Beyond)).tip("Small changes that the game of 2011 does not have. All are off at first"), head("Mods")]; if g.mods.0.is_empty() { r.push(info("No mods here yet", "")); } r.extend(g.mods.0.iter().enumerate().map(|(i, m)| { if !m.refused.is_empty() { return row(&m.name, "Refused", Act::None).tip(&m.refused[0]); } let about = if !m.wrong.is_empty() { format!("Not understood: {}", m.wrong.join("; ")) } else { let by = if m.by.is_empty() { String::new() } else { format!("By {}. ", m.by) }; format!("{by}{}", if m.about.is_empty() { m.holds() } else { format!("{} ({})", m.about, m.holds()) }) }; switch(&m.name, g.mods.1.contains(&m.key), Act::Mod(i)).tip(&about) }));
                let mut now: Vec<&str> = dsf::mods::on().iter().map(|m| m.key.as_str()).collect(); let mut then: Vec<&str> = g.mods.0.iter().filter(|m| m.refused.is_empty()).map(|m| m.key.as_str()).filter(|k| g.mods.1.iter().any(|w| w == k)).collect(); now.sort(); then.sort();
                r.push(gap()); if dsf::safe::no_mods() { r.push(info("Started without mods this once", "")); } else if now != then { r.push(info("Counts from the next start", "")); } r.push(row("Open the folder of mods", "", Act::Mods).tip("Every mod is a folder of its own. It holds only data, no programs")); r
            }
            Page::Dev(i) => dev::rows(i, g), Page::Beyond => dsf::beyond::ALL.iter().enumerate().map(|(i, b)| switch(b.1, g.beyond.on(i), Act::Beyond(i)).tip(b.2)).chain((g.beyond.on(dsf::beyond::DEV) && !g.menu.first() && g.studio.is_none() && g.photo.is_none()).then(|| row("Open the dev menu", "", Act::Go(Page::Dev(dev::first()))))).collect(),
            Page::Dares => g.in_mission().then(|| row("End this dare", "", Act::EndDare)).into_iter().chain(g.playing.dares.iter().map(|(d, text)| row(text, &if g.goals.got.dares.contains(&d.id) { "Won".into() } else { money(d.pays) }, Act::Dare(d.id)))).collect(),
            Page::Places => g.places.iter().enumerate().map(|(i, p)| row(&p.name, if i == g.place { "Last" } else { "" }, Act::Place(i))).collect(),
            Page::View => {
                let mut r = vec![Row { side: Some([Act::Camera; 2]), ..row("Camera", if g.vr { ["Driver's seat", "Behind the car"][g.behind as usize] } else { ["Chase", "Bonnet", "Bumper", "Driver's eyes", "Thrill Cam"][g.camera] }, Act::Camera) }, Row { side: None, ..switch("VR headset", g.vr, Act::Vr) }.tip("The program starts again")]; if g.vr { r.push(row("Centre the view", "", Act::Centre)); }
                r.extend([head("Instruments"), switch("Map and speed", !g.clean, Act::Bare), Row { side: Some([Act::Mph; 2]), ..row("Speed in", if g.hud.mph { "mph" } else { "km/h" }, Act::Mph) }, Row { side: Some([Act::Map; 2]), ..row("Minimap", if g.hud.wide { "Far (3x)" } else { "Near" }, Act::Map) }.tip(&format!("Far shows three times as much of the city; while driving hold {}", g.controls.name(Action::Map)))]);
                r
            }
            Page::Controls => vec![Row { side: Some([Act::Gears; 2]), ..row("Gears", if g.hands[0] > 0. { "By hand" } else { "Automatic" }, Act::Gears) }.tip(&format!("By hand: {} up, {} down", g.controls.name(Action::GearUp), g.controls.name(Action::GearDown))),
                head("Keyboard"), row("Keys", "", Act::Go(Page::Keys)).tip("What every key does, and other keys for it"), match &g.board { Some(n) => switch("Depth of the keys", g.hands[2] > 0., Act::Depth).tip(&format!("{n}: how far a key is down counts")), None => locked("Depth of the keys", "No such keyboard").tip("For keyboards with Hall effect") },
                head("Mouse"), { let i = (g.hands[3] * 20.).round() as usize; slider("Speed of the mouse", &format!("{:.0} %", g.hands[3] * 100.), i, 21, |v| Act::Mouse(v * 5)).tip("How fast the mouse turns the camera behind the car") },
                head("Pad"), match &g.pad { Some((name, _)) => row("Buttons", name, Act::Go(Page::Buttons)).tip("What every button does"), None => locked("Buttons", "No pad found") }, loud(g, "Shaking", 4),
                head("Steering wheel"), row("Setup and force", g.wheel.0.as_deref().unwrap_or("None found"), Act::Go(Page::Wheel)).tip("Wheel, pedals, shifter, and how strongly the wheel pulls")],
            Page::Wheel => { let mut r = vec![head(g.wheel.0.as_deref().unwrap_or("No wheel, pedals or shifter found"))]; if let Some(t) = &g.wheel.1 { r.extend([head(t), row("I have none: leave it out", "", Act::Teach), row("Stop, change nothing", "", Act::Untaught)]); } else { if g.wheel.0.is_some() { r.push(row(if g.wheel.2 { "Set it up again" } else { "Set it up" }, "", Act::Teach)); } let i = (g.hands[1] * 10.).round() as usize; r.push(slider("Force", &if i == 0 { "Off".into() } else { format!("{} %", i * 10) }, i, 11, Act::Force)); } r }
            Page::Keys => {
                let mut r: Vec<Row> = keys(g.controls.list(), &[("Camera and map", "Look round", "Mouse"), ("Shift", "Fly", "Mouse"), ("Menu", "Full screen", "F11")], |a, what, k| if g.ask == Some(a) { row(what, "Press a key", Act::None).tip("The new key, or Esc to leave it as it is") } else { row(what, k, Act::Key(a)).tip(g.said.as_ref().filter(|s| s.0 == a).map_or("Enter, then the new key", |s| &s.1)) });
                r.extend([head("All of them at once"), row("Keys as they came", "", Act::Keys).tip("Forgets every key that was changed here or in keys.txt")]); r
            }
            Page::Buttons => match &g.pad { Some((_, kind)) => keys(g.controls.buttons(*kind), &[], |_, what, b| info(what, b)), None => vec![head("No pad found")] },
            Page::Language => { static HERE: std::sync::LazyLock<Vec<bool>> = std::sync::LazyLock::new(|| data::need_game().map_or(vec![], |d| (0..lang::ALL.len()).map(|i| media::speaks(&d, i)).collect())); lang::ALL.iter().enumerate().map(|(i, l)| row(l.1, if i == lang::now() { "In use" } else { "" }, Act::Language(i)).tip(if HERE.get(i) == Some(&false) { "Not in this copy of the game: only the menu changes" } else { "The texts of the menu and of the game" })).collect() }
            Page::About => {
                let mut r = vec![info("ReDSF", env!("CARGO_PKG_VERSION")), head("Updates")]; if let Some(v) = update::version() { r.push(row("New version", &v, Act::Go(Page::Update)).tip("What is on GitHub, and the update")); } r.push(switch("Look for new versions", update::on(), Act::Renew(Renew::Look)).tip("Asks GitHub at every start. Nothing is downloaded without a yes")); if let Some(v) = update::before() { r.push(row("Back to the version before", &v, Act::Renew(Renew::Back)).tip("The program starts again. Settings and saves stay")); }
                r.push(head("When something does not work")); r.push(row("First settings", "", Act::Go(Page::Setup)).tip("The questions of the first start again")); r.push(switch("Safe options", dsf::safe::on(), Act::Safe).tip("Without ray tracing and extras of the card, for when it crashes. The program starts again")); r.push(row("Logs and crashes", "", Act::Go(Page::Logs)).tip("What is written down, and sending it to the author")); if telemetry::ready() { r.push(row("Sent to the author", telemetry::level().name(), Act::Go(Page::Tell)).tip("Crash reports and a few numbers, only if you want")); }
                r.push(head("Program")); if dsf::discord::ready() { r.push(switch("Status on Discord", g.discord.on, Act::Discord)); } if !dsf::bundle::whole() { r.push(row("Choose the folder of the game", "", Act::Folder)); } r.push(row("Information", "", Act::Go(Page::Info)).tip("The car, the city and this computer")); r
            }
            Page::Logs => {
                let l = dsf::after::logs(); let kept = dsf::after::KEPT; let mut r = vec![head("Writing"), switch("Detailed log", dsf::safe::detailed(), Act::Detail).tip("Writes down every step on the graphics card, in the folder logs"), switch("Speed in the log", l.speed, Act::Logs(dsf::after::Logs { speed: !l.speed, ..l })).tip("Pictures a second and what takes the time, every 5 s"),
                    choice("Logs that are kept", &kept[l.kept].to_string(), l.kept, kept.len(), |kept| Act::Logs(dsf::after::Logs { kept, ..l })).tip("Older ones are removed at the next start"), row("Open the folder", "", Act::LogFolder).tip("Every start has a file of its own")];
                if telemetry::ready() { r.extend([head("To the author"), row("Send the log of now", dsf::after::sending(), Act::SendLog).tip("Once, whatever is chosen below. Folders and your name are taken out"), switch("Ask after a crash", l.ask, Act::Logs(dsf::after::Logs { ask: !l.ask, ..l })).tip("May the log be sent: asked each time, unless crash reports go by themselves"), row("Sent by itself", telemetry::level().name(), Act::Go(Page::Tell)).tip("Crash reports and a few numbers, only if you want")]); } r
            }
            Page::Info => { let mut r = vec![]; r.extend(g.about().lines().map(|l| if l.is_empty() { gap() } else { info(l, "") })); if let Some(t) = lent() { r.push(info(&t, "")); r.push(gap()); } r }
            Page::Update => {
                let v = update::version().unwrap_or_default(); let mut r = vec![info("Your version", env!("CARGO_PKG_VERSION")), info("On GitHub", &v), gap()]; let page = row("Open the page on GitHub", "", Act::Renew(Renew::Page)).tip("What is new in it"); let hide = |t: &str| row(t, "", Act::Renew(Renew::No)); let never = row("Never show again", "", Act::Renew(Renew::Never)).tip("Can be changed at any time under About");
                match (update::step(), update::can()) {
                    (Step::Nothing, _) => r = vec![info("This is the newest version", ""), gap(), hide("Back")],
                    (Step::Found, Can::Yes) => r.extend([info("A new version is available.", ""), info("Do you want to update?", ""), gap(), row("Yes", "", Act::Renew(Renew::Yes)).tip("Downloads it from GitHub and starts again. Settings, saves and mods stay"), hide("No").tip("Asks again at the next start"), never, page]),
                    (Step::Found, Can::NoBuild) => r.extend([info("There is a new version on GitHub, but no", ""), info("finished build of it for this system.", ""), gap(), page, hide("No"), never]),
                    (Step::Found, Can::ByHand) => r.extend([info("There is a new version on GitHub. This copy was", ""), info("built or installed another way: update it there.", ""), gap(), page, hide("No"), never]),
                    (Step::Loading, _) => r.extend([Row { fill: Some(update::part()), ..info("Downloading", &format!("{:.0} %", update::part() * 100.)) }, gap(), hide("Go on in the background").tip("It is finished under About, New version")]),
                    (Step::Ready, _) => r.extend([info("The new version is ready.", ""), gap(), row("Restart and update", "", Act::Renew(Renew::Restart)).tip("Settings, saves and mods stay"), hide("Later")]),
                    (Step::Failed, _) => r.extend([info("The update did not work.", ""), info("Your version stays as it was.", ""), gap(), row("Try again", "", Act::Renew(Renew::Yes)), page, hide("Back")]),
                } r
            }
            // once, before anybody has driven, and again from About. The city behind it is drawn with what is chosen, and the line at the bottom says how fast
            Page::Setup => {
                let mut r = vec![info("The city behind the menu shows every change.", ""), info("All of it can be changed later.", ""), head("Picture")]; let n = render::QUALITY.len();
                if g.advice().is_some() { r.push(switch("Set by itself", g.fitting.free, Act::Advised).tip("The quality for this card and this screen. The mode is yours to choose")); }
                r.push(choice("Mode", render::LOOKS[g.looks.now].1, g.looks.now, 3, Act::Look).tip("Original: as in 2011. Console: as on the consoles. Modern: new light")); 
                let q = g.looks.level(); r.push(slider("Quality", q.map_or("Custom", |q| render::QUALITY[q]), q.unwrap_or(n - 1), n, Act::Level).tip("Lower when the city moves in jerks"));
                r.push(holds(s)); r.push(larger(s));
                if !system::fingers() { r.push(row("Resolution and window", &shown(g.shown, &g.desk, g.screen.desk()), Act::Go(Page::Resolution)).tip("Fullscreen, borderless or windowed, V-Sync, HDR")); }
                r.extend([head("Game"), face(g), row("Language", lang::ALL[lang::now()].1, Act::Go(Page::Language)).tip("The texts of the menu and of the game"), row("Weather and traffic", "", Act::Go(Page::World)).tip("Fewer cars and people help a slow processor"), row("Sound and music", "", Act::Go(Page::Music)).tip("How loud, and the songs of the game"), row("Controls", g.pad.as_ref().map_or("Keyboard", |p| &p.0), Act::Go(Page::Controls)).tip("Keys, pad, steering wheel, gears"), gap(), row("Done", "", Act::Settled).tip("These settings stay; Graphics and the others change them again")]); r
            }
            // the first answer sends nothing: pressing Enter without reading is no yes
            Page::Tell => {
                let now = telemetry::level(); let mut r = vec![info("May ReDSF tell its author how it runs?", "")]; for (t, lines) in [("Crash reports", &["The log of a start that crashed: settings, graphics", "card, pads, mods, what was done in the menu.", "Folders and your name are taken out first."][..]), ("Numbers, when you leave", &["Version, system, graphics card, style and quality,", "window size, minutes, pictures in a second."]), ("Where it goes", &["Through our server at Cloudflare to a closed", "channel on Discord. No number that stands for you;", "your internet address is not kept."])] { r.push(head(t)); r.extend(lines.iter().map(|l| info(l, ""))); }
                r.push(head("Your choice")); r.extend([(Level::Nothing, "Send nothing"), (Level::Crashes, "Send crash reports"), (Level::All, "Send crash reports and numbers")].map(|(l, t)| row(t, if l == now { "Now" } else { "" }, Act::Tell(l)).tip("Can be changed at any time under About"))); r
            }
        }
    }

    fn step(&mut self, by: i32, rows: &[Row]) { let n = rows.len() as i32; if rows.iter().all(Row::still) { return; } loop { self.at = (self.at as i32 + by).rem_euclid(n) as usize; if !rows[self.at].still() { break; } } }
    /// Up or down: in a grid to the closest tile of the next line. Where there is only something to read, the list moves
    fn line(&mut self, by: i32, rows: &[Row]) {
        let all = places(rows); if rows.iter().all(Row::still) { self.top = Some(roll(&all, self.top(&all), by as f64 * STEP)); return; } let Some(&[x, y, w, _]) = all.get(self.at) else { return }; let mid = x + w / 2.; let ahead = |i: &usize| (all[*i][1] - y) * by as f64;
        let to = (0..rows.len()).filter(|i| !rows[*i].still() && ahead(i) > 1.).min_by(|a, b| (ahead(a) + 0.01 * (all[*a][0] + all[*a][2] / 2. - mid).abs()).total_cmp(&(ahead(b) + 0.01 * (all[*b][0] + all[*b][2] / 2. - mid).abs())));
        match to { Some(i) => self.at = i, None => { self.at = if by > 0 { rows.len() - 1 } else { 0 }; self.step(by, rows); } }
    }
    pub fn key(&mut self, k: u16, rows: &[Row]) -> Act {
        let all = places(rows); let now = self.top(&all); let was = (self.page, self.at); let act = self.press(k, rows); if self.page == was.0 && self.at != was.1 { self.top = Some(scroll(&all, self.at, now)); } act
    }
    fn press(&mut self, k: u16, rows: &[Row]) -> Act {
        if matches!(self.page, Page::Shop | Page::Garage(GaragePage::Cars(_))) && matches!(k, key::LEFT | key::A | key::RIGHT | key::D) {
            self.step(if matches!(k,key::LEFT | key::A) { -1 } else { 1 }, rows); return Act::None;
        }
        if self.old_dev() && matches!(k, key::ESC | key::BACK) { return Act::Close; } // as in the game: one page back is an entry of its own
        if self.titled() && matches!(k, key::ESC | key::BACK) { return Act::None; } // nothing lies before the main menu
        if self.pause_map() && self.chart {
            return match k { key::ESC | key::BACK => self.back(), key::Q => Act::Chart(Press::Filter), key::F | key::ENTER | key::SPACE | key::ENTER2 => Act::Chart(Press::Zoom), key::I => Act::Chart(Press::In), key::K => Act::Chart(Press::Out), key::E => Act::Chart(Press::Streets), _ => Act::None };
        }
        if self.listed() {
            match k {
                key::UP | key::W => { self.browse(-1, rows); return Act::None; } key::DOWN | key::S => { self.browse(1, rows); return Act::None; }
                // a choice that is not seen yet is no answer
                key::ENTER | key::SPACE | key::ENTER2 | key::LEFT | key::A | key::RIGHT | key::D => { let (lines, page, at) = (rows.iter().map(line).collect::<Vec<_>>(), format!("{:?}", self.page), self.at); if let Some(l) = &mut self.list { l.sync(&page, &lines, at); if !l.seen(at) && !rows.iter().all(Row::still) { while !l.seen(at) && l.more(1) { l.scroll(1); } return Act::None; } } } _ => {}
            }
        }
        let tile = rows.get(self.at).is_some_and(|r| r.pic.is_some()); let side = |i: usize| rows.get(self.at).and_then(|r| r.side).map_or(Act::None, |s| s[i]);
        match k {
            key::UP | key::W => { self.line(-1, rows); Act::None } key::DOWN | key::S => { self.line(1, rows); Act::None } key::LEFT | key::A if tile => { self.step(-1, rows); Act::None } key::RIGHT | key::D if tile => { self.step(1, rows); Act::None } key::LEFT | key::A => side(0), key::RIGHT | key::D => side(1),
            key::ENTER | key::SPACE | key::ENTER2 => rows.get(self.at).map_or(Act::None, |r| r.enter), key::ESC | key::BACK => self.back(), _ => Act::None,
        }
    }
    /// How far the list is scrolled now
    fn top(&self, all: &[[f64; 4]]) -> f64 { match self.top { Some(t) => t.min(end(all)), None => scroll(all, self.at, 0.) } }
    /// Which row is under the mouse
    fn under(&self, x: f64, y: f64, rows: &[Row]) -> Option<usize> {
        let all = places(rows); let top = self.top(&all); if x > WIDE + 20. { return None; }
        all.iter().position(|q| { let v = q[1] - top; v > -1. && v + q[3] < TALL + 1. && x >= q[0] && x < q[0] + q[2] && y - FIRST >= v && y - FIRST < v + q[3] }).filter(|i| !rows[*i].still())
    }
    /// The whole window black
    /// The keys beside the game's map
    pub fn chart_keys(&self, g: &Game, size: (i32, i32)) {
        let p = self.pen(&g.media.letters, size); let from = dsf::scenes::atlas::Atlas::aside(size.0, size.1);
        let names: [String; 10] = match g.controls.pad { Some(kind) => { let i = |n: u16| controls::icon(controls::PAD + n, kind); [i(9), i(7), String::new(), String::new(), String::new(), i(0), String::new(), String::new(), i(10), i(1)] } None => ["Q", "Up", "Down", "Left", "Right", "F", "I", "K", "E", "Esc"].map(String::from) };
        for (n, [x, y]) in names.iter().zip(dsf::scenes::atlas::Atlas::keys()) { if !n.is_empty() { p.plate(n, x + from[0], y + from[1], 30., 1.); } } if g.controls.pad.is_none() { p.text("/", 0.911 * 1280. + from[0], 0.801 * 720. + 7. + from[1], 17., 40., white(0.8)); }
    }
    /// The wheel: scrolls a list longer than the screen and leaves the mouse where it is; in a short one it moves the choice
    pub fn wheel(&mut self, by: i32, size: (i32, i32), rows: &[Row]) {
        if self.pause_map() { return; } if self.listed() { let was = self.at; self.browse(by, rows); if (self.at as i32 - was as i32).signum() == -by.signum() { self.at = was; } return; }
        let all = places(rows); if high(&all) <= TALL { let was = self.at; self.line(by, rows); if (self.at as i32 - was as i32).signum() != by.signum() { self.at = was; } return; }
        let top = roll(&all, self.top(&all), by as f64 * 3. * STEP); self.top = Some(top);
        let k = unit(size); if let Some(i) = self.under(self.mouse.0 as f64 / k, self.mouse.1 as f64 / k, rows) { self.at = i; return; }
        let seen = |q: &[f64; 4]| q[1] - top > -1. && q[1] - top + q[3] < TALL + 1.; if !seen(&all[self.at]) { let y = all[self.at][1]; if let Some(i) = (0..rows.len()).filter(|i| !rows[*i].still() && seen(&all[*i])).min_by(|a, b| (all[*a][1] - y).abs().total_cmp(&(all[*b][1] - y).abs())) { self.at = i; } }
    }
    /// The mouse: moves the choice, and with a click does what the row does. On a slider it sets the place that was clicked, left of the middle of another value: one back. The list never moves under the mouse
    pub fn point(&mut self, x: i32, y: i32, size: (i32, i32), click: bool, rows: &[Row]) -> Act {
        if !click && self.mouse == (x, y) { return Act::None; } self.mouse = (x, y); // Windows also tells of a mouse that did not move: the choice of the keys stays
        let k = unit(size); let (x, y) = (x as f64 / k, y as f64 / k);
        if self.pause_map() { if !click { return Act::None; } let by = dsf::scenes::atlas::Atlas::aside(size.0, size.1); return match Press::hit(x - by[0], y - by[1]) { _ if !self.chart => self.back(), Some(Press::Back) => self.back(), Some(d) => Act::Chart(d), None => Act::None }; }
        if let Some(store) = self.active_store() {
            if let Some(i) = store.hit(x - (size.0 as f64 / k-1280.)*0.5,y - (size.1 as f64 / k-720.)*0.5).filter(|&i|rows.get(i).is_some_and(|r|!r.still())) {
                self.at = i;
                if click { return rows[i].enter; }
            }
            return Act::None;
        }
        if self.old_dev() { let Some(i) = self.dev_hit(x, y, size, rows.len()) else { return Act::None }; if click { self.at = i; return rows[i].enter; } if rows.len() <= 18 { self.at = i; } return Act::None; }
        if self.titled() { let Some(i) = self.title.as_ref().and_then(|t| t.hit(x, y)).filter(|&i| rows.get(i).is_some_and(|r| !r.still())) else { return Act::None }; self.at = i; return if click { rows[i].enter } else { Act::None }; }
        if self.original_page() {
            if let Some(i) = self.pause.as_ref().and_then(|p| p.hit(x, y)).filter(|&i| rows.get(i).is_some_and(|r| !r.still())) {
                self.at = i;
                if click { return rows[i].enter; }
            }
            return Act::None;
        }
        if self.listed() {
            let Some(hit) = self.list.as_ref().and_then(|l| l.hit(x, y)) else { return Act::None };
            let i = match hit { Hit::Back => return if click { self.back() } else { Act::None }, Hit::Up | Hit::Down => { if click { self.browse(if hit == Hit::Up { -1 } else { 1 }, rows); } return Act::None; } Hit::Row(i) | Hit::Less(i) | Hit::More(i) => i };
            let Some(r) = rows.get(i).filter(|r| !r.still()) else { return Act::None }; self.at = i; let page = format!("{:?}", self.page); if let Some(l) = &mut self.list { l.pointed(&page, i); }
            return match (hit, r.side) { _ if !click => Act::None, (Hit::Less(_), Some(s)) => s[0], (Hit::More(_), Some(s)) => s[1], _ => r.enter };
        }
        if click && x <= WIDE + 20. && y < FIRST - 14. { return if self.before.is_empty() { Act::None } else { self.back() }; }
        let Some(at) = self.under(x, y, rows) else { return Act::None }; let all = places(rows); let top = self.top(&all); self.top = Some(top); self.at = at; if !click { return Act::None; }
        let r = &rows[at]; let Some(s) = r.side.filter(|_| x > VALUE) else { return r.enter }; let (from, wide) = BAR;
        if r.all.len() > 1 && x > from && x < from + wide { return r.all[((x - from) / wide * (r.all.len() - 1) as f64).round() as usize]; } s[(x > (VALUE + END) / 2.) as usize]
    }

    pub fn draw(&self, g: &Game, letters: &Font, size: (i32, i32)) {
        if let Some(store) = self.active_store() { store.draw(size.0,size.1,g.hud.garage_texture()); return; }
        if let (true, Some(t)) = (self.titled(), &self.title) { t.draw(size.0, size.1); return; }
        if self.original_page() {
            if let Some(p) = &self.pause { p.draw(size.0, size.1); return; }
        }
        if self.old_dev() { self.draw_dev(g, &self.pen(letters, size)); return; }
        if self.listed() { if let Some(l) = &self.list { l.draw(size.0, size.1); return; } }
        let p = Pen { glass: None, k: unit(size), screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f: letters, foot: None }; let rows = spoken(self.rows(g)); let all = places(&rows); let top = self.top(&all);
        const INK: [f32; 4] = [0.05, 0.05, 0.06, 1.]; let from = self.before.last().map(|b| b.0); let t = p.tilted(LEFT); let brand = self.brand.as_ref().and_then(|b| b.as_ref());
        // a pane from the edge of the screen, leaning like everything in the game; its two lines close it. Without glass: dark on the left, the city comes through towards the edge
        let p = Pen { glass: self.glass.as_ref().and_then(|g| g.as_ref()), ..p }; let t = Pen { glass: p.glass, ..t };
        if p.glass.is_some() { let h = p.high() - 13.; p.pane([-70., 8., WIDE + 96., h], h / 12., 26., [0.02, 0.024, 0.036, 0.56], 1., GOLD); } else { for i in 0..24 { let a = i as f64 / 24.; let w = (WIDE + 84.) / 24.; p.side(-60. + a * (WIDE + 84.), w, [0.012, 0.014, 0.022, (0.95 - 0.22 * a * a) as f32]); } p.side(WIDE + 27., 5., GOLD); p.side(WIDE + 36., 2., [GOLD[0], GOLD[1], GOLD[2], 0.75]); }
        if self.page == Page::Start { match brand { Some(b) => { t.brand(b, LEFT - 6., 172., 400., true); } None => name(&p, self.logos[0].as_ref()) } }
        else {
            if let Some(b) = from { t.arrow(LEFT, 34.5, -1., GOLD); t.text(&say(&b.title(g)).to_uppercase(), LEFT + 14., 40., 11., 300., GOLD); }
            match (brand, &self.logos[1]) { (Some(b), _) if self.page == Page::Main => { t.brand(b, LEFT - 6., 98., 230., true); } (None, Some(l)) if self.page == Page::Main => { p.logo(l, 84.); p.slab(LEFT, 100., 90., 4., 2., GOLD); } _ => { let title = say(&self.page.title(g)).to_uppercase(); t.text(&title, LEFT, 86., 30., WIDE - LEFT - 20., white(1.)); t.lines(LEFT + p.wide(&title, 30.).clamp(90., WIDE - LEFT - 20.) + 6., 98.); } }
        }
        // the page comes in from the left
        let come = (1. - (1. - (self.fresh.1 / 0.18).min(1.)).powi(3)) as f32; let off = -26. * (1. - come as f64); let dim = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * come];
        if let Some((_, q)) = rows.get(self.at).zip(all.get(self.at)).filter(|(r, _)| !r.still() && r.pic.is_none()) { let y = FIRST + q[1] - top; self.goal.set(Some((self.page, top, y))); let y = self.bar.get().filter(|b| (b.0, b.1) == (self.page, top)).map_or(y, |b| b.2); if p.glass.is_some() { p.pane([LEFT - 14., y, END - LEFT + 26., STEP], 7., 9., [GOLD[0], GOLD[1], GOLD[2], 0.88], 1., GOLD); } else { p.slab(-60., y + 1., END + 64., STEP - 2., 7., GOLD); p.slab(END + 9., y + 1., 3., STEP - 2., 7., GOLD); } } else { self.goal.set(None); }
        for (i, (r, q)) in rows.iter().zip(&all).enumerate() {
            let y = FIRST + q[1] - top; if y < FIRST - 1. || y + q[3] > FIRST + TALL + 1. { continue; }
            if let Some(pic) = r.pic {
                let (x, w, h) = (q[0], q[2], q[3]); if i == self.at { p.pane([x, y, w, h], 4., 9., [GOLD[0], GOLD[1], GOLD[2], 0.95], 1., GOLD); p.pane([x + 2., y + 2., w - 4., h - 4.], 4., 7., [0.20, 0.17, 0.12, 0.9], 1., [0.20, 0.17, 0.12, 1.]); } else { p.pane([x, y, w, h], 4., 9., white(0.10), 1., white(0.10)); } if !r.value.is_empty() { p.slab(x, y + h - 3., w, 3., 0., GOLD); }
                let room = [w - 16., h - 27.]; let fit = |tex: &Image, a: f64, b: f64, part: [f64; 4]| { let s = (room[0] / a).min(room[1] / b); p.put(tex.tex, [x + (w - a * s) / 2., y + 6. + (room[1] - b * s) / 2.], [a * s, 0., 0., b * s], part, white(1.)); };
                match pic { Pic::Badge(Some(b)) => { let [u, v, a, c] = b.from; let (sw, sh) = (g.media.plates.w as f64, g.media.plates.h as f64); fit(&self.badges, a, c, [u / sw, v / sh, a / sw, c / sh]); } Pic::Car(c) => if let Some(s) = &self.icons { fit(s, icons::W as f64, icons::H as f64, icons::part(c, g.cars.len())); }, _ => {} }
                let t = 10.; let wide = p.wide(&r.text, t).min(w - 12.); p.text(&r.text, x + (w - wide) / 2., y + h - 9., t, w - 12., white(if i == self.at { 1. } else { 0.8 })); continue;
            }
            let base = y + 20.; if r.head { if !r.text.is_empty() { p.text(&r.text.to_uppercase(), LEFT + off, y + q[3] - 9., 11., END - LEFT, dim(GOLD)); p.slab(LEFT, y + q[3] - 3., END - LEFT, 1., 0., dim(white(0.16))); } continue; }
            let here = i == self.at && !r.info; let ink = |a: f32| dim(if here { INK } else { white(if r.dim { a * 0.45 } else { a }) }); let label = if r.info && r.value.is_empty() { r.text.clone() } else { r.text.to_uppercase() };
            if r.value.is_empty() { p.text(&label, LEFT + off, base, 15., VEND - LEFT, ink(0.95)); if matches!(r.enter, Act::Go(_)) { p.arrow(END - 10., y + STEP / 2., 1., ink(0.4)); } continue; }
            // every value ends in the same column; a row that left and right change keeps its name out of the place of the value
            let sides = r.side.is_some() && r.on.is_none(); let to = if r.on.is_some() { VEND - 38. } else { VEND }; let (name, wide) = (p.wide(&label, 15.), p.wide(&r.value, 15.)); let all = to - LEFT - 24.; let name = if sides { VALUE - LEFT - 10. } else { name.min((all - wide).max(all * 0.55)) }; let room = if sides { to - VALUE - 16. } else { all - name }; let wide = wide.min(room);
            p.text(&label, LEFT + off, base, 15., name + 0.01, ink(0.95)); let c = if sides && !here && !r.dim { dim([1., 0.8, 0.36, 0.95]) } else { ink(if r.on == Some(false) { 0.45 } else { 0.75 }) }; p.text(&r.value, to - wide + off, base, 15., room, c);
            if let Some(on) = r.on { p.slab(VEND - 30., y + 9., 30., 10., 4., if on { if here { INK } else { GOLD } } else if here { [0., 0., 0., 0.25] } else { white(0.16) }); p.slab(if on { VEND - 14. } else { VEND - 29. }, y + 10., 13., 8., 3., if on != here { INK } else if on { GOLD } else { white(0.55) }); }
            if sides { p.arrow(VALUE, y + STEP / 2., -1., ink(0.4)); } if sides || matches!(r.enter, Act::Go(_)) { p.arrow(END - 10., y + STEP / 2., 1., ink(0.4)); }
            if let Some(f) = r.fill { let (x, w) = BAR; p.slab(x, y + STEP - 5., w, 2., 0., if here { [0., 0., 0., 0.25] } else { white(0.14) }); p.slab(x, y + STEP - 5., w * f, 2., 0., if here { INK } else { GOLD }); }
        }
        let n = high(&all); if n > TALL { p.slab(LEFT - 24., FIRST, 3., TALL, 0., white(0.1)); p.slab(LEFT - 24., FIRST + TALL * top / n, 3., TALL * TALL / n, 0., GOLD); }
        if self.cars() {
            let c = &g.car; let (x, room) = (WIDE + 50., size.0 as f64 / p.k - WIDE - 90.); let name = g.name(); let line = format!("{:.0} kg    {} gears    {:.0} km/h", c.mass, c.gears.len(), c.p(160) * 1.609); let line = say(&if self.icons.is_none() { line + "    Taking pictures of the cars..." } else { line });
            let p = p.tilted(x); p.slab(x - 14., 618., p.wide(&name, 24.).min(room).max(p.wide(&line, 13.)) + 34., 74., 8., [0.02, 0.022, 0.03, 0.72]); p.slab(x - 14., 618., 4., 74., 8., GOLD); p.text(&name, x + 6., 654., 24., room, white(1.)); p.text(&line, x + 2., 679., 13., room, white(0.7));
        }
        // what the row is for; the keys as they look on the keyboard or the pad
        if let Some(r) = rows.get(self.at).filter(|r| !r.still()) { p.text(&r.tip, LEFT, 661., 13., END - LEFT - 24., white(0.8)); } let [yes, no] = g.controls.pad.map_or(["Enter".into(), "Esc".into()], |k| [controls::PAD, controls::PAD + 1].map(|b| controls::icon(b, k)));
        let does = |key: &str, what: &str| (key.to_string(), say(&format!("{key}: {what}")).split_once(':').map_or(String::new(), |t| t.1.trim().to_string())); let other = say("Left, right: change").split_once(':').map_or(String::new(), |t| t.1.trim().to_string());
        let mut foot: Vec<(Vec<String>, String)> = vec![]; if rows.iter().all(Row::still) { foot.push((vec!["Up".into(), "Down".into()], say("Up, down: move the list").split_once(':').map_or(String::new(), |t| t.1.trim().to_string()))); } else { let (k, t) = does(&yes, "choose"); foot.push((vec![k], t)); if rows.get(self.at).is_some_and(|r| r.side.is_some()) { foot.push((vec!["Left".into(), "Right".into()], other)); } } if self.page != Page::Start { let (k, t) = does(&no, if self.page == Page::Main { "back to the car" } else { "back" }); foot.push((vec![k], t)); }
        let mut x = LEFT; for (all, what) in &foot { for k in all { let w = if k.chars().count() > 1 && !matches!(k.as_str(), "Up" | "Down" | "Left" | "Right") { let k = say(k); let w = p.wide(&k, 11.) + 14.; p.slab(x, 672., w, 21., 0., white(0.9)); p.text(&k, x + 7., 688., 11., 90., INK); w } else { p.plate(k, x + 10.5, 682.5, 21., 0.95); 21. }; x += w + 4.; } p.text(what, x + 3., 688., 12., 150., white(0.8)); x += p.wide(what, 12.).min(150.) + 18.; }
        p.text(&if self.page == Page::Start { format!("ReDSF {}    {}", env!("CARGO_PKG_VERSION"), say("A fan project: the game's files are your own")) } else { say(&g.fps) }, LEFT, 711., 10., 380., white(0.5));
    }
    /// One line at the bottom of the screen
    /// The song that plays now, over HINT: the keys with what they do, who sings, the title. keys: before, stop, next. seen: 1 to 0, fading
    pub fn tune(&self, letters: &Font, size: (i32, i32), s: &dsf::sound::Song, on: bool, keys: [String; 3], seen: f64) {
        let p = self.pen(letters, size); let a = seen as f32; let ink = [1., 1., 1., a]; let y = 562.;
        for (i, n) in keys.iter().enumerate() { p.plate(n, 98. + i as f64 * 23.5, 547., 20., a); }
        let tip = |x: f64, w: f64| for i in 0..10 { let h = 1. - (2. * (i as f64 + 0.5) / 10. - 1.).abs(); let l = w.abs() * h; p.slab(if w < 0. { x - l } else { x }, y - 5. + i as f64, l, 1.05, 0., ink); };
        tip(98., -8.); tip(106., -8.); if on { p.slab(114., y - 5., 2.6, 10., 0., ink); p.slab(118.4, y - 5., 2.6, 10., 0., ink); } tip(123., 8.); tip(137., 8.); tip(145., 8.);
        p.text(&s.artist, 168., 551., 13., 320., [GOLD[0], GOLD[1], GOLD[2], a]); p.text(&s.title, 168., 569., 12., 320., ink);
    }
    /// For --remote: what stands on the page, and what a row does (0: Enter, -1 left, 1 right)
    pub fn told_rows(&self, g: &Game) -> String { self.rows(g).iter().map(|r| if r.value.is_empty() { r.text.clone() } else { format!("{}: {}", r.text, r.value) }).collect::<Vec<_>>().join(" | ") }
    pub fn does(&self, g: &Game, text: &str, way: i32) -> Option<Act> { let r = self.rows(g); let r = r.iter().find(|r| !r.still() && r.text == text)?; match way { 0 => Some(r.enter), w => r.side.map(|s| s[(w > 0) as usize]) } }
    /// The line of time of the film editor: shots, changes of the picture, good moments, the head; above it what the keys do
    pub fn time(&self, g: &Game, letters: &Font, size: (i32, i32)) {
        let Some(e) = &g.studio else { return }; let p = Pen { glass: None, k: unit(size), screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f: letters, foot: None }; let f = &e.film; let all = size.0 as f64 / p.k; let left = if self.open { WIDE + 60. } else { LEFT }; let (w, y) = (all - left - LEFT, 652.); let long = f.long().max(0.1); let at = |s: f64| left + w * s / long; let dark = |a: f32| [0.02, 0.022, 0.03, a];
        // what will be left of the picture in the chosen format, and the line between the two styles
        let (a, b) = (size.0 as f64 / size.1 as f64, f.size.0 as f64 / f.size.1 as f64); let tall = size.1 as f64 / p.k; if b < a * 0.99 { let q = tall * b; let side = (all - q) / 2.; p.slab(0., 0., side, tall, 0., dark(0.45)); p.slab(all - side, 0., side, tall, 0., dark(0.45)); } else if b > a * 1.01 { let q = all / b; let side = (tall - q) / 2.; p.slab(0., 0., all, side, 0., dark(0.45)); p.slab(0., tall - side, all, side, 0., dark(0.45)); }
        p.slab(left - 14., y - 38., w + 28., 92., 0., dark(0.72)); let mut s = 0.;
        for (i, q) in f.shots.iter().enumerate() { let l = q.long(); let (x, wide) = (at(s), w * l / long - 2.); let here = i == e.sel; p.slab(x, y, wide, 24., 0., if here { GOLD } else { white(if q.speed == [1.] { 0.20 } else { 0.32 }) }); p.text(&say(film::CAMS.iter().find(|c| c.0 == q.name).map_or("", |c| c.1)), x + 6., y + 16., 9., wide - 12., if here { [0.05, 0.05, 0.06, 1.] } else { white(0.85) }); for k in &q.keys { if k.t >= q.from && k.t <= q.to { p.slab(at(s + q.when(k.t)) - 2., y + 19., 4., 5., 0., white(1.)); } } s += l; }
        for (t, _) in e.marks() { p.slab(at(t) - 1.5, y - 7., 3., 5., 0., [1., 0.45, 0.2, 1.]); } for c in &f.changes { p.slab(at(c.at), y + 27., (w * c.long / long).max(3.), 4., 0., [0.45, 0.75, 1., 1.]); } for (t, w, _) in e.deeds() { let mine = w == e.who; p.slab(at(t) - 2., y + 34., 4., 8., 0., [0.45, 0.9, 0.5, if mine { 1. } else { 0.45 }]); } p.slab(at(e.s) - 1., y - 10., 2., 54., 0., white(1.));
        let (_, part) = f.at(e.s); let q = &f.shots[f.at(e.s).0]; p.text(&say(&format!("{:.1} / {:.1} s", e.s, long)), left, y - 18., 12., 200., white(1.)); let more = e.marks().iter().find(|m| (m.0 - e.s).abs() < 0.4).map_or(String::new(), |m| format!("    {}", m.1)) + &e.deeds().iter().find(|m| (m.0 - e.s).abs() < 0.25).map_or(String::new(), |m| format!("    {}", crew::says(&f.cues[m.2].deed).0)); p.text(&say(&format!("drive {:.1} s{more}", q.time(part))), left + 110., y - 18., 10., 260., white(0.65));
        let line = if let Some(b) = e.busy() { format!("Recording: {b}") } else if let Some(n) = e.note() { n.into() } else if g.fly.is_some() { "W A S D, E, Q and mouse: move    K: point of the camera here    < >: one picture    V: camera of the film".into() } else { "Space: play    Left, right: time    Up, down: shot    1-9: camera    X: cut    V: own camera    L, K, F2-F9: picture from here on    Enter: record".into() }; let room = w - 330.; p.text(&say(&line), left + 330., y - 18., 10., room, white(0.85));
        if f.against.is_some() { if let Ok(k) = f.keys() { let (w, h) = (all, tall); let (cx, cy, off) = film::beside(w as usize, h as usize, film::line(&k, e.s)); if cx.abs() > 0.2 { let x = |y: f64| (-off - cy * y) / cx; let (top, low) = (x(0.), x(h)); p.put(p.white, [top, 0.], [2., 0., low - top, h], [0., 0., 1., 1.], GOLD); } else { let y = |x: f64| (-off - cx * x) / cy; p.put(p.white, [0., y(0.)], [w, y(w) - y(0.), 0., 2.], [0., 0., 1., 1.], GOLD); } } }
    }
    /// The name of a style on a film, left: in the upper left corner, otherwise in the lower right one: there a slanted line leaves the most room
    pub fn label(&self, letters: &Font, size: (i32, i32), text: &str, left: bool) {
        let tall = size.1 > size.0; let k = size.0.min(size.1) as f64 / 720.; let p = Pen { glass: None, k, screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f: letters, foot: None }; let (w, h) = (size.0 as f64 / k, size.1 as f64 / k); let big = 25.; let text = &say(text); let wide = p.wide(text, big);
        let (x, y) = if left { (44., if tall { 150. } else { 40. }) } else { (w - wide - 44., if tall { h - 330. } else { h - 92. }) }; p.slab(x - 16., y, wide + 32., 50., 10., [0.02, 0.022, 0.03, 0.62]); p.slab(if left { x - 18. } else { x + wide + 13. }, y, 5., 50., 10., GOLD); p.text(text, x, y + 38., big, 1e4, white(1.));
    }
    fn pen<'a>(&self, f: &'a Font, size: (i32, i32)) -> Pen<'a> { Pen { glass: None, k: unit(size), screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f, foot: None } }
    /// A hint in the place of HINT and the bar: the title in yellow on a dark band, under it black letters on a light one. seen: 1 to 0, fading
    pub fn card(&self, letters: &Font, size: (i32, i32), title: &str, text: &str, seen: f64) {
        let p = self.pen(letters, size); let a = seen as f32; let mut lines: Vec<String> = vec![String::new()]; for w in say(text).to_uppercase().split_whitespace() { let l = lines.last_mut().unwrap(); let next = if l.is_empty() { w.to_string() } else { format!("{l} {w}") }; if p.wide(&next, 17.) > 430. && !l.is_empty() { lines.push(w.into()); } else { *l = next; } }
        let tall = lines.len() as f64 * 27. + 12.; let y = 665. - tall; p.band(0., y - 38., 640., 38., [0., 0., 0., 0.42 * a]); p.band(0., y, 640., tall, [0.93, 0.93, 0.93, 0.74 * a]);
        p.text(&say(title).to_uppercase(), 128., y - 10., 18., 430., [GOLD[0], GOLD[1], GOLD[2], a]); for (i, l) in lines.iter().enumerate() { p.text(l, 128., y + 26. + i as f64 * 27., 17., 440., [0.04, 0.04, 0.04, a]); }
    }
    /// A key or a button on the instruments. at: its middle, its size, how clear, as `Hud::keys` says
    pub fn button(&self, letters: &Font, size: (i32, i32), name: &str, at: [f64; 4]) { self.pen(letters, size).plate(name, at[0], at[1], at[2], at[3] as f32); }
    /// A sign of a mission with the distance over it: three figures and an M, in the sign's colour (measured on the user's picture
    /// of the original). page: pixels of a unit of the page at 1280 x 720. icon: the picture and half of its size
    pub fn afar(&self, letters: &Font, size: (i32, i32), page: f64, (tex, half): (u32, f64), at: [f64; 2], metres: f64, c: [f64; 4]) {
        let p = self.pen(letters, size); let k = page / p.k; let (c, at, half) = (c.map(|v| v as f32), at.map(|v| v * k), half * k);
        p.put(tex, [at[0] - half, at[1] - half], [2. * half, 0., 0., 2. * half], [0., 0., 1., 1.], c);
        let (t, tall) = (format!("{:03}M", metres.round().min(9999.)), 22. * k);
        p.text(&t, at[0] - p.wide(&t, tall) / 2., at[1] - half - 8. * k, tall, 1e4, c);
    }
    /// What the player has, in the upper right corner: a short while after it changed, as in the game
    pub fn purse(&self, letters: &Font, size: (i32, i32), n: u32, seen: f64) {
        let p = self.pen(letters, size); let a = seen as f32; let w = size.0 as f64 / p.k; p.band(w, 70., -310., 28., [0., 0., 0., 0.32 * a]); let t = dsf::progress::commas(n); p.text(&t, w - 147. - p.wide(&t, 18.), 93., 18., 1e4, white(0.92 * a));
        let d = |r: f64, c: [f32; 4]| p.put(p.white, [w - 126., 84. - r], [r, r, -r, r], [0., 0., 1., 1.], c); d(19., [0.07, 0.62, 0.93, a]); d(14.5, [0.06, 0.07, 0.09, a]); p.text("WP", w - 126. - p.wide("WP", 9.) / 2., 88.5, 9., 40., white(a));
    }
    /// What the player is just earning money with (stunts.rs), under what he has: the newest four, as in the game: its word in white, what it brings in blue
    pub fn feats(&self, letters: &Font, size: (i32, i32), all: &[dsf::stunts::Line], names: &std::collections::HashMap<u32, String>) {
        let p = self.pen(letters, size); let w = size.0 as f64 / p.k; for (i, l) in all.iter().rev().take(4).rev().enumerate() {
            let a = l.left.map_or(1., |t| (t * 2.).min(1.)) as f32; let y = 104. + 27. * i as f64; let n = format!("+ {}", l.n); let name = names.get(&l.text).map_or("", |s| s); p.band(w, y, -330., 24., [0., 0., 0., 0.32 * a]);
            let x = w - 147. - p.wide(&n, 17.); p.text(&n, x, y + 18.5, 17., 1e4, [0.16, 0.62, 0.86, a]); p.text(name, x - 7. - p.wide(name, 17.), y + 18.5, 17., 1e4, white(0.95 * a));
        }
    }
    /// Texts of the scripts of mods
    pub fn notes<'a>(&self, letters: &Font, size: (i32, i32), all: impl Iterator<Item = &'a crate::modding::Note>) { let p = self.pen(letters, size); for n in all { p.text(&n.text, n.at[0] + 1., n.at[1] + 1., n.size, 1e4, [0., 0., 0., 0.6 * n.colour[3]]); p.text(&n.text, n.at[0], n.at[1], n.size, 1e4, n.colour); } }
    pub fn hint(&self, letters: &Font, size: (i32, i32), text: &str) { self.hint_over(letters, size, text, 0.); }
    /// up: how far above the place of a hint, so that two fit
    pub fn hint_over(&self, letters: &Font, size: (i32, i32), text: &str, up: f64) { let (text, p) = (&say(text), self.pen(letters, size)); let (w, mid) = (p.wide(text, 12.), size.0 as f64 / p.k / 2.); p.slab(mid - w / 2. - 16., 684. - up, w + 32., 24., 4., [0.02, 0.022, 0.03, 0.7]); p.slab(mid - w / 2. - 19., 684. - up, 3., 24., 4., GOLD); p.text(text, mid - w / 2., 701. - up, 12., 1e4, [1., 1., 1., 0.85]); }
    /// Shift: the keys for the height beside the map, the car that is meant with what it can do, the key back to the own one where that one is (above.rs)
    pub fn above(&self, m: &Media, size: (i32, i32), s: &crate::above::Sheet, card: bool) {
        let p = self.pen(&m.letters, size); let (w, h) = (size.0 as f64 / p.k, size.1 as f64 / p.k); let a = s.much as f32; let blue = [0.07, 0.64, 0.95, a];
        if let Some(spot) = &s.own { // over the car, or at the edge where it lies
            let (x, y) = ((spot.at[0] - 0.5) * w, (spot.at[1] - 0.5) * h); let much = if spot.ahead { (x.abs() / (w / 2. - 50.)).max(y.abs() / (h / 2. - 74.)) } else { f64::MAX }; let (x, y, dx, dy) = if much <= 1. { (w / 2. + x, h / 2. + y - 8., 0., 1.) } else { let l = x.hypot(y).max(1e-6); let (dx, dy) = (x / l, y / l); let k = ((w / 2. - 50.) / dx.abs().max(1e-6)).min((h / 2. - 74.) / dy.abs().max(1e-6)); (w / 2. + dx * k, h / 2. + dy * k, dx, dy) };
            for q in [-1., 1.] { let (ex, ey) = (-dx * 0.75 + dy * 0.66 * q, -dy * 0.75 - dx * 0.66 * q); p.put(p.white, [x, y], [ex * 11., ey * 11., -dx * 2.6, -dy * 2.6], [0., 0., 1., 1.], blue); } p.plate(&s.home, x - dx * 28., y - dy * 28., 28., a);
        }
        let keys: Vec<&String> = s.keys.iter().flatten().collect(); let x = w / 2. + if keys.len() > 1 { 110. } else { 134.5 }; for (i, n) in keys.iter().enumerate() { p.plate(n, x + 49. * i as f64, 53.5, 42., a); } let t = &say(["", "ZOOM OUT", "ZOOM IN/OUT", "ZOOM IN"][match &s.keys { [Some(_), Some(_)] => 2, [Some(_), None] => 1, [None, Some(_)] => 3, _ => 0 }]); let more = if keys.len() > 1 { 22.5 } else { 0. }; p.band(w / 2. + 157.5 + more, 40., p.wide(t, 18.7) + 33. - more, 27., [0., 0., 0., 0.7 * a]); p.text(t, w / 2. + 180., 61., 18.7, 1e4, white(a));
        let Some(l) = s.pick.filter(|_| card).and_then(|id| m.labels.get(&id)) else { return }; for (y, tall) in [(343., 66.), (411., 27.), (440., 27.), (469., 27.)] { p.band(w, y, -390., tall, [0., 0., 0., 0.42 * a]); } for y in [409.5, 438.5, 467.5] { p.band(w, y, -390., 1.5, white(0.35 * a)); }
        let sheet = &m.plates; for (g, low) in [(l.badge, 363.), (l.plate, 404.)] { if let Some(g) = g { let [x, y, i, j] = g.from; p.put(self.badges.tex, [w - 230. + (g.at[0] - 50.) * 0.85, low - j * 0.85], [i * 0.85, 0., 0., j * 0.85], [x / sheet.w as f64, y / sheet.h as f64, i / sheet.w as f64, j / sheet.h as f64], white(a)); } }
        for (i, (t, much)) in ["SPEED:", "STRENGTH:", "DRIFT:"].into_iter().zip(l.rates).enumerate() { let t = &say(t); let y = 411. + i as f64 * 29.; p.text(t, w - 246. - p.wide(t, 17.), y + 22., 17., 1e4, white(0.92 * a)); for j in 0..15 { p.slab(w - 236. + j as f64 * 7.2, y + 2.5, 5.4, 22., 0., if (j as f64) < (much * 15.).round() { [GOLD[0], GOLD[1], GOLD[2], a] } else { [0.36, 0.25, 0.02, 0.75 * a] }); } }
    }
}
const GOLD: [f32; 4] = [0.98, 0.66, 0.07, 1.]; fn white(a: f32) -> [f32; 4] { [1., 1., 1., a] }
/// How high the name is: on the first screen and while it loads, at the top of the menu
const NAME: [f64; 2] = [76., 34.];
fn name(p: &Pen, logo: Option<&Logo>) { if let Some(l) = logo { p.logo(l, 176.); } p.slab(LEFT, 196., 210., 5., 2., GOLD); p.text(&say("Driver: San Francisco, in a new engine"), LEFT, 226., 13., 400., white(0.7)); }
/// What the window shows while the city is read. A thread of its own draws it, so it moves evenly whatever the program does meanwhile; it has the window until the program shows its first own picture (`gpu::curtain`). On a Mac and a phone, and for a picture, whoever loads draws it in between
pub struct Splash<'a> { win: Option<&'a Window>, said: Arc<Mutex<Said>>, pads: std::cell::RefCell<Option<&'a mut Pads>>, /* without the thread */ face: Option<std::cell::RefCell<Face>>, last: std::cell::Cell<std::time::Instant> }
/// What the loading tells the thread. way: how much is done, where the part that cannot be counted ends, how long that takes; since: when it began
#[derive(Clone)] struct Said { text: &'static str, way: (f64, f64, f64), since: std::time::Instant, size: (i32, i32), over: bool, /* the questions of the first start; the thread looks at the mouse itself, so that it is never late */ setup: Option<Setup>, polled: bool }
impl Said {
    /// Where the bar should be now
    fn much(&self) -> f64 { if self.over { return 1.; } let (at, to, long) = self.way; at + (to - at) * (self.since.elapsed().as_secs_f64() / long.max(0.05)).min(1.) }
}
/// The bar on its way there: quick, but without jumps, and never back
fn nearer(now: f64, to: f64, dt: f64, quick: f64) -> f64 { if to <= now { now } else { let x = now + (to - now) * (1. - (-dt * quick).exp()); if to - x < 5e-4 { to } else { x } } }
impl<'a> Splash<'a> {
    /// asks: the questions of the first start, None: it is not one
    pub fn new(game: &std::path::Path, win: Option<&'a Window>, pads: Option<&'a mut Pads>, size: (i32, i32), original: bool, asks: Option<Setup>) -> Result<Splash<'a>, String> {
        let now = std::time::Instant::now(); let size = win.map_or(size, |w| w.size()); let face = Face::new(game, size, original, asks.is_some())?; let said = Arc::new(Mutex::new(Said { text: "Reading the cars, the sky and the map", way: (0., 0., 1.), since: now, size, over: false, setup: asks, polled: false })); let pads = pads.into();
        #[cfg(not(any(metal, target_os = "android")))] if win.is_some() {
            gpu().flush()?; let told = said.clone(); let id = win.map_or(0, |w| w.id()); let run = std::thread::spawn(move || { dsf::jobs::ahead(); if let Err(e) = gpu().aside(move || face.run(&told, id)) { dsf::log::note(&format!("the loading screen: {e}")); } });
            // a window that is asked something by the one who draws in it has to answer
            let told = said.clone(); dsf::gpu::curtain(Box::new(move || { told.lock().unwrap_or_else(|e| e.into_inner()).over = true; let _ = run.join(); })); return Ok(Splash { win, said, pads, face: None, last: now.into() });
        }
        Ok(Splash { win, said, pads, face: Some(face.into()), last: now.into() })
    }
    pub fn read(&self) -> Result<Vec<u8>, String> { self.face.as_ref().ok_or("it is in the window")?.borrow().made.1.read() }
    /// The questions of the first start with what was answered
    pub fn setup(&self) -> Option<Setup> { self.said.lock().unwrap_or_else(|e| e.into_inner()).setup.clone() }
    /// way: `ahead::Way::at`. Closing the window ends the program here too. May be called as often as one likes: it looks at the window at most 60 times a second
    pub fn show(&self, text: &'static str, way: (f64, f64, f64)) {
        let mut s = self.said.lock().unwrap_or_else(|e| e.into_inner()); let new = s.text != text; if (way.0, way.1) != (s.way.0, s.way.1) { (s.way, s.since) = (way, std::time::Instant::now()); } s.text = text; drop(s);
        if !new && self.last.get().elapsed().as_secs_f64() < 1. / 60. { return; } self.last.set(std::time::Instant::now()); dsf::log::stage(text);
        if let Some(w) = self.win {
            let size = w.size(); let mut s = self.said.lock().unwrap_or_else(|e| e.into_inner()); s.size = size; drop(s);
            let mut news = w.events(); if let Some(p) = self.pads.borrow_mut().as_mut() { news.extend(p.step(w.front())); } if news.iter().any(|e| matches!(e, Event::Close)) { dsf::system::leave(0); }
            let mut s = self.said.lock().unwrap_or_else(|e| e.into_inner()); let polled = s.polled; if let Some(q) = &mut s.setup { let k = unit(size); for e in news { match e {
                Event::Down(c) | Event::Again(c) => if let Some(c) = if c >= crate::controls::PAD { crate::controls::in_menu(c) } else { Some(c) } { q.key(c); }, Event::Point(x, y) if !polled => q.under = q.hit(x as f64 / k, y as f64 / k), Event::Grab(true, x, y) if !polled => q.click(x as f64 / k, y as f64 / k), _ => {}
            } } }
        }
        if let Some(f) = &self.face { gpu().wait(); let mut f = f.borrow_mut(); let s = self.said.lock().unwrap_or_else(|e| e.into_inner()); f.paint(&s); drop(s); if self.win.is_some() { if let Err(e) = gpu().end(Some((&f.made.1, None))) { dsf::log!("{e}"); } } } else if let Err(e) = gpu().end(None) { dsf::log!("{e}"); } // what was loaded goes on its way
    }
}
struct Face { glass: Option<Glass>, /* the game's pictures on it: the name, ring and dot, the car, the word of the first start */ name: Option<Image>, busy: Option<[Image; 2]>, car: Option<Image>, /* the very first start */ first: bool, word: Option<String>, /* the language of that */ tongue: usize, since: std::time::Instant, /* the game's own loading screen, with the menu in its look */ page: Option<Loading>, letters: Font, sheet: Image, white: Image, pipe: Pipe, /* the picture and the letters of the name, both as large as the window is now */ made: (Logo, Image), /* when it was drawn, how full the bar was */ last: std::time::Instant, full: f64, /* how many pictures, the longest wait for one */ count: (u32, f64) }
impl Drop for Face { fn drop(&mut self) { let (n, long) = self.count; dsf::log::note(&format!("{}: {n} pictures, the longest wait for one {:.0} ms", if self.first { "the screen of the installation" } else { "the loading screen" }, long * 1e3)); } }
impl Face {
    fn new(game: &std::path::Path, size: (i32, i32), original: bool, first: bool) -> Result<Face, String> {
        // the very first start looks like the installation on a console, in both menus
        let page = if original && !first { Loading::read(game).map_err(|e| dsf::log::note(&e)).ok() } else { None };
        let parts = Parts::read(game, page.is_none()).map_err(|e| dsf::log::note(&e)).ok(); let up = |p: Option<dsf::png::Image>| p.map(dsf::sharp::picture).and_then(|p| Image::picture(p.w, p.h, &premultiplied(&p.px), RGBA8, true).ok()); let (name, ring, dot, car, word) = parts.map_or((None, None, None, None, None), |p| (up(p.name), up(p.ring), up(p.dot), up(p.car), p.word));
        let letters = media::letters(game)?; let s = &letters.sheet; let now = std::time::Instant::now();
        Ok(Face { glass: if first { Glass::new().map_err(|e| dsf::log::note(&e)).ok() } else { None }, name, busy: ring.zip(dot).map(|(a, b)| [a, b]), car, first, word, tongue: lang::now(), since: now, count: (0, 0.), last: now, full: 0., page, made: Self::made(size)?, sheet: Image::picture(s.w, s.h, &premultiplied(&s.px), RGBA8, true)?, white: Image::picture(1, 1, &[255; 4], RGBA8, false)?, pipe: flat()?, letters })
    }
    fn made((w, h): (i32, i32)) -> Result<(Logo, Image), String> { let (w, h) = (w.max(16), h.max(16)); Ok((Logo::new(NAME[0] * unit((w, h)))?, Image::target(w as u32, h as u32, 1, RGBA8)?)) }
    /// Draws until it is told to end, and then until the bar is full
    #[cfg(not(any(metal, target_os = "android")))] fn run(mut self, told: &Mutex<Said>, window: isize) -> Result<(), String> {
        let mut end: Option<std::time::Instant> = None;
        loop {
            let from = std::time::Instant::now(); let s = { let mut s = told.lock().unwrap_or_else(|e| e.into_inner()); let (k, dt) = (unit(s.size), self.last.elapsed().as_secs_f64().min(0.1)); if let Some(q) = &mut s.setup { q.age += dt; if let Some(((x, y), down)) = system::pointer(window) { q.mouse(x as f64 / k, y as f64 / k, down); s.polled = true; } } s.clone() }; if s.over { let e = *end.get_or_insert(from); if self.full >= 1. || e.elapsed().as_millis() > 150 { return Ok(()); } }
            gpu().wait(); self.paint(&s); gpu().end(Some((&self.made.1, None)))?; std::thread::sleep(std::time::Duration::from_micros(3500).saturating_sub(from.elapsed())); // the screen sets the pace; where it does not, no more than it can show
        }
    }
    fn paint(&mut self, said: &Said) {
        let now = std::time::Instant::now(); let dt = (now - self.last).as_secs_f64(); self.last = now; if dt > 0.03 { dsf::log::note(&format!("the loading screen stood for {:.0} ms", dt * 1e3)); } self.count = (self.count.0 + 1, if self.count.0 > 1 { dt.max(self.count.1) } else { 0. }); self.full = if self.count.0 == 1 { said.much() } else { nearer(self.full, said.much(), dt.min(0.1), if said.over { 30. } else { 9. }) };
        // on Linux the window may get its real size only after it is shown (large screen, scaling): a picture of the first size would be stretched into coarse blocks
        let (w, h) = said.size; if w >= 16 && h >= 16 && (self.made.1.w as i32, self.made.1.h as i32) != (w, h) { match Self::made((w, h)) { Ok(m) => self.made = m, Err(e) => dsf::log!("loading screen: {e}") } }
        let text = said.text; let size = (self.made.1.w as i32, self.made.1.h as i32);
        let game = self.page.as_mut().is_some_and(|p| p.ready(&say(text).to_uppercase(), "", size).map_err(|e| dsf::log::note(&e)).is_ok());
        let (logo, out) = (&self.made.0, &self.made.1); gpu().pass(&[(out, true)], None, || {
            if let Some(p) = self.page.as_ref().filter(|_| game) { p.draw(size.0, size.1); return; } gpu().bind(&self.pipe); let p = Pen { glass: None, k: unit(size), screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f: &self.letters, foot: None }; let wide = size.0 as f64 / p.k;
            let high = p.high(); for i in 0..32 { let t = i as f32 / 31.; p.slab(0., high * i as f64 / 32., wide, high / 32. + 1., 0., [0.045 + 0.02 * t, 0.05 + 0.015 * t, 0.062 + 0.05 * t, 1.]); }
            let t = p.tilted(LEFT); let part = self.full;
            match &self.car {
                // a band across the screen that climbs like everything else, the car on its right
                Some(c) => { let (y, h) = (190., 440.); let w = (h * c.w as f64 / c.h as f64).max((wide - LEFT) * 0.72); let show = h * c.w as f64 / (w * c.h as f64); t.slab(-20., y - 3., wide + 40., h + 6., 0., [0.082, 0.092, 0.1, 1.]); t.put(c.tex, [wide + 10. - w, y], [w, 0., 0., h], [0., (1. - show) * 0.5, 1., show], white(1.)); for i in 0..30 { let a = i as f64 / 30.; t.slab(wide + 10. - w + a * 220., y, 220. / 30., h, 0., [0.082, 0.092, 0.1, (1. - a) as f32]); } }
                None => {}
            }
            match &self.name { Some(n) => { t.brand(n, LEFT - 6., 178., 540., true); } None => name(&p, Some(logo)) }
            let (x, y) = (LEFT + 24., 586.); if let Some([r, d]) = &self.busy { p.busy([r, d], x, y, 50., self.since.elapsed().as_secs_f64() * 5.); }
            let word = if !self.first { say("loading").to_uppercase() } else { self.word.clone().filter(|w| lang::now() == self.tongue && (self.tongue == 0 || w != "INSTALLING")).unwrap_or_else(|| say("Installing").to_uppercase()) }; t.text(&word, x + 40., y + 15., 26., 500., GOLD); t.text(&say(text), x + 52. + t.wide(&word, 26.).min(500.), y + 15., 12., 400., white(0.7));
            let long = 560.; for (dy, h) in [(0., 7.), (11., 7.)] { t.slab(LEFT, 626. + dy, long, h, 2., [0.55, 0.57, 0.62, 0.55]); t.slab(LEFT, 626. + dy, long * part, h, 2., GOLD); }
        });
        if let Some(q) = &said.setup { if let Some(Err(e)) = self.glass.as_mut().map(|g| g.take(&self.made.1)) { dsf::log::note(&e); self.glass = None; } gpu().pass(&[(&self.made.1, false)], None, || { gpu().bind(&self.pipe); let p = Pen { glass: self.glass.as_ref(), k: unit(size), screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f: &self.letters, foot: None }; Self::questions(&p, q); }); }
    }
    /// One page of the questions, where the tilted band is dark. It comes in from the left, and goes when Install was pressed
    fn questions(p: &Pen, q: &Setup) {
        let e = 1. - (1. - (q.age / 0.25).min(1.)).powi(3); let (a, dx) = if q.done { (1. - e, -60. * e) } else { (e, -40. * (1. - e)) }; if a <= 0. { return; } let a = a as f32; let fade = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * a]; let ink = [0.04, 0.04, 0.05, a];
        for i in q.asks() { let t = say(install::ALL[i].what).to_uppercase(); let w = p.wide(&t, 14.).min(install::NAMES - LEFT); p.text(&t, install::NAMES - w + dx, q.row(i) + 20.5, 14., install::NAMES - LEFT, if q.at == i { fade(GOLD) } else { white(0.85 * a) }); if i == install::LANGUAGE { let t = Setup::answer(i, q.given[i]).to_uppercase(); let w = p.wide(&t, 14.); p.pane([304. + dx, q.row(i), 256., install::TALL], 4., 9., white(0.10), a, fade([0.24, 0.26, 0.3, 0.75])); p.text(&t, 432. - w / 2. + dx, q.row(i) + 20.5, 14., 240., white(a)); } }
        for (s, [x, y, w, h]) in q.spots() {
            let x = x + dx; let under = q.under == Some(s); let (on, t) = match s { Spot::Answer(i, j) => (q.given[i] == j, Setup::answer(i, j)), Spot::Turn(_, on) => { p.pane([x, y, w, h], 4., 9., white(if under { 0.32 } else { 0.14 }), a, fade(if under { [0.5, 0.52, 0.58, 0.9] } else { [0.24, 0.26, 0.3, 0.9] })); p.arrow(x + w / 2. - if on { 4. } else { 3. }, y + h / 2., if on { 1. } else { -1. }, white(a)); continue; } Spot::Back => (false, say("Back")), Spot::On => (true, say(q.on())) };
            let chosen = s == Spot::On && !q.asks().contains(&q.at); if chosen { p.pane([x - 2.5, y - 2.5, w + 5., h + 5.], 4.6, 11., white(0.9), a, white(0.9 * a)); } let (tint, plain) = match (on, under) { (true, true) => ([1., 0.78, 0.25, 0.95], [1., 0.78, 0.25, 1.]), (true, false) => ([GOLD[0], GOLD[1], GOLD[2], 0.9], GOLD), (false, true) => (white(0.3), [0.42, 0.44, 0.5, 0.9]), _ => (white(0.10), [0.24, 0.26, 0.3, 0.75]) }; p.pane([x, y, w, h], 4., 9., tint, a, fade(plain));
            let t = t.to_uppercase(); let l = p.wide(&t, 14.).min(w - 12.); p.text(&t, x + (w - l) / 2., y + h / 2. + 5.5, 14., w - 12., if on { ink } else { white(0.9 * a) });
        }
    }
}
/// NVIDIA's licence wants its parts named on the loading screen and in About. The user had it taken off the loading screens (2027-01-01): who wants DLSS puts its file there himself
fn lent() -> Option<String> { let all: Vec<&str> = [(dsf::dlss::BUILT, "NVIDIA DLSS"), (dsf::nrd::there(), "NVIDIA RTX NRD")].iter().filter(|l| l.0).map(|l| l.1).collect(); if all.is_empty() { None } else { Some(format!("Contains {}. Trademarks of NVIDIA Corporation", all.join(" and "))) } }
/// Where each row is, from the top of the list: x, y, width, height. Tiles stand next to each other, four badges or three cars
fn places(rows: &[Row]) -> Vec<[f64; 4]> {
    let (mut y, mut col) = (0., 0usize); let mut out: Vec<[f64; 4]> = vec![]; let all = END + 4. - LEFT;
    for r in rows { let (n, h) = match r.pic { Some(Pic::Badge(_)) => (4, 78.), Some(Pic::Car(_)) => (3, 100.), None if !r.head => (1, STEP), None if r.text.is_empty() => (1, 14.), None => (1, if y == 0. { 26. } else { 36. }) }; let gap = if n > 1 { 6. } else { 0. }; if n == 1 && col > 0 { y = out.last().map_or(y, |q| q[1] + q[3] + gap); col = 0; } let w = (all - gap * (n as f64 - 1.)) / n as f64;
        out.push(if n == 1 { [LEFT - 14., y, END - LEFT + 18., h] } else { [LEFT + col as f64 * (w + gap), y, w, h] }); col += 1; if col >= n { col = 0; y += h + gap; } }
    out
}
fn high(all: &[[f64; 4]]) -> f64 { all.iter().map(|q| q[1] + q[3]).fold(0., f64::max) }
/// Scrolled on by so much, to a whole row at the top
fn roll(all: &[[f64; 4]], now: f64, by: f64) -> f64 { let to = now + by; let ys = all.iter().map(|q| q[1]); if by > 0. { ys.filter(|y| *y >= to - 0.5).fold(f64::MAX, f64::min) } else { ys.filter(|y| *y <= to + 0.5).fold(0., f64::max) }.min(end(all)) }
/// Scrolled to its end, with a whole row at the top
fn end(all: &[[f64; 4]]) -> f64 { let to = (high(all) - TALL).max(0.); all.iter().map(|q| q[1]).filter(|y| *y >= to - 0.5).fold(f64::MAX, f64::min) }
/// How far the list is scrolled when it stood at `now`: only as far as the choice needs, with a line and a half to spare, a whole row at the top
fn scroll(all: &[[f64; 4]], at: usize, now: f64) -> f64 {
    let Some(q) = all.get(at) else { return 0. }; let spare = if q[3] > STEP { 0.5 } else { 1.5 } * STEP; let ys = || all.iter().map(|q| q[1]); let (low, need) = ((q[1] - spare).max(0.), (q[1] + q[3] + spare - TALL).clamp(0., (high(all) - TALL).max(0.)));
    let mut to = now.min(end(all)); if to > low { to = ys().filter(|y| *y <= low + 0.5).fold(0., f64::max); } if to < need { to = ys().filter(|y| *y >= need - 0.5).fold(f64::MAX, f64::min); } to
}
pub fn unit(size: (i32, i32)) -> f64 { (size.0 as f64 / 1280.).min(size.1 as f64 / 720.) }

/// Draws letters and slanted boxes, each with one call: the place comes from its corner and two sides
struct Pen<'a> { glass: Option<&'a Glass>, k: f64, screen: [f32; 2], sheet: u32, white: u32, f: &'a Font, /* what is drawn climbs to the right, as in the game; not where x is this */ foot: Option<f64> }
/// How steep: the lines under the game's name, 6.7 degrees. Only titles and loading screens: in a tilted list a value stood nearly two rows above its name
const CLIMB: f64 = 0.1175;
/// In the picture of the name, in parts of its height and width: where a line along the feet of the letters meets its left edge, and where SAN begins
const FOOT: f64 = 0.98; const SAN: f64 = 0.6;
impl Pen<'_> {
    /// A pane of glass; where there is none, `slab` with the colour `plain`
    fn pane(&self, [x, y, w, h]: [f64; 4], lean: f64, round: f64, tint: [f32; 4], seen: f32, plain: [f32; 4]) { let k = self.k; if !self.glass.is_some_and(|g| g.pane(k, &Pane { at: [(x - lean / 2.) * k, y * k], size: [w * k, h * k], lean: lean * k, round: round * k, tint, seen })) { self.slab(x, y, w, h, lean, plain); } }
    fn tilted(&self, foot: f64) -> Self { Pen { foot: Some(foot), ..*self } }
    fn put(&self, tex: u32, mut at: [f64; 2], mut turn: [f64; 4], part: [f64; 4], c: [f32; 4]) { if let Some(x) = self.foot { at[1] -= CLIMB * (at[0] - x); turn[1] -= CLIMB * turn[0]; turn[3] -= CLIMB * turn[2]; } put(&Push { tex, screen: self.screen, at: at.map(|x| (x * self.k) as f32), turn: turn.map(|x| (x * self.k) as f32), part: part.map(|x| x as f32), tint: [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]], ..Push::default() }); }
    /// A box whose upper edge lies `lean` further right than the lower one
    /// The name, its letters in line with the rows below; base: where they stand
    fn logo(&self, l: &Logo, base: f64) { l.draw((LEFT + 2.) * self.k, base * self.k, self.screen); }
    /// The two yellow lines of the game, from the edge of the screen to x
    fn lines(&self, x: f64, y: f64) { self.rule(x, y, 1.); }
    fn rule(&self, x: f64, y: f64, k: f64) { self.slab(-60., y, x + 60., 5. * k, 1.5 * k, GOLD); self.slab(-60., y + 8. * k, x + 60. - 3. * k, 3.5 * k, k, GOLD); }
    /// The name from the game's picture, its letters climb already: where its picture begins, where the first letter stands, how wide the picture is; with the two lines below, which end where SAN begins
    fn brand(&self, name: &Image, x: f64, base: f64, w: f64, lines: bool) { let h = w * name.h as f64 / name.w as f64; Pen { foot: None, ..*self }.put(name.tex, [x, base - h * FOOT], [w, 0., 0., h], [0., 0., 1., 1.], white(1.)); if lines { self.tilted(x).rule(x + w * SAN, base + w * 0.012, w / 400.); } }
    /// What turns while something is read: the dot and the ring of the game
    fn busy(&self, [ring, dot]: [&Image; 2], x: f64, y: f64, size: f64, turn: f64) { let (s, c) = turn.sin_cos(); let r = size / 2.; let flat = Pen { foot: None, ..*self }; flat.put(ring.tex, [x - r * (c - s), y - r * (s + c)], [size * c, size * s, -size * s, size * c], [0., 0., 1., 1.], white(1.)); let d = size * 0.42; flat.put(dot.tex, [x - d / 2., y - d / 2.], [d, 0., 0., d], [0., 0., 1., 1.], white(1.)); }
    fn slab(&self, x: f64, y: f64, w: f64, h: f64, lean: f64, c: [f32; 4]) { self.put(self.white, [x + lean / 2., y], [w, 0., -lean, h], [0., 0., 1., 1.], c); }
    /// How high the screen is: 720, more where it is less wide than 16:9
    fn high(&self) -> f64 { (self.screen[1] as f64 / self.k).max(720.) }
    /// A leaning stripe from the top of the screen to its bottom, with the same slope on every screen
    fn side(&self, x: f64, w: f64, c: [f32; 4]) { let h = self.high(); let lean = h / 12.; self.slab(x + 30. - lean / 2., 0., w, h, lean, c); }
    /// A box that fades away at its far end; w below 0: to the left
    fn band(&self, x: f64, y: f64, w: f64, h: f64, c: [f32; 4]) { let at = |a: f64, b: f64, k: f32| self.slab(if w < 0. { x + w * b } else { x + w * a }, y, w.abs() * (b - a), h, 0., [c[0], c[1], c[2], c[3] * k]); at(0., 0.6, 1.); for i in 0..40 { let q = i as f64 / 40.; at(0.6 + 0.4 * q, 0.6 + 0.4 * (q + 0.025), 1. - (q + 0.012) as f32); } }
    /// A key of the keyboard or a button of the pad around a point
    fn plate(&self, name: &str, x: f64, y: f64, size: f64, a: f32) {
        if let Some(c) = name.chars().next().filter(|c| media::icon(*c).is_some()) { self.sign(c, x, y, size * 1.2, a); return; }
        let arrow = match name { "Up" => Some((0., -1.)), "Down" => Some((0., 1.)), "Left" => Some((-1., 0.)), "Right" => Some((1., 0.)), _ => None }; let name = &say(name); let tall = size * if name.chars().count() > 1 { 0.3 } else { 0.5 }; let w = if arrow.is_some() { size } else { size.max(self.wide(name, tall) + size * 0.35) }; let ink = [0.33, 0.33, 0.34, a];
        for (o, c) in [(0., 0.46), (size * 0.035, 0.93), (size * 0.11, 0.81)] { self.slab(x - w / 2. + o, y - size / 2. + o, w - 2. * o, size - 2. * o, 0., [c, c, c, a]); }
        if let Some((dx, dy)) = arrow { let s = size * 0.26; self.put(self.white, [x - dx * s - dy * s * 0.18, y - dy * s - dx * s * 0.18], [dx * s * 1.7, dy * s * 1.7, dy * s * 0.36, dx * s * 0.36], [0., 0., 1., 1.], ink); for q in [-1., 1.] { self.put(self.white, [x + dx * s, y + dy * s], [(-dx + dy * q) * s * 0.75, (-dy + dx * q) * s * 0.75, -dx * s * 0.45, -dy * s * 0.45], [0., 0., 1., 1.], ink); } }
        else { self.text(name, x - self.wide(name, tall) / 2., y + tall / 2., tall, 1e4, ink); }
    }
    /// The picture of a pad's button around a point, on a dark shade that keeps the white ones clear on light ground
    fn sign(&self, c: char, x: f64, y: f64, size: f64, a: f32) {
        let Some(q) = self.f.glyphs.get(&(c as u32)) else { return }; let (w, h) = (self.f.sheet.w as f64, self.f.sheet.h as f64); let [i, j, u, v] = q.from; let part = [i / w, j / h, u / w, v / h];
        for (s, c) in [(size * 1.09, [0., 0., 0., 0.6 * a]), (size, white(a))] { self.put(self.sheet, [x - s / 2., y - s / 2.], [s, 0., 0., s], part, c); }
    }
    fn arrow(&self, x: f64, y: f64, s: f64, c: [f32; 4]) { let x = if s < 0. { x } else { x + 7. }; for d in [-1., 1.] { self.put(self.white, [x, y - 0.8], [-s * 6., d * 5., 0., 1.8], [0., 0., 1., 1.], c); } }
    fn wide(&self, t: &str, tall: f64) -> f64 { let Some(m) = self.f.glyphs.get(&('M' as u32)) else { return 0. }; t.chars().map(|c| self.f.glyphs.get(&(c as u32)).map_or(9., |q| q.step)).sum::<f64>() * tall / m.from[3] }
    /// tall: a capital letter; made smaller when it does not fit
    fn text(&self, t: &str, x: f64, base: f64, tall: f64, room: f64, c: [f32; 4]) {
        let Some(m) = self.f.glyphs.get(&('M' as u32)) else { return }; let tall = tall * (room / self.wide(t, tall).max(1.)).min(1.); let k = tall / m.from[3]; let mut at = x; let (w, h) = (self.f.sheet.w as f64, self.f.sheet.h as f64);
        for ch in t.chars() { let Some(q) = self.f.glyphs.get(&(ch as u32)) else { at += 9. * k; continue }; let [a, b, i, j] = q.from; if media::icon(ch).is_some() { self.sign(ch, at + q.step * k / 2., base - tall / 2., tall * 2., c[3]); } else if i > 0. { self.put(self.sheet, [at + q.at[0] * k, base + (q.at[1] - m.at[1] - m.from[3]) * k], [i * k, 0., 0., j * k], [a / w, b / h, i / w, j / h], c); } at += q.step * k; }
    }
}

#[cfg(test)] mod tests {
    use super::*;
    /// Every row can be reached with the keys and is then on the screen, in a plain list and in a grid
    #[test] fn everything_can_be_reached() {
        let tile = |p| Row { pic: Some(p), ..row("a", "", Act::None) }; let list = |n: usize| (0..n).map(|i| if i % 9 == 4 { head("") } else { row("a", "", Act::None) }).collect::<Vec<_>>(); let read = (0..40).map(|i| if i % 9 == 0 { head("a") } else { info("a", "b") }).collect::<Vec<_>>(); let grid = |n: usize, p: Pic| list(3).into_iter().chain((0..n).map(|_| tile(p))).collect::<Vec<_>>();
        for rows in [list(3), list(60), grid(35, Pic::Badge(None)), grid(16, Pic::Car(0)), grid(1, Pic::Car(0))] {
            let all = places(&rows); for (i, r) in rows.iter().enumerate().filter(|r| !r.1.still()) { for now in [0., end(&all) / 2., end(&all)] { let v = all[i][1] - scroll(&all, i, now); assert!(v > -1. && v + all[i][3] < TALL + 1., "{i} of {} from {now}: {v}", rows.len()); } assert!(all[i][0] + all[i][2] <= WIDE + 0.5); let _ = r; }
            for (i, a) in all.iter().enumerate() { for b in &all[..i] { assert!(a[0] >= b[0] + b[2] || b[0] >= a[0] + a[2] || a[1] >= b[1] + b[3] || b[1] >= a[1] + a[3], "rows lie on each other"); } }
        }
        let all = places(&read); let mut top = 0.; for _ in 0..60 { let to = roll(&all, top, STEP); assert!(to > top || to == end(&all), "stuck at {top}"); top = to; } assert!(top + TALL >= high(&all) - 0.5, "the last line stays hidden"); for _ in 0..60 { top = roll(&all, top, -STEP); } assert!(top == 0.);
    }
}
#[cfg(test)] mod splash_tests {
    use super::*;
    /// Uneven reports become an even bar: no jump, never back, and the end is reached
    #[test] fn the_bar_glides() {
        let mut x = 0.; let mut most = 0f64; for i in 0..400 { let to = [0.05, 0.3, 0.31, 0.3, 0.8, 0.8, 1., 1.][i / 50]; let y = nearer(x, to, 1. / 60., 9.); assert!(y >= x && y <= 1.); most = most.max(y - x); x = y; } assert_eq!(x, 1.); assert!(most < 0.08, "{most}");
        let now = std::time::Instant::now(); let s = |over, age: f64| Said { text: "", way: (0.2, 0.4, 2.), since: now - std::time::Duration::from_secs_f64(age), size: (1, 1), over, setup: None, polled: false }; assert!((s(false, 1.).much() - 0.3).abs() < 0.01 && (s(false, 9.).much() - 0.4).abs() < 1e-9 && s(true, 0.).much() == 1.);
    }
}
