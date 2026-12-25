"""Czytnik logów loggera fizyki (*.dsflog). Tylko biblioteka standardowa.

    python dsflog.py                          lista sesji
    python dsflog.py NAZWA                    podsumowanie
    python dsflog.py NAZWA predkosc,skret     przebieg pól

Czas liczony jest z zegara (QPC). Fizyka gry idzie krokiem 0,04 s, więc zmiany na krok licz po rekordach.
"""
import json, math, mmap, os, re, struct, sys
HERE = os.path.dirname(os.path.abspath(__file__))
LOGS = os.environ.get("DSF_LOGS", os.path.join(HERE, "logs"))
CARS = os.path.join(HERE, "..", "m1", "viewer", "cars")
MAGIC = 0x52465344
START, PLAYER, OTHER, SPEC, EVENT, GV = range(1, 7)
NAMES = {START: "start", PLAYER: "auto gracza", OTHER: "inne auta", SPEC: "specyfikacje", EVENT: "zdarzenia", GV: "obiekt gracza"}
HEAD = struct.Struct("<IHHIIQ")
OBJ, CTL, SPECN, GVN = 0x1400, 0x100, 0x3800, 0x5A0
AT = {"obj0": 40, "ctl0": 40 + OBJ, "obj": 40 + OBJ + CTL, "ctl": 40 + 2 * OBJ + CTL}   # położenie w rekordzie gracza
SIZE = {"obj0": OBJ, "obj": OBJ, "ctl0": CTL, "ctl": CTL}
STEP = 0.04

# nazwa: (blok, offset). Role z oznaczeniem "?" to hipotezy z asemblera.
FIELDS = {
    "gaz": ("obj", 0xC8, "gaz ?"), "hamulec": ("obj", 0xCC, "hamulec ?"), "reczny": ("obj", 0xD0, "hamulec ręczny ? (flagi bajtowe, czytaj jako obj:0xD0:I)"),
    "kierownica": ("obj", 0xBC, "skręt ?"), "balans": ("obj", 0xD20, "przyczepność tył (0-1), wynik asysty"),
    "balans_bok": ("obj", 0xD24, "balans lewo/prawo"), "gaz_ster": ("ctl", 0xD8, "gaz w sterowaniu"),
    "skala_przod": ("ctl", 0xB4, "skala przyczepności przód"), "skala_tyl": ("ctl", 0xB8, "skala przyczepności tył"),
    "skala_bok1": ("ctl", 0xBC, "skala boczna 1"), "skala_bok2": ("ctl", 0xC0, "skala boczna 2"),
}
for i in range(4):
    for n, o, d in (("grunt", 0x128, "prędkość gruntu"), ("poslizg", 0x130, "kąt poślizgu"), ("kolo", 0x134, "prędkość koła"), ("wzdluz", 0x13C, "poślizg wzdłużny")):
        FIELDS[f"{n}{i}"] = ("obj", 0x1AC + i * 0x164 + o, f"koło {i}: {d}")
DERIVED = {
    "predkosc": "km/h, długość wektora prędkości", "wprzod": "km/h wzdłuż auta (oś z macierzy)", "x": "pozycja", "y": "pozycja", "z": "pozycja",
    "obrot": "st./s wokół pionu, z różnicy kierunku auta między krokami", "kat_auta": "st., kąt między przodem auta a kierunkiem jazdy",
    "przysp": "m/s2 wzdłuż auta, ze zmiany prędkości w jednym kroku", "krok": "licznik wywołań kroku fizyki wszystkich aut", "zgodnosc": "1 = auto gracza ze wskaźnika, 2 = tylko zgodna pozycja",
}


