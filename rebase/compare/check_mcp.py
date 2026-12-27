"""Test of the MCP server: python check_mcp.py (without the game) or python check_mcp.py game (the game stands in the city, about 1 min)."""
import re, sys, time

import bridge
from bridge import HERE
from stdio_mcp import Client

# every command of the game's side that Python uses must exist there: a mistake here shows up only in the running game
made = set(re.findall(r"^function D\.(\w+)", (HERE / "game.lua").read_text("utf-8"), re.M)) | {"arrived", "moods", "version"}
used = {n for file in ("pair.py", "console.py", "mcp_server.py") for n in re.findall(r"\bDSF\.(\w+)", (HERE / file).read_text("utf-8"))}
assert used <= made, f"game.lua does not have {used - made}"
lua = (HERE / "game.lua").read_text("utf-8"); called = set(re.findall(r"\bD\.(\w+)\(", lua)); assert called <= made, f"game.lua calls {called - made}, which it does not have"

with Client(HERE / "mcp_server.py") as c:
    def ok(name, /, wrong=False, **args):
        t = time.time(); text, bad = c.tool(name, **args); print(f"== {name} {args or ''} {time.time() - t:.1f} s\n{text}", flush=True); assert bad == wrong, name; return text
    print(", ".join(c.tools)); assert len(c.tools) == 11
    ok("none", True); ok("teleport", True, x=1); ok("car", True, car="no such car"); ok("photos", True, name="../x"); ok("drive", True, test="none"); assert "62 Dodge Challenger" in ok("cars", name="challenger")
    if "game" in sys.argv:
        ok("state"); ok("traffic", cars=False, pedestrians=False); assert "Both" in ok("car", car="173", paint=2)
        assert float(ok("teleport", x=-320.2, z=1947.9, heading=120).split("Difference: ")[1].split()[0]) < 5; assert "[picture" in ok("photos", show=["picture", "ao", "shadows"], name="test-mcp")
        assert "km/h" in ok("drive", plan=[[1.5, 1, 0, 0, 0], [1, .5, 0, .5, 0]]); ok("drive", True, plan=[[1, 1]]); ok("engine", command="where"); assert ok("lua", code="return 2+3") == "5"; ok("lua", True, code="x = = 1"); ok("state")
print("OK")
