"""Sirens and their lamps: measured once in the real game, compared afterwards without starting anything.
  python lamps.py record     in the running game (starts it if needed, closes what it started): writes lamps.json. The horn's key is pressed through the bridge
  python lamps.py            our formula (surface.glsl) against lamps.json, half a second"""
import json, math, re, struct, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; FILE = HERE / "lamps.json"; SHADER = HERE.parent / "engine/src/shaders/surface.glsl"
CARS = (271, 185, 276, 287)  # police, fire engine, ambulance, tow truck
FRAME = 1 / 30               # the game works its lamps out so often


def record():
    sys.path[:0] = [str(HERE.parent / "code"), str(HERE.parent / "common")]
    import bridge, game, live, numpy as np
    ours = not game.running(); bridge.enter(say=print); bridge.ask(bridge.LUA, (HERE / "game.lua").read_bytes(), 10); lua = lambda s: bridge.ask(bridge.LUA, s.encode()).decode(); out = {"measured": time.strftime("%Y-%m-%d"), "lamps": {}, "keys": {}, "shift": []}
    try:
        while (wait := game.FIRST - game.processes()[0][0]) >= 0: time.sleep(wait + 1)
        g = live.Game(); u = lambda a, n=1: struct.unpack(f"<{n}I", g.read(a, 4 * n)) if len(g.read(a, 4 * n)) == 4 * n else (0,) * n

        def vehicles():  # address -> (siren, lamps), of those that have lamps now
            r = {}
            for p, b in g.heap():
                for i in np.flatnonzero(np.frombuffer(b, "<u4", len(b) // 4) == 0xE3A74C):
                    a = p + 4 * int(i)
                    if (l := g.word(a + 0x55C)) and l > 0x10000: r[a] = (g.read(a + 0x5F0, 1)[0], u(l + 0x220)[0] >> 6 & 1)
            return r

        def take(car):
            lua(f"local r = DSF.change_car({car}, 1) DSF.a.old = nil return r"); t = time.time()
            while lua("return tostring(DSF.a.stage) .. tostring(localPlayer.inZap)") != "readyfalse":
                if time.time() - t > 25: raise SystemExit(f"the game did not make the car {car}")
                time.sleep(.2)
            time.sleep(1)

        # throttle, brake and handbrake together: a car that only stands falls asleep, and then the key stays down for ever
        def press(): bridge.ask(bridge.PLAN, struct.pack("<3fI", 1, 1, 0, 9) * 6 + struct.pack("<3fI", 1, 1, 0, 1) * 30); time.sleep(.9); bridge.ask(bridge.PLAN)

        def one(a): return [g.read(a + 0x5F0, 1)[0], u(g.word(a + 0x55C) + 0x220)[0] >> 6 & 1]

        for car in CARS:
            take(car); before = vehicles(); press(); new = [a for a, s in vehicles().items() if s[1] and a in before and not before[a][1]]
            if len(new) != 1: raise SystemExit(f"{car}: {len(new)} cars switched their lamps on at the key, one was expected")
            a, l = new[0], g.word(new[0] + 0x55C); keys = [one(a)]; n, rows = u(l + 0x230)[0], g.word(l + 0x2B8); lamps = {}
            for r in range(n):
                q = g.read(rows + 64 * r, 64); k = struct.unpack_from("<I", q, 0x28)[0]
                if u(l + 16 * k)[0] & 2 and q[0x2F] & 31 in (9, 0xB, 0xD, 0xE, 0xF): lamps[q[0x2C]] = k  # one lamp for each rhythm is enough
            seen = {v: {} for v in lamps}; t = time.time()
            while time.time() - t < 4.5:
                for v, k in lamps.items(): _, light, clock = struct.unpack("<Iff", g.read(l + 16 * k, 12)); seen[v][round(clock, 4)] = round(light, 3)
                time.sleep(.004)
            for _ in range(3): press(); keys.append(one(a))
            out["keys"][car] = keys; out["lamps"][car] = {v: sorted(s.items()) for v, s in seen.items()}; print(car, "siren and lamps after each press:", keys, "rhythms:", sorted(seen))
        # the police car once more: siren on, up into Shift, into another car, all without the script's own siren
        take(271); before = vehicles(); press(); a = [a for a, s in vehicles().items() if s[1] and a in before and not before[a][1]][0]; out["shift"].append(["on", *one(a)])
        lua("localPlayer:SetZapLevel(1, nil, false, {forcedOut = true}) return ''"); time.sleep(1.5); out["shift"].append(["above", *one(a)]); take(62); out["shift"].append(["in another car", *one(a)]); print("Shift:", out["shift"])
    finally:
        if ours: game.stop()
    FILE.write_text(json.dumps(out, separators=(",", ":")) + "\n", "utf-8", newline="\n"); print("written:", FILE.name)


def table():
    t = re.sub(r"/\*.*?\*/", "", SHADER.read_text("utf-8")); t = t[t.index("const Beat BEATS"):]; b = re.findall(r"Beat\(([\d.]+),([\d.]+),(\w+?)u,([\d.]+)\)", t[:t.index(";")])
    if len(b) != 16: raise SystemExit(f"{len(b)} rhythms in the shader, 16 were expected")
    return [(float(a), float(n), int(m, 0), float(f)) for a, n, m, f in b]


def light(beat, t):
    """The same as `beat` in surface.glsl"""
    round_, n, lit, fast = beat
    if n < 1.5: return 1.
    one = round_ / n; at = t / one; part = math.floor(at) % int(n); now, was = lit >> part & 1, lit >> (part - 1) % int(n) & 1
    if now == was: return float(now)
    k = min(at % 1 * one * fast, 1); return k if now else 1 - k


def check(beats):
    """[(car, rhythm, moments, how many are not to be found in ours within one frame of the game)]"""
    r = []
    for car, all in json.loads(FILE.read_text("utf-8"))["lamps"].items():
        for v, seen in all.items():
            i = {16: 12, 17: 13}.get(int(v), int(v)); off = 0
            for clock, is_ in seen:
                near = [light(beats[i], max(clock + d * FRAME / 8, 0)) for d in range(-8, 9)]; off += not min(near) - .01 <= is_ <= max(near) + .01
            r.append((car, int(v), len(seen), off))
    return r


if __name__ == "__main__":
    if sys.argv[1:] == ["record"]: record(); sys.exit()
    all = check(table()); moments, off = sum(r[2] for r in all), sum(r[3] for r in all)
    if not moments: sys.exit("nothing was compared")
    for r in all:
        if r[3]: print(f"car {r[0]}, rhythm {r[1]}: {r[3]} of {r[2]} moments are not as in the game")
    print(f"lamps: {len(all)} lamps of {len({r[0] for r in all})} cars, {moments} moments, {off} not as in the game"); sys.exit(off > 0)
