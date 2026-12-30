"""The Skyborn, the bird folk of Sky Peak Island: eagle, hawk and owl heads, folded wings, taloned feet, and their king's crown, to go
with the clothes from people.py. After Jacob's own drawings (art/Sky Peak Island Hero Lineup.png).

    python3 birdfolk.py [--quick]      writes birds.blend and ../game/data/birds.glb
"""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import people
from fishfolk import eyes, neck, LO, HI

A = np.array


def feather(root, way, out, long_, wide, bend=0.0, n=7, segs=6, flat=0.16):
    """One feather: from `root` along `way`, lying flat against whatever's under `out`, its end curling by `bend`."""
    way, out = A(way, float), A(out, float)
    way /= np.linalg.norm(way)
    out -= way * (out @ way)
    out /= np.linalg.norm(out) + 1e-9
    side = np.cross(way, out)
    t = np.linspace(0, 1, n)
    line = A(root) + way * (long_ * t)[:, None] + out * (bend * long_ * t ** 2)[:, None]
    r = wide * (np.array([0.35, 0.8, 1.0, 1.0, 0.92, 0.66, 0.06]) if n == 7 else np.array([0.40, 0.95, 1.0, 0.75, 0.06]))
    v, f = [], []
    for i in range(n):
        for k in range(segs):
            w = 2 * math.pi * k / segs
            # (a ridge along the middle: the quill)
            v.append(line[i] + side * math.cos(w) * r[i] + out * math.sin(w) * r[i] * flat)
    for i in range(n - 1):
        for k in range(segs):
            q, m = i * segs + k, i * segs + (k + 1) % segs
            f += [(q, m, m + segs), (q, m + segs, q + segs)]
    v, f = np.array(v), np.array(f)
    c = line[n // 2]
    a, b, d = v[f[segs][0]], v[f[segs][1]], v[f[segs][2]]
    if np.cross(b - a, d - a) @ (a - line[1]) < 0:
        f = f[:, ::-1]
    return v, f, np.repeat(t, segs)


def coat_of(name, list_, mats, paint):
    """A lot of feathers as one thing: `paint(along, which)` is each point's shade."""
    v, t = pile([(a, b) for a, b, _ in list_])
    c = np.vstack([paint(s, k) for k, (_, _, s) in enumerate(list_)])
    return solid(name, v, t, 0, mats, lambda q: c)


def plumage(f, mid, count, seed, keep, long_=(0.030, 0.050), wide=0.0085, sweep=(0, -0.55, -0.8)):
    """Feathers laid over a head, front to back, each lying on the ones behind it."""
    rng, out = np.random.default_rng(seed), []
    for i in range(count):
        z = 1 - 2 * (i + 0.5) / count
        a = i * 2.39996
        d = A((math.cos(a) * math.sqrt(1 - z * z), math.sin(a) * math.sqrt(1 - z * z), z))
        p = A(mid) + d * (0.10, 0.10, 0.17)
        g = d
        for _ in range(9):
            e = 1e-3
            v = float(f(p.reshape(3, 1))[0])
            g = A([(float(f((p + np.eye(3)[k] * e).reshape(3, 1))[0]) - v) / e for k in range(3)])
            g /= np.linalg.norm(g) + 1e-9
            p = p - g * (v - 0.0012)
        if not keep(p):
            continue
        w = A(sweep, float) + rng.normal(size=3) * 0.10
        w = w - g * (w @ g)
        if np.linalg.norm(w) < 0.15:
            continue
        out.append(feather(p - w * 0.01, w, g, long_[0] + (long_[1] - long_[0]) * rng.random(), wide * (0.8 + 0.4 * rng.random()), 0.10, 5, 4, 0.24))
    return out


def beak(size, drop, wide=1.0, mats="beak", long_=1.0, deep=1.0):
    """Hooked: the upper half over the lower, a soft cere where it joins the face."""
    a = A((0, 0.066, 1.708))
    tip = a + A((0, 0.078 * long_, -0.008)) * size
    hook = tip + A((0, 0.012, -drop))
    def top(p):
        q = [np.abs(p[0]) / wide, p[1], p[2]]
        d = rod(q, a, (a + tip) / 2 + (0, 0, 0.006), 0.0275 * size * deep, 0.0225 * size * deep)
        d = join(d, rod(q, (a + tip) / 2 + (0, 0, 0.006), tip, 0.0225 * size * deep, 0.0145 * size * (1 + (deep - 1) * 0.5)), 0.008)
        d = join(d, rod(q, tip, hook, 0.0135 * size, 0.0022), 0.008)
        return cut(d, rod(q, a + (0, 0.02, -0.022 * size), tip + (0, -0.006, -0.017 * size), 0.012 * size), 0.003)
    def low(p):
        q = [np.abs(p[0]) / wide, p[1], p[2]]
        return rod(q, a + (0, -0.006, -0.026 * size), tip + (0, -0.014, -0.022 * size), 0.0165 * size, 0.0050)
    lo, hi = (-0.05, 0.02, 1.62), (0.05, 0.24, 1.78)
    dark = lambda q: (1.0 - 0.72 * smooth(tip[1] - 0.012, hook[1] + 0.004, q[1]))[:, None] * np.ones(3) * A((1.0, 1.0, 1.0))
    out = [clay("upper", top, lo, hi, 0.0014, 2600, mats, dark, 2), clay("lower", low, lo, hi, 0.0014, 900, mats, lambda q: np.full((q.shape[1], 3), 0.80), 2)]
    for s in (-1, 1):
        out.append(solid(f"nostril{s}", *cap(a + (s * 0.0205 * size * wide, 0.018, 0.013), 0.0032, (s, 0.2, 0.5), 1.5, 12, 4), 0, "claw"))
    return out


def raptor(name, tall, brow, crest, seed, face_mark, bill=None, scowl=1.0, ball_r=0.0165, tuft=None):
    """An eagle or a hawk."""
    at, look, r = A((0.0480, 0.0520, 1.7330)), (0.80, 1.0, 0.0), ball_r
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.012, 1.738), (0.0720, 0.0940, 0.0800 * tall))
        d = join(d, egg(q, (0, 0.044, 1.704), (0.0480, 0.0500, 0.0440)), 0.040)
        # the brow: heavy, low, and cross
        d = join(d, rod(q, (0, -0.022, 1.43), (0, -0.016, 1.67), 0.0700, 0.0660), 0.040)
        d = join(d, egg(q, (0, -0.018, 1.500), (0.1080, 0.1020, 0.0700)), 0.050)
        ball = np.sqrt(sum((q[i] - at[i]) ** 2 for i in range(3)))
        d = cut(d, ball - r * 0.99, 0.004)
        # (over the eye, not cut away with it)
        return join(d, rod(q, (0.014, 0.0920, 1.7415 - brow), (0.0760, 0.0300, 1.7700), 0.0125 * scowl, 0.0085 * scowl), 0.007)
    def bare(p):
        e = np.linalg.norm(A((abs(p[0]), p[1], p[2])) - at)
        return p[2] > 1.450 and e > 0.0235 and not (p[1] > 0.066 and abs(p[0]) < 0.034 and 1.655 < p[2] < 1.752)
    parts = [clay(name + "head", f, LO, HI, 0.0018, 9000, "down", face_mark, 3)] + beak(*(bill or (1.0, 0.030)))
    parts += eyes(at, r, look, (1.0, 1.0), iris=0.95)
    coat = plumage(f, (0, -0.015, 1.66), 640, seed, bare, wide=0.0108)
    parts.append(coat_of(name + "coat", coat, "down", lambda s, k: (0.80 + 0.32 * s)[:, None] * A((1.0, 1.0, 1.0)) * (0.92 + 0.16 * ((k * 37) % 10) / 10)))
    # the crest: long feathers swept back off the crown
    tops = []
    for k in range(crest):
        u = (k + 0.5) / crest * 2 - 1
        row = k % 3
        root = A((u * 0.050, -0.030 - row * 0.022 - 0.02 * abs(u), 1.806 - 0.030 * u * u - row * 0.010))
        tops.append(feather(root, (u * 0.35, -1.0, 0.42 - 0.35 * row), (u * 0.3, 0.3, 1.0), 0.100 + 0.035 * ((k * 7) % 5) / 5, 0.0105, -0.10))
    if tops: parts.append(coat_of(name + "crest", tops, "quill", lambda s, k: (1.35 - 0.55 * s)[:, None] * np.ones(3)))
    parts.append(ruff_(name))
    return merge(name, parts)


