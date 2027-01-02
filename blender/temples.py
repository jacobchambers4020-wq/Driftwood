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
              "gleam": ((0.6, 0.95, 1.0), 0.3, 0.0, None), "ember": ((1.0, 0.55, 0.2), 0.3, 0.0, None), "relic": ((0.85, 0.58, 0.2), 0.28, 1.0, None)})
GRAIN["stone"] = (60, 0.8, 0.34); GRAIN["sand"] = (90, 0.6, 0.20)
LOW = False
# What the bed and the coral are coloured where the one being made is (the seas aren't alike).
SAND, CORAL = ((.60, .52, .38), (.80, .72, .55)), ((.78, .14, .12), (.95, .62, .25))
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
        c = people_mix(*SAND, .5 + .8 * k)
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
    red = made("c", twigs, "coral", lambda q: people_mix(*CORAL, .5 + 1.5 * noise(tuple(q), .55, seed + 8)), True)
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

# ---- the other three seas' (Jacob, Jan 2, 2027: "I want to add temples in the under the water in all the seas", "Make them all a little different.
# Kind of compared to the islands around it"): four to each, every one after the isles it lies among ----

def paint_(base, dark): return lambda q: np.clip(fresh(q, base, dark), 0, 1)
def fresh(q, base, dark):
    """As `old`, but what it was painted's still to be seen."""
    c = old(q, base, dark); k = smooth(-.35, .25, noise(tuple(q), .27, 31))[:, None] * .55; return (c * (1 - k) + A(base) * k) * 1.18
