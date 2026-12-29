"""The small boats in Driftwood's harbours: a fishing smack and a rowing dory. Our own.
    python3 boats.py [--quick]      writes ../game/data/boats.glb and boats_low.glb
Bow to +y, the water at z = 0, seven metres and five long. The game paints them by the materials' names, as it does the ships."""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import ship
from ship import *

LOOKS["fish"] = ((0.42, 0.47, 0.50), 0.3, 0.3, None)
LOOKS["net"] = ((0.20, 0.17, 0.11), 1.0, 0.0, None)


def hull(L, W, top, draft, low, put):
    """Lapped planks, a keel, ribs, seats and a rail."""
    ts = np.linspace(0, 1, 15 if low else 37)
    wide = lambda t: W / 2 * np.where(t < 0.45, 0.62 + 0.38 * np.sin(np.clip(t / 0.45, 0, 1) * math.pi / 2), np.maximum(1 - np.clip((t - 0.45) / 0.55, 0, 1) ** 2.4, 0) ** 0.8)
    rim = lambda t: top + 0.075 * L * np.clip((t - 0.35) / 0.65, 0, 1) ** 2 + 0.03 * L * np.clip((0.35 - t) / 0.35, 0, 1) ** 2
    keel = lambda t: -draft + (draft + top * 0.55) * np.clip((t - 0.72) / 0.28, 0, 1) ** 2.2 + 0.10 * np.clip((0.15 - t) / 0.15, 0, 1)
    y = lambda t: (t - 0.5) * L
    def at(t, s, out=0.0):
        z = keel(t) + (rim(t) - keel(t)) * s
        e = 0.62 + 0.55 * np.clip((t - 0.5) / 0.5, 0, 1)
        return np.stack([np.maximum(wide(t) * np.sin(np.clip(s, 0, 1) ** e * math.pi / 2) + out, 0.008), y(t) + 0.05 * L * t ** 8 * s, z], -1)
    n = 5 if low else 8
    side = lambda g, s: g * A((s, 1, 1))
    for s in (1, -1):
        for i in range(n):
            a, b = i / n, (i + 1) / n
            rows = np.stack([at(ts, a, 0.020 if i else 0), at(ts, a + (b - a) * 0.5, 0.012), at(ts, b, 0.0)], 1)
            put("stripe" if i == n - 1 else "hull", sheet(side(rows, s), s > 0))
            if i and not low:      # the lap's under edge
                put("hull", sheet(side(np.stack([at(ts, a, 0.0), at(ts, a, 0.020)], 1), s), s > 0))
        inner = np.stack([at(ts, q, -0.03) for q in np.linspace(0.12, 1, 5 if low else 9)], 1)
        put("panel", sheet(side(inner, s), s < 0))
        put("trim", tube(side(at(ts, 1.0, -0.005) + (0, 0, 0.012), s), [0.038] * len(ts), 6 if low else 8, 0.75, (0, 0, 1)))
        if not low:
            put("trim", tube(side(at(ts, 1 - 1 / n, 0.022), s), [0.018] * len(ts), 5))
            for t in np.linspace(0.08, 0.90, int(L * 2.6)):
                line = np.array([at(np.float64(t), q, -0.045) for q in np.linspace(0.10, 0.97, 8)])
                put("trim", tube(side(line, s), [0.022] * 8, 5, 0.7, (0, 1, 0)))
    # the flat stern, keel and stem
    ss = np.linspace(0.03, 1, 9)
    for off, flip, m in ((0, True, "hull"), (0.04, False, "panel")):
        q = np.array([at(np.float64(0.0), v) for v in ss]) + (0, off, 0)
        put(m, sheet(np.stack([q * (-1, 1, 1), q * (0, 1, 1), q], 0), flip))
    e = at(np.float64(0.0), 1.0)
    put("trim", worn((0, e[1] + 0.02, e[2] + 0.02), (e[0] * 2 + 0.06, 0.09, 0.05)))
    tt = np.linspace(0, 1, 14)
    put("trim", tube(np.c_[0 * tt, y(tt) + 0.01, keel(tt) - 0.03], [0.05] * 14, 6, 0.6, (1, 0, 0)))
    put("trim", tube([(0, y(0.955), keel(0.955) - 0.02), (0, y(1.0) + 0.03, keel(1.0)), (0, y(1.0) + 0.05 * L + 0.05, rim(1.0) - 0.03), (0, y(1.0) + 0.05 * L + 0.07, rim(1.0) + 0.14)], [0.05, 0.055, 0.055, 0.045], 8, 0.7, (1, 0, 0)))
    # boards to stand on
    fl = 0.11                    # (over the water outside, or the sea shows in the bottom of her)
    f = lambda t: float(at(np.float64(t), (fl - keel(t)) / (rim(t) - keel(t)))[0]) - 0.03 if fl > keel(t) else 0.02
    tb = np.linspace(0.03, 0.82, 8 if low else 20)
    put("deck", slab(np.array([[(u * max(f(t), 0.02), y(t), fl) for u in np.linspace(-1, 1, 3)] for t in tb]), 0.02))
    def seat(t, z=None):
        z = float(rim(t)) - 0.17 if z is None else z
        w = float(at(np.float64(t), (z - keel(t)) / (rim(t) - keel(t)))[0]) - 0.03
        put("deck", worn((0, y(t), z), (w * 2, 0.24, 0.035)))
        if not low:
            put("trim", worn((0, y(t), (z + fl) / 2), (0.05, 0.06, z - fl)))
    return y, rim, fl, seat, at


