"""Leonie's hair and sequin bow. Locks are traced over the head and shoulders."""

import numpy as np
from gesicht import EYE, SIDES, hairline, head, skull
from kleider import HAT_AT, HAT_UP, hoodie
from stoff import (
    F32,
    bell,
    cards,
    egg_mesh,
    sample,
    settle,
    shade,
    sheet,
    slope,
    spline,
    srgb,
    step,
    tube,
    unit,
    vec,
)

ROOT = srgb("2f1d16")
WARM = srgb("56372a")
TIP = srgb("684435")
PART = 0.016


def scalp_points(rng, count, low=0.0):
    """Even random roots between the hairline and the crown."""
    out = []
    while sum(map(len, out)) < count:
        d = unit(rng.normal(size=(4000, 3)).astype(F32))
        p = vec(0, 0.022, 1.092) + d * vec(0.145, 0.166, 0.153)
        above = p[:, 2] - hairline(p[:, 1])
        depth = above / 0.10
        ear = (np.abs(p[:, 0]) > 0.12) & (np.abs(p[:, 1] - 0.010) < 0.030) & (p[:, 2] < 1.052)
        out.append(p[(above > 0.001) & (depth >= low) & ~ear])
    return settle(skull, np.concatenate(out)[:count], 0.0, 3)


def front_roots(rng, count):
    """A dense, slightly broken row along the hairline."""
    s = rng.choice([-1, 1], count)
    y = np.interp(rng.uniform(0, 1, count), [0, 0.62, 1], [-0.139, -0.085, -0.036])
    x = s * np.sqrt(np.clip(1 - ((y - 0.022) / 0.163) ** 2 - 0.10, 0, 1)) * 0.140
    x = np.where(y < -0.120, rng.uniform(-0.078, 0.078, count), x)
    middle = rng.random(count) < 0.14
    x = np.where(middle, rng.normal(PART, 0.010, count), x)
    y = np.where(middle, -0.139, y)
    p = np.stack([x, y, hairline(y) + rng.uniform(-0.004, 0.007, count)], 1).astype(F32)
    p = settle(skull, p, 0.0, 5)
    p[:, 2] = np.maximum(p[:, 2], hairline(p[:, 1]) - 0.003)
    return settle(skull, p, 0.0, 3)


def trace(roots, height, steps, stride, rng, goal, body=None, start=0.0005, hat=False):
    """Grow every lock at once. The field of the body keeps it on the surface."""
    count = len(roots)
    p = roots.copy()
    paths = [p.copy()]
    normals = [unit(slope(skull, p))]
    # Neighbouring locks share their waves and form broad, soft strands.
    x, y, z = roots.T
    phase = 2.6 * np.sin(x * 31 + 1.3) + 2.2 * np.sin(y * 27 + z * 19) + rng.normal(0, 0.45, count)
    rate = 19 + 2.5 * np.sin(x * 23 + y * 17) + rng.normal(0, 0.8, count)
    sway = rng.uniform(0.55, 1.25, count)
    last = None
    for i in range(1, steps):
        travelled = i * stride
        n = unit(slope(skull, p))
        d = goal(p, n, travelled, phase, rate, sway)
        if last is not None:
            d = unit(d * 0.55 + last * 0.45)
        last = d
        p = p + d * (stride if np.isscalar(stride) else stride[:, None])
        want = start + (height - start) * step(0.0, 0.030, np.asarray(travelled) * np.ones(count))
        if hat:
            want = want * (1 - 0.85 * step(-0.035, 0.0, (p - HAT_AT) @ HAT_UP))
        for _ in range(2):
            gap = sample(skull, p)
            g = unit(slope(skull, p))
            push = np.maximum(want - gap, 0)
            # Hair on the head stays close to it. Below the ears it hangs freely.
            hold = step(1.000, 1.045, p[:, 2]) * np.maximum(gap - want, 0)
            p = p + g * (push - hold)[:, None]
            if body is not None:
                gap = sample(body, p)
                near = gap < height + 0.008
                if near.any():
                    g = unit(slope(body, p[near]))
                    p[near] += g * np.maximum(height[near] * 0.7 + 0.008 - gap[near], 0)[:, None]
        paths.append(p.copy())
        normals.append(n)
    return np.stack(paths, 1), np.stack(normals, 1)


