"""What walls, roofs, doors and rocks are made of: each surface is modelled in Blender (every stone, tile, plank, straw
and leaf a thing of its own), looked at from straight above, and kept as pictures that repeat: colour, bumps, and a
smaller colour one with its shadows painted in for laptops.

    python3 blender/surfaces.py [names...]      -> game/data/surfaces/<Name>.jpg, <Name>_n.jpg, <Name>_low.jpg

All of it is our own. Up in a picture is up on a wall. `SIZE` is how many metres a picture covers: the engine's own
measure for that surface. `MEAN` is the colour it averages to, which every isle's own colours are reckoned from.
"""
import math, os, random, sys
import bpy, bmesh
import numpy as np
import OpenEXR
from mathutils import Matrix, Vector, noise
from PIL import Image

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'game', 'data', 'surfaces')
N, LOW = 1024, 512
SIZE = dict(Plaster=3, Timber=1.5, Stone=2, Terracotta=1.2, Slate=1.2, Brick=1, Door=1, Shutter=1, Frame=1, PaleStone=6, Rock=7, Thatch=2, Iron=1, Leaf=1, Snow=6)
MEAN = dict(Plaster=(211, 207, 196), Timber=(66, 46, 33), Stone=(168, 161, 151), Terracotta=(132, 76, 55), Slate=(70, 75, 86), Brick=(135, 87, 74), Door=(98, 65, 42),
            Shutter=(200, 200, 200), Frame=(222, 220, 210), PaleStone=(232, 221, 204), Rock=(144, 137, 134), Thatch=(177, 140, 76), Iron=(30, 29, 33), Leaf=(69, 118, 42), Snow=(225, 230, 239))

# ---- noise that repeats ----

def spread(seed, power=2.0, ax=1.0, ay=1.0, low=0.0, high=1e9, n=N):
    """Noise that repeats, 0 on average and 1 in spread. `ax`, `ay`: how much finer it is across and down."""
    r = np.random.default_rng(seed)
    f = np.fft.fft2(r.standard_normal((n, n)))
    ky, kx = np.meshgrid(np.fft.fftfreq(n) * n, np.fft.fftfreq(n) * n, indexing='ij')
    k = np.sqrt((kx / ax) ** 2 + (ky / ay) ** 2)
    k[0, 0] = 1
    f *= k ** (-power / 1.0) * (k >= low) * (k <= high)
    f[0, 0] = 0
    out = np.real(np.fft.ifft2(f))
    return out / (out.std() + 1e-9)

def blur(a, s):
    """Softens it, still repeating. `s` in pixels."""
    n = a.shape[0]
    ky, kx = np.meshgrid(np.fft.fftfreq(n), np.fft.fftfreq(n), indexing='ij')
    g = np.exp(-2 * (math.pi * s) ** 2 * (kx * kx + ky * ky))
    return np.real(np.fft.ifft2(np.fft.fft2(a) * g))

def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)

def warp(a, dx, dy):
    """Looks `a` up a little way off, `dx` and `dy` pixels."""
    n = a.shape[0]
    y, x = np.meshgrid(np.arange(n), np.arange(n), indexing='ij')
    x, y = x + dx, y + dy
    x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = x - x0, y - y0
    g = lambda j, i: a[j % n, i % n]
    return (g(y0, x0) * (1 - fx) + g(y0, x0 + 1) * fx) * (1 - fy) + (g(y0 + 1, x0) * (1 - fx) + g(y0 + 1, x0 + 1) * fx) * fy

# ---- modelling ----

def clean():
    bpy.ops.wm.read_factory_settings(use_empty=True)

