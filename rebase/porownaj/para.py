"""Gra i nasz silnik w tym samym miejscu: auto, teleport, zdjęcia, widoki, jazda. Używa tego mcp_server.py. Samo: python para.py [widoki] albo teleport (woła to F12 w naszym oknie)."""
import math, os, struct, tempfile, time
import numpy as np
import konsola, most, widoki
from most import Blad

HERE = most.HERE; OUT = os.path.join(HERE, "out")
MOODS = os.path.join(HERE, "..", "m3", "out", "bytecode", "ScriptsLuaScripts", "168.luac")   # moods.lua z gry, rozpakowany przez m3
SUN = "directionalLightColour=vec.vector(0,0,0,1),specularLightColour=vec.vector(0,0,0,1),vehSpecularLightColour=vec.vector(0,0,0,1)"
LIGHTS = {"all": "", "nosun": "{" + SUN + "}", "even": "{" + SUN + ",ambientColourLowerBound=vec.vector(1,1,1,1),ambientColourUpperBound=vec.vector(1,1,1,1),fogFarValue=0}"}
NEAR, FAR = 1.0693, 5e-5                                   # alfa obrazu 16F w grze = NEAR / odległość - FAR; dopasowane do naszej głębi 7-160 m

def lines(t): return dict(l.split(" ", 1) for l in t.splitlines() if " " in l)
def nums(t): return [float(x) for x in t.split()]
def wait(what, seconds, why):
    end = time.time() + seconds
    while True:
        r = what()
        if r: return r
        if time.time() > end: raise Blad(why)
        time.sleep(.1)

