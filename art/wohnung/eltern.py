"""The parents' room: a night sky in blue on the walls and a big bed below it that
is as good for jumping as the one of Leonie."""

import raum
from bausteine import *
from wohnen import UP, picture_book

PLAN, _ = plan()
EX, FROM, BACK, SEAT = PLAN["EAST"], PLAN["PARENTS"], PLAN["BACK"], PLAN["SEAT"]
END = 0.6
BX, BZ, BW, BL = -4.9, 9.17, 2.4, 3.1  # the big bed
NIGHT, DUSK, POWDER = srgb("2f4a96"), srgb("5b78c8"), srgb("b9cbf2")
VIOLET, CLOUD, STAR = srgb("a99be2"), srgb("f1f4ff"), srgb("ffd867")
LINING = srgb("fff3df")


def crescent(cx, cy, r, spin=0.0, n=30):
    """Outline of a slim moon that opens to the right, turned by `spin`"""
    a = np.linspace(0.80, 2 * np.pi - 0.80, n)
    outer = np.stack([np.cos(a), np.sin(a)], 1)
    b = np.linspace(2 * np.pi - 1.17, 1.17, n)
    # The inner edge is an arc through both tips.
    inner = np.stack([0.42 + 0.76 * np.cos(b), 0.7785 * np.sin(b)], 1)
    p = np.concatenate([outer, inner[1:-1]]) * r
    c, s = np.cos(spin), np.sin(spin)
    return p @ np.array([(c, s), (-s, c)]) + np.array([cx, cy])


def moon(d, at, r, color, name, turn, thick=0.05, spin=0.0):
    """A padded crescent. It is not round enough for `patch`, so it gets a skin of
    bands between both edges."""
    n = 34
    a = np.linspace(0.80, 2 * np.pi - 0.80, n)
    b = np.linspace(1.17, 2 * np.pi - 1.17, n)
    outer = np.stack([np.cos(a), np.sin(a)], 1)
    inner = np.stack([0.42 + 0.76 * np.cos(b), 0.7785 * np.sin(b)], 1)
    c, s = np.cos(spin), np.sin(spin)
    turned_ = np.array([(c, s), (-s, c)])
    rows = []
    for f in np.linspace(0, 1, 9):
        flat = (outer * (1 - f) + inner * f) @ turned_ * r
        high = thick * np.sin(np.pi * np.clip(f, 0.0, 1.0)) ** 0.6 * np.sin(np.linspace(0.02, np.pi - 0.02, n)) ** 0.35
        rows.append(np.concatenate([flat, high[:, None]], 1))
    p = np.stack(rows)
    shape = sheet(p.astype(F32))
    v, t, nn = shape
    if nn[:, 2].mean() < 0:
        t, nn = t[:, ::-1], -nn
    d.put(moved((v, t, nn), at, turn), mat(name), color)


def floor():
    d = Ding("Elternboden")
    raum.planks(d, np.random.default_rng(18), EX, FROM, END, BACK, [srgb(c) for c in ("cf9a6c", "d9a87a", "c58f63", "d3a071", "dfb186")])
    # A round rug: the moon among stars, with a border of little waves
    cx, cz, big = -2.45, 11.1, 1.50
    n, m = 66, 150
    f, a = np.meshgrid(np.linspace(0.0, 1, n), np.linspace(0, 2 * np.pi, m), indexing="ij")
    wave = big * (1 + 0.018 * np.cos(18 * a))
    x, z = f * wave * np.cos(a), f * wave * np.sin(a)
    q, r = np.stack([x.ravel(), -z.ravel()], 1), f.ravel()
    c = blend(np.repeat(srgb("35509f")[None], len(r), 0), srgb("6c8bd6"), 0.5 + 0.5 * np.sin(q[:, 0] * 2.1 + q[:, 1] * 3.2 + 1.2 * np.sin(q[:, 0] * 1.7)))
    c *= (1 + 0.05 * np.sin(q[:, 0] * 60) * np.sin(q[:, 1] * 60))[:, None]
    band = lambda lo, hi: step(lo - 0.006, lo + 0.006, r) * step(hi + 0.006, hi - 0.006, r)
    c = blend(c, LINING, band(0.90, 1.1))
    c = blend(c, srgb("ffd36b"), band(0.845, 0.875))
    disc_ = np.hypot(q[:, 0] + 0.12, q[:, 1]) - 0.62
    bite = 0.50 - np.hypot(q[:, 0] - 0.16, q[:, 1] - 0.10)
    c = blend(c, srgb("ffe09a"), step(0.012, -0.012, np.maximum(disc_, bite)))
    for px, py, s in [(0.42, 0.34, 0.17), (0.72, -0.18, 0.12), (0.22, -0.30, 0.11), (-0.92, 0.55, 0.12), (0.20, 0.92, 0.13), (-0.72, -0.82, 0.13), (0.62, -0.82, 0.15), (0.98, 0.36, 0.09), (-1.04, -0.18, 0.09)]:
        g = np.arctan2(q[:, 0] - px, q[:, 1] - py)
        c = blend(c, srgb("fff0c4"), step(0.010, -0.010, np.hypot(q[:, 0] - px, q[:, 1] - py) - s * star_reach(g)))
    y = 0.012 + 0.014 * step(1.0, 0.97, f)
    cloth(d, "flor", np.stack([cx + x, y, cz + z], -1), c, (0, 1, 0), 0)
    for k in range(36):
        g = k * np.pi / 18
        pompom(d, (cx + (big + 0.035) * np.cos(g), 0.028, cz + (big + 0.035) * np.sin(g)), 0.034, [LINING, srgb("ffd36b"), POWDER][k % 3])
    return d.done()


