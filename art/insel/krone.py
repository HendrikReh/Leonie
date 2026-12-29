"""What wakes up in the Heart Tree: six grey branches above the crown, the blossom
that becomes the gate to the Whispering Woods, and the homes of the three Lumies.
Called by build.py, because the door has to fit the trunk.

The branches stand around the foot of the tree like Inselherzbaum. The gate faces
+z with its middle as the origin, a petal grows from its origin along +y.
"""

import numpy as np
from werkzeug import (
    F32,
    Ding,
    around,
    axes,
    ball,
    blend,
    box,
    chain,
    crown,
    cut,
    drift,
    egg,
    egg_mesh,
    flecks,
    flower_shape,
    heart_field,
    join,
    paint,
    rod,
    slope,
    spline,
    srgb,
    step,
    strew,
    tube,
    unit,
    vec,
)

# The first one leans over the nest and carries the green bud.
BOUGHS = [
    [(0.85, 4.20, -0.05), (1.20, 5.30, -0.42), (1.85, 6.40, -0.95), (2.05, 7.45, -1.22), (1.62, 8.28, -1.28), (0.95, 8.42, -1.18), (0.62, 8.20, -1.08)],
    [(-0.85, 4.20, -0.05), (-1.12, 5.35, -0.32), (-1.75, 6.55, -0.85), (-1.86, 7.50, -1.25), (-2.18, 8.38, -1.40)],
    [(1.32, 4.00, -0.05), (1.95, 5.30, -0.16), (2.62, 6.45, -0.38), (2.86, 7.25, -0.34), (3.22, 8.02, -0.22)],
    [(-1.32, 4.00, -0.05), (-2.02, 5.25, -0.14), (-2.62, 6.35, -0.36), (-3.02, 7.20, -0.36), (-3.12, 8.05, -0.20)],
    [(1.45, 3.60, -0.05), (2.55, 4.75, -0.12), (3.42, 5.75, -0.26), (3.78, 6.55, -0.24), (4.32, 7.22, -0.10)],
    [(-1.45, 3.60, -0.05), (-2.60, 4.70, -0.12), (-3.36, 5.70, -0.26), (-3.92, 6.45, -0.22), (-4.24, 7.28, -0.08)],
]
SIDES = (-1, 1)


def swept(line, wide, tip):
    n = len(line)
    return np.interp(np.linspace(0, 1, n), [0, 0.25, 0.7, 1], [wide, wide * 0.86, wide * 0.5, tip])


def bough(name, points, seed, bark, mats, buds, fat=0.0):
    """A branch with twigs. `fat` lets the awake one lie around the grey one."""
    rng = np.random.default_rng(seed)
    line = spline(points, 30)
    limbs = [(line, swept(line, 0.165, 0.040) + fat)]
    ends = []
    for k, at in enumerate((13, 18, 22, 26)):
        go = unit(line[at] - line[at - 2])
        side = unit(np.cross(go, vec(0.15, 0.1, 1))) * (1 if k % 2 else -1)
        long = 0.62 - 0.09 * k
        a = line[at]
        b = a + (side * 0.62 + go * 0.55) * long * 0.55
        c = a + (side * 0.75 + go * 0.95 + vec(0, 0.35, 0.25 * (-1) ** k)) * long
        twig = spline([a, b, c], 9)
        limbs.append((twig, np.linspace(0.058, 0.031, 9) + fat))
        ends.append((c, unit(c - b)))

    def field(p):
        d = None
        for path, radii in limbs:
            e = chain(p, path, radii, 0.02)
            d = e if d is None else join(d, e, 0.06)
        knots = 0.016 * drift(p, 6.0, seed) + 0.009 * drift(p, 15.0, seed + 4)
        return (d + knots) * 0.85

    d = Ding(name)
    every = np.concatenate([path for path, _ in limbs])
    pad = vec(0.24, 0.24, 0.24)
    d.sculpt(field, (every.min(0) - pad, every.max(0) + pad), 0.026, 3600, mats["rinde"], bark, reach=0.14, strength=0.7)
    if buds:
        # Closed buds, folded like little hands
        tips = ends + ([] if name.endswith("1") else [(line[-1], unit(line[-1] - line[-3]))])
        for i, (at, go) in enumerate(tips):
            big = 1.0 if i < len(ends) else 1.75
            turn = axes(go[None], np.array([rng.uniform(0, 6)]))[0]
            v, t, n = egg_mesh((0, 0.075, 0), (0.052, 0.095, 0.052), 9, 7)
            tone = blend(np.repeat(srgb("8d85a0")[None], len(v), 0), srgb("c3bccf"), step(0.0, 0.16, v[:, 1]))
            d.put(((v * big) @ turn + at, t, n @ turn), mats["filz"], tone)
            for j in range(3):
                b = j * 2 * np.pi / 3
                spin = axes((vec(np.cos(b), 2.6, np.sin(b)))[None], np.zeros(1))[0]
                v, t, n = egg_mesh((0, 0.050, 0), (0.030, 0.062, 0.018), 8, 6)
                p = v @ spin + vec(np.cos(b), 0, np.sin(b)) * 0.030
                d.put(((p * big) @ turn + at, t, (n @ spin) @ turn), mats["filz"], srgb("7a7190"))
    d.done()
    return line


