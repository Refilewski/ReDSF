"""Saves the collision of the cells in viewer/city/city.json to viewer/city/collision.* (for local use only).

    python export_collision.py        (run m2/export_city.py first)

GRTD (surface: roads, pavements, steep walls) is copied unchanged and read by collision.js.
GEPM (solids: building walls, pillars) is converted to world axes.
"""

import importlib.util
import json
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("common", HERE.parent / "m2" / "common.py")
common = importlib.util.module_from_spec(spec)
spec.loader.exec_module(common)

import numpy as np  # noqa: E402
from dsfworld.formats.archive import Archive  # noqa: E402

OUT = HERE.parent / "m1" / "viewer" / "city"
BOX = 16  # f32 numbers per solid: type, centre, three axes, half sizes


def boxes(data: bytes, cx: float, cz: float) -> np.ndarray:
    """GEPM: solids relative to the middle of the cell, each with a 4x4 matrix and half sizes."""
    _, count, _, first = struct.unpack_from("<4I", data, 0x10)
    at, out = 0x10 + first, []
    for _ in range(count):
        size, body = struct.unpack_from("<2I", data, at)
        assert size == body + 0x10 and body % 0x60 == 0
        for o in range(at + 0x10, at + size, 0x60):
            m = np.frombuffer(data, "<f4", 16, o).reshape(4, 4)
            kind = struct.unpack_from("<I", data, o + 0x44)[0]
            half = np.frombuffer(data, "<f4", 3, o + 0x50)
            out.append([kind, m[3, 0] + cx, m[3, 1], m[3, 2] + cz, *m[:3, :3].ravel(), *half])
        at += size
    assert at == len(data), "GEPM: the end of the models does not match the end of the block"
    return np.array(out, "<f4").reshape(-1, BOX)


def main():
    want = {c["name"] for c in json.loads((OUT / "city.json").read_text(encoding="utf-8"))["cells"] if c["near"]}
    archive, cells, blob = Archive(common.MAP), [], bytearray()
    for r in archive.regions():
        if r.name not in want:
            continue
        cell = archive.cell(r)
        terrain = archive.nonr(r, "GRTD")
        solid = boxes(archive.nonr(r, "GEPM"), cell.min_x + 256, cell.min_z + 256)
        entry = {"name": r.name, "min": [cell.min_x, cell.min_z], "terrain": [len(blob), len(terrain)]}
        blob += terrain + b"\0" * (-len(terrain) % 4)
        entry["boxes"] = [len(blob), len(solid)]
        blob += solid.tobytes()
        cells.append(entry)
        print(f"{r.name}: surface {len(terrain):,} B, solids {len(solid)} "
              f"(types {sorted(set(solid[:, 0].astype(int)))})")
    (OUT / "collision.bin").write_bytes(blob)
    (OUT / "collision.json").write_text(json.dumps({"cells": cells}), encoding="utf-8")
    print(f"{len(cells)} of {len(want)} cells, {len(blob):,} B")


if __name__ == "__main__":
    main()
