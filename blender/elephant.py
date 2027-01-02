"""Old Boro, the elephant that's an isle (Jacob, Jan 1, 2027: "a giant elephant with like people and houses on it", "that moves around").
One unit here's a hundred metres; its front's +y and the sea's at 0. Body, a leg, an ear, the tail and a ring of trunk each on their own, so
that the game can move them (`colossus.rs`). Our own design.

    python3 elephant.py [--quick]      writes ../game/data/elephant.glb and elephant_low.glb
"""
from desert import *
import time

LOOKS.update({
    "hide": ((0.30, 0.245, 0.215), 0.92, 0.0, "skin"), "tusk": ((0.80, 0.70, 0.52), 0.35, 0.0, None), "eyewhite": ((0.10, 0.055, 0.02), 0.12, 0.0, None), "nail": ((0.55, 0.47, 0.38), 0.6, 0.0, None),
    "girth": ((0.34, 0.035, 0.03), 0.9, 0.0, "linen"), "brush": ((0.05, 0.035, 0.03), 0.95, 0.0, "hair"),
    "rug": ((0.30, 0.028, 0.040), 0.92, 0.0, "linen"), "rug2": ((0.030, 0.085, 0.22), 0.92, 0.0, "linen"), "ochre": ((0.62, 0.36, 0.10), 0.95, 0.0, None), "lantern": ((1.0, 0.62, 0.22), 0.4, 0.0, None), "jewel": ((0.02, 0.30, 0.30), 0.08, 0.0, None), "ruby": ((0.50, 0.02, 0.04), 0.08, 0.0, None), "moss": ((0.13, 0.22, 0.06), 1.0, 0.0, "hair"),
})
HIP = {"fore": A((0.46, 0.84, 0.70)), "hind": A((0.46, -0.90, 0.70))}

def sup(p, c, r, k=2.6):
    """A ball with flatter sides."""
    q = [np.abs((p[i] - c[i]) / r[i]) for i in range(3)]
    return ((q[0] ** k + q[1] ** k + q[2] ** k) ** (1 / k) - 1) * min(r)

def creases(p, deep, seed=0):
    """An old elephant's skin: big folds across, a net of small ones."""
    w = noise(p, 0.16, seed, (1, 1, 1)) * 0.06
    fold = np.abs(np.sin((p[1] * 0.35 + p[2] + w) * 34 + noise(p, 0.3, seed + 1) * 3.0)) ** 0.35
    net = np.minimum(np.abs(noise(p, 0.055, seed + 2)), np.abs(noise(p, 0.055, seed + 3)))
    return deep * (1 - fold) + deep * 0.8 * smooth(0.10, 0.0, net)

def old(mossy=0.0, low=None):
    """What's grown on it: moss where rain lies, a pale tide-line with weed under it, dust in the folds."""
    def paint(q):
        c = np.ones((q.shape[1], 3)) * (0.86 + 0.22 * noise(q, 0.25, 11) + 0.10 * noise(q, 0.05, 12))[:, None]
        c = c * (1 + 0.20 * smooth(0.25, 0.8, noise(q, 0.5, 13)))[:, None] * A((1.06, 1.0, 0.95))
        if mossy:
            m = smooth(0.1, 0.5, noise(q, 0.14, 14) + mossy)
            c = c * (1 - m[:, None]) + A((0.52, 0.95, 0.36)) * (0.8 + 0.3 * noise(q, 0.03, 15))[:, None] * m[:, None]
        if low is not None:
            z = q[2] - low + 0.03 * noise(q, 0.1, 16)
            t = smooth(0.10, 0.02, z)[:, None]; c = c * (1 - t) + A((0.42, 0.62, 0.42)) * t
            b = (smooth(0.14, 0.11, z) * smooth(0.02, 0.06, z) * smooth(0.0, 0.3, noise(q, 0.02, 17)))[:, None]; c = c * (1 - b) + A((2.2, 2.3, 2.3)) * b
        return c
    return paint