class Pile:
    """Everything in one mesh; each thing has a number of its own (kept as its colour) and is there again past each edge it
    crosses, so the picture repeats."""
    def __init__(self, size, again=True):
        self.again = again
        self.size, self.v, self.f, self.c = size, [], [], []

    def add(self, verts, faces, key):
        s = self.size
        xs, ys = [p[0] for p in verts], [p[1] for p in verts]
        for dx in (-s, 0, s) if self.again else (0,):
            if max(xs) + dx < -0.02 or min(xs) + dx > s + 0.02: continue
            for dy in (-s, 0, s) if self.again else (0,):
                if max(ys) + dy < -0.02 or min(ys) + dy > s + 0.02: continue
                b = len(self.v)
                self.v += [(p[0] + dx, p[1] + dy, p[2]) for p in verts]
                self.f += [tuple(b + i for i in f) for f in faces]
                self.c += [key] * len(faces)

    def shoot(self, samples=48, reach=0.05):
        """From straight above: how high, which thing, and how open to the light."""
        me = bpy.data.meshes.new('pile')
        me.from_pydata(self.v, [], self.f)
        me.shade_smooth()
        a = me.attributes.new('key', 'FLOAT_COLOR', 'FACE')
        a.data.foreach_set('color', np.array([(k[0], k[1], k[2], 1.0) for k in self.c], dtype=np.float32).ravel())
        o = bpy.data.objects.new('pile', me)
        sc = bpy.context.scene
        sc.collection.objects.link(o)
        m = bpy.data.materials.new('m')
        m.use_nodes = True
        t = m.node_tree
        t.nodes.clear()
        at, em, out = t.nodes.new('ShaderNodeAttribute'), t.nodes.new('ShaderNodeEmission'), t.nodes.new('ShaderNodeOutputMaterial')
        at.attribute_name = 'key'
        t.links.new(at.outputs['Color'], em.inputs['Color'])
        t.links.new(em.outputs[0], out.inputs[0])
        me.materials.append(m)
        cam = bpy.data.cameras.new('c')
        cam.type, cam.ortho_scale, cam.clip_end = 'ORTHO', self.size, 100
        c = bpy.data.objects.new('c', cam)
        c.location = (self.size / 2, self.size / 2, 10)
        sc.collection.objects.link(c)
        sc.camera = c
        w = bpy.data.worlds.new('w')
        sc.world = w
        w.light_settings.distance = reach
        sc.render.engine = 'CYCLES'
        sc.cycles.samples = samples
        sc.cycles.use_denoising = False
        sc.cycles.pixel_filter_type = 'BOX'
        sc.cycles.filter_width = 1.0
        sc.render.resolution_x = sc.render.resolution_y = N
        sc.view_layers[0].use_pass_z = True
        sc.view_layers[0].use_pass_ambient_occlusion = True
        sc.view_settings.view_transform = 'Raw'
        im = sc.render.image_settings
        if hasattr(im, 'media_type'): im.media_type = 'MULTI_LAYER_IMAGE'
        im.file_format, im.color_depth = 'OPEN_EXR_MULTILAYER', '32'
        sc.render.filepath = '/tmp/surface.exr'
        bpy.ops.render.render(write_still=True)
        ch = {k: v for part in OpenEXR.File('/tmp/surface.exr').parts for k, v in part.channels.items()}
        z = key = ao = None
        for k, v in ch.items():
            p = v.pixels
            if 'Combined' in k: key = p[..., :3]
            elif 'Depth' in k: z = p if p.ndim == 2 else p[..., 0]
            elif 'AO' in k or 'Ambient' in k: ao = p if p.ndim == 2 else p[..., 0]
        return 10 - np.asarray(z, dtype=float), np.asarray(key, dtype=float), np.clip(np.asarray(ao, dtype=float), 0, 1)

def slab(x0, y0, x1, y1, top, deep, round_, rough, seed, cuts=7, lean=(0.0, 0.0), sag=0.0, chip=0.0):
    """A stone, brick or tile lying flat: rounded edges, a rough top, corners knocked off. `lean`: how much its top rises
    to the right and up the picture. `sag`: arched across."""
    w, h = x1 - x0, y1 - y0
    nx, ny = max(4, int(cuts * w / min(w, h))), max(4, int(cuts * h / min(w, h)))
    nx, ny = min(nx, 30), min(ny, 30)
    # rows close together at the edges, where it's rounded
    def at(n, l):
        e = min(round_ * 1.05, l * 0.3)
        return [0, e * 0.12, e * 0.35, e * 0.65, e] + [e + (l - 2 * e) * i / n for i in range(1, n)] + [l - e, l - e * 0.65, l - e * 0.35, l - e * 0.12, l]
    X, Y = at(nx, w), at(ny, h)
    v, f = [], []
    o = Vector((seed * 13.7 % 91, seed * 7.3 % 83, seed * 3.1 % 77))
    for y in Y:
        for x in X:
            ex, ey = max(0, round_ - min(x, w - x)), max(0, round_ - min(y, h - y))
            d = min(1.0, math.hypot(ex, ey) / round_)
            z = top - round_ * (1 - math.sqrt(max(0.0, 1 - d * d)))
            z += lean[0] * (x / w - 0.5) + lean[1] * (y / h - 0.5) + sag * (math.sin(math.pi * x / w) - 0.6)
            p = Vector((x, y, 0))
            z += rough * (noise.noise(p * 5 / min(w, h) + o) + 0.6 * noise.noise(p * 13 / min(w, h) + o))
            # the outline wanders a bit, and corners are gone
            wob = rough * 1.4
            nx_, ny_ = noise.noise(p * 6 / min(w, h) + o * 2), noise.noise(p * 6 / min(w, h) + o * 3)
            edge = 1.0 if d > 0 else 0.0
            if chip:
                c = noise.noise(p * 3.2 / min(w, h) + o * 4) - 0.22
                if c > 0: z -= chip * min(1.0, c * 4) * step(0.45, 0.0, min(x, w - x, y, h - y) / (0.3 * min(w, h)))
            v.append((x0 + x + nx_ * wob * edge, y0 + y + ny_ * wob * edge, float(z)))
    a = len(X)
    for j in range(len(Y) - 1):
        for i in range(a - 1):
            f.append((j * a + i, j * a + i + 1, (j + 1) * a + i + 1, (j + 1) * a + i))
    # sides down
    ring = [i for i in range(a)] + [j * a + a - 1 for j in range(1, len(Y))] + [(len(Y) - 1) * a + i for i in range(a - 2, -1, -1)] + [j * a for j in range(len(Y) - 2, 0, -1)]
    b = len(v)
    v += [(v[i][0], v[i][1], v[i][2] - deep) for i in ring]
    for k in range(len(ring)):
        q = (k + 1) % len(ring)
        f.append((ring[q], ring[k], b + k, b + q))
    return v, f

