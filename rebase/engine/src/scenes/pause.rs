//! PC single-player pause. Read the page's buttons, scene bindings and the layout branch of
//! its Start Main Scene action. See feedbacksystemmenusmaster.lua, setPauseMenu, for layout 3
//! in free driving. No script is executed and there are no coordinates in the player.
use super::*;

struct Button {
    name: String,
    object: String,
    place: V2,
    area: Option<usize>,
}
pub(super) struct Layer { pub(super) stage: Stage, sheet: Sheet, pub(super) fps: f64 }
impl Layer {
    pub(super) fn new(book: &Book, name: &str) -> Res<Self> {
        let (_, fps) = book.block.binding(book.address(name)?, "Main")?;
        let page = book.page(name)?;
        if !page.scenes.contains_key("Main") { return Err(format!("no Main on {name}")); }
        let mut stage = Stage::new(page);
        stage.play("Main");
        Ok(Self { stage, sheet: Sheet::default(), fps })
    }
    pub(super) fn ready(&mut self) -> Res<()> {
        self.sheet = self.stage.sheet();
        self.stage.ready(&self.sheet)
    }
    pub(super) fn draw(&self, w: i32, h: i32) { self.stage.draw(&self.sheet, w, h); }
    /// The picture behind a menu: no city beside it in a window that is wider or higher than 16:9
    pub(super) fn cover(&self, w: i32, h: i32) { self.stage.draw_as(&self.sheet, w, h, unit(w, h, true)); }
}

