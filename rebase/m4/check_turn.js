// Zakręty na płaskim: node m4/check_turn.js [numery aut]. Cele: pomiary oryginału z driversf-forza,
// research/handling.md ("Round 4 in game", "can't exit a drift"); mierzono tam inne auta tej klasy.
"use strict";
const fs = require("fs"), path = require("path"), V = path.join(__dirname, "../m1/viewer");
const { Vehicle, STEP } = require(process.env.VEHICLE || path.join(V, "vehicle.js"));
const flat = { ground: () => ({ h: 0, n: [0, 1, 0], type: 5 }), surfaces: () => [1], wall: () => null, boxesNear: () => [] };
const D = 180 / Math.PI, f = (x, n = 0) => x.toFixed(n).padStart(4);
for (const id of process.argv.length > 2 ? process.argv.slice(2) : [62]) {
  const window = {};
  new Function("window", fs.readFileSync(path.join(V, `cars/${id}.js`), "utf8"))(window);
  // input(t) od prędkości kmh; zwraca przebieg
  const run = (kmh, s, input) => {
    const c = new Vehicle(window.CAR, flat), out = [];
    for (let i = 0; i < 1 / STEP; i++) c.step({ gas: 0, brake: 0, steer: 0 });
    c.vel = [0, 0, kmh / 3.6]; c.rolling(kmh / 3.6, Math.max(1, c.gears.findIndex((g) => kmh / 3.6 / c.conv / g < .8 * c.p(42)) + 1));
    let turn = 0;
    for (let i = 0; i < s / STEP; i++) {
      c.step({ gas: 0, brake: 0, steer: 0, hand: false, ...input(i * STEP) });
      const side = c.vel[0] * c.X[0] + c.vel[2] * c.X[2];
      turn += c.ang[1] * STEP * D;
      out.push({ t: i * STEP, yaw: c.ang[1] * D, slip: Math.hypot(...c.vel) > 2 ? Math.abs(Math.atan2(side, c.speed)) * D : 0, v: Math.hypot(...c.vel) * 3.6, turn, wheel: c.steer * D });
    }
    return out;
  };
  const part = (o, a, b, k) => { const q = o.filter((x) => x.t >= a && x.t <= b); return q.reduce((s, x) => s + x[k], 0) / q.length; };
  const top = (o, k) => Math.max(...o.map((x) => x[k]));
  console.log(`== ${id} ${window.CAR.name.split("|")[0]}`);
  for (const gas of [1, 0]) { const o = run(69, 1, () => ({ gas, steer: 1 })); console.log(`skręt 1 s od 69 km/h, gaz ${gas}: ${f(part(o, .4, .9, "yaw"))} st./s (gra: 55-61 osobowe, 43 pickup), poślizg ${f(top(o, "slip"))}, prędkość na końcu ${f(o.at(-1).v)}`); }
  for (const kmh of [40, 55, 80, 120]) { const o = run(kmh, 5, () => ({ gas: 1, steer: 1 })); console.log(`gaz i pełny skręt 5 s od ${f(kmh)}: ${f(part(o, 2, 5, "yaw"))} st./s, poślizg do ${f(top(o, "slip"))}, koła ${f(part(o, 2, 5, "wheel"))} st., prędkość ${f(o.at(-1).v)}`); }
  { const o = run(74, 4, (t) => ({ steer: t < 1 ? 1 : 0, hand: t < .6 })); console.log(`ręczny 0,6 s ze skrętem od 74: obrót ${f(o.at(-1).turn)} st. (gra: Charger 45, 370Z 52, CTS-V 49, Mito 88), poślizg do ${f(top(o, "slip"))}`); }
  { const o = run(97, 10, (t) => ({ gas: 1, steer: t < 1.2 ? -1 : t < 2.4 ? 1 : 0, hand: t < .6 })), last = o.findLast((x) => x.slip > 5 || Math.abs(x.yaw) > 10);
    console.log(`drift na gazie od 97, wyjście: ${last ? f(last.t, 1) : 0} s (gra: 2,3-5,6), poślizg do ${f(top(o, "slip"))}`); }
  { const o = run(100, 3, (t) => ({ gas: 1, steer: t < .5 ? 1 : t < 1 ? -1 : 0 })); console.log(`slalom na gazie od 100: poślizg do ${f(top(o, "slip"))}, po 3 s obrót ${f(o.at(-1).yaw)} st./s, prędkość ${f(o.at(-1).v)}`); }
}
