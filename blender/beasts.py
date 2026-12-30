"""The beasts of the Calm Belt, sculpted in code and finished in Blender: the megalodon, the kraken, the great sea snake and the
giant crab. All our own designs; nothing is taken from anywhere else.

    python3 beasts.py [name ...] [--quick]     writes ../game/data/beast_<name>[_low].glb, beasts.txt (their joints) and beast_<name>.blend

Facing +y, the water about z = 0, sculpted small (a unit is SIZE metres; the game makes them that big). The game moves the joints itself
(src/beasts.rs), so there are no animations in the files. A joint: its name, where it is, and which way it runs (turned about z from +y).
"""
import os, sys, math, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import people, ship
A = np.array
LOOKS.update({
    "hide": ((0.2, 0.25, 0.3), 0.42, 0.0, "skin"), "slime": ((0.4, 0.1, 0.08), 0.28, 0.0, "skin"), "shell": ((0.4, 0.16, 0.08), 0.62, 0.0, "leather"), "coils": ((0.05, 0.2, 0.2), 0.36, 0.0, "scales"),
    "fang": ((0.86, 0.82, 0.70), 0.30, 0.0, None), "orb": ((0.9, 0.6, 0.1), 0.10, 0.0, None), "dark": ((0.01, 0.01, 0.012), 0.08, 0.0, None), "sucker": ((0.72, 0.52, 0.42), 0.4, 0.0, None),
    # what some have and some haven't, by the game's choice (and "gleam", which it lights)
    "gleam": ((0.6, 0.95, 1.0), 0.3, 0.0, None), "some_barnacle": ((0.62, 0.60, 0.52), 0.8, 0.0, "leather"), "some_harpoon": ((0.30, 0.20, 0.12), 0.7, 0.0, "hair"), "some_horn": ((0.30, 0.25, 0.17), 0.4, 0.0, "hair"),
    "some_wreck": ((0.27, 0.19, 0.12), 0.8, 0.0, "hair"), "some_palm": ((0.10, 0.22, 0.05), 0.8, 0.0, "hair"), "some_coral": ((0.8, 0.3, 0.25), 0.6, 0.0, "leather")})
GRAIN["scales"] = (34, 0.8, 0.5); GRAIN["skin"] = (70, 0.35, 0.16); GRAIN["leather"] = (46, 0.6, 0.35)
JOINTS = {}

def groups(ob, w):
    """Weights by joint: {name: array over its points}."""
    for n, v in w.items():
        v = np.broadcast_to(np.asarray(v, float), (len(ob.data.vertices),))
        g = ob.vertex_groups.new(name=n)
        for i in np.nonzero(v > 0.004)[0]:
            g.add([int(i)], float(v[i]), "REPLACE")
    return ob

def hats(names, at, x):
    """Each point shared between the two joints it lies between (`at`: where each joint has it all, going up)."""
    at = np.asarray(at, float)
    return {n: np.interp(x, at, np.eye(len(at))[i]) for i, n in enumerate(names)}

def cone(a, b, r, segs=7):
    a, b = A(a, float), A(b, float)
    return tube([a, a + (b - a) * 0.55, b], [r, r * 0.62, r * 0.05], segs)

def plate(u, v, w, lead, trail, thick, blunt=0.02):
    """A fin: u up its span (0 to 1), v along the body, w through it; its two edges as functions of u."""
    k = np.clip(u, 0, 1)
    a, b = lead(k), trail(k)
    mid, half = (a + b) / 2, np.maximum((a - b) / 2, 0.004)
    edge = np.clip(1 - ((v - mid) / half) ** 2, 0, 1) ** 0.7
    return np.maximum.reduce([np.abs(w) - thick * (1 - 0.72 * k) * edge, np.abs(v - mid) - half, u - 1, -u - 0.15]) * 0.8

def mixed(a, b, k):
    k = np.clip(k, 0, 1)[:, None]
    return A(a) * (1 - k) + A(b) * k

def stem(points, radii, segs=8, fine=4, *more):
    """A tube through a few points, as a smooth curve."""
    from scipy.interpolate import CubicSpline
    k = np.arange(len(points)); u = np.linspace(0, len(points) - 1, (len(points) - 1) * fine + 1)
    return tube(CubicSpline(k, A([A(p, float) for p in points]))(u), np.interp(u, k, radii), segs, *more)

flat = lambda c: lambda q: np.tile(A(c, float), (q.shape[1], 1))

def barnacles(rng, spots, each, size, spread, onto):
    out = []
    for c in spots:
        for _ in range(each):
            p, n = onto(A(c, float) + rng.normal(size=3) * spread)
            r = size * rng.uniform(.5, 1.25)
            out.append(tube([p - n * r * .6, p + n * r * .9, p + n * r * 1.15, p + n * r * .5], [r * 1.25, r * .78, r * .46, r * .22], 7))
    return out

def surface(f, p, inward=(0, 0, 0)):
    """The nearest of a clay's skin to a point, and which way is out."""
    p = A(p, float)
    g = lambda q: float(np.asarray(f([np.array([[[v]]]) for v in q])).ravel()[0])
    for _ in range(14):
        n = A([g(p + d) - g(p - d) for d in np.eye(3) * .004]); n /= np.linalg.norm(n) + 1e-9
        p = p - n * np.clip(g(p), -.05, .05) * .8
    return p, n

# ---- the megalodon ----

