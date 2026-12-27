"""Reads the recordings of the physics logger (*.dsflog).

    python dsflog.py                      list of the sessions
    python dsflog.py NAME                 a summary
    python dsflog.py NAME speed,yaw       values of fields, step by step

Time comes from the clock (QPC). The game's physics goes in steps of 0.04 s, so count changes per step by records.
"""
import json, math, mmap, os, re, struct, sys
HERE = os.path.dirname(os.path.abspath(__file__))
LOGS = os.environ.get("DSF_LOGS", os.path.join(HERE, "logs"))
CARS = os.path.join(HERE, "bin", "cars.json")   # parameters of all cars, made from the game on first use
MAGIC = 0x52465344
START, PLAYER, OTHER, SPEC, EVENT, GV = range(1, 7)
NAMES = {START: "start", PLAYER: "player's car", OTHER: "other cars", SPEC: "parameters", EVENT: "events", GV: "player's object"}
HEAD = struct.Struct("<IHHIIQ")
OBJ, CTL, SPECN, GVN = 0x1400, 0x100, 0x3800, 0x5A0
AT = {"obj0": 40, "ctl0": 40 + OBJ, "obj": 40 + OBJ + CTL, "ctl": 40 + 2 * OBJ + CTL}   # place in a record of the player
SIZE = {"obj0": OBJ, "obj": OBJ, "ctl0": CTL, "ctl": CTL}
STEP = 0.04

# name: (block, offset, what it is). Roles marked with "?" are guesses from the assembly.
FIELDS = {
    "gas": ("obj", 0xC8, "throttle ?"), "brake": ("obj", 0xCC, "brake ?"), "hand": ("obj", 0xD0, "handbrake ? (flags in bytes, read it as obj:0xD0:I)"),
    "steer": ("obj", 0xBC, "angle of the wheels ?"), "balance": ("obj", 0xD20, "grip of the rear (0-1), result of the assist"),
    "balance_side": ("obj", 0xD24, "balance left/right"), "ctl_gas": ("ctl", 0xD8, "throttle in the controls"),
    "grip_front": ("ctl", 0xB4, "scale of the grip, front"), "grip_rear": ("ctl", 0xB8, "scale of the grip, rear"),
    "grip_side1": ("ctl", 0xBC, "sideways scale 1"), "grip_side2": ("ctl", 0xC0, "sideways scale 2"),
}
for i in range(4):
    for n, o, d in (("ground", 0x128, "speed of the ground"), ("slip", 0x130, "slip angle"), ("wheel", 0x134, "speed of the wheel"), ("along", 0x13C, "lengthwise slip")):
        FIELDS[f"{n}{i}"] = ("obj", 0x1AC + i * 0x164 + o, f"wheel {i}: {d}")
DERIVED = {
    "speed": "km/h, length of the velocity", "forward": "km/h along the car", "x": "position", "y": "position", "z": "position",
    "yaw": "degrees/s about the vertical, from the change of heading between steps", "slip_angle": "degrees between the front of the car and the way it goes",
    "accel": "m/s2 along the car, from the change of speed in one step", "step": "counter of physics steps of all cars", "match": "1 = the player's car by the pointer, 2 = only the position agrees",
}


