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

def side(y, z):
    """How far out her side is, `z` up it."""
    t = np.clip((z + 0.24) / (DECK + 0.24), 0, 1); return float(half(y + 0.10 * (1 - t)) * (0.66 + 0.34 * t ** 0.55))
def box(c, size, yaw=0.0, lean=0.0):
    x, y, z = A(size) / 2; v = A([(i * x, j * y, k * z) for i in (-1, 1) for j in (-1, 1) for k in (-1, 1)])
    v = v @ A([(math.cos(lean), 0, -math.sin(lean)), (0, 1, 0), (math.sin(lean), 0, math.cos(lean))]) @ A([(math.cos(yaw), math.sin(yaw), 0), (-math.sin(yaw), math.cos(yaw), 0), (0, 0, 1)])
    return v + A(c), A([(0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1), (2, 3, 7), (2, 7, 6), (0, 2, 6), (0, 6, 4), (1, 5, 7), (1, 7, 3)])
def quad(a, b, c, d): return A([a, b, c, d]), A([(0, 1, 2), (0, 2, 3), (0, 2, 1), (0, 3, 2)])

RAIL = (0.57, -1.28, 0.98, 0.47, 0.16)      # half how wide the tram's loop is, where it turns, how high, how round its corners are
def loop(n=150):
    """The tram's line, a rounded oblong; the game has the same."""
    w, a, b, z, r = RAIL; o = []
    for cx, cy, t0 in ((w - r, b - r, 0.0), (-w + r, b - r, 0.25), (-w + r, a + r, 0.5), (w - r, a + r, 0.75)): o += [(cx + r * math.cos((t0 + k / 32) * TAU), cy + r * math.sin((t0 + k / 32) * TAU), z) for k in range(9)]
    return o + [o[0]]
PILLARS = [(s * 0.57, y) for s in (-1, 1) for y in (-1.10, -0.72, -0.32, 0.09, 0.49, 0.80)] + [(s * 0.22, 0.98) for s in (-1, 1)] + [(s * 0.14, -1.28) for s in (-1, 1)]

