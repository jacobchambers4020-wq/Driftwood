"""The sunken temples of the East Sea, built stone by stone in code and finished in Blender. All our own designs:

    choir   The Drowned Choir: a ring of columns round a broken drum, and stone singers between them
    steps   The Stepped House: three great steps, a way in under a carved face, a high room inside
    mouth   The Angler's Mouth: a fish's head as big as a house, and you go in between the teeth
    nave    The Long Nave: arches down both sides, a roof mostly gone, the Veiled Lady at the end
    hands   The Four Hands: rising out of the sea bed with a stone moon in their fingers

    python3 temples.py [name ...] [--quick]     writes ../game/data/temple_<name>[_low].glb, temples.txt and temple_<name>.blend

Metres; the floor's at z = 0, the way in faces +y. In the files a unit is 10 m (the baking's made for small things): the game makes them
that big. Four things in each: `temple`, `bed` (the rise of sea bed it's on), `growth` (weed and coral) and `relic`.
"""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import people, ship
from ship import about, slab
A = np.array
BIG = 10.0
LOOKS.update({"stone": ((0.5, 0.5, 0.45), 0.85, 0.0, "stone"), "bed": ((0.6, 0.5, 0.36), 0.95, 0.0, "sand"), "weed": ((0.1, 0.25, 0.08), 0.6, 0.0, None), "coral": ((0.8, 0.3, 0.25), 0.7, 0.0, "stone"),
              "gleam": ((0.6, 0.95, 1.0), 0.3, 0.0, None), "relic": ((0.85, 0.58, 0.2), 0.28, 1.0, None)})
GRAIN["stone"] = (60, 0.8, 0.34); GRAIN["sand"] = (90, 0.6, 0.20)
LOW = False
rng = np.random.default_rng(1)
_c = A([(x, y, z) for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], float)

def block(c, size, turn=None, worn=0.05):
    """A cut stone, its edges worn off (a plain one for the laptop)."""
    if LOW:
        return ship.box(c, size, turn)
    ship.worn((0, 0, 0), (1, 1, 1))
    half = A(size, float) / 2
    e = min(worn, half.min() * 0.4)
    v = np.concatenate([_c * (half - e * (1 - np.eye(3)[i])) for i in range(3)])
    v = v + rng.normal(size=v.shape) * e * 0.16
    if turn is not None:
        v = v @ A(turn, float).T
    return v + A(c, float), ship._faces

def wall(a, b, z0, z1, thick, tall=0.62, long=1.5, gone=lambda t, z: False, ragged=0.0):
    """Courses of stone from a to b (x, y). `gone`: where there aren't any (how far along in metres, how high)."""
    a, b = A(a, float), A(b, float)
    d = b - a; L = np.hypot(*d); d /= L
    turn = about("z", math.atan2(d[1], d[0]))
    if LOW: tall, long = tall * 1.9, long * 1.8
    n = max(1, round((z1 - z0) / tall)); tall = (z1 - z0) / n
    out = []
    for r in range(n):
        x = 0.0 if r % 2 == 0 else -long / 2
        while x < L - 0.05:
            w = long * rng.uniform(.8, 1.2)
            s, e = max(x, 0), min(x + w, L)
            if L - e < .35: e = L
            x += w if e < L else L
            m, z = (s + e) / 2, z0 + (r + .5) * tall
            if e - s < .15 or gone(m, z) or rng.random() < ragged * ((z - z0) / (z1 - z0)) ** 3: continue
            p = a + d * m
            out.append(block((*p, z), (e - s - .02, thick * rng.uniform(.95, 1.04), tall - .02), turn))
    return out

def ring(c, r, z0, z1, thick, tall=0.6, long=1.4, gone=lambda a, z: False, lean=None):
    """The same round a circle; `lean`: how far in it's come at each height (a dome)."""
    if LOW: tall, long = tall * 1.8, long * 1.7
    n = max(1, round((z1 - z0) / tall)); tall = (z1 - z0) / n
    out = []
    for q in range(n):
        z = z0 + (q + .5) * tall
        rr = r if lean is None else lean((q + .5) / n)
        k = max(6, round(math.tau * rr / long))
        for i in range(k):
            a = (i + (q % 2) * .5) / k * math.tau
            if gone((a + math.pi) % math.tau - math.pi, z): continue
            out.append(block((c[0] + rr * math.cos(a), c[1] + rr * math.sin(a), z), (math.tau * rr / k * 1.03, thick, tall - .015), about("z", a + math.pi / 2)))
    return out

