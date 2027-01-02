//! The signs of the missions: what the scripts asked for with Marker:create (markers.lua), and how each looks at this moment. What the game does with them was read in Driver.exe 1.04; the addresses stand beside it.
//! A checkpoint is such a sign: the gate across the road (a World marker), its number (Checkpoint) and the one on the map (Minimap), made by the style "Checkpoint Gate" of targetstyles.lua.
use super::lua::Value;
use crate::{math::*, pack::Res};

/// The sign of a car on the map
const ARROW: i32 = 3;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Minimap, World, Target, Shift, Checkpoint }
/// How a sign comes, goes or moves (0x80DDB0). Flash and Pulse are not built: such a sign stands still
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Move { Still, Fade, Scale, Height, Both, Down, Wave }
impl Move {
    /// With its length in seconds when the scripts set none (the table 0x143AF84, filled by 0x80D200)
    fn named(n: &str) -> (Move, f64) { match n { "Fade" => (Move::Fade, 1.), "Scale" => (Move::Scale, 1.), "ScaleHeight" => (Move::Height, 1.), "FadeAndScale" => (Move::Both, 1.), "BigScaleDown" => (Move::Down, 0.5), "WaveScale" => (Move::Wave, 1.5), _ => (Move::Still, 0.) } }
}
/// at, offset, scale: metres, axes of the world; colour: 0-1; heading: radians; fade: how near it begins to go, how clear it is right at the sign and from there on
#[derive(Clone, PartialEq, Debug)] pub struct Sign { pub id: u32, pub kind: Kind, pub gadget: i32, pub at: V3, pub offset: V3, pub colour: [f64; 4], pub scale: V3, pub heading: f64, pub facing: bool, pub visible: bool, pub fade: [f64; 3], pub moves: [(Move, f64); 3], /* of a checkpoint: which, of how many */ pub number: [u32; 2], pub spacing: f64, pub radius: f64 }
impl Sign {
    fn read(v: &Value) -> Option<Sign> {
        let l = v.list(); let n = |i: usize| l.get(i)?.number(); let many = |i: usize| -> Option<Vec<f64>> { l.get(i)?.list().iter().map(Value::number).collect() }; let three = |i: usize| -> Option<V3> { many(i)?.try_into().ok() };
        let kind = match l.get(1)?.text()? { "Minimap" => Kind::Minimap, "World" => Kind::World, "Target" => Kind::Target, "Shift" => Kind::Shift, "Checkpoint" => Kind::Checkpoint, _ => return None };
        let names = l.get(11)?.list(); let long = three(12)?; let moves = std::array::from_fn(|i| { let (m, usual) = Move::named(names.get(i).and_then(Value::text).unwrap_or("")); (m, if long[i] >= 0. { long[i] } else { usual }) }); let [near, least, most] = three(10)?; let of: [f64; 4] = many(13)?.try_into().ok()?; let colour: [f64; 4] = many(5)?.try_into().ok()?;
        Some(Sign { id: n(0)? as u32, kind, gadget: n(2)? as i32, at: three(3)?, offset: three(4)?, colour: colour.map(|c| c / 255.), scale: three(6)?, heading: if kind == Kind::Checkpoint { of[3] } else { n(7)? }, facing: l.get(8)?.yes(), visible: l.get(9)?.yes(), fade: [near, least / 255., most / 255.], moves, number: [of[0] as u32, of[1] as u32], spacing: of[2], radius: n(14)? })
    }
    /// The gate goes as one comes to it: whole from `fade[0]` metres on, gone at the sign itself (0x80E1F0). It takes the place of the colour's own alpha
    fn clear(&self, eye: V3) -> f64 { let [near, least, most] = self.fade; if near <= 0. { return self.colour[3]; } let d = len(sub(eye, self.at)); if d < near { most - (most - least) * (near - d) / near } else { most } }
}
/// One sign as it is drawn now: its three axes with the scale in them, where its middle stands, its colour
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Shown { pub gadget: i32, pub axes: [V3; 3], pub at: V3, pub colour: [f64; 4] }
/// The axes of a sign that turns to the camera: its x to the right in the picture, its z to the camera (0x448DB0)
pub fn facing(look: V3, scale: V3) -> [V3; 3] { turned(look[0].atan2(look[2]) + std::f64::consts::PI, scale) }
fn turned(a: f64, k: V3) -> [V3; 3] { let (s, c) = a.sin_cos(); [[c * k[0], 0., -s * k[0]], [0., k[1], 0.], [s * k[2], 0., c * k[2]]] }
/// Pictures of the digits, of the line between them, in NonCityGadgets (0xF30410)
pub const DIGITS: [i32; 10] = [96, 92, 95, 94, 90, 88, 86, 93, 87, 91]; pub const SLASH: i32 = 89;

