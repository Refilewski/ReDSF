"""One script played by the original game and by ReDSF, and what differs. The scripts are the ones of try.py (compare/plays, engine/src/play.rs).

  python both.py NAME ...            plays them in the original (starts it if needed and leaves it running), then in ours, and tells where the two part
  python both.py --again NAME ...    the kept recording of the original against ours of today: the game is not needed
  python both.py --only NAME ...     only the original
  python both.py save NAME           remembers the situation of the running game: car, place, speed, traffic, mood
  python both.py back [NAME]         takes the running game back to it, without a new start
  python both.py list | stop         the situations that are kept | closes the game
  --fast N    N times as fast (default 5; 0 = the game's own clock, 1000 = as fast as it can). --seed N    chance from this number (default 1; 0 = the game's own). --events    every event of the original, with its time. --forward    also compare signed forward speed in km/h. --steps    compare only the pose at the end of each physics beat

What the original understands: car, paint, at, traffic, people, long, and gas, brake, steer, hand, boost, ram, horn, speed, roll, shift, climb, fly, police, chase, want, tell. A script with anything else is refused, not half played."""
import contextlib, bisect, json, math, os, re, struct, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path[:0] = [str(HERE.parent / "code")]
import bridge, game, pair
from bridge import Problem
from paths import REBASE

PLAYS, OUT = HERE / "plays", HERE / "out/both"; KEPT = HERE / "out/situations"; EXE = REBASE / "engine/target/release/ReDSF.exe"
PLACE = (-3045., -978.7, 172.5)  # a script without `at`: the long bridge, straight and empty
HEAD = {"car", "paint", "at", "traffic", "people", "police", "long", "plate"}; ONLY_OURS = {"size", "fps", "blend", "samples", "shutter", "style", "steps", "keep"}  # a picture is not compared here
HOLD = ("gas", "brake", "steer", "hand", "horn"); ONCE = {"boost", "ram", "speed", "roll", "shift", "climb", "police", "chase"}; TESTS = {"want", "tell"}
CLIMB = [1, 3, 4, 5]  # the game's heights of Shift in the order of ours; its second one stays shut
# what is compared, and how far apart counts as the same. The limits are a choice of ours: what one drive of the game differs from the next is measured each time and written beside the result
VALUES = {"x": .5, "z": .5, "y": .3, "speed": 2., "heading": 3., "damage": .02, "boost": 3., "up": .1, "righting": 0, "siren": 0, "lamps": 0, "shift": 0, "level": 0, "boosting": 0, "ram": 0, "chase": 0, "cops": 0, "car": 0}


def read(file):
    s = {"car": 62, "paint": 0, "at": PLACE, "traffic": 36., "people": 36., "police": 0., "long": 10., "plate": 0., "all": []}
    for i, l in enumerate(Path(file).read_text("utf-8").splitlines(), 1):
        l = l.split("#")[0].strip()
        if not l: continue
        what, _, rest = l.partition(" "); rest = rest.strip()
        try: t = float(what)
        except ValueError: t = None
        if t is not None:
            w, _, r = rest.partition(" ")
            if w == "bar": continue  # the player's save decides that in the game, and ours gets the same (ours())
            if w not in {*HOLD, *ONCE, *TESTS, "fly"}: raise Problem(f"{Path(file).name}, line {i}: the original cannot be told `{w}`")
            s["all"].append((t, w, r.strip()))
        elif what == "at": s["at"] = tuple(float(x) for x in rest.split(","))
        elif what in HEAD: s[what] = float(rest) if what not in ("car", "paint") else int(rest)
        elif what not in ONLY_OURS: raise Problem(f"{Path(file).name}, line {i}: `{what}` is not known")
    if s["plate"] and (s["traffic"] or s["people"]): raise Problem(f"{Path(file).name}: a plate carries only the player's car, so it needs `traffic 0` and `people 0`")
    s["all"].sort(key=lambda e: e[0]); return s


def num(r, d=1.): return float(r.split()[0]) if r.split() else d


def starts(s): return min((e[0] for e in s["all"] if e[1] in ("gas", "brake", "speed") and num(e[2]) > 0), default=1e9)


