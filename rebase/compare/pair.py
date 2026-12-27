"""The game and our engine at the same place: car, teleport, photos, views, driving. mcp_server.py uses it.

On its own: python pair.py [views], or python pair.py teleport [numbers] (F12 in our window calls this one).
"""
import math, os, struct, sys, tempfile, time

import numpy as np

import bridge, console, views
import game as program
from bridge import HERE, Problem
from paths import REBASE

OUT = HERE / "out"
MOODS = REBASE / "missions/out/bytecode/ScriptsLuaScripts/168.luac"  # the game's moods.lua, unpacked by missions/scripts.py
SUN = "directionalLightColour=vec.vector(0,0,0,1),specularLightColour=vec.vector(0,0,0,1),vehSpecularLightColour=vec.vector(0,0,0,1)"
LIGHTS = {"all": "", "nosun": "{" + SUN + "}", "even": "{" + SUN + ",ambientColourLowerBound=vec.vector(1,1,1,1),ambientColourUpperBound=vec.vector(1,1,1,1),fogFarValue=0}"}
NEAR, FAR = 1.0693, 5e-5  # alpha of the game's 16F picture = NEAR / distance - FAR; fitted to our depth, 7-160 m
STEP = 96  # bytes of one entry of a track


def lines(t): return dict(l.split(" ", 1) for l in t.splitlines() if " " in l)
def nums(t): return [float(x) for x in t.split()]
def lua_bool(x): return "nil" if x is None else str(bool(x)).lower()
def wait(what, seconds, why):
    end = time.time() + seconds
    while True:
        r = what()
        if r: return r
        if time.time() > end: raise Problem(why)
        time.sleep(.1)


# time -> (throttle, brake, steering wheel, handbrake); the wheel grows by 0.09 a step as on the keyboard and goes back by 0.18
DRIVES = {
    "straight": (6, lambda t: (1, 0, 0, 0)),
    "braking": (7, lambda t: (1, 0, 0, 0) if t < 4 else (0, 1, 0, 0)),
    "turn": (6, lambda t: (1, 0, 0 if t < 2.5 else 1, 0)),
    "slalom": (7, lambda t: (1, 0, 0 if t < 2.5 else math.copysign(1, math.sin((t - 2.5) * 4)), 0)),
    "handbrake": (6, lambda t: (1, 0, 0, 0) if t < 3 else (0, 0, 1, 1) if t < 3.8 else (1, 0, 0, 0)),
    "coasting": (5, lambda t: (0, 0, 0, 0)),
}


def plan(seconds, f):
    out, stick = [], 0.
    for i in range(round(seconds / .04)):
        g, b, s, h = f(i * .04); k = .18 if stick * (s - stick) < 0 else .09; stick += max(-k, min(k, s - stick)); out.append(struct.pack("<3fI", g, b, stick, int(h)))
    return b"".join(out), len(out)


