"""What swims, lies and flies on the bay for the switch "Fuller streets" (src/sea.rs): all shapes are ours, made of numbers alone.
    python shapes/sea.py        needs numpy and pillow
Writes sea.bin (how many; for each: points, triangles; x y z, normal, u v as f32; three u32) and sea.png, 8 x 8 painted tiles: a face, or each piece of a large one, shows one of them.
x right, y up from the water line, z ahead, metres. Birds: what lies further than `WING` from the middle turns with the wing."""
import struct, pathlib, numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = pathlib.Path(__file__).resolve().parent
C = dict(white=(232, 234, 236), navy=(24, 44, 82), teak=(150, 112, 70), sail=(240, 236, 224), glass=(34, 42, 50), red=(150, 34, 28), rust=(168, 78, 48), black=(26, 27, 29), grey=(120, 124, 128), deck=(176, 172, 160), blue=(36, 92, 150), green=(40, 104, 72), orange=(226, 104, 30), yellow=(226, 178, 40), skin=(196, 148, 118), seal=(74, 52, 38), seal2=(104, 76, 54), bird=(238, 238, 236), wing=(92, 98, 108), tip=(28, 28, 32), pelican=(112, 100, 90), head=(222, 206, 160), steel=(150, 154, 158), lime=(150, 190, 60), pink=(200, 60, 100), brick=(120, 48, 40), sea=(20, 110, 130), cream=(222, 210, 180), dark=(56, 60, 66), plank=(122, 102, 80), bill=(226, 160, 50), sailno=(240, 236, 224), c_red=(146, 40, 34), c_blue=(38, 78, 128), c_green=(48, 96, 72), c_grey=(138, 142, 144), c_rust=(164, 82, 50), c_sand=(206, 190, 150), c_white=(214, 216, 214), c_sea=(30, 104, 118), hullno=(232, 234, 236), porthole=(232, 234, 236))
METRES = dict(teak=2.4, plank=2.2, deck=2.6, seal=9, seal2=9, sail=99, sailno=99, rust=99, glass=99, bird=9, wing=9, tip=9, pelican=9, hullno=99, porthole=1.6, **{k: 99 for k in C if k.startswith("c_")})
N = {k: i for i, k in enumerate(C)}
class Shape:
    def __init__(s): s.p = []; s.f = []
    def face(s, pts, col, smooth=0):
        "pts in order; smooth: faces of one number share their normals. A large one is cut into pieces of a few metres"
        q = np.array(pts, float); most = METRES.get(col, 3.6)
        if len(q) == 4:
            a = max(np.linalg.norm(q[1] - q[0]), np.linalg.norm(q[2] - q[3])); b = max(np.linalg.norm(q[3] - q[0]), np.linalg.norm(q[2] - q[1])); n, m = min(40, int(np.ceil(a / most - .2)) or 1), min(40, int(np.ceil(b / most - .2)) or 1)
            if n * m > 1:
                at = lambda u, v: (q[0] * (1 - u) + q[1] * u) * (1 - v) + (q[3] * (1 - u) + q[2] * u) * v
                for i in range(n):
                    for j in range(m): k = len(s.p); s.p.extend(map(tuple, (at(i / n, j / m), at((i + 1) / n, j / m), at((i + 1) / n, (j + 1) / m), at(i / n, (j + 1) / m)))); s.f.append((list(range(k, k + 4)), N[col], smooth))
                return
        i = len(s.p); s.p.extend(map(tuple, pts)); s.f.append((list(range(i, i + len(pts))), N[col], smooth))
    def out(s, pts, mid, col, smooth=0):
        q = np.array(pts, float); n = sum(np.cross(q[k] - q[0], q[k + 1] - q[0]) for k in range(1, len(q) - 1)); s.face(q if n @ (q.mean(0) - mid) >= 0 else q[::-1], col, smooth)
    def box(s, at, size, col, top=1., lean=0., up=None):
        "at: middle of the foot; size: whole; top: how much is left of it above; lean: the top goes ahead"
        x, y, z = at; w, h, l = np.array(size) / [2, 1, 2]; P = lambda a, b, c: (x + a * w * (top if b else 1), y + b * h, z + c * l * (top if b else 1) + b * lean); m = np.array([x, y + h / 2, z + lean / 2])
        for q, k in [([(-1, 0, -1), (1, 0, -1), (1, 1, -1), (-1, 1, -1)], col), ([(-1, 0, 1), (1, 0, 1), (1, 1, 1), (-1, 1, 1)], col), ([(-1, 0, -1), (-1, 0, 1), (-1, 1, 1), (-1, 1, -1)], col), ([(1, 0, -1), (1, 0, 1), (1, 1, 1), (1, 1, -1)], col), ([(-1, 1, -1), (1, 1, -1), (1, 1, 1), (-1, 1, 1)], up or col), ([(-1, 0, -1), (1, 0, -1), (1, 0, 1), (-1, 0, 1)], col)]: s.out([P(*c) for c in q], m, k)
    def loft(s, rings, cols, caps=(1, 1), smooth=0):
        "rings of as many points each; cols: one colour for each strip along, or one for all"
        rings = [np.array(r, float) for r in rings]; n = len(rings[0]); mids = [r.mean(0) for r in rings]; g = s.group = getattr(s, "group", 0) + 1
        for a, b, ma, mb in zip(rings, rings[1:], mids, mids[1:]):
            for k in range(n): s.out([a[k], a[(k + 1) % n], b[(k + 1) % n], b[k]], (ma + mb) / 2, cols if isinstance(cols, str) else cols[k], (g * 100 + (k if smooth == 2 else 0)) * bool(smooth))
        for r, m, o, c in ((rings[0], mids[0], mids[1], caps[0]), (rings[-1], mids[-1], mids[-2], caps[1])):
            if c: s.out(r, o, cols if isinstance(cols, str) else cols[0])
    def tube(s, a, b, r, col, n=6, r2=None):
        a, b = np.array(a, float), np.array(b, float); d = (b - a) / np.linalg.norm(b - a); x = np.cross(d, [0, 1, 0] if abs(d[1]) < .9 else [1, 0, 0]); x /= np.linalg.norm(x); y = np.cross(d, x); t = np.arange(n) * 2 * np.pi / n
        s.loft([[a + r * (x * np.cos(k) + y * np.sin(k)) for k in t], [b + (r if r2 is None else r2) * (x * np.cos(k) + y * np.sin(k)) for k in t]], col, smooth=1)
    def body(s, line, col, n=10, smooth=1, flat=1.):
        "a round body along points (x, y, z, radius)"
        t = np.arange(n) * 2 * np.pi / n; L = np.array(line, float); R = []
        for k, q in enumerate(L):
            d = L[min(k + 1, len(L) - 1), :3] - L[max(k - 1, 0), :3]; d /= np.linalg.norm(d); x = np.cross([0, 1, 0], d); x = x / np.linalg.norm(x) if np.linalg.norm(x) > .1 else np.array([1., 0, 0]); y = np.cross(d, x); R.append([q[:3] + q[3] * (x * np.cos(a) + y * np.sin(a) * flat) for a in t])
        s.loft(R, col, smooth=smooth)
    def sheet(s, pts, col, thick=.02):
        q = np.array(pts, float); s.face(q, col); n = np.cross(q[1] - q[0], q[2] - q[0]); s.face(q[::-1] - n / np.linalg.norm(n) * thick, col)
    def hull(s, L, B, H, D, side, low, deck, bow=.35, stern=.85, sheer=.25, rail=0.):
        "a hull: length, beam, height of its side, depth. bow: from where it gets narrower"
        R = []
        for t in np.linspace(-1, 1, 15):
            w = B / 2 * (1 - max(0, (t - (1 - 2 * bow)) / (2 * bow)) ** 2.1) * (stern + (1 - stern) * min(1, (t + 1) * 1.6)); w = max(w, .015 * B); h = H * (1 + sheer * max(0, t) ** 2); d = D * (1 - .75 * max(0, t) ** 3) * (.55 + .45 * min(1, (t + 1) * 2)); z = t * L / 2
            R.append([(-w, h, z + h * .25 * max(0, t)), (-w * .98, H * .12, z), (-w * .72, -d * .7, z - d * .3 * max(0, t)), (0, -d, z - d * .5 * max(0, t)), (w * .72, -d * .7, z - d * .3 * max(0, t)), (w * .98, H * .12, z), (w, h, z + h * .25 * max(0, t))])
        s.loft(R, [side, low, low, low, low, side, deck], smooth=2)
        if rail:
            for a, b in zip(R, R[1:]):
                for k in (0, 6): s.sheet([a[k], b[k], np.add(b[k], (0, rail, 0)), np.add(a[k], (0, rail, 0))], side)
