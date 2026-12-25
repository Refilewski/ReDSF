// Flying a camera over the city. Drawing: cityworld.js.
"use strict";
// Starting points: the ambulance from the Exposition mission script, and views picked by me
const PLACES = [
  { name: "Downtown street", eye: [-320.2, 45.3, 1947.9], yaw: 120, pitch: -7 },
  { name: "Ambulance mission start", eye: [-432.7, 43.5, 2009.1], yaw: 120, pitch: -2 },
  { name: "Junction and building site", eye: [-433, 70, 2009], yaw: -60, pitch: -35 },
  { name: "Freeway ramps", eye: [-760, 190, 1500], yaw: 35, pitch: -22 },
  { name: "Bird's-eye view", eye: [-433, 520, 1700], yaw: 0, pitch: -58 },
];
const view = { eye: [0, 0, 0], yaw: 0, pitch: 0 };
window.view = view; window.PLACES = PLACES;
const keys = new Set();
let last = 0;
function frame(now) {
  requestAnimationFrame(frame);
  resize();
  if (!scene) return;
  const dt = Math.min(.1, (now - last) / 1000) || 0; last = now;
  const y = view.yaw * Math.PI / 180, p = view.pitch * Math.PI / 180;
  const dir = [Math.sin(y) * Math.cos(p), Math.sin(p), Math.cos(y) * Math.cos(p)], right = [-Math.cos(y), 0, Math.sin(y)];
  const speed = (keys.has("ShiftLeft") ? 120 : 25) * dt, go = (v, s) => { view.eye = view.eye.map((x, i) => x + v[i] * s * speed); };
  if (keys.has("KeyW")) go(dir, 1); if (keys.has("KeyS")) go(dir, -1);
  if (keys.has("KeyD")) go(right, 1); if (keys.has("KeyA")) go(right, -1);
  if (keys.has("KeyE")) go([0, 1, 0], 1); if (keys.has("KeyQ")) go([0, 1, 0], -1);
  const eye = view.eye;
  const cam = camera(eye, eye.map((x, i) => x + dir[i]), 55 * Math.PI / 180, W / H, .2, 5000);
  const up = cross(right, dir), on = { fog: $("fog").checked, far: $("far").checked };
  drawSky(cam, eye);
  const drawn = drawCity(cam, eye, right, up, { ...on, blend: false }) + drawCity(cam, eye, right, up, { ...on, blend: true });
  $("pos").textContent = `Camera: ${eye.map((x) => x.toFixed(0)).join(", ")}; drawn ${Math.round(drawn).toLocaleString("en")}`;
  present($("grade").checked, $("grade").checked);
}

let drag = false;
canvas.onpointerdown = (e) => { drag = true; canvas.setPointerCapture(e.pointerId); };
canvas.onpointerup = canvas.onpointercancel = () => { drag = false; };
canvas.onpointermove = (e) => {
  if (!drag) return;
  view.yaw += e.movementX * .18;
  view.pitch = Math.max(-88, Math.min(88, view.pitch + e.movementY * .18));
};
canvas.addEventListener("wheel", (e) => {
  e.preventDefault();
  const y = view.yaw * Math.PI / 180, p = view.pitch * Math.PI / 180, s = -e.deltaY * .06;
  view.eye = [view.eye[0] + s * Math.sin(y) * Math.cos(p), view.eye[1] + s * Math.sin(p), view.eye[2] + s * Math.cos(y) * Math.cos(p)];
}, { passive: false });
addEventListener("keydown", (e) => { if (e.target.tagName !== "SELECT") keys.add(e.code); });
addEventListener("keyup", (e) => keys.delete(e.code));
addEventListener("blur", () => keys.clear());
const place = (i) => Object.assign(view, { eye: [...PLACES[i].eye], yaw: PLACES[i].yaw, pitch: PLACES[i].pitch });
$("place").append(...PLACES.map((q, i) => new Option(q.name, i)));
$("place").onchange = (e) => { place(+e.target.value); e.target.blur(); };
place(0);
loadCity().catch((e) => { $("err").textContent = e.message; throw e; });
requestAnimationFrame(frame);
