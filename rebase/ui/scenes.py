"""The game's own interface: pages, objects and animations of media/GUI_*.fchunk (docs/FORMATS.md, "Interface").

    python scenes.py pages SinglePlayer [word]          every page: how many objects and scenes
    python scenes.py tree SinglePlayer PAGE             its objects, one under another, with place, size and colour
    python scenes.py scenes SinglePlayer PAGE           its animations: length and what they move
    python scenes.py draw SinglePlayer PAGE [SCENE+SCENE@FRAME [FRAME]] -o out.png     without FRAME: eight moments of the animation

The package is only read. Pictures of it are the game's: they stay out of the repository (rebase/ui/out).
The layout of the records was described by the makers of MenusMaster (no licence: facts only, none of their code); every fact used here was checked on the files.
"""
import argparse, math, struct, sys
from functools import cached_property
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
from paths import GAME
from dsfworld.formats import chnk

# What a track moves
CHANNELS = {0: "x", 1: "y", 2: "w", 3: "h", 4: "anchor x", 5: "anchor y", 25: "turn", 34: "scale x", 35: "scale y", 37: "resource", 38: "font", 57: "blend", 58: "alpha", 59: "red", 60: "green", 61: "blue", 62: "drawn"}


# 171 is GUI_SplitScreen: its texts end 8 bytes earlier, all that is read here lies in the same places
VERSIONS = 171, 173


class Sdf:
    """One block SDF4: records that point at each other. A pointer counts from the beginning of the block's body; a table behind the body says where pointers are, another one which record is of which class"""
    def __init__(self, data):
        assert data[:4] == b"SDF4" and struct.unpack_from("<I", data, 4)[0] in VERSIONS, "not a block of the interface"
        size = struct.unpack_from("<I", data, 16)[0]; self.b = b = data[20:20 + size]; end = 20 + size
        _, pointers, records, classes, _ = struct.unpack_from("<5I", data, end); at = end + 20
        self.slots = set(struct.unpack_from(f"<{pointers}I", data, at)); at += 4 * pointers
        records = struct.unpack_from(f"<{records}I", data, at); at += 4 * len(records)
        names = [data[at + 64 * i:at + 64 * i + 64].split(b"\0")[0].decode().removeprefix("MmDk::") for i in range(classes)]
        self.kind = {r: names[self.u(r)] for r in records}
        self.root = self.ptr(struct.unpack_from("<I", data, at + 64 * classes)[0])
        assert self.kind.get(self.root) == "CMenu", "no menu"
    def u(self, a): return struct.unpack_from("<I", self.b, a)[0]
    def f(self, a, n=1): v = struct.unpack_from(f"<{n}f", self.b, a); return v if n > 1 else v[0]
    def ptr(self, a): return self.u(a) if a in self.slots else None
    def text(self, a): return "" if a is None else self.b[a:self.b.index(b"\0", a)].decode("cp1252")
    def chain(self, a, step):
        """A list in which every record points at the next one"""
        while a is not None: yield a; a = self.ptr(a + step)
    def typed(self, a, kind, n):
        q = self.ptr(a); return list(self.f(q + 4, n)) if q is not None and self.kind.get(q) == kind else None
    def resource(self, a):
        q = self.ptr(a); return self.ptr(q + 0x1C) if q is not None and self.kind.get(q) == "IResNode" else None
    @cached_property
    def pages(self):
        n, a = self.u(self.root + 0x1B0), self.ptr(self.root + 0x1B4); pages = [Page(self, self.ptr(a + 4 * i)) for i in range(n)]; by = {p.at: p for p in pages}
        for r, k in self.kind.items():
            if k.startswith("CObject") and "::" not in k and (p := by.get(self.ptr(r + 0x10))): p.objects[r] = Object(self, r, k)
        return pages