def sails(s, z, foot, mast, back, ahead, col, r=.07, bow=None):
    "mast at z from the height foot, main sail back metres, fore sail to ahead"
    s.tube((0, 0, z), (0, mast, z), r, "steel", 6, r * .6); s.tube((0, foot, z), (.25, foot, z - back), r * .8, "steel", 5); b = lambda f, h: (.30 * np.sin(np.pi * min(1, f)) * back / 4 * (1 - h * .6) + .25 * f, foot + .15 + (mast - foot - .5) * h, z - r - back * f * (1 - h ** 1.25))
    for i in range(7):
        for j in range(4): s.sheet([b(j / 4, i / 7), b((j + 1) / 4, i / 7), b((j + 1) / 4, (i + 1) / 7), b(j / 4, (i + 1) / 7)], "sailno" if col == "sail" and (i, j) == (3, 1) else col)
    if ahead:
        top = np.array([0, mast * .86, z + r]); tack = np.array([0, bow or foot * .6, ahead]); clew = np.array([.5, foot * .9, z + .3]); g = lambda f, h: (tack + (top - tack) * h) * (1 - f) + (clew + (top - clew) * h) * f + [np.sin(np.pi * f) * (1 - h) * .45, 0, 0]
        for i in range(6):
            for j in range(3): s.sheet([g(j / 3, i / 6), g((j + 1) / 3, i / 6), g((j + 1) / 3, (i + 1) / 6), g(j / 3, (i + 1) / 6)], col)