def on_beat(t):
    """The first physics beat at or after an order, as in plans()."""
    return math.ceil(t / .04 - 1e-6) * .04


def on_frame(t):
    """The first frame of the normal 60 fps test run at or after an order."""
    return math.ceil(t * 60 - 1e-6) / 60


def held_on_beats(text, frames=False):
    """Schedule held controls on the same beats as the original's plan. Not the horn: in the recordings a siren answers at the written time (0.500, 1.300, 1.700 and 2.200 s in siren_police)."""
    def at_beat(m):
        t = on_beat(float(m[2]))
        return f"{m[1]}{on_frame(t) if frames else t:.8f}{m[3]}"
    return re.sub(r"(?m)^([ \t]*)(\d+(?:\.\d*)?|\.\d+)([ \t]+(?:gas|brake|steer|hand)\b)", at_beat, text)


def plans(s):
    """The held controls as a plan for each 0.04 s, the stick of Shift for each 1/120 s, and Lua for its moment.
    A car that only stands falls asleep in the game and then feels no key, so until something moves it, it stands on throttle and both brakes"""
    now = dict.fromkeys(HOLD, 0.); stick = 0.; moved = False; out, i = [], 0; held = [e for e in s["all"] if e[1] in HOLD]; first = starts(s)
    for n in range(math.ceil(s["long"] / .04) + 25):
        while i < len(held) and held[i][0] <= n * .04 + 1e-6: now[held[i][1]] = num(held[i][2]); i += 1
        want = -now["steer"]; k = .18 if stick * (want - stick) < 0 else .09; stick += max(-k, min(k, want - stick)); hand = int(now["hand"] > 0) | 8 * int(now["horn"] > 0)
        out.append(struct.pack("<3fI", 1, 1, 0, hand | 1) if n * .04 < first - 1e-6 else struct.pack("<3fI", now["gas"], now["brake"], stick, hand))
    fly = [(e[0], [float(x) for x in e[2].split()][:2]) for e in s["all"] if e[1] == "fly"]; air = []
    for n in range(math.ceil(s["long"] * 120)) if fly else (): a = next((v for t, v in reversed(fly) if t <= n / 120 + 1e-6), [0., 0.]); air.append(struct.pack("<3f", a[0], (a + [0.])[1], 0))
    cues, level = [], 0
    for t, w, r in s["all"]:
        if w in ("boost", "ram"): lua = f"return DSF.ability('{'nitro' if w == 'boost' else 'ram'}', {str(num(r) > 0).lower()})"
        elif w == "speed": lua = f"return DSF.speed({num(r)})"
        elif w == "roll": lua = f"return DSF.roll({num(r)})"
        elif w == "shift": lua = "return DSF.shift()"; level = 0
        elif w == "climb": level = max(0, min(3, level + int(num(r)))); lua = f"localPlayer:SetZapLevel({CLIMB[level]}) return 'height {level}'"
        elif w in ("police", "chase"): lua = f"return DSF.chase({int(num(r))})"
        else: continue
        cues.append((round(t * 120), f"local ok, r = pcall(function() {lua} end) if ok then return '{w}: ' .. tostring(r) end error('{w}: ' .. tostring(r), 0)"))
    return b"".join(out), b"".join(air), cues


def sounds():
    """Number of a sound -> its name, from every text in the game's program and scripts"""
    import gamecode
    names = {}
    for f in [game.EXE, *sorted((REBASE / "missions/out/lua").rglob("*.lua")), *sorted((REBASE / "engine/src").glob("*.rs")), *sorted((REBASE.parent / "docs").glob("*.md")), REBASE / "code/names.txt", *(REBASE / "lib/driversf-forza").rglob("*.md")]:
        for w in set(re.findall(rb"[A-Za-z][A-Za-z0-9_]{4,60}", f.read_bytes())): names.setdefault(gamecode.fnv(w.decode()), w.decode())
    return names


