// Sprawdza kolizje bez przeglądarki: node m4/check_collision.js
// 1. wysokość z GRTD kontra widoczna jezdnia i chodnik; 2. czy z ulicy da się wyjechać w pustkę.
"use strict";
const fs = require("fs"), path = require("path");
const V = path.join(__dirname, "../m1/viewer"), D = path.join(V, "city");
const { World, cellKey, inside } = require(path.join(V, "collision.js"));
const buf = fs.readFileSync(path.join(D, "collision.bin"));
const world = new World(JSON.parse(fs.readFileSync(path.join(D, "collision.json"))), buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.length));
const c = JSON.parse(fs.readFileSync(path.join(D, "city.json"))), bin = fs.readFileSync(path.join(D, "city.bin")), I = c.vertices * 32;
let seed = 7; const rnd = () => (seed = seed * 48271 % 2147483647) / 2147483647;
const quant = (a, q) => a.sort((x, y) => x - y)[Math.floor(q * (a.length - 1))];
let none = 0; const err = [], road = [], starts = [];
for (const d of c.draws) {
  if (!d.near || !/^(roads|terrain)\//.test(c.materials[d.material].path)) continue;
  for (let t = 0; t < d.count; t += 3) {
    const [p, q, r] = [0, 1, 2].map((k) => { const v = bin.readUInt32LE(I + (d.first + t + k) * 4) * 32; return [0, 4, 8].map((o) => bin.readFloatLE(v + o)); });
    let a = rnd(), b = rnd(); if (a + b > 1) { a = 1 - a; b = 1 - b; }
    const s = p.map((v, i) => v + a * (q[i] - v) + b * (r[i] - v));
    const g = [...world.surfaces(s[0], s[2]), world.ground(s[0], s[2], s[1] + .3)].filter(Boolean);
    if (!g.length) { none++; continue; }
    const e = Math.min(...g.map((k) => Math.abs(k.h - s[1])));
    err.push(e); if (/^roads/.test(c.materials[d.material].path) && !/kerbs/.test(c.materials[d.material].path)) road.push(e); if (e < .05 && /^roads/.test(c.materials[d.material].path)) starts.push(s);
  }
}
console.log(`jezdnie: ${road.length} punktów, mediana ${(quant(road, .5) * 1000).toFixed(1)} mm, w granicy 5 cm: ${(100 * road.filter((e) => e < .05).length / road.length).toFixed(2)}%`);
console.log(`wszystko (z murkami i barierami, których tu nie ma): ${err.length} punktów, mediana ${(quant(err, .5) * 1000).toFixed(1)} mm, 90% ${(quant(err, .9) * 1000).toFixed(1)} mm, w granicy 5 cm: ${(100 * err.filter((e) => e < .05).length / err.length).toFixed(1)}%`);
const end = {}, holes = [];
for (let k = 0; k < 6000; k++) {
  const s = starts[Math.floor(rnd() * starts.length)], a = rnd() * 2 * Math.PI, dx = Math.sin(a) * .1, dz = Math.cos(a) * .1;
  let [x, y, z] = s, why = "ponad 200 m";
  for (let i = 0; i < 2000; i++) {
    x += dx; z += dz;
    if (!world.cells.get(cellKey(x, z))) { why = "brzeg mapy"; break; }
    if (world.wall(x, y + .5, z)) { why = "ściana GRTD"; break; }
    if ([...world.boxesNear(x, z, 0)].some((b) => b.lo < y + .8 && b.hi > y + .4 && inside(b.hull, x, z))) { why = "bryła GEPM"; break; }
    const g = world.ground(x, z, y + .6);
    if (!g) { // w pustce bez podłogi: jak daleko do bryły albo znów do ziemi?
      why = "PUSTKA";
      for (let j = 0; j < 40 && why === "PUSTKA"; j++) {
        const X = x + dx * j, Z = z + dz * j;
        if ([...world.boxesNear(X, Z, 0)].some((b) => b.lo < y + .8 && b.hi > y + .4 && inside(b.hull, X, Z))) why = "pustka, bryła do 4 m dalej";
        else if (world.wall(X, y + .5, Z)) why = "pustka, ściana GRTD do 4 m dalej";
        else if (world.ground(X, Z, y + 1)) why = "pustka, dalej znów ziemia";
      }
      if (why === "PUSTKA") holes.push([x, y, z].map((v) => +v.toFixed(1)));
      break;
    }
    if (g.h < y - 3) { why = "spadek ponad 3 m"; break; }
    y = g.h;
  }
  end[why] = (end[why] || 0) + 1;
}
console.log("6000 prostych z jezdni kończy się na:", end); console.log("pustka np.", holes.slice(0, 12).join(" | "));
