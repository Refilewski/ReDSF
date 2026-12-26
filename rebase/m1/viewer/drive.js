// Driving in the city: cityworld.js and carmodel.js draw; collision.js, vehicle.js and camera.js calculate.
// The shadow under the car and stopping the camera at walls are mine, not the game's.
"use strict";
const SPOTS = [ // x, z, heading; the height comes from the collision data
  { name: "Ambulance mission start", at: [-432.7, 2009.1], y: 45, heading: 120 },
  { name: "Downtown street", at: [-320.2, 1947.9], y: 45, heading: 120 },
  { name: "Freeway ramp", at: [-972, 1324], y: 58, heading: 18 },
  { name: "Long downhill", at: [-672, 2788], y: 94, heading: 102 },
];
const NEAR = .2, CAMERAS = ["chase", "bonnet", "bumper"]; // the game's Normal, Bonnet and Bumper
const keys = new Set(), look = { yaw: 0, pitch: 0, held: false }, chase = { cam: 0, game: null, half: false };
let hud = null, smoke = null, world = null, model = null, auto = null, seen = null, busy = 0, last = 0, rest = 0;
const drive = { input: null, get car() { return auto; }, get world() { return world; }, get smoke() { return smoke; }, get hud() { return hud; }, look, chase, ms: 0, fps: 0 }; // for testing from the console
window.drive = drive;

const shadow = program(`
layout(location=0) in vec3 pos; layout(location=1) in vec2 loc; uniform mat4 vp; uniform float push; out vec2 L; out vec3 P;
void main(){ L=loc; P=pos; gl_Position=vp*vec4(pos,1.); gl_Position.z-=push*gl_Position.w; }`, `
in vec2 L; in vec3 P; out vec4 o; uniform vec2 half_, sweep, cell; uniform sampler2D lightMap;
float box(vec2 p, vec2 h){ vec2 d=abs(p)-h; return length(max(d,0.))+min(max(d.x,d.y),0.); }
void main(){
  float sun=min(texture(lightMap,(P.xz-cell+44.)/600.).g*2.,1.), s=1e3;
  for(int i=0;i<8;i++){ float t=float(i)/7.; s=min(s,box(L-sweep*t, half_*mix(1.,.72,t))); } // the body of the car swept along the sun rays
  float near=1.-smoothstep(-.35,.45,box(L,half_-.1));
  o=vec4(0.,0.,0.,1.-(1.-.62*near)*(1.-.62*sun*(1.-smoothstep(-.08,.12,s))));
}`);
const NX = 7, NZ = 11, shadowVao = gl.createVertexArray(), shadowBuf = gl.createBuffer(), shadowIdx = gl.createBuffer();
gl.bindVertexArray(shadowVao); gl.bindBuffer(gl.ARRAY_BUFFER, shadowBuf);
gl.bufferData(gl.ARRAY_BUFFER, NX * NZ * 20, gl.DYNAMIC_DRAW);
[[3, 0], [2, 12]].forEach(([n, o], i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, gl.FLOAT, false, 20, o); });
gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, shadowIdx);
const tris = [];
for (let j = 0; j < NZ - 1; j++) for (let i = 0; i < NX - 1; i++) { const a = j * NX + i; tris.push(a, a + 1, a + NX, a + 1, a + NX + 1, a + NX); }
gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(tris), gl.STATIC_DRAW);
gl.bindVertexArray(null);

function drawShadow(cam, pos, light, d) {
  const c = seen, hx = (c.hi[0] - c.lo[0]) / 2, hz = (c.hi[2] - c.lo[2]) / 2, mz = (c.hi[2] + c.lo[2]) / 2;
  const f = norm([c.Z[0], 0, c.Z[2]]), l = [f[2], 0, -f[0]], out = [], tall = c.hi[1] - c.lo[1] - .3;
  const sun = [-.25 / .76 * tall, 0, .6 / .76 * tall]; // how far the roof's shadow moves along the ground
  for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) {
    const a = (i / (NX - 1) * 2 - 1) * (hx + tall + .5), b = (j / (NZ - 1) * 2 - 1) * (hz + tall + .5);
    const x = pos[0] + l[0] * a + f[0] * (b + mz), z = pos[2] + l[2] * a + f[2] * (b + mz), g = world.ground(x, z, pos[1] + .4);
    out.push(x, (g && pos[1] - g.h < 4 ? g.h : pos[1] + c.lo[1]) + .012, z, a, b);
  }
  gl.enable(gl.DEPTH_TEST); gl.depthMask(false); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  const u = shadow.u;
  gl.useProgram(shadow.p); gl.uniformMatrix4fv(u.vp, false, cam.vp); gl.uniform1f(u.push, 2 * NEAR * .12 / (d * d)); gl.uniform2f(u.half_, hx, hz); // 12 cm closer: the shadow mesh cuts through kerbs
  gl.uniform2f(u.sweep, dot(sun, l), dot(sun, f));
  gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, light.tex); gl.uniform1i(u.lightMap, 1); gl.uniform2fv(u.cell, light.cell);
  gl.bindVertexArray(shadowVao); gl.bindBuffer(gl.ARRAY_BUFFER, shadowBuf); gl.bufferSubData(gl.ARRAY_BUFFER, 0, new Float32Array(out));
  gl.drawElements(gl.TRIANGLES, tris.length, gl.UNSIGNED_SHORT, 0);
  gl.bindVertexArray(null); gl.disable(gl.BLEND); gl.depthMask(true);
}

