"""The real game seen from outside: its processes, a copy of the saves, start and stop."""
import os, shutil, subprocess, sys, time
from pathlib import Path

import psutil
from paths import EXE, GAME, SAVES

FIRST = 25  # s; Driver.exe starts twice and the first process goes away after about 20 s, so a younger one is left alone


def processes(name="Driver.exe"):
    """[(age in seconds, pid)], the newest first"""
    found = []
    for p in psutil.process_iter(["name"]):
        try:
            if (p.info["name"] or "").lower() == name.lower(): found.append((time.time() - p.create_time(), p.pid))
        except psutil.Error: pass  # it has just ended
    return sorted(found)


def running(): return bool(processes())


def has_library(pid, name):
    try: return any(m.path.lower().endswith("\\" + name.lower()) for m in psutil.Process(pid).memory_maps())
    except (psutil.Error, OSError): return False


def copy_saves(label):
    if not SAVES.is_dir(): raise ValueError(f"No folder with the saves: {SAVES}. The game is not started without a copy.")
    to = GAME / "_backup" / f"saves-{label}-{time.strftime('%Y-%m-%d-%H%M%S')}"
    shutil.copytree(SAVES, to); return to


def launch():
    """Tests run without sound (the user, 2026-12-29): mute.py silences the game and takes it back when the game has ended. DSF_SOUND=1: with sound"""
    if os.environ.get("DSF_SOUND") != "1": subprocess.Popen([sys.executable, Path(__file__).with_name("mute.py"), EXE.name], creationflags=subprocess.CREATE_NO_WINDOW, close_fds=True, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    subprocess.Popen([EXE], cwd=GAME, creationflags=subprocess.DETACHED_PROCESS, close_fds=True)


def start(label):
    """A copy of the saves (an autosave was lost once), then the game. Returns the folder with the copy"""
    if processes("dsf-dlss5-helper.exe"): raise ValueError("dsf-dlss5-helper is still running after the last game. Close it and try again.")
    to = copy_saves(label); launch(); return to


def stop():
    """First politely, after 5 s by force: the game often does not react to closing its window"""
    if not running(): return "the game is not running"
    subprocess.run(["taskkill", "/im", "Driver.exe"], capture_output=True); end = time.time() + 5
    while running():
        if time.time() > end: subprocess.run(["taskkill", "/f", "/im", "Driver.exe"], capture_output=True); time.sleep(1); break
        time.sleep(.3)
    return "the game is closed"