def body(shape=False):
    def f(p):
        q = mirror(p)
        d = sup(q, (0, -0.05, 0.84), (0.78, 1.34, 0.475))
        for c, r in (((0.34, 0.80, 0.76), (0.40, 0.44, 0.50)), ((0.34, -0.88, 0.76), (0.42, 0.46, 0.50))): d = join(d, egg(q, c, r), 0.10)
        d = join(d, egg(q, (0, 0.05, 0.56), (0.66, 0.95, 0.30)), 0.10)
        # the backbone, showing down the slope of the rump
        d = join(d, rod(q, (0, -0.9, 1.19), (0, -1.36, 0.92), 0.10, 0.07), 0.08)
        # neck and head
        d = join(d, rod(q, (0, 1.00, 0.98), (0, 1.52, 1.16), 0.42, 0.33), 0.16)
        d = join(d, egg(q, (0, 1.70, 1.20), (0.36, 0.38, 0.44)), 0.10)
        d = join(d, egg(q, (0.135, 1.62, 1.50), (0.20, 0.24, 0.20)), 0.08)
        d = join(d, egg(q, (0.22, 1.84, 1.02), (0.17, 0.22, 0.26)), 0.08)
        d = join(d, rod(q, (0, 1.90, 1.28), (0, 2.06, 0.98), 0.20, 0.19), 0.08)
        d = join(d, rod(q, (0, 1.72, 0.86), (0, 1.98, 0.74), 0.16, 0.075), 0.06)
        # where the tusks come out
        d = join(d, rod(q, (0.20, 1.92, 1.02), (0.235, 2.07, 0.84), 0.105, 0.088), 0.04)
        d = join(d, rod(q, (0.26, 1.98, 1.335), (0.345, 1.78, 1.32), 0.045, 0.05), 0.05)
        e = np.sqrt((q[0] - 0.330) ** 2 + (q[1] - 1.905) ** 2 + (q[2] - 1.235) ** 2)
        d = cut(d, e - 0.048, 0.010)
        for k in (0.066, 0.094): d = d - 0.007 * np.exp(-((e - k) / 0.009) ** 2)
        return d + creases(p, 0.0150, 20) - 0.006 * noise(p, 0.07, 24)
    if shape: return f
    hide = clay("hide", f, (-0.95, -1.55, 0.20), (0.95, 2.30, 1.80), 0.0230, 46000, "hide", lambda q: old(0)(q) * (1 - 0.35 * np.exp(-((np.abs(q[0]) - 0.33) ** 2 + (q[1] - 1.905) ** 2 + (q[2] - 1.235) ** 2) / 0.07 ** 2))[:, None], 2)
    v = verts(hide.data)
    o = [hide]
    eyes_ = [cap((s * 0.322, 1.898, 1.235), 0.050, (s, 0.45, 0.05), 1.7, 20, 8) for s in (-1, 1)]
    o.append(solid("eye", *pile(eyes_), 0, "eyewhite"))
    o.append(solid("pupil", *pile([cap((s * 0.322, 1.898, 1.235), 0.0515, (s, 0.62, 0.0), 0.42, 16, 4) for s in (-1, 1)]), 0, "pupil"))
    tusks, bands = [], []
    for s in (-1, 1):
        pts = A([(0.225, 1.99, 0.92), (0.250, 2.12, 0.74), (0.300, 2.34, 0.58), (0.345, 2.60, 0.52), (0.345, 2.84, 0.58), (0.300, 3.02, 0.70)]) * (s, 1, 1)
        from scipy.interpolate import CubicSpline
        t = np.linspace(0, 1, 30); line = CubicSpline(np.linspace(0, 1, len(pts)), pts)(t)
        tusks.append(tube(line, 0.078 * (1 - t) ** 0.55 + 0.004, 14))
        for k in (7, 9, 15): d = line[k + 1] - line[k]; d /= np.linalg.norm(d); r = 0.078 * (1 - t[k]) ** 0.55 + 0.010; bands.append(tube([line[k] - d * 0.018, line[k] + d * 0.018], [r, r], 16))
    o.append(solid("tusks", *pile(tusks), 0, "tusk", lambda q: (0.80 + 0.28 * smooth(2.0, 2.5, q[1]) - 0.15 * (np.sin(q[1] * 60 + 5 * noise(q, 0.1, 5)) > 0.9))[:, None] * A((1, 0.97, 0.90))))
    o.append(solid("bands", *pile(bands), 0, "gold"))
    # great woven girths right round it, a fringe along each edge
    for y, w in ((0.56, 0.085), (-0.50, 0.085)):
        n = 120; a = np.linspace(0, TAU, n + 1)[:-1]; vv, tt = [], []
        for e in (-1, -0.5, 0, 0.5, 1):
            d = np.stack([np.cos(a), 0 * a, np.sin(a)], 1); lo, hi = np.full(n, 0.1), np.full(n, 1.3); mid = A((0, y + e * w, 0.78))
            for _ in range(18):
                m = (lo + hi) / 2; into = f((mid + d * m[:, None]).T) < 0; lo, hi = np.where(into, m, lo), np.where(into, hi, m)
            vv += list(mid + d * (hi + 0.012 + 0.006 * (abs(e) < 0.9))[:, None])
        for i in range(4):
            for j in range(n): q0, q1 = i * n + j, i * n + (j + 1) % n; tt += [(q0, q1, q1 + n), (q0, q1 + n, q0 + n)]
        def woven(q, y=y, w=w):
            u = np.arctan2(q[2] - 0.78, q[0]) * 16; e = np.abs(q[1] - y) / w; z = np.abs(((u / 2) % 1) - 0.5) * 2
            c = np.ones((q.shape[1], 3)); c = np.where((e > 0.80)[:, None], A((2.4, 14.0, 4.0)), c); c = np.where((np.abs(e - 0.72 * z) < 0.13)[:, None], A((2.5, 15.0, 5.0)), c); return np.where((np.abs(e - 0.72 * z + 0.32) < 0.07)[:, None], A((0.25, 4.0, 6.0)), c)
        o.append(solid("girth", A(vv), A(tt), 0, "girth", woven))
    return merge("body", o)

