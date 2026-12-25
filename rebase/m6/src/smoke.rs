//! Tyre smoke. From m1/viewer/smoke.js. The picture is the game's (SfxParticles.fchunk, the texture of its burnout material, 4 variants side by side).
//! How much smoke there is and how it moves is mine: the game's particle settings are not decoded.
use crate::{gl::*, math::*, png::Image, vehicle::Vehicle};
use std::collections::VecDeque;

const MAX: usize = 420;
const VS: &str = "
layout(location=0) in vec3 pos; layout(location=1) in vec4 look; layout(location=2) in vec2 fade; uniform mat4 vp; uniform vec3 right, up; out vec2 T; out float A;
void main(){ vec2 c=vec2(gl_VertexID&1,gl_VertexID>>1); vec2 q=c*2.-1.; float s=sin(look.y), k=cos(look.y); q=mat2(k,s,-s,k)*q*look.x;
  T=vec2((look.z+mix(.03,.97,c.x))*.25,1.-c.y); A=fade.x; gl_Position=vp*vec4(pos+right*q.x+up*q.y,1.); }";
const FS: &str = "in vec2 T; in float A; out vec4 o; uniform sampler2D tex; uniform vec3 light;
void main(){ vec4 t=texture(tex,T); float a=t.a*A; o=vec4(light*mix(.75,1.,t.r)*a,a); }";

pub struct Random(pub u64);
impl Random { pub fn next(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } }

struct Puff { p: V3, v: V3, t: f64, life: f64, r: f64, grow: f64, turn: f64, spin: f64, kind: f64, a: f64 }
pub struct Smoke { prog: Program, tex: u32, vao: u32, buf: u32, list: VecDeque<Puff>, owed: [f64; 4], rnd: Random }
impl Smoke {
    pub fn new(img: &Image) -> Result<Smoke, String> {
        let tex = picture(img.w, img.h, &img.px, RGBA8); clamp_edges(TEXTURE_2D); let (vao, buf) = mesh(&[], MAX * 36, DYNAMIC_DRAW, 36, &[(3, FLOAT, false, 0), (4, FLOAT, false, 12), (2, FLOAT, false, 28)]);
        for i in 0..3 { gl().VertexAttribDivisor(i, 1); } gl().BindVertexArray(0);
        Ok(Smoke { prog: Program::new(VS, FS)?, tex, vao, buf, list: VecDeque::new(), owed: [0.; 4], rnd: Random(0x2545F4914F6CDD1D) })
    }
    pub fn clear(&mut self) { self.list.clear(); }
    /// Wheels carry `smoke` (0-1, the game's own formula) and `spot`, the point of contact
    pub fn step(&mut self, car: &Vehicle, dt: f64) {
        if dt <= 0. { return; }
        let r = &mut self.rnd;
        for (w, owed) in car.wheels.iter().zip(&mut self.owed) {
            let much = if w.touch && w.ground.is_some_and(|g| g.kind == 5) && w.smoke > 0.1 { w.smoke } else { 0. }; let Some(spot) = w.spot.filter(|_| much > 0.) else { *owed = 0.; continue };
            *owed += dt * (14. + 46. * much);
            while *owed >= 1. {
                *owed -= 1.; if self.list.len() >= MAX { self.list.pop_front(); }
                let mut wide = |a: f64| (r.next() - 0.5) * 2. * a; let (px, pz, vx, vz, spin) = (wide(0.12), wide(0.12), wide(0.5), wide(0.5), wide(0.7)); let back = r.next() * dt; // spread along the way travelled during the frame
                let p = add(spot, car.vel, -back);
                self.list.push_back(Puff { p: [p[0] + px, p[1] + 0.12, p[2] + pz], v: [car.vel[0] * 0.16 + vx, 0.5 + r.next() * 0.5, car.vel[2] * 0.16 + vz], t: 0., life: 1.1 + r.next() * 1.1, r: 0.22 + r.next() * 0.12, grow: 1. + r.next() * 0.7,
                    turn: r.next() * 6.3, spin, kind: (r.next() * 4.).floor(), a: 0.1 + 0.3 * much });
            }
        }
        let drag = (-1.6 * dt).exp();
        for q in &mut self.list { q.t += dt; q.turn += q.spin * dt; q.v[0] *= drag; q.v[2] *= drag; q.p = add(q.p, q.v, dt); }
        self.list.retain(|q| q.t < q.life);
    }
    pub fn draw(&self, cam: &View, eye: V3, right: V3, up: V3) {
        if self.list.is_empty() { return; }
        let mut all: Vec<(f64, &Puff)> = self.list.iter().map(|q| (len(sub(q.p, eye)), q)).collect(); all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let d: Vec<f32> = all.iter().flat_map(|(far, q)| {
            let x = q.t / q.life; let near = clamp((far - 0.6) / 2., 0., 1.); // no big sheet of smoke right in front of the lens
            [q.p[0], q.p[1], q.p[2], q.r + q.grow * x.sqrt(), q.turn, q.kind, 0., q.a * (x * 8.).min(1.) * (1. - x).powf(1.4) * near, 0.].map(|v| v as f32)
        }).collect();
        let g = gl(); g.Enable(DEPTH_TEST); g.DepthMask(0); g.Enable(BLEND); g.BlendFunc(ONE, ONE_MINUS_SRC_ALPHA); g.Disable(CULL_FACE); let p = self.prog.on();
        p.m4("vp", &cam.vp); p.v3("right", right); p.v3("up", up); p.v3("light", [0.5; 3]); p.tex(0, "tex", self.tex);
        g.BindVertexArray(self.vao); g.BindBuffer(ARRAY_BUFFER, self.buf); g.BufferSubData(ARRAY_BUFFER, 0, d.len() as isize * 4, floats(&d).as_ptr().cast()); g.DrawArraysInstanced(TRIANGLE_STRIP, 0, 4, all.len() as i32);
        g.BindVertexArray(0); g.Disable(BLEND); g.DepthMask(1);
    }
}