def smooth_paths(paths, rounds=2):
    for _ in range(rounds):
        paths[:, 1:-1] = 0.25 * paths[:, :-2] + 0.5 * paths[:, 1:-1] + 0.25 * paths[:, 2:]
    return paths


def combed(p, n):
    """Swept back from the side part, over the ears and down the back."""
    x, y, z = p.T
    away = np.tanh((x - PART) / 0.030)
    front = step(-0.02, -0.12, y)
    d = np.stack(
        [
            away * (0.62 + 0.60 * front),
            0.62 * front + 0.30 + 0.55 * step(0.06, 0.13, np.abs(x)) * step(0.075, 0.02, y),
            0.05 * front - 0.95 * step(0.02, 0.12, np.abs(x)) - 0.75 * step(0.05, 0.15, y),
        ],
        1,
    )
    # Tuck the sides behind the ears.
    ear = step(0.095, 0.122, np.abs(x)) * step(1.120, 1.070, z) * step(0.056, 0.030, y) * step(0.95, 0.98, z)
    d += ear[:, None] * np.array([0, 2.2, 0.80])
    d = d - n * (d * n).sum(1, keepdims=True)
    return unit(d)


def loose(forward):
    """Long waves for every day. A few locks fall over the front of the shoulder."""

    def goal(p, n, travelled, phase, rate, sway):
        x, y, z = p.T
        d = combed(p, n)
        free = step(1.040, 0.965, z)
        side = np.sign(x) * step(0.0, 0.03, np.abs(x))
        wave = np.sin(z * rate * 1.8 + phase)
        curl = np.cos(z * rate * 1.8 + phase + 0.7)
        # The hair fans out behind the shoulders before it falls.
        fan = 0.60 * side * step(0.80, 0.90, z) * step(0.240, 0.165, np.abs(x)) - 0.25 * side * step(0.225, 0.260, np.abs(x))
        behind = np.stack(
            [
                0.54 * wave * sway + fan,
                0.36 * curl * sway + 0.30 * step(0.080, 0.02, y) - 0.16 * step(0.185, 0.23, y),
                np.full(len(p), -1.0),
            ],
            1,
        )
        ahead = np.stack(
            [
                0.50 * wave * sway + 0.55 * side * step(0.155, 0.125, np.abs(x)) - 0.5 * side * step(0.165, 0.190, np.abs(x)),
                0.20 * curl * sway - 0.62 * step(0.955, 0.900, z) * step(-0.085, -0.035, y),
                np.full(len(p), -1.0),
            ],
            1,
        )
        hang = np.where(forward[:, None], ahead, behind)
        return unit(d * (1 - free)[:, None] + unit(hang) * free[:, None])

    return goal


GATHER = vec(0.1440, 0.0560, 0.9600)


def gathered(p, n, travelled, phase, rate, sway):
    """Drawn together at the start of the braids."""
    d = combed(p, n)
    x, y, z = p.T
    s = np.where(x > PART * 0.4, 1.0, -1.0)
    to = np.stack([s * GATHER[0], np.full(len(p), GATHER[1]), np.full(len(p), GATHER[2])], 1) - p
    far = np.linalg.norm(to, axis=1)
    pull = step(0.17, 0.05, far)[:, None]
    back = step(0.03, 0.10, y)[:, None]
    flow = d * (1 - 0.55 * back) + unit(to) * (0.35 + 0.65 * back)
    return unit(flow * (1 - pull) + unit(to) * pull * 1.6)