def ruff_(name, wide=1.0):
    """Long feathers from the neck out over the collar."""
    out = []
    for row, (z, r, n, l) in enumerate([(1.505, 0.100, 26, 0.095), (1.530, 0.094, 24, 0.085), (1.556, 0.086, 22, 0.070)]):
        for k in range(n):
            a = (k + 0.5 * (row % 2)) / n * 2 * math.pi
            d = A((math.cos(a), math.sin(a), 0))
            out.append(feather(A((0, -0.018, z)) + d * (r * wide, r * 0.95, 0), d * 0.80 - (0, 0, 1), d + (0, 0, 0.6), l, 0.0150, 0.12, 5, 5, 0.25))
    return coat_of(name + "ruff", out, "down", lambda s, k: (0.90 + 0.22 * s)[:, None] * np.ones(3) * (0.93 + 0.14 * ((k * 37) % 10) / 10))


def falcon():
    """Slate-backed, white-cheeked, a black stripe down from each eye."""
    def paint(q):
        c = np.ones((q.shape[1], 3))
        x = np.abs(q[0])
        cheek = smooth(1.722, 1.700, q[2]) * smooth(-0.045, -0.015, q[1])
        stripe = np.exp(-((q[1] - 0.030 - 0.25 * (q[2] - 1.70)) / 0.012) ** 2) * smooth(1.655, 1.675, q[2]) * smooth(0.03, 0.05, x)
        c = c * (1 - cheek[:, None]) + A((1.9, 1.85, 1.75)) * cheek[:, None]
        return c * (1 - 0.85 * stripe[:, None])
    return raptor("falcon", 0.96, 0.002, 0, 11, paint, (0.80, 0.026), 0.8, 0.0185)


