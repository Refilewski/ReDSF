"""MCP server dsf-film: drives, films cut from them and recordings, made by our engine without a window.

A take is a drive that was kept (key G in the program, or `drive` here). A film is a text file that says which pieces of takes are shown, by which
cameras, how fast, in which style and weather. The engine draws it into an MP4. Everything lies in engine/films (or in DSF_FILMS).
The same films open in the editor of the program (key J), so a film begun here can be finished by hand, and the other way round.
"""
import os, re, subprocess, sys, time
from pathlib import Path
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
from paths import REBASE
from stdio_mcp import BOOLEAN, INTEGER, NUMBER, STRING, Picture, Server, list_of, one_of, text

EXE, ENGINE = REBASE / "engine/target/release/ReDSF.exe", REBASE / "engine"
FILMS = Path(os.environ.get("DSF_FILMS", ENGINE / "films")); os.environ["DSF_FILMS"] = str(FILMS); HIDDEN = 0x08000000
FORMATS = {"youtube": "1920x1080", "youtube-1440p": "2560x1440", "youtube-4k": "3840x2160", "tiktok": "1080x1920", "square": "1080x1080", "cinema": "2560x1080"}
CAMS = ["chase", "bonnet", "bumper", "orbit", "side", "front", "wheel", "nose", "quarter", "crane", "dive", "top", "drone", "stand", "tele", "free"]
SPLITS = ["slant", "half", "sweep", "swing", "reveal", "spin", "level"]
FORMAT = """One line for each thing; the order of shots is the order in the film.
size 1920x1080 (even numbers) | fps 60 | take NAME | style look=modern2 quality=best | against look=original (the left half; leave out for one style) | split slant  or keys second:part of the left 0-1:tilt in degrees, like: split 0:1:18 2:0.5:18 5:0:18 | labels 1 | sound 1 | hud 0 | apart 0 (1: besides, left and right each in a file of its own, for an editing program) | music C:/song.mp3 0.8 (a file of the user, loudness 0-1)
shot from=3 to=6.5 speed=1,0.3,1 cam=side [angle=80,110 far=5 high=0.8 fov=40 aim=0.2,0.5 loose=0 shake=0.3 follow=0 take=NAME]   (from, to: seconds of the take; speed below 1 is slow motion; lists are values the shot goes through)
change 4 fade 1.5 hour=night weather=rain   (from second 4 of the FILM; cut, fade or wipe; seconds it takes; then any settings: look=modern2|console|original hour=day|golden|sunset|dusk|night weather=dry|rain|storm|snow mood=ClearDay... quality=best|max|ultra|high dlss5=0 rays=0 grain=1. Everything of one moment goes in one line)
key 3.5 x y z yaw pitch fov   (a point of the camera of the shot above, with cam=free; seconds of the take, metres, radians, degrees)
Cameras: """ + ", ".join(CAMS) + ". angle: 0 in front of the car, 90 left of it, 180 behind. Lines between two styles: " + ", ".join(SPLITS) + ". Songs of the game are never recorded: they would bring a copyright claim."
server = Server("dsf-film", "Films made with our engine from drives that were kept: choosing moments, cutting, recording to MP4."); jobs = {}


def plain(name):
    if not re.fullmatch(r"[\w][\w -]{0,60}", name): raise ValueError(f"{name!r}: letters, digits, - and _ only")
    return name


def engine(*args, limit=110):
    if not EXE.exists(): raise ValueError("the engine is not built: rebase/engine/build.ps1")
    p = subprocess.run([EXE, *map(str, args)], cwd=ENGINE, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=limit, creationflags=HIDDEN, stdin=subprocess.DEVNULL)
    if p.returncode: raise ValueError((p.stderr.strip() or p.stdout.strip() or f"exit code {p.returncode}")[-800:])
    return p.stdout.strip()


def place(name):
    f = FILMS / f"{plain(name)}.film"
    if not f.exists(): raise ValueError(f"no film {name}; there are: {', '.join(p.stem for p in FILMS.glob('*.film')) or 'none'}")
    return f


