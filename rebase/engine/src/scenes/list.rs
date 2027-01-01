//! Any list of settings in the look of the original: the page on which the PC game shows its keys
//! (PC_Settings_Keyboard_List), with the arrows and the check box of its page for the picture.
//! The game has eight rows there and so has this. What stands in them is ReDSF's own.
use super::pause::Layer;
use super::*;

const SLOTS: usize = 8;
/// Every row of the game's page leans by this much, radians
const LEAN: f64 = 0.10472;
/// Behind the end of a name, in units of a screen 1280 wide: the check box or the left arrow, a value alone, a value behind an arrow
const BOX: f64 = 30.;
const VALUE: f64 = 44.;
const AFTER: f64 = 52.;
const NAME_ROOM: f64 = 470.;
const VALUE_ROOM: f64 = 560.;
const YELLOW: [f64; 3] = [246. / 255., 195. / 255., 14. / 255.];

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Line { pub name: String, pub value: String, pub head: bool, pub info: bool, pub dim: bool, pub sides: bool, pub on: Option<bool> }
impl Line {
    fn still(&self) -> bool { self.head || self.info }
    fn gap(&self) -> bool { self.head && self.name.is_empty() }
}
/// What stands around the rows. page: another one begins at its top. shade: the city behind it is seen, so much darker; None: the game's own picture of a car
#[derive(Clone, Default)]
pub struct Around { pub page: String, pub title: String, pub above: String, pub tip: String, pub back: bool, pub shade: Option<f64> }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit { Row(usize), Less(usize), More(usize), Back, Up, Down }

/// Which rows are seen: numbers of rows without the gaps, the first one of them
#[derive(Default)]
struct Window { page: String, rows: Vec<usize>, first: usize, at: usize }
impl Window {
    fn last(&self) -> usize { self.rows.len().saturating_sub(SLOTS) }
    fn slot(&self, at: usize) -> Option<usize> {
        self.rows.iter().position(|r| *r == at)?.checked_sub(self.first).filter(|s| *s < SLOTS)
    }
    /// Brings the choice into view, with the title or the text right above it, or below the last one
    fn show(&mut self, lines: &[Line], at: usize) {
        let Some(i) = self.rows.iter().position(|r| *r == at) else { return };
        let still = |k: usize| lines[self.rows[k]].still();
        let mut top = i;
        while top > 0 && still(top - 1) && i - (top - 1) < SLOTS { top -= 1; }
        let mut end = i;
        while end + 1 < self.rows.len() && still(end + 1) { end += 1; }
        if end + 1 < self.rows.len() { end = i; }
        self.first = self.first.max((end + 1).saturating_sub(SLOTS)).min(top).min(self.last());
    }
    fn sync(&mut self, page: &str, lines: &[Line], at: usize) {
        self.rows = (0..lines.len()).filter(|i| !lines[*i].gap()).collect();
        if self.page != page {
            (self.page, self.first, self.at) = (page.into(), 0, at);
            // a page that begins with more to read than fits is read from its beginning
            let i = self.rows.iter().position(|r| *r == at).unwrap_or(0);
            if i < SLOTS || !self.rows[..i].iter().all(|r| lines[*r].still()) { self.show(lines, at); }
        } else if self.at != at {
            self.at = at;
            self.show(lines, at);
        }
        self.first = self.first.min(self.last());
    }
    fn scroll(&mut self, by: i32) { self.first = (self.first as i32 + by).clamp(0, self.last() as i32) as usize; }
}

fn slot_name(kind: &str, slot: usize) -> String { format!("Text.BonusContent{kind}Field{}", slot + 1) }

