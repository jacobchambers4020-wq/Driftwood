"""What stands on the North Sea's isles: firs bowed with snow, crags and boulders with snow on them, blue ice in spires, floes, an igloo, a
carved bear post, a mammoth, a dog-sled, standing stones, candles as tall as houses, a brass telescope, a snowman, and the iron-bowed ferry of
Frostbite (after Jacob's own plan for it). Built and joined by desert.py (`python3 blender/desert.py snowpine --join`). Our own designs.
"""
from desert import *
from sands import beam, ring, grid, grainy

LOOKS.update({
    # (none so pale that the game would dye it, but the wax)
    "frosted": ((0.60, 0.62, 0.66), 0.9, 0.0, "stone"), "fir": ((0.60, 0.62, 0.66), 0.95, 0.0, "hair"), "ice": ((0.42, 0.66, 0.78), 0.10, 0.0, None), "pack": ((0.62, 0.66, 0.69), 0.6, 0.0, "stone"),
    "post": ((0.34, 0.20, 0.10), 0.85, 0.0, "hair"), "carved": ((0.60, 0.62, 0.66), 0.85, 0.0, "hair"), "shag": ((0.60, 0.62, 0.66), 0.95, 0.0, "hair"), "tusk": ((0.68, 0.60, 0.45), 0.35, 0.0, None), "wax": ((0.80, 0.78, 0.70), 0.35, 0.0, None), "pelt": ((0.56, 0.50, 0.42), 0.98, 0.0, "hair"),
    "coal": ((0.03, 0.03, 0.035), 0.9, 0.0, None), "carrot": ((0.62, 0.20, 0.03), 0.7, 0.0, None), "lamp": ((0.95, 0.55, 0.14), 0.4, 0.0, None),
})
WHITE = A((1.50, 1.52, 1.50))

def snowed(f, under, lie=0.50, seed=3, white=WHITE):
    """Paint: snow wherever it would lie, and `under` (a colour, or a paint of its own) where it wouldn't."""
    def paint(q):
        e = 0.012
        up = (f(q + A((0, 0, e))[:, None]) - f(q - A((0, 0, e))[:, None])) / (2 * e)
        s = smooth(lie - 0.10, lie + 0.10, up + 0.22 * noise(q, 0.10, seed))[:, None]
        c = under(q) if callable(under) else A(under)[None, :] * (1 + 0.16 * noise(q, 0.05, seed + 1) - 0.14 * noise(q, 0.2, seed + 2))[:, None]
        return c * (1 - s) + white[None, :] * (0.96 + 0.05 * noise(q, 0.06, seed + 3))[:, None] * s
    return paint
ROCK = (0.46, 0.50, 0.58)

def snowpine(seed=5, tall=3.0):
    """A fir, 3 m tall: eight skirts of boughs, each bough bent down under what's on it."""
    r = np.random.default_rng(seed); tiers = []
    for i in range(8):
        u = i / 7; z = 0.42 + 2.25 * u ** 0.92; w = 0.92 * (1 - u) ** 0.85 + 0.10
        tiers.append((z, w, 0.62 * (1 - 0.45 * u), max(6, 12 - i), r.uniform(0, TAU)))
    def f(p):
        rr, a, z = np.hypot(p[0], p[1]), np.arctan2(p[1], p[0]), p[2]
        d = np.maximum(rr - 0.085 * (1 - z / 3.4), np.maximum(-0.10 - z, z - 2.6))
        for z0, w, h, n, t in tiers:
            b = np.abs(np.cos((a + t) * n / 2)) ** 0.7
            edge = w * (0.60 + 0.40 * b) * (1 + 0.06 * np.sin(a * 3 + z0 * 5))
            s = np.clip(rr / edge, 0, 1.3)
            top = z0 + h * np.maximum(1 - s, 0) ** 1.15 - 0.16 * w * s ** 2 * (0.6 + 0.4 * b)
            under = z0 + h * 0.30 * (1 - s) - 0.16 * w * s ** 2 - 0.05 - 0.05 * b
            d = np.minimum(d, np.maximum(np.maximum(rr - edge, (z - top) * 0.72), (under - z) * 0.8))
        d = np.minimum(d, np.maximum(rr - 0.05 * np.clip((3.0 - z) / 0.5, 0, 1), np.maximum(2.5 - z, z - 3.0)))
        return d - 0.020 * noise(p, 0.07, seed) - 0.012 * np.abs(noise(p, 0.05, seed + 1, (1, 1, 3)))
    green = lambda q: np.where((np.hypot(q[0], q[1]) < 0.10)[:, None] & (q[2] < 0.5)[:, None], A((0.42, 0.28, 0.18)), A((0.16, 0.34, 0.25))) * (1 + 0.35 * noise(q, 0.045, seed + 4))[:, None]
    return merge("snowpine", [clay("t", f, (-1.06, -1.06, -0.12), (1.06, 1.06, 3.04), 0.021, 11000, "fir", snowed(f, green, 0.30, seed), 0)])

def snowcrag():
    def f(p):
        z = p[2]; x, y = p[0] + 0.06 * noise(p, 0.5, 141), p[1] + 0.06 * noise(p, 0.5, 142)
        r = np.maximum(np.maximum(np.abs(x) - 0.44, np.abs(y) - 0.34), (np.abs(x) + np.abs(y)) * 0.72 - 0.46)
        d = r + 0.22 * (z - 0.35)
        split = np.minimum(np.abs(x - 0.12 - 0.07 * noise(p, 0.4, 145, (1, 1, 3))), np.abs(y + 0.08 - 0.05 * noise(p, 0.4, 146, (1, 1, 3))))
        d = np.maximum(d, 0.026 - split - 0.03 * np.maximum(-d - 0.05, 0) * 8)
        part = np.where(x > 0.12, 0.72, 1.06) + np.where(y < -0.08, -0.22, 0.0)
        d = np.maximum(d, (z - part + 0.45 * np.abs(x + 0.1) + 0.25 * np.abs(y)) * 0.8)
        return d - 0.030 * np.abs(noise(p, 0.15, 147)) - 0.012 * noise(p, 0.05, 148)
    return merge("snowcrag", [clay("c", f, (-0.70, -0.60, -0.12), (0.70, 0.60, 1.14), 0.0100, 16000, "frosted", snowed(f, ROCK, 0.46, 31), 0)])