def raven():
    """Black all over, with a long straight dagger of a beak and a shaggy throat."""
    return raptor("raven", 0.98, 0.003, 6, 13, None, (0.98, 0.012, 0.9, "claw", 1.45, 1.05), 0.7, 0.0130)


def macaw():
    """Bright, bare-cheeked, with a beak like a nutcracker."""
    def paint(q):
        x = np.abs(q[0])
        cheek = np.exp(-((q[1] - 0.045) / 0.030) ** 2 - ((q[2] - 1.712) / 0.026) ** 2) * smooth(0.02, 0.04, x)
        lines = 1 - 0.45 * (np.sin(q[2] * 1500) > 0.75)
        return np.ones((q.shape[1], 3)) * (1 - cheek[:, None]) + (A((2.4, 2.5, 2.6)) * cheek[:, None]) * lines[:, None]
    return raptor("macaw", 1.05, -0.004, 0, 17, paint, (1.22, 0.052, 1.05, "claw", 0.72, 1.35), 0.35, 0.0135)


def eagle():
    return raptor("eagle", 1.0, 0.0, 15, 3, None)


def hawk():
    # (a pale throat, a dark stripe through the eye)
    def paint(q):
        c = np.ones((q.shape[1], 3))
        throat = smooth(1.700, 1.660, q[2]) * smooth(-0.01, 0.03, q[1])
        stripe = np.exp(-((q[2] - 1.728) / 0.012) ** 2) * smooth(0.06, 0.02, q[1])
        c = c * (1 - throat[:, None]) + A((1.6, 1.6, 1.5)) * throat[:, None]
        return c * (1 - 0.55 * stripe[:, None])
    return raptor("hawk", 0.92, 0.004, 9, 5, paint)