def leg(hind):
    """Its top's at the origin, inside the body; the foot's 1.25 under that."""
    def f(p):
        s = -1 if hind else 1
        d = rod(p, (0, 0, 0.02), (0.0, 0.02 * s, -0.42), 0.27, 0.205)
        d = join(d, rod(p, (0.0, 0.02 * s, -0.42), (0.0, -0.01 * s, -1.02), 0.205, 0.180), 0.05)
        d = join(d, egg(p, (0, 0.05, -0.46), (0.215, 0.20, 0.16)), 0.06)
        d = join(d, rod(p, (0.0, 0.0, -1.0), (0.0, 0.02, -1.20), 0.185, 0.235), 0.05)
        d = np.maximum(d, -1.27 - p[2])
        ring = np.exp(-((p[2] + 0.46) / 0.10) ** 2) + np.exp(-((p[2] + 1.02) / 0.09) ** 2)
        return d + creases(p, 0.014, 30 + hind) + 0.010 * np.abs(np.sin(p[2] * 62 + noise(p, 0.2, 31) * 2)) ** 0.5 * ring - 0.005 * noise(p, 0.06, 32)
    o = [clay("leg", f, (-0.34, -0.34, -1.30), (0.34, 0.34, 0.32), 0.0185, 15000, "hide", old(0, -0.98), 2)]
    nails = [cap((0.235 * math.sin(a), 0.02 + 0.235 * math.cos(a), -1.20), 0.050, (math.sin(a), math.cos(a), 0.2), 1.3, 10, 4) for a in (-1.0, -0.5, 0, 0.5, 1.0)]
    gilt = [tube([(0, 0.0, z) for z in (z0 - 0.022, z0 - 0.018, z0 + 0.018, z0 + 0.022)], [0.20 + e, 0.222 + e, 0.222 + e, 0.20 + e], 30) for z0, e in ((-0.52, 0.018), (-0.90, 0.0))]
    bells = []
    for i in range(14):
        a = i / 14 * TAU; c = (0.232 * math.cos(a), 0.232 * math.sin(a)); bells.append(tube([(c[0], c[1], z) for z in (-0.635, -0.645, -0.675, -0.694, -0.697)], [0.004, 0.013, 0.021, 0.026, 0.001], 9))
    # (a plain wrap between them: a skin laid off his own came out in rags)
    cloth = solid("wrap", *tube([(0, 0.0, z) for z in (-0.612, -0.606, -0.57, -0.534, -0.528)], [0.205, 0.226, 0.229, 0.226, 0.205], 40), 0, "rug", lambda q: np.where((np.abs(np.sin(np.arctan2(q[1], q[0]) * 10)) < 0.30)[:, None], A((4.2, 18.0, 5.5)), A((1, 1, 1))))
    o += [solid("anklet", *pile(gilt), 0, "gold"), solid("bells", *pile(bells), 0, "gold"), cloth]
    return merge("hind" if hind else "fore", o + [solid("nails", *pile(nails), 0, "nail")])

