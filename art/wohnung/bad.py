"""The bathroom at the end of the hall with a tub full of magic foam, and the small
guest toilet beside the entrance. Both are free inventions like from a picture book."""

import raum
from bausteine import *
from kueche import RAINBOW
from wohnen import UP

PLAN, _ = plan()
BATH, END, HALL, SOUTH_ = PLAN["BATH"], PLAN["BATH_END"], PLAN["HALL"], PLAN["PARENTS"]
SIDE, CLOSET, WC_X, WC_Z = PLAN["SIDE"], PLAN["CLOSET"], PLAN["CLOSET_EAST"], PLAN["CLOSET_SOUTH"]
TX, TZ, TA, TB = 3.2, 5.14, 1.0, 0.53  # the tub, as in src/bath.rs
# Both toilets as in src/wash.rs: names, middle, wall behind it and colours
LOOS = [
    (("WC", "Spuelkasten", "WCwasser", "Kette"), -10.35, 16.2, CLOSET, srgb("f58fa8"), srgb("fff3f0")),
    (("BadWC", "BadKasten", "BadWasser", "BadKette"), 1.4, 5.0, HALL, srgb("5fbccb"), srgb("f4fbfb")),
]
AQUA, LAGOON, DEEP = srgb("bfe7ea"), srgb("6fc3cf"), srgb("3f8fae")
PEARLY, BUTTER, PETAL = srgb("fffaf4"), srgb("ffd257"), srgb("f7a9bd")
FROTH = [srgb(c) for c in ("ffffff", "fdf6ff", "f1fbff", "fff4f8", "ffffff")]


def ring(a, b, n=72, power=3.4):
    """Outline between an ellipse and a box, for tubs and trays"""
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    c, s = np.cos(t), np.sin(t)
    return np.stack([a * np.sign(c) * np.abs(c) ** (2 / power), b * np.sign(s) * np.abs(s) ** (2 / power)], 1)


def shell_(d, at, levels, color, name, power=3.4, n=72):
    """A thrown shape over `ring`. Every level lists half length, half depth and height."""
    p = np.stack([np.concatenate([ring(a, b, n, power), np.full((n, 1), y)], 1)[:, [0, 2, 1]] for a, b, y in levels])
    v, t, nn = sheet(p.astype(F32), wrap=True)
    # The outside looks away from the middle.
    first = slice(0, 2 * n)
    if (nn[first] * (v[first] * vec(1, 0, 1))).sum() < 0:
        t, nn = t[:, ::-1], -nn
    c = np.asarray(color, F32)
    if c.ndim == 2:
        c = np.repeat(c, n, 0)
    d.put(moved((v, t, nn), at), mat(name), c)


def tiles(d, x0, z0, x1, z1, pitch, tones, motif, corner, seed):
    """Big hand-made floor tiles; every second one carries a motif."""
    rng = np.random.default_rng(seed)
    nx, nz = int(round((x1 - x0) / pitch)), int(round((z1 - z0) / pitch))
    px, pz = (x1 - x0) / nx, (z1 - z0) / nz
    a = np.array([-1, -0.965, -0.90, 0, 0.90, 0.965, 1])
    u, v = np.meshgrid(a, a, indexing="ij")
    edge = np.maximum(np.abs(u), np.abs(v))
    for i in range(nx):
        for j in range(nz):
            x, z = x0 + (i + 0.5) * px, z0 + (j + 0.5) * pz
            c = np.repeat(tones[(i + j) % 2][None], u.size, 0) * rng.uniform(0.97, 1.02)
            c = blend(c, srgb("cdb9a6"), step(0.93, 0.99, edge.ravel()))
            y = 0.004 - 0.008 * step(0.93, 1.0, edge)
            cloth(d, "matte", np.stack([x + u / 2 * px, y, z + v / 2 * pz], -1), c, (0, 1, 0), 0)
            if (i + j) % 2:
                motif(x, z, rng)
            if i and j:
                r = 0.042
                patch(d, (x - px / 2, 0.003, z - pz / 2), np.array([(r, 0), (0, r), (-r, 0), (0, -r)]), 0.004, corner, "matte", UP)


def rug_(d, x, z, a, b, field, edge, seed=0, motif=None):
    """An oval bath mat with a thick pile"""
    f, g = np.meshgrid(np.linspace(0, 1, 26), np.linspace(0, 2 * np.pi, 84), indexing="ij")
    wave = 1 + 0.022 * np.cos(16 * g)
    px, pz = f * a * wave * np.cos(g), f * b * wave * np.sin(g)
    c = np.repeat(field[None], f.size, 0) * (1 + 0.05 * np.sin(px * 50 + seed) * np.sin(pz * 50)).ravel()[:, None]
    c = blend(c, edge, step(0.80, 0.83, f.ravel()) * step(0.93, 0.90, f.ravel()))
    if motif is not None:
        c = motif(px.ravel(), pz.ravel(), c)
    y = 0.012 + 0.018 * step(1.0, 0.95, f)
    cloth(d, "flor", np.stack([x + px, y, z + pz], -1), c, (0, 1, 0), 0)


def floors():
    d = Ding("Badboden")

    def bubble(x, z, rng):
        r = rng.uniform(0.105, 0.150)
        patch(d, (x, 0.004, z), ellipse(0, 0, r, r, 26), 0.004, srgb("93d5df"), "matte", UP)
        patch(d, (x, 0.0055, z), ellipse(0, 0, r * 0.80, r * 0.80, 24), 0.004, srgb("dcf4f4"), "matte", UP)
        patch(d, (x - r * 0.34, 0.007, z - r * 0.36), ellipse(0, 0, r * 0.22, r * 0.15, 12), 0.004, srgb("ffffff"), "matte", UP)

    tiles(d, BATH, HALL, END, SOUTH_, 0.46, [srgb("eefaf8"), srgb("d3eff0")], bubble, srgb("f7a9bd"), 5)

    d.done()
    # The mats come and go with the furniture.
    d = Ding("Badematte")

    def duck(px, pz, c):
        # A duck woven into the mat
        body = np.hypot(px / 0.26, (pz - 0.05) / 0.15) - 1
        tail = np.hypot((px + 0.24) / 0.09, (pz + 0.03) / 0.09) - 1
        head = np.hypot(px - 0.18, pz + 0.14) - 0.105
        c = blend(c, srgb("ffd257"), step(0.02, -0.02, np.minimum(np.minimum(body, tail) * 0.15, head)))
        c = blend(c, srgb("ff9a4a"), step(0.01, -0.01, (np.hypot((px - 0.31) / 0.07, (pz + 0.12) / 0.032) - 1) * 0.04))
        return blend(c, INK, step(0.006, -0.006, np.hypot(px - 0.205, pz + 0.165) - 0.016))

    rug_(d, TX - 0.05, 6.42, 0.86, 0.46, srgb("7fc9d3"), PEARLY, 2, duck)
    d.done()
    d = Ding("WCboden")

    def flower(x, z, rng):
        g = np.linspace(0, 2 * np.pi, 40, endpoint=False) + rng.uniform(0, 1.2)
        r = 0.082 + 0.030 * np.cos(5 * np.linspace(0, 2 * np.pi, 40, endpoint=False))
        patch(d, (x, 0.004, z), np.stack([r * np.cos(g), r * np.sin(g)], 1), 0.004, srgb("f58fa8"), "matte", UP)
        patch(d, (x, 0.0055, z), ellipse(0, 0, 0.032, 0.032, 14), 0.004, srgb("ffd257"), "matte", UP)

    tiles(d, SIDE, CLOSET, WC_X, WC_Z, 0.42, [srgb("fff4ec"), srgb("ffe3e3")], flower, srgb("9fdbd3"), 6)
    d.done()
    d = Ding("WCmatte")
    rug_(d, LOOS[0][1], LOOS[0][2] + 0.86, 0.62, 0.40, srgb("f29ab0"), PEARLY, 4)
    d.done()


