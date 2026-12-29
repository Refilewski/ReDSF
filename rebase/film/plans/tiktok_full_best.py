"""Re-record the portrait showcase with the engine's linear-light recorder."""

from dataclasses import replace
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time
import wave

from PIL import Image, ImageDraw, ImageFont

import tiktok_full as base

TMP, SIZE = base.TMP, base.SIZE
CUT = TMP / "tiktok-resolve.json"
BACKUP = TMP / "tiktok-resolve-high.json"
ORIGINAL_SHOTS = tuple(base.SHOTS)
DAMAGE_CAMERA = "front angle=42,51 far=3.0,3.0 high=1.7,1.56 fov=38 aim=.63,.08"
CHANGES = {
    "sea": dict(take="sf-bridge", start=12.8, style="hour=afternoon",
                camera="side angle=-64,-72 far=6.7,7.3 high=4.2,4.5 fov=39 aim=.8,.5"),
    "ruf": dict(take="n-07", start=11.6, style="hour=day",
                camera="quarter angle=147,130 far=3.35,3.5 high=1.0,1.15 fov=35 aim=.54,.08"),
    "countach": dict(camera="nose angle=55,48 far=3.45,3.25 high=1.0,1.0 fov=33 aim=.52,.08"),
    "city-no-missions": dict(start=11.15),
    "bonnet": dict(beats=1),
    "eyes": dict(beats=1),
    "damage": dict(group="damage-best", take="trial1", start=38.4, style="hour=day",
                   camera=DAMAGE_CAMERA, speed=.62),
}


def configure(damage):
    base.STYLE = "look=modern2 quality=best"
    edits = dict(CHANGES)
    if damage == "alt":
        edits["damage"] = {**edits["damage"], "take": "m-20", "start": 16.3, "speed": .72, "style": "hour=golden"}
    elif damage == "drop":
        edits["ram"] = dict(beats=4)
        edits["props"] = dict(beats=4, caption="breakable-best")
        edits["hydrant"] = dict(beats=4)
        base.WORDS["breakable-best"] = ("BREAKABLE PROPS", "")
    base.SHOTS = [replace(s, **edits.get(s.name, {})) for s in ORIGINAL_SHOTS
                  if damage != "drop" or s.name != "damage"]


def path(stem, ext):
    return TMP / f"best-{stem}.{ext}"


def recipes():
    # "best" selects Modern's settings. "max" raises quality without changing the legacy look.
    return {group: (ext, text.replace("fps 120\n", "fps 120\nblend 2\n")
                    .replace("against look=original\n", "against look=original quality=max\n")
                    .replace("look=console hour=", "look=console quality=max hour="), ranges)
            for group, (ext, text, ranges) in base.recipes().items()}


