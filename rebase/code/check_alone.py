"""Test of alone.py without the game: functions of Driver.exe called with made-up inputs, with a made-up copy of a game's memory, and with a recording if there is one."""
import json, struct, sys, tempfile
from pathlib import Path
import numpy as np
import alone, record

SOLVE = record.described("contact.solve"); I = np.eye(3, 4, dtype="<f4").ravel()

# a function that needs nothing else; the answer 0, 0, -0.55 was seen on 2026-12-31 in the same function that gives all 4748 recorded answers
given = dict(speed=np.array([1, -2, .5, 0], "<f4"), friction=.5, bounce=.1, hold=0., inverse=I, mass=I); fallen = {"name": "luaH_getnum", "address": 0x5ECB80, "fields": [{"name": "table", "when": "before", "kind": "i", "arg": 0, "size": 4}]}
with alone.Alone() as a:
    out = a.call(SOLVE, **given)[2]["out"].view("<f4"); print("contact.solve:", out); assert np.allclose(out, [0, 0, -.55, 0], atol=1e-6)
    other = a.call(SOLVE, **given | {"bounce": .2})[2]["out"].view("<f4"); assert np.allclose(other, [0, 0, -.6, 0], atol=1e-6), f"another bounce gives {other}"
    bad = a.call(fallen, table=0, registers={"ecx": 0}); print("no table:", bad[3]); assert bad[3] and bad[3].startswith("exception 0xc0000005 at 0x5e")
    assert (a.call(SOLVE, **given)[2]["out"].view("<f4") == out).all(), "a call after an exception answers something else"

# a copy: Driver.exe, and 64 KB of "the game's memory" with a state of Lua in it (+8 top, +12 base) and an endless loop
# and small functions of our own: each register given back, the second argument, how the processor counts (fnstcw)
CODE = {"eax": b"\xC3", "ecx": b"\x8B\xC1\xC3", "edx": b"\x8B\xC2\xC3", "ebx": b"\x8B\xC3\xC3", "esi": b"\x8B\xC6\xC3", "edi": b"\x8B\xC7\xC3", "second": b"\x8B\x44\x24\x08\xC3", "counts": b"\xD9\x7C\x24\xFC\x0F\xB7\x44\x24\xFC\xC3"}
L = 0x30000000; TOP = {"name": "lua_gettop", "address": 0x5E9300, "fields": [{"name": "state", "when": "before", "kind": "at", "arg": 0, "size": 16}]}
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as t:
    file = Path(t) / "made-up.copy"; at, size, _, _ = alone.image(file.with_suffix(".memory")); state = struct.pack("<4I", 0, 0, L + 0x100 + 5 * 8, L + 0x100)
    with open(file.with_suffix(".memory"), "ab") as f: f.write((state.ljust(0x200, b"\0") + b"\xEB\xFE".ljust(16, b"\0") + b"".join(c.ljust(16, b"\0") for c in CODE.values())).ljust(0x10000, b"\0"))
    call = lambda n: {"n": n, "args": [L], "registers": dict.fromkeys(alone.TEXT, 0), "before": {"state": state.hex()}, "after": {}, "answer": 5}
    file.write_text(json.dumps({"function": TOP, "parts": [[at, size], [L, 0x10000]], "thread": 0, "slots": [0] * 64, "counts": [0x7F, 0x1F80], "calls": [call(0), call(1)]}))
    (f, given, _), = alone.recorded(file)
    with alone.Alone(file) as a:
        got = [o[0] for o in a.many(f, given)]; print("values on the stack of the copied Lua:", got); assert got == [5, 5]
        mine = lambda n, fields=(), **given: a.call({"name": n, "address": L + 0x210 + 16 * list(CODE).index(n), "fields": fields}, **given)[0]; numbers = {r: 101 + i for i, r in enumerate(alone.TEXT)}
        got = {r: mine(r, registers=numbers) for r in alone.TEXT}; assert got == numbers, f"registers: {got}"
        assert mine("second", [{"name": n, "when": "before", "kind": "i", "arg": i, "size": 4} for i, n in enumerate("abc")], a=1, b=2, c=3) == 2 and mine("counts") & 0x300 == 0, "the order of the arguments, or not 24 bits"
        try: a.call({"name": "endless", "address": L + 0x200, "fields": []}, wait=1); assert False, "an endless loop must be reported"
        except OSError as e: print("endless loop:", e); assert "no answer in 1 s" in str(e)
    said = []; assert alone.check(file, say=said.append) == {"lua_gettop": (2, 2, 0)}, said
    file.with_suffix(".memory").write_bytes(b"cut")
    try: alone.Copy(file); assert False, "a copy that is cut off must be reported"
    except ValueError as e: print(e)

wall = alone.HERE / "out/calls/wall.calls"
if wall.is_file(): got = alone.check(wall, ["contact.solve"]); n, same, stopped = got["contact.solve"]; assert n and n == same and not stopped, got
else: print("no recording here (record.py), so the original's own answers are not compared")
print("OK")
