"""Small things to find in Driftwood: a bottle with a letter in it, a carved stone, a boat's nameplate, a sea chest. Our own.
    python3 things.py      writes ../game/data/things.glb (each stands at its own origin, facing -y in the game)"""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import ship
from ship import box, about, A

LOOKS.update({"glass": ((0.10, 0.30, 0.20), 0.08, 0.0, None), "paper": ((0.78, 0.68, 0.48), 0.9, 0.0, None), "cork": ((0.42, 0.26, 0.13), 0.9, 0.0, "leather"), "stone": ((0.42, 0.42, 0.38), 0.95, 0.0, "leather"), "moss": ((0.16, 0.24, 0.07), 1.0, 0.0, "wool"), "wood": ((0.24, 0.13, 0.07), 0.8, 0.0, "hair"), "paintw": ((0.75, 0.72, 0.62), 0.8, 0.0, "hair"), "coin": ((0.95, 0.66, 0.20), 0.25, 1.0, None), "band": ((0.09, 0.09, 0.10), 0.5, 0.8, None), "ink": ((0.05, 0.09, 0.16), 0.8, 0.0, None)})

def bottle():
    t = [(z, r) for z, r in ((0.0, 0.03), (0.004, 0.062), (0.02, 0.068), (0.17, 0.068), (0.21, 0.050), (0.235, 0.026), (0.30, 0.022), (0.305, 0.029), (0.325, 0.029), (0.33, 0.018))]
    lean = lambda z: A((z * 0.95, 0, 0.066 + z * 0.24))
    g = solid("g", *tube([lean(z) for z, _ in t], [r for _, r in t], 20), 0, "glass")
    c = solid("c", *tube([lean(z) for z in (0.32, 0.36, 0.365)], [0.018, 0.021, 0.015], 12), 0, "cork")
    n = solid("n", *tube([lean(z) + (0, -0.05, 0.03) for z in (0.03, 0.16)], [0.030, 0.030], 10), 0, "paper")
    r = solid("r", *tube([lean(0.09) + (0, -0.05, 0.03) - A((0.95, 0, 0.24)) * 0.012, lean(0.09) + (0, -0.05, 0.03) + A((0.95, 0, 0.24)) * 0.012], [0.032, 0.032], 10), 0, "coat")
    return merge("bottle", [g, c, n, r])

def stone():
    def f(p):
        lean = [p[0], p[1] + 0.10 * p[2], p[2]]
        d = np.maximum(np.maximum(np.abs(lean[0]) - 0.36 + 0.05 * p[2], np.abs(lean[1]) - 0.11), np.maximum(-0.25 - p[2], np.hypot(lean[0], np.maximum(p[2] - 0.85, 0) * 1.0) - 0.37))
        d = d - 0.02 * noise(p, 0.16, 3) - 0.007 * noise(p, 0.05, 4)
        marks = 1.0
        for i in range(6):
            z = 0.98 - i * 0.12
            for j in range(5):
                x = -0.22 + j * 0.11
                k = (i * 7 + j * 5) % 4
                a, b = [((0, 0.035), (0, -0.035)), ((-0.03, 0), (0.03, 0)), ((-0.03, 0.03), (0.03, -0.03)), ((-0.025, -0.03), (0.0, 0.035))][k]
                marks = np.minimum(marks, rod(lean, (x + a[0], -0.11, z + a[1]), (x + b[0], -0.11, z + b[1]), 0.011))
        return cut(d, marks, 0.006)
    s = clay("s", f, (-0.45, -0.32, -0.25), (0.45, 0.22, 1.30), 0.010, 9000, "stone", lambda q: (1 - 0.5 * (noise(q, 0.12, 9) > 0.5))[:, None] * np.ones(3), 1)
    m = clay("m", lambda p: np.hypot(np.hypot(p[0] * 0.9, p[1]) - 0.0, p[2] * 2.6) - 0.52 - 0.05 * noise(p, 0.09, 5), (-0.7, -0.7, -0.05), (0.7, 0.7, 0.30), 0.02, 1200, "moss", None, 1)
    return merge("stone", [s, m])

