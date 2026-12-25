// Wspólne dla odtworz.js, poslizg.js, zakret.js i przebieg.js: jezdnia z logu, start auta ze stanu z logu i jeden krok gry.
const fs = require("fs"), path = require("path"), { Vehicle } = require(process.env.VEHICLE || path.join(__dirname, "../m1/viewer/vehicle.js")), D = 57.2958;
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], KOLA = [0, 2, 1, 3]; // koła u nas: przód P, przód L, tył P, tył L; w grze: przód P, tył P, przód L, tył L
const poslizg = (V, X, Z) => Math.atan2(dot(V, X), Math.abs(dot(V, Z))) * D;
const auto = (id) => { const window = {}; new Function("window", fs.readFileSync(path.join(__dirname, `../m1/viewer/cars/${id}.js`), "utf8"))(window); return window.CAR; };
// jezdnia: płaszczyzna pod autem, pochylona jak w grze w tym kroku
const road = { x: 0, z: 0, h: 0, n: [0, 1, 0], type: 5 }, at = (x, z) => road.h - (road.n[0] * (x - road.x) + road.n[2] * (z - road.z)) / road.n[1];
const swiat = { ground: (x, z) => ({ h: at(x, z), n: road.n, type: road.type }), surfaces: () => [1], wall: () => null, boxesNear: () => [] };
const tilt = (r, c) => { const x = c ? c.pos[0] : 0, z = c ? c.pos[2] : 0, l = Math.hypot(...r.N); road.h = c ? at(x, z) : 0; road.x = x; road.z = z; road.n = !(r.N[1] > .5) ? [0, 1, 0] : r.N.map((q) => q / l); road.type = Math.max(0, r.typ[1]); };
const pomoc = (c, r) => { c.bump = r.help > 0 ? c.time - 2 + Math.min(1, Math.max(0, (r.grip - 1) / .33 / r.help)) : -9; }; // pomoc gry po zderzeniu
const osie = (c, r) => KOLA.forEach((g, i) => { const w = c.wheels[i]; w.at[0] = w.ref[0] = r.kx[g]; w.at[2] = w.ref[2] = r.kz[g]; }); // po zderzeniu oś bywa przesunięta
function start(car, r) {
  tilt(r); const c = new Vehicle(car, swiat); c.place([0, 0, 0], Math.atan2(r.Z[0], r.Z[2]) * D);
  for (let i = 0; i < 240; i++) c.step({ gas: 0, brake: 1, steer: 0 });
  const g = r.gear || -1;
  Object.assign(c, { vel: [...r.V], was: [...r.V], ang: [...r.W], steer: -r.steer, stick: -r.dc, bal: r.bal, gear: g, side: r.side, gx: (r.side - .5) / c.p(496) || 0, pulls: r.react * 25, pulled: 1, react: r.react, shoe: [...r.shoe], help: r.help, tick: 0 });
  c.rolling(r.shaft * c.conv, g); Object.assign(c, { rpm: r.rpm, clutch: r.clutch, open: r.clutch < 1 && !r.gas });
  osie(c, r); pomoc(c, r);
  c.wheels.forEach((w, i) => { // koło toczy się z prędkością jezdni pod nim, opona ma ugięcie i ciepło z logu
    const k = KOLA[i], v = c.velAt(c.Z.map((q, j) => q * w.at[2] + c.X[j] * w.at[0])), a = w.front ? c.steer : 0, z = dot(v, c.Z), x = dot(v, c.X), s = x * Math.cos(a) - z * Math.sin(a);
    w.roll = z * Math.cos(a) + x * Math.sin(a); w.rim = r.wv[k]; w.slip = Math.atan2(s, Math.max(Math.abs(w.roll), 5)); w.ratio = (w.rim - w.roll) / Math.max(Math.abs(w.roll), 1.5); w.slide = Math.hypot(s, w.rim - w.roll); w.vel = v;
    w.lag = [-r.lag[k], r.lr[k]]; w.heat = r.ht[k]; w.brush = [...r.br[k]];
  });
  return c;
}
// s: krok z logu, q: następny. Siły raz, potem ruch przez 1/30 albo 1/24 s: gra dzieli tak klatki
function krok(c, s, q) {
  tilt(s, c); osie(c, s); pomoc(c, s); c.stick = -q.dc;
  c.beat({ gas: s.gas, brake: s.brake, hand: s.hand, steer: -q.dc });
  const go = Math.hypot(...q.P.map((x, k) => x - s.P[k])) / Math.max(.5, Math.hypot(...q.V)) < .0375 ? 1 / 30 : 1 / 24;
  for (let k = 0; k < 10; k++) c.move(go / 10);
}
module.exports = { Vehicle, D, dot, poslizg, auto, start, krok };
