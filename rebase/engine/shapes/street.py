"""Things for the pavements of the switch "Fuller streets" (src/street.rs): nine models of Poly Haven (CC0, polyhaven.com), fewer triangles, all pictures in one; the plants in the boxes are ours.
    blender --background --factory-startup --python shapes/street.py -- FOLDER     FOLDER: NAME/NAME.gltf in 1k, as from api.polyhaven.com/files/NAME
Writes street.bin (how many; for each: points, triangles; x y z, normal, u v as f32; three u32) and street.png."""
import bpy, struct, sys, pathlib, numpy as np
HERE = pathlib.Path(__file__).resolve().parent; FROM = pathlib.Path(sys.argv[sys.argv.index("--") + 1]); TILE = 512; ACROSS = 4; DOWN = 4
MODELS = [("painted_wooden_bench", 630), ("planter_box_01", 1500), ("planter_box_03", 1500), ("metal_trash_can", 1500), ("trashbag", 900), ("outdoor_table_chair_set_01", 2400), ("standing_chalkboard_01", 800), ("utility_box_02", 1000), ("wooden_crate_02", 900)]
sheet = np.zeros((TILE * DOWN, TILE * ACROSS, 3), np.float32); tiles = {}; out = []
def tile(image):
    if image.name in tiles: return tiles[image.name]
    k = len(tiles); assert k < ACROSS * DOWN, "too many pictures"; i = image.copy(); i.scale(TILE, TILE); a = np.empty(TILE * TILE * 4, np.float32); i.pixels.foreach_get(a); a = a.reshape(TILE, TILE, 4)[::-1, :, :3]; x, y = k % ACROSS, k // ACROSS; sheet[y * TILE:(y + 1) * TILE, x * TILE:(x + 1) * TILE] = a; tiles[image.name] = (x, y); return x, y
def colour(m):
    n = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED"); l = n.inputs["Base Color"].links; seen = [l[0].from_node]
    while seen:
        q = seen.pop()
        if q.type == "TEX_IMAGE": return q.image
        seen += [k.from_node for i in q.inputs for k in i.links]