GASHES = [((.10, .70, .15), (.17, .55, .12)), ((.13, .69, .13), (.19, .53, .09)), ((.15, .67, .10), (.205, .51, .055)), ((-.21, .12, .10), (-.17, -.12, .15)), ((-.17, -.22, .06), (-.13, -.36, .10))]
def megalodon(low):
    keys = [(-0.92, .018, .026, .030), (-0.72, .040, .052, .022), (-0.42, .110, .130, .008), (-0.05, .190, .215, 0), (0.25, .222, .236, -.004), (0.52, .205, .210, .0), (0.72, .160, .150, .016), (0.88, .098, .082, .036), (0.965, .045, .040, .050), (0.995, .010, .010, .054)]
    def f(p):
        x, y, z = p
        d = np.maximum.reduce([ovals((x, z, y), keys), y - 0.99, -0.92 - y])
        # the mouth, agape under the snout, and the jaw beneath it
        jaw = np.minimum(rod((np.abs(x), y, z), (.142, .47, -.118), (.085, .68, -.158), .040, .034), rod((np.abs(x), y, z), (.085, .68, -.158), (0, .735, -.160), .034, .032))
        d = join(d, jaw, .035)
        d = join(d, egg(p, (0, .53, -.150), (.125, .17, .040)), .04)
        d = cut(d, egg((x, y, z + 0.22 * (y - .66)), (0, .655, -.082), (.122, .165, .046)), .012)
        for i in range(5):
            y0 = .395 - i * .036
            d = cut(d, egg((np.abs(x), y - 0.22 * z, z), (.222 - .003 * i, y0, -.02), (.030, .0065, .092 - i * .006)), .008)
        d = join(d, plate((z - .185) / .30, y, x, lambda u: .16 - .27 * u ** 1.15, lambda u: -.145 - .135 * u ** 2.2, .030), .035)
        d = join(d, plate((z - .085) / .075, y, x, lambda u: -.50 - .07 * u, lambda u: -.565 - .05 * u, .012), .02)
        s = np.abs(x)
        u = (s - .15) / .52
        d = join(d, plate(u, y + 0.0 * x, z + .105 + .20 * u, lambda u: .33 - .33 * u ** 1.1, lambda u: .06 - .185 * u ** 1.7, .026), .04)
        u = (s - .07) / .17
        d = join(d, plate(u, y, z + .10 + .07 * u, lambda u: -.33 - .10 * u, lambda u: -.44 - .06 * u, .014), .02)
        d = cut(d, egg(p, (0, -.115, .40), (.08, .030, .016)), .006); d = cut(d, egg(p, (0, -.03, .325 - .02), (.0001, .0001, .0001)), .001)
        d = cut(d, egg(p, (0, -.150, .34), (.08, .022, .012)), .006); d = cut(d, egg(p, (.60, -.155, -.27), (.030, .030, .10)), .006)
        # the tail: a great crescent
        for up, high in ((1, .44), (-1, .31)):
            d = join(d, plate((up * (z - .03)) / high, y, x, lambda u: -.80 - .27 * u ** 1.1, lambda u: -.965 - .20 * u ** 2.0, .022), .025)
        for s_ in (1,):
            d = join(d, egg((np.abs(x), y, z), (.035, -.76, .02), (.030, .13, .010)), .02)
        # old wounds, cut deep
        for a, b in GASHES:
            d = cut(d, rod(p, a, b, .0075), .010)
        # a ridge of bony plates down its back, and over the eyes
        for i in range(17):
            y0 = .64 - i * .075
            if -.17 < y0 < .20: continue
            top = float(curve([(k[0], k[2] + k[3]) for k in keys], np.array([y0]))[0][0])
            d = join(d, egg((x, y - .35 * (z - top), z), (0, y0, top), (.030 + .012 * (i < 7), .030, .020 + .010 * (i % 2))), .010)
        d = join(d, rod((s, y, z), (.105, .770, .098), (.150, .660, .092), .012, .016), .014)
        d = join(d, egg((s, y, z), (.030, .93, .040), (.012, .012, .008)), .006)
        return d + .0022 * noise(p, .05, 3) + .004 * noise(p, .19, 4) + .0016 * np.sin(y * 150) * smooth(.03, .0, np.abs(z + .02)) * smooth(.15, .3, y)
    def paint(q):
        x, y, z = q
        n = noise(tuple(q), .10, 8) * .5 + noise(tuple(q), .034, 9) * .3
        c = mixed((.80, .80, .74), (.095, .140, .175), (z + .050 - .055 * smooth(.45, .80, y) + .030 * n) / .030)
        c *= (1 + .16 * n)[:, None]
        inside = egg((x, y, z + 0.22 * (y - .66)), (0, .655, -.082), (.127, .170, .050)) < 0
        c[inside] = (.34, .045, .045)
        slit = np.min([egg((np.abs(x), y - 0.22 * z, z), (.222 - .003 * i, .395 - i * .036, -.02), (.032, .0085, .095)) for i in range(5)], axis=0) < 0
        c[slit] = (.10, .02, .025)
        # stripes down its sides, broken like water-light, and its gashes healed pale
        stripe = smooth(.25, .75, np.sin(y * 34 + 2.2 * noise(tuple(q), .16, 15)) * .5 + .5) * smooth(-.02, .06, z) * smooth(.62, .40, y)
        c *= (1 - .52 * stripe)[:, None]
        for a, b in GASHES:
            c[rod(tuple(q), a, b, .014) < 0] = (.52, .36, .33)
        # old scars
        for i, (a, b) in enumerate((((.18, .60, .07), (.20, .34, .15)), ((.19, .10, .13), (.23, -.08, -.02)), ((-.21, .48, .02), (-.23, .28, .10)), ((-.16, -.18, .14), (-.17, -.36, .02)))):
            c[rod(tuple(q), a, b, .008) < .004] = (.50, .47, .45)
        return c
    o = clay("a", f, (-.74, -1.22, -.42), (.74, 1.02, .52), .019 if low else .0105, 2600 if low else 26000, "hide", paint, 3)
    names = ["head", "s1", "s2", "s3", "s4", "s5", "tail"]
    ys = [.42, .16, -.12, -.36, -.56, -.74, -.92]
    def weigh(ob, only=None):
        v = verts(ob.data)
        w = {k: q for k, q in zip(names[::-1], [np.interp(v[:, 1], ys[::-1], np.eye(7)[i]) for i in range(7)])}
        jaw = smooth(-.100, -.128, v[:, 2] + 0.22 * (v[:, 1] - .66)) * smooth(.42, .54, v[:, 1]) if only is None else np.full(len(v), only)
        w = {k: q * (1 - jaw) for k, q in w.items()}
        w["jaw"] = jaw
        return groups(ob, w)
    weigh(o)
    up, down = [], []
    n = 12 if low else 22
    for row in range(1 if low else 2):
        for i in range(n):
            a = -1.28 + 2.56 * i / (n - 1)
            k = 1 - row * .12
            x, y = .118 * k * math.sin(a) / math.sin(1.28), .585 + .215 * k * math.cos(a) - row * .012
            size = (.050 - .018 * abs(a) / 1.28) * (1 - .25 * row)
            up.append(cone((x, y, -.052 - 0.22 * (y - .66)), (x * .97, y - .012, -.052 - 0.22 * (y - .66) - size), .0125))
            y = .560 + .160 * k * math.cos(a) - row * .012
            down.append(cone((x * .92, y, -.128 - 0.22 * (y - .66)), (x * .88, y - .004, -.128 - 0.22 * (y - .66) + size * .9), .0115))
    a = weigh(solid("t", *pile(up), 0, "fang"), 0.0)
    b = weigh(solid("u", *pile(down), 0, "fang"), 1.0)
    e = weigh(solid("e", *pile([ball((s * .151, .700, .052), .0205) for s in (-1, 1)]), 0, "dark"), 0.0)
    rng = np.random.default_rng(3)
    seen = [weigh(solid("b", *pile(barnacles(rng, [(.10, .60, .16), (-.14, .48, .14), (.18, .05, .10), (-.12, .86, .06), (.02, -.35, .13)], 4 if low else 15, .0125, (.045, .055, .03), lambda p: surface(f, p))), 0, "some_barnacle"), 0.0)]
    spears = []
    for (x, y, z), (n0, n1) in (((.09, .22, .20), (.55, -.5)), ((-.13, .02, .17), (-.7, -.35)), ((.07, -.30, .13), (.3, -.75))):
        n = A((n0, n1, .85)); n /= np.linalg.norm(n); c = A((x, y, z)) - n * .03
        spears += [tube([c, c + n * .16, c + n * (.36 if x > 0 else .22)], [.0075] * 3, 7), tube([c + n * (.05 + .006 * k) + .012 * A((math.cos(k * 2.0), math.sin(k * 2.0), 0)) for k in range(12)], [.004] * 12, 4)]
        spears.append(tube([c + n * .10, c + n * .09 + A((.02, -.12, -.02)), c + n * .06 + A((.05, -.26, -.05)), c + A((.06, -.42, -.03))], [.0045] * 4, 4))
    seen.append(weigh(solid("h", *pile(spears), 0, "some_harpoon"), 0.0))
    gums = weigh(solid("g", *pile([tube([(.121 * math.sin(a) / math.sin(1.28), .585 + .215 * math.cos(a), -.056 - .22 * (.585 + .215 * math.cos(a) - .66)) for a in np.linspace(-1.3, 1.3, 19)], [.013] * 19, 6)]), 0, "slime", flat((.42, .10, .10))), 0.0)
    JOINTS["megalodon"] = [(n, 0, y, 0, 0) for n, y in zip(names, ys)] + [("jaw", 0, .47, -.10, 0)]
    return merge("megalodon", [o, a, b, e, gums] + seen)

