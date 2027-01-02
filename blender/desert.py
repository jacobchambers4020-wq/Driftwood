"""What the West Sea's desert isles are made of: statues, carved columns, doors and domes, wind-cut rock, camels, cactus, market goods.

    python3 blender/desert.py          -> game/data/desert.glb, game/data/desert_low.glb (and desert.blend)
    python3 blender/desert.py king     only that one (to look at)

Each stands at its own origin, its front to -y, about a person's size or less: the game makes them as big as they're wanted. Each comes
three times: near, low (a laptop) and far (from a way off, and what's solid of it). Our own designs.
"""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ONLY = [a for a in sys.argv[1:] if not a.startswith("-")]
from people import *
from mathutils import Matrix, Vector
import ship
TAU = math.tau

LOOKS.update({
    # (stone's left pale: each isle gives it its own colour)
    "sand": ((0.80, 0.74, 0.66), 0.95, 0.0, "stone"), "fur": ((0.52, 0.33, 0.17), 0.95, 0.0, "hair"), "crimson": ((0.42, 0.03, 0.03), 0.9, 0.0, "wool"), "indigo": ((0.05, 0.09, 0.30), 0.9, 0.0, "wool"),
    "cream": ((0.78, 0.66, 0.46), 0.9, 0.0, "wool"), "clay": ((0.56, 0.23, 0.11), 0.85, 0.0, "stone"), "clay2": ((0.66, 0.42, 0.24), 0.85, 0.0, "stone"), "glaze": ((0.03, 0.20, 0.30), 0.25, 0.0, None),
    "basket": ((0.46, 0.30, 0.14), 0.9, 0.0, "braid"), "sack": ((0.50, 0.38, 0.24), 0.95, 0.0, "linen"), "saffron": ((0.80, 0.42, 0.03), 1.0, 0.0, "stone"), "chilli": ((0.50, 0.05, 0.02), 1.0, 0.0, "stone"),
    "cumin": ((0.34, 0.20, 0.07), 1.0, 0.0, "stone"), "mint": ((0.16, 0.26, 0.07), 1.0, 0.0, "stone"), "green": ((0.12, 0.25, 0.09), 0.6, 0.0, "skin"), "aloe": ((0.16, 0.30, 0.17), 0.45, 0.0, "skin"),
    "thorn": ((0.80, 0.74, 0.56), 0.8, 0.0, None), "bloom": ((0.80, 0.08, 0.22), 0.7, 0.0, None), "deadwood": ((0.32, 0.25, 0.18), 0.95, 0.0, "hair"), "oak": ((0.22, 0.11, 0.05), 0.8, 0.0, "hair"), "iron": ((0.07, 0.07, 0.08), 0.5, 0.7, None),
    "tile": ((0.80, 0.80, 0.80), 0.25, 0.0, None),
})
GRAIN["stone"] = (150, 0.7, 0.30)

A = np.array

def box(p, c, r, k=0.0):
    q = [np.abs(p[i] - c[i]) - r[i] + k for i in range(3)]
    return np.sqrt(sum(np.maximum(a, 0) ** 2 for a in q)) + np.minimum(np.maximum(np.maximum(q[0], q[1]), q[2]), 0) - k

def layers(z, seed, f=1.0):
    """How far each bed of rock stands out, -1 to 1, by height."""
    r = np.random.default_rng(seed)
    at = np.cumsum(r.uniform(0.03, 0.13, 60)) * f - 0.4
    out = r.uniform(-1, 1, 61)
    i = np.searchsorted(at, z)
    lo = np.clip(i, 0, 59)
    # (sharp on top of a hard bed, worn under it)
    t = smooth(0.0, 0.018 * f, np.abs(at[lo] - z))
    return out[i] * t + (1 - t) * 0.5 * (out[i] + out[np.clip(i + 1, 0, 60)])

def banded(seed, f=1.0, much=0.34):
    """Rock's paint: a shade for each bed, stains running down."""
    r = np.random.default_rng(seed + 1)
    at = np.cumsum(r.uniform(0.02, 0.10, 90)) * f - 0.4
    tone = r.uniform(1 - much, 1 + much * 0.35, 91)
    warm = r.uniform(-0.10, 0.10, 91)
    def paint(q):
        z = q[2] + 0.02 * noise(q, 0.25, seed)
        i = np.searchsorted(at, z)
        c = tone[i] * (1 + 0.10 * noise(q, 0.05, seed + 2)) * (1 - 0.22 * smooth(0.1, 0.8, noise(q, 0.06, seed + 3, (1, 1, 7))))
        return np.stack([c * (1 + np.abs(warm[i])), c, c * (1 - np.abs(warm[i]) * 1.3)], 1)
    return paint

def worn(seed, dark=0.25):
    def paint(q):
        c = 1 - dark * smooth(0.0, 0.9, noise(q, 0.10, seed)) + 0.08 * noise(q, 0.03, seed + 1)
        c = c * (1 - 0.18 * smooth(0.2, 0.8, noise(q, 0.045, seed + 2, (1, 1, 9))))
        return np.stack([c * 1.02, c, c * 0.97], 1)
    return paint

# ---- statues: our own people, posed and turned to stone ----

def statue(name, pieces, turns, extra, base, step=0.0052, tris=26000, dark=0.3):
    """`pieces`: (blend file, names). `turns`: for each bone, (axis, angle) about its joint, one after another."""
    for file, names in pieces:
        with bpy.data.libraries.load(os.path.join(HERE, file + ".blend")) as (src, dst):
            dst.objects = [n for n in src.objects if n in names]
        for o in dst.objects: bpy.context.collection.objects.link(o)
    bpy.context.view_layer.update()
    rig = [o for o in bpy.data.objects if o.type == "ARMATURE"]
    joint = {b.name: np.array(rig[0].matrix_world @ b.head_local) for b in rig[0].data.bones}
    parent = {"fore.L": "arm.L", "fore.R": "arm.R", "shin.L": "thigh.L", "shin.R": "thigh.R"}
    def turn(bone):
        m = Matrix.Identity(4)
        for axis, a in turns.get(bone, []):
            j = Vector(joint[bone]); m = Matrix.Translation(j) @ Matrix.Rotation(a, 4, axis) @ Matrix.Translation(-j) @ m
        return turn(parent[bone]) @ m if bone in parent else m
    M = {b: np.array(turn(b)) for b in joint}
    vs, ts = [], []
    for o in [o for o in bpy.data.objects if o.type == "MESH" and o.name.split(".")[0] in sum([list(n) for _, n in pieces], [])]:
        me = o.data; v = verts(me); h = np.c_[v, np.ones(len(v))]
        w = np.zeros((len(v), len(joint))); names = list(joint); g = {q.index: q.name for q in o.vertex_groups}
        for q in me.vertices:
            for e in q.groups:
                if g.get(e.group) in joint: w[q.index, names.index(g[e.group])] = e.weight
        bare = w.sum(1) < 1e-4; w[bare, names.index("head" if o.name.startswith(("head", "hair", "beard", "crown", "bandana")) else "torso")] = 1
        w /= w.sum(1, keepdims=True)
        v = sum(w[:, i:i + 1] * (h @ M[b].T)[:, :3] for i, b in enumerate(names))
        me.calc_loop_triangles()
        vs.append(v); ts.append(np.array([tuple(t.vertices) for t in me.loop_triangles]))
    for o in list(bpy.data.objects): bpy.data.objects.remove(o)
    for a, b in extra: vs.append(np.array(a)); ts.append(np.array(b))
    v, t = pile(list(zip(vs, ts)))
    me = bpy.data.meshes.new("raw"); me.from_pydata(v.tolist(), [], t.tolist())
    o = bpy.data.objects.new("raw", me); bpy.context.collection.objects.link(o); bpy.context.view_layer.objects.active = o
    # one skin over it all, as if out of one block
    m = o.modifiers.new("r", "REMESH"); m.mode = "VOXEL"; m.voxel_size = step
    bpy.ops.object.modifier_apply(modifier="r")
    me = o.data; v = verts(me); me.calc_loop_triangles(); t = np.array([tuple(q.vertices) for q in me.loop_triangles])
    bpy.data.objects.remove(o)
    q = v.T
    n = noise(q, 0.05, 31); v = v + (0.0016 * n)[:, None] * np.array([1, 1, 0.5])
    # (they face the other way)
    v[:, :2] *= -1
    parts = [solid("s", v, t, tris, "sand", worn(7, dark), 2)] + base()
    return merge(name, parts)

