"""MCP server dsf-resolve: DaVinci Resolve, also the free one, puts our recordings together.

The free Resolve lets no program in from outside, its menu of scripts is empty since 21.1 and its Lua reads no files. What is left is its Console, where the user
may type Lua: resolve_console.ps1 types there and reads the answers, the way a screen reader does. `start` opens it: a new project, Workspace > Console (resolve_open.ps1).
Nothing is opened to the network and nothing is put into Resolve. The whole scripting interface is there (`run`); its description: C:/ProgramData/Blackmagic Design/
DaVinci Resolve/Support/Developer/Scripting (README.md; in Lua with a colon: resolve:GetProjectManager()). Written for 21.2.2, 2026-12-27.
"""
import base64, os, re, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
from paths import REBASE
from stdio_mcp import NUMBER, STRING, Picture, Server, list_of, text

FILMS = Path(os.environ.get("DSF_FILMS", REBASE / "engine/films")); PROGRAM = Path("C:/Program Files/Blackmagic Design/DaVinci Resolve/Resolve.exe")
HAND = os.environ.get("DSF_RESOLVE_HAND", "").split("|") if os.environ.get("DSF_RESOLVE_HAND") else ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(HERE / "resolve_console.ps1")]  # another one for the test
server = Server("dsf-resolve", "Puts our recordings together in DaVinci Resolve. How to: the skill davinci-resolve."); count, hand = 0, None


def word(x):
    """A value as it is written in Lua"""
    if x is None: return "nil"
    if isinstance(x, bool): return str(x).lower()
    if isinstance(x, (int, float)): return repr(round(x, 5))
    if isinstance(x, dict): return "{" + ", ".join(f"[{word(k)}]={word(v)}" for k, v in x.items()) + "}"
    if isinstance(x, (list, tuple)): return "{" + ", ".join(map(word, x)) + "}"
    return '"' + str(x).replace("\\", "\\\\").replace('"', '\\"').replace("\r", "").replace("\n", "\\n") + '"'


# What stands around every piece: it runs in a room of its own, what it prints is kept together with the value it returns, and marks tell where the answer is
ROUND = """do local s, put = {}, print; local f, e = loadstring(@CODE@, "=piece"); local ok = false; if f then setfenv(f, setmetatable({ print = function(...) local w = {}; for i = 1, select("#", ...) do w[i] = tostring((select(i, ...))) end; s[#s + 1] = table.concat(w, "\\t") end }, { __index = getfenv(1) }));
local got; ok, got = xpcall(f, function(e) return tostring(e) end); if not ok then e = got elseif got ~= nil then s[#s + 1] = tostring(got) end end; if not ok then s[#s + 1] = tostring(e) end; put("redsf" .. "-@N@ " .. (ok and "ok" or "bad") .. "\\n" .. table.concat(s, "\\n") .. "\\nredsf" .. "-@N@ end") end""".replace("\n", " ")


