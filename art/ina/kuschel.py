"""Ina's soft parts: cushion, felt face, shaggy coat, scarf and long felt limbs."""

import numpy as np
from stoff import (
    F32,
    Profile,
    around,
    ball,
    bell,
    both,
    cards,
    chain,
    column,
    cut,
    drift,
    egg,
    egg_mesh,
    join,
    merge,
    resample,
    sample,
    settle,
    shade,
    sheet,
    slope,
    solid,
    spline,
    srgb,
    step,
    stitches,
    tinted,
    tube,
    turned,
    unit,
    vec,
)

CREAM = srgb("fde3bd")
COAT = srgb("c9b5aa")
DEEP = srgb("927e75")
NOSE = srgb("5f3424")
THREAD = srgb("b0805a")
BLUSH = srgb("f3aaa2")
WOOL = srgb("cfc9c4")
YELLOW, ORANGE, GREEN = srgb("e6b749"), srgb("d8702f"), srgb("6c8636")
SIDES = [(-1, ".L"), (1, ".R")]
WARM = (0.72, 0.88, 0.96)

# Height, half width, half depth. One flat cushion from the seat to the crown.
CUSHION = Profile(
    [
        (0.268, 0.030, 0.030),
        (0.274, 0.110, 0.062),
        (0.288, 0.158, 0.084),
        (0.315, 0.186, 0.099),
        (0.360, 0.200, 0.108),
        (0.430, 0.204, 0.112),
        (0.520, 0.197, 0.108),
        (0.600, 0.184, 0.101),
        (0.645, 0.176, 0.098),
        (0.700, 0.174, 0.103),
        (0.770, 0.169, 0.108),
        (0.840, 0.153, 0.103),
        (0.895, 0.128, 0.090),
        (0.935, 0.099, 0.072),
        (0.962, 0.066, 0.050),
        (0.976, 0.030, 0.026),
    ],
    0.006,
)


def belly(p):
    """Signed distance to the edge of the felt belly, seen from the front."""
    x, y, z = p.T
    k = np.sqrt((x / 0.130) ** 2 + ((z - 0.505) / np.where(z > 0.505, 0.190, 0.160)) ** 2)
    return (k - 1) * 0.130


def mask(p):
    x, y, z = p.T
    a = 0.146 - 0.030 * step(0.80, 0.93, z)
    k = np.sqrt((x / a) ** 2 + ((z - 0.782) / np.where(z > 0.782, 0.150, 0.160)) ** 2)
    return (k - 1) * a


def core(p):
    x, y, z = p.T
    d = column(p, CUSHION) - 0.0016 * drift(p, 26, 2.0)
    front = step(0.01, -0.03, y)
    d = d - front * 0.0100 * step(0.010, -0.018, belly(p)) * step(0.66, 0.61, z)
    # The face is a softly stuffed dome with a small muzzle.
    dome = egg(p, (0, -0.040, 0.785), (0.147, 0.1080, 0.152))
    dome = join(dome, egg(p, (0, -0.100, 0.752), (0.072, 0.066, 0.056)), 0.085)
    d = np.where(front > 0, join(d, dome, 0.014), d)
    # Neck below the scarf
    d = d + 0.0060 * bell((z - 0.640) / 0.020)
    return both(d, np.maximum(z - 0.974, 0.270 - z), 0.030)


def head_weight(v):
    return step(0.622, 0.684, v[:, 2])


def split(v):
    w = head_weight(v)
    return {"Head": w, "Body": 1 - w}


def patches(p):
    """1 on the cream felt of face and belly."""
    front = step(0.0, -0.035, p[:, 1])
    face = step(0.0030, -0.0030, mask(p)) * step(0.630, 0.640, p[:, 2])
    tummy = step(0.0030, -0.0030, belly(p)) * step(0.660, 0.650, p[:, 2])
    return front * np.maximum(face, tummy)


def add_cushion(fig, mats):
    v, t, n = solid(core, (-0.23, -0.20, 0.255), (0.23, 0.135, 0.990), 0.0026, 24000, lambda p: step(-0.05, -0.10, p[:, 1]))
    felt_ = patches(v)[:, None]
    color = CREAM * felt_ + DEEP * 0.72 * (1 - felt_)
    ao = shade(core, v, n, 0.05, 0.8)
    scarf_shadow = 1 - 0.34 * bell((v[:, 2] - 0.612) / 0.016) * felt_[:, 0]
    edge = np.minimum(np.abs(mask(v)), np.abs(belly(v)))
    color = color * (1 - 0.20 * bell(edge / 0.006) * felt_[:, 0])[:, None]
    fig.add((v, t, n), mats["filz"], tinted(color, ao * scarf_shadow, WARM), split(v), size=0.125)


