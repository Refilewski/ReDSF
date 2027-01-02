"""The page "Play game" in the real window: free play, a new game and New Game+, and what is left of the progress: python check_play.py [ReDSF.exe]. Keys go only to a copy of the program beside the screen, as in check_window.py"""
import os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME
from trywindow import *

mute.mine(); OLD = "money 12000\ntokens 1 2\ngarages 1\ncars 9\ndares 402\nupgrades 1 0 0 0 0\n"; STORY = "story 0\nactivities\n"; PLUS = OLD.replace("money 12000\n", "money 12000\n" + STORY).replace("tokens 1 2", "tokens").replace("dares 402", "dares"); NEW = "money 0\n" + STORY + "tokens\ngarages\ncars\ndares\nupgrades 0 0 0 0 0\n"
CASES = [("modern", "free play", OLD, [ENTER, ENTER], ["Go(Play)", "Close"], OLD), ("modern", "a question first, and Enter twice changes nothing", OLD, [ENTER, DOWN, ENTER, ENTER], ["Go(Play)", "Go(Fresh(false))", "Go(Play)"], OLD),
    ("modern", "a new game", OLD, [ENTER, DOWN, ENTER, DOWN, ENTER], ["Go(Play)", "Go(Fresh(false))", "Fresh(false)"], NEW), ("original", "New Game+", OLD, [ENTER, DOWN, DOWN, ENTER, DOWN, ENTER], ["Go(Play)", "Go(Fresh(true))", "Fresh(true)"], PLUS),
    ("original", "without progress there is no New Game+", "", [ENTER, UP, UP, UP, UP, ENTER, UP, ENTER], ["Go(Play)", "Fresh(false)"], NEW)]
with tempfile.TemporaryDirectory(prefix="dsf-play-", ignore_cleanup_errors=True) as tmp:
    [(Path(tmp) / d).mkdir() for d in ("config", "save")]
    tmp = Path(tmp); exe = tmp / "ReDSF.exe"; shutil.copy(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe", exe); shutil.copy(HERE / "third_party/SDL3/SDL3.dll", tmp); (tmp / "car-colours-150.png").write_bytes(b""); saved = tmp / "save/progress.txt"
    env = {**os.environ, "DSF_ASIDE": "1", "DSF_GAME_DIR": str(GAME), "DSF_DISCORD": "", "DSF_TELEMETRY": "", "DSF_UPDATE": ""}
    for look, name, old, keys, want, left in CASES:
        for f in (tmp / "save").glob("progress*.txt"): f.unlink()
        if old: saved.write_text(old, newline="\n")
        (tmp / "config/menu.txt").write_text(look); p = subprocess.Popen([exe], env=env, cwd=tmp); log = lambda: "".join(f.read_text(encoding="utf-8", errors="replace") for f in (tmp / "logs").glob(f"*_window_{p.pid}.log")); done = lambda: re.findall(r"the menu or a key: (.+)", log())
        try:
            until(lambda: p.poll() is not None or ((h := window(p.pid)) and "fps" in title(h)), 30); h = window(p.pid); press(h, *keys); until(lambda: len(done()) >= len(want), 4); until(lambda: saved.exists() and saved.read_text() == left, 3)
            check(f"{look}: {name}", done() == want and p.poll() is None and "CRASH" not in log(), (done(), log()[-400:])); now = saved.read_text() if saved.exists() else None; check(f"{look}: {name}: the progress", now == left, now)
            kept = [f.read_text() for f in (tmp / "save").glob("progress-*.txt")]; check(f"{look}: {name}: the old one is kept", kept == ([old] if old and want[-1].startswith("Fresh(") else []), kept)
        finally:
            if p.poll() is None: p.kill()
            p.wait()
print("OK" if not bad else f"{len(bad)} wrong"); sys.exit(bool(bad))