def hornowl():
    return owl("hornowl", True)


def owl(name="owl", horns=False):
    """Round-headed, with a dish of short feathers about each great eye."""
    at, look, r = A((0.0440, 0.0660, 1.7340)), (0.26, 1.0, 0.0), 0.0262
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.010, 1.736), (0.1010, 0.0940, 0.0930))
        d = join(d, rod(q, (0, -0.022, 1.43), (0, -0.016, 1.67), 0.0740, 0.0780), 0.050)
        d = join(d, egg(q, (0, -0.018, 1.505), (0.1120, 0.1060, 0.0750)), 0.050)
        d = cut(d, egg(q, (0.0450, 0.112, 1.7330), (0.0480, 0.0420, 0.0520)), 0.014)
        d = join(d, rod(q, (0, 0.060, 1.795), (0, 0.074, 1.712), 0.0100, 0.0120), 0.014)
        ball = np.sqrt(sum((q[i] - at[i]) ** 2 for i in range(3)))
        return cut(d, ball - r * 0.99, 0.004)
    bare = lambda p: p[2] > 1.450 and not (p[1] > 0.040 and p[2] > 1.678)
    parts = [clay("owlhead", f, (-0.125, -0.14, 1.43), (0.125, 0.14, 1.86), 0.0018, 10000, "down", None, 3)] + beak(0.62, 0.020, 0.85)
    parts += eyes(at, r, look, (1.0, 1.0), iris=1.10)
    coat = plumage(f, (0, -0.012, 1.66), 620, 7, bare, (0.028, 0.044), 0.0118)
    bars = lambda s, k: (np.where((s * 3.2) % 1.0 < 0.5, 0.62, 1.12) * (0.94 + 0.12 * ((k * 31) % 10) / 10))[:, None] * A((1.0, 0.93, 0.84))
    parts.append(coat_of("owlcoat", coat, "down", bars))
    # the dishes: rays out from each eye, and a dark rim
    rays, rim = [], []
    for s in (-1, 1):
        c = A((s * 0.0450, 0.0800, 1.7330))
        for k in range(30):
            a = k / 30 * 2 * math.pi
            d = A((math.cos(a), 0.0, math.sin(a)))
            if d[0] * s < -0.70:
                continue
            rays.append(feather(c + d * 0.026 - (0, 0.006, 0), d + (0, -0.10, 0), (0, 1.0, 0), 0.026, 0.0052, 0.12, 7, 5, 0.25))
            e = c + d * 0.047 + (0, -0.012 - 0.018 * abs(d[0] * s > 0.3) * abs(d[0]), 0)
            rim.append(feather(e, d + (0, -0.9, 0), (d[0], 0.8, d[2]), 0.022, 0.0072, 0.05, 7, 5, 0.3))
    parts.append(coat_of("dishes", rays, "down", lambda s, k: (1.30 - 0.22 * s)[:, None] * np.ones(3)))
    parts.append(coat_of("rims", rim, "quill", lambda s, k: np.full((len(s), 3), 0.72)))
    if horns:
        # ears of feathers, and a pale bib
        t = []
        for s in (-1, 1):
            for k in range(9):
                u = k / 8 - 0.5
                t.append(feather(A((s * (0.058 + 0.016 * u), 0.030 - 0.030 * abs(u) * 2, 1.808)), (s * (0.42 + 0.5 * u), -0.10 + 0.25 * u, 1.0), (s * 0.3, 1.0, 0.2), 0.090 - 0.035 * abs(u) * 2, 0.0110, -0.12))
        parts.append(coat_of("tufts", t, "quill", lambda s, k: (1.25 - 0.75 * s)[:, None] * np.ones(3)))
    parts.append(ruff_(name, 1.05))
    return merge(name, parts)


