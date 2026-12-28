//! Vectors and matrices. f64.
pub type V3 = [f64; 3];
pub type M4 = [f64; 16]; // column by column

pub fn add(a: V3, b: V3, s: f64) -> V3 { [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s] }
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mulk(a: V3, k: f64) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
pub fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn len(a: V3) -> f64 { dot(a, a).sqrt() }
pub fn norm(a: V3) -> V3 { let l = len(a); if l == 0. { a } else { [a[0] / l, a[1] / l, a[2] / l] } }
pub fn ease(a: V3, b: V3, k: f64) -> V3 { [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)] }
pub fn mix(a: f64, b: f64, k: f64) -> f64 { a + (b - a) * k }
/// Unlike f64::clamp it does not panic when the bounds are the wrong way round
pub fn clamp(x: f64, a: f64, b: f64) -> f64 { x.max(a).min(b) }
/// 0 for 0, unlike f64::signum
pub fn sign(x: f64) -> f64 { if x > 0. { 1. } else if x < 0. { -1. } else { 0. } }
pub fn wrap(a: f64) -> f64 { a.sin().atan2(a.cos()) }

pub fn mul(a: &M4, b: &M4) -> M4 {
    let mut o = [0.; 16];
    for c in 0..4 { for r in 0..4 { for k in 0..4 { o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k]; } } }
    o
}
/// From axes and offset
pub fn matrix(x: V3, y: V3, z: V3, t: V3) -> M4 {
    [x[0], x[1], x[2], 0., y[0], y[1], y[2], 0., z[0], z[1], z[2], 0., t[0], t[1], t[2], 1.]
}

/// vp: from a point seen from the camera's place to the screen, depth = near / distance. rx, ry, rz: the ray of a point of the screen (-1 to 1) is x*rx + y*ry + rz
pub struct Cam { pub vp: M4, pub rx: V3, pub ry: V3, pub rz: V3, pub right: V3, pub up: V3, pub eye: V3 }
/// fov: vertical, in radians
pub fn camera(eye: V3, at: V3, fov: f64, asp: f64, near: f64) -> Cam { tilted(eye, at, fov, asp, near, 0.) }
/// roll: the camera leans to the right, in radians
pub fn tilted(eye: V3, at: V3, fov: f64, asp: f64, near: f64, roll: f64) -> Cam {
    let z = norm(sub(eye, at)); let x = norm(cross([0., 1., 0.], z)); let y = cross(z, x); let (x, y) = if roll == 0. { (x, y) } else { let (s, c) = roll.sin_cos(); (add(mulk(x, c), y, -s), add(mulk(y, c), x, s)) }; let f = 1. / (fov / 2.).tan(); let col = |i: usize| [x[i] * f / asp, y[i] * f, 0., -z[i]];
    let (a, b, c) = (col(0), col(1), col(2)); Cam { vp: [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3], c[0], c[1], c[2], c[3], 0., 0., near, 0.], rx: mulk(x, asp / f), ry: mulk(y, 1. / f), rz: mulk(z, -1.), right: x, up: y, eye }
}
