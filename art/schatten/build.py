"""Fussel, the first of the little shadow creatures, and Luna's ball of wool.
Rebuild with Blender -b --factory-startup --python art/schatten/build.py

Sizes and origins match the game: feet at y = 0, faces towards +z. Material names
in capitals belong to src/fabric.rs.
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
    ball,
    bead,
    blend,
    chain,
    coat,
    drift,
    egg,
    export,
    eye,
    fresh,
    join,
    paint,
    short_pile,
    spline,
    srgb,
    step,
    thread,
    tube,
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
DUSK, HAZE, TIP = srgb("56498f"), srgb("8474c4"), srgb("c3b4f0")
RASPBERRY, LIGHTER = srgb("ef4a82"), srgb("ff8db2")


def mirror(p):
    q = p * vec(1, 1, 1)
    q[:, 0] = np.abs(q[:, 0])
    return q


def fluffy(name, field, box_, color, count, long, lift, width, faces, cell=0.011, seed=1, flow=None, at=(0, 0, 0), mess=0.6, root=0.86):
    """A body of cloth below a long, soft coat"""
    d = Ding(name, at)
    shape = d.sculpt(field, box_, cell, faces, mats["fleece"], lambda v, n: color(v) * 0.92)
    coat(d, field, shape, mats["flor"], lambda p, n: color(p), count, long, lift, width, None, flow, seed, root=root, mess=mess)
    return d


def fussel():
    """Round as a ball of down, with short feet and very bright eyes. Nothing on
    him is pointed, dark or sharp, so nobody has to be afraid of a shadow."""

    def f(p):
        q = mirror(p)
        d = egg(p, (0, 0.315, 0), (0.300, 0.285, 0.275)) - 0.006 * drift(p, 8, 2.0)
        d = join(d, egg(p, (0, 0.560, -0.02), (0.110, 0.090, 0.105)), 0.10)
        return join(d, egg(q, (0.115, 0.040, 0.085), (0.082, 0.045, 0.110)), 0.025)

    def color(p, n=None):
        c = blend(np.repeat(DUSK[None], len(p), 0), HAZE, step(0.10, 0.52, p[:, 1]))
        c = blend(c, TIP, 0.75 * step(0.50, 0.68, p[:, 1]))
        face = step(0.225, 0.120, np.hypot(p[:, 0] / 1.15, p[:, 1] - 0.355)) * step(0.10, 0.20, p[:, 2])
        c = blend(c, TIP, 0.62 * face)
        return blend(c, HAZE, step(0.075, 0.045, p[:, 1]))

    # The down stands up a little and turns once around the crown.
    swirl = lambda p, n: np.stack([0.9 * p[:, 0] - 0.5 * p[:, 2], 0.25 - 0.9 * (p[:, 1] < 0.5), 0.9 * p[:, 2] + 0.5 * p[:, 0]], 1)
    d = fluffy("Fussel", f, (vec(-0.40, -0.03, -0.38), vec(0.40, 0.74, 0.38)), color, 3600, 0.074, 0.044, 0.016, 7500, seed=61, flow=swirl)
    wisp = spline([(0.0, 0.610, -0.01), (0.015, 0.700, 0.0), (0.060, 0.765, 0.02), (0.105, 0.745, 0.035)], 14)
    lock = lambda p: chain(p, wisp, np.linspace(0.052, 0.016, 14), 0.01)
    shape = d.sculpt(lock, (vec(-0.10, 0.54, -0.10), vec(0.18, 0.84, 0.12)), 0.009, 700, mats["fleece"], TIP)
    coat(d, lock, shape, mats["flor"], TIP, 260, 0.052, 0.022, 0.012, flow=lambda p, n: np.gradient(wisp, axis=0)[np.argmin(((p[:, None] - wisp[None]) ** 2).sum(-1), 1)], seed=62, root=0.9)
    for s in SIDES:
        bead(d, f, s * 0.195, 0.285, 0.036, mats["filz"], srgb("f7a3cf"), 0.14, sink=0.0, level=0.026)
    # A tiny, uncertain smile
    a = np.linspace(-1, 1, 18)
    thread(d, f, np.stack([0.030 * a, 0.268 + 0.010 * a**2, 0 * a], 1), 0.0052, mats["glatt"], srgb("3a2c63"), level=0.030, n=24)
    d.done()

    eyes = Ding("Fussel.Augen", (0, 0.365, 0.26))
    for s in SIDES:
        bead(eyes, f, s * 0.103, 0.365, 0.086, mats["glatt"], srgb("fff7d6"), 0.34, sink=0.0, tall=1.12, level=0.016)
        eye(eyes, lambda p: f(p) - 0.036, s * 0.099, 0.362, 0.050, mats, color=(0.030, 0.020, 0.060), tall=1.12)
    eyes.done()

    for s, side in ((-1, "L"), (1, "R")):
        at = (s * 0.262, 0.330, 0.070)
        arm = lambda p, s=s: chain(p, [at, (s * 0.335, 0.262, 0.120), (s * 0.345, 0.195, 0.160)], [0.050, 0.052, 0.058], 0.02)
        d = fluffy(f"Fussel.Arm.{side}", arm, (vec(s * 0.31 - 0.13, 0.10, 0.0), vec(s * 0.31 + 0.13, 0.42, 0.25)), color, 330, 0.044, 0.022, 0.012, 1100, 0.010, seed=63 + s, at=at)
        d.done()
        # Two soft tufts that hang when he is shy
        at = (s * 0.150, 0.555, -0.01)
        bow = spline([at, (s * 0.235, 0.660, -0.02), (s * 0.330, 0.660, -0.02), (s * 0.385, 0.585, 0.0)], 14)
        tuft = lambda p, bow=bow: chain(p, bow, np.interp(np.linspace(0, 1, 14), [0, 0.45, 1], [0.042, 0.058, 0.026]), 0.01)
        along = lambda p, n, bow=bow: np.gradient(bow, axis=0)[np.argmin(((p[:, None] - bow[None]) ** 2).sum(-1), 1)]
        d = fluffy(f"Fussel.Ohr.{side}", tuft, (vec(s * 0.27 - 0.20, 0.46, -0.12), vec(s * 0.27 + 0.20, 0.78, 0.10)), lambda p: blend(np.repeat(HAZE[None], len(p), 0), TIP, step(0.20, 0.36, np.abs(p[:, 0]))), 420, 0.060, 0.026, 0.013, 1100, 0.010, seed=66 + s, flow=along, at=at)
        d.done()


fussel()


def ball_of_wool():
    """Its middle is the origin, so that it can roll."""
    r = 0.155
    d = Ding("Wollknäuel")
    d.sculpt(lambda p: ball(p, (0, 0, 0), r - 0.012), (vec(-0.2, -0.2, -0.2), vec(0.2, 0.2, 0.2)), 0.012, 900, mats["strick"], RASPBERRY * 0.72, size=0.10)
    rng = np.random.default_rng(71)
    a = np.linspace(0, 2 * np.pi, 46, dtype=F32)
    for bundle in range(11):
        pole = unit(rng.normal(size=3).astype(F32))
        u = unit(np.cross(pole, vec(0.3, 1, 0.2)))
        w = np.cross(pole, u)
        for i in range(5):
            off = (i - 2) * 0.0175 + rng.normal(0, 0.002)
            wide = np.sqrt(max(r * r - off * off, 0.0)) + 0.003 * np.sin(3 * a + bundle) + 0.002 * (bundle % 3)
            line = pole * off + np.outer(np.cos(a) * wide, u) + np.outer(np.sin(a) * wide, w)
            d.put(tube(line.astype(F32), 0.0088, 7), mats["strick"], blend(RASPBERRY[None], LIGHTER[None], np.array([0.12 * i + 0.25 * rng.random()]))[0], size=0.05)
    d.done()


ball_of_wool()
export(HERE.parents[1] / "assets/schatten/Schattenlinge.glb", HERE / "Schattenlinge.blend")
