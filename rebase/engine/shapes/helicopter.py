"""The police helicopter, made in Blender from nothing (the game has none to be seen). Writes helicopter.bin (points) and helicopter.png (picture) beside this file, which copter.rs reads.
    blender --background --factory-startup --python rebase/engine/shapes/helicopter.py
Blender looks along -Y with Z up; the engine along +Z with Y up: (x, z, -y)."""
import bpy, bmesh, math, struct, sys
import numpy as np
from pathlib import Path
from mathutils import Vector
HERE = Path(__file__).resolve().parent; SIZE = 4096; OUT = 2048
MAIN, TAIL = (0, -.1, 1.75), (.3, 6.55, .75)  # middles of the two rotors, as in copter.rs
PAINT, GLASS, BLACK, STEEL, RED, LAMP, SEAM = range(7)
bpy.ops.wm.read_factory_settings(use_empty=True); scene = bpy.context.scene; parts = []

def add(name, points, faces, kind, bone=0, smooth=True, bevel=0, smoother=0):
    m = bpy.data.meshes.new(name); m.from_pydata(points, [], faces); m.validate(); o = bpy.data.objects.new(name, m); scene.collection.objects.link(o)
    b = bmesh.new(); b.from_mesh(m); bmesh.ops.remove_doubles(b, verts=b.verts, dist=1e-5); bmesh.ops.recalc_face_normals(b, faces=b.faces); b.to_mesh(m); b.free()
    if bevel: q = o.modifiers.new("b", "BEVEL"); q.width = bevel; q.segments = 2; q.limit_method = "ANGLE"
    if smoother: q = o.modifiers.new("s", "SUBSURF"); q.levels = q.render_levels = smoother
    bpy.context.view_layer.objects.active = o; o.select_set(True)
    for q in list(o.modifiers): bpy.ops.object.modifier_apply(modifier=q.name)
    o.select_set(False); m = o.data
    for p in m.polygons: p.use_smooth = smooth
    k = m.attributes.new("kind", "FLOAT", "FACE"); k.data.foreach_set("value", [float(kind(p.center) if callable(kind) else kind) for p in m.polygons])
    k = m.attributes.new("bone", "FLOAT", "FACE"); k.data.foreach_set("value", [float(bone)] * len(m.polygons)); parts.append(o); return o
def loft(name, rings, kind, n=20, power=2.3, **more):
    """rings: y, height of the middle, half width, half height up, half height down"""
    points = []; faces = []
    for y, mid, w, up, low in rings:
        for k in range(n):
            a = 2 * math.pi * k / n; s, c = math.sin(a), math.cos(a); f = lambda v: math.copysign(abs(v) ** (2 / power), v); points.append((f(s) * w, y, mid + f(c) * (up if c > 0 else low)))
    for i in range(len(rings) - 1):
        for k in range(n): a, b = i * n + k, i * n + (k + 1) % n; faces.append((a, b, b + n, a + n))
    faces += [tuple(range(n)), tuple(range(len(points) - n, len(points)))]; return add(name, points, faces, kind, **more)
def box(name, lo, hi, kind, bevel=.012, turn=None, **more):
    p = [Vector((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])]
    if turn: p = [turn(v) for v in p]
    return add(name, p, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], kind, bevel=bevel, smooth=False, **more)
def tube(name, line, r, kind, n=10, **more):
    line = [Vector(p) for p in line]; points = []; faces = []
    for i, p in enumerate(line):
        d = (line[min(i + 1, len(line) - 1)] - line[max(i - 1, 0)]).normalized(); x = d.cross(Vector((0, 0, 1)) if abs(d.z) < .9 else Vector((1, 0, 0))).normalized(); y = d.cross(x)
        points += [tuple(p + (x * math.cos(a) + y * math.sin(a)) * r) for a in (2 * math.pi * k / n for k in range(n))]
    for i in range(len(line) - 1):
        for k in range(n): a, b = i * n + k, i * n + (k + 1) % n; faces.append((a, b, b + n, a + n))
    faces += [tuple(range(n)), tuple(range(len(points) - n, len(points)))]; return add(name, points, faces, kind, **more)

