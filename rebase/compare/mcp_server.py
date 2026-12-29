"""MCP server dsf-pair: the real game and our engine side by side. Teleport, the same car, photos, debug views, driving."""
import json, math, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
import paths  # noqa: F401
import both, bridge, game, pair, views
from bridge import Problem
from stdio_mcp import BOOLEAN, INTEGER, NUMBER, STRING, Picture, Server, list_of, one_of, text

server = Server("dsf-pair", "The original game and our engine side by side: starts the game, the same car and place in both, pictures, drives, Lua inside the game. The mods must be off."); P = both.Both()
def f(v, n=2): return " ".join(f"{x:.{n}f}" for x in v)


@server.tool("Is the game running, and where both cars stand.")
def state():
    if not game.running(): out = ["Game: not running (tool start_game)."]
    else:
        try:
            s = P.state(); where = f"car {s['car']}, centre of mass {f(P.body()['pose'][9:12])}, heading {s['heading'][:6]}, speed {s['speed'][:5]} m/s" if "car" in s else "Shift above the map, the player has no car"
            out = [f"Game: {where}; mood {P.lua('return DSF.mood()')}; {P.traffic()}"]
        except Problem as e: out = [f"Game: running, but: {e}"]
    if P.engine: s = P.ours("where"); out.append(f"Our engine: {s['name']} (car {s['car']:.0f}, body {s['body']:.0f}, paint {s['paint']:.0f}), centre of mass {f(s['pose'][9:12])}, heading {s['heading']:.1f}; style {P.style}")
    else: out.append("Our engine: starts on its own with the first command.")
    return "\n".join(out)


@server.tool("Copies the saves, starts the game and enters the city past the menu, without the keyboard (about 1 min).", _read=False)
def start_game():
    log = []; note = bridge.enter(say=log.append); return "\n".join([note, *log, "The game is in the city."])


@server.tool("Closes the game.", _read=False)
def stop_game(): return game.stop()


@server.tool("List of the cars: number and name.", name=text("a part of the name"))
def cars(name=""): return "\n".join(f"{k} {v}" for k, v in P.cars().items() if name.lower() in v.lower()) or "None."


@server.tool("The same car in the game and in our engine.", _read=False, car=text("number or a part of the name"), body={**INTEGER, "description": "version of the body, only in our engine"}, paint=INTEGER)
def car(car, body=0, paint=0):
    if not str(car).isdigit():
        hits = {k: v for k, v in P.cars().items() if str(car).lower() in v.lower()}; exact = [k for k, v in hits.items() if v.lower() == str(car).lower()]
        if len(exact) != 1 and len(hits) != 1: raise Problem("several cars fit: " + "; ".join(f"{k} {v}" for k, v in hits.items()) if hits else f"no car \"{car}\". The tool cars shows the list.")
        car = (exact or list(hits))[0]
    P.ours("where"); return f"Both programs: {P.change_car(int(car), int(body), int(paint))} (id {car})."


@server.tool("Both cars at the same place, repaired and standing. Without numbers: the game goes where our car stands.", _read=False, x=NUMBER, z=NUMBER, heading={**NUMBER, "description": "degrees, forward = (sin, cos)"},
             y={**NUMBER, "description": "height; without it the highest street at this point"}, from_window={**BOOLEAN, "description": "place and car from the window of our engine, remembered with F12"})
def teleport(x=None, z=None, heading=None, y=None, from_window=False):
    if from_window: car, (x, y, z, heading) = P.window(); P.change_car(*car)
    elif (x is None) != (z is None): raise Problem("give x and z together, or none of them.")
    elif x is not None and heading is None: heading = 0
    a, b = P.place(x, y, z, heading); return f"Game: {f(a, 3)}\nOur engine: {f(b, 3)}\nDifference: {math.dist(a, b) * 1000:.2f} mm"


@server.tool("The same frame from the game and from our engine, a row for each view: game, ours, difference. Views: " + "; ".join(f"{k} ({v[0]})" for k, v in views.VIEWS.items()) + ".", _read=False,
             show=list_of(one_of(*views.VIEWS)), camera=list_of(NUMBER, "from x y z, direction x y z, vertical field of view in degrees; without it the camera of the game"),
             style=text("look of our engine, for example look=original or look=modern; stays for the next photos"), name=text("name of the file in compare/out"),
             console={**BOOLEAN, "description": "the console picture (colour table, grain, frame) in both programs; in the game the bridge puts it in only for the time of the photo"})
