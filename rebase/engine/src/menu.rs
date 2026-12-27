//! The menu inside the game: style and quality of the picture, cars, places, the free camera. Drawn like the instruments, over the finished picture, with the game's lettering.
//! Rows are made anew from the state of the game whenever they are needed, so nothing here can disagree with it.
use dsf::{data, gpu::*, hud::{flat, premultiplied, put, Push}, media::{self, Font, Glyph, Media, MOODS}, render::{self, Style}, sky, win::{key, Event, Window}}; use crate::{icons, Game};

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Page { Start, Main, Graphics, More, Cars, Make(usize), Places, View, Keys, About }
/// What a row does. Carried out by Game::act and the main loop
#[derive(Clone, Copy, PartialEq)] pub enum Act { None, Close, Exit, Full, Twin, Go(Page), Look(usize), Set(Style), Reset, Car(usize), Paint(i32), Body(i32), Place(usize), Flip, Start, Record, Folder, Discord, Fly, Camera, Mph, Effects, Fog, Map, Bare }
/// A row with a picture is a tile: the badge of a make, or a car by its number in the list
#[derive(Clone, Copy)] enum Pic { Badge(Option<Glyph>), Car(usize) }
/// side: what left and right do; fill: how far a slider is; head: only a title
pub struct Row { text: String, value: String, fill: Option<f64>, enter: Act, side: Option<[Act; 2]>, head: bool, pic: Option<Pic> }
fn row(text: &str, value: &str, enter: Act) -> Row { Row { text: text.into(), value: value.into(), fill: None, enter, side: None, head: false, pic: None } }
fn head(text: &str) -> Row { Row { head: true, ..row(text, "", Act::None) } }
fn switch(text: &str, on: bool, act: Act) -> Row { Row { side: Some([act; 2]), ..row(text, if on { "On" } else { "Off" }, act) } }
/// One of n things, i now. Enter takes the next one, and after the last the first
fn choice(text: &str, value: &str, i: usize, n: usize, act: impl Fn(usize) -> Act) -> Row { let n = n.max(1); Row { side: Some([act((i + n - 1) % n), act((i + 1) % n)]), ..row(text, value, act((i + 1) % n)) } }
/// The same with an end on both sides
fn slider(text: &str, value: &str, i: usize, n: usize, act: impl Fn(usize) -> Act) -> Row { Row { fill: Some(i as f64 / (n - 1) as f64), side: Some([act(i.saturating_sub(1)), act((i + 1).min(n - 1))]), ..row(text, value, act((i + 1).min(n - 1))) } }

/// Makes of the cars, each with the numbers of its cars
fn makes(g: &Game) -> Vec<(&str, Vec<usize>)> { let mut m: Vec<(&str, Vec<usize>)> = vec![]; for (i, c) in g.cars.iter().enumerate() { match m.iter_mut().find(|m| m.0 == c.make) { Some(m) => m.1.push(i), None => m.push((&c.make, vec![i])) } } m }