def rows(text):
    """The record of the bridge: the values [{t, name: number}], and everything that happened [(t, what)]"""
    seen, events = [], []
    for l in text.splitlines():
        step, what, rest = (l.split(" ", 2) + [""])[:3]; t = int(step) / 120
        if what != "now": events.append((t, f"{what} {rest}")); continue
        r = {"t": t}
        for w in rest.split():
            k, _, x = w.partition("=")
            try: r[k] = float(x)
            except ValueError: r[k] = float("nan")
        if r.pop("body", 0):
            vx, vy, vz, zx, zz = (r.pop(k) for k in ("vx", "vy", "vz", "zx", "zz"))
            r["speed"] = math.hypot(vx, vy, vz) * 3.6; r["forward"] = (vx * zx + vz * zz) * 3.6; r["heading"] = math.degrees(math.atan2(zx, zz))
        else: [r.pop(k, 0) for k in ("x", "y", "z", "vx", "vy", "vz", "zx", "zz", "damage")]
        if "level" in r: r["level"] = pair.HEIGHT.get(int(r["level"]), 0) if r["level"] == r["level"] else r["level"]
        if "ram" in r: r["ram"] = float(r["ram"] == 1)  # the game: 1 charges, 2 throws (0.4 s), 3 brakes (1 s); a script of ours means the charging
        seen.append(r)
    full = spent(seen)
    # only the damage taken during the script is compared, as ours starts new: older records began with the damage of the run before (up to 0.02 seen)
    hurt = next((r["damage"] for r in seen if "damage" in r), 0)
    for r in seen:
        if "damage" in r: r["damage"] -= hurt
    if seen: seen[0]["full"], seen[0]["hurt"] = full, hurt
    return seen, events


# As fast as it can (about 50 times real time without traffic); the pace for getting ready: files are read in real time, and at full pace a standing car falls asleep between two of our orders, so that a teleport moves only its picture
NOW, READY = 1000, 10


