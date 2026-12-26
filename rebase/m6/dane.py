"""Czy silnik czyta pliki gry tak samo jak parsery Pythona z rebase/lib (te, z których powstała wersja web).

    python dane.py [N]      co N-te auto i co N-ta komórka miasta; 1 = wszystko (ok. minuty), bez liczby co 12.

Porównuje siatki, tekstury, materiały, lakiery, koła i parametry jazdy aut oraz siatki, materiały i kolizje miasta.
Dane z silnika zapisuje `check zrzut` do folderu tymczasowego, który na końcu znika.
"""
import collections, importlib.util, os, re, shutil, struct, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
# driversf-forza bierze nadwozie z kołem zapasowym za koło i rysuje je na każdej piaście; silnik używa tabeli kół z gry
ZAPASOWE = {119, 195, 208, 213, 215, 217, 284, 287}
_a = None


def modul(path, name):
    sys.path.insert(0, str(path.parent))
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    sys.modules[name] = m
    spec.loader.exec_module(m)
    return m


def czesci(path):
    b, at, out = path.read_bytes(), 0, []
    while at < len(b):
        n = struct.unpack_from("<I", b, at)[0]
        out.append(b[at + 4:at + 4 + n]); at += 4 + n
    return out


def auto(args):
    import numpy as np
    global _a
    path, sid = args
    if _a is None:
        modul(HERE.parent / "m1/common.py", "common"); _a = modul(HERE.parent / "m1/export_car.py", "export_car")
    x, cr, zle = _a, _a.cr, []
    q = czesci(path); it = iter(q)
    scene = cr.load_scene(x.common.ARCHIVE, sid, physical=True)
    hubs = np.array([h for h, _ in scene.info["hubs"]])
    params, kola, paints = (np.frombuffer(next(it), "<f8") for _ in range(3)); ile = struct.unpack("<I", next(it))[0]
    pal = x.palettes(sid); ref = np.array([[*p["c2"], *p["c3"], p["power"], p["bias"], p["refl"], p["reflPower"], p["sheen"], p["sheenPower"]] for p in pal]).ravel()
    if ref.shape != paints.shape or np.abs(ref - paints).max(initial=0) > 1e-6: zle.append("lakiery")
    # koło należy do osi, którą podaje tabela gry; Python w eksporcie bierze najbliższą piastę
    axle = np.where(scene.info["wheel"], np.linalg.norm(scene.pos.mean(axis=1)[:, None] - hubs[None], axis=2).argmin(axis=1), -1)
    host = x.handling.load_host(x.common.ARCHIVE, sid); p = np.zeros(700)
    for i, v in list(x.handling.EXE_DEFAULTS.items()) + [(i, v) for i, v in host.vo3d.params.items() if v is not None]:
        if isinstance(v, (int, float)) and int(i) < 700: p[int(i)] = v
    if (rozne := np.flatnonzero(np.abs(p - params) > 1e-6 * np.maximum(1, np.abs(p)))).size: zle.append(f"parametry jazdy {rozne[:8].tolist()}")
    n = len(hubs); k = kola[:n * 4].reshape(n, 4)
    if len(kola) != n * 4 + 7 or np.abs(k[:, :3] - hubs).max() > 2e-6: zle.append("piasty")
    if abs(kola[n * 4] - host.hub_y) > 1e-6: zle.append("wysokość piast")
    mats = [m for i, m in enumerate(scene.materials) if (scene.mat == i).any()]; ids = [i for i in range(len(scene.materials)) if (scene.mat == i).any()]
    if len(mats) != ile: return sid, [f"materiałów {ile} zamiast {len(mats)}"], 0
    tri = 0
    for i, m in zip(ids, mats):
        name, kind, mask, packed, inside, groups = next(it).decode().split("|"); num = np.frombuffer(next(it), "<f8"); v = np.frombuffer(next(it), "<f4").reshape(-1, 9); tex = next(it)
        sel = np.flatnonzero(scene.mat == i); tri += len(sel); base = m.name.replace("\\", "/").rsplit("/", 1)[-1]; s = m.shading; decal = "global_props" in base.lower()
        co = f"materiał {base}"
        if name != base or kind.lower() != ("decal" if decal else m.program): zle.append(f"{co}: {name} {kind}, powinno być {m.program}")
        if (packed == "true") != (m.packed and not decal) or (inside == "true") != bool(scene.inside[sel].all()): zle.append(f"{co}: packed/inside")
        if s and kind != "Glass":
            ref = [s.highlight / cr.DSF_SPECULAR, s.power, 0 if decal else s.reflect, s.f0, s.fresnel_power]
            if np.abs(np.array(ref) - num[:5]).max() > 1e-5 or {"None": None, "Green": "g", "Alpha": "a"}[mask] != (s.spec_mask or None): zle.append(f"{co}: połysk {num[:5].tolist()} {mask}, powinno być {ref} {s.spec_mask}")
        if m.texture is None and np.abs(np.array(m.colour) - num[5:]).max() > 1e-6: zle.append(f"{co}: kolor")
        r = np.concatenate([scene.pos[sel], scene.nrm[sel], scene.uv[sel], scene.ao[sel][..., None]], axis=2).reshape(-1, 27)
        if r.shape[0] * 3 != v.shape[0]: zle.append(f"{co}: trójkątów {v.shape[0] // 3} zamiast {r.shape[0]}"); continue
        o = [np.lexsort(np.round(z.reshape(-1, 27).astype("f8"), 3).T[[0, 1, 2, 9, 10, 11, 18, 19, 20, 6, 7, 15, 16]]) for z in (v, r)]
        d = np.abs(v.reshape(-1, 27)[o[0]] - r[o[1]]); d = np.minimum(d, 1e9)
        if (zlych := int((d.max(1) > 3e-3).sum())) > 0: zle.append(f"{co}: innych trójkątów {zlych} z {len(r)}, do {d.max():.3g}")
        if m.texture is not None:
            if not tex: zle.append(f"{co}: brak tekstury"); continue
            w, h = struct.unpack_from("<2I", tex); a = np.frombuffer(tex, np.uint8, offset=8).reshape(h, w, 4).astype(int); b = np.round(m.texture * 255).astype(int)
            if a.shape != b.shape or np.abs(a - b).max() > 3: zle.append(f"{co}: tekstura {a.shape} {b.shape}")
        elif tex: zle.append(f"{co}: tekstura, której nie powinno być")
    return sid, zle, tri


