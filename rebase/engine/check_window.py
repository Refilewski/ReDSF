"""Tries the real window: menu, styles, quality, cars and the free camera, with keys and mouse sent only to it: python check_window.py [ReDSF.exe]

Then twice more: with the best settings (DLSS 5, FSR 4 and generated pictures together, when the folder nr is there), and with a mistake made on purpose, which has to end the program and be in its log.
A copy of the program runs beside the screen (DSF_ASIDE) from a folder of its own, so the user's keyboard, settings and open window stay alone.
"""
import _winapi, ctypes, json, os, re, shutil, struct, subprocess, sys, tempfile, threading, time
from ctypes import wintypes
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
from paths import GAME

user = ctypes.windll.user32; user.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))  # otherwise Windows scales the places of the clicks
user.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, ctypes.c_size_t, ctypes.c_ssize_t)
UP, DOWN, LEFT, RIGHT, ENTER, ESC, F2, W, B, E, Z, SPACE, SHIFT, CTRL, ALT, M = 0x148, 0x150, 0x14B, 0x14D, 0x1C, 0x01, 0x3C, 0x11, 0x30, 0x12, 0x2C, 0x39, 0x2A, 0x1D, 0x38, 0x32
MAIN = ["Resume", "Shift", "Repair the car", "Back to start", "Cars", "Garages", "Places", "Weather and traffic", "Photo and film", "Graphics", "Sound and music", "Controls", "View and instruments", "Mods", "About", "Exit"]  # the menu while driving
bad = []


def check(what, ok, seen=""): print(f"{'ok    ' if ok else 'WRONG '} {what} {'' if ok else seen}", flush=True); ok or bad.append(what)


def window(pid):
    found = []; kind = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def see(h, _):
        p = wintypes.DWORD(); user.GetWindowThreadProcessId(h, ctypes.byref(p)); name = ctypes.create_unicode_buffer(64); user.GetClassNameW(h, name, 64)
        if p.value == pid and name.value == "dsf": found.append(h)
        return True
    user.EnumWindows(kind(see), 0); return found[0] if found else None


def title(h): t = ctypes.create_unicode_buffer(400); user.GetWindowTextW(h, t, 400); return t.value


def press(h, *keys, hold=.03):
    for k in keys:
        l = (k & 0xFF) << 16 | (k >> 8 & 1) << 24 | 1; user.PostMessageW(h, 0x100, 0, l); time.sleep(hold); user.PostMessageW(h, 0x101, 0, l | 3 << 30); time.sleep(.05)


def menu(h, row): press(h, ESC, *[DOWN] * MAIN.index(row), ENTER); time.sleep(.2)


def click(h, x, y): at = y << 16 | x; user.PostMessageW(h, 0x200, 0, at); user.PostMessageW(h, 0x201, 1, at); user.PostMessageW(h, 0x202, 0, at); time.sleep(.15)


def point(h, x, y): user.PostMessageW(h, 0x200, 0, y << 16 | x); time.sleep(.15)


def discord(name, got):
    """Stands for Discord: takes the messages of the program and answers each"""
    pipe = _winapi.CreateNamedPipe(rf"\\.\pipe\{name}0", _winapi.PIPE_ACCESS_DUPLEX, _winapi.PIPE_WAIT, 1, 65536, 65536, 0, _winapi.NULL); _winapi.ConnectNamedPipe(pipe, overlapped=False)
    try:
        while True:
            kind, size = struct.unpack("<II", _winapi.ReadFile(pipe, 8)[0]); got.append((kind, json.loads(_winapi.ReadFile(pipe, size)[0]))); a = b'{"cmd":"DISPATCH","evt":"READY"}'; _winapi.WriteFile(pipe, struct.pack("<II", 1, len(a)) + a)
    except OSError: pass  # the program has ended


def log(q): return "".join(f.read_text(encoding="utf-8", errors="replace") for f in (Path(tmp) / "logs").glob(f"*_window_{q.pid}.log"))