def ear():
    """The right one, hung from its front edge at the origin, its fan out behind (+x out, -y back)."""
    out = [(0.02, 0.28), (-0.12, 0.46), (-0.40, 0.56), (-0.72, 0.48), (-0.95, 0.22), (-0.98, -0.12), (-0.84, -0.46), (-0.58, -0.76), (-0.32, -0.92), (-0.12, -0.74), (0.00, -0.34)]
    from scipy.interpolate import CubicSpline
    k = CubicSpline(np.linspace(0, 1, len(out)), A(out)); n, m = 90, 22
    root = lambda u: A((0.0, 0.30 - 0.64 * u))
    v, t = [], []
    for side in (0, 1):
        b = len(v)
        for i in range(n + 1):
            u = i / n; e = k(u); r = root(u)
            for j in range(m + 1):
                w = j / m; y, z = r + (e - r) * w
                rag = 0.010 * math.sin(u * 44) * w ** 6 + 0.035 * max(0, math.sin(u * 19 + 1) - 0.86) / 0.14 * w ** 10
                x = -0.04 + 0.62 * w - 0.26 * w * w + 0.050 * math.sin(u * 17) * w * w + 0.03 * math.sin(u * 31 + 2) * w ** 3
                th = 0.022 * (1 - 0.75 * w) * (1 if 0 < i < n and j < m else 0); v.append((x + (th if side else -th), y + rag, z - rag * 0.6 - 0.10 * w * w))
        for i in range(n):
            for j in range(m): a, c, d, e = b + i * (m + 1) + j, b + (i + 1) * (m + 1) + j, b + (i + 1) * (m + 1) + j + 1, b + i * (m + 1) + j + 1; t += [(a, c, d), (a, d, e)] if side else [(a, d, c), (a, e, d)]
    def paint(q):
        w = np.clip(np.hypot(q[1], q[2] * 0.7) / 0.7, 0, 1); ray = np.abs(np.sin(np.arctan2(q[2], -q[1] + 0.05) * 13 + 2 * noise(q, 0.2, 41)))
        return old(0)(q) * (0.92 - 0.16 * (ray < 0.12) * (w < 0.9))[:, None] * (1 - w[:, None] * A((-0.10, 0.06, 0.08)))
    rings = []
    for u in (0.66, 0.71, 0.76): e = k(u); q = root(u) + (e - root(u)) * 0.95; rings.append(ring_((-0.04 + 0.62 * 0.95 - 0.26 * 0.9 + 0.045 * math.sin(u * 17), q[0], q[1] - 0.10), 0.055))
    return merge("ear", [solid("fan", A(v), A(t), 0, "hide", paint), solid("rings", *pile(rings), 0, "gold")])

def ring_(c, r):
    a = np.linspace(0, TAU, 23); return tube(np.c_[c[0] + r * np.cos(a), np.full(23, c[1]), c[2] + r * np.sin(a)], np.full(23, 0.0085), 7, ends=False)