def plinth(w, d, h, seed=3):
    def make():
        f = lambda p: cut(np.minimum(np.minimum(box(p, (0, 0, -h / 2), (w, d, h / 2), 0.006), box(p, (0, 0, -0.02), (w + 0.03, d + 0.03, 0.02), 0.006)), box(p, (0, 0, -h + 0.03), (w + 0.04, d + 0.04, 0.03), 0.006)) - 0.003 * noise(p, 0.05, seed), sunny(p, -d, -h * 0.52, h * 0.30), 0.003)
        return [clay("p", f, (-w - 0.06, -d - 0.06, -h - 0.02), (w + 0.06, d + 0.06, 0.02), 0.0075, 7000, "sand", worn(9), 1)]
    return make

def sunny(p, y, z, r):
    """The king's sun, to be cut into a face at y."""
    x, w = p[0], p[2] - z
    a, l = np.arctan2(w, x), np.hypot(x, w)
    ring = np.abs(l - r * 0.42) - r * 0.07
    rays = np.maximum(np.abs(l - r * 0.78) - r * 0.20, l * np.abs(np.sin(a * 4)) / 4 * 0.9 - r * 0.018)
    return np.maximum(np.minimum(ring, rays), np.abs(p[1] - y) - 0.012)

X, Y, Z = "X", "Y", "Z"

def king():
    # both hands on the pommel of a sword stood point down before him
    sword = pile([tube([(0, 0.30, 0.0), (0, 0.30, 0.10), (0, 0.30, 0.86), (0, 0.30, 0.88)], [0.010, 0.040, 0.050, 0.02], 8, 0.35, (0, 1, 0)), tube([(-0.17, 0.30, 0.90), (0, 0.30, 0.885), (0.17, 0.30, 0.90)], [0.022, 0.026, 0.022], 8), tube([(0, 0.30, 0.88), (0, 0.30, 1.06)], [0.019, 0.019], 8), tube([(0, 0.30, 1.05), (0, 0.30, 1.08), (0, 0.30, 1.115)], [0.02, 0.036, 0.012], 10)])
    t = {}
    for s, k in ((1, "R"), (-1, "L")):
        t["arm." + k] = [(Y, s * (ARM - 0.16)), (X, 0.40)]
        t["fore." + k] = [(Y, s * 0.10), (X, 0.92), (Z, s * 0.60)]
    return statue("king", [("people", ("head", "hands", "legs", "coat", "hair_long", "beard")), ("birds", ("crown",))], t, [sword], plinth(0.40, 0.36, 0.30))

def bearer():
    # a giant with a slab on their shoulders, both hands up to it
    slab = box_mesh((0, 0.0, 1.885), (0.44, 0.30, 0.080))
    top = box_mesh((0, 0.0, 1.995), (0.50, 0.36, 0.035))
    t = {"thigh.R": [(X, 0.10)], "thigh.L": [(X, -0.05)]}
    for s, k in ((1, "R"), (-1, "L")):
        t["arm." + k] = [(Y, -s * 1.02), (X, 0.10)]
        t["fore." + k] = [(Y, -s * 0.98)]
    return statue("bearer", [("people", ("head", "hands", "legs", "shirt", "beard", "hair_tied"))], t, [slab, top], plinth(0.36, 0.34, 0.16))

def box_mesh(c, r):
    v = np.array([(c[0] + a * r[0], c[1] + b * r[1], c[2] + d * r[2]) for a in (-1, 1) for b in (-1, 1) for d in (-1, 1)], float)
    return v, np.array([(0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1), (2, 3, 7), (2, 7, 6), (0, 2, 6), (0, 6, 4), (1, 5, 7), (1, 7, 3)])

def lion():
    """A great maned beast lying with its head up: ram's horns, a broken ear, paws before it. 2 m from paws to tail."""
    def f(p):
        q = [np.abs(p[0]), p[1], p[2]]
        d = egg(q, (0, 0.34, 0.34), (0.25, 0.62, 0.27))                                     # the body
        d = join(d, egg(q, (0.15, 0.70, 0.27), (0.17, 0.27, 0.27)), 0.07)                    # haunches
        d = join(d, egg(q, (0, -0.16, 0.44), (0.24, 0.26, 0.34)), 0.10)                      # chest
        d = join(d, rod(q, (0.17, -0.10, 0.20), (0.18, -0.34, 0.09), 0.100, 0.082), 0.05)
        d = join(d, rod(q, (0.18, -0.34, 0.085), (0.18, -0.78, 0.075), 0.080, 0.070), 0.04)  # forelegs
        d = join(d, egg(q, (0.18, -0.82, 0.075), (0.092, 0.12, 0.075)), 0.03)
        for i in range(3): d = cut(d, rod(q, (0.145 + 0.035 * i, -0.96, 0.10), (0.145 + 0.035 * i, -0.84, 0.16), 0.006), 0.010)
        d = join(d, rod(q, (0.24, 0.76, 0.07), (0.25, 0.42, 0.06), 0.075, 0.062), 0.04)       # hind feet
        mane = egg(q, (0, -0.20, 0.82), (0.27, 0.23, 0.33))
        lock = np.abs(np.sin(np.arctan2(p[0], p[2] - 0.84) * 13 + 2.2 * noise(p, 0.14, 2) + p[1] * 9))
        d = join(d, mane - 0.020 * lock, 0.05)
        h = egg(q, (0, -0.34, 0.93), (0.150, 0.175, 0.165))                                   # the head
        h = join(h, egg(q, (0, -0.49, 0.865), (0.080, 0.105, 0.072)), 0.05)
        h = join(h, egg(q, (0.040, -0.545, 0.858), (0.045, 0.05, 0.042)), 0.02)
        h = join(h, rod(q, (0, -0.42, 0.975), (0, -0.575, 0.905), 0.032, 0.026), 0.03)
        h = join(h, rod(q, (0.022, -0.455, 1.00), (0.105, -0.405, 1.005), 0.022, 0.016), 0.03)
        h = cut(h, egg(q, (0.066, -0.475, 0.965), (0.030, 0.028, 0.019)), 0.012)
        h = np.minimum(h, egg(q, (0.066, -0.452, 0.964), (0.022, 0.022, 0.017)))
        h = cut(h, rod(q, (0, -0.60, 0.842), (0.062, -0.545, 0.835), 0.006), 0.008)
        h = cut(h, rod(q, (0, -0.605, 0.87), (0, -0.60, 0.845), 0.006), 0.006)
        h = join(h, egg(q, (0, -0.50, 0.790), (0.05, 0.05, 0.07)), 0.03)                      # a plaited beard
        for i in range(4): h = join(h, egg(q, (0, -0.505 + 0.012 * i, 0.74 - 0.052 * i), (0.042 - 0.006 * i, 0.036, 0.034)), 0.006)
        ear = egg(q, (0.135, -0.27, 1.09), (0.045, 0.03, 0.062))
        h = np.where((p[0] < 0) & (p[2] > 1.07), h, join(h, ear, 0.02))
        # horns: back, down and round
        pts = [(0.10 + 0.13 * math.sin(a * 0.5) + 0.03 * a / 5, -0.27 + 0.125 * math.sin(a) + 0.02 * a, 1.01 + 0.13 * math.cos(a) - 0.01 * a) for a in np.linspace(0.0, 4.9, 15)]
        for i in range(14):
            r = 0.050 * (1 - i / 15)
            h = np.minimum(h, rod(q, pts[i], pts[i + 1], r + 0.004, r * 0.93))
        d = join(d, h, 0.018)
        # the tail, round its side
        tail = [(0.0, 0.92, 0.20), (0.18, 1.00, 0.08), (0.36, 0.86, 0.06), (0.42, 0.62, 0.055), (0.40, 0.42, 0.06)]
        for a, b in zip(tail, tail[1:]): d = join(d, rod(p, a, b, 0.036), 0.012)
        d = join(d, egg(p, (0.40, 0.36, 0.07), (0.055, 0.10, 0.055)), 0.02)
        slab = np.minimum(box(p, (0, 0.05, -0.09), (0.50, 1.08, 0.09), 0.012), box(p, (0, 0.05, -0.155), (0.54, 1.12, 0.025), 0.01))
        d = np.minimum(d, slab)
        d = d - 0.004 * noise(p, 0.05, 4) - 0.004 * np.maximum(noise(p, 0.02, 5), 0.2)
        # a few deep cracks, and a piece gone from its back
        return np.maximum(d, -(np.abs(noise(p, 0.55, 8)) * 0.09 + 0.035 * (noise(p, 0.3, 9) + 1) - 0.016)) if True else d
    return merge("lion", [clay("l", f, (-0.60, -1.10, -0.20), (0.60, 1.20, 1.28), 0.0115, 30000, "sand", worn(12, 0.34), 1)])

# ---- carved stone ----

