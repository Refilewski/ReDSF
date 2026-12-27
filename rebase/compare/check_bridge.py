"""Test of the bridge without the game: bin/obj/test/Driver.exe pretends to be it (the game's real Lua, frames in D3D9)."""
import os, shutil, struct, subprocess, sys, time

import bridge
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
def pixel(name, x, y):
    with open(pre + name, "rb") as h: d = h.read()
    m, w, hh, kind, b = struct.unpack_from("<5I", d); assert m == 0x4F465344 and len(d) == 20 + w * hh * b
    return struct.unpack_from("<f" if kind == 114 else {4: "<4B", 8: "<4e"}[b], d, 20 + (y * w + x) * b)


fake = subprocess.Popen([T / "Driver.exe", EXE, "40"], stdout=subprocess.PIPE, text=True)
try:
    print(fake.stdout.readline().strip())
    for f in ("dsf_bridge.dll", "attach.exe"): shutil.copy(HERE / "bin" / f, T)
    print(bridge.attach(20, T)); check("attaching twice does no harm", "already works" in bridge.attach(5, T))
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

    os.utime(T / "dsf_bridge.dll"); lua("mark = 7"); out = bridge.attach(5, T); s = ask(bridge.STATE).decode()
    check("a new bridge without restarting the game", "new version" in out and lua("return mark") == "7" and "lua 0 " not in s and len(ask(bridge.PICTURE).decode().splitlines()) == 3, s[:60])
    ask(bridge.PLAN, struct.pack("<3fI", 1, 0, 0, 0) * 5); time.sleep(.4); check("plan of a drive after the change", len(ask(bridge.TRACK)) == 5 * 96)
    lua("finished = true"); out, _ = fake.communicate(timeout=20); print(out, end=""); check("the test program ended without a mistake", fake.returncode == 0 and "OK" in out)
except Problem as e: bad.append(str(e)); print("FAILED", e)
finally:
    if bad: time.sleep(.5)
    if fake.poll() is None: fake.kill()
    if bad: print(fake.stdout.read(), end="")
sys.exit(1 if bad else 0)
