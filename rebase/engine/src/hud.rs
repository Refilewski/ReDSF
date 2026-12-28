//! The game's HUD. From the former web version. Digits, lettering (Agency FB), make and model plates and the player's arrow come from the game files (media.rs).
//! Places, sizes and colours are measured on screenshots of the game at 1280x720 and scaled to the window.
//! The streets on the minimap come from the collision data (surface 5 = asphalt), the garages from the game's scripts. North is -z.
//! The yellow bar is the state of the car, the grey one the boost.
//! What does not move is painted once into textures; the map itself is drawn by a shader (sprite.frag).
use crate::{canvas::*, collision::{cell_key, World}, gpu::*, jobs::Jobs, math::*, media::{Font, Media}, pack::Res, spv, system};
use std::{f64::consts::{PI, TAU}, sync::{mpsc::{channel, Receiver, Sender}, Arc}};

const ROAD: i32 = 5; const SCALE: f64 = 1.75; // minimap: metres per pixel of the 1280x720 screen
const X: f64 = 135.; const Y: f64 = 69.6; const R: f64 = 88.4; const TOP: f64 = 37.5; const ME: f64 = 107.; // on its own 270 wide canvas: centre and radius, flat top, height of the player's arrow

/// A texture and its place on the screen in pixels
struct Sprite { tex: Image, x: f64, y: f64, w: f64, h: f64 }
impl Sprite { fn new(c: &Canvas, x: f64, y: f64) -> Res<Sprite> { Ok(Sprite { tex: upload(c.w, c.h, &c.bytes())?, x, y, w: c.w as f64, h: c.h as f64 }) } }
fn upload(w: usize, h: usize, px: &[u8]) -> Res<Image> { Image::picture(w, h, px, RGBA8, false) }
/// The same as in sprite.vert
/// tint: the colour a white picture gets, all 0: the picture as it is
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Push { pub tex: u32, pub k: f32, pub screen: [f32; 2], pub at: [f32; 2], pub turn: [f32; 4], pub part: [f32; 4], pub place: [f32; 2], pub front: [f32; 2], pub zoom: f32, pub wide: u32, pub tint: [f32; 4] }
pub fn put(p: &Push) { gpu().push(p); gpu().d.vkCmdDraw(gpu().cmd(), 4, 1, 0, 0); }
/// Draws pictures onto a finished picture, one at a time. map: the round map
pub fn flat(map: bool) -> Res<Pipe> { gpu().graphics(&Look { vs: spv!("sprite.vert"), fs: if map { spv!("sprite.frag.map") } else { spv!("sprite.frag") }, colours: &[RGBA8], test: false, write: false, cull: false, blend: true, strip: true, ..Look::default() }) }
/// The same picture with its colours multiplied by how much of it is there
pub fn premultiplied(px: &[u8]) -> Vec<u8> { let mut px = px.to_vec(); for p in px.chunks_exact_mut(4) { for k in 0..3 { p[k] = (p[k] as u32 * p[3] as u32 / 255) as u8; } } px }
fn f<const N: usize>(v: [f64; N]) -> [f32; N] { v.map(|x| x as f32) }

const SHEET: i32 = 2048; const TILE: usize = 512; const AROUND: f64 = 520.; // streets of the cells around the car, a pixel per metre; the sheet repeats every 2048 m
type Cell = (i32, i32);

struct Ready { size: (i32, i32), car: u32, mph: bool, panel: Sprite, digits: Vec<Sprite>, /* gears by hand, not in the game: R, N, 1 and so on */ gears: Vec<Sprite>, /* full bars of the boost and of the car's state, drawn over the empty ones on the panel as far as they go */ bars: [Sprite; 2], key: Sprite, house: Sprite, drop: Sprite, north: Sprite, /* indicators, left and right: not in the game */ turns: [Sprite; 2] }
pub struct Hud { plain: Pipe, map: Pipe, sheet: Image, tiles: [Option<Cell>; 16], world: Arc<World>, jobs: Arc<Jobs>, send: Sender<(Cell, Vec<u8>)>, back: Receiver<(Cell, Vec<u8>)>, waiting: usize, arrows: Image, ready: Option<Ready>, pub mph: bool, pub wide: bool }