def snowrock():
    def f(p):
        d = egg(p, (0, 0, 0.24), (0.50, 0.40, 0.32))
        for n, k in (((0.5, 0.1, 1), 0.52), ((-0.8, 0.5, 0.3), 0.44), ((0.1, -0.9, 0.3), 0.37), ((0.8, 0.5, 0.2), 0.42)): d = np.maximum(d, sum(p[i] * n[i] for i in range(3)) - k)
        return d - 0.022 * noise(p, 0.16, 162) - 0.010 * noise(p, 0.05, 163)
    return merge("snowrock", [clay("b", f, (-0.60, -0.50, -0.14), (0.60, 0.50, 0.66), 0.010, 7000, "frosted", snowed(f, ROCK, 0.42, 33), 1)])

def blades(seed, count_, h0, w0, spread):
    r = np.random.default_rng(seed); b = []
    for i in range(count_):
        u = i / count_; a = i * 2.4 + r.uniform(-0.3, 0.3); l = spread * u ** 0.7; lean = 0.05 + 0.50 * u
        b.append((A((l * math.cos(a), l * math.sin(a), -0.05)), A((math.cos(a) * lean, math.sin(a) * lean, 1.0)), h0 * (1 - 0.70 * u ** 0.7) * r.uniform(0.85, 1.1), w0 * (1 - 0.35 * u), r.uniform(0, 3)))
    def f(p):
        d = np.full(p[0].shape, 9.0)
        for c, u, h, w, t in b:
            u = u / np.linalg.norm(u); q = [p[i] - c[i] for i in range(3)]; z = sum(q[i] * u[i] for i in range(3))
            s = np.cross(u, (math.cos(t), math.sin(t), 0)); s /= np.linalg.norm(s); v = np.cross(u, s)
            x, y = sum(q[i] * s[i] for i in range(3)), sum(q[i] * v[i] for i in range(3))
            k = w * np.minimum(1.0 - 0.25 * z / h, 2.6 * (1 - z / h) + 0.02)
            e = np.maximum(np.maximum(np.abs(x), np.abs(x) * 0.5 + np.abs(y) * 0.866), np.abs(y) * 0.9) - k
            d = np.minimum(d, np.maximum(e, -0.1 - z) * 0.85)
        return d
    return f

def icespire():
    """Blue ice in six-sided spires, 2 m tall, snow about its foot."""
    f = blades(71, 13, 2.05, 0.19, 0.48)
    g = lambda p: f(p) - 0.006 * noise(p, 0.10, 72)
    foot = lambda p: egg(p, (0, 0, -0.04), (0.80, 0.76, 0.20)) - 0.06 * noise(p, 0.22, 73)
    deep = lambda q: (0.72 + 0.62 * smooth(0.0, 1.9, q[2]) + 0.25 * noise(q, 0.25, 74))[:, None] * A((0.92, 1.0, 1.06))
    return merge("icespire", [clay("i", g, (-1.05, -1.05, -0.12), (1.05, 1.05, 2.3), 0.0165, 9000, "ice", deep, 0), clay("s", foot, (-0.95, -0.95, -0.12), (0.95, 0.95, 0.24), 0.02, 1500, "pack", lambda q: np.tile(WHITE, (q.shape[1], 1)), 1)])

def slab(name, seed, sides, high):
    r = np.random.default_rng(seed); cuts = [(a := k / sides * TAU + r.uniform(-0.22, 0.22), r.uniform(0.72, 1.0)) for k in range(sides)]
    def f(p):
        x, y, z = p[0], p[1], p[2]; d = np.full(x.shape, -9.0)
        for a, k in cuts: d = np.maximum(d, x * math.cos(a) + y * math.sin(a) - k)
        d = d + 0.035 * noise(p, 0.20, seed + 1) + 0.020 * np.abs(noise(p, 0.07, seed + 2, (1, 1, 4))) + 0.10 * np.maximum(-z, 0)
        top = high + 0.020 * noise(A([x, y, z * 0]), 0.5, seed + 3)
        crack = np.abs(x * 0.8 + y * 0.6 - 0.16 - 0.16 * noise(p, 0.5, seed + 4, (1, 1, 9)))
        top = top - 0.035 * smooth(0.018, 0.004, crack)
        return np.maximum(d, np.maximum(z - top, -0.20 - z))
    teal = lambda q: A((0.62, 1.16, 1.30))[None, :] * (0.72 + 0.5 * smooth(-0.1, high, q[2]) + 0.2 * noise(q, 0.12, seed + 5))[:, None]
    return merge(name, [clay("f", f, (-1.12, -1.12, -0.22), (1.12, 1.12, high + 0.08), 0.018, 6000, "pack", snowed(f, teal, 0.62, seed + 6, A((1.44, 1.52, 1.56))), 0)])
def floe(): return slab("floe", 81, 9, 0.11)
def floe2(): return slab("floe2", 91, 7, 0.16)

def igloo():
    def f(p):
        x, y, z = p[0], p[1], p[2]; rr = np.hypot(x, y); s = np.sqrt(rr * rr + (z * 1.02) ** 2)
        el, a = np.arctan2(z, rr), np.arctan2(y, x)
        row = el / (math.pi / 2) * 7; n = np.maximum(3, np.round(20 * np.cos((np.floor(row) + 0.5) / 7 * math.pi / 2)))
        seam = np.minimum(np.abs((row % 1) - 0.5) * -1 + 0.5, (0.5 - np.abs(((a / TAU * n + 0.5 * (np.floor(row) % 2)) % 1) - 0.5)) * 1.6)
        d = s - 1.0 + 0.022 * smooth(0.10, 0.02, seam)
        tun = np.maximum(np.hypot(x, np.maximum(z - 0.24, 0)) - 0.34, np.maximum(y, -1.42 - y)); tun = np.maximum(tun, -0.2 - z)
        rib = np.abs(((y * 5) % 1) - 0.5); d = np.minimum(d, tun + 0.018 * smooth(0.40, 0.49, rib))
        hole = np.maximum(np.hypot(x, np.maximum(z - 0.22, 0)) - 0.235, y + 0.5)
        return np.maximum(np.maximum(d, -hole), -0.12 - z) - 0.006 * noise(p, 0.08, 7)
    blue = lambda q: A((1.10, 1.26, 1.36))[None, :] * (1 + 0.08 * noise(q, 0.2, 8))[:, None] * np.where((np.abs(q[0]) < 0.24) & (q[1] < -0.45) & (q[2] < 0.44) & (q[1] > -1.38), 0.35, 1.0)[:, None]
    return merge("igloo", [clay("g", f, (-1.06, -1.48, -0.13), (1.06, 1.06, 1.06), 0.0135, 13000, "pack", snowed(f, blue, 0.72, 9), 0)])

