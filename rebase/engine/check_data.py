"""Does the engine read the game's files in the same way as the Python parsers in rebase/lib?

    python check_data.py [N]      every N-th car and every N-th cell of the city; 1 = everything (about a minute), 12 without a number.

Compares meshes, textures, materials, paints, wheels and driving parameters of the cars, and meshes, materials and collisions of the city, and the skies.
`check dump` writes the engine's data to a temporary folder, which is removed at the end.
"""
import os, re, shutil, struct, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "common"), str(HERE / "reference")]
import paths  # noqa: E402
# driversf-forza takes a body with a spare wheel for a wheel and draws it on every hub; the engine uses the wheel table of the game
SPARE = {119, 195, 208, 213, 215, 217, 284, 287}
_a = None


def pieces(path):
    b, at, out = path.read_bytes(), 0, []
    while at < len(b):
        n = struct.unpack_from("<I", b, at)[0]
        out.append(b[at + 4:at + 4 + n]); at += 4 + n
    return out


def car(args):
    import numpy as np
    global _a
    path, sid = args
    if _a is None:
        import cars as _a
    x, cr, wrong = _a, _a.cr, []

    def normals(q):  # formula from the game's shader; driversf-forza divides by 127 and 128, which is wrong by up to 1.4 degrees
        a, b = (q[:, k].astype("f4") / 127.5 * np.pi - np.pi for k in (0, 1)); return np.stack((np.sin(a) * np.sin(b), np.cos(a), np.sin(a) * np.cos(b)), 1).astype("f4")
    cr._decode_normals = normals
    q = pieces(path); it = iter(q)
    scene = cr.load_scene(paths.ARCHIVE, sid, physical=True)
    hubs = np.array([h for h, _ in scene.info["hubs"]])
    params, wheels, paints = (np.frombuffer(next(it), "<f8") for _ in range(3)); count = struct.unpack("<I", next(it))[0]
    pal = x.palettes(sid); ref = np.array([[*p["c2"], *p["c3"], p["power"], p["bias"], p["refl"], p["reflPower"], p["sheen"], p["sheenPower"]] for p in pal]).ravel()
    if ref.shape != paints.shape or np.abs(ref - paints).max(initial=0) > 1e-6: wrong.append("paints")
    host = x.handling.load_host(paths.ARCHIVE, sid); p = np.zeros(700)
    for i, v in list(x.handling.EXE_DEFAULTS.items()) + [(i, v) for i, v in host.vo3d.params.items() if v is not None]:
        if isinstance(v, (int, float)) and int(i) < 700: p[int(i)] = v
    if (differ := np.flatnonzero(np.abs(p - params) > 1e-6 * np.maximum(1, np.abs(p)))).size: wrong.append(f"driving parameters {differ[:8].tolist()}")
    n = len(hubs); k = wheels[:n * 4].reshape(n, 4)
    if len(wheels) != n * 4 + 7 or np.abs(k[:, :3] - hubs).max() > 2e-6: wrong.append("hubs")
    if abs(wheels[n * 4] - host.hub_y) > 1e-6: wrong.append("hub height")
    # the engine keeps the panels of the cabin (inside) and the outer ones apart; order: by the first triangle
    key = scene.mat * 2 + scene.inside.astype(int); groups_, start = np.unique(key, return_index=True); ids = groups_[start.argsort()].tolist(); mats = [scene.materials[i // 2] for i in ids]
    if len(mats) != count: return sid, [f"{count} materials instead of {len(mats)}"], 0
    tri = 0
    for i, m in zip(ids, mats):
        name, kind, mask, packed, inside, groups = next(it).decode().split("|"); num = np.frombuffer(next(it), "<f8"); v = np.frombuffer(next(it), "<f4").reshape(-1, 9); tex = next(it)
        sel = np.flatnonzero(key == i); tri += len(sel); base = m.name.replace("\\", "/").rsplit("/", 1)[-1]; s = m.shading; decal = "global_props" in base.lower()
        what = f"material {base}"
        if name != base or kind.lower() != ("decal" if decal else m.program): wrong.append(f"{what}: {name} {kind}, should be {m.program}")
        if (packed == "true") != (m.packed and not decal) or (inside == "true") != bool(scene.inside[sel].all()): wrong.append(f"{what}: packed/inside")
        if s and kind != "Glass":
            ref = [s.highlight / cr.DSF_SPECULAR, s.power, 0 if decal else s.reflect, s.f0, s.fresnel_power]
            if np.abs(np.array(ref) - num[:5]).max() > 1e-5 or {"None": None, "Green": "g", "Alpha": "a"}[mask] != (s.spec_mask or None): wrong.append(f"{what}: gloss {num[:5].tolist()} {mask}, should be {ref} {s.spec_mask}")
        if m.texture is None and np.abs(np.array(m.colour) - num[5:]).max() > 1e-6: wrong.append(f"{what}: colour")
        r = np.concatenate([scene.pos[sel], scene.nrm[sel], scene.uv[sel], scene.ao[sel][..., None]], axis=2).reshape(-1, 27)
        if r.shape[0] * 3 != v.shape[0]: wrong.append(f"{what}: {v.shape[0] // 3} triangles instead of {r.shape[0]}"); continue
        o = [np.lexsort(np.round(z.reshape(-1, 27).astype("f8"), 3).T[[0, 1, 2, 9, 10, 11, 18, 19, 20, 6, 7, 15, 16]]) for z in (v, r)]
        d = np.abs(v.reshape(-1, 27)[o[0]] - r[o[1]]); d = np.minimum(d, 1e9)
        if (count_bad := int((d.max(1) > 3e-3).sum())) > 0: wrong.append(f"{what}: {count_bad} different triangles of {len(r)}, by up to {d.max():.3g}")
        if m.texture is not None:
            if not tex: wrong.append(f"{what}: no texture"); continue
            w, h = struct.unpack_from("<2I", tex); a = np.frombuffer(tex, np.uint8, offset=8).reshape(h, w, 4).astype(int); b = np.round(m.texture * 255).astype(int)
            if a.shape != b.shape or np.abs(a - b).max() > 3: wrong.append(f"{what}: texture {a.shape} {b.shape}")
        elif tex: wrong.append(f"{what}: a texture that should not be there")
    return sid, wrong, tri


def attribute(e, lib, s, what, second=False):
    """Numbers of one kind for the vertices used by a shape; second: also from the second buffer"""
    used, _ = e.modl.submodel_indices(lib, s); a = lib.vbs[s.vb].attribute(what)
    if a is None and second and s.vb2 in lib.vbs and (a := lib.vbs[s.vb2].attribute(what)) is not None: used = used - s.base_vertex + s.vb2_base
    return None if a is None else a[used]


def normals(e, lib, s, mat):
    """Directions of the surface in the axes of the shape, more exact than the 8 bits of reference/city.py"""
    import numpy as np
    n = attribute(e, lib, s, e.modl.NORMAL); count = len(e.modl.submodel_indices(lib, s)[0])
    if mat.light == e.VERTEX_LIGHT:
        c = attribute(e, lib, s, e.modl.COLOUR, True); c = np.tile([255, 128, 128, 128], (count, 1)) if c is None else c; g = c / 127.5 - 1
        return np.stack([g[:, 2], np.sqrt(np.clip(1 - g[:, 2] ** 2 - g[:, 3] ** 2, 0, 1)) * np.sign(g[:, 0]), g[:, 3]], 1)
    if n is None: return np.tile([0., 1., 0.], (count, 1))
    return n[:, :3] / 127.5 - 1 if n.dtype.kind == "u" else np.zeros((count, 3))


def directions(b):
    """A direction from 4 bytes: a sphere unfolded onto a square, 2 x 16 bits"""
    import numpy as np
    x, z = (b.copy().view("<i2") / 32767).T; y = 1 - abs(x) - abs(z); below = y < 0; sign = lambda a: np.where(a >= 0, 1, -1)
    x, z = np.where(below, (1 - abs(z)) * sign(x), x), np.where(below, (1 - abs(x)) * sign(z), z); v = np.stack([x, y, z], 1); return v / np.linalg.norm(v, axis=1, keepdims=True)


def trees(x, e, blob, every, inst, lib):
    """Light, tint and normals of walls, and shade, turn and place of leaves, which reference/city.py does not know: {material: [light u1 x4, uv3 f2 x2, direction f8 x3, place of the leaf i1 x4, no light map]} in the order of the vertices. Worked out in f4 and in the same order as in the engine, because the fraction of a large number depends on rounding"""
    import numpy as np
    f = np.float32; rec, tab = struct.unpack_from("<I", blob, 4)[0], struct.unpack_from("<I", blob, 0x28)[0]; bright, plain, n, out = {}, {}, 0, {}
    for i, q in enumerate(every):  # 32 bytes for every object with bit 23
        plain[id(q)] = bool(struct.unpack_from("<I", blob, rec + 20 * i + 4)[0] >> 25 & 1)  # without the light map of the street
        if struct.unpack_from("<I", blob, rec + 20 * i + 4)[0] >> 23 & 1:
            if tab and tab + 32 * n + 32 <= len(blob): bright[id(q)] = struct.unpack_from("<2f", blob, tab + 32 * n + 16)  # some lists are shorter than the number of objects
            n += 1
    def fraction(v): v = np.fmod(v, f(1)); return np.where(v < 0, v + f(1), v)
    def total(v): return v[0] + v[1] + v[2]
    for q in inst:
        part = lib.parts.get(q.model_uid)
        for su in (s for lod in part.lods if lod.mask != 1 for s in lod.submodels) if part else ():
            s = lib.submodels.get(su)
            if s is None or (mat := x.materials[s.material]).path.startswith("occluder"): continue
            v, _ = x.local(lib, s, mat); bare = np.full(len(v), plain.get(id(q), False) and mat.light == e.TOP_MAP); m = q.matrix; r = m.astype(f); aim = np.full((len(v), 3), np.nan); edge = np.zeros((len(v), 4), int); single = mat.light == e.ONE_SAMPLE; lit = np.full((len(v), 4), -1); uv3 = np.full((len(v), 2), np.nan)  # -1 and nan: no change
            if (single or mat.leaf) and id(q) in bright: lit[:, 2:] = np.floor(np.clip(np.array(bright[id(q)], f), 0, 1) * f(255) + f(.5))
            if not mat.leaf: aim = normals(e, lib, s, mat) @ np.linalg.inv(m[:3, :3]).T
            if "g_vec4TintColour1_Alpha" in mat.values and mat.light in (e.REGION_MAP, e.TOP_MAP):  # tint from the vertices: red (= green) and blue
                c = attribute(e, lib, s, e.modl.COLOUR, True); lit[:, :2] = 255 if c is None else c[:, [0, 2]]
            if mat.leaf:
                p = [v["pos"][:, k] for k in range(3)]; (a, b, c, d), (ga, gb, *_) = (map(f, mat.values.get(k, (0, 0, 0, 0))) for k in ("g_vec4ColourVariation", "g_vec4GeomVariation"))
                at = [p[0] * r[0, k] + p[1] * r[1, k] + p[2] * r[2, k] + r[3, k] for k in range(3)]; sr = [f(m[3, k] + mat.get("g_fTreeCenterAltitude") * m[1, k]) for k in range(3)]; seed = [p[k] + r[3, k] for k in range(3)]
                crown = np.stack([(at[k] - sr[k]) for k in range(3)], 1) / np.float16(np.linalg.norm(m[1, :3])); reach = np.clip(np.ceil(np.abs(crown).max()), 1, 127); edge[:, :3] = np.round(crown / reach * 127); edge[:, 3] = reach
                tree, leaf = fraction(r[3, 0] + f(10) * r[3, 1] + r[3, 2]), fraction(total([(at[k] + sr[k]) * f(100) for k in range(3)])); unit = f(1)
                lit[:, 0] = np.floor((unit - leaf * b) * (unit - tree * d) * f(255) + f(.5)); lit[:, 1] = np.floor((unit - leaf * (a + b)) * (unit - tree * (c + d)) * f(255) + f(.5))
                uv3[:, 0] = (fraction(total([z * f(100) for z in seed])) * f(2) - unit) * ga - f(mat.values.get("g_fQuadRotationCompensation", (0,))[0]); uv3[:, 1] = unit + (fraction(seed[0] + f(10) * seed[1] + seed[2]) * f(2) - unit) * gb
            out.setdefault(s.material, []).append((lit, uv3, aim, edge, bare))
    return {k: [np.concatenate(z) for z in zip(*v)] for k, v in out.items()}


def cells(files):
    import numpy as np
    global _a
    if _a is None:
        import city as e
        a = e.Archive(paths.MAP); glob = a.nonr(a.global_region(), "GEBI"); _a = (e, a, e.Exporter(a), {r.name: r for r in a.regions()}, glob, e.gebi.parse(glob).instances)
    e, a, x, regions, glob, base = _a; result = []
    for path in files:
        q = pieces(path); name = path.name.split("-", 1)[1]; r = regions[name]; c = a.cell(r); wrong = []; tri = 0
        shells = [i for i in base if abs(i.matrix[3, 0] - c.min_x - 256) < 1 and abs(i.matrix[3, 2] - c.min_z - 256) < 1]
        blob = a.nonr(r, "GEBI"); own = e.gebi.parse(blob).instances
        for what, (g, v, idx), inst, lib, gebi in (("detail", q[1:4], own, e.modl.load(a, r, x.gegr.overlay()), (blob, own)), ("far", q[4:7], shells, x.gegr, (glob, base))):
            x.vertices, x.indices, x.draws, x.vertex_count, x.index_count = [], [], [], 0, 0
            x.cell(r, c, inst, lib, near=True)
            g = np.frombuffer(g, np.dtype([("u", "<u8"), ("f", "<u4"), ("n", "<u4")])); v = np.frombuffer(v, np.uint8).reshape(-1, 32); idx = np.frombuffer(idx, "<u4")
            if [f"{u:016x}" for u in g["u"]] != [d["material"] for d in x.draws]: wrong.append(f"{what}: other materials"); continue
            fresh = {}
            for u, (lit, uv3, aim, edge, bare) in trees(x, e, *gebi, inst, lib).items():
                fresh[f"{u:016x}"] = aim, edge; w = x.vertices[[d["material"] for d in x.draws].index(f"{u:016x}")]; w["light"] = np.where(lit < 0, w["light"], lit); w["uv3"] = np.where(np.isnan(uv3), w["uv3"], uv3); w["uv"][bare, 2] = -1000
            for d, w, i, s in zip(x.draws, x.vertices, x.indices, g):
                tri += len(i) // 3; ours = v[idx[s["f"]:s["f"] + s["n"]]]; theirs = np.frombuffer(w.tobytes(), np.uint8).reshape(-1, 32)[i - d["base"]]
                if ours.shape != theirs.shape: wrong.append(f"{what} {d['material']}: size"); continue
                pos = np.abs(ours[:, :12].copy().view("<f4") - theirs[:, :12].copy().view("<f4")).max(); half = [q[:, 12:24].copy().view("<i2").astype(int) for q in (ours, theirs)]; half = np.abs(np.subtract(*(np.where(q < 0, -(q & 0x7FFF), q) for q in half))).max()  # zero with a sign is still zero
                aim, edge = (z[i - d["base"]] for z in fresh[d["material"]]); leaf = np.isnan(aim[:, 0]); octets = ours[:, 24:28]; size = np.linalg.norm(aim, axis=1); real = size > 1e-5
                nrm = max(np.abs(octets.copy().view("i1").astype(int) - edge)[leaf].max(initial=0), np.abs(directions(octets)[real] - aim[real] / size[real, None]).max(initial=0) * 1000); lit = np.abs(ours[:, 28:].astype(int) - theirs[:, 28:]).max()
                if pos > 2e-3 or half > 1 or nrm > 1 or lit > 1: wrong.append(f"{what} {x.materials[int(d['material'], 16)].path}: place {pos:.2g}, uv {half}, normal {nrm:.3g}, light {lit}")
        t = pieces(path.parent / f"collision-{c.min_x:g}-{c.min_z:g}"); raw = a.nonr(r, "GRTD"); solid = a.nonr(r, "GEPM"); solid = np.zeros((0, 16)) if solid is None else e.boxes(solid, c.min_x + 256, c.min_z + 256)
        common, mine, tree = a.nonr(a.global_region(), "GEPM"), np.frombuffer(t[2], "<f8").reshape(-1, 16), a.nonr(r, "JNR!"); at, taken, left = len(solid), set(), set()  # after the cell's own solids those of the things that cannot be knocked over, in the order of JNR!
        same = lambda u, v: u.shape == v.shape and np.allclose(u, v, rtol=0, atol=2e-3)
        for o, k in e.shaped(tree) if tree else ():
            some = []; e.solids(common, o + 0x20, own[k].matrix[:, :3], some); some = np.array(some); hit = same(mine[at:at + len(some)], some); at += len(some) * hit; (taken if hit else left).add(own[k].model_uid)
        if t[1] != raw + b"\0" * (-len(raw) % 4) or not same(mine[:len(solid)], solid) or at != len(mine) or taken & left: wrong.append("collisions")
        result.append((name, wrong, tri))
    return result, {u for u, m in x.materials.items() if m.leaf}  # leaves are known by their shapes, so it depends on the cells that were read


def materials(path, leaves, whole):
    import numpy as np
    x = _a[2]; wrong = []
    for a, b in zip(*[iter(pieces(path))] * 2):
        uid, place, light, leaf = a.decode().split("|"); m = x.material_json(int(uid, 16)); v = np.frombuffer(b, "<f8")
        ref = [m["alphaRef"], m["blend"], m["atlas"], m["spec"][0], *m["detailUv"], *m["linesTint"][:3]]
        real, theirs = leaf == "true", int(uid, 16) in leaves
        if (place, int(light)) != (m["path"], m["light"]) or (real != theirs and (theirs or whole)) or np.abs(np.array(ref, float) - v[:11]).max() > 1e-3: wrong.append(f"{place}: {light} {leaf} {v.tolist()}, should be {m['light']} {theirs} {ref}")
    return wrong


def skies(tmp):
    """Sky domes read here from scratch from Install/skies.sp (rebase/lib has no parser for them): pictures, turn, and whether the rings in common.glsl fit the mesh of the game"""
    import numpy as np
    b = (paths.GAME / "Install/skies.sp").read_bytes(); wrong, count = [], 0

    def chunks(at, n):
        if n < 16 or b[at:at + 4] != b"CHNK": return
        for o in range(at + 16, at + 16 + struct.unpack_from("<I", b, at + 8)[0] * 16, 16):
            kind_, where, length = b[o:o + 4], at + struct.unpack_from("<I", b, o + 4)[0], struct.unpack_from("<I", b, o + 12)[0]
            yield kind_, where, length; yield from chunks(where, length)

    def dxt1(at, w, h):
        q = np.frombuffer(b, np.dtype([("c", "<u2", 2), ("i", "<u4")]), w * h // 16, at); c = q["c"].astype(int)
        p = np.stack([(c >> 11) * 255 / 31, (c >> 5 & 63) * 255 / 63, (c & 31) * 255 / 31], 2); a, z = p[:, 0], p[:, 1]; four = (c[:, 0] > c[:, 1])[:, None]
        colours = np.stack([a, z, np.where(four, (2 * a + z) / 3, (a + z) / 2), np.where(four, (a + 2 * z) / 3, 0)], 1); i = q["i"][:, None] >> 2 * np.arange(16, dtype="<u4") & 3
        return np.take_along_axis(colours, i[:, :, None].astype(int), 1).reshape(h // 4, w // 4, 4, 4, 3).transpose(0, 2, 1, 3, 4).reshape(h, w, 3)
    glsl = re.search(r"R\[5\]=vec3\[5\]\((.*?)\);", (HERE / "src/shaders/common.glsl").read_text(encoding="utf-8"))[1]
    R = np.array([[float(x) for x in t.split(",")] for t in re.findall(r"vec3\(([^)]*)\)", glsl)]); heights = np.degrees(np.arctan2(R[:, 1], R[:, 0]))
    for kind_, at, n in chunks(0, len(b)):
        if kind_ != b"SPOI": continue
        q = [*chunks(at, n)]; get = lambda t: [x[1:] for x in q if x[0] == t]; (m, mn), = get(b"MATX")[:1]; name = b[m:m + mn].decode("latin1").split("\\")[-2]; file = tmp / f"sky-{name}"
        if not file.exists(): continue  # no mood uses this sky
        count += 1; ours = file.read_bytes(); turn = struct.unpack_from("<f", ours)[0]; px = np.frombuffer(ours, "<f2", offset=4).reshape(512, 2048, 4)[..., :3].astype(float)
        colour, bright = get(b"DXTC"); light = (dxt1(colour[0] + 128, 2048, 512) / 255 * (np.frombuffer(b, np.uint8, 2048 * 512, bright[0] + 128).reshape(512, 2048, 1) / 255) * 4) ** 2
        # every decoder rounds the middle colours of DXT1 its own way: up to 1 of 255 for each part
        if (r := np.abs(np.sqrt(px) - np.sqrt(light)).max()) > 4 * 1.5 / 255: wrong.append(f"sky {name}: the picture differs by {r:.3g}")
        v = np.frombuffer(b, "<f4", 149 * 5, get(b"VXDT")[0][0]).reshape(-1, 5).astype(float); t = np.frombuffer(b, "<u2", 720, get(b"IXDT")[0][0]).reshape(-1, 3)
        v = v[np.unique(t[(v[t, 1] > 0).any(1)])]; side = np.hypot(v[:, 0], v[:, 2]); row = np.interp(np.degrees(np.arctan2(v[:, 1], side)), heights[::-1], R[::-1, 2])
        du = v[:, 3] - np.arctan2(v[:, 0], v[:, 2]) / (2 * np.pi) - turn; du = np.abs(du - np.round(du))[side > 1].max(); dv = np.abs(row - v[:, 4]).max()
        if du > 2e-3 or dv > 2e-3: wrong.append(f"sky {name}: the shape differs by {du:.3g}, {dv:.3g}")
    return count, wrong


def main():
    sys.stdout.reconfigure(encoding="utf-8"); what = int(sys.argv[1]) if len(sys.argv) > 1 else 12
    tmp = Path(tempfile.mkdtemp(prefix="dsf-data-"))
    try:
        r = subprocess.run([str(HERE / "target/release/check.exe"), "dump", str(tmp), str(what)], capture_output=True, text=True, encoding="utf-8")
        if r.returncode: sys.exit(r.stdout + r.stderr)
        chosen = [(p, int(p.name[4:])) for p in sorted(tmp.glob("car-*")) if int(p.name[4:]) not in SPARE]; some = [p for p in sorted(tmp.glob("cell-*")) if (tmp / p.name).exists()]; count = min(8, os.cpu_count() or 4)
        with ProcessPoolExecutor(count) as pool, ProcessPoolExecutor(count) as pool2:  # separate, because each keeps its own data in _a
            a = pool.map(car, chosen, chunksize=2); k = list(pool2.map(cells, [some[i::count * 3] for i in range(count * 3) if some[i::count * 3]])); a = list(a)
        n, sign = skies(tmp); cells(some[:1]); m = materials(tmp / "materials", set().union(*(q[1] for q in k)), what == 1); k = [x for q in k for x in q[0]]
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    print(f"cars: {len(a)}, triangles {sum(x[2] for x in a)}, different {sum(bool(x[1]) for x in a)}; left out {len(SPARE)} cars with a spare wheel in the body (a mistake of the parser)")
    print(f"city: {len(k)} cells, triangles {sum(x[2] for x in k)}, different {sum(bool(x[1]) for x in k)}; different materials {len(m)}")
    print(f"skies: {n}, different {len(sign)}")
    wrong = [f"  {n}: {z}" for n, q, _ in a + k for z in q] + [f"  {z}" for z in m + sign]
    print("\n".join(wrong[:40])); print("Agrees with the Python parsers" if not wrong else f"DIFFERENCES: {len(wrong)}"); return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
