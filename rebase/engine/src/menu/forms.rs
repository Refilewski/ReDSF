//! Draws what scripts of mods have on the screen (modding/forms.rs), in the look of the Modern menu, and keeps their pictures
use super::*;
use crate::modding::forms::{Form, Forms, Kind, HEAD, PICTURES, SEEN, STEP};
use std::io::Read;

const DARK: [f32; 4] = [0.02, 0.022, 0.03, 0.72];
/// A picture of a mod: bytes of the file, and its longer side
const BYTES: u64 = 4 << 20;
const SIDE: usize = 1024;

/// `ui/NAME.png` of a mod. Its size is looked at before it is unpacked
fn read(dir: &std::path::Path, name: &str) -> Result<dsf::png::Image, String> {
    let plain = name.strip_suffix(".png").is_some_and(|n| !n.is_empty() && n.len() <= 60 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    if !plain {
        return Err(format!("{name}: a picture is the name of a .png in the folder ui, of letters, digits, - and _"));
    }
    let mut b = vec![];
    std::fs::File::open(dir.join("ui").join(name)).and_then(|f| f.take(BYTES + 1).read_to_end(&mut b)).map_err(|e| format!("ui/{name}: {e}"))?;
    let side = |o: usize| b.get(o..o + 4).map_or(0, |v| u32::from_be_bytes([v[0], v[1], v[2], v[3]]) as usize);
    let (w, h) = (side(16), side(20));
    if b.len() as u64 > BYTES || !(1..=SIDE).contains(&w) || !(1..=SIDE).contains(&h) {
        return Err(format!("ui/{name}: a PNG of at most {SIDE} x {SIDE} and {} MB is needed", BYTES >> 20));
    }
    dsf::png::read(&b).map_err(|e| format!("ui/{name}: {e}"))
}

impl Pen<'_> {
    fn form(&self, f: &Form) {
        let [x, y, w, h] = f.place(self.screen[0] as f64 / self.k);
        self.slab(x, y, w, h, h / 12., [DARK[0], DARK[1], DARK[2], 0.86]);
        self.slab(x - 6., y, 4., h, h / 12., GOLD);
        self.text(&f.title.to_uppercase(), x + 24., y + 32., 20., w - 50., GOLD);
        for (i, l) in f.lines.iter().enumerate().skip(f.top).take(SEEN) {
            let (top, here) = (y + HEAD + (i - f.top) as f64 * STEP, i == f.at);
            if here {
                self.slab(x + 10., top, w - 22., STEP - 2., 4., GOLD);
            }
            let ink = if here { [0.05, 0.05, 0.06, 1.] } else { white(0.92) };
            let value = if l.value.is_empty() { 0. } else { self.wide(&l.value, 13.).min(130.) };
            self.text(&l.words, x + 24., top + 19., 13., w - 62. - value, ink);
            if value > 0. {
                self.text(&l.value, x + w - 32. - value, top + 19., 13., 130.01, ink);
                if here {
                    self.arrow(x + w - 44. - value, top + 13., -0.7, ink);
                    self.arrow(x + w - 28., top + 13., 0.7, ink);
                }
            }
        }
        // there is more above or below
        for (more, at) in [(f.top > 0, y + HEAD - 5.), (f.top + SEEN < f.lines.len(), y + h - 7.)] {
            if more {
                self.slab(x + w / 2. - 14., at, 28., 2.5, 0., white(0.6));
            }
        }
    }
}
impl Menu {
    /// A picture of a mod goes to the card, once
    pub fn print(&mut self, key: &str, dir: &std::path::Path, name: &str) -> Result<(), String> {
        let k = (key.to_string(), name.to_string());
        if self.prints.contains_key(&k) {
            return Ok(());
        }
        if self.prints.keys().filter(|p| p.0 == key).count() >= PICTURES {
            return Err(format!("more than {PICTURES} pictures"));
        }
        let p = read(dir, name)?;
        self.prints.insert(k, Image::picture(p.w, p.h, &premultiplied(&p.px), RGBA8, true)?);
        Ok(())
    }
    pub fn no_prints(&mut self, key: &str) {
        self.prints.retain(|k, _| k.0 != key);
    }
    pub fn draw_forms(&self, letters: &Font, size: (i32, i32), f: &Forms) {
        let p = self.pen(letters, size);
        for q in &f.pieces {
            let [x, y, w, h] = q.at;
            match &q.kind {
                Kind::Panel => {
                    p.slab(x, y, w, h, 0., q.colour.unwrap_or(DARK));
                    p.slab(x, y, 3., h, 0., GOLD);
                }
                Kind::Text(tall, t) => p.text(t, x, y, *tall, 1e4, q.colour.unwrap_or(white(0.95))),
                Kind::Bar(much) => {
                    p.slab(x, y, w, h, 0., white(0.18));
                    p.slab(x, y, w * much, h, 0., q.colour.unwrap_or(GOLD));
                }
                Kind::Picture(n) => {
                    if let Some(i) = self.prints.get(&(q.key.clone(), n.clone())) {
                        p.put(i.tex, [x, y], [w, 0., 0., h], [0., 0., 1., 1.], q.colour.unwrap_or(white(1.)));
                    }
                }
                Kind::Area | Kind::Touch(..) => {}
                Kind::Button(t) => {
                    let lit = f.lit(q);
                    p.slab(x, y, w, h, 0., if lit { GOLD } else { q.colour.unwrap_or([0.16, 0.17, 0.2, 0.9]) });
                    let tall = (h * 0.42).min(20.);
                    let wide = p.wide(t, tall).min((w - 12.).max(1.));
                    p.text(t, x + (w - wide) / 2., y + (h + tall) / 2., tall, wide + 0.01, if lit { [0.05, 0.05, 0.06, 1.] } else { white(0.95) });
                }
            }
        }
        if let Some(m) = f.menus.last() {
            p.form(m);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_picture_stays_in_its_folder_and_is_not_too_large() {
        let d = std::env::temp_dir().join(format!("dsf-ui-{}", std::process::id()));
        std::fs::create_dir_all(d.join("ui")).unwrap();
        let png = dsf::png::write(&dsf::png::Image { w: 2, h: 1, px: vec![255, 0, 0, 255, 0, 0, 255, 255] });
        for n in ["a.png", "../a.png"] { std::fs::write(d.join("ui").join(n), &png).unwrap(); }
        let mut huge = png.clone();
        huge[16..20].copy_from_slice(&9000u32.to_be_bytes());
        std::fs::write(d.join("ui/huge.png"), huge).unwrap();
        let all = ["a.png", "../a.png", "..\\a.png", "C:a.png", "none.png", "huge.png", ".png"].map(|n| super::read(&d, n).is_ok());
        let _ = std::fs::remove_dir_all(d);
        assert_eq!(all, [true, false, false, false, false, false, false]);
    }
}