const START: usize = 5; // empty rows above the first screen's own, for the name
const FIRST: f64 = 132.; const STEP: f64 = 28.; const TALL: f64 = 504.; const WIDE: f64 = 468.; const LEFT: f64 = 40.; const VALUE: f64 = 262.; // in units of a screen 720 high
pub struct Menu { pub open: bool, page: Page, at: usize, before: Vec<(Page, usize)>, sheet: Image, white: Image, badges: Image, icons: Option<Image>, asked: bool }
impl Menu {
    pub fn new(m: &Media) -> Result<Menu, String> { let sheet = |s: &dsf::png::Image| Image::picture(s.w, s.h, &premultiplied(&s.px), RGBA8, true); Ok(Menu { open: false, page: Page::Main, at: 0, before: vec![], sheet: sheet(&m.letters.sheet)?, badges: sheet(&m.plates)?, white: Image::picture(1, 1, &[255; 4], RGBA8, false)?, icons: None, asked: false }) }
    /// While cars are being chosen, now and then: takes the small pictures from the disk. When there are none yet, another copy of the program makes them, for about half a minute
    pub fn fetch(&mut self, cars: &[data::Name]) {
        if self.icons.is_some() || !self.cars() { return; } let Some(f) = icons::file(cars) else { return };
        if let Ok(b) = std::fs::read(&f) { if let Ok(p) = dsf::png::read(&b) { self.icons = Image::picture(p.w, p.h, &premultiplied(&p.px), RGBA8, true).ok(); } }
        else if !self.asked { self.asked = true; if let Ok(exe) = std::env::current_exe() { let _ = std::process::Command::new(exe).arg("--icons").spawn(); } }
    }
    /// The first screen of the program, with the city behind it
    pub fn begin(&mut self) { (self.open, self.page, self.at) = (true, Page::Start, 0); self.before.clear(); self.go(Page::Start, &[]); self.before.clear(); self.at = START; }
    /// Is the program still at its first screen: then the camera looks at the city, except while a car is being chosen
    pub fn starting(&self) -> bool { self.open && !self.cars() && (self.page == Page::Start || self.before.first().is_some_and(|b| b.0 == Page::Start)) }
    pub fn show(&mut self, page: Page) { (self.open, self.page, self.at) = (true, Page::Main, 0); self.before.clear(); if page != Page::Main { self.go(page, &[]); } }
    pub fn go(&mut self, page: Page, rows: &[Row]) { self.before.push((self.page, self.at)); self.page = page; let first = |f: &dyn Fn(&Row) -> bool| rows.iter().position(f); self.at = first(&|r| r.pic.is_some() && !r.value.is_empty()).or_else(|| first(&|r| r.pic.is_some())).or_else(|| first(&|r| !r.head)).unwrap_or(0); } // among tiles: the car that is being driven
    fn back(&mut self) -> Act { match self.before.pop() { Some((p, at)) => { (self.page, self.at) = (p, at); Act::None } None => Act::Close } }
    /// Is a car being chosen: then the camera shows it from all sides
    pub fn cars(&self) -> bool { self.open && matches!(self.page, Page::Cars | Page::Make(_)) }

