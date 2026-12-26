// Draws the car. Lighting and material formulas: the game's shaders as described in driversf-forza (MIT),
// research/paint-re.md, "ClearDay" constants. The sky in the reflections is mine.
"use strict";
const car = program(`
layout(location=0) in vec3 pos; layout(location=1) in vec3 nrm; layout(location=2) in vec2 uv; layout(location=3) in float ao;
uniform mat4 vp, model; uniform float push; out vec3 P,N; out vec2 T; out float A;
void main(){ P=(model*vec4(pos,1.)).xyz; N=mat3(model)*nrm; T=uv; A=ao; gl_Position=vp*vec4(P,1.); gl_Position.z+=push*gl_Position.w; }`, `
in vec3 P,N; in vec2 T; in float A; out vec4 o;
uniform vec3 eye, sunDir, specDir, c2, c3, base; uniform vec4 paintK, coat; // power,bias,refl,reflPower | sheen,sheenPower
uniform sampler2D tex; uniform int prog; uniform bool hasTex, packed_;
uniform bool inCity; uniform sampler2D lightMap; uniform vec2 cell; // city shadow: light map of the cell seen from above
uniform vec4 specK; uniform vec3 reflK; // spec,power,mask | reflection,f0,power
${SKY}
const vec3 SUN=vec3(3.,2.923,2.554), SPEC=vec3(40.,39.125,30.194);
void main(){
  vec3 E=normalize(eye-P), n=normalize(N);
  if(dot(n,E)<0. && !gl_FrontFacing) n=-n;
  float ne=clamp(dot(n,E),0.,1.), ao=clamp(A,0.,1.);
  vec4 t = hasTex ? texture(tex,T) : vec4(base,1.);
  vec3 R=reflect(-E,n); float RL=max(dot(R,specDir),1e-4);
  vec3 ambDir=normalize(vec3(sunDir.x,sunDir.y,-sunDir.z));
  float dirA=1.+.66*(ao-1.);
  if(inCity){ vec2 m=texture(lightMap,(P.xz-cell+44.)/600.).rg; ao*=m.r; dirA*=min(m.g*2.,1.); }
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
}`);

async function loadCar(id) {
  await new Promise((ok, no) => {
    const s = document.createElement("script");
    s.src = asset(`cars/${id}.js`); s.onload = ok; s.onerror = () => no(new Error("Missing cars/" + id + ".js"));
    document.head.append(s); s.addEventListener("load", () => s.remove());
  }).catch((e) => fail(e.message));
  const c = window.CAR;
  const textures = await Promise.all(c.textures.map(async (p) => {
    const img = await createImageBitmap(new Blob([bytes(p)], { type: "image/png" }), { premultiplyAlpha: "none", colorSpaceConversion: "none" });
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.SRGB8_ALPHA8, gl.RGBA, gl.UNSIGNED_BYTE, img);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    if (aniso) gl.texParameteri(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    return t;
  }));
  for (const m of c.materials) {
    m.vao = gl.createVertexArray(); m.buf = gl.createBuffer();
    gl.bindVertexArray(m.vao); gl.bindBuffer(gl.ARRAY_BUFFER, m.buf);
    gl.bufferData(gl.ARRAY_BUFFER, bytes(m.verts), gl.STATIC_DRAW); delete m.verts;
    [[3, 0], [3, 12], [2, 24], [1, 32]].forEach(([n, o], i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, gl.FLOAT, false, 36, o); });
  }
  gl.bindVertexArray(null);
  c.textures = textures;
  const order = (m) => ({ decal: 1, glass: 2 })[m.program] || 0; // transparent ones last
  c.materials.sort((a, b) => order(a) - order(b));
  return c;
}
function freeCar(c) { c.textures.forEach((t) => gl.deleteTexture(t)); c.materials.forEach((m) => { gl.deleteBuffer(m.buf); gl.deleteVertexArray(m.vao); }); }

const PROG = { paint: 0, glass: 1, decal: 3 };
// d: camera distance. on: { paint, inside, near, turn (sun rotation), body, wheels (matrices), light (light map of the city) }
function drawCar(c, cam, eye, d, on) {
  gl.enable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE);
  const u = car.u, k = c.paints[on.paint] || { c2: [.3, .02, .02], c3: [.3, .02, .02], power: 1, bias: 0, refl: .5, reflPower: 1, sheen: .1, sheenPower: 5 };
  gl.useProgram(car.p);
  gl.uniformMatrix4fv(u.vp, false, cam.vp); gl.uniform3fv(u.eye, eye); gl.uniform1i(u.inCity, !!on.light);
  if (on.light) { gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, on.light.tex); gl.uniform1i(u.lightMap, 1); gl.uniform2fv(u.cell, on.light.cell); }
  gl.uniform3fv(u.sunDir, on.turn([.25, .76, -.6])); gl.uniform3fv(u.specDir, on.turn([.384, .768, -.512]));
  gl.uniform3fv(u.c2, k.c2); gl.uniform3fv(u.c3, k.c3);
  gl.uniform4f(u.paintK, k.power, k.bias, k.refl, k.reflPower); gl.uniform4f(u.coat, k.sheen, k.sheenPower, 0, 0);
  for (const m of c.materials) {
    if (m.inside && !on.inside) continue;
    const decal = m.program === "decal";
    if (decal || m.program === "glass") { gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false); }
    gl.uniform1i(u.prog, PROG[m.program] ?? 2);
    gl.uniform1f(u.push, 2 * on.near * (m.inside ? 0.06 : decal ? -0.004 : 0) / (d * d)); // interior 6 cm farther, decals 4 mm closer
    gl.uniform1i(u.hasTex, m.tex >= 0); gl.uniform1i(u.packed_, m.packed); gl.uniform3fv(u.base, m.color);
    gl.uniform4f(u.specK, m.spec, m.specPower, { g: 1, a: 2 }[m.specMask] || 0, 0);
    gl.uniform3f(u.reflK, m.reflect, m.f0, m.fresnelPower);
    if (m.tex >= 0) { gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, c.textures[m.tex]); gl.uniform1i(u.tex, 0); }
    gl.bindVertexArray(m.vao);
    for (const [wheel, first, count] of m.groups) { // -1: body
      gl.uniformMatrix4fv(u.model, false, wheel < 0 ? on.body : on.wheels[wheel]);
      gl.drawArrays(gl.TRIANGLES, first * 3, count * 3);
    }
  }
  gl.disable(gl.BLEND); gl.depthMask(true); gl.bindVertexArray(null);
}
