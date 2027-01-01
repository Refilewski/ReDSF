"""The runner of common scripts (both.py) without the game: reading, plans, comparing. A comparison that cannot fail would be worth nothing, so it is also given wrong records."""
import struct, sys, tempfile
from pathlib import Path

import both
from bridge import Problem

bad = []
def check(name, ok, info=""):
    print(("ok     " if ok else "FAILED ") + name, info)
    if not ok: bad.append(name)


def script(text):
    with tempfile.TemporaryDirectory() as d: f = Path(d) / "x.play"; f.write_text(text, "utf-8"); return both.read(f)


s = script("car 271\ntraffic 0\nlong 2\n0.4 horn 1\n0.5 horn 0\n1 gas 1\n1 steer 1\n1.5 ram 1\n1.5 want speed > 1\n"); drive, air, cues = both.plans(s); row = [struct.unpack_from("<3fI", drive, 16 * i) for i in range(len(drive) // 16)]
check("a car that waits stands on its brakes, awake, and hears the horn", row[0] == (1, 1, 0, 1) and row[10][3] == 9 and row[13][3] == 1)
check("throttle and steering: as from keys, right is above 0 in the game", row[25][:2] == (1, 0) and abs(row[25][2] + .09) < 1e-6 and row[40][2] == -1, row[25])
check("orders in Lua fall on the clock of the game", [t for t, _ in cues] == [180] and not air)
try: script("long 2\n1 menu main\n"); check("a word that the original does not know is refused", False)
except Problem as e: check("a word that the original does not know is refused", "menu" in str(e), e)
flat = script("traffic 0\npeople 0\nplate 1000\nlong 2\n0.5 gas 1\n"); check("a plate is read, and the first order found", flat["plate"] == 1000 and both.starts(flat) == .5)
scheduled = both.held_on_beats("0.5 gas 1 # start\n0.5 horn 1\n0.52 brake 1\n0.521 steer -1\n1.5 ram 1\n")
check("held controls begin on the same beats as the original plan", scheduled == "0.52000000 gas 1 # start\n0.5 horn 1\n0.52000000 brake 1\n0.56000000 steer -1\n1.5 ram 1\n" and both.on_beat(.48) == .48)
check("physics samples preserve the normal frame's control timing", both.held_on_beats("0.5 gas 1", True) == "0.53333333 gas 1")
game_steps = [{"t": t, "x": x, "speed": x * 10} for t, x in [(0, 0), (.015, 1), (.055, 2), (.095, 3), (.12, 4)]]
our_steps = [{"t": i * .04, "x": i, "speed": i * 10} for i in range(4)]
gs, hs = both.physics_steps(game_steps, our_steps)
check("positions use the end of a beat and speed uses its start", [r["x"] for r in gs] == [1, 2, 3] and [r["x"] for r in hs] == [1, 2, 3] and [r["speed"] for r in hs] == [0, 10, 20])
try: script("plate 1000\nlong 2\n1 gas 1\n"); check("a plate with traffic is refused", False)
except Problem as e: check("a plate with traffic is refused", "traffic 0" in str(e))
def record(late=0, slow=1.): return "".join(f"{t} now body=1 x=0 y=0 z={t / 12 * slow} vx=0 vy=0 vz={10 * slow} zx=0 zz=1 damage=0 siren={int(t >= 60 + late)} lamps=0 shift=0 car=62 level=0 boost=160\n" for t in range(0, 241, 2))
seen, found = both.rows("0 did x\n30 sound A67235D2 who 00000001 from 00000000\n" + record()); here = [both.nearest(seen, i / 10) for i in range(20)]
part = lambda text: {k: first for k, first, *_ in both.compared(both.rows(text)[0], here) if first is not None}
check("the same record is the same", not part(record()) and abs(seen[5]["speed"] - 36) < 1e-9 and seen[0]["boost"] == 0)
reverse, _ = both.rows("0 now body=1 x=0 y=0 z=0 vx=3 vy=4 vz=-2 zx=0 zz=1\n")
check("forward speed keeps the sign and excludes sideways and vertical motion", reverse[0]["forward"] == -7.2 and abs(reverse[0]["speed"] - 3.6 * 29 ** .5) < 1e-9)
check("a slower car and a later siren are found", set(part(record(slow=.9))) == {"speed", "z"} and abs(part(record(late=60))["siren"] - .5) < .11, (part(record(slow=.9)), part(record(late=60))))
check("what the game itself differs by is not held against ours", "z" not in {k for k, first, *_ in both.compared(both.rows(record(slow=.9))[0], here, seen) if first is not None})
check("sounds and switches have their time", any("0.250 s  sound" in l for l in both.events(found, seen)) and any("0.500 s  siren 0 -> 1" in l for l in both.events(found, seen)))
for f in sorted(both.PLAYS.glob("*.play")):
    try: both.plans(both.read(f))
    except Problem as e: print("       only for ours:", e)
print("OK" if not bad else f"{len(bad)} failed"); sys.exit(bool(bad))
