"""Test of the bridge without the game: bin/obj/test/Driver.exe pretends to be it (the game's real Lua, frames in D3D9)."""
import ctypes, os, re, shutil, sqlite3, struct, subprocess, sys, time

import bridge
sys.path.insert(0, str(bridge.HERE.parent / "code")); import gamecode
from bridge import HERE, Problem, ask, lua
from paths import EXE

bridge.PIPE += "-test"  # the game may work next to it
T = HERE / "bin/obj/test"; bad = []


def check(name, ok, info=""):
    print(("ok     " if ok else "FAILED ") + name, info)
    if not ok: bad.append(name)
def fails(f):
    try: return "no error: " + str(f())
    except Problem as e: return str(e)
def read(a):
    """A byte of the program's memory"""
    k = ctypes.WinDLL("kernel32"); k.OpenProcess.restype = ctypes.c_void_p; h = ctypes.c_void_p(k.OpenProcess(0x10, False, pid)); b = ctypes.c_ubyte()
    assert k.ReadProcessMemory(h, ctypes.c_void_p(a), ctypes.byref(b), 1, None); k.CloseHandle(h); return b.value
def pixel(name, x, y):
    with open(pre + name, "rb") as h: d = h.read()
    m, w, hh, kind, b = struct.unpack_from("<5I", d); assert m == 0x4F465344 and len(d) == 20 + w * hh * b
    return struct.unpack_from("<f" if kind == 114 else {4: "<4B", 8: "<4e"}[b], d, 20 + (y * w + x) * b)


