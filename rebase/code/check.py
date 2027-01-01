"""Test of everything here: python check.py

pseudo.py on made-up functions, the database of gamecode.py on what is known for certain, live.py on made-up objects in the memory of this very program,
the MCP server. Without the database (it needs Ghidra and the user's own Driver.exe) only the first part runs.
With the real game in the city, the player in a car: python check.py game (10 s, nobody has to drive).
"""
import ctypes, os, random, struct, sys, threading, time
from concurrent.futures import ProcessPoolExecutor
import gamecode, others, pseudo
from stdio_mcp import Client

MADE_UP = """
void __thiscall FUN_00500000(void *this,int param_1)

{
  int iVar1;
  undefined4 *puVar2;
  float fVar3;
  
  if (DAT_00fe7228 == 0) {
    DAT_00fe7228 = FUN_0040a690();
  }
  iVar1 = DAT_00fe7228[0x1a2];
  FUN_00500100((void *)((int)this + 0x8c),param_1);
  *(float *)((int)this + 0x58) = (float)((float10)*(float *)((int)this + 0x58) + (float10)*(float *)(param_1 + 0x84));
  (**(code **)(*(int *)this + 0x20))();
  (*(code *)**(undefined4 **)this)(1);
  puVar2 = *(undefined4 **)((int)this + 8);
  (**(code **)(**(int **)((int)this + 0x10) + 0xc))(param_1);
  fVar3 = (float10)FUN_00500200(iVar1);
  if (fVar3 < 4.2039e-45) {
    puVar2 = (undefined4 *)FUN_00500300();
  }
  thunk_FUN_00500400(puVar2);
  FUN_00500500(iVar1);
  FUN_00500600(&iVar1);
  FUN_00500500(iVar1);
  return;
}"""
SMALL = {  # pseudo-C -> what a call of it stands for
    "undefined4 __fastcall FUN_00500700(int param_1)\n\n{\n  return *(undefined4 *)(param_1 + 0x18c);\n}": "*(undefined4 *)((int)@ + 0x18c)",
    "float10 __fastcall FUN_00500701(undefined4 *param_1)\n\n{\n  return (float10)(float)param_1[3];\n}": "((float)*(undefined4 *)((int)@ + 0xc))",
    "undefined4 __fastcall FUN_00500702(undefined4 *param_1)\n\n{\n  return param_1[3];\n}": "*(undefined4 *)((int)@ + 0xc)",
    "int __fastcall FUN_00500703(int param_1)\n\n{\n  return param_1 + 0x4c8;\n}": "(void *)((int)@ + 0x4c8)",
    "undefined4 FUN_00500704(void)\n\n{\n  return DAT_01d726e0;\n}": "DAT_01d726e0",
    "bool __fastcall FUN_00500705(int param_1)\n\n{\n  return *(int *)(param_1 + 0xc) == 0;\n}": "(*(int *)((int)@ + 0xc) == 0)",
    "void FUN_00500706(void)\n\n{\n  return;\n}": None}


class Plain:  # names for the readable form
    def function(self, a): return f"F_{a:x}"
    def data(self, a, taken): return "&" * taken + f"g_{a:x}"
    def number(self, s): return s
    def field(self, path, at, letter): return ".speed" if (path, at) == ("this", 0x58) else f"game.{at:x}" if path == "game" else None
    def virtual(self, owner, path, i): return f"{owner}.v{i}"


