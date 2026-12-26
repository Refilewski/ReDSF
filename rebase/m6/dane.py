"""Czy silnik czyta pliki gry tak samo jak parsery Pythona z rebase/lib (te, z których powstała wersja web).

    python dane.py [N]      co N-te auto i co N-ta komórka miasta; 1 = wszystko (ok. minuty), bez liczby co 12.

Porównuje siatki, tekstury, materiały, lakiery, koła i parametry jazdy aut oraz siatki, materiały i kolizje miasta oraz nieba.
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

    def normalne(q):  # wzór z shadera gry; driversf-forza dzieli przez 127 i 128, co daje błąd do 1,4 stopnia
        a, b = (q[:, k].astype("f4") / 127.5 * np.pi - np.pi for k in (0, 1)); return np.stack((np.sin(a) * np.sin(b), np.cos(a), np.sin(a) * np.cos(b)), 1).astype("f4")
    cr._decode_normals = normalne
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
    # silnik trzyma osobno panele kabiny (inside) i panele z zewnątrz; kolejność: od pierwszego trójkąta
    klucz = scene.mat * 2 + scene.inside.astype(int); grupy, start = np.unique(klucz, return_index=True); ids = grupy[start.argsort()].tolist(); mats = [scene.materials[i // 2] for i in ids]
    if len(mats) != ile: return sid, [f"materiałów {ile} zamiast {len(mats)}"], 0
    tri = 0
    for i, m in zip(ids, mats):
        name, kind, mask, packed, inside, groups = next(it).decode().split("|"); num = np.frombuffer(next(it), "<f8"); v = np.frombuffer(next(it), "<f4").reshape(-1, 9); tex = next(it)
        sel = np.flatnonzero(klucz == i); tri += len(sel); base = m.name.replace("\\", "/").rsplit("/", 1)[-1]; s = m.shading; decal = "global_props" in base.lower()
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


def atrybut(e, lib, s, co, drugi=False):
    """Liczby jednego rodzaju dla wierzchołków, których używa kształt; drugi: także z drugiego bufora"""
    used, _ = e.modl.submodel_indices(lib, s); a = lib.vbs[s.vb].attribute(co)
    if a is None and drugi and s.vb2 in lib.vbs and (a := lib.vbs[s.vb2].attribute(co)) is not None: used = used - s.base_vertex + s.vb2_base
    return None if a is None else a[used]


def normalne(e, lib, s, mat):
    """Kierunki powierzchni w osiach kształtu, dokładniej niż w 8 bitach z m2/export_city.py"""
    import numpy as np
    n = atrybut(e, lib, s, e.modl.NORMAL); ile = len(e.modl.submodel_indices(lib, s)[0])
    if mat.light == e.VERTEX_LIGHT:
        c = atrybut(e, lib, s, e.modl.COLOUR, True); c = np.tile([255, 128, 128, 128], (ile, 1)) if c is None else c; g = c / 127.5 - 1
        return np.stack([g[:, 2], np.sqrt(np.clip(1 - g[:, 2] ** 2 - g[:, 3] ** 2, 0, 1)) * np.sign(g[:, 0]), g[:, 3]], 1)
    if n is None: return np.tile([0., 1., 0.], (ile, 1))
    return n[:, :3] / 127.5 - 1 if n.dtype.kind == "u" else np.zeros((ile, 3))


def kierunki(b):
    """Kierunek z 4 bajtów: kula rozłożona na kwadrat, 2 x 16 bitów"""
    import numpy as np
    x, z = (b.copy().view("<i2") / 32767).T; y = 1 - abs(x) - abs(z); dol = y < 0; zn = lambda a: np.where(a >= 0, 1, -1)
    x, z = np.where(dol, (1 - abs(z)) * zn(x), x), np.where(dol, (1 - abs(x)) * zn(z), z); v = np.stack([x, y, z], 1); return v / np.linalg.norm(v, axis=1, keepdims=True)


def drzewa(x, e, blob, wszystkie, inst, lib):
    """Światło, barwa i normalne ścian oraz odcień, obrót i miejsce liści, których m2/export_city.py nie zna: {materiał: [światło u1 x4, uv3 f2 x2, kierunek f8 x3, miejsce liścia i1 x4, bez mapy światła]} w kolejności wierzchołków. Liczone w f4 i w tej samej kolejności co w silniku, bo ułamek dużej liczby zależy od zaokrągleń"""
    import numpy as np
    f = np.float32; rec, tab = struct.unpack_from("<I", blob, 4)[0], struct.unpack_from("<I", blob, 0x28)[0]; jasno, golo, n, out = {}, {}, 0, {}
    for i, q in enumerate(wszystkie):  # 32 bajty na każdy obiekt z bitem 23
        golo[id(q)] = bool(struct.unpack_from("<I", blob, rec + 20 * i + 4)[0] >> 25 & 1)  # bez mapy światła ulicy
        if struct.unpack_from("<I", blob, rec + 20 * i + 4)[0] >> 23 & 1: jasno[id(q)] = struct.unpack_from("<2f", blob, tab + 32 * n + 16); n += 1
    def ulamek(v): v = np.fmod(v, f(1)); return np.where(v < 0, v + f(1), v)
    def suma(v): return v[0] + v[1] + v[2]
    for q in inst:
        part = lib.parts.get(q.model_uid)
        for su in (s for lod in part.lods if lod.mask != 1 for s in lod.submodels) if part else ():
            s = lib.submodels.get(su)
            if s is None or (mat := x.materials[s.material]).path.startswith("occluder"): continue
            v, _ = x.local(lib, s, mat); nagie = np.full(len(v), golo.get(id(q), False) and mat.light == e.TOP_MAP); m = q.matrix; r = m.astype(f); kier = np.full((len(v), 3), np.nan); kraj = np.zeros((len(v), 4), int); jedno = mat.light == e.ONE_SAMPLE; lit = np.full((len(v), 4), -1); uv3 = np.full((len(v), 2), np.nan)  # -1 i nan: bez zmian
            if (jedno or mat.leaf) and id(q) in jasno: lit[:, 2:] = np.floor(np.clip(np.array(jasno[id(q)], f), 0, 1) * f(255) + f(.5))
            if not mat.leaf: kier = normalne(e, lib, s, mat) @ np.linalg.inv(m[:3, :3]).T
            if "g_vec4TintColour1_Alpha" in mat.values and mat.light in (e.REGION_MAP, e.TOP_MAP):  # barwa z wierzchołków: czerwona (= zielona) i niebieska
                c = atrybut(e, lib, s, e.modl.COLOUR, True); lit[:, :2] = 255 if c is None else c[:, [0, 2]]
            if mat.leaf:
                p = [v["pos"][:, k] for k in range(3)]; (a, b, c, d), (ga, gb, *_) = (map(f, mat.values.get(k, (0, 0, 0, 0))) for k in ("g_vec4ColourVariation", "g_vec4GeomVariation"))
                at = [p[0] * r[0, k] + p[1] * r[1, k] + p[2] * r[2, k] + r[3, k] for k in range(3)]; sr = [f(m[3, k] + mat.get("g_fTreeCenterAltitude") * m[1, k]) for k in range(3)]; ziarno = [p[k] + r[3, k] for k in range(3)]
                kor = np.stack([(at[k] - sr[k]) for k in range(3)], 1) / np.float16(np.linalg.norm(m[1, :3])); zasieg = np.clip(np.ceil(np.abs(kor).max()), 1, 127); kraj[:, :3] = np.round(kor / zasieg * 127); kraj[:, 3] = zasieg
                drzewo, lisc = ulamek(r[3, 0] + f(10) * r[3, 1] + r[3, 2]), ulamek(suma([(at[k] + sr[k]) * f(100) for k in range(3)])); jeden = f(1)
                lit[:, 0] = np.floor((jeden - lisc * b) * (jeden - drzewo * d) * f(255) + f(.5)); lit[:, 1] = np.floor((jeden - lisc * (a + b)) * (jeden - drzewo * (c + d)) * f(255) + f(.5))
                uv3[:, 0] = (ulamek(suma([z * f(100) for z in ziarno])) * f(2) - jeden) * ga - f(mat.values.get("g_fQuadRotationCompensation", (0,))[0]); uv3[:, 1] = jeden + (ulamek(ziarno[0] + f(10) * ziarno[1] + ziarno[2]) * f(2) - jeden) * gb
            out.setdefault(s.material, []).append((lit, uv3, kier, kraj, nagie))
    return {k: [np.concatenate(z) for z in zip(*v)] for k, v in out.items()}


def komorki(paths):
    import numpy as np
    global _a
    if _a is None:
        c = modul(HERE.parent / "m2/common.py", "common"); e = modul(HERE.parent / "m2/export_city.py", "export_city"); k = modul(HERE.parent / "m4/export_collision.py", "export_collision")
        a = e.Archive(c.MAP); glob = a.nonr(a.global_region(), "GEBI"); _a = (e, k, a, e.Exporter(a), {r.name: r for r in a.regions()}, glob, e.gebi.parse(glob).instances)
    e, k, a, x, regiony, glob, base = _a; wynik = []
    for path in paths:
        q = czesci(path); name = path.name.split("-", 1)[1]; r = regiony[name]; c = a.cell(r); zle = []; tri = 0
        shells = [i for i in base if abs(i.matrix[3, 0] - c.min_x - 256) < 1 and abs(i.matrix[3, 2] - c.min_z - 256) < 1]
        blob = a.nonr(r, "GEBI"); moje = e.gebi.parse(blob).instances
        for co, (g, v, idx), inst, lib, gebi in (("szczegół", q[1:4], moje, e.modl.load(a, r, x.gegr.overlay()), (blob, moje)), ("z daleka", q[4:7], shells, x.gegr, (glob, base))):
            x.vertices, x.indices, x.draws, x.vertex_count, x.index_count = [], [], [], 0, 0
            x.cell(r, c, inst, lib, near=True)
            g = np.frombuffer(g, np.dtype([("u", "<u8"), ("f", "<u4"), ("n", "<u4")])); v = np.frombuffer(v, np.uint8).reshape(-1, 32); idx = np.frombuffer(idx, "<u4")
            if [f"{u:016x}" for u in g["u"]] != [d["material"] for d in x.draws]: zle.append(f"{co}: inne materiały"); continue
            nowe = {}
            for u, (lit, uv3, kier, kraj, nagie) in drzewa(x, e, *gebi, inst, lib).items():
                nowe[f"{u:016x}"] = kier, kraj; w = x.vertices[[d["material"] for d in x.draws].index(f"{u:016x}")]; w["light"] = np.where(lit < 0, w["light"], lit); w["uv3"] = np.where(np.isnan(uv3), w["uv3"], uv3); w["uv"][nagie, 2] = -1000
            for d, w, i, s in zip(x.draws, x.vertices, x.indices, g):
                tri += len(i) // 3; mam = v[idx[s["f"]:s["f"] + s["n"]]]; ma = np.frombuffer(w.tobytes(), np.uint8).reshape(-1, 32)[i - d["base"]]
                if mam.shape != ma.shape: zle.append(f"{co} {d['material']}: rozmiar"); continue
                pos = np.abs(mam[:, :12].copy().view("<f4") - ma[:, :12].copy().view("<f4")).max(); half = [q[:, 12:24].copy().view("<i2").astype(int) for q in (mam, ma)]; half = np.abs(np.subtract(*(np.where(q < 0, -(q & 0x7FFF), q) for q in half))).max()  # zero ze znakiem to też zero
                kier, kraj = (z[i - d["base"]] for z in nowe[d["material"]]); lisc = np.isnan(kier[:, 0]); bajty = mam[:, 24:28]; dl = np.linalg.norm(kier, axis=1); jest = dl > 1e-5
                nrm = max(np.abs(bajty.copy().view("i1").astype(int) - kraj)[lisc].max(initial=0), np.abs(kierunki(bajty)[jest] - kier[jest] / dl[jest, None]).max(initial=0) * 1000); lit = np.abs(mam[:, 28:].astype(int) - ma[:, 28:]).max()
                if pos > 2e-3 or half > 1 or nrm > 1 or lit > 1: zle.append(f"{co} {x.materials[int(d['material'], 16)].path}: miejsce {pos:.2g}, uv {half}, normalna {nrm:.3g}, światło {lit}")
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


def nieba(tmp):
    """Kopuły nieba czytane tu od nowa z Install/skies.sp (rebase/lib nie ma do nich parsera): obrazy, obrót i to, czy pierścienie w common.glsl pasują do siatki z gry"""
    import numpy as np
    b = (Path(os.environ.get("DSF_GAME_DIR", HERE.parents[1] / "Driver San Francisco")) / "Install/skies.sp").read_bytes(); zle, ile = [], 0

    def chunki(at, n):
        if n < 16 or b[at:at + 4] != b"CHNK": return
        for o in range(at + 16, at + 16 + struct.unpack_from("<I", b, at + 8)[0] * 16, 16):
            typ, gdzie, rozmiar = b[o:o + 4], at + struct.unpack_from("<I", b, o + 4)[0], struct.unpack_from("<I", b, o + 12)[0]
            yield typ, gdzie, rozmiar; yield from chunki(gdzie, rozmiar)

    def dxt1(at, w, h):
        q = np.frombuffer(b, np.dtype([("c", "<u2", 2), ("i", "<u4")]), w * h // 16, at); c = q["c"].astype(int)
        p = np.stack([(c >> 11) * 255 / 31, (c >> 5 & 63) * 255 / 63, (c & 31) * 255 / 31], 2); a, z = p[:, 0], p[:, 1]; cztery = (c[:, 0] > c[:, 1])[:, None]
        kolory = np.stack([a, z, np.where(cztery, (2 * a + z) / 3, (a + z) / 2), np.where(cztery, (a + 2 * z) / 3, 0)], 1); i = q["i"][:, None] >> 2 * np.arange(16, dtype="<u4") & 3
        return np.take_along_axis(kolory, i[:, :, None].astype(int), 1).reshape(h // 4, w // 4, 4, 4, 3).transpose(0, 2, 1, 3, 4).reshape(h, w, 3)
    glsl = re.search(r"R\[5\]=vec3\[5\]\((.*?)\);", (HERE / "src/shaders/common.glsl").read_text(encoding="utf-8"))[1]
    R = np.array([[float(x) for x in t.split(",")] for t in re.findall(r"vec3\(([^)]*)\)", glsl)]); wys = np.degrees(np.arctan2(R[:, 1], R[:, 0]))
    for typ, at, n in chunki(0, len(b)):
        if typ != b"SPOI": continue
        q = [*chunki(at, n)]; daj = lambda t: [x[1:] for x in q if x[0] == t]; (m, mn), = daj(b"MATX")[:1]; nazwa = b[m:m + mn].decode("latin1").split("\\")[-2]; plik = tmp / f"niebo-{nazwa}"
        if not plik.exists(): continue  # tego nieba nie używa żaden nastrój
        ile += 1; mam = plik.read_bytes(); obrot = struct.unpack_from("<f", mam)[0]; px = np.frombuffer(mam, "<f2", offset=4).reshape(512, 2048, 4)[..., :3].astype(float)
        kolor, jasno = daj(b"DXTC"); swiatlo = (dxt1(kolor[0] + 128, 2048, 512) / 255 * (np.frombuffer(b, np.uint8, 2048 * 512, jasno[0] + 128).reshape(512, 2048, 1) / 255) * 4) ** 2
        # kolory pośrednie DXT1 każdy dekoder zaokrągla po swojemu: do 1 z 255 na składową
        if (r := np.abs(np.sqrt(px) - np.sqrt(swiatlo)).max()) > 4 * 1.5 / 255: zle.append(f"niebo {nazwa}: obraz inny o {r:.3g}")
        v = np.frombuffer(b, "<f4", 149 * 5, daj(b"VXDT")[0][0]).reshape(-1, 5).astype(float); t = np.frombuffer(b, "<u2", 720, daj(b"IXDT")[0][0]).reshape(-1, 3)
        v = v[np.unique(t[(v[t, 1] > 0).any(1)])]; bok = np.hypot(v[:, 0], v[:, 2]); wiersz = np.interp(np.degrees(np.arctan2(v[:, 1], bok)), wys[::-1], R[::-1, 2])
        du = v[:, 3] - np.arctan2(v[:, 0], v[:, 2]) / (2 * np.pi) - obrot; du = np.abs(du - np.round(du))[bok > 1].max(); dv = np.abs(wiersz - v[:, 4]).max()
        if du > 2e-3 or dv > 2e-3: zle.append(f"niebo {nazwa}: kształt inny o {du:.3g}, {dv:.3g}")
    return ile, zle


def main():
    sys.stdout.reconfigure(encoding="utf-8"); co = int(sys.argv[1]) if len(sys.argv) > 1 else 12
    tmp = Path(tempfile.mkdtemp(prefix="dsf-dane-"))
    try:
        r = subprocess.run([str(HERE / "target/release/check.exe"), "zrzut", str(tmp), str(co)], capture_output=True, text=True, encoding="utf-8")
        if r.returncode: sys.exit(r.stdout + r.stderr)
        auta = [(p, int(p.name[5:])) for p in sorted(tmp.glob("auto-*")) if int(p.name[5:]) not in ZAPASOWE]; kom = [p for p in sorted(tmp.glob("komorka-*")) if (tmp / p.name).exists()]; ile = min(8, os.cpu_count() or 4)
        with ProcessPoolExecutor(ile) as pula, ProcessPoolExecutor(ile) as druga:  # osobne, bo m1 i m2 mają własne pliki common.py
            a = pula.map(auto, auta, chunksize=2); k = list(druga.map(komorki, [kom[i::ile * 3] for i in range(ile * 3) if kom[i::ile * 3]])); a = list(a)
        n, zn = nieba(tmp); komorki(kom[:1]); m = materialy(tmp / "materialy", set().union(*(q[1] for q in k)), co == 1); k = [x for q in k for x in q[0]]
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    print(f"auta: {len(a)}, trójkątów {sum(x[2] for x in a)}, różnych {sum(bool(x[1]) for x in a)}; pominięte {len(ZAPASOWE)} aut z kołem zapasowym w nadwoziu (błąd parsera)")
    print(f"miasto: {len(k)} komórek, trójkątów {sum(x[2] for x in k)}, różnych {sum(bool(x[1]) for x in k)}; materiałów różnych {len(m)}")
    print(f"nieba: {n}, różnych {len(zn)}")
    zle = [f"  {n}: {z}" for n, q, _ in a + k for z in q] + [f"  {z}" for z in m + zn]
    print("\n".join(zle[:40])); print("Zgodne z parserami Pythona" if not zle else f"ROZNICE: {len(zle)}"); return bool(zle)


if __name__ == "__main__":
    sys.exit(main())