class Both(pair.Pair):
    def clock(self, fast=1, seed=1):
        """The game's time and chance. fast: so many times real time, in even steps of 1/120 s (0 = the game's own clock, NOW as fast as it can). seed: 0 = the game's own chance"""
        bridge.ask(bridge.CLOCK, struct.pack("<2fI", 1 / 120 if fast else 0, 0 if fast == NOW else fast, seed))
        if seed: self.lua(f"math.randomseed({seed}) return ''")

    def begin(self, s, keep=False):
        """The situation at the start of a script, in the running game, without a new start of it. Onto a plate and down from it the car goes by the game's own teleport, which takes the camera along;
        and another car is only made in the city: one made on the plate was thrown up and fell through it (2026-12-30)"""
        self.lua("DSF.time(1) DSF.fresh() DSF.pursuits(false) return ''"); self.lua("DSF.quiet(true) return ''"); x, z, h = s["at"][:3]; high = s.get("plate", 0.)
        y = s.get("y")
        if y is None and s["car"] != getattr(self, "measured", 62): self.ours(f"car {s['car']} 0 0"); self.measured = s["car"]  # how high the centre of mass stands is another matter for each car: an ambulance put down like a Challenger stood 0.7 m in the road and was thrown out
        if y is None: y = self.ours(f"place {x} 10000 {z} {h}")["pose"][10]
        if (now := self.state()).get("shift") != "true" and "car" in now and self.body()["pose"][10] > 250: self.place_in_game(x, y, z, h)  # it stands on a plate. In the Shift view nobody drives: the game has just begun, or the car was wrecked
        self.car_in_game(s["car"], s["paint"]); here = self.body()["pose"]
        near = math.dist((here[9], here[11]), (x, z)) < 150
        try: self.place_in_game(x, y, z, h, near)
        except bridge.Problem: self.place_in_game(x, y, z, h, near)  # a car made beside a long one (fire engine) begins inside it and is thrown out: 18 m once; the second time it stands alone
        if high: self.place_in_game(x, high + .6, z, h)  # the centre of mass of a car, roughly: it settles by itself

    def play(self, s, fast=5, seed=1, say=lambda t: None, before=lambda: None):
        """The script in the original. Returns the text of its record. before: called when the car stands ready, right before the first order"""
        drive, air, cues = plans(s); self.lua("return ''")  # this also brings in a newer bridge and game.lua
        try:
            self.clock(READY, 0); self.begin(s); self.clock(fast, seed); cars, people = s["traffic"] > 0, s["people"] > 0
            self.lua(f"DSF.traffic({pair.lua_bool(cars)}, {pair.lua_bool(people)}) return ''")
            self.lua("GameVehicleResource.resetDamage({ gameVehicle = localPlayer.currentVehicle.gameVehicle }) return ''")  # once the car stands at its start: put there against a wall, it was hurt after the repair of D.put (0x8D7020 zeroes physicsCar +0x11C8)
            before(); look = "return DSF.look()"; bridge.ask(bridge.SCENE, struct.pack("<I", 2) + b"".join(struct.pack("<2I", t, len(b)) + b for t, b in [(t, c.encode()) for t, c in cues] + [(0xFFFFFFFF, look.encode())]))
            if air: bridge.ask(bridge.FLY, air)
            bridge.ask(bridge.PLAN, drive); end = time.time() + s["long"] * 3 + 20; text = b""; last = 0.
            while last < s["long"]:
                time.sleep(.05); text += bridge.ask(bridge.RECORD, struct.pack("<I", len(text))); lines = text.rsplit(b"\n", 2)
                if len(lines) > 1 and lines[-2]: last = int(lines[-2].split()[0]) / 120
                if time.time() > end: raise Problem(f"The original stopped at {last:.2f} s of the script (a cutscene, the menu, or its window has lost the focus?).")
        finally: bridge.ask(bridge.SCENE); bridge.ask(bridge.PLAN); bridge.ask(bridge.FLY); self.clock(0, 0); self.lua("DSF.time(1) DSF.ability('nitro', false) DSF.ability('ram', false) DSF.pursuits(false) DSF.quiet(false) return ''")
        return text.decode("utf-8", "replace")

    @contextlib.contextmanager
    def ground(self, s):
        """The plate of a script (`plate 1000`) as long as it is needed; afterwards the car stands in the city again"""
        if not s["plate"]: yield; return
        import plate
        with plate.Plate(s["plate"]) as flat:
            try: yield
            finally:
                self.clock(READY, 0)
                try: x, z, h = s["at"][:3]; self.place_in_game(x, self.ours(f"place {x} 10000 {z} {h}")["pose"][10], z, h)
                finally: self.clock(0, 0); self.lua("DSF.quiet(false) return ''")
            hits, strange = flat.told()
            if not hits or strange: raise Problem(f"The plate: {hits} wheels stood on it, {strange} answers were not understood.")

    # ---- situations ----
    def remember(self, name):
        st, b = self.state(), self.body(); s = {"car": int(float(st["car"])), "paint": self.car[2], "pose": b["pose"], "vel": b["vel"], "mood": self.lua("return DSF.mood()"), "points": self.lua("return tostring(localPlayer.abilityPoints)"), "traffic": self.traffic()}
        KEPT.mkdir(parents=True, exist_ok=True); (KEPT / f"{name}.json").write_text(json.dumps(s, indent=1), "utf-8"); return s

    def back(self, name):
        f = KEPT / f"{name}.json"
        if not f.exists(): raise Problem(f"No situation {name}. There are: {', '.join(sorted(p.stem for p in KEPT.glob('*.json'))) or 'none'}")
        s = json.loads(f.read_text("utf-8")); p = s["pose"]; self.clock(READY, 0)
        try: self.begin({"car": s["car"], "paint": s["paint"], "at": (p[9], p[11], math.degrees(math.atan2(p[6], p[8]))), "y": p[10]})
        finally: self.clock(0, 0)
        self.lua("DSF.quiet(false) return ''"); t = s["traffic"]
        self.traffic("cars on" in t, "pedestrians on" in t, "pursuits on" in t); speed = sum(a * b for a, b in zip(s["vel"], p[6:9])); points = s["points"] if re.fullmatch(r"[\d.]+", s["points"]) else "100"
        self.lua(f"localPlayer.abilityPoints = {points} DSF.speed({speed:.3f}) return ''"); return s


BARS = {100: 0, 120: 1, 140: 2, 160: 3}  # the bar of the boost by its upgrades: the player's save decides, ours gets the same


