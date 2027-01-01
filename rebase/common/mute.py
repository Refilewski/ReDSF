"""Keeps one program silent while it runs, only that program: its own slider in the volume mixer of Windows. For tests of the real game and of ReDSF (AGENTS.md, rule 3).
Windows remembers such a mute for the next start, so it is taken back at the end: whoever starts the game himself hears it.
  python mute.py [Driver.exe]     waits up to 60 s for the program and works until it has ended (the game starts twice)
  python mute.py --of PID         everything that this process starts, until it ends: tests of ReDSF call mine(). A ReDSF that the user started himself is not touched"""
import ctypes, os, subprocess, sys, time
from ctypes import POINTER, byref, c_int, c_uint32, c_void_p, wintypes

import psutil


class Guid(ctypes.Structure): _fields_ = [("bytes", ctypes.c_ubyte * 16)]


def guid(text):
    import uuid
    return Guid((ctypes.c_ubyte * 16)(*uuid.UUID(text).bytes_le))


def call(it, place, *args, kinds=()):
    """A function of a COM object by its place in the table"""
    f = ctypes.WINFUNCTYPE(ctypes.HRESULT, c_void_p, *kinds)(ctypes.cast(ctypes.cast(it, POINTER(c_void_p))[0], POINTER(c_void_p))[place]); return f(it, *args)


def drop(it): ctypes.WINFUNCTYPE(ctypes.c_ulong, c_void_p)(ctypes.cast(ctypes.cast(it, POINTER(c_void_p))[0], POINTER(c_void_p))[2])(it)


def ask(it, what): out = c_void_p(); call(it, 0, byref(guid(what)), byref(out), kinds=(POINTER(Guid), POINTER(c_void_p))); return out


def sessions():
    """[(pid, volume)] of all programs on all outputs; every volume has to be dropped"""
    found = []; ole = ctypes.OleDLL("ole32"); devices = c_void_p()
    ole.CoCreateInstance(byref(guid("BCDE0395-E52F-467C-8E3D-C4579291692E")), None, 23, byref(guid("A95664D2-9614-4F35-A746-DE8DB63617E6")), byref(devices))
    group = c_void_p(); call(devices, 3, 0, 1, byref(group), kinds=(c_int, c_uint32, POINTER(c_void_p))); n = c_uint32(); call(group, 3, byref(n), kinds=(POINTER(c_uint32),))
    for i in range(n.value):
        one, manager, all_ = c_void_p(), c_void_p(), c_void_p(); call(group, 4, i, byref(one), kinds=(c_uint32, POINTER(c_void_p)))
        try:
            call(one, 3, byref(guid("77AA99A0-1BD6-484F-8BC7-2C654C9A9B6F")), 23, None, byref(manager), kinds=(POINTER(Guid), c_uint32, c_void_p, POINTER(c_void_p)))
            call(manager, 5, byref(all_), kinds=(POINTER(c_void_p),)); m = c_int(); call(all_, 3, byref(m), kinds=(POINTER(c_int),))
            for k in range(m.value):
                s = c_void_p(); call(all_, 4, k, byref(s), kinds=(c_int, POINTER(c_void_p))); s2 = ask(s, "BFB7FF88-7239-4FC9-8FA2-07C950BE9C6D"); pid = wintypes.DWORD()
                call(s2, 14, byref(pid), kinds=(POINTER(wintypes.DWORD),)); found.append((pid.value, ask(s, "87CE5498-68D6-44E5-9215-6DA47EF883D8"))); drop(s2); drop(s)
        except OSError: pass  # an output that has just gone away
        for it in (all_, manager, one):
            if it: drop(it)
    drop(group); drop(devices); return found


def switch(volume, silent): call(volume, 5, int(silent), None, kinds=(c_int, c_void_p))


def silent(volume): b = c_int(); call(volume, 6, byref(b), kinds=(POINTER(c_int),)); return bool(b.value)


def named(name): return {p.pid for p in psutil.process_iter(["name"]) if (p.info["name"] or "").lower() == name.lower()}


def family(parent):
    """A function that gives what the process has started, also when the one between them has ended (the updater starts ReDSF anew)"""
    known = {parent}
    def look():
        links = [(p.pid, p.info["ppid"]) for p in psutil.process_iter(["ppid"])]; before = 0
        while len(known) != before: before = len(known); known.update(pid for pid, of in links if of in known)
        return {pid for pid, _ in links} & known - {parent, os.getpid()}
    return look


def mine():
    """Called by a test before it starts ReDSF: whatever it starts is silent. Only on Windows; DSF_SOUND=1: with sound"""
    if os.name == "nt" and os.environ.get("DSF_SOUND") != "1": subprocess.Popen([sys.executable, __file__, "--of", str(os.getpid())], creationflags=subprocess.CREATE_NO_WINDOW, close_fds=True, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def watch(name, wait=60, parent=None):
    """Ends when the program has been away for 30 s: between its two starts the game is away for a moment. A device or a session that goes away in the middle stops nothing: the next round tries again"""
    ctypes.OleDLL("ole32").CoInitializeEx(None, 0); held = {}; seen, last = False, time.time(); look = family(parent) if parent else lambda: named(name)
    while True:
        if parent and not psutil.pid_exists(parent): break
        ours = look()
        if ours:
            seen, last = True, time.time(); known = set(held)
            try: now = sessions()
            except OSError: now = []
            for pid, v in now:
                try:
                    if pid in ours and (pid not in known or not silent(v)):
                        if pid not in known and silent(v): drop(v); continue  # the user's own choice: not taken back
                        switch(v, True); held.setdefault(pid, []).append(v)
                    else: drop(v)
                except OSError: pass
        elif not parent and time.time() - last > (30 if seen else wait): break
        time.sleep(.25 if parent or not held else 1)
    for v in sum(held.values(), []):
        try: switch(v, False); drop(v)
        except OSError: pass
    return sum(map(len, held.values()))


if __name__ == "__main__": print(watch("", parent=int(sys.argv[2])) if sys.argv[1:2] == ["--of"] else watch(sys.argv[1] if len(sys.argv) > 1 else "Driver.exe"), "sounds were silent")