def column(whole):
    """2 m tall: a square foot, a fluted shaft in drums, bands of waves, and a head of carved palm leaves."""
    top = 2.0 if whole else 1.18
    def f(p):
        r, a, z = np.hypot(p[0], p[1]), np.arctan2(p[1], p[0]), p[2]
        shaft = 0.150 - 0.012 * z / 2
        flute = 0.010 * np.abs(np.sin(a * 8)) ** 0.7
        d = r - shaft + flute * smooth(0.20, 0.24, z) * smooth(1.52, 1.48, z) * (1 - smooth(0.02, 0.0, np.abs(z - 0.80) - 0.07))
        d = np.minimum(d, np.hypot(np.maximum(r - 0.150, 0), (z - 0.13)) - 0.040)            # a ring at its foot
        d = np.minimum(d, box(p, (0, 0, 0.045), (0.225, 0.225, 0.05), 0.008))
        for zz in (0.72, 0.88, 1.50): d = np.minimum(d, np.hypot(np.maximum(r - shaft + 0.004, 0), z - zz) - 0.013)
        # two waves round the middle
        for zz in (0.775, 0.825): d = np.minimum(d, np.hypot(r - shaft - 0.001, z - zz - 0.014 * np.sin(a * 7)) - 0.008)
        # the drums it's made of
        for zz in (0.50, 1.14): d = np.maximum(d, -(np.hypot(np.maximum(shaft - 0.01 - r, 0), z - zz) - 0.005))
        if whole:
            # leaves: two rows, curling out at the top
            for row, (z0, z1, out, n, off) in enumerate(((1.53, 1.80, 0.085, 8, 0.0), (1.58, 1.90, 0.125, 8, 0.5))):
                t = np.clip((z - z0) / (z1 - z0), 0, 1)
                b = (a / TAU * n + off) % 1.0 - 0.5
                wide = np.abs(b) * TAU / n * (shaft + out * t ** 2)
                at = shaft + 0.006 + out * t ** 2.2
                leaf = np.maximum(np.abs(r - at) - 0.013, wide - 0.056 * np.sqrt(np.clip(1.02 - t ** 3, 0, 1)))
                leaf = np.maximum(leaf, np.maximum(z0 - z, z - z1))
                d = np.minimum(d, leaf + 0.004 * smooth(0.004, 0.0, np.abs(wide)) )
            d = np.minimum(d, np.maximum(r - 0.16 - 0.10 * smooth(1.60, 1.92, z), np.maximum(1.5 - z, z - 1.92)))
            d = np.minimum(d, box(p, (0, 0, 1.955), (0.255, 0.255, 0.045), 0.006))
        else:
            d = np.maximum(d, z - (1.10 + 0.05 * noise(p, 0.10, 6) + 0.35 * p[0]))
        d = d - 0.0022 * noise(p, 0.03, 3)
        chips = noise(p, 0.07, 14) - 0.62 - 0.6 * (z > 1.8) + 3.0 * np.maximum(-d - 0.03, 0)
        return np.maximum(d, 0.020 * chips)
    return merge("column" if whole else "stump", [clay("c", f, (-0.30, -0.30, -0.03), (0.30, 0.30, top + 0.04), 0.0066, 17000 if whole else 10000, "sand", worn(15), 1)])

def obelisk():
    """2.4 m tall, tapering, rows of our own marks cut down each face, a gilt cap."""
    r = np.random.default_rng(5)
    marks = [[r.integers(0, 6) for _ in range(13)] for _ in range(2)]
    def f(p):
        z = p[2]; w = 0.155 - 0.030 * z
        d = (np.maximum(np.abs(p[0]), np.abs(p[1])) - w) * 0.99
        d = np.maximum(np.maximum(d, z - 2.2), -z)
        d = np.minimum(d, box(p, (0, 0, -0.06), (0.20, 0.20, 0.07), 0.01)); d = np.minimum(d, box(p, (0, 0, -0.15), (0.26, 0.26, 0.05), 0.01))
        for face in range(2):
            u, n = (p[0], p[1]) if face == 0 else (p[1], p[0])
            deep = np.abs(np.abs(n) - w) - 0.007
            d = np.maximum(d, -np.maximum(deep, np.abs(np.abs(u) - w * 0.74) - 0.003) * (np.ones_like(d))) if False else np.maximum(d, -np.maximum(np.maximum(deep, np.abs(np.abs(u) - w * 0.74) - 0.0035), np.maximum(0.10 - z, z - 2.14)))
            for i, k in enumerate(marks[face]):
                c = 0.20 + 0.148 * i; v = z - c
                l = np.hypot(u, v)
                g = [np.abs(l - 0.036) - 0.006, np.abs(v - 0.016 * np.sin(u * 75)) - 0.006, np.minimum(np.abs(u) - 0.006, np.abs(v) - 0.006), np.maximum(np.abs(np.abs(u) * 0.8 + v - 0.02) - 0.007, -v - 0.03), np.minimum(l - 0.014, np.abs(l - 0.045) - 0.005), np.minimum(np.abs(v - 0.02) - 0.006, np.abs(v + 0.02) - 0.006)][k]
                d = np.maximum(d, -np.maximum(np.maximum(deep, g), np.maximum(np.abs(u) - w * 0.58, np.abs(v) - 0.052)))
        d = d - 0.0018 * noise(p, 0.03, 3)
        return np.maximum(d, 0.02 * (noise(p, 0.08, 17) - 0.66 + 3 * np.maximum(-d - 0.03, 0)))
    cap = lambda p: np.maximum(np.maximum(np.abs(p[0]), np.abs(p[1])) * 0.9 + (p[2] - 2.40) * 0.36, 2.195 - p[2])
    return merge("obelisk", [clay("o", f, (-0.29, -0.29, -0.21), (0.29, 0.29, 2.22), 0.0072, 20000, "sand", worn(18), 0), clay("g", cap, (-0.12, -0.12, 2.18), (0.12, 0.12, 2.42), 0.01, 300, "gold", None, 0)])

def portal():
    """A carved doorway 2.2 m tall with a pair of studded doors in it: a pointed arch, a band of knotwork, pillars, a lintel."""
    def inside(x, z, w, h):
        # (a pointed arch: two big circles)
        top = h - w * 1.15
        R = w * 1.45
        c = np.hypot(np.abs(x) + R - w, np.maximum(z - top, 0)) - R
        return np.maximum(c, -z)
    def f(p):
        d = box(p, (0, 0.06, 1.08), (0.84, 0.14, 1.10), 0.01)
        d = np.minimum(d, box(p, (0, 0.03, 2.16), (0.92, 0.20, 0.055), 0.012)); d = np.minimum(d, box(p, (0, 0.05, 2.06), (0.88, 0.17, 0.03), 0.01))
        i = inside(p[0], p[2], 0.44, 1.70)
        for k, (at, r, y) in enumerate(((0.045, 0.026, -0.09), (0.215, 0.030, -0.09))): d = np.minimum(d, np.hypot(i - at, p[1] - y) - r)
        # the band between: a plait
        z = np.where(p[2] < 1.2, p[2], 1.2 + np.arctan2(np.abs(p[0]), np.maximum(p[2] - 1.1, 0.01)) * -0.0 + (p[2] - 1.2) + 0.0)
        s = np.where(p[2] < 1.19, p[2], 1.19 + 0.44 * np.arctan2(p[2] - 1.19, np.abs(p[0]) + 1e-4))
        for ph in (0, math.pi): d = np.minimum(d, np.hypot(i - 0.13 - 0.040 * np.sin(s * 30 + ph), p[1] + 0.082) - 0.014 - 0.0 * z)
        for sx in (-1, 1):
            r = np.hypot(p[0] - sx * 0.755, p[1] + 0.10)
            pil = np.maximum(r - 0.060 + 0.006 * np.abs(np.sin(np.arctan2(p[1] + 0.1, p[0] - sx * 0.755) * 5)), np.maximum(-p[2], p[2] - 1.98))
            d = np.minimum(d, pil)
            for zz, rr in ((0.06, 0.095), (1.05, 0.072), (1.90, 0.085), (1.97, 0.10)): d = np.minimum(d, np.maximum(r - rr, np.abs(p[2] - zz) - (0.05 if zz != 1.05 else 0.02)))
        d = np.maximum(d, -np.maximum(i, p[1] - 0.10))
        d = np.minimum(d, box(p, (0, -0.16, -0.02), (0.66, 0.22, 0.05), 0.01)); d = np.minimum(d, box(p, (0, -0.24, -0.05), (0.78, 0.26, 0.04), 0.01))
        # the sun over the door
        d = cut(d, sunny(p, -0.08, 1.885, 0.10), 0.003)
        return d - 0.0022 * noise(p, 0.035, 3)
    door = lambda p: np.maximum(np.maximum(inside(p[0], p[2], 0.445, 1.705), np.abs(p[1] - 0.06) - 0.03 + 0.006 * smooth(0.012, 0.0, np.abs((p[0] * 8) % 1 - 0.5) / 8)), 0.004 - np.abs(p[0]))
    studs, bands = [], []
    for z in (0.22, 0.62, 1.02, 1.36):
        w = 0.42 if z < 1.2 else 0.34
        for s in (-1, 1):
            bands.append(box_mesh((s * (w / 2 + 0.006), 0.026, z), (w / 2 - 0.012, 0.007, 0.024)))
            for i in range(5): studs.append(tube([(s * (0.05 + (w - 0.08) * i / 4), 0.022, z), (s * (0.05 + (w - 0.08) * i / 4), 0.004, z)], [0.013, 0.004], 7))
    rings = [tube([(s * 0.07 + 0.038 * math.cos(a), 0.008, 0.86 + 0.038 * math.sin(a)) for a in np.linspace(0, TAU, 15)], [0.007] * 15, 6) for s in (-1, 1)]
    return merge("portal", [clay("s", f, (-0.98, -0.54, -0.12), (0.98, 0.26, 2.26), 0.0092, 30000, "sand", worn(21), 0), clay("d", door, (-0.48, 0.0, -0.02), (0.48, 0.12, 1.74), 0.010, 3000, "oak", None, 0), solid("i", *pile(bands), 0, "iron", shade=False), solid("g", *pile(studs + rings), 0, "gold")])

