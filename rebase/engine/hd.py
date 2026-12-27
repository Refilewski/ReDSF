"""Makes the textures of the city and the cars 4 times larger for the engine. They go to the folder hd/ next to this file (not in the repository); the game's files stay as they are.

    python hd.py                      all that are not in hd/ yet; when stopped, the same command goes on from there
    python hd.py 2698ee34af521200     only the given numbers, also those already made
    python hd.py --to FOLDER ...      write somewhere else (for tries)
    python hd.py --most 10            only that many of the next ones, then stop

It works gently: one picture at a time, small pieces, and after each portion a pause as long as the work. At full power (two pictures at a time, no pauses)
the user's graphics driver crashed on 2026-12-26. When Real-ESRGAN gives an error or a broken picture the script stops at once. The city goes first, then the cars.

It needs the built engine (`check textures` takes the textures out of the game) and Real-ESRGAN in %USERPROFILE%/realesrgan. Do not run it together with the game or the tests.

The way is the same as in the mod (mod/tools/hd-textures.py): AI gives sharpness, the original gives brightness and colour, so made smaller again it is the same as in the game.
Colour is corrected only in spots larger than a few pixels, because small ones are traces of compression. Alpha goes without AI; when it is a cutout (leaves, fences)
it gets a smooth outline with the same area, and the colour is drawn in under the holes. Masks, pictures in which every channel means something else, go through AI channel by channel.
The file is a DDS with the levels 4x and 2x, followed by the game's own levels byte for byte, so from far away the picture does not change.
"""
import io, os, shutil, struct, subprocess, sys, tempfile, time
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ESRGAN = Path.home() / "realesrgan/ncnn"
GRASS = {"2698ee34af521200", "2722d90f8a521200", "254a950896451200"}  # AI draws a grid on them: small details come from the texture itself, at a smaller scale
WEAKER = {"257ec285bc0f1200", "28b4c65a724c1200", "28b4dbc8744c1200", "28b4dbf9764c1200", "28b4c4c4704c1200"}  # AI adds spots on the grating: half the strength
PAD, SCALE, SMALLEST = 24, 4, 16
PORTION, REST, PROCESSES = 1_200_000, 1.0, 3  # input pixels for one run of AI; length of the pause compared with the work; processes that compress
LUMA = np.array([0.299, 0.587, 0.114], "f4")


def smaller(x, n):
    h, w, c = x.shape
    return x.reshape(h // n, n, w // n, n, c).mean((1, 3))


def larger(x):
    h, w, c = x.shape
    return np.stack([np.asarray(Image.fromarray(x[..., i], "F").resize((w * SCALE, h * SCALE), Image.BICUBIC)) for i in range(c)], 2)


def blur(x, sigma=5, mode="edge"):
    r = 3 * sigma
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2).astype("f4"); k /= k.sum()
    for o in (0, 1):
        p = np.pad(x, [(r, r) if i == o else (0, 0) for i in range(3)], mode)
        x = sum(k[i] * p.take(range(i, i + x.shape[o]), o) for i in range(2 * r + 1))
    return x


def wrap(x, n):
    return np.pad(x, ((n, n), (n, n), (0, 0)), "wrap")


def correct(original, ai, mask):
    """The result of AI changed so that made smaller it has the brightness and colour of the original; in a mask every channel on its own"""
    for _ in range(2):
        r = original - smaller(ai, SCALE)
        if not mask:
            y = (r @ LUMA)[..., None]; r = y + blur(r - y)
        ai = ai + larger(r)
    return ai


def restrain(original, ai, mask):
    """AI can turn small bricks, asphalt and concrete into a net. Where what it adds is sharper than the smallest details of the game it gets weaker, the more so the more it overdid"""
    extra = ai - larger(smaller(ai, SCALE)); power = lambda x, sigma: np.sqrt(np.maximum(blur((x if mask else (x @ LUMA)[..., None]) ** 2, sigma), 0))
    return ai - extra * (1 - np.minimum(1, larger(power(original - blur(original, 1), 3)).clip(0) / (power(extra, 3 * SCALE) + 1e-3)) ** 1.5)


