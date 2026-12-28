"""Draws the pictures that films carry over their shots, in the style of our logo: python rebase/film/captions.py (into engine/films, 2560 x 1080, see-through).

cap-logo.png      the short logo, for the beginning       cap-end.png   the long logo, the icon of the program and the address, for the end
cap-<name>.png    for the lower left corner: a gold sign and a word (water, clouds, night, rain, storm, snow), or words alone (WORDS: what the engine can do); original and modern: silver and gold
`cut` of resolve_server.py puts them over a clip: "picture": "cap-water.png". A picture gets 5 s in Resolve; where they come closer together, film() makes a film with transparency of it (cap-water.mov). The logos and the look of the letters come from docs/logo.py.
"""
import math, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageOps

HERE = Path(__file__).resolve().parent; DOCS = HERE.parents[1] / "docs"; sys.path.insert(0, str(DOCS))
import logo
from logo import A, S

logo.LETTERS["0"] = logo.LETTERS["O"]
# in the file's name: the big words, the small ones under them, how big, how low (830: above the game's instruments)
WORDS = {"engine": ("A NEW ENGINE", "BUILT FROM SCRATCH", .62), "rust": ("RUST + VULKAN", "OWN RENDERER", .72), "city": ("SAN FRANCISCO", "THE WHOLE CITY", .72), "cars": ("150 CARS", "ALL OF THEM DRIVE", .78), "day": ("DAY", "", .6), "golden": ("GOLDEN HOUR", "", .6), "sunset": ("SUNSET", "", .6),
         "norays": ("NO RAY TRACING", "NEEDED", .66), "wetroads": ("WET ROADS", "PUDDLES + REFLECTIONS", .72), "lightning": ("LIGHTNING", "AND THUNDER", .72), "tyres": ("TYRE MARKS", "IN THE SNOW", .72), "anylook": ("ONE KEY", "ANY LOOK", .8), "anyweather": ("ONE KEY", "ANY WEATHER", .8),
         "rays": ("PATH TRACING", "LIGHT AND REFLECTIONS", .72), "dlss": ("DLSS 5", "NEURAL RENDERING", .78), "damage": ("DAMAGE", "", .72), "traffic": ("TRAFFIC", "AND PEOPLE", .72),
         "fsr": ("FSR 4", "", .9), "frames": ("FRAME", "GENERATION", .9), "hdr": ("HDR", "", .9), "textures": ("TEXTURES", "4X", .9), "camera": ("FREE", "CAMERA", .9), "replays": ("REPLAYS", "", .9), "songs": ("76 SONGS", "", .9), "physics": ("PHYSICS", "FROM THE GAME", .9), "modern": ("MODERN", "", .62),
         "boost": ("BOOST", "", .72, 830), "ram": ("RAM", "", .72, 830), "props": ("STREET PROPS", "BREAK", .66, 830), "hydrant": ("HYDRANTS", "LIFT THE CAR", .66, 830), "jump": ("RAMP TRUCK", "", .66, 830), "shift": ("SHIFT", "INTO ANOTHER CAR", .72, 830), "heights": ("SHIFT", "FOUR HEIGHTS", .72, 830), "police": ("POLICE", "", .72, 830), "map": ("THE MAP", "", .66, 830), "menu": ("NEW MENU", "", .66, 830)}
