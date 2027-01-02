//! What scripts of mods draw with `ui.…`: panels, texts, bars, pictures, buttons and menus; what the player does with them by keyboard, mouse and pad. Only the state is here, menu/forms.rs draws it.
//! What is pressed is told only to the script that made the button or the menu.
use super::{Event, Res, Value};
use dsf::win::key;

/// Of one mod
pub const PIECES: usize = 64;
pub const PICTURES: usize = 16;
pub const MENUS: usize = 4;
pub const ROWS: usize = 32;
/// Rows of a menu that are seen at once; how high one is, how wide the menu is, where it stands from the right edge and from above
pub const SEEN: usize = 11;
pub const STEP: f64 = 28.;
pub const WIDE: f64 = 340.;
pub const RIGHT: f64 = 40.;
pub const TOP: f64 = 220.;
pub const HEAD: f64 = 50.;

#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    Panel,
    /// how high a capital letter is, the words
    Text(f64, String),
    /// how full, 0 to 1
    Bar(f64),
    /// a file in the folder `ui` of the mod
    Picture(String),
    Button(String),
    /// a button that is not seen
    Area,
    /// an object of a page of the game is the button: names of the page and the object. Without a size while it is not seen
    Touch(String, String),
}
impl Kind {
    fn pressed(&self) -> bool {
        matches!(self, Kind::Button(_) | Kind::Area | Kind::Touch(..))
    }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Piece {
    pub key: String,
    pub name: String,
    pub at: [f64; 4],
    pub colour: Option<[f32; 4]>,
    pub kind: Kind,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub name: String,
    pub words: String,
    /// with a value, left and right change it
    pub value: String,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Form {
    pub key: String,
    pub name: String,
    pub title: String,
    pub lines: Vec<Line>,
    pub at: usize,
    pub top: usize,
}
impl Form {
    fn go(&mut self, to: usize) {
        self.at = to;
        self.top = self.top.clamp((to + 1).saturating_sub(SEEN), to);
    }
    fn step(&mut self, by: i32) {
        let n = self.lines.len();
        if n > 0 {
            self.go((self.at + n).wrapping_add_signed(by as isize) % n);
        }
    }
    /// Left edge, top, width and height on a screen so wide
    pub fn place(&self, screen: f64) -> [f64; 4] {
        [screen - RIGHT - WIDE, TOP, WIDE, HEAD + self.lines.len().min(SEEN) as f64 * STEP + 10.]
    }
    /// The row under a point
    fn under(&self, screen: f64, [x, y]: [f64; 2]) -> Option<usize> {
        let [left, top, w, _] = self.place(screen);
        let row = ((y - top - HEAD) / STEP).floor();
        (x >= left && x < left + w && (0. ..SEEN as f64).contains(&row)).then(|| self.top + row as usize).filter(|i| *i < self.lines.len())
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sound {
    Move,
    Select,
    Back,
}
pub struct Forms {
    pub pieces: Vec<Piece>,
    /// the last one has the keys
    pub menus: Vec<Form>,
    /// mods whose buttons have the pointer and the keys
    holds: Vec<String>,
    /// the button that is chosen
    lit: Option<(String, String)>,
    /// how wide the screen is, where 720 is its height
    pub wide: f64,
    /// for the script with this key
    pub news: Vec<(String, Event)>,
    pub sound: Option<Sound>,
}
impl Default for Forms {
    fn default() -> Forms {
        Forms { pieces: vec![], menus: vec![], holds: vec![], lit: None, wide: 1280., news: vec![], sound: None }
    }
}

impl Forms {
    pub fn any(&self) -> bool {
        !self.pieces.is_empty() || !self.menus.is_empty()
    }
    /// The same name again changes the piece; its colour and what lies over what stay
    pub fn piece(&mut self, key: &str, name: String, at: [f64; 4], kind: Kind) -> Res<()> {
        let at = [at[0].clamp(-2000., 4000.), at[1].clamp(-2000., 4000.), at[2].clamp(0., 4000.), at[3].clamp(0., 4000.)];
        if let Some(p) = self.pieces.iter_mut().find(|p| p.key == key && p.name == name) {
            (p.at, p.kind) = (at, kind);
        } else if self.pieces.iter().filter(|p| p.key == key).count() >= PIECES {
            return Err(format!("more than {PIECES} pieces of ui"));
        } else {
            self.pieces.push(Piece { key: key.into(), name, at, colour: None, kind });
        }
        Ok(())
    }
    pub fn colour(&mut self, key: &str, name: &str, c: [f32; 4]) {
        for p in self.pieces.iter_mut().filter(|p| p.key == key && p.name == name) {
            p.colour = Some(c);
        }
    }
    /// The piece or the menu with this name, and all whose name begins with it and a dot
    pub fn away(&mut self, key: &str, name: &str) {
        let gone = |k: &str, n: &str| k == key && n.strip_prefix(name).is_some_and(|r| r.is_empty() || r.starts_with('.'));
        self.pieces.retain(|p| !gone(&p.key, &p.name));
        self.menus.retain(|m| !gone(&m.key, &m.name));
    }
    /// Everything of a script that is switched off
    pub fn off(&mut self, key: &str) {
        self.pieces.retain(|p| p.key != key);
        self.menus.retain(|m| m.key != key);
        self.holds.retain(|k| k != key);
        self.news.retain(|n| n.0 != key);
    }
    /// Opens a menu. One that is open gets the new title
    pub fn menu(&mut self, key: &str, name: String, title: String) -> Res<()> {
        if let Some(m) = self.menus.iter_mut().find(|m| m.key == key && m.name == name) {
            m.title = title;
        } else if self.menus.iter().filter(|m| m.key == key).count() >= MENUS {
            return Err(format!("more than {MENUS} menus open"));
        } else {
            self.menus.push(Form { key: key.into(), name, title, lines: vec![], at: 0, top: 0 });
        }
        Ok(())
    }
    /// A new row, or other words in an old one
    pub fn row(&mut self, key: &str, menu: &str, line: Line) -> Res<()> {
        let m = self.menus.iter_mut().find(|m| m.key == key && m.name == menu).ok_or_else(|| format!("no menu {menu} is open"))?;
        if let Some(l) = m.lines.iter_mut().find(|l| l.name == line.name) {
            *l = line;
        } else if m.lines.len() >= ROWS {
            return Err(format!("more than {ROWS} rows in the menu {menu}"));
        } else {
            m.lines.push(line);
        }
        Ok(())
    }
    pub fn hold(&mut self, key: &str, on: bool) {
        self.holds.retain(|k| k != key);
        if on {
            self.holds.push(key.into());
        }
    }
    fn buttons(&self) -> impl Iterator<Item = &Piece> {
        self.pieces.iter().filter(|p| p.kind.pressed() && (p.at[2] > 0. || matches!(p.kind, Kind::Button(_))) && self.holds.contains(&p.key))
    }
    /// A menu is open, or buttons are to be pressed: pointer and keys belong to them
    pub fn takes(&self) -> bool {
        !self.menus.is_empty() || self.buttons().next().is_some()
    }
    pub fn lit(&self, p: &Piece) -> bool {
        self.menus.is_empty() && self.buttons().any(|b| std::ptr::eq(b, p)) && self.lit.as_ref().is_some_and(|(k, n)| *k == p.key && *n == p.name)
    }
    fn tell(&mut self, key: &str, name: &'static str, with: Vec<(&'static str, Value)>) {
        if self.news.len() < 64 {
            self.news.push((key.into(), Event { name, with }));
        }
    }
    /// Another button is chosen. Its script hears of it, and so does the one that had it before
    fn light(&mut self, to: Option<(String, String)>) {
        let was = std::mem::replace(&mut self.lit, to.clone());
        if was == to {
            return;
        }
        if let Some((k, _)) = was.filter(|w| to.as_ref().is_none_or(|t| t.0 != w.0)) {
            self.tell(&k, "ui.over", vec![("name", "".into())]);
        }
        if let Some((k, n)) = to {
            self.tell(&k, "ui.over", vec![("name", n.into())]);
        }
    }
    /// Buttons that are objects of the game's pages go where those are
    pub fn follow(&mut self, place: impl Fn(&str, &str, &str) -> Option<[f64; 4]>) {
        for p in &mut self.pieces {
            if let Kind::Touch(page, object) = &p.kind {
                p.at = place(&p.key, page, object).unwrap_or_default();
            }
        }
    }
    /// by: 0 chosen, -1 and 1 changed
    fn chosen(&mut self, by: i32) {
        let Some(m) = self.menus.last() else { return };
        let Some(l) = m.lines.get(m.at).filter(|l| by == 0 || !l.value.is_empty()) else { return };
        let (key, with) = (m.key.clone(), vec![("menu", m.name.clone().into()), ("row", l.name.clone().into()), ("by", (by as f64).into())]);
        self.tell(&key, "ui.row", with);
        self.sound = Some(if by == 0 { Sound::Select } else { Sound::Move });
    }
    fn pressed(&mut self) {
        let now = self.buttons().find(|p| self.lit(p)).map(|p| (p.key.clone(), p.name.clone()));
        if let Some((key, name)) = now {
            self.tell(&key, "ui.button", vec![("name", name.into())]);
            self.sound = Some(Sound::Select);
        }
    }
    /// A key, or a button of the pad as `controls::in_menu` has it. Whether it was for the scripts' menus
    pub fn key(&mut self, k: u16) -> bool {
        if !self.takes() {
            return false;
        }
        let by = match k {
            key::UP | key::LEFT => -1,
            key::DOWN | key::RIGHT => 1,
            _ => 0,
        };
        match (k, self.menus.last_mut()) {
            (key::UP | key::DOWN, Some(m)) => {
                m.step(by);
                self.sound = Some(Sound::Move);
            }
            (key::LEFT | key::RIGHT, Some(_)) => self.chosen(by),
            (key::ENTER, Some(_)) => self.chosen(0),
            // the player always gets out
            (key::ESC, Some(_)) => {
                if let Some(m) = self.menus.pop() {
                    self.tell(&m.key, "ui.closed", vec![("menu", m.name.into())]);
                }
                self.sound = Some(Sound::Back);
            }
            (key::UP | key::DOWN | key::LEFT | key::RIGHT, None) => {
                let all: Vec<_> = self.buttons().map(|p| (p.key.clone(), p.name.clone())).collect();
                let now = all.iter().position(|b| Some(b) == self.lit.as_ref());
                let to = now.map_or(if by > 0 { 0 } else { all.len() - 1 }, |i| (i + all.len()).wrapping_add_signed(by as isize) % all.len());
                self.light(Some(all[to].clone()));
                self.sound = Some(Sound::Move);
            }
            (key::ENTER, None) => self.pressed(),
            (key::ESC, None) => {
                for k in std::mem::take(&mut self.holds) {
                    self.tell(&k, "ui.closed", vec![("menu", "".into())]);
                }
                self.sound = Some(Sound::Back);
            }
            _ => return false,
        }
        true
    }
    /// The pointer, in units of a screen 720 high
    pub fn point(&mut self, at: [f64; 2], click: bool) {
        let wide = self.wide;
        if let Some(m) = self.menus.last_mut() {
            if let Some(i) = m.under(wide, at) {
                if i != m.at {
                    m.go(i);
                    self.sound = Some(Sound::Move);
                }
                if click {
                    self.chosen(0);
                }
            }
            return;
        }
        // what was made last lies on top
        let over = self.buttons().filter(|p| (0..2).all(|i| at[i] >= p.at[i] && at[i] < p.at[i] + p.at[i + 2])).last().map(|p| (p.key.clone(), p.name.clone()));
        if over.is_some() && over != self.lit {
            self.sound = Some(Sound::Move);
        }
        self.light(over);
        if click {
            self.pressed();
        }
    }
    pub fn wheel(&mut self, by: i32) {
        if let Some(m) = self.menus.last_mut() {
            m.step(by);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn told(f: &mut Forms) -> Vec<String> {
        f.news.drain(..).map(|(k, e)| format!("{k} {} {}", e.name, e.with.iter().map(|w| w.1.text()).collect::<Vec<_>>().join(" "))).collect()
    }
    fn line(n: &str, v: &str) -> Line {
        Line { name: n.into(), words: n.into(), value: v.into() }
    }
    #[test]
    fn a_menu_is_gone_through_and_left() {
        let mut f = Forms::default();
        assert!(!f.key(key::DOWN), "nothing is open: the key is the player's");
        f.menu("a", "m".into(), "M".into()).unwrap();
        assert!(f.key(key::DOWN) && f.key(key::ENTER) && told(&mut f).is_empty(), "no rows yet");
        for i in 0..20 { f.row("a", "m", line(&i.to_string(), if i == 1 { "x" } else { "" })).unwrap(); }
        for k in [key::ENTER, key::RIGHT, key::DOWN, key::LEFT, key::UP, key::UP, key::ENTER] { assert!(f.key(k)); }
        assert_eq!(told(&mut f), ["a ui.row m 0 0", "a ui.row m 1 -1", "a ui.row m 19 0"]);
        assert_eq!((f.menus[0].at, f.menus[0].top), (19, 20 - SEEN));
        assert!(!f.key(key::W), "driving goes on");
        // the third row that is seen
        f.point([f.wide - RIGHT - 20., TOP + HEAD + 2.5 * STEP], true);
        assert_eq!(told(&mut f), [format!("a ui.row m {} 0", 20 - SEEN + 2)]);
        f.point([10., 10.], true);
        assert!(f.key(key::ESC) && !f.takes());
        assert_eq!(told(&mut f), ["a ui.closed m"]);
    }
    #[test]
    fn buttons_need_the_hold_and_are_told_to_their_own_script() {
        let mut f = Forms::default();
        for (k, x) in [("a", 0.), ("b", 200.)] { f.piece(k, "go".into(), [x, 0., 100., 30.], Kind::Button("Go".into())).unwrap(); }
        f.point([50., 10.], true);
        assert!(!f.takes() && told(&mut f).is_empty());
        f.hold("b", true);
        f.point([50., 10.], true);
        f.point([250., 10.], true);
        assert!(f.key(key::DOWN) && f.key(key::ENTER) && f.key(key::ESC) && !f.takes());
        assert_eq!(told(&mut f), ["b ui.over go", "b ui.button go", "b ui.button go", "b ui.closed "]);
    }
    #[test]
    fn an_object_of_a_page_is_a_button_where_it_is_seen() {
        let mut f = Forms::default();
        f.piece("a", "t".into(), [0.; 4], Kind::Touch("page".into(), "o".into())).unwrap();
        f.hold("a", true);
        assert!(!f.takes(), "nobody knows yet where it is: the keys are the player's");
        f.follow(|k, p, o| ((k, p, o) == ("a", "page", "o")).then_some([300., 40., 50., 20.]));
        f.point([310., 50.], true);
        f.point([0., 50.], true);
        assert_eq!(told(&mut f), ["a ui.over t", "a ui.button t", "a ui.over "]);
        f.follow(|_, _, _| None);
        assert!(!f.takes() && !f.key(key::DOWN));
    }
    #[test]
    fn there_is_an_end_to_everything_and_a_name_takes_its_parts_along() {
        let mut f = Forms::default();
        for i in 0..PIECES { f.piece("a", format!("p.{i}"), [0.; 4], Kind::Panel).unwrap(); }
        assert!(f.piece("a", "more".into(), [0.; 4], Kind::Panel).is_err());
        f.piece("a", "p.3".into(), [1.; 4], Kind::Bar(0.5)).unwrap();
        f.piece("b", "p.1".into(), [0.; 4], Kind::Panel).unwrap();
        for i in 0..MENUS { f.menu("a", format!("m{i}"), String::new()).unwrap(); }
        assert!(f.menu("a", "more".into(), String::new()).is_err() && f.menu("b", "m".into(), String::new()).is_ok());
        for i in 0..ROWS { f.row("a", "m0", line(&i.to_string(), "")).unwrap(); }
        assert!(f.row("a", "m0", line("more", "")).is_err() && f.row("a", "none", line("x", "")).is_err());
        f.away("a", "p.1");
        assert_eq!(f.pieces.len(), PIECES, "p.1 of a, not p.10 and not that of b");
        f.away("a", "p");
        assert_eq!(f.pieces.len(), 1);
        f.hold("a", true);
        f.off("a");
        assert!(f.pieces.len() == 1 && f.menus.len() == 1);
    }
}
