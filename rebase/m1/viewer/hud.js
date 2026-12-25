// The game's HUD. Digits, lettering (Agency FB), make and model plates and the player's arrow come from the game files (m1/export_hud.py).
// Places, sizes and colours are measured on screenshots of the game at 1280x720 and scaled to the window.
// The streets on the minimap come from the collision data (surface 5 = asphalt), the garages from the game's scripts. North is -z.
// The yellow bar is the state of the car (full: there is no damage here yet), the grey one the abilities (always ready).
"use strict";
const ROAD = 5, METRES = 1, SCALE = 1.75; // street sheet: metres per pixel; minimap: metres per pixel of the 1280x720 screen
const MAP = { x: 135, y: 69.6, r: 88.4, top: 37.5, me: 107 }; // on its own 270 wide canvas: centre and radius, flat top, height of the player's arrow

class Hud {
  constructor(world) {
    const load = (n) => { const i = new Image(); i.onload = () => { this.drawn = ""; }; i.src = asset(`hud/${n}.png`); return i; };
    this.load = load; this.digits = load("digits"); this.arrows = load("arrows"); this.text = load("text");
    this.badge = this.plate = null; this.units = "kmh"; this.about = {}; this.drawn = ""; this.far = false;
    this.map = document.getElementById("map").getContext("2d"); this.strip = document.getElementById("strip").getContext("2d");
    this.streets(world);
  }
  streets(world) {
    const [x0, x1, z0, z1] = world.border, w = Math.floor((x1 - x0) / METRES), h = Math.floor((z1 - z0) / METRES), sheet = () => Object.assign(document.createElement("canvas"), { width: w, height: h });
    const white = sheet(), black = sheet(), g = white.getContext("2d"), img = g.createImageData(w, h);
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i++)
      if (world.surfaces(x0 + (i + .5) * METRES, z0 + (j + .5) * METRES).some((s) => s.type === ROAD)) img.data.set([255, 255, 255, 255], (j * w + i) * 4);
    g.putImageData(img, 0, 0);
    const b = black.getContext("2d"), o = 1.6 / METRES; // a thin black line around the streets
    for (let k = 0; k < 8; k++) b.drawImage(white, o * Math.cos(k * .785), o * Math.sin(k * .785));
    b.globalCompositeOperation = "source-in"; b.fillStyle = "#0b0b0c"; b.fillRect(0, 0, w, h);
    b.globalCompositeOperation = "source-over"; b.drawImage(white, 0, 0);
    this.sheet = black; this.origin = [x0, z0];
  }
  car(id) {
    const c = window.HUD.cars[id] || {};
    this.about = c; this.badge = c.badge && this.load("badge-" + id); this.plate = c.plate && this.load("plate-" + id); this.drawn = "";
  }
  // pos: car position, dir: where the camera looks, front: where the car points
  draw(pos, dir, front, kmh) {
    const s = Math.min(innerWidth / 1280, innerHeight / 720), dpr = Math.min(2, devicePixelRatio || 1), k = s * dpr, W = innerWidth / s;
    for (const [c, w, h] of [[this.map.canvas, 270, 180], [this.strip.canvas, W, 200]]) {
      const a = Math.round(w * k), b = Math.round(h * k);
      if (c.width !== a || c.height !== b) { c.width = a; c.height = b; c.style.width = a / dpr + "px"; c.style.height = b / dpr + "px"; this.drawn = ""; }
    }
    this.minimap(this.map, k, pos, dir, front);
    const text = String(Math.round(this.units === "mph" ? kmh / 1.609344 : kmh)), now = [text, this.units].join();
    if (now === this.drawn) return;
    this.drawn = now; this.panel(this.strip, k, W, text);
  }
  minimap(m, k, pos, dir, front) {
    const { x, y, r, top, me } = MAP, l = Math.hypot(dir[0], dir[2]) || 1, f = [dir[0] / l, dir[2] / l], zoom = SCALE * (this.far ? 3 : 1);
    m.setTransform(k, 0, 0, k, 0, 0); m.clearRect(0, 0, 270, 180);
    const disc = (R, fill) => { m.beginPath(); m.arc(x, y, R, 0, 7); m.fillStyle = fill; m.fill(); };
    disc(96, "#0000002e");
    m.save(); m.beginPath(); m.rect(0, top, 270, 200); m.clip(); // grey rim, only beside and below the map
    const rim = m.createRadialGradient(x, y, r, x, y, 96); rim.addColorStop(0, "#969696"); rim.addColorStop(.6, "#a0a0a0b0"); rim.addColorStop(1, "#a0a0a000"); disc(96, rim); m.restore();
    m.save(); m.beginPath(); m.arc(x, y, r, 0, 7); m.clip(); m.beginPath(); m.rect(0, top, 270, 200); m.clip();
    m.clearRect(0, 0, 270, 200); m.fillStyle = "#3a3a3ccc"; m.fillRect(0, 0, 270, 200);
    m.save(); m.translate(x, me); m.transform(-f[1] / zoom * METRES, -f[0] / zoom * METRES, f[0] / zoom * METRES, -f[1] / zoom * METRES, 0, 0);
    m.drawImage(this.sheet, -(pos[0] - this.origin[0]) / METRES, -(pos[2] - this.origin[1]) / METRES); m.restore();
    const edge = m.createRadialGradient(x, y, r - 9, x, y, r); edge.addColorStop(0, "#0000"); edge.addColorStop(1, "#000000f0"); m.fillStyle = edge; m.fillRect(0, 0, 270, 200);
    const roof = m.createLinearGradient(0, top, 0, top + 9); roof.addColorStop(0, "#000000f0"); roof.addColorStop(1, "#0000"); m.fillStyle = roof; m.fillRect(0, top, 270, 9);
    m.restore();
    // where a place d metres to the right and u metres ahead lands; outside the map it sticks to the rim
    const spot = (wx, wz, always) => {
      let a = (-wx * f[1] + wz * f[0]) / zoom, b = -(wx * f[0] + wz * f[1]) / zoom; const c = me - y, q = a * a + b * b;
      const t = (-b * c + Math.sqrt(Math.max(0, b * b * c * c - q * (c * c - r * r)))) / q, up = b < 0 ? (top - me) / b : 1e9, end = Math.min(t, up);
      if (end < 1 || always) { a *= end; b *= end; }
      return [x + a, me + b];
    };
    let home = null, near = 1e9;
    for (const [gx, gz] of window.HUD.garages || []) { const d = Math.hypot(gx - pos[0], gz - pos[2]); if (d < near) { near = d; home = [gx - pos[0], gz - pos[2]]; } }
    if (home) this.house(m, ...spot(...home));
    const [nx, ny] = spot(0, -1e5, true); this.north(m, nx, ny, Math.atan2(ny - me, nx - x));
    if (this.arrows.complete && this.arrows.width) {
      m.save(); m.translate(x, me); m.rotate(Math.atan2(-front[0] * f[1] + front[2] * f[0], front[0] * f[0] + front[2] * f[1])); m.drawImage(this.arrows, 29, 103, 24, 24, -9.5, -9.5, 19, 19); m.restore();
    }
    this.key(m, 2.5, 36.5, "TAB");
  }
  north(m, x, y, a) {
    m.save(); m.translate(x, y); m.lineJoin = "round";
    const drop = (R, tip, fill) => { m.beginPath(); m.arc(0, 0, R, a + .7, a - .7 + Math.PI * 2); m.lineTo(tip * Math.cos(a), tip * Math.sin(a)); m.closePath(); m.fillStyle = fill; m.fill(); };
    drop(10.2, 14, "#0b0b0c"); drop(9, 12, "#fff"); m.beginPath(); m.arc(0, 0, 7.3, 0, 7); m.fillStyle = "#0b0b0c"; m.fill();
    m.fillStyle = "#fff"; m.font = "900 11px Arial, sans-serif"; m.textAlign = "center"; m.fillText("N", 0, 4); m.restore();
  }
  house(m, x, y) { // garage
    m.save(); m.translate(x, y); m.fillStyle = "#05a0dc";
    m.beginPath(); m.moveTo(0, -13); m.lineTo(13, -2.5); m.lineTo(9.8, -2.5); m.lineTo(9.8, 12); m.lineTo(-9.8, 12); m.lineTo(-9.8, -2.5); m.lineTo(-13, -2.5); m.lineTo(-8, -7); m.lineTo(-8, -12); m.lineTo(-4, -12); m.lineTo(-4, -10); m.closePath(); m.fill();
    m.fillStyle = "#101214"; m.beginPath(); m.moveTo(0, -8.5); m.lineTo(7.3, -3); m.lineTo(7.3, 9.5); m.lineTo(-7.3, 9.5); m.lineTo(-7.3, -3); m.closePath(); m.fill();
    m.strokeStyle = "#f1ece0"; m.lineCap = "round"; m.lineWidth = 2.6; m.beginPath(); m.moveTo(-4, 6.5); m.lineTo(2.4, -.8); m.stroke();
    m.lineWidth = 2.1; m.beginPath(); m.arc(3.7, -2.5, 2.3, .2, 4.6); m.stroke(); m.restore();
  }
  key(d, x, y, sign) { // a key of the keyboard, 33x33
    const box = (o, r, fill) => { d.beginPath(); d.roundRect(x + o, y + o, 33 - 2 * o, 33 - 2 * o, r); d.fillStyle = fill; d.fill(); };
    const g = d.createLinearGradient(0, y, 0, y + 33); g.addColorStop(0, "#f2f2f2"); g.addColorStop(1, "#8b8b8b");
    box(0, 5, "#7c7c7c"); box(1, 4, g); const h = d.createLinearGradient(0, y, 0, y + 33); h.addColorStop(0, "#d9d9d9"); h.addColorStop(1, "#c6c6c6"); box(3.5, 3, h);
    d.fillStyle = "#5d5d5d"; d.font = `700 ${sign.length > 1 ? 10.5 : 19}px Arial, sans-serif`; d.textAlign = "center"; d.textBaseline = "middle"; d.fillText(sign, x + 16.5, y + 17.5); d.textBaseline = "alphabetic";
  }
  // text in the game's lettering; tall: height of a capital letter, lean: slant, tight: narrower
  write(d, text, x, base, tall, lean = 0, tight = 1) {
    if (!this.text.complete || !this.text.width) return;
    const g = window.HUD.text, k = tall / g.M[3];
    d.save(); d.translate(x, base); d.transform(tight, 0, -lean, 1, 0, 0); let at = 0;
    for (const c of text) { const q = g[c]; if (!q) { at += 9 * k; continue; } d.drawImage(this.text, q[0], q[1], q[2], q[3], at + q[4] * k, (q[5] - g.M[5] - g.M[3]) * k, q[2] * k, q[3] * k); at += q[6] * k; }
    d.restore();
  }
  // Slanted bar with a grey frame. Corners: top left x, top right x, both 4.5 further left at the bottom
  bar(d, a, b, top, colours, low, bend, part, stripes) {
    const tall = 26.3, shape = (i, x1 = b) => { d.beginPath(); d.moveTo(a + i * 1.2, top + i); d.lineTo(x1 - i * 1.2, top + i); d.lineTo(x1 - 4.6 - i, top + tall - i); d.lineTo(a - 4.6 + i, top + tall - i); d.closePath(); };
    const frame = d.createLinearGradient(0, top, 0, top + tall); frame.addColorStop(0, "#b9b5af"); frame.addColorStop(1, "#6b6966"); shape(0); d.fillStyle = frame; d.fill();
    shape(2); d.fillStyle = "#323232"; d.fill();
    d.save(); shape(2, a + (b - a) * part); d.clip();
    const across = d.createLinearGradient(a, 0, b, 0); colours.forEach(([t, c]) => across.addColorStop(t, c)); d.fillStyle = across; d.fillRect(a - 9, top, b - a + 9, tall);
    if (stripes) for (let x = a + 2; x < a + 105; x += 4.5) { d.fillStyle = `rgba(0,0,0,${.21 * (1 - (x - a) / 105)})`; d.beginPath(); d.moveTo(x + 2.3, top); d.lineTo(x + 4.5, top); d.lineTo(x, top + tall); d.lineTo(x - 2.2, top + tall); d.fill(); }
    d.beginPath(); d.moveTo(a - 9, top + bend[0]); d.quadraticCurveTo(a + (b - a) * bend[2], top + bend[1], b, top + bend[1]); d.lineTo(b, top + tall); d.lineTo(a - 9, top + tall); d.closePath(); d.fillStyle = low; d.fill(); // darker lower part
    const shade = d.createLinearGradient(0, top, 0, top + tall); [[.07, .4], [.25, 0], [.6, 0], [.93, .42]].forEach(([t, v]) => shade.addColorStop(t, `rgba(0,0,0,${v})`)); d.fillStyle = shade; d.fillRect(a - 9, top, b - a + 9, tall);
    const side = d.createLinearGradient(a - 4, 0, a + 14, 0); side.addColorStop(0, "#0009"); side.addColorStop(1, "#0000"); d.fillStyle = side; d.fillRect(a - 9, top, 26, tall);
    d.restore();
  }
  panel(d, k, W, text) { // bottom of the screen, 200 high: y here = y on the screen - 520
    d.setTransform(k, 0, 0, k, 0, -520 * k); d.clearRect(0, 520, W, 200); d.imageSmoothingQuality = "high";
    const fade = (x0, x1, y0, y1, a0, a1) => { const g = d.createLinearGradient(x0, 0, x1, 0); g.addColorStop(0, `rgba(0,0,0,${a0})`); g.addColorStop(1, `rgba(0,0,0,${a1})`); d.fillStyle = g; d.fillRect(a0 > a1 ? 0 : x0, y0, a0 > a1 ? x1 : W - x0, y1 - y0); };
    fade(0, 400, 573, 617.5, .28, 0); fade(400, 600, 620, 665, .4, 0); fade(W - 420, W - 300, 577.5, 665, 0, .4);
    const line = d.createLinearGradient(0, 0, 400, 0); line.addColorStop(0, "#ffffff1c"); line.addColorStop(1, "#fff0"); d.fillStyle = line; d.fillRect(0, 617.5, 400, 1.5);
    this.key(d, 127, 579, "~"); this.write(d, "HINT", 166, 607, 22);
    this.bar(d, 132.5, 535, 629.2, [[0, "#808080"], [.1, "#9b9b9b"], [.3, "#b2b2b2"], [.5, "#bfbfbf"], [1, "#d6d6d6"]], "#00000048", [10.5, 19.4, .3], 1, true);
    const R = W - 1280; // the right side keeps its distance from the right edge
    this.bar(d, R + 983.8, R + 1152, 629.2, [[0, "#f98b10"], [.12, "#fa9a10"], [.5, "#faae11"], [1, "#f7c50f"]], "#00000045", [10.8, 19.5, .6], 1);
    const plate = (img, box, bottom) => { if (box && img.complete && img.width) d.drawImage(img, R + 1019 + (box[2] - 50) * .85, bottom - box[1] * .85, box[0] * .85, box[1] * .85); };
    plate(this.badge, this.about.badge, 582); plate(this.plate, this.about.plate, this.about.plate && 607.5 + this.about.plate[1] * .425);
    d.globalAlpha = .72;
    if (this.digits.complete && this.digits.width) [...text].forEach((c, i) => { const [x, y, w, h] = window.HUD.digits[c]; d.drawImage(this.digits, x, y, w, h, R + 1147.5 - (text.length - i) * 27.5, 586, 27.4, 38); });
    this.write(d, this.units === "mph" ? "MPH" : "KM/H", R + 1146.5, 624, 19, .2, .87); d.globalAlpha = 1;
  }
}