def ours(file, s, step=.1, full=100, beats=False):
    """The same script in ReDSF without a card or a window (--try), with its values told every `step` seconds. Returns the values and what its own wishes said"""
    if not EXE.exists(): raise Problem("No ReDSF.exe: run rebase/try.py once, it builds it.")
    text = held_on_beats(Path(file).read_text("utf-8"), beats); known = [k for k in VALUES if k not in ("y", "forward")]
    if beats:
        step = .04
        # Keep orders on the same frames as the normal run while sampling exact physics boundaries.
        text = re.sub(r"(?m)^([ \t]*)(\d+(?:\.\d*)?|\.\d+)(?=[ \t]+\w)", lambda m: f"{m[1]}{on_frame(float(m[2])):.8f}", text)
        text += "\nfps 1200\n"
    if not re.search(r"(?m)^at ", text): text = "at {},{},{}\n".format(*s["at"]) + text
    if not re.search(r"(?m)^[\d.]+ want ", text): text += "\n0 want car > 0\n"  # --try refuses a script that cannot fail
    if 0 < (first := starts(s)) < 1e9:  # the car of the original waits on throttle and both brakes (plans), so ours does too: it sets off with its wheels spinning
        first = on_beat(first)
        now = {k: max((e for e in s["all"] if e[1] == k and on_beat(e[0]) <= first + 1e-6), key=lambda e: e[0], default=(0, k, "0"))[2] for k in ("gas", "brake", "hand")}
        release = on_frame(first - .001) if beats else first - .001
        text += "\n0 gas 1\n0 brake 1\n0 hand 1\n" + "\n".join(f"{release:.8f} {k} {v}" for k, v in now.items())
    text += f"\n0 bar {BARS.get(round(full), 0)}\n" + "\n".join(f"{i * step:.2f} tell y {' '.join(known)}" for i in range(int(s["long"] / step) + 1)) + "\n"
    with tempfile.TemporaryDirectory(prefix="dsf-both-") as tmp:
        f = Path(tmp) / Path(file).name; f.write_text(text, "utf-8"); r = subprocess.run([EXE, "--mods", "", "--try", f], cwd=EXE.parents[2], capture_output=True, text=True, encoding="utf-8")
    seen, said = [], []
    for l in (r.stdout + r.stderr).splitlines():
        if m := re.match(r"([\d.]+) s: (y .*)", l): seen.append({"t": float(m[1]), **{k: float(v) for k, v in (w.split(" ", 1) for w in m[2].split(", ")) if re.fullmatch(r"-?[\d.]+", v)}})
        elif l.strip(): said.append(l.replace(str(f), Path(file).name))
    if not seen: raise Problem("ReDSF told nothing: " + " | ".join(said)[:600])
    for r in seen: r["forward"] = r.get("speed", 0); r["speed"] = abs(r["forward"]); r["lamps"] = float(r.get("lamps", 0) >= 32)  # ours counts the lamps of a siren from 32 on, the game only says that they are lit
    spent(seen); return seen, said


def spent(seen):
    """Only what is used of the bar of the boost is compared. Returns how much was in it"""
    full = next((r["boost"] for r in seen if "boost" in r), 0)
    for r in seen:
        if "boost" in r: r["boost"] -= full
    return full


def apart(k, a, b): d = b - a; return (d + 180) % 360 - 180 if k == "heading" else d


def nearest(seen, t):
    """The values at this second: numbers that glide are worked out between the two looks around it, switches are those of the nearer look"""
    i = min(max(bisect.bisect_left(seen, t, key=lambda r: r["t"]), 1), len(seen) - 1); a, b = seen[i - 1], seen[i]; k = (t - a["t"]) / max(b["t"] - a["t"], 1e-9); r = dict(a if k < .5 else b)
    if 0 <= k <= 1:
        for n, limit in VALUES.items():
            if limit and n in a and n in b: r[n] = a[n] + apart(n, a[n], b[n]) * k
    r["t"] = t if -1 <= k <= 1.5 else r["t"]; return r


