//! The game's HUD. From m1/viewer/hud.js. Digits, lettering (Agency FB), make and model plates and the player's arrow come from the game files (m1/export_hud.py).
//! Places, sizes and colours are measured on screenshots of the game at 1280x720 and scaled to the window.
//! The streets on the minimap come from the collision data (surface 5 = asphalt), the garages from the game's scripts. North is -z.
//! The yellow bar is the state of the car (full: there is no damage here yet), the grey one the abilities (always ready).
//! What does not move is painted once into textures; the map itself is drawn by a shader.
use crate::{canvas::*, collision::World, data::Data, gl::*, json::Json, math::*, png::Image, win};
use std::f64::consts::{PI, TAU};

const ROAD: i32 = 5; const SCALE: f64 = 1.75; // minimap: metres per pixel of the 1280x720 screen
const X: f64 = 135.; const Y: f64 = 69.6; const R: f64 = 88.4; const TOP: f64 = 37.5; const ME: f64 = 107.; // on its own 270 wide canvas: centre and radius, flat top, height of the player's arrow

const SPRITE_VS: &str = "uniform vec2 screen, at; uniform vec4 turn, part; out vec2 T;
void main(){ vec2 c=vec2(gl_VertexID&1,gl_VertexID>>1), p=mat2(turn.xy,turn.zw)*c+at; T=part.xy+part.zw*c; gl_Position=vec4(p.x/screen.x*2.-1.,1.-p.y/screen.y*2.,0.,1.); }";
const SPRITE_FS: &str = "in vec2 T; out vec4 o; uniform sampler2D tex; void main(){ o=texture(tex,T); }";
const MAP_FS: &str = "in vec2 T; out vec4 o; uniform sampler2D sheet; uniform vec2 where_, front, size; uniform float k, zoom; uniform bool wide; // T: units of the 270 wide canvas
const vec2 C=vec2(135.,69.6); const float R=88.4, TOP=37.5, ME=107.;
void over(inout vec4 a, vec4 c, float cover){ c.a*=cover; a=vec4(c.rgb*c.a,c.a)+a*(1.-c.a); }
void main(){
  float d=distance(T,C), below=clamp((T.y-TOP)*k+.5,0.,1.), disc=clamp((96.-d)*k+.5,0.,1.), inside=clamp((R-d)*k+.5,0.,1.)*below;
  o=vec4(0.); over(o,vec4(0.,0.,0.,46./255.),disc);
  float t=clamp((d-R)/(96.-R),0.,1.); vec4 mid=vec4(vec3(160.),176.)/255.; // grey rim, only beside and below the map
  over(o, t<.6 ? mix(vec4(vec3(150./255.),1.),mid,t/.6) : mix(mid,vec4(vec3(160./255.),0.),(t-.6)/.4), disc*below);
  o*=1.-inside; over(o,vec4(58.,58.,60.,204.)/255.,inside);
  vec2 q=T-vec2(C.x,ME), m=(where_+zoom*vec2(-front.y*q.x-front.x*q.y, front.x*q.x-front.y*q.y))/size;
  if(m==clamp(m,0.,1.)){ vec4 s=(wide?texture(sheet,m,-2.):textureLod(sheet,m,0.))*inside; o=s+o*(1.-s.a); }
  over(o,vec4(0.,0.,0.,240./255.*clamp((d-R+9.)/9.,0.,1.)),inside);
  if(T.y<TOP+9.) over(o,vec4(0.,0.,0.,240./255.*clamp(1.-(T.y-TOP)/9.,0.,1.)),inside);
}";

/// A texture and its place on the screen in pixels
struct Sprite { tex: u32, x: f64, y: f64, w: f64, h: f64 }
impl Sprite { fn new(c: &Canvas, x: f64, y: f64) -> Sprite { Sprite { tex: upload(c.w, c.h, &c.bytes()), x, y, w: c.w as f64, h: c.h as f64 } } }
impl Drop for Sprite { fn drop(&mut self) { gl().DeleteTextures(1, &self.tex); } }
fn upload(w: usize, h: usize, px: &[u8]) -> u32 { let t = picture(w, h, px, RGBA8); clamp_edges(TEXTURE_2D); param(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR); t }

