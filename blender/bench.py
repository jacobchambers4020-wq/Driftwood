"""The shipwright's bench that stands by every pier, and what's gathered for it: timber, canvas, iron. Our own.
    python3 bench.py      writes ../game/data/bench.glb (each stands at its own origin; the bench is worked at from -y)"""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import ship
from ship import box, about, A

LOOKS.update({"wood": ((0.36, 0.22, 0.12), 0.78, 0.0, "hair"), "dark": ((0.17, 0.10, 0.06), 0.75, 0.0, "hair"), "fresh": ((0.62, 0.43, 0.24), 0.8, 0.0, "hair"), "steel": ((0.42, 0.43, 0.45), 0.35, 0.9, None), "black": ((0.045, 0.045, 0.05), 0.6, 0.6, None), "sheet": ((0.76, 0.71, 0.58), 0.95, 0.0, "wool"), "paper": ((0.80, 0.70, 0.50), 0.9, 0.0, None), "ink": ((0.08, 0.13, 0.22), 0.8, 0.0, None), "line": ((0.50, 0.38, 0.22), 0.95, 0.0, "wool")})
S = lambda n, shapes, m, shade=False: solid(n, *pile(shapes), 0, m, shade=shade)

def bench():
    top = 0.92
    wood = [box((x, y, top - 0.045), (2.5, 0.235, 0.09)) for x, y in ((0, -0.36), (0, -0.12), (0, 0.12), (0, 0.36))]
    dark = [box((x, y, top / 2 - 0.05), (0.13, 0.13, top)) for x in (-1.08, 1.08) for y in (-0.33, 0.33)]
    dark += [box((x, 0, 0.24), (0.09, 0.62, 0.10)) for x in (-1.08, 1.08)] + [box((0, y, 0.24), (2.1, 0.08, 0.10)) for y in (-0.33, 0.33)] + [box((0, 0, 0.31), (2.1, 0.60, 0.04))]
    # a rack behind, with a rail of tools
    dark += [box((x, 0.46, 1.15), (0.09, 0.07, 1.75)) for x in (-1.10, 1.10)]
    wood += [box((0, 0.46, z), (2.36, 0.05, 0.20)) for z in (1.42, 1.86)]
    steel, grip = [], []
    # saw
    q = A([(-0.95, 0.41, 1.50), (-0.30, 0.41, 1.43), (-0.30, 0.41, 1.36), (-0.95, 0.41, 1.28)])
    steel.append((np.concatenate([q, q + (0, 0.012, 0)]), np.array([(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4), (3, 6, 2), (3, 7, 6)])))
    grip += [box((-1.00, 0.41, 1.39), (0.13, 0.03, 0.20))]
    # mallet, chisels, a drawknife
    grip += [tube([(0.02, 0.40, 1.18), (0.02, 0.40, 1.50)], [0.018, 0.016], 8), box((0.02, 0.40, 1.54), (0.20, 0.11, 0.11))]
    for i in range(4):
        x = 0.30 + i * 0.12
        grip.append(tube([(x, 0.40, 1.42), (x, 0.40, 1.46), (x, 0.40, 1.54)], [0.018, 0.022, 0.015], 8))
        steel.append(box((x, 0.40, 1.33), (0.022 + 0.008 * i, 0.008, 0.18)))
    steel.append(tube([(0.86, 0.40, 1.42), (1.00, 0.40, 1.40), (1.14, 0.40, 1.42)], [0.012] * 3, 6))
    # a vice at the end
    black = [box((1.32, -0.20, top - 0.09), (0.10, 0.30, 0.20)), box((1.46, -0.20, top - 0.09), (0.07, 0.30, 0.20)), tube([(1.25, -0.20, top - 0.10), (1.66, -0.20, top - 0.10)], [0.022, 0.022], 10), tube([(1.64, -0.33, top - 0.10), (1.64, -0.07, top - 0.10)], [0.011, 0.011], 8)]
    # the plans, held down, and the lines of a ship on them
    paper = [box((-0.62, -0.12, top + 0.004), (0.86, 0.56, 0.006), about("z", 0.06)), tube([(-1.12, 0.10, top + 0.03), (-0.62, 0.22, top + 0.03)], [0.026, 0.026], 12)]
    ink = [tube([(-0.95 + 0.66 * t, -0.13 - 0.10 * math.sin(math.pi * t) * k, top + 0.010) for t in np.linspace(0, 1, 13)], [0.0045] * 13, 4) for k in (0.15, 0.5, 0.85, 1.1)]
    ink += [tube([(-0.95 + 0.66 * t, -0.02, top + 0.010), (-0.95 + 0.66 * t, 0.10 + 0.03 * (t > 0.4), top + 0.010)], [0.004] * 2, 4) for t in (0.3, 0.62)]
    # a model of a hull in frame: keel, ribs, a few planks
    fresh = [box((0.42, -0.04, top + 0.07), (0.92, 0.024, 0.035)), box((0.10, -0.04, top + 0.03), (0.03, 0.18, 0.06)), box((0.72, -0.04, top + 0.03), (0.03, 0.18, 0.06))]
    half = lambda t: 0.125 * (1 - abs(2 * t - 0.9) ** 2.4 * 0.85)
    for t in np.linspace(0.04, 0.96, 12):
        x, b = -0.04 + 0.92 * t, max(half(t), 0.015)
        fresh.append(tube([(x, -0.04 + b * math.sin(a), top + 0.085 + 0.16 * (1 - math.cos(a)) * 1.0) for a in np.linspace(-math.pi / 2, math.pi / 2, 13)], [0.0075] * 13, 5))
    for s in (-1, 1):
        for a in (0.55, 0.95, 1.5):
            fresh.append(tube([(-0.04 + 0.92 * t, -0.04 + s * (max(half(t), 0.015) + 0.006) * math.sin(a), top + 0.085 + 0.16 * (1 - math.cos(a))) for t in np.linspace(0.02, 0.98, 14)], [0.011] * 14, 5, 0.5, (0, 0, 1)))
    # planks leaning by, timber underneath, and shavings
    fresh += [box((-1.42, 0.30, 0.82), (0.17, 0.04, 1.72), about("x", -0.20)), box((-1.60, 0.33, 0.70), (0.15, 0.035, 1.46), about("x", -0.24))]
    fresh += [box((0.05 * i - 0.1, -0.18 + 0.17 * i, 0.375), (1.7, 0.14, 0.09)) for i in range(3)]
    rng = np.random.default_rng(5)
    for _ in range(16):
        c, r, a = A((rng.uniform(-1.2, 1.2), rng.uniform(-0.8, -0.45), 0.03)), rng.uniform(0.02, 0.04), rng.uniform(0, 3)
        fresh.append(tube([c + (r * math.cos(k) * math.cos(a), r * math.cos(k) * math.sin(a), r * math.sin(k)) for k in np.linspace(0, 5, 9)], [0.006] * 9, 4))
    rope = [tube([(-0.15 + 0.13 * math.cos(k), 0.27 + 0.11 * math.sin(k), top + 0.02 + k * 0.004) for k in np.linspace(0, 19, 70)], [0.016] * 70, 6)]
    return merge("bench", [S("a", wood, "wood"), S("b", dark, "dark"), S("c", steel, "steel"), S("d", grip, "dark"), S("e", black, "black"), S("f", paper, "paper"), S("g", ink, "ink"), S("h", fresh, "fresh"), S("i", rope, "line")])

