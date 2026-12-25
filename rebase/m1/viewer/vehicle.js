// Car physics driven by the game's own parameters (VO3D). Meaning of the parameters:
// driversf-forza (MIT), research/handling.md; the numbers in p(...) are the parameter numbers used there.
// The game works out all forces 25 times a second, changes the speed in one go and lets the car coast until the next beat. `beat` does the same,
// in the same order. Every formula was checked step by step against driving recorded in the game (m5/krok.py). Mine: collisions and whatever is marked "mine".
// Car axes: +z front, +y up, +x left. SI units. No DOM, so it also runs in node.
"use strict";
if (typeof require !== "undefined" && typeof World === "undefined") Object.assign(globalThis, require("./collision.js"));
const STEP = 1 / 240, UNIT = 25, RPM = Math.PI / 30; // UNIT: 25 N per unit of force in the game
const TICK = .04; // the game's beat. Forces are kept in the game's unit, where force / mass is the change of speed in one beat
// Surface types (table at 0xE3755C): grip and "soft" (sand, grass, dirt); all others 1 and 0
const GRIP = { 2: .7, 3: .7, 4: .7, 7: .7, 17: 0, 20: .5, 22: 2, 28: 0 }, SOFT = { 2: 1, 3: 1, 4: 1, 7: 1 };
const KERB = 29; // surface type of the side of a kerb
const GONE = .3, HIGH = .4; // a wheel looks for the road from 0.4 m above its lowest point to 0.3 m below it
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const V = {
  add: (a, b, s = 1) => [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s],
  dot: (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2],
  cross: (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
  norm: (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; },
};

class Vehicle {
  constructor(car, world) {
    const d = car.drive;
    this.p = (i) => d.params[i] || 0;
    const p = this.p;
    this.world = world; this.mass = p(0); this.g = -p(140);
    this.inertia = [p(15) * p(26), p(16) * p(26), p(17) * p(26)];
    this.com = [0, p(30), p(32)];
    this.sag = Math.max(p(4), this.g * p(0) / (4 * UNIT * p(1)));
    this.conv = p(361) * p(360) * RPM;           // shaft speed -> m/s
    this.gears = Array.from({ length: Math.round(p(282)) }, (_, i) => p(276 + i));
    const mid = d.wheels.reduce((s, w) => s + w.hub[2], 0) / d.wheels.length;
    this.wheels = d.wheels.map((w) => {
      const front = w.hub[2] > mid;
      return { front, r: w.radius, at: V.add([w.hub[0], d.hubY, w.hub[2]], this.com, -1), share: front ? p(371) : 1 - p(371),
        up: 0, c: 0, load: 0, heat: 0, spin: 0, slip: 0, ground: null, contact: null };
    });
    for (const w of this.wheels) w.ref = V.add(w.at, [0, 1, 0], -w.r - this.sag - p(25)); // lowest point of the unloaded wheel
    // wheel load at rest: p345 already contains the weight distribution, so only the change of load counts
    const axis = (front) => { const w = this.wheels.filter((q) => q.front === front); return { n: w.length, z: w.reduce((t, q) => t + q.at[2], 0) / w.length }; };
    const F0 = axis(true), R0 = axis(false);
    for (const w of this.wheels) w.rest = this.mass * this.g * (w.front ? -R0.z / F0.n : F0.z / R0.n) / (F0.z - R0.z);
    this.lo = V.add(car.min, this.com, -1); this.hi = V.add(car.max, this.com, -1);
    this.place([0, 0, 0], 0);
  }

  // heading in degrees: front = (sin h, 0, cos h)
  place(at, heading) {
    const a = heading * Math.PI / 360, g = this.world.ground(at[0], at[2], at[1] + 2);
    const y = (g ? g.h : at[1]) - this.wheels[0].ref[1] - this.sag;
    Object.assign(this, { pos: [at[0], y, at[2]], q: [0, Math.sin(a), 0, Math.cos(a)], vel: [0, 0, 0], ang: [0, 0, 0],
      steer: 0, stick: 0, gear: 1, shift: 0, rpm: this.p(40), shaft: 0, clutch: 0, open: true, auto: false, cut: 0, tick: 0, react: 0, pulls: 0, pulled: 0, axle: 0, bal: this.p(345), level: 1, push: [0, 0], gx: 0, side: .5, hits: 0, hit: 0, time: 0, lost: 0,
      was: [0, 0, 0], shoe: [this.p(365), this.p(365)], help: 0, hold: 1, bump: -9, rear: 0, front: 0 });
    for (const w of this.wheels) { w.c = -GONE; w.heat = 0; w.over = 0; w.roll = 0; w.rim = 0; w.brush = [0, 0, 0]; w.lag = [0, 0]; w.slip = 0; w.ratio = 0; w.slide = 0; w.load = 0; w.touch = 0; w.ground = w.contact = w.vel = w.fwd = null; w.up = 0; w.lock = 0; }
    this.down = 0;
    this.turn(); this.safe = { pos: [...this.pos], q: [...this.q] }; this.safeAt = 0;
  }

  turn() { // quaternion -> car axes in the world
    const [x, y, z, w] = this.q;
    this.X = [1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w)];
    this.Y = [2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w)];
    this.Z = [2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y)];
  }
  world_(l) { return V.add(V.add(V.add(this.pos, this.X, l[0]), this.Y, l[1]), this.Z, l[2]); }
  invI(t) { // inverse inertia in the world times t
    return [this.X, this.Y, this.Z].reduce((s, a, i) => V.add(s, a, V.dot(a, t) / this.inertia[i]), [0, 0, 0]);
  }
  velAt(r) { return V.add(this.vel, V.cross(this.ang, r)); }
  get speed() { return V.dot(this.vel, this.Z); }
  get shown() { // the game's speedometer, km/h
    const v = Math.abs(this.speed);
    return 3.6 * (v <= 22 ? v : v * Math.min(1.3, 1 + ((v - 22) * .00995) ** 1.7));
  }

  torque(rpm) { // shape of the torque curve
    const p = this.p, x = Math.max(rpm - p(40), 0) / (p(42) - p(40));
    return Math.max(0, x < p(524) ? x / p(524) * (1 - p(522)) + p(522) : 1 - (x - p(524)) / (1 - p(524)) * (1 - p(523)));
  }
  // The car is already moving: sets wheel, shaft and engine speeds (tests, replaying recordings)
  rolling(v, gear) {
    this.gear = gear; this.axle = v; this.shaft = v / this.conv; this.rpm = Math.max(this.p(40), this.shaft / this.rel); this.clutch = 1; this.open = this.auto = false;
    for (const w of this.wheels) w.roll = w.rim = v;
  }
  get rel() { return this.gear < 0 ? this.p(275) : this.gears[this.gear - 1]; }

  get crawl() { return Math.abs(this.gears[0] * this.conv * this.p(40)) * 2.5; } // threshold of slow driving (0x8C2960), 5.5 m/s for the Challenger

  // Gear change (0x8C2F00): up near the end of the revs, down when the lower gear has the revs and pulls 5% harder.
  change(v, gas) {
    const p = this.p, g = this.gears, red = p(42), at = (rel) => v / (rel * this.conv), was = this.gear;
    const up = p(183) + (p(186) - p(183)) * gas, low = p(184) + (p(185) - p(184)) * gas;
    const spin = (this.rpm + 1) / (Math.abs(at(g[was - 1])) + 1), pull = (rpm, rel) => this.torque(rpm) / rel;
    while (this.gear < g.length) {
      const a = g[this.gear - 1], b = g[this.gear], next = (1 + p(362)) * at(b) * spin, now = at(a) * spin;
      if (b / a * next < 1.1 * red * low) break;
      if (now <= red * up && (pull(next, b) <= pull(now, a) * 1.05 || up <= low)) break;
      this.gear++;
    }
    for (let rpm = this.rpm; this.gear === was || this.gear < was;) {
      if (this.gear < 2) break;
      const a = g[this.gear - 2], lower = at(a);
      if (red * low <= lower || pull(lower, a) <= pull(rpm, g[this.gear - 1]) * 1.05 || up <= low) break;
      this.gear--; rpm = lower;
    }
    if (this.gear !== was) { this.auto = this.open = true; this.shift = Math.floor(p(516) / TICK + 1e-6); }
  }

  // Engine, clutch and shaft, one step of 0.04 s (0x8C3CF0). Checked against the recordings: revs and shaft match in every step.
  // v: rolling speed of the driven wheels, slip: are the tyres sliding (the game does not change gear then).
  engine(v, gas, slip, locked) {
    const p = this.p, idle = p(40), red = p(42), back = this.gear < 0, conv = this.conv;
    if (this.auto) { // after a gear change the throttle matches the revs by itself
      const at = () => v / (this.rel * conv);
      if (!back) {
        while (this.gear < this.gears.length && at() > p(183) * red) this.gear++;
        while (this.gear > 1 && at() < idle) this.gear--;
      }
      gas = this.rpm <= at() ? 1 : 0; this.open = true;
    }
    const slow = Math.abs(v) < this.crawl;
    const slack = () => { const w = Math.max(idle, v / (this.rel * conv)); return (this.rpm - w) / (red - idle); };
    if (!locked && this.rpm >= idle) {
      if (!slow) {
        if (this.open || this.auto) {
          if (this.shift > 0) this.shift--;
          else if (Math.abs(slack()) < p(362) || !this.auto) this.open = this.auto = false;
        }
      } else {
        if (gas >= .1) { if (this.open && this.rpm > .9 * red) this.clutch = 1; this.open = false; } else this.open = true;
        this.auto = false;
      }
      if (!this.auto && !slip && !back) {
        const odd = slow || this.shaft * v < 0, free = slack();
        if ((free < p(362) || odd) && free < .1) { this.change(v, gas); if (this.auto) gas = 0; }
      }
    }
    if (this.gear > 1 || !slow || gas > .6 || this.auto || locked) {
      if (locked || this.rpm < idle) { this.open = true; this.auto = false; }
      this.clutch = clamp(this.clutch - (this.open ? 1 : -.1), 0, 1);
    } else { // pulling away slowly on light throttle
      const low = (1 - p(364)) * idle, rel = this.rel, want = Math.abs(conv * rel * ((red - low) * .6 + low) * clamp((gas - .1) / .5, 0, 1));
      this.open = this.rpm < idle || (this.shaft / rel < this.rpm) !== (Math.abs(conv * this.shaft) < want);
      this.clutch = this.open ? 0 : Math.min(1, this.clutch + .01);
    }
    if (this.rpm > red) { gas *= .5; this.cut = 4; }
    const low = (1 - p(364)) * idle, target = (red - low) * gas + low, rpm = this.rpm, old = this.shaft, rel = this.rel;
    const power = this.torque(rpm) * clamp((target - rpm) / Math.max(100, p(364) * target) + 1, 0, 1);
    const x = Math.abs(this.speed) / (p(160) * .447019), k = x < .9 ? 1 : x <= 1 ? 1 - ((x - .9) / .1) ** 4 * gas : 1 - gas; // speed limiter
    const drag = (Math.abs(rpm) * p(359) + p(358)) * rpm + p(357), a = TICK / p(355), b = TICK / p(356);
    const gap = rpm - old / rel, cap = p(18) * this.clutch, grip = Math.abs(gap) <= .1 ? 0 : clamp(gap, -cap, cap) / gap * Math.sign(rel);
    const road = v / conv; let pull = p(361) * this.react, load = old - road;
    if (Math.abs(load) <= 1e-4) load = 0; else { load = pull / load; if (load < 0) { load = -load; pull = -pull; } }
    const rub = .002 * old, n = (grip / rel + load) * b + 1; // drivetrain drag
    const next = (((load * old - pull - rub) * b + old) * grip * a + ((.25 * p(18) * power * k - drag) * a + rpm) * n) / ((load * b + 1) * grip * a * rel + n);
    this.rpm = Math.abs(next) > 20000 ? rpm : next;
    this.shaft = this.clutch ? (((this.rpm * grip + load * old) - pull - rub) * b + old) / n : road;
    this.axle = this.shaft * conv;
  }

  // Speeds of the driven wheels (0x8C0DF0): each rolls on its own and the differential (p497) shares the excess of the axle.
  // The wheel on the side with less grip gets more.
  spread(v) {
    const p = this.p, over = this.axle - v, wheels = this.wheels, weak = Math.min(this.side, 1 - this.side);
    const full = 2 * p(368) / (4 * p(369)) * Math.abs(v / (Math.abs(over) < 1e-5 ? 1e-5 : over));
    const less = full < 1 - weak ? weak / (1 - weak) * full : weak;
    for (const w of wheels) {
      if (!(w.share > 0)) { w.over = 0; continue; }
      const mate = wheels.find((q) => q !== w && q.front === w.front && Math.sign(q.at[0]) !== Math.sign(w.at[0]));
      let part = 1;
      if (p(497) > 1 && Math.abs(over) > 1e-5) {
        if (!w.touch) part = mate && mate.touch ? 2 : 1; else if (mate && !mate.touch) part = 0;
        else part = 2 * ((w.at[0] > 0) === (1 - this.side < this.side) ? 1 - less : less);
      }
      w.over = ((part - 1) * (p(497) - 1) + 1) * w.share * over;
    }
  }

  mu(slide) { const p = this.p; return p(376) * p(378) / (p(376) + slide) + p(377); }

  // How much of its speed the brake takes from the wheels (1: locked), 0x8BCBB0. The brake bites over a few beats: the front ends at 0.23, the rear locks.
  // The handbrake locks the rear at once. Gas and brake together when standing: the front is held, the rear spins.
  brakes(gas, brake, hand, both, v) {
    const p = this.p, full = p(365), rest = p(366), f = clamp(brake, 0, 1), s = this.shoe, touch = this.wheels.every((w) => !w.front || w.touch);
    let front = 0, rear = 0;
    if (f >= p(166) && touch && Math.abs(v) > p(24) && gas < .5) {
      s[0] = Math.max(Math.min(s[0], rest * full), s[0] - 25); front = 1 - s[0] / full;
      s[1] = full - (full - s[0]) * p(393); rear = Math.min(1, front * p(393));
    } else {
      const burn = both > p(166) && gas > .5 && Math.abs(v) < p(24);
      if (burn) { s[0] = Math.max(0, s[0] - 25); front = 1 - s[0] / full; }
      else if (f > 1e-5) { s[0] = (1 - (1 - rest) * f) * full; front = .95 * f * (1 - rest); }
      else { s[0] = Math.min(full, s[0] + 100); front = 1 - s[0] / full; }
      if (burn) s[1] = full; else { s[1] = full - (full - s[0]) * p(393); rear = clamp(front * p(393), 0, 1); }
    }
    if (hand) rear = 1;
    const soften = (k) => k < .9 ? k / 3.6 : k;
    this.front = soften(front); this.rear = soften(rear);
  }

  // Angle of the front wheels (0x8AF860, matches the recordings to about 0.2 deg). At low speed and in a big slide the steering
  // acts directly; otherwise the wheels follow the direction the front travels in (automatic countersteer p380) plus what the tyre can hold.
  steering(slip, dt) {
    const p = this.p, v = this.speed, lock = p(298) * Math.PI / 180, yaw = V.dot(this.ang, this.Y), old = this.steer;
    const w = this.wheels.find((q) => q.front), at = w.at[2];
    const seen = this.wheels.filter((q) => q.front && q.vel), mean = (f) => seen.reduce((s, q) => s + f(q), 0) / seen.length;
    const along = seen.length ? mean((q) => V.dot(q.vel, this.Z)) : v, across = seen.length ? mean((q) => V.dot(q.vel, this.X)) : V.dot(this.vel, this.X) + yaw * at;
    const path = Math.atan2((along < 0 ? -1 : 1) * across, Math.max(Math.abs(along), .5));
    const lat = w.vel ? this.wheels[0].slide : -Math.sin(old) * v + Math.cos(old) * (V.dot(this.vel, this.X) + yaw * at);
    const b = clamp((Math.abs(v) - 1) / p(470), 0, 1), hold = p(379) * p(368) / p(367) * this.mu(Math.abs(lat));
    const follow = ((p(380) - 1) * b + 1) * path, full = this.stick * lock, f = Math.min(1, Math.abs(slip) * p(381));
    let aim = hold * this.stick + follow;
    if (v > p(383)) aim -= yaw * p(382) * clamp((v - p(383)) / (p(384) - p(383)), 0, 1);
    aim = (1 - (1 - f) * b) * full + (1 - f) * b * aim;
    const k = Math.min(1, Math.abs(slip) * p(391)), mix = (i, j) => p(i) + (p(j) - p(i)) * k;
    // Back towards the direction of travel fast, then slowly just around it, then further out: three speeds within one beat
    const way = Math.sign(aim - old), most = mix(389, 390), near = mix(387, 388); let at_ = old, left = dt;
    if ((old - path) * (aim - old) < 0) { const t = Math.min(left, Math.abs(aim - old) / most, Math.abs(path - old) / most); at_ += way * most * t; left -= t; if (Math.abs(aim - at_) < 1e-6 || left < 1e-6) left = 0; else at_ = path; }
    if (left && Math.abs(at_ - path) < .05) { const t = Math.min(left, Math.min(Math.abs(aim - at_), Math.abs(.05 + at_ - path)) / near); at_ += way * near * t; left -= t; }
    if (left > 0) at_ += clamp(aim - at_, -mix(385, 386) * left, mix(385, 386) * left);
    let move = at_ - old;
    const least = (full - old) * mix(494, 495) * dt;
    if ((Math.abs(move) < Math.abs(least) || move * least < 0) && hold < Math.abs(full - follow)) move = least;
    this.steer = clamp(old + move, -lock, lock);
  }

  // Assist (0x8BD9B0, matches the recordings in every step): the rear's share of the grip and the total level.
  // Left out: p346-p350 and p372, zero in the cars checked.
  assist(input, slip, dt) {
    const p = this.p, v = this.speed, fast = Math.hypot(...this.vel), yaw = V.dot(this.ang, this.Y);
    const lat = (z) => V.dot(this.vel, this.X) + yaw * z, back = v < 0 ? -1 : 1;
    const front = Math.atan2(back * lat(this.wheels.find((q) => q.front).at[2]), Math.max(Math.abs(v), .5));
    const rear = Math.atan2(back * lat(this.wheels.find((q) => !q.front).at[2]), Math.max(Math.abs(v), .01));
    // sideways acceleration, smoothed (+0xD54)
    this.gx += (V.dot(V.add(this.vel, this.was, -1), this.X) / TICK - this.gx) * .25; this.was = [...this.vel];
    let bal = p(345) + p(373) * this.push[0] + p(374) * this.push[1] + p(351) * clamp(Math.abs(Math.sin(front - this.steer)) * v * .03, -1, 1);
    this.level = 1 + p(510) * (v / 1000) ** 2;
    if (!input.hand && Math.abs(rear) > p(353) && fast > p(411)) {
      const s = Math.min(1, (fast - p(411)) * p(412)) * clamp((Math.abs(rear) - p(353)) * p(354), -1, 1);
      const with_ = clamp(this.steer / (p(298) * Math.PI / 180), -1, 1); // full strength when steering into the slide, none the other way
      bal += p(352) * s * (1 - clamp(Math.abs(with_ - Math.sign(rear)) * .5, 0, 1));
      this.level += p(375) * s;
    }
    bal = clamp(bal + p(511) * (v / 1000) ** 2, 0, 1);
    this.side += clamp(clamp(.5 + p(496) * this.gx, 0, 1) - this.side, -p(344) * 25 * dt, p(344) * 25 * dt);
    this.bal += clamp(bal - this.bal, -p(344) * 25 * dt, p(344) * 25 * dt);
  }

  // Pedals (0x8BC6E0, matches the recordings). S brakes at speed; below the threshold it selects reverse at once
  // and brakes with the engine, so the car passes through zero without a jerk. W works the same way when reversing.
  pedals(input) {
    const { gas, brake } = input, v = this.speed, hand = !!input.hand, axle = hand ? v : this.axle, was = this.gear;
    const limit = this.crawl, fast = Math.abs(axle), both = gas - brake, ahead = this.gear > 0;
    let drive = gas, stop = brake;
    if (fast >= limit) {
      if (!hand && brake > 0 && ahead && v < -limit || !(axle > 0 || hand || (ahead && gas > 0))) { drive = -brake; stop = gas; }
    } else if (!(gas > .1 && brake > .1)) {
      if (Math.abs(both) < .6 && both * axle < 0 && fast > 1) { drive = 0; stop = Math.abs(both); }
      else if (Math.abs(both) < .1 && fast < 1) { drive = 0; stop = 1; } // standing: the game holds the brake by itself
      else { drive = both; stop = (1 - fast / limit) * clamp(.3 - Math.abs(both) * 4, 0, 1); }
    }
    if (drive < 0) this.gear = -1; else if (drive > 0 && this.gear < 0) this.gear = 1; // no pedal: the gear stays
    if (this.gear < 0 !== was < 0) { this.clutch = 0; this.open = this.auto = false; }
    return { gas: Math.abs(drive), brake: stop };
  }

  step(input) {
    this.tick += STEP;
    if (this.tick > TICK - 1e-6) { this.tick -= TICK; this.beat(input); }
    this.move(STEP);
  }

  // The car coasts at a steady speed; collisions are mine
  move(dt) {
    this.time += dt;
    this.pos = V.add(this.pos, this.vel, dt);
    const [x, y, z, w] = this.q, [i, j, k] = this.ang, h = dt / 2;
    const q = [x + h * (i * w + j * z - k * y), y + h * (j * w + k * x - i * z), z + h * (k * w + i * y - j * x), w - h * (i * x + j * y + k * z)];
    const l = Math.hypot(...q); this.q = q.map((c) => c / l);
    this.turn();
    this.collide();
    this.rescue(dt);
    for (const u of this.wheels) { // where the wheel is drawn; mine: smoothed over a few steps
      let c = -GONE;
      if (u.touch) { const n = u.ground.n; c = V.dot(n, V.add(u.contact, this.world_(u.ref), -1)) / Math.max(.3, V.dot(n, this.Y)); }
      u.up += (clamp(c - this.sag - this.p(25), this.p(292), this.p(188)) - u.up) * .3;
      u.spin += u.rim / u.r * dt;
      u.spot = u.contact && V.add(u.contact, this.vel, this.tick);
    }
  }

  // After a collision (2 s) the game helps the driver who steers against the spin: it kills the spin and adds up to 33% grip (0x8B17B0)
  recover() {
    const yaw = V.dot(this.ang, this.Y), since = this.time - this.bump, against = this.stick * yaw * (this.speed < 0 ? -1 : 1) < 0;
    this.help = since < 2 && against ? Math.min(1, this.help + .15) : 0;
    const k = this.help * Math.min(1, 2 - since);
    this.hold = this.help ? 1 + .33 * k : 1;
    if (this.help) this.ang = V.add(this.ang, this.Y, -yaw * k * Math.min(1, Math.hypot(...this.vel) * .05));
  }

  // One ray per wheel, down the car's own axis (0x8BF7B0). A step in the road counts only as far as the wheel has moved sideways,
  // so a wheel standing at the edge of a kerb does not jump up and down.
  cast(w) {
    const up = this.Y, base = this.world_(w.ref), top = V.add(base, up, HIGH), old = w.touch ? w.contact : null;
    let hit = null, g = null;
    if (up[1] > .15) for (let i = 0, at = base; i < 2; i++) {
      g = this.world.ground(at[0], at[2], top[1]);
      const odd = g ? g.type === KERB || g.n[1] < .15 : w.ground && !this.world.surfaces(at[0], at[2]).length; // side of a kerb, or a narrow gap without data: the wheel stays on the plane it was on
      if (odd) { const o = w.ground; g = old && o ? { ...o, h: old[1] - (o.n[0] * (at[0] - old[0]) + o.n[2] * (at[2] - old[2])) / o.n[1] } : g && { h: g.h, n: [0, 1, 0], type: 0 }; }
      if (!g) break;
      const t = V.dot(g.n, V.add(top, [at[0], g.h, at[2]], -1)) / Math.max(.15, V.dot(g.n, up));
      hit = V.add(top, up, -t);
      if (Math.hypot(hit[0] - at[0], hit[2] - at[2]) < .02) break;
      at = hit;
    }
    if (hit && V.dot(up, V.add(hit, base, -1)) <= -GONE) hit = null;
    if (!hit) { w.touch = 0; w.c = -GONE; w.brush = [0, 0, 0]; w.load = 0; w.contact = null; return; }
    if (old) {
      const go = Math.hypot(hit[0] - old[0], hit[2] - old[2]), rise = hit[1] - old[1];
      if (go > 0 && go < .2 && Math.abs(rise) > go) hit[1] = old[1] + Math.sign(rise) * go;
      // the rubber stretches by the way the contact moved, less the way the wheel rolled; at most 3 cm (0x8BA170)
      let b = V.add(V.add(w.brush, V.add(hit, old, -1)), w.fwd || this.Z, -w.rim * TICK); b = V.add(b, g.n, -V.dot(b, g.n));
      const l = Math.hypot(...b); w.brush = l > .03 ? b.map((x) => x * .03 / l) : b;
    }
    w.ground = g; w.contact = hit; w.c = V.dot(up, V.add(hit, base, -1)); w.touch = 1;
  }

  beat(input) {
    const p = this.p, m = this.mass, wheels = this.wheels;
    const back = this.stick * (input.steer - this.stick) < 0 ? .18 : .09; // keyboard steering per beat, from the recordings: twice as fast on the way back
    this.stick += clamp(input.steer - this.stick, -back, back);
    this.recover();
    this.steering(Math.atan2(V.dot(this.vel, this.X), Math.max(Math.abs(this.speed), .5)), TICK);

    const L = p(392), bend = Math.abs(this.steer) < .01 * L ? 0 : L / Math.tan(this.steer);
    for (const w of wheels) {
      this.cast(w);
      const a = !w.front ? 0 : bend ? Math.atan(L / (bend - w.at[0])) : this.steer, n = w.touch ? w.ground.n : this.Y; // the inner wheel turns more
      w.axle = V.add(V.add([0, 0, 0], this.X, Math.cos(a)), this.Z, -Math.sin(a));
      w.fwd = V.norm(V.cross(w.axle, n)); w.side = V.cross(n, w.fwd);
      w.vel = this.velAt(V.add(w.contact || this.world_(w.ref), this.pos, -1)); w.roll = V.dot(w.vel, w.fwd); w.load = 0;
    }
    const down = wheels.filter((w) => w.touch), firm = down.filter((w) => w.c > p(4)).length, v = wheels.reduce((s, w) => s + w.roll, 0) / wheels.length;
    this.down = down.length;

    const hand = !!input.hand, { gas, brake } = this.pedals(input);
    this.assist(input, 0, TICK);
    const still = brake >= .9 && gas <= .1 && Math.abs(v) < 1; // standing on the brake: the wheels hold the car in place
    this.brakes(gas, brake, hand, Math.min(input.gas, input.brake), v);
    const on = wheels.filter((w) => w.share > 0 && w.touch), mean = (f) => on.length ? on.reduce((t, w) => t + f(w), 0) / on.length : 0;
    const road = mean((w) => w.roll), slip = (mean((w) => w.slip) > .3 || mean((w) => w.ratio) > .7) && gas > .2;
    if (still && this.gear > 0) { this.gear = 1; this.open = this.auto = true; }
    this.engine(road, gas, slip, still); this.spread(road);

    let F = [0, m * p(firm ? 140 : 141) * TICK, 0], T = [0, 0, 0], along = 0, drag = 0;
    const push = (force, r) => { F = V.add(F, force); T = V.add(T, V.cross(r, force)); };
    this.react = 0;
    for (const w of wheels) {
      w.lock = w.front ? this.front : this.rear;
      w.rim = still ? 0 : (w.touch ? w.roll : w.rim * .99) + w.over; w.rim *= 1 - w.lock; if (still) w.lock = 1;
      if (!w.touch) { w.slip = w.slide = w.ratio = 0; continue; }
      const spring = this.spring(w); w.slide = Math.hypot(w.rim - w.roll, V.dot(w.vel, w.side)); const t = this.tyre(w, still), n = w.ground.n;
      // rolling resistance (0x8BA760): along the wheel, not along the car's motion
      const roll = -.25 * p(13) / wheels.length * w.roll * Math.min(Math.abs(w.roll), 1);
      if (w.share > 0) this.react += t.fx;
      const pull = V.add([0, 0, 0], w.fwd, t.fx), rest = V.add(V.add(V.add([0, 0, 0], w.side, t.fy), w.fwd, roll), this.sprung(n), spring);
      along += V.dot(pull, this.Z); drag += V.dot(rest, this.Z);
      // The forces act above the contact with the road (0x8BD170), so the car leans less
      const r = V.add(w.contact, this.pos, -1), high = w.c > p(4);
      if (!high) { const flat = V.add(r, this.Y, -V.dot(r, this.Y)); push(pull, flat); push(rest, flat); }
      else { push(pull, w.front ? r : V.add(r, this.Y, .25 * w.r)); push(rest, V.add(r, this.Y, p(w.front ? 527 : 528))); }
    }
    this.push = [along, drag]; // tyre forces along the car: lengthwise, then drag and side force of the steered wheels (+0xD64, +0xD68)

    const fast = Math.hypot(...this.vel), top = Math.abs(this.speed) / (p(160) * .447019);
    F = V.add(F, this.vel, -p(509) * fast - (top > 1 ? .02 * m * Math.min(1, top - 1) : 0));
    this.vel = V.add(this.vel, F, 1 / m);
    this.ang = V.add(this.ang, this.invI(T), 1);
    this.ang = this.ang.map((x) => x * (1 - p(14)) * (Math.hypot(...this.ang) > 5 ? .9 : 1)); // damping of rotation (0x8BE990)
    if (firm * 2 <= wheels.length) this.level_(fast);
    for (const w of wheels) this.warm(w);
  }

  // In the air the nose slowly follows the path of the flight (0x8BE410)
  level_(fast) {
    const p = this.p, s = clamp((fast - 5) * .05, 0, 1) * p(532);
    if (!(s > 0)) return;
    const way = V.add(this.vel, [0, 1, 0], p(141) * p(533)), axis = V.cross([0, 1, 0], way);
    if (Math.hypot(...axis) < .001) return;
    const n = V.norm(V.cross(way, axis)), a = V.norm(axis), up = V.add(this.Y, V.cross(this.ang, [0, 1, 0]), p(533));
    const now = V.norm(V.add(up, a, -clamp(V.dot(a, up), -.5, .5))), turn = V.cross(n, now);
    if (Math.hypot(...turn) < .001) return;
    this.ang = V.add(this.ang, V.norm(turn), -s * clamp(1 - (1 - V.dot(n, now)) * p(534), 0, 1));
  }

  // The spring pushes along the road's normal, but never forwards or back along the car
  sprung(n) { return V.norm(V.add(n, this.Z, -V.dot(n, this.Z))); }

  // Spring, damper and anti-roll bar of one wheel (0x8BA900)
  spring(w) {
    const p = this.p, mate = this.wheels.find((q) => q !== w && q.front === w.front && Math.sign(q.at[0]) !== Math.sign(w.at[0]));
    let x = w.c + (Math.max(0, w.c) - Math.max(0, mate ? mate.c : w.c)) * p(498);
    const n = w.ground.n, lean = V.dot(n, this.Y), low = p(4), long = p(3), k = p(1) * (w.front ? 1 : p(505)) * (1 + p(507) * clamp(x / long, 0, 1));
    if (x <= 0 || lean < 0) return 0;
    if (x > long) x = (x - long) * 5 + long; else if (x <= low) x = 0; else if (x < low + .1) x = (x - low) / .1 * (low + .1);
    const rate = -V.dot(w.vel, n) * TICK, f = Math.max(0, k * x + p(2) * (w.front ? 1 : p(506)) * rate * (rate > 0 ? 1 : p(508)));
    w.vel = V.add(w.vel, this.Y, rate / TICK);
    w.load = f * UNIT;
    return f * clamp(lean * 3, 0, 1);
  }

  // The tyre (0x8B8110): c < 1 the force grows with slip, c >= 1 full friction against the direction of the slide.
  // Slip angle and slip ratio build up over the road covered (lag), so the tyre answers late at low speed.
  tyre(w, still) {
    const p = this.p, n = w.ground.n, vl = w.roll, vs = V.dot(w.vel, w.side), speed = Math.hypot(...w.vel);
    if (still) { // holds the car in place (+0x15F)
      const l = Math.min(1, .03 / Math.max(1e-9, speed * .02)) * .02, k = -100 * this.mass * TICK, b = V.add(w.brush, w.vel, l);
      w.slip = w.ratio = 0; w.lag = [0, 0];
      return { fx: k * V.dot(b, w.fwd), fy: k * V.dot(b, w.side) };
    }
    const type = w.ground.type & 127, soft = w.ground.type >= 0 && SOFT[type] || 0;
    const part = (w.front ? 1 - this.bal : this.bal) * (w.at[0] > 0 ? 1 - this.side : this.side) * this.level * this.level;
    const turn = w.rim - vl, slide = Math.hypot(turn, vs), a4 = 4 * p(369), side1 = p(367) * (w.front ? 1 : p(517)), most = p(368) * this.hold;
    const angle = Math.atan2(vs, Math.max(Math.abs(vl), 5)), s = turn / Math.max(Math.abs(vl), 1.5);
    // lag of the slip angle; below 5 m/s it winds up like a spring
    const k = Math.min(1, Math.abs(vl) * 3 * TICK), was = w.lag[0], slow = 1 - Math.abs(vl) / 5;
    let a = (1 - k) * was + angle * k * .1 + (slow > 0 ? vs * slow * .1 * TICK : 0);
    if (a * was < 0 && Math.abs(was) <= Math.abs(a)) a = -.5 * was;
    a = clamp(a, -most * .1 / side1, most * .1 / side1);
    let q = w.lag[1];
    if (Math.abs(s) > 1e-5 || Math.abs(q) > 1e-5) {
      const j = Math.min(1, (Math.abs(s) * 50 + 1) * Math.max(.1, speed * TICK));
      q = clamp((1 - j) * q + s * j * .1, -most * .1 / a4, most * .1 / a4);
    }
    w.lag = [a, q];
    const c = Math.hypot(s * a4, angle * side1) / most, x = Math.min(1, c);
    const lat = a * 10 * side1 * part / Math.hypot(s * p(515), 1), long = q * 10 * a4 * part / Math.hypot(angle * p(514), 1);
    let road = w.ground.type >= 0 ? GRIP[type] ?? 1 : 1;
    if (road > 1 && slide < 10) road = (1 - slide / 10) * (1 - road) + road;
    const full = clamp((road - 1) * p(525) + 1, 0, 2) * part * most;
    const lean = Math.acos(clamp(Math.abs(V.dot(w.side, w.axle)), 0, 1)), tilt = clamp(1 - (Math.max(lean, p(413)) - p(413)) * p(414), .1, 1); // a wheel leaning far from the road loses grip
    let mu = this.mu(slide); const steep = 1 - Math.abs(1 - 2 * n[1]), slowly = speed * speed * .2;
    if (slowly < 3) mu *= 1 + 25 * Math.max(0, (1 / (slowly + 1) - .25) * steep) * clamp((1.2 - road) * 2, 0, 1); // holds better on a steep slope when almost standing
    // direction of the slide; almost standing (below 2.24 m/s): of the stretched rubber
    const d = speed * speed <= 5 ? [-V.dot(w.brush, w.fwd) / .03, -V.dot(w.brush, w.side) / .03] : [turn / Math.max(1, slide), -vs / Math.max(1, slide)];
    const fade = 1 - clamp((p(4) - w.c) / GONE, 0, 1); // hanging lower than the springs reach
    // a sliding tyre heats up and grips up to p530 harder (+0x140, p529-p531)
    const warm = w.heat <= .5 ? 1 : 1 + (2 * w.heat - 1) * (p(530) * p(531) / (Math.abs(turn) + p(531)) + p(529) - 1), all = mu * tilt * fade * warm;
    w.slip = angle; w.ratio = s;
    return { fx: all * ((1 - x) * long + x * full * d[0]) * (soft ? p(526) : 1), fy: all * (x * full * d[1] - (1 - x) * lat) };
  }

  // Heat of a sliding tyre (0x8B7010)
  warm(w) {
    const skid = w.touch ? Math.max(0, .5 * Math.max(0, Math.abs(V.dot(w.vel, w.side)) - .15 * w.rim) + Math.abs(w.roll - w.rim) - 2.5) : 0;
    w.smoke = Math.min(1, skid * .25) * (1 - (1 - w.heat) * .65); // how much it smokes and marks the road (0x8B9C40); visible above 0.1
    const sweep = w.touch ? Math.max(0, Math.abs(V.dot(w.vel, w.side)) - .25534 * w.rim) * .5 + Math.abs(w.roll - w.rim) : 0;
    const cap = w.touch ? clamp(2 * (w.ground.type >= 0 ? GRIP[w.ground.type & 127] ?? 1 : 1) - 1, 0, 1) : 0;
    w.heat = w.touch && sweep > 5 && w.heat < cap ? w.heat + (cap - w.heat) * Math.min(1, (sweep - 5) * 10) * Math.max(.25, cap) * TICK : w.heat * (1 - .01 * ((1 - cap) * 1.5 + 1));
  }

  // collision: impulse at the point of contact, with friction (mine)
  impulse(at, n, bounce, rub) {
    const r = V.add(at, this.pos, -1), v = this.velAt(r), vn = V.dot(v, n);
    if (vn >= 0) return 0;
    const soft = (d) => 1 / this.mass + V.dot(d, V.cross(this.invI(V.cross(r, d)), r));
    const j = -(1 + bounce) * vn / soft(n);
    let t = V.add(v, n, -vn); const vt = Math.hypot(...t);
    let total = n.map((x) => x * j);
    if (vt > .01) { t = t.map((x) => x / vt); total = V.add(total, t, -Math.min(rub * j, vt / soft(t))); }
    this.vel = V.add(this.vel, total, 1 / this.mass);
    this.ang = V.add(this.ang, this.invI(V.cross(r, total)));
    return -vn;
  }

  collide() {
    const { lo, hi, pos } = this, y = pos[1], floor = y + lo[1] + .35, roof = y + hi[1];
    const corners = [[lo[0], lo[2]], [hi[0], lo[2]], [hi[0], hi[2]], [lo[0], hi[2]]].map(([a, b]) => this.world_([a, 0, b]));
    let hard = 0;
    const solve = (at, n, depth) => {
      this.pos = V.add(this.pos, n, Math.min(depth, .3));
      hard = Math.max(hard, this.impulse(at, n, .15, .25));
    };
    const body = hull(corners.map((c) => [c[0], c[2]])), reach = Math.hypot(hi[2] - lo[2], hi[0] - lo[0]) / 2 + .5;
    for (const b of this.world.boxesNear(pos[0], pos[2], reach)) {
      if (b.hi < floor || b.lo > roof) continue;
      const o = overlap(body, b.hull);
      if (o && b.top !== undefined && b.h[b.top] < 2) { // sloping slab: take its height at the point of contact
        const t = slab(b, o.at[0], o.at[1]);
        if (t.h < floor || t.h - t.thick > roof) continue;
      }
      if (o) solve([o.at[0], y, o.at[1]], [o.n[0], 0, o.n[1]], o.depth);
    }
    for (let i = 0; i < 4; i++) for (const s of [0, .33, .67]) {
      const a = corners[i], b = corners[(i + 1) % 4], q = V.add(V.add([0, 0, 0], a, 1 - s), b, s);
      const w = this.world.wall(q[0], y, q[2]);
      if (!w) continue;
      const behind = !w.solid && w.depth + V.dot(w.n, V.add(q, this.pos, -1)) > 0; // the middle of the car is on the other side
      if (behind && w.depth < .3) solve([q[0], y, q[2]], w.n.map((c) => -c), .3 - w.depth);
      else if (!behind && (w.solid || w.depth < 1)) solve([q[0], y, q[2]], w.n, w.depth);
    }
    // underside and roof against the ground; the underside is at axle height, lower it scraped the road when the nose dives under braking
    const belly = Math.max(lo[1] + .15, this.wheels[0].at[1]);
    for (const c of [[0, 0, 0], [0, 0, 1], [1, 0, 0], [1, 0, 1], [0, 1, 0], [0, 1, 1], [1, 1, 0], [1, 1, 1]]) {
      const q = this.world_([c[0] ? hi[0] : lo[0], c[1] ? hi[1] - .1 : belly, c[2] ? hi[2] - .3 : lo[2] + .3]);
      const g = this.world.ground(q[0], q[2], y + 1);
      if (g && g.h > q[1] && g.h - q[1] < 1) { this.pos[1] += Math.min(.02, (g.h - q[1]) * .2); this.impulse(q, g.n, 0, .4); }
    }
    if (hard > .3) this.bump = this.time;
    this.hit = Math.max(hard, this.hit - 20 * STEP);
    if (hard > 2) this.hits++;
  }

  // fell out of the collision data: go back to the last good place
  rescue(dt) {
    const g = this.world.ground(this.pos[0], this.pos[2], this.pos[1] + .5);
    if (g && this.pos[1] - g.h < 60) {
      this.lost = 0;
      if (this.down === 4 && this.Y[1] > .7 && this.time - this.safeAt > .5) { this.older = this.safe; this.safe = { pos: [...this.pos], q: [...this.q] }; this.safeAt = this.time; }
      return;
    }
    this.lost += dt;
    if (this.lost < .25) return;
    const s = this.older || this.safe;
    this.pos = [s.pos[0], s.pos[1] + .1, s.pos[2]]; this.q = [...s.q]; this.vel = [0, 0, 0]; this.ang = [0, 0, 0];
    this.lost = 0; this.rescues = (this.rescues || 0) + 1; this.turn();
  }

  flip() { // put it on its wheels in the same place
    const h = Math.atan2(this.Z[0], this.Z[2]) * 180 / Math.PI, [x, y, z] = this.pos;
    this.place([x, y, z], h);
  }
}
if (typeof module !== "undefined") module.exports = { Vehicle, STEP, V, clamp };
