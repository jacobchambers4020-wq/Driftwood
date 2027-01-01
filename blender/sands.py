"""More of the West Sea's: what stands on the second eight isles. A ship on wheels, a mine's headframe and its carts, barrel cactus and
prickly pear, black glass, a brass model of the heavens, a dyer's vat and his drying racks, and the top of a tower the sand's nearly had.
Built and joined by desert.py (`python3 blender/desert.py landship --join`). Our own designs.
"""
from desert import *

LOOKS.update({
    # (sail, cloth and dye are left pale: each takes the colour it's given)
    "sail": ((0.80, 0.79, 0.74), 0.9, 0.0, "linen"), "dye": ((0.82, 0.82, 0.82), 0.12, 0.0, None), "plank": ((0.40, 0.25, 0.13), 0.85, 0.0, "hair"), "brass": ((0.88, 0.58, 0.17), 0.30, 0.25, None),
    "obsidian": ((0.035, 0.030, 0.050), 0.10, 0.0, None), "ore": ((0.25, 0.20, 0.16), 0.9, 0.0, "stone"), "pear": ((0.17, 0.30, 0.13), 0.6, 0.0, "skin"), "fruit": ((0.50, 0.05, 0.12), 0.5, 0.0, None), "yolk": ((0.82, 0.50, 0.04), 0.7, 0.0, None),
    "roof": ((0.04, 0.24, 0.27), 0.3, 0.0, None),
})

def beam(a, b, w=0.03): return tube([a, b], [w * 1.3, w * 1.3], 4)
def ring(c, r, w, axis="x", n=36, segs=7):
    o = []
    for a in np.linspace(0, TAU, n + 1):
        u, v = r * math.cos(a), r * math.sin(a)
        o.append((c[0], c[1] + u, c[2] + v) if axis == "x" else (c[0] + u, c[1], c[2] + v) if axis == "y" else (c[0] + u, c[1] + v, c[2]))
    return tube(o, [w] * len(o), segs, ends=False)
def grid(f, n, m, thick):
    """A sheet of cloth from f(u, v), both its sides."""
    v, t = [], []
    for s in (0, 1):
        k = len(v)
        for i in range(n + 1):
            for j in range(m + 1): v.append(A(f(i / n, j / m), float) + A((0, thick * s, 0)))
        for i in range(n):
            for j in range(m):
                a, b, c, d = k + i * (m + 1) + j, k + (i + 1) * (m + 1) + j, k + (i + 1) * (m + 1) + j + 1, k + i * (m + 1) + j + 1
                t += [(a, b, c), (a, c, d)] if s else [(a, c, b), (a, d, c)]
    return A(v), A(t)
grainy = lambda s=0.25: (lambda q: (1 - s * smooth(0.0, 0.9, noise(q, 0.12, 5)) + 0.10 * noise(q, 0.03, 6))[:, None] * np.ones(3))

