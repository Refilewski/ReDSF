"""Obrazy z plików mostu i naszego silnika, te same widoki liczone tak samo dla obu."""
import struct
import numpy as np
from PIL import Image

def load(path):
    """Tablica [wiersz, kolumna, kanał]: 8 bitów jako 0-1 w kolejności RGB, 16F i 32F bez zmian."""
    with open(path, "rb") as f: d = f.read()
    magic, w, h, kind, each = struct.unpack_from("<5I", d)
    if magic != 0x4F465344: raise ValueError(f"{path}: to nie jest plik mostu")
    raw = d[20:]
    if kind == 113: return np.frombuffer(raw, np.float16).reshape(h, w, 4).astype(np.float32)
    if kind == 114: return np.frombuffer(raw, np.float32).reshape(h, w, 1)
    if kind == 116: return np.frombuffer(raw, np.float32).reshape(h, w, 4)
    if kind in (21, 22): return np.frombuffer(raw, np.uint8).reshape(h, w, 4)[..., [2, 1, 0, 3]].astype(np.float32) / 255
    if kind in (32, 33): return np.frombuffer(raw, np.uint8).reshape(h, w, 4).astype(np.float32) / 255
    if kind == 35: v = np.frombuffer(raw, np.uint32).reshape(h, w); return np.stack([(v >> 20) & 1023, (v >> 10) & 1023, v & 1023], -1).astype(np.float32) / 1023
    if kind == 112: return np.frombuffer(raw, np.float16).reshape(h, w, 2).astype(np.float32)
    if kind == 111: return np.frombuffer(raw, np.float16).reshape(h, w, 1).astype(np.float32)
    if kind == 50: return np.frombuffer(raw, np.uint8).reshape(h, w, 1).astype(np.float32) / 255
    raise ValueError(f"{path}: nieznany format {kind}")

DRAW = np.dtype([("ps", "<u4"), ("vs", "<u4"), ("prims", "<u4"), ("srgb_write", "<u4"), ("p", "<f4", (64, 4)), ("v", "<f4", (64, 4)), ("t", [("size", "<u4"), ("format", "<u4"), ("srgb", "<u4"), ("filter", "<u4"), ("bias", "<f4")], 8)])
def draws(path):
    """Stan każdego rysowania przebiegu (plik .stan z mostu): programy karty (FNV-1a jak w gpch.py), stałe p i v, tekstury."""
    return np.fromfile(path, DRAW)

def save(img, path, width=None):
    img = np.clip(np.nan_to_num(img), 0, 1)
    if img.shape[-1] == 1: img = np.repeat(img, 3, -1)
    p = Image.fromarray((img[..., :3] * 255 + .5).astype(np.uint8))
    if width and p.width > width: p = p.resize((width, round(p.height * width / p.width)), Image.LANCZOS)
    p.save(path); return path

# ---- Widoki. Wejście: wspólny opis klatki {obraz, swiatlo, cien, rowne: [h, w, 3]; odl: [h, w] w metrach, 0 = niebo; tan: (poziomo, pionowo)} ----
def half(a, k=2):
    """Pomniejszenie przez średnią, tak samo dla obu obrazów."""
    h, w = a.shape[0] // k * k, a.shape[1] // k * k; a = a[:h, :w]
    return a.reshape(h // k, k, w // k, k, -1).mean((1, 3)).reshape((h // k, w // k) + a.shape[2:])
def luma(a): return a[..., :3] @ np.float32([.2126, .7152, .0722])
def tone(a, k=1.0): return np.clip(a * k, 0, 1) ** (1 / 2.2)
def points(c):
    """Punkty w układzie kamery (x prawo, y góra, z w głąb), jak ViewPosition w modzie."""
    h, w = c["odl"].shape; x = ((np.arange(w) + .5) / w * 2 - 1) * c["tan"][0]; y = (1 - (np.arange(h) + .5) / h * 2) * c["tan"][1]; z = c["odl"]
    return np.stack([x[None] * z, y[:, None] * z, z], -1).astype(np.float32)
def normals(c):
    """postfx_prepass.hlsl z moda: styczna do sąsiada o bliższej głębi."""
    p = points(c); z = c["odl"]
    def tangent(axis):
        a, b = np.roll(p, -1, axis), np.roll(p, 1, axis); za, zb = np.roll(z, -1, axis), np.roll(z, 1, axis)
        use = (za > 0) & ((zb <= 0) | (abs(za - z) <= abs(zb - z))); return np.where(use[..., None], a - p, p - b)
    n = np.cross(tangent(1), tangent(0)); n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-12)
    n *= -np.sign((n * p).sum(-1, keepdims=True) + 1e-20); n[z <= 0] = 0; return n
