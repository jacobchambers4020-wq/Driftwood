"""Driftwood's fish folk: six kinds of head, webbed hands, bare feet and a back fin, to go with the clothes from people.py.
Our own designs (the first kind is the one in art/Echo Grotto Fishman Village.png).

    python3 fishfolk.py [--quick]      writes fish.blend and ../game/data/fish.glb
"""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import people

A = np.array


def fan(base, tip, rays, out=1, n=8, rows=9, bite=0.17, thick=0.0026):
    """A fin: a thin sheet from a line of points to the ends of its rays, notched between them. Gives points, triangles, paint."""
    base, tip = np.array(base, float), np.array(tip, float)
    m = rays * n + 1
    t = np.linspace(0, 1, m)
    from scipy.interpolate import PchipInterpolator
    line = lambda k: PchipInterpolator(np.linspace(0, 1, len(k)), k)(t)
    b, e = line(base), line(tip)
    ray = np.abs(np.cos(np.pi * t * rays)) ** 3                    # 1 along each ray
    reach = 1 - bite * (1 - ray) - 0
    g = np.zeros((m, rows, 3))
    for j in range(rows):
        v = j / (rows - 1)
        g[:, j] = b + (e - b) * (v * (1 + (reach - 1) * v))[:, None]
        g[:, j, 2] -= 0.004 * v * (1 - ray)
    nrm = np.cross(np.gradient(g, axis=0), np.gradient(g, axis=1))
    nrm /= np.linalg.norm(nrm, axis=2, keepdims=True) + 1e-9
    v = np.linspace(0, 1, rows)
    th = (0.0010 + thick * ray[:, None]) * (1 - 0.75 * v)[None]
    th[0] = th[-1] = 0; th[:, -1] = 0
    pts = np.concatenate([(g + nrm * th[..., None]).reshape(-1, 3), (g - nrm * th[..., None]).reshape(-1, 3)])
    tri, o = [], m * rows
    for i in range(m - 1):
        for j in range(rows - 1):
            q, r = i * rows + j, (i + 1) * rows + j
            tri += [(q, r, r + 1), (q, r + 1, q + 1), (o + q, o + r + 1, o + r), (o + q, o + q + 1, o + r + 1)]
    shade = (0.62 + 0.50 * v[None] - 0.24 * ray[:, None] * (1 - v[None] * 0.6)).ravel()
    paint = np.stack([shade * 1.05, shade * (0.88 + 0.16 * np.tile(v, m)), shade * 0.9], 1)
    return pts, np.array(tri), np.vstack([paint, paint])


def fins(name, sheets):
    v, t = pile([(a, b) for a, b, _ in sheets])
    c = np.vstack([k for _, _, k in sheets])
    return solid(name, v, t, 0, "fin", lambda q: c)


def both(base, tip, rays, **k):
    return [fan(np.array(base) * (s, 1, 1), np.array(tip) * (s, 1, 1), rays, **k) for s in (1, -1)]


def eyes(at, r, look, slit=(1, 1), dark=False, iris=1.05):
    """A pair of eyes: a big coloured ball and a pupil (`slit`: its width and height)."""
    out = []
    for s in (-1, 1):
        c, o = A(at) * (s, 1, 1), A(look, float) * (s, 1, 1)
        o /= np.linalg.norm(o)
        out.append(solid(f"ball{s}", *cap(c, r, o, 1.8, 28, 12), 0, "pupil" if dark else "eye"))
        if not dark:
            out.append(solid(f"iris{s}", *cap(c, r * 1.012, o, iris, 28, 6), 0, "fisheye"))
            v, t = cap(c, r * 1.024, o, 0.46, 24, 3)
            side = np.cross(o, (0, 0, 1)); side /= np.linalg.norm(side); up = np.cross(side, o)
            d = v - c
            a, b = d @ side * slit[0], d @ up * slit[1]
            v = c + side * a[:, None] + up * b[:, None] + o * np.sqrt(np.maximum((r * 1.024) ** 2 - a * a - b * b, 0))[:, None]
            out.append(solid(f"pupil{s}", v, t, 0, "pupil"))
    return out