def physics_steps(game, here):
    """The game moves a whole beat at once. Our position advances through that beat."""
    times = [r["t"] for r in game]; there, ours = [], []
    for i in range(len(here) - 1):
        t = i * .04
        if abs(here[i]["t"] - t) > .001: raise Problem("Our physics samples are not on 40 ms beats.")
        j = bisect.bisect_right(times, t + .02 + 1e-8) - 1
        if j < 0 or t + .02 - times[j] > .04 or t + .02 > times[-1] + 1e-8: break
        a, b = here[i], here[i + 1]
        # Only pose is a whole-beat result. Other values retain their ordinary clock time.
        pose_keys = ("x", "y", "z", "heading")
        pose = {k: game[j][k] for k in pose_keys if k in game[j]}
        clock = {k: v for k, v in nearest(game, t).items() if k not in pose_keys}
        there.append(dict(clock, **pose, t=t))
        ours.append(dict(a, **{k: b[k] for k in ("x", "y", "z", "heading") if k in b}))
    if not there: raise Problem("No physics beats could be compared.")
    return there, ours


def compared(there, here, twice=None, keys=None):
    """[(value, first moment outside its limit or None, the most apart and when, game there, ours there, at the end, how far the game's second run is from its first)]. Within what the game itself differs from run to run nothing counts as apart"""
    out = []
    for k, limit in VALUES.items():
        if keys is not None and k not in keys: continue
        d = [(r["t"], g[k], r[k], apart(k, g[k], r[k])) for r in here if k in r and k in (g := nearest(there, r["t"])) and g[k] == g[k] and abs(g["t"] - r["t"]) < .06]
        if not d: continue
        own = max((abs(apart(k, g[k], h[k])) for r in here if k in (g := nearest(there, r["t"])) and k in (h := nearest(twice, r["t"])) and g[k] == g[k] and h[k] == h[k]), default=0) if twice else 0
        # a switch that comes one look earlier or later is the same switch
        off = [x for i, x in enumerate(d) if abs(x[3]) > max(limit, own if limit else 0) and (limit or i + 1 == len(d) or abs(d[i + 1][3]) > 0)]; worst = max(d, key=lambda x: abs(x[3])); out.append((k, off[0][0] if off else None, worst, d[-1][3], own))
    return out


def table(found):
    out = ["value     first apart   most apart      game      ours       at    at the end   the game's own two runs"]
    for k, first, (t, a, b, d), end, own in found:
        if first is not None or VALUES[k] and abs(d) > 1e-6: out.append(f"{k:9} {'same' if first is None else f'{first:.1f} s':>11}  {abs(d):11.3f} {a:9.2f} {b:9.2f} {t:6.1f} s {end:+12.3f} {own:14.3f}")
    if same := [k for k, first, w, *_ in found if first is None and not (VALUES[k] and abs(w[3]) > 1e-6)]: out.append("the same all the time: " + ", ".join(same))
    return "\n".join(out)


def wishes(s, there):
    """The script's own wishes, asked of the original: whoever wrote a number that the game does not have learns it here"""
    out = []
    for t, w, r in s["all"]:
        if w != "want": continue
        name, sign, x, *off = r.split(); x = float(x); off = float(off[0]) if off else 1e-6; near = nearest(there, t); near["lamps"] *= 32
        if name not in near: out.append(f"  not asked: {t:g} s {r} (the record of the original has no {name})"); continue
        is_ = near[name]; good = {">": is_ > x, "<": is_ < x, ">=": is_ >= x, "<=": is_ <= x, "=": abs(is_ - x) <= off}[sign]; out.append(f"  {'good ' if good else 'WRONG'} {t:g} s {r}: the original has {is_:g}")
    return out


def events(found, there, every=False):
    """What happened: orders, mistakes, switches of the values, and the sounds with their names"""
    names = sounds(); out = []; count = {}
    for a, b in zip(there, there[1:]): out += [(b["t"], f"{k} {a[k]:g} -> {b[k]:g}") for k in VALUES if not VALUES[k] and k in a and k in b and a[k] != b[k] and b[k] == b[k]]
    for t, e in found:
        if not e.startswith("sound "): out.append((t, e)); continue
        _, id, _, who, _, by, *silent = e.split(); name = names.get(int(id, 16), "0x" + id); count[name] = count.get(name, 0) + 1
        if every or count[name] == 1: out.append((t, f"sound {name}{' (not heard)' if silent else ''}" + (f" on {who} by 0x{by}" if every else "")))
    out.sort(key=lambda e: e[0]); lines = [f"{t:7.3f} s  {e}{f'  ({count[e[6:]]} times)' if e.startswith('sound ') and count.get(e[6:], 1) > 1 and not every else ''}" for t, e in out]; return lines


