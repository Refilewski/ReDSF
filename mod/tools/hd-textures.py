"""Makes chosen textures of a dump ([Textures] Dump=1) 4 times larger, for dsf_enhanced\\textures.

python -I mod/tools/hd-textures.py <folder of the dump> <folder for the results> [hash ...]

Real-ESRGAN gives sharpness, the original gives brightness and colour: made smaller, the result is to be the same as the original
(AI alone cools the colours and smooths asphalt). Colour is corrected only in spots larger than a few pixels, because small ones
are traces of the compression. Alpha (gloss, glass) goes without AI. The file has the levels 4x and 2x, the mod takes
the smaller ones from the game's texture, so from far away the picture does not change.
Alpha that is a cutout (leaves, fences): AI gets a picture with the colour drawn in under the holes, otherwise the black from there would
reach the edges. The outline is smoothed without AI, and the area of leaves and bars stays the same as in the original.
"""
import glob
import io
import multiprocessing
import os
import struct
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image

ESRGAN = os.path.expanduser(r"~\realesrgan\ncnn")
ATLAS = "67A8DA72"  # facades: tiles of 128, the middle 112 wraps (checked on all 1024)
ASPHALT = ["EFB38AFF", "AFD0F45D", "B8ACA224", "B4D7F305", "3EDF0769", "39E7D7F6"]
PAVEMENTS = ["91BF40D2", "D75A15A5", "2F677198", "1566300B", "751AFB24", "5ED594EC", "CC54E522",
            "2C039DCE", "9F19384F", "8F1EC0A5", "1CE040D8", "236D5DD4", "7BF0BDAE"]
WALLS = """75B549D8 1EE4F569 F9068115 381B00E7 C085AF9F 91CABB3F 4FD562BE 313A2A59 A25B512B B3219EAF""".split()
# Without 349B9D97, 219896C2 and DC873A63: grass gets a grid at any strength, so the original stays.
GROUND = """16A2280C 05195771 6FC80DDC 728AC1A7 E6E18B06 256C8DFD 2744CD3B 37330DEA 1368F3BD
    97AC559A ED171DA3 850C1FAB 51C00F42 6EEA1A2B""".split()
FENCES = """97D7A517 0B7843F1 156BAE93 1A0ECC69 CD263A8A C0C53E2A 0CB37795 269B6672 339A0B8E 3920425B 21CFD516 1FFF4A99
    44A8CE0E 5D0104A5 606A8BF8 936D1241 9A0F2EB4 B5447ECA DEE08D47 98ABA57D 2C2DB4D4 C96333EB 0A7587B5 53E1D3C8
    D74498E9 B7D7F6EA 08F03F49 056E1DFE""".split()
TREES = """4554C835 5BF7343F 7551C183 85B9B580 5983F10A 0990C0EE A9F76A5F 52AFDAE6 8BF897F3 0D3D2E94 30D94121""".split()
CARS = """17401830 20A8B9A5 23E3CA00 29BD66EC 3045FCC6 338B233C 48F9B72E 49EFABEF 4BB93E4B 4F36F4B6 51D40EFA 58F7009D
    6333E640 6454436D 6639CAEE 6DCDF00A 963AA597 98AE1D00 9B27E07C ABF6E525 C717579F CB53992D E2CFD839 E9B10ED3
    F4612A41 F4A7C4D5 FCA04146""".split()
# Here AI adds spots on gratings or outlines of crossbars: half the strength.
WEAKER = {"D74498E9", "97D7A517", "0B7843F1", "156BAE93", "1A0ECC69"}
PAD = 24
SCALE = 4
LUMA = np.array([0.299, 0.587, 0.114], "f4")


def smaller(x, n):
    h, w, c = x.shape
    return x.reshape(h // n, n, w // n, n, c).mean((1, 3))


def larger(x):
    h, w, c = x.shape
    return np.stack([np.asarray(Image.fromarray(x[..., i], "F").resize((w * SCALE, h * SCALE), Image.BICUBIC)) for i in range(c)], 2)


def blur(x, sigma=5):
    r = 3 * sigma
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2).astype("f4")
    k /= k.sum()
    for axis_ in (0, 1):
        p = np.pad(x, [(r, r) if i == axis_ else (0, 0) for i in range(3)], "edge")
        x = sum(k[i] * p.take(range(i, i + x.shape[axis_]), axis_) for i in range(2 * r + 1))
    return x