# the cabin: glass at the nose, the doors' windows
def cabin(c):
    y, z = -c.y, c.z; roof = .98 if y < 1. else .98 - (y - 1.) * .55
    if y > 1.02 and -.02 - max(y - 1.9, 0) * .15 < z < roof + .05: return SEAM if abs(c.x) < .035 and y < 2.2 else GLASS
    for a, b in ((.98, .16), (.06, -.78)):
        if b < y < a and .2 < z < .86: return GLASS
    return PAINT
loft("cabin", [(-2.78, -.2, .05, .05, .05), (-2.68, -.19, .3, .2, .2), (-2.4, -.13, .55, .42, .37), (-1.95, -.02, .74, .68, .55), (-1.45, .1, .87, .86, .72), (-.9, .16, .94, .98, .8), (-.3, .18, .96, 1.02, .84), (.3, .2, .95, 1.02, .83), (.9, .25, .86, .96, .78), (1.4, .34, .68, .8, .65), (1.95, .46, .46, .55, .46), (2.5, .54, .3, .33, .31)], cabin, n=40, smoother=1)
loft("boom", [(2.4, .54, .31, .33, .32), (3.4, .6, .235, .24, .24), (5., .68, .165, .165, .165), (6.5, .76, .115, .115, .115), (6.78, .77, .05, .05, .05)], PAINT, n=24, power=2)
loft("engine", [(-1.15, 1.1, .12, .1, .2), (-.95, 1.14, .34, .22, .2), (-.4, 1.17, .43, .3, .2), (.5, 1.15, .44, .32, .2), (1.3, 1.05, .36, .28, .2), (1.95, .9, .2, .16, .15), (2.1, .87, .06, .05, .05)], PAINT, n=24, power=2.8, smoother=1)
for x in (-1, 1): tube("pipe", [(x * .3, 1., 1.3), (x * .4, 1.25, 1.42), (x * .46, 1.55, 1.5)], .085, STEEL); box("intake", (x * .4 - .05, -.72, 1.12), (x * .4 + .05, -.3, 1.34), BLACK)
tube("mast", [(0, -.1, 1.3), (0, -.1, 1.8)], .065, STEEL)
fin = lambda v: Vector((v.x, v.y + (v.z - .75) * .45, v.z)); box("fin", (-.035, 6.1, .78), (.035, 6.75, 1.95), PAINT, .03, fin); fin2 = lambda v: Vector((v.x, v.y - (v.z - .75) * .4, v.z)); box("fin low", (-.03, 6.2, .02), (.03, 6.7, .74), PAINT, .025, fin2)
box("wing", (-1.05, 4.95, .645), (1.05, 5.35, .69), PAINT, .018)
for x in (-1, 1): box("plate", (x * 1.05 - .02, 4.9, .42), (x * 1.05 + .02, 5.5, .98), PAINT, .015)
tube("shaft", [(.08, 6.55, .75), (.3, 6.55, .75)], .045, STEEL); box("beacon", (-.05, 6.95, 1.93), (.05, 7.1, 2.02), RED, .02); box("beacon low", (-.06, -.3, -.72), (.06, -.15, -.64), RED, .02)
for x in (-1, 1):
    tube("skid", [(x * 1.08, 1.6, -1.3), (x * 1.08, -1.5, -1.3), (x * 1.08, -1.85, -1.22), (x * 1.08, -2.05, -1.05)], .045, STEEL)
    for y in (-.95, .85): tube("leg", [(0, y, -.6), (x * .5, y, -.68), (x * .85, y, -.95), (x * 1.08, y, -1.3)], .038, STEEL)
    box("step", (x * .98 - .08, -.95, -1.02), (x * .98 + .08, .6, -.99), BLACK)