def oar(a, b, put):
    a, b = A(a, float), A(b, float)
    d = (b - a) / np.linalg.norm(b - a)
    put("deck", tube([a, a + d * 0.3, b - d * 0.62], [0.017, 0.024, 0.022], 7), tube([b - d * 0.66, b - d * 0.5, b - d * 0.05, b], [0.022, 0.065, 0.075, 0.05], 8, 0.22, (0, 0, 1)))


def smack(low):
    L, parts, cloth = 7.0, {}, []
    put = lambda m, *s: parts.setdefault(m, []).extend(s)
    y, rim, fl, seat, at = hull(L, 2.24, 0.62, 0.50, low, put)
    seat(0.16); seat(0.60)
    m, tall = y(0.60), 6.0
    put("mast", tube([(0, m, fl), (0, m, 2.5), (0, m - 0.12, tall)], [0.075, 0.066, 0.030], 8 if low else 12))
    if not low:
        put("iron", *[tube([(0, m, z), (0, m, z + 0.05)], [0.082, 0.082], 12) for z in (0.62, 1.4)])
        put("gilt", bead((0, m - 0.12, tall + 0.03), (0.05, 0.05, 0.06)))
    # a tanned lugsail on its yard, and a small jib
    a, d = A((0.10, m + 1.05, 3.55)), A((0.10, m - 2.35, 5.65))
    b, c = A((0.10, m + 0.72, 1.12)), A((0.25, y(0) + 0.35, 1.30))
    put("mast", tube([a + (0, 0.18, -0.10), (a + d) / 2, d + (0, -0.18, 0.12)], [0.028, 0.045, 0.024], 8), tube([b + (0, 0.1, -0.06), c + (0, -0.2, -0.05)], [0.036, 0.030], 8))
    def cloth_(name, a, b, c, d, belly):
        n = 9 if low else 27
        u, v = np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, n), indexing="ij")
        g = (a * (1 - u[..., None]) + d * u[..., None]) * (1 - v[..., None]) + (b * (1 - u[..., None]) + c * u[..., None]) * v[..., None]
        g[..., 0] += belly * np.sin(math.pi * u) * np.sin(math.pi * (0.08 + 0.8 * v)) + 0.02 * np.sin(v * 15 + u * 6) * u * (1 - u) * 4
        cloth.append((name, g, np.stack([u, 1 - v], 2)))
        if not low:
            for e in (g[0], g[-1], g[:, 0], g[:, -1]):
                if np.linalg.norm(e[0] - e[-1]) > 0.05:
                    put("rope", tube(e[::2], [0.012] * len(e[::2]), 5))
            if name == "sail_main":
                for i in range(2, n - 1, 3):
                    q = g[i, int(n * 0.72)]
                    put("rope", *[tube([q + (s * 0.015, 0, 0), q + (s * 0.03, 0, -0.18)], [0.007, 0.007], 4) for s in (-1, 1)])
    cloth_("sail_main", a, b, c, d, 0.42)
    nose, head = A((0, y(1.0) + 0.05 * L + 0.02, float(rim(1.0)) + 0.05)), A((0, m - 0.06, 4.7))
    cloth_("sail", nose + (head - nose) * 0.90, nose + (head - nose) * 0.05, A((0.22, m + 0.25, 1.25)), nose + (head - nose) * 0.90, 0.25)
    put("rope", tube([nose, head], [0.012, 0.012], 4), *[tube([A((s * 1.02, m - 0.30, float(rim(0.56)))), A((0, m - 0.08, 4.8))], [0.012, 0.012], 4) for s in (-1, 1)], slack(c, (0.3, y(0.02), float(rim(0.0))), 0.12))
    # rudder and tiller
    put("trim", worn((0, y(0) - 0.12, 0.05), (0.05, 0.30, 1.15)), tube([(0, y(0) - 0.12, 0.70), (0, y(0) + 0.75, 0.84)], [0.028, 0.020], 7))
    if not low:
        rng = np.random.default_rng(5)
        # a heap of net with corks, and the end of it over the side
        for i in range(26):
            h = rng.uniform(0, 1)
            c0 = A((0.18, y(0.30), fl + 0.04 + h * 0.26))
            r = 0.42 * (1 - 0.65 * h)
            ang = np.linspace(0, 2 * math.pi, 13) + rng.uniform(0, 6)
            put("net", tube(np.c_[c0[0] + np.cos(ang) * r * rng.uniform(0.7, 1.1), c0[1] + np.sin(ang) * r * rng.uniform(0.7, 1.1), c0[2] + rng.uniform(-0.03, 0.03, 13)], [0.016] * 13, 4, ends=False))
        for i in range(14):
            q = rng.uniform(0, 6.28); r = rng.uniform(0.1, 0.42)
            put("figure", bead((0.18 + math.cos(q) * r, y(0.30) + math.sin(q) * r, fl + 0.34 - r * 0.45), (0.045, 0.045, 0.032)))
        for i in range(9):
            t = 0.24 + i * 0.016
            q0 = at(np.float64(t), 1.0) + (0.01, 0, 0.03)
            put("net", tube([(0.45, q0[1], fl + 0.2), q0, q0 + (0.03, 0.01, -0.34)], [0.010] * 3, 4))
        for j in range(4):
            q0, q1 = at(np.float64(0.24), 1.0), at(np.float64(0.368), 1.0)
            put("net", tube([q0 + (0.03, 0, -0.04 - j * 0.085), q1 + (0.03, 0, -0.04 - j * 0.085)], [0.009, 0.009], 4))
        # a crate of fish, a barrel, a lantern, rope
        c0 = A((-0.38, y(0.36), fl + 0.16))
        put("deck", *[worn(c0 + p, s) for p, s in (((0, -0.24, 0), (0.62, 0.025, 0.28)), ((0, 0.24, 0), (0.62, 0.025, 0.28)), ((-0.31, 0, 0), (0.025, 0.48, 0.28)), ((0.31, 0, 0), (0.025, 0.48, 0.28)))])
        for i in range(16):
            p, q = c0 + (rng.uniform(-0.2, 0.2), rng.uniform(-0.14, 0.14), 0.05 + rng.uniform(0, 0.10)), rng.uniform(0, 3.1)
            f = A((math.cos(q), math.sin(q), rng.uniform(-0.15, 0.15)))
            put("fish", tube([p - f * 0.15, p - f * 0.10, p, p + f * 0.09, p + f * 0.13], [0.040, 0.012, 0.036, 0.026, 0.006], 7, 0.5, (0, 0, 1)))
        c0 = A((0.20, y(0.72), fl))
        put("deck", tube([c0, c0 + (0, 0, 0.01), c0 + (0, 0, 0.24), c0 + (0, 0, 0.47), c0 + (0, 0, 0.48)], [0.15, 0.16, 0.20, 0.16, 0.02], 12)); put("iron", *[tube([c0 + (0, 0, z), c0 + (0, 0, z + 0.03)], [r, r], 12) for z, r in ((0.07, 0.182), (0.36, 0.188))])
        put("rope", coil((-0.35, y(0.74), fl + 0.01), 0.17, 5))
        c0 = A((0, m + 0.10, 1.75))
        put("lamp", tube([c0, c0 + (0, 0, 0.14)], [0.045, 0.055], 8)); put("iron", tube([c0 + (0, 0, 0.14), c0 + (0, 0, 0.16), c0 + (0, 0, 0.23)], [0.07, 0.06, 0.01], 8), tube([c0 - (0, 0, 0.02), c0], [0.06, 0.06], 8))
        oar((-0.62, y(0.22), 0.50), (-0.45, y(0.83), 0.62), put)
    return "smack", parts, cloth


