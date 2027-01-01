"""Tries the safe options after a crash: python check_safe.py [ReDSF.exe]

A crash made on purpose; the next start asks; No changes nothing; Yes leaves out the rays, says so in the title and stays on; switched off under About the user's own settings are back.
The question comes only to somebody at the screen, so the window shows up there for some seconds. A copy of the program runs from a folder of its own: no Discord, nothing is sent, the user's settings stay alone.
"""
import http.server, json, threading
import ctypes, os, shutil, subprocess, sys, tempfile, time
from ctypes import wintypes
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME
from trywindow import *

ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM); kernel = ctypes.windll.kernel32; kernel.OpenProcess.restype = wintypes.HANDLE; kernel.CloseHandle.argtypes = [wintypes.HANDLE]
kernel.QueryFullProcessImageNameW.argtypes = [wintypes.HANDLE, wintypes.DWORD, wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD)]


def windows(exe, cls):
    """Of our copy only, also when it has started itself again"""
    found = []
    def see(h, _):
        name = ctypes.create_unicode_buffer(64); user.GetClassNameW(h, name, 64)
        if name.value != cls or not user.IsWindowVisible(h): return True
        p = wintypes.DWORD(); user.GetWindowThreadProcessId(h, ctypes.byref(p)); q = kernel.OpenProcess(0x1000, False, p.value)
        if q: t, n = ctypes.create_unicode_buffer(600), wintypes.DWORD(600); ok = kernel.QueryFullProcessImageNameW(q, 0, t, ctypes.byref(n)); kernel.CloseHandle(q); ok and os.path.normcase(t.value) == os.path.normcase(str(exe)) and found.append(h)
        return True
    user.EnumWindows(ENUM(see), 0); return found


def words(h): l = [title(h)]; user.EnumChildWindows(h, ENUM(lambda c, _: l.append(title(c)) or True), 0); return "\n".join(l)
def ended(p):
    try: return p.wait(15)
    except subprocess.TimeoutExpired: p.kill(); return None
def close(h, p): h and user.PostMessageW(h, 0x10, 0, 0); return ended(p)


