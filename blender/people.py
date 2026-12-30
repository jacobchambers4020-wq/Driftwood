"""Driftwood's people, sculpted in code and finished in Blender. Our own designs; nothing is taken from anywhere else.

    python3 people.py            (needs: pip install bpy scikit-image scipy)

Writes people.blend (to open and change) and ../game/data/people.glb (what the game loads). Shapes are blended solids turned
into meshes (like digital clay), then thinned, unwrapped, given folds and cloth grain, and weighted to ten bones.
Metres; feet at z = 0, facing +y. The arms are held out a little (ARM) so the sleeves can be told from the coat.
"""
import math, os, sys
import bpy
import numpy as np
from scipy import ndimage
from skimage import measure

HERE = os.path.dirname(os.path.abspath(__file__))
QUICK = "--quick" in sys.argv
ARM = 0.70                                  # radians out from straight down
SH = np.array([0.178, -0.005, 1.412])       # the shoulder joint (right side, +x)
UP, FORE = 0.30, 0.26
D = np.array([math.sin(ARM), 0.0, -math.cos(ARM)])
EL = SH + D * UP
WR = EL + D * FORE
HIP = np.array([0.090, 0.0, 0.92])
KNEE = np.array([0.090, 0.004, 0.47])
BONES = ["torso", "head", "arm.L", "arm.R", "fore.L", "fore.R", "thigh.L", "thigh.R", "shin.L", "shin.R"]


# ---- clay: distances to simple solids, blended ----

def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)

def join(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)

def cut(a, b, k):
    return -join(-a, b, k)

def egg(p, c, r):
    x, y, z = [(p[i] - c[i]) / r[i] for i in range(3)]
    k0 = np.sqrt(x * x + y * y + z * z)
    k1 = np.sqrt((x / r[0]) ** 2 + (y / r[1]) ** 2 + (z / r[2]) ** 2)
    return k0 * (k0 - 1) / np.maximum(k1, 1e-6)

def rod(p, a, b, ra, rb=None):
    rb = ra if rb is None else rb
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b - a
    t = np.clip(sum((p[i] - a[i]) * d[i] for i in range(3)) / (d @ d), 0, 1)
    return np.sqrt(sum((p[i] - a[i] - d[i] * t) ** 2 for i in range(3))) - (ra + (rb - ra) * t)

def curve(keys, z):
    """A smooth line through (z, value...) keys."""
    from scipy.interpolate import PchipInterpolator
    k = np.array(sorted(keys))
    f = PchipInterpolator(k[:, 0], k[:, 1:], extrapolate=False)
    out = f(np.clip(z, k[0, 0], k[-1, 0]))
    return [out[..., i] for i in range(k.shape[1] - 1)]

def ovals(p, keys):
    """An upright shape: at each height its half width, half depth and how far forward its middle is."""
    rx, ry, cy = curve(keys, p[2])
    return (np.sqrt((p[0] / rx) ** 2 + ((p[1] - cy) / ry) ** 2) - 1) * np.minimum(rx, ry)

_noise = {}
def noise(p, scale, seed=0, stretch=(1, 1, 1)):
    """Soft bumps, about -1 to 1, `scale` metres across."""
    g = _noise.setdefault(seed, ndimage.gaussian_filter(np.random.default_rng(seed).normal(size=(48, 48, 48)), 0.8, mode="wrap") * 2.4)
    q = np.stack([(p[i] / (scale * stretch[i])).ravel() for i in range(3)])
    return ndimage.map_coordinates(g, q, order=1, mode="grid-wrap").reshape(p[0].shape)

def clay(name, f, lo, hi, step, tris, mats, paint=None, soft=6):
    """The surface where `f` is zero, as a Blender mesh of about `tris` triangles."""
    if QUICK:
        step *= 1.6
    ax = [np.arange(lo[i], hi[i] + step, step, dtype=np.float32) for i in range(3)]
    p = np.meshgrid(*ax, indexing="ij")
    v, t, _, _ = measure.marching_cubes(np.asarray(f(p), np.float32), 0.0, spacing=(step,) * 3, gradient_direction="ascent")
    return solid(name, v + np.array(lo), t, tris, mats, paint, soft)

def solid(name, v, t, tris, mats, paint=None, soft=0, shade=True):
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(map(float, x)) for x in v], [], [tuple(map(int, x)) for x in t])
    ob = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(ob)
    bpy.context.view_layer.objects.active = ob
    for o in bpy.context.selected_objects:
        o.select_set(False)
    ob.select_set(True)
    if soft:
        m = ob.modifiers.new("soften", "CORRECTIVE_SMOOTH" if False else "SMOOTH")
        m.factor, m.iterations = 0.45, soft
        bpy.ops.object.modifier_apply(modifier=m.name)
    if tris and len(me.polygons) > tris:
        m = ob.modifiers.new("thin", "DECIMATE")
        m.ratio = tris / len(me.polygons)
        bpy.ops.object.modifier_apply(modifier=m.name)
    me.materials.append(material(mats))
    if shade:
        me.polygons.foreach_set("use_smooth", [True] * len(me.polygons))
    col = me.color_attributes.new("paint", "FLOAT_COLOR", "POINT")
    q = verts(me).T
    c = np.ones((len(me.vertices), 4), np.float32)
    if paint is not None:
        c[:, :3] = np.clip(paint(q), 0, 1.6)
    col.data.foreach_set("color", c.ravel())
    return ob

def verts(me):
    v = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("co", v)
    return v.reshape(-1, 3).astype(float)

# name: (how it looks in Blender, roughness, metal, bump kind)
LOOKS = {
    "skin": ((0.56, 0.27, 0.15), 0.52, 0.0, "skin"), "hair": ((0.045, 0.018, 0.010), 0.55, 0.0, "hair"),
    "coat": ((0.16, 0.012, 0.014), 0.86, 0.0, "wool"), "trim": ((0.45, 0.24, 0.05), 0.55, 0.0, "braid"),
    "vest": ((0.16, 0.12, 0.08), 0.82, 0.0, "linen"), "shirt": ((0.76, 0.68, 0.54), 0.88, 0.0, "linen"),
    "trousers": ((0.045, 0.037, 0.045), 0.88, 0.0, "linen"), "boots": ((0.026, 0.013, 0.009), 0.46, 0.0, "leather"),
    "leather": ((0.075, 0.028, 0.012), 0.52, 0.0, "leather"), "hat": ((0.022, 0.014, 0.015), 0.88, 0.0, "wool"),
    "gold": ((0.80, 0.52, 0.17), 0.30, 1.0, None), "steel": ((0.60, 0.62, 0.65), 0.28, 1.0, None),
    "eye": ((0.80, 0.77, 0.72), 0.16, 0.0, None), "iris": ((0.10, 0.045, 0.018), 0.14, 0.0, None), "pupil": ((0.004, 0.004, 0.004), 0.10, 0.0, None),
    # the fish folk's (fishfolk.py)
    "scale": ((0.10, 0.36, 0.34), 0.38, 0.0, "scales"), "fin": ((0.80, 0.30, 0.05), 0.45, 0.0, "skin"), "wet": ((0.10, 0.36, 0.34), 0.30, 0.0, "skin"),
    "fisheye": ((0.85, 0.50, 0.08), 0.12, 0.0, None), "tooth": ((0.82, 0.78, 0.66), 0.35, 0.0, None), "glow": ((0.55, 1.0, 0.85), 0.3, 0.0, None), "gum": ((0.20, 0.03, 0.04), 0.4, 0.0, None),
    # the Skyborn's (birdfolk.py)
    "down": ((0.80, 0.77, 0.70), 0.85, 0.0, "hair"), "quill": ((0.34, 0.24, 0.16), 0.72, 0.0, "hair"), "beak": ((0.78, 0.44, 0.05), 0.34, 0.0, None), "talon": ((0.70, 0.40, 0.07), 0.50, 0.0, "scales"), "claw": ((0.022, 0.018, 0.016), 0.30, 0.0, None),
    "feather": ((0.72, 0.66, 0.54), 0.9, 0.0, "hair"),
}

def material(name):
    m = bpy.data.materials.get(name)
    if m:
        return m
    c, rough, metal, _ = LOOKS[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*c, 1)
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    if name == "glow":
        b.inputs["Emission Color"].default_value = (*c, 1)
        b.inputs["Emission Strength"].default_value = 1.0
    m.diffuse_color = (*c, 1)
    return m