def wings():
    """Folded, hanging from the shoulders like a cloak: three rows of feathers a side."""
    rows = []
    for s in (-1, 1):
        for row, (n, z0, short, long_, wide, back) in enumerate([(13, 1.400, 0.52, 0.86, 0.034, 0.000), (12, 1.415, 0.34, 0.52, 0.032, -0.016), (12, 1.430, 0.17, 0.27, 0.028, -0.030)]):
            for k in range(n):
                u = k / (n - 1)
                a = 0.10 + 1.12 * u
                # from beside the backbone, round the shoulder blade, to the outside of the arm
                root = A((s * (0.035 + 0.215 * math.sin(a * 0.98)), -0.165 + 0.105 * (1 - math.cos(a)) + back, z0 - 0.085 * u ** 2))
                way = A((s * (0.02 + 0.17 * u), -0.13 - 0.05 * (1 - u) - 0.02 * row, -1.0))
                out_ = A((s * (0.15 + 0.75 * u), -1.0 + 0.45 * u, 0.0))
                l = short + (long_ - short) * smooth(0.0, 0.85, u) * (1.0 - 0.10 * smooth(0.9, 1.0, u))
                rows.append((feather(root, way, out_, l, wide * (0.95 + 0.25 * u), -0.10 + 0.05 * row, 7, 7, 0.13), row))
        # the leading edge: a roll of small feathers over the shoulder
        for k in range(16):
            u = k / 15
            a = 0.05 + 1.25 * u
            root = A((s * (0.03 + 0.225 * math.sin(a * 0.98)), -0.175 + 0.120 * (1 - math.cos(a)), 1.455 - 0.080 * u ** 2))
            rows.append((feather(root, (s * 0.5 * (1 - u), -0.35, -0.8), (s * u, -1.0, 0.5), 0.105, 0.021, -0.18, 7, 6, 0.30), 3))
    paint = [lambda s: 0.62 + 0.42 * (1 - s) - 0.20 * smooth(0.75, 0.95, s), lambda s: 1.18 - 0.42 * s, lambda s: 1.62 - 0.52 * s, lambda s: 2.05 - 0.5 * s]
    v, t = pile([(a, b) for (a, b, _), _ in rows])
    c = np.vstack([np.repeat((paint[row](s) * (0.93 + 0.14 * ((k * 29) % 10) / 10))[:, None], 3, 1) for k, ((_, _, s), row) in enumerate(rows)])
    return merge("wings", [solid("feathers", v, t, 0, "quill", lambda q: c)])