fake = subprocess.Popen([T / "Driver.exe", EXE, "40"], stdout=subprocess.PIPE, text=True)
try:
    print(fake.stdout.readline().strip())
    for f in ("dsf_bridge.dll", "attach.exe"): shutil.copy(HERE / "bin" / f, T)
    told = bridge.attach(20, T); print(told); pid = int(re.search(r"process (\d+)", told)[1]); check("attaching twice does no harm", "already works" in bridge.attach(5, T))
    time.sleep(.5); s = ask(bridge.STATE).decode(); check("the game calls Lua and draws", " frames 0 " not in s and not s.startswith("lua 0"), s)
    check("counting", lua("return 2+3") == "5"); check("letters outside ASCII", lua("return 'zażółć'") == "zażółć")
    a = float(lua("return counter")); time.sleep(.3); check("the game's data is seen and changes", float(lua("return counter")) > a > 0)
    e = fails(lambda: lua("x = = 2")); check("a mistake in the text", "bridge:1:" in e, e); e = fails(lambda: lua("return missing.field")); check("a mistake while running", "nil value" in e, e)
    check("game.lua loads in the game's Lua", lua((HERE / "game.lua").read_text("utf-8")) == "ok" and "shift" in lua("return DSF.state()"), lua("return DSF.state()").replace("\n", "; ")[:90])
    t = time.time(); n = 200
    for i in range(n): assert lua(f"return {i}") == str(i)
    check("200 commands in a row", True, f"{(time.time() - t) / n * 1000:.1f} ms each")

    passes = ask(bridge.PICTURE).decode(); print(passes, end="")
    check("list of the passes", [l.split(" target ")[1].split(" ", 1)[1] for l in passes.splitlines()] == [
        "64x64 format 114 samples 0 depth 0 draws 1 triangles 2", "320x180 format 113 samples 0 depth 75 draws 20 triangles 40", "320x180 format 22 samples 0 depth 0 draws 1 triangles 2"])
    pre = str(T / "zażółć"); print(ask(bridge.PICTURE, f"{pre}\n0 1 -1".encode()).decode(), end="")
    check("16F target: colour and alpha", [round(v, 2) for v in pixel("-1.raw", 2, 2)] == [1, 0, 0, .5], pixel("-1.raw", 2, 2))
    check("16F target: background", [round(v * 255) for v in pixel("-1.raw", 2, 170)] == [0x10, 0x20, 0x30, 0x40]); check("R32F target", abs(pixel("-0.raw", 9, 9)[0] - .5) < .01)
    check("finished frame", pixel("-frame.raw", 5, 5)[:3] == (0, 255, 0) and pixel("-frame.raw", 300, 170)[:3] == (255, 0, 0))
    e = fails(lambda: ask(bridge.PICTURE, f"{pre}\n9".encode())); check("a pass that is not there", "there was no pass" in e, e)

    ask(bridge.PLAN, b"".join(struct.pack("<3fI", i / 10, 0, float("nan") if i < 5 else .25, 0) for i in range(10))); time.sleep(.6)
    r = list(struct.iter_unpack("<24f", ask(bridge.TRACK)))
    check("plan of a drive: 10 steps in a row", len(r) == 10 and all(r[i + 1][12] - r[i][12] == 1 for i in range(9)) and r[9][3] == .25 and abs(r[9][7] - .9) < 1e-6)
    check("body of the player's car", len(ask(bridge.BODY)) == 96)

    ask(bridge.SCENE, struct.pack("<I", 1) + b"".join(struct.pack("<2I", t, len(b)) + b for t, b in ((0, b"return 'hello'"), (0, b"error('wrong', 0)"), (0xFFFFFFFF, b"return 'mine=5'")))); time.sleep(.1); early = ask(bridge.RECORD)
    ask(bridge.PLAN, struct.pack("<3fI", 1, 0, 0, 0) * 5); time.sleep(.3); told = ask(bridge.RECORD).decode().splitlines(); ask(bridge.SCENE); time.sleep(.1); size = len(ask(bridge.RECORD)); time.sleep(.1)
    check("a scene: waits for its plan, runs its Lua, tells mistakes and values, ends", not early and told[:2] == ["0 did hello", "0 error wrong"] and told[2].startswith("0 now body=1 ") and told[2].endswith(" mine=5") and len(ask(bridge.RECORD)) == size, told[:3])
    ask(bridge.CLOCK, struct.pack("<2fI", 1 / 120, 5, 1)); e = fails(lambda: ask(bridge.CLOCK, struct.pack("<2fI", 9, 1, 1))); ask(bridge.CLOCK, struct.pack("<2fI", 0, 0, 0)); check("the clock and chance of the game can be taken over and given back", "at most 0.1 s" in e, e)

    def ran(): return {a for a, in struct.iter_unpack("<I", ask(bridge.FIRST))}
    names = {n: int(a, 16) for a, n in re.findall(r"^(0x\w+) (lua\w+)", (HERE.parent / "code/names.txt").read_text("utf-8"), re.M)}; code = {n: read(a) for n, a in names.items()}
    e = fails(ran); check("first calls: nothing waits yet", "nothing waits" in e, e); n = int(ask(bridge.FIRST, struct.pack(f"<{len(names)}I", *names.values())))
    lua("return 2+3"); time.sleep(.3); usual = ran(); lua("return 2+3"); again = ran(); lua("return next({1})"); new = ran()
    check("first calls: each function is told once, and a new command shows its own", n == len(names) > 60 and names["lua_pcall"] in usual and not again and names["luaH_next"] in new and not new & usual, f"{len(usual)}, then {len(again)}, then {[k for k, a in names.items() if a in new]} of {n}")
    if gamecode.DB.exists():  # the same through the tool of dsf-code, with every function of the game
        import live
        attach, bridge.attach = bridge.attach, lambda *_: ""; print(live.first_calls(libraries=True)[:60]); lua("return 2+3"); time.sleep(.5); live.first_calls(); lua("return 2+3"); none = live.first_calls(); lua("return string.rep('ab', 3)"); new = live.first_calls()
        live.first_calls(again=True); lua("return 2+3"); quiet = live.first_calls(); lua("return string.rep('ab', 3)"); back = live.first_calls(); bridge.attach = attach
        check("first calls: the code behind a new command among all functions", [".rep" in x for x in (none, new, quiet, back)] == [False, True, False, True], f"{new}\n--{none}\n--{quiet}\n--{back}")
    def lines(): return [l.split(" ", 3) for l in ask(bridge.LINES).decode().splitlines()]
    def mine(rows, first): return [int(a) for a, f, _, n in rows if int(f) == first and "bridge" in n]
    e = fails(lines); check("lines of the scripts: nothing is followed yet", "nothing waits" in e, e)
    lua("function chosen(x)\n  if x then\n    return 1\n  end\n  return 2\nend\nold = coroutine.create(function()\n  coroutine.yield()\n  local late = 1\n  coroutine.yield()\n  local after = 2\nend) coroutine.resume(old)")
    ask(bridge.LINES, b"start"); lua("chosen(false)"); one = lines(); lua("chosen(false)"); same = lines(); lua("chosen(true)"); two = lines(); lua("coroutine.resume(old)"); deep = lines()
    check("lines of the scripts: each once, a new branch shows itself, also in a coroutine that is older", (mine(one, 1), mine(same, 1), mine(two, 1), mine(deep, 7)) == ([2, 5], [], [3], [9, 10]), "" if mine(deep, 7) == [9, 10] else (one, same, two, deep))
    ask(bridge.LINES, b"".join(struct.pack("<2I", int(s), int(a)) for a, _, s, _ in two)); lua("chosen(false)"); quiet = mine(lines(), 1); lua("chosen(true)"); back = mine(lines(), 1); ask(bridge.LINES, b"end"); lua("chosen(true) coroutine.resume(old)")
    check("lines of the scripts: told again when asked, and nothing is left at the end", quiet == [] and back == [3] and "nothing waits" in fails(lines) and lua("return tostring(debug.gethook())") == "nil", (quiet, back))
    if gamecode.DB.exists():  # everything that Lua holds, read from outside
        import live, luamap
        lua("""thing = {speed = 12.5, name = 'Challenger', on = true, wheels = {10, 20, 30}, [7] = 'seven', ['two words'] = 2}; thing.self = thing; thing.place = vec.vector(1.5, -2, 3, 1); setmetatable(thing, {__index = {base = 1}})
            local hidden = {secret = 'found'}; function thing.go() return hidden end; co = coroutine.create(function() local deep = 'in a coroutine' coroutine.yield() return deep end) coroutine.resume(co)""")
        T1, T2 = T / "lua.txt", T / "lua.db"; luamap.write(live.Game(pid), T1, T2); other = sqlite3.connect(f"file:{T2.as_posix()}?mode=ro", uri=True); other.execute("SELECT * FROM value").fetchall()
        told = luamap.write(live.Game(pid), T1, T2); print(told); check("all of Lua: written again while another program has it open", other.execute("SELECT COUNT(*) FROM value WHERE path = 'string.rep'").fetchone() == (1,)); other.close(); had = T1.read_text("utf-8").splitlines()
        want = ["thing.speed  number  12.5", "thing.name  string  Challenger", "thing.on  boolean  true", "thing.wheels[3]  number  30", "thing[7]  string  seven", "thing['two words']  number  2", "thing.self  table  (= thing)", "thing.place  userdata  vector 1.5 -2 3 1", "thing<meta>.__index.base  number  1", "thing.go<hidden>.secret  string  found", "string.rep  function  0x5fd5c0", "math.pi  number  3.14159"]
        missing = [w for w in want if not any(l.startswith(w) for l in had)] + ["the coroutine"] * (not any(l.startswith("co<stack") and l.endswith("in a coroutine") for l in had))
        check("all of Lua: values, tables, metatables, hidden variables, coroutines, addresses", not missing and "left out" not in told, missing)
        keys = {k for k in lua("local t = {} for k in pairs(_G) do if type(k) == 'string' then t[#t + 1] = k end end return table.concat(t, ' ')").split()}; seen = {re.split(r"[.\[< ]", l)[0] for l in had}
        check("all of Lua: every global that the game itself lists", len(keys) > 20 and keys <= seen, f"{len(keys)}, missing: {sorted(keys - seen)}")
    ask(bridge.FIRST, b"end"); check("first calls: the end gives the game its code back", {n: read(a) for n, a in names.items()} == code and lua("return 2+3") == "5")

    os.utime(T / "dsf_bridge.dll"); lua("mark = 7"); out = bridge.attach(5, T); s = ask(bridge.STATE).decode()
    check("a new bridge without restarting the game", "new version" in out and lua("return mark") == "7" and "lua 0 " not in s and len(ask(bridge.PICTURE).decode().splitlines()) == 3, s[:60])
    ask(bridge.PLAN, struct.pack("<3fI", 1, 0, 0, 0) * 5); time.sleep(.4); check("plan of a drive after the change", len(ask(bridge.TRACK)) == 5 * 96)
    lua("finished = true"); out, _ = fake.communicate(timeout=20); print(out, end=""); check("the test program ended without a mistake", fake.returncode == 0 and "OK" in out)
except Problem as e: bad.append(str(e)); print("FAILED", e)
finally:
    if bad: time.sleep(.5)
    if fake.poll() is None: fake.kill()
    if bad and not fake.stdout.closed: print(fake.stdout.read(), end="")
sys.exit(1 if bad else 0)
