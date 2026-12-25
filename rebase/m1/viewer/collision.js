// City collision read straight from the game's data (saved by m4/export_collision.py).
// GRTD: 24×24 grid per 512 m cell -> fields halved (x and z in turn) -> tree of lines
// -> plane. GEPM: solid boxes. No DOM, so it also runs in node.
"use strict";
// Cells lie on a 512 m grid shifted by 256 m.
const CELL = 512, GRID = 24, VOID = 16000, WALL = 64, STEEP = .5, BOX_CELL = 16;

function slope(a) { const s = a / 65535; return (a & 1 ? -1 : 1) * s * s; } // component of the normal, sign in bit 0

const cellKey = (x, z) => Math.floor((x + 256) / CELL) + "," + Math.floor((z + 256) / CELL);

class World {
  constructor(info, buffer) {
    this.cells = new Map();
    this.boxes = []; this.grid = new Map();
    const edge = (i, f) => f(...info.cells.map((c) => c.min[i]));
    this.border = [edge(0, Math.min), edge(0, Math.max) + CELL, edge(1, Math.min), edge(1, Math.max) + CELL];
    for (const c of info.cells) {
      const [at, size] = c.terrain, b = new DataView(buffer, at, size), nodes = b.getUint32(8, true);
      this.cells.set(cellKey(c.min[0], c.min[1]), { b, x: c.min[0], z: c.min[1], leaves: 0x2c + nodes * 2 });
      const f = new Float32Array(buffer, c.boxes[0], c.boxes[1] * 16);
      for (let i = 0; i < f.length; i += 16) this.addBox(f.subarray(i, i + 16));
    }
  }

  addBox(f) {
    // the box projected on the ground as a rectangle or hull, plus its height range
    const c = [f[1], f[2], f[3]], ax = [0, 1, 2].map((k) => [f[4 + k * 3], f[5 + k * 3], f[6 + k * 3]]), h = [f[13], f[14], f[15]];
    const pts = [];
    let lo = 1e9, hi = -1e9;
    for (let s = 0; s < 8; s++) {
      const p = c.map((v, i) => v + ax.reduce((t, a, k) => t + a[i] * h[k] * (s >> k & 1 ? 1 : -1), 0));
      pts.push([p[0], p[2]]); lo = Math.min(lo, p[1]); hi = Math.max(hi, p[1]);
    }
    const top = [0, 1, 2].find((k) => Math.abs(ax[k][1]) > .7); // the axis closest to vertical
    const box = { hull: hull(pts), lo, hi, c, ax, h, kind: f[0], top };
    const xs = pts.map((p) => p[0]), zs = pts.map((p) => p[1]);
    this.boxes.push(box);
    for (let x = Math.floor(Math.min(...xs) / BOX_CELL); x <= Math.floor(Math.max(...xs) / BOX_CELL); x++)
      for (let z = Math.floor(Math.min(...zs) / BOX_CELL); z <= Math.floor(Math.max(...zs) / BOX_CELL); z++) {
        const k = x + "," + z;
        this.grid.has(k) ? this.grid.get(k).push(box) : this.grid.set(k, [box]);
      }
  }

  boxesNear(x, z, r) {
    const out = new Set();
    for (let i = Math.floor((x - r) / BOX_CELL); i <= Math.floor((x + r) / BOX_CELL); i++)
      for (let j = Math.floor((z - r) / BOX_CELL); j <= Math.floor((z + r) / BOX_CELL); j++)
        for (const b of this.grid.get(i + "," + j) || []) out.add(b);
    return out;
  }

  // All surfaces above and below a point: { h, n, type }. Empty: off the map, or a hole.
  surfaces(x, z) {
    const c = this.cells.get(cellKey(x, z));
    if (!c) return [];
    const X = x - c.x, Z = z - c.z, b = c.b;
    let u = X / CELL * GRID, v = Z / CELL * GRID, i = Math.floor(v) * GRID + Math.floor(u), t, half;
    u %= 1; v %= 1;
    for (let deep = 0; (t = b.getUint16(0x2c + i * 2, true)) & 0x8000; deep++) {
      if (deep & 1) { v *= 2; half = v >= 1 ? 1 : 0; v -= half; } else { u *= 2; half = u >= 1 ? 1 : 0; u -= half; }
      i += (t & 0x7fff) + half;
    }
    if (t === 0x7fff) return [];
    const leaf = c.leaves + t * 64, out = [];
    for (let layer = 0; layer < b.getUint8(leaf + 17); layer++) {
      let at = b.getUint8(leaf + 20 + layer), step;
      do {
        const o = leaf + at * 8;
        const side = b.getInt16(o + 2, true) * u + b.getInt16(o + 4, true) * v + b.getInt16(o + 6, true);
        step = b.getInt8(o + (side >= 0 ? 0 : 1));
        at += Math.abs(step);
      } while (step > 0);
      const o = leaf + at * 8, d = b.getInt16(o + 4, true);
      if (d === VOID) continue;
      const gx = slope(b.getUint16(o, true)), gz = slope(b.getUint16(o + 2, true)), ny = Math.sqrt(Math.max(1e-6, 1 - gx * gx - gz * gz));
      out.push({ h: (-d / 32 + gx * X + gz * Z) / ny, n: [-gx, ny, -gz], type: b.getUint16(o + 6, true) });
    }
    return out;
  }

