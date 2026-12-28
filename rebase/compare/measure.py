"""How close Original is to the game: every number and every comparison picture of README.md, taken again. The game must stand in the city; its car is put back afterwards.

    python measure.py places        24 places: the picture of both programs (about 4 min)
    python measure.py place NAME    one of the known places once more
    python measure.py moods         one street in every mood of the game (about 4 min)
    python measure.py console       three places with the picture of the consoles
    python measure.py drives        four drives in three cars, each twice (about 4 min)
    python measure.py gallery       the game's side of the pictures of gallery.py (out/gallery/game-*.png), at the cameras of gallery.txt
    python measure.py again [names] only our pictures once more, after a change in the engine. Without the game
    python measure.py speed         how long the card takes for a frame, both looks at every level. Only with the game closed, nothing else may use the card (about 2 min)
    python measure.py sheets        only puts together what was measured: images/*.jpg, images/driving.png; prints the tables. Without the game

Numbers go to measured.json (in the repository), pictures and tracks to out/measure (not there: they are from the game).
"""
import json, math, random, re, statistics, sys, time

import numpy as np
from PIL import Image

import views
from bridge import HERE, Problem
from pair import DRIVES, Pair

KEPT, SHOTS, IMAGES = HERE / "measured.json", HERE / "out/measure", HERE / "images"
STREET = (-320.2, None, 1947.9, 120)
KNOWN = {"downtown": STREET, "street": (-432.7, None, 2009.1, 120), "motorway": (-1706.5, None, -4090.5, 107.5), "slope": (678, None, -2776.5, 177.5), "hills": (-4264.6, None, 1248.4, 87.5), "centre": (839.3, None, 2151.6, 137.4),
         "bridge": (-3045, None, -978.7, 172.5), "hill above the bay": (-384.8, None, -94.2, 180), "harbour": (466.6, None, 3499.9, 0)}
MANY, CARS, TWICE = 24, (62, 173, 276), 2
TESTS = {"braking": "throttle, brake, reverse", "turn": "full lock, into a wall", "handbrake": "handbrake turn, into a wall", "slalom": "slalom along a wall"}


def kept(): return json.loads(KEPT.read_text("utf-8")) if KEPT.exists() else {}
def keep(part, name, value):
    d = kept(); d.setdefault(part, {})[name] = value; d[part + " on"] = time.strftime("%Y-%m-%d"); KEPT.write_text(json.dumps(d, indent=1) + "\n", "utf-8", newline="\n")
def fresh(part): d = kept(); d.pop(part, None); KEPT.write_text(json.dumps(d, indent=1) + "\n", "utf-8", newline="\n")


def photo(p, part, name):
    """Mean error of a pixel (0 the same, 1 black against white), mean brightness of ours less the game's, what the eye notices (FLIP)"""
    _, r = p.shoot(("picture",), name="measure"); game, ours = (c["picture"][..., :3] for c in p.last); bright, wrong, flip = (float(x) for x in r["picture"])
    for who, c in (("game", game), ("ours", ours)): views.save(c, SHOTS / f"{part}-{name}-{who}.png")
    mood = p.lua("return DSF.mood()"); (SHOTS / f"{part}-{name}.json").write_text(json.dumps({"eye": p.seen[0], "pose": p.seen[1], "mood": mood, "console": p.console}), "utf-8")
    keep(part, name, {"error": round(wrong, 4), "brightness": round(bright, 4), "flip": round(flip, 4)}); print(f"{part} {name}: {wrong:.4f}, brightness {bright:+.4f}, FLIP {flip:.3f}", flush=True)


def again(names):
    """Ours once more, from the same place and camera, beside the pictures of the game that were kept"""
    import tempfile
    p = Pair()
    try:
        p.ours("car 62 0 0")
        with tempfile.TemporaryDirectory(prefix="dsf-again-") as tmp:
            for f in sorted(SHOTS.glob("*.json")):
                part, name = f.stem.split("-", 1); s = json.loads(f.read_text("utf-8")); d = kept()
                if names and name not in names or name not in d.get(part, {}): continue
                game = np.asarray(Image.open(SHOTS / f"{part}-{name}-game.png").convert("RGB"), np.float32) / 255; h, w = game.shape[0] * 2, game.shape[1] * 2
                p.ours(f"style look=original mood={s['mood']} film={0 if s['console'] else 2} frame=1"); p.ours("pose " + " ".join(f"{v:.6f}" for v in s["pose"])); p.ours("air 3"); p.ours("eye " + " ".join(f"{v:.7f}" for v in s["eye"]))
                p.ours(f"shot {w}x{h} {tmp}/n"); ours = views.half(views.load(f"{tmp}/n-frame.raw")[..., :3]); views.save(ours, SHOTS / f"{part}-{name}-ours.png"); diff = np.clip(ours, 0, 1) - game
                new = {"error": round(float(abs(diff).mean()), 4), "brightness": round(float(diff.mean()), 4), "flip": round(views.seen(game, ours)[1], 4)}; print(f"{part} {name}: {d[part][name]['error']:.4f} -> {new['error']:.4f}", flush=True); keep(part, name, new)
    finally: p.close()


