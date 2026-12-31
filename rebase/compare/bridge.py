"""Talking to the running game (through dsf_bridge.dll) and to our engine (ReDSF.exe --remote)."""
import importlib, os, struct, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import game
from paths import REBASE

PIPE = r"\\.\pipe\dsf-bridge"
STATE, LUA, PICTURE, PLAN, TRACK, MENU, BODY, END, WHOLE, CONSOLE, FIRST, FLY, FLOWN, GAZE, GAZED, CLOCK, SCENE, RECORD, LINES = range(19)  # kinds of messages, described in src/bridge.cpp


class Problem(ValueError):
    """A message for the user, not a mistake in the code"""


def ask(kind, data=b"", wait=2.0):
    end = time.time() + wait
    while True:
        try: f = open(PIPE, "r+b", buffering=0); break
        except OSError:  # the pipe is busy, or there is no bridge
            if time.time() > end: raise Problem("The bridge does not answer: start the game and attach the bridge.")
            time.sleep(.005)
    with f:
        f.write(struct.pack("<2I", kind, len(data)) + data)
        def read(n):
            b = b""
            while len(b) < n:
                k = f.read(n - len(b))
                if not k: raise Problem("The bridge stopped talking (has the game closed?).")
                b += k
            return b
        bad, n = struct.unpack("<2I", read(8)); out = read(n)
    if bad: raise Problem(out.decode("utf-8", "replace"))
    return out


def lua(text): return ask(LUA, text.encode()).decode("utf-8", "replace")


def attach(wait=60, folder=HERE / "bin"):
    r = subprocess.run([Path(folder) / "attach.exe", str(wait)], capture_output=True, text=True)
    if r.returncode: raise Problem(r.stdout.strip() or f"attach.exe: code {r.returncode}")
    ask(STATE, wait=5); return r.stdout.strip()


class Engine:
    """Our engine without a window. Its commands: rebase/engine/src/remote.rs"""
    EXE = REBASE / "engine/target/release/ReDSF.exe"

    def __init__(self):
        if not self.EXE.exists(): raise Problem("No ReDSF.exe: run rebase/engine/build.ps1.")
        self.born = os.path.getmtime(self.EXE); self.last = ""
        self.p = subprocess.Popen([self.EXE, "--remote"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", creationflags=subprocess.CREATE_NO_WINDOW)
        self.state = self.answer()

    def answer(self):
        while True:  # other lines are messages, the last one before the end is the error
            l = self.p.stdout.readline()
            if not l: raise Problem(f"Our engine has closed: {self.last}")
            if l.startswith("ok "): return self.read(l[3:])
            if l.startswith("error "): raise Problem(f"Our engine: {l[6:].strip()}")
            self.last = l.strip()

    def old(self):
        """It has closed, or there is a newer version of the program"""
        try: return self.p.poll() is not None or os.path.getmtime(self.EXE) != self.born
        except OSError: return False  # it is being built

    def do(self, line):
        try: self.p.stdin.write(line + "\n"); self.p.stdin.flush()
        except OSError: pass
        self.state = self.answer(); return self.state

    @staticmethod
    def read(line):
        words, out, key = line.split(), {}, None
        for i, x in enumerate(words):
            if x == "name": out["name"] = " ".join(words[i + 1:]); break
            if x[0].isalpha() and x not in ("nan", "inf"): key = x; out[key] = []
            else: out[key].append(float(x))
        return {k: v[0] if isinstance(v, list) and len(v) == 1 else v for k, v in out.items()}

    def close(self):
        if self.p.poll() is None:
            try: self.p.stdin.write("quit\n"); self.p.stdin.flush(); self.p.wait(5)
            except (OSError, subprocess.TimeoutExpired): self.p.kill()


IN_CITY = """local ok, r = pcall(function() local p = localPlayer
if p.inCutscene or p.zapTransition or p.teleporting or not game_camera then return false end
return p.inZap and zapcontroller.getClosestCameraZapLevel(p.localID) > 0 or p.isInControl and p.currentVehicle and true end) return tostring(ok and r)"""


def enter(limit=150, say=lambda s: None):
    """From the desktop to the city: start, attach, "Story" in the menu, then wait until the game shows the city (at the end the Shift view above the map)"""
    importlib.reload(game)  # the MCP server may be hours older than game.py: on 2026-12-29 it started the game with sound because of that
    t0, said, sent = time.time(), None, False
    note = "the game already works" if game.running() else f"the game is started, copy of the saves: {game.start('before-bridge')}"
    while time.time() - t0 < limit:
        try:
            attach(1); page = ask(MENU).decode()
            if page != said: said = page; say(f"{time.time() - t0:.0f} s: {page}")
            if page == "stage 1 page Main Menu" and not sent: time.sleep(.5); ask(MENU, b"play"); sent = True
            elif page.startswith("stage 0 page -") and b" state 00000000 " not in ask(STATE) and lua(IN_CITY) == "true": return note
        except Problem: pass
        time.sleep(.2)
    raise Problem(f"The game did not enter the city in {limit} s, last: {said}")