def bearpost():
    """A post with a bear at the top of it, 2.6 m tall, its paws crossed over the bands below."""
    def f(p):
        q = [np.abs(p[0]), p[1], p[2]]; z = p[2]; rr = np.hypot(p[0], p[1]); a = np.arctan2(p[1], p[0])
        d = np.maximum(rr - 0.215 - 0.02 * np.sin(z * 7), np.maximum(-0.12 - z, z - 1.72))
        for z0 in (0.22, 0.62, 1.10): d = np.minimum(d, np.maximum(rr - 0.25, np.abs(z - z0) - 0.045))
        knot = np.abs(np.sin(a * 4 + z * 14)) * np.abs(np.sin(a * 4 - z * 14)); d = d + 0.022 * smooth(0.18, 0.05, knot) * ((z > 0.28) & (z < 0.56) | (z > 0.68) & (z < 1.04))
        d = join(d, egg(q, (0, 0.01, 1.62), (0.27, 0.24, 0.30)), 0.06)
        d = join(d, egg(q, (0, -0.02, 2.12), (0.25, 0.25, 0.25)), 0.05); d = join(d, egg(q, (0.10, -0.12, 2.02), (0.13, 0.13, 0.12)), 0.05)
        d = join(d, rod(q, (0, -0.16, 2.05), (0, -0.40, 2.00), 0.115, 0.085), 0.03); d = join(d, egg(q, (0, -0.475, 2.045), (0.055, 0.035, 0.035)), 0.01)
        d = cut(d, rod(q, (0, -0.52, 1.965), (0.10, -0.30, 1.955), 0.012), 0.005)
        e = egg(q, (0.195, 0.02, 2.345), (0.085, 0.05, 0.085)); e = cut(e, egg(q, (0.195, -0.03, 2.345), (0.05, 0.035, 0.05)), 0.01); d = join(d, e, 0.02)
        d = cut(d, egg(q, (0.105, -0.235, 2.17), (0.030, 0.03, 0.030)), 0.01); d = np.minimum(d, egg(q, (0.105, -0.222, 2.168), (0.022, 0.022, 0.022)))
        d = join(d, rod(q, (0.25, -0.02, 1.66), (0.10, -0.24, 1.42), 0.085, 0.075), 0.03)
        for k in (-1, 0, 1): d = join(d, rod(q, (0.10 + 0.04 * k, -0.29, 1.40), (0.10 + 0.045 * k, -0.33, 1.31), 0.018, 0.006), 0.008)
        return d - 0.004 * np.abs(np.sin(z * 90 + 4 * noise(p, 0.1, 9))) - 0.006 * noise(p, 0.06, 10)
    wood = lambda q: (0.95 + 0.25 * noise(q, 0.06, 11, (1, 1, 5)))[:, None] * np.where(((q[2] > 0.17) & (q[2] < 0.27) | (q[2] > 0.57) & (q[2] < 0.67) | (q[2] > 1.05) & (q[2] < 1.15))[:, None], A((0.95, 0.13, 0.09)), A((0.58, 0.33, 0.16)))
    return merge("bearpost", [clay("p", f, (-0.42, -0.56, -0.13), (0.42, 0.32, 2.50), 0.0105, 15000, "carved", snowed(f, wood, 0.78, 12), 0)])

def mammoth():
    """An old woolly mammoth, 2.9 m at the head, standing."""
    def hide(p, fine=True):
        q = [np.abs(p[0]), p[1], p[2]]; z = p[2]
        d = egg(q, (0, 0.10, 1.62), (0.66, 1.08, 0.66)); d = join(d, egg(q, (0, -0.55, 1.92), (0.50, 0.52, 0.52)), 0.20)
        d = join(d, egg(q, (0, -1.10, 2.16), (0.40, 0.42, 0.50)), 0.14); d = join(d, egg(q, (0, -1.06, 2.60), (0.26, 0.28, 0.28)), 0.10)
        for y, x in ((-0.56, 0.34), (0.74, 0.34)): d = join(d, rod(q, (x, y, 1.45), (x + 0.02, y, 0.06), 0.27, 0.21), 0.14); d = np.minimum(d, np.maximum(np.hypot(q[0] - x - 0.02, q[1] - y) - 0.235, np.abs(z - 0.05) - 0.07))
        # the skirt of wool under it
        d = join(d, np.maximum(egg(q, (0, 0.06, 1.15), (0.58, 0.98, 0.52)), 0.52 - z + 0.12 * noise(p, 0.12, 5)), 0.10)
        pts = [(0, -1.44, 2.02), (0, -1.66, 1.62), (0, -1.72, 1.10), (0, -1.66, 0.62), (0, -1.78, 0.34), (0, -1.98, 0.30)]
        for i in range(5): d = join(d, rod(q, pts[i], pts[i + 1], 0.185 - 0.024 * i, 0.161 - 0.024 * i), 0.05)
        d = d + 0.012 * np.cos(np.sqrt((p[1] + 1.44) ** 2 + (z - 2.02) ** 2) * 60) * (p[1] < -1.5)
        d = join(d, egg(q, (0.44, -0.98, 2.14), (0.10, 0.17, 0.22)), 0.03); d = join(d, rod(q, (0, 1.14, 1.80), (0, 1.30, 1.05), 0.075, 0.03), 0.05)
        d = cut(d, egg(q, (0.335, -1.36, 2.22), (0.03, 0.03, 0.03)), 0.01)
        if fine:
            w = smooth(0.24, 0.5, z) * smooth(-1.52, -1.42, p[1]); s = (1, 1, 6)
            d = d - w * (0.050 * np.abs(noise(p, 0.07, 6, s)) + 0.060 * noise(p, 0.16, 7, s)) + 0.02 * w
        return d
    coat = lambda q: (0.75 + 0.65 * smooth(0.5, 2.6, q[2]) + 0.45 * noise(q, 0.06, 8, (1, 1, 6)))[:, None] * np.where((q[1] < -1.50)[:, None], A((0.44, 0.33, 0.26)), A((0.50, 0.26, 0.13)))
    ivory = [tube([(s * 0.20, -1.40, 1.92), (s * 0.34, -1.72, 1.50), (s * 0.52, -2.16, 1.20), (s * 0.56, -2.58, 1.30), (s * 0.40, -2.82, 1.66), (s * 0.18, -2.84, 1.98)], [0.095, 0.098, 0.088, 0.070, 0.046, 0.008], 12) for s in (-1, 1)]
    eyes_ = [tube([(s * 0.335, -1.37, 2.20), (s * 0.35, -1.385, 2.22), (s * 0.335, -1.37, 2.24)], [0.006, 0.026, 0.006], 8) for s in (-1, 1)]
    return merge("mammoth", [clay("h", hide, (-0.86, -2.12, -0.06), (0.86, 1.42, 2.98), 0.0215, 26000, "shag", snowed(lambda p: hide(p, False), coat, 0.93, 13), 0), solid("t", *pile(ivory), 0, "tusk", grainy(0.25)), solid("e", *pile(eyes_), 0, "coal")])