with tempfile.TemporaryDirectory(prefix="dsf-window-", ignore_cleanup_errors=True) as tmp:
    exe = Path(tmp) / "ReDSF.exe"; shutil.copy(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe", exe); shutil.copy(HERE / "third_party/SDL3/SDL3.dll", tmp); (Path(tmp) / "car-icons-150.png").write_bytes(b"")  # no small pictures here: they take half a minute
    out = subprocess.run([exe, "--pads", "0.3"], capture_output=True, text=True, timeout=20).stdout; check("SDL3 starts", "SDL3: ready" in out, out); print("      " + out.strip().replace("\n", "; "))
    env = {**os.environ, "DSF_ASIDE": "1", "DSF_PHOTOS": str(Path(tmp) / "photos"), "DSF_GAME_DIR": str(GAME), "DSF_DISCORD": f"123,dsf-test-{os.getpid()}-"}; told = []; threading.Thread(target=discord, args=(f"dsf-test-{os.getpid()}-", told), daemon=True).start(); p = subprocess.Popen([exe], env=env, cwd=tmp); saved = Path(tmp) / "graphics.txt"
    try:
        end = time.time() + 30; h = None
        while time.time() < end and not (h and "fps" in title(h)): time.sleep(.2); h = window(p.pid)
        check("the window opens and draws", h and "fps" in title(h), h and title(h)); part = lambda n: re.search(rf"\[{n}\]\n((?:[^\[].*\n)*)", saved.read_text()).group(1); look = lambda: re.match(r"look=(\w+)", saved.read_text()).group(1)
        press(h, ENTER); time.sleep(.8); check("Drive on the first screen", p.poll() is None and "fps" in title(h), title(h))
        menu(h, "Graphics"); press(h, RIGHT); check("menu, graphics, next style: Original", look() == "original", saved.read_text()[:40])
        press(h, RIGHT); check("next style: Console", look() == "console"); press(h, DOWN, LEFT, LEFT, LEFT); check("quality down to Potato", "scale=0.5\n" in part("console") and "detail=0\n" in part("console"), part("console")); check("the other styles keep theirs", "scale=1\n" in part("original") and "scale=1\n" in part("modern2"))
        press(h, RIGHT, RIGHT, RIGHT, UP, RIGHT); check("quality up again, style Modern", look() == "modern2" and "scale=1\n" in part("console")); time.sleep(.5)
        done = lambda: re.findall(r"the menu or a key: (.+)", log(p)); stands = lambda: (Path(tmp) / "window.txt").read_text().split()
        press(h, *[DOWN] * 4, ENTER); check("Advanced is locked while a level is chosen", "Go(More)" not in done(), done()[-3:]); press(h, UP, UP, UP, RIGHT, RIGHT); time.sleep(1); check("quality up to Custom", "level=custom" in part("modern2"), part("modern2"))
        press(h, *[DOWN] * 3, ENTER, DOWN, LEFT, ESC); time.sleep(1); check("Advanced opens and changes the drawn size", done()[-2] == "Go(More)" and "scale=1\n" in part("modern2"), done()[-3:]); press(h, UP, UP, UP, LEFT, LEFT); time.sleep(1); check("down to Ultra; what was set in Custom is kept", "level=ultra" in part("modern2") and "detail=3" in part("own modern2"), saved.read_text())
        press(h, *[DOWN] * 4, ENTER, RIGHT); check("nothing changes before Apply", not (Path(tmp) / "window.txt").exists()); press(h, DOWN, DOWN, ENTER); time.sleep(.5); check("fullscreen is kept", stands() == ["way=full", "size=auto"], done()[-3:]); press(h, UP, UP, LEFT, DOWN, DOWN, ENTER); time.sleep(.5); check("a window again", stands() == ["way=window", "size=auto"], stands())
        press(h, UP, ENTER); time.sleep(.2); press(h, DOWN, ENTER, ENTER); time.sleep(.5); check("a size from the list, then Apply", re.fullmatch(r"size=\d+x\d+", stands()[1]) and "Go(Sizes)" in done()[-3:], (stands(), done()[-4:])); press(h, UP, ENTER); time.sleep(.2); press(h, UP, ENTER, ENTER); time.sleep(.5); check("and back to all of the desktop", stands()[1] == "size=auto", (stands(), done()[-4:])); press(h, ESC)
        was = title(h).split("|")[1]; press(h, ESC, *[UP] * 5, ENTER); time.sleep(.3); press(h, DOWN, ENTER); time.sleep(.3); press(h, ENTER); time.sleep(1.5); now = title(h).split("|")[1]; check("another car from its tile", now != was, now)
        press(h, ESC, ESC, ESC); press(h, W, hold=1.5); check("back to the car and driving", p.poll() is None)
        done = lambda: re.findall(r"the menu or a key: (.+)", log(p)); n = len(done()); menu(h, "Photo and film"); press(h, DOWN, ENTER); press(h, W, hold=.4); press(h, SPACE, B); check("free camera there and back", done()[n:] == ["Go(Create)", "Fly", "Fly"], done()[n:])
        kept = lambda: sorted((Path(tmp) / "photos").glob("*.png")); set_ = lambda: saved.read_text(); n, before = len(done()), set_(); menu(h, "Photo and film"); press(h, ENTER); time.sleep(.3); press(h, SPACE, Z); press(h, W, hold=.2); click(h, 640, 300); time.sleep(1.5)
        press(h, ESC, DOWN, RIGHT); press(h, *[DOWN] * 6, RIGHT, RIGHT); press(h, *[DOWN] * 2, RIGHT); press(h, ESC, ENTER); end = time.time() + 20
        while time.time() < end and (len(kept()) < 2 or not kept()[1].stat().st_size): time.sleep(.2)
        sizes = [struct.unpack(">II", f.read_bytes()[16:24]) for f in kept()]; check("photo mode: two pictures, the second twice as large", len(sizes) == 2 and sizes[1] == tuple(2 * x for x in sizes[0]), sizes); acts = done()[n:]; press(h, B); time.sleep(.4)
        check("photo mode: what it did, and the settings are as before", acts[:4] == ["Go(Create)", "Photo(Open)", "Photo(Round)", "Photo(Take)"] and "Photo(Size(1))" in acts and "Photo(Soft(2))" in acts and any(a.startswith("Look(") for a in acts) and done()[-1] == "Photo(Leave)" and set_() == before, done()[n:])
        n = len(done()); press(h, B, E, M, M, CTRL, ALT, W, LEFT, UP); check("keys: camera, next song, music off and on", done()[n:] == ["Camera", "Skip(1)", "Pause", "Pause"], done()[n:])
        n = len(done()); press(h, SHIFT, hold=.3); time.sleep(1); press(h, UP, DOWN, Z); time.sleep(3); check("Shift goes up, Z back; letting the key go after the way up does nothing", done()[n:] == ["Shift", "Flip"], done()[n:])
        n = len(done()); click(h, 640, 300); time.sleep(1.5); press(h, SHIFT); time.sleep(.5); check("the mouse goes up too, the second press takes", done()[n:] == ["Shift", "Shift"], done()[n:]); press(h, Z); time.sleep(3)
        n, was = len(done()), look(); press(h, F2, 0x2E, 0x13, 0x25, 0x26, 0x2F, 0x23, 0x31, 0x58); check("our old keys do nothing", done()[n:] == [] and look() == was, done()[n:])
        n = len(done())
        for row in MAIN[4:15]: menu(h, row); press(h, ESC, ESC)
        check("every page opens from the menu", done()[n:] == [x for p in ("Cars", "Garages", "Places", "World", "Create", "Graphics", "Music", "Controls", "View", "Mods", "About") for x in (f"Go({p})", "Close")], done()[n:])
        n = len(done()); menu(h, "Weather and traffic"); press(h, DOWN, ENTER, ESC, ESC); time.sleep(5); menu(h, "Weather and traffic"); press(h, DOWN, ENTER, ESC, ESC); check("time passes, then stands again", done()[n:] == ["Go(World)", "Loud(6, 10)", "Close", "Go(World)", "Loud(6, 0)", "Close"] and p.poll() is None and "light of the hour" not in log(p), done()[n:])
        press(h, ESC); click(h, 200, 426); click(h, 400, 146); check("the mouse opens Graphics and changes the style", look() != "modern2", look()); press(h, ESC, ESC); time.sleep(.7); print("      " + title(h))
        lines = [m[1]["args"]["activity"] for m in told if m[0] == 1]; check("the status for Discord", told and told[0] == (0, {"v": 1, "client_id": "123"}) and len(lines) > 1 and lines[0]["details"] == "Looking at the city" and lines[-1]["details"] != lines[0]["details"], told)
        # the page of the music is longer than the screen: a slider goes where it is clicked, the mouse chooses a row without a click, the wheel scrolls and the row under the mouse is the one that is clicked
        menu(h, "Sound and music"); click(h, 358, 172); point(h, 200, 200); point(h, 200, 172); press(h, RIGHT); user.PostMessageW(h, 0x20A, (-240 & 0xFFFF) << 16, 0); time.sleep(.2); click(h, 200, 594); press(h, ESC, ESC)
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
        end = time.time() + 30; h = None; want = r"DLSS 5 [\d.]+ ms" if nr.is_dir() else "fps"
        while time.time() < end and p.poll() is None and not (h and re.search(want, title(h))): time.sleep(.2); h = window(p.pid)
        check("the best settings draw", h and re.search(want, title(h)), h and title(h)); seen = set()
        press(h, ENTER); end = time.time() + 6
        while time.time() < end and p.poll() is None: seen.add(title(h)); time.sleep(.25)
        text = log(p); check("and go on drawing", p.poll() is None and len(seen) > 5 and "PANIC" not in text and "HANG" not in text, f"{len(seen)} titles; {text[-900:]}"); print("      " + title(h))
        menu(h, "Graphics")  # a generated picture waits for its turn while the pictures are replaced: until 2026-12-28 this crashed in the graphics driver
        for n in range(9):
            press(h, DOWN, LEFT, LEFT, RIGHT, RIGHT, UP); time.sleep(.25 + n % 5 * .03)
            if p.poll() is not None: break
        check("changing the quality again and again while it draws", p.poll() is None and "CRASH" not in log(p), log(p)[-900:])
    finally:
        if p.poll() is None: p.kill(); p.wait()
    p = subprocess.Popen([exe], env={**env, "DSF_BREAK": "1"}, cwd=tmp, stderr=subprocess.DEVNULL)
    try: code = p.wait(30)
    except subprocess.TimeoutExpired: code = "it hangs"; p.kill(); p.wait()
    text = log(p); check("a mistake ends the program and is in the log", code == 101 and "PANIC: " in text and "asked for by DSF_BREAK" in text, f"{code}; {text[-600:]}")
print("OK" if not bad else f"{len(bad)} wrong"); sys.exit(bool(bad))