pub struct List { back: Layer, front: Layer, cursor: Layer, window: Window, lit: Option<usize>, sides: [bool; SLOTS], /* the game's picture behind its menu is drawn */ covered: bool }
impl List {
    pub fn read(game: &Path) -> Res<Self> {
        guarded("the list of the original menu", || {
            let book = Book::open(game, "SinglePlayer", "Pause")?;
            let mut front = Layer::new(&book, "PC_Settings_Keyboard_List")?;
            let extra = book.page("PC_Settings_Video")?;
            for slot in 0..SLOTS {
                for (from, to) in [("arrow_ScreenRes_Left", "less"), ("arrow_ScreenRes_Right", "more"), ("Msh.PC_CheckOff", "off"), ("Msh.PC_CheckOn", "on")] {
                    front.stage.borrow(&extra, from, &format!("{to}{slot}"))?;
                }
                // the values in the size of the names, as on the game's page for the picture
                let page = &mut front.stage.page;
                let of = |page: &Page, n: &str| page.names.get(n).and_then(|i| match page.objects[*i].what { What::Words { scale, .. } => Some((*i, scale)), _ => None });
                if let (Some((_, name)), Some((i, _))) = (of(page, &slot_name("Title", slot)), of(page, &slot_name("Description", slot))) {
                    if let What::Words { scale, .. } = &mut page.objects[i].what { *scale = name; }
                }
                for name in [slot_name("Title", slot), slot_name("Description", slot)] {
                    if !front.stage.page.names.contains_key(&name) { return Err(format!("no {name}")); }
                }
            }
            for name in ["Keyboard_Title2", "Text.PC_Keyboard", "Text.PC_Back", "Text.PC_ControlBinding", "Keyboard_UpArrow", "Keyboard_DownArrow", "backButton_area", "black"] {
                if !front.stage.page.names.contains_key(name) { return Err(format!("no {name}")); }
            }
            front.stage.hide("Text.PC_ResetToDefault", true);
            Ok(List { back: Layer::new(&book, "grain_and_scratches")?, front, cursor: Layer::new(&book, "PC_mouse_cursor")?, window: Window::default(), lit: None, sides: [false; SLOTS], covered: true })
        })
    }
    pub fn speak(&mut self, words: &HashMap<u32, String>) { self.front.stage.speak(words); }
    pub fn sync(&mut self, page: &str, lines: &[Line], at: usize) { self.window.sync(page, lines, at); }
    pub fn scroll(&mut self, by: i32) { self.window.scroll(by); }
    /// Chosen with the mouse: the list does not move under it
    pub fn pointed(&mut self, page: &str, at: usize) { if self.window.page == page { self.window.at = at; } }
    pub fn seen(&self, at: usize) -> bool { self.window.slot(at).is_some() }
    /// Can the list still move that way
    pub fn more(&self, by: i32) -> bool { if by < 0 { self.window.first > 0 } else { self.window.first < self.window.last() } }

