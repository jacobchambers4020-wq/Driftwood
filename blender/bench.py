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

ship.start()
obs = [bench(), timber(), canvas(), iron()]
for o in obs:
    for k in obs:
        k.hide_render = k is not o
    bake(o, 1024 if o.name == "bench" else 256)
for o in obs:
    o.hide_render = False
print({o.name: len(o.data.polygons) for o in obs})
ship.export("bench")
for i, o in enumerate(obs):
    o.location.x = i * 2.6 - 2.0
bpy.ops.file.pack_all()
bpy.ops.wm.save_as_mainfile(filepath="/tmp/bench.blend", compress=True)
