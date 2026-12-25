//! Draws the car and its shadow. From m1/viewer/carmodel.js and drive.js, shaders unchanged. Lighting and material formulas: the game's shaders as described in
//! driversf-forza (MIT), research/paint-re.md, "ClearDay" constants. The sky in the reflections and the shadow under the car are mine.
use crate::{city::Light, collision::Land, gl::*, json::Json, math::*, png, screen::SKY, vehicle::Vehicle};

const VS: &str = "
layout(location=0) in vec3 pos; layout(location=1) in vec3 nrm; layout(location=2) in vec2 uv; layout(location=3) in float ao;
uniform mat4 vp, model; uniform float push; out vec3 P,N; out vec2 T; out float A;
void main(){ P=(model*vec4(pos,1.)).xyz; N=mat3(model)*nrm; T=uv; A=ao; gl_Position=vp*vec4(P,1.); gl_Position.z+=push*gl_Position.w; }";
const FS_HEAD: &str = "
in vec3 P,N; in vec2 T; in float A; out vec4 o;
uniform vec3 eye, sunDir, specDir, c2, c3, base; uniform vec4 paintK, coat; // power,bias,refl,reflPower | sheen,sheenPower
uniform sampler2D tex; uniform int prog; uniform bool hasTex, packed_;
uniform sampler2D lightMap; uniform vec2 cell; // city shadow: light map of the cell seen from above
uniform vec4 specK; uniform vec3 reflK; // spec,power,mask | reflection,f0,power";
const FS: &str = "
const vec3 SUN=vec3(3.,2.923,2.554), SPEC=vec3(40.,39.125,30.194);
void main(){
  vec3 E=normalize(eye-P), n=normalize(N);
  if(dot(n,E)<0. && !gl_FrontFacing) n=-n;
  float ne=clamp(dot(n,E),0.,1.), ao=clamp(A,0.,1.);
  vec4 t = hasTex ? texture(tex,T) : vec4(base,1.);
  vec3 R=reflect(-E,n); float RL=max(dot(R,specDir),1e-4);
  vec3 ambDir=normalize(vec3(sunDir.x,sunDir.y,-sunDir.z));
  float dirA=1.+.66*(ao-1.);
  vec2 m=texture(lightMap,(P.xz-cell+8.)/528.).rg; ao*=m.r; dirA*=min(m.g*2.,1.);
  vec3 light = ao*(vec3(.147,.170,.2)*dot(n,ambDir)+vec3(.454,.517,.6)) + max(dot(n,sunDir),0.)*SUN*dirA;
  vec3 env=sky(R);
  if(prog==0){            // paint
    float f=paintK.y+(1.-paintK.y)*pow(max(1e-4,1.-ne),paintK.x);
    vec3 a=t.r*(1.+t.b*(mix(c2,c3,f)-1.));
    vec3 s=dirA*SPEC*t.g*(pow(RL,1500.)+coat.x*pow(RL,coat.y)*t.b*a);
    float fr=max(.025,pow(1.-ne,paintK.w)-.5);
    vec3 r=clamp(t.g*fr*paintK.z*(.638*dirA+.112*ao+.25)*3.*env,0.,1.);
    o=vec4(min(light*a+s+r,6.),1.);
  } else if(prog==1){     // glass: blue channel = opacity, green = reflection
    float fr=max(.02,.25*(pow(1.-ne,2.)+.1));
    vec3 s=SPEC*t.g*pow(RL,1500.);
    o=vec4(light*t.r*t.b+env*t.g*fr+s, t.b);
  } else {
    vec3 a=packed_?t.rrr:t.rgb;
    float m = specK.z<.5?1.:(specK.z<1.5?t.g:t.a);
    float fr=reflK.y+(1.-reflK.y)*pow(1.-ne,reflK.z);
    vec3 r=env*fr*reflK.x*t.g*mix(.35,1.,ao);
    float k=prog==3?t.a:1.; // decal: opacity from the alpha channel
    if(k<.02) discard;      // g_hAlphaTestRefValue from the GLOBAL_props material
    o=vec4(min(light*a+dirA*SPEC*specK.x*m*pow(RL,specK.y)+r,6.)*k,k);
  }
}";
const SHADOW_VS: &str = "
layout(location=0) in vec3 pos; layout(location=1) in vec2 loc; uniform mat4 vp; uniform float push; out vec2 L; out vec3 P;
void main(){ L=loc; P=pos; gl_Position=vp*vec4(pos,1.); gl_Position.z-=push*gl_Position.w; }";
const SHADOW_FS: &str = "
in vec2 L; in vec3 P; out vec4 o; uniform vec2 half_, sweep, cell; uniform sampler2D lightMap;
float box(vec2 p, vec2 h){ vec2 d=abs(p)-h; return length(max(d,0.))+min(max(d.x,d.y),0.); }
void main(){
  float sun=min(texture(lightMap,(P.xz-cell+8.)/528.).g*2.,1.), s=1e3;
  for(int i=0;i<8;i++){ float t=float(i)/7.; s=min(s,box(L-sweep*t, half_*mix(1.,.72,t))); } // the body of the car swept along the sun rays
  float near=1.-smoothstep(-.35,.45,box(L,half_-.1));
  o=vec4(0.,0.,0.,1.-(1.-.62*near)*(1.-.62*sun*(1.-smoothstep(-.08,.12,s))));
}";