def hair_color(count, steps, rng, along=None, deep=0.0):
    s = np.linspace(0, 1, steps)[None, :, None]
    if along is not None:
        s = along[..., None]
    own = rng.uniform(0.80, 1.20, (count, 1, 1))
    red = rng.normal(0, 0.045, (count, 1, 1)) * np.array([1.0, 0.1, -0.7])
    c = ROOT * (1 - step(0.0, 0.30, s)) + WARM * step(0.0, 0.30, s)
    c = c * (1 - step(0.55, 1.0, s)) + TIP * step(0.55, 1.0, s)
    c = c * own * (1 + red) * (1 - deep)
    # Two or three sun-warmed locks
    light = (rng.random((count, 1, 1)) < 0.10) * 0.28
    return np.clip(c * (1 + light), 0, 1).astype(F32)


def lay(fig, mats, paths, normals, width, rng, columns=(0, 6), weights=None, deep=0.0, whole=None, bow=0.0, along=None):
    count, steps = paths.shape[:2]
    tangent = unit(np.gradient(paths, axis=1))
    side = unit(np.cross(tangent, normals))
    roll = rng.normal(0, 0.16, (count, 1, 1))
    side = unit(side + normals * roll)
    column = rng.integers(columns[0], columns[1], count)
    shape, uv = cards(paths.astype(F32), side.astype(F32), normals.astype(F32), width.astype(F32), column, 8, 0.02, 0.995, bow)
    k = 3 if bow else 2
    color = np.repeat(hair_color(count, steps, rng, along, deep)[:, :, None], k, 2).reshape(-1, 3)
    if whole is not None:
        ao = shade(whole, shape[0], shape[2], 0.05, 0.55)
        color = color * ao[:, None]
    v = shape[0]
    fig.add(shape, mats["haar"], color, weights(v) if callable(weights) else weights, uv)


def falling(v):
    """Loose hair swings from its own joint. Front locks move less."""
    w = step(1.030, 0.880, v[:, 2])
    w = w * (0.30 + 0.70 * step(-0.02, 0.06, v[:, 1]))
    return {"Hair": w, "Head": 1 - w}


def taper(steps, root, mid, tip, at=0.35):
    s = np.linspace(0, 1, steps)
    return np.interp(s, [0, 0.10, at, 0.80, 1.0], [root, (root + mid) / 2, mid, mid * 0.80, tip])


def add_cap(fig, mats, gather):
    """Dark layer under the locks, so the scalp never shows through."""
    a = np.arange(96) * 2 * np.pi / 96
    rows = []
    for f in np.linspace(0.0, 1, 34):
        polar = 0.02 + (2.30 - 0.02) * f
        d = np.stack([np.sin(polar) * np.cos(a), np.sin(polar) * np.sin(a), np.full(96, np.cos(polar))], 1)
        rows.append(vec(0, 0.022, 1.092) + d * vec(0.142, 0.163, 0.150))
    p = np.array(rows, F32).reshape(-1, 3)
    p = settle(skull, p, 0.0, 3)
    limit = hairline(p[:, 1]) + 0.0100
    above = p[:, 2] - limit
    p[:, 2] = np.maximum(p[:, 2], limit)
    p = settle(skull, p, 0.0, 3)
    p = p + unit(slope(skull, p)) * (-0.0014 + 0.0085 * step(0.002, 0.040, above))[:, None]
    v, t, n = sheet(p.reshape(34, 96, 3), wrap=True)
    keep = (above[t] > -0.004).any(1)
    t = t[keep]
    n = unit(slope(skull, v))
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    if (face * n[t[:, 0]]).sum() < 0:
        t = t[:, ::-1]
    uv = np.repeat(np.array([[0.31, 0.75]], F32), len(v), 0)
    color = np.repeat((ROOT * 0.75)[None], len(v), 0)
    fig.add((v, t, n), mats["trikot"], color, "Head", uv)