def flat(name, colours):
    "A picture of plain stripes; stripe k is at u = (k + .5) / number"
    i = bpy.data.images.new(name, TILE, TILE); a = np.ones((TILE, TILE, 4), np.float32); n = len(colours); r = np.random.default_rng(5)
    for k, c in enumerate(colours): a[:, k * TILE // n:(k + 1) * TILE // n, :3] = np.array(c) / 255 * (1 + .12 * (r.random((TILE, 1, 1)) - .5))
    i.pixels.foreach_set(a.ravel()); i.pack(); m = bpy.data.materials.new(name); m.use_nodes = True; t = m.node_tree.nodes.new("ShaderNodeTexImage"); t.image = i; m.node_tree.links.new(t.outputs[0], next(x for x in m.node_tree.nodes if x.type == "BSDF_PRINCIPLED").inputs["Base Color"]); return m
def made(name, points, faces, stripe, mat, n):
    "faces with the number of their stripe"
    m = bpy.data.meshes.new(name); m.from_pydata(points, [], faces); uv = m.uv_layers.new(name="UVMap").data; m.materials.append(mat)
    for p, k in zip(m.polygons, stripe):
        for j, l in enumerate(p.loop_indices): uv[l].uv = ((k + .5) / n, .2 + .2 * (j % 4))
    o = bpy.data.objects.new(name, m); bpy.context.collection.objects.link(o); return o
GREEN = [(44, 74, 30), (58, 92, 36), (76, 112, 44), (38, 62, 32), (226, 206, 226), (206, 176, 212), (238, 232, 240), (186, 150, 200)]
def bush(o, seed):
    "Leaves over the earth of a box"
    r = np.random.default_rng(seed); v = np.array([p.co[:] for p in o.data.vertices]); lo, hi = v.min(0), v.max(0); pts = []; fs = []; st = []
    for k in range(330):
        a, b = r.random(2); h = r.random(); x = lo[0] + (hi[0] - lo[0]) * (.12 + .76 * a); y = lo[1] + (hi[1] - lo[1]) * (.14 + .72 * b); top = .5 * (1 - .5 * abs(2 * a - 1) ** 2) * (1 - .4 * abs(2 * b - 1)); c = np.array([x, y, hi[2] - .07 + h * top]); d = r.normal(size=3); d[2] = abs(d[2]) + .3; d /= np.linalg.norm(d); e = np.cross(d, r.normal(size=3)); e /= np.linalg.norm(e); l, w = .11 + .06 * r.random(), .035; i = len(pts); pts += [tuple(c), tuple(c + d * l * .5 + e * w), tuple(c + d * l), tuple(c + d * l * .5 - e * w)]; fs.append((i, i + 1, i + 2, i + 3)); st.append(int(r.integers(4)))
    # hydrangeas, as on Lombard Street: balls of pale flowers between the leaves
    for k in range(22):
        a, b = r.random(2); x = lo[0] + (hi[0] - lo[0]) * (.1 + .8 * a); y = lo[1] + (hi[1] - lo[1]) * (.1 + .8 * b); top = .52 * (1 - .5 * abs(2 * a - 1) ** 2) * (1 - .4 * abs(2 * b - 1)); c = np.array([x, y, hi[2] + top * (.75 + .25 * r.random())]); q = .055 + .025 * r.random(); i = len(pts); col = 4 + int(r.integers(4))
        for z, w in ((-.6, .75), (.25, 1.)): pts.extend(tuple(c + q * np.array([w * np.cos(t), w * np.sin(t), z])) for t in np.arange(6) * np.pi / 3 + z)
        pts.append(tuple(c + [0, 0, q])); fs.extend((i + j, i + (j + 1) % 6, i + 6 + (j + 1) % 6, i + 6 + j) for j in range(6)); fs.extend((i + 6 + j, i + 6 + (j + 1) % 6, i + 12) for j in range(6)); st.extend([col] * 12)
    return made("leaves", pts, fs, st, flat("green", GREEN), 8)
for name, most in MODELS:
    bpy.ops.wm.read_factory_settings(use_empty=True); tiles_of = {}; bpy.ops.import_scene.gltf(filepath=str(FROM / name / f"{name}.gltf")); all = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    bpy.ops.object.select_all(action="DESELECT"); [o.select_set(True) for o in all]; bpy.context.view_layer.objects.active = all[0]; bpy.ops.object.make_single_user(object=True, obdata=True)
    if len(all) > 1: bpy.ops.object.join()
    o = bpy.context.view_layer.objects.active; bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM"); bpy.ops.object.transform_apply(); n = sum(len(p.vertices) - 2 for p in o.data.polygons)
    if n > most: d = o.modifiers.new("d", "DECIMATE"); d.ratio = most / n; bpy.ops.object.modifier_apply(modifier="d")
    if name.startswith("planter"):
        b = bush(o, 3 if name.endswith("1") else 8); bpy.ops.object.select_all(action="DESELECT"); b.select_set(True); o.select_set(True); bpy.context.view_layer.objects.active = o; names = [u.name for u in o.data.uv_layers]; b.data.uv_layers[0].name = names[0]; bpy.ops.object.join()
    m = o.data; m.calc_loop_triangles(); uv = m.uv_layers.active.data; v = np.array([p.co[:] for p in m.vertices]); lo, hi = v.min(0), v.max(0); mid = (lo + hi) / 2; seen = {}; points = []; tris = []; off = 0
    for f in m.loop_triangles:
        x, y = tile(colour(m.materials[f.material_index])); us = np.array([uv[l].uv[:] for l in f.loops]); base = np.floor(us.mean(0)); us = us - base; off = max(off, float(max(-us.min(), us.max() - 1))); us = np.clip(us, .004, .996)
        for l, n, u in zip(f.loops, f.split_normals, us):
            p = m.vertices[m.loops[l].vertex_index].co; q = (round(p.x - mid[0], 4), round(p.z - lo[2], 4), round(-(p.y - mid[1]), 4), round(n[0], 3), round(n[2], 3), round(-n[1], 3), round((x + u[0]) / ACROSS, 5), round((y + 1 - u[1]) / DOWN, 5)); k = seen.setdefault(q, len(points)); tris.append(k)
            if k == len(points): points.append(q)
    print("made", name, len(points), "points", len(tris) // 3, "triangles", np.round(hi - lo, 2), f"uv outside {off:.2f}"); out.append(struct.pack("<II", len(points), len(tris)) + b"".join(struct.pack("<8f", *p) for p in points) + struct.pack(f"<{len(tris)}I", *tris))
(HERE / "street.bin").write_bytes(struct.pack("<I", len(out)) + b"".join(out))
h, w, _ = sheet.shape; i = bpy.data.images.new("out", w, h); i.colorspace_settings.name = "sRGB"; a = np.ones((h, w, 4), np.float32); a[..., :3] = sheet[::-1]; i.pixels.foreach_set(a.ravel()); i.filepath_raw = str(HERE / "street.png"); i.file_format = "PNG"; i.save()