def timber():
    v = []
    for x, y, z, l, a in ((0, -0.17, 0.10, 1.9, 0.02), (0.05, 0.13, 0.10, 1.75, -0.03), (-0.04, -0.03, 0.29, 1.85, 0.05)):
        v.append(tube([A((x - l / 2 * math.cos(a), y - l / 2 * math.sin(a), z)), A((x, y, z + 0.006)), A((x + l / 2 * math.cos(a), y + l / 2 * math.sin(a), z))], [0.105, 0.098, 0.092], 12))
    ends = [tube([p[0][:12].mean(0) - (0.004, 0, 0), p[0][:12].mean(0) + (0.004, 0, 0)], [0.09, 0.09], 12) for p in v] + [tube([p[0][24:36].mean(0) - (0.004, 0, 0), p[0][24:36].mean(0) + (0.008, 0, 0)], [0.08, 0.08], 12) for p in v]
    return merge("timber", [S("a", v, "wood", True), S("b", ends, "fresh"), S("c", [tube([(x, 0.30 * math.cos(k) * (1 - 0.35 * (math.sin(k) > 0) * math.sin(k)), 0.19 + 0.215 * math.sin(k)) for k in np.linspace(0, 2 * math.pi, 25)], [0.014] * 25, 6, ends=False) for x in (-0.55, 0.55)], "line")])