class Para:
    def __init__(self): self.silnik = None; self.com = {}; self.car = (62, 0, 0); self.style = "look=original"; self.konsola = False; self.dll = None
    # ---- gra ----
    def lua(self, t):
        """Polecenie z gra.lua. Nowsza biblioteka mostu, nowszy gra.lua i nastroje dosyłają się same, bez restartu gry."""
        dll = os.path.getmtime(os.path.join(HERE, "bin", "dsf_most.dll"))
        if self.dll != dll: most.attach(5); self.dll = dll
        if most.lua("return tostring(rawget(_G, 'DSF') and DSF.wersja)") != self.version():
            with open(os.path.join(HERE, "gra.lua"), encoding="utf-8") as f: most.lua(f.read())
            try:
                with open(MOODS, "rb") as f: most.ask(1, f.read())
                most.lua("DSF.nastroje = rawget(_G, 'moodList') rawset(_G, 'moodList', nil)")
            except OSError: raise Blad("Brak nastrojów gry: uruchom rozpakowanie skryptów w rebase/m3.")
            most.lua(f"DSF.wersja = '{self.version()}'")
        return most.lua(t)
    @staticmethod
    def version(): return str(int(os.path.getmtime(os.path.join(HERE, "gra.lua"))))
    def body(self):
        """Bryła fizyczna auta gracza: osie x, y, z, środek masy, prędkość, obrót, skręt."""
        r = struct.unpack("<24f", most.ask(6)); return {"pose": [*r[0:3], *r[4:7], *r[8:11], *r[12:15]], "vel": r[16:19], "ang": r[20:23], "steer": r[23]}
    def state(self): return lines(self.lua("return DSF.stan()"))
    def frozen(self): return float(self.state().get("czas", "1")) == 0
    def ruch(self, auta=None, przechodnie=None, poscigi=None):
        if poscigi is not None: self.lua(f"return DSF.poscigi({str(bool(poscigi)).lower()})")
        return self.lua("return DSF.ruch({}, {})".format(*("nil" if x is None else str(bool(x)).lower() for x in (auta, przechodnie))))
    # ---- nasz silnik ----
    def ours(self, line):
        """Polecenie dla naszego silnika. Po nowej budowie dsf.exe włącza się nowa wersja, z tym samym autem i miejscem."""
        was = self.silnik.stan if self.silnik else None
        if self.silnik and self.silnik.old(): self.close()
        if not self.silnik:
            self.silnik = most.Silnik(); self.silnik.do(f"style {self.style}")
            if was: self.silnik.do("car {car:.0f} {body:.0f} {paint:.0f}".format(**was)); self.silnik.do("pose " + " ".join(map(str, was["pose"])))
        return self.silnik.do(line)
    def close(self):
        if self.silnik: self.silnik.close(); self.silnik = None
    def cars(self):
        s = self.ours("cars")["name"]; self.silnik.stan = self.silnik.do("where"); return dict((int(k), v) for k, v in (c.split("=", 1) for c in s.split("; ")))
    # ---- to samo auto, to samo miejsce ----
    def auto_gra(self, id, paint=0):
        self.lua("DSF.czas(1)"); self.lua(f"return DSF.auto({id}, {paint})")
        def ready():
            t = self.lua("return DSF.auto_stan()")
            if t.startswith("blad"): raise Blad(f"Gra: {t}")
            return t == "gotowe"
        wait(ready, 25, "Gra nie zmieniła auta w 25 s."); self.car = (id, self.car[1], paint)
    def auto(self, id=62, body=0, paint=0):
        s = self.ours(f"car {id} {body} {paint}"); self.auto_gra(id, int(s["paint"])); self.car = (id, body, int(s["paint"])); return s["name"]
    def wake(self):
        """Stojące auto w grze zasypia i teleport przestawia wtedy sam obraz, a fizyka zostaje w starym miejscu. Budzą je pedały: chwila gazu z hamulcem i ręcznym, potem sekunda postoju."""
        most.ask(3, struct.pack("<3fI", 1, 1, 0, 1) * 5 + struct.pack("<3fI", 0, 0, 0, 1) * 20)
        try: wait(lambda: len(most.ask(4)) >= 25 * 96, 4, "Auto w grze się nie budzi (czas stoi albo scenka?).")
        finally: most.ask(3)
    def place_gra(self, x, y, z, heading):
        """Teleport w grze tak, żeby środek masy auta trafił w podany punkt. Auto stoi, naprawione."""
        st = self.state()
        if "car" not in st: self.auto_gra(self.car[0], self.car[2]); st = self.state()
        id = int(float(st["car"])); self.lua("DSF.czas(1)")
        if id not in self.com:
            self.wake(); self.lua("DSF.czas(0)"); time.sleep(.15)   # Lua podaje początek modelu, fizyka i nasz silnik środek masy
            m, b = nums(self.state()["pose"]), self.body()["pose"]; d = [b[9 + i] - m[9 + i] for i in range(3)]; self.com[id] = [sum(m[3 * k + i] * d[i] for i in range(3)) for k in range(3)]
        cx, cy, cz = self.com[id]; h = math.radians(heading); s, c = math.sin(h), math.cos(h)
        at = f"({x - cx * c - cz * s:.4f},{y - cy + .03:.4f},{z + cx * s - cz * c:.4f},{heading:.4f})"; self.lua("DSF.czas(1)"); self.lua("return DSF.teleport" + at)
        wait(lambda: self.lua("return tostring(DSF.gotowe)") == "true", 25, "Gra nie dokończyła teleportu w 25 s.")
        for _ in range(2): self.lua("return DSF.ustaw" + at); self.wake()         # auto zachowuje prędkość przez teleport: drugi raz stoi już prosto
        wait(lambda: float(self.state().get("speed", 9)) < .03, 6, "Auto w grze nie chce stanąć w tym miejscu (spada albo się toczy).")
        off = math.dist(self.body()["pose"][9:12], (x, y, z))
        if off > 1: raise Blad(f"Auto w grze stanęło {off:.1f} m od tego miejsca.")
    def place(self, x=None, y=None, z=None, heading=None):
        """Oba auta w to samo miejsce: teleport w grze, potem nasze dokładnie tam, gdzie tamto stanęło. Bez liczb: tam, gdzie jest teraz nasze."""
        if x is None: x, y, z = self.ours("where")["pose"][9:12]; heading = self.silnik.stan["heading"]
        if y is None: y = self.ours(f"place {x} 200 {z} {heading}")["pose"][10]    # wysokość: ulica w naszym silniku
        self.place_gra(x, y, z, heading); self.same(); return self.compare_pose()
    def same(self): self.ours("pose " + " ".join(f"{v:.6f}" for v in self.body()["pose"]))
    def compare_pose(self):
        g, o = self.body()["pose"], self.ours("where")["pose"]; return {"gra": g[9:12], "nasz": o[9:12], "roznica_m": math.dist(g[9:12], o[9:12])}
    def window(self, numbers=None):
        """Miejsce z okna naszego silnika (klawisz F12 przysyła Game::state z remote.rs), zapamiętane w out/okno.txt."""
        f = os.path.join(OUT, "okno.txt")
        if numbers: os.makedirs(OUT, exist_ok=True); open(f, "w").write(numbers)
        elif not os.path.exists(f): raise Blad("Nie znam miejsca z okna: naciśnij F12 w oknie naszego silnika.")
        n = [float(x) for x in open(f).read().split(",")]; return (int(n[0]), int(n[1]), int(n[2])), (*n[15:18], math.degrees(math.atan2(n[12], n[14])))
    # ---- zdjęcia ----
    def eye(self):
        s = self.state(); m = nums(s["kamera"]); fov = math.degrees(2 * math.atan(math.tan(float(s["fov"]) / 2) * 9 / 16)); return [*m[9:12], -m[6], -m[7], -m[8], fov]
    def shoot(self, views=("obraz",), eye=None, quiet=True, name="para"):
        """Ta sama klatka z obu programów. Gra stoi w miejscu na czas zdjęć, potem wraca do poprzedniego stanu."""
        os.makedirs(OUT, exist_ok=True); bad = [v for v in views if v not in widoki.WIDOKI]
        if bad: raise Blad(f"Nieznany widok {bad[0]}. Są: {', '.join(widoki.WIDOKI)}")
        was = self.frozen(); need = ["all"] + (["nosun"] if {"otoczenie", "slonce", "cienie"} & set(views) else []) + (["even"] if {"cienie", "kolor", "oswietlenie"} & set(views) else [])
        with tempfile.TemporaryDirectory(prefix="dsf-para-") as tmp:
            pre = os.path.join(tmp, "g").replace("\\", "/"); game, ours = {}, {}
            if self.konsola: most.ask(9, konsola.zlecenie(self.lua))
            if quiet: self.lua("return DSF.cisza(true)"); time.sleep(.6)
            try:
                if eye: self.lua("DSF.czas(1)"); self.lua("return DSF.oko({:.6f},{:.6f},{:.6f},{:.7f},{:.7f},{:.7f},{:.7f})".format(*eye[:6], 2 * math.atan(math.tan(math.radians(eye[6]) / 2) * 16 / 9))); time.sleep(.8)   # gra bierze nową kamerę tylko, gdy czas płynie
                self.lua("DSF.czas(0)"); time.sleep(.3)
                if not eye: eye = self.eye()
                def scene():
                    s = max((l.split() for l in most.ask(2).decode().splitlines() if " format 113 " in l and " glebia 0 " not in l), key=lambda w: int(w[w.index("rysowan") + 1]), default=None)
                    if not s: raise Blad("Nie widzę w klatce gry przebiegu sceny (menu albo scenka?).")
                    return s[0], tuple(int(x) for x in s[3].split("x"))
                for l in need:
                    self.lua(f"return DSF.widok({LIGHTS[l]})"); time.sleep(.35)
                    for _ in range(9):                      # gra nie rysuje małych obrazów w każdej klatce, więc numer sceny się zmienia
                        n, size = scene(); most.ask(2, f"{pre}{l}\n{n}{' -1' if l == 'all' else ''}".encode())
                        if os.path.exists(f"{pre}{l}-{n}.raw") and (a := widoki.load(f"{pre}{l}-{n}.raw")).shape[1::-1] == size: break
                    else: raise Blad("Numer przebiegu sceny w grze ciągle się zmienia, spróbuj jeszcze raz.")
                    game[l] = widoki.half(a[..., :3])
                    if l == "all": alpha = a[::2, ::2, 3]; full = widoki.load(f"{pre}{l}-klatka.raw"); game["obraz"] = widoki.half(full[..., :3])
            finally:
                if self.konsola: most.ask(9)
                self.lua("DSF.widok()")
                self.lua("DSF.oko_koniec()"); self.lua("DSF.cisza(false)") if quiet else None
                if not was: self.lua("DSF.czas(1)")
            game["odl"] = np.where(alpha > 1e-4, NEAR / (alpha + FAR), 0); h, w = full.shape[:2]
            self.ours(f"style {self.style} mood={self.lua('return DSF.nastroj()')} film={0 if self.konsola else 2} frame=1"); self.ours("grain {} {}".format(*konsola.ZIARNO if self.konsola else (.5, .5))); self.same(); self.ours("eye " + " ".join(f"{v:.7f}" for v in eye)); pre = os.path.join(tmp, "n").replace("\\", "/")
            for l in need:
                self.ours(f"light {l}"); self.ours(f"shot {w}x{h} {pre}{l}"); ours[l] = widoki.half(widoki.load(f"{pre}{l}-swiatlo.raw")[..., :3])
                if l == "all": ours["obraz"] = widoki.half(widoki.load(f"{pre}{l}-klatka.raw")[..., :3]); d = widoki.load(f"{pre}{l}-glebia.raw")[::2, ::2, 0]; ours["odl"] = np.where(d > 0, .2 / np.maximum(d, 1e-9), 0)
            self.ours("light all"); self.ours("eye off")
        for c in (game, ours): c["swiatlo"] = c["all"]; c["cien"] = c.get("nosun"); c["rowne"] = c.get("even"); c["tan"] = (math.tan(math.radians(eye[6]) / 2) * w / h, math.tan(math.radians(eye[6]) / 2))
        self.last = game, ours; path = os.path.join(OUT, f"{name}.jpg"); return path, widoki.sheet(game, ours, views, path)

