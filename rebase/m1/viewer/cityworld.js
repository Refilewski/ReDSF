// A piece of the city from san_francisco.dngc. Material formulas written from how the game's GPU programs
// behave; "ClearDay" light constants from driversf-forza (MIT), research/paint-re.md. The sky and the reach
// of the fog are mine. The world is right-handed (mirrored, the shop signs would read backwards).
"use strict";
const S3TC = gl.getExtension("WEBGL_compressed_texture_s3tc") || fail("No DXT texture support");
const S3TC_SRGB = gl.getExtension("WEBGL_compressed_texture_s3tc_srgb") || fail("No sRGB DXT texture support");

const city = program(`
layout(location=0) in vec3 pos; layout(location=1) in vec4 uv; layout(location=2) in vec2 uv3;
layout(location=3) in vec4 nrm; layout(location=4) in vec4 light;
uniform mat4 vp; uniform vec3 camRight, camUp; uniform vec2 cell; uniform bool leaf, atlas; uniform float push;
out vec3 P,N; out vec4 T; out vec2 T3,M; out vec4 L; out float H; flat out vec2 tile;
void main(){
  P=pos; T=uv; T3=uv3; N=nrm.xyz; H=nrm.w; L=light; tile=vec2(0.);
  if(leaf) P+=uv.w*(cos(uv.z)*camRight+sin(uv.z)*camUp);   // leaf turned towards the camera
  if(atlas) tile=(floor(light.zw*255.+.5))/32.+1./512.;
  M=(P.xz-cell+44.)/600.;                                    // light map of the cell seen from above: 528 texels for 600 m, 44 m more on each side than the cell
  gl_Position=vp*vec4(P,1.); gl_Position.z-=push*gl_Position.w;
}`, `
in vec3 P,N; in vec4 T; in vec2 T3,M; in vec4 L; in float H; flat in vec2 tile; out vec4 o;
uniform vec3 eye; uniform sampler2D diffuse,diffuse2,lines,marks,detail,lightMap;
uniform bool leaf,atlas,hasDiffuse,hasBlend,hasLines,hasMarks,hasDetail,worldDetail,twoSided,blend,fog;
uniform int source; uniform float alphaRef; uniform vec4 detailUv; uniform vec3 tint,spec,flat_; uniform vec2 fade;
const vec3 SUN=vec3(3.,2.923,2.554), SPEC=vec3(3.,2.93,2.26);
const vec3 SUNDIR=normalize(vec3(.25,.76,-.6)), AMBDIR=normalize(vec3(.25,.76,.6)), SPECDIR=normalize(vec3(.384,.768,-.512));
void main(){
  vec4 t=vec4(flat_,1.);
  if(atlas){                         // tile of 128 px with an 8 px border, repeated inside
    vec2 d=T.xy*112./4096.;
    t=textureGrad(diffuse,fract(T.xy)*112./4096.+tile,dFdx(d),dFdy(d));
  } else if(hasDiffuse) t=texture(diffuse,T.xy);
  if(alphaRef>=0. && t.a<alphaRef) discard;
  if(hasBlend) t=mix(t,texture(diffuse2,T3),L.z);
  float gloss=t.a;
  if(hasMarks) t.rgb*=texture(marks,T.zw).rgb*4.;
  if(hasLines){ vec3 l=texture(lines,T3).rgb; t.rgb=mix(t.rgb,l.r*tint,l.b); gloss=mix(gloss,l.g,l.b); }
  vec3 n=normalize(N+vec3(0.,1e-4,0.)); if(twoSided && !gl_FrontFacing) n=-n;
  float amb=1., sun=1., nl=max(dot(n,SUNDIR),0.);
  if(source==0){ amb=L.x; sun=L.y; }                                             // baked into the vertices
  else if(source==1){ vec4 m=texture(lightMap,T.zw); amb=m.g; sun=m.a; }         // baked onto the walls
  else if(source==2){ vec2 m=texture(lightMap,M).rg; amb=m.r; sun=min(m.g*2.,1.)*nl; }  // projected from above
  else if(source==3){ vec2 m=texture(lightMap,leaf?M:T3).rg; amb=m.r; sun=min(m.g*2.,1.)*nl; }
  else if(source==5) sun=nl;                                                     // flyovers and far terrain, no map
  if(leaf) sun=min(texture(lightMap,M).g*2.,1.)*clamp(dot(n,SUNDIR)*.5+.4,0.,1.)*H;
  vec3 light=amb*(vec3(.147,.170,.2)*dot(n,AMBDIR)+vec3(.454,.517,.6))+sun*SUN;
  vec3 E=normalize(eye-P), c=light*t.rgb;
  if(source==4) c=t.rgb;
  else if(spec.x>0.){ float r=max(dot(reflect(-SPECDIR,n),E),1e-4); c+=gloss*sun*SPEC*(pow(r,spec.x)+spec.y*pow(r,spec.z)); }
  if(hasDetail){
    float g=texture(detail,(worldDetail?P.xz:T.xy)*detailUv.xy).g;
    if(atlas) g=mix(g,.5,clamp(t.a*2.-.5,0.,1.));
    c*=2.*g;
  }
  float far=length(eye-P);
  if(fog) c=mix(c,vec3(.646,.767,1.)*vec3(1.05,1.,.86),.85*smoothstep(60.,1900.,far));
  float a=1.;
  if(blend) a=t.a*(fade.y>0.?1.-smoothstep(fade.x,fade.y,far):1.);
  o=vec4(min(c,6.)*a,a);
}`);