def talons():
    """Bare shanks in rings of horn, three toes before and one behind, each with its claw."""
    def feet():
        ank = A((0.090, -0.020, 0.085))
        toes = [((0.040, 0.105, 0.022), 0.0150), ((0.100, 0.150, 0.022), 0.0165), ((0.165, 0.100, 0.022), 0.0150), ((0.092, -0.110, 0.022), 0.0140)]
        def f(p):
            q = mirror(p)
            d = rod(q, KNEE - (0, 0, 0.02), (0.090, -0.012, 0.16), 0.048, 0.0265)
            d = join(d, rod(q, (0.090, -0.012, 0.16), ank, 0.0265, 0.0300), 0.02)
            for e, w in toes:
                m = (ank + A(e)) / 2 + (0, 0, 0.018)
                d = join(d, join(rod(q, ank - (0, 0, 0.02), m, w * 1.45, w * 1.15), rod(q, m, e, w * 1.15, w * 0.9), 0.008), 0.014)
                # pads under the joints
                d = join(d, egg(q, m - (0, 0, 0.012), (w * 1.3, w * 1.3, w * 0.8)), 0.006)
            ring = np.sin(q[2] * 330) * smooth(0.10, 0.14, q[2]) * smooth(0.44, 0.38, q[2])
            d = d - 0.0014 * ring
            return np.maximum(np.maximum(d, p[2] - 0.47), 0.003 - p[2])
        out = [clay("shank", f, (-0.20, -0.15, 0.0), (0.20, 0.19, 0.48), 0.0028, 8000, "talon", lambda q: (0.78 + 0.30 * smooth(0.0, 0.10, q[2]))[:, None] * np.ones(3), 2)]
        nails = []
        for s in (-1, 1):
            for e, w in toes:
                m = A((s, 1, 1))
                d = A(e) - ank; d[2] = 0; d /= np.linalg.norm(d)
                e = A(e)
                nails.append(tube([(e - d * 0.004) * m, (e + d * 0.020 + (0, 0, 0.007)) * m, (e + d * 0.038 + (0, 0, 0.000)) * m, (e + d * 0.048 - (0, 0, 0.018)) * m], [w * 0.80, w * 0.70, w * 0.42, 0.0010], 8))
        out.append(solid("nails", *pile(nails), 0, "claw"))
        # a ruff of down where the shanks go into the breeches
        ruff = []
        for s in (-1, 1):
            for k in range(22):
                a = k / 22 * 2 * math.pi
                d = A((math.cos(a), math.sin(a), 0))
                ruff.append(feather(A((s * 0.090, -0.002, 0.425 + 0.012 * (k % 2))) + d * 0.046, d * 0.35 - (0, 0, 1), d, 0.085, 0.013, 0.05, 7, 5, 0.3))
        out.append(coat_of("ruff", ruff, "down", lambda s, k: (0.85 + 0.25 * s)[:, None] * np.ones(3)))
        return out
    return make_legs(True, feet)


def gloves():
    o = make_hands(False)
    o.data.materials.clear()
    o.data.materials.append(material("leather"))
    o.name = o.data.name = "gloves"
    return o


def scarf():
    """Wound twice about the neck, its ends down the back."""
    n, parts = 73, []
    for k, (z, r_, w) in enumerate([(1.500, 0.118, 0.026), (1.528, 0.108, 0.023)]):
        t = np.linspace(0, 2 * math.pi, n)
        parts.append(tube(np.c_[np.sin(t) * r_ * 1.05, np.cos(t) * r_ - 0.018, z + 0.010 * np.sin(t * 2 + k * 2) - 0.012 * np.cos(t)], w * (1 + 0.10 * np.sin(t * 9 + k)), 12, 0.75, ends=False))
    for s, l in ((-0.03, 0.34), (0.035, 0.26)):
        u = np.linspace(0, 1, 12)
        parts.append(tube(np.c_[s + 0.03 * u * np.sign(s), -0.145 - 0.10 * np.sin(u * 2.0), 1.50 - l * u], 0.040 * (0.8 + 0.35 * u) * np.where(u > 0.97, 0.7, 1.0), 10, 0.18, side=(0, 1, 0)))
    v, t = pile(parts)
    return merge("scarf", [solid("cloth", v, t, 0, "trim", lambda q: (0.92 + 0.12 * noise(q, 0.02, 71))[:, None] * np.ones(3))])


def goggles():
    """Brass-rimmed, pushed up on the brow."""
    parts, glass = [], []
    for s in (-1, 1):
        c, o = A((s * 0.036, 0.066, 1.800)), A((s * 0.35, 1.0, 0.55)); o /= np.linalg.norm(o)
        parts.append(tube([c - o * 0.010, c + o * 0.004, c + o * 0.011, c + o * 0.012, c + o * 0.006], [0.029, 0.030, 0.029, 0.023, 0.022], 22, ends=False))
        glass.append(cap(c - o * 0.030, 0.0375, o, 0.66, 22, 4))
    n = 40
    t = np.linspace(0.62, 2 * math.pi - 0.62, n)
    strap = tube(np.c_[np.sin(t) * 0.092, np.cos(t) * 0.100 - 0.012, 1.795 - 0.004 * np.cos(t)], np.full(n, 0.0095), 8, 0.4, side=(0, 0, 1))
    return merge("goggles", [solid("rims", *pile(parts), 0, "gold"), solid("panes", *pile(glass), 0, "fisheye"), solid("strap", *strap, 0, "leather")])


