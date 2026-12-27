"""Pictures from the files of the bridge and of our engine; every view is worked out in the same way for both."""
import struct
import numpy as np
from PIL import Image

def load(path):
    """An array [row, column, channel]: 8 bits as 0-1 in the order RGB, 16F and 32F as they are"""
    with open(path, "rb") as f: d = f.read()
    magic, w, h, kind, each = struct.unpack_from("<5I", d)
    if magic != 0x4F465344: raise ValueError(f"{path}: not a file of the bridge")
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
    raise ValueError(f"{path}: unknown format {kind}")

DRAW = np.dtype([("ps", "<u4"), ("vs", "<u4"), ("prims", "<u4"), ("srgb_write", "<u4"), ("p", "<f4", (64, 4)), ("v", "<f4", (64, 4)), ("t", [("size", "<u4"), ("format", "<u4"), ("srgb", "<u4"), ("filter", "<u4"), ("bias", "<f4")], 8)])
def draws(path):
    """State of every draw of a pass (a .state file from the bridge): shaders (FNV-1a as in gpch.py), constants p and v, textures"""
    return np.fromfile(path, DRAW)

def save(img, path, width=None):
    img = np.clip(np.nan_to_num(img), 0, 1)
    if img.shape[-1] == 1: img = np.repeat(img, 3, -1)
    p = Image.fromarray((img[..., :3] * 255 + .5).astype(np.uint8))
    if width and p.width > width: p = p.resize((width, round(p.height * width / p.width)), Image.LANCZOS)
    p.save(path); return path

# ---- Views. Input: a description of a frame {picture, light, nosun, even: [h, w, 3]; dist: [h, w] in metres, 0 = sky; tan: (horizontal, vertical)} ----
def half(a, k=2):
    """Smaller by averaging, the same for both pictures"""
    h, w = a.shape[0] // k * k, a.shape[1] // k * k; a = a[:h, :w]
    return a.reshape(h // k, k, w // k, k, -1).mean((1, 3)).reshape((h // k, w // k) + a.shape[2:])
def luma(a): return a[..., :3] @ np.float32([.2126, .7152, .0722])
def tone(a, k=1.0): return np.clip(a * k, 0, 1) ** (1 / 2.2)
def points(c):
    """Points as the camera sees them (x right, y up, z into the picture), like ViewPosition in the mod"""
    h, w = c["dist"].shape; x = ((np.arange(w) + .5) / w * 2 - 1) * c["tan"][0]; y = (1 - (np.arange(h) + .5) / h * 2) * c["tan"][1]; z = c["dist"]
    return np.stack([x[None] * z, y[:, None] * z, z], -1).astype(np.float32)
def normals(c):
    """postfx_prepass.hlsl of the mod: the tangent to the neighbour with the closer depth"""
    p = points(c); z = c["dist"]
    def tangent(axis):
        a, b = np.roll(p, -1, axis), np.roll(p, 1, axis); za, zb = np.roll(z, -1, axis), np.roll(z, 1, axis)
        use = (za > 0) & ((zb <= 0) | (abs(za - z) <= abs(zb - z))); return np.where(use[..., None], a - p, p - b)
    n = np.cross(tangent(1), tangent(0)); n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-12)
    n *= -np.sign((n * p).sum(-1, keepdims=True) + 1e-20); n[z <= 0] = 0; return n
def ao(c, radius=1.2, slices=4, steps=10, most=90):
    """Ambient occlusion: postfx_gtao.hlsl of the mod (GTAO, Jimenez 2016), here without averaging over time but with more directions"""
    p, n, z = points(c), normals(c), c["dist"]; h, w = z.shape; view = -p / np.maximum(np.linalg.norm(p, axis=-1, keepdims=True), 1e-9)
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

