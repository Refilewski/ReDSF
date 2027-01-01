"""The police behind the player, in the original and in ReDSF: how close they stay, how fast they come, how often they touch. Chance decides too much here for both.py, so this compares the sums of a drive, not its moments.

  python chase.py [stand|slow|fast|turn ...]     both games (starts the original if needed and leaves it running)
  python chase.py --again [NAME ...]             the kept recordings of the original against ours of today
  --show                                         also ours moment by moment: of each police car the metres ahead, to the left, km/h
  --ours                                         only ReDSF"""
import re, statistics, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import both
from bridge import Problem

BRIDGE = "at -3068,-800,172.5"  # long, straight, nobody on it
DRIVES = {  # three police cars come from behind at 5 s
    "stand": (24, ["0.3 gas 0.01", "1 gas 0"]), "slow": (26, ["0.3 gas 0.35"]), "mid": (26, ["0.3 gas 0.55"]), "fast": (18, ["0.3 gas 1"]),
    "turn": (26, ["0.3 gas 0.8", "10 gas 0", "10 hand 1", "10 steer 1", "11.6 hand 0", "11.6 steer 0", "11.8 gas 0.8"]),
}
SEEDS = (1, 2)


def script(name):
    long, keys = DRIVES[name]; return "\n".join(["size 320x180", "style look=original", "people 0", "traffic 0", f"long {long}", BRIDGE, "car 62", *keys, "5 chase 3", f"{long - 1} want car = 62"]) + "\n"


def measure(rows):
    """rows: [(t, the player's km/h, damage, [(ahead, across, m/s) of each police car])]"""
    late = [r for r in rows if r[0] > 7 and r[3]]
    if not late: return None
    far = [min((x * x + z * z) ** .5 for z, x, _ in r[3]) for r in late]; every = [(x * x + z * z) ** .5 for r in late for z, x, _ in r[3]]
    ahead = [any(z > 2 for z, _, _ in r[3]) for r in late]; beside = [any(abs(z) < 4 and abs(x) < 5 for z, x, _ in r[3]) for r in late]
    return {"nearest m": statistics.median(far), "all m": statistics.median(every), "within 10 m %": 100 * sum(f < 10 for f in far) / len(far), "beside %": 100 * sum(beside) / len(late), "in front %": 100 * sum(ahead) / len(late),
            "their km/h": 3.6 * statistics.mean(v for r in late for _, _, v in r[3]), "player km/h": statistics.mean(r[1] for r in late), "damage": rows[-1][2] - rows[0][2]}


def original(p, name, seed, again):
    f = both.OUT / f"police_{name}-{seed}.txt"; both.OUT.mkdir(parents=True, exist_ok=True)
    if not again:
        with tempfile.TemporaryDirectory(prefix="dsf-chase-") as tmp: s = Path(tmp) / "x.play"; s.write_text(script(name), "utf-8"); f.write_text(p.play(both.read(s), 5, seed), "utf-8", newline="\n")
    elif not f.exists(): raise Problem(f"The original has not driven {name} yet.")
    return measure([(r["t"], r.get("speed", 0), r.get("damage", 0), sorted({(r[f"c{i}z"], r[f"c{i}x"], r[f"c{i}v"]) for i in range(1, 15) if f"c{i}v" in r})) for r in both.rows(f.read_text("utf-8"))[0] if "speed" in r])


def ours(name):
    long = DRIVES[name][0]; words = "speed damage " + " ".join(f"cop{i}.{w}" for i in (1, 2, 3) for w in ("along", "across", "speed"))
    with tempfile.TemporaryDirectory(prefix="dsf-chase-") as tmp:
        f = Path(tmp) / f"{name}.play"; f.write_text(script(name).replace("chase 3", "chase 3 135") + "\n".join(f"{i / 10:.1f} tell {words}" for i in range(long * 10)) + "\n", "utf-8")
        text = subprocess.run([both.EXE, "--mods", "", "--try", f], cwd=both.EXE.parents[2], capture_output=True, text=True, encoding="utf-8").stdout
    rows = []
    for t, rest in re.findall(r"(?m)^([\d.]+) s: (speed .*)", text):
        v = {k: float(x) for k, x in re.findall(r"([\w.]+) (-?[\d.]+)(?:,|$)", rest)}; rows.append((float(t), abs(v["speed"]), v["damage"], [(v[f"cop{i}.along"], v[f"cop{i}.across"], v[f"cop{i}.speed"] / 3.6) for i in (1, 2, 3) if f"cop{i}.speed" in v]))
    if "--show" in sys.argv:
        for r in rows[45::12]: print(f"{name:5} {r[0]:5.1f} s  {r[1]:4.0f} km/h  damage {r[2]:.2f}  " + " | ".join(f"{z:6.1f} {x:6.1f} {v * 3.6:4.0f}" for z, x, v in r[3]))
    return measure(rows) if rows else None


def main(a):
    again, only = "--again" in a, "--ours" in a; names = [x for x in a if not x.startswith("--")] or list(DRIVES)
    if set(names) - set(DRIVES): raise SystemExit(__doc__)
    with ThreadPoolExecutor(4) as pool: mine = dict(zip(names, pool.map(ours, names)))
    p = None; there = {}
    if not only:
        try:
            if not again: both.started(); p = both.Both()
            for n in names: there[n] = [original(p, n, s, again) for s in SEEDS]
        finally:
            if p: p.close()
    for n in names:
        print(f"== {n}"); runs = [r for r in there.get(n, []) if r]
        for k in mine[n] or (runs or [{}])[0]:
            g = [r[k] for r in runs]; print(f"  {k:14} original " + (f"{min(g):7.2f} to {max(g):7.2f}" if g else "      -           ") + f"   ours {mine[n][k] if mine[n] else float('nan'):7.2f}")


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except Problem as e: raise SystemExit(str(e))
