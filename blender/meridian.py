"""The Meridian, a ship so big she's an isle (Jacob, Jan 1, 2027: "a super tech island", "make the tech island a movable ship, but like so big it's
basically an island"). One unit here's a hundred metres; her bow's +y and the sea's at 0. The hull, the spire, the ring that turns round it,
two sorts of tower, a dome, an engine and its fan, and a dish each on their own (`game/src/meridian.rs` puts them together). Our own design.

    python3 meridian.py [--quick] [hull ...] [--join]      writes ../game/data/meridian.glb and meridian_low.glb
"""
from desert import *
from sands import ring, grainy
import time

LOOKS.update({
    "shell": ((0.66, 0.69, 0.72), 0.32, 0.10, None), "plate": ((0.11, 0.13, 0.16), 0.45, 0.5, None), "teal": ((0.03, 0.30, 0.34), 0.35, 0.2, None), "copper": ((0.62, 0.28, 0.13), 0.35, 0.6, None),
    "pane": ((0.05, 0.14, 0.19), 0.06, 0.0, None), "light": ((0.45, 0.95, 1.0), 0.4, 0.0, None), "amber": ((1.0, 0.62, 0.22), 0.4, 0.0, None),
})
DECK = 0.26
def half(y):
    """Half her width at the deck, by how far along she is."""
    t = np.clip((y + 0.55) / 3.15, 0, 1.2); s = np.clip((-y - 0.55) / 2.05, 0, 1.2)
    return 0.94 * np.where(y > -0.55, np.maximum(1 - t ** 2.3, 0.0), 1 - 0.16 * s ** 2.2)
def level(x, y):
    """How high the deck is: the main deck, and two terraces up the middle with a ramp at each end of each."""
    def tier(w, a, b, h, r): return h * np.clip(np.minimum((w - np.abs(x)) / 0.004, np.minimum((y - a) / r, (b - y) / r)), 0, 1)
    return DECK + tier(0.52, -1.16, 1.20, 0.08, 0.26) + tier(0.34, -0.66, 0.72, 0.08, 0.26)

def seams(p, a, b, w=0.010):
    """Lines between her plates."""
    u, v = p[1] / a, p[2] / b; k = np.floor(v)
    return np.minimum(np.abs((v % 1) - 0.5) * -b + 0.5 * b, (0.5 - np.abs(((u + 0.5 * (k % 2)) % 1) - 0.5)) * a)