/// A letter as a shape, `px` high, its middle at x and the baseline at y
fn letters(font: &str, weight: i32, sign: &str, px: f64, x: f64, y: f64) -> Path {
    let (mut at, mut out) = (0., Path::default());
    for c in sign.chars() { let (l, step) = system::letter(font, weight, c); out.0.extend(Path(l).moved([px, 0., 0., px, at, 0.]).0); at += step * px; }
    out.moved([1., 0., 0., 1., x - at / 2., y])
}
/// A key of the keyboard, 33x33
fn key(d: &mut Canvas, x: f64, y: f64, sign: &str) {
    let grey = |a: &str, b: &str| Paint::down(y, y + 33., &[(0., hex(a)), (1., hex(b))]);
    for (o, r, p) in [(0., 5., Paint::Flat(hex("#7c7c7c"))), (1., 4., grey("#f2f2f2", "#8b8b8b")), (3.5, 3., grey("#d9d9d9", "#c6c6c6"))] { d.fill(&Path::round(x + o, y + o, 33. - 2. * o, 33. - 2. * o, r), &p); }
    let px = if sign.len() > 1 { 10.5 } else { 19. }; d.fill(&letters("Arial", 700, sign, px, x + 16.5, y + 17.5 + px * 0.31), &Paint::Flat(hex("#5d5d5d")));
}

impl Hud {
    pub fn new(media: &Media, world: Arc<World>, jobs: Arc<Jobs>) -> Res<Hud> {
        let a = &media.arrows;
        let sheet = Image::picture(SHEET as usize, SHEET as usize, &vec![0; (SHEET * SHEET * 4) as usize], RGBA8, true)?; let (send, back) = channel();
        Ok(Hud { plain: flat(false)?, map: flat(true)?, sheet, tiles: [None; 16], world, jobs, send, back, waiting: 0, arrows: upload(a.w, a.h, &premultiplied(&a.px))?, ready: None, mph: false, wide: false })
    }
    /// Streets of the cells close to the car. wait: until all of them are there
    pub fn stream(&mut self, pos: V3, wait: bool) {
        let (a, b) = (cell_key(pos[0] - AROUND, pos[2] - AROUND), cell_key(pos[0] + AROUND, pos[2] + AROUND)); let slot = |c: Cell| ((c.1 & 3) * 4 + (c.0 & 3)) as usize;
        let put = |c: Cell, px: &[u8]| { gpu().wait(); let t = TILE as u32; self.sheet.send(px, &[0], [(c.0 & 3) as u32 * t, (c.1 & 3) as u32 * t, t, t, 1]); }; let mut new = false;
        for x in a.0..=b.0 { for z in a.1..=b.1 {
            let c = (x, z); if self.tiles[slot(c)] == Some(c) { continue; } self.tiles[slot(c)] = Some(c); put(c, &vec![0; TILE * TILE * 4]); new = true;
            if self.world.has(c) { let (world, send) = (self.world.clone(), self.send.clone()); self.waiting += 1; self.jobs.add(move || { let _ = send.send((c, streets(&world, c))); }); }
        } }
        while self.waiting > 0 { let Some((c, px)) = (if wait { self.back.recv().ok() } else { self.back.try_recv().ok() }) else { break }; self.waiting -= 1; if self.tiles[slot(c)] == Some(c) { put(c, &px); new = true; } }
        if new { self.sheet.shrink(); }
    }
    fn sprite(&self, screen: [f64; 2], tex: &Image, turn: [f64; 4], at: [f64; 2], part: [f64; 4]) { put(&Push { tex: tex.tex, screen: f(screen), at: f(at), turn: f(turn), part: f(part), ..Push::default() }); }
    fn still(&self, screen: [f64; 2], s: &Sprite) { self.sprite(screen, &s.tex, [s.w, 0., 0., s.h], [s.x, s.y], [0., 0., 1., 1.]); }

