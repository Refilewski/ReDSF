"""Draws a page of the game's interface at a frame of its animations (scenes.py has the reader). A slow painter in numpy: it is the pattern the engine's player is measured against."""
import io, struct, sys, zlib
from functools import cached_property
from pathlib import Path
import numpy as np
from PIL import Image
from scenes import Package, GAME, chnk
W, H = 1280, 720  # the interface is laid out for this and enlarged with the screen


class Things:
    """Pictures, flat meshes, fonts and texts, found by their numbers"""
    def __init__(self, g):
        self.g = g; self.pictures, self.fonts, self.said = {}, {}, {}; fonts = object.__new__(Package); fonts.file = GAME / "media/Fonts.fchunk"; fonts.data = fonts.file.read_bytes(); fonts.entries = chnk.read_chunk(open(fonts.file, "rb")).entries
        for p in (g, fonts):
            for t in p.walk("TEXC"):
                k = {e.tag: e for e in t.children or []}
                if "UIDC" in k and "DXTC" in k: self.pictures.setdefault(p.read(k["UIDC"])[:8], (p, k["DXTC"]))
            for f in p.walk("FNTD"): d = p.read(f); self.fonts.setdefault(struct.unpack_from("<I", d, 12)[0], Font(d))
        self.words(GAME / "Locale/English/global.fchunk")
        subs, vertices, indices = {}, {}, {}
        for e in g.walk("SBBH"): d = g.read(e); subs[d[:8]] = (d[16:24], struct.unpack_from("<I", d, 32)[0], d[48:56], *struct.unpack_from("<2I", d, 56))
        for box, head, body, out in (("VXCK", "VXHD", "VXDT", vertices), ("IXCK", "IXHD", "IXDT", indices)):
            for c in g.walk(box): k = {e.tag: e for e in c.children}; d = g.read(k[head]); out[d[:8]] = (struct.unpack_from("<I", d, 12)[0], g.read(k[body]))
        self.meshes = {}
        for m in g.walk("MODL"):
            d = g.read(m)
            for i in range(struct.unpack_from("<I", d)[0]):
                at = 80 + 96 * i; uid = d[at:at + 8]; off = struct.unpack_from("<I", d, at + 12)[0]; s = subs.get(d[struct.unpack_from("<I", d, off + 8)[0]:][:8])
                if not s or s[0] not in vertices: continue
                step, v = vertices[s[0]]
                if step != 24: continue
                ix = np.frombuffer(indices[s[2]][1], "<u2", s[4], 2 * s[3]).astype(int); self.meshes[uid] = np.frombuffer(v, "<f4").reshape(-1, 6)[ix + s[1]].astype(float)
    def words(self, f):
        p = object.__new__(Package); p.data = f.read_bytes(); p.entries = chnk.read_chunk(open(f, "rb")).entries
        for e in walk_all(p.entries):
            k = {c.tag: c for c in e.children or []}
            if {"SLRH", "SLRC", "SLRS"} <= set(k):
                head, codes, pool = (p.read(k[t]) for t in ("SLRH", "SLRC", "SLRS"))
                for i in range(struct.unpack_from("<I", head)[0]): at, n = struct.unpack_from("<2I", codes, 8 * i); self.said.setdefault(n, pool[at:at + 4000].decode("utf-16le", "replace").split("\0")[0])
    def picture(self, uid, cache={}):
        if uid not in cache: p, e = self.pictures.get(uid, (None, None)); cache[uid] = np.asarray(Image.open(io.BytesIO(p.read(e))).convert("RGBA"), float) / 255 if p else None
        return cache[uid]


def walk_all(es):
    for e in es: yield e; yield from walk_all(e.children or [])