def flow(p, n):
    """The pile falls away from the face and then downwards."""
    x, y, z = p.T
    out = np.stack([x * 1.6, np.full(len(p), 0.05), (z - 0.78) * 1.2], 1)
    rim = step(0.075, 0.0, np.minimum(np.abs(mask(p)), 9)) * step(0.02, -0.04, y) * step(0.66, 0.72, z)
    whirl = np.sin(x * 41 + 3 * np.cos(z * 23)) * np.cos(z * 31 + y * 17)
    down = np.stack([0.55 * whirl + 1.1 * x, 0.35 * np.cos(x * 29 + z * 37), np.full(len(p), -1.0)], 1)
    top = step(0.86, 0.96, z)[:, None]
    down = down * (1 - top) + top * np.stack([x * 6, 0.7 + 0 * x, 0 * x], 1)
    d = down * (1 - rim)[:, None] + unit(out) * 1.4 * rim[:, None]
    return unit(d - n * (d * n).sum(1, keepdims=True))


def roots(rng, count):
    """Even points on the cushion wherever it is not felt."""
    out, total = [], 0
    while total < count:
        q = np.stack([rng.uniform(-0.24, 0.24, 60000), rng.uniform(-0.15, 0.15, 60000), rng.uniform(0.25, 1.0, 60000)], 1).astype(F32)
        q = q[np.abs(sample(core, q)) < 0.004]
        q = settle(core, q, 0.0, 2)
        q = q[(patches(q) < 0.25) & ((q[:, 2] < 0.618) | (q[:, 2] > 0.666))]
        # The limbs are sewn into the coat without hair on top of them.
        a = np.abs(q[:, 0])
        q = q[np.hypot(q[:, 1], q[:, 2] - 0.566) + 9 * (a < 0.12) > 0.026]
        out.append(q)
        total += len(q)
    q = np.concatenate(out)
    return q[rng.permutation(len(q))[:count]]


def side0(d, n):
    return unit(np.cross(d, n))


def add_coat(fig, mats, count=4800, steps=6):
    rng = np.random.default_rng(88)
    p = roots(rng, count)
    n = unit(slope(core, p))
    d = flow(p, n)
    d = unit(d + side0(d, n) * rng.normal(0, 0.42, (count, 1)))
    long = rng.uniform(0.032, 0.056, count) * (1 - 0.35 * step(0.90, 0.97, p[:, 2]))
    lift = rng.uniform(0.010, 0.025, count)
    side = unit(np.cross(d, n))
    s = np.linspace(0, 1, steps)[None, :, None]
    sway = rng.normal(0, 0.012, (count, 1, 1))
    curl = rng.normal(0, 0.0036, (count, 1, 1)) * np.sin(s * 4.6 + rng.uniform(0, 6, (count, 1, 1)))
    # Each clump rises from the cloth, bends over and rests on the next one.
    rise = np.sin(np.clip(s * 1.18, 0, 1) * np.pi / 2) ** 0.8 - 0.42 * step(0.55, 1.0, s)
    path = p[:, None] - n[:, None] * 0.0015 + d[:, None] * (s**1.25) * long[:, None, None] + n[:, None] * rise * lift[:, None, None]
    path = path + side[:, None] * (sway * s**1.6 + curl) + vec(0, 0, -1) * (0.007 * s**2)
    width = np.interp(s[0, :, 0], [0, 0.35, 0.8, 1], [0.0080, 0.0105, 0.0090, 0.0050])[None] * rng.uniform(0.8, 1.25, (count, 1))
    roll = rng.normal(0, 0.30, (count, 1))
    across = unit(side + n * roll)
    normal = np.repeat(n[:, None], steps, 1)
    tangent = unit(np.gradient(path, axis=1))
    normal = unit(normal * 1.0 + 0.22 * unit(np.cross(np.repeat(across[:, None], steps, 1), tangent)) * np.sign((np.cross(np.repeat(across[:, None], steps, 1), tangent) * normal).sum(-1, keepdims=True)))
    shape, uv = cards(
        path.astype(F32), np.repeat(across[:, None], steps, 1).astype(F32), normal.astype(F32), width.astype(F32), rng.integers(0, 8, count), 8, 0.0, 0.995, 0.22
    )
    own = rng.uniform(0.80, 1.22, (count, 1, 1)) * (1 + rng.normal(0, 0.035, (count, 1, 3)))
    # Soft patches keep the coat from looking like a printed pattern.
    cloud = 1 + 0.10 * drift(p, 21, 0.7)[:, None, None]
    tone = DEEP * (1 - step(0.0, 0.75, s)) + COAT * 1.10 * step(0.0, 0.75, s)
    color = np.repeat((tone * own * cloud)[:, :, None], 3, 2).reshape(-1, 3)
    ao = np.repeat(shade(around(core, scarf_field), p + n * 0.012, n, 0.04, 0.40), steps * 3)
    weights = {k: np.repeat(w, steps * 3) for k, w in split(p).items()}
    fig.add(shape, mats["flor"], np.clip(color * ao[:, None], 0, 1), weights, uv)