def ball(c, r, segs=12, rings=8):
    c = A(c, float); r = np.broadcast_to(A(r, float), 3)
    v, t = [], []
    for i in range(rings + 1):
        a = math.pi * i / rings
        for k in range(segs):
            b = 2 * math.pi * k / segs
            v.append(c + r * A((math.sin(a) * math.cos(b), math.sin(a) * math.sin(b), math.cos(a))))
    for i in range(rings):
        for k in range(segs):
            q, w = i * segs + k, i * segs + (k + 1) % segs
            t += [(q, q + segs, w + segs), (q, w + segs, w)]
    return A(v), A(t)

# ---- the kraken ----

ARMS, LONG, PARTS = 8, 2.7, 9
def kraken(low):
    def f(p):
        x, y, z = p
        # a tall hooded mantle leaning back, a heavy brow over two eyes, and the arms' roots
        t = np.clip((z - .22) / 1.05, 0, 1)
        q = (x, y + .10 + .30 * t ** 1.5, z)
        d = ovals(q, [(.05, .30, .30, 0), (.22, .335, .32, 0), (.42, .33, .33, 0), (.68, .42, .40, 0), (.92, .40, .37, 0), (1.12, .27, .25, 0), (1.26, .10, .09, 0), (1.30, .02, .02, 0)])
        d = np.maximum.reduce([d, z - 1.30, .05 - z])
        s = np.abs(x)
        d = join(d, egg(p, (0, 0, .06), (.42, .42, .17)), .10)
        d = join(d, egg((s, y, z), (.20, .235, .36), (.125, .115, .105)), .05)
        d = join(d, rod((s, y, z), (.08, .27, .440), (.30, .17, .475), .050, .034), .05)     # the brow
        d = cut(d, egg((s, y, z), (.215, .325, .355), (.070, .060, .052)), .012)
        for k in range(ARMS):
            a = math.pi / ARMS + k * math.tau / ARMS
            d = join(d, rod(p, (.26 * math.cos(a), .26 * math.sin(a), .04), (.62 * math.cos(a), .62 * math.sin(a), 0), .16, .112), .06)
        # side fins at its peak
        d = join(d, plate((s - .16) / .30, z - .06 * 0, y + .10 + .30 * t ** 1.5, lambda u: 1.18 - .10 * u ** 2, lambda u: .80 + .12 * u, .030), .05)
        for i in range(5):      # ridges over the mantle, each ending in a knob
            a = math.pi * (.16 + .17 * i)
            for k in range(4):
                h = .62 + .16 * k
                d = join(d, egg((s, y + .10 + .30 * t ** 1.5, z), (.41 * math.sin(a) * (1 - .10 * k), .39 * math.cos(a) * (1 - .10 * k), h), (.035, .035, .040)), .035)
        folds = np.sin(np.arctan2(y + .2, x) * 14 + noise(p, .3, 5) * 1.6) * smooth(.4, .7, z)
        return d + .006 * folds + .010 * noise(p, .10, 6) + .004 * noise(p, .035, 7)
    def skin(q, under):
        n = noise(tuple(q), .16, 11) * .6 + noise(tuple(q), .05, 12) * .4
        c = mixed((.33, .055, .045), (.115, .020, .040), .5 + .9 * n)
        c = c * (1 - under)[:, None] + A((.62, .36, .28)) * under[:, None]
        spots = noise(tuple(q), .028, 13) > .62
        c[spots & (under < .4)] *= 1.9
        return c
    o = clay("a", f, (-.80, -.90, -.20), (.80, .80, 1.36), .032 if low else .0165, 2200 if low else 20000, "slime", lambda q: skin(q, smooth(.02, -.08, q[2])), 3)
    groups(o, {"body": 1.0})
    obs, rng = [o], np.random.default_rng(8)
    radius = lambda t: .108 * (1 - t) ** .80 + .012
    shapes, cups, wa, wc = [], [], [], []
    rings, segs = (20, 8) if low else (54, 16)
    names = lambda k: [f"arm{k}.{j}" for j in range(PARTS)]
    knots = np.linspace(0, 1, PARTS)
    at = lambda k, r, z=0.0: A((r * math.cos(math.pi / ARMS + k * math.tau / ARMS), r * math.sin(math.pi / ARMS + k * math.tau / ARMS), z))
    R0 = .46
    for k in range(ARMS):
        ts = np.linspace(0, 1, rings)
        v, t = tube([at(k, R0 + LONG * a) for a in ts], [radius(a) for a in ts], segs)
        shapes.append((v, t))
        wa.append((k, np.clip((np.hypot(v[:, 0], v[:, 1]) - R0) / LONG, 0, 1)))
        side = at(k, 1.0); across = A((-side[1], side[0], 0))
        for i in range(0 if low else 26):
            a = (i + .4) / 27
            for s in (-1, 1):
                r = radius(a)
                c = at(k, R0 + LONG * a) + across * s * r * .42 + A((0, 0, -r * .86))
                vv, tt = tube([c + A((0, 0, r * .10)), c - A((0, 0, r * .10)), c - A((0, 0, r * .16)), c - A((0, 0, r * .05))], [r * .30, r * .36, r * .26, r * .12], 9)
                cups.append((vv, tt)); wc.append((k, np.full(len(vv), a)))
    def arm_weights(ob, ws):
        w, n = {}, len(ob.data.vertices)
        base = 0
        for k, t in ws:
            for j, nm in enumerate(names(k)):
                w.setdefault(nm, np.zeros(n))[base:base + len(t)] = np.interp(t, knots, np.eye(PARTS)[j])
            base += len(t)
        return groups(ob, w)
    obs.append(arm_weights(solid("b", *pile(shapes), 0, "slime", lambda q: skin(q, smooth(-.02, -.07, q[2] / np.maximum(radius(np.clip((np.hypot(q[0], q[1]) - R0) / LONG, 0, .97)) / .108, .1)))), wa))
    if cups:
        obs.append(arm_weights(solid("c", *pile(cups), 0, "sucker"), wc))
    obs.append(groups(solid("d", *pile([ball((s * .208, .300, .355), (.062, .050, .050), 16, 12) for s in (-1, 1)]), 0, "orb"), {"body": 1.0}))
    obs.append(groups(solid("e", *pile([ball((s * .214, .347, .355), (.044, .009, .011)) for s in (-1, 1)]), 0, "dark"), {"body": 1.0}))
    crown = []
    for i in range(9):
        a = -1.9 + 3.8 * i / 8
        c = A((.40 * math.sin(a), .33 * math.cos(a) - .16, .80 + .05 * math.cos(a)))
        out = A((math.sin(a), math.cos(a) * .9, .9)); out /= np.linalg.norm(out)
        big = .26 - .10 * abs(i - 4) / 4
        crown.append(stem([c - out * .05, c + out * big * .5, c + out * big * .85 + A((0, -.05, .02)), c + out * big + A((0, -.12, .05))], [.042, .030, .016, .002], 7 if low else 10))
    obs.append(groups(solid("h", *pile(crown), 0, "some_horn"), {"body": 1.0}))
    lit = []
    for i in range(12 if low else 34):
        a, z = rng.uniform(-2.6, 2.6), rng.uniform(.55, 1.12)
        c, n = surface(f, (.4 * math.sin(a), .38 * math.cos(a) - .10 - .30 * max(0, (z - .22) / 1.05) ** 1.5, z))
        r_ = rng.uniform(.014, .032)
        side_ = np.cross(n, (0, 0, 1.0)); side_ /= np.linalg.norm(side_) + 1e-9; up_ = np.cross(side_, n)
        lit.append(tube([c + n * .006 + (side_ * math.cos(b) + up_ * math.sin(b)) * r_ for b in np.linspace(0, math.tau, 13)], [.0065] * 13, 5, ends=False))
    obs.append(groups(solid("g", *pile(lit), 0, "gleam"), {"body": 1.0}))
    row, wr = [], []
    for k in range(ARMS):
        for i in range(5 if low else 15):
            a = (i + .5) / 16 * (3 if low else 1)
            q = ball(at(k, R0 + LONG * a, radius(a) * .95), (.016 * (1.2 - a),) * 3, 8, 5)
            row.append(q); wr.append((k, np.full(len(q[0]), a)))
    obs.append(arm_weights(solid("i", *pile(row), 0, "gleam"), wr))
    beard = [stem([(x, .40 - abs(x) * .4, .20), (x * 1.2, .52 - abs(x) * .4, .10), (x * 1.3, .56 - abs(x) * .4, -.10 - .1 * math.cos(x * 9))], [.026, .020, .004], 7) for x in np.linspace(-.16, .16, 5)]
    obs.append(groups(solid("j", *pile(beard), 0, "slime", lambda q: skin(q, np.zeros(q.shape[1]))), {"body": 1.0}))
    JOINTS["kraken"] = [("body", 0, 0, 0, 0)] + [(nm, *at(k, R0 + LONG * knots[j]), math.pi / ARMS + k * math.tau / ARMS - math.pi / 2) for k in range(ARMS) for j, nm in enumerate(names(k))]
    return merge("kraken", obs)