def ask(code, wait=50):
    global count, hand
    if hand is None or hand.poll() is not None: hand = subprocess.Popen(HAND, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8", creationflags=0x08000000)
    count += 1; n = f"{os.getpid()}n{count}"; line = ROUND.replace("@N@", n).replace("@CODE@", word(code))
    try: hand.stdin.write(f"{n} {wait} {base64.b64encode(line.encode()).decode()}\n"); hand.stdin.flush()
    except OSError: pass  # it has ended: nothing comes below
    for again in range(3):
        for l in hand.stdout:
            how, _, said = l.strip().partition(" ")
            if how in ("ok", "bad"): break
        else:  # the helper goes away now and then while it waits (seen 2026-12-27, cause unknown): a new one only asks for the answer, the line is never typed twice
            hand = subprocess.Popen(HAND, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8", creationflags=0x08000000); hand.stdin.write(f"{n} {wait} -\n"); hand.stdin.flush(); continue
        break
    else: raise ValueError("the helper for the Console ended three times: a message window may be open in Resolve. The user closes it")
    said = base64.b64decode(said).decode("utf-8", "replace")
    if how != "ok": raise ValueError(said)
    how, _, said = said.partition("\n")
    if how != "ok": raise ValueError(said[-1500:].strip())
    return said.strip("\n")


def media(name):
    f = Path(name); f = f if f.is_absolute() else FILMS / f
    if not f.is_file(): raise ValueError(f"no file {f}")
    return f.as_posix()


@server.tool("Is Resolve there, which project and timeline are open, what the timeline holds. When its Console is closed, the answer says what the user has to click.")
def state():
    return ask("""local p = resolve:GetProjectManager():GetCurrentProject(); local t = p and p:GetCurrentTimeline(); print(resolve:GetProductName() .. " " .. resolve:GetVersionString() .. ", page " .. resolve:GetCurrentPage())
print(p and "project " .. p:GetName() .. ", timelines " .. p:GetTimelineCount() or "no project")
if t then
  local s = t:GetSettings(); print("timeline " .. t:GetName() .. ", " .. s.timelineResolutionWidth .. "x" .. s.timelineResolutionHeight .. ", " .. s.timelineFrameRate .. " fps, frames " .. t:GetStartFrame() .. "-" .. t:GetEndFrame())
  for _, k in ipairs({ "video", "audio" }) do for i = 1, t:GetTrackCount(k) do for _, c in ipairs(t:GetItemListInTrack(k, i) or {}) do print(k .. " " .. i .. " " .. c:GetStart() .. "-" .. c:GetEnd() .. " " .. c:GetName()) end end end
end""")


@server.tool("Runs a piece of Lua 5.1 in the Console of Resolve; `resolve` is the beginning of its scripting interface, what it prints and what it returns come back. Never delete or overwrite the user's own projects.", _read=False, code=STRING, wait={**NUMBER, "description": "seconds, up to 50"})
def run(code, wait=30): return ask(code, min(wait, 50)) or "done"


@server.tool("Puts recordings together on a new timeline, one after another, in a project of its own (made when it is not there; the user's own open project is saved first). Then change it with `run` and draw it with `render`.", _read=False,
             project=text("name of the project, like ReDSF showcase"), timeline=text("name of the new timeline"), clips=list_of({"type": "object"}, "in order: {file (in engine/films, or a whole path), from, to (seconds of the file, without them the whole), slope [r,g,b], offset [r,g,b], power [r,g,b], saturation (the grade, CDL), zoom, volume (dB, of its own sound), picture (a see-through PNG over this clip, as captions.py draws them: comes and goes by itself; Resolve gives a PNG 5 s, so where pictures come closer together give films with transparency, captions.py film()), picture_for (seconds, also over the clips after it), slam (true: the picture falls into its place on the cut), hit (0.08: the zoom jumps with the cut and settles), flash (0-1, white light with the cut), tremble (0-1), spin (degrees: comes in turned and settles, 15 to 40), whip (-1 to 1: is thrown in from the side, blurred), leave (-1 to 1: is thrown out at its end; the next clip's whip with the same sign goes on with it), pump ([seconds]: the zoom kicks there again), split (0-2: red and blue go apart for a moment), negative (seconds, inverted colours at its beginning), title (Text+ over this clip), size (of the title), up (its height, 0-1), fade_in, fade_out (seconds, from and to black)}"),
             music=text("a sound file under the whole film"), level={**NUMBER, "description": "of the music, dB"}, width=NUMBER, height=NUMBER, fps=NUMBER)
def cut(project, timeline, clips, music=None, level=None, width=2560, height=1080, fps=60):
    if not clips: raise ValueError("no clips")
    plan = [{**{k: v for k, v in c.items() if v is not None}, "file": media(c["file"]), **({"picture": media(c["picture"])} if c.get("picture") else {})} for c in clips]; odd = {k for c in clips for k in c} - {"file", "from", "to", "slope", "offset", "power", "saturation", "zoom", "volume", "picture", "picture_for", "slam", "hit", "flash", "tremble", "spin", "whip", "leave", "pump", "split", "negative", "title", "size", "up", "fade_in", "fade_out"}
    if odd: raise ValueError(f"unknown: {', '.join(sorted(odd))}")
    music = media(music) if music else None; said = []; work = [(doing, i, plan[i:i + size]) for doing, size in (("clips", 40), ("effects", 20), ("pictures", 20)) for i in range(0, len(plan), size) if doing != "pictures" or any("picture" in c for c in plan[i:i + size])] + [("end", 0, [])]
    for doing, before, some in work:
        try: said.append(ask(piece(some, music, level, project, timeline, width, height, fps, doing, before), 90))
        except ValueError as e: raise ValueError(f"{e}" + (f"\n(at {doing} from {before + 1}: the timeline {timeline} is not finished, take another name)" if said else "")) from None
    return "\n".join(s for s in said if s)


def piece(plan, music, level, project, timeline, width=2560, height=1080, fps=60, doing="all", before=0):
    """resolve_cut.lua with its plan before it, whole or a part of the work"""
    return f'local plan, music, level, fps = {word(plan)}, {word(music)}, {word(level)}, {fps}; local W, H = "{int(width)}", "{int(height)}"; local called, name, doing, before = {word(project)}, {word(timeline)}, {word(doing)}, {before}\n' + (HERE / "resolve_cut.lua").read_text("utf-8")


@server.tool("Draws the open timeline into an MP4 in engine/films; `rendering` says how far it is.", _read=False, name=text("name of the file, without .mp4"), megabits={**NUMBER, "description": "in a second; the free 21.2.2 refuses any and writes about 130, so make a lighter copy with ffmpeg"})
def render(name, megabits=60):
    if not re.fullmatch(r"[\w][\w -]{0,60}", name): raise ValueError("letters, digits, - and _ only")
    if (FILMS / f"{name}.mp4").exists(): raise ValueError(f"there is {name}.mp4 already")
    want = dict(SelectAllFrames=True, TargetDir=str(FILMS), CustomName=name, ExportVideo=True, ExportAudio=True, VideoQuality=int(megabits * 1000), AudioCodec="aac", AudioBitDepth=16, AudioSampleRate=48000)
    return ask(f"""local p = resolve:GetProjectManager():GetCurrentProject()
if p:IsRenderingInProgress() then error("it renders already", 0) end; if not p:SetCurrentRenderFormatAndCodec("mp4", "H264") then error("no H.264", 0) end
local refused = {{}}; for k, v in pairs({word(want)}) do if not p:SetRenderSettings({{ [k] = v }}) then refused[#refused + 1] = k end end; refused = #refused > 0 and ", refused: " .. table.concat(refused, " ") or ""
local job = p:AddRenderJob(); if not job then error("the job was refused" .. refused, 0) end; print("job " .. job .. (p:StartRendering({{ job }}, false) and " started" or " did not start") .. refused)""")


@server.tool("How far the drawing of `render` is.", wait={**NUMBER, "description": "wait up to so many seconds for the end, 0-45"})
def rendering(wait=0):
    end = time.monotonic() + min(wait, 45)
    while True:
        said = ask("""local p = resolve:GetProjectManager():GetCurrentProject(); local l = p:GetRenderJobList(); local j = l[#l]; if not j then return "nothing was drawn" end
local s = p:GetRenderJobStatus(j.JobId); return (p:IsRenderingInProgress() and "being drawn: " or "not drawing now: ") .. tostring(s.JobStatus) .. " " .. tostring(s.CompletionPercentage) .. " % " .. tostring(j.OutputFilename) .. " " .. tostring(s.Error or "")""")
        if not said.startswith("being") or time.monotonic() > end: return said.strip()
        time.sleep(1)


@server.tool("The picture of the open timeline at chosen seconds, as Resolve shows it, with grades and titles.", at=list_of(NUMBER, "seconds, up to 6"))
def look(at):
    from PIL import Image
    out = []; talk = FILMS / "resolve"; talk.mkdir(parents=True, exist_ok=True)
    for i, s in enumerate(at[:6]):
        f = talk / f"look{i}.png"; f.unlink(missing_ok=True)
        ask(f"""local p = resolve:GetProjectManager():GetCurrentProject(); local t = p:GetCurrentTimeline(); local fps = tonumber(t:GetSettings().timelineFrameRate); local r = math.floor(fps + 0.5); local f = math.floor({float(s)} * fps + 0.5) + t:GetStartFrame()
local page = resolve:GetCurrentPage(); if page == "deliver" or page == "media" then resolve:OpenPage("edit") end
t:SetCurrentTimecode(("%02d:%02d:%02d:%02d"):format(math.floor(f / r / 3600), math.floor(f / r / 60) % 60, math.floor(f / r) % 60, f % r)); if bmd and bmd.wait then bmd.wait(0.3) end
for try = 1, 4 do if p:ExportCurrentFrameAsStill({word(str(f))}) then return end; if bmd and bmd.wait then bmd.wait(0.25) end end; error("no picture", 0)""")  # refused while effects of this frame are still being worked out
        for _ in range(40):
            if f.exists() and f.stat().st_size: break
            time.sleep(0.1)
        im = Image.open(f).convert("RGB"); im.thumbnail((1200, 1200)); to = f.with_suffix(".jpg"); im.save(to, quality=88); f.unlink(); out.append(Picture(to))
    return out


def engine_runs(): return "redsf.exe" in subprocess.run(["tasklist", "/fi", "imagename eq ReDSF.exe"], capture_output=True, text=True, stdin=subprocess.DEVNULL).stdout.lower()


@server.tool("Starts DaVinci Resolve and opens a new project and the Console by itself, in about 15 s, without mouse and keyboard; the window goes behind the others. Not while ReDSF runs: the card's memory is not enough for both.", _read=False)
def start():
    if engine_runs(): raise ValueError("ReDSF runs. Either Resolve or the engine, never both: end the engine first")
    seen = subprocess.run(["powershell.exe", "-NoProfile", "-Command", "Get-Process Resolve -ErrorAction SilentlyContinue | ForEach-Object { [string]$_.MainWindowHandle }"], capture_output=True, text=True, stdin=subprocess.DEVNULL).stdout.split()
    if not any(h != "0" for h in seen): os.startfile(PROGRAM)  # one without a window is a leftover of an earlier run (seen 2026-12-27): a new one starts beside it
    r = subprocess.run(["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(HERE / "resolve_open.ps1"), "open", time.strftime("ReDSF start %Y-%m-%d %H%M%S")], capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=110, creationflags=0x08000000)
    if r.returncode: raise ValueError((r.stderr or r.stdout).strip()[:600])
    return state()


@server.tool("Saves the open project and closes Resolve. Only when a project of ours is open (its name begins with ReDSF) and nothing is being drawn; plays a finished film of engine/films on the TV afterwards, when one is named.", _read=False, film=text("file in engine/films to play for the user, may be left out"))
def finish(film=None):
    to = media(film) if film else None
    ask("""local m = resolve:GetProjectManager(); local p = m:GetCurrentProject(); if p:IsRenderingInProgress() then error("it still renders", 0) end
if p:GetName():sub(1, 5) ~= "ReDSF" then error("the user's own project is open: " .. p:GetName() .. ". Resolve stays open", 0) end; if not m:SaveProject() then error("the project was not saved. Resolve stays open", 0) end""")
    try: ask("resolve:Quit()", 5)
    except ValueError: pass  # it closes before it answers
    for _ in range(30):
        if "resolve.exe" not in subprocess.run(["tasklist", "/fi", "imagename eq Resolve.exe"], capture_output=True, text=True, stdin=subprocess.DEVNULL).stdout.lower(): break
        time.sleep(1)
    else: raise ValueError("Resolve is still there after 30 s: it may ask something")
    if to: import play_film; play_film.play(to)
    return "saved and closed" + (f", {Path(to).name} plays" if to else "")


if __name__ == "__main__": server.run()
