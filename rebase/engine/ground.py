"""Makes src/maps/ground-*.png for the Modern look: what grass, rock and earth look like close by, and how large stretches of land change their colour, from Poly Haven (CC0, https://polyhaven.com).

    python ground.py FOLDER      in it NAME.jpg (Diffuse, 1k) and, for the near ones, NAME_high.jpg (Displacement, 1k)

Only the difference from the mean colour is kept: the city keeps the colours of the game. Red, green, blue: the square root of colour / mean / 4, so .5 is no change. Alpha: height."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image

SETS = {"grass": ("forrest_ground_01", 1024, .55), "rock": ("rock_face_03", 1024, .6), "earth": ("dry_ground_rocks", 512, .6), "wide": ("aerial_grass_rock", 512, .45), "far": ("aerial_rocks_02", 512, .5)}  # picture, size, how much of its colour (the rest is only light and dark)


def main(folder):
    for name, (own, side, colour) in SETS.items():
        c = np.asarray(Image.open(folder / f"{own}.jpg").convert("RGB").resize((side, side), Image.BOX)).astype("f4") / 255; c = np.where(c < .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4); q = c / c.mean((0, 1)); grey = q.mean(-1, keepdims=True); q = grey + (q - grey) * colour
        if name in ("wide", "far", "grass"):  # what changes slowly would be seen again at every repeat
            f = np.fft.fftfreq(side) * side; low = np.hypot(f[:, None], f[None]) < (3 if name != "grass" else 5); slow = np.fft.ifft2(np.fft.fft2(q, axes=(0, 1)) * low[..., None], axes=(0, 1)).real; q = q / np.maximum(slow, .3) ** .8
        q = np.sqrt(np.clip(q, 0, 4) / 4); q *= .5 / q.mean((0, 1)); high = folder / f"{own}_high.jpg"; h = np.asarray(Image.open(high).convert("L").resize((side, side), Image.BOX)).astype("f4") / 255 if high.is_file() else np.full((side, side), .5, "f4")
        if high.is_file(): h = np.clip((h - h.mean()) / (4 * h.std()) + .5, 0, 1)
        out = Path(__file__).resolve().parent / "src" / "maps" / f"ground-{name}.png"; Image.fromarray((np.clip(np.dstack((q, h)), 0, 1) * 255 + .5).astype("u1")).save(out, optimize=True); print(f"{name:6} {out.stat().st_size >> 10} KB, spread {q.std():.3f}")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
