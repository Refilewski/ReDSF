// Shared by the car and city views: programs, buffers, camera, tone curve.
"use strict";
const $ = (id) => document.getElementById(id);
const fail = (m) => { $("err").textContent = m; throw new Error(m); };
// Where a data file is: a plain path here, a blob from the data file in the single-page version (share/build.py)
const asset = window.ASSET || ((path) => path);
const canvas = $("c");
const gl = canvas.getContext("webgl2", { antialias: false, preserveDrawingBuffer: true }) || fail("No WebGL2 support");
gl.getExtension("EXT_color_buffer_float") || fail("No support for rendering to float textures");
const aniso = gl.getExtension("EXT_texture_filter_anisotropic");

const bytes = (s) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
function program(vs, fs) {
  const p = gl.createProgram();
  for (const [t, src] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) {
    const s = gl.createShader(t);
    gl.shaderSource(s, "#version 300 es\nprecision highp float;precision highp sampler3D;\n" + src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) fail(gl.getShaderInfoLog(s));
    gl.attachShader(p, s);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) fail(gl.getProgramInfoLog(p));
  const u = {};
  for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) {
    const n = gl.getActiveUniform(p, i).name;
    u[n] = gl.getUniformLocation(p, n);
  }
  return { p, u };
}

const SKY = `
vec3 sky(vec3 d){
  vec3 s = mix(vec3(.75,.80,.86), vec3(.20,.33,.58), pow(clamp(d.y,0.,1.),.55));
  vec3 g = mix(vec3(.20,.18,.16), vec3(.07,.065,.06), clamp(-d.y*2.,0.,1.));
  return mix(g, s, smoothstep(-.03,.03,d.y));
}`;
const quad = "out vec2 q; void main(){ q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.; gl_Position=vec4(q*2.-1.,1.,1.); }";
const back = program(quad, `in vec2 q; out vec4 o; uniform mat4 inv; uniform vec3 eye; ${SKY}
void main(){ vec4 w=inv*vec4(q*2.-1.,1.,1.); vec3 d=normalize(w.xyz/w.w-eye); d.y=max(d.y,.03); o=vec4(sky(d),1.); }`);
// The picture effects of the game: its own order and formulas (post-processing shaders in SfxMisc.fchunk), values of the "ClearDay" mood.
const MOOD = { grey: 1.5, dark: 2, clamp: .3, white: 5, bloomFrom: .5, bloom: .1, vignette: .6, border: 40, grain: .25, grainFrom: .3, adapt: .0247 };
const CURVE = "float srgb(float c){ return c<.0031308?c*12.92:1.055*pow(c,1./2.4)-.055; }";
const fx = {
  // average brightness of the picture: mean of the logarithms, the last mip level is the result
  log: program(quad, "in vec2 q; out vec4 o; uniform sampler2D src; void main(){ o=vec4(log(dot(min(texture(src,q).rgb,6.),vec3(.2125,.7154,.0721))+1e-5)); }"),
  adapt: program(quad, "out vec4 o; uniform sampler2D src; uniform float k; void main(){ o=vec4(vec3(exp(textureLod(src,vec2(.5),8.).r)),k); }"),
  // what glows: only the part brighter than the average + 0.5
  bright: program(quad, `in vec2 q; out vec4 o; uniform sampler2D src,mean; void main(){ vec3 c=min(texture(src,q).rgb,6.); float y=max(dot(c,vec3(.299,.587,.114)),1e-4);
    o=vec4(c*clamp(y-texelFetch(mean,ivec2(0),0).r-${MOOD.bloomFrom},0.,1.)/y,1.); }`),
  blur: program(quad, `in vec2 q; out vec4 o; uniform sampler2D src; uniform vec2 dir; uniform vec2 tap[4];
    void main(){ vec3 c=texture(src,q).rgb*tap[0].y; for(int i=1;i<4;i++) c+=(texture(src,q+dir*tap[i].x).rgb+texture(src,q-dir*tap[i].x).rgb)*tap[i].y; o=vec4(c,1.); }`),
  last: program(quad, `in vec2 q; out vec4 o; uniform sampler2D src,mean,glow,noise; uniform sampler3D lut; uniform bool grade,full; uniform vec2 size,shift; ${CURVE}
void main(){
  vec3 c=min(texture(src,q).rgb,6.); float e=1.7;
  if(full){ c+=texture(glow,q).rgb*${MOOD.bloom}; e=${MOOD.dark.toFixed(1)}+${(MOOD.grey - MOOD.dark).toFixed(2)}*clamp(1.5-${MOOD.clamp}/(2.*max(texelFetch(mean,ivec2(0),0).r,1e-4)),0.,1.); }
  float L=dot(c,vec3(.2125,.7154,.0721));
  c=clamp(c*e*(1.+e*L/${(MOOD.white ** 2).toFixed(1)})/(1.+e*L),0.,1.);
  if(grade) c=texture(lut,c*15./16.+.5/16.).rgb;
  if(full){
    c*=1.+${MOOD.grain}*(texture(noise,gl_FragCoord.xy/128.+shift).r*2.-1.)/(dot(c,vec3(.2125,.7154,.0721))+${MOOD.grainFrom}); // film grain, stronger in the dark
    vec2 p=gl_FragCoord.xy, d=max(max(1.-p/${MOOD.border}.,1.-(size-p)/${MOOD.border}.),0.); float v=clamp(1.-${MOOD.vignette}*dot(d,d),0.,1.); c*=v*v; // dark frame, 40 pixels
  }
  o=vec4(srgb(c.r),srgb(c.g),srgb(c.b),1.);
}`),
};
const noise = gl.createTexture();
gl.bindTexture(gl.TEXTURE_2D, noise); gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, 128, 128, 0, gl.RED, gl.UNSIGNED_BYTE, bytes(window.NOISE || fail("Run export_car.py first")));
gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
function target(w, h, levels = 1) {
  const t = { w, h, f: gl.createFramebuffer(), tex: gl.createTexture() };
  gl.bindTexture(gl.TEXTURE_2D, t.tex); gl.texStorage2D(gl.TEXTURE_2D, levels, gl.RGBA16F, w, h);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, levels > 1 ? gl.LINEAR_MIPMAP_NEAREST : gl.LINEAR);
  for (const k of ["S", "T"]) gl.texParameteri(gl.TEXTURE_2D, gl["TEXTURE_WRAP_" + k], gl.CLAMP_TO_EDGE);
  gl.bindFramebuffer(gl.FRAMEBUFFER, t.f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t.tex, 0);
  return t;
}
const logs = target(256, 256, 9), mean = target(1, 1);
const levels = [[320, 176], [160, 88], [80, 44], [40, 22]].map(([w, h]) => [target(w, h), target(w, h)]); // picture and a spare one for the other direction
// 7 samples that stand for 13 pixels: middle, then pairs taken with one sample between two pixels
const taps = (sigma) => {
  const g = (x) => Math.exp(-x * x / 2 / sigma ** 2), out = [[0, g(0)], ...[1, 3, 5].map((x) => { const a = g(x), b = g(x + 1); return [x + b / (a + b), a + b]; })];
  const sum = out[0][1] + 2 * (out[1][1] + out[2][1] + out[3][1]); return new Float32Array(out.flatMap(([x, w]) => [x, w / sum]));
};
const DOWN = taps(2), UP = taps(3);
let seenAt = 0;