def lidded(d, q, at, r, look, open_=0.50):
    """A socket and a thick lid round each eye."""
    o = A(look, float) / np.linalg.norm(look)
    rel = [q[i] - at[i] for i in range(3)]
    ball = np.sqrt(sum(k * k for k in rel))
    ahead = sum(rel[i] * o[i] for i in range(3)) / np.maximum(ball, 1e-6)
    d = cut(d, ball - r * 0.98, 0.004)
    lid = np.maximum(np.abs(ball - r * 1.10) - r * 0.13, (ahead - open_) * r)
    return join(d, lid, r * 0.35)


def neck(d, q):
    d = join(d, rod(q, (0, -0.022, 1.43), (0, -0.014, 1.64), 0.0580, 0.0560), 0.030)
    return join(d, rod(q, (0.030, 0.028, 1.462), (0.056, -0.018, 1.640), 0.0130), 0.018)


def gills(d, q, at=(0.066, -0.010, 1.655), k=4, step=0.0135, tall=0.022, deep=0.0036):
    for i in range(k):
        y = at[1] - i * step
        d = cut(d, rod(q, (at[0], y + 0.004, at[2] + tall), (at[0] - 0.008, y - 0.004, at[2] - tall), deep * 1.5), 0.003)
    return d


def two_tone(back, belly, split=1.66, soft=0.035, marks=None):
    """Dark above and behind, pale below and in front, with marks (1 where marked)."""
    def paint(q):
        z = q[2] - 0.35 * np.maximum(q[1], 0) + 0.010 * noise(q, 0.03, 12)
        k = smooth(split - soft, split + soft, z)[:, None]
        c = A(belly) * (1 - k) + A(back) * k
        if marks is not None:
            m, col = marks(q)
            c = c * (1 - m[:, None]) + A(col) * m[:, None]
        return c
    return paint


def teeth(spots):
    return solid("teeth", *pile([tube([a, (A(a) + A(b)) / 2, b], [w, w * 0.72, w * 0.08], 7) for a, b, w in spots]), 0, "tooth", lambda q: np.full((q.shape[1], 3), 1.6))


LO, HI = (-0.135, -0.150, 1.43), (0.135, 0.190, 1.900)


def reef():
    """Bright, sharp-featured, with fins for ears and a crest: the folk of Echo Grotto."""
    at, look, r = A((0.0475, 0.0600, 1.7230)), (0.62, 1.0, 0.05), 0.0200
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.014, 1.735), (0.0770, 0.0980, 0.0860))
        d = join(d, egg(q, (0, 0.050, 1.672), (0.0540, 0.0620, 0.0400)), 0.040)
        d = join(d, egg(q, (0, 0.086, 1.684), (0.0290, 0.0300, 0.0210)), 0.028)
        d = join(d, egg(q, (0, 0.066, 1.636), (0.0360, 0.0360, 0.0170)), 0.022)
        d = join(d, rod(q, (0.014, 0.092, 1.745), (0.066, 0.040, 1.757), 0.0110, 0.0090), 0.018)
        d = neck(d, q)
        d = cut(d, rod(q, (0, 0.122, 1.6590), (0.0560, 0.060, 1.6640), 0.0022), 0.004)
        d = cut(d, egg(q, (0.0100, 0.114, 1.6930), (0.0032, 0.0060, 0.0036)), 0.003)
        return lidded(gills(d, q), q, at, r, look)
    parts = [clay("reefhead", f, LO, HI, 0.0017, 14000, "scale", two_tone((0.72, 0.80, 0.84), (1.10, 1.18, 0.98), 1.652, marks=lambda q: (smooth(0.35, 0.75, np.sin(q[2] * 190 + 2 * noise(q, 0.04, 3))) * smooth(0.02, -0.03, q[1]) * smooth(1.67, 1.70, q[2]) * 0.6, (0.42, 0.50, 0.62))), 3)]
    parts += eyes(at, r, look, (0.72, 1.15))
    ear = both([(0.064, 0.000, 1.768), (0.072, -0.010, 1.722), (0.060, -0.016, 1.668)], [(0.128, -0.046, 1.862), (0.178, -0.066, 1.762), (0.112, -0.062, 1.640)], 6)
    crest = fan([(0, 0.060, 1.795), (0, 0.000, 1.810), (0, -0.070, 1.785), (0, -0.098, 1.720)], [(0, 0.056, 1.838), (0, -0.030, 1.898), (0, -0.140, 1.860), (0, -0.166, 1.715)], 8)
    return merge("reef", parts + [fins("reeffins", ear + [crest])])