def works():
    """What's built onto her: the tram's line on its pillars, bridges from tower to tower and to the spire, masts, and all down her sides the
    pipes, fins, hatches, ports and boats a ship her size would have."""
    shell, plate, teal, copper, light, amber, pane = [], [], [], [], [], [], []
    L = loop(); up = lambda d: [(x, y, z + d) for x, y, z in L]
    shell.append(tube(up(0), [0.0085] * len(L), 8, ends=False)); teal.append(tube(up(0.008), [0.0040] * len(L), 6, ends=False)); light.append(tube(up(-0.0095), [0.0022] * len(L), 4, ends=False))
    for x, y in PILLARS:
        z0 = float(level(x, y)) - 0.01; shell.append(tube([(x, y, z) for z in (z0, z0 + 0.012, z0 + 0.03, RAIL[3] - 0.05, RAIL[3] - 0.015, RAIL[3] - 0.004)], [0.016, 0.015, 0.0065, 0.0055, 0.011, 0.015], 12)); light.append(ring((x, y, z0 + 0.045), 0.0072, 0.0014, "z", 14, 4))
    for s in (-1, 1):       # two stops, glass over them
        y = -0.32; x = s * 0.535; plate.append(box((x, y, 0.462), (0.030, 0.20, 0.006))); pane += [quad((s * 0.515, y - 0.10, 0.52), (s * 0.515, y + 0.10, 0.52), (s * 0.590, y + 0.10, 0.535), (s * 0.590, y - 0.10, 0.535))]
        for k in (-0.09, 0, 0.09): shell.append(tube([(s * 0.522, y + k, 0.465), (s * 0.516, y + k, 0.515), (s * 0.590, y + k, 0.533)], [0.003] * 3, 6))
    # bridges: glass barrels with ribs, tower to tower along each side, and in to the spire
    def bridge(a, b, r=0.022, sag=0.012):
        a, b = A(a), A(b); n = max(int(np.linalg.norm(b - a) / 0.024), 6); P = [a + (b - a) * t + A((0, 0, 1)) * sag * 4 * t * (1 - t) for t in np.linspace(0, 1, n + 1)]
        pane.append(tube(P, [r] * len(P), 14)); d = (b - a) / np.linalg.norm(b - a); q = np.cross(d, (0, 0, 1)); q /= np.linalg.norm(q); u = np.cross(q, d)
        for p in P: shell.append(tube([p + (q * math.cos(t) + u * math.sin(t)) * (r + 0.001) for t in np.linspace(0, TAU, 15)], [0.0022] * 15, 5, ends=False))
        for k in (0.9, math.pi - 0.9, -math.pi / 2): shell.append(tube([p + (q * math.cos(k) + u * math.sin(k)) * (r + 0.001) for p in P], [0.0030 if k > 0 else 0.0062] * len(P), 6))
        light.append(tube([p - u * (r + 0.006) for p in P], [0.0020] * len(P), 4))
    T = (-0.62, -0.20, 0.24, 0.68)
    for s in (-1, 1):
        for (y0, y1), zs in zip(zip(T, T[1:]), ((0.56, 0.72), (0.62, 0.84), (0.54, 0.70))):
            r_ = lambda y, z: (lambda h: h * 0.146 * (1 - 0.25 * min((z - 0.34) / h, 1) ** 1.6) - 0.006)({-0.62: 0.54, -0.20: 0.76, 0.24: 0.84, 0.68: 0.62}[y])
            for z in zs: bridge((s * 0.432, y0 + r_(y0, z), z), (s * 0.432, y1 - r_(y1, z), z))
        bridge((s * 0.32, -0.18, 0.66), (s * 0.085, 0.00, 0.69), 0.019); bridge((s * 0.32, 0.22, 0.78), (s * 0.075, 0.06, 0.80), 0.019)
    # down her sides
    for s in (-1, 1):
        for z, r in ((0.135, 0.0085), (0.113, 0.0055)):
            P = [(s * (side(y, z) + 0.008), y, z) for y in np.linspace(-2.45, 1.75, 70)]; (copper if r > 0.006 else plate).append(tube(P, [r] * 70, 8))
        for y in np.linspace(-2.40, 1.70, 42): shell.append(box((s * (side(y, 0.125) + 0.008), y, 0.125), (0.030, 0.014, 0.050)))
        for y in np.arange(-2.44, 2.10, 0.052):                       # ports, lit and not
            for z in (0.212, 0.030):
                if z < 0.1 and y > 1.6 : continue
                k = int(y * 1000) * 7 + int(z * 999); x = s * (side(y, z) + 0.0018); (amber if k % 3 else pane).append(tube([(x - s * 0.002, y, z), (x + s * 0.001, y, z)], [0.0085, 0.0080], 12)); shell.append(tube([(x + s * 0.0006, y + 0.0095 * math.cos(t), z + 0.0095 * math.sin(t)) for t in np.linspace(0, TAU, 11)], [0.0020] * 11, 4, ends=False))
        for k, y in enumerate(np.linspace(-1.5, 1.2, 10)):           # boats on their arms under the lip, hatches with a bright edge
            x = s * (side(y, 0.18) + 0.012)
            if k % 2: teal.append(cap((x + s * 0.006, y, 0.172), 0.030, (0, 1, 0), 3.14, 12, 8)); v = teal[-1][0]; v[:] = (v - (x + s * 0.006, y, 0.172)) * (0.50, 1.55, 0.46) + (x + s * 0.006, y, 0.172); shell += [tube([(x - s * 0.02, y + e, 0.205), (x + s * 0.012, y + e, 0.208), (x + s * 0.010, y + e, 0.180)], [0.003] * 3, 6) for e in (-0.028, 0.028)]
            else: q = side(y, 0.06); plate.append(box((s * q, y, 0.062), (0.016, 0.085, 0.060))); light.append(tube([(s * (q + 0.009), y + i, 0.062 + j) for i, j in ((-0.036, -0.024), (0.036, -0.024), (0.036, 0.024), (-0.036, 0.024), (-0.036, -0.024))], [0.0016] * 5, 4))
        for y, h in ((-2.34, 0.30), (-2.10, 0.22)):                   # fins at her stern
            x = s * (side(y, 0.2) - 0.01); P = [(0, 0.10, 0.0), (0, -0.12, 0.0), (s * h * 0.9, -0.26, h), (s * h * 0.95, -0.16, h * 1.06)]; v = A([(x + q[0] + e * 0.008, y + q[1], 0.19 + q[2]) for e in (-1, 1) for q in P]); shell.append((v, A([(0, 1, 2), (0, 2, 3), (4, 6, 5), (4, 7, 6), (0, 3, 7), (0, 7, 4), (1, 5, 6), (1, 6, 2), (2, 6, 7), (2, 7, 3), (0, 4, 5), (0, 5, 1)]))); light.append(tube([v[3] + (0, 0.004, 0), v[0] + (0, 0.006, 0)], [0.003, 0.003], 4)); teal.append(tube([v[2], v[1]], [0.007, 0.007], 5))
        y = 2.02; x = s * (side(y, 0.10) + 0.012); copper.append(tube([(x, y, z) for z in (0.16, 0.05)], [0.010, 0.010], 8)); copper.append(tube([(x, y + 0.065 * math.sin(t), 0.095 - 0.065 * math.cos(t)) for t in np.linspace(-1.25, 1.25, 11)], [0.004] + [0.011] * 9 + [0.004], 7))
    # her badge: a compass in copper on either bow
        y = 1.80; c = A((s * (side(y, 0.19) + 0.006), y, 0.10)); n = 24
        slope = lambda p: (s * (side(p[1], p[2]) + 0.006), p[1], p[2]); copper.append(tube([slope((0, y + 0.060 * math.cos(t), 0.105 + 0.060 * math.sin(t))) for t in np.linspace(0, TAU, 33)], [0.0042] * 33, 6, ends=False))
        for k in range(8): t = k / 8 * TAU; R = 0.072 if k % 2 == 0 else 0.046; light.append(tube([slope((0, y, 0.105)), slope((0, y + R * 0.3 * math.cos(t), 0.105 + R * 0.3 * math.sin(t))), slope((0, y + R * math.cos(t), 0.105 + R * math.sin(t)))], [0.004, 0.006, 0.0005], 5))
    # masts and listening gear on the towers' tops, and round the stern
    size = (0.54, 0.76, 0.84, 0.62); rr = np.random.default_rng(5)
    for s in (-1, 1):
        for y, h in zip(T, size):
            z = 0.34 + h * 0.90; shell.append(tube([(s * 0.432, y, z + d) for d in (0, 0.05, 0.051, 0.15, 0.151, 0.25)], [0.010, 0.008, 0.005, 0.004, 0.002, 0.001], 7)); light.append(tube([(s * 0.432, y, z + d) for d in (0.248, 0.256, 0.264)], [0.001, 0.006, 0.001], 6))
            for d in (0.07, 0.10, 0.13): a = rr.uniform(0, TAU); plate.append(tube([(s * 0.432 - 0.03 * math.cos(a), y - 0.03 * math.sin(a), z + d), (s * 0.432 + 0.03 * math.cos(a), y + 0.03 * math.sin(a), z + d)], [0.002, 0.002], 5))
        for i in range(9): x, y = s * (0.20 + 0.055 * i), -2.44 + 0.02 * (i % 3); h = 0.07 + 0.05 * ((i * 7) % 4); plate.append(tube([(x, y, 0.26), (x, y, 0.26 + h * 0.5), (x, y, 0.26 + h)], [0.007, 0.005, 0.002], 7)); amber.append(tube([(x, y, 0.258 + h + d) for d in (0, 0.006, 0.012)], [0.001, 0.005, 0.001], 6))
        # coolers: fins in rows, warm between
        for y in (-2.20, -1.90): plate += [box((s * 0.30, y + 0.022 * k, 0.285), (0.10, 0.006, 0.055)) for k in range(-3, 4)]; amber.append(box((s * 0.30, y, 0.270), (0.085, 0.13, 0.014)))
    return merge("works", [solid(n, *pile(q), 0, n) for n, q in (("shell", shell), ("plate", plate), ("teal", teal), ("copper", copper), ("light", light), ("amber", amber), ("pane", pane))])

