import sys, time, struct, numpy as np
import bridge, pair
from pair import Pair, wait
p = Pair()
print(p.lua("return tostring(localPlayer.inZap)"), bridge.ask(bridge.STATE))
if p.lua("return tostring(localPlayer.inZap)") == "true" : print(p.change_car())
print(p.place(-432.7, None, 2009.1, 120.)); p.lua("return DSF.quiet(true)"); p.lua("DSF.time(1)"); time.sleep(1)
def fly(parts, name):
    """parts: seconds, side, ahead, turn, level or None"""
    rows = []; at = []
    for s, a, b, c, l in parts:
        if l is not None: at.append((len(rows), l))
        rows += [(a, b, c)] * round(s * 120)
    bridge.ask(bridge.FLY, b"".join(struct.pack("<3f", *r) for r in rows)); t0 = time.time()
    while time.time() - t0 < len(rows) / 120 * 2 + 5:
        d = bridge.ask(bridge.FLOWN); n = len(d) // 160; i = int(struct.unpack_from("<f", d, len(d) - 160 + 128)[0]) if n else 0
        if at and i >= at[0][0]:
            print("level", at[0][1], "at", i, p.lua(f"localPlayer:SetZapLevel({at[0][1]}) return 'x'")); at.pop(0)
        if i >= len(rows) - 1: break
        time.sleep(.004)
    r = np.frombuffer(bridge.ask(bridge.FLOWN), "<f4").reshape(-1, 40); np.save(sys.argv[1] + "/" + name + ".npy", r); print(name, len(rows), r.shape); return r
def show(r, k=12):
    for q in r[::k]: print(" ".join(f"{x:8.2f}" for x in [*q[12:15], *q[16:23], q[23], *q[24:28], q[28], q[30], q[31], q[32], q[33], q[34], q[35], q[37], q[38]]))
try:
    r = fly([(.1, 0, 0, 0, 1), (2.5, 0, 0, 0, None), (1.5, 0, 1, 0, None), (1, 0, 0, 0, None), (1.5, 1, 0, 0, None), (1, 0, 0, 0, None), (1, 0, 0, 1, None), (1, 0, 0, 0, None)], "low"); show(r)
    print("-----"); r = fly([(3, 0, 0, 0, 3), (1.5, 1, 0, 0, None), (1, 0, 0, 0, None), (5, 0, 0, 0, 4), (4, 0, 0, 0, 5), (4, 0, 0, 0, 4), (3, 0, 0, 0, 3), (3, 0, 0, 0, 1)], "heights"); show(r, 30)
finally: bridge.ask(bridge.FLY); p.lua("DSF.quiet(false)"); p.close()