class Log:
    def __init__(self, name):
        name = os.path.basename(name)
        self.path = os.path.join(LOGS, name if name.endswith(".dsflog") else name + ".dsflog")
        if not os.path.isfile(self.path): raise ValueError(f"No recording {name}. There are: {', '.join(sessions()) or 'none'}")
        with open(self.path, "rb") as f: self.m = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        self.size = len(self.m); self.at = {t: [] for t in NAMES}; self.bad = 0
        p = 0
        while p + HEAD.size <= self.size:
            magic, t, match, size, step, q = HEAD.unpack_from(self.m, p)
            if magic != MAGIC or size < HEAD.size or t not in self.at: self.bad = self.size - p; break
            if p + size > self.size: self.bad = self.size - p; break        # cut off at the end
            self.at[t].append(p); p += size
        if not self.at[START]: raise ValueError("Not a correct recording (no start record).")
        s = self.at[START][0]; self.info = json.loads(self.text(s)); self.q0 = HEAD.unpack_from(self.m, s)[5]
        if (self.info["obj"], self.info["ctl"], self.info["spec"], self.info["gv"]) != (OBJ, CTL, SPECN, GVN): raise ValueError("A recording from another version of the logger.")
        self.cache = {}

    def text(self, p):
        size = HEAD.unpack_from(self.m, p)[3]
        return self.m[p + HEAD.size:p + size].split(b"\0")[0].decode("utf-8", "replace")
    def head(self, p): return HEAD.unpack_from(self.m, p)
    def time(self, p): return (self.head(p)[5] - self.q0) / self.info["qpc_hz"]
    def f(self, p, block, off, kind="f"): return struct.unpack_from("<" + kind, self.m, p + AT[block] + off)[0]
    def vec(self, p, block, off): return struct.unpack_from("<3f", self.m, p + AT[block] + off)

    def events(self): return [(self.time(p), self.text(p)) for p in self.at[EVENT]]

    def specs(self, player=True):
        for p in self.at[SPEC]:
            if player and not self.head(p)[2]: continue
            yield self.time(p), struct.unpack_from("<608f", self.m, p + 40 + 0x2960)

    def column(self, name):
        """One value for each step of the player's car"""
        if name in self.cache: return self.cache[name]
        P = self.at[PLAYER]
        get = None
        if name == "t": get = self.time
        elif name in ("x", "y", "z"): get = lambda p, o=0x30 + 4 * "xyz".index(name): self.f(p, "obj", o)
        elif name == "speed": get = lambda p: 3.6 * math.hypot(*self.vec(p, "obj", 0x40))
        elif name == "forward": get = lambda p: 3.6 * dot(self.vec(p, "obj", 0x40), self.vec(p, "obj", 0x20))
        elif name == "accel": get = lambda p: dot([a - b for a, b in zip(self.vec(p, "obj", 0x40), self.vec(p, "obj0", 0x40))], self.vec(p, "obj", 0x20)) / STEP
        elif name == "step": get = lambda p: self.head(p)[4]
        elif name == "match": get = lambda p: self.head(p)[2]
        elif name == "slip_angle":
            def get(p):
                v = self.vec(p, "obj", 0x40)
                if math.hypot(v[0], v[2]) < 2: return 0.0
                return math.degrees(math.atan2(dot(v, self.vec(p, "obj", 0)), abs(dot(v, self.vec(p, "obj", 0x20)))))
        elif name == "yaw":
            h = [math.atan2(self.f(p, "obj", 0x20), self.f(p, "obj", 0x28)) for p in P]
            out = [0.0] + [math.degrees(math.remainder(b - a, math.tau)) / STEP for a, b in zip(h, h[1:])]
        elif name in FIELDS: get = lambda p, b=FIELDS[name][0], o=FIELDS[name][1]: self.f(p, b, o)
        else:
            m = re.fullmatch(r"(obj0|obj|ctl0|ctl):(0x[0-9a-fA-F]+)(?::([fiIB]))?", name)
            if not m: raise ValueError(f"Unknown field {name}. Names: the tool fields. Raw: obj:0x98, ctl:0xD8, obj0:0xD20 (before the step), with :I for a whole number.")
            b, o, k = m[1], int(m[2], 16), m[3] or "f"
            if o + struct.calcsize(k) > SIZE[b]: raise ValueError(f"{name}: outside the recorded block ({SIZE[b]:#x} bytes)")
            get = lambda p: self.f(p, b, o, k)
        if get: out = [get(p) for p in P]
        self.cache[name] = out
        return out


def dot(a, b): return sum(x * y for x, y in zip(a, b))
def sessions(): return sorted((f[:-7] for f in os.listdir(LOGS) if f.endswith(".dsflog")), reverse=True) if os.path.isdir(LOGS) else []
_open = {}
def load(name=None):
    name = os.path.basename(name or (sessions() or [""])[0]).removesuffix(".dsflog")
    if not name: raise ValueError("There are no recordings yet.")
    path = os.path.join(LOGS, name + ".dsflog"); key = (name, os.path.getsize(path) if os.path.exists(path) else 0)
    if _open.get("key") != key: _open.update(key=key, log=Log(name))     # it grows while the game runs, so the size is in the key
    return _open["log"]

def cars():
    """{number: [name, {number of the parameter: value}]} of every car of the game, read with driversf-forza"""
    if not os.path.exists(CARS):
        sys.path.insert(0, os.path.join(HERE, "..", "common")); import paths
        from dsfforza.build import handling
        from dsfforza.formats import vehicles
        from dsfforza.formats.chnk import read_root
        handling.read_chunk = lambda stream, *_: read_root(stream)
        d = {v.spool_id: [v.vehc.name, {i: x for i, x in handling.load_host(paths.ARCHIVE, v.spool_id).vo3d.params.items() if isinstance(x, (int, float))}]
             for v in vehicles.load(paths.ARCHIVE)[0] if v.kind == 0}
        os.makedirs(os.path.dirname(CARS), exist_ok=True)
        with open(CARS, "w", encoding="utf-8") as h: json.dump(d, h)
    with open(CARS, encoding="utf-8") as h: return json.load(h)

