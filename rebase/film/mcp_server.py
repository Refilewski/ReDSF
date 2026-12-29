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
CAMS = ["chase", "bonnet", "bumper", "orbit", "side", "front", "wheel", "nose", "quarter", "crane", "dive", "top", "drone", "stand", "tele", "rail", "lift", "hand", "door", "hub", "driver", "free", "game"]
SPLITS = ["slant", "half", "sweep", "swing", "reveal", "spin", "level"]
FORMAT = """One line for each thing; the order of shots is the order in the film.
size 1920x1080 (even numbers) | fps 60 | take NAME | style look=modern2 quality=best | against look=original (the left half; leave out for one style) | split slant  or keys second:part of the left 0-1:tilt in degrees, like: split 0:1:18 2:0.5:18 5:0:18 | labels 1 | sound 1 | hud 0 | apart 0 (1: besides, left and right each in a file of its own, for an editing program) | music C:/song.mp3 0.8 (a file of the user, loudness 0-1)
samples 16 | shutter 180   (cinema quality, with fps 24 and quality=film in the style: so many moments make one picture, 10-bit H.265; 32 for things that rush past close by; slow, about a second a picture in 4K)
shot from=3 to=6.5 speed=1,0.3,1 cam=side [angle=80,110 far=5 high=0.8 fov=40 aim=0.2,0.5 loose=0 shake=0.3 follow=0 take=NAME on=ACTOR]   (from, to: seconds of the take; speed below 1 is slow motion; lists are values the shot goes through)
    like a film camera, also in a shot: lens=35,85 (mm, instead of fov) stop=2.8 (aperture: 1.4 very soft around what is sharp, 8 hardly; 0 off) focus=car,12,car (the car or metres; rests at each, pulled to the next) roll=0,8 (leans, degrees) slide=-3,3 (metres along the road, for rail, lift, hand, stand, tele) hand=1 (a person holds it) hold=1 (dolly zoom: the car keeps its size while far changes) ease=1 (starts and stops gently)
drive NAME at=x,z,heading car=62 seconds=17 wild=0.3 traffic=16 people=0   (or place=1 instead of at; how a drive of this film is made when it is not there: with these lines the film is a whole scene in one file and needs no `drive` before. The same line gives the same drive; the name counts too) | drive NAME after=LEAD,OTHER gap=12 car=271 seconds=17 (behind the car of a drive that stands above it, avoiding all that are named)
take scene:66 (or its name; `scenes` lists them)   (a cutscene of the game itself instead of a drive, from the user's own copy: without a line shot the whole scene with the game's cameras; cam=game is the game's camera at that second, other cameras work too, on=car9 follows another car of it. Without people on foot, faces and voices)
actor blue take=NAME late=1.5   (another car with a drive of its own beside the film's take; make one that fits with `drive` and `after`) | actor red car=171 at=x,z,heading y=12 paint=1 driver=1 (parked) | actor ann person=3 at=x,z,heading (on foot). by=second,left,ahead,turn instead of at: beside the place where the car of the take is at that second (metres, right is below 0; turn 0: the same way as the car); then walk left,ahead and face count from there too. `cast` lists cars, people and animations. shot ... on=blue: the camera follows this actor (not chase, bonnet, bumper)
cue 3.5 blue open left 0.8   (seconds of the TAKE, who, what: open or shut left|right|rearleft|rearright|bonnet|boot and how long it takes; blink left|right|both|off; siren on; brake on; horn; people: walk x,z x,z speed=1.4; face 90; act NAME). The car of the take is called car: open, shut, blink. Nobody walks around walls by himself: choose free points and look at pictures
change 4 fade 1.5 hour=night weather=rain   (from second 4 of the FILM; cut, fade or wipe; seconds it takes; then any settings: look=modern2|console|original hour=day|golden|sunset|dusk|night weather=dry|rain|storm|snow mood=ClearDay... quality=best|max|ultra|high dlss5=0 rays=0 grain=1. Everything of one moment goes in one line)
key 3.5 x y z yaw pitch fov   (a point of the camera of the shot above, with cam=free; seconds of the take, metres, radians, degrees)
Cameras: """ + ", ".join(CAMS) + ". rail, lift and hand stand by the road (rails, a crane, a person); door, hub and driver are fixed to the car. angle: 0 in front of the car, 90 left of it, 180 behind. Lines between two styles: " + ", ".join(SPLITS) + ". Songs of the game are never recorded: they would bring a copyright claim."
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