def grey(v, n):
    c = blend(np.repeat(srgb("6f687f")[None], len(v), 0), srgb("a69fb4"), flecks(v, 3.4, 2.0) * 0.7)
    return blend(c, srgb("cfc9da"), 0.45 * step(0.2, 0.9, n[:, 1]))


def warm(v, n):
    c = blend(np.repeat(srgb("7d5a52")[None], len(v), 0), srgb("b98f78"), flecks(v, 3.4, 2.0) * 0.6)
    moss = step(0.05, 0.75, n[:, 1] + 0.35 * drift(v, 5, 1.0))
    return blend(c, srgb("6fbe7c"), 0.9 * moss)


# --- the gate -------------------------------------------------------------------


def petal(name, long, wide, foot, middle, tip, mats, seed, vein):
    """Plump like felt, hollow like a spoon"""
    u = 1 - (1 - np.linspace(0, 1, 25, dtype=F32)) ** 1.7
    path = np.stack([0 * u, u * long, 0.16 * long * u**2 - 0.05 * long * np.sin(np.pi * u)], 1)
    width = wide * np.sin(np.pi * np.clip(0.10 + 0.898 * u**1.15, 0, 1)) ** 0.62
    v, t, n = tube(path, width, 22, flat=0.13, hint=vec(0, 0, 1))
    out = v.copy()
    out[:, 2] += 0.55 * v[:, 0] ** 2 / wide + 0.012 * drift(v, 5, seed)
    out[:, 1] += 0.012 * drift(v, 6, seed + 3) * step(0.4, 1.0, v[:, 1] / long)
    # The hollow turns the normals of the sides inwards.
    n = unit(n - vec(1, 0, 0) * (1.1 * v[:, :1] / wide * n[:, 2:3]))
    share = v[:, 1] / long
    c = blend(np.repeat(foot[None], len(v), 0), middle, step(0.02, 0.45, share))
    c = blend(c, tip, step(0.50, 1.0, share + 0.12 * drift(v, 4, seed)))
    across = np.abs(v[:, 0]) / np.interp(share, u, np.maximum(width, 1e-3))
    lines = np.exp(-(((across - np.array([0.0, 0.42])[:, None]) / 0.10) ** 2)).max(0)
    d = Ding(name)
    d.put((out, t, n), mats["blüte"], blend(c, vein, 0.30 * lines * step(0.95, 0.35, share)))
    d.done()