def wisps(fig, mats, rng, count=110):
    """Fine baby hair around the forehead and temples."""
    roots = front_roots(rng, count)
    n = unit(slope(skull, roots))
    s = np.where(roots[:, 0] > PART * 0.6, 1.0, -1.0)
    go = np.stack([s * rng.uniform(0.5, 1.3, count), rng.uniform(-0.1, 0.9, count), rng.uniform(-0.7, 0.30, count)], 1)
    go = unit(go - n * (go * n).sum(1, keepdims=True))
    long = rng.uniform(0.022, 0.058, (count, 1))
    steps = 9
    bend = rng.uniform(0.5, 1.2, (count, 1))
    rise = rng.uniform(0.0010, 0.0065, (count, 1))
    q = roots.copy()
    paths = []
    for k in range(steps):
        p = settle(skull, q.astype(F32), 0.0, 1) + n * (0.0012 + rise * k / steps)
        paths.append(p)
        go = unit(go + np.stack([s * 0.06, np.full(count, 0.10), np.full(count, -0.17)], 1) * bend)
        q = q + go * long / steps
    paths = smooth_paths(np.stack(paths, 1).astype(F32))
    normals = np.repeat(n[:, None], steps, 1)
    width = taper(steps, 0.0012, 0.0036, 0.0014)[None] * rng.uniform(0.7, 1.3, (count, 1))
    lay(fig, mats, paths, normals, width, rng, (6, 8), "Head")


def crown_hair(fig, mats, rng, goal, steps, stride, weights, body=None, forward=0.0, whole=None, scale=1.0, hat=False):
    """Three layers over the scalp, ending in a finely broken hairline."""
    layers = [
        (scalp_points(rng, int(340 * scale), 0.02), 0.0080, 0.0170, 0.20),
        (scalp_points(rng, int(420 * scale), 0.03), 0.0145, 0.0145, 0.06),
        (front_roots(rng, int(340 * scale)), 0.0165, 0.0098, 0.0),
        (scalp_points(rng, int(260 * scale), 0.05), 0.0205, 0.0090, 0.0),
    ]
    for i, (roots, height, wide, deep) in enumerate(layers):
        if hat:
            roots = roots[(roots - HAT_AT) @ HAT_UP < 0.030]
        count = len(roots)
        heights = height * rng.uniform(0.82, 1.18, count)
        ahead = (rng.random(count) < forward) & (np.abs(roots[:, 0]) > 0.045)
        g = goal(ahead) if goal is loose else goal
        long = rng.uniform(0.86, 1.07, count)
        paths, normals = trace(roots, heights, steps, stride * long, rng, g, body, hat=hat)
        paths = smooth_paths(paths)
        # Below the head the hair turns outwards like one soft volume.
        z = paths[..., 2]
        free = step(1.02, 0.93, z)[..., None]
        outward = np.stack([paths[..., 0] * 1.2, paths[..., 1] - 0.030, np.full(z.shape, 0.02)], -1)
        normals = unit(normals * (1 - free) + unit(outward) * free)
        width = taper(steps, 0.0042 if i != 2 else 0.0022, wide, 0.0046)[None] * rng.uniform(0.8, 1.2, (count, 1))
        # Rounded cards where they shape the silhouette, flat ones in between.
        lay(fig, mats, paths, normals, width, rng, (0, 6), weights, deep, whole, bow=0.16 if i in (1, 2) else 0.0)
    # Fine locks that begin on the skin dissolve the hairline.
    roots = front_roots(rng, int(260 * scale))
    roots = settle(skull, roots - vec(0, 0, 1) * rng.uniform(0.001, 0.013, (len(roots), 1)), 0.0, 3)
    count = len(roots)
    paths, normals = trace(roots, rng.uniform(0.010, 0.019, count), 12, rng.uniform(0.007, 0.012, count), rng, goal(np.zeros(count, bool)) if goal is loose else goal, body, hat=hat)
    paths = smooth_paths(paths)
    lay(fig, mats, paths, normals, taper(12, 0.0012, 0.0046, 0.0016)[None] * rng.uniform(0.7, 1.4, (count, 1)), rng, (6, 8), "Head", 0.0, whole)
    # Single stray hairs outside the silhouette
    roots = scalp_points(rng, int(130 * scale), 0.10)
    if hat:
        roots = roots[(roots - HAT_AT) @ HAT_UP < -0.010]
    heights = rng.uniform(0.021, 0.030, len(roots))
    g = goal(np.zeros(len(roots), bool)) if goal is loose else goal
    paths, normals = trace(roots, heights, steps, stride * rng.uniform(0.7, 1.08, len(roots)), rng, g, body, hat=hat)
    paths = smooth_paths(paths) + np.cumsum(rng.normal(0, 0.0012, paths.shape), 1)
    lay(fig, mats, paths, normals, taper(steps, 0.002, 0.0055, 0.002)[None] * np.ones((len(roots), 1)), rng, (6, 8), weights, 0.0, whole)