/// How the car stands at the drawn moment, between two steps of the physics
pub struct Pose { pub part: f64, pub pos: V3, pub x: V3, pub y: V3, pub z: V3, pub steer: f64, pub wheels: Vec<[f64; 2]> } // wheels: height, turn

struct Material { prog: i32, inside: bool, tex: Option<u32>, packed: bool, spec: [f64; 4], reflect: V3, colour: V3, vao: u32, buf: u32, groups: Vec<(i32, i32, i32)> } // groups: wheel (-1: body), first vertex, count
pub struct Model { materials: Vec<Material>, textures: Vec<u32>, paint: [V3; 2], paint_k: [f64; 4], coat: [f64; 4], pub max: V3, pub hub_y: f64, hubs: Vec<V3> }

impl Model {
    pub fn load(c: &Json) -> Result<Model, String> {
        let mut textures = vec![];
        for t in c["textures"].arr() { let i = png::read(&png::base64(t.str()))?; textures.push(picture(i.w, i.h, &i.px, SRGB8_ALPHA8)); gl().TexParameterf(TEXTURE_2D, TEXTURE_MAX_ANISOTROPY, 8.); }
        let mut materials: Vec<Material> = c["materials"].arr().iter().map(|m| {
            let v = png::base64(m["verts"].str()); let (vao, buf) = mesh(&v, v.len(), STATIC_DRAW, 36, &[(3, FLOAT, false, 0), (3, FLOAT, false, 12), (2, FLOAT, false, 24), (1, FLOAT, false, 32)]); let kind = m["program"].str();
            Material { prog: match kind { "paint" => 0, "glass" => 1, "decal" => 3, _ => 2 }, inside: m["inside"].b(), tex: textures.get(m["tex"].f() as i32 as usize).copied(), packed: m["packed"].b(), vao, buf,
                spec: [m["spec"].f(), m["specPower"].f(), match m["specMask"].str() { "g" => 1., "a" => 2., _ => 0. }, 0.], reflect: [m["reflect"].f(), m["f0"].f(), m["fresnelPower"].f()], colour: m["color"].v3(),
                groups: m["groups"].arr().iter().map(|g| (g[0].f() as i32, g[1].f() as i32 * 3, g[2].f() as i32 * 3)).collect() }
        }).collect();
        materials.sort_by_key(|m| match m.prog { 3 => 1, 1 => 2, _ => 0 }); // transparent ones last
        gl().BindVertexArray(0); let k = &c["paints"][0]; let known = !k.is_null(); let or = |n: &str, d: f64| if known { k[n].f() } else { d }; let red = [0.3, 0.02, 0.02];
        Ok(Model { materials, textures, paint: if known { [k["c2"].v3(), k["c3"].v3()] } else { [red; 2] }, paint_k: [or("power", 1.), or("bias", 0.), or("refl", 0.5), or("reflPower", 1.)], coat: [or("sheen", 0.1), or("sheenPower", 5.), 0., 0.],
            max: c["max"].v3(), hub_y: c["drive"]["hubY"].f(), hubs: c["drive"]["wheels"].arr().iter().map(|w| w["hub"].v3()).collect() })
    }
    /// Places of the body and the wheels
    fn poses(&self, c: &Vehicle, s: &Pose) -> (M4, Vec<M4>) {
        let body = matrix(s.x, s.y, s.z, sub(s.pos, add(add(mulk(s.x, c.com[0]), s.y, c.com[1]), s.z, c.com[2])));
        let wheels = c.wheels.iter().zip(&s.wheels).zip(&self.hubs).map(|((w, &[up, spin]), &h)| {
            let (a, k) = (if w.front { s.steer } else { 0. }, spin);
            let turn = matrix([a.cos(), 0., -a.sin()], [0., 1., 0.], [a.sin(), 0., a.cos()], [h[0], self.hub_y + up, h[2]]); let roll = matrix([1., 0., 0.], [0., k.cos(), k.sin()], [0., -k.sin(), k.cos()], [0.; 3]);
            mul(&mul(&mul(&body, &turn), &roll), &matrix([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], mulk(h, -1.)))
        }).collect();
        (body, wheels)
    }
}
impl Drop for Model {
    fn drop(&mut self) { for m in &self.materials { gl().DeleteBuffers(1, &m.buf); gl().DeleteVertexArrays(1, &m.vao); } gl().DeleteTextures(self.textures.len() as i32, self.textures.as_ptr()); }
}