class Object:
    def __init__(self, s, at, kind):
        self.s, self.at, self.kind = s, at, kind; self.name = s.text(s.ptr(at + 4)); self.parent = s.ptr(at + 0x3C); self.flags = s.u(at + 0x40); self.masks = s.u(at + 0x20) >> 24; self.state = s.u(at + 0x14); self.on = s.u(at + 0x20) & 255
        self.flat = kind in ("CObjectSprite", "CObjectText", "CObjectMesh2D", "CObjectEmpty2D", "CObjectZone3D")
        self.place = s.typed(at + 0x7C, "CMatrix2D", 8) if self.flat else None; self.anchor = s.typed(at + 0x80, "CMatrix2D", 8) if self.flat else None; self.scale = s.typed(at + 0x94, "CSizeBase2D<1>", 2) if self.flat else None
        self.size = s.typed(at + (0xD0 if kind == "CObjectText" else 0xC0), "CSizeBase2D<0>", 2) if kind in ("CObjectSprite", "CObjectText", "CObjectMesh2D") else None
        self.part = s.typed(at + 0xB0, "CSizeBase2D<0>", 2) if self.size and s.u(at + 0xAC) else None  # its size in parts of the screen
        self.res = s.resource(at + 0xBC) if self.size else None
    @property
    def words(self):
        r = self.res; s = self.s
        if self.kind != "CObjectText" or r is None or (q := s.ptr(r + 0x34)) is None: return None
        if s.u(r + 0x2C) == 1: e = q; e = next(i for i in range(q, len(s.b), 2) if s.b[i:i + 2] == b"\0\0"); return s.b[q:e].decode("utf-16le")
        return s.text(q)
    @property
    def picture(self):
        if self.kind != "CObjectSprite" or self.res is None: return None
        image = self.s.resource(self.res + 0x2C); q = image is not None and self.s.ptr(image + 0x10); return self.s.b[q:q + 8] if q else None


class Page:
    def __init__(self, s, at): self.s, self.at, self.name, self.objects = s, at, s.text(s.ptr(at)), {}; self.behind, self.before = (s.text(s.ptr(at + k)) for k in (0x40, 0x48))
    @cached_property
    def scenes(self):
        s = self.s; q = s.ptr(self.at + 0xC4); return [Scene(s, a) for a in s.chain(s.ptr(q + 12), 0x28)] if q is not None else []
    @cached_property
    def order(self):
        """What is drawn after what: (object, mask it writes, mask it is seen through)"""
        s = self.s; out = []; top = s.ptr(self.at + 0xAC)
        def add(o, writes=0):
            o = self.objects.get(o)
            if o is None: return
            if o.kind == "CObjectZone3D":
                if s.ptr(o.at + 0xE8) is not None: return  # a camera of its own: 3D, not here yet
                mode = s.u(o.at + 0x118)
                for slot in ((0xE0, 0xE4) if o.state & 0x400 else (0xD8, 0xDC)):
                    for n in s.chain(s.ptr(s.ptr(s.ptr(o.at + slot) + 8) + 4), 4): add(s.ptr(n + 8), 1 << mode - 3 if 3 <= mode <= 10 else 0)
            else: out.append((o, writes, 0 if writes or not o.masks else 1 << o.masks.bit_length() - 1))
        for group in s.chain(s.ptr(top + 4), 12):
            if s.text(s.ptr(group)) == "D":
                for sub in s.chain(s.ptr(group + 8), 24):
                    for n in s.chain(s.ptr(sub + 4), 4): add(s.ptr(n + 8))
        return out