def on_face(points, level=0.0006, rounds=5):
    """Project points from the front onto the face."""
    p = np.asarray(points, F32).copy()
    y = np.full(len(p), -0.26, F32)
    for _ in range(40):
        q = p.copy()
        q[:, 1] = y
        y = y + np.maximum(sample(core, q) - level, -0.01) * 0.8
    p[:, 1] = y
    return p


def disc(cx, cz, rx, rz, level, rings=7, n=36, tilt=0.0):
    a = np.arange(n) * 2 * np.pi / n
    rows = []
    for f in np.linspace(0.02, 1, rings):
        x, z = f * rx * np.cos(a), f * rz * np.sin(a)
        rows.append(np.stack([cx + x * np.cos(tilt) - z * np.sin(tilt), np.zeros(n), cz + x * np.sin(tilt) + z * np.cos(tilt)], 1))
    grid = np.array(rows, F32)
    p = on_face(grid.reshape(-1, 3), level)
    v, t, _ = sheet(p.reshape(grid.shape), wrap=True)
    normal = unit(slope(core, v))
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    if (face * normal[t[:, 0]]).sum() < 0:
        t = t[:, ::-1]
    return (v, t, normal), np.repeat(np.linspace(0.02, 1, rings), n)


def add_face(fig, mats):
    # Fuzzy button nose
    tip = on_face([[0, 0, 0.768]])[0]

    def nose(p):
        d = egg(p, tip + vec(0, -0.003, 0), (0.0350, 0.0215, 0.0295))
        return d - 0.0010 * drift(p, 90, 1.0)

    v, t, n = solid(nose, tip - vec(0.045, 0.032, 0.040), tip + vec(0.045, 0.030, 0.040), 0.0016, 2200)
    ao = 0.74 + 0.26 * step(-0.9, 0.5, n[:, 2])
    fig.add((v, t, n), mats["filz"], tinted(NOSE, ao), "Head", size=0.075)
    # A fine embroidered smile with small corner stitches
    s = np.linspace(-1, 1, 40)
    line = on_face(np.stack([0.0480 * s, 0 * s, 0.7010 + 0.0215 * np.abs(s) ** 2.1], 1), 0.0004)
    fig.add(tube(line, 0.00125 * (0.45 + 0.55 * np.sin(np.linspace(0.1, np.pi - 0.1, 40)) ** 0.4), 6), mats["glatt"], THREAD * 0.80, "Head")
    for k in (-1, 1):
        c = line[0 if k < 0 else -1]
        tick = on_face(np.stack([c + vec(-0.0040 * k, 0, 0.0030), c, c + vec(0.0036 * k, 0, -0.0026)]), 0.0005)
        fig.add(tube(tick, [0.0006, 0.0011, 0.0006], 5), mats["glatt"], THREAD * 0.80, "Head")
    # The talking mouth opens below the smile. Its joint hides it when closed.
    a = np.linspace(0, np.pi, 30)
    lip = np.concatenate([np.stack([0.0225 * np.cos(a), 0 * a, -0.0185 * np.sin(a)], 1), np.stack([0.0225 * np.linspace(-0.9, 0.9, 12), np.zeros(12), 0.0035 * np.linspace(-1, 1, 12) ** 2], 1)])
    rows = []
    for f in np.linspace(0.02, 1, 6):
        rows.append(vec(0, 0, 0.6955) + (lip - vec(0, 0, -0.004)) * f)
    grid = np.array(rows, F32)
    p = on_face(grid.reshape(-1, 3), 0.0016)
    v, t, _ = sheet(p.reshape(grid.shape), wrap=True)
    n = unit(slope(core, v))
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    if (face * n[t[:, 0]]).sum() < 0:
        t = t[:, ::-1]
    low = step(0.689, 0.6835, v[:, 2])[:, None]
    fig.add((v, t, n), mats["filz"], srgb("5f2a26") * (1 - low) + srgb("d97f78") * low, "Mouth", size=0.09)
    # Dotted seam from the forehead to the nose
    z = np.linspace(0.924, 0.806, 60)
    seam = on_face(np.stack([0.0012 * np.sin(z * 90), 0 * z, z], 1), 0.0002)
    fig.add(stitches(seam, 0.0034, 0.0030, 0.00085), mats["glatt"], THREAD * 1.02, "Head")
    for s, side in SIDES:
        shape, f = disc(s * 0.1010, 0.7590, 0.0225, 0.0235, 0.0005)
        shape[0][:] -= shape[2] * (0.0016 * step(0.86, 1.0, f))[:, None]
        fade = step(0.92, 0.70, f)[:, None] * 0.80
        fig.add(shape, mats["filz"], CREAM * (1 - fade) + BLUSH * fade, "Head", size=0.11)
        # Oval bead eyes with a small light
        c = on_face([[s * 0.0800, 0, 0.8180]])[0]
        out = unit(slope(core, c[None]))[0]
        place = np.stack([unit(np.cross(vec(0, 0, 1), out)), unit(np.cross(out, np.cross(vec(0, 0, 1), out))), out])
        v, t, n = egg_mesh((0, 0, 0), (0.0112, 0.0168, 0.0062), 24, 14)
        fig.add(((v @ place + c + out * 0.0006).astype(F32), t, unit(n @ place)), mats["knopf"], srgb("17100f"), "Eye" + side)
        v, t, n = egg_mesh((-0.0028, 0.0060, 0.0052), (0.0026, 0.0040, 0.0012), 12, 7)
        fig.add(((v @ place + c + out * 0.0006).astype(F32), t, unit(n @ place)), mats["glatt"], srgb("fffaf0"), "Eye" + side)
        add_ear(fig, mats, s)


