"""Draws the logos and the icon: python docs/logo.py. After the style of the 2011 game's logo (gold slanted capitals that rise to the right, two lines under them, the palette of its icon), but every shape is our own: no file and no font of the game.

logo-long.png   ReDriver San Francisco; logo-short.png  ReDSF. Both with a dark edge, for light and dark pages
icon.png        also the picture for Discord (1024 x 1024); icon.ico  for the program, 16 to 256 pixels
"""
import math, random
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

HERE = Path(__file__).parent
# Letters 100 high: the width, the outlines to fill, then the ones to cut out
A, S = 30, 21  # thickness of upright and level strokes
LETTERS = {
    "R": (116, [[(0, 0), (92, 0), (114, 16), (114, 44), (98, 58), (116, 100), (80, 100), (65, 62), (A, 62), (A, 100), (0, 100)]], [[(A, S), (78, S), (83, 26), (83, 37), (78, 42), (A, 42)]]),
    "E": (98, [[(0, 0), (98, 0), (98, S), (A, S), (A, 40), (88, 40), (88, 60), (A, 60), (A, 100 - S), (98, 100 - S), (98, 100), (0, 100)]], []),
    "D": (116, [[(0, 0), (88, 0), (116, 24), (116, 76), (88, 100), (0, 100)]], [[(A, S), (76, S), (85, 31), (85, 69), (76, 100 - S), (A, 100 - S)]]),
    "I": (A + 1, [[(0, 0), (A + 1, 0), (A + 1, 100), (0, 100)]], []),
    "V": (122, [[(0, 0), (33, 0), (62, 68), (89, 0), (122, 0), (79, 100), (43, 100)]], []),
    "S": (106, [[(20, 0), (106, 0), (106, S), (35, S), (30, 26), (30, 34), (35, 39), (88, 39), (106, 55), (106, 83), (86, 100), (0, 100), (0, 100 - S), (71, 100 - S), (76, 74), (76, 65), (71, 60), (18, 60), (0, 45), (0, 16)]], []),
    "F": (96, [[(0, 0), (96, 0), (96, S), (A, S), (A, 42), (86, 42), (86, 63), (A, 63), (A, 100), (0, 100)]], []),
    "A": (122, [[(43, 0), (79, 0), (122, 100), (88, 100), (81, 82), (41, 82), (34, 100), (0, 100)]], [[(61, 30), (73, 62), (49, 62)]]),
    "N": (116, [[(0, 0), (34, 0), (86, 60), (86, 0), (116, 0), (116, 100), (82, 100), (30, 40), (30, 100), (0, 100)]], []),
    "C": (106, [[(26, 0), (106, 0), (106, S), (40, S), (31, 30), (31, 70), (40, 100 - S), (106, 100 - S), (106, 100), (26, 100), (0, 77), (0, 23)]], []),
    "O": (118, [[(26, 0), (92, 0), (118, 23), (118, 77), (92, 100), (26, 100), (0, 77), (0, 23)]], [[(40, S), (78, S), (87, 30), (87, 70), (78, 100 - S), (40, 100 - S), (31, 70), (31, 30)]]),
}
SLANT, RISE = .30, math.tan(math.radians(9.5))


def width(text, gap): return sum(46 if c == " " else LETTERS[c][0] + gap for c in text) - gap


def write(d, text, x, y, k, gap, at):
    """at: turns a place on the straight logo into one on the picture"""
    for c in text:
        if c == " ": x += 46 * k; continue
        w, fill, cut = LETTERS[c]
        for shapes, v in ((fill, 255), (cut, 0)):
            for p in shapes: d.polygon([at(x + a * k, y + b * k) for a, b in p], fill=v)
        x += (w + gap) * k


def rounder(m, r): return m.filter(ImageFilter.GaussianBlur(r)).point(lambda v: max(0, min(255, (v - 118) * 14)))