def landship():
    """A ship that sails on sand: 3 m long, four wheels as high as its deck, one mast with a square sail and a jib."""
    wide = lambda y: curve([(-1.5, 0.02), (-1.30, 0.17), (-0.9, 0.31), (-0.2, 0.36), (0.7, 0.35), (1.20, 0.30), (1.34, 0.28)], y)[0]
    deck = lambda y: 0.86 + 0.16 * np.clip(np.abs(y) / 1.4, 0, 1.2) ** 2 + 0.20 * smooth(0.74, 0.80, y)
    def hull(p):
        x, y, z = np.abs(p[0]), p[1], p[2]
        t = np.clip((z - 0.52) / np.maximum(deck(y) - 0.52, 0.05), 0, 1.3)
        w = wide(y) * (0.55 + 0.45 * np.sqrt(np.clip(t, 0, 1)))
        keel = 0.50 + 0.30 * smooth(-0.9, -1.5, y)
        d = np.maximum(np.maximum(x - w, keel - z), np.maximum(z - deck(y) - 0.10, np.abs(y + 0.08) - 1.42))
        d = np.maximum(d, -np.maximum(np.maximum(x - w + 0.035, deck(y) - z), np.abs(y + 0.04) - 1.35))
        lap = np.abs(((z - 0.05 * y * y * 0.3) * 13) % 1 - 0.5)
        return d + 0.010 * smooth(0.36, 0.48, lap) - 0.003 * noise(p, 0.05, 3)
    o = [clay("h", hull, (-0.42, -1.54, 0.44), (0.42, 1.40, 1.36), 0.0135, 15000, "plank", grainy(0.35), 0)]
    wood, iron, rope_, gold = [], [], [], []
    for y in (-0.84, 0.80):
        wood.append(beam((-0.60, y, 0.44), (0.60, y, 0.44), 0.038))
        for s in (-1, 1):
            c = (s * 0.56, y, 0.44)
            for e in (-0.045, 0.045): wood.append(ring((c[0] + e, y, 0.44), 0.40, 0.030))
            iron.append(ring(c, 0.435, 0.016)); iron.append(ring((c[0], y, 0.44), 0.09, 0.05, n=14))
            for k in range(10): a = k * TAU / 10; wood.append(tube([(c[0], y + 0.06 * math.cos(a), 0.44 + 0.06 * math.sin(a)), (c[0], y + 0.40 * math.cos(a), 0.44 + 0.40 * math.sin(a))], [0.030, 0.019], 6))
            wood.append(beam((s * 0.30, y, 0.44), (s * 0.24, y * 0.86, 0.62), 0.03))
    wood += [tube([(0, -0.20, 0.6), (0, -0.20, 2.0), (0, -0.20, 3.10)], [0.050, 0.042, 0.022], 9), tube([(0, -1.34, 1.06), (0, -2.02, 1.40)], [0.040, 0.016], 8), tube([(-0.78, -0.27, 2.72), (0, -0.27, 2.76), (0.78, -0.27, 2.72)], [0.016, 0.032, 0.016], 7), tube([(-0.68, -0.27, 1.30), (0.68, -0.27, 1.30)], [0.020, 0.020], 7)]
    wood += [tube([(0, 1.30, 1.06), (0, 0.98, 1.30)], [0.020, 0.016], 6)]
    for s in (-1, 1):
        for i in range(12): y = -1.16 + 0.205 * i; w = float(wide(A([y]))[0]); z = float(deck(A([y]))[0]); wood.append(tube([(s * (w - 0.02), y, z + 0.08), (s * (w - 0.02), y, z + 0.22)], [0.012, 0.012], 5))
        rail = [(s * (float(wide(A([y]))[0]) - 0.02), y, float(deck(A([y]))[0]) + 0.23) for y in np.linspace(-1.25, 1.22, 20)]; wood.append(tube(rail, [0.019] * 20, 6))
        for k in (-0.22, 0.0, 0.22): rope_.append(tube([(s * 0.34, 0.05 + k, 1.02), (0, -0.20, 2.66)], [0.007, 0.007], 5))
        for z in np.linspace(1.2, 2.3, 8): f = (z - 1.02) / 1.64; rope_.append(tube([(s * 0.34 * (1 - f), (0.27) * (1 - f) - 0.20 * f, z), (s * 0.34 * (1 - f), -0.17 * (1 - f) - 0.20 * f, z)], [0.005, 0.005], 4))
    rope_ += [tube([(0, -2.0, 1.39), (0, -0.21, 2.95)], [0.006, 0.006], 5), tube([(0, 1.26, 1.25), (0, -0.19, 3.0)], [0.006, 0.006], 5)]
    o.append(solid("w", *pile(wood), 0, "plank", grainy(0.3))); o.append(solid("i", *pile(iron), 0, "iron")); o.append(solid("r", *pile(rope_), 0, "basket"))
    main = lambda u, v: ((u - 0.5) * (1.34 + 0.14 * v), -0.29 - 0.30 * math.sin(math.pi * u) ** 0.7 * math.sin(math.pi * (0.12 + 0.80 * (1 - v))) ** 0.8, 1.33 + 1.38 * v - 0.05 * math.sin(math.pi * u) * (1 - v))
    jib = lambda u, v: (0.10 * math.sin(math.pi * u) * (1 - v), -1.90 + 1.55 * (u * (1 - v) + v * 0.985), 1.36 + (0.02 * u) * (1 - v) + v * 1.50 - 0.12 * math.sin(math.pi * u) * (1 - v))
    stripes = lambda q: np.where((np.abs(((q[0] * 2.6 + 0.5) % 1) - 0.5) < 0.16)[:, None], A([0.50, 0.50, 0.50]), np.ones(3)) * (1 - 0.12 * np.abs(noise(q, 0.2, 4)))[:, None]
    o.append(solid("s", *grid(main, 16, 14, 0.012), 0, "sail", stripes)); o.append(solid("j", *grid(jib, 10, 12, 0.010), 0, "sail", None))
    lamp_ = [tube([(0, 1.38, z) for z in (1.28, 1.30, 1.44, 1.47, 1.53)], [0.02, 0.06, 0.07, 0.07, 0.01], 8), tube([(0, -1.52, 1.00), (0, -1.62, 1.08), (0, -1.70, 1.02)], [0.07, 0.06, 0.012], 9)]
    o.append(solid("g", *pile(lamp_), 0, "gold"))
    return merge("landship", o)