def gate(mats, rng):
    petal("Torblatt1", 0.92, 0.36, srgb("2f9f73"), srgb("8fe3b4"), srgb("f4fff0"), mats, 1.0, srgb("2f9f73"))
    petal("Torblatt2", 0.66, 0.27, srgb("ffd66b"), srgb("fff1b8"), srgb("ffc4dc"), mats, 5.0, srgb("ff9fc6"))
    petal("Torkelch", 0.74, 0.20, srgb("2b7a55"), srgb("3f9f68"), srgb("7fd08a"), mats, 9.0, srgb("276a4b"))

    # A wreath of moss and pollen where the petals begin
    d = Ding("Torkranz")
    a = np.linspace(0, 2 * np.pi, 61, dtype=F32)
    ring = lambda p: np.hypot(np.hypot(p[:, 0], p[:, 1]) - 0.86, p[:, 2]) - 0.085 - 0.018 * np.sin(np.arctan2(p[:, 1], p[:, 0]) * 9 + p[:, 2] * 30) - 0.014 * drift(p, 9, 2.0)
    d.sculpt(ring, (vec(-1.05, -1.05, -0.2), vec(1.05, 1.05, 0.2)), 0.020, 5200, mats["wiese"], lambda v, n: blend(np.repeat(srgb("3f8f5c")[None], len(v), 0), srgb("8fd884"), flecks(v, 5, 3.0)))
    for i in range(54):
        b = i * 2 * np.pi / 54 + rng.normal(0, 0.03)
        r, z = 0.83 + 0.055 * (i % 3 - 1), 0.105 - 0.025 * (i % 3 != 1)
        v, t, n = egg_mesh((np.cos(b) * r, np.sin(b) * r, z), (0.024,) * 3, 7, 5)
        d.put((v, t, n), mats["zauber"], srgb(["ffe08a", "fff3c4", "ffc65c"][i % 3]))
    d.done()

    # A look into the wood: a deep bowl with trees before the light
    d = Ding("Torblick")
    bowl = lambda p: np.maximum(np.abs(egg(p, (0, 0, 0.06), (0.90, 0.90, 0.92))) - 0.020, p[:, 2] - 0.02)

    def light(v, n):
        inside = (n * -v).sum(1) > 0
        r = np.hypot(v[:, 0] / 1.05, (v[:, 1] - 0.06) / 0.92)
        c = blend(np.repeat(srgb("fdffd2")[None], len(v), 0), srgb("a8eb9c"), step(0.05, 0.45, r))
        c = blend(c, srgb("3d9d78"), step(0.40, 0.80, r))
        c = blend(c, srgb("1f6a5c"), step(0.72, 0.95, r))
        return np.where(inside[:, None], c, blend(np.repeat(srgb("2f7d55")[None], len(v), 0), srgb("62b56c"), flecks(v, 4, 7.0)))

    d.sculpt(bowl, (vec(-0.98, -0.98, -0.98), vec(0.98, 0.98, 0.10)), 0.030, 4200, mats["blatt"], light, strength=0.0)
    v, t, n = egg_mesh((0, 0.05, -0.74), (0.34, 0.40, 0.03), 26, 12)
    d.put((v, t, n), mats["zauber"], srgb("f6ffc9"))
    for depth, tone, trunks in [
        (-0.60, "6fc08a", [(-0.40, 0.030), (-0.17, 0.024), (0.12, 0.026), (0.37, 0.032)]),
        (-0.40, "358a6c", [(-0.56, 0.044), (0.27, 0.040), (0.60, 0.040)]),
        (-0.20, "1d5f55", [(-0.71, 0.060), (0.73, 0.066)]),
    ]:
        for x, r in trunks:
            path = spline([(x, -0.62, depth), (x + 0.03, -0.1, depth), (x * 0.94, 0.62, depth)], 9)
            d.put(tube(path, np.linspace(r * 1.35, r * 0.8, 9), 7), mats["blatt"], srgb(tone))
        reach = np.sqrt(max(0.90**2 - depth**2, 0.1)) * 0.80
        spots = np.array([(np.cos(b) * reach, abs(np.sin(b)) * reach * 0.92 + 0.02, depth) for b in np.linspace(0.15, np.pi - 0.15, 8)], F32)
        crown(d, mats["blatt"], spots, np.full((8, 3), 0.17, F32) * vec(1, 0.8, 0.5), 150, [srgb(tone), srgb(tone) * 1.25], rng, 0.13, loose=0.15)
        mound = lambda p, z=depth, r=reach: egg(p, (0, -0.74, z), (r, 0.26 - 0.1 * z, 0.13)) - 0.02 * drift(p, 5, 3.0)
        d.sculpt(mound, (vec(-0.95, -0.95, depth - 0.2), vec(0.95, -0.2, depth + 0.2)), 0.030, 900, mats["wiese"], blend(srgb(tone)[None], srgb("8fdc86")[None], np.array([0.35]))[0])
    for x, y, z, s in [(-0.33, -0.46, -0.28, 1.0), (-0.21, -0.48, -0.24, 0.7), (0.42, -0.44, -0.30, 0.9)]:
        d.put(tube(spline([(x, y - 0.05, z), (x, y + 0.07 * s, z)], 4), 0.018 * s, 6), mats["filz"], srgb("fff4df"))
        v, t, n = egg_mesh((x, y + 0.08 * s, z), (0.062 * s, 0.045 * s, 0.062 * s), 12, 8)
        d.put((v, t, n), mats["zauber"], srgb("8ff5d2"))
    d.done()