def track(raw, early=False):
    """early: the game writes the motion of the car from before the step, we from after it, so it comes from the next entry. Steering, throttle and angle of the wheels are already from this one"""
    r = np.frombuffer(raw, "<f4").reshape(-1, STEP // 4).astype(float)
    if early: r, then = r[:-1].copy(), r[1:]; c = [0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14, *range(16, 23)]; r[:, c] = then[:, c]
    return {"pos": r[:, 12:15], "z": r[:, 8:11], "y": r[:, 4:7], "vel": r[:, 16:19], "ang": r[:, 20:23], "wheel": r[:, 23] * 180 / 2048, "stick": r[:, 3], "gas": r[:, 7]}


def table(rows):
    """Rows of Pair.drive as text; every pair of numbers is game, ours"""
    out = ["   t s |  apart m |      km/h       |     heading     |   wheels deg    |   turning deg/s"]
    for t, apart, game, ours in rows: out.append(f"{t:6.2f} | {apart:8.2f} | " + " | ".join(f"{a:7.1f} {b:7.1f}" for a, b in zip(game, ours)))
    return "\n".join(out)


class Pair:
    def __init__(self): self.engine = None; self.com = {}; self.car = (62, 0, 0); self.style = "look=original"; self.console = False; self.dll = None

    # ---- the game ----
    def lua(self, t):
        """A command from game.lua. A newer library of the bridge, a newer game.lua and the moods are sent on their own, without restarting the game"""
        dll = os.path.getmtime(HERE / "bin/dsf_bridge.dll")
        if self.dll != dll: bridge.attach(5); self.dll = dll
        version = str(int(os.path.getmtime(HERE / "game.lua")))
        if bridge.lua("return tostring(rawget(_G, 'DSF') and DSF.version)") != version:
            bridge.lua((HERE / "game.lua").read_text("utf-8"))
            if not MOODS.exists(): raise Problem("The game's moods are missing: run python rebase/missions/scripts.py.")
            bridge.ask(bridge.LUA, MOODS.read_bytes()); bridge.lua("DSF.moods = rawget(_G, 'moodList') rawset(_G, 'moodList', nil)")
            bridge.lua(f"DSF.version = '{version}'")
        return bridge.lua(t)

    def body(self):
        """The physical body of the player's car: axes x, y, z, centre of mass, speed, rotation, steering"""
        r = struct.unpack("<24f", bridge.ask(bridge.BODY)); return {"pose": [*r[0:3], *r[4:7], *r[8:11], *r[12:15]], "vel": r[16:19], "ang": r[20:23], "steer": r[23]}
    def state(self): return lines(self.lua("return DSF.state()"))
    def frozen(self): return float(self.state().get("time", "1")) == 0
    def still(self, speed=.03): return float(self.state().get("speed", 9)) < speed
    def traffic(self, cars=None, pedestrians=None, pursuits=None):
        if pursuits is not None: self.lua(f"return DSF.pursuits({lua_bool(pursuits)})")
        return self.lua(f"return DSF.traffic({lua_bool(cars)}, {lua_bool(pedestrians)})")

    # ---- our engine ----
    def ours(self, line):
        """A command for our engine. When ReDSF.exe has been built again the new version is started, with the same car and place"""
        was = self.engine.state if self.engine else None
        if self.engine and self.engine.old(): self.close()
        if not self.engine:
            self.engine = bridge.Engine(); self.engine.do(f"style {self.style}")
            if was: self.engine.do("car {car:.0f} {body:.0f} {paint:.0f}".format(**was)); self.engine.do("pose " + " ".join(map(str, was["pose"])))
        return self.engine.do(line)
    def close(self):
        if self.engine: self.engine.close(); self.engine = None
    def cars(self):
        s = self.ours("cars")["name"]; self.engine.do("where"); return {int(k): v for k, v in (c.split("=", 1) for c in s.split("; "))}

    # ---- the same car, the same place ----
    def car_in_game(self, id, paint=0):
        self.lua("DSF.time(1)"); self.lua(f"return DSF.change_car({id}, {paint})")
        def ready():
            t = self.lua("return DSF.car_progress()")
            if t.startswith("error"): raise Problem(f"The game: {t}")
            return t == "ready"
        wait(ready, 25, "The game did not change the car in 25 s."); self.car = (id, self.car[1], paint)
    def change_car(self, id=62, body=0, paint=0):
        s = self.ours(f"car {id} {body} {paint}"); self.car_in_game(id, int(s["paint"])); self.car = (id, body, int(s["paint"])); return s["name"]
    def wake(self):
        """A standing car falls asleep in the game: a teleport then moves only its picture and the physics stays where it was. The pedals wake it: a moment of throttle with both brakes, then a second of standing"""
        bridge.ask(bridge.PLAN, struct.pack("<3fI", 1, 1, 0, 1) * 5 + struct.pack("<3fI", 0, 0, 0, 1) * 20)
        try: wait(lambda: len(bridge.ask(bridge.TRACK)) >= 25 * STEP, 4, "The car in the game does not wake up (time stands still, or a cutscene?).")
        finally: bridge.ask(bridge.PLAN)
    def place_in_game(self, x, y, z, heading):
        """A teleport in the game that puts the centre of mass of the car at the given point. The car stands still, repaired"""
        st = self.state()
        if "car" not in st: self.car_in_game(self.car[0], self.car[2]); st = self.state()
        id = int(float(st["car"])); self.lua("DSF.time(1)")
        if id not in self.com:
            self.wake(); self.lua("DSF.time(0)"); time.sleep(.15)  # Lua gives the origin of the model, physics and our engine the centre of mass
            m, b = nums(self.state()["pose"]), self.body()["pose"]; d = [b[9 + i] - m[9 + i] for i in range(3)]; self.com[id] = [sum(m[3 * k + i] * d[i] for i in range(3)) for k in range(3)]
        cx, cy, cz = self.com[id]; h = math.radians(heading); s, c = math.sin(h), math.cos(h)
        at = f"({x - cx * c - cz * s:.4f},{y - cy + .03:.4f},{z + cx * s - cz * c:.4f},{heading:.4f})"; self.lua("DSF.time(1)"); self.lua("return DSF.teleport" + at)
        wait(lambda: self.lua("return tostring(DSF.arrived)") == "true", 25, "The game did not finish the teleport in 25 s.")
        for _ in range(2): self.lua("return DSF.put" + at); self.wake()  # the car keeps its speed through a teleport: the second time it stands straight
        wait(self.still, 6, "The car in the game does not want to stand at this place (it falls or rolls).")
        off = math.dist(self.body()["pose"][9:12], (x, y, z))
        if off > 1: raise Problem(f"The car in the game stopped {off:.1f} m from this place.")
    def place(self, x=None, y=None, z=None, heading=None):
        """Both cars at the same place: a teleport in the game, then ours exactly where that one stopped. Without numbers: where ours is now. Returns the two centres of mass"""
        if x is None: x, y, z = self.ours("where")["pose"][9:12]; heading = self.engine.state["heading"]
        if y is None: y = self.ours(f"place {x} 200 {z} {heading}")["pose"][10]  # height: the street in our engine
        self.place_in_game(x, y, z, heading); self.same(); return self.body()["pose"][9:12], self.ours("where")["pose"][9:12]
    def same(self): self.ours("pose " + " ".join(f"{v:.6f}" for v in self.body()["pose"]))
    def window(self, numbers=None):
        """The place from the window of our engine (F12 sends Game::state of remote.rs), remembered in out/window.txt"""
        f = OUT / "window.txt"
        if numbers: OUT.mkdir(exist_ok=True); f.write_text(numbers)
        elif not f.exists(): raise Problem("The place from the window is not known: press F12 in the window of our engine.")
        n = [float(x) for x in f.read_text().split(",")]; return (int(n[0]), int(n[1]), int(n[2])), (*n[15:18], math.degrees(math.atan2(n[12], n[14])))

    # ---- photos ----
    def eye(self):
        s = self.state(); m = nums(s["camera"]); fov = math.degrees(2 * math.atan(math.tan(float(s["fov"]) / 2) * 9 / 16)); return [*m[9:12], -m[6], -m[7], -m[8], fov]
    @staticmethod
    def scene():
        """The pass that draws the scene: the 16F one with depth and the most draws. Returns its number and size"""
        found = max((l.split() for l in bridge.ask(bridge.PICTURE).decode().splitlines() if " format 113 " in l and " depth 0 " not in l), key=lambda w: int(w[w.index("draws") + 1]), default=None)
        if not found: raise Problem("The frame of the game has no pass with the scene (menu or a cutscene?).")
        return found[0], tuple(int(x) for x in found[3].split("x"))
    def shoot(self, names=("picture",), eye=None, quiet=True, name="pair"):
        """The same frame from both programs. The game stands still for the photos, then everything is as before"""
        if bad := [v for v in names if v not in views.VIEWS]: raise Problem(f"Unknown view {bad[0]}. There are: {', '.join(views.VIEWS)}")
        OUT.mkdir(exist_ok=True); was = self.frozen()
        need = ["all"] + ["nosun"] * bool({"ambient", "sun", "shadows"} & set(names)) + ["even"] * bool({"shadows", "colour", "lighting"} & set(names))
        with tempfile.TemporaryDirectory(prefix="dsf-pair-") as tmp:
            pre = f"{tmp}/g".replace("\\", "/"); game, ours = {}, {}
            if self.console: bridge.ask(bridge.CONSOLE, console.job(self.lua))
            if quiet: self.lua("return DSF.quiet(true)"); time.sleep(.6)
            try:
                if eye: self.lua("DSF.time(1)"); self.lua("return DSF.eye({:.6f},{:.6f},{:.6f},{:.7f},{:.7f},{:.7f},{:.7f})".format(*eye[:6], 2 * math.atan(math.tan(math.radians(eye[6]) / 2) * 16 / 9))); time.sleep(.8)  # the game takes a new camera only while time runs
                self.lua("DSF.time(0)"); time.sleep(.3)
                if not eye: eye = self.eye()
                for l in need:
                    self.lua(f"return DSF.view({LIGHTS[l]})"); time.sleep(.35)
                    for _ in range(9):  # the game does not draw its small pictures in every frame, so the number of the scene changes
                        n, size = self.scene(); bridge.ask(bridge.PICTURE, f"{pre}{l}\n{n}{' -1' if l == 'all' else ''}".encode())
                        if os.path.exists(f"{pre}{l}-{n}.raw") and (a := views.load(f"{pre}{l}-{n}.raw")).shape[1::-1] == size: break
                    else: raise Problem("The number of the scene's pass in the game keeps changing, try once more.")
                    game[l] = views.half(a[..., :3])
                    if l == "all": alpha = a[::2, ::2, 3]; full = views.load(f"{pre}{l}-frame.raw"); game["picture"] = views.half(full[..., :3])
            finally:
                if self.console: bridge.ask(bridge.CONSOLE)
                self.lua("DSF.view()"); self.lua("DSF.eye_off()")
                if quiet: self.lua("DSF.quiet(false)")
                if not was: self.lua("DSF.time(1)")
            game["dist"] = np.where(alpha > 1e-4, NEAR / (alpha + FAR), 0); h, w = full.shape[:2]
            self.ours(f"style {self.style} mood={self.lua('return DSF.mood()')} film={0 if self.console else 2} frame=1")
            self.ours("grain {} {}".format(*console.GRAIN if self.console else (.5, .5))); self.same(); self.ours("eye " + " ".join(f"{v:.7f}" for v in eye)); pre = f"{tmp}/n".replace("\\", "/")
            for l in need:
                self.ours(f"light {l}"); self.ours(f"shot {w}x{h} {pre}{l}"); ours[l] = views.half(views.load(f"{pre}{l}-light.raw")[..., :3])
                if l == "all": ours["picture"] = views.half(views.load(f"{pre}{l}-frame.raw")[..., :3]); d = views.load(f"{pre}{l}-depth.raw")[::2, ::2, 0]; ours["dist"] = np.where(d > 0, .2 / np.maximum(d, 1e-9), 0)
            self.ours("light all"); self.ours("eye off")
        up = math.tan(math.radians(eye[6]) / 2)
        for c in (game, ours): c["light"] = c["all"]; c["tan"] = (up * w / h, up)
        self.last = game, ours; path = OUT / f"{name}.jpg"; return path, views.sheet(game, ours, names, path)

    # ---- driving ----
    def drive(self, seconds, f):
        """The same drive from the same place in both programs, step by step every 0.04 s, with traffic and pedestrians off.
        Rows: (time, metres apart, game, ours), where game and ours are (km/h, heading, angle of the wheels, turning per second)"""
        raw, n = plan(seconds, f); OUT.mkdir(exist_ok=True); self.lua("return DSF.quiet(true)"); self.lua("DSF.time(1)")
        try:
            wait(self.still, 4, "The car in the game is moving, teleport first."); self.same(); bridge.ask(bridge.PLAN, raw + raw[-16:])
            wait(lambda: len(bridge.ask(bridge.TRACK)) >= (n + 1) * STEP, n * .04 * 2 + 5, "The game did not finish the whole drive.")
            game = track(bridge.ask(bridge.TRACK)[:(n + 1) * STEP], early=True); self.whole = bridge.ask(bridge.WHOLE)  # the whole body before each step and after it, 0x1400 bytes each
        finally: bridge.ask(bridge.PLAN); self.lua("DSF.quiet(false)")
        with tempfile.TemporaryDirectory(prefix="dsf-pair-") as tmp:
            a, b = (f"{tmp}/{x}".replace("\\", "/") for x in ("plan", "track"))
            with open(a, "wb") as o: o.write(raw)
            self.ours(f"drive {a} {b} {struct.unpack_from('<f', self.whole, 0x174)[0]}")
            with open(b, "rb") as o: ours = track(o.read())
        self.track = game, ours
        at = lambda c, i: (np.linalg.norm(c["vel"][i]) * 3.6, math.degrees(math.atan2(c["z"][i][0], c["z"][i][2])), c["wheel"][i], math.degrees(c["ang"][i] @ c["y"][i]))
        return [((i + 1) * .04, float(np.linalg.norm(game["pos"][i] - ours["pos"][i])), at(game, i), at(ours, i)) for i in [*range(0, n, max(1, n // 12)), n - 1]]


if __name__ == "__main__":
    p = Pair()
    if sys.argv[1:2] == ["teleport"]:  # F12 in the window of our engine: the real game at the same place, in the same car
        try:
            car, at = p.window(*sys.argv[2:3])
            if not program.running(): print("Starting the game, this takes about a minute..."); bridge.enter(say=print)
            print("Teleport..."); p.car_in_game(car[0], car[2]); p.place_in_game(*at); print("Done.")
        except Problem as e: print(e); input("Enter closes this window.")
        sys.exit()
    try: print(p.change_car(), p.place()); print(p.shoot(sys.argv[1:] or ["picture", "light", "shadows", "ao"]))
    finally: p.close()
