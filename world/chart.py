"""Draws the world as a chart: python3 chart.py world.rgb width out.png  (fonts: IM Fell English, SIL Open Font License)"""
import math, sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
Image.MAX_IMAGE_PIXELS = None
src, MW, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
F = os.environ.get("FONTS", ".")
MH = MW // 2
k = MW / 7200
MX, TOP, BOT = int(240 * k), int(400 * k), int(320 * k)
W, H = MW + 2 * MX, MH + TOP + BOT
font = lambda s, n="sc": ImageFont.truetype(os.path.join(F, {"sc": "im-fell-english-sc-latin-400-normal.ttf", "r": "im-fell-english-latin-400-normal.ttf", "i": "im-fell-english-latin-400-italic.ttf"}[n]), max(8, int(s * k)))
INK, GOLD, PAPER = (52, 34, 20), (176, 132, 62), (232, 216, 182)

rng = np.random.default_rng(3)
g = np.zeros((H // 8 + 1, W // 8 + 1), np.float32)
for s, a in ((120, 1.0), (40, .6), (10, .35), (2, .2)):
    n = rng.normal(size=(g.shape[0] // max(1, int(s * k / 2)) + 3, g.shape[1] // max(1, int(s * k / 2)) + 3)).astype(np.float32)
    g += a * np.asarray(Image.fromarray(n).resize((g.shape[1], g.shape[0]), Image.BICUBIC))
g = np.asarray(Image.fromarray(g).resize((W, H), Image.BICUBIC))[..., None]
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
edge = np.minimum(np.minimum(xx, W - xx), np.minimum(yy, H - yy))[..., None] / (260 * k)
paper = np.array(PAPER, np.float32) + g * 7 - 58 * np.exp(-np.maximum(edge, 0) * 2.2) * np.array([.8, 1, 1.2], np.float32)
im = Image.fromarray(np.clip(paper, 0, 255).astype(np.uint8))
del paper, xx, yy, edge, g
im.paste(Image.frombytes("RGB", (MW, MH), open(src, "rb").read()), (MX, TOP))
d = ImageDraw.Draw(im, "RGBA")
px = lambda lon, lat: (MX + (lon + 180) / 360 * MW, TOP + (90 - lat) / 180 * MH)

for lon in range(-165, 180, 15):
    d.line([px(lon, 90), px(lon, -90)], fill=(255, 246, 214, 34 if lon % 45 else 62), width=max(1, int(2 * k)))
for lat in range(-75, 90, 15):
    d.line([px(-180, lat), px(180, lat)], fill=(255, 246, 214, 34), width=max(1, int(2 * k)))

def frame(o, w, c):
    d.rectangle([MX - o * k, TOP - o * k, MX + MW + o * k, TOP + MH + o * k], outline=c, width=max(1, int(w * k)))
frame(8, 8, INK); frame(58, 5, INK); frame(76, 14, GOLD); frame(84, 4, INK)
for i in range(72):                                                          # the degree border
    if i % 2 == 0:
        x0, x1 = MX + i * MW / 72, MX + (i + 1) * MW / 72
        for y in (TOP - 48 * k, TOP + MH + 14 * k):
            d.rectangle([x0, y, x1, y + 34 * k], fill=INK)
    if i < 36 and i % 2 == 0:
        y0, y1 = TOP + i * MH / 36, TOP + (i + 1) * MH / 36
        for x in (MX - 48 * k, MX + MW + 14 * k):
            d.rectangle([x, y0, x + 34 * k, y1], fill=INK)

def words(at, s, f, fill, halo=(10, 30, 44, 225), h=5, track=0, turn=0):
    """Letters with a soft dark edge, spaced out by `track`, turned if asked."""
    w = sum(f.getlength(c) + track * k for c in s) - track * k
    a, b = f.getmetrics()
    p = int(30 * k)
    t = Image.new("RGBA", (int(w) + 2 * p, a + b + 2 * p), (0, 0, 0, 0))
    for blur in (1, 0):
        q = ImageDraw.Draw(t)
        x = p
        for c in s:
            if blur:
                q.text((x, p), c, font=f, fill=halo, stroke_width=max(1, int(h * k)), stroke_fill=halo)
            else:
                q.text((x, p), c, font=f, fill=fill)
            x += f.getlength(c) + track * k
        if blur:
            t = t.filter(ImageFilter.GaussianBlur(max(.6, 3 * k)))
    if turn:
        t = t.rotate(turn, expand=True, resample=Image.BICUBIC)
    im.paste(t, (int(at[0] - t.width / 2), int(at[1] - t.height / 2)), t)

CREAM = (255, 244, 212, 255)
for s, lon, lat in (("North Sea", -97, 40), ("East Sea", 112, 48), ("West Sea", -122, -45), ("South Sea", 118, -50)):
    words(px(lon, lat), s, font(200), (255, 244, 212, 235), track=62, h=8)
words(px(0, 34), "The Calm Belt", font(122, "i"), (232, 255, 248, 255), (6, 70, 74, 230), track=30, turn=90, h=6)
words(px(0, -44), "The Calm Belt", font(122, "i"), (232, 255, 248, 255), (6, 70, 74, 230), track=30, turn=90, h=6)
words(px(90, 0.4), "The Mountain Wall", font(128), (255, 240, 206, 255), (66, 26, 12, 235), track=14, h=8)
words(px(-90, 0.2), "The Mountain Wall", font(128), (255, 240, 206, 255), (66, 26, 12, 235), track=14, h=8)
for s, lon in (("Mistfall", -135), ("Sunspire", -45), ("Stormveil", 45), ("Frostfall", 135)):
    x, y = px(lon, 11.6)
    words((x, y), s, font(92), (206, 250, 255, 255), (6, 44, 66, 240))
    d.polygon([(x - 15 * k, y + 52 * k), (x + 15 * k, y + 52 * k), (x, y + 82 * k)], fill=(206, 250, 255, 255), outline=(6, 44, 66, 255))
for s, sub, lon, lat, dy in (("Driftwood Isle", "where it begins", 68.4, 33.5, -1), ("Frostbite Island", "the Frostkin's ice", -14.4, 61.2, -1), ("Doom Island", "the desert kingdom", -82, -31, -1), ("Sky Peak Island", "the bridged summits", 74, -39, -1)):
    x, y = px(lon, lat)
    r = 19 * k
    d.ellipse([x - r * 1.5, y - r * 1.5, x + r * 1.5, y + r * 1.5], fill=(60, 14, 10, 235))
    d.ellipse([x - r, y - r, x + r, y + r], fill=(255, 206, 96, 255))
    words((x, y - 150 * k), s, font(112), (255, 220, 128, 255), (34, 16, 8, 240), h=7)
    words((x, y - 72 * k), sub, font(62, "i"), CREAM, (20, 20, 24, 230), h=4)

# the title, the rose, the scale and the notes
def plain(at, s, f, c=INK, anchor="mm"):
    d.text(at, s, font=f, fill=c, anchor=anchor)
plain((W / 2, TOP * .33), "The Full Seas", font(230))
plain((W / 2, TOP * .635), "a chart of the whole world of Driftwood, at the size of the Earth", font(74, "i"))
for s in (-1, 1):
    x = W / 2 + s * 900 * k
    d.line([(x, TOP * .35), (x + s * 1250 * k, TOP * .35)], fill=GOLD, width=int(6 * k)); d.line([(x, TOP * .35 + 16 * k), (x + s * 1250 * k, TOP * .35 + 16 * k)], fill=INK, width=max(1, int(3 * k)))
    d.regular_polygon((x + s * 1290 * k, TOP * .35 + 6 * k, 24 * k), 4, rotation=45, fill=GOLD, outline=INK)
cx, cy, R = *px(-160, -68), 190 * k
d.ellipse([cx - R * 1.22, cy - R * 1.22, cx + R * 1.22, cy + R * 1.22], fill=(236, 220, 186, 236), outline=INK, width=int(6 * k))
d.ellipse([cx - R * 1.12, cy - R * 1.12, cx + R * 1.12, cy + R * 1.12], outline=GOLD, width=int(7 * k))
for i in range(16):
    a = i * math.pi / 8 - math.pi / 2; l = R * (1.0 if i % 4 == 0 else .74 if i % 2 == 0 else .46); n = R * .11
    tip = (cx + math.cos(a) * l, cy + math.sin(a) * l)
    for s, c in ((1, INK), (-1, GOLD if i % 4 == 0 else (206, 186, 146))):
        q = a + s * math.pi / 8
        d.polygon([(cx, cy), (cx + math.cos(q) * n * 1.7, cy + math.sin(q) * n * 1.7), tip], fill=c, outline=INK)
for s, x, y in (("N", 0, -1), ("E", 1, 0), ("S", 0, 1), ("W", -1, 0)):
    words((cx + x * R * 1.44, cy + y * R * 1.44), s, font(84), CREAM)
y = TOP + MH + BOT * .60
km = 5000; w = km / 40030 * MW; x = MX + 40 * k
for i in range(5):
    d.rectangle([x + w * i / 5, y - 12 * k, x + w * (i + 1) / 5, y + 12 * k], fill=INK if i % 2 == 0 else PAPER, outline=INK, width=max(1, int(3 * k)))
plain((x, y + 48 * k), "0", font(52, "r")); plain((x + w, y + 48 * k), "5,000 km (3,100 miles) at the Wall", font(52, "r"))
plain((W / 2 + 330 * k, y - 8 * k), "Only the four falls cross the Wall.  No wind blows in the Calm Belt.", font(74, "i"))
plain((W / 2 + 330 * k, y + 72 * k), "The four named islands are drawn larger than they are.", font(56, "i"), (92, 66, 42))
im.save(out)
print(im.size)