def dome():
    """A ribbed dome, 1 m from its middle to its edge: a drum with windows under it, a gilt spire over. Its tiles take the isle's colour."""
    prof = lambda z: curve([(0.0, 0.86), (0.18, 0.98), (0.40, 1.0), (0.66, 0.90), (0.92, 0.66), (1.12, 0.38), (1.28, 0.16), (1.42, 0.05), (1.50, 0.02)], z)[0]
    def f(p):
        r, a = np.hypot(p[0], p[1]), np.arctan2(p[1], p[0])
        rib = np.abs(np.sin(a * 12)) ** 0.55
        return np.maximum((r - prof(p[2]) * (0.945 + 0.055 * rib)) * 0.8, np.maximum(0.0 - p[2], p[2] - 1.46))
    def tiles(q):
        a, z = np.arctan2(q[1], q[0]), q[2]
        k = ((a / TAU * 72).astype(int) * 7 + np.floor(z * 16).astype(int) * 13) % 11 / 11
        band = smooth(0.030, 0.022, np.abs(z - 0.36)) + smooth(0.030, 0.022, np.abs(z - 0.50))
        zig = ((np.abs(((a / TAU * 24) % 1) - 0.5) * 2 * 0.10 + 0.385) > z) & (z > 0.39) & (z < 0.47)
        c = np.stack([0.82 + 0.26 * k] * 3, 1)
        return np.where((band > 0.5)[:, None] | zig[:, None], np.array([1.75, 1.6, 1.3]), c)
    def drum(p):
        r, a = np.hypot(p[0], p[1]), np.arctan2(p[1], p[0])
        d = np.maximum(r - 0.84, np.maximum(-0.46 - p[2], p[2] - 0.0))
        b = ((a / TAU * 12) % 1 - 0.5) * TAU / 12 * 0.84
        win = np.maximum(np.hypot(b, np.maximum(p[2] + 0.19, 0)) - 0.075, -0.36 - p[2])
        d = np.maximum(d, -np.maximum(win, 0.77 - r))
        for z, w in ((-0.02, 0.91), (-0.44, 0.91), (-0.40, 0.88)): d = np.minimum(d, np.maximum(r - w, np.abs(p[2] - z) - 0.024))
        for s in (1,): d = np.minimum(d, np.hypot(np.hypot(b, np.maximum(p[2] + 0.19, 0)) - 0.092, r - 0.84) - 0.016 + 10 * np.maximum(-0.36 - p[2], 0))
        return d - 0.003 * noise(p, 0.05, 3)
    spire = tube([(0, 0, z) for z, _ in ((1.42, 0), (1.47, 0), (1.53, 0), (1.58, 0), (1.63, 0), (1.68, 0), (1.72, 0), (1.95, 0))], [0.05, 0.03, 0.07, 0.07, 0.025, 0.045, 0.02, 0.004], 12)
    return merge("dome", [clay("t", f, (-1.06, -1.06, -0.03), (1.06, 1.06, 1.52), 0.0165, 22000, "tile", tiles, 1), clay("s", drum, (-0.98, -0.98, -0.50), (0.98, 0.98, 0.06), 0.0165, 16000, "sand", worn(24), 0), solid("g", *spire, 0, "gold")])

# ---- rock ----

def crag():
    """A block of red rock 1 m tall: sheer, in beds, its corners split off."""
    def f(p):
        z = p[2]
        x, y = p[0] + 0.05 * noise(p, 0.5, 41), p[1] + 0.05 * noise(p, 0.5, 42)
        r = np.maximum(np.maximum(np.abs(x) - 0.42, np.abs(y) - 0.32), (np.abs(x) + np.abs(y)) * 0.72 - 0.44)
        d = r + 0.045 * layers(z + 0.02 * noise(p, 0.3, 43), 44) * smooth(0.0, 0.1, z) + 0.10 * (z - 0.5)
        # split from top to bottom along joints
        split = np.minimum(np.abs(x - 0.13 - 0.06 * noise(p, 0.4, 45, (1, 1, 3))), np.abs(y + 0.08 - 0.05 * noise(p, 0.4, 46, (1, 1, 3))))
        d = np.maximum(d, 0.020 - split - 0.03 * np.maximum(-d - 0.05, 0) * 8)
        part = np.where(x > 0.13, 0.78, 1.0) + np.where(y < -0.08, -0.14, 0.0)
        d = np.maximum(d, z - part + 0.05 * noise(p, 0.16, 47) + 0.06 * np.maximum(r + 0.12, 0))
        return d - 0.010 * noise(p, 0.07, 48) - 0.005 * noise(p, 0.025, 49)
    return merge("crag", [clay("c", f, (-0.66, -0.56, -0.12), (0.66, 0.56, 1.10), 0.0095, 20000, "sand", banded(44), 0)])

def hoodoo():
    """A pillar the wind's left standing, 2 m tall, a hard cap on it."""
    def f(p):
        z = p[2]
        x, y = p[0] - 0.05 * np.sin(z * 2.3), p[1] - 0.04 * np.sin(z * 1.9 + 1)
        r, a = np.hypot(x, y * 1.12), np.arctan2(y, x)
        w = curve([(-0.1, 0.44), (0.0, 0.40), (0.30, 0.27), (0.75, 0.22), (1.15, 0.175), (1.45, 0.13), (1.56, 0.15), (1.60, 0.33), (1.74, 0.36), (1.90, 0.25), (1.99, 0.05)], z)[0]
        d = (r - w * (1 + 0.10 * np.sin(a * 3 + z * 2) + 0.05 * np.sin(a * 7 + 1))) * 0.75 + 0.032 * layers(z * 0.8, 51) * smooth(1.60, 1.5, z)
        d = d + 0.018 * np.abs(noise(p, 0.10, 52, (1, 1, 5))) * smooth(1.6, 1.5, z)
        d = np.maximum(d, z - 1.93 - 0.3 * np.maximum(0.25 - r, 0))
        return d - 0.010 * noise(p, 0.07, 53) - 0.004 * noise(p, 0.025, 54)
    return merge("hoodoo", [clay("h", f, (-0.52, -0.52, -0.10), (0.52, 0.52, 2.04), 0.0105, 17000, "sand", banded(51, 1.25), 0)])

def boulder():
    def f(p):
        d = egg(p, (0, 0, 0.26), (0.50, 0.38, 0.34))
        d = np.maximum(d, (p[0] * 0.5 + p[2] - 0.56)); d = np.maximum(d, (-p[0] * 0.7 + p[1] * 0.5 + p[2] * 0.3 - 0.44)); d = np.maximum(d, (p[1] * -0.9 + p[2] * 0.3 - 0.38))
        return d + 0.020 * layers(p[2] + 0.15 * p[0], 61) - 0.022 * noise(p, 0.16, 62) - 0.008 * noise(p, 0.05, 63)
    return merge("boulder", [clay("b", f, (-0.60, -0.50, -0.14), (0.60, 0.50, 0.66), 0.009, 9000, "sand", banded(61, 0.8, 0.22), 1)])