def tries(what, name):
    try: what(); return True
    except (Problem, OSError) as e: print(f"left out {name}: {e}", flush=True); return False


def places(p, only=()):
    """only: some of the known places once more, for example when a car of the game stood in the picture"""
    p.change_car(62)
    if only: [tries(lambda: (p.place(*KNOWN[n]), time.sleep(3), photo(p, "places", n)), n) for n in only]; return
    fresh("places")
    for name, at in KNOWN.items(): tries(lambda: (p.place(*at), time.sleep(3), photo(p, "places", name)), name)
    chance = random.Random(2011); n = 0  # always the same places, not chosen by hand
    while len(kept()["places"]) < MANY and n < 60:
        n += 1; x, z = chance.uniform(-4300, 4300), chance.uniform(-4300, 4300)
        def there():
            a = p.ours(f"road {x} {z}")["pose"][9:12]
            if math.hypot(a[0] - x, a[2] - z) > 400: raise Problem("water, no road near")
            p.place(); time.sleep(3); photo(p, "places", f"random {n}")
        tries(there, f"random {n}")


def moods(p):
    fresh("moods"); p.change_car(62); p.place(*STREET)
    names = re.findall(r'\("(\w+)", "', re.search(r"const MOODS.*?\];", (HERE.parent / "engine/src/media.rs").read_text("utf-8"), re.S)[0])  # those of the story and of the challenges, not the 74 pieces they are made of
    now = p.lua("return DSF.mood()")
    for m in names:
        if m == now: tries(lambda: photo(p, "moods", m), m); continue
        p.lua("DSF.time(1)"); p.lua(f"moodSystem.applyMood('{m}', 0)")
        try: time.sleep(9); tries(lambda: photo(p, "moods", m), m)  # the game's eye needs that long
        finally: p.lua("DSF.time(1)"); p.lua(f"moodSystem.removeMood('{m}', 0)")


def console(p):
    fresh("console"); p.change_car(62); p.console = True
    try:
        for name in ("downtown", "hills", "bridge"): tries(lambda: (p.place(*KNOWN[name]), time.sleep(3), photo(p, "console", name)), name)
    finally: p.console = False


def gallery(p):
    from gallery import PLACES, SCENES, SHOTS as TO
    TO.mkdir(parents=True, exist_ok=True); p.change_car(62)
    for name in PLACES:
        pose = [float(x) for x in SCENES[name][2].split()[1:]]; eye = [float(x) for x in SCENES[name][3].split()]
        def one(): p.place_in_game(*pose[9:12], math.degrees(math.atan2(pose[6], pose[8]))); time.sleep(4); p.shoot(("picture",), eye=eye, name="measure"); views.save(p.last[0]["picture"][..., :3], TO / f"game-{name}.png"); print("gallery", name, flush=True)
        tries(one, name)


def drives(p):
    fresh("drives")
    for car in CARS:
        called = p.change_car(car)
        for t in TESTS:
            rows = []
            for i in range(TWICE):
                def one():
                    p.place(*KNOWN["street"]); r = p.drive(*DRIVES[t]); g, o = p.track; far = np.linalg.norm(np.diff(g["pos"], axis=0), axis=1).sum()
                    apart = np.linalg.norm(g["pos"][:len(o["pos"])] - o["pos"][:len(g["pos"])], axis=1); speed = [np.linalg.norm(c["vel"], axis=1) * 3.6 for c in (g, o)]; n = min(map(len, speed))
                    rows.append({"distance": round(float(far), 1), "apart at the end": round(r[-1][1], 2), "apart, median": round(float(np.median(apart)), 2), "speed error, median": round(float(np.median(abs(speed[0][:n] - speed[1][:n]))), 2)})
                    np.savez(SHOTS / f"drive-{car}-{t}-{i}.npz", gp=g["pos"], op=o["pos"], gv=speed[0], ov=speed[1])
                tries(one, f"{car} {t}")
            if rows: keep("drives", f"{car} {t}", {"car": called, "runs": rows}); print(car, called, t, rows, flush=True)