struct One { sign: Sign, age: f64, gone: Option<f64> }
#[derive(Default)] pub struct Signs { all: Vec<One> }
impl Signs {
    /// The list of this moment; a sign that is no longer in it goes as the scripts asked
    pub fn tell(&mut self, list: &Value, dt: f64) -> Res<()> {
        let now: Vec<Sign> = list.list().iter().map(|v| Sign::read(v).ok_or_else(|| format!("a sign that cannot be read: {v:?}"))).collect::<Res<_>>()?;
        for o in &mut self.all { o.age += dt; if let Some(g) = &mut o.gone { *g += dt; } else if let Some(s) = now.iter().find(|s| s.id == o.sign.id) { o.sign = s.clone(); } else { o.gone = Some(0.); } }
        self.all.retain(|o| o.gone.is_none_or(|g| o.sign.visible && o.sign.moves[1].0 != Move::Still && g < o.sign.moves[1].1)); for s in now { if !self.all.iter().any(|o| o.sign.id == s.id) { self.all.push(One { sign: s, age: 0., gone: None }); } } Ok(())
    }
    pub fn clear(&mut self) { self.all.clear(); }
    /// Takes all of them away as they stand once they have come
    pub fn taken(&mut self) -> Signs { let mut all = std::mem::take(&mut self.all); for o in &mut all { o.age += 60.; } Signs { all } }
    pub fn list(&self) -> impl Iterator<Item = &Sign> { self.all.iter().filter(|o| o.gone.is_none()).map(|o| &o.sign) }
    /// Scale and colour of one, moved by its animations
    fn moved(o: &One, mut c: [f64; 4]) -> Option<(V3, [f64; 4])> {
        let s = &o.sign; let mut k = s.scale; let [come, go, stay] = s.moves; let (m, t, back) = if let Some(g) = o.gone { (go.0, g / go.1, true) } else if come.0 != Move::Still && o.age < come.1 { (come.0, o.age / come.1, false) } else { let t = o.age - come.1; (stay.0, if stay.1 > 0. { (t / stay.1).fract() } else { 0. }, false) }; let f = if back { 1. - t } else { t };
        match m {
            Move::Still => {}, Move::Fade => c[3] *= f, Move::Scale => k = mulk(k, f), Move::Height => k[1] *= f, Move::Both => { c[3] *= f; k = mulk(k, f); }
            Move::Down => { let q = (1. - t).powi(2); let q = if back { 1. - q } else { q }; for i in 0..3 { c[i] = mix(c[i], 1., q); } c[3] *= 1. - q; k = mulk(k, 1. + 3. * q); }
            Move::Wave => k = mulk(k, 1.2 + 0.4 * (t * std::f64::consts::TAU).sin()),
        } (c[3] > 0.001).then_some((k, c))
    }
    /// What stands in the city, the farthest first. look: where the camera looks
    pub fn world(&self, eye: V3, look: V3) -> Vec<Shown> {
        let towards = look[0].atan2(look[2]) + std::f64::consts::PI; let axes = turned;
        let mut out = vec![];
        for o in self.all.iter().filter(|o| o.sign.visible) { let s = &o.sign; match s.kind {
            Kind::World => { let mut c = s.colour; c[3] = s.clear(eye); if let Some((k, c)) = Self::moved(o, c) { out.push(Shown { gadget: s.gadget, axes: axes(if s.facing { towards } else { s.heading }, k), at: add(s.at, s.offset, 1.), colour: c }); } }
            // 0x80F940: the characters in a row, half of it to each side, towards the camera, without the fade by distance
            Kind::Checkpoint => { let text: Vec<i32> = digits(s.number[0]).into_iter().chain([SLASH]).chain(digits(s.number[1])).collect(); let m = axes(towards, s.scale); let [side, _, near] = axes(towards, [1.; 3]); let n = text.len() as f64; for (i, g) in text.iter().enumerate() { let x = (i as f64 - n * 0.5) * s.spacing; let middle = add(add(add(s.at, [0., s.offset[1], 0.], 1.), side, s.offset[0]), near, s.offset[2]); out.push(Shown { gadget: *g, axes: m, at: add(middle, side, x), colour: s.colour }); } }
            _ => {}
        } } out.sort_by(|a, b| len(sub(b.at, eye)).total_cmp(&len(sub(a.at, eye)))); out
    }
    /// What the map shows: the picture, where, its radius in metres and its colour; a car's arrow (3) also where it points
    #[allow(clippy::type_complexity)]
    pub fn map(&self) -> Vec<(i32, V3, f64, [f64; 4], Option<V3>)> {
        self.seen(Kind::Minimap).map(|(s, k, c)| (s.gadget, s.at, s.radius * k, c, (s.gadget == ARROW).then(|| [s.heading.sin(), 0., s.heading.cos()]))).collect()
    }
    /// Signs of one size over everything, with the distance: the picture, the place, its radius on the page and its colour
    pub fn targets(&self) -> Vec<(i32, V3, f64, [f64; 4])> {
        self.seen(Kind::Target).map(|(s, k, c)| (s.gadget, add(s.at, s.offset, 1.), s.radius * k, c)).collect()
    }
    fn seen(&self, kind: Kind) -> impl Iterator<Item = (&Sign, f64, [f64; 4])> {
        self.all.iter().filter(move |o| o.sign.visible && o.sign.kind == kind).filter_map(|o| { let (k, c) = Self::moved(o, o.sign.colour)?; Some((&o.sign, k[0], c)) })
    }
}
/// The middle of a sign over this place, on a page `size` wide and high; at its edge when the place lies outside
pub fn on_screen(cam: &Cam, place: V3, size: [f64; 2], r: f64) -> Option<[f64; 2]> {
    let v = sub(place, cam.eye);
    let far = dot(v, cam.rz);
    let (x, y) = (dot(v, cam.rx) / dot(cam.rx, cam.rx), dot(v, cam.ry) / dot(cam.ry, cam.ry));
    // behind him: at the side he has to turn to
    let (x, y) = if far < 0.1 { (if x < 0. { -2. } else { 2. }, 0.) } else { (x / far, y / far) };
    let hold = |v: f64, k: usize| clamp(v, r, size[k] - r);
    Some([hold((0.5 + x / 2.) * size[0], 0), hold((0.5 - y / 2.) * size[1] - r, 1)])
}
fn digits(n: u32) -> Vec<i32> { n.to_string().bytes().map(|b| DIGITS[(b - b'0') as usize]).collect() }

