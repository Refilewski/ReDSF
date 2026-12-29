"""The camera of the game's cutscenes, the running game against our engine (docs/film.md, "The game's cutscenes").

python scenes.py 66 36 60      plays each scene in the game (real time, the game in the city, the player's hands off), writes what the camera did and compares
python scenes.py --again 66    compares the last recording again, without the game
"""
import json, math, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE))
import bridge

OUT = HERE / "out"; STEP = 0.005
START = """
DSF_SCENE = {log = {}, done = false} local L = DSF_SCENE
local name for k, v in pairs(CutsceneDirectory) do if v == %d then name = k end end
if not name then return "no such scene" end
local function row(a) return string.format("%%.4f %%.4f %%.4f", a.x, a.y, a.z) end
addUserUpdateFunction("dsf_scene", function()
  if not Cutscene.IsPlaying() or #L.log > 60000 then return end
  local ok, m = pcall(Cutscene.GetMatrix) if not ok then L.bad = tostring(m) return end
  L.log[#L.log + 1] = string.format("%%.5f ", Cutscene.GetLastTime()) .. row(m[0]) .. " " .. row(m[1]) .. " " .. row(m[2]) .. " " .. row(m[3])
end, 1)
local ok, e = pcall(engineCutscene.triggerCutscene, name, nil, function() L.done = true removeUserUpdateFunction("dsf_scene") end)
return ok and "ok" or tostring(e)
"""


def play(n, long):
    said = bridge.lua(START % n)
    if said != "ok": raise SystemExit(f"scene {n}: {said}")
    end = time.time() + long + 40
    while bridge.lua("return tostring(DSF_SCENE.done)") != "true":
        if time.time() > end: bridge.lua("removeUserUpdateFunction('dsf_scene') return 'ok'"); raise SystemExit(f"scene {n} does not end")
        time.sleep(1)
    many = int(bridge.lua("return tostring(#DSF_SCENE.log)")); rows = []
    for a in range(1, many + 1, 200): rows += bridge.lua(f'return table.concat(DSF_SCENE.log, "\\n", {a}, {min(a + 199, many)})').splitlines()
    return [[float(x) for x in r.split()] for r in rows]


def ours(n):
    t = subprocess.run([bridge.Engine.EXE, "--scenes", str(n), "--every", str(STEP)], capture_output=True, text=True, encoding="utf-8")
    if t.returncode: raise SystemExit(t.stdout + t.stderr)
    l = [x.split() for x in t.stdout.splitlines()]; cuts = [tuple(float(y) for y in x[2].split("-")) for x in l if x[0] == "camera"]
    return float(l[0][0]), [[float(y) for y in x[1:]] for x in l if x[0] == "eye"], cuts


def median(v): return sorted(v)[len(v) // 2]


def compare(rows, eyes, cuts, late):
    """late: seconds by which the clock of the game's script runs behind its picture. Moments beside a cut, before the scene has begun and those for which the game gives no camera (all noughts, some pictures after a cut) are left out"""
    o = []; seen = set()
    for r in rows:
        t = r[0] + late
        if r[0] <= 0 or r[10:13] == [0, 0, 0] or r[0] in seen or min(abs(t - c) for cut in cuts for c in cut) < 0.05: continue
        seen.add(r[0]); k = t / STEP; i = int(k)
        if i + 1 >= len(eyes): continue
        a, b, f = eyes[i], eyes[i + 1], k - int(k); e = [x + (y - x) * f for x, y in zip(a, b)]; at, look = r[10:13], r[7:10]
        side = max(-1, min(1, sum(x * y for x, y in zip(look, e[4:7])) / math.sqrt(sum(x * x for x in look) * sum(x * x for x in e[4:7]))))
        o.append((r[0], math.dist(at, e[1:4]), math.degrees(math.acos(side)), math.degrees(math.asin(max(-1, min(1, r[2])))), math.degrees(e[8])))
    if len(o) < 100: raise SystemExit(f"only {len(o)} moments to compare: that is no test")
    return o


def report(n, rows):
    long, eyes, cuts = ours(n); late = min((x / 1000 for x in range(-50, 51, 2)), key=lambda l: median([x[1] for x in compare(rows, eyes, cuts, l)])); o = compare(rows, eyes, cuts, late)
    print(f"scene {n}: {len(o)} moments, clock {late * 1000:+.0f} ms; place: middle {median([x[1] for x in o]):.4f} m, worst {max(x[1] for x in o):.3f}; direction: middle {median([x[2] for x in o]):.4f} deg, worst {max(x[2] for x in o):.3f}")
    for a, b in cuts:
        q = [x for x in o if a <= x[0] < b]
        if q: print(f"  {a:6.2f}-{b:6.2f} s: {len(q):4} moments, {median([x[1] for x in q]):.4f} m (worst {max(x[1] for x in q):.3f}), {median([x[2] for x in q]):.4f} deg (worst {max(x[2] for x in q):.3f})")


if __name__ == "__main__":
    a = sys.argv[1:]; again = "--again" in a; a = [int(x) for x in a if x != "--again"]
    if not a: raise SystemExit(__doc__)
    OUT.mkdir(exist_ok=True)
    for n in a:
        f = OUT / f"scene{n}.json"
        if not again: f.write_text(json.dumps(play(n, ours(n)[0])))
        report(n, json.loads(f.read_text()))