# ---- the great sea snake ----

SPINE = 26
def serpent(low):
    LEN = 5.4
    def head(p):
        x, y, z = p
        s = np.abs(x)
        d = np.maximum.reduce([ovals((x, z, y), [(-.40, .118, .112, 0), (-.18, .122, .120, .004), (.0, .150, .122, .016), (.14, .135, .100, .020), (.32, .092, .066, .012), (.46, .074, .050, .004), (.52, .040, .028, .0)]), y - .52, -.40 - y])
        d = join(d, egg((s, y, z), (.105, .10, .085), (.060, .13, .040)), .03)                 # heavy brows
        d = join(d, rod((s, y, z), (.030, .47, .035), (.036, .40, .052), .016, .012), .015)      # nostrils
        # the lower jaw, hung open
        j = np.maximum(ovals((x, z + .085 + .10 * (y - .0), y), [(-.12, .11, .040, 0), (.06, .112, .042, 0), (.30, .074, .032, 0), (.44, .048, .024, 0), (.47, .02, .014, 0)]), np.maximum(y - .47, -.12 - y))
        d = np.minimum(join(d, np.maximum(j, y - .03), .05), j)
        d = cut(d, egg((s, y, z), (.128, .115, .060), (.034, .034, .026)), .008)
        return d + .0035 * noise(p, .045, 21) + .005 * np.maximum(0, np.sin(y * 46) * np.sin(np.arctan2(z, x) * 11)) * smooth(.05, -.1, y)
    r = lambda t: np.interp(t, [0, .04, .30, .62, .86, 1], [.112, .118, .150, .120, .055, .006])
    def skin(q, body):
        x, y, z = q
        n = noise(tuple(q), .13, 23) * .5 + noise(tuple(q), .05, 24) * .4
        band = .5 + .5 * np.sin(y * 15 + n)
        c = mixed((.020, .115, .125), (.040, .250, .200), band * .8 + .3 * n)
        belly = smooth(-.035, -.075, z + (0.0 if body else .02))
        c = c * (1 - belly)[:, None] + A((.62, .60, .40)) * belly[:, None]
        if not body:
            mouth = (y > .02) & (np.abs(z + .045 + .05 * y) < .030) & (np.abs(x) < .10)
            c[mouth] = (.30, .04, .06)
        return c
    o = clay("a", head, (-.24, -.44, -.26), (.24, .56, .20), .017 if low else .0075, 1500 if low else 14000, "coils", lambda q: skin(q, False), 2)
    v = verts(o.data)
    jaw = smooth(-.062, -.085, v[:, 2] + .10 * v[:, 1]) * smooth(-.10, .04, v[:, 1])
    groups(o, {"s0": 1 - jaw, "jaw": jaw})
    rings, segs = (52, 9) if low else (170, 20)
    ts = np.linspace(0, 1, rings)
    y_ = lambda t: -.34 - LEN * t
    ks = np.linspace(0, 1, SPINE)
    names = [f"s{i}" for i in range(SPINE)]
    def weigh(ob):
        t = np.clip((-.34 - verts(ob.data)[:, 1]) / LEN, 0, 1)
        return groups(ob, {n: np.interp(t, ks, np.eye(SPINE)[i]) for i, n in enumerate(names)})
    b = weigh(solid("b", *tube([(0, y_(t), 0) for t in ts], [r(t) for t in ts], segs, 1.0), 0, "coils", lambda q: skin(q, True)))
    # the crest: a spined sail down its back, tall behind the head
    sail, spines = [], []
    n = 22 if low else 60
    for i in range(n):
        t = i / n * .93
        h = float(np.interp(t, [0, .03, .10, .35, .7, .93], [.06, .24, .20, .13, .10, .02]))
        a, bb = y_(t), y_(t + .93 / n)
        z0, z1 = r(t) * .86, r(t + .93 / n) * .86
        h1 = h * .55
        for w in (-.004, .004):
            sail.append((A([(w, a, z0), (w, bb, z1), (w, bb - .05, z1 + h1), (w, a - .08, z0 + h)]), A([(0, 1, 2), (0, 2, 3)] if w < 0 else [(0, 2, 1), (0, 3, 2)])))
        spines.append(tube([(0, a, z0 - .01), (0, a - .035, z0 + h * .5), (0, a - .085, z0 + h * 1.08)], [.012, .008, .002], 5))
    for s in (-1, 1):      # frills behind the jaw
        for i in range(5):
            a = .2 + i * .36
            tip = A((s * (.12 + .23 * math.cos(a - .5)), -.36 - .04 * i, .02 + .26 * math.sin(a - .5)))
            spines.append(tube([(s * .105, -.13, .03 * i - .04), (A((s * .115, -.14, .03 * i - .04)) + tip) / 2 + A((0, .02, 0)), tip], [.012, .008, .002], 5))
            if i:
                q = A([(s * .105, -.13, .03 * i - .04), (s * .105, -.13, .03 * (i - 1) - .04), last * .92 + A((s * .105, -.13, 0)) * .08, tip * .92 + A((s * .105, -.13, 0)) * .08])
                sail += [(q + A((0, w, 0)), A([(0, 1, 2), (0, 2, 3)]) if w > 0 else A([(0, 2, 1), (0, 3, 2)])) for w in (.003, -.003)]
            last = tip
    fin = weigh(solid("c", *pile(sail), 0, "slime", lambda q: mixed((.50, .13, .04), (.78, .40, .08), .5 + 1.2 * noise(tuple(q), .07, 25))))
    sp = weigh(solid("d", *pile(spines), 0, "fang", lambda q: np.tile(A((.42, .34, .20)), (q.shape[1], 1))))
    horns = groups(solid("h", *pile([stem([(s * .075, -.02, .115), (s * .105, -.14, .185), (s * .120, -.29, .215), (s * .110, -.40, .200)], [.028, .022, .013, .002], 8) for s in (-1, 1)]), 0, "fang", lambda q: np.tile(A((.30, .25, .17)), (q.shape[1], 1))), {"s0": 1.0})
    more = [stem([(s * .10, .02 - .07 * i, .07 - .03 * i), (s * (.17 + .02 * i), -.06 - .07 * i, .12 - .05 * i), (s * (.20 + .02 * i), -.20 - .06 * i, .13 - .08 * i)], [.018, .012, .002], 7) for s in (-1, 1) for i in range(3)]
    more += [cone((0, .40 - .07 * i, .028 + .018 * i), (0, .37 - .07 * i, .075 + .026 * i), .012, 7) for i in range(6)] + [cone((s * .035, .36 - .09 * i, -.115 - .01 * i), (s * .045, .30 - .09 * i, -.185 - .012 * i), .011, 7) for i in range(4) for s in (-1, 1)]
    horn2 = groups(solid("k", *pile(more), 0, "some_horn"), {"s0": 1.0})
    whisk = groups(solid("w", *pile([stem([(s * .055, .44, -.01), (s * .13, .46, -.05), (s * .20, .36, -.14), (s * .22, .20, -.20), (s * .20, .06, -.17)], [.011, .009, .007, .005, .001], 6) for s in (-1, 1)] + [stem([(s * .03, .43, -.12), (s * .04, .42, -.20), (s * .05, .34, -.28)], [.009, .006, .001], 6) for s in (-1, 1)]), 0, "slime", flat((.55, .22, .06))), {"s0": 1.0})
    glow = weigh(solid("q", *pile([ball((s * r(t) * .97, y_(t), r(t) * .22), (.010, .026, .012), 8, 5) for s in (-1, 1) for t in np.linspace(.02, .90, 18 if low else 52)]), 0, "gleam"))
    up, down = [], []
    for s in (-1, 1):
        for i in range(8 if low else 13):
            y = .47 - i * .033
            x = float(np.interp(y, [.05, .14, .32, .46, .5], [.125, .115, .076, .058, .03]))
            big = .075 if i in (1, 2) else .030 + .006 * (i % 3)
            up.append(cone((s * x, y, -.024), (s * x * .96, y - .014, -.024 - big), .0095))
            down.append(cone((s * x * .86, y - .02, -.066 - .10 * y), (s * x * .84, y - .03, -.066 - .10 * y + (.055 if i == 0 else .030)), .008))
    a = groups(solid("t", *pile(up), 0, "fang"), {"s0": 1.0}); d = groups(solid("u", *pile(down), 0, "fang"), {"jaw": 1.0})
    e = groups(solid("e", *pile([ball((s * .122, .115, .062), .026) for s in (-1, 1)]), 0, "orb"), {"s0": 1.0})
    g = groups(solid("g", *pile([ball((s * .1455, .122, .063), (.005, .006, .021)) for s in (-1, 1)]), 0, "dark"), {"s0": 1.0})
    JOINTS["serpent"] = [(nm, 0, y_(k), 0, 0) for nm, k in zip(names, ks)] + [("jaw", 0, -.02, -.055, 0)]
    return merge("serpent", [o, b, fin, sp, horns, a, d, e, g, horn2, whisk, glow])

