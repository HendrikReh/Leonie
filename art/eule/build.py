"""The white owl from Leonie's picture on black paper, once she has left it.
Rebuild with Blender -b --factory-startup --python art/eule/build.py

The proportions come from the study of her picture: irregular white paint, two
eyes that do not quite match, a folded beak of paper. drawing() in
art/zimmer/build.py lays the same owl flat on the wall.

Sizes and origins match the game: feet at y = 0, faces towards +z. The head is a
model of its own, because an owl turns it alone. Material names in capitals
belong to src/fabric.rs.
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / part) for part in ("welt", "figuren")]
from stoff import felt, fleece
from werkzeug import (
    F32,
    Ding,
    bead,
    blend,
    chain,
    coat,
    drift,
    egg,
    egg_mesh,
    export,
    eye,
    fresh,
    join,
    paint,
    press,
    scatter,
    settle,
    short_pile,
    slope,
    srgb,
    step,
    strew,
    thread,
    to_blender,
    unit,
    vec,
)

fresh()
mats = {
    "fleece": paint("Fleece", *fleece(), roughness=0.95),
    "filz": paint("Filz", *felt(), roughness=0.95),
    "flor": paint("Flor", *short_pile(), roughness=0.9, cutout=0.36),
    "glatt": paint("Glatt", roughness=0.6),
    "knopf": paint("Knopf", roughness=0.12),
}
SIDES = ((-1, "L"), (1, "R"))
SNOW, CHALK, SHADE = srgb("fffdf6"), srgb("fff3da"), srgb("cfe1ee")
BLUE, ROSE = srgb("b9d6ea"), srgb("ff9f94")
AMBER, CINNAMON = srgb("f0953c"), srgb("c8652f")
INK = (0.022, 0.012, 0.040)
NECK = (0.0, 0.335, 0.0)
# Middle of each eye, its white disc and the dark eye. Leonie painted them so.
EYES = ((-0.079, 0.447, 0.077, 0.053), (0.081, 0.437, 0.081, 0.057))


def body(p):
    d = egg(p, (0, 0.248, 0), (0.212, 0.232, 0.172)) - 0.005 * drift(p, 9, 3.0)
    return join(d, egg(p, (0, 0.215, 0.050), (0.175, 0.180, 0.142)), 0.05)


def head(p):
    d = egg(p, (0, 0.440, 0), (0.226, 0.178, 0.172)) - 0.005 * drift(p, 9, 5.0)
    for x, y, disc, _ in EYES:
        d = join(d, egg(p, (x * 1.05, y - 0.006, 0.088), (disc * 1.40, disc * 1.42, 0.086)), 0.03)
    return d


def white(p, n=None):
    """Chalk on the outside, fresh paint on the belly and around the eyes"""
    front = step(0.02, 0.12, p[:, 2])
    c = blend(np.repeat(CHALK[None], len(p), 0), SNOW, front)
    return blend(c, SHADE, 0.55 * step(0.14, 0.02, p[:, 1]))


def flecks(d, field, shape, count, seed, keep):
    """Short dabs of thick paint that stand off the outline"""
    rng = np.random.default_rng(seed)
    p = settle(field, scatter(rng, shape, count, keep), 0.0, 2)
    n = unit(slope(field, p))
    # Every dab points outwards and a little anywhere.
    up = unit(n + rng.normal(0, 0.45, (count, 3)).astype(F32))
    a = unit(np.cross(up, rng.normal(size=(count, 3)).astype(F32)))
    frames = np.stack([a, up, np.cross(a, up)], 1)
    long = rng.uniform(0.010, 0.027, count)
    size = np.stack([0.004 + 0.24 * long, long, 0.004 + 0.24 * long], 1)
    tint = np.stack([SNOW, CHALK, SNOW, CHALK * 0.94])[rng.integers(0, 4, count)]
    strew(d, egg_mesh((0, 0, 0), (1, 1, 1), 6, 4), mats["filz"], tint, p + n * 0.006, frames, size)


def owl():
    d = Ding("Eule")
    shape = d.sculpt(body, (vec(-0.27, -0.03, -0.24), vec(0.27, 0.53, 0.25)), 0.010, 5200, mats["fleece"], white)
    down = lambda p, n: np.stack([0.5 * p[:, 0], np.full(len(p), -1.0), 0 * p[:, 0]], 1)
    coat(d, body, shape, mats["flor"], white, 1500, 0.034, 0.010, 0.012, lambda p: step(0.44, 0.38, p[:, 1]), down, 81, root=0.92, mess=0.55)
    flecks(d, body, shape, 190, 82, lambda p: step(0.13, 0.05, p[:, 2]) * step(0.36, 0.30, p[:, 1]))
    # Little curved strokes on the belly, as in the picture
    for row in range(3):
        for i in range(4 - row % 2):
            x = (i - 1.5 + 0.5 * (row % 2)) * 0.054
            y = 0.272 - 0.047 * row
            a = np.linspace(-1, 1, 9)
            line = np.stack([x + 0.0155 * a, y + 0.013 * np.abs(a) ** 1.3, 0 * a], 1)
            thread(d, body, line, 0.0048, mats["filz"], BLUE if row != 1 else srgb("f3cf9a"), level=0.011, n=16)
    for s, _ in SIDES:
        x = s * 0.077
        d.sculpt(lambda p, x=x: chain(p, [(x, 0.075, 0.035), (x, 0.018, 0.050)], [0.020, 0.018], 0.01), (vec(x - 0.05, -0.02, -0.02), vec(x + 0.05, 0.12, 0.10)), 0.007, 260, mats["filz"], CINNAMON)
        for f in (-1, 0, 1):
            tip = (x + 0.040 * f, 0.004, 0.118 - 0.018 * abs(f))
            toe = lambda p, x=x, f=f, tip=tip: chain(p, [(x + 0.006 * f, 0.022, 0.048), (x + 0.028 * f, 0.021, 0.090 - 0.010 * abs(f)), tip], [0.014, 0.015, 0.011], 0.006)
            d.sculpt(toe, (vec(x - 0.08, -0.03, 0.01), vec(x + 0.08, 0.06, 0.16)), 0.006, 260, mats["filz"], AMBER if f == 0 else blend(AMBER[None], CINNAMON[None], np.array([0.35]))[0])
    d.done()

    d = Ding("Eulenkopf", NECK)
    shape = d.sculpt(head, (vec(-0.28, 0.20, -0.23), vec(0.28, 0.66, 0.24)), 0.009, 6500, mats["fleece"], white)

    def around(p):
        """The discs around the eyes stay smooth."""
        free = np.ones(len(p), F32)
        for x, y, disc, _ in EYES:
            near = np.hypot(p[:, 0] - x, p[:, 1] - y)
            free = np.minimum(free, np.where(p[:, 2] > 0.05, step(disc * 1.02, disc * 1.30, near), 1))
        return free * step(0.27, 0.31, p[:, 1])

    apart = lambda p, n: np.stack([1.1 * p[:, 0], 0.55 * (p[:, 1] - 0.44) + 0.02, -0.3 * np.ones(len(p))], 1)
    coat(d, head, shape, mats["flor"], white, 1500, 0.034, 0.012, 0.012, around, apart, 83, root=0.92, mess=0.6)
    flecks(d, head, shape, 260, 84, lambda p: step(0.11, 0.04, p[:, 2]) * step(0.30, 0.36, p[:, 1]))
    for x, y, disc, _ in EYES:
        bead(d, head, x, y, disc, mats["filz"], SNOW, 0.24, sink=0.55, n=30)
    for s, _ in SIDES:
        bead(d, head, s * 0.146, 0.372, 0.027, mats["filz"], ROSE, 0.30, sink=0.1, tall=0.62, level=0.004)
    beak(d)
    d.done()

    eyes = Ding("Eulenkopf.Augen", (0, 0.442, 0.16))
    for (x, y, disc, dark), look in zip(EYES, (0.006, -0.008)):
        eye(eyes, lambda p: head(p) - 0.004, x + look, y - 0.008, dark, mats, INK, tall=1.05)
    # The game counts from the origin of the head.
    eyes.done().location = to_blender(eyes.at - vec(*NECK)).tolist()

    for s, side in SIDES:
        wing(s, side)


def beak(d):
    """One piece of orange paper with a fold down the middle"""
    top = press(head, [[0, 0.402, 0]])[0]
    left, right = top + vec(-0.040, 0.002, -0.004), top + vec(0.041, -0.003, -0.004)
    ridge, tip = top + vec(0, 0.002, 0.050), top + vec(0.002, -0.078, 0.030)
    back = top + vec(0, -0.030, -0.010)
    for a, b, c, color in [
        (left, tip, ridge, CINNAMON * 1.12),
        (ridge, tip, right, AMBER),
        (left, ridge, right, AMBER * 1.08),
        (left, back, tip, CINNAMON * 0.8),
        (right, tip, back, CINNAMON * 0.8),
    ]:
        v = np.stack([a, b, c]).astype(F32)
        n = unit(np.cross(b - a, c - a))
        d.put((v, np.array([[0, 1, 2]]), np.repeat(n[None], 3, 0).astype(F32)), mats["filz"], color)


def wing(s, side):
    """Hangs from the shoulder. The game lifts it like an arm."""
    at = (s * 0.172, 0.342, -0.005)

    def feathers(p):
        d = egg(p, (s * 0.207, 0.255, -0.008), (0.044, 0.118, 0.094))
        for i, (y, z, long) in enumerate([(0.152, 0.040, 0.066), (0.132, -0.008, 0.074), (0.148, -0.058, 0.068)]):
            d = join(d, egg(p, (s * (0.222 + 0.004 * i), y, z), (0.030, long, 0.034)), 0.012)
        return d - 0.003 * drift(p, 11, 7.0 + s)

    def color(p, n=None):
        c = blend(np.repeat(SNOW[None], len(p), 0), BLUE, 0.9 * step(0.33, 0.09, p[:, 1]))
        return blend(c, SHADE, 0.6 * step(0.11, 0.07, p[:, 1]))

    d = Ding(f"Eule.Arm.{side}", at)
    lo, hi = sorted((s * 0.13, s * 0.29))
    shape = d.sculpt(feathers, (vec(lo, 0.03, -0.13), vec(hi, 0.40, 0.13)), 0.008, 1900, mats["fleece"], color)
    down = lambda p, n: np.stack([0 * p[:, 0], np.full(len(p), -1.0), 0 * p[:, 0]], 1)
    coat(d, feathers, shape, mats["flor"], color, 420, 0.030, 0.008, 0.011, None, down, 85 + s, root=0.92, mess=0.4)
    d.done()


def lids():
    """Two dabs of paint over the eyes on the wall. The middle of the sheet is the
    origin, the sizes match drawing() in art/zimmer/build.py."""
    d = Ding("Eulenlider")
    for x, y, _, dark in EYES:
        at = vec(x, y - 0.008 - 0.325, 0)
        v, t, n = egg_mesh((0, 0, 0), (dark * 1.12, dark * 1.12, 0.010), 24, 10)
        d.put(((v + at).astype(F32), t, n), mats["filz"], SNOW)
        a = np.linspace(-1, 1, 14)
        for i in range(13):
            p = vec(dark * 0.80 * (a[i] + a[i + 1]) / 2, -dark * 0.26 * (1 - (a[i] + a[i + 1]) ** 2 / 4), 0.010)
            v, t, n = egg_mesh((0, 0, 0), (0.0055, 0.0045, 0.004), 8, 6)
            d.put(((v + at + p).astype(F32), t, n), mats["glatt"], vec(*INK))
    d.done()


owl()
lids()
export(HERE.parents[1] / "assets/eule/Eule.glb", HERE / "Eule.blend")