def shark():
    """Grey, heavy and blunt: a snout, five gills and rows of teeth."""
    at, look, r = A((0.0720, 0.0560, 1.7230)), (1.0, 0.55, 0.05), 0.0115
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.016, 1.728), (0.0820, 0.1020, 0.0840))
        snout = [q[0] * 0.70, q[1], (q[2] - 1.722) * 1.12 + 1.722]
        d = join(d, rod(snout, (0, 0.020, 1.722), (0, 0.118, 1.712), 0.0660, 0.0300), 0.034)
        d = join(d, egg(q, (0, 0.040, 1.632), (0.0700, 0.0640, 0.0270)), 0.030)
        d = join(d, rod(q, (0.030, 0.085, 1.745), (0.068, 0.035, 1.741), 0.0100), 0.016)
        d = neck(d, q)
        # the mouth: a wide sickle under the snout
        y = 0.120 - 12.0 * q[0] ** 2
        mouth = np.maximum(np.maximum(np.abs(q[2] - 1.6660 + 3.2 * q[0] ** 2) - 0.0095, q[1] - 0.2), np.maximum(y - 0.050 - q[1], q[0] - 0.0640))
        d = cut(d, mouth, 0.005)
        d = cut(d, egg(q, (0.0240, 0.138, 1.7040), (0.0060, 0.0080, 0.0030)), 0.003)
        return lidded(gills(d, q, (0.074, -0.012, 1.664), 5, 0.0125, 0.026, 0.0050), q, at, r, look, 0.40)
    parts = [clay("sharkhead", f, LO, HI, 0.0017, 14000, "wet", two_tone((0.74, 0.76, 0.78), (1.20, 1.18, 1.14), 1.668, 0.012), 3)]
    parts += eyes(at, r, look, dark=True)
    row = []
    for s in (-1, 1):
        for i in range(6):
            x = 0.005 + i * 0.0100
            y, z = 0.0990 - 12.0 * x * x, 1.6660 - 3.2 * x * x
            row.append(((s * x, y, z + 0.0105), (s * x, y + 0.002, z - 0.0055), 0.0046))
            row.append(((s * (x + 0.0050), y - 0.005, z - 0.0105), (s * (x + 0.0050), y - 0.003, z + 0.0045), 0.0040))
    parts.append(teeth(row))
    crest = fan([(0, 0.000, 1.802), (0, -0.040, 1.806), (0, -0.090, 1.775)], [(0, -0.052, 1.870), (0, -0.090, 1.872), (0, -0.122, 1.790)], 3, bite=0.05, thick=0.006)
    return merge("shark", parts + [fins("sharkfins", [crest])])