# --- tub --------------------------------------------------------------------------------


def duckling(d, at, s, yaw, crown_=False, tint=BUTTER):
    at, turn = vec(*at), turned(0, yaw, 0)
    put = lambda p, r, c, name="lack", n=(20, 13): d.put(moved(egg_mesh(vec(*p) * s, vec(*r) * s, *n), at, turn), mat(name), c)
    put((0, 0.10, 0), (0.17, 0.115, 0.13), tint)
    put((-0.15, 0.16, 0), (0.07, 0.05, 0.06), tint)
    put((0.09, 0.265, 0), (0.092, 0.092, 0.088), tint)
    put((0.185, 0.25, 0), (0.055, 0.020, 0.042), srgb("ff8f3f"))
    for e in SIDES:
        put((-0.02, 0.12, e * 0.115), (0.085, 0.055, 0.028), tint * 0.93, n=(14, 9))
        put((0.150, 0.295, e * 0.045), (0.014, 0.019, 0.014), INK, n=(10, 7))
        put((0.158, 0.301, e * 0.049), (0.005, 0.006, 0.005), WHITE, n=(6, 5))
    if crown_:
        for k in range(5):
            g = k * 2 * np.pi / 5
            put((0.075 + 0.05 * np.cos(g), 0.365, 0.05 * np.sin(g)), (0.016, 0.034, 0.016), GOLD, "lack", (8, 6))
        lathe(d, at + vec(0.075, 0.34, 0) * s @ turn, [(0.050 * s, 0), (0.060 * s, 0), (0.060 * s, 0.022 * s), (0.050 * s, 0.022 * s)], GOLD, "lack", 16)


def tub():
    d = Ding("Wanne")
    at = vec(TX, 0, TZ)
    a, b = TA, TB
    low, high = srgb("6fbfca"), srgb("a9dfe2")
    levels = [(a - 0.085, b - 0.085, 0.03), (a - 0.055, b - 0.055, 0.10), (a - 0.045, b - 0.045, 0.30), (a - 0.040, b - 0.040, 0.50), (a - 0.030, b - 0.030, 0.555)]
    shell_(d, at, levels, np.array([blend(low[None], high, np.array([f]))[0] for f in (0, 0.2, 0.6, 1, 1)]), "glasur")
    # Rolled edge
    rim_ = [(a - 0.035, b - 0.035, 0.548), (a - 0.005, b - 0.005, 0.560), (a, b, 0.588), (a - 0.012, b - 0.012, 0.612), (a - 0.045, b - 0.045, 0.622), (a - 0.085, b - 0.085, 0.612), (a - 0.100, b - 0.100, 0.585), (a - 0.115, b - 0.115, 0.42)]
    shell_(d, at, rim_, PEARLY, "glasur")
    shell_(d, at, [(a - 0.10, b - 0.10, 0.0), (a - 0.045, b - 0.045, 0.0), (a - 0.045, b - 0.045, 0.055), (a - 0.075, b - 0.075, 0.075)], GOLD, "lack")
    # Waves, hearts and a butterfly painted on the front
    front = TZ + b - 0.040
    for k in range(9):
        x = TX - 0.72 + 0.18 * k
        tone = [PEARLY, srgb("ffd3dc")][k % 2]
        patch(d, (x, 0.165, front - 0.004), ellipse(0, 0, 0.088, 0.052, 20, 0, np.pi), 0.012, tone, "glasur", SOUTH)
    for k, (x, y, s) in enumerate([(-0.62, 0.38, 0.13), (-0.34, 0.33, 0.09), (0.34, 0.33, 0.09), (0.62, 0.38, 0.13)]):
        heart_patch(d, (TX + x, y, front + 0.002), s, [ROSE, BUTTER, BUTTER, ROSE][k], "glasur", SOUTH, 0.12)
    for s in SIDES:
        for g, far, rx, ry, tone in [(0.60, 0.60, 0.58, 0.42, PETAL), (-0.70, 0.45, 0.42, 0.32, BUTTER)]:
            out = ellipse(far, 0, rx, ry, 24) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])
            patch(d, (TX, 0.375, front + 0.002), out * vec(s, 1, 0)[:2] * 0.15, 0.012, tone, "glasur", SOUTH)
    d.put(egg_mesh((TX, 0.375, front + 0.012), (0.012, 0.075, 0.012), 10, 8), mat("glasur"), srgb("6b3f7a"))
    # Tap in the middle of the long side, like the neck of a swan
    base = vec(TX + 0.02, 0.60, TZ - b + 0.06)
    d.put(tube(spline([base, base + vec(0, 0.24, -0.01), base + vec(0, 0.40, 0.06), base + vec(0, 0.40, 0.17), base + vec(0, 0.32, 0.22)], 22), np.linspace(0.034, 0.026, 22), 14), mat("lack"), GOLD)
    for s, tone in ((-1, srgb("5aa9e6")), (1, ROSE)):
        q = base + vec(s * 0.19, 0, 0)
        lathe(d, q, [(0.001, 0), (0.034, 0), (0.026, 0.05), (0.022, 0.09), (0.001, 0.09)], GOLD, "lack", 16)
        heart_patch(d, q + vec(0, 0.125, 0), 0.085, tone, "lack", SOUTH, 0.35)
    # Three small ones wait on the edge at the wall.
    for k, x in enumerate((-0.74, -0.56, -0.41)):
        duckling(d, (TX + x, 0.612, TZ - b + 0.065), 0.36 - 0.05 * k, 0.25 - 0.4 * k, tint=[BUTTER, srgb("ffb3c7"), srgb("9fdbe3")][k])
    d.done()


