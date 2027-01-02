"""The Frostkin, the werebears of Frostbite Island: four heads of bear, paws, clawed feet, and what they wear against the cold, to go with
the clothes from people.py. After Jacob's own drawing (art/Frostfang and Doom Island Cast.png).

    python3 bearfolk.py [--quick]      writes bears.blend and ../game/data/bears.glb   (then: python3 low.py bears)
"""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
import people
from fishfolk import eyes, LO, HI
from birdfolk import feather, coat_of, plumage

A = np.array
# (for a laptop: the heads' fur in clumps, all of one piece, since loose tufts can't be thinned)
CHUNKY = "--chunky" in sys.argv
TAU = 2 * math.pi


def bear(name, seed, long_=1.0, cheek=1.0, ear=1.0, brow=0.0, pale=(1.75, 1.60, 1.35), scar=False, ruff=1.0):
    """A bear's head on a thick neck. `long_`: its muzzle; `cheek`: how full its face is; `pale`: the muzzle against the rest."""
    at, look, r = A((0.0400, 0.0810, 1.7480)), (0.42, 1.0, 0.02), 0.0128
    tip = A((0, 0.072 + 0.088 * long_, 1.692))
    ears = A((0.0700, -0.012, 1.820 + 0.006 * ear))
    def f(p):
        q = mirror(p)
        d = egg(q, (0, -0.012, 1.744), (0.0900, 0.0980, 0.0860))
        d = join(d, egg(q, (0.050 * cheek, 0.016, 1.694), (0.0500 * cheek, 0.0620, 0.0520)), 0.040)
        # the muzzle: deep at the cheeks, blunt at the end, a chin under it
        d = join(d, rod(q, (0, 0.050, 1.708), tip - (0, 0.012, -0.004), 0.0460, 0.0315), 0.030)
        d = join(d, rod(q, (0, 0.060, 1.676), tip - (0, 0.026, 0.026), 0.0300, 0.0190), 0.016)
        d = join(d, egg(q, (0.0150, tip[1] - 0.010, 1.688), (0.0190, 0.0190, 0.0170)), 0.012)
        # the mouth, turned up a little at its ends
        for a, b in (((0, tip[1] + 0.012, 1.6740), (0.0230, tip[1] - 0.020, 1.6720)), ((0.0230, tip[1] - 0.020, 1.6720), (0.0440, 0.066, 1.6830))): d = cut(d, rod(q, a, b, 0.0026), 0.003)
        d = cut(d, rod(q, (0, tip[1] + 0.010, 1.676), (0, tip[1] + 0.006, 1.698), 0.0018), 0.002)
        # brow
        d = join(d, rod(q, (0.018, 0.0830, 1.7690 - brow), (0.0660, 0.0480, 1.7740), 0.0150, 0.0110), 0.014)
        # ears, round and hollow in front
        e = egg(q, ears, A((0.0340, 0.0170, 0.0350)) * ear)
        e = cut(e, egg(q, ears + (0.001, 0.0170, 0.002), A((0.0220, 0.0140, 0.0230)) * ear), 0.004)
        d = join(d, e, 0.012)
        d = join(d, rod(q, (0, -0.024, 1.42), (0, -0.018, 1.68), 0.0920, 0.0840), 0.045)
        d = join(d, egg(q, (0, -0.018, 1.495), (0.1240, 0.1120, 0.0760)), 0.050)
        ball = np.sqrt(sum((q[i] - at[i]) ** 2 for i in range(3)))
        d = cut(d, ball - r * 0.99, 0.004)
        lid = np.maximum(np.abs(ball - r * 1.10) - r * 0.14, sum((q[i] - at[i]) * (A(look) / np.linalg.norm(look))[i] for i in range(3)) - 0.55 * r)
        d = join(d, lid, 0.004)
        if scar:
            for k in (-1, 0, 1): d = cut(d, rod(p, (0.030 + 0.012 * k, 0.110, 1.790 + 0.004 * k), (0.052 + 0.012 * k, 0.070, 1.716), 0.0022), 0.003)
        return d
    def paint(q):
        x = np.abs(q[0])
        muz = smooth(0.060, 0.092, q[1] - 0.25 * np.maximum(q[2] - 1.708, 0)) * smooth(1.742, 1.722, q[2])
        inner = np.exp(-((x - ears[0]) / 0.020) ** 2 - ((q[2] - ears[2]) / 0.022) ** 2) * smooth(-0.014, 0.000, q[1]) * smooth(1.79, 1.80, q[2])
        socket = np.exp(-((x - at[0]) ** 2 + (q[1] - at[1]) ** 2 + (q[2] - at[2]) ** 2) / 0.018 ** 2)
        c = np.ones((q.shape[1], 3)) * (1 - muz[:, None]) + A(pale) * muz[:, None]
        mouth = smooth(0.0052, 0.0026, np.abs(q[2] - 1.6735 - 0.20 * smooth(0.022, 0.044, x) * 0.045)) * smooth(0.062, 0.070, q[1])
        c = c * (1 - 0.45 * inner[:, None]) * (1 - 0.45 * socket[:, None]) * (1 - 0.55 * mouth[:, None])
        if scar:
            m = np.zeros(q.shape[1])
            for k in (-1, 0, 1):
                t = np.clip((1.790 - q[2]) / 0.074, 0, 1); m = np.maximum(m, smooth(0.0052, 0.0030, np.abs(q[0] - (0.030 + 0.012 * k + 0.022 * t))) * smooth(1.712, 1.718, q[2]) * smooth(1.796, 1.790, q[2]) * (q[1] > 0.02))
            c = c * (1 - m[:, None]) + A((0.62, 0.22, 0.20)) * m[:, None]
        return c * (0.94 + 0.10 * noise(q, 0.02, seed))[:, None]
    def nose(p):
        q = mirror(p)
        d = join(egg(q, tip + (0, 0.010, 0.022), (0.0235, 0.0150, 0.0145)), egg(q, tip + (0.011, 0.012, 0.016), (0.0110, 0.0110, 0.0100)), 0.006)
        return cut(d, rod(q, tip + (0.0105, 0.030, 0.016), tip + (0.0150, 0.014, 0.014), 0.0042), 0.002)
    lo, hi = (-0.15, -0.15, 1.42), (0.15, 0.20, 1.88)
    if CHUNKY:
        bare_ = f
        def f(p):
            q = mirror(p); a = np.arctan2(p[1] + 0.018, p[0]); z = p[2]
            face = smooth(0.045, 0.085, p[1]) * smooth(1.640, 1.665, z) * smooth(1.800, 1.780, z)
            d = bare_(p)
            d2 = join(d, egg(q, (0.066 * cheek, -0.004, 1.690), (0.046 * cheek, 0.060, 0.070)), 0.03)
            # the ruff: three skirts of it, one under another
            for k, (z0, r0) in enumerate(((1.620, 0.112), (1.560, 0.136), (1.495, 0.160))):
                t = (z0 - z) / 0.085; w = r0 * ruff ** 0.5 * (0.80 + 0.24 * np.clip(t, 0, 1)) * (1 + 0.055 * np.abs(np.sin(a * (9 + 2 * k) + k)))
                d2 = join(d2, np.maximum((np.hypot(p[0], p[1] + 0.018) - w) * 0.8, np.maximum(-t, t - 1 + 0.35 * np.abs(np.sin(a * (9 + 2 * k) + k))) * 0.085), 0.008)
            d2 = d2 - 0.0050 * np.abs(noise(p, 0.022, seed, (1, 1, 3)))
            d = d * face + d2 * (1 - face)
            return cut(d, np.sqrt(sum((q[i] - at[i]) ** 2 for i in range(3))) - r * 0.99, 0.004)
        lo, hi = (-0.22, -0.22, 1.40), (0.22, 0.20, 1.88)
        eyes_, paint_ = eyes(at, r, look, (1.0, 1.0), dark=False, iris=1.05), paint
        shaded = lambda q: paint_(q) * (0.80 + 0.34 * smooth(0.1, 0.7, np.abs(noise(q, 0.022, seed, (1, 1, 3)))) + 0.10 * smooth(1.60, 1.40, q[2]))[:, None]
        return merge(name, [clay(name + "head", f, lo, hi, 0.0030, 3900, "down", shaded, 1), clay("nose", nose, (-0.04, tip[1] - 0.02, 1.68), (0.04, tip[1] + 0.05, 1.74), 0.0016, 160, "claw", lambda q: np.full((q.shape[1], 3), 1.5), 1)] + eyes_)
    parts = [clay(name + "head", f, lo, hi, 0.0019, 11000, "down", paint, 3), clay("nose", nose, (-0.04, tip[1] - 0.02, 1.68), (0.04, tip[1] + 0.05, 1.74), 0.0012, 700, "claw", lambda q: np.full((q.shape[1], 3), 1.5), 1)]
    parts += eyes(at, r, look, (1.0, 1.0), dark=False, iris=1.05)
    # fur: short on the face, longest on the cheeks and down the neck
    def bare(p):
        e = np.linalg.norm(A((abs(p[0]), p[1], p[2])) - at)
        return p[2] > 1.440 and e > 0.0230 and not (p[1] > 0.070 and p[2] < 1.738) and not (p[2] > 1.800 and abs(p[0]) > 0.040)
    fur = plumage(f, (0, -0.015, 1.66), 1350, seed, bare, (0.036, 0.060), 0.0056, (0, -0.60, -0.70))
    shade = lambda s, k: (0.80 + 0.40 * s)[:, None] * np.ones(3) * (0.90 + 0.20 * ((k * 37) % 10) / 10)
    parts.append(coat_of(name + "fur", fur, "down", shade))
    tufts, rng = [], np.random.default_rng(seed + 1)
    for s in (-1, 1):
        for k in range(44):
            u = k / 43
            root = A((s * (0.078 * cheek + 0.008 * math.sin(u * 3.1)), 0.034 - 0.060 * u + 0.006 * rng.normal(), 1.718 - 0.060 * u + 0.012 * rng.normal()))
            tufts.append(feather(root, (s * 0.55, -0.35, -0.95 + 0.25 * rng.normal()), (s, 0.3, 0.2), 0.060 * cheek * (0.8 + 0.5 * rng.random()), 0.0056, -0.10, 5, 4, 0.35))
        # round the ears
        for k in range(12):
            a = k / 12 * TAU; root = ears * (s, 1, 1) + A((s * math.cos(a) * 0.029, -0.004, math.sin(a) * 0.030)) * (1, 1, 1) * ear
            if math.sin(a) < -0.5: continue
            tufts.append(feather(root, (s * math.cos(a), -0.35, math.sin(a)), (0, 1, 0), 0.016, 0.0048, 0.0, 5, 4, 0.4))
    for row, (z, r_, n, l) in enumerate([(1.492, 0.113, 46, 0.088), (1.514, 0.110, 46, 0.085), (1.536, 0.105, 44, 0.080), (1.558, 0.099, 42, 0.074), (1.580, 0.094, 40, 0.068), (1.602, 0.090, 38, 0.062)]):
        for k in range(n):
            a = (k + 0.5 * (row % 2) + 0.3 * rng.normal()) / n * TAU
            d = A((math.cos(a), math.sin(a), 0)); tufts.append(feather(A((0, -0.018, z)) + d * (r_, r_ * 0.95, 0), d * 0.55 - (0, 0, 1) + rng.normal(size=3) * 0.12, d + (0, 0, 0.6), l * ruff, 0.0072, 0.10, 5, 4, 0.35))
    parts.append(coat_of(name + "tufts", tufts, "down", shade))
    return merge(name, parts)