SIZE = (2560, 1080); ADDRESS = "github.com/Refilewski/ReDSF"
logo.LETTERS.update({
    "W": (166, [[(0, 0), (32, 0), (48, 64), (68, 14), (98, 14), (118, 64), (134, 0), (166, 0), (136, 100), (104, 100), (83, 52), (62, 100), (30, 100)]], []),
    "T": (104, [[(0, 0), (104, 0), (104, S), (67, S), (67, 100), (37, 100), (37, S), (0, S)]], []),
    "L": (92, [[(0, 0), (A, 0), (A, 100 - S), (92, 100 - S), (92, 100), (0, 100)]], []),
    "U": (116, [[(0, 0), (A, 0), (A, 70), (39, 100 - S), (77, 100 - S), (86, 70), (86, 0), (116, 0), (116, 77), (90, 100), (26, 100), (0, 77)]], []),
    "M": (142, [[(0, 0), (36, 0), (71, 50), (106, 0), (142, 0), (142, 100), (112, 100), (112, 44), (71, 98), (30, 44), (30, 100), (0, 100)]], []),
    "G": (110, [[(26, 0), (108, 0), (108, S), (40, S), (31, 30), (31, 70), (40, 100 - S), (80, 100 - S), (80, 62), (56, 62), (56, 43), (110, 43), (110, 100), (26, 100), (0, 77), (0, 23)]], []),
    "P": (112, [[(0, 0), (92, 0), (112, 16), (112, 48), (92, 65), (A, 65), (A, 100), (0, 100)]], [[(A, S), (77, S), (82, 26), (82, 39), (77, 44), (A, 44)]]),
    "K": (120, [[(0, 0), (A, 0), (A, 38), (80, 0), (118, 0), (62, 47), (120, 100), (80, 100), (A, 60), (A, 100), (0, 100)]], []),
    "Y": (118, [[(0, 0), (35, 0), (59, 38), (83, 0), (118, 0), (74, 62), (74, 100), (44, 100), (44, 62)]], []),
    "B": (114, [[(0, 0), (90, 0), (110, 15), (110, 40), (100, 49), (114, 60), (114, 84), (94, 100), (0, 100)]], [[(A, S), (76, S), (80, 25), (80, 35), (76, 40), (A, 40)], [(A, 59), (79, 59), (84, 64), (84, 75), (79, 79), (A, 79)]]),
    "X": (120, [[(0, 0), (37, 0), (60, 32), (83, 0), (120, 0), (79, 50), (120, 100), (83, 100), (60, 68), (37, 100), (0, 100), (41, 50)]], []),
    "+": (84, [[(29, 20), (55, 20), (55, 43), (84, 43), (84, 65), (55, 65), (55, 88), (29, 88), (29, 65), (0, 65), (0, 43), (29, 43)]], []),
    "1": (62, [[(28, 0), (62, 0), (62, 100), (32, 100), (32, 30), (0, 38), (0, 14)]], []),
    "4": (116, [[(48, 0), (80, 0), (38, 60), (64, 60), (64, 36), (94, 36), (94, 60), (116, 60), (116, 81), (94, 81), (94, 100), (64, 100), (64, 81), (0, 81), (0, 62)]], []),
    "5": (106, [[(0, 0), (102, 0), (102, S), (A, S), (A, 37), (84, 37), (106, 54), (106, 82), (84, 100), (0, 100), (0, 79), (70, 79), (76, 74), (76, 63), (70, 58), (0, 58)]], []),
    "6": (110, [[(26, 0), (102, 0), (102, S), (40, S), (31, 30), (31, 38), (88, 38), (110, 54), (110, 82), (88, 100), (26, 100), (0, 78), (0, 22)]], [[(31, 58), (74, 58), (80, 63), (80, 75), (74, 79), (38, 79), (31, 73)]]),
    "7": (104, [[(0, 0), (104, 0), (104, 20), (56, 100), (22, 100), (68, S), (0, S)]], []),
    "H": (116, [[(0, 0), (A, 0), (A, 39), (86, 39), (86, 0), (116, 0), (116, 100), (86, 100), (86, 61), (A, 61), (A, 100), (0, 100)]], []),
})


def line(d, points, wide):
    d.line(points, fill=255, width=wide, joint="curve")
    for x, y in (points[0], points[-1]): d.ellipse((x - wide / 2, y - wide / 2, x + wide / 2, y + wide / 2), fill=255)


def water(d):
    for y in (250, 450, 650): line(d, [(x, y + 62 * math.sin((x - 90) / 720 * 4 * math.pi)) for x in range(90, 811, 6)], 84)
def clouds(d):
    for box in ((70, 390, 390, 710), (230, 190, 640, 600), (500, 350, 850, 710)): d.ellipse(box, fill=255)
    d.rectangle((230, 500, 690, 710), fill=255)
def night(d): d.ellipse((130, 130, 770, 770), fill=255); d.ellipse((340, 60, 900, 620), fill=0)
def rain(d):
    for x, y, r in ((300, 560, 150), (620, 330, 120), (650, 730, 90)): d.ellipse((x - r, y - r, x + r, y + r), fill=255); d.polygon([(x - r * .93, y - r * .36), (x + r * .3, y - r * 2.5), (x + r * .97, y - r * .24)], fill=255)
def storm(d): d.polygon([(500, 60), (190, 490), (410, 490), (290, 850), (710, 360), (470, 360), (640, 60)], fill=255)
def snow(d):
    for i in range(6):
        a = math.radians(60 * i + 30); at = lambda r, t=0.: (450 + r * math.cos(a + t), 450 + r * math.sin(a + t)); line(d, [(450, 450), at(370)], 62)
        for s in (-1, 1): line(d, [at(215), (at(215)[0] + 130 * math.cos(a + s * .9), at(215)[1] + 130 * math.sin(a + s * .9))], 50)