def keep(name, words):
    """Writes a film only when the engine understands it; the one before stays as .film.old"""
    FILMS.mkdir(exist_ok=True); new, f = FILMS / f"{plain(name)}.film.new", FILMS / f"{name}.film"; new.write_text(words.strip() + "\n", "utf-8", newline="\n")
    try: told = engine("--check", new)
    except ValueError: new.unlink(); raise
    if f.exists(): f.replace(FILMS / f"{name}.film.old")
    new.replace(f); return told


@server.tool("Drives that films can be cut from, with their good moments (crash, jump, drift, near miss, speed) and where the car was. Without a name: a list of drives, films and recordings.", name=text("name of a drive"))
def takes(name=None):
    if name: return engine("--takes", plain(name))
    def row(pattern, folder=FILMS): return ", ".join(p.stem for p in sorted(folder.glob(pattern), key=os.path.getmtime, reverse=True)) or "none"
    return f"drives: {row('*.take', FILMS / 'takes')}\nfilms: {row('*.film')}\nrecordings: {row('*.mp4')}\nfolder: {FILMS}"


@server.tool("The program drives through the city by itself and keeps it as a drive for films. The user's own drives come from key G in the program and are better.", _read=False, name=text("name of the new drive"), seconds=NUMBER, spot={**INTEGER, "description": "number of a place, from 0; 1 is downtown"}, at=text("instead of a spot: x,z,heading"),
             car={**INTEGER, "description": "number of the car, 62: Tanner's Challenger"}, paint=INTEGER, wild={**NUMBER, "description": "0 calm, 1 with handbrake and crashes"}, traffic={**INTEGER, "description": "cars around, 0-60"}, people={**INTEGER, "description": "0-60"})
def drive(name, seconds=40, spot=1, at=None, car=62, paint=0, wild=0.5, traffic=36, people=36):
    if (FILMS / f"takes/{plain(name)}.take").exists(): raise ValueError(f"there is a drive {name} already")
    return engine("--drive", name, "--seconds", seconds, *(["--at", at] if at else ["--place", spot]), "--car", car, "--paint", paint, "--wild", wild, "--traffic", traffic, "--people", people)


@server.tool("Cuts a film by itself from the best moments of a drive. Afterwards change it with write_film.", _read=False, name=text("name of the film"), take=STRING, seconds=NUMBER, format=one_of(*FORMATS), compare=one_of("original", "console"), split=text("line between the styles: " + ", ".join(SPLITS)), more=list_of(STRING, "more lines of the film, like: change 4 fade 2 hour=night"))
def make_film(name, take, seconds=20, format="youtube", compare=None, split="sweep", more=()):
    if (FILMS / f"{plain(name)}.film").exists(): raise ValueError(f"there is a film {name} already: change it with write_film")
    extra = [f"size {FORMATS[format]}", *([f"against look={compare}", f"split {split}"] if compare else []), *more]; FILMS.mkdir(exist_ok=True); f = FILMS / f"{name}.film.new"
    try: engine("--direct", plain(take), "--seconds", seconds, "--set", ";".join(extra), "--out", f); words = f.read_text("utf-8")
    finally: f.unlink(missing_ok=True)
    return words + "\n" + keep(name, words)


@server.tool("The text of a film, and when each shot begins and ends.", name=STRING)
def read_film(name): f = place(name); return f.read_text("utf-8") + "\n" + engine("--check", f)


@server.tool("Writes a whole film; a mistake in it changes nothing. " + FORMAT, _read=False, name=STRING, words=text("the whole text of the film"))
def write_film(name, words): return keep(name, words)