VIEWS = {
    "picture": ("the finished picture", lambda c: c["picture"]),
    "grey": ("brightness of the finished picture", lambda c: luma(c["picture"])[..., None]),
    "light": ("light before the effects of the picture, the same exposure", lambda c: tone(c["light"], 2)),
    "ambient": ("light without the sun", lambda c: tone(c["nosun"], 3)),
    "sun": ("the sun alone, with shadows", lambda c: tone(np.maximum(c["light"] - c["nosun"], 0), 2)),
    "shadows": ("where the sun reaches, without the colour of surfaces", lambda c: tone(np.maximum(luma(c["light"] - c["nosun"]), 0) / np.maximum(luma(c["even"]), .004), .4)[..., None]),
    "colour": ("colours in even light, without sun and fog", lambda c: tone(c["even"], 1)),
    "lighting": ("lighting alone, without the colour of surfaces", lambda c: tone(luma(c["light"]) / np.maximum(luma(c["even"]), .004), .4)[..., None]),
    "depth": ("distance, 1 m black, 1 km white (formula of the mod)", lambda c: np.where(c["dist"] > 0, np.clip(np.log2(np.maximum(c["dist"], 1e-3)) / np.log2(1000), 0, 1), 1)[..., None]),
    "normals": ("directions of surfaces from depth (formula of the mod)", lambda c: np.where(c["dist"][..., None] > 0, normals(c) * [.5, .5, -.5] + .5, 0)),
    "ao": ("ambient occlusion from depth (formula of the mod)", lambda c: ao(c)[..., None]),
}

def label(img, text):
    from PIL import ImageDraw, ImageFont
    p = Image.fromarray((np.clip(np.nan_to_num(np.broadcast_to(img, img.shape[:2] + (3,)) if img.shape[-1] == 1 else img[..., :3]), 0, 1) * 255 + .5).astype(np.uint8)); d = ImageDraw.Draw(p)
    try: f = ImageFont.truetype("arial.ttf", max(14, p.height // 32))
    except OSError: f = ImageFont.load_default()
    b = d.textbbox((8, 6), text, font=f); d.rectangle((b[0] - 6, b[1] - 4, b[2] + 6, b[3] + 4), fill=(0, 0, 0)); d.text((8, 6), text, font=f, fill=(255, 255, 255)); return p
SHARP = 26  # pixels in one degree of sight: a picture 1280 wide that fills a screen 60 cm wide, seen from 70 cm
def seen(a, b):
    """NVIDIA FLIP: how much of the difference a person notices when the two pictures swap places. (map for people: black nothing, yellow a lot; mean 0-1)"""
    import flip_evaluator
    a, b = (np.array(np.broadcast_to(np.clip(np.nan_to_num(v), 0, 1), v.shape[:2] + (3,)), np.float32, order="C") for v in (a, b))
    m, mean, _ = flip_evaluator.evaluate(a, b, "LDR", parameters={"ppd": SHARP}); return np.asarray(m, np.float32), float(mean)
def sheet(game, ours, names, path, width=800):
    """A row for each view: game, ours, difference (grey = the same, lighter = ours is lighter), what the eye notices. Returns {view: (mean difference, mean error, FLIP)}"""
    rows, numbers = [], {}
    for k in names:
        a, b = (np.asarray(VIEWS[k][1](c), np.float32) for c in (game, ours)); d = b - a; m, eye = seen(a, b); numbers[k] = float(d.mean()), float(abs(d).mean()), eye
        rows.append([label(a, f"game: {k}"), label(b, f"ours: {k}"), label(np.clip(.5 + 2 * d.mean(-1, keepdims=True), 0, 1), f"ours - game ({numbers[k][0]:+.3f}, mean error {numbers[k][1]:.3f})"), label(m, f"noticed by the eye (FLIP {eye:.3f})")])
    w = width; h = round(w * rows[0][0].height / rows[0][0].width); out = Image.new("RGB", (4 * w, len(rows) * h))
    for y, r in enumerate(rows):
        for x, p in enumerate(r): out.paste(p.resize((w, h), Image.LANCZOS), (x * w, y * h))
    out.save(path, quality=90); return numbers