    pub fn rows(&self, g: &Game) -> Vec<Row> { Menu::page(self.page, g) }
    pub fn page(page: Page, g: &Game) -> Vec<Row> {
        let s = g.looks.style(); let all = &mut { s }; 
        match page {
            Page::Start => { let mut r: Vec<Row> = (0..START).map(|_| head("")).collect(); r.extend([row("Drive", &g.name(), Act::Close), row("Cars", "", Act::Go(Page::Cars)), row("Places", "", Act::Go(Page::Places)), row("Graphics", render::LOOKS[g.looks.now].1, Act::Go(Page::Graphics)), row("Keys", "", Act::Go(Page::Keys)), head(""), row("Exit", "", Act::Exit)]); r }
            Page::Main => {
                let mut r = vec![row("Resume", "", Act::Close), row("Graphics", render::LOOKS[g.looks.now].1, Act::Go(Page::Graphics)), row("Cars", &g.name(), Act::Go(Page::Cars)), row("Places", "", Act::Go(Page::Places)), row("Free camera", "V", Act::Fly), row("Screen and instruments", "", Act::Go(Page::View)), head(""),
                    row("Back on wheels, repaired", "R", Act::Flip), row("Back to start", "T", Act::Start), row(if g.tape.is_some() { "Stop recording" } else { "Record the drive" }, "N", Act::Record)];
                if data::twin().is_some() { r.push(row("The same place in the real game", "F12", Act::Twin)); }
                r.extend([head(""), row("Keys", "", Act::Go(Page::Keys)), row("About", "", Act::Go(Page::About)), row("Exit", "", Act::Exit)]); r
            }
            Page::Graphics => {
                let q = s.quality(); let set = |f: &dyn Fn(&mut Style)| { let mut s = s; f(&mut s); Act::Set(s) }; let mut r = vec![choice("Style", render::LOOKS[g.looks.now].1, g.looks.now, 3, Act::Look), slider("Quality", q.map_or("Custom", |q| render::QUALITY[q]), q.unwrap_or(3), 6, |q| Act::Set(s.with_quality(q))), head("Picture")];
                if q.is_none() { r[1].fill = None; }
                if s.rich { r.push(choice("Time of day", sky::HOURS[s.hour].1, s.hour, sky::HOURS.len(), |i| set(&|s| s.hour = i))); let w = if s.storm { 2 } else { s.rain as usize }; r.push(choice("Weather", ["Dry", "Rain", "Storm"][w], w, 3, |i| set(&|s| (s.rain, s.storm) = (i == 1, i == 2)))); }
                r.push(choice("Mood of the game", MOODS[s.mood].1, s.mood, MOODS.len(), |i| set(&|s| s.mood = i))); if s.rich { r.push(choice("Colours", render::FILMS[s.film], s.film, render::FILMS.len(), |i| set(&|s| s.film = i))); }
                let size = render::SCALES.iter().enumerate().min_by(|a, b| (a.1 - s.scale).abs().total_cmp(&(b.1 - s.scale).abs())).map_or(0, |a| a.0);
                r.extend([head("DLSS 5"), switch("DLSS 5", s.nr, set(&|s| s.nr = !s.nr)), slider("Strength", &format!("{}x", render::POWERS[s.power]), s.power, render::POWERS.len(), |i| set(&|s| s.power = i)),
                    head("Smoothness"), slider("Drawn size", &format!("{:.0} %", s.scale * 100.), size, render::SCALES.len(), |i| set(&|s| s.scale = render::SCALES[i])), choice("Edges", render::EDGES[s.edges], s.edges, 3, |i| set(&|s| s.edges = i)), switch("Frame generation", s.twice, set(&|s| s.twice = !s.twice)), choice("Screen", render::SYNCS[s.sync].0, s.sync, 3, |i| set(&|s| s.sync = i)),
                    head(""), row("Every effect", "", Act::Go(Page::More)), row("This style as it came", "", Act::Reset)]); r
            }
            Page::More => {
                let mut r = vec![slider("Number of rays", render::DETAILS[s.detail], s.detail, 4, |i| Act::Set(Style { detail: i, ..s }))];
                for (i, w) in render::SWITCHES.iter().enumerate() { if ["twice", "dlss5", "rain", "storm"].contains(&w.0) || !s.rich && !["rays", "antilag", "frame", "large"].contains(&w.0) { continue; } let mut t = s; t.flip(i); r.push(switch(w.1, *(w.2)(all), Act::Set(t))); }
                r.extend([switch("Exposure and glow", g.effects, Act::Effects), switch("Haze", g.fog, Act::Fog)]); r
            }
            Page::Cars | Page::Make(_) => {
                let (p, n) = (g.model.paint, g.model.paints.len()); let mut r = vec![Row { side: Some([Act::Paint(-1), Act::Paint(1)]), ..row("Paint", &format!("{} of {n}", p + 1), Act::Paint(1)) }]; if g.model.bodies > 1 { r.push(Row { side: Some([Act::Body(-1), Act::Body(1)]), ..row("Body", &format!("{} of {}", g.body + 1, g.model.bodies), Act::Body(1)) }); } r.push(head("")); let makes = makes(g); let on = |m: &[usize]| if m.contains(&g.at_car()) { "on" } else { "" };
                if let Page::Make(i) = page { r.extend(makes.get(i).iter().flat_map(|m| &m.1).map(|&c| Row { pic: Some(Pic::Car(c)), ..row(&g.cars[c].model, on(&[c]), Act::Car(c)) })); }
                else { r.extend(makes.iter().enumerate().map(|(i, m)| Row { pic: Some(Pic::Badge(m.1.iter().find_map(|&c| g.media.labels.get(&g.cars[c].id)?.badge))), ..row(m.0, on(&m.1), Act::Go(Page::Make(i))) })); } r
            }
            Page::Places => g.places.iter().enumerate().map(|(i, p)| row(&p.name, if i == g.place { "Last" } else { "" }, Act::Place(i))).collect(),
            Page::View => vec![row("Full screen", "F11", Act::Full), Row { side: Some([Act::Camera; 2]), ..row("Camera", ["Chase", "Bonnet", "Bumper"][g.camera], Act::Camera) }, Row { side: Some([Act::Mph; 2]), ..row("Speed in", if g.hud.mph { "mph" } else { "km/h" }, Act::Mph) }, switch("Wider map", g.hud.wide, Act::Map), switch("Instruments", !g.clean, Act::Bare)],
            Page::Keys => crate::KEYS.lines().map(|l| l.split_once('\t').map_or(head(l), |(k, t)| row(&(t[..1].to_uppercase() + &t[1..]), k, Act::None))).collect(),
            Page::About => { let mut r: Vec<Row> = g.about().lines().map(|l| row(l, "", Act::None)).collect(); r.push(head("")); if !dsf::bundle::whole() { r.push(row("Choose the folder of the game", "", Act::Folder)); } if dsf::discord::ready() { r.push(switch("Status on Discord", g.discord.on, Act::Discord)); } r }
        }
    }
    fn title(&self, g: &Game) -> String { match self.page { Page::Start => String::new(), Page::Main => "ReDSF".into(), Page::Graphics => "Graphics".into(), Page::More => "Every effect".into(), Page::Cars => "Cars".into(), Page::Make(i) => makes(g).get(i).map_or(String::new(), |m| m.0.into()), Page::Places => "Places".into(), Page::View => "Screen and instruments".into(), Page::Keys => "Keys".into(), Page::About => "About".into() } }