def hull():
    def f(p):
        x, y, z = np.abs(p[0]), p[1], p[2]
        t = np.clip((z + 0.24) / (DECK + 0.24), 0, 1)
        w = half(y + 0.10 * (1 - t)) * (0.66 + 0.34 * t ** 0.55)
        top = level(p[0], y)
        d = np.maximum(np.maximum((x - w) * 0.8, -0.24 - z), np.maximum(z - DECK, np.abs(y) - 2.6))
        d = np.minimum(d, np.maximum(np.maximum(x - np.minimum(0.53, w - 0.06), z - top), np.maximum(DECK - 0.03 - z, np.maximum(-1.20 - y, y - 1.24))))
        # a step in under the deck's lip, all round; and a belt of intakes
        d = np.maximum(d, -np.maximum(np.maximum(np.abs(z - 0.175) - 0.020, w - 0.030 - x), -2.58 - y))
        d = d + 0.007 * smooth(0.006, 0.002, seams(p, 0.22, 0.085)) * (z < DECK - 0.01)
        slot = np.maximum(np.maximum(np.abs(((y * 5) % 1) - 0.5) * 0.2 - 0.045, np.abs(z - 0.075) - 0.022), w - 0.035 - x); d = np.where(y < 1.5, np.maximum(d, -slot), d)
        # the harbour inside her: open at the stern, high enough for a galleon's masts to come down in
        bay = np.maximum(np.maximum(x - np.where(z > 0.022, 0.334, 0.215), -2.9 - y), np.maximum(y + 1.49, z - 0.215)); d = np.maximum(d, -np.maximum(bay, -0.30 - z))
        d = np.minimum(d, np.maximum(np.maximum(0.215 - x, x - 0.33), np.maximum(z - 0.018, np.maximum(-2.50 - y, np.maximum(y + 1.48, -0.24 - z)))))
        arch = np.maximum(np.maximum(np.abs(np.hypot(x / 1.60, np.maximum(z, 0)) - 0.222) - 0.016, np.abs(y + 2.56) - 0.05), -z - 0.1); d = np.minimum(d, arch)
        # a keel of glass along her forefoot
        return d - 0.0012 * noise(p, 0.05, 3)
    def paint(q):
        x, y, z = np.abs(q[0]), q[1], q[2]; c = np.ones((q.shape[1], 3)) * (0.98 + 0.05 * noise(q, 0.3, 4))[:, None]
        c = np.where((z < 0.055)[:, None], A((0.10, 0.34, 0.40)), c); c = np.where(((z > 0.155) & (z < 0.195))[:, None], A((0.16, 0.18, 0.22)), c)
        c = np.where(((x < 0.33) & (y < -1.45) & (z < 0.22))[:, None], A((0.34, 0.38, 0.43)), c)
        top = z > DECK - 0.006
        pave = np.abs(np.sin(q[0] * 62)) * np.abs(np.sin(y * 62)); c = np.where(top[:, None], A((0.66, 0.70, 0.73)) * (1 - 0.18 * smooth(0.14, 0.03, pave))[:, None], c)
        lane = smooth(0.045, 0.036, np.abs(q[0])) * (np.abs(y) < 2.2); c = np.where((top & (lane > 0.5))[:, None], A((0.20, 0.40, 0.44)), c)
        return c
    v = [clay("h", f, (-1.0, -2.66, -0.27), (1.0, 2.64, 0.46), 0.0165, 30000, "shell", paint, 0)]
    # the lights: a line round under her lip, one round each terrace, and the harbour's
    L = []
    ys = np.concatenate([np.linspace(-2.55, 2.0, 40), np.linspace(2.05, 2.585, 18)])
    for s in (-1, 1): L.append(tube([(s * (float(half(y)) - 0.020), y, 0.175) for y in ys], [0.0075] * len(ys), 5))
    for w, a, b, z in ((0.522, -1.0, 1.02, DECK + 0.05), (0.342, -0.50, 0.55, DECK + 0.13)):
        for s in (-1, 1): L.append(tube([(s * w, a, z), (s * w, b, z)], [0.006, 0.006], 5))
    for s in (-1, 1): L.append(tube([(s * 0.330, y, 0.13) for y in (-2.52, -1.52)], [0.007] * 2, 5))
    L.append(tube([(1.60 * 0.222 * math.cos(a), -2.615, 0.222 * math.sin(a)) for a in np.linspace(0.05, math.pi - 0.05, 24)], [0.008] * 24, 5))
    return merge("hull", v + [solid("l", *pile(L), 0, "light")])

def spire():
    """130 m of it: three blades that wind round a core of light, a gallery two thirds of the way up, a needle on top."""
    def f(p):
        z = p[2]; r, a = np.hypot(p[0], p[1]), np.arctan2(p[1], p[0]); t = np.clip(z / 1.12, 0, 1)
        w = 0.165 * (1 - t) ** 0.72 + 0.030; b = np.abs(np.cos(1.5 * (a + 1.5 * t)))
        d = (r - w * (0.52 + 0.62 * b ** 3)) * 0.7; d = np.maximum(d, np.maximum(-z, z - 1.12))
        d = np.minimum(d, np.maximum((r - 0.24 + 0.5 * z) * 0.8, np.maximum(-z, z - 0.12)))
        g = np.maximum(r - 0.125 - 0.02 * np.cos(a * 12), np.abs(z - 0.745) - 0.022); g = np.minimum(g, np.maximum(r - (0.125 - 1.1 * (0.73 - z)), np.maximum(0.66 - z, z - 0.73))); d = np.minimum(d, g)
        return d + 0.004 * smooth(0.006, 0.002, np.abs((z * 14) % 1 - 0.5) / 14) * (z < 0.64)
    o = [clay("s", f, (-0.27, -0.27, -0.01), (0.27, 0.27, 1.16), 0.0068, 16000, "shell", lambda q: np.ones((q.shape[1], 3)) * np.where(np.abs(q[2] - 0.745) < 0.024, 0.35, 1.0)[:, None] * (1 + 0.05 * noise(q, 0.1, 5))[:, None], 1)]
    lit = [tube([(0, 0, 1.10), (0, 0, 1.18), (0, 0, 1.42)], [0.012, 0.010, 0.002], 8), ring((0, 0, 0.772), 0.118, 0.006, "z", 40, 5), ring((0, 0, 0.718), 0.120, 0.005, "z", 40, 5)]
    for k in range(3):
        L = []
        for z in np.linspace(0.14, 1.06, 30):
            t = z / 1.12; a = k * TAU / 3 + math.pi / 3 - 1.5 * t; w = 0.165 * (1 - t) ** 0.72 + 0.030; L.append((math.cos(a) * w * 0.56, math.sin(a) * w * 0.56, z))
        lit.append(tube(L, [0.011 * (1 - 0.6 * i / 29) for i in range(30)], 6))
    return merge("spire", o + [solid("l", *pile(lit), 0, "light")])