def foam():
    """Dry magic foam: heaps of bubbles in pearl, pink and blue"""
    rng = np.random.default_rng(83)
    d = Ding("Schaum", (TX, 0, TZ))
    a, b = TA - 0.11, TB - 0.11
    f = np.linspace(0, 1, 9)[:, None]
    out = ring(a, b, 60)
    flat = np.stack([(out[None] * f[..., None])[..., 0] + TX, np.broadcast_to(0.575 + 0.03 * np.cos(f * 2.2), (9, 60)), (out[None] * f[..., None])[..., 1] + TZ], -1)
    v, t, n = sheet(flat.astype(F32), wrap=True)
    if n[:, 1].mean() < 0:
        t, n = t[:, ::-1], -n
    d.put((v, t, n), mat("matte"), srgb("f6fbff"))
    # Bubbles beside each other, higher towards the wall and at both ends
    m = 330
    g = np.sqrt(rng.random(m * 3))
    way = rng.random(m * 3) * 2 * np.pi
    p = np.stack([a * g * np.sign(np.cos(way)) * np.abs(np.cos(way)) ** 0.62, b * g * np.sign(np.sin(way)) * np.abs(np.sin(way)) ** 0.62], 1)
    size = rng.uniform(0.045, 0.120, m * 3)
    keep = []
    for i in np.argsort(-size):
        if all(np.hypot(*(p[i] - p[k])) > 0.52 * (size[i] + size[k]) for k in keep):
            keep.append(i)
        if len(keep) == m:
            break
    p, size = p[keep], size[keep]
    heap = 0.09 * step(0.45, 0.95, np.abs(p[:, 0]) / a) + 0.07 * step(0.1, -1.0, p[:, 1] / b)
    y = 0.575 + heap + size * 0.25
    ball_ = egg_mesh((0, 0, 0), (1, 1, 1), 14, 9)
    tint = np.array(FROTH)[rng.integers(0, 5, len(p))]
    strew(d, ball_, mat("matte"), tint, np.stack([p[:, 0] + TX, y, p[:, 1] + TZ], 1).astype(F32), np.repeat(np.eye(3, dtype=F32)[None], len(p), 0), size, 0.90 + 0.10 * step(-0.6, 0.5, ball_[0][:, 1]))
    # Some of it runs over the edge and lies on the floor.
    drops = []
    for x, z, y0, r, k in [(-0.70, TB - 0.02, 0.60, 0.085, 7), (0.46, TB, 0.60, 0.075, 6), (TA - 0.02, 0.18, 0.60, 0.08, 6)]:
        for i in range(k):
            f = i / (k - 1)
            drops.append((TX + x + 0.05 * np.sin(i * 2.4) * (1 - 0.3 * f) + (0.03 * f if x > 0.9 else 0), y0 + 0.05 - 0.22 * f, TZ + z + 0.025 * f * (x < 0.9) + 0.03 * np.cos(i * 1.7) * (x > 0.9), r * (1 - 0.45 * f)))
    for x, z in [(-1.16, 0.44), (-1.10, 0.36), (-1.22, 0.36), (-1.15, 0.38), (1.14, 0.32), (1.20, 0.24), (1.12, 0.22)]:
        r = 0.055 + 0.02 * np.sin(x * 40)
        drops.append((TX + x, 0.03 + (0.06 if (x, z) == (-1.15, 0.38) else 0), TZ + z, r))
    drops = np.array(drops, F32)
    strew(d, ball_, mat("matte"), np.array(FROTH)[np.arange(len(drops)) % 5], drops[:, :3], np.repeat(np.eye(3, dtype=F32)[None], len(drops), 0), drops[:, 3], 0.90 + 0.10 * step(-0.6, 0.5, ball_[0][:, 1]))
    d.done()
    d = Ding("Ente", (TX + 0.36, 0.74, TZ - 0.27))
    duckling(d, (TX + 0.36, 0.72, TZ - 0.27), 0.85, -0.9, True)
    d.done()


# --- shower, washstand, shelf ----------------------------------------------------------------


def shower():
    d = Ding("Dusche")
    x, z = 5.66, 5.18
    shell_(d, (x, 0, z), [(0.46, 0.55, 0.0), (0.46, 0.55, 0.045), (0.43, 0.52, 0.055), (0.40, 0.49, 0.040), (0.001, 0.001, 0.028)], PEARLY, "glasur", 6)
    disc(d, (x, 0.030, z), 0.045, GOLD, "lack", 18, 0.008)
    # A sunflower rains on whoever stands below it.
    wall_ = HALL + 0.09
    head = vec(x, 2.42, z + 0.02)
    d.put(tube(spline([vec(x, 1.12, wall_ + 0.05), vec(x, 1.9, wall_ + 0.05), vec(x, 2.52, wall_ + 0.07), vec(x, 2.66, wall_ + 0.28), head + vec(0, 0.09, 0)], 34), 0.022, 12), mat("lack"), GOLD)
    lathe(d, head, [(0.001, -0.015), (0.115, -0.015), (0.125, 0.01), (0.09, 0.05), (0.03, 0.085), (0.001, 0.09)], srgb("8a5a3a"), "lack", 26)
    for k in range(16):
        g = k * np.pi / 8
        turn = np.array([(np.cos(g), 0, np.sin(g)), (-np.sin(g), 0, np.cos(g)), (0, 1, 0)], F32)
        patch(d, head + vec(np.cos(g), 0, np.sin(g)) * 0.17 + vec(0, 0.012, 0), ellipse(0, 0, 0.075, 0.036, 14), 0.018, [BUTTER, srgb("ffbf3f")][k % 2], "lack", turn)
    for s, tone in ((-1, srgb("5aa9e6")), (1, ROSE)):
        q = vec(x + s * 0.15, 1.15, wall_ + 0.03)
        lathe(d, q, [(0.001, 0), (0.032, 0), (0.032, 0.05), (0.001, 0.05)], GOLD, "lack", 16, np.array([(1, 0, 0), (0, 0, 1), (0, -1, 0)], F32))
        heart_patch(d, q + vec(0, 0, 0.055), 0.095, tone, "lack", SOUTH, 0.35)
    # Corner board with bottles
    brick(d, (END - 0.19, 1.28, HALL + 0.19), (0.24, 0.03, 0.22), PEARLY, "glasur", 0.012)
    for k, (dx, dz, tone, h) in enumerate([(-0.06, 0.03, "ff9db8", 0.19), (0.03, -0.03, "8ed3a8", 0.23), (0.06, 0.06, "ffcf6b", 0.15)]):
        q = vec(END - 0.19 + dx, 1.295, HALL + 0.19 + dz)
        lathe(d, q, [(0.001, 0), (0.034, 0), (0.038, 0.02), (0.036, h * 0.72), (0.016, h * 0.84), (0.016, h), (0.001, h)], srgb(tone), "lack", 16)
        pompom(d, q + vec(0, h + 0.012, 0), 0.018, PEARLY, "lack")
    # Rod for the curtain
    d.put(tube(np.linspace((5.22, 2.18, 5.78), (END - 0.08, 2.18, 5.78), 10).astype(F32), 0.019, 12), mat("lack"), GOLD)
    d.put(egg_mesh((5.20, 2.18, 5.78), (0.042, 0.036, 0.036), 14, 9), mat("lack"), GOLD)
    d.done()

    d = Ding("Duschvorhang", (5.72, 2.16, 5.78))
    v, u = grid(80, 130)
    x0, x1, y0, y1 = 5.29, 6.10, 2.15, 0.10
    fold = folds(u, v, 7, 1.7, 0.9)
    p = np.stack([x0 + (x1 - x0) * u, y0 + (y1 - y0) * v, 5.78 + 0.034 * fold * (0.35 + 0.65 * v)], -1)
    q = np.stack([u.ravel() * 1.10, (1 - v.ravel()) * 2.05], 1)
    c = blend(np.repeat(srgb("fffaf0")[None], len(q), 0), srgb("dff4f6"), step(1.9, 0.2, q[:, 1]))
    # Waves at the hem, above them fishes and bubbles
    for k, tone in enumerate(("8fd6de", "5fb7cb", "3f8fae")):
        c = blend(c, srgb(tone), step(0.012, -0.012, q[:, 1] - (0.44 - 0.14 * k) - 0.045 * np.sin(q[:, 0] * 14 + k * 1.9)))
    for k, (fx, fy, s, way) in enumerate([(0.28, 0.80, 0.17, 1), (0.78, 1.12, 0.18, -1), (0.32, 1.46, 0.17, -1), (0.80, 1.78, 0.16, 1)]):
        dx, dy = (q[:, 0] - fx) * way / s, (q[:, 1] - fy) / s
        tone = PAINTS[k % 6]
        body = np.hypot(dx, dy / 0.62) - 1
        tail = np.maximum(np.abs(dy) - 0.55 * (-dx - 0.75), np.maximum(-dx - 1.55, dx + 0.75))
        c = blend(c, tone, step(0.03, -0.03, np.minimum(body, tail)))
        c = blend(c, PEARLY, step(0.03, -0.03, np.abs(np.hypot(dx - 0.9, dy) - 0.85) - 0.07) * step(0.0, -0.05, body))
        c = blend(c, INK, step(0.02, -0.02, np.hypot(dx - 0.52, dy - 0.16) - 0.10))
    for k in range(13):
        fx, fy, r = (0.13 + 0.39 * k) % 1.06, 0.62 + 0.115 * k, 0.020 + 0.012 * (k % 3)
        c = blend(c, srgb("8fd6de"), step(0.006, -0.006, np.abs(np.hypot(q[:, 0] - fx, q[:, 1] - fy) - r) - 0.007))
    c = blend(c, BUTTER, step(0.985, 0.99, 1 - v.ravel()))
    cloth(d, "gardine", p, shaded(c.reshape(*u.shape, 3), fold, 0.80), (0, 0, 1), 0.008, 0.35 * v)
    for i in range(8):
        g = np.linspace(0, 2 * np.pi, 13)
        d.put(tube(np.stack([np.full(13, x0 + 0.04 + (x1 - x0 - 0.08) * i / 7), 2.18 + 0.032 * np.sin(g), 5.78 + 0.032 * np.cos(g)], 1).astype(F32), 0.006, 6), mat("lack"), ROSE)
    d.done()


