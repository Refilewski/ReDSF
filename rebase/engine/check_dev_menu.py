"""The dev menu in the real window: right Alt with its switch off and on, as AltGr sends it, in both looks, and an entry of it: python check_dev_menu.py [ReDSF.exe]. Keys go only to a copy of the program beside the screen, as in check_window.py"""
import os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME
from trywindow import *

ALTGR = 0x138; mute.mine()  # rule 3 of AGENTS.md
with tempfile.TemporaryDirectory(prefix="dsf-dev-", ignore_cleanup_errors=True) as tmp:
    [(Path(tmp) / d).mkdir() for d in ("config", "save")]
    exe = Path(tmp) / "ReDSF.exe"; shutil.copy(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe", exe); shutil.copy(HERE / "third_party/SDL3/SDL3.dll", tmp); (Path(tmp) / "car-colours-150.png").write_bytes(b"")
    env = {**os.environ, "DSF_ASIDE": "1", "DSF_GAME_DIR": str(GAME), "DSF_DISCORD": "", "DSF_TELEMETRY": "", "DSF_UPDATE": ""}
    for look in ("modern", "original"):
        for on in (False, True):
            (Path(tmp) / "config/menu.txt").write_text(look); (Path(tmp) / "config/beyond.txt").write_text("dev-menu" if on else ""); p = subprocess.Popen([exe], env=env, cwd=tmp)
            done = lambda: re.findall(r"the menu or a key: (.+)", "".join(f.read_text(encoding="utf-8", errors="replace") for f in (Path(tmp) / "logs").glob(f"*_window_{p.pid}.log")))
            def does(*keys): n = len(done()); press(h, *keys); until(lambda: len(done()) > n, 1.5); time.sleep(.2); return done()[n:]
            try:
                until(lambda: p.poll() is not None or ((h := window(p.pid)) and "fps" in title(h)), 30); h = window(p.pid); check(f"{look}: the window draws", h and "fps" in title(h), h and title(h))
                first = does(ENTER, ENTER); time.sleep(1)
                if not on: check(f"{look}: right Alt does nothing while the switch is off", does(ALTGR, ENTER) == [], (first, done())); continue
                got = does(CTRL, ALTGR, ENTER); check(f"{look}: left Ctrl and right Alt open it, Enter on Resume closes it", got == ["Close"], (first, got))
                got = does(ALTGR, ALTGR); check(f"{look}: right Alt closes it too", got == ["Close"], got)
                got = does(ALTGR, ESC); check(f"{look}: Esc leaves it", got == ["Close"] or got == ["Back"], got)
                got = does(ALTGR, UP); got = does(ENTER); check(f"{look}: a grey entry does nothing", got == [] and p.poll() is None, got)
            finally:
                if p.poll() is None: p.kill()
                p.wait()
print("OK" if not bad else f"{len(bad)} wrong"); sys.exit(bool(bad))