def sled():
    """A dog-sled, 2 m long, loaded."""
    wood = []
    for s in (-1, 1):
        wood.append(tube([(s * 0.26, 0.95, 0.05), (s * 0.26, -0.70, 0.05), (s * 0.25, -0.98, 0.14), (s * 0.20, -1.08, 0.34), (s * 0.12, -1.02, 0.44)], [0.028] * 5, 6)); wood.append(tube([(s * 0.25, 0.92, 0.36), (s * 0.25, -0.92, 0.36)], [0.022] * 2, 6))
        for y in (-0.6, -0.15, 0.3, 0.75): wood.append(beam((s * 0.26, y, 0.05), (s * 0.25, y, 0.36), 0.018))
        wood.append(tube([(s * 0.25, 0.72, 0.36), (s * 0.25, 0.98, 0.72), (s * 0.24, 1.10, 0.98)], [0.022] * 3, 6))
    wood += [beam((-0.25, 1.10, 0.98), (0.25, 1.10, 0.98), 0.02), beam((-0.27, -0.95, 0.36), (0.27, -0.95, 0.36), 0.022)] + [beam((-0.27, y, 0.37), (0.27, y, 0.37), 0.020) for y in np.linspace(-0.85, 0.85, 12)]
    load = lambda p: np.minimum(join(box(p, (0.0, 0.30, 0.56), (0.22, 0.34, 0.16), 0.05), egg(p, (0.02, 0.22, 0.72), (0.20, 0.30, 0.12)), 0.05), egg(p, (-0.02, -0.42, 0.52), (0.22, 0.28, 0.15))) - 0.020 * noise(p, 0.05, 14, (1, 0.4, 1))
    ropes = [tube([(-0.26, y, 0.38), (-0.20, y, 0.70), (0.0, y + 0.02, 0.83), (0.20, y, 0.70), (0.26, y, 0.38)], [0.012] * 5, 5) for y in (0.12, 0.42)]
    return merge("sled", [solid("w", *pile(wood), 0, "post", grainy(0.3)), clay("l", load, (-0.30, -0.76, 0.34), (0.30, 0.70, 0.90), 0.0125, 4200, "pelt", lambda q: (0.9 + 0.35 * noise(q, 0.05, 15, (1, 0.3, 1)))[:, None] * np.where((q[1] < -0.1)[:, None], A((0.62, 0.42, 0.30)), A((1.0, 1.0, 1.0))), 1), solid("r", *pile(ropes), 0, "basket")])

def menhir():
    """A standing stone, 2.5 m tall, spirals cut in its face."""
    def f(p):
        x, y, z = p[0] - 0.04 * np.sin(p[2] * 1.6), p[1], p[2]; w = 0.40 - 0.05 * z + 0.05 * np.sin(z * 2.2)
        d = np.maximum(np.maximum(np.abs(x) - w, np.abs(y) - 0.21 + 0.02 * z), (np.abs(x) + 1.5 * np.abs(y)) * 0.62 - 0.36)
        d = np.maximum(d, (z - 2.42 + 0.55 * np.abs(x + 0.14)) * 0.85); d = np.maximum(d, -0.18 - z) - 0.030 * noise(p, 0.22, 17) - 0.010 * noise(p, 0.05, 18)
        for cx, cz, r, t in ((0.0, 1.62, 0.25, 1), (-0.12, 1.02, 0.17, -1), (0.14, 0.72, 0.13, 1)):
            u, v = x - cx, z - cz; rr = np.hypot(u, v); a = np.arctan2(v, u) * t
            d = d + 0.018 * smooth(0.30, 0.12, np.abs(((rr / 0.062 - a / TAU) % 1) - 0.5)) * smooth(r, r - 0.03, rr) * (y < 0)
        return d
    lichen = lambda q: A((0.66, 0.68, 0.70))[None, :] * (1 + 0.14 * noise(q, 0.06, 19))[:, None] * (1 - 0.30 * smooth(0.45, 0.65, noise(q, 0.18, 20)))[:, None]
    return merge("menhir", [clay("m", f, (-0.56, -0.36, -0.20), (0.56, 0.36, 2.52), 0.0125, 11000, "frosted", snowed(f, lichen, 0.62, 21), 0)])

def candle():
    """A candle 3 m tall, run down one side and then the other."""
    r = np.random.default_rng(41); runs = [(k * 2.4 + r.uniform(-0.3, 0.3), r.uniform(0.5, 2.4), r.uniform(0.045, 0.085)) for k in range(17)]
    def f(p):
        rr, a, z = np.hypot(p[0], p[1]), np.arctan2(p[1], p[0]), p[2]
        d = np.maximum(rr - 0.40 - 0.02 * np.sin(z * 3) - 0.16 * smooth(0.45, 0.0, z), np.maximum(-0.1 - z, z - 2.86 - 0.05 * np.sin(a * 2)))
        d = np.maximum(d, -egg(p, (0, 0, 2.92), (0.30, 0.30, 0.16)))
        for t, low, w in runs:
            c = (0.405 * math.cos(t), 0.405 * math.sin(t)); q = np.hypot(p[0] - c[0], p[1] - c[1]); k = w * (0.75 + 0.5 * smooth(low + 0.3, low, z))
            d = join(d, np.maximum(q - k, np.maximum(low - z, z - 2.86)), 0.05); d = join(d, egg(p, (c[0] * 1.03, c[1] * 1.03, low), (w * 1.35, w * 1.35, w * 1.9)), 0.03)
        d = join(d, egg(p, (0, 0, -0.02), (0.74, 0.68, 0.13)), 0.10)
        return d - 0.006 * noise(p, 0.15, 42)
    wick = tube([(0, 0, 2.74), (0.01, 0, 2.98), (0.04, 0, 3.10)], [0.028, 0.024, 0.018], 7)
    return merge("candle", [clay("w", f, (-0.80, -0.80, -0.11), (0.80, 0.80, 2.94), 0.0160, 12000, "wax", lambda q: (0.84 + 0.22 * smooth(0.2, 2.9, q[2]) + 0.06 * noise(q, 0.2, 43))[:, None] * np.ones(3), 1), solid("k", *wick, 0, "coal")])