def files(words):
    out = []
    for w in words:
        hits = [Path(w)] if Path(w).suffix == ".play" and Path(w).exists() else [p for p in sorted(PLAYS.glob("*.play")) if w in p.stem]
        if not hits: raise Problem(f"no script {w}. There are: {', '.join(p.stem for p in sorted(PLAYS.glob('*.play')))}")
        out += [h for h in hits if h not in out]
    return out


def started(say=print):
    if not game.running(): say("The original is started, about half a minute..."); return bridge.enter(say=say)
    bridge.attach(5)
    if bridge.lua(bridge.IN_CITY) != "true": raise Problem("The original runs, but the player is not in the city (menu, cutscene?).")


def one(p, file, fast=5, seed=1, again=False, only=False, every=False, say=print, beats=False):
    """Everything about one script as text; the record of the original is kept in out/both"""
    s = read(file); kept = [OUT / f"{Path(file).stem}{x}.txt" for x in ("", "-2")]; OUT.mkdir(parents=True, exist_ok=True); out = [f"== {Path(file).stem}"]; t0 = time.time()
    if again:
        if not kept[0].exists(): raise Problem(f"The original has not played {Path(file).stem} yet.")
        texts = [k.read_text("utf-8") for k in kept if k.exists()]
    else:
        started(say)
        with p.ground(s): texts = [p.play(s, fast, seed) for _ in kept]
        for k, text in zip(kept, texts): k.write_text(text, "utf-8", newline="\n")
        out[0] += f", the original twice in {time.time() - t0:.1f} s"
    (there, found), *more = map(rows, texts)
    if not there: raise Problem("The original told nothing.")
    if s["plate"] and (low := min((r["y"] for r in there if "y" in r), default=0)) < s["plate"] - 2: raise Problem(f"The car of the original fell off the plate (down to {low:.0f} m): only wheels stand on it, so it must not turn over.")
    if hurt := [f"{r[0]['hurt']:.5f}" for r, _ in [(there, 0), *more] if r and r[0]["hurt"]]: out.append(f"the original began with damage {', '.join(hurt)}: only what came after is compared")
    out += events(found, there, every); w = wishes(s, there)
    if w: out += ["wishes of the script, asked of the original:", *w]
    if not only:
        here, said = ours(file, s, full=there[0]["full"], beats=beats); twice = more[0][0] if more else None
        if beats:
            raw = here; there, here = physics_steps(there, raw)
            if twice: twice, _ = physics_steps(twice, raw)
            out.append("Positions are compared at the end of each physics beat.")
        out += [table(compared(there, here, twice, ("x", "y", "z", "heading") if beats else None)), "ours: " + " | ".join(said)]
    return "\n".join(out)


def main(a):
    def take(n, d): return (int(a.pop(a.index(n) + 1)), a.remove(n))[0] if n in a else d
    fast, seed = take("--fast", 5), take("--seed", 1); flags = {x for x in a if x.startswith("--")}; a = [x for x in a if not x.startswith("--")]
    if not a or flags - {"--again", "--only", "--events", "--forward", "--steps"}: raise SystemExit(__doc__)
    if "--forward" in flags: VALUES["forward"] = 2.
    if a[0] == "list": print("\n".join(sorted(p.stem for p in KEPT.glob("*.json"))) or "none"); return
    if a[0] == "stop": print(game.stop()); return
    p = Both()
    try:
        if a[0] in ("save", "back"): started(); s = (p.remember if a[0] == "save" else p.back)(a[1] if len(a) > 1 else "last"); print(f"car {s['car']} at {s['pose'][9]:.1f}, {s['pose'][11]:.1f}"); return
        for f in files(a): print(one(p, f, fast, seed, "--again" in flags, "--only" in flags, "--events" in flags, beats="--steps" in flags), flush=True)
    finally: p.close()


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except (Problem, ValueError) as e: raise SystemExit(str(e))