def plate():
    b = [solid("b", *box((0, 0, 0.26), (1.15, 0.05, 0.27), about("x", -0.35)), 0, "paintw", shade=False), solid("e", *pile([box((0, 0.012, 0.26 + s * 0.145), (1.21, 0.06, 0.04), about("x", -0.35)) for s in (-1, 1)] + [box((0.35, 0.16, 0.12), (0.10, 0.07, 0.42), about("x", 0.5)), box((-0.4, 0.16, 0.10), (0.10, 0.07, 0.40), about("x", 0.5))]), 0, "wood", shade=False)]
    c = bpy.data.curves.new("t", "FONT"); c.body = "W R E N"; c.size = 0.23; c.extrude = 0.006; c.align_x = "CENTER"; c.align_y = "CENTER"
    o = bpy.data.objects.new("t", c); bpy.context.collection.objects.link(o)
    o.rotation_euler = (math.pi / 2 - 0.35, 0, 0); o.location = (0, -0.030, 0.262)
    bpy.context.view_layer.update()
    me = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    me.calc_loop_triangles()
    v = verts(me) @ np.array(o.matrix_world.to_3x3()).T + np.array(o.matrix_world.translation)
    t = np.array([tuple(q.vertices) for q in me.loop_triangles])
    bpy.data.objects.remove(o)
    return merge("plate", b + [solid("w", v, t, 0, "ink", shade=False)])

def chest():
    w, d, h = 0.92, 0.56, 0.40
    parts = [solid("w", *pile([box((0, -d / 2, h / 2), (w, 0.05, h)), box((0, d / 2, h / 2), (w, 0.05, h)), box((-w / 2, 0, h / 2), (0.05, d, h)), box((w / 2, 0, h / 2), (0.05, d, h)), box((0, 0, 0.03), (w, d, 0.05))]), 0, "wood", shade=False)]
    a = np.linspace(0, math.pi, 13)
    turn = A(about("x", 1.15))
    hinge = A((0, d / 2, h))
    def lid(r, x0, x1):
        g = np.array([[((A((x, -d / 2 - r * math.cos(q) * 1.0, r * 0.75 * math.sin(q))) @ turn.T)) + hinge for q in a] for x in (x0, x1)])
        v1, t1 = ship.sheet(g); v2, t2 = ship.sheet(g, True)
        return pile([(v1, t1), (v2, t2)])
    parts.append(solid("l", *pile([lid(d / 2 + 0.02, -w / 2 - 0.02, w / 2 + 0.02)]), 0, "wood"))
    parts.append(solid("i", *pile([box((x, y, h / 2), (0.07, 0.065, h + 0.02)) for x in (-0.34, 0.34) for y in (-d / 2, d / 2)] + [lid(d / 2 + 0.035, x - 0.035, x + 0.035) for x in (-0.34, 0.34)] + [box((0, -d / 2 - 0.02, h - 0.07), (0.15, 0.05, 0.17))]), 0, "band", shade=False))
    rng, c = np.random.default_rng(4), []
    for _ in range(170):
        x, y = rng.uniform(-w / 2 + 0.07, w / 2 - 0.07), rng.uniform(-d / 2 + 0.07, d / 2 - 0.07)
        z = 0.30 + 0.13 * (1 - (x / 0.45) ** 2) * (1 - (y / 0.3) ** 2) + rng.uniform(-0.03, 0.02)
        n = A((rng.normal() * 0.45, rng.normal() * 0.45, 1)); n /= np.linalg.norm(n)
        c.append(tube([A((x, y, z)) - n * 0.004, A((x, y, z)) + n * 0.004], [0.034, 0.034], 10))
    parts.append(solid("c", *pile(c), 0, "coin", shade=False))
    return merge("chest", parts)

ship.start()
obs = [bottle(), stone(), plate(), chest()]
for o in obs:
    for k in obs:
        k.hide_render = k is not o
    bake(o, 512 if o.name in ("stone", "chest") else 256)
for i, o in enumerate(obs):
    o.hide_render = False
print({o.name: len(o.data.polygons) for o in obs})
ship.export("things")