def add_ear(fig, mats, s):
    c = vec(s * 0.1290, -0.0620, 0.9060)
    turn = turned(0.10, s * 0.62, s * 0.42)

    def shell(p):
        d = egg(p, c, (0.0325, 0.0150, 0.0345), turn)
        front = c + vec(0, -0.0165, 0) @ turn
        return cut(d, egg(p, front, (0.0235, 0.0110, 0.0255), turn), 0.0050)

    v, t, n = solid(shell, c - 0.046, c + 0.046, 0.0014, 3600)
    local = (v - c) @ turn.T
    inside = step(1.02, 0.86, np.hypot(local[:, 0] / 0.0245, local[:, 2] / 0.0265)) * step(0.0, -0.004, local[:, 1])
    ao = shade(around(shell, core), v, n, 0.018, 0.7)
    color = CREAM * (1 - inside[:, None]) + srgb("f3ece2") * inside[:, None]
    fig.add((v, t, n), mats["filz"], tinted(color, ao, WARM), "Head", size=0.10)
    # Dark ticking fans out from the inner lower corner.
    ink = []
    start = np.array([-s * 0.0120, 0, -0.0190])
    for i in range(12):
        a = np.pi / 2 + s * (0.62 - 1.62 * i / 11)
        reach = 0.0400 - 0.0065 * abs(i - 5.5) / 5.5
        q = np.linspace(0.10, 1, 9)[:, None]
        bend = np.array([np.cos(a), 0, np.sin(a)])
        path = start + bend * reach * q + np.array([np.sin(a), 0, -np.cos(a)]) * 0.0030 * np.sin(q * np.pi) * (-s)
        ok = np.hypot(path[:, 0] / 0.0225, path[:, 2] / 0.0245) < 1
        path = path[ok]
        if len(path) < 3:
            continue
        world = path @ turn + c + vec(0, -0.022, 0) @ turn
        into = vec(0, 1, 0) @ turn
        for _ in range(30):
            world = world + into * np.maximum(sample(shell, world) - 0.0008, 0)[:, None] * 0.8
        ink.append(tube(world.astype(F32), 0.00075 * np.linspace(0.6, 1.0, len(world)), 4))
    fig.add(merge(ink), mats["glatt"], srgb("3b332f"), "Head")


# --- scarf ----------------------------------------------------------------------