TESTY = {                                                  # czas -> (gaz, hamulec, kierownica, ręczny); kierownica jak z klawiatury narasta 0,09 na krok, wraca 0,18
    "prosto": (6, lambda t: (1, 0, 0, 0)), "hamowanie": (7, lambda t: (1, 0, 0, 0) if t < 4 else (0, 1, 0, 0)),
    "zakret": (6, lambda t: (1, 0, 0 if t < 2.5 else 1, 0)), "slalom": (7, lambda t: (1, 0, 0 if t < 2.5 else math.copysign(1, math.sin((t - 2.5) * 4)), 0)),
    "reczny": (6, lambda t: (1, 0, 0, 0) if t < 3 else (0, 0, 1, 1) if t < 3.8 else (1, 0, 0, 0)), "bez-gazu": (5, lambda t: (0, 0, 0, 0)),
}
def plan(name):
    if name not in TESTY: raise Blad(f"Nieznany przejazd {name}. Są: {', '.join(TESTY)}")
    seconds, f = TESTY[name]; out, stick = [], 0.
    for i in range(round(seconds / .04)):
        g, b, s, h = f(i * .04); k = .18 if stick * (s - stick) < 0 else .09; stick += max(-k, min(k, s - stick)); out.append((g, b, stick, h))
    return b"".join(struct.pack("<3fI", g, b, s, int(h)) for g, b, s, h in out), len(out)