def cover():
    """A felt cover with moon and stars for the time nobody can look inside"""
    d = Ding("Elterndeckel")
    x0, x1, z0, z1, top = EX + 0.06, END + 0.12, FROM + 0.02, BACK + 0.12, raum.TOP
    v, u = grid(24, 34)
    x, z = x0 + (x1 - x0) * u, z0 + (z1 - z0) * v
    edge = np.minimum(np.minimum(x - x0, x1 - x), np.minimum(z - z0, z1 - z))
    cloth(d, "filz", np.stack([x, top - 0.02 + 0.05 * step(0.0, 0.35, edge), z], -1), srgb("8ea3da"), (0, 1, 0), 0)
    a, b, c, e = x0 + 0.2, x1 - 0.2, z0 + 0.2, z1 - 0.2
    path = np.array([(a, c), (b, c), (b, e), (a, e), (a, c)], F32)
    line = np.concatenate([np.linspace(p, q, 50) for p, q in zip(path, path[1:])])
    d.put(stitches(np.stack([line[:, 0], np.full(len(line), top + 0.02), line[:, 1]], 1).astype(F32), 0.13, 0.09, 0.012), mat("filz"), srgb("fff0e2"))
    moon(d, (-4.6, top + 0.03, 10.4), 0.95, srgb("ffe09a"), "filz", UP, 0.04, 0.5)
    for x, z, s, k in [(-2.7, 9.3, 0.42, 0), (-1.4, 11.4, 0.52, 1), (-6.6, 8.9, 0.34, 1), (-6.3, 12.0, 0.40, 0), (-3.2, 12.2, 0.28, 1), (-0.6, 8.9, 0.30, 1)]:
        star_patch(d, (x, top + 0.03, z), s, [srgb("fff0c4"), srgb("ffd36b")][k], "filz", UP, 0.04, 0.3 * k)
    for size, at in [((x1 - x0, top - 0.02, 0.02), ((x0 + x1) / 2, top / 2, z1)), ((0.02, top - 0.02, z1 - z0), (x1, top / 2, (z0 + z1) / 2))]:
        brick(d, at, size, srgb("e4dcec"), "putz", 0.004)
    return d.done()


def night_sky():
    """Shining stars, clouds of felt and the moon above the big bed"""
    rng = np.random.default_rng(71)

    def shine(d, wall, spots):
        """Stars as (along, height, size) on a wall, given by a point and its frame"""
        for k, (u, y, s) in enumerate(spots):
            at = wall[0] + vec(0, y, 0) + wall[1][0] * u
            star_patch(d, at, s, [STAR, srgb("fff2c2"), srgb("ffe08c")][k % 3], "zauber", wall[1], 0.22, 0.5 * np.sin(k * 2.3))

    def fluff(d, at, size, tint, turn):
        """A cloud of four plump cushions"""
        for dx, dy, rx, ry in [(-0.62, -0.10, 0.46, 0.30), (0.0, 0.10, 0.58, 0.44), (0.62, -0.06, 0.48, 0.32), (0.05, -0.16, 0.86, 0.24)]:
            patch(d, vec(*at) + (vec(dx, dy, 0.0) * size) @ turn, ellipse(0, 0, rx * size, ry * size, 30), 0.16 * size, tint, "plüsch", turn)

    north = (vec(0, 0, FROM + 0.085), SOUTH)
    d = Ding("Nachtsterne.6")
    moon(d, (-5.05, 2.98, FROM + 0.088), 0.50, srgb("ffe6a0"), "zauber", SOUTH, 0.10, 0.42)
    shine(d, north, [(-4.72, 3.02, 0.105), (-4.52, 3.36, 0.06), (-4.12, 2.62, 0.13), (-3.72, 3.18, 0.09), (-3.28, 2.40, 0.075), (-3.22, 3.46, 0.12), (-5.98, 3.42, 0.11), (-6.12, 2.42, 0.14), (-6.72, 2.86, 0.085), (-7.12, 3.42, 0.12), (-7.18, 2.10, 0.08), (-6.62, 1.72, 0.06), (-3.62, 1.92, 0.07), (-5.62, 2.30, 0.055)])
    fluff(d, (-6.62, 3.16, FROM + 0.09), 0.34, CLOUD, SOUTH)
    fluff(d, (-3.50, 2.80, FROM + 0.09), 0.30, srgb("dfe6ff"), SOUTH)
    # The Great Bear on a thread
    bear = [(-7.22, 2.62), (-6.96, 2.50), (-6.70, 2.42), (-6.44, 2.22), (-6.38, 1.96), (-6.02, 1.98), (-5.98, 2.24)]
    way = np.array([(x, y, FROM + 0.10) for x, y in bear + [bear[3]]], F32)
    for a, b in zip(way, way[1:]):
        d.put(tube(np.array([a, b], F32), 0.005, 5), mat("filz"), srgb("dfe6ff"))
    for q in way[:-1]:
        pompom(d, q, 0.026, srgb("fff2c2"), "zauber")
    d.done()
    d = Ding("Nachtsterne.14")
    shine(d, north, [(-0.62, 3.30, 0.08), (0.30, 3.42, 0.11), (0.36, 2.30, 0.07), (-0.66, 1.62, 0.06)])
    picture(d, (-0.16, 2.34, FROM + 0.10), (0.46, 0.54), "lack", two_hearts, SOUTH, 0.035, STAR)
    d.done()
    d = Ding("Nachtsterne.2")
    west = (vec(EX + 0.085, 0, 0), EAST)
    shine(d, west, [(-u, y, s) for u, y, s in [(8.10, 3.10, 0.12), (8.72, 2.52, 0.08), (9.30, 3.36, 0.10), (9.86, 2.86, 0.07), (10.86, 3.40, 0.12), (12.70, 3.24, 0.10), (12.62, 2.10, 0.07)]])
    fluff(d, (EX + 0.09, 3.12, 10.30), 0.32, CLOUD, EAST)
    for k, (z, y, s) in enumerate([(9.02, 1.92, 1.0), (9.66, 2.10, 0.82)]):
        picture(d, (EX + 0.10, y, z), (0.40 * s, 0.46 * s), "lack", lambda put: raum.drawing(put, 0.4, 0.46, [2, 4][k]), EAST, 0.032, [CLOUD, VIOLET][k])
    d.done()
    d = Ding("Nachtsterne.15")
    east = (vec(END - 0.085, 0, 0), WEST)
    shine(d, east, [(8.02, 3.24, 0.10), (8.60, 2.60, 0.13), (9.06, 3.44, 0.07), (8.30, 1.80, 0.07), (11.62, 3.52, 0.08)])
    fluff(d, (END - 0.09, 3.06, 8.42), 0.26, srgb("dfe6ff"), WEST)
    return d.done()


