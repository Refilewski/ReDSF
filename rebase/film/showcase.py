"""Films that show the engine, cut on the beats of a song from the game. What is in one is written in its plan, plans/<name>.py; pictures over it: captions.py; the song: song.py.

  python rebase/film/showcase.py weather --stills          one sheet with the beginning and the end of every shot (engine/films/look/weather.jpg)
  python rebase/film/showcase.py weather --record [name]   records what is new, one film after another, with a rest for the graphics card
  python rebase/film/showcase.py calm --finish [name]             after --record, for a plan with FPS and FINISH: blends the frames and gives all recordings one look
  python rebase/film/showcase.py weather --music           the piece of the song with our own thuds and whooshes
  python rebase/film/showcase.py weather --captions        the captions as films with transparency, as long as the edit needs them
  python rebase/film/showcase.py weather --cut "ReDSF weather"   the edit in the running DaVinci Resolve, through its Console (Workspace > Console has to be open); the name of a new timeline in the project "ReDSF showcase"
  python rebase/film/showcase.py weather --paste "ReDSF weather"   the same as one line of Lua on the clipboard, for that Console
  python rebase/film/showcase.py weather --proof ReDSF-weather.mp4   the finished film: a sheet with an early and the last picture of every cut (engine/films/look/w-proof-*.jpg), black and frozen places, loudness
The drives (v2-*.take) were made by the program itself: ReDSF.exe --drive, wild 1.
"""
import runpy, re, subprocess, sys, time, zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent; ENGINE = HERE.parent / "engine"; FILMS = ENGINE / "films"; EXE = ENGINE / "target/release/ReDSF.exe"; sys.path.insert(0, str(HERE.parent / "common")); PROJECT, SIZE = "ReDSF showcase", "2560x1080"


# ---- what a plan is made of. It gives SONG, START (second of the song), BEAT (seconds; the longest one when they differ), NAME (of its files) and may give BEATS, EARLY, LATE, LEVEL, CLIPS_AT, LOUD, END (the film under the last picture, its second, its grade)
def grade(slope, power, saturation): return dict(slope=slope, power=power, saturation=saturation)


SHOTS, CUTS, LINES, PLAYS = {}, [], {}, {}
def play(name, text, begin=0.):
    """A scene in which the program plays the game after a script (engine/src/play.rs): with instruments, Shift, menu. begin: from which second it is used"""
    PLAYS[name] = ("\n".join(l.strip() for l in text.strip().splitlines()) + "\n", begin)
def shot(name, beats, take, at, cam, mood, look, pace=(1,), keys=(), film=None, old=False, early=None):
    """beats, drive, from which second, camera, hour and weather, grade; pace: as in film.rs; keys: points of an own camera, spread over the shot; early: seconds before the used part (the first lightning comes 2 s after the beginning).
    old: True: once more in the Original look, as name-old; "only": just in that look. LINES[name]: beat of the shot, how much belongs to the left style, tilt of the line"""
    one = dict(beats=beats, take=take, at=at, cam=cam, mood=mood, look=look, pace=pace, keys=keys, film=film, old=False, early=early)
    if old != "only": SHOTS[name] = one
    if old: SHOTS[name + ("" if old == "only" else "-old")] = {**one, "old": True, "look": look if old == "only" else {}, "film": film or "old"}
def cut(name, beats, at=0, **more):
    """shot, beats, from which beat of it. hit: it comes with a jump of the zoom, flash: and with a white one, tremble: shaken, spin, whip, leave, split, negative: as in `cut` of resolve_server.py; pump: beats of the cut on which the zoom kicks again; back: played backwards; caption: a picture and how many beats it stays"""
    CUTS.append((name, beats, at, {"hit": .08, **more}))


SONG, START, BEAT, NAME, BEATS, EARLY, LATE, LEVEL, CLIPS_AT, LOUD, FPS, FINISH, END = "", 0, .5, "", (), .2, .12, -2, -13, 1.12, 60, "", ("sf-19-end.mp4", .1, {})
def load(plan): globals().update({k: v for k, v in runpy.run_path(str(HERE / f"plans/{plan}.py"), dict(shot=shot, cut=cut, grade=grade, LINES=LINES, play=play)).items() if k.isupper() and k in globals()})


