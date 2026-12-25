// Chase camera that behaves like the one in the game. Own code, written after studying Driver.exe (0x5B0AD0, start 0x5B0400); p(...) are the car's parameters.
// Step of 1/120 s. No DOM, so it also runs in node. Notes and what is missing: m5/README.md.
"use strict";
if (typeof require !== "undefined" && typeof V === "undefined") Object.assign(globalThis, require("./vehicle.js"));
const CAM_STEP = 1 / 120;

// 2D Perlin noise: the game has its own random table, so the formula is the same and the actual shake differs
const NOISE = (() => {
  let s = 11; const rnd = () => (s = s * 48271 % 2147483647) / 2147483647;
  const g = Array.from({ length: 256 }, () => { const a = rnd() * 2 * Math.PI; return [Math.cos(a), Math.sin(a)]; }), t = g.map((_, i) => i);
  for (let i = 255; i; i--) { const j = Math.floor(rnd() * (i + 1)); [t[i], t[j]] = [t[j], t[i]]; }
  return (x, y) => {
    const i = Math.floor(x), j = Math.floor(y), a = x - i, b = y - j, e = (q) => q * q * (3 - 2 * q), mix = (p, q, k) => p + (q - p) * k;
    const at = (m, n) => { const c = g[t[(t[(i + m) & 255] + j + n) & 255]]; return c[0] * (a - m) + c[1] * (b - n); };
    return mix(mix(at(0, 0), at(1, 0), e(a)), mix(at(0, 1), at(1, 1), e(a)), e(b));
  };
})();

class ChaseCamera {
  constructor(car) { this.reset(car); }

  // the point the camera follows: middle of the model moved by p598, p599
  anchor(c, shift) {
    const p = c.p, l = [-c.com[0], p(599) - c.com[1], p(598) + shift - c.com[2]];
    return c.world_(l);
  }
  reset(c) {
    this.p = c.p;
    const at = this.anchor(c, 0);
    Object.assign(this, { shift: 0, trail: [-5, -4, -3, -2, -1].map((k) => V.add(at, c.Z, k)), up: [...c.Y], head: [...c.Z], pull: [...c.Z],
      fast: 1, sure: 1, turn: 0, rate: 0, vel: [...c.vel], jolt: 0, back: V.add(at, c.Z, -c.p(302)) });
    this.rate = Math.hypot(...c.vel) / c.p(311);
    this.shot = null; this.step(c); this.last = this.shot;
  }