def komorki(paths):
    import numpy as np
    global _a
    if _a is None:
        c = modul(HERE.parent / "m2/common.py", "common"); e = modul(HERE.parent / "m2/export_city.py", "export_city"); k = modul(HERE.parent / "m4/export_collision.py", "export_collision")
        a = e.Archive(c.MAP); _a = (e, k, a, e.Exporter(a), {r.name: r for r in a.regions()}, e.gebi.parse(a.nonr(a.global_region(), "GEBI")).instances)
    e, k, a, x, regiony, base = _a; wynik = []
    for path in paths:
        q = czesci(path); name = path.name.split("-", 1)[1]; r = regiony[name]; c = a.cell(r); zle = []; tri = 0
        shells = [i for i in base if abs(i.matrix[3, 0] - c.min_x - 256) < 1 and abs(i.matrix[3, 2] - c.min_z - 256) < 1]
        for co, (g, v, idx), inst, lib in (("szczegół", q[1:4], e.gebi.parse(a.nonr(r, "GEBI")).instances, e.modl.load(a, r, x.gegr.overlay())), ("z daleka", q[4:7], shells, x.gegr)):
            x.vertices, x.indices, x.draws, x.vertex_count, x.index_count = [], [], [], 0, 0
            x.cell(r, c, inst, lib, near=True)
            g = np.frombuffer(g, np.dtype([("u", "<u8"), ("f", "<u4"), ("n", "<u4")])); v = np.frombuffer(v, np.uint8).reshape(-1, 32); idx = np.frombuffer(idx, "<u4")
            if [f"{u:016x}" for u in g["u"]] != [d["material"] for d in x.draws]: zle.append(f"{co}: inne materiały"); continue
            for d, w, i, s in zip(x.draws, x.vertices, x.indices, g):
                tri += len(i) // 3; mam = v[idx[s["f"]:s["f"] + s["n"]]]; ma = np.frombuffer(w.tobytes(), np.uint8).reshape(-1, 32)[i - d["base"]]
                if mam.shape != ma.shape: zle.append(f"{co} {d['material']}: rozmiar"); continue
                pos = np.abs(mam[:, :12].copy().view("<f4") - ma[:, :12].copy().view("<f4")).max(); half = np.abs(mam[:, 12:24].copy().view("<i2").astype(int) - ma[:, 12:24].copy().view("<i2")).max()
                nrm = np.abs(mam[:, 24:28].copy().view("i1").astype(int) - ma[:, 24:28].copy().view("i1")).max(); lit = np.abs(mam[:, 28:].astype(int) - ma[:, 28:]).max()
                if pos > 2e-3 or half > 1 or nrm > 1 or lit > 1: zle.append(f"{co} {x.materials[int(d['material'], 16)].path}: miejsce {pos:.2g}, uv {half}, normalna {nrm}, światło {lit}")
        t = czesci(path.parent / f"kolizja-{c.min_x:g}-{c.min_z:g}"); raw = a.nonr(r, "GRTD"); solid = a.nonr(r, "GEPM"); solid = np.zeros((0, 16)) if solid is None else k.boxes(solid, c.min_x + 256, c.min_z + 256)
        if t[1] != raw + b"\0" * (-len(raw) % 4) or not np.array_equal(np.frombuffer(t[2], "<f8"), solid.ravel()): zle.append("kolizje")
        wynik.append((name, zle, tri))
    return wynik, {u for u, m in x.materials.items() if m.leaf}  # liście poznaje się po kształtach, więc zależnie od przeczytanych komórek