def quiver():
    """Arrows on the back, fletched with somebody's own feathers, and a bow over them."""
    a, d = A((0.115, -0.205, 1.02)), A((0.16, -0.05, 1.0)); d /= np.linalg.norm(d)
    case = tube([a, a + d * 0.01, a + d * 0.20, a + d * 0.40, a + d * 0.42, a + d * 0.415], [0.030, 0.046, 0.050, 0.055, 0.058, 0.046], 18)
    bands = pile([tube([a + d * h, a + d * (h + 0.018)], [0.056, 0.056], 18, ends=False) for h in (0.06, 0.33)])
    shafts, vanes = [], []
    rng = np.random.default_rng(2)
    for k in range(9):
        p = a + d * 0.30 + A((*(rng.random(2) - 0.5) * 0.065, 0)); w = d + (rng.random(3) - 0.5) * 0.14; w /= np.linalg.norm(w)
        e = p + w * (0.25 + 0.05 * rng.random())
        shafts.append(tube([p, e], [0.0035, 0.0035], 6))
        for j in range(3):
            o = np.cross(w, (math.cos(j * 2.1), math.sin(j * 2.1), 0.3)); o /= np.linalg.norm(o)
            vanes.append(feather(e - w * 0.075 + o * 0.008, w, np.cross(w, o), 0.070, 0.0095, 0.0, 5, 4, 0.12)[:2])
    t = np.linspace(-1, 1, 25)
    bow = np.c_[-0.10 - 0.17 * (1 - t ** 2) + 0.05 * np.abs(t) ** 6, np.full(25, -0.235), 1.12 + 0.52 * t]
    shafts.append(tube(bow, 0.0135 - 0.008 * np.abs(t) ** 2, 9))
    grip = tube(bow[10:15], np.full(5, 0.018), 10)
    string = tube([bow[0], bow[-1]], [0.0018, 0.0018], 5)
    return merge("quiver", [solid("case", *case, 0, "leather"), solid("bands", *bands, 0, "gold"), solid("wood", *pile(shafts), 0, "boots"), solid("vanes", *pile(vanes), 0, "quill"), solid("grip", *pile([grip, string]), 0, "shirt")])


def spear():
    """Slung across the back, a pennon under its head."""
    a, d = A((0.27, -0.245, 0.34)), A((-0.24, 0.0, 1.0)); d /= np.linalg.norm(d)
    shaft = tube([a, a + d * 1.75], [0.0140, 0.0140], 10)
    head = feather(a + d * 1.75, d, (0, 1, 0), 0.30, 0.036, 0.0, 7, 8, 0.28)[:2]
    fit = pile([tube([a + d * h, a + d * (h + g)], [r, r], 12) for h, g, r in ((-0.03, 0.05, 0.019), (1.70, 0.07, 0.021), (0.85, 0.16, 0.0175))])
    u = np.linspace(0, 1, 9)
    o = a + d * 1.66
    flag = tube(np.c_[o[0] + 0.02 + 0.15 * u, o[1] - 0.03 * np.sin(u * 5), o[2] - 0.05 - 0.13 * u], 0.055 * (1 - 0.85 * u), 8, 0.07, side=(0, 1, 0))
    return merge("spear", [solid("haft", *shaft, 0, "boots"), solid("blade", *head, 0, "steel"), solid("fittings", *fit, 0, "gold"), solid("pennon", *flag, 0, "trim")])


