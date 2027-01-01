"""The trees: broad ones in three shapes, a pine, and palms in three. First their sprays (a twig of leaves, a bough of
needles, a palm's frond), modelled leaf by leaf and looked at from straight above; then the trees, which carry those sprays
on trunks and limbs of their own.

    python3 blender/trees.py      -> game/data/trees.glb, game/data/surfaces/Sprays*.jpg, Mass*.jpg, Bark*.jpg

Every tree is 1 tall, its foot at 0. Names: <tree>_<part>_<how near>: broad0..2, pine, palm0..2; spray, mass, bark; near
(a strong card, close by), low (a laptop, close by), far. All of it is our own.
"""
import math, os, random, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import numpy as np
from mathutils import Matrix, Vector, noise
from PIL import Image
import surfaces as S

DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'game', 'data')
TAU = math.tau

# ---- sprays ----

def leaf(p, c, way, up, long, wide, key, fold=0.25, droop=0.2):
    way, up = way.normalized(), up.normalized()
    side = way.cross(up).normalized()
    up = side.cross(way)
    v = []
    for t, s in ((0, 0.06), (0.16, 0.66), (0.38, 1.0), (0.66, 0.78), (0.86, 0.38), (1.0, 0.02)):
        for e in (-1, 0, 1): v.append(tuple(c + way * long * t + side * e * wide * s + up * (abs(e) * s * wide * fold - droop * long * t * t)))
    p.add(v, [(a * 3 + e, a * 3 + e + 1, a * 3 + e + 4, a * 3 + e + 3) for a in range(5) for e in range(2)], key)

def twig(p, a, b, r, key):
    d = (b - a).normalized(); s = d.cross(Vector((0, 0, 1))).normalized(); u = s.cross(d)
    v = [tuple(q + (s * math.cos(t * TAU / 6) + u * math.sin(t * TAU / 6)) * rr) for q, rr in ((a, r), (b, r * 0.7)) for t in range(6)]
    p.add(v, [(t, (t + 1) % 6, 6 + (t + 1) % 6, 6 + t) for t in range(6)], key)

def broad_spray(r):
    """A branch's end: twigs to both sides, leaves all along them."""
    p = S.Pile(1, False)
    def along(a, d, long, depth):
        n = max(4, int(long / 0.045))
        q = a.copy()
        for i in range(n):
            t = i / n
            d2 = (d + Vector((r.gauss(0, 0.06), r.gauss(0, 0.06), 0))).normalized()
            e = q + d2 * long / n
            twig(p, q, e, 0.0065 * (1 - 0.6 * t) * (0.6 if depth else 1), (0.5, 0.2, 0))
            for s in (-1, 1):
                if r.random() < 0.95:
                    a_ = math.atan2(d2.y, d2.x) + s * r.uniform(0.5, 1.15)
                    l = r.uniform(0.085, 0.125) * (1 - 0.25 * t)
                    leaf(p, e + Vector((0, 0, r.uniform(0, 0.05))), Vector((math.cos(a_), math.sin(a_), r.uniform(-0.25, 0.35))), Vector((r.gauss(0, 0.45), r.gauss(0, 0.45), 1)), l, l * r.uniform(0.26, 0.33), (1.0, r.random(), t))
            if depth == 0 and i in (3, 5, 7, 9, 11, 13):
                s = 1 if i % 4 == 1 else -1
                b = math.atan2(d2.y, d2.x) + s * r.uniform(0.65, 0.95)
                along(e, Vector((math.cos(b), math.sin(b), 0)), r.uniform(0.27, 0.33) * (1.1 - 0.5 * t), 1)
            q, d = e, d2
        leaf(p, q, d, Vector((0, 0, 1)), 0.11, 0.033, (1.0, r.random(), 1.0))
    along(Vector((0.5, 0.02, 0)), Vector((0, 1, 0)), 0.84, 0)
    return p

