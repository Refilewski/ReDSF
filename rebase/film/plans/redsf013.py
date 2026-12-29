"""ReDSF 0.1.3 capture plan and Resolve cut lists for two native aspect ratios."""

import ast
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[3]
ENGINE = ROOT / "rebase/engine"
FILMS = ENGINE / "films"
TMP = FILMS / "tmp-013"
EXE = ENGINE / "target/release/ReDSF.exe"
STYLE = "look=modern2 quality=best dlss5=0 hour=golden weather=dry"
SIZES = {"youtube": (1920, 1080), "tiktok": (1080, 1920)}

# Replay name, start in the saved drive, camera, speed.
REPLAYS = {
    "compare": ("sf-bridge", 6.0, "crane", 1),
    "jump-hook": ("n-jump", 1.55, "side", .75),
    "drift": ("sf-calm1", 2.85, "quarter", 1),
    "drift-up": ("sf-calm1", 3.70, "side", 1),
    "side": ("n-boost", .15, "side", 1),
    "traffic": ("sf-calm1", 13.2, "drone", 1),
    "jump": ("n-jump", .65, "side", .70),
    "jump-up": ("n-jump", .90, "quarter", .90),
    "hills": ("sf-hills", 17.9, "quarter", 1),
    "bay": ("sf-calm1", 30.0, "crane", 1),
    "end": ("sf-bridge", 33.0, "drone", 1),
}

# Scripted cameras use the fast, straight segment already checked in n-boost.
CAMERAS = """at -3011,-1122,170
traffic 14
people 0
0 speed 27
0 gas 0.22
"""
SCENES = {
    "bonnet": (None, CAMERAS + "0 camera 1\n0 hud 0\n"),
    "cockpit": (None, CAMERAS + "0 camera 3\n0 hud 0\n"),
    "bumper": (None, CAMERAS + "0 camera 2\n0 hud 0\n"),
    "boost": ("n-boost", "0 fuel 100\n"),
    "ram": ("n-ram", ""),
    "props": ("n-hydrant", ""),
    "shift": ("n-shift", ""),
    "heights": ("n-heights", ""),
}

# Source, quarter notes, caption, source offset for scenes.
YOUTUBE = [
    ("compare", 4, "hook", 0), ("jump-hook", 4, "jump", 0),
    ("drift", 7, "drift", 0), ("bonnet", 7, "bonnet", .45),
    ("cockpit", 7, "cockpit", .45), ("traffic", 7, "traffic", 0),
    ("side", 7, "exhaust", 0), ("boost", 7, "boost", .4),
    ("ram", 7, "ram", .15), ("props", 7, "props", .3),
    ("shift", 7, "shift", 1.45), ("heights", 7, "heights", 2.05),
    ("jump", 7, "jump", 0), ("hills", 7, None, 0),
    ("bay", 7, None, 0), ("end", 7, "end", 0),
]
TIKTOK = [
    ("compare", 4, "hook", 0), ("drift-up", 4, "drift", 0),
    ("bonnet", 4, "bonnet", .45), ("bumper", 4, "bumper", .45),
    ("traffic", 4, "traffic", 0), ("boost", 4, "boost", 1.0),
    ("props", 4, "props", .65), ("shift", 4, "shift", 3.85),
    ("heights", 4, "heights", 2.9), ("jump-up", 4, "jump", 0),
    ("compare-return", 4, "end", 0),
]

WORDS = {
    "hook": ("DRIVER SF", "NEW FAN ENGINE"),
    "drift": ("STEERING", "KEYBOARD + PAD"),
    "bonnet": ("BONNET", "CAMERA"),
    "cockpit": ("DRIVER", "CAMERA"),
    "bumper": ("BUMPER", "CAMERA"),
    "traffic": ("TRAFFIC", "ROAD SPEEDS"),
    "exhaust": ("EXHAUST", ""),
    "props": ("BREAKABLE", "STREET PROPS"),
}


def new_text(path, value):
    if path.exists() and path.read_text(encoding="utf-8") == value:
        return
    with path.open("x", encoding="utf-8") as file:
        file.write(value)