class Scene:
    """An animation. tracks: (object, channel) -> what it is at a frame"""
    def __init__(self, s, at):
        self.at, self.name, self.first, self.last = at, s.text(s.ptr(at)), *s.f(at + 0x4C, 2); self.members, self.tracks, self.names, self.other = [], {}, {}, 0
        for m in s.chain(s.ptr(at + 0x40), 12):
            o = s.ptr(m + 4); self.members.append(o)
            for t in s.chain(s.ptr(m + 8), 20):
                k = s.u(t + 12); moves, fixed = s.ptr(t + 4), s.ptr(t + 8); c = None
                if moves is None and fixed is not None and s.u(t + 16) in (5, 6): c = Curve([(0., s.f(fixed) if s.u(t + 16) == 6 else s.u(fixed), 3, (0,) * 4)])
                elif moves is not None and s.kind.get(moves) in ("CChannelAnimatorSingleValue", "CChannelAnimatorInt"):
                    whole = s.kind[moves].endswith("Int"); e = s.ptr(s.ptr(moves + 0x14) + 12)
                    c = Curve([(s.f(q + 12), s.u(q + 24) if whole else s.f(q + 24), s.u(q + 20), (0,) * 4 if whole else s.f(q + 28, 4)) for q in s.chain(s.ptr(e + 4), 4)], s.u(e + 16), s.u(e + 20)); assert len(c.keys) == s.u(e + 12), "keys"
                if c: self.tracks[o, k] = c
                elif moves is None and fixed is not None and s.u(t + 16) == 7 and k in (37, 38):
                    self.names[o, k] = s.text(fixed)  # IResNode name, not necessarily the object name
                else: self.other += 1


class Curve:
    """Keys: frame, value, shape (0 tension, 1 Hermite, 2 straight, 3 step, 4 Bezier) and four numbers of the shape. before, after: what it does outside (1 stays, 2 again, 3 to and fro, 4 again and further)"""
    def __init__(self, keys, before=1, after=1): self.keys, self.before, self.after = keys, before, after
    def slope(self, i, out):
        """How it leaves key i, or how it comes to key i + 1, times the frames between them"""
        k = self.keys; a, b = k[i], k[i + 1]; own = a if out else b; far = (k[i - 1] if i else None) if out else (k[i + 2] if i + 2 < len(k) else None); p, q, r, w = own[3]; d, dt = b[1] - a[1], b[0] - a[0]
        part = dt / abs(b[0] - far[0] if out else far[0] - a[0]) if far else 1.; side = (a[1] - far[1] if out else far[1] - b[1]) if far else 0.
        if own[2] == 0:
            near, away = (1 - p) * (1 - q) * (1 - r if out else 1 + r), (1 - p) * (1 + q) * (1 + r if out else 1 - r)
            return part * (near * d + away * side) if far else near * d
        if own[2] == 1: return (q if out else p) * part
        if own[2] == 2: return part * (side + d) if far else d
        if own[2] == 4: x, y = (r, w) if out else (p, q); return dt * y * (1 / x if abs(x) > 1e-5 else 1e5)
        return 0.
    def __call__(self, f):
        k = self.keys; a, b = k[0], k[-1]; more = 0.
        if len(k) == 1: return a[1]
        if not a[0] <= f <= b[0]:
            early = f < a[0]; how = self.before if early else self.after; long = b[0] - a[0]
            if how in (2, 3, 4):
                n = math.floor((f - a[0]) / long); f -= n * long
                if how == 3 and n % 2: f = a[0] + b[0] - f
                if how == 4: more = n * (b[1] - a[1])
            elif how == 0: return 0.
            elif how == 5: return a[1] + (f - a[0]) * self.slope(0, True) / (k[1][0] - a[0]) if early else b[1] + (f - b[0]) * self.slope(len(k) - 2, False) / (b[0] - k[-2][0])
            else: return a[1] if early else b[1]
        i = max(i for i in range(len(k)) if k[i][0] <= f); a = k[i]
        if f == a[0] or i + 1 == len(k): return a[1] + more
        b = k[i + 1]; dt = b[0] - a[0]; u = (f - a[0]) / dt; d = b[1] - a[1]
        if b[2] == 3: return a[1] + more
        if b[2] == 2: return a[1] + u * d + more
        if b[2] == 4:
            x1, y1 = (a[3][2], a[3][3]) if a[2] == 4 else (dt / 3, a[3][1] * dt / 3); xs = a[0], a[0] + x1, b[0] + b[3][0], b[0]; ys = a[1], a[1] + y1, b[1] + b[3][1], b[1]
            at = lambda p, u: p[0] * (1 - u) ** 3 + 3 * p[1] * (1 - u) ** 2 * u + 3 * p[2] * (1 - u) * u * u + p[3] * u ** 3; lo, hi = 0., 1.
            for _ in range(40): u = (lo + hi) / 2; lo, hi = (u, hi) if at(xs, u) < f else (lo, u)
            return at(ys, u) + more
        u2, u3 = u * u, u ** 3; return (2 * u3 - 3 * u2 + 1) * a[1] + (3 * u2 - 2 * u3) * b[1] + (u3 - 2 * u2 + u) * self.slope(i, True) + (u3 - u2) * self.slope(i, False) + more