    fn step(&mut self, by: i32, rows: &[Row]) { let n = rows.len() as i32; if rows.iter().all(|r| r.head) { return; } loop { self.at = (self.at as i32 + by).rem_euclid(n) as usize; if !rows[self.at].head { break; } } }
    /// Up or down: in a grid to the closest tile of the next line
    fn line(&mut self, by: i32, rows: &[Row]) {
        let all = places(rows); let Some(&[x, y, w, _]) = all.get(self.at) else { return }; let mid = x + w / 2.; let ahead = |i: &usize| (all[*i][1] - y) * by as f64;
        let to = (0..rows.len()).filter(|i| !rows[*i].head && ahead(i) > 1.).min_by(|a, b| (ahead(a) + 0.01 * (all[*a][0] + all[*a][2] / 2. - mid).abs()).total_cmp(&(ahead(b) + 0.01 * (all[*b][0] + all[*b][2] / 2. - mid).abs())));
        match to { Some(i) => self.at = i, None => { self.at = if by > 0 { rows.len() - 1 } else { 0 }; self.step(by, rows); } }
    }
    pub fn key(&mut self, k: u16, rows: &[Row]) -> Act {
        let tile = rows.get(self.at).is_some_and(|r| r.pic.is_some()); let side = |i: usize| rows.get(self.at).and_then(|r| r.side).map_or(Act::None, |s| s[i]);
        match k {
            key::UP | key::W => { self.line(-1, rows); Act::None } key::DOWN | key::S => { self.line(1, rows); Act::None } key::LEFT | key::A if tile => { self.step(-1, rows); Act::None } key::RIGHT | key::D if tile => { self.step(1, rows); Act::None } key::LEFT | key::A => side(0), key::RIGHT | key::D => side(1),
            key::ENTER | key::SPACE | key::ENTER2 => rows.get(self.at).map_or(Act::None, |r| r.enter), key::ESC | key::BACK => self.back(), key::TILDE => Act::Close, _ => Act::None,
        }
    }
    pub fn wheel(&mut self, by: i32, rows: &[Row]) { let was = self.at; self.line(by, rows); if (self.at as i32 - was as i32).signum() != by.signum() { self.at = was; } }
    /// The mouse: moves the choice, and with a click does what the row does. Left of the middle of a value: one back
    pub fn point(&mut self, x: i32, y: i32, size: (i32, i32), click: bool, rows: &[Row]) -> Act {
        let k = unit(size); let (x, y) = (x as f64 / k, y as f64 / k); if x > WIDE + 20. { return Act::None; } if click && y < FIRST - 14. { return self.back(); } let all = places(rows); let top = scroll(&all, self.at);
        let Some(at) = all.iter().position(|q| { let v = q[1] - top; v > -1. && v + q[3] < TALL + 1. && x >= q[0] && x < q[0] + q[2] && y - FIRST >= v && y - FIRST < v + q[3] }).filter(|i| !rows[*i].head) else { return Act::None };
        if !click { if high(&all) <= TALL { self.at = at; } return Act::None; } // a list longer than the screen would run away under the mouse
        self.at = at; match rows[at].side { Some(s) if x > VALUE => s[(x > (VALUE + WIDE - 20.) / 2.) as usize], _ => rows[at].enter }
    }