def tube(points, radii, segs=10, flat=1.0, side=None, ends=True):
    """A tapering tube along points; `flat` squashes it along `side`."""
    pts = np.array(points, float)
    n = len(pts)
    tan = np.gradient(pts, axis=0)
    tan /= np.linalg.norm(tan, axis=1, keepdims=True) + 1e-9
    v, t = [], []
    ref = np.array(side if side is not None else (0.0, 0.0, 1.0), float)
    for i in range(n):
        a = np.cross(tan[i], ref)
        if np.linalg.norm(a) < 1e-4:
            a = np.cross(tan[i], (0.31, 0.95, 0.1))
        a /= np.linalg.norm(a)
        b = np.cross(a, tan[i])
        for k in range(segs):
            w = 2 * math.pi * k / segs
            v.append(pts[i] + (a * math.cos(w) + b * math.sin(w) * flat) * radii[i])
    for i in range(n - 1):
        for k in range(segs):
            q, r = i * segs + k, i * segs + (k + 1) % segs
            t += [(q, r, r + segs), (q, r + segs, q + segs)]
    if ends:
        for i, up in ((0, False), (n - 1, True)):
            v.append(pts[i])
            for k in range(segs):
                q, r = i * segs + k, i * segs + (k + 1) % segs
                t.append((q, r, len(v) - 1) if up else (r, q, len(v) - 1))
    return np.array(v), np.array(t)

def pile(shapes):
    v, t, n = [], [], 0
    for a, b in shapes:
        v.append(a); t.append(np.asarray(b) + n); n += len(a)
    return np.vstack(v), np.vstack(t)

def merge(name, obs):
    for o in bpy.context.selected_objects:
        o.select_set(False)
    for o in obs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
    if len(obs) > 1:
        bpy.ops.object.join()
    obs[0].name = obs[0].data.name = name
    return obs[0]


# ---- the head ----

EYE = np.array([0.0312, 0.0775, 1.7020])
DROP = 0.024                                # the head sits this much lower than it's sculpted at

def skull(p):
    q = [np.abs(p[0]), p[1], p[2]]
    d = egg(q, (0, -0.012, 1.733), (0.0765, 0.0980, 0.0900))
    d = join(d, egg(q, (0, 0.022, 1.668), (0.0560, 0.0700, 0.0770)), 0.040)
    d = join(d, egg(q, (0, 0.0660, 1.598), (0.0215, 0.0200, 0.0160)), 0.026)
    d = join(d, egg(q, (0.0400, 0.014, 1.634), (0.0150, 0.0280, 0.0230)), 0.034)
    d = join(d, egg(q, (0.0420, 0.0560, 1.679), (0.0190, 0.0190, 0.0150)), 0.032)
    d = join(d, rod(q, (0, -0.022, 1.43), (0, -0.014, 1.63), 0.0560, 0.0520), 0.026)
    d = join(d, rod(q, (0.030, 0.028, 1.462), (0.056, -0.018, 1.640), 0.0130), 0.018)
    d = join(d, rod(q, (0.010, 0.0885, 1.7210), (0.0470, 0.0720, 1.7235), 0.0085, 0.0070), 0.014)
    return d

def face(p):
    q = [np.abs(p[0]), p[1], p[2]]
    d = skull(p)
    d = cut(d, egg(q, (0.0312, 0.1010, 1.7030), (0.0195, 0.0185, 0.0125)), 0.014)
    # nose, muzzle, lips
    d = join(d, rod(q, (0, 0.0850, 1.7140), (0, 0.1085, 1.6760), 0.0064, 0.0078), 0.012)
    d = join(d, egg(q, (0, 0.1115, 1.6700), (0.0100, 0.0112, 0.0092)), 0.008)
    d = join(d, egg(q, (0.0102, 0.0985, 1.6660), (0.0062, 0.0105, 0.0072)), 0.005)
    d = cut(d, egg(q, (0.0058, 0.1050, 1.6595), (0.0030, 0.0055, 0.0036)), 0.003)
    d = join(d, egg(q, (0, 0.0690, 1.6400), (0.0300, 0.0250, 0.0220)), 0.018)
    d = join(d, rod(q, (0.0035, 0.0945, 1.6440), (0.0205, 0.0845, 1.6400), 0.0044, 0.0022), 0.004)
    d = join(d, rod(q, (0, 0.0935, 1.6345), (0.0185, 0.0845, 1.6380), 0.0056, 0.0024), 0.004)
    d = cut(d, rod(q, (0, 0.1000, 1.6393), (0.0225, 0.0875, 1.6395), 0.0013), 0.0022)
    d = cut(d, rod(q, (0, 0.0985, 1.6530), (0, 0.0985, 1.6490), 0.0022), 0.004)
    # eyelids: a thin shell round each eyeball, open across the middle
    ball = np.sqrt(sum((q[i] - EYE[i]) ** 2 for i in range(3)))
    up = EYE[2] + 0.0056 - 0.52 * np.maximum(np.abs(q[0] - EYE[0] + 0.001) - 0.004, 0)
    down = EYE[2] - 0.0058 + 0.36 * np.maximum(np.abs(q[0] - EYE[0]) - 0.004, 0)
    lids = np.maximum(np.abs(ball - 0.0147) - 0.0012, np.minimum(up - q[2], q[2] - down))
    d = join(d, lids, 0.0035)
    # ears
    ear = egg(q, (0.0790, -0.0060, 1.6900), (0.0070, 0.0175, 0.0300))
    ear = cut(ear, egg(q, (0.0870, -0.0020, 1.6940), (0.0060, 0.0090, 0.0170)), 0.004)
    return join(d, ear, 0.007)

def face_paint(q):
    x, y, z = np.abs(q[0]), q[1], q[2]
    c = np.ones((len(x), 3))
    lips = np.exp(-((z - 1.6395) / 0.0068) ** 2) * smooth(0.024, 0.016, x) * smooth(0.082, 0.088, y)
    c *= 1 - lips[:, None] * np.array([0.10, 0.42, 0.36])
    red = np.exp(-((x - 0.040) / 0.018) ** 2 - ((z - 1.668) / 0.016) ** 2) * smooth(0.03, 0.06, y) + np.exp(-(x / 0.012) ** 2 - ((z - 1.669) / 0.009) ** 2) * smooth(0.09, 0.105, y)
    c *= 1 - red[:, None] * np.array([0.0, 0.17, 0.17])
    lid = np.exp(-((x - EYE[0]) / 0.017) ** 2 - ((z - 1.703) / 0.011) ** 2) * smooth(0.06, 0.075, y)
    c *= 1 - lid[:, None] * np.array([0.08, 0.15, 0.14])
    jaw = smooth(1.664, 1.640, z) * smooth(1.575, 1.592, z) * smooth(-0.01, 0.03, y) * (1 - lips)
    return c * (1 - jaw[:, None] * np.array([0.16, 0.13, 0.08]))

def lash_line(q):
    return np.ones((q.shape[1], 3))

def cap(c, r, out, wide, segs=28, rings=6):
    """A round piece of a ball's surface, facing `out`."""
    out = np.array(out, float); out /= np.linalg.norm(out)
    a = np.cross(out, (0, 0, 1)); a /= np.linalg.norm(a); b = np.cross(a, out)
    v, t = [c + out * r], []
    for i in range(1, rings + 1):
        w = wide * i / rings
        for k in range(segs):
            u = 2 * math.pi * k / segs
            v.append(c + (out * math.cos(w) + (a * math.cos(u) + b * math.sin(u)) * math.sin(w)) * r)
    for k in range(segs):
        t.append((0, 1 + k, 1 + (k + 1) % segs))
        for i in range(rings - 1):
            q, r2 = 1 + i * segs + k, 1 + i * segs + (k + 1) % segs
            t += [(q, q + segs, r2 + segs), (q, r2 + segs, r2)]
    t = np.array(t)
    v = np.array(v)
    n = np.cross(v[t[0][1]] - v[t[0][0]], v[t[0][2]] - v[t[0][0]])
    return v, (t if n @ out > 0 else t[:, ::-1])

def on_skull(p, lift):
    """Moves points onto the head's surface, `lift` off it."""
    p = np.array(p, float)
    for _ in range(6):
        d = skull(p.T)
        e = 1e-3
        g = np.stack([(skull((p + np.eye(3)[i] * e).T) - d) / e for i in range(3)], 1)
        p -= g / (np.linalg.norm(g, axis=1, keepdims=True) + 1e-9) * (d - lift)[:, None]
    return p

def make_head():
    skin = clay("head", face, (-0.105, -0.125, 1.43), (0.105, 0.130, 1.845), 0.0016, 15000, "skin", face_paint, 3)
    parts = [skin]
    for s in (-1, 1):
        c = EYE * (s, 1, 1)
        look = np.array([s * 0.04, 1.0, -0.02])
        parts.append(solid(f"eye{s}", *cap(c, 0.0136, look, 1.75, 32, 14), 0, "eye"))
        parts.append(solid(f"iris{s}", *cap(c, 0.01382, look, 0.46, 28, 4), 0, "iris"))
        parts.append(solid(f"pupil{s}", *cap(c, 0.01396, look, 0.20, 20, 2), 0, "pupil"))
        # brows: short hairs laid along the ridge
        rng = np.random.default_rng(5)
        hairs = []
        for k in range(70):
            t = rng.random()
            x = 0.0115 + t * 0.040
            z = 1.7265 + 0.0065 * math.sin(t * 2.3) + (rng.random() - 0.5) * 0.0055 * (1 - t * 0.6)
            a = on_skull([[s * x, 0.10 - t * 0.02, z], [s * (x + 0.0055), 0.098 - t * 0.02, z + 0.0022 * (1 - 1.6 * t)], [s * (x + 0.0105), 0.095 - t * 0.02, z + 0.0020 * (1 - 2.2 * t)]], 0.0014)
            hairs.append(tube(a, [0.0009, 0.0011, 0.0002], 4))
        parts.append(solid(f"brow{s}", *pile(hairs), 0, "hair"))
    return merge("head", parts)