def dory(low):
    parts = {}
    put = lambda m, *s: parts.setdefault(m, []).extend(s)
    L = 5.0
    y, rim, fl, seat, at = hull(L, 1.55, 0.46, 0.26, low, put)
    for t in (0.14, 0.42, 0.68):
        seat(t)
    for s in (-1, 1):
        q = at(np.float64(0.50), 1.0) * (s, 1, 1)
        put("iron", tube([q + (0, -0.05, 0.02), q + (0, -0.05, 0.10)], [0.012, 0.012], 5), tube([q + (0, 0.05, 0.02), q + (0, 0.05, 0.10)], [0.012, 0.012], 5))
        oar((s * 0.24, y(0.30), 0.44), (s * 0.40, y(0.90), 0.60), put)
    if not low:
        put("rope", coil((0.05, y(0.82), fl + 0.02), 0.15, 5), slack((0, y(0.97), 0.62), (0.1, y(0.80), fl + 0.1), 0.05))
        c0 = A((-0.28, y(0.28), fl + 0.01))
        put("panel", tube([c0, c0 + (0, 0, 0.01), c0 + (0, 0, 0.25)], [0.02, 0.10, 0.135], 12, ends=False)); put("iron", tube([c0 + (0, 0, 0.19), c0 + (0, 0, 0.21)], [0.133, 0.135], 12, ends=False))
        put("rope", tube([c0 + (0.13 * math.cos(q), 0, 0.24 + 0.14 * math.sin(q)) for q in np.linspace(0, math.pi, 9)], [0.008] * 9, 4))
    return "dory", parts, []