def person(s, x, y, z, shirt, lean=0., sit=0.):
    s.body([(x, y, z - .05, .13), (x, y + .25, z + lean * .4, .17), (x, y + .5, z + lean, .18), (x, y + .6, z + lean * 1.1, .07)], shirt, 8); s.body([(x, y + .6, z + lean * 1.1, .05), (x, y + .68, z + lean * 1.2, .1), (x, y + .78, z + lean * 1.2, .105), (x, y + .87, z + lean * 1.2, .05)], "skin", 8)
    for k in (-1, 1): s.tube((x + .1 * k, y, z), (x + .2 * k, y - .1, z + .35 + sit), .08, "dark", 6, .06); s.tube((x + .2 * k, y - .1, z + .35 + sit), (x + .2 * k, y - .5, z + .2 + sit), .06, "dark", 6, .05)
def sloop():
    s = Shape(); s.hull(14, 4, 1.25, .8, "white", "navy", "teak", .55, .8); s.box((0, 1.25, .6), (2.2, .65, 5), "white", .85); s.box((0, 1.45, .4), (2.28, .28, 3.6), "glass", .93); s.box((0, 1.0, -4.3), (2, .45, 2.6), "deck"); sails(s, 1.2, 2.5, 19, 6.3, 6.9, "sail", .09, 1.7); s.tube((0, -.7, -.2), (0, -2.2, -.3), .35, "navy"); person(s, .5, 1.75, -4.6, "red"); person(s, -.6, 1.75, -3.8, "navy"); return s
def schooner():
    s = Shape(); s.hull(25, 5.6, 1.7, 1.4, "black", "red", "teak", .5, .75, .35, .35); s.box((0, 1.7, -4.5), (2.6, .9, 4), "cream", .9); s.box((0, 1.7, 2.2), (2.2, .7, 3), "cream", .9); s.tube((0, 2.2, 11.5), (0, 3.2, 17), .13, "teak", 6, .07); sails(s, -3, 3.4, 23, 8.5, 0, "rust", .15); sails(s, 5, 3.3, 21, 6.6, 16.6, "rust", .15, 3.2)
    for k, c in ((-9, "navy"), (-8, "white"), (1, "green")): person(s, .9 * (-1) ** k, 2.25, k, c)
    return s
