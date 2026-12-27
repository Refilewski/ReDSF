"""Test of record.py without the game (after build.py), about 30 s: python check_record.py

Four processes called Driver.exe play the game: two without its engine (one goes away while attaching, the other still lives when a newer one starts) and two from build.py that "drive".
"""
import contextlib, io, os, shutil, subprocess, sys, tempfile, threading, time
from pathlib import Path
import record as r
import cpp, game
from paths import EXE

if game.running(): sys.exit("Driver.exe is running. Close the game before the test.")
REAL = r.sessions(); r.FIRST, r.START, r.GAP, r.STILL = 1, 15, 4, 2

def go():
    b = io.StringIO()
    with contextlib.redirect_stdout(b):
        try: code = r.main()
        except SystemExit as e: code = e.code
    return code, b.getvalue()

with tempfile.TemporaryDirectory(prefix="dsf-record-", ignore_cleanup_errors=True) as tmp:
    tmp = Path(tmp); empty, fake = tmp / "empty/Driver.exe", tmp / "bin"; fake.mkdir(); children = []
    # an image from 0x400000 that covers 0xFE7228, so attach.exe reads zero there: "the engine has not started yet"
    cpp.build(empty, base=cpp.AT_GAME, source="#include <windows.h>\nvolatile char image[0xD00000]; int main() { Sleep(60000); return image[5]; }")
    for f in ("attach.exe", "dsf_logger.dll"): shutil.copy(r.BIN / f, fake)
    shutil.copy(r.BIN / "obj/test.exe", fake / "Driver.exe"); r.BIN, r.LOGS = fake, tmp / "logs"
    def driving(**k): return subprocess.Popen([fake / "Driver.exe", EXE, fake / "dsf_logger.dll"], cwd=fake, **k)

    # starting the game: refused without the saves, otherwise first a copy
    game.SAVES, game.GAME = tmp / "saves", tmp / "game"; launched = []; game.launch = lambda: launched.append(os.listdir(game.GAME / "_backup"))
    code, t = go(); assert "without a copy" in str(code) and not launched, (code, t)
    game.SAVES.mkdir(); (game.SAVES / "one.sav").touch()
    r.START = 1; code, t = go(); r.START = 15
    assert code == 1 and "did not start" in t and len(launched) == 1 and len(launched[0]) == 1, (code, t, launched)
    assert os.listdir(game.GAME / "_backup" / launched[0][0]) == ["one.sav"], "copy of the saves"
    print("OK    a copy of the saves before the start, refused without them")

    def pretend():
        d = subprocess.Popen([empty], stdout=subprocess.DEVNULL); children.append(d); time.sleep(3); d.kill(); d.wait(); time.sleep(1.5)
        old = subprocess.Popen([empty], stdout=subprocess.DEVNULL); children.append(old); time.sleep(3)
        for _ in range(2): d = driving(stdout=subprocess.PIPE); children.append(d); d.communicate(); old.kill(); time.sleep(1.5)
    r.start = lambda: threading.Thread(target=pretend, daemon=True).start()
    try: code, t = go()
    finally:
        for d in children:
            if d.poll() is None: d.kill()
    print(t)
    assert code == 0 and [d.returncode for d in children[2:]] == [0, 0], (code, [d.returncode for d in children])
    assert t.count("This process of the game has gone") == 1, "attach.exe is stopped when the process goes away"
    assert "There is a newer process" in t, "attach.exe is stopped when the game goes on in a newer process"
    assert t.count("Logger attached") == 2 and t.count("Recording: ") == 2, "attached again"
    assert len(r.sessions()) == 2 and t.count("player's car 1500") == 2, "a summary of both sessions"
    print("OK    the first process goes away, the logger is attached again, a summary")

    # the game is already on: no start and no copy
    r.start = lambda: sys.exit("a second game must not be started")
    d = driving(stdout=subprocess.DEVNULL)
    try: time.sleep(.5); code, t = go(); d.wait(20)
    finally:
        if d.poll() is None: d.kill()
    assert code == 0 and "already running" in t and len(r.sessions()) == 3, (code, t)
    print("OK    attached to a game that is already running")
r.LOGS = r.HERE / "logs"; assert r.sessions() == REAL, "the test touched the real recordings"
print("OK")