def lathe(c, line, n=24, flutes=0, turn=None):
    if LOW: n = max(8, n // 2); flutes = 0
    line = A(line, float)
    a = np.linspace(0, math.tau, n, endpoint=False)
    k = 1 - (0.055 * (np.arange(n) % 2) if flutes else 0)
    v = np.concatenate([np.c_[np.cos(a) * r * k, np.sin(a) * r * k, np.full(n, z)] for r, z in line])
    t = []
    for i in range(len(line) - 1):
        for j in range(n):
            q, w = i * n + j, i * n + (j + 1) % n
            t += [(q, w, w + n), (q, w + n, q + n)]
    if turn is not None: v = v @ A(turn, float).T
    return v + A(c, float), A(t)

def column(c, r, h, broken=False):
    """A fluted column, `h` high; a broken one ends ragged, with no head."""
    x, y, z = c
    out = [block((x, y, z + .16), (r * 2.7, r * 2.7, .32)), lathe((x, y, z), [(0, .32), (r * 1.28, .32), (r * 1.28, .50), (r * 1.05, .62)], 24)]
    n = max(2, round((h - .9) / 1.5)); top = h - (.45 if not broken else 0)
    for i in range(n):       # drums, each a little out of true
        a, b = .60 + (top - .60) * i / n, .60 + (top - .60) * (i + 1) / n
        o = rng.normal(size=2) * .035
        rr = lambda z_: r * (1 - .16 * z_ / h)
        out.append(lathe((x + o[0], y + o[1], z), [(0, a), (rr(a) * .97, a + .01), (rr(a), a + .06), (rr(b), b - .06), (rr(b) * .97, b - .01), (0, b + (.25 if broken and i == n - 1 else 0))], 28, 14))
    if not broken:
        out += [lathe((x, y, z), [(r * .84, h - .47), (r * 1.25, h - .20), (0, h - .20)], 24), block((x, y, z + h - .10), (r * 2.6, r * 2.6, .22))]
    return out

def lying(c, r, l, turn):
    """A drum of a fallen column."""
    q = A(about("z", turn)) @ A(about("y", math.pi / 2))
    return lathe(c, [(0, -l / 2), (r * .97, -l / 2 + .01), (r, -l / 2 + .07), (r, l / 2 - .07), (r * .97, l / 2 - .01), (0, l / 2)], 28, 14, q)

def arch(a, b, z, rise, deep, wide, n=11, gone=()):
    """Wedge stones over from a to b (x, y)."""
    a, b = A((*a, z), float), A((*b, z), float)
    d = b - a; L = np.linalg.norm(d); d /= L; m = (a + b) / 2
    if LOW: n = max(5, n // 2 + 1)
    out = []
    for i in range(n):
        if i in gone: continue
        t = math.pi * (i + .5) / n
        p = m - d * L / 2 * math.cos(t) + A((0, 0, rise * math.sin(t)))
        tx = d * L / 2 * math.sin(t) + A((0, 0, rise * math.cos(t))); s = np.linalg.norm(tx); tx /= s
        up = A((0, 0, 1.0)) - tx * tx[2]; up /= np.linalg.norm(up)
        out.append(block(p + up * deep / 2, (s * math.pi / n * 1.04, wide, deep), np.c_[tx, np.cross(up, tx), up]))
    return out

def paving(gone, half, step=1.7, z=-.10, thick=.24):
    """Slabs, a few sunk or tipped."""
    if LOW: step *= 1.9
    n = int(half[0] * 2 / step), int(half[1] * 2 / step)
    out = []
    for i in range(n[0]):
        for j in range(n[1]):
            x, y = -half[0] + (i + .5) * 2 * half[0] / n[0], -half[1] + (j + .5) * 2 * half[1] / n[1]
            if gone(x, y): continue
            k = rng.random()
            t = A(about("x", rng.normal() * .02)) @ A(about("y", rng.normal() * .02))
            out.append(block((x, y, z - .05 * k), (2 * half[0] / n[0] - .04, 2 * half[1] / n[1] - .04, thick), t))
    return out

def rubble(spots, each, size, spread):
    out = []
    for c in spots:
        for _ in range(each if not LOW else max(1, each // 3)):
            s = size * rng.uniform(.4, 1.2, 3)
            q = rng.normal(size=2) * spread
            t = A(about("z", rng.uniform(0, 6))) @ A(about("x", rng.uniform(-.5, .5))) @ A(about("y", rng.uniform(-.5, .5)))
            out.append(block((c[0] + q[0], c[1] + q[1], c[2] + s[2] * .3), s, t, .08))
    return out

def old(q, base=(.66, .67, .58), dark=(.30, .36, .31)):
    """Stone that's been under a long time: pale, streaked, green where it faces up. (q in tens of metres.)"""
    q = tuple(q)
    n = noise(q, .20, 3) * .5 + noise(q, .06, 4) * .5
    c = people_mix(dark, base, .62 + .75 * n)
    moss = smooth(.05, .55, noise(q, .33, 5) + .25)
    return c * (1 - .55 * moss)[:, None] + A((.13, .24, .13)) * (.55 * moss)[:, None]

def people_mix(a, b, k):
    k = np.clip(k, 0, 1)[:, None]
    return A(a) * (1 - k) + A(b) * k

def made(name, shapes, m, paint=None, shade=False):
    v, t = pile(shapes)
    return solid(name, v / BIG, t, 0, m, paint or (lambda q: np.tile(A(LOOKS[m][0]), (q.shape[1], 1))), shade=shade)

def carved(name, f, lo, hi, step, tris, paint=old):
    """A clay shape, in tens of metres."""
    return clay(name, f, lo, hi, step * (1.7 if LOW else 1), tris // (6 if LOW else 1), "stone", paint, 2)

def moved(ob, at, turn=0.0, size=1.0):
    v = verts(ob.data) * size @ A(about("z", turn)).T + A(at, float) / BIG
    ob.data.vertices.foreach_set("co", v.astype(np.float32).ravel()); ob.data.update()
    return ob

# ---- what's round them ----

def bed(r0, r1, seed, floor=None):
    """The rise of sea bed: level where the temple stands, rough round it, then away down into the dark."""
    n, m = (16, 30) if LOW else (40, 84)
    rs = np.concatenate([[0], r1 * np.linspace(.12, 1, n) ** 1.15])
    a = np.linspace(0, math.tau, m, endpoint=False)
    v = [(0, 0, -.16)]
    for r in rs[1:]:
        for q in a:
            x, y = r * math.cos(q) , r * math.sin(q)
            edge = (np.array([[x / 40]]), np.array([[y / 40]]), np.array([[.2]]))
            w = float(noise(edge, .30, seed)[0, 0]); w2 = float(noise(edge, .09, seed + 1)[0, 0])
            k = float(smooth(r0, r0 + 6, r))
            z = -.16 + k * (.55 * w2 + .9 * max(w, -.3)) - 15 * float(smooth(r0 + 3 + 3 * w, r1, r)) ** 1.15 - .012 * max(0, r - r0)
            v.append((x, y, z))
    t = [(0, 1 + j, 1 + (j + 1) % m) for j in range(m)]
    for i in range(len(rs) - 2):
        for j in range(m):
            q, w = 1 + i * m + j, 1 + i * m + (j + 1) % m
            t += [(q, q + m, w + m), (q, w + m, w)]
    v = A(v)
    def paint(q):
        p = tuple(q)
        k = noise(p, .5, seed + 2) * .5 + noise(p, .12, seed + 3) * .5
        rock = smooth(-.12, -.45, q[2] + .10 * k)
        c = people_mix((.60, .52, .38), (.80, .72, .55), .5 + .8 * k)
        return c * (1 - rock)[:, None] + people_mix((.20, .24, .22), (.34, .36, .30), .5 + k) * rock[:, None]
    at = lambda x, y: v[np.argmin(np.hypot(v[:, 0] - x, v[:, 1] - y)), 2]
    out = [solid("bed", v / BIG, A(t), 0, "bed", paint)]
    rocks = []
    for _ in range(10 if LOW else 34):
        q, r = rng.uniform(0, math.tau), rng.uniform(r0 + 1, r1 * .85)
        x, y, s = r * math.cos(q), r * math.sin(q), rng.uniform(.4, 1.7)
        if abs(x) < 3 and y > 0: continue
        h = 4 if LOW else 8
        dent = rng.normal(size=(h + 1, h * 2)) * .10
        g = [(x + s * 1.2 * (1 + dent[i, j]) * math.sin(math.pi * i / h) * math.cos(math.tau * j / (2 * h)), y + s * (1 + dent[i, j]) * math.sin(math.pi * i / h) * math.sin(math.tau * j / (2 * h)), at(x, y) + s * .15 + s * .75 * (1 + dent[i, 0]) * math.cos(math.pi * i / h)) for i in range(h + 1) for j in range(2 * h)]
        rocks.append((A(g), A([f for i in range(h) for j in range(2 * h) for f in ((i * 2 * h + j, (i + 1) * 2 * h + j, (i + 1) * 2 * h + (j + 1) % (2 * h)), (i * 2 * h + j, (i + 1) * 2 * h + (j + 1) % (2 * h), i * 2 * h + (j + 1) % (2 * h)))])))
    out.append(made("rocks", rocks, "bed", lambda q: people_mix((.17, .22, .20), (.36, .38, .32), .5 + noise(tuple(q), .12, seed + 5)), True))
    return merge("bed", out), at

def growth(at, r0, r1, seed, keep=lambda x, y: True, high=()):
    """Weed in clumps, swaying (the game does that), and coral. `high`: places on the stones themselves for coral to have taken."""
    g = np.random.default_rng(seed)
    blades, twigs = [], []
    for _ in range(26 if LOW else 80):
        q, r = g.uniform(0, math.tau), g.uniform(r0 - 1.5, r1 * .72)
        x, y = r * math.cos(q), r * math.sin(q)
        if not keep(x, y) or abs(x) < 2.6 and y > 0: continue
        for _ in range(2 if LOW else 5):
            bx, by, h, w = x + g.normal() * .5, y + g.normal() * .5, g.uniform(1.6, 5.2), g.uniform(.10, .20)
            ph, tw = g.uniform(0, 6), g.uniform(0, 6)
            n = 5 if LOW else 9
            pts = []
            for i in range(n):
                t = i / (n - 1)
                s = w * (1 - t ** 3) * (.75 + .25 * math.sin(i * 2.1))
                cx, cy = bx + .35 * t * math.sin(t * 4 + ph), by + .35 * t * math.cos(t * 3 + ph)
                pts += [(cx - s * math.cos(tw + t), cy - s * math.sin(tw + t), at(bx, by) + h * t - .1), (cx + s * math.cos(tw + t), cy + s * math.sin(tw + t), at(bx, by) + h * t - .1)]
            f = [k for i in range(n - 1) for k in ((2 * i, 2 * i + 1, 2 * i + 3), (2 * i, 2 * i + 3, 2 * i + 2))]
            blades.append((A(pts), A(f + [(b, a, c) for a, b, c in f])))
    def grow(c, d, l, r, n):
        e = c + d * l; twigs.append(tube([c, (c + e) / 2 + g.normal(size=3) * l * .06, e], [r, r * .86, r * .74], 5 if LOW else 7))
        for _ in range((2 if LOW else 3) if n else 0):
            k = d + g.normal(size=3) * .55 + A((0, 0, .25)); grow(e, k / np.linalg.norm(k), l * .74, r * .74, n - 1)
    spots = [(*(lambda q, r: (r * math.cos(q), r * math.sin(q)))(g.uniform(0, math.tau), g.uniform(r0 - .5, r0 + 8)), None) for _ in range(6 if LOW else 15)] + list(high)
    for x, y, z in spots:
        if z is None and (not keep(x, y) or abs(x) < 2.6 and y > 0): continue
        z = at(x, y) if z is None else z
        if g.random() < .6: grow(A((x, y, z - .1)), A((g.normal() * .2, g.normal() * .2, 1.0)), g.uniform(.35, .7), .11, 1 if LOW else 2)
        else:       # a fan, or a brain
            s, h = g.uniform(.4, .9), 4 if LOW else 9
            twigs.append((A([(x + s * math.sin(math.pi / 2 * i / h) * math.cos(b) * (1 + .05 * math.sin(b * 9 + i * 2)), y + s * math.sin(math.pi / 2 * i / h) * math.sin(b) * (1 + .05 * math.sin(b * 9 + i * 2)), z - .1 + s * .8 * math.cos(math.pi / 2 * i / h)) for i in range(h + 1) for b in np.linspace(0, math.tau, 2 * h, endpoint=False)]), A([f for i in range(h) for j in range(2 * h) for f in ((i * 2 * h + j, (i + 1) * 2 * h + j, (i + 1) * 2 * h + (j + 1) % (2 * h)), (i * 2 * h + j, (i + 1) * 2 * h + (j + 1) % (2 * h), i * 2 * h + (j + 1) % (2 * h)))])))
    leaf = made("w", blades, "weed", lambda q: people_mix((.10, .20, .05), (.42, .46, .12), .35 + 1.0 * noise(tuple(q), .25, seed + 7) + .8 * (q[2] - q[2].min()) / max(np.ptp(q[2]), 1e-6) * .6), True)
    red = made("c", twigs, "coral", lambda q: people_mix((.78, .14, .12), (.95, .62, .25), .5 + 1.5 * noise(tuple(q), .55, seed + 8)), True)
    return merge("growth", [leaf, red])

def coffer(x, y, z, turn=0.0):
    """What the relic stands on."""
    return [block((x, y, z + .14), (1.5, 1.5, .28)), block((x, y, z + .55), (1.0, 1.0, .56)), block((x, y, z + .90), (1.25, 1.25, .16))], (x, y, z + .98)

def ball(c, r, n=12):
    return lathe(c, [(max(r * math.sin(a), 1e-4), -r * math.cos(a)) for a in np.linspace(0, math.pi, n // 2 + 2)], n)

# ---- the five ----

def robed(p):
    """A singer: a long robe, sleeves together, a face turned up with its mouth open."""
    x, y, z = p
    s = np.abs(x)
    d = ovals(p, [(-.01, .070, .060, 0), (.02, .062, .053, 0), (.10, .047, .040, 0), (.17, .046, .036, .001), (.205, .050, .033, 0), (.225, .026, .024, 0), (.235, .014, .015, 0)])
    d = np.maximum.reduce([d, z - .235, -.01 - z])
    d = d + .0035 * np.sin(np.arctan2(y, x) * 11 + z * 18) * smooth(.17, .05, z)
    d = join(d, rod((s, y, z), (.046, 0, .200), (.050, .030, .150), .019, .021), .012)
    d = join(d, rod((s, y, z), (.050, .030, .150), (.008, .058, .158), .021, .016), .010)
    h = egg((x, y + .35 * (z - .262), z), (0, .004, .262), (.023, .027, .031))
    h = cut(h, egg(p, (0, .036, .256), (.008, .013, .010)), .003)
    h = cut(h, egg((s, y, z), (.010, .028, .272), (.005, .006, .003)), .003)
    d = join(d, h, .008)
    return join(d, np.maximum(egg(p, (0, -.008, .255), (.034, .034, .046)), -egg(p, (0, .022, .258), (.024, .034, .036))), .004)

def choir():
    s = paving(lambda x, y: np.hypot(x, y) > 10.6 or rng.random() < .05, (10.6, 10.6))
    tall = [5.6, 5.6, 5.6, 3.1, 5.6, 5.6, 1.7, 5.6, 4.2, 5.6]
    at = [(8.6 * math.cos(math.pi / 2 + (i + .5) * math.tau / 10), 8.6 * math.sin(math.pi / 2 + (i + .5) * math.tau / 10)) for i in range(10)]
    for (x, y), h in zip(at, tall): s += column((x, y, 0), .52, h, h < 5)
    for i in range(10):
        j = (i + 1) % 10
        if tall[i] > 5 and tall[j] > 5:
            a, b = A(at[i]), A(at[j]); d = b - a; L = np.hypot(*d)
            s.append(block((*(a + b) / 2, 5.95), (L * 1.03, .95, .62), about("z", math.atan2(d[1], d[0])), .08))
            s.append(block((*(a + b) / 2, 6.38), (L * 1.06, 1.25, .22), about("z", math.atan2(d[1], d[0]))))
    door = lambda a, z: abs((a - math.pi / 2 + math.pi) % math.tau - math.pi) < .34 and z < 2.9
    s += ring((0, 0), 4.3, 0, 3.5, .7, gone=door)
    s += ring((0, 0), 4.45, 3.5, 3.85, 1.05, gone=lambda a, z: False)
    hole = lambda a, z: (a < -.2 and a > -2.3 and z > 4.6 + .5 * math.sin(a * 5)) or z > 6.3
    s += ring((0, 0), 4.2, 3.85, 7.3, .5, gone=hole, lean=lambda t: 4.25 * math.cos(t * 1.45))
    for k in (-1, 1): s.append(block((k * 1.62, 4.35, 1.5), (.42, 1.0, 3.0)))
    s.append(block((0, 4.35, 3.12), (3.9, 1.1, .5), None, .08))
    s += [lying((-6.2, -6.4, .42), .50, 1.7, .5), lying((-7.8, -4.6, .42), .50, 1.5, 1.5), lying((5.8, -7.3, .42), .50, 1.6, -.5)] + rubble([(-2, -3, 0), (-6, -7, 0), (6, -8, 0)], 9, .7, 1.1)
    c, top = coffer(0, -1.4, 0); s += c
    obs = [made("a", s, "stone", old)]
    for i in (0, 1, 2, 4, 5, 7, 9):
        a = math.pi / 2 + (i + 1) * math.tau / 10
        if i == 9: continue
        o = carved("s", robed, (-.09, -.085, -.02), (.09, .09, .31), .0046, 3600)
        obs.append(moved(o, (6.4 * math.cos(a), 6.4 * math.sin(a), 0), a - math.pi / 2, .88))
    g = [ring_((0, 0, .06), 3.0, .07), ring_((0, 0, .06), 1.0, .06)] + [ball((3.55 * math.cos(a), 3.55 * math.sin(a), 2.55), .15) for a in (0, math.pi, -2.2, -.9)]
    obs.append(made("g", g, "gleam", shade=True))
    harp = [tube([(-.30, 0, .10), (-.42, 0, .55), (-.30, 0, .95), (-.05, 0, .86), (.12, 0, .98), (.34, 0, 1.0)], [.05, .05, .045, .04, .04, .05], 9), tube([(-.30, 0, .08), (.05, 0, .10), (.38, 0, .97)], [.06, .075, .05], 9)] + [tube([(-.24 + .12 * i, 0, .11 + .15 * i * .9), (-.26 + .12 * i, 0, .92 - .02 * i)], [.006] * 2, 4) for i in range(5)]
    return obs, harp, top, dict(r=11, lamp=(0, 0, 2.6), up=[(-2.66, 8.18, 6.45), (2.66, 8.18, 6.45), (-2.66, -8.18, 6.45), (0, 4.35, 3.35)])

def ring_(c, r, thick, n=40):
    if LOW: n //= 2
    return tube([(c[0] + r * math.cos(a), c[1] + r * math.sin(a), c[2]) for a in np.linspace(0, math.tau, n)], [thick] * n, 6, ends=False)

def face(p):
    """The face over the door: heavy lids, a wide mouth that's shut."""
    x, y, z = p
    s = np.abs(x)
    d = np.maximum(egg(p, (0, 0, 0), (.150, .075, .125)), -y - .02)
    d = join(d, rod((s, y, z), (.018, .066, .050), (.112, .044, .062), .017, .012), .012)
    d = join(d, egg((s, y, z), (.058, .066, .020), (.036, .018, .021)), .006)
    d = cut(d, rod((s, y, z), (.028, .086, .016), (.088, .072, .014), .0042), .004)
    d = join(d, rod(p, (0, .066, .050), (0, .092, -.022), .013, .021), .012)
    d = join(d, rod((s, y, z), (0, .078, -.060), (.066, .060, -.052), .012, .009), .008)
    d = join(d, rod((s, y, z), (0, .076, -.078), (.056, .058, -.072), .012, .009), .006)
    for i in range(7):      # rays round it, like weed or the sun
        a = .15 + i * .42
        d = join(d, rod((s, y, z), (.120 * math.sin(a), .0, .100 * math.cos(a)), (.205 * math.sin(a), -.004, .170 * math.cos(a)), .017, .008), .010)
    return d

def steps():
    s = paving(lambda x, y: abs(x) < 9.5 and abs(y) < 9.5 and not (abs(x) < 1.6 and y > 0) and not (abs(x) < 4.2 and abs(y) < 4.2) or rng.random() < .06, (13, 13), 2.0)
    tiers = [(10.0, 0, 3.1, .9), (7.2, 3.1, 5.3, .8), (4.4, 5.3, 6.9, .8)]
    for n, (h, z0, z1, th) in enumerate(tiers):
        for k in range(4):
            q = A(about("z", k * math.pi / 2))[:2, :2]
            a, b = q @ A((h, h - th / 2)), q @ A((-h, h - th / 2))
            way = (lambda t, z: abs(t - h) < 1.55 and z < 2.75) if k == 0 and n == 0 else (lambda t, z: (k == 3 and n == 1 and abs(t - 3) < 2.0 and z > 4.2))
            s += wall(a, b, z0, z1, th, .78, 1.9, way, .10)
        # the tread of the step: slabs from this wall in to the next
        inner = tiers[n + 1][0] - .4 if n < 2 else 0
        st = 1.9 if not LOW else 3.4
        m = int(2 * h / st)
        for i in range(m):
            for j in range(m):
                x, y = -h + (i + .5) * 2 * h / m, -h + (j + .5) * 2 * h / m
                if max(abs(x), abs(y)) < inner - .3 or n == 2 and rng.random() < .22 and abs(x) < 3: continue
                s.append(block((x, y, z1 + .11 - .04 * rng.random()), (2 * h / m - .03, 2 * h / m - .03, .26), None))
    # the way in, and the room
    for k in (-1, 1):
        s += wall((k * 1.75, 9.4), (k * 1.75, 4.0), 0, 2.8, .5, .7, 1.6)
        s += wall((k * 4.3, 4.3), (k * 4.3, -4.3), 0, 5.2, .5, .8, 1.8)
        s += wall((k * 4.3, 4.05), (k * 1.5, 4.05), 0, 5.2, .5, .8, 1.4)
        s.append(block((k * 1.95, 10.5, 1.55), (.9, 1.3, 3.1), None, .1))
        s += [block((k * (3.3 + .0), 10.6 + .62 * (5 - i), .26 + .52 * i), (1.7, .66, .52)) for i in range(6)]
        for y in (2.4, -2.4): s += column((k * 2.9, y, 0), .36, 5.0)
        c = (k * 3.3, 3.3, 7.1); s += column(c, .30, 1.9 if k > 0 else 1.1, k < 0)
    s += wall((-4.3, -4.05), (4.3, -4.05), 0, 5.2, .5, .8, 1.8)
    s += [block((0, 9.0 - i * 1.0, 2.96), (3.6, .98, .32)) for i in range(6)] + [block((0, 4.0, 3.9), (3.4, .6, 2.4)), block((0, 10.5, 3.38), (5.2, 1.5, .6), None, .1)]
    s += rubble([(-8, 12, 0), (9, -11, 0), (-11, -6, 0), (2.5, -2.8, 0), (6, 11.5, 0)], 7, .9, 1.0)
    c, top = coffer(0, -2.6, 0); s += c
    obs = [made("a", s, "stone", lambda q: old(q, (.72, .64, .48), (.33, .34, .27)))]
    obs.append(moved(carved("f", face, (-.23, -.04, -.15), (.23, .13, .20), .0062, 9000), (0, 10.0, 5.1), 0, 1.0))
    g = [tube([(k * 4.02, y, 1.3), (k * 4.02, y + .5, 1.9), (k * 4.02, y, 2.5), (k * 4.02, y - .5, 1.9), (k * 4.02, y, 1.3)], [.05] * 5, 6) for k in (-1, 1) for y in (0, 3, -3)] + [ball((k * .58, 10.66, 5.36), .17) for k in (-1, 1)] + [ring_((0, -2.6, .05), 1.35, .06)]
    obs.append(made("g", g, "gleam", shade=True))
    n = 26
    mask = np.array([[(.34 * math.sin(u) * math.cos(v * .9), .16 * math.cos(u) * math.cos(v) + .02, .55 + .42 * math.sin(v * .95)) for u in np.linspace(-1.35, 1.35, n)] for v in np.linspace(-1.35, 1.35, n)])
    m = [slab_(mask, .03)] + [tube([(.30 * math.sin(a), .02, .55 + .40 * math.cos(a)), (.50 * math.sin(a), 0, .55 + .66 * math.cos(a))], [.035, .004], 6) for a in np.linspace(-2.0, 2.0, 11)] + [ball((k * .13, .17, .64), .05) for k in (-1, 1)] + [tube([(-.12, .15, .36), (0, .18, .34), (.12, .15, .36)], [.02, .026, .02], 6)]
    return obs, m, top, dict(r=15, lamp=(0, -.5, 3.4), up=[(8.6, 8.4, 3.3), (-8.4, 8.2, 3.3), (-6.0, -6.2, 5.5), (6.2, 2, 5.5)])

def slab_(g, thick):
    n, m = g.shape[:2]
    back = g - A((0, thick, 0))
    v = np.concatenate([g.reshape(-1, 3), back.reshape(-1, 3)])
    t = []
    for i in range(n - 1):
        for j in range(m - 1):
            a, b, c, d = i * m + j, i * m + j + 1, (i + 1) * m + j + 1, (i + 1) * m + j
            t += [(a, c, b), (a, d, c), (a + n * m, b + n * m, c + n * m), (a + n * m, c + n * m, d + n * m)]
    return v, A(t)

def anglerhead(p):
    x, y, z = p
    s = np.abs(x)
    d = egg(p, (0, -.05, .26), (.66, .80, .46))
    d = join(d, egg(p, (0, .34, .20), (.60, .46, .38)), .10)
    d = join(d, egg((s, y, z), (.36, .34, .56), (.17, .17, .13)), .06)                        # the brows its eyes sit in
    # lips: over, and under
    d = join(d, rod((s, y, z), (0, .80, .46), (.44, .56, .40), .065, .070), .05)
    d = join(d, rod((s, y, z), (.44, .56, .40), (.55, .42, .16), .070, .075), .05)
    low = join(rod((s, y, z), (0, .86, -.02), (.42, .66, -.02), .060, .065), rod((s, y, z), (.42, .66, -.02), (.55, .42, .14), .065, .070), .04)
    d = join(d, low, .03)
    d = cut(d, egg(p, (0, .72, .21), (.41, .42, .185)), .03)                                  # the mouth
    d = cut(d, egg(p, (0, -.06, .16), (.46, .58, .34)), .03)                                  # and the room behind it
    d = np.maximum(d, -np.maximum(z - 0.0, np.maximum(s - .44, np.maximum(-y - .52, y - 1.2))) if False else -9.0)
    d = cut(d, egg((s, y, z), (.42, .475, .575), (.085, .075, .075)), .012)                   # eyes
    d = cut(d, egg(p, (-.30, -.52, .56), (.20, .20, .17)), .03)                               # broken in at the back
    for i in range(5):                                                                        # gills
        d = cut(d, rod((s, y, z), (.60 - .02 * i, .10 - .085 * i, .42 - .01 * i), (.66 - .025 * i, .04 - .085 * i, .14), .012), .015)
    fan = np.maximum(np.abs(x) - .035, np.hypot(y + .12, z - .52) - .30) + .012 * np.sin(np.arctan2(z - .40, y + .12) * 22)
    d = join(d, np.maximum(fan, .55 - z), .03)
    ang = np.arctan2(z - .2, s)
    d = d + .008 * np.sin(y * 48 + 3 * np.sin(ang * 5)) * np.sin(ang * 17) * smooth(.45, .25, y) * smooth(.02, .2, z)
    return np.maximum(d, -.10 - z)

def mouth():
    o = carved("a", anglerhead, (-.80, -.95, -.12), (.80, 1.00, .86), .0125, 34000, lambda q: old(q, (.46, .53, .50), (.19, .26, .27)))
    s = paving(lambda x, y: abs(x) > 3.9 or y < -5.2 and abs(x) > 2.6 or rng.random() < .04, (5.4, 7.2), 1.8, -.02)
    s = [(v + A((0, 1.4, 0)), t) for v, t in s] + [block((0, 9.7 + i * .8, -.10 - .05 * i), (4.4, .78, .3)) for i in range(4)]
    s += rubble([(-3, -5.6, 0), (7, 4, 0), (-7.4, 5, 0)], 8, .8, 1.0)
    c, top = coffer(0, -3.2, 0); s += c
    from beasts import cone
    fang = []
    for k in (-1, 1):
        for i, (x, y, l) in enumerate(((1.75, 8.35, 1.5), (2.8, 7.75, 1.05), (3.65, 6.9, 1.35), (4.3, 5.8, .9))):
            fang.append(cone((k * x, y - .1, 4.25 - .05 * i), (k * (x - .1), y + .05, 4.25 - l), .30, 9))
            if i: fang.append(cone((k * (x + .25), y + .5, .35), (k * (x + .15), y + .35, .45 + l * .9), .28, 9))
    fang.append(cone((.55, 8.55, 4.3), (.5, 8.6, 3.25), .26, 9)); fang.append(cone((-.6, 8.55, 4.3), (-.62, 8.55, 3.7), .26, 9))
    lure = people_tube([(0, 2.6, 7.0), (0, 4.6, 8.4), (0, 7.4, 8.7), (0, 9.4, 7.9), (0, 10.3, 6.8)], [.34, .26, .20, .15, .12])
    s2 = [lure]
    obs = [o, made("b", s, "stone", old), made("t", fang, "stone", lambda q: old(q, (.80, .78, .66), (.45, .46, .38)), True), made("l", s2, "stone", lambda q: old(q, (.46, .53, .50), (.19, .26, .27)), True)]
    g = [ball((0, 10.45, 6.2), .62, 20)] + [ball((k * 4.35, 4.95, 5.85), .55, 18) for k in (-1, 1)] + [ring_((0, -3.2, .05), 1.4, .06)] + [ball((k * 3.4, y, .25), .16) for k in (-1, 1) for y in (-2.6, 0, 2.6)]
    obs.append(made("g", g, "gleam", shade=True))
    r = [ball((0, 0, .52), .27, 22), ring_((0, 0, .26), .24, .05), ring_((0, 0, .12), .30, .05)] + [tube([(.28 * math.cos(a), .28 * math.sin(a), .12), (.36 * math.cos(a), .36 * math.sin(a), .5), (.20 * math.cos(a), .20 * math.sin(a), .88), (0, 0, .98)], [.03, .03, .025, .02], 6) for a in np.arange(5) * math.tau / 5]
    return obs, r, top, dict(r=12, lamp=(0, -.6, 2.8), up=[(4.4, -3.6, 5.6), (-5.6, .5, 4.8), (2.0, -6.6, 4.4)])

def people_tube(pts, rad):
    from beasts import stem
    return stem(pts, rad, 7 if LOW else 14, 3 if LOW else 7)

def veiled(p):
    """The Lady: taller than anybody, under a veil that falls to the floor, holding out a bowl."""
    x, y, z = p
    s = np.abs(x)
    d = ovals(p, [(-.01, .125, .105, 0), (.03, .110, .092, 0), (.16, .082, .068, 0), (.27, .078, .058, 0), (.335, .084, .050, 0), (.365, .050, .040, .002), (.385, .034, .034, .006), (.42, .038, .040, .010), (.455, .032, .036, .008), (.480, .010, .012, .004)])
    d = np.maximum.reduce([d, z - .482, -.01 - z])
    fold = np.sin(np.arctan2(x, y + .03) * 15 + 2.0 * np.sin(z * 13)) * smooth(.40, .10, z)
    d = d + .0050 * fold
    d = join(d, rod((s, y, z), (.076, .0, .318), (.082, .060, .235), .026, .024), .016)
    d = join(d, rod((s, y, z), (.082, .060, .235), (.030, .128, .245), .022, .015), .012)
    bowl = np.maximum(egg(p, (0, .150, .270), (.062, .062, .042)), z - .272)
    d = join(d, np.maximum(bowl, -egg(p, (0, .150, .280), (.051, .051, .034))), .004)
    # a face, only guessed at through the cloth
    d = join(d, egg(p, (0, .046, .420), (.010, .012, .016)), .012)
    d = cut(d, egg((s, y, z), (.014, .052, .430), (.009, .008, .006)), .008)
    return d

def nave():
    W, L = 5.6, 11.5
    s = paving(lambda x, y: rng.random() < .07, (W + .6, L + 1.0), 1.8)
    ys = np.linspace(L - 1.6, -L + 3.2, 6)
    for k in (-1, 1):
        h = [4.0, 4.0, 4.0, 2.3 if k > 0 else 4.0, 4.0, 4.0]
        for y, t in zip(ys, h): s += column((k * 3.3, y, 0), .40, t, t < 3)
        for i in range(5):
            if h[i] > 3 and h[i + 1] > 3: s += arch((k * 3.3, ys[i] - .15), (k * 3.3, ys[i + 1] + .15), 4.0, 1.25, .5, .75, 9, (3, 4, 5) if (i, k) == (3, -1) else ())
        s += wall((k * W, L), (k * W, -L), 0, 5.2, .7, .7, 1.7, lambda t, z, k=k: z > 2.4 + 2.2 * math.sin(t * .42 + k) + .7 * math.sin(t * 1.7) and z > 1.4 or abs((t % 4.6) - 2.3) < .55 and 1.6 < z < 3.4, .1)
        for i, y in enumerate(ys):
            if (i, k) not in ((1, 1), (3, -1), (3, 1)): s.append(block((k * (W + .75), y, 1.9), (.9, .8, 3.8), None, .1))
    # ribs over the middle: two whole, the rest stumps
    for i, y in enumerate(ys):
        if i in (0, 1, 4): s += arch((-3.3, y), (3.3, y), 4.1, 2.9, .5, .55, 13)
        elif i == 2: s += arch((-3.3, y), (3.3, y), 4.1, 2.9, .5, .55, 13, range(5, 13))
        elif i == 5: s += arch((-3.3, y), (3.3, y), 4.1, 2.9, .5, .55, 13, range(4, 9))
    for k in (-1, 1): s += wall((k * W, L), (k * 1.6, L), 0, 3.1, .8, .62, 1.5)
    s += wall((W, L), (-W, L), 3.1, 6.4, .8, .7, 1.6, lambda t, z: np.hypot(t - W, z - 4.7) < 1.15 or abs(t - W) > 6.9 - z * .72, .05)
    s += wall((-W, -L), (W, -L), 0, 6.6, .8, .7, 1.6, lambda t, z: abs(t - W) > 7.4 - z * .8, .05)
    s += arch((-1.55, L + .1), (1.55, L + .1), 2.5, .75, .5, 1.0, 9)
    a = np.linspace(0, math.tau, 13)[:-1]
    s += [block((1.32 * math.cos(q), L, 4.7 + 1.32 * math.sin(q)), (.72, .95, .4), about("y", -q + math.pi / 2)) for q in a] + [block((.6 * math.cos(q), L, 4.7 + .6 * math.sin(q)), (1.0, .25, .14), about("y", -q)) for q in a[::2]]
    s += [block((0, -L + 2.3, .2 + .3 * i), (5.2 - 1.1 * i, 3.4 - .8 * i, .3)) for i in range(2)]
    s += [lying((1.5, -1.6, .36), .38, 1.7, .7), lying((2.6, -3.0, .36), .38, 1.4, 1.1), lying((-1.9, 2.6, .36), .38, 1.6, -1.2), lying((8.2, 1, .1), .38, 1.7, .2)]
    s += rubble([(3.6, -2.5, 0), (-7.5, -3, 0), (7.6, 4, 0), (-1.5, -4.5, 0)], 8, .7, 1.0)
    c, top = coffer(0, -L + 5.2, 0); s += c
    obs = [made("a", s, "stone", lambda q: old(q, (.62, .62, .58), (.30, .34, .32)))]
    obs.append(moved(carved("v", veiled, (-.15, -.13, -.02), (.15, .23, .50), .0056, 13000, lambda q: old(q, (.74, .73, .67), (.40, .44, .42))), (0, -L + 2.1, .62)))
    g = [ball((0, -L + 3.6, 3.36), .30, 16)] + [ball((k * 3.3, y + .62, 2.3), .13) for k in (-1, 1) for y in ys[::2]] + [ring_((0, L - .1, 4.7), 1.05, .05, 30) if False else ball((0, L, 4.7), .24, 14)]
    obs.append(made("g", g, "gleam", shade=True))
    r = [ring_((0, 0, .30), .30, .055), ring_((0, 0, .16), .31, .035)] + [tube([(.30 * math.cos(q), .30 * math.sin(q), .30), (.35 * math.cos(q), .35 * math.sin(q), .55 + .16 * (i % 2)), (.33 * math.cos(q), .33 * math.sin(q), .66 + .22 * (i % 2))], [.04, .028, .006], 6) for i, q in enumerate(np.arange(10) * math.tau / 10)] + [ball((.36 * math.cos(q), .36 * math.sin(q), .30), .055) for q in np.arange(5) * math.tau / 5 + .3]
    return obs, r, top, dict(r=14, lamp=(0, -L + 6.2, 3.2), up=[(-3.3, 9.9, 4.02), (3.3, -8.3, 4.02)])

def hand(p):
    """One hand out of the ground: a wrist, a cupped palm, fingers curling in over what they hold (toward +y)."""
    x, y, z = p
    d = rod(p, (0, -.03, -.10), (0, -.02, .16), .088, .078)
    d = join(d, egg((x, y - .10 * (z - .27), z), (0, 0, .30), (.128, .062, .150)), .05)
    for i, (x0, l) in enumerate(((-.098, .86), (-.034, 1.0), (.034, .97), (.098, .80))):
        a, b = (x0, .015, .41), (x0 * 1.16, .045, .41 + .135 * l)
        c, e = (x0 * 1.12, .125, .41 + .225 * l), (x0 * .98, .215, .41 + .245 * l)
        f = join(join(rod(p, a, b, .036, .032), rod(p, b, c, .032, .028), .012), rod(p, c, e, .028, .021), .010)
        f = join(f, egg(p, b, (.036, .036, .034)), .01)
        d = join(d, f, .022)
    t = join(rod(p, (.105, .02, .24), (.178, .085, .335), .042, .036), rod(p, (.178, .085, .335), (.165, .165, .425), .035, .024), .014)
    d = join(d, t, .03)
    d = cut(d, egg(p, (0, .085, .32), (.080, .045, .110)), .03)
    for k in (.36, .29):
        d = cut(d, rod(p, (-.09, .066, k + .02), (.08, .062, k), .004), .008)
    band = np.maximum(np.abs(z - .06) - .022, 0)
    d = join(d, np.maximum(rod(p, (0, -.03, 0), (0, -.025, .12), .094), band * 9 - .001 + np.abs(z - .06) - .024), .006)
    return d + .0022 * noise(p, .035, 9)

def hands():
    s = []
    for r, z, n in ((6.6, -.14, 26), (5.0, .12, 22), (3.4, .38, 16)):
        if LOW: n = n * 2 // 3
        s += [block(((r - .9) * math.cos(a), (r - .9) * math.sin(a), z), (math.tau * r / n * .98, 1.8, .42), about("z", a + math.pi / 2)) for a in np.arange(n) * math.tau / n if rng.random() > .04]
    s.append(lathe((0, 0, 0), [(0, .56), (2.6, .56), (2.6, .1)], 30))
    for i in range(9):      # standing stones in a ring, some down
        a = math.pi / 2 + (i + .5) * math.tau / 9
        x, y = 9.6 * math.cos(a), 9.6 * math.sin(a)
        h = [3.2, 2.6, 1.0, 3.4, 2.9, 3.1, 1.4, 2.7, 3.3][i]
        s.append(block((x, y, h / 2 - .3), (1.1, .7, h), A(about("z", a + math.pi / 2)) @ A(about("x", rng.normal() * .10)), .13))
    s += rubble([(7.4, -6, 0), (-8, -4, 0), (-5, 9.5, 0)], 6, .9, .9)
    c, top = coffer(0, 0, .56); s += c
    obs = [made("a", s, "stone", lambda q: old(q, (.50, .53, .50), (.22, .28, .27)))]
    for i in range(4):
        a = math.pi / 4 + i * math.pi / 2
        f = hand if i != 2 else (lambda p: cut(hand(p), egg(p, (-.13, .13, .60), (.085, .16, .10)), .015))       # (one's lost two fingers)
        o = carved("h", f, (-.20, -.14, -.12), (.24, .27, .70), .0082, 9500, lambda q: old(q, (.60, .60, .54), (.27, .33, .31)))
        obs.append(moved(o, (4.5 * math.cos(a), 4.5 * math.sin(a), .0), a + math.pi / 2, 1.02))
    n = 14 if LOW else 40       # the stone moon, cracked, and light in the cracks
    u, v = np.meshgrid(np.linspace(0, math.tau, 2 * n, endpoint=False), np.linspace(.001, math.pi - .001, n), indexing="xy")
    d = np.stack([np.sin(v) * np.cos(u), np.sin(v) * np.sin(u), np.cos(v)], -1).reshape(-1, 3)
    q = (d[:, 0], d[:, 1], d[:, 2])
    crack = np.abs(noise(q, .85, 14)); deep = smooth(.10, .02, crack)
    r = 1.62 * (1 - .10 * deep + .03 * noise(q, .3, 15)); m = 2 * n
    t = A([f for i in range(n - 1) for j in range(m) for f in ((i * m + j, (i + 1) * m + j, (i + 1) * m + (j + 1) % m), (i * m + j, (i + 1) * m + (j + 1) % m, i * m + (j + 1) % m))])
    obs.append(made("m", [(d * r[:, None] + A((0, 0, 5.9)), t)], "stone", lambda q_: old(q_, (.72, .72, .66), (.42, .45, .43)), True))
    obs.append(made("g", [ball((0, 0, 5.9), 1.505, 30), ring_((0, 0, .60), 2.1, .06)] + [ball((9.6 * math.cos(a), 9.6 * math.sin(a), 3.0), .16) for a in (math.pi / 2 + (i + .5) * math.tau / 9 for i in (0, 3, 5, 8))], "gleam", shade=True))
    rel = [lathe((0, 0, .5), [(0, -.035), (.36, -.03), (.40, 0), (.36, .03), (0, .035)], 32, 0, about("x", math.pi / 2)), ring_y((0, 0, .5), .30, .025), ball((0, .05, .5), .10)] + [tube([(.14 * math.cos(q), .05, .5 + .14 * math.sin(q)), (.26 * math.cos(q), .045, .5 + .26 * math.sin(q))], [.022, .010], 5) for q in np.arange(9) * math.tau / 9] + [block((0, 0, .06), (.5, .3, .12))]
    return obs, rel, top, dict(r=11.5, lamp=(0, 0, 3.6), up=[(9.0, 3.2, 2.6), (-3.4, -3.4, .8)])

def ring_y(c, r, thick):
    return tube([(c[0] + r * math.cos(a), c[1] + .035, c[2] + r * math.sin(a)) for a in np.linspace(0, math.tau, 30)], [thick] * 30, 6, ends=False)

ALL = {"choir": choir, "steps": steps, "mouth": mouth, "nave": nave, "hands": hands}

def make(name, low):
    global LOW, rng
    LOW, rng = low, np.random.default_rng(list(ALL).index(name) + 5)
    ship.start()
    obs, relic, top, d = ALL[name]()
    temple = merge("temple", obs)
    ground, at = bed(d["r"], d["r"] + 21, 60 + list(ALL).index(name) * 7)
    grown = growth(at, d["r"] + 1, d["r"] + 19, 90 + list(ALL).index(name), high=d["up"])
    rel = made("relic", [(v + A(top), t) for v, t in relic], "relic", shade=True); rel.name = "relic"
    every = [temple, ground, grown, rel]
    for o, size in zip(every, (512, 256, 256, 64) if low or QUICK else (2048, 1024, 512, 128)):
        for k in every: k.hide_render = k is not o
        bake(o, size)
    for k in every: k.hide_render = False
    print(name, "low" if low else "full", {o.name: len(o.data.polygons) for o in every}, "top", round(verts(temple.data)[:, 2].max() * BIG, 2), flush=True)
    ship.export(f"temple_{name}" + ("_low" if low else ""))
    if not low:
        bpy.ops.file.pack_all()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, f"temple_{name}.blend"), compress=True)
    return f"{name} {top[0]:.2f} {top[1]:.2f} {top[2]:.2f} {d['r']:.2f} {d['lamp'][0]:.2f} {d['lamp'][1]:.2f} {d['lamp'][2]:.2f} {verts(temple.data)[:, 2].max() * BIG:.2f}\n"

if __name__ == "__main__":
    want = [a for a in sys.argv[1:] if not a.startswith("-")] or list(ALL)
    path = os.path.join(HERE, "../game/data/temples.txt")
    kept = {l.split()[0]: l for l in open(path) if l[0] not in "/\n"} if os.path.exists(path) else {}
    for n in want:
        for low in (False,) if QUICK else (False, True):
            line = make(n, low)
            if not low: kept[n] = line
        with open(path, "w") as f:
            f.write("// The sunken temples, from blender/temples.py: which, where its relic stands, how far out its floor goes, its lamp, how high it is\n")
            f.writelines(kept[k] for k in ALL if k in kept)