    /// Where the name in this slot ends
    fn end(&self, slot: usize) -> V2 {
        let page = &self.front.stage.page;
        let p = page.objects[page.names[&slot_name("Title", slot)]].place;
        [p[0] * WIDE, p[1] * TALL]
    }
    /// A text of a row: no wider than its room, it gets smaller instead. Returns how wide it is
    fn write(&mut self, object: &str, text: &str, room: f64, colour: [f64; 3], alpha: f64) -> f64 {
        let stage = &mut self.front.stage;
        let i = stage.page.names[object];
        stage.said.insert(i, text.into());
        for c in [107, 108] { stage.channels.remove(&(i, c)); }
        let wide = stage.wide(i);
        let k = (room / wide.max(1.)).min(1.);
        if k < 1. {
            if let What::Words { scale, .. } = stage.page.objects[i].what {
                for (n, c) in [107, 108].into_iter().enumerate() { stage.channels.insert((i, c), scale[n] * k); }
            }
        }
        for (c, v) in [(57, 5.), (58, alpha), (59, colour[0]), (60, colour[1]), (61, colour[2])] { stage.channels.insert((i, c), v); }
        stage.hide(object, text.is_empty());
        wide * k
    }
    fn fill(&mut self, a: &Around, lines: &[Line], at: usize, size: (i32, i32)) {
        let lit = self.window.slot(at).filter(|_| lines.get(at).is_some_and(|l| !l.still()));
        self.covered = a.shade.is_none();
        for slot in 0..SLOTS {
            let line = self.window.rows.get(self.window.first + slot).map(|r| lines[*r].clone()).unwrap_or_default();
            let ink = if lit == Some(slot) { [if line.dim { 0.45 } else { 0. }; 3] } else if line.dim { [0.4; 3] } else { [1.; 3] };
            self.write(&slot_name("Title", slot), &line.name.to_uppercase(), NAME_ROOM, if line.head { YELLOW } else { ink }, if line.info { 0.75 } else { 1. });
            let sides = line.sides && line.on.is_none();
            let from = if sides { AFTER } else { VALUE };
            let value = if line.on.is_some() { String::new() } else { line.value.to_uppercase() };
            let object = slot_name("Description", slot);
            let wide = self.write(&object, &value, VALUE_ROOM, if line.dim { [0.4; 3] } else { YELLOW }, 1.);
            let end = self.end(slot);
            let along = |d: f64| [(end[0] + d * LEAN.cos()) / WIDE, (end[1] - d * LEAN.sin()) / TALL];
            let stage = &mut self.front.stage;
            let i = stage.page.names[&object];
            stage.channels.insert((i, 0), from / WIDE);
            self.sides[slot] = sides;
            for (name, d, seen) in [("less", BOX, sides), ("more", from + wide + 22., sides), ("off", BOX, line.on.is_some()), ("on", BOX, line.on == Some(true))] {
                let name = format!("{name}{slot}");
                stage.lay(&name, along(d));
                stage.hide(&name, !seen);
            }
        }
        self.write("Keyboard_Title2", &a.title.to_uppercase(), 500., [1.; 3], 1.);
        self.write("Text.PC_Keyboard", &a.above.to_uppercase(), 480., [1.; 3], 1.);
        self.write("Text.PC_Back", &crate::lang::say("Back").to_uppercase(), 110., [1.; 3], 1.);
        self.write("Text.PC_ControlBinding", &a.tip, 600., [1.; 3], 1.);
        let (up, down) = (self.more(-1), self.more(1));
        // the way in of the page makes its arrows larger and smaller, so another page plays it again
        let stage = &mut self.front.stage;
        stage.hide("Keyboard_UpArrow", !up);
        stage.hide("Keyboard_DownArrow", !down);
        stage.hide("Text.PC_Back", !a.back);
        stage.hide("Text.PC_Esc", !a.back);
        let black = stage.page.names["black"];
        match a.shade { Some(x) => { stage.channels.insert((black, 58), x); } None => { stage.channels.remove(&(black, 58)); } }
        // over the whole window, also one that is wider or higher than 16:9
        let k = (size.0 as f64 / WIDE).min(size.1 as f64 / TALL).max(f64::EPSILON);
        for (c, v) in [(2, size.0 as f64 / k / WIDE), (3, size.1 as f64 / k / TALL)] { stage.channels.insert((black, c), v); }
        if lit != self.lit {
            if let Some(old) = self.lit {
                stage.stop(&format!("button{}_select", old + 1));
                stage.play(&format!("button{}_deselect", old + 1));
            }
            if let Some(new) = lit {
                stage.stop(&format!("button{}_deselect", new + 1));
                stage.repeat(&format!("button{}_select", new + 1));
            }
            self.lit = lit;
        }
    }
    /// Once a picture, outside of drawing. point: the mouse, in units of a screen 1280 x 720
    pub fn ready(&mut self, seconds: f64, a: &Around, lines: &[Line], at: usize, size: (i32, i32), point: Option<V2>) -> Res<()> {
        self.lay(seconds, a, lines, at, size);
        let cursor = &mut self.cursor.stage;
        cursor.hide("Spr.PC_mouse", point.is_none());
        if let Some([x, y]) = point { cursor.lay("Spr.PC_mouse", [x / WIDE, y / TALL]); }
        self.back.ready()?;
        self.front.ready()?;
        self.cursor.ready()
    }
    fn lay(&mut self, seconds: f64, a: &Around, lines: &[Line], at: usize, size: (i32, i32)) {
        if self.window.page != a.page { self.front.stage.play("Main"); }
        self.window.sync(&a.page, lines, at);
        self.fill(a, lines, at, size);
        if seconds == 0. {
            // a picture for a test: past the way in
            self.front.stage.set("Main", 30.);
            if let Some(s) = self.lit { self.front.stage.set(&format!("button{}_select", s + 1), 20.); }
        }
        self.back.stage.step(seconds * self.back.fps / 60.);
        self.front.stage.step(seconds * self.front.fps / 60.);
    }
    pub fn draw(&self, w: i32, h: i32) { if self.covered { self.back.cover(w, h); } self.front.draw(w, h); self.cursor.draw(w, h); }

