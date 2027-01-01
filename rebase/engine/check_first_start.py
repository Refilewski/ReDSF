"""Tries the program alone, as someone who has just downloaded it: python check_first_start.py [ReDSF.exe]

From an empty folder: it asks for the folder of the game, refuses a wrong one, takes the right one, starts and remembers it. The windows with questions show up on the screen for a few seconds.
"""
import ctypes, os, shutil, subprocess, sys, tempfile, time
from ctypes import wintypes
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME

user = ctypes.windll.user32; bad = []; ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
user.SendMessageW.argtypes = (wintypes.HWND, wintypes.UINT, ctypes.c_size_t, ctypes.c_wchar_p); user.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, ctypes.c_size_t, ctypes.c_ssize_t)


def check(what, ok, seen=""): print(f"{'ok    ' if ok else 'WRONG '} {what} {'' if ok else seen}", flush=True); ok or bad.append(what)
def kind(h): b = ctypes.create_unicode_buffer(64); user.GetClassNameW(h, b, 64); return b.value
def text(h): b = ctypes.create_unicode_buffer(600); user.GetWindowTextW(h, b, 600); return b.value


def windows(pid, cls):
    found = []
    def see(h, _):
        p = wintypes.DWORD(); user.GetWindowThreadProcessId(h, ctypes.byref(p))
        if p.value == pid and kind(h) == cls and user.IsWindowVisible(h): found.append(h)
        return True
    user.EnumWindows(ENUM(see), 0); return found


def inside(h): found = []; user.EnumChildWindows(h, ENUM(lambda c, _: found.append(c) or True), 0); return found


def wait(what, seconds=15):
    end = time.time() + seconds
    while time.time() < end:
        if r := what(): return r
        time.sleep(.1)


def dialog(pid, has):
    """A window with a question that has a control of this class or a text with these words"""
    return wait(lambda: next((h for h in windows(pid, "#32770") if any(kind(c) == has or has in text(c) for c in inside(h))), None))


def answer(h, number): user.PostMessageW(h, 0x111, number, 0); wait(lambda: not user.IsWindow(h), 5)


def point(pid, folder):
    line = lambda h: next((c for c in inside(h) if kind(c) == "Edit" and user.GetDlgCtrlID(c) == 1152), None)  # the line "Folder:", not the address or the search
    h = wait(lambda: next((h for h in windows(pid, "#32770") if line(h)), None)); check("asks for the folder", h, [(kind(c), user.GetDlgCtrlID(c)) for w in windows(pid, "#32770") for c in inside(w)][:40])
    if h: time.sleep(1); user.SendMessageW(line(h), 0xC, 0, str(folder)); time.sleep(.3); user.PostMessageW(next(c for c in inside(h) if user.GetDlgCtrlID(c) == 1), 0xF5, 0, 0); wait(lambda: not user.IsWindow(h), 5)