const lut = gl.createTexture();
gl.bindTexture(gl.TEXTURE_3D, lut);
gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
gl.texImage3D(gl.TEXTURE_3D, 0, gl.RGB8, 16, 16, 16, 0, gl.RGB, gl.UNSIGNED_BYTE, bytes(window.LUT || fail("Run export_car.py first")));
for (const k of ["S", "T", "R"]) gl.texParameteri(gl.TEXTURE_3D, gl["TEXTURE_WRAP_" + k], gl.CLAMP_TO_EDGE);
gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);

let W = 0, H = 0, msaa, resolve, resolveTex;
function resize() {
  const d = Math.min(devicePixelRatio, 2), w = Math.round(innerWidth * d), h = Math.round(innerHeight * d);
  if (w === W && h === H) return;
  canvas.width = W = w; canvas.height = H = h;
  msaa = gl.createFramebuffer(); resolve = gl.createFramebuffer(); resolveTex = gl.createTexture();
  gl.bindFramebuffer(gl.FRAMEBUFFER, msaa);
  for (const [fmt, at] of [[gl.RGBA16F, gl.COLOR_ATTACHMENT0], [gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT]]) {
    const r = gl.createRenderbuffer();
    gl.bindRenderbuffer(gl.RENDERBUFFER, r);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, 4, fmt, w, h);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, at, gl.RENDERBUFFER, r);
  }
  gl.bindTexture(gl.TEXTURE_2D, resolveTex);
  gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, w, h);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  for (const k of ["S", "T"]) gl.texParameteri(gl.TEXTURE_2D, gl["TEXTURE_WRAP_" + k], gl.CLAMP_TO_EDGE);
  gl.bindFramebuffer(gl.FRAMEBUFFER, resolve);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, resolveTex, 0);
}