def headframe():
    """A timber tower over a mine's mouth, 4 m tall: a wheel at the top, a bucket on its rope, a winding drum behind."""
    w, iron = [], []
    top = 3.30
    legs = [((-0.62, -0.62), (-0.26, -0.26)), ((0.62, -0.62), (0.26, -0.26)), ((-0.62, 0.62), (-0.26, 0.26)), ((0.62, 0.62), (0.26, 0.26))]
    at = lambda l, z: tuple(l[0][i] + (l[1][i] - l[0][i]) * z / top for i in (0, 1)) + (z,)
    for l in legs: w.append(beam(at(l, -0.1), at(l, top), 0.055))
    for a, b in ((0, 1), (1, 3), (3, 2), (2, 0)):
        for z in (0.70, 1.55, 2.40, 3.28): w.append(beam(at(legs[a], z), at(legs[b], z), 0.035))
        for z0, z1 in ((0.70, 1.55), (1.55, 2.40), (2.40, 3.28)): w.append(beam(at(legs[a], z0), at(legs[b], z1), 0.022)); w.append(beam(at(legs[b], z0), at(legs[a], z1), 0.022))
    # its back stays, to the winding house
    for s in (-1, 1): w.append(beam((s * 0.30, 2.05, 0.0), (s * 0.20, 0.24, top), 0.05))
    for z in (0.9, 1.9): f = 1 - z / top; w.append(beam((-0.30 * f - 0.20 * (1 - f), 2.05 * f + 0.24 * (1 - f), z), (0.30 * f + 0.20 * (1 - f), 2.05 * f + 0.24 * (1 - f), z), 0.03))
    for s in (-1, 1): w.append(beam((s * 0.16, -0.40, top + 0.05), (s * 0.16, 0.42, top + 0.05), 0.045)); w.append(beam((s * 0.16, -0.05, top), (s * 0.16, -0.05, top + 0.52), 0.04))
    c = (0, -0.05, top + 0.50)
    for e in (-0.03, 0.03): iron.append(ring((e, c[1], c[2]), 0.44, 0.022))
    for k in range(8): a = k * TAU / 8; iron.append(tube([c, (0, c[1] + 0.44 * math.cos(a), c[2] + 0.44 * math.sin(a))], [0.018, 0.014], 5))
    iron.append(tube([(-0.24, c[1], c[2]), (0.24, c[1], c[2])], [0.030, 0.030], 8))
    # the drum
    for s in (-1, 1): iron.append(ring((s * 0.34, 2.20, 0.50), 0.30, 0.025)); w.append(beam((s * 0.44, 1.96, 0), (s * 0.42, 2.20, 0.52), 0.04)); w.append(beam((s * 0.44, 2.44, 0), (s * 0.42, 2.20, 0.52), 0.04))
    w.append(tube([(-0.44, 2.20, 0.50), (0.44, 2.20, 0.50)], [0.20, 0.20], 12))
    r = [tube([(0, c[1] - 0.44, c[2]), (0, c[1] - 0.44, 1.30)], [0.012, 0.012], 5), tube([(0, c[1] + 0.30, c[2] + 0.32), (0, 2.10, 0.70)], [0.012, 0.012], 5)] + [ring((x, 2.20, 0.50), 0.215, 0.014, n=18, segs=5) for x in np.linspace(-0.28, 0.28, 14)]
    b = pot((0, c[1] - 0.44, 0.86), [(0, 0.13), (0.02, 0.16), (0.32, 0.20), (0.34, 0.21), (0.335, 0.18), (0.26, 0.17)], "plank", (), 14)
    lumps = lambda p: np.minimum.reduce([egg(p, (0.07 * math.cos(k * 2.4), c[1] - 0.44 + 0.07 * math.sin(k * 2.4), 1.15 + 0.02 * k), (0.085, 0.075, 0.065)) for k in range(4)]) + 0.02 * noise(p, 0.06, 8)
    # a collar of planks round the mouth, a little roof over the top, a ladder
    for s in (-1, 1): w += [box_mesh((s * 0.50, 0, 0.10), (0.05, 0.55, 0.14)), box_mesh((0, s * 0.50, 0.10), (0.45, 0.05, 0.14))]
    for s in (-1, 1): w.append(beam((0.68 + s * 0.0, s * 0.11, 0.0), (0.33, s * 0.11, top), 0.018))
    for i in range(16): z = 0.15 + i * 0.2; x = 0.68 - 0.35 * z / top; w.append(tube([(x, -0.12, z), (x, 0.12, z)], [0.014, 0.014], 5))
    roof = [pile([tube([(s * 0.48, -0.62, top + 0.98), (s * 0.48, 0.56, top + 0.98)], [0.02, 0.02], 4)]) for s in (-1, 1)]
    for s in (-1, 1):
        for k in range(9): y = -0.62 + 0.148 * k; w.append(tube([(s * 0.50, y, top + 0.96), (0, y, top + 1.20)], [0.072, 0.072], 4, 0.22, (0, 0, 1)))
    for s in (-1, 1): w.append(beam((s * 0.18, 0.42, top), (s * 0.18, 0.42, top + 1.1), 0.03)); w.append(beam((s * 0.18, -0.52, top), (s * 0.18, -0.52, top + 1.1), 0.03))
    return merge("headframe", [solid("w", *pile(w + roof), 0, "plank", grainy(0.4)), solid("i", *pile(iron), 0, "iron"), solid("r", *pile(r), 0, "basket"), b, clay("o", lumps, (-0.25, c[1] - 0.7, 1.0), (0.25, c[1] - 0.18, 1.36), 0.014, 900, "ore", None, 0)])

