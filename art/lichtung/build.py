"""The clearing in the Whispering Woods, in metres around glade::CENTER.
Rebuild with Blender -b --factory-startup --python art/lichtung/build.py

Whoever walks there stays within 6.3 m (glade::WALK). The mossy hill in the middle
is the sleeping Mossback Bear. Its soft bodies are the same as in glade::BODIES, so
Leonie walks around exactly this shape. Names of materials belong to src/world.rs.
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "welt"), str(HERE.parent / "insel")]
from krone import petal
from werkzeug import (
    F32,
    Ding,
    around,
    axes,
    blend,
    chain,
    crown,
    cut,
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
    merge,
    paint,
    rod,
    scatter,
    sheet,
    slope,
    spline,
    srgb,
    step,
    strew,
    tube,
    unit,
    vec,
)

fresh()
rng = np.random.default_rng(4711)
mats = {
    name: paint(name, roughness=rough)
    for name, rough in [("wiese", 0.95), ("rinde", 0.95), ("halm", 0.7), ("blüte", 0.85), ("blatt", 0.6), ("zauber", 0.3), ("filz", 0.95), ("plüsch", 0.95), ("lack", 0.25), ("fels", 0.9)]
}
sys.path.insert(0, str(HERE.parent / "spatial"))
import locations
layout = locations.load("glade")
d = layout["dimensions"]
WALK = d["WALK"]
HILL, DOOR = vec(*d["HILL"]), vec(*d["DOOR"])
# Blender builds the bear relative to the hill, gameplay uses the clearing origin.
def relative(p):
    return tuple(round(x-y, 6) for x,y in zip(p,d["HILL"]))
BODIES = [(relative(p), tuple(r)) for p,r in layout["bodies"][:3]]
HEAD, HEAD_YAW = vec(*relative(d["HEAD"])), d["HEAD_YAW"]
SIDES = (-1, 1)
BIG = 60.0

MOSS = [srgb(c) for c in ("3f8f5c", "6fbf6c", "a5d977", "2f7458")]


def tone(p, dark, light, scale=1.0, seed=2.0):
    return blend(np.repeat(np.asarray(dark, F32)[None], len(p), 0), light, flecks(p, scale, seed))


# --- ground -------------------------------------------------------------------


def front(x, z):
    """1 where the camera stands, so nothing high grows there"""
    a = np.arctan2(x, z)
    return step(1.25, 0.75, np.abs(a))


def land(x, z):
    r = np.hypot(x, z)
    q = np.stack([x, 0 * x, z], 1).astype(F32)
    bank = step(6.9, 11.5, r) * (0.85 + 0.45 * drift(q, 0.33, 3.0)) * (1 - 0.72 * front(x, z))
    return (bank + 0.05 * drift(q, 1.1, 5.0) * step(6.4, 8.0, r)).astype(F32)


# From the blossom around the hill to the front
PATH = spline([DOOR + vec(0.55, 0, 0.55), (-4.15, 0, -1.6), (-4.0, 0, 0.6), (-3.0, 0, 2.6), (-0.8, 0, 3.6), (1.4, 0, 3.7)], 60)


def off_path(p):
    return np.min(np.hypot(p[:, None, 0] - PATH[None, :, 0], p[:, None, 2] - PATH[None, :, 2]), 1)


def lawn(p):
    c = tone(p, srgb("1f6656"), srgb("58a873"), 0.9)
    c = blend(c, srgb("8fcf7f"), 0.55 * step(0.2, 0.9, drift(p, 0.6, 7.0)))
    r = np.hypot(p[:, 0], p[:, 2])
    # Light falls into the middle, the wood around it lies in shade.
    c = blend(c, srgb("b9ec9a"), 0.32 * step(7.0, 1.5, r))
    c = blend(c, srgb("174b4d"), 0.75 * step(6.6, 12.0, r))
    trail = step(0.62, 0.22, off_path(p) + 0.10 * drift(p, 2.4, 9.0))
    return blend(c, srgb("d9cf9b"), 0.55 * trail)


ground = Ding("Lichtungsboden")
rings = np.concatenate([np.linspace(0.02, 6.4, 30), np.linspace(6.7, 13, 22), np.linspace(14, 34, 12)]).astype(F32)
turn = np.linspace(0, 2 * np.pi, 121, dtype=F32)
x, z = rings[:, None] * np.sin(turn), rings[:, None] * np.cos(turn)
flat = np.stack([x.reshape(-1), land(x.reshape(-1), z.reshape(-1)), z.reshape(-1)], 1)
v, t, n = sheet(flat.reshape(len(rings), len(turn), 3).astype(F32))
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
ground.put((v, t, n), mats["wiese"], lawn(v))
ground.done()


# --- planting -----------------------------------------------------------------


def in_hill(p, pad=0.0):
    q = p - HILL
    inside = np.zeros(len(p), bool)
    for c, r in BODIES + [((HEAD[0], 0, HEAD[2]), (0.95, 1, 0.95))]:
        inside |= np.hypot((q[:, 0] - c[0]) / (r[0] + pad), (q[:, 2] - c[2]) / (r[2] + pad)) < 1
    return inside


def disc(count, inner, outer):
    r = np.sqrt(rng.uniform(inner**2, outer**2, count))
    a = rng.uniform(0, 2 * np.pi, count)
    p = np.stack([r * np.sin(a), 0 * r, r * np.cos(a)], 1).astype(F32)
    p[:, 1] = land(p[:, 0], p[:, 2]) - 0.012
    return p


def free(p, trail=0.42, gate=1.0, pad=-0.05):
    return (off_path(p) > trail) & ~in_hill(p, pad) & (np.hypot(p[:, 0] - DOOR[0], p[:, 2] - DOOR[2]) > gate)


green = Ding("Lichtungsgras")
p = disc(21000, 0, 7.4)
p = p[free(p)]
r = np.hypot(p[:, 0], p[:, 2])
high = (0.05 + 0.07 * rng.random(len(p))) * (1 + 1.6 * step(5.9, 7.2, r) + 0.6 * flecks(p, 1.6, 3.0))
grass(green, mats["halm"], p, high, lawn(p) * rng.uniform(0.92, 1.32, (len(p), 1)), rng, 0.0135, base=0.72, tipped=1.45)
p = disc(6500, 7.2, 12.5)
grass(green, mats["halm"], p, rng.uniform(0.16, 0.42, len(p)), lawn(p) * rng.uniform(0.9, 1.4, (len(p), 1)), rng, 0.030, base=0.65, tipped=1.45)

small = flower_shape(5, 0.45, 0.42, 2, across=(-1, 0, 1), bead=(6, 4))
star = flower_shape(6, 0.25, 0.30, 2, across=(-1, 0, 1), bead=(6, 4))
drifts = [vec(5.9 * np.sin(a), 0, 5.9 * np.cos(a)) for a in np.arange(15) * 2 * np.pi / 15 + 0.15]
drifts += [HILL + vec(3.1 * np.sin(a), 0, 2.5 * np.cos(a)) for a in (2.4, 3.1, 3.9, 4.6)]
spots = np.concatenate([c + rng.normal(0, 1, (18, 3)) * vec(0.45, 0, 0.38) for c in drifts]).astype(F32)
spots[:, 1] = 0
spots = spots[free(spots, 0.5, 1.4, 0.1) & (np.hypot(spots[:, 0], spots[:, 2]) < 6.9)]
stem = rng.uniform(0.10, 0.26, len(spots))
lean = unit(np.stack([rng.normal(0, 0.25, len(spots)), np.ones(len(spots)), rng.normal(0.12, 0.25, len(spots))], 1))
tones = np.stack([srgb(c) for c in ("fff8e6", "ffd9ec", "bfe4ff", "ffe79c", "d9c4ff")])
kind = rng.integers(0, 5, len(spots))
for pick, (shape, shade_, mask) in ((kind % 2 == 0, small), (kind % 2 == 1, star)):
    strew(green, shape, mats["blüte"], tones[kind[pick]], (spots + lean * stem[:, None])[pick], axes(lean[pick], rng.uniform(0, 6, pick.sum())), rng.uniform(0.050, 0.095, pick.sum()), shade_, mask, loose=np.clip(stem[pick] * 3, 0.2, 0.8))
for a, b in zip(spots, spots + lean * stem[:, None]):
    v, t, n = tube(np.stack([a, a * 0.5 + b * 0.5 + vec(0.012, 0, 0.01), b]).astype(F32), 0.0045, 4)
    green.put((v, t, n), mats["halm"], srgb("4f9a62"), loose=np.clip(v[:, 1] * 3, 0, 0.8))


def mushroom(d, at, s, hue, spot, up=vec(0, 1, 0)):
    """A glowing cap on a pale foot"""
    turn_ = axes(np.asarray(up, F32)[None], np.zeros(1))[0]

    def put(shape, mat, color):
        v, t, n = shape
        d.put(((v @ turn_ + at).astype(F32), t, n @ turn_), mats[mat], color)

    path = spline([(0, -0.06 * s, 0), (0.02 * s, 0.10 * s, 0), (0, 0.22 * s, 0)], 7)
    put(tube(path, np.linspace(0.052, 0.034, 7) * s, 9), "fels", srgb("fff2dd"))
    u = np.linspace(0, 1, 9, dtype=F32)
    turn = np.linspace(0, 2 * np.pi, 17, dtype=F32)
    wide, tall = 0.16 * s * np.sin(u * np.pi / 2), 0.19 * s + 0.125 * s * np.cos(u * np.pi / 2)
    cap = np.stack([wide[:, None] * np.cos(turn), np.repeat(tall[:, None], 17, 1), wide[:, None] * np.sin(turn)], -1)
    v, t, n = sheet(cap.astype(F32))
    if (n * (v - vec(0, 0.19 * s, 0))).sum() < 0:
        t, n = t[:, ::-1], -n
    dots = np.sin(np.arctan2(v[:, 2], v[:, 0]) * 5 + 9 * v[:, 1] / s) * np.sin(30 * v[:, 1] / s)
    put((v, t, n), "zauber", blend(np.repeat(hue[None], len(v), 0), spot, step(0.55, 0.75, dots)))
    # The lamellae below
    under = np.stack([np.outer([1, 0.2], 0.16 * s * np.cos(turn)), np.full((2, 17), 0.19 * s), np.outer([1, 0.2], 0.16 * s * np.sin(turn))], -1)
    v, t, n = sheet(under.astype(F32))
    if n[:, 1].mean() > 0:
        t, n = t[:, ::-1], -n
    put((v, t, n), "fels", srgb("ffe9cf"))


GLOWS = [(srgb("6fe8d0"), srgb("e9fff4")), (srgb("ff9fc9"), srgb("fff0f6")), (srgb("ffd06f"), srgb("fff8dc"))]
for i, a in enumerate(np.arange(16) * 2 * np.pi / 16 + 0.2):
    far = 6.75 + 0.35 * np.sin(i * 2.3)
    at = vec(far * np.sin(a), 0, far * np.cos(a))
    if not free(at[None], 0.6, 1.9)[0]:
        continue
    hue, spot = GLOWS[i % 3]
    for k in range(3):
        q = at + vec(rng.normal(0, 0.20), 0, rng.normal(0, 0.16))
        q[1] = land(q[:1], q[2:])[0]
        mushroom(green, q, rng.uniform(0.7, 1.7), hue, spot, unit(vec(rng.normal(0, 0.12), 1, rng.normal(0, 0.12))))
green.done()


def fern(d, at, size, count=9, seed=0, hue=("2f8f63", "8fd97c"), rows_=16):
    """Fronds that bow out of one heart, each with two rows of small leaves"""
    rnd = np.random.default_rng(seed)
    parts, shades, loose = [], [], []
    for i in range(count):
        a = i * 2 * np.pi / count + rnd.normal(0, 0.15)
        out = vec(np.sin(a), 0, np.cos(a))
        long = size * rnd.uniform(0.8, 1.15)
        line = spline([vec(0, 0, 0), out * long * 0.25 + vec(0, long * 0.55, 0), out * long * 0.68 + vec(0, long * 0.72, 0), out * long * 1.02 + vec(0, long * 0.42, 0)], rows_ + 1)
        side = unit(np.cross(out, vec(0, 1, 0)))
        rows, faces, tint, move = [], [], [], []
        for k in range(1, rows_ + 1):
            u = k / rows_
            wide = long * 0.21 * np.sin(np.pi * min(0.10 + 0.88 * u, 1)) ** 0.8
            go = unit(line[k] - line[k - 1])
            for s in SIDES:
                b = len(rows)
                root, tip = line[k], line[k] * 0.45 + line[k - 1] * 0.55 + side * s * wide + go * wide * 0.45 - vec(0, wide * 0.20, 0)
                half = (root + tip) / 2 + vec(0, wide * 0.05, 0)
                broad = go * long * 0.64 / rows_
                rows += [root, half - broad, half + broad, tip]
                faces += [[b, b + 2, b + 1], [b + 1, b + 2, b + 3]] if s > 0 else [[b, b + 1, b + 2], [b + 1, b + 3, b + 2]]
                tint += [0.62, 0.92, 0.98, 1.22]
                move += [0.5 * u**1.5] * 3 + [0.5 * u**1.5 + 0.12]
        stalk_ = tube(line, np.linspace(0.012, 0.004, rows_ + 1) * long, 3)
        faces += [[a + len(rows) for a in f] for f in stalk_[1].tolist()]
        tint += [0.70] * len(stalk_[0])
        move += [0.5 * (i // 3 / rows_) ** 1.5 for i in range(3 * rows_ + 3)] + [0, 0.5]
        rows += list(stalk_[0])
        v = np.array(rows, F32)
        parts.append((v, np.array(faces), np.repeat(unit(out * 0.35 + vec(0, 1, 0))[None], len(v), 0).astype(F32)))
        shades.append(np.array(tint, F32) * rnd.uniform(0.85, 1.12))
        loose.append(np.array(move, F32))
    v, t, n = merge(parts)
    k = np.concatenate(shades)
    c = blend(np.repeat(srgb(hue[0])[None], len(v), 0), srgb(hue[1]), step(0.75, 1.2, k)) * k[:, None]
    d.put(((v + at).astype(F32), t, n), mats["blatt"], c, loose=np.concatenate(loose))


ferns = Ding("Lichtungsfarne")
for i, a in enumerate(np.arange(30) * 2 * np.pi / 30 + 0.05):
    far = 7.7 + 0.8 * np.sin(i * 1.9) + 1.2 * front(np.sin([a]), np.cos([a]))[0]
    at = vec(far * np.sin(a), 0, far * np.cos(a))
    at[1] = land(at[:1], at[2:])[0] - 0.02
    if np.hypot(at[0] - DOOR[0], at[2] - DOOR[2]) < 1.7:
        continue
    low = 1 - 0.35 * front(at[:1], at[2:])[0]
    fern(ferns, at, rng.uniform(0.75, 1.15) * low, 9, i)
for i in range(34):
    a, far = rng.uniform(0, 2 * np.pi), rng.uniform(9.5, 14)
    at = vec(far * np.sin(a), 0, far * np.cos(a))
    at[1] = land(at[:1], at[2:])[0] - 0.02
    fern(ferns, at, rng.uniform(0.8, 1.5) * (1 - 0.45 * front(at[:1], at[2:])[0]), 7, 60 + i, ("1f6f5c", "58b083"), 9)
ferns.done()


# --- trees --------------------------------------------------------------------


def bark(v, n):
    c = tone(v, srgb("4b3f55"), srgb("8f7480"), 2.4)
    moss = step(0.10, 0.75, n[:, 1] + 0.45 * drift(v, 2.6, 1.0) + 0.55 * step(1.6, 0.1, v[:, 1]))
    return blend(c, srgb("4fa273"), 0.85 * moss)


def forest_tree(name, wide, bend, seed):
    """A stout old trunk with roots. Its crown begins above the picture."""
    rnd = np.random.default_rng(seed)
    trunk = spline([(0, -0.4, 0), (0.10 * bend, 1.4, 0.05), (0.42 * bend, 3.6, -0.1), (0.30 * bend, 6.4, 0.1), (0.55 * bend, 9.0, 0)], 26)
    limbs = [(trunk, np.interp(np.linspace(0, 1, 26), [0, 0.12, 0.3, 1], [1.30, 0.92, 0.78, 0.42]) * wide)]
    for i in range(7):
        a = i * 2 * np.pi / 7 + rnd.uniform(-0.2, 0.2)
        out = vec(np.sin(a), 0, np.cos(a))
        far = wide * rnd.uniform(2.3, 3.4)
        line = spline([out * wide * 0.3 + vec(0, 1.0, 0), out * wide * 1.0 + vec(0, 0.38, 0), out * far + vec(0, -0.10, 0)], 10)
        limbs.append((line, np.linspace(0.55, 0.14, 10) * wide))
    tips = []
    for i, (at, long) in enumerate([(13, 2.6), (16, 3.0), (18, 2.5), (21, 2.7), (23, 2.2)]):
        a = i * 2.4 + rnd.uniform(-0.3, 0.3)
        out = vec(np.sin(a), 0, np.cos(a))
        line = spline([trunk[at], trunk[at] + out * long * 0.5 + vec(0, 0.35, 0), trunk[at] + out * long + vec(0, 0.95, 0)], 9)
        limbs.append((line, np.linspace(0.30, 0.09, 9) * wide))
        tips.append(line[-1])

    def field(p):
        d_ = None
        for path, radii in limbs:
            lo, hi = path.min(0) - 1.0, path.max(0) + 1.0
            near = np.all((p > lo) & (p < hi), 1)
            e = np.full(len(p), 0.8, F32)
            if near.any():
                e[near] = chain(p[near], path, radii, 0.02)
            d_ = e if d_ is None else join(d_, e, 0.16)
        a = np.arctan2(p[:, 2], p[:, 0]) + 0.35 * p[:, 1]
        return (d_ + 0.035 * wide * np.sin(a * 9 + 2 * drift(p, 1.5, seed)) * step(5.0, 1.0, p[:, 1]) + 0.03 * drift(p, 4.0, seed)) * 0.8

    d = Ding(name)
    every = np.concatenate([path for path, _ in limbs])
    d.sculpt(field, (every.min(0) - 0.9, every.max(0) + 0.9), 0.075, 5200, mats["rinde"], bark, reach=0.35, strength=0.8)
    cs = np.array([t_ + vec(0, 0.35, 0) for t_ in tips] + [trunk[-1] + vec(0, 0.7, 0), trunk[-1] + vec(-0.9, 0.0, 0.5)], F32)
    rs = np.array([(1.75, 0.95, 1.75)] * 5 + [(2.2, 1.5, 2.2), (1.7, 1.1, 1.7)], F32)
    crown(d, mats["blatt"], cs, rs, 900, [srgb("2f8462"), srgb("58b27a"), srgb("1f6a5c"), srgb("8fd48a")], rnd, 0.62, leaf_shape(0.36, 0.22, 0.2, 2), loose=0.6, inner=0.4)
    # Shelves of fungus and a few hanging leaves
    for i in range(5):
        a, y = rnd.uniform(-1.4, 1.4), rnd.uniform(0.7, 2.6)
        out = vec(np.sin(a), 0, np.cos(a))
        at = np.array([np.interp(y, trunk[:, 1], trunk[:, k]) for k in (0, 1, 2)], F32) + out * wide * 0.86
        v, t, n = egg_mesh(at, (0.20, 0.045, 0.20), 14, 7)
        d.put((v, t, n), mats["zauber"], [srgb("7fe6cf"), srgb("ffcf8f")][i % 2] * 0.9)
    d.done()


forest_tree("Waldbaum1", 0.62, 1.0, 11)
forest_tree("Waldbaum2", 0.48, -1.2, 23)
forest_tree("Waldbaum3", 0.80, 0.4, 37)

# Far trunks and crowns, only shapes in the haze
edge = Ding("Waldrand")
rnd = np.random.default_rng(90)
places = []
while len(places) < 52:
    a, far = rnd.uniform(0, 2 * np.pi), rnd.uniform(17.5, 27)
    at = vec(far * np.sin(a), 0, far * np.cos(a))
    if all(np.hypot(*(at - q)[[0, 2]]) > 2.1 for q in places):
        places.append(at)
crowns = []
for at in places:
    r = rnd.uniform(0.28, 0.62)
    foot = land(at[:1], at[2:])[0]
    lean_ = rnd.normal(0, 0.5, 2)
    path = spline([at + vec(0, foot - 0.4, 0), at + vec(lean_[0] * 0.3, 4, lean_[1] * 0.3), at + vec(lean_[0], 9.5, lean_[1])], 8)
    v, t, n = tube(path, np.interp(np.linspace(0, 1, 8), [0, 0.15, 1], [1.5, 1.0, 0.6]) * r, 8)
    edge.put((v, t, n), mats["rinde"], blend(np.repeat(srgb("35525c")[None], len(v), 0), srgb("4f8a7a"), step(3.0, 0.0, v[:, 1])))
    crowns.append(path[-1] - vec(0, rnd.uniform(0.2, 1.8), 0))
crown(edge, mats["blatt"], np.array(crowns, F32), np.full((len(crowns), 3), 1.0, F32) * vec(2.7, 1.7, 2.7), 2300, [srgb("2a7260"), srgb("3f9070"), srgb("1c5a55")], rnd, 0.95, leaf_shape(0.42, 0.2, 0.2, 2), loose=0.4, inner=0.5)
for i in range(70):
    a, far = rnd.uniform(0, 2 * np.pi), rnd.uniform(13.5, 22)
    at = vec(far * np.sin(a), 0, far * np.cos(a))
    s = rnd.uniform(0.5, 1.2) * (1 - 0.5 * front(at[:1], at[2:])[0])
    v, t, n = egg_mesh(at + vec(0, land(at[:1], at[2:])[0] + 0.15 * s, 0), (1.3 * s, 0.75 * s, 1.1 * s), 14, 8)
    v = v + 0.12 * s * drift(v, 2.0, i)[:, None] * n
    edge.put((v, t, n), mats["wiese"], blend(np.repeat(srgb("1f5a55")[None], len(v), 0), srgb("4f9c78"), step(0.0, 0.9, n[:, 1])))
edge.done()


# --- the Mossback Bear ----------------------------------------------------------


def body(p):
    d = None
    for i, (c, r) in enumerate(BODIES):
        e = egg(p, c, r)
        d = e if d is None else join(d, e, 0.20)
    # Something like a leg that is tucked in
    d = join(d, egg(p, (-1.75, 0.10, 1.10), (0.78, 0.66, 0.55)), 0.16)
    return d


def coat_(v, n):
    c = blend(np.repeat(MOSS[0][None], len(v), 0), MOSS[1], flecks(v, 1.5, 2.0))
    c = blend(c, MOSS[2], 0.75 * step(0.35, 0.95, n[:, 1] + 0.3 * drift(v, 1.3, 6.0)))
    c = blend(c, MOSS[3], 0.7 * step(0.55, 0.0, v[:, 1]))
    return blend(c, srgb("8a6f55"), 0.45 * step(0.30, 0.02, v[:, 1] + 0.10 * drift(v, 3.0, 8.0)))


back = Ding("Moosrücken")
rough = lambda p: (body(p) + 0.030 * drift(p, 2.2, 1.0) + 0.014 * drift(p, 6.0, 4.0)) * 0.85
shape = back.sculpt(rough, (vec(-3.1, -0.25, -2.2), vec(2.9, 2.3, 2.0)), 0.055, 11000, mats["wiese"], coat_, around(rough, lambda p: egg(p, HEAD, (0.85, 0.75, 0.85))), reach=0.30, strength=0.75)
v, t, n = shape
upward = lambda q: step(0.25, 0.9, q[:, 1])
p = scatter(rng, shape, 13000, lambda q: 0.55 + 0.45 * upward(q))
normal = unit(slope(rough, p))
keep = (normal[:, 1] > -0.15) & (p[:, 1] > 0.10)
p, normal = p[keep], normal[keep]
grass(back, mats["halm"], p - normal * 0.01, rng.uniform(0.05, 0.12, len(p)) * (0.7 + 0.5 * flecks(p, 1.3, 3.0)), coat_(p, normal) * rng.uniform(0.95, 1.35, (len(p), 1)), rng, 0.015, lean=0.8, base=0.75, tipped=1.45)


def on_back(x, z):
    """Highest point of the hill at a place"""
    ys = np.linspace(2.4, 0.0, 480, dtype=F32)
    hit = ys[np.argmax(rough(np.stack([0 * ys + x, ys, 0 * ys + z], 1).astype(F32)) < 0)]
    at = vec(x, hit, z)
    return at, unit(slope(rough, at[None]))[0]


# Clover, daisies, mushrooms and ferns, as on any other hill
p = scatter(rng, shape, 900, upward)
normal = unit(slope(rough, p))
p, normal = p[normal[:, 1] > 0.35][:240], normal[normal[:, 1] > 0.35][:240]
leaf, leaf_shade, leaf_tip = leaf_shape(0.42, 0.2, 0.25, 2)
many = np.repeat(np.arange(len(p)), 3)
go = unit(normal[many] + rng.normal(0, 0.9, (len(many), 3)))
strew(back, leaf, mats["blatt"], srgb("79c96b") * rng.uniform(0.75, 1.2, (len(many), 1)), p[many], axes(go, 0 * go[:, 0]), rng.uniform(0.07, 0.13, len(many)), leaf_shade, loose=0.08, tip=leaf_tip)
pick = rng.permutation(len(p))[:46]
v, shade_, mask = small
strew(back, v, mats["blüte"], tones[rng.integers(0, 5, len(pick))], p[pick] + normal[pick] * 0.09, axes(unit(normal[pick] + rng.normal(0, 0.2, (len(pick), 3))), rng.uniform(0, 6, len(pick))), rng.uniform(0.05, 0.085, len(pick)), shade_, mask, loose=0.3)
for i, (x, z, s) in enumerate([(-2.05, 0.75, 1.5), (-2.25, 0.60, 1.0), (0.55, -1.15, 1.6), (0.80, -1.05, 1.1), (1.75, -0.55, 1.2), (-0.55, 1.15, 1.0)]):
    at, up = on_back(x, z)
    mushroom(back, at, s, *GLOWS[(i // 2) % 3], unit(up * 0.6 + vec(0, 0.7, 0)))
for i, (x, z, s) in enumerate([(-1.55, -0.75, 0.62), (0.15, -1.25, 0.50), (1.60, 0.35, 0.40), (-2.35, -0.05, 0.42), (0.10, 1.20, 0.36)]):
    at, _ = on_back(x, z)
    fern(back, at - vec(0, 0.02, 0), s, 8, 200 + i)
# A young birch rises and sinks with every breath.
at, _ = on_back(-0.95, -0.55)
path = spline([at - vec(0, 0.08, 0), at + vec(0.05, 0.42, 0), at + vec(-0.02, 0.92, 0.02)], 12)
back.put(tube(path, np.linspace(0.036, 0.016, 12), 8), mats["filz"], blend(np.repeat(srgb("f3ead9")[None], 12 * 8, 0), srgb("6b5a5e"), np.repeat(np.arange(12) % 3 == 1, 8) * 0.55) if len(tube(path, 0.02, 8)[0]) == 96 else srgb("f3ead9"))
cs = at + np.array([(0, 0.92, 0), (0.16, 0.76, 0.05), (-0.17, 0.74, 0), (0, 0.80, -0.14)], F32)
crown(back, mats["blatt"], cs, np.array([(0.24, 0.24, 0.24), (0.18, 0.16, 0.18), (0.18, 0.16, 0.18), (0.17, 0.15, 0.17)], F32), 190, [srgb("a8e07a"), srgb("d3f29a"), srgb("7fc968")], rng, 0.13, loose=0.5, inner=0.3)
back.done()


def skull(p):
    d = egg(p, (0, 0, 0), (0.80, 0.68, 0.74))
    for s in SIDES:
        d = join(d, egg(p, (s * 0.40, -0.18, 0.34), (0.42, 0.36, 0.40)), 0.14)
    return d


snout = lambda p: join(egg(p, (0, -0.19, 0.80), (0.37, 0.27, 0.40)), egg(p, (0, -0.32, 0.72), (0.31, 0.17, 0.34)), 0.08)


def press_on(field, x, y, level=0.0):
    """Where the face is, seen from the front"""
    z = np.linspace(1.6, 0.0, 700, dtype=F32)
    return vec(x, y, z[np.argmax(field(np.stack([0 * z + x, 0 * z + y, z], 1).astype(F32)) < level)])


head = Ding("Mooskopf")
face = lambda p: (skull(p) + 0.020 * drift(p, 3.4, 2.0) + 0.008 * drift(p, 9.0, 4.0)) * 0.9


def cheeks(v, n):
    c = blend(np.repeat(MOSS[0][None], len(v), 0), MOSS[1], flecks(v, 2.0, 2.0))
    c = blend(c, MOSS[2], 0.7 * step(0.30, 0.95, n[:, 1] + 0.3 * drift(v, 2.0, 6.0)))
    # Around the muzzle his own warm fur shows.
    near = np.linalg.norm((v - vec(0, -0.14, 0.72)) / vec(0.66, 0.44, 0.50), axis=1)
    return blend(c, srgb("a98a62"), 0.9 * step(1.12, 0.72, near + 0.10 * drift(v, 5, 1.0)))


shape = head.sculpt(face, (vec(-1.0, -0.85, -0.95), vec(1.0, 0.85, 1.0)), 0.034, 5200, mats["wiese"], cheeks, around(face, snout), reach=0.16, strength=0.75)
muzzle = lambda p: snout(p) + 0.006 * drift(p, 9.0, 3.0)
head.sculpt(muzzle, (vec(-0.5, -0.6, 0.3), vec(0.5, 0.2, 1.35)), 0.020, 2600, mats["plüsch"], lambda v, n: blend(np.repeat(srgb("caa777")[None], len(v), 0), srgb("f0d9ae"), step(-0.05, 0.6, n[:, 2] - 0.4 * n[:, 1])), around(muzzle, face), reach=0.12, strength=0.6)
v, t, n = egg_mesh((0, -0.065, 1.150), (0.150, 0.105, 0.085), 26, 14)
v[:, 0] *= 1 - 0.35 * step(0.02, -0.12, v[:, 1] + 0.065)
head.put((v, t, n), mats["lack"], srgb("43313a"))
v, t, n = egg_mesh((-0.045, -0.020, 1.215), (0.040, 0.020, 0.014), 12, 6)
head.put((v, t, n), mats["filz"], srgb("9b8a94"))
# A smile under the nose and two eyes that are fast asleep
line = [press_on(muzzle, x, y) + vec(0, 0, 0.004) for x, y in [(-0.20, -0.255), (-0.13, -0.315), (-0.05, -0.300), (0, -0.245), (0.05, -0.300), (0.13, -0.315), (0.20, -0.255)]]
head.put(tube(spline(line, 34), 0.011, 7), mats["filz"], srgb("5b4038"))
head.put(tube(spline([press_on(muzzle, 0, -0.245) + vec(0, 0, 0.004), press_on(muzzle, 0, -0.16) + vec(0, 0, 0.004)], 8), 0.010, 7), mats["filz"], srgb("5b4038"))
for s in SIDES:
    arc = [press_on(face, s * (0.355 + dx), 0.150 + dy) + vec(0, 0, 0.010) for dx, dy in [(-0.135, 0.035), (-0.075, -0.022), (0, -0.040), (0.075, -0.018), (0.135, 0.040)]]
    line = spline(arc, 24)
    head.put(tube(line, 0.019 * np.sin(np.linspace(0.35, np.pi - 0.35, 24)) ** 0.5, 8), mats["filz"], srgb("3c2a30"))
    for k, (dx, dy) in zip((4, 9, 14, 19), [(-0.045, -0.050), (-0.018, -0.066), (0.018, -0.066), (0.048, -0.048)]):
        tip = line[k] + vec(dx, dy, 0.045)
        head.put(tube(np.stack([line[k], (line[k] + tip) / 2 - vec(0, 0.008, 0), tip]).astype(F32), np.array([0.010, 0.008, 0.003], F32), 5), mats["filz"], srgb("3c2a30"))
    # A brow of thick moss
    brow = spline([press_on(face, s * (0.36 + dx), 0.300 + dy) for dx, dy in [(-0.15, -0.012), (0, 0.030), (0.15, -0.020)]], 12)
    head.put(tube(brow, 0.050 * np.sin(np.linspace(0.3, np.pi - 0.3, 12)) ** 0.7, 9), mats["wiese"], srgb("5fae5c"))
p = scatter(rng, shape, 2400, lambda q: step(-0.05, 0.4, q[:, 1]) * step(0.62, 0.35, q[:, 2]))
normal = unit(slope(face, p))
grass(head, mats["halm"], p - normal * 0.01, rng.uniform(0.045, 0.10, len(p)), cheeks(p, normal) * rng.uniform(0.95, 1.35, (len(p), 1)), rng, 0.013, lean=0.9, base=0.75, tipped=1.45)
for i, (x, y, z, s) in enumerate([(0.16, 0.655, 0.12, 0.10), (0.02, 0.665, 0.18, 0.075), (-0.10, 0.66, 0.08, 0.09)]):
    v, shade_, mask = small
    strew(head, v, mats["blüte"], [srgb("fff8e6"), srgb("ffd9ec"), srgb("ffe79c")][i], vec(x, y + 0.05, z)[None], axes(unit(vec(x * 0.6, 1, 0.55))[None], np.array([i * 1.0])), np.array([s]), shade_, mask, loose=0.2)
fern(head, vec(-0.30, 0.56, -0.18), 0.34, 7, 301)
head.done()

ear = Ding("Moosohr")
lobe = lambda p: cut(egg(p, (0, 0.17, 0), (0.235, 0.245, 0.125)), egg(p, (0, 0.185, 0.115), (0.150, 0.160, 0.075)), 0.04) + 0.008 * drift(p, 8, 1.0)
inner = lambda v: np.linalg.norm((v - vec(0, 0.185, 0.10)) / vec(0.175, 0.185, 0.12), axis=1)
shape = ear.sculpt(lobe, (vec(-0.32, -0.12, -0.2), vec(0.32, 0.5, 0.2)), 0.017, 1500, mats["plüsch"], lambda v, n: blend(blend(np.repeat(MOSS[0][None], len(v), 0), MOSS[1], flecks(v, 5.0, 2.0)), srgb("c99a7c"), step(1.05, 0.85, inner(v))), reach=0.08)
p = scatter(rng, shape, 420, lambda q: step(-0.02, -0.06, q[:, 2]) + step(0.30, 0.38, q[:, 1]))
grass(ear, mats["halm"], p, rng.uniform(0.04, 0.08, len(p)), MOSS[1] * rng.uniform(0.9, 1.4, (len(p), 1)), rng, 0.012, lean=0.8, base=0.75, tipped=1.4)
ear.done()

paws = Ding("Moospfoten")


def paw(at, yaw, s=1.0, sole=False):
    c, k = np.cos(yaw), np.sin(yaw)
    turn_ = np.array([[c, 0, -k], [0, 1, 0], [k, 0, c]], F32)
    local = lambda p: (p - vec(*at)) @ turn_.T / s
    if sole:
        f = lambda p: egg(local(p), (0, 0, 0), (0.33, 0.40, 0.17)) * s
    else:
        f = lambda p: join(egg(local(p), (0, 0, 0), (0.33, 0.20, 0.44)), egg(local(p), (0, 0.10, -0.40), (0.32, 0.26, 0.42)), 0.10) * s
    rough_ = lambda p: f(p) + 0.010 * drift(p, 6, 2.0)
    box_ = (vec(*at) - vec(0.95, 0.5, 0.95), vec(*at) + vec(0.95, 0.65, 0.95))
    paws.sculpt(rough_, box_, 0.030, 1700, mats["wiese"], lambda v, n: blend(blend(np.repeat(srgb("6f9a5c")[None], len(v), 0), srgb("a98a62"), step(0.30, 0.05, v[:, 1] - at[1] + 0.08 * drift(v, 5, 3.0))), MOSS[1], 0.6 * step(0.4, 0.95, n[:, 1])), reach=0.12)

    def put(shape, mat, color):
        v, t, n = shape
        paws.put(((v * s) @ turn_ + vec(*at), t, n @ turn_), mats[mat], color)

    if sole:
        put(egg_mesh((0, -0.09, 0.145), (0.175, 0.145, 0.050), 20, 10), "filz", srgb("c98f86"))
    for i in range(4):
        x = (i - 1.5) * 0.145
        if sole:
            put(egg_mesh((x * 0.98, 0.17 - 0.75 * x * x * 2, 0.130), (0.060, 0.070, 0.042), 14, 8), "filz", srgb("d9a398"))
        else:
            put(egg_mesh((x, -0.09, 0.395 - 1.1 * x * x), (0.036, 0.034, 0.085), 12, 8), "fels", srgb("f6ead2"))


paw((1.02, 0.15, 2.02), 0.12)
paw((2.42, 0.15, 1.92), 0.62)
paw((-1.72, 0.36, 1.66), 0.05, 1.0, True)
paws.done()


# A blanket of big leaves hides his face until he sighs in his sleep. The stalk is
# the origin, the leaf points to +z and its upper side to +y.
d = Ding("Decklaub")
u = np.linspace(0, 1, 23, dtype=F32)
path = np.stack([0 * u, 0.10 * np.sin(np.pi * u) - 0.10 * u**2, u * 0.98], 1)
wide = 0.335 * np.sin(np.pi * np.clip(0.03 + 0.965 * u**0.85, 0, 1)) ** 0.75 * (1 + 0.05 * np.sin(u * 40))
v, t, n = tube(path, wide, 18, flat=0.045, hint=vec(0, 1, 0))
v[:, 1] -= 0.55 * v[:, 0] ** 2
across = np.abs(v[:, 0])
ribs = np.maximum(np.exp(-((across / 0.016) ** 2)), 0.6 * np.exp(-((((v[:, 2] - 0.75 * across) * 8.5 % 1) - 0.5) / 0.14) ** 2))
d.put((v, t, n), mats["blatt"], blend(blend(np.repeat(srgb("4f9a4f")[None], len(v), 0), srgb("9ccf62"), step(0.05, 0.9, v[:, 2] + 0.25 * drift(v, 4, 1.0))), srgb("d6eea0"), 0.65 * ribs))
d.put(tube(spline([(0, 0.0, 0.05), (0, 0.0, -0.05), (0.02, 0.03, -0.16)], 7), np.linspace(0.016, 0.022, 7), 7), mats["blatt"], srgb("8a9a4f"))
d.done()


# --- giant flowers ----------------------------------------------------------------

petal("Riesenblatt1", 1.00, 0.34, srgb("ffd98a"), srgb("ff86b4"), srgb("ffdbe9"), mats, 2.0, srgb("e2487f"))
petal("Riesenblatt2", 1.06, 0.255, srgb("eefaff"), srgb("7cb8ff"), srgb("c9b6ff"), mats, 6.0, srgb("4a7fe0"))
petal("Riesenblatt3", 0.94, 0.40, srgb("ff9a4a"), srgb("ffd55f"), srgb("fff4b8"), mats, 8.0, srgb("f08a3c"))
for i, (glow, rim) in enumerate([("ffe07a", "ffb24f"), ("fff6c9", "ffd25f"), ("ff9fbf", "ff6f8f")]):
    d = Ding(f"Riesenkelch{i + 1}")
    v, t, n = egg_mesh((0, 0, 0.045), (0.245, 0.245, 0.120), 30, 14)
    d.put((v, t, n), mats["zauber"], blend(np.repeat(srgb(rim)[None], len(v), 0), srgb(glow), step(0.20, 0.06, np.hypot(v[:, 0], v[:, 1]))))
    for k in range(46):
        a, r = k * 2.39996, 0.225 * np.sqrt((k + 0.5) / 46)
        v, t, n = egg_mesh((np.cos(a) * r, np.sin(a) * r, 0.045 + 0.120 * np.sqrt(max(1 - (r / 0.245) ** 2, 0))), (0.019,) * 3, 7, 5)
        d.put((v, t, n), mats["zauber"], srgb(glow) * (1.15 - 0.4 * (k % 2)))
    # Green cup and the end of the stem
    cup = lambda p: egg(p, (0, 0, -0.10), (0.215, 0.215, 0.165)) + 0.006 * drift(p, 9, 1.0)
    d.sculpt(cup, (vec(-0.3, -0.3, -0.34), vec(0.3, 0.3, 0.12)), 0.022, 700, mats["filz"], srgb("5fae5c"))
    d.done()

stalk = Ding("Riesenstiel")
line = spline([(0, -0.10, 0), (-0.13, 0.85, -0.04), (0.07, 1.75, -0.10), (0.0, 2.42, 0.02), (0.0, 2.62, 0.26), (0.0, 2.54, 0.46)], 34)
v, t, n = tube(line, np.interp(np.linspace(0, 1, 34), [0, 0.1, 0.8, 1], [0.135, 0.100, 0.070, 0.060]), 12)
stalk.put((v, t, n), mats["filz"], blend(np.repeat(srgb("2f7f58")[None], len(v), 0), srgb("86cf72"), step(0.0, 2.3, v[:, 1])))
for a, y, long, up in [(1.2, 0.35, 1.00, 0.55), (-1.5, 0.62, 0.92, 0.65), (3.0, 0.18, 0.75, 0.40), (0.1, 1.22, 0.55, 0.50)]:
    out = vec(np.sin(a), 0, np.cos(a))
    foot = np.array([np.interp(y, line[:26, 1], line[:26, k]) for k in (0, 1, 2)], F32)
    path = spline([foot, foot + out * long * 0.42 + vec(0, long * up, 0), foot + out * long * 0.82 + vec(0, long * up * 0.85, 0), foot + out * long * 1.15 + vec(0, long * up * 0.25, 0)], 18)
    u = np.linspace(0, 1, 18)
    v, t, n = tube(path, 0.215 * long * np.sin(np.pi * np.clip(0.04 + 0.95 * u, 0, 1)) ** 0.85, 12, flat=0.10, hint=vec(0, 1, 0) - out * 0.3)
    far = np.linalg.norm(v - foot, axis=1) / (long * 1.3)
    stalk.put((v, t, n), mats["blatt"], blend(np.repeat(srgb("2f8a5c")[None], len(v), 0), srgb("9fe08a"), step(0.1, 0.9, far)), loose=np.clip(0.5 * far**1.5, 0, 0.5))
stalk.done()


# --- the blossom that leads back -----------------------------------------------------

# Seen through it: the Heart Tree on its island, small and pink. Middle at the origin.
view = Ding("Heimblick")
bowl = lambda p: np.maximum(np.abs(egg(p, (0, 0, 0.06), (0.90, 0.90, 0.92))) - 0.020, p[:, 2] - 0.02)


def evening(v, n):
    inside = (n * -v).sum(1) > 0
    r = np.hypot(v[:, 0] / 1.05, (v[:, 1] - 0.10) / 0.92)
    c = blend(np.repeat(srgb("fff0d6")[None], len(v), 0), srgb("ffb3cf"), step(0.05, 0.42, r))
    c = blend(c, srgb("a978d8"), step(0.36, 0.76, r))
    c = blend(c, srgb("5a489c"), step(0.70, 0.95, r))
    return np.where(inside[:, None], c, tone(v, srgb("2f7d55"), srgb("62b56c"), 4.0, 7.0))


view.sculpt(bowl, (vec(-0.98, -0.98, -0.98), vec(0.98, 0.98, 0.10)), 0.030, 4200, mats["blatt"], evening, strength=0.0)
v, t, n = egg_mesh((0, 0.12, -0.76), (0.40, 0.42, 0.03), 26, 12)
view.put((v, t, n), mats["zauber"], srgb("ffe9c9"))
isle = lambda p: join(egg(p, (0, -0.40, -0.48), (0.48, 0.09, 0.22)), rod(p, (0, -0.46, -0.48), (0.02, -0.74, -0.48), 0.26, 0.04), 0.08) - 0.015 * drift(p, 7, 2.0)
view.sculpt(isle, (vec(-0.7, -0.9, -0.85), vec(0.7, -0.2, -0.15)), 0.026, 1100, mats["wiese"], lambda v, n: np.where(n[:, 1:2] > 0.35, srgb("8fd6a0"), srgb("8a74b4")))
for s in SIDES:
    path = spline([(0.02 * s, -0.34, -0.46), (0.05 * s, -0.12, -0.46), (0.21 * s, 0.10, -0.46), (0.17 * s, 0.26, -0.46), (0.02 * s, 0.17, -0.46)], 18)
    view.put(tube(path, np.linspace(0.055, 0.020, 18), 8), mats["rinde"], srgb("8e5f74"))
    for k, (at, go) in enumerate([(9, (0.20, 0.06, 0.03)), (12, (0.14, 0.16, -0.03)), (14, (0.03, 0.18, 0.02))]):
        tip = path[at] + vec(go[0] * s, go[1], go[2])
        view.put(tube(spline([path[at], (path[at] + tip) / 2 + vec(0, 0.015, 0), tip], 6), np.linspace(0.020, 0.009, 6), 6), mats["rinde"], srgb("8e5f74"))
        for j in range(4):
            q = tip + rng.normal(0, 0.045, 3)
            v, t, n = egg_mesh(q, (0.075, 0.066, 0.06), 11, 7)
            view.put((v, t, n), mats["blüte"], [srgb("ff9fc4"), srgb("ffc9de"), srgb("cdb0ff")][(k + j) % 3])
heart = lambda p: heart_field(p, (0, 0.08, -0.44), 0.15, 0.06)
view.sculpt(heart, (vec(-0.13, -0.05, -0.55), vec(0.13, 0.21, -0.33)), 0.010, 500, mats["zauber"], srgb("ff6f9f"), size=0.05)
view.done()

# It grows out of a mossy bank. Foot at the origin, the blossom looks to +z.
bed = Ding("Torbett")
hollow = lambda p: egg(p, (0, 0.98, 0.05), (0.97, 0.97, 0.98))
mound = lambda p: cut(join(egg(p, (0, 0.10, -0.62), (1.65, 1.35, 0.80)), egg(p, (0.0, -0.10, -0.05), (1.55, 0.22, 0.75)), 0.25), hollow(p), 0.06) + 0.035 * drift(p, 2.2, 3.0)
shape = bed.sculpt(mound, (vec(-1.9, -0.3, -1.7), vec(1.9, 1.75, 1.0)), 0.050, 4200, mats["wiese"], lambda v, n: blend(tone(v, MOSS[3], MOSS[1], 1.6), MOSS[2], 0.6 * step(0.4, 0.95, n[:, 1])), reach=0.25, strength=0.7)
p = scatter(rng, shape, 2600, lambda q: step(-0.05, 0.1, q[:, 1]))
normal = unit(slope(mound, p))
keep = (normal[:, 1] > 0.1) & (hollow(p) > 0.05) & ~((np.abs(p[:, 0]) < 0.75) & (p[:, 2] > -0.1))
p = p[keep]
grass(bed, mats["halm"], p, rng.uniform(0.06, 0.16, len(p)), MOSS[1] * rng.uniform(0.7, 1.3, (len(p), 1)), rng, 0.016, lean=0.7, base=0.7, tipped=1.45)
for s in SIDES:
    for k, (a, long) in enumerate([(1.25, 1.35), (0.75, 1.05), (1.9, 1.5)]):
        out = vec(np.sin(a) * s, 0, np.cos(a) * 0.8)
        foot = vec(0.85 * s, 0.05, -0.25)
        path = spline([foot, foot + out * long * 0.35 + vec(0, long * 0.62, 0), foot + out * long * 0.75 + vec(0, long * 0.70, 0), foot + out * long * 1.05 + vec(0, long * 0.36, 0)], 16)
        u = np.linspace(0, 1, 16)
        v, t, n = tube(path, 0.23 * long * np.sin(np.pi * np.clip(0.05 + 0.94 * u, 0, 1)) ** 0.8, 12, flat=0.10, hint=vec(0, 1, 0) - out * 0.4)
        far = np.linalg.norm(v - foot, axis=1) / (long * 1.2)
        bed.put((v, t, n), mats["blatt"], blend(np.repeat(srgb("2b7a55")[None], len(v), 0), srgb("8fd884"), step(0.1, 0.95, far)), loose=np.clip(0.35 * far**1.5, 0, 0.35))
for i, (x, z, s) in enumerate([(1.35, 0.30, 1.3), (1.55, 0.10, 0.9), (-1.30, 0.34, 1.1)]):
    mushroom(bed, vec(x, 0.02, z), s, *GLOWS[1])
bed.done()

export(HERE.parents[1] / "assets/lichtung/Lichtung.glb", HERE / "Lichtung.blend", uv=False)