def readable():
    pseudo.SMALL[0x500200] = "*(float *)((int)@ + 0x24)"; p = pseudo.Page(MADE_UP).facts(); calls = dict(p.calls[:-3])
    assert calls[0x500100] == ["this+8c&", "a1"], calls
    assert {("this", 0), ("this", 8), ("this+10*", 3)} <= {c for c, _ in p.calls if isinstance(c, tuple)}, "virtual functions"
    assert p.fields["this", 0x58, "f", "w"] == 1 == p.fields["this", 0x58, "f", "r"] and p.fields["a1", 0x84, "f", "r"] and p.fields["game+688*", 0x24, "f", "r"], p.fields
    assert dict(p.calls)[0x500400] == [None], "one of two values: not known which"
    assert [a for f, a in p.calls if f == 0x500500] == [["game+688*"], [None]], "a variable whose address was given away"
    page = pseudo.Page(MADE_UP, Plain()); lines = page.tidy(); text = "\n".join(lines); print(page.head(), *lines, sep="\n")
    for piece in ("this.speed = (float)(this.speed + a1.f84);", "this.v8();", "this.v0(1);", "this.p10.v3(a1);", "F_500100((this+0x8c),a1);", "if (fVar3 < 3) {"): assert piece in text, piece
    assert "0040a690" not in text and "§" not in text and page.head() == "(this, a1: int)", "noise"
    for t, e in SMALL.items(): assert pseudo.small(t) == e, (t, pseudo.small(t))
    print("made-up functions: OK\n")


def notes_of_others():
    """others.py on made-up documents"""
    import tempfile; from pathlib import Path
    say = others.addresses("FUN_008c2420, `0x007AB5B0`, DAT_0144d5ac and 00E39654; Driver.exe+4C2420; not 123456, 0x5555FFFF, #802340, 25.12.2026 or a1b2c3d4e5"); assert say == [0x8C2420, 0x7AB5B0, 0x144D5AC, 0xE39654], [hex(a) for a in say]
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as t:
        t = Path(t); (t / "docs").mkdir(); (t / "docs/engine.md").write_text("# Engine\n\n## Gears\n\nThe box is\nin FUN_008c2420.\n\n| what | where |\n|---|---|\n| clutch | 0x008C2420 and 0x008C3CF0 |\n\n```\n# not a heading\n```\nThe wall is hard.\n", "utf-8")
        (t / "a.cpp").write_text("// changes the gear\nauto f = 0x008C2425;\nint nothing;\n", "utf-8"); (t / "b.lua").write_text("function police.come(n)\n  spawn(n, 'police car')\nend\n", "utf-8"); file = t / "o.db"
        print(others.add("made-up", "MIT", t, file=file)); o = others.Others(file); rows = o.about(0x8C2420, 0x8C2430)
        assert [(w, h) for w, h, _ in rows] == [("made-up docs/engine.md:5", "Engine > Gears"), ("made-up docs/engine.md:10", "Engine > Gears"), ("made-up a.cpp:2", "")], rows
        assert rows[0][2] == "The box is in FUN_008c2420." and rows[2][2] == "changes the gear auto f = 0x008C2425;" and not o.about(0x8C2421) and o.known([0x8C2420, 0x8C2425, 0x8C2421]) == [0x8C2420, 0x8C2425]
        assert [r[0] for r in o.words(lambda s: "wall" in s, "wall")] == ["made-up docs/engine.md:15"] and not o.words(lambda s: "police" in s, "police")
        (t / "copy").mkdir(); (t / "copy/b.lua").write_bytes((t / "b.lua").read_bytes()); (t / "c.dat").write_bytes(b"MZ\0\0"); (t / "tests").mkdir(); (t / "tests/wall.md").write_text("The wall of a test at 0x008C2420.\n", "utf-8")
        others.add("made-up", "MIT", t, file=file); assert o.files("made-up") == ["a.cpp", "b.lua", "docs/engine.md", "tests/wall.md"] and len(o.words(lambda s: "wall" in s, "wall")) == 1 and o.files("made-up", "engine.md") == ["docs/engine.md"], o.files("made-up")
        assert o.read("made-up", "docs/engine.md") == (t / "docs/engine.md").read_bytes().decode() and o.read("made-up", "c.dat") is None
        (t / "crossmatch").mkdir(); line = '{"va": "0x008C2420", "name": "Gearbox_Shift", "signature": "void f()", "notes": "Changes the gear.", "status": "seen"}'
        (t / "all.jsonl").write_text(line + '\nbroken\n{"va": "0x008C3CF0", "name": "clutch", "struct_name": "Car", "offset": "0x10", "type": "float"}\n{"name": "no address"}\n', "utf-8"); (t / "crossmatch/b.jsonl").write_text(line, "utf-8")
        others.add("made-up", "MIT", t, file=file); assert ("made-up all.jsonl:1", "", "0x008C2420 Gearbox_Shift. void f() Changes the gear. [seen]") in o.about(0x8C2420) and any("Car +0x10 clutch: float" in s for _, _, s in o.about(0x8C3CF0)) and not o.files("made-up", "b.jsonl"), o.about(0x8C2420); (t / "all.jsonl").unlink()
        others.add("made-up", "MIT", t, True, file); assert o.list() == ["made-up (MIT): 7 paragraphs, 0 addresses"] and o.words(lambda s: "police" in s, "police")[0][:2] == ("made-up b.lua:1", "police.come"), (o.list(), "read again while it is open, by words"); o.db.close()
    print("notes of others: OK\n")


