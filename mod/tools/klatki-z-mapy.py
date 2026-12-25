"""Klatki testowe dla post-FX z mapy w przeglądarce (rebase, drive.html), bez włączania gry.
1. python rebase/m1/serwer.py 8138    2. python mod/tools/klatki-z-mapy.py <folder na klatki> [facade_height.dds]
3. w konsoli http://localhost:8138/drive.html:  z = await import("http://localhost:8139/klatki.js")
   await z.miejsca()       cztery miejsca, 2560x1440
   z.sciany(0)             ściany płaskie; z.sciany(relief, szyby w m) wypukłe (domyślnie, gdy podano mapę wysokości)
   await z.jazda(1)        24 kolejne klatki jazdy, 1280x720 (miejsce 0..3)
4. dsf-dlss5-offscreen.exe --replay <plik> [--replay <następny>...] --out <folder>
Alfa klatki jak z modem: szyby budynków i lakier poniżej 0, szyby aut 0, reszta 1 (window_parallax.h).
Kodu rebase nie zmienia ani nie kopiuje: podmienia funkcje tylko w otwartej karcie. Odśwież stronę, żeby wrócić.
Klatki zawierają dane z gry: trzymaj je poza repo. Nasłuchuje tylko na 127.0.0.1."""
import http.server, os, re, sys
OUT = os.path.abspath(sys.argv[1]); HEIGHTS = sys.argv[2] if len(sys.argv) > 2 else None; PAGE = "http://localhost:8138"; MAX = 200 << 20

