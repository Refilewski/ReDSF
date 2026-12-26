"""Exports a piece of the city from san_francisco.dngc for a WebGL2 page.

    python export_city.py [--at X Z] [--cells N] [--far N]

Around a point (by default the start of the ambulance mission) it takes N x N cells of 512 m in full
detail and a wider ring with plain building shapes. Output goes to ../m1/viewer/city/ (outside the
repo): city.bin (vertices, indices), city.json (description) and the original DDS textures.

Vertex, 32 bytes:
    +0  float32 x3  position in the game's world (metres)
    +12 float16 x4  uv, uv2
    +20 float16 x2  uv3
    +24 int8    x4  normal; w: height of the leaf in the crown
    +28 uint8   x4  depends on the kind: sky light, sun, atlas tile x, y or blend weight
"""

from __future__ import annotations

import argparse
import json
import re
import struct
import time
from collections import Counter

import common
import numpy as np
from dsfworld import materials
from dsfworld.formats import gebi, modl
from dsfworld.formats.archive import Archive, kid, walk

OUT = common.HERE.parent / "m1/viewer/city"
CELL = 512.0
ATLAS = 0x000000C80003FFFC  # the only 4096 texture: atlas of 32 x 32 facade tiles
VERTEX = np.dtype(
    [("pos", "<f4", 3), ("uv", "<f2", 4), ("uv3", "<f2", 2), ("nrm", "i1", 4), ("light", "u1", 4)]
)
# Where the material takes its light from; read from the constant names in its GPU program
VERTEX_LIGHT, REGION_MAP, TOP_MAP, ONE_SAMPLE, UNLIT, OPEN_SKY = range(6)


class Material:
    """MACO parameters needed for drawing and the kind of lighting from the first technique."""

    def __init__(self, a: Archive, maco, path: str, programs: dict):
        self.path = path
        marc = next(c for c in maco.children if c.tag == "MARC")
        self.values: dict[str, tuple] = {}
        for p in (c for c in marc.children if c.tag == "MARP"):
            b = a.read(p)
            kind = struct.unpack_from("<I", b, 48)[0]
            name = b[:32].split(b"\0")[0].decode()
            raw = b[32:48]
            self.values[name] = (
                struct.unpack_from("<Q", raw) if kind == 9
                else struct.unpack("<4f", raw) if kind in (1, 3)
                else struct.unpack("<4I", raw)
            )
        gpch = programs[struct.unpack_from("<Q", a.read(kid(marc, "MARH")), 16)[0]]
        names = set(re.findall(rb"[gs]_[A-Za-z0-9_]+", a.read(kid(gpch, "GPPM"))))
        self.leaf = False  # set by the buffer layout: leaves turned to the camera
        if b"g_vLightMapSingleSample" in names:
            self.light = ONE_SAMPLE
        elif b"g_samLightMap" in names:
            self.light = TOP_MAP if b"g_vLightMapOffsetScale" in names else REGION_MAP
        elif b"s_LightDirectionalDirection" in names:
            self.light = OPEN_SKY  # flyovers, water, far terrain: sun from the normal, no map
        elif b"s_LightDirectionalColour" in names:
            self.light = VERTEX_LIGHT
        else:
            self.light = UNLIT

    def get(self, name: str, default=0.0) -> float:
        return self.values.get(name, (default,))[0]

    def vec(self, name: str, default) -> list[float]:
        return [round(x, 5) for x in self.values.get(name, default)]


def pad_uv(v: np.ndarray, width: int) -> np.ndarray:
    out = np.zeros((len(v), width), np.float32)
    out[:, : min(width, v.shape[1])] = v[:, :width]
    return out