def basin(d, at, r, tint, way, reach):
    """A shell to wash hands in, open to `way`"""
    at = vec(*at)
    lathe(d, at, [(0.001, 0), (r * 0.42, 0), (r * 0.80, 0.055), (r, 0.115), (r * 0.985, 0.130), (r * 0.93, 0.125), (r * 0.72, 0.070), (r * 0.30, 0.030), (0.001, 0.028)], tint, "glasur", 48, None, lambda a: 0.045 * np.cos(12 * a))
    disc(d, at + vec(0, 0.030, 0), r * 0.13, GOLD, "lack", 14, 0.006)
    back = at - vec(*way) * (r * 1.02)
    d.put(tube(spline([back, back + vec(0, 0.17, 0), back + vec(0, 0.245, 0) + vec(*way) * 0.06, back + vec(0, 0.255, 0) + vec(*way) * 0.6 * reach, back + vec(0, 0.200, 0) + vec(*way) * reach], 22), np.linspace(0.021, 0.016, 22), 12), mat("lack"), GOLD)


def washstand():
    d = Ding("Waschtisch")
    x, z, h = 5.83, 6.75, 0.84
    brick(d, (x + 0.01, 0.43, z), (0.50, 0.68, 1.12), srgb("ffe0e4"), "anstrich", 0.03, fine=True, floor=0.2)
    brick(d, (x, h - 0.025, z), (0.56, 0.05, 1.20), HONEY * 1.05, "quer", 0.02, fine=True)
    for s in SIDES:
        q = z + s * 0.275
        brick(d, (x - 0.245, 0.43, q), (0.03, 0.56, 0.50), srgb("f7b9c6"), "anstrich", 0.014)
        brick(d, (x - 0.258, 0.43, q), (0.025, 0.44, 0.38), srgb("ffd0d9"), "anstrich", 0.014)
        # A mussel on every door
        for k in range(5):
            g = (k - 2) * 0.42
            out = ellipse(0, 0.075, 0.030, 0.082, 16) @ np.array([(np.cos(g), -np.sin(g)), (np.sin(g), np.cos(g))])
            patch(d, (x - 0.270, 0.36, q), out, 0.012, [PEARLY, BUTTER][k % 2], "lack", WEST)
        pompom(d, (x - 0.285, 0.55, q - s * 0.17), 0.020, GOLD, "lack")
        for e in SIDES:
            lathe(d, (x + e * 0.18, 0, z + s * 0.48), [(0.001, 0), (0.028, 0), (0.045, 0.10)], HONEY, "holz", 14)
    basin(d, (x - 0.02, h, z), 0.205, PEARLY, (-1, 0, 0), 0.329)
    # Two cups with brushes, soap and a small plant
    for k, (dz, tint) in enumerate([(-0.44, LAGOON), (0.36, PETAL)]):
        q = vec(x + 0.05, h, z + dz)
        lathe(d, q, [(0.001, 0), (0.040, 0), (0.046, 0.10), (0.041, 0.10), (0.036, 0.02), (0.001, 0.02)], tint, "glasur", 18)
        for s in SIDES:
            top = q + vec(0.014 * s, 0.20, 0.036 * s)
            d.put(tube(np.array([q + vec(0, 0.03, 0), top], F32), 0.007, 7), mat("lack"), RAINBOW[(k * 2 + (s > 0)) % 6])
            brick(d, top + vec(-0.010, 0.006, 0), (0.024, 0.040, 0.014), PEARLY, "filz", 0.003)
    q = vec(x - 0.16, h, z + 0.44)
    lathe(d, q, [(0.001, 0), (0.05, 0), (0.066, 0.016), (0.060, 0.018), (0.001, 0.008)], srgb("8fd3c4"), "glasur", 20)
    heart_patch(d, q + vec(0, 0.020, 0), 0.075, srgb("ffb3c7"), "lack", UP, 0.45)
    d.done()
    d = Ding("Badspiegel")
    at = vec(END - 0.10, 1.72, z)
    out = ellipse(0, 0, 0.40, 0.46, 60)
    patch(d, at, out * 1.14, 0.045, HONEY, "holz", WEST)
    v, u = grid(20, 40)
    r, g = v * 0.985, u * 2 * np.pi
    c = blend(np.repeat(srgb("d9f1f7")[None], v.size, 0), srgb("ffffff"), step(0.10, -0.10, np.abs((r * np.cos(g) + r * np.sin(g)).ravel() - 0.35) - 0.12))
    cloth(d, "lack", np.stack([np.full(v.shape, at[0] - 0.052), at[1] + 0.46 * r * np.sin(g), at[2] + 0.40 * r * np.cos(g)], -1), c, (-1, 0, 0), 0)
    for k in range(18):
        g = k * np.pi / 9
        pompom(d, at + vec(-0.045, 0.50 * np.sin(g), 0.435 * np.cos(g)), 0.034, [PEARLY, PETAL, LAGOON][k % 3], "lack")
    # Two felt butterflies have landed on the frame.
    for by, bz, s, tone, second in [(0.43, 0.30, 0.17, PETAL, BUTTER), (-0.36, -0.40, 0.13, LILAC, PEARLY)]:
        for e in SIDES:
            for g, far, rx, ry, c in [(0.70, 0.60, 0.58, 0.40, tone), (-0.75, 0.45, 0.42, 0.30, second)]:
                o = ellipse(far, 0, rx, ry, 22) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])
                patch(d, at + vec(-0.08, by, bz), o * vec(e, 1, 0)[:2] * s, 0.012, c, "filz", WEST)
        d.put(egg_mesh(at + vec(-0.095, by, bz), (0.011, 0.45 * s, 0.012), 10, 8), mat("plüsch"), srgb("6b3f7a"))
    d.done()


