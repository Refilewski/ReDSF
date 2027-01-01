"""Tries what is sent to the author, with a stand-in for the server: python check_telemetry.py [ReDSF.exe]

The question on the first screen, nothing before a yes, the numbers of a drive, a crash, and a crash from before. How it works: docs/telemetry.md
"""
import json, os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME
from trywindow import *


def log(q): return "".join(f.read_text(encoding="utf-8", errors="replace") for f in (Path(tmp) / "logs").glob(f"*_window_{q.pid}.log"))


mute.mine()  # rule 3 of AGENTS.md
with tempfile.TemporaryDirectory(prefix="dsf-telemetry-", ignore_cleanup_errors=True) as tmp:
    [(Path(tmp) / d).mkdir() for d in ("config", "save")]
    exe = Path(tmp) / "ReDSF.exe"; shutil.copy(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe", exe); (Path(tmp) / "car-colours-150.png").write_bytes(b"")
    got = []; env = {**os.environ, "DSF_ASIDE": "1", "DSF_GAME_DIR": str(GAME), "DSF_TELEMETRY": author(got)}; choice = Path(tmp) / "config/telemetry.txt"; (Path(tmp) / "config/graphics.txt").write_text("look=original\n"); logs = Path(tmp) / "logs"; logs.mkdir()
    old = logs / "2026-01-01_10-00-00_window_1.log"; old.write_text("    1.000  CRASH: before the yes\n")
    def drive(*keys, observe_silence=False):
        p = subprocess.Popen([exe], env=env, cwd=tmp)
        try:
            until(lambda: (h := window(p.pid)) and "fps" in title(h), 30)
            h = window(p.pid)
            press(h, *keys)
            until(lambda: choice.exists() and "the menu or a key: Close" in log(p), 5)
            if observe_silence:
                time.sleep(1.5)  # Give any upload after declining a chance to arrive before exit.
            press(h, ESC, UP, ENTER)
            p.wait(10)
        finally:
            if p.poll() is None: p.kill(); p.wait()
        return log(p)
    drive(ENTER, ENTER, ENTER, observe_silence=True)
    time.sleep(1)  # Observe the server after exit in case an asynchronous upload was started.
    check("Enter without reading: nothing is sent", choice.read_text() == "nothing" and not got, (choice.exists() and choice.read_text(), got))
    choice.unlink(); t = drive(DOWN, DOWN, ENTER, ENTER, ENTER); until(lambda: got); check("a yes: the numbers when it ends", choice.read_text() == "all" and [m["kind"] for m in got] == ["numbers"] and got[0]["look"].startswith("Original") and got[0]["fps"] > 0 and "sent to the author" in t, (got, t[-900:])); print("      " + json.dumps(got[:1]))
    got.clear(); new = logs / "2026-01-01_10-00-01_window_1.log"; new.write_text(f"    1.000  CRASH: a library, {tmp}\\x.dll\n"); p = subprocess.Popen([exe], env={**env, "DSF_BREAK": "1"}, cwd=tmp, stderr=subprocess.DEVNULL)
    try: code = p.wait(40)
    except subprocess.TimeoutExpired: code = "it hangs"; p.kill(); p.wait()
    if code == 101:
        until(lambda: "sent to the author" in new.read_text(), 30)
    text = sorted(m.get("log", "") for m in got); whole = "".join(text); check("a crash now and one from before are sent, once, not the one before the yes", code == 101 and len(text) == 2 and "a library, <folder>/x.dll" in whole and "asked for by DSF_BREAK" in whole and "before the yes" not in whole and "sent to the author" in new.read_text() and "sent to the author" in log(p), (code, [t[-500:] for t in text]))
    check("no folder and no name in them", tmp.lower() not in whole.lower() and not re.search(rf"\b{re.escape(os.environ['USERNAME'])}\b", whole, re.I) and str(GAME).lower() not in whole.lower(), re.findall(r".*[A-Z]:[\\/].*", whole)[:5])
print("OK" if not bad else f"{len(bad)} wrong"); sys.exit(bool(bad))
