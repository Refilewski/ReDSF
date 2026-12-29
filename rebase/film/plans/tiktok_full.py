"""Portrait engine showcase. Prepare, preview, capture, review, then pack for Resolve."""

import ast
from dataclasses import dataclass
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import time
import wave

from PIL import Image, ImageDraw, ImageFont

import redsf013 as previous

FILMS = previous.FILMS
TMP = FILMS / "tmp-013b"
FPS = 120
SIZE = (1080, 1920)
STYLE = "look=modern2 quality=high dlss5=0"
FINISH = "tmix=frames=3:weights='1 2 1',framestep=2"
LEAD = 16
PAD = 8  # Frames at 120 fps, on each side of an engine replay cut.


@dataclass(frozen=True)
class Shot:
    name: str
    group: str
    beats: int
    caption: str = ""
    start: float = 0.
    take: str = ""
    camera: str = ""
    style: str = "hour=golden"
    speed: float = 1.


SHOTS = [
    Shot("bridge", "bridge", 3, "hook", start=2.),
    Shot("downtown", "city-b", 3, "city", 18.1, "sf-downtown", "crane", "hour=day"),
    Shot("hills", "city-b", 3, "", 18.4, "sf-hills", "quarter", "hour=golden"),
    Shot("sea", "city-b", 3, "", 11.0, "sf-bridge", "free", "hour=afternoon"),
    Shot("console", "city-b", 3, "console", 7.0, "p-05", "side", "look=console hour=day"),
    Shot("night", "weather", 3, "weather", 10.1, "q-09", "quarter", "hour=night"),
    Shot("rain", "weather", 3, "", 8.5, "r-08", "front", "hour=day weather=rain"),
    Shot("storm", "weather", 3, "", 5.3, "q-14", "quarter", "hour=day weather=storm"),
    Shot("snow", "weather", 3, "", 5.8, "p-08", "side", "hour=day weather=snow"),
    Shot("ford-gt", "cars-b", 3, "cars", 5.7, "p-14", "quarter", "hour=golden"),
    Shot("ruf", "cars-b", 2, "", 5.25, "p-19", "quarter high=2.2,2.4 far=6.9,6.1", "hour=day"),
    Shot("countach", "cars-b", 2, "", 8.0, "p-05", "nose angle=62,48 far=5.6,4.6 high=1.1,1.3", "hour=day"),
    Shot("zonda", "cars-b", 2, "", 5.0, "q-10", "front", "hour=golden"),
    Shot("cobra", "cars-b", 2, "", 4.7, "r-08", "nose", "hour=day"),
    Shot("drift", "driving", 4, "driving", 13.45, "p-15", "quarter", "hour=afternoon", .83),
    Shot("ramp", "driving", 4, "", 1.48, "n-jump", "side", "hour=golden", .74),
    Shot("boost", "boost-b", 4, "boost", .55),
    Shot("bonnet", "controls", 2, "cameras", .30),
    Shot("eyes", "controls", 2, "", 1.80),
    Shot("bumper", "controls", 2, "", 3.25),
    Shot("ram", "impacts-b", 3, "ram", 1.76, "n-ram", "drone", "hour=day", .65),
    Shot("damage", "impacts-b", 3, "damage", 3.60, "n-ram", "nose", "hour=day", .57),
    Shot("props", "props", 3, "", .48),
    Shot("hydrant", "hydrant", 3, "", .65),
    Shot("shift-car", "shift", 4, "shift", 3.86),
    Shot("shift-city", "shift-high", 4, "", 3.88),
    Shot("traffic", "street-b", 3, "traffic", 34.0, "sf-bridge", "drone", "hour=golden"),
    Shot("people", "people", 3, "", .35),
    Shot("police", "street-b", 3, "police", 3.68, "n-police", "front angle=15,18 far=7,6.6 aim=.3,.2", "hour=afternoon"),
    Shot("map", "controls", 3, "interface", 7.50),
    Shot("graphics", "controls", 3, "graphics", 9.75),
    Shot("city-no-missions", "street-b", 3, "missions", 9.0, "r-06", "crane", "hour=golden"),
    Shot("logo-loop", "bridge", 3, "end", start=0.),
]