def floor_(p, z, key=(0, 0, 0)):
    s = p.size
    p.v += [(-1, -1, z), (s + 1, -1, z), (s + 1, s + 1, z), (-1, s + 1, z)]
    b = len(p.v) - 4
    p.f.append((b, b + 1, b + 2, b + 3))
    p.c.append(key)

def key(r):
    # red: over 0.5 for a thing, 0 for what's between; green and blue: its own two numbers
    return (1.0, r.random(), r.random())

def courses(size, rows, widths, gap, r, **kw):
    """Rows of blocks, each row begun somewhere else."""
    p = Pile(size)
    h = size / rows
    for j in range(rows):
        cut, x = [], 0
        while x < size - min(widths) * 0.6:
            cut.append(x)
            x += r.uniform(*widths)
        k = size / x
        cut = [c * k for c in cut] + [size]
        off = r.uniform(0, size)
        for a, b in zip(cut, cut[1:]):
            g = gap * r.uniform(0.35, 0.75)
            v, f = slab(a + off + g, j * h + g, b + off - g, (j + 1) * h - g, kw['top'] + r.uniform(-1, 1) * kw.get('uneven', 0), 0.08, kw['round_'] * r.uniform(0.7, 1.3), kw['rough'], r.random() * 1000, lean=(r.uniform(-1, 1) * kw.get('tip', 0), r.uniform(-1, 1) * kw.get('tip', 0)), chip=kw.get('chip', 0))
            wrap = -size if a + off >= size else 0
            p.add([(q[0] + wrap, q[1], q[2]) for q in v], f, key(r))
    return p

# ---- the surfaces: each gives height (metres), colour (0 to 1), and shade ----

def lerp(a, b, t):
    t = t[..., None] if np.ndim(t) == 2 else t
    return np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t

def tone(t, *cols):
    """A colour from a row of them, `t` 0 to 1."""
    c = np.array(cols, float)
    x = np.clip(t, 0, 1) * (len(c) - 1)
    i = np.minimum(x.astype(int), len(c) - 2)
    return c[i] * (1 - (x - i))[..., None] + c[i + 1] * (x - i)[..., None]

def lichen(seed, much):
    return step(1.5 - much, 2.3 - much, spread(seed, 1.7, low=3) + 0.35 * spread(seed + 1, 0.8, low=30))

def stone():
    r = random.Random(4)
    p = courses(2, 5, (0.36, 0.78), 0.022, r, top=0.0, uneven=0.007, round_=0.026, rough=0.0065, tip=0.010, chip=0.022)
    floor_(p, -0.034)
    z, k, ao = p.shoot(reach=0.09)
    on = step(0.4, 0.6, k[..., 0])
    grit = spread(11, 1.0, low=12)
    z = z + 0.0011 * grit * on + 0.0016 * spread(12, 1.3, low=20) * (1 - on)
    c = tone(k[..., 1], (0.60, 0.57, 0.52), (0.70, 0.67, 0.62), (0.66, 0.65, 0.65), (0.73, 0.67, 0.58))
    c = c * (1 + 0.055 * spread(13, 1.6)[..., None] + 0.05 * grit[..., None])
    c = lerp((0.50, 0.47, 0.42), c, on)
    c = lerp(c, (0.52, 0.54, 0.36), 0.42 * lichen(14, 0.25))
    return z, c, ao

def pale():
    r = random.Random(9)
    p = courses(6, 12, (0.62, 1.25), 0.020, r, top=0.0, uneven=0.006, round_=0.022, rough=0.006, tip=0.007, chip=0.024)
    floor_(p, -0.028)
    z, k, ao = p.shoot(reach=0.10)
    on = step(0.4, 0.6, k[..., 0])
    grit = spread(21, 1.0, low=10)
    z = z + 0.002 * grit
    c = tone(k[..., 1], (0.93, 0.86, 0.76), (0.90, 0.88, 0.83), (0.95, 0.90, 0.80), (0.86, 0.84, 0.82), (0.93, 0.83, 0.72))
    c = c * (1 + 0.030 * spread(23, 1.8)[..., None] + 0.03 * grit[..., None])
    c = lerp((0.66, 0.60, 0.52), c, on)
    # rain has run down it
    run = step(0.6, 2.2, spread(24, 1.3, ax=7.0, ay=0.7, low=2))
    return z, c * (1 - 0.12 * run[..., None]), ao