    /// For whatever else is drawn on the finished picture (menu.rs)
    pub fn bind(&self) { gpu().bind(&self.plain); }
    /// Paints what is new since the last frame: another car, another size of the window. Before `draw`, outside of drawing
    pub fn ready(&mut self, media: &Media, car: u32, w: i32, h: i32) -> Res<()> { if self.ready.as_ref().is_none_or(|r| (r.size, r.car, r.mph) != ((w, h), car, self.mph)) { self.ready = Some(self.prepare(media, car, w, h)?); gpu().wait(); } Ok(()) }
    /// pos: car position, dir: where the camera looks, front: where the car points. Draws on the current target, over the finished picture.
    pub fn draw(&self, media: &Media, w: i32, h: i32, pos: V3, dir: V3, front: V3, kmh: f64, lamps: u8, much: [f64; 2], gear: Option<i32>) {
        let Some(r) = &self.ready else { return }; let k = (w as f64 / 1280.).min(h as f64 / 720.); let left = (w as f64 / 2. - 135. * k).round(); let screen = [w as f64, h as f64];
        let l = dir[0].hypot(dir[2]); let look = if l > 0. { [dir[0] / l, dir[2] / l] } else { [0., 1.] }; let zoom = SCALE * if self.wide { 3. } else { 1. };
        let g = gpu(); g.bind(&self.map); g.push(&Push { tex: self.sheet.tex, k: k as f32, screen: f(screen), at: f([left, 0.]), turn: f([270. * k, 0., 0., 180. * k]), part: f([0., 0., 270., 180.]), place: f([pos[0] + 256., pos[2] + 256.]), front: f(look), zoom: zoom as f32, wide: self.wide as u32, ..Push::default() }); g.d.vkCmdDraw(g.cmd(), 4, 1, 0, 0); g.bind(&self.plain);

        // where a place on the map lands; outside the map it sticks to the rim
        let spot = |wx: f64, wz: f64, always: bool| {
            let (mut a, mut b) = ((-wx * look[1] + wz * look[0]) / zoom, -(wx * look[0] + wz * look[1]) / zoom); let c = ME - Y; let q = a * a + b * b;
            let t = (-b * c + (b * b * c * c - q * (c * c - R * R)).max(0.).sqrt()) / q; let up = if b < 0. { (TOP - ME) / b } else { 1e9 }; let end = t.min(up);
            if end < 1. || always { a *= end; b *= end; } [X + a, ME + b]
        };
        let centred = |s: &Sprite, [x, y]: [f64; 2], a: f64| { let (c, n) = (a.cos(), a.sin()); self.sprite(screen, &s.tex, [s.w * c, s.w * n, -s.h * n, s.h * c], [left + x * k - (s.w * c - s.h * n) / 2., y * k - (s.w * n + s.h * c) / 2.], [0., 0., 1., 1.]); };
        let home = media.garages.iter().map(|q| [q.1[0] - pos[0], q.1[1] - pos[2]]).min_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])));
        if let Some(q) = home { centred(&r.house, spot(q[0], q[1], false), 0.); }
        let n = spot(0., -1e5, true); centred(&r.drop, n, (n[1] - ME).atan2(n[0] - X)); centred(&r.north, n, 0.);
        let a = (-front[0] * look[1] + front[2] * look[0]).atan2(front[0] * look[0] + front[2] * look[1]); let (c, s, e) = (a.cos() * 19. * k, a.sin() * 19. * k, 1. / 256.);
        self.sprite(screen, &self.arrows, [c, s, -s, c], [left + X * k - (c - s) / 2., ME * k - (s + c) / 2.], [29. * e, 103. / 128., 24. * e, 24. / 128.]);
        self.sprite(screen, &r.key.tex, [r.key.w, 0., 0., r.key.h], [left + r.key.x, r.key.y], [0., 0., 1., 1.]);

        for (t, bit) in r.turns.iter().zip([2, 4]) { if lamps & bit > 0 { self.still(screen, t); } }
        self.still(screen, &r.panel);
        for (s, part) in r.bars.iter().zip(much) { let part = clamp(part, 0., 1.); if part > 0. { self.sprite(screen, &s.tex, [s.w * part, 0., 0., s.h], [s.x, s.y], [0., 0., part, 1.]); } }
        let shown = if self.mph { kmh / 1.609344 } else { kmh }; let text = format!("{}", (shown + 0.5).floor().clamp(0., 999.));
        for (i, c) in text.bytes().enumerate() { self.still(screen, &r.digits[(text.len() - i - 1) * 10 + (c - b'0') as usize]); }
        if let Some(s) = gear.and_then(|g| r.gears.get((g + 1).max(0) as usize)) { self.still(screen, s); }
    }

    fn prepare(&self, media: &Media, car: u32, w: i32, h: i32) -> Res<Ready> {
        let k = (w as f64 / 1280.).min(h as f64 / 720.); let wide = w as f64 / k; let right = wide - 1280.; let bottom = h as f64; let same = [1., 0., 0., 1., 0., 0.]; // the right side keeps its distance from the right edge
        let small = |size: f64| { let n = (size * k).ceil() as usize; Canvas::new(n, n, k, -(n as f64) / 2. / k, -(n as f64) / 2. / k) }; // picture around the point 0, 0
        // the bottom of the screen, 200 high
        let rows = (200. * k).round(); let mut d = Canvas::new(w as usize, rows as usize, k, 0., 720. - rows / k);
        let mut fade = |x0: f64, x1: f64, y0: f64, y1: f64, a0: f64, a1: f64| { let (a, b) = if a0 > a1 { (0., x1) } else { (x0, wide) }; d.fill(&Path::rect(a, y0, b - a, y1 - y0), &Paint::across(x0, x1, &[(0., black(a0)), (1., black(a1))])); };
        fade(0., 400., 573., 617.5, 0.28, 0.); fade(400., 600., 620., 665., 0.4, 0.); fade(wide - 420., wide - 300., 577.5, 665., 0., 0.4);
        d.fill(&Path::rect(0., 617.5, 400., 1.5), &Paint::across(0., 400., &[(0., hex("#ffffff1c")), (1., hex("#fff0"))]));
        key(&mut d, 127., 579., "~"); write(&media.letters, &mut d, "HINT", 166., 607., 22., 0., 1.);
        let stops = |s: &[(f64, &str)]| s.iter().map(|q| (q.0, hex(q.1))).collect::<Vec<_>>();
        let (grey, amber) = (stops(&[(0., "#808080"), (0.1, "#9b9b9b"), (0.3, "#b2b2b2"), (0.5, "#bfbfbf"), (1., "#d6d6d6")]), stops(&[(0., "#f98b10"), (0.12, "#fa9a10"), (0.5, "#faae11"), (1., "#f7c50f")])); let none = stops(&[(0., "#2b2b2b"), (1., "#363636")]);
        let boost = |d: &mut Canvas, c: &[(f64, Rgba)], full: bool| bar(d, 132.5, 535., 629.2, c, "#00000048", [10.5, 19.4, 0.3], full); let state = |d: &mut Canvas, c: &[(f64, Rgba)]| bar(d, right + 983.8, right + 1152., 629.2, c, "#00000045", [10.8, 19.5, 0.6], false);
        boost(&mut d, &none, false); state(&mut d, &none);
        let alone = |a: f64, b: f64, paint: &dyn Fn(&mut Canvas)| { let (px, py) = (((a - 4.6) * k).floor(), (bottom - (720. - 628.) * k).floor()); let mut d = Canvas::new(((b - a + 4.6) * k).ceil() as usize + 1, (29. * k).ceil() as usize + 1, k, px / k, 720. - (bottom - py) / k); paint(&mut d); Sprite::new(&d, px, py) };
        let bars = [alone(132.5, 535., &|d| boost(d, &grey, true))?, alone(right + 983.8, right + 1152., &|d| state(d, &amber))?];
        if let Some(l) = media.labels.get(&car) { for (g, bottom) in [(l.badge, 582.), (l.plate, 607.5 + l.plate.map_or(0., |g| g.from[3]) * 0.425)] {
            if let Some(g) = g { let [_, _, w, h] = g.from; d.image(&media.plates, g.from, [right + 1019. + (g.at[0] - 50.) * 0.85, bottom - h * 0.85, w * 0.85, h * 0.85], same); }
        } }
        d.alpha = 0.72; write(&media.letters, &mut d, if self.mph { "MPH" } else { "KM/H" }, right + 1146.5, 624., 19., 0.2, 0.87);
        let panel = Sprite::new(&d, 0., bottom - rows)?;
        // every digit at each of the three places, so that nothing is painted while driving
        let mut digits = vec![];
        for place in 1..4 { for c in 0..10 {
            let x = right + 1147.5 - place as f64 * 27.5; let (px, py) = ((x * k).floor(), (bottom - (720. - 586.) * k).floor()); let mut d = Canvas::new((27.4 * k).ceil() as usize + 1, (38. * k).ceil() as usize + 1, k, px / k, 720. - (bottom - py) / k);
            d.alpha = 0.72; if let Some(q) = media.digits.glyphs.get(&(48 + c)) { d.image(&media.digits.sheet, q.from, [x, 586., 27.4, 38.], same); } digits.push(Sprite::new(&d, px, py)?);
        } }
        let mut gears = vec![]; for c in ["R", "N", "1", "2", "3", "4", "5", "6", "7", "8"] { let (px, py) = (((right + 1150.) * k).floor(), (bottom - (720. - 580.) * k).floor()); let mut d = Canvas::new((26. * k).ceil() as usize + 1, (24. * k).ceil() as usize + 1, k, px / k, 720. - (bottom - py) / k); d.alpha = 0.9; write(&media.letters, &mut d, c, right + 1155., 600., 17., 0.2, 0.95); gears.push(Sprite::new(&d, px, py)?); }
        let (kx, ky) = ((2. * k).floor(), (36. * k).floor()); let mut d = Canvas::new((35. * k).ceil() as usize, (35. * k).ceil() as usize, k, kx / k, ky / k); key(&mut d, 2.5, 36.5, "TAB"); let key = Sprite::new(&d, kx, ky)?;
        // garage
        let mut d = small(30.); let ink = hex("#101214");
        d.fill(&Path::poly(&[(0., -13.), (13., -2.5), (9.8, -2.5), (9.8, 12.), (-9.8, 12.), (-9.8, -2.5), (-13., -2.5), (-8., -7.), (-8., -12.), (-4., -12.), (-4., -10.)]), &Paint::Flat(hex("#05a0dc")));
        d.fill(&Path::poly(&[(0., -8.5), (7.3, -3.), (7.3, 9.5), (-7.3, 9.5), (-7.3, -3.)]), &Paint::Flat(ink)); let light = hex("#f1ece0"); d.stroke(&[(-4., 6.5), (2.4, -0.8)], 2.6, light); d.stroke(&Path::arc(3.7, -2.5, 2.3, 0.2, 4.6), 2.1, light);
        let house = Sprite::new(&d, 0., 0.)?;
        // north: a drop pointing outwards, and an upright letter on it
        let mut d = small(32.); let ink = Paint::Flat(hex("#0b0b0c"));
        for (r, tip, c) in [(10.2, 14., "#0b0b0c"), (9., 12., "#fff")] { let mut p = Path::arc(0., 0., r, 0.7, TAU - 0.7); p.push((tip, 0.)); d.fill(&Path(vec![p]), &Paint::Flat(hex(c))); }
        let drop = Sprite::new(&d, 0., 0.)?; let mut d = small(18.); d.fill(&Path::disc(0., 0., 7.3), &ink); d.fill(&letters("Arial Black", 900, "N", 11., 0., 4.), &Paint::Flat([1.; 4])); let north = Sprite::new(&d, 0., 0.)?;
        let turn = |x: f64, s: f64| { let mut d = small(26.); for (grow, c) in [(1.18, "#0b0b0c"), (1., "#35d04a")] { d.fill(&Path::poly(&[(-11., 0.), (0., -9.), (0., -4.), (10., -4.), (10., 4.), (0., 4.), (0., 9.)].map(|(x, y): (f64, f64)| (x * s * grow, y * grow))), &Paint::Flat(hex(c))); } Sprite::new(&d, (x * k).round(), (bottom - 134. * k).round()) };
        let turns = [turn(right + 1166., 1.)?, turn(right + 1196., -1.)?]; Ok(Ready { size: (w, h), car, mph: self.mph, panel, digits, gears, bars, key, house, drop, north, turns })
    }
}

