"""The pictures of README.md: taken by the engine, signed and put together. About 50 s, without the game.

    python gallery.py              takes all of gallery.txt again and makes images/*.jpg, the sliding pictures and slider.html
    python gallery.py --no-photos  only puts together what was taken before (out/gallery/)
    python gallery.py --stamp A B  signs finished pictures (not twice: a signed one is left alone)

Every picture says in the upper left corner which style and quality it shows, and has ReDSF in the lower right one.
Pictures of the real game for the sliders: out/gallery/game-<place>.png, taken with MCP dsf-pair at the cameras of gallery.txt.
"""
import argparse, base64, io, os, subprocess, sys, tempfile, time
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont, PngImagePlugin

import views
from bridge import HERE, Engine

SHOTS, IMAGES = HERE / "out/gallery", HERE / "images"
GAME = "Driver: San Francisco, 2011"
PLACES = {"street": "Street", "bridge": "Golden Gate Bridge", "air": "From the air", "bay": "The bay", "postcard": "Hill above the bay", "hills": "Hills", "harbour": "Harbour"}
SCENES = {l.split("|")[0]: l.rstrip("\n").split("|") for l in open(HERE / "gallery.txt", encoding="utf8") if l.strip() and l[0] != "#"}


def font(size, bold=True):
    try: return ImageFont.truetype("segoeuib.ttf" if bold else "segoeui.ttf", size)
    except OSError: return ImageFont.load_default()