def rockarch():
    """A natural arch: 1 m across inside and as high, standing along x."""
    def f(p):
        x, y, z = p[0] + 0.05 * noise(p, 0.45, 71), p[1] + 0.05 * noise(p, 0.45, 72), p[2]
        # the span: thick at its feet, thin over the middle, one side heavier
        a = np.arctan2(z + 0.05, x); l = np.hypot(x * (1 - 0.10 * (x > 0)), (z + 0.05) * 0.93)
        t = np.clip(np.abs(a - math.pi / 2) / (math.pi / 2), 0, 1.1)
        thick = 0.155 + 0.17 * t ** 2 + 0.05 * (x > 0) * t
        mid = 0.66 + 0.13 * t ** 2
        d = np.hypot(np.maximum(np.abs(l - mid) - thick + 0.08, 0), np.maximum(np.abs(y) - 0.17 - 0.16 * t ** 2 + 0.08, 0)) - 0.08
        d = np.where(z < -0.02, np.maximum(d, -z - 0.25), d)
        # a flat top, and beds all through it
        d = join(d, box(p, (0.02, 0, 0.90), (0.44, 0.15, 0.07), 0.05), 0.10)
        d = d + 0.034 * layers(z + 0.03 * noise(p, 0.3, 73), 74, 0.9) + 0.012 * np.abs(noise(p, 0.10, 75, (1, 1, 4)))
        return d * 0.9 - 0.010 * noise(p, 0.07, 76) - 0.004 * noise(p, 0.025, 77)
    return merge("rockarch", [clay("a", f, (-1.34, -0.52, -0.20), (1.36, 0.52, 1.10), 0.0115, 30000, "sand", banded(74), 0)])

# ---- beasts of burden ----

def camel(rest):
    """A dune camel in its harness, about 2.1 m tall standing."""
    low = -0.86 if rest else 0.0
    def body(p):
        q = [np.abs(p[0]), p[1], p[2] - low]
        g = [p[0], p[1], p[2] - low]
        d = egg(q, (0, 0.10, 1.26), (0.27, 0.66, 0.30))
        d = join(d, egg(q, (0, -0.34, 1.22), (0.22, 0.30, 0.31)), 0.12)
        d = join(d, egg(q, (0, 0.06, 1.55), (0.155, 0.30, 0.27)), 0.16)                       # the hump
        d = join(d, egg(q, (0.12, 0.56, 1.24), (0.16, 0.24, 0.26)), 0.10)
        # the neck: down, then up
        neck = [(0, -0.52, 1.26, 0.155), (0, -0.78, 1.20, 0.118), (0, -0.96, 1.36, 0.098), (0, -1.02, 1.62, 0.084), (0, -1.03, 1.80, 0.080)]
        for a, b in zip(neck, neck[1:]): d = join(d, rod(g, a[:3], b[:3], a[3], b[3]), 0.06)
        h = join(egg(q, (0, -1.07, 1.88), (0.088, 0.135, 0.095)), egg(q, (0, -1.25, 1.815), (0.060, 0.125, 0.062)), 0.05)
        h = join(h, egg(q, (0.022, -1.345, 1.80), (0.038, 0.045, 0.046)), 0.015)
        h = join(h, egg(q, (0, -1.32, 1.755), (0.036, 0.055, 0.026)), 0.015)
        h = cut(h, rod(q, (0, -1.40, 1.778), (0.05, -1.25, 1.785), 0.004), 0.008)
        h = cut(h, egg(q, (0.020, -1.388, 1.825), (0.008, 0.012, 0.013)), 0.006)
        h = join(h, rod(q, (0.060, -1.145, 1.925), (0.070, -1.06, 1.935), 0.016), 0.015)
        h = join(h, egg(q, (0.085, -1.00, 1.965), (0.020, 0.018, 0.042)), 0.012)
        d = join(d, h, 0.035)
        if not rest:
            for (x, y0, y1, y2, r) in ((0.145, -0.36, -0.40, -0.37, 0.098), (0.155, 0.56, 0.66, 0.60, 0.120)):
                d = join(d, rod(q, (x, y0, 1.08), (x, y1, 0.62), r, 0.060), 0.07)
                d = join(d, egg(q, (x, y1, 0.60), (0.066, 0.070, 0.074)), 0.03)
                d = join(d, rod(q, (x, y1, 0.60), (x, y2, 0.12), 0.050, 0.040), 0.025)
                d = join(d, egg(q, (x, y2 - 0.035, 0.045), (0.082, 0.112, 0.050)), 0.03)
                d = np.maximum(d, -(rod(q, (x, y2 - 0.16, 0.06), (x, y2 - 0.08, 0.07), 0.007)))
        else:
            d = join(d, rod(p and [np.abs(p[0]), p[1], p[2]], (0.20, -0.36, 0.24), (0.21, -0.66, 0.085), 0.090, 0.066), 0.05)
            g2 = [np.abs(p[0]), p[1], p[2]]
            d = join(d, rod(g2, (0.21, -0.66, 0.075), (0.20, -0.22, 0.06), 0.060, 0.052), 0.03)
            d = join(d, rod(g2, (0.22, 0.62, 0.28), (0.27, 0.22, 0.09), 0.120, 0.072), 0.05)
            d = join(d, rod(g2, (0.27, 0.22, 0.075), (0.25, 0.70, 0.06), 0.062, 0.050), 0.03)
            d = np.maximum(d, -0.01 - p[2])
        # the tail; shaggy on the hump, the throat and the knees
        d = join(d, rod(g, (0, 0.76, 1.36), (0, 0.84, 0.94), 0.026, 0.018), 0.02); d = join(d, egg(g, (0, 0.845, 0.88), (0.032, 0.032, 0.09)), 0.015)
        shag = smooth(1.55, 1.70, q[2]) * smooth(0.42, 0.2, np.abs(p[1] - 0.06)) + smooth(-0.62, -0.72, p[1]) * smooth(1.75, 1.5, q[2])
        return d - (0.004 + 0.011 * shag) * np.abs(noise(p, 0.035, 82, (1, 1, 4)))
    def coat(q):
        z = q[2] - low
        c = 1 + 0.16 * noise(q, 0.14, 83) - 0.30 * smooth(1.50, 1.74, z) * smooth(0.4, 0.2, np.abs(q[1] - 0.06)) + 0.22 * smooth(1.05, 0.95, z) * smooth(0.5, 0.8, z)
        eye = np.sqrt((np.abs(q[0]) - 0.072) ** 2 + (q[1] + 1.135) ** 2 + (z - 1.893) ** 2) < 0.019
        return np.where(eye[:, None], 0.05, c[:, None] * np.ones(3))
    parts = [clay("b", body, (-0.42, -1.44, -0.03), (0.42, 0.95, 2.06 + low), 0.0125, 17000, "fur", coat, 1)]
    # blankets under a frame saddle, packs either side, a halter with tassels
    over = lambda p, t: np.maximum(np.abs(body(p) - t) - 0.011, 0)
    def cloth(y0, y1, drop, t):
        return lambda p: np.maximum(np.maximum(np.abs(body(p) - t) - 0.010, np.maximum(y0 - p[1], p[1] - y1)), drop + low - p[2] - 0.02 * np.abs(np.sin(p[1] * 42)))
    parts.append(clay("r", cloth(-0.34, 0.50, 1.02, 0.020), (-0.44, -0.40, 0.90 + low), (0.44, 0.56, 2.0 + low), 0.0125, 4200, "crimson", lambda q: np.where((np.abs(((q[1] * 9) % 1) - 0.5) < 0.12)[:, None], [2.0, 6.0, 1.6], np.ones(3)), 1))
    parts.append(clay("i", cloth(-0.22, 0.36, 1.16, 0.040), (-0.46, -0.30, 1.05 + low), (0.46, 0.44, 2.02 + low), 0.0125, 3200, "indigo", lambda q: np.where((np.abs(((q[2] * 11) % 1) - 0.5) < 0.10)[:, None], [9.0, 5.0, 1.5], np.ones(3)), 1))
    frame = [tube([(s * 0.36, y, 1.24 + low), (s * 0.10, y, 1.88 + low), (-s * 0.06, y, 1.98 + low)], [0.022, 0.022, 0.016], 7) for y in (-0.16, 0.30) for s in (-1, 1)] + [tube([(s * 0.30, -0.24, 1.40 + low), (s * 0.30, 0.38, 1.40 + low)], [0.018, 0.018], 7) for s in (-1, 1)]
    parts.append(solid("w", *pile(frame), 0, "oak"))
    packs = lambda p: np.minimum(box([np.abs(p[0]), p[1], p[2]], (0.43, 0.07, 1.22 + low), (0.10, 0.26, 0.17), 0.07) - 0.010 * noise(p, 0.12, 86), rod([np.abs(p[0]), p[1], p[2]], (0.40, -0.24, 1.47 + low), (0.40, 0.38, 1.47 + low), 0.072))
    parts.append(clay("s", packs, (-0.58, -0.36, 0.98 + low), (0.58, 0.50, 1.58 + low), 0.0125, 3200, "sack", None, 1))
    straps = [tube([(s * (0.54 + 0.0), y, 1.06 + low), (s * 0.555, y, 1.24 + low), (s * 0.46, y, 1.42 + low)], [0.012] * 3, 6) for s in (-1, 1) for y in (-0.06, 0.20)]
    halter = []
    for y, z, r in ((-1.255, 1.815, 0.068), (-1.10, 1.87, 0.100)): halter.append(tube([(r * math.cos(a), y + 0.02 * math.sin(a), z + low + r * 0.98 * math.sin(a)) for a in np.linspace(0, TAU, 17)], [0.008] * 17, 6))
    halter.append(tube([(0.07, -1.25, 1.80 + low), (0.16, -1.05, 1.52 + low), (0.20, -0.70, 1.44 + low), (0.10, -0.24, 1.66 + low)], [0.008] * 4, 6))
    parts.append(solid("l", *pile(straps + halter), 0, "leather"))
    tass = [tube([(s * 0.095, -1.20 + 0.05 * i, 1.77 + low - 0.012 * i), (s * 0.10, -1.20 + 0.05 * i, 1.70 + low - 0.012 * i)], [0.007, 0.018], 7) for s in (-1, 1) for i in range(3)] + [tube([(s * 0.44, -0.30 + 0.10 * i, 1.045 + low), (s * 0.45, -0.30 + 0.10 * i, 0.94 + low)], [0.008, 0.020], 7) for s in (-1, 1) for i in range(2)]
    parts.append(solid("t", *pile(tass), 0, "gold"))
    return merge("camel_rest" if rest else "camel", parts)