def cruiser():
    s = Shape(); s.hull(8.4, 2.8, 1.1, .5, "white", "blue", "deck", .5, .95, .3); s.box((0, 1.1, .9), (2.1, .55, 3.2), "white", .8, .1); s.box((0, 1.6, .2), (1.8, .65, 1.7), "glass", .75, -.15); s.box((0, 2.22, .0), (1.6, .07, 1.9), "white"); s.box((0, 1.0, -2.6), (2, .5, .7), "navy"); s.box((0, .5, -4.45), (.55, .95, .5), "black", .8); s.tube((0, 2.25, -.5), (0, 3.2, -.7), .03, "steel"); person(s, .4, 1.65, -1.2, "orange"); return s
def jetski():
    s = Shape(); s.hull(3.3, 1.2, .45, .25, "lime", "black", "dark", .55, .9, .5); s.box((0, .45, -.45), (.5, .42, 1.5), "black", .8); s.box((0, .45, .75), (.72, .45, 1.1), "lime", .55, -.15); s.tube((-.42, 1.08, .3), (.42, 1.08, .3), .03, "black"); person(s, 0, .95, -.35, "orange", .22)
    for k in (-1, 1): s.tube((.2 * k, 1.42, -.15), (.36 * k, 1.1, .28), .055, "skin", 6, .04)
    return s
def ferry():
    s = Shape()
    for k in (-1, 1): h = Shape(); h.hull(41, 2.7, 1.9, 1.2, "navy", "navy", "navy", .4, 1., .2); i = len(s.p); s.p += [(x + 4 * k, y, z) for x, y, z in h.p]; s.f += [([i + j for j in f], c, 0) for f, c, _ in h.f]
    s.box((0, 1.7, -1), (11, .8, 38), "white", up="deck"); s.box((0, 2.5, -1.5), (10, 2.6, 32), "white", up="deck"); s.box((0, 5.1, -3.5), (9.4, 2.5, 24), "white", up="white"); s.box((0, 7.6, 5), (6.4, 2.1, 4.6), "white", .86, -.3); s.box((0, 8.2, 5), (6.42, 1., 4.64), "glass", .93, -.1); s.box((0, 2.0, -1), (11.1, .35, 38.1), "blue")
    for y, z0, z1, w in ((3.3, -16, 13, 10.06), (5.8, -14, 7.5, 9.46)):
        for z in np.arange(z0, z1, 2.2): s.box((0, y, z), (w, 1.15, 1.7), "glass")
    s.box((0, 3.3, 14.55), (8, 1.1, .1), "glass"); s.tube((0, 9.6, 4), (0, 13, 3.4), .1, "steel")
    for k in (-1, 1): s.box((3.2 * k, 7.6, -11), (1.3, 1.9, 2.6), "blue", .85)
    [s.box((0, 2.0, z), (11.14, .45, .5), "porthole") for z in np.arange(-15, 15, 5)]; s.box((1.5, 9.7, 4.2), (1.6, .2, .3), "steel"); return s
def tug():
    s = Shape(); s.hull(27, 9.6, 2.1, 2, "black", "red", "brick", .4, .9, .7, .6); s.box((0, 2.1, 2.5), (6.4, 2.6, 9), "cream", .96, up="deck"); s.box((0, 4.7, 3.6), (4.6, 2.5, 4.4), "cream", .92); s.box((0, 5.5, 3.6), (4.62, 1.05, 4.44), "glass", .97); s.box((0, 7.2, 3.6), (5, .2, 4.9), "brick"); s.tube((0, 7.3, 3), (0, 12, 2.6), .12, "steel"); s.box((0, 2.1, -6), (2.4, 1.5, 2), "grey")
    for k in (-1, 1): s.tube((2.1 * k, 4.6, -.5), (2.1 * k, 8.2, -.9), .48, "black", 10)
    for t in np.linspace(-.8, .55, 9):
        for k in (-1, 1): s.tube((4.75 * k * (1 - max(0, t - .2) ** 2), 1.0, t * 13.5 - .5), (4.75 * k * (1 - max(0, t - .1) ** 2), 1.0, t * 13.5 + .5), .42, "dark", 8)
    return s