@server.tool("The cutscenes of the game that a film can use as its take. With a number or name: its cameras with their seconds, and its cars.", scene=text("number or name"))
def scenes(scene=None): return engine("--scenes", *([plain(scene)] if scene else []))


@server.tool("The program drives through the city by itself and keeps it as a drive for films. The user's own drives come from key G in the program and are better.", _read=False, name=text("name of the new drive"), seconds=NUMBER, spot={**INTEGER, "description": "number of a place, from 0; 1 is downtown"}, at=text("instead of a spot: x,z,heading"),
             car={**INTEGER, "description": "number of the car, 62: Tanner's Challenger"}, paint=INTEGER, wild={**NUMBER, "description": "0 calm, 1 with handbrake and crashes"}, traffic={**INTEGER, "description": "cars around, 0-60"}, people={**INTEGER, "description": "0-60"},
             after=text("instead of a place: a drive, or several with commas; the new car follows the first one through the same traffic and avoids them all, for `actor` in a film"), gap={**NUMBER, "description": "metres behind it at the start, 12; the next one 24"})
def drive(name, seconds=40, spot=1, at=None, car=62, paint=0, wild=0.5, traffic=36, people=36, after=None, gap=12):
    if (FILMS / f"takes/{plain(name)}.take").exists(): raise ValueError(f"there is a drive {name} already")
    if after:
        for t in after.split(","):
            if not (FILMS / f"takes/{plain(t)}.take").exists(): raise ValueError(f"no drive {t}")
        return engine("--drive", name, "--with", after, "--gap", gap, "--seconds", seconds, "--car", car, "--paint", paint, "--wild", wild)
    return engine("--drive", name, "--seconds", seconds, *(["--at", at] if at else ["--place", spot]), "--car", car, "--paint", paint, "--wild", wild, "--traffic", traffic, "--people", people)


@server.tool("Cars (numbers and names), people and animations that actors of a film can have.", part=one_of("cars", "people", "women", "men"))
def cast(part="cars"):
    all = {}; now = None
    for l in engine("--cast").splitlines():
        if not l.startswith(" "): now = next(k for k in ("women", "men", "people", "cars") if re.search(rf"\b{k}\b", l)); all[now] = []
        else: all[now].append(l.strip())
    return "; ".join(all[part])


@server.tool("Example films: whole scenes with their drives, to copy with write_film and change. Without a name: what there is.", which=text("name of the example"), name=text("name of your film; its drives are called after it"))
def examples(which=None, name="my-film"):
    if not which: return engine("--mod", "film")
    f = ENGINE.parent / f"sdk/films/{plain(which)}.film"
    if not f.exists(): raise ValueError(f"no example {which}; there are:\n{engine('--mod', 'film')}")
    return f.read_text("utf-8").replace("NAME", plain(name))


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


@server.tool("Pictures of a film at chosen seconds, as one sheet: look at them before recording. Drives of the film that are not there yet are made first, 10 to 15 s each.", name=STRING, at=list_of(NUMBER, "seconds of the film, up to 12; without them the middle of each shot"), draft={**BOOLEAN, "description": "half the size, without DLSS 5 (quick); false: exactly as recorded"})
def look(name, at=None, draft=True):
    f = place(name); engine("--film", f, "--make", limit=600); at = at or [(float(a) + float(b)) / 2 for a, b in re.findall(r"^shot \d+: ([\d.]+)-([\d.]+) s", engine("--check", f), re.M)]; at = at[:12]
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