class Log:
    def __init__(self, name):
        name = os.path.basename(name)
        self.path = os.path.join(LOGS, name if name.endswith(".dsflog") else name + ".dsflog")
        if not os.path.isfile(self.path): raise ValueError(f"Nie ma logu {name}. Dostępne: {', '.join(sessions()) or 'brak'}")
        with open(self.path, "rb") as f: self.m = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        self.size = len(self.m); self.at = {t: [] for t in NAMES}; self.bad = 0
        p = 0
        while p + HEAD.size <= self.size:
            magic, t, match, size, step, q = HEAD.unpack_from(self.m, p)
            if magic != MAGIC or size < HEAD.size or t not in self.at: self.bad = self.size - p; break
            if p + size > self.size: self.bad = self.size - p; break        # ucięty koniec
            self.at[t].append(p); p += size
        if not self.at[START]: raise ValueError("To nie jest poprawny log (brak rekordu startu).")
        s = self.at[START][0]; self.info = json.loads(self.text(s)); self.q0 = HEAD.unpack_from(self.m, s)[5]
        if (self.info["obj"], self.info["ctl"], self.info["spec"], self.info["gv"]) != (OBJ, CTL, SPECN, GVN): raise ValueError("Log z innej wersji loggera.")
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
        """Jedna wartość na każdy krok auta gracza."""
        if name in self.cache: return self.cache[name]
        P = self.at[PLAYER]
        get = None
        if name == "t": get = self.time
        elif name in ("x", "y", "z"): get = lambda p, o=0x30 + 4 * "xyz".index(name): self.f(p, "obj", o)
        elif name == "predkosc": get = lambda p: 3.6 * math.hypot(*self.vec(p, "obj", 0x40))
        elif name == "wprzod": get = lambda p: 3.6 * dot(self.vec(p, "obj", 0x40), self.vec(p, "obj", 0x20))
        elif name == "przysp": get = lambda p: dot([a - b for a, b in zip(self.vec(p, "obj", 0x40), self.vec(p, "obj0", 0x40))], self.vec(p, "obj", 0x20)) / STEP
        elif name == "krok": get = lambda p: self.head(p)[4]
        elif name == "zgodnosc": get = lambda p: self.head(p)[2]
        elif name == "kat_auta":
            def get(p):
                v = self.vec(p, "obj", 0x40)
                if math.hypot(v[0], v[2]) < 2: return 0.0
                return math.degrees(math.atan2(dot(v, self.vec(p, "obj", 0)), abs(dot(v, self.vec(p, "obj", 0x20)))))
        elif name == "obrot":
            h = [math.atan2(self.f(p, "obj", 0x20), self.f(p, "obj", 0x28)) for p in P]
            out = [0.0] + [math.degrees(math.remainder(b - a, math.tau)) / STEP for a, b in zip(h, h[1:])]
        elif name in FIELDS: get = lambda p, b=FIELDS[name][0], o=FIELDS[name][1]: self.f(p, b, o)
        else:
            m = re.fullmatch(r"(obj0|obj|ctl0|ctl):(0x[0-9a-fA-F]+)(?::([fiIB]))?", name)
            if not m: raise ValueError(f"Nieznane pole {name}. Nazwy: narzędzie pola. Surowe: obj:0x98, ctl:0xD8, obj0:0xD20 (przed krokiem), z dopiskiem :I dla liczby całkowitej.")
            b, o, k = m[1], int(m[2], 16), m[3] or "f"
            if o + struct.calcsize(k) > SIZE[b]: raise ValueError(f"{name}: poza zapisanym blokiem ({SIZE[b]:#x} B)")
            get = lambda p: self.f(p, b, o, k)
        if get: out = [get(p) for p in P]
        self.cache[name] = out
        return out


def dot(a, b): return sum(x * y for x, y in zip(a, b))
def sessions(): return sorted((f[:-7] for f in os.listdir(LOGS) if f.endswith(".dsflog")), reverse=True) if os.path.isdir(LOGS) else []
_open = {}
def load(name=None):
    name = os.path.basename(name or (sessions() or [""])[0]).removesuffix(".dsflog")
    if not name: raise ValueError("Nie ma jeszcze żadnych logów.")
    path = os.path.join(LOGS, name + ".dsflog"); key = (name, os.path.getsize(path) if os.path.exists(path) else 0)
    if _open.get("key") != key: _open.update(key=key, log=Log(name))     # log rośnie w trakcie gry: rozmiar w kluczu
    return _open["log"]

def car_params(path):
    """(nazwa, {numer: wartość}) z pliku window.CAR={...} zapisanego przez m1/export_car.py"""
    with open(path, encoding="utf-8") as h: d = json.JSONDecoder().raw_decode(h.read().split("=", 1)[1])[0]
    return d["name"], {int(k): v for k, v in d["drive"]["params"].items()}

def car_name(params):
    """Szuka auta wśród wyeksportowanych w m1 po ich parametrach."""
    best = None
    for f in (os.listdir(CARS) if os.path.isdir(CARS) else []):
        if not f[:-3].isdigit(): continue
        name, v = car_params(os.path.join(CARS, f))
        bad = [i for i, x in v.items() if i < len(params) and abs(x - params[i]) > 1e-3 * max(1, abs(x))]
        if best is None or len(bad) < len(best[1]): best = (f"id {f[:-3]} {name}", bad, len(v))
    if not best or len(best[1]) > best[2] * .1: return "nieznane wśród aut z m1"
    return f"{best[0]} ({best[2] - len(best[1])} z {best[2]} parametrów zgodnych" + (", inne: " + ", ".join(f"p{i}" for i in best[1][:10]) if best[1] else "") + ")"