struct Ready { size: (i32, i32), car: u32, mph: bool, panel: Sprite, digits: Vec<Sprite>, key: Sprite, house: Sprite, drop: Sprite, north: Sprite }
pub struct Hud { prog: Program, map: Program, vao: u32, sheet: u32, size: [f64; 2], origin: [f64; 2], info: Json, digits: Image, text: Image, arrows: u32, ready: Option<Ready>, pub mph: bool, pub wide: bool }

/// A letter as a shape, `px` high, its middle at x and the baseline at y
fn letters(font: &str, weight: i32, sign: &str, px: f64, x: f64, y: f64) -> Path {
    let (mut at, mut out) = (0., Path::default());
    for c in sign.chars() { let (l, step) = win::letter(font, weight, c); out.0.extend(Path(l).moved([px, 0., 0., px, at, 0.]).0); at += step * px; }
    out.moved([1., 0., 0., 1., x - at / 2., y])
}
/// A key of the keyboard, 33x33
fn key(d: &mut Canvas, x: f64, y: f64, sign: &str) {
    let grey = |a: &str, b: &str| Paint::down(y, y + 33., &[(0., hex(a)), (1., hex(b))]);
    for (o, r, p) in [(0., 5., Paint::Flat(hex("#7c7c7c"))), (1., 4., grey("#f2f2f2", "#8b8b8b")), (3.5, 3., grey("#d9d9d9", "#c6c6c6"))] { d.fill(&Path::round(x + o, y + o, 33. - 2. * o, 33. - 2. * o, r), &p); }
    let px = if sign.len() > 1 { 10.5 } else { 19. }; d.fill(&letters("Arial", 700, sign, px, x + 16.5, y + 17.5 + px * 0.31), &Paint::Flat(hex("#5d5d5d")));
}

impl Hud {
    pub fn new(data: &Data, w: &World) -> Result<Hud, String> {
        let info = data.var("hud/hud.js", "HUD")?; let mut a = data.png("hud/arrows.png")?; for p in a.px.chunks_exact_mut(4) { for k in 0..3 { p[k] = (p[k] as u32 * p[3] as u32 / 255) as u8; } }
        let (sheet, size) = streets(w); let vao = make(Gl::GenVertexArrays);
        Ok(Hud { prog: Program::new(SPRITE_VS, SPRITE_FS)?, map: Program::new(SPRITE_VS, MAP_FS)?, vao, sheet, size, origin: [w.border[0], w.border[2]], info, digits: data.png("hud/digits.png")?, text: data.png("hud/text.png")?,
            arrows: upload(a.w, a.h, &a.px), ready: None, mph: false, wide: false })
    }
    fn sprite(&self, tex: u32, turn: [f64; 4], at: [f64; 2], part: [f64; 4]) { let p = &self.prog; p.tex(0, "tex", tex); p.v4("turn", turn); p.v2("at", at); p.v4("part", part); gl().DrawArrays(TRIANGLE_STRIP, 0, 4); }
    fn still(&self, s: &Sprite) { self.sprite(s.tex, [s.w, 0., 0., s.h], [s.x, s.y], [0., 0., 1., 1.]); }