def towels():
    rng = np.random.default_rng(84)
    d = Ding("Handtuchregal")
    x, z, w, dp = 4.66, 4.765, 0.62, 0.32
    for s in SIDES:
        brick(d, (x + s * (w / 2 - 0.02), 0.50, z), (0.04, 1.00, dp), PEARLY, "anstrich", 0.014)
    for y in (0.06, 0.38, 0.70, 1.00):
        brick(d, (x, y, z), (w - 0.02, 0.035, dp), HONEY if y == 1.0 else PEARLY, "quer" if y == 1.0 else "anstrich", 0.012)

    def roll(q, r, tint, second):
        """A rolled towel shows its spiral to the camera."""
        g = np.linspace(0, 5.2 * np.pi, 90)
        rr = r * (0.10 + 0.90 * g / g[-1])
        line = np.stack([rr * np.cos(g), rr * np.sin(g)], 1)
        v, u = grid(5, 90)
        p = np.stack([q[0] + np.broadcast_to(line[:, 0], u.shape), q[1] + r + np.broadcast_to(line[:, 1], u.shape), q[2] + (v - 0.5) * 0.25], -1)
        cloth(d, "flor", p, tint, (0, 1, 0), 0.010)
        d.put(tube(np.concatenate([np.stack([q[0] + line[:, 0], q[1] + r + line[:, 1], np.full(90, q[2] + 0.125)], 1)]).astype(F32), 0.013, 6), mat("flor"), second)
        lathe(d, vec(q[0], q[1] + r, q[2] - 0.12), [(0.001, 0), (r * 0.96, 0), (r * 0.96, 0.235), (0.001, 0.235)], tint * 0.82, "flor", 20, np.array([(1, 0, 0), (0, 0, 1), (0, -1, 0)], F32))

    tints = [ROSE, srgb("ffb05f"), BUTTER, srgb("8ed3a8"), srgb("6fb7e6"), srgb("b49ae6")]
    for k in range(4):
        row, col = divmod(k, 2)
        roll((x - 0.135 + 0.27 * col, 0.40 + 0.32 * row, z + 0.01), 0.115, tints[k], tints[k] * 0.4 + PEARLY * 0.6)
    woven(d, (x - 0.11, 0.08, z), 0.15, 0.17, srgb("e0ad78"), rows=6, posts=16, oval=0.75)
    for k in range(4):
        pompom(d, (x - 0.20 + 0.06 * k, 0.26, z + 0.02 * (-1) ** k), 0.055, PAINTS[k], "filz")
    lathe(d, (x + 0.18, 0.08, z), [(0.001, 0), (0.07, 0), (0.09, 0.05), (0.085, 0.15), (0.05, 0.19), (0.05, 0.22), (0.001, 0.22)], srgb("ffc3cf"), "glasur", 22)
    pot(d, (x - 0.14, 1.018, z + 0.02), 0.085, 0.14, LAGOON, band=PEARLY)
    big_leaves(d, (x - 0.14, 1.14, z + 0.02), 8, rng, 0.19, 0.10)
    duckling(d, (x + 0.15, 1.018, z + 0.01), 0.72, -0.9, tint=srgb("ffb3c7"))
    d.done()