def canvas():
    g = [tube([(-0.62, 0, 0.17), (-0.60, 0, 0.17), (0.60, 0, 0.17), (0.62, 0, 0.17)], [0.10, 0.165, 0.170, 0.10], 18), tube([(-0.50, 0.24, 0.14), (-0.48, 0.24, 0.14), (0.58, 0.28, 0.14), (0.60, 0.28, 0.14)], [0.08, 0.135, 0.14, 0.08], 16)]
    return merge("canvas", [S("a", g, "sheet", True), S("b", [tube([(x, 0.176 * math.cos(k), 0.17 + 0.176 * math.sin(k)) for k in np.linspace(0, 2 * math.pi, 21)], [0.012] * 21, 6, ends=False) for x in (-0.36, 0.0, 0.36)], "line")])

def iron():
    b = [box((x, y, z), (0.62, 0.085, 0.07), about("z", a)) for x, y, z, a in ((0, -0.12, 0.035, 0), (0, 0.0, 0.035, 0.03), (0, 0.12, 0.035, -0.03), (0.02, -0.05, 0.105, 0.12), (0, 0.07, 0.105, 0.08), (0, 0.0, 0.175, 0.7))]
    hoop = [tube([(0.42 + 0.17 * math.cos(k), 0.05 + 0.17 * math.sin(k), 0.03 + i * 0.035) for k in np.linspace(0, 2 * math.pi, 21)], [0.016] * 21, 6, ends=False) for i in range(3)]
    return merge("iron", [S("a", b, "black"), S("b", hoop, "steel")])

