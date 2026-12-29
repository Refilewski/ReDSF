"""Writes docs/film-drives.md: the best places and pieces of the kept drives (engine/films/takes), for choosing shots of films.
  python rebase/film/drives.py       after new drives. What was seen in a place stands in SEEN, by hand
"""
import os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
from paths import REBASE

ENGINE = REBASE / "engine"; EXE = ENGINE / "target/release" / ("ReDSF.exe" if os.name == "nt" else "ReDSF"); PLANS = REBASE / "film/plans"
SEEN = {"sf-bridge": "Golden Gate; best for Original beside Modern", "sf-downtown": "tall buildings of downtown", "sf-hills": "green hills and houses, warm sun", "sf-bay": "by its name: road by the bay", "sf-motorway": "by its name: motorway",
        "sf-downhill": "by its name: a street downhill", "n-jump": "jump off the ramp truck", "n-boost": "boost on the Golden Gate", "n-ram": "ram, hits a car on purpose", "n-police": "police chase"}


def told(name):
    out = subprocess.run([str(EXE), "--takes", name], cwd=ENGINE, capture_output=True, text=True, encoding="utf-8", creationflags=0x08000000 if os.name == "nt" else 0).stdout
    head = re.search(r"^(.+): ([\d.]+) s, up to (\d+) km/h", out, re.M)
    if not head: return None
    long = float(head[2]); hits = [float(x) for x in re.findall(r"at ([\d.]+) s \(", (re.search(r"^touches: (.*)$", out, re.M) or [0, ""])[1])]
    at = [(float(t), int(x), int(z)) for t, x, z in re.findall(r"^at ([\d.]+) s: x (-?\d+) y -?\d+ z (-?\d+)", out, re.M)]
    drifts = [(float(a), float(b)) for a, b in re.findall(r"^([\d.]+)-([\d.]+) s drift", out, re.M)]
    edges = [0.] + sorted(h for h in hits) + [long]; a, b = max(((p + (1 if p in hits else 0), q - (1 if q in hits else 0)) for p, q in zip(edges, edges[1:])), key=lambda w: w[1] - w[0])  # the longest piece without a touch
    inside = [(max(p, a), min(q, b)) for p, q in drifts if p < b and q > a]
    return dict(name=name, car=head[1], top=int(head[3]), long=long, clean=not hits, a=a, b=b, drift=sum(q - p for p, q in inside), drifts=inside, at=at)


def main():
    names = sorted(p.stem for p in (ENGINE / "films/takes").glob("*.take")); text = {p.stem: p.read_text(encoding="utf-8") for p in PLANS.glob("*.py")}
    with ThreadPoolExecutor(3) as pool: all_ = [t for t in pool.map(told, names) if t]
    for t in all_: t["used"] = [n for n, s in text.items() if "-" in t["name"] and re.search(rf"[\"']{re.escape(t['name'])}[\"']", s)]
    good = [t for t in all_ if t["name"] in SEEN or (t["b"] - t["a"] >= 8 and t["top"] >= 60 and (t["used"] or t["drift"] >= 1.5))]
    good.sort(key=lambda t: (t["name"] not in SEEN, -len(t["used"]), -t["drift"]))
    def row(t):
        x = min(t["at"], key=lambda p: abs(p[0] - t["a"]), default=None); places = [f"{p[1]}, {p[2]}" for p in (x, max((p for p in t["at"] if p[0] <= t["b"]), key=lambda p: p[0], default=None)) if p]
        d = ", ".join(f"{p:.1f}-{q:.1f}" for p, q in sorted(t["drifts"], key=lambda w: w[0] - w[1])[:3]) or "-"
        return f"| `{t['name']}` | {SEEN.get(t['name'], '')} | {t['car']} | {t['a']:.0f}-{t['b']:.0f}{'' if t['clean'] else ' (hits outside it)'} | {t['top']} | {d} | {' to '.join(places)} | {', '.join(t['used'])} |"
    (REBASE.parent / "docs/film-drives.md").write_text("\n".join([
        "# The best drives for films", "", f"Made by `python rebase/film/drives.py` from the {len(all_)} drives in `engine/films/takes`, which lie only on this disk; do not edit by hand. How to use them: `film.md`.", "",
        "- **Clean**: the longest piece in seconds in which the car touches nothing. **Drift**: up to three longest slides in that piece. **From, to**: x and z of the city, for `at x,z,heading` in a `.play`.",
        "- First the places somebody looked at (they have words), then what the films already used, then by seconds of drift. The program chose the rest by numbers alone: look at a picture before using it (`--still`).", "",
        "| Drive | Place | Car | Clean, s | Top km/h | Drift, s | From, to (x, z) | Used in plans |", "|---|---|---|---|---|---|---|---|", *map(row, good), ""]), encoding="utf-8")
    print(f"docs/film-drives.md: {len(good)} of {len(all_)} drives")


if __name__ == "__main__": main()