def tail():
    t = np.linspace(0, 1, 14); line = np.c_[0.03 * np.sin(t * 3), -0.02 - 0.16 * np.sin(t * 1.6), 0.06 - 0.86 * t]; r = np.random.default_rng(3); h = []
    for k in range(90):
        u = 0.80 + 0.20 * r.random(); a = r.random() * TAU; p = A([np.interp(u, t, line[:, i]) for i in range(3)]); d = A((math.cos(a) * 0.28, math.sin(a) * 0.28, -1.0)); h.append(tube([p, p + d * 0.12, p + d * 0.24 + (0, 0, -0.04)], [0.011, 0.010, 0.002], 4))
    return merge("tail", [solid("t", *tube(line, 0.062 * (1 - t) + 0.016, 12), 0, "hide", old(0)), solid("h", *pile(h), 0, "brush")])

def finery():
    """What he's dressed in: a great rug under the town, edged and fringed with gold; a cloth on his brow with a jewel in it; garlands on his chest;
    and moss and creepers where nobody can reach to brush him."""
    f = body(True); g = lambda p: f(mirror(p)) if False else f(p)
    o = []
    hem = lambda y: 0.60 + 0.055 * np.abs(np.sin((y + 0.02) * 9.5))
    wide = lambda y, e: np.maximum(np.abs(y - 0.03) - 0.42 + e, -9)
    def sheet_(near, thick, *cuts):
        def h(p):
            d = f(p); d = np.abs(d - near) - thick
            for c in cuts: d = np.maximum(d, c(p))
            return d
        return h
    lo, hi = (-0.92, -0.45, 0.52), (0.92, 0.52, 1.02)
    side = lambda p: 0.30 - np.abs(p[0])
    # the rug, and its borders let in
    o.append(clay("rug", sheet_(0.014, 0.009, lambda p: wide(p[1], 0.0), lambda p: hem(p[1]) - p[2], side), lo, hi, 0.0125, 9000, "rug", lambda q: np.ones((q.shape[1], 3)) * (0.9 + 0.25 * noise(q, 0.03, 61))[:, None], 0))
    def border(p): y, z = p[1], p[2]; return np.minimum(np.abs(wide(y, 0.045)) - 0.010, np.minimum(np.abs(wide(y, 0.075)) - 0.004, np.minimum(np.abs(z - hem(y) - 0.040) - 0.010, np.abs(z - hem(y) - 0.068) - 0.004)))
    o.append(clay("border", sheet_(0.021, 0.008, border, lambda p: wide(p[1], 0.0), lambda p: hem(p[1]) - p[2], side), lo, hi, 0.0100, 9000, "gold", None, 0))
    def medal(p):
        y, z = p[1] - 0.03, p[2] - 0.80; d = 9.0
        for cy, k in ((0.0, 1.0), (-0.22, 0.62), (0.22, 0.62)):
            u, v = np.abs(y - cy), np.abs(z) ; a = np.arctan2(v, u); rr = np.hypot(u, v); star = rr - 0.100 * k * (0.72 + 0.28 * np.abs(np.cos(a * 4)))
            d = np.minimum(d, np.minimum(np.abs(star) - 0.007, np.minimum(np.abs(rr - 0.048 * k) - 0.006, (u + v) - 0.026 * k)))
        return d
    o.append(clay("medal", sheet_(0.021, 0.008, medal, side), lo, hi, 0.0088, 9000, "gold", None, 0))
    field = lambda p: np.hypot(p[1] - 0.03, p[2] - 0.80) - 0.072
    o.append(clay("field", sheet_(0.018, 0.008, field, side), (-0.92, -0.10, 0.70), (0.92, 0.16, 0.92), 0.0100, 1800, "rug2", None, 0))
    # a tassel at every point of its hem
    at = lambda y, z, x0=1.0: next((x for x in np.linspace(x0, 0.2, 180) if f(tuple(A([v]) for v in (x, y, z)))[0] < 0.016), 0.6)
    tas = []
    for s in (-1, 1):
        for y in np.linspace(-0.37, 0.43, 17):
            z = float(hem(y)); x = s * (at(y, z + 0.02) + 0.012); tas.append(tube([(x, y, z + 0.012), (x, y, z - 0.004), (x, y, z - 0.018), (x, y, z - 0.030), (x * 1.01, y, z - 0.085), (x * 1.01, y, z - 0.088)], [0.004, 0.011, 0.012, 0.007, 0.014, 0.001], 8))
    # the brow: a cloth to a point between his eyes, edged in gold, a jewel in the middle of it, chains to his ears
    brow = lambda p: (p[2] - 1.0) * 0 + np.maximum(np.abs(p[0]) - 0.20 * np.clip((p[2] - 1.16) / 0.40, 0, 1) ** 0.6, np.maximum(1.17 - p[2], 1.66 - p[1]))
    bl, bh = (-0.26, 1.64, 1.14), (0.26, 2.14, 1.72)
    o.append(clay("brow", sheet_(0.012, 0.008, brow), bl, bh, 0.0090, 4200, "rug", None, 0)); o.append(clay("browedge", sheet_(0.018, 0.009, lambda p: np.abs(brow(p) + 0.012) - 0.009), bl, bh, 0.0080, 4200, "gold", None, 0))
    def sun(p): u, v = np.abs(p[0]), p[2] - 1.43; rr = np.hypot(u, v); a = np.arctan2(v, u); return np.maximum(np.minimum(np.abs(rr - 0.060) - 0.008, np.maximum(rr - 0.105, np.abs(np.sin(a * 6)) * rr - 0.010)), 0.045 - rr)
    o.append(clay("sun", sheet_(0.020, 0.010, sun, lambda p: 1.66 - p[1]), bl, bh, 0.0080, 3600, "gold", None, 0))
    front = lambda x, z: next((y for y in np.linspace(2.3, 1.4, 220) if f(tuple(A([v]) for v in (x, y, z)))[0] < 0.0), 1.9)
    y = front(0, 1.43); gem = [cap((0, y + 0.012, 1.43), 0.046, (0, 1, 0.35), 1.5, 14, 6)]; rub = [cap((s * 0.085, front(s * 0.085, 1.53) + 0.008, 1.53), 0.020, (0, 1, 0.5), 1.5, 10, 4) for s in (-1, 1)] + [cap((0, front(0, 1.25) + 0.008, 1.25), 0.022, (0, 1, 0.2), 1.5, 10, 4)]
    tas.append(tube([(0, front(0, 1.17) + 0.02, z) for z in (1.18, 1.165, 1.15, 1.14, 1.06, 1.058)], [0.004, 0.014, 0.015, 0.008, 0.018, 0.001], 8))
    chains = []
    for s in (-1, 1):
        for k, (a, b) in enumerate((((0.19, 1.56), (0.335, 1.50)), ((0.17, 1.46), (0.345, 1.38)))):
            L = []
            for t in np.linspace(0, 1, 12): x = s * (a[0] + (b[0] - a[0]) * t); z = a[1] + (b[1] - a[1]) * t - 0.05 * 4 * t * (1 - t); L.append((x, front(x, z) + 0.016, z))
            chains.append(tube(L, [0.0065 if i % 2 else 0.0045 for i in range(12)], 6)); chains += [tube([(*L[i][:2], L[i][2] - d) for d in (0.004, 0.014, 0.030, 0.031)], [0.003, 0.009, 0.013, 0.001], 7) for i in (3, 6, 9)]
    # a swag of chain under each tusk, band to band, with lanterns on (none across: his trunk has to come up between them)
    from scipy.interpolate import CubicSpline
    line = CubicSpline(np.linspace(0, 1, 6), A([(0.225, 1.99, 0.92), (0.250, 2.12, 0.74), (0.300, 2.34, 0.58), (0.345, 2.60, 0.52), (0.345, 2.84, 0.58), (0.300, 3.02, 0.70)])); lamps = []
    for s in (-1, 1):
        for u0, u1, sag in ((9 / 29, 15 / 29, 0.055), (15 / 29, 22 / 29, 0.050)):
            L = [line(u0 + (u1 - u0) * t) * (s, 1, 1) - (0, 0, 0.056 * (1 - (u0 + (u1 - u0) * t)) ** 0.5 + sag * 4 * t * (1 - t)) for t in np.linspace(0, 1, 11)]; chains.append(tube(L, [0.0055] * 11, 6))
            for i in (2, 5, 8): x, y, z = L[i]; lamps.append(tube([(x, y, z - d) for d in (0.002, 0.012, 0.016, 0.050, 0.054, 0.064)], [0.004, 0.006, 0.019, 0.019, 0.012, 0.002], 8))
    o.append(solid("chains", *pile(chains), 0, "gold")); o.append(solid("tassels", *pile(tas), 0, "gold")); o.append(solid("gem", *pile(gem), 0, "jewel")); o.append(solid("rubies", *pile(rub), 0, "ruby"))
    o.append(solid("lamps", *pile(lamps), 0, "lantern"))
    # creepers and moss down his flanks, from the edge of the town and over his shoulders
    rr = np.random.default_rng(9); vines, leaves = [], []
    for i in range(70):
        s = 1 if i % 2 else -1; y = rr.uniform(-1.22, 1.30)
        if abs(y - 0.03) < 0.50: continue
        z = rr.uniform(1.10, 1.20); L = []; end = z - rr.uniform(0.12, 0.44); w = 0.0
        while z > end:
            w += rr.normal() * 0.006; yy = y + w; x = at(yy, z, 1.0); L.append((s * (x + 0.006), yy, z)); z -= 0.022
        if len(L) < 4: continue
        vines.append(tube(L, [0.006] * len(L), 4))
        for q in L[1:]:
            for _ in range(2): a = rr.uniform(0, TAU); k = rr.uniform(0.009, 0.019); e = A(q) + (s * 0.006, rr.normal() * 0.014, rr.normal() * 0.010); leaves.append((A([e + (0, k * math.cos(a), k * math.sin(a)), e + (s * 0.006, -k * math.sin(a), k * math.cos(a)), e + (0, -k * math.cos(a), -k * math.sin(a)), e + (s * 0.006, k * math.sin(a), -k * math.cos(a))]), A([(0, 1, 2), (0, 2, 3), (0, 2, 1), (0, 3, 2)])))
    o.append(solid("vines", *pile(vines + leaves), 0, "moss", lambda q: (1 + 0.7 * noise(q, 0.02, 62))[:, None] * np.ones(3)))
    # and painted on his shoulders and haunches, a great wheel each
    def wheel(cy, cz, R):
        def h(p): u, v = p[1] - cy, p[2] - cz; rr = np.hypot(u, v); a = np.arctan2(v, u); return np.minimum(np.minimum(np.abs(rr - R) - 0.009, np.abs(rr - R * 0.80) - 0.004), np.minimum(np.abs(rr - R * (0.50 + 0.17 * np.abs(np.cos(a * 4)))) - 0.006, np.maximum(np.abs(np.sin(a * 8)) * rr - 0.007, np.abs(rr - R * 0.90) - R * 0.08)))
        return h
    for cy, cz, R in ((0.86, 0.84, 0.17), (-0.90, 0.84, 0.20)): o.append(clay("wheel", sheet_(0.004, 0.0075, wheel(cy, cz, R), side), (-0.92, cy - R - 0.03, cz - R - 0.03), (0.92, cy + R + 0.03, cz + R + 0.03), 0.0085, 6500, "ochre", None, 0))
    return merge("finery", o)