def sign(draw, tall):
    m = Image.new("L", (900, 900)); draw(ImageDraw.Draw(m)); im = logo.finish([(logo.rounder(m, 7), 0, 1060)], lambda x, y: (x, y), 13); im = im.crop(im.getbbox()); k = tall / 820
    return im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)


def lay(*parts):
    """Pictures on an empty one, with a soft shadow, so that they can be read on snow too"""
    top = Image.new("RGBA", SIZE)
    for im, x, y in parts: top.alpha_composite(im, (round(x), round(y)))
    dark = top.getchannel("A").filter(ImageFilter.GaussianBlur(18)).point(lambda v: round(v * .55)); out = Image.new("RGBA", SIZE, (0, 0, 0, 0)); out.putalpha(dark); out.alpha_composite(top); return out


def scaled(im, k): return im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)


def caption(draw, first, second=""):
    word, s = scaled(logo.logo(first, second), .62), sign(draw, 200); low = 1000; return lay((s, 120, low - s.height), (word, 120 + s.width + 34, low - word.height))


def words(first, second="", k=.72, low=1000): im = scaled(logo.logo(first, second), k); return lay((im, 120, low - im.height))


def silver(im):
    """The same letters without their gold: the game as it was"""
    a = im.getchannel("A"); g = ImageOps.autocontrast(im.convert("L"), cutoff=1).point(lambda v: round(v * .86)); out = Image.merge("RGB", (g, g.point(lambda v: min(255, round(v * 1.02))), g.point(lambda v: min(255, round(v * 1.08))))).convert("RGBA"); out.putalpha(a); return out


def start(): im = scaled(Image.open(DOCS / "logo-short.png").convert("RGBA"), .95); return lay((im, (SIZE[0] - im.width) / 2, 250))


def end():
    im, app = Image.open(DOCS / "logo-long.png").convert("RGBA"), Image.open(DOCS / "icon.png").convert("RGBA").resize((132, 132), Image.LANCZOS); im = scaled(im, .78); f = ImageFont.truetype("bahnschrift.ttf", 62); f.set_variation_by_name("SemiBold")
    long = round(f.getlength(ADDRESS)); text = Image.new("RGBA", (long + 8, 90)); ImageDraw.Draw(text).text((4, 45), ADDRESS, (255, 255, 255, 255), f, anchor="lm"); x = (SIZE[0] - 132 - 34 - long) / 2
    return lay((im, (SIZE[0] - im.width) / 2, 70), (app, x, 870), (text, x + 166, 891))


MAKE = {"logo": start, "end": end, "water": lambda: caption(water, "WATER"), "clouds": lambda: caption(clouds, "VOLUMETRIC", "CLOUDS"), "night": lambda: caption(night, "NIGHT"), "rain": lambda: caption(rain, "RAIN"), "storm": lambda: caption(storm, "STORM"), "snow": lambda: caption(snow, "SNOW"),
        **{f"now-{n}": (lambda n=n, d=d: caption(d, n.upper(), "IN ORIGINAL")) for n, d in (("night", night), ("rain", rain), ("storm", storm), ("snow", snow))},
        "original": lambda: silver(words("ORIGINAL", "", .62))}


def make(name): (MAKE[name]() if name in MAKE else words(*WORDS[name])).save(HERE.parent / f"engine/films/cap-{name}.png"); return f"cap-{name}.png"


def film(name, frames, fps=60, of=""):
    """The same as a standing film with transparency (ProRes 4444, about 0.4 MB a frame), as long as it is needed: Resolve keeps its length to the frame. of: the film it is for ("w-"). Every film has files of its own: Resolve remembers the length a file had, and one drawn again with another length may stop the render: so the length is in the name too"""
    at = HERE.parent / "engine/films"; out = at / f"{of}cap-{name}-{frames}.mov"
    if out.is_file() and out.stat().st_mtime > (at / f"cap-{name}.png").stat().st_mtime: return out
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-loop", "1", "-framerate", str(fps), "-i", at / f"cap-{name}.png", "-frames:v", str(frames), "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuva444p10le", "-c:v", "prores_ks", "-profile:v", "4444", "-q:v", "8", "-alpha_bits", "8", "-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709", "-vendor", "apl0", out], check=True); return out


if __name__ == "__main__":
    (HERE.parent / "engine/films").mkdir(exist_ok=True)
    with ProcessPoolExecutor(4) as pool: print(*pool.map(make, sys.argv[1:] or [*MAKE, *WORDS]), sep="\n")