def pine_spray(r):
    """A pine's bough: twigs to both sides, longest a third of the way out, all set about with needles."""
    p = S.Pile(1, False)
    def needles(a, b, n, long):
        d = (b - a).normalized()
        for i in range(n):
            q = a.lerp(b, r.random())
            s = r.choice((-1, 1)); t = math.atan2(d.y, d.x) + s * r.uniform(0.35, 1.0)
            w = Vector((math.cos(t), math.sin(t), r.uniform(-0.2, 0.9))).normalized()
            l, h = long * r.uniform(0.7, 1.15), 0.0030
            side = w.cross(Vector((0, 0, 1))).normalized() * h
            e = q + w * l
            p.add([tuple(q - side), tuple(q + side), tuple(e + side * 0.3), tuple(e - side * 0.3)], [(0, 1, 2, 3)], (1.0, r.random(), (q - Vector((0.5, 0, 0))).length))
    a = Vector((0.5, 0.01, 0)); b = Vector((0.5, 0.90, 0))
    twig(p, a, b, 0.010, (0.5, 0.2, 0))
    needles(a.lerp(b, 0.1), b, 900, 0.065)
    for i in range(15):
        t = 0.05 + 0.72 * i / 15
        for s in (-1, 1):
            o = a.lerp(b, t + r.uniform(-0.015, 0.015))
            l = 0.50 * math.sin(math.pi * min(1, (t + 0.12) * 0.92)) ** 0.8 * r.uniform(0.85, 1.05)
            l = min(l, 0.47)
            w = Vector((s * 0.80, 0.60, r.uniform(-0.05, 0.12))).normalized()
            e = o + w * l
            twig(p, o, e, 0.005, (0.5, 0.2, 0))
            needles(o, e, int(1500 * l), 0.055)
            for k in range(int(l / 0.11)):
                m = o.lerp(e, (k + 1) * 0.11 / l); z = r.choice((-1, 1))
                w2 = (Matrix.Rotation(z * 0.6, 3, 'Z') @ w); f = m + w2 * 0.11
                needles(m, f, 90, 0.045)
    return p

def palm_spray(r):
    """A palm's frond: a rib up the middle, long leaflets off both sides."""
    p = S.Pile(1, False)
    a, b = Vector((0.5, 0.0, 0.02)), Vector((0.5, 0.80, 0.02))
    twig(p, a, b, 0.016, (0.5, 0.9, 0))
    n = 46
    for i in range(n):
        t = 0.06 + 0.92 * i / n
        for s in (-1, 1):
            l = 0.50 * (math.sin(math.pi * min(1.0, 0.18 + 0.80 * t)) ** 0.55) * r.uniform(0.9, 1.03)
            w = Vector((s * 1.0, 0.42 + 0.75 * t, r.uniform(-0.12, 0.10)))
            l = min(l, 0.485 * w.length)
            leaf(p, a.lerp(b, t), w, Vector((s * 0.5, r.gauss(0, 0.2), 1)), l, 0.0125, (1.0, r.random(), t), fold=0.6, droop=0.05)
    return p

def shoot(p):
    S.clean()
    z, k, ao = p.shoot(samples=64, reach=0.12)
    return z, k, ao

def bleed(c, a):
    """Colour carried out past the edges, so nothing dark shows round a leaf."""
    w = a[..., None].astype(float); out = c * w
    for s in (2, 6, 20, 60):
        g = S.blur(w[..., 0], s)
        m = np.stack([S.blur((c * w)[..., i], s) for i in range(3)], -1) / np.maximum(g, 1e-4)[..., None]
        fill = (w[..., 0] < 0.5) & (out.sum(-1) == 0) & (g > 0.02)
        out[fill] = m[fill]
    out[out.sum(-1) == 0] = (c * w).sum((0, 1)) / max(w.sum(), 1)
    return np.clip(out, 0, 1)