// column matrix from axes and offset
const matrix = (X, Y, Z, T) => [...X, 0, ...Y, 0, ...Z, 0, ...T, 1];
function poses(pos) {
  const c = seen, body = matrix(c.X, c.Y, c.Z, sub(pos, [0, 1, 2].map((i) => c.X[i] * c.com[0] + c.Y[i] * c.com[1] + c.Z[i] * c.com[2])));
  const wheels = c.wheels.map((w, i) => {
    const h = model.drive.wheels[i].hub, a = w.front ? c.steer : 0, s = w.spin;
    const turn = matrix([Math.cos(a), 0, -Math.sin(a)], [0, 1, 0], [Math.sin(a), 0, Math.cos(a)], [h[0], model.drive.hubY + w.up, h[2]]);
    const roll = matrix([1, 0, 0], [0, Math.cos(s), Math.sin(s)], [0, -Math.sin(s), Math.cos(s)], [0, 0, 0]);
    return mul(mul(mul(body, turn), roll), matrix([1, 0, 0], [0, 1, 0], [0, 0, 1], h.map((x) => -x)));
  });
  return { body, wheels };
}

const lightAt = (x, z) => {
  const c = scene.cells.find((k) => k.near && x >= k.min[0] && x < k.min[0] + 512 && z >= k.min[1] && z < k.min[1] + 512) || scene.cells.find((k) => k.near);
  return { tex: scene.tex[c.top] || white, cell: c.min };
};

const RAD = Math.PI / 180;
function watch(pos, dt) { // camera: { eye, at, vertical fov }
  const c = seen, p = c.p, fast = Math.hypot(...c.vel);
  if (!look.held) { const k = Math.exp(-dt * (fast > 3 ? 2.5 : 0)); look.yaw *= k; look.pitch *= k; }
  const add = (a, b) => a.map((x, i) => x + b[i]), tall = (deg) => 2 * Math.atan(Math.tan(deg * RAD / 2) * 9 / 16) / RAD;
  if (chase.cam) { // bonnet: p535-p537, bumper: p327-p329; height above the road + 0.30 m (measured in driversf-forza, research/cockpit.md)
    const hood = chase.cam === 1, i = hood ? 535 : 327, d = model.drive;
    const l = [p(i), p(i + 1) + .3 + d.hubY - p(360), p(i + 2) + (hood ? 0 : model.max[2])], a = look.yaw, tilt = 2 * RAD - look.pitch;
    const eye = add(pos, [0, 1, 2].map((k) => c.X[k] * (l[0] - c.com[0]) + c.Y[k] * (l[1] - c.com[1]) + c.Z[k] * (l[2] - c.com[2])));
    return { eye, at: eye.map((x, k) => x + c.Z[k] * Math.cos(a) + c.X[k] * Math.sin(a) + c.Y[k] * Math.tan(tilt)), fov: tall(p(308)) };
  }
  const g = chase.game.view(seen.part, look.yaw, look.pitch), base = add(pos, g.base), far = add(pos, g.eye), at = add(pos, g.at);
  const line = sub(far, base), len = Math.hypot(...line), dir = line.map((x) => x / len);
  let d = 0; // move back from the car as long as the way is clear
  for (const step = .25; d < len; d += step) {
    const q = base.map((x, i) => x + dir[i] * (d + step + .3));
    const w = world.wall(...q);
    if (w && (w.solid || w.depth < 1)) break;
    if ([...world.boxesNear(q[0], q[2], 0)].some((b) => b.lo < q[1] && b.hi > q[1] && inside(b.hull, q[0], q[2]) && (b.top === undefined || slab(b, q[0], q[2]).h > q[1]))) break;
  }
  const eye = base.map((x, i) => x + dir[i] * Math.max(1.2, Math.min(d, len))), h = world.ground(eye[0], eye[2], eye[1] + 1.5);
  if (h) eye[1] = Math.max(eye[1], h.h + .35);
  return { eye, at, fov: tall(g.fov) };
}