def brownbear(): return bear("brownbear", 31, 0.92, 0.96, 1.05, 0.0)
def whitebear(): return bear("whitebear", 32, 1.16, 0.92, 0.82, 0.004, (1.08, 1.05, 0.98), True)
def redbear(): return bear("redbear", 33, 0.82, 1.14, 1.0, -0.002, (1.55, 1.65, 1.70), ruff=1.25)
def blackbear(): return bear("blackbear", 34, 1.04, 1.02, 1.12, 0.005, (4.6, 3.6, 2.7), ruff=1.35)


def plait(points, w, n=11):
    """Three strands over and under one another."""
    p = A(points, float); t = np.linspace(0, 1, len(p)); u = np.linspace(0, 1, n * 6 + 1); line = np.stack([np.interp(u, t, p[:, i]) for i in range(3)], 1); o = []
    for k in range(3):
        a = u * n * math.pi * 0.66 + k * TAU / 3
        o.append(tube(line + np.c_[np.sin(a) * w * 0.62, np.sin(2 * a) * w * 0.34, 0 * a], w * 0.60 * (1 - 0.30 * u), 6))
    return o


def braids():
    """A beard to the chest in three plaits, a gold ring on each."""
    hair, gold, rng = [], [], np.random.default_rng(5)
    for x, y, l in ((-0.036, 0.094, 0.150), (0.0, 0.110, 0.205), (0.036, 0.094, 0.150)):
        a, e = A((x, y, 1.672)), A((x * 1.5, y + 0.055, 1.672 - l))
        hair += plait([a, (a + e) / 2 + (0, 0.022, 0), e], 0.0125, max(6, int(l / 0.022)))
        for h in (0.55, 0.88): c = a + (e - a) * h + (0, 0.022 * 4 * h * (1 - h), 0); d = (e - a) / np.linalg.norm(e - a); gold.append(tube([c - d * 0.009, c + d * 0.009], [0.0150, 0.0150], 12))
        hair.append(feather(e, (0, 0.1, -1), (0, 1, 0), 0.045, 0.011, 0, 5, 5, 0.7)[:2])
    for k in range(46):
        a = (k / 45 - 0.5) * 2.5; root = A((math.sin(a) * 0.064, 0.030 + 0.078 * math.cos(a) ** 2, 1.672 - 0.010 * rng.random()))
        hair.append(feather(root, (math.sin(a) * 0.5, 0.20, -1.0), (math.sin(a), 1.0, 0.1), 0.075 + 0.045 * rng.random(), 0.0100, -0.10, 5, 4, 0.5)[:2])
    return merge("braids", [solid("plaits", *pile(hair), 0, "down", lambda q: (0.86 + 0.18 * noise(q, 0.012, 8))[:, None] * np.ones(3)), solid("rings", *pile(gold), 0, "gold")])