class Package:
    def __init__(self, name):
        self.file = GAME / f"media/GUI_{name}.fchunk"; self.data = self.file.read_bytes(); self.entries = chnk.read_chunk(open(self.file, "rb")).entries
        self.blocks = {e.name or str(e.offset): Sdf(self.read(e)) for e in self.walk("SDFD") if self.read(e)[4] in VERSIONS}
    def read(self, e): return self.data[e.offset:e.offset + e.size]
    def walk(self, tag, entries=None):
        for e in self.entries if entries is None else entries:
            if e.tag == tag: yield e
            yield from self.walk(tag, e.children or [])
    @property
    def pages(self): return [p for b in self.blocks.values() for p in b.pages]
    def page(self, name): return next((p for p in self.pages if p.name.lower() == name.lower()), None) or sys.exit(f"no page {name}")


def main():
    a = argparse.ArgumentParser(); a.add_argument("what", choices=["pages", "tree", "scenes", "draw"]); a.add_argument("package"); a.add_argument("rest", nargs="*"); a.add_argument("-o", default=""); a.add_argument("--say", action="append", default=[], help="object=text"); a = a.parse_args(); g = Package(a.package)
    if a.what == "pages":
        for n, b in g.blocks.items():
            print(f"{n}: {len(b.pages)} pages")
            for p in b.pages:
                if not a.rest or a.rest[0].lower() in p.name.lower(): print(f"  {p.name}: {len(p.objects)} objects, {len(p.scenes)} scenes" + (f", behind it {p.behind}" if p.behind else "") + (f", before it {p.before}" if p.before else ""))
        return
    p = g.page(a.rest[0])
    if a.what == "tree":
        kids = {}
        for o in p.objects.values(): kids.setdefault(o.parent, []).append(o)
        def show(o, deep):
            col = f"{o.s.u(o.at + 0x54):08x}/{o.s.u(o.at + 0x58)}" if o.flat else ""; r = lambda v: "-" if v is None else " ".join(f"{x:.3g}" for x in v)
            print("  " * deep + f"{o.name} [{o.kind[7:]}] at {r(o.place and o.place[6:])} anchor {r(o.anchor and o.anchor[6:])} scale {r(o.scale)} size {r(o.size)} part {r(o.part)} {col}" + (f" masks {o.masks:x}" if o.masks else "") + (f" {o.words!r}" if o.words is not None else "") + (f" picture {o.picture.hex()}" if o.picture else ""))
            for k in kids.get(o.at, []): show(k, deep + 1)
        for o in kids.get(None, []): show(o, 0)
    elif a.what == "scenes":
        for s in p.scenes:
            print(f"{s.name}: frames {s.first:g} to {s.last:g}, {len(s.members)} objects, {len(s.tracks)} tracks, {len(s.names)} fixed names" + (f", {s.other} not read" if s.other else ""))
            if len(a.rest) > 1 and a.rest[1] == s.name:
                for (o, k), name in s.names.items(): print(f"    {p.objects[o].name}.{CHANNELS[k]}: {name}")
                for (o, k), c in s.tracks.items(): print(f"    {p.objects[o].name}.{CHANNELS.get(k, k)}: " + ", ".join(f"{q[0]:g}: {q[1]:.4g}" for q in c.keys))
    else: import draw; draw.run(g, p, a.rest[1:], a.o, dict(w.split("=", 1) for w in a.say))
if __name__ == "__main__": main()
