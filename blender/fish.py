"""What swims in the East Sea and is only its own size: six kinds of fish to catch, a shark, and the captain's rod, line and float.
All our own designs, shaped and painted here in code.

    python3 fish.py       writes ../game/data/catch.glb, catch_low.glb (and fish.blend, to look at)
    python3 fish.py x.png the painted picture alone

Nose to +y, metres, each about its own middle. A fish is two pieces, itself and its tail (`silverling`, `silverling_tail`), so the
tail can beat; the shark's one piece on bones down its back (s0 to s5). Everything's painted into one picture, seen from the side.
"""
import os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter
from people import tube, pile, HERE

A = np.array
SIZE = 2048
SMALL = SIZE - 128                                   # the strip of odds and ends along the bottom
rng = np.random.default_rng(3)
colour = np.zeros((SIZE, SIZE, 3), np.float32) + 0.4
bumps = np.zeros((SIZE, SIZE), np.float32)

def ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)

def mix(a, b, k):
    return a + (b - a) * np.asarray(k)[..., None]

def fuzz(shape, s, seed):
    g = gaussian_filter(np.random.default_rng(seed).normal(size=shape), s, mode="wrap")
    return g / (np.abs(g).max() + 1e-6)

def line(keys):
    k = A(keys, float)
    f = PchipInterpolator(k[:, 0], k[:, 1])
    return lambda t: f(np.clip(t, k[0, 0], k[-1, 0]))

class Kind:
    """long; its outline: how far up the back is, how far down the belly and how wide it is, from the nose (0) to the tail's root (1),
    in parts of its length; the fins as (s along the base from, to, height there: [(s, h, back)], over or under)."""
    def __init__(s, name, long, root, back, belly, wide, tail, fins, side, paint, eye):
        s.name, s.long, s.root = name, long, root
        s.back, s.belly, s.wide = line(back), line(belly), line(wide)
        s.tail, s.fins, s.side, s.paint, s.eye = tail, fins, side, paint, eye
    def y(s, t):
        """How far along (0 nose, 1 the tail's root) to metres."""
        return s.long * (0.5 - t * s.root)

FISH = {}
def kind(*a):
    FISH[a[0]] = Kind(*a)

def shine(t, v, c, top, mid, low):
    """Dark back, bright side, pale belly: v is 1 at the back, -1 at the belly."""
    k = mix(mix(A(low), A(mid), ss(-0.75, -0.15, v)), A(top), ss(0.05, 0.75, v))
    return k

def silver(t, v, n):
    c = shine(t, v, n, (0.10, 0.22, 0.34), (0.70, 0.78, 0.82), (0.90, 0.91, 0.88))
    return mix(c, A((0.30, 0.62, 0.72)), 0.7 * ss(0.10, 0.0, np.abs(v - 0.30)))
def sunny(t, v, n):
    c = shine(t, v, n, (0.74, 0.40, 0.04), (0.98, 0.72, 0.10), (0.98, 0.90, 0.62))
    bars = sum(ss(0.040, 0.022, np.abs(t - b - 0.03 * v * v + n * 0.01)) for b in (0.17, 0.42, 0.68))
    return mix(c, A((0.05, 0.10, 0.20)), np.clip(bars, 0, 1) * 0.92)
def rose(t, v, n):
    c = shine(t, v, n, (0.62, 0.08, 0.07), (0.88, 0.25, 0.18), (0.95, 0.72, 0.64))
    return mix(c, A((0.98, 0.80, 0.55)), 0.45 * ss(0.35, 0.6, fuzz(v.shape, 5, 9) * 2.2) * ss(-0.2, 0.4, v))
def runner(t, v, n):
    c = shine(t, v, n, (0.03, 0.26, 0.26), (0.60, 0.76, 0.74), (0.93, 0.92, 0.88))
    bars = ss(0.1, 0.6, np.sin(t * 62 + 5 * v + 4 * n)) * ss(0.0, 0.22, v)
    return mix(c, A((0.01, 0.06, 0.10)), bars * 0.9)
def moon(t, v, n):
    c = shine(t, v, n, (0.24, 0.30, 0.46), (0.80, 0.84, 0.92), (0.92, 0.86, 0.90))
    spots = ss(0.45, 0.7, fuzz(v.shape, 9, 21) * 2)
    return mix(c, A((0.98, 0.95, 0.86)), spots * 0.8)
def king(t, v, n):
    c = shine(t, v, n, (0.11, 0.10, 0.06), (0.36, 0.30, 0.17), (0.68, 0.60, 0.44))
    c = mix(c, A((0.07, 0.06, 0.04)), 0.75 * ss(0.12, 0.45, fuzz(v.shape, 16, 5) * 1.7) * ss(-0.5, 0.1, v))
    return mix(c, A((0.70, 0.62, 0.34)), 0.8 * ss(0.5, 0.75, fuzz(v.shape, 3.4, 6) * 1.9))
