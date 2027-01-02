"""Short off-screen OpenXR check. Build release first. No headset or window."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ENGINE = HERE.parent / "engine"
sys.path.insert(0, str(HERE.parent / "common"))
import mute


def check(style, folder):
    exe = ENGINE / "target/release" / ("ReDSF.exe" if sys.platform == "win32" else "ReDSF")
    shot = folder / "pair.png"
    run = subprocess.run([exe, "--mods", "", "--mute", "--shot", shot, "--vr", "pretend",
                          "--size", "960x540", "--car", "62", "--style", "look=" + style],
                         cwd=ENGINE, env={**os.environ, "DSF_HEAD": "0,0,0,0,0"},
                         capture_output=True, timeout=60, encoding="utf-8", errors="replace")
    out = run.stdout + run.stderr
    if run.returncode or not all(s in out for s in ("40 frames", "layers [35, 36]", "mistakes []", "Vulkan errors: 0")):
        raise RuntimeError(out[-1200:])
    pair = np.asarray(Image.open(shot).convert("RGB"))
    if pair.shape != (2208, 4128, 3):
        raise AssertionError(pair.shape)
    left, right = np.split(pair, 2, axis=1)
    difference = np.abs(left.astype(np.int16) - right).mean()
    cabin = [float(np.median(eye[3 * len(eye) // 5:])) for eye in (left, right)]
    alpha = np.asarray(Image.open(folder / "pair-sheet.png").getchannel("A"))
    print(f"{style}: eye difference {difference:.2f}, cabin medians {cabin}, HUD pixels {np.count_nonzero(alpha)}")
    if min(cabin) < 6 or max(cabin) > 160 or difference < 2 or alpha.max() < 64 or alpha.min() != 0:
        raise AssertionError("check cabin exposure, stereo separation and HUD alpha")


if __name__ == "__main__":
    mute.mine()
    with tempfile.TemporaryDirectory(prefix="redsf-headset-") as folder:
        for style in sys.argv[1:] or ["original", "modern"]:
            check(style, Path(folder))