def wrap(x, n):
    return np.pad(x, ((n, n), (n, n), (0, 0)), "wrap")


def correct(original, ai):
    """The result of Real-ESRGAN (4x) changed so that made smaller it has the brightness and colour of the original."""
    for _ in range(2):
        r = original - smaller(ai, SCALE)
        y = (r @ LUMA)[..., None]
        ai = ai + larger(y + blur(r - y))
    return ai


def is_cutout(rgba, kind):
    """Alpha is a cutout and not gloss: almost only 0 and 255."""
    a = rgba[..., 3]
    if kind == "DXT1":
        return bool(a.min() < 255)
    return bool(((a > 20) & (a < 235)).mean() < 0.06 and (a <= 20).mean() > 0.05 and (a >= 235).mean() > 0.05)


def fill(rgb, m):
    """Under the holes (m == False) the colour of the closest surroundings. The sides are powers of two."""
    if m.all():
        return rgb
    if min(m.shape) == 1:
        return np.where(m[..., None], rgb, rgb[m].mean(0) if m.any() else 128).astype("f4")
    weight = smaller(m[..., None].astype("f4"), 2)
    small = fill((smaller(rgb * m[..., None], 2) / np.maximum(weight, 1e-6)).astype("f4"), weight[..., 0] > 0)
    big = np.stack([np.asarray(Image.fromarray(small[..., i], "F").resize(m.shape[::-1], Image.BILINEAR)) for i in range(3)], 2)
    return np.where(m[..., None], rgb, big).astype("f4")


def outline(a, kind, rim):
    """Alpha 0/255 with a margin -> 4x: a smooth outline, inside (without the margin) the same area as in the original."""
    b = (a >= 128).astype("f4")
    g = blur(larger(b[..., None] * 255), 2)
    n = rim * SCALE
    level = np.quantile(g[n:-n, n:-n], 1 - b[rim:-rim, rim:-rim].mean())
    return np.where(g >= level, 255, 0).astype("f4") if kind == "DXT1" else (128 + 3 * (g - level)).clip(0, 255)