// Car and camera are calculated every 1/120 s while the screen refreshes at its own pace. What is drawn is a moment between the last two steps,
// the same one for both (up to 8 ms late). Otherwise at 144 Hz the car jumped by several cm and left a double image.
const shots = [];
const shot = () => ({ pos: [...auto.pos], X: [...auto.X], Y: [...auto.Y], Z: [...auto.Z], steer: auto.steer, wheels: auto.wheels.map((w) => [w.up, w.spin]) });
function restart() { chase.game = new ChaseCamera(auto); chase.half = false; rest = 0; shots[0] = shots[1] = shot(); }
function tick() { chase.game.step(auto); shots[0] = shots[1]; shots[1] = shot(); }
function between(part) {
  const [a, b] = shots, mix = (p, q) => p + (q - p) * part, axis = (k) => norm(a[k].map((x, i) => mix(x, b[k][i]))), out = Object.create(auto);
  const set = { part, pos: a.pos.map((x, i) => mix(x, b.pos[i])), X: axis("X"), Y: axis("Y"), Z: axis("Z"), steer: mix(a.steer, b.steer),
    wheels: auto.wheels.map((w, i) => ({ ...w, up: mix(a.wheels[i][0], b.wheels[i][0]), spin: mix(a.wheels[i][1], b.wheels[i][1]) })) };
  return Object.assign(out, set);
}

// The player's car is stored under the name of its driver
const carName = (c) => c.name === "Tanner" ? "Dodge Challenger R/T (Tanner)" : c.name.split("|")[0];
const pressed = (...k) => k.some((x) => keys.has(x)) ? 1 : 0;
function frame(now) {
  requestAnimationFrame(frame);
  resize();
  if (!scene || !auto) return;
  const dt = Math.min(.1, (now - last) / 1000) || 0; last = now;
  const input = drive.input || { gas: pressed("KeyW", "ArrowUp"), brake: pressed("KeyS", "ArrowDown"), hand: !!pressed("Space"),
    steer: pressed("KeyA", "ArrowLeft") - pressed("KeyD", "ArrowRight") };
  const t0 = performance.now();
  for (rest += dt; rest >= STEP; rest -= STEP) {
    auto.step(input);
    if (chase.half = !chase.half) tick();
    if (tape.on && ++tape.n % 10 === 0) record(input);
  }
  drive.ms += (performance.now() - t0 - drive.ms) * .05; if (dt) drive.fps += (1 / dt - drive.fps) * .05;
  seen = between(clamp((rest + (chase.half ? 0 : STEP)) / (2 * STEP), 0, 1));
  const pos = seen.pos, cv = watch(pos, dt), dir = norm(sub(cv.at, cv.eye));
  const cam = camera(cv.eye, cv.at, cv.fov * Math.PI / 180, W / H, NEAR, 5000), right = norm(cross(dir, [0, 1, 0])), up = cross(right, dir);
  const on = { fog: $("fog").checked, far: true }, light = lightAt(pos[0], pos[2]), far = Math.hypot(...sub(cv.eye, pos));
  drawSky(cam, cv.eye);
  drawCity(cam, cv.eye, right, up, { ...on, blend: false });
  drawShadow(cam, pos, light, far);
  if (chase.cam !== 2) drawCar(model, cam, cv.eye, far, { paint: 0, inside: true, near: NEAR, turn: (v) => norm(v), light, ...poses(pos) });
  drawCity(cam, cv.eye, right, up, { ...on, blend: true });
  smoke.step(seen, dt); smoke.draw(cam, cv.eye, right, up);
  present($("grade").checked, $("grade").checked);
  hud.draw(pos, dir, seen.Z, Math.abs(auto.shown));
}

