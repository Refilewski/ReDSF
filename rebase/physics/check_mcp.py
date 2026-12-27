"""Test of the MCP server and of dsflog on the recording made by build.py, without the game: python check_mcp.py"""
import os, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import paths  # noqa: F401
from stdio_mcp import Client

with Client(HERE / "mcp_server.py", DSF_LOGS=str(HERE / "bin/obj/test/logs")) as c:
    def ok(name, **args):
        t, bad = c.tool(name, **args); print(f"== {name} {args or ''}\n{t[:700]}"); assert not bad, name; return t
    assert len(c.tools) == 8 and ok("sessions") and ok("summary") and ok("fields")
    rows = [l.split("\t") for l in ok("series", fields=["speed", "x", "ctl_gas", "ctl:0xD8", "obj:0x13F0:I", "obj0:0x13F0:I"], every=200).splitlines() if l[0].isdigit()]
    assert rows and all(int(x[6]) == int(x[0]) + 1 and int(x[7]) == int(x[0]) for x in rows), "state before and after a step"
    assert "dsf_logger.dll" in ok("events"), "no event about the file"
    assert "p0 = 1724" in ok("params", numbers=[0, 1])
    assert "call" in ok("refs", address="0x8C0DF0") and "0x8c4840" not in ok("disasm", address="0x8C0DF0", length="0x10")
    for name, args in (("series", {"fields": ["nonsense"]}), ("series", {"fields": ["obj:0x1400"]}), ("summary", {"session": "../../none"}), ("params", {"numbers": [608]}), ("none", {})):
        t, bad = c.tool(name, **args); print(f"== {name} {args}: {t}"); assert bad and t.startswith("Error: "), "a mistake must be reported"

# runs in a made-up drive: standing, 10 m/s2 up, 2 s of steady driving, braking with 20 m/s2; braking counts from below 60 mph
import dsflog  # noqa: E402
v, z = [0.0] * 10, [0.0]
while v[-1] < 30: v.append(v[-1] + .4)
v += [v[-1]] * 50
while v[-1] > 0: v.append(max(0, v[-1] - .8))
for s in v[1:]: z.append(z[-1] + s * .04)
class Fake:
    def column(self, n): return {"t": [i * .04 for i in range(len(v))], "forward": [3.6 * s for s in v], "ctl_gas": [1.0] * len(v), "x": [0.0] * len(v), "z": z}[n]
got = dsflog.tries(Fake()); print("\n".join(got))
assert len(got) == 2 and "in 2.76 s" in got[0] and "braking from 98 km/h: 18.0 m" in got[1], "runs"
p = [0.0] * 608
for i, x in dsflog.cars()["62"][1].items():
    if int(i) < 608: p[int(i)] = x
print(dsflog.car_name(p)); assert dsflog.car_name(p).startswith("id 62"), "recognising the car"
print("OK")