def pictures():
    tiles = []
    for k, (make, seed) in enumerate(((broad_spray, 21), (pine_spray, 22), (palm_spray, 23), (broad_spray, 27))):
        z, key, ao = shoot(make(random.Random(seed)))
        a = (key[..., 0] > 0.3).astype(float)
        wood = np.clip(1 - np.abs(key[..., 0] - 0.5) * 8, 0, 1) * (key[..., 1] < 0.5)
        # as light, not as colour: each tree has its own (a little yellower where it's lighter)
        l = (0.62 + 0.42 * key[..., 1] + 0.16 * key[..., 2]) * (0.35 + 0.65 * ao)
        c = np.stack([l * (0.95 + 0.25 * (key[..., 1] - 0.5)), l, l * (0.92 - 0.2 * (key[..., 1] - 0.5))], -1)
        c = S.lerp(c, np.array((0.75, 0.45, 0.45)) * (0.5 + 0.5 * ao[..., None]), wood)
        tiles.append((np.clip(c, 0, 1), a))
        print('spray', k, 'covers', a.mean().round(2), flush=True)
    full = [(bleed(c, a), a) for c, a in tiles]
    n = S.N
    sheet, mask = np.zeros((n * 2, n * 2, 3)), np.zeros((n * 2, n * 2))
    for k, (c, a) in enumerate(full):
        y, x = k // 2 * n, k % 2 * n
        sheet[y:y + n, x:x + n], mask[y:y + n, x:x + n] = c, a
    im, al = Image.fromarray((sheet * 255).astype(np.uint8)), Image.fromarray((mask * 255).astype(np.uint8))
    for size, tail in ((2048, ''), (1024, '_low')):
        im.resize((size, size), Image.LANCZOS).save(f'{S.OUT}/Sprays{tail}.jpg', quality=88)
        al.resize((size, size), Image.BOX).save(f'{S.OUT}/SpraysA{tail}.jpg', quality=90)
    # the thick of a crown: leaves on leaves, no gaps
    S.clean()
    z, c, ao = S.leaf()
    l = (c @ np.array((0.3, 0.6, 0.1))) * (0.35 + 0.65 * ao)
    l = l / l.mean() * 0.50
    m = Image.fromarray((np.clip(np.stack([l * 0.97, l, l * 0.9], -1), 0, 1) * 255).astype(np.uint8))
    m.resize((1024, 1024)).save(f'{S.OUT}/Mass.jpg', quality=86); m.resize((256, 256), Image.LANCZOS).save(f'{S.OUT}/Mass_low.jpg', quality=88)
    # bark: ridges up the trunk that part and meet again
    w = S.warp(S.spread(201, 1.5, ax=5.0, ay=0.6, low=4), 5 * S.spread(202, 2.4, low=2), 0 * z)
    ridge = 1 - np.minimum(1, np.abs(w) * 1.15)
    plates = S.step(0.55, 0.95, ridge)
    grit = S.spread(203, 1.0, ax=1.6, ay=0.8, low=10)
    h = -0.030 * S.blur(plates, 2) + 0.003 * grit
    c = S.tone(0.5 + 0.2 * S.spread(204, 1.6), (0.33, 0.26, 0.20), (0.42, 0.34, 0.27), (0.47, 0.41, 0.35)) * (1 + 0.10 * grit)[..., None]
    c = S.lerp(c, (0.13, 0.095, 0.07), 0.9 * plates)
    c = S.lerp(c, (0.34, 0.37, 0.22), 0.45 * S.lichen(205, 0.25))
    dx, dy = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) / (2 / n), (np.roll(h, -1, 0) - np.roll(h, 1, 0)) / (2 / n)
    nn = np.stack([-dx, dy, np.ones_like(h)], -1); nn /= np.linalg.norm(nn, axis=-1, keepdims=True)
    lit = np.clip(1 + 0.5 * (nn @ np.array([-0.6, 0.3, 0.6]) / 0.6 - 1), 0.5, 1.5)[..., None]
    Image.fromarray((np.clip(c, 0, 1) * 255).astype(np.uint8)).save(f'{S.OUT}/Bark.jpg', quality=88)
    Image.fromarray(((nn * 0.5 + 0.5) * 255).astype(np.uint8)).save(f'{S.OUT}/Bark_n.jpg', quality=90, subsampling=0)
    Image.fromarray((np.clip(c * lit, 0, 1) * 255).astype(np.uint8)).resize((256, 256), Image.LANCZOS).save(f'{S.OUT}/Bark_low.jpg', quality=88)

# ---- trees ----

class Mesh:
    def __init__(self): self.v, self.n, self.t, self.f = [], [], [], []
    def put(self, v, n, t, f):
        b = len(self.v); self.v += v; self.n += n; self.t += t; self.f += [tuple(b + i for i in q) for q in f]