LEVELS = ("potato", "low", "medium", "high", "ultra", "max")


def speed():
    """The street of place 1, empty, driving for 60 pictures. The better of two runs: anything else on the card only adds. Not right after the game was closed: everything came out up to 40 % slower then (2026-12-28)"""
    import os, subprocess, tempfile
    import bridge, game as program
    if program.running(): sys.exit("The game is running and uses the card: close it first.")
    with tempfile.TemporaryDirectory(prefix="dsf-speed-") as tmp:
        def run(look, quality, size, card=None):
            r = subprocess.run([str(bridge.Engine.EXE), "--shot", f"{tmp}/s.png", "--size", size, "--place", "1", "--gas", "1", "--frames", "60", "--style", f"look={look} quality={quality} dlss5=0 twice=0"], capture_output=True, text=True, encoding="utf-8", env={**os.environ, **({"DSF_GPU": card} if card else {})})
            found = re.search(r"card ([\d.]+): ", r.stdout + r.stderr)
            if r.returncode or not found: raise Problem((r.stdout + r.stderr)[-600:])
            return float(found[1])
        jobs = [("original", "original", LEVELS, "2560x1440", None), ("modern", "modern", LEVELS, "2560x1440", None), ("small original", "original", ("potato",), "1280x720", "(TM) Graphics"), ("small modern", "modern", ("potato",), "1280x720", "(TM) Graphics")]
        rounds = [{(n, q): run(look, q, size, card) for n, look, levels, size, card in jobs for q in levels} for _ in range(2)]  # the whole list twice, so both runs of one level lie a minute apart
        for n, _, levels, size, _ in jobs: keep("speed", n, {q: min(r[n, q] for r in rounds) for q in levels}); print(n, size, *(f"{q} " + "/".join(f"{r[n, q]:.2f}" for r in rounds) for q in levels), flush=True)