def mane():
    """Long hair: loose down the back, two plaits over the shoulders, a band across the brow with a stud on it."""
    loose, pl, gold, rng = [], [], [], np.random.default_rng(6)
    for row in range(6):
        for k in range(20):
            a = math.pi * (0.06 + 0.88 * (k + 0.5 * (row % 2)) / 19.5); d = A((math.cos(a), -math.sin(a), 0)); z = 1.806 - 0.030 * row
            root = A((0, -0.016, z)) + d * A((0.070 + 0.006 * row, 0.080 + 0.006 * row, 0))
            loose.append(feather(root, d * 0.30 + (0.06 * rng.normal(), 0, -1.0), d + (0, 0, 0.35), 0.19 + 0.10 * rng.random(), 0.0135, 0.10, 7, 5, 0.34)[:2])
    for k in range(18):
        u = k / 17 * 2 - 1; loose.append(feather(A((u * 0.050, 0.040 - 0.02 * u * u, 1.822 - 0.016 * u * u)), (u * 0.9, -0.9, 0.1), (u * 0.2, 0.2, 1), 0.10, 0.0125, -0.10, 7, 5, 0.34)[:2])
    for s in (-1, 1):
        pl += plait([(s * 0.092, 0.020, 1.690), (s * 0.118, 0.070, 1.580), (s * 0.112, 0.128, 1.470), (s * 0.104, 0.150, 1.350)], 0.0150, 15)
        for c in ((s * 0.1155, 0.100, 1.525), (s * 0.104, 0.149, 1.360)): gold.append(tube([A(c) + (0, 0, 0.010), A(c) - (0, 0, 0.010)], [0.0180, 0.0180], 12))
        pl.append(feather((s * 0.104, 0.150, 1.352), (0, 0.05, -1), (0, 1, 0), 0.055, 0.014, 0, 5, 5, 0.7)[:2])
    n = 48; t = np.linspace(0, TAU, n + 1)
    band = tube(np.c_[np.sin(t) * 0.0935, np.cos(t) * 0.1010 - 0.012, 1.782 + 0.004 * np.cos(t)], np.full(n + 1, 0.0070), 8, 0.45, side=(0, 0, 1), ends=False)
    gold.append(cap((0, 0.080, 1.786), 0.0120, (0, 1, 0.3), 1.4, 16, 5))
    return merge("mane", [solid("hair", *pile(loose + pl), 0, "hair", lambda q: (1.0 + 0.35 * noise(q, 0.015, 9))[:, None] * np.ones(3)), solid("band", *band, 0, "leather"), solid("gilt", *pile(gold), 0, "gold")])