def hoop():
    """A gold ring for his trunk, the size of a fold of it, with bells."""
    b = [tube([(0, 0, z) for z in (-0.20, -0.16, 0.0, 0.16, 0.20)], [0.96, 1.10, 1.14, 1.10, 0.96], 34)]
    for i in range(12): a = i / 12 * TAU; b.append(tube([(1.13 * math.cos(a), 1.13 * math.sin(a), 0), (1.24 * math.cos(a), 1.24 * math.sin(a), 0), (1.38 * math.cos(a), 1.38 * math.sin(a), 0), (1.39 * math.cos(a), 1.39 * math.sin(a), 0)], [0.05, 0.10, 0.13, 0.01], 8))
    return merge("hoop", [solid("h", *pile(b), 0, "gold")])

def trunk():
    """One fold of it, 1 long (+z) and 1 in radius: the game strings them along a line, each smaller than the last. Rounded off at both ends, so
    that they sit in each other round a bend."""
    def f(p):
        r = np.hypot(p[0], p[1]); a = np.arctan2(p[1], p[0]); z = p[2]
        w = 0.985 - 0.17 * np.abs((z - 0.5) / 0.8) ** 2.4 + 0.012 * np.sin(a * 5 + z * 3) + 0.010 * np.sin(a * 13)
        return np.maximum(r - w, np.maximum(-0.3 - z, z - 1.3)) - 0.022 * noise(p, 0.22, 51)
    return merge("trunk", [clay("t", f, (-1.15, -1.15, -0.4), (1.15, 1.15, 1.4), 0.055, 2200, "hide", lambda q: old(0)(q / 6) * (1 - 0.34 * np.clip(np.abs((q[2] - 0.5) / 0.55) - 0.55, 0, 1))[:, None], 1)])