def ao(c, radius=1.2, slices=4, steps=10, most=90):
    """Zasłonięcie otoczenia: postfx_gtao.hlsl z moda (GTAO, Jimenez 2016), tu bez uśredniania w czasie, za to z większą liczbą kierunków."""
    p, n, z = points(c), normals(c), c["odl"]; h, w = z.shape; view = -p / np.maximum(np.linalg.norm(p, axis=-1, keepdims=True), 1e-9)
    focal = w / 2 / c["tan"][0]; px = np.minimum(radius * 1.3 * focal / np.maximum(z, .1), most); yy, xx = np.mgrid[0:h, 0:w]; out = np.zeros((h, w), np.float32)
    noise = np.modf(52.9829189 * np.modf(.06711056 * xx + .00583715 * yy)[0])[0].astype(np.float32)
    for s in range(slices):
        a = (s + noise) * np.pi / slices; ox, oy = np.cos(a), np.sin(a); d = np.stack([ox, -oy, np.zeros_like(ox)], -1)
        ortho = d - (d * view).sum(-1, keepdims=True) * view; axis = np.cross(d, view); axis /= np.maximum(np.linalg.norm(axis, axis=-1, keepdims=True), 1e-9)
        flat = n - axis * (n * axis).sum(-1, keepdims=True); size = np.linalg.norm(flat, axis=-1); cos = np.clip((flat * view).sum(-1) / np.maximum(size, 1e-6), 0, 1)
        g = np.where((ortho * flat).sum(-1) >= 0, 1, -1) * np.arccos(cos); sin = np.sin(g); arcs = []
        for side in (1, -1):
            low = np.cos(g + side * np.pi / 2); top = low.copy()
            for k in range(steps):
                t = ((k + .5) / steps) ** 2; r = np.maximum(t * px, 1.4) * side; qx, qy = np.floor(xx + .5 + r * ox).astype(int), np.floor(yy + .5 + r * oy).astype(int)
                ok = (qx >= 0) & (qy >= 0) & (qx < w) & (qy < h); qx, qy = qx.clip(0, w - 1), qy.clip(0, h - 1); ok &= z[qy, qx] > 0
                e = p[qy, qx] - p; far = np.linalg.norm(e, axis=-1); wt = np.clip((radius * 1.3 - far) / (radius * .6), 0, 1); v = low + ((e * view).sum(-1) / np.maximum(far, 1e-6) - low) * wt
                top = np.where(ok, np.where(v > top, v, top + (v - top) * .1 * wt), top)
            hz = np.arccos(np.clip(top, -1, 1)); hz = g + np.minimum(hz - g, np.pi / 2) if side > 0 else g + np.maximum(-hz - g, -np.pi / 2)
            arcs.append(.25 * (cos + 2 * hz * sin - np.cos(2 * hz - g)))
        out += size * (arcs[0] + arcs[1])
    out = np.clip(out / slices, 0, 1); b = np.pad(out, 2, mode="edge"); out = sum(b[i:i + h, j:j + w] for i in range(5) for j in range(5)) / 25; return np.where(z > 0, out, 1)

WIDOKI = {
    "obraz": ("gotowy obraz", lambda c: c["obraz"]),
    "czern-biel": ("jasność gotowego obrazu", lambda c: luma(c["obraz"])[..., None]),
    "swiatlo": ("światło przed efektami obrazu, ta sama ekspozycja", lambda c: tone(c["swiatlo"], 2)),
    "otoczenie": ("światło bez słońca", lambda c: tone(c["cien"], 3)),
    "slonce": ("samo słońce razem z cieniami", lambda c: tone(np.maximum(c["swiatlo"] - c["cien"], 0), 2)),
    "cienie": ("gdzie dochodzi słońce, bez koloru powierzchni", lambda c: tone(np.maximum(luma(c["swiatlo"] - c["cien"]), 0) / np.maximum(luma(c["rowne"]), .004), .4)[..., None]),
    "kolor": ("kolory w równym świetle, bez słońca i mgły", lambda c: tone(c["rowne"], 1)),
    "oswietlenie": ("samo oświetlenie, bez koloru powierzchni", lambda c: tone(luma(c["swiatlo"]) / np.maximum(luma(c["rowne"]), .004), .4)[..., None]),
    "glebia": ("odległość, 1 m czarne, 1 km białe (wzór z moda)", lambda c: np.where(c["odl"] > 0, np.clip(np.log2(np.maximum(c["odl"], 1e-3)) / np.log2(1000), 0, 1), 1)[..., None]),
    "normalne": ("kierunki powierzchni z głębi (wzór z moda)", lambda c: np.where(c["odl"][..., None] > 0, normals(c) * [.5, .5, -.5] + .5, 0)),
    "ao": ("zasłonięcie otoczenia z głębi (wzór z moda)", lambda c: ao(c)[..., None]),
}

def label(img, text):
    from PIL import ImageDraw, ImageFont
    p = Image.fromarray((np.clip(np.nan_to_num(np.broadcast_to(img, img.shape[:2] + (3,)) if img.shape[-1] == 1 else img[..., :3]), 0, 1) * 255 + .5).astype(np.uint8)); d = ImageDraw.Draw(p)
    try: f = ImageFont.truetype("arial.ttf", max(14, p.height // 32))
    except OSError: f = ImageFont.load_default()
    b = d.textbbox((8, 6), text, font=f); d.rectangle((b[0] - 6, b[1] - 4, b[2] + 6, b[3] + 4), fill=(0, 0, 0)); d.text((8, 6), text, font=f, fill=(255, 255, 255)); return p
def sheet(game, ours, names, path, width=800):
    """Wiersz na widok: gra, nasz silnik, różnica (szare = tak samo, jaśniejsze = u nas jaśniej). Zwraca średnie różnice."""
    rows, numbers = [], {}
    for k in names:
        a, b = (np.asarray(WIDOKI[k][1](c), np.float32) for c in (game, ours)); d = b - a; numbers[k] = {"srednia": float(d.mean()), "rozrzut": float(abs(d).mean())}
        rows.append([label(a, f"gra: {k}"), label(b, f"nasz: {k}"), label(np.clip(.5 + 2 * d.mean(-1, keepdims=True), 0, 1), f"nasz - gra ({numbers[k]['srednia']:+.3f}, śr. błąd {numbers[k]['rozrzut']:.3f})")])
    w = width; h = round(w * rows[0][0].height / rows[0][0].width); out = Image.new("RGB", (3 * w, len(rows) * h))
    for y, r in enumerate(rows):
        for x, p in enumerate(r): out.paste(p.resize((w, h), Image.LANCZOS), (x * w, y * h))
    out.save(path, quality=90); return numbers