tube("lamp", [(0, -1.55, -.85), (0, -1.95, -.9)], .17, BLACK, n=18); tube("glass of the lamp", [(0, -1.94, -.899), (0, -1.97, -.903)], .15, LAMP, n=18); tube("arm", [(0, -1.7, -.5), (0, -1.7, -.85)], .05, STEEL)
loft("eye", [(-2.3, -.66, .06, .06, .06), (-2.2, -.66, .13, .13, .13), (-2.05, -.66, .15, .15, .15), (-1.95, -.66, .08, .08, .08)], BLACK, n=16, power=2); tube("wire", [(0, 2.9, .9), (0, 2.95, 1.25)], .012, BLACK, n=6)
# rotors: bones 1 and 2
for k in range(4):
    a = k * math.pi / 2; c, s = math.cos(a), math.sin(a)
    def turn(v, c=c, s=s): z = v.z + v.y * .12 - .05 * (v.x / 5) ** 2; return Vector((v.x * c - v.y * s, v.x * s + v.y * c, z)) + Vector(MAIN)
    box("blade", (.3, -.13, -.012), (5., .13, .014), BLACK, .008, turn, bone=1); box("grip", (.08, -.05, -.035), (.62, .05, .035), STEEL, .01, turn, bone=1)
    def turn(v, c=c, s=s): return Vector((v.z + v.y * .2, v.x * c - v.y * s, v.x * s + v.y * c)) + Vector(TAIL)
    box("tail blade", (.06, -.06, -.008), (.85, .06, .008), BLACK, .004, turn, bone=2)
tube("hub", [tuple(Vector(MAIN) + Vector((0, 0, z))) for z in (-.1, .1)], .15, STEEL, n=16, bone=1); tube("tail hub", [tuple(Vector(TAIL) + Vector((x, 0, 0))) for x in (-.05, .06)], .07, STEEL, n=12, bone=2)

bpy.ops.object.select_all(action="DESELECT")
for o in parts: o.select_set(True)
bpy.context.view_layer.objects.active = parts[0]; bpy.ops.object.join(); o = bpy.context.object; m = o.data
bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.mesh.quads_convert_to_tris(); bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=.003, area_weight=0.); bpy.ops.object.mode_set(mode="OBJECT")
# what lies where in the picture: place, kind, and the shade between the parts
scene.render.engine = "CYCLES"; scene.cycles.device = "CPU"; scene.cycles.samples = 1; scene.render.bake.margin = 6
mat = bpy.data.materials.new("m"); mat.use_nodes = True; o.data.materials.clear(); o.data.materials.append(mat); t = mat.node_tree; t.nodes.clear(); out = t.nodes.new("ShaderNodeOutputMaterial"); em = t.nodes.new("ShaderNodeEmission"); t.links.new(em.outputs[0], out.inputs[0]); img = t.nodes.new("ShaderNodeTexImage"); t.nodes.active = img
def bake(kind, source=None):
    i = bpy.data.images.new(kind + str(source), SIZE, SIZE, float_buffer=True, alpha=True); i.colorspace_settings.name = "Non-Color"; img.image = i
    for l in list(em.inputs[0].links): t.links.remove(l)
    if source: t.links.new(source, em.inputs[0])
    bpy.ops.object.bake(type=kind); a = np.empty(SIZE * SIZE * 4, np.float32); i.pixels.foreach_get(a); return a.reshape(SIZE, SIZE, 4)
geo = t.nodes.new("ShaderNodeNewGeometry"); attr = t.nodes.new("ShaderNodeAttribute"); attr.attribute_name = "kind"
place = bake("EMIT", geo.outputs["Position"]); way = bake("EMIT", geo.outputs["Normal"]); kind = bake("EMIT", attr.outputs["Fac"])[..., 0]; scene.cycles.samples = 48; shade = bake("AO")[..., 0]
x, y, z = place[..., 0], -place[..., 1], place[..., 2]  # y: ahead
rng = np.random.default_rng(1)
def noise(s, seed):
    r = np.random.default_rng(seed).random((32, 32, 32)); q = [v * s for v in (x, y, z)]; i = [np.floor(v).astype(int) for v in q]; f = [v - a for v, a in zip(q, i)]; f = [v * v * (3 - 2 * v) for v in f]; all_ = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1): all_ = all_ + r[(i[0] + a) % 32, (i[1] + b) % 32, (i[2] + c) % 32] * (f[0] if a else 1 - f[0]) * (f[1] if b else 1 - f[1]) * (f[2] if c else 1 - f[2])
    return all_