def run_ffmpeg(*args):
    subprocess.run(["ffmpeg", "-nostdin", "-hide_banner", "-loglevel", "error", "-n", *map(str, args)], check=True)


def write_edit(kind, entries, beat_start, beats):
    width, height = SIZES[kind]
    head = f"size {width}x{height}\nfps 60\n"
    source = {}
    clips = []
    elapsed = 0
    replay_groups = {"compare": [], "driving": []}
    for name, count, caption, offset in entries:
        next_time = round((beats[beat_start + count] - beats[0]) * 60)
        frames = next_time - elapsed
        elapsed = next_time
        beat_start += count
        start = round(offset * 60)
        end = start + frames
        group = name
        if name in ("compare", "compare-return"):
            group = "compare"
            replay_groups[group].append((name, frames))
        elif name in REPLAYS:
            group = "driving"
            start = sum(length for _, length in replay_groups[group])
            end = start + frames
            replay_groups[group].append((name, frames))
        else:
            old, extra = SCENES[name]
            old_lines = (FILMS / f"{old}.play").read_text().splitlines() if old else []
            lines = [line for line in old_lines if not line.startswith(("size ", "fps ", "long ", "keep ", "style "))]
            style = STYLE if name != "heights" else STYLE.replace("golden", "night")
            text = head + f"style {style}\nlong {(end + 3) / 60:.6f}\n"
            source[name] = ("play", text + "\n".join(lines) + "\n" + extra)
        if name == "compare" and kind == "tiktok":
            # The outro uses the frames immediately preceding the opening frame.
            start = -1
        clips.append((name, group, start, end, frames, caption))

    for group, shots in replay_groups.items():
        name, _, _, _ = REPLAYS["compare" if group == "compare" else shots[0][0]]
        config = head + f"take {name}\nstyle {STYLE}\nlabels 0\nsound 1\nhud 0\n"
        if group == "compare":
            frames = sum(length for _, length in shots)
            before = next((length for key, length in shots if key == "compare-return"), 0)
            start = 6 - before / 60
            config += "against look=original\nsplit 0:0.49:17\n"
            config += f"shot from={start:.8f} to={start + (frames + 2) / 60:.8f} cam=crane\n"
            clips = [(n, g, before, before + f, f, c) if n == "compare" else (n, g, a, b, f, c)
                     for n, g, a, b, f, c in clips]
        else:
            for name, frames in shots:
                take, start, camera, speed = REPLAYS[name]
                config += f"shot from={start:.8f} to={start + frames * speed / 60:.8f} speed={speed} cam={camera} take={take}\n"
        source[group] = ("film", config)

    for name, (extension, config) in source.items():
        new_text(TMP / f"{kind}-{name}.{extension}", config)
    return clips, elapsed


