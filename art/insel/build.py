"""The floating island of the Heart Tree, in metres around portal::CENTER.
Rebuild with Blender -b --factory-startup --python art/insel/build.py

The walkable disc (radius 5.85) lies at y = 0, the trunk keeps to 1.04 m around
portal::TREE. Names of materials belong to src/world.rs.
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "welt")]
import krone
from werkzeug import (
    F32,
    Ding,
    around,
    axes,
    ball,
    blend,
    chain,
    crown,
    crystal,
    drift,
    egg,
    export,
    flecks,
    flower_shape,
    fresh,
    grass,
    join,
    leaf_shape,
    paint,
    rock,
    rod,
    spline,
    srgb,
    step,
    strew,
    tube,
    unit,
    vec,
)

fresh()
rng = np.random.default_rng(914)
mats = {
    name: paint(name, roughness=rough)
    for name, rough in [("fels", 0.9), ("wiese", 0.95), ("rinde", 0.95), ("halm", 0.7), ("blüte", 0.85), ("blatt", 0.6), ("zauber", 0.3), ("kristall", 0.1)]
}
TREE = vec(0, 0, -2.25)
BACK = vec(-3.45, 0, 2.65)
SIDES = (-1, 1)


def edge(p):
    a = np.arctan2(p[:, 2], p[:, 0])
    return 6.42 + 0.22 * np.sin(3 * a + 1) + 0.13 * np.sin(7 * a) + 0.06 * np.sin(17 * a + 2), a


# --- ground -------------------------------------------------------------------


def turf(p):
    size, a = edge(p)
    r = np.hypot(p[:, 0], p[:, 2])
    hang = 0.02 + 0.34 * step(size - 1.4, size - 0.2, r) * (0.5 + 0.5 * np.sin(23 * a + 2 * np.sin(5 * a))) ** 1.4
    high = np.where(p[:, 1] > -0.30, p[:, 1] + 0.28, -p[:, 1] - 0.30 - hang)
    d = np.hypot(np.maximum(r - size + 0.28, 0), np.maximum(high, 0)) - 0.28
    return (d + 0.014 + 0.014 * drift(p, 3.1, 1.0) + 0.05 * step(4.6, 6.4, r) * drift(p, 2.2, 4.0) * 0.5) * 0.85


HANG = [(0.0, 0.0, 4.9, 3.6)] + [(3.7 * np.cos(a), 3.7 * np.sin(a), d, 2.1) for a, d in zip(np.arange(7) * 2 * np.pi / 7 + 0.4, [2.7, 3.5, 2.4, 3.1, 2.2, 3.7, 2.9])]


def cliff(p):
    size, _ = edge(p)
    r = np.hypot(p[:, 0], p[:, 2])
    d = np.maximum(r - size + 0.42, np.maximum(p[:, 1] + 0.32, -1.15 - p[:, 1]))
    for x, z, deep, wide in HANG:
        d = join(d, rod(p, (x, -0.7, z), (x * 0.72, -deep, z * 0.72), wide, 0.16), 0.55)
    d = np.maximum(d, p[:, 1] + 0.32)
    return (d + rock(p, 0.62, 2.0, 0.46) - 0.10) * 0.72


ground = Ding("Inselboden")
TEAL, MINT, LILAC = srgb("4f9d86"), srgb("9ad6a4"), srgb("a98fd0")


def lawn(p):
    c = blend(np.repeat(TEAL[None], len(p), 0), MINT, flecks(p, 1.1, 2.0))
    c = blend(c, LILAC, 0.55 * step(0.25, 0.85, drift(p, 0.75, 7.0)))
    r = np.hypot(p[:, 0], p[:, 2])
    return blend(c, srgb("2f6f6a"), 0.55 * step(-0.10, -0.50, p[:, 1]) + 0.2 * step(5.2, 6.4, r))


BOX = (vec(-7.2, -0.95, -7.2), vec(7.2, 0.2, 7.2))
ground.sculpt(turf, BOX, 0.085, 26000, mats["wiese"], lambda v, n: lawn(v), around(turf, cliff), reach=0.3, strength=0.5)


def stone(v, n):
    high = np.clip((v[:, 1] + 4.8) / 4.6, 0, 1)
    c = blend(np.repeat(srgb("4a3f78")[None], len(v), 0), srgb("9c87bb"), high**0.8)
    c = blend(c, srgb("d9b9cf"), 0.45 * step(0.1, 0.8, n[:, 1]))
    c = blend(c, srgb("5f9f93"), 0.75 * step(0.15, 0.6, n[:, 1]) * step(-1.6, -0.5, v[:, 1]))
    return c * (0.88 + 0.24 * flecks(v, 1.7, 5.0))[:, None]


ground.sculpt(cliff, (vec(-7.2, -5.6, -7.2), vec(7.2, -0.2, 7.2)), 0.12, 30000, mats["fels"], stone, around(turf, cliff), reach=0.5, strength=0.75)

# Worn stepping stones lead from the landing to the tree.
STEPS = [vec(0.24 * np.sin(i * 2.7), 0.0, 3.7 - i * 0.73) for i in range(6)]


def path_field(p):
    d = np.full(len(p), 9.0, F32)
    for i, c in enumerate(STEPS):
        a = 0.5 * np.sin(i * 3.1)
        q = p - c
        q = np.stack([q[:, 0] * np.cos(a) + q[:, 2] * np.sin(a), q[:, 1], q[:, 2] * np.cos(a) - q[:, 0] * np.sin(a)], 1)
        t = np.arctan2(q[:, 2], q[:, 0])
        r = np.hypot(q[:, 0] / 1.45, q[:, 2]) * (1 + 0.06 * np.sin(5 * t + i) + 0.04 * np.sin(9 * t))
        d = np.minimum(d, np.hypot(np.maximum(r - 0.27, 0), np.maximum(np.abs(q[:, 1] + 0.02) - 0.012, 0)) - 0.034)
    return d + 0.006 * drift(p, 9, 2.0)


ground.sculpt(path_field, (vec(-0.9, -0.1, -0.5), vec(0.9, 0.1, 4.2)), 0.022, 5200, mats["fels"], lambda v, n: blend(np.repeat(srgb("e6d3e4")[None], len(v), 0), srgb("b7a0cf"), flecks(v, 2.6, 1.0)), around(path_field, turf), reach=0.08, strength=0.6)
ground.done()

# --- planting -----------------------------------------------------------------


def free(p, tree=1.25, pad=1.22):
    path = np.min([np.hypot((p[:, 0] - c[0]) / 1.35, p[:, 2] - c[2]) for c in STEPS], 0)
    return (path > 0.40) & (np.hypot(p[:, 0] - TREE[0], p[:, 2] - TREE[2]) > tree) & (np.hypot(p[:, 0] - BACK[0], p[:, 2] - BACK[2]) > pad)


def disc(count, inner=0.0, outer=6.15):
    r = np.sqrt(rng.uniform(inner**2, outer**2, count))
    a = rng.uniform(0, 2 * np.pi, count)
    p = np.stack([r * np.cos(a), np.zeros(count), r * np.sin(a)], 1).astype(F32)
    p[:, 1] = -0.012
    return p


green = Ding("Inselwiese")
p = disc(30000)
p = p[free(p)]
r = np.hypot(p[:, 0], p[:, 2])
high = (0.055 + 0.075 * rng.random(len(p))) * (1 + 1.5 * step(5.0, 6.1, r) + 0.7 * flecks(p, 1.6, 3.0))
grass(green, mats["halm"], p, high, lawn(p) * rng.uniform(0.92, 1.30, (len(p), 1)), rng, 0.0125, base=0.72, tipped=1.45)

# Drifts of flowers around the rim and at the roots
small = flower_shape(5, 0.45, 0.42, 2, across=(-1, 0, 1), bead=(6, 4))
star = flower_shape(6, 0.25, 0.30, 2, across=(-1, 0, 1), bead=(6, 4))
hearts = [vec(5.1 * np.cos(a), 0, 5.1 * np.sin(a)) for a in np.arange(13) * 2 * np.pi / 13 + 0.2]
hearts += [TREE + vec(1.7 * np.cos(a), 0, 1.7 * np.sin(a)) for a in (0.5, 1.1, 2.2, 2.8)]
spots = np.concatenate([c + rng.normal(0, 1, (26, 3)) * vec(0.42, 0, 0.36) for c in hearts]).astype(F32)
spots[:, 1] = 0
spots = spots[free(spots, 1.35) & (np.hypot(spots[:, 0], spots[:, 2]) < 6.1)]
stem = rng.uniform(0.10, 0.27, len(spots))
lean = unit(np.stack([rng.normal(0, 0.28, len(spots)), np.ones(len(spots)), rng.normal(0.12, 0.28, len(spots))], 1))
heads = spots + lean * stem[:, None]
tones = np.stack([srgb(c) for c in ("ffb7d3", "fff1f4", "c4a4ff", "ff86b6", "9fd8ff")])
kind = rng.integers(0, 5, len(spots))
for pick, (shape, shade_, mask) in ((kind % 2 == 0, small), (kind % 2 == 1, star)):
    strew(green, shape, mats["blüte"], tones[kind[pick]], heads[pick], axes(lean[pick], rng.uniform(0, 6, pick.sum())), rng.uniform(0.055, 0.105, pick.sum()), shade_, mask, loose=np.clip(stem[pick] * 3, 0.2, 0.8))
for a, b in zip(spots, heads):
    v, t, n = tube(np.stack([a, a * 0.5 + b * 0.5 + vec(0.012, 0, 0.01), b]).astype(F32), 0.0045, 4)
    green.put((v, t, n), mats["halm"], srgb("4f9a72"), loose=np.clip((v[:, 1]) * 3, 0, 0.8))
leaf, leaf_shade, leaf_tip = leaf_shape(0.22, 0.25, 0.35, 3)
many = np.repeat(np.arange(len(spots)), 3)
go = unit(np.stack([rng.normal(0, 1, len(many)), rng.uniform(0.7, 1.5, len(many)), rng.normal(0, 1, len(many))], 1))
strew(green, leaf, mats["blatt"], srgb("5fb183") * rng.uniform(0.8, 1.2, (len(many), 1)), spots[many], axes(go, 0 * go[:, 0]), rng.uniform(0.09, 0.17, len(many)), leaf_shade, loose=0.05, tip=leaf_tip)

# Bells of light and glowing mushrooms between them
for i, a in enumerate(np.arange(22) * 2 * np.pi / 22 + 0.1):
    far = 5.55 + 0.35 * np.sin(i * 2.3)
    foot = vec(far * np.cos(a), 0, far * np.sin(a))
    if not free(foot[None], 1.6, 1.4)[0]:
        continue
    tall = 0.28 + 0.16 * rng.random()
    bow = vec(rng.normal(0, 0.05), 0, 0.09)
    line = spline([foot, foot + vec(0, tall * 0.7, 0), foot + vec(0, tall, 0) + bow * 0.6, foot + vec(0, tall * 0.88, 0) + bow * 1.4], 12)
    v, t, n = tube(line, np.linspace(0.010, 0.004, 12), 5)
    green.put((v, t, n), mats["halm"], srgb("4c8f86"), loose=np.clip(v[:, 1] * 1.6, 0, 0.6))
    hue = [srgb("8df2ff"), srgb("ffa8dd"), srgb("ffe29a")][i % 3]
    u = np.linspace(0, 1, 7)
    turn = np.arange(13) * 2 * np.pi / 12
    wide = 0.055 * np.interp(u, [0, 0.25, 0.7, 1], [0.25, 0.85, 0.95, 1.45])
    grid = line[-1] + np.stack([wide[:, None] * np.cos(turn), np.repeat(-0.105 * u[:, None], 13, 1) - 0.012 * (u[:, None] ** 4) * np.cos(turn * 6), wide[:, None] * np.sin(turn)], -1)
    from werkzeug import sheet

    v, t, n = sheet(grid.astype(F32))
    if (n * (v - line[-1])).sum() < 0:
        t, n = t[:, ::-1], -n
    green.put((v, t, n), mats["zauber"], hue[None] * np.repeat(0.55 + 0.75 * u, 13)[:, None], loose=0.5)
for i, (x, z) in enumerate([(4.4, -2.2), (4.75, -1.75), (-4.7, -1.0), (-4.35, -1.5), (3.9, 3.4), (-1.75, -3.3), (2.1, -3.0)]):
    s = 0.8 + 0.5 * rng.random()
    c = vec(x, 0, z)
    cap = lambda p: np.maximum(egg(p, c + vec(0, 0.20 * s, 0), (0.15 * s, 0.12 * s, 0.15 * s)), c[1] + 0.185 * s - p[:, 1])
    foot = lambda p: rod(p, c, c + vec(0.02, 0.2 * s, 0), 0.045 * s, 0.030 * s)
    lo, hi = c - vec(0.25, 0.05, 0.25), c + vec(0.25, 0.45, 0.25)
    green.sculpt(cap, (lo, hi), 0.018, 700, mats["zauber"], lambda v, n: blend(np.repeat(srgb("ff7fc4")[None], len(v), 0), srgb("ffd9ef"), step(0.25 * s, 0.32 * s, v[:, 1])), around(cap, foot))
    green.sculpt(foot, (lo, hi), 0.018, 260, mats["fels"], srgb("fbe8f2"), around(cap, foot))
green.done()

stones = Ding("Inselkristalle")
for i, (a, far, base) in enumerate([(0.35, 5.9, -0.05), (1.02, 6.0, -0.1), (2.35, 5.9, -0.05), (3.35, 6.0, -0.1), (3.95, 5.95, -0.05), (5.25, 5.9, -0.05), (5.75, 6.0, -0.1)] + [(b, 4.2, -2.4) for b in (0.2, 1.3, 2.4, 3.4, 4.6, 5.6)]):
    foot = vec(far * np.cos(a), base, far * np.sin(a))
    below = base < -1
    hue = [srgb("a58bff"), srgb("7fdcff"), srgb("ff9fdc")][i % 3]
    for j in range(5):
        out = vec(np.cos(a + j * 2.4), 0, np.sin(a + j * 2.4))
        tall = (0.62 if j == 0 else 0.28 + 0.18 * rng.random()) * (1.6 if below else 1)
        up = vec(0, -1 if below else 1, 0)
        start = foot + out * (0 if j == 0 else 0.13) * (2 if below else 1)
        crystal(stones, mats["kristall"], start - up * 0.06, start + unit(up + out * (0.12 if j == 0 else 0.55) + vec(np.cos(a), 0, np.sin(a)) * 0.2) * tall, tall * 0.17, hue * (0.8 + 0.3 * rng.random()), seed=i * 9 + j)
stones.done()

# --- the Heart Tree -----------------------------------------------------------

BRANCHES = [
    ((1.38, 2.89), (2.62, 3.01), (3.38, 3.82)),
    ((2.54, 3.01), (3.05, 2.81), (3.72, 3.02)),
    ((1.42, 3.67), (2.10, 4.27), (2.06, 5.01)),
    ((2.11, 4.28), (2.62, 4.42), (2.96, 4.80)),
    ((0.67, 4.20), (1.04, 4.76), (0.76, 5.35)),
    ((0.99, 4.68), (1.44, 4.95), (1.56, 5.48)),
    ((2.58, 3.02), (2.67, 3.50), (2.48, 3.86)),
]
limbs = []
for i in range(9):
    a = 2 * np.pi * i / 9 + 0.25
    d = vec(np.cos(a), 0, np.sin(a))
    s = vec(-np.sin(a), 0, np.cos(a)) * (0.16 if i % 2 else -0.18)
    far = 1.75 + 0.45 * np.sin(i * 2.1)
    line = spline([vec(0, 1.05, 0) + d * 0.18, d * 0.55 + vec(0, 0.42, 0), d * 1.05 + vec(0, 0.14, 0) + s, d * far + vec(0, -0.07, 0) + s * 1.6], 12)
    limbs.append((line, np.interp(np.linspace(0, 1, 12), [0, 0.35, 0.7, 1], [0.36, 0.30, 0.17, 0.05])))
trunk = spline([(0, -0.35, 0), (0.06, 0.45, 0.02), (-0.06, 1.05, 0.0), (0, 1.62, 0)], 14)
limbs.append((trunk, np.interp(np.linspace(0, 1, 14), [0, 0.35, 0.75, 1], [0.88, 0.66, 0.55, 0.56])))
TIPS = []
for s in SIDES:
    bough = spline([(0.10 * s, 1.25, 0), (0.62 * s, 1.95, 0.03), (1.22 * s, 2.62, 0.02), (1.53 * s, 3.36, 0), (1.32 * s, 4.02, 0.02), (0.72 * s, 4.28, 0.05), (0.18 * s, 3.92, 0.04), (0.0, 3.66, 0)], 34)
    limbs.append((bough, np.interp(np.linspace(0, 1, 34), [0, 0.25, 0.55, 0.85, 1], [0.47, 0.35, 0.25, 0.155, 0.10])))
    for i, (base, mid, tip) in enumerate(BRANCHES):
        depth = 0.35 * np.sin(i * 2.1 + s)
        line = spline([(base[0] * s, base[1], 0), ((base[0] + mid[0]) / 2 * s, (base[1] + mid[1]) / 2 + 0.09, depth * 0.5), (mid[0] * s, mid[1], depth), (tip[0] * s, tip[1], depth * 1.47)], 16)
        wide = 0.165 if i % 2 == 0 else 0.115
        limbs.append((line, np.linspace(wide, 0.030, 16)))
        TIPS.append((tip[0] * s, tip[1], depth * 1.47))
        # Two twigs leave every branch on alternating sides.
        for k, at in enumerate((7, 11)):
            go = unit(line[at] - line[at - 2])
            out = unit(np.cross(go, vec(0.2, 0.1, 1)) * (1 if k == 0 else -1) + go * 0.9 + vec(0, 0.35, 0.55 * (-1) ** (i + k)))
            twig = spline([line[at], line[at] + out * 0.22 + vec(0, 0.02, 0), line[at] + out * 0.46 + vec(0, 0.10, 0)], 8)
            limbs.append((twig, np.linspace(0.050, 0.014, 8)))


def wood_raw(p):
    d = None
    for line, radii in limbs:
        lo, hi = line.min(0) - 0.8, line.max(0) + 0.8
        near = np.all((p > lo) & (p < hi), 1)
        e = np.full(len(p), 0.6, F32)
        if near.any():
            e[near] = chain(p[near], line, radii, 0.02)
        d = e if d is None else join(d, e, 0.16 if radii.max() > 0.2 else 0.05)
    return d


def wood(p):
    a = np.arctan2(p[:, 2], p[:, 0]) + p[:, 1] * 0.75
    low = step(2.2, 1.0, p[:, 1])
    ridge = np.sin(a * 8 + 1.8 * drift(p, 2.6, 2.0)) * 0.030 * low
    knots = 0.020 * drift(p, 7.0, 3.0) + 0.012 * drift(p, 16.0, 8.0)
    slim = step(0.0, 1.0, np.hypot(p[:, 0], p[:, 1] - 2.6) / 3.2)
    return (wood_raw(p) + ridge + knots * (1 - 0.65 * slim)) * 0.85


def bark(v, n):
    c = blend(np.repeat(srgb("7c5068")[None], len(v), 0), srgb("c08d8f"), flecks(v, 3.2, 2.0) * 0.6)
    c = blend(c, srgb("e0aca6"), 0.35 * step(0.2, 0.9, n[:, 1]) * step(1.2, 2.4, v[:, 1]))
    moss = step(0.30, 0.75, n[:, 1] + 0.25 * drift(v, 5, 1.0)) * step(1.5, 0.3, v[:, 1])
    return blend(c, srgb("6fb596"), 0.85 * moss)


tree = Ding("Inselherzbaum", TREE)
shape = tree.sculpt(wood, (vec(-4.0, -0.2, -2.2), vec(4.0, 5.75, 2.2)), 0.034, 52000, mats["rinde"], bark, reach=0.22, strength=0.8)
for part in tree.parts:
    part[0][:] += np.array([TREE[0], -TREE[2], TREE[1]], F32)
tree.done()

print("tips", TIPS)

# --- around the island ----------------------------------------------------------


def islet(name, radius, seed):
    d = Ding(name)

    def top(p):
        a = np.arctan2(p[:, 2], p[:, 0])
        size = radius * (1 + 0.07 * np.sin(3 * a + seed) + 0.04 * np.sin(7 * a))
        r = np.hypot(p[:, 0], p[:, 2])
        hump = 0.16 * radius * np.maximum(1 - (r / size) ** 2, 0)
        return (np.hypot(np.maximum(r - size + 0.14, 0), np.maximum(np.abs(p[:, 1] + 0.12 - hump * 0.5) - hump * 0.5, 0)) - 0.14) * 0.8

    def under(p):
        d = rod(p, (0, -0.42, 0), (0.15 * radius, -1.55 * radius, 0.1), radius * 0.66, 0.05)
        for k in range(4):
            a = k * 1.7 + seed
            d = join(d, rod(p, (np.cos(a) * radius * 0.5, -0.35, np.sin(a) * radius * 0.5), (np.cos(a) * radius * 0.36, -(0.8 + 0.25 * np.sin(a * 3)) * radius, np.sin(a) * radius * 0.36), radius * 0.36, 0.05), 0.2)
        return (np.maximum(d, p[:, 1] + 0.14) + rock(p, 1.1, seed, 0.20)) * 0.75

    box = (vec(-radius - 0.4, -1.75 * radius, -radius - 0.4), vec(radius + 0.4, radius * 0.4 + 0.2, radius + 0.4))
    d.sculpt(top, box, 0.055, 4200, mats["wiese"], lambda v, n: lawn(v * 1.4 + seed), around(top, under), reach=0.2, strength=0.5)
    d.sculpt(under, box, 0.065, 5200, mats["fels"], lambda v, n: blend(blend(np.repeat(srgb("52468a")[None], len(v), 0), srgb("a48fc4"), np.clip(1 + v[:, 1] / (1.5 * radius), 0, 1)), srgb("dcbdd4"), 0.4 * step(0.1, 0.8, n[:, 1])), around(top, under), reach=0.3)
    count = int(1500 * radius)
    a, r = rng.uniform(0, 2 * np.pi, count), radius * 0.95 * np.sqrt(rng.random(count))
    q = np.stack([r * np.cos(a), 0.16 * radius * (1 - (r / radius) ** 2), r * np.sin(a)], 1).astype(F32)
    grass(d, mats["halm"], q, rng.uniform(0.08, 0.2, count), lawn(q * 1.4 + seed) * rng.uniform(0.95, 1.3, (count, 1)), rng, 0.016, base=0.72, tipped=1.4)
    return d


def tree_on(d, at, high, tints, seed, blossoms=None):
    at = vec(*at)
    line = spline([at - vec(0, 0.1, 0), at + vec(0.05, high * 0.3, 0), at + vec(-0.04, high * 0.62, 0.03)], 12)
    d.put(tube(line, np.linspace(0.12, 0.06, 12) * high, 9), mats["rinde"], srgb("8e6076"))
    cs = at + np.array([(0, 0.86, 0), (0.24, 0.74, 0.08), (-0.25, 0.70, 0.05), (0.02, 0.70, -0.22), (0.04, 0.72, 0.24)], F32) * high
    rs = np.array([(0.30, 0.26, 0.30), (0.24, 0.20, 0.24), (0.24, 0.21, 0.24), (0.24, 0.2, 0.24), (0.22, 0.18, 0.22)], F32) * high
    body = lambda p: np.min([egg(p, c, r * 0.80) for c, r in zip(cs, rs)], 0)
    d.sculpt(body, (at + vec(-0.7, 0.3, -0.7) * high, at + vec(0.7, 1.25, 0.7) * high), 0.05 * high, 700, mats["blatt"], tints[0] * 0.55)
    crown(d, mats["blatt"], cs, rs, 900, tints, rng, 0.115 * high)


a = islet("Nebeninsel1", 1.75, 1.0)
house = lambda p: join(egg(p, (0.1, 0.55, 0), (0.40, 0.50, 0.40)), rod(p, (0.1, 0.1, 0), (0.1, 0.3, 0), 0.42, 0.40), 0.1)
a.sculpt(house, (vec(-0.5, 0.05, -0.6), vec(0.7, 1.2, 0.6)), 0.035, 1800, mats["fels"], srgb("fbe6e2"), size=0.2)
hat = lambda p: np.maximum(egg(p, (0.1, 0.92, 0), (0.86, 0.52, 0.86)), 0.86 - p[:, 1] - 0.10 * np.cos(np.hypot(p[:, 0] - 0.1, p[:, 2]) * 4))
spots_ = rng.normal(size=(9, 3)) * vec(1, 0, 1) + vec(0, 0.9, 0)
spots_ = vec(0.1, 0.92, 0) + unit(spots_) * vec(0.86, 0.52, 0.86)
a.sculpt(hat, (vec(-0.9, 0.7, -1.0), vec(1.1, 1.55, 1.0)), 0.04, 3600, mats["blüte"], lambda v, n: blend(np.repeat(srgb("ef5f95")[None], len(v), 0), srgb("fff0ea"), step(0.17, 0.13, np.min([np.linalg.norm(v - c, axis=1) for c in spots_], 0))), around(hat, house), reach=0.2)
for x, y, z, s in [(0.02, 0.62, 0.385, 0.10), (0.36, 0.66, 0.29, 0.075)]:
    glow = lambda p: egg(p, (x, y, z), (s, s, 0.05))
    a.sculpt(glow, (vec(x - 0.2, y - 0.2, z - 0.15), vec(x + 0.2, y + 0.2, z + 0.15)), 0.015, 400, mats["zauber"], srgb("ffd37a"))
door = lambda p: egg(p, (-0.06, 0.30, 0.40), (0.13, 0.24, 0.05))
a.sculpt(door, (vec(-0.3, 0.0, 0.2), vec(0.2, 0.6, 0.55)), 0.015, 500, mats["rinde"], srgb("a4604e"))
tree_on(a, (-1.0, 0.12, -0.35), 1.25, [srgb("f59ac2"), srgb("ffc4da"), srgb("d77ab6")], 1)
a.done()
b = islet("Nebeninsel2", 1.45, 2.4)
tree_on(b, (-0.35, 0.2, -0.1), 1.9, [srgb("9f8bf0"), srgb("c9b5ff"), srgb("7f74d8")], 2)
tree_on(b, (0.62, 0.14, 0.25), 1.15, [srgb("76cfc7"), srgb("a9ecd8"), srgb("57b0b0")], 3)
b.done()
c = islet("Nebeninsel3", 1.25, 4.1)
for j in range(9):
    out = vec(np.cos(j * 2.4), 0, np.sin(j * 2.4))
    tall = 1.35 if j == 0 else 0.45 + 0.4 * rng.random()
    foot = vec(0, 0.12, 0) + out * (0 if j == 0 else 0.34)
    crystal(c, mats["kristall"], foot, foot + unit(vec(0, 1, 0) + out * (0.1 if j == 0 else 0.45)) * tall, tall * 0.15, [srgb("8fe4ff"), srgb("b79bff"), srgb("ff9fdc")][j % 3], seed=70 + j)
c.done()

for i, (heads, seed) in enumerate([([(0, 0, 0, 1.0), (1.1, -0.12, 0.1, 0.78), (-1.15, -0.10, 0, 0.82), (0.55, 0.42, -0.1, 0.72), (-0.50, 0.40, 0.05, 0.68), (1.95, -0.32, 0, 0.5), (-2.0, -0.30, 0.1, 0.52)], 1.0), ([(0, 0, 0, 0.85), (0.95, -0.05, 0.15, 0.95), (-0.95, -0.18, 0, 0.62), (0.45, 0.45, 0, 0.6), (1.9, -0.25, 0.1, 0.55)], 5.0)]):
    puff = Ding(f"Wolke{i + 1}")

    def cloud(p, heads=heads, seed=seed):
        d = None
        for x, y, z, r_ in heads:
            e = egg(p, (x, y, z), (r_, r_ * 0.78, r_ * 0.80))
            d = e if d is None else join(d, e, 0.12)
        d = join(d, egg(p, (0, -0.42, 0), (2.0, 0.24, 0.72)), 0.3)
        lumps = np.abs(drift(p, 3.6, seed)) * 0.13 + np.abs(drift(p, 7.9, seed + 2)) * 0.06
        return (d - lumps * step(-0.55, 0.1, p[:, 1])) * 0.8

    puff.sculpt(cloud, (vec(-2.9, -1.0, -1.4), vec(2.9, 1.5, 1.4)), 0.075, 5200, paint("wolke") if i == 0 else mats["wolke"], lambda v, n: blend(np.repeat(srgb("cdb2ea")[None], len(v), 0), srgb("fff4f6"), step(-0.5, 0.7, v[:, 1] + 0.35 * n[:, 1])), reach=0.35, strength=0.5)
    import bpy

    mats["wolke"] = bpy.data.materials["wolke"]
    puff.done()

# --- blossoms that open with the wave ---------------------------------------------

tiny = flower_shape(5, 0.50, 0.46, 2, across=(-1, 0, 1), bead=(5, 3))
for i, tones in enumerate([("ffb3cc", "ffd6e2", "ff8fb8"), ("f25f97", "ff93b8", "ffc0d3"), ("b79cff", "dccbff", "9a80ee")]):
    d = Ding(f"Herzblüte{i + 1}")
    tones = [srgb(c) for c in tones]
    cs = np.array([(0, 0.02, 0), (0.34, -0.05, 0.10), (-0.33, -0.02, 0.06), (0.05, 0.27, -0.03), (0.02, -0.22, 0.16)], F32)
    rs = np.array([(0.36, 0.32, 0.34), (0.27, 0.25, 0.26), (0.28, 0.25, 0.26), (0.27, 0.22, 0.25), (0.25, 0.2, 0.22)], F32)
    body = lambda p: np.min([egg(p, c, r_ * 0.80) for c, r_ in zip(cs, rs)], 0)
    d.sculpt(body, (vec(-0.8, -0.6, -0.5), vec(0.8, 0.7, 0.6)), 0.04, 500, mats["blüte"], tones[2] * 0.62)
    v, shade_, mask = tiny
    n = 175
    pick = rng.integers(0, 5, n)
    out = unit(rng.normal(size=(n, 3)) + vec(0, 0.15, 0.45))
    q = cs[pick] + out * rs[pick]
    keep = np.min(np.linalg.norm((q[:, None] - cs[None]) / rs[None], axis=-1) + 9 * (np.arange(5)[None] == pick[:, None]), 1) > 0.86
    q, out, pick = q[keep], out[keep], pick[keep]
    tone_ = np.stack(tones)[rng.integers(0, 3, len(q))] * (0.84 + 0.22 * step(-0.5, 0.5, q[:, 1:2]) + 0.1 * rng.random((len(q), 1)))
    strew(d, v, mats["blüte"], tone_, q, axes(unit(out + rng.normal(0, 0.22, out.shape)), rng.uniform(0, 6, len(q))), rng.uniform(0.105, 0.165, len(q)), shade_, mask, loose=0.6, soft=out, softness=0.45)
    crown(d, mats["blatt"], cs, rs * 1.05, 70, [srgb("8fd6a0"), srgb("6fbf95")], rng, 0.17)
    d.done()

# The trunk stands around its own foot there.
krone.build(mats, wood)
export(HERE.parents[1] / "assets/insel/Herzinsel.glb", HERE / "Herzinsel.blend", uv=False)