def tube(m, line, r, sides, round_=1.0, tall=0.25, turn=False):
    """A limb along a line. Its bark: once round per `round_`, `tall` of the tree's height per repeat up it."""
    line = [Vector(p) for p in line]
    along = 0.0; v, n, t, f = [], [], [], []
    side = None
    for i, p in enumerate(line):
        d = (line[min(i + 1, len(line) - 1)] - line[max(i - 1, 0)]).normalized()
        if i: along += (p - line[i - 1]).length
        side = (side - d * side.dot(d)).normalized() if side else d.cross(Vector((0.3, 1, 0.1))).normalized()
        up = d.cross(side)
        for k in range(sides + 1):
            a = k / sides * TAU; o = side * math.cos(a) + up * math.sin(a)
            v.append(tuple(p + o * r(i / (len(line) - 1), a))); n.append(tuple(o))
            uv = (k / sides * round_, along / tall); t.append((uv[1], uv[0]) if turn else uv)
    for i in range(len(line) - 1):
        for k in range(sides):
            a = i * (sides + 1) + k; f.append((a, a + 1, a + sides + 2, a + sides + 1))
    m.put(v, n, t, f)

TILE = {'a': (0, 0), 'pine': (1, 0), 'palm': (0, 1), 'b': (1, 1)}
def uv(tile, x, y):
    """A place on a spray: x across 0 to 1, y from its stalk to its tip. (The picture's top is 1 in Blender.)"""
    i, j = TILE[tile]; e = 0.004
    return ((i + e + x * (1 - 2 * e)) / 2, 1 - (j + 1 - e - y * (1 - 2 * e)) / 2)

def card(m, tile, foot, way, up, long, wide, normal, rows=2, droop=0.0, fold=0.0, flip=False):
    """A spray on a bent card. `normal(p)`: how it's lit there."""
    way = Vector(way).normalized(); side = way.cross(Vector(up)).normalized(); up = side.cross(way)
    v, n, t, f = [], [], [], []
    xs = (-1, 0, 1) if fold else (-1, 1)
    for i in range(rows + 1):
        s = i / rows
        for x in xs:
            p = Vector(foot) + way * long * s + side * x * wide / 2 - up * abs(x) * fold * wide - Vector((0, 0, 1)) * droop * long * s * s
            v.append(tuple(p)); n.append(tuple(normal(p))); t.append(uv(tile, (1 - x if flip else 1 + x) / 2, s))
    w = len(xs)
    for i in range(rows):
        for k in range(w - 1): a = i * w + k; f.append((a, a + 1, a + w + 1, a + w))
    m.put(v, n, t, f)

LUMPS = [
    [(0.0, 0.0, 0.78, 0.22), (0.21, 0.06, 0.66, 0.18), (-0.18, 0.13, 0.67, 0.18), (-0.05, -0.21, 0.63, 0.18), (0.10, 0.20, 0.72, 0.15), (0.15, -0.14, 0.74, 0.16), (-0.20, -0.08, 0.76, 0.14)],
    [(0.03, 0.02, 0.80, 0.18), (0.30, 0.05, 0.71, 0.17), (-0.27, 0.12, 0.72, 0.18), (-0.06, -0.29, 0.69, 0.17), (0.12, 0.27, 0.73, 0.16), (0.22, -0.20, 0.75, 0.15), (-0.24, -0.16, 0.77, 0.15)],
    [(0.0, 0.0, 0.86, 0.15), (0.11, 0.05, 0.73, 0.17), (-0.13, 0.05, 0.69, 0.16), (0.02, -0.15, 0.62, 0.17), (0.13, 0.12, 0.54, 0.15), (-0.12, -0.12, 0.50, 0.14), (-0.06, 0.16, 0.79, 0.12)]]