# ---- the giant crab ----

def crab(low):
    rng = np.random.default_rng(12)
    lumps = [(rng.uniform(-.75, .75), rng.uniform(-.45, .40), rng.uniform(.05, .11)) for _ in range(26)]
    lumps = [(x, y, r) for x, y, r in lumps if (x / .9) ** 2 + (y / .62) ** 2 < .8]
    top = lambda x, y: .10 + .36 * np.sqrt(np.clip(1 - (x / 1.02) ** 2 - (y / .70) ** 2, 0, 1))
    def f(p):
        x, y, z = p
        s = np.abs(x)
        d = egg(p, (0, 0, .10), (1.02, .70, .37))
        d = np.maximum(d, -(z + .16 - .05 * np.cos(x * 2)))
        d = join(d, egg(p, (0, .02, -.06), (.80, .56, .20)), .06)
        for x0, y0, r in lumps[:8 if low else 26]:
            d = join(d, egg(p, (x0, y0, float(top(x0, y0)) - .02), (r * 1.2, r * 1.2, r)), .05)
        d = cut(d, rod((s, y, z), (.0, .10, .49), (.36, -.12, .47), .020), .04)                  # the shell's seams
        d = cut(d, rod((s, y, z), (.36, -.12, .47), (.52, -.42, .33), .018), .04)
        for i in range(6):      # a carved front edge, and ridges raying back over the shell
            a = .12 + i * .26
            d = join(d, rod((s, y, z), (.98 * math.sin(a), .665 * math.cos(a), .16), (.55 * math.sin(a), .36 * math.cos(a), .40), .034, .012), .035)
        d = join(d, egg((s, y, z), (.17, .60, .10), (.10, .12, .075)), .04)                       # the face
        d = join(d, egg((s, y, z), (.065, .665, .0), (.055, .045, .12)), .02)                    # mouth plates
        return d + .012 * noise(p, .11, 31) + .006 * noise(p, .04, 32)
    def paint(q, dark=1.0):
        x, y, z = q
        n = noise(tuple(q), .22, 33) * .6 + noise(tuple(q), .07, 34) * .5
        c = mixed((.36, .085, .035), (.60, .230, .085), .5 + .8 * n) * dark
        under = smooth(-.02, -.12, z)
        c = c * (1 - under)[:, None] + A((.66, .48, .30)) * under[:, None]
        weed = smooth(.05, .45, noise(tuple(q), .30, 35) + .2) * smooth(.22, .40, z)
        return c * (1 - weed)[:, None] + A((.075, .130, .045)) * weed[:, None]
    o = groups(clay("a", f, (-1.12, -.82, -.34), (1.12, .84, .56), .036 if low else .0185, 2400 if low else 22000, "shell", paint, 2), {"body": 1.0})
    obs = [o]
    # points round the rim, and barnacles
    spikes = [cone((s * 1.0 * math.sin(a), .69 * math.cos(a), .12), (s * 1.17 * math.sin(a), .80 * math.cos(a), .17), .055, 8) for s in (-1, 1) for a in np.linspace(.42, 1.72, 7)]
    obs.append(groups(solid("b", *pile(spikes), 0, "shell", lambda q: np.tile(A((.62, .36, .18)), (q.shape[1], 1))), {"body": 1.0}))
    barn = []
    for i in range(24 if low else 90):
        g = lumps[rng.integers(len(lumps))]
        x, y = g[0] + rng.normal() * .09, g[1] + rng.normal() * .09
        if (x / 1.0) ** 2 + (y / .68) ** 2 > .8: continue
        z, r = float(top(x, y)) + .025, rng.uniform(.016, .036)
        barn.append(tube([(x, y, z - .03), (x, y, z + r * .9), (x, y, z + r * 1.1), (x, y, z + r * .5)], [r * 1.25, r * .75, r * .45, r * .25], 7))
    obs.append(groups(solid("c", *pile(barn), 0, "sucker", lambda q: np.tile(A((.62, .60, .52)), (q.shape[1], 1))), {"body": 1.0}))
    obs.append(groups(solid("d", *pile([tube([(s * .16, .60, .13), (s * .19, .66, .24), (s * .20, .67, .33)], [.042, .034, .040], 9) for s in (-1, 1)] + [cone((s * (.202 + .014 * j), .665, .372), (s * (.215 + .035 * j), .672, .455 - .02 * abs(j)), .016, 6) for s in (-1, 1) for j in (-1, 0, 1)]), 0, "shell", lambda q: paint(q, 1.2)), {"body": 1.0}))
    obs.append(groups(solid("e", *pile([ball((s * .202, .675, .350), (.044, .044, .036), 14, 10) for s in (-1, 1)]), 0, "orb"), {"body": 1.0}))
    obs.append(groups(solid("f", *pile([ball((s * .206, .7125, .350), (.032, .010, .009)) for s in (-1, 1)]), 0, "dark"), {"body": 1.0}))
    on = lambda x, y, up=.02: A((x, y, float(top(x, y)) + up))
    palm = [tube([on(.05, .0, -.06), on(-.02, -.02, .22), on(-.10, -.02, .46), on(-.13, 0, .62)], [.030, .022, .018, .016], 8), tube([on(-.28, -.16, -.06), on(-.34, -.18, .16), on(-.42, -.16, .34)], [.026, .019, .014], 8), tube([on(.30, -.12, -.06), on(.36, -.16, .12), on(.45, -.16, .25)], [.022, .016, .012], 8)]
    leaf = []
    for c, big in ((on(-.13, 0, .62), .34), (on(-.42, -.16, .34), .27), (on(.45, -.16, .25), .22)):
        for i in range(8):
            a = i * math.tau / 8 + big * 9
            d = A((math.cos(a), math.sin(a), 0)); n = A((-d[1], d[0], 0))
            pts = [c + d * big * t + A((0, 0, big * (.42 * t - .85 * t * t))) for t in np.linspace(0, 1, 7)]
            v = np.concatenate([[p - n * big * .16 * math.sin(math.pi * min(t * .9 + .08, 1)) - A((0, 0, big * .05)), p, p + n * big * .16 * math.sin(math.pi * min(t * .9 + .08, 1)) - A((0, 0, big * .05))] for p, t in zip(pts, np.linspace(0, 1, 7))])
            t_ = [q for j in range(6) for k in range(2) for q in ((3 * j + k, 3 * j + k + 1, 3 * j + k + 4), (3 * j + k, 3 * j + k + 4, 3 * j + k + 3))]
            leaf.append((v, A(t_ + [(b, a_, c_) for a_, b, c_ in t_])))
    tuft = [cone(on(x, y, -.01), on(x, y, .05) + A((rng.normal() * .02, rng.normal() * .02, 0)), .009, 4) for x, y in rng.uniform((-.5, -.36), (.5, .26), (40 if low else 170, 2))]
    obs.append(groups(solid("q", *pile(palm), 0, "some_palm", flat((.30, .20, .11))), {"body": 1.0}))
    obs.append(groups(solid("r", *pile(leaf + tuft), 0, "some_palm", lambda q: mixed((.14, .32, .06), (.36, .56, .13), .5 + noise(tuple(q), .1, 51))), {"body": 1.0}))
    # half a ship, long grown on
    keel = [tube([on(-.55 + .14 * i, .12 * math.sin(i), -.03) for i in range(8)], [.022] * 8, 6)]
    for i in range(6):
        x = -.46 + i * .15
        for s in (-1, 1):
            tall = (.34, .40, .30, .36, .20, .28)[i] * (1 if s < 0 else .62)
            keel.append(tube([on(x, s * .03, -.03), on(x, s * .20, .05), on(x, s * .20, .05) + A((0, s * .06, tall * .6)), on(x, s * .20, .05) + A((0, s * .04, tall))], [.018, .016, .014, .009], 6))
    for z in (.10, .19):
        keel.append(tube([on(-.48, -.24, z + .02), on(-.2, -.255, z), on(.1, -.25, z + .02)], [.014, .016, .014], 5, 2.6, (0, 1, 0)))
    keel += [tube([on(-.10, 0, -.03), on(-.06, -.01, .42), on(.02, -.02, .78)], [.026, .022, .016], 8), tube([on(-.06, -.24, .50), on(-.05, .20, .56)], [.012, .012], 6)]
    rag = []
    for i in range(9):
        y0, y1 = -.22 + i * .045, -.22 + (i + 1) * .045
        z0, long_ = .50 + .06 * i / 9, .30 * (1 - .45 * abs(math.sin(i * 2.3)))
        v = A([on(-.055, y0, z0), on(-.055, y1, z0), on(-.02, y1, z0 - long_), on(-.03, y0, z0 - long_ * .8)]); rag.append((v, A([(0, 1, 2), (0, 2, 3), (0, 2, 1), (0, 3, 2)])))
    obs.append(groups(solid("w", *pile(keel), 0, "some_wreck"), {"body": 1.0}))
    obs.append(groups(solid("x", *pile(rag), 0, "some_wreck", flat((.60, .55, .44))), {"body": 1.0}))
    twig = []
    def grow(c, d, l, r_, n):
        e = c + d * l; twig.append(tube([c, (c + e) / 2 + rng.normal(size=3) * .006, e], [r_, r_ * .85, r_ * .75], 5 if low else 7))
        if n:
            for _ in range(2 if low else 3):
                k = d + rng.normal(size=3) * .55 + A((0, 0, .25)); grow(e, k / np.linalg.norm(k), l * .74, r_ * .74, n - 1)
        else: twig.append(ball(e, r_ * 1.15, 6, 4))
    for x, y in ((-.42, .05), (.38, .10), (.05, -.30), (-.12, .24), (.55, -.15), (-.60, -.20)):
        grow(on(x, y, -.03), A((x * .4, y * .4, .9)), .11, .022, 1 if low else 2)
    obs.append(groups(solid("y", *pile(twig), 0, "some_coral", lambda q: mixed((.62, .10, .09), (.90, .46, .20), .5 + 1.4 * noise(tuple(q), .25, 52))), {"body": 1.0}))
    J = [("body", 0, 0, 0, 0)]
    # the legs: up over a knee and down to a point
    for s, side in ((-1, "L"), (1, "R")):
        for i, a in enumerate((.35, -.02, -.40, -.80)):
            w = A((s * math.cos(a), math.sin(a), 0))
            hip = A((s * .74 * math.cos(a * .8), .52 * math.sin(a), -.02))
            knee, foot = hip + w * .58 + A((0, 0, .30)), hip + w * 1.14 + A((0, 0, -.62))
            shin = knee + (foot - knee) * .30
            g0 = solid("l", *tube([hip, hip + (knee - hip) * .15, (hip + knee) / 2, knee - (knee - hip) * .06, knee], [.07, .095, .085, .070, .050], 7 if low else 14, .72), 0, "shell", lambda q: paint(q, .9))
            obs.append(groups(g0, {f"leg{side}{i}": 1.0}))
            v, t = pile([tube([knee, knee + (foot - knee) * .05, shin, knee + (foot - knee) * .7, foot], [.045, .064, .060, .036, .004], 7 if low else 14, .7)] + [cone(knee + (foot - knee) * k + w * .035, knee + (foot - knee) * k + w * .105, .018, 6) for k in (.18, .34, .5)])
            obs.append(groups(solid("m", v, t, 0, "shell", lambda q: paint(q, .8)), {f"shin{side}{i}": 1.0}))
            J += [(f"leg{side}{i}", *hip, 0), (f"shin{side}{i}", *knee, 0)]
        # the claws: the right one's a monster
        k = 1.32 if s > 0 else 1.0
        root, elbow = A((s * .66, .42, .02)), A((s * 1.05, .74, .16))
        palm = elbow + A((-s * .10, .22, .10)) * 1.0
        obs.append(groups(solid("n", *tube([root, (root + elbow) / 2 + A((0, 0, .04)), elbow], [.085, .125, .095], 8 if low else 16), 0, "shell", lambda q: paint(q)), {f"arm{side}": 1.0}))
        q0 = palm
        def claw(p):
            x, y, z = (p[0] - elbow[0]) * s / k, (p[1] - elbow[1]) / k, (p[2] - elbow[2]) / k
            d = egg((x + .03, y, z), (0, .24, .05), (.165, .27, .185))
            d = join(d, rod((x, y, z), (.02, .42, -.03), (-.02, .70, -.05), .090, .045), .05)
            d = join(d, rod((x, y, z), (-.02, .70, -.05), (-.07, .86, .035), .045, .008), .02)
            for i in range(5):
                d = join(d, egg((x, y, z), (.0 - .005 * i, .44 + i * .075, .035 - .008 * i), (.026, .026, .030)), .012)
            return (d + .008 * noise((x, y, z), .08, 41)) * k
        def finger(p):
            x, y, z = (p[0] - elbow[0]) * s / k, (p[1] - elbow[1]) / k, (p[2] - elbow[2]) / k
            d = join(rod((x, y, z), (.0, .37, .17), (-.02, .62, .215), .082, .056), rod((x, y, z), (-.02, .62, .215), (-.07, .86, .100), .056, .008), .03)
            for i in range(4):
                d = join(d, egg((x, y, z), (-.01, .47 + i * .08, .125 + .010 * i), (.024, .024, .028)), .012)
            return (d + .006 * noise((x, y, z), .08, 42)) * k
        lo, hi = sorted((elbow[0] - s * .26 * k, elbow[0] + s * .26 * k))
        box_ = ((lo, elbow[1] - .10 * k, elbow[2] - .22 * k), (hi, elbow[1] + .94 * k, elbow[2] + .36 * k))
        red = lambda q: mixed((.44, .075, .035), (.70, .30, .13), .4 + noise(tuple(q), .12, 43)) * (1 - .55 * smooth(.62, .85, (q[1] - elbow[1]) / k))[:, None]
        obs.append(groups(clay("o", claw, *box_, .034 if low else .0165, 700 if low else 6000, "shell", red, 2), {f"palm{side}": 1.0}))
        obs.append(groups(clay("p", finger, *box_, .034 if low else .0165, 350 if low else 3000, "shell", red, 2), {f"finger{side}": 1.0}))
        J += [(f"arm{side}", *root, 0), (f"palm{side}", *elbow, 0), (f"finger{side}", *(elbow + A((0, .36 * k, .15 * k))), 0)]
    JOINTS["crab"] = J
    return merge("crab", obs)