def charts():
    """The navigator's table, for a ship's deck: a slanted chest of charts, the sea drawn out on it, and what's needed to find a way."""
    top = 0.88
    A2 = lambda x, y, z=0.0: A((x, y, top + z))
    dark = [box((x, y, 0.42), (0.075, 0.075, 0.84)) for x in (-0.60, 0.60) for y in (-0.32, 0.32)] + [box((0, 0, 0.12), (1.16, 0.56, 0.05))]
    wood = [box((0, 0, 0.66), (1.24, 0.70, 0.28)), box((0, 0, top - 0.02), (1.40, 0.86, 0.05))]
    dark += [box((0, s * 0.43, top + 0.015), (1.44, 0.035, 0.07)) for s in (-1, 1)] + [box((s * 0.70, 0, top + 0.015), (0.035, 0.86, 0.07)) for s in (-1, 1)]
    dark += [box((x, -0.362, z), (0.36, 0.02, 0.095)) for x in (-0.40, 0.0, 0.40) for z in (0.60, 0.72)]
    gold = [ball_((x, -0.385, z), 0.014) for x in (-0.40, 0.0, 0.40) for z in (0.60, 0.72)]
    # the chart: its edges curling, coasts and a course inked on
    n = 14
    v = A([(-0.50 + 0.98 * i / n, -0.33 + 0.64 * j / n, top + 0.008 + 0.05 * max(0, abs(i / n - 0.5) * 2 - 0.86) * 6 + 0.004 * math.sin(i * 1.3 + j)) for j in range(n + 1) for i in range(n + 1)])
    t = [q for j in range(n) for i in range(n) for q in ((j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1), (j * (n + 1) + i, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i))]
    sheet = [(v, A(t))]
    ink = []
    for x, y, r, k in ((-0.26, 0.10, 0.075, 1), (0.02, -0.08, 0.055, 2), (0.20, 0.14, 0.085, 3), (0.28, -0.14, 0.05, 4), (-0.18, -0.18, 0.045, 5)):
        ink.append(tube([A2(x + r * (1 + 0.25 * math.sin(a * 3 + k)) * math.cos(a), y + r * (0.8 + 0.2 * math.cos(a * 2 + k)) * math.sin(a), 0.016) for a in np.linspace(0, math.tau, 26)], [0.0028] * 26, 4, ends=False))
    ink += [tube([A2(-0.26 + 0.09 * i, 0.02 - 0.05 * math.sin(i * 1.1), 0.016), A2(-0.215 + 0.09 * i, 0.02 - 0.05 * math.sin(i * 1.1 + 0.5), 0.016)], [0.003] * 2, 4) for i in range(5)]
    ink += [tube([A2(x, -0.31, 0.0135), A2(x, 0.29, 0.0135)], [0.0011] * 2, 3) for x in np.linspace(-0.36, 0.36, 7)]
    # a compass in its box, dividers, a rule, a spyglass, a sextant, rolled charts, a lamp
    c = A2(0.52, 0.24)
    dark += [box(c + (0, 0, 0.035), (0.20, 0.20, 0.07))]
    gold += [tube([c + (0, 0, 0.05), c + (0, 0, 0.085), c + (0, 0, 0.09)], [0.078, 0.078, 0.066], 20)]
    white = [tube([c + (0, 0, 0.088), c + (0, 0, 0.092)], [0.066, 0.066], 20)]
    black = [box(c + (0, 0, 0.097), (0.012, 0.11, 0.004), about("z", 0.5))]
    gold += [tube([A2(-0.02, 0.05, 0.19), A2(-0.075, -0.05, 0.018)], [0.008, 0.002], 6), tube([A2(-0.02, 0.05, 0.19), A2(0.055, -0.03, 0.018)], [0.008, 0.002], 6), ball_(A2(-0.02, 0.05, 0.195), 0.014)]
    wood += [box(A2(-0.05, -0.24, 0.02), (0.42, 0.035, 0.012), about("z", 0.18))]
    gold += [tube([A2(-0.60, -0.28, 0.04), A2(-0.47, -0.31, 0.04)], [0.030, 0.030], 14), tube([A2(-0.47, -0.31, 0.04), A2(-0.34, -0.34, 0.04)], [0.025, 0.025], 14), tube([A2(-0.34, -0.34, 0.04), A2(-0.24, -0.363, 0.04)], [0.020, 0.022], 14)]
    q = A2(0.46, -0.20, 0.02)
    gold += [tube([q + (0.13 * math.cos(a), 0.13 * math.sin(a), 0) for a in np.linspace(-2.7, -0.5, 13)], [0.009] * 13, 6), tube([q, q + (0.13 * math.cos(-2.7), 0.13 * math.sin(-2.7), 0)], [0.007] * 2, 6), tube([q, q + (0.13 * math.cos(-0.5), 0.13 * math.sin(-0.5), 0)], [0.007] * 2, 6), tube([q, q + (0.12 * math.cos(-1.4), 0.12 * math.sin(-1.4), 0.012)], [0.006] * 2, 6)]
    sheet += [tube([A((-0.45 + 0.05 * i, -0.18 + 0.12 * (i % 3), 0.18)), A((0.42 + 0.03 * i, -0.18 + 0.12 * (i % 3), 0.18 + 0.01 * i))], [0.036, 0.036], 12) for i in range(5)]
    l = A2(-0.57, 0.27)
    black += [box(l + (0, 0, 0.012), (0.13, 0.13, 0.022)), box(l + (0, 0, 0.205), (0.13, 0.13, 0.018)), tube([l + (0.05 * math.cos(a), 0, 0.225 + 0.05 * math.sin(a)) for a in np.linspace(0, math.pi, 9)], [0.005] * 9, 5)] + [box(l + (x, y, 0.11), (0.012, 0.012, 0.19)) for x in (-0.055, 0.055) for y in (-0.055, 0.055)]
    lamp = [tube([l + (0, 0, 0.025), l + (0, 0, 0.12)], [0.030, 0.026], 10), tube([l + (0, 0, 0.12), l + (0, 0, 0.16)], [0.014, 0.001], 8)]
    return merge("charts", [S("a", wood, "wood"), S("b", dark, "dark"), S("c", gold, "brass", True), S("d", sheet, "paper"), S("e", ink, "ink"), S("f", white, "sheet"), S("g", black, "black"), S("h", lamp, "sheet")])

def ball_(c, r):
    c = A(c, float)
    return tube([c + (0, 0, r * math.cos(a)) for a in np.linspace(math.pi, 0, 7)], [max(r * math.sin(a), 1e-4) for a in np.linspace(math.pi, 0, 7)], 9)

LOOKS["brass"] = ((0.72, 0.48, 0.16), 0.3, 1.0, None)
ship.start()
obs = [bench(), timber(), canvas(), iron(), charts()]
for o in obs:
    for k in obs:
        k.hide_render = k is not o
    bake(o, 1024 if o.name in ("bench", "charts") else 256)
for o in obs:
    o.hide_render = False
print({o.name: len(o.data.polygons) for o in obs})
ship.export("bench")
for i, o in enumerate(obs):
    o.location.x = i * 2.6 - 2.0
bpy.ops.file.pack_all()
bpy.ops.wm.save_as_mainfile(filepath="/tmp/bench.blend", compress=True)