def ship():
    s = Shape(); s.hull(180, 27, 13, 6, "navy", "red", "brick", .2, .85, .25); r = np.random.default_rng(4); cols = [k for k in C if k.startswith("c_")]
    for row, z in enumerate(np.linspace(-46, 66, 9)):
        tall = int(r.integers(3, 6)); across = 10 if z < 50 else 7
        for a in range(across):
            for t in range(tall):
                if t < tall - 1 and 0 < a < across - 1: continue
                if t == tall - 1 and r.random() < .18: continue
                s.box(((a - (across - 1) / 2) * 2.55, 13.3 + t * 2.62, z), (2.44, 2.59, 12.2), cols[int(r.integers(len(cols)))])
    s.box((0, 13, -66), (24, 20, 13), "white", up="deck"); s.box((0, 33, -65), (29, 3.4, 8), "white"); s.box((0, 34, -65), (29.1, 1.3, 8.1), "glass"); s.box((0, 13, -79), (9, 25, 7), "navy", .9); s.tube((0, 36, -65), (0, 47, -65), .4, "steel"); s.tube((0, 15, 80), (0, 30, 80), .35, "steel")
    for y in (17, 21, 25, 29):
        for x in np.linspace(-10, 10, 9): s.box((x, y, -59.45), (1.2, 1., .15), "glass")
    return s
def lion(s, x, y, z, turn, size=1., up=1., col="seal"):
    "a sea lion that lies with its head up"
    c, q = np.cos(turn), np.sin(turn); P = lambda a, b, d, r: (x + (a * c + d * q) * size, y + b * size, z + (d * c - a * q) * size, r * size)
    s.body([P(0, .1, -1.15, .05), P(0, .16, -.9, .13), P(0, .27, -.4, .26), P(0, .36, .15, .33), P(0, .5 + .1 * up, .55, .27), P(0, .72 + .25 * up, .78, .18), P(0, .88 + .35 * up, .92, .135), P(0, .93 + .37 * up, 1.06, .1), P(0, .92 + .36 * up, 1.17, .05)], col, 10)
    for k in (-1, 1): a, b = P(.22 * k, .3, .35, 0)[:3], P(.62 * k, .04, .15, 0)[:3]; s.tube(a, b, .1 * size, col, 5, .05 * size); a, b = P(.05 * k, .1, -1.1, 0)[:3], P(.25 * k, .05, -1.42, 0)[:3]; s.tube(a, b, .06 * size, col, 5, .04 * size)
def lions():
    "a float like those at Pier 39"
    s = Shape()
    for k in range(3): s.box((0, -.15, -3.4 + 3.4 * k), (4.2, .6, 3.2), "plank")
    for x in (-1.6, 0, 1.6): s.box((x, -.45, 0), (.5, .5, 9.6), "dark")
    r = np.random.default_rng(9)
    for k, (x, z) in enumerate([(-1.1, -3.9), (.9, -3.4), (-.3, -2.2), (1.2, -.9), (-1.2, -.3), (.2, .6), (-1.1, 2.), (1.1, 2.1), (0, 3.6)]): lion(s, x, .45, z, r.random() * 6.28, .8 + .45 * r.random(), r.random(), "seal" if k % 3 else "seal2")
    return s
def swimmer():
    s = Shape(); s.body([(0, -.35, -1.1, .05), (0, -.28, -.7, .17), (0, -.18, -.1, .28), (0, -.02, .4, .24), (0, .18, .66, .16), (0, .3, .82, .13), (0, .33, .95, .095), (0, .31, 1.06, .045)], "seal", 10); return s
