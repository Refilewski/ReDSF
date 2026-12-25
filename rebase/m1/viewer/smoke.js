// Tyre smoke. The picture is the game's (SfxParticles.fchunk, the texture of its burnout material, 4 variants side by side).
// How much smoke there is and how it moves is mine: the game's particle settings are not decoded.
"use strict";
class Smoke {
  constructor() {
    this.max = 420; this.list = []; this.tex = gl.createTexture(); this.ready = false; this.owed = [0, 0, 0, 0];
    const img = new Image();
    img.onload = () => {
      gl.bindTexture(gl.TEXTURE_2D, this.tex); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, img); gl.generateMipmap(gl.TEXTURE_2D);
      for (const k of ["S", "T"]) gl.texParameteri(gl.TEXTURE_2D, gl["TEXTURE_WRAP_" + k], gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); this.ready = true;
    };
    img.src = asset("hud/smoke.png");
    this.prog = program(`
layout(location=0) in vec3 pos; layout(location=1) in vec4 look; layout(location=2) in vec2 fade; uniform mat4 vp; uniform vec3 right, up; out vec2 T; out float A;
void main(){ vec2 c=vec2(gl_VertexID&1,gl_VertexID>>1); vec2 q=c*2.-1.; float s=sin(look.y), k=cos(look.y); q=mat2(k,s,-s,k)*q*look.x;
  T=vec2((look.z+mix(.03,.97,c.x))*.25,1.-c.y); A=fade.x; gl_Position=vp*vec4(pos+right*q.x+up*q.y,1.); }`, `
in vec2 T; in float A; out vec4 o; uniform sampler2D tex; uniform vec3 light;
void main(){ vec4 t=texture(tex,T); float a=t.a*A; o=vec4(light*mix(.75,1.,t.r)*a,a); }`);
    this.vao = gl.createVertexArray(); this.buf = gl.createBuffer(); this.data = new Float32Array(this.max * 9);
    gl.bindVertexArray(this.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.buf); gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
    [[3, 0], [4, 12], [2, 28]].forEach(([n, o], i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, gl.FLOAT, false, 36, o); gl.vertexAttribDivisor(i, 1); });
    gl.bindVertexArray(null);
  }
  clear() { this.list.length = 0; }
  // car: the drawn car; wheels carry `smoke` (0-1, the game's own formula) and `spot`, the point of contact
  step(car, dt) {
    if (!dt) return;
    const R = (a) => (Math.random() - .5) * 2 * a;
    car.wheels.forEach((w, i) => {
      const much = w.touch && w.spot && w.ground.type === 5 && w.smoke > .1 ? w.smoke : 0;
      if (!much) { this.owed[i] = 0; return; }
      for (this.owed[i] += dt * (14 + 46 * much); this.owed[i] >= 1; this.owed[i]--) {
        if (this.list.length >= this.max) this.list.shift();
        const back = Math.random() * dt; // spread along the way travelled during the frame
        this.list.push({ p: w.spot.map((x, k) => x - car.vel[k] * back + (k === 1 ? .12 : R(.12))), v: [car.vel[0] * .16 + R(.5), .5 + Math.random() * .5, car.vel[2] * .16 + R(.5)],
          t: 0, life: 1.1 + Math.random() * 1.1, r: .22 + Math.random() * .12, grow: 1 + Math.random() * .7, turn: Math.random() * 6.3, spin: R(.7), kind: Math.random() * 4 | 0, a: .1 + .3 * much });
      }
    });
    const drag = Math.exp(-1.6 * dt);
    for (const q of this.list) { q.t += dt; q.turn += q.spin * dt; q.v[0] *= drag; q.v[2] *= drag; q.p = q.p.map((x, k) => x + q.v[k] * dt); }
    this.list = this.list.filter((q) => q.t < q.life);
  }
  draw(cam, eye, right, up) {
    if (!this.ready || !this.list.length) return;
    const far = (q) => (q.p[0] - eye[0]) ** 2 + (q.p[1] - eye[1]) ** 2 + (q.p[2] - eye[2]) ** 2, d = this.data;
    const all = this.list.map((q) => [far(q), q]).sort((a, b) => b[0] - a[0]);
    all.forEach(([dist, q], i) => {
      const x = q.t / q.life, near = clamp((Math.sqrt(dist) - .6) / 2, 0, 1); // no big sheet of smoke right in front of the lens
      d.set([...q.p, q.r + q.grow * Math.sqrt(x), q.turn, q.kind, 0, q.a * Math.min(1, x * 8) * (1 - x) ** 1.4 * near, 0], i * 9);
    });
    gl.enable(gl.DEPTH_TEST); gl.depthMask(false); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.disable(gl.CULL_FACE);
    const u = this.prog.u;
    gl.useProgram(this.prog.p); gl.uniformMatrix4fv(u.vp, false, cam.vp); gl.uniform3fv(u.right, right); gl.uniform3fv(u.up, up); gl.uniform3f(u.light, .5, .5, .5);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, this.tex); gl.uniform1i(u.tex, 0);
    gl.bindVertexArray(this.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.buf); gl.bufferSubData(gl.ARRAY_BUFFER, 0, d.subarray(0, all.length * 9));
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, all.length);
    gl.bindVertexArray(null); gl.disable(gl.BLEND); gl.depthMask(true);
  }
}