def two_hearts(put):
    put([(-0.23, -0.27), (0.23, -0.27), (0.23, 0.27), (-0.23, 0.27)], srgb("ffe3ea"), 0)
    put(heart_line(-0.055, 0.03, 0.25), ROSE, 2)
    put(heart_line(0.075, -0.05, 0.20), srgb("5b78c8"), 4)
    for x, y in ((-0.15, 0.19), (0.15, 0.17), (0.0, -0.20)):
        put(star_line(x, y, 0.030), srgb("ffc553"), 5)


def bed():
    d = Ding("Elternbett")
    wood, x0, x1, z0, z1 = srgb("f3dcc0"), BX - BW / 2, BX + BW / 2, BZ - BL / 2, BZ + BL / 2
    for s in SIDES:
        brick(d, (BX + s * (BW / 2 - 0.05), 0.27, BZ), (0.085, 0.24, BL - 0.10), wood, "quer", 0.03, fine=True)
        for z in (z0 + 0.22, z1 - 0.16):
            lathe(d, (BX + s * (BW / 2 - 0.10), 0, z), [(0.001, 0), (0.040, 0), (0.062, 0.03), (0.070, 0.07), (0.048, 0.12), (0.060, 0.17)], HONEY, "holz", 18)
    brick(d, (BX, 0.27, z1 - 0.05), (BW - 0.02, 0.24, 0.085), wood, "holz", 0.03, fine=True)
    heart_patch(d, (BX, 0.275, z1 - 0.004), 0.17, STAR, "lack", SOUTH, 0.2)
    # The headboard is a big quilted cloud.
    a = np.arange(84) * 2 * np.pi / 84
    bumps = [(-0.92, 0.72, 0.44), (-0.50, 1.10, 0.46), (0.05, 1.28, 0.50), (0.58, 1.08, 0.46), (0.95, 0.70, 0.42), (0.0, 0.62, 0.85)]
    far = np.zeros(84)
    mid = np.array([0.0, 0.78])
    ray = np.stack([np.sin(a), np.cos(a)], 1)
    for cx, cy, r in bumps:
        q = np.array([cx, cy]) - mid
        along_ = ray @ q
        under = r * r - (q @ q - along_**2)
        far = np.maximum(far, np.where(under > 0, along_ + np.sqrt(np.maximum(under, 0)), 0))
    line = ray * far[:, None]
    line[:, 1] = np.maximum(line[:, 1], 0.20 - mid[1])
    line[:, 0] = np.clip(line[:, 0], -1.28, 1.28)
    patch(d, (BX, mid[1], FROM + 0.10), line, 0.15, POWDER, "samt", SOUTH)
    edge = np.concatenate([line, line[:1]]) * 0.985
    d.put(tube(np.stack([BX + edge[:, 0], mid[1] + edge[:, 1], np.full(85, FROM + 0.125)], 1).astype(F32), 0.022, 8), mat("samt"), CLOUD)
    for x, y in [(-0.72, 0.98), (-0.24, 1.02), (0.24, 1.02), (0.72, 0.98), (-0.48, 1.28), (0.02, 1.36), (0.52, 1.28)]:
        star_patch(d, (BX + x, y, FROM + 0.238 - 0.05 * abs(x)), 0.062, STAR, "lack", SOUTH, 0.4)
    d.done()
    mattress()
    pillows()


def slippers():
    """Two pairs wait beside the bed."""
    d = Ding("Hausschuhe")
    for (x, z, yaw), tint in [((-3.36, 9.55, 0.4), VIOLET), ((-3.42, 10.05, 0.1), srgb("ff9fb4"))]:
        turn = turned(0, yaw, 0)
        for s in SIDES:
            p = vec(x + s * 0.07, 0, z)
            f = lambda q: cut_slipper((q - p) @ turn.T)
            d.sculpt(f, (p - vec(0.17, 0.01, 0.19), p + vec(0.17, 0.12, 0.19)), 0.012, 700, mat("plüsch"), tint, strength=0.3)
    return d.done()