def sail():
    """A wing that drinks the sun, 1 high: dark panes between ribs, curved like a leaf, its root at the origin; it leans out to +x."""
    n, m = 17, 9
    def at(u, v):
        w = (0.34 * math.sin(math.pi * min(0.12 + 0.86 * u, 1)) ** 0.7 + 0.01) ; y = -0.30 * u ** 1.6 + (v - 0.45) * 2 * w * 0.5 * (1.1 - 0.2 * u); return A((0.34 * u ** 1.7 + 0.10 * (1 - (2 * v - 1) ** 2), y, 0.05 + 0.95 * u))
    dark, rib, gold, glow = [], [], [], []
    for i in range(n):
        for j in range(m): u0, u1, v0, v1 = (i + 0.06) / n, (i + 0.94) / n, (j + 0.06) / m, (j + 0.94) / m; (glow if (i * 5 + j * 3) % 23 == 0 else dark).append(quad(at(u0, v0), at(u0, v1), at(u1, v1), at(u1, v0)))
    for j in range(m + 1): rib.append(tube([at(u, j / m) for u in np.linspace(0, 1, 20)], [0.012 if j in (0, m) else 0.0045] * 20, 6))
    for i in range(0, n + 1): rib.append(tube([at(i / n, v) for v in np.linspace(0, 1, 9)], [0.0035] * 9, 5))
    gold.append(tube([at(u, 0.45) - (0.022, 0, 0) for u in np.linspace(0, 1, 20)], [0.030 * (1 - 0.8 * k / 19) for k in range(20)], 9)); gold.append(tube([(0, 0, z) for z in (-0.02, 0.0, 0.05, 0.07, 0.10)], [0.075, 0.075, 0.06, 0.045, 0.03], 18))
    return merge("sail", [solid("p", *pile(dark), 0, "pane", None, 0, False), solid("l", *pile(glow), 0, "light", None, 0, False), solid("r", *pile(rib), 0, "shell"), solid("c", *pile(gold), 0, "copper")])