# ---- out to the game ----

SIZE = {"megalodon": 13.0, "kraken": 11.0, "serpent": 11.5, "crab": 11.0}

def make(name, low):
    ship.start()
    ob = {"megalodon": megalodon, "kraken": kraken, "serpent": serpent, "crab": crab}[name](low)
    bake(ob, 512 if low or QUICK else 2048)
    arm = bpy.data.objects.new("bones", bpy.data.armatures.new("bones"))
    bpy.context.collection.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    for n, x, y, z, turn in JOINTS[name]:
        e = arm.data.edit_bones.new(n)
        e.head, e.tail = (x, y, z), (x - .05 * math.sin(turn), y + .05 * math.cos(turn), z)
    bpy.ops.object.mode_set(mode="OBJECT")
    ob.parent = arm
    ob.modifiers.new("bones", "ARMATURE").object = arm
    print(name, "low" if low else "full", len(ob.data.polygons), "triangles", [s.material.name for s in ob.material_slots], flush=True)
    bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, f"../game/data/beast_{name}{'_low' if low else ''}.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=90, export_skins=True, export_animations=False, export_vertex_color="NONE", export_rest_position_armature=True)
    if not low:
        bpy.ops.file.pack_all()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, f"beast_{name}.blend"), compress=True)

if __name__ == "__main__":
    want = [a for a in sys.argv[1:] if not a.startswith("-")] or list(SIZE)
    path = os.path.join(HERE, "../game/data/beasts.txt")
    kept = {l.split()[0]: [] for l in open(path) if l[0] not in "/\n"} if os.path.exists(path) else {}
    if kept:
        for l in open(path):
            if l[0] not in "/\n": kept[l.split()[0]].append(l)
    for n in want:
        for low in (False,) if QUICK else (False, True):
            make(n, low)
        kept[n] = [f"{n} size {SIZE[n]}\n"] + [f"{n} {j} {x:.4f} {y:.4f} {z:.4f} {t:.4f}\n" for j, x, y, z, t in JOINTS[n]]
        with open(path, "w") as f:
            f.write("// The beasts' joints, from blender/beasts.py: beast, joint, place, turn about z\n")
            f.writelines(l for k in kept.values() for l in k)