# ---- what grows ----

def cactus():
    """A ribbed cactus 2 m tall with its arms up, flowers on top."""
    limbs = [[(0, 0, -0.05), (0, 0, 1.94)], [(0, 0, 0.74), (0.34, 0.02, 0.80), (0.44, 0.03, 1.02), (0.45, 0.03, 1.52)], [(0, 0, 1.00), (-0.30, -0.03, 1.06), (-0.37, -0.04, 1.24), (-0.37, -0.04, 1.66)]]
    fat = (0.165, 0.108, 0.100)
    def f(p):
        d = None
        for l, r in zip(limbs, fat):
            for a, b in zip(l, l[1:]):
                e = rod(p, a, b, r)
                # ribs along it
                v = A(b) - A(a); v = v / np.linalg.norm(v); s = np.cross(v, (0.3, 1, 0.1)); s /= np.linalg.norm(s); u = np.cross(v, s)
                q = [p[i] - a[i] for i in range(3)]
                ang = np.arctan2(sum(q[i] * s[i] for i in range(3)), sum(q[i] * u[i] for i in range(3)))
                e = e + r * 0.20 * np.abs(np.sin(ang * (7 if r > 0.15 else 5.5)))
                d = e if d is None else join(d, e, 0.02)
        return d
    b = clay("g", f, (-0.52, -0.22, -0.06), (0.60, 0.22, 2.14), 0.0115, 11000, "green", lambda q: (0.80 + 0.30 * smooth(0.0, 2.0, q[2]) + 0.10 * noise(q, 0.2, 3))[:, None] * A([1.0, 1.0, 0.92]), 1)
    r = np.random.default_rng(6); sp = []
    for l, w in zip(limbs, fat):
        for a, c in zip(l, l[1:]):
            a, c = A(a, float), A(c, float); n = int(np.linalg.norm(c - a) / 0.075); v = (c - a) / np.linalg.norm(c - a); s = np.cross(v, (0.3, 1, 0.1)); s /= np.linalg.norm(s); u = np.cross(v, s); ribs = 14 if w > 0.15 else 11
            for i in range(n):
                for k in range(0, ribs, 2):
                    t = (k + i % 2) * TAU / ribs; o = s * math.sin(t) + u * math.cos(t); q = a + (c - a) * (i + 0.5) / n + o * w * 0.98
                    for _ in range(2): sp.append(tube([q, q + (o + r.normal(size=3) * 0.6) * 0.035], [0.0026, 0.0006], 3, ends=False))
    fl = []
    for l, w in zip(limbs, fat):
        for k in range(5 if w > 0.15 else 3):
            a = k * 2.4; o = A(l[-1], float) + A((math.cos(a) * w * 0.55, math.sin(a) * w * 0.55, w * 0.82))
            for j in range(7): e = j / 7 * TAU; fl.append(tube([o, o + A((math.cos(e) * 0.030, math.sin(e) * 0.030, 0.034)), o + A((math.cos(e) * 0.052, math.sin(e) * 0.052, 0.046))], [0.008, 0.017, 0.003], 5, 0.4))
    return merge("cactus", [b, solid("t", *pile(sp), 0, "thorn"), solid("f", *pile(fl), 0, "bloom")])

def aloe():
    """A rosette of thick toothed leaves, 1 m across, with a flower stalk."""
    leaves, teeth = [], []
    for i in range(26):
        a, t = i * 2.39996, i / 25
        out, up = A((math.cos(a), math.sin(a), 0)), 0.25 + 0.95 * t
        l = 0.60 * (1 - 0.35 * t)
        pts = [out * l * s * (1 - 0.35 * t * s) * math.cos(up * (1 - 0.35 * s)) + A((0, 0, 0.03 + l * s * math.sin(up) * (1.05 - 0.30 * s))) for s in np.linspace(0, 1, 8)]
        side = np.cross(out, (0, 0, 1))
        v, f = tube(pts, [0.050 * (1 - 0.15 * t), 0.056, 0.053, 0.047, 0.039, 0.029, 0.016, 0.003], 8, 0.36, (0, 0, 1))
        leaves.append((v, f))
        for s in range(1, 7):
            for e in (-1, 1): q = pts[s] + side * e * [0, 0.055, 0.051, 0.045, 0.037, 0.027, 0.014][s]; teeth.append(tube([q, q + side * e * 0.014 + A((0, 0, 0.006))], [0.005, 0.0008], 4, ends=False))
    stalk = tube([(0, 0, 0.1), (0.02, 0, 0.6), (0.05, 0.01, 1.02)], [0.016, 0.012, 0.008], 7)
    bells = [tube([A((0.03 + 0.001 * i, 0, 0.68 + 0.0095 * i)), A((0.03, 0, 0.66 + 0.0095 * i)) + A((math.cos(i * 2.4), math.sin(i * 2.4), -0.4)) * (0.062 - 0.0011 * i)], [0.006, 0.012], 5) for i in range(36)]
    o = solid("a", *pile(leaves), 0, "aloe", lambda q: np.where((noise(q, 0.02, 4) > 0.5)[:, None], 1.35, 1.0) * (0.75 + 0.5 * np.clip(np.hypot(q[0], q[1]) * 1.6, 0, 1))[:, None] * np.ones(3))
    return merge("aloe", [o, solid("t", *pile(teeth), 0, "thorn"), solid("s", *stalk, 0, "green"), solid("b", *pile(bells), 0, "bloom")])

def thorntree():
    """A dead desert tree, 2 m tall, all elbows."""
    r = np.random.default_rng(8); out = []
    def limb(a, d, l, w, deep):
        pts, q, v = [a], A(a, float), A(d, float)
        for i in range(5):
            v = v + r.normal(size=3) * 0.34; v[2] += 0.10; v /= np.linalg.norm(v); q = q + v * l / 5; pts.append(q.copy())
        out.append(tube(pts, [w * (1 - 0.13 * i) for i in range(6)], 9 if deep == 0 else 6 if deep < 3 else 4))
        if deep < 4:
            for k in range(3 if deep < 2 else 2):
                e = v + r.normal(size=3) * 0.75; e[2] = abs(e[2]) * 0.6; e /= np.linalg.norm(e)
                limb(pts[3 + k % 3], e, l * r.uniform(0.58, 0.80), w * 0.52, deep + 1)
    limb((0, 0, -0.08), (0.25, 0.1, 1), 0.86, 0.095, 0)
    for k in range(5): a = k * 1.26; out.append(tube([(0, 0, 0.12), (math.cos(a) * 0.14, math.sin(a) * 0.14, 0.03), (math.cos(a) * 0.34, math.sin(a) * 0.34, -0.05)], [0.07, 0.045, 0.015], 7))
    return merge("thorntree", [solid("w", *pile(out), 0, "deadwood", lambda q: (1 + 0.2 * noise(q, 0.1, 5))[:, None] * np.ones(3))])

# ---- the market's ----

def pot(c, prof, mat, lines=(), segs=24):
    v, t = tube([(c[0], c[1], c[2] + z) for z, _ in prof], [r for _, r in prof], segs)
    def paint(q):
        z = q[2] - c[2]; a = np.arctan2(q[1] - c[1], q[0] - c[0]); o = (1 + 0.10 * noise(q, 0.05, 3))[:, None] * np.ones(3)
        for z0, w, wave, tone in lines: o = np.where((np.abs(z - z0 - wave * np.sin(a * 8)) < w)[:, None], A(tone), o)
        return o
    return solid("p", v, t, 0, mat, paint)