def dome():
    """A garden under glass, 1 in radius: ribs in triangles, palms and a pool inside."""
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=3, radius=1.0); q = bpy.context.object; V = A([v.co[:] for v in q.data.vertices]); E = [tuple(e.vertices) for e in q.data.edges]; F = [tuple(f.vertices) for f in q.data.polygons]; bpy.data.objects.remove(q)
    V = V * (1, 1, 0.86); ok = V[:, 2] > -0.02; bars = [tube([V[a], V[b]], [0.012, 0.012], 5) for a, b in E if ok[a] and ok[b]]; r = np.random.default_rng(8)
    glass = [(V[list(f)], A([(0, 1, 2), (0, 2, 1)])) for k, f in enumerate(F) if all(ok[i] for i in f) and (k * 7) % 5 == 0]
    base = tube([(0, 0, z) for z in (-0.05, 0.05, 0.055, 0.02)], [1.05, 1.05, 0.97, 0.97], 48); soil = tube([(0, 0, 0.02), (0, 0, 0.021)], [0.97, 0.001], 40); leaf, stem = [], []
    for k in range(26):
        a, w = r.uniform(0, TAU), 0.90 * math.sqrt(r.uniform(0.10, 0.9)); h = (1 - w * w) ** 0.5 * 0.86 * r.uniform(0.35, 0.75); x, y = w * math.cos(a), w * math.sin(a); stem.append(tube([(x, y, 0), (x + 0.02, y, h)], [0.018, 0.010], 6))
        if k % 2:
            for i in range(9): t = i / 9 * TAU + k; d = A((math.cos(t), math.sin(t), 0)); p = A((x + 0.02, y, h)); g = np.cross(d, (0, 0, 1)) * 0.030; R = 0.17; leaf += [quad(p - g * 0.3, p + g * 0.3, p + d * R * 0.55 + g + (0, 0, 0.05), p + d * R * 0.55 - g + (0, 0, 0.05)), quad(p + d * R * 0.55 - g + (0, 0, 0.05), p + d * R * 0.55 + g + (0, 0, 0.05), p + d * R * 1.05 + g * 0.1 - (0, 0, 0.06), p + d * R * 1.05 - g * 0.1 - (0, 0, 0.06))]
        else: leaf += [tube([(x + r.normal() * 0.05, y + r.normal() * 0.05, h + 0.02 + e) for e in (-0.07, -0.03, 0.04, 0.08)], [0.02, 0.095, 0.085, 0.002], 8) for _ in range(3)]
    return merge("dome", [solid("b", *pile(bars + [base]), 0, "shell"), solid("g", *pile(glass), 0, "pane", None, 0, False), solid("s", *soil, 0, "green"), solid("n", *pile(leaf), 0, "green", lambda q: (1.1 + 0.7 * noise(q, 0.08, 6))[:, None] * np.ones(3)), solid("t", *pile(stem), 0, "copper"), solid("l", *ring((0, 0, 0.06), 1.0, 0.014, "z", 48, 5), 0, "light")])

