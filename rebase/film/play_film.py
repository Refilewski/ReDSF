"""Plays a finished film full screen for the user: on the second screen (the TV), or on the main one when there is no other.
  python rebase/film/play_film.py film.mp4 [seconds]     Esc or q closes it; it closes by itself at the end
"""
import ctypes, subprocess, sys
from ctypes import wintypes as w


def screens():
    """(x, y, width, height) of every screen that is on, the main one last"""
    ctypes.windll.user32.SetProcessDPIAware(); found = []
    call = ctypes.WINFUNCTYPE(ctypes.c_int, w.HMONITOR, w.HDC, ctypes.POINTER(w.RECT), w.LPARAM)
    def one(_, __, r, ___): r = r.contents; found.append((r.left, r.top, r.right - r.left, r.bottom - r.top)); return 1
    ctypes.windll.user32.EnumDisplayMonitors(None, None, call(one), 0)
    return sorted(found, key=lambda s: s[:2] == (0, 0))  # the main screen always begins at 0, 0


def play(film, seconds=None):
    x, y, _, _ = screens()[0]
    return subprocess.Popen(["ffplay", "-v", "error", "-autoexit", "-fs", "-left", str(x), "-top", str(y), *(["-t", str(seconds)] if seconds else []), str(film)], creationflags=0x08000000)


if __name__ == "__main__":
    print("screens, the first is used:", screens()); raise SystemExit(play(*sys.argv[1:3]).wait())
