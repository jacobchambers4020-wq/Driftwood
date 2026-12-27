/* The world of Driftwood, as numbers: how high it is anywhere on the planet, and its colour.
 *
 *   gcc -O3 -march=native -ffast-math -fopenmp world.c -o world -lm && ./world 7200 out.rgb
 *
 * The layout is Driftwood's own: one mountain wall right round the equator, a calm belt over both poles that crosses it, so there
 * are four seas; four waterfalls climb the wall. Everything else is islands. Longitude and latitude in degrees, east and north. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define PI 3.14159265358979
#define RAD (PI / 180)
typedef struct { float x, y, z; } V;

static unsigned h3(int x, int y, int z, unsigned s) {
    unsigned h = (unsigned)x * 0x9E3779B1u ^ (unsigned)y * 0x85EBCA77u ^ (unsigned)z * 0xC2B2AE3Du ^ s * 0x27D4EB2Fu;
    h = (h ^ (h >> 15)) * 0x2C1B3C6Du; h = (h ^ (h >> 12)) * 0x297A2D39u; return h ^ (h >> 15);
}
static float u01(unsigned h) { return (h & 0xFFFFFF) / 16777215.0f; }
static float noise(V p, unsigned s) {
    float fx = floorf(p.x), fy = floorf(p.y), fz = floorf(p.z); int x = fx, y = fy, z = fz;
    float a = p.x - fx, b = p.y - fy, c = p.z - fz, r = 0;
    float u = a * a * a * (a * (a * 6 - 15) + 10), v = b * b * b * (b * (b * 6 - 15) + 10), w = c * c * c * (c * (c * 6 - 15) + 10);
    for (int i = 0; i < 8; i++) {
        int ix = i & 1, iy = i >> 1 & 1, iz = i >> 2; unsigned h = h3(x + ix, y + iy, z + iz, s) % 12;
        float dx = a - ix, dy = b - iy, dz = c - iz, g;
        switch (h) { case 0: g = dx + dy; break; case 1: g = -dx + dy; break; case 2: g = dx - dy; break; case 3: g = -dx - dy; break; case 4: g = dx + dz; break; case 5: g = -dx + dz; break; case 6: g = dx - dz; break; case 7: g = -dx - dz; break; case 8: g = dy + dz; break; case 9: g = -dy + dz; break; case 10: g = dy - dz; break; default: g = -dy - dz; }
        r += g * (ix ? u : 1 - u) * (iy ? v : 1 - v) * (iz ? w : 1 - w);
    }
    return r;
}
static V mul(V p, float k) { return (V){p.x * k, p.y * k, p.z * k}; }
static float fbm(V p, float f, int n, unsigned s) { float a = 0.5f, r = 0; for (int i = 0; i < n; i++, a *= 0.5f, f *= 2.03f) r += a * noise(mul(p, f), s + i); return r * 1.6f; }
static float ridge(V p, float f, int n, unsigned s) { float a = 0.5f, r = 0, k = 1; for (int i = 0; i < n; i++, a *= 0.5f, f *= 2.07f) { float v = 1 - fabsf(noise(mul(p, f), s + i)) * 1.5f; v *= v; r += a * v * k; k = v < 0 ? 0 : v > 1 ? 1 : v; } return r; }
static float ss(float a, float b, float x) { float t = (x - a) / (b - a); t = t < 0 ? 0 : t > 1 ? 1 : t; return t * t * (3 - 2 * t); }
static float mx(float a, float b, float t) { return a + (b - a) * t; }

static V at(double lon, double lat) { return (V){cos(lat * RAD) * cos(lon * RAD), cos(lat * RAD) * sin(lon * RAD), sin(lat * RAD)}; }

/* The four starting islands (bigger here than they are, so they can be seen), then sizes in radians. */
static const struct { double lon, lat; float r; int kind; } HOME[4] = {{68.4, 33.5, .013f, 1}, {-14.4, 61.2, .020f, 2}, {-82, -31, .025f, 3}, {74, -39, .021f, 4}};
static const double FALLS[4] = {-135, -45, 45, 135};