c = np.zeros((SIZE, SIZE, 3), np.float32); put = lambda where, rgb: c.__setitem__(where, np.array(rgb, np.float32) / 255); near = lambda v, at, w: np.abs(v - at) < w
paint = np.round(kind) == PAINT; put(paint, (222, 225, 228)); dark = (18, 34, 74)
low = .02 + np.clip(-y - 1., 0, 9) * .1; put(paint & (z < low) & (y > -7), dark); put(paint & near(z, low + .05, .022), (196, 158, 64)); put(paint & (y < -6.05) & (z > .95), dark); put(paint & near(z, 1.75, .06) & (y < -6.3), (196, 158, 64))
# the word on both sides of the boom and the doors, drawn by Blender's own font into a small picture
def word(text, height, at, mid, right):
    cu = bpy.data.curves.new("t", "FONT"); cu.body = text; cu.align_x = "CENTER"; cu.align_y = "CENTER"; cu.size = 1; cu.offset = .025; w = bpy.data.objects.new("t", cu); scene.collection.objects.link(w); e = w.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); e.calc_loop_triangles(); p = np.array([v.co[:2] for v in e.vertices]) * height; side = (x > .05) if not right else (x < -.05); u = (y - at) * (-1 if not right else 1); u = -u if False else u; v = z - mid; hit = np.zeros(x.shape, bool)
    box_ = paint & side & (np.abs(u) < np.abs(p[:, 0]).max() + .01) & (np.abs(v) < np.abs(p[:, 1]).max() + .01); U, V = u[box_], v[box_]; h = np.zeros(U.shape, bool)
    for tri in e.loop_triangles:
        a, b, d = (p[i] for i in tri.vertices); s = lambda p0, p1: (U - p0[0]) * (p1[1] - p0[1]) - (V - p0[1]) * (p1[0] - p0[0]); q = [s(a, b), s(b, d), s(d, a)]; h |= ((q[0] >= 0) & (q[1] >= 0) & (q[2] >= 0)) | ((q[0] <= 0) & (q[1] <= 0) & (q[2] <= 0))
    hit[box_] = h; return hit
for right in (False, True):
    put(word("POLICE", .3, -3.45, .67, right), dark); put(word("POLICE", .34, .1, -.22, right), (236, 238, 240))