def leaves(line, mats, rng):
    """Tufts along the first branch. Each grows from its own place."""
    white = flower_shape(5, 0.5, 0.46, 2, across=(-1, 0, 1), bead=(5, 3))
    for i, at in enumerate((9, 13, 17, 21, 25)):
        d = Ding(f"Waldlaub{i + 1}", line[at])
        size = [0.40, 0.44, 0.42, 0.33, 0.27][i]
        behind = vec(0, 0, [0, 0, -0.08, -0.40, -0.42][i])
        go = unit(line[at] - line[at - 2])
        side = unit(np.cross(go, vec(0, 0, 1)))
        cs = behind + np.array([line[at], line[at] + side * size * 0.75 - vec(0, 0, 0.1), line[at] - side * size * 0.70 + vec(0, 0, 0.05)], F32)
        rs = np.array([(1, 0.85, 0.9), (0.72, 0.66, 0.7), (0.70, 0.62, 0.7)], F32) * size
        crown(d, mats["blatt"], cs, rs, 230, [srgb("5fbf74"), srgb("8fe08d"), srgb("3f9f68"), srgb("c4f2a2")], rng, 0.175, loose=0.5, inner=0.35)
        out = unit(rng.normal(size=(9, 3)) + vec(0, 0.3, 0.6))
        pick = rng.integers(0, 3, 9)
        v, shade_, mask = white
        strew(d, v, mats["blüte"], srgb("fffbe9"), cs[pick] + out * rs[pick] * 1.02, axes(out, rng.uniform(0, 6, 9)), rng.uniform(0.07, 0.10, 9), shade_, mask, loose=0.5)
        d.done()


# --- the homes -------------------------------------------------------------------


