"""Measure movement steps in saved original-game traces.

Usage: python rebase/compare/cadence.py [drive shift_up plate_straight boost]
The bridge samples at 120 Hz. No game or engine is started.
"""
import argparse
import math
from collections import Counter
from pathlib import Path
from statistics import median

OUT = Path(__file__).resolve().parent / "out" / "both"
DEFAULT = ["drive", "shift_up", "plate_straight", "boost"]


def samples(path):
    """Read positions and velocities directly from the bridge output."""
    for line in path.read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if len(parts) < 3 or parts[1:3] != ["now", "body=1"]:
            continue
        fields = dict(item.split("=", 1) for item in parts[3:])
        yield int(parts[0]), tuple(float(fields[k]) for k in ("x", "y", "z")), tuple(float(fields[k]) for k in ("vx", "vy", "vz"))


def intervals(rows):
    """Estimate elapsed movement time from displacement and the new velocity."""
    previous = None
    for tick, pos, vel in rows:
        if previous is not None:
            delta = tuple(b - a for a, b in zip(previous, pos))
            speed2 = sum(v * v for v in vel)
            if speed2 >= 25 and math.hypot(*delta) >= .005:
                dt = sum(d * v for d, v in zip(delta, vel)) / speed2
                ticks = min((4, 5), key=lambda n: abs(dt - n / 120))
                yield tick, ticks, abs(dt - ticks / 120)
        previous = pos


def report(path):
    measured = list(intervals(samples(path)))
    if not measured:
        return f"{path.stem}: no moving samples above 5 m/s"
    counts = Counter(n for _, n, error in measured if error <= .0002)
    errors = sorted(error * 1000 for _, _, error in measured)
    outside = len(measured) - sum(counts.values())
    p95 = errors[math.ceil(.95 * len(errors)) - 1]
    return (f"{path.stem}: {len(measured)} moves, 4 ticks {counts[4]}, 5 ticks {counts[5]}, "
            f"outside 0.2 ms {outside}; error median {median(errors):.3f} ms, "
            f"95th {p95:.3f} ms, max {max(errors):.3f} ms")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("names", nargs="*", default=DEFAULT)
    args = parser.parse_args()
    for name in args.names:
        path = Path(name)
        if not path.is_file():
            path = OUT / (name + ".txt")
        if not path.is_file():
            parser.error(f"no saved trace: {name}")
        print(report(path))


if __name__ == "__main__":
    main()