def lock(rng, start, fall, end_z, wide, curl):
    """A lock of hair: from a place on the scalp, down over the head, then hanging free."""
    pts, p = [], np.array(start, float)
    n = 16
    for i in range(n):
        pts.append(p.copy())
        step = (start[2] - end_z) / (n - 1)
        q = p + np.array([fall[0] * step * 0.25, fall[1] * step * 0.25, -step])
        q[0] += math.sin(i * 0.9 + curl) * 0.0022
        q[1] += math.cos(i * 0.8 + curl) * 0.0018
        if skull(q.reshape(3, 1))[0] < 0.007 + wide * 0.35:
            q = on_skull([q], 0.007 + wide * 0.35)[0]
        p = q
    r = wide * np.array([0.7 + 0.5 * math.sin(math.pi * min(i / (n - 1) * 1.25, 1)) for i in range(n)]) * np.linspace(1.0, 0.45, n)
    r[-1] = wide * 0.06
    out = np.array([start[0], start[1], 0.0])
    return tube(np.array(pts), r, 7, 0.45, np.cross(out, (0, 0, 1)))

def make_hair(name, end_back, tail):
    def cap_(p):
        # close to the head, down to a hairline: high at the brow, low at the nape
        a = np.arctan2(p[1] + 0.01, np.abs(p[0]))
        line = 1.690 + 0.080 * smooth(0.35, 1.25, a) - 0.075 * smooth(-0.1, -0.9, a)
        d = skull(p) - 0.0075 - 0.0022 * noise([np.arctan2(p[0], p[1] + 0.01) * 0.1, p[2] * 0, p[2] * 0.10], 0.0065, 3)
        return np.maximum(d, -(skull(p) + 0.004)) if False else np.maximum(d, (line - p[2]) * 0.8)
    parts = [clay("cap", cap_, (-0.10, -0.125, 1.58), (0.10, 0.12, 1.85), 0.0020, 5000, "hair", None, 2)]
    rng = np.random.default_rng(11)
    locks = []
    for k in range(120):
        a = math.pi * (0.92 + 1.16 * rng.random())         # round the back, ear to ear
        a = a if k % 3 else math.pi * (1.0 + rng.random())
        z = 1.70 + rng.random() * 0.055
        s = on_skull([[math.cos(a) * 0.09, math.sin(a) * 0.10 - 0.01, z]], 0.008)[0]
        back = smooth(0.2, 1.0, -math.sin(a))
        if tail:
            s2 = np.array([0.0, -0.112, 1.655])
            n = 9
            line = [s + (s2 - s) * smooth(0, 1, i / (n - 1)) for i in range(n)]
            line = on_skull(line, 0.010 + 0.003 * rng.random())
            line[-1] = s2 + rng.normal(size=3) * 0.004
            locks.append(tube(line, np.linspace(0.0070, 0.0050, n), 6, 0.5, (0, 0, 1)))
        else:
            end = 1.60 - (1.60 - end_back) * back + (rng.random() - 0.5) * 0.030
            locks.append(lock(rng, s, (math.cos(a) * 0.10, math.sin(a) * 0.10), end, 0.0085 + rng.random() * 0.0035, rng.random() * 6))
    if tail:
        for k in range(26):
            o = rng.normal(size=3) * (0.007, 0.006, 0.0)
            n = 14
            line = [np.array([o[0] * (1 + 1.4 * math.sin(math.pi * i / (n - 1))), -0.114 - 0.018 * math.sin(math.pi * 0.7 * i / (n - 1)) + o[1], 1.655 - i / (n - 1) * (0.20 + rng.random() * 0.035)]) for i in range(n)]
            r = 0.0060 * np.array([1, 1.1, 1.2, 1.3, 1.3, 1.3, 1.2, 1.2, 1.1, 1.0, 0.85, 0.7, 0.45, 0.06])
            locks.append(tube(line, r, 6))
    parts.append(solid("locks", *pile(locks), 0, "hair"))
    if tail:
        parts.append(solid("ribbon", *tube([[0, -0.114, 1.668], [0, -0.115, 1.655], [0, -0.115, 1.642]], [0.0165, 0.0175, 0.0165], 14), 0, "trim"))
    return merge(name, parts)

def make_beard():
    def f(p):
        q = [np.abs(p[0]), p[1], p[2]]
        top = 1.655 + 0.036 * smooth(0.036, 0.066, q[0])
        d = face(p) - 0.0085 * smooth(top + 0.004, top - 0.02, p[2]) - 0.0035 * noise(p, 0.0075, 8, (1, 1, 2.6))
        d = join(d, egg(q, (0, 0.066, 1.577), (0.030, 0.026, 0.030)) - 0.0035 * noise(p, 0.0075, 8, (1, 1, 2.6)), 0.018)
        d = np.maximum(d, p[2] - top)
        d = np.maximum(d, 0.0 - p[1] + 0.012 * 0)
        return cut(d, egg(q, (0, 0.100, 1.6385), (0.0200, 0.0200, 0.0068)), 0.004)
    parts = [clay("beard", f, (-0.09, -0.01, 1.53), (0.09, 0.12, 1.70), 0.0018, 6000, "hair", None, 1)]
    rng = np.random.default_rng(4)
    tufts = []
    for s in (-1, 1):
        for k in range(26):       # the moustache
            t = rng.random()
            a = np.array([s * (0.002 + t * 0.012), 0.1015 - t * 0.004, 1.6525 - rng.random() * 0.004])
            b = np.array([s * (0.016 + t * 0.016), 0.094 - t * 0.009, 1.6460 - t * 0.008])
            tufts.append(tube([a, (a + b) / 2 + (0, 0.004, 0.0015), b], [0.0018, 0.0026, 0.0003], 5))
    parts.append(solid("moustache", *pile(tufts), 0, "hair"))
    return merge("beard", parts)


# ---- the body and clothes ----

TORSO = [(0.86, 0.150, 0.108, -0.006), (0.94, 0.163, 0.116, -0.004), (1.03, 0.150, 0.104, 0.002), (1.14, 0.160, 0.112, 0.008), (1.27, 0.186, 0.128, 0.008), (1.36, 0.186, 0.122, 0.000), (1.43, 0.140, 0.096, -0.010), (1.475, 0.080, 0.070, -0.016), (1.53, 0.062, 0.060, -0.016)]

def mirror(p):
    return [np.abs(p[0]), p[1], p[2]]

def upper(p, more=0.0, sleeve=(0.058, 0.050, 0.041), to=1.0):
    """Chest, shoulders and arms together."""
    q = mirror(p)
    d = ovals(p, TORSO) - more
    d = join(d, rod(q, (0.05, -0.014, 1.452), SH + (0.004, 0, 0.004), 0.040 + more, 0.056 + more), 0.040)
    a = rod(q, SH, EL, sleeve[0] + more, sleeve[1] + more)
    b = rod(q, EL, EL + (WR - EL) * to, sleeve[1] + more, sleeve[2] + more)
    return join(d, join(a, b, 0.010), 0.030)

def along_arm(p):
    q = mirror(p)
    t = sum((q[i] - SH[i]) * D[i] for i in range(3))
    off = np.sqrt(np.maximum(sum((q[i] - SH[i]) ** 2 for i in range(3)) - t * t, 0))
    return t, off

def folds(p, deep):
    """Creases: bunched at the elbows and armpits, hanging down the body."""
    t, off = along_arm(p)
    arm = smooth(0.11, 0.075, off) * smooth(0.02, 0.10, t)
    bunch = np.exp(-((t - UP) / 0.075) ** 2) + 0.55 * np.exp(-((t - UP - FORE + 0.03) / 0.06) ** 2) + 0.4 * np.exp(-((t - 0.06) / 0.06) ** 2)
    ring = np.sin(t * 185 + 2.6 * noise(p, 0.05, 1) + p[1] * 30) * bunch
    hang = noise(p, 0.028, 2, (1, 1, 5.5))
    waist = np.sin(p[2] * 150 + 3 * noise(p, 0.06, 6)) * np.exp(-((p[2] - 1.03) / 0.055) ** 2)
    return deep * (arm * (ring * 0.9 + 0.5 * noise(p, 0.03, 4)) + (1 - arm) * (hang * 0.75 + waist * 0.5))