def minecart():
    """A tub on four wheels, heaped with rock that has gold in it. 1.2 m long."""
    f = lambda p: np.maximum(np.maximum(np.maximum(np.abs(p[0]) - 0.24 - 0.13 * (p[2] - 0.3), np.abs(p[1]) - 0.44 - 0.16 * (p[2] - 0.3)), np.maximum(0.28 - p[2], p[2] - 0.80)), -np.maximum(np.maximum(np.abs(p[0]) - 0.20 - 0.13 * (p[2] - 0.3), np.abs(p[1]) - 0.40 - 0.16 * (p[2] - 0.3)), 0.34 - p[2])) + 0.006 * smooth(0.38, 0.48, np.abs((p[2] * 9) % 1 - 0.5))
    o = [clay("t", f, (-0.36, -0.58, 0.24), (0.36, 0.58, 0.84), 0.0115, 5200, "plank", grainy(0.4), 0)]
    iron = [ring((s * 0.27, y, 0.17), 0.14, 0.030, n=20) for s in (-1, 1) for y in (-0.27, 0.27)] + [tube([(s * 0.30, y, 0.17), (s * 0.22, y, 0.17)], [0.11, 0.11], 14) for s in (-1, 1) for y in (-0.27, 0.27)] + [tube([(-0.30, y, 0.17), (0.30, y, 0.17)], [0.026, 0.026], 7) for y in (-0.27, 0.27)]
    for y in (-0.48, 0.48): iron.append(tube([(0, y, 0.30), (0, y * 1.24, 0.28)], [0.03, 0.035], 8))
    for y in (-0.30, 0.0, 0.30):
        for s in (-1, 1): iron.append(tube([(s * 0.245, y, 0.28), (s * 0.315, y, 0.82)], [0.016, 0.016], 4, 0.5, (1, 0, 0)))
    for z, k in ((0.80, 1.0), (0.34, 0.80)):
        a, b = 0.318 * k if k < 1 else 0.312, 0.535 if k == 1 else 0.455
        iron += [tube([(a * sx, b * sy, z), (a * ex, b * ey, z)], [0.018, 0.018], 4) for sx, sy, ex, ey in ((-1, -1, 1, -1), (1, -1, 1, 1), (1, 1, -1, 1), (-1, 1, -1, -1))]
    o.append(solid("i", *pile(iron), 0, "iron"))
    r = np.random.default_rng(4); c = [(r.uniform(-0.19, 0.19), r.uniform(-0.38, 0.38), 0.74 + r.uniform(0, 0.10), r.uniform(0.09, 0.15)) for _ in range(22)]
    heap = lambda p: np.minimum.reduce([egg(p, k[:3], (k[3], k[3] * 0.85, k[3] * 0.75)) for k in c]) + 0.028 * noise(p, 0.07, 9) + 0.012 * noise(p, 0.03, 10)
    o.append(clay("o", heap, (-0.36, -0.56, 0.58), (0.36, 0.56, 1.00), 0.0125, 4200, "ore", None, 0))
    nug = []
    for k in c:
        for _ in range(2): d = r.normal(size=3); d[2] = abs(d[2]) + 0.4; d /= np.linalg.norm(d); q = A(k[:3]) + d * A((k[3], k[3] * 0.85, k[3] * 0.75)) * 0.97; nug.append(tube([q - d * 0.01, q + d * 0.012, q + d * 0.026], [0.030, 0.026, 0.006], 5))
    o.append(solid("g", *pile(nug), 0, "gold", shade=False))
    return merge("minecart", o)

def barrel():
    """A round ribbed cactus 1 m across with a crown of yellow flowers, three young ones at its foot."""
    balls = [((0, 0, 0.42), 0.50, 22), ((0.52, -0.22, 0.17), 0.23, 15), ((-0.46, -0.30, 0.13), 0.18, 13), ((0.30, 0.50, 0.15), 0.20, 14)]
    def f(p):
        d = None
        for c, r, n in balls:
            x, y, z = p[0] - c[0], p[1] - c[1], (p[2] - c[2]) / 0.96
            l = np.sqrt(x * x + y * y + z * z); a = np.arctan2(y, x)
            e = (l - r * (1 - 0.11 * np.abs(np.sin(a * n / 2)) * smooth(0.0, 0.5, np.hypot(x, y) / r)) + 0.07 * r * smooth(0.25, 0.0, np.hypot(x, y) / r) * (z > 0)) * 0.9
            d = e if d is None else np.minimum(d, e)
        return d
    o = [clay("g", f, (-0.70, -0.60, -0.08), (0.80, 0.76, 0.96), 0.0125, 15000, "green", lambda q: (0.82 + 0.35 * smooth(0.2, 0.9, q[2]) + 0.1 * noise(q, 0.2, 3))[:, None] * A([1.0, 1.0, 0.9]), 1)]
    sp, fl = [], []
    for c, r, n in balls:
        for k in range(n):
            a = (k + 0.0) * TAU / n
            for i in range(9 if r > 0.4 else 5):
                e = -0.35 + 1.55 * i / (8 if r > 0.4 else 4); d = A((math.cos(a) * math.cos(e), math.sin(a) * math.cos(e), math.sin(e) * 0.96)); q = A(c) + d * r
                for j in (-0.5, 0, 0.5): sp.append(tube([q, q + (d + j * A((-math.sin(a), math.cos(a), 0.3))) * r * 0.13], [0.0045, 0.001], 3, ends=False))
        for k in range(11 if r > 0.4 else 5):
            a = k * 2.4; l = r * (0.16 + 0.018 * k); q = A((c[0] + l * math.cos(a), c[1] + l * math.sin(a), c[2] + 0.96 * math.sqrt(r * r - l * l) - 0.01))
            for j in range(8): e = j / 8 * TAU; s = r * 0.15; fl.append(tube([q, q + A((math.cos(e) * s * 0.5, math.sin(e) * s * 0.5, s * 0.8)), q + A((math.cos(e) * s, math.sin(e) * s, s * 1.05))], [s * 0.15, s * 0.28, s * 0.04], 5, 0.35))
    return merge("barrel", o + [solid("t", *pile(sp), 0, "thorn"), solid("f", *pile(fl), 0, "yolk")])

