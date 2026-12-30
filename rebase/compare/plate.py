"""A flat, empty, endless plate high above the city of the running original, so that no wall, kerb or slope spoils a measurement. A script of both.py asks for it with `plate 1000`.

Every beat the game asks for the ground under the four wheels of a car in one go (0xBCC990, for the player from 0x8AF0D0). For rays that begin above the plate the answer is replaced: the distance to
the plate, normal straight up, dry asphalt (5, read on the long bridge). Below nothing changes, and at the end the game has its own code back. Only the WHEELS meet the plate: a car on its roof or its
underside falls through it, and so does everything that is not driven by wheels. Found and first written by GPT (Codex), 2026-12-30; tried in the running game by Claude.
"""
import game
from bridge import Problem

ASPHALT = 5
SCRIPT = """
const flat = new ArrayBuffer(44), f = new Float32Array(flat), w = new Uint32Array(flat), back = ptr(0x8af0d5); f[6] = 1; let hits = 0, strange = 0;
for (const [a, first] of [[0xbcc990, '81ec080400005355568b'], [0x8af0d0, 'e8bbd8310083c4088974']]) {
  const is = Array.from(new Uint8Array(ptr(a).readByteArray(10)), b => b.toString(16).padStart(2, '0')).join(''); if (is !== first) throw new Error('0x' + a.toString(16) + ' does not begin as in Driver.exe, something else has changed it');
}
const hook = Interceptor.attach(ptr(0xbcc990), {
  onEnter(args) { this.asked = this.returnAddress.equals(back) ? args[0] : null; this.out = args[1]; },
  onLeave() {
    if (!this.asked) return;
    const n = this.asked.add(8).readU32(); if (n < 1 || n > 8 || this.out.add(4).readU32() !== n) { strange++; return; }
    let ray = this.asked.add(4).readPointer(), out = this.out.readPointer();  // a ray: from, direction, length at +0x20; an answer: distance, second distance, two bodies, a word, normal, kind of ground, status
    for (let i = 0; i < n; i++, ray = ray.add(48), out = out.add(44)) {
      const y = ray.add(4).readFloat(); if (!(y >= HEIGHT - 2)) continue;
      const down = ray.add(20).readFloat(), long = ray.add(32).readFloat(), d = down < 0 ? (HEIGHT - y) / down : long, hit = d > 0 && d < long;
      f[0] = hit ? d : long; f[1] = long; w[9] = hit ? KIND : 0; out.writeByteArray(flat); if (hit) hits++;
    }
  }});
Interceptor.flush();
rpc.exports = { told() { return [hits, strange]; }, end() { hook.detach(); Interceptor.flush(); } };
"""


class Plate:
    """with Plate(1000) as p: ... ; the car has to be back in the city before the end, there is nothing under it afterwards"""
    def __init__(self, height=1000., kind=ASPHALT):
        if not 250 <= height <= 5000: raise Problem("A plate lies between 250 and 5000 m: the city reaches up to about 200.")
        self.height, self.kind = float(height), int(kind)

    def __enter__(self):
        import frida
        if not (all := game.processes()): raise Problem("The original is not running.")
        wrong = []; self.session = frida.attach(all[0][1])
        try:
            self.script = self.session.create_script(f"const HEIGHT = {self.height}, KIND = {self.kind};\n{SCRIPT}"); self.script.on("message", lambda m, _: m["type"] == "error" and wrong.append(m.get("description", "?"))); self.script.load()
            if wrong: raise Problem(f"The plate: {wrong[0]}")
        except Exception: self.session.detach(); raise
        return self

    def told(self): return self.script.exports_sync.told()

    def __exit__(self, *_):
        try: self.script.exports_sync.end()
        finally: self.session.detach()
