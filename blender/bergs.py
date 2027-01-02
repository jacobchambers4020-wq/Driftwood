"""Icebergs for the North Sea (Jacob, Jan 2, 2027: "Go ahead and add more ice in that ocean"): a peaked one, a flat-topped one with an arch worn through
it, and a broken castle of one; 1 unit from the water to the top, more of it under. Written with the floes (from frost.py) to bergs.glb.

    python3 blender/bergs.py
"""
from frost import *
import time

def cliffs(seed, sides, r, lean, top, p, at=(0, 0)):
    """A block of ice: flat faces all round, leaning in `lean` for every unit up."""
    g = np.random.default_rng(seed); x, y, z = p[0] - at[0], p[1] - at[1], p[2]; d = np.full(x.shape, -9.0)
    for k in range(sides):
        a = k / sides * TAU + g.uniform(-0.25, 0.25); q = g.uniform(0.78, 1.0) * r; s = lean * g.uniform(0.5, 1.5)
        d = np.maximum(d, x * math.cos(a) + y * math.sin(a) + np.maximum(z, -0.1) * s - q)
    a = g.uniform(0, TAU); tilt = g.uniform(0.05, 0.25)
    return np.maximum(d, z - top + tilt * (x * math.cos(a) + y * math.sin(a)))
def worn(d, p, seed):
    """What the sea and the sun do: fluted faces, beds of old snow, a notch at the waterline, a flare under it."""
    flute = np.abs(noise(p, 0.11, seed, (1, 1, 0.16))); beds = np.abs(((p[2] * 13 + 0.9 * noise(p, 0.6, seed + 1)) % 1) - 0.5)
    d = d + 0.030 * flute + 0.010 * smooth(0.10, 0.02, beds) + 0.035 * noise(p, 0.35, seed + 2) + 0.012 * noise(p, 0.06, seed + 3)
    return np.maximum(d + 0.050 * np.exp(-((p[2] - 0.035) / 0.035) ** 2) - 0.10 * smooth(0.02, -0.12, p[2]), -0.34 - p[2])
def ice_(seed):
    # (pale blue, bluer toward the water and down in its cracks; a green foot where the sea's been at it)
    return lambda q: (A((0.86, 1.20, 1.34))[None, :] * (0.78 + 0.42 * smooth(0.0, 0.7, q[2]) + 0.25 * noise(q, 0.16, seed))[:, None]) * (1 - 0.45 * smooth(0.07, -0.02, q[2]))[:, None] * np.where((np.abs(((q[2] * 13 + 0.9 * noise(q, 0.6, seed + 1)) % 1) - 0.5) < 0.05)[:, None], A((0.62, 0.90, 1.06)), 1.0)
def berg_(name, f, lo, hi, seed, lie): return merge(name, [clay("b", f, lo, hi, 0.0175, 15000, "pack", snowed(f, ice_(seed), lie, seed + 6, A((1.46, 1.52, 1.56))), 0)])

def berg():
    def f(p):
        d = np.minimum(cliffs(3, 7, 0.62, 0.62, 1.0, p, (-0.12, 0.05)), cliffs(5, 6, 0.46, 0.66, 0.70, p, (0.48, -0.16)))
        d = np.minimum(d, cliffs(8, 8, 0.95, 0.9, 0.20, p)); return worn(np.minimum(d, cliffs(11, 5, 0.34, 0.5, 0.52, p, (-0.55, -0.35))), p, 100)
    return berg_("berg", f, (-1.25, -1.25, -0.36), (1.25, 1.25, 1.12), 100, 0.58)
def berg2():
    def f(p):
        d = np.minimum(cliffs(21, 9, 1.05, 0.05, 0.42, p, (-0.25, 0)), cliffs(22, 6, 0.36, 0.20, 1.0, p, (1.02, 0.10)))
        d = np.minimum(d, np.maximum(np.maximum(np.abs(p[1] - 0.06) - 0.20 + 0.15 * p[2], p[2] - 0.50 - 0.16 * p[0]), np.abs(p[0] - 0.62) - 0.5))
        d = np.maximum(d, 0.165 - np.hypot(p[0] - 0.74, np.maximum(p[2] - 0.12, 0) * 0.8))
        return worn(d, p, 120)
    return berg_("berg2", f, (-1.55, -1.25, -0.36), (1.55, 1.25, 1.14), 120, 0.50)
def berg3():
    def f(p):
        d = cliffs(31, 8, 0.90, 0.35, 0.26, p)
        for k, (x, y, r, h) in enumerate(((-0.42, 0.25, 0.27, 0.86), (0.05, 0.38, 0.24, 1.0), (0.46, 0.05, 0.26, 0.66), (0.05, -0.42, 0.20, 0.50), (-0.5, -0.25, 0.20, 0.60))): d = np.minimum(d, cliffs(40 + k, 5, r, 0.16, h, p, (x, y)))
        return worn(d, p, 140)
    return berg_("berg3", f, (-1.2, -1.2, -0.36), (1.2, 1.2, 1.12), 140, 0.52)

if __name__ == "__main__":
    parts = "/tmp/berg_parts"; os.makedirs(parts, exist_ok=True)
    for make, name in ((berg, "berg"), (berg2, "berg2"), (berg3, "berg3"), (floe, "floe"), (floe2, "floe2")):
        t = time.time(); ship.start(); o = make(); bake(o, 1024 if name[0] == "b" else 512); o.name = o.data.name = name + "_near"; n = count(o)
        b = thinned(o, name + "_far", 1900 if name[0] == "b" else 190); print(name, n, count(b), f"{time.time() - t:.0f} s", flush=True)
        bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(parts, name + ".blend"), compress=True)
    for low in (False, True):
        ship.start()
        for name in ("berg", "berg2", "berg3", "floe", "floe2"):
            with bpy.data.libraries.load(os.path.join(parts, name + ".blend")) as (src, dst): dst.objects = [name + "_far"] if low else [name + "_near", name + "_far"]
            for o in dst.objects: bpy.context.collection.objects.link(o)
        if low:
            for i in bpy.data.images:
                if i.size[0] > 256: i.scale(i.size[0] // 2, i.size[1] // 2); i.pack()
        ship.export("bergs_low" if low else "bergs")