def pear():
    """Prickly pear: flat green pads growing out of one another, red fruit along their edges. 1.4 m tall."""
    r = np.random.default_rng(12); pads = []
    def grow(at, up, face, s, deep):
        up = A(up, float); up /= np.linalg.norm(up); face = A(face, float); face -= up * face.dot(up); face /= np.linalg.norm(face)
        pads.append((A(at, float) + up * s * 0.95, up, face, s))
        if deep == 0: return
        for k in range(r.integers(2, 4)):
            a = (-0.8 + 0.8 * k if deep else 0) + r.uniform(-0.25, 0.25); side = np.cross(up, face); d = up * math.cos(a) + side * math.sin(a)
            grow(A(at) + up * s * 0.95 + (up * math.cos(a) * 0.93 + side * math.sin(a) * 0.70) * s, d + A((0, 0, 0.35)) + r.normal(size=3) * 0.12, face + r.normal(size=3) * 0.55, s * r.uniform(0.68, 0.86), deep - 1)
    for x, a in ((0, 0.1), (0.24, 0.9), (-0.22, -0.7)): grow((x, 0.05 * a, -0.04), (x * 0.9, 0.1, 1), (math.sin(a), -math.cos(a), 0), 0.25 if x == 0 else 0.20, 3 if x == 0 else 2)
    def f(p):
        d = None
        for c, u, n, s in pads:
            q = [p[i] - c[i] for i in range(3)]; w = np.cross(u, n); dot = lambda e: sum(q[i] * e[i] for i in range(3))
            a, b, t = dot(w) / (s * 0.72), dot(u) / s, dot(n) / (s * 0.17)
            e = (np.sqrt(a * a + b * b + t * t + 1e-6) - 1) * s * 0.24
            d = e if d is None else np.minimum(d, e)
        return d
    o = [clay("g", f, (-1.0, -0.75, -0.08), (1.0, 0.75, 1.70), 0.0145, 13000, "pear", lambda q: (0.85 + 0.25 * smooth(0, 1.4, q[2]) + 0.12 * noise(q, 0.15, 4))[:, None] * np.ones(3), 1)]
    sp, fr = [], []
    for c, u, n, s in pads:
        w = np.cross(u, n)
        for i in range(-2, 3):
            for j in range(-2, 3):
                if i * i + j * j > 6: continue
                for e in (-1, 1): q = c + w * i * s * 0.26 + u * j * s * 0.36 + n * e * s * 0.155 * math.sqrt(max(0.05, 1 - (i * 0.36) ** 2 - (j * 0.36) ** 2)); sp.append(tube([q, q + (n * e + r.normal(size=3) * 0.4) * 0.030], [0.0035, 0.0008], 3, ends=False))
        if s < 0.19:
            for k in range(4): a = -0.7 + 0.46 * k; d = u * math.cos(a) + w * math.sin(a); q = c + u * math.cos(a) * s * 0.97 + w * math.sin(a) * s * 0.70; fr.append(tube([q - d * 0.01, q + d * 0.03, q + d * 0.065, q + d * 0.082], [0.014, 0.026, 0.024, 0.008], 8))
    return merge("pear", o + [solid("t", *pile(sp), 0, "thorn"), solid("f", *pile(fr), 0, "fruit")])