def dense(prof, n=34):
    k = np.linspace(0, len(prof) - 1, n); z = A([q[0] for q in prof]); r = A([q[1] for q in prof]); i = np.arange(len(prof))
    from scipy.interpolate import PchipInterpolator as P
    return list(zip(P(i, z)(k), P(i, r)(k)))

def jars():
    big = dense([(0, 0.09), (0.03, 0.15), (0.24, 0.26), (0.46, 0.25), (0.62, 0.13), (0.68, 0.10), (0.72, 0.13), (0.745, 0.135), (0.735, 0.105), (0.62, 0.09)])
    mid = dense([(0, 0.07), (0.02, 0.12), (0.17, 0.20), (0.30, 0.18), (0.40, 0.08), (0.48, 0.065), (0.53, 0.09), (0.54, 0.085), (0.50, 0.05)])
    low = dense([(0, 0.10), (0.03, 0.17), (0.13, 0.21), (0.22, 0.19), (0.26, 0.20), (0.255, 0.17), (0.12, 0.17)])
    dark, pale = (0.16, 0.10, 0.10), (1.9, 2.6, 3.2)
    o = [pot((-0.16, 0.12, 0), big, "clay", ((0.50, 0.012, 0, pale), (0.43, 0.010, 0.014, pale), (0.36, 0.012, 0, pale), (0.16, 0.02, 0, dark))), pot((0.26, 0.16, 0), mid, "clay2", ((0.22, 0.012, 0.016, dark), (0.29, 0.008, 0, dark), (0.14, 0.008, 0, dark))), pot((0.16, -0.20, 0), low, "glaze", ((0.17, 0.010, 0, (5.0, 2.6, 2.0)),)), pot((-0.26, -0.24, 0), [(z * 0.72, r * 0.72) for z, r in mid], "clay", ((0.18, 0.01, 0, pale),))]
    ears = [tube([(-0.16 + s * 0.11, 0.12, 0.66), (-0.16 + s * 0.24, 0.12, 0.66), (-0.16 + s * 0.25, 0.12, 0.54), (-0.16 + s * 0.20, 0.12, 0.47)], [0.018] * 4, 7) for s in (-1, 1)]
    return merge("jars", o + [solid("e", *pile(ears), 0, "clay")])

def spices():
    """Open sacks of spice in cones, a basket of dates, a basket of melons."""
    o = []
    for i, (x, y, m) in enumerate(((-0.42, 0.16, "saffron"), (0.0, 0.20, "chilli"), (0.42, 0.16, "cumin"), (-0.22, -0.22, "mint"))):
        o.append(pot((x, y, 0), dense([(0, 0.12), (0.02, 0.18), (0.16, 0.205), (0.26, 0.19), (0.30, 0.205), (0.335, 0.195), (0.32, 0.165), (0.26, 0.16)], 18), "sack", (), 18))
        v, t = tube([(x, y, z) for z in (0.27, 0.31, 0.37, 0.43, 0.475)], [0.172, 0.150, 0.095, 0.042, 0.004], 18)
        v = v + 0.006 * noise(v.T, 0.03, 9)[:, None]
        o.append(solid("h", v, t, 0, m))
    b = dense([(0, 0.15), (0.02, 0.19), (0.12, 0.225), (0.20, 0.235), (0.225, 0.245), (0.22, 0.215), (0.10, 0.20)], 14)
    o.append(pot((0.24, -0.26, 0), b, "basket", (), 20))
    r = np.random.default_rng(3); dates, rind = [], []
    for i in range(70):
        a, l = i * 2.4, 0.19 * math.sqrt(i / 70); q = A((0.24 + l * math.cos(a), -0.26 + l * math.sin(a), 0.19 + 0.07 * (1 - (l / 0.2) ** 2))); d = r.normal(size=3) * 0.024; dates.append(tube([q - d, q, q + d], [0.006, 0.017, 0.006], 6))
    for x, y, s in ((-0.60, -0.20, 0.105), (-0.48, -0.36, 0.095), (0.58, -0.16, 0.10)):
        rind.append(tube([(x, y, s + s * math.sin(a)) for a in np.linspace(-1.55, 1.55, 11)], [s * 1.08 * max(math.cos(a), 0.03) for a in np.linspace(-1.55, 1.55, 11)], 16))
    return merge("spices", o + [solid("d", *pile(dates), 0, "chilli", lambda q: np.ones((len(q[0]), 3)) * A([0.45, 1.0, 0.9])), solid("m", *pile(rind), 0, "green", lambda q: np.where((np.sin(np.arctan2(q[1] * 9, q[0] * 9) * 20 + noise(q, 0.03, 4)) > 0.2)[:, None], 0.6, 1.9) * np.ones(3))])

def rugs():
    """Three rugs rolled and stood in a crate, one laid over its side, one rolled out before it."""
    pat = lambda q, s: np.where(((np.abs(((q[2 if s else 0] * 7) % 1) - 0.5) < 0.16) ^ (np.abs(((q[0 if s else 1] * 9 + q[2 if s else 0] * 7) % 1) - 0.5) < 0.12))[:, None], A([2.6, 9.0, 3.0]), np.ones(3))
    o = []
    for x, y, h, m, lean in ((-0.20, 0.12, 1.20, "crimson", 0.10), (0.02, 0.16, 1.32, "indigo", -0.05), (0.22, 0.10, 1.10, "cream", 0.14)):
        v, t = tube([(x + lean * z, y + 0.02 * z, z) for z in np.linspace(0.02, h, 14)], [0.088] * 14, 18)
        o.append(solid("r", v, t, 0, m, lambda q, m=m: pat(q, True) if m != "cream" else np.where((np.abs(((q[2] * 6) % 1) - 0.5) < 0.14)[:, None], A([0.55, 0.12, 0.12]), np.ones(3))))
        o.append(solid("e", *tube([(x + lean * h, y + 0.02 * h, h), (x + lean * h, y + 0.02 * h, h + 0.035)], [0.092, 0.080], 18), 0, "sack"))
    wood = [box_mesh((0, 0.12, z), (0.40, 0.20, 0.045)) for z in (0.10, 0.34)] + [box_mesh((sx * 0.37, 0.12 + sy * 0.18, 0.24), (0.03, 0.03, 0.25)) for sx in (-1, 1) for sy in (-1, 1)]
    cut_ = lambda p: np.maximum(np.minimum(box(p, (0, 0.12, 0.10), (0.40, 0.22, 0.055), 0.006), box(p, (0, 0.12, 0.34), (0.40, 0.22, 0.05), 0.006)), -box(p, (0, 0.12, 0.3), (0.37, 0.19, 0.5)))
    o.append(clay("c", cut_, (-0.44, -0.14, 0.0), (0.44, 0.38, 0.44), 0.011, 900, "oak", None, 0)); o.append(solid("q", *pile(wood[2:]), 0, "oak", shade=False))
    flat = lambda p: np.maximum(np.maximum(np.abs(p[0]) - 0.46, np.abs(p[1] + 0.55) - 0.40), np.abs(p[2] - 0.014 - 0.006 * np.sin(p[0] * 9) * np.sin(p[1] * 7)) - 0.011)
    def woven(q):
        x, y = np.abs(q[0]), np.abs(q[1] + 0.55)
        e = np.maximum(x / 0.46, y / 0.40); dia = (x / 0.30 + y / 0.26)
        c = np.ones((len(x), 3)); c = np.where((e > 0.88)[:, None], A([0.25, 3.5, 7.0]), c); c = np.where(((e > 0.80) & (e < 0.86))[:, None], A([1.9, 16.0, 11.0]), c)
        c = np.where(((dia < 1.0) & (dia > 0.86) | (dia < 0.5) & (dia > 0.38) | (dia < 0.16))[:, None], A([1.9, 15.0, 9.0]), c); return np.where(((dia < 0.86) & (dia > 0.5))[:, None], A([0.2, 3.0, 6.0]), c)
    o.append(clay("f", flat, (-0.48, -0.98, -0.01), (0.48, -0.12, 0.05), 0.0085, 5200, "crimson", woven, 0))
    return merge("rugs", o)

# ---- a crowd ----

LOOKS.update({"tan": ((0.50, 0.28, 0.16), 0.6, 0.0, "skin"), "wrap": ((0.70, 0.66, 0.58), 0.9, 0.0, "linen")})