def turned(a): return A(about("z", a))
def gap(w, h, at=math.pi / 2): return lambda a, z: abs((a - at + math.pi) % math.tau - math.pi) < w and z < h
def post(c, r, h, n=12, top=1.0): return lathe(c, [(0, 0), (r, 0), (r * top, h), (0, h)], n)
def swept(c, w, d, h, t, lift=.9, n=9):
    """A roof with its corners turned up, `w` by `d` (half), `h` high, to a ridge half `t` long."""
    if LOW: n = 5
    out = []
    for k in range(4):
        a, b = (w, d) if k % 2 == 0 else (d, w); q = turned(k * math.pi / 2); ta = t if k % 2 == 0 else .12; tb = .12 if k % 2 == 0 else t
        g = A([[q @ A((x * (a + (ta - a) * u), b + (tb - b) * u, h * u ** .7 + lift * abs(x) ** 3 * (1 - u) ** 2)) for x in np.linspace(-1, 1, n)] for u in np.linspace(0, 1, max(4, n // 2 + 1))]) + A(c, float)
        v, f = slab_(g, 0.0); v = np.concatenate([g.reshape(-1, 3), g.reshape(-1, 3) - A((0, 0, .22))]); out.append((v, f))
        out.append(tube(g[0], [.13] * n, 6))
        out.append(tube(g[:, -1], [.12] * len(g), 6))
    return out

def aerie():
    """South: a stone eagle with its wings spread over the way in, and a ring of pillars like feathers stood on end."""
    s = paving(lambda x, y: np.hypot(x, y) > 11.2 or rng.random() < .05, (11.2, 11.2)); roof = []
    s += ring((0, -1.0), 5.2, 0, 3.9, .8, gone=gap(.33, 3.0)) + ring((0, -1.0), 5.4, 3.9, 4.3, 1.2) + ring((0, -1.0), 4.6, 4.3, 5.6, .5, gone=lambda a, z: -2.4 < a < -.9, lean=lambda t: 4.9 - 2.4 * t)
    for i in range(12):
        a = math.pi / 2 + (i + .5) * math.tau / 12; x, y = 9.6 * math.cos(a), 9.6 * math.sin(a); h = [6.2, 6.0, 5.6, 2.2, 5.2, 4.9, 4.7, 1.3, 5.2, 5.6, 3.0, 6.2][i]
        q = turned(a - math.pi / 2); s.append(block((x, y, .3), (1.5, 1.2, .6), q))
        # a feather: a quill and its two vanes, leaning out and curling at the tip
        full = h > 4; n = 4 if LOW else 9; g = A([[q @ A((u * .78 * math.sin(math.pi * min(.16 + .84 * t, .97)) ** .6, .10 * abs(u) + .9 * t ** 3, .5 + (h - .5) * t)) for u in (-1, -.5, 0, .5, 1)] for t in np.linspace(0, 1 if full else .96, n)]) + A((x, y, 0))
        v, f = slab_(g, 0.0); v = np.concatenate([g.reshape(-1, 3), g.reshape(-1, 3) + (q @ A((0, .24, 0)))]); roof.append((v, f)); s.append(tube(g[:, 2] + q @ A((0, -.04, 0)), np.linspace(.17, .07, n), 6))
    # the eagle on the front of the roof
    def eagle(p):
        x, y, z = p; q = (np.abs(x), y, z)
        d = egg(p, (0, -.02, .10), (.105, .15, .135)); d = join(d, egg(p, (0, .08, .235), (.072, .080, .080)), .05); d = join(d, rod(p, (0, .14, .245), (0, .205, .205), .034, .010), .012)
        d = cut(d, egg(q, (.050, .130, .252), (.016, .016, .012)), .005); d = join(d, rod(q, (.02, .125, .285), (.075, .085, .275), .016, .010), .01)
        d = join(d, np.maximum(np.abs(z - .03 - .2 * (y + .14)) - .020, np.maximum(np.abs(x) + .5 * (y + .14) - .10, np.abs(y + .22) - .14)), .03)
        for k in (.035, .07): d = join(d, rod(q, (k, .05, .01), (k * 1.2, .13, -.035), .020, .010), .01)
        return d - .005 * np.abs(np.sin(z * 60 + np.abs(x) * 30)) * smooth(.20, .12, z)
    for k in (-1, 1):
        for i in range(11):
            t = i / 10; ang = .18 + 1.05 * t; l = 2.3 + 3.4 * math.sin(math.pi * (.25 + .6 * t)); a0 = A((k * (.7 + 1.9 * (1 - t) * .9), 3.1, 5.0 + 1.0 * (1 - t) * .8)); d = A((k * math.cos(ang - .55), .10, -math.sin(ang - .55) * .9 + .25 - .3 * t))
            d /= np.linalg.norm(d); sd = np.cross(d, (0, 1, 0)); roof.append(block(a0 + d * l / 2 + A((0, .06 * i, 0)), (l, .22, .62), np.c_[d, np.cross(sd, d), sd]))
        roof.append(tube([(k * .5, 3.0, 5.1), (k * 1.7, 3.2, 6.1), (k * 3.3, 3.2, 6.3), (k * 5.2, 3.1, 5.9)], [.42, .40, .30, .12], 8))
    c, top = coffer(0, -2.6, 0); s += c + rubble([(-7, -6, 0), (6.5, -6.5, 0), (-4, 7, 0)], 6, .7, 1.0)
    for k in (-1, 1): s.append(block((k * 1.95, 4.3, 1.6), (.6, 1.1, 3.2)))
    s.append(block((0, 4.3, 3.35), (4.6, 1.3, .55), None, .08))
    obs = [made("a", s, "stone", paint_((.80, .78, .70), (.40, .44, .42))), made("r", roof, "stone", paint_((.30, .50, .62), (.12, .24, .32)), True), moved(carved("e", eagle, (-.20, -.38, -.06), (.20, .24, .34), .0068, 7000, paint_((.86, .78, .56), (.44, .42, .32))), (0, 3.2, 4.5), 0, 1.25)]
    obs.append(made("g", [ring_((0, -1.0, .06), 3.2, .07)] + [ball((9.6 * math.cos(a), 9.6 * math.sin(a), .85), .17) for a in (math.pi / 2 + (i + .5) * math.tau / 12 for i in (0, 2, 5, 8, 11))] + [ball((k * 1.2, 4.95, 3.35), .14) for k in (-1, 1)], "gleam", shade=True))
    n = 8; rel = [tube([(0, 0, .0), (.02, 0, .5), (.10, 0, 1.05)], [.035, .026, .008], 6)] + [slab_(A([[(x * .17 * math.sin(math.pi * (.1 + .88 * t)) + .10 * t * t, .02 * abs(x), .18 + .87 * t) for x in (-1, 0, 1)] for t in np.linspace(0, 1, n)]), .025)]
    return obs, rel, top, dict(r=12, lamp=(0, -1.5, 2.9), up=[(4.5, 2.5, 4.3), (-4.8, -1.5, 4.3)])

def drum():
    """South: a drum the size of a house with its skin split, lightning stood round it, and the sticks where they fell."""
    s = paving(lambda x, y: np.hypot(x, y) > 11.0 or rng.random() < .05, (11, 11), 1.9); brass, skin = [], []
    s += ring((0, 0), 6.0, 0, 4.9, .7, .62, 1.3, gone=gap(.27, 2.9))
    for z in (.45, 4.55): brass.append(ring_((0, 0, z) if z > 1 else (0, 0, 4.15), 6.45, .24, 50))
    for i in range(18):
        a = math.pi / 2 + (i + .5) * math.tau / 18; c, k = math.cos(a), math.sin(a); brass.append(ball((6.5 * c, 6.5 * k, 3.35), .30, 10)); brass.append(tube([(6.5 * c, 6.5 * k, 4.5), (6.55 * c, 6.55 * k, 3.4)], [.10, .10], 6))
    n, m = (4, 20) if LOW else (8, 48)          # the skin: sagging, and a great split across it
    g = []
    for i in range(n + 1):
        for j in range(m): a = j / m * math.tau; q = 6.1 * i / n; g.append((q * math.cos(a), q * math.sin(a), 4.95 - .9 * (1 - (i / n) ** 2)))
    f = []
    for i in range(n):
        for j in range(m):
            a, b, c, d = i * m + j, i * m + (j + 1) % m, (i + 1) * m + (j + 1) % m, (i + 1) * m + j; mid = (A(g[a]) + A(g[c])) / 2
            if abs(mid[0] * .6 + mid[1] + 1.2 + .7 * math.sin(mid[0] * 2)) < 1.3: continue
            f += [(a, d, c), (a, c, b)]
    v = A(g); f = A(f); skin.append((np.concatenate([v, v - A((0, 0, .12))]), np.concatenate([f, f[:, ::-1] + len(v)])))
    for i in range(7):          # the lightning
        a = math.pi / 2 + (i + .5) * math.tau / 7; x, y = 9.5 * math.cos(a), 9.5 * math.sin(a); q = turned(a + math.pi / 2); down = i in (2,)
        z, o = 0.0, 0.0
        for j, (dx, h) in enumerate(((.55, 2.3), (-.75, 1.7), (.62, 1.9), (-.35, 1.5))[: 2 if down else 4]):
            l = math.hypot(dx, h); w = 1.0 - .2 * j; s.append(block(A((x, y, z + h / 2)) + q @ A((o + dx / 2, 0, 0)), (w, .8 - .1 * j, l * 1.10), q @ A(about("y", math.atan2(dx, h))), .09)); o += dx; z += h
        s.append(block((x, y, .25), (2.2, 1.6, .6), q))
    for a, x, y, z in ((.5, -5.5, 8.6, .55), (-.9, 7.8, -4.0, .55)):
        d = turned(a) @ A((1, 0, 0)); skin += [tube([A((x, y, z)) - d * 2.6, A((x, y, z)) + d * 2.0], [.26, .34], 9), ball(A((x, y, z + .15)) + d * 2.6, .85, 14)]
    for k in (-1, 1): s.append(block((k * 1.95, 6.1, 1.5), (.55, 1.2, 3.0)))
    s.append(block((0, 6.1, 3.15), (4.5, 1.3, .5), None, .08))
    c, top = coffer(0, -1.5, 0); s += c + rubble([(-2.5, -3, 0), (3, 2, 0), (8, 5, 0)], 6, .6, .9)
    obs = [made("a", s, "stone", paint_((.46, .46, .56), (.20, .22, .30))), made("b", brass, "stone", paint_((.78, .60, .28), (.30, .40, .30)), True), made("k", skin, "stone", paint_((.84, .74, .56), (.46, .42, .32)), True)]
    z_ = lambda a: [A((9.1 * math.cos(a), 9.1 * math.sin(a), 0)) + turned(a + math.pi / 2) @ A((o, 0, z)) for o, z in ((0, .6), (.55, 2.3), (-.2, 4.0), (.42, 5.9), (.07, 7.2))]
    obs.append(made("g", [tube(z_(math.pi / 2 + (i + .5) * math.tau / 7), [.09] * 5, 5) for i in (0, 1, 3, 4, 5, 6)] + [ring_((0, 0, .06), 4.4, .07)], "gleam", shade=True))
    rel = [tube([(-.25, 0, .15), (.18, 0, .85)], [.05, .06], 8), ball((.22, 0, .95), .17, 12), ring_((-.20, 0, .24), .08, .02)] + [tube([(.22, 0, .95), (.22 + .36 * math.cos(a), .36 * math.sin(a) * .4, .95 + .30 * math.sin(a))], [.03, .004], 5) for a in np.arange(6)]
    return obs, rel, top, dict(r=12, lamp=(0, -.5, 3.0), up=[(6.0, 0, 5.0), (-6.0, 1.0, 5.0)])

def glass():
    """South: a hall of white ribs that was glazed once, long panes still hanging in it, and crystal growing up through the floor."""
    W, L = 4.6, 11.0; s = paving(lambda x, y: rng.random() < .09, (W + .4, L), 1.7); pane, rock = [], []
    ys = np.linspace(L - .6, -L + .6, 9); mid = lambda u: A((-W * math.cos(u), 0, 1.0 + 6.1 * math.sin(u) ** .8))
    for i, y in enumerate(ys):
        k = 12 if LOW else 26; full = i not in (3, 6); us = np.linspace(0, math.pi * (1 if full else .42), k); s.append(tube([mid(u) + (0, y, 0) for u in us], [.22] * k, 7)); 
        if not full: us = np.linspace(math.pi * .74, math.pi, k // 2); s.append(tube([mid(u) + (0, y, 0) for u in us], [.22] * (k // 2), 7))
        for e in (-1, 1): s.append(block((e * W, y, .5), (1.0, 1.0, 1.1)))
    for u in (.35, .8, 1.25, math.pi / 2, math.pi - 1.25, math.pi - .8, math.pi - .35):
        for a, b in zip(ys, ys[1:]):
            if rng.random() < .80: s.append(tube([mid(u) + (0, a, 0), mid(u) + (0, b, 0)], [.10, .10], 5))
    cuts = [0, .35, .8, 1.25, math.pi / 2, math.pi - 1.25, math.pi - .8, math.pi - .35, math.pi]
    for a, b in zip(ys, ys[1:]):
        for u, w in zip(cuts, cuts[1:]):
            if rng.random() < .42:
                g = A([[mid(u) + (0, a - .1, 0), mid(u) + (0, b + .1, 0)], [mid(w) + (0, a - .1, 0), mid(w) + (0, b + .1, 0)]]); pane.append(slab_(g, 0.0)); pane[-1] = (np.concatenate([g.reshape(-1, 3), g.reshape(-1, 3) - A((0, 0, .09))]), pane[-1][1])
    for e in (-1, 1):       # low walls, and the gables' stumps
        s += wall((e * W, L - .6), (e * W, -L + .6), 0, 1.0, .5, .5, 1.5); s += wall((e * W, L), (e * 1.7, L), 0, 2.6, .6, .6, 1.3, lambda t, z: z > 1.2 + .6 * t, .1); s += wall((e * W, -L), (0, -L), 0, 4.5, .6, .6, 1.3, lambda t, z: z > 1.5 + .7 * t, .1)
    def crystal(c, r, h, lean, a):
        q = turned(a) @ A(about("y", lean)); rock.append(lathe(c, [(0, -.3), (r, -.3), (r * .92, h * .72), (0.01, h)], 6 if not LOW else 6, 0, q))
    g = np.random.default_rng(4)
    for x, y, k in ((-2.9, 4.5, 1.0), (3.0, 1.0, 1.2), (-3.0, -3.0, 1.1), (2.9, -6.2, 1.0), (-2.6, -8.6, 1.5), (2.4, -9.2, 1.3), (-7.2, 2, 1.3), (7.4, -4, 1.5)):
        for _ in range(5 if LOW else 8): crystal((x + g.normal() * .5, y + g.normal() * .5, 0), g.uniform(.13, .34) * k, g.uniform(.9, 3.0) * k, g.uniform(0, .55), g.uniform(0, 6.28))
    c, top = coffer(0, -L + 3.4, 0); s += c + rubble([(6.5, 6, 0), (-6.6, -6, 0)], 6, .6, 1)
    obs = [made("a", s, "stone", paint_((.86, .87, .82), (.46, .54, .54)), False), made("p", pane, "stone", paint_((.46, .78, .74), (.24, .50, .52))), made("c", rock, "stone", paint_((.66, .60, .90), (.34, .36, .66)))]
    obs.append(made("g", [lathe((x, y, 0), [(0, -.1), (.16, -.1), (.13, h * .7), (.01, h)], 6) for x, y, h in ((-2.5, 4.1, 2.4), (2.6, .5, 2.8), (-2.6, -3.5, 2.5), (2.5, -6.7, 2.6), (-2.1, -9.2, 3.4), (2.0, -9.6, 3.0))] + [ring_((0, -L + 3.4, .05), 1.3, .06)], "gleam"))
    rel = [ring_y((0, 0, .58), .36, .05), lathe((0, 0, .58), [(0, -.07), (.20, -.05), (.33, 0), (.20, .05), (0, .07)], 20, 0, about("x", math.pi / 2)), tube([(0, .03, .20), (0, .03, 0)], [.05, .12], 8)]
    return obs, rel, top, dict(r=13.5, lamp=(0, -L + 4.6, 3.2), up=[(4.6, 5.2, 1.1), (-4.6, -5, 1.1)])

def reeds():
    """South: three gates in a row, then a shrine with two swept roofs, in a thicket of stone bamboo."""
    s = paving(lambda x, y: abs(x) > 2.3 and y > 2.5 or rng.random() < .05, (5.6, 12.0), 1.6); red, tile, cane = [], [], []
    for y, k in ((11.2, 1.0), (8.2, .93), (5.4, .86)):
        for e in (-1, 1): red.append(tube([(e * 2.7 * k, y, -.2), (e * 2.4 * k, y, 4.6 * k)], [.33 * k, .29 * k], 12)); s.append(block((e * 2.7 * k, y, .2), (1.1, 1.1, .7)))
        red.append(block((0, y, 3.6 * k), (6.2 * k, .34, .45))); n = 5 if LOW else 13
        tile += [tube([(u * 3.9 * k, y, 4.6 * k + .6 * u * u) for u in np.linspace(-1, 1, n)], [.34] * n, 8)]; red.append(block((0, y, 4.1 * k), (.7, .4, .8)))
    o = (0, -4.2); s += [block((0, o[1], -.05 + .28 * i), (10.2 - .9 * i, 10.2 - .9 * i, .3)) for i in range(2)]
    for x in (-3.8, -1.75, 1.75, 3.8):
        for y in (3.8, -3.8): red.append(post((x, o[1] + y, .35), .28, 3.3))
    for e in (-1, 1):
        for y in (-1.3, 1.3): red.append(post((e * 3.8, o[1] + y, .35), .28, 3.3))
        s += wall((e * 3.8, o[1] + 3.6), (e * 3.8, o[1] - 3.6), .3, 3.2, .3, .7, 1.5, lambda t, z: 1.2 < z < 2.5 and (t % 2.5) < 1.5)
        s += wall((e * 3.8, o[1] + 3.8), (e * 1.75, o[1] + 3.8), .3, 3.2, .3, .7, 1.2)
    s += wall((-3.8, o[1] - 3.8), (3.8, o[1] - 3.8), .3, 3.2, .3, .7, 1.5); s += [block((0, o[1] + 5.1 + .5 * i, .22 - .17 * i), (3.6, .6, .34)) for i in range(2)]
    tile += swept((0, o[1], 3.5), 5.7, 5.7, 1.9, 2.4); red += [block((0, o[1], 5.35), (4.4, 3.6, .9))]; tile += swept((0, o[1], 5.75), 3.6, 3.1, 1.7, 1.5, .7)
    g = np.random.default_rng(6)
    for _ in range(20 if LOW else 46):
        a, r = g.uniform(0, math.tau), g.uniform(7.2, 12.5); x, y = r * math.cos(a), r * math.sin(a) * .95 - .5
        if abs(x) < 4.4 and y > 2: continue
        h = g.uniform(1.2, 7.4); R = g.uniform(.11, .20); lx, ly = g.normal(size=2) * .06; line, rad = [], []
        for j in range(int(h / .8) + 1):
            z = j * .8
            for dz, k in ((0, 1.0), (.06, 1.18), (.12, 1.0)) if not LOW else ((0, 1.0),): line.append((x + lx * (z + dz), y + ly * (z + dz), z + dz - .3)); rad.append(R * k)
        line.append((line[-1][0], line[-1][1], line[-1][2] + .5)); rad.append(R * .9); cane.append(tube(line, rad, 7))
        if h > 4:
            for _ in range(2 if LOW else 6): b = A(line[g.integers(len(line) // 2, len(line))]); d = A((g.normal(), g.normal(), -.2)); d /= np.linalg.norm(d); w = np.cross(d, (0, 0, 1)) * .13; l = g.uniform(.7, 1.3); cane.append((A([b, b + d * l * .45 + w, b + d * l, b + d * l * .45 - w, b + d * l * .45 + (0, 0, .06)]), A([(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (0, 2, 1), (0, 3, 2)])))
    c, top = coffer(0, o[1] - 1.4, .45); s += c + rubble([(6.8, 4, 0), (-6.9, 5, 0)], 5, .6, .9)
    obs = [made("a", s, "stone", paint_((.66, .68, .60), (.30, .38, .32))), made("r", red, "stone", paint_((.66, .22, .15), (.34, .18, .14)), False), made("t", tile, "stone", paint_((.20, .46, .40), (.08, .22, .22)), True), made("b", cane, "stone", paint_((.56, .70, .34), (.24, .38, .20)), True)]
    obs.append(made("g", [ball((e * 2.05 * k, y, 3.05 * k), .22, 12) for y, k in ((11.2, 1.0), (8.2, .93), (5.4, .86)) for e in (-1, 1)] + [ball((e * 3.0, o[1] + 4.6, 2.7), .24, 12) for e in (-1, 1)], "ember", shade=True)); obs.append(made("h", [ring_((0, o[1] - 1.4, .62), 1.35, .06)], "gleam", shade=True))
    rel = [tube([(-.48, 0, .42), (-.44, 0, .44), (.44, 0, .62), (.48, 0, .64)], [.03, .075, .075, .03], 9)] + [ring_x((x, 0, .53 + x * .2), .085, .018) for x in (-.3, -.1, .1, .3)] + [block((e * .28, 0, .22), (.08, .30, .44)) for e in (-1, 1)]
    return obs, rel, top, dict(r=13, lamp=(0, o[1] + .4, 2.7), up=[(4.6, -8.8, .5), (-4.8, .4, .5)])
def ring_x(c, r, t): return tube([(c[0], c[1] + r * math.cos(a), c[2] + r * math.sin(a)) for a in np.linspace(0, math.tau, 18)], [t] * 18, 5, ends=False)

def lionhouse(p):
    """A great maned beast lying with its head up; the way in's between its paws."""
    x, y, z = p; q = (np.abs(x), y, z)
    d = egg(q, (0, -.42, .26), (.38, .74, .33)); d = join(d, egg(q, (.24, -.78, .24), (.22, .30, .29)), .08); d = join(d, egg(q, (0, .12, .36), (.38, .30, .40)), .12)
    d = join(d, rod(q, (.33, .10, .22), (.34, .36, .11), .14, .12), .06); d = join(d, rod(q, (.34, .36, .11), (.34, .98, .095), .115, .100), .05); d = join(d, egg(q, (.34, 1.04, .09), (.125, .15, .10)), .03)
    for i in range(3): d = cut(d, rod(q, (.29 + .05 * i, 1.20, .12), (.29 + .05 * i, 1.06, .19), .008), .012)
    d = join(d, rod(q, (.42, -.80, .07), (.46, -.30, .07), .10, .085), .05)
    mane = egg(q, (0, .20, .66), (.36, .25, .33)); ang = np.arctan2(z - .66, x); mane = mane + .022 * np.abs(np.sin(ang * 11 + 5 * np.hypot(x, z - .66))) ** .6; d = join(d, mane, .05)
    d = join(d, egg(q, (0, .38, .68), (.205, .17, .20)), .04); d = join(d, egg(q, (.055, .535, .625), (.085, .085, .065)), .03); d = join(d, egg(q, (0, .50, .555), (.085, .09, .045)), .02); d = join(d, egg(q, (0, .605, .665), (.055, .035, .035)), .012)
    d = join(d, rod(q, (.02, .545, .76), (.13, .50, .765), .030, .022), .018); d = cut(d, egg(q, (.085, .535, .715), (.045, .05, .022)), .008); d = np.minimum(d, egg(q, (.085, .505, .715), (.036, .036, .026)))
    d = cut(d, rod(q, (0, .60, .585), (.11, .54, .572), .009), .008)
    e = egg(q, (.20, .27, .90), (.075, .05, .085)); d = join(d, cut(e, egg(q, (.20, .32, .90), (.045, .04, .055)), .01), .02)
    d = join(d, rod(p, (.30, -1.02, .08), (.52, -1.20, .09), .055, .05), .03); d = join(d, rod(p, (.52, -1.20, .09), (.66, -.95, .10), .05, .09), .03)
    d = cut(d, np.maximum(np.maximum(np.abs(x) - .135, np.hypot(x, np.maximum(z - .17, 0)) - .135), np.maximum(y - .62, -.30 - y)), .015); d = cut(d, egg(p, (0, -.44, .17), (.29, .46, .30)), .02); d = cut(d, egg(p, (-.16, -.72, .55), (.15, .15, .16)), .03)
    return np.maximum(d + .006 * noise(p, .12, 7), -.12 - z)

def lion():
    """West: the drowned lion."""
    obs = [moved(carved("l", lionhouse, (-.66, -1.32, -.13), (.78, 1.22, 1.03), .0140, 36000, paint_((.80, .62, .38), (.42, .36, .26))), (0, 0, 0), 0, .92)]
    s = paving(lambda x, y: abs(x) > 2.4 and y < 9.5 and abs(x) > 2.4 or rng.random() < .05, (5.2, 12.5), 1.7, -.04)
    for e in (-1, 1):
        for i, y in enumerate((11.6, 7.6)):
            if (e, i) == (1, 1): s += [lying((7.2, 8.2, .5), .55, 2.6, .8)]
            s += [block((e * 5.9, y, .35), (1.7, 1.7, .8))] + ([] if (e, i) == (1, 1) else [lathe((e * 5.9, y, .7), [(0, 0), (.75, 0), (.48, 5.0), (0, 5.9)], 4, 0, turned(math.pi / 4))])
    s += [block((e * 1.55, 5.6, 1.35), (.5, .9, 2.7)) for e in (-1, 1)] + [block((0, 5.6, 2.9), (3.9, 1.0, .45))]
    c, top = coffer(0, -5.4, 0); s += c + rubble([(-6, -8, 0), (7, -3, 0), (-2, 12, 0)], 6, .8, 1.0)
    obs.append(made("s", s, "stone", paint_((.76, .64, .44), (.40, .36, .28)))); gold = [tube([(e * 1.0, 5.15, 3.55 + .0), (0, 5.6, 3.3)], [.10, .16], 6) for e in (-1, 1)] + [lathe((e * 5.9, y, 6.0), [(0, -.1), (.62, -.1), (0, .75)], 4, 0, turned(math.pi / 4)) for e, y in ((-1, 11.6), (1, 11.6), (-1, 7.6))]
    obs.append(made("o", gold, "stone", paint_((.90, .68, .24), (.40, .42, .26)), True)); obs.append(made("g", [ball((e * .78, 4.86, 6.58), .26, 12) for e in (-1, 1)] + [ring_((0, -5.4, .05), 1.4, .06)] + [ball((e * 2.1, y, .4), .15) for e in (-1, 1) for y in (-2.2, -5.2)], "gleam", shade=True))
    rel = [ball((0, 0, .46), .33, 18), lathe((0, .26, .46), [(0, -.03), (.20, -.02), (.12, .08), (0, .10)], 14, 0, about("x", -math.pi / 2)), ring_((0, 0, .10), .26, .06)]
    return obs, rel, top, dict(r=14, lamp=(0, -4.2, 2.8), up=[(5.9, 7.6, .75), (-3.6, -8.6, 3.6)])

def seated(p):
    """A king on his throne, hands on his knees."""
    x, y, z = p; q = (np.abs(x), y, z)
    d = np.maximum(np.maximum(np.abs(x) - .115, np.abs(y + .03) - .11), np.maximum(z - .20, -.02 - z)); d = np.minimum(d, np.maximum(np.maximum(np.abs(x) - .115, np.abs(y + .13) - .025), z - .42))
    d = join(d, rod(q, (.048, .0, .225), (.052, .165, .225), .050, .044), .01); d = join(d, rod(q, (.052, .165, .22), (.050, .165, .0), .042, .036), .012); d = join(d, egg(q, (.050, .215, .012), (.034, .065, .022)), .01)
    d = join(d, egg(q, (0, -.03, .34), (.098, .062, .13)), .03); d = join(d, rod(q, (.115, -.03, .42), (.118, -.01, .29), .034, .028), .02); d = join(d, rod(q, (.118, -.01, .29), (.062, .14, .272), .027, .022), .012)
    d = join(d, egg(q, (0, .0, .535), (.050, .055, .062)), .015); cloth = np.maximum(egg(q, (0, -.02, .535), (.105, .062, .105)), .440 - z); d = join(d, cloth + .003 * np.sin(z * 190), .006); d = join(d, rod(p, (0, .045, .485), (0, .062, .435), .013, .010), .004)
    d = join(d, rod(p, (0, -.01, .60), (0, -.03, .72), .050, .022), .01); return d

def kings():
    """West: a gate between two leaning towers, a king sat either side of it, a court of lily-headed columns, and a chapel at the back."""
    s = paving(lambda x, y: rng.random() < .05, (7.6, 12.0), 1.9); gold = []
    for e in (-1, 1):       # the towers: course on course, drawn in
        n = 7 if LOW else 12; cx = 4.75
        for i in range(n):
            t = i / n; h = 7.4 / n; w, d = 5.4 * (1 - .20 * t), 2.9 * (1 - .30 * t)
            if e > 0 and i > n - 3: w *= .6
            m = 2 if LOW else 4
            for j in range(m): s.append(block((e * cx + (j - (m - 1) / 2) * w / m - (e * .9 if e > 0 and i > n - 3 else 0), 6.2, (i + .5) * h), (w / m - .03, d, h - .03)))
        s.append(block((e * cx - (.9 if e > 0 else 0), 6.2, 7.6), (4.9 if e < 0 else 3.0, 2.5, .45), None, .1)); gold.append(tube([(e * 3.4, 7.75, 0.2), (e * 3.4, 7.35, 7.8)], [.15, .11], 7)); gold.append(lathe((e * 3.4, 7.34, 7.8), [(0, 0), (.26, .1), (0, .5)], 8))
        for y in (2.6, -.6, -3.8): s += lily((e * 3.6, y, 0), .55, 5.0, (e, y) == (-1, -.6)); 
        s += wall((e * 7.2, 6.0), (e * 7.2, -10.5), 0, 3.6, .7, .8, 1.9, lambda t, z, e=e: z > 2.0 + 1.3 * math.sin(t * .5 + e), .1)
    s += [block((0, 6.2, 4.7), (4.6, 2.2, .9), None, .1), block((0, 6.2, 5.35), (5.0, 2.6, .35), None, .1)]
    for y in (2.6, -3.8): s.append(block((0, y, 5.25), (8.6, 1.0, .6), None, .1))
    s.append(block((3.6, -.6, 5.25), (1.1, 7.4, .6), None, .1))
    s += wall((-4.4, -6.2), (-1.5, -6.2), 0, 4.0, .6, .7, 1.4) + wall((1.5, -6.2), (4.4, -6.2), 0, 4.0, .6, .7, 1.4) + [block((0, -6.2, 3.3), (3.4, .8, 1.4))] + wall((-4.4, -11.2), (4.4, -11.2), 0, 4.0, .6, .7, 1.6)
    for e in (-1, 1): s += wall((e * 4.4, -6.2), (e * 4.4, -11.2), 0, 4.0, .6, .7, 1.6)
    s += [block((-3.4 + 1.7 * i, -8.7, 4.15), (1.66, 5.6, .35)) for i in range(5) if i != 3]
    c, top = coffer(0, -9.2, 0); s += c + rubble([(-5.5, -1, 0), (6, 10, 0), (5.5, -2, 0)], 7, .8, .9)
    obs = [made("a", s, "stone", paint_((.84, .66, .40), (.44, .38, .28))), made("o", gold, "stone", paint_((.90, .68, .24), (.40, .42, .26)), True)]
    for e in (-1, 1): obs.append(moved(carved("k", seated, (-.16, -.18, -.03), (.16, .30, .76), .0068, 12000, paint_((.74, .56, .38), (.38, .32, .26))), (e * 4.3, 8.9, 0), 0, .78))
    obs.append(made("g", [ball((e * 1.9, 7.45, 4.75), .20) for e in (-1, 1)] + [ball((0, 7.35, 4.75), .36, 14)] + [ring_((0, -9.2, .05), 1.35, .06)] + [ball((e * 3.6, y + .62, 1.0), .14) for e in (-1, 1) for y in (2.6, -3.8)], "gleam", shade=True))
    rel = [ovoid((0, 0, .34), (.24, .32, .20)), ovoid((0, .30, .32), (.15, .11, .13)), ball((0, .46, .62), .15, 14)] + [tube([(e * .2, y, .28), (e * .42, y + .06, .18), (e * .46, y + .18, .0)], [.035, .03, .012], 5) for e in (-1, 1) for y in (-.14, .06, .24)] + [tube([(e * .10, .34, .40), (e * .12, .46, .52)], [.03, .02], 5) for e in (-1, 1)]
    return obs, rel, top, dict(r=14, lamp=(0, -8.0, 3.0), up=[(-4.7, 6.2, 7.85), (4.4, -9, 4.0)])
def lily(c, r, h, broken=False):
    x, y, z = c; k = .55 if broken else 1; line = [(0, 0), (r * 1.4, 0), (r * 1.4, .25), (r * .86, .3), (r, 1.0), (r * .82, h * .78 * k)]
    return [lathe((x, y, z), line + ([(0, h * .80 * k)] if broken else [(r * .82, h * .78), (r * .95, h * .82), (r * 1.55, h * .98), (r * 1.5, h), (0, h)]), 18, 9)]
def ovoid(c, k, n=12): v, t = ball((0, 0, 0), 1.0, n); return v * A(k) + A(c), t

def azure():
    """West: a blue dome on an eight-sided hall, four slim towers round it, tiles still on most of it."""
    s = paving(lambda x, y: max(abs(x), abs(y)) > 10.4 or rng.random() < .05, (10.4, 10.4), 1.9); blue = []
    R = 5.4; P = [(R * math.cos(a), R * math.sin(a) - .6) for a in (math.pi / 8 + i * math.pi / 4 for i in range(8))]
    for i in range(8):
        a, b = P[i], P[(i + 1) % 8]; L = math.dist(a, b); door = i == 1
        s += wall(a, b, 0, 4.3, .7, .62, 1.3, (lambda t, z: abs(t - L / 2) < 1.35 and z < 2.9 + .0 - .6 * abs(t - L / 2)) if door else (lambda t, z, i=i: abs(t - L / 2) < .7 and 1.5 < z < 3.3 and i % 2 == 0))
        s.append(block((*a, 2.3), (.9, .9, 4.6), turned(math.atan2(a[1] + .6, a[0]))))
        if not door: m = A(a) * .5 + A(b) * .5; s += arch(A(a) * .78 + A(b) * .22 + (m - (0, -.6)) * .07, A(a) * .22 + A(b) * .78 + (m - (0, -.6)) * .07, 2.2, 1.3, .3, .3, 9)
    blue += ring((0, -.6), 5.2, 4.3, 4.8, 1.0); hole = lambda a, z: -2.6 < a < -1.5 and z > 5.6 + .4 * math.sin(a * 7)
    blue += ring((0, -.6), 4.6, 4.8, 8.1, .95, .46, 1.0, gone=hole, lean=lambda t: 4.75 * (1 + .10 * math.sin(t * 4)) * math.cos(t * 1.50) ** .72)
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2; x, y = 9.0 * math.cos(a) * 1.05, 9.0 * math.sin(a) * 1.05 - .3; h = [7.6, 7.8, 3.4, 7.5][k]
        s.append(block((x, y, .4), (2.0, 2.0, .9))); s.append(lathe((x, y, 0), [(0, .8), (.78, .8), (.66, h * .62), (.66, h * .62)] + ([(0, h * .7)] if h < 5 else [(1.0, h * .66), (1.0, h * .70), (.55, h * .70), (.50, h * .86), (0, h * .86)]), 14))
        if h > 5: blue.append(lathe((x, y, h * .86), [(0, 0), (.55, 0), (.68, .3), (.55, .65), (.18, .95), (.05, 1.4), (0, 1.5)], 14))
        else: s.append(lying((x - 2.6, y + 1.4, .6), .62, 3.4, .6))
    s += [block((e * 1.75, 5.1, 1.7), (.7, 1.2, 3.4)) for e in (-1, 1)] + [block((0, 5.1, 3.65), (4.4, 1.3, .6), None, .1)]
    c, top = coffer(0, -2.0, 0); s += c + rubble([(-1.8, -3.4, 0), (-7, -4, 0), (7, 1, 0)], 7, .6, .9)
    def tiles(q):
        b = fresh(q, (.16, .44, .66), (.06, .20, .34)); x, y, z = q; a = np.arctan2(y + .06, x); band = (np.abs(((z * 10 * .62) % 1) - .5) < .10) | (np.abs(np.sin(a * 12 + z * 22)) < .14); return np.where(band[:, None], fresh(q, (.90, .84, .60), (.50, .52, .42)), b)
    def walls(q): b = fresh(q, (.86, .80, .68), (.46, .46, .42)); z = q[2] * 10; w = ((z > 3.3) & (z < 3.9) | (z > .5) & (z < .9)) & (np.hypot(q[0], q[1] + .06) < .60); return np.where(w[:, None], fresh(q, (.12, .48, .56), (.06, .24, .32)), b)
    obs = [made("a", s, "stone", walls), made("b", blue, "stone", tiles)]
    obs.append(made("g", [ball((0, -.6, 3.9), .42, 14), tube([(0, -.6, 4.2), (0, -.6, 7.6)], [.04, .04], 5), ring_((0, -.6, .06), 3.4, .07)] + [ball((9.45 * math.cos(a), 9.45 * math.sin(a) - .3, 5.9), .22) for a in (math.pi / 4, 3 * math.pi / 4, 7 * math.pi / 4)], "gleam", shade=True))
    rel = [lathe((0, 0, 0), [(0, 0), (.20, 0), (.08, .12), (.22, .24), (.28, .50), (.16, .74), (.05, .86), (0, .98)], 8), ring_((0, 0, 1.0), .07, .02)] + [tube([(.26 * math.cos(a), .26 * math.sin(a), .48), (.40 * math.cos(a), .40 * math.sin(a), .50)], [.05, .005], 5) for a in np.arange(8) * math.pi / 4]
    return obs, rel, top, dict(r=13, lamp=(0, -1.0, 3.1), up=[(5.0, .2, 4.8), (-4.8, -2.2, 4.8)])

def jars():
    """West: the half-giants' jars; the biggest's on its side, and it's the way in."""
    R = lambda y: np.interp(y, (-.98, -.90, -.70, -.35, .0, .30, .48, .60, .74, .80, .86), (.02, .16, .36, .47, .44, .30, .185, .165, .175, .215, .20))
    def jar(p):
        x, y, z = p; rr = np.hypot(x, z - .17); d = (np.abs(rr - R(y) + .022) - .022) * .85; d = np.maximum(d, np.abs(y + .06) - .92)
        d = np.minimum(d, np.maximum(np.abs(rr - R(y) - .008) - .012, np.minimum(np.abs(np.abs(y + .18) - .17) - .016, np.abs(y - .22) - .012)))
        for e in (-1, 1): d = join(d, rod(p, (e * .19, .62, .17), (e * .36, .50, .17), .034, .034), .02); d = join(d, rod(p, (e * .36, .50, .17), (e * .37, .22, .17), .034, .036), .02)
        d = cut(d, egg(p, (.14, -.38, .58), (.20, .26, .22)), .015); d = cut(d, egg(p, (-.2, -.72, .5), (.10, .12, .14)), .012); return np.maximum(d, -.30 - z)
    def glaze(base, dark):
        def f(q):
            c = fresh(q, base, dark); x, y, z = q; a = np.arctan2(z - .17, x); w = (np.abs(y + .18) < .15) & (np.abs(((a * 3.5 + np.sign(np.sin(y * 42)) * .0) % 1) - .5 + (y + .18) * 2.6) < .14); w |= np.abs(np.abs(y + .18) - .17) < .02; return np.where(w[:, None], fresh(q, (.16, .14, .13), (.10, .12, .12)), c)
        return f
    obs = [carved("j", jar, (-.52, -1.02, -.31), (.52, .90, .68), .0110, 30000, glaze((.74, .38, .22), (.36, .26, .20)))]
    s = paving(lambda x, y: np.hypot(x / 1.0, (y + 3) / 1.6) > 4.0 and not (abs(x) < 2.2 and y > 3) or rng.random() < .05, (4.4, 10.5), 1.7, -.06)
    up = []
    def stood(c, r, h, tip, gone=None):
        line = [(0, 0), (r * .42, 0), (r * .80, h * .16), (r, h * .42), (r * .86, h * .64), (r * .42, h * .80), (r * .38, h * .90), (r * .52, h * .96), (r * .50, h), (r * .36, h), (r * .30, h * .82), (0, h * .80)]
        q = A(about("x", tip)); up.append(lathe(c, line, 30, 0, q))
        for z, k in ((h * .30, 1.0), (h * .55, .98)): a = np.linspace(0, math.tau, 30); rr = np.interp(z / h, [l[1] / h for l in line[:9]], [l[0] for l in line[:9]]) + .03; up.append(tube([q @ A((rr * math.cos(i), rr * math.sin(i), z)) + A(c) for i in a], [.09] * 30, 5, ends=False))
        for e in (-1, 1): up.append(tube([q @ A(v) + A(c) for v in ((e * r * .40, 0, h * .88), (e * r * .92, 0, h * .86), (e * r * 1.02, 0, h * .66), (e * r * .88, 0, h * .60))], [.17 * r / 2] * 4, 7))
    stood((-7.3, 1.0, -.3), 2.5, 7.4, .05); stood((7.6, -1.5, -.4), 2.2, 6.4, -.07); stood((6.4, 6.6, -.2), 1.5, 4.2, .10); stood((-6.4, -7.4, -.2), 1.8, 5.0, .0); stood((-5.2, 8.0, -.1), 1.0, 2.6, .0)
    shard = []
    g = np.random.default_rng(3)
    for x, y in ((3.6, -6.5), (2.8, 9.2), (-3.4, 5.6), (8.8, 3.0), (-9.4, -3.0)):
        for _ in range(3 if LOW else 6): n = 4; a0, r, l = g.uniform(0, 6), g.uniform(.5, 1.5), g.uniform(.5, 1.3); G = A([[(r * math.cos(u), v * l, r * math.sin(u) - r * .8) for v in (-.5, .5)] for u in np.linspace(.9, 2.2, n)]); G = G @ turned(a0).T + A((x + g.normal() * .8, y + g.normal() * .8, .15)); shard.append(slab_(G, .10))
    c, top = coffer(0, -5.0, 0); s += c; obs += [made("a", s, "stone", paint_((.72, .58, .42), (.38, .34, .28))), made("u", up, "stone", paint_((.66, .40, .26), (.34, .26, .20)), True), made("d", shard, "stone", paint_((.74, .40, .24), (.36, .26, .20)))]
    obs.append(made("g", [ring_((0, -5.0, .05), 1.4, .06)] + [ball((e * 2.6, y, .5), .17) for e in (-1, 1) for y in (-1.5, -5.5)] + [ball((-7.3, 1.35, 6.9), .5, 14)], "gleam", shade=True))
    rel = [ring_y((0, 0, .50), .40, .085), lathe((0, .03, .98), [(0, -.14), (.17, -.06), (.17, .05), (0, .17)], 6), ring_((0, 0, .05), .22, .06)]
    return obs, rel, top, dict(r=13, lamp=(0, -3.4, 2.9), up=[(1.2, -1, 6.1), (-2.6, -2.2, 5.4)])

def longhall():
    """North: a hall like a ship turned over, a dragon at each end of its ridge, shields down its sides, the long fire still glowing."""
    L = 11.0; W = lambda y: 4.9 - 1.5 * (y / L) ** 2; s = paving(lambda x, y: abs(x) > W(y) or rng.random() < .05, (5.0, L), 1.7); wood, gold = [], []; m = 5 if LOW else 8; ys = np.linspace(L, -L, m + 1)
    for e in (-1, 1):
        for a, b in zip(ys, ys[1:]): s += wall((e * W(a), a), (e * W(b), b), 0, 2.3, .9, .58, 1.3)
        s += wall((e * W(L), L), (e * 1.5, L), 0, 3.4, .7, .6, 1.2); s += wall((e * W(L), -L), (0, -L), 0, 4.2, .7, .6, 1.2)
        for i, y in enumerate(np.linspace(L - 1.4, -L + 1.4, 9)): gold.append(lathe((e * (W(y) + .55), y, 1.65), [(0, .0), (.72, .02), (.72, .09), (.30, .14), (.24, .28), (0, .34)], 18, 0, about("y", e * math.pi / 2)))
    n = 6 if LOW else 12; rib = lambda y, t: A((W(y) * (1 - t) ** .62 * (1 + .18 * math.sin(math.pi * t)), y, 2.3 + 4.5 * t))
    for i, y in enumerate(np.linspace(L, -L, 10)):
        for e in (-1, 1):
            k = 1.0 if (i, e) not in ((3, 1), (4, 1), (7, -1)) else .5; wood.append(tube([rib(y, t * k) * (e, 1, 1) for t in np.linspace(0, 1, n)], [.24] * n, 6))
    for a, b in zip(np.linspace(L, -L, 10), np.linspace(L, -L, 10)[1:]):        # planks, those that are left
        for e in (-1, 1):
            for t in np.linspace(.08, .92, 4 if LOW else 8):
                if rng.random() < (.42 if e > 0 and -3 < a < 7 else .84): p, q = rib(a, t) * (e, 1, 1), rib(b, t) * (e, 1, 1); d = rib(a, min(t + .06, 1)) - rib(a, t); d = d * (e, 1, 1); d /= np.linalg.norm(d); f = q - p; l = np.linalg.norm(f); f /= l; wood.append(block((p + q) / 2, (l * 1.02, .13, .60 if not LOW else 1.15), np.c_[f, np.cross(d, f), d]))
    wood.append(tube([(0, y, 6.85 + .5 * (y / L) ** 2) for y in np.linspace(L + .5, -L - .5, 9)], [.32] * 9, 7))
    for e in (-1, 1):       # the dragons
        o = L * e; wood.append(tube([(0, o + .2 * e, 7.2), (0, o + 1.5 * e, 7.5), (0, o + 2.3 * e, 8.1), (0, o + 2.2 * e, 8.8), (0, o + 2.9 * e, 9.05), (0, o + 3.9 * e, 8.75)], [.40, .38, .34, .36, .34, .14], 9)); gold += [ball((k * .27, o + 2.75 * e, 9.2), .11) for k in (-1, 1)] + [tube([(k * .2, o + 2.3 * e, 9.1), (k * .5, o + 1.7 * e, 9.5)], [.12, .02], 6) for k in (-1, 1)]
    s += [block((e * 1.75, L + .15, 1.5), (.55, 1.0, 3.0)) for e in (-1, 1)] + [block((0, L + .15, 3.2), (4.3, 1.1, .5), None, .08)]
    for e in (-1, 1):
        for y in (6.5, 2.2, -2.2, -6.5): wood.append(post((e * 2.7, y, 0), .28, 4.6 if (e, y) != (1, 2.2) else 1.6))
    s += [block((e * .75, y, .2), (.3, 1.3, .5)) for e in (-1, 1) for y in np.arange(-1.5, 5.5, 1.35)] + [block((e * 1.5, -L + 1.6, 1.4), (.45, .6, 2.8)) for e in (-1, 1)] + [block((0, -L + 1.2, .9), (2.7, 1.2, .5))]
    c, top = coffer(0, -L + 4.3, 0); s += c + rubble([(6, 4, 0), (-6.3, -5, 0), (3, .5, 0)], 6, .7, .9)
    obs = [made("a", s, "stone", paint_((.52, .56, .60), (.24, .30, .34))), made("w", wood, "stone", paint_((.46, .34, .24), (.22, .20, .17))), made("o", gold, "stone", lambda q: np.where(((np.round(q[1] * 4.9 + 50)) % 2 == 0)[:, None], old(q, (.60, .18, .14), (.28, .18, .16)), old(q, (.78, .62, .30), (.34, .38, .28))), True)]
    g2 = np.random.default_rng(2); obs.append(made("e", [ovoid((g2.uniform(-.45, .45), y, .12), (.24, .28, .16), 7) for y in np.linspace(-1.9, 4.8, 12 if LOW else 24)] + [ball((e * 2.7, y, 2.9), .17) for e in (-1, 1) for y in (6.5, -2.2, -6.5)], "ember", shade=True)); obs.append(made("g", [ring_((0, -L + 4.3, .05), 1.35, .06)], "gleam", shade=True))
    t = np.linspace(0, 1, 14); rel = [tube(np.c_[-.48 + .95 * t, 0 * t, .30 + .62 * t ** 2.2], .15 * (1 - t) ** .8 + .018, 10)] + [ring_x((-.48, 0, .30), .16, .03), ring_x((-.2, 0, .32), .135, .028)] + [block((e * .18 - .1, 0, .09), (.08, .3, .2)) for e in (-1, 1)]
    return obs, rel, top, dict(r=14, lamp=(0, -L + 5.6, 3.3), up=[(4.9, 1.2, 2.35), (-4.5, 4.6, 2.35)])

def sitting(p):
    """A great stone bear, sat up, its paws on its knees."""
    x, y, z = p; q = (np.abs(x), y, z); d = egg(q, (0, -.03, .20), (.175, .155, .22)); d = join(d, egg(q, (0, .0, .36), (.140, .115, .14)), .06); d = join(d, rod(q, (.12, .02, .09), (.15, .19, .07), .085, .060), .04); d = join(d, egg(q, (.15, .215, .075), (.055, .035, .075)), .02)
    d = join(d, rod(q, (.135, .0, .40), (.165, .10, .27), .058, .048), .03); d = join(d, rod(q, (.165, .10, .27), (.120, .185, .185), .048, .044), .02); d = join(d, egg(q, (0, .035, .535), (.110, .105, .100)), .03); d = join(d, rod(p, (0, .10, .515), (0, .185, .500), .055, .040), .02); d = join(d, egg(p, (0, .225, .518), (.026, .016, .017)), .006)
    d = join(d, egg(q, (.085, .01, .625), (.038, .022, .038)), .012); d = cut(d, egg(q, (.085, .035, .625), (.022, .015, .022)), .005); d = cut(d, egg(q, (.045, .122, .560), (.014, .014, .012)), .004); d = cut(d, rod(q, (0, .225, .485), (.045, .165, .478), .005), .004)
    return np.maximum(d + .004 * noise((x, y, z * .4), .022, 5), -.02 - z)

def icevault():
    """North: a vault of cut ice that's never melted, two stone bears sat before it, blue spires all round."""
    s = paving(lambda x, y: np.hypot(x, y) > 10.8 or rng.random() < .05, (10.8, 10.8), 1.8); ice = []
    hole = lambda a, z: -2.5 < a < -1.2 and z > 3.3 + .5 * math.sin(a * 6) or abs((a - math.pi / 2 + math.pi) % math.tau - math.pi) < .36 and z < 2.6
    R = 6.3; ice += ring((0, -1.2), R, 0, 6.2, 1.5, .80, 1.7, gone=hole, lean=lambda t: R * math.sqrt(max(1 - (t * .985) ** 2, .02)))
    for y in np.arange(5.0, 9.4, 1.1):      # the tunnel in
        for a in np.linspace(.12, math.pi - .12, 5 if LOW else 7): ice.append(block((2.15 * math.cos(a), y, 2.35 * math.sin(a) + .15), (.98 if not LOW else 1.5, 1.06, .62), np.c_[(-math.sin(a), 0, math.cos(a)), (0, 1, 0), (-math.cos(a), 0, -math.sin(a))]))
    g = np.random.default_rng(9)
    for i in range(13):
        a = math.pi / 2 + (i + .5) * math.tau / 13
        if i in (0, 12): continue
        for _ in range(3 if LOW else 6): x, y = (9.3 + g.normal() * .6) * math.cos(a + g.normal() * .08), (9.3 + g.normal() * .6) * math.sin(a + g.normal() * .08); ice.append(lathe((x, y, 0), [(0, -.4), (.5 * (k := g.uniform(.5, 1.1)), -.4), (.42 * k, 2.4 * k), (.01, 4.6 * k * g.uniform(.6, 1.1))], 6, 0, turned(a) @ A(about("y", g.uniform(-.05, .45)))))
    c, top = coffer(0, -2.8, 0); s += c + rubble([(5.6, 7.6, 0), (-6.4, 6.6, 0), (2, -3, 0)], 5, .7, .8)
    for e in (-1, 1): s.append(block((e * 5.0, 8.4, .35), (3.2, 3.2, .9), None, .1))
    blue = lambda q: old(q, (.62, .86, .96), (.30, .58, .76))
    obs = [made("a", s, "stone", paint_((.56, .60, .66), (.28, .34, .40))), made("i", ice, "stone", blue)]
    for e in (-1, 1): obs.append(moved(carved("b", sitting, (-.24, -.22, -.03), (.24, .28, .70), .0072, 11000, paint_((.66, .68, .72), (.34, .38, .44))), (e * 5.0, 8.3, .78), -e * .25, .86))
    obs.append(made("g", [ring_((0, -2.8, .05), 1.4, .06), ring_((0, -1.2, .05), 4.6, .07)] + [lathe((5.0 * math.cos(a), 5.0 * math.sin(a) - 1.2, 0), [(0, -.1), (.20, -.1), (.16, 1.1), (.01, 1.7)], 6) for a in (.1, 1.0, 2.15, 3.0, -2.2, -.9)], "gleam"))
    t = np.linspace(0, 1, 12); rel = [tube(np.c_[.40 * np.sin(t * 1.7) - .22, 0 * t, .10 + .95 * t ** .9 - .10 * t], .16 * (1 - t) ** .75 + .008, 10), ring_((-.20, 0, .12), .17, .04), ring_((-.14, 0, .28), .155, .03)]
    return obs, rel, top, dict(r=12.5, lamp=(0, -1.8, 3.3), up=[(5.0, 10.0, .8), (-5.0, 10.0, .8)])

def skull(p):
    """What's left of the biggest of them: a high brow, the hole where its trunk was, the sockets of its tusks."""
    x, y, z = p; q = (np.abs(x), y, z); d = egg(q, (0, -.10, .50), (.34, .34, .36)); d = join(d, egg(q, (.12, -.06, .70), (.22, .26, .20)), .08); d = join(d, egg(q, (0, .14, .34), (.27, .24, .25)), .08); d = join(d, rod(q, (.16, .16, .32), (.24, .40, .14), .115, .090), .05)
    d = join(d, rod(q, (.30, -.02, .40), (.35, .18, .30), .060, .050), .03); d = join(d, egg(q, (.20, -.05, .10), (.12, .26, .14)), .05)
    d = cut(d, egg(q, (.07, .30, .50), (.105, .18, .085)), .03); d = cut(d, egg(q, (.285, .16, .42), (.075, .14, .085)), .02); d = cut(d, egg(q, (.24, .47, .10), (.060, .12, .060)), .01); d = cut(d, egg(q, (0, -.05, .05), (.115, .5, .22)), .03)
    d = cut(d, rod(p, (.10, .02, .92), (.02, -.24, .78), .008), .01); return np.maximum(d + .006 * noise(p, .07, 6), -.03 - z)

def tusks():
    """North: an aisle of tusks, and the old one's skull at the end of it."""
    s = paving(lambda x, y: abs(x) > 3.4 and y > -5 or rng.random() < .07, (6.6, 11.6), 1.8); bone = []; n = 7 if LOW else 16; t = np.linspace(0, 1, n)
    for i, y in enumerate(np.linspace(11.0, -3.0, 7)):
        for e in (-1, 1):
            k = 1.0 - .03 * i
            if (i, e) in ((2, 1), (5, -1)): bone.append(tube(np.c_[e * (3.9 + .6 * t), y + .5 - 4.0 * t, .35 + .25 * np.sin(t * 3)], .42 * (1 - t) ** .6 + .02, 9)); s.append(block((e * 3.9, y, .1), (1.5, 1.5, .9))); continue
            bone.append(tube(np.c_[e * (3.9 + 1.0 * np.sin(t * 2.0) - 4.6 * t ** 2.1) * k, y + .25 * e * t ** 3, .2 + (7.3 * t - 1.0 * t ** 3) * k], .44 * (1 - t) ** .55 + .03, 10)); s.append(block((e * 3.9 * k, y, .2), (1.5, 1.4, 1.0), turned(rng.normal() * .1), .12)); bone.append(tube([(e * (3.9 + .25) * k, y, z) for z in (1.1, 1.35)], [.50, .50], 10))
    for i in range(8): y = 10 - 2.1 * i; bone += [ovoid((-6.6 + .5 * math.sin(i), y - 1.5, .3), (.55, .42, .40), 8), tube([(-6.6 + .5 * math.sin(i), y - 1.5, .5), (-6.6 + .5 * math.sin(i), y - 1.7, 1.5 - .09 * i)], [.18, .07], 6)]
    for e in (-1, 1): a = 1 if LOW else 2; T = np.linspace(0, 1, n * a); bone.append(tube(np.c_[e * (2.45 + 3.7 * np.sin(T * 2.3) * .9 - .9 * T ** 3 * 2), -3.1 + 5.6 * np.sin(T * 1.6) - 1.2 * T ** 4, 1.1 - .8 * np.sin(T * 3.1) + 5.8 * T ** 2.2], .60 * (1 - T) ** .5 + .02, 11))
    c, top = coffer(0, -5.6, 0); s += c + rubble([(6.5, 2, 0), (-5, 9, 0), (6.3, -8, 0)], 6, .8, 1.0)
    ivory = lambda q: old(q, (.88, .82, .66), (.50, .48, .38)); obs = [made("a", s, "stone", paint_((.50, .52, .54), (.26, .30, .32))), made("b", bone, "stone", ivory, True), moved(carved("s", skull, (-.46, -.50, -.04), (.46, .58, .96), .0105, 22000, paint_((.82, .78, .64), (.44, .44, .36))), (0, -8.0, 0), 0, .88)]
    obs.append(made("g", [ring_((0, -5.6, .05), 1.35, .06)] + [ball((e * 2.5, -6.7, 3.7), .30, 12) for e in (-1, 1)] + [ball((e * 3.35, y, 1.22), .15) for e in (-1, 1) for y in (11.0, 8.67, -.67, -3.0)], "gleam", shade=True))
    rel = [ring_((0, 0, .16), .32, .055), ring_((0, 0, .30), .32, .03)] + [tube([(.32 * math.cos(a), .32 * math.sin(a), .2), (.40 * math.cos(a), .40 * math.sin(a), .5), (.34 * math.cos(a), .34 * math.sin(a), .80 + .14 * (i % 2))], [.05, .04, .004], 6) for i, a in enumerate(np.arange(8) * math.tau / 8)]
    return obs, rel, top, dict(r=13.5, lamp=(0, -4.6, 3.0), up=[(6.4, 5, .1), (-3.9, 6.3, .8)])

def forge():
    """North: the first forge, gone cold: black stone, four chimneys, a hammer no hand could lift hung over an anvil to match it."""
    s = paving(lambda x, y: rng.random() < .05, (7.4, 10.6), 2.0); iron, ember = [], []
    for e in (-1, 1):
        for y in (7.6, -7.8):
            n = 6 if LOW else 11; h = 8.0 if (e, y) != (1, 7.6) else 4.4; m = max(2, round(n * h / 8.0))
            for i in range(m): w = 3.0 * (1 - .42 * i / n); s.append(block((e * 5.9, y, (i + .5) * 8.0 / n), (w, w, 8.0 / n - .04), None, .1))
            if h > 5: s.append(block((e * 5.9, y, 8.1), (2.2, 2.2, .4), None, .1)); ember.append(ball((e * 5.9, y, 8.25), .5, 10))
            ember.append(block((e * 5.9 - e * 1.42, y, 1.1), (.25, 1.0, 1.1)))
        s += wall((e * 5.9, 6.1), (e * 5.9, -6.3), 0, 3.6, .9, .80, 1.9, lambda t, z: abs((t % 4.1) - 2.05) < .6 and 1.0 < z < 2.8, .08)
        for y in (4.0, -.2, -4.4): s.append(block((e * 3.9, y, 2.3), (1.1, 1.1, 4.6), None, .12)); s.append(block((e * 3.9, y, 4.75), (1.6, 1.6, .45), None, .1))
        s += wall((e * 4.6, 7.6), (e * 1.7, 7.6), 0, 3.4, 1.0, .8, 1.5)
    s += [block((0, 7.6, 3.75), (6.6, 1.5, .8), None, .12)] + [block((0, y, 5.25), (9.6, 1.1, .7), None, .12) for y in (4.0, -.2, -4.4) if y != 4.0] + [block((2.6, 3.6, .55), (6.0, 1.1, .7), A(about("z", .5)) @ A(about("y", .12)), .12)]
    s += wall((-4.6, -7.8), (4.6, -7.8), 0, 4.4, .9, .8, 1.8)
    # the anvil at the back, and the hammer on its chain
    iron += [block((0, -6.0, .55), (3.6, 1.7, 1.1), None, .12), block((0, -6.0, 1.35), (1.9, 1.15, .7), None, .1), block((.1, -6.0, 2.1), (3.9, 1.6, .9), None, .12), lathe((-1.8, -6.0, 2.2), [(0, 0), (.42, 0), (.34, .9), (.02, 2.0)], 12, 0, about("y", -math.pi / 2))]
    iron += [block((0, -4.4 + .5, 3.75), (2.9, 1.3, 1.3), None, .14), tube([(0, -3.9, 4.3), (0, -3.9, 5.1)], [.16, .16], 7)] + [ring_x((0, -3.9, 4.75), .22, .07)]
    c, top = coffer(0, -2.6, 0); s += c + rubble([(-2.6, 1.5, 0), (7.6, 4.6, 0), (-8, -3, 0)], 6, .9, .9)
    g = np.random.default_rng(5)     # seams in the floor, still hot
    for _ in range(9): x, y = g.uniform(-3.2, 3.2), g.uniform(-4, 6); a = g.uniform(0, 6.28); ember.append(tube([(x + .7 * i * math.cos(a + .5 * math.sin(i * 2)), y + .7 * i * math.sin(a + .5 * math.sin(i * 2)), .05) for i in range(4)], [.02, .07, .06, .01], 5))
    ember += [block((e * 3.3, y, 2.4), (.10, .16, 1.5 - .5 * (k % 2)), A(about("x", .6 * (k - 1)))) for e in (-1, 1) for y in (4.0, -.2, -4.4) for k in range(3)] + [block((0, -5.12, 2.1), (1.6, .10, .14))]
    obs = [made("a", s, "stone", paint_((.24, .24, .28), (.11, .13, .16))), made("i", iron, "stone", paint_((.36, .36, .40), (.26, .22, .20))), made("e", ember, "ember"), made("g", [ring_((0, -2.6, .05), 1.35, .06)], "gleam", shade=True)]
    rel = [tube([(0, 0, .0), (0, 0, .62)], [.055, .05], 9), block((0, 0, .78), (.66, .28, .30), None, .05), block((.36, 0, .78), (.08, .32, .34)), block((-.36, 0, .78), (.08, .32, .34)), ring_((0, 0, .10), .07, .025)]
    return obs, rel, top, dict(r=14, lamp=(0, -1.2, 3.2), up=[(-5.9, 2, 3.7), (5.9, -3, 3.7)])

ALL = {"choir": choir, "steps": steps, "mouth": mouth, "nave": nave, "hands": hands,
       "aerie": aerie, "drum": drum, "glass": glass, "reeds": reeds, "lion": lion, "kings": kings, "azure": azure, "jars": jars, "longhall": longhall, "icevault": icevault, "tusks": tusks, "forge": forge}
# (what each sea's bed and coral are like)
LIKE = {"aerie": 0, "drum": 0, "glass": 0, "reeds": 0, "lion": 1, "kings": 1, "azure": 1, "jars": 1, "longhall": 2, "icevault": 2, "tusks": 2, "forge": 2}
BEDS = [(((.74, .72, .64), (.92, .90, .82)), ((.86, .30, .52), (.96, .74, .34))), (((.66, .44, .26), (.86, .64, .40)), ((.80, .34, .10), (.94, .78, .30))), (((.38, .44, .48), (.60, .66, .70)), ((.30, .44, .74), (.70, .84, .90)))]

def make(name, low):
    global LOW, rng
    LOW, rng = low, np.random.default_rng(list(ALL).index(name) + 5)
    global SAND, CORAL
    if name in LIKE: SAND, CORAL = BEDS[LIKE[name]]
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