def halo():
    """The ring that turns about the spire, touching nothing: 1 in radius."""
    def f(p):
        r, a, z = np.hypot(p[0], p[1]), np.arctan2(p[1], p[0]), p[2]; n = ((a / TAU * 12) % 1) - 0.5
        d = np.maximum(np.maximum(np.abs(r - 1.0) - 0.075 - 0.018 * (np.abs(n) < 0.20), np.abs(z) - 0.045 - 0.022 * (np.abs(n) < 0.20)), 0.02 - (0.5 - np.abs(n)) * TAU / 12)
        d = np.maximum(d, (np.abs(r - 1.0) + np.abs(z)) * 0.8 - 0.088)
        return np.minimum(d, np.maximum(np.abs(r - 0.985) - 0.028, np.abs(z) - 0.018))
    lit = [ring((0, 0, s * 0.030), 0.918, 0.010, "z", 96, 5) for s in (-1, 1)]
    return merge("halo", [clay("r", f, (-1.12, -1.12, -0.09), (1.12, 1.12, 0.09), 0.0125, 12000, "shell", lambda q: np.ones((q.shape[1], 3)) * np.where(np.abs((((np.arctan2(q[1], q[0]) / TAU * 12) % 1) - 0.5)) < 0.20, 1.0, 0.55)[:, None], 0), solid("l", *pile(lit), 0, "light")])

def panes(rows, cols, at, much, seed):
    """Windows, a quad each: at(col, row, u, v) gives a corner. Returns the dark ones and the lit ones."""
    r = np.random.default_rng(seed); out = ([[], []], [[], []])
    for i in range(rows):
        for k in range(cols):
            v, t = out[int(r.random() < much)]; n = len(v)
            v += [at(k, i, 0.08, 0.16), at(k, i, 0.92, 0.16), at(k, i, 0.92, 0.86), at(k, i, 0.08, 0.86)]; t += [(n, n + 1, n + 2), (n, n + 2, n + 3)]
    return [(A(v, float), A(t)) for v, t in out]

def tower():
    """A tower 1 tall and 0.15 thick: glass between winding ribs, its top cut on a slant, a garden on it."""
    wide = lambda z: 0.146 * (1 - 0.25 * np.clip(z, 0, 1) ** 1.6)
    def f(p):
        z = p[2]; r = np.hypot(p[0], p[1]); w = wide(z)
        d = np.maximum(r - w, np.maximum(-z, z - 0.93 - 0.55 * p[0])); return np.maximum(d, -np.maximum(r - w + 0.014, 0.915 + 0.55 * p[0] - z))
    def at(k, i, u, v):
        z = 0.065 + (i + v) * 0.031; a = (k + u) / 32 * TAU - z * 0.9 * TAU / 16; w = float(wide(z)) + 0.0012
        x = w * math.cos(a); z = min(z, 0.90 + 0.55 * x); return (x, w * math.sin(a), z)
    dark, lit = panes(30, 32, at, 0.34, 7); bars = []
    for k in range(16):
        L = []
        for z in np.linspace(0.0, 1.06, 24):
            a = k / 16 * TAU - z * 0.9 * TAU / 16; w = float(wide(z)) + 0.002; x = w * math.cos(a)
            if z > 0.95 + 0.55 * x: break
            L.append((x, w * math.sin(a), z))
        bars.append(tube(L, [0.0065] * len(L), 5))
    bars += [ring((0, 0, z), float(wide(z)) + 0.003, 0.006, "z", 40, 5) for z in (0.055, 0.36, 0.66)]
    lid = [(w * math.cos(a), w * math.sin(a), 0.918 + 0.55 * w * math.cos(a)) for w, a in [(0.0, 0.0)] + [(0.098, k / 24 * TAU) for k in range(24)]]
    return merge("tower", [clay("t", f, (-0.17, -0.17, -0.005), (0.17, 0.17, 1.04), 0.0062, 4200, "shell", None, 0), solid("g", *dark, 0, "pane", None, 0, False), solid("a", *lit, 0, "amber", None, 0, False), solid("b", *pile(bars), 0, "shell"), solid("n", A(lid), A([(0, 1 + k, 1 + (k + 1) % 24) for k in range(24)]), 0, "green", lambda q: (1.2 + 0.5 * noise(q, 0.03, 6))[:, None] * np.ones(3))])