def bird(span, body, back, tip, head, bill, neck):
    "wings are flat; the hands bend down a little"
    s = Shape(); l = span * .22; r = span * .05; s.body([(0, 0, -l, r * .25), (0, 0, -l * .6, r * .75), (0, 0, 0, r), (0, .1 * r, l * .55, r * .8), (0, r * .5, l * .55 + neck * .6, r * .5)], body, 8); s.body([(0, r * .5, l * .5 + neck * .6, r * .45), (0, r * .7, l * .6 + neck, r * .62), (0, r * .65, l * .6 + neck + r * .9, r * .3)], head, 8); s.tube((0, r * .55, l * .6 + neck + r * .7), (0, r * .3, l * .6 + neck + r * (1.9 if tip == "tip" and bill == "bill" else 5)), r * .25, bill, 5, r * .06); s.sheet([(-r * .5, 0, -l * .8), (r * .5, 0, -l * .8), (r * .9, 0, -l * 1.45), (-r * .9, 0, -l * 1.45)], body, .008)
    for k in (-1, 1):
        R = [(r * .5, .0, .30, -.16), (span * .2, .02, .36, -.10), (span * .36, .01, .30, -.06), (span * .5, -.03, .02, -.05)]; w = span * .34
        for (a, y, f, b), (a2, y2, f2, b2), c in zip(R, R[1:], (back, back, tip)):
            q = [(k * a, y * span, f * w), (k * a2, y2 * span, f2 * w), (k * a2, y2 * span, (b2 - .1) * w), (k * a, y * span, (b - .1) * w)]; q = q if k > 0 else q[::-1]; n = np.cross(np.subtract(q[1], q[0]), np.subtract(q[2], q[0])); q = q if n[1] > 0 else q[::-1]; s.face(q, c); s.face(np.array(q)[::-1] - [0, .012, 0], body)
    return s