def pages(functions):
    """What goes wrong when these functions are shown"""
    c = gamecode.Code(); out = []
    for f in functions:
        try:
            p = pseudo.Page(c.one("SELECT code FROM function WHERE a = ?", f) or "", gamecode.View(c, f)); t = "\n".join(p.tidy()) + p.head()
            if "§" in t or "FUN_" in t: out.append(f"{f:#x} something was left unread")
        except Exception as e: out.append(f"{f:#x} {type(e).__name__}: {e}")
    return out


def database():
    c = gamecode.Code(); n = c.one("SELECT COUNT(*) FROM function"); print(f"{n} functions, made {c.one('SELECT v FROM info WHERE k = ?', 'made')}")
    assert n > 60000 and c.one("SELECT COUNT(*) FROM function WHERE code IS NULL") < 500, "functions are missing"
    def has(answer, *want):
        for w in want: assert w in answer, f"{w!r} is not in:\n{answer[:1500]}"
        return answer
    ram = has(c.show("ram"), "0xe2d920", "+0x058 fi  extraSpeed", "v6 0x7ab5b0 ram.step", "ram.damp"); assert ram.count("\n") > 30
    has(c.show("ram.step"), "object ram", "a1.mass", "this.extraSpeed", "this.cancel()", "ram.change(this", "rebase/engine/src/boost.rs")
    has(c.uses("ram+0x34"), "ram.change 0x7aae50", "ram.step 0x7ab5b0 rw"); has(c.uses("ram.charge"), "ram.step"); has(c.uses("0x8C0DF0"), "F_8c4840 call")
    has(c.uses("HandBrake"), "HandBrake"); has(c.uses("0xE2D920"), "ram.make"); both = c.uses("+0x58", "+0x5C", "+0x4c"); assert "ram.make" in both and int(both.split()[0]) < int(c.uses("+0x58").split()[0])
    has(c.path("0x8C4840", "car.engine"), "car.step", "car.engine"); has(c.show("car"), "car.step", "balance", "grip of the rear"); has(c.show("car.step", all=True), "a1.p497", "a1.p368"); has(c.uses("p353"), "car.assist"); has(c.uses("p14"), "car.damping"); has(c.show("game"), "abilities", "sound", "Lua:"); has(c.show("0xDFB538"), "extraSpeed 0x648f00"); has(c.grep("extraSpeed", "ram"), "ram.step: ")
    has(c.find("ram"), "0x7ab5b0 ram.step", "ramability.lua", "maxRamChargeTime"); has(c.show("vehicle"), "vehicle.damage", "kept in: "); has(c.label("returns to 007AB5C0"), "ram.step+0x10")
    few, much = c.find("Quazal"), c.find("Quazal", libraries=True); assert len(few) < len(much) and "only in other people's libraries" in few and "only in other people's" not in much; has(c.find("extraSpeed"), "ram"); assert gamecode.library(0x8C0DF0) is None and gamecode.library(0xC05F90) is None and gamecode.library(0x96E810)
    import live
    less = live.safe(c); assert 20000 < len(less) and not any(map(gamecode.library, less)) and {0x8C0DF0, 0x7AB5B0} <= set(less); may = live.safe(c, True); assert len(may) > 35000 and not {0x410042, 0x41002D, 0x490030} & set(may) and {0x8C0DF0, 0x7AB5B0} <= set(may), "first_calls would change a byte in the middle of an instruction"
    told = live.scripts(c, [(56, 55, 1, "\\resources\\luascripts\\common\\\\abilities\\ramability.lua"), (57, 55, 1, "\\resources\\luascripts\\common\\\\abilities\\ramability.lua"), (60, 55, 1, "\\resources\\luascripts\\common\\\\abilities\\ramability.lua"), (3, 0, 2, "bridge")]); has(told, "function ram.setLevel(level) (from line 55): 56-57, 60", "the file itself (from line 0): 3")
    for bad in ("show nothing.here", "show 0x1", "uses nobody+0x4", "path 0x1 0x2"):
        what, *args = bad.split()
        try: getattr(c, what)(*args); assert False, f"{bad}: a mistake must be reported"
        except ValueError as e: print(f"{bad}: {e}")
    some = random.Random(1).sample([f for (f,) in c.ask("SELECT a FROM function WHERE code IS NOT NULL")], 6000); start = time.time()
    with ProcessPoolExecutor(6) as pool: wrong = [w for part in pool.map(pages, [some[i::12] for i in range(12)]) for w in part]
    print(f"{len(some)} functions shown in {time.time() - start:.0f} s, wrong: {len(wrong)}", *wrong[:10], sep="\n"); assert not wrong