def gold(size, mask, at, top, tall):
    """Bright above, orange below, a light band across the middle, a lit upper edge and a dark lower one"""
    w, h = size; stops = [(0, (255, 232, 96)), (.38, (255, 206, 22)), (.46, (255, 243, 160)), (.54, (255, 196, 8)), (.8, (246, 158, 6)), (1, (226, 118, 4))]
    row = Image.new("RGB", (1, 1000)); px = row.load()
    for i in range(1000):
        t = i / 999; a, b = next((p, q) for p, q in zip(stops, stops[1:]) if t <= q[0]); u = (t - a[0]) / (b[0] - a[0]); px[0, i] = tuple(round(m + (n - m) * u) for m, n in zip(a[1], b[1]))
    # the colour follows the rise of the letters
    im = row.transform((w, h), Image.AFFINE, (0, 0, 0, 1000 * RISE / tall, 1000 / tall, -1000 * (at(0, top)[1] + at(0, top)[0] * RISE) / tall), Image.BILINEAR)
    rnd = random.Random(7); spots = Image.new("L", (40, 26)); spots.putdata([rnd.randrange(256) for _ in range(40 * 26)]); spots = spots.resize((w, h), Image.BICUBIC)  # worn, like the original
    im.paste((232, 128, 8), mask=spots.point(lambda v: max(0, v - 150) * .5)); im.paste((255, 240, 130), mask=spots.point(lambda v: max(0, 100 - v) * .6))
    e = max(1, round(tall / 60)); lit, dark = ImageChops.subtract(mask, ImageChops.offset(mask, e // 2, e)), ImageChops.subtract(mask, ImageChops.offset(mask, -e // 2, -e)); clean = lambda m, k: m.filter(ImageFilter.GaussianBlur(e / 3)).point(lambda v: round(v * k))
    im.paste((255, 250, 205), mask=clean(lit, .8)); im.paste((140, 58, 0), mask=clean(dark, .6)); return im


def finish(parts, at, edge):
    """parts: a mask, its top and its height, each with colours of its own"""
    all_ = parts[0][0]
    for p in parts[1:]: all_ = ImageChops.lighter(all_, p[0])
    out = Image.new("RGBA", all_.size); far = all_.filter(ImageFilter.GaussianBlur(edge)).point(lambda v: min(255, v * 7)); out.paste((26, 18, 14, 255), mask=far)
    for m, top, tall in parts: out.paste(gold(m.size, m, at, top, tall), mask=m)
    return out


def logo(first, second):
    k = 6.; gap = 9; w = width(first, gap) * k; size = (round(w + 620), round(1000 + (w + 300) * RISE)); base = 60 + (w + 250) * RISE
    def at(x, y): x = x + 60 + (900 - y) * SLANT; return x, y + base - x * RISE
    m, low = Image.new("L", size), Image.new("L", size); write(ImageDraw.Draw(m), first, 0, 0, k, gap, at); d = ImageDraw.Draw(low); y, t = 100 * k + 40, 34
    if second:
        small = 1.7; long = width(second, 15) * small; write(d, second, w - long + 20, y - 4, small, 15, at); end = w - long - 30
    else: end = w
    for i in (0, 1): d.polygon([at(*p) for p in ((0, y + i * t * 1.7), (end, y + i * t * 1.7), (end, y + i * t * 1.7 + t), (0, y + i * t * 1.7 + t))], fill=255)
    im = finish([(rounder(m, 6), 0, 100 * k), (rounder(low, 3), y - 4, 175)], at, 11); im = im.crop(im.getbbox()); return im.resize((im.width // 3, im.height // 3), Image.LANCZOS)


def icon(n):
    """The palette of the game's icon: teal above, gold below, a dark tower of the bridge; in front of it our slanted R with the two lines"""
    s, small = 1024, n < 40; k = s / 100; im = Image.new("RGB", (1, s)); stops = [(0, (8, 34, 44)), (.35, (38, 92, 100)), (.66, (236, 206, 138)), (1, (222, 132, 44))]
    for y in range(s): t = y / (s - 1); a, b = next((p, q) for p, q in zip(stops, stops[1:]) if t <= q[0]); u = (t - a[0]) / (b[0] - a[0]); im.putpixel((0, y), tuple(round(p + (q - p) * u) for p, q in zip(a[1], b[1])))
    im = im.resize((s, s)); d = ImageDraw.Draw(im); ink = (14, 26, 32)
    if not small:
        for x in (59, 80): d.rectangle((x * k, 5 * k, (x + 6.5) * k, s), fill=ink)
        for y in (9, 26, 43, 60): d.rectangle((59 * k, y * k, 86 * k, (y + 5) * k), fill=ink)
        for side, x0 in ((-1, 60), (1, 85)):
            pts = [(x0 + side * i, 8 + 60 * (1 - (1 - i / 62) ** 2)) for i in range(63)]; d.line([(x * k, y * k) for x, y in pts], fill=ink, width=round(1.7 * k), joint="curve")
            for x, y in pts[4::5]: d.line((x * k, y * k, x * k, s), fill=ink, width=round(.6 * k))
    m, low = Image.new("L", (s, s)), Image.new("L", (s, s)); d = ImageDraw.Draw(m); q = (.70 if small else .53) * k; top = 14 if small else 13
    def at(x, y): x = x + (4 if small else 14) * k + (100 * q - y) * SLANT; return x, y + (top + 9) * k - (x - 20 * k) * RISE
    write(d, "R", 0, 0, q, 0, at); t = 5.2 * k
    if not small:
        for i in (0, 1): ImageDraw.Draw(low).polygon([at(*p) for p in ((0, 100 * q + (4 + 8.6 * i) * k), (116 * q, 100 * q + (4 + 8.6 * i) * k), (116 * q, 100 * q + (4 + 8.6 * i) * k + t), (0, 100 * q + (4 + 8.6 * i) * k + t))], fill=255)
    f = finish([(rounder(m, 7), 0, 100 * q), (rounder(low, 3), 100 * q, 18 * k)], at, 22 if small else 13); im.paste(f, mask=f); mask = Image.new("L", (s, s)); ImageDraw.Draw(mask).rounded_rectangle((0, 0, s - 1, s - 1), 19 * k, fill=255); im.putalpha(mask); return im.resize((n, n), Image.LANCZOS)


if __name__ == "__main__":
    icon(1024).save(HERE / "icon.png", optimize=True); sizes = (256, 64, 48, 40, 32, 24, 20, 16); icon(256).save(HERE / "icon.ico", sizes=[(n, n) for n in sizes], append_images=[icon(n) for n in sizes[1:]])
    logo("REDRIVER", "SAN FRANCISCO").save(HERE / "logo-long.png", optimize=True); logo("REDSF", "").save(HERE / "logo-short.png", optimize=True)