def brick():
    r = random.Random(3)
    p = Pile(1)
    for j in range(12):
        off = (0.125 if j % 2 else 0) + r.uniform(-0.008, 0.008)
        for i in range(4):
            g = 0.0055
            v, f = slab(i / 4 + off + g, j / 12 + g, (i + 1) / 4 + off - g, (j + 1) / 12 - g, r.uniform(-0.003, 0.003), 0.03, 0.007, 0.0022, r.random() * 999, lean=(r.uniform(-1, 1) * 0.004, r.uniform(-1, 1) * 0.003), chip=0.010)
            p.add(v, f, key(r))
    floor_(p, -0.0095)
    z, k, ao = p.shoot(reach=0.03)
    on = step(0.4, 0.6, k[..., 0])
    grit = spread(31, 0.9, low=20)
    z = z + 0.0006 * grit
    c = tone(k[..., 1], (0.60, 0.31, 0.25), (0.50, 0.25, 0.21), (0.64, 0.37, 0.28), (0.42, 0.24, 0.22), (0.58, 0.30, 0.22))
    c = c * (1 + 0.06 * spread(32, 1.5)[..., None] + 0.06 * grit[..., None])
    c = lerp(np.array((0.62, 0.58, 0.51)) * (1 + 0.05 * grit[..., None]), c, on)
    return z, c, ao

def terracotta():
    r = random.Random(6)
    p = Pile(1.2)
    rows, across = 5, 6
    h, w = 1.2 / rows, 1.2 / across
    for j in range(rows):
        for i in range(across):
            # a tile that's arched across, its lower end standing on the next one down
            x, y = i * w + (w / 2 if j % 2 else 0) + r.uniform(-1, 1) * 0.004, j * h + r.uniform(-1, 1) * 0.008
            v, f = slab(x + 0.003, y, x + w - 0.003, y + h * 1.25, 0.0, 0.016, 0.007, 0.0016, r.random() * 999, cuts=9, lean=(r.uniform(-1, 1) * 0.006, -0.050 + r.uniform(-1, 1) * 0.004), sag=0.030, chip=0.006)
            p.add(v, f, key(r))
    floor_(p, -0.07)
    z, k, ao = p.shoot(reach=0.07)
    grit = spread(41, 1.0, low=14)
    z = z + 0.0007 * grit
    c = tone(k[..., 1], (0.60, 0.30, 0.19), (0.50, 0.27, 0.20), (0.66, 0.37, 0.24), (0.46, 0.24, 0.19), (0.62, 0.31, 0.18))
    c = c * (1 + 0.08 * spread(42, 1.7)[..., None] + 0.05 * grit[..., None])
    c = lerp(c, (0.50, 0.47, 0.36), 0.40 * lichen(43, 0.10))
    return z, c, ao

def slate():
    r = random.Random(8)
    p = Pile(1.2)
    rows = 6
    h = 1.2 / rows
    for j in range(rows):
        cut, x = [], 0.0
        while x < 1.2 - 0.12:
            cut.append(x)
            x += r.uniform(0.17, 0.30)
        cut = [c * 1.2 / x for c in cut] + [1.2]
        off = r.uniform(0, 1.2)
        for a, b in zip(cut, cut[1:]):
            y = j * h - r.uniform(0, 0.018)
            v, f = slab(a + off + 0.002, y, b + off - 0.002, y + h * 1.4, 0.0, 0.010, 0.004, 0.0028, r.random() * 999, cuts=9, lean=(r.uniform(-1, 1) * 0.006, -0.030 + r.uniform(-1, 1) * 0.005), chip=0.009)
            wrap = -1.2 if a + off >= 1.2 else 0
            p.add([(q[0] + wrap, q[1], q[2]) for q in v], f, key(r))
    floor_(p, -0.05)
    z, k, ao = p.shoot(reach=0.05)
    split = spread(51, 1.3, ax=0.8, ay=3.0, low=6)
    z = z + 0.0011 * split
    c = tone(k[..., 1], (0.25, 0.28, 0.33), (0.30, 0.31, 0.35), (0.24, 0.26, 0.31), (0.33, 0.34, 0.37), (0.28, 0.30, 0.31))
    c = c * (1 + 0.08 * split[..., None] + 0.05 * spread(52, 1.6)[..., None])
    c = lerp(c, (0.42, 0.44, 0.33), 0.35 * lichen(53, 0.05))
    return z, c, ao

def grain(seed, along_x, knots=0, shift=None):
    """Wood: long fibres that bend round its knots. Gives how dark each fibre is and how deep the pores are."""
    ax, ay = (0.35, 9.0) if along_x else (9.0, 0.35)
    broad = spread(seed, 1.25, ax=ax, ay=ay, low=1)
    fine = spread(seed + 1, 0.55, ax=ax * 0.7, ay=ay * 1.6, low=6)
    n = N
    y, x = np.meshgrid(np.arange(n) / n, np.arange(n) / n, indexing='ij')
    r = np.random.default_rng(seed + 2)
    dx, dy, dark = np.zeros((n, n)), np.zeros((n, n)), np.zeros((n, n))
    for _ in range(knots):
        cx, cy, s = r.random(), r.random(), r.uniform(0.010, 0.022)
        u, v = (x - cx + 0.5) % 1 - 0.5, (y - cy + 0.5) % 1 - 0.5
        a, b = (u * 0.45, v) if along_x else (u, v * 0.45)
        d = np.sqrt(a * a + b * b) / s
        push = np.exp(-(d / 2.2) ** 2) * s * n * 1.6
        if along_x: dy += np.sign(v) * -push * np.minimum(1, np.abs(v) / s)
        else: dx += np.sign(u) * -push * np.minimum(1, np.abs(u) / s)
        ring = 0.5 + 0.5 * np.sin(d * 9.0)
        dark = np.maximum(dark, step(1.25, 0.75, d) * (0.65 + 0.35 * ring))
    return warp(broad, dx, dy), warp(fine, dx, dy), dark