def flyer():
    """What they get about in, 1 long, nose to +y: a body like a seed, two swept wings with a fan let into each, a bubble over the front."""
    def f(p):
        x, y, z = np.abs(p[0]), p[1], p[2]; w = curve([(-0.5, 0.03), (-0.25, 0.085), (0.1, 0.11), (0.35, 0.08), (0.5, 0.008)], y)[0]; d = np.hypot(x, (z - 0.12) * 1.25) - w
        wing = np.maximum(np.maximum(np.abs(z - 0.12 - 0.10 * x) - 0.016 * (1.3 - x * 2), x - 0.46), np.maximum(y - 0.12 + 0.52 * x, -0.30 - y + 0.02 * x)); wing = np.maximum(wing, 0.092 - np.hypot(x - 0.235, y + 0.135)); d = join(d, wing, 0.03)
        return join(d, np.maximum(np.abs(x - 0.44) - 0.012, np.maximum(np.abs(z - 0.22) - 0.085, np.abs(y + 0.26 + (z - 0.2) * 0.5) - 0.07)), 0.01) * 0.8
    b = [clay("b", f, (-0.50, -0.53, -0.02), (0.50, 0.53, 0.34), 0.0085, 5200, "shell", lambda q: np.where((np.abs(np.abs(q[0]) - 0.235) < 0.14)[:, None] & (np.hypot(np.abs(q[0]) - 0.235, q[1] + 0.135) < 0.115)[:, None], A((0.1, 0.5, 0.55)), np.where((np.abs(q[1] + 0.02) < 0.02)[:, None], A((0.1, 0.5, 0.55)), A((1.0, 1.0, 1.0)))), 1)]
    c = cap((0, 0.20, 0.155), 0.115, (0, 0.15, 1), 1.5, 18, 9); c[0][:] = (c[0] - (0, 0.20, 0.155)) * (0.62, 1.5, 0.62) + (0, 0.20, 0.155); lit, leg = [], []
    for s in (-1, 1):
        lit += [ring((s * 0.235, -0.135, 0.14), 0.090, 0.005, "z", 30, 5), tube([(s * 0.055, -0.47, 0.12), (s * 0.055, -0.50, 0.12)], [0.022, 0.020], 10)]
        for k in range(7): a = k / 7 * TAU; leg.append(quad(*[A((s * 0.235, -0.135, 0.142)) + A((r * math.cos(a + e), r * math.sin(a + e), h)) for r, e, h in ((0.015, 0, 0.006), (0.085, 0, 0.006), (0.085, 0.36, -0.008), (0.015, 0.5, -0.008))]))
        leg.append(tube([(s * 0.13, -0.12, 0.10), (s * 0.17, -0.14, 0.01), (s * 0.17, -0.14, 0.0)], [0.010, 0.008, 0.024], 7))
    leg.append(tube([(0, 0.26, 0.08), (0, 0.29, 0.01), (0, 0.29, 0)], [0.010, 0.008, 0.022], 7))
    return merge("flyer", b + [solid("c", *c, 0, "pane"), solid("l", *pile(lit), 0, "light"), solid("k", *pile(leg), 0, "plate")])