def grey(t, v, n):
    c = mix(A((0.88, 0.88, 0.85)), A((0.25, 0.30, 0.35)), ss(-0.22, -0.02, v + n * 0.10))
    c = mix(c, A((0.15, 0.19, 0.23)), 0.7 * ss(0.4, 0.95, v))
    return c * (1 + 0.10 * fuzz(v.shape, 12, 8))[..., None]

#     name          long  root  back                                                belly                                              wide
kind("silverling", 0.24, 0.80, [(0, 0.01), (0.12, 0.062), (0.4, 0.095), (0.8, 0.045), (1, 0.030)], [(0, 0.01), (0.12, 0.060), (0.42, 0.105), (0.8, 0.040), (1, 0.028)], [(0, 0.008), (0.15, 0.040), (0.42, 0.055), (0.8, 0.022), (1, 0.010)],
     (0.17, 0.17, 0.45), [(0.42, 0.58, [(0, 0.01), (0.25, 0.10), (1, 0.03)], 1), (0.70, 0.86, [(0, 0.01), (0.2, 0.06), (1, 0.02)], -1)], (0.24, -0.35, 0.12), silver, (0.085, 0.20, 0.024))
kind("sunfin", 0.34, 0.80, [(0, 0.02), (0.08, 0.07), (0.38, 0.235), (0.8, 0.085), (1, 0.055)], [(0, 0.02), (0.1, 0.075), (0.45, 0.225), (0.82, 0.08), (1, 0.052)], [(0, 0.015), (0.2, 0.065), (0.45, 0.075), (0.85, 0.028), (1, 0.013)],
     (0.17, 0.18, 0.75), [(0.26, 0.90, [(0, 0.02), (0.2, 0.12), (0.7, 0.15), (1, 0.06)], 1), (0.52, 0.90, [(0, 0.02), (0.3, 0.13), (0.75, 0.12), (1, 0.05)], -1)], (0.32, -0.20, 0.15), sunny, (0.13, 0.22, 0.030))
kind("rosejack", 0.52, 0.80, [(0, 0.02), (0.10, 0.10), (0.30, 0.185), (0.8, 0.062), (1, 0.042)], [(0, 0.02), (0.12, 0.085), (0.4, 0.140), (0.82, 0.055), (1, 0.040)], [(0, 0.018), (0.2, 0.072), (0.4, 0.080), (0.85, 0.028), (1, 0.013)],
     (0.18, 0.17, 0.60), [(0.27, 0.86, [(0, 0.02), (0.08, 0.10), (0.35, 0.085), (0.55, 0.055), (0.8, 0.085), (1, 0.03)], 1), (0.66, 0.86, [(0, 0.02), (0.25, 0.10), (1, 0.03)], -1)], (0.31, -0.25, 0.19), rose, (0.14, 0.30, 0.027))
kind("runner", 0.58, 0.82, [(0, 0.008), (0.14, 0.066), (0.4, 0.092), (0.82, 0.030), (1, 0.013)], [(0, 0.008), (0.14, 0.064), (0.42, 0.098), (0.82, 0.028), (1, 0.013)], [(0, 0.008), (0.16, 0.050), (0.42, 0.070), (0.85, 0.022), (1, 0.010)],
     (0.17, 0.15, 0.25), [(0.32, 0.50, [(0, 0.02), (0.12, 0.095), (0.6, 0.03), (1, 0.01)], 1), (0.62, 0.76, [(0, 0.01), (0.15, 0.07), (1, 0.012)], 1), (0.64, 0.78, [(0, 0.01), (0.15, 0.065), (1, 0.012)], -1)], (0.25, -0.05, 0.12), runner, (0.10, 0.18, 0.019))
kind("moonplate", 0.62, 0.82, [(0, 0.03), (0.07, 0.10), (0.36, 0.330), (0.8, 0.085), (1, 0.035)], [(0, 0.03), (0.1, 0.10), (0.42, 0.300), (0.82, 0.075), (1, 0.033)], [(0, 0.015), (0.2, 0.050), (0.45, 0.058), (0.85, 0.022), (1, 0.010)],
     (0.15, 0.16, 0.40), [(0.36, 0.92, [(0, 0.02), (0.10, 0.20), (0.25, 0.10), (1, 0.03)], 1), (0.42, 0.92, [(0, 0.02), (0.10, 0.18), (0.25, 0.09), (1, 0.03)], -1)], (0.30, -0.10, 0.16), moon, (0.12, 0.10, 0.030))
