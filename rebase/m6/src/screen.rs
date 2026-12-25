//! Render targets, the sky and the picture effects of the game. From m1/viewer/gl.js, shaders unchanged.
//! Order and formulas: the game's post-processing shaders in SfxMisc.fchunk, values of the "ClearDay" mood.
use crate::{gl::*, math::{View, V3}, png};
use std::time::Instant;

pub const SKY: &str = "
vec3 sky(vec3 d){
  vec3 s = mix(vec3(.75,.80,.86), vec3(.20,.33,.58), pow(clamp(d.y,0.,1.),.55));
  vec3 g = mix(vec3(.20,.18,.16), vec3(.07,.065,.06), clamp(-d.y*2.,0.,1.));
  return mix(g, s, smoothstep(-.03,.03,d.y));
}";
const QUAD: &str = "out vec2 q; void main(){ q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.; gl_Position=vec4(q*2.-1.,1.,1.); }";
const LOG: &str = "in vec2 q; out vec4 o; uniform sampler2D src; void main(){ o=vec4(log(dot(min(texture(src,q).rgb,6.),vec3(.2125,.7154,.0721))+1e-5)); }"; // average brightness: mean of the logarithms, the last mip level is the result
const ADAPT: &str = "out vec4 o; uniform sampler2D src; uniform float k; void main(){ o=vec4(vec3(exp(textureLod(src,vec2(.5),8.).r)),k); }";
const BRIGHT: &str = "in vec2 q; out vec4 o; uniform sampler2D src,mean; void main(){ vec3 c=min(texture(src,q).rgb,6.); float y=max(dot(c,vec3(.299,.587,.114)),1e-4);
    o=vec4(c*clamp(y-texelFetch(mean,ivec2(0),0).r-.5,0.,1.)/y,1.); }"; // what glows: only the part brighter than the average + 0.5
const BLUR: &str = "in vec2 q; out vec4 o; uniform sampler2D src; uniform vec2 dir; uniform vec2 tap[4];
    void main(){ vec3 c=texture(src,q).rgb*tap[0].y; for(int i=1;i<4;i++) c+=(texture(src,q+dir*tap[i].x).rgb+texture(src,q-dir*tap[i].x).rgb)*tap[i].y; o=vec4(c,1.); }";
const LAST: &str = "in vec2 q; out vec4 o; uniform sampler2D src,mean,glow,noise; uniform sampler3D lut; uniform bool grade,full; uniform vec2 size,shift;
const float GREY=1.5, DARK=2., CLAMP=.3, WHITE=5., BLOOM=.1, VIGNETTE=.6, BORDER=40., GRAIN=.25, GRAIN_FROM=.3;
float srgb(float c){ return c<.0031308?c*12.92:1.055*pow(c,1./2.4)-.055; }
void main(){
  vec3 c=min(texture(src,q).rgb,6.); float e=1.7;
  if(full){ c+=texture(glow,q).rgb*BLOOM; e=DARK+(GREY-DARK)*clamp(1.5-CLAMP/(2.*max(texelFetch(mean,ivec2(0),0).r,1e-4)),0.,1.); }
  float L=dot(c,vec3(.2125,.7154,.0721));
  c=clamp(c*e*(1.+e*L/(WHITE*WHITE))/(1.+e*L),0.,1.);
  if(grade) c=texture(lut,c*15./16.+.5/16.).rgb;
  if(full){
    c*=1.+GRAIN*(texture(noise,gl_FragCoord.xy/128.+shift).r*2.-1.)/(dot(c,vec3(.2125,.7154,.0721))+GRAIN_FROM); // film grain, stronger in the dark
    vec2 p=gl_FragCoord.xy, d=max(max(1.-p/BORDER,1.-(size-p)/BORDER),0.); float v=clamp(1.-VIGNETTE*dot(d,d),0.,1.); c*=v*v; // dark frame, 40 pixels
  }
  o=vec4(srgb(c.r),srgb(c.g),srgb(c.b),1.);
}";
const ADAPT_RATE: f64 = 0.0247;

struct Target { w: i32, h: i32, f: u32, tex: u32 }
impl Target {
    fn new(w: i32, h: i32, levels: i32, format: i32) -> Result<Target, String> {
        let g = gl(); let t = Target { w, h, f: make(Gl::GenFramebuffers), tex: make(Gl::GenTextures) }; g.BindTexture(TEXTURE_2D, t.tex);
        for l in 0..levels { g.TexImage2D(TEXTURE_2D, l, format, (w >> l).max(1), (h >> l).max(1), 0, RGBA, FLOAT, std::ptr::null()); }
        param(TEXTURE_2D, TEXTURE_MAX_LEVEL, levels - 1); param(TEXTURE_2D, TEXTURE_MIN_FILTER, if levels > 1 { LINEAR_MIPMAP_NEAREST } else { LINEAR }); clamp_edges(TEXTURE_2D);
        g.BindFramebuffer(FRAMEBUFFER, t.f); g.FramebufferTexture2D(FRAMEBUFFER, COLOR_ATTACHMENT0, TEXTURE_2D, t.tex, 0); whole()?;
        g.ClearColor(0., 0., 0., 0.); g.Clear(COLOR_BUFFER_BIT); Ok(t)
    }
    fn free(&self) { gl().DeleteFramebuffers(1, &self.f); gl().DeleteTextures(1, &self.tex); }
}
fn whole() -> Result<(), String> { match gl().CheckFramebufferStatus(FRAMEBUFFER) { FRAMEBUFFER_COMPLETE => Ok(()), s => Err(format!("The graphics card refused a render target ({s:#x})")) } }