def from_itself(o):
    """Grass: small details are its own ones, 4 times smaller, in two shifted layers so that the repeats are not seen"""
    h, w, _ = o.shape; rng = np.random.default_rng(1)
    d = o - blur(o, 1, "wrap"); a, b = np.tile(d, (SCALE, SCALE, 1)), np.tile(np.roll(d[::-1, ::-1], (h // 3, w // 5), (0, 1)), (SCALE, SCALE, 1))
    m = np.asarray(Image.fromarray(np.pad(rng.random((16, 16), "f4"), 1, "wrap"), "F").resize((w * SCALE * 18 // 16, h * SCALE * 18 // 16), Image.BICUBIC))
    y, x = h * SCALE // 16, w * SCALE // 16; m = ((m[y:-y, x:-x] - 0.5) * 2 + 0.5).clip(0, 1)[..., None]
    return larger(wrap(o, 4))[16:-16, 16:-16] + 0.8 * (a * np.sqrt(m) + b * np.sqrt(1 - m))


def is_cutout(a, kind):
    """Alpha is a cutout and not gloss: almost only 0 and 255"""
    if kind == "DXT1": return bool(a.min() < 255)
    return bool(((a > 20) & (a < 235)).mean() < 0.06 and (a <= 20).mean() > 0.05 and (a >= 235).mean() > 0.05)


def fill(rgb, m):
    """Under the holes (m == False) the colour of the closest surroundings. The sides are powers of two"""
    if m.all(): return rgb
    if min(m.shape) == 1: return np.where(m[..., None], rgb, rgb[m].mean(0) if m.any() else 128).astype("f4")
    weight = smaller(m[..., None].astype("f4"), 2)
    small = fill((smaller(rgb * m[..., None], 2) / np.maximum(weight, 1e-6)).astype("f4"), weight[..., 0] > 0)
    big = np.stack([np.asarray(Image.fromarray(small[..., i], "F").resize(m.shape[::-1], Image.BILINEAR)) for i in range(3)], 2)
    return np.where(m[..., None], rgb, big).astype("f4")


def outline(a, kind, n):
    """Alpha 0/255 with a margin n, 4x larger: a smooth outline with the same area inside as in the original"""
    b = (a >= 128).astype("f4"); g = blur(larger(b[..., None] * 255), 2); k = n * SCALE
    level = np.quantile(g[k:-k, k:-k], 1 - b[n:-n, n:-n].mean())
    return np.where(g >= level, 255, 0).astype("f4") if kind == "DXT1" else (128 + 3 * (g - level)).clip(0, 255)


# --- compression to DXT1 and DXT5

def to565(c):
    q = np.rint(c.clip(0, 255) * (np.array([31, 63, 31], "f4") / 255)).astype("u4")
    return q[:, 0] << 11 | q[:, 1] << 5 | q[:, 2]


def from565(v):
    r, g, b = v >> 11, v >> 5 & 63, v & 31
    return np.stack([r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2], 1).astype("f4")


def main_axis(d):
    cov = np.einsum("nij,nik->njk", d, d); o = np.ones((len(d), 3), "f4")
    for _ in range(6):
        o = np.einsum("njk,nk->nj", cov, o); o /= np.linalg.norm(o, axis=1, keepdims=True) + 1e-9
    return o, np.einsum("nij,nj->ni", d, o)


def pack(c0, c1, idx):
    bits = (idx.astype("u4") << (2 * np.arange(16, dtype="u4"))).sum(1, dtype="u4")
    return np.stack([(c0 | c1 << 16).astype("<u4"), bits.astype("<u4")], 1)


def encode_colour(b):
    """The mode of 4 colours: main axis, then one correction by least squares"""
    mid = b.mean(1, keepdims=True); o, t = main_axis(b - mid); ends = [mid[:, 0] + o * t.max(1)[:, None], mid[:, 0] + o * t.min(1)[:, None]]; best = None
    for _ in range(2):
        c0, c1 = to565(ends[0]), to565(ends[1]); c0, c1 = np.maximum(c0, c1), np.minimum(c0, c1); p0, p1 = from565(c0), from565(c1)
        error = ((b[:, :, None] - np.stack([p0, p1, (2 * p0 + p1) / 3, (p0 + 2 * p1) / 3], 1)[:, None]) ** 2).sum(3)
        idx = error.argmin(2); idx[c0 == c1] = 0  # otherwise the mode of 3 colours
        total = np.take_along_axis(error, idx[..., None], 2).sum((1, 2))
        if best is None: best = [c0, c1, idx, total]
        else:
            better = total < best[3]
            for i, new in enumerate((c0, c1, idx, total)): best[i][better] = new[better]
        w = np.array([1, 0, 2 / 3, 1 / 3], "f4")[idx]; aa, bb, ab = (w * w).sum(1), ((1 - w) ** 2).sum(1), (w * (1 - w)).sum(1); det = aa * bb - ab * ab
        ok = det > 1e-3; x, y = np.einsum("ni,nij->nj", w, b), np.einsum("ni,nij->nj", 1 - w, b); m = np.where(ok, det, 1)[:, None]
        ends = [np.where(ok[:, None], (x * bb[:, None] - y * ab[:, None]) / m, p0), np.where(ok[:, None], (y * aa[:, None] - x * ab[:, None]) / m, p1)]
    return pack(*best[:3])


def encode_cutout(b, hole):
    """The mode of 3 colours (c0 <= c1): the fourth index is a hole"""
    w = (~hole).astype("f4")[..., None]; mid = (b * w).sum(1, keepdims=True) / np.maximum(w.sum(1, keepdims=True), 1); b = np.where(hole[..., None], mid, b)
    o, t = main_axis(b - mid); x, y = to565(mid[:, 0] + o * t.max(1)[:, None]), to565(mid[:, 0] + o * t.min(1)[:, None]); c0, c1 = np.minimum(x, y), np.maximum(x, y); p0, p1 = from565(c0), from565(c1)
    idx = ((b[:, :, None] - np.stack([p0, p1, (p0 + p1) / 2], 1)[:, None]) ** 2).sum(3).argmin(2); idx[hole] = 3
    return pack(c0, c1, idx)


def encode_alpha(a):
    a = np.rint(a.clip(0, 255)); hi, lo = a.max(1), a.min(1); n = np.rint((a - lo[:, None]) / np.where(hi > lo, hi - lo, 1)[:, None] * 7).astype("u8")  # 0 = lo, 7 = hi
    idx = np.where(n == 7, 0, np.where(n == 0, 1, 8 - n)).astype("u8"); idx[hi == lo] = 0; v = hi.astype("u8") | lo.astype("u8") << np.uint64(8)
    for i in range(16): v |= idx[:, i] << np.uint64(16 + 3 * i)
    return v.astype("<u8").view("<u4").reshape(-1, 2)


def encode(rgba, kind):
    """Blocks of a picture: [row, column, 32-bit words]"""
    h, w, _ = rgba.shape; b = rgba.astype("f4").reshape(h // 4, 4, w // 4, 4, 4).transpose(0, 2, 1, 3, 4).reshape(-1, 16, 4); parts = []
    for i in range(0, len(b), 1 << 15):
        c = b[i:i + (1 << 15)]; k = encode_colour(c[..., :3]); hole = c[..., 3] < 128; d = hole.any(1)
        if kind == "DXT1" and d.any(): k[d] = encode_cutout(c[d, :, :3], hole[d])
        parts.append(k if kind == "DXT1" else np.hstack([encode_alpha(c[..., 3]), k]))
    return np.vstack(parts).reshape(h // 4, w // 4, -1)


def header(w, h, kind, length, levels):
    return struct.pack("<4s7I44x2I4s5I5I", b"DDS ", 124, 0xA1007, h, w, length, 0, levels, 32, 4, kind.encode(), 0, 0, 0, 0, 0, 0x401008, 0, 0, 0, 0)


# --- one texture

class Texture:
    """role: picture, mask (channels apart), grass (without AI) or atlas (tiles of 128, the middle 112 wraps)"""
    def __init__(self, file, role):
        self.uid, self.role, self.data = file.stem, role, file.read_bytes(); self.format = self.data[84:88].decode()
        self.w, self.h, self.levels = (struct.unpack_from("<I", self.data, o)[0] for o in (16, 12, 28)); im = np.asarray(Image.open(file).convert("RGBA"))
        self.cutout = role in ("picture", "grass") and is_cutout(im[..., 3], self.format); self.strength = 0.5 if self.uid in WEAKER else 1.0
        if self.cutout: im = np.dstack([fill(im[..., :3].astype("f4"), im[..., 3] >= 128).clip(0, 255), im[..., 3]]).round().astype("u1")
        self.tiles = im.reshape(32, 128, 32, 128, 4).transpose(0, 2, 1, 3, 4).reshape(1024, 128, 128, 4)[:, 8:120, 8:120] if role == "atlas" else im[None]

    def for_ai(self, folder):
        for i, k in enumerate(self.tiles if self.role != "grass" else []):
            z = wrap(k[..., :3], PAD)
            for n, x in ([(f"{self.uid}_{i:04}", z)] if self.role != "mask" else [(f"{self.uid}_{i:04}{'rgb'[c]}", z[..., c]) for c in range(3)]): Image.fromarray(x).save(folder / f"{n}.png", compress_level=1)

    def tile(self, i, folder):
        """Blocks of the levels 4x and 2x, and measurements of one piece"""
        k = self.tiles[i]; o = wrap(k, PAD).astype("f4"); n = SCALE * PAD; rim = 8 if self.role == "atlas" else 0
        if self.role == "grass": ai = wrap(from_itself(k[..., :3].astype("f4")), n)
        elif self.role == "mask": ai = np.dstack([np.asarray(Image.open(folder / f"{self.uid}_{i:04}{c}.png").convert("L")) for c in "rgb"]).astype("f4")
        else: ai = np.asarray(Image.open(folder / f"{self.uid}_{i:04}.png").convert("RGB")).astype("f4")
        if self.role != "grass": ai = restrain(o[..., :3], ai, self.role == "mask")
        ai = self.strength * ai + (1 - self.strength) * larger(o[..., :3]); alpha = outline(o[..., 3], self.format, PAD) if self.cutout else larger(o[..., 3:])
        x = wrap(np.dstack([correct(o[..., :3], ai, self.role == "mask"), alpha])[n:-n, n:-n].clip(0, 255), rim * SCALE)
        o = wrap(k, rim).astype("f4"); blocks = [encode(x, self.format), encode(smaller(x, 2), self.format)]
        z = decode(blocks[0], self.format)
        if self.cutout: z[..., :3] = np.where(z[..., 3:] >= 128, z[..., :3], x[..., :3])  # the colour under a hole is not seen, and DXT1 has black there
        m = smaller(z, SCALE); y = lambda a: a[..., :3] @ LUMA
        return blocks, [((z[..., :3] - x[..., :3]) ** 2).mean(), ((y(m) - y(o)) ** 2).mean(), (z[..., 3] >= 128).mean() - (o[..., 3] >= 128).mean() if self.cutout else 0, *(m - o).mean((0, 1))]

    def save(self, blocks, target):
        rest, n = self.data[128:], max(self.levels, 1)
        if n == 1:  # no smaller versions in the game: they are made here, otherwise it would flicker from far away
            m = smaller(np.asarray(Image.open(io.BytesIO(self.data)).convert("RGBA")).astype("f4"), 1)
            while min(m.shape[:2]) >= 8: m = smaller(m, 2); rest += encode(m, self.format).tobytes(); n += 1
        with open(target / f"{self.uid}.tmp", "wb") as f:
            f.write(header(self.w * SCALE, self.h * SCALE, self.format, blocks[0].nbytes, n + 2))
            for b in blocks: f.write(b.tobytes())
            f.write(rest)
        os.replace(target / f"{self.uid}.tmp", target / f"{self.uid}.dds")

    def report(self, measures):
        m = np.array(measures); db = lambda v: 10 * np.log10(255 ** 2 / max(1e-9, v)); worst = np.abs(m[:, 3:]).max(0)
        return f"{self.uid} {self.role:6} {self.w * SCALE}x{self.h * SCALE} {self.format}  compression {db(m[:, 0].mean()):.1f} dB, brightness made smaller {db(m[:, 1].mean()):.1f} dB, change of the mean: colour {worst[:3].max():.2f}, alpha {worst[3]:.2f}" + (f", cutout: area {100 * m[:, 2].mean():+.2f}%" if self.cutout else "")


def decode(blocks, kind):
    h, w = blocks.shape[0] * 4, blocks.shape[1] * 4
    return np.asarray(Image.open(io.BytesIO(header(w, h, kind, blocks.nbytes, 1) + blocks.tobytes())).convert("RGBA")).astype("f4")


_t = {}


def work(z):
    """In a process of its own: a whole texture (i = None, saved at once) or one tile of the atlas"""
    file, role, i, folder, target = z
    if file not in _t: _t.clear(); _t[file] = Texture(file, role)
    t = _t[file]; blocks, measure = t.tile(i or 0, folder)
    if i is not None: return i, blocks, measure
    t.save(blocks, target)
    for p in folder.glob(f"{t.uid}_*.png"): p.unlink()
    return t.report([measure])


def judge(a, b):
    """Is b a larger a: "good", "empty" or "odd". Another brightness does no harm, correct() takes it from the game"""
    a, b = (np.asarray(x.convert("RGB").resize((16, 16), Image.BOX), "f4") for x in (a, b)); x, y = a - a.mean((0, 1)), b - b.mean((0, 1))
    if a.std() > 2 and b.std() < .2 * a.std(): return "empty"
    return "good" if np.abs(a - b).mean() <= 12 or (x * y).sum() > .7 * np.sqrt((x * x).sum() * (y * y).sum() + 1e-9) else "odd"


def esrgan(src, dst):
    r = subprocess.run([str(ESRGAN / "realesrgan-ncnn-vulkan.exe"), "-i", str(src), "-o", str(dst), "-n", "realesrgan-x4plus", "-s", "4", "-m", str(ESRGAN / "models"), "-g", "0", "-j", "1:1:1", "-t", "100"],
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, errors="replace", creationflags=subprocess.IDLE_PRIORITY_CLASS)
    if r.returncode or "failed" in r.stderr: sys.exit(f"Real-ESRGAN stopped ({r.returncode}): {r.stderr[-300:]}\nDo not run it again before the reason is known.")


def ai(src, dst):
    """In portions with pauses. After a crash of the driver the program can give black pictures without an error, so each one is compared with its input. An "odd" one is made a second time:
    the same result means a strange idea of AI (restrain() weakens it) and not a crash"""
    files = sorted(src.glob("*.png")); portion, again = src / "portion", dst / "again"; portion.mkdir(); again.mkdir()
    while files:
        now, px = [], 0
        while files and (not now or px < PORTION): p = files.pop(0); w, h = Image.open(p).size; px += w * h; now.append(p.replace(portion / p.name))
        t = time.time(); esrgan(portion, dst); marks = {p: judge(Image.open(p), Image.open(dst / p.name)) for p in now}; odd = [p for p in now if marks[p] == "odd"]
        for p in now:
            if marks[p] != "odd": p.unlink()
        if odd: esrgan(portion, again)
        bad = [p.name for p in now if marks[p] == "empty"] + [p.name for p in odd if np.abs(np.asarray(Image.open(dst / p.name), "f4") - np.asarray(Image.open(again / p.name), "f4")).mean() > 1]
        if bad: sys.exit(f"{bad[:5]}: a picture from Real-ESRGAN is empty or different each time. The graphics driver may have crashed; do not run it again before the reason is known.")
        for p in odd: print(f"  {p.stem}: AI strays from the original, the second try is the same"); p.unlink()
        time.sleep((time.time() - t) * REST)
    shutil.rmtree(again)


def main():
    sys.stdout.reconfigure(encoding="utf-8"); a = sys.argv[1:]; target = HERE / "hd"
    if "--to" in a: i = a.index("--to"); target = Path(a[i + 1]); del a[i:i + 2]
    most = None
    if "--most" in a: i = a.index("--most"); most = int(a[i + 1]); del a[i:i + 2]
    target.mkdir(parents=True, exist_ok=True); start = time.time()
    with tempfile.TemporaryDirectory(prefix="dsf-hd-") as tmp:
        tmp = Path(tmp); sources = tmp / "game"; r = subprocess.run([str(HERE / "target/release/check.exe"), "textures", str(sources)], capture_output=True, text=True, encoding="utf-8")
        if r.returncode: sys.exit(r.stdout + r.stderr)
        jobs, small = [], 0
        for l in (sources / "list.tsv").read_text(encoding="utf-8").splitlines():
            uid, where, use, _, _ = l.split("\t"); file = sources / f"{uid}.dds"; w, h = (struct.unpack_from("<I", file.read_bytes()[:128], o)[0] for o in (16, 12))
            if min(w, h) < SMALLEST: small += 1; continue
            if uid not in a if a else (target / f"{uid}.dds").exists(): continue
            role = "atlas" if w == 4096 else "grass" if uid in GRASS else "mask" if use in ("2", "channels") else "picture"; jobs.append((where != "city", role == "atlas", w * h, file, role))
        jobs = [z[3:] for z in sorted(jobs)][:most]; print(f"to do: {len(jobs)}; left out, one colour: {small}", flush=True); done = 0
        with Pool(PROCESSES) as pool:
            waiting = []
            for g, (file, role) in enumerate(jobs):
                src, dst = tmp / f"in{g}", tmp / f"out{g}"; src.mkdir(); dst.mkdir(); Texture(file, role).for_ai(src); ai(src, dst); shutil.rmtree(src)
                if role != "atlas": waiting.append(pool.apply_async(work, ((file, role, None, dst, target),)))
                else:
                    t = Texture(file, role); blocks, measures = [np.empty((4096 * s // 4, 4096 * s // 4, 4), "<u4") for s in (4, 2)], []
                    for i, parts, measure in pool.imap_unordered(work, [(file, role, i, dst, target) for i in range(1024)], 8):
                        measures.append(measure)
                        for b, c in zip(blocks, parts): y, x = i // 32 * c.shape[0], i % 32 * c.shape[1]; b[y:y + c.shape[0], x:x + c.shape[1]] = c
                    t.save(blocks, target); print(t.report(measures), flush=True); done += 1
                while waiting and (waiting[0].ready() or len(waiting) > PROCESSES or g + 1 == len(jobs)): print(waiting.pop(0).get(), flush=True); done += 1
        print(f"done {done} of {len(jobs)}, {time.time() - start:.0f} s, in the folder {sum(p.stat().st_size for p in target.glob('*.dds')) / 1e6:.0f} MB")


if __name__ == "__main__":
    main()