function dds(buf, srgb) {
  const h = new DataView(buf), four = h.getUint32(84, true), t = gl.createTexture();
  let height = h.getUint32(12, true), width = h.getUint32(16, true), off = 128;
  const mips = Math.max(1, h.getUint32(28, true)), one = four === 0x31545844; // "DXT1"
  const fmt = one ? (srgb ? S3TC_SRGB.COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT : S3TC.COMPRESSED_RGBA_S3TC_DXT1_EXT)
    : (srgb ? S3TC_SRGB.COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT : S3TC.COMPRESSED_RGBA_S3TC_DXT5_EXT);
  if (!one && four !== 0x35545844) return null; // only DXT1 and DXT5
  gl.bindTexture(gl.TEXTURE_2D, t);
  let level = 0;
  for (; level < mips; level++) {
    const size = Math.ceil(width / 4) * Math.ceil(height / 4) * (one ? 8 : 16);
    if (off + size > buf.byteLength) break;
    gl.compressedTexImage2D(gl.TEXTURE_2D, level, fmt, width, height, 0, new Uint8Array(buf, off, size));
    off += size; width = Math.max(1, width >> 1); height = Math.max(1, height >> 1);
  }
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAX_LEVEL, level - 1);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  if (aniso) gl.texParameteri(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, 8);
  return t;
}
let free = 12; // files read at the same time: with all 300 at once the browser runs out of buffers
const queue = [];
const get = async (f) => {
  if (free) free--; else await new Promise((ok) => queue.push(ok));
  try { const r = await fetch(asset("city/" + f)); if (!r.ok) fail("Missing city/" + f + ". Run export_city.py"); return new Response(await r.blob()); }
  finally { if (queue.length) queue.shift()(); else free++; }
};

let scene = null;

async function loadCity() {
  const c = await (await get("city.json")).json();
  const bin = await (await get("city.bin")).arrayBuffer();
  const vao = gl.createVertexArray(), vb = gl.createBuffer(), ib = gl.createBuffer(), split = c.vertices * 32;
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, new Uint8Array(bin, 0, split), gl.STATIC_DRAW);
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint8Array(bin, split), gl.STATIC_DRAW);
  [[3, gl.FLOAT, false, 0], [4, gl.HALF_FLOAT, false, 12], [2, gl.HALF_FLOAT, false, 20], [4, gl.BYTE, true, 24], [4, gl.UNSIGNED_BYTE, true, 28]]
    .forEach(([n, t, norm_, o], i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, t, norm_, 32, o); });
  gl.bindVertexArray(null);
  const tex = {};
  const want = new Map();
  for (const m of Object.values(c.materials)) for (const [k, f] of Object.entries(m.tex)) want.set(f, k === "diffuse" || k === "diffuse2");
  for (const k of c.cells) for (const f of [k.top, k.walls]) if (f) want.set(f, false);
  await Promise.all([...want].map(async ([f, srgb]) => { tex[f] = dds(await (await get(f + ".dds")).arrayBuffer(), srgb); }));
  for (const f of Object.keys(tex)) if (/_(top|walls)$/.test(f) && tex[f]) {
    gl.bindTexture(gl.TEXTURE_2D, tex[f]);
    for (const k of ["S", "T"]) gl.texParameteri(gl.TEXTURE_2D, gl["TEXTURE_WRAP_" + k], gl.CLAMP_TO_EDGE);
  }
  const cells = Object.fromEntries(c.cells.map((k) => [k.name, k]));
  for (const d of c.draws) { d.mat = c.materials[d.material]; d.cell = cells[d.cell]; }
  // opaque ones by material, cables last
  c.draws.sort((a, b) => a.mat.blend - b.mat.blend || a.material.localeCompare(b.material));
  scene = { ...c, vao, tex };
  const tri = (n) => Math.round(c.draws.filter((d) => d.near === n).reduce((s, d) => s + d.count / 3, 0)).toLocaleString("en");
  $("info").innerHTML = `Full detail: ${c.cells.filter((k) => k.near).length} cells of 512 m, ${tri(true)} triangles<br>Farther away, simple shapes: ${tri(false)} triangles<br><span id="pos"></span>`;
}

