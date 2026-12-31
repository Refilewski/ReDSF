"""Tries ReDSF.apk on a virtual phone that is running already (emulator of the Android SDK, Android 13 or newer, a screen of 1240x2772, root through `su 0`).

    python android/check.py [NEW.apk] [--abi arm64-v8a]

NEW.apk is installed first, which takes about a minute. The settings and logs of the app there are deleted. Pictures: %TEMP%/redsf-phone.
"""
import argparse, os, re, subprocess, sys, tempfile, time
from pathlib import Path

ADB = Path(os.environ.get("ANDROID_HOME", "C:/Android/Sdk")) / "platform-tools" / ("adb.exe" if sys.platform == "win32" else "adb"); APP = "io.github.redsf"; HOME = f"/sdcard/Android/data/{APP}/files"; OUT = Path(tempfile.gettempdir()) / "redsf-phone"; bad = 0
# Two fingers at once, which `input` cannot do: one on the gas, one that pulls the stick to the right. The screen is 32768 wide and high for the kernel, and it stands upright
TWO = """D=/dev/input/event2; e() { sendevent $D $1 $2 $3; }
down() { e 3 47 $1; e 3 57 $((100+$1)); e 3 53 $2; e 3 54 $3; e 3 48 5; e 3 58 50; e 0 0 0; }
to() { e 3 47 $1; e 3 53 $2; e 3 54 $3; e 0 0 0; }
up() { e 3 47 $1; e 3 57 -1; e 0 0 0; }
down 0 12446 30273; sleep 1; down 1 11627 4728; sleep 0.1; to 1 11627 5700; to 1 11627 6600; sleep 1; screencap -p /data/local/tmp/two.png; up 1; up 0
"""


def adb(*a, t=60): return subprocess.run([ADB, *a], capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=t)
def sh(c):
    """After a large file the phone is away for a moment, and adb says so only beside its answer"""
    for _ in range(20):
        r = adb("shell", c + "; echo =$?"); out = r.stdout.strip()
        if re.search(r"=\d+$", out): return out[:out.rindex("=")].strip()
        time.sleep(2)
    sys.exit(f"no phone: {r.stderr.strip()}")
def check(what, good, more=""):
    global bad; bad += not good; print(("ok     " if good else "WRONG  ") + what, "" if good else str(more)[:300], flush=True)
def until(f, seconds):
    end = time.time() + seconds
    while not (r := f()) and time.time() < end: time.sleep(0.5)
    return r
def shot(name): (OUT / f"{name}.png").write_bytes(subprocess.run([ADB, "exec-out", "screencap", "-p"], capture_output=True, timeout=30).stdout)
def pid(): return sh(f"pidof {APP}")
def log(): return sh(f"cat $(ls -t {HOME}/logs/*.log | head -1)")
def loaded(): return pid() and re.search(r"^\s*[\d.]+  driving", log(), re.M)
def start(): sh(f"am start -n {APP}/.Game")
def stop(): sh(f"am force-stop {APP}"); until(lambda: not pid(), 10)
def texts():
    """What Android itself has written on the screen, with the middle of each"""
    sh("uiautomator dump /data/local/tmp/ui.xml"); return {t: ((int(a) + int(c)) // 2, (int(b) + int(d)) // 2) for t, a, b, c, d in re.findall(r'text="([^"]+)"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', sh("cat /data/local/tmp/ui.xml"))}
def question(): b = texts(); return b if any("last time" in t for t in b) else None
def tap(x, y): sh(f"input tap {x} {y}")
def crash():
    """A real mistake comes again at once and ends the program. A signal from outside does not under the translation from ARM, so the end is by hand"""
    p = pid(); sh(f"su 0 kill -11 {p}"); time.sleep(2); sh(f"su 0 kill -9 {p}"); until(lambda: pid() != p, 10); check("a crash is in the log, with the names of functions", "CRASH: signal 11" in log() and "dsf::" in log(), log()[-300:])


p = argparse.ArgumentParser(); p.add_argument("apk", nargs="?"); p.add_argument("--abi", default="arm64-v8a"); a = p.parse_args(); OUT.mkdir(exist_ok=True)
if a.apk: r = adb("install", "-r", "--abi", a.abi, a.apk, t=590); check("it installs over the old one", "Success" in r.stdout, r.stdout + r.stderr)
stop(); sh(f"pm clear {APP}"); start(); check("the first start loads the game", until(lambda: "/logs/" in sh(f"ls {HOME}/logs/*.log") and loaded(), 60)); check("it asks nothing", not question()); check("it begins with Potato", "level=potato" in sh(f"cat {HOME}/graphics.txt")); shot("menu")
crash(); start(); check("after a crash it asks", until(question, 30), list(texts())); time.sleep(6); check("6 s later it still answers", question() and "Not Responding" not in sh("dumpsys window windows"))
sh("input keyevent HOME"); time.sleep(2); start(); b = until(question, 20) or {}; check("the question is still there after home and back, with its two buttons", "OK" in b and "Log" in b, list(b)); shot("question")
if "OK" in b: tap(*b["OK"])
time.sleep(2); check("one question is enough", not question()); check("then the game loads", until(loaded, 60), log()[-300:])
time.sleep(2); tap(400, 444); time.sleep(4); (OUT / "two.sh").write_text(TWO, newline="\n"); adb("push", OUT / "two.sh", "/data/local/tmp/two.sh"); sh("su 0 sh /data/local/tmp/two.sh"); adb("pull", "/data/local/tmp/two.png", OUT / "two.png"); print("       look at two.png: gas and steering at once, the car drives to the right")
n = pid(); sh("input keyevent HOME"); time.sleep(3); start(); check("home and back while driving: the same program, the window is back", until(lambda: "the window is back" in log(), 15) and pid() == n, (n, pid())); time.sleep(1); shot("back"); check("no hang, no panic", not re.search("PANIC|HANG", log()))
crash(); start(); b = until(question, 30) or {}
if "Log" in b: tap(*b["Log"])
check("Log offers the text to another app", until(lambda: "ntentresolver" in sh("dumpsys window | grep mCurrentFocus"), 10)); sh("input keyevent BACK"); check("and the game goes on", until(loaded, 60)); stop()
print(f"{bad} WRONG" if bad else "OK"); sys.exit(bool(bad))