def sheets():
    d = kept(); show = lambda part, n, who: Image.open(SHOTS / f"{part}-{n}-{who}.png").convert("RGB")
    def rows(file, part, names, w=640):
        from gallery import GAME, signed
        h = w * 9 // 16; s = Image.new("RGB", (w * 3 + 8, (h + 4) * len(names) - 4), "white")
        for i, n in enumerate(names):
            g, o = (show(part, n, x).resize((w, h), Image.LANCZOS) for x in ("game", "ours")); a, b = (np.asarray(x, float) / 255 for x in (g, o)); grey = Image.fromarray((np.clip(.5 + (b - a).mean(2) * 2, 0, 1) * 255).astype("u1")).convert("RGB")
            nice = n if part == "moods" else "chosen by chance" if n.startswith("random") else n.capitalize()
            for k, (img, t) in enumerate(((g, GAME + " · " + nice), (o, "Original"), (grey, f"difference x2, mean {d[part][n]['error']:.3f}"))): s.paste(signed(img, t) if k != 2 else signed(img, t).convert("RGB"), (k * (w + 4), i * (h + 4)))
        s.save(IMAGES / file, quality=88, optimize=True, progressive=True, comment=b"ReDSF"); print(file, s.size)
    if "places" in d: worst = sorted(d["places"], key=lambda n: -d["places"][n]["error"]); rows("places.jpg", "places", [n for n in ("downtown", "centre", "hills", "bridge", "harbour") if n in d["places"]]); rows("worst.jpg", "places", worst[:3]); chance = [n for n in d["places"] if n.startswith("random") and n not in worst[:3]]; rows("tour.jpg", "places", chance[:5])
    if "moods" in d: m = sorted(d["moods"], key=lambda n: d["moods"][n]["error"]); rows("moods.jpg", "moods", m[::max(1, len(m) // 6)][:6])
    if "console" in d: rows("console.jpg", "console", list(d["console"]))
    if "drives" in d: charts(d["drives"])
    for part in ("places", "moods", "console"):
        if part in d: e = [v["error"] for v in d[part].values()]; f = [v["flip"] for v in d[part].values()]; b = [abs(v["brightness"]) for v in d[part].values()]; print(f"{part}: {len(e)}, error {min(e):.3f} to {max(e):.3f}, median {statistics.median(e):.3f}; FLIP median {statistics.median(f):.3f}, worst {max(f):.3f}; brightness at most {max(b):.4f}; worst {max(d[part], key=lambda n: d[part][n]['error'])}")
    for n, v in d.get("drives", {}).items(): print(n, v["car"], *(f"{r['distance']:.0f} m, end {r['apart at the end']:.2f}, median {r['apart, median']:.2f}, speed {r['speed error, median']:.2f} km/h |" for r in v["runs"]))


def charts(d):
    """Speed and path of the first car, and for every car how far apart both are at each moment"""
    import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt
    plt.rcParams.update({"font.family": "Segoe UI", "font.size": 10, "axes.spines.top": False, "axes.spines.right": False, "axes.grid": True, "grid.alpha": .25}); f, ax = plt.subplots(3, len(TESTS), figsize=(15.2, 9.6), constrained_layout=True); colours = dict(zip(CARS, ("#e07a10", "#2a6fb0", "#3a8f55")))
    for k, (t, title) in enumerate(TESTS.items()):
        file = SHOTS / f"drive-{CARS[0]}-{t}-0.npz"
        if file.exists():
            r = np.load(file); g, o = r["gp"], r["op"]; v = g[min(40, len(g) - 1)] - g[0]; v = v[[0, 2]] / np.linalg.norm(v[[0, 2]]); path = lambda q: ((q[:, [0, 2]] - g[0, [0, 2]]) @ v, (q[:, [0, 2]] - g[0, [0, 2]]) @ [v[1], -v[0]])
            for q, s, c, w, l in ((g, r["gv"], "#1c1a1e", 3.6, "game"), (o, r["ov"], colours[CARS[0]], 1.6, "ReDSF")): ax[0, k].plot(np.arange(len(s)) * .04, s, c=c, lw=w, label=l); ax[1, k].plot(*path(q), c=c, lw=w)
        for car in CARS:
            file = SHOTS / f"drive-{car}-{t}-0.npz"
            if file.exists(): r = np.load(file); n = min(len(r["gp"]), len(r["op"])); ax[2, k].plot(np.arange(n) * .04, np.linalg.norm(r["gp"][:n] - r["op"][:n], axis=1), c=colours[car], lw=1.8, label=d.get(f"{car} {t}", {}).get("car", str(car)))
        ax[0, k].set_title(title, fontweight="bold"); ax[0, k].set_xlabel("time [s]"); ax[1, k].set_xlabel("along the street [m]"); ax[2, k].set_xlabel("time [s]"); ax[2, k].set_ylim(bottom=0)
    for i, l in enumerate(("speed [km/h]", "sideways [m]", "apart [m]")): ax[i, 0].set_ylabel(l)
    ax[0, 0].legend(frameon=False); ax[2, 0].legend(frameon=False); f.savefig(IMAGES / "driving.png", dpi=100); print("driving.png")


if __name__ == "__main__":
    want = sys.argv[1:]
    if want[:1] == ["again"]: again(want[1:]); sys.exit()
    jobs = {"places": places, "moods": moods, "console": console, "drives": drives, "gallery": gallery}
    if want == ["speed"]: speed(); sys.exit()
    if want[:1] == ["place"] and want[1:] and all(n in KNOWN for n in want[1:]): names = want[1:]; jobs["place"] = lambda p: places(p, names); want = ["place"]
    if not want or any(w not in (*jobs, "sheets") for w in want): sys.exit(__doc__)
    SHOTS.mkdir(parents=True, exist_ok=True)
    if work := [w for w in want if w != "sheets"]:
        p = Pair()
        try: p.body()
        except Problem: p.change_car()  # after pair.py shift the player still flies
        st = p.state(); was = p.body()["pose"]; car = int(float(st["car"])); start = time.time()
        try:
            p.traffic(False, False, False); time.sleep(2)  # what drives there already would stand in the picture
            for w in work: jobs[w](p)
        finally:
            try: p.change_car(car); p.place_in_game(*was[9:12], math.degrees(math.atan2(was[6], was[8])))
            except (Problem, OSError) as e: print("the car could not be put back:", e)
            p.traffic(True, True); p.close(); print(f"{time.time() - start:.0f} s")
    if "sheets" in want: sheets()