def specs():
    """Round wire spectacles, low on the muzzle."""
    w, g = [], []
    for s in (-1, 1):
        c, o = A((s * 0.0385, 0.1020, 1.7440)), A((s * 0.22, 1.0, 0.0)); o /= np.linalg.norm(o); e = np.cross(o, (0, 0, 1))
        t = np.linspace(0, TAU, 33); w.append(tube(c + np.outer(np.cos(t), e) * 0.0225 + np.outer(np.sin(t), (0, 0, 1)) * 0.0225, np.full(33, 0.0017), 7, ends=False))
        w.append(tube([c + A((s * 0.0222, -0.004, 0.006)), (s * 0.090, 0.050, 1.760), (s * 0.097, 0.000, 1.772)], [0.0015, 0.0015, 0.0015], 6))
    w.append(tube([(-0.0170, 0.1055, 1.746), (0, 0.1100, 1.7520), (0.0170, 0.1055, 1.746)], [0.0017] * 3, 6))
    return merge("specs", [solid("wire", *pile(w), 0, "gold")])


def paws():
    o = make_hands(False)
    o.data.materials.clear(); o.data.materials.append(material("down")); o.name = o.data.name = "hide"
    D, WR = people.D, people.WR
    h2 = lambda s, y, n, t: (WR + D * t + A((-D[2], 0, D[0])) * n * -1 + A((0, y, 0))) * (s, 1, 1)
    nails, fur, rng = [], [], np.random.default_rng(7)
    for s in (-1, 1):
        for y, l in ((0.030, 0.040), (0.0105, 0.047), (-0.0095, 0.043), (-0.0275, 0.033)):
            z = 0.080 - abs(y) * 0.22 + l * 0.98; nails.append(tube([h2(s, y * 1.08, -0.026, z - 0.010), h2(s, y * 1.08, -0.034, z + 0.010), h2(s, y * 1.06, -0.047, z + 0.018)], [0.0068, 0.0055, 0.0008], 7))
        for k in range(44):
            a = rng.random() * TAU; t = -0.075 + 0.105 * rng.random(); n = 0.030 * math.cos(a); y = 0.034 * math.sin(a)
            root = h2(s, y, n, t); out = root - h2(s, 0, 0, t); fur.append(feather(root - out * 0.15, D * (s, 1, 1) + rng.normal(size=3) * 0.12, out, 0.045, 0.0075, 0.10, 5, 4, 0.35))
    return merge("paws", [o, solid("nails", *pile(nails), 0, "claw"), coat_of("cuffs", fur, "down", lambda s, k: (0.82 + 0.36 * s)[:, None] * np.ones(3))])