def telescope():
    """A brass telescope on a turning mount, 3 m tall, looking up to -y."""
    brass, iron, wood = [], [], []
    d = A((0, -math.cos(0.72), math.sin(0.72))); o = A((0, 0.0, 1.62)); at = lambda t: tuple(o + d * t)
    brass += [tube([at(t) for t in (-1.15, -1.13, -0.95, -0.93, -0.40, -0.38, 0.30, 0.32, 1.10, 1.12, 1.45, 1.47, 1.55)], [0.08, 0.13, 0.13, 0.17, 0.17, 0.22, 0.22, 0.25, 0.25, 0.29, 0.29, 0.33, 0.33], 24), tube([at(-1.30), at(-1.15)], [0.06, 0.05], 12)]
    for t in (-0.66, -0.05, 0.70): iron.append(tube([at(t - 0.03), at(t + 0.03)], [0.275, 0.275], 24))
    brass.append(tube([at(1.50), at(1.56)], [0.001, 0.30], 24)); brass.append(tube([tuple(A(at(k)) + A((0, 0.20, 0.24))) for k in (-0.9, -0.1)], [0.05, 0.065], 12))
    for s in (-1, 1): iron.append(tube([(s * 0.34, 0.0, 0.56), (s * 0.34, 0.0, 1.62), (s * 0.34, 0, 1.78)], [0.07, 0.055, 0.03], 10)); brass.append(ring((s * 0.36, 0, 1.62), 0.20, 0.03, n=26)); brass.append(tube([(s * 0.22, 0, 1.62), (s * 0.46, 0, 1.62)], [0.06, 0.06], 12))
    brass.append(ring((0, 0, 0.62), 0.52, 0.05, "z", 40)); iron.append(tube([(0, 0, z) for z in (0.0, 0.10, 0.12, 0.46, 0.50, 0.58)], [0.62, 0.62, 0.40, 0.34, 0.50, 0.50], 26))
    for k in range(28): a = k / 28 * TAU; iron.append(tube([(math.cos(a) * 0.55, math.sin(a) * 0.55, 0.62), (math.cos(a) * 0.62, math.sin(a) * 0.62, 0.62)], [0.025, 0.018], 5))
    wood += [beam((-0.3, 0.50, 0.02), (-0.3, 0.95, 0.60), 0.03), beam((0.3, 0.50, 0.02), (0.3, 0.95, 0.60), 0.03), beam((-0.32, 0.80, 0.42), (0.32, 0.80, 0.42), 0.05)]
    return merge("telescope", [solid("b", *pile(brass), 0, "brass", grainy(0.2)), solid("i", *pile(iron), 0, "iron"), solid("w", *pile(wood), 0, "post")])

# What's come ashore from the Meridian, or been made up at home from a look at her: copper and timber, snow on it, one blue light. (A little of
# it, on a few isles: "You can add a little bit tech on some of the islands, but don't overdo them.")
LOOKS.update({"cu": ((0.50, 0.23, 0.11), 0.38, 0.55, None), "blue": ((0.30, 0.62, 0.68), 0.3, 0.0, None), "tin": ((0.42, 0.45, 0.49), 0.4, 0.3, None)})
def drift_(w, seed): return clay("d", lambda p: egg(p, (0, 0, -0.10), (w, w * 0.9, 0.34)) + 0.04 * noise(p, 0.3, seed), (-w - 0.1, -w - 0.1, -0.05), (w + 0.1, w + 0.1, 0.4), 0.05, 500, "frosted", lambda q: np.ones((q.shape[1], 3)) * WHITE, 0)