def materialy(path, liscie, wszystko):
    import numpy as np
    x = _a[3]; zle = []
    for a, b in zip(*[iter(czesci(path))] * 2):
        uid, sciezka, swiatlo, lisc = a.decode().split("|"); m = x.material_json(int(uid, 16)); v = np.frombuffer(b, "<f8")
        ref = [m["alphaRef"], m["blend"], m["atlas"], m["spec"][0], *m["detailUv"], *m["linesTint"][:3]]
        jest, ma = lisc == "true", int(uid, 16) in liscie
        if (sciezka, int(swiatlo)) != (m["path"], m["light"]) or (jest != ma and (ma or wszystko)) or np.abs(np.array(ref, float) - v[:11]).max() > 1e-3: zle.append(f"{sciezka}: {swiatlo} {lisc} {v.tolist()}, powinno być {m['light']} {ma} {ref}")
    return zle


def main():
    sys.stdout.reconfigure(encoding="utf-8"); co = int(sys.argv[1]) if len(sys.argv) > 1 else 12
    tmp = Path(tempfile.mkdtemp(prefix="dsf-dane-"))
    try:
        r = subprocess.run([str(HERE / "target/release/check.exe"), "zrzut", str(tmp), str(co)], capture_output=True, text=True, encoding="utf-8")
        if r.returncode: sys.exit(r.stdout + r.stderr)
        auta = [(p, int(p.name[5:])) for p in sorted(tmp.glob("auto-*")) if int(p.name[5:]) not in ZAPASOWE]; kom = [p for p in sorted(tmp.glob("komorka-*")) if (tmp / p.name).exists()]; ile = min(8, os.cpu_count() or 4)
        with ProcessPoolExecutor(ile) as pula, ProcessPoolExecutor(ile) as druga:  # osobne, bo m1 i m2 mają własne pliki common.py
            a = pula.map(auto, auta, chunksize=2); k = list(druga.map(komorki, [kom[i::ile * 3] for i in range(ile * 3) if kom[i::ile * 3]])); a = list(a)
        komorki(kom[:1]); m = materialy(tmp / "materialy", set().union(*(q[1] for q in k)), co == 1); k = [x for q in k for x in q[0]]
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    print(f"auta: {len(a)}, trójkątów {sum(x[2] for x in a)}, różnych {sum(bool(x[1]) for x in a)}; pominięte {len(ZAPASOWE)} aut z kołem zapasowym w nadwoziu (błąd parsera)")
    print(f"miasto: {len(k)} komórek, trójkątów {sum(x[2] for x in k)}, różnych {sum(bool(x[1]) for x in k)}; materiałów różnych {len(m)}")
    zle = [f"  {n}: {z}" for n, q, _ in a + k for z in q] + [f"  {z}" for z in m]
    print("\n".join(zle[:40])); print("Zgodne z parserami Pythona" if not zle else f"ROZNICE: {len(zle)}"); return bool(zle)


if __name__ == "__main__":
    sys.exit(main())