def shoulders(p):
    return hoodie(p)


def add_loose(fig, mats):
    rng = np.random.default_rng(2705)
    add_cap(fig, mats, False)
    crown_hair(fig, mats, rng, loose, 21, 0.0318, falling, shoulders, 0.26, head)
    # A full inner layer keeps the back opaque.
    count = 180
    angle = rng.uniform(-0.12, 1.12, count) * np.pi
    roots = np.stack([0.118 * np.cos(angle), 0.040 + 0.105 * np.sin(angle), rng.uniform(0.98, 1.05, count)], 1).astype(F32)
    roots = settle(skull, roots, 0.004, 3)
    heights = rng.uniform(0.004, 0.012, count)
    paths, normals = trace(roots, heights, 16, 0.0285 * rng.uniform(0.85, 1.1, count), rng, loose(np.zeros(count, bool)), shoulders, 0.004)
    paths = smooth_paths(paths, 3)
    outward = unit(np.stack([paths[..., 0], paths[..., 1] - 0.02, np.full(paths.shape[:2], 0.0)], -1))
    lay(fig, mats, paths, outward, taper(16, 0.012, 0.0185, 0.005)[None] * np.ones((count, 1)), rng, (0, 6), falling, 0.16, None)
    wisps(fig, mats, rng)


def add_braided(fig, mats):
    rng = np.random.default_rng(139)
    add_cap(fig, mats, True)
    crown_hair(fig, mats, rng, gathered, 14, 0.0204, "Head", None, 0.0, head, 0.95, True)
    wisps(fig, mats, rng, 120)
    for s, side in SIDES:
        braid(fig, mats, rng, s, side)


def braid_line(s):
    return spline(
        [
            (s * 0.1400, 0.0540, 0.9780), (s * 0.1500, 0.0480, 0.9450), (s * 0.1660, 0.0220, 0.8900), (s * 0.1800, -0.0240, 0.8300),
            (s * 0.1840, -0.0640, 0.7650), (s * 0.1790, -0.0860, 0.7000), (s * 0.1730, -0.0980, 0.6400),
        ],
        110,
    )


def plait(v, side):
    """A second joint halfway down makes the braid swing like a rope."""
    low = step(0.850, 0.730, v[:, 2])
    return {"Braid" + side: 1 - low, "BraidTip" + side: low}


