//! Vectors and matrices. f64 like in the web version, so both can be compared step by step.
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

pub struct View { pub vp: M4, pub inv: M4 }
/// fov: vertical, in radians. inv: view direction for the background
pub fn view(eye: V3, at: V3, fov: f64, asp: f64, near: f64, far: f64) -> View {
    let z = norm(sub(eye, at)); let x = norm(cross([0., 1., 0.], z)); let y = cross(z, x); let f = 1. / (fov / 2.).tan();
    let view = [x[0], y[0], z[0], 0., x[1], y[1], z[1], 0., x[2], y[2], z[2], 0., -dot(x, eye), -dot(y, eye), -dot(z, eye), 1.];
    let proj = [f / asp, 0., 0., 0., 0., f, 0., 0., 0., 0., (far + near) / (near - far), -1., 0., 0., 2. * far * near / (near - far), 0.];
    let ip = [asp / f, 0., 0., 0., 0., 1. / f, 0., 0., 0., 0., 0., (near - far) / (2. * far * near), 0., 0., -1., (far + near) / (2. * far * near)];
    View { vp: mul(&proj, &view), inv: mul(&matrix(x, y, z, eye), &ip) }
}
