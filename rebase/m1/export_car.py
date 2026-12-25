"""Extracts cars from dngvehicles.sp into viewer/cars/ (for local use only).

    python export_car.py 62 276 148      (the numbers are the cars' spool ids)
"""

import base64
import io
import json
import sys

import common
import numpy as np
from dsfforza.convert import paint
from dsfforza.build import handling
from dsfforza.formats import upvh, vehicles
from dsfforza.formats.chnk import read_root
from dsfforza.game import car_render as cr
from PIL import Image

CARS = common.HERE / "viewer" / "cars"


def b64(data) -> str:
    return base64.b64encode(data).decode()


def png(tex) -> str:
    buf = io.BytesIO()
    Image.fromarray(np.round(tex * 255).astype(np.uint8), "RGBA").save(buf, "PNG")
    return b64(buf.getvalue())


def palettes(spool_id) -> list[dict]:
    with common.ARCHIVE.open("rb") as f:
        full = upvh.entries_for(f, read_root(f).entries, spool_id, None)[0]
        spss = paint.palette_set(f, full)
        entries = [cr.Paint.entry(paint.spsp_params(f, c)) for c in spss.children] if spss else []
    return [
        {"c2": p.c2, "c3": p.c3, "power": p.power, "bias": p.bias, "refl": p.reflection,
         "reflPower": p.reflection_power, "sheen": p.sheen, "sheenPower": p.sheen_power}
        for p in entries
    ]


handling.read_chunk = lambda stream, *_: read_root(stream)  # the list of blocks is read once, not for each car (in a browser each time takes seconds)


def drive_data(spool_id, scene, axle) -> dict:
    """Data for driving: VO3D parameters with the defaults from the exe, and the wheels."""
    host = handling.load_host(common.ARCHIVE, spool_id)
    params = {str(i): float(v) for i, v in handling.EXE_DEFAULTS.items() if isinstance(v, (int, float))}
    params |= {str(i): float(v) for i, v in host.vo3d.params.items() if v is not None}
    wheels = []
    for i, (hub, _) in enumerate(scene.info["hubs"]):  # wheel position with the car at rest
        pts = scene.pos[axle == i].reshape(-1, 3) - hub
        wheels.append({"hub": [float(c) for c in hub], "radius": float(np.hypot(pts[:, 1], pts[:, 2]).max())})
    return {"params": params, "wheels": wheels, "hubY": host.hub_y}


def export(spool_id: int, name: str, klass: str) -> dict:
    scene = cr.load_scene(common.ARCHIVE, spool_id, physical=True)
    hubs = np.array([hub for hub, _ in scene.info["hubs"]])
    # wheel of each triangle (nearest hub) or -1: body
    axle = np.where(scene.info["wheel"], np.linalg.norm(
        scene.pos.mean(axis=1)[:, None] - hubs[None], axis=2).argmin(axis=1), -1)
    textures, tex_index, materials = [], {}, []
    for i, m in enumerate(scene.materials):
        sel = np.flatnonzero(scene.mat == i)
        sel = sel[np.argsort(axle[sel], kind="stable")]
        n = len(sel)
        if not n:
            continue
        v = np.concatenate(
            [scene.pos[sel], scene.nrm[sel], scene.uv[sel], scene.ao[sel][..., None]], axis=2
        ).reshape(-1, 9).astype("<f4")
        t = -1
        if m.texture is not None:
            t = tex_index.setdefault(id(m.texture), len(textures))
            if t == len(textures):
                textures.append(png(m.texture))
        s = m.shading
        mat_name = m.name.replace("\\", "/").rsplit("/", 1)[-1]
        # GLOBAL_props*: a color sheet of decals with rs_alphablendenable (confirmed in
        # the files). car_render takes it for a one-channel texture, so that is corrected here.
        decal = "global_props" in mat_name.lower()
        materials.append({
            "name": mat_name, "program": "decal" if decal else m.program, "tex": t,
            "packed": m.packed and not decal, "inside": bool(scene.inside[sel].all()), "tris": n,
            "groups": [[int(k), int(np.argmax(axle[sel] == k)), int((axle[sel] == k).sum())]
                       for k in np.unique(axle[sel])],  # [wheel, first triangle, count]
            # highlight strength on the scale of the game's shaders
            "spec": s.highlight / cr.DSF_SPECULAR if s else 0, "specPower": s.power if s else 1,
            "specMask": (s.spec_mask or "") if s else "", "reflect": s.reflect if s and not decal else 0,
            "f0": s.f0 if s else 0, "fresnelPower": s.fresnel_power if s else 1,
            "color": [float(c) for c in m.colour], "verts": b64(v.tobytes()),
        })
    lo, hi = scene.pos.reshape(-1, 3).min(0), scene.pos.reshape(-1, 3).max(0)
    car = {"id": spool_id, "name": name, "class": klass, "tris": int(len(scene.pos)),
           "min": lo.tolist(), "max": hi.tolist(), "paints": palettes(spool_id),
           "drive": drive_data(spool_id, scene, axle), "materials": materials, "textures": textures}
    (CARS / f"{spool_id}.js").write_text("window.CAR=" + json.dumps(car) + ";", encoding="utf-8")
    print(f"{spool_id} {name}: {len(scene.pos)} triangles, {len(materials)} materials, "
          f"{len(textures)} textures, {len(car['paints'])} paints, size {np.round(hi - lo, 2).tolist()} m")
    return {"id": spool_id, "name": name}


def noise() -> bytes:
    """Film grain, 128x128: found by its id (the one Driver.exe asks for); the three channels are the same picture."""
    data = (common.GAME / "media/SfxMisc.fchunk").read_bytes()
    dds = data.index(b"DDS ", data.index(bytes.fromhex("001312036ed5222b")))
    return Image.open(io.BytesIO(data[dds : dds + 128 + 128 * 128 // 2])).convert("RGB").getchannel("G").tobytes()


def main():
    CARS.mkdir(parents=True, exist_ok=True)
    known = {v.spool_id: v for v in vehicles.load(common.ARCHIVE)[0] if v.kind == 0}
    done = [export(i, known[i].model.replace("_", " "), known[i].vehc.name) for i in map(int, sys.argv[1:])]
    lut = np.round(np.transpose(cr.grade_lut(), (2, 1, 0, 3)) * 255).astype(np.uint8)  # [b][g][r]
    (CARS / "index.js").write_text(
        "window.CARS=" + json.dumps(done) + f";window.LUT='{b64(lut.tobytes())}';window.NOISE='{b64(noise())}';", encoding="utf-8")


if __name__ == "__main__":
    main()