def make_shirt():
    def f(p):
        d = upper(p, 0.004, (0.062, 0.056, 0.040), 0.94) - folds(p, 0.0042)
        # full sleeves gathered at the wrist
        t, off = along_arm(p)
        d = d - 0.012 * np.exp(-((t - 0.46) / 0.075) ** 2) * smooth(0.12, 0.08, off)
        neck = p[2] - (1.492 - 0.55 * np.maximum(p[1] - 0.0, 0) - 0.0 * p[0])
        vee = np.maximum(np.abs(p[0]) - (p[2] - 1.345) * 0.34, np.maximum(-p[1], 1.345 - p[2]))
        return np.maximum(np.maximum(np.maximum(d, neck), 0.985 - p[2]), np.maximum(-vee, -1.0))
    def g(p):
        return np.maximum(f(p), -(upper(p, -0.004, (0.052, 0.045, 0.034), 1.2)))
    body = clay("shirt", g, (-0.66, -0.17, 0.96), (0.66, 0.17, 1.53), 0.0036, 15000, "shirt", None, 3)
    chest = clay("chest", lambda p: np.maximum(upper(p, -0.002, (0.05, 0.043, 0.032), 1.0), np.maximum(1.05 - p[2], p[2] - 1.50)), (-0.62, -0.15, 1.02), (0.62, 0.15, 1.52), 0.005, 3000, "skin", None, 3)
    cuffs = []
    for s in (-1, 1):
        c = (SH + D * (UP + FORE * 0.93)) * (s, 1, 1)
        d = D * (s, 1, 1)
        cuffs.append(tube([c - d * 0.014, c - d * 0.012, c + d * 0.012, c + d * 0.014], [0.041, 0.0455, 0.0455, 0.041], 20))
    return merge("shirt", [body, chest, solid("cuffs", *pile(cuffs), 0, "shirt")])

def make_legs(bare=False, feet=None):
    def pants(p):
        q = mirror(p)
        d = ovals(p, [(0.80, 0.150, 0.110, -0.006), (0.90, 0.165, 0.120, -0.008), (0.97, 0.166, 0.118, -0.004), (1.04, 0.153, 0.106, 0.0)])
        d = np.maximum(d, 0.84 - p[2])
        leg = join(rod(q, HIP - (0.004, 0, 0.02), KNEE, 0.086, 0.061), rod(q, KNEE, (0.090, -0.004, 0.33), 0.061, 0.050), 0.012)
        d = join(d, leg, 0.030)
        knee = np.exp(-((p[2] - 0.47) / 0.07) ** 2) + 0.8 * np.exp(-((p[2] - 0.82) / 0.055) ** 2)
        d = d - 0.0036 * (np.sin(p[2] * 165 + p[1] * 26 + 3 * noise(p, 0.05, 1)) * knee + 0.9 * noise(p, 0.032, 5, (1, 1, 3.5)))
        return np.maximum(np.maximum(d, p[2] - 1.035), (0.385 + 0.010 * np.sin(p[0] * 160) if bare else 0.34) - p[2])
    out = [clay("trousers", pants, (-0.20, -0.15, 0.32), (0.20, 0.15, 1.05), 0.0036, 9000, "trousers", None, 3)]
    def boot(p):
        q = mirror(p)
        d = rod(q, (0.090, -0.004, 0.44), (0.090, -0.012, 0.10), 0.062, 0.045)
        d = join(d, egg(q, (0.090, -0.022, 0.27), (0.052, 0.062, 0.12)), 0.020)
        foot = join(rod(q, (0.090, -0.034, 0.048), (0.096, 0.070, 0.046), 0.040, 0.044), rod(q, (0.096, 0.070, 0.040), (0.101, 0.142, 0.032), 0.043, 0.032), 0.02)
        d = join(d, foot, 0.030)
        ankle = np.exp(-((p[2] - 0.115) / 0.045) ** 2) + 0.5 * np.exp(-((p[2] - 0.33) / 0.06) ** 2)
        d = d - 0.0030 * np.sin(p[2] * 190 - p[1] * 60 + 2.5 * noise(p, 0.04, 1)) * ankle - 0.0012 * noise(p, 0.03, 3)
        return np.maximum(np.maximum(d, p[2] - 0.445), 0.012 - p[2])
    def foot(p):
        # bare, webbed, three long toes
        q = mirror(p)
        d = rod(q, KNEE, (0.090, -0.012, 0.10), 0.052, 0.034)
        d = join(d, egg(q, (0.090, -0.026, 0.29), (0.045, 0.054, 0.11)), 0.020)
        d = join(d, rod(q, (0.090, -0.040, 0.034), (0.096, 0.070, 0.036), 0.032, 0.030), 0.030)
        for x, y in ((0.052, 0.150), (0.100, 0.178), (0.146, 0.146)):
            d = join(d, rod(q, (0.096 + (x - 0.096) * 0.4, 0.065, 0.032), (x, y, 0.017), 0.0185, 0.0125), 0.010)
        web = np.maximum(np.abs(q[2] - 0.020) - 0.0045, np.hypot((q[0] - 0.098) / 0.052, (q[1] - 0.085) / 0.074) * 0.05 - 0.05)
        d = join(d, web, 0.006)
        return np.maximum(np.maximum(d, p[2] - 0.46), 0.004 - p[2])
    if feet:
        out += feet()
    elif bare:
        out.append(clay("foot", foot, (-0.18, -0.12, 0.0), (0.18, 0.21, 0.47), 0.0028, 9000, "scale", lambda q: (0.66 + 0.16 * smooth(0.10, 0.0, q[1]) * smooth(0.05, 0.2, q[2]))[:, None] * np.ones(3), 2))
    else:
        out.append(clay("boot", boot, (-0.17, -0.11, 0.0), (0.17, 0.20, 0.46), 0.0028, 9000, "boots", None, 3))
        def sole(p):
            q = mirror(p)
            foot = join(rod(q, (0.090, -0.034, 0.03), (0.096, 0.070, 0.03), 0.044, 0.047), rod(q, (0.096, 0.070, 0.03), (0.101, 0.142, 0.03), 0.047, 0.036), 0.02)
            heel = np.maximum(np.maximum(foot, p[2] - 0.034), p[1] + 0.012)
            return np.maximum(np.minimum(np.maximum(np.maximum(foot, p[2] - 0.028), 0.013 - p[2]), heel), -p[2])
        out.append(clay("sole", sole, (-0.17, -0.11, -0.006), (0.17, 0.20, 0.05), 0.0028, 2600, "leather", lambda q: np.full((q.shape[1], 3), 0.42), 1))
        def cuff(p):
            q = mirror(p)
            r = np.sqrt((q[0] - 0.090) ** 2 + (p[1] + 0.004) ** 2)
            want = 0.069 + 0.16 * np.maximum(p[2] - 0.385, 0) + 0.0022 * noise(p, 0.03, 9, (1, 1, 3))
            high = 0.475 + 0.018 * smooth(-0.05, 0.07, p[1])
            return np.maximum(np.abs(r - want) - 0.0042, np.maximum(p[2] - high, 0.378 - p[2]))
        out.append(clay("bootcuff", cuff, (-0.19, -0.11, 0.37), (0.19, 0.10, 0.50), 0.0026, 5000, "leather", None, 2))
    # the belt and its buckle
    def belt(p):
        d = ovals(p, [(0.96, 0.172, 0.123, -0.003), (1.00, 0.166, 0.118, -0.001), (1.045, 0.163, 0.115, 0.001)])
        return np.maximum(np.abs(d) - 0.0045, np.abs(p[2] - 1.005) - 0.024)
    out.append(clay("belt", belt, (-0.19, -0.14, 0.97), (0.19, 0.14, 1.04), 0.0026, 3000, "leather", None, 1))
    ring = [(-0.026, 0.1215, 0.981), (0.026, 0.1215, 0.981), (0.026, 0.1205, 1.029), (-0.026, 0.1205, 1.029), (-0.026, 0.1215, 0.981), (0.026, 0.1215, 0.981)]
    out.append(solid("buckle", *pile([tube(np.array(ring[i:i + 2]) + (0, 0.003, 0), [0.0042, 0.0042], 8) for i in range(4)] + [tube([(0, 0.127, 0.982), (0, 0.128, 1.027)], [0.0026, 0.0026], 6)]), 0, "gold"))
    return merge("legs", out)

def make_hands(web=False):
    def hand(p):
        q = mirror(p)
        # in the hand's own space: down the arm, across the palm (front to back), and through it
        t = sum((q[i] - WR[i]) * D[i] for i in range(3))
        n = q[0] * D[2] * -1 - (WR[0] * -D[2]) + (q[2] - WR[2]) * D[0]
        h = [q[1] - WR[1], n, t]
        d = rod(h, (0, 0, -0.075), (0, 0, 0.005), 0.034, 0.026)
        d = join(d, egg(h, (0.003, 0, 0.052), (0.040, 0.0165, 0.046)), 0.018)
        for k, (y, l, r) in enumerate([(0.030, 0.040, 0.0088), (0.0105, 0.047, 0.0092), (-0.0095, 0.043, 0.0088), (-0.0275, 0.033, 0.0076)]):
            a = (y * 0.95, 0.0, 0.080 - abs(y) * 0.22)
            b = (y * 1.10, -0.010, a[2] + l * 0.55)
            c = (y * 1.08, -0.030, a[2] + l * 0.98)
            d = join(d, join(rod(h, a, b, r * 1.08, r), rod(h, b, c, r, r * 0.82), 0.004), 0.006)
        th = join(rod(h, (0.026, -0.006, 0.022), (0.050, -0.018, 0.048), 0.0130, 0.0108), rod(h, (0.050, -0.018, 0.048), (0.053, -0.028, 0.076), 0.0104, 0.0084), 0.005)
        d = join(d, th, 0.012)
        if web:
            d = join(d, egg(h, (0.002, -0.012, 0.094), (0.039, 0.0042, 0.028)), 0.006)
            d = join(d, egg(h, (0.040, -0.014, 0.050), (0.017, 0.0040, 0.022)), 0.006)
        return d
    return clay("hands", hand, (-0.72, -0.07, 0.86), (0.72, 0.08, 1.08), 0.0024, 9000, "scale" if web else "skin", lambda q: 1 - 0.10 * smooth(0.10, 0.17, np.abs(q[2] - WR[2]))[:, None] * np.array([0.0, 1.0, 1.0]), 3)