def timber():
    broad, fine, knot = grain(61, True, 5)
    # splits along it, and the flats an adze leaves
    crack = step(1.75, 2.5, spread(64, 1.35, ax=0.22, ay=8.0, low=2)) * step(-0.4, 0.6, spread(65, 2.0, low=1))
    adze = spread(66, 2.4, ax=2.2, ay=0.9, low=5, high=26)
    z = 0.0022 * adze + 0.0009 * broad + 0.0005 * fine - 0.008 * crack - 0.0012 * knot
    c = tone(0.5 + 0.20 * broad + 0.07 * fine, (0.145, 0.095, 0.065), (0.25, 0.175, 0.125), (0.36, 0.26, 0.19))
    c = lerp(c, (0.09, 0.055, 0.04), np.clip(0.75 * knot + 0.85 * crack, 0, 1))
    return z, c, 1 - 0.55 * blur(crack, 2.5)

def planks(seed, n, wide_gap, r):
    """Boards standing side by side, nailed top and bottom."""
    p = Pile(1)
    x = 0.0
    w = [r.uniform(0.85, 1.15) for _ in range(n)]
    s = sum(w)
    for i in range(n):
        a, b = x / s, (x + w[i]) / s
        x += w[i]
        top = r.uniform(-1, 1) * 0.0025
        lean = r.uniform(-1, 1) * 0.004
        k = key(r)
        m = 10
        q = [(a + wide_gap, -0.02), (a + wide_gap + 0.0035, 0.0), (b - wide_gap - 0.0035, 0.0), (b - wide_gap, -0.02)]
        v = [(px, y, (z if z < 0 else top + lean * (1 if e > 1 else -1))) for y in (-0.5, 1.5) for e, (px, z) in enumerate(q)]
        p.v += v; g = len(p.v) - 8
        for e in range(3): p.f.append((g + e, g + e + 1, g + 5 + e, g + 4 + e)); p.c.append(k)
        for y in (0.13, 0.63):
            for e in (0.25, 0.75):
                c = Vector((a + (b - a) * e, y + r.uniform(-0.01, 0.01), top + 0.001))
                vs = [(c.x + math.cos(t * math.tau / 10) * q_, c.y + math.sin(t * math.tau / 10) * q_, c.z + h) for q_, h in ((0.0062, -0.002), (0.0055, 0.0014), (0.003, 0.0026)) for t in range(10)]
                fs = [(j * 10 + t, j * 10 + (t + 1) % 10, (j + 1) * 10 + (t + 1) % 10, (j + 1) * 10 + t) for j in range(2) for t in range(10)] + [tuple(20 + t for t in range(10))]
                p.add(vs, fs, (0.75, 0, 0))
    floor_(p, -0.02)
    z, k, ao = p.shoot(reach=0.025)
    return z, k, ao

def each_its_own(a, k):
    """The grain of each board is its own: looked up somewhere else for each."""
    return warp(a, np.round(k[..., 1] * 997), np.round(k[..., 2] * 991))

def door():
    z, k, ao = planks(71, 6, 0.0022, random.Random(71))
    broad, fine, knot = [each_its_own(a, k) for a in grain(72, False, 4)]
    nail = step(0.1, 0.02, np.abs(k[..., 0] - 0.75))
    wood = step(0.9, 0.97, k[..., 0])
    z = z + wood * (0.0006 * broad + 0.0004 * fine - 0.0008 * knot)
    c = tone(0.5 + 0.19 * broad + 0.07 * fine + 0.35 * (k[..., 2] - 0.5), (0.24, 0.145, 0.085), (0.385, 0.255, 0.165), (0.52, 0.37, 0.25))
    c = lerp(c, (0.15, 0.09, 0.055), 0.8 * knot)
    c = lerp((0.10, 0.065, 0.045), c, wood)
    c = lerp(c, (0.16, 0.15, 0.15), nail)
    # weathered at the foot of each board, rust under each nail
    return z, c, ao

