// Wzorzec dla `check kroki`: stan auta i kamery z wersji web przed 10 krokami (1/24 s) i po nich, z losowej jazdy po mieście, oraz odczyty kolizji w losowych punktach.
//   node kroki.js plik.json [minuty na auto]
"use strict";
const fs = require("fs"), path = require("path"), W = path.join(__dirname, "../m1/viewer");
const { World } = require(path.join(W, "collision.js")), { Vehicle, STEP } = require(path.join(W, "vehicle.js")), { ChaseCamera } = require(path.join(W, "camera.js"));
const buf = fs.readFileSync(path.join(W, "city/collision.bin")), city = new World(JSON.parse(fs.readFileSync(path.join(W, "city/collision.json"))), buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.length));
let seed = 90001; const rnd = () => (seed = seed * 48271 % 2147483647) / 2147483647;
const [x0, x1, z0, z1] = city.border, out = { points: [], cases: [] }, minutes = +process.argv[3] || 3;
for (let i = 0; i < 20000; i++) {
  const x = x0 - 5 + rnd() * (x1 - x0 + 10), z = z0 - 5 + rnd() * (z1 - z0 + 10), all = city.surfaces(x, z), y = all.length ? all[0].h + rnd() * 3 - 1 : rnd() * 100, w = city.wall(x, y, z);
  out.points.push({ x, y, z, all: all.map((s) => [s.h, ...s.n, s.type]), ground: city.ground(x, z, y), wall: w && [w.depth, ...w.n, +w.solid], near: city.boxesNear(x, z, 3).size });
}
const start = () => { for (;;) {
  const x = -1000 + rnd() * 1200, z = 1300 + rnd() * 1400, g = city.ground(x, z, 200);
  if (g && g.type === 5 && [0, 1, 2, 3, 4, 5, 6, 7].every((k) => { const q = city.ground(x + 5 * Math.sin(k * .785), z + 5 * Math.cos(k * .785), g.h + 1.5); return q && q.type === 5 && Math.abs(q.h - g.h) < 1.5; })) return [x, g.h, z];
} };
const save = (o) => { const { p, world, wheels, ...rest } = o; return JSON.parse(JSON.stringify(wheels ? { ...rest, wheels } : rest)); };
let crashes = 0;
for (const id of [62, 276, 171]) {
  const window = {}; new Function("window", fs.readFileSync(path.join(W, `cars/${id}.js`), "utf8"))(window);
  const c = new Vehicle(window.CAR, city); let cam, input = { gas: 1, brake: 0, steer: 0, hand: false }, until = 0, still = 0;
  const again = () => { c.place(start(), rnd() * 360); cam = new ChaseCamera(c); until = still = 0; };
  again();
  for (let t = 0, n = 0; t < minutes * 60; t += 10 * STEP, n++) {
    if (t > until) { until = t + .3 + rnd() * 1.5; const q = rnd(); input = { gas: q < .85 ? 1 : 0, brake: q > .92 ? 1 : 0, steer: rnd() < .5 ? 0 : rnd() * 2 - 1, hand: rnd() < .08 }; }
    const keep = n % 6 === 0 || c.hit > 1 && n % 2 === 0, before = keep && { car: save(c), cam: save(cam) };
    try { for (let k = 0; k < 10; k++) { c.step(input); if (k & 1) cam.step(c); } } catch (e) { crashes++; again(); continue; } // znany błąd wersji web: w.ground null
    if (keep) { const v = cam.view(.3, .2, .1); out.cases.push({ id, input, before, after: { car: save(c), cam: save(cam) }, view: [...v.eye, ...v.at, v.fov], shown: c.shown }); }
    still = Math.abs(c.speed) < 1 ? still + 10 * STEP : 0; if (still > 2 || c.rescues) { c.rescues = 0; again(); }
  }
}
fs.writeFileSync(process.argv[2], JSON.stringify(out));
console.log(`zapisane: ${out.points.length} punktow, ${out.cases.length} odcinkow; wersja web padla ${crashes} razy`);
