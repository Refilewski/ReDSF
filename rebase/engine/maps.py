"""Makes src/maps/*.png, the roughness and the small slopes of real materials, from sets of ambientCG (CC0 1.0, https://ambientcg.com).

    python maps.py FOLDER      the unpacked 1K-JPG sets lie in it: Asphalt031_1K-JPG_Roughness.jpg, ..._NormalGL.jpg, ..._Displacement.jpg

Red: roughness. Green, blue: slope to the right and up, 0.5 is flat, 0 and 1 are 45 degrees. The colours of the sets are not used, the city keeps the game's.
The joints of bricks and planks and the ribs of sheet metal are taken out: the game has painted its own on the walls, and two patterns would not meet.
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageFilter

SETS = {"asphalt": "Asphalt031", "pavement": "Concrete048", "concrete": "Concrete046", "brick": "Bricks105", "plaster": "Plaster002", "planks": "Planks010", "metal": "CorrugatedSteel005"}
JOINTS = {"brick": .70, "planks": .44}  # below this height is a joint
SIDE = 512


def main(folder):
    out = Path(__file__).resolve().parent / "src" / "maps"; out.mkdir(exist_ok=True)
    for name, own in SETS.items():
        def read(kind, mode): return np.asarray(Image.open(folder / f"{own}_1K-JPG_{kind}.jpg").convert(mode)).astype("f4") / 255
        rough, high, n = read("Roughness", "L"), read("Displacement", "L"), read("NormalGL", "RGB") * 2 - 1
        slope = -n[..., :2] / np.maximum(n[..., 2:], .2)
        if name == "metal": slope[:] = 0
        if name in JOINTS:
            mask = Image.fromarray(((high < JOINTS[name]) * 255).astype("u1")).filter(ImageFilter.MaxFilter(15)).filter(ImageFilter.GaussianBlur(4))
            k = np.asarray(mask).astype("f4") / 255; rough = rough * (1 - k) + np.median(rough[k < .02]) * k; slope = slope * (1 - k[..., None])
        px = np.dstack((rough, np.clip(slope * .5 + .5, 0, 1))); h, w, _ = px.shape; f = w // SIDE; px = px[:h // f * f].reshape(h // f, f, w // f, f, 3).mean((1, 3))
        if h < w: px = np.concatenate((px, px))  # a set twice as wide as high
        Image.fromarray((px * 255 + .5).astype("u1")).save(out / f"{name}.png", optimize=True)
        print(f"{name:9} roughness {px[..., 0].mean():.2f} +- {px[..., 0].std():.3f}, slope {(slope ** 2).sum(-1).mean() ** .5:.3f}, {(out / f'{name}.png').stat().st_size >> 10} KB")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