    pub fn draw(&self, g: &Game, letters: &Font, size: (i32, i32)) {
        let p = Pen { k: unit(size), screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f: letters }; let rows = self.rows(g); let all = places(&rows); let top = scroll(&all, self.at);
        const INK: [f32; 4] = [0.05, 0.05, 0.06, 1.]; 
        p.slab(-60., 0., WIDE + 84., 720., 60., [0.02, 0.022, 0.03, 0.86]); p.slab(WIDE + 30., 0., 4., 720., 60., GOLD); if self.page == Page::Start { name(&p); } else { p.text(&self.title(g), LEFT, 84., 34., WIDE - LEFT, white(1.)); p.slab(LEFT, 100., 90., 4., 2., GOLD); }
        for (i, (r, q)) in rows.iter().zip(&all).enumerate() {
            let y = FIRST + q[1] - top; if y < FIRST - 1. || y + q[3] > FIRST + TALL + 1. { continue; }
            if let Some(pic) = r.pic {
                let (x, w, h) = (q[0], q[2], q[3]); if i == self.at { p.slab(x, y, w, h, 4., GOLD); p.slab(x + 2., y + 2., w - 4., h - 4., 4., [0.20, 0.17, 0.12, 1.]); } else { p.slab(x, y, w, h, 4., white(0.10)); } if !r.value.is_empty() { p.slab(x, y + h - 3., w, 3., 0., GOLD); }
                let room = [w - 16., h - 27.]; let fit = |tex: &Image, a: f64, b: f64, part: [f64; 4]| { let s = (room[0] / a).min(room[1] / b); p.put(tex.tex, [x + (w - a * s) / 2., y + 6. + (room[1] - b * s) / 2.], [a * s, 0., 0., b * s], part, white(1.)); };
                match pic { Pic::Badge(Some(b)) => { let [u, v, a, c] = b.from; let (sw, sh) = (self.badges.w as f64, self.badges.h as f64); fit(&self.badges, a, c, [u / sw, v / sh, a / sw, c / sh]); } Pic::Car(c) => if let Some(s) = &self.icons { fit(s, icons::W as f64, icons::H as f64, icons::part(c, g.cars.len())); }, _ => {} }
                let t = 10.; let wide = p.wide(&r.text, t).min(w - 12.); p.text(&r.text, x + (w - wide) / 2., y + h - 9., t, w - 12., white(if i == self.at { 1. } else { 0.8 })); continue;
            }
            let base = y + 20.; let lean = (360. - y) / 12.; let end = WIDE + lean.clamp(-30., 10.) - 6.; // the edge of the panel leans too
            if r.head { p.text(&r.text, LEFT, base + 2., 11., 300., GOLD); if !r.text.is_empty() { p.slab(LEFT, y + STEP - 3., end - LEFT, 1., 0., white(0.16)); } continue; }
            let here = i == self.at; if here { p.slab(LEFT - 14., y + 1., end - LEFT + 18., STEP - 2., 5., GOLD); } let ink = if here { INK } else { white(0.92) }; let alone = r.value.is_empty();
            p.text(&r.text, LEFT, base, 15., if alone { end - LEFT - 6. } else { VALUE - LEFT - 14. }, ink); if alone { continue; }
            let sides = r.side.is_some(); let pad = if sides { 16. } else { 0. }; let room = end - VALUE - 2. * pad - 6.; let wide = p.wide(&r.value, 15.).min(room); p.text(&r.value, if sides { VALUE + pad + (room - wide) / 2. } else { end - wide - 6. }, base, 15., room, if here { INK } else { white(0.75) });
            if sides { for (x, s) in [(VALUE, -1.), (end - 13., 1.)] { p.arrow(x, y + STEP / 2., s, if here { INK } else { white(0.45) }); } }
            if let Some(f) = r.fill { let (x, w) = (VALUE + pad, room + 4.); p.slab(x, y + STEP - 5., w, 2., 0., if here { [0., 0., 0., 0.25] } else { white(0.14) }); p.slab(x, y + STEP - 5., w * f, 2., 0., if here { INK } else { GOLD }); }
        }
        let n = high(&all); if n > TALL { p.slab(LEFT - 24., FIRST, 3., TALL, 0., white(0.1)); p.slab(LEFT - 24., FIRST + TALL * top / n, 3., TALL * TALL / n, 0., GOLD); }
        if self.cars() {
            let c = &g.car; let (x, room) = (WIDE + 50., size.0 as f64 / p.k - WIDE - 90.); let name = g.name(); let line = format!("{:.0} kg    {} gears    {:.0} km/h", c.mass, c.gears.len(), c.p(160) * 1.609); let line = if self.icons.is_none() { line + "    Taking pictures of the cars..." } else { line };
            p.slab(x - 14., 618., p.wide(&name, 24.).min(room).max(p.wide(&line, 13.)) + 34., 74., 8., [0.02, 0.022, 0.03, 0.72]); p.slab(x - 14., 618., 4., 74., 8., GOLD); p.text(&name, x + 6., 654., 24., room, white(1.)); p.text(&line, x + 2., 679., 13., room, white(0.7));
        }
        p.text(if self.page == Page::Start { "Enter: choose    A fan project: the game's files are your own" } else if self.page == Page::Main { "Enter: choose    Esc: back to the car" } else { "Enter: choose    Left, right: change    Esc: back" }, LEFT, 676., 11., 380., white(0.5)); p.text(&g.fps, LEFT, 698., 11., 380., white(0.5));
    }
    /// One line at the bottom of the screen
    pub fn hint(&self, letters: &Font, size: (i32, i32), text: &str) { let p = Pen { k: unit(size), screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f: letters }; let (w, mid) = (p.wide(text, 12.), size.0 as f64 / p.k / 2.); p.slab(mid - w / 2. - 16., 684., w + 32., 24., 4., [0.02, 0.022, 0.03, 0.7]); p.text(text, mid - w / 2., 701., 12., 1e4, [1., 1., 1., 0.85]); }
}
const GOLD: [f32; 4] = [0.98, 0.66, 0.07, 1.]; fn white(a: f32) -> [f32; 4] { [1., 1., 1., a] }
/// The name of the program, on the first screen and while it loads
fn name(p: &Pen) { p.text("ReDSF", LEFT, 176., 76., 400., white(1.)); p.slab(LEFT, 196., 210., 5., 2., GOLD); p.text("Driver: San Francisco, in a new engine", LEFT, 226., 13., 400., white(0.7)); }
/// What the window shows while the city is read
pub struct Splash<'a> { win: Option<&'a Window>, letters: Font, sheet: Image, white: Image, pipe: Pipe, pub out: Image }
impl<'a> Splash<'a> {
    pub fn new(game: &std::path::Path, win: Option<&'a Window>, size: (i32, i32)) -> Result<Splash<'a>, String> {
        let letters = media::letters(game)?; let s = &letters.sheet; let (w, h) = win.map_or(size, |w| w.size());
        Ok(Splash { win, sheet: Image::picture(s.w, s.h, &premultiplied(&s.px), RGBA8, true)?, white: Image::picture(1, 1, &[255; 4], RGBA8, false)?, pipe: flat(false)?, out: Image::target(w.max(16) as u32, h.max(16) as u32, 1, RGBA8)?, letters })
    }
    /// part: how much is done, 0-1. Closing the window ends the program here too
    pub fn show(&self, text: &str, part: f64) {
        if self.win.is_some_and(|w| w.events().iter().any(|e| matches!(e, Event::Close))) { std::process::exit(0); }
        let size = (self.out.w as i32, self.out.h as i32); gpu().wait(); gpu().pass(&[(&self.out, true)], None, || {
            gpu().bind(&self.pipe); let p = Pen { k: unit(size), screen: [size.0 as f32, size.1 as f32], sheet: self.sheet.tex, white: self.white.tex, f: &self.letters }; let wide = size.0 as f64 / p.k;
            p.slab(0., 0., wide, 720., 0., [0.02, 0.022, 0.03, 1.]); for i in 0..9 { let x = wide - 520. + i as f64 * 62.; p.slab(x, 0., 34., 720., 60., [0.98, 0.66, 0.07, 0.012 + 0.012 * i as f32]); } // stripes of a road
            name(&p); p.text(text, LEFT, 640., 13., 600., white(0.75)); p.slab(LEFT, 656., wide - 2. * LEFT, 4., 0., white(0.12)); p.slab(LEFT, 656., (wide - 2. * LEFT) * part.clamp(0., 1.), 4., 0., GOLD);
        }); if self.win.is_some() { if let Err(e) = gpu().end(Some((&self.out, None))) { eprintln!("{e}"); } }
    }
}
/// Where each row is, from the top of the list: x, y, width, height. Tiles stand next to each other, four badges or three cars
fn places(rows: &[Row]) -> Vec<[f64; 4]> {
    let (mut y, mut col) = (0., 0usize); let mut out: Vec<[f64; 4]> = vec![]; let all = WIDE - LEFT;
    for r in rows { let (n, h) = match r.pic { Some(Pic::Badge(_)) => (4, 78.), Some(Pic::Car(_)) => (3, 100.), None => (1, STEP) }; let gap = if n > 1 { 6. } else { 0. }; if n == 1 && col > 0 { y = out.last().map_or(y, |q| q[1] + q[3] + gap); col = 0; } let w = (all - gap * (n as f64 - 1.)) / n as f64;
        out.push(if n == 1 { [LEFT - 14., y, WIDE - LEFT + 14., h] } else { [LEFT + col as f64 * (w + gap), y, w, h] }); col += 1; if col >= n { col = 0; y += h + gap; } }
    out
}
fn high(all: &[[f64; 4]]) -> f64 { all.iter().map(|q| q[1] + q[3]).fold(0., f64::max) }
/// How far the list is scrolled: the choice near the middle, a whole row at the top
fn scroll(all: &[[f64; 4]], at: usize) -> f64 { let Some(q) = all.get(at) else { return 0. }; let to = (q[1] + q[3] / 2. - TALL / 2.).clamp(0., (high(all) - TALL).max(0.)); all.iter().map(|q| q[1]).filter(|y| *y >= to - 0.5).fold(f64::MAX, f64::min).min(q[1]) }
fn unit(size: (i32, i32)) -> f64 { (size.0 as f64 / 1280.).min(size.1 as f64 / 720.) }

/// Draws letters and slanted boxes, each with one call: the place comes from its corner and two sides
struct Pen<'a> { k: f64, screen: [f32; 2], sheet: u32, white: u32, f: &'a Font }
impl Pen<'_> {
    fn put(&self, tex: u32, at: [f64; 2], turn: [f64; 4], part: [f64; 4], c: [f32; 4]) { put(&Push { tex, screen: self.screen, at: at.map(|x| (x * self.k) as f32), turn: turn.map(|x| (x * self.k) as f32), part: part.map(|x| x as f32), tint: [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]], ..Push::default() }); }
    /// A box whose upper edge lies `lean` further right than the lower one
    fn slab(&self, x: f64, y: f64, w: f64, h: f64, lean: f64, c: [f32; 4]) { self.put(self.white, [x + lean / 2., y], [w, 0., -lean, h], [0., 0., 1., 1.], c); }
    fn arrow(&self, x: f64, y: f64, s: f64, c: [f32; 4]) { let x = if s < 0. { x } else { x + 7. }; for d in [-1., 1.] { self.put(self.white, [x, y - 0.8], [-s * 6., d * 5., 0., 1.8], [0., 0., 1., 1.], c); } }
    fn wide(&self, t: &str, tall: f64) -> f64 { let Some(m) = self.f.glyphs.get(&('M' as u32)) else { return 0. }; t.chars().map(|c| self.f.glyphs.get(&(c as u32)).map_or(9., |q| q.step)).sum::<f64>() * tall / m.from[3] }
    /// tall: a capital letter; made smaller when it does not fit
    fn text(&self, t: &str, x: f64, base: f64, tall: f64, room: f64, c: [f32; 4]) {
        let Some(m) = self.f.glyphs.get(&('M' as u32)) else { return }; let tall = tall * (room / self.wide(t, tall).max(1.)).min(1.); let k = tall / m.from[3]; let mut at = x; let (w, h) = (self.f.sheet.w as f64, self.f.sheet.h as f64);
        for ch in t.chars() { let Some(q) = self.f.glyphs.get(&(ch as u32)) else { at += 9. * k; continue }; let [a, b, i, j] = q.from; if i > 0. { self.put(self.sheet, [at + q.at[0] * k, base + (q.at[1] - m.at[1] - m.from[3]) * k], [i * k, 0., 0., j * k], [a / w, b / h, i / w, j / h], c); } at += q.step * k; }
    }
}

