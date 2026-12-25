// Jeden krok gry w vehicle.js, porównany z zapisem. Uruchamia krok.py.
const fs = require("fs"), path = require("path"), { Vehicle, V } = require(process.env.VEHICLE || path.join(__dirname, "../m1/viewer/vehicle.js"));
const [dir, names, want] = process.argv.slice(2), K = Math.PI / 2048, D = 57.2958, G2O = [0, 2, 1, 3]; // koła u nas: przód P, przód L, tył P, tył L; w grze: przód P, tył P, przód L, tył L
for (const name of names.split(",")) {
  const L = JSON.parse(fs.readFileSync(path.join(dir, name + ".json"))), window = {};
  new Function("window", fs.readFileSync(path.join(__dirname, `../m1/viewer/cars/${parseInt(name)}.js`), "utf8"))(window);
  const c = new Vehicle(window.CAR, { ground: () => null, surfaces: () => [], wall: () => null, boxesNear: () => [] }), E = {}, skala = {};
  const err = (k, i, ours, game) => { (E[k] ??= []).push([Math.abs(ours - game), i, ours, game]); (skala[k] ??= []).push(Math.abs(game)); };
  const { steering } = c;
  for (let i = 1; i + 1 < L.t.length; i++) {
    const a = {}, b = {}, e = {}; for (const k in L.a) if (k !== "w") { a[k] = L.a[k][i]; b[k] = L.b[k][i]; e[k] = L.a[k][i + 1]; }
    const A = G2O.map((g) => { const w = {}; for (const k in L.a.w[g]) w[k] = L.a.w[g][k][i]; return w; }), B = G2O.map((g) => { const w = {}; for (const k in L.b.w[g]) w[k] = L.b.w[g][k][i]; return w; });
    if (!a.V[0] && !a.V[2]) continue;
    Object.assign(c, { pos: a.P, X: a.X, Y: a.Y, Z: a.Z, vel: a.V, ang: a.W, steer: -a.steer[0] * K, stick: -a.dc[0], hold: a.grip[0], bal: a.bal[0], side: a.bal[1], react: a.react[0], gx: a.acc[0], push: a.push, was: a.was,
      shoe: a.shoe, clutch: a.clutch[0], rpm: a.clutch[1], shaft: a.shaft[0], axle: a.shaft[0] * c.conv, gear: b.gear || -1 });
    c.wheels.forEach((w, k) => Object.assign(w, { at: [A[k].at[0], w.at[1], A[k].at[2]], ref: A[k].at, rim: A[k].rim[0], lag: [A[k].vf[2] * 1, A[k].lag[0]], heat: A[k].rim[3], slip: A[k].vf[1], ratio: A[k].rim[1], slide: 0 }));
    c.wheels.forEach((w, k) => { w.lag[0] = -A[k].vf[2]; });
    c.recover = () => {}; c.steering = () => {}; c.warm = () => {}; c.engine = () => { c.axle = c.wheels.filter((w) => w.share > 0).reduce((s, w, k, q) => s + 0, 0) + b.shaft[0] * c.conv; };
    c.pedals = () => ({ gas: Math.abs(b.pedal[0]), brake: b.pedal[1] });
    c.cast = (w) => { const q = B[c.wheels.indexOf(w)]; w.touch = q.typ !== -2 && q.c[0] > -.3 ? 1 : 0; w.c = q.c[0]; w.contact = w.touch ? q.con : null; w.ground = w.touch ? { h: q.con[1], n: q.n, type: q.typ } : null; w.brush = q.brush; };
    const parts = []; const tyre = Vehicle.prototype.tyre, spring = Vehicle.prototype.spring;
    c.tyre = function (w, s) { const r = tyre.call(this, w, s); w.out = r; return r; }; c.spring = function (w) { return w.up_ = spring.call(this, w); };
    const gas = Math.max(0, a.gas[0]), brk = Math.max(0, a.gas[1]);
    c.beat({ gas, brake: brk, hand: !!L.hand[i], steer: -a.dc[0] });
    err("balans", i, c.bal, b.bal[0]); err("strona", i, c.side, b.bal[1]);
    c.wheels.forEach((w, k) => {
      const q = B[k], o = w.front ? " przod" : " tyl", dot = V.dot;
      err("obrot kola" + o, i, w.rim, q.rim[0]); err("blokada" + o, i, w.lock, q.lock[0]);
      if (!w.touch) return;
      const F = V.add(q.Fl, q.Fs); err("sprezyna" + o, i, w.up_, Math.hypot(...q.Fy)); err("opona wzdl" + o, i, w.out.fx, dot(F, q.fwd)); err("opona bok" + o, i, w.out.fy, dot(F, w.side)); err("kierunek" + o, i, Math.atan2(...["X", "Z"].map((x) => dot(w.fwd, a[x]))) * D, Math.atan2(...["X", "Z"].map((x) => dot(q.fwd, a[x]))) * D);
    });
    if (L.t[i + 1] - L.t[i] > .06) continue;
    const dv = V.add(e.V, a.V, -1), our = V.add(c.vel, a.V, -1), jump = Math.hypot(...V.add(dv, our, -1)); // zderzenie: osobna sprawa
    if (jump < .6) { ["bok", "gora", "przod"].forEach((n, j) => err("dV " + n, i, V.dot(our, [a.X, a.Y, a.Z][j]), V.dot(dv, [a.X, a.Y, a.Z][j])));
      if (!e.help[0]) { const dw = V.add(e.W, a.W, -1), ow = V.add(c.ang, a.W, -1); ["pochylenie", "obrot", "przechyl"].forEach((n, j) => err(n + (c.wheels.every((w) => w.touch) ? "" : " w locie"), i, V.dot(ow, [a.X, a.Y, a.Z][j]) * D * 25, V.dot(dw, [a.X, a.Y, a.Z][j]) * D * 25)); } }
    // kierownica: kolejny krok, z predkosciami kol z tego kroku
    c.pos = e.P; c.X = e.X; c.Y = e.Y; c.Z = e.Z; c.vel = e.V; c.ang = e.W; c.stick = -e.dc[0]; c.steer = -b.steer[0] * K;
    c.wheels.forEach((w, k) => { w.vel = B[k].vel; w.slide = Math.hypot(B[k].vf[0] - B[k].rim[0], V.dot(B[k].vel, B[k].side)); });
    steering.call(c, Math.atan2(V.dot(c.vel, c.X), Math.max(Math.abs(c.speed), .5)), .04); err("skret kol st", i, c.steer * D, -e.steer[0] * K * D);
  }
  if (want) { const k = Object.keys(E).find((q) => q.startsWith(want)) || want; for (const [d, i, o, g] of E[k].sort((x, y) => y[0] - x[0]).slice(0, 25)) console.log(name, k, "krok", i, "nasz", o.toFixed(4), "gra", g.toFixed(4), "km/h", (Math.hypot(...L.a.V[i]) * 3.6).toFixed(0), "typ", G2O.map((q) => L.b.w[q].typ[i]).join(","), "hamulec", L.b.pedal[i][1].toFixed(1), "reczny", L.hand[i], "kier", (-L.a.dc[i][0]).toFixed(2), "skret", (-L.a.steer[i][0] * K * D).toFixed(1), (-L.b.steer[i][0] * K * D).toFixed(1), "pomoc", L.b.help[i][0].toFixed(2)); continue; }
  console.log(`\n${name.padEnd(22)} probek   blad: mediana      90%      97%      99% | typowa wartosc (90%)`);
  for (const k of Object.keys(E).sort()) { const x = E[k].map((q) => q[0]).sort((p, q) => p - q), z = skala[k].sort((p, q) => p - q), at = (q) => x[Math.min(x.length - 1, x.length * q | 0)].toFixed(4).padStart(9); console.log(k.padEnd(22), String(x.length).padStart(6), "        ", at(.5), at(.9), at(.97), at(.99), "|", z[z.length * .9 | 0].toFixed(3)); }
}