def prepare():
    sys.path.insert(0, str(ROOT / "rebase/film"))
    import captions
    import song
    from PIL import Image, ImageDraw, ImageFont

    all_beats = ast.literal_eval((TMP / "beats-quarter.txt").read_text().split("=", 1)[1])
    for kind, entries, first in (("youtube", YOUTUBE, 0), ("tiktok", TIKTOK, 40)):
        beats = all_beats[first:]
        clips, total = write_edit(kind, entries, 0, beats)
        width, height = SIZES[kind]
        captions.SIZE = width, height
        cut_list = []
        cursor = 0
        for index, (name, group, start, end, frames, key) in enumerate(clips):
            entry = {
                "file": (TMP / f"{kind}-{group}.mp4").as_posix(), "from": start / 60, "to": end / 60,
                "slope": [1.035, 1.008, .975], "saturation": 1.025, "volume": -15,
            }
            if key:
                png = TMP / f"{kind}-caption-{index:02}.png"
                mov = png.with_suffix(".mov")
                if key == "end":
                    long = Image.open(captions.DOCS / "logo-long.png").convert("RGBA")
                    app = Image.open(captions.DOCS / "icon.png").convert("RGBA")
                    limit = 780 if kind == "tiktok" else 1050
                    long = captions.scaled(long, limit / long.width)
                    app = app.resize((66, 66), Image.Resampling.LANCZOS)
                    face = ImageFont.truetype("bahnschrift.ttf", 46 if kind == "tiktok" else 50)
                    address = Image.new("RGBA", (math.ceil(face.getlength(captions.ADDRESS)) + 12, 72))
                    ImageDraw.Draw(address).text((4, 36), captions.ADDRESS, "white", face, anchor="lm")
                    center = 474 if kind == "tiktok" else width / 2
                    x = center - (address.width + 84) / 2
                    y = 1160 if kind == "tiktok" else 780
                    overlay = captions.lay((long, center - long.width / 2, 420 if kind == "tiktok" else 122),
                                           (app, x, y + 3), (address, x + 84, y))
                else:
                    first_word, second_word = WORDS[key] if key in WORDS else captions.WORDS[key][:2]
                    art = captions.logo.logo(first_word, second_word)
                    limit = 805 if kind == "tiktok" else 820
                    scale = min((.72 if key == "hook" else .62) if kind == "tiktok" else .73, limit / art.width)
                    art = captions.scaled(art, scale)
                    floor = (560 if key == "hook" else 1435) if kind == "tiktok" else (350 if key == "hook" else 913)
                    overlay = captions.lay((art, 64 if kind == "tiktok" else 95, floor - art.height))
                with png.open("xb") as file:
                    overlay.save(file, format="PNG")
                run_ffmpeg("-loop", 1, "-framerate", 60, "-i", png, "-frames:v", frames, "-an",
                           "-c:v", "prores_ks", "-profile:v", 4, "-pix_fmt", "yuva444p10le",
                           "-vf", "scale=in_range=full:out_range=tv", "-threads", 2, mov)
                entry.update(picture=mov.as_posix(), picture_for=frames / 60)
            cut_list.append(entry)
            cursor += frames

        assert cursor == total
        music = TMP / f"{kind}-music.wav"
        import wave
        import numpy as np
        with wave.open(str(TMP / "rite-away.wav"), "rb") as wav:
            rate = wav.getframerate()
            wav.setpos(round(beats[0] * rate))
            samples = np.frombuffer(wav.readframes(math.ceil(total * rate / 60)), "<i2").reshape(-1, 2).astype(np.float32) / 32768
        fade_in = round(.035 * rate)
        fade_out = round((.09 if kind == "tiktok" else 1.0) * rate)
        samples[:fade_in] *= np.linspace(0, 1, fade_in)[:, None]
        samples[-fade_out:] *= np.linspace(1, 0, fade_out)[:, None]
        if music.exists():
            raise FileExistsError(music)
        song.save(music, samples, rate)
        result = dict(project=f"ReDSF 013 {kind}", timeline=f"ReDSF-013-{kind}", clips=cut_list,
                      music=music.as_posix(), level=0, width=width, height=height, fps=60)
        new_text(TMP / f"{kind}-resolve.json", json.dumps(result, indent=2))
        print(f"{kind}: {total / 60:.3f}s, {len(clips)} cuts", flush=True)


def capture(kind, group, still=None):
    source = next(path for suffix in ("film", "play") if (path := TMP / f"{kind}-{group}.{suffix}").is_file())
    target = TMP / f"{kind}-{group}.mp4"
    cache = TMP / "shader-cache"
    cache.mkdir(exist_ok=True)
    env = dict(os.environ, DSF_LOGS="0", DSF_CACHE=str(cache))
    args = [str(EXE), f"--{source.suffix[1:]}", str(source), "--out", str(target)]
    if still:
        args[-1] = str(TMP / f"{kind}-{group}-preview")
        args += ["--still", still, "--draft"]
    else:
        if target.exists():
            return
        for path in TMP.glob(f"{target.stem}.*"):
            if ".part." in path.name:
                raise RuntimeError(f"Existing capture temporary file: {path.name}")
    stream = subprocess.run(args, cwd=ENGINE, env=env, capture_output=True, encoding="utf-8", errors="replace")
    reports = stream.stdout.splitlines() + stream.stderr.splitlines()
    if stream.returncode or (not still and not target.exists()):
        raise RuntimeError("\n".join(reports[-12:]))
    print(f"{kind} {group}: " + "\n".join(line for line in reports if re.match(r"^(film |picture )", line)), flush=True)