def broad(k, how):
    r = random.Random(40 + k)
    lumps = LUMPS[k]
    spray, mass, bark = Mesh(), Mesh(), Mesh()
    lean = (0.02, -0.03, 0.01)[k]; fork = Vector((lean, 0.01, (0.42, 0.46, 0.40)[k]))
    sides = dict(near=14, low=8, far=4)[how]
    swell = lambda t, a: (0.034 * (1 - 0.60 * t) + 0.032 * max(0, 1 - t * 6.5) * (1 + 0.42 * math.cos(5 * a + k))) * (1 + 0.06 * math.sin(3 * a + 9 * t))
    line = [(0, 0, -0.05), (0, 0, 0.0), (0, 0, 0.04), (-lean * 0.5, 0.005, 0.12), (-lean * 0.7, 0.008, 0.24), (0, 0.01, 0.34), fork, (lean * 0.5, 0, 0.64)]
    tube(bark, line if how != 'far' else line[1::3] + line[-1:], swell, sides, 1.0, 0.22)
    if how != 'far':
        for i in range(6):
            a = i * TAU / 6 + k; d = Vector((math.cos(a), math.sin(a), 0)); up = Vector((0, 0, 1))
            tube(bark, [d * 0.020 + up * 0.075, d * 0.052 + up * 0.026, d * 0.085 + up * 0.006, d * 0.13 - up * 0.02], lambda t, a: 0.019 - 0.013 * t, 7 if how == 'near' else 4, 0.5, 0.22)
    for i, (x, y, z, b) in enumerate(lumps):
        if i == 0 or how == 'far': continue
        a, to = Vector((0, 0, 0.0)).lerp(fork, 0.74 + 0.06 * (i % 4)), Vector((x, y, z))
        mid = a.lerp(to, 0.45) - Vector((x, y, 0)) * 0.10 + Vector((r.gauss(0, 0.012), r.gauss(0, 0.012), 0.01))
        tube(bark, [a, a.lerp(mid, 0.5), mid, mid.lerp(to, 0.5), to], lambda t, a: 0.0165 - 0.0115 * t, 8 if how == 'near' else 4, 0.5, 0.22)
        if how == 'near':
            for j in range(4):
                d = Vector((r.gauss(0, 1), r.gauss(0, 1), r.gauss(0.2, 0.6))).normalized()
                s = mid.lerp(to, r.uniform(0.2, 0.9)); tube(bark, [s, s + d * b * 0.4, s + d * b * 0.85], lambda t, a: 0.006 - 0.0045 * t, 5, 0.3, 0.22)
    middle = Vector((0, 0, 0.58))
    for i, (x, y, z, b) in enumerate(lumps):
        c = Vector((x, y, z))
        def normal(p, c=c, b=b):
            return ((Vector(p) - c).normalized() * 0.55 + (Vector(p) - middle).normalized() * 0.75 + Vector((0, 0, 0.18))).normalized()
        # its thick, dark middle
        core = dict(near=0.60, low=0.70, far=0.90)[how]; rows, cols = dict(near=(7, 12), low=(5, 8), far=(4, 7))[how]
        v, n, t, f = [], [], [], []
        for q in range(rows + 1):
            for s in range(cols + 1):
                th, ph = q / rows * math.pi, s / cols * TAU
                d = Vector((math.sin(th) * math.cos(ph), math.sin(th) * math.sin(ph), math.cos(th)))
                g = noise.noise(Vector((math.sin(th) * math.cos(ph), math.sin(th) * math.sin(ph), d.z)) * 2.6 + c * 30)
                p = c + Vector((d.x, d.y, d.z * (0.62 if d.z < 0 else 0.84))) * b * core * (1 + 0.30 * g)
                v.append(tuple(p)); n.append(tuple(normal(p))); t.append((ph / TAU * max(1, round(b * 11)), th / math.pi * b * 6))
        for q in range(rows):
            for s in range(cols): a = q * (cols + 1) + s; f.append((a, a + cols + 1, a + cols + 2, a + 1))
        mass.put(v, n, t, f)
        many = dict(near=74, low=24, far=6)[how]
        for j in range(many):
            # spread evenly over it, fewer beneath
            h = 1 - 1.72 * (j + 0.5) / many; a = j * 2.39996 + i
            d = Vector((math.cos(a) * math.sqrt(1 - h * h), math.sin(a) * math.sqrt(1 - h * h), h))
            foot = c + Vector((d.x, d.y, d.z * (0.62 if h < 0 else 0.84))) * b * r.uniform(0.38, 0.72)
            way = (d + Vector((r.gauss(0, 0.5), r.gauss(0, 0.5), r.gauss(0.05, 0.35)))).normalized()
            up = (Vector((0, 0, 1)) + d * 0.6 + Vector((r.gauss(0, 0.5), r.gauss(0, 0.5), 0))).normalized()
            long = b * dict(near=0.74, low=0.92, far=1.1)[how] * r.uniform(0.85, 1.15)
            card(spray, 'a' if r.random() < 0.5 else 'b', foot, way, up, long, long * 0.95, normal, 2 if how != 'far' else 1, droop=0.18, flip=r.random() < 0.5)
    return dict(spray=spray, mass=mass, bark=bark)