KNOT = vec(-0.1180, -0.1300, 0.6500)


def scarf_field(p):
    x, y, z = p.T
    band = np.maximum(np.abs(z - 0.641) - 0.024, column(p, CUSHION) - 0.012)
    return np.minimum(band, ball(p, KNOT, 0.026))


def ribbon(path, across, out, width, thick, length_scale=0.060):
    """Woven band with rounded edges. Four chevron columns run along it."""
    steps = len(path)
    profile = np.array([[-1, 0], [-0.94, 0.8], [-0.5, 1], [0, 1.08], [0.5, 1], [0.94, 0.8], [1, 0], [0.94, -0.8], [0, -1], [-0.94, -0.8]], F32)
    width = np.broadcast_to(np.asarray(width, F32), steps)
    grid = path[:, None] + across[:, None] * (profile[None, :, :1] * width[:, None, None]) + out[:, None] * (profile[None, :, 1:] * thick)
    v, t, n = sheet(grid.astype(F32), wrap=True)
    m = len(profile)
    if (n * np.repeat(out, m, 0) * np.tile(profile[:, 1:], (steps, 1))).sum() < 0:
        t, n = t[:, ::-1], -n
    # Closed ends
    ends = []
    for row, sign in ((0, -1), (steps - 1, 1)):
        ring = np.arange(m) + row * m
        fan = np.stack([np.full(m - 2, ring[0]), ring[1:-1], ring[2:]], 1)
        go = path[min(row + 1, steps - 1)] - path[max(row - 1, 0)]
        face = np.cross(v[fan[:, 1]] - v[fan[:, 0]], v[fan[:, 2]] - v[fan[:, 0]]).sum(0)
        ends.append(fan if face @ go * sign > 0 else fan[:, ::-1])
    far = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    uv = np.stack([np.tile(0.02 + 0.96 * (profile[:, 0] * 0.5 + 0.5), steps), np.repeat(far / length_scale, m)], 1)
    t = np.concatenate([t, *ends])
    return (v, t, n), uv.astype(F32)


def add_scarf(fig, mats):
    whole = around(core, scarf_field)
    a = np.linspace(0, 2 * np.pi, 121) - 2.42
    ring = np.stack([0.18 * np.cos(a), 0.11 * np.sin(a), np.zeros(121)], 1).astype(F32)
    ring[:, 2] = 0.6400 + 0.0060 * np.cos(a + 2.42) + 0.0020 * np.sin(5 * a)
    for _ in range(6):
        g = slope(core, ring) * vec(1, 1, 0)
        g /= np.maximum((g * g).sum(1, keepdims=True), 0.2)
        ring -= g * (sample(core, ring) - 0.0105 - 0.0012 * np.sin(7 * a))[:, None]
    ring[-1] = ring[0]
    out = unit(slope(core, ring) * vec(1, 1, 0.35))
    go = unit(np.gradient(ring, axis=0))
    across = unit(np.cross(out, go))
    across = across * np.sign(across[:, 2:])
    shape, uv = ribbon(ring, across, np.cross(go, across) * np.sign((np.cross(go, across) * out).sum(1, keepdims=True)), 0.0235, 0.0040)
    ao = shade(whole, shape[0], shape[2], 0.03, 0.5)
    fig.add(shape, mats["fischgrat"], tinted(WOOL, ao, (0.9, 0.9, 0.9)), "Body", uv)
    # The band wraps over itself once and holds both tails.
    b = np.linspace(-2.6, 2.6, 26)
    base = KNOT + vec(0.002, 0.004, 0)
    tilt = unit(vec(0.16, 0, 1))
    front = unit(vec(-0.42, -1, 0.05))
    front = unit(front - tilt * (front @ tilt))
    loop = base + np.sin(b)[:, None] * tilt * 0.0265 + np.cos(b)[:, None] * front * 0.0165
    turn_out = unit(np.sin(b)[:, None] * tilt / 0.0265 + np.cos(b)[:, None] * front / 0.0165)
    wide = np.repeat(np.cross(tilt, front)[None], 26, 0)
    shape, uv = ribbon(loop.astype(F32), wide, turn_out, 0.0180 + 0.0030 * np.cos(b), 0.0046)
    fig.add(shape, mats["fischgrat"], tinted(WOOL, 0.80 + 0.20 * step(-0.6, 0.6, shape[2][:, 2])), "Body", uv)
    for points, wide_, lean in [
        ([(-0.122, -0.139, 0.640), (-0.142, -0.152, 0.606), (-0.166, -0.150, 0.560), (-0.186, -0.146, 0.512)], 0.0225, vec(0.95, -0.12, 0.42)),
        ([(-0.116, -0.141, 0.638), (-0.118, -0.156, 0.598), (-0.121, -0.153, 0.545), (-0.128, -0.150, 0.482)], 0.0225, vec(1.0, -0.05, 0.10)),
    ]:
        path = spline(points, 26)
        go = unit(np.gradient(path, axis=0))
        lean = unit(lean)
        across = unit(lean - go * (go @ lean)[:, None])
        out = np.cross(across, go)
        out = out * np.sign(-out[:, 1:2])
        f = np.linspace(0, 1, 26)
        path = path + out * (0.0030 * np.sin(f * 7))[:, None]
        shape, uv = ribbon(path.astype(F32), across, out, wide_ * (0.74 + 0.26 * step(0, 0.35, f)), 0.0036)
        ao = shade(core, shape[0], shape[2], 0.03, 0.4) * np.repeat(0.72 + 0.28 * step(0.0, 0.25, f), 10)
        fig.add(shape, mats["fischgrat"], tinted(WOOL, ao, (0.9, 0.9, 0.9)), "Scarf", uv)