def angler():
    """From the deep: all jaw, needle teeth, and a lamp of their own."""
    at, look, r = A((0.0560, 0.0520, 1.7480)), (0.75, 1.0, 0.18), 0.0150
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.012, 1.722), (0.0920, 0.1000, 0.0850))
        d = join(d, egg(q, (0, 0.052, 1.700), (0.0720, 0.0500, 0.0360)), 0.030)
        d = join(d, egg(q, (0, 0.050, 1.628), (0.0820, 0.0740, 0.0300)), 0.022)
        d = join(d, rod(q, (0.012, 0.085, 1.777), (0.074, 0.030, 1.780), 0.0120, 0.0100), 0.018)
        d = neck(d, q)
        gape = np.maximum(np.maximum(np.abs(q[2] - 1.6600 - 1.6 * q[0] ** 2) - 0.0110, 0.052 - 5.0 * q[0] ** 2 - q[1]), q[0] - 0.0760)
        d = cut(d, gape, 0.006)
        d = d - 0.0022 * np.maximum(noise(p, 0.012, 21), 0) ** 2
        return lidded(gills(d, q, (0.080, -0.030, 1.655), 3), q, at, r, look, 0.35)
    parts = [clay("anglerhead", f, LO, HI, 0.0017, 14000, "wet", two_tone((0.72, 0.66, 0.70), (0.98, 0.84, 0.78), 1.640, 0.04, lambda q: (smooth(0.5, 1.1, noise(q, 0.018, 31)) * 0.6, (0.42, 0.40, 0.48))), 3)]
    parts += eyes(at, r, look, (0.9, 0.9))
    row, rng = [], np.random.default_rng(8)
    for s in (-1, 1):
        for i in range(6):
            x = 0.006 + i * 0.0125
            y = 0.112 - 9.0 * x * x
            row.append(((s * x, y - 0.004, 1.6440 + 1.6 * x * x), (s * x * 0.98, y + 0.002, 1.672 + 0.016 * rng.random() + 1.6 * x * x), 0.0036))
            if i < 5:
                row.append(((s * (x + 0.006), y - 0.018, 1.6760), (s * (x + 0.006), y - 0.013, 1.655 - 0.008 * rng.random()), 0.0030))
    parts.append(teeth(row))
    t = np.linspace(0, 1, 18)
    stalk = np.c_[np.zeros(18), 0.045 + 0.150 * t ** 1.5, 1.798 + 0.135 * np.sin(t * 2.35)]
    parts.append(solid("stalk", *tube(stalk, 0.0062 - 0.0036 * t, 9), 0, "wet"))
    end = stalk[-1]
    ang = np.linspace(0.02, math.pi - 0.02, 12)
    parts.append(solid("lamp", *tube([end + (0, 0, -0.016 * (1 - math.cos(a)) + 0.004) for a in ang], 0.0155 * np.sin(ang), 16, side=(1, 0, 0)), 0, "glow"))
    ear = both([(0.080, -0.020, 1.750), (0.084, -0.030, 1.715), (0.076, -0.030, 1.675)], [(0.128, -0.062, 1.796), (0.142, -0.075, 1.715), (0.118, -0.070, 1.648)], 4, bite=0.28)
    crest = fan([(0, -0.030, 1.802), (0, -0.075, 1.778), (0, -0.106, 1.720)], [(0, -0.062, 1.862), (0, -0.142, 1.822), (0, -0.160, 1.700)], 5, bite=0.34)
    return merge("angler", parts + [fins("anglerfins", ear + [crest])])


def octopus():
    """A tall soft head, and arms for a mane."""
    at, look, r = A((0.0500, 0.0560, 1.7080)), (0.75, 1.0, 0.0), 0.0180
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.050, 1.792), (0.0880, 0.1130, 0.0980))
        d = join(d, egg(q, (0, 0.002, 1.700), (0.0660, 0.0800, 0.0660)), 0.055)
        d = join(d, egg(q, (0, 0.050, 1.655), (0.0400, 0.0360, 0.0300)), 0.030)
        d = join(d, rod(q, (0.030, 0.068, 1.733), (0.068, 0.030, 1.735), 0.0120), 0.018)
        d = neck(d, q)
        d = cut(d, rod(q, (0, 0.094, 1.6550), (0.0240, 0.078, 1.6520), 0.0018), 0.004)
        d = d - 0.0024 * np.maximum(noise(p, 0.016, 17), 0) ** 2 * smooth(1.72, 1.78, p[2])
        return lidded(d, q, at, r, look, 0.45)
    dots = lambda q: (smooth(0.55, 0.9, noise(q, 0.022, 41)) * smooth(1.68, 1.74, q[2]) * 0.7, (1.15, 0.86, 0.66))
    parts = [clay("octohead", f, LO, (0.135, 0.190, 1.915), 0.0018, 13000, "wet", two_tone((0.80, 0.72, 0.76), (1.05, 0.98, 0.95), 1.645, 0.04, dots), 3)]
    parts += eyes(at, r, look, (1.5, 0.42))
    arms, cups, rng = [], [], np.random.default_rng(3)
    for k in range(13):
        a = math.pi * (0.5 + 2 * (k + 0.5) / 13)
        ca, sa = math.cos(a), math.sin(a)
        front = max(sa, 0)
        long_ = (0.26 if front < 0.4 else 0.19) + 0.05 * rng.random()
        n = 22
        t = np.linspace(0, 1, n)
        # out over the collar, down the chest or back, and a curl at the end
        out = 0.052 + 0.105 * smooth(0.05, 0.55, t) + 0.022 * front * t
        turn = a + 0.20 * np.sin(t * 5 + k * 1.7) * t
        z = 1.668 - long_ * t + 0.050 * np.maximum(t - 0.78, 0) / 0.22
        out = out + 0.030 * np.maximum(t - 0.70, 0) / 0.30
        line = np.c_[np.cos(turn) * out * 1.05, np.sin(turn) * out - 0.004, z]
        rad = 0.0190 * (1 - t) ** 0.75 + 0.0022
        arms.append(tube(line, rad, 10))
        for i in range(3, n - 3):
            o = A((math.cos(turn[i]), math.sin(turn[i]), 0.10)); side = A((-o[1], o[0], 0))
            for w in (-0.42, 0.42):
                c = line[i] + (o * math.cos(w) + side * math.sin(w)) * rad[i] * 0.97
                m = rad[i] * 0.30
                cups.append(tube([c - o * m * 0.3, c + o * m * 0.45, c + o * m * 0.25], [m, m * 0.85, m * 0.3], 6))
    v, t = pile(arms)
    parts.append(solid("arms", v, t, 0, "wet", lambda q: (1.30 + 0.20 * smooth(1.66, 1.45, q[2]))[:, None] * A((1.0, 0.90, 0.92))))
    parts.append(solid("cups", *pile(cups), 0, "fin", lambda q: np.full((q.shape[1], 3), 1.5)))
    return merge("octopus", parts)