def verify(kind, suffix=""):
    from PIL import Image, ImageDraw, ImageFont

    video = FILMS / f"ReDSF-013-{kind}.mp4"
    info = subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_entries",
         "stream=codec_type,width,height,r_frame_rate,duration:format=duration",
         "-of", "json", str(video)], text=True,
    )
    print(info)
    probe = json.loads(info)
    streams = probe["streams"]
    picture = next(stream for stream in streams if stream["codec_type"] == "video")
    assert (picture["width"], picture["height"]) == SIZES[kind]
    assert picture["r_frame_rate"] == "60/1"
    assert any(stream["codec_type"] == "audio" for stream in streams)
    length = float(probe["format"]["duration"])
    assert (60 <= length <= 75) if kind == "youtube" else (20 <= length <= 30)

    report = subprocess.run(
        ["ffmpeg", "-nostdin", "-hide_banner", "-nostats", "-i", str(video),
         "-vf", "blackdetect=d=0.15:pix_th=0.1,freezedetect=n=-50dB:d=0.65",
         "-af", "silencedetect=n=-55dB:d=0.65", "-f", "null", "-"],
        text=True, capture_output=True, check=True,
    )
    marks = [line for line in report.stderr.splitlines() if re.search(r"black_start:|freeze_start:|freeze_duration:|silence_start:", line)]
    print("\n".join(marks) if marks else "No black, frozen or silent stretches above the detection thresholds.")

    plan = json.loads((TMP / f"{kind}-resolve{suffix}.json").read_text())
    frames = []
    start = 0
    for clip in plan["clips"]:
        duration = round((clip["to"] - clip["from"]) * 60)
        frames.append(start + duration // 2)
        start += duration
    frames[0] = 45
    frames[-1] = min(round(length * 60) - 25, start - 40)
    frame_width, frame_height, columns = (390, 219, 4) if kind == "youtube" else (207, 368, 6)
    tile = Image.new("RGB", (columns * frame_width, math.ceil(len(frames) / columns) * (frame_height + 24)), "#18191b")
    ink = ImageDraw.Draw(tile)
    font = ImageFont.truetype("bahnschrift.ttf", 17)
    wanted = "+".join(f"eq(n\\,{frame})" for frame in frames)
    raw = subprocess.check_output(
        ["ffmpeg", "-nostdin", "-hide_banner", "-loglevel", "error", "-i", str(video),
         "-vf", f"select={wanted},scale={frame_width}:{frame_height}", "-fps_mode", "passthrough",
         "-pix_fmt", "rgb24", "-threads", "1", "-f", "rawvideo", "-"],
    )
    frame_bytes = frame_width * frame_height * 3
    assert len(raw) == frame_bytes * len(frames)
    for index, frame in enumerate(frames):
        x = index % columns * frame_width
        y = index // columns * (frame_height + 24)
        pixels = raw[index * frame_bytes:(index + 1) * frame_bytes]
        tile.paste(Image.frombytes("RGB", (frame_width, frame_height), pixels), (x, y))
        ink.text((x + 8, y + frame_height + 2), f"{frame / 60:.2f} s", "#f0eee7", font)
    with (TMP / f"{kind}-final-contact.jpg").open("xb") as file:
        tile.save(file, format="JPEG", quality=89)


if __name__ == "__main__":
    action, *options = sys.argv[1:]
    if action == "prepare":
        prepare()
    elif action == "preview":
        capture(*options)
    elif action == "verify":
        verify(*options)
    elif action == "capture":
        for index, job in enumerate(options):
            if index:
                time.sleep(20)
            capture(*job.split("/"))