# --- limbs ----------------------------------------------------------------------


def add_limbs(fig, mats):
    for s, side in SIDES:
        arm, hand, leg, foot = (YELLOW, ORANGE, GREEN, ORANGE) if s < 0 else (ORANGE, GREEN, YELLOW, GREEN)
        limb(
            fig, mats, side, "Arm", "Fore",
            spline([(s * 0.146, 0, 0.577), (s * 0.196, -0.001, 0.552), (s * 0.245, -0.002, 0.517), (s * 0.290, -0.005, 0.476), (s * 0.326, -0.011, 0.434), (s * 0.352, -0.016, 0.396)], 30),
            np.interp(np.linspace(0, 1, 30), [0, 0.6, 0.86, 1], [0.0205, 0.0215, 0.0225, 0.0215]),
            0.735, (s * 0.275, -0.004, 0.49), arm, hand,
        )
        limb(
            fig, mats, side, "Leg", "Shin",
            spline([(s * 0.128, 0, 0.330), (s * 0.137, -0.001, 0.250), (s * 0.140, -0.003, 0.170), (s * 0.1385, -0.007, 0.100), (s * 0.139, -0.013, 0.052), (s * 0.141, -0.024, 0.0275)], 34),
            np.interp(np.linspace(0, 1, 34), [0, 0.5, 0.8, 1], [0.0230, 0.0240, 0.0250, 0.0265]),
            0.775, (s * 0.14, -0.003, 0.17), leg, foot,
        )


def limb(fig, mats, side, upper, lower, line, radii, at, hinge, color, end):
    """Stuffed felt tube. The end piece is sewn on with a visible seam."""
    count = len(line)
    k = round(at * (count - 1))
    go = unit(line[k + 1] - line[k - 1])
    bend = unit(line[min(k + 6, count - 1)] - line[max(k - 12, 0)])
    across = vec(*hinge)
    far = np.abs((line - across) @ bend)
    middle = line[int(far.argmin())]

    path_points = np.linspace(0, count - 1, 10).round().astype(int)

    def whole(p):
        d = chain(p, line[path_points], radii[path_points], 0.006)
        return d - 0.0005 * drift(p, 52, 1.0 if side == ".L" else 2.2)

    def cloth(p):
        return np.maximum(whole(p), (p - line[k]) @ go)

    def tip(p):
        plane = -((p - line[k]) @ go)
        return -join(-(whole(p) - 0.0007), -(plane - 0.0004), 0.0030)

    lo, hi = line.min(0) - 0.034, line.max(0) + 0.034
    lo[2] = max(lo[2], -0.004)
    for f, tint, amount in ((cloth, color, 3600), (tip, end, 2000)):
        v, t, n = solid(f, lo, hi, 0.0019, amount)
        along = (v - line[k]) @ go
        ao = shade(around(f, core), v, n, 0.03, 0.75) * (1 - 0.30 * bell(along / 0.0024))
        low = step(-0.022, 0.022, (v - middle) @ bend)
        fig.add((v, t, n), mats["filz"], tinted(tint, ao, WARM), {upper + side: 1 - low, lower + side: low}, size=0.095)


PARTS = [add_cushion, add_coat, add_face, add_scarf, add_limbs]