  step(c) {
    const p = c.p, v = c.vel, speed = Math.hypot(...v), { X, Z } = c, ease = (a, b, k) => a.map((x, i) => x + (b[i] - x) * k);
    // when pulling away the point runs ahead of the car by up to p601 metres, at speed it comes back
    this.shift += ((1 - this.fast) * p(601) * Math.min(1, V.dot(v, Z) / 20) - this.shift) * .05;
    const at = this.anchor(c, this.shift);

    // pitch comes from the path over the last 5 points, one per metre, not from the body: nose dive does not rock the camera
    const h = this.trail, step = V.add(at, h[4], -1), far = Math.hypot(...step);
    if (far > 30) return this.reset(c); // the car was moved
    let way;
    if (far > 1) { h.push(at); h.shift(); way = V.add(h[4], h[0], -1).map((x) => x / 4); }
    else way = V.add(V.add(V.add(h[4], h[0], -1), V.add(h[1], h[0], -1), -far), step).map((x) => x / 4);
    if (way[0] ** 2 + way[2] ** 2 < .1) way = V.add(way, Z, .25);
    const side = V.cross([0, 1, 0], way);
    if (way[1] > 0) way[1] *= .75;
    let up = ease(V.cross(way, side), this.up, .75);
    if (speed < 3 && c.down > 2) { // almost standing: settle to the slope of the road
      const n = V.norm(c.wheels.reduce((s, w) => w.load ? V.add(s, w.ground.n) : s, [0, 0, 0]));
      if (n[1] > .7) up = ease(up, n, .1 * (1 - speed / 3));
    }
    up = V.norm(up);
    let left = V.cross(up, Z); left[1] = 0; left = V.norm(left);
    const front = V.norm(V.cross(left, up)); this.up = up = V.cross(front, left);

    // heading: the smoothed front of the car; in the air and in a spin it trails behind as if on a string
    const ahead = clamp((V.dot(front, v) / Math.max(speed, 1) + .3) / .2, 0, 1) * clamp((speed - 10) / 10, 0, 1);
    this.head = V.norm(ease(this.head, front, .0328));
    this.fast += (ahead - this.fast) * (ahead > this.fast ? .01 : .25);
    const calm = (c.Y[1] > .2 ? 1 : 0) * clamp(1 - (Math.abs(c.ang[1]) - 1.5) * .5, 0, 1) * Math.min(1, c.down ?? 1); // down: how many wheels are on the ground
    this.sure += (calm - this.sure) * (calm > this.sure ? .01 : .25);
    const sure = this.sure < .05 ? 0 : this.sure, rope = V.add(at, this.back, -1);
    this.pull = V.norm(ease(this.pull, V.norm(V.add(rope, up, -V.dot(rope, up))), .0328));
    const dir = sure >= .99 ? this.head : sure <= .01 ? this.pull : V.norm(ease(this.pull, this.head, sure));
    this.back = V.add(at, dir, -p(302));

    // in a slide it looks 0.3 of the angle towards the direction of travel
    let want = 0;
    if (speed >= 10) {
      const on = V.dot(v, Z) / speed; let a = Math.asin(clamp(V.dot(v, X) / speed, -1, 1)), f = speed;
      if (on < 0) { a = (a < 0 ? -1 : 1) * Math.PI - a; f *= clamp(on + 1, 0, 1); }
      want = clamp((f - 10) * .05, 0, 1) * a * .3;
    }
    const wrap = (a) => Math.atan2(Math.sin(a), Math.cos(a));
    this.turn = wrap(this.turn + wrap(want - this.turn) * .25);
    const yaw = this.turn * sure, seen = V.add(V.add([0, 0, 0], dir, Math.cos(yaw)), V.cross(up, dir), Math.sin(yaw));

    // speed: the field of view grows and the camera moves closer by p600
    this.rate += ((speed < 1 ? 0 : speed / p(311)) - this.rate) * .1;
    // shake: vertical acceleration of the car and roughness of the road
    let lift = (v[1] - this.vel[1]) / CAM_STEP; this.vel = [...v];
    if (sure >= .75) lift += Math.max(0, NOISE(at[0] * .2, at[2] * .2) * 1.5) * speed;
    this.jolt += (lift - this.jolt) * .015;
    const bob = -.01 * this.jolt;

    this.last = this.shot;
    this.shot = { base: V.add(at, c.pos, -1), dir, up, yaw, rate: this.rate, from: [0, p(301) + bob * (bob < 0 ? 1 : 3), p(302) - clamp(this.rate, 0, 1) * p(600) + this.shift * V.dot(seen, Z)], to: [0, p(304), p(305)] };
  }

  // horizontal field of view for a 16:9 picture, in degrees
  fov(x) {
    const p = this.p, k = p(602), a = clamp(x / k, 0, 1), b = clamp((x - k) / (1 - k), 0, 1);
    return Math.min(130, p(308) + (b * b * (1 - p(603)) + (1 - (1 - a) ** 2) * p(603)) * (p(309) - p(308)));
  }

  // Position of the camera and of the point it looks at, relative to the centre of mass. yaw, pitch: looking around with the mouse.
  // part (0-1): the moment between the last two steps. Without it the picture jumps at 144 Hz.
  view(part = 1, yaw = 0, pitch = 0) {
    const s = this.last, e = this.shot, mix = (p, q) => p + (q - p) * part, lerp = (k) => s[k].map((q, i) => mix(q, e[k][i]));
    const base = lerp("base"), from = lerp("from"), to = e.to, n = V.norm(lerp("up"));
    const back = V.norm(lerp("dir")).map((x) => -x), x = V.norm(V.cross([0, 1, 0], back)), y = V.cross(back, x);
    const a = s.yaw + Math.atan2(Math.sin(e.yaw - s.yaw), Math.cos(e.yaw - s.yaw)) * part + yaw;
    const place = (l) => {
      const up = l[1] * Math.cos(pitch) + l[2] * Math.sin(pitch), z = l[2] * Math.cos(pitch) - l[1] * Math.sin(pitch);
      const q = V.add(V.add(V.add([0, 0, 0], x, l[0]), y, up), back, z); // from here on: rotation around the camera's own "up" axis
      const r = V.add(V.add(V.add([0, 0, 0], q, Math.cos(a)), V.cross(n, q), Math.sin(a)), n, V.dot(n, q) * (1 - Math.cos(a)));
      return V.add(base, r);
    };
    return { eye: place(from), at: place(to), base, fov: this.fov(mix(s.rate, e.rate)) };
  }
}
if (typeof module !== "undefined") module.exports = { ChaseCamera, CAM_STEP };