def tram():
    """A car of the tram, 1 long along y, hung over its rail (at z 0)."""
    def f(p): x, y, z = np.abs(p[0]), np.abs(p[1]), p[2] - 0.155; d = (np.maximum(x / 0.13, 0) ** 4 + (np.abs(z) / 0.13) ** 4 + (y / 0.5) ** 6) ** 0.25 - 1; return np.maximum(d * 0.10, -np.maximum(x - 0.04, z + 0.10))
    wins = [quad(*[(s * (0.1315), y0 + e * 0.105, 0.15 + k) for e, k in ((-.45, 0), (.45, 0), (.45, 0.085), (-.45, 0.085))]) for s in (-1, 1) for y0 in np.linspace(-0.30, 0.30, 6)]
    return merge("tram", [clay("b", f, (-0.16, -0.53, 0.0), (0.16, 0.53, 0.32), 0.011, 1500, "shell", lambda q: np.where((np.abs(q[2] - 0.11) < 0.018)[:, None], A((0.06, 0.48, 0.54)), np.where((np.abs(q[1]) > 0.43)[:, None] & (q[2] > 0.14)[:, None], A((0.10, 0.16, 0.20)), A((1.0, 1.0, 1.0)))), 1), solid("w", *pile(wins), 0, "amber", None, 0, False), solid("l", *pile([tube([(s * 0.05, e * 0.495, 0.09), (s * 0.05, e * 0.508, 0.09)], [0.018, 0.016], 8) for s in (-1, 1) for e in (-1, 1)]), 0, "light")])

def drone():
    """A little flying helper, 1 across."""
    arm, lit = [tube([(0, 0, z) for z in (-0.14, -0.12, 0.0, 0.10, 0.14)], [0.02, 0.13, 0.19, 0.12, 0.01], 14)], [cap((0, 0.15, -0.02), 0.07, (0, 1, 0), 1.5, 10, 5)]; tk = []
    for k in range(4): a = (k + 0.5) / 4 * TAU; c = (0.36 * math.cos(a), 0.36 * math.sin(a)); arm.append(tube([(0, 0, 0), (*c, 0.05)], [0.045, 0.03], 7)); tk.append(ring((*c, 0.06), 0.13, 0.022, "z", 18, 6)); lit.append(tube([(*c, 0.045), (*c, 0.03), (*c, 0.0)], [0.02, 0.035, 0.002], 7))
    return merge("drone", [solid("b", *pile(arm), 0, "shell"), solid("t", *pile(tk), 0, "teal"), solid("l", *pile(lit), 0, "light")])

def globe():
    """The world in light, 1 in radius: its lines, its four seas' names as sparks, a ring of ships round it."""
    L = [ring((0, 0, math.sin(t)), math.cos(t), 0.009, "z", 44, 4) for t in (-1.0, -0.6, -0.2, 0.2, 0.6, 1.0)]
    for k in range(7): a = k / 7 * math.pi; L.append(tube([(math.cos(a) * math.cos(t), math.sin(a) * math.cos(t), math.sin(t)) for t in np.linspace(0, TAU, 45)], [0.008] * 45, 4, ends=False))
    r = np.random.default_rng(12); G = []
    for k in range(60): t, z = r.uniform(0, TAU), r.uniform(-0.85, 0.85); w = math.sqrt(1 - z * z); d = A((w * math.cos(t), w * math.sin(t), z)); G.append(cap(d * 0.985, r.uniform(0.04, 0.11), d, 1.0, 7, 2))
    return merge("globe", [solid("l", *pile(L), 0, "light"), solid("a", *pile(G), 0, "amber"), solid("r", *ring((0, 0, 0), 1.28, 0.020, "z", 60, 6), 0, "copper")])

TODO = [(works, "works", 1024, 24000), (sail, "sail", 512, 2600), (dome, "dome", 512, 5200), (flyer, "flyer", 512, 1500), (tram, "tram", 256, 420), (drone, "drone", 256, 260), (globe, "globe", 256, 2600), (hull, "hull", 2048, 8000), (spire, "spire", 1024, 2400), (halo, "halo", 1024, 1900), (tower, "tower", 1024, 2400), (block, "block", 1024, 2100), (nacelle, "nacelle", 512, 1300), (fan, "fan", 256, 400), (dish, "dish", 256, 620)]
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
