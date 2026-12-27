"""Has a change in the engine changed the picture somewhere it should not? Without the game, about 7 s.

    python shots.py --save     remembers 13 pictures of our engine in out/shots/ (before a change)
    python shots.py            makes them again and prints the difference; the sheet of the changed ones: out/shots/changed.jpg

Exit code: 0 nothing changed, 1 something changed (that may be what you wanted: look at the sheet), 2 nothing saved to compare with.
"""
import argparse, sys, tempfile, time
from pathlib import Path

import numpy as np
from PIL import Image

import views
from bridge import HERE, Engine

SAVED = HERE / "out/shots"
SIZE = "1280x720"
LIMIT = 0.0005  # mean difference per pixel on a scale 0-1; the same program twice gives 0. Always the whole set in this order: rain and clouds depend on the frames before
CLOCK = 40  # s; the engine's own time stands still, or drops, leaves and waves would be elsewhere each time
STREET, HILLS, MOTORWAY, CENTRE, BRIDGE = (-320.2, 1947.9), (-4264.6, 1248.4), (-1706.5, -4090.5), (839.3, 2151.6), (-3045, -978.7)
BAY = "eye -3010 60 -978.7 0.8 -0.18 0.55 60"  # from beside the bridge, over the water
SHOTS = {  # name: (place, style, car, a camera of its own). edges=2: TAA, so that the pictures do not depend on AMD's libraries
    "original street": (STREET, "look=original", 62), "original hills": (HILLS, "look=original", 280), "original motorway": (MOTORWAY, "look=original", 62),
    "original bridge fog": (BRIDGE, "look=original mood=Fog", 62), "original centre console": (CENTRE, "look=original film=1", 184), "original street no rays": (STREET, "look=original rays=0", 62),
    "modern street": (STREET, "look=modern edges=2", 62), "modern hills golden": (HILLS, "look=modern edges=2 hour=golden", 280), "modern centre night": (CENTRE, "look=modern edges=2 hour=night", 62),
    "modern street rain": (STREET, "look=modern edges=2 rain=1", 62), "modern bridge storm": (BRIDGE, "look=modern edges=2 storm=1", 62), "modern sea sunset": (BRIDGE, "look=modern edges=2 hour=sunset", 62, BAY),
    "modern street night": (STREET, "look=modern edges=2 hour=night", 62),  # under street lamps; at "centre night" there are none
    # last, because leaves and dust stay from one picture to the next
    "modern street snow": (STREET, "look=modern edges=2 snow=1", 62), "original street night": (STREET, "look=original hour=night", 62), "original street rain": (STREET, "look=original rain=1", 62), "original hills snow": (HILLS, "look=original snow=1", 62),
}


def take(names):
    """{name: picture [row, column, RGB] 0-1}"""
    out, e = {}, Engine()
    try:
        e.do(f"wind {CLOCK}")
        with tempfile.TemporaryDirectory(prefix="dsf-shots-") as tmp:
            for n in names:
                (x, z), style, car, *eye = SHOTS[n]; e.do(f"car {car} 0 0"); e.do(f"style {style}"); e.do(f"road {x} {z}"); e.do(eye[0] if eye else "eye off"); e.do(f"shot {SIZE} {tmp}/s"); out[n] = views.load(f"{tmp}/s-frame.raw")[..., :3]
    finally: e.close()
    return out


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); a.add_argument("--save", action="store_true"); a = a.parse_args()
    start = time.time(); new = take(SHOTS); SAVED.mkdir(parents=True, exist_ok=True); file = lambda n: SAVED / f"{n.replace(' ', '-')}.png"
    if a.save:
        for n, img in new.items(): views.save(img, file(n))
        print(f"Saved {len(new)} pictures in {SAVED}, {time.time() - start:.0f} s."); return 0
    rows, missing = [], []
    for n, img in new.items():
        if not file(n).exists(): missing.append(n); continue
        old = np.asarray(Image.open(file(n)), np.float32) / 255; img = np.round(np.clip(img, 0, 1) * 255) / 255; d = abs(img - old); mean = float(d.mean()); changed = mean > LIMIT
        print(f"{'CHANGED' if changed else 'same':<8} {n:<26} mean {mean:.4f}, pixels off by more than 0.1: {(d.max(-1) > .1).mean() * 100:.2f} %" + (f", noticed by the eye (FLIP) {views.seen(old, img)[1]:.4f}" if changed else ""))
        if changed: rows.append([views.label(old, f"{n}: before"), views.label(img, "now"), views.label(np.clip(.5 + 2 * (img - old).mean(-1, keepdims=True), 0, 1), f"now - before, mean {mean:.4f}"), views.label(views.seen(old, img)[0], "noticed by the eye (FLIP)")])
    if missing: print("Not saved yet: " + ", ".join(missing) + ". First: python shots.py --save")
    if rows:
        w, h = 800, 450; sheet = Image.new("RGB", (4 * w, h * len(rows)))
        for y, r in enumerate(rows):
            for x, p in enumerate(r): sheet.paste(p.resize((w, h), Image.LANCZOS), (x * w, y * h))
        sheet.save(SAVED / "changed.jpg", quality=90); print(f"Sheet: {SAVED / 'changed.jpg'}")
    print(f"{len(new) - len(missing)} compared, {len(rows)} changed, {time.time() - start:.0f} s"); return 2 if len(missing) == len(new) else bool(rows)


if __name__ == "__main__": sys.exit(main())
