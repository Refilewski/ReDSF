"""Tests the MCP server of DaVinci Resolve without its window: Resolve's own fuscript.exe runs a stand-in with a Console (fake_resolve.lua). Prints OK at the end.

  python rebase/film/check_resolve.py live     asks the running Resolve itself, through its real Console (it has to be open); changes nothing
"""
import sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
from stdio_mcp import Client

PROGRAM = Path("C:/Program Files/Blackmagic Design/DaVinci Resolve/fuscript.exe")
if not PROGRAM.is_file(): sys.exit("DaVinci Resolve is not installed")
def tools(c):
    def good(tool, **args): t, bad = c.tool(tool, **args); assert not bad, f"{tool}: {t}"; return t
    def wrong(what, tool, **args): t, bad = c.tool(tool, **args); assert bad and what in t, f"{tool} should have failed with {what!r}: {t}"
    return good, wrong
def pieces(good, wrong):
    assert good("run", code="-- a remark\nprint(1 + 1, 'za\u017c\u00f3\u0142\u0107 \"x\" \\\\')\nreturn 'end'") == '2\tza\u017c\u00f3\u0142\u0107 "x" \\\nend' and good("run", code="local x = 1") == "done" and good("run", code="x = 5; return x") == "5" and good("run", code="return tostring(x)") == "nil"
    assert good("run", code=f"local s = '{'x' * 70000}'; return #s") == "70000"; wrong("nil value", "run", code="return nil + 1"); wrong("piece:2", "run", code="\nreturn (")


def song_beats():
    """A machine at 128 a minute and people who get faster, both made here: the grid and the beats followed one by one have to find them"""
    import numpy as np, song
    rate = 24000; rng = np.random.default_rng(1)
    def played(at): x = rng.normal(0, .003, int((at[-1] + 3) * rate)); hit = np.sin(2 * np.pi * 70 * np.arange(1800) / rate) * np.exp(-np.arange(1800) / 400) + rng.normal(0, .3, 1800) * np.exp(-np.arange(1800) / 150); [x.__setitem__(slice(k, k + 1800), x[k:k + 1800] + hit) for k in (at * rate).astype(int)]; return np.stack([x, x], 1) * .5
    at = .4 + np.arange(120) * 60 / 128; _, (tempo, first, on_grid), _, on_row = song.beats(played(at), rate, 128); off = (first - .4 + 15 / 64) % (30 / 64) - 15 / 64; assert abs(tempo - 128) < .05 and abs(off) < .03 and on_grid > .6 * on_row, (tempo, first, on_grid, on_row)
    at = .4 + np.cumsum(60 / np.linspace(112, 122, 160)); _, (_, _, on_grid), found, on_row = song.beats(played(at), rate, 116); far = [abs(found - t).min() for t in at[4:-4]]; assert max(far) < .03 and on_grid < .6 * on_row, (max(far), on_grid, on_row)


if sys.argv[1:] == ["live"]:
    with Client(HERE / "resolve_server.py") as c: good, wrong = tools(c); print(good("state").split("\nvideo")[0]); pieces(good, wrong)
    sys.exit(print("OK"))