def shard():
    """Black glass, broken: blades of it standing out of a lump, 2 m tall."""
    r = np.random.default_rng(21); b = []
    for i in range(15):
        a = i * 2.4; l = 0.05 + 0.42 * (i / 15) ** 0.8; h = 2.0 * (1 - 0.72 * (i / 15) ** 0.7) * r.uniform(0.85, 1.1); lean = 0.10 + 0.55 * i / 15
        b.append((A((l * math.cos(a), l * math.sin(a), -0.05)), A((math.cos(a) * lean, math.sin(a) * lean, 1.0)), h, 0.20 * (1 - 0.45 * i / 15), r.uniform(0, 3)))
    def f(p):
        d = egg(p, (0, 0, 0.0), (0.58, 0.55, 0.22)) - 0.05 * noise(p, 0.16, 22)
        for c, u, h, w, t in b:
            u = u / np.linalg.norm(u); q = [p[i] - c[i] for i in range(3)]; z = sum(q[i] * u[i] for i in range(3))
            s = np.cross(u, (math.cos(t), math.sin(t), 0)); s /= np.linalg.norm(s); v = np.cross(u, s)
            x, y = sum(q[i] * s[i] for i in range(3)), sum(q[i] * v[i] for i in range(3))
            k = 1 - 0.72 * np.clip(z / h, 0, 1.2)
            e = np.maximum.reduce([np.abs(x) * 0.95 + y * 0.35 - w * 0.55 * k, np.abs(x) * 0.45 - y - w * 0.42 * k, y - w * 0.60 * k, z - h + 1.1 * (x + 0.5 * y + w * 0.3)])
            d = np.minimum(d, e * 0.9)
        # (where it's split it's left in scoops)
        return d + 0.010 * np.abs(np.sin(noise(p, 0.22, 23) * 9))
    return merge("shard", [clay("o", f, (-1.0, -1.0, -0.12), (1.0, 1.0, 2.20), 0.0155, 14000, "obsidian", lambda q: (1 + 1.6 * smooth(0.3, 0.9, noise(q, 0.3, 24)))[:, None] * A([1.0, 0.95, 1.25]), 0)])

def orrery():
    """The heavens in brass, 2.4 m tall: rings within rings on a carved stone foot, a sun in the middle, worlds on arms."""
    base = lambda p: np.maximum(np.hypot(p[0], p[1]) - curve([(-0.1, 0.52), (0.08, 0.52), (0.10, 0.44), (0.18, 0.44), (0.22, 0.24), (0.55, 0.15), (0.72, 0.20), (0.78, 0.27), (0.84, 0.27)], p[2])[0] * (1 - 0.05 * np.abs(np.sin(np.arctan2(p[1], p[0]) * 8)) * (p[2] > 0.2) * (p[2] < 0.72)), np.maximum(-0.08 - p[2], p[2] - 0.84)) - 0.002 * noise(p, 0.04, 3)
    o = [clay("s", base, (-0.56, -0.56, -0.12), (0.56, 0.56, 0.88), 0.0125, 9000, "sand", worn(31), 1)]
    c = A((0, 0, 1.66)); m = []
    def hoop(r, w, tilt, turn, flat=True):
        t = []
        for a in np.linspace(0, TAU, 61):
            q = A((r * math.cos(a), r * math.sin(a), 0)); q = A((q[0], q[1] * math.cos(tilt), q[1] * math.sin(tilt))); t.append(c + A((q[0] * math.cos(turn) - q[1] * math.sin(turn), q[0] * math.sin(turn) + q[1] * math.cos(turn), q[2])))
        n = A((0, -math.sin(tilt), math.cos(tilt))); n = A((n[0] * math.cos(turn) - n[1] * math.sin(turn), n[0] * math.sin(turn) + n[1] * math.cos(turn), n[2]))
        v, f = tube(t, [w] * 61, 8, 0.4 if flat else 1.0, n, ends=False); m.append((v, f))
        if flat:
            for i in range(0, 60, 5): q = A(t[i]); d = (q - c) / r; m.append(tube([q - d * 0.01, q + d * 0.045], [0.014, 0.008], 6))
    hoop(0.78, 0.040, math.pi / 2, 0.0); hoop(0.78, 0.040, 0.0, 0.0); hoop(0.70, 0.030, 0.41, 0.5); hoop(0.60, 0.024, 1.15, 1.3); hoop(0.48, 0.016, -0.35, 2.2, False); hoop(0.34, 0.014, 0.6, 0.2, False); hoop(0.22, 0.012, 1.3, 2.9, False)
    ax = A((0.28, 0.0, 0.96)); m.append(tube([c - ax * 0.92, c + ax * 0.92], [0.018, 0.018], 8)); m.append(tube([(0, 0, 0.82), (0, 0, 0.90)], [0.16, 0.05], 12))
    for s in (-1, 1): m.append(tube([(s * 0.14, 0, 0.84), (s * 0.55, 0, 0.98), (s * 0.80, 0, 1.36), (s * 0.79, 0, 1.66)], [0.035, 0.032, 0.028, 0.03], 9))
    def ball(q, r, segs=16): return tube([(q[0], q[1], q[2] + r * math.sin(a)) for a in np.linspace(-1.55, 1.55, 11)], [max(r * math.cos(a), 0.002) for a in np.linspace(-1.55, 1.55, 11)], segs)
    o.append(solid("m", *pile(m), 0, "brass"))
    sun = [ball(c, 0.11)] + [tube([c + A((math.cos(a), math.sin(a) * 0.3, math.sin(a) * 0.95)) * 0.10, c + A((math.cos(a), math.sin(a) * 0.3, math.sin(a) * 0.95)) * 0.19], [0.028, 0.002], 5) for a in np.linspace(0, TAU, 13)[:-1]]
    o.append(solid("u", *pile(sun), 0, "gold"))
    o.append(solid("b", *pile([ball(c + A((0.34, 0, 0)), 0.045, 12), ball(c + A((-0.28, 0.38, -0.13)), 0.060, 12)]), 0, "glaze")); o.append(solid("r", *pile([ball(c + A((0.10, -0.20, 0.06)), 0.034, 12), ball(c + A((-0.45, -0.32, 0.20)), 0.052, 12)]), 0, "crimson"))
    return merge("orrery", o)