/// Text in the game's lettering; tall: height of a capital letter, lean: slant, tight: narrower
fn write(f: &Font, d: &mut Canvas, text: &str, x: f64, base: f64, tall: f64, lean: f64, tight: f64) {
    let Some(m) = f.glyphs.get(&('M' as u32)) else { return }; let k = tall / m.from[3]; let mut at = 0.;
    for c in text.chars() {
        let Some(q) = f.glyphs.get(&(c as u32)) else { at += 9. * k; continue };
        d.image(&f.sheet, q.from, [at + q.at[0] * k, (q.at[1] - m.at[1] - m.from[3]) * k, q.from[2] * k, q.from[3] * k], [tight, 0., -lean, 1., x, base]); at += q.step * k;
    }
}

/// Slanted bar with a grey frame. Corners: top left x, top right x, both 4.5 further left at the bottom
fn bar(d: &mut Canvas, a: f64, b: f64, top: f64, colours: &[(f64, Rgba)], low: &str, bend: [f64; 3], stripes: bool) {
    let tall = 26.3; let end = top + tall; let shape = |i: f64| Path::poly(&[(a + i * 1.2, top + i), (b - i * 1.2, top + i), (b - 4.6 - i, end - i), (a - 4.6 + i, end - i)]); let all = Path::rect(a - 9., top, b - a + 9., tall);
    d.fill(&shape(0.), &Paint::down(top, end, &[(0., hex("#b9b5af")), (1., hex("#6b6966"))])); d.fill(&shape(2.), &Paint::Flat(hex("#323232")));
    d.clip(Some(&shape(2.))); d.fill(&all, &Paint::across(a, b, colours));
    if stripes { let mut x = a + 2.; while x < a + 105. { d.fill(&Path::poly(&[(x + 2.3, top), (x + 4.5, top), (x, end), (x - 2.2, end)]), &Paint::Flat(black(0.21 * (1. - (x - a) / 105.)))); x += 4.5; } }
    let (p, q, r) = ((a - 9., top + bend[0]), (a + (b - a) * bend[2], top + bend[1]), (b, top + bend[1])); // darker lower part
    let mut curve: Vec<_> = (0..=24).map(|i| { let t = i as f64 / 24.; let s = 1. - t; (s * s * p.0 + 2. * s * t * q.0 + t * t * r.0, s * s * p.1 + 2. * s * t * q.1 + t * t * r.1) }).collect(); curve.extend([(b, end), (a - 9., end)]);
    d.fill(&Path(vec![curve]), &Paint::Flat(hex(low))); d.fill(&all, &Paint::down(top, end, &[(0.07, black(0.4)), (0.25, black(0.)), (0.6, black(0.)), (0.93, black(0.42))]));
    d.fill(&Path::rect(a - 9., top, 26., tall), &Paint::across(a - 4., a + 14., &[(0., black(0.6)), (1., black(0.))])); d.clip(None);
}