def block():
    """A lower house: three drums of it, one on another and each to one side, a garden on every roof. 0.36 tall."""
    drums = [((0, 0), 0.00, 0.13, 0.165), ((0.03, 0.02), 0.13, 0.25, 0.125), ((-0.015, 0.035), 0.25, 0.36, 0.080)]; o = []; D, L, G = [], [], []
    for n, ((x, y), a, b, r) in enumerate(drums):
        o.append(tube([(x, y, z) for z in (a - 0.004, a + 0.004, a + 0.006, b - 0.012, b - 0.010, b + 0.014, b + 0.014, b)], [r + 0.004, r + 0.004, r - 0.006, r - 0.006, r + 0.006, r + 0.006, r - 0.006, r - 0.006], 44))
        cols = int(r * 190); rows = 3
        def at(k, i, u, v, x=x, y=y, a=a, b=b, r=r, cols=cols): t = (k + u) / cols * TAU; z = a + 0.010 + (i + v) * (b - a - 0.026) / 3; return (x + (r - 0.0045) * math.cos(t), y + (r - 0.0045) * math.sin(t), z)
        d, l = panes(rows, cols, at, 0.40, 11 + n); D.append(d); L.append(l)
        k = 30; v = [(x, y, b + 0.004)] + [(x + (r - 0.007) * math.cos(i / k * TAU), y + (r - 0.007) * math.sin(i / k * TAU), b + 0.002) for i in range(k)]; G.append((A(v), A([(0, 1 + i, 1 + (i + 1) % k) for i in range(k)])))
        rr = np.random.default_rng(n)
        for i in range(9): t, w = rr.uniform(0, TAU), (r - 0.03) * rr.uniform(0.55, 1); c = (x + w * math.cos(t), y + w * math.sin(t)); s_ = rr.uniform(0.010, 0.017); G.append(tube([(*c, b - 0.002), (*c, b + s_ * 0.8), (*c, b + s_ * 1.7), (*c, b + s_ * 2.2)], [s_ * 0.5, s_, s_ * 0.8, 0.0005], 7))
    return merge("block", [solid("b", *pile(o), 0, "shell"), solid("g", *pile(D), 0, "pane", None, 0, False), solid("a", *pile(L), 0, "amber", None, 0, False), solid("n", *pile(G), 0, "green", lambda q: (1.1 + 0.6 * noise(q, 0.03, 6))[:, None] * np.ones(3))])

def nacelle():
    """An engine, 1 long, its mouth to +y: the fan goes in it."""
    def f(p):
        y = p[1]; r, a = np.hypot(p[0], p[2]), np.arctan2(p[2], p[0]); w = curve([(-0.5, 0.17), (-0.25, 0.27), (0.15, 0.31), (0.40, 0.30), (0.50, 0.265)], y)[0]
        d = np.maximum(np.abs(r - w + 0.03) - 0.030, np.abs(y) - 0.5); d = d + 0.008 * smooth(0.02, 0.008, np.abs(((a / TAU * 10) % 1) - 0.5) * 0.2) * (r > w - 0.02)
        core = np.maximum(r - curve([(-0.5, 0.06), (-0.1, 0.11), (0.30, 0.10), (0.44, 0.02)], y)[0], np.abs(y) - 0.45); d = np.minimum(d, core)
        v = np.maximum(np.abs(((a / TAU * 5) % 1) - 0.5) * TAU / 5 * r - 0.012, np.maximum(r - w + 0.02, np.abs(y + 0.15) - 0.16)); return np.minimum(d, v)
    return merge("nacelle", [clay("n", f, (-0.34, -0.53, -0.34), (0.34, 0.53, 0.34), 0.0088, 10000, "shell", lambda q: np.where((np.hypot(q[0], q[2]) < 0.235)[:, None], A((0.26, 0.30, 0.35)), np.where((np.abs(q[1] - 0.30) < 0.05)[:, None], A((0.06, 0.48, 0.54)), A((1.0, 1.0, 1.0)))), 0), solid("l", *ring((0, -0.47, 0), 0.155, 0.018, "y", 40, 6), 0, "light")])