def crowd(k):
    """Five people on a bench, 3 m from end to end, looking at -y, their seats 0.45 m up: shouting, clapping, leaning in. What's pale of
    their clothes takes the colour it's given."""
    r = np.random.default_rng(40 + k)
    parts = {}
    def put(mat, d): parts.setdefault(mat, []).append(d)
    for i in range(5):
        x = (i - 2) * 0.60 + r.uniform(-0.05, 0.05); big = r.uniform(0.94, 1.08); lean = r.uniform(-0.16, 0.04); side = r.uniform(-0.05, 0.05)
        pose = ("up", "clap", "rest", "one")[(i * 3 + k) % 4]
        top = ("sand", "crimson", "sand", "indigo", "cream")[(i + k * 2) % 5]; legs = ("oak", "indigo", "sack")[(i + k) % 3]
        at = lambda a, b, c, x=x, big=big: (x + a * big, b * big, 0.45 + c * big)
        put(top, ("rod", at(0, 0, 0.06), at(side, lean, 0.52), 0.165, 0.185))
        put(top, ("rod", at(-0.17 + side, lean, 0.53), at(0.17 + side, lean, 0.53), 0.085, 0.085))
        put("tan", ("rod", at(side, lean, 0.56), at(side, lean - 0.03, 0.72), 0.058, 0.055)); put("tan", ("egg", at(side, lean - 0.045, 0.83), (0.088, 0.108, 0.125)))
        put("tan", ("egg", at(side, lean - 0.155, 0.815), (0.018, 0.022, 0.028)))
        if (i + k) % 3 == 0: put("wrap", ("egg", at(side, lean - 0.030, 0.885), (0.120, 0.135, 0.090))); put("wrap", ("rod", at(side, lean + 0.07, 0.86), at(side, lean + 0.10, 0.62), 0.065, 0.085))
        else: put("hair", ("egg", at(side, lean - 0.022, 0.868), (0.100, 0.118, 0.108)))
        if (i + k) % 5 == 1: put("hair", ("egg", at(side, lean - 0.135, 0.752), (0.062, 0.042, 0.070)))
        for e in (-1, 1):
            put(legs, ("rod", at(e * 0.10, 0, 0.07), at(e * 0.13, -0.44, 0.08), 0.092, 0.078)); put(legs, ("rod", at(e * 0.13, -0.44, 0.07), at(e * 0.13, -0.46, -0.28), 0.072, 0.055))
            put("leather", ("rod", at(e * 0.13, -0.45, -0.37), at(e * 0.14, -0.57, -0.395), 0.052, 0.044))
            a = at(e * 0.22 + side, lean, 0.52)
            up = pose == "up" or pose == "one" and e > 0
            b = at(e * 0.36 + side, lean - 0.06, 0.74) if up else at(e * 0.30 + side, lean - 0.14, 0.30)
            c = at(e * 0.27 + side, lean - 0.10, 1.04) if up else at(e * 0.035 + side, lean - 0.36, 0.46) if pose == "clap" else at(e * 0.14, -0.36, 0.18)
            put(top, ("rod", a, b, 0.066, 0.052)); put("tan", ("rod", b, c, 0.046, 0.038)); put("tan", ("egg", c, (0.048, 0.040, 0.056)))
    obs = []
    for mat, l in parts.items():
        def f(p, l=l):
            d = None
            for q in l:
                near = egg(p, q[1], q[2]) if q[0] == "egg" else rod(p, q[1], q[2], q[3], q[4])
                d = near if d is None else join(d, near, 0.018)
            return d + (0.004 * noise(p, 0.05, 3) if mat in ("sand", "crimson", "indigo", "cream", "sack", "oak") else 0)
        tone = (lambda q: np.choose(np.clip(((q[0] + 1.5) / 0.6).astype(int), 0, 4), [np.float64(1.0), np.float64(1.5), np.float64(0.62), np.float64(1.25), np.float64(0.8)])[:, None] * np.ones(3)) if mat in ("tan", "hair") else None
        obs.append(clay(mat, f, (-1.68, -0.74, -0.02), (1.68, 0.34, 1.78), 0.017, {"tan": 2600, "hair": 900, "wrap": 700, "leather": 500}.get(mat, 1500), mat, tone, 1))
    return merge(f"crowd{k}", obs)

# ---- all of them ----

ALL = [(king, 1024, 3400, 700), (bearer, 1024, 3000, 500), (lion, 1024, 3600, 800), (lambda: column(True), 512, 1700, 260), (lambda: column(False), 512, 1000, 160), (obelisk, 512, 1300, 110), (portal, 1024, 3400, 560), (dome, 1024, 2400, 420),
       (crag, 1024, 1500, 320), (hoodoo, 512, 1200, 260), (boulder, 512, 500, 90), (rockarch, 1024, 2600, 500), (lambda: camel(False), 1024, 3400, 420), (lambda: camel(True), 1024, 3000, 360), (cactus, 512, 1500, 220), (aloe, 512, 1300, 200),
       (thorntree, 256, 1500, 240), (jars, 512, 1300, 220), (spices, 512, 2000, 260), (rugs, 512, 1400, 180), (lambda: crowd(0), 512, 1100, 190), (lambda: crowd(1), 512, 1100, 190), (lambda: crowd(2), 512, 1100, 190)]
NAMES = ["king", "bearer", "lion", "column", "stump", "obelisk", "portal", "dome", "crag", "hoodoo", "boulder", "rockarch", "camel", "camel_rest", "cactus", "aloe", "thorntree", "jars", "spices", "rugs", "crowd0", "crowd1", "crowd2"]

def count(o): return sum(len(p.vertices) - 2 for p in o.data.polygons)

def thinned(o, name, tris):
    c = o.copy(); c.data = o.data.copy(); c.name = c.data.name = name
    bpy.context.collection.objects.link(c); bpy.context.view_layer.objects.active = c
    if name.startswith(("barrel", "pear")):
        # (spines are only for close to: further off they'd use up all the detail there is)
        import bmesh
        b = bmesh.new(); b.from_mesh(c.data)
        gone = [f for f in b.faces if c.material_slots[f.material_index].material.name.endswith(("thorn", "yolk", "fruit") if name.endswith("_far") else "thorn")]
        bmesh.ops.delete(b, geom=gone, context="FACES"); b.to_mesh(c.data); b.free()
    w = c.modifiers.new("weld", "WELD"); w.merge_threshold = 0.0003
    bpy.ops.object.modifier_apply(modifier="weld")
    m = c.modifiers.new("thin", "DECIMATE"); m.ratio = min(1, tris / max(1, count(c)))
    bpy.ops.object.modifier_apply(modifier="thin")
    c.data.validate()
    return c

if __name__ == "__main__":
    import time
    import sands  # (the second eight isles' things)
    ALL += [m[:4] for m in sands.MORE]; NAMES += [m[4] for m in sands.MORE]
    import frost  # (the North Sea's)
    ALL += [m[:4] for m in frost.MORE]; NAMES += [m[4] for m in frost.MORE]
    parts = os.path.join(os.environ.get("TMPDIR", "/tmp"), "desert_parts"); os.makedirs(parts, exist_ok=True)
    for (make, size, low, far), name in zip(ALL, NAMES):
        if ONLY and name not in ONLY: continue
        t = time.time()
        ship.start()
        o = make()
        # (faces out)
        n = count(o)
        bake(o, size)
        o.name = o.data.name = name + "_near"
        a = thinned(o, name + "_low", low)
        if name in frost.AFAR:
            # (too tangled to be thinned that far: a plainer one's made)
            b = frost.AFAR[name](); bake(b, 128); b.name = b.data.name = name + "_far"
        else: b = thinned(o, name + "_far", far)
        print(name, n, count(a), count(b), f"{time.time() - t:.0f} s", flush=True)
        bpy.ops.file.pack_all()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(parts, name + ".blend"), compress=True)
    if not ONLY or "--join" in sys.argv:
        for low in (False, True):
            ship.start()
            for name in NAMES:
                with bpy.data.libraries.load(os.path.join(parts, name + ".blend")) as (src, dst): dst.objects = [n for n in src.objects if n.startswith(name + "_") and n[len(name) + 1:] in (("low", "far") if low else ("near", "low", "far"))]
                for o in dst.objects: bpy.context.collection.objects.link(o)
            if low:
                for i in bpy.data.images:
                    if i.size[0] > 256: i.scale(i.size[0] // 2, i.size[1] // 2); i.pack()
                for m in bpy.data.materials:
                    if m.use_nodes:
                        for q in [q for q in m.node_tree.nodes if q.type == "NORMAL_MAP"]: m.node_tree.nodes.remove(q)
            else:
                bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "desert.blend"), compress=True)
            ship.export("desert_low" if low else "desert")
        # (Frostbite's ferry goes about, so it has a file of its own)
        ship.start()
        with bpy.data.libraries.load(os.path.join(parts, "icebreaker.blend")) as (src, dst): dst.objects = [n for n in src.objects if n in ("icebreaker_near", "icebreaker_low")]
        for o in dst.objects: bpy.context.collection.objects.link(o)
        ship.export("icebreaker")