kind("kingfish", 1.45, 0.82, [(0, 0.03), (0.10, 0.115), (0.34, 0.180), (0.8, 0.080), (1, 0.062)], [(0, 0.05), (0.08, 0.105), (0.36, 0.165), (0.8, 0.075), (1, 0.060)], [(0, 0.045), (0.14, 0.095), (0.36, 0.115), (0.8, 0.045), (1, 0.022)],
     (0.16, 0.135, 0.92), [(0.28, 0.88, [(0, 0.02), (0.1, 0.075), (0.5, 0.060), (0.72, 0.095), (0.92, 0.075), (1, 0.02)], 1), (0.68, 0.88, [(0, 0.02), (0.3, 0.090), (0.8, 0.075), (1, 0.02)], -1)], (0.30, -0.30, 0.16), king, (0.115, 0.40, 0.019))
kind("shark", 3.0, 0.82, [(0, 0.004), (0.08, 0.040), (0.34, 0.088), (0.75, 0.034), (1, 0.017)], [(0, 0.006), (0.10, 0.040), (0.36, 0.075), (0.75, 0.028), (1, 0.017)], [(0, 0.006), (0.08, 0.045), (0.34, 0.078), (0.75, 0.026), (1, 0.013)],
     None, [(0.36, 0.52, [(0, 0.004), (0.55, 0.115), (0.80, 0.128), (1, 0.030)], 1), (0.80, 0.86, [(0, 0.002), (0.6, 0.028), (1, 0.008)], 1), (0.80, 0.87, [(0, 0.002), (0.6, 0.030), (1, 0.008)], -1)], (0.30, -0.45, 0.20), grey, (0.095, 0.05, 0.0050))

