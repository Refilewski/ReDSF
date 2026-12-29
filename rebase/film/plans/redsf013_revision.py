"""Review the captured source and revise the Resolve cuts without recapturing."""

import ast
import json
import math
from pathlib import Path
import subprocess
import sys
import wave

from PIL import Image, ImageDraw, ImageFont

import redsf013 as plan


def read_cut(kind, suffix=""):
    return json.loads((plan.TMP / f"{kind}-resolve{suffix}.json").read_text(encoding="utf-8"))


def source_sheet(kind, suffix="", only=None):
    edit = read_cut(kind, suffix)
    wide = kind == "youtube"
    width, height, groups = (260, 146, 2) if wide else (130, 231, 3)
    chosen = []
    frames_by_file = {}
    for index, clip in enumerate(edit["clips"], 1):
        if only and index not in only:
            continue
        first, stop = round(clip["from"] * 60), round(clip["to"] * 60)
        frames = [first, (first + stop) // 2, stop - 1]
        chosen.append((index, clip, frames))
        frames_by_file.setdefault(clip["file"], set()).update(frames)
    canvas = Image.new("RGB", (groups * 3 * width, math.ceil(len(chosen) / groups) * (height + 21)), "#18191b")
    draw = ImageDraw.Draw(canvas)
    font = ImageFont.truetype("bahnschrift.ttf", 15)
    pixels = {}
    stride = width * height * 3
    for name, numbers in frames_by_file.items():
        numbers = sorted(numbers)
        expr = "+".join(f"eq(n\\,{n})" for n in numbers)
        result = subprocess.check_output([
            "ffmpeg", "-nostdin", "-v", "error", "-i", name, "-vf",
            f"select={expr},scale={width}:{height}", "-frames:v", str(len(numbers)),
            "-fps_mode", "passthrough", "-pix_fmt", "rgb24", "-threads", "1",
            "-f", "rawvideo", "-",
        ])
        assert len(result) == len(numbers) * stride, (name, numbers)
        for i, n in enumerate(numbers):
            pixels[name, n] = result[i * stride:(i + 1) * stride]
    for i, (index, clip, frames) in enumerate(chosen):
        x = i % groups * 3 * width
        y = i // groups * (height + 21)
        for j, frame in enumerate(frames):
            tile = Image.frombytes("RGB", (width, height), pixels[clip["file"], frame])
            canvas.paste(tile, (x + j * width, y + 21))
        source = Path(clip["file"]).stem.removeprefix(f"{kind}-")
        draw.text((x + 5, y + 2), f"{index:02} {source} | " + " / ".join(f"{n / 60:.2f}" for n in frames),
                  "white", font)
    with (plan.TMP / f"{kind}-source-check{suffix}.jpg").open("xb") as file:
        canvas.save(file, format="JPEG", quality=89)


def hook(kind, size, frames):
    sys.path.insert(0, str(plan.ROOT / "rebase/film"))
    import captions

    captions.SIZE = size
    captions.logo.LETTERS["2"] = (108, [[(0, 0), (89, 0), (108, 18), (108, 44),
                                       (31, 78), (108, 78), (108, 100), (0, 100),
                                       (0, 65), (78, 32), (78, 22), (0, 22)]], [])
    first = captions.logo.logo("2011 GAME", "")
    second = captions.logo.logo("NEW FAN ENGINE", "")
    limit = 794 if kind == "tiktok" else 760
    second = captions.scaled(second, limit / second.width)
    first = captions.scaled(first, second.height * 1.08 / first.height)
    left = 64 if kind == "tiktok" else 95
    top = 295 if kind == "tiktok" else 115
    canvas = captions.lay((first, left, top), (second, left, top + first.height + 8))
    png = plan.TMP / f"{kind}-hook-revised.png"
    mov = png.with_suffix(".mov")
    with png.open("xb") as file:
        canvas.save(file, format="PNG")
    plan.run_ffmpeg("-loop", 1, "-framerate", 60, "-i", png, "-frames:v", frames, "-an",
                    "-c:v", "prores_ks", "-profile:v", 4, "-pix_fmt", "yuva444p10le",
                    "-vf", "scale=in_range=full:out_range=tv", "-threads", 2, mov)
    return mov.as_posix()


def music_trim(source, kind, frames):
    import numpy as np

    with wave.open(str(source), "rb") as wav:
        format_ = wav.getparams()
        rate = wav.getframerate()
        total = round(frames * rate / 60)
        samples = np.frombuffer(wav.readframes(total), "<i2").reshape(-1, 2).copy()
    fade = round(rate * (.85 if kind == "youtube" else .09))
    samples[-fade:] = np.rint(samples[-fade:] * np.linspace(1., 0., fade)[:, None]).astype("<i2")
    path = plan.TMP / f"{kind}-music-revised.wav"
    with path.open("xb") as file, wave.open(file, "wb") as wav:
        wav.setparams(format_)
        wav.writeframes(samples.tobytes())
    return path.as_posix()


def revise(kind):
    edit = read_cut(kind)
    original = edit["clips"]
    beats = ast.literal_eval((plan.TMP / "beats-quarter.txt").read_text().split("=", 1)[1])
    if kind == "youtube":
        order = [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 15, 0]
        counts = [4, 4, 7, 7, 7, 7, 7, 7, 7, 7, 10, 7, 7, 7, 4]
        lead = 0
        # A replay group can begin with the last frame of the previous shot.
        # Skip that frame and give it to the following shot.
        adjustments = {5: -1, 6: 1, 12: -1, 13: 1}
        starts = {5: 425, 10: 10, 11: 938, 14: 10}
        no_caption = {5, 13}
    else:
        order = [0, 9, 2, 3, 4, 5, 6, 8, 7, 10]
        counts = [4] * len(order)
        lead = 40
        adjustments = {1: -4, 2: 4}
        starts = {2: 23, 7: 173, 9: 1}
        no_caption = {4}

    at = lead
    result = []
    for i, (source_index, count) in enumerate(zip(order, counts, strict=True)):
        duration = round((beats[at + count] - beats[lead]) * 60) - round((beats[at] - beats[lead]) * 60)
        duration += adjustments.get(i, 0)
        at += count
        clip = dict(original[source_index])
        first = starts.get(i, round(clip["from"] * 60))
        clip.update({"from": first / 60, "to": (first + duration) / 60})
        if i in no_caption:
            del clip["picture"]
            del clip["picture_for"]
        if i == 0:
            clip["picture"] = hook(kind, (edit["width"], edit["height"]), duration)
            clip["picture_for"] = duration / 60
        elif kind == "youtube" and i == len(order) - 1:
            clip["picture"] = original[-1]["picture"]
            clip["picture_for"] = duration / 60
        elif "picture" in clip:
            clip["picture_for"] = min(clip["picture_for"], duration / 60)
        result.append(clip)
    frames = round(sum(clip["to"] - clip["from"] for clip in result) * 60)
    edit.update(project="ReDSF 0.1.3 Films", music=music_trim(edit["music"], kind, frames), clips=result)
    plan.new_text(plan.TMP / f"{kind}-resolve-revised.json", json.dumps(edit, indent=2))
    print(f"{kind}: {len(result)} shots, {frames / 60:.3f}s")


if __name__ == "__main__":
    action, *options = sys.argv[1:]
    if action == "revise":
        revise(*options)
    else:
        source_sheet(action, *options)