def memory():
    """live.py: this program puts objects where the game has them and reads itself. A 64-bit program has nothing else below 4 GB"""
    import live
    k = ctypes.WinDLL("kernel32"); k.VirtualAlloc.restype = ctypes.c_size_t; k.VirtualAlloc.argtypes = ctypes.c_size_t, ctypes.c_size_t, ctypes.c_uint32, ctypes.c_uint32
    MAIN, HEAP = 0xFE0000, 0x2A000000; assert k.VirtualAlloc(MAIN, 0x10000, 0x3000, 4) == MAIN and k.VirtualAlloc(HEAP, 0x100000, 0x3000, 4) == HEAP, "the addresses are taken"
    def put(a, x): b = struct.pack("<f" if isinstance(x, float) else "<I", x); ctypes.memmove(a, b, 4)
    game, ram, other, vehicle, players = HEAP + 0x1000, HEAP + 0x20000, HEAP + 0x30000, HEAP + 0x40000, HEAP + 0x50000
    put(live.MAIN, game); put(game + 0x684, players); put(ram, 0xE2D920); put(ram + 4, 1); put(ram + 0x44, 0.25); put(ram + 0x58, 35.5); put(ram + 0x124, vehicle); put(vehicle + 0x544, 3); put(players + 0x678, vehicle); put(vehicle + 0x53C, HEAP + 0x60000); put(HEAP + 0x60008, HEAP + 0x68000); put(HEAP + 0x69150, HEAP + 0x70000); put(HEAP + 0x700BC, 512.0)
    live._game = g = live.Game(os.getpid()); g.last = {}; live.program.processes = lambda name="": [(99, os.getpid())]
    def ok(got, *want):
        print(got[:900])
        for w in want: assert w in got, f"{w!r} is missing"
    ok(g.show("ram"), "ram at 0x2a020000: ram", "charge", " 0.25", "state", " 1", "35.5", "0x2a040000 vehicle", "the table of ram"); ok(g.show("ram.charge"), "ram.charge at 0x2a020044 = 0.25"); ok(g.show("ram.vehicle*+544"), "= 3"); ok(g.show("car.steer"), "car.steer at 0x2a0700bc = 512"); ok(g.show("vehicle"), "kind", " 3")
    assert [g.place(p)[0] for p in ("ram.charge", "ram.step", "game+684*", "players", "ram.vehicle*", "vehicle")] == [ram + 0x44, 0x7AB5B0, players, players, vehicle, vehicle], "places"
    stop = threading.Event(); threading.Thread(target=lambda: [put(ram + 0x44, 0.25 + i % 40 / 100) or time.sleep(.01) for i in range(10000) if not stop.is_set()], daemon=True).start()
    said = g.watch("ram", 1); stop.set(); time.sleep(.05); ok(said, "charge", "1 of ", "changed "); put(ram + 0x44, 0.5); g.show("ram"); put(ram + 4, 2); ok(g.since("ram"), "ago: 1 of ", "state", "1 -> 2")
    put(other, 0xE2D920)
    for bad, why in (("ram", "2 objects ram"), ("ram@0x2A020000.nothing", "no field nothing"), ("nobody.x", "nothing is called"), ("C_e184e0+8*.damage", "0 objects"), ("specification", "cannot be found by itself"), ("abilities.x", "empty")):
        try: got = g.place(bad); assert False, f"{bad}: {got}"
        except ValueError as e: print(f"{bad}: {e}"); assert why in str(e), why
    assert g.place("ram@0x2A030000+124") == (other + 0x124, None)
    live.ran.add(0x8C0DF0); ok(live.tree(g.c, [0x8C3CF0, 0x8BEE70, 0x7AB5B0]), "0x8bee70 car.drivetrain   called by car.step, which run already", "\n  0x8c3cf0 car.engine", "ram.step"); live._game = None