def track(raw, early=0):
    """early=1: gra zapisuje ruch auta sprzed taktu, a my po nim. Bierzemy go więc z następnego wpisu; kierownica, gaz i kąt kół są już z tego."""
    r = np.frombuffer(raw, "<f4").reshape(-1, 24).astype(float)
    if early: r, then = r[:-1].copy(), r[1:]; c = [0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14, *range(16, 23)]; r[:, c] = then[:, c]
    return {"pos": r[:, 12:15], "z": r[:, 8:11], "y": r[:, 4:7], "vel": r[:, 16:19], "ang": r[:, 20:23], "wheel": r[:, 23] * 180 / 2048, "stick": r[:, 3], "gas": r[:, 7]}
def drive(self, name="prosto"):
    """Ten sam przejazd od tego samego miejsca w obu programach, krok po kroku co 0,04 s. Ruch i przechodnie wyłączeni."""
    raw, n = plan(name); os.makedirs(OUT, exist_ok=True); self.lua("return DSF.cisza(true)"); self.lua("DSF.czas(1)")
    try:
        wait(lambda: float(self.state().get("speed", 9)) < .03, 4, "Auto w grze się rusza, najpierw teleport."); self.same(); most.ask(3, raw + raw[-16:])
        wait(lambda: len(most.ask(4)) >= (n + 1) * 96, n * .04 * 2 + 5, "Gra nie wykonała całego przejazdu."); game = track(most.ask(4)[:(n + 1) * 96], 1); self.whole = most.ask(8)   # whole: cały stan auta z gry przed każdym taktem i po nim, po 0x1400 bajtów
    finally: most.ask(3); self.lua("DSF.cisza(false)")
    with tempfile.TemporaryDirectory(prefix="dsf-para-") as tmp:
        a, b = (os.path.join(tmp, f).replace("\\", "/") for f in ("plan", "slad")); open(a, "wb").write(raw)
        self.ours(f"drive {a} {b} {struct.unpack_from('<f', self.whole, 0x174)[0]}"); ours = track(open(b, "rb").read())
    rows = []
    for i in [*range(0, n, max(1, n // 12)), n - 1]:
        g, o = ({"kmh": np.linalg.norm(c["vel"][i]) * 3.6, "kierunek": math.degrees(math.atan2(c["z"][i][0], c["z"][i][2])), "kola": c["wheel"][i], "obrot": math.degrees(c["ang"][i] @ c["y"][i])} for c in (game, ours))
        rows.append({"t": (i + 1) * .04, "odstep_m": float(np.linalg.norm(game["pos"][i] - ours["pos"][i])), "gra": g, "nasz": o})
    self.track = game, ours; return rows
def table(rows):
    t = "   t s | odstęp m | km/h gra  nasz | kierunek gra    nasz | koła st. gra  nasz | obrót st./s gra   nasz\n"
    return t + "\n".join(f"{r['t']:6.2f} | {r['odstep_m']:8.2f} | {r['gra']['kmh']:8.1f} {r['nasz']['kmh']:5.1f} | {r['gra']['kierunek']:12.1f} {r['nasz']['kierunek']:7.1f} | {r['gra']['kola']:12.1f} {r['nasz']['kola']:5.1f} | {r['gra']['obrot']:15.1f} {r['nasz']['obrot']:6.1f}" for r in rows)
Para.drive = drive

if __name__ == "__main__":
    import sys
    p = Para()
    if sys.argv[1:2] == ["teleport"]:                      # F12 w oknie naszego silnika: prawdziwa gra w to samo miejsce, tym samym autem
        try:
            car, at = p.window(*sys.argv[2:3])
            if not most.running(): print("Włączam grę, potrwa to około minuty..."); most.enter(say=print)
            print("Teleport..."); p.auto_gra(car[0], car[2]); p.place_gra(*at); print("Gotowe.")
        except Blad as e: print(e); input("Enter zamyka to okno.")
        sys.exit()
    try:
        print(p.auto(), p.place()); print(p.shoot(sys.argv[1:] or ["obraz", "swiatlo", "cienie", "ao"]))
    finally: p.close()