def whale():
    """A big felt whale swims along the wall and blows a fountain of hearts."""
    d = Ding("Wal")
    z = HALL + 0.085
    cx, cy = 3.05, 1.98
    a = np.linspace(0, 2 * np.pi, 64, endpoint=False)
    c, s = np.cos(a), np.sin(a)
    # Round at the front, slim towards the tail
    body = np.stack([0.86 * c, 0.40 * s * (0.62 - 0.38 * c) / 0.8 + 0.10 * np.clip(c, 0, 1) ** 2], 1)
    patch(d, (cx, cy, z), body, 0.10, srgb("5f9fd8"), "filz", SOUTH)
    belly = np.stack([0.60 * c - 0.16, 0.17 * s * (0.66 - 0.34 * c) - 0.15], 1)
    patch(d, (cx, cy, z + 0.052), belly, 0.055, srgb("dff0fb"), "filz", SOUTH)
    for e, g in ((1, 0.95), (-1, -0.25)):
        o = ellipse(0.20, 0, 0.22, 0.085, 26) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])
        patch(d, (cx + 0.80, cy + 0.10, z + 0.01), o, 0.055, srgb("4d8bc6"), "filz", SOUTH)
    patch(d, (cx - 0.16, cy - 0.20, z + 0.09), ellipse(0, 0, 0.17, 0.075, 22) @ np.array([(0.86, -0.5), (0.5, 0.86)]), 0.045, srgb("4d8bc6"), "filz", SOUTH)
    d.put(egg_mesh((cx - 0.52, cy + 0.07, z + 0.088), (0.036, 0.046, 0.020), 14, 9), mat("lack"), INK)
    d.put(egg_mesh((cx - 0.535, cy + 0.088, z + 0.106), (0.011, 0.013, 0.006), 8, 6), mat("lack"), WHITE)
    patch(d, (cx - 0.44, cy - 0.055, z + 0.092), ellipse(0, 0, 0.055, 0.032, 16), 0.012, PETAL, "filz", SOUTH)
    g = np.linspace(3.5, 5.3, 14)
    d.put(tube(np.stack([cx - 0.62 + 0.12 * np.cos(g), cy + 0.03 + 0.10 * np.sin(g), np.full(14, z + 0.090)], 1).astype(F32), 0.009, 7), mat("filz"), srgb("2f5f94"))
    for k, (dx, dy, s_, tone) in enumerate([(-0.02, 0.50, 0.16, PETAL), (-0.22, 0.68, 0.13, BUTTER), (0.20, 0.70, 0.14, LAGOON), (0.0, 0.88, 0.17, ROSE), (-0.36, 0.94, 0.10, LILAC), (0.36, 0.96, 0.11, PETAL)]):
        heart_patch(d, (cx - 0.26 + dx, cy + dy, z), s_, tone, "filz", SOUTH, 0.22)
    # Waves of felt below it, bubbles and two small fishes beside it
    for k in range(15):
        x = 2.12 + 0.17 * k
        patch(d, (x, 1.545, z), ellipse(0, 0, 0.095, 0.075, 18, 0, np.pi), 0.030, [LAGOON, srgb("9fdbe3")][k % 2], "filz", SOUTH)
    for k, (x, y, r) in enumerate([(4.42, 2.10, 0.075), (4.58, 2.38, 0.105), (4.36, 2.62, 0.055), (1.72, 2.46, 0.10), (1.50, 2.76, 0.07), (1.92, 2.86, 0.055), (4.86, 2.82, 0.08)]):
        t = np.linspace(0, 2 * np.pi, 25)
        d.put(tube(np.stack([x + r * np.cos(t), y + r * np.sin(t), np.full(25, z + 0.012)], 1).astype(F32), 0.011, 6), mat("lack"), [LAGOON, PETAL, LILAC][k % 3])
        d.put(egg_mesh((x - 0.35 * r, y + 0.40 * r, z + 0.012), (0.018, 0.012, 0.006), 8, 6), mat("lack"), PEARLY)
    for x, y, s_, way, tone in [(1.98, 1.80, 0.13, 1, CORAL), (4.62, 1.76, 0.14, -1, BUTTER)]:
        patch(d, (x, y, z), ellipse(0, 0, s_, s_ * 0.62, 24), 0.035, tone, "filz", SOUTH)
        patch(d, (x - way * s_ * 1.15, y, z), np.array([(-0.35 * way, 0.55), (0.45 * way, 0.0), (-0.35 * way, -0.55)]) * s_, 0.020, tone * 0.9, "filz", SOUTH)
        d.put(egg_mesh((x + way * s_ * 0.52, y + 0.03, z + 0.034), (0.014, 0.017, 0.008), 10, 7), mat("lack"), INK)
    d.done()


def flower_bed():
    """Blossoms behind the bathroom, where the boards of Leonie's room end"""
    rng = np.random.default_rng(86)
    d = Ding("Beet")
    x0, x1, z0, z1 = END + 0.09, 7.70, HALL + 0.10, 7.02
    for size, at in [((0.10, 0.34, z1 - z0), (x1, 0.13, (z0 + z1) / 2)), ((x1 - x0 + 0.1, 0.34, 0.10), ((x0 + x1) / 2, 0.13, z1))]:
        brick(d, at, size, srgb("f3e3c4"), "anstrich", 0.03, fine=True)
    brick(d, ((x0 + x1) / 2, 0.08, (z0 + z1) / 2), (x1 - x0, 0.30, z1 - z0), srgb("6b4a35"), "wiese", 0.02)
    m = 46
    for k, (x, z) in enumerate([(6.68, 4.98), (7.24, 5.35), (6.70, 5.86), (7.26, 6.22), (6.72, 6.66)]):
        bushel(d, (x, 0.34, z), (0.34, 0.17, 0.32), 90, rng, 0.13)
    shape = flower_shape(5, 0.35, 0.42, 2)
    p = np.stack([rng.uniform(x0 + 0.12, x1 - 0.12, m), rng.uniform(0.42, 0.64, m), rng.uniform(z0 + 0.12, z1 - 0.12, m)], 1)
    up = unit(np.stack([rng.normal(0, 0.35, m), np.ones(m), 0.3 + rng.normal(0, 0.3, m)], 1))
    strew(d, shape[0], mat("blüte"), np.array([PINK, srgb("fff4e4"), srgb("ffc553"), srgb("b99cf5")])[rng.integers(0, 4, m)], p.astype(F32), axes(up, rng.uniform(0, 6, m)), rng.uniform(0.07, 0.11, m), shape[1], shape[2], loose=0.12)
    return d.done()


def awning(name, x0, x1, z0, z1, felt, motif):
    """A felt cover for the time nobody can look inside, with walls to three sides"""
    d = Ding(name)
    top = raum.TOP
    v, u = grid(16, 30)
    x, z = x0 + (x1 - x0) * u, z0 + (z1 - z0) * v
    edge = np.minimum(np.minimum(x - x0, x1 - x), np.minimum(z - z0, z1 - z))
    cloth(d, "filz", np.stack([x, top - 0.02 + 0.05 * step(0.0, 0.35, edge), z], -1), srgb(felt), (0, 1, 0), 0)
    a, b, c, e = x0 + 0.2, x1 - 0.2, z0 + 0.2, z1 - 0.2
    path = np.array([(a, c), (b, c), (b, e), (a, e), (a, c)], F32)
    line = np.concatenate([np.linspace(p, q, 44) for p, q in zip(path, path[1:])])
    d.put(stitches(np.stack([line[:, 0], np.full(len(line), top + 0.02), line[:, 1]], 1).astype(F32), 0.13, 0.09, 0.012), mat("filz"), srgb("fff0e2"))
    motif(d, top + 0.03)
    for size, at in [((x1 - x0, top - 0.02, 0.02), ((x0 + x1) / 2, top / 2, z1)), *(((0.02, top - 0.02, z1 - z0), (x, top / 2, (z0 + z1) / 2)) for x in (x0, x1))]:
        brick(d, at, size, srgb("dcecec"), "putz", 0.004)
    return d.done()


def bubbles(d, y):
    for k, (px, pz, r) in enumerate([(2.2, 5.6, 0.42), (3.5, 6.4, 0.56), (4.7, 5.5, 0.36), (5.4, 6.7, 0.30), (1.5, 6.8, 0.26)]):
        patch(d, (px, y, pz), ellipse(0, 0, r, r, 34), 0.03, [srgb("d9f1f3"), srgb("f9ccd6"), srgb("fff0c4")][k % 3], "filz", UP)
        patch(d, (px - 0.35 * r, y + 0.025, pz - 0.35 * r), ellipse(0, 0, 0.2 * r, 0.14 * r, 18), 0.015, PEARLY, "filz", UP)


