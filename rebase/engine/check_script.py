"""Tries the scripts of mods in the real window: python check_script.py [ReDSF.exe] [--rust main.wasm] [--picture p.png]

A script in Lua gives every order there is and reads afterwards whether it has worked; beside it one that never ends, which has to be switched off while the others go on.
A copy of the program runs from a folder of its own: no Discord, nothing is sent, the user's settings stay alone. The window shows up for about half a minute.
"""
import ctypes, os, re, shutil, struct, subprocess, sys, tempfile, time, zlib
from ctypes import wintypes
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME
from trywindow import *

TEST = r'''
local step, at, done, seen = 0, 0, false, {}
local function get(n) return redsf.get(n) end
local function near(a, b, d) return a ~= nil and math.abs(a - b) <= d end
local x, z, h, n88, other, hour
-- what is done, how many steps later it is looked at, what must be so then
local plan = {
	{ "car.number", function() n88 = get("car.number.0") redsf.set("car.number", 0, n88 * 1.5) end, 2, function() return near(get("car.number.0"), n88 * 1.5, 1) end },
	{ "car.speed", function() redsf.set("car.speed", 20) end, 2, function() return near(get("car.speed"), 20, 3) end },
	{ "input", function() redsf.set("input", "brake", 1) end, 1, function() return true end },
	{ "car.push", function() redsf.set("car.push", 0, 6, 0) end, 20, function() return get("car.wheels") == 0 end },
	{ "car.spin", function() redsf.set("car.spin", 200) end, 5, function() return seen.air end },
	{ "car.flip", function() redsf.set("car.flip") end, 60, function() return get("car.upright") > 0.9 end },
	{ "car.damage", function() redsf.set("car.damage", 0.5) end, 2, function() return near(get("car.damage"), 0.5, 0.1) end },
	{ "car.repair", function() redsf.set("car.repair") end, 2, function() return get("car.damage") < 0.1 end },
	{ "car.paint", function() redsf.set("car.paint", 1) end, 2, function() return get("car.paint") == math.min(1, get("car.paints") - 1) end },
	{ "car.blink", function() redsf.set("car.blink", 2) end, 2, function() return true end },
	{ "car.place", function() x, z = get("car.x"), get("car.z") redsf.set("car.place", x + 3, z, 45) end, 20, function() return near(get("car.x"), x + 3, 1.5) and near(get("car.heading"), 45, 5) end },
	{ "boost.level", function() redsf.set("boost.level", 3) end, 2, function() return get("boost.full") > 0 end },
	{ "boost.points", function() redsf.set("boost.points", 0) end, 1, function() return get("boost.points") < 5 end },
	{ "world.pace", function() redsf.set("world.pace", 0.5) end, 2, function() return get("world.pace") == 0.5 end },
	{ "world.pace 1", function() redsf.set("world.pace", 1) end, 2, function() return get("world.pace") == 1 end },
	{ "world.traffic", function() redsf.set("world.traffic", 7) redsf.set("world.people", 5) end, 2, function() return get("world.traffic") == 7 and get("world.people") == 5 end },
	{ "world back", function() redsf.set("world.traffic", -1) redsf.set("world.people", -1) end, 2, function() return get("world.traffic") ~= 7 end },
	{ "style", function() hour = get("style.hour") redsf.set("style", "hour", "night") end, 2, function() return get("style.hour") == "night" end },
	{ "style.back", function() redsf.set("style.back") end, 2, function() return get("style.hour") == hour end },
	{ "style wrong", function() redsf.set("style", "nothing", "7") end, 2, function() return true end },
	{ "camera.mode", function() redsf.set("camera.mode", 1) end, 2, function() return get("camera.mode") == 1 end },
	{ "camera.mode 0", function() redsf.set("camera.mode", 0) end, 2, function() return get("camera.mode") == 0 end },
	{ "camera.place", function() redsf.set("camera.place", get("car.x") + 8, get("car.y") + 3, get("car.z"), get("car.x"), get("car.y"), get("car.z"), 50) end, 3, function() return near(get("camera.x"), get("car.x") + 8, 3) and near(get("camera.fov"), 50, 1) end },
	{ "camera.back", function() redsf.set("camera.back") end, 30, function() return not near(get("camera.fov"), 50, 0.01) end },
	{ "traffic.push", function() other = get("cars.1.id") redsf.set("traffic.push", other or 0, 0, 3, 0) end, 3, function() return other ~= nil end },
	{ "traffic.blow", function() redsf.set("traffic.blow", get("cars.1.id") or 0, 20) end, 3, function() return true end },
	{ "text", function() redsf.set("text", "a", 40, 200, 24, "Text of a script") redsf.set("text.colour", "a", 1, 0.8, 0.2, 1) redsf.set("message", "A message of a script", 20) end, 150, function() return true end },
	{ "text.away", function() redsf.set("text.away", "a") end, 2, function() return true end },
	{ "hud", function() redsf.set("hud", 0) end, 10, function() redsf.set("hud", 1) return true end },
	{ "sound", function() redsf.set("sound", "Play_UI_Select") redsf.set("music", "pause") redsf.set("music", "pause") end, 2, function() return true end },
	{ "car.choose", function() for id in string.gmatch(get("car.all"), "%d+") do if tonumber(id) ~= get("car.id") then other = tonumber(id) break end end redsf.set("car.choose", other) end, 5, function() print("paints", get("car.paints")) return seen.car and get("car.id") == other end },
	{ "shift.up", function() redsf.set("shift.up") end, 150, function() return get("shift") == 1 and seen.up end },
	{ "shift.home", function() redsf.set("shift.home") end, 200, function() return get("shift") == 0 and seen.down end },
}
for _, e in { "air", "car", "up", "down", "landed" } do redsf.on(e, function() seen[e] = true end) end
redsf.on("step", function()
	step += 1
	if done or step < 60 then return end
	if at == 0 or step >= plan[at].till then
		if at > 0 then print("RESULT", plan[at][1], plan[at][4]() and "good" or "WRONG") end
		at += 1
		if at > #plan then done = true print("RESULT end good") return end
		plan[at][2]()
		plan[at].till = step + plan[at][3]
	end
end)
'''
# a picture and two buttons; the second one is chosen with the arrows and pressed with Enter
BUTTONS = r'''
redsf.set("ui.panel", "b", 40, 300, 260, 90) redsf.set("ui.picture", "b.p", 50, 310, 32, 32, "dot.png") redsf.set("ui.button", "b.one", 50, 350, 100, 28, "One") redsf.set("ui.button", "b.two", 160, 350, 100, 28, "Two") redsf.set("ui.hold", 1)
local told = false
redsf.on("step", function() if not told and redsf.get("time") > 0.5 and redsf.get("ui.open") == 1 then told = true print("READY", redsf.get("ui.wide")) end end)
redsf.on("ui.button", function(e) print("PRESSED", e.name) redsf.set("ui.picture", "b.q", 0, 0, 9, 9, "none.png") redsf.set("ui.hold", 0) end)
'''
arg = lambda n: sys.argv[sys.argv.index(n) + 1] if n in sys.argv else None
exe0 = Path(sys.argv[1]) if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else HERE / "target/release/ReDSF.exe"
mute.mine()  # rule 3 of AGENTS.md
with tempfile.TemporaryDirectory(prefix="dsf-script-", ignore_cleanup_errors=True) as tmp:
    [(Path(tmp) / d).mkdir() for d in ("config", "save")]
    tmp = Path(tmp).resolve(); exe = tmp / "ReDSF.exe"; shutil.copy(exe0, exe); (tmp / "car-colours-150.png").write_bytes(b""); (tmp / "config/sound.txt").write_text("0 0 1 0 0 0 0"); (tmp / "config/language.txt").write_text("English"); (tmp / "config/graphics.txt").write_text("look=modern2\n")
    mods = {"all": {"main.lua": TEST}, "endless": {"main.lua": "redsf.on('step', function() if redsf.get('time') > 1 then while true do end end end)"}, "future": {"mod.txt": "name = Future\napi = 99", "main.lua": "print('never')"}, "buttons": {"main.lua": BUTTONS}}
    for n, files in mods.items():
        d = tmp / "mods" / n; d.mkdir(parents=True); (d / "mod.txt").write_text(f"name = {n}")
        for f, t in files.items(): (d / f).write_text(t, encoding="utf-8")
    (tmp / "mods/buttons/ui").mkdir(); row = lambda t, b: struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b)); (tmp / "mods/buttons/ui/dot.png").write_bytes(b"\x89PNG\r\n\x1a\n" + row(b"IHDR", struct.pack(">IIBBBBB", 2, 2, 8, 6, 0, 0, 0)) + row(b"IDAT", zlib.compress((b"\0" + b"\xff\x80\0\xff" * 2) * 2)) + row(b"IEND", b""))
    if arg("--rust"): d = tmp / "mods/rust"; d.mkdir(); (d / "mod.txt").write_text("name = Rust"); shutil.copy(arg("--rust"), d / "main.wasm")
    (tmp / "config/mods.txt").write_text("\n".join(d.name for d in (tmp / "mods").iterdir())); env = {k: v for k, v in os.environ.items() if not k.startswith("DSF_")} | {"DSF_GAME_DIR": str(GAME), "DSF_TELEMETRY": "", "DSF_DISCORD": ""}
    p = subprocess.Popen([exe], env=env, cwd=tmp, stderr=subprocess.DEVNULL)
    def log():
        l = list((tmp / "logs").glob("*_window_*.log")); return l[-1].read_text(encoding="utf-8", errors="replace") if l else ""
    try:
        until(lambda: window(p.pid) and "driving" in log(), 40); time.sleep(1); press(window(p.pid), ENTER, ENTER)  # the first page, free play
        if until(lambda: "mod buttons says: READY" in log(), 40): press(window(p.pid), DOWN, DOWN, ENTER)
        if arg("--picture") and until(lambda: "RESULT  traffic.blow" in log(), 90):
            time.sleep(.6); from PIL import ImageGrab; box = wintypes.RECT(); user.GetClientRect(window(p.pid), ctypes.byref(box)); at = wintypes.POINT(0, 0); user.ClientToScreen(window(p.pid), ctypes.byref(at)); ImageGrab.grab((at.x, at.y, at.x + box.right, at.y + box.bottom), all_screens=True).save(arg("--picture"))  # our window only
        until(lambda: p.poll() is not None or "RESULT end" in log() or "mod all: its script is switched off" in log(), 90); t = log(); r = re.findall(r"RESULT  (.+?)  (good|WRONG)", t)
        check("every order did what it says", len(r) > 30 and all(w == "good" for _, w in r), t[-1500:]); print(f"      {len(r)} looked at, wrong: {[n for n, w in r if w != 'good']}")
        check("it came to its end", "RESULT end" in t, t[-1500:]); check("the endless one is switched off, the game goes on", "mod endless: its script is switched off: " in t and "too long" in t and p.poll() is None, t[-600:]); check("one for a newer ReDSF does not run", "never" not in t); check("a wrong setting is written down", "the picture has no nothing=7" in t)
        check("a button of a script is pressed with the keys", "PRESSED  b.two" in t, [l for l in t.splitlines() if "mod buttons" in l]); check("its picture is taken, one that is not there is written down", "dot.png" not in t and "ui/none.png" in t)
        if arg("--rust"): check("the one in Rust runs", "mod rust says: the first script in Rust runs" in t and "mod rust: its script is switched off" not in t, t[-600:])
        print("\n".join(l for l in t.splitlines() if "mod " in l and "RESULT" not in l)[-1500:])
    finally: p.kill(); p.wait()
print("OK" if not bad else f"WRONG: {', '.join(bad)}"); sys.exit(bool(bad))
