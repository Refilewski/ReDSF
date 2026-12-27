//! Chase camera that behaves like the one in the game. From the former web version; written after studying Driver.exe (0x5B0AD0, start 0x5B0400).
//! Step of 1/120 s. Notes and what is missing: physics/README.md.
use crate::{math::*, vehicle::Vehicle};
use std::{f64::consts::PI, sync::OnceLock};

pub const CAM_STEP: f64 = 1. / 120.;

/// 2D Perlin noise: the game has its own random table, so the formula is the same and the actual shake differs
fn noise(x: f64, y: f64) -> f64 {
    static TABLE: OnceLock<(Vec<[f64; 2]>, Vec<i64>)> = OnceLock::new();
    let (g, t) = TABLE.get_or_init(|| {
        let mut s = 11u64; let mut rnd = || { s = s * 48271 % 2147483647; s as f64 / 2147483647. };
        let g = (0..256).map(|_| { let a = rnd() * 2. * PI; [a.cos(), a.sin()] }).collect(); let mut t: Vec<i64> = (0..256).collect();
        for i in (1..256).rev() { let j = (rnd() * (i + 1) as f64).floor() as usize; t.swap(i, j); }
        (g, t)
    });
    let (i, j) = (x.floor(), y.floor()); let (a, b) = (x - i, y - j); let e = |q: f64| q * q * (3. - 2. * q); let (i, j) = (i as i64, j as i64);
    let at = |m: i64, n: i64| { let c = g[t[((t[((i + m) & 255) as usize] + j + n) & 255) as usize] as usize]; c[0] * (a - m as f64) + c[1] * (b - n as f64) };
    mix(mix(at(0, 0), at(1, 0), e(a)), mix(at(0, 1), at(1, 1), e(a)), e(b))
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Shot { pub base: V3, pub dir: V3, pub up: V3, pub yaw: f64, pub rate: f64, pub from: V3, pub to: V3 }
pub struct Seen { pub eye: V3, pub at: V3, pub base: V3, pub fov: f64 }

#[derive(Clone, Default)]
pub struct Chase {
    pub shift: f64, pub trail: [V3; 5], pub up: V3, pub head: V3, pub pull: V3, pub fast: f64, pub sure: f64, pub turn: f64, pub rate: f64, pub vel: V3, pub jolt: f64, pub back: V3,
    pub last: Shot, pub shot: Shot,
}

impl Chase {
    pub fn new(c: &Vehicle) -> Chase {
        let at = anchor(c, 0.);
        let mut s = Chase { trail: [-5., -4., -3., -2., -1.].map(|k| add(at, c.z, k)), up: c.y, head: c.z, pull: c.z, fast: 1., sure: 1., vel: c.vel, back: add(at, c.z, -c.p(302)), rate: len(c.vel) / c.p(311), ..Default::default() };
        s.step(c); s.last = s.shot;
        s
    }

    pub fn step(&mut self, c: &Vehicle) {
        let p = |i| c.p(i); let v = c.vel; let speed = len(v); let (x, z) = (c.x, c.z);
        // when pulling away the point runs ahead of the car by up to p601 metres, at speed it comes back
        self.shift += ((1. - self.fast) * p(601) * (dot(v, z) / 20.).min(1.) - self.shift) * 0.05;
        let at = anchor(c, self.shift);

        // pitch comes from the path over the last 5 points, one per metre, not from the body: nose dive does not rock the camera
        let h = &mut self.trail; let step = add(at, h[4], -1.); let far = len(step);
        if far > 30. { *self = Chase::new(c); return; } // the car was moved
        let mut way = if far > 1. { h.rotate_left(1); h[4] = at; add(h[4], h[0], -1.) } else { add(add(add(h[4], h[0], -1.), add(h[1], h[0], -1.), -far), step, 1.) }.map(|x| x / 4.);
        if way[0] * way[0] + way[2] * way[2] < 0.1 { way = add(way, z, 0.25); }
        let side = cross([0., 1., 0.], way);
        if way[1] > 0. { way[1] *= 0.75; }
        let mut up = ease(cross(way, side), self.up, 0.75);
        if speed < 3. && c.down > 2 { // almost standing: settle to the slope of the road
            let n = norm(c.wheels.iter().filter(|w| w.load != 0.).filter_map(|w| w.ground).fold([0.; 3], |s, g| add(s, g.n, 1.)));
            if n[1] > 0.7 { up = ease(up, n, 0.1 * (1. - speed / 3.)); }
        }
        up = norm(up);
        let mut left = cross(up, z); left[1] = 0.; left = norm(left);
        let front = norm(cross(left, up)); up = cross(front, left); self.up = up;

        // heading: the smoothed front of the car; in the air and in a spin it trails behind as if on a string
        let ahead = clamp((dot(front, v) / speed.max(1.) + 0.3) / 0.2, 0., 1.) * clamp((speed - 10.) / 10., 0., 1.);
        self.head = norm(ease(self.head, front, 0.0328));
        self.fast += (ahead - self.fast) * if ahead > self.fast { 0.01 } else { 0.25 };
        let calm = if c.y[1] > 0.2 { 1. } else { 0. } * clamp(1. - (c.ang[1].abs() - 1.5) * 0.5, 0., 1.) * c.down.min(1) as f64;
        self.sure += (calm - self.sure) * if calm > self.sure { 0.01 } else { 0.25 };
        let sure = if self.sure < 0.05 { 0. } else { self.sure }; let rope = add(at, self.back, -1.);
        self.pull = norm(ease(self.pull, norm(add(rope, up, -dot(rope, up))), 0.0328));
        let dir = if sure >= 0.99 { self.head } else if sure <= 0.01 { self.pull } else { norm(ease(self.pull, self.head, sure)) };
        self.back = add(at, dir, -p(302));

        // in a slide it looks 0.3 of the angle towards the direction of travel
        let mut want = 0.;
        if speed >= 10. {
            let on = dot(v, z) / speed; let mut a = clamp(dot(v, x) / speed, -1., 1.).asin(); let mut f = speed;
            if on < 0. { a = if a < 0. { -PI } else { PI } - a; f *= clamp(on + 1., 0., 1.); }
            want = clamp((f - 10.) * 0.05, 0., 1.) * a * 0.3;
        }
        self.turn = wrap(self.turn + wrap(want - self.turn) * 0.25);
        let yaw = self.turn * sure; let seen = add(add([0.; 3], dir, yaw.cos()), cross(up, dir), yaw.sin());

        // speed: the field of view grows and the camera moves closer by p600
        self.rate += (if speed < 1. { 0. } else { speed / p(311) } - self.rate) * 0.1;
        // shake: vertical acceleration of the car and roughness of the road
        let mut lift = (v[1] - self.vel[1]) / CAM_STEP; self.vel = v;
        if sure >= 0.75 { lift += (noise(at[0] * 0.2, at[2] * 0.2) * 1.5).max(0.) * speed; }
        self.jolt += (lift - self.jolt) * 0.015;
        let bob = -0.01 * self.jolt;

        self.last = self.shot;
        self.shot = Shot {
            base: add(at, c.pos, -1.), dir, up, yaw, rate: self.rate, to: [0., p(304), p(305)],
            from: [0., p(301) + bob * if bob < 0. { 1. } else { 3. }, p(302) - clamp(self.rate, 0., 1.) * p(600) + self.shift * dot(seen, z)],
        };
    }

    /// Position of the camera and of the point it looks at, relative to the centre of mass. yaw, pitch: looking around with the mouse.
    /// part (0-1): the moment between the last two steps. Without it the picture jumps at 144 Hz.
    pub fn view(&self, c: &Vehicle, part: f64, yaw: f64, pitch: f64) -> Seen {
        let (s, e) = (&self.last, &self.shot); let base = ease(s.base, e.base, part); let from = ease(s.from, e.from, part); let n = norm(ease(s.up, e.up, part));
        let back = mulk(norm(ease(s.dir, e.dir, part)), -1.); let x = norm(cross([0., 1., 0.], back)); let y = cross(back, x);
        let a = s.yaw + wrap(e.yaw - s.yaw) * part + yaw;
        let place = |l: V3| {
            let (up, z) = (l[1] * pitch.cos() + l[2] * pitch.sin(), l[2] * pitch.cos() - l[1] * pitch.sin());
            let q = add(add(add([0.; 3], x, l[0]), y, up), back, z); // from here on: rotation around the camera's own "up" axis
            add(base, add(add(mulk(q, a.cos()), cross(n, q), a.sin()), n, dot(n, q) * (1. - a.cos())), 1.)
        };
        Seen { eye: place(from), at: place(e.to), base, fov: fov(c, mix(s.rate, e.rate, part)) }
    }
}

/// The point the camera follows: middle of the model moved by p598, p599
fn anchor(c: &Vehicle, shift: f64) -> V3 { c.world([-c.com[0], c.p(599) - c.com[1], c.p(598) + shift - c.com[2]]) }

/// Horizontal field of view for a 16:9 picture, in degrees
fn fov(c: &Vehicle, x: f64) -> f64 {
    let p = |i| c.p(i); let k = p(602); let (a, b) = (clamp(x / k, 0., 1.), clamp((x - k) / (1. - k), 0., 1.));
    (p(308) + (b * b * (1. - p(603)) + (1. - (1. - a).powi(2)) * p(603)) * (p(309) - p(308))).min(130.)
}