def windmast():
    """A wind-wheel on a timber mast, 9 m to its top: five tin blades, a copper house, a tail to hold it to the wind (which comes from -y)."""
    wood, cu, tin, blue = [], [], [], []
    wood.append(tube([(0, 0, z) for z in (-0.2, 0.2, 3.5, 6.9)], [0.24, 0.22, 0.17, 0.13], 11)); wood += [beam((math.cos(a) * 1.5, math.sin(a) * 1.5, -0.1), (0, 0, 3.0), 0.07) for a in (0.5, 2.6, 4.7)]
    cu += [tube([(0, y, 7.1) for y in (-0.62, -0.60, -0.45, 0.5, 0.75, 0.8)], [0.05, 0.16, 0.28, 0.26, 0.10, 0.001], 16)] + [ring((0, 0, z), 0.215, 0.03, "z", 20) for z in (0.5, 2.0, 3.6, 5.2)] + [tube([(0, 0, z) for z in (6.7, 6.75, 6.95)], [0.14, 0.2, 0.2], 12)]
    for k in range(5):
        a = k / 5 * TAU + 0.3; u = A((math.cos(a), 0, math.sin(a))); s = A((-math.sin(a), 0, math.cos(a))); P = []
        for t, w, tw in ((0.14, 0.07, 0.9), (0.5, 0.24, 0.6), (1.2, 0.20, 0.35), (1.9, 0.06, 0.2)): P += [A((0, -0.66, 7.1)) + u * t + s * w + A((0, 1, 0)) * w * tw, A((0, -0.66, 7.1)) + u * t - s * w * 0.35 - A((0, 1, 0)) * w * 0.35 * tw]
        q = []
        for i in range(3): a_ = i * 2; q += [(a_, a_ + 1, a_ + 3), (a_, a_ + 3, a_ + 2), (a_, a_ + 3, a_ + 1), (a_, a_ + 2, a_ + 3)]
        P, q = A(P), A(q)
        for k0 in (0, 2):
            T = q[(np.arange(len(q)) % 4) // 2 == k0 // 2]; m = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]]).sum(0); tin.append((P + m / np.linalg.norm(m) * 0.02, T))
    tin.append(tube([(0, -0.9, 7.1), (0, -0.62, 7.1)], [0.01, 0.16], 12)); v = A([(0, 0.7, 7.1), (0, 1.7, 7.65), (0, 2.1, 7.6), (0, 1.9, 7.1), (0, 2.1, 6.6), (0, 1.7, 6.55)]); tin.append((v, A([(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5), (0, 2, 1), (0, 3, 2), (0, 4, 3), (0, 5, 4)])))
    cu += [tube([(0.19, 0, 6.6), (0.25, 0.02, 3.0), (0.28, 0.0, 1.5)], [0.03] * 3, 6), tube([(0.30, 0, z) for z in (0.9, 0.92, 1.5, 1.52)], [0.02, 0.17, 0.17, 0.02], 10)]; blue.append(ring((0.30, 0, 1.24), 0.172, 0.03, "z", 16))
    return merge("windmast", [solid("w", *pile(wood), 0, "post", grainy(0.5)), solid("c", *pile(cu), 0, "cu"), solid("t", *pile(tin), 0, "tin"), solid("b", *pile(blue), 0, "blue"), drift_(0.75, 5)])

def stove():
    """A street stove, 2.6 m: a copper coil round a glass heart, a hood over it with snow on, folk's mittens drying on the rail."""
    cu, tin, blue, warm = [], [], [], []
    tin += [tube([(0, 0, z) for z in (-0.1, 0.0, 0.14, 0.2, 0.34, 0.40)], [0.62, 0.62, 0.52, 0.36, 0.34, 0.44], 20), tube([(0, 0, z) for z in (1.72, 1.78, 1.95, 2.25, 2.40, 2.62)], [0.44, 0.80, 0.74, 0.20, 0.10, 0.10], 20)]; warm.append(tube([(0, 0, z) for z in (0.40, 0.5, 1.6, 1.72)], [0.20, 0.25, 0.25, 0.20], 14))
    t = np.linspace(0, 1, 150); cu.append(tube(np.c_[0.36 * np.cos(t * TAU * 7), 0.36 * np.sin(t * TAU * 7), 0.45 + 1.22 * t], [0.045] * 150, 6)); cu += [tube([(math.cos(a) * 0.42, math.sin(a) * 0.42, 0.34), (math.cos(a) * 0.46, math.sin(a) * 0.46, 1.78)], [0.035, 0.035], 6) for a in (0.4, 1.97, 3.54, 5.11)] + [ring((0, 0, 0.95), 0.66, 0.030, "z", 30)] + [tube([(0.44 * math.cos(a), 0.44 * math.sin(a), 0.95), (0.66 * math.cos(a), 0.66 * math.sin(a), 0.95)], [0.02, 0.02], 5) for a in (0.4, 1.97, 3.54, 5.11)]
    blue.append(ring((0, 0, 1.80), 0.795, 0.022, "z", 36)); mitts = [tube([(0.66 * math.cos(a), 0.66 * math.sin(a), z) for z in (0.97, 0.92, 0.80, 0.72)], [0.03, 0.06, 0.075, 0.02], 8) for a in (0.9, 1.15, 2.7, 4.3, 4.5)]
    cap_ = tube([(0, 0, z) for z in (1.90, 1.99, 2.14, 2.30, 2.36)], [0.77, 0.76, 0.48, 0.22, 0.12], 20)
    return merge("stove", [solid("c", *pile(cu), 0, "cu"), solid("t", *pile(tin), 0, "tin"), solid("w", *pile(warm), 0, "lamp"), solid("b", *pile(blue), 0, "blue"), solid("m", *pile(mitts), 0, "pelt"), solid("s", *cap_, 0, "frosted", lambda q: np.ones((q.shape[1], 3)) * WHITE)])

def eardish():
    """An ear for the sky: a dish of copper ribs and mesh 4 m across on timber legs, looking up to -y."""
    R = A([(1, 0, 0), (0, math.cos(0.8), -math.sin(0.8)), (0, math.sin(0.8), math.cos(0.8))]); o = A((0, 0, 2.5)); at = lambda r, a: tuple(R @ A((r * math.cos(a), r * math.sin(a), 0.16 * r * r)) + o); tip = tuple(R @ A((0, 0, 1.5)) + o)
    cu, wood, tin, blue = [], [], [], []
    for k in range(16): a = k / 16 * TAU; cu.append(tube([at(r, a) for r in (0.1, 0.7, 1.4, 2.0)], [0.035, 0.03, 0.028, 0.025], 5))
    for r, w in ((0.5, 0.018), (1.0, 0.018), (1.5, 0.018), (2.0, 0.045)): cu.append(tube([at(r, a) for a in np.linspace(0, TAU, 41)], [w] * 41, 5, ends=False))
    v, q = [], []
    for i, r in enumerate((0.05, 0.7, 1.35, 1.97)):
        for k in range(24): v.append(tuple(A(at(r, k / 24 * TAU)) - R @ A((0, 0, 0.02))))
    for i in range(3):
        for k in range(24): a, b, c, d = i * 24 + k, i * 24 + (k + 1) % 24, i * 24 + 24 + (k + 1) % 24, i * 24 + 24 + k; q += [(a, b, c), (a, c, d), (a, c, b), (a, d, c)]
    # (its two faces a little apart, or each shades the other black)
    v = A(v); q = A(q); up = q[(np.arange(len(q)) % 4) < 2]; down = q[(np.arange(len(q)) % 4) > 1]; f0 = np.cross(v[up[:, 1]] - v[up[:, 0]], v[up[:, 2]] - v[up[:, 0]]).sum(0) @ (R @ A((0, 0, 1))) > 0
    tin.append((v + R @ A((0, 0, 0.03 if f0 else -0.03)), up)); tin.append((v - R @ A((0, 0, 0.03 if f0 else -0.03)), down)); cu += [tube([at(1.9, a), tip], [0.025, 0.02], 5) for a in (0.5, 2.64, 4.71)]; blue.append(tube([tuple(A(tip) + R @ A((0, 0, d))) for d in (-0.16, -0.14, 0.06, 0.16)], [0.02, 0.09, 0.09, 0.01], 10))
    wood += [beam((math.cos(a) * 1.25, math.sin(a) * 1.25, -0.15), (math.cos(a) * 0.12, math.sin(a) * 0.12, 2.35), 0.09) for a in (0.52, 1.57, 2.62, 4.19, 5.24)] + [beam((math.cos(a) * 0.85, math.sin(a) * 0.85, 0.75), (math.cos(b) * 0.85, math.sin(b) * 0.85, 0.75), 0.05) for a, b in ((0.52, 1.57), (1.57, 2.62), (2.62, 4.19), (4.19, 5.24), (5.24, 6.80))]
    tin.append(tube([(0, 0, z) for z in (2.2, 2.25, 2.45, 2.5)], [0.1, 0.26, 0.26, 0.1], 14))
    return merge("eardish", [solid("c", *pile(cu), 0, "cu"), solid("w", *pile(wood), 0, "post", grainy(0.5)), solid("t", *pile(tin), 0, "tin"), solid("b", *pile(blue), 0, "blue"), drift_(1.0, 6)])

def dynamo():
    """A machine somebody's built out of a boiler and a mill: a drum on its side, a big toothed wheel, a smaller, pipes, gauges. 2.4 m."""
    cu, tin, wood, blue = [], [], [], []
    cu.append(tube([(x, 0, 1.0) for x in (-1.22, -1.2, -1.05, 1.05, 1.2, 1.22)], [0.1, 0.52, 0.66, 0.66, 0.52, 0.1], 26)); tin += [ring((x, 0, 1.0), 0.68, 0.04, "x", 30) for x in (-0.9, -0.3, 0.3, 0.9)]
    for x in (-0.8, 0.8): wood += [beam((x, -0.75, 0.2), (x, 0.75, 0.2), 0.14), beam((x, -0.62, 0.15), (x, -0.62, 0.8), 0.10), beam((x, 0.62, 0.15), (x, 0.62, 0.8), 0.10)]
    def gear(c, r, n): tin.append(ring(c, r, 0.07, "x", 40)); cu.append(tube([(c[0] - 0.12, c[1], c[2]), (c[0] + 0.12, c[1], c[2])], [0.13, 0.13], 12)); [tin.append(tube([(c[0], c[1] + r * 1.13 * math.cos(a), c[2] + r * 1.13 * math.sin(a)), (c[0], c[1] + r * math.cos(a), c[2] + r * math.sin(a))], [0.035, 0.05], 5)) for a in np.linspace(0, TAU, n, endpoint=False)]; [tin.append(tube([(c[0], c[1], c[2]), (c[0], c[1] + r * math.cos(a), c[2] + r * math.sin(a))], [0.05, 0.035], 5)) for a in np.linspace(0, TAU, 6)[:-1]]
    gear((1.42, 0.0, 1.0), 0.82, 24); gear((1.42, -1.16, 0.62), 0.36, 11); cu += [tube([(-0.5, 0, 1.6), (-0.5, 0, 2.2), (-0.5, 0.25, 2.4), (-0.5, 0.9, 2.4), (-0.5, 1.05, 2.2), (-0.5, 1.05, 0.0)], [0.08] * 6, 9), tube([(0.5, 0, z) for z in (1.6, 2.3, 2.32, 2.5, 2.52)], [0.11, 0.11, 0.2, 0.2, 0.05], 12), tube([(0, -0.62, 1.15), (0, -0.80, 1.2)], [0.17, 0.17], 14), tube([(-0.55, -0.60, 1.15), (-0.55, -0.74, 1.2)], [0.11, 0.11], 12)]
    blue += [tube([(0, -0.79, 1.198), (0, -0.815, 1.204)], [0.13, 0.13], 14), tube([(-0.55, -0.735, 1.198), (-0.55, -0.755, 1.204)], [0.08, 0.08], 12), ring((0, 0, 1.0), 0.685, 0.022, "x", 34)]
    snow = tube([(x, 0.02, 1.56) for x in (-1.0, -0.9, 0.0, 0.25)], [0.05, 0.22, 0.26, 0.05], 10)
    return merge("dynamo", [solid("c", *pile(cu), 0, "cu"), solid("t", *pile(tin), 0, "tin"), solid("w", *pile(wood), 0, "post", grainy(0.5)), solid("b", *pile(blue), 0, "blue"), solid("s", *snow, 0, "frosted", lambda q: np.ones((q.shape[1], 3)) * WHITE), drift_(0.9, 7)])

def snowman():
    f = lambda p: join(join(egg(p, (0, 0, 0.30), (0.40, 0.40, 0.36)), egg(p, (0, 0, 0.78), (0.28, 0.27, 0.26)), 0.03), egg(p, (0, 0, 1.13), (0.19, 0.19, 0.18)), 0.02) - 0.014 * noise(p, 0.12, 23)
    o = [clay("s", f, (-0.46, -0.46, -0.08), (0.46, 0.46, 1.34), 0.0125, 4000, "pack", lambda q: WHITE[None, :] * (0.97 + 0.05 * noise(q, 0.1, 24))[:, None], 1)]
    bits = [tube([(s * 0.07, -0.168, 1.18), (s * 0.07, -0.19, 1.18)], [0.022, 0.016], 7) for s in (-1, 1)] + [tube([(0, -0.262, z), (0, -0.285, z)], [0.024, 0.016], 7) for z in (0.68, 0.79, 0.90)] + [tube([(0, 0, 1.26), (0, 0, 1.29)], [0.24, 0.24], 18), tube([(0, 0, 1.28), (0, 0, 1.50)], [0.15, 0.16], 18), tube([(0, 0, 1.49), (0, 0, 1.51)], [0.16, 0.001], 18)]
    arms = [tube([(s * 0.24, 0, 0.86), (s * 0.46, -0.05, 1.02), (s * 0.66, -0.05, 1.20)], [0.018, 0.014, 0.006], 5) for s in (-1, 1)] + [tube([(s * 0.50, -0.05, 1.05), (s * 0.62, -0.12, 1.06)], [0.012, 0.005], 4) for s in (-1, 1)]
    scarf = [ring((0, 0, 0.99), 0.185, 0.045, "z", 20, 8), tube([(0.12, -0.17, 0.98), (0.15, -0.26, 0.80), (0.14, -0.28, 0.66)], [0.045, 0.042, 0.05], 7)]
    return merge("snowman", o + [solid("c", *pile(bits), 0, "coal"), solid("a", *pile(arms), 0, "post"), solid("f", *pile(scarf), 0, "crimson"), solid("n", *tube([(0, -0.17, 1.12), (0, -0.40, 1.10)], [0.030, 0.003], 7), 0, "carrot")])

def icebreaker():
    """Frostbite's ferry, 3.4 m long here: broad, high in the bow, its stem and fore-foot cased in iron to ride up on the ice and break it."""
    wide = lambda y: curve([(-1.78, 0.03), (-1.45, 0.24), (-0.95, 0.44), (-0.2, 0.52), (0.8, 0.50), (1.40, 0.42), (1.60, 0.38)], y)[0]
    deck = lambda y: 0.52 + 0.34 * np.clip(-(y + 0.35) / 1.3, 0, 1.2) ** 2 + 0.08 * np.clip((y - 0.6) / 1.0, 0, 1)
    keel = lambda y: -0.34 + 0.80 * np.clip(-(y + 0.70) / 1.05, 0, 1.2) ** 1.5
    def hull(p):
        x, y, z = np.abs(p[0]), p[1], p[2]; t = np.clip((z - keel(y)) / np.maximum(deck(y) - keel(y), 0.05), 0, 1.3); w = wide(y) * (0.42 + 0.58 * t ** 0.5)
        d = np.maximum(np.maximum(x - w, keel(y) - z), np.maximum(z - deck(y) - 0.12, np.abs(y + 0.09) - 1.69))
        d = np.maximum(d, -np.maximum(np.maximum(x - w + 0.045, deck(y) - z), np.abs(y + 0.06) - 1.60)); lap = np.abs((z * 11) % 1 - 0.5)
        return d + 0.010 * smooth(0.36, 0.48, lap) - 0.003 * noise(p, 0.05, 3)
    iron_ = lambda p: np.maximum(hull(p) - 0.022, np.maximum(p[1] + 0.92 + 0.5 * np.maximum(p[2] - 0.35, 0), p[2] - 0.66)) 
    o = [clay("h", hull, (-0.60, -1.84, -0.40), (0.60, 1.66, 1.10), 0.0170, 13000, "plank", grainy(0.35), 0), clay("i", iron_, (-0.56, -1.86, -0.30), (0.56, -0.86, 0.80), 0.0165, 4000, "iron", grainy(0.3), 0)]
    wood, iron, gold, lit = [], [], [], []
    for s in (-1, 1):
        wood.append(tube([(s * float(wide(y)), y, float(deck(y)) + 0.13) for y in np.linspace(-1.70, 1.55, 15)], [0.030] * 15, 6))
        for y in np.linspace(-1.5, -0.95, 4): iron.append(tube([(s * (float(wide(y)) * 0.86 + 0.02), y, 0.30), (s * (float(wide(y)) * 0.86 + 0.05), y, 0.30)], [0.022, 0.012], 6))
    house = lambda p: np.minimum(box(p, (0, 0.55, 0.84), (0.30, 0.42, 0.30), 0.02), np.maximum(box(p, (0, 0.55, 1.20), (0.38, 0.52, 0.045), 0.02), -9.0)) + 0.006 * smooth(0.36, 0.48, np.abs((p[2] * 12) % 1 - 0.5))
    o.append(clay("c", house, (-0.42, -0.02, 0.50), (0.42, 1.10, 1.28), 0.0150, 3600, "plank", lambda q: np.where((q[2] > 1.14)[:, None], A((1.6, 1.6, 1.6)), A((1.25, 1.15, 1.05))), 0))
    iron.append(tube([(0.16, 0.80, z) for z in (1.2, 1.72, 1.74, 1.80)], [0.055, 0.055, 0.085, 0.085], 12)); wood.append(tube([(0, -0.35, 0.5), (0, -0.35, 1.9)], [0.045, 0.028], 9)); wood.append(tube([(0, -0.35, 1.75), (0, -1.40, 1.22)], [0.018, 0.018], 5))
    for x, y in ((-0.305, 0.40), (-0.305, 0.72), (0.305, 0.40), (0.305, 0.72)): lit.append(tube([(x - 0.01 * np.sign(x), y, 0.92), (x + 0.008 * np.sign(x), y, 0.92)], [0.075, 0.075], 4))
    lit.append(tube([(0, -1.56, z) for z in (1.16, 1.19, 1.30, 1.33)], [0.03, 0.06, 0.06, 0.02], 9)); iron += [tube([(0, -1.56, 0.98), (0, -1.56, 1.16)], [0.02, 0.02], 6), tube([(0, -1.56, z) for z in (1.33, 1.36, 1.42)], [0.075, 0.07, 0.01], 9)]
    gold.append(ring((0, 1.02, 0.86), 0.13, 0.016, "y", 20)); gold += [tube([(0, 1.02, 0.86), (math.cos(a) * 0.17, 1.02, 0.86 + math.sin(a) * 0.17)], [0.012, 0.010], 5) for a in np.linspace(0, TAU, 7)[:-1]]
    return merge("icebreaker", o + [solid("w", *pile(wood), 0, "post", grainy(0.3)), solid("n", *pile(iron), 0, "iron"), solid("g", *pile(gold), 0, "gold"), solid("l", *pile(lit), 0, "lamp")])

def snowpine_afar():
    v, t = [], []
    for z, r, h, o in ((0.34, 1.02, 1.05, 0.0), (1.00, 0.76, 0.98, 0.4), (1.68, 0.50, 0.90, 0.1), (2.28, 0.28, 0.74, 0.5)):
        k = len(v); n = 9
        for i in range(n): a = (i + o) / n * TAU; w = r * (1.0 if i % 2 else 0.82); v.append((w * math.cos(a), w * math.sin(a), z - 0.06 * (i % 2)))
        v += [(0, 0, z + h), (0, 0, z + 0.18)]
        for i in range(n): j = (i + 1) % n; t += [(k + i, k + j, k + n), (k + j, k + i, k + n + 1)]
    k = len(v); v += [(0.09, 0, -0.1), (-0.05, 0.08, -0.1), (-0.05, -0.08, -0.1), (0, 0, 1.0)]; t += [(k, k + 1, k + 3), (k + 1, k + 2, k + 3), (k + 2, k, k + 3)]
    # (each skirt: snow over the top of it, green at its hem)
    def paint(q):
        w = np.hypot(q[0], q[1]); return np.where((w > 0.12)[:, None], A((0.62, 0.78, 0.76)), A((1.45, 1.50, 1.50)))
    return merge("snowpine_afar", [solid("t", A(v, float), A(t), 0, "fir", paint)])

AFAR = {"snowpine": snowpine_afar}
MORE = [(snowpine, 512, 1300, 230, "snowpine"), (snowcrag, 512, 1500, 300, "snowcrag"), (snowrock, 256, 700, 120, "snowrock"), (icespire, 512, 1300, 260, "icespire"), (floe, 512, 700, 130, "floe"), (floe2, 512, 700, 130, "floe2"), (igloo, 512, 1700, 260, "igloo"),
        (bearpost, 512, 2000, 340, "bearpost"), (mammoth, 1024, 3600, 620, "mammoth"), (sled, 512, 1700, 260, "sled"), (menhir, 512, 1200, 180, "menhir"), (candle, 512, 1500, 240, "candle"), (telescope, 512, 2600, 420, "telescope"), (snowman, 256, 1300, 260, "snowman"), (icebreaker, 1024, 4200, 640, "icebreaker"),
        (windmast, 512, 1100, 240, "windmast"), (stove, 256, 1500, 260, "stove"), (eardish, 512, 1900, 300, "eardish"), (dynamo, 512, 1900, 300, "dynamo")]