/* How many islands there are round a place: gathered in groups (the middling ones) or strung in chains (the small). */
static float crowd(V c, int chains) {
    if (!chains) return .55f + .75f * fbm(c, 2.6f, 3, 10);
    return .20f + .75f * ss(.0f, .75f, 1 - fabsf(fbm(c, 4.2f, 3, 20)) * 5.2f);
}

/* Islands scattered one to a cell: how far inside the nearest (in its own radii: 1 its middle, 0 its shore, never under -1).
 * How likely an island is gets asked at its own middle, so none is ever cut off part way. */
static float scatter(V p, float f, int chains, float rmin, float rmax, unsigned s, float rough) {
    V q = mul(p, f); int X = floorf(q.x), Y = floorf(q.y), Z = floorf(q.z); float best = -1;
    for (int i = -2; i <= 2; i++) for (int j = -2; j <= 2; j++) for (int k = -2; k <= 2; k++) {
        unsigned h = h3(X + i, Y + j, Z + k, s);
        V c = {X + i + u01(h * 7u + 1), Y + j + u01(h * 13u + 5), Z + k + u01(h * 29u + 9)};
        float l = sqrtf(c.x * c.x + c.y * c.y + c.z * c.z); if (fabsf(l - f) > .5f) continue; c = mul(c, f / l);     /* onto the planet */
        float e = u01(h * 31u + 3), r = mx(rmin, rmax, e * e) * f, dx = q.x - c.x, dy = q.y - c.y, dz = q.z - c.z;
        float d = 1 - sqrtf(dx * dx + dy * dy + dz * dz) / r; if (d < -1.2f) continue;
        d += rough * ss(-1.15f, -.5f, d); if (d <= best) continue;
        if (u01(h) < crowd(mul(c, 1 / f), chains)) best = d;
    }
    return best;
}
static float rise(float d, float k) { return d < 0 ? d * .27f : d * k; }

/* What's at a place: its height (0 the sea, 1 the highest peaks, below 0 the sea's depth), and what sort of place it is. */
typedef struct { float h, belt, wall, fall, moist; int home; } Place;
static Place place(V p, double lon, double lat) {
    Place o = {0};
    V w = {p.x + .035f * fbm(p, 5, 4, 90), p.y + .035f * fbm(p, 5, 4, 95), p.z + .035f * fbm(p, 5, 4, 99)};
    /* the wall: right round the world, wandering a little, its coasts ragged */
    float mid = 1.7f * sinf(3 * lon * RAD + .7f) + 1.0f * sinf(5 * lon * RAD + 2.1f), wide = 3.3f + 1.7f * fbm(p, 3.1f, 3, 40);
    float in = (wide - fabsf(lat - mid)) / wide + .55f * fbm(w, 9, 7, 44);
    float wall = in < 0 ? in * .55f : in * .10f + ss(.04f, .62f, in) * (.16f + .92f * ridge(w, 17, 7, 50));
    o.wall = ss(-.05f, .1f, in);
    /* the belt: over both poles, nothing in it but still water */
    float off = fabsf(asinf(p.y)) / RAD; o.belt = 1 - ss(3.0f, 4.3f, off + .5f * fbm(p, 14, 4, 60));
    /* islands: a few great ones, many middling, thousands small, gathered in groups and chains */
    float group = fbm(p, 2.6f, 4, 10);
    float open = 1 - ss(9, 5, off) ; open *= ss(5.0f, 9, fabsf(lat));
    float is = -.55f + .10f * group;
    float big = (fbm(w, 5.2f, 8, 70) + .30f * group - .53f) * 2.6f; if (big > is) is = big;
    float a = rise(scatter(w, 9, 0, .012f, .043f, 201, 1.15f * fbm(w, 30, 7, 30)), .30f); if (a > is) is = a;
    float b = rise(scatter(w, 22, 1, .0056f, .0190f, 202, 1.05f * fbm(w, 70, 6, 31)), .22f); if (b > is) is = b;
    float c = rise(scatter(w, 52, 1, .0024f, .0078f, 203, .95f * fbm(w, 160, 5, 32)), .16f); if (c > is) is = c;
    is = mx(-.55f, is, open);
    for (int i = 0; i < 4; i++) {
        V q = at(HOME[i].lon, HOME[i].lat); float d = sqrtf((p.x - q.x) * (p.x - q.x) + (p.y - q.y) * (p.y - q.y) + (p.z - q.z) * (p.z - q.z)) / HOME[i].r;
        is = mx(-.42f, is, ss(1.6f, 3.4f, d));                                     /* clear water round it */
        float me = (1 - d + .8f * fbm(w, 30, 6, 300 + i)) * .42f; if (me > is) { is = me; } if (d < 1.9f) o.home = HOME[i].kind;
    }
    float land = is < 0 ? is : is * .22f + ss(.05f, .38f, is) * .85f * ridge(w, 34, 6, 80) * (.35f + .9f * ss(-.1f, .35f, fbm(p, 7, 3, 85)));
    o.h = land > wall ? land : wall;
    /* the four falls: a channel up one side of the wall and down the other */
    for (int i = 0; i < 4; i++) {
        double d = fabs(remainder(lon - FALLS[i] - .35 * sin(lat * 1.1 + i), 360.0)); float k = 1 - ss(.30f, .62f, d);
        if (fabs(lat) < 14 && k > 0) { o.fall = k * o.wall; if (o.wall > .02f) o.h = mx(o.h, -.02f, k); }
    }
    o.moist = .5f + 1.1f * fbm(p, 3.7f, 5, 120) + .18f * cosf(lat * RAD * 6);
    return o;
}

