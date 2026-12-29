"""Driftwood's own pirate ships, for the shipyard: three hulls to build on, and the figures for their bows. All our own designs.

    python3 ship.py            writes ../game/data/ship_{sloop,brig,galleon}[_low].glb, figures[_low].glb, and what's solid
                               aboard each (ship_*.txt); also ships.blend to look at
    python3 ship.py sloop      just the one

Bow to +y, the water at z = 0, metres. Colours, the sails' cloth and the flag are put on by the game (src/ship.rs), by the
materials' names: hull, stripe, trim, deck, panel, mast, rope, iron, gilt, pane, lamp, sail, sail_main, flag, figure.
"""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import people

A = np.array
KINDS = {
    #         long  half  deck  quarter fore draft rail guns  masts: (where along, how tall, square sails)
    "sloop":   dict(L=17.0, B=2.45, deck=1.35, quarter=0.75, fore=0.0, draft=1.5, rail=0.85, guns=4, masts=[(0.56, 15.5, 1)]),
    "brig":    dict(L=25.0, B=3.45, deck=1.95, quarter=1.55, fore=0.95, draft=2.3, rail=0.95, guns=5, masts=[(0.70, 19.0, 3), (0.40, 22.0, 3)]),
    "galleon": dict(L=35.0, B=4.90, deck=2.70, quarter=2.30, fore=1.70, draft=3.2, rail=1.05, guns=8, masts=[(0.745, 25.0, 3), (0.475, 29.0, 3), (0.20, 21.0, 2)]),
}
for n, c, r, m in [("hull", (0.20, 0.10, 0.05), 0.62, 0), ("stripe", (0.50, 0.32, 0.12), 0.6, 0), ("trim", (0.30, 0.17, 0.08), 0.55, 0), ("deck", (0.42, 0.29, 0.17), 0.75, 0), ("panel", (0.25, 0.13, 0.07), 0.6, 0),
                   ("mast", (0.30, 0.18, 0.10), 0.6, 0), ("rope", (0.16, 0.12, 0.08), 0.95, 0), ("iron", (0.03, 0.03, 0.035), 0.45, 0.8), ("gilt", (0.80, 0.52, 0.17), 0.32, 1.0), ("pane", (0.9, 0.62, 0.28), 0.2, 0),
                   ("lamp", (1.0, 0.72, 0.36), 0.3, 0), ("sail", (0.80, 0.76, 0.66), 0.9, 0), ("sail_main", (0.80, 0.76, 0.66), 0.9, 0), ("flag", (0.05, 0.05, 0.06), 0.9, 0), ("figure", (0.70, 0.45, 0.15), 0.42, 0)]:
    LOOKS[n] = (c, r, m, None)


def box(c, size, turn=None):
    c, h = A(c, float), A(size, float) / 2
    v = A([(x, y, z) for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], float) * h
    if turn is not None:
        v = v @ A(turn, float).T
    t = [(0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1), (2, 3, 7), (2, 7, 6), (0, 2, 6), (0, 6, 4), (1, 5, 7), (1, 7, 3)]
    return v + c, np.array(t)


from scipy.spatial import ConvexHull
FINE = True                                                        # (the laptop's copies go without the small things)
_corner = np.array([(x, y, z) for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], float)
_worn = np.concatenate([_corner - 0.2 * _corner * (1 - np.eye(3)[i]) for i in range(3)])
_faces = None


def worn(c, size, turn=None):
    """A box with its edges taken off, as anything on a ship has."""
    global _faces
    if _faces is None:
        h = ConvexHull(_worn)
        n = np.cross(_worn[h.simplices[:, 1]] - _worn[h.simplices[:, 0]], _worn[h.simplices[:, 2]] - _worn[h.simplices[:, 0]])
        _faces = np.where(((n * h.equations[:, :3]).sum(1) > 0)[:, None], h.simplices, h.simplices[:, ::-1])
    half = A(size, float) / 2
    e = min(0.014, half.min() * 0.45)
    v = np.concatenate([_corner * (half - e * (1 - np.eye(3)[i])) for i in range(3)])
    if turn is not None:
        v = v @ A(turn, float).T
    return v + A(c, float), _faces


def prism(line, thick, at=(0, 0, 0), turn=None):
    """A flat shape (a convex line of x, z) given thickness along y."""
    line = np.array(line, float)
    n = len(line)
    if np.sum(line[:, 0] * np.roll(line[:, 1], -1) - np.roll(line[:, 0], -1) * line[:, 1]) < 0:
        line = line[::-1]
    v = np.concatenate([np.c_[line[:, 0], np.full(n, -thick / 2), line[:, 1]], np.c_[line[:, 0], np.full(n, thick / 2), line[:, 1]]])
    t = [(0, i, i + 1) for i in range(1, n - 1)] + [(n, n + i + 1, n + i) for i in range(1, n - 1)]
    for i in range(n):
        j = (i + 1) % n
        t += [(i, n + j, j), (i, n + i, n + j)]
    if turn is not None:
        v = v @ A(turn, float).T
    return v + A(at, float), np.array(t)


def arched(w, h, rise, n=9):
    """The outline of a window with a round top: `h` from sill to crown."""
    a = np.linspace(0, math.pi, n)
    return [(-w / 2, -h / 2), (w / 2, -h / 2)] + [(w / 2 * math.cos(q), h / 2 - rise + rise * math.sin(q)) for q in a]


def blade(lo, hi, thick):
    """A board between a lower line and an upper one, `thick` across x (one number for each step along)."""
    lo, hi, t = np.array(lo, float), np.array(hi, float), np.array(thick, float) / 2
    side = lambda s: np.stack([lo + np.c_[t * s, t * 0, t * 0], hi + np.c_[t * s * 0.8, t * 0, t * 0]], 1)
    a, b = side(1), side(-1)
    ring = np.stack([a[:, 0], a[:, 1], b[:, 1], b[:, 0], a[:, 0]], 1)
    v, f = sheet(ring)
    # outward, whichever way the lines ran
    n = np.cross(v[f[0][1]] - v[f[0][0]], v[f[0][2]] - v[f[0][0]])
    return v, f if n[0] > 0 else f[:, ::-1]


def bead(c, r):
    """A small carved boss: `r` its size each way."""
    c, r = A(c, float), A(r, float)
    a, b = np.meshgrid(np.linspace(0, 2 * math.pi, 9), np.linspace(-math.pi / 2, math.pi / 2, 6), indexing="ij")
    return sheet(np.stack([np.cos(a) * np.cos(b), np.sin(a) * np.cos(b), np.sin(b)], 2) * r + c)


def slack(a, b, drop, r=0.012, n=9):
    """A rope hanging between two places."""
    a, b, t = A(a, float), A(b, float), np.linspace(0, 1, n)
    return tube(a + (b - a) * t[:, None] - np.c_[t * 0, t * 0, 4 * drop * t * (1 - t)], [r] * n, 4)


def coil(c, r=0.17, turns=4, thick=0.022):
    a = np.linspace(0, turns * 2 * math.pi, turns * 12)
    k = a / a[-1]
    return tube(np.c_[c[0] + np.cos(a) * r * (1 - 0.25 * k), c[1] + np.sin(a) * r * (1 - 0.25 * k), c[2] + 0.02 + k * thick * 1.8 * turns * 0.6], [thick] * len(a), 5)


def about(axis, a):
    c, s = math.cos(a), math.sin(a)
    return {"x": [[1, 0, 0], [0, c, -s], [0, s, c]], "y": [[c, 0, s], [0, 1, 0], [-s, 0, c]], "z": [[c, -s, 0], [s, c, 0], [0, 0, 1]]}[axis]


def sheet(g, flip=False):
    """Triangles of a grid of points (n, m, 3)."""
    n, m = g.shape[:2]
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel()
    t = np.concatenate([np.c_[a, b, c], np.c_[a, c, d]])
    return g.reshape(-1, 3), t[:, ::-1] if flip else t


def slab(g, thick):
    """A sheet with a top and an underside, closed round its edge."""
    n, m = g.shape[:2]
    lo = g - A((0, 0, thick))
    v = np.concatenate([g.reshape(-1, 3), lo.reshape(-1, 3)])
    top = sheet(g)[1]
    nz = np.cross(v[top[0][1]] - v[top[0][0]], v[top[0][2]] - v[top[0][0]])[2]
    top = top if nz > 0 else top[:, ::-1]
    i = np.arange(n * m).reshape(n, m)
    edge = list(i[0]) + list(i[1:, -1]) + list(i[-1, -2::-1]) + list(i[-2:0:-1, 0])
    k = n * m
    t = [top, top[:, ::-1] + k]
    mid = g.reshape(-1, 3)[edge].mean(0)
    for a, b in zip(edge, edge[1:] + edge[:1]):
        q = np.array([(a, b, b + k), (a, b + k, a + k)])
        nn = np.cross(v[b] - v[a], v[b + k] - v[a])
        t.append(q if nn @ (v[a] - mid) > 0 else q[:, ::-1])
    return v, np.concatenate(t)


OPEN = 0.52                                                         # how tall the open rail round the raised ends is


class Hull:
    def stair(self, t, up):
        """How far off the middle a stair to a raised deck stands: clear of her side, which leans in the higher it goes."""
        z = float(self.main(t))
        return min(float(self.at(t, z)) - 0.10, float(self.at(t, z + up + 1.3)) - 0.22) - 0.425 - 0.08

    def __init__(self, k, low):
        self.__dict__.update(k)
        self.low = low
        self.tq, self.tf = (0.30, 0.80) if self.fore else (0.30, 2.0)
        self.gate = 0.5 * 1.35 / self.L                          # half the way in through the rail, amidships
        self.tg = 0.545 if self.L > 20 else 0.44

    def y(self, t):
        return (t - 0.5) * self.L

    def sheer(self, t):
        return self.L * 0.030 * np.abs((t - 0.42) / 0.58) ** 2.1

    def half(self, t):
        t = np.asarray(t, float)
        aft = 0.70 + 0.30 * np.sin(np.clip(t / 0.42, 0, 1) * math.pi / 2)
        bow = np.maximum(1 - np.clip((t - 0.42) / 0.58, 0, 1) ** 2.7, 0) ** 0.72
        return self.B * np.where(t < 0.42, aft, bow)

    def main(self, t):
        return self.deck + self.sheer(t) * 0.75

    def floor(self, t):
        """How high the deck you stand on is."""
        return self.main(t) + self.quarter * (np.asarray(t) < self.tq) + self.fore * (np.asarray(t) > self.tf)

    def rim(self, t, gate=True):
        t = np.asarray(t, float)
        z = self.main(t) + self.rail + self.quarter * smooth(self.tq + 0.030, self.tq - 0.004, t) + (self.fore * smooth(self.tf - 0.030, self.tf + 0.004, t) if self.fore else 0)
        if gate:
            z = np.where(np.abs(t - self.tg) < self.gate, self.main(t) + 0.03, z)
        return z

    def wall(self, t, gate=True):
        """How high her planked side goes: lower than what you'd fall over, round the raised ends, where an open rail stands on it."""
        up = smooth(self.tq + 0.030, self.tq - 0.004, t) + (smooth(self.tf - 0.030, self.tf + 0.004, t) if self.fore else 0)
        return self.rim(t, gate) - OPEN * up

    def keel(self, t):
        t = np.asarray(t, float)
        return -self.draft * (1 - 0.18 * np.clip((0.10 - t) / 0.10, 0, 1) ** 2) + (self.draft + self.deck * 0.9) * np.clip((t - 0.80) / 0.20, 0, 1) ** 2.4

    def width(self, t, s):
        """Half how wide the hull is at `s` of the way up from keel to where the rail would be."""
        e = 0.42 + 0.75 * np.clip(np.abs(np.asarray(t) - 0.42) / 0.58, 0, 1) ** 1.6
        full = np.sin(np.clip(s / 0.62, 0, 1) ** e * math.pi / 2)
        return self.half(t) * (full - 0.075 * np.clip((s - 0.62) / 0.38, 0, 2) ** 1.3)

    def at(self, t, z):
        k, r = self.keel(t), self.main(t) + self.rail
        return self.width(t, np.clip((z - k) / np.maximum(r - k, 1e-3), 0, 1.35))

    def up(self, t, s):
        """How high `s` of the way up her side is: her planks sweep in one line from end to end up to the main deck (0.8), and
        the raised ends are built on top of that."""
        k, base, r = self.keel(t), self.main(t) + 0.12, self.wall(t, False)
        return np.where(np.asarray(s) < 0.8, k + (base - k) * np.minimum(s, 0.8) / 0.8, base + (r - base) * np.clip((np.asarray(s) - 0.8) / 0.2, 0, 1))

    def rake(self, t, z):
        """The stem leans out, and the stern back, the higher up."""
        return np.asarray(t) ** 7 * np.maximum(z + self.draft, 0) * 0.30 - np.clip((0.06 - np.asarray(t)) / 0.06, 0, 1) * np.maximum(z - self.deck * 0.3, 0) * 0.16

    def point(self, t, z, out=0.0, side=1):
        return A((side * (self.at(t, z) + out), self.y(t) + self.rake(t, z), z))