def photos(show=("picture",), camera=None, style=None, name="pair", console=False):
    if not str(name).replace("-", "").replace("_", "").isalnum(): raise Problem("name of the file: letters, digits, - and _.")
    if camera and len(camera) != 7: raise Problem("camera: 7 numbers (from x y z, direction x y z, vertical field of view in degrees).")
    P.console = bool(console); P.style = style or P.style; path, numbers = P.shoot(tuple(show), camera, name=name)
    return [Picture(path), "\n".join([str(path), "Difference ours - game (0-1):", *(f"{k}: mean {mean:+.4f}, error {error:.4f}, noticed by the eye (FLIP) {eye:.4f}" for k, (mean, error, eye) in numbers.items())])]


@server.tool("The same throttle, brake and steering in both programs, compared about every 0.5 s. Teleport first.", _read=False, test=one_of(*pair.DRIVES),
             plan=list_of(list_of(NUMBER), "your own drive: parts [seconds, throttle 0-1, brake 0-1, steering wheel -1..1, handbrake 0/1]"))
def drive(test="straight", plan=None):
    if test not in pair.DRIVES: raise Problem(f"no drive {test}. There are: {', '.join(pair.DRIVES)}")
    if not plan: return pair.table(P.drive(*pair.DRIVES[test]))
    ends, t = [], 0.
    for part in plan:
        if len(part) != 5 or not 0 < part[0] <= 30: raise Problem("a part of the plan: [seconds up to 30, throttle, brake, steering wheel, handbrake].")
        t += part[0]; ends.append((t, tuple(part[1:])))
    if t > 60: raise Problem("a plan may take at most 60 s.")
    return pair.table(P.drive(t, lambda s: next((v for e, v in ends if s < e - 1e-9), ends[-1][1])))


@server.tool("Turns cars on the streets, pedestrians and police pursuits on or off in the game (pursuits are off by default).", _read=False, cars=BOOLEAN, pedestrians=BOOLEAN, pursuits=BOOLEAN)
def traffic(cars=None, pedestrians=None, pursuits=None): return P.traffic(cars, pedestrians, pursuits)


@server.tool("One script (compare/plays, or a file) played by the original and by ReDSF: where the two part, what the original did and when, its sounds. Starts the game if needed. First choice for a question of behaviour.", _read=False, script=text("part of the name, or a path"),
             fast={**NUMBER, "description": "times real time, 5 without it; 0 = the game's own clock; 2 or less with traffic"}, again={**BOOLEAN, "description": "the kept recording of the original, without the game"}, events={**BOOLEAN, "description": "every sound, not only the first of each"})
def play(script, fast=5, again=False, events=False): return "\n".join(both.one(P, f, fast, 1, again, every=events, say=lambda t: None) for f in both.files([script]))


@server.tool("Remembers the situation of the running game (car, place, speed, traffic, mood) or takes the game back to it in about a second, without a new start.", _read=False, do=one_of("save", "back", "list"), name=text("name of the situation"))
def situation(do="back", name="last"):
    if do == "list": return "\n".join(sorted(p.stem for p in both.KEPT.glob("*.json"))) or "None."
    if not str(name).replace("-", "").replace("_", "").isalnum(): raise Problem("name of the situation: letters, digits, - and _.")
    P.lua("return ''"); s = P.remember(name) if do == "save" else P.back(name); return f"{do} {name}: car {s['car']} at {f(s['pose'][9:12])}, {s['traffic']}"


@server.tool("How fast time runs in the original: 5 = five times as fast, 0.2 = slowly, 0 = its own clock again.", _read=False, fast=NUMBER)
def pace(fast=0): P.lua("return ''"); P.clock(max(0, min(fast, both.NOW)), 0); return "The game's own clock." if not fast else f"{fast:g} times real time."


@server.tool("A command straight to our engine, described in rebase/engine/src/remote.rs.", _read=False, command=STRING)
def engine(command): return json.dumps(P.ours(command), ensure_ascii=False)


@server.tool("Lua code run in the running game; returns the value of return. The game's own scripts, readable: rebase/missions/out/lua (tool find of dsf-code searches them).", _read=False, code=STRING)
def lua(code): return P.lua(code)


if __name__ == "__main__":
    try: server.run()
    finally: P.close()
