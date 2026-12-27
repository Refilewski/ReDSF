"""Height map of the facade atlas for [Windows] Relief: ledges, window frames, boards, bricks and joints.

python -I mod/tools/facade-relief.py <dump of the atlas 67A8DA72_4096x4096_DXT5.dds> <result, for example dsf_enhanced/facade_height.dds>

The game has no height maps, so the height is guessed from the drawing of a tile (112 px, it wraps), in metres above the wall:
  ledge   a light edge on top and a dark one below (the light comes from above): brightness summed up from top to bottom
  frame   what lies next to glass or between panes and has another colour than the wall: stands out
  stripe  bands of sheet metal and balusters: light ones higher, dark ones lower
  joint   a narrow dark line: sunk in
Result: A8L8 with mip levels, L = depth below the highest point (0..1 = RANGE metres), A = mask of the glass from the alpha of the atlas.
It holds data from the game: the file stays in the game's folder, not in the repository.
"""
import struct
import sys

import numpy as np
from PIL import Image

N, RIM = 112, 8
UP, DOWN = 0.10, 0.03          # highest above the wall and deepest below it, in metres
RANGE = UP + DOWN              # the same in src/window_parallax.h (RELIEF_RANGE)
fy = np.fft.fftfreq(N)[:, None] * 2 * np.pi
fx = np.fft.fftfreq(N)[None, :] * 2 * np.pi


def filtered(x, h):
    return np.fft.ifft2(np.fft.fft2(x) * h).real


def gauss(x, sy, sx=None):
    return filtered(x, np.exp(-0.5 * ((fy * sy) ** 2 + (fx * (sy if sx is None else sx)) ** 2)))


def window(x, r, f):
    """min or max over a square (2r+1), wrapping"""
    for axis_ in (1, 2):
        x = f([np.roll(x, i, axis_) for i in range(-r, r + 1)], axis=0)
    return x


def line(x, n):
    """keeps only what goes on for n pixels across or down"""
    w = []
    for axis_ in (1, 2):
        y = np.min([np.roll(x, i, axis_) for i in range(n)], axis=0)
        w.append(np.max([np.roll(y, -i, axis_) for i in range(n)], axis=0))
    return np.maximum(*w)


def smooth(x, a, b):
    t = ((x - a) / (b - a)).clip(0, 1)
    return t * t * (3 - 2 * t)


def heights(rgba):
    """[n, 112, 112, 4] 0..255 -> height in metres and mask of the glass 0..1"""
    c = rgba[..., :3].astype("f4") / 255
    glass = (rgba[..., 3].astype("f4") / 255 * 5 - 2.75).clip(0, 1)     # like GLASS in the shader
    glass = np.where(window(window(glass, 1, np.min), 1, np.max) > 0.2, glass, 0)   # without single pixels
    lum = np.log2(c @ np.array([0.3, 0.59, 0.11], "f4") + 0.03)
    lum = np.where(glass > 0.5, np.median(lum, axis=(1, 2))[:, None, None], lum)  # a drawing in the glass is not the wall
    weight = 1 - glass

    # the wall = the most common colour outside the glass
    lab = np.stack([lum, c[..., 0] - c[..., 1], c[..., 1] - c[..., 2]], 3)
    wall = np.stack([np.stack([np.median(lab[i][..., k][weight[i] > 0.5]) if (weight[i] > 0.5).sum() > 50 else 0 for k in range(3)]) for i in range(len(c))])
    differs = np.sqrt((((lab - wall[:, None, None]) * np.array([1, 7, 7], "f4")) ** 2).sum(3))

    # joint: darker than what closes over it within 2 px; the noise of plaster stays below the limit
    noise = np.median(np.abs(lum - gauss(lum, 1.5)), axis=(1, 2))[:, None, None]
    joint = window(window(lum, 2, np.max), 2, np.min) - lum
    joint = line(smooth(joint, 0.08 + 1.5 * noise, 0.40 + 1.5 * noise) * weight, 9)

    near = window((glass > 0.5).astype("f4"), 5, np.max) * weight
    frame = near * smooth(gauss(differs, 0.7), 0.25, 0.7)
    between = window(window((glass > 0.5).astype("f4"), 4, np.max), 4, np.min) * weight   # glazing bars
    frame = np.maximum(frame, between)

    # ledge: dh/dy = brightness against the surroundings, smoothed across; up to about 20 px
    bare = lum + (np.median(lum, axis=(1, 2))[:, None, None] - lum) * frame      # the frame has a height of its own
    band = gauss(bare - gauss(bare, 9), 0.7, 5)
    k = 1 / 7
    ledge = filtered(band, -1j * fy / (fy ** 2 + k ** 2))      # a sum that fades, towards the bottom of the picture
    ledge = (ledge - np.median(ledge, axis=(1, 2))[:, None, None]) * weight
    ledge = np.sign(ledge) * smooth(np.abs(ledge), 0.10, 1.1)

    stripe = gauss(lum, 0.6) - gauss(lum, 4)
    stripe = np.sign(stripe) * smooth(np.abs(stripe), 0.08 + 2 * noise, 0.6 + 2 * noise) * weight

    h = 0.05 * frame + 0.07 * ledge.clip(0, 1) - 0.015 * (-ledge).clip(0, 1) + 0.022 * stripe - 0.028 * joint
    h = np.where(glass > 0.5, 0, h)
    return gauss(h.clip(-DOWN, UP), 0.7).clip(-DOWN, UP), gauss(glass, 0.5).clip(0, 1)   # no jagged edges


def main():
    im = np.asarray(Image.open(sys.argv[1]).convert("RGBA"))
    assert im.shape == (4096, 4096, 4), im.shape
    tiles = im.reshape(32, 128, 32, 128, 4).transpose(0, 2, 1, 3, 4).reshape(1024, 128, 128, 4)[:, RIM:-RIM, RIM:-RIM]
    out = np.empty((1024, 128, 128, 2), "f4")
    for i in range(0, 1024, 64):
        h, glass = heights(tiles[i:i + 64])
        x = np.stack([(UP - h) / RANGE, glass], 3)
        out[i:i + 64] = np.pad(x, ((0, 0), (RIM, RIM), (RIM, RIM), (0, 0)), "wrap")
    a = out.reshape(32, 32, 128, 128, 2).transpose(0, 2, 1, 3, 4).reshape(4096, 4096, 2)
    levels = []
    while True:
        levels.append(np.rint(a * 255).astype("u1"))
        if a.shape[0] <= 32:
            break           # a tile has no smaller levels
        a = a.reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 2).mean((1, 3))
    with open(sys.argv[2], "wb") as f:
        f.write(struct.pack("<4s7I44x2I4s5I5I", b"DDS ", 124, 0x2100F, 4096, 4096, 8192, 0, len(levels), 32, 0x20001, b"\0" * 4, 16, 0xFF, 0, 0, 0xFF00,
                            0x401008, 0, 0, 0, 0))
        for p in levels:
            f.write(p.tobytes())
    print(f"{sys.argv[2]}: {len(levels)} levels, mean height {UP - RANGE * out[..., 0].mean():.4f} m")


if __name__ == "__main__":
    main()