// Records the drive every 1/24 s, much like the logger inside the game. N starts and stops it.
const tape = { on: false, n: 0, name: "", rows: [], sent: 0, busy: false, fail: "" };
const r4 = (x) => Math.round(x * 1e4) / 1e4;
function record(input) {
  const c = auto;
  tape.rows.push(JSON.stringify({ id: +$("car").value, i: tape.n / 10, t: tape.n / 240, P: c.pos.map(r4), X: c.X.map(r4), Y: c.Y.map(r4), Z: c.Z.map(r4), V: c.vel.map(r4), W: c.ang.map(r4),
    gas: +input.gas, brake: +input.brake, hand: !!input.hand, dc: r4(c.stick), steer: r4(c.steer), bal: r4(c.bal), gear: c.gear, axle: r4(c.axle),
    n: c.down, hit: r4(c.hit), type: c.wheels.map((w) => w.ground ? w.ground.type : -1) }));
}
async function flush() {
  if (tape.busy || !tape.rows.length) return;
  const rows = tape.rows; tape.rows = []; tape.busy = true;
  try {
    const a = await fetch(`nagranie/${tape.name}`, { method: "POST", body: rows.join("\n") + "\n" });
    if (!a.ok) throw new Error(a.status);
    tape.sent += rows.length; tape.fail = "";
  } catch (e) { tape.rows = rows.concat(tape.rows); tape.fail = "Saving failed, still trying."; }
  tape.busy = false; showTape();
}
function showTape() {
  const s = tape.n / 240 | 0;
  $("tape").textContent = tape.fail || (tape.on ? `● Recording ${s / 60 | 0}:${String(s % 60).padStart(2, "0")}` : tape.sent ? `Recording saved (${tape.sent / 24 | 0} s)` : "Recording off");
  $("tape").className = tape.on ? "on" : "";
}
function toggleTape() {
  tape.on = !tape.on;
  if (tape.on) {
    const d = new Date(), two = (x) => String(x).padStart(2, "0");
    Object.assign(tape, { n: 0, sent: 0, name: `podglad-${d.getFullYear()}${two(d.getMonth() + 1)}${two(d.getDate())}-${two(d.getHours())}${two(d.getMinutes())}${two(d.getSeconds())}` });
  } else flush();
  showTape();
}
setInterval(() => { if (tape.on) flush(); else if (tape.rows.length) flush(); }, 2000);

function respawn() {
  const s = SPOTS[$("place").value];
  auto.place([s.at[0], s.y, s.at[1]], s.heading);
  restart(); smoke.clear(); look.yaw = look.pitch = 0;
}
async function choose(id) {
  const ticket = ++busy, c = await loadCar(id);
  if (ticket !== busy) return freeCar(c);
  const old = auto, before = model;
  model = c; auto = new Vehicle(c, world); hud.car(id);
  if (old) { auto.place([old.pos[0], old.pos[1], old.pos[2]], Math.atan2(old.Z[0], old.Z[2]) * 180 / Math.PI); restart(); freeCar(before); } else respawn();
  $("info").textContent = `${Math.round(auto.mass)} kg, ${auto.gears.length} gears, top speed ${Math.round(auto.p(160) * 1.609)} km/h (${Math.round(auto.p(160))} mph). Handling data read from the game files.`;
}

canvas.onpointerdown = (e) => { look.held = true; canvas.setPointerCapture(e.pointerId); };
canvas.onpointerup = canvas.onpointercancel = () => { look.held = false; };
canvas.onpointermove = (e) => { if (look.held) { look.yaw -= e.movementX * .005; look.pitch = clamp(look.pitch + e.movementY * .004, -.2, 1.2); } };
addEventListener("keydown", (e) => {
  if (e.target.tagName === "SELECT" || e.ctrlKey || e.metaKey) return;
  if (/^(Space|Arrow|Tab)/.test(e.code)) e.preventDefault();
  if (!e.repeat && auto) {
    if (e.code === "KeyC") chase.cam = (chase.cam + 1) % CAMERAS.length;
    if (e.code === "KeyR") { auto.flip(); restart(); }
    if (e.code === "KeyT") respawn();
    if (e.code === "Tab") hud.far = !hud.far;
    if (e.code === "Backquote" || e.code === "KeyH") document.querySelector("aside").classList.toggle("away");
    if (e.code === "KeyN" && !window.ASSET) toggleTape(); // the single page has no server to save to
  }
  keys.add(e.code);
});
addEventListener("keyup", (e) => keys.delete(e.code));
addEventListener("blur", () => keys.clear());
$("car").append(...window.CARS.map((c) => new Option(carName(c), c.id)));
$("place").append(...SPOTS.map((q, i) => new Option(q.name, i)));
$("car").onchange = (e) => { choose(e.target.value); e.target.blur(); };
$("units").onchange = (e) => { hud.units = e.target.value; e.target.blur(); };
$("place").onchange = (e) => { respawn(); e.target.blur(); };

(async () => {
  const [info, bin] = await Promise.all([get("collision.json").then((r) => r.json()), get("collision.bin").then((r) => r.arrayBuffer()), loadCity()]);
  world = new World(info, bin); hud = new Hud(world); smoke = new Smoke();
  await choose($("car").value = window.CARS[0].id);
})().catch((e) => { $("err").textContent = e.message; throw e; });
requestAnimationFrame(frame);