mute.mine()  # rule 3 of AGENTS.md
with tempfile.TemporaryDirectory(prefix="dsf-first-", ignore_cleanup_errors=True) as tmp:
    tmp = Path(tmp); exe = tmp / "ReDSF.exe"; shutil.copy(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe", exe); (tmp / "car-colours-150.png").write_bytes(b""); (tmp / "wrong").mkdir()
    env = {k: v for k, v in os.environ.items() if not k.startswith("DSF_") or k in ("DSF_GPU", "DSF_TIMES")} | {"DSF_ASIDE": "1", "ProgramFiles(x86)": str(tmp)}; p = subprocess.Popen([exe], env=env, cwd=tmp)  # no shops here, so it has to ask
    try:
        point(p.pid, tmp / "wrong"); h = dialog(p.pid, "is not there"); check("a wrong folder: says which file is missing", h); h and answer(h, 6)
        point(p.pid, GAME); h = wait(lambda: next((h for h in windows(p.pid, "dsf") if "fps" in text(h)), None), 30); check("the right folder: starts and draws", h); note = tmp / "config/game-folder.txt"; check("remembers the folder", note.is_file() and Path(note.read_text("utf8")) == GAME, note.is_file())
        if h: user.PostMessageW(h, 0x10, 0, 0); p.wait(10)
        p = subprocess.Popen([exe], env=env, cwd=tmp); check("the second start does not ask", wait(lambda: any("fps" in text(h) for h in windows(p.pid, "dsf")), 30))
        p.kill(); p.wait(); shown = lambda: next((h for h in windows(p.pid, "dsf") if "fps" in text(h)), None); mine = tmp / "config/graphics.txt"; asked = tmp / "config/driver-asked.txt"
        def logged(): return max((tmp / "logs").glob("*_window_*.log")).read_text("utf8", "replace")
        # an old driver: asked once, No starts the game. Then the settings for this computer, and Done keeps them
        for f in (mine, asked): f.unlink(missing_ok=True)
        first = env | {"DSF_SETUP": "page", "DSF_DRIVER": "old"}; p = subprocess.Popen([exe], env=first, cwd=tmp); h = dialog(p.pid, "?"); said = " ".join(text(c) for c in inside(h)) if h else ""; check("an old driver is asked about", h and "http" not in said, said); h and answer(h, 7)
        h = wait(shown, 30); check("No: the game starts", h); check("the driver is remembered", asked.is_file())
        if h:
            time.sleep(float(os.environ.get("DSF_WAIT", 6))); kept = lambda: mine.read_text("utf8") if mine.is_file() else ""
            def go(*codes): [(user.PostMessageW(h, m, 0, l), time.sleep(.06)) for c in codes for m, l in ((0x100, c << 16 | 0x1000001), (0x101, c << 16 | 0xC1000001))]; time.sleep(.3)
            up, left, right, down = 0x48, 0x4B, 0x4D, 0x50; check("the mode is left alone, dynamic resolution is on", kept().startswith("look=modern") and "hold=60" in kept(), kept()[:200])
            go(down, down, down, left, left); check("dynamic resolution can be switched off", "hold=0\n" in kept() and "hold=60" not in kept(), kept()[-300:])
            go(up, up, right); check("and stays off in another mode", not kept().startswith("look=modern") and "hold=60" not in kept(), kept()[:200]); go(up)
            [(user.PostMessageW(h, m, 0x26, l), time.sleep(.1)) for m, l in ((0x100, 0x1480001), (0x101, 0xC1480001))]; time.sleep(.3)  # up from the first row: the last one, Done
            [(user.PostMessageW(h, m, 0x0D, l), time.sleep(.1)) for m, l in ((0x100, 0x1C0001), (0x101, 0xC01C0001))]; check("Done keeps the settings", wait(lambda: "a key: Settled" in logged() and mine.is_file(), 5), logged()[-600:]); print("       ", next((l for l in logged().splitlines() if "loaded; " in l), "")[:40].strip(), "|", *[l.strip() for l in logged().splitlines() if "instead" in l or "graphics card: " in l or " fps" in l])
        p.kill(); p.wait(); p = subprocess.Popen([exe], env=first, cwd=tmp); check("the second start asks nothing", wait(shown, 30) and not windows(p.pid, "#32770")); time.sleep(1); check("and has no first settings", "First settings" not in logged() and "Settled" not in logged()); check("but the usual loading screen", "the loading screen:" in logged() and "the screen of the installation" not in logged(), logged()[-400:])
        # the questions on the screen of the installation: it waits for them, makes the films, keeps the answers
        p.kill(); p.wait(); [f.unlink(missing_ok=True) for f in (mine, tmp / "config/menu.txt", tmp / "config/sharper.txt", tmp / "config/window.txt")]; old = {f.name for f in (tmp / "logs").glob("*")}
        p = subprocess.Popen([exe], env=env | {"DSF_SETUP": "1"}, cwd=tmp); window = lambda: next(iter(windows(p.pid, "dsf")), None); h = wait(window, 20); wait(lambda: {f.name for f in (tmp / "logs").glob("*_window_*")} - old, 20); time.sleep(15); check("it waits for the answers", h and not shown() and p.poll() is None)
        def key(c, v): [(user.PostMessageW(h, m, v, l), time.sleep(.08)) for m, l in ((0x100, c << 16 | 1 | (c > 0xFF) << 24), (0x101, c << 16 | 0xC0000001))]; time.sleep(.15)
        def arrow(c, v): [(user.PostMessageW(h, m, v, c << 16 | 0x1000001 | (0xC0000000 if m == 0x101 else 0)), time.sleep(.08)) for m in (0x100, 0x101)]; time.sleep(.15)
        if h:
            films = lambda: sorted(f.name for f in (tmp / "films-hd").glob("*")); started = time.time(); arrow(down, 0x28); arrow(left, 0x25); key(0x1C, 0x0D); arrow(down, 0x28); arrow(right, 0x27); key(0x1C, 0x0D)  # Menu: Modern; Continue; Window: a window; Install
            check("Install starts the game", wait(shown, 60), logged()[-600:]); print(f"        {time.time() - started:.1f} s after the first answer; films: {films()}"); t = logged(); check("the answers are kept", (tmp / "config/menu.txt").read_text() == "modern" and (tmp / "config/sharper.txt").read_text() == "yes" and mine.is_file() and (tmp / "config/window.txt").is_file(), t[-600:])
            check("they stood on the screen of the installation", "the screen of the installation:" in t, t[-400:]); check("no page with settings after them", "First settings" not in t); check("the films were made, whole", films() == ["menus_bg.mp4", "ubisoft.mp4"] or not shutil.which("ffmpeg"), (films(), t[-600:]))
    finally:
        if p.poll() is None: p.kill(); p.wait()
print("OK" if not bad else f"{len(bad)} wrong"); sys.exit(bool(bad))