def blocks(x):
    h, w, c = x.shape
    return x.reshape(h // 4, 4, w // 4, 4, c).transpose(0, 2, 1, 3, 4).reshape(-1, 16, c)


def to565(c):
    q = np.rint(c.clip(0, 255) * (np.array([31, 63, 31], "f4") / 255)).astype("u4")
    return q[:, 0] << 11 | q[:, 1] << 5 | q[:, 2]


def from565(v):
    r, g, b = v >> 11, v >> 5 & 63, v & 31
    return np.stack([r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2], 1).astype("f4")


def encode_colour(b):
    """BC1 in the mode of 4 colours: main axis, then one correction by least squares."""
    mid = b.mean(1, keepdims=True)
    d = b - mid
    cov = np.einsum("nij,nik->njk", d, d)
    axis_ = np.ones((len(b), 3), "f4")
    for _ in range(6):
        axis_ = np.einsum("njk,nk->nj", cov, axis_)
        axis_ /= np.linalg.norm(axis_, axis=1, keepdims=True) + 1e-9
    t = np.einsum("nij,nj->ni", d, axis_)
    ends = [mid[:, 0] + axis_ * t.max(1)[:, None], mid[:, 0] + axis_ * t.min(1)[:, None]]
    best = None
    for attempt in range(2):
        c0, c1 = to565(ends[0]), to565(ends[1])
        c0, c1 = np.maximum(c0, c1), np.minimum(c0, c1)
        p0, p1 = from565(c0), from565(c1)
        pal = np.stack([p0, p1, (2 * p0 + p1) / 3, (p0 + 2 * p1) / 3], 1)
        error = ((b[:, :, None] - pal[:, None]) ** 2).sum(3)
        idx = error.argmin(2)
        idx[c0 == c1] = 0  # otherwise the mode of 3 colours
        total = np.take_along_axis(error, idx[..., None], 2).sum((1, 2))
        if best is None:
            best = [c0, c1, idx, total]
        else:
            better = total < best[3]
            for i, new in enumerate((c0, c1, idx, total)):
                best[i][better] = new[better]
        w = np.array([1, 0, 2 / 3, 1 / 3], "f4")[idx]
        aa, bb, ab = (w * w).sum(1), ((1 - w) ** 2).sum(1), (w * (1 - w)).sum(1)
        det = aa * bb - ab * ab
        ok = det > 1e-3
        x, y = np.einsum("ni,nij->nj", w, b), np.einsum("ni,nij->nj", 1 - w, b)
        m = np.where(ok, det, 1)[:, None]
        ends = [np.where(ok[:, None], (x * bb[:, None] - y * ab[:, None]) / m, p0), np.where(ok[:, None], (y * aa[:, None] - x * ab[:, None]) / m, p1)]
    c0, c1, idx, _ = best
    bits = (idx.astype("u4") << (2 * np.arange(16, dtype="u4"))).sum(1, dtype="u4")
    return np.stack([(c0 | c1 << 16).astype("<u4"), bits.astype("<u4")], 1)


def encode_cutout(b, hole):
    """BC1 in the mode of 3 colours (c0 <= c1): the fourth index is a hole."""
    w = (~hole).astype("f4")[..., None]
    mid = (b * w).sum(1, keepdims=True) / np.maximum(w.sum(1, keepdims=True), 1)
    b = np.where(hole[..., None], mid, b)
    d = b - mid
    cov = np.einsum("nij,nik->njk", d, d)
    axis_ = np.ones((len(b), 3), "f4")
    for _ in range(6):
        axis_ = np.einsum("njk,nk->nj", cov, axis_)
        axis_ /= np.linalg.norm(axis_, axis=1, keepdims=True) + 1e-9
    t = np.einsum("nij,nj->ni", d, axis_)
    x, y = to565(mid[:, 0] + axis_ * t.max(1)[:, None]), to565(mid[:, 0] + axis_ * t.min(1)[:, None])
    c0, c1 = np.minimum(x, y), np.maximum(x, y)
    p0, p1 = from565(c0), from565(c1)
    pal = np.stack([p0, p1, (p0 + p1) / 2], 1)
    idx = ((b[:, :, None] - pal[:, None]) ** 2).sum(3).argmin(2)
    idx[hole] = 3
    bits = (idx.astype("u4") << (2 * np.arange(16, dtype="u4"))).sum(1, dtype="u4")
    return np.stack([(c0 | c1 << 16).astype("<u4"), bits.astype("<u4")], 1)


def encode_alpha(a):
    a = np.rint(a.clip(0, 255))
    hi, lo = a.max(1), a.min(1)
    step = np.where(hi > lo, hi - lo, 1)[:, None]
    n = np.rint((a - lo[:, None]) / step * 7).astype("u8")  # 0 = lo, 7 = hi
    idx = np.where(n == 7, 0, np.where(n == 0, 1, 8 - n)).astype("u8")
    idx[hi == lo] = 0
    v = hi.astype("u8") | lo.astype("u8") << np.uint64(8)
    for i in range(16):
        v |= idx[:, i] << np.uint64(16 + 3 * i)
    return v.astype("<u8").view("<u4").reshape(-1, 2)


def header(w, h, kind, length, levels):
    n = struct.pack("<4s7I44x2I4s5I5I", b"DDS ", 124, 0xA1007, h, w, length, 0, levels, 32, 4, kind.encode(), 0, 0, 0, 0, 0, 0x401008, 0, 0, 0, 0)
    assert len(n) == 128
    return n


def encode(rgba, kind):
    """Blocks of a picture: [row, column, 32-bit words]."""
    h, w, _ = rgba.shape
    b = blocks(rgba.astype("f4"))
    parts = []
    for i in range(0, len(b), 1 << 15):
        c = b[i:i + (1 << 15)]
        k = encode_colour(c[..., :3])
        hole = c[..., 3] < 128
        holed = hole.any(1)
        if kind == "DXT1" and holed.any():
            k[holed] = encode_cutout(c[holed, :, :3], hole[holed])
        parts.append(k if kind == "DXT1" else np.hstack([encode_alpha(c[..., 3]), k]))
    return np.vstack(parts).reshape(h // 4, w // 4, -1)


def tile(job):
    """One piece: blocks of the levels 4x and 2x, and measurements."""
    k, ai_file, kind, rim, cutout, strength = job
    o = wrap(k, PAD).astype("f4")
    ai = np.asarray(Image.open(ai_file).convert("RGB")).astype("f4")
    ai = strength * ai + (1 - strength) * larger(o[..., :3])
    n = SCALE * PAD
    alpha = outline(o[..., 3], kind, PAD) if cutout else larger(o[..., 3:])
    x = np.dstack([correct(o[..., :3], ai), alpha])[n:-n, n:-n].clip(0, 255)
    x = wrap(x, rim * SCALE)
    o = wrap(k, rim).astype("f4")
    levels = [encode(x, kind), encode(smaller(x, 2), kind)]
    data = levels[0].tobytes()
    z = np.asarray(Image.open(io.BytesIO(header(x.shape[1], x.shape[0], kind, len(data), 1) + data)).convert("RGBA")).astype("f4")
    covered = (z[..., 3] >= 128).mean() - (o[..., 3] >= 128).mean() if cutout else 0
    if cutout:  # the colour under a hole is not seen, and DXT1 has black there
        z[..., :3] = np.where(z[..., 3:] >= 128, z[..., :3], x[..., :3])
    m = smaller(z, SCALE)
    y = lambda a: a[..., :3] @ LUMA
    return levels, [((z[..., :3] - x[..., :3]) ** 2).mean(), ((y(m) - y(o)) ** 2).mean(), covered, *(m - o).mean((0, 1))[:3]]


def main():
    dump, out = sys.argv[1:3]
    hashes = sys.argv[3:] or ASPHALT + PAVEMENTS + WALLS + GROUND + FENCES + TREES + CARS + [ATLAS]
    os.makedirs(out, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp, multiprocessing.Pool(max(1, os.cpu_count() // 2)) as pool:
        src, dst = os.path.join(tmp, "in"), os.path.join(tmp, "out")
        os.makedirs(src), os.makedirs(dst)
        sources = {}
        for h in hashes:
            files = glob.glob(os.path.join(dump, h + "_*.dds"))
            if len(files) != 1:
                print("left out", h, "- not in the dump")
                continue
            im = np.asarray(Image.open(files[0]).convert("RGBA"))
            kind = files[0][-8:-4]
            cutout = h != ATLAS and is_cutout(im, kind)
            if cutout:
                im = np.dstack([fill(im[..., :3].astype("f4"), im[..., 3] >= 128).clip(0, 255), im[..., 3]]).round().astype("u1")
            tiles = im.reshape(32, 128, 32, 128, 4).transpose(0, 2, 1, 3, 4).reshape(1024, 128, 128, 4)[:, 8:120, 8:120] if h == ATLAS else im[None]
            sources[h] = (os.path.basename(files[0]), kind, tiles, im.shape, cutout)
            for i, k in enumerate(tiles):
                Image.fromarray(wrap(k[..., :3], PAD)).save(os.path.join(src, f"{h}_{i:04}.png"), compress_level=1)
        subprocess.run([os.path.join(ESRGAN, "realesrgan-ncnn-vulkan.exe"), "-i", src, "-o", dst, "-n", "realesrgan-x4plus", "-s", "4",
                        "-m", os.path.join(ESRGAN, "models"), "-g", "0", "-j", "4:2:4"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for h, (name, kind, tiles, (height, width, _), cutout) in sources.items():
            words = 2 if kind == "DXT1" else 4
            levels = [np.empty((height * s // 4, width * s // 4, words), "<u4") for s in (4, 2)]
            measures = []
            jobs = [(k, os.path.join(dst, f"{h}_{i:04}.png"), kind, 8 if h == ATLAS else 0, cutout, 0.5 if h in WEAKER else 1) for i, k in enumerate(tiles)]
            for i, (parts, measure) in enumerate(pool.imap(tile, jobs, 4 if h == ATLAS else 1)):
                measures.append(measure)
                for target, c in zip(levels, parts):
                    y, x = (i // 32 * c.shape[0], i % 32 * c.shape[1]) if h == ATLAS else (0, 0)
                    target[y:y + c.shape[0], x:x + c.shape[1]] = c
            target = os.path.join(out, name)
            with open(target + ".tmp", "wb") as f:
                f.write(header(width * 4, height * 4, kind, levels[0].nbytes, 2))
                for p in levels:
                    p.tofile(f)
            os.replace(target + ".tmp", target)
            m = np.array(measures)
            db = lambda v: 10 * np.log10(255 ** 2 / max(1e-9, v))
            print(f"{name} -> {width * 4}x{height * 4}  compression {db(m[:, 0].mean()):.1f} dB, brightness made smaller {db(m[:, 1].mean()):.1f} dB, "
                  f"largest change of the mean of a tile {np.abs(m[:, 3:]).max():.2f}"
                  + (f", cutout: area {100 * m[:, 2].mean():+.2f}%" if cutout else ""), flush=True)


if __name__ == "__main__":
    main()