const NX: usize = 7; const NZ: usize = 11;
pub struct CarPainter { prog: Program, shadow: Program, vao: u32, buf: u32 }
impl CarPainter {
    pub fn new() -> Result<CarPainter, String> {
        let (vao, buf) = mesh(&[], NX * NZ * 20, DYNAMIC_DRAW, 20, &[(3, FLOAT, false, 0), (2, FLOAT, false, 12)]); let mut t: Vec<u16> = vec![];
        for j in 0..NZ - 1 { for i in 0..NX - 1 { let a = (j * NX + i) as u16; let n = NX as u16; t.extend([a, a + 1, a + n, a + 1, a + n + 1, a + n]); } }
        gl().BindBuffer(ELEMENT_ARRAY_BUFFER, make(Gl::GenBuffers)); gl().BufferData(ELEMENT_ARRAY_BUFFER, t.len() as isize * 2, t.as_ptr().cast(), STATIC_DRAW); gl().BindVertexArray(0);
        Ok(CarPainter { prog: Program::new(VS, &format!("{FS_HEAD}{SKY}{FS}"))?, shadow: Program::new(SHADOW_VS, SHADOW_FS)?, vao, buf })
    }
    /// d: camera distance
    pub fn draw(&self, model: &Model, car: &Vehicle, pose: &Pose, cam: &View, eye: V3, d: f64, near: f64, light: Light) {
        let g = gl(); g.Enable(DEPTH_TEST); g.Disable(CULL_FACE); let p = self.prog.on(); let (body, wheels) = model.poses(car, pose);
        p.m4("vp", &cam.vp); p.v3("eye", eye); p.tex(1, "lightMap", light.tex); p.v2("cell", light.cell); p.v3("sunDir", norm([0.25, 0.76, -0.6])); p.v3("specDir", norm([0.384, 0.768, -0.512]));
        p.v3("c2", model.paint[0]); p.v3("c3", model.paint[1]); p.v4("paintK", model.paint_k); p.v4("coat", model.coat);
        for m in &model.materials {
            if m.prog == 1 || m.prog == 3 { g.Enable(BLEND); g.BlendFunc(ONE, ONE_MINUS_SRC_ALPHA); g.DepthMask(0); }
            p.i("prog", m.prog); p.f("push", 2. * near * if m.inside { 0.06 } else if m.prog == 3 { -0.004 } else { 0. } / (d * d)); // interior 6 cm farther, decals 4 mm closer
            p.b("hasTex", m.tex.is_some()); p.b("packed_", m.packed); p.v3("base", m.colour); p.v4("specK", m.spec); p.v3("reflK", m.reflect); if let Some(t) = m.tex { p.tex(0, "tex", t); }
            g.BindVertexArray(m.vao);
            for &(wheel, first, count) in &m.groups { p.m4("model", if wheel < 0 { &body } else { &wheels[wheel as usize] }); g.DrawArrays(TRIANGLES, first, count); }
        }
        g.Disable(BLEND); g.DepthMask(1); g.BindVertexArray(0);
    }
    pub fn draw_shadow(&self, land: &dyn Land, c: &Vehicle, s: &Pose, cam: &View, d: f64, near: f64, light: Light) {
        let (hx, hz, mz) = ((c.hi[0] - c.lo[0]) / 2., (c.hi[2] - c.lo[2]) / 2., (c.hi[2] + c.lo[2]) / 2.); let f = norm([s.z[0], 0., s.z[2]]); let l = [f[2], 0., -f[0]]; let tall = c.hi[1] - c.lo[1] - 0.3; let pos = s.pos;
        let sun = [-0.25 / 0.76 * tall, 0., 0.6 / 0.76 * tall]; let mut out: Vec<f32> = vec![]; // how far the roof's shadow moves along the ground
        for j in 0..NZ { for i in 0..NX {
            let a = (i as f64 / (NX - 1) as f64 * 2. - 1.) * (hx + tall + 0.5); let b = (j as f64 / (NZ - 1) as f64 * 2. - 1.) * (hz + tall + 0.5);
            let (x, z) = (pos[0] + l[0] * a + f[0] * (b + mz), pos[2] + l[2] * a + f[2] * (b + mz)); let h = land.ground(x, z, pos[1] + 0.4).filter(|q| pos[1] - q.h < 4.).map_or(pos[1] + c.lo[1], |q| q.h);
            out.extend([x, h + 0.012, z, a, b].map(|q| q as f32));
        } }
        let g = gl(); g.Enable(DEPTH_TEST); g.DepthMask(0); g.Enable(BLEND); g.BlendFunc(ONE, ONE_MINUS_SRC_ALPHA); let p = self.shadow.on();
        p.m4("vp", &cam.vp); p.f("push", 2. * near * 0.12 / (d * d)); p.v2("half_", [hx, hz]); p.v2("sweep", [dot(sun, l), dot(sun, f)]); p.tex(1, "lightMap", light.tex); p.v2("cell", light.cell); // 12 cm closer: the shadow mesh cuts through kerbs
        g.BindVertexArray(self.vao); g.BindBuffer(ARRAY_BUFFER, self.buf); g.BufferSubData(ARRAY_BUFFER, 0, out.len() as isize * 4, floats(&out).as_ptr().cast());
        g.DrawElements(TRIANGLES, ((NX - 1) * (NZ - 1) * 6) as i32, UNSIGNED_SHORT, std::ptr::null()); g.BindVertexArray(0); g.Disable(BLEND); g.DepthMask(1);
    }
}