def bearfeet():
    """Broad furry feet under the trousers, five claws to each."""
    def feet():
        ank = A((0.092, -0.012, 0.10)); toes = [(0.045, 0.150), (0.072, 0.168), (0.100, 0.172), (0.128, 0.163), (0.152, 0.142)]
        def f(p):
            q = mirror(p)
            d = rod(q, KNEE - (0, 0, 0.02), ank + (0, 0, 0.08), 0.060, 0.056)
            d = join(d, rod(q, ank + (0, 0, 0.08), ank - (0, 0, 0.05), 0.056, 0.060), 0.03)
            d = join(d, egg(q, (0.098, 0.060, 0.045), (0.066, 0.115, 0.050)), 0.030)
            for x, y in toes: d = join(d, egg(q, (x, y - 0.008, 0.034), (0.0185, 0.028, 0.027)), 0.008)
            return np.maximum(np.maximum(d, p[2] - 0.47), 0.003 - p[2])
        out = [clay("foot", f, (-0.22, -0.13, 0.0), (0.22, 0.21, 0.48), 0.0030, 7000, "down", lambda q: (0.70 + 0.34 * smooth(0.0, 0.08, q[2]) + 0.06 * noise(q, 0.02, 3))[:, None] * np.ones(3), 2)]
        nails, fur, rng = [], [], np.random.default_rng(8)
        for s in (-1, 1):
            for x, y in toes: nails.append(tube([(s * x, y + 0.006, 0.042), (s * x, y + 0.030, 0.038), (s * x, y + 0.046, 0.016)], [0.0090, 0.0072, 0.0010], 7))
            for k in range(150):
                a, z = rng.random() * TAU, 0.07 + 0.36 * rng.random() ** 0.9; c = A((0.091, -0.010, z)); d = A((math.cos(a), math.sin(a), 0)); m = A((s, 1, 1))
                fur.append(feather((c + d * 0.054) * m, (d * 0.25 - (0, 0, 1) + rng.normal(size=3) * 0.10) * m, d * m, 0.060, 0.0105, 0.08, 5, 4, 0.35))
        out.append(solid("nails", *pile(nails), 0, "claw")); out.append(coat_of("shanks", fur, "down", lambda s, k: (0.80 + 0.38 * s)[:, None] * np.ones(3) * (0.9 + 0.2 * ((k * 37) % 10) / 10)))
        return out
    return make_legs(True, feet)