def car_name(params):
    """Finds the car whose parameters agree best"""
    best = None
    for id, (name, v) in cars().items():
        bad = [i for i, x in v.items() if int(i) < len(params) and abs(x - params[int(i)]) > 1e-3 * max(1, abs(x))]
        if best is None or (len(bad), -len(v)) < (len(best[1]), -best[2]): best = (f"id {id} {name}", bad, len(v))
    if len(best[1]) > best[2] * .1: return "unknown"
    return f"{best[0]} ({best[2] - len(best[1])} of {best[2]} parameters agree" + (", others: " + ", ".join(f"p{i}" for i in best[1][:10]) if best[1] else "") + ")"

def tries(log):
    """Runs recognised by the speed alone: 0-100 and braking from at least 97 km/h. A gap over 0.5 s breaks a run"""
    t, v, gas = log.column("t"), log.column("forward"), log.column("ctl_gas")
    pos = list(zip(log.column("x"), log.column("z"))); out = []; start = hi = None; d = 0.0
    for i in range(1, len(v)):
        if t[i] - t[i - 1] > .5: start = hi = None; continue
        if abs(v[i]) < 2: start = i
        elif start is not None and v[i] >= 100:
            steps = i - start
            out.append(f"{t[start]:.1f} s: 0-100 km/h in {steps * STEP:.2f} s ({steps} steps, mean throttle {sum(gas[start:i]) / steps:.2f})"); start = None
        elif start is not None and v[i] < v[i - 1] - 1: start = None
        if v[i] > 96.56 or hi is None and v[i] > v[i - 1]: hi = i if v[i] > 96.56 else None; d = 0.0
        elif hi is not None:
            if v[i] > v[i - 1] + .2: hi = None; continue
            d += math.dist(pos[i], pos[i - 1])
            if v[i] < 2:
                if (i - hi) * STEP < 6: out.append(f"{t[hi]:.1f} s: braking from {v[hi]:.0f} km/h: {d:.1f} m in {(i - hi) * STEP:.2f} s")
                hi = None
    return out

def summary(name=None):
    log = load(name); P = log.at[PLAYER]; L = [f"Session {os.path.basename(log.path)[:-7]}, start {log.info['start']}, {log.size / 1e6:.1f} MB"]
    L.append("Records: " + ", ".join(f"{NAMES[t]} {len(a)}" for t, a in log.at.items()))
    if log.bad: L.append(f"NOTE: the last {log.bad} bytes cannot be read (cut off?)")
    if P:
        t, v = log.column("t"), log.column("speed"); how = log.column("match")
        L.append(f"Player's car: {t[0]:.1f}-{t[-1]:.1f} s, top {max(v):.1f} km/h, recognised by the pointer {how.count(1)}, by the position alone {how.count(2)}")
        if len(t) > 9:
            gaps = sorted(b - a for a, b in zip(t, t[1:])); L.append(f"Time between steps: {sum(gaps) / len(gaps) * 1000:.1f} ms on average (40 expected)")
    else: L.append("No records of the player's car: it was not recognised or the player did not drive.")
    for at, p in log.specs(): L.append(f"Parameters from {at:.1f} s: p0 = {p[0]:g}, p160 = {p[160]:g}, car {car_name(p)}")
    if P: L += ["Runs:"] + (tries(log) or ["  none recognised"])
    L += [f"{at:.1f} s: {s}" for at, s in log.events() if not s.startswith(("file ", "plik "))]   # "plik": recordings from before 2026-12-27
    return "\n".join(L)

def series(name, fields, start=None, end=None, every=1, limit=400):
    log = load(name); fields = fields or ["speed", "ctl_gas"]; t = log.column("t"); cols = [log.column(f) for f in fields]
    idx = [i for i in range(len(t)) if (start is None or t[i] >= start) and (end is None or t[i] <= end)][::max(1, int(every))]
    L = ["\t".join(["n", "t", *fields])] + ["\t".join([str(i), f"{t[i]:.3f}", *(f"{c[i]:.5g}" if isinstance(c[i], float) else str(c[i]) for c in cols)]) for i in idx[:limit]]
    if len(idx) > limit: L.append(f"... {limit} of {len(idx)} rows shown; narrow the time or raise every")
    for f, c in zip(fields, cols):
        v = [c[i] for i in idx if math.isfinite(c[i])]
        if v: L.append(f"# {f}: min {min(v):.5g}, max {max(v):.5g}, mean {sum(v) / len(v):.5g}")
    return "\n".join(L)

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8"); a = sys.argv[1:]
    print("\n".join(sessions()) if not a else summary(a[0]) if len(a) == 1 else series(a[0], a[1].split(","), limit=10 ** 9))