COAT = [(0.44, 0.285, 0.262, -0.028), (0.60, 0.250, 0.226, -0.022), (0.80, 0.206, 0.166, -0.012), (0.94, 0.182, 0.136, -0.004), (1.03, 0.170, 0.122, 0.002), (1.14, 0.178, 0.128, 0.008), (1.27, 0.202, 0.143, 0.008), (1.35, 0.196, 0.137, 0.000), (1.42, 0.150, 0.110, -0.010), (1.475, 0.100, 0.090, -0.016), (1.56, 0.090, 0.086, -0.018)]

def coat_skin(p):
    q = mirror(p)
    d = ovals(p, COAT)
    # the skirts hang in deep pleats at the back and sides
    a = np.arctan2(p[0], p[1])
    d = d - 0.017 * np.cos(a * 11 + 0.4) * smooth(0.98, 0.52, p[2]) * smooth(0.5, 1.2, np.abs(a))
    d = join(d, rod(q, (0.05, -0.014, 1.456), SH + (0.004, 0, 0.002), 0.050, 0.062), 0.050)
    arm = join(rod(q, SH, EL, 0.066, 0.058), rod(q, EL, WR - D * 0.018, 0.058, 0.053), 0.012)
    return join(d, arm, 0.028) - folds(p, 0.0048)

def opening(p):
    """How far inside the coat's open front (positive: open)."""
    w = curve([(0.44, 0.120), (0.70, 0.088), (0.95, 0.066), (1.15, 0.066), (1.33, 0.074), (1.44, 0.060), (1.57, 0.046)], p[2])[0]
    return np.where(p[1] > 0, w - np.abs(p[0]), -np.hypot(p[1], np.maximum(np.abs(p[0]) - w, 0)) - 0.001)

def make_coat():
    end = lambda p: along_arm(p)[0] - (UP + FORE - 0.022)
    def shell(p, lift, thick):
        d = np.abs(coat_skin(p) - lift) - thick
        d = np.maximum(d, opening(p))
        d = np.maximum(d, 0.455 - p[2])
        t, off = along_arm(p)
        d = np.maximum(d, np.where(off < 0.12, end(p), -1))
        # the vent up the back
        vent = np.where(p[1] < 0, np.abs(p[0]) - 0.012 * smooth(0.90, 0.5, p[2]), 1.0)
        d = np.maximum(d, -np.maximum(vent, p[2] - 0.88))
        return np.maximum(d, np.minimum(0.088 - np.hypot(p[0], p[1] + 0.017), 9) * (p[2] > 1.40) + -1.0 * (p[2] <= 1.40))
    lo, hi = (-0.66, -0.31, 0.44), (0.66, 0.26, 1.56)
    parts = [clay("cloth", lambda p: shell(p, 0.0, 0.0045), lo, hi, 0.0042, 24000, "coat", None, 3)]
    def edging(p):
        band = np.maximum(-(opening(p) + 0.030), np.abs(p[1] - 0.2) - 0.2)      # a broad facing down each front edge
        hem = p[2] - 0.482
        d = shell(p, 0.0058, 0.0038)
        up = np.maximum(np.minimum(np.where(p[1] > 0, -(opening(p) + 0.028), 1.0), hem), p[2] - 1.475)
        return np.maximum(d, up)
    parts.append(clay("facing", edging, lo, hi, 0.0042, 11000, "trim", None, 2))
    def cuff(p):
        t, off = along_arm(p)
        r = 0.0705 + 0.12 * np.maximum((UP + FORE - 0.02) - t, 0) + 0.0015 * noise(p, 0.03, 9)
        return np.maximum(np.abs(off - r) - 0.0055, np.abs(t - (UP + FORE - 0.075)) - 0.052)
    parts.append(clay("cuffs", cuff, (-0.66, -0.12, 0.93), (0.66, 0.12, 1.20), 0.0032, 6000, "trim", None, 2))
    def collar(p):
        r = np.sqrt((p[0] / 1.05) ** 2 + (p[1] + 0.017) ** 2)
        want = 0.084 + 0.30 * np.maximum(p[2] - 1.49, 0) - 0.10 * np.minimum(p[2] - 1.49, 0)
        fold = 0.099 + 0.34 * np.maximum(1.552 - p[2], 0)
        high = 1.556 - 0.10 * np.maximum(p[1], 0)
        stand = np.maximum(np.abs(r - want) - 0.005, np.maximum(p[2] - high, 1.462 - p[2]))
        turned = np.maximum(np.abs(r - fold) - 0.005, np.maximum(p[2] - high, 1.500 - p[2]))
        return np.maximum(join(stand, turned, 0.012), np.where(p[1] > 0, 0.052 + 0.5 * np.maximum(1.54 - p[2], 0) - np.abs(p[0]), -1))
    parts.append(clay("collar", collar, (-0.15, -0.15, 1.45), (0.15, 0.13, 1.57), 0.0028, 5000, "trim", None, 2))
    def flaps(p):
        y = p[1] - 0.004
        box = np.maximum(np.abs(y) - 0.066, np.abs(p[2] - 0.862 - 0.010 * np.cos(y * 48)) - 0.026)
        return np.maximum(np.abs(coat_skin(p) - 0.0095) - 0.0045, box)
    parts.append(clay("flaps", flaps, (-0.27, -0.09, 0.80), (0.27, 0.09, 0.92), 0.0030, 2600, "coat", None, 2))
    # buttons: down both edges, on the cuffs and the pockets
    dots = []
    def button(at, out, r=0.0088):
        out = np.array(out, float) / np.linalg.norm(out)
        at = np.array(at, float)
        dots.append(tube([at - out * 0.004, at + out * 0.0012, at + out * 0.0042, at + out * 0.0056], [r, r, r * 0.72, r * 0.2], 12))
    def seat(x, z, lift):
        y = np.linspace(0.05, 0.36, 500)
        d = coat_skin([np.full(500, x), y, np.full(500, z)]) - lift
        return y[np.argmax(d > 0)]
    for s in (-1, 1):
        for z in (1.345, 1.275, 1.205, 1.135, 1.065, 0.995):
            w = curve([(0.44, 0.120), (0.70, 0.088), (0.95, 0.066), (1.15, 0.066), (1.33, 0.074), (1.44, 0.060), (1.57, 0.046)], np.array(z))[0]
            x = float(w) + 0.015
            button((s * x, seat(s * x, z, 0.0090), z), (s * 0.35, 1, 0.05))
        for k in range(3):
            c = SH + D * (UP + FORE - 0.075) + np.array([0, (k - 1) * 0.030, 0])
            o = np.array([D[2] * -1, 0, D[0]])
            c = c + o * math.sqrt(max(0.0765 ** 2 - c[1] ** 2, 0))
            button(c * (s, 1, 1), o * (s, 1, 1) + np.array([0, (k - 1) * 0.4, 0]), 0.0075)
        for y in (-0.040, 0.004, 0.048):
            x = np.linspace(0.12, 0.32, 500)
            d = coat_skin([x, np.full(500, y), np.full(500, 0.845)]) - 0.013
            button((s * x[np.argmax(d > 0)], y, 0.845), (s, 0, 0.1), 0.0075)
    parts.append(solid("buttons", *pile(dots), 0, "gold"))
    # under it: a buttoned waistcoat, and linen at the throat and wrists
    def vest(p):
        d = ovals(p, [(z, a + 0.007, b + 0.007, c) for z, a, b, c in TORSO]) - 0.0022 * np.sin(p[2] * 120 + 3 * noise(p, 0.05, 2)) * np.exp(-((p[2] - 1.05) / 0.06) ** 2) - 0.0015 * noise(p, 0.03, 7, (1, 1, 3))
        gap = np.where(p[1] > 0, (p[2] - 1.275) * 0.30 - np.abs(p[0]), -1)
        point = 0.925 + 0.75 * np.maximum(np.abs(p[0]) - 0.002, 0) * smooth(0.10, 0.0, np.abs(p[0]))
        return np.maximum(np.maximum(np.maximum(d, gap), p[2] - 1.42), point - p[2])
    parts.append(clay("vest", vest, (-0.21, -0.15, 0.91), (0.21, 0.16, 1.44), 0.0034, 6000, "vest", lambda q: (1 - 0.45 * np.exp(-(q[0] / 0.0035) ** 2) * (q[1] > 0))[:, None] * np.ones(3), 2))
    parts.append(clay("linen", lambda p: np.maximum(np.maximum(ovals(p, [(z, a + 0.003, b + 0.003, c) for z, a, b, c in TORSO]) - 0.0028 * noise(p, 0.022, 5, (1, 1, 5)), p[2] - 1.50), 1.20 - p[2]), (-0.21, -0.15, 1.19), (0.21, 0.16, 1.51), 0.0036, 4000, "shirt", None, 2))
    dots.clear()
    for z in (1.250, 1.195, 1.140, 1.085, 1.045):
        y = np.linspace(0.05, 0.2, 400)
        d = ovals([np.zeros(400), y, np.full(400, z)], [(k, a + 0.0085, b + 0.0085, c) for k, a, b, c in TORSO])
        button((0, y[np.argmax(d > 0)], z), (0, 1, 0), 0.0065)
    parts.append(solid("vestbuttons", *pile(dots), 0, "gold"))
    def cravat(p):
        r = np.sqrt((p[0] / 1.02) ** 2 + ((p[1] + 0.012) / 1.08) ** 2)
        band = np.maximum(np.abs(r - 0.0655 - 0.0022 * np.sin(p[2] * 380 + 2 * noise(p, 0.03, 2))) - 0.0065, np.abs(p[2] - 1.513 + 0.25 * np.maximum(p[1], 0) * 0.5) - 0.024)
        y0 = 0.070 + (1.49 - p[2]) * 0.42 - 1.05 * np.maximum(1.42 - p[2], 0)
        wide = 0.017 + 0.26 * np.maximum(1.487 - p[2], 0)
        fall = np.maximum(np.maximum(np.abs(p[1] - y0 - 0.0075 * np.sin(np.abs(p[0]) * 330 + p[2] * 40)) - 0.0062, np.abs(p[0]) - wide), np.maximum(p[2] - 1.488, 1.338 + 0.010 * np.cos(p[0] * 210) - p[2]))
        return join(join(band, fall, 0.006), egg(p, (0, 0.069, 1.489), (0.019, 0.015, 0.015)), 0.008)
    parts.append(clay("cravat", cravat, (-0.09, -0.10, 1.32), (0.09, 0.14, 1.56), 0.0024, 7000, "shirt", None, 1))
    def lace(p):
        t, off = along_arm(p)
        q = mirror(p)
        a = np.arctan2(q[1] - SH[1], q[0] * -D[2] + q[2] * D[0] - (SH[0] * -D[2] + SH[2] * D[0]))
        want = 0.036 + 0.36 * np.maximum(t - (UP + FORE - 0.035), 0) + 0.0055 * np.sin(a * 13)
        return np.maximum(np.abs(off - want) - 0.003, np.abs(t - (UP + FORE - 0.004)) - 0.032)
    parts.append(clay("lace", lace, (-0.66, -0.08, 0.93), (0.66, 0.08, 1.08), 0.0026, 5000, "shirt", None, 1))
    return merge("coat", parts)