    /// pos: car position, dir: where the camera looks, front: where the car points. Draws on the current target, over the finished picture.
    pub fn draw(&mut self, data: &Data, car: u32, w: i32, h: i32, pos: V3, dir: V3, front: V3, kmh: f64) {
        if self.ready.as_ref().is_none_or(|r| (r.size, r.car, r.mph) != ((w, h), car, self.mph)) { self.ready = Some(self.prepare(data, car, w, h)); }
        let Some(r) = &self.ready else { return }; let k = (w as f64 / 1280.).min(h as f64 / 720.); let left = (w as f64 / 2. - 135. * k).round(); let screen = [w as f64, h as f64];
        let l = dir[0].hypot(dir[2]); let f = if l > 0. { [dir[0] / l, dir[2] / l] } else { [0., 1.] }; let zoom = SCALE * if self.wide { 3. } else { 1. };
        let g = gl(); g.Viewport(0, 0, w, h); g.Disable(DEPTH_TEST); g.Disable(CULL_FACE); g.Enable(BLEND); g.BlendFunc(ONE, ONE_MINUS_SRC_ALPHA); g.BindVertexArray(self.vao);
        let m = self.map.on(); m.v2("screen", screen); m.v4("turn", [270. * k, 0., 0., 180. * k]); m.v2("at", [left, 0.]); m.v4("part", [0., 0., 270., 180.]); m.tex(0, "sheet", self.sheet); m.v2("where_", [pos[0] - self.origin[0], pos[2] - self.origin[1]]);
        m.v2("front", f); m.v2("size", self.size); m.f("k", k); m.f("zoom", zoom); m.b("wide", self.wide); g.DrawArrays(TRIANGLE_STRIP, 0, 4);

        self.prog.on().v2("screen", screen);
        // where a place on the map lands; outside the map it sticks to the rim
        let spot = |wx: f64, wz: f64, always: bool| {
            let (mut a, mut b) = ((-wx * f[1] + wz * f[0]) / zoom, -(wx * f[0] + wz * f[1]) / zoom); let c = ME - Y; let q = a * a + b * b;
            let t = (-b * c + (b * b * c * c - q * (c * c - R * R)).max(0.).sqrt()) / q; let up = if b < 0. { (TOP - ME) / b } else { 1e9 }; let end = t.min(up);
            if end < 1. || always { a *= end; b *= end; } [X + a, ME + b]
        };
        let centred = |s: &Sprite, [x, y]: [f64; 2], a: f64| { let (c, n) = (a.cos(), a.sin()); self.sprite(s.tex, [s.w * c, s.w * n, -s.h * n, s.h * c], [left + x * k - (s.w * c - s.h * n) / 2., y * k - (s.w * n + s.h * c) / 2.], [0., 0., 1., 1.]); };
        let home = self.info["garages"].arr().iter().map(|q| [q[0].f() - pos[0], q[1].f() - pos[2]]).min_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])));
        if let Some(q) = home { centred(&r.house, spot(q[0], q[1], false), 0.); }
        let n = spot(0., -1e5, true); centred(&r.drop, n, (n[1] - ME).atan2(n[0] - X)); centred(&r.north, n, 0.);
        let a = (-front[0] * f[1] + front[2] * f[0]).atan2(front[0] * f[0] + front[2] * f[1]); let (c, s, e) = (a.cos() * 19. * k, a.sin() * 19. * k, 1. / 256.);
        self.sprite(self.arrows, [c, s, -s, c], [left + X * k - (c - s) / 2., ME * k - (s + c) / 2.], [29. * e, 103. / 128., 24. * e, 24. / 128.]);
        self.sprite(r.key.tex, [r.key.w, 0., 0., r.key.h], [left + r.key.x, r.key.y], [0., 0., 1., 1.]);

        self.still(&r.panel); let shown = if self.mph { kmh / 1.609344 } else { kmh }; let text = format!("{}", (shown + 0.5).floor().clamp(0., 999.));
        for (i, c) in text.bytes().enumerate() { self.still(&r.digits[(text.len() - i - 1) * 10 + (c - b'0') as usize]); }
        g.Disable(BLEND); g.BindVertexArray(0);
    }

    fn prepare(&self, data: &Data, car: u32, w: i32, h: i32) -> Ready {
        let k = (w as f64 / 1280.).min(h as f64 / 720.); let wide = w as f64 / k; let right = wide - 1280.; let bottom = h as f64; let same = [1., 0., 0., 1., 0., 0.]; // the right side keeps its distance from the right edge
        let small = |size: f64| { let n = (size * k).ceil() as usize; Canvas::new(n, n, k, -(n as f64) / 2. / k, -(n as f64) / 2. / k) }; // picture around the point 0, 0
        // the bottom of the screen, 200 high
        let rows = (200. * k).round(); let mut d = Canvas::new(w as usize, rows as usize, k, 0., 720. - rows / k);
        let mut fade = |x0: f64, x1: f64, y0: f64, y1: f64, a0: f64, a1: f64| { let (a, b) = if a0 > a1 { (0., x1) } else { (x0, wide) }; d.fill(&Path::rect(a, y0, b - a, y1 - y0), &Paint::across(x0, x1, &[(0., black(a0)), (1., black(a1))])); };
        fade(0., 400., 573., 617.5, 0.28, 0.); fade(400., 600., 620., 665., 0.4, 0.); fade(wide - 420., wide - 300., 577.5, 665., 0., 0.4);
        d.fill(&Path::rect(0., 617.5, 400., 1.5), &Paint::across(0., 400., &[(0., hex("#ffffff1c")), (1., hex("#fff0"))]));
        key(&mut d, 127., 579., "~"); self.write(&mut d, "HINT", 166., 607., 22., 0., 1.);
        let stops = |s: &[(f64, &str)]| s.iter().map(|q| (q.0, hex(q.1))).collect::<Vec<_>>();
        bar(&mut d, 132.5, 535., 629.2, &stops(&[(0., "#808080"), (0.1, "#9b9b9b"), (0.3, "#b2b2b2"), (0.5, "#bfbfbf"), (1., "#d6d6d6")]), "#00000048", [10.5, 19.4, 0.3], true);
        bar(&mut d, right + 983.8, right + 1152., 629.2, &stops(&[(0., "#f98b10"), (0.12, "#fa9a10"), (0.5, "#faae11"), (1., "#f7c50f")]), "#00000045", [10.8, 19.5, 0.6], false);
        let about = &self.info["cars"][car.to_string().as_str()];
        for (name, bottom) in [("badge", 582.), ("plate", 607.5 + about["plate"][1].f() * 0.425)] {
            let b = &about[name]; if b.is_null() { continue; }
            if let Ok(i) = data.png(&format!("hud/{name}-{car}.png")) { let (w, h) = (i.w as f64, i.h as f64); d.image(&i, [0., 0., w, h], [right + 1019. + (b[2].f() - 50.) * 0.85, bottom - b[1].f() * 0.85, b[0].f() * 0.85, b[1].f() * 0.85], same); }
        }
        d.alpha = 0.72; self.write(&mut d, if self.mph { "MPH" } else { "KM/H" }, right + 1146.5, 624., 19., 0.2, 0.87);
        let panel = Sprite::new(&d, 0., bottom - rows);
        // every digit at each of the three places, so that nothing is painted while driving
        let mut digits = vec![];
        for place in 1..4 { for c in 0..10 {
            let x = right + 1147.5 - place as f64 * 27.5; let (px, py) = ((x * k).floor(), (bottom - (720. - 586.) * k).floor()); let mut d = Canvas::new((27.4 * k).ceil() as usize + 1, (38. * k).ceil() as usize + 1, k, px / k, 720. - (bottom - py) / k);
            d.alpha = 0.72; let q = &self.info["digits"][c.to_string().as_str()]; d.image(&self.digits, [0, 1, 2, 3].map(|i| q[i].f()), [x, 586., 27.4, 38.], same); digits.push(Sprite::new(&d, px, py));
        } }
        let (kx, ky) = ((2. * k).floor(), (36. * k).floor()); let mut d = Canvas::new((35. * k).ceil() as usize, (35. * k).ceil() as usize, k, kx / k, ky / k); key(&mut d, 2.5, 36.5, "TAB"); let key = Sprite::new(&d, kx, ky);
        // garage
        let mut d = small(30.); let ink = hex("#101214");
        d.fill(&Path::poly(&[(0., -13.), (13., -2.5), (9.8, -2.5), (9.8, 12.), (-9.8, 12.), (-9.8, -2.5), (-13., -2.5), (-8., -7.), (-8., -12.), (-4., -12.), (-4., -10.)]), &Paint::Flat(hex("#05a0dc")));
        d.fill(&Path::poly(&[(0., -8.5), (7.3, -3.), (7.3, 9.5), (-7.3, 9.5), (-7.3, -3.)]), &Paint::Flat(ink)); let light = hex("#f1ece0"); d.stroke(&[(-4., 6.5), (2.4, -0.8)], 2.6, light); d.stroke(&Path::arc(3.7, -2.5, 2.3, 0.2, 4.6), 2.1, light);
        let house = Sprite::new(&d, 0., 0.);
        // north: a drop pointing outwards, and an upright letter on it
        let mut d = small(32.); let ink = Paint::Flat(hex("#0b0b0c"));
        for (r, tip, c) in [(10.2, 14., "#0b0b0c"), (9., 12., "#fff")] { let mut p = Path::arc(0., 0., r, 0.7, TAU - 0.7); p.push((tip, 0.)); d.fill(&Path(vec![p]), &Paint::Flat(hex(c))); }
        let drop = Sprite::new(&d, 0., 0.); let mut d = small(18.); d.fill(&Path::disc(0., 0., 7.3), &ink); d.fill(&letters("Arial Black", 900, "N", 11., 0., 4.), &Paint::Flat([1.; 4])); let north = Sprite::new(&d, 0., 0.);
        Ready { size: (w, h), car, mph: self.mph, panel, digits, key, house, drop, north }
    }

    /// Text in the game's lettering; tall: height of a capital letter, lean: slant, tight: narrower
    fn write(&self, d: &mut Canvas, text: &str, x: f64, base: f64, tall: f64, lean: f64, tight: f64) {
        let g = &self.info["text"]; let k = tall / g["M"][3].f(); let mut at = 0.;
        for c in text.chars() {
            let q = &g[c.to_string().as_str()]; if q.is_null() { at += 9. * k; continue; }
            d.image(&self.text, [0, 1, 2, 3].map(|i| q[i].f()), [at + q[4].f() * k, (q[5].f() - g["M"][5].f() - g["M"][3].f()) * k, q[2].f() * k, q[3].f() * k], [tight, 0., -lean, 1., x, base]); at += q[6].f() * k;
        }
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

/// Sheet of the streets seen from above, a pixel per metre: white, with a thin black line around them
fn streets(world: &World) -> (u32, [f64; 2]) {
    let [x0, x1, z0, z1] = world.border; let (w, h) = ((x1 - x0) as usize, (z1 - z0) as usize); let mut road = vec![0f32; w * h]; let rows = h.div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get()));
    std::thread::scope(|s| for (n, part) in road.chunks_mut(rows * w).enumerate() { s.spawn(move || for (i, p) in part.iter_mut().enumerate() {
        world.surfaces(x0 + (i % w) as f64 + 0.5, z0 + (n * rows + i / w) as f64 + 0.5, |s| if s.kind == ROAD { *p = 1.; });
    }); });
    let shifts: Vec<(i64, i64, f32, f32)> = (0..8).map(|k| { let a = k as f64 * PI / 4.; let (x, y) = (-1.6 * a.cos(), -1.6 * a.sin()); (x.floor() as i64, y.floor() as i64, (x - x.floor()) as f32, (y - y.floor()) as f32) }).collect();
    let at = |x: i64, y: i64| if x >= 0 && y >= 0 && x < w as i64 && y < h as i64 { road[y as usize * w + x as usize] } else { 0. }; let mut px = vec![0u8; w * h * 4];
    std::thread::scope(|s| for (n, part) in px.chunks_mut(rows * w * 4).enumerate() { let (at, shifts) = (&at, &shifts); s.spawn(move || for (i, p) in part.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % w) as i64, (n * rows + i / w) as i64); if at(x, y) > 0. { p.fill(255); continue; }
        let a = shifts.iter().fold(0f32, |a, &(i, j, u, v)| { let c = (at(x + i, y + j) * (1. - u) + at(x + i + 1, y + j) * u) * (1. - v) + (at(x + i, y + j + 1) * (1. - u) + at(x + i + 1, y + j + 1) * u) * v; a + c * (1. - a) });
        p.copy_from_slice(&[(11. * a) as u8, (11. * a) as u8, (12. * a) as u8, (255. * a) as u8]);
    }); });
    let t = picture(w, h, &px, RGBA8); clamp_edges(TEXTURE_2D); (t, [w as f64, h as f64])
}