def cut_slipper(p):
    sole = egg(p, (0, 0.022, 0), (0.052, 0.022, 0.125))
    toe = egg(p, (0, 0.040, -0.055), (0.054, 0.046, 0.070))
    return join(sole, toe, 0.015)


def mattress():
    """Mattress and quilt dip together, their origin is the frame below them."""
    d = Ding("Matratze", (BX, 0.33, BZ))
    f = lambda p: box(p, (BX, 0.475, BZ + 0.04), (BW / 2 - 0.05, 0.145, BL / 2 - 0.10), 0.075)
    d.sculpt(f, (vec(BX - 1.25, 0.28, BZ - 1.58), vec(BX + 1.25, 0.68, BZ + 1.62)), 0.045, 3600, mat("leinen"), CLOUD, reach=0.06)
    # The quilt hangs down on three sides.
    half, z0, z1, drop = BW / 2 - 0.03, BZ - 0.72, BZ + BL / 2 - 0.05, 0.40
    n, m = 118, 104
    s = np.linspace(-half - drop, half + drop, n)
    t = np.linspace(z0, z1 + drop, m)
    s, t = np.meshgrid(s, t, indexing="ij")
    ex, ez = np.maximum(np.abs(s) - half, 0), np.maximum(t - z1, 0)
    over = np.hypot(ex, ez)
    way = np.arctan2(ez, ex + 1e-6)
    ring_ = np.where(way > 0.01, s * 0 + way * 1.4, t * 3.1) + np.sign(s) * 1.1
    fall = np.maximum(over - 0.05, 0)
    ripple = step(0.04, 0.34, over) * np.sin(np.where(ez > ex, s * 9.5, t * 9.5) + ring_)
    out = 0.055 * step(0, 0.09, over) + 0.030 * ripple + 0.05 * step(0.1, 0.4, over)
    x = BX + np.clip(s, -half, half) + np.sign(s) * np.cos(way) * out * (over > 0)
    z = np.minimum(t, z1) + np.sin(way) * out * (over > 0)
    cell = 0.40
    i, j = np.floor(s / cell + 0.5), np.floor((t - z0) / cell)
    a = np.abs(((s / cell + 0.5) % 1) - 0.5) * 2
    b = np.abs((((t - z0) / cell) % 1) - 0.5) * 2
    seam = np.maximum(a, b)
    puff = 0.013 * (1 - seam**4)
    y = SEAT - 0.010 + puff * step(0.12, 0.0, over) - 0.045 * step(0.0, 0.10, over) - fall
    tones = np.stack([srgb(k) for k in ("3f5fae", "7f9be0", "a99be2", "5b78c8", "c9d6f7")])
    pick = ((i * 2 + j * 3) % 5).astype(int).ravel()
    c = tones[pick] * (0.90 + 0.14 * (1 - seam.ravel() ** 2))[:, None]
    c = blend(c, srgb("2b3f80"), 0.55 * step(0.93, 0.99, seam.ravel()))
    hem = over.ravel()
    c = blend(c, srgb("ffe09a"), step(drop - 0.055, drop - 0.045, hem))
    cloth(d, "decke", np.stack([x, y, z], -1), c, np.where((over < 0.06)[..., None], vec(0, 1, 0), np.stack([np.sign(s) * np.cos(way), 0.2 + 0 * s, np.sin(way)], -1)), 0.012)
    # Turned back at the head, with a lining of cream
    v, u = grid(9, 50)
    w = np.sin(np.pi * v)
    fold = np.stack([BX + (u * 2 - 1) * (half + 0.045), SEAT - 0.010 + 0.026 * w - 0.10 * step(0.965, 1.0, np.abs(u * 2 - 1)), z0 - 0.16 + 0.36 * v], -1)
    cloth(d, "leinen", fold, LINING * (0.94 + 0.08 * w[..., None]), (0, 1, 0), 0.008)
    for k in range(9):
        star_patch(d, (BX + (k - 4) * 0.265, SEAT + 0.012, z0 + 0.02), 0.042, [STAR, VIOLET, srgb("7f9be0")][k % 3], "filz", UP, 0.16)
    # Moon and stars sewn on
    moon(d, (BX + 0.02, SEAT, BZ + 0.36), 0.46, STAR, "filz", UP, 0.020, 0.5)
    for k in range(-2, 3):
        for l in range(6):
            q = (k * cell, z0 + (l + 0.5) * cell)
            if (k + l) % 2 == 0 and q[1] < z1 and np.hypot(q[0], q[1] - BZ - 0.36) > 0.55:
                star_patch(d, (BX + q[0], SEAT + 0.001, q[1]), 0.105, [srgb("ffe9b0"), CLOUD][(k + 2 * l) % 2], "filz", UP, 0.10, 0.2 * k)
    return d.done()


def pillows():
    for k, s in enumerate(SIDES):
        at = vec(BX + s * 0.57, SEAT + 0.075, BZ - 1.12)
        d = Ding(f"Bettkissen.{k}", at)
        lie = UP @ turned(0, -s * 0.07, 0)
        tint = [CLOUD, srgb("ffe6ee")][k]
        cushion(d, at, (0.98, 0.60, 0.24), tint, lie, "leinen", piping=[srgb("7f9be0"), VIOLET][k], seed=k * 2.0)
        top = at + vec(0, 0.112, 0)
        if k:
            heart_patch(d, top, 0.26, srgb("f58aa0"), "filz", lie, 0.10)
        else:
            moon(d, top - vec(0, 0.004, 0), 0.13, STAR, "filz", lie, 0.022, 0.5)
        for x, y in [(-0.30, 0.13), (0.30, 0.12), (-0.28, -0.14), (0.29, -0.13)]:
            star_patch(d, top + vec(x, y, -0.020) @ lie, 0.035, [STAR, srgb("7f9be0")][(x > 0) != (y > 0)], "filz", lie, 0.2)
        d.done()