def make_epaulettes():
    out = []
    for s in (-1, 1):
        c = np.array([s * 0.200, -0.005, 1.484])
        v, t = tube([c - (0, 0, 0.007), c - (0, 0, 0.005), c + (0, 0, 0.003), c + (0, 0, 0.008)], [0.050, 0.055, 0.053, 0.040], 24)
        turn = lambda v: np.c_[c[0] + (v[:, 0] - c[0]) * math.cos(0.42) + (v[:, 2] - c[2]) * math.sin(0.42) * s, v[:, 1], c[2] - (v[:, 0] - c[0]) * math.sin(0.42) * s + (v[:, 2] - c[2]) * math.cos(0.42)]
        fringe = []
        for k in range(30):
            a = (k / 29 - 0.5) * math.pi * 1.25
            p = c + (s * math.cos(a) * 0.051, math.sin(a) * 0.051, -0.004)
            fringe.append(tube([p, p + (s * 0.007 * math.cos(a), 0.007 * math.sin(a), -0.020), p + (s * 0.008 * math.cos(a), 0.008 * math.sin(a), -0.046)], [0.0042, 0.0042, 0.0034], 6))
        fv, ft = pile(fringe)
        out += [(turn(v), t), (turn(fv), ft)]
    return solid("epaulettes", *pile(out), 0, "gold")


# ---- hats, scarf, sword ----

def brim(edge, inner, n=96, rings=10, thick=0.0042):
    """A hat's brim: `edge(a)` is how far out and how high its rim is, going round."""
    top, bot = [], []
    for i in range(rings + 1):
        t = i / rings
        for k in range(n):
            a = 2 * math.pi * k / n
            r1, z1, r0 = edge(a)
            z = 1.765 + (z1 - 1.765) * (t ** 1.7)
            r = inner(a) + (r1 - inner(a)) * (t ** (0.75 if z1 > 1.80 else 1.0))
            top.append((math.cos(a) * r * 0.90, math.sin(a) * r * 1.08 - 0.008, z + thick))
            bot.append((math.cos(a) * r * 0.90, math.sin(a) * r * 1.08 - 0.008, z - thick))
    v = np.array(top + bot)
    t, o = [], len(top)
    for i in range(rings):
        for k in range(n):
            q, r = i * n + k, i * n + (k + 1) % n
            t += [(q, q + n, r + n), (q, r + n, r), (o + q, o + r + n, o + q + n), (o + q, o + r, o + r + n)]
    for k in range(n):
        q, r = rings * n + k, rings * n + (k + 1) % n
        t += [(q, o + q, o + r), (q, o + r, r)]
    return v, np.array(t), v[rings * n:(rings + 1) * n] - (0, 0, thick)

def make_tricorn():
    def edge(a):
        k = 0.5 + 0.5 * math.cos(3 * (a - math.pi / 2))       # 1 at the three corners
        k = k ** 0.8
        return 0.118 + 0.092 * k, 1.862 - 0.060 * k, 0
    inner = lambda a: 0.0905
    v, t, rim = brim(edge, inner)
    parts = [solid("brim", v, t, 0, "hat")]
    def crown(p):
        d = ovals([p[0] * 1.0, p[1] + 0.008, p[2]], [(1.752, 0.0855, 0.1025, 0), (1.80, 0.0835, 0.1000, 0), (1.845, 0.078, 0.093, 0), (1.868, 0.066, 0.079, 0), (1.880, 0.030, 0.036, 0)])
        return np.maximum(np.maximum(d - 0.0012 * noise(p, 0.03, 4), p[2] - 1.876), 1.756 - p[2])
    parts.append(clay("crown", crown, (-0.10, -0.125, 1.745), (0.10, 0.11, 1.89), 0.0030, 3500, "hat", None, 4))
    parts.append(solid("braid", *tube(np.vstack([rim, rim[:2]]), [0.0062] * (len(rim) + 2), 8, ends=False), 0, "trim"))
    ring = np.array([(math.cos(a) * 0.0885, math.sin(a) * 0.1055 - 0.008, 1.777) for a in np.linspace(0, 2 * math.pi, 65)])
    parts.append(solid("band", *tube(ring, [0.0065] * 65, 8, ends=False), 0, "leather"))
    # a cockade on the left, with a button
    c, o = np.array([-0.113, 0.030, 1.838]), np.array([-0.93, 0.28, 0.24])
    o /= np.linalg.norm(o)
    parts.append(solid("cockade", *tube([c - o * 0.004, c, c + o * 0.004, c + o * 0.005], [0.020, 0.023, 0.020, 0.008], 20), 0, "trim"))
    parts.append(solid("stud", *tube([c + o * 0.004, c + o * 0.009, c + o * 0.011], [0.0085, 0.0085, 0.003], 12), 0, "gold"))
    return merge("tricorn", parts)

def make_plume():
    # a feather swept back from the cockade: a quill with barbs either side
    line = lambda t: np.array([-0.118 - 0.030 * math.sin(t * 2.2), 0.028 - 0.235 * t, 1.842 + 0.085 * math.sin(t * 2.05) - 0.030 * t * t])
    out = [tube([line(t) for t in np.linspace(0, 1, 14)], np.linspace(0.0022, 0.0006, 14), 6)]
    for t in np.linspace(0.06, 0.995, 130):
        a = line(t)
        fwd = line(min(t + 0.02, 1.02)) - a
        fwd /= np.linalg.norm(fwd)
        up = np.cross(fwd, (1, 0, 0)); up /= np.linalg.norm(up)
        l = 0.040 * math.sin(math.pi * min(t * 0.92 + 0.08, 1)) ** 0.6 + 0.004
        for s in (-1, 1):
            b = a + (up * s * 0.55 + fwd * 0.55) * l
            c = a + (up * s * 0.82 + fwd * 1.15) * l + (-0.10 * l, 0, -0.10 * l)
            out.append(tube([a, b, c], [0.0016, 0.0024, 0.0004], 4, 0.4, (1, 0, 0)))
    return solid("plume", *pile(out), 0, "feather")

