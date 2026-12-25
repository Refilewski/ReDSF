// Auto stojące kołem na rogu krawężnika nie może się bujać. `node check_kerb.js [auto]`: krawężnik sztuczny (15 cm) i prawdziwe z miasta.
// VEHICLE=ścieżka sprawdza inną wersję vehicle.js.
const fs = require("fs"), path = require("path"), V = path.join(__dirname, "../m1/viewer");
const { World } = require(path.join(V, "collision.js")), { Vehicle, STEP } = require(process.env.VEHICLE || path.join(V, "vehicle.js"));
const id = process.argv[2] || "62", window = {}; new Function("window", fs.readFileSync(path.join(V, `cars/${id}.js`), "utf8"))(window);
const kerb = { ground: (x, z, top) => ({ h: x > 0 && z > 0 && top >= .15 ? .15 : 0, n: [0, 1, 0], type: 5 }), surfaces: () => [1], wall: () => null, boxesNear: () => [] };
// największe wahnięcie w sekundach 3-6: wysokość [mm], pochylenie i przechył [st.], obrót [st.]
function swing(world, at, yaw, hold) {
  const c = new Vehicle(window.CAR, world); c.place(at, yaw); const lo = [1e9, 1e9, 1e9, 1e9], hi = lo.map((x) => -x), p0 = [...c.pos];
  for (let i = 0; i < 6 / STEP; i++) { c.step({ gas: 0, brake: 0, steer: 0, hand: !!hold }); if (i * STEP < 3) continue;
    [c.pos[1] * 1000, c.Z[1] * 57.3, c.X[1] * 57.3, Math.atan2(c.Z[0], c.Z[2]) * 57.3].forEach((x, k) => { lo[k] = Math.min(lo[k], x); hi[k] = Math.max(hi[k], x); }); }
  return [...hi.map((x, k) => x - lo[k]), Math.hypot(c.pos[0] - p0[0], c.pos[2] - p0[2])];
}
const out = { sztuczny: [], miasto: [] }, w = window.CAR.drive.wheels;
for (const k of [0, 1, 2, 3]) for (const yaw of [0, 20, 45, 90, 200]) for (const d of [-.06, -.02, .02, .06]) for (const hold of [0, 1]) {
  const a = yaw / 57.2958, h = w[k].hub, x = h[0] * Math.cos(a) + h[2] * Math.sin(a), z = -h[0] * Math.sin(a) + h[2] * Math.cos(a);
  out.sztuczny.push([...swing(kerb, [d - x, .2, d / 2 - z], yaw, hold), `kolo ${k} obrot ${yaw} odsuniecie ${d} reczny ${hold}`]);
}
const buf = fs.readFileSync(path.join(V, "city/collision.bin")), W = new World(JSON.parse(fs.readFileSync(path.join(V, "city/collision.json"))), buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.length));
let seed = 7; const rnd = () => (seed = seed * 16807 % 2147483647) / 2147483647, cells = JSON.parse(fs.readFileSync(path.join(V, "city/collision.json"))).cells;
for (let n = 0, t = 0; n < 150 && t < 4e5; t++) { // miejsca, gdzie w promieniu 8 cm wysokość zmienia się o 8-25 cm
  const c = cells[rnd() * cells.length | 0], x = c.min[0] + rnd() * 512, z = c.min[1] + rnd() * 512, g = W.ground(x, z, 1e4), q = g && W.ground(x + .08, z + .03, g.h + .5);
  if (!g || !q || Math.abs(g.h - q.h) < .08 || Math.abs(g.h - q.h) > .25 || g.n[1] < .95 || q.n[1] < .95 || [0, 1, 2, 3, 4, 5, 6, 7].some((k) => { const e = W.ground(x + 6 * Math.sin(k * .785), z + 6 * Math.cos(k * .785), g.h + 2); return !e || Math.abs(e.h - g.h) > .6; })) continue; // nie na dachu ani na schodach
  const yaw = rnd() * 360, a = yaw / 57.2958, h = w[n % 4].hub;
  out.miasto.push([...swing(W, [x - h[0] * Math.cos(a) - h[2] * Math.sin(a), g.h, z + h[0] * Math.sin(a) - h[2] * Math.cos(a)], yaw, n & 1), `${x.toFixed(2)},${z.toFixed(2)} obrot ${yaw.toFixed(0)} kolo ${n % 4}`]); n++;
}
let bad = 0;
for (const k in out) { const q = out[k]; if (!q.length) continue;
  const m = (i, f) => { const a = q.map((r) => r[i]).sort((x, y) => x - y); return a[Math.min(a.length - 1, a.length * f | 0)].toFixed(i ? 2 : 1); }, rocking = q.filter((r) => r[0] > 5 || r[1] > .3 || r[2] > .3);
  if (k === "sztuczny") bad = rocking.length;
  console.log(k.padEnd(9), "prob", q.length, "| wahniecie po 3 s: wysokosc", m(0, .5), "/", m(0, .95), "/", m(0, 1), "mm, pochylenie", m(1, .5), "/", m(1, 1), "st., przechyl", m(2, .5), "/", m(2, 1), "st. (mediana / najgorsze) | buja sie:", rocking.length);
  rocking.sort((a, b) => b[2] - a[2]).slice(0, 4).forEach((r) => console.log("   ", r.slice(0, 5).map((x) => x.toFixed(2)).join(" "), r[5])); }
process.exit(bad ? 1 : 0);