# seams of the doors and plates, rivets
body = paint & (np.abs(way[..., 0]) > .25) & (y > -1.3) & (y < 1.4); seam = body & (near(y, 1.0, .008) | near(y, .11, .008) | near(y, -.83, .008)) & (z > -.5) & (z < .95) | body & near(z, -.5, .008) & (y > -.83) & (y < 1.) | paint & (np.abs(y + 2.4) < .008) | paint & near(y, -4.9, .006) | paint & (z > 1.02) & (near(y, .2, .007) | near(y, -.9, .007)); c[seam] *= .3
rivet = paint & ~seam & (np.hypot((y * 12 + .5) % 1 - .5, ((z - .5) * 40) % 1 * 0) < .12) & (near(z, 1.03, .008) | near(z, -.56, .008)); c[rivet] *= .7
handle = body & near(z, .08, .018) & (near(y, .24, .07) | near(y, -.7, .07)); put(handle, (70, 72, 76))
for k, rgb in ((GLASS, (17, 23, 30)), (BLACK, (26, 26, 28)), (STEEL, (104, 107, 112)), (RED, (190, 24, 18)), (LAMP, (255, 250, 232)), (SEAM, (40, 42, 46))): put(np.round(kind) == k, rgb)
tip = (np.round(kind) == BLACK) & (np.hypot(x, y - .1) > 4.6) & (z > 1.5); put(tip, (214, 176, 40)); sky = np.round(kind) == GLASS
# the glass: dark below, sky above with a hard edge like a skyline, two slanting streaks of light, the seats and heads of the crew behind it
edge = .42 + .07 * np.sign(np.sin(y * 9.)) * (np.sin(y * 23.) > 0) + .05 * np.sin(y * 4.); up = np.clip((z - edge) / .6, 0, 1); glass = np.stack([.05 + up * .30, .065 + up * .38, .085 + up * .47], -1); far_ = z < edge; glass[far_] *= .75
streak_ = (np.abs(((y * .9 + z * .7) % 1.1) - .3) < .035) | (np.abs(((y * .9 + z * .7) % 1.1) - .42) < .012); glass[streak_] += .12
for sy in (1.25, -.25): head = np.hypot(y - sy, (z - .62) * 1.0) < .13; back = (np.abs(y - sy + .12) < .17) & (z < .5); glass[head | back] = glass[head | back] * .35 + .012
c[sky] = glass[sky]
# frames of the doors and windows, vents, the number, warnings
frame = body & ((near(y, .98, .028) | near(y, .16, .028) | near(y, .06, .028) | near(y, -.78, .028)) & (z > .17) & (z < .89) | (near(z, .2, .022) | near(z, .86, .022)) & (y > -.8) & (y < 1.)); put(frame, (38, 41, 48))
vent = paint & (z > 1.02) & (y < -.95) & (y > -1.5) & (((y * 22) % 1) < .45) & (np.abs(x) > .12); put(vent, (34, 36, 40))
put(paint & near(y, -5.75, .1) & (z > .5) & (z < .95), (196, 30, 24))
for right in (False, True): put(word("SF 21", .2, -2.05, 1., right), dark)
dirt = .82 + .18 * np.clip(noise(2.3, 1) * .6 + noise(9., 2) * .4 + .35, 0, 1); streak = np.clip((-y - 1.2) * .5, 0, 1) * np.clip(z - .6, 0, 1) * np.clip(noise(5., 3) * 1.4 - .2, 0, 1); glow = np.round(kind) == LAMP
c *= np.where(glow, 1, dirt * (1 - .45 * streak) * np.clip(.3 + .75 * shade, 0, 1))[..., None]
# sRGB values were mixed as they are; half the size
c = np.clip(c, 0, 1).reshape(OUT, SIZE // OUT, OUT, SIZE // OUT, 3).mean((1, 3)); i = bpy.data.images.new("out", OUT, OUT); i.colorspace_settings.name = "sRGB"; a = np.ones((OUT, OUT, 4), np.float32); a[..., :3] = c; i.pixels.foreach_set(a.ravel()); i.filepath_raw = str(HERE / "helicopter.png"); i.file_format = "PNG"; i.save()
m = o.data; m.calc_loop_triangles(); uv = m.uv_layers.active.data; bone = m.attributes["bone"].data; seen = {}; points = []; tris = []
for f in m.loop_triangles:
    b = int(round(bone[f.polygon_index].value)); mid = ((0, 0, 0), MAIN, TAIL)[b]
    for l, n in zip(f.loops, f.split_normals):
        p = m.vertices[m.loops[l].vertex_index].co; q = [p[k] - mid[k] for k in range(3)]; u = uv[l].uv; v = (round(q[0], 4), round(q[2], 4), round(-q[1], 4), round(n[0], 3), round(n[2], 3), round(-n[1], 3), round(u[0], 5), round(1 - u[1], 5), b); k = seen.setdefault(v, len(points)); tris.append(k)
        if k == len(points): points.append(v)
(HERE / "helicopter.bin").write_bytes(struct.pack("<II", len(points), len(tris)) + b"".join(struct.pack("<8fI", *v) for v in points) + struct.pack(f"<{len(tris)}I", *tris)); print("points", len(points), "triangles", len(tris) // 3)