def flower_house(mats, rng):
    """A house with a blossom for a hat. Its foot is the origin, the door looks
    to +z. Leonie's painting replaces it one day."""
    d = Ding("Blumenhaus")
    body = lambda p: join(egg(p, (0, 0.34, 0), (0.335, 0.36, 0.315)), egg(p, (0, 0.10, 0), (0.30, 0.13, 0.29)), 0.10)
    hole = lambda p: rod(p, (0, 0.335, 0.12), (0, 0.335, 0.6), 0.205)
    walls = lambda p: cut(np.maximum(body(p), -body(p) - 0.05), hole(p), 0.03)

    def plaster(v, n):
        c = blend(np.repeat(srgb("ffe9cf")[None], len(v), 0), srgb("fff9ec"), step(0.05, 0.55, v[:, 1]))
        c = blend(c, srgb("ffc9a3"), 0.5 * step(0.14, 0.0, v[:, 1]))
        inside = body(v) < -0.025
        return np.where(inside[:, None], srgb("ffb45c"), c)

    d.sculpt(walls, (vec(-0.42, -0.06, -0.42), vec(0.42, 0.78, 0.44)), 0.013, 6500, mats["filz"], plaster, reach=0.10)
    v, t, n = egg_mesh((0, 0.32, -0.12), (0.22, 0.24, 0.04), 18, 10)
    d.put((v, t, n), mats["zauber"], srgb("ffcf74"))
    # A wreath around the door, a heart above it, a little window on the side
    a = np.linspace(0, 2 * np.pi, 29, dtype=F32)
    rim = np.stack([np.cos(a) * 0.218, 0.335 + np.sin(a) * 0.218, 0 * a + 0.240 - 0.02 * np.abs(np.sin(a))], 1)
    d.put(tube(rim, 0.030, 8), mats["rinde"], srgb("b9805c"))
    heart = lambda p: heart_field(p, (0, 0.625, 0.235), 0.095, 0.035)
    d.sculpt(heart, (vec(-0.09, 0.54, 0.17), vec(0.09, 0.70, 0.30)), 0.007, 500, mats["zauber"], srgb("ff6f9f"), size=0.05)
    for s in SIDES:
        turn = axes(vec(s * 0.93, 0.05, 0.36)[None], np.zeros(1))[0]
        at = vec(s * 0.285, 0.40, 0.125)
        for r, h, mat, tone in [(0.088, 0.030, "rinde", "b9805c"), (0.064, 0.040, "zauber", "ffdf8f")]:
            v, t, n = egg_mesh((0, 0, 0), (r, h, r), 16, 8)
            d.put((v @ turn + at, t, n @ turn), mats[mat], srgb(tone))

    # The hat: a blossom upside down, twelve petals in two rows
    top = vec(0, 0.62, 0)
    for row, (count, long, wide, drop, tone, tip) in enumerate([(9, 0.50, 0.150, 0.52, "ff8a4c", "ffc65c"), (8, 0.40, 0.135, 0.34, "ffab54", "ffe08a")]):
        for i in range(count):
            b = (i + 0.5 * row) * 2 * np.pi / count
            out = vec(np.sin(b), 0, np.cos(b))
            path = spline([top + vec(0, 0.13 + 0.05 * row, 0), top + out * long * 0.48 + vec(0, 0.13 + 0.05 * row, 0), top + out * long * 0.88 + vec(0, 0.02 - drop * 0.18 + 0.05 * row, 0), top + out * long * 1.02 + vec(0, -drop * 0.32 + 0.05 * row, 0)], 14)
            u = np.linspace(0, 1, 14)
            wide_ = wide * np.sin(np.pi * np.clip(0.10 + 0.88 * u, 0, 1)) ** 0.62
            shape = tube(path, wide_, 10, flat=0.20, hint=vec(0, 1, 0) + out * 0.5)
            far = np.linalg.norm((shape[0] - top)[:, [0, 2]], axis=1) / long
            d.put(shape, mats["blüte"], blend(np.repeat(srgb(tone)[None], len(far), 0), srgb(tip), step(0.35, 1.0, far)))
    v, t, n = egg_mesh((0, 0.80, 0), (0.135, 0.075, 0.135), 16, 9)
    d.put((v, t, n), mats["filz"], srgb("8fcf6f"))
    stalk = spline([(0, 0.84, 0), (0.02, 0.95, 0.01), (0.09, 1.02, 0.02)], 9)
    d.put(tube(stalk, np.linspace(0.030, 0.020, 9), 8), mats["blatt"], srgb("5fae5c"))
    for turn_, go in [(0.4, (-0.8, 0.45, 0.3)), (1.1, (0.9, 0.35, 0.1))]:
        path = spline([(0.01, 0.90, 0), vec(0.01, 0.90, 0) + vec(*go) * 0.12 + vec(0, 0.02, 0), vec(0.01, 0.88, 0) + vec(*go) * 0.24], 9)
        d.put(tube(path, 0.055 * np.sin(np.pi * np.linspace(0.06, 0.97, 9)) ** 0.8, 8, flat=0.25), mats["blatt"], srgb("7fcf72"))
    # The doorstep is a leaf, a twig carries it all.
    path = spline([(0, 0.03, 0.20), (0, 0.045, 0.36), (0, 0.005, 0.56)], 12)
    d.put(tube(path, 0.185 * np.sin(np.pi * np.linspace(0.16, 0.97, 12)) ** 0.7, 12, flat=0.16), mats["blatt"], srgb("79c96b"))
    seat = lambda p: egg(p, (0, -0.02, 0), (0.33, 0.070, 0.32)) - 0.02 * drift(p, 8, 2.0)
    d.sculpt(seat, (vec(-0.45, -0.14, -0.45), vec(0.45, 0.10, 0.45)), 0.022, 900, mats["wiese"], srgb("7cc47a"))
    d.done()