def eel():
    """Long-faced and spotted, with one ribbon of fin from brow to back."""
    at, look, r = A((0.0385, 0.0720, 1.7290)), (0.85, 1.0, 0.10), 0.0125
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.018, 1.738), (0.0620, 0.0960, 0.0840))
        d = join(d, rod(q, (0, 0.030, 1.712), (0, 0.142, 1.694), 0.0480, 0.0230), 0.034)
        d = join(d, rod(q, (0, 0.020, 1.650), (0, 0.128, 1.660), 0.0330, 0.0150), 0.016)
        d = join(d, egg(q, (0.030, 0.000, 1.665), (0.0320, 0.0480, 0.0400)), 0.024)
        d = neck(d, q)
        d = cut(d, rod(q, (0, 0.170, 1.6735), (0.0400, 0.050, 1.6720), 0.0038, 0.0024), 0.004)
        d = cut(d, egg(q, (0.0110, 0.160, 1.7010), (0.0036, 0.0050, 0.0036)), 0.003)
        return lidded(gills(d, q, (0.062, -0.024, 1.655), 2, 0.018), q, at, r, look)
    spots = lambda q: (smooth(0.35, 0.6, noise(q, 0.020, 51)) * 0.9, (1.10, 0.95, 0.50))
    parts = [clay("eelhead", f, LO, HI, 0.0017, 14000, "wet", two_tone((0.60, 0.62, 0.55), (1.05, 1.0, 0.78), 1.640, 0.03, spots), 3)]
    parts += eyes(at, r, look, (0.8, 0.8))
    row = []
    for s in (-1, 1):
        for i in range(6):
            y = 0.148 - i * 0.0125
            x = 0.0105 + i * 0.0032
            row.append(((s * x, y, 1.6830), (s * x, y + 0.001, 1.6705), 0.0022))
    parts.append(teeth(row))
    ribbon = fan([(0, 0.055, 1.795), (0, 0.000, 1.815), (0, -0.075, 1.790), (0, -0.106, 1.725), (0, -0.082, 1.645), (0, -0.070, 1.560)], [(0, 0.058, 1.822), (0, -0.018, 1.874), (0, -0.128, 1.850), (0, -0.172, 1.735), (0, -0.150, 1.630), (0, -0.118, 1.548)], 16, bite=0.10)
    return merge("eel", parts + [fins("eelfins", [ribbon])])