def vat():
    """A dyer's vat let into a clay rim, 2 m across: the dye takes the colour it's given. A pole across it, cloth half in."""
    rim = lambda p: np.maximum(np.maximum(np.hypot(p[0], p[1]) - 1.0 - 0.02 * np.sin(np.arctan2(p[1], p[0]) * 5), np.maximum(-0.12 - p[2], p[2] - 0.55 - 0.02 * np.sin(np.arctan2(p[1], p[0]) * 3))), -np.maximum(np.hypot(p[0], p[1]) - 0.80, 0.18 - p[2])) - 0.016 * noise(p, 0.20, 5) - 0.006 * noise(p, 0.06, 6)
    o = [clay("c", rim, (-1.10, -1.10, -0.16), (1.10, 1.10, 0.64), 0.0165, 9000, "clay2", lambda q: (1 - 0.35 * smooth(0.86, 0.80, np.hypot(q[0], q[1])) + 0.12 * noise(q, 0.1, 4))[:, None] * np.ones(3), 2)]
    a = np.linspace(0, TAU, 41)[:-1]; v = [(0, 0, 0.42)]; t = []
    for k, r in enumerate((0.3, 0.6, 0.84)): v += [(r * math.cos(e), r * math.sin(e), 0.42 + 0.008 * math.sin(e * 5 + k * 2)) for e in a]
    for i in range(40): t.append((0, 1 + i, 1 + (i + 1) % 40)); [t.extend([(1 + k * 40 + i, 41 + k * 40 + i, 41 + k * 40 + (i + 1) % 40), (1 + k * 40 + i, 41 + k * 40 + (i + 1) % 40, 1 + k * 40 + (i + 1) % 40)]) for k in (0, 1)]
    o.append(solid("d", A(v), A(t), 0, "dye", lambda q: (1 + 0.25 * noise(q, 0.3, 7))[:, None] * np.ones(3)))
    o.append(solid("p", *tube([(-1.16, 0.22, 0.64), (1.16, 0.10, 0.66)], [0.035, 0.032], 8), 0, "plank"))
    wet = lambda u, w: (-0.42 + 0.80 * u + 0.03 * math.sin(w * 9), 0.16 + 0.05 * math.cos(u * 14) - 0.26 * max(0, w - 0.5) * 2 + 0.06 * max(0, 0.5 - w), 0.38 + 0.34 * math.sin(math.pi * min(w * 1.0, 1.0)))
    o.append(solid("w", *grid(wet, 14, 12, 0.014), 0, "sail", lambda q: (1 - 0.3 * np.abs(noise(q, 0.1, 3)))[:, None] * np.ones(3)))
    return merge("vat", o)

def drying():
    """A rack for drying dyed cloth, 3 m wide and as tall: poles, and three lengths blowing a little. The cloth takes its colour."""
    w = [tube([(x, 0, -0.1), (x * 1.01, 0.02, 3.05)], [0.050, 0.036], 8) for x in (-1.5, 0, 1.5)] + [tube([(-1.68, 0, 2.94), (0, 0, 2.90), (1.68, 0, 2.94)], [0.030, 0.034, 0.030], 8)]
    for x in (-1.5, 1.5): w += [tube([(x, s * 0.8, 0), (x, 0, 1.7)], [0.030, 0.026], 6) for s in (-1, 1)]
    o = [solid("p", *pile(w), 0, "plank", grainy(0.3))]
    for k, (x0, x1, lo) in enumerate(((-1.42, -0.52, 0.34), (-0.42, 0.44, 0.62), (0.54, 1.42, 0.28))):
        f = lambda u, v, x0=x0, x1=x1, lo=lo, k=k: (x0 + (x1 - x0) * u + 0.04 * math.sin(v * 5 + k), 0.05 * math.sin(u * 15 + k) * (0.35 + 0.65 * (1 - v)) - 0.24 * (1 - v) ** 1.6 * (1 + 0.5 * math.sin(k * 2.1)), lo + (2.955 - lo) * v + 0.02 * math.sin(u * 15))
        tone = [1.0, 0.72, 1.12][k]
        o.append(solid("c", *grid(f, 18, 16, 0.012), 0, "sail", lambda q, tone=tone, lo=lo: np.where((np.abs(q[2] - lo - 0.20) < 0.035)[:, None] | (np.abs(q[2] - lo - 0.32) < 0.012)[:, None], 0.45, tone) * (1 - 0.14 * np.abs(noise(q, 0.25, 4)))[:, None] * np.ones(3)))
    return merge("drying", o)