mute.mine()  # rule 3 of AGENTS.md
with tempfile.TemporaryDirectory(prefix="dsf-safe-", ignore_cleanup_errors=True) as tmp:
    [(Path(tmp) / d).mkdir() for d in ("config", "save")]
    tmp = Path(tmp).resolve(); exe = tmp / "ReDSF.exe"; shutil.copy(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe", exe); (tmp / "car-colours-150.png").write_bytes(b""); (tmp / "config/sound.txt").write_text("0 0 0 0 0 0 0"); (tmp / "config/language.txt").write_text("English")
    own = tmp / "config/graphics.txt"; own.write_text("look=modern2\n"); kept = tmp / "config/safe-options.txt"
    env = {k: v for k, v in os.environ.items() if not k.startswith("DSF_")} | {"DSF_GAME_DIR": str(GAME), "DSF_TELEMETRY": "", "DSF_DISCORD": ""}
    start = lambda **more: subprocess.Popen([exe], env={**env, **more}, cwd=tmp, stderr=subprocess.DEVNULL)
    log = lambda: max((tmp / "logs").glob("*_window_*.log"), key=lambda f: f.stat().st_mtime).read_text(encoding="utf-8", errors="replace")
    question = lambda s, what="unstable the last time": until(lambda: next((h for h in windows(exe, "#32770") if what in words(h)), None), s)
    drawn = lambda: until(lambda: next((h for h in windows(exe, "dsf") if "fps" in title(h)), None), 40)
    def crash(): p = start(DSF_BREAK="1"); box = until(lambda: p.poll() is not None or next((h for h in windows(exe, "#32770") if "had to stop" in words(h)), None), 40); box is not True and box and user.PostMessageW(box, 0x10, 0, 0); return ended(p)
    p = None
    try:
        check("a crash made on purpose", crash() == 101 and "PANIC" in log(), log()[-400:])
        p = start(); q = question(20); check("the next start asks", q); q and user.PostMessageW(q, 0x111, 7, 0); h = drawn()  # No
        check("No: everything as before, only the log says more", h and "Safe options" not in title(h) and not kept.exists() and "safe options: false, detailed log: true" in log(), h and title(h)); close(h, p)
        p = start(); h = drawn(); check("after a good end nothing is asked", h and "unstable the last time" not in log()); close(h, p)
        good, evil = tmp / "mods/good", tmp / "mods/evil"; [d.mkdir(parents=True) for d in (good, evil)]; (good / "mod.txt").write_text("name = Good"); (good / "handling.txt").write_text("62 power *1.1"); (evil / "mod.txt").write_text("name = Evil"); (evil / "handling.txt").write_text("62 power *9"); (evil / "readme.txt").write_bytes(b"MZ\x90\0"); (tmp / "config/mods.txt").write_text("good\nevil")
        crash(); t = log(); check("a mod with a program in it is refused, the other one is on", "mod good: 1 change" in t and "mod evil refused: A mod may hold no programs: readme.txt" in t and "mod evil: " not in t, t[-600:])
        p = start(); q = question(20, "mods were on"); q and user.PostMessageW(q, 0x111, 6, 0); h = drawn(); t = log(); check("after a crash with mods: Yes starts without them, their list is kept", q and h and "without mods this once" in t and "mod good" not in t and "Safe options" not in title(h) and (tmp / "config/mods.txt").read_text() == "good\nevil", t[-600:]); close(h, p)
        p = start(); h = drawn(); check("the start after that has them again", h and "mod good: 1 change" in log()); close(h, p); (tmp / "config/mods.txt").write_text("")
        crash(); before = own.read_text(); p = start(); q = question(20); q and user.PostMessageW(q, 0x111, 6, 0); h = drawn(); t = log()  # Yes
        check("Yes: safe options are on, and the title says so", q and h and "Safe options" in title(h) and kept.exists() and "safe options: true" in t, h and title(h)); check("the user's own settings are not touched", own.read_text() == before, own.read_text()[:80]); print("      " + " | ".join(l.strip() for l in t.splitlines() if "ray" in l.lower())[:400]); close(h, p)
        p = start(); h = drawn(); check("they stay on without a question", h and "Safe options" in title(h) and "unstable the last time" not in log())
        press(h, ENTER, ENTER); time.sleep(.5); menu(h, "About"); press(h, DOWN, DOWN, ENTER); again = until(lambda: next((w for w in windows(exe, "dsf") if w != h and "fps" in title(w)), None), 40)
        check("switched off under About: starts again with the user's own settings", again and "Safe options" not in title(again) and not kept.exists(), (again and title(again), log()[-300:])); again and user.PostMessageW(again, 0x10, 0, 0); until(lambda: not windows(exe, "dsf"), 15)
        (tmp / "car-colours-150.png").unlink(); p = start(DSF_BREAK="card", DSF_SAFE="0"); box = until(lambda: p.poll() is not None or next((h for h in windows(exe, "#32770") if "graphics driver stopped" in words(h)), None), 60); said = words(box) if box and box is not True else ""
        if said: user.PostMessageW(box, 0x10, 0, 0)
        ended(p); t = log(); check("the card is lost while the cars are photographed: one message, and the program ends", said and "the graphics card stopped" in t and "ended with a mistake" in t and "streets stay empty" not in said + t and "loaded; " not in t, (said, t[-900:]))
        (tmp / "car-colours-150.png").write_bytes(b""); p = start(); q = question(20); check("and the next start asks about safe options", q); q and user.PostMessageW(q, 0x111, 7, 0); h = drawn(); check("No: it starts", h); close(h, p)
        # after a crash: may this one log be sent, and shall it go on from the place where somebody was driving (after.rs)
        got = []
        class Author(http.server.BaseHTTPRequestHandler):
            def do_POST(self): got.append(json.loads(self.rfile.read(int(self.headers["Content-Length"])))); self.send_response(204); self.end_headers()
            def log_message(self, *a): pass
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Author); threading.Thread(target=server.serve_forever, daemon=True).start(); there = {"DSF_TELEMETRY": f"http://127.0.0.1:{server.server_port}/"}; place = tmp / "save/last-place.txt"; (tmp / "config/telemetry.txt").write_text("nothing"); yes = lambda q, n=6: q and user.PostMessageW(q, 0x111, n, 0)
        spot = "62,0,0,0,0,0,1,0,0,0,1,0,0,0,1,-432.7,41.3,2009.1,0,0,0"; crash(); place.write_text(spot); p = start(**there); r = question(20); yes(r, 7); q = question(20, "be sent to its author"); yes(q); w = question(20, "where the game stopped"); yes(w); h = drawn()
        until(lambda: got, 15); t = log(); check("after a crash: the one log is sent after a yes, without folders", q and len(got) == 1 and got[0]["kind"] == "crash" and "PANIC" in got[0]["log"] and str(tmp) not in got[0]["log"], [g.get("kind") for g in got]); check("and the drive goes on from the same place", r and w and h and "goes on from the last place" in t and not any("CRASH" in l or "PANIC" in l for l in t.splitlines()), t[-500:])
        check("while driving the place is kept", until(lambda: place.is_file() and place.read_text().startswith("62."), 15)); close(h, p); check("a good end forgets it", not place.exists())
        crash(); place.write_text("62,0,broken"); p = start(**there); yes(question(20), 7); yes(question(20, "be sent to its author"), 7); h = drawn(); check("a no sends nothing, and a damaged place is left out", h and len(got) == 1 and "where the game stopped" not in log(), (len(got), log()[-400:])); close(h, p)
    finally:
        if p and p.poll() is None: p.kill()
        for h in windows(exe, "dsf"): user.PostMessageW(h, 0x10, 0, 0)
        time.sleep(1)
print("OK" if not bad else f"WRONG: {', '.join(bad)}"); sys.exit(bool(bad))
