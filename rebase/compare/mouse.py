"""What the mouse does with the camera behind the car in the running original. Frida puts counts of the mouse where the game reads them (0x8570E0) and writes down the camera after every step of 1/120 s
(0x5B0A90); the real mouse and the game's files are not touched, and the game gets its own code back at the end.

  python mouse.py              slow and quick moves to the side, up and down; the table is what the game did, every step is in out/mouse.json. The same moves in ours: the test camera::tests::mouse. The player has to sit in a car (pair.py or MCP teleport first)
"""
import json, math, sys, time
from pathlib import Path
HERE = Path(__file__).resolve().parent
for p in (HERE, HERE.parent / "common"):
    if str(p) not in sys.path: sys.path.insert(0, str(p))
import game
from bridge import Problem

SCRIPT = """
let give = [0, 0], left = 0, rows = [], asks = 0;
for (const [a, first] of [[0x8570e0, '8b442404'], [0x5b3750, '8b442404']]) { const is = Array.from(new Uint8Array(ptr(a).readByteArray(4)), b => b.toString(16).padStart(2, '0')).join(''); if (is !== first) throw new Error('0x' + a.toString(16) + ' does not begin as in Driver.exe'); }
const start = Date.now();
Interceptor.attach(ptr(0x8570e0), { onEnter(args) { const m = this.context.ecx; asks++; m.add(8).writeS32(give[0]); m.add(12).writeS32(give[1]); } });
Interceptor.attach(ptr(0x5b0a90), { onEnter() { this.me = this.context.ecx; }, onLeave() { const c = this.me, f = o => c.add(o).readFloat(); rows.push([Date.now() - start, give[0], give[1], f(0x5f4), f(0x5f8), f(0x690), f(0x614), f(0x138), f(0x13c), f(0x140), f(0x128), f(0x12c), f(0x130)]); } });
rpc.exports = { give(x, y) { give = [x, y]; }, take() { const r = rows; rows = []; return [r, asks]; }, end() { Interceptor.detachAll(); Interceptor.flush(); } };
"""
CASES = (("nothing", 0, 0, .5), ("down 20 a picture", 0, 20, .5), ("up 20 a picture", 0, -20, .5), ("right 5", 5, 0, .8), ("right 40", 40, 0, .3), ("right 150", 150, 0, .3))


def measure(cases=CASES):
    import frida
    if not (all_ := game.processes()): raise Problem("The original is not running.")
    s = frida.attach(all_[0][1]); wrong = []; out = {}
    try:
        k = s.create_script(SCRIPT); k.on("message", lambda m, _: m["type"] == "error" and wrong.append(m.get("description", "?"))); k.load()
        if wrong: raise Problem(wrong[0])
        try:
            for name, x, y, t in cases:
                k.exports_sync.give(0, 0); time.sleep(3); k.exports_sync.take(); time.sleep(.2); k.exports_sync.give(x, y); time.sleep(t); k.exports_sync.give(0, 0); time.sleep(2.6); rows, asks = k.exports_sync.take(); out[name] = rows
                if not rows or not asks: raise Problem(f"the camera ran {len(rows)} steps and the mouse was asked {asks} times: nothing measured")
        finally: k.exports_sync.end()
    finally: s.detach()
    return out


def main():
    r = measure(); (HERE / "out").mkdir(exist_ok=True); (HERE / "out/mouse.json").write_text(json.dumps(r)); turn = lambda a: (a + math.pi) % (2 * math.pi) - math.pi
    print(f"{'move':20} steps  most yaw  biggest step of yaw  height of the camera  how steep it looks (degrees)")
    for name, q in r.items():
        yaw = [a[3] for a in q]; d = [abs(turn(b - a)) for a, b in zip(yaw, yaw[1:])]; tilt = [math.degrees(math.asin(max(-1, min(1, a[11])))) for a in q]; y = [a[8] for a in q]
        print(f"{name:20} {len(q):5} {math.degrees(max(map(abs, yaw))):8.1f} {math.degrees(max(d)):16.1f}   {min(y):9.3f} to {max(y):.3f}   {min(tilt):8.2f} to {max(tilt):.2f}")


if __name__ == "__main__":
    try: main()
    except Problem as e: raise SystemExit(str(e))