def fan():
    b = []
    for k in range(11):
        a = k / 11 * TAU; u = A((math.cos(a), 0, math.sin(a))); s = A((-math.sin(a), 0, math.cos(a)))
        b.append(grid_(lambda i, j: u * (0.09 + 0.17 * i) + s * (j - 0.5) * (0.07 + 0.05 * i) * 0.9 + A((0, 1, 0)) * (j - 0.5) * 0.10))
    return merge("fan", [solid("f", *pile(b), 0, "plate"), solid("h", *tube([(0, -0.03, 0), (0, 0.05, 0), (0, 0.13, 0)], [0.10, 0.095, 0.01], 18), 0, "copper")])
def grid_(f):
    v, t = [], []
    for i in range(5):
        for j in range(4): v.append(f(i / 4, j / 3))
    for i in range(4):
        for j in range(3): a, b, c, d = i * 4 + j, i * 4 + 4 + j, i * 4 + 5 + j, i * 4 + 1 + j; t += [(a, b, c), (a, c, d), (a, c, b), (a, d, c)]
    return A(v), A(t)

def dish():
    """A listening dish 1 across on a turning arm."""
    f = lambda p: np.maximum(np.abs(p[2] - 0.62 - 0.9 * (p[0] ** 2 + p[1] ** 2)) * 0.7 - 0.012, np.hypot(p[0], p[1]) - 0.5)
    o = [clay("d", f, (-0.53, -0.53, 0.58), (0.53, 0.53, 0.90), 0.014, 3600, "shell", lambda q: np.ones((q.shape[1], 3)) * (1 - 0.25 * smooth(0.02, 0.01, np.abs((np.hypot(q[0], q[1]) * 7) % 1 - 0.5) / 7))[:, None], 1)]
    bar = [tube([(math.cos(a) * 0.40, math.sin(a) * 0.40, 0.77), (0, 0, 1.02)], [0.010, 0.010], 5) for a in (0.5, 2.6, 4.7)] + [tube([(0, 0, z) for z in (0.0, 0.06, 0.10, 0.40, 0.44, 0.60)], [0.20, 0.20, 0.10, 0.08, 0.12, 0.10], 18)]
    return merge("dish", o + [solid("b", *pile(bar), 0, "plate"), solid("l", *tube([(0, 0, 0.98), (0, 0, 1.02), (0, 0, 1.08)], [0.012, 0.035, 0.004], 9), 0, "amber")])

TODO = [(hull, "hull", 2048, 8000), (spire, "spire", 1024, 2400), (halo, "halo", 1024, 1900), (tower, "tower", 1024, 2400), (block, "block", 1024, 2100), (nacelle, "nacelle", 512, 1300), (fan, "fan", 256, 400), (dish, "dish", 256, 620)]
if __name__ == "__main__":
    QUICK = "--quick" in sys.argv; parts = "/tmp/mer_parts"; os.makedirs(parts, exist_ok=True); only = [a for a in sys.argv[1:] if not a.startswith("-")]
    for make, name, size, low in TODO:
        if only and name not in only: continue
        t = time.time(); ship.start(); o = make(); n = count(o); bake(o, size // (4 if QUICK else 1)); o.name = o.data.name = name + "_near"
        b = thinned(o, name + "_far", low); print(name, n, count(b), f"{time.time() - t:.0f} s", flush=True)
        bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(parts, name + ".blend"), compress=True)
    if not QUICK and (not only or "--join" in sys.argv):
        for low in (False, True):
            ship.start()
            for _, name, _, _ in TODO:
                with bpy.data.libraries.load(os.path.join(parts, name + ".blend")) as (src, dst): dst.objects = [name + "_far"] if low else [name + "_near", name + "_far"]
                for o in dst.objects: bpy.context.collection.objects.link(o)
            if low:
                for i in bpy.data.images:
                    if i.size[0] > 256: i.scale(i.size[0] // 2, i.size[1] // 2); i.pack()
            ship.export("meridian_low" if low else "meridian")