def mantle():
    """A heavy cloak from the shoulders to the calves, a thick roll of fur about the neck, a gilt chain and clasps across the chest."""
    def f(u, v):
        a = math.radians(-118 + 236 * u); z = 1.462 - 1.02 * v
        w = 0.205 + 0.100 * min(1, v * 5) + 0.060 * v; dp = 0.150 + 0.045 * min(1, v * 4) + 0.110 * v
        fold = 1 + 0.055 * v * math.sin(u * 46) + 0.02 * v * math.sin(u * 17 + 1)
        return (math.sin(a) * w * fold, -math.cos(a) * dp * fold - 0.018, z - 0.045 * math.sin(a) ** 2 * min(1, v * 6) * (1 - v))
    n, m = 72, 26; v, t, c = [], [], []
    for side in (0, 1):
        k = len(v)
        for i in range(n + 1):
            for j in range(m + 1):
                p = A(f(i / n, j / m)); out = A((p[0], p[1] + 0.018, 0)); out /= np.linalg.norm(out) + 1e-9; v.append(p + out * (0.007 if side == 0 else -0.007))
                u, w = i / n, j / m; edge = w > 0.90 or u < 0.05 or u > 0.95; knot = (abs(math.sin(u * 60 + math.sin(w * 90) * 1.2)) > 0.55) if edge else 0
                c.append([1.0 - 0.10 * math.sin(u * 46)] * 3 if not edge else ([2.6, 1.9, 0.8] if knot else [0.72] * 3))
        for i in range(n):
            for j in range(m):
                a, b, d, e = k + i * (m + 1) + j, k + (i + 1) * (m + 1) + j, k + (i + 1) * (m + 1) + j + 1, k + i * (m + 1) + j + 1
                t += [(a, b, d), (a, d, e)] if side else [(a, d, b), (a, e, d)]
    cloth = solid("cloth", A(v), A(t), 0, "coat", lambda q, c=A(c): c)
    fur, rng = [], np.random.default_rng(9)
    for k in range(560):
        a = math.radians(-160 + 320 * ((k * 0.618) % 1)); e = rng.random() * TAU; z = 1.470 - 0.020 * abs(math.sin(a)) - 0.035 * (abs(a) > 2.0) * (abs(a) - 2.0)
        mid = A((math.sin(a) * 0.196, -math.cos(a) * 0.150 - 0.014, z)); d = A((math.sin(a), -math.cos(a), 0)); o = d * math.cos(e) + A((0, 0, 1)) * math.sin(e)
        if math.cos(e) < -0.75: continue
        fur.append(feather(mid + o * 0.034, d * 0.75 * (0.6 + math.cos(e)) - (0, 0, 0.55) + o * 0.5 + rng.normal(size=3) * 0.25, o, 0.070 + 0.030 * rng.random(), 0.0120, 0.15, 5, 4, 0.4))
    s_ = np.radians(np.linspace(-160, 160, 45)); roll = tube(np.c_[np.sin(s_) * 0.196, -np.cos(s_) * 0.150 - 0.014, 1.468 - 0.020 * np.abs(np.sin(s_))], np.full(45, 0.042), 9)
    u = np.linspace(-1, 1, 15); chain = [tube(np.c_[u * 0.090, np.full(15, 0.158) + 0.012 * (1 - u * u), 1.395 - 0.050 * (1 - u * u)], np.full(15, 0.0058), 6)] + [tube([(s * 0.098, 0.140, 1.404), (s * 0.100, 0.156, 1.402)], [0.024, 0.020], 14) for s in (-1, 1)]
    return merge("mantle", [cloth, solid("roll", *roll, 0, "feather"), coat_of("pelt", fur, "feather", lambda s, k: (0.62 + 0.55 * s)[:, None] * np.ones(3) * (0.88 + 0.24 * ((k * 37) % 10) / 10)), solid("chain", *pile(chain), 0, "gold")])


