"""Compares a drive recorded in our engine (key N) with recordings of the game in similar situations.

    python compare_drive.py [file.jsonl]     the newest recording in logs/ without an argument
"""
import json, sys
from pathlib import Path

import numpy as np

import dsflog as D

RECORDED = {62: "20261225-014342.dsflog", 276: "20261225-013610.dsflog"}  # number of the car: a recording of the game
if hasattr(sys.stdout, "reconfigure"): sys.stdout.reconfigure(encoding="utf-8")


def from_game(name):
    """The state before each step; pedals and wheels on the ground from after it"""
    log = D.load(name); steps = [q for q in log.at[D.PLAYER] if log.head(q)[2] == 1]
    block = lambda b: np.array([np.frombuffer(log.m[q + D.AT[b]:q + D.AT[b] + D.SIZE[b]], "<f4") for q in steps])
    a, b = block("obj0"), block("obj"); vec = lambda o: a[:, o // 4:o // 4 + 3].astype(float)
    return dict(t=np.array([log.time(q) for q in steps]), X=vec(0), Y=vec(0x10), Z=vec(0x20), V=vec(0x40), W=vec(0x50), gas=b[:, 0xC8 // 4], brake=b[:, 0xCC // 4],
                hand=np.array([log.m[q + D.AT["obj"] + 0xD0] != 0 for q in steps]), turn=a[:, 0xDC // 4], down=b[:, 0xDB0 // 4].copy().view("<i4"))


def from_engine(rows):
    k = lambda n: np.array([r[n] for r in rows], float)
    return dict({n: k(n) for n in ("t", "X", "Y", "Z", "V", "W", "gas", "brake", "hand", "hit", "i")}, turn=k("dc"), down=k("n"))


def columns(r, hz):
    """Speed, acceleration and so on for every step; breaks, blows and flight are marked as not ok"""
    X, Y, Z, V = (r[n] for n in "XYZV"); v, side, a, dt = (V * Z).sum(1), (V * X).sum(1), np.diff(V, axis=0), np.diff(r["t"])
    ok = (dt > .015) & (dt < .1) & (np.linalg.norm(a, axis=1) < 1.6) & (r["down"][:-1] >= 4) & (Y[:-1, 1] > .9)
    if "hit" in r: ok &= (r["hit"][1:] < .5) & (np.diff(r["i"]) == 1)
    return dict(ok=ok, v=v[:-1] * 3.6, acc=(a * Z[:-1]).sum(1) * hz + 17 * Z[:-1, 1],  # as on a flat road: gravity in the game is 17 m/s2
                slip=np.abs(np.degrees(np.arctan2(side, np.abs(v)))[:-1]), yaw=np.degrees(np.abs((r["W"] * Y).sum(1)))[:-1],
                gas=r["gas"][:-1], brake=r["brake"][:-1], hand=r["hand"][:-1] > 0, turn=np.abs(r["turn"])[:-1])


def straight(d): return (d["turn"] < .15) & (d["slip"] < 4) & ~d["hand"]
def full_lock(d): return (d["turn"] > .9) & (d["slip"] < 10) & ~d["hand"]
def drift(d): return (d["slip"] > 15) & (d["gas"] > .9) & ~d["hand"]
SITUATIONS = (  # name, number, when, width of a range of speed
    ("throttle, straight: acceleration [m/s2]", "acc", lambda d: straight(d) & (d["gas"] > .9) & (d["brake"] < .05), 20),
    ("no throttle: acceleration [m/s2]", "acc", lambda d: straight(d) & (d["gas"] < .05) & (d["brake"] < .05), 30),
    ("brake: acceleration [m/s2]", "acc", lambda d: (d["slip"] < 8) & ~d["hand"] & (d["brake"] > .9), 40),
    ("handbrake: acceleration [m/s2]", "acc", lambda d: d["hand"] & (d["slip"] < 8) & (d["brake"] < .1), 40),
    ("full lock with throttle: turning [deg/s]", "yaw", lambda d: full_lock(d) & (d["gas"] > .9), 30),
    ("full lock, no throttle: turning [deg/s]", "yaw", lambda d: full_lock(d) & (d["gas"] < .05) & (d["brake"] < .1), 30),
    ("slip above 15 deg with throttle: angle [deg]", "slip", drift, 30),
    ("slip above 15 deg with throttle: turning [deg/s]", "yaw", drift, 30))


def drifts(d, hz):
    """[(seconds, largest angle, speed at the start)] from the first step above 15 degrees to the first below 5"""
    out, start = [], None
    for i, s in enumerate(d["slip"]):
        if not d["ok"][i]: start = None
        elif d["v"][i] < 15: pass
        elif start is None and s > 15: start = i
        elif start is not None and s < 5: out.append(((i - start) / hz, d["slip"][start:i].max(), d["v"][start])); start = None
    return out


def compare(id, rows):
    ours = columns(from_engine(rows), 24); game = columns(from_game(RECORDED[id]), 25) if id in RECORDED else None
    print(f"\n== car {id}" + ("" if game else ": no recording of this car from the game, only our numbers"))
    for name, what, when, width in SITUATIONS:
        print(name)
        for low in range(0, 200, width):
            def middle(d):
                if d is None: return np.nan, 0
                m = when(d) & d["ok"] & (d["v"] >= max(low, 5)) & (d["v"] < low + width); return (np.median(d[what][m]) if m.any() else np.nan), int(m.sum())
            (g, n), (o, k) = middle(game), middle(ours)
            if max(n, k) >= 5: print(f"  {low:3}-{low + width} km/h: game {g:6.1f} (n {n:4}), ours {o:6.1f} (n {k:4})" + ("" if min(n, k) >= 15 else "   little data"))
    for who, d, hz in (("game", game, 25), ("ours", ours, 24)):
        if d and (q := drifts(d, hz)): print(f"finished slides, {who}: {len(q)}, median time {np.median([x[0] for x in q]):.1f} s (longest {max(x[0] for x in q):.1f}), median of the largest angle {np.median([x[1] for x in q]):.0f} deg")


if __name__ == "__main__":
    files = [Path(sys.argv[1])] if len(sys.argv) > 1 else sorted((Path(D.HERE) / "logs").glob("drive-*.jsonl"), key=lambda p: p.stat().st_mtime)
    if not files: sys.exit("No drive-*.jsonl in logs/: record a drive in our engine with the key N.")
    rows = [json.loads(l) for l in files[-1].read_text("utf-8").splitlines() if l.strip()]; print(files[-1].name, f"{len(rows) / 24:.0f} s")
    for id in sorted({r["id"] for r in rows}): compare(id, [r for r in rows if r["id"] == id])
