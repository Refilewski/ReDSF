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
    env = {k: v for k, v in os.environ.items() if not k.startswith("DSF_")} | {"DSF_ASIDE": "1", "ProgramFiles(x86)": str(tmp)}; p = subprocess.Popen([exe], env=env, cwd=tmp)  # no shops here, so it has to ask
    try:
        point(p.pid, tmp / "wrong"); h = dialog(p.pid, "is not there"); check("a wrong folder: says which file is missing", h); h and answer(h, 6)
        point(p.pid, GAME); h = wait(lambda: next((h for h in windows(p.pid, "dsf") if "fps" in text(h)), None), 30); check("the right folder: starts and draws", h); note = tmp / "game-folder.txt"; check("remembers the folder", note.is_file() and Path(note.read_text("utf8")) == GAME, note.is_file())
        if h: user.PostMessageW(h, 0x10, 0, 0); p.wait(10)
        p = subprocess.Popen([exe], env=env, cwd=tmp); check("the second start does not ask", wait(lambda: any("fps" in text(h) for h in windows(p.pid, "dsf")), 30))
    finally:
        if p.poll() is None: p.kill(); p.wait()
print("OK" if not bad else f"{len(bad)} wrong"); sys.exit(bool(bad))