def hearts(d, y):
    for k, (px, pz, s_) in enumerate([(-10.9, 17.4, 1.15), (-11.7, 16.5, 0.50), (-9.95, 16.6, 0.62), (-11.7, 18.5, 0.60), (-9.9, 18.4, 0.48)]):
        heart_patch(d, (px, y, pz), s_, [srgb("fff0e2"), srgb("ffd98a"), srgb("fbd0da")][k % 3], "filz", UP, 0.04)


# --- guest toilet ----------------------------------------------------------------------------


def toilet(names, BX, BZ, back, seat, tone):
    d = Ding(names[0])
    at = vec(BX, 0, BZ)
    # Foot, bowl and seat grow out of each other like a cup.
    bowl = [(0.13, 0.20, 0.0), (0.135, 0.205, 0.05), (0.115, 0.17, 0.14), (0.15, 0.20, 0.27), (0.195, 0.255, 0.38), (0.205, 0.265, 0.415)]
    shell_(d, at + vec(0, 0, 0.12), bowl, tone, "glasur", 2.3, 48)
    shell_(d, at + vec(0, 0, 0.12), [(0.205, 0.265, 0.415), (0.150, 0.205, 0.415), (0.115, 0.165, 0.33), (0.001, 0.001, 0.29)], srgb("fffaf6"), "glasur", 2.3, 48)
    ring_ = [(0.215, 0.275, 0.420), (0.222, 0.282, 0.440), (0.205, 0.265, 0.462), (0.165, 0.222, 0.462), (0.148, 0.205, 0.442), (0.150, 0.208, 0.420)]
    shell_(d, at + vec(0, 0, 0.12), ring_, seat, "lack", 2.3, 48)
    # The lid leans at the pipe, a heart with a smile.
    lean = np.array([(1, 0, 0), (0, 0.985, -0.174), (0, 0.174, 0.985)], F32)
    patch(d, at + vec(0, 0.47, -0.155), ellipse(0, 0.20, 0.205, 0.235, 40), 0.030, seat, "lack", lean)
    heart_patch(d, at + vec(0, 0.68, -0.155 - 0.036 + 0.035), 0.20, PEARLY, "lack", lean, 0.14)
    d.done()
    # High tank on the wall with a pipe
    d = Ding(names[1])
    wall_ = back + 0.09
    brick(d, (BX, 1.92, wall_ + 0.115), (0.54, 0.36, 0.23), tone, "glasur", 0.06, fine=True)
    brick(d, (BX, 2.115, wall_ + 0.115), (0.60, 0.05, 0.28), seat, "lack", 0.022, fine=True)
    heart_patch(d, (BX, 1.92, wall_ + 0.235), 0.19, ROSE, "glasur", SOUTH, 0.12)
    for s in SIDES:
        star_patch(d, (BX + s * 0.17, 1.96, wall_ + 0.232), 0.045, BUTTER, "glasur", SOUTH, 0.12)
    d.put(tube(spline([vec(BX, 1.76, wall_ + 0.10), vec(BX, 1.2, wall_ + 0.10), vec(BX, 0.62, wall_ + 0.10), vec(BX, 0.33, wall_ + 0.18)], 26), 0.034, 14), mat("lack"), GOLD)
    for y in (0.95, 1.55):
        lathe(d, (BX, y, wall_ + 0.10), [(0.034, 0), (0.048, 0.006), (0.048, 0.034), (0.034, 0.040)], GOLD * 1.05, "lack", 18)
    # Lever and roll of paper
    d.put(tube(np.array([(BX - 0.27, 2.02, wall_ + 0.12), (BX - 0.42, 2.05, wall_ + 0.12)], F32), 0.012, 9), mat("lack"), GOLD)
    q = vec(BX + 0.46, 0.78, wall_ + 0.10)
    d.put(tube(np.array([q + vec(-0.11, 0, 0), q + vec(0.11, 0, 0)], F32), 0.011, 8), mat("holz"), HONEY)
    lathe(d, q + vec(-0.075, 0, 0), [(0.020, 0), (0.070, 0), (0.070, 0.15), (0.020, 0.15)], PEARLY, "papier", 24, np.array([(0, 1, 0), (1, 0, 0), (0, 0, 1)], F32))
    v, u = grid(10, 6)
    cloth(d, "papier", np.stack([q[0] + (u - 0.5) * 0.15, q[1] - 0.26 * v, q[2] + 0.070 + 0.018 * np.sin(v * 5)], -1), PEARLY, (0, 0, 1), 0.002)
    for k in range(3):
        heart_patch(d, q + vec(0, -0.07 - 0.075 * k, 0.074 + 0.016 * np.sin(1.4 + k * 1.4)), 0.045, PETAL, "papier", SOUTH, 0.05)
    d.done()

    # Water with a swirl, turned by the game
    d = Ding(names[2], (BX, 0.345, BZ + 0.12))
    f, g = np.meshgrid(np.linspace(0, 1, 16), np.linspace(0, 2 * np.pi, 49), indexing="ij")
    c = blend(np.repeat(srgb("7fcbe6")[None], f.size, 0), srgb("e4f8ff"), step(0.25, 0.75, np.sin(3 * g + 7 * f)).ravel() * step(0.02, 0.3, f.ravel()))
    cloth(d, "lack", np.stack([BX + 0.122 * f * np.cos(g), 0.345 - 0.012 * (1 - f) ** 2, BZ + 0.12 + 0.122 * f * np.sin(g)], -1), c, (0, 1, 0), 0)
    d.done()
    d = Ding(names[3], (BX - 0.41, 2.04, back + 0.21))
    x, z = BX - 0.41, back + 0.21
    for k in range(11):
        y = 2.03 - 0.075 * k
        t = np.linspace(0, 2 * np.pi, 13)
        flat = np.stack([0.016 * np.cos(t), 0.044 * np.sin(t)], 1)
        p = np.stack([x + flat[:, 0] * (k % 2 == 0), y + flat[:, 1], z + flat[:, 0] * (k % 2)], 1)
        d.put(tube(p.astype(F32), 0.006, 6), mat("lack"), GOLD)
    heart_patch(d, (x, 1.16, z + 0.01), 0.15, ROSE, "lack", SOUTH, 0.40)
    heart_patch(d, (x, 1.16, z - 0.01), 0.15, ROSE, "lack", NORTH, 0.40)
    d.done()