FINS = {"silverling": (0.42, 0.52, 0.56), "sunfin": (0.98, 0.62, 0.06), "rosejack": (0.86, 0.16, 0.10), "runner": (0.18, 0.36, 0.38), "moonplate": (0.40, 0.46, 0.66), "kingfish": (0.26, 0.20, 0.10)}
PLACES = {"shark": (0, 0, 2048, 640)}
for i, n in enumerate(("silverling", "sunfin", "rosejack", "runner", "moonplate", "kingfish")):
    PLACES[n] = (i % 2 * 1024, 640 + i // 2 * 426, 1024, 420)

def spot(k, y, z):
    """Where a point of its side is in the picture (pixels)."""
    x0, y0, w, h = PLACES[k.name]
    s = min(w / k.long, h / (k.long * TALL[k.name])) * 0.97
    return x0 + w / 2 - y * s, y0 + h / 2 - (z - MIDS[k.name]) * s

TALL, MIDS = {}, {}
for k in FISH.values():
    t = np.linspace(0, 1, 90)
    hi, lo = max(k.back(t)), max(k.belly(t))
    for a, b, hs, side in k.fins:
        for q in np.linspace(a, b, 9):
            h = float(line(hs)((q - a) / (b - a)))
            if side > 0: hi = max(hi, float(k.back(q)) + h)
            else: lo = max(lo, float(k.belly(q)) + h)
    if k.tail: hi, lo = max(hi, k.tail[1]), max(lo, k.tail[1])
    else: hi, lo = max(hi, 0.175), max(lo, 0.095)
    TALL[k.name], MIDS[k.name] = hi + lo + 0.02, (hi - lo) / 2 * k.long

def picture(k):
    x0, y0, w, h = PLACES[k.name]
    s = min(w / k.long, h / (k.long * TALL[k.name])) * 0.97
    px, py = np.meshgrid(np.arange(w) + 0.5, np.arange(h) + 0.5)
    y, z = (w / 2 - px) / s, (h / 2 - py) / s + MIDS[k.name]
    t = (0.5 - y / k.long) / k.root
    zz = z / k.long
    up, down = k.back(np.clip(t, 0, 1)), k.belly(np.clip(t, 0, 1))
    v = np.where(zz > 0, zz / np.maximum(up, 1e-4), zz / np.maximum(down, 1e-4))
    n = fuzz(v.shape, 14, 4)
    c = k.paint(t, np.clip(v, -1, 1), n)
    b = np.zeros_like(v)
    # scales: rows of overlapping rounds
    if k.name != "shark":
        a = 17.0 if k.name != "kingfish" else 13.0
        # (each one's round edge lies towards the tail, over the next)
        sc = np.zeros_like(v)
        for o in (0, 1):
            row = np.floor(py / a + o * 0.5); u = px / a + o * 0.5
            q = np.hypot(u - np.floor(u) - 0.40, (py / a + o * 0.5 - row - 0.5) * 1.05)
            sc = np.maximum(sc, ss(0.56, 0.30, q) * (0.55 + 0.45 * (u - np.floor(u))))
        sc *= ss(0.20, 0.30, t)
        b += sc * 0.6
        c = c * (0.86 + 0.24 * sc + 0.10 * (1 - ss(0.20, 0.30, t)))[..., None]
        # the line along its side, and its gill cover
        c = c * (1 - 0.35 * ss(0.030, 0.012, np.abs(v - 0.22 + 0.25 * t)) * ss(0.26, 0.32, t))[..., None]
        g = np.abs(t - 0.235 - 0.045 * np.sqrt(np.clip(1 - (v * 1.15) ** 2, 0, 1)))
        c = c * (1 - 0.55 * ss(0.012, 0.0, g) * ss(0.85, 0.6, np.abs(v)))[..., None]
        b -= ss(0.014, 0.0, g) * 1.5
        # its mouth
        m = np.abs(zz + 0.012 + t * 0.10) + np.maximum(t - 0.075, 0) * 3
        c = c * (1 - 0.8 * ss(0.007, 0.002, m) * (t > -0.01))[..., None]
    else:
        for i in range(5):
            g = np.abs(t - (0.232 + i * 0.017) - 0.012 * v) 
            on = ss(0.0032, 0.0012, g) * ss(0.42, 0.30, np.abs(v + 0.05))
            c = c * (1 - 0.8 * on)[..., None]; b -= on * 2
        b += fuzz(v.shape, 1.2, 3) * 0.25
    # fins (and tail): thin and rayed
    out = np.maximum(ss(0.96, 1.04, np.abs(v)), (t > 1.0) * 1.0) if k.tail else ss(0.99, 1.02, np.abs(v)) * 0
    if k.tail:
        fan = np.where(t > 1.0, np.arctan2(zz, (t - 0.86) * k.root) * 46, (y / k.long + np.abs(zz) * 0.5) * 210)
        ray = 0.5 + 0.5 * np.sin(fan)
        near = c[np.arange(h)[:, None].repeat(w, 1), np.clip(px.astype(int), 0, w - 1)]
        f = FINS[k.name]
        edge = ss(0.0, 0.16, np.maximum(np.abs(zz) - np.where(zz > 0, up, down), (t - 1.0) * k.root))
        fc = A(f) * (0.62 + 0.45 * ray)[..., None]
        fc = mix(fc, A((0.03, 0.05, 0.08)) if k.name in ("sunfin", "runner") else A(f) * 1.35 + 0.08, edge * 0.55)
        c = mix(c, fc, out); b = b * (1 - out) + ray * out * 0.8
    else:
        tip = ss(0.0, 0.12, zz - up) * (t > 0.3) * (t < 0.6)
        c = mix(c, A((0.10, 0.13, 0.16)), tip * 0.7)
    colour[y0:y0 + h, x0:x0 + w] = np.clip(c, 0, 1)
    bumps[y0:y0 + h, x0:x0 + w] = b

# the odds and ends, each 120 across along the bottom
ODDS = ["eye", "red", "white", "wood", "iron", "cord", "foam", "mouth", "sharkeye", "pec", *FINS]
def odd(n, u, v):
    """A place in one of the odds and ends (0 to 1 each way), as pixels."""
    return ODDS.index(n) * 128 + 8 + np.asarray(u) * 112, SMALL + 8 + np.asarray(v) * 112

def odds():
    g = (np.arange(128) + 0.5 - 8) / 112
    u, v = np.meshgrid(g, g)
    r = np.hypot(u - 0.5, v - 0.5) * 2
    one = np.ones((128, 128))
    def lay(n, c, b=None):
        i = ODDS.index(n) * 128
        colour[SMALL:, i:i + 128] = np.clip(c, 0, 1)
        bumps[SMALL:, i:i + 128] = 0 if b is None else b
    lay("eye", mix(mix(A((0.90, 0.72, 0.28)), A((0.42, 0.26, 0.08)), ss(0.55, 0.95, r)), A((0.01, 0.01, 0.015)), ss(0.56, 0.48, r)))
    lay("sharkeye", mix(A((0.02, 0.02, 0.025)), A((0.10, 0.11, 0.12)), ss(0.7, 1.0, r)))
    ray = 0.5 + 0.5 * np.sin(u * 60)
    for n, f in FINS.items():
        lay(n, (A(f) * 1.1 + 0.05) * (0.66 + 0.40 * ray)[..., None] * (0.80 + 0.35 * v)[..., None], ray)
    lay("pec", mix(A((0.25, 0.30, 0.35)), A((0.13, 0.16, 0.19)), ss(0.5, 1.0, v)))
    lay("red", A((0.78, 0.09, 0.05)) * (0.92 + 0.12 * fuzz((128, 128), 2, 1))[..., None])
    lay("white", A((0.93, 0.90, 0.82)) * (0.95 + 0.06 * fuzz((128, 128), 2, 2))[..., None])
    w = gaussian_filter(np.random.default_rng(5).normal(size=(128, 128)), (14, 1.0), mode="wrap"); w /= np.abs(w).max()
    lay("wood", A((0.40, 0.235, 0.105)) * (1 + 0.42 * w)[..., None], w)
    lay("iron", A((0.24, 0.24, 0.26)) * (1 + 0.12 * fuzz((128, 128), 3, 6))[..., None])
    k = 0.5 + 0.5 * np.sin((v * 9 + u * 0.7) * 2 * np.pi)
    lay("cord", A((0.70, 0.60, 0.42)) * (0.62 + 0.42 * k)[..., None], k)
    lay("foam", A((0.93, 0.97, 0.98)) * one[..., None])
    lay("mouth", A((0.28, 0.07, 0.07)) * one[..., None])

for k in FISH.values():
    picture(k)
odds()

# ---- shapes: each a list of (points, triangles, where each corner is in the picture) ----

def patch(rows, uv, turn=False):
    """A sheet through rows of points."""
    g = A(rows, float); n, m = g.shape[:2]
    t = []
    for i in range(n - 1):
        for j in range(m - 1):
            a, b, c, d = i * m + j, i * m + j + 1, (i + 1) * m + j + 1, (i + 1) * m + j
            t += [(a, c, b), (a, d, c)] if turn else [(a, b, c), (a, c, d)]
    return g.reshape(-1, 3), A(t), A(uv, float).reshape(-1, 2)

def body(k, along, round_):
    ts = 0.5 - 0.5 * np.cos(np.linspace(0, 1, along) * math.pi * 0.93) ; ts = ts / ts[-1]
    rows, uv = [], []
    for t in ts:
        up, down, wide, y = float(k.back(t)) * k.long, float(k.belly(t)) * k.long, float(k.wide(t)) * k.long, k.y(t)
        row = []
        for a in np.linspace(0, 2 * math.pi, round_ + 1):
            c, s = math.cos(a), math.sin(a)
            z = up * c if c > 0 else down * c
            row.append((wide * math.copysign(abs(s) ** 0.86, s), y, z))
        rows.append(row); uv.append([spot(k, y, p[2] * 0.985) for p in row])
    v, t, q = patch(rows, uv, True)
    n = len(v)
    for i, y in ((0, k.y(0) + 0.002 * k.long), (len(ts) - 1, k.y(1))):
        v = np.vstack([v, [(0, y, 0)]]); q = np.vstack([q, [spot(k, y, 0)]])
        for j in range(round_):
            a, b = i * (round_ + 1) + j, i * (round_ + 1) + j + 1
            t = np.vstack([t, [(a, b, len(v) - 1) if i else (b, a, len(v) - 1)]])
    return v, t, q

def blade(base, edge, thick, uv, rows=4):
    """A fin: from its root along `base` to its edge, both sides of it."""
    base, edge = A(base, float), A(edge, float)
    n = np.cross(edge[len(edge) // 2] - base[len(base) // 2], base[-1] - base[0]); n /= np.linalg.norm(n) + 1e-9
    out = []
    for s in (1, -1):
        g = [[base[j] + (edge[j] - base[j]) * r + n * s * thick * (1 - r) ** 1.3 * math.sin(math.pi * min(max((j + 0.4) / (len(base) - 0.2), 0), 1)) for j in range(len(base))] for r in np.linspace(0, 1, rows)]
        out.append(patch(g, [[uv(p, r, j / (len(base) - 1)) for j, p in enumerate(row)] for r, row in zip(np.linspace(0, 1, rows), g)], s < 0))
    return out

def flat(k):
    return lambda p, r, s: spot(k, p[1], p[2])

def fins(k, fine):
    out = []
    for a, b, hs, side in k.fins:
        f, L = line(hs), k.long
        at = np.linspace(0, 1, fine)
        q = a + (b - a) * at
        z = A([(float(k.back(t)) if side > 0 else -float(k.belly(t))) * 0.80 for t in q])
        top = A([(float(k.back(t)) if side > 0 else -float(k.belly(t))) + side * float(f(s)) for t, s in zip(q, at)])
        lean = (b - a) * k.root * (0.75 if k.name == "shark" else 0.30)
        out += blade([(0, k.y(t), c * L) for t, c in zip(q, z)], [(0, k.y(t) - lean * L * min(float(f(s)) / max(h for _, h in hs), 1), c * L) for t, s, c in zip(q, at, top)], L * (0.010 if k.name == "shark" else 0.006), flat(k))
    # the pair at its sides
    s, drop, reach = k.side
    x, z = float(k.wide(s)) * k.long * 0.86, drop * float(k.belly(s) if drop < 0 else k.back(s)) * k.long
    R = reach * k.long
    for m in (-1, 1):
        if k.name == "shark":
            b = [(m * x * 0.8, k.y(s - 0.02 + 0.11 * q), z) for q in np.linspace(0, 1, fine)]
            e = [(m * (x + R * (0.98 - 0.80 * max(q - 0.12, 0) ** 0.8)), k.y(s + 0.05) - R * (0.40 + 0.34 * q ** 0.7), z - R * (0.30 - 0.20 * q)) for q in np.linspace(0, 1, fine)]
            out += blade(b, e, R * 0.03, lambda p, r, q: odd("pec", q, r))
            # and the little ones further back
            y, c = k.y(0.66), -float(k.belly(0.66)) * k.long * 0.7
            b = [(m * 0.03, y - 0.10 * q, c) for q in np.linspace(0, 1, 4)]
            out += blade(b, [(m * (0.17 - 0.09 * q), y - 0.13 - 0.10 * q, c - 0.09) for q in np.linspace(0, 1, 4)], 0.008, lambda p, r, q: odd("pec", q, r))
        else:
            b = [(m * x, k.y(s) - 0.02 * R * 0, z + R * 0.16 * (0.5 - q)) for q in np.linspace(0, 1, fine)]
            e = [(m * (x + R * 0.48 * math.sin(0.5 + 1.9 * q)), k.y(s) - R * (0.55 + 0.42 * math.sin(math.pi * (0.15 + 0.7 * q))), z + R * (0.34 - 0.72 * q)) for q in np.linspace(0, 1, fine)]
            out += blade(b, e, R * 0.02, lambda p, r, q: odd(k.name, q, r))
    return out

def tail(k, fine):
    """The tail's own piece: forked as deep as it says, its root at the end of the body."""
    L, (long, tall, fork) = k.long, k.tail
    y, h = k.y(1) + 0.02 * L, float(k.back(1)) * L * 0.8
    b = [(0, y, h * (1 - 2 * q)) for q in np.linspace(0, 1, fine)]
    e = [(0, k.y(1) - L * long * (fork + (1 - fork) * abs(1 - 2 * q) ** 1.5), L * tall * math.copysign(abs(1 - 2 * q) ** 0.8, 1 - 2 * q)) for q in np.linspace(0, 1, fine)]
    return blade(b, e, L * 0.007, flat(k), 5)

def eyes(k, fine):
    t, v, r = k.eye
    r *= k.long
    y = k.y(t); up = float(k.back(t)) * k.long
    x, z = float(k.wide(t)) * k.long * math.sqrt(max(1 - v * v, 0)) ** 0.86, v * up
    out = []
    for m in (-1, 1):
        rows = [[(m * (x - r * 0.35 + r * 0.62 * math.cos(b)), y + r * math.sin(b) * math.cos(a), z + r * math.sin(b) * math.sin(a)) for a in np.linspace(0, 2 * math.pi, fine * 2 + 1)] for b in np.linspace(0, math.pi / 2, fine)]
        uv = [[odd("sharkeye" if k.name == "shark" else "eye", 0.5 + 0.49 * math.sin(b) * math.cos(a), 0.5 + 0.49 * math.sin(b) * math.sin(a)) for a in np.linspace(0, 2 * math.pi, fine * 2 + 1)] for b in np.linspace(0, math.pi / 2, fine)]
        out.append(patch(rows, uv, m < 0))
    return out

def shark_tail(k, fine):
    L = k.long
    y, h = k.y(0.96), 0.020 * L
    q = np.linspace(0, 1, fine * 2)
    b = [(0, y - 0.03 * L * abs(1 - 2 * s) * 0 , h * (1 - 2 * s)) for s in q]
    def rim(s):
        # up the leading edge to the tip, back down inside, and out again to the lower tip
        P = [(0.00, -0.02, 0.014), (0.30, -0.130, 0.120), (0.42, -0.192, 0.170), (0.52, -0.135, 0.075), (0.62, -0.088, 0.005), (0.75, -0.105, -0.045), (0.86, -0.128, -0.088), (1.0, -0.03, -0.016)]
        p = A(P); return float(np.interp(s, p[:, 0], p[:, 1])), float(np.interp(s, p[:, 0], p[:, 2]))
    e = [(0, k.y(1) + rim(s)[0] * L + 0.01 * L, rim(s)[1] * L) for s in q]
    return blade(b, e, 0.010 * L, flat(k), 5)

def shark_mouth(k):
    out = []
    y, w, z = k.y(0.125), 0.048 * k.long, -float(k.belly(0.10)) * k.long * 0.80
    arc = [(w * math.sin(a), y - 0.02 * k.long + 0.055 * k.long * math.cos(a), z - 0.010 + 0.028 * abs(math.sin(a)) ** 3) for a in np.linspace(-1.35, 1.35, 15)]
    v, t = tube(arc, [0.016] * 15, 6)
    out.append((v, t, np.tile(A(odd("mouth", 0.5, 0.5)), (len(v), 1))))
    for p in arc[1:-1]:
        c = A(p)
        v = np.vstack([c + (dx, dy, -0.006) for dx, dy in ((-0.011, -0.006), (0.011, -0.006), (0, 0.009))] + [c + (0, 0, -0.036)])
        out.append((v, A([(0, 1, 3), (1, 2, 3), (2, 0, 3)]), np.tile(A(odd("white", 0.5, 0.5)), (4, 1))))
    return out

def stick(points, radii, segs, what, along=3.0):
    v, t = tube(points, radii, segs)
    n = len(points)
    uv = [odd(what, s / segs, (i * along / n) % 1.0) for i in range(n) for s in range(segs)] + [odd(what, 0.5, 0.5)] * 2
    return v, t, A(uv, float)

def rod(fine):
    s = 10 if fine else 5
    bend = lambda y: (0, y, 0.030 * (max(y, 0) / 2.5) ** 2 * -1.0)
    ys = np.linspace(-0.42, 2.55, 16 if fine else 6)
    out = [stick([bend(y) for y in ys], [0.0165 - 0.0125 * ((y + 0.42) / 2.97) ** 0.8 for y in ys], s, "wood", 6)]
    out.append(stick([(0, y, 0) for y in np.linspace(-0.16, 0.12, 8)], [0.0165, 0.0195, 0.0195, 0.0195, 0.0195, 0.0195, 0.0195, 0.0165], s, "cord", 5))
    out.append(stick([(0, -0.435, 0), (0, -0.43, 0), (0, -0.37, 0), (0, -0.365, 0)], [0.012, 0.020, 0.020, 0.016], s, "iron"))
    # the winch under it: a wooden drum between two cheeks, wound with line, and its handle
    y, z = 0.26, -0.052
    out.append(stick([(-0.034, y, z), (-0.032, y, z), (0.032, y, z), (0.034, y, z)], [0.018, 0.026, 0.026, 0.018], s + 2, "cord", 2))
    for x in (-0.037, 0.037):
        out.append(stick([(x - 0.005, y, z), (x - 0.0045, y, z), (x + 0.0045, y, z), (x + 0.005, y, z)], [0.028, 0.040, 0.040, 0.028], s + 4, "wood", 1))
    out.append(stick([(0, y - 0.035, -0.012), (0, y, -0.035), (0, y + 0.035, -0.012)], [0.008] * 3, 6, "iron"))
    out.append(stick([(0.040, y, z), (0.056, y, z), (0.058, y + 0.02, z - 0.03), (0.058, y + 0.028, z - 0.042)], [0.005] * 4, 5, "iron"))
    out.append(stick([(0.058, y + 0.028, z - 0.042), (0.074, y + 0.028, z - 0.042), (0.090, y + 0.028, z - 0.042)], [0.007, 0.010, 0.008], 6, "wood"))
    if fine:
        for y in (0.75, 1.25, 1.75, 2.2, 2.545):
            c = A(bend(y)) - (0, 0, 0.016 - y * 0.002)
            out.append(stick([c + (0.009 * math.cos(a), 0, 0.009 * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 9)], [0.0022] * 9, 4, "iron"))
            out.append(stick([(0, y - 0.022, bend(y)[2]), (0, y + 0.022, bend(y)[2])], [0.0165 - 0.0125 * ((y + 0.42) / 2.97) ** 0.8 + 0.0015] * 2, 6, "cord"))
    return out

def bobber(fine):
    s = 14 if fine else 7
    p = lambda a, b, n: [(0, 0, a + (b - a) * i / (n - 1)) for i in range(n)]
    r = lambda z: 0.052 * math.sqrt(max(1 - (z / 0.085) ** 2, 0.004))
    lo, hi = p(-0.085, 0.004, 7), p(0.004, 0.085, 7)
    return [stick(lo, [r(q[2]) for q in lo], s, "white"), stick(hi, [r(q[2]) * 1.004 for q in hi], s, "red"), stick(p(0.07, 0.21, 3), [0.009, 0.007, 0.004], 6, "wood"), stick(p(0.205, 0.235, 3), [0.004, 0.010, 0.003], 6, "red"), stick(p(-0.15, -0.07, 2), [0.004, 0.008], 5, "wood")]

def ring():
    n = 28
    rows = [[(r * math.cos(a), r * math.sin(a), z) for a in np.linspace(0, 2 * math.pi, n + 1)] for r, z in ((0.80, 0.0), (0.93, 0.05), (1.0, 0.0))]
    return [patch(rows, [[odd("foam", 0.5, 0.5)] * (n + 1)] * 3, True)]

def ball():
    rows = [[(0.5 * math.sin(b) * math.cos(a), 0.5 * math.sin(b) * math.sin(a), 0.5 * math.cos(b)) for a in np.linspace(0, 2 * math.pi, 7)] for b in np.linspace(0, math.pi, 5)]
    return [patch(rows, [[odd("foam", 0.5, 0.5)] * 7] * 5, False)]

# ---- into Blender, and out ----

def build(low):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    from PIL import Image
    size = 1024 if low else SIZE
    paths = []
    gx, gy = np.gradient(gaussian_filter(bumps, 0.7))[::-1]
    n = np.dstack([-gx * 1.1, gy * 1.1, np.ones_like(gx)]); n /= np.linalg.norm(n, axis=2, keepdims=True)
    for what, d in (("colour", colour), ("bumps", n * 0.5 + 0.5)):
        p = f"/tmp/fishing/{what}{'_low' if low else ''}.png"; os.makedirs("/tmp/fishing", exist_ok=True)
        Image.fromarray((np.clip(d, 0, 1) * 255 + 0.5).astype(np.uint8)).resize((size, size), Image.LANCZOS).save(p); paths.append(p)
    m = bpy.data.materials.new("sea"); m.use_nodes = True
    N, L = m.node_tree.nodes, m.node_tree.links
    b = N["Principled BSDF"]; b.inputs["Roughness"].default_value = 0.34
    pic = N.new("ShaderNodeTexImage"); pic.image = bpy.data.images.load(paths[0]); L.new(pic.outputs[0], b.inputs["Base Color"])
    if not low:
        nm = N.new("ShaderNodeTexImage"); nm.image = bpy.data.images.load(paths[1]); nm.image.colorspace_settings.name = "Non-Color"
        k = N.new("ShaderNodeNormalMap"); L.new(nm.outputs[0], k.inputs["Color"]); L.new(k.outputs[0], b.inputs["Normal"])
    def make(name, shapes):
        v, t, q, c = [], [], [], 0
        for a, b_, u in shapes:
            v.append(a); t.append(np.asarray(b_) + c); q.append(u); c += len(a)
        v, t, q = np.vstack(v), np.vstack(t), np.vstack(q)
        area = np.linalg.norm(np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]), axis=1)
        t = t[area > 1e-10]
        me = bpy.data.meshes.new(name); me.from_pydata(v.tolist(), [], t.tolist()); me.materials.append(m)
        uv = me.uv_layers.new(name="uv")
        uv.data.foreach_set("uv", np.column_stack([q[t.ravel(), 0] / SIZE, 1 - q[t.ravel(), 1] / SIZE]).ravel())
        me.polygons.foreach_set("use_smooth", [True] * len(t))
        o = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(o)
        return o, v
    along, round_, fine = (12, 8, 5) if low else (34, 20, 12)
    for k in FISH.values():
        big = k.name in ("shark", "kingfish")
        a, r = (along + 6, round_ + 2) if big else (along, round_)
        shapes = body(k, a, r) , *fins(k, fine), *eyes(k, 3 if low else 6)
        if k.name == "shark":
            shapes = [*shapes, *shark_tail(k, fine), *(shark_mouth(k) if not low else [])]
        o, v = make(k.name, shapes)
        if k.tail:
            make(k.name + "_tail", tail(k, fine if low else 17))
        else:
            arm = bpy.data.objects.new("bones", bpy.data.armatures.new("bones")); bpy.context.collection.objects.link(arm)
            bpy.context.view_layer.objects.active = arm; bpy.ops.object.mode_set(mode="EDIT")
            at = [0.9, 0.45, 0.05, -0.35, -0.75, -1.08]
            for i, y in enumerate(at):
                e = arm.data.edit_bones.new(f"s{i}"); e.head, e.tail = (0, y, 0), (0, y - 0.2, 0)
            bpy.ops.object.mode_set(mode="OBJECT")
            for i, y in enumerate(at):
                g = o.vertex_groups.new(name=f"s{i}")
                hats = np.interp(v[:, 1], sorted(at), np.eye(6)[i][::-1])
                for j in np.nonzero(hats > 0.002)[0]:
                    g.add([int(j)], float(hats[j]), "REPLACE")
            o.parent = arm; o.modifiers.new("bones", "ARMATURE").object = arm
    make("rod", rod(not low)); make("float", bobber(not low)); make("ring", ring()); make("drop", ball())
    make("line", [stick([(0, 0, 0), (0, 1, 0)], [1.0, 1.0], 4, "white")])
    print("low" if low else "full", {o.name: len(o.data.polygons) for o in bpy.data.objects if o.type == "MESH"}, flush=True)
    bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, f"../game/data/catch{'_low' if low else ''}.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=90, export_skins=True, export_animations=False, export_vertex_color="NONE", export_rest_position_armature=True)
    if not low:
        bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "fish.blend"), compress=True)

if __name__ == "__main__":
    if len(sys.argv) > 1:
        from PIL import Image
        Image.fromarray((np.clip(colour, 0, 1) * 255).astype(np.uint8)).save(sys.argv[1])
    else:
        build(True); build(False)