def puffer():
    """Round, prickly and small-mouthed."""
    at, look, r = A((0.0760, 0.0640, 1.7600)), (0.80, 1.0, 0.12), 0.0215
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.004, 1.728), (0.1160, 0.1120, 0.1000))
        d = neck(d, q)
        ring = np.sqrt((np.hypot(q[0] / 1.35, q[2] - 1.700) - 0.0125) ** 2 + (q[1] - 0.112) ** 2) - 0.0078
        d = join(d, ring, 0.010)
        d = cut(d, egg(q, (0, 0.122, 1.700), (0.0140, 0.0180, 0.0050)), 0.004)
        return lidded(d, q, at, r, look, 0.48)
    patch = lambda q: (smooth(0.45, 0.75, noise(q, 0.045, 61)) * smooth(1.70, 1.74, q[2]) * 0.8, (0.48, 0.42, 0.34))
    parts = [clay("pufferhead", f, LO, HI, 0.0018, 14000, "wet", two_tone((0.86, 0.80, 0.62), (1.22, 1.20, 1.12), 1.700, 0.03, patch), 3)]
    parts += eyes(at, r, look, (1.0, 1.0))
    parts.append(teeth([((s * 0.0045, 0.110, 1.700 + u * 0.010), (s * 0.0045, 0.117, 1.700 + u * 0.001), 0.0046) for s in (-1, 1) for u in (-1, 1)]))
    c, spikes = A((0, -0.004, 1.728)), []
    for i in range(150):
        z = 1 - 2 * (i + 0.5) / 150
        a = i * 2.39996
        d = A((math.cos(a) * math.sqrt(1 - z * z), math.sin(a) * math.sqrt(1 - z * z), z))
        p = c + d * (0.1160, 0.1120, 0.1000)
        clear = min(np.linalg.norm(p - at * (s, 1, 1)) for s in (-1, 1)) > 0.034 and np.linalg.norm(p - (0, 0.112, 1.700)) > 0.036
        if clear and z > -0.72:
            spikes.append(tube([p - d * 0.004, p + d * 0.008, p + d * 0.022 - (0, 0.006, 0)], [0.0052, 0.0030, 0.0004], 6))
    parts.append(solid("spikes", *pile(spikes), 0, "tooth", lambda q: np.full((q.shape[1], 3), 1.4)))
    ear = both([(0.108, -0.020, 1.745), (0.110, -0.030, 1.715), (0.100, -0.034, 1.690)], [(0.160, -0.050, 1.782), (0.176, -0.066, 1.720), (0.146, -0.066, 1.670)], 4)
    crest = fan([(0, -0.050, 1.812), (0, -0.090, 1.785)], [(0, -0.100, 1.866), (0, -0.142, 1.812)], 4)
    return merge("puffer", parts + [fins("pufferfins", ear + [crest])])


def webbed():
    """Webbed hands, and a fin down the back of each forearm."""
    sheets = []
    for s in (1, -1):
        m = A((s, 1, 1))
        a = lambda t, y: (SH + D * (UP + FORE * t) + A((0, y, 0))) * m
        sheets.append(fan([a(0.10, -0.040), a(0.45, -0.036), a(0.80, -0.032)], [a(0.02, -0.075), a(0.42, -0.128), a(0.98, -0.092)], 5, thick=0.0030))
    return merge("webbed", [make_hands(True), fins("armfins", sheets)])


def backfin():
    return merge("backfin", [fins("dorsal", [fan([(0, -0.118, 1.400), (0, -0.122, 1.270), (0, -0.100, 1.130)], [(0, -0.235, 1.375), (0, -0.330, 1.215), (0, -0.160, 1.085)], 5, bite=0.05, thick=0.007)])])


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine, sc.cycles.device = "CYCLES", "CPU"
    obs = []
    for make, how, size in [(reef, "head", 1024), (shark, "head", 1024), (angler, "head", 1024), (octopus, "hair", 1024), (eel, "head", 1024), (puffer, "head", 1024), (webbed, "hands", 1024), (lambda: make_legs(True), "legs", 1024), (backfin, "hip", 256)]:
        o = make()
        if make not in (webbed, backfin) and how != "legs":
            v = verts(o.data)
            v[:, 2] -= DROP * smooth(1.44, 1.56, v[:, 2])
            o.data.vertices.foreach_set("co", v.ravel().astype(np.float32))
        if how == "legs":
            o.name = o.data.name = "bare_legs"
        weigh(o, how)
        obs.append((o, size))
        print(f"{o.name}: {len(o.data.polygons)} triangles", flush=True)
    for o, size in obs:
        for k, _ in obs:
            k.hide_render = k is not o
        bake(o, size // (4 if QUICK else 1))
    bones = skeleton()
    for o, _ in obs:
        o.hide_render = False
        o.parent = bones
        o.modifiers.new("bones", "ARMATURE").object = bones
    bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, "../game/data/fish.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=92, export_skins=True, export_animations=False, export_vertex_color="NONE", export_rest_position_armature=True)
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "fish.blend"), compress=True)


if __name__ == "__main__":
    main()