impl Block {
    fn variable(&self, name: &str) -> Res<usize> {
        let list = self.need(self.root + 0x6c)?;
        let values = self.need(self.root + 0x68)?;
        let i = (0..self.u(self.root + 0x64) as usize)
            .find(|i| self.text(self.ptr(list + i * 20)) == name)
            .ok_or_else(|| format!("no variable {name}"))?;
        Ok(values + 4 * i)
    }
    fn binding(&self, page: usize, event: &str) -> Res<(String, f64)> {
        let list = self.need(page + 0xb4)?;
        for i in 0..self.u(page + 0x5c) as usize {
            let item = self.need(list + 4 * i)?;
            if self.text(self.ptr(item)) == event {
                let play = self.need(item + 16)?;
                let scene = self.need(play + 24)?;
                let fps = self.f(play + 16);
                if !(0.0..=240.).contains(&fps) || fps == 0. { break; }
                return Ok((self.text(self.ptr(scene)), fps));
            }
        }
        Err(format!("no binding for {event}"))
    }
    // A type 7 constant on these pages reasserts the object's own resource. Do not silently
    // use the wrong text or image if a different edition changes the binding.
    fn check_names(&self, page: usize) -> Res<usize> {
        let mut count = 0;
        for sc in self.chain(self.ptr(self.need(page + 0xc4)? + 12), 0x28) {
            for member in self.chain(self.ptr(sc + 0x40), 12) {
                let object = self.need(member + 4)?;
                for t in self.chain(self.ptr(member + 8), 20) {
                    if self.u(t + 16) != 7 { continue; }
                    let offset = match self.u(t + 12) { 37 => 0xbc, 38 => 0xc0, _ => continue };
                    let node = self.need(object + offset)?;
                    if self.ptr(t + 4).is_some() || self.text(self.ptr(t + 8)) != self.text(self.ptr(node + 4)) {
                        return Err(format!("unsupported resource change on {}", self.text(self.ptr(object + 4))));
                    }
                    count += 1;
                }
            }
        }
        Ok(count)
    }
    // In v173 each expression is a vector of 16-byte tokens. Recognise only the two literal
    // calls used for layout. Skip everything else, including calls with side effects.
    fn layout(&self, page: usize, layout: u32) -> Res<(HashMap<String, V2>, HashSet<String>)> {
        let variable = self.variable("ButtonListLayout")?;
        let actions = self.need(page + 0xb0)?;
        let start = self.chain(self.ptr(actions + 8), 0x3c).into_iter()
            .find(|&a| self.text(self.ptr(a)) == "start").ok_or("no pause start action")?;
        let head = self.need(start + 0x34)?;
        let mut branch = None;
        for item in self.chain(self.ptr(head), 4) {
            if self.kind(item) != "CExpressionItemIf" { continue; }
            let e = self.need(item + 12)?;
            let t = self.need(e)?;
            if self.u(e + 12) == 3 && self.u(t) == 2 && self.ptr(t + 4) == Some(variable)
                && self.u(t + 16) == 1 && self.u(t + 20) == layout && self.u(t + 32) == 0 && self.u(t + 40) == 14 {
                branch = self.ptr(item + 4);
                break;
            }
        }
        let mut places = HashMap::new();
        let mut hidden = HashSet::new();
        for item in self.chain(branch, 4) {
            if self.kind(item) != "CExpressionItemStd" { break; }
            let e = self.need(item + 12)?;
            let t = self.need(e)?;
            let n = self.u(e + 12) as usize;
            if !matches!(n, 5 | 10) { continue; }
            let call = t + 16 * (n - 1);
            if self.u(call) != 10 { continue; }
            let name = self.text(self.ptr(self.need(call + 4)?));
            match (name.as_str(), n) {
                ("SetObjectVisible", 5) if self.u(t + 16) == 7 && self.u(t + 48) == 1 && self.u(t + 52) == 0 => {
                    hidden.insert(self.text(self.ptr(t + 20)));
                }
                ("UpdateObjectChannel", 10) if self.u(t) == 7 && self.u(t + 32) == 1 && self.u(t + 64) == 3
                    && self.u(t + 80) == 1 && self.u(t + 96) == 0 && self.u(t + 104) == 5
                    && self.u(t + 112) == 1 && self.u(t + 128) == 0 && self.u(t + 136) == 4 => {
                    let k = self.u(t + 36) as usize;
                    if k < 2 && self.u(t + 84) > 0 {
                        let value = self.f(t + 68) / self.u(t + 84) as f64 * self.u(t + 116) as f64;
                        places.entry(self.text(self.ptr(t + 4))).or_insert([f64::NAN; 2])[k] = value;
                    }
                }
                _ => {}
            }
        }
        if places.is_empty() || places.values().flatten().any(|v| !v.is_finite()) { return Err(format!("incomplete pause layout {layout}")); }
        Ok((places, hidden))
    }
    fn buttons(&self, page: usize, layer: &mut Layer, layout: Option<u32>) -> Res<Vec<Button>> {
        let stage = &mut layer.stage;
        let (places, hidden) = match layout { Some(n) => self.layout(page, n)?, None => Default::default() };
        for name in &hidden { stage.hide(name, true); }
        let list = self.need(page + 0x118)?;
        let mut ordered = vec![];
        for i in 0..self.u(page + 0x114) as usize {
            let b = self.need(self.need(list + 4 * i)?)?;
            let object = self.text(self.ptr(self.need(b + 12)? + 4));
            if hidden.contains(&object) { continue; }
            let name = self.text(self.ptr(b + 4));
            let index = *stage.page.names.get(&object).ok_or("no button object")?;
            let place = if layout.is_some() {
                let xy = *places.get(&object).ok_or_else(|| format!("missing button {object}"))?;
                for (k, v) in xy.iter().enumerate() { stage.channels.insert((index, k as u32), *v); }
                xy
            } else {
                let mut xy = stage.page.objects[index].place;
                for (k, v) in xy.iter_mut().enumerate() { *v = stage.value("Main", &object, k as u32).unwrap_or(*v); }
                xy
            };
            // The input rectangles are separate, fixed slots. The layout may leave holes.
            let area = stage.page.objects.iter().enumerate()
                .filter(|(_, o)| o.name.starts_with("button") && o.name.ends_with("_area"))
                .min_by(|(_, a), (_, b)| (a.place[1] - place[1]).abs().total_cmp(&(b.place[1] - place[1]).abs()))
                .map(|(i, _)| i);
            ordered.push((self.u(b + 0xbc), Button { name, object, place, area }));
        }
        ordered.sort_by_key(|(index, _)| *index);
        Ok(ordered.into_iter().map(|(_, b)| b).collect())
    }
}