def make_cap():
    def top(p):
        d = ovals([p[0], p[1] + 0.008, p[2]], [(1.755, 0.0860, 0.1035, 0), (1.795, 0.0870, 0.1045, 0), (1.818, 0.1080, 0.1240, 0), (1.838, 0.1240, 0.1390, 0.002), (1.850, 0.1160, 0.1310, 0.002), (1.862, 0.060, 0.070, 0)])
        return np.maximum(np.maximum(d - 0.002 * noise(p, 0.035, 4), p[2] - 1.858), 1.758 - p[2])
    parts = [clay("captop", top, (-0.135, -0.16, 1.745), (0.135, 0.15, 1.87), 0.0030, 5000, "hat", None, 5)]
    ring = np.array([(math.cos(a) * 0.0880, math.sin(a) * 0.1055 - 0.008, 1.774) for a in np.linspace(0, 2 * math.pi, 65)])
    parts.append(solid("capband", *tube(ring, [0.0100] * 65, 8, 0.4, (0, 0, 1), False), 0, "trim"))
    def peak(p):
        r = np.sqrt((p[0] / 0.92) ** 2 + ((p[1] - 0.034) / 1.15) ** 2)
        z = 1.762 - 0.30 * np.maximum(p[1] - 0.085, 0) - 1.6 * p[0] ** 2
        return np.maximum(np.maximum(np.abs(p[2] - z) - 0.0035, r - 0.092), 0.075 - p[1])
    parts.append(clay("peak", peak, (-0.10, 0.06, 1.72), (0.10, 0.15, 1.78), 0.0022, 2000, "leather", lambda q: np.full((q.shape[1], 3), 0.4), 2))
    c = np.array([0, 0.1035, 1.800])
    parts.append(solid("badge", *tube([c, c + (0, 0.004, 0), c + (0, 0.006, 0)], [0.011, 0.011, 0.004], 8), 0, "gold"))
    return merge("cap", parts)

def make_bandana():
    def f(p):
        low = 1.752 + 0.10 * np.minimum(p[1] + 0.01, 0.0) + 0.02 * smooth(0.0, 0.08, p[1])
        d = skull(p) - 0.0125 - 0.0022 * np.sin((p[2] - 0.35 * p[1]) * 210 + 3 * noise(p, 0.05, 2)) - 0.0015 * noise(p, 0.02, 3)
        d = np.maximum(d, low - p[2])
        knot = egg(p, (0.0, -0.121, 1.742), (0.020, 0.014, 0.015)) - 0.002 * noise(p, 0.01, 5)
        return join(d, knot, 0.008)
    parts = [clay("scarf", f, (-0.105, -0.145, 1.71), (0.105, 0.115, 1.86), 0.0024, 7000, "hat", None, 2)]
    tails = []
    for x, l, sw in ((-0.010, 0.120, -0.35), (0.012, 0.150, 0.22)):
        line = [np.array([x + sw * t * l + 0.006 * math.sin(t * 7), -0.126 - 0.022 * math.sin(t * 2.4), 1.738 - t * l]) for t in np.linspace(0, 1, 12)]
        tails.append(tube(line, 0.0065 + 0.018 * np.linspace(0, 1, 12) ** 0.8, 12, 0.13, (0, 1, 0)))
    parts.append(solid("tails", *pile(tails), 0, "hat"))
    return merge("bandana", parts)

def make_sword():
    # a cutlass in its scabbard on the left hip, hilt forward
    at, turn = np.array([-0.205, 0.045, 0.985]), 0.92
    f, dn = np.array([0, math.sin(turn), math.cos(turn)]), None
    down = np.array([-0.10, -math.sin(turn), -math.cos(turn)])
    down /= np.linalg.norm(down)
    bend = np.cross(down, (1, 0, 0)); bend /= np.linalg.norm(bend)
    line = lambda t: at + down * t + bend * (-0.42 * t * t)
    n = 24
    ts = np.linspace(0.0, 0.70, n)
    r = np.full(n, 0.0215); r[-3:] = (0.019, 0.013, 0.004)
    parts = [solid("scabbard", *tube([line(t) for t in ts], r, 14, 0.42, (1, 0, 0)), 0, "leather")]
    metal = [tube([line(t) for t in np.linspace(a, b, 5)], np.array([0.022, 0.0245, 0.0245, 0.0245, 0.022]) * k, 14, 0.50, (1, 0, 0)) for a, b, k in ((0.0, 0.050, 1.0), (0.17, 0.195, 1.0), (0.600, 0.665, 0.92))]
    guard = at - down * 0.006
    metal.append(tube([guard + down * 0.004, guard, guard - down * 0.004], [0.034, 0.040, 0.036], 24, 0.62, (1, 0, 0)))
    grip = [guard - down * t + bend * (0.30 * t * t) for t in np.linspace(0.0, 0.118, 12)]
    end = grip[-1]
    metal.append(tube([end + down * 0.006, end, end - down * 0.012, end - down * 0.017], [0.012, 0.0155, 0.0125, 0.003], 14))
    # the knuckle bow
    side = -bend
    bow = [guard + side * (0.036 + 0.020 * math.sin(math.pi * t)) * (1 - 0.72 * t ** 3) - down * 0.125 * t for t in np.linspace(0, 1, 16)]
    metal.append(tube(bow, [0.0048] * 16, 8))
    parts.append(solid("fittings", *pile(metal), 0, "gold"))
    parts.append(solid("grip", *tube(grip, [0.0125 + 0.0016 * math.cos(i * 2.6) for i in range(12)], 12, 0.8, (1, 0, 0)), 0, "leather", lambda q: np.full((q.shape[1], 3), 0.35)))
    strap = [np.array([-0.150, 0.075, 1.000]), np.array([-0.188, 0.050, 0.975]), line(0.03) + (0.012, 0, 0)]
    strap2 = [np.array([-0.165, -0.030, 1.000]), np.array([-0.196, -0.045, 0.940]), line(0.18) + (0.012, 0, 0)]
    parts.append(solid("straps", *pile([tube(s, [0.011] * 3, 8, 0.25, (1, 0, 0)) for s in (strap, strap2)]), 0, "leather"))
    return merge("sword", parts)


# ---- bones ----

def weigh(ob, how):
    v = verts(ob.data)
    x, y, z = v.T
    w = {b: np.zeros(len(v)) for b in BONES}
    s = {"L": x < 0, "R": x >= 0}
    right = smooth(-0.022, 0.022, x)
    sides = {"L": 1 - right, "R": right}
    if how == "head":
        k = smooth(1.455, 1.535, z)
        w["head"], w["torso"] = k, 1 - k
    elif how == "hat":
        w["head"][:] = 1
    elif how == "hair":
        # what hangs past the neck rests on the back
        k = smooth(1.46, 1.58, z)
        w["head"], w["torso"] = k, 1 - k
    elif how == "hands":
        for a in "LR":
            w["fore." + a] = s[a] * 1.0
    elif how == "hip":
        w["torso"][:] = 1
    elif how == "legs":
        leg = smooth(1.00, 0.86, z)
        knee = smooth(KNEE[2] + 0.05, KNEE[2] - 0.05, z)
        w["torso"] = 1 - leg
        for a in "LR":
            w["thigh." + a] = leg * sides[a] * (1 - knee)
            w["shin." + a] = leg * sides[a] * knee
    else:
        t, off = along_arm(v.T)
        arm = smooth(-0.045, 0.060, t) * smooth(0.135, 0.100, off) * smooth(0.06, 0.13, np.abs(x))
        elbow = smooth(UP - 0.045, UP + 0.045, t)
        rest = 1 - arm
        # the coat's skirts go with the legs, more the lower down
        skirt = smooth(0.96, 0.50, z) * 0.72 * rest
        wide = smooth(-0.13, 0.13, x)
        w["torso"] = rest - skirt
        for a in "LR":
            w["arm." + a] = arm * s[a] * (1 - elbow)
            w["fore." + a] = arm * s[a] * elbow
            w["thigh." + a] = skirt * (wide if a == "R" else 1 - wide)
        if how == "shoulders":
            for a in "LR":
                w["arm." + a] = s[a] * 0.45
            w["torso"] = np.full(len(v), 0.55)
            for a in "LR":
                w["fore." + a][:] = 0; w["thigh." + a][:] = 0
    for b in BONES:
        if w[b].max() > 0.002:
            g = ob.vertex_groups.new(name=b)
            for i in np.nonzero(w[b] > 0.002)[0]:
                g.add([int(i)], float(w[b][i]), "REPLACE")