def apron():
    """A smith's leather apron: bib and skirt, straps, a pocket with tools in it."""
    def f(u, v):
        x = (u - 0.5) * 2; z = 1.36 - 0.80 * v; w = 0.118 + 0.085 * smooth(0.14, 0.34, v)
        y = 0.172 + 0.022 * math.sin(min(1, v * 2.2) * math.pi) - 0.34 * (x * w) ** 2 / 0.20 + 0.055 * max(0, v - 0.45) + 0.008 * math.sin(x * 9) * v
        return (x * w * 1.05, y, z)
    v, t = [], []; n, m = 22, 30
    for side in (0, 1):
        k = len(v)
        for i in range(n + 1):
            for j in range(m + 1): p = A(f(i / n, j / m)); v.append(p + (0, 0.006 if side else -0.006, 0))
        for i in range(n):
            for j in range(m):
                a, b, d, e = k + i * (m + 1) + j, k + (i + 1) * (m + 1) + j, k + (i + 1) * (m + 1) + j + 1, k + i * (m + 1) + j + 1
                t += [(a, d, b), (a, e, d)] if side else [(a, b, d), (a, d, e)]
    hide = solid("hide", A(v), A(t), 0, "leather", lambda q: (1.5 + 0.35 * noise(q, 0.05, 4) - 0.5 * smooth(0.70, 0.58, q[2]))[:, None] * np.ones(3))
    st = [tube([(s * 0.105, 0.160, 1.350), (s * 0.120, 0.120, 1.455), (s * 0.105, -0.02, 1.490), (s * 0.060, -0.150, 1.380)], [0.017] * 4, 7, 0.25, side=(1, 0, 0)) for s in (-1, 1)]
    a = np.linspace(-2.6, 2.6, 40); st.append(tube(np.c_[np.sin(a) * 0.205, np.cos(a) * 0.168, np.full(40, 1.055)], np.full(40, 0.018), 7, 0.25, side=(0, 0, 1)))
    pocket = lambda q: np.maximum(np.maximum(np.abs(q[0]) - 0.085, np.abs(q[1] - 0.208) - 0.008), np.abs(q[2] - 0.985) - 0.055) - 0.006
    metal = [tube([(x, 0.212, 1.00), (x + 0.004, 0.214, 1.075 + 0.02 * k)], [0.0055, 0.0055], 7) for k, x in enumerate((-0.060, -0.022, 0.020, 0.060))] + [tube([(-0.075, 0.214, 1.085), (-0.045, 0.214, 1.085)], [0.011, 0.011], 8), tube([(0.064, 0.214, 1.125), (0.064, 0.214, 1.160)], [0.013, 0.007], 8)]
    return merge("apron", [hide, solid("straps", *pile(st), 0, "leather"), clay("pocket", pocket, (-0.11, 0.18, 0.91), (0.11, 0.24, 1.06), 0.004, 900, "leather", None, 1), solid("tools", *pile(metal), 0, "steel"), solid("studs", *pile([cap((s * 0.108, 0.176, 1.340), 0.010, (0, 1, 0), 1.4, 10, 4) for s in (-1, 1)]), 0, "gold")])


def hammer():
    """A forge hammer as long as a leg, slung across the back, a star cut in its faces."""
    a, d = A((-0.17, -0.245, 0.72)), A((0.30, -0.02, 0.80)); d /= np.linalg.norm(d); side = np.cross(d, (0, 1, 0)); side /= np.linalg.norm(side); up = np.cross(side, d)
    haft = tube([a, a + d * 0.45, a + d * 0.86], [0.0210, 0.0180, 0.0190], 10); c = a + d * 0.86
    def f(p):
        q = [sum((p[i] - c[i]) * e[i] for i in range(3)) for e in (side, up, d)]
        b = np.maximum(np.maximum(np.abs(q[0]) - 0.120, np.abs(q[1]) - 0.066), np.abs(q[2]) - 0.066); b = np.maximum(b, (np.abs(q[0]) * 0.6 + np.abs(q[1]) + np.abs(q[2])) * 0.62 - 0.108)
        waist = np.maximum(np.abs(np.abs(q[0]) - 0.085) - 0.006, 0.060 - np.maximum(np.abs(q[1]), np.abs(q[2])))
        star = np.minimum(np.minimum(np.abs(q[0]), np.abs(q[2])), np.minimum(np.abs(q[0] - q[2]), np.abs(q[0] + q[2])) * 0.7) - 0.004
        return np.maximum(np.maximum(b, -waist), -np.maximum(np.maximum(star, np.hypot(q[0], q[2]) - 0.050), 0.060 - np.abs(q[1])))
    r = 0.17; head = clay("iron", f, tuple(c - r), tuple(c + r), 0.0046, 3000, "steel", lambda q: (0.55 + 0.12 * noise(q, 0.02, 5))[:, None] * np.ones(3), 0)
    wraps = [tube([a + d * h, a + d * (h + 0.014)], [0.0235, 0.0235], 10) for h in np.linspace(0.02, 0.24, 11)]
    return merge("hammer", [solid("haft", *haft, 0, "boots"), head, solid("wraps", *pile(wraps), 0, "leather")])