struct Panel {
    back: Layer,
    front: Layer,
    buttons: Vec<Button>,
    previous: Option<usize>,
}
impl Panel {
    fn new(book: &Book, name: &str, layout: Option<u32>) -> Res<Self> {
        let s = &book.block;
        let page = book.address(name)?;
        s.check_names(page)?;
        let behind = s.text(s.ptr(page + 0x40));
        s.check_names(book.address(&behind)?)?;
        let back = Layer::new(book, &behind)?;
        let mut front = Layer::new(book, name)?;
        let buttons = s.buttons(page, &mut front, layout)?;
        if buttons.is_empty() { return Err(format!("no buttons on {name}")); }
        Ok(Self { back, front, buttons, previous: None })
    }
    fn focus(&mut self, at: usize, popup: bool) {
        if self.previous == Some(at) { return; }
        let Some(now) = self.buttons.get(at) else { return };
        let stage = &mut self.front.stage;
        if let Some(old) = self.previous {
            stage.lay("null_deselected", self.buttons[old].place);
            stage.hide("null_deselected", false);
            stage.play(if popup { "deselect" } else { "deselect_animation" });
        } else {
            stage.hide("null_deselected", true);
        }
        stage.lay("null_selected", now.place);
        for (i, b) in self.buttons.iter().enumerate() {
            let colour = if matches!(b.name.as_str(), "SendUpdate" | "Investigation") { 0.4 } else if i == at { 0. } else { 1. };
            let index = stage.page.names[&b.object];
            for channel in 59..=61 { stage.channels.insert((index, channel), colour); }
        }
        if !popup { stage.repeat("select_animation"); }
        self.previous = Some(at);
    }
    fn hit(&self, x: f64, y: f64) -> Option<usize> {
        let s = &self.front.stage;
        let mut spots = vec![None; s.page.objects.len()];
        self.buttons.iter().position(|b| {
            let i = b.area.unwrap_or_else(|| s.page.names[&b.object]);
            let spot = s.spot(i, &|i, c, base| s.channels.get(&(i, c)).copied().unwrap_or(base), &mut spots, 0);
            let m = spot.dturn;
            let v = by([x - spot.corner[0], y - spot.corner[1]], [m[0], m[2], m[1], m[3]]);
            (0..2).all(|k| v[k] >= 0. && v[k] < spot.size[k] * spot.scale[k])
        })
    }
    fn ready(&mut self) -> Res<()> { self.back.ready()?; self.front.ready() }
    fn draw(&self, w: i32, h: i32) { self.back.cover(w, h); self.front.draw(w, h); }
}