WORDS = {
    "hook": ("2011 GAME", "NEW FAN ENGINE"),
    "city": ("WHOLE CITY", ""),
    "console": ("CONSOLE LOOK", ""),
    "weather": ("WEATHER", "AND TIME OF DAY"),
    "cars": ("150 CARS", ""),
    "driving": ("DRIVING", "DRIFTS AND RAMPS"),
    "boost": ("BOOST", ""),
    "cameras": ("DRIVING CAMERAS", ""),
    "ram": ("RAM", ""),
    "damage": ("DAMAGE", "AND BREAKABLE PROPS"),
    "shift": ("SHIFT", ""),
    "traffic": ("TRAFFIC", "AND PEOPLE"),
    "police": ("POLICE", "CHASES"),
    "interface": ("HUD AND MAP", ""),
    "graphics": ("GRAPHICS", "OPTIONS"),
    "missions": ("NO MISSIONS YET", ""),
}

CONTROL = """at -3011,-1122,170
traffic 12
people 0
0 speed 26
0 gas 0.18
0 camera 1
0 hud 0
1.65 camera 3
3.09 camera 2
4.62 camera 0
4.62 hud 1
4.62 fuel 100
5.10 boost 1
6.65 boost 0
7.13 map 1
9.50 map 0
9.50 menu graphics
10.20 key 150
10.72 key 150
"""

SCENES = {"controls": (None, "golden"), "shift": ("n-shift", "golden"),
          "shift-high": ("n-heights", "night"), "hydrant": ("n-hydrant", "day"),
          "props": (None, "day"), "people": (None, "day"), "boost-b": ("n-boost", "golden")}
SCENE_TEXT = {
    "controls": CONTROL,
    "props": "traffic 0\npeople 14\n0 prop 18 14 2.8 1\n0 gas .15\n1.55 gas 0\n1.55 brake 1",
    "people": "traffic 18\npeople 60\n0 speed 9\n0 gas .13\n0 camera 2\n0 look -.75\n0 hud 0",
}


def safe_new(path, text):
    previous.new_text(path, text)


def ffmpeg(*args):
    previous.run_ffmpeg(*args)


def timeline():
    beats_path = FILMS / "tmp-013/beats-quarter.txt"
    beats = ast.literal_eval(beats_path.read_text().split("=", 1)[1])
    cursor = LEAD
    rows = []
    for shot in SHOTS:
        start = round((beats[cursor] - beats[LEAD]) * 60)
        cursor += shot.beats
        end = round((beats[cursor] - beats[LEAD]) * 60)
        rows.append((shot, start, end - start))
    return rows, beats[LEAD]


def recipes():
    rows, _ = timeline()
    recipes_ = {}
    for shot, _, frames in rows:
        recipes_.setdefault(shot.group, []).append((shot, frames))
    output = {}
    for group, shots in recipes_.items():
        head = f"size {SIZE[0]}x{SIZE[1]}\nfps {FPS}\n"
        spans = {}
        if group in SCENES:
            old, hour = SCENES[group]
            body = SCENE_TEXT[group] if not old else "\n".join(
                line for line in (FILMS / f"{old}.play").read_text().splitlines()
                if not line.startswith(("size ", "fps ", "long ", "keep ", "style ")))
            for shot, frames in shots:
                spans[shot.name] = (round(shot.start * FPS), frames)
            longest = max(at + frames * 2 for at, frames in spans.values())
            config = head + f"style {STYLE} hour={hour} weather=dry\nlong {(longest + 4) / FPS:.6f}\n{body}\n"
            output[group] = ("play", config, spans)
            continue
        if group == "bridge":
            last, first = (next((s, f) for s, f in shots if s.name == name) for name in ("logo-loop", "bridge"))
            before, after = last[1], first[1]
            # The opening immediately follows the last frame of the outro in the raw take.
            spans = {"logo-loop": (0, before), "bridge": (before * 2, after)}
            end = 3.62 + (before + after + 2) / 60
            config = head + f"take sf-bridge\nstyle {STYLE} hour=golden\nlabels 0\nsound 1\nhud 0\n"
            config += f"against look=original\nsplit 0:0.49:17\nshot from=3.62 to={end:.8f} cam=crane\n"
            output[group] = ("film", config, spans)
            continue
        starts = []
        cameras = []
        cursor = 0
        for shot, frames in shots:
            source = shot.start - PAD / FPS * shot.speed
            length = frames * 2 + PAD * 2
            end = source + length / FPS * shot.speed
            starts.append(f"change {cursor / FPS:.8f} cut 0 {STYLE} weather=dry {shot.style}")
            cameras.append(f"shot from={source:.8f} to={end:.8f} speed={shot.speed} cam={shot.camera} take={shot.take}")
            if shot.name == "sea":
                cameras += ["key 10 -2700 2.2 -1190 0.02 -0.06 44", "key 16 -2712 7 -1120 -0.12 -0.03 40"]
            spans[shot.name] = (cursor + PAD, frames)
            cursor += length
        config = head + f"take {shots[0][0].take}\nstyle {STYLE}\nlabels 0\nsound 1\nhud 0\n"
        output[group] = ("film", config + "\n".join(starts + cameras) + "\n", spans)
    return output


