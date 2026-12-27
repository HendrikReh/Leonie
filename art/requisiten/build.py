"""Things in the garden and on the island that move or react.
Rebuild with Blender -b --factory-startup --python art/requisiten/build.py

Every node has its origin where the game holds it. Parts such as "Falter.Falter.L"
flutter by themselves, see src/props.rs.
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
    chain,
    crown,
    crystal,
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
    rock,
    rod,
    settle,
    sheet,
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
rng = np.random.default_rng(77)
KINDS = {"filz": 0.95, "strick": 0.95, "leinen": 0.9, "holz": 0.6, "quer": 0.6, "papier": 0.7, "rinde": 0.95, "wiese": 0.95, "fels": 0.9, "halm": 0.7, "blatt": 0.6, "blüte": 0.85, "lack": 0.25, "zauber": 0.3, "kristall": 0.1, "glasur": 0.2}
mats = {name: paint(name, roughness=rough) for name, rough in KINDS.items()}
SIDES = (-1, 1)
GOLD, ROSE, PINK, WHITE = srgb("ffc445"), srgb("ffa9c6"), srgb("f0588c"), srgb("fff5e6")
LEAF, FRESH = srgb("3f9a5c"), srgb("8ccf5f")
leaf, leaf_shade, leaf_tip = leaf_shape(0.30, 0.25, 0.30, 5)


def box_field(p, c, half, r, turn=None):
    q = p - vec(*c)
    if turn is not None:
        q = q @ np.asarray(turn, F32).T
    q = np.abs(q) - (vec(*half) - r)
    return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - r


def leaves(d, items, mat="blatt", loose=0.0):
    """(place, direction, length, colour) per leaf"""
    p = np.array([i[0] for i in items], F32)
    go = np.array([i[1] for i in items], F32)
    strew(d, leaf, mats[mat], np.array([i[3] for i in items], F32), p, axes(go, np.array([i[4] if len(i) > 4 else 0.0 for i in items])), [i[2] for i in items], leaf_shade, loose=loose, tip=leaf_tip * (1 if loose else 0))


# --- hearts and stars -----------------------------------------------------------


def heart_ring(s, y=0.0, z=0.0, n=60):
    """Outline of heart_field, `s` wide"""
    a = np.linspace(0, 2 * np.pi, n)
    way = np.stack([np.sin(a), np.cos(a), 0 * a], 1)
    r = np.zeros(n)
    for _ in range(60):
        r += 0.4 * np.maximum(-heart_field((way * r[:, None]).astype(F32), (0, 0, 0), 1.0, 1e-3), 0) + 0.0
        inside = heart_field((way * (r[:, None] + 0.012)).astype(F32), (0, 0, 0), 1.0, 1e-3) < 0.0011
        r = np.where(inside, r + 0.012, r)
    line = way * r[:, None] * s
    return (line + vec(0, y, z)).astype(F32)


def plump_heart(p, s, thick):
    return heart_field(p, (0, 0, 0), s, thick)


def heart_gem(name, s, layers, frame_color):
    d = Ding(name)
    for size, z, thick, mat, c in layers:
        f = lambda p: heart_field(p, (0, 0, z), s * size, thick * s)
        box = (vec(-0.62, -0.62, -0.3) * s, vec(0.62, 0.62, 0.45) * s)
        shine = lambda v, n: blend(np.repeat((c * 0.72)[None], len(v), 0), np.minimum(c * 1.25 + 0.06, 1), step(-0.35, 0.45, (v[:, 1] - 0.4 * v[:, 0]) / s))
        d.sculpt(f, box, 0.022 * s, 2600, mats[mat], shine, strength=0.3)
    ringed = heart_ring(s * 1.02, 0.0)
    d.put(tube(ringed, 0.036 * s, 9), mats["lack"], frame_color)
    for i in range(0, 59, 5):
        d.put(egg_mesh(ringed[i] + vec(0, 0, 0.02 * s), (0.050 * s, 0.050 * s, 0.050 * s), 12, 8), mats["lack"], WHITE)
    return d


heart_gem("Herzstein", 1.15, [(0.98, 0.0, 0.17, "zauber", srgb("4fb4f5")), (0.66, 0.085, 0.16, "zauber", srgb("ff5f9e")), (0.32, 0.165, 0.13, "zauber", srgb("fff0c9"))], GOLD).done()
d = heart_gem("Baumherz", 1.22, [(0.98, 0.0, 0.19, "zauber", srgb("ff4f8f")), (0.64, 0.10, 0.16, "zauber", srgb("ffb84a")), (0.36, 0.18, 0.12, "zauber", srgb("fff3d8"))], srgb("ffd98a"))
d.done()
# Winged heart that marks something to discover
d = heart_gem("Flügelherz", 0.34, [(0.98, 0.0, 0.18, "zauber", PINK), (0.55, 0.10, 0.14, "zauber", srgb("ffd2df"))], GOLD)
d.done()
for s, side in ((-1, "L"), (1, "R")):
    d = Ding(f"Flügelherz.Flügel.{side}", (s * 0.14, 0.05, 0))
    for k, (tilt, long) in enumerate([(0.62, 0.25), (0.22, 0.21), (-0.18, 0.15)]):
        go = vec(s * np.cos(tilt), np.sin(tilt), 0)
        strew(d, leaf, mats["filz"], WHITE, vec(s * 0.13, 0.05 - 0.02 * k, 0.01 * k)[None], axes(go[None], np.zeros(1)), [long], 0.80 + 0.2 * leaf_shade)
    d.done()


def star_field(p, r, thick, points=5):
    a = np.arctan2(p[:, 0], p[:, 1])
    k = np.pi / points
    a = np.abs((a + k) % (2 * k) - k)
    q = np.hypot(p[:, 0], p[:, 1])
    x, y = q * np.sin(a), q * np.cos(a)
    # Straight flank from the tip to the inner corner
    tip, inner = np.array([0.0, r]), 0.50 * r * np.array([np.sin(k), np.cos(k)])
    e = inner - tip
    out = np.array([-e[1], e[0]]) / np.linalg.norm(e)
    if out @ np.array([1.0, 1.0]) < 0:
        out = -out
    d = (x - tip[0]) * out[0] + (y - tip[1]) * out[1]
    puff = np.sqrt(np.clip(-d / (0.40 * r), 0, 1))
    return np.where(d < 0, np.abs(p[:, 2]) - thick * puff, np.hypot(d, np.abs(p[:, 2]))) * 0.55


def star(name, r, body, light, face):
    d = Ding(name)
    f = lambda p: star_field(p, r * 1.06, 0.40 * r) - 0.05 * r
    d.sculpt(f, (vec(-1.3, -1.3, -0.6) * r, vec(1.3, 1.3, 0.6) * r), 0.045 * r, 3200, mats["zauber"], lambda v, n: blend(np.repeat(body[None], len(v), 0), light, step(0.05, 0.9, np.hypot(v[:, 0], v[:, 1]) / r)), strength=0.25)
    if face:
        z = 0.42 * r
        for s in SIDES:
            d.put(egg_mesh((s * 0.17 * r, 0.05 * r, z), (0.052 * r, 0.085 * r, 0.04 * r), 14, 9), mats["lack"], srgb("4a2a3f"))
            d.put(egg_mesh((s * 0.17 * r - 0.015 * r, 0.085 * r, z + 0.036 * r), (0.019 * r, 0.023 * r, 0.012 * r), 8, 5), mats["filz"], WHITE)
            d.put(egg_mesh((s * 0.30 * r, -0.06 * r, z - 0.035 * r), (0.062 * r, 0.040 * r, 0.02 * r), 12, 6), mats["filz"], srgb("ff9f8f"))
        a = np.linspace(-1, 1, 12)
        d.put(tube(np.stack([0.085 * r * a, -0.075 * r + 0.035 * r * a**2, 0 * a + z + 0.02 * r], 1).astype(F32), 0.013 * r, 6), mats["lack"], srgb("4a2a3f"))
    d.done()


star("Sternenstaub", 0.50, srgb("ffb92e"), srgb("ffe98a"), True)
star("Sternchen", 0.24, srgb("ffc23a"), srgb("ffec9f"), True)

# --- apple --------------------------------------------------------------------


def apple(name, r, mat):
    d = Ding(name)

    def f(p):
        a = np.arctan2(p[:, 2], p[:, 0])
        q = np.hypot(p[:, 0], p[:, 2])
        body = np.hypot((q - 0.36 * r) / 0.66, p[:, 1] / 0.86) - r * (1 + 0.035 * np.cos(5 * a) * step(0.2 * r, -0.9 * r, p[:, 1]))
        return body * 0.6

    def skin(v, n):
        red = np.repeat(srgb("dd2338")[None], len(v), 0)
        a = np.arctan2(v[:, 2], v[:, 0])
        streak = step(-0.2, 0.9, np.sin(a * 23 + 3 * np.sin(v[:, 1] / r * 3)) * 0.4 + 0.3 * drift(v / r, 3, 2))
        c = blend(red, srgb("ff7048"), 0.5 * streak)
        return blend(c, srgb("ffd15c"), 0.8 * step(0.42, 0.95, v[:, 1] / r) * step(0.8, 0.2, np.hypot(v[:, 0], v[:, 2]) / r))

    b = 1.25 * r
    d.sculpt(f, (vec(-b, -b, -b), vec(b, b, b)), 0.055 * r, 2400, mats[mat], skin, strength=0.5)
    d.put(tube(spline([(0, 0.45 * r, 0), (0.03 * r, 0.85 * r, 0), (0.14 * r, 1.22 * r, 0.03 * r)], 10), np.linspace(0.055, 0.075, 10) * r, 7), mats["rinde"], srgb("7a4a35"))
    leaves(d, [(vec(0.06, 0.95, 0) * r, vec(0.85, 0.45, 0.25), 0.95 * r, LEAF, 0.0), (vec(0.05, 0.92, 0) * r, vec(-0.7, 0.4, 0.4), 0.6 * r, FRESH, 0.0)])
    d.done()


apple("Apfel", 0.24, "glasur")
apple("Zauberapfel", 0.38, "zauber")

# --- butterflies ----------------------------------------------------------------


def butterfly(name, tones):
    d = Ding(name)
    dark = srgb("4a2f52")
    body = lambda p: chain(p, [(0, -0.30, 0), (0, -0.05, 0), (0, 0.14, 0), (0, 0.27, 0.01)], [0.030, 0.050, 0.055, 0.065], 0.012)
    d.sculpt(body, (vec(-0.12, -0.38, -0.12), vec(0.12, 0.38, 0.12)), 0.014, 900, mats["filz"], lambda v, n: blend(np.repeat(dark[None], len(v), 0), tones[0], 0.7 * step(0.2, 0.8, np.sin(v[:, 1] * 75)) * step(0.1, 0.02, v[:, 1])))
    for s in SIDES:
        line = spline([(s * 0.02, 0.31, 0.02), (s * 0.07, 0.45, 0.05), (s * 0.16, 0.51, 0.06), (s * 0.18, 0.46, 0.07)], 14)
        d.put(tube(line, 0.0075, 5), mats["lack"], dark)
        d.put(egg_mesh(line[-1], (0.018, 0.018, 0.018), 9, 6), mats["lack"], GOLD)
        d.put(egg_mesh((s * 0.030, 0.285, 0.055), (0.014, 0.019, 0.011), 9, 6), mats["lack"], srgb("180f1c"))
    d.done()
    for s, side in ((-1, "L"), (1, "R")):
        d = Ding(f"{name}.Falter.{side}", (s * 0.03, 0.05, 0))
        for lower, (root, heading, reach, wide) in enumerate([((0.03, 0.12), 0.62, 0.82, 0.62), ((0.03, 0.0), -0.80, 0.62, 0.60)]):
            u, w = np.meshgrid(np.linspace(0, 1, 12), np.linspace(-1, 1, 15), indexing="ij")
            lobes = 1 + 0.055 * np.abs(np.sin(w * np.pi * 2.5)) * step(0.5, 1, u) - 0.16 * w**2
            far = u * reach * lobes
            a = heading + w * wide * (0.55 + 0.45 * u)
            x, y = root[0] + far * np.cos(a), root[1] + far * np.sin(a)
            z = 0.05 * np.sin(u * np.pi) + 0.02 * np.cos(w * 9) * u - 0.012 * lower
            grid = np.stack([s * x, y, z], -1).astype(F32)
            v, t, n = sheet(grid)
            if n[:, 2].mean() < 0:
                t, n = t[:, ::-1], -n
            uu, ww = u.reshape(-1), w.reshape(-1)
            inner, outer, spot = tones[1 + lower * 2], tones[2 + lower * 2], tones[5]
            c = blend(np.repeat((inner * 0.75)[None], len(uu), 0), inner, step(0, 0.3, uu))
            c = blend(c, outer, step(0.42, 0.80, uu))
            c = blend(c, spot, step(0.13, 0.07, np.hypot((uu - 0.66) * 0.9, ww * 0.30)))
            c = blend(c, dark, np.maximum(step(0.90, 0.97, uu), 0.65 * step(0.10, 0.03, np.abs((ww * 2.5 + 0.5) % 1 - 0.5) * (0.3 + uu)) * step(0.05, 0.25, uu)))
            d.put(merge([(v, t, n), (v - n * 0.004, t[:, ::-1], -n)]), mats["blüte"], np.concatenate([c, c]))
            for i in range(5):
                k = (i + 0.5) / 5 * 14
                at = grid[-1, round(k)] * 0.955 + grid[0, round(k)] * 0.045
                d.put(egg_mesh(at + vec(0, 0, 0.004), (0.020, 0.020, 0.008), 8, 5), mats["lack"], WHITE)
        d.done()


butterfly("FalterRosa", [srgb("ffc86a"), PINK, srgb("ff9d5c"), srgb("9a78ee"), srgb("6fd8d2"), srgb("ffe38f")])
butterfly("FalterBlau", [srgb("9fe6ff"), srgb("4b8df0"), srgb("7fd6ff"), srgb("7a63dd"), srgb("f59ad0"), srgb("fff1c9")])
butterfly("FalterGelb", [srgb("fff0b0"), srgb("ffb62e"), srgb("ffe06c"), srgb("ff8450"), srgb("ffc27a"), srgb("fff7df")])

# --- big singing flowers ----------------------------------------------------------


def blossom(name, tint, deep, face=False, petals=8, layers=2):
    """An open flower of radius 0.5 that looks towards the viewer"""
    d = Ding(name)
    for layer in range(layers):
        size = 0.52 - 0.13 * layer
        for i in range(petals - layer):
            a = 2 * np.pi * (i + 0.5 * layer) / (petals - layer) + 0.04 * np.sin(i * 3)
            u = np.linspace(0.12, 1, 12)
            w = np.linspace(-1, 1, 9)
            uu, ww = np.meshgrid(u, w, indexing="ij")
            wide = 0.215 * np.sin(np.pi * np.clip(uu * 0.78 + 0.08, 0, 1)) ** 0.7
            curl = 0.10 * layer + 0.02 * np.sin(i * 2.2)
            x = ww * wide * (1 + 0.04 * np.sin(uu * 19 + i))
            y = uu * size * (1 - 0.10 * ww**2) - 0.028 * (1 - np.abs(ww)) * uu**8
            z = 0.035 * layer + (0.10 + curl) * np.sin(uu * 1.5) + 0.075 * ww**2 - 0.115 * uu**3 + 0.010 * np.sin(ww * 11 + i) * uu
            c, s = np.cos(a), np.sin(a)
            grid = np.stack([x * c + y * s, y * c - x * s, z], -1).astype(F32)
            v, t, n = sheet(grid)
            if n[:, 2].mean() < 0:
                t, n = t[:, ::-1], -n
            k, q = uu.reshape(-1), np.abs(ww.reshape(-1))
            col = blend(np.repeat(deep[None], len(k), 0), tint, step(0.12, 0.62, k))
            col = blend(col, np.minimum(tint * 1.15 + 0.10, 1), step(0.70, 1.0, k + 0.12 * q))
            col = blend(col, deep, 0.45 * step(0.05, 0.0, np.abs((ww.reshape(-1) * 3 + 0.5) % 1 - 0.5) * (0.2 + k)) * step(0.85, 0.35, k))
            d.put(merge([(v, t, n), (v - n * 0.005, t[:, ::-1], -n)]), mats["blüte"], np.concatenate([col, col * 0.85]))
    middle = lambda p: egg(p, (0, 0, 0.115), (0.155, 0.155, 0.085))
    d.sculpt(middle, (vec(-0.2, -0.2, 0.0), vec(0.2, 0.2, 0.24)), 0.012, 900, mats["filz"], lambda v, n: blend(np.repeat(srgb("ffc53d")[None], len(v), 0), srgb("f08a2c"), step(0.09, 0.15, np.hypot(v[:, 0], v[:, 1]))))
    for i in range(26):
        a, r = i * 2.4, 0.165 * np.sqrt((i + 0.5) / 26)
        if face and r < 0.13:
            continue
        tip = vec(np.cos(a) * r * 1.12, np.sin(a) * r * 1.12, 0.205 - 1.6 * r**2)
        d.put(egg_mesh(tip, (0.017, 0.017, 0.015), 8, 5), mats["filz"], srgb("ffe487"))
    d.done()


blossom("BlüteRot", srgb("f2477f"), srgb("a51d56"), True)
blossom("BlüteBlau", srgb("4a9af5"), srgb("2350a8"), True)
blossom("BlüteGelb", srgb("ffa03d"), srgb("d2561c"), True)
blossom("BlütePink", PINK, srgb("b02a63"), petals=6, layers=1)
blossom("BlüteRosa", ROSE, srgb("e96f9d"), petals=6, layers=1)
blossom("BlüteWeiß", WHITE, srgb("f2c4a8"), petals=6, layers=1)

# Stalk and leaves of the three singing flowers, planted 0.46 below the blossom
d = Ding("Blütenstiel")
d.put(tube(spline([(0, -0.48, -0.03), (0.02, -0.25, -0.04), (0, 0.0, 0.0)], 12), 0.030, 9), mats["filz"], srgb("4f9d4f"))
leaves(d, [(vec(0, -0.44, 0), vec(s * 0.8, 0.55, 0.15 * k), 0.46 - 0.10 * k, FRESH if k else LEAF, 0.0) for s in SIDES for k in (0, 1)])
d.done()

# The flower that tosses Ina into the air
d = Ding("Sprungblume")
for layer, (count, reach, high, tint) in enumerate([(9, 0.60, 0.10, PINK), (8, 0.46, 0.22, srgb("ff8fb5")), (6, 0.32, 0.33, srgb("ffc3d6"))]):
    for i in range(count):
        a = 2 * np.pi * (i + 0.5 * layer) / count
        u, w = np.meshgrid(np.linspace(0.1, 1, 10), np.linspace(-1, 1, 7), indexing="ij")
        wide = 0.17 * np.sin(np.pi * np.clip(u * 0.8 + 0.08, 0, 1)) ** 0.7
        x, r = w * wide, u * reach
        y = 0.12 + high * u**1.5 + 0.05 * w**2 - 0.05 * u**6 + 0.04 * layer
        grid = np.stack([x * np.cos(a) + r * np.sin(a), y, r * np.cos(a) - x * np.sin(a)], -1).astype(F32)
        v, t, n = sheet(grid)
        if n[:, 1].mean() < 0:
            t, n = t[:, ::-1], -n
        k = u.reshape(-1)
        c = blend(np.repeat((tint * 0.62)[None], len(k), 0), np.minimum(tint * 1.12 + 0.04, 1), step(0.1, 0.9, k))
        d.put(merge([(v, t, n), (v - n * 0.006, t[:, ::-1], -n)]), mats["blüte"], np.concatenate([c, c * 0.8]))
cushion = lambda p: egg(p, (0, 0.26, 0), (0.24, 0.115, 0.24)) - 0.008 * np.sin(p[:, 0] * 60) * np.sin(p[:, 2] * 60)
d.sculpt(cushion, (vec(-0.32, 0.1, -0.32), vec(0.32, 0.42, 0.32)), 0.014, 1500, mats["filz"], lambda v, n: blend(np.repeat(srgb("ffcf4d")[None], len(v), 0), srgb("f59a2e"), step(0.12, 0.23, np.hypot(v[:, 0], v[:, 2]))))
d.put(tube(np.array([(0, -0.02, 0), (0, 0.18, 0)], F32), 0.07, 10), mats["filz"], LEAF)
leaves(d, [(vec(0, 0.03, 0), vec(np.cos(a), 0.12, np.sin(a)), 0.62, LEAF, 0.0) for a in np.arange(5) * 1.2566 + 0.3])
d.done()

# --- vegetable bed ------------------------------------------------------------------


def carrot(d, at, tall, r, lean=(0, 0, 0), fronds=7, sunk=0.0):
    at, lean = vec(*at), vec(*lean)
    up = unit(vec(0, 1, 0) + lean)

    def f(p):
        h = (p - at) @ up
        q = np.linalg.norm(p - at - h[:, None] * up, axis=1)
        k = np.clip(-h / tall, 0, 1)
        size = r * (1 - k**1.15 * 0.93) * (1 + 0.035 * np.sin(k * 34) + 0.02 * np.sin(k * 71))
        d0 = np.maximum(q - size, np.maximum(h - 0.02, -tall - h))
        return join(d0, egg(p, at, (r * 0.96, r * 0.30, r * 0.96)), r * 0.25) * 0.7

    lo = np.minimum(at, at - up * tall) - r * 1.3
    hi = np.maximum(at, at - up * tall) + r * 1.3
    d.sculpt(f, (lo, hi), max(r * 0.10, 0.012), 1500 if r > 0.2 else 500, mats["filz"], lambda v, n: blend(blend(np.repeat(srgb("ff8324")[None], len(v), 0), srgb("ffab4a"), step(0.1, 0.9, np.sin(v[:, 1] / tall * 40 + 2 * v[:, 0] / r))), srgb("c9622a"), 0.5 * step(0.75, 1.0, ((at - v) @ up) / tall)))
    for i in range(fronds):
        a = i * 2.4
        out = vec(np.cos(a), 0, np.sin(a)) * (0.25 + 0.5 * (i % 3) / 2)
        line = spline([at, at + (up + out * 0.35) * r * 1.3, at + (up * 1.9 + out * 1.5) * r * 1.25], 9)
        d.put(tube(line, np.linspace(0.055, 0.02, 9) * r, 5), mats["filz"], srgb("6db84a"))
        items = []
        for j in range(2, 9):
            for s in SIDES:
                side = unit(np.cross(line[j] - line[j - 1], vec(0.1, 0.3, 1))) * s
                items.append((line[j], side + up * 0.6 + out * 0.3, r * (0.62 - 0.045 * j), [LEAF, FRESH][(i + j) % 2], 0.0))
        items.append((line[-1], line[-1] - line[-3], r * 0.5, FRESH, 0.0))
        leaves(d, items)


d = Ding("Karotte")
carrot(d, (0, 0.62, 0), 1.35, 0.31, fronds=9)
d.done()
d = Ding("Beet")
soil = lambda p: box_field(p, (0, 0.02, 0), (1.22, 0.10, 0.86), 0.05) - 0.030 * np.maximum(np.sin(p[:, 2] * 9.2 + 1.55), -0.3) - 0.022 * drift(p, 11, 1.0)
d.sculpt(soil, (vec(-1.35, -0.1, -1.0), vec(1.35, 0.25, 1.0)), 0.030, 7000, mats["wiese"], lambda v, n: blend(np.repeat(srgb("6d4030")[None], len(v), 0), srgb("a06a48"), flecks(v, 7, 2.0) * step(0.02, 0.14, v[:, 1])), size=0.3)
for z, w, x in [(0.95, 1.36, 0), (-0.95, 1.36, 0)]:
    f = lambda p: box_field(p, (x, 0.075, z), (w, 0.105, 0.060), 0.028) - 0.006 * drift(p, 6, 3)
    d.sculpt(f, (vec(-1.5, -0.08, z - 0.12), vec(1.5, 0.24, z + 0.12)), 0.026, 1400, mats["quer"], srgb("c98a5a"))
for x in SIDES:
    f = lambda p: box_field(p, (x * 1.31, 0.075, 0), (0.060, 0.105, 0.96), 0.028) - 0.006 * drift(p, 6, 3)
    d.sculpt(f, (vec(x * 1.31 - 0.12, -0.08, -1.1), vec(x * 1.31 + 0.12, 0.24, 1.1)), 0.026, 1100, mats["holz"], srgb("bf7f52"))
    for z in SIDES:
        f = lambda p: rod(p, (x * 1.31, -0.05, z * 0.95), (x * 1.31, 0.26, z * 0.95), 0.085, 0.080)
        d.sculpt(f, (vec(x * 1.31 - 0.14, -0.1, z * 0.95 - 0.14), vec(x * 1.31 + 0.14, 0.38, z * 0.95 + 0.14)), 0.024, 500, mats["holz"], srgb("dba06c"))
for i in range(6):
    carrot(d, (0.84 * (i % 3) - 0.84, 0.17, 0.64 if i < 3 else -0.64), 0.12, 0.13, (0.08 * np.sin(i), 0, 0.1 * np.cos(i * 2)), fronds=6)
for i in range(14):
    c = vec(rng.uniform(-1.1, 1.1), 0.12, rng.uniform(-0.75, 0.75))
    d.put(egg_mesh(c, vec(0.05, 0.035, 0.045) * rng.uniform(0.6, 1.4), 9, 6), mats["fels"], srgb("b98a6c"))
d.done()

# --- picnic -------------------------------------------------------------------------

d = Ding("Picknick")
u, w = np.meshgrid(np.linspace(-1, 1, 49), np.linspace(-1, 1, 41), indexing="ij")
rim = np.maximum(np.abs(u), np.abs(w))
high = 0.045 + 0.012 * np.sin(u * 7 + 2 * w) * np.cos(w * 6) + 0.035 * step(0.86, 1.0, rim) * np.sin(np.arctan2(w, u) * 11)
grid = np.stack([u * 1.62, high, w * 1.12], -1).astype(F32)
v, t, n = sheet(grid)
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
a_, b_ = (u.reshape(-1) * 6 + 0.5) % 1 < 0.5, (w.reshape(-1) * 4 + 0.5) % 1 < 0.5
c = np.where((a_ & b_)[:, None], PINK[None], np.where((a_ | b_)[:, None], ROSE[None], WHITE[None]))
c = np.where((rim.reshape(-1) > 0.955)[:, None], srgb("fff0dc")[None], c)
d.put((v, t, n), mats["leinen"], c)
plate = lambda p: np.hypot(np.maximum(np.hypot(p[:, 0], p[:, 2]) - 0.36, 0), p[:, 1] - 0.085 - 0.35 * np.maximum(np.hypot(p[:, 0], p[:, 2]) - 0.24, 0) ** 1.2) - 0.020
d.sculpt(plate, (vec(-0.46, 0.02, -0.46), vec(0.46, 0.22, 0.46)), 0.014, 2600, mats["glasur"], lambda v, n: blend(np.repeat(srgb("f2f8ff")[None], len(v), 0), srgb("6fb1f0"), step(0.33, 0.35, np.hypot(v[:, 0], v[:, 2]))))
# A strawberry cake with one slice missing
gap = lambda p: np.maximum(-(p @ vec(np.sin(0.5), 0, np.cos(0.5))), p @ vec(np.sin(-0.35), 0, np.cos(-0.35))) * -1


def tier(y0, y1, r):
    def f(p):
        q = np.hypot(np.maximum(np.hypot(p[:, 0], p[:, 2]) - r + 0.02, 0), np.maximum(np.abs(p[:, 1] - (y0 + y1) / 2) - (y1 - y0) / 2 + 0.02, 0)) - 0.02
        a = np.arctan2(p[:, 0], p[:, 2])
        wedge = (0.42 - np.abs(a - 0.35)) * np.hypot(p[:, 0], p[:, 2])
        return np.maximum(q, wedge)

    return f


for y0, y1, r, mat, tint in [(0.10, 0.175, 0.235, "filz", srgb("f3bf78")), (0.175, 0.205, 0.240, "glasur", srgb("fff2e4")), (0.205, 0.275, 0.235, "filz", srgb("f3bf78")), (0.275, 0.320, 0.246, "glasur", srgb("ff9fc0"))]:
    f = tier(y0, y1, r)
    d.sculpt(f, (vec(-0.3, y0 - 0.03, -0.3), vec(0.3, y1 + 0.03, 0.3)), 0.012, 1500, mats[mat], tint, strength=0.4)
for i in range(7):
    a = 0.35 + 0.75 + i * (2 * np.pi - 1.5) / 6
    c = vec(0.165 * np.sin(a), 0.345, 0.165 * np.cos(a))
    berry = lambda p: rod(p, c - vec(0, 0.006, 0), c + vec(0, 0.045, 0), 0.036, 0.010)
    d.sculpt(berry, (c - 0.07, c + 0.09), 0.010, 260, mats["glasur"], srgb("e8203f"))
    leaves(d, [(c + vec(0, -0.01, 0), vec(np.cos(k * 2.1), 0.25, np.sin(k * 2.1)), 0.045, LEAF, 0.0) for k in range(3)])
# A basket with apples and rolled napkins at the corner
rows = []
for k in range(9):
    f = k / 8
    a = np.linspace(0, 2 * np.pi, 65)
    r = 0.24 + 0.05 * f + 0.010 * np.sin(a * 16 + k * np.pi)
    d.put(tube(np.stack([-1.12 + r * np.cos(a), 0.07 + 0.026 * k + 0 * a, -0.66 + r * 0.8 * np.sin(a)], 1).astype(F32), 0.017, 6), mats["filz"], blend(srgb("d99b56")[None], srgb("b9733c"), np.array([k % 2]))[0])
a = np.linspace(0, np.pi, 24)
d.put(tube(np.stack([-1.12 + 0.28 * np.cos(a), 0.26 + 0.30 * np.sin(a), 0 * a - 0.66], 1).astype(F32), 0.022, 7), mats["filz"], srgb("c98544"))
for x, z, tint in [(-1.20, -0.70, "e2293f"), (-1.03, -0.62, "f7b733"), (-1.11, -0.55, "e2293f")]:
    d.put(egg_mesh((x, 0.27, z), (0.085, 0.078, 0.085), 18, 12), mats["glasur"], srgb(tint))
d.done()
for name, tint, side in [("TasseMint", srgb("7fdcc0"), -1), ("TassePink", srgb("ff7fa9"), 1)]:
    d = Ding(name)

    def cup(p):
        r = np.hypot(p[:, 0], p[:, 2])
        outer = egg(p, (0, 0.02, 0), (0.205, 0.215, 0.205))
        wall = np.abs(outer + 0.012) - 0.014
        wall = np.maximum(wall, p[:, 1] - 0.135)
        base = np.maximum(np.hypot(r - 0.085, p[:, 1] + 0.175) - 0.020, -9)
        handle = np.hypot(np.hypot((p[:, 0] - side * 0.215) / 0.85, p[:, 1] - 0.0) - 0.080, p[:, 2]) - 0.021
        handle = np.maximum(handle, 0.185 - side * p[:, 0])
        return join(join(wall, base, 0.012), handle, 0.018)

    def glaze(v, n):
        a = np.arctan2(v[:, 2], v[:, 0])
        dots = step(0.30, 0.20, np.hypot((a * 5 / np.pi) % 1 - 0.5, (v[:, 1] - 0.0) * 11))
        c = blend(np.repeat(tint[None], len(v), 0), WHITE, dots * step(0.17, 0.19, np.hypot(v[:, 0], v[:, 2])))
        return blend(c, WHITE, step(0.112, 0.120, v[:, 1]))

    d.sculpt(cup, (vec(-0.36, -0.23, -0.26), vec(0.36, 0.17, 0.26)), 0.010, 4200, mats["glasur"], glaze, strength=0.4)
    d.put(egg_mesh((0, 0.075, 0), (0.183, 0.010, 0.183), 28, 6), mats["glasur"], srgb("8a4b30"))
    for k in range(3):
        d.put(egg_mesh((0.06 * np.cos(k * 2.2), 0.088, 0.06 * np.sin(k * 2.2)), (0.034, 0.018, 0.030), 9, 6), mats["filz"], WHITE)
    d.done()

# --- birdhouse ----------------------------------------------------------------------

d = Ding("Vogelhaus")
post = lambda p: rod(p, (0, -1.80, 0), (0, -0.52, 0), 0.085, 0.070) + 0.008 * drift(p, 12, 1.0)
d.sculpt(post, (vec(-0.15, -1.85, -0.15), vec(0.15, -0.4, 0.15)), 0.022, 700, mats["rinde"], srgb("a5683f"))
hole = lambda p: np.hypot(p[:, 0], p[:, 1] - 0.10) - 0.255


def walls(p):
    house = box_field(p, (0, 0.0, 0), (0.50, 0.52, 0.36), 0.035)
    gable = np.maximum(np.abs(p[:, 2]) - 0.36, np.maximum(np.abs(p[:, 0]) * 0.55 + p[:, 1] * 0.84 - 0.70, 0.30 - p[:, 1]))
    d_ = np.minimum(house, gable * 0.9)
    planks = 0.012 * step(0.10, 0.0, np.abs((p[:, 0] * 5.2) % 1 - 0.5))
    return np.maximum(d_ + planks, -np.maximum(hole(p), 0.12 - p[:, 2])) * 0.9


d.sculpt(walls, (vec(-0.6, -0.6, -0.45), vec(0.6, 0.9, 0.45)), 0.020, 6500, mats["holz"], lambda v, n: blend(blend(np.repeat(srgb("ffc061")[None], len(v), 0), srgb("f3a544"), flecks(v, 4, 2)), srgb("432a4c"), step(0.34, 0.30, v[:, 2]) * step(0.27, 0.25, np.hypot(v[:, 0], v[:, 1] - 0.10))), reach=0.12)
a = np.linspace(0, 2 * np.pi, 41)
d.put(tube(np.stack([0.285 * np.cos(a), 0.10 + 0.285 * np.sin(a), 0 * a + 0.37], 1).astype(F32), 0.042, 9), mats["filz"], WHITE)
floor = lambda p: box_field(p, (0, -0.53, 0.12), (0.64, 0.055, 0.58), 0.03)
d.sculpt(floor, (vec(-0.75, -0.65, -0.55), vec(0.75, -0.42, 0.8)), 0.028, 900, mats["quer"], srgb("b5653f"))
for s in SIDES:
    turn = turned(0, 0, -s * 0.555)
    for row in range(5):
        for col in range(6):
            along = 0.10 + row * 0.165
            c = vec(s * along * np.cos(0.555), 0.835 - along * np.sin(0.555) + 0.035, -0.47 + col * 0.190 + 0.05 * (row % 2))
            f = lambda p: egg(p, c, (0.120, 0.034, 0.112), turn)
            d.sculpt(f, (c - 0.17, c + 0.17), 0.026, 130, mats["holz"], srgb("2f86b5") * rng.uniform(0.80, 1.25))
    fence = [box_f for box_f in range(4)]
    for k in fence:
        f = lambda p: join(rod(p, (s * 0.58, -0.48, 0.62 - k * 0.26), (s * 0.58, -0.30, 0.62 - k * 0.26), 0.030), ball(p, (s * 0.58, -0.27, 0.62 - k * 0.26), 0.038), 0.01)
        d.sculpt(f, (vec(s * 0.58 - 0.08, -0.56, 0.54 - k * 0.26), vec(s * 0.58 + 0.08, -0.2, 0.70 - k * 0.26)), 0.018, 200, mats["filz"], WHITE)
    d.put(tube(np.array([(s * 0.58, -0.36, 0.66), (s * 0.58, -0.36, -0.2)], F32), 0.018, 6), mats["filz"], WHITE)
gem = lambda p: heart_field(p, (0, 0.555, 0.385), 0.22, 0.045)
d.sculpt(gem, (vec(-0.16, 0.4, 0.3), vec(0.16, 0.72, 0.46)), 0.010, 700, mats["filz"], PINK)
vine = spline([(0.10, -1.7, 0.08), (-0.10, -1.35, 0.07), (0.09, -1.0, 0.08), (-0.06, -0.70, 0.09), (-0.40, -0.48, 0.40), (-0.52, -0.05, 0.38), (-0.44, 0.40, 0.40)], 60)
d.put(tube(vine, 0.014, 5), mats["filz"], LEAF)
leaves(d, [(vine[i], vec(np.sin(i * 2.1), 0.35, 0.9), 0.13, [LEAF, FRESH][i % 2], 0.0) for i in range(2, 60, 2)])
rose, shade_, mask = flower_shape(6, 0.8, 0.45, 2, layers=2, across=(-1, 0, 1), bead=(6, 4))
at = vine[[8, 20, 33, 42, 50, 58]] + vec(0, 0, 0.04)
strew(d, rose, mats["blüte"], np.stack([ROSE, PINK, WHITE] * 2), at, axes(np.repeat(vec(0.1, 0.35, 1)[None], 6, 0), np.arange(6.0)), 0.075, shade_, mask)
d.done()

# --- arch of roots around the gate --------------------------------------------------


def root_arch(name, scale=1.0):
    d = Ding(name)
    lines = []
    for s in SIDES:
        for k in range(4):
            f = np.linspace(0, 1, 16)
            a = f * 1.78 - 0.30
            wind = f * 7 + k * np.pi / 2 + s
            r = 1.42 + 0.12 * np.cos(wind) * (1 - 0.4 * f)
            x = s * r * np.cos(a)
            y = 0.92 + 1.50 * np.sin(a) + 0.08 * np.sin(wind)
            z = 0.12 + 0.13 * np.sin(wind) * (1 - 0.4 * f)
            line = np.stack([x, y, z], 1)
            line[0] = (s * (1.62 + 0.30 * np.cos(k * 1.7)), -0.06, 0.15 + 0.30 * np.sin(k * 1.7))
            lines.append((spline(line, 40), np.interp(np.linspace(0, 1, 40), [0, 0.2, 0.75, 1], [0.20, 0.135, 0.085, 0.030])))

    def f(p):
        out = None
        for line, radii in lines:
            e = chain(p, line, radii, 0.02)
            out = e if out is None else join(out, e, 0.05)
        return out + 0.012 * drift(p, 13, 2.0) + 0.006 * drift(p, 31, 5.0)

    d.sculpt(f, (vec(-2.2, -0.2, -0.45), vec(2.2, 2.75, 0.7)), 0.034, 17000, mats["rinde"], lambda v, n: blend(blend(np.repeat(srgb("8a4f38")[None], len(v), 0), srgb("c98a5c"), flecks(v, 5, 1.0) * 0.7), srgb("78b35c"), 0.8 * step(0.35, 0.8, n[:, 1] + 0.3 * drift(v, 6, 4))), reach=0.16)
    items, spots, tints = [], [], []
    for j, (line, _) in enumerate(lines):
        for i in range(4 + j % 3, 40, 3):
            out = unit(np.array([line[i, 0], line[i, 1] - 1.0, 0.0])) * 0.8 + vec(0, 0.1, 0.7 * np.sin(i * 2.4 + j)) + rng.normal(0, 0.25, 3)
            items.append((line[i] + unit(out) * 0.06, out, rng.uniform(0.16, 0.30), [LEAF, FRESH, srgb("5fb673")][(i + j) % 3], rng.uniform(-0.6, 0.6)))
        for i in range(9 + 3 * (j % 4), 39, 9):
            spots.append(line[i] + vec(0, 0, 0.11))
            tints.append([ROSE, WHITE, srgb("c9b0ff"), srgb("ffd37c")][(i + j) % 4])
    leaves(d, items)
    v, shade_, mask = flower_shape(6, 0.45, 0.42, 3, layers=2, bead=(8, 5))
    strew(d, v, mats["blüte"], np.stack(tints), np.array(spots, F32), axes(np.array([(p[0] * 0.3, 0.3, 1.0) for p in spots], F32), rng.uniform(0, 6, len(spots))), rng.uniform(0.11, 0.19, len(spots)), shade_, mask)
    for i, a in enumerate(np.linspace(0.35, np.pi - 0.35, 9)):
        c = vec(1.66 * np.cos(a), 0.95 + 1.68 * np.sin(a), 0.14)
        crystal(d, mats["kristall"], c - unit(c - vec(0, 1, 0)) * 0.05, c + unit(c - vec(0, 1, 0)) * (0.30 if i % 2 == 0 else 0.20), 0.055, [srgb("9fe9ff"), srgb("ffb0e0"), srgb("ffe08f")][i % 3], seed=i)
    d.done()


root_arch("Wurzeltor")
# Roots that keep the Heartstone until every flower is open, one per side
for s, name in ((-1, "WurzelL"), (1, "WurzelR")):
    d = Ding(name)
    lines = [(spline([(s * 0.10 * k, -0.95, -0.05 * k), (s * (0.05 - 0.12 * k), -0.35, 0.10), (s * (0.06 + 0.05 * k), 0.30, 0.05 * k), (-s * (0.10 + 0.10 * k), 0.82, 0.05)], 20), np.linspace(0.20 - 0.03 * k, 0.03, 20)) for k in range(3)]
    f = lambda p: np.min([chain(p, l, r, 0.02) for l, r in lines], 0) + 0.014 * drift(p, 12, 1.0)
    d.sculpt(f, (vec(-0.7, -1.2, -0.5), vec(0.7, 1.05, 0.5)), 0.030, 3200, mats["rinde"], lambda v, n: blend(np.repeat(srgb("8f5238")[None], len(v), 0), srgb("cf9060"), flecks(v, 5, 1.0)))
    leaves(d, [(lines[k][0][i], vec(np.sin(i + k), 0.4, 0.8), 0.20, [LEAF, FRESH][i % 2], 0.0) for k in range(3) for i in range(6, 20, 4)])
    d.done()

# --- pads, lilies, signs --------------------------------------------------------------

d = Ding("Apfelring")
base = lambda p: np.hypot(np.maximum(np.hypot(p[:, 0], p[:, 2]) - 0.93, 0), np.maximum(np.abs(p[:, 1] - 0.0) - 0.02, 0)) - 0.045 + 0.007 * drift(p, 8, 1)
d.sculpt(base, (vec(-1.1, -0.1, -1.1), vec(1.1, 0.12, 1.1)), 0.026, 4200, mats["fels"], lambda v, n: blend(np.repeat(srgb("6b5aa0")[None], len(v), 0), srgb("8f7cc0"), flecks(v, 4, 3)))
for r, w in ((0.82, 0.016), (0.60, 0.010)):
    a = np.linspace(0, 2 * np.pi, 73)
    d.put(tube(np.stack([r * np.cos(a), 0 * a + 0.066, r * np.sin(a)], 1).astype(F32), w, 6), mats["zauber"], srgb("ffd98a"))
for i in range(12):
    a = i * np.pi / 6
    c = vec(0.71 * np.cos(a), 0.068, 0.71 * np.sin(a))
    if i % 3 == 0:
        f = lambda p: heart_field((p - c)[:, [0, 2, 1]] * vec(1, -1, 1) @ turned(0, 0, 0.0), (0, 0, 0), 0.14, 0.02)
        d.sculpt(f, (c - 0.12, c + 0.12), 0.010, 300, mats["zauber"], srgb("ff9cc4"))
    else:
        d.put(egg_mesh(c, (0.026, 0.012, 0.026), 10, 6), mats["zauber"], srgb("c9f3ff"))
d.done()

d = Ding("Seerosenblatt")
u, a = np.meshgrid(np.linspace(0.0, 1, 9), np.linspace(0.16, 2 * np.pi - 0.16, 49), indexing="ij")
r = 0.47 * u * (1 + 0.03 * np.sin(a * 9))
grid = np.stack([r * np.sin(a), 0.012 + 0.030 * u**6 + 0.006 * np.sin(a * 9) * u, r * np.cos(a) * 0.86], -1).astype(F32)
v, t, n = sheet(grid)
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
vein = step(0.10, 0.02, np.abs((a.reshape(-1) * 9 / np.pi) % 1 - 0.5) * u.reshape(-1))
c = blend(np.repeat(srgb("3f9d62")[None], len(v), 0), srgb("9bd873"), np.maximum(0.55 * vein, step(0.88, 1.0, u.reshape(-1))))
d.put((v, t, n), mats["blatt"], c)
d.done()
d = Ding("Seerose")
v, shade_, mask = flower_shape(9, 0.95, 0.30, 4, layers=3, bead=(10, 6))
strew(d, v, mats["blüte"], srgb("ffc0d8"), np.zeros((1, 3), F32), axes(vec(0, 1, 0)[None], np.zeros(1)), [0.30], shade_, mask)
d.done()

d = Ding("Mooskissen")
f = lambda p: egg(p, (0, 0, 0), (0.66, 0.17, 0.41)) + 0.028 * drift(p, 9, 2.0) + 0.014 * drift(p, 21, 5.0)
v, t, n = d.sculpt(f, (vec(-0.8, -0.3, -0.55), vec(0.8, 0.3, 0.55)), 0.022, 2600, mats["wiese"], lambda v, n: blend(np.repeat(srgb("5da05f")[None], len(v), 0), srgb("a7d877"), flecks(v, 8, 1)), size=0.2)
top = v[n[:, 1] > 0.25]
p = top[rng.integers(0, len(top), 2400)] + rng.normal(0, 0.012, (2400, 3)) * vec(1, 0, 1)
grass(d, mats["halm"], p - vec(0, 0.012, 0), rng.uniform(0.030, 0.062, len(p)), blend(np.repeat(srgb("569a56")[None], len(p), 0), srgb("b9e27c"), rng.random(len(p))), rng, 0.007, 0.8, wind=0.4)
v, shade_, mask = flower_shape(5, 0.30, 0.42, 2)
rim = np.arange(26) * 2.399
p = np.stack([0.60 * np.cos(rim), 0.045 + 0.02 * np.sin(rim * 5), 0.37 * np.sin(rim)], 1)
way = unit(p * vec(1.2, 0, 1.6) + vec(0, 0.35, 0))
strew(d, v, mats["blüte"], np.stack([ROSE, WHITE, srgb("ffd86b"), srgb("bba4f2")])[np.arange(26) % 4], p + way * 0.02, axes(way, rim), rng.uniform(0.035, 0.060, 26), shade_, mask)
d.done()

# A little round door for Knöpfchen: planks, a wreath of roots and a brass knob
d = Ding("Luke")
disc_ = lambda p, r, z, thick, soft: np.hypot(np.maximum(np.hypot(p[:, 0], p[:, 1]) - r + soft, 0), np.maximum(np.abs(p[:, 2] - z) - thick + soft, 0)) - soft
leafy = lambda p: disc_(p, 0.33, 0.02, 0.055, 0.02) + 0.012 * step(0.10, 0.0, np.abs((p[:, 0] * 7.5) % 1 - 0.5))
d.sculpt(leafy, (vec(-0.4, -0.4, -0.1), vec(0.4, 0.4, 0.15)), 0.014, 2400, mats["holz"], lambda v, n: blend(np.repeat(srgb("8b4a86")[None], len(v), 0), srgb("b06aa6"), flecks(v, 7, 2)))
a = np.linspace(0, 2 * np.pi, 61)
for k in range(3):
    r = 0.365 + 0.022 * np.cos(a * 4 + k * 2.09)
    d.put(tube(np.stack([r * np.cos(a), r * np.sin(a), 0.05 + 0.028 * np.sin(a * 4 + k * 2.09)], 1).astype(F32), 0.030, 8), mats["rinde"], srgb("b5763f") * (0.9 + 0.12 * k))
leaves(d, [(vec(0.39 * np.cos(b), 0.39 * np.sin(b), 0.09), vec(np.cos(b + 0.9), np.sin(b + 0.9), 0.5), 0.13, [LEAF, FRESH][i % 2], 0.0) for i, b in enumerate(np.arange(16) * 0.3927)])
d.put(egg_mesh((0.20, 0.0, 0.10), (0.036, 0.036, 0.036), 12, 8), mats["lack"], GOLD)
for y in (-0.15, 0.15):
    d.put(tube(np.array([(-0.30, y, 0.078), (-0.02, y, 0.084)], F32), 0.018, 6), mats["lack"], GOLD)
gem = lambda p: heart_field(p, (0, 0.17, 0.085), 0.13, 0.025)
d.sculpt(gem, (vec(-0.1, 0.08, 0.02), vec(0.1, 0.27, 0.14)), 0.008, 400, mats["zauber"], srgb("ffd37a"))
d.done()

# --- toys of the wind ------------------------------------------------------------

d = Ding("Mühlrad")
d.put(egg_mesh((0, 0, 0.1), (0.22, 0.22, 0.26), 16, 10), mats["lack"], GOLD)
for i in range(4):
    a = i * np.pi / 2
    along, across = vec(np.sin(a), np.cos(a), 0), vec(np.cos(a), -np.sin(a), 0)
    d.put(tube(np.stack([along * 0.1, along * 3.3]).astype(F32), 0.055, 7), mats["holz"], srgb("9a5f45"))
    for k in range(5):
        c = along * (0.80 + 0.56 * k)
        d.put(tube(np.stack([c - across * 0.06, c + across * 0.72]).astype(F32), 0.030, 6), mats["holz"], srgb("b67a55"))
    u, w = np.meshgrid(np.linspace(0, 1, 9), np.linspace(0, 1, 4), indexing="ij")
    grid = along * (0.72 + 2.42 * u[..., None]) + across * (0.05 + 0.66 * w[..., None]) + vec(0, 0, 1) * (0.05 + 0.08 * np.sin(np.pi * w) * np.sin(np.pi * u))[..., None]
    v, t, n = sheet(grid.astype(F32))
    if n[:, 2].mean() < 0:
        t, n = t[:, ::-1], -n
    d.put(merge([(v, t, n), (v, t[:, ::-1], -n)]), mats["leinen"], WHITE if i % 2 == 0 else srgb("ff9db8"))
d.done()

for name, tones in (("Windrad1", ("ff5f8f", "ffd257")), ("Windrad2", ("4fb0ff", "fff1d8"))):
    d = Ding(name)
    for i in range(8):
        a = i * np.pi / 4
        u, w = np.meshgrid(np.linspace(0, 1, 7), np.linspace(0, 1, 5), indexing="ij")
        r = 0.27 * u * (1 - 0.30 * w)
        turn = a + 0.72 * w
        grid = np.stack([r * np.sin(turn), r * np.cos(turn), 0.015 + 0.10 * w * u * (1 - 0.6 * u)], -1).astype(F32)
        v, t, n = sheet(grid)
        if n[:, 2].mean() < 0:
            t, n = t[:, ::-1], -n
        d.put(merge([(v, t, n), (v, t[:, ::-1], -n)]), mats["papier"], srgb(tones[i % 2]) * np.tile(0.80 + 0.28 * w.reshape(-1), 2)[:, None])
    d.put(egg_mesh((0, 0, 0.07), (0.035, 0.035, 0.03), 12, 8), mats["lack"], GOLD)
    d.done()
d = Ding("Windradstab")
d.put(tube(np.array([(0, -0.75, -0.02), (0, 0.03, -0.02)], F32), 0.017, 7), mats["holz"], srgb("fff0d8"))
d.done()

# A swing below a branch, held 1.9 above the seat
d = Ding("Schaukel")
f = lambda p: box_field(p, (0, -1.90, 0), (0.42, 0.030, 0.15), 0.02)
d.sculpt(f, (vec(-0.5, -2.0, -0.22), vec(0.5, -1.8, 0.22)), 0.018, 900, mats["quer"], srgb("e08a4e"))
for s in SIDES:
    line = np.array([(s * 0.36, -1.98, 0), (s * 0.36, -1.4, 0), (s * 0.355, 0.1, 0)], F32)
    v, t, n = tube(spline(line, 60), 0.017 * (1 + 0.16 * np.sin(np.arange(60) * 1.6)), 7)
    d.put((v, t, n), mats["filz"], srgb("f2d9a8"))
    at = np.array([(s * 0.36, y, 0.02) for y in (-1.80, -1.25, -0.70)], F32)
    leaves(d, [(q, vec(s * 0.5, 0.5, 0.6 * (-1) ** i), 0.15, [LEAF, FRESH][i % 2], 0.0) for i, q in enumerate(np.repeat(at, 3, 0) + rng.normal(0, 0.03, (9, 3)))])
    v, shade_, mask = flower_shape(6, 0.5, 0.42, 2, layers=2, bead=(6, 4))
    strew(d, v, mats["blüte"], np.stack([ROSE, WHITE, PINK]), at + vec(0, 0, 0.04), axes(np.repeat(vec(0, 0.2, 1)[None], 3, 0), np.arange(3.0)), 0.07, shade_, mask)
d.done()

export(HERE.parents[1] / "assets/requisiten/Requisiten.glb", HERE / "Requisiten.blend", uv=False)
