"""Split screen on the real card: a drive in which new parts of the city are read, both looks.
Until 2027-01-01 the card stopped here after 3 s. No window, no sound. Build release first."""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ENGINE = HERE.parent / "engine"
sys.path.insert(0, str(HERE.parent / "common"))
import mute

PLAY = """size 1280x720
style look={} hour=night
car 62
at 499,752,91
traffic 0
people 0
long 8
0 split 1
0 gas 1
1 p2 0.6 0
"""


def drive(look, folder):
    exe = ENGINE / "target/release" / ("ReDSF.exe" if sys.platform == "win32" else "ReDSF")
    play, out = folder / "split.play", folder / "split.mp4"
    play.write_text(PLAY.format(look), encoding="utf-8")
    run = subprocess.run([str(exe), "--mods", "", "--play", str(play), "--out", str(out), "--still", "7"],
                         cwd=ENGINE, capture_output=True, timeout=60, encoding="utf-8", errors="replace")
    if run.returncode:
        return (run.stdout + run.stderr).strip().splitlines()[-1]
    px = np.asarray(Image.open(f"{out}-1.png").convert("RGB")).astype(np.int16)
    left, right = np.split(px, 2, axis=1)
    if min(left.mean(), right.mean()) < 4 or np.abs(left - right).mean() < 2:
        return f"halves: mean {left.mean():.1f} and {right.mean():.1f}, difference {np.abs(left - right).mean():.1f}"
    return None


if __name__ == "__main__":
    mute.mine()
    bad = 0
    with tempfile.TemporaryDirectory() as d:
        for look in ("original quality=medium", "modern2 quality=high"):
            for turn in range(2):
                why = drive(look, Path(d))
                print("good" if why is None else "BAD ", look, why or "")
                bad += why is not None
    sys.exit(bad > 0)