def capture(group, draft=False, suffix=""):
    ext, config, spans = recipes()[group]
    source = path(group + suffix + ("-preview" if draft else ""), ext)
    target = path(group + suffix, "preview" if draft else "mp4")
    if draft:
        config = config.replace("size 1080x1920", "size 720x1280")
    elif target.exists():
        return
    base.safe_new(source, config)
    args = [str(base.previous.EXE), f"--{ext}", str(source), "--out", str(target)]
    if draft:
        samples = [(at + step) / 120 for at, frames in spans.values() for step in (0, frames, 2 * frames - 2)]
        args += ["--still", ",".join(f"{t:.8f}" for t in samples)]
    cache = TMP / "shader-cache-best"
    cache.mkdir(exist_ok=True)
    env = dict(os.environ, DSF_LOGS="0", DSF_CACHE=str(cache))
    result = subprocess.run(args, cwd=base.previous.ENGINE, env=env, encoding="utf-8",
                            errors="replace", capture_output=True, timeout=420)
    report = result.stdout + result.stderr
    base.safe_new(path(group + suffix + ("-preview" if draft else ""), "log"), report)
    if result.returncode:
        raise RuntimeError("\n".join(report.splitlines()[-8:]))
    if not draft:
        media = base.probe(target)
        video = next(s for s in media if s["codec_type"] == "video")
        assert (video["width"], video["height"], video["avg_frame_rate"]) == (*SIZE, "60/1"), target.name
        assert any(s["codec_type"] == "audio" for s in media), target.name
        assert all(at // 2 + f <= int(video["nb_frames"]) for at, f in spans.values()), target.name
    print(f"{group}{suffix}: {'preview' if draft else 'native 60 fps'}", flush=True)


def clips(fallback=()):
    saved = json.loads((BACKUP if BACKUP.exists() else CUT).read_text(encoding="utf-8"))
    old = {Path(c["file"]).stem.removesuffix("-60"): c for c in saved["clips"]}
    layout = recipes()
    for shot, _, frames in base.timeline()[0]:
        begin, _ = layout[shot.group][2][shot.name]
        previous = old[shot.name]
        file, start = (Path(previous["file"]), 0) if shot.name in fallback else (path(shot.group, "mp4"), begin // 2)
        yield shot, frames, file, start, previous


def sheet(mode, groups=(), suffix="", fallback=()):
    rows = [r for r in base.timeline()[0] if not groups or r[0].group in groups]
    layout = recipes()
    w, h, cols = 106, 188, min(4, len(rows))
    canvas = Image.new("RGB", (w * 3 * cols, math.ceil(len(rows) / cols) * (h + 20)), "#18191b")
    draw = ImageDraw.Draw(canvas)
    font = ImageFont.truetype("bahnschrift.ttf", 14)
    stride = w * h * 3
    pixels = {}
    if mode == "final":
        sources = {}
        for shot, frames, file, start, _ in clips(fallback):
            marks = [start, start + frames // 2, start + frames - 1]
            sources.setdefault(file, set()).update(marks)
            pixels[shot.name] = (file, marks)
        for file, marks in sources.items():
            marks = sorted(marks)
            select = "+".join(f"eq(n\\,{frame})" for frame in marks)
            raw = subprocess.check_output([
                "ffmpeg", "-nostdin", "-v", "error", "-i", str(file),
                "-vf", f"select={select},scale={w}:{h}", "-frames:v", str(len(marks)),
                "-fps_mode", "passthrough", "-pix_fmt", "rgb24", "-threads", "1", "-f", "rawvideo", "-",
            ])
            assert len(raw) == stride * len(marks), file
            for i, frame in enumerate(marks):
                pixels[file, frame] = raw[i * stride:(i + 1) * stride]
    for i, (shot, at, _) in enumerate(rows):
        x, y = i % cols * 3 * w, i // cols * (h + 20)
        draw.text((x + 4, y + 1), f"{at / 60:05.2f}s {shot.name}", "white", font)
        for j in range(3):
            if mode == "draft":
                index = list(layout[shot.group][2]).index(shot.name) * 3 + j + 1
                with Image.open(TMP / f"best-{shot.group}{suffix}.preview-{index}.png") as file:
                    image = file.convert("RGB").resize((w, h), Image.Resampling.LANCZOS)
            else:
                file, marks = pixels[shot.name]
                image = Image.frombytes("RGB", (w, h), pixels[file, marks[j]])
            canvas.paste(image, (x + j * w, y + 20))
    with path(f"{mode}-contact{suffix}", "jpg").open("xb") as file:
        canvas.save(file, format="JPEG", quality=89)


def music(frames):
    import numpy as np

    _, first = base.timeline()
    with wave.open(str(base.FILMS / "tmp-013/rite-away.wav"), "rb") as wav:
        params = wav.getparams()
        wav.setpos(round(first * params.framerate))
        count = round(frames * params.framerate / 60)
        samples = np.frombuffer(wav.readframes(count), "<i2").reshape(-1, 2).copy()
    assert len(samples) == count
    fade = round(.055 * params.framerate)
    samples[:fade] = np.rint(samples[:fade] * np.linspace(0, 1, fade)[:, None]).astype("<i2")
    samples[-fade:] = np.rint(samples[-fade:] * np.linspace(1, 0, fade)[:, None]).astype("<i2")
    target = path("music", "wav")
    if not target.exists():
        with target.open("xb") as file, wave.open(file, "wb") as wav:
            wav.setparams(params)
            wav.writeframes(samples.tobytes())
    return target


def damage_caption(frames):
    movie, seed, png = (path("cap-damage", "mov"), path("cap-damage-seed", "mov"),
                        path("cap-damage", "png"))
    if not movie.exists():
        with Image.open(TMP / "cap-damage.png").convert("RGBA") as original:
            bounds = original.getbbox()
            overlay = Image.new("RGBA", SIZE)
            overlay.alpha_composite(original.crop(bounds), (bounds[0], 350))
            with png.open("xb") as file:
                overlay.save(file, format="PNG")
        base.ffmpeg("-loop", 1, "-framerate", 60, "-i", png, "-frames:v", 6, "-an",
                    "-c:v", "prores_ks", "-profile:v", 4, "-pix_fmt", "yuva444p10le",
                    "-vf", "scale=in_range=full:out_range=tv", "-threads", 3, seed)
        base.ffmpeg("-stream_loop", -1, "-i", seed, "-map", "0:v:0", "-c", "copy", "-frames:v", frames, movie)
    return movie.as_posix()


def pack(fallback):
    old = json.loads((BACKUP if BACKUP.exists() else CUT).read_text(encoding="utf-8"))
    new, seen, total, cameras = [], {}, 0, 0
    for shot, frames, file, start, orig in clips(fallback):
        if file not in seen:
            video = next(s for s in base.probe(file) if s["codec_type"] == "video")
            assert (video["width"], video["height"], video["avg_frame_rate"]) == (*SIZE, "60/1"), file
            seen[file] = int(video["nb_frames"])
        assert start + frames <= seen[file], shot.name
        clip = {"file": file.as_posix(), "from": start / 60, "to": (start + frames) / 60, "volume": -15}
        if shot.caption:
            if shot.caption == "damage" and shot.name not in fallback:
                picture = damage_caption(frames)
            elif shot.caption == "breakable-best":
                picture = base.caption(shot, frames)
            else:
                picture = orig["picture"]
            video = next(s for s in base.probe(picture) if s["codec_type"] == "video")
            assert (video["width"], video["height"], video["avg_frame_rate"]) == (*SIZE, "60/1"), picture
            clip["picture"] = picture
            clip["picture_for"] = min(int(video["nb_frames"]), frames if shot.name != "bonnet" else 75) / 60
        new.append(clip)
        total += frames
        if shot.name in ("bonnet", "eyes", "bumper"):
            cameras += frames
    track = music(total)
    assert 0 < len(new) <= 40 and any(s["codec_type"] == "audio" for s in base.probe(track))
    old.update(clips=new, music=track.as_posix())
    temp = TMP / "tiktok-resolve-best.json"
    base.safe_new(temp, json.dumps(old, indent=2))
    if not BACKUP.exists():
        with CUT.open("rb") as source, BACKUP.open("xb") as output:
            shutil.copyfileobj(source, output)
    os.replace(temp, CUT)
    print(f"{len(new)} clips | {total / 60:.3f}s | {len(seen)} verified source files | cameras {cameras / 60:.3f}s")


if __name__ == "__main__":
    action, damage, *options = sys.argv[1:]
    configure(damage)
    if action in ("draft", "draft-ruf"):
        suffix = "-ruf" if action == "draft-ruf" else "-alt" if damage == "alt" else ""
        for index, group in enumerate(options):
            if index:
                time.sleep(2)
            capture(group, draft=True, suffix=suffix)
        sheet("draft", options, suffix)
    elif action == "record":
        for index, group in enumerate(options or recipes()):
            if index:
                time.sleep(20)
            capture(group)
    elif action == "sheet":
        sheet("final", fallback=options)
    elif action == "pack":
        pack(options)