const white = gl.createTexture();
gl.bindTexture(gl.TEXTURE_2D, white);
gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([255, 128, 255, 255]));
gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);


// on: { fog, far, blend }. First blend: false, then what stands on the ground, blend: true at the end.
function drawCity(cam, eye, right, up, on) {
  gl.enable(gl.DEPTH_TEST); gl.cullFace(gl.BACK);
  const u = city.u, vp = cam.vp;
  gl.useProgram(city.p); gl.bindVertexArray(scene.vao);
  gl.uniformMatrix4fv(u.vp, false, vp); gl.uniform3fv(u.eye, eye);
  gl.uniform3fv(u.camRight, right); gl.uniform3fv(u.camUp, up); gl.uniform1i(u.fog, on.fog);
  const bind = (unit, name, t) => { gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, t || white); if (u[name]) gl.uniform1i(u[name], unit); };
  // six clipping planes from the matrix (row 4 ± row k)
  const row = (r) => [vp[r], vp[4 + r], vp[8 + r], vp[12 + r]], w = row(3), planes = [];
  for (const k of [0, 1, 2]) for (const s of [1, -1]) planes.push(w.map((x, i) => x + s * row(k)[i]));
  const visible = (d) => planes.every((q) => q[3] + [0, 1, 2].reduce((s, i) => s + q[i] * (q[i] > 0 ? d.max[i] : d.min[i]), 0) > 0);
  let current = null, drawn = 0;
  for (const d of scene.draws) {
    if (d.mat.blend !== on.blend) continue;
    if (!d.near && !on.far || !visible(d)) continue;
    const m = d.mat, t = scene.tex;
    if (m !== current) {
      current = m;
      const zbias = /zbias/.test(m.path), two = m.leaf || m.alphaRef >= 0 || m.blend;
      two ? gl.disable(gl.CULL_FACE) : gl.enable(gl.CULL_FACE);
      if (m.blend) { gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false); }
      gl.uniform1i(u.leaf, m.leaf); gl.uniform1i(u.atlas, m.atlas); gl.uniform1i(u.source, m.light);
      gl.uniform1i(u.hasDiffuse, !!t[m.tex.diffuse]); gl.uniform1i(u.hasBlend, !!t[m.tex.diffuse2]);
      gl.uniform1i(u.hasLines, !!t[m.tex.lines]); gl.uniform1i(u.hasMarks, !!t[m.tex.marks]); gl.uniform1i(u.hasDetail, !!t[m.tex.detail]);
      gl.uniform1i(u.worldDetail, m.light === 2); gl.uniform1i(u.twoSided, two); gl.uniform1i(u.blend, m.blend);
      gl.uniform1f(u.alphaRef, m.alphaRef); gl.uniform4fv(u.detailUv, m.detailUv); gl.uniform3fv(u.tint, m.linesTint);
      gl.uniform3fv(u.spec, m.spec); gl.uniform2fv(u.fade, m.fade); gl.uniform1f(u.push, zbias ? 2e-5 : 0);
      gl.uniform3f(u.flat_, .17, .16, .13);
      bind(0, "diffuse", t[m.tex.diffuse]); bind(1, "diffuse2", t[m.tex.diffuse2]); bind(2, "lines", t[m.tex.lines]);
      bind(3, "marks", t[m.tex.marks]); bind(4, "detail", t[m.tex.detail]);
    }
    bind(5, "lightMap", t[m.light === 1 ? d.cell.walls : d.cell.top]);
    gl.uniform2fv(u.cell, d.cell.min);
    gl.drawElements(gl.TRIANGLES, d.count, gl.UNSIGNED_INT, d.first * 4); drawn += d.count / 3;
  }
  gl.disable(gl.CULL_FACE); gl.disable(gl.BLEND); gl.depthMask(true); gl.bindVertexArray(null);
  return drawn;
}
function drawSky(cam, eye) { // clears the buffer and draws the sky
  gl.bindFramebuffer(gl.FRAMEBUFFER, msaa); gl.viewport(0, 0, W, H);
  gl.depthMask(true); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE);
  gl.useProgram(back.p); gl.uniformMatrix4fv(back.u.inv, false, cam.inv); gl.uniform3fv(back.u.eye, eye);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}
