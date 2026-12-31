"""The apple garden, in metres relative to garden::ORIGIN: x right, y up, z to the gate.
Rebuild with Blender -b --factory-startup --python art/garten/build.py

The playable meadow is flat (|x| < 10, -6.6 < z < 8). Hills, trees and the mill
around it only frame the picture. Things that move live in art/requisiten.
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "welt"))
from werkzeug import (
    F32,
    Ding,
    around,
    axes,
    ball,
    blend,
    box,
    chain,
    copies,
    crown,
    drift,
    egg,
    egg_mesh,
    export,
    flecks,
    flower_shape,
    fresh,
    grass,
    heart_field,
    join,
    leaf_shape,
    paint,
    rock,
    rod,
    settle,
    sheet,
    slope,
    spline,
    srgb,
    step,
    strew,
    tube,
    turned,
    unit,
    vec,
)

fresh()
rng = np.random.default_rng(4792)
KINDS = {"wiese": 0.95, "fels": 0.9, "rinde": 0.95, "halm": 0.7, "blatt": 0.6, "blüte": 0.85, "filz": 0.95, "holz": 0.6, "quer": 0.6, "putz": 0.9, "lack": 0.25, "glasur": 0.2, "wasser": 0.08, "zauber": 0.3}
mats = {name: paint(name, roughness=rough) for name, rough in KINDS.items()}
SIDES = (-1, 1)
WHITE, GOLD, PINK, ROSE = srgb("fff5e6"), srgb("ffc445"), srgb("f0588c"), srgb("ffa9c6")
GREENS = [srgb(c) for c in ("2f8a55", "4aa354", "74b84c", "8dc653", "57a86a")]
sys.path.insert(0, str(HERE.parent / "spatial"))
import locations
layout = locations.load("garden")["dimensions"]
TREE, POND, SHED = (vec(*layout[k]) for k in ("TREE", "POND", "SHED"))
# Local coordinates of the bedroom heart door and the house facade.
GATE_X, HOUSE = layout["GATE"][0], locations.load("home")["dimensions"]["FRONT"] - layout["Z"]
# Outer walls of the flat and the bedroom: west, east, front and back
PLOT = (-9.5, 14.35, HOUSE, 20.2)
WING = (-9.5, -0.9, HOUSE, 29.8)
# What was built on later: the parents' room behind the hall, and the end of the
# entrance hall with the guest toilet
CHAMBERS = [(-0.9, 7.35, 20.2, 25.75), (-9.6, -2.5, 29.6, 31.8)]
CAPS = [(x,z) for x,_,z in layout["CAPS"]]
# The playground of art/spielplatz lies on the same level behind the rose arch.
PLAY = (10.0, 22.9, -5.9, 7.3)
leaf, leaf_shade, leaf_tip = leaf_shape(0.30, 0.25, 0.30, 3)


def outside(x, z):
    """Metres beyond the flat meadow and the lawn around the house"""
    meadow_ = np.hypot(np.maximum(np.abs(x) - 10.4, 0), np.maximum(np.maximum(z - 8.8, -6.9 - z), 0))
    lawn = np.hypot(np.maximum(np.abs(x - 2.4) - 15.4, 0), np.maximum(np.maximum(z - 33.5, 8.0 - z), 0))
    play = np.hypot(np.maximum(np.maximum(PLAY[0] - x, x - PLAY[1]), 0), np.maximum(np.maximum(PLAY[2] - z, z - PLAY[3]), 0))
    return np.minimum(np.minimum(meadow_, lawn), play)


def beside(x, z, rooms=(PLOT, WING)):
    """Metres to the walls of the house, negative below its floors"""
    near = []
    for x0, x1, z0, z1 in rooms:
        a, b = np.maximum(x0 - x, x - x1), np.maximum(z0 - z, z - z1)
        near.append(np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0))
    return np.min(near, 0)


def clear_chambers(ding):
    """Nothing grows where rooms were built on. Taking away what is there keeps every
    other blade and bush of the garden in its place."""
    for k, (v, t, n, name, color, weights, uv) in enumerate(ding.parts):
        c = v[t].mean(1)  # Blender: z of the game is −y
        inside = beside(c[:, 0], -c[:, 1], CHAMBERS) < 0.15
        if inside.any():
            used, t = np.unique(t[~inside], return_inverse=True)
            ding.parts[k] = (v[used], t.reshape(-1, 3), n[used], name, color[used], weights, uv[~inside])


def high(x, z):
    out = outside(x, z)
    rolling = 1.0 + 0.55 * np.sin(x * 0.21 + 1.2) * np.cos(z * 0.17) + 0.45 * np.sin(x * 0.33 + z * 0.29)
    far = 4.6 + 2.1 * np.sin(x * 0.115 + 0.7) * np.cos(z * 0.10 + 0.4) + 1.1 * np.sin(x * 0.19 - z * 0.16)
    return 0.62 * step(0.2, 8.5, out) * rolling + far * step(9.0, 30.0, out) + 5.5 * step(30.0, 58.0, out)


def path_x(z):
    """The trail behind the tree climbs to the mill."""
    return -3.0 + 0.36 * (z + 7) + 2.6 * np.sin(z * 0.17 + 0.6)


STONES = [(0.15 * np.cos(i * 2.0), 4.76 - 0.94 * i) for i in range(8)]
HIDDEN = [(-8.37 + 0.14 * (i % 2), 2.77 - i * 0.63) for i in range(9)]


STEPS = [(8.75, -0.35), (9.60, -0.66), (10.45, -0.92), (11.32, -0.95), (12.15, -0.70), (12.98, -0.42), (13.85, -0.36), (14.75, -0.30), (15.60, 0.10), (16.25, 0.80), (16.75, 1.62)]


def toys(x, z):
    """Negative where the wood chips, the sandbox and the fence of the playground lie"""
    chips = [((14.1, 2.2), (2.45, 2.15)), ((14.4, -3.0), (3.4, 1.30)), ((17.3, -1.9), (2.5, 1.85)), ((20.0, -3.35), (2.05, 1.25))]
    d = np.min([np.hypot((x - c[0]) / r[0], (z - c[1]) / r[1]) - 1.04 for c, r in chips], 0)
    d = np.minimum(d, np.maximum(np.abs(x - 18.9) - 2.28, np.abs(z - 4.0) - 1.73))
    d = np.minimum(d, np.min([np.hypot(x - a, z - b) for a, b in STEPS], 0) - 0.40)
    return np.minimum(d, np.maximum(np.abs(x - 20.3) - 0.80, np.abs(z - 2.18) - 0.20))


def meadow(p):
    x, z = p[:, 0], p[:, 2]
    c = blend(np.repeat(srgb("4c9a4f")[None], len(p), 0), srgb("a9d75c"), flecks(p * vec(1, 0, 1), 0.62, 2.0))
    c = blend(c, srgb("d5dd6c"), 0.40 * step(0.1, 0.9, drift(p * vec(1, 0, 1), 0.38, 6.0)))
    c = blend(c, srgb("3f8f62"), 0.55 * np.exp(-0.24 * (x**2 + (z + 4.3) ** 2)))
    c = blend(c, srgb("5fa46a"), 0.5 * step(8, 26, outside(x, z)))
    return c


def worn(p):
    """Bare earth under paths and paws"""
    x, z = p[:, 0], p[:, 2]
    w = 0.85 * step(0.95, 0.35, np.abs(x) + 0.12 * drift(p, 1.9, 2)) * step(-2.9, -1.8, z) * step(6.6, 5.4, z)
    w = np.maximum(w, 0.7 * step(0.55, 0.2, np.abs(x + 8.3)) * step(3.2, 2.4, z) * step(-3.4, -2.6, z))
    w = np.maximum(w, 0.9 * step(1.05, 0.55, np.abs(x - path_x(z)) + 0.15 * drift(p, 1.1, 4)) * step(-7.4, -8.6, z))
    return np.clip(w, 0, 1)


ground = Ding("Moos")
u = np.linspace(-1, 1, 221)
spread = lambda s: np.sign(s) * np.where(np.abs(s) < 0.62, np.abs(s) / 0.62 * 13.0, 13.0 + 21 * (np.abs(s) - 0.62) + 268 * (np.abs(s) - 0.62) ** 2 + 0 * s)
depth = spread(u) - 1.0
depth = np.sort(np.concatenate([depth[np.abs(depth - HOUSE) > 0.12], [HOUSE - 0.06, HOUSE + 0.12]]))
across = spread(u)
across = np.sort(np.concatenate([across[(across < 12.9) | (across > 24.2)], np.arange(13.0, 24.2, 0.24)]))
x, z = np.meshgrid(across, depth, indexing="ij")
v = np.stack([x, high(x, z), z], -1).astype(F32)
flat = outside(x, z) < 0.05
v[..., 1] += np.where(flat, -0.008, 0.10 * drift(v.reshape(-1, 3), 0.9, 3.0).reshape(x.shape) * step(0.5, 6, outside(x, z)))
# The bed of the pond
dip = np.hypot((x - POND[0]) / 2.36, (z - POND[2]) / 1.88)
v[..., 1] -= 0.10 * step(1.0, 0.75, dip)
# The floors of the house lie on top.
wall_ = np.minimum(beside(x, z), beside(x, z, CHAMBERS))
v[..., 1] -= 0.16 * np.where(z < 20, step(0.0, -0.12, wall_), step(1.6, 0.0, wall_))
v, t, n = sheet(v)
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
c = blend(meadow(v) * 0.80, srgb("c99a66"), worn(v))
# Contact shade where things stand on the meadow
shade_ = np.ones(len(v), F32)
for sx, sz, r, k in [(0, -4.3, 2.6, 0.45), (*CAPS[0], 1.15, 0.45), (*CAPS[1], 1.15, 0.45), (*CAPS[2], 1.15, 0.45), (-7.3, -4.9, 2.4, 0.4)]:
    shade_ *= 1 - k * step(r, r * 0.45, np.hypot(v[:, 0] - sx, v[:, 2] - sz))
shade_ *= 1 - 0.42 * step(1.1, 0.0, beside(v[:, 0], v[:, 2], (PLOT, WING, *CHAMBERS)))
ground.put((v, t, n), mats["wiese"], c * shade_[:, None], size=0.4)
ground.done()

# --- paths and terrace --------------------------------------------------------


def slabs(spots, wide, deep, seed):
    def field(p):
        d = np.full(len(p), 9.0, F32)
        for i, (cx, cz) in enumerate(spots):
            near = np.hypot(p[:, 0] - cx, p[:, 2] - cz) < 1.4
            if not near.any():
                continue
            a = 0.35 * np.sin(i * 3.1 + seed)
            q = p[near] - vec(cx, 0, cz)
            qx, qz = q[:, 0] * np.cos(a) + q[:, 2] * np.sin(a), q[:, 2] * np.cos(a) - q[:, 0] * np.sin(a)
            t_ = np.arctan2(qz / deep, qx / wide)
            r = np.hypot(qx / wide, qz / deep) * (1 + 0.05 * np.sin(5 * t_ + i) + 0.035 * np.sin(9 * t_ + seed))
            e = np.hypot(np.maximum((r - 1) * deep + 0.035, 0), np.maximum(np.abs(q[:, 1] + 0.02) - 0.022, 0)) - 0.035
            d[near] = np.minimum(d[near], e)
        return d + 0.005 * drift(p, 9, 2.0)

    return field


way = Ding("Gartenpfad")
sand = lambda v, n: blend(np.repeat(srgb("e9c19c")[None], len(v), 0), srgb("d9a78e"), flecks(v, 1.1, 3.0)) * (0.9 + 0.2 * flecks(v, 5, 8.0))[:, None]
f = slabs(STONES, 0.70, 0.37, 1.0)
way.sculpt(f, (vec(-1.1, -0.1, -2.4), vec(1.2, 0.09, 5.4)), 0.026, 9000, mats["fels"], sand, reach=0.06)
f2 = slabs(HIDDEN, 0.29, 0.22, 4.0)
way.sculpt(f2, (vec(-8.9, -0.1, -2.7), vec(-7.8, 0.09, 3.2)), 0.022, 3600, mats["fels"], sand, reach=0.06)
for i in range(7):
    cz = 5.3 + 0.36 * i
    f = lambda p: box(p, (GATE_X, 0.0, cz), (2.25 - 0.02 * (i % 2), 0.034, 0.168), 0.014) + 0.004 * drift(p, 7, i)
    way.sculpt(f, (vec(GATE_X - 2.35, -0.06, cz - 0.22), vec(GATE_X + 2.35, 0.06, cz + 0.22)), 0.026, 1500, mats["quer"], [srgb("dd9a62"), srgb("eab680"), srgb("d28d58")][i % 3], reach=0.05)
for i in range(40):
    s = rng.choice(SIDES)
    p = vec(s * rng.uniform(0.75, 1.05), 0.01, rng.uniform(-1.9, 5.0))
    way.put(egg_mesh(p, vec(0.07, 0.035, 0.055) * rng.uniform(0.5, 1.4), 9, 6), mats["fels"], srgb("dfb79a") * rng.uniform(0.8, 1.1))
way.done()

# --- planting -----------------------------------------------------------------


def free(p, roomy=0.0):
    x, z = p[:, 0], p[:, 2]
    k = beside(x, z) > 0.22 + roomy
    k &= (np.abs(x - GATE_X) > 2.35 + roomy) | (z < 5.0 - roomy) | (z > HOUSE)
    k &= (np.abs(x + 8.0) > 1.45 + roomy) | (z < 6.0 - roomy) | (z > HOUSE)
    k &= np.min([np.hypot((x - a) / 1.75, z - b) for a, b in STONES], 0) > 0.42 + roomy * 0.5
    k &= np.min([np.hypot(x - a, z - b) for a, b in HIDDEN], 0) > 0.30
    k &= np.hypot((x - POND[0]) / 2.75, (z - POND[2]) / 2.2) > 1.0 + roomy * 0.2
    k &= (np.abs(x + 6.5) > 1.45) | (np.abs(z - 0.25) > 1.12)
    k &= (np.abs(x - 5.1) > 1.68) | (np.abs(z - 5.0) > 1.18)
    k &= (np.abs(x + 7.3) > 1.62) | (np.abs(z + 4.9) > 1.36)
    k &= np.hypot(x - TREE[0], z - TREE[2]) > 1.0
    k &= np.min([np.hypot(x - a, z - b) for a, b in CAPS], 0) > 0.55
    k &= np.abs(x - path_x(z)) + 9 * (z > -7.4) > 0.8
    return k & (toys(x, z) > roomy)


def field_points(count, reach):
    p = np.stack([rng.uniform(-10.6 - reach, 10.6 + reach, count), np.zeros(count), rng.uniform(-7.1 - reach * 1.4, 8.9 + reach * 0.7, count)], 1).astype(F32)
    return p


green = Ding("Wiesengras")
p = field_points(98000, 6.0)
lawn = np.stack([rng.uniform(-16.5, 20.0, 60000), np.zeros(60000), rng.uniform(8.0, 34.0, 60000)], 1).astype(F32)
lawn = lawn[(beside(lawn[:, 0], lawn[:, 2]) > 0.1) & (lawn[:, 2] > 8.9)]
more = np.random.default_rng(77)
play = np.stack([more.uniform(16.0, 28.5, 62000), np.zeros(62000), more.uniform(-12.0, 9.5, 62000)], 1).astype(F32)
play = play[(play[:, 0] > 16.6) | (play[:, 2] > 8.0)]
p = np.concatenate([p, lawn, play])
out = outside(p[:, 0], p[:, 2])
p = p[free(p) & (rng.random(len(p)) < 1 - 0.80 * step(0.5, 6.0, out))]
out = outside(p[:, 0], p[:, 2])
p[:, 1] = high(p[:, 0], p[:, 2]) - 0.012
size = (0.075 + 0.085 * rng.random(len(p))) * (1 + 0.75 * flecks(p, 0.9, 5.0) + 1.3 * step(0.0, 1.6, out) + 0.9 * step(2.0, 6.0, out))
size *= 1 - 0.55 * step(0.2, 0.9, worn(p))
grass(green, mats["halm"], p, size, meadow(p) * rng.uniform(0.86, 1.26, (len(p), 1)), rng, 0.0135, base=0.66, tipped=1.42)
clear_chambers(green)
green.done()

bloom = Ding("Wiesenblumen")
daisy = flower_shape(9, 0.12, 0.17, 1, across=(-1, 0, 1), bead=(7, 4))
bell_ = flower_shape(5, 0.95, 0.46, 2, across=(-1, 0, 1), bead=(5, 3))
open_ = flower_shape(6, 0.38, 0.44, 2, across=(-1, 0, 1), bead=(6, 4))
KIND = [
    (daisy, "fffaf0", 0.052, 0.17),
    (open_, "ff7fa6", 0.075, 0.24),
    (bell_, "8f7cf0", 0.060, 0.32),
    (open_, "ffcf4a", 0.058, 0.20),
    (open_, "ff6a4d", 0.082, 0.27),
    (bell_, "ffb3d2", 0.068, 0.26),
]
drifts = []
for s in SIDES:
    for a, b in [(1.95, 4.3), (3.1, 3.7), (2.5, 0.25), (4.9, -3.9), (1.75, -3.3), (7.7, 3.3), (6.1, -4.2), (3.3, 6.5), (9.3, 0.4), (9.2, 5.9), (9.5, -4.4), (7.3, 7.9), (4.3, 8.3), (4.6, 1.5), (3.4, -6.0), (8.6, -6.2)]:
        drifts.append((s * a, b, 20, 0.52))
for i in range(44):
    a = rng.uniform(0, 2 * np.pi)
    q = rng.uniform(0.2, 9.0)
    drifts.append((np.sign(np.cos(a)) * 10.4 * min(1, abs(np.cos(a)) * 1.5) + np.cos(a) * q, -0.6 + np.sin(a) * (7.4 + q * 1.3), 11, 0.80))
heads_, stems_ = [], []
for i, (a, b, count, wide) in enumerate(drifts):
    q = np.stack([a + rng.normal(0, wide, count), np.zeros(count), b + rng.normal(0, wide * 0.7, count)], 1).astype(F32)
    q = q[free(q, 0.06)]
    q[:, 1] = high(q[:, 0], q[:, 2])
    kind = np.where(rng.random(len(q)) < 0.72, i * 7 % 6, rng.integers(0, 6, len(q)))
    stems_.append(q)
    heads_.append(kind)
# Single daisies everywhere
q = field_points(700, 4.0)
q = q[free(q, 0.06)]
q[:, 1] = high(q[:, 0], q[:, 2])
stems_.append(q)
heads_.append(np.where(rng.random(len(q)) < 0.8, 0, 3))
# The meadow of the playground
for i, (a, b) in enumerate([(12.0, 5.4), (12.4, 0.9), (13.2, -0.9), (16.2, 5.9), (17.6, 0.6), (19.6, 0.2), (21.2, 0.8), (21.3, 5.7), (12.0, -4.4), (21.4, -1.2), (12.1, 3.2), (16.6, -4.6), (23.4, -3.0), (23.7, 1.5), (23.5, 5.0), (19.0, -6.6), (14.0, -6.7)]):
    q = np.stack([a + more.normal(0, 0.50, 18), np.zeros(18), b + more.normal(0, 0.36, 18)], 1).astype(F32)
    q = q[free(q, 0.06)]
    q[:, 1] = high(q[:, 0], q[:, 2])
    stems_.append(q)
    heads_.append(np.where(more.random(len(q)) < 0.72, i * 5 % 6, more.integers(0, 6, len(q))))
foot, kind = np.concatenate(stems_), np.concatenate(heads_)
tall = np.array([k[3] for k in KIND])[kind] * rng.uniform(0.7, 1.35, len(foot))
lean = unit(np.stack([rng.normal(0, 0.22, len(foot)), np.ones(len(foot)), rng.normal(0.18, 0.25, len(foot))], 1))
head = foot + lean * tall[:, None]
for k, (shape, tint, radius, _) in enumerate(KIND):
    m = kind == k
    strew(bloom, shape[0], mats["blüte"], srgb(tint) * rng.uniform(0.88, 1.08, (m.sum(), 1)), head[m], axes(unit(lean[m] + vec(0, 0, 0.35)), rng.uniform(0, 6, m.sum())), radius * rng.uniform(0.75, 1.3, m.sum()), shape[1], shape[2], loose=np.clip(tall[m] * 2.6, 0.2, 0.85))
m = len(foot)
side = np.stack([np.full(m, 0.0045), np.zeros(m), np.zeros(m)], 1)
v = np.stack([foot - side, foot + side, head + side * 0.7, head - side * 0.7], 1).reshape(-1, 3).astype(F32)
t = (np.array([[0, 1, 2], [0, 2, 3]])[None] + (np.arange(m) * 4)[:, None, None]).reshape(-1, 3)
loose = np.stack([0 * tall, 0 * tall, np.clip(tall * 2.6, 0.2, 0.85), np.clip(tall * 2.6, 0.2, 0.85)], 1).reshape(-1)
bloom.put((v, t, np.repeat(vec(0, 0.8, 0.6)[None], len(v), 0)), mats["halm"], srgb("4f9a4c"), loose=loose)
many = np.repeat(np.arange(m), 2)
go = unit(np.stack([rng.normal(0, 1, len(many)), rng.uniform(0.5, 1.4, len(many)), rng.normal(0, 1, len(many))], 1))
strew(bloom, leaf, mats["blatt"], np.stack(GREENS)[rng.integers(0, 5, len(many))], foot[many], axes(go, 0 * go[:, 0]), tall[many] * rng.uniform(0.45, 0.8, len(many)), leaf_shade, loose=0.05, tip=leaf_tip)
clear_chambers(bloom)
bloom.done()

# --- bushes around the meadow ---------------------------------------------------


def bush(ding, at, r, count, tints, flowers=None, size=0.17):
    at = vec(at[0], high(np.float32(at[0]), np.float32(at[1])), at[1])
    k = 4
    cs = np.stack([at + vec(rng.uniform(-0.55, 0.55) * r, r * rng.uniform(0.30, 0.62), rng.uniform(-0.4, 0.4) * r) for _ in range(k)])
    rs = np.stack([vec(0.62, 0.52, 0.58) * r * rng.uniform(0.8, 1.15) for _ in range(k)])
    body = lambda p: np.min([egg(p, c, q * 0.80) for c, q in zip(cs, rs)], 0)
    ding.sculpt(body, (at - vec(1.5, 0.2, 1.4) * r, at + vec(1.5, 1.5, 1.4) * r), 0.10 * r + 0.02, 420, mats["blatt"], tints[0] * 0.50, reach=0.3)
    crown(ding, mats["blatt"], cs, rs, count, tints, rng, size, (leaf, leaf_shade, leaf_tip), loose=0.22)
    if flowers is not None:
        n = max(8, count // 18)
        pick = rng.integers(0, k, n)
        d = unit(rng.normal(size=(n, 3)) + vec(0, 0.55, 0.35))
        q = cs[pick] + d * rs[pick] * 1.03
        q, d = q[np.min([egg(q, c, s * 0.9) for c, s in zip(cs, rs)], 0) > -0.02], d[np.min([egg(q, c, s * 0.9) for c, s in zip(cs, rs)], 0) > -0.02]
        strew(ding, open_[0], mats["blüte"], np.stack(flowers)[rng.integers(0, len(flowers), len(q))], q, axes(d, rng.uniform(0, 6, len(q))), rng.uniform(0.08, 0.14, len(q)), open_[1], open_[2], loose=0.25)


hedge = Ding("Buschwerk")
ROSES = [[srgb("ff8db0"), srgb("ffc9d9")], [srgb("fff4e2")], [srgb("ffd36b"), srgb("fff0b8")], [srgb("b79cff"), srgb("e3d4ff")], None]
for s in SIDES:
    for j in range(12):
        a = s * (10.7 + 0.45 * np.sin(j * 2.3 + s)), -6.7 + j * 1.24
        if s > 0 and -3.1 < a[1] < 1.35:
            continue  # the rose arch and the way to the playground
        if s > 0 and a[1] < -6:
            a = (a[0], -7.2)
        bush(hedge, a, rng.uniform(0.62, 0.95), 330, [GREENS[(j + 1) % 5] * 0.85, GREENS[j % 5]], ROSES[(j + (s > 0)) % 5])
for j in range(11):
    a = -9.2 + j * 1.85
    if abs(a - path_x(-7.6)) < 1.1 or abs(a) < 1.2:
        continue
    bush(hedge, (a, -7.7 - 0.4 * np.sin(j * 1.9)), rng.uniform(0.7, 1.05), 330, [GREENS[j % 5] * 0.8, GREENS[(j + 2) % 5]], ROSES[(j * 2) % 5])
for j in range(9):  # around the playground
    a = 11.9 + 1.35 * j
    bush(hedge, (a, -6.55 - 0.35 * np.sin(j * 1.7)), more.uniform(0.75, 1.10), 330, [GREENS[(j + 2) % 5] * 0.8, GREENS[j % 5]], ROSES[(j * 2 + 1) % 5])
for j in range(10):
    bush(hedge, (23.35 + 0.3 * np.sin(j * 2.1), -6.0 + 1.36 * j), more.uniform(0.75, 1.05), 320, [GREENS[j % 5] * 0.85, GREENS[(j + 3) % 5]], ROSES[(j * 3 + 2) % 5])
for i in range(26):
    a = rng.uniform(0, 2 * np.pi)
    q = rng.uniform(3, 10)
    at = (np.sign(np.cos(a)) * 9.5 * min(1, abs(np.cos(a)) * 1.6) + np.cos(a) * q, -1 + np.sin(a) * (8 + q))
    if beside(*at) < 1.4 or outside(*at) < 2 or abs(at[0] - path_x(at[1])) < 1.4:
        continue
    bush(hedge, at, rng.uniform(0.7, 1.15), 210, [GREENS[i % 5] * 0.8, GREENS[(i + 2) % 5]], ROSES[i % 5], 0.21)
# Roses and shrubs along the outer walls
for j in range(10):
    at = (PLOT[0] - 0.95 - 0.25 * np.sin(j * 1.7), HOUSE + 1.1 + 2.15 * j)
    bush(hedge, at, rng.uniform(0.55, 0.80), 260, [GREENS[(j + 1) % 5] * 0.85, GREENS[j % 5]], ROSES[j % 5])
for j in range(9):
    at = (PLOT[0] - 5.4 + 0.5 * np.sin(j * 2.1), HOUSE + 0.8 + 2.7 * j)
    bush(hedge, at, rng.uniform(0.85, 1.20), 240, [GREENS[j % 5] * 0.8, GREENS[(j + 2) % 5]], ROSES[(j * 3) % 5], 0.20)
for j, (a, b) in enumerate([(0.5, 21.6), (3.4, 21.3), (6.1, 21.7), (9.0, 21.2), (12.0, 21.8), (0.2, 24.5), (0.4, 27.2)]):
    bush(hedge, (a, b), rng.uniform(0.60, 0.90), 230, [GREENS[(j + 1) % 5] * 0.85, GREENS[j % 5]], ROSES[(j * 2) % 5], 0.18)
for j in range(6):
    at = (PLOT[1] + 1.3 + 0.3 * np.sin(j * 1.9), HOUSE + 0.8 + 2.3 * j)
    bush(hedge, at, rng.uniform(0.60, 0.95), 220, [GREENS[(j + 2) % 5] * 0.85, GREENS[j % 5]], ROSES[(j + 1) % 5], 0.19)
# The clipped hedge that hides the way to the shed
ends = (vec(-7.45, 0.36, 2.0), vec(-4.8, 0.36, 2.0))
body = lambda p: join(box(p, (-6.12, 0.34, 2.0), (1.62, 0.36, 0.40), 0.16), np.min([ball(p, (-7.4 + 0.64 * k, 0.60, 2.0), 0.30) for k in range(5)], 0), 0.15) + 0.03 * drift(p, 4, 1)
s_ = hedge.sculpt(body, (vec(-8.0, -0.05, 1.4), vec(-4.2, 1.05, 2.6)), 0.05, 2400, mats["blatt"], srgb("2c6f45"), reach=0.2)
from werkzeug import scatter

q = scatter(rng, s_, 2600, lambda c_: c_[:, 1] > 0.03)
d = unit(slope(body, q))
tone_ = np.stack(GREENS)[rng.integers(0, 5, len(q))] * (0.62 + 0.55 * np.clip(q[:, 1:2], 0, 1)) * rng.uniform(0.85, 1.2, (len(q), 1))
strew(hedge, leaf, mats["blatt"], tone_, q, axes(unit(d + rng.normal(0, 0.55, d.shape)), rng.uniform(0, 6, len(q))), rng.uniform(0.09, 0.17, len(q)), leaf_shade, loose=0.12, tip=leaf_tip * 0.4, soft=d, softness=0.7)
q = scatter(rng, s_, 90, lambda c_: c_[:, 1] > 0.15)
d = unit(slope(body, q))
strew(hedge, open_[0], mats["blüte"], np.stack([ROSE, WHITE, PINK])[rng.integers(0, 3, len(q))], q + d * 0.03, axes(d, rng.uniform(0, 6, len(q))), rng.uniform(0.06, 0.10, len(q)), open_[1], open_[2], loose=0.15)
clear_chambers(hedge)
hedge.done()

# Boulders in the grass, half sunk and mossy
boulders = Ding("Findlinge")
for i, (a, b, r) in enumerate([(9.75, 1.75, 0.36), (9.35, 2.15, 0.22), (-9.6, 4.9, 0.46), (-9.9, 5.6, 0.26), (3.0, -6.3, 0.40), (-3.6, -6.0, 0.46), (-4.2, -6.4, 0.30), (9.2, 7.6, 0.38), (-2.7, 7.7, 0.24), (12.6, -8.9, 1.0), (-13.5, -3.0, 0.9), (4.6, -10.8, 0.9), (-9.4, -10.8, 1.1), (24.6, 6.6, 0.8), (-6.0, -14.0, 1.3), (8.0, -15.0, 1.4)]):
    c_ = vec(a, high(np.float32(a), np.float32(b)) + r * 0.12, b)
    f = lambda p: (egg(p, c_, vec(1.15, 0.75, 0.9) * r, turned(0, i * 1.3, 0.1)) + rock((p - c_) / r, 0.9, i * 2.0, 0.13 * r)) * 0.8
    boulders.sculpt(f, (c_ - 1.4 * r, c_ + 1.4 * r), 0.07 * r, 1300, mats["fels"], lambda v, n: blend(blend(np.repeat(srgb("a79c9f")[None], len(v), 0), srgb("d8c6bb"), flecks((v - c_) / r, 1.4, 3)), srgb("7fae5c"), 0.85 * step(0.45, 0.85, n[:, 1] + 0.2 * drift((v - c_) / r, 3, 2))), reach=0.2)
boulders.done()

# --- apple tree ---------------------------------------------------------------

limbs = [([(0, -0.25, 0), (0.04, 0.23, 0), (-0.08, 0.77, -0.03), (-0.17, 1.63, -0.04), (-0.04, 2.18, -0.08), (0.3, 2.91, 0), (0.19, 3.8, -0.25), (0.6, 4.96, -0.3)], [1.0, 0.90, 0.78, 0.68, 0.72, 0.47, 0.31, 0.10])]
for i in range(9):
    a = i * 2 * np.pi / 9
    d = vec(np.cos(a), 0, np.sin(a))
    s = vec(-np.sin(a), 0, np.cos(a)) * 0.22 * (-1) ** i
    limbs.append(([vec(0, 0.72, 0) + d * 0.2, d * 0.72 + vec(0, 0.36, 0), d * 1.15 + vec(0, 0.13, 0) + s, d * (1.75 + 0.35 * np.sin(i * 2)) + vec(0, -0.05, 0) + s * 1.7], [0.36, 0.30, 0.18, 0.03]))
for s in SIDES:
    limbs += [
        ([(0, 1.48, 0), (0.73 * s, 2.08, 0.01), (1.39 * s, 2.27, 0.05), (2.12 * s, 2.88, -0.03), (2.94 * s, 3.14, 0.06), (3.46 * s, 3.77, 0.18)], [0.48, 0.41, 0.29, 0.21, 0.128, 0.03]),
        ([(s * 0.73, 2.08, 0), (s * 1.28, 2.86, 0.29), (s * 1.19, 3.43, 0.5), (s * 1.71, 4.48, 0.34)], [0.23, 0.19, 0.116, 0.02]),
        ([(0, 2.18, 0), (0.22 * s, 3.03, -0.05), (1.01 * s, 3.99, 0.1), (1.36 * s, 4.84, 0)], [0.31, 0.24, 0.14, 0.03]),
    ]
    for a, b, c_ in [(1.26, 2.3, 0.07), (2.11, 2.82, -0.06), (2.63, 3.11, 0.03)]:
        limbs.append(([(a * s, b, c_), ((a + 0.1) * s, b + 0.44, c_ + 0.25), ((a + 0.55) * s, b + 0.76, c_ + 0.39)], [0.097, 0.071, 0.018]))
# Twigs that carry the apples of src/room/outdoors.rs
for a, b, c_ in [(-2.51, 3.1, 0.88), (-1.64, 3.54, 1.48), (-0.88, 2.88, 1.27), (0.14, 3.52, 1.44), (0.81, 2.93, 1.19), (1.49, 3.97, 1.47), (2.28, 3.16, 1.0), (2.85, 3.78, 0.93), (-0.67, 4.32, 1.41)]:
    limbs.append(([(a * 0.8, b + 0.30, 0), (a - 0.08, b + 0.52, c_ * 0.65), (a + 0.025, b + 0.46, c_ + 0.06), (a, b + 0.24, c_ + 0.12)], [0.086, 0.053, 0.030, 0.018]))
limbs = [(spline(l, max(10, 3 * len(l))), np.interp(np.linspace(0, len(r) - 1, max(10, 3 * len(l))), np.arange(len(r)), r)) for l, r in limbs]


def wood_raw(p):
    d = None
    for line, radii in limbs:
        near = np.all((p > line.min(0) - 0.8) & (p < line.max(0) + 0.8), 1)
        e = np.full(len(p), 0.6, F32)
        if near.any():
            e[near] = chain(p[near], line, radii, 0.02)
        d = e if d is None else join(d, e, 0.16 if radii.max() > 0.25 else 0.05)
    return d


def wood(p):
    a = np.arctan2(p[:, 2], p[:, 0]) + p[:, 1] * 0.6
    low = step(2.7, 1.2, p[:, 1])
    ridge = np.sin(a * 9 + 1.8 * drift(p, 2.4, 2.0)) * 0.034 * low
    return (wood_raw(p) + ridge + 0.020 * drift(p, 6.5, 3.0) * (0.4 + 0.6 * low) + 0.011 * drift(p, 17.0, 8.0)) * 0.85


def bark(v, n):
    c = blend(np.repeat(srgb("7d4a38")[None], len(v), 0), srgb("c08a62"), flecks(v, 3.0, 2.0) * 0.7)
    moss = step(0.30, 0.75, n[:, 1] + 0.3 * drift(v, 5, 1.0)) * step(1.9, 0.3, v[:, 1])
    return blend(c, srgb("78ab4f"), 0.85 * moss)


tree = Ding("Apfelholz", TREE)
tree.sculpt(wood, (vec(-3.7, -0.15, -2.4), vec(3.7, 5.2, 2.4)), 0.036, 46000, mats["rinde"], bark, reach=0.25, strength=0.85)
offset = np.array([TREE[0], -TREE[2], TREE[1]], F32)
for part in tree.parts:
    part[0][:] += offset
tree.done()

crowns = np.array([(-3.04, 3.61, 0, 1.12, 0.64, 0.98), (-2.05, 4.12, -0.1, 1.33, 0.84, 1.05), (-1.23, 3.62, 0.29, 1.16, 0.71, 0.75), (-0.82, 4.94, 0.04, 1.53, 0.81, 1.04), (0.49, 5.28, -0.24, 1.53, 0.93, 1.1), (1.53, 4.27, 0.07, 1.49, 0.94, 1.14), (2.86, 3.86, 0.04, 1.23, 0.86, 0.96), (0.52, 3.72, 0.24, 1.32, 0.68, 0.67), (2.11, 3.39, -0.29, 1.04, 0.55, 0.72), (-0.2, 4.3, -0.95, 1.7, 1.0, 0.8)], F32)
cs, rs = crowns[:, :3], crowns[:, 3:]
foliage = Ding("Blattwerk", TREE)
body = lambda p: np.min([egg(p, c_, r * 0.76) for c_, r in zip(cs, rs)], 0) + 0.10 * drift(p, 2.6, 4)
foliage.sculpt(body, (vec(-4.3, 2.6, -2.1), vec(4.3, 6.4, 1.4)), 0.12, 3600, mats["blatt"], srgb("1f6340") * 0.8, reach=0.5)
crown(foliage, mats["blatt"], cs, rs, 11500, [srgb(c_) for c_ in ("2f9350", "4fae4e", "7ec24c", "a2cf55", "3f9d5f")], rng, 0.235, (leaf, leaf_shade, leaf_tip), loose=0.34, light=0.75)
pick = rng.integers(0, len(cs), 620)
d = unit(rng.normal(size=(620, 3)) + vec(0, 0.2, 0.7))
q = cs[pick] + d * rs[pick] * 1.03
ok = np.min(np.linalg.norm((q[:, None] - cs[None]) / rs[None], axis=-1), 1) > 0.97
q, d = q[ok], d[ok]
strew(foliage, open_[0], mats["blüte"], np.stack([srgb("fff2f0"), srgb("ffc4d6"), srgb("ff9fc0")])[rng.integers(0, 3, len(q))], q, axes(d, rng.uniform(0, 6, len(q))), rng.uniform(0.075, 0.13, len(q)), open_[1], open_[2], loose=0.4, soft=d, softness=0.4)
for part in foliage.parts:
    part[0][:] += offset
foliage.done()

# --- mushrooms to jump on -----------------------------------------------------
# The top of each cap is the height of the platform in garden::CAPS.
for index, ((cx, cz), tint, deep) in enumerate(zip(CAPS, ("f2457f", "3f97f0", "ff9340"), ("b91f5b", "2560bd", "d95f1f"))):
    d = Ding(f"Pilz{index}")
    c_ = vec(cx, 0, cz)

    def cap(p):
        q = p - c_
        r = np.hypot(q[:, 0], q[:, 2]) / 0.955
        dome = 0.667 - 0.225 * np.clip(r, 0, 1.2) ** 3.0 - 0.020 * np.clip(r, 0, 1) ** 2
        under = 0.415 + 0.020 * np.clip(r, 0, 1) ** 2
        d_ = np.maximum(np.maximum(q[:, 1] - dome, under - q[:, 1]), (r - 1) * 0.955 + 0.04)
        rim = np.hypot(r * 0.955 - 0.905, q[:, 1] - 0.455) - 0.052
        return join(d_, rim, 0.06) * 0.7

    def foot(p):
        q = p - c_
        a = np.arctan2(q[:, 2], q[:, 0])
        r = np.hypot(q[:, 0], q[:, 2])
        wide = np.interp(q[:, 1], [-0.05, 0.05, 0.16, 0.30, 0.44], [0.45, 0.44, 0.34, 0.29, 0.38])
        stem_ = np.maximum(r - wide * (1 + 0.02 * np.sin(a * 9)), np.maximum(-0.05 - q[:, 1], q[:, 1] - 0.44))
        ruff = np.hypot(r - 0.40 - 0.03 * np.sin(a * 11), (q[:, 1] - 0.27) * 1.6) - 0.035
        return join(stem_, ruff, 0.06) * 0.7

    lo, hi = c_ + vec(-1.05, -0.08, -1.05), c_ + vec(1.05, 0.75, 1.05)
    tone_ = lambda v, n: blend(blend(np.repeat(srgb(deep)[None], len(v), 0), srgb(tint), step(0.95, 0.60, np.hypot(v[:, 0] - cx, v[:, 2] - cz))), np.minimum(srgb(tint) * 1.25 + 0.05, 1), 0.5 * step(0.55, 0.0, np.hypot(v[:, 0] - cx + 0.2, v[:, 2] - cz - 0.2)))
    d.sculpt(cap, (lo, hi), 0.030, 7000, mats["filz"], tone_, around(cap, foot), reach=0.16)

    # Fine gills below the cap
    a, r = np.meshgrid(np.linspace(0, 2 * np.pi, 193), np.linspace(0.30, 0.90, 7), indexing="ij")
    y = 0.408 - 0.05 * (np.arange(193) % 2)[:, None] * np.sin(np.linspace(0, np.pi, 7))[None] ** 0.6
    grid = np.stack([cx + r * np.cos(a), y + 0 * r, cz + r * np.sin(a)], -1).astype(F32)
    v, t, n = sheet(grid)
    if n[:, 1].mean() > 0:
        t, n = t[:, ::-1], -n
    d.put((v, t, n), mats["blüte"], srgb("ffdcc0") * 0.85)
    d.sculpt(foot, (c_ + vec(-0.6, -0.08, -0.6), c_ + vec(0.6, 0.5, 0.6)), 0.026, 3200, mats["blüte"], lambda v, n: blend(np.repeat(srgb("fff0d8")[None], len(v), 0), srgb("e9b994"), step(0.12, -0.02, v[:, 1])), around(cap, foot), reach=0.18)
    # Dots sewn on to the cap
    dots = [(0.66, a, 0.115) for a in np.arange(7) * 2 * np.pi / 7 + 0.3] + [(0.33, a, 0.080) for a in np.arange(4) * np.pi / 2 + 0.9] + [(0.84, a, 0.050) for a in np.arange(9) * 2 * np.pi / 9]
    for r, a, size in dots:
        at = settle(cap, (c_ + vec(r * np.cos(a), 0.62, r * np.sin(a)))[None])[0]
        up = unit(slope(cap, at[None]))[0]
        f = lambda p: np.maximum(ball(p, at, size), np.abs(cap(p)) - 0.010)
        d.sculpt(f, (at - size * 1.25, at + size * 1.25), max(size * 0.13, 0.008), 420, mats["filz"], WHITE)
    # Grass and small daisies at the foot
    a = rng.uniform(0, 2 * np.pi, 460)
    p = c_ + np.stack([np.cos(a), 0 * a, np.sin(a)], 1) * rng.uniform(0.36, 0.62, 460)[:, None]
    grass(d, mats["halm"], p.astype(F32), rng.uniform(0.09, 0.25, 460), np.stack(GREENS)[rng.integers(0, 5, 460)], rng, 0.014)
    d.done()

# --- pond ---------------------------------------------------------------------

pond = Ding("Teich", POND)
u, a = np.meshgrid(np.linspace(0, 1, 26), np.linspace(0, 2 * np.pi, 97), indexing="ij")
shore = 1 + 0.035 * np.sin(3 * a + 1) + 0.025 * np.sin(5 * a)
grid = np.stack([POND[0] + 2.36 * u * shore * np.cos(a), 0.083 + 0 * a, POND[2] + 1.90 * u * shore * np.sin(a)], -1).astype(F32)
v, t, n = sheet(grid)
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
uu = u.reshape(-1)
c = blend(np.repeat(srgb("1f7fb8")[None], len(v), 0), srgb("4fd0d8"), step(0.25, 0.86, uu))
c = blend(c, srgb("d8f5df"), step(0.84, 1.0, uu))
pond.put((v, t, n), mats["wasser"], c)
for i in range(38):
    a = i * 2 * np.pi / 38 + 0.05 * np.sin(i * 5)
    k = 1 + 0.035 * np.sin(3 * a + 1) + 0.025 * np.sin(5 * a)
    r = rng.uniform(0.13, 0.25)
    c_ = vec(POND[0] + (2.40 + 0.03 * np.sin(i * 7)) * k * np.cos(a), 0.035, POND[2] + 1.95 * k * np.sin(a))
    f = lambda p: (egg(p, c_, vec(1.1, 0.55, 0.85) * r, turned(0, i * 1.9, 0)) + rock((p - c_) / r, 0.8, i * 1.7, 0.10 * r)) * 0.8
    pond.sculpt(f, (c_ - 1.35 * r, c_ + 1.35 * r), 0.12 * r, 460, mats["fels"], [srgb("cdb8ab"), srgb("e6cfb6"), srgb("b9b0b8")][i % 3], reach=0.1)
for i in range(46):
    a = rng.choice([rng.uniform(3.3, 5.0), rng.uniform(5.4, 6.4)])
    c_ = vec(POND[0] + 2.5 * np.cos(a) + rng.normal(0, 0.12), 0, POND[2] + 2.05 * np.sin(a) + rng.normal(0, 0.10))
    tall = rng.uniform(0.6, 1.25)
    top = c_ + vec(rng.normal(0, 0.12), tall, rng.normal(0, 0.10))
    v, t, n = tube(spline([c_, c_ * 0.5 + top * 0.5 + vec(0.03, 0, 0), top], 7), np.linspace(0.014, 0.006, 7), 5)
    pond.put((v, t, n), mats["halm"], srgb("6da74f") * rng.uniform(0.8, 1.2), loose=np.clip(v[:, 1] * 0.55, 0, 0.7))
    if i % 3 == 0:
        v, t, n = tube(np.array([top - vec(0, 0.02, 0), top + vec(0.01, 0.20, 0)], F32), 0.034, 9)
        pond.put((v, t, n), mats["blüte"], srgb("8a4f2f"), loose=0.65)
    go = unit(np.stack([rng.normal(0, 0.35, 3), np.ones(3), rng.normal(0, 0.35, 3)], 1))
    strew(pond, leaf, mats["blatt"], np.stack(GREENS)[rng.integers(1, 4, 3)], np.repeat(c_[None], 3, 0), axes(go, rng.uniform(0, 6, 3)), np.stack([np.full(3, 0.30), tall * rng.uniform(0.6, 1.0, 3), np.full(3, 0.3)], 1), leaf_shade, loose=0.05, tip=leaf_tip * 1.6)
pond.done()

# --- shed ---------------------------------------------------------------------

hut = Ding("Rosenhaus", SHED)
S = lambda x, y, z: SHED + vec(x, y, z)
TEAL = srgb("46b3bd")


def walls(p):
    q = p - SHED
    body = box(q, (0, 1.0, 0), (1.50, 1.05, 1.155), 0.03)
    gable = np.maximum(np.abs(q[:, 2]) - 1.155, np.maximum(np.abs(q[:, 0]) * 0.434 + q[:, 1] * 0.90 - 2.44, 1.6 - q[:, 1]))
    planks = 0.016 * step(0.11, 0.0, np.abs((np.where(np.abs(q[:, 2]) > 1.12, q[:, 0], q[:, 2]) * 4.4) % 1 - 0.5))
    return (np.minimum(body, gable) + planks) * 0.9


hut.sculpt(walls, (S(-1.7, -0.1, -1.35), S(1.7, 2.9, 1.35)), 0.032, 11000, mats["holz"], lambda v, n: blend(np.repeat(TEAL[None], len(v), 0), srgb("7fd4d2"), 0.8 * flecks(v, 2.6, 1.0)) * (0.82 + 0.18 * step(0.0, 0.7, v[:, 1]))[:, None], reach=0.2)
shingle = egg_mesh((0, 0, 0), (1, 1, 1), 12, 7)
places, frames, tints = [], [], []
for s in SIDES:
    lean = turned(0, 0, -s * 0.448)
    for row in range(8):
        along = 0.10 + row * 0.262
        for col in range(12):
            places.append(S(s * along * np.cos(0.448), 2.79 - along * np.sin(0.448), -1.50 + col * 0.272 + 0.136 * (row % 2)))
            frames.append(lean)
            tints.append([srgb("c93f63"), srgb("e25a7c"), srgb("d24a6d"), srgb("f07792")][rng.integers(0, 4)] * rng.uniform(0.9, 1.1))
strew(hut, shingle, mats["holz"], np.array(tints), np.array(places, F32), np.array(frames, F32), np.tile(vec(0.205, 0.050, 0.160)[None], (len(places), 1)), 0.55 + 0.5 * step(-0.6, 0.6, shingle[0][:, 1]))
f = lambda p: rod(p, S(0, 2.84, -1.58), S(0, 2.84, 1.58), 0.075)
hut.sculpt(f, (S(-0.2, 2.6, -1.8), S(0.2, 3.05, 1.8)), 0.03, 700, mats["holz"], srgb("ffe6c0"))
for s in SIDES:
    for zz in (1.56, -1.56):
        f = lambda p: rod(p, S(0, 2.80, zz), S(s * 2.02, 1.85, zz), 0.062)
        hut.sculpt(f, (S(-0.1 if s > 0 else -2.2, 1.7, zz - 0.12), S(2.2 if s > 0 else 0.1, 2.95, zz + 0.12)), 0.026, 700, mats["holz"], srgb("ffe6c0"))
    f = lambda p: box(p, S(s * 1.45, 1.0, 1.16), (0.085, 1.02, 0.085), 0.025)
    hut.sculpt(f, (S(s * 1.45 - 0.15, -0.05, 1.0), S(s * 1.45 + 0.15, 2.1, 1.32)), 0.026, 500, mats["holz"], srgb("fff0d8"))
door = lambda p: np.minimum(box(p, S(0, 0.80, 1.175), (0.56, 0.82, 0.05), 0.02) + 0.012 * step(0.09, 0, np.abs(((p[:, 0] - SHED[0]) * 4.6) % 1 - 0.5)), box(p, S(0, 0.5, 1.22), (0.52, 0.06, 0.03), 0.015))
hut.sculpt(door, (S(-0.65, -0.05, 1.05), S(0.65, 1.7, 1.30)), 0.020, 3200, mats["holz"], lambda v, n: blend(np.repeat(srgb("e6a052")[None], len(v), 0), srgb("f7c67c"), flecks(v, 3.5, 6)), reach=0.1)
for s in (-1, 0, 1):
    a_, b_, half = ((s * 0.62, 0.82, (0.05, 0.86, 0.05)), (0, 1.67, (0.67, 0.05, 0.05)))[s == 0] + (() if s else ()) if False else (s * 0.62, 0.82 if s else 1.67, (0.05, 0.86, 0.05) if s else (0.67, 0.05, 0.05))
    f = lambda p: box(p, S(a_, b_, 1.21), half, 0.02)
    hut.sculpt(f, (S(a_ - half[0] - 0.05, b_ - half[1] - 0.05, 1.12), S(a_ + half[0] + 0.05, b_ + half[1] + 0.05, 1.32)), 0.022, 380, mats["holz"], srgb("fff0d8"))
f = lambda p: heart_field(p, S(0, 1.18, 1.25), 0.42, 0.06)
hut.sculpt(f, (S(-0.3, 0.9, 1.1), S(0.3, 1.5, 1.4)), 0.016, 1200, mats["filz"], srgb("c42a63"))
hut.put(egg_mesh(S(0.42, 0.78, 1.27), (0.045, 0.045, 0.045), 12, 8), mats["lack"], GOLD)
# Round attic window with warm light
hut.put(egg_mesh(S(0, 2.12, 1.15), (0.27, 0.27, 0.05), 28, 9), mats["zauber"], srgb("ffc266"))
a = np.linspace(0, 2 * np.pi, 41)
hut.put(tube(np.stack([SHED[0] + 0.29 * np.cos(a), 2.12 + 0.29 * np.sin(a), 0 * a + SHED[2] + 1.19], 1).astype(F32), 0.042, 9), mats["holz"], srgb("fff0d8"))
for q0, q1 in (((0, 1.85, 1.21), (0, 2.39, 1.21)), ((-0.27, 2.12, 1.21), (0.27, 2.12, 1.21))):
    hut.put(tube(np.stack([S(*q0), S(*q1)]), 0.018, 6), mats["holz"], srgb("fff0d8"))
# A flower box below the window and climbing roses at both corners
f = lambda p: box(p, S(0, 1.78, 1.27), (0.40, 0.07, 0.09), 0.02)
hut.sculpt(f, (S(-0.5, 1.65, 1.1), S(0.5, 1.9, 1.42)), 0.022, 420, mats["quer"], srgb("c97a4a"))
rose = flower_shape(7, 0.75, 0.46, 2, layers=2, across=(-1, 0, 1), bead=(6, 4))
spots, dirs = [S(-0.34 + 0.115 * i, 1.90 + 0.03 * np.sin(i * 2), 1.30) for i in range(7)], [vec(0.15 * np.sin(i * 3), 0.7, 0.8) for i in range(7)]
for s in SIDES:
    vine = spline([S(s * 1.62, 0, 1.30), S(s * 1.38, 0.6, 1.32), S(s * 1.60, 1.2, 1.31), S(s * 1.42, 1.75, 1.36), S(s * 1.05, 2.18, 1.62), S(s * 0.55, 2.50, 1.64)], 60)
    hut.put(tube(vine, np.linspace(0.035, 0.012, 60), 6), mats["rinde"], srgb("7f5a3c"))
    q = vine[rng.integers(2, 60, 330)] + rng.normal(0, 1, (330, 3)) * vec(0.14, 0.12, 0.055)
    go = unit(rng.normal(0, 0.6, (330, 3)) + vec(0, 0.1, 0.8))
    strew(hut, leaf, mats["blatt"], np.stack(GREENS)[rng.integers(0, 5, 330)], q.astype(F32), axes(go, rng.uniform(0, 6, 330)), rng.uniform(0.09, 0.17, 330), leaf_shade, loose=0.1, tip=leaf_tip * 0.5)
    for i in range(4, 60, 3):
        spots.append(vine[i] + rng.normal(0, 1, 3) * vec(0.12, 0.08, 0.02) + vec(0, 0, 0.09))
        dirs.append(vec(rng.normal(0, 0.4), 0.3, 1))
strew(hut, rose[0], mats["blüte"], np.stack([PINK, ROSE, srgb("ffd9e2")])[rng.integers(0, 3, len(spots))], np.array(spots, F32), axes(np.array(dirs, F32), rng.uniform(0, 6, len(spots))), rng.uniform(0.075, 0.125, len(spots)), rose[1], rose[2], loose=0.08)
hut.done()

# The facade replaces the old fence. Keep the two heart posts at the bedroom.
fence = Ding("Zaun")
for s in SIDES:
    f = lambda p: join(box(p, (GATE_X + s * 1.37, 0.44, 7.49), (0.125, 0.46, 0.125), 0.03), ball(p, (GATE_X + s * 1.37, 1.02, 7.49), 0.155), 0.03)
    fence.sculpt(f, (vec(GATE_X + s * 1.37 - 0.25, -0.05, 7.2), vec(GATE_X + s * 1.37 + 0.25, 1.25, 7.75)), 0.024, 1500, mats["holz"], lambda v, n: blend(np.repeat(WHITE[None], len(v), 0), GOLD, step(0.89, 0.92, v[:, 1])))
    f = lambda p: heart_field(p, (GATE_X + s * 1.37, 0.52, 7.63), 0.21, 0.035)
    fence.sculpt(f, (vec(GATE_X + s * 1.37 - 0.15, 0.36, 7.5), vec(GATE_X + s * 1.37 + 0.15, 0.68, 7.72)), 0.010, 420, mats["filz"], PINK)
fence.done()

# --- woods and hills ----------------------------------------------------------
# A few trees are instanced many times.
coarse = leaf_shape(0.36, 0.25, 0.25, 1)


def broadleaf(name, tall, wide, tints, seed, blossoms=None):
    d = Ding(name)
    line = spline([(0, -0.3, 0), (0.06, tall * 0.18, 0), (-0.05, tall * 0.40, 0.04), (0.03, tall * 0.62, 0)], 12)
    d.put(tube(line, np.interp(np.linspace(0, 1, 12), [0, 0.25, 1], [0.30, 0.17, 0.09]) * tall / 5, 9), mats["rinde"], srgb("7d5240"))
    r_ = np.random.default_rng(seed)
    cs, rs = [], []
    for k in range(8):
        a = k * 2.4
        far = wide * (0.0 if k == 0 else 0.52)
        cs.append((far * np.cos(a), tall * (0.80 if k == 0 else 0.55 + 0.20 * r_.random()), far * np.sin(a)))
        rs.append(np.array([0.62, 0.50, 0.62]) * wide * r_.uniform(0.85, 1.15))
    cs, rs = np.array(cs, F32), np.array(rs, F32)
    body = lambda p: np.min([egg(p, c_, q * 0.82) for c_, q in zip(cs, rs)], 0) + 0.10 * drift(p, 1.7, seed)
    lo = vec(-1.35 * wide, tall * 0.25, -1.35 * wide)
    hi = vec(1.35 * wide, tall * 1.25, 1.35 * wide)
    d.sculpt(body, (lo, hi), wide * 0.10, 900, mats["blatt"], tints[0] * 0.80, reach=0.6)
    crown(d, mats["blatt"], cs, rs, 2300, [t_ * 1.22 for t_ in tints], r_, 0.21 * wide, coarse, loose=0.5, light=0.55)
    if blossoms is not None:
        pick = r_.integers(0, 8, 130)
        out = unit(r_.normal(size=(130, 3)) + vec(0, 0.3, 0))
        strew(d, open_[0], mats["blüte"], blossoms, cs[pick] + out * rs[pick] * 1.02, axes(out, 0 * out[:, 0]), 0.14, open_[1], open_[2], loose=0.4)
    return d.done()


def conifer(name, tall, tint, seed):
    d = Ding(name)
    r_ = np.random.default_rng(seed)
    d.put(tube(np.array([(0, -0.3, 0), (0, tall * 0.92, 0)], F32), np.array([0.13, 0.03]) * tall / 5, 8), mats["rinde"], srgb("6d4a40"))
    for k in range(7):
        f = k / 6
        y, r = tall * (0.20 + 0.70 * f), tall * 0.27 * (1 - f) ** 0.85 + 0.10
        n = int(46 * (1 - f) + 14)
        a = r_.uniform(0, 2 * np.pi, n)
        out = np.stack([np.cos(a), np.full(n, -0.42), np.sin(a)], 1)
        base_ = np.stack([0 * a, y + r * 0.55 + r_.normal(0, 0.05, n), 0 * a], 1).astype(F32)
        strew(d, coarse[0], mats["blatt"], tint * r_.uniform(0.72, 1.25, (n, 1)) * (0.75 + 0.45 * f), base_, axes(out, 0 * a), np.stack([np.full(n, r * 0.95), r * r_.uniform(0.95, 1.25, n), np.full(n, r)], 1), coarse[1], loose=0.15, tip=coarse[2] * 1.2, soft=unit(out + vec(0, 0.9, 0)), softness=0.7)
    return d.done()


trees = [
    broadleaf("Baum1", 5.4, 1.9, [srgb("3f8f58"), srgb("6db457"), srgb("93c95a")], 1),
    broadleaf("Baum2", 6.6, 1.8, [srgb("35805e"), srgb("539f63"), srgb("7dbb66")], 2),
    broadleaf("Baum3", 4.6, 1.8, [srgb("e98fae"), srgb("ffb9cb"), srgb("ffd9de")], 3, srgb("fff0f2")),
    broadleaf("Baum4", 5.0, 1.9, [srgb("d79a3f"), srgb("f0bd55"), srgb("f9d777")], 4),
    conifer("Tanne", 7.2, srgb("4a9a80"), 5),
]
MILL = vec(-9.5, 0, -33.0)
MILL[1] = high(MILL[0], MILL[2]) - 0.2
stand = [[] for _ in trees]
placed = []
for i in range(2600):
    a, q = rng.uniform(0, 2 * np.pi), 17.5 + 34 * rng.random() ** 1.25
    px, pz = q * 1.08 * np.cos(a), q * np.sin(a) - 0.5
    if beside(px, pz) < 8.5 or outside(px, pz) < (9.5 if pz < HOUSE else 3.5) or abs(px - path_x(pz)) < 2.0 and pz < 0 or np.hypot(px - MILL[0], pz - MILL[2]) < 7:
        continue
    if pz < 0 and abs(px - MILL[0] * -pz / 33) < 2.6 and pz > MILL[2]:
        continue  # keep the view to the mill open
    room = 2.6 + 0.045 * q
    if any((px - b) ** 2 + (pz - c_) ** 2 < room**2 for b, c_ in placed) or len(placed) > 190:
        continue
    placed.append((px, pz))
    grove = drift(np.array([[px, 0, pz]], F32), 0.11, 3.0)[0]
    pick = rng.choice([2, 3]) if rng.random() < 0.16 else (4 if grove > 0.15 or rng.random() < 0.2 else rng.integers(0, 2))
    stand[pick].append(((px, high(px, pz) - 0.1, pz), rng.uniform(0, 6), rng.uniform(0.75, 1.25)))
for obj, spots_ in zip(trees, stand):
    print(obj.name, len(spots_))
    copies(obj, spots_)

# The mill on its hill. The sails turn in the game.
mill = Ding("Mühle", MILL)
M = lambda x, y, z: MILL + vec(x, y, z)
f = lambda p: rod(p, M(0, 0.0, 0), M(0, 4.6, 0), 1.75, 1.15)
mill.sculpt(f, (M(-2.2, -0.6, -2.2), M(2.2, 6.0, 2.2)), 0.16, 2600, mats["putz"], srgb("fff1de"), reach=0.6)
f = lambda p: np.maximum(egg(p, M(0, 4.9, 0), (1.65, 1.75, 1.65)), M(0, 4.9, 0)[1] - p[:, 1])
mill.sculpt(f, (M(-2.0, 4.6, -2.0), M(2.0, 7.0, 2.0)), 0.13, 1800, mats["filz"], srgb("d2506e"), reach=0.5)
for a_, b_, w_, h_ in [(0, 1.0, 0.52, 0.95), (0.35, 3.0, 0.30, 0.36), (-0.35, 4.0, 0.26, 0.32)]:
    f = lambda p: egg(p, M(a_, b_, 1.75 - 0.13 * b_), (w_, h_, 0.16))
    mill.sculpt(f, (M(a_ - 0.8, b_ - 1.2, 1.0), M(a_ + 0.8, b_ + 1.2, 2.2)), 0.07, 500, mats["zauber"] if b_ > 2 else mats["holz"], srgb("ffc56a") if b_ > 2 else srgb("9a5a44"))
mill.done()

export(HERE.parents[1] / "assets/garten/Apfelgarten.glb", HERE / "Apfelgarten.blend", uv=False)