def pine(how):
    r = random.Random(50)
    spray, mass, bark = Mesh(), Mesh(), Mesh()
    bend = lambda z: Vector((0.010 * math.sin(z * 5), 0.008 * math.sin(z * 4 + 1), z))
    tube(bark, [bend(z) for z in ((-0.05, 0.0, 0.03, 0.15, 0.4, 0.7, 0.97) if how != 'far' else (0, 0.3, 0.9))], lambda t, a: 0.026 * (1 - 0.93 * t) + 0.016 * max(0, 1 - t * 9) * (1 + 0.3 * math.cos(4 * a)), dict(near=12, low=7, far=4)[how], 1.0, 0.16)
    levels = dict(near=19, low=11, far=6)[how]
    for i in range(levels):
        f = i / (levels - 1)
        z = 0.13 + 0.80 * f ** 0.92
        reach = (0.285 * (1 - f) ** 0.82 + 0.035) * r.uniform(0.90, 1.08)
        round_ = dict(near=9, low=6, far=5)[how] - (2 if f > 0.75 and how != 'far' else 0)
        for j in range(round_):
            a = j / round_ * TAU + i * 2.4 + r.uniform(-0.2, 0.2)
            d = Vector((math.cos(a), math.sin(a), 0))
            l = reach * r.uniform(0.86, 1.12)
            tip = Vector((0, 0, 0.10 + 0.75 * f ** 2))
            n = lambda p, z=z: (Vector((p[0], p[1], 0)).normalized() * 0.62 + Vector((0, 0, 0.75))).normalized()
            card(spray, 'pine', bend(z + r.uniform(-0.012, 0.012)), d + tip, Vector((0, 0, 1)), l, l * (1.05 if how != 'far' else 1.5) + 0.02, n, dict(near=4, low=2, far=1)[how], droop=0.30 * (1 - f), fold=0.13 if how != 'far' else 0.0, flip=j % 2 == 0)
    # the top, standing up; and the dark within
    for j in range(3 if how != 'far' else 2):
        a = j / 3 * math.pi; card(spray, 'pine', bend(0.86), (0, 0, 1), (math.cos(a), math.sin(a), 0), 0.15, 0.09, lambda p: Vector((p[0] * 5, p[1] * 5, 0.8)).normalized(), 1)
    cols = dict(near=10, low=7, far=6)[how]
    wide = 0.42 if how != 'far' else 0.62
    v, n, t, f = [], [], [], []
    for q, (z, s) in enumerate(((0.16, 0.0), (0.17, 1.0), (0.45, 0.62), (0.88, 0.02))):
        for k in range(cols + 1):
            a = k / cols * TAU; b = s * 0.285 * wide * (1 + 0.2 * math.sin(3 * a + q))
            v.append((math.cos(a) * b, math.sin(a) * b, z)); n.append(tuple(Vector((math.cos(a), math.sin(a), -0.6 if q == 0 else 0.3)).normalized())); t.append((k / cols * 3, z * 5))
    for q in range(3):
        for k in range(cols): a = q * (cols + 1) + k; f.append((a, a + 1, a + cols + 2, a + cols + 1))
    mass.put(v, n, t, f)
    return dict(spray=spray, mass=mass, bark=bark)