typedef struct { float r, g, b; } C;
static C lerp(C a, C b, float t) { t = t < 0 ? 0 : t > 1 ? 1 : t; return (C){mx(a.r, b.r, t), mx(a.g, b.g, t), mx(a.b, b.b, t)}; }

int main(int argc, char **argv) {
    int W = argc > 1 ? atoi(argv[1]) : 1800, H = W / 2; float *ht = malloc(sizeof(float) * W * H); Place *pl = malloc(sizeof(Place) * (size_t)W * H);
    unsigned char *out = malloc(3 * (size_t)W * H); double land = 0, all = 0, wal = 0, bel = 0, sho = 0;
#pragma omp parallel for schedule(dynamic, 16) reduction(+ : land, all, wal, bel, sho)
    for (int y = 0; y < H; y++) for (int x = 0; x < W; x++) {
        double lon = (x + .5) / W * 360 - 180, lat = 90 - (y + .5) / H * 180; Place o = place(at(lon, lat), lon, lat);
        pl[(size_t)y * W + x] = o; ht[(size_t)y * W + x] = o.h; double a = cos(lat * RAD); all += a; if (o.h > 0 && o.wall > .5f) wal += a; else if (o.h > 0) land += a; else if (o.belt > .5f) bel += a; else if (o.h > -.09f) sho += a;
    }
    fprintf(stderr, "islands %.1f%%, the wall %.1f%%, calm belt %.1f%%, shallows round the islands %.1f%%, open ocean %.1f%%\n", 100 * land / all, 100 * wal / all, 100 * bel / all, 100 * sho / all, 100 * (1 - (land + wal + bel + sho) / all));
#pragma omp parallel for schedule(dynamic, 16)
    for (int y = 0; y < H; y++) for (int x = 0; x < W; x++) {
        size_t i = (size_t)y * W + x; Place o = pl[i]; double lat = 90 - (y + .5) / H * 180, lon = (x + .5) / W * 360 - 180; V p = at(lon, lat); float h = o.h; C c;
        float dx = ht[(size_t)y * W + (x + 1) % W] - ht[(size_t)y * W + (x + W - 1) % W], dy = y > 0 && y < H - 1 ? ht[i - W] - ht[i + W] : 0; float k = W / 7200.0f;
        float shade = 1 + (h > 0 ? 6.5f : 1.1f) * k * (-dx * .8f / fmaxf(cosf(lat * RAD), .3f) + -dy * -.8f * -1); shade = shade < .42f ? .42f : shade > 1.6f ? 1.6f : shade;
        float grain = fbm(p, 160, 3, 500);
        if (h <= 0) {
            C deep = {.035f, .150f, .245f}, mid = {.055f, .255f, .355f}, shelf = {.18f, .50f, .53f}, shoal = {.50f, .74f, .66f};
            float s = -h; c = lerp(mid, deep, ss(.12f, .5f, s + .10f * fbm(p, 6, 5, 510))); c = lerp(shelf, c, ss(.018f, .11f, s)); c = lerp(shoal, c, ss(.0f, .028f, s));
            c = lerp(c, (C){.34f, .47f, .55f}, .45f * ss(66, 84, fabs(lat) + 8 * fbm(p, 9, 5, 520)));
            /* still water: pale turquoise, faint long bands, a bright edge */
            C calm = {.12f, .60f, .60f}; float band = .5f + .5f * sinf(asinf(p.y) / RAD * 5.2f + 1.5f * fbm(p, 8, 3, 530));
            c = lerp(c, lerp(calm, (C){.28f, .76f, .72f}, band * .45f), o.belt * .88f); float rim = o.belt * (1 - o.belt) * 4; c = lerp(c, (C){.55f, .90f, .84f}, rim * .35f);
            /* drifting ice near the poles */
            float ice = ss(.05f, .22f, fbm(p, 34, 6, 540) + (fabs(lat) - 80) * .035f); c = lerp(c, (C){.86f, .92f, .94f}, ice * ss(70, 78, fabs(lat)) * (1 - o.belt * .6f));
            if (o.fall > .1f) c = lerp(c, (C){.78f, .95f, .97f}, o.fall);
        } else {
            float cold = fabs(lat) + h * 34 + 7 * fbm(p, 8, 4, 600), m = o.moist;
            C jungle = {.13f, .27f, .12f}, green = {.27f, .39f, .17f}, steppe = {.58f, .54f, .30f}, sand = {.80f, .66f, .42f}, tundra = {.46f, .47f, .38f}, snow = {.93f, .95f, .97f}, rock = {.42f, .36f, .31f}, red = {.54f, .33f, .24f};
            c = m < .42f ? lerp(sand, steppe, m / .42f) : m < .62f ? lerp(steppe, green, (m - .42f) / .20f) : lerp(green, jungle, (m - .62f) / .3f);
            c = lerp(c, green, ss(28, 44, cold) * ss(.22f, .46f, m)); c = lerp(c, tundra, ss(48, 60, cold)); 
            if (o.home == 1) c = lerp(green, jungle, .4f); if (o.home == 2) c = snow; if (o.home == 3) c = lerp(sand, (C){.78f, .55f, .34f}, .4f + grain); if (o.home == 4) c = lerp(green, (C){.40f, .47f, .30f}, .5f);
            c = lerp(c, o.wall > .5f ? red : rock, ss(.16f, .36f, h)); c = lerp(c, rock, ss(.42f, .6f, h) * .7f);
            c = lerp(c, snow, ss(58, 68, cold)); c = lerp(c, snow, ss(.72f, .90f, h + grain * .16f));
            c = lerp((C){.86f, .78f, .58f}, c, ss(.0f, .012f, h));                      /* the beach */
            float g = 1 + grain * .28f; c.r *= g; c.g *= g; c.b *= g;
        }
        out[i * 3] = fminf(c.r * shade, 1) * 255; out[i * 3 + 1] = fminf(c.g * shade, 1) * 255; out[i * 3 + 2] = fminf(c.b * shade, 1) * 255;
    }
    FILE *f = fopen(argc > 2 ? argv[2] : "world.rgb", "wb"); fwrite(out, 3, (size_t)W * H, f); fclose(f); return 0;
}