def build(kind, low):
    global FINE
    FINE = not low
    k = Hull(KINDS[kind], low)
    L, B = k.L, k.B
    parts = {}
    def put(mat, *shapes):
        parts.setdefault(mat, []).extend(shapes)
    walk = []                                                      # what's solid: (points, triangles)
    seg = 6 if low else 10

    # ---- the shell: outside, inside, and the rim between
    g0, g1 = k.tg - k.gate, k.tg + k.gate
    ts = np.unique(np.concatenate([np.linspace(0, 1, 34 if low else 96), [g0 - 1e-4, g0 + 1e-4, g1 - 1e-4, g1 + 1e-4, k.tq, k.tq + 0.03]]))
    ts = ts[ts < 0.9985]
    ts = np.append(ts, 0.9995)
    bands = [(0.0, 0.625, "hull", 9 if low else 22), (0.625, 0.76, "stripe", 2 if low else 4), (0.76, 1.0, "hull", 4 if low else 9)]
    def shell(ss, inset, side):
        T, S = np.meshgrid(ts, ss, indexing="ij")
        z = np.minimum(k.up(T, S), k.wall(T))
        x = k.at(T, z)
        x = np.maximum(x - inset, 0.012)
        return np.stack([side * x, k.y(T) + k.rake(T, z) - inset * 0.6 * (T > 0.93) + inset * (T < 0.02), z], 2)
    for side in (1, -1):
        for a, b, mat, n in bands:
            put(mat, sheet(shell(np.linspace(a, b, n + 1), 0, side), side > 0))
        inner = shell(np.linspace(0.70, 1.0, 5 if low else 9), 0.13, side)
        put("panel", sheet(inner, side < 0))
        o, i = shell(A([1.0]), 0, side)[:, 0], shell(A([1.0]), 0.13, side)[:, 0]
        put("trim", sheet(np.stack([o, i], 1), side < 0))
        # the cap rail, and wales along her side
        for lo, hi in ((0, g0 - 2e-4), (g1 + 2e-4, 0.985)):
            tt = np.linspace(lo, hi, 16 if low else 46)
            put("trim", tube([k.point(t, float(k.wall(t)) + 0.02, -0.06, side) for t in tt], [0.095] * len(tt), seg, 0.55, (side, 0, 0)))
        # the open rail round the raised ends, and carving under it
        for lo, hi in ((0.010, k.tq - 0.008), (k.tf + 0.008, 0.955)):
            if hi <= lo:
                continue
            n = max(4, int((hi - lo) * L / (0.8 if low else 0.36)))
            tt = np.linspace(lo, hi, n)
            top = [k.point(t, float(k.wall(t)) + OPEN, -0.07, side) for t in tt]
            put("trim", tube(top, [0.068] * n, seg, 0.62, (side, 0, 0)))
            for t, b in zip(tt, top):
                a = k.point(t, float(k.wall(t)) + 0.03, -0.06, side)
                put("trim", tube([a + (b - a) * q for q in (0, 0.12, 0.34, 0.52, 0.80, 1.0)], [0.040, 0.030, 0.050, 0.028, 0.034, 0.030], 5 if low else 8))
            if FINE:
                for t in np.arange(lo + 0.35 / L, hi, 0.46 / L):
                    c = k.point(t, float(k.wall(t)) - 0.20, 0.012, side)
                    put("gilt", bead(c, (0.022, 0.085, 0.045)), bead(c + (0, 0.23, 0), (0.020, 0.028, 0.028)))
        if FINE:
            # a gilt line along her, under the rail and over the stripe
            for s, w in ((0.79, 0.020), (0.605, 0.018)):
                tt = np.linspace(0.006, 0.965, 60)
                put("gilt", tube([k.point(t, float(k.up(t, s)), 0.055 if s < 0.7 else 0.02, side) for t in tt], [w] * 60, 5))
            # steps up her side to the gate
            for i in range(int((k.main(k.tg) + 0.1) / 0.32)):
                z = float(k.main(k.tg)) - 0.14 - i * 0.32
                put("trim", worn(k.point(k.tg, z, 0.05, side), (0.14, 0.46, 0.055)))
        for s, w in ((0.62, 0.08), (0.765, 0.08), (0.49, 0.09)):
            tt = np.linspace(0.004, 0.975, 18 if low else 60)
            pts = [k.point(t, float(k.up(t, s)), 0.015, side) for t in tt]
            put("trim", tube(pts, [w] * len(tt), 6 if low else 8, 0.7, (side, 0, 0)))
        # solid: her sides, coarser, thick enough to stand on the rim
        T = np.unique(np.concatenate([np.linspace(0, 0.995, 26), [g0 - 1e-3, g0 + 1e-3, g1 - 1e-3, g1 + 1e-3]]))
        ring = np.array([[k.point(t, zz, off, side) for zz, off in ((-k.draft * 0.5, 0), (float(k.rim(t)), 0), (float(k.rim(t)), -0.16), (float(k.main(t)) - 0.3, -0.16))] for t in T])
        walk.append(sheet(ring))
    # the stern: a flat transom between her two sides
    ss = np.linspace(0.02, 1.0, 8 if low else 18)
    for inset, flip in ((0, True), (0.13, False)):
        p, q = shell(ss, inset, -1)[0], shell(ss, inset, 1)[0]
        across = np.linspace(0, 1, 5 if low else 13)
        put("hull" if inset == 0 else "panel", sheet(np.array([p + (q - p) * u for u in across]), flip))
    p, q = k.point(0, float(k.wall(0)), 0, -1), k.point(0, float(k.wall(0)), 0, 1)
    put("trim", box((p + q) / 2 + (0, 0.05, 0.03), (abs(q[0] - p[0]) + 0.2, 0.26, 0.12)))
    hw, crown = abs(q[0]), OPEN + 0.10 + 0.035 * L ** 0.8
    xs = np.linspace(-1, 1, 11 if low else 33)
    arch = OPEN + (crown - OPEN) * np.maximum(np.cos(xs * math.pi * 0.62), 0) ** 0.8 + 0.05 * np.cos(xs * math.pi * 4) * (1 - np.abs(xs))
    back = lambda z: p[1] + 0.02 - z * 0.16
    face = np.array([[(x * hw, back(0), p[2]), (x * hw, back(z), p[2] + z)] for x, z in zip(xs, arch)])
    v, f = sheet(face)
    fr = np.concatenate([f + 0]); n0 = np.cross(v[f[0][1]] - v[f[0][0]], v[f[0][2]] - v[f[0][0]])
    fr = fr if n0[1] < 0 else fr[:, ::-1]
    put("hull", (v, fr)); put("panel", (v + (0, 0.12, 0), fr[:, ::-1]))
    put("trim", tube(face[:, 1] + (0, 0.06, 0), [0.085] * len(xs), seg, 0.7, (0, 1, 0)))
    put("gilt", tube(face[:, 1] + (0, -0.05, -0.12), [0.026] * len(xs), 6))
    # a scallop shell in the middle of it, and scrolls to each side
    c, big = A((0, back(crown * 0.40) - 0.03, p[2] + 0.10)), crown * 0.62
    for a in np.linspace(-1.25, 1.25, 5 if low else 11):
        d = A((math.sin(a), -0.12, math.cos(a))) * big * (1 - 0.13 * abs(a))
        put("gilt", tube([c, c + d * 0.35, c + d * 0.8, c + d], [0.018, big * 0.055, big * 0.085, big * 0.03], 6))
    put("gilt", bead(c, (big * 0.22, 0.07, big * 0.13)))
    for sd in (-1, 1):
        a = np.linspace(0, 5.2, 9 if low else 22)
        rr = hw * 0.17 * (1 - a / 7.5)
        cx = sd * hw * 0.56
        put("gilt", tube(np.c_[cx + sd * np.cos(a + 0.6) * rr, np.full(len(a), back(OPEN * 0.45) - 0.03), p[2] + OPEN * 0.52 + np.sin(a + 0.6) * rr * 0.85], 0.040 * (1 - a / 8), 6))
    walk.append(box((p + q) / 2 - (0, 0, k.rail / 2), (abs(q[0] - p[0]), 0.3, k.rail + 0.1)))
    # the stem and keel, and the cutwater the figure sits on
    zz = np.linspace(-k.draft * 0.9, float(k.wall(1.0, False)) - 0.02, 14)
    stem = [A((0, k.y(1.0) + k.rake(1.0, z) - (0.20 * L * max(0.0, 1 - (z + k.draft) / (k.draft + k.deck * 0.9)) ** 0.42 if z < k.deck * 0.9 else 0) + 0.05, z)) for z in zz]
    put("trim", tube(stem, [0.16 + 0.004 * L] * len(stem), seg, 0.62, (1, 0, 0)))
    put("trim", box((0, -0.05 * L, -k.draft - 0.06), (0.24, L * 0.80, 0.30)))
    put("trim", box((0, k.y(0) - 0.12, -k.draft * 0.35), (0.16, 0.75, k.draft * 1.5 + k.deck * 0.6)))        # the rudder
    head = A((0, k.y(1.0) + k.rake(1.0, k.deck) + 0.30, k.deck + 0.62 * k.sheer(1.0) + 0.05))
    beak = head + (0, 0.030 * L + 0.35, 0.10 + 0.010 * L)
    for s in (-1, 1):
        put("trim", tube([k.point(0.955, float(k.main(0.955)) + 0.25, 0, s), (s * 0.28, head[1], head[2] + 0.12), beak - (0, 0.15, 0.06)], [0.10, 0.09, 0.07], seg))
        put("gilt", tube([k.point(0.945, float(k.main(0.945)) - 0.12, 0.02, s), (s * 0.24, head[1] - 0.05, head[2] - 0.22), beak - (0, 0.18, 0.26)], [0.05, 0.05, 0.03], 6))
    # (the cutwater: a deep knee out from the stem, narrowing to the beak)
    n = 7 if low else 16
    u = np.linspace(0, 1, n)
    foot = A((0, float(np.interp(0.05, [q[2] for q in stem], [q[1] for q in stem])), 0.05))
    low_ = [foot + (beak - (0, 0.05, 0.34) - foot) * A((0, q ** 1.0, q ** 1.9)) for q in u]
    high = [head - (0, 0.45, 0.30) + (beak - (0, 0.0, 0.10) - head + (0, 0.45, 0.30)) * A((0, q, q ** 0.8)) for q in u]
    put("trim", blade(low_, high, 0.30 - 0.14 * u))
    for s in (-1, 1):
        for drop, grow in ((0.02, 1.0), (0.42, 0.8)):
            a, b = k.point(0.93, float(k.main(0.93)) + 0.05 - drop, 0.03, s), beak - (0, 0.30 + drop * 0.5, 0.14 + drop * 0.35)
            t_ = np.linspace(0, 1, 5 if low else 12)
            line = a + (b - a) * t_[:, None] + np.c_[s * 0.20 * np.sin(t_ * math.pi) * (1 - t_ * 0.4), 0 * t_, -0.30 * grow * np.sin(t_ * math.pi)]
            put("trim", tube(line, 0.075 - 0.030 * t_, seg, 0.8, (s, 0, 0)))
            if FINE:
                put("gilt", tube(line + (s * 0.050, 0, 0.0), [0.016] * len(t_), 5))
            if drop < 0.1:
                up_ = line
            elif FINE:
                for i in (3, 5, 7, 9):
                    put("trim", tube([up_[i], line[i]], [0.040, 0.032], 6, 0.6, (0, 1, 0)))
        # the timber that sticks out to hang the anchor from
        a = k.point(0.885, float(k.wall(0.885)) + 0.02, -0.45, s)
        put("trim", worn(a + (s * 0.62, 0.0, 0.10), (1.5, 0.20, 0.22), about("y", -s * 0.10)))
        put("gilt", bead(a + (s * 1.38, 0, 0.18), (0.03, 0.09, 0.09)))
        if FINE:
            for dy in (-0.0, 0.34):         # where the cables run out
                c = k.point(0.935 + dy / L, float(k.main(0.93)) - 0.75, 0.0, s)
                put("iron", tube([c - (s * 0.05, 0, 0), c + (s * 0.05, 0, 0)], [0.13, 0.13], 12))

    # ---- decks
    def deck(a, b, z, name="deck", wide=-0.10):
        T = np.linspace(a, b, max(3, int((b - a) * (18 if low else 60))))
        U = np.linspace(-1, 1, 5 if low else 11)
        g = np.array([[(u * max(float(k.at(t, float(z(t)))) + wide, 0.02), k.y(t) + (0.12 if t < 0.01 else 0) + k.rake(t, float(z(t))) * (t > 0.9), float(z(t)) + 0.05 * (1 - u * u)) for u in U] for t in T])
        put(name, slab(g, 0.10))
        walk.append(slab(g[:: max(1, len(T) // 8 if len(T) > 12 else 1)] if False else g, 0.10))
    deck(k.tq - 0.002, min(k.tf, 0.992) + 0.002, k.main)
    deck(0.0, k.tq, lambda t: k.main(t) + k.quarter)
    if k.fore:
        deck(k.tf, 0.990, lambda t: k.main(t) + k.fore)
    # the walls under the raised decks, with a door and windows, a rail along the edge, and stairs
    stair_w = 0.85
    for t, up, face in ((k.tq, k.quarter, 1), (k.tf, k.fore, -1)):
        if not up:
            continue
        z0, y0, w = float(k.main(t)), k.y(t), float(k.at(t, float(k.main(t)))) - 0.10
        put("panel", box((0, y0 - face * 0.05, z0 + up / 2), (w * 2, 0.12, up)))
        put("trim", box((0, y0 + face * 0.03, z0 + up + 0.02), (w * 2, 0.26, 0.16)))
        walk.append(box((0, y0 - face * 0.05, z0 + up / 2), (w * 2, 0.14, up)))
        if up > 1.2:
            h = min(up - 0.12, 1.95)
            put("trim", box((0, y0 + face * 0.03, z0 + h / 2 + 0.03), (0.98, 0.07, h + 0.08)))
            put("deck", *[worn((x, y0 + face * 0.06, z0 + h / 2), (0.195, 0.07, h)) for x in (-0.30, -0.10, 0.10, 0.30)])
            put("iron", *[worn((-0.12, y0 + face * 0.105, z0 + h * q), (0.54, 0.025, 0.06)) for q in (0.2, 0.8)])
            if FINE:
                for sx in (-0.72, 0.72):       # a lamp each side of it
                    c = A((sx, y0 + face * 0.20, z0 + min(h, up * 0.80)))
                    put("iron", tube([c + (0, -face * 0.18, 0.16), c + (0, 0, 0.20), c + (0, 0, 0.13)], [0.014, 0.014, 0.014], 5))
                    put("lamp", tube([c - (0, 0, 0.09), c + (0, 0, 0.09)], [0.055, 0.065], 8)); put("gilt", tube([c + (0, 0, 0.09), c + (0, 0, 0.11), c + (0, 0, 0.17)], [0.085, 0.08, 0.01], 8), tube([c - (0, 0, 0.12), c - (0, 0, 0.09)], [0.03, 0.07], 8))
            put("gilt", box((0.30, y0 + face * 0.12, z0 + h * 0.5), (0.06, 0.08, 0.12)))
            for s in (-1, 1):
                c = (s * (0.5 + (k.stair(t, up) - stair_w / 2 - 0.5) * 0.52), y0 + face * 0.04, z0 + up * 0.58)
                put("trim", box(c, (0.62, 0.06, 0.62)))
                put("pane", box(A(c) + (0, face * 0.02, 0), (0.50, 0.05, 0.50)))
                put("trim", box(A(c) + (0, face * 0.035, 0), (0.05, 0.05, 0.5)), box(A(c) + (0, face * 0.035, 0), (0.5, 0.05, 0.05)))
        n = max(3, int(round(up / 0.20)))
        run = n * 0.25
        for s in (-1, 1):
            x = s * (k.stair(t, up) - (0.30 if t == k.tf else 0))
            for i in range(n):
                put("deck", worn((x, y0 + face * (run - (i + 0.5) * 0.25), z0 + (i + 1) * up / n - 0.03), (stair_w, 0.29, 0.06)))
            for e in (-1, 1):
                a, b = A((x + e * stair_w / 2, y0 + face * run, z0 + 0.05)), A((x + e * stair_w / 2, y0 + face * 0.02, z0 + up - 0.02))
                put("trim", tube([a, b], [0.10, 0.10], 6, 0.35, (1, 0, 0)))
                if FINE and e * s < 0:
                    # a hand rope up the inner side, from a post at the foot
                    post = a + (0, face * 0.02, 0)
                    put("trim", tube([post, post + (0, 0, 0.5), post + (0, 0, 0.92)], [0.045, 0.055, 0.045], 8)); put("gilt", bead(post + (0, 0, 0.96), (0.055, 0.055, 0.055)))
                    put("rope", slack(post + (0, 0, 0.86), b + (0, -face * 0.03, 0.84), 0.10, 0.020))
            q = A([(x - stair_w / 2, y0 + face * (run + 0.05), z0), (x + stair_w / 2, y0 + face * (run + 0.05), z0), (x + stair_w / 2, y0 - face * 0.05, z0 + up + 0.03), (x - stair_w / 2, y0 - face * 0.05, z0 + up + 0.03)])
            walk.append((q, A([(0, 1, 2), (0, 2, 3)])))
        # turned balusters between the stairs
        inside = k.stair(t, up) - (0.30 if t == k.tf else 0) - stair_w / 2 - 0.06
        zt = z0 + up
        put("trim", tube([(-inside, y0 - face * 0.05, zt + 0.86), (inside, y0 - face * 0.05, zt + 0.86)], [0.06, 0.06], seg))
        for x in np.linspace(-inside, inside, max(4, int(inside * (3 if low else 6)))):
            put("trim", tube([(x, y0 - face * 0.05, zt), (x, y0 - face * 0.05, zt + 0.25), (x, y0 - face * 0.05, zt + 0.5), (x, y0 - face * 0.05, zt + 0.84)], [0.030, 0.052, 0.034, 0.030], 5 if low else 8))
        # (its ends are let off a little, or shoulders catch on them)
        walk.append(box((0, y0 - face * 0.05, zt + 0.43), (inside * 2 - 0.5, 0.12, 0.88)))
    # the gate's posts
    for s in (-1, 1):
        for t in (g0 - 0.003, g1 + 0.003):
            put("trim", box(k.point(t, float(k.main(t)) + k.rail / 2 + 0.06, -0.07, s), (0.20, 0.16, k.rail + 0.16)))
            put("gilt", tube([k.point(t, float(k.main(t)) + k.rail + z, -0.07, s) for z in (0.13, 0.17, 0.25, 0.29)], [0.05, 0.10, 0.09, 0.01], 8))

    # ---- guns: a port in her side, its lid up, and the barrel run out
    def gun(t, z, s, lidded):
        p = k.point(t, z, 0, s)
        put("iron", tube([p + (-s * 0.7, 0, 0.02), p + (s * 0.10, 0, 0.02), p + (s * 0.38, 0, 0.03), p + (s * 0.42, 0, 0.03), p + (s * 0.50, 0, 0.03), p + (s * 0.51, 0, 0.03)], [0.16, 0.135, 0.105, 0.135, 0.135, 0.07], 7 if low else 14))
        for dy, dz, a, b in ((0, 0.28, 0.66, 0.085), (0, -0.28, 0.66, 0.085), (0.29, 0, 0.085, 0.5), (-0.29, 0, 0.085, 0.5)):
            put("stripe", worn(p + (s * 0.02, dy, dz), (0.13, a, b)))
        put("iron", box(p + (0, 0, 0), (0.05, 0.50, 0.48)))
        if FINE:
            for x, w in ((0.24, 0.128), (0.40, 0.118), (0.0, 0.158)):
                put("iron", tube([p + (s * (x - 0.02), 0, 0.022), p + (s * (x + 0.02), 0, 0.022)], [w, w], 14))
        if lidded:
            tilt = about("y", -s * 0.42)
            c = p + (s * 0.26, 0, 0.44)
            put("stripe", worn(c, (0.54, 0.60, 0.055), tilt))
            if FINE:
                for dy in (-0.17, 0.17):
                    put("iron", box(c + (0, dy, 0.034), (0.46, 0.05, 0.014), tilt))
                    put("rope", tube([c + (s * 0.20, dy, 0.12), k.point(t, z + 0.80, 0.02, s) + (0, dy, 0)], [0.010, 0.010], 4))

    # (none in the way of the stairs)
    rows = [(k.guns, k.tq + (max(3, int(round(k.quarter / 0.20))) * 0.25 + 1.6) / L, min(k.tf, 0.84) - 0.02, 0.40)]
    if kind == "galleon":
        rows.append((9, 0.12, 0.80, -1.25))
    for n, a, b, dz in rows:
        for t in np.linspace(a, b, n):
            if dz > 0 and abs(t - k.tg) < k.gate + 0.5 / L:
                continue
            if dz < 0 and abs(t - k.tg) < k.gate + 0.2 / L:       # (the steps up her side are there)
                continue
            for s in (-1, 1):
                gun(t, float(k.main(t)) + dz, s, dz < 0)
                if dz > 0:      # its carriage, on deck
                    p = k.point(t, float(k.main(t)), -0.75, s)
                    put("trim", box(p + (0, 0, 0.17), (0.85, 0.30, 0.10)))
                    for dy in (-0.17, 0.17):
                        for i, (x0, h) in enumerate(((0.30, 0.40), (0.05, 0.33), (-0.20, 0.25))):
                            put("trim", worn(p + (s * x0, dy, 0.14 + h / 2), (0.27, 0.075, h - 0.06)))
                    if FINE:
                        side_ = k.point(t, float(k.main(t)) + 0.42, -0.15, s)
                        for dy in (-0.55, 0.55):
                            put("rope", slack(p + (-s * 0.36, 0.1 * np.sign(dy), 0.36), side_ + (0, dy, 0), 0.10, 0.018))
                        # shot, in its rack by the side
                        for j in range(3):
                            put("iron", bead(k.point(t + (0.62 + j * 0.13) / L, float(k.main(t)) + 0.14, -0.24, s), (0.062, 0.062, 0.062)))
                        put("trim", worn(k.point(t + 0.75 / L, float(k.main(t)) + 0.08, -0.24, s), (0.16, 0.46, 0.09)))
                    for wx in (-0.28, 0.28):
                        for wy in (-0.24, 0.24):
                            put("trim", tube([p + (wx, wy - 0.04, 0.10), p + (wx, wy + 0.04, 0.10)], [0.10, 0.10], 8))
                    walk.append(box(p + (0, 0, 0.30), (0.95, 0.55, 0.6)))

    # ---- the stern: windows, lamps and gilding
    n = {"sloop": 3, "brig": 4, "galleon": 5}[kind]
    lines = [k.main(0) + k.quarter * 0.42] + ([k.main(0) - 0.95] if kind == "galleon" else [])
    for z in map(float, lines):
        w = float(k.at(0, z)) * 0.80
        hgt = min(k.quarter * 0.62, 1.05) if z > k.main(0) else 1.0
        lean = 0.16
        yy = lambda zz: k.y(0) + float(k.rake(0, zz)) - 0.03
        tilt = about("x", math.atan(lean))
        gap = w * 2 / n
        for i, x in enumerate(np.linspace(-w, w, n)):
            ww = gap * 0.72
            rise = min(ww * 0.42, hgt * 0.34)
            put("trim", prism(arched(ww + 0.17, hgt + 0.15, rise + 0.06), 0.10, (x, yy(z), z), tilt))
            put("pane", prism(arched(ww, hgt, rise), 0.06, (x, yy(z) - 0.035, z), tilt))
            edge = np.array([(q[0], 0, q[1]) for q in arched(ww + 0.06, hgt + 0.05, rise + 0.02, 7 if low else 13)] + [(-(ww + 0.06) / 2, 0, -(hgt + 0.05) / 2)]) @ A(tilt).T + (x, yy(z) - 0.065, z)
            put("gilt", tube(edge, [0.022] * len(edge), 5))
            for dx in ([0] if low else [-ww / 6, ww / 6]):
                put("trim", box((x + dx, yy(z) - 0.068, z - rise * 0.10), (0.024, 0.03, hgt * 0.93), tilt))
            for d in ((0,) if low else (-hgt * 0.30, -hgt * 0.10, hgt * 0.10)):
                put("trim", box((x, yy(z + d) - 0.068, z + d), (ww, 0.03, 0.022), tilt))
        # pilasters between them, with gilt heads and feet
        for x in np.linspace(-w - gap / 2, w + gap / 2, n + 1):
            put("trim", worn((x, yy(z) - 0.03, z), (0.13, 0.12, hgt + 0.30), tilt))
            if FINE:
                put("gilt", worn((x, yy(z + hgt / 2) - 0.055, z + hgt / 2), (0.17, 0.14, 0.09), tilt), worn((x, yy(z - hgt / 2) - 0.055, z - hgt / 2), (0.17, 0.14, 0.07), tilt), bead((x, yy(z + 0.1) - 0.10, z + 0.08), (0.032, 0.022, 0.12)))
        if FINE:
            # carved panels under the sill
            for x in np.linspace(-w, w, n * 2 + 1):
                zz_ = z - hgt / 2 - 0.36
                put("gilt", bead((x, yy(zz_) - 0.02, zz_), (0.11, 0.03, 0.055)), bead((x + gap / 4, yy(zz_) - 0.02, zz_), (0.035, 0.03, 0.035)) if x < w - 0.01 else bead((x, yy(zz_) - 0.02, zz_), (0.11, 0.03, 0.055)))
        for d in (hgt / 2 + 0.17, -hgt / 2 - 0.17):
            put("trim", worn((0, yy(z + d) - 0.04, z + d), (w * 2 + w * 2 / n + 0.16, 0.24, 0.13)))
            put("gilt", tube([(-w - gap / 2 - 0.08, yy(z + d) - 0.16, z + d), (w + gap / 2 + 0.08, yy(z + d) - 0.16, z + d)], [0.032, 0.032], 6))
    # galleries at her quarters: a turret of windows each side, under a little dome
    if kind != "sloop":
        zc, tall_, t0 = float(k.main(0)) + k.quarter * 0.36, k.quarter * (0.78 if kind == "brig" else 0.92), 0.062
        out_, along_ = 0.115 * B + 0.16, 0.060 * L ** 0.8
        prof = [(-1.25, 0.04), (-0.95, 0.34), (-0.62, 0.80), (-0.52, 1.02), (-0.44, 0.94), (0.42, 0.94), (0.50, 1.06), (0.60, 0.98), (0.78, 0.72), (0.96, 0.36), (1.06, 0.05)]
        for s in (-1, 1):
            ph = np.linspace(0, math.pi, 7 if low else 15)
            g = []
            for h, w_ in prof:
                z = zc + h * tall_
                x0 = float(k.at(t0, z)) - 0.03
                g.append([(s * (x0 + out_ * w_ * math.sin(q) ** 0.8), k.y(t0) + float(k.rake(t0, z)) - along_ * w_ * math.cos(q), z) for q in ph])
            g = np.array(g)
            put("trim", sheet(g, s < 0))
            for i in (3, 6):
                put("gilt", tube(g[i] + A((s * 0.02, 0, 0)), [0.040] * len(ph), 6))
            put("gilt", tube([g[-1][len(ph) // 2], g[-1][len(ph) // 2] + (0, 0, 0.10), g[-1][len(ph) // 2] + (0, 0, 0.26)], [0.05, 0.065, 0.008], 8))
            put("gilt", tube([g[0][len(ph) // 2] + (0, 0, 0.06), g[0][len(ph) // 2] - (0, 0, 0.10), g[0][len(ph) // 2] - (0, 0, 0.22)], [0.09, 0.075, 0.01], 8))
            for q in (0.22 * math.pi, 0.5 * math.pi, 0.78 * math.pi):
                x0 = float(k.at(t0, zc)) - 0.03
                c = A((s * (x0 + out_ * 0.95 * math.sin(q) ** 0.8), k.y(t0) + float(k.rake(t0, zc)) - along_ * 0.95 * math.cos(q), zc))
                nn = A((s * math.sin(q) / out_, -math.cos(q) / along_)); nn /= np.linalg.norm(nn)
                turn = about("z", math.atan2(nn[1], nn[0]) + math.pi / 2)
                ww = along_ * (0.62 if abs(q - math.pi / 2) < 0.1 else 0.42)
                hh = tall_ * 0.70
                put("trim", prism(arched(ww + 0.13, hh + 0.12, ww * 0.4 + 0.05), 0.07, c, turn))
                put("pane", prism(arched(ww, hh, ww * 0.4), 0.05, c + (nn[0] * 0.03, nn[1] * 0.03, 0), turn))
                if FINE:
                    f_ = c + (nn[0] * 0.058, nn[1] * 0.058, 0)
                    put("trim", box(f_, (0.022, 0.02, hh * 0.94), turn), box(f_ + (0, 0, 0.1), (ww, 0.02, 0.020), turn), box(f_ - (0, 0, 0.14), (ww, 0.02, 0.020), turn))
    zt = float(k.wall(0)) + (crown if kind != "galleon" else OPEN) - 0.04
    for x in ([0] if kind != "galleon" else [-B * 0.50, 0, B * 0.50]):
        c, big = A((x, k.y(0) + float(k.rake(0, zt)) - 0.12, zt + (crown - OPEN if kind == "galleon" and x == 0 else 0))), 1.0 + (0.35 if kind == "galleon" and x == 0 else 0)
        put("iron", tube([c, c + (0, -0.10, 0.35), c + (0, -0.12, 0.62 * big)], [0.045, 0.04, 0.05], 6))
        c = c + (0, -0.12, 0.62 * big)
        put("lamp", tube([c, c + (0, 0, 0.04), c + (0, 0, 0.42 * big), c + (0, 0, 0.44 * big)], [0.05, 0.13 * big, 0.17 * big, 0.10], 8))
        if FINE:
            for a in np.arange(8) * math.pi / 4:
                d = A((math.cos(a), math.sin(a), 0))
                put("gilt", tube([c + d * 0.135 * big + (0, 0, 0.03), c + d * 0.178 * big + (0, 0, 0.43 * big)], [0.012, 0.012], 4))
        put("gilt", tube([c + (0, 0, z * big) for z in (0.42, 0.45, 0.58, 0.66, 0.74)], [0.19 * big, 0.21 * big, 0.10 * big, 0.04, 0.01], 8), tube([c - (0, 0, 0.05), c + (0, 0, 0.03)], [0.06, 0.15 * big], 8))

    # ---- on deck: the wheel, hatch, capstan, barrels, anchors
    zq, yw = float(k.main(k.tq * 0.6)) + k.quarter + 0.05, k.y(k.tq * 0.60)
    put("panel", box((0, yw, zq + 0.42), (0.26, 0.42, 0.84)))
    c, ang = A((0, yw + 0.28, zq + 0.98)), np.linspace(0, 2 * math.pi, 17 if low else 33)
    ring = [c + (0.52 * math.cos(a), 0, 0.52 * math.sin(a)) for a in ang]
    put("trim", tube(ring + [ring[1]], [0.045] * (len(ring) + 1), 8, ends=False))
    for i in range(8):
        d = A((math.cos(i * math.pi / 4 + 0.2), 0, math.sin(i * math.pi / 4 + 0.2)))
        put("trim", tube([c, c + d * 0.5, c + d * 0.62, c + d * 0.74, c + d * 0.76], [0.028, 0.026, 0.022, 0.036, 0.01], 6))
    put("gilt", tube([c - (0, 0.22, 0), c + (0, 0.05, 0), c + (0, 0.08, 0)], [0.07, 0.09, 0.02], 10))
    walk.append(box((0, yw + 0.1, zq + 0.7), (0.9, 0.7, 1.4)))
    th = (0.62 if len(k.masts) == 1 else 0.60 if kind == "galleon" else 0.60)
    zh, yh, hw = float(k.main(th)), k.y(th), B * 0.30
    if kind == "sloop":
        yh = k.y(0.70)
        zh = float(k.main(0.70)); hw = 0.62
    put("trim", *[box((x, yh + y, zh + 0.18), s) for x, y, s in ((hw, 0, (0.14, hw * 2 + 0.14, 0.30)), (-hw, 0, (0.14, hw * 2 + 0.14, 0.30)), (0, hw, (hw * 2, 0.14, 0.30)), (0, -hw, (hw * 2, 0.14, 0.30)))])
    put("iron", box((0, yh, zh + 0.12), (hw * 2, hw * 2, 0.04)))
    for x in np.linspace(-hw, hw, int(hw * (4 if low else 8)) + 2)[1:-1]:
        put("deck", box((x, yh, zh + 0.27), (0.07, hw * 2, 0.07)), box((0, yh + x, zh + 0.28), (hw * 2, 0.07, 0.07)))
    walk.append(box((0, yh, zh + 0.17), (hw * 2 + 0.14, hw * 2 + 0.14, 0.34)))
    if kind != "sloop":
        c = A((0, k.y(0.345), float(k.main(0.345)) + 0.05)) if kind == "brig" else A((0, k.y(0.385), float(k.main(0.385)) + 0.05))
        put("trim", tube([c, c + (0, 0, 0.1), c + (0, 0, 0.45), c + (0, 0, 0.75), c + (0, 0, 0.98), c + (0, 0, 1.0)], [0.42, 0.34, 0.26, 0.36, 0.38, 0.2], 14))
        for i in range(6):
            d = A((math.cos(i * math.pi / 3), math.sin(i * math.pi / 3), 0))
            put("deck", tube([c + d * 0.3 + (0, 0, 0.86), c + d * 0.95 + (0, 0, 0.86)], [0.04, 0.03], 6))
        walk.append(box(c + (0, 0, 0.5), (0.8, 0.8, 1.0)))
    for x, t, s in ((0.30, k.tq + 0.028, 1), (0.34, k.tq + 0.028, -1)) if kind == "sloop" else ((B * 0.30, k.tf - 0.050, 1), (B * 0.30, k.tf - 0.050, -1), (B * 0.16, k.tf - 0.038, -1)):
        c = A((s * x, k.y(t), float(k.main(t)) + 0.04))
        put("deck", tube([c, c + (0, 0, 0.02), c + (0, 0, 0.42), c + (0, 0, 0.82), c + (0, 0, 0.84), c + (0, 0, 0.80)], [0.26, 0.27, 0.34, 0.27, 0.25, 0.01], 14))
        for z in (0.12, 0.30, 0.54, 0.72):
            r = 0.345 - 0.42 * (z - 0.42) ** 2 + 0.005 - (0.02 if z in (0.12, 0.72) else 0)
            put("iron", tube([c + (0, 0, z - 0.025), c + (0, 0, z + 0.025)], [r, r], 14, ends=False))
        walk.append(box(c + (0, 0, 0.42), (0.55, 0.55, 0.85)))
    for s in (-1, 1):
        t = 0.90
        p = k.point(t, float(k.main(t)) - 0.25, 0.16, s)
        hang = k.point(0.885, float(k.wall(0.885)) + 0.02, -0.45, s) + (s * 1.28, 0, 0.12)
        p = A((hang[0], hang[1], hang[2] - 1.75))
        put("rope", *[tube([hang + (0, dy, 0), p + (0, dy * 0.5, 0.88)], [0.020, 0.020], 5) for dy in (-0.05, 0.05)])
        put("iron", tube([p + (0, 0.10 * math.cos(q), 0.82 + 0.10 * math.sin(q)) for q in np.linspace(0, 2 * math.pi, 11)], [0.022] * 11, 5, ends=False))
        put("iron", *[worn(p + (0, 0.62 * math.sin(e * 1.22), -0.05 - 0.72 * math.cos(1.22) + 0.03), (0.20, 0.05, 0.24), about("x", e * 0.6)) for e in (-1, 1)])
        put("iron", tube([p + (0, 0, 0.75), p - (0, 0, 0.75)], [0.05, 0.06], 8), tube([p + (0, -0.42, 0.62), p + (0, 0.42, 0.62)], [0.05, 0.05], 6))
        put("iron", tube([p + (0, 0.62 * math.sin(a), -0.05 - 0.72 * math.cos(a)) for a in np.linspace(-1.25, 1.25, 9)], [0.02, 0.05, 0.06, 0.07, 0.075, 0.07, 0.06, 0.05, 0.02], 7))

    if FINE:
        for t, x, s in ((k.tq + 0.02, 0.95, 1), (k.tq + 0.03, 0.90, -1), (min(k.tf, 0.86) - 0.03, 0.75, 1)):
            c = A((s * float(k.at(t, float(k.main(t)))) * x * 0.55, k.y(t), float(k.main(t)) + 0.05))
            put("rope", coil(c, 0.20, 5))
        for s in (-1, 1):       # fire buckets on the rail over the main deck
            for i in range(2):
                c = A((s * (0.22 + 0.30 * i), k.y(k.tq) + 0.12, float(k.main(k.tq)) + k.quarter + 0.52))
                put("panel", tube([c, c + (0, 0, 0.01), c + (0, 0, 0.25)], [0.02, 0.085, 0.115], 10, ends=False)); put("iron", tube([c + (0, 0, 0.20), c + (0, 0, 0.225)], [0.117, 0.119], 10, ends=False))
        # the ship's bell, on its little gallows
        c = A((0, k.y(min(k.tf, 0.86)) - (0.12 if k.fore else 0), float(k.floor(min(k.tf, 0.86) + 0.01)) + 0.95))
        put("trim", *[worn(c + (s * 0.30, 0, -0.22), (0.09, 0.09, 1.35 if k.fore else 1.5)) for s in (-1, 1)], worn(c + (0, 0, 0.42), (0.80, 0.13, 0.09)))
        put("gilt", tube([c + (0, 0, z) for z in (0.34, 0.30, 0.24, 0.10, 0.02, 0.0)], [0.02, 0.07, 0.095, 0.115, 0.155, 0.12], 14))

    # ---- masts, yards, sails and rigging
    def sail(top, bot, w1, w2, y, belly, name):
        nu, nv = (9, 7) if low else (41, 29)
        u, v = np.meshgrid(np.linspace(-1, 1, nu), np.linspace(0, 1, nv), indexing="ij")
        z = top + (bot - top) * v + 0.09 * (top - bot) * (1 - u * u) * v ** 3
        g = np.stack([u * (w1 + (w2 - w1) * v), y + belly * (1 - np.abs(u) ** 2.4) * np.sin(math.pi * (0.10 + 0.74 * v)) + 0.045 * belly * np.sin(u * 14 + 2 * v) * (0.25 + v) * (1 - u * u) + 0.10 * belly * np.sin(np.abs(u) * 11 + v * 9) * np.abs(u) ** 3 * v ** 2 * (1 - np.abs(u) * 0.8), z], 2)
        cloth.append((name, g, np.stack([(u + 1) / 2, 1 - v], 2)))
        hem(g)
        if FINE:
            for j in (6, 11):                                          # reef points, hanging fore and aft
                for i in range(2, nu - 2, 3):
                    q = g[i, j]
                    for f_ in (-1, 1):
                        put("rope", tube([q + (0, f_ * 0.02, 0), q + (0.01, f_ * 0.05, -0.16), q + (0.02, f_ * 0.045, -0.34)], [0.011, 0.010, 0.012], 4))
            for i in (nu // 4, nu // 2, 3 * nu // 4):                    # and the lines that haul it up
                put("rope", tube(g[i, ::4] + (0, 0.03, 0), [0.009] * len(g[i, ::4]), 4))
    def hem(g):
        """The rope sewn round a sail's edge."""
        if FINE:
            step = 3
            edge = np.concatenate([g[::step, 0], g[-1, ::step], g[::-step, -1], g[0, ::-step]])
            put("rope", tube(edge[np.r_[True, np.linalg.norm(np.diff(edge, axis=0), axis=1) > 1e-3]], [0.021] * int(1 + (np.linalg.norm(np.diff(edge, axis=0), axis=1) > 1e-3).sum()), 5))
    def tri(a, b, c, belly, name, d=None):
        """A fore-and-aft sail: corners a (head), b (tack), c (clew), and d where it has four."""
        nu, nv = (7, 7) if low else (31, 28)
        u, v = np.meshgrid(np.linspace(0, 1, nu), np.linspace(0, 1, nv), indexing="ij")
        a, b, c = A(a, float), A(b, float), A(c, float)
        d = a if d is None else A(d, float)
        g = (a[None, None] * (1 - u[..., None]) + d[None, None] * u[..., None]) * (1 - v[..., None]) + (b[None, None] * (1 - u[..., None]) + c[None, None] * u[..., None]) * v[..., None]
        g[..., 0] += belly * np.sin(math.pi * u) * np.sin(math.pi * (0.08 + 0.80 * v)) + 0.05 * belly * np.sin(v * 16 + u * 5) * u * (1 - u) * 4 * v
        cloth.append((name, g, np.stack([u, 1 - v], 2)))
        hem(g)
    cloth, tops = [], []
    big = max(range(len(k.masts)), key=lambda i: k.masts[i][1])
    for i, (t, tall, square) in enumerate(k.masts):
        y, z0, r = k.y(t), float(k.floor(t)), 0.011 * tall + 0.02
        bend = lambda h: y - 0.03 * tall * (h / tall) ** 1.6
        for lo_, hi_, ra, rb, fwd in ((-0.4 / tall, 0.52, r, r * 0.82, 0), (0.43, 0.80, r * 0.66, r * 0.50, r * 1.35), (0.74, 1.0, r * 0.42, r * 0.22, r * 1.05)):
            hs = np.linspace(lo_, hi_, 5) * tall
            put("mast", tube([(0, bend(max(h, 0)) + fwd * max(0, 1 - (h / tall - lo_) / 0.5), z0 + h) for h in hs], np.linspace(ra, rb, 5), 9 if low else 16))
        for h, w_ in ((0.52, r * 2.3), (0.80, r * 1.5)):
            put("mast", worn((0, bend(h * tall) + r * 0.5, z0 + h * tall), (w_ * 1.1, w_ * 1.9, r * 0.8)))
        if FINE:
            for h in (0.455, 0.50, 0.755, 0.785):
                put("rope", tube([(0, bend(h * tall) + r * 0.55, z0 + h * tall - r * 0.5), (0, bend(h * tall) + r * 0.55, z0 + h * tall + r * 0.5)], [r * 1.75 * (1 if h < 0.6 else 0.62)] * 2, 12, 1.0))
            # belaying pins round the foot, and rope coiled on them
            for a in np.arange(8) * math.pi / 4 + 0.2:
                d = A((math.cos(a), math.sin(a), 0)) * (r + 0.24)
                put("trim", tube([A((0, y, z0 + 0.72)) + d, A((0, y, z0 + 1.12)) + d], [0.018, 0.026], 6))
                put("rope", *[tube([A((0, y, z0 + 0.50)) + d * 1.08 + (0.07 * math.cos(q), 0, 0.17 * math.sin(q)) for q in np.linspace(0, 2 * math.pi, 9)], [0.022] * 9, 4, ends=False)])
            put("trim", tube([(0, y, z0 + 0.86), (0, y, z0 + 0.95)], [r + 0.32, r + 0.32], 8))
        put("iron", *[tube([(0, y, z0 + h - 0.05), (0, y, z0 + h + 0.05)], [r * 1.04 + 0.01] * 2, 10, ends=False) for h in np.arange(1.0, tall * 0.4, 1.3)])
        walk.append(box((0, y, z0 + 1.5), (r * 2 + 0.3, r * 2 + 0.3, 3.4)))
        lean = lambda h: y - 0.03 * tall * (h / tall) ** 1.6
        h1, h2, h3 = (tall * 0.44, tall * 0.72, tall * 0.92)
        # the top: a round platform to look out from
        c = A((0, lean(h1 + 0.2), z0 + h1 + 0.25))
        pr = 0.045 * tall
        put("deck", tube([c - (0, 0, 0.10), c - (0, 0, 0.08), c, c + (0, 0, 0.02)], [pr * 0.8, pr, pr, 0.02], 16))
        if i == big:
            put("trim", tube([c + (pr * 0.94 * math.cos(a), pr * 0.94 * math.sin(a), 0.72) for a in np.linspace(0, 2 * math.pi, 21)], [0.035] * 21, 6, ends=False))
            put("trim", *[tube([c + (pr * 0.94 * math.cos(a), pr * 0.94 * math.sin(a), 0), c + (pr * 0.94 * math.cos(a), pr * 0.94 * math.sin(a), 0.72)], [0.03, 0.03], 5) for a in np.linspace(0, 2 * math.pi, 11)[:-1]])
        tops.append(A((0, lean(tall), z0 + tall)))
        clear = 2.35 if t < k.tq else 2.7
        w = B * (1.55 if i == big else 1.38) * (0.82 if kind == "galleon" and i == 2 else 1)
        def yard(h, half):
            yy = lean(h) + r + 0.10
            put("mast", tube([(-half, yy, z0 + h), (-half * 0.5, yy, z0 + h), (0, yy, z0 + h), (half * 0.5, yy, z0 + h), (half, yy, z0 + h)], [0.05, 0.075 + 0.002 * L, 0.09 + 0.003 * L, 0.075 + 0.002 * L, 0.05], 6 if low else 10))
            ends_ = [A((q * half, yy, z0 + h)) for q in (-1, 1)]
            if FINE:
                put("iron", tube([(-0.07, yy, z0 + h), (0.07, yy, z0 + h)], [0.11 + 0.003 * L] * 2, 10), *[tube([(q * half * 0.62 - 0.03, yy, z0 + h), (q * half * 0.62 + 0.03, yy, z0 + h)], [0.082 + 0.002 * L] * 2, 9) for q in (-1, 1)])
                for e, q in zip(ends_, (-1, 1)):
                    # what the hands stand on, what holds the yard up, and what swings it
                    put("rope", slack(e - (q * 0.2, 0.05, 0.04), (q * 0.35, yy - 0.12, z0 + h - 0.05), 0.55, 0.013))
                    put("rope", tube([e, (0, lean(min(h + 0.13 * tall, tall)), z0 + min(h + 0.13 * tall, tall))], [0.012, 0.012], 4))
                    put("trim", bead(e - (q * 0.12, 0.10, 0.10), (0.045, 0.06, 0.08)))
                    away = A((q * float(k.at(max(t - 0.26, 0.01), 3.0)) * 0.92, k.y(max(t - 0.26, 0.012)), float(k.wall(max(t - 0.26, 0.012), False)) + 0.1))
                    put("rope", slack(e - (q * 0.12, 0.10, 0.12), away, 0.35, 0.012))
            return yy + 0.12
        if kind == "sloop":
            # one big sail on a gaff, a square topsail over it
            boom, gaff = z0 + 1.95, z0 + h1 + 1.2
            a, b = A((0, y - r - 0.05, gaff)), A((0, y - r - 0.05, boom))
            c2, d2 = A((0, k.y(0) - 0.7, boom + 0.55)), A((0, y - 5.6, gaff + 2.6))
            tri(a + (0, -0.05, -0.1), b + (0, -0.05, 0.15), c2 + (0, 0.25, 0.15), 0.75, "sail_main", d2 + (0, 0.2, -0.1))
            put("mast", tube([b, c2], [0.11, 0.07], 8), tube([a, d2], [0.09, 0.05], 8))
            yy = yard(h2 + 0.9, w * 0.80)
            sail(z0 + h2 + 0.8, z0 + h1 + 1.0, w * 0.76, w * 0.95, yy, 0.9, "sail")
            yard(h1 + 0.95, w * 1.0)
        else:
            a = yard(h1 - 0.1, w)
            sail(z0 + h1 - 0.2, z0 + clear + (0.5 if t > k.tf else 0), w * 0.94, w * 0.98, a, 0.055 * L ** 0.9, "sail_main" if i == big else "sail") if not (kind == "galleon" and i == 2) else None
            a = yard(h2, w * 0.80)
            sail(z0 + h2 - 0.1, z0 + h1 + 0.35, w * 0.74, w * 0.92, a, 0.048 * L ** 0.9, "sail")
            if square > 2:
                a = yard(h3, w * 0.55)
                sail(z0 + h3 - 0.1, z0 + h2 + 0.3, w * 0.50, w * 0.74, a, 0.035 * L ** 0.9, "sail")
            if i == len(k.masts) - 1:
                # the driver, aft of the last mast
                a, b = A((0, y - r - 0.06, z0 + h1 - 0.4)), A((0, y - r - 0.06, z0 + 2.3))
                far = max(k.y(0) - 1.4, y - tall * 0.42)
                c2, d2 = A((0, far, z0 + 2.7)), A((0, y - (y - far) * 0.72, z0 + h1 + 1.3))
                put("mast", tube([b, c2], [0.10, 0.06], 8), tube([a, d2], [0.09, 0.05], 8))
                tri(a + (0, -0.05, -0.1), b + (0, -0.05, 0.12), c2 + (0, 0.2, 0.12), 0.55, "sail", d2 + (0, 0.15, -0.1))
        # shrouds, with ratlines to climb by
        n = 3 if low else (4 if kind == "sloop" else 6)
        for s in (-1, 1):
            hi = A((s * r, lean(h1), z0 + h1 + 0.1))
            feet = [k.point(t + (j - n * 0.30) * 0.62 / L - 0.012, float(k.wall(t - 0.02, False)) - 0.10, 0.20, s) for j in np.linspace(0, n, n)]
            put("trim", tube([feet[0] - (0, 0.2, 0.05), feet[-1] + (0, 0.2, 0.05)], [0.13, 0.13], 6, 0.4, (0, 0, 1)))
            for f in feet:
                put("rope", tube([f, hi], [0.026, 0.020], 4 if low else 5))
                d = (hi - f) / np.linalg.norm(hi - f)
                if low:
                    put("trim", tube([f + d * 0.2, f + d * 0.5], [0.065, 0.065], 6))
                else:
                    for q in (0.12, 0.62):
                        put("trim", tube([f + d * q - (0.035 * s, 0, 0), f + d * q - (0.02 * s, 0, 0), f + d * q + (0.02 * s, 0, 0), f + d * q + (0.035 * s, 0, 0)], [0.055, 0.082, 0.082, 0.055], 10))
                    for dy in (-0.045, 0, 0.045):
                        put("rope", tube([f + d * 0.14 + (0, dy, 0), f + d * 0.60 + (0, dy, 0)], [0.011, 0.011], 4))
                    put("iron", tube([f + d * 0.05, k.point((f[1] / L) + 0.5, f[2] - 0.75, 0.02, s)], [0.020, 0.020], 5))
            if not low:
                for q in np.arange(0.06, 0.93, 0.42 / h1):
                    put("rope", tube([feet[0] + (hi - feet[0]) * q, feet[-1] + (hi - feet[-1]) * q], [0.011, 0.011], 4))
            put("rope", tube([A((s * pr * 0.9, lean(h1), z0 + h1 + 0.25)), A((0, lean(h3), z0 + h3))], [0.02, 0.016], 4), tube([k.point(max(t - 0.075, 0.01), float(k.wall(max(t - 0.075, 0.01), False)), 0.05, s), A((0, lean(h2), z0 + h2 + 0.3))], [0.02, 0.016], 4))
    # the bowsprit, jibs, and stays between the masts
    b0, b1 = A((0, k.y(0.93), float(k.floor(0.93)) + 0.35)), A((0, k.y(1.0) + 0.235 * L, float(k.floor(0.95)) + 0.115 * L + 0.4))
    put("mast", tube([b0, (b0 + b1) / 2, b1], [0.012 * L + 0.02, 0.010 * L + 0.02, 0.05], seg + 2))
    ft, ftall, _ = k.masts[0]
    fz, fy = float(k.floor(ft)), k.y(ft)
    for q, h, foot in ((0.98, 0.86, 0.24), (0.62, 0.62, 0.16)):
        tack, headp = b0 + (b1 - b0) * q, A((0, fy - 0.02 * ftall, fz + ftall * h))
        put("rope", tube([tack, headp], [0.022, 0.018], 4))
        clew = A((0.35, fy + (tack[1] - fy) * 0.16 + 0.4, tack[2] + ftall * (0.06 if q > 0.9 else 0.02) + 0.4))
        tri(tack + (headp - tack) * 0.93, tack + (headp - tack) * 0.05, clew, 0.55, "sail")
    put("rope", tube([b1, head + (0, 0, -0.35)], [0.022, 0.022], 4))
    for a, b in zip(range(len(tops)), range(1, len(tops))):
        put("rope", tube([tops[a] - (0, 0, 0.6), tops[b] - (0, 0, 0.09 * k.masts[b][1])], [0.018, 0.018], 4), tube([(0, k.y(k.masts[a][0]), float(k.floor(k.masts[a][0])) + 0.8), (0, k.y(k.masts[b][0]), float(k.floor(k.masts[b][0])) + k.masts[b][1] * 0.45)], [0.028, 0.028], 4))
    put("rope", tube([tops[-1] - (0, 0, 0.5), k.point(0, float(k.wall(0)) + crown, 0, 1) * (0, 1, 1)], [0.018, 0.018], 4))
    # the flag, at the top of the tallest
    f = tops[big]
    put("gilt", tube([f - (0, 0, 0.05), f + (0, 0, 0.06), f + (0, 0, 0.18), f + (0, 0, 0.24)], [0.05, 0.12, 0.10, 0.01], 8))
    fw, fh = 0.085 * L + 0.9, (0.085 * L + 0.9) * 0.64
    u, v = np.meshgrid(np.linspace(0, 1, 9 if low else 25), np.linspace(0, 1, 5 if low else 13), indexing="ij")
    cloth.append(("flag", np.stack([0.16 * np.sin(u * 7.5 - v * 1.2) * u ** 0.6 * fw * 0.45, f[1] + 0.05 + u * fw * 0.95, f[2] - 0.12 - v * fh - 0.10 * u * fw * u], 2), np.stack([u, 1 - v], 2)))

    for i, f in enumerate(tops):
        if i != big:
            put("gilt", bead(f + (0, 0, 0.08), (0.07, 0.07, 0.09)))
            u, v = np.meshgrid(np.linspace(0, 1, 9 if low else 29), np.linspace(0, 1, 3), indexing="ij")
            fl = 0.10 * L
            cloth.append(("sail", np.stack([0.10 * fl * np.sin(u * 9 + i) * u, f[1] + 0.05 + u * fl, f[2] - 0.05 - (0.16 + (v - 0.5) * 0.30 * (1 - u)) - 0.05 * fl * u * u], 2), np.stack([0.2 + 0.05 * u, 0.4 + v * 0.05], 2)))

    # ---- into Blender
    obs = []
    def dark(q):
        """Wet and weedy at the waterline, dark below it."""
        under, weed = smooth(0.24, 0.05, q[2])[:, None], (smooth(0.62, 0.20, q[2] + 0.10 * noise(q, 0.25, 5)))[:, None]
        return (1 - 0.30 * weed) * (1 - 0.48 * under) * (1 - weed * A((0.30, 0.02, 0.22)))
    for group, mats, size in (("hull", ("hull", "stripe", "trim"), 2048), ("inside", ("deck", "panel", "mast"), 2048)):
        made = [solid(m, *pile(parts[m]), 0, m, dark if m in ("hull", "trim") and group == "hull" else None, shade=m == "mast") for m in mats]
        o = merge(group, made)
        obs.append((o, 512 if low else {"sloop": 2048, "brig": 3072, "galleon": 4096}[kind]))
    plain = [solid(m, *pile(parts[m]), 0, m, shade=m in ("mast", "rope", "iron", "gilt", "lamp")) for m in ("rope", "iron", "gilt", "pane", "lamp") if m in parts]
    fittings = merge("fittings", plain)
    names = {}
    for name, g, uv in cloth:
        names.setdefault(name, []).append((g, uv))
    sails = []
    for name, gs in names.items():
        v, t, w, n = [], [], [], 0
        for g, uv in gs:
            for flip in (False, True):
                a, b = sheet(g, flip)
                v.append(a); t.append(b + n); w.append(uv.reshape(-1, 2)); n += len(a)
        v, t, w = np.vstack(v), np.vstack(t), np.vstack(w)
        o = solid(name, v, t, 0, name)
        layer = o.data.uv_layers.new(name="UVMap")
        idx = np.empty(len(o.data.loops), np.int32); o.data.loops.foreach_get("vertex_index", idx)
        layer.data.foreach_set("uv", w[idx].ravel().astype(np.float32))
        sails.append(o)
    sails = merge("sails", sails)
    return k, obs, [fittings, sails], walk, head, beak


def paint_planks(ob, size):
    """Bakes planks, their joints, grain and the shadow in the corners into a picture, and the planks' edges into another."""
    for o in bpy.context.selected_objects:
        o.select_set(False)
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(50), island_margin=0.0015, scale_to_bounds=False)
    bpy.ops.object.mode_set(mode="OBJECT")
    sizes = {"colour": size, "normal": size if size < 2048 else size * 2 // 3 // 4 * 4}
    pics = {q: bpy.data.images.new(f"{ob.name}_{q}", sizes[q], sizes[q], alpha=False, is_data=(q == "normal")) for q in ("colour", "normal")}
    real = [s.material for s in ob.material_slots]
    for kind in ("colour", "normal"):
        for slot, m in zip(ob.material_slots, real):
            b = m.copy(); slot.material = b
            N, K = b.node_tree.nodes, b.node_tree.links
            def math_(op, a, c=None, d=None):
                x = N.new("ShaderNodeMath"); x.operation = op
                for i, q in enumerate((a, c, d)):
                    if q is None: continue
                    if isinstance(q, (int, float)): x.inputs[i].default_value = q
                    else: K.new(q, x.inputs[i])
                return x.outputs[0]
            pic = N.new("ShaderNodeTexImage"); pic.image = pics[kind]; N.active = pic
            co = N.new("ShaderNodeTexCoord"); sep = N.new("ShaderNodeSeparateXYZ"); K.new(co.outputs["Object"], sep.inputs[0])
            x, y, z = sep.outputs
            flat = m.name.split(".")[0] in ("deck",)
            wide = 0.19 if flat else 0.23 if m.name.startswith(("hull", "stripe")) else 0.30
            across = math_("DIVIDE", x if flat else z, wide)
            row = math_("FLOOR", across)
            rnd = N.new("ShaderNodeTexWhiteNoise"); rnd.noise_dimensions = "1D"; K.new(row, rnd.inputs["W"])
            along = math_("ADD", math_("DIVIDE", y, 4.2), math_("MULTIPLY", rnd.outputs["Value"], 7.0))
            cell = N.new("ShaderNodeTexWhiteNoise"); cell.noise_dimensions = "2D"
            comb = N.new("ShaderNodeCombineXYZ"); K.new(row, comb.inputs[0]); K.new(math_("FLOOR", along), comb.inputs[1]); K.new(comb.outputs[0], cell.inputs["Vector"])
            seam = math_("ABSOLUTE", math_("SUBTRACT", math_("FRACT", across), 0.5))
            butt = math_("ABSOLUTE", math_("SUBTRACT", math_("FRACT", along), 0.5))
            gap = math_("MULTIPLY", math_("SMOOTHSTEP" if False else "LESS_THAN", seam, 0.462), math_("LESS_THAN", butt, 0.4965))
            grain = N.new("ShaderNodeTexNoise"); grain.inputs["Scale"].default_value = 9; grain.inputs["Detail"].default_value = 6
            mp = N.new("ShaderNodeMapping"); mp.inputs["Scale"].default_value = (2.2, 2.2, 0.16) if m.name.startswith("mast") else (2.2, 0.16, 2.2); K.new(co.outputs["Object"], mp.inputs[0]); K.new(mp.outputs[0], grain.inputs["Vector"])
            wear = N.new("ShaderNodeTexNoise"); wear.inputs["Scale"].default_value = 0.8; wear.inputs["Detail"].default_value = 4; K.new(co.outputs["Object"], wear.inputs["Vector"])
            nail = math_("ADD", math_("POWER", math_("MULTIPLY", math_("SUBTRACT", butt, 0.486), 4.2), 2), math_("POWER", math_("MULTIPLY", math_("SUBTRACT", seam, 0.25), wide), 2))
            nail = math_("LESS_THAN", nail, 0.011 ** 2)
            trim = m.name.startswith(("trim", "mast"))
            if kind == "colour":
                ao = N.new("ShaderNodeAmbientOcclusion"); ao.inputs["Distance"].default_value = 0.9; ao.samples = 10
                paint = N.new("ShaderNodeVertexColor"); paint.layer_name = "paint"
                v = math_("MULTIPLY_ADD", ao.outputs["AO"], 0.62, 0.38)
                v = math_("MULTIPLY", v, math_("MULTIPLY_ADD", grain.outputs[0], 0.50, 0.72))
                v = math_("MULTIPLY", v, math_("MULTIPLY_ADD", wear.outputs[0], 0.36, 0.80))
                if not trim:
                    v = math_("MULTIPLY", v, math_("MULTIPLY_ADD", cell.outputs["Value"], 0.26, 0.85))
                    v = math_("MULTIPLY", v, math_("MULTIPLY_ADD", gap, 0.62, 0.38))
                    v = math_("MULTIPLY", v, math_("MULTIPLY_ADD", nail, -0.45, 1.0))
                if m.name.startswith(("hull", "stripe")):
                    # rain and rust run down her
                    run = N.new("ShaderNodeTexNoise"); run.inputs["Scale"].default_value = 3; run.inputs["Detail"].default_value = 5
                    mr = N.new("ShaderNodeMapping"); mr.inputs["Scale"].default_value = (1.6, 1.6, 0.14); K.new(co.outputs["Object"], mr.inputs[0]); K.new(mr.outputs[0], run.inputs["Vector"])
                    v = math_("MULTIPLY", v, math_("MINIMUM", math_("MULTIPLY_ADD", run.outputs[0], 1.1, 0.50), 1.06))
                if FINE:
                    # edges rubbed pale
                    rub = N.new("ShaderNodeAmbientOcclusion"); rub.inside = True; rub.only_local = True; rub.inputs["Distance"].default_value = 0.035; rub.samples = 6
                    v = math_("MULTIPLY", v, math_("MULTIPLY_ADD", math_("SUBTRACT", 1.0, rub.outputs["AO"]), 0.42, 1.0))
                sc = N.new("ShaderNodeVectorMath"); sc.operation = "SCALE"; K.new(paint.outputs["Color"], sc.inputs[0]); K.new(math_("MULTIPLY", v, 0.86), sc.inputs["Scale"])
                em = N.new("ShaderNodeEmission"); K.new(sc.outputs[0], em.inputs["Color"])
                K.new(em.outputs[0], next(o for o in N if o.type == "OUTPUT_MATERIAL").inputs["Surface"])
            else:
                bu = N.new("ShaderNodeBump"); bu.inputs["Strength"].default_value = 0.55; bu.inputs["Distance"].default_value = 0.012
                K.new(math_("ADD", grain.outputs[0] if trim else math_("MINIMUM", math_("MULTIPLY", math_("SUBTRACT", 0.5, seam), 13.0), 1.0), math_("MULTIPLY", grain.outputs[0], 0.35)), bu.inputs["Height"])
                K.new(bu.outputs[0], N["Principled BSDF"].inputs["Normal"])
        bpy.context.scene.cycles.samples = 8 if kind == "colour" else 1
        bpy.ops.object.bake(type="EMIT" if kind == "colour" else "NORMAL", margin=4)
        for slot, m in zip(ob.material_slots, real):
            old = slot.material; slot.material = m; bpy.data.materials.remove(old)
        n_ = sizes[kind]
        px = np.empty(n_ * n_ * 4, np.float32); pics[kind].pixels.foreach_get(px); px = px.reshape(n_, n_, 4)
        near = ndimage.distance_transform_edt(px[..., :3].max(2) < 0.004, return_distances=False, return_indices=True)
        pics[kind].pixels.foreach_set(px[near[0], near[1]].ravel()); pics[kind].update(); pics[kind].pack()
    for slot, m in zip(ob.material_slots, real):
        b = m.copy(); b.name = f"{ob.name}:{m.name.split('.')[0]}"; slot.material = b
        N, K = b.node_tree.nodes, b.node_tree.links
        p = N["Principled BSDF"]
        a = N.new("ShaderNodeTexImage"); a.image = pics["colour"]
        x = N.new("ShaderNodeMix"); x.data_type = "RGBA"; x.blend_type = "MULTIPLY"; x.inputs[0].default_value = 1; x.inputs[7].default_value = p.inputs["Base Color"].default_value
        K.new(a.outputs[0], x.inputs[6]); K.new(x.outputs[2], p.inputs["Base Color"])
        c = N.new("ShaderNodeTexImage"); c.image = pics["normal"]
        nm = N.new("ShaderNodeNormalMap"); K.new(c.outputs[0], nm.inputs["Color"]); K.new(nm.outputs[0], p.inputs["Normal"])


def start():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.engine, bpy.context.scene.cycles.device = "CYCLES", "CPU"


def export(name):
    bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, f"../game/data/{name}.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=90, export_animations=False, export_vertex_color="NONE")


def solid_file(kind, k, walk, beak):
    v, t = pile(walk)
    t = np.array([q for q in t if np.linalg.norm(np.cross(v[q[1]] - v[q[0]], v[q[2]] - v[q[0]])) > 1e-5])
    side = float(k.at(k.tg, float(k.main(k.tg))))
    with open(os.path.join(HERE, f"../game/data/ship_{kind}.txt"), "w") as f:
        f.write(f"// What's solid aboard the {kind}, from blender/ship.py. m: long, half wide, the gate (y, deck height), the figure's place (y, z), the wheel (y, deck height), the stairs (x, y)\n")
        f.write("m " + " ".join(f"{q:.3f}" for q in (k.L, side, k.y(k.tg), float(k.main(k.tg)), beak[1], beak[2], k.y(k.tq * 0.60) - 0.9, float(k.main(k.tq * 0.6)) + k.quarter + 0.05, k.stair(k.tq, k.quarter), k.y(k.tq))) + "\n")
        f.writelines(f"v {a:.3f} {b:.3f} {c:.3f}\n" for a, b, c in v)
        f.writelines(f"t {a} {b} {c}\n" for a, b, c in t)


def ship(kind, low):
    start()
    k, obs, rest, walk, head, beak = build(kind, low)
    for o in rest:
        o.hide_render = True
    for o, size in obs:
        paint_planks(o, 1024 if "--quick" in sys.argv and not low else size)
    for o in rest:
        o.hide_render = False
    print(kind, "low" if low else "full", {o.name: len(o.data.polygons) for o in bpy.data.objects}, flush=True)
    export(f"ship_{kind}" + ("_low" if low else ""))
    if not low:
        solid_file(kind, k, walk, beak)
        bpy.ops.file.pack_all()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, f"ship_{kind}.blend"), compress=True)


# ---- figures for the bow: about a metre and a half, facing +y, held by the beak at the origin ----

def serpent(p):
    line = [(0, -0.35, -0.42), (0, -0.05, -0.28), (0, 0.16, 0.02), (0, 0.10, 0.36), (0, 0.02, 0.62), (0, 0.16, 0.86), (0, 0.36, 0.86)]
    r = [0.17, 0.18, 0.17, 0.145, 0.125, 0.125, 0.12]
    d = rod(p, line[0], line[1], r[0], r[1])
    for i in range(1, 6):
        d = join(d, rod(p, line[i], line[i + 1], r[i], r[i + 1]), 0.05)
    q = mirror(p)
    d = join(d, rod(q, (0, 0.34, 0.88), (0, 0.66, 0.80), 0.115, 0.060), 0.05)
    d = join(d, rod(q, (0, 0.34, 0.76), (0, 0.58, 0.68), 0.070, 0.036), 0.03)
    d = cut(d, rod(q, (0, 0.72, 0.75), (0.05, 0.42, 0.77), 0.022, 0.012), 0.012)
    d = join(d, egg(q, (0.075, 0.42, 0.925), (0.035, 0.05, 0.035)), 0.02)
    d = join(d, rod(q, (0.07, 0.30, 0.95), (0.13, 0.06, 1.10), 0.035, 0.008), 0.02)
    crest = np.maximum(np.abs(p[0]) - 0.022, egg(p, (0, -0.02, 0.44), (0.30, 0.20 + 0.03 * np.sin(p[2] * 38), 0.56)))
    return join(d, crest, 0.02) + 0.006 * np.sin(p[2] * 60 + p[1] * 25) * (p[2] < 0.8)

def fish(p):
    q = mirror(p)
    d = join(rod(q, (0, -0.55, -0.30), (0, 0.05, 0.10), 0.16, 0.25), rod(q, (0, 0.05, 0.10), (0, 0.62, 0.36), 0.25, 0.085), 0.08)
    d = join(d, rod(q, (0, 0.10, -0.04), (0, 0.42, 0.13), 0.13, 0.06), 0.05)
    d = cut(d, rod(q, (0, 0.62, 0.18), (0.17, 0.20, 0.11), 0.035, 0.018), 0.02)
    d = cut(d, rod(q, (0.24, -0.08, 0.16), (0.23, -0.02, -0.02), 0.014), 0.01)
    d = cut(d, rod(q, (0.23, -0.16, 0.12), (0.22, -0.10, -0.06), 0.014), 0.01)
    d = join(d, egg(q, (0.135, 0.33, 0.30), (0.03, 0.04, 0.03)), 0.012)
    fin = np.maximum(np.abs(p[0]) - 0.03, np.maximum(-(p[2] - 0.02 - 0.7 * (p[1] + 0.25)) + 0 * p[1], np.maximum(p[2] - 0.62 - 0.5 * (p[1] + 0.2), np.abs(p[1] + 0.20) - 0.24)))
    d = join(d, np.maximum(fin, 0.1 - p[2]), 0.03)
    return join(d, np.maximum(egg(q, (0.36, -0.12, -0.10), (0.26, 0.15, 0.035)), -1), 0.04)

def gull(p):
    q = mirror(p)
    d = join(egg(q, (0, -0.10, 0.05), (0.19, 0.40, 0.21)), rod(q, (0, 0.12, 0.14), (0, 0.32, 0.46), 0.13, 0.09), 0.08)
    d = join(d, egg(q, (0, 0.36, 0.54), (0.105, 0.14, 0.11)), 0.04)
    d = join(d, rod(q, (0, 0.44, 0.54), (0, 0.66, 0.50), 0.045, 0.016), 0.02)
    d = join(d, rod(q, (0, 0.65, 0.50), (0, 0.67, 0.45), 0.018, 0.008), 0.01)
    a = q[0] / 0.95
    wing = np.maximum(np.abs(q[2] - (0.12 + 0.55 * np.sqrt(np.clip(a, 0, 1)) - 0.10 * a)) - (0.045 - 0.022 * a), np.maximum(q[0] - 0.95, np.abs(q[1] + 0.12 + 0.46 * a ** 1.4) - (0.24 - 0.10 * a) - 0.020 * np.abs(np.sin(q[0] * 18))))
    d = join(d, wing, 0.05)
    return join(d, egg(q, (0.07, 0.42, 0.58), (0.018, 0.022, 0.018)), 0.006)

def kraken(p):
    q = mirror(p)
    d = join(egg(p, (0, -0.02, 0.52), (0.26, 0.30, 0.36)), egg(p, (0, 0.10, 0.16), (0.21, 0.21, 0.18)), 0.08)
    d = join(d, egg(q, (0.13, 0.24, 0.24), (0.05, 0.05, 0.06)), 0.02)
    for i, (x, y) in enumerate([(0.10, 0.26), (0.24, 0.12), (0.26, -0.08), (0.12, -0.24)]):
        n = 9
        t = np.linspace(0, 1, n)
        px = x + x * 1.4 * t + 0.10 * np.sin(t * 6 + i) * t
        py = y + (y * 1.0 + 0.10) * t + 0.10 * np.cos(t * 7 + i * 2) * t
        pz = 0.06 - 0.62 * t + 0.42 * t ** 3
        r = 0.075 * (1 - t) ** 0.8 + 0.014
        for j in range(n - 1):
            d = join(d, rod(q, (px[j], py[j], pz[j]), (px[j + 1], py[j + 1], pz[j + 1]), r[j], r[j + 1]), 0.02)
    return d

def ram(p):
    q = mirror(p)
    d = join(rod(q, (0, -0.50, -0.25), (0, 0.02, 0.16), 0.20, 0.17), rod(q, (0, 0.02, 0.24), (0, 0.46, 0.10), 0.165, 0.085), 0.07)
    d = join(d, egg(q, (0, 0.05, 0.32), (0.13, 0.16, 0.10)), 0.05)
    d = join(d, egg(q, (0.115, 0.20, 0.27), (0.03, 0.045, 0.03)), 0.015)
    d = cut(d, rod(q, (0, 0.56, 0.06), (0.07, 0.36, 0.06), 0.012), 0.012)
    d = cut(d, egg(q, (0.035, 0.53, 0.14), (0.014, 0.025, 0.012)), 0.008)
    for j in range(22):
        t0, t1 = j / 22, (j + 1) / 22
        f = lambda t: (0.10 + 0.30 * t ** 0.8, 0.04 - 0.05 + (0.25 - 0.13 * t) * math.sin(0.4 - t * 6.6) * 1.0, 0.24 + (0.25 - 0.13 * t) * math.cos(0.4 - t * 6.6) * 0.9)
        d = join(d, rod(q, f(t0), f(t1), 0.075 * (1 - t0) + 0.016, 0.075 * (1 - t1) + 0.016), 0.012)
    return d + 0.004 * np.sin(np.hypot(q[1], q[2] - 0.24) * 0 + np.arctan2(q[2] - 0.24, q[1]) * 26) * (q[0] > 0.17)

def figures(low):
    start()
    obs = []
    for f in (serpent, fish, gull, kraken, ram):
        name = {"fish": "shark"}.get(f.__name__, f.__name__)
        o = clay(name, f, (-1.05, -0.95, -0.85), (1.05, 0.85, 1.25), 0.020 if low else 0.011, 900 if low else 9000, "figure", None, 2)
        o.name = name
        obs.append(o)
    LOOKS["figure"] = (*LOOKS["figure"][:3], "leather")
    for o in obs:
        for q in obs:
            q.hide_render = q is not o
        bake(o, 256 if low else 512)
    for o in obs:
        o.hide_render = False
    print("figures", {o.name: len(o.data.polygons) for o in obs}, flush=True)
    export("figures" + ("_low" if low else ""))
    if not low:
        bpy.ops.file.pack_all()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "figures.blend"), compress=True)


if __name__ == "__main__":
    want = [a for a in sys.argv[1:] if not a.startswith("-")] or [*KINDS, "figures"]
    for w in want:
        if "--solid" in sys.argv:       # only what's solid aboard
            start()
            k, _, _, walk, _, beak = build(w, True)
            solid_file(w, k, walk, beak)
            continue
        for low in (False,) if "--quick" in sys.argv else (False, True):
            figures(low) if w == "figures" else ship(w, low)