def skeleton():
    arm = bpy.data.objects.new("bones", bpy.data.armatures.new("bones"))
    bpy.context.collection.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    put = {}
    def bone(n, a, b, parent=None):
        e = arm.data.edit_bones.new(n)
        e.head, e.tail = a, b
        if parent:
            e.parent = put[parent]
        put[n] = e
    bone("torso", (0, 0, 0.95), (0, 0, 1.45))
    bone("head", (0, 0, 1.51), (0, 0, 1.78), "torso")
    for a, s in (("L", -1), ("R", 1)):
        m = np.array([s, 1, 1])
        bone("arm." + a, SH * m, EL * m, "torso")
        bone("fore." + a, EL * m, WR * m, "arm." + a)
        bone("thigh." + a, (s * 0.088, 0, 0.93), KNEE * m)
        bone("shin." + a, KNEE * m, (s * 0.09, 0, 0.06), "thigh." + a)
    bpy.ops.object.mode_set(mode="OBJECT")
    return arm


# ---- surfaces: grain, creases' shadow and colour, baked into pictures ----

GRAIN = {  # (kind, size across a metre, strength of the bump, how much its colour varies)
    "wool": (900, 0.22, 0.16), "linen": (1100, 0.25, 0.12), "leather": (420, 0.34, 0.26), "skin": (900, 0.10, 0.07), "hair": (700, 0.40, 0.45), "scales": (150, 0.55, 0.34), "braid": (520, 0.55, 0.30),
}

def bake(ob, size):
    sc = bpy.context.scene
    for o in bpy.context.selected_objects:
        o.select_set(False)
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=0.004)
    bpy.ops.object.mode_set(mode="OBJECT")
    pics = {k: bpy.data.images.new(f"{ob.name}_{k}", size, size, alpha=False, is_data=(k == "normal")) for k in ("colour", "normal")}
    real = [s.material for s in ob.material_slots]
    for kind in ("colour", "normal"):
        for slot, m in zip(ob.material_slots, real):
            b = m.copy()
            slot.material = b
            t = b.node_tree
            N, L = t.nodes, t.links
            pic = N.new("ShaderNodeTexImage"); pic.image = pics[kind]; N.active = pic
            grain = GRAIN.get(LOOKS[m.name][3])
            co = N.new("ShaderNodeTexCoord")
            bump_from = None
            if grain:
                kind_ = LOOKS[m.name][3]
                n1 = N.new("ShaderNodeTexVoronoi" if kind_ == "scales" else "ShaderNodeTexNoise"); n1.inputs["Scale"].default_value = grain[0]
                if kind_ != "scales":
                    n1.inputs["Detail"].default_value = 2
                if kind_ in ("hair", "braid"):
                    mp = N.new("ShaderNodeMapping"); mp.inputs["Scale"].default_value = (1, 1, 0.07) if kind_ == "hair" else (1, 1, 1)
                    L.new(co.outputs["Object"], mp.inputs[0]); L.new(mp.outputs[0], n1.inputs["Vector"])
                else:
                    L.new(co.outputs["Object"], n1.inputs["Vector"])
                n2 = N.new("ShaderNodeTexNoise"); n2.inputs["Scale"].default_value = 26; n2.inputs["Detail"].default_value = 5
                L.new(co.outputs["Object"], n2.inputs["Vector"])
                bump_from = n1
            if kind == "colour":
                ao = N.new("ShaderNodeAmbientOcclusion"); ao.inputs["Distance"].default_value = 0.075; ao.samples = 8
                paint = N.new("ShaderNodeVertexColor"); paint.layer_name = "paint"
                x = N.new("ShaderNodeMath"); x.operation = "MULTIPLY_ADD"
                L.new(ao.outputs["AO"], x.inputs[0]); x.inputs[1].default_value = 0.72; x.inputs[2].default_value = 0.28
                last = x.outputs[0]
                if grain:
                    for node, k in ((n1, grain[2]), (n2, 0.30)):
                        a = N.new("ShaderNodeMath"); a.operation = "MULTIPLY_ADD"
                        L.new(node.outputs["Fac"] if "Fac" in node.outputs else node.outputs[0], a.inputs[0]); a.inputs[1].default_value = k * 1.6; a.inputs[2].default_value = 1 - k * 0.8
                        mu = N.new("ShaderNodeMath"); mu.operation = "MULTIPLY"
                        L.new(last, mu.inputs[0]); L.new(a.outputs[0], mu.inputs[1]); last = mu.outputs[0]
                mixer = N.new("ShaderNodeVectorMath"); mixer.operation = "SCALE"
                L.new(paint.outputs["Color"], mixer.inputs[0]); L.new(last, mixer.inputs["Scale"])
                half = N.new("ShaderNodeVectorMath"); half.operation = "SCALE"; half.inputs["Scale"].default_value = 0.80
                L.new(mixer.outputs[0], half.inputs[0])
                em = N.new("ShaderNodeEmission"); L.new(half.outputs[0], em.inputs["Color"])
                out = next(o for o in N if o.type == "OUTPUT_MATERIAL")
                L.new(em.outputs[0], out.inputs["Surface"])
            elif bump_from:
                bu = N.new("ShaderNodeBump"); bu.inputs["Strength"].default_value = grain[1]; bu.inputs["Distance"].default_value = 0.0012
                L.new(bump_from.outputs[0], bu.inputs["Height"])
                L.new(bu.outputs[0], N["Principled BSDF"].inputs["Normal"])
        sc.cycles.samples = 6 if kind == "colour" else 1
        bpy.ops.object.bake(type="EMIT" if kind == "colour" else "NORMAL", margin=6)
        for slot, m in zip(ob.material_slots, real):
            old = slot.material
            slot.material = m
            bpy.data.materials.remove(old)
    # no empty space between the pieces of a picture: it takes the nearest colour, or far-off simpler copies show dark cracks
    for kind, pic in pics.items():
        px = np.empty(size * size * 4, np.float32)
        pic.pixels.foreach_get(px)
        px = px.reshape(size, size, 4)
        empty = px[..., :3].max(2) < 0.004
        near = ndimage.distance_transform_edt(empty, return_distances=False, return_indices=True)
        px = px[near[0], near[1]]
        pic.pixels.foreach_set(px.ravel())
        pic.update()
        pic.pack()
    # each piece keeps its own copy of its materials, with its own pictures
    for slot, m in zip(ob.material_slots, real):
        b = m.copy(); b.name = f"{ob.name}:{m.name}"
        slot.material = b
        N, L = b.node_tree.nodes, b.node_tree.links
        p = N["Principled BSDF"]
        a = N.new("ShaderNodeTexImage"); a.image = pics["colour"]
        x = N.new("ShaderNodeMix"); x.data_type = "RGBA"; x.blend_type = "MULTIPLY"; x.inputs[0].default_value = 1
        x.inputs[7].default_value = p.inputs["Base Color"].default_value
        L.new(a.outputs[0], x.inputs[6]); L.new(x.outputs[2], p.inputs["Base Color"])
        c = N.new("ShaderNodeTexImage"); c.image = pics["normal"]
        nm = N.new("ShaderNodeNormalMap"); L.new(c.outputs[0], nm.inputs["Color"]); L.new(nm.outputs[0], p.inputs["Normal"])


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    pieces = [
        ("head", make_head, "head", 2048), ("hair_long", lambda: make_hair("hair_long", 1.470, False), "hair", 1024), ("hair_tied", lambda: make_hair("hair_tied", 1.5, True), "hair", 1024), ("beard", make_beard, "hat", 512),
        ("hands", make_hands, "hands", 1024), ("legs", make_legs, "legs", 2048), ("coat", make_coat, "coat", 2048), ("shirt", make_shirt, "coat", 1024), ("epaulettes", make_epaulettes, "shoulders", 512),
        ("tricorn", make_tricorn, "hat", 1024), ("plume", make_plume, "hat", 256), ("cap", make_cap, "hat", 512), ("bandana", make_bandana, "hat", 512), ("sword", make_sword, "hip", 512),
    ]
    import time
    obs = []
    for name, make, how, size in pieces:
        t = time.time()
        o = make()
        o.name = name
        if how in ("head", "hair", "hat"):
            v = verts(o.data)
            # (the neck's foot stays put in the collar)
            v[:, 2] -= DROP * smooth(1.44, 1.56, v[:, 2])
            o.data.vertices.foreach_set("co", v.ravel().astype(np.float32))
        weigh(o, how)
        obs.append((o, size))
        print(f"{name}: {len(o.data.polygons)} triangles, {time.time() - t:.0f} s", flush=True)
    for o, size in obs:
        t = time.time()
        for k, _ in obs:
            k.hide_render = k is not o
        bake(o, size // (4 if QUICK else 1))
        print(f"  {o.name} painted, {time.time() - t:.0f} s", flush=True)
    bones = skeleton()
    for o, _ in obs:
        o.hide_render = False
        o.parent = bones
        o.modifiers.new("bones", "ARMATURE").object = bones
    bpy.ops.file.pack_all()
    out = os.environ.get("OUT", HERE)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, "people.blend"), compress=True)
    bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, "../game/data/people.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=92, export_skins=True, export_animations=False, export_vertex_color="NONE", export_rest_position_armature=True)

if __name__ == "__main__":
    main()
