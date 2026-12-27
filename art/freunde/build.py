"""Tent toys, garden animals and Lumies as soft plush.
Rebuild with Blender -b --factory-startup --python art/freunde/build.py

Sizes and origins match the game: feet at y = 0, faces towards +z. Material names
in capitals belong to src/fabric.rs, those in lower case to src/world.rs.
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "welt"))
import muster
from stoff import felt, fleece, image, relief, soften, tone
from werkzeug import (
    F32,
    Ding,
    around,
    ball,
    bead,
    bell,
    chain,
    coat,
    cut,
    drift,
    egg,
    egg_mesh,
    frame,
    export,
    eye,
    fresh,
    heart_field,
    join,
    merge,
    paint,
    press,
    ring,
    rod,
    sheet,
    seam,
    short_pile,
    spline,
    srgb,
    step,
    thread,
    tube,
    turned,
    unit,
    vec,
)

fresh()


def knitted():
    height = muster.level(muster.knit()[0])
    return (
        image("Strick", tone(height, 0.66, 1.0)),
        image("Strick Relief", relief(soften(height, 0.6), 2.4), False),
    )


pile, wool = fleece(), felt()
mats = {
    "fleece": paint("Fleece", *pile, roughness=0.95),
    "filz": paint("Filz", *wool, roughness=0.95),
    "strick": paint("Strick", *knitted(), roughness=0.95),
    "flor": paint("Flor", *short_pile(), roughness=0.9, cutout=0.36),
    "glatt": paint("Glatt", roughness=0.6),
    "knopf": paint("Knopf", roughness=0.12),
}
SIDES = (-1, 1)
WHITE, IVORY, CREAM = srgb("fff8ec"), srgb("fbeed6"), srgb("f6dcae")
HONEY, BROWN, COCOA = srgb("d9954f"), srgb("9d6947"), srgb("5a342b")
GREY, INK, SOFTINK = srgb("b4aab3"), srgb("2b2230"), srgb("463b48")
BLUSH, PINK, BERRY = srgb("ffd0d8"), srgb("f0588c"), srgb("a42958")
ORANGE, BLUE, GOLD = srgb("ff9234"), srgb("3b63ad"), srgb("ffc24a")
ROSE = srgb("ff9db4")


def blend(a, b, w):
    return a * (1 - w[:, None]) + b * w[:, None]


def flat(color):
    return lambda p, n=None: np.repeat(np.asarray(color, F32)[None], len(p), 0)


def inside(field, soft=0.006):
    """1 where a helper field covers the point."""
    return lambda p: step(soft, -soft, field(p))


def sample_one(field, p):
    return float(field(p[None])[0])


def tag(d, at, color, turn=0.0, w=0.052, h=0.040):
    """A sewn-in cloth label"""
    c = vec(*at)
    m = turned(0, 0, turn)

    def f(p):
        q = np.abs((p - c) @ m.T) - vec(w, h, 0.0045)
        return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - 0.004

    d.sculpt(f, (c - 0.09, c + 0.09), 0.004, 900, mats["filz"], color)


def plush(name, field, box_, color, count=2000, long=0.045, lift=0.018, width=0.013, faces=9000, cell=0.011, bare=None, flow=None, seed=1, under=0.90, mess=0.5, cloth="fleece", root=0.88, spots=(), at=(0, 0, 0)):
    """Body of cloth with a coat. `bare(p)` is 1 where felt or cloth stays visible."""
    d = Ding(name, at)
    spots = [(vec(*c), r) for c, r in spots]

    def base(v, n):
        c = color(v)
        fur = 1 - bare(v) if bare else np.ones(len(v), F32)
        return c * (1 - (1 - under) * fur[:, None])

    shape = d.sculpt(field, box_, cell, faces, mats[cloth], base)
    if count:
        def keep(p):
            k = 1 - bare(p) if bare else np.ones(len(p), F32)
            for c, r in spots:
                k = k * step(r * 0.9, r * 1.1, np.linalg.norm(p - c, axis=1))
            return k

        coat(d, field, shape, mats["flor"], lambda p, n: color(p), round(count * 1.7), long * 1.05, lift * 0.72, width * 0.95, keep, flow, seed, root=root, mess=mess)
    return d, shape


def limbs(arm=0.078, leg=0.100, wide=0.0):
    """Arms that rest on the belly and short legs towards the viewer."""

    def f(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        a = chain(q, [(0.17 + wide, 0.515, 0.0), (0.265 + wide, 0.40, 0.055), (0.285 + wide, 0.275, 0.130)], [arm * 0.86, arm, arm * 1.08], 0.03)
        return a

    def g(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        a = rod(q, (0.125, 0.125, 0.04), (0.195, 0.120, 0.245), leg, leg * 1.04)
        return join(a, egg(q, (0.205, 0.140, 0.300), (leg * 0.98, leg * 1.18, leg * 0.62)), 0.03)

    return f, g


def seated(head, belly=(0.250, 0.300, 0.215), arm=0.078, leg=0.100, neck=0.055):
    arms, legs = limbs(arm, leg)

    def trunk(p):
        d = egg(p, (0, 0.335, 0), belly) - 0.003 * drift(p, 9, 1.4)
        return d

    def f(p):
        d = join(trunk(p), head(p), neck)
        d = join(d, arms(p), 0.028)
        return join(d, legs(p), 0.035)

    return f, trunk, arms, legs


def soles(d, field, color, r=0.068):
    for s in SIDES:
        bead(d, field, s * 0.212, 0.138, r, mats["filz"], color, 0.13, tall=1.16, sink=0.1)


def mouth(d, field, y, w, drop, color, r=0.0036, stem=0.03):
    """The classic stitched muzzle: a short line down and two curves"""
    thread(d, field, [(0, y + stem, 0), (0, y, 0)], r, mats["glatt"], color, n=14, taper=False)
    a = np.linspace(0, 1, 16)
    for s in SIDES:
        line = np.stack([s * w * a, y - drop * np.sin(a * np.pi) ** 0.8 + 0.006 * a, 0 * a], 1)
        thread(d, field, line, r, mats["glatt"], color, n=26)


def cheeks(d, field, x, y, r, color=BLUSH):
    for s in SIDES:
        bead(d, field, s * x, y, r, mats["filz"], color, 0.12, sink=0.35)


SOLES = [((s * 0.212, 0.138, 0.36), 0.085) for s in SIDES]
BOX = (vec(-0.45, -0.02, -0.38), vec(0.45, 1.10, 0.46))


def bear(name, fur, seed, cap):
    def head(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        d = egg(p, (0, 0.715, 0.0), (0.292, 0.268, 0.262))
        d = join(d, egg(p, (0, 0.655, 0.225), (0.128, 0.098, 0.100)), 0.045)
        ear = cut(egg(q, (0.222, 0.925, -0.01), (0.098, 0.100, 0.060)), egg(q, (0.226, 0.930, 0.062), (0.062, 0.064, 0.038)), 0.02)
        return join(d, ear, 0.030)

    f, trunk, arms, legs = seated(head)
    light = blend(fur[None], WHITE[None], np.array([0.62]))[0]

    def muzzle(p):
        return egg(p, (0, 0.652, 0.245), (0.142, 0.110, 0.110))

    def sweater(p):
        return np.maximum(np.minimum(trunk(p), arms(p)) - 0.03, np.maximum(p[:, 1] - 0.545, 0.11 - p[:, 1] + 0.35 * np.maximum(p[:, 2] - 0.12, 0)))

    def color(p, n=None):
        ears = step(0.05, 0.03, np.hypot(np.abs(p[:, 0]) - 0.226, p[:, 1] - 0.93)) * step(0.0, 0.02, p[:, 2])
        c = blend(np.repeat(fur[None], len(p), 0), light, np.maximum(inside(muzzle, 0.012)(p), 0.8 * ears))
        belly = step(0.20, 0.10, np.hypot(p[:, 0] / 1.0, (p[:, 1] - 0.33) / 1.15)) * step(0.10, 0.17, p[:, 2])
        return blend(c, light, 0.55 * belly * (0 if cap else 1))

    def bare(p):
        b = 0.92 * inside(muzzle, 0.004)(p)
        return np.maximum(b, step(0.60, 0.52, p[:, 1]) * inside(sweater, 0.01)(p)) if cap else b

    d, _ = plush(name, f, BOX, color, 2300, 0.046, 0.020, 0.014, bare=bare, seed=seed, spots=SOLES)
    soles(d, f, light * 0.94)
    if cap:
        green = srgb("3c9068")

        def knit(p):
            body = join(trunk(p), arms(p), 0.04) - 0.020
            band = np.maximum(p[:, 1] - 0.560, 0.180 - p[:, 1])
            hands = 0.300 - p[:, 1] - 0.0 * p[:, 0]
            return np.maximum(np.maximum(body, band), np.where(np.abs(p[:, 0]) > 0.235, hands, -1))

        d.sculpt(knit, BOX, 0.011, 5200, mats["strick"], green, f, size=0.17)
        for y in (0.205, 0.548):
            ring(d, knit, y, mats["glatt"], srgb("8fd07a"), 0.0045, 0.02, 0.012)

        def hat(p):
            c = np.maximum(egg(p, (0, 0.800, -0.03), (0.320, 0.245, 0.300)), 0.835 - p[:, 1] - 0.12 * p[:, 2])
            brim = egg(p, (0, 0.858, 0.215), (0.225, 0.030, 0.165), turned(0.20))
            return join(join(c, brim, 0.022), ball(p, (0, 1.040, -0.03), 0.026), 0.016)

        d.sculpt(hat, (vec(-0.4, 0.74, -0.4), vec(0.4, 1.12, 0.45)), 0.010, 4200, mats["strick"], lambda v, n: blend(np.repeat(srgb("2f8656")[None], len(v), 0), srgb("5fb96c"), step(0.20, 0.27, v[:, 2])), around(hat, f), size=0.15)
        for a in np.linspace(0, np.pi, 5)[:-1]:
            line = [(0.31 * np.cos(a) * np.cos(t), 0.80 + 0.26 * np.sin(t), -0.03 + 0.3 * np.sin(a) * np.cos(t)) for t in np.linspace(0.35, np.pi - 0.35, 30)]
            d.put(tube(np.array(line, F32), 0.0035, 5), mats["glatt"], srgb("226a43"))
    else:
        tag(d, (0.330, 0.955, 0.0), srgb("ffd23f"), -0.22)

    face = around(f)

    def nose(p):
        q = p - vec(0, 0.690, 0.318)
        return egg(q, (0, 0, 0), (0.050 + 0.0, 0.034, 0.030)) + 0.18 * np.maximum(-q[:, 1], 0) * np.abs(q[:, 0]) / 0.05

    d.sculpt(nose, (vec(-0.08, 0.63, 0.26), vec(0.08, 0.75, 0.37)), 0.004, 1200, mats["filz"], COCOA)
    mouth(d, face, 0.622, 0.052, 0.020, COCOA, 0.0042, 0.045)
    for s in SIDES:
        eye(d, face, s * 0.112, 0.765, 0.034, mats)
    cheeks(d, face, 0.180, 0.672, 0.040, blend(light[None], ROSE[None], np.array([0.5]))[0])
    d.done()


bear("Bear", CREAM, 3, False)
bear("Cap", HONEY, 5, True)


def bunny(name, fur, inner, nose_color, seed, long_ears):
    drop = 0.36 if long_ears else 0.30

    def ears(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        a = chain(q, [(0.12, 0.915, -0.03), (0.225, 0.965, -0.02), (0.325, 0.85, 0.015), (0.365, 0.85 - drop, 0.07)], [0.050, 0.062, 0.078, 0.082], 0.02)
        # Pressed flat like two layers of cloth
        return a

    def head(p):
        d = egg(p, (0, 0.700, 0.01), (0.262, 0.252, 0.242))
        d = join(d, egg(p, (0, 0.640, 0.205), (0.115, 0.085, 0.072)), 0.05)
        return join(d, ears(p), 0.022)

    f, trunk, arms, legs = seated(head, (0.236, 0.292, 0.205), 0.070, 0.094)

    def pad_(p):
        q = np.abs(p[:, 0])
        line = np.hypot(q - (0.235 + 0.35 * (0.93 - p[:, 1])).clip(0.22, 0.36), 0)
        return step(0.045, 0.030, line) * step(0.60, 0.66, p[:, 1]) * step(0.94, 0.88, p[:, 1]) * step(0.02, 0.05, p[:, 2] - 0.0) * step(0.24, 0.27, q)

    light = blend(fur[None], WHITE[None], np.array([0.55]))[0]

    def color(p, n=None):
        c = np.repeat(fur[None], len(p), 0)
        c = blend(c, light, step(0.17, 0.08, np.hypot(p[:, 0], (p[:, 1] - 0.62) * 1.4)) * step(0.15, 0.2, p[:, 2]))
        c = blend(c, light, 0.8 * step(0.19, 0.10, np.hypot(p[:, 0], (p[:, 1] - 0.32) / 1.2)) * step(0.10, 0.16, p[:, 2]))
        return blend(c, inner, pad_(p))

    d, _ = plush(name, f, (vec(-0.52, -0.02, -0.34), vec(0.52, 1.10, 0.44)), color, 2300, 0.040, 0.017, 0.013, bare=lambda p: 0.8 * pad_(p), seed=seed, spots=SOLES)
    soles(d, f, inner, 0.058)
    bead(d, f, 0, 0.678, 0.030, mats["filz"], nose_color, 0.55, tall=0.76, sink=0.2)
    mouth(d, f, 0.622, 0.040, 0.015, nose_color * 0.55, 0.0036, 0.035)
    for s in SIDES:
        eye(d, f, s * 0.106, 0.742, 0.029, mats)
        for k in (-1, 0, 1):
            thread(d, f, [(s * 0.060, 0.640 + k * 0.012, 0), (s * 0.128, 0.645 + k * 0.026, 0)], 0.0020, mats["glatt"], light * 0.72, 0.004, 12)
    cheeks(d, f, 0.158, 0.660, 0.034)
    # Fluffy tail, seen when a friend is carried
    tail = lambda p: ball(p, (0, 0.16, -0.225), 0.075)
    shape = d.sculpt(tail, (vec(-0.1, 0.06, -0.33), vec(0.1, 0.26, -0.12)), 0.010, 700, mats["fleece"], WHITE)
    coat(d, tail, shape, mats["flor"], WHITE, 160, 0.045, 0.026, 0.014, flow=lambda p, n: n + 0.3, seed=2)
    d.done()


bunny("Bunny", IVORY, BLUSH, srgb("8a5a4a"), 7, False)
bunny("GreyBunny", GREY, srgb("f3c9d2"), srgb("ee7f9d"), 8, True)


def cub():
    def head(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        d = egg(p, (0, 0.710, 0.03), (0.338, 0.300, 0.290))
        d = join(d, egg(q, (0.066, 0.630, 0.285), (0.086, 0.066, 0.062)), 0.03)
        ear = cut(egg(q, (0.268, 0.930, 0.0), (0.105, 0.102, 0.058)), egg(q, (0.270, 0.930, 0.062), (0.066, 0.064, 0.036)), 0.016)
        return join(d, ear, 0.035)

    f, trunk, arms, legs = seated(head, arm=0.082, leg=0.104)

    def stripes(p):
        """Hand-drawn tiger marks: forehead, cheeks, arms, flanks and legs"""
        q = np.abs(p[:, 0])
        y, z = p[:, 1], p[:, 2]

        def mark(x0, y0, x1, y1, w):
            a, b = np.array([x0, y0]), np.array([x1, y1])
            k = np.stack([q, y], 1) - a
            h = np.clip(k @ (b - a) / ((b - a) @ (b - a)), 0, 1)
            return step(0.007, -0.004, np.linalg.norm(k - h[:, None] * (b - a), axis=1) - w * np.sin(np.pi * (0.14 + 0.72 * h)) ** 0.8)

        front = step(-0.02, 0.06, z)
        m = mark(0.0, 0.985, 0.0, 0.865, 0.026) * front
        m = np.maximum(m, mark(0.075, 0.990, 0.100, 0.878, 0.021) * front)
        m = np.maximum(m, mark(0.155, 0.965, 0.165, 0.890, 0.016) * front)
        for y0 in (0.755, 0.690, 0.625):
            m = np.maximum(m, mark(0.360, y0 + 0.022, 0.245, y0, 0.019))
        for y0 in (0.44, 0.36):
            m = np.maximum(m, mark(0.40, y0, 0.215, y0 + 0.02, 0.018))
        back = step(0.02, -0.08, z)
        wave = step(0.35, 0.75, np.sin(y * 46 + 2.0 * np.cos(q * 9)))
        m = np.maximum(m, wave * back)
        return np.maximum(m, step(0.15, 0.75, np.sin(z * 62)) * inside(legs, 0.02)(p) * step(0.02, 0.08, z) * step(0.24, 0.21, z) * step(0.13, 0.2, y))

    def color(p, n=None):
        c = np.repeat(WHITE[None], len(p), 0)
        rim = step(0.115, 0.105, np.hypot(np.abs(p[:, 0]) - 0.268, p[:, 1] - 0.930)) * step(0.070, 0.082, np.hypot(np.abs(p[:, 0]) - 0.268, p[:, 1] - 0.930)) * step(0.86, 0.9, p[:, 1])
        return blend(c, INK * 1.4, np.maximum(stripes(p), rim * 0.9))

    d, _ = plush("Cub", f, (vec(-0.45, -0.02, -0.38), vec(0.45, 1.10, 0.46)), color, 2700, 0.040, 0.017, 0.013, 11000, seed=11, spots=SOLES)
    soles(d, f, BLUSH, 0.070)

    def nose(p):
        q = p - vec(0, 0.672, 0.352)
        return egg(q, (0, 0, 0), (0.046, 0.030, 0.026)) + 0.25 * np.maximum(-q[:, 1], 0) * np.abs(q[:, 0]) / 0.046

    d.sculpt(nose, (vec(-0.08, 0.61, 0.29), vec(0.08, 0.73, 0.41)), 0.004, 1000, mats["filz"], srgb("ee8a86"))
    mouth(d, f, 0.598, 0.060, 0.022, SOFTINK, 0.0042, 0.050)
    for s in SIDES:
        eye(d, f, s * 0.140, 0.755, 0.046, mats, iris=srgb("6fb6d8"))
        for k in (-1, 0, 1):
            thread(d, f, [(s * 0.105, 0.628 + k * 0.012, 0), (s * 0.215, 0.632 + k * 0.03, 0)], 0.0022, mats["glatt"], SOFTINK * 2.0, 0.006, 12)
    cheeks(d, f, 0.222, 0.665, 0.040)
    d.done()


cub()


def panda():
    def head(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        d = egg(p, (0, 0.690, 0.0), (0.296, 0.262, 0.262))
        d = join(d, egg(p, (0, 0.625, 0.225), (0.110, 0.080, 0.078)), 0.05)
        return join(d, egg(q, (0.215, 0.905, -0.01), (0.092, 0.092, 0.056)), 0.024)

    f, trunk, arms, legs = seated(head)

    def dark(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        ears = step(0.862, 0.878, p[:, 1]) * step(0.128, 0.142, q[:, 0])
        patch = inside(lambda p: egg(p, (0.112, 0.698, 0.235), (0.070, 0.092, 0.1), turned(0, 0, -0.42)), 0.010)(q)
        limbs_ = np.maximum(inside(lambda p: arms(p) - 0.012, 0.012)(p), inside(lambda p: legs(p) - 0.010, 0.012)(p) * step(0.02, 0.10, p[:, 2]))
        sash = step(0.44, 0.47, p[:, 1]) * step(0.565, 0.54, p[:, 1])
        return np.maximum.reduce([ears, patch, limbs_ * step(0.60, 0.56, p[:, 1]), sash])

    def color(p, n=None):
        return blend(np.repeat(WHITE[None], len(p), 0), INK * 1.5, dark(p))

    d, _ = plush("Panda", f, BOX, color, 2400, 0.042, 0.018, 0.013, 10000, seed=13, spots=SOLES)
    soles(d, f, srgb("8d7f8c"))
    bead(d, f, 0, 0.660, 0.036, mats["filz"], INK, 0.5, tall=0.72)
    mouth(d, f, 0.600, 0.048, 0.018, INK, 0.0040, 0.045)
    for s in SIDES:
        eye(d, f, s * 0.108, 0.712, 0.034, mats, iris=srgb("6a4634"))
    cheeks(d, f, 0.185, 0.620, 0.040)
    d.done()


panda()


def doll():
    skin, red, yarn = srgb("ffd0a6"), srgb("e23a5f"), srgb("ff9c3a")

    def head(p):
        return egg(p, (0, 0.735, 0), (0.262, 0.258, 0.240))

    arms, legs = limbs(0.066, 0.088)

    def f(p):
        d = join(head(p), rod(p, (0, 0.40, 0), (0, 0.60, 0), 0.10), 0.03)
        return join(join(d, arms(p), 0.02), legs(p), 0.02)

    def dress(p):
        x, y, z = p.T
        a = np.arctan2(z, x)
        k = step(0.52, 0.12, y)
        r = 0.150 + 0.150 * k + 0.014 * k * np.sin(a * 11 + 0.8 * np.sin(a * 3))
        d = (np.hypot(x, z * 1.12) - r) * 0.8
        d = np.maximum(d, np.maximum(y - 0.545, 0.115 + 0.010 * np.sin(a * 11) - y))
        return join(d, np.maximum(arms(p) - 0.018, 0.40 - y), 0.02)

    def color(p, n=None):
        c = np.repeat(skin[None], len(p), 0)
        socks = inside(lambda q: legs(q) - 0.01, 0.01)(p)
        bands = step(-0.1, 0.1, np.sin(p[:, 2] * 85))
        return blend(c, blend(np.repeat(WHITE[None], len(p), 0), srgb("ff7d95"), bands), socks * step(0.60, 0.5, p[:, 1]) * step(0.235, 0.21, p[:, 1]))

    d = Ding("Doll")
    d.sculpt(f, BOX, 0.011, 7000, mats["filz"], lambda v, n: color(v), around(f, dress))

    def fabric(v, n):
        c = np.repeat(red[None], len(v), 0)
        return blend(c, WHITE, step(0.150, 0.138, v[:, 1]))

    d.sculpt(dress, (vec(-0.42, 0.06, -0.38), vec(0.42, 0.62, 0.40)), 0.010, 7000, mats["fleece"], fabric, around(f, dress))

    # Embroidered dots on the skirt
    for row, (y, count) in enumerate([(0.330, 11), (0.255, 13), (0.185, 15)]):
        for i in range(count):
            a = np.pi * ((i + 0.5 * (row % 2)) / (count - 1) - 0.0)
            p = vec(0.02 * np.cos(a), y, 0.02 * np.sin(a))
            out = vec(np.cos(a), 0, np.sin(a))
            for _ in range(60):
                p = p - out * min(sample_one(dress, p), -0.0002) * 0.85
            if row == 0 and abs(p[0]) < 0.12:
                continue
            v, t, n = egg_mesh((0, 0, 0), (0.017, 0.017, 0.005), 12, 7)
            place = frame(out)
            d.put(((v @ place + p).astype(F32), t, unit(n @ place)), mats["filz"], WHITE)

    # Yarn: a parted cap of strands and two thick pigtails
    strands = []
    for s in SIDES:
        for i in range(34):
            a = np.pi * (0.06 + 0.90 * i / 33)
            line = np.array([(s * 0.262 * np.sin(t) * 1.0, 0.735 + 0.262 * np.cos(t) * np.sin(a) * 1.02 + 0.0, 0.245 * np.cos(t) * np.cos(a) - 0.01) for t in np.linspace(0.0, 1.38, 12)], F32)
            line = line + unit(line - vec(0, 0.735, 0)) * (0.012 + 0.003 * np.sin(i * 2.1))
            strands.append((tube(line, 0.0165, 5), i))
    for j, (shape, i) in enumerate(strands):
        d.put(shape, mats["strick"], yarn * (0.86 + 0.20 * ((j * 37) % 10) / 10), size=0.05)
    fringe = []
    for i in range(13):
        x = -0.125 + 0.25 * i / 12
        line = press(f, [(x * k, 0.985 - 0.100 * t, 0) for t, k in zip(np.linspace(0, 1, 9), np.linspace(0.75, 1.15, 9))], 0.012)
        fringe.append(tube(line, np.linspace(0.016, 0.010, 9), 5))
    d.put(merge(fringe), mats["strick"], yarn * 0.96, size=0.05)
    rng = np.random.default_rng(4)
    for s in SIDES:
        root = vec(s * 0.262, 0.800, 0.03)
        for i in range(26):
            a, r = rng.uniform(0, 2 * np.pi), 0.045 * rng.uniform(0.2, 1) ** 0.5
            off = vec(np.cos(a) * r, 0, np.sin(a) * r)
            tip = 0.75 + 0.25 * rng.random()
            line = spline([root + off * 0.35, root + vec(s * 0.085, 0.03, 0.01) + off, root + vec(s * 0.150, -0.10, 0.03) + off * 1.35, root + vec(s * 0.155, -0.29 * tip, 0.06) + off * 1.55], 12)
            d.put(tube(line, 0.0135, 5), mats["strick"], yarn * rng.uniform(0.84, 1.10), size=0.05)
        for k in SIDES:
            bow = lambda p, k=k: egg(p, root + vec(s * 0.045, k * 0.052 + 0.02, 0.055), (0.026, 0.052, 0.022), turned(0, 0, k * 0.35))
            d.sculpt(bow, (root - 0.14, root + 0.14), 0.007, 500, mats["filz"], PINK)
        knot = lambda p: ball(p, root + vec(s * 0.045, 0.02, 0.065), 0.024)
        d.sculpt(knot, (root - 0.1, root + 0.13), 0.006, 260, mats["filz"], BERRY)
        eye(d, f, s * 0.094, 0.745, 0.028, mats)
        for k in (-1, 0, 1):
            thread(d, f, [(s * (0.094 + 0.026 * k), 0.772, 0), (s * (0.098 + 0.044 * k), 0.798 - 0.006 * abs(k), 0)], 0.0026, mats["glatt"], SOFTINK, n=8)
    cheeks(d, f, 0.142, 0.672, 0.036, srgb("ff8f86"))
    bead(d, f, 0, 0.692, 0.016, mats["filz"], srgb("f29a6e"), 0.6)
    a = np.linspace(-1, 1, 20)
    thread(d, f, np.stack([0.056 * a, 0.636 + 0.020 * a * a, 0 * a], 1), 0.0045, mats["glatt"], srgb("c03349"))
    patch = lambda p: heart_field(p, (0, 0.375, 0.225), 0.13, 0.020)
    d.sculpt(patch, (vec(-0.1, 0.26, 0.17), vec(0.1, 0.48, 0.28)), 0.005, 700, mats["filz"], WHITE)
    d.done()


doll()


def orange_friend():
    def head(p):
        d = egg(p, (0, 0.735, 0), (0.290, 0.278, 0.258))
        return d

    f, trunk, arms, legs = seated(head, (0.262, 0.300, 0.222))

    def color(p, n=None):
        c = np.repeat(ORANGE[None], len(p), 0)
        c = blend(c, BLUE, inside(lambda q: legs(q) - 0.012, 0.014)(p) * step(0.03, 0.09, p[:, 2]))
        belly = step(0.165, 0.150, np.hypot(p[:, 0], (p[:, 1] - 0.36) / 1.15)) * step(0.10, 0.16, p[:, 2])
        return blend(c, srgb("ffd47a"), belly)

    d, _ = plush("Orange", f, BOX, color, 2400, 0.052, 0.025, 0.014, seed=17, mess=0.7, spots=SOLES)
    soles(d, f, srgb("8fc4f2"))
    grin = lambda p: egg(p, (0, 0.665, 0.0), (0.172, 0.088, 0.5))

    def lips(p):
        a = np.linalg.norm(p, axis=1) * 0 + np.maximum(grin(p), np.maximum(f(p) - 0.022, 0.13 - p[:, 2]))
        return np.maximum(a, -(p[:, 1] - 0.60) - 0.075 + 0.0 * p[:, 0])

    d.sculpt(lips, (vec(-0.24, 0.54, 0.05), vec(0.24, 0.79, 0.34)), 0.007, 1800, mats["filz"], srgb("4a2233"))
    tongue = lambda p: heart_field(p, (0, 0.628, 0.268), 0.125, 0.026, turned(0.25))
    d.sculpt(tongue, (vec(-0.1, 0.53, 0.20), vec(0.1, 0.72, 0.33)), 0.005, 700, mats["filz"], PINK)
    for s in SIDES:
        eye(d, f, s * 0.098, 0.838, 0.050, mats, white=WHITE)
        line = spline([(s * 0.060, 0.985, 0.0), (s * 0.085, 1.08, 0.01), (s * 0.055, 1.14, 0.03), (s * 0.100, 1.195, 0.03)], 26)
        d.put(tube(line, 0.013, 7), mats["strick"], srgb("4a3a55"), size=0.05)
        end = line[-1]
        pom = lambda p, end=end: ball(p, end, 0.040)
        shape = d.sculpt(pom, (end - 0.07, end + 0.07), 0.009, 400, mats["fleece"], srgb("ffc93f"))
        coat(d, pom, shape, mats["flor"], srgb("ffc93f"), 70, 0.034, 0.028, 0.012, flow=lambda p, n: n + 0.2, seed=3)
    d.done()


orange_friend()


def chick():
    def f(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        d = egg(p, (0, 0.360, 0), (0.352, 0.352, 0.342)) - 0.004 * drift(p, 7, 0.4)
        wing = egg(q, (0.345, 0.335, 0.02), (0.060, 0.125, 0.105), turned(0, 0, 0.50))
        return join(d, wing, 0.022)

    def color(p, n=None):
        c = np.repeat(WHITE[None], len(p), 0)
        return blend(c, srgb("ffe9b8"), 0.65 * step(0.28, 0.05, p[:, 1]))

    label = lambda p: np.hypot(p[:, 0] - 0.0, p[:, 1] - 0.185)
    d, _ = plush("Chick", f, (vec(-0.45, -0.02, -0.40), vec(0.45, 0.80, 0.42)), color, 2600, 0.052, 0.024, 0.015, bare=lambda p: step(0.112, 0.095, label(p)) * step(0.1, 0.2, p[:, 2]), seed=19)
    beak = lambda p: join(egg(p, (0, 0.418, 0.352), (0.074, 0.036, 0.062), turned(-0.15)), egg(p, (0, 0.384, 0.342), (0.052, 0.024, 0.044), turned(0.2)), 0.004)
    d.sculpt(beak, (vec(-0.12, 0.33, 0.25), vec(0.12, 0.49, 0.45)), 0.006, 1400, mats["filz"], ORANGE)
    for s in SIDES:
        eye(d, f, s * 0.138, 0.480, 0.040, mats)
        foot = lambda p, s=s: join(join(rod(p, (s * 0.11, 0.028, 0.22), (s * 0.11, 0.024, 0.37), 0.024), rod(p, (s * 0.11, 0.028, 0.22), (s * 0.055, 0.024, 0.34), 0.022), 0.012), rod(p, (s * 0.11, 0.028, 0.22), (s * 0.165, 0.024, 0.34), 0.022), 0.012)
        d.sculpt(foot, (vec(s * 0.11 - 0.12, -0.02, 0.15), vec(s * 0.11 + 0.12, 0.09, 0.42)), 0.007, 700, mats["filz"], ORANGE)
    cheeks(d, f, 0.212, 0.402, 0.040)
    # A tuft on the crown and the embroidered slice of cake
    for i, x in enumerate((-0.03, 0.0, 0.035)):
        d.put(tube(spline([(x * 0.4, 0.70, 0.02), (x, 0.76, 0.03), (x * 2.2, 0.80, 0.055)], 10), np.linspace(0.016, 0.006, 10), 6), mats["filz"], srgb("ffd76a"))
    bead(d, f, 0.0, 0.180, 0.100, mats["filz"], srgb("ffe3ea"), 0.10, sink=0.1, tall=0.92)
    cake = lambda p: egg(p, (0, 0.164, 0.335), (0.062, 0.034, 0.018))
    for (y, color_, h) in [(0.146, srgb("f6c98a"), 0.020), (0.170, srgb("ff9ec0"), 0.015), (0.188, WHITE, 0.012)]:
        layer = lambda p, y=y, h=h: np.linalg.norm(np.maximum(np.abs(p - vec(0, y, 0.322)) - vec(0.050, h * 0.5, 0.012), 0), axis=1) - 0.006
        d.sculpt(layer, (vec(-0.09, y - 0.05, 0.28), vec(0.09, y + 0.05, 0.37)), 0.0045, 500, mats["filz"], color_)
    cherry = lambda p: ball(p, (0, 0.212, 0.330), 0.015)
    d.sculpt(cherry, (vec(-0.03, 0.18, 0.30), vec(0.03, 0.24, 0.36)), 0.004, 200, mats["glatt"], srgb("d92a48"))
    d.done()


chick()


def cat():
    fur, light = srgb("ffcfd9"), srgb("fff0ee")

    def ears(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        e = rod(q, (0.215, 0.575, 0.03), (0.292, 0.765, 0.045), 0.092, 0.020)
        return cut(e, rod(q, (0.222, 0.590, 0.105), (0.284, 0.722, 0.085), 0.050, 0.012), 0.014)

    def f(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        d = egg(p, (0, 0.350, 0), (0.396, 0.330, 0.398)) - 0.003 * drift(p, 7, 2.4)
        d = join(d, ears(p), 0.035)
        d = join(d, egg(p, (0, 0.300, 0.372), (0.090, 0.050, 0.040)), 0.04)
        return join(d, egg(q, (0.185, 0.062, 0.225), (0.088, 0.064, 0.105)), 0.022)

    def color(p, n=None):
        q = np.abs(p[:, 0])
        c = np.repeat(fur[None], len(p), 0)
        c = blend(c, light, step(0.27, 0.14, np.hypot(p[:, 0], (p[:, 1] - 0.20) * 1.25)) * step(0.1, 0.24, p[:, 2]))
        inner = inside(lambda r: rod(np.abs(r) * vec(1, 1, 1), (0.222, 0.590, 0.100), (0.284, 0.722, 0.080), 0.050, 0.012), 0.01)(p) * step(0.03, 0.05, p[:, 2])
        return blend(c, srgb("ff8fae"), inner)

    d, _ = plush("Cat", f, (vec(-0.48, -0.03, -0.45), vec(0.48, 0.84, 0.48)), color, 2700, 0.040, 0.017, 0.014, 10000, seed=23)
    for s in SIDES:
        eye(d, f, s * 0.172, 0.408, 0.098, mats, iris=srgb("1f8fd0"), tall=1.10)
        for k in (-1, 0, 1):
            thread(d, f, [(s * 0.205, 0.285 + k * 0.010, 0), (s * 0.330, 0.292 + k * 0.034, 0)], 0.0030, mats["glatt"], srgb("d98aa0"), 0.010, 14)
            thread(d, f, [(s * (0.185 + k * 0.026), 0.075, 0), (s * (0.185 + k * 0.026), 0.040, 0)], 0.0036, mats["glatt"], srgb("ee86a4"), n=8)
    cheeks(d, f, 0.268, 0.278, 0.036, ROSE)
    bead(d, f, 0, 0.328, 0.022, mats["filz"], srgb("e2487a"), 0.6, tall=0.75)
    mouth(d, f, 0.284, 0.040, 0.016, srgb("b03c62"), 0.0042, 0.030)
    # The pink tuft between the ears
    rng = np.random.default_rng(6)
    knob = lambda p: egg(p, (0.0, 0.655, 0.16), (0.070, 0.050, 0.070))
    shape = d.sculpt(knob, (vec(-0.12, 0.57, 0.05), vec(0.12, 0.74, 0.27)), 0.010, 500, mats["fleece"], PINK)
    coat(d, knob, shape, mats["flor"], srgb("ff5f98"), 150, 0.090, 0.060, 0.017, flow=lambda p, n: n * 0 + vec(0.35, 0.55, 0.75), seed=5, mess=0.6)
    tail = lambda p: chain(p, spline([(0.10, 0.10, -0.36), (0.30, 0.12, -0.44), (0.42, 0.24, -0.32), (0.40, 0.34, -0.22)], 12), [0.045] * 12, 0.01)
    shape = d.sculpt(tail, (vec(0.0, 0.0, -0.52), vec(0.52, 0.42, -0.14)), 0.011, 1000, mats["fleece"], fur)
    coat(d, tail, shape, mats["flor"], fur, 260, 0.036, 0.018, 0.012, seed=9)
    d.done()


cat()


def bird():
    brown, cream = srgb("b07a4c"), srgb("fbe0ae")

    def f(p):
        q = p * vec(1, 1, 1)
        q[:, 0] = np.abs(q[:, 0])
        d = join(egg(p, (0, 0.200, -0.02), (0.215, 0.200, 0.262)), egg(p, (0, 0.352, 0.130), (0.170, 0.160, 0.162)), 0.07)
        return join(d, egg(p, (0, 0.225, -0.285), (0.075, 0.030, 0.125), turned(0.45)), 0.05)

    def color(p, n=None):
        c = np.repeat(brown[None], len(p), 0)
        front = step(-0.05, 0.10, p[:, 2] - 0.9 * np.maximum(p[:, 1] - 0.24, 0) + 0.10 * np.cos(p[:, 0] * 16)) * step(0.46, 0.38, p[:, 1])
        return blend(c, cream, np.maximum(front, step(0.10, 0.05, p[:, 1])))

    d, _ = plush("Bird", f, (vec(-0.30, -0.03, -0.46), vec(0.30, 0.56, 0.34)), color, 1700, 0.036, 0.015, 0.012, 6000, 0.010, seed=29)
    for s in SIDES:
        wing = lambda p, s=s: egg(p, (s * 0.198, 0.232, -0.055), (0.036, 0.110, 0.185), turned(0.35, s * 0.12, -s * 0.12))
        d.sculpt(wing, (vec(s * 0.2 - 0.12, 0.08, -0.30), vec(s * 0.2 + 0.12, 0.40, 0.18)), 0.008, 1400, mats["filz"], lambda v, n: blend(np.repeat(srgb("8a5a38")[None], len(v), 0), srgb("c98f5c"), step(-0.3, 0.6, np.sin((v[:, 2] * 1.0 + v[:, 1] * 0.5) * 55))))
        eye(d, f, s * 0.082, 0.392, 0.027, mats)
        foot = lambda p, s=s: join(rod(p, (s * 0.07, 0.016, 0.02), (s * 0.075, 0.014, 0.13), 0.014), rod(p, (s * 0.07, 0.016, 0.02), (s * 0.115, 0.014, 0.10), 0.013), 0.01)
        d.sculpt(foot, (vec(s * 0.08 - 0.08, -0.02, -0.03), vec(s * 0.08 + 0.08, 0.05, 0.17)), 0.006, 400, mats["filz"], ORANGE)
    beak = lambda p: rod(p, (0, 0.345, 0.265), (0, 0.332, 0.375), 0.038, 0.006)
    d.sculpt(beak, (vec(-0.06, 0.28, 0.22), vec(0.06, 0.41, 0.40)), 0.005, 700, mats["filz"], GOLD)
    cheeks(d, f, 0.116, 0.335, 0.024)
    d.done()


bird()
exec((HERE / "garten.py").read_text())
export(HERE.parents[1] / "assets/freunde/Freunde.glb", HERE / "Freunde.blend")