def coil():
    """A ferryman's rope, coiled from shoulder to hip."""
    o, rng = [], np.random.default_rng(10); n = 90; t = np.linspace(0, TAU, n)
    for k in range(7):
        a, b = (k % 3 - 1) * 0.026, (k // 3) * 0.022; w = 1 + 0.03 * rng.normal()
        o.append(tube(np.c_[(0.228 + b) * np.cos(t), (0.186 + b) * w * np.sin(t) + 0.004, 1.19 - (0.285 + a) * np.cos(t) + a + 0.008 * np.sin(t * 3 + k)], 0.0135 * (1 + 0.16 * np.sin(t * 60 + k)), 7, ends=False))
    return merge("coil", [solid("rope", *pile(o), 0, "feather", lambda q: (0.78 + 0.18 * noise(q, 0.012, 6))[:, None] * A((1.0, 0.86, 0.62)))])


def lamp():
    """A lit lantern at the hip."""
    c = A((-0.285, 0.055, 0.82)); ring = lambda z, r: tube([c + (0, 0, z - 0.006), c + (0, 0, z + 0.006)], [r, r], 16)
    iron = [ring(-0.075, 0.056), ring(-0.060, 0.050), ring(0.060, 0.050), tube([c + (0, 0, 0.062), c + (0, 0, 0.095), c + (0, 0, 0.110)], [0.054, 0.026, 0.010], 16)] + [tube([c + (0.046 * math.cos(a), 0.046 * math.sin(a), -0.065), c + (0.046 * math.cos(a), 0.046 * math.sin(a), 0.062)], [0.0042, 0.0042], 6) for a in np.arange(6) * TAU / 6]
    t = np.linspace(0, math.pi, 15); iron.append(tube(np.c_[np.full(15, c[0]), c[1] + 0.045 * np.cos(t), c[2] + 0.105 + 0.060 * np.sin(t)], np.full(15, 0.0042), 6))
    strap = tube([c + (0, 0, 0.160), (-0.215, 0.050, 1.050)], [0.008, 0.008], 6)
    return merge("lamp", [solid("iron", *pile(iron), 0, "boots"), solid("flame", *tube([c + (0, 0, z) for z in (-0.058, -0.050, 0.0, 0.045, 0.056)], [0.020, 0.041, 0.041, 0.041, 0.020], 16), 0, "glow", lambda q: np.ones((q.shape[1], 3)) * A((1.7, 0.72, 0.22))), solid("strap", *strap, 0, "leather")])


def main():
    only = [a for a in sys.argv[1:] if not a.startswith("-")]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine, sc.cycles.device = "CYCLES", "CPU"
    obs = []
    for make, how, size in [(brownbear, "head", 512), (whitebear, "head", 512), (redbear, "head", 512), (blackbear, "head", 512), (braids, "hat", 256), (mane, "hair", 512), (specs, "hat", 256), (paws, "hands", 256), (bearfeet, "legs", 512), (mantle, "coat", 1024), (apron, "coat", 512), (hammer, "hip", 256), (coil, "hip", 256), (lamp, "hip", 256)]:
        if only and make.__name__ not in only: continue
        o = make()
        if how in ("head", "hat", "hair"):
            v = verts(o.data); v[:, 2] -= DROP * smooth(1.44, 1.56, v[:, 2]); o.data.vertices.foreach_set("co", v.ravel().astype(np.float32))
        if how == "legs": o.name = o.data.name = "bearfeet"
        weigh(o, how); obs.append((o, size))
        print(f"{o.name}: {len(o.data.polygons)} triangles", flush=True)
    for o, size in obs:
        for k, _ in obs: k.hide_render = k is not o
        bake(o, size // (4 if QUICK else 1))
    bones = skeleton()
    for o, _ in obs:
        o.hide_render = False; o.parent = bones; o.modifiers.new("bones", "ARMATURE").object = bones
    out = os.path.join(HERE, "bears_small.blend") if CHUNKY else "/tmp/bears_try.blend" if only or QUICK else os.path.join(HERE, "bears.blend")
    if not (only or QUICK):
        bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, "../game/data/bears.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=92, export_skins=True, export_animations=False, export_vertex_color="NONE", export_rest_position_armature=True)
    bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=out, compress=True)


if __name__ == "__main__":
    main()