def shutter():
    z, k, ao = planks(81, 6, 0.0026, random.Random(82))
    broad, fine, knot = [each_its_own(a, k) for a in grain(83, False, 2)]
    wood = step(0.9, 0.97, k[..., 0])
    worn = step(1.15, 1.75, 0.75 * spread(85, 1.3, ax=2.5, ay=0.8, low=4) + 0.5 * broad + 0.35 * fine) * wood
    z = z + wood * (0.0004 * broad + 0.0002 * fine) - 0.0007 * worn
    c = np.ones((N, N, 3)) * (0.82 + 0.10 * (k[..., 2] - 0.5) + 0.018 * broad + 0.012 * fine)[..., None]
    c = lerp(c, np.array((0.60, 0.57, 0.53)) * (1 + 0.12 * broad[..., None]), worn)
    return z, lerp((0.34, 0.33, 0.32), c, step(0.4, 0.8, k[..., 0])), ao

def frame():
    broad, fine, knot = grain(91, True, 2)
    worn = step(1.7, 2.3, 0.8 * spread(94, 1.3, ax=0.8, ay=2.5, low=5) + 0.5 * broad)
    c = np.array((0.875, 0.865, 0.825)) * (1 + 0.014 * broad + 0.010 * fine)[..., None]
    return 0.0005 * broad + 0.0002 * fine - 0.0006 * worn, lerp(c, (0.64, 0.58, 0.50), 0.8 * worn), np.ones((N, N))

def plaster():
    trowel = warp(spread(101, 1.9, ax=1.0, ay=2.2, low=5), 40 * spread(102, 2.2), 40 * spread(103, 2.2))
    grit = spread(104, 0.7, low=60)
    a = spread(105, 1.7, low=2)
    crack = step(0.035, 0.008, np.abs(a)) * step(0.9, 1.7, spread(106, 2.2, low=1))
    bump = blur(np.maximum(trowel, -0.3), 1.5)
    c = tone(0.5 + 0.17 * spread(107, 2.2), (0.79, 0.76, 0.69), (0.83, 0.81, 0.765), (0.86, 0.835, 0.775)) * (1 + 0.017 * trowel + 0.018 * grit)[..., None]
    # damp come up in it and rain run down
    run = step(0.8, 2.4, spread(108, 1.4, ax=5.0, ay=0.6, low=2))
    c = c * (1 - 0.09 * run[..., None])
    return 0.0035 * bump + 0.0006 * grit - 0.005 * crack, lerp(c, (0.50, 0.46, 0.40), 0.75 * crack), 1 - 0.3 * blur(crack, 2)

def rock():
    # beds that lie nearly level, broken by joints
    big = spread(111, 2.1, ax=1.0, ay=1.7, low=1)
    y = np.arange(N)[:, None] / N * np.ones((1, N))
    bed = y * 9 + 0.35 * big + 0.12 * spread(112, 1.8, low=4)
    t = bed % 1.0
    shelf = step(0.0, 0.16, t) * (1 - 0.65 * t)
    which = (np.floor(bed) % 9).astype(int)
    tint = np.random.default_rng(5).random(9)[which]
    a, b = spread(113, 1.9, ax=1.7, ay=0.8, low=2), spread(114, 1.6, ax=2.0, low=5)
    joint = np.maximum(step(0.055, 0.0, np.abs(a)), 0.7 * step(0.05, 0.0, np.abs(b)) * step(0.2, 1.0, big))
    crag = np.abs(spread(115, 1.7, low=4))
    grit = spread(116, 1.0, low=18)
    z = 0.10 * shelf + 0.055 * crag + 0.010 * grit - 0.075 * blur(joint, 1.6) + 0.05 * tint
    c = tone(np.clip(tint * 0.8 + 0.12 * big + 0.1, 0, 1), (0.47, 0.44, 0.43), (0.58, 0.555, 0.54), (0.64, 0.60, 0.555), (0.53, 0.51, 0.53))
    c = c * (1 + 0.07 * grit + 0.10 * (crag - 0.8))[..., None]
    shade = np.clip(1 - 2.2 * np.maximum(0, blur(z, 14) - z) / 0.1 * 0.55, 0.35, 1)
    c = lerp(c, (0.47, 0.48, 0.34), 0.35 * lichen(117, 0.1) * step(0.5, 0.8, shelf))
    return z, c, shade

def thatch():
    r = random.Random(12)
    p = Pile(2)
    # straws, each a thin roof-shaped strip, in four courses, their cut ends showing
    for j in range(4):
        for i in range(5200):
            x, y0 = r.uniform(0, 2), j * 0.5 + r.gauss(0, 0.012)
            long, w = r.uniform(0.45, 0.66), r.uniform(0.0028, 0.0058)
            turn, up = r.gauss(0, 0.055), r.random() ** 1.6
            z0, z1 = 0.052 * up + 0.012, -0.062 + 0.03 * up
            v = []
            for t in (0.0, 0.5, 1.0):
                cx, cy = x + turn * long * t + 0.004 * math.sin(i + t * 3), y0 + long * t
                z = z0 + (z1 - z0) * t
                v += [(cx - w, cy, z - w), (cx, cy, z + w * 0.7), (cx + w, cy, z - w)]
            f = [(0, 1, 4, 3), (1, 2, 5, 4), (3, 4, 7, 6), (4, 5, 8, 7), (0, 2, 1)]
            p.add(v, f, key(r))
    floor_(p, -0.08)
    z, k, ao = p.shoot(reach=0.05, samples=64)
    c = tone(k[..., 1], (0.60, 0.44, 0.20), (0.78, 0.63, 0.35), (0.86, 0.72, 0.44), (0.52, 0.41, 0.25), (0.74, 0.58, 0.30))
    c = c * (1 + 0.09 * spread(122, 1.9)[..., None])
    return z, lerp((0.2, 0.13, 0.06), c, step(0.3, 0.7, k[..., 0])), ao