def side_tables():
    d = Ding("Nachttische")
    for s, x in ((-1, -6.42), (1, -3.38)):
        at = vec(x, 0, 7.94)
        lathe(d, at, [(0.001, 0), (0.17, 0), (0.18, 0.03), (0.055, 0.09), (0.045, 0.30), (0.075, 0.36), (0.225, 0.40), (0.235, 0.44), (0.235, 0.59), (0.250, 0.60), (0.250, 0.640), (0.001, 0.640)], srgb("f3dcc0"), "holz", 34)
        lathe(d, at, [(0.238, 0.455), (0.242, 0.46), (0.242, 0.575), (0.238, 0.58)], [POWDER, VIOLET][s > 0], "anstrich", 34)
        pompom(d, at + vec(0, 0.52, 0.255), 0.022, GOLD, "lack")
        # A small moon on a stand gives light.
        foot = at + vec(s * -0.02, 0.64, -0.03)
        lathe(d, foot, [(0.001, 0), (0.075, 0), (0.078, 0.015), (0.030, 0.028), (0.020, 0.060), (0.045, 0.085), (0.001, 0.09)], HONEY, "holz", 20)
        d.put(egg_mesh(foot + vec(0, 0.20, 0), (0.125, 0.125, 0.125), 26, 16), mat("zauber"), srgb("ffe6b0"))
        for u, y, r in [(0.35, 0.25, 0.026), (-0.45, 0.17, 0.034), (0.1, 0.13, 0.020), (-0.1, 0.27, 0.018)]:
            way = unit(vec(np.sin(u), (y - 0.20) / 0.125, np.cos(u)))
            d.put(egg_mesh(foot + vec(0, 0.20, 0) + way * 0.121, (r, r, r * 0.4), 12, 7), mat("zauber"), srgb("ffd48a"))
        if s < 0:
            cup(d, at + vec(0.13, 0.64, 0.11), srgb("7f9be0"), 0.9, srgb("f7ead2"))
            d.put(egg_mesh(at + vec(-0.13, 0.652, 0.12), (0.045, 0.012, 0.030), 12, 7), mat("lack"), srgb("fff6e8"))
        else:
            pile_of_books(d, at + vec(0.03, 0.64, 0.14), 0.3, np.random.default_rng(5), 2, (0.20, 0.14))
    return d.done()


def wardrobe():
    """It stands with its back to the outer wall and looks into the room."""
    d = Ding("Kleiderschrank")
    x, z, w, l, h = 0.13, 10.3, 0.74, 2.06, 2.42
    body, door = srgb("f6ecd9"), srgb("8fa9e6")
    brick(d, (x + 0.02, h / 2 + 0.04, z), (w - 0.06, h - 0.10, l - 0.06), body, "anstrich", 0.03, fine=True)
    brick(d, (x, 0.13, z), (w, 0.10, l), body * 0.96, "anstrich", 0.025, fine=True)
    brick(d, (x, h - 0.03, z), (w + 0.03, 0.09, l + 0.05), body, "anstrich", 0.035, fine=True)
    front = x - w / 2 + 0.02
    for k in range(13):
        d.put(egg_mesh((front - 0.022, h + 0.015, z + (k - 6) * 0.165), (0.036, 0.060, 0.080), 14, 8), mat("anstrich"), [CLOUD, door][k % 2])
    for sx in SIDES:
        for sz in SIDES:
            lathe(d, (x + sx * 0.28, 0, z + sz * 0.92), [(0.001, 0), (0.035, 0), (0.060, 0.035), (0.055, 0.085)], HONEY, "holz", 16)
    for s in SIDES:
        c = vec(front - 0.012, 1.24, z + s * 0.485)
        brick(d, c, (0.05, 2.06, 0.925), door, "anstrich", 0.02, fine=True)
        for y, high in ((1.72, 0.94), (0.74, 0.86)):
            brick(d, (c[0] - 0.026, y, c[2]), (0.022, high, 0.72), door * 1.12, "anstrich", 0.010, fine=True)
        moon(d, (c[0] - 0.040, 1.80, c[2]), 0.21, STAR, "lack", WEST, 0.035, 0.5 if s > 0 else 2.6)
        star_patch(d, (c[0] - 0.040, 1.86, c[2] - s * 0.10 * 1.0), 0.055, srgb("fff2c2"), "lack", WEST, 0.3)
        for k, (dy, dz, r) in enumerate([(0.20, 0.20, 0.05), (-0.18, -0.18, 0.065), (0.02, 0.06, 0.04)]):
            star_patch(d, (c[0] - 0.040, 0.74 + dy, c[2] + dz), r, [CLOUD, STAR][k % 2], "lack", WEST, 0.3, 0.4 * k)
        lathe(d, (c[0] - 0.03, 1.22, z + s * 0.085), [(0.001, 0), (0.026, 0), (0.024, 0.010), (0.011, 0.018), (0.010, 0.035), (0.026, 0.048), (0.030, 0.062), (0.001, 0.078)], GOLD, "lack", 16, np.array([(0, 0, 1), (-1, 0, 0), (0, -1, 0)], F32))
    # A striped scarf is caught in the door.
    v, u = grid(26, 9)
    p = np.stack([front - 0.060 - 0.012 * np.sin(v * 7), 0.98 - 0.66 * v, z + 0.01 + (u - 0.5) * (0.07 + 0.10 * v) + 0.03 * np.sin(v * 4)], -1)
    stripe = (np.floor(v * 11) % 2).ravel()
    cloth(d, "strick", p, blend(np.repeat(srgb("ff8e74")[None], u.size, 0), LINING, stripe), (-1, 0, 0), 0.012)
    # A suitcase and a round box on top
    y = h + 0.015
    brick(d, (x + 0.04, y + 0.17, z - 0.40), (0.46, 0.34, 0.86), srgb("c97a55"), "filz", 0.05, fine=True)
    for dz in (-0.66, -0.14):
        brick(d, (x + 0.04, y + 0.17, z + dz), (0.475, 0.355, 0.06), srgb("8a4b38"), "filz", 0.012)
    d.put(tube(spline([(x - 0.20, y + 0.20, z - 0.52), (x - 0.27, y + 0.22, z - 0.47), (x - 0.27, y + 0.22, z - 0.33), (x - 0.20, y + 0.20, z - 0.28)], 12), 0.016, 8), mat("filz"), srgb("8a4b38"))
    star_patch(d, (x - 0.196, y + 0.10, z - 0.05 - 0.24), 0.06, STAR, "filz", WEST, 0.2)
    lathe(d, (x + 0.03, y, z + 0.52), [(0.001, 0), (0.25, 0), (0.25, 0.24), (0.001, 0.24)], VIOLET, "papier", 34)
    lathe(d, (x + 0.03, y + 0.24, z + 0.52), [(0.262, -0.05), (0.265, 0.0), (0.258, 0.035), (0.001, 0.042)], LINING, "papier", 34)
    for k in range(4):
        g = k * np.pi / 2 + 0.6
        d.put(egg_mesh((x + 0.03 + 0.07 * np.cos(g), y + 0.30, z + 0.52 + 0.07 * np.sin(g)), (0.075, 0.028, 0.045), 12, 7, ) if k % 2 == 0 else egg_mesh((x + 0.03 + 0.07 * np.cos(g), y + 0.30, z + 0.52 + 0.07 * np.sin(g)), (0.045, 0.028, 0.075), 12, 7), mat("samt"), ROSE)
    return d.done()


