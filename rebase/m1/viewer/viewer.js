// Car viewer. Drawing: carmodel.js. The shadow under the car is mine, not the game's.
"use strict";
const ground = program(`
uniform mat4 vp; uniform vec3 lo,hi; out vec3 P;
void main(){ vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.; P=vec3(q.x*350.,lo.y,q.y*350.); gl_Position=vp*vec4(P,1.); }`, `
in vec3 P; out vec4 o; uniform vec3 lo,hi,eye;
${SKY}
void main(){
  vec2 c=(lo.xz+hi.xz)*.5, h=(hi.xz-lo.xz)*.5-.25, d=abs(P.xz-c)-h;
  float dist=length(max(d,0.))+min(max(d.x,d.y),0.);
  vec3 col=vec3(.30,.275,.24)*mix(.12,1.,smoothstep(-.35,.7,dist));
  float fog=smoothstep(10.,90.,length(P.xz-c));
  o=vec4(mix(col,sky(vec3(0.,.03,1.)),fog),1.);
}`);
const NEAR = 0.1, FAR = 600, ONE = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const view = { yaw: 36, pitch: 11, dist: 1.45, target: null };
window.view = view; // for testing from the console
let model = null, paint = 0, loading = 0;

async function load(id) {
  const ticket = ++loading;
  $("info").textContent = "Loading…";
  const c = await loadCar(id);
  if (ticket !== loading) return freeCar(c);
  if (model) freeCar(model);
  model = c; paint = 0; view.target = null;
  const hex = (v) => "rgb(" + v.map((x) => { x = Math.min(1, x * 1.6); return Math.round(255 * (x <= .0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - .055)); }) + ")";
  $("paints").replaceChildren(...c.paints.map((p, i) => {
    const b = document.createElement("button");
    b.style.background = hex(p.c2); b.title = "Paint " + (i + 1); b.setAttribute("aria-label", b.title);
    b.setAttribute("aria-pressed", i === 0);
    b.onclick = () => { paint = i; [...$("paints").children].forEach((x, k) => x.setAttribute("aria-pressed", k === i)); };
    return b;
  }));
  const s = sub(c.max, c.min).map((x) => x.toFixed(2));
  $("info").innerHTML = `Class in the game: ${c.class}<br>${c.tris.toLocaleString("en")} triangles, ${c.materials.length} materials, ${c.textures.length} textures<br>${s[2]} × ${s[0]} × ${s[1]} m`;
}

function frame() {
  requestAnimationFrame(frame);
  resize();
  if (!model) return;
  if ($("spin").checked) view.yaw += 0.25;
  const lo = model.min, hi = model.max, len = Math.max(...sub(hi, lo));
  const at = view.target || lo.map((x, i) => (x + hi[i]) / 2);
  const y = view.yaw * Math.PI / 180, p = view.pitch * Math.PI / 180, d = view.dist * len;
  const eye = [at[0] + d * Math.sin(y) * Math.cos(p), Math.max(lo[1] + .15, at[1] + d * Math.sin(p)), at[2] + d * Math.cos(y) * Math.cos(p)];
  const cam = camera(eye, at, 38 * Math.PI / 180, W / H, NEAR, FAR);
  const a = $("sun").value * Math.PI / 180;
  const turn = (v) => norm([v[0] * Math.cos(a) + v[2] * Math.sin(a), v[1], v[2] * Math.cos(a) - v[0] * Math.sin(a)]);
  gl.bindFramebuffer(gl.FRAMEBUFFER, msaa);
  gl.viewport(0, 0, W, H);
  gl.depthMask(true); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST);
  gl.useProgram(back.p); gl.uniformMatrix4fv(back.u.inv, false, cam.inv); gl.uniform3fv(back.u.eye, eye);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  gl.enable(gl.DEPTH_TEST);
  gl.useProgram(ground.p); gl.uniformMatrix4fv(ground.u.vp, false, cam.vp);
  gl.uniform3fv(ground.u.lo, lo); gl.uniform3fv(ground.u.hi, hi); gl.uniform3fv(ground.u.eye, eye);
  gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  const wheels = model.drive.wheels.map(() => ONE);
  drawCar(model, cam, eye, d, { paint, inside: $("inside").checked, near: NEAR, turn, body: ONE, wheels });
  present($("grade").checked);
}

let drag = false;
canvas.onpointerdown = (e) => { drag = true; canvas.setPointerCapture(e.pointerId); };
canvas.onpointerup = canvas.onpointercancel = () => { drag = false; };
canvas.onpointermove = (e) => {
  if (!drag) return;
  view.yaw -= e.movementX * 0.35;
  view.pitch = Math.max(-5, Math.min(85, view.pitch + e.movementY * 0.3));
};
canvas.addEventListener("wheel", (e) => { e.preventDefault(); view.dist = Math.max(.5, Math.min(4, view.dist * Math.exp(e.deltaY * 0.001))); }, { passive: false });
$("car").append(...window.CARS.map((c) => new Option(c.name.split("|")[0], c.id)));
$("car").onchange = (e) => load(e.target.value);
const start = new URLSearchParams(location.search).get("id") || window.CARS[0].id;
$("car").value = start;
load(start);
frame();