def leaf():
    r = random.Random(13)
    p = Pile(1)
    for i in range(3300):
        layer = i / 3300
        c = Vector((r.random(), r.random(), -0.12 + 0.15 * layer))
        l, w = r.uniform(0.038, 0.066), r.uniform(0.014, 0.022)
        q = Matrix.Rotation(r.uniform(0, math.tau), 3, 'Z') @ Matrix.Rotation(r.gauss(0, 0.45), 3, 'X') @ Matrix.Rotation(r.gauss(0.25, 0.35), 3, 'Y')
        v = []
        for t, s in ((0, 0.05), (0.18, 0.72), (0.42, 1.0), (0.70, 0.72), (1.0, 0.02)):
            for e in (-1, 0, 1): v.append(tuple(c + q @ Vector((l * (t - 0.5), e * w * s, 0.0045 * abs(e) - 0.022 * (t - 0.4) ** 2))))
        f = [(a * 3 + e, a * 3 + e + 1, a * 3 + e + 4, a * 3 + e + 3) for a in range(4) for e in range(2)]
        k = key(r)
        p.add(v, f, (1.0, k[1], layer))
    floor_(p, -0.14)
    z, k, ao = p.shoot(reach=0.10, samples=64)
    c = tone(k[..., 1], (0.17, 0.36, 0.09), (0.28, 0.50, 0.15), (0.40, 0.58, 0.20), (0.22, 0.44, 0.15), (0.33, 0.52, 0.16)) * (0.62 + 0.55 * k[..., 2])[..., None]
    return z, lerp((0.05, 0.10, 0.03), c, step(0.3, 0.7, k[..., 0])), ao

def iron():
    # beaten: shallow dents side by side
    r = np.random.default_rng(14)
    y, x = np.meshgrid(np.arange(N) / N, np.arange(N) / N, indexing='ij')
    d = np.full((N, N), 9.0)
    for cx, cy in r.random((420, 2)):
        u, v = (x - cx + 0.5) % 1 - 0.5, (y - cy + 0.5) % 1 - 0.5
        d = np.minimum(d, u * u + v * v)
    d = np.sqrt(d)
    rust = step(1.4, 2.2, spread(142, 1.5, low=4))
    c = np.array((0.12, 0.115, 0.13)) * (1 + 0.10 * spread(143, 1.4) + 5 * (d - 0.02))[..., None]
    return blur(0.05 * d, 2) + 0.0004 * spread(144, 0.9, low=40) + 0.0006 * rust, lerp(c, (0.25, 0.14, 0.09), 0.45 * rust), np.ones((N, N))

def snow():
    drift = spread(151, 2.3, ax=0.8, ay=1.6, low=2)
    fine = spread(152, 0.6, low=70)
    c = np.array((0.885, 0.905, 0.94)) * (1 + 0.012 * drift + 0.015 * fine)[..., None]
    return 0.02 * drift + 0.0012 * fine, c, np.ones((N, N))