def satchel():
    """A bag at the hip, its strap across the chest, a rolled chart and a lantern on it."""
    n = 60
    t = np.linspace(0, 2 * math.pi, n)
    # over the left shoulder, down to the right hip
    p = np.c_[0.205 * np.cos(t), 0.165 * np.sin(t) - 0.004, 1.20 - 0.255 * np.cos(t)]
    strap = tube(p, np.full(n, 0.0200), 8, 0.28, side=(0.75, 0, 0.6), ends=False)
    def bag(q):
        b = np.maximum(np.maximum(np.abs(q[0] - 0.225) - 0.040, np.abs(q[1] - 0.005) - 0.085), np.abs(q[2] - 0.905) - 0.070) - 0.020
        flap = np.maximum(np.maximum(np.abs(q[0] - 0.262) - 0.026, np.abs(q[1] - 0.005) - 0.092), np.abs(q[2] - 0.945) - 0.045) - 0.012
        return join(b, flap, 0.004)
    parts = [solid("strap", *strap, 0, "leather"), clay("bag", bag, (0.14, -0.13, 0.79), (0.33, 0.14, 1.03), 0.004, 2600, "leather", None, 2)]
    parts.append(solid("buckle", *tube([(0.300, 0.005, 0.905), (0.310, 0.005, 0.905)], [0.015, 0.013], 10), 0, "gold"))
    parts.append(solid("chart", *tube([(0.205, -0.13, 1.010), (0.205, 0.15, 1.010)], [0.021, 0.021], 14), 0, "shirt"))
    return merge("satchel", parts)


def crown():
    """Gold, its points feathers."""
    parts, n = [], 64
    c = A((0, -0.022, 1.800))
    ring = lambda z, k: np.c_[np.cos(np.linspace(0, 2 * math.pi, n + 1)) * 0.0700 * k, np.sin(np.linspace(0, 2 * math.pi, n + 1)) * 0.0830 * k, np.full(n + 1, z)] + c
    for z, k, w in ((0.0, 1.0, 0.0048), (0.020, 1.03, 0.0038)):
        parts.append(tube(ring(z, k), np.full(n + 1, w), 8, ends=False))
    band = [ring(0.0, 1.0), ring(0.020, 1.03)]
    v = np.vstack(band); m = n + 1
    parts.append((v, np.array([t for i in range(n) for t in ((i, i + 1, m + i + 1), (i, m + i + 1, m + i))])))
    for k in range(9):
        a = math.pi / 2 + (k - 4) / 9 * 2 * math.pi
        d = A((math.cos(a), math.sin(a), 0))
        big = 1.0 - 0.09 * abs(k - 4)
        root = c + d * (0.0725, 0.0855, 0) + (0, 0, 0.016)
        parts.append(feather(root, d * 0.22 + (0, 0, 1), d, 0.095 * big, 0.0135, 0.10, 7, 8, 0.30)[:2])
        parts.append(tube([root + d * 0.006 - (0, 0, 0.012), root + d * 0.008 - (0, 0, 0.004), root + d * 0.006 + (0, 0, 0.004)], [0.002, 0.0062, 0.002], 8))
    return merge("crown", [solid("gilt", *pile(parts), 0, "gold")])


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine, sc.cycles.device = "CYCLES", "CPU"
    obs = []
    for make, how, size in [(eagle, "head", 512), (hawk, "head", 512), (owl, "head", 512), (falcon, "head", 512), (raven, "head", 512), (macaw, "head", 512), (hornowl, "head", 512), (scarf, "hip", 256), (goggles, "hat", 256), (quiver, "hip", 256), (spear, "hip", 256), (satchel, "hip", 512), (wings, "hip", 512), (talons, "legs", 512), (gloves, "hands", 256), (crown, "hat", 256)]:
        o = make()
        if how in ("head", "hat"):
            v = verts(o.data)
            v[:, 2] -= DROP * smooth(1.44, 1.56, v[:, 2])
            o.data.vertices.foreach_set("co", v.ravel().astype(np.float32))
        if how == "legs":
            o.name = o.data.name = "talons"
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
    bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, "../game/data/birds.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=92, export_skins=True, export_animations=False, export_vertex_color="NONE", export_rest_position_armature=True)
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "birds.blend"), compress=True)


if __name__ == "__main__":
    main()