const mul = (a, b) => { const o = new Float32Array(16); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k]; return o; };
const sub = (a, b) => a.map((x, i) => x - b[i]);
const dot = (a, b) => a.reduce((s, x, i) => s + x * b[i], 0);
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const norm = (a) => { const l = Math.hypot(...a); return a.map((x) => x / l); };
function camera(eye, at, fov, asp, NEAR, FAR) {
  const z = norm(sub(eye, at)), x = norm(cross([0, 1, 0], z)), y = cross(z, x), f = 1 / Math.tan(fov / 2);
  const view = [x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, eye), -dot(y, eye), -dot(z, eye), 1];
  const proj = [f / asp, 0, 0, 0, 0, f, 0, 0, 0, 0, (FAR + NEAR) / (NEAR - FAR), -1, 0, 0, 2 * FAR * NEAR / (NEAR - FAR), 0];
  // inverse written out directly: view direction for the background
  const inv = [];
  const ip = [asp / f, 0, 0, 0, 0, 1 / f, 0, 0, 0, 0, 0, (NEAR - FAR) / (2 * FAR * NEAR), 0, 0, -1, (FAR + NEAR) / (2 * FAR * NEAR)];
  const iv = [...x, 0, ...y, 0, ...z, 0, ...eye, 1];
  return { vp: mul(proj, view), inv: mul(iv, ip), inv_: inv };
}

function pass(prog, to, textures, more) {
  gl.bindFramebuffer(gl.FRAMEBUFFER, to ? to.f : null); gl.viewport(0, 0, to ? to.w : W, to ? to.h : H); gl.useProgram(prog.p);
  Object.entries(textures).forEach(([name, tex], i) => { gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(name === "lut" ? gl.TEXTURE_3D : gl.TEXTURE_2D, tex); gl.uniform1i(prog.u[name], i); });
  if (more) more(prog.u);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}
const blur = (from, to, spare, tap) => {
  pass(fx.blur, spare, { src: from.tex }, (u) => { gl.uniform2f(u.dir, 1 / spare.w, 0); gl.uniform2fv(u["tap[0]"], tap); });
  pass(fx.blur, to, { src: spare.tex }, (u) => { gl.uniform2f(u.dir, 0, 1 / to.h); gl.uniform2fv(u["tap[0]"], tap); });
};
// Resolves MSAA, then the game's tone curve and its color table. full: also the exposure, glow, film grain and dark frame
function present(grade, full = false) {
  gl.bindVertexArray(null); gl.disable(gl.BLEND); gl.depthMask(true);
  gl.bindFramebuffer(gl.READ_FRAMEBUFFER, msaa); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, resolve);
  gl.blitFramebuffer(0, 0, W, H, 0, 0, W, H, gl.COLOR_BUFFER_BIT, gl.NEAREST);
  gl.disable(gl.DEPTH_TEST);
  if (full) {
    const now = performance.now(), frames = seenAt ? (now - seenAt) * .06 : 1e3; seenAt = now; // the game's rate is per frame; taken as 60 a second
    pass(fx.log, logs, { src: resolveTex }); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, logs.tex); gl.generateMipmap(gl.TEXTURE_2D);
    gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    pass(fx.adapt, mean, { src: logs.tex }, (u) => gl.uniform1f(u.k, 1 - (1 - MOOD.adapt) ** frames)); gl.disable(gl.BLEND);
    pass(fx.bright, levels[0][0], { src: resolveTex, mean: mean.tex });
    for (let i = 1; i < 4; i++) blur(levels[i - 1][0], levels[i][0], levels[i][1], DOWN);
    for (let i = 2; i >= 0; i--) blur(levels[i + 1][0], levels[i][0], levels[i][1], UP);
  }
  pass(fx.last, null, { src: resolveTex, lut, mean: mean.tex, glow: levels[0][0].tex, noise }, (u) => {
    gl.uniform1i(u.grade, grade); gl.uniform1i(u.full, full); gl.uniform2f(u.size, W, H); gl.uniform2f(u.shift, Math.random(), Math.random());
  });
}