class Font:
    def __init__(self, d):
        sheets, n, pairs = struct.unpack_from("<3I", d); self.gap, self.lead, self.tall, self.space, self.tab = struct.unpack_from("<5h", d, 16); self.sheet = d[32:40]; at = 32 + 16 * sheets
        self.glyphs = {q[0]: q[1:] for q in (struct.unpack_from("<5H3hHH", d, at + 20 * i) for i in range(n))}; at += 20 * n; self.pairs = {q[:2]: q[2] for q in (struct.unpack_from("<2Hh", d, at + 6 * i) for i in range(pairs))}
    def line(self, text):
        """(glyph, its place) for every letter, and how long the line is"""
        pen, out, last = 0, [], 0
        for c in map(ord, text):
            if c in (32, 160): pen += self.space
            elif q := self.glyphs.get(c) or self.glyphs.get(95): pen += self.pairs.get((last, c), 0); out.append((q, pen + q[4], q[5])); pen += q[6] + self.gap
            last = c
        return out, max(0, pen - self.gap) if out else pen
    def lay(self, text, scale, wide=None):
        rows = []
        for part in text.replace("\r\n", "\n").split("\n"):
            now = ""
            for word in part.split(" "):
                new = f"{now} {word}" if now else word
                if wide and now and self.line(new)[1] * scale[0] > wide: rows.append(now); now = word
                else: now = new
            rows.append(now)
        rows = [self.line(r) for r in rows]; return rows, max(r[1] for r in rows) * scale[0], (len(rows) * self.tall + (len(rows) - 1) * self.lead) * scale[1]


def turned(a): c, s = np.cos(a), np.sin(a); return np.array([[c, -s], [s, c]])  # a point is a row: p @ turned


class State:
    """Where everything is and what colour it has, with the values of the animations put in"""
    def __init__(self, page, things, values, words={}): self.p, self.t, self.v, self.words, self.done = page, things, values, words, {}
    def of(self, o, k, other): return self.v.get((o.at, k), other)
    def text(self, o):
        w = self.words.get(o.name, o.words or "")
        return self.t.said.get(int(w[3:]), w) if w.startswith("ID:") and w[3:].strip().isdigit() else w
    def font(self, o): s = o.s; n = s.ptr(o.at + 0xC0); return self.t.fonts.get(zlib.crc32(s.text(s.ptr(n + 4)).encode(), 0xFFFFFFFF)) if n is not None else None
    def place(self, o):
        """turn, scale, point for its children; turn and corner for drawing; its size"""
        if o.at in self.done: return self.done[o.at]
        s = o.s; a = o.at; up = self.p.objects.get(o.parent); fl = o.flags; pr, ps, pt, full = np.eye(2), np.ones(2), np.zeros(2), np.zeros(2)
        if up is not None and up.place:
            r, z, t, *_, n = self.place(up); full = n * z
            if fl & 0x40: pr = r
            ps = np.array([z[0] if fl & 0x100 else 1, z[1] if fl & 0x200 else 1]); pt = np.array([t[0] if fl & 1 else 0, t[1] if fl & 2 else 0])
        scale = np.array(o.scale or [1, 1], float); size = np.array(o.size or [0, 0], float); part = o.part and np.array([self.of(o, 2, o.part[0]) * W, self.of(o, 3, o.part[1]) * H]); rows = None
        if o.kind == "CObjectText" and (f := self.font(o)):
            z = s.typed(a + 0xD4, "CSizeBase2D<1>", 2) or [1, 1]; z = [self.of(o, 107, z[0]), self.of(o, 108, z[1])]; rows, *size = f.lay(self.text(o), z, part[0] if part is not None else None); size = np.array(size, float); rows = (f, rows, z)
        elif part is not None:
            if size.all(): scale = part / size
            else: size = part
        scale = np.array([self.of(o, 34, scale[0]), self.of(o, 35, scale[1])]); at = np.array([self.of(o, 0, o.place[6]) * W, self.of(o, 1, o.place[7]) * H])
        for i in (0, 1):  # a place counted from the parent's size
            if fl >> 16 & 1 << i and ps[i]: at[i] = s.f(a + 0x44 + 4 * i) * full[i] / ps[i]
        angle, lean = s.f(a + 0x98, 2); r = turned(self.of(o, 25, angle)) @ pr; z = scale * ps; t = at * ps @ pr + pt; dr, corner = r, t
        if s.b[a + 0x77] and o.anchor: dr = turned(lean).T @ r; corner = t - np.array([self.of(o, 4, o.anchor[6]), self.of(o, 5, o.anchor[7])]) * size * z @ dr
        self.done[a] = out = (r, z, t, dr, corner, rows, size); return out
    def colour(self, o):
        s = o.s; c = s.u(o.at + 0x54); op = s.u(o.at + 0x58); c = np.array([c >> 16 & 255, c >> 8 & 255, c & 255, c >> 24]) / 255; op = int(self.of(o, 57, op))
        for i, k in enumerate((59, 60, 61, 58)): c[i] = min(1, max(0, self.of(o, k, c[i])))
        if s.u(o.at + 0x60): c = s.u(o.at + 0x5C); c = np.array([c >> 16 & 255, c >> 8 & 255, c & 255, c >> 24]) / 255; op = s.u(o.at + 0x60)
        return lambda x: np.clip([x, x + c, x - c, x * c, (x + c) / 2, x * 0 + c][op], 0, 1)