def signed(img, text="", right=""):
    """text: upper left, right: upper right; ReDSF with the lines of the road under it: lower right"""
    img = img.convert("RGBA"); over = Image.new("RGBA", img.size); d = ImageDraw.Draw(over); s = max(14, img.width // 50); f = font(s)
    for t, side in ((text, 0), (right, 1)):
        if not t: continue
        w = d.textlength(t, font=f); x = img.width - w - s * 1.9 if side else s * .7; d.rounded_rectangle((x, s * .6, x + w + s * 1.2, s * 2.3), s * .35, fill=(18, 16, 20, 175)); d.text((x + s * .6, s * 1.45), t, font=f, fill="white", anchor="lm")
    f = font(round(s * 1.25)); w = d.textlength("ReDSF", font=f); x, y = img.width - w - s * .8, img.height - s * 1.15
    for dx, a in ((max(1, s // 14), 150), (0, 225)): d.text((x + dx, y + dx), "ReDSF", font=f, fill=(0, 0, 0, a) if dx else (255, 255, 255, a), anchor="lm")
    for i in (0, 1): d.rectangle((x, y + s * (.78 + .17 * i), x + w, y + s * (.85 + .17 * i)), fill=(226, 168, 58, 235))
    return Image.alpha_composite(img, over).convert("RGB")


def title(style):
    """"look=modern quality=max dlss5=0 twice=0 hour=night rain=1" -> "Modern · Max · night, rain" """
    v = dict(x.split("=") for x in style.split()); more = [v["hour"]] if v["look"] == "modern" and "hour" in v else []; more += [k for k in ("rain", "storm") if v.get(k) == "1"]
    return " · ".join([v["look"].title(), v.get("quality", "").title()] + ["DLSS 5"] * (v.get("dlss5") == "1") + ([", ".join(more).replace("golden", "golden hour")] if more else []))


ALONE = {  # what only the program's own options can show: name: (what to write on it, options)
    "hurt": ("Modern · Max · day", ["--place", "1", "--look", "-1.0,-0.05", "--hit", "0.6,0.3,2.3,0,0,-1,40", "--then", "200", "--style", "look=modern quality=max dlss5=0 twice=0 hour=day", "--plain"]),
    "menu-graphics": ("", ["--place", "5", "--style", "look=modern quality=max dlss5=0 twice=0 hour=golden", "--menu", "graphics"]), "menu-cars": ("", ["--place", "1", "--style", "look=modern hour=night", "--menu", "cars"]),
}


def photos():
    for n, (_, o) in ALONE.items(): subprocess.run([str(Engine.EXE), "--size", "1600x900", "--car", "62", *o, "--shot", str(SHOTS / f"{n}.png")], check=True, capture_output=True)
    os.environ["DSF_BOLT"] = "1"; e = Engine()  # in a storm: a lightning that stays
    try:
        e.do("wind 40"); e.do("car 62 0 0")
        with tempfile.TemporaryDirectory(prefix="dsf-gallery-") as tmp:
            for name, style, place, eye, *orders in SCENES.values():
                e.do("style " + style); e.do(place)
                for o in orders: e.do(o)
                e.do("eye off" if eye == "-" else "eye " + eye); e.do(f"shot {'2560x1440' if name.startswith('all-') else '1920x1080'} {tmp}/s"); views.save(views.load(f"{tmp}/s-frame.raw")[..., :3], SHOTS / f"{name}.png")
    finally: e.close()


def shot(name, size=None, crop=None):
    p = Image.open(SHOTS / f"{name}.png").convert("RGB"); p = p.crop(crop) if crop else p; return p.resize(size, Image.LANCZOS) if size else p


def sheet(file, cells, cols, size=(800, 450), gap=6):
    """cells: (name of the picture, what to add to its title, part of it)"""
    w, h = size; rows = -(-len(cells) // cols); s = Image.new("RGB", (w * cols + gap * (cols - 1), h * rows + gap * (rows - 1)), "white")
    for i, (name, text, *crop) in enumerate(cells):
        t = GAME if name.startswith("game-") else ALONE[name][0] if name in ALONE else title(SCENES[name][1]); s.paste(signed(shot(name, size, *crop), " · ".join(x for x in (t, text) if x)), (i % cols * (w + gap), i // cols * (h + gap)))
    s.save(IMAGES / file, quality=87, optimize=True, progressive=True)


NOTES = [  # what is where in all-night: the words, where they stand and what they point at, as parts of the picture
    ("Volumetric street lamps", (.27, .10), (.417, .19)), ("Rooms behind the windows", (.05, .30), (.161, .15)), ("Lamplight bounces off the walls", (.155, .585), (.265, .33)), ("Ray-traced reflections in the wet road", (.10, .93), (.235, .64)),
    ("Falling rain, puddles", (.06, .80), (.17, .70)), ("Paint with flakes and clear coat", (.42, .485), (.52, .60)), ("Tail lamps light the road", (.42, .955), (.62, .87)), ("Shops with an inside", (.80, .40), (.90, .505)), ("Depth in the walls (parallax)", (.70, .22), (.715, .37)),
]


def notes(name, file, size=(1920, 1080)):
    """The picture with the names of what makes it"""
    im = signed(shot(name, size), title(SCENES[name][1])).convert("RGBA"); over = Image.new("RGBA", size); d = ImageDraw.Draw(over); f = font(26)
    for text, a, b in NOTES:
        (x, y), (u, v) = ((p[0] * size[0], p[1] * size[1]) for p in (a, b)); w = d.textlength(text, font=f); from_x = min(max(u, x), x + w); from_y = y + 21 if v > y else y - 21
        for t, c in ((6, (0, 0, 0, 120)), (3, (246, 186, 60, 255))): d.line((from_x, from_y, u, v), fill=c, width=t); d.ellipse((u - 4 - t, v - 4 - t, u + 4 + t, v + 4 + t), fill=c)
        d.rounded_rectangle((x - 14, y - 21, x + w + 14, y + 21), 10, fill=(18, 16, 20, 205), outline=(246, 186, 60, 230), width=2); d.text((x, y), text, font=f, fill="white", anchor="lm")
    Image.alpha_composite(im, over).convert("RGB").save(IMAGES / file, quality=88, optimize=True, progressive=True)


def slide(place, size=(960, 540), frames=54):
    """A line that goes over the picture and back: README on GitHub runs no scripts, so there nobody can drag it"""
    a = signed(shot(f"game-{place}", size), GAME); b = signed(shot(place, size), "", "ReDSF · " + title(SCENES[place][1])); out = []
    for i in range(frames):
        x = round(size[0] * (.5 - .47 * np.cos(2 * np.pi * i / frames))); p = b.copy(); p.paste(a.crop((0, 0, x, size[1])), (0, 0)); d = ImageDraw.Draw(p); d.rectangle((x - 3, 0, x + 3, size[1]), fill="white", outline=(20, 20, 20)); out.append(p)
    out[0].save(IMAGES / f"slide-{place}.webp", save_all=True, append_images=out[1:], duration=90, loop=0, quality=72, method=4)


def page():
    """slider.html: the same, but the line is dragged with the mouse or a finger. One file with the pictures inside; it needs no server"""
    def data(img): b = io.BytesIO(); img.save(b, "JPEG", quality=84, optimize=True, progressive=True); return "data:image/jpeg;base64," + base64.b64encode(b.getvalue()).decode()
    rows = [f'{{name:"{t}",a:"{data(signed(shot("game-" + p, (1600, 900))))}",b:"{data(signed(shot(p, (1600, 900))))}",r:"ReDSF · {title(SCENES[p][1])}"}}' for p, t in PLACES.items() if (SHOTS / f"game-{p}.png").exists()]
    (HERE / "slider.html").write_text((HERE / "slider.template.html").read_text(encoding="utf8").replace("/*PLACES*/", ",\n".join(rows)).replace("/*GAME*/", GAME), encoding="utf8", newline="\n")


def stamp(files):
    for f in map(Path, files):
        p = Image.open(f)
        if b"ReDSF" in p.info.get("comment", b"") or p.info.get("Software") == "ReDSF": print(f"{f.name}: signed already"); continue
        s = signed(p)
        if f.suffix == ".png": i = PngImagePlugin.PngInfo(); i.add_text("Software", "ReDSF"); s.save(f, pnginfo=i, optimize=True)
        else: s.save(f, quality=90, optimize=True, progressive=True, comment=b"ReDSF")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); a.add_argument("--no-photos", action="store_true"); a.add_argument("--stamp", nargs="+"); a = a.parse_args()
    if a.stamp: stamp(a.stamp); return 0
    start = time.time(); SHOTS.mkdir(parents=True, exist_ok=True)
    if not a.no_photos: photos()
    sheet("max.jpg", [("all-night", "")], 1, (1920, 1080)); sheet("all.jpg", [(f"all-{n}", "") for n in ("storm", "sea", "sunset", "rain", "hill", "bridge")], 2, (1280, 720)); notes("all-night", "effects.jpg"); real = [p for p in PLACES if (SHOTS / f"game-{p}.png").exists()]
    if real: sheet("rewrite.jpg", [c for p in list(real)[:5] for c in ((f"game-{p}", ""), (p, ""))], 2)
    sheet("night.jpg", [("night-a", ""), ("night-b", ""), ("night-dry", ""), ("nr-b", "")], 2); sheet("rain.jpg", [("rain-a", ""), ("rain-b", "")], 2); sheet("storm.jpg", [("storm-a", ""), ("storm-b", "")], 2)
    sheet("hours.jpg", [(f"t-{h}", "") for h in ("day", "golden", "sunset", "night")], 2); sheet("rt.jpg", [("rt-off", "rays off"), ("rt-on", "rays on")], 2); c, w = (0, 95, 1040, 680), (620, 60, 1360, 476)
    sheet("parallax.jpg", [("pom-off", "parallax off", c), ("pom-on", "parallax on", c), ("wall-off", "parallax off", w), ("wall-on", "parallax on", w)], 2)
    sheet("sea.jpg", [("sea-a", ""), ("sea-b", "the car floats"), ("sea-low", ""), ("sea-high", "from 260 m")], 2); sheet("looks.jpg", [("original", ""), ("console", ""), ("street", "")], 3, (640, 360))
    sheet("damage.jpg", [("hurt", "damage"), ("tex-on", "paint and glass")], 2); sheet("menu.jpg", [("menu-graphics", ""), ("menu-cars", "")], 2)
    for p in ("street", "bridge", "postcard"):
        if p in real: slide(p)
    if real: page()
    print(f"{len(SCENES)} scenes, {time.time() - start:.0f} s. Sheets: {IMAGES}"); return 0


if __name__ == "__main__": sys.exit(main())