class Exporter:
    def __init__(self, a: Archive):
        self.a = a
        g = a.global_region()
        self.paths = materials.load(a, {}).paths
        self.gegr = modl.load(a, g)
        programs = {a.uid(e): e for e in walk(g, "GPCH")}
        self.materials = {}
        for m in walk(g, "MACO"):
            uid = a.uid(m)
            self.materials[uid] = Material(a, m, self.paths[uid], programs)
        self.textures = {a.uid(t): t for t in walk(g, "TEXC")}
        self.used_textures: set[int] = set()
        self.draws, self.stats = [], Counter()
        self.vertices: list[np.ndarray] = []
        self.indices: list[np.ndarray] = []
        self.vertex_count = self.index_count = 0

    # -- one submodel, local axes ---------------------------------------------------

    def local(self, lib: modl.Library, sub, mat: Material) -> tuple[np.ndarray, np.ndarray]:
        used, tri = modl.submodel_indices(lib, sub)
        vb = lib.vbs[sub.vb]
        attr = lambda s: None if (x := vb.attribute(s)) is None else x[used]  # noqa: E731
        v = np.zeros(len(used), VERTEX)
        pos, uv, nrm = attr(modl.POSITION), attr(modl.UV0), attr(modl.NORMAL)
        if pos.dtype.kind == "f" and nrm is not None and nrm.dtype.kind == "f":
            mat.leaf = True
            # flat leaf turned to the camera: POSITION = uv, angle, size; NORMAL.yzw = centre
            v["pos"] = nrm[:, 1:4]
            v["uv"] = pos
            return v, tri
        v["pos"] = pos[:, :3].astype(np.float32) * (modl.POSITION_SCALE if pos.dtype.kind == "i" else 1)
        if uv is not None:
            v["uv"] = pad_uv(uv, 4)
        uv1 = attr(modl.UV1)
        if uv1 is not None:
            v["uv3"] = uv1[:, :2]
        elif "g_vec4LinesRepeatingUV" in mat.values:  # lines on the road: uv moved and scaled
            k = np.array(mat.values["g_vec4LinesRepeatingUV"], np.float32)
            v["uv3"] = (uv[:, :2].astype(np.float32) + k[2:]) * k[:2]
        if nrm is not None and nrm.dtype.kind == "u":
            v["nrm"][:, :3] = np.clip(nrm[:, :3].astype(np.int16) - 128, -127, 127)
            v["light"][:, 2] = nrm[:, 3]  # blend weight of two terrain textures
        elif nrm is None:
            v["nrm"][:, 1] = 127  # hedges: the game lights the whole bush evenly
        if mat.light == VERTEX_LIGHT:
            c = attr(modl.COLOUR)
            if c is None and sub.vb2 in lib.vbs:
                c = lib.vbs[sub.vb2].attribute(modl.COLOUR)[used - sub.base_vertex + sub.vb2_base]
            if c is None:
                self.stats["no light in the vertices"] += 1
                c = np.tile(np.array([255, 128, 128, 128], np.uint8), (len(used), 1))
            f = c.astype(np.float32) / 127.5 - 1
            v["light"][:, :2] = np.abs(f[:, :2]) * 255
            ny = np.sqrt(np.clip(1 - f[:, 2] ** 2 - f[:, 3] ** 2, 0, 1)) * np.sign(f[:, 0])
            v["nrm"][:, :3] = np.stack([f[:, 2], ny, f[:, 3]], 1) * 127
        if mat.get("g_texDiffuseMap") == ATLAS:
            tile = pos[:, 3].astype(np.int32)
            v["light"][:, 2], v["light"][:, 3] = (tile >> 8) & 31, (tile & 255) & 31
        bad = ~np.isfinite(v["uv"]).all(1)
        if bad.any():
            self.stats["vertices with uv = inf in the game file"] += int(bad.sum())
            v["uv"][~np.isfinite(v["uv"])] = 0
        return v, tri

    # -- cell -------------------------------------------------------------------------

    def cell(self, region, cell, instances, lib, *, near: bool) -> None:
        cache: dict[int, tuple] = {}
        groups: dict[int, list] = {}
        for inst in instances:
            part = lib.parts.get(inst.model_uid)
            if part is None:
                self.stats["instances without a model"] += 1
                continue
            m = inst.matrix
            mirrored = np.linalg.det(m[:3, :3]) < 0
            inverse = np.linalg.inv(m[:3, :3]).T
            origin = [(m[3, 0] - cell.min_x + 44) / 600, (m[3, 2] - cell.min_z + 44) / 600]
            # LOD lists complement each other (trunk in mask 2, crown in mask 6); mask 1 is the far replacement
            for su in (s for lod in part.lods if lod.mask != 1 for s in lod.submodels):
                sub = lib.submodels.get(su)
                if sub is None:
                    self.stats["missing submodel"] += 1
                    continue
                mat = self.materials[sub.material]
                if mat.path.startswith("occluder"):
                    continue
                if su not in cache:
                    cache[su] = self.local(lib, sub, mat)
                src, tri = cache[su]
                v = src.copy()
                v["pos"] = src["pos"] @ m[:3, :3].astype(np.float32) + m[3, :3].astype(np.float32)
                if mat.leaf:
                    scale = float(inst.scale[1])
                    v["uv"][:, 3] *= scale
                    centre, low = mat.get("g_fTreeCenterAltitude"), mat.get("g_fLeavesAltitude")
                    d = v["pos"] - (m[3, :3] + centre * m[1, :3]).astype(np.float32)
                    d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-3)
                    v["nrm"][:, :3] = d * 127
                    height = (v["pos"][:, 1] - m[3, 1] - scale * low) / max(scale * (centre - low), 0.1)
                    v["nrm"][:, 3] = np.clip(height, 0, 1) * 127
                else:
                    n = src["nrm"][:, :3].astype(np.float32) @ inverse.astype(np.float32)
                    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-3)
                    v["nrm"][:, :3] = n * 127
                if mat.light == ONE_SAMPLE:
                    v["uv3"] = origin
                groups.setdefault(sub.material, []).append((v, tri[:, ::-1] if mirrored else tri))
        for uid, chunks in groups.items():
            base, tris = 0, []
            for v, t in chunks:
                tris.append(t + base)
                base += len(v)
            verts, index = np.concatenate([c[0] for c in chunks]), np.concatenate(tris).astype(np.uint32)
            lo, hi = verts["pos"].min(0), verts["pos"].max(0)
            self.draws.append({
                "cell": region.name, "material": f"{uid:016x}", "first": self.index_count, "count": index.size,
                "base": self.vertex_count, "min": lo.round(2).tolist(), "max": hi.round(2).tolist(), "near": near,
            })
            self.vertices.append(verts)
            self.indices.append(index.reshape(-1) + self.vertex_count)
            self.vertex_count += len(verts)
            self.index_count += index.size
            self.stats["triangles, detail" if near else "triangles, far"] += len(index)

    def save_dds(self, name: str, texc) -> None:
        (OUT / f"{name}.dds").write_bytes(self.a.read(kid(texc, "DXTC")))

    def material_json(self, uid: int) -> dict:
        m = self.materials[uid]
        tex = {}
        for key, name in (("diffuse", "g_texDiffuseMap"), ("diffuse2", "g_texDiffuseMap2"), ("lines", "g_texLines"),
                          ("marks", "g_texRoadMarkings"), ("detail", "g_texClosedupDetailedMap")):
            t = m.values.get(name, (0,))[0]
            if t in self.textures:
                tex[key] = f"{t:016x}"
                self.used_textures.add(t)
        return {
            "path": m.path, "light": m.light, "leaf": m.leaf, "tex": tex,
            "atlas": m.values.get("g_texDiffuseMap", (0,))[0] == ATLAS,
            "alphaRef": round(m.get("g_hAlphaTestRefValue", -1.0), 4),
            "blend": m.values.get("rs_alphablendenable", (0, 0))[1] == 1 and "trafficlight" not in m.path,
            "detailUv": m.vec("g_vecClosedupDetailedMapParams", (1, 1, 1, 0)),
            "linesTint": m.vec("g_vec3LinesTint", (1, 1, 1, 0))[:3],
            "spec": [m.get("g_hSpecularPower", 0), m.get("g_hSecondSpecularIntensity", 0), m.get("g_hSecondSpecularPower", 0)],
            "fade": [m.get("g_fadeDistanceMin", 0), m.get("g_fadeDistanceMax", 0)],
        }


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--at", type=float, nargs=2, default=(-432.667, 2009.081), metavar=("X", "Z"))
    p.add_argument("--cells", type=int, default=3, help="side of the square in full detail, in cells")
    p.add_argument("--far", type=int, default=9, help="side of the square with plain shapes, in cells")
    args = p.parse_args()
    t0 = time.time()
    OUT.mkdir(parents=True, exist_ok=True)
    a = Archive(common.MAP)
    x = Exporter(a)
    cx, cz = (np.floor((v + CELL / 2) / CELL) * CELL for v in args.at)  # cell centres lie every 512 m
    base = gebi.parse(a.nonr(a.global_region(), "GEBI")).instances
    cells = []
    for r in a.regions():
        c = a.cell(r)
        if c is None:
            continue
        mx, mz = c.min_x + c.size / 2, c.min_z + c.size / 2
        ring = max(abs(mx - cx), abs(mz - cz)) / CELL
        if ring > args.far // 2:
            continue
        near = bool(ring <= args.cells // 2) and a.nonr(r, "GEBI") is not None
        shells = [i for i in base if abs(i.matrix[3, 0] - mx) < 1 and abs(i.matrix[3, 2] - mz) < 1]
        lib = x.gegr
        if near:  # low quality terrain only where there is no detailed one
            lib = modl.load(a, r, x.gegr.overlay())
            terrain = {i.model_uid for i in shells if x.gegr.parts[i.model_uid].trailer != 9}
            shells = [i for i in shells if i.model_uid not in terrain]
            x.cell(r, c, gebi.parse(a.nonr(r, "GEBI")).instances, lib, near=True)
        x.cell(r, c, shells, lib, near=near)
        entry = {"name": r.name, "min": [c.min_x, c.min_z], "near": near}
        for t in walk(r, "TEXC"):
            side = struct.unpack_from("<I", a.read(kid(t, "DXTC")), 16)[0]
            key = {528: "top", 512: "walls"}.get(side)
            if key:
                entry[key] = f"{r.name}_{key}"
                x.save_dds(entry[key], t)
        cells.append(entry)
    mats = {u: x.material_json(int(u, 16)) for u in sorted({d["material"] for d in x.draws})}
    for t in x.used_textures:
        x.save_dds(f"{t:016x}", x.textures[t])
    with (OUT / "city.bin").open("wb") as f:
        for v in x.vertices:
            f.write(v.tobytes())
        for i in x.indices:
            f.write(i.astype("<u4").tobytes())
    (OUT / "city.json").write_text(json.dumps({
        "at": list(args.at), "vertices": x.vertex_count, "indices": x.index_count,
        "cells": cells, "materials": mats, "draws": x.draws,
    }), encoding="utf-8")
    size = sum(f.stat().st_size for f in OUT.iterdir()) / 1e6
    print(f"{len(cells)} cells ({sum(c['near'] for c in cells)} detailed), {x.vertex_count:,} vertices, "
          f"{len(x.draws)} groups, {len(mats)} materials, {len(x.used_textures)} textures, {size:.0f} MB, {time.time() - t0:.1f} s")
    for k, v in x.stats.items():
        print(f"  {k}: {v:,}")


if __name__ == "__main__":
    main()