def argb(c): return np.array([c >> 16 & 255, c >> 8 & 255, c & 255, c >> 24]) / 255


class Paper:
    def __init__(self, k, ground): self.k = k; self.px = ground; self.h, self.w = ground.shape[:2]; self.masks = {}
    def triangles(self, points, colours, uv=None, sheet=None, light=False, writes=0, through=0):
        """points n*3 x 2 in the interface's pixels"""
        k = self.k
        for i in range(0, len(points), 3):
            p = points[i:i + 3] * k; lo = np.maximum(np.floor(p.min(0)).astype(int), 0); hi = np.minimum(np.ceil(p.max(0)).astype(int) + 1, [self.w, self.h])
            if (hi <= lo).any(): continue
            m = np.array([p[1] - p[0], p[2] - p[0]]); det = np.linalg.det(m)
            if abs(det) < 1e-9: continue
            y, x = np.mgrid[lo[1]:hi[1], lo[0]:hi[0]] + .5; q = np.stack([x - p[0, 0], y - p[0, 1]], -1) @ np.linalg.inv(m); w = np.stack([1 - q.sum(-1), q[..., 0], q[..., 1]], -1); inside = (w >= -1e-9).all(-1)
            if not inside.any(): continue
            c = w @ colours[i:i + 3]
            if sheet is not None:
                t = w @ uv[i:i + 3] * [sheet.shape[1], sheet.shape[0]] - .5; a = np.floor(t).astype(int); f = t - a; X = lambda d: np.clip(a[..., 0] + d, 0, sheet.shape[1] - 1); Y = lambda d: np.clip(a[..., 1] + d, 0, sheet.shape[0] - 1)
                c = c * (sheet[Y(0), X(0)] * ((1 - f[..., 0]) * (1 - f[..., 1]))[..., None] + sheet[Y(0), X(1)] * (f[..., 0] * (1 - f[..., 1]))[..., None] + sheet[Y(1), X(0)] * ((1 - f[..., 0]) * f[..., 1])[..., None] + sheet[Y(1), X(1)] * (f[..., 0] * f[..., 1])[..., None])
            box = np.s_[lo[1]:hi[1], lo[0]:hi[0]]; c = np.clip(c, 0, 1)
            if writes: m = self.masks.setdefault(writes, np.zeros((self.h, self.w), bool)); m[box] |= inside & (c[..., 3] > 0 if sheet is None else self.last_alpha(sheet, uv[i:i + 3], w) > .5); continue
            if through: inside = inside & self.masks.get(through, np.zeros((self.h, self.w), bool))[box]
            a = (c[..., 3] * inside)[..., None]; self.px[box] = self.px[box] + c[..., :3] * a if light else self.px[box] * (1 - a) + c[..., :3] * a
    def last_alpha(self, sheet, uv, w): t = np.clip((w @ uv * [sheet.shape[1], sheet.shape[0]]).astype(int), 0, [sheet.shape[1] - 1, sheet.shape[0] - 1]); return sheet[t[..., 1], t[..., 0], 3]