def small_basin():
    rng = np.random.default_rng(85)
    d = Ding("Gaestebecken")
    x, z = -9.46, 17.15
    lathe(d, (x, 0, z), [(0.001, 0), (0.15, 0), (0.155, 0.03), (0.085, 0.09), (0.065, 0.28), (0.085, 0.48), (0.12, 0.55), (0.001, 0.55)], srgb("fff3f0"), "glasur", 30)
    for k in range(3):
        heart_patch(d, (x - 0.082 - 0.010 * abs(k - 1), 0.19 + 0.12 * k, z), 0.070, [ROSE, BUTTER, LAGOON][k], "glasur", WEST, 0.15)
    basin(d, (x - 0.02, 0.55, z), 0.185, srgb("ffd3db"), (-1, 0, 0), 0.299)
    lathe(d, (x + 0.08, 0.65, z - 0.27), [(0.001, -0.05), (0.034, -0.05), (0.036, 0.07), (0.014, 0.10), (0.014, 0.13), (0.001, 0.13)], srgb("8ed3a8"), "lack", 16)
    d.put(tube(np.array([(x + 0.08, 0.78, z - 0.27), (x + 0.08, 0.805, z - 0.27), (x + 0.03, 0.805, z - 0.27)], F32), 0.008, 7), mat("lack"), GOLD)
    brick(d, (x + 0.09, 0.585, z - 0.27), (0.15, 0.03, 0.16), HONEY, "holz", 0.012)
    d.done()
    d = Ding("Rollenhocker")
    x, z = -9.55, 16.02
    for sx in SIDES:
        for sz in SIDES:
            d.put(tube(np.array([(x + sx * 0.16, 0, z + sz * 0.15), (x + sx * 0.11, 0.42, z + sz * 0.11)], F32), 0.022, 9), mat("holz"), HONEY)
    lathe(d, (x, 0.42, z), [(0.001, 0), (0.185, 0), (0.195, 0.02), (0.185, 0.045), (0.001, 0.045)], HONEY * 1.05, "holz", 30)
    for dx, y, tint in [(-0.085, 0.465, PEARLY), (0.085, 0.465, srgb("ffe3ea")), (0.0, 0.605, srgb("e3f6f2"))]:
        lathe(d, (x + dx, y, z), [(0.024, 0), (0.078, 0), (0.080, 0.012), (0.080, 0.126), (0.078, 0.138), (0.024, 0.138), (0.024, 0)], tint, "papier", 26)
    pot(d, (x, 0.743, z), 0.055, 0.09, ROSE, band=PEARLY)
    bunch(d, (x, 0.83, z), 7, rng, 0.17, 0.038)
    d.done()


def steps():
    """A step for small feet in front of the washstand"""
    d = Ding("Tritt")
    x, z, h = 5.32, 6.75, 0.24
    brick(d, (x, h - 0.02, z), (0.33, 0.04, 0.49), HONEY * 1.05, "quer", 0.016, fine=True)
    for s_ in SIDES:
        brick(d, (x, (h - 0.04) / 2, z + s_ * 0.205), (0.28, h - 0.04, 0.04), srgb("ffd0d9"), "anstrich", 0.012)
    brick(d, (x + 0.02, 0.13, z), (0.03, 0.10, 0.38), srgb("f7b9c6"), "anstrich", 0.010)
    # Two little footprints show where to stand.
    for s_ in SIDES:
        patch(d, (x + 0.02, h + 0.001, z + s_ * 0.075), ellipse(0.0, 0, 0.075, 0.036, 20), 0.008, LAGOON, "filz", UP)
        for k in range(4):
            patch(d, (x + 0.112 - 0.006 * abs(k - 1.5), h + 0.001, z + s_ * 0.075 + (k - 1.5) * 0.020), ellipse(0, 0, 0.012, 0.009, 10), 0.008, LAGOON, "filz", UP)
    d.done()


def jets():
    """The water of every tap hangs from its own node, so the game lets it run. The
    last one belongs to the kitchen."""
    for i, (x, y, z, deep) in enumerate([(-9.59, 0.745, 17.15, 0.145), (5.69, 1.035, 6.75, 0.145), (-8.47, 1.095, 10.0, 0.125)]):
        d = Ding(f"Strahl.{i}", (x, y, z))
        v, u = grid(26, 25)
        g = u * 2 * np.pi
        r_ = 0.0125 + 0.0035 * np.sin(2 * g + v * 11) * step(0.05, 0.4, v) + 0.012 * step(0.86, 1.0, v)
        p = np.stack([x + r_ * np.cos(g), y - deep * v, z + r_ * np.sin(g)], -1)
        c = blend(np.repeat(srgb("8fd6ee")[None], v.size, 0), srgb("f2fcff"), step(0.2, 0.9, np.sin(2 * g + v * 11)).ravel())
        cloth(d, "lack", p, c, (0, 0, 1), 0)
        d.done()


def pictures():
    d = Ding("WCbilder")
    z = CLOSET + 0.10
    for k, (x, y, s, tint) in enumerate([(-11.14, 1.98, 1.0, LAGOON), (-11.60, 2.22, 0.8, BUTTER), (-11.62, 1.68, 0.8, ROSE), (-12.06, 1.95, 0.9, LILAC)]):
        picture(d, (x, y, z), (0.38 * s, 0.44 * s), "lack", lambda put: raum.drawing(put, 0.38, 0.44, (k * 2 + 1) % 5), SOUTH, 0.032, tint)
    # A garland of felt hearts sways along the paper.
    line = np.array([(-12.35 + 3.0 * f, 2.92 - 0.26 * np.sin(np.pi * ((f * 2) % 1)), z) for f in np.linspace(0, 1, 60)], F32)
    d.put(tube(line, 0.006, 5), mat("filz"), PEARLY)
    for k in range(11):
        q = line[3 + int(k * 5.3)]
        heart_patch(d, q + vec(0, -0.075, 0.005), 0.13, RAINBOW[k % 6], "filz", SOUTH, 0.2)
    d.done()
    d = Ding("WCspiegel")
    at = vec(WC_X - 0.10, 1.48, 17.15)
    patch(d, at, heart_line(0, 0, 0.74, 60), 0.045, srgb("f58fa8"), "lack", WEST)
    patch(d, at + vec(-0.040, 0.012, 0), heart_line(0, 0, 0.60, 60), 0.012, srgb("dff3f9"), "lack", WEST)
    for k in range(3):
        brick(d, at + vec(-0.056, 0.10 - 0.05 * k, 0.09 - 0.05 * k), (0.004, 0.10 - 0.02 * k, 0.016), WHITE, "lack", 0.001, turned(0.7, 0, 0))
    d.done()


def all_pieces():
    floors()
    raum.TRAIT[0] = " außen"
    whale()
    pictures()
    raum.TRAIT[0] = ""
    tub()
    foam()
    shower()
    washstand()
    towels()
    flower_bed()
    for loo in LOOS:
        toilet(*loo)
    steps()
    jets()
    small_basin()
    raum.TRAIT[0] = " außen"
    awning("Baddeckel", BATH + 0.12, END + 0.12, HALL + 0.02, SOUTH_ + 0.12, "9fd3d8", bubbles)
    awning("WCdeckel", SIDE + 0.12, WC_X + 0.12, CLOSET - 0.12, WC_Z + 0.12, "f2aebd", hearts)
    raum.TRAIT[0] = ""