#[cfg(test)] pub(crate) mod tests { use super::*;
    #[test] fn a_target_is_seen_and_waits_at_the_edge() {
        let cam = camera([0., 2., 0.], [0., 2., 10.], 60f64.to_radians(), 16. / 9., 0.1);
        let at = |p: V3| on_screen(&cam, p, [1280., 720.], 25.).unwrap();
        let q = at([0., 2., 50.]);
        assert!((q[0] - 640.).abs() < 1e-6 && (q[1] - 335.).abs() < 1e-6, "{q:?}");
        // the same side as the camera's own right, and never off the page
        let side = if cam.right[0] > 0. { 1. } else { -1. };
        assert!(at([5. * side, 2., 50.])[0] > 640.);
        assert_eq!(at([500. * side, 2., 50.])[0], 1255.);
        assert_eq!(at([5. * side, 2., -50.])[0], 1255.);
        assert_eq!(at([-5. * side, 2., -50.])[0], 25.);
    }
    /// The gate that targetstyles.lua makes, as markers.lua hands it over
    pub fn gate(id: u32, at: V3, heading: f64) -> Value { let n = |l: &[f64]| Value::List(l.iter().map(|x| (*x).into()).collect()); let t = |l: &[&str]| Value::List(l.iter().map(|x| (*x).into()).collect());
        Value::List(vec![(id as f64).into(), "World".into(), 58f64.into(), n(&at), n(&[0.; 3]), n(&[255.; 4]), n(&[1.; 3]), heading.into(), false.into(), true.into(), n(&[120., 0., 255.]), t(&["Fade", "Fade", ""]), n(&[0.5, 0.5, -1.]), n(&[0., 0., 1., 0.]), 0f64.into()]) }
    const AWAY: V3 = [0., 0., -300.]; const NORTH: V3 = [0., 0., 1.];
    #[test] fn a_gate_comes_stays_and_goes() {
        let mut s = Signs::default(); let list = Value::List(vec![gate(1, [0.; 3], 0.5)]); let a = |s: &Signs, eye: V3| s.world(eye, NORTH).first().map_or(0., |q| q.colour[3]);
        s.tell(&list, 0.1).unwrap(); assert_eq!(a(&s, AWAY), 0.); s.tell(&list, 0.25).unwrap(); assert!((a(&s, AWAY) - 0.5).abs() < 1e-6); s.tell(&list, 0.25).unwrap(); assert_eq!(a(&s, AWAY), 1.);
        // nearer than 120 m it goes, in a straight line
        for (d, want) in [(300., 1.), (120., 1.), (60., 0.5), (12., 0.1), (0., 0.)] { assert!((a(&s, [0., 0., -d]) - want).abs() < 1e-6, "{d}"); }
        // across the road: its own side is turned by the heading, not by the camera
        let q = s.world(AWAY, [1., 0., 0.])[0]; assert!((q.axes[0][0] - 0.5f64.cos()).abs() < 1e-9 && (q.axes[0][2] + 0.5f64.sin()).abs() < 1e-9);
        let none = Value::List(vec![]); s.tell(&none, 0.1).unwrap(); assert_eq!(a(&s, AWAY), 1.); s.tell(&none, 0.25).unwrap(); assert!((a(&s, AWAY) - 0.5).abs() < 1e-6); assert_eq!(s.list().count(), 0); s.tell(&none, 0.25).unwrap(); assert!(s.world(AWAY, NORTH).is_empty());
        assert!(s.tell(&Value::List(vec![Value::List(vec![1f64.into()])]), 0.1).is_err());
    }
    #[test] fn the_number_stands_in_the_middle() {
        let n = |l: &[f64]| Value::List(l.iter().map(|x| (*x).into()).collect()); let t = |l: &[&str]| Value::List(l.iter().map(|x| (*x).into()).collect());
        let v = Value::List(vec![9f64.into(), "Checkpoint".into(), (-1f64).into(), n(&[10., 0., 0.]), n(&[0., 6.7, 0.3]), n(&[246., 196., 14., 255.]), n(&[3.; 3]), 0f64.into(), false.into(), true.into(), n(&[120., 0., 255.]), t(&["Fade", "Fade", ""]), n(&[0.5, 0.5, -1.]), n(&[3., 12., 1., 0.]), 0f64.into()]);
        let mut s = Signs::default(); s.tell(&Value::List(vec![v]), 0.).unwrap(); let mut q = s.world([10., 2., -5.], NORTH); q.sort_by(|a, b| a.at[0].total_cmp(&b.at[0])); assert_eq!(q.iter().map(|q| q.gadget).collect::<Vec<_>>(), [95, 92, 89, 94], "to the right is where x gets less"); assert_eq!(q.iter().map(|q| q.at[0].round()).collect::<Vec<_>>(), [9., 10., 11., 12.]); assert!(q.iter().all(|q| (q.at[2] + 0.3).abs() < 1e-9), "in front of the gate"); assert!(q.iter().all(|q| q.at[1] == 6.7 && q.colour[3] == 1. && q.axes[1][1] == 3.));
    }
}
