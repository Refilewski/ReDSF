"""Does the drawn size follow the graphics card in the real window, driving: python check_ease.py [part of the card's name]

The same drive with a pace the card holds easily and with one it cannot hold. It runs beside the screen, muted, from a folder of its own.
"""
import os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME
from trywindow import *

mute.mine()  # rule 3 of AGENTS.md


def drive(style, seconds=25):
    with tempfile.TemporaryDirectory(prefix="dsf-ease-", ignore_cleanup_errors=True) as tmp:
        [(Path(tmp) / d).mkdir() for d in ("config", "save")]
        exe = Path(tmp) / "ReDSF.exe"; shutil.copy(HERE / "target/release/ReDSF.exe", exe); (Path(tmp) / "car-colours-150.png").touch(); (Path(tmp) / "config/graphics.txt").write_text(style)
        env = {k: v for k, v in os.environ.items() if not k.startswith("DSF_") or k == "DSF_NO_RAYS"} | {"DSF_ASIDE": "1", "DSF_TIMES": "1", "DSF_GAME_DIR": str(GAME)} | ({"DSF_GPU": sys.argv[1]} if len(sys.argv) > 1 else {})
        p = subprocess.Popen([exe], env=env, cwd=tmp)
        try:
            until(lambda: p.poll() is not None or ((h := window(p.pid)) and "fps" in title(h)), 60); press(window(p.pid), ENTER, ENTER); time.sleep(seconds)
        finally:
            alive = p.poll() is None; p.kill(); p.wait()
        log = "".join(f.read_text("utf8", "replace") for f in (Path(tmp) / "logs").glob("*")); lines = [l for l in log.splitlines() if "fps    graphics card" in l]
        for l in lines: print("      " + l.strip()[:190])
        return alive, [int(x) for x in re.findall(r"drawn at (\d+) %", log)], [float(x) for x in re.findall(r"graphics card ([\d.]+) ms, drawn", log)]


STYLE = "look=original\n[original]\nlevel=high\nhold={}\n[console]\nhold={}\n[modern]\nhold={}\n"
ok, sizes, full = drive(STYLE.format(*[0] * 3), 12); check("off: the chosen size stays", ok and sizes and set(sizes) == {100}, sizes)
ok, sizes, card = drive(STYLE.format(*[30] * 3), 30); easy = full[-1] < 28
check(f"30 fps, {full[-1]} ms at the full size: " + ("it stays" if easy else "smaller, but no smaller than needed"), ok and (set(sizes) == {100} if easy else sizes[-1] < 100 and 20 < card[-1] < 33.4), (sizes, card))
ok, sizes, card = drive(STYLE.format(*[1000] * 3)); check("a pace no card holds: down to the smallest", ok and sizes and sizes[-1] == 52, sizes)
sys.exit(len(bad))