def boat(make, low):
    name, parts, cloth = make(low)
    wet = lambda q: (1 - 0.35 * smooth(0.10, -0.02, q[2])[:, None]) * (1 - smooth(0.16, 0.0, q[2] + 0.05 * noise(q, 0.12, 5))[:, None] * A((0.28, 0.02, 0.2)))
    timber = [solid(m, *pile(parts[m]), 0, m, wet if m in ("hull", "stripe") else None, shade=m == "mast") for m in ("hull", "stripe", "trim", "deck", "panel", "mast") if m in parts]
    o = merge(name + " timber", timber)
    out = [o]
    plain = [solid(m, *pile(parts[m]), 0, m) for m in ("rope", "iron", "gilt", "lamp", "net", "figure", "fish") if m in parts]
    for n, g, uv in cloth:
        v, t, w = [], [], []
        for flip in (False, True):
            a, b = sheet(g, flip); v.append(a); t.append(b + (len(a) if flip else 0)); w.append(uv.reshape(-1, 2))
        w = np.vstack(w)
        c = solid(n, np.vstack(v), np.vstack(t), 0, n)
        lay = c.data.uv_layers.new(name="UVMap")
        idx = np.empty(len(c.data.loops), np.int32); c.data.loops.foreach_get("vertex_index", idx)
        lay.data.foreach_set("uv", w[idx].ravel().astype(np.float32))
        plain.append(c)
    if plain:
        out.append(merge(name + " gear", plain))
    return out


if __name__ == "__main__":
    for low in (False, True):
        start()
        ship.FINE = not low
        made = [boat(m, low) for m in (smack, dory)]
        every = [o for m in made for o in m]
        for m in made:
            for o in every:
                o.hide_render = o is not m[0]
            paint_planks(m[0], 256 if low else 1024 if "--quick" in sys.argv else 2048)
        for o in every:
            o.hide_render = False
        print("low" if low else "full", {o.name: len(o.data.polygons) for o in every}, flush=True)
        export("boats" + ("_low" if low else ""))
        if not low:
            made[1][0].location.x = 3.5
            if len(made[1]) > 1: made[1][1].location.x = 3.5
            bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "boats.blend"), compress=True)