def when(beat):
    """Second of the film on which a beat falls: a song played by people has no even beats, BEATS holds them"""
    if not BEATS: return beat * BEAT
    i = min(int(beat), len(BEATS) - 1); return BEATS[i] + (beat - i) * (BEATS[i + 1] - BEATS[i] if i + 1 < len(BEATS) else BEAT)


# ---- from the plan to films
def curve(v, at):
    """The same smooth line as `curve` in film.rs"""
    if len(v) < 2: return v[0]
    x = min(max(at, 0), 1) * (len(v) - 1); i = min(int(x), len(v) - 2); k = x - i; p = lambda j: v[min(max(j, 0), len(v) - 1)]; a, b, ta, tb = p(i), p(i + 1), (p(i + 1) - p(i - 1)) / 2, (p(i + 2) - p(i)) / 2
    return a * (2 * k ** 3 - 3 * k * k + 1) + ta * (k ** 3 - 2 * k * k + k) + b * (3 * k * k - 2 * k ** 3) + tb * (k ** 3 - k * k)


def films():
    """{name: (text, {shot: second of the film where its used part begins})}"""
    out, sets = {}, {}
    for name, s in SHOTS.items(): sets.setdefault(s["film"] or "main", []).append((name, s))
    main = sets.pop("main", []); part = -(-len(main) // 3); sets = {**{f"main{i + 1}": main[i * part:(i + 1) * part] for i in range(3) if main[i * part:(i + 1) * part]}, **sets}
    for film, shots in sets.items():
        t, text, begin, line = 0., [], {}, []; first = "" if film.startswith("lines") else None
        for name, s in shots:
            early = EARLY if s["early"] is None else s["early"]; long = s["beats"] * BEAT + early + LATE; mean = 128 / sum(1 / max(curve(s["pace"], (i + .5) / 128), .05) for i in range(128)); a = s["at"] - early * s["pace"][0]; b = a + long * mean; begin[name] = t + early
            text.append(f"change {t:.4f} cut 0 " + (f"look={'original' if s['old'] else 'modern2 quality=best'} {s['mood']}" + ("" if "weather" in s["mood"] else " weather=dry") if first is None else s["mood"]))
            text.append(f"shot from={a:.4f} to={b:.4f} speed={','.join(map(str, s['pace']))} cam={s['cam']} take={s['take']}"); text += [f"key {a + (b - a) * i / (len(s['keys']) - 1):.4f} {k}" for i, k in enumerate(s["keys"])]
            line += [f"{t + early + b_ * BEAT if b_ else t:.4f}:{part_}:{tilt}" for b_, part_, tilt in LINES.get(name, [])]; t += long
            if name in LINES: line.append(f"{t - .001:.4f}:{LINES[name][-1][1]}:{LINES[name][-1][2]}")  # it waits there: the next shot has its own
        head = [f"size {SIZE}", f"fps {FPS}", f"take {shots[0][1]['take']}", "style look=modern2 quality=best", f"labels {int(film.startswith('lines'))}", "sound 1", "hud 0"]
        if first is not None: head += ["against look=original", "split " + " ".join(line)]
        out[f"{NAME}-{film}"] = ("\n".join(head + [l for l in text if l.startswith("change")] + [l for l in text if not l.startswith("change")]) + "\n", begin)
    return out


def engine(*a): r = subprocess.run([str(EXE), *map(str, a)], capture_output=True, text=True); return r.returncode, r.stdout + r.stderr


def written():
    """Writes the films that changed; checks that the program counts their length as we do"""
    for name, (text, begin) in films().items():
        f = FILMS / f"{name}.film"
        if not f.is_file() or f.read_text("utf-8") != text: f.write_text(text, "utf-8")
        bad, told = engine("--check", f); starts = [float(x) for x in re.findall(r"^shot \d+: ([\d.]+)-", told, re.M)]
        if bad or len(starts) != len(begin) or any(abs(a + (EARLY if SHOTS[n]["early"] is None else SHOTS[n]["early"]) - b) > .02 for a, (n, b) in zip(starts, begin.items())): raise SystemExit(f"{name}: {told[-600:]}")
        yield f, begin


def scenes():
    """The scripts of PLAYS as files, those that changed written anew"""
    for name, (text, _) in PLAYS.items():
        f = FILMS / f"{NAME}-{name}.play"
        if not f.is_file() or f.read_text("utf-8") != text: f.write_text(text, "utf-8")
        yield f


def stills(only=None):
    from PIL import Image, ImageDraw
    out = FILMS / "look"; out.mkdir(exist_ok=True); made = []
    for f, begin in written():
        names = [n for n in begin if not only or n in only]
        if not names: continue
        fast = out / "fast.film"; fast.write_text(f.read_text("utf-8").replace(SIZE, "1280x540").replace("quality=best", "quality=high"), "utf-8"); at = [begin[n] + SHOTS[n]["beats"] * BEAT * k for n in names for k in (.02, .95)]
        bad, told = engine("--film", fast, "--still", ",".join(f"{t:.3f}" for t in at), "--out", out / f.stem); found = re.findall(r"^picture (.+)$", told, re.M)
        if bad or len(found) != len(at): raise SystemExit(f"{f.stem}: {told[-600:]}")
        for p, n in zip(found, [n for n in names for _ in (0, 1)]): im = Image.open(p).convert("RGB").resize((640, 270), Image.LANCZOS); ImageDraw.Draw(im).text((8, 4), n, (255, 255, 0), stroke_width=2, stroke_fill=(0, 0, 0), font_size=20); made.append(im); Path(p).unlink()
        fast.unlink()
    crashes = {}
    for n, s in SHOTS.items():  # a car that runs into a wall and stands there looks like one that drives in it
        if only and n not in only: continue
        if s["take"] not in crashes: crashes[s["take"]] = [(float(a), float(k)) for a, k in re.findall(r"^([\d.]+)-[\d.]+ s\s+crash ([\d.]+)", engine("--takes", s["take"])[1], re.M)]
        end = s["at"] + s["beats"] * BEAT * 64 / sum(1 / max(curve(s["pace"], (i + .5) / 64), .05) for i in range(64)); hit = [f"{a} s ({k})" for a, k in crashes[s["take"]] if s["at"] - .1 < a < end]
        if hit: print(f"  {n}: hits something at {', '.join(hit)} of {s['take']}, used {s['at']}-{end:.1f} s: look at it")
    sheet = Image.new("RGB", (640 * 4, 270 * -(-len(made) // 4))); [sheet.paste(im, (i % 4 * 640, i // 4 * 270)) for i, im in enumerate(made)]; to = out / f"{NAME}.jpg"; sheet.save(to, quality=86); print(f"{len(made)} pictures, {to}")


def record(only=None):
    for f in scenes():  # first: a scene may keep the drive that a film shows again
        to = f.with_suffix(".mp4")
        if only and only not in f.stem or to.exists() and to.stat().st_mtime > f.stat().st_mtime: continue
        t = time.time(); bad, told = engine("--play", f, "--out", to); print(f"{f.stem}: {f'FAILED {bad} ' + told[-400:] if bad else told.strip().splitlines()[-1]} ({time.time() - t:.0f} s)", flush=True); time.sleep(4)
    for f, _ in written():
        to = f.with_suffix(".mp4")
        if only and only not in f.stem or to.exists() and to.stat().st_mtime > f.stat().st_mtime: continue
        t = time.time(); bad, told = engine("--film", f, "--out", to); print(f"{f.stem}: {'FAILED ' + told[-400:] if bad else told.strip().splitlines()[-1]} ({time.time() - t:.0f} s)", flush=True); time.sleep(8)  # a rest for the graphics card


def fine(): return f"-fine-{zlib.crc32(FINISH.encode()) & 0xffff:04x}.mp4"  # another look, another name: Resolve remembers what a file held


def finish(only=None):
    """What the plan asks for with FPS and FINISH, on every recording and on the end card: frames blended (recorded at 120 a second, each of the 60 made of three with weights 1 2 1, never over a cut of the edit), then the look: a filter of ffmpeg, the same for Original and Modern, so a comparison stays fair. Two at a time, on the processor"""
    from concurrent.futures import ThreadPoolExecutor
    def one(job):
        a, b, blend = job
        if only and only not in b.stem or b.exists() and a.exists() and b.stat().st_mtime > a.stat().st_mtime: return
        t = time.time(); r = subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(a), "-filter_complex", "[0:v]" + ("tmix=frames=3:weights='1 2 1',framestep=2," if blend else "") + FINISH, "-r", "60", "-c:v", "libx264", "-preset", "fast", "-crf", "13", "-pix_fmt", "yuv420p", "-color_range", "tv", "-colorspace", "bt709", "-c:a", "copy", str(b)], capture_output=True, text=True); print(f"{b.name}: {'FAILED ' + r.stderr[-300:] if r.returncode else 'ready'} ({time.time() - t:.0f} s)", flush=True)
    jobs = [(FILMS / f"{n}.mp4", FILMS / f"{n}{fine()}", FPS > 60) for n in films()] + [(FILMS / END[0], FILMS / f"{NAME}-end{fine()}", False)]
    with ThreadPoolExecutor(2) as pool: list(pool.map(one, jobs))


def music_file():
    """Another edit, another name: Resolve remembers what a file held"""
    return f"{NAME}-music-{zlib.crc32(repr((SONG, START, BEATS, BEAT, LOUD, [(b, m.get('flash', 0)) for _, b, _, m in CUTS])).encode()):08x}.wav"


def music():
    """The song from START, with a thud where a part begins and a whoosh before it: ours, made of noise and a falling tone"""
    import numpy as np, song
    x, rate = song.read(SONG); long = when(sum(c[1] for c in CUTS)); first = round(START * rate); x = x[first:first + round(long * rate)].copy(); n = len(x); r = np.random.default_rng(5); t = np.arange(rate * 2) / rate; own = np.zeros((n + rate * 4, 2), np.float32)
    x[:200] *= np.linspace(0, 1, 200)[:, None]; tail = round(1.2 * rate); x[-tail:] *= np.linspace(1, 0, tail)[:, None] ** 2
    thud = np.sin(2 * np.pi * (38 * t + 9 * (1 - np.exp(-t * 14)))) * np.exp(-t * 3.2) * (1 - np.exp(-t * 900)); w = np.arange(round(.75 * rate)) / rate / .75; noise = r.standard_normal((len(w), 2)); low = np.zeros(2); rush = np.empty_like(noise)
    for i, k in enumerate(w): low += (noise[i] - low) * (.02 + .3 * k ** 3); rush[i] = low * k ** 2.5  # higher and louder towards its end
    at = 0
    for name, beats, _, more in CUTS:
        p = round(when(at) * rate)
        if more.get("flash", 0) >= .6 and at: own[p:p + len(thud)] += (thud * .5 * more["flash"])[:, None]; own[p - len(rush):p] += rush * .5 * more["flash"]
        at += beats
    song.save(FILMS / music_file(), np.tanh((x * LOUD + own[:n]) * .95) / .98, rate); print(f"{n / rate:.2f} s, {FILMS / music_file()}")


def clips():
    where = {n: (f"{film}{fine() if FINISH else '.mp4'}", b) for film, (_, begin) in films().items() for n, b in begin.items()}; where.update({n: (f"{NAME}-{n}.mp4", b) for n, (_, b) in PLAYS.items()}); where["end"] = (f"{NAME}-end{fine()}" if FINISH else END[0], END[1]); out, at = [], 0; was = after = None; frame = lambda b: round(when(b) * 60)  # a shot that goes on over a cut goes on with its next frame
    for name, beats, skip, more in CUTS:
        file, begin = where[name]; more = dict(more); picture = more.pop("caption", None); back = more.pop("back", False); look = SHOTS[name]["look"] if name in SHOTS else END[2]; a = round((begin + skip * BEAT) * 60); long = frame(at + beats) - frame(at); a = after if name == was and abs(after - a) < 5 else a; was, after = name, a + long; c = {"file": file, "from": a / 60, "to": (a + long) / 60, "volume": CLIPS_AT, **look, **{k: v for k, v in more.items() if v}}
        if "pump" in c: c["pump"] = [when(at + b) - when(at) for b in c["pump"]]
        if back: c["file"], c["from"], c["to"] = f"{file[:-4]}-back-{a}-{long}.mp4", 0, long / 60
        if picture: c["picture"], c["picture_for"], c["slam"] = f"{NAME}-cap-{picture[0]}-{frame(at + picture[1]) - frame(at)}.mov", (frame(at + picture[1]) - frame(at)) / 60, picture[0] not in ("logo", "end", "engine")
        out.append(c); at += beats
    return out


def captions():
    """The captions come closer together than the 5 s that Resolve gives a picture, so they are films"""
    from concurrent.futures import ThreadPoolExecutor
    from captions import film
    want = {re.fullmatch(rf"{NAME}-cap-(.+)-(\d+)\.mov", c["picture"]).groups() for c in clips() if "picture" in c}
    with ThreadPoolExecutor(3) as pool: made = list(pool.map(lambda q: film(q[0], int(q[1]), of=f"{NAME}-"), sorted(want)))
    for c in {c["file"] for c in clips() if "-back-" in c["file"]}:  # what is played backwards, cut out of the recorded film
        source, a, long = re.fullmatch(r"(.+)-back-(\d+)-(\d+)\.mp4", c).groups(); a, long, to, source = int(a), int(long), FILMS / c, FILMS / f"{source}.mp4"
        if not source.is_file(): raise SystemExit(f"{source.name} is not recorded yet: --record first, then --captions")
        if not to.is_file() or to.stat().st_mtime < source.stat().st_mtime: subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", f"{max(a / 60 - 1, 0):.5f}", "-i", source, "-filter_complex", f"[0:v]trim=start_frame={min(a, 60)}:end_frame={min(a, 60) + long},setpts=PTS-STARTPTS,reverse[v];[0:a]atrim=start={min(a, 60) / 60}:duration={long / 60},asetpts=PTS-STARTPTS,areverse[a]", "-map", "[v]", "-map", "[a]", "-c:v", "libx264", "-preset", "fast", "-crf", "12", "-pix_fmt", "yuv420p", "-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709", "-c:a", "aac", "-b:a", "256k", to], check=True)
        made.append(to)
    print(f"{len(made)} captions, {sum(f.stat().st_size for f in made) / 1e6:.0f} MB")


def proof(name):
    """Looks through the finished film: is every cut where the plan has it, is a place black, frozen or silent"""
    import tempfile
    from PIL import Image, ImageDraw
    f = FILMS / name; told = lambda *a: subprocess.run(["ffmpeg", "-hide_banner", "-nostats", *map(str, a)], capture_output=True, text=True, encoding="utf-8", errors="replace").stderr
    all_ = int(subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v", "-show_entries", "stream=nb_frames", "-of", "csv=p=0", str(f)], capture_output=True, text=True).stdout.strip().strip(",") or 0); at, marks = 0, []
    if not all_: raise SystemExit(f"{f} cannot be read: not finished?")
    for (shot_, *_), c in zip(CUTS, clips()): n = round(c["to"] * 60) - round(c["from"] * 60); end = min(at + n, all_); marks.append((shot_, at, end)); at = end
    early = lambda a, b: min(a + 10, (a + b) // 2); want = sorted({k for _, a, b in marks for k in (early(a, b), b - 1)})  # by then a caption stands in its place
    with tempfile.TemporaryDirectory(prefix="dsf-proof-") as d:
        log = told("-i", f, "-filter_complex", "[0:v]split[a][b];[a]scale=640:-2,select='" + "+".join("(" + "+".join(f"eq(n,{k})" for k in want[i:i + 30]) + ")" for i in range(0, len(want), 30)) + "'[p];[b]scale=320:-2,blackdetect=d=0.05:pix_th=0.06,freezedetect=n=0.0005:d=0.25,signalstats[q];[0:a]ebur128=peak=true,silencedetect=n=-50dB:d=0.3[s]", "-map", "[p]", "-fps_mode", "passthrough", "-q:v", "3", Path(d) / "%04d.jpg", "-map", "[q]", "-map", "[s]", "-f", "null", "-")
        got = {k: Image.open(p).convert("RGB") for k, p in zip(want, sorted(Path(d).glob("*.jpg")))}
        if len(got) != len(want): raise SystemExit(f"{len(got)} of {len(want)} pictures\n{log[-600:]}")
        for part in range(0, len(marks), 18):
            some = marks[part:part + 18]; w, h = got[want[0]].size; sheet = Image.new("RGB", (w * 4, h * -(-len(some) // 2)))
            for i, (n, a, b) in enumerate(some):
                for j, k in enumerate((early(a, b), b - 1)): im = got[k]; ImageDraw.Draw(im).text((8, 4), f"{part + i + 1} {n} {k / 60:.2f}", (255, 255, 0), stroke_width=2, stroke_fill=(0, 0, 0), font_size=20); sheet.paste(im, ((i % 2 * 2 + j) * w, i // 2 * h))
            to = FILMS / "look" / f"{NAME}-proof-{part // 18 + 1}.jpg"; to.parent.mkdir(exist_ok=True); sheet.save(to, quality=86); print(to)
    print(f"{len(marks)} cuts, {all_} pictures, {all_ / 60:.2f} s, the plan has {sum(round(c['to'] * 60) - round(c['from'] * 60) for c in clips()) / 60:.2f} s"); [print(" ", x) for x in re.findall(r"(black_start.+|freeze_start.+|freeze_end.+|silence_start.+|silence_end.+)", log)]; print("  loudness:", ", ".join(re.sub(r"\s+", " ", x) for x in re.findall(r"(I:\s+\S+ LUFS|Peak:\s+\S+ dBFS)", log)[-2:]))


def cut_in_resolve(timeline, paste=False):
    """The edit, made by Resolve itself through its Console (resolve_server.py); paste: only on the clipboard, when that way does not work one day"""
    import resolve_server as r
    if not paste: return r.cut(PROJECT, timeline, clips(), music_file(), LEVEL)
    whole = [{**c, **{k: r.media(c[k]) for k in ("file", "picture") if k in c}} for c in clips()]; subprocess.run(["clip.exe"], input=f"assert(loadstring({r.word(r.piece(whole, r.media(music_file()), LEVEL, PROJECT, timeline))}))()".encode("utf-16-le"), check=True); return "On the clipboard: Workspace > Console, Ctrl+V, Enter"


if __name__ == "__main__":
    plan, *a = sys.argv[1:] or [""]; last = a[-1] if a and not a[-1].startswith("--") else None
    if not (HERE / f"plans/{plan}.py").is_file(): raise SystemExit(__doc__ + "Plans: " + ", ".join(f.stem for f in sorted((HERE / "plans").glob("*.py"))))
    load(plan)
    if "--stills" in a: stills(last and last.split(","))
    elif "--record" in a: record(last)
    elif "--finish" in a: finish(last)
    elif "--proof" in a: proof(last)
    elif "--music" in a: music()
    elif "--captions" in a: captions()
    elif last and ("--cut" in a or "--paste" in a): print(cut_in_resolve(last, "--paste" in a))
    print(f"{plan}: {len(SHOTS)} shots, {len(CUTS)} cuts, {when(sum(c[1] for c in CUTS)):.1f} s")