def house_twig(mats):
    """From the left side of the heart out to the house beside the resting place"""
    points = [(-1.28, 3.02, 0.02), (-1.85, 2.84, 0.28), (-2.50, 2.50, 0.52), (-3.24, 2.50, 0.82), (-3.76, 2.78, 0.92)]
    line = spline(points, 24)
    fork = spline([line[15], line[15] + vec(-0.10, 0.10, 0.22), line[15] + vec(-0.30, 0.34, 0.36)], 8)
    limbs = [(line, np.linspace(0.135, 0.085, 24)), (fork, np.linspace(0.050, 0.030, 8))]
    field = lambda p: (join(chain(p, *limbs[0], 0.02), chain(p, *limbs[1], 0.02), 0.06) + 0.014 * drift(p, 6.0, 44)) * 0.85
    d = Ding("Hausast", points[0])
    every = np.concatenate([path for path, _ in limbs])
    d.sculpt(field, (every.min(0) - 0.24, every.max(0) + 0.24), 0.024, 2400, mats["rinde"], warm, reach=0.14, strength=0.7)
    for i, (at, go) in enumerate([(fork[-1], (-0.5, 0.8, 0.3)), (fork[-1], (0.5, 0.7, 0.5)), (line[11], (0.1, -0.7, 0.6))]):
        path = spline([at, at + vec(*go) * 0.13 + vec(0, 0.03, 0), at + vec(*go) * 0.27], 9)
        d.put(tube(path, 0.062 * np.sin(np.pi * np.linspace(0.06, 0.985, 9)) ** 0.8, 8, flat=0.22), mats["blatt"], srgb(["7fcf72", "62b56c", "8fe08d"][i]))
    d.done()


def dew_nest(mats, rng):
    """A cup of leaves between the roots. The drop above it is drawn by the game."""
    d = Ding("Taunest")
    for i in range(7):
        b = i * 2 * np.pi / 7 + 0.2
        out = vec(np.sin(b), 0, np.cos(b))
        path = spline([out * 0.05, out * 0.26 + vec(0, -0.01, 0), out * 0.42 + vec(0, 0.12, 0), out * 0.47 + vec(0, 0.27 + 0.05 * (i % 2), 0)], 13)
        wide = 0.155 * np.sin(np.pi * np.clip(np.linspace(0.12, 0.98, 13), 0, 1)) ** 0.75
        shape = tube(path, wide, 10, flat=0.14, hint=vec(0, 1, 0) - out)
        d.put(shape, mats["blatt"], blend(np.repeat(srgb("2f8f86")[None], len(shape[0]), 0), srgb("a6f0cf"), step(0.0, 0.30, shape[0][:, 1])))
    pad = lambda p: egg(p, (0, 0.05, 0), (0.25, 0.075, 0.25)) - 0.012 * drift(p, 10, 4.0)
    d.sculpt(pad, (vec(-0.32, -0.06, -0.32), vec(0.32, 0.18, 0.32)), 0.016, 1100, mats["filz"], lambda v, n: blend(np.repeat(srgb("66d4ee")[None], len(v), 0), srgb("d8fbff"), step(0.02, 0.12, v[:, 1])))
    for i in range(15):
        # On the inner side of the leaves
        b, u = (i % 7) * 2 * np.pi / 7 + 0.2 + rng.uniform(-0.16, 0.16), rng.uniform(0.0, 1.0)
        s = rng.uniform(0.014, 0.028)
        r = 0.33 + 0.10 * u
        v, t, n = egg_mesh((np.sin(b) * r, 0.085 + 0.20 * u**1.6, np.cos(b) * r), (s, s, s), 9, 7)
        d.put((v, t, n), mats["kristall"], srgb("c9f6ff"))
    d.done()