song_beats()
with tempfile.TemporaryDirectory(prefix="dsf-resolve-") as folder:
    films = Path(folder)
    for n in ("a.mp4", "b.mp4", "m.wav", "c.png", "c.mov"): (films / n).write_bytes(b"x")
    from PIL import Image
    Image.new("RGB", (64, 36), (200, 90, 20)).save(films / "still.png")
    with Client(HERE / "resolve_server.py", DSF_FILMS=str(films), DSF_STILL=str(films / "still.png"), DSF_RESOLVE_HAND=f"{PROGRAM}|-l|lua|{HERE / 'fake_resolve.lua'}") as c:
        good, wrong = tools(c); assert "Fake Resolve" in (s := good("state")) and "The user's own" in s and "timeline theirs, 2560x1080, 60 fps" in s, s; pieces(good, wrong)
        clips = [{"file": "a.mp4", "to": 2, "title": 'A "title"', "fade_in": 0.5, "volume": -12}, {"file": "b.mp4", "from": 1, "to": 3.5, "saturation": 1.1, "slope": [1, 1, 0.9], "zoom": 1.1, "fade_out": 1, "picture": "c.mov"}, {"file": "a.mp4", "to": 1, "hit": 0.1, "flash": 0.5, "tremble": 1, "picture": "c.mov", "picture_for": 1.5, "slam": True}, {"file": "b.mp4", "to": 0.2, "hit": 0.1}]
        told = good("cut", project="P", timeline="T", clips=clips, music="m.wav", level=-3); assert "5.70 s" in told and "0-120" in told and "picture\t120-270\tc.mov" in told and "picture\t270-360\tc.mov" in told and "on the track 2" in told and told.count("asked again") == 1 and "refused" not in told and "no " not in told, told
        made = """local t = resolve:GetProjectManager():GetCurrentProject():GetCurrentTimeline(); local v, a = t.tracks.video, t.tracks.audio; local function made(it, kind) for _, x in ipairs(it.comp.made) do if x.kind == kind then return x end end end
local function points(q) local k = {}; for at in pairs(q) do k[#k + 1] = at end; table.sort(k); local s = {}; for _, at in ipairs(k) do s[#s + 1] = at .. ":" .. math.floor(q[at] * 1e4 + 0.5) / 1e4 end; return table.concat(s, " ") end\n"""
        told = good("run", code=made + """print(resolve.saved[1], resolve:GetProjectManager():GetCurrentProject():GetSettings().timelineFrameRate, a[1][1].set.AudioVolume, a[2][1].set.AudioVolume, v[1][2].set.ZoomX, v[1][2].cdl.Slope)
local c = v[1][1]; print(made(c, "TextPlus").StyledText, made(c, "Merge").Background, made(c, "Merge").Foreground, points(made(c, "BrightnessContrast").Gain), c.comp.made.MediaOut1.Input)""")
        assert told == "The user's own\t60\t-12\t-3\t1.1\t1.0000 1.0000 0.9000\nA \"title\"\tin\tTextPlus\t0:0 30:1\tBrightnessContrast", told
        told = good("run", code=made + """local c = v[1][3]; print(points(made(c, "Transform").Size)); print(points(made(c, "Angle") or made(c, "Transform").Angle)); print(points(made(c, "BrightnessContrast").Gain)); print(points(made(v[1][4], "Transform").Size)); print(points(made(v[2][2], "Merge").Size))""").splitlines()
        assert told[0] == "0:1.13 3:1.072 7:1.042 12:1.03 199:1.05" and len(told[1].split()) == 7 and told[2].startswith("0:2.2 ") and told[3].endswith("199:1.02") and told[4].startswith("0:1.8 "), told
        good("cut", project="P", timeline="E", clips=[{"file": "a.mp4", "to": 2, "spin": 30, "pump": [0.5, 1, 1.95]}, {"file": "a.mp4", "to": 2, "whip": 1, "leave": -1}, {"file": "a.mp4", "to": 2, "split": 1, "negative": 0.05}])
        told = good("run", code=made + """local a, b, c = v[1][1], v[1][2], v[1][3]; print(points(made(a, "Transform").Size)); print(points(made(a, "Transform").Angle)); local w = made(b, "Transform"); local s = {}; for _, f in ipairs({ 0, 2, 5, 9, 194, 199 }) do s[#s + 1] = w.Center[f] and w.Center[f][1] or "none" end; print(w.Edges, w.MotionBlur, table.concat(s, " "))
local kinds = {}; for _, x in ipairs(c.comp.made) do kinds[#kinds + 1] = x.kind end; print(table.concat(kinds, " ")); print(points(made(c, "BrightnessContrast").Gain)); print(points(made(c, "BrightnessContrast").Brightness))""").splitlines()
        assert told == ["0:1.5 3:1.21 7:1.06 12:1 29:1 30:1.07 33:1.03 39:1 59:1 60:1.07 63:1.03 69:1 116:1 117:1.07 120:1.03 126:1 199:1.02", "0:30 3:9 6:-1.5 10:0", "3\t1\t1.25 0.84 0.57 0.5 0.5 0.95", "Transform ChannelBoolean Transform ChannelBoolean BrightnessContrast", "0:-1 2:-1 3:1", "0:1 2:1 3:0"], told
        wrong("already", "cut", project="P", timeline="T", clips=clips); wrong("picture 2 is too close", "cut", project="P", timeline="V", clips=[{"file": "a.mp4", "to": 2, "picture": "c.png"}, {"file": "b.mp4", "to": 2, "picture": "c.png"}]); wrong("no file", "cut", project="P", timeline="U", clips=[{"file": "none.mp4"}]); wrong("unknown: colour", "cut", project="P", timeline="U", clips=[{"file": "a.mp4", "colour": 1}])
        wrong("already", "render", name="a"); wrong("letters", "render", name="../a"); told = good("render", name="out"); assert "job j1 started, refused: VideoQuality" in told, told; assert "not drawing now: Complete 100 % out.mp4" in good("rendering")
        assert "[picture" in good("look", at=[1.5]) and good("run", code="return resolve:GetProjectManager():GetCurrentProject():GetCurrentTimeline().at") == "01:00:01:30"
    with Client(HERE / "resolve_server.py", DSF_RESOLVE_HAND=f"{sys.executable}|-c|pass") as c: tools(c)[1]("helper", "state")  # one that ends at once
print("OK")