  // The highest drivable surface not above `top`
  ground(x, z, top) {
    let best = null;
    for (const s of this.surfaces(x, z)) if ((s.type !== WALL || s.n[1] > STEEP) && s.h <= top && (!best || s.h > best.h)) best = s;
    for (const b of this.boxesNear(x, z, 0)) { // top of a box: landings, ramps
      if (b.lo > top || best && b.hi < best.h) continue;
      if (b.top === undefined) continue;
      const { h, n } = slab(b, x, z);
      if (h <= top && (!best || h > best.h) && inside(b.hull, x, z)) best = { h, n, type: -1 };
    }
    return best;
  }

  // The wall a point is inside of: { depth, n, solid }. GRTD walls are almost vertical (n.y = 0.1),
  // so their upper part overlaps what is behind them. solid: no ground behind the wall (or the edge of the map).
  wall(x, y, z) {
    const [x0, x1, z0, z1] = this.border, gap = 3;
    for (const [d, n] of [[x0 + gap - x, [1, 0, 0]], [x - x1 + gap, [-1, 0, 0]], [z0 + gap - z, [0, 0, 1]], [z - z1 + gap, [0, 0, -1]]])
      if (d > 0) return { depth: d, n, solid: true };
    let best = null;
    const all = this.surfaces(x, z), solid = !all.some((s) => s.n[1] > STEEP && Math.abs(s.h - y) < 3);
    for (const s of all) {
      if (s.type !== WALL || s.n[1] > STEEP || s.h <= y) continue;
      const l = Math.hypot(s.n[0], s.n[2]), depth = (s.h - y) * s.n[1] / l;
      if (!best || depth < best.depth) best = { depth, n: [s.n[0] / l, 0, s.n[2] / l], solid };
    }
    return best;
  }
}

// Height of the top of a box above a point, and its vertical thickness
function slab(b, x, z) {
  const k = b.top, s = Math.sign(b.ax[k][1]), n = b.ax[k].map((q) => q * s), p = b.c.map((q, i) => q + n[i] * b.h[k]);
  return { h: p[1] - (n[0] * (x - p[0]) + n[2] * (z - p[2])) / n[1], n, thick: 2 * b.h[k] / n[1] };
}
function hull(pts) {
  const p = [...pts].sort((a, b) => a[0] - b[0] || a[1] - b[1]), turn = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const half = (list) => { const h = []; for (const q of list) { while (h.length > 1 && turn(h.at(-2), h.at(-1), q) <= 1e-6) h.pop(); h.push(q); } h.pop(); return h; };
  return [...half(p), ...half(p.reverse())];
}
const inside = (h, x, z) => h.every((p, i) => { const q = h[(i + 1) % h.length]; return (q[0] - p[0]) * (z - p[1]) - (q[1] - p[1]) * (x - p[0]) >= 0; });

// Shallowest way out of polygon a from b: { depth, n (from b to a), at }, or null
function overlap(a, b) {
  let best = null;
  const span = (h, n) => h.reduce(([l, g], p) => { const d = p[0] * n[0] + p[1] * n[1]; return [Math.min(l, d), Math.max(g, d)]; }, [1e9, -1e9]);
  for (const h of [a, b]) for (let i = 0; i < h.length; i++) {
    const p = h[i], q = h[(i + 1) % h.length], l = Math.hypot(q[0] - p[0], q[1] - p[1]);
    if (l < 1e-4) continue;
    const n = [(q[1] - p[1]) / l, (p[0] - q[0]) / l], [a0, a1] = span(a, n), [b0, b1] = span(b, n);
    const out = [b1 - a0, a1 - b0]; // way out towards +n or -n
    if (out[0] <= 0 || out[1] <= 0) return null;
    const k = out[0] <= out[1] ? 0 : 1;
    if (!best || out[k] < best.depth) best = { depth: out[k], n: k ? [-n[0], -n[1]] : n };
  }
  // point of contact: the corner deepest inside the other shape
  const deep = (h, s) => h.reduce((m, p) => { const d = s * (p[0] * best.n[0] + p[1] * best.n[1]); return d > m.d ? { d, p } : m; }, { d: -1e9 }).p;
  const pa = deep(a, -1), pb = deep(b, 1);
  best.at = inside(b, pa[0], pa[1]) ? pa : inside(a, pb[0], pb[1]) ? pb : pa.map((v, i) => (v + pb[i]) / 2);
  return best;
}
if (typeof module !== "undefined") module.exports = { World, slab, cellKey, overlap, hull, inside };