def tiny_door(mats, wood):
    """A door for somebody small. The hinge is the origin of the leaf."""
    # Where the trunk is in front, and which way it looks there
    x, y = 0.10, 0.98
    z = np.linspace(1.6, 0.0, 800, dtype=F32)
    hit = z[np.argmax(wood(np.stack([0 * z + x, 0 * z + y, z], 1)) < 0)]
    out = slope(wood, np.array([[x, y, hit]], F32))[0]
    out = unit(vec(out[0], out[1] * 0.35, out[2]))
    yaw = float(np.arctan2(out[0], out[2]))
    print("door", (x, y, round(float(hit), 3)), "yaw", round(yaw, 3), out)
    d = Ding("Stammtür")
    arch = lambda p, r, high: np.where(p[:, 1] > 0, np.hypot(p[:, 0], p[:, 1]) - r, np.maximum(np.abs(p[:, 0]) - r, -p[:, 1] - high))
    # Stones around the door
    for i in range(11):
        u = i / 10
        if u < 0.2 or u > 0.8:
            s = -1 if u < 0.2 else 1
            row = i if i < 2 else 10 - i
            at = vec(s * 0.262, -0.235 + row * 0.13, 0.02)
        else:
            b = np.pi * (0.8 - u) / 0.6
            at = vec(np.cos(b) * 0.262, np.sin(b) * 0.262, 0.02)
        v, t, n = egg_mesh(at, (0.066, 0.062, 0.070), 12, 8)
        v = v + 0.008 * drift(v, 14, 3.0 + i)[:, None]
        d.put((v, t, n), mats["fels"], srgb(["d9b7dd", "c49fd0", "ecd2ea"][i % 3]))
    back = lambda p: np.maximum(arch(p, 0.225, 0.28), np.abs(p[:, 2] + 0.05) - 0.05)
    d.sculpt(back, (vec(-0.28, -0.34, -0.14), vec(0.28, 0.28, 0.04)), 0.014, 700, mats["filz"], lambda v, n: blend(np.repeat(srgb("ffb65f")[None], len(v), 0), srgb("7a3f4f"), step(0.02, 0.24, np.hypot(v[:, 0], v[:, 1] + 0.05))), strength=0.0)
    sill = lambda p: box(p, (0, -0.315, 0.09), (0.30, 0.036, 0.13), 0.03)
    d.sculpt(sill, (vec(-0.36, -0.40, -0.1), vec(0.36, -0.24, 0.28)), 0.014, 600, mats["quer"], srgb("a9745f"))
    # Above it hangs his sign, a big button with four holes.
    v, t, n = egg_mesh((0, 0.385, 0.075), (0.092, 0.092, 0.030), 22, 9)
    d.put((v, t, n), mats["lack"], srgb("ff7fb0"))
    ring_ = np.linspace(0, 2 * np.pi, 25, dtype=F32)
    d.put(tube(np.stack([np.cos(ring_) * 0.074, 0.385 + np.sin(ring_) * 0.074, 0 * ring_ + 0.092], 1), 0.013, 7), mats["lack"], srgb("ffb1cf"))
    for x_ in SIDES:
        for y_ in SIDES:
            v, t, n = egg_mesh((x_ * 0.026, 0.385 + y_ * 0.026, 0.103), (0.0125, 0.0125, 0.006), 8, 6)
            d.put((v, t, n), mats["lack"], srgb("8f3f68"))
    d.done()

    leaf = Ding("Stammtürblatt")
    shape = lambda p: np.maximum(arch(p - vec(0.200, 0, 0), 0.195, 0.265), np.abs(p[:, 2]) - 0.022) - 0.008

    def planks(v, n):
        c = blend(np.repeat(srgb("8f7be0")[None], len(v), 0), srgb("b7a6f5"), flecks(v * vec(3, 0.6, 1), 5, 2.0))
        gap = np.exp(-(((v[:, 0] - 0.2 + 0.13) % 0.13 - 0.065) / 0.008) ** 2)
        return blend(c, srgb("54429a"), 0.8 * gap)

    leaf.sculpt(shape, (vec(-0.05, -0.33, -0.06), vec(0.45, 0.25, 0.06)), 0.0075, 4600, mats["holz"], planks, size=0.06)
    v, t, n = egg_mesh((0.335, -0.03, 0.045), (0.026, 0.026, 0.022), 12, 8)
    leaf.put((v, t, n), mats["zauber"], srgb("ffd36b"))
    window = lambda p: heart_field(p, (0.200, 0.045, 0.028), 0.115, 0.022)
    leaf.sculpt(window, (vec(0.10, -0.05, -0.02), vec(0.30, 0.13, 0.07)), 0.007, 500, mats["zauber"], srgb("ffe08a"), size=0.05)
    for y_ in (0.07, -0.18):
        band = spline([(0.0, y_, 0.030), (0.08, y_, 0.034), (0.15, y_ + 0.012, 0.032)], 7)
        leaf.put(tube(band, np.linspace(0.020, 0.010, 7), 7), mats["lack"], srgb("e9b65c"))
    leaf.done()


def build(mats, wood):
    rng = np.random.default_rng(2612)
    for name in ("filz", "holz", "quer", "lack"):
        mats.setdefault(name, paint(name, roughness=0.3 if name == "lack" else 0.9))
    for i, points in enumerate(BOUGHS):
        line = bough(f"Grauast{i + 1}", points, 31 + i, grey, mats, True)
        if i == 0:
            bough("Waldast", points, 31, warm, mats, False, 0.012)
            leaves(line, mats, rng)
    gate(mats, rng)
    flower_house(mats, rng)
    house_twig(mats)
    dew_nest(mats, rng)
    tiny_door(mats, wood)