def palm(k, how):
    r = random.Random(60 + k)
    spray, bark = Mesh(), Mesh()
    a = k * 2.1 + 0.5; lean = Vector((math.cos(a), math.sin(a), 0)) * (0.10, 0.17, 0.06)[k]
    spine = lambda t: Vector((lean.x * t * t, lean.y * t * t, t * 0.97))
    rings = dict(near=46, low=13, far=3)[how]
    line = [spine(-0.05)] + [spine(i / rings) for i in range(rings + 1)]
    def girth(t, a):
        i = round(t * (rings + 1))
        return (0.0265 * (1 - 0.35 * t) + 0.022 * max(0, 1 - t * 9)) * ((1.07 if i % 2 else 0.95) if how != 'far' else 1)
    tube(bark, line, girth, dict(near=12, low=7, far=4)[how], 1.0, 0.10, turn=True)
    top = spine(1)
    if how != 'far':
        for i in range(6):
            b = i * TAU / 6 + k; c = top + Vector((math.cos(b) * 0.027, math.sin(b) * 0.027, -0.022 - 0.010 * (i % 2)))
            s = 0.0165; rows, cols = (5, 8) if how == 'near' else (3, 5)
            v, n, t, f = [], [], [], []
            for q in range(rows + 1):
                for e in range(cols + 1):
                    th, ph = q / rows * math.pi, e / cols * TAU; d = Vector((math.sin(th) * math.cos(ph), math.sin(th) * math.sin(ph), math.cos(th)))
                    v.append(tuple(c + d * s * (1 + 0.12 * d.z))); n.append(tuple(d)); t.append((e / cols * 0.5, q / rows * 0.5))
            for q in range(rows):
                for e in range(cols): g = q * (cols + 1) + e; f.append((g, g + cols + 1, g + cols + 2, g + 1))
            bark.put(v, n, t, f)
    many = dict(near=19, low=13, far=8)[how]
    for i in range(many):
        # the young ones stand up, the old ones hang
        age = i / (many - 1); b = i * 2.39996 + k
        d = Vector((math.cos(b), math.sin(b), 0))
        rise = 1.15 - 1.35 * age
        way = (d + Vector((0, 0, rise))).normalized()
        l = (0.34 + 0.10 * math.sin(math.pi * min(1, age + 0.25))) * r.uniform(0.92, 1.06)
        n = lambda p: (((Vector(p) - top) * Vector((1, 1, 0)).length * 0).normalized() if False else (Vector((p[0] - top.x, p[1] - top.y, 0)) * 1.6 + Vector((0, 0, 0.9))).normalized())
        card(spray, 'palm', top + d * 0.010 + Vector((0, 0, 0.004)), way, Vector((0, 0, 1)) + d * 0.01, l, l * 0.52, n, dict(near=9, low=5, far=2)[how], droop=0.50 + 0.25 * age, fold=0.16 if how != 'far' else 0.10, flip=i % 2 == 0)
    return dict(spray=spray, bark=bark)

def bush(how):
    """About 1 m across each way and 0.9 tall."""
    r = random.Random(70); spray = Mesh()
    many = dict(near=44, low=18, far=7)[how]
    for i in range(many):
        h = 0.10 + 0.9 * (i + 0.5) / many; a = i * 2.39996
        d = Vector((math.cos(a) * math.sqrt(1 - h * h), math.sin(a) * math.sqrt(1 - h * h), h))
        n = lambda p: (Vector(p) * 0.9 + Vector((0, 0, 0.5))).normalized()
        l = (0.62 if how != 'far' else 0.85) * r.uniform(0.85, 1.15)
        card(spray, 'a' if i % 2 else 'b', Vector((d.x * 0.22, d.y * 0.22, 0.02 + 0.28 * h * r.random())), d + Vector((r.gauss(0, 0.15), r.gauss(0, 0.15), 0.1)), (Vector((0, 0, 1)) + d * 0.3 + Vector((r.gauss(0, 0.4), r.gauss(0, 0.4), 0))), l, l * 1.0, n, 2 if how != 'far' else 1, droop=0.15, flip=i % 3 == 0)
    return dict(spray=spray)

def build():
    S.clean()
    for name, make in [(f'broad{k}', lambda h, k=k: broad(k, h)) for k in range(3)] + [('pine', pine), ('bush', bush)] + [(f'palm{k}', lambda h, k=k: palm(k, h)) for k in range(3)]:
        for how in ('near', 'low', 'far'):
            size = {}
            for part, m in make(how).items():
                me = bpy.data.meshes.new(f'{name}_{part}_{how}')
                me.from_pydata(m.v, [], m.f)
                me.normals_split_custom_set_from_vertices(m.n)
                l = me.uv_layers.new(name='UVMap')
                l.data.foreach_set('uv', np.array([m.t[q.vertex_index] for q in me.loops], dtype=np.float32).ravel())
                o = bpy.data.objects.new(me.name, me); bpy.context.scene.collection.objects.link(o)
                size[part] = sum(len(q) - 2 for q in m.f)
            print(name, how, size, sum(size.values()), flush=True)
    bpy.ops.export_scene.gltf(filepath=f'{DATA}/trees.glb', export_format='GLB', export_materials='NONE', export_yup=True, export_normals=True, export_texcoords=True)

if __name__ == '__main__':
    if '--shapes' not in sys.argv: pictures()
    build()