def tries(log):
    """Próby rozpoznane po samej prędkości: 0-100, hamowanie z co najmniej 97 km/h. Przerwa ponad 0,5 s zrywa próbę."""
    t, v, gas = log.column("t"), log.column("wprzod"), log.column("gaz_ster")
    pos = list(zip(log.column("x"), log.column("z"))); out = []; start = hi = None; d = 0.0
    for i in range(1, len(v)):
        if t[i] - t[i - 1] > .5: start = hi = None; continue
        if abs(v[i]) < 2: start = i
        elif start is not None and v[i] >= 100:
            steps = i - start
            out.append(f"{t[start]:.1f} s: 0-100 km/h w {steps * STEP:.2f} s ({steps} kroków, średni gaz {sum(gas[start:i]) / steps:.2f})"); start = None
        elif start is not None and v[i] < v[i - 1] - 1: start = None
        if v[i] > 96.56 or hi is None and v[i] > v[i - 1]: hi = i if v[i] > 96.56 else None; d = 0.0
        elif hi is not None:
            if v[i] > v[i - 1] + .2: hi = None; continue
            d += math.dist(pos[i], pos[i - 1])
            if v[i] < 2:
                if (i - hi) * STEP < 6: out.append(f"{t[hi]:.1f} s: hamowanie z {v[hi]:.0f} km/h: {d:.1f} m w {(i - hi) * STEP:.2f} s")
                hi = None
    return out

def summary(name=None):
    log = load(name); P = log.at[PLAYER]; L = [f"Sesja {os.path.basename(log.path)[:-7]}, start {log.info['start']}, {log.size / 1e6:.1f} MB"]
    L.append("Rekordy: " + ", ".join(f"{NAMES[t]} {len(a)}" for t, a in log.at.items()))
    if log.bad: L.append(f"UWAGA: ostatnie {log.bad} B nie dają się odczytać (ucięty zapis?)")
    if P:
        t, v = log.column("t"), log.column("predkosc"); how = log.column("zgodnosc")
        L.append(f"Auto gracza: {t[0]:.1f}-{t[-1]:.1f} s, maks. {max(v):.1f} km/h, rozpoznane wskaźnikiem {how.count(1)}, samą pozycją {how.count(2)}")
        if len(t) > 9:
            gaps = sorted(b - a for a, b in zip(t, t[1:])); L.append(f"Odstęp między krokami: średnio {sum(gaps) / len(gaps) * 1000:.1f} ms (oczekiwane 40)")
    else: L.append("Brak rekordów auta gracza: rozpoznanie zawiodło albo gracz nie jechał.")
    for at, p in log.specs(): L.append(f"Specyfikacja od {at:.1f} s: p0 = {p[0]:g}, p160 = {p[160]:g}, auto {car_name(p)}")
    if P: L += ["Próby:"] + (tries(log) or ["  nie rozpoznano"])
    L += [f"{at:.1f} s: {s}" for at, s in log.events() if not s.startswith("plik ")]
    return "\n".join(L)

def series(name, fields, start=None, end=None, every=1, limit=400):
    log = load(name); fields = fields or ["predkosc", "gaz_ster"]; t = log.column("t"); cols = [log.column(f) for f in fields]
    idx = [i for i in range(len(t)) if (start is None or t[i] >= start) and (end is None or t[i] <= end)][::max(1, int(every))]
    L = ["\t".join(["nr", "t", *fields])] + ["\t".join([str(i), f"{t[i]:.3f}", *(f"{c[i]:.5g}" if isinstance(c[i], float) else str(c[i]) for c in cols)]) for i in idx[:limit]]
    if len(idx) > limit: L.append(f"... pokazano {limit} z {len(idx)} wierszy; zawęź czas albo zwiększ co_ile")
    for f, c in zip(fields, cols):
        v = [c[i] for i in idx if math.isfinite(c[i])]
        if v: L.append(f"# {f}: min {min(v):.5g}, maks {max(v):.5g}, średnia {sum(v) / len(v):.5g}")
    return "\n".join(L)

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8"); a = sys.argv[1:]
    print("\n".join(sessions()) if not a else summary(a[0]) if len(a) == 1 else series(a[0], a[1].split(","), limit=10 ** 9))