@server.tool("Pictures of a film at chosen seconds, as one sheet: look at them before recording.", name=STRING, at=list_of(NUMBER, "seconds of the film, up to 12; without them the middle of each shot"), draft={**BOOLEAN, "description": "half the size, without DLSS 5 (quick); false: exactly as recorded"})
def look(name, at=None, draft=True):
    f = place(name); at = at or [(float(a) + float(b)) / 2 for a, b in re.findall(r"^shot \d+: ([\d.]+)-([\d.]+) s", engine("--check", f), re.M)]; at = at[:12]
    out = FILMS / "look"; out.mkdir(exist_ok=True); told = engine("--film", f, "--still", ",".join(f"{t:g}" for t in at), "--out", out / f.stem, *(["--draft"] if draft else [])); found = [Path(p) for p in re.findall(r"^picture (.+)$", told, re.M)]
    pictures = [Image.open(p).convert("RGB") for p in found]; w, h = pictures[0].size; across = min(len(pictures), 2 if w > h else 4); wide = min(w, 1600 // across); high = round(h * wide / w); sheet = Image.new("RGB", (across * wide, -(-len(pictures) // across) * high))
    for i, (p, t) in enumerate(zip(pictures, at)): x, y = i % across * wide, i // across * high; sheet.paste(p.resize((wide, high), Image.LANCZOS), (x, y)); ImageDraw.Draw(sheet).text((x + 8, y + high - 18), f"{t:.2f} s", (255, 255, 255), stroke_width=2, stroke_fill=(0, 0, 0))
    to = out / f"{f.stem}.jpg"; sheet.save(to, quality=88)
    for p in found: p.unlink()
    return [f"{len(at)} pictures, {to}", Picture(to)]


@server.tool("Records a film into an MP4, in the background; `recording` says how far it is. About 4 s for each second at 1280x720, more when bigger, twice as much with two styles. The graphics card is busy meanwhile: one at a time, and not while the user plays.", _read=False, name=STRING, draft={**BOOLEAN, "description": "half the size, 30 pictures in a second, without DLSS 5"}, start={**NUMBER, "description": "from this second"}, end=NUMBER)
def record(name, draft=False, start=None, end=None):
    if any(j[0].poll() is None for j in jobs.values()): raise ValueError("a film is being recorded; ask `recording`, or `stop_recording`")
    f = place(name); engine("--check", f); out = FILMS / f"{name}{'-draft' if draft else ''}-{time.strftime('%H%M%S')}.mp4"; log = out.with_suffix(".log")
    with open(log, "w", encoding="utf-8") as to: p = subprocess.Popen([EXE, "--film", f, "--out", out, *(["--draft"] if draft else []), *(["--from", str(start)] if start is not None else []), *(["--to", str(end)] if end is not None else [])], cwd=ENGINE, stdin=subprocess.DEVNULL, stdout=to, stderr=subprocess.STDOUT, creationflags=HIDDEN)
    jobs[out.name] = p, out, log; return f"started: {out}"


@server.tool("How far the recordings of this session are.", wait={**NUMBER, "description": "wait up to so many seconds for the end, 0-50"})
def recording(wait=0):
    end = time.monotonic() + min(wait, 50); lines = []
    while time.monotonic() < end and any(j[0].poll() is None for j in jobs.values()): time.sleep(0.5)
    for name, (p, out, log) in jobs.items():
        said = log.read_text("utf-8", errors="replace").strip().splitlines()[-1:] if log.exists() else []; state = "being recorded" if p.poll() is None else "ready" if p.returncode == 0 and out.exists() else "FAILED"
        lines.append(f"{name}: {state}{f', {out.stat().st_size / 1e6:.1f} MB, {out}' if state == 'ready' else ''}; {' '.join(said)}")
        if state == "ready": log.unlink(missing_ok=True)
    return "\n".join(lines) or "nothing was recorded in this session"


@server.tool("Stops the recording started here.", _read=False)
def stop_recording():
    n = 0
    for p, out, log in jobs.values():
        if p.poll() is None:
            p.kill(); p.wait(); n += 1
            for part in [*out.parent.glob(out.stem + ".*part*"), out, log]: part.unlink(missing_ok=True)
    return f"stopped: {n}"


@server.tool("Shows a recording to the user in their player, or the folder with the films.", _read=False, recording=text("name with .mp4; without it the folder"))
def show(recording=None):
    f = FILMS / Path(recording).name if recording else FILMS
    if not f.exists(): raise ValueError(f"no {f.name}")
    os.startfile(f); return f"opened {f}"


if __name__ == "__main__":
    try: server.run()
    finally: stop_recording()