def server():
    with Client(gamecode.HERE / "mcp_server.py") as c:
        def ok(name, *want, **args):
            t, bad = c.tool(name, **args); print(f"== {name} {args}\n{t[:200]}"); assert not bad, name
            for w in want: assert w in t, f"{w!r} is missing in:\n{t[:1500]}"
        assert len(c.tools) == 11, c.tools
        ok("find", "car.step", words="car step"); ok("show", "called by: ", what="0x8C0DF0"); ok("uses", "car.drivetrain 0x8bee70 call", what=["0x8C3CF0"]); ok("path", "car.step", start="0x8C4840", end="car.engine")
        ok("grep", "ram.step", pattern="extraSpeed", object="ram"); ok("disasm", "008C0DF0: sub", "0xcfc", address="car.step", length="0x10"); ok("disasm", "; car.step", address="0x8C4840")
        for name, args in (("show", {"what": "nothing.here"}), ("disasm", {"address": "nobody"}), ("live", {"place": "ram"}), ("none", {})):
            if name == "live" and the_game_runs(): continue
            t, bad = c.tool(name, **args); print(f"== {name} {args}: {t}"); assert bad and t.startswith("Error: "), "a mistake must be reported"


def real():
    """live and first_calls on the running game. The bridge of compare/ says where the player's car really is"""
    import live
    sys.path.insert(0, str(gamecode.HERE.parent / "compare")); import bridge
    g = live.running(); print(bridge.attach(5)); a, _ = g.place("car.position"); mine, true = struct.unpack("<3f", g.read(a, 12)), struct.unpack("<24f", bridge.ask(bridge.BODY))[12:15]
    print("the car stands at", mine, "and the bridge says", true); assert max(abs(x - y) for x, y in zip(mine, true)) < 2, "`car` does not lead to the player's car"
    for what in ("vehicle.damage" if "damage" in g.c.members(g.c.thing("vehicle")) else "vehicle.kind", "car.gas", "car.steer"): print(g.show(what))
    print(g.watch("car", 1)[:900]); print(live.first_calls()); time.sleep(3); usual = live.first_calls(); print(usual[:300]); time.sleep(2); print(live.first_calls()[:1500]); print(live.first_calls(end=True))
    print(live.first_lines()[:60]); time.sleep(3); lines = live.first_lines(); time.sleep(2); bridge.lua("localPlayer.controllerInterface:resetCallbacks()"); time.sleep(.3); new = live.first_lines(); print(lines[:300], new[:900], live.first_lines(end=True), sep="\n"); assert "of scripts have run" in lines and "resetCallbacks" in new and "resetCallbacks" not in lines
    assert "functions have run" in usual and bridge.lua("return 2+3") == "5" and live.running() is g, "the game goes on"


def the_game_runs():
    import game
    return game.running()


if __name__ == "__main__":
    if "game" in sys.argv: real(); print("OK"); sys.exit()
    readable(); notes_of_others()
    if gamecode.DB.exists(): database(); server(); memory()
    else: print("no database: only made-up functions were tried")
    print("OK")