/// 7 samples that stand for 13 pixels: middle, then pairs taken with one sample between two pixels
fn taps(sigma: f64) -> [[f32; 2]; 4] {
    let g = |x: f64| (-x * x / 2. / sigma.powi(2)).exp(); let pair = |x: f64| { let (a, b) = (g(x), g(x + 1.)); [x + b / (a + b), a + b] };
    let t = [[0., g(0.)], pair(1.), pair(3.), pair(5.)]; let sum = t[0][1] + 2. * (t[1][1] + t[2][1] + t[3][1]); t.map(|[x, w]| [x as f32, (w / sum) as f32])
}

pub struct Screen {
    back: Program, log: Program, adapt: Program, bright: Program, blur: Program, last: Program, noise: u32, lut: u32, logs: Target, mean: Target, levels: Vec<[Target; 2]>, down: [[f32; 2]; 4], up: [[f32; 2]; 4],
    empty: u32, seen: Option<Instant>, pub w: i32, pub h: i32, msaa: u32, stores: [u32; 2], resolve: Option<Target>, shot: Option<Target>,
}
impl Screen {
    pub fn new(lut: &[u8], noise: &[u8]) -> Result<Screen, String> {
        if lut.len() != 16 * 16 * 16 * 3 || noise.len() != 128 * 128 { return Err("cars/index.js: wrong colour table or grain. Run export_car.py".into()); }
        let g = gl(); g.PixelStorei(UNPACK_ALIGNMENT, 1); let empty = make(Gl::GenVertexArrays); let n = make(Gl::GenTextures);
        g.BindTexture(TEXTURE_2D, n); g.TexImage2D(TEXTURE_2D, 0, R8, 128, 128, 0, RED, UNSIGNED_BYTE, noise.as_ptr().cast()); param(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR);
        let l = make(Gl::GenTextures); g.BindTexture(TEXTURE_3D, l); g.TexImage3D(TEXTURE_3D, 0, RGB8, 16, 16, 16, 0, RGB, UNSIGNED_BYTE, lut.as_ptr().cast());
        for k in [TEXTURE_WRAP_S, TEXTURE_WRAP_T, TEXTURE_WRAP_R] { param(TEXTURE_3D, k, CLAMP_TO_EDGE); } param(TEXTURE_3D, TEXTURE_MIN_FILTER, LINEAR);
        let half = RGBA16F as i32; let mut levels = vec![];
        for (w, h) in [(320, 176), (160, 88), (80, 44), (40, 22)] { levels.push([Target::new(w, h, 1, half)?, Target::new(w, h, 1, half)?]); } // picture and a spare one for the other direction
        let back = format!("in vec2 q; out vec4 o; uniform mat4 inv; uniform vec3 eye; {SKY}\nvoid main(){{ vec4 w=inv*vec4(q*2.-1.,1.,1.); vec3 d=normalize(w.xyz/w.w-eye); d.y=max(d.y,.03); o=vec4(sky(d),1.); }}");
        let p = |fs| Program::new(QUAD, fs);
        Ok(Screen { back: p(&back)?, log: p(LOG)?, adapt: p(ADAPT)?, bright: p(BRIGHT)?, blur: p(BLUR)?, last: p(LAST)?, noise: n, lut: l, logs: Target::new(256, 256, 9, half)?, mean: Target::new(1, 1, 1, half)?, levels, down: taps(2.), up: taps(3.),
            empty, seen: None, w: 0, h: 0, msaa: 0, stores: [0; 2], resolve: None, shot: None })
    }
    pub fn resize(&mut self, w: i32, h: i32) -> Result<(), String> {
        if (w, h) == (self.w, self.h) { return Ok(()); }
        let g = gl(); if let Some(r) = self.resolve.take() { r.free(); g.DeleteFramebuffers(1, &self.msaa); g.DeleteRenderbuffers(2, self.stores.as_ptr()); }
        self.w = w; self.h = h; self.msaa = make(Gl::GenFramebuffers); self.stores = [make(Gl::GenRenderbuffers), make(Gl::GenRenderbuffers)]; g.BindFramebuffer(FRAMEBUFFER, self.msaa);
        for (r, format, at) in [(self.stores[0], RGBA16F, COLOR_ATTACHMENT0), (self.stores[1], DEPTH_COMPONENT24, DEPTH_ATTACHMENT)] {
            g.BindRenderbuffer(RENDERBUFFER, r); g.RenderbufferStorageMultisample(RENDERBUFFER, 4, format, w, h); g.FramebufferRenderbuffer(FRAMEBUFFER, at, RENDERBUFFER, r);
        }
        whole()?; self.resolve = Some(Target::new(w, h, 1, RGBA16F as i32)?); Ok(())
    }
    /// From now on the finished picture goes to a hidden image, to be read with `picture`
    pub fn hide(&mut self) -> Result<(), String> { self.shot = Some(Target::new(self.w, self.h, 1, RGBA8)?); Ok(()) }
    pub fn picture(&self) -> png::Image {
        let (w, h) = (self.w as usize, self.h as usize); let mut px = vec![0u8; w * h * 4]; gl().BindFramebuffer(FRAMEBUFFER, self.shot.as_ref().map_or(0, |t| t.f)); gl().ReadPixels(0, 0, self.w, self.h, RGBA, UNSIGNED_BYTE, px.as_mut_ptr().cast());
        png::Image { w, h, px: px.chunks_exact(w * 4).rev().flatten().copied().collect() }
    }