#[cfg(test)] mod tests {
    use super::*;
    /// Every row can be reached with the keys and is then on the screen, in a plain list and in a grid
    #[test] fn everything_can_be_reached() {
        let tile = |p| Row { pic: Some(p), ..row("a", "", Act::None) }; let list = |n: usize| (0..n).map(|i| if i % 9 == 4 { head("") } else { row("a", "", Act::None) }).collect::<Vec<_>>(); let grid = |n: usize, p: Pic| list(3).into_iter().chain((0..n).map(|_| tile(p))).collect::<Vec<_>>();
        for rows in [list(3), list(60), grid(35, Pic::Badge(None)), grid(16, Pic::Car(0)), grid(1, Pic::Car(0))] {
            let all = places(&rows); for (i, r) in rows.iter().enumerate().filter(|r| !r.1.head) { let v = all[i][1] - scroll(&all, i); assert!(v > -1. && v + all[i][3] < TALL + 1., "{i} of {}: {v}", rows.len()); assert!(all[i][0] + all[i][2] <= WIDE + 0.5); let _ = r; }
            for (i, a) in all.iter().enumerate() { for b in &all[..i] { assert!(a[0] >= b[0] + b[2] || b[0] >= a[0] + a[2] || a[1] >= b[1] + b[3] || b[1] >= a[1] + a[3], "rows lie on each other"); } }
        }
    }
}