def minaret():
    """The top of a tower: eight sides with carved panels, a gallery on brackets, windows, a glazed cap with a gilt spike. 4 m of it."""
    eight = lambda p, r: np.maximum(np.maximum(np.abs(p[0]), np.abs(p[1])), (np.abs(p[0]) + np.abs(p[1])) * 0.7071) - r
    def f(p):
        z = p[2]; a = np.arctan2(p[1], p[0]); q = (a / TAU * 8 + 0.5) % 1 - 0.5; r = np.hypot(p[0], p[1]); u = r * np.sin(q * TAU / 8)
        d = np.maximum(eight(p, 0.46 - 0.02 * z), np.maximum(-0.6 - z, z - 1.72))
        # panels with pointed heads, a band of crosses over them
        pan = lambda z0, z1, w: np.maximum(np.maximum(np.abs(u) - w, z0 - z), z + 1.2 * np.abs(u) - z1)
        n = 0.46 - 0.02 * z
        d = np.maximum(d, -np.maximum(pan(-0.30, 1.06, 0.115), eight(p, n) * -1 - 0.030))
        d = np.maximum(d, -np.maximum(np.maximum(np.minimum(np.abs(np.abs(u) * 1.0 + (z - 1.28)) - 0.014, np.abs(np.abs(u) - (z - 1.28)) - 0.014), np.abs(z - 1.28) - 0.12), eight(p, n) * -1 - 0.022))
        for zz, rr, h in ((1.13, 0.475, 0.02), (1.44, 0.475, 0.02), (1.56, 0.53, 0.035), (1.64, 0.60, 0.035), (1.74, 0.70, 0.05)): d = np.minimum(d, np.maximum(eight(p, rr), np.abs(z - zz) - h))
        # the gallery's wall, and the lantern room inside it
        d = np.minimum(d, np.maximum(np.maximum(eight(p, 0.69), -eight(p, 0.63)), np.maximum(1.7 - z, z - 2.06 - 0.06 * (np.abs(((a / TAU * 32) % 1) - 0.5) < 0.28))))
        room = np.maximum(np.maximum(eight(p, 0.34), -eight(p, 0.26)), np.maximum(1.7 - z, z - 2.72))
        room = np.maximum(room, -np.maximum(np.maximum(np.abs(u) - 0.085, 1.84 - z), z + 1.0 * np.abs(u) - 2.58))
        d = np.minimum(d, room); d = np.minimum(d, np.maximum(eight(p, 0.42), np.abs(z - 2.74) - 0.04))
        d = d - 0.003 * noise(p, 0.05, 3)
        return np.maximum(d, 0.03 * (noise(p, 0.16, 27) - 0.72 + 3 * np.maximum(-d - 0.04, 0)))
    prof = lambda z: curve([(2.74, 0.36), (2.86, 0.43), (3.02, 0.44), (3.22, 0.36), (3.44, 0.20), (3.62, 0.07), (3.72, 0.02)], z)[0]
    cap = lambda p: np.maximum((np.hypot(p[0], p[1]) - prof(p[2]) * (0.94 + 0.06 * np.abs(np.sin(np.arctan2(p[1], p[0]) * 8)) ** 0.5)) * 0.8, np.maximum(2.74 - p[2], p[2] - 3.70))
    spike = tube([(0, 0, z) for z in (3.64, 3.72, 3.78, 3.84, 3.88, 4.16)], [0.03, 0.06, 0.06, 0.02, 0.03, 0.003], 10)
    light = tube([(0, 0, z) for z in (1.80, 1.86, 2.10, 2.20)], [0.06, 0.14, 0.14, 0.03], 10)
    return merge("minaret", [clay("s", f, (-0.78, -0.78, -0.64), (0.78, 0.78, 2.82), 0.0145, 30000, "sand", worn(28), 0), clay("t", cap, (-0.5, -0.5, 2.70), (0.5, 0.5, 3.74), 0.0135, 7000, "roof", lambda q: (0.8 + 0.5 * (((np.arctan2(q[1], q[0]) / TAU * 48).astype(int) * 7 + np.floor(q[2] * 18).astype(int) * 13) % 11) / 11)[:, None] * np.ones(3), 1), solid("g", *spike, 0, "gold"), solid("l", *light, 0, "saffron")])

MORE = [(landship, 1024, 4200, 700, "landship"), (headframe, 512, 2600, 420, "headframe"), (minecart, 512, 1700, 260, "minecart"), (barrel, 512, 2200, 520, "barrel"), (pear, 512, 2000, 900, "pear"), (shard, 512, 1300, 240, "shard"),
        (orrery, 1024, 3200, 480, "orrery"), (vat, 512, 1200, 190, "vat"), (drying, 512, 1500, 240, "drying"), (minaret, 1024, 3000, 460, "minaret")]