    /// Clears the buffer and draws the sky
    pub fn begin(&self, cam: &View, eye: V3) {
        let g = gl(); g.BindFramebuffer(FRAMEBUFFER, self.msaa); g.Viewport(0, 0, self.w, self.h); g.DepthMask(1); g.ClearColor(0., 0., 0., 0.); g.Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT);
        for c in [BLEND, DEPTH_TEST, CULL_FACE] { g.Disable(c); }
        let p = self.back.on(); p.m4("inv", &cam.inv); p.v3("eye", eye); g.BindVertexArray(self.empty); g.DrawArrays(TRIANGLES, 0, 3);
    }
    fn pass(&self, p: &Program, to: Option<&Target>, textures: &[(&str, u32)], more: impl FnOnce(&Program)) {
        let g = gl(); let to = to.or(self.shot.as_ref()); g.BindFramebuffer(FRAMEBUFFER, to.map_or(0, |t| t.f)); g.Viewport(0, 0, to.map_or(self.w, |t| t.w), to.map_or(self.h, |t| t.h)); p.on();
        for (i, (n, t)) in textures.iter().enumerate() { p.tex(i as u32, n, *t); } more(p); g.DrawArrays(TRIANGLES, 0, 3);
    }
    fn blurred(&self, from: &Target, [to, spare]: &[Target; 2], taps: &[[f32; 2]; 4]) {
        self.pass(&self.blur, Some(spare), &[("src", from.tex)], |p| { p.v2("dir", [1. / spare.w as f64, 0.]); p.pairs("tap", taps); });
        self.pass(&self.blur, Some(to), &[("src", spare.tex)], |p| { p.v2("dir", [0., 1. / to.h as f64]); p.pairs("tap", taps); });
    }
    /// Resolves MSAA, then the game's tone curve and its colour table. effects: also the exposure, glow, film grain and dark frame. shift: where the grain starts
    pub fn present(&mut self, effects: bool, shift: [f64; 2]) {
        let Some(resolve) = &self.resolve else { return }; let g = gl(); g.BindVertexArray(self.empty); g.Disable(BLEND); g.DepthMask(1);
        g.BindFramebuffer(READ_FRAMEBUFFER, self.msaa); g.BindFramebuffer(DRAW_FRAMEBUFFER, resolve.f); g.BlitFramebuffer(0, 0, self.w, self.h, 0, 0, self.w, self.h, COLOR_BUFFER_BIT, NEAREST as u32); g.Disable(DEPTH_TEST);
        if effects {
            let frames = self.seen.map_or(1e3, |t| t.elapsed().as_secs_f64() * 60.); self.seen = Some(Instant::now()); // the game's rate is per frame; taken as 60 a second
            self.pass(&self.log, Some(&self.logs), &[("src", resolve.tex)], |_| {}); g.ActiveTexture(TEXTURE0); g.BindTexture(TEXTURE_2D, self.logs.tex); g.GenerateMipmap(TEXTURE_2D);
            g.Enable(BLEND); g.BlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA); self.pass(&self.adapt, Some(&self.mean), &[("src", self.logs.tex)], |p| p.f("k", 1. - (1. - ADAPT_RATE).powf(frames))); g.Disable(BLEND);
            self.pass(&self.bright, Some(&self.levels[0][0]), &[("src", resolve.tex), ("mean", self.mean.tex)], |_| {});
            for i in 1..4 { self.blurred(&self.levels[i - 1][0], &self.levels[i], &self.down); }
            for i in (0..3).rev() { self.blurred(&self.levels[i + 1][0], &self.levels[i], &self.up); }
        }
        self.pass(&self.last, None, &[("src", resolve.tex), ("mean", self.mean.tex), ("glow", self.levels[0][0].tex), ("noise", self.noise)], |p| {
            g.ActiveTexture(TEXTURE0 + 4); g.BindTexture(TEXTURE_3D, self.lut); p.i("lut", 4); p.b("grade", effects); p.b("full", effects); p.v2("size", [self.w as f64, self.h as f64]); p.v2("shift", shift);
        });
    }
}
