"""Tries the real window: menu, styles, quality, cars and the free camera, with keys and mouse sent only to it: python check_window.py [ReDSF.exe]

Then twice more: with the best settings (DLSS 5, FSR 4 and generated pictures together, when the folder nr is there), and with a mistake made on purpose, which has to end the program and be in its log.
A copy of the program runs beside the screen (DSF_ASIDE) from a folder of its own, so the user's keyboard, settings and open window stay alone.
"""
import json, os, re, shutil, struct, subprocess, sys, tempfile, threading, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME
from trywindow import *

def log(q): return "".join(f.read_text(encoding="utf-8", errors="replace") for f in (Path(tmp) / "logs").glob(f"*_window_{q.pid}.log"))


def read(path):
    try:
        return path.read_text()
    except FileNotFoundError:
        return ""


def drawn(p, pattern):
    until(lambda: p.poll() is not None or ((h := window(p.pid)) and re.search(pattern, title(h))), 30)
    return window(p.pid)


mute.mine()  # rule 3 of AGENTS.md
with tempfile.TemporaryDirectory(prefix="dsf-window-", ignore_cleanup_errors=True) as tmp:
    [(Path(tmp) / d).mkdir() for d in ("config", "save")]
    exe = Path(tmp) / "ReDSF.exe"; shutil.copy(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe", exe); shutil.copy(HERE / "third_party/SDL3/SDL3.dll", tmp); (Path(tmp) / "car-colours-150.png").write_bytes(b"")  # no small pictures here: they take half a minute
    out = subprocess.run([exe, "--pads", "0.3"], capture_output=True, text=True, timeout=20).stdout; check("SDL3 starts", "SDL3: ready" in out, out); print("      " + out.strip().replace("\n", "; "))
    env = {**os.environ, "DSF_ASIDE": "1", "DSF_PHOTOS": str(Path(tmp) / "photos"), "DSF_GAME_DIR": str(GAME), "DSF_DISCORD": f"123,dsf-test-{os.getpid()}-"}; told = []; threading.Thread(target=discord, args=(f"dsf-test-{os.getpid()}-", told), daemon=True).start(); p = subprocess.Popen([exe], env=env, cwd=tmp); saved = Path(tmp) / "config/graphics.txt"
    try:
        h = drawn(p, "fps")
        check("the window opens and draws", h and "fps" in title(h), h and title(h))
        def part(name):
            match = re.search(rf"\[{name}\]\n((?:[^\[].*\n)*)", read(saved))
            return match[1] if match else ""

        look = lambda: next((m.group(1) for _ in range(20) if (m := re.match(r"look=(\w+)", saved.read_text())) or time.sleep(0.05)), "")  # empty for a moment while the program writes it
        done = lambda: re.findall(r"the menu or a key: (.+)", log(p))
        window_file = Path(tmp) / "config/window.txt"
        stands = lambda: read(window_file).split()
        n = len(done())
        press(h, ENTER, ENTER)
        closed = until(lambda: "Close" in done()[n:], 5)
        check("Drive on the first screen", closed and p.poll() is None and "fps" in title(h), title(h))
        menu(h, "Graphics"); press(h, RIGHT); check("menu, graphics, next style: Original", look() == "original", saved.read_text()[:40])
        press(h, RIGHT); check("next style: Console", look() == "console"); press(h, DOWN, LEFT, LEFT, LEFT); check("quality down to Potato", "scale=0.5\n" in part("console") and "detail=0\n" in part("console"), part("console")); check("the other styles keep theirs", "scale=1\n" in part("original") and "scale=1\n" in part("modern2"))
        press(h, RIGHT, RIGHT, RIGHT, UP, RIGHT); check("quality up again, style Modern", look() == "modern2" and "scale=1\n" in part("console"))
        press(h, *[DOWN] * 6, ENTER); check("Advanced is locked while a level is chosen", "Go(More)" not in done(), done()[-3:])
        press(h, *[UP] * 5, RIGHT, RIGHT)
        until(lambda: "level=custom" in part("modern2"), 5)
        check("quality up to Custom", "level=custom" in part("modern2"), part("modern2"))
        press(h, *[DOWN] * 5, ENTER, DOWN, LEFT, ESC)
        until(lambda: done()[-2:-1] == ["Go(More)"] and "scale=1\n" in part("modern2"), 5)
        check("Advanced opens and changes the drawn size", done()[-2:-1] == ["Go(More)"] and "scale=1\n" in part("modern2"), done()[-3:])
        press(h, *[UP] * 5, LEFT, LEFT)
        until(lambda: "level=ultra" in part("modern2") and "detail=3" in part("own modern2"), 5)
        check("down to Ultra; what was set in Custom is kept", "level=ultra" in part("modern2") and "detail=3" in part("own modern2"), saved.read_text())
        press(h, ESC, DOWN, ENTER, RIGHT)
        check("nothing changes before Apply", not window_file.exists())
        press(h, DOWN, DOWN, ENTER)
        until(lambda: stands() == ["way=full", "size=auto"], 5)
        check("fullscreen is kept", stands() == ["way=full", "size=auto"], done()[-3:])
        press(h, UP, UP, LEFT, DOWN, DOWN, ENTER)
        until(lambda: stands() == ["way=window", "size=auto"], 5)
        check("a window again", stands() == ["way=window", "size=auto"], stands())
        n = len(done())
        press(h, UP, ENTER)
        until(lambda: "Go(Sizes)" in done()[n:], 5)
        press(h, DOWN, ENTER, ENTER)
        until(lambda: re.fullmatch(r"size=\d+x\d+", " ".join(stands()[1:])), 5)
        check("a size from the list, then Apply", re.fullmatch(r"size=\d+x\d+", " ".join(stands()[1:])) and "Go(Sizes)" in done()[-3:], (stands(), done()[-4:]))
        n = len(done())
        press(h, UP, ENTER)
        until(lambda: "Go(Sizes)" in done()[n:], 5)
        press(h, UP, ENTER, ENTER)
        until(lambda: stands()[1:2] == ["size=auto"], 5)
        check("and back to all of the desktop", stands()[1:2] == ["size=auto"], (stands(), done()[-4:]))
        press(h, ESC)
        car = lambda: (title(h).split("|") + [""])[1]
        was, n = car(), len(done())
        press(h, ESC, *[UP] * 6, ENTER)
        until(lambda: "Go(Cars)" in done()[n:], 5)
        press(h, DOWN, ENTER)
        until(lambda: any(act.startswith("Go(Make(") for act in done()[n:]), 5)
        press(h, ENTER)
        now = until(lambda: (name := car()) and name != was and name, 5)
        check("another car from its tile", now and now != was, car())
        press(h, ESC, ESC, ESC); press(h, W, hold=1.5); check("back to the car and driving", p.poll() is None)
        n = len(done()); menu(h, "Photo and film"); press(h, DOWN, ENTER); press(h, W, hold=.4); press(h, SPACE, B); check("free camera there and back", done()[n:] == ["Go(Create)", "Fly", "Fly"], done()[n:])
        kept = lambda: list((Path(tmp) / "photos").glob("*.png"))
        set_ = lambda: saved.read_text()
        n, before = len(done()), set_()
        menu(h, "Photo and film"); press(h, ENTER)
        until(lambda: "Photo(Open)" in done()[n:], 5)
        press(h, SPACE, Z); press(h, W, hold=.2); click(h, 640, 300)
        first_photo = until(kept, 20)  # The filename is reserved before PNG encoding starts.
        press(h, TAB, DOWN, RIGHT); press(h, *[DOWN] * 6, RIGHT, RIGHT); press(h, *[DOWN] * 2, RIGHT); press(h, ESC, ENTER)
        written = until(lambda: log(p).count("  Kept: ") >= 2, 20)
        # If both shots have the same timestamp, the first filename can sort last.
        pictures = sorted(kept(), key=lambda f: f not in first_photo)
        sizes = [struct.unpack(">II", f.read_bytes()[16:24]) for f in pictures] if written else []
        check("photo mode: two pictures, the second twice as large", len(sizes) == 2 and sizes[1] == tuple(2 * x for x in sizes[0]), sizes)
        acts = done()[n:]
        press(h, ESC)  # leads back to the car
        until(lambda: done()[-1:] == ["Photo(Leave)"], 5)
        check("photo mode: what it did, and the settings are as before", acts[:4] == ["Go(Create)", "Photo(Open)", "Photo(Round)", "Photo(Take)"] and "Photo(Size(1))" in acts and "Photo(Soft(2))" in acts and any(a.startswith("Look(") for a in acts) and done()[-1] == "Photo(Leave)" and set_() == before, done()[n:])
        n = len(done()); press(h, B, E, M, M, CTRL, ALT, W, LEFT, UP); check("keys: camera, next song, music off and on", done()[n:] == ["Camera", "Skip(1)", "Pause", "Pause"], done()[n:])
        n = len(done()); press(h, SHIFT, hold=.3)
        time.sleep(1)  # Exercise the controls after the ascent animation.
        press(h, UP, DOWN, Z)
        time.sleep(3)  # Give any unexpected action time to appear after releasing Shift.
        check("Shift goes up, Z back; letting the key go after the way up does nothing", done()[n:] == ["Shift", "Flip"], done()[n:])
        n = len(done()); click(h, 640, 300)
        time.sleep(1.5)  # The second press must happen after the mouse-triggered ascent.
        press(h, SHIFT)
        until(lambda: len(done()) >= n + 2, 5)
        check("the mouse goes up too, the second press takes", done()[n:] == ["Shift", "Shift"], done()[n:])
        press(h, Z)
        time.sleep(3)  # Let the descent finish before trying the old driving keys.
        n, was = len(done()), look(); press(h, F2, 0x2E, 0x13, 0x25, 0x26, 0x2F, 0x23, 0x31, 0x58); check("our old keys do nothing", done()[n:] == [] and look() == was, done()[n:])
        n = len(done())
        for row in MAIN[4:10] + SETTINGS + MAIN[11:13]: menu(h, row); press(h, ESC, ESC, *[ESC] * (row in SETTINGS))
        check("every page opens from the menu", done()[n:] == [x for p in ("Cars", "Garages", "Places", "Dares", "World", "Create", "Settings Graphics", "Settings Resolution", "Settings Music", "Settings Controls", "Settings View", "Settings Language", "Mods", "About") for x in (*[f"Go({q})" for q in p.split()], "Close")], done()[n:])
        n = len(done()); menu(h, "Weather and traffic"); press(h, DOWN, ENTER, ESC, ESC)
        time.sleep(5)  # Let the clock run before checking for lighting errors.
        menu(h, "Weather and traffic"); press(h, DOWN, ENTER, ESC, ESC); check("time passes, then stands again", done()[n:] == ["Go(World)", "Loud(6, 10)", "Close", "Go(World)", "Loud(6, 0)", "Close"] and p.poll() is None and "light of the hour" not in log(p), done()[n:])
        press(h, ESC); click(h, 200, 454); click(h, 200, 146); click(h, 400, 146); check("the mouse opens Graphics and changes the style", look() != "modern2", look())
        n = len(done()); press(h, ESC, ESC, ESC)
        until(lambda: "Close" in done()[n:], 5)
        print("      " + title(h))
        menu(h, "Cars"); until(lambda: any("Choosing a car" in json.dumps(m[1]) for m in told), 15); press(h, ESC, ESC)  # Discord takes a change only every 5 s
        lines = [m[1]["args"]["activity"] for m in told if m[0] == 1]; check("the status for Discord", told and told[0] == (0, {"v": 1, "client_id": "123"}) and len(lines) > 1 and lines[0]["details"] == "Looking at the city" and lines[-1]["details"] != lines[0]["details"] and "Choosing a car" in [l["details"] for l in lines] and "film tokens" in lines[0]["assets"]["large_text"] and len(lines[0]["buttons"]) == 2, told)
        # the page of the music is longer than the screen: a slider goes where it is clicked, the mouse chooses a row without a click, the wheel scrolls and the row under the mouse is the one that is clicked
        n = len(done()); extra = Path(tmp) / "config/beyond.txt"; none = not extra.exists(); menu(h, "Mods"); press(h, ENTER, ENTER, DOWN, DOWN, ENTER); until(lambda: extra.exists() and "sunny" in read(extra), 5); on = read(extra).split(); press(h, ENTER, UP, UP, ENTER, ESC, ESC, ESC)
        until(lambda: done()[-1:] == ["Close"], 5); check("beyond the original: all off at first, on and off again, kept", none and on == ["free-mouse", "sunny-start"] and read(extra) == "" and done()[n:] == ["Go(Mods)", "Go(Beyond)", "Beyond(0)", "Beyond(2)", "Beyond(2)", "Beyond(0)", "Close"], (none, on, done()[n:]))
        menu(h, "Sound and music"); click(h, 358, 172); point(h, 200, 200); point(h, 200, 172); press(h, RIGHT)
        user.PostMessageW(h, 0x20A, (-240 & 0xFFFF) << 16, 0)  # The click is queued after the wheel for the same window.
        click(h, 200, 594); press(h, ESC, ESC, ESC)
        press(h, ESC, UP, ENTER)
        try: check("Exit in the menu ends the program", p.wait(5) == 0)
        except subprocess.TimeoutExpired: check("Exit in the menu ends the program", False)
    finally:
        if p.poll() is None: p.kill(); p.wait()
    first = log(p); odd = [w for w in ("graphics card: ", "loaded; ", "driving", "Exit in the menu", "ended") if w not in first] + [l for l in first.splitlines() if re.search("PANIC|HANG|CRASH", l)]; check("the log of a good drive", not odd, f"{odd}\n{first[:3000]}")
    acts = re.findall(r"the menu or a key: (.+)", first); check("the mouse in a long menu: slider, choice, wheel", any(acts[i:i + 3] == ["Loud(0, 5)", "Loud(0, 6)", "Song(15)"] for i in range(len(acts))), acts[-8:])
    nr = HERE / "nr"; saved.write_text("look=modern2\n[modern2]\nquality=best\n[console]\n"); env.pop("DSF_DISCORD")
    if nr.is_dir(): env["DSF_NR_DIR"] = str(nr)
    p = subprocess.Popen([exe], env=env, cwd=tmp)
    try:
        want = r"DLSS 5 [\d.]+ ms" if nr.is_dir() else "fps"; h = drawn(p, "fps"); h and press(h, ENTER, ENTER); h = drawn(p, want)
        check("the best settings draw", h and re.search(want, title(h)), h and title(h)); seen = set()
        end = time.monotonic() + 6
        # Observe the best settings for the full interval, even after six distinct titles.
        while time.monotonic() < end and p.poll() is None: seen.add(title(h)); time.sleep(.25)
        text = log(p); check("and go on drawing", p.poll() is None and len(seen) > 5 and "PANIC" not in text and "HANG" not in text, f"{len(seen)} titles; {text[-900:]}"); print("      " + title(h))
        menu(h, "Graphics")  # a generated picture waits for its turn while the pictures are replaced: until 2026-12-28 this crashed in the graphics driver
        for n in range(9):
            # Vary the pause so settings changes hit different frames in flight.
            press(h, DOWN, LEFT, LEFT, RIGHT, RIGHT, UP); time.sleep(.25 + n % 5 * .03)
            if p.poll() is not None: break
        check("changing the quality again and again while it draws", p.poll() is None and "CRASH" not in log(p), log(p)[-900:])
        # the other look of the menu, while the city keeps its own. The switch is the last row of the settings. Then the first page of the game, Settings, Graphics as its list, the button Back and the switch again
        n = len(done()); chosen = Path(tmp) / "config/menu.txt"; none = not chosen.exists(); press(h, ESC, UP, RIGHT); until(lambda: read(chosen) == "original", 5); time.sleep(1); was = (read(chosen), look()); press(h, ESC); time.sleep(.5)
        press(h, DOWN, DOWN, DOWN, ENTER, ENTER); time.sleep(.5); click(h, 484, 589); time.sleep(.3); press(h, *[DOWN] * 7, LEFT); until(lambda: read(chosen) == "modern", 5)
        check("the menu of the game and back, the look of the city stays", none and was == ("original", "modern2") and read(chosen) == "modern" and look() == "modern2" and done()[n:] == ["Ui(1)", "Go(Settings)", "Go(Graphics)", "Ui(0)"], (none, was, read(chosen), done()[n:]))
    finally:
        if p.poll() is None: p.kill(); p.wait()
    p = subprocess.Popen([exe], env={**env, "DSF_BREAK": "1"}, cwd=tmp, stderr=subprocess.DEVNULL)
    try: code = p.wait(30)
    except subprocess.TimeoutExpired: code = "it hangs"; p.kill(); p.wait()
    text = log(p); check("a mistake ends the program and is in the log", code == 101 and "PANIC: " in text and "asked for by DSF_BREAK" in text, f"{code}; {text[-600:]}")
print("OK" if not bad else f"{len(bad)} wrong"); sys.exit(bool(bad))