JS = r"""
let want = null, now = null, before = null, depthTex, copy, copyFb, noCar = null, pose = null, poseBefore = null;
const AO = [1.1, 1.5, .6, 0], GI = [.5, 6, 1, 0], SSR = [.6, 60, .3, 0], POST = [0, 1.2, .04, 0], SHAFTS = [.25, 150, .6, 0], CONTACT = [.35, .8, .4, 0];
const size = { w: 2560, h: 1440 }, oldCamera = window.camera, oldPresent = window.present, oldCar = window.drawCar;
const HEADER = /^#version[^]*?precision[^;]*;\n?(?:\s*precision[^;]*;\n?)*/;
// Ściany z reliefem i znacznik odbić: te same wzory co prolog w window_parallax.h, przepisane na GLSL
const flat = { p: city.p, u: city.u }, sources = (prog) => gl.getAttachedShaders(prog).sort((a, b) => gl.getShaderParameter(b, gl.SHADER_TYPE) - gl.getShaderParameter(a, gl.SHADER_TYPE)).map((s) => gl.getShaderSource(s).replace(HEADER, ""));
const swap = (s, a, b) => { if (s.split(a).length !== 2) throw new Error("mapa się zmieniła: " + a); return s.replace(a, () => b); };
const RELIEF = `
uniform sampler2D heights;
#define MAP(p) textureLod(heights,fract(p)*112./4096.+tile,lod)
#define BELOW(m) ((m).r*.13*WYP+(m).g*GLEB)
#define FULL (.13*WYP+GLEB)
#define FACE(p) textureLod(diffuse,fract(p)*112./4096.+tile,max(lod,1.)).rgb
#define TO_UV(t) (dot(t,cu)*gx+dot(t,cv)*gy)
#define SINE(d,t) (clamp(d,0.,1.)/sqrt((d)*(d)+(t)*(t)*size*size+1e-6))
#define OVER(to,t) (here-BELOW(MAP(hit+(to)*(t)))*size)
vec2 grain;
vec4 wall(vec2 uv, vec3 view, vec3 at3){   // xy trafiony punkt, z cień, w szyba
  vec2 gx=dFdx(uv), gy=dFdy(uv), sx=abs(gx*128.), sy=abs(gy*128.); float lod=max(.5*log2(max((sx.x+sx.y)*(sy.x+sy.y),1e-6)),0.);
  vec3 px=-1000.*dFdx(view), py=-1000.*dFdy(view); float range=length(view), fade=clamp((140.-range)/80.,0.,1.);
  grain=uv; vec4 at=MAP(uv); if(fade<=.02) return vec4(uv,1.,at.g);
  vec3 v=view/range, n=normalize(cross(px,py)); float nv=dot(n,v); if(nv<0.) n=-n; nv=abs(nv);
  float e=dot(px,px), f=dot(px,py), g=dot(py,py), inv=1000./max(e*g-f*f,1e-6); vec3 cu=(px*g-py*f)*inv, cv=(py*e-px*f)*inv;
  // Rozciągnięta tekstura (boki wykuszy): odbudowana wzdłuż ściany
  vec3 along_u=cu*gx.x+cv*gy.x, along_v=cu*gx.y+cv*gy.y; float lu=length(along_u), lv=length(along_v), dense=max(lu,lv);
  if(min(lu,lv)<.12*dense && dense<4. && range<60.){
    vec2 which=lu<lv?vec2(1.,0.):vec2(0.,1.); vec3 side=abs(cross(n,lu<lv?along_v:along_u)/dense);
    vec3 axis=side.y>.8?vec3(0.,1.,0.):side.x>.9*side.z?vec3(1.,0.,0.):vec3(0.,0.,1.);
    float rate=exp2(.5*floor(2.*log2(dense/dot(side,axis))+.5)), onward=dot(at3,axis)*rate, turn=fract(onward/.16); grain+=onward*which;
    float column=dot(floor(uv),which)+clamp(dot(fract(uv),which),.04,.96);
    vec2 moved=mix(uv,vec2(column+.04*(abs(4.*turn-2.)-1.)),which); vec3 own=FACE(uv), differs=vec3(0.);
    for(int k=0;k<4;k++){ vec2 q=mix(uv,vec2(column+.04*(k<2?float(k)*.5-1.:float(k)*.5-.5)),which); differs=max(differs,abs(FACE(q)-own));
      vec2 d=abs(MAP(q)-at).rg; differs=max(differs,vec3(.25*max(d.r,d.g))); }
    if(max(differs.r,max(differs.g,differs.b))<.06*clamp((60.-range)/20.,0.,1.)){
      float slope=(turn<.5?-.001:.001)*rate; uv=moved; gx=mix(gx,vec2(slope*dot(px,axis)),which); gy=mix(gy,vec2(slope*dot(py,axis)),which); at=MAP(uv); }
  }
  float size=clamp(.35/max(length(cu*gx.x+cv*gy.x),1e-3),0.,1.); size*=size*fade; vec2 shift=TO_UV((n*nv-v)*(FULL*size/max(nv,.3)));
  vec2 a=vec2(0.,BELOW(at)/FULL), b=vec2(1.,-1e-4);
  for(int i=1;i<=24;i++){ float l=float(i)/24., h=BELOW(MAP(uv+shift*l))/FULL-l; if(h<0.){ b=vec2(l,h); break; } a=vec2(l,h); }
  for(int k=0;k<3;k++){ float l=k<2?.5*(a.x+b.x):mix(a.x,b.x,a.y/max(a.y-b.y,1e-4)), h=BELOW(MAP(uv+shift*l))/FULL-l; if(h<0.) b=vec2(l,h); else a=vec2(l,h); }
  float s=mix(a.x,b.x,a.y/max(a.y-b.y,1e-4));
  vec2 off=shift*clamp(s,0.,1.), room=max(mix(fract(uv),1.-fract(uv),step(0.,off)),1e-4), away=max(abs(off),1e-6);
  off*=mix((room-.25*room*room/away)/away,vec2(1.),step(away,.5*room));
  vec2 hit=uv+off; at=MAP(hit); float here=BELOW(at)*size; vec3 up=vec3(0.,1.,0.)-n*n.y; vec2 u=TO_UV(up)*size, w=TO_UV(cross(up,n))*size;
  float d0=OVER(u,.05), d1=OVER(u,.11), d2=OVER(u,.2), d3=OVER(u,.34), d4=OVER(w,.07), d5=OVER(-w,.07);
  float above=max(max(SINE(d0,.05),SINE(d1,.11)),max(SINE(d2,.2),SINE(d3,.34))), beside=SINE(d4,.07)+SINE(d5,.07);
  return vec4(hit,mix(1.,(1.-(.5*above+.13*beside))*(1.+.2*clamp(d0*-25.,0.,1.)),fade),at.g);
}
void main(){`;
let carved = null;
function marked(relief, glass) {
  let [v, f] = sources(flat.p);
  if (relief) { f = swap(f, "void main(){", `\n#define WYP ${relief.toFixed(3)}\n#define GLEB ${glass.toFixed(3)}\n` + RELIEF); f = swap(f, "vec4 t=vec4(flat_,1.);", "vec4 t=vec4(flat_,1.), W=vec4(0.,0.,1.,0.);");
    f = swap(f, "worldDetail?P.xz:T.xy", "worldDetail?P.xz:atlas?grain:T.xy"); f = swap(f, "t=textureGrad(diffuse,fract(T.xy)", "W=wall(T.xy,eye-P,P); t=textureGrad(diffuse,fract(W.xy)"); f = swap(f, "float far=length(eye-P);", "c*=W.z; float far=length(eye-P);"); }
  f = swap(f, "o=vec4(min(c,6.)*a,a);", `o=vec4(min(c,6.)*a,blend?a:atlas&&${relief ? "W.w>.5" : "t.a*5.-2.75>.5"}?-1.:1.);`);
  return program(v, f);
}
export function sciany(relief = 1, glass = .1) { Object.assign(city, marked(relief, glass)); if (relief) { gl.useProgram(city.p); gl.uniform1i(city.u.heights, 9); } return relief ? "wypukłe" : "płaskie"; }
{
  const r = await fetch("http://localhost:8139/heights.dds");
  if (r.ok) {
    const b = await r.arrayBuffer(); let at = 128, w = 4096;
    gl.activeTexture(gl.TEXTURE9); gl.bindTexture(gl.TEXTURE_2D, gl.createTexture()); gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    for (let i = 0; at < b.byteLength; i++, w >>= 1) { gl.texImage2D(gl.TEXTURE_2D, i, gl.RG8, w, w, 0, gl.RG, gl.UNSIGNED_BYTE, new Uint8Array(b, at, w * w * 2)); at += w * w * 2; gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAX_LEVEL, i); }
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.activeTexture(gl.TEXTURE0);
  }
  sciany(r.ok ? 1 : 0);
  const [v, f] = sources(car.p); Object.assign(car, program(v, swap(f, "o=vec4(min(light*a+s+r,6.),1.);", "o=vec4(min(light*a+s+r,6.),-1.);")));
  // To, co miesza, zostawia alfę sceny; szyby aut zerują
  const uniform = gl.uniform1i.bind(gl);
  gl.blendFunc = (s, d) => gl.blendFuncSeparate(s, d, gl.ZERO, gl.ONE);
  gl.uniform1i = (at, x) => { uniform(at, x); if (at && at === car.u.prog && x === 1) gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ZERO, gl.ZERO); };
}
window.requestAnimationFrame = () => 0;   // od teraz klatki liczymy sami, w równych krokach
window.resize = () => {
  if (W === size.w && H === size.h) return;
  canvas.width = W = size.w; canvas.height = H = size.h;
  const tex = (format, filter) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texStorage2D(gl.TEXTURE_2D, 1, format, W, H);
    for (const k of ["MIN_FILTER", "MAG_FILTER"]) gl.texParameteri(gl.TEXTURE_2D, gl["TEXTURE_" + k], filter);
    for (const k of ["S", "T"]) gl.texParameteri(gl.TEXTURE_2D, gl["TEXTURE_WRAP_" + k], gl.CLAMP_TO_EDGE); return t; };
  const fb = (colour, depth) => { const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, colour, 0);
    if (depth) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, depth, 0);
    if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) throw new Error("framebuffer"); return f; };
  depthTex = tex(gl.DEPTH_COMPONENT32F, gl.NEAREST);
  msaa = fb(tex(gl.RGBA16F, gl.NEAREST), depthTex);   // bez MSAA, jak w grze
  resolveTex = tex(gl.RGBA16F, gl.LINEAR); resolve = fb(resolveTex);
  copyFb = fb(tex(gl.R32F, gl.NEAREST));
  copy = copy || program(quad, "out vec4 o; uniform sampler2D src; void main(){ o=vec4(texelFetch(src,ivec2(gl_FragCoord.xy),0).r,0.,0.,1.); }");
};
window.camera = (eye, at, fov, asp, n, f) => {
  const z = norm(sub(at, eye)), x = norm(cross(z, [0, 1, 0])), y = cross(x, z);
  before = now; now = { eye: [...eye], rows: [x, y, z], ty: Math.tan(fov / 2), tx: Math.tan(fov / 2) * asp, n, f };
  return oldCamera(eye, at, fov, asp, n, f);
};
// Głębia przed autem i po nim mówi, które piksele są autem: mają jego ruch, a nie ruch ulicy (tak samo robi mod).
window.drawCar = (...a) => {
  poseBefore = pose; pose = { pos: [...seen.pos], axes: [seen.X, seen.Y, seen.Z].map((x) => [...x]) };
  if (want && size.w < 2000) { const mask = gl.getParameter(gl.DEPTH_WRITEMASK); noCar = readDepth();
    gl.bindFramebuffer(gl.FRAMEBUFFER, msaa); gl.viewport(0, 0, W, H); gl.enable(gl.DEPTH_TEST); gl.enable(gl.CULL_FACE); gl.depthMask(mask); }
  return oldCar(...a);
};
window.present = (...a) => { if (want) { const w = want; want = null; w(grab()); } return oldPresent(...a); };

// clip = P * V * (pozycja względem kamery + t); wiersze, wektory kolumnowe
function viewProj(c, t) {
  const v = c.rows.map((r) => [...r, dot(r, t)]), a = c.f / (c.f - c.n), b = -c.f * c.n / (c.f - c.n);
  return [v[0].map((x) => x / c.tx), v[1].map((x) => x / c.ty), v[2].map((x, i) => a * x + (i === 3 ? b : 0)), v[2]].flat();
}
function invViewProj(c) {
  const a = c.f / (c.f - c.n), b = -c.f * c.n / (c.f - c.n), V = [...c.rows.map((r) => [...r, 0]), [0, 0, 0, 1]];
  const P = [[c.tx, 0, 0, 0], [0, c.ty, 0, 0], [0, 0, 0, 1], [0, 0, 1 / b, -a / b]], o = [];
  for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o.push(V.reduce((s, row, i) => s + row[r] * P[i][k], 0));
  return o;
}
const flip = (d, n) => { const o = new d.constructor(d.length); for (let y = 0; y < H; y++) o.set(d.subarray((H - 1 - y) * n, (H - y) * n), y * n); return o; };
const f32 = new Float32Array(1), u32 = new Uint32Array(f32.buffer);
const half = (x) => { f32[0] = Math.min(x, 65504); const b = u32[0], e = ((b >> 23) & 255) - 112; return e <= 0 ? 0 : ((b >> 16) & 0x8000) | (e << 10) | ((b >> 13) & 1023); };
function readDepth() {
  const depth = new Float32Array(W * H);
  gl.bindVertexArray(null); gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE);
  gl.bindFramebuffer(gl.FRAMEBUFFER, copyFb); gl.viewport(0, 0, W, H); gl.useProgram(copy.p);
  gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, depthTex); gl.uniform1i(copy.u.src, 0); gl.drawArrays(gl.TRIANGLES, 0, 3);
  gl.pixelStorei(gl.PACK_ALIGNMENT, 1); gl.readPixels(0, 0, W, H, gl.RED, gl.FLOAT, depth); return depth;
}
// Poprzednie minus obecne położenie w pikselach, y w dół; wiersze od góry
function motion(depth) {
  const o = new Uint16Array(W * H * 2), c = now, p = before || now, was = poseBefore || pose, [X, Y, Z] = c.rows, w = [0, 0, 0], v = [0, 0, 0];
  for (let y = 0, i = 0; y < H; y++) for (let x = 0; x < W; x++, i++) {   // y od dołu, jak w WebGL
    const z = depth[i], d = c.n * c.f / (c.f - z * (c.f - c.n)), a = ((x + .5) / W * 2 - 1) * c.tx * d, b = ((y + .5) / H * 2 - 1) * c.ty * d;
    for (let k = 0; k < 3; k++) w[k] = c.eye[k] + X[k] * a + Y[k] * b + Z[k] * d;
    if (noCar && z !== noCar[i]) {
      const l = pose.axes.map((e) => e[0] * (w[0] - pose.pos[0]) + e[1] * (w[1] - pose.pos[1]) + e[2] * (w[2] - pose.pos[2]));
      for (let k = 0; k < 3; k++) w[k] = was.pos[k] + was.axes[0][k] * l[0] + was.axes[1][k] * l[1] + was.axes[2][k] * l[2];
    }
    for (let k = 0; k < 3; k++) { const e = p.rows[k]; v[k] = e[0] * (w[0] - p.eye[0]) + e[1] * (w[1] - p.eye[1]) + e[2] * (w[2] - p.eye[2]); }
    if (v[2] <= 0) continue;
    const at = ((H - 1 - y) * W + x) * 2;
    o[at] = signed((v[0] / v[2] / p.tx + 1) / 2 * W - x - .5); o[at + 1] = signed(y + .5 - (v[1] / v[2] / p.ty + 1) / 2 * H);
  }
  return o;
}
const signed = (x) => x < 0 ? half(-x) | 0x8000 : half(x);
function grab() {
  const colour = new Float32Array(W * H * 4), depth = readDepth();
  gl.bindFramebuffer(gl.FRAMEBUFFER, msaa); gl.readPixels(0, 0, W, H, gl.RGBA, gl.FLOAT, colour);
  if (gl.getError()) throw new Error("odczyt klatki");
  const head = new ArrayBuffer(48 + 448), v = new DataView(head), put = (at, list) => list.forEach((x, i) => v.setFloat32(48 + at + i * 4, x, true));
  "DSFCAP1".split("").forEach((c, i) => v.setUint8(i, c.charCodeAt(0)));
  [W, H, 0, 0].forEach((x, i) => v.setUint32(8 + i * 4, x, true)); v.setFloat32(32, 1, true); v.setFloat32(36, 1, true);
  v.setUint32(40, 1, true); v.setUint32(44, 448, true);
  const p = before || now;
  v.setUint32(48, 1, true); v.setUint32(56, 2, true); v.setUint32(60, 0x1f, true);
  put(16, viewProj(now, [0, 0, 0])); put(80, invViewProj(now)); put(144, viewProj(p, sub(now.eye, p.eye)));
  put(208, [...now.rows.map((r) => [...r, 0]), [0, 0, 0, 1]].flat()); put(272, [now.n, now.f, now.tx, now.ty]); put(288, [0, 1, 0, 1]);
  put(304, [...norm([.25, .76, -.6]), 1]); put(320, AO); put(336, GI); put(352, SSR); put(368, POST);   // słońce mapy = słońce gry; siły z ini gry
  put(400, [3, 2.923, 2.554, 1]); put(416, SHAFTS); put(432, CONTACT);
  return new Blob([head, flip(Uint16Array.from(colour, half), W * 4), flip(depth, W), size.w < 2000 ? motion(depth) : new Uint16Array(W * H * 2)], { type: "text/plain" });
}
let clock = performance.now();
// Klatka zamówiona jeszcze przez stronę może przyjść po naszych i cofnąć jej zegar: stąd last i rest
const step = (n = 1) => { clock = Math.max(clock, last); rest = Math.max(rest, 0); for (let i = 0; i < n; i++) frame(clock += 1000 / 60); };
const save = async (name) => { let blob; want = (b) => { blob = b; }; step(); const r = await fetch("http://localhost:8139/" + name + ".dsfcap", { method: "POST", body: blob }); if (!r.ok) throw new Error(name + " " + r.status); };
const go = (i) => { $("place").value = i; $("place").dispatchEvent(new Event("change")); drive.input = { gas: 0, brake: 0, hand: false, steer: 0 }; };
export async function miejsca() {
  Object.assign(size, { w: 2560, h: 1440 });
  for (let i = 0; i < 4; i++) { go(i); step(120); await save("miejsce" + i); }
  return "4 klatki";
}
export async function jazda(i, klatki = 24, sekundy = 5, steer = 0) {
  Object.assign(size, { w: 1280, h: 720 }); go(i); step(30); drive.input = { gas: 1, brake: 0, hand: false, steer: 0 }; step(sekundy * 60); drive.input.steer = steer;
  for (let k = 0; k < klatki; k++) await save(`jazda${i}-${String(k).padStart(2, "0")}`);
  return Math.hypot(...auto.vel) * 3.6;
}
"""

class Handler(http.server.BaseHTTPRequestHandler):
    def answer(self, code, body=b"", kind="text/plain"):
        self.send_response(code); self.send_header("Access-Control-Allow-Origin", PAGE); self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Type", kind); self.send_header("Content-Length", str(len(body))); self.end_headers(); self.wfile.write(body)
    def do_GET(self):
        if self.path == "/klatki.js": return self.answer(200, JS.encode(), "text/javascript")
        if self.path != "/heights.dds" or not HEIGHTS: return self.answer(404)
        with open(HEIGHTS, "rb") as f: self.answer(200, f.read())
    def do_POST(self):
        name = re.fullmatch(r"/([a-z0-9-]{1,40}\.dsfcap)", self.path); size = int(self.headers.get("Content-Length") or 0)
        if not name or self.headers.get("Origin") != PAGE or not 0 < size <= MAX: return self.answer(400)
        with open(os.path.join(OUT, name[1]), "wb") as f: f.write(self.rfile.read(size))
        self.answer(200)
    def log_message(self, *a): pass

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    http.server.ThreadingHTTPServer(("127.0.0.1", 8139), Handler).serve_forever()