def dressing_table():
    rng = np.random.default_rng(73)
    d = Ding("Frisiertisch")
    x, z, w, l, h = -7.2, 11.85, 0.60, 1.30, 0.84
    paint = srgb("f6ecd9")
    brick(d, (x, h - 0.025, z), (w, 0.05, l), HONEY, "quer", 0.022, fine=True)
    brick(d, (x - 0.02, h - 0.135, z), (w - 0.08, 0.17, l - 0.10), paint, "anstrich", 0.02, fine=True)
    for k, s in enumerate(SIDES):
        brick(d, (x + 0.245, h - 0.135, z + s * 0.295), (0.03, 0.135, 0.55), [POWDER, VIOLET][k], "anstrich", 0.012)
        pompom(d, (x + 0.272, h - 0.135, z + s * 0.295), 0.020, GOLD, "lack")
        for sx in SIDES:
            leg = spline([(x + sx * 0.21, h - 0.20, z + s * 0.55), (x + sx * 0.25, 0.45, z + s * 0.60), (x + sx * 0.20, 0.16, z + s * 0.56), (x + sx * 0.24, 0.0, z + s * 0.59)], 16)
            d.put(tube(leg, np.linspace(0.040, 0.022, 16), 10), mat("anstrich"), paint)
    # Bottles, a jewel box, a brush and flowers
    for dx, dz, tint, s in [(-0.12, -0.52, "a99be2", 1.0), (0.02, -0.44, "ff9fb4", 0.8), (-0.10, -0.35, "8fd3c4", 0.7)]:
        q = vec(x + dx, h, z + dz)
        lathe(d, q, [(0.001, 0), (0.040 * s, 0), (0.062 * s, 0.05 * s), (0.048 * s, 0.11 * s), (0.016 * s, 0.135 * s), (0.016 * s, 0.16 * s)], srgb(tint), "glasur", 20)
        pompom(d, q + vec(0, 0.185 * s, 0), 0.030 * s, GOLD, "lack")
    c = vec(x + 0.02, h, z + 0.06)
    brick(d, c + vec(0, 0.055, 0), (0.20, 0.11, 0.28), srgb("5b78c8"), "lack", 0.02, fine=True)
    brick(d, c + vec(-0.075, 0.175, 0), (0.05, 0.16, 0.28), srgb("5b78c8"), "lack", 0.02, fine=True)
    for k in range(12):
        pompom(d, c + vec(-0.02 + 0.055 * (k % 3), 0.115, -0.10 + 0.066 * (k // 3)), 0.020, [GOLD, CLOUD, ROSE, srgb("8fd3c4")][k % 4], "lack")
    q = vec(x - 0.10, h, z + 0.44)
    lathe(d, q, [(0.001, 0), (0.050, 0), (0.075, 0.06), (0.050, 0.14), (0.034, 0.18), (0.046, 0.21), (0.038, 0.21)], CLOUD, "glasur", 24)
    bunch(d, q + vec(0, 0.17, 0), 11, rng, 0.21, 0.056, [srgb("8fa9e6"), srgb("fff4e4"), srgb("b99cf5"), srgb("ffd05e")])
    d.put(egg_mesh((x + 0.16, h + 0.018, z + 0.33), (0.036, 0.018, 0.055), 14, 8), mat("holz"), HONEY)
    d.put(tube(np.array([(x + 0.16, h + 0.016, z + 0.37), (x + 0.15, h + 0.014, z + 0.50)], F32), 0.012, 8), mat("holz"), HONEY)
    # The stool fits below it.
    lathe(d, (x + 0.10, 0.36, z), [(0.001, 0), (0.17, 0), (0.18, 0.02), (0.17, 0.045), (0.001, 0.045)], HONEY, "holz", 28)
    lathe(d, (x + 0.10, 0.40, z), [(0.001, 0), (0.16, 0.002), (0.19, 0.040), (0.15, 0.085), (0.001, 0.095)], srgb("7f9be0"), "samt", 28)
    for k in range(3):
        a = k * 2.09 + 0.4
        d.put(tube(np.array([(x + 0.10 + 0.10 * np.cos(a), 0.37, z + 0.10 * np.sin(a)), (x + 0.10 + 0.17 * np.cos(a), 0, z + 0.17 * np.sin(a))], F32), 0.020, 9), mat("holz"), HONEY)
    d.done()
    d = Ding("Spiegel")
    at = vec(EX + 0.10, 1.78, z)
    a = np.linspace(0, 2 * np.pi, 61)
    v, u = grid(10, 49)
    p = np.stack([np.full(u.shape, at[0] + 0.012), at[1] + 0.45 * v * np.sin(u * 2 * np.pi), at[2] + 0.45 * v * np.cos(u * 2 * np.pi)], -1)
    gleam = 0.5 + 0.5 * np.sin((p[..., 1] - p[..., 2]) * 5.5 + 0.6)
    cloth(d, "himmel", p, blend(np.repeat(srgb("a9c6ee")[None], u.size, 0), srgb("eaf4ff"), gleam.ravel() ** 3) * 0.86, (1, 0, 0), 0)
    d.put(tube(np.stack([np.full(61, at[0] + 0.02), at[1] + 0.47 * np.sin(a), at[2] + 0.47 * np.cos(a)], 1).astype(F32), 0.036, 12), mat("lack"), GOLD)
    for k in range(9):
        g = k * 2 * np.pi / 9 + np.pi / 2
        star_patch(d, at + vec(0.045, 0.505 * np.sin(g), 0.505 * np.cos(g)), 0.070 if k else 0.12, STAR, "lack", EAST, 0.35, -g + np.pi / 2)
    return d.done()


def armchair():
    """A round one in mustard yellow that looks to the bed"""
    d = Ding("Sessel")
    c = vec(-0.35, 0, 12.35)
    yaw = -2.35  # its front points to the north-west
    turn = turned(0, yaw, 0)
    cloth_ = srgb("f3b84c")
    local = lambda p: (p - c) @ turn.T

    def field(p):
        q = local(p)
        r = np.hypot(q[:, 0], q[:, 2])
        seat = np.maximum(r - 0.43, np.abs(q[:, 1] - 0.29) - 0.13)
        g = np.arctan2(q[:, 0], q[:, 2])
        rise = 0.60 + 0.32 * step(1.0, 2.6, np.abs(g))
        ring_ = np.maximum(np.abs(r - 0.43) - 0.085, np.maximum(0.17 - q[:, 1], q[:, 1] - rise))
        open_ = 0.95 - np.abs(g)
        return join(seat, np.maximum(ring_, open_ * 0.4), 0.05) - 0.02

    d.sculpt(field, (c + vec(-0.62, 0.08, -0.62), c + vec(0.62, 1.02, 0.62)), 0.030, 9000, mat("samt"), lambda v, n: blend(np.repeat(cloth_[None], len(v), 0), srgb("c47c2c"), 0.5 * step(0.4, 0.05, v[:, 1])), reach=0.08)
    for k in range(4):
        g = k * np.pi / 2 + 0.78
        lathe(d, c + vec(0.30 * np.cos(g), 0, 0.30 * np.sin(g)), [(0.001, 0), (0.024, 0), (0.040, 0.05), (0.034, 0.16)], HONEY, "holz", 14)
    lathe(d, c + vec(0, 0.42, 0) + vec(0, 0, 0.05) @ turn, [(0.001, 0), (0.30, 0.0), (0.345, 0.05), (0.30, 0.10), (0.001, 0.125)], cloth_ * 1.06, "samt", 34)
    lean = turned(-0.42, 0, 0) @ turn
    q = c + vec(0.02, 0.70, -0.20) @ turn
    cushion(d, q, (0.42, 0.40, 0.17), srgb("5b78c8"), lean, "strick", piping=LINING)
    star_patch(d, q + vec(0, 0, 0.083) @ lean, 0.115, STAR, "filz", lean, 0.16)
    picture_book(d, c + vec(-0.06, 0.548, 0.12) @ turn, yaw + 0.3)
    return d.done()


def basket():
    rng = np.random.default_rng(74)
    d = Ding("Waeschekorb")
    at = vec(-7.24, 0, 10.35)
    woven(d, at, 0.235, 0.66, srgb("e2b985"), rows=15, posts=22)
    for k, (dx, dz, tint) in enumerate([(-0.07, 0.04, "8fa9e6"), (0.08, 0.07, "fff3df"), (0.02, -0.09, "ff9fb4"), (0.0, 0.05, "a99be2")]):
        p = at + vec(dx, 0.68 + 0.035 * k, dz)
        f = lambda q: egg(q, p, (0.15, 0.085, 0.13)) + 0.012 * np.sin(q[:, 0] * 38 + k) * np.sin(q[:, 2] * 31)
        d.sculpt(f, (p - vec(0.19, 0.12, 0.17), p + vec(0.19, 0.12, 0.17)), 0.020, 900, mat("strick"), srgb(tint), strength=0.4)
    # A sock hangs over the rim.
    d.put(tube(spline([at + vec(0.12, 0.74, 0.14), at + vec(0.20, 0.72, 0.20), at + vec(0.215, 0.56, 0.215), at + vec(0.25, 0.49, 0.245)], 14), np.concatenate([np.full(9, 0.036), np.linspace(0.036, 0.024, 5)]), 9), mat("strick"), srgb("ffd36b"))
    heart_patch(d, at + vec(0.16, 0.36, 0.17), 0.17, ROSE, "filz", look_to((0.7, 0, 0.75)), 0.12)
    return d.done()


def curtain():
    """Daylight falls through the starry curtain in front of the only window."""
    d = Ding("Sternenvorhang")
    x, z, wide, y0, y1 = END - 0.10, 12.2, 1.42, 3.42, 0.30
    v, u = grid(40, 90)
    fold = folds(u, v, 9, 3.0, 0.9)
    p = np.stack([x - 0.10 - 0.045 * fold * (0.4 + 0.6 * v), y0 + (y1 - y0) * v, z + (u - 0.5) * wide], -1)
    light = np.exp(-(((u - 0.5) / 0.36) ** 4)) * step(0.02, 0.18, v) * step(0.80, 0.62, v)
    c = blend(np.repeat(srgb("6f8fdc")[None], u.size, 0), srgb("dfe9ff"), 0.62 * light.ravel())
    s = 0.155
    a, b = (u * wide / s), (v * (y0 - y1) / s)
    row = np.floor(b)
    a = a + 0.5 * (row % 2)
    da, db = (a % 1) - 0.5, (b % 1) - 0.5
    spot = np.hypot(da, db) - 0.24 * star_reach(np.arctan2(da, -db))
    c = blend(c, srgb("ffe08c"), step(0.03, -0.03, spot).ravel() * ((np.floor(a) + row) % 2 == 0).ravel())
    c = blend(c, srgb("ffd36b"), step(0.965, 0.975, v.ravel()))
    cloth(d, "gardine", p, shaded(c.reshape(*u.shape, 3), fold, 0.74), (-1, 0, 0), 0.008, 0.6 * v)
    d.put(tube(np.linspace((x - 0.10, y0 + 0.03, z - wide / 2 - 0.12), (x - 0.10, y0 + 0.03, z + wide / 2 + 0.05), 14).astype(F32), 0.028, 12), mat("holz"), HONEY)
    star_patch(d, (x - 0.12, y0 + 0.03, z - wide / 2 - 0.15), 0.10, STAR, "lack", WEST, 0.4)
    return d.done()


def star_lamp():
    """A paper star with many points hangs in the middle."""
    top = vec(-2.45, 5.0, 10.9)
    d = Ding("Sternenlampe", top)
    c = top - vec(0, 1.42, 0)
    d.put(tube(np.array([top, c], F32), 0.007, 6), mat("filz"), LINING)
    d.put(egg_mesh(c, (0.13, 0.13, 0.13), 16, 10), mat("zauber"), srgb("ffe6a8"))
    n = 26
    k = np.arange(n) + 0.5
    up = 1 - 2 * k / n
    a = k * np.pi * (1 + 5**0.5)
    for i, way in enumerate(np.stack([np.sqrt(1 - up**2) * np.cos(a), up, np.sqrt(1 - up**2) * np.sin(a)], 1).astype(F32)):
        long = 0.40 if i % 2 else 0.30
        side_ = unit(np.cross(way, vec(0.3, 0.8, 0.5)))
        other = np.cross(way, side_)
        g = np.arange(5) * 2 * np.pi / 5
        ring_ = c + way * 0.085 + 0.082 * (np.cos(g)[:, None] * side_ + np.sin(g)[:, None] * other)
        tip = c + way * long
        for j in range(5):
            tri = np.array([ring_[j], ring_[(j + 1) % 5], tip], F32)
            nn = unit(np.cross(tri[1] - tri[0], tri[2] - tri[0]))
            order = np.array([(0, 1, 2)]) if nn @ way > 0 or nn @ (tri.mean(0) - c) > 0 else np.array([(0, 2, 1)])
            nn = nn if nn @ (tri.mean(0) - c) > 0 else -nn
            d.put((tri, order, np.repeat(nn[None], 3, 0).astype(F32)), mat("zauber"), np.array([srgb("fff0c8"), srgb("fff0c8"), srgb("ffcf6b")]))
    return d.done()


def all_pieces():
    floor()
    # Walls let the light through, so what hangs on them must not draw scratches of
    # shadow on the bed and the floor.
    raum.TRAIT[0] = " außen"
    night_sky()
    raum.TRAIT[0] = ""
    bed()
    slippers()
    side_tables()
    wardrobe()
    dressing_table()
    armchair()
    basket()
    curtain()
    star_lamp()
    raum.TRAIT[0] = " außen"
    cover()
    raum.TRAIT[0] = ""
