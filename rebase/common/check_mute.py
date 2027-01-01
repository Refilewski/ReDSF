"""mute.py with a pretended clock and pretended programs: the game goes away for 15 s between its two starts, and Windows refuses an answer in between"""
import sys
import mute

now = [0.]; loud = {1: True, 2: True}; heard = []; asked = []
def alive(): return {1} if 2 <= now[0] < 8 else {2} if 23 <= now[0] < 40 else set()
def sessions():
    asked.append(now[0])
    if 3 <= now[0] < 4 or 25 <= now[0] < 27: raise OSError("the device has gone away")
    return [(p, p) for p in alive()]
def silent(v):
    if v not in alive(): raise OSError("the session has ended")
    return not loud[v]
def switch(v, yes):
    if v not in alive() and yes: raise OSError("the session has ended")
    loud[v] = not yes
def sleep(s):
    now[0] += s; heard.extend((now[0], p) for p in alive() if loud[p])

mute.sessions, mute.silent, mute.switch, mute.drop, mute.named = sessions, silent, switch, lambda v: None, lambda name: alive()
mute.time = type("Clock", (), {"time": staticmethod(lambda: now[0]), "sleep": staticmethod(sleep)})
n = mute.watch("Driver.exe")
late = [h for h in heard if not (2 <= h[0] <= 3 or 23 <= h[0] <= 24.1)]
if late or n != 2 or not all(loud.values()): sys.exit(f"heard {late[:5]}, silenced {n}, sound given back {loud}")
print("OK")
