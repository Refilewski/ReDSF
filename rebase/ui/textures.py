"""A list of every picture (DDS) in the game's files, and sheets to look through them.

    python textures.py                  out/textures/list.csv: number, file, place in it, UID, size, format, how often it is there
    python textures.py --sheets         also out/textures/FILE-1.jpg ...: 200 small pictures on each, with their numbers
    python textures.py --sheets gui     only files with this word in the name

A picture is kept once, however many files and levels hold the same bytes. The game's folder is only read; the sheets are the game's pictures and stay out of the repository (rebase/ui/out).
The sheets show "not read" for pictures of light (format 113, four halves): Pillow cannot open them.
Not in it: pictures inside films (.bik)."""
import csv, hashlib, io, mmap, re, struct, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
from paths import GAME

OUT = Path(__file__).resolve().parent / "out/textures"
LEAVE = ("_backup", "dsf_enhanced", "scry")  # copies and what mods put there, not the game's
KINDS = {".sp", ".fchunk", ".dngc", ".dds"}
MAGIC = re.compile(rb"DDS \x7c\0\0\0")
BLOCK = {b"DXT1": 8, b"ATI1": 8, b"BC4U": 8, b"DXT3": 16, b"DXT5": 16, b"ATI2": 16, b"BC5U": 16}


def header(b):
    """(width, height, format, bytes of the largest level), None when it is no picture"""
    high, wide = struct.unpack_from("<2I", b, 12); flags, code, bits = struct.unpack_from("<I4sI", b, 80)
    if not (0 < wide <= 8192 and 0 < high <= 8192): return None
    if flags & 4: return wide, high, code.decode("latin1").strip("\0") if code.isalnum() else str(struct.unpack("<I", code)[0]), max(1, (wide + 3) // 4) * max(1, (high + 3) // 4) * BLOCK.get(code, 16)
    return wide, high, f"{bits} bit", wide * high * bits // 8


def files(): return [p for p in sorted(GAME.rglob("*")) if p.suffix.lower() in KINDS and p.stat().st_size > 128 and not any(w in str(p.relative_to(GAME)).lower() for w in LEAVE)]


def scan(p):
    """Every picture of a file: (place, UID or "", width, height, format, sum of its bytes)"""
    found = []
    with open(p, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as b:
        for m in MAGIC.finditer(b):
            at = m.start(); h = header(b[at:at + 128]) if at + 128 <= len(b) else None
            if not h: continue
            uid = b[at - 16:at - 8].hex() if b[at - 48:at - 44] == b"UIDC" and b[at - 8:at - 5] == b"UID" else ""
            found.append((at, uid, *h[:3], hashlib.blake2b(b[at:at + 128 + h[3]], digest_size=12).hexdigest()))
    return found


def sheet(job):
    from PIL import Image, ImageDraw
    name, part = job; im = Image.new("RGB", (20 * 100, 10 * 112), (60, 60, 90)); d = ImageDraw.Draw(im); bad = 0
    for i, (n, p, at, size) in enumerate(part):
        x, y = i % 20 * 100, i // 20 * 112
        with open(p, "rb") as f: f.seek(at); data = f.read(size)
        try: q = Image.open(io.BytesIO(data)).convert("RGBA"); q.thumbnail((98, 98)); im.paste(q.convert("RGB"), (x, y + 12))
        except Exception: bad += 1; d.text((x + 4, y + 40), "not read", fill=(255, 90, 90))
        d.text((x + 1, y), str(n), fill=(255, 255, 0))
    im.save(OUT / name, quality=88); return bad


def main():
    words = [w.lower() for w in sys.argv[1:] if not w.startswith("--")]; all_ = files(); rows, where = [], {}
    with ProcessPoolExecutor(8) as pool:
        for p, found in zip(all_, pool.map(scan, all_)):
            for at, uid, w, h, form, key in found:
                if key in where: rows[where[key]][-1] += 1
                else: where[key] = len(rows); rows.append([len(rows), p, at, uid, w, h, form, 1])
        if not rows: sys.exit("no picture found: is the game there?")
        OUT.mkdir(parents=True, exist_ok=True)
        with open(OUT / "list.csv", "w", newline="", encoding="utf-8") as f:
            w = csv.writer(f); w.writerow("number file place uid width height format copies".split())
            for r in rows: w.writerow([r[0], r[1].relative_to(GAME).as_posix(), *r[2:]])
        per = {}
        for r in rows: per.setdefault(r[1], []).append(r)
        for p, l in per.items(): print(f"{len(l):6}  {p.relative_to(GAME).as_posix()}")
        print(f"{len(rows)} pictures, {sum(r[-1] for r in rows)} with their copies; {OUT / 'list.csv'}")
        if "--sheets" in sys.argv:
            jobs = []
            for p, l in per.items():
                name = p.relative_to(GAME).as_posix().replace("/", "-")
                if words and not any(w in name.lower() for w in words): continue
                for k in range(0, len(l), 200):
                    jobs.append((f"{name}-{k // 200 + 1}.jpg", [(r[0], p, r[2], 128 + 2 * header_size(r)) for r in l[k:k + 200]]))
            print(f"{len(jobs)} sheets, {sum(pool.map(sheet, jobs))} pictures not read")


def header_size(r): return max(1, (r[4] + 3) // 4) * max(1, (r[5] + 3) // 4) * 16 if "bit" not in r[6] else r[4] * r[5] * int(r[6].split()[0]) // 8


if __name__ == "__main__": main()