def braid(fig, mats, rng, s, side):
    """Three plump strands really cross over each other and keep their fine hair."""
    line = braid_line(s)
    d = unit(np.gradient(line, axis=0))
    out = unit(np.stack([np.full(110, s * 0.75), np.full(110, -0.70), np.zeros(110)], 1))
    out = unit(out - d * (out * d).sum(1, keepdims=True))
    across = np.cross(d, out)
    t = np.linspace(0, 1, 110)
    size = np.interp(t, [0, 0.12, 0.55, 1.0], [0.0170, 0.0190, 0.0165, 0.0115])
    turns = 5.2
    for j in range(3):
        a = 2 * np.pi * (turns * t + j / 3)
        path = line + across * (np.sin(a) * size * 0.92)[:, None] + out * (np.sin(2 * a) * size * 0.46)[:, None]
        path = path.astype(F32)
        # Flattened, leaf-shaped lock with the fibres following the plait.
        n = 14
        dd = unit(np.gradient(path, axis=0))
        aa = unit(np.cross(dd, out))
        bb = np.cross(aa, dd)
        turn = np.arange(n) * 2 * np.pi / n
        swell = 0.86 + 0.20 * np.abs(np.cos(a))
        ring = (
            path[:, None]
            + (np.cos(turn)[None, :, None] * aa[:, None] * 0.92 + np.sin(turn)[None, :, None] * bb[:, None] * 0.74)
            * (size * swell)[:, None, None]
        )
        v, tri, normal = sheet(ring, wrap=True)
        if (normal * (v - np.repeat(path, n, 0))).sum() < 0:
            tri, normal = tri[:, ::-1], -normal
        u = np.tile(np.concatenate([np.arange(n // 2), np.arange(n // 2, 0, -1)]) / (n // 2), 110)
        uv = np.stack([(1 + j + 0.06 + 0.88 * u) / 8, 1 - (0.30 + np.repeat(t * 2.6 % 1.0, n) * 0.0 + 0.30 * np.abs((np.repeat(t, n) * 5) % 2 - 1))], 1)
        ao = 0.58 + 0.42 * step(-0.35, 0.75, np.repeat(np.sin(2 * a), n) * 0.5 + (normal * np.repeat(out, n, 0)).sum(1) * 0.7)
        tone = [WARM, WARM * 0.88, WARM * 1.10][j]
        fig.add((v, tri, normal), mats["haarfest"], np.clip(tone * ao[:, None], 0, 1), plait(v, side), uv.astype(F32))
        # Loose fibres over every strand
        count = 26
        angle = rng.uniform(0, 2 * np.pi, count)
        begin = rng.integers(0, 74, count)
        long = 28
        idx = begin[:, None] + np.arange(long)[None]
        spread_ = rng.uniform(1.00, 1.13, (count, 1)) + 0.10 * np.sin(np.linspace(0, np.pi, long))[None] * rng.uniform(0, 1, (count, 1))
        off = np.cos(angle)[:, None, None] * aa[idx] * 0.92 + np.sin(angle)[:, None, None] * bb[idx] * 0.74
        paths = path[idx] + off * ((size * swell)[idx] * spread_)[..., None]
        lay(fig, mats, paths, unit(off), taper(long, 0.0014, 0.0050, 0.0010)[None] * np.ones((count, 1)), rng, (4, 8), lambda q: plait(q, side))
    # Soft knitted band and the brush below it
    end, go = line[-1], d[-1]
    for k in range(3):
        c = end + go * (0.0065 * k - 0.004)
        a = np.linspace(0, 2 * np.pi, 26)
        r = 0.0148 + 0.0010 * np.sin(k * 2)
        loop = c + np.cos(a)[:, None] * across[-1] * r + np.sin(a)[:, None] * out[-1] * r * 0.86 + go * (0.0014 * np.sin(2 * a + k))[:, None]
        fig.add(tube(loop.astype(F32), 0.0040, 8), mats["filz"], [srgb("cfc4c0"), srgb("b9b2c4"), srgb("d9cfca")][k], "BraidTip" + side, size=0.06)
    count = 64
    a = rng.uniform(0, 2 * np.pi, count)
    r = np.sqrt(rng.uniform(0, 1, count))
    start = end + go * 0.010 + (np.cos(a) * r)[:, None] * across[-1] * 0.0100 + (np.sin(a) * r)[:, None] * out[-1] * 0.0090
    steps = 12
    q = np.linspace(0, 1, steps)[None, :, None]
    long = rng.uniform(0.066, 0.108, count)[:, None, None]
    fan = (np.cos(a) * r)[:, None, None] * across[-1] + (np.sin(a) * r)[:, None, None] * out[-1]
    bend = vec(s * 0.030, -0.006, 0.0)
    paths = start[:, None] + go * q * long + fan * 0.0165 * np.sin(q * 2.2) + bend * q**2 * rng.uniform(0.5, 1.2, (count, 1, 1))
    normals = unit(fan + out[-1] * 0.25 + 1e-4) * np.ones((1, steps, 1))
    lay(fig, mats, paths, normals, taper(steps, 0.0040, 0.0075, 0.0020)[None] * np.ones((count, 1)), rng, (0, 6), "BraidTip" + side, bow=0.2)


# --- sequin bow ----------------------------------------------------------------------


def wing(u, v, s, puff):
    """u from the knot to the outer edge, v from the lower to the upper corner."""
    reach = 0.012 + 0.182 * u - 0.018 * u * v * v
    tall = 0.020 + 0.069 * u**0.85
    x = s * reach
    z = v * tall + 0.012 * u + 0.012 * u * u * (1 if s > 0 else 0.4)
    edge = np.clip(1 - v * v, 0, 1) ** 0.5 * np.clip(1 - (2 * u - 1) ** 4, 0, 1) ** 0.5
    y = puff * edge * (0.027 + 0.004 * np.cos(v * 7)) + 0.012 * np.sin(v * 4.2 + s) * u * (1 - 0.4 * u)
    tilt = 0.27 if s > 0 else 0.06
    xx = x * np.cos(tilt) - s * z * np.sin(tilt)
    zz = s * x * np.sin(tilt) + z * np.cos(tilt)
    return np.stack([xx, y, zz], -1).astype(F32)


def add_bow(fig, mats):
    rng = np.random.default_rng(12)
    band = []
    base = vec(-0.004, -0.0310, 1.2745)
    ramp = [srgb(k) for k in ("2b3aa0", "1fa7c9", "7fce4a", "f2c63f", "f08a50", "d94a86", "a52c80", "6a2480", "35206e")]
    for s in (-1, 1):
        # Lining underneath, so no gap opens between the sequins.
        for puff in (-1, 1):
            u, v = np.meshgrid(np.linspace(0, 1, 26), np.linspace(-1, 1, 24), indexing="ij")
            p = wing(u, v, s, puff * 0.93) + base
            sv, st, sn = sheet(p)
            want = np.array([0, puff, 0])
            if (sn @ want).sum() < 0:
                st, sn = st[:, ::-1], -sn
            fig.add((sv, st, sn), mats["filz"], srgb("3b1f5f"), "Head")
            discs = []
            rows = 21
            for i in range(rows):
                uu = (i + 0.5) / rows
                tall = 0.020 + 0.069 * uu**0.85
                count = int(2 * tall / 0.0088) + 1
                for j in range(count + 1):
                    vv = -1 + 2 * (j + 0.5 * (i % 2)) / count
                    if abs(vv) <= 1.0:
                        discs.append((uu, vv))
            q = np.array(discs, F32) + rng.normal(0, 0.004, (len(discs), 2))
            q[:, 1] = np.clip(q[:, 1], -1, 1)
            c = wing(q[:, 0], q[:, 1], s, puff)
            du = wing(q[:, 0] + 0.02, q[:, 1], s, puff) - c
            dv = wing(q[:, 0], np.clip(q[:, 1] * 0.97, -1, 1) + 0.02, s, puff) - wing(q[:, 0], np.clip(q[:, 1] * 0.97, -1, 1), s, puff)
            n = unit(np.cross(du, dv))
            n = n * np.sign((n * want).sum(1, keepdims=True) + 1e-6)
            sequins(fig, mats, rng, c + base, n, q, ramp, s)
        # A blue rim of overlapping sequins
        rim = [(x, 1.0) for x in np.linspace(0.06, 1, 22)] + [(1.0, y) for y in np.linspace(1, -1, 26)] + [(x, -1.0) for x in np.linspace(1, 0.06, 22)]
        q = np.array(rim, F32)
        c = wing(q[:, 0], q[:, 1], s, 0)
        for face in (-1, 1):
            n = unit(vec(0, face, 0) + rng.normal(0, 0.28, c.shape))
            sequins(fig, mats, rng, c + base + n * 0.002, n, np.stack([np.full(len(q), 1.2), q[:, 1]], 1), ramp, s)
    # Headband and the pearl knot
    path = spline(
        [(-0.1500, 0.0160, 1.030), (-0.1560, 0.0020, 1.085), (-0.1420, -0.0120, 1.160), (-0.0900, -0.0240, 1.232), (0.0, -0.0300, 1.2665), (0.0900, -0.0240, 1.232), (0.1420, -0.0120, 1.160), (0.1560, 0.0020, 1.085), (0.1500, 0.0160, 1.030)],
        90,
    )
    level = 0.0225 - 0.0065 * step(0.090, 0.030, np.abs(path[:, 0]))
    for i in range(len(path)):
        path[i : i + 1] = settle(skull, path[i : i + 1], level[i], 4)
    fig.add(tube(path, 0.0068, 14, 0.62, vec(-1, 0, 0.2)), mats["satin"], srgb("9c4aa8"), "Head")
    for i in range(46):
        d = unit(rng.normal(size=3).astype(F32)) * vec(0.0185, 0.0150, 0.0150)
        c = base + vec(0.002, -0.004, -0.002) + d
        r = rng.uniform(0.0030, 0.0046)
        fig.add(egg_mesh(c, (r, r, r), 8, 6), mats["perle"], srgb("f1e6e2") * rng.uniform(0.82, 1.0), "Head")


def sequins(fig, mats, rng, c, n, q, ramp, s):
    count = len(c)
    u, v = q.T
    # Peacock colours at the outer edge, gold and coral, then berry and violet inside.
    band = 1.0 - u + 0.10 * np.sin(v * 3.1 + s) * u + 0.03 + 0.05 * bell(v / 0.5)
    band = np.interp(band, [0.0, 0.10, 0.20, 0.30, 0.45, 1.0], [0.06, 0.20, 0.36, 0.56, 0.70, 0.92]) + rng.normal(0, 0.055, count)
    band = np.where(u > 1.1, rng.uniform(0.0, 0.14, count), band)
    at = np.clip(band * 0.98, 0, 0.999) * (len(ramp) - 1)
    k = at.astype(int)
    f = (at - k)[:, None]
    ramp = np.array(ramp)
    color = ramp[k] * (1 - f) + ramp[k + 1] * f
    odd = rng.random(count)
    color = np.where((odd < 0.13)[:, None], ramp[4] * vec(1, 0.86, 1.1), color)
    color = np.where((odd > 0.88)[:, None], ramp[8], color)
    color = np.clip(color ** 1.25 * rng.uniform(0.70, 1.45, (count, 1)), 0, 1)
    n = unit(n + rng.normal(0, 0.20, c.shape))
    a = unit(np.cross(n, vec(0.1, 0.2, 1)))
    b = np.cross(n, a)
    m = 7
    turn = np.arange(m) * 2 * np.pi / m
    r = 0.0060 * rng.uniform(0.92, 1.08, (count, 1, 1))
    ring = c[:, None] + r * (np.cos(turn)[None, :, None] * a[:, None] + np.sin(turn)[None, :, None] * b[:, None]) + n[:, None] * 0.0012
    v_ = np.concatenate([c[:, None] + n[:, None] * 0.0021, ring], 1)
    index = np.arange(count)[:, None] * (m + 1)
    tri = np.stack([np.zeros(m, int), 1 + np.arange(m), 1 + (np.arange(m) + 1) % m], 1)
    t = (index[:, None] + tri[None]).reshape(-1, 3)
    vv = v_.reshape(-1, 3).astype(F32)
    bulge = unit(n[:, None] + 0.16 * (ring - c[:, None]) / r)
    nn = np.concatenate([n[:, None], bulge], 1).reshape(-1, 3).astype(F32)
    face = np.cross(vv[t[:, 1]] - vv[t[:, 0]], vv[t[:, 2]] - vv[t[:, 0]])
    flip = (face * nn[t[:, 0]]).sum(1) < 0
    t[flip] = t[flip][:, ::-1]
    fig.add((vv, t, nn), mats["paillette"], np.repeat(color, m + 1, 0), "Head", size=0.05)