    /// What is under a point: a row, the arrow or the value beside it, the button, an arrow of the list
    pub fn hit(&self, x: f64, y: f64) -> Option<Hit> {
        let s = &self.front.stage;
        let seen = |name: &str| !s.hidden.contains(&s.page.names[name]);
        let near = |name: &str| { let p = s.page.objects[s.page.names[name]].place; (x - p[0] * WIDE).abs() < 24. && (y - p[1] * TALL).abs() < 14. };
        if seen("Text.PC_Back") {
            let p = s.page.objects[s.page.names["Text.PC_Back"]].place;
            let d = [x - p[0] * WIDE, y - p[1] * TALL];
            if d[0].abs() < 80. && (d[1] + d[0] * LEAN.tan()).abs() < 17. { return Some(Hit::Back); }
        }
        if near("Keyboard_UpArrow") && seen("Keyboard_UpArrow") { return Some(Hit::Up); }
        if near("Keyboard_DownArrow") && seen("Keyboard_DownArrow") { return Some(Hit::Down); }
        (0..SLOTS).find_map(|slot| {
            let row = *self.window.rows.get(self.window.first + slot)?;
            let end = self.end(slot);
            let d = [x - end[0], y - end[1]];
            if (d[1] + d[0] * LEAN.tan()).abs() >= 18. || d[0] > VALUE + VALUE_ROOM { return None; }
            Some(if !self.sides[slot] || d[0] < 12. { Hit::Row(row) } else if d[0] < AFTER - 4. { Hit::Less(row) } else { Hit::More(row) })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(name: &str) -> Line { Line { name: name.into(), ..Line::default() } }
    fn head(name: &str) -> Line { Line { head: true, ..item(name) } }

    #[test]
    fn the_choice_is_always_seen() {
        let mut lines = vec![head(""), head("One")];
        lines.extend((0..5).map(|i| item(&i.to_string())));
        lines.push(head("Two"));
        lines.extend((0..9).map(|i| item(&i.to_string())));
        lines.push(Line { info: true, ..item("the end") });
        let mut w = Window::default();
        w.sync("a", &lines, 2);
        assert_eq!((w.rows.len(), w.first), (lines.len() - 1, 0)); // the gap is gone, the title above the first choice is there
        for at in (2..17).chain((2..17).rev()).filter(|i| !lines[*i].still()) {
            w.sync("a", &lines, at);
            assert!(w.slot(at).is_some(), "{at} is not seen from {}", w.first);
        }
        assert_eq!(w.first, 0);
        w.sync("a", &lines, 16);
        assert!(w.slot(17).is_some(), "the text behind the last choice");
        w.scroll(-99);
        w.sync("a", &lines, 16);
        assert_eq!(w.first, 0); // the wheel may look elsewhere
        w.sync("b", &lines[..4], 2);
        assert_eq!((w.first, w.rows.len()), (0, 3));
    }

    #[test]
    fn a_long_text_is_read_from_its_beginning() {
        let mut lines: Vec<Line> = (0..12).map(|i| Line { info: true, ..item(&i.to_string()) }).collect();
        lines.push(item("Yes"));
        let mut w = Window::default();
        w.sync("a", &lines, 12);
        assert_eq!((w.first, w.slot(12)), (0, None));
        w.scroll(99);
        assert_eq!(w.slot(12), Some(7));
    }

    #[test]
    fn the_picture_behind_covers_the_window() {
        for (w, h) in [(1280, 720), (2560, 1080), (1024, 768), (800, 1280)] {
            let k = unit(w, h, true);
            assert!(WIDE * k >= w as f64 - 1e-6 && TALL * k >= h as f64 - 1e-6);
            assert!(unit(w, h, false) <= k);
        }
    }

    #[test]
    fn rows_of_the_game() {
        let Ok(game) = crate::data::need_game() else { return };
        let mut l = List::read(&game).unwrap();
        let mut lines: Vec<Line> = (0..12).map(|i| item(&format!("row {i}"))).collect();
        lines[1] = Line { value: "Low".into(), sides: true, ..item("Quality") };
        lines[2] = Line { on: Some(true), sides: true, ..item("V-Sync") };
        lines[3] = Line { value: "W".into(), ..item(&"Long ".repeat(60)) };
        let a = Around { page: "a".into(), title: "Graphics".into(), back: true, ..Around::default() };
        l.lay(1., &a, &lines, 1, (2560, 1080));
        let s = &l.front.stage;
        let said = |n: &str| s.said[&s.page.names[n]].clone();
        assert_eq!((said("Keyboard_Title2"), said("Text.BonusContentTitleField2"), said("Text.BonusContentDescriptionField2")), ("GRAPHICS".into(), "QUALITY".into(), "LOW".into()));
        let shown = |n: &str| !s.hidden.contains(&s.page.names[n]);
        assert!(shown("less1") && shown("more1") && !shown("on1") && shown("on2") && shown("off2") && !shown("less2") && !shown("less0"));
        assert!(!shown("Text.PC_ResetToDefault") && !shown("Keyboard_UpArrow") && shown("Keyboard_DownArrow"));
        assert!(s.plays("button2_select"));
        // black on the light bar, white elsewhere
        let red = |n: &str| s.channels[&(s.page.names[n], 59)];
        assert_eq!((red("Text.BonusContentTitleField2"), red("Text.BonusContentTitleField1")), (0., 1.));
        // a name too long for its room gets smaller, the others stay as in the game
        let long = s.page.names["Text.BonusContentTitleField4"];
        assert!((s.wide(long) - NAME_ROOM).abs() < 1.);
        assert!(!s.channels.contains_key(&(s.page.names["Text.BonusContentTitleField1"], 107)));
        // black reaches the edge of a window of 21:9
        let sheet = s.sheet();
        assert!(sheet.corners.iter().map(|c| c[0]).fold(0., f32::max) as f64 >= 2560. / 1.5 - 1.);
        assert!(sheet.corners.iter().flatten().all(|n| n.is_finite()));
        // the arrows stand on the line of their row, and the mouse finds what is drawn
        let at = |n: &str| { let p = s.page.objects[s.page.names[n]].place; (p[0] * WIDE, p[1] * TALL) };
        let hit = |n: &str| { let (x, y) = at(n); l.hit(x, y) };
        assert_eq!((hit("less1"), hit("more1"), hit("on2")), (Some(Hit::Less(1)), Some(Hit::More(1)), Some(Hit::Row(2))));
        assert_eq!((hit("Text.PC_Back"), hit("Keyboard_DownArrow"), hit("Keyboard_UpArrow")), (Some(Hit::Back), Some(Hit::Down), None));
        assert_eq!((hit("Text.BonusContentTitleField1"), l.hit(1200., 100.)), (Some(Hit::Row(0)), None));
        l.lay(0.1, &a, &lines, 11, (1280, 720));
        assert!(l.seen(11) && !l.seen(0));
        assert!(l.front.stage.plays("button8_select") && l.front.stage.plays("button2_deselect"));
    }
}