def bootstrap():
    TMP.mkdir(exist_ok=True)
    for group, (ext, config, _) in recipes().items():
        safe_new(TMP / f"{group}.{ext}", config)


def probe(path):
    return json.loads(subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_entries",
         "stream=codec_type,width,height,avg_frame_rate,nb_frames,duration", "-of", "json", str(path)],
        text=True,
    ))["streams"]


def engine(group, draft):
    ext, _, spans = recipes()[group]
    source = TMP / f"{group}.{ext}"
    target = TMP / (f"{group}-draft" if draft else f"{group}-120.mp4")
    args = [str(previous.EXE), f"--{ext}", str(source), "--out", str(target)]
    if draft:
        if (TMP / f"{group}-draft-1.png").exists():
            return
        marks = [(at + step) / FPS for at, frames in spans.values() for step in (0, frames, 2 * frames - 2)]
        args += ["--draft", "--still", ",".join(f"{t:.7f}" for t in marks)]
    elif target.exists():
        return
    cache = TMP / "shader-cache"
    cache.mkdir(exist_ok=True)
    env = dict(os.environ, DSF_LOGS="0", DSF_CACHE=str(cache))
    process = subprocess.run(args, cwd=previous.ENGINE, env=env, capture_output=True,
                             encoding="utf-8", errors="replace", timeout=420)
    report = process.stdout + process.stderr
    safe_new(TMP / f"{group}-{'draft' if draft else 'raw'}.log", report)
    if process.returncode:
        raise RuntimeError("\n".join(report.splitlines()[-8:]))
    print(f"{group}: {'draft' if draft else 'recorded'}", flush=True)


def batch(mode, groups):
    for index, group in enumerate(groups or recipes()):
        if index and mode == "record":
            time.sleep(20)
        engine(group, mode == "draft")


def mix():
    layout = recipes()
    missing = [group for group in layout if not (TMP / f"{group}-120.mp4").is_file()]
    if missing:
        raise SystemExit("Waiting for verified recordings: " + ", ".join(missing))
    sources = {}
    for group in layout:
        source = TMP / f"{group}-120.mp4"
        stream = next(item for item in probe(source) if item["codec_type"] == "video")
        rate = 120 if stream["avg_frame_rate"] == "120/1" else 60
        assert stream["avg_frame_rate"] == f"{rate}/1" and (stream["width"], stream["height"]) == SIZE
        assert rate == 120 or group in SCENES
        sources[group] = (source, rate, int(stream["nb_frames"]))
    rows, _ = timeline()
    for shot, _, frames in rows:
        dest = TMP / f"{shot.name}-60.mp4"
        if dest.exists():
            continue
        raw, rate, count = sources[shot.group]
        at, _ = layout[shot.group][2][shot.name]
        first = round(at * rate / 120)
        assert first + frames * rate // 60 <= count, shot.name
        filters = f"trim=end_frame={frames * rate // 60},setpts=PTS-STARTPTS"
        if rate == 120:
            filters += "," + FINISH
        ffmpeg("-ss", f"{first / rate:.9f}", "-i", raw,
               "-map", "0:v:0", "-map", "0:a:0?", "-vf", filters,
               "-t", f"{frames / 60:.9f}", "-r", 60, "-c:v", "libx264", "-preset", "fast",
               "-crf", 15, "-pix_fmt", "yuv420p", "-color_range", "tv", "-colorspace", "bt709",
               "-threads", 6, "-c:a", "aac", "-b:a", "192k", dest)
        print(f"{shot.name}: {rate} → 60", flush=True)


