//! Shadows of the sun on cards without parts for rays: two maps of what the sun sees around the place before the camera, near and far, and the same two for the cars alone, because a car takes no shadow from itself.
//! What throws a shadow, how far away it may stand and where the baked light takes over is the game's own rule, the same as for the rays (`close_` in light.comp). The sizes of the maps are mine. Shaders: cast.vert, cast.frag.
use crate::{gpu::*, math::*, render::{f3, Frame}};

/// Points of a map to a side
const SIZE: u32 = 2048;
/// How far ahead of the camera the middle of a map lies and half of its width, in metres. The far one has the game's middle and reaches as far as its shadows are seen, 60 m
const WIDE: [(f64, f64); 2] = [(11., 15.), (30.5, 58.)];
/// How far below the middle the ground may lie
const DEEP: f64 = 90.;

/// A map of the city as it was drawn last: its middle in the world, the depth of the place where the camera was, and for which sun
#[derive(Clone, Copy)] struct Kept { at: [f64; 2], deep: f64, sun: V3, k: f64 }
pub struct Maps { pub all: [Image; 4], kept: [Option<Kept>; 2], turn: usize }
impl Maps {
    pub fn new() -> Result<Maps, String> { let m = || Image::drawn(SIZE, SIZE, DEPTH); Ok(Maps { all: [m()?, m()?, m()?, m()?], kept: [None; 2], turn: 0 }) }
    /// Writes into the frame's numbers how the maps lie. The answer: the sun as a camera for each of the two, its own frame, and whether the city has to be drawn into it again.
    /// The city does not move, so its two maps take turns, one in each picture; the cars are drawn every time
    pub fn look(&mut self, f: &mut Frame) -> [(Cam, Frame, bool); 2] {
        let (eye, ahead, sun) = (f.eye.map(f64::from), norm(f.rz.map(f64::from)), norm(f.sun_dir.map(f64::from))); let (x, y) = axes(sun); let mid = dot(ahead, sun) * WIDE[1].0; let k = 1. / (DEEP + f.reach as f64); let four = |v: V3, w: f64| { let v = f3(v); [v[0], v[1], v[2], w as f32] };
        // depth 1: as far towards the sun as things still throw shadows, 0: the lowest ground
        let deep = (DEEP - mid) * k; (f.sun_x, f.sun_y, f.sun_z) = (four(x, 0.), four(y, 0.), four(mulk(sun, k), deep)); f.sun_maps = [0, 1, 2, 3].map(|i: usize| self.all[i].tex);
        let at = WIDE.map(|(far, half)| { let p = mulk(ahead, far); let [a, b] = [x, y].map(|d| steady(dot(p, d), dot(eye, d), half * 2. / SIZE as f64)); [a, b, half] });
        self.turn ^= 1; let turn = self.turn; let (ex, ey, ez) = (dot(eye, x), dot(eye, y), dot(eye, sun) * k); let mut i = 0;
        let at = at.map(|[a, b, half]| { let now = Kept { at: [a + ex, b + ey], deep: deep - ez, sun, k }; let n = i; i += 1;
            match self.kept[n] { Some(o) if n != turn && near(&o, &now, half) => ([o.at[0] - ex, o.at[1] - ey, half], o.deep + ez, false), _ => { self.kept[n] = Some(now); ([a, b, half], deep, true) } } });
        f.sun_at = at.map(|(a, d, _)| [a[0] as f32, a[1] as f32, a[2] as f32, (d - deep) as f32]);
        at.map(|([a, b, half], deep, fresh)| {
            let row = |i: usize| [x[i] / half, y[i] / half, sun[i] * k, 0.]; let (p, q, r) = (row(0), row(1), row(2)); let vp: M4 = [p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3], r[0], r[1], r[2], r[3], -a / half, -b / half, deep, 1.];
            (Cam { vp, rx: x, ry: y, rz: mulk(sun, -1.), right: x, up: y, eye }, Frame { vp: crate::render::f16(&vp), right: f3(x), up: f3(y), jitter: [0.; 2], ..*f }, fresh)
        })
    }
}
/// Whether a map from before still serves: the same sun, and its middle moved by less than a tenth of its half width
fn near(o: &Kept, n: &Kept, half: f64) -> bool { dot(o.sun, n.sun) > 1. - 1e-9 && (o.k - n.k).abs() < 1e-9 && (0..2).all(|i| (o.at[i] - n.at[i]).abs() < half * 0.1) }
/// To the right and up for somebody who looks from the sun
fn axes(sun: V3) -> (V3, V3) { let x = norm(if sun[1].abs() > 0.999 { [1., 0., 0.] } else { cross([0., 1., 0.], sun) }); (x, cross(sun, x)) }
/// The middle of a map moves over the world only by whole points of it, or the edges of the shadows would crawl while driving. From the camera
fn steady(p: f64, eye: f64, dot: f64) -> f64 { ((p + eye) / dot).round() * dot - eye }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn the_map_stands_still_in_the_world() {
        let dot = 0.03; let first = steady(11., 1000., dot) + 1000.; for i in 0..200 { let eye = 1000. + i as f64 * 0.0137; let m = steady(11., eye, dot) + eye; let n = (m - first) / dot; assert!((n - n.round()).abs() < 1e-6, "{n}"); assert!((m - eye - 11.).abs() <= dot); }
        for s in [[0.25, 0.76, -0.6], [0., 1., 0.], [0.9, 0.05, 0.1]] { let s = norm(s); let (x, y) = axes(s); assert!(dot_(x, y).abs() < 1e-9 && dot_(x, s).abs() < 1e-9 && (len(y) - 1.).abs() < 1e-9); }
    }
    #[test] fn a_kept_map_serves_only_close_by_and_for_the_same_sun() {
        let s = norm([0.3, 0.8, 0.2]); let o = Kept { at: [1000., -50.], deep: 0.4, sun: s, k: 0.004 };
        assert!(near(&o, &Kept { at: [1001.4, -50.], ..o }, 15.)); assert!(!near(&o, &Kept { at: [1001.6, -50.], ..o }, 15.)); assert!(!near(&o, &Kept { sun: norm([0.31, 0.8, 0.2]), ..o }, 15.)); assert!(!near(&o, &Kept { k: 0.005, ..o }, 15.));
    }
    fn dot_(a: V3, b: V3) -> f64 { super::dot(a, b) }
}