def snout():
    """The end of it: two nostrils and a finger over them. The same size as a ring."""
    def f(p):
        r = np.hypot(p[0], p[1]); z = p[2]
        d = np.maximum(r - (0.94 + 0.16 * smooth(0.4, 1.1, z)), np.maximum(-0.22 - z, z - 1.15))
        d = join(d, rod(p, (0, 0.75, 0.8), (0, 0.55, 1.75), 0.34, 0.16), 0.2)
        d = join(d, rod(p, (0, -0.75, 0.8), (0, -0.72, 1.35), 0.36, 0.22), 0.2)
        for s in (-1, 1): d = cut(d, egg(p, (s * 0.40, 0, 1.30), (0.27, 0.40, 0.75)), 0.08)
        return d - 0.02 * noise(p, 0.25, 52)
    return merge("snout", [clay("t", f, (-1.3, -1.3, -0.3), (1.3, 1.3, 2.0), 0.060, 3000, "hide", lambda q: old(0)(q / 6) * (1 - 0.6 * smooth(1.05, 0.7, q[2]) * (np.hypot(q[0], q[1]) < 0.75))[:, None], 1)])

if __name__ == "__main__":
    QUICK = "--quick" in sys.argv
    parts = "/tmp/boro_parts"; os.makedirs(parts, exist_ok=True)
    todo = [(body, "body", 2048, 9000), (lambda: leg(False), "fore", 1024, 2200), (lambda: leg(True), "hind", 1024, 2200), (ear, "ear", 1024, 1400), (tail, "tail", 256, 500), (trunk, "trunk", 512, 220), (snout, "snout", 256, 420), (finery, "finery", 2048, 15000), (hoop, "hoop", 256, 380)]
    only = [a for a in sys.argv[1:] if not a.startswith("-")]
    for make, name, size, low in todo:
        if only and name not in only: continue
        t = time.time(); ship.start(); o = make(); n = count(o); bake(o, size // (4 if QUICK else 1)); o.name = o.data.name = name + "_near"
        b = thinned(o, name + "_far", low); print(name, n, count(b), f"{time.time() - t:.0f} s", flush=True)
        bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(parts, name + ".blend"), compress=True)
    if not QUICK and (not only or "--join" in sys.argv):
        for low in (False, True):
            ship.start()
            for _, name, _, _ in todo:
                with bpy.data.libraries.load(os.path.join(parts, name + ".blend")) as (src, dst): dst.objects = [name + "_far"] if low else [name + "_near", name + "_far"]
                for o in dst.objects: bpy.context.collection.objects.link(o)
            if low:
                for i in bpy.data.images:
                    if i.size[0] > 256: i.scale(i.size[0] // 2, i.size[1] // 2); i.pack()
            bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, "../game/data/elephant_low.glb" if low else "../game/data/elephant.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=90, export_animations=False, export_vertex_color="NONE")