def sheet(mode, *groups):
    rows, _ = timeline()
    if groups:
        rows = [row for row in rows if row[0].group in groups]
    lookup = recipes()
    w, h, across = 99, 176, 4
    result = Image.new("RGB", (w * 3 * across, math.ceil(len(rows) / across) * (h + 19)), "#18191b")
    draw = ImageDraw.Draw(result)
    font = ImageFont.truetype("bahnschrift.ttf", 14)
    for i, (shot, moment, frames) in enumerate(rows):
        x = i % across * 3 * w
        y = i // across * (h + 19)
        draw.text((x + 3, y + 1), f"{i + 1:02}  {moment / 60:05.2f}s  {shot.name}", "white", font)
        if mode == "draft":
            keys = list(lookup[shot.group][2])
            index = keys.index(shot.name) * 3 + 1
            for j in range(3):
                with Image.open(TMP / f"{shot.group}-draft-{index + j}.png") as im:
                    result.paste(im.convert("RGB").resize((w, h), Image.Resampling.LANCZOS), (x + j * w, y + 19))
        else:
            indices = [0, frames // 2, frames - 1]
            expr = "+".join(f"eq(n\\,{n})" for n in indices)
            raw = subprocess.check_output([
                "ffmpeg", "-nostdin", "-v", "error", "-i", str(TMP / f"{shot.name}-60.mp4"),
                "-vf", f"select={expr},scale={w}:{h}", "-fps_mode", "passthrough",
                "-pix_fmt", "rgb24", "-threads", "1", "-f", "rawvideo", "-",
            ])
            stride = w * h * 3
            assert len(raw) == stride * 3, (shot.name, len(raw))
            for j in range(3):
                im = Image.frombytes("RGB", (w, h), raw[j * stride:(j + 1) * stride])
                result.paste(im, (x + j * w, y + 19))
    suffix = "-" + "-".join(groups) if groups else ""
    with (TMP / f"{mode}-contact{suffix}.jpg").open("xb") as file:
        result.save(file, format="JPEG", quality=89)


def caption(shot, frames):
    sys.path.insert(0, str(previous.ROOT / "rebase/film"))
    import captions
    captions.SIZE = SIZE
    captions.logo.LETTERS["2"] = (108, [[(0, 0), (89, 0), (108, 18), (108, 44),
                                       (31, 78), (108, 78), (108, 100), (0, 100),
                                       (0, 65), (78, 32), (78, 22), (0, 22)]], [])
    if shot.caption == "end":
        long = Image.open(captions.DOCS / "logo-long.png").convert("RGBA")
        long = captions.scaled(long, 790 / long.width)
        f = ImageFont.truetype("bahnschrift.ttf", 48)
        address = Image.new("RGBA", (780, 220))
        ink = ImageDraw.Draw(address)
        ink.text((390, 14), "FREE FOR PERSONAL USE", "#ffe4a0", f, anchor="mt")
        ink.text((390, 80), "YOU NEED YOUR OWN COPY", "white", f, anchor="mt")
        ink.text((390, 146), captions.ADDRESS, "white", f, anchor="mt")
        icon = Image.open(captions.DOCS / "icon.png").convert("RGBA").resize((48, 48))
        overlay = captions.lay((long, 79, 388), (address, 84, 1050), (icon, 87, 1186))
    elif shot.caption == "hook":
        first = captions.logo.logo("2011 GAME", "")
        second = captions.logo.logo("NEW FAN ENGINE", "")
        second = captions.scaled(second, 780 / second.width)
        first = captions.scaled(first, 1.08 * second.height / first.height)
        tags = Image.new("RGBA", (780, 70))
        face = ImageFont.truetype("bahnschrift.ttf", 50)
        ink = ImageDraw.Draw(tags)
        ink.text((7, 37), "ORIGINAL", "white", face, anchor="lm", stroke_width=2, stroke_fill="#18191b")
        ink.text((766, 37), "MODERN", "white", face, anchor="rm", stroke_width=2, stroke_fill="#18191b")
        overlay = captions.lay((first, 64, 295), (second, 64, 303 + first.height), (tags, 64, 1395))
    else:
        art = captions.logo.logo(*WORDS[shot.caption])
        art = captions.scaled(art, min(.68, 792 / art.width))
        top = 1280 if shot.group in ("city-b", "weather", "cars-b", "street-b") else 1130
        if shot.name in ("graphics", "map"):
            top = 1354
        overlay = captions.lay((art, 64, min(top, 1495 - art.height)))
    x0, y0, x1, y1 = overlay.getchannel("A").point(lambda x: 255 if x >= 60 else 0).getbbox()
    assert 20 <= x0 < x1 <= 903 and 253 <= y0 < y1 <= 1510, shot.name
    png = TMP / f"cap-{shot.caption}.png"
    mov = png.with_suffix(".mov")
    if not mov.exists():
        with png.open("xb") as file:
            overlay.save(file, format="PNG")
        seed = TMP / f"cap-{shot.caption}-seed.mov"
        ffmpeg("-loop", 1, "-framerate", 60, "-i", png, "-frames:v", 6, "-an",
               "-c:v", "prores_ks", "-profile:v", 4, "-pix_fmt", "yuva444p10le",
               "-vf", "scale=in_range=full:out_range=tv", "-threads", 3, seed)
        ffmpeg("-stream_loop", -1, "-i", seed, "-map", "0:v:0", "-c", "copy", "-frames:v", frames, mov)
    stream = probe(mov)[0]
    assert stream["avg_frame_rate"] == "60/1" and int(stream["nb_frames"]) == frames, mov.name
    return mov.as_posix()


def pack():
    import numpy as np

    rows, start = timeline()
    clips = []
    for shot, at, frames in rows:
        source = TMP / f"{shot.name}-60.mp4"
        streams = probe(source)
        video = next(item for item in streams if item["codec_type"] == "video")
        assert video["avg_frame_rate"] == "60/1"
        assert (video["width"], video["height"]) == SIZE and int(video["nb_frames"]) == frames, shot.name
        entry = {"file": source.as_posix(), "from": 0, "to": frames / 60, "volume": -15}
        if shot.caption:
            entry["picture"] = caption(shot, frames)
            entry["picture_for"] = frames / 60
            assert Path(entry["picture"]).is_file()
        clips.append(entry)
        print(f"{at / 60:5.2f}–{(at + frames) / 60:5.2f} {shot.name}", flush=True)
    assert len(clips) <= 40
    end = rows[-1][1] + rows[-1][2]
    music = TMP / "tiktok-full-music.wav"
    with wave.open(str(FILMS / "tmp-013/rite-away.wav"), "rb") as wav:
        fmt = wav.getparams()
        wav.setpos(round(start * fmt.framerate))
        wanted = round(end * fmt.framerate / 60)
        samples = np.frombuffer(wav.readframes(wanted), "<i2").reshape(-1, 2).copy()
    assert len(samples) == wanted
    fade = round(.055 * fmt.framerate)
    samples[:fade] = np.rint(samples[:fade] * np.linspace(0, 1, fade)[:, None]).astype("<i2")
    samples[-fade:] = np.rint(samples[-fade:] * np.linspace(1, 0, fade)[:, None]).astype("<i2")
    with music.open("xb") as file, wave.open(file, "wb") as wav:
        wav.setparams(fmt)
        wav.writeframes(samples.tobytes())
    assert any(stream["codec_type"] == "audio" for stream in probe(music))
    output = {"project": "ReDSF 0.1.3 Portrait Showcase", "timeline": "ReDSF-013-tiktok-2",
              "width": SIZE[0], "height": SIZE[1], "fps": 60, "music": music.as_posix(),
              "level": 0, "clips": clips}
    safe_new(TMP / "tiktok-resolve.json", json.dumps(output, indent=2))


if __name__ == "__main__":
    action, *options = sys.argv[1:]
    if action == "prepare":
        if options:
            for group in options:
                ext, config, _ = recipes()[group]
                safe_new(TMP / f"{group}.{ext}", config)
        else:
            bootstrap()
    elif action in ("draft", "record"):
        batch(action, options)
    elif action == "mix":
        mix()
    elif action == "sheet":
        sheet(*options)
    elif action == "pack":
        pack()