/// Streets of a cell seen from above, a pixel per metre: white, with a thin black line around them
fn streets(world: &World, cell: Cell) -> Vec<u8> {
    const M: usize = 3; const W: usize = TILE + 2 * M; let (x0, z0) = (cell.0 as f64 * TILE as f64 - 256. - M as f64, cell.1 as f64 * TILE as f64 - 256. - M as f64); let mut road = vec![0f32; W * W];
    for (i, p) in road.iter_mut().enumerate() { world.surfaces(x0 + (i % W) as f64 + 0.5, z0 + (i / W) as f64 + 0.5, |s| if s.kind == ROAD { *p = 1.; }); }
    let shifts: Vec<(i64, i64, f32, f32)> = (0..8).map(|k| { let a = k as f64 * PI / 4.; let (x, y) = (-1.6 * a.cos(), -1.6 * a.sin()); (x.floor() as i64, y.floor() as i64, (x - x.floor()) as f32, (y - y.floor()) as f32) }).collect();
    let at = |x: i64, y: i64| road[(y + M as i64) as usize * W + (x + M as i64) as usize]; let mut px = vec![0u8; TILE * TILE * 4];
    for (i, p) in px.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % TILE) as i64, (i / TILE) as i64); if at(x, y) > 0. { p.fill(255); continue; }
        let a = shifts.iter().fold(0f32, |a, &(i, j, u, v)| { let c = (at(x + i, y + j) * (1. - u) + at(x + i + 1, y + j) * u) * (1. - v) + (at(x + i, y + j + 1) * (1. - u) + at(x + i + 1, y + j + 1) * u) * v; a + c * (1. - a) });
        p.copy_from_slice(&[(11. * a) as u8, (11. * a) as u8, (12. * a) as u8, (255. * a) as u8]);
    }
    px
}
