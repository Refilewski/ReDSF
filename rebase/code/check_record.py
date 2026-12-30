"""The recorder (record.py) without the game: a small program of our own is recorded, and the reader is given broken files. With the database of code/."""
import struct, sys, tempfile
from pathlib import Path

import record
from record import Calls, described, moved
import numpy as np

f = described("car.step(this:0x10*,a1:8,x:f,out:4!)"); shape = [(x["name"], x["when"], x["arg"], x["size"]) for x in f["fields"]]
assert shape == [("this", "before", -1, 16), ("a1", "before", 0, 8), ("x", "before", 1, 4), ("this", "after", -1, 16), ("out", "after", 2, 4)] and f["address"] == 0x8C0DF0, shape
for wrong in ("nobody.here(a:4)", "car.step(a:3)", "car.step(a:0)", "car.step(a)", "car.step"[:4]):
    try: described(wrong); raise SystemExit(f"{wrong} was taken")
    except ValueError: pass
for known in record.KNOWN: described(known)

import json
def file(folder, spin, cut=0):
    b = json.dumps({"functions": [f]}).encode() + b"\n"
    for run, more in ((0, 9.), (1, 0.), (2, spin)):
        for n in range(3): b += struct.pack("<6I", 0, 0x8C4854, 7, run, 0, n) + struct.pack("<4f", n, 1, 2 + (more if n == 1 else 0), 0) + struct.pack("<3f", 1, 2, 3) + struct.pack("<4f", n, 1, 2, 5) + struct.pack("<I", 1)
    p = Path(folder) / f"{spin}-{cut}.calls"; p.write_bytes(b[:len(b) - cut]); return p

with tempfile.TemporaryDirectory() as d:
    t = Calls(file(d, 0.)); assert len(t.all) == 9 and len(t.of("car.step", 1)) == 3 and list(t.all[0][2]["out", "after"]) == [1]
    same, other = record.apart(file(d, 0.)), record.apart(file(d, .5)); print(other); assert "the same in every call" in same, same
    assert "call 1 is the first with a difference, 1 numbers" in other and "+0x008" in other and "2 and 2.5" in other, other
    assert "changed in 9" in record.summary(file(d, 0.)) and "was 0" in record.one(file(d, 0.), 0)
    try: Calls(file(d, 0., 5)); raise SystemExit("a file that is cut off was taken")
    except ValueError as e: assert "cut off" in str(e)
assert not moved(np.array([0x12345678 | 0x80000000], "<u4"), np.array([0x02345678], "<u4"), 1e-5), "addresses are not numbers"
print("OK")
