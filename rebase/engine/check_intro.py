"""Tries what the original shows before its menu, and its main menu, in the real window beside the screen: python check_intro.py [ReDSF.exe]. The film is left to run to its end once and skipped once."""
import os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path
HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME
from trywindow import *

mute.mine()
SOURCE = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe"


def run(menu, what, *words):
    with tempfile.TemporaryDirectory(prefix="dsf-intro-", ignore_cleanup_errors=True) as tmp:
        [(Path(tmp) / d).mkdir() for d in ("config", "save")]
        exe = Path(tmp) / "ReDSF.exe"; shutil.copy(SOURCE, exe); shutil.copy(HERE / "third_party/SDL3/SDL3.dll", tmp); (Path(tmp) / "car-colours-150.png").write_bytes(b""); (Path(tmp) / "config/menu.txt").write_text(menu)
        p = subprocess.Popen([exe, *words], env={**os.environ, "DSF_ASIDE": "1", "DSF_INTRO": "1", "DSF_GAME_DIR": str(GAME)}, cwd=tmp)
        try:
            log = lambda: "".join(f.read_text(encoding="utf-8", errors="replace") for f in (Path(tmp) / "logs").glob(f"*_window_{p.pid}.log"))
            until(lambda: window(p.pid) and ("the intro begins" in log() or "fps" in title(window(p.pid))), 60); what(window(p.pid), log, p)
        finally: p.kill(); p.wait()


def whole(h, log, p):
    start = time.time(); check("nothing of the menu while the film runs", "the intro is over" not in log(), log()[-300:])
    check("the film runs to its end", until(lambda: "shown to its end" in log(), 20), log()[-400:]); film = time.time() - start; check("which takes about 12 s", 9 < film < 15, film)
    check("the legal screen goes by itself", until(lambda: "the intro is over" in log(), 9)); legal = time.time() - start - film; check("after 5 s", 4 < legal < 6.5, legal)
    start = time.time(); check("the menu", until(lambda: "driving" in log(), 20), log()[-300:]); print(f"loading after the intro: {time.time() - start:.1f} s")
    text = log(); check("the loading comes after it", text.find("the intro is over") < text.find("Reading the cars"), text[-400:])


def skipped(h, log, p):
    time.sleep(1); press(h, SPACE); time.sleep(.3); check("a key ends the film", log().count("on in the intro") == 1 and "the intro is over" not in log(), log()[-300:])
    press(h, SPACE); check("another one the legal screen", until(lambda: "the intro is over" in log(), 3)); check("the menu", until(lambda: "fps" in title(h), 30), log()[-300:]); time.sleep(.8); done = lambda: re.findall(r"the menu or a key: (.+)", log())
    press(h, ESC); time.sleep(.3); check("Esc does nothing in the main menu", done() == [] and p.poll() is None, done())
    press(h, DOWN, ENTER); check("the second row that can be chosen: the settings", until(lambda: done()[-1:] == ["Go(Settings)"], 3), done()); press(h, ESC, DOWN, ENTER); check("then the extras", until(lambda: done()[-1:] == ["Go(Extras)"], 3), done())
    press(h, ESC, UP, UP, ENTER); check("Story opens the ways to play", until(lambda: done()[-1:] == ["Go(Play)"], 3), done()); press(h, ENTER); check("free play drives", until(lambda: done()[-1:] == ["Close"], 3), done()); time.sleep(.5); press(h, ESC); time.sleep(.3)
    press(h, ENTER); time.sleep(.3); press(h, ESC); time.sleep(.3); check("the program lives", p.poll() is None)


def without(h, log, p):
    check("--skip-intros: the menu", until(lambda: "fps" in title(h), 60), log()[-300:]); check("and no intro before it", "the intro begins" not in log(), log()[-300:]); check("the switch is known", p.poll() is None)


def straight(h, log, p):
    check("--go and its friends: past the menu", until(lambda: "the switches:" in log(), 60), log()[-300:]); check("with the car, the place and the dare", re.search(r"the switches: car \d+, at -?\d+,-?\d+, dare 402", log()), re.findall("the switches.*", log())); check("without an intro", "the intro begins" not in log())
    check("it drives", until(lambda: "Hudson" in title(h) and "fps" in title(h), 20), title(h)); check("the settings stay as they were", not any("way=" in f.read_text(errors="replace") for f in Path(p.args[0]).parent.glob("config/window.txt")))


run("original", without, "--skip-intros"); run("modern", straight, "--car", "hudson", "--dare", "402", "--window", "1280x720", "--mute"); run("original", whole); run("original", skipped); run("modern", whole)
print("OK" if not bad else f"{len(bad)} WRONG"); sys.exit(bool(bad))