def gull(): return bird(1.4, "bird", "wing", "tip", "bird", "bill", .05)
def pelican(): return bird(2.1, "pelican", "pelican", "tip", "head", "grey", .16)
def painted(name, colour, n):
    "One tile. Above is the top of a wall, the planks of a deck go up and down"
    r = np.random.default_rng(n + 50); S = SIDE; a = np.ones((S, S)); u, v = np.meshgrid((np.arange(S) + .5) / S, (np.arange(S) + .5) / S); extra = np.zeros((S, S, 3)); cloud = lambda q, e=0: np.asarray(Image.fromarray((r.random((q, e or q)) * 255).astype("u1")).resize((S, S), Image.BICUBIC)) / 255. - .5
    a += .10 * cloud(5) + .05 * cloud(24) + .03 * (r.random((S, S)) - .5)
    if name in ("teak", "plank", "deck", "brick"): k = {"teak": 14, "plank": 7, "deck": 4, "brick": 4}[name]; i = np.floor(u * k).astype(int); a *= 1 + .16 * (r.random(k)[i] - .5); a += .10 * cloud(4, 90); a *= np.where(np.abs(u * k - np.round(u * k)) < (.07 if k > 4 else .03), .38 if k > 4 else .75, 1); a *= np.where((np.abs((v + r.random(k)[i]) % 1 - .5) < .008) & (k > 4), .45, 1)
    elif name in ("sail", "sailno", "rust"): a += .05 * cloud(3) + .035 * np.sin(u * 9 + cloud(4) * 8); a *= np.where(np.abs(v * 3 - np.round(v * 3)) < .018, .80, 1); a *= np.where((np.abs(u - .5) < .008) & (np.floor(v * 40) % 2 == 0), .86, 1)
    elif name.startswith("c_"): a *= .84 + .24 * (np.abs((u * 22) % 1 - .5) * 2 > .45); edge = (np.minimum(u, 1 - u) < .022) | (np.minimum(v, 1 - v) < .05); a = np.where(edge, .72, a); a -= .30 * np.clip(cloud(3, 40) + .08, 0, 1) * (v > .3)
    elif name == "glass": a += (1 - v) * 1.5 + .5 * ((u + v * .6) % .55 < .12); edge = (np.minimum(u, 1 - u) < .045) | (np.minimum(v, 1 - v) < .07); extra[edge] = 120 - np.array(colour)
    elif name in ("seal", "seal2"): a += .5 * cloud(7) + .25 * cloud(50, 16); a *= 1.12 - .3 * v
    elif name in ("bird", "wing", "tip", "pelican", "head"): a *= np.where(np.abs(u * 9 - np.round(u * 9)) < .07, .74, 1); a += .25 * cloud(40, 9)
    elif name not in ("skin", "steel", "lime", "orange", "pink"): # painted metal: joints of the plates, rivets, dirt that runs down
        line = (np.minimum(u, 1 - u) < .010) | (np.minimum(v, 1 - v) < .010); a = np.where(line, a * .80, a); run = np.clip(cloud(2, 34) * 1.5 - .08, 0, 1) * np.clip(1.25 - v, 0, 1); big = name in ("black", "navy", "red", "grey"); a -= (.28 if big else .16) * run; extra += (34 if big else 12) * run[..., None] * np.array([1.5, .5, -.1])
        dots = (np.hypot((u * 16) % 1 - .5, ((v - .03) * S / (S / 16)) % 1 - .5) < .22) & ((v < .06) | (v > .97)); a = np.where(dots, a * .86, a)
    px = Image.fromarray(np.clip(np.array(colour) * a[..., None] + extra, 0, 255).astype("u1")); d = ImageDraw.Draw(px); big = ImageFont.load_default(S // 3)
    if name == "sailno": d.text((S * .5, S * .5), "US 47", (40, 48, 70), big, anchor="mm")
    if name == "hullno": d.text((S * .5, S * .5), "CF 7261", (30, 36, 52), ImageFont.load_default(S // 4), anchor="mm")
    if name == "porthole": d.ellipse((S * .22, S * .22, S * .78, S * .78), (90, 94, 100)); d.ellipse((S * .29, S * .29, S * .71, S * .71), (26, 34, 44))
    return px
out = []; cells = rows = 8; SIDE = 128; sheet = Image.new("RGB", (cells * SIDE, rows * SIDE))
for k, (name, c) in enumerate(C.items()): sheet.paste(painted(name, c, k), (k % cells * SIDE, k // cells * SIDE))
sheet.save(HERE / "sea.png", optimize=True)
for make in (sloop, schooner, cruiser, jetski, ferry, tug, ship, lions, swimmer, gull, pelican):
    s = make(); P = np.array(s.p); soft = {}; flat = []
    for f, c, g in s.f:
        q = P[f]; n = sum(np.cross(q[k] - q[0], q[k + 1] - q[0]) for k in range(1, len(q) - 1)); flat.append(n)
        if g:
            for v in q: soft[(g, *np.round(v, 3))] = soft.get((g, *np.round(v, 3)), 0) + n
    pts = []; tris = []; seen = {}
    for (f, c, g), n in zip(s.f, flat):
        q = P[f]; m = np.abs(n); a, b = (q[:, 0], q[:, 2]) if m[1] > m[0] and m[1] > m[2] else (-q[:, 2] * np.sign(n[0]) if m[0] > m[2] else q[:, 0] * np.sign(n[2]), -q[:, 1]); a, b = ((w - w.min()) / max(np.ptp(w), 1e-6) * .94 + .03 for w in (a, b)); uvs = np.stack(((c % cells + a) / cells, (c // cells + b) / rows), 1); ids = []
        for v, uv in zip(P[f], uvs): m = soft[(g, *np.round(v, 3))] if g else n; m = m / max(np.linalg.norm(m), 1e-9); q = (*np.round(v, 4), *np.round(m, 3), *np.round(uv, 5)); k = seen.setdefault(q, len(pts)); ids.append(k); (pts.append(q) if k == len(pts) else None)
        for k in range(1, len(ids) - 1):
            if len({ids[0], ids[k], ids[k + 1]}) == 3: tris += [ids[0], ids[k], ids[k + 1]]
    print(f"{make.__name__:9} {len(pts):5} points {len(tris) // 3:5} triangles, from", np.round(P.min(0), 2), "to", np.round(P.max(0), 2)); out.append(struct.pack("<II", len(pts), len(tris)) + b"".join(struct.pack("<8f", *p) for p in pts) + struct.pack(f"<{len(tris)}I", *tris))
(HERE / "sea.bin").write_bytes(struct.pack("<I", len(out)) + b"".join(out))