/// Owns the root and its quit confirmation. The caller keeps selection and dispatches game actions.
pub struct Pause {
    root: Panel,
    popup: Panel,
    cursor: Layer,
    incoming: [String; 2],
    entering: Option<usize>,
    initial: usize,
    confirm: bool,
    /// ButtonListLayout: which buttons the page has, by what is being played
    pub layout: u32,
}
/// What setPauseMenu chooses: free driving, a mission of the first chapter, an activity, a dare
pub const FREE: u32 = 3;
pub const STORY: u32 = 1;
pub const ACTIVITY: u32 = 4;
pub const DARE: u32 = 5;
impl Pause {
    pub fn read(game: &Path, layout: u32) -> Res<Self> {
        guarded("pause menu", || {
            let book = Book::open(game, "SinglePlayer", "Pause")?;
            let s = &book.block;
            let page = book.address("PauseMenu")?;
            let mut root = Panel::new(&book, "PauseMenu", Some(layout))?;
            // willpowerVisible is 0 in the first chapter
            if layout == STORY {
                for n in ["willpower", "credits_back", "credits_bank", "Text.PauseMenu_Willpower"] { root.front.stage.hide(n, true); }
            }
            let popup = Panel::new(&book, "PauseMenu_PopUp", None)?;
            let cursor = Layer::new(&book, &s.text(s.ptr(page + 0x50)))?;
            let mouse = &cursor.stage.page;
            let sprite = *mouse.names.get("Spr.PC_mouse").ok_or("no PC mouse sprite")?;
            if !matches!(&mouse.objects[sprite].what, What::Picture { uid: Some(u), .. } if mouse.pictures.contains_key(u)) {
                return Err("missing PC mouse texture".into());
            }
            // Seen in the running game on 2026-12-31, in Shift and in a car, also when it was left on another row.
            // The page's own homePageButtonIndex says Options, but the program does not start there.
            let initial = root.buttons.iter().position(|b| b.name == "Map").ok_or("no pause home button")?;
            if !root.buttons.iter().any(|b| b.name == "Resume") || !popup.buttons.iter().any(|b| b.name == "default") {
                return Err("unrecognised pause buttons".into());
            }
            let incoming = [s.binding(page, "InOK")?.0, s.binding(page, "InCancel")?.0];
            let stage = &root.front.stage;
            if !incoming.iter().map(String::as_str).chain(["select_animation", "deselect_animation"]).all(|n| stage.has(n)) {
                return Err("missing pause animation".into());
            }
            Ok(Self { root, popup, cursor, incoming, entering: None, initial, confirm: false, layout })
        })
    }
    pub fn initial(&self) -> usize { self.initial }
    pub fn open(&mut self, returning: bool) {
        let s = &mut self.root.front.stage;
        s.on.clear();
        self.confirm = false;
        self.root.previous = None;
        self.entering = Some(returning as usize);
        s.play(&self.incoming[returning as usize]);
    }
    pub fn confirm(&mut self, on: bool) {
        if on {
            if let Some(quit) = self.root.buttons.iter().position(|b| b.name == "QuitToMainMenu") {
                if self.entering.is_some() { self.still(quit, 0); }
                self.root.focus(quit, false);
            }
            self.popup.previous = None;
            self.popup.back.stage.play("Main");
            self.popup.front.stage.on.clear();
            self.popup.front.stage.play("Main");
        }
        self.confirm = on;
    }
    /// --menu captures use zero dt, even while warming the renderer.
    pub fn still(&mut self, at: usize, money: u32) {
        let s = &self.root.front.stage;
        let intro = self.entering.map_or(0., |k| s.page.scenes[&self.incoming[k]].last);
        let last = s.page.scenes["Main"].last;
        self.advance((intro + last) / self.root.front.fps, at, money);
    }
    fn panel(&self) -> &Panel { if self.confirm { &self.popup } else { &self.root } }
    pub fn rows(&self) -> impl Iterator<Item = (&str, &str)> {
        let panel = self.panel();
        let p = &panel.front.stage.page;
        panel.buttons.iter().map(|b| {
            let label = match &p.objects[p.names[&b.object]].what { What::Words { text, .. } => text.as_str(), _ => "" };
            (b.name.as_str(), label)
        })
    }
    pub fn hit(&self, x: f64, y: f64) -> Option<usize> { self.panel().hit(x, y) }
    pub fn speak(&mut self, words: &HashMap<u32, String>) {
        for p in [&mut self.root, &mut self.popup] { p.front.stage.speak(words); }
    }
    // Carry fractional frames into Main. dt is wall time, independent of the paused simulation.
    fn advance(&mut self, seconds: f64, at: usize, money: u32) {
        let root = &mut self.root;
        root.back.stage.step(seconds * root.back.fps / 60.);
        let mut frames = seconds * root.front.fps;
        root.front.stage.say("credits_bank", &crate::progress::money(money).replace('\u{a0}', ","));
        if let Some(k) = self.entering {
            let stage = &mut root.front.stage;
            let name = &self.incoming[k];
            let frame = stage.on.iter().find(|o| &o.name == name).map_or(0., |o| o.frame);
            let left = stage.page.scenes[name].last - frame;
            if frames < left { stage.step(frames / 60.); return; }
            frames -= left;
            stage.stop(name);
            self.entering = None;
            stage.play("Main");
        }
        if !self.confirm { root.focus(at, false); }
        root.front.stage.step(frames / 60.);
        if self.confirm {
            self.popup.focus(at, true);
            self.popup.back.stage.step(seconds * self.popup.back.fps / 60.);
            self.popup.front.stage.step(seconds * self.popup.front.fps / 60.);
        }
    }
    fn point(&mut self, point: Option<V2>) {
        let cursor = &mut self.cursor.stage;
        cursor.hide("Spr.PC_mouse", point.is_none());
        if let Some([x, y]) = point { cursor.lay("Spr.PC_mouse", [x / WIDE, y / TALL]); }
    }
    pub fn ready(&mut self, seconds: f64, at: usize, money: u32, point: Option<V2>) -> Res<()> {
        self.advance(seconds, at, money);
        self.point(point);
        self.cursor.ready()?;
        self.root.ready()?;
        if self.confirm { self.popup.ready()?; }
        Ok(())
    }
    pub fn draw(&self, w: i32, h: i32) {
        self.root.draw(w, h);
        if self.confirm { self.popup.draw(w, h); }
        self.cursor.draw(w, h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_bindings() {
        let Ok(game) = crate::data::need_game() else { return };
        let book = Book::open(&game, "SinglePlayer", "Pause").unwrap();
        let s = &book.block;
        let p = book.address("PauseMenu").unwrap();
        assert_eq!(s.check_names(p).unwrap(), 10);
        assert_eq!(s.binding(p, "InOK").unwrap(), ("intro".into(), 60.));
        assert_eq!(s.binding(p, "InCancel").unwrap(), ("in_canel".into(), 60.));
        assert_eq!(s.binding(p, "Pause_Transition").unwrap(), ("Pause_Transition".into(), 60.));
        for (i, count) in [6, 8, 7, 9, 9, 8, 7].into_iter().enumerate() {
            let panel = Panel::new(&book, "PauseMenu", Some(i as u32 + 1)).unwrap();
            assert_eq!(panel.buttons.len(), count);
            assert!(panel.buttons.windows(2).all(|a| a[0].place[1] < a[1].place[1]));
        }
        assert!(s.layout(p, 0).is_err());
        let mut stage = Stage::new(book.page("PauseMenu").unwrap());
        // The extra transition exists, gated by screen_test. It is not the normal entrance.
        assert_eq!(s.u(s.variable("screen_test").unwrap()), 2);
        stage.play("Pause_Transition");
        stage.step(20. / 60.);
        assert_eq!(stage.value("Pause_Transition", "Spr.WhiteSquare", 58), Some(1.));
        stage.step(30. / 60.);
        assert_eq!(stage.value("Pause_Transition", "Spr.WhiteSquare", 58), Some(0.));
    }

    #[test]
    fn pause_playback() {
        let Ok(game) = crate::data::need_game() else { return };
        let names = |n| Pause::read(&game, n).unwrap().rows().map(|r| r.0.to_string()).collect::<Vec<_>>();
        for (n, more) in [(STORY, &[][..]), (ACTIVITY, &["RestartMission", "QuitMission"]), (DARE, &["RestartMission", "QuitMission"])] {
            let all = names(n);
            assert_eq!(all.iter().filter(|n| matches!(n.as_str(), "RestartMission" | "QuitMission")).collect::<Vec<_>>(), more);
            assert_eq!(Pause::read(&game, n).unwrap().initial(), (n != STORY) as usize, "Map is chosen first");
        }
        let mut p = Pause::read(&game, FREE).unwrap();
        assert_eq!(p.rows().map(|r| r.0).collect::<Vec<_>>(),
            ["Investigation", "Map", "Resume", "Replays", "SendUpdate", "Options", "QuitToMainMenu"]);
        assert_eq!(p.initial(), 1);
        assert_eq!(p.hit(330., 390.), Some(2));
        assert_eq!(p.hit(800., 400.), None);
        for (i, b) in p.root.buttons.iter().enumerate() {
            let area = &p.root.front.stage.page.objects[b.area.unwrap()];
            assert_eq!(p.hit(area.place[0] * WIDE, area.place[1] * TALL), Some(i));
        }
        p.point(None);
        assert!(p.cursor.stage.sheet().draws.is_empty());
        p.point(Some([400., 300.]));
        let pointer = p.cursor.stage.sheet();
        assert_eq!(pointer.corners.len(), 6);
        // Texture is 32 x 64. Its anchor in the PC page is 9 x 16.
        assert!((pointer.corners[0][0] - 391.).abs() < 0.001);
        assert!((pointer.corners[0][1] - 284.).abs() < 0.001);
        p.open(false);
        p.advance(4. / 60., 2, 1234567);
        let stage = &p.root.front.stage;
        assert_eq!(stage.value("intro", "Cell_Plate_head", 58), Some(1.));
        assert!(!stage.sheet().draws.is_empty());
        assert_eq!(stage.said[&stage.page.names["credits_bank"]], "1,234,567");
        p.advance(16. / 60., 2, 1234567);
        let stage = &p.root.front.stage;
        assert!(!stage.plays("intro") && stage.plays("Main"));
        let a = stage.value("Main", "Text.PauseMenu_Resume", 58).unwrap();
        assert!((a - 0.5).abs() < 0.001, "halfway alpha {a}");
        let at = stage.page.names["Text.PauseMenu_Resume"];
        assert!((stage.channels[&(at, 1)] * TALL - 387.).abs() < 0.001);
        assert!(stage.hidden.contains(&stage.page.names["Text.PauseMenu_RestartMission"]));
        assert_eq!(stage.channels[&(at, 59)], 0.);
        p.advance(0.1, 3, 0);
        let stage = &p.root.front.stage;
        assert_eq!(stage.channels[&(at, 59)], 1.);
        assert_eq!(stage.page.objects[stage.page.names["null_deselected"]].place, p.root.buttons[2].place);
        assert_eq!(stage.page.objects[stage.page.names["null_selected"]].place, p.root.buttons[3].place);
        p.advance(1., 3, 0);
        let stage = &p.root.front.stage;
        assert_eq!(stage.value("deselect_animation", "Msh.main_menu_panel (2)", 58), Some(0.));
        assert!(stage.value("select_animation", "Msh.main_menu_panel", 58).unwrap() > 0.95);
        for layer in [&p.root.back, &p.root.front] {
            let sheet = layer.stage.sheet();
            assert!(!sheet.draws.is_empty());
            assert!(sheet.corners.iter().flatten().all(|n| n.is_finite()));
            assert!(sheet.draws.iter().filter_map(|d| d.uid).all(|u| layer.stage.page.pictures.contains_key(&u)));
        }
        p.confirm(true);
        assert_eq!(p.rows().nth(1).unwrap().0, "default");
        p.advance(0.6, 1, 0);
        assert!(!p.popup.front.stage.sheet().draws.is_empty());
        assert!(!p.popup.back.stage.sheet().draws.is_empty());
        assert!((p.popup.back.stage.value("Main", "Spr.Spr_white", 58).unwrap() - 215. / 255.).abs() < 0.0001);
        p.confirm(false);
        p.confirm(true);
        assert!(p.popup.back.stage.sheet().draws.is_empty());
        p.confirm(false);
        p.open(true);
        p.advance(15. / 60., 2, 0);
        assert!(p.root.front.stage.plays("in_canel"));
        p.advance(0.5 / 60., 2, 0);
        assert!(p.root.front.stage.plays("Main"));
        p.open(false);
        p.still(2, 0);
        assert_eq!(p.root.front.stage.value("Main", "Text.PC_Settings", 58), Some(1.));
        p.speak(&[(216841, "test".into())].into_iter().collect());
        assert_eq!(p.rows().nth(2).unwrap().1, "test");
    }
}
