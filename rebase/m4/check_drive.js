// Jazda bez przeglądarki. Części są niezależne, można je puścić równolegle:
//   node m4/check_drive.js 62 tor          pomiary na płaskim
//   node m4/check_drive.js 62 miasto 1     15 minut losowej jazdy po mapie, ziarno 1
"use strict";
const fs = require("fs"), path = require("path"), V = path.join(__dirname, "../m1/viewer");
const { World, inside, slab } = require(path.join(V, "collision.js")), { Vehicle, STEP } = require(path.join(V, "vehicle.js"));
const id = process.argv[2] || 62, part = process.argv[3] || "tor", window = {};
new Function("window", fs.readFileSync(path.join(V, `cars/${id}.js`), "utf8"))(window);
const flat = { ground: () => ({ h: 0, n: [0, 1, 0], type: 5 }), surfaces: () => [1], wall: () => null, boxesNear: () => [] };
const buf = fs.readFileSync(path.join(V, "city/collision.bin"));
const city = new World(JSON.parse(fs.readFileSync(path.join(V, "city/collision.json"))), buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.length));
const run = (car, s, input, see) => { for (let i = 0; i < s / STEP; i++) { car.step({ gas: 0, brake: 0, steer: 0, hand: false, ...input(i * STEP) }); see && see(i * STEP, car); } return car; };
const car = () => { const c = new Vehicle(window.CAR, flat); run(c, 2, () => ({})); return c; };
const f = (x, n = 1) => x.toFixed(n);
if (part === "tor") {
{
  const c = car();
  console.log(`spoczynek: prędkość ${f(Math.hypot(...c.vel), 4)} m/s, koła względem pozycji z gry [mm]:`,
    c.wheels.map((w, i) => f(1000 * (w.up + window.CAR.drive.hubY - window.CAR.drive.wheels[i].hub[1]))).join(" "));
}
{
  const c = car(), t = {}; let shifts = [], last = 1;
  run(c, 40, () => ({ gas: 1 }), (s, k) => {
    for (const v of [50, 100, 150]) if (!t[v] && k.speed * 3.6 >= v) t[v] = s;
    if (k.gear !== last) { shifts.push(`${last}->${k.gear} przy ${f(k.speed * 3.6, 0)}`); last = k.gear; }
  });
  console.log("pełny gaz: do 50/100/150 km/h", [50, 100, 150].map((v) => t[v] ? f(t[v], 2) + " s" : "-").join(", "),
    `; maks. ${f(c.speed * 3.6)} km/h (limit z gry ${f(c.p(160) * .447019 * 3.6)}), licznik ${f(c.shown, 0)}; biegi: ${shifts.join(", ")}`);
  const b = car(); b.vel = [0, 0, 26.82]; b.rolling(26.82, 3); const q0 = b.pos[2]; let q1 = 0;
  run(b, 3, () => ({ brake: 1 }), (s, k) => { if (!q1 && k.speed < .1) q1 = k.pos[2]; }); console.log(`hamowanie z 60 mph: ${f(q1 - q0)} m`);
  const z0 = c.pos[2], v0 = c.speed; let ts = 0; run(c, 10, () => ({ brake: 1 }), (s, k) => { if (!ts && k.speed < .5) { ts = s; c.stop = k.pos[2]; } if (ts) return; });
  console.log(`hamowanie z ${f(v0 * 3.6, 0)} km/h: ${f(ts, 2)} s, ${f(c.stop - z0)} m; potem wsteczny ${f(c.speed * 3.6)} km/h`);
}
for (const gas of [0, 1]) for (const kmh of [30, 55, 80, 140]) {
  const c = car(); c.vel = [0, 0, kmh / 3.6]; c.rolling(kmh / 3.6, 3);
  let yaw = 0, slip = 0, n = 0;
  run(c, 4, () => ({ steer: 1, gas }), (s, k) => { if (s > 2) { yaw += k.ang[1]; slip = Math.max(slip, Math.abs(Math.atan2(k.vel[0] * k.X[0] + k.vel[2] * k.X[2], k.speed))); n++; } });
  console.log(`pełny skręt od ${kmh} km/h, gaz ${gas}: obrót ${f(yaw / n * 57.3)} st./s, kąt poślizgu do ${f(slip * 57.3)} st., prędkość po 4 s ${f(c.speed * 3.6, 0)}, przechył Y ${f(c.Y[1], 2)}`);
}
for (const [name, inp] of [["hamulec ręczny ze skrętem 1 s od 80", (s) => ({ steer: s < 1 ? 1 : 0, hand: s < 1 })], ["skręt 0,3 s od 113 km/h", (s) => ({ steer: s < .3 ? 1 : 0, gas: .3 })], ["pełny gaz ze skrętem od startu", () => ({ steer: 1, gas: 1 })]]) {
  const c = car(); if (/ręczny|0,3 s/.test(name)) { c.vel = [0, 0, 80 / 3.6]; c.rolling(22, 2); }
  if (/113/.test(name)) { c.vel = [0, 0, 31.4]; c.rolling(31.4, 3); }
  let a = 0, slip = 0, peak = 0; run(c, 5, inp, (s, k) => { a += k.ang[1] * STEP; peak = Math.max(peak, k.ang[1]); if (k.speed > 3) slip = Math.max(slip, Math.abs(Math.atan2(k.vel[0] * k.X[0] + k.vel[2] * k.X[2], k.speed))); });
  console.log(`${name}: obrót razem ${f(a * 57.3, 0)} st., szczyt ${f(peak * 57.3)} st./s, poślizg do ${f(slip * 57.3, 0)} st., na końcu ${f(c.speed * 3.6, 0)} km/h`);
}
}
if (part === "miasto") { // losowa jazda po prawdziwej mapie: czy auto przechodzi przez ściany albo wypada
  let seed = 11 + 7919 * (process.argv[4] || 1); const rnd = () => (seed = seed * 48271 % 2147483647) / 2147483647;
  const start = () => { // punkt na jezdni (typ 5), z jezdnią 5 m dookoła
    for (;;) {
      const x = -1000 + rnd() * 1200, z = 1300 + rnd() * 1400, g = city.ground(x, z, 200);
      if (g && g.type === 5 && [0, 1, 2, 3, 4, 5, 6, 7].every((k) => { const q = city.ground(x + 5 * Math.sin(k * .785), z + 5 * Math.cos(k * .785), g.h + 1.5); return q && q.type === 5 && Math.abs(q.h - g.h) < 1.5; })) return [x, g.h, z];
    }
  };
  let inwall = 0, inbox = 0, bad = 0, dist = 0, topv = 0, hits = 0, roof = 0, stuck = 0, air = 0; const back = [], deep = new Map(), cpu = Date.now(), N = 15;
  for (let k = 0; k < N; k++) {
    const c = new Vehicle(window.CAR, city); c.place(start(), rnd() * 360);
    let inp = { gas: 1 }, until = 0, prev = [...c.pos], still = 0, seen = 0;
    run(c, 60, (t) => { if (t > until) { until = t + .3 + rnd() * 1.5; const q = rnd(); inp = { gas: q < .85 ? 1 : 0, brake: q > .92 ? 1 : 0, steer: rnd() < .5 ? 0 : rnd() * 2 - 1, hand: rnd() < .08 }; } return inp; }, (t, q) => {
      const d = Math.hypot(q.pos[0] - prev[0], q.pos[2] - prev[2]); if (d < 2) dist += d; prev = [...q.pos]; topv = Math.max(topv, q.speed * 3.6);
      const mark = (s) => { const at = s + " " + q.pos.map((v) => f(v / 4, 0) * 4).join(","); deep.set(at, (deep.get(at) || 0) + 1); };
      const wl = city.wall(...q.pos); if (wl && (wl.solid || wl.depth < .8)) { inwall++; mark("ściana"); }
      if ([...city.boxesNear(q.pos[0], q.pos[2], 0)].some((b) => b.lo < q.pos[1] && b.hi > q.pos[1] && inside(b.hull, q.pos[0], q.pos[2]) && !(b.top !== undefined && b.h[b.top] < 2 && slab(b, q.pos[0], q.pos[2]).h < q.pos[1]))) { inbox++; mark("bryła"); }
      if (!q.pos.every(Number.isFinite)) bad++;
      if (!q.down) air += STEP;
      if ((q.rescues || 0) > seen) { seen = q.rescues; back.push(q.pos.map((v) => f(v, 0)).join(",")); q.place(start(), rnd() * 360); prev = [...q.pos]; }
      still = Math.abs(q.speed) < 1 ? still + STEP : 0;
      if (still > 2) { if (q.Y[1] < .5) roof++; else stuck++; still = 0; hits += q.hits; q.place(start(), rnd() * 360); prev = [...q.pos]; }
    });
    hits += c.hits;
  }
  console.log(`miasto: ${N} min losowej jazdy, ${f(dist / 1000)} km, do ${f(topv, 0)} km/h, mocnych uderzeń ${hits}, w powietrzu ${f(air, 0)} s`);
  console.log(`  kroki ze środkiem auta w ścianie: ${inwall}, w bryle: ${inbox}; powroty z pustki: ${back.length}; dach: ${roof}; utknięcia przy przeszkodzie: ${stuck}; NaN: ${bad}; ${f((Date.now() - cpu) / N / 60, 1)} ms na sekundę jazdy`);
  if (deep.size) console.log("  w środku:", [...deep].map(([k, n]) => `${k} (${n})`).join(" | "));
  if (back.length) console.log("  powroty:", back.join(" | "));
}