def close():
    """Not a surface: the ground close up, for laptops. Red: grass from above, every blade of it. Green: earth, with its
    pebbles and crumbs. Blue: rock, from the side. Middle grey changes nothing."""
    r = random.Random(16)
    p = Pile(4)
    for i in range(6500):
        x, y, out_, tall = r.uniform(0, 4), r.uniform(0, 4), r.uniform(0.07, 0.17), r.uniform(0.3, 1.0)
        for b in range(r.randint(6, 11)):
            a, l, w = r.uniform(0, math.tau), out_ * r.uniform(0.6, 1.2), r.uniform(0.004, 0.0085)
            dx, dy, bend = math.cos(a), math.sin(a), r.gauss(0, 0.35)
            v = []
            for t in (0.0, 0.35, 0.7, 1.0):
                q = (x + (dx - dy * bend * t) * l * t, y + (dy + dx * bend * t) * l * t, 0.10 * tall * (1 - (1 - t) ** 2) - 0.05 * t * t)
                h = w * (1 - t ** 2)
                v += [(q[0] - dy * h, q[1] + dx * h, q[2]), (q[0] + dy * h, q[1] - dx * h, q[2])]
            p.add(v, [(0, 1, 3, 2), (2, 3, 5, 4), (4, 5, 7, 6)], (1.0, r.random(), tall))
    floor_(p, -0.02)
    z, k, ao = p.shoot(reach=0.10, samples=64)
    grass = np.where(k[..., 0] > 0.5, 0.72 + 0.5 * k[..., 1] + 0.25 * k[..., 2], 0.7) * (0.35 + 0.65 * ao) * np.clip(1 + 3 * (z - z.mean()), 0.7, 1.3)
    clean()
    p = Pile(4)
    for i in range(2600):
        s = 0.010 + 0.040 * r.random() ** 5
        v, f = slab(0, 0, s * r.uniform(1.2, 2.0), s * r.uniform(1.0, 1.5), s * 0.45, 0.06, s * 0.48, s * 0.10, r.random() * 999, cuts=3)
        a, x, y = r.uniform(0, math.tau), r.uniform(0, 4), r.uniform(0, 4)
        p.add([(x + q[0] * math.cos(a) - q[1] * math.sin(a), y + q[0] * math.sin(a) + q[1] * math.cos(a), q[2]) for q in v], f, (1.0, r.random(), 0))
    floor_(p, 0.0)
    z, k, ao = p.shoot(reach=0.05, samples=64)
    lumps = 0.012 * spread(161, 1.5, low=4) + 0.004 * spread(162, 0.9, low=40)
    z = z + lumps * (k[..., 0] < 0.5)
    gx, gy = np.roll(z, -1, 1) - np.roll(z, 1, 1), np.roll(z, -1, 0) - np.roll(z, 1, 0)
    lit = np.clip(1 + (gx * 0.5 + gy * 0.6) / (8 / N) * 0.55, 0.4, 1.7)
    earth = np.where(k[..., 0] > 0.5, 0.85 + 0.55 * k[..., 1], 1.0 + 0.07 * spread(163, 1.1, low=6)) * (0.45 + 0.55 * ao) * lit
    os.makedirs(OUT, exist_ok=True)
    h, c, shade = rock()
    gx, gy = np.roll(h, -1, 1) - np.roll(h, 1, 1), np.roll(h, -1, 0) - np.roll(h, 1, 0)
    cliff = c.mean(-1) * shade * np.clip(1 + (gx * 0.5 + gy * 0.7) / (14 / N) * 0.35, 0.45, 1.6)
    # (kept as light, not as colour: the card reads these numbers as they are)
    out = np.stack([np.clip(g / g.mean() * 0.5, 0, 1) for g in (grass, earth, cliff)], -1)
    Image.fromarray((out * 255 + 0.5).astype(np.uint8)).save(f'{OUT}/Close.jpg', quality=90, subsampling=0)
    print('Close done', flush=True)

ALL = dict(Plaster=plaster, Timber=timber, Stone=stone, Terracotta=terracotta, Slate=slate, Brick=brick, Door=door, Shutter=shutter, Frame=frame, PaleStone=pale, Rock=rock, Thatch=thatch, Iron=iron, Leaf=leaf, Snow=snow, Close=close)
# how strongly the bumps are drawn, and how much of the shade is painted into the colour (a strong card; a laptop)
DEEP = dict(Plaster=1.3, Rock=0.8, Thatch=0.75, Leaf=0.6, Snow=1.2, Terracotta=0.8)
SHADE = dict(Leaf=(0.75, 0.9), Thatch=(0.7, 0.9), Rock=(0.6, 0.85))

def save(name):
    clean()
    if name == 'Close': return close()
    z, c, ao = ALL[name]()
    px = SIZE[name] / N
    k = DEEP.get(name, 1.0)
    dx = (np.roll(z, -1, 1) - np.roll(z, 1, 1)) / (2 * px) * k
    dy = (np.roll(z, -1, 0) - np.roll(z, 1, 0)) / (2 * px) * k
    n = np.stack([-dx, dy, np.ones_like(z)], -1)
    n[..., :2] = np.clip(n[..., :2], -1.6, 1.6)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    full, low = SHADE.get(name, (0.45, 0.75))
    want = np.array(MEAN[name]) / 255
    def out(c, much, lit):
        c = np.clip(c, 0, 1) * (1 - much * (1 - ao))[..., None]
        # (a laptop's has the light on its bumps in it too, from the upper left)
        if lit: c = c * np.clip(1 + lit * (n @ np.array([-0.5, 0.62, 0.6]) / 0.6 - 1), 0.55, 1.45)[..., None]
        for _ in range(3): c = np.clip(c * (want / c.mean((0, 1))), 0, 1)
        return Image.fromarray((c * 255 + 0.5).astype(np.uint8))
    os.makedirs(OUT, exist_ok=True)
    out(c, full, 0).save(f'{OUT}/{name}.jpg', quality=88)
    out(c, low, 0.42).resize((LOW, LOW), Image.LANCZOS).save(f'{OUT}/{name}_low.jpg', quality=88)
    Image.fromarray(((n * 0.5 + 0.5) * 255 + 0.5).astype(np.uint8)).save(f'{OUT}/{name}_n.jpg', quality=92, subsampling=0)
    print(name, 'done', flush=True)

if __name__ == '__main__':
    for name in [a for a in sys.argv[1:] if a in ALL] or ALL: save(name)