QUAD = [0, 1, 2, 1, 3, 2]
def paint(page, things, values, members, paper, words={}):
    """members: only these objects are drawn (None: all). Gives back what could not be drawn"""
    st = State(page, things, values, words); left = []
    for o, writes, through in page.order:
        if o.kind == "CObjectEmpty2D" or (members is not None and o.at not in members and not writes): continue
        if o.kind not in ("CObjectSprite", "CObjectMesh2D", "CObjectText") or o.res is None: left.append(o.name); continue
        r, z, t, dr, corner, rows, size = st.place(o); put = lambda p: np.asarray(p, float) * z @ dr + corner; tint = st.colour(o); s = o.s
        if o.kind == "CObjectSprite":
            uid = o.picture; sheet = things.picture(uid) if uid else None
            if uid and sheet is None: left.append(o.name); continue
            uv = np.array(s.f(o.res + 0x30, 8)).reshape(4, 2); c = np.array([argb(s.u(o.res + 0x50 + 4 * i)) for i in range(4)]); c = c if writes else tint(c)
            paper.triangles(put([[0, 0], [size[0], 0], [0, size[1]], size])[QUAD], c[QUAD], uv[QUAD], sheet, s.u(o.at + 0x6C) == 0, writes, through)
        elif o.kind == "CObjectMesh2D":
            q = s.ptr(o.res + 0x10); v = things.meshes.get(s.b[q + 8:q + 16]) if q else None
            if v is None: left.append(o.name); continue
            lo, hi = v[:, :2].min(0), v[:, :2].max(0); xy = (v[:, :2] - lo) / np.maximum(hi - lo, 1e-9); xy[:, 1] = 1 - xy[:, 1]; paper.triangles(put(xy * size), tint(v[:, 2:]), writes=writes, through=through)
        elif rows:
            f, lines, k = rows; sheet = things.picture(f.sheet); c = np.tile(tint(argb(s.u(o.at + 0xC4))), (6, 1)); side = {1: .5, 2: 1}.get(s.u(o.at + 0xC8), 0); full = np.array(sheet.shape[1::-1])
            for i, (glyphs, long) in enumerate(lines):
                for (x, y, gw, gh, *_), px, py in glyphs:
                    a = np.array([px * k[0] + (size[0] - long * k[0]) * side, (i * (f.tall + f.lead) + py) * k[1]]); b = np.array([gw * k[0], gh * k[1]]); u = np.array([x, y]); g = np.array([gw, gh]); box = np.array([[0, 0], [1, 0], [0, 1], [1, 1]])
                    paper.triangles(put(a + box * b)[QUAD], c, ((u + box * g) / full)[QUAD], sheet, through=through)
        else: left.append(o.name)
    return left


def run(g, page, rest, out, words={}):
    things = Things(g); wanted = []
    for n in rest[0].split("+") if rest else []: n, _, still = n.partition("@"); wanted.append((next((q for q in page.scenes if q.name == n), None) or sys.exit(f"no scene {n}"), float(still) if still else None))  # name@frame: this one stands still
    last = max((s.last for s, still in wanted if still is None), default=0)
    frames = [float(rest[1])] if len(rest) > 1 else [last * i / 7 for i in range(8)] if wanted and last else [0.]; pictures = []
    for f in frames:
        values, members = {}, set() if wanted else None
        for s, still in wanted: members |= set(s.members); values |= {k: c(min(f, s.last) if still is None else still) for k, c in s.tracks.items()}
        k = 1 if len(frames) == 1 else .5; paper = Paper(k, np.full((int(H * k), int(W * k), 3), .3)); left = paint(page, things, values, members, paper, words); pictures.append(Image.fromarray((np.clip(paper.px, 0, 1) * 255 + .5).astype(np.uint8)))
    w, h = pictures[0].size; n = 2 if len(pictures) > 1 else 1; sheet = Image.new("RGB", (w * n, h * -(-len(pictures) // n)))
    for i, p in enumerate(pictures): sheet.paste(p, (i % n * w, i // n * h))
    to = Path(out) if out else Path(__file__).parent / "out/scene.png"; to.parent.mkdir(exist_ok=True, parents=True); sheet.save(to); print(to, "frames", *(f"{f:g}" for f in frames), "| not drawn:", ", ".join(sorted(set(left))[:20]) or "nothing")
