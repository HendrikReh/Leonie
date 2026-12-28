"""Living room: sofa, rug, coffee table, the picture on the wall, books and toys."""

from bausteine import *

PLAN, _ = plan()
WX, EX, FRONT = PLAN["WEST"], PLAN["EAST"], PLAN["FRONT"]
UP = np.array([(1, 0, 0), (0, 0, -1), (0, 1, 0)], F32)  # lies on the floor, readable from +z
SX, SZ, SEAT = -8.37, 0.62, PLAN["SEAT"]


def lying(yaw):
    return UP @ turned(0, yaw, 0)


def rug():
    """Folk-art rug in berry red with a ring of flowers and butterflies"""
    d = Ding("Teppich")
    cx, cz, w, l = -11.0, 0.35, 4.62, 4.26
    n, m = 236, 218
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(-1, 1, m), indexing="ij")
    x, z = u.ravel() * w / 2, v.ravel() * l / 2
    edge = np.minimum(w / 2 - np.abs(x), l / 2 - np.abs(z))
    r, a = np.hypot(x, z), np.arctan2(z, x)
    c = np.repeat(srgb("b02a48")[None], len(x), 0)
    c *= (1 + 0.05 * np.sin(x * 60) * np.sin(z * 60))[:, None]
    lay = lambda tone, k: blend(c, srgb(tone), np.clip(k, 0, 1))
    soft = 0.012
    band = lambda lo, hi, q: step(lo - soft, lo + soft, q) * step(hi + soft, hi - soft, q)

    def blob(px, pz, rx, rz, turn=0.0):
        ex, ez = x - px, z - pz
        ax, az = ex * np.cos(turn) + ez * np.sin(turn), ez * np.cos(turn) - ex * np.sin(turn)
        return step(1.0 + 0.10, 1.0 - 0.10, np.hypot(ax / rx, az / rz))

    # Border: cream with a wave of leaves and berries
    c = lay("ffeacb", band(0.06, 0.52, edge))
    c = lay("2f7f86", band(0.52, 0.58, edge))
    c = lay("ffc658", band(0.60, 0.625, edge))
    c = lay("7d1c3b", band(-1, 0.055, edge))
    along = np.where(l / 2 - np.abs(z) < w / 2 - np.abs(x), x, z)
    vine = 0.29 + 0.085 * np.sin(along * 2 * np.pi / 0.62)
    c = lay("3f8f77", band(-0.012, 0.012, edge - vine) * band(0.06, 0.52, edge))
    side_z = l / 2 - np.abs(z) < w / 2 - np.abs(x)
    for k in range(-8, 9):
        for s in SIDES:
            q = k * 0.31
            tone = ["e2506e", "ffb347", "4fb0a5"][k % 3]
            inn = 0.29 - 0.10 * np.cos(k * np.pi)
            if abs(q) < w / 2 - 0.45:
                p = blob(q, s * (l / 2 - inn), 0.062, 0.062)
                c = lay(tone, p)
                c = lay("fff3dc", blob(q, s * (l / 2 - inn), 0.022, 0.022))
            if abs(q) < l / 2 - 0.45:
                p = blob(s * (w / 2 - inn), q, 0.062, 0.062)
                c = lay(tone, p)
                c = lay("fff3dc", blob(s * (w / 2 - inn), q, 0.022, 0.022))
    for sx in SIDES:
        for sz in SIDES:
            q = (sx * (w / 2 - 0.29), sz * (l / 2 - 0.29))
            c = lay("ffeacb", blob(*q, 0.21, 0.21))
            for k in range(8):
                g = k * np.pi / 4
                c = lay("e2506e", blob(q[0] + 0.10 * np.cos(g), q[1] + 0.10 * np.sin(g), 0.062, 0.034, g))
            c = lay("ffc658", blob(*q, 0.045, 0.045))
    # A butterfly in every corner of the field
    for sx in SIDES:
        for sz in SIDES:
            q, g0 = (sx * 1.24, sz * 1.10), np.arctan2(sz, sx)
            for s in SIDES:
                for g, far, rx, rz, tone in [(0.95, 0.17, 0.17, 0.105, "ffb7c6"), (2.1, 0.13, 0.12, 0.078, "ffcb6b")]:
                    h = g0 + s * g
                    p = (q[0] + far * np.cos(h), q[1] + far * np.sin(h))
                    c = lay(tone, blob(*p, rx, rz, h))
                    c = lay("fff3dc", blob(p[0] + 0.02 * np.cos(h), p[1] + 0.02 * np.sin(h), rx * 0.45, rz * 0.42, h))
            c = lay("4a1f45", blob(*q, 0.15, 0.026, g0))
    # Ring of petals around the table
    ring = 1.42
    for k in range(20):
        g = k * 2 * np.pi / 20
        far = ring / max(abs(np.cos(g)) ** 1.6 + abs(np.sin(g)) ** 1.6, 1e-3) ** (1 / 1.6)
        far = min(far, 1.62)
        p = (far * np.cos(g) * 0.98, far * np.sin(g) * 0.98)
        if min(abs(abs(p[0]) - 1.24) + abs(abs(p[1]) - 1.10), 9) < 0.42:
            continue
        for j in range(5):
            h = g + j * 2 * np.pi / 5
            c = lay(["ffd9a0", "ff9fb0", "8fd0bf"][k % 3], blob(p[0] + 0.062 * np.cos(h), p[1] + 0.062 * np.sin(h), 0.052, 0.034, h))
        c = lay("fff3dc", blob(*p, 0.026, 0.026))
    far = np.hypot(x / 1.02, z / 1.30)
    petal = 0.86 + 0.06 * np.cos(16 * np.arctan2(z / 1.3, x / 1.02))
    c = lay("ffeacb", band(-0.03, 0.0, far - petal - 0.05))
    c = lay("8f1f3f", step(petal + 0.02, petal - 0.02, far))
    y = 0.012 + 0.026 * step(0.0, 0.045, edge) + 0.0025 * np.sin(x * 47) * np.sin(z * 47)
    p = np.stack([cx + x, y, cz + z], -1).reshape(n, m, 3)
    cloth(d, "flor", p, c, (0, 1, 0), 0)
    rng = np.random.default_rng(3)
    for s in SIDES:
        for k in range(52):
            q = cz - l / 2 + (k + 0.5) * l / 52
            a_ = vec(cx + s * (w / 2 - 0.01), 0.022, q)
            b_ = vec(cx + s * (w / 2 + rng.uniform(0.09, 0.12)), 0.010, q + rng.normal(0, 0.014))
            d.put(tube(spline([a_, (a_ + b_) / 2 + vec(0, 0.008, 0), b_], 5), np.array([0.011, 0.014, 0.013, 0.015, 0.018]), 6), mat("flor"), srgb("ffeacb"))
    return d.done()


def velvet(v, n):
    """Red that catches the light on every ridge"""
    c = np.repeat(srgb("cf2338")[None], len(v), 0)
    c = blend(c, srgb("ff5a5c"), 0.55 * np.clip(n[:, 1], 0, 1) ** 2)
    return blend(c, srgb("8d1230"), 0.55 * step(0.35, 0.0, v[:, 1]))


def sofa():
    d = Ding("Sofa")
    lo, hi = vec(-9.12, 0.04, -1.22), vec(-7.60, 1.62, 2.46)
    red = mat("samt")
    base = lambda p: box(p, (SX + 0.02, 0.24, SZ), (0.66, 0.125, 1.70), 0.07)

    def arm(p, s):
        q = (SX - 0.02, 0.47, SZ + s * 1.60)
        f = box(p, q, (0.65, 0.33, 0.165), 0.11)
        roll = np.hypot(p[:, 1] - 0.82, p[:, 2] - (SZ + s * 1.615))
        return join(f, np.maximum(roll - 0.175, np.abs(p[:, 0] - q[0]) - 0.66), 0.06)

    back = lambda p: box(p, (SX + 0.50, 0.76, SZ), (0.165, 0.58, 1.66), 0.12)
    body = lambda p: join(join(join(base(p), back(p), 0.08), arm(p, -1), 0.07), arm(p, 1), 0.07)
    d.sculpt(body, (lo, hi), 0.040, 15000, red, velvet, reach=0.16)
    # Two plump back cushions with buttons
    for s in SIDES:
        c = vec(SX + 0.265, 1.02, SZ + s * 0.725)
        tufts = [(dy, dz) for dy in (-0.13, 0.15) for dz in (-0.38, 0.0, 0.38)]

        def field(p):
            lean = p[:, 0] - c[0] - 0.13 * (p[:, 1] - c[1])
            q = np.stack([lean, p[:, 1] - c[1], p[:, 2] - c[2]], 1)
            f = box(q, (0, 0, 0), (0.155, 0.39, 0.70), 0.14)
            for dy, dz in tufts:
                f += 0.075 * np.exp(-((q[:, 1] - dy) ** 2 + (q[:, 2] - dz) ** 2) / 0.010) * (q[:, 0] < 0)
                f += 0.012 * np.exp(-np.abs(q[:, 1] - dy) / 0.016) * np.exp(-((q[:, 2] - dz) ** 2) / 0.12) * (q[:, 0] < 0)
            return f

        d.sculpt(field, (c - vec(0.30, 0.46, 0.78), c + vec(0.30, 0.46, 0.78)), 0.026, 8000, red, lambda v, n: velvet(v, n) * 1.06, reach=0.10)
        for dy, dz in tufts:
            pompom(d, c + vec(-0.092 + 0.13 * dy, dy, dz), 0.022, srgb("ffc658"), "lack")
    # Piping, fronts of the arms and turned feet
    for s in SIDES:
        q = vec(SX - 0.675, 0.815, SZ + s * 1.615)
        disc_ = look_to((-1, 0, 0))
        a = np.linspace(0, 2 * np.pi, 33)
        d.put(tube(np.stack([np.full(33, q[0] - 0.004), q[1] + 0.150 * np.sin(a), q[2] + 0.150 * np.cos(a)], 1).astype(F32), 0.012, 7), red, srgb("ff8a80"))
        star = np.stack([np.sin(a[:-1]), np.cos(a[:-1])], 1) * (0.070 + 0.022 * np.cos(6 * a[:-1]))[:, None]
        patch(d, q + vec(-0.004, 0, 0), star, 0.022, srgb("ffc658"), "filz", disc_)
        for x in (SX - 0.50, SX + 0.50):
            lathe(d, (x, 0, SZ + s * 1.52), [(0.001, 0), (0.028, 0), (0.032, 0.015), (0.045, 0.055), (0.034, 0.10), (0.055, 0.13), (0.055, 0.15)], HONEY, "holz", 16)
    line = np.array([(SX - 0.655, 0.345, SZ - 1.42), (SX - 0.655, 0.345, SZ + 1.42)], F32)
    d.put(tube(np.linspace(*line, 20).astype(F32), 0.014, 7), red, srgb("ff8a80"))
    # Fringed knitted blanket over the southern arm
    n, m = 58, 44
    u, v = np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, m), indexing="ij")
    s_ = u * 1.55
    zc = SZ + 1.615
    # Path over the arm: up the inner side, across the roll, down outside
    way = spline([(0, 0.665, -0.50), (0, 0.675, -0.30), (0, 0.80, -0.215), (0, 0.99, -0.10), (0, 1.015, 0.02), (0, 0.93, 0.175), (0, 0.72, 0.205), (0, 0.44, 0.21)], n)
    wide = -0.30 + 0.62 * v
    p = np.stack([SX - 0.16 + wide + 0.012 * np.sin(u * 9 + v * 4), way[:, 1][:, None] + 0.012 * np.sin(v * 17 + u * 3), zc + way[:, 2][:, None] + 0.008 * np.sin(v * 13)], -1)
    stripe = np.floor(u.ravel() * 13).astype(int)
    tones = np.stack([srgb(k) for k in ("fff0d6", "7cc7bd", "fff0d6", "ffc466", "f58aa0", "fff0d6", "6aa7d6")])
    c = tones[stripe % 7] * (0.90 + 0.12 * np.abs(np.sin(v.ravel() * 60)))[:, None]
    cloth(d, "strick", p, c, np.where(np.arange(n)[:, None, None] < 26, vec(0, 0.7, -0.7), vec(0, 0.7, 0.7)) * np.ones((n, m, 1)), 0.016)
    for k in range(22):
        q = p[-1, int(k * (m - 1) / 21)]
        d.put(tube(np.array([q, q + vec(0.004 * np.sin(k * 3), -0.10, 0.006)], F32), 0.007, 5), mat("strick"), tones[k % 7])
    d.done()
    for i, s in enumerate(SIDES):
        z = SZ + s * 0.725
        d = Ding(f"Sitz.{i}", (SX, 0.345, z))
        c = vec(SX - 0.095, 0.497, z)
        f = lambda p: box(p, c, (0.575, 0.150, 0.712), 0.105) - 0.018 * np.exp(-((p[:, 0] - c[0]) ** 2 + (p[:, 2] - c[2]) ** 2) / 0.12)
        d.sculpt(f, (c - vec(0.65, 0.21, 0.78), c + vec(0.65, 0.23, 0.78)), 0.030, 5200, red, lambda v, n: velvet(v, n) * 1.08, reach=0.08)
        for y in (0.375, 0.620):
            a = np.linspace(0, 2 * np.pi, 60)
            q = np.stack([np.sign(np.cos(a)) * np.abs(np.cos(a)) ** 0.22, np.sign(np.sin(a)) * np.abs(np.sin(a)) ** 0.22], 1)
            d.put(tube(np.stack([c[0] + q[:, 0] * 0.556, np.full(60, y), c[2] + q[:, 1] * 0.694], 1).astype(F32), 0.010, 6), red, srgb("ff8a80"))
        d.done()
    d = Ding("Kissen")
    lean = turned(0, 0, 0)
    tilt = lambda a, b: look_to((-np.cos(b), np.sin(b), np.sin(a) * 0.55))
    cushion(d, (SX + 0.03, 0.86, SZ - 1.14), (0.44, 0.44, 0.19), srgb("ffd36b"), turned(0, 0, 0.15) @ tilt(0.6, 0.42), "leinen", piping=srgb("fff0d6"))
    star_patch(d, vec(SX + 0.03, 0.86, SZ - 1.14) + vec(0, 0, 0.092) @ tilt(0.6, 0.42), 0.13, srgb("fff6e2"), "filz", turned(0, 0, 0.15) @ tilt(0.6, 0.42), 0.16)
    cushion(d, (SX - 0.02, 0.83, SZ - 0.78), (0.37, 0.37, 0.17), srgb("8fd0c4"), turned(0, 0, -0.2) @ tilt(0.15, 0.50), "strick", piping=srgb("fff0d6"))
    heart_patch(d, vec(SX - 0.02, 0.83, SZ - 0.78) + vec(0, 0, 0.082) @ tilt(0.15, 0.50), 0.19, ROSE, "filz", turned(0, 0, -0.2) @ tilt(0.15, 0.50), 0.14)
    heart = turned(0, 0, 0.18) @ tilt(-0.55, 0.40)
    q = vec(SX + 0.02, 0.87, SZ + 1.06)
    d.sculpt(lambda p: heart_field(p, q, 0.50, 0.15, heart), (q - 0.34, q + 0.34), 0.020, 3200, mat("plüsch"), srgb("ff9fb4"), reach=0.08)
    return d.done()


def coffee_table():
    d = Ding("Couchtisch")
    cx, cz, w, l, h = -11.14, 0.35, 1.52, 2.10, 0.51

    def slab(y, sx, sz, high, r):
        return lambda p: np.maximum(np.maximum(np.hypot(np.maximum(np.abs(p[:, 0] - cx) - sx + r, 0), np.maximum(np.abs(p[:, 2] - cz) - sz + r, 0)) - r, np.abs(p[:, 1] - y) - high), -9)

    outer, inner = slab(h - 0.035, w / 2, l / 2, 0.033, 0.30), slab(h, w / 2 - 0.17, l / 2 - 0.17, 0.2, 0.20)
    oak = lambda v, n: blend(np.repeat(HONEY[None], len(v), 0), OAK, flecks(v * vec(1, 1, 0.3), 5, 2))
    d.sculpt(lambda p: cut(outer(p), inner(p), 0.018), (vec(cx - 0.82, h - 0.10, cz - 1.11), vec(cx + 0.82, h + 0.03, cz + 1.11)), 0.021, 7000, mat("holz"), oak, reach=0.05)
    low = slab(0.17, w / 2 - 0.13, l / 2 - 0.13, 0.022, 0.20)
    d.sculpt(low, (vec(cx - 0.70, 0.11, cz - 1.0), vec(cx + 0.70, 0.23, cz + 1.0)), 0.026, 2600, mat("holz"), oak, reach=0.05)
    brick(d, (cx, h - 0.022, cz), (w - 0.31, 0.012, l - 0.31), srgb("ffffff"), "glas", 0.004)
    for sx in SIDES:
        for sz in SIDES:
            q = vec(cx + sx * (w / 2 - 0.17), 0, cz + sz * (l / 2 - 0.17))
            lathe(d, q, [(0.001, 0), (0.030, 0), (0.036, 0.02), (0.030, 0.06), (0.046, 0.16), (0.050, 0.30), (0.042, 0.42), (0.055, 0.46)], HONEY, "holz", 16)
    rng = np.random.default_rng(12)
    pile_of_books(d, (cx - 0.28, 0.193, cz - 0.50), 0.4, rng, 4, (0.34, 0.26))
    pile_of_books(d, (cx + 0.30, 0.193, cz + 0.52), -0.3, rng, 3, (0.32, 0.25))
    woven(d, (cx + 0.18, 0.192, cz - 0.42), 0.20, 0.14, srgb("d9a566"), rows=6, posts=16)
    for k in range(5):
        a = k * 2.4
        q = vec(cx + 0.18 + 0.09 * np.cos(a), 0.31, cz - 0.42 + 0.09 * np.sin(a))
        yarn(d, q, 0.075, PAINTS[k])
    # The northern half is laid for tea, the rest stays free for toys.
    y = h - 0.002
    lathe(d, (cx - 0.36, y, cz - 0.70), [(0.001, 0), (0.19, 0), (0.205, 0.012), (0.20, 0.016), (0.001, 0.012)], srgb("8fd0c4"), "glasur", 30)
    teapot(d, vec(cx - 0.36, y + 0.012, cz - 0.70))
    for q, tint, g in [((cx + 0.02, y, cz - 0.86), srgb("ff9fb4"), 0.8), ((cx - 0.02, y, cz - 0.52), srgb("ffd36b"), -0.4)]:
        lathe(d, q, [(0.001, 0), (0.075, 0.002), (0.090, 0.012), (0.082, 0.014), (0.001, 0.007)], srgb("fff6e8"), "glasur", 24)
        cup(d, vec(*q) + vec(0, 0.010, 0), tint, 0.95, handle=g)
    plate_of_biscuits(d, (cx + 0.42, y, cz - 0.72), rng)
    picture_book(d, vec(cx + 0.38, y, cz - 0.20), 0.25)
    for k in range(6):
        a = 0.6 + 0.35 * np.sin(k * 2.3)
        q = vec(cx - 0.42 + 0.055 * k, y + 0.012, cz - 0.24 + 0.05 * np.sin(k * 1.9))
        crayon(d, q, a, PAINTS[k])
    return d.done()


def yarn(d, at, r, tint):
    pompom(d, at, r * 0.94, tint * 0.8, "strick")
    a = np.linspace(0, 2 * np.pi, 22)
    for k in range(9):
        turn = turned(k * 0.9, k * 1.7, k * 0.6)
        p = np.stack([np.cos(a), 0.30 * np.sin(k * 1.3) + 0 * a, np.sin(a)], 1)
        p = p / np.linalg.norm(p, axis=1)[:, None] * r
        d.put(tube((p @ turn + vec(*at)).astype(F32), r * 0.10, 5), mat("strick"), tint)


def teapot(d, at):
    tint = srgb("fff1dc")
    lathe(d, at, [(0.001, 0), (0.065, 0), (0.075, 0.010), (0.120, 0.060), (0.130, 0.100), (0.110, 0.150), (0.068, 0.180), (0.060, 0.186), (0.001, 0.186)], tint, "glasur", 30)
    lathe(d, at + vec(0, 0.184, 0), [(0.066, 0), (0.060, 0.014), (0.030, 0.030), (0.010, 0.036), (0.020, 0.050), (0.016, 0.066), (0.001, 0.070)], srgb("ff8fa6"), "glasur", 24)
    d.put(tube(spline([at + vec(0.10, 0.07, 0), at + vec(0.17, 0.10, 0), at + vec(0.19, 0.16, 0), at + vec(0.235, 0.185, 0)], 12), np.linspace(0.030, 0.014, 12), 10), mat("glasur"), tint)
    a = np.linspace(-1.35, 1.35, 14)
    d.put(tube((at + np.stack([-0.10 - 0.085 * np.cos(a), 0.105 + 0.065 * np.sin(a), 0 * a], 1)).astype(F32), 0.012, 8), mat("glasur"), srgb("ff8fa6"))
    for k in range(12):
        g = k * np.pi / 6
        q = at + vec(0.1295 * np.cos(g), 0.098, 0.1295 * np.sin(g))
        pompom(d, q, 0.013, [ROSE, srgb("ffc658"), srgb("6fbfb4")][k % 3], "glasur")


def plate_of_biscuits(d, at, rng):
    at = vec(*at)
    lathe(d, at, [(0.001, 0), (0.08, 0), (0.10, 0.012), (0.155, 0.026), (0.150, 0.031), (0.09, 0.018), (0.001, 0.012)], srgb("a9d8f2"), "glasur", 30)
    for k in range(8):
        a, far = k * 2.4, 0.085 * np.sqrt((k % 5) / 4)
        q = at + vec(far * np.cos(a), 0.022 + 0.018 * (k // 4), far * np.sin(a))
        turn = turned(0.10 * np.sin(k), 0, 0.1 * np.cos(k)) @ lying(k * 1.3)
        [star_patch, heart_patch][k % 2](d, q, 0.050 if k % 2 == 0 else 0.085, srgb("e2a45c"), "filz", turn, 0.22)
        for j in range(3):
            pompom(d, q + vec(0.018 * np.cos(j * 2.1 + k), 0.016, 0.018 * np.sin(j * 2.1 + k)), 0.0065, [ROSE, srgb("fff0d6"), srgb("6fbfb4")][j], "glasur")


def picture_book(d, at, yaw):
    """An open book with a castle"""
    turn = turned(0, yaw, 0)
    v, u = grid(9, 25)
    for s in SIDES:
        x = s * 0.27 * u
        y = 0.012 + 0.030 * np.sin(np.pi * np.clip(u * 1.1, 0, 1)) * (1 - 0.45 * u)
        p = np.stack([x, y, (v - 0.5) * 0.36], -1)
        q = np.stack([u.ravel(), v.ravel()], 1)
        c = np.repeat(srgb("fff8e6")[None], len(q), 0)
        frame = (q[:, 0] > 0.14) & (q[:, 0] < 0.92) & (q[:, 1] > 0.10) & (q[:, 1] < (0.90 if s < 0 else 0.62))
        sky = np.where(q[:, 1:2] > (0.62 if s < 0 else 0.45), srgb("8fce7d"), srgb("a5dcf5"))
        c = np.where(frame[:, None], sky, c)
        if s < 0:
            castle = (np.abs(q[:, 0] - 0.55) < 0.20) & (q[:, 1] > 0.34) & (q[:, 1] < 0.72)
            c = np.where(castle[:, None], srgb("f58ab0"), c)
        else:
            c = np.where(((np.abs((q[:, 1] * 24) % 2 - 1) < 0.34) & (q[:, 1] > 0.68) & (q[:, 1] < 0.92) & (q[:, 0] > 0.16) & (q[:, 0] < 0.86))[:, None], srgb("b9a68f"), c)
        cloth(d, "papier", (p.reshape(-1, 3) @ turn + at).reshape(p.shape), c, (0, 1, 0), 0.010)
        brick(d, at + vec(s * 0.138, 0.004, 0) @ turn, (0.285, 0.008, 0.375), srgb("e2566f"), "filz", 0.003, turn)


def crayon(d, at, a, tint):
    way = vec(np.cos(a), 0, np.sin(a))
    d.put(tube((at + np.linspace(-0.05, 0.05, 4)[:, None] * way).astype(F32), 0.0095, 8), mat("papier"), tint)
    d.put(tube((at + np.array([0.05, 0.052, 0.075])[:, None] * way).astype(F32), np.array([0.0075, 0.0075, 0.002]), 8), mat("filz"), tint * 0.8)


def television():
    """A low cupboard and a screen that shows a film for children"""
    d = Ding("Lowboard")
    x, z0, l = WX + 0.47, 0.0, 3.34
    brick(d, (x, 0.44, z0), (0.74, 0.58, l), OAK, "quer", 0.035, fine=True)
    brick(d, (x, 0.755, z0), (0.80, 0.055, l + 0.06), HONEY, "quer", 0.025, fine=True)
    for k in range(4):
        q = z0 + (k - 1.5) * 0.82
        tone = [srgb("fff1dc"), srgb("a9d5c4"), srgb("ffd9a0"), srgb("f6a9b2")][k]
        brick(d, (x + 0.375, 0.44, q), (0.035, 0.48, 0.76), tone, "anstrich", 0.016, fine=True)
        brick(d, (x + 0.385, 0.44, q), (0.035, 0.36, 0.62), tone * 1.06, "anstrich", 0.016)
        heart_patch(d, (x + 0.402, 0.46, q), 0.20, [ROSE, TEAL, CORAL, srgb("fff1dc")][k], "filz", EAST, 0.16)
    for s in SIDES:
        for sz in SIDES:
            lathe(d, (x + s * 0.28, 0, z0 + sz * 1.5), [(0.001, 0), (0.024, 0), (0.045, 0.16)], HONEY, "holz", 14)
    # Things around the screen
    rng = np.random.default_rng(5)
    pot(d, (x + 0.06, 0.782, z0 - 1.52), 0.085, 0.14, srgb("ffc658"), band=MILK)
    bushel(d, (x + 0.06, 0.95, z0 - 1.52), (0.15, 0.13, 0.13), 90, rng, 0.085)
    lathe(d, (x + 0.12, 0.782, z0 + 1.55), [(0.001, 0), (0.07, 0), (0.07, 0.012), (0.05, 0.02), (0.03, 0.03)], srgb("fff1dc"), "glasur", 20)
    d.put(egg_mesh((x + 0.12, 0.89, z0 + 1.55), (0.085, 0.10, 0.085), 20, 12), mat("zauber"), srgb("ffd9a0"))
    d.done()
    d = Ding("Fernseher")
    c = vec(WX + 0.42, 1.66, z0)
    w, h = 2.72, 1.53
    f = lambda p: cut(box(p, c, (0.045, h / 2 + 0.055, w / 2 + 0.055), 0.04), box(p, c + vec(0.06, 0, 0), (0.045, h / 2, w / 2), 0.03), 0.01)
    d.sculpt(f, (c - vec(0.10, h / 2 + 0.12, w / 2 + 0.12), c + vec(0.10, h / 2 + 0.12, w / 2 + 0.12)), 0.022, 3600, mat("lack"), srgb("4b3a55"), reach=0.03, strength=0.3)
    brick(d, c + vec(-0.06, 0, 0), (0.06, h * 0.7, w * 0.7), srgb("5b4866"), "anstrich", 0.02)
    for s in SIDES:
        d.put(tube(spline([c + vec(0, -h / 2, s * 0.85), c + vec(0.02, -h / 2 - 0.06, s * 0.90), c + vec(0.16, -h / 2 - 0.105, s * 0.98)], 7), 0.020, 8), mat("lack"), srgb("4b3a55"))
        d.put(tube(spline([c + vec(0, -h / 2, s * 0.85), c + vec(-0.02, -h / 2 - 0.06, s * 0.90), c + vec(-0.14, -h / 2 - 0.105, s * 0.98)], 7), 0.020, 8), mat("lack"), srgb("4b3a55"))
    # Sky and hills of the film. z runs against the reading direction.
    fx = c[0] + 0.018
    v, u = grid(34, 60)
    yy, zz = (v - 0.5) * h, (0.5 - u) * w
    c_ = blend(np.repeat(srgb("ffd9b8")[None], u.size, 0), srgb("6cb9ee"), step(0.25, 1.0, v.ravel()))
    cloth(d, "himmel", np.stack([np.full(u.shape, fx), c[1] + yy, c[2] + zz], -1), c_, (1, 0, 0), 0)
    k = np.linspace(-0.5, 0.5, 70)
    for j, (base, rise, freq, tone) in enumerate([(-0.02, 0.10, 5.0, "86c9a8"), (-0.16, 0.09, 7.0, "6dbb74"), (-0.34, 0.06, 4.0, "a4d45f")]):
        top = h * (base + rise * np.sin(k * freq + j * 2.0))
        p = np.stack([np.full((2, 70), fx + 0.004 + 0.007 * j), c[1] + np.stack([np.full(70, -h / 2), top]), np.tile(c[2] - k * w, (2, 1))], -1)
        lit = np.concatenate([np.repeat(srgb(tone)[None] * 0.80, 70, 0), np.repeat(srgb(tone)[None], 70, 0)])
        cloth(d, "himmel", p, lit, (1, 0, 0), 0)
    lift = lambda k_: h * (-0.16 + 0.09 * np.sin(k_ * 7.0 + 2.0))
    # A gingerbread house and trees on the hills
    film = lambda pts, tone, depth: patch(d, (fx + depth, c[1], c[2]), np.asarray(pts, F32), 0.001, tone, "himmel", EAST)
    hx, hy = 0.52, lift(0.52 / w) - 0.02
    film([(hx - 0.17, hy), (hx + 0.17, hy), (hx + 0.17, hy + 0.22), (hx - 0.17, hy + 0.22)], srgb("ffe6bf"), 0.013)
    film([(hx - 0.23, hy + 0.20), (hx + 0.23, hy + 0.20), (hx, hy + 0.42)], srgb("e2566f"), 0.014)
    film(ellipse(hx, hy + 0.08, 0.055, 0.09), srgb("9a5a44"), 0.0145)
    film(heart_line(hx, hy + 0.27, 0.10), srgb("fff1dc"), 0.0155)
    for tx, s, tone in [(-0.95, 1.0, "4ea06a"), (-0.62, 0.75, "5fb573"), (1.02, 0.95, "4ea06a")]:
        ty = lift(tx / w)
        film([(tx - 0.025 * s, ty - 0.03), (tx + 0.025 * s, ty - 0.03), (tx + 0.018 * s, ty + 0.18 * s), (tx - 0.018 * s, ty + 0.18 * s)], srgb("9a5a44"), 0.012)
        for ox, oy, r in [(0, 0.34, 0.15), (-0.10, 0.25, 0.11), (0.10, 0.25, 0.11)]:
            film(ellipse(tx + ox * s, ty + oy * s, r * s, r * s * 0.92), srgb(tone) * (1.0 + oy), 0.0125 + oy * 0.002)
    for k_ in range(22):
        q = (-1.24 + k_ * 0.118, -h / 2 + 0.05 + 0.13 * abs(np.sin(k_ * 2.7)))
        for j in range(5):
            g = j * 2 * np.pi / 5
            film(ellipse(q[0] + 0.020 * np.cos(g), q[1] + 0.020 * np.sin(g), 0.014, 0.014, 8), PAINTS[k_ % 5], 0.024)
        film(ellipse(*q, 0.011, 0.011, 8), srgb("fff0a8"), 0.0255)
    d.done()

    def actor(name, at, draw, level=0.0):
        """A figure of the film, moved by the game"""
        pivot = vec(fx + level, c[1] + at[1], c[2] - at[0])
        e = Ding(f"Film.{name}", pivot)
        draw(lambda pts, tone, depth=0.0: patch(e, pivot + vec(depth, 0, 0), np.asarray(pts, F32), 0.001, tone, "himmel", EAST))
        e.done()

    def sun(put):
        for k in range(12):
            a = k * np.pi / 6
            put([(0.15 * np.cos(a - 0.13), 0.15 * np.sin(a - 0.13)), (0.15 * np.cos(a + 0.13), 0.15 * np.sin(a + 0.13)), (0.225 * np.cos(a), 0.225 * np.sin(a))], srgb("ffd873"))
        put(ellipse(0, 0, 0.135, 0.135, 30), srgb("ffe9a0"), 0.001)
        put(ellipse(0, 0, 0.108, 0.108, 30), srgb("fff3c9"), 0.0015)

    def cloud(put):
        for ox, oy, r in [(-0.15, 0, 0.08), (0, 0.035, 0.12), (0.15, 0, 0.085), (0.05, -0.02, 0.10), (-0.07, -0.02, 0.09)]:
            put(ellipse(ox, oy, r, r * 0.80), srgb("fffaf0"))

    def hedgehog(put):
        for k in range(13):
            a = 0.15 + k * 0.235
            put([(0.13 * np.cos(a - 0.14), 0.12 + 0.11 * np.sin(a - 0.14)), (0.13 * np.cos(a + 0.14), 0.12 + 0.11 * np.sin(a + 0.14)), (0.195 * np.cos(a), 0.12 + 0.17 * np.sin(a))], srgb("7d5a44"))
        put(ellipse(0, 0.12, 0.15, 0.125, 26), srgb("a37a58"), 0.001)
        put(ellipse(0.10, 0.085, 0.085, 0.070, 22), srgb("ffdcae"), 0.002)
        put(ellipse(0.182, 0.088, 0.018, 0.016, 12), srgb("4a2f35"), 0.003)
        put(ellipse(0.115, 0.115, 0.012, 0.016, 12), srgb("4a2f35"), 0.003)
        put(ellipse(0.105, 0.070, 0.018, 0.012, 12), srgb("ff9f98"), 0.003)
        for ox in (-0.07, 0.05):
            put(ellipse(ox, 0.005, 0.034, 0.020, 14), srgb("ffcf9a"), 0.0025)
        put([(-0.10, 0.045), (0.015, 0.045), (0.015, 0.075), (-0.10, 0.085)], srgb("e2566f"), 0.0028)

    actor("Sonne", (-0.82, 0.48), sun)
    actor("Wolke.0", (0.10, 0.52), cloud)
    actor("Wolke.1", (0.86, 0.36), cloud)
    actor("Igel", (0.0, -0.50), hedgehog, 0.0195)
    for name, s in (("Fluegel.L", -1), ("Fluegel.R", 1)):

        def wing(put, s=s):
            for g, far, rx, ry, tone in [(0.75, 0.085, 0.085, 0.056, "ff8fb0"), (-0.55, 0.070, 0.062, 0.044, "ffb347")]:
                p = ellipse(far, 0, rx, ry, 20) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])
                put(p * vec(s, 1)[:2], srgb(tone), 0.001)
                q = ellipse(far * 1.05, 0, rx * 0.45, ry * 0.45, 14) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])
                put(q * vec(s, 1)[:2], srgb("fff3dc"), 0.002)
            put(ellipse(0, 0, 0.011, 0.072, 14), srgb("5a3560"), 0.003)

        actor(name, (0.12, 0.10), wing, 0.027)


def playmat():
    """Ten foam tiles that lock into each other"""
    d = Ding("Spielmatte")
    s = 0.545
    x0, z0 = -14.58, -1.06
    tones = [srgb(k) for k in ("ffa6b9", "ffd77c", "9fdcc8", "a9d3f5", "cdb6f2")]

    def outline(a, b):
        pts = []
        t = np.linspace(-0.5, 0.5, 34)
        for k in range(4):
            g = k * np.pi / 2
            inner = (k == 0 and a < 1) or (k == 2 and a > 0) or (k == 1 and b < 4) or (k == 3 and b > 0)
            sign = (1 if (a + b + k) % 2 else -1) if inner else 0
            bump = np.where(np.abs(t) < 0.17, 0.115 * np.sqrt(np.clip(1 - (t / 0.17) ** 2, 0, 1)), 0) * sign
            q = np.stack([0.5 + bump, t], 1) * s
            pts.append(q[:-1] @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))]))
        p = np.concatenate(pts)
        return p * 0.988

    for a in range(2):
        for b in range(5):
            i = a * 2 + b * 3
            at = vec(x0 + a * s, 0.0, z0 + b * s)
            # Rows run right (+x) and up (-z) in the plane of the floor.
            o = outline(a, 4 - (4 - b)) * np.array([1, 1])
            o = np.stack([o[:, 0], -o[:, 1]], 1)
            k = len(o)
            for y0, y1, inset in [(0.002, 0.026, 1.0), (0.026, 0.031, 0.985)]:
                low = np.stack([o[:, 0], np.full(k, y0), -o[:, 1]], 1)
                top = np.stack([o[:, 0] * inset, np.full(k, y1), -o[:, 1] * inset], 1)
                v, t, n = sheet(np.stack([low, top]).astype(F32), wrap=True)
                if (n * unit(v * vec(1, 0, 1) + 1e-6)).sum() < 0:
                    t, n = t[:, ::-1], -n
                d.put((v + at, t, n), mat("filz"), tones[i % 5] * 0.80)
            top = np.stack([o[:, 0] * 0.985, np.full(k, 0.031), -o[:, 1] * 0.985], 1).astype(F32)
            # Star-shaped around the middle
            v = np.concatenate([top, vec(0, 0.031, 0)[None]])
            t = np.stack([np.full(k, k), np.arange(k), (np.arange(k) + 1) % k], 1)
            if np.cross(v[t[0, 1]] - v[k], v[t[0, 2]] - v[k])[1] < 0:
                t = t[:, ::-1]
            d.put((v + at, t, np.repeat(vec(0, 1, 0)[None], k + 1, 0)), mat("filz"), tones[i % 5])
            what = (a + b * 2) % 5
            tone = tones[(i + 2) % 5] * 1.05
            q = at + vec(0, 0.029, 0)
            if what == 0:
                heart_patch(d, q, 0.27, tone, "filz", UP, 0.05)
            elif what == 1:
                star_patch(d, q, 0.15, tone, "filz", UP, 0.09)
            elif what == 2:
                g = np.arange(60) * 2 * np.pi / 60
                patch(d, q, np.stack([np.cos(g), np.sin(g)], 1) * (0.115 + 0.035 * np.cos(6 * g))[:, None], 0.013, tone, "filz", UP)
                pompom(d, q + vec(0, 0.008, 0), 0.035, MILK, "filz")
            elif what == 3:
                g = np.linspace(0, 2 * np.pi, 48, endpoint=False)
                patch(d, q, np.stack([np.cos(g), np.sin(g)], 1) * 0.14, 0.013, tone, "filz", UP)
                patch(d, q + vec(0.055, 0.006, -0.02), np.stack([np.cos(g), np.sin(g)], 1) * 0.11, 0.013, tones[i % 5], "filz", UP)
            else:
                for sx in SIDES:
                    for (px, pz, rx, rz) in [(0.070, -0.045, 0.068, 0.060), (0.055, 0.060, 0.050, 0.046)]:
                        patch(d, q, ellipse(sx * px, -pz, rx, rz, 24), 0.013, tone, "filz", UP)
                patch(d, q + vec(0, 0.004, 0), ellipse(0, 0, 0.013, 0.105, 16), 0.013, srgb("6b3f7a"), "filz", UP)
    # Building blocks wait on the mat.
    rng = np.random.default_rng(2)
    for k, (bx, bz, by) in enumerate([(-14.38, 1.18, 0), (-14.20, 1.24, 0), (-14.29, 1.21, 1), (-14.62, 1.05, 0)]):
        turn = turned(0, 0.4 * k + 0.2, 0)
        at = vec(bx, 0.031 + 0.075 + 0.15 * by, bz)
        brick(d, at, (0.15, 0.15, 0.15), PAINTS[k + 1], "anstrich", 0.022, turn, fine=True)
        for n in range(4):
            face = turned(0, n * np.pi / 2, 0) @ turn
            [heart_patch, star_patch][n % 2](d, at + vec(0, 0, 0.074) @ face, [0.095, 0.05][n % 2], MILK, "papier", face, 0.05)
    return d.done()


def desk():
    d = Ding("Schreibtisch")
    x, z, w, l, h = -8.14, -2.86, 0.91, 1.84, 0.93
    brick(d, (x, h - 0.03, z), (w, 0.055, l), HONEY, "quer", 0.025, fine=True)
    for s in SIDES:
        for sx in SIDES:
            leg = np.array([(x + sx * 0.36, h - 0.05, z + s * 0.80), (x + sx * 0.42, 0, z + s * 0.86)], F32)
            d.put(tube(leg, np.array([0.040, 0.026]), 12), mat("holz"), HONEY)
    brick(d, (x + 0.02, h - 0.13, z), (w - 0.10, 0.15, l - 0.20), srgb("fff1dc"), "anstrich", 0.02)
    for k in range(3):
        q = z + (k - 1) * 0.54
        brick(d, (x - 0.40, h - 0.13, q), (0.030, 0.12, 0.49), [srgb("a9d5c4"), srgb("ffd9a0"), srgb("f6a9b2")][k], "anstrich", 0.012)
        pompom(d, (x - 0.425, h - 0.13, q), 0.018, GOLD, "lack")
    # Papa's screen with a drawing of the family on it
    c = vec(x + 0.18, h + 0.40, z + 0.12)
    brick(d, c, (0.06, 0.60, 1.04), srgb("fff1dc"), "lack", 0.03, fine=True)
    v, u = grid(20, 34)
    tone = blend(np.repeat(srgb("3f6fb0")[None], u.size, 0), srgb("8f6fc4"), u.ravel())
    cloth(d, "himmel", np.stack([np.full(u.shape, c[0] - 0.0315), c[1] + (v - 0.5) * 0.52, c[2] + (u - 0.5) * 0.96], -1), tone * 0.8, (-1, 0, 0), 0)
    for k in range(9):
        a = k * 2.4
        q = (0.40 * np.cos(a) * np.sqrt((k + 0.5) / 9), 0.20 * np.sin(a) * np.sqrt((k + 0.5) / 9))
        [star_line, heart_line][k % 2]
        patch(d, (c[0] - 0.033, c[1], c[2]), star_line(*q, 0.035) if k % 2 else heart_line(*q, 0.085), 0.001, [srgb("ffd873"), srgb("ff9fb4")][k % 2], "himmel", WEST)
    lathe(d, (c[0] + 0.02, h, c[2]), [(0.001, 0), (0.13, 0), (0.13, 0.010), (0.03, 0.022), (0.022, 0.12)], srgb("fff1dc"), "lack", 24)
    brick(d, (x - 0.17, h + 0.012, z + 0.12), (0.20, 0.020, 0.58), srgb("fff6e8"), "lack", 0.008)
    for i in range(4):
        for j in range(13):
            brick(d, (x - 0.24 + i * 0.045, h + 0.026, z - 0.14 + j * 0.043), (0.036, 0.010, 0.035), [srgb("fffaf0"), srgb("ffc9d3"), srgb("cfe9df")][(i * 3 + j) % 7 % 3], "lack", 0.004)
    d.put(egg_mesh((x - 0.18, h + 0.012, z + 0.56), (0.050, 0.022, 0.032), 14, 8), mat("lack"), srgb("ff9fb4"))
    # Lamp, pencils, mug, notes
    foot = vec(x + 0.22, h, z - 0.70)
    lathe(d, foot, [(0.001, 0), (0.10, 0), (0.10, 0.015), (0.03, 0.03), (0.014, 0.04)], TEAL, "lack", 24)
    arm = spline([foot + vec(0, 0.03, 0), foot + vec(0.05, 0.30, 0.02), foot + vec(-0.02, 0.54, 0.05), foot + vec(-0.18, 0.58, 0.10)], 18)
    d.put(tube(arm, 0.012, 8), mat("lack"), TEAL)
    tip = np.array([(0.94, 0.34, 0), (-0.34, 0.94, 0), (0, 0, 1)], F32)
    lathe(d, foot + vec(-0.19, 0.56, 0.10), [(0.125, -0.13), (0.115, -0.08), (0.06, 0.0), (0.025, 0.02), (0.001, 0.025)], TEAL, "lack", 24, tip)
    d.put(egg_mesh(foot + vec(-0.17, 0.48, 0.10), (0.05, 0.05, 0.05), 14, 9), mat("zauber"), srgb("ffe6a8"))
    q = vec(x - 0.05, h, z - 0.52)
    lathe(d, q, [(0.001, 0), (0.045, 0), (0.048, 0.10), (0.042, 0.10), (0.040, 0.02)], srgb("ffc658"), "glasur", 20)
    for k in range(7):
        a = k * 0.9
        top = q + vec(0.05 * np.cos(a), 0.19 + 0.02 * np.sin(k * 3), 0.05 * np.sin(a))
        d.put(tube(np.array([q + vec(0, 0.02, 0), top], F32), 0.0075, 6), mat("anstrich"), PAINTS[k])
        d.put(egg_mesh(top, (0.009, 0.012, 0.009), 7, 5), mat("lack"), PAINTS[(k + 3) % 7])
    cup(d, (x - 0.10, h, z - 0.32), srgb("66b0e4"), 1.1, handle=-1.0)
    for k in range(4):
        brick(d, (x - 0.22, h + 0.003 + 0.002 * k, z + 0.73), (0.21, 0.003, 0.15), [MILK, srgb("ffe3ea"), srgb("e3f3ff"), MILK][k], "papier", 0.001, turned(0, 0.25 * k - 0.3, 0))
    # Stool with a round cushion below the desk
    lathe(d, (x - 0.22, 0.40, z + 0.12), [(0.001, 0), (0.17, 0), (0.18, 0.02), (0.17, 0.045), (0.001, 0.045)], HONEY, "holz", 28)
    lathe(d, (x - 0.22, 0.44, z + 0.12), [(0.001, 0), (0.16, 0.002), (0.185, 0.035), (0.15, 0.07), (0.001, 0.078)], srgb("ff9fb4"), "strick", 28)
    for k in range(3):
        a = k * 2.09 + 0.4
        d.put(tube(np.array([(x - 0.22 + 0.10 * np.cos(a), 0.41, z + 0.12 + 0.10 * np.sin(a)), (x - 0.22 + 0.18 * np.cos(a), 0, z + 0.12 + 0.18 * np.sin(a))], F32), 0.020, 9), mat("holz"), HONEY)
    return d.done()


def bookcase():
    """Seven metres of books, games and treasures"""
    d = Ding("Regalwand")
    rng = np.random.default_rng(21)
    x0, depth, top = WX + 0.08, 0.62, 2.62
    z0, z1 = 2.82, 10.02
    bays = 5
    wide = (z1 - z0) / bays
    x, front = x0 + depth / 2, x0 + depth
    white = srgb("fff4e2")
    shelves = [0.10, 0.66, 1.15, 1.62, 2.08, 2.54]
    brick(d, (x0 + 0.012, 1.30, (z0 + z1) / 2), (0.024, 2.48, z1 - z0), srgb("bfdccb"), "anstrich", 0.005)
    for i in range(bays + 1):
        brick(d, (x, 1.31, z0 + i * wide), (depth, 2.60, 0.055), white, "anstrich", 0.016)
    for y in shelves:
        brick(d, (x + 0.005, y, (z0 + z1) / 2), (depth + 0.01, 0.045, z1 - z0), HONEY, "quer", 0.014)
    brick(d, (x + 0.02, top - 0.02, (z0 + z1) / 2), (depth + 0.09, 0.07, z1 - z0 + 0.10), white, "anstrich", 0.03, fine=True)
    brick(d, (x, 0.045, (z0 + z1) / 2), (depth - 0.03, 0.09, z1 - z0), white * 0.95, "anstrich", 0.01)
    for i in range(bays):
        # Scalloped trim with a heart above every bay
        mid = z0 + (i + 0.5) * wide
        heart_patch(d, (front + 0.055, top - 0.02, mid), 0.13, ROSE, "filz", EAST, 0.2)
        a = np.linspace(0, 1, 40)
        for k in range(6):
            q = mid + (k - 2.5) * wide / 6.4
            d.put(egg_mesh((front - 0.012, 2.505, q), (0.012, 0.045, wide / 12.8), 12, 7), mat("anstrich"), white)

    def spot(i, r, f):
        """Middle of a place: bay, row and share of the width from left to right"""
        return vec(front - 0.24, shelves[r] + 0.024, z0 + (i + 1 - f) * wide)

    def row(i, r, a, b, high=None):
        """Books from share a to b"""
        q = spot(i, r, a) + vec(0.06, 0, -0.03)
        books(d, q, (0, 0, -(b - a) * wide + 0.05), 0, rng, high or (shelves[r + 1] - shelves[r] - 0.07), 0.30, facing=(1, 0, 0))

    def drawer(i, k, tone):
        q = z0 + i * wide + (k + 0.5) * wide / 2
        brick(d, (front - 0.02, 0.38, q), (0.05, 0.49, wide / 2 - 0.05), tone, "anstrich", 0.018, fine=True)
        brick(d, (front + 0.002, 0.38, q), (0.03, 0.37, wide / 2 - 0.17), tone * 1.06, "anstrich", 0.012)
        heart_patch(d, (front + 0.016, 0.40, q), 0.13, MILK, "filz", EAST, 0.16)

    fronts = [srgb("f6a9b2"), srgb("a9d5c4"), srgb("ffd9a0"), srgb("a9cbe8"), srgb("cbb8e8")]
    for i in range(bays):
        if i % 2 == 0:
            for k in range(2):
                drawer(i, k, fronts[(i + k * 2) % 5])
        else:
            for k in range(2):
                q = vec(front - 0.27, 0.124, z0 + (i + 0.27 + 0.46 * k) * wide)
                woven(d, q, 0.27, 0.27, [srgb("d9a566"), srgb("c98d58")][k], rows=8, posts=20)
                if k == 0:
                    for j in range(7):
                        a = j * 2.4
                        yarn(d, q + vec(0.13 * np.cos(a) * (j > 0), 0.29 + 0.05 * (j == 0), 0.13 * np.sin(a) * (j > 0)), 0.085, PAINTS[(j + i) % 7])
                else:
                    for j in range(5):
                        a = j * 1.26
                        [ball_toy, bear][j == 2](d, q + vec(0.12 * np.cos(a), 0.29, 0.12 * np.sin(a)), 0.10, PAINTS[(j * 2 + i) % 7])
    # Rows from below: what stands beside the books
    row(0, 1, 0.02, 0.56)
    globe(d, spot(0, 1, 0.78))
    row(1, 1, 0.02, 0.98)
    bear(d, spot(2, 1, 0.22) + vec(0, 0.13, 0), 0.17, srgb("c98d58"))
    row(2, 1, 0.42, 0.98)
    row(3, 1, 0.02, 0.62)
    train(d, spot(3, 1, 0.82))
    row(4, 1, 0.02, 0.98)
    row(0, 2, 0.02, 0.98)
    plant_in_pot(d, spot(1, 2, 0.18), rng, srgb("66b0e4"))
    row(1, 2, 0.36, 0.98)
    row(2, 2, 0.02, 0.66)
    stacking_rings(d, spot(2, 2, 0.83))
    dolls_house(d, spot(3, 2, 0.30))
    row(3, 2, 0.58, 0.98)
    row(4, 2, 0.02, 0.50)
    pile_of_books(d, spot(4, 2, 0.74), 1.5, rng, 5, (0.34, 0.26))
    plant_in_pot(d, spot(0, 3, 0.20), rng, srgb("ff9fb4"))
    row(0, 3, 0.36, 0.80)
    lantern(d, spot(0, 3, 0.90))
    row(1, 3, 0.02, 0.60)
    boat(d, spot(1, 3, 0.80))
    row(2, 3, 0.02, 0.98)
    jar_of_pencils(d, spot(3, 3, 0.12))
    row(3, 3, 0.24, 0.98)
    bear(d, spot(4, 3, 0.18) + vec(0, 0.11, 0), 0.145, srgb("cbb8e8"))
    row(4, 3, 0.36, 0.98)
    row(0, 4, 0.02, 0.62, 0.36)
    boat(d, spot(0, 4, 0.82))
    row(1, 4, 0.30, 0.98, 0.36)
    lantern(d, spot(1, 4, 0.14))
    pile_of_books(d, spot(2, 4, 0.24), 1.6, rng, 5, (0.34, 0.26))
    row(2, 4, 0.46, 0.98, 0.36)
    row(3, 4, 0.02, 0.54, 0.36)
    globe(d, spot(3, 4, 0.78))
    row(4, 4, 0.02, 0.98, 0.36)
    # Plants, boxes and a paper boat on top
    y = top + 0.015
    for q, tint in [(3.25, CORAL), (6.1, TEAL), (9.6, SUN)]:
        pot(d, (x - 0.02, y, q), 0.13, 0.20, tint, band=MILK)
        bushel(d, (x - 0.02, y + 0.24, q), (0.22, 0.15, 0.24), 130, rng, 0.11)
        trailing(d, (x + 0.12, y + 0.20, q), 9, rng, 0.75, 0.20)
    for k, (q, s) in enumerate([(4.2, 0.36), (4.75, 0.30), (7.4, 0.40), (8.0, 0.30)]):
        brick(d, (x, y + s / 2, q), (0.36, s, 0.44), fronts[(k + 1) % 5], "papier", 0.012)
        brick(d, (x, y + s, q), (0.385, 0.07, 0.465), fronts[(k + 1) % 5] * 1.08, "papier", 0.012)
        star_patch(d, (x + 0.182, y + s / 2 - 0.02, q), 0.07, MILK, "papier", EAST, 0.06)
    return d.done()


def ball_toy(d, at, r, tint):
    g = egg_mesh((0, 0, 0), (r, r, r), 22, 14)
    a = np.arctan2(g[0][:, 0], g[0][:, 2])
    c = np.where((np.sin(a * 3) > 0)[:, None], tint, srgb("fff4e2"))
    d.put(moved(g, at, turned(0.5, 0.3, 0.6)), mat("lack"), c)


def bear(d, at, s, tint=srgb("c98d58")):
    at = vec(*at)
    fur = mat("plüsch")
    e = lambda p, r, c=tint: d.put(egg_mesh(at + vec(*p) * s, vec(*r) * s, 16, 10), fur, c)
    e((0, 0, 0), (0.62, 0.78, 0.66))
    e((0.10, 1.05, 0), (0.60, 0.58, 0.64))
    e((0.60, 0.92, 0), (0.24, 0.22, 0.28), tint * 1.25)
    for k in SIDES:
        e((0, 1.55, k * 0.46), (0.14, 0.22, 0.22))
        e((0.10, 1.55, k * 0.46), (0.08, 0.13, 0.13), tint * 1.3)
        e((0.28, 0.18, k * 0.66), (0.24, 0.42, 0.22))
        e((0.52, -0.52, k * 0.42), (0.42, 0.24, 0.24))
        e((0.90, -0.50, k * 0.42), (0.08, 0.17, 0.17), tint * 1.3)
        pompom(d, at + vec(0.62, 1.18, k * 0.22) * s, 0.065 * s, INK, "lack")
    pompom(d, at + vec(0.83, 1.00, 0) * s, 0.085 * s, INK, "lack")
    for k in SIDES:
        d.put(egg_mesh(at + vec(0.50, 0.58, k * 0.18) * s, vec(0.09, 0.15, 0.20) * s, 10, 6), mat("filz"), ROSE)


def globe(d, at):
    at = vec(*at)
    lathe(d, at, [(0.001, 0), (0.09, 0), (0.09, 0.014), (0.03, 0.03), (0.015, 0.07)], OAK, "holz", 20)
    c = at + vec(0, 0.215, 0)
    g = egg_mesh((0, 0, 0), (0.125, 0.125, 0.125), 40, 24)
    land = drift(g[0] * 9, 1.0, 5.0) + 0.5 * drift(g[0] * 20, 1.0, 9.0)
    col = blend(np.repeat(srgb("6fbbe8")[None], len(land), 0), srgb("9fd07a"), step(0.05, 0.20, land))
    d.put(moved(g, c), mat("lack"), col)
    a = np.linspace(-1.9, 1.9, 18)
    d.put(tube((c + 0.142 * np.stack([np.sin(a) * 0.25, np.sin(a), np.cos(a)], 1) * vec(1, 1, -1)).astype(F32), 0.008, 7), mat("lack"), GOLD)


def train(d, at):
    at = vec(*at)
    for k, tint in enumerate([ROSE, srgb("66b0e4"), srgb("ffc658")]):
        q = at + vec(0.04, 0.05, 0.14 - k * 0.155)
        brick(d, q + vec(0, 0.03, 0), (0.11, 0.075, 0.13), tint, "anstrich", 0.016, fine=True)
        for s in SIDES:
            for e in SIDES:
                d.put(egg_mesh(q + vec(s * 0.056, -0.022, e * 0.042), (0.010, 0.027, 0.027), 14, 8), mat("lack"), srgb("4b3a55"))
        if k == 0:
            lathe(d, q + vec(0, 0.065, 0.035), [(0.018, 0), (0.018, 0.04), (0.030, 0.07), (0.001, 0.07)], srgb("ffc658"), "lack", 14)
            brick(d, q + vec(0, 0.10, -0.035), (0.10, 0.075, 0.055), srgb("fff1dc"), "anstrich", 0.012)
            brick(d, q + vec(0, 0.145, -0.035), (0.12, 0.018, 0.075), ROSE, "anstrich", 0.007)
        else:
            for j in range(3):
                pompom(d, q + vec(0.02 * (j - 1), 0.085, 0.03 * (j - 1)), 0.030, PAINTS[(j + k * 2) % 7], "lack")


def plant_in_pot(d, at, rng, tint):
    pot(d, vec(*at), 0.085, 0.13, tint, band=MILK)
    bushel(d, vec(*at) + vec(0, 0.20, 0), (0.15, 0.11, 0.15), 80, rng, 0.085)


def stacking_rings(d, at):
    at = vec(*at)
    lathe(d, at, [(0.001, 0), (0.10, 0), (0.10, 0.02), (0.012, 0.025), (0.012, 0.26)], HONEY, "holz", 20)
    a = np.linspace(0, 2 * np.pi, 26)
    for k in range(5):
        r = 0.082 - 0.011 * k
        d.put(tube((at + np.stack([r * np.cos(a), np.full(26, 0.050 + 0.045 * k), r * np.sin(a)], 1)).astype(F32), 0.024, 10), mat("lack"), [ROSE, srgb("f5865f"), SUN, srgb("6cc6a8"), srgb("66b0e4")][k])
    pompom(d, at + vec(0, 0.29, 0), 0.028, ROSE, "lack")


def dolls_house(d, at):
    at = vec(*at)
    brick(d, at + vec(0.05, 0.13, 0), (0.24, 0.26, 0.46), srgb("ffe3ea"), "anstrich", 0.01)
    for s in SIDES:
        turn = turned(0.62 * s, 0, 0)
        brick(d, at + vec(0.05, 0.325, s * 0.125), (0.29, 0.024, 0.33), ROSE, "holz", 0.008, turn)
    v = np.array([(0.17, 0.26, -0.23), (0.17, 0.26, 0.23), (0.17, 0.415, 0)], F32) + at
    d.put((v, np.array([(0, 2, 1)]) if np.cross(v[2] - v[0], v[1] - v[0])[0] > 0 else np.array([(0, 1, 2)]), np.repeat(vec(1, 0, 0)[None], 3, 0)), mat("anstrich"), srgb("ffe3ea"))
    for y, z, w, h, tone in [(0.17, -0.14, 0.09, 0.10, "a9d8f2"), (0.17, 0.14, 0.09, 0.10, "a9d8f2"), (0.07, 0.0, 0.10, 0.14, "b5744a"), (0.06, -0.14, 0.08, 0.07, "a9d8f2"), (0.06, 0.14, 0.08, 0.07, "a9d8f2")]:
        brick(d, at + vec(0.172, y, z), (0.008, h + 0.024, w + 0.024), MILK, "anstrich", 0.002)
        brick(d, at + vec(0.177, y, z), (0.008, h, w), srgb(tone), "lack", 0.002)
    heart_patch(d, at + vec(0.172, 0.315, 0), 0.075, ROSE, "filz", EAST, 0.2)


def lantern(d, at):
    at = vec(*at)
    lathe(d, at, [(0.001, 0), (0.075, 0), (0.075, 0.018), (0.050, 0.024)], srgb("e2b05c"), "lack", 20)
    d.put(egg_mesh(at + vec(0, 0.115, 0), (0.070, 0.092, 0.070), 18, 12), mat("zauber"), srgb("ffd99a"))
    lathe(d, at + vec(0, 0.195, 0), [(0.062, 0), (0.040, 0.026), (0.012, 0.036), (0.001, 0.038)], srgb("e2b05c"), "lack", 20)
    a = np.linspace(0, np.pi, 14)
    d.put(tube((at + np.stack([0 * a, 0.225 + 0.055 * np.sin(a), 0.045 * np.cos(a)], 1)).astype(F32), 0.005, 6), mat("lack"), srgb("e2b05c"))


def boat(d, at):
    at = vec(*at)
    f = lambda p: both(egg(p, at + vec(0, 0.09, 0), (0.075, 0.085, 0.19)), p[:, 1] - at[1] - 0.085, 0.01)
    d.sculpt(f, (at - vec(0.10, 0.01, 0.21), at + vec(0.10, 0.11, 0.21)), 0.014, 800, mat("holz"), srgb("d2694f"), strength=0.4)
    d.put(tube(np.array([at + vec(0, 0.08, 0), at + vec(0, 0.36, 0)], F32), 0.007, 7), mat("holz"), HONEY)
    for s, h, tone in [(1, 0.24, "fff6e8"), (-1, 0.18, "a9d8f2")]:
        p = np.array([[at + vec(0, 0.105, s * 0.012), at + vec(0.02, 0.105, s * 0.15)], [at + vec(0, 0.105 + h, s * 0.012), at + vec(0, 0.105 + h, s * 0.016)]], F32)
        cloth(d, "leinen", p, srgb(tone), (1, 0, 0), 0.004)
    heart_patch(d, at + vec(0.012, 0.175, 0.055), 0.055, ROSE, "filz", EAST, 0.1)


def jar_of_pencils(d, at):
    at = vec(*at)
    lathe(d, at, [(0.001, 0), (0.055, 0), (0.058, 0.13), (0.050, 0.13), (0.048, 0.02)], TEAL, "glasur", 20)
    for k in range(8):
        a = k * 0.8
        top = at + vec(0.055 * np.cos(a), 0.24 + 0.02 * np.sin(k * 3), 0.055 * np.sin(a))
        d.put(tube(np.array([at + vec(0, 0.02, 0), top], F32), 0.0085, 6), mat("anstrich"), PAINTS[k])


def corner_things():
    """Plants, a standing lamp and a basket for toys along the walls"""
    rng = np.random.default_rng(31)
    d = Ding("Zimmerpflanzen")
    for x, z, tint, n, high in [(-15.62, 2.26, srgb("ffc658"), 13, 1.35), (-15.60, -2.45, srgb("7cc0ee"), 11, 0.80)]:
        lathe(d, (x, 0, z), [(0.001, 0), (0.17, 0), (0.19, 0.03), (0.245, 0.30), (0.27, 0.36), (0.262, 0.40), (0.23, 0.40), (0.215, 0.35), (0.001, 0.35)], tint, "glasur", 34)
        for k in range(12):
            a = k * np.pi / 6
            [heart_patch, star_patch][k % 2](d, (x + 0.222 * np.sin(a), 0.21, z + 0.222 * np.cos(a)), [0.08, 0.042][k % 2], MILK, "filz", look_to((np.sin(a), -0.2, np.cos(a))), 0.12)
        disc(d, (x, 0.35, z), 0.22, srgb("5d3b2c"), "wiese", 20, 0.012)
        # The one beside the sliding door stays low, Leonie walks behind it.
        big_leaves(d, (x, 0.36, z), n, rng, high, 0.42 if high > 1 else 0.24)
    d.done()
    d = Ding("Stehlampe")
    x, z = -7.98, 2.86
    lathe(d, (x, 0, z), [(0.001, 0), (0.17, 0), (0.17, 0.025), (0.05, 0.045), (0.022, 0.07), (0.020, 0.55), (0.034, 0.58), (0.020, 0.62), (0.018, 1.62)], HONEY, "holz", 22)
    a = np.arange(40) * 2 * np.pi / 40
    prof = np.array([(0.30, 1.46), (0.292, 1.50), (0.205, 1.86), (0.200, 1.88)])
    p = np.stack([np.stack([x + (r + 0.010 * np.cos(10 * a)) * np.sin(a), np.full(40, y), z + (r + 0.010 * np.cos(10 * a)) * np.cos(a)], 1) for r, y in prof])
    v, t, n = sheet(p.astype(F32), wrap=True)
    if (n * (v - vec(x, 1.6, z))).sum() < 0:
        t, n = t[:, ::-1], -n
    tone = blend(np.repeat(srgb("ffe0a8")[None], len(v), 0), srgb("ff9f7a"), np.clip((1.62 - v[:, 1]) * 2, 0, 1))
    d.put((v, t, n), mat("zauber"), tone)
    for k in range(20):
        g = k * np.pi / 10
        pompom(d, (x + 0.305 * np.sin(g), 1.435, z + 0.305 * np.cos(g)), 0.020, [ROSE, TEAL, GOLD][k % 3], "plüsch")
    d.done()
    d = Ding("Spielzeugkorb")
    q = vec(-8.02, 0, 3.62)
    woven(d, q, 0.29, 0.36, srgb("d9a566"), rows=10, posts=24)
    bear(d, q + vec(-0.06, 0.40, -0.09), 0.15, srgb("f0b7c4"))
    ball_toy(d, q + vec(-0.05, 0.38, 0.14), 0.125, srgb("66b0e4"))
    ball_toy(d, q + vec(0.14, 0.36, 0.02), 0.10, ROSE)
    for k in range(3):
        p = q + vec(0.05 * k - 0.12, 0.36, 0.22 - 0.06 * k)
        d.put(tube(np.array([p, p + vec(-0.03, 0.22, 0.05 * (k - 1))], F32), 0.016, 8), mat("holz"), PAINTS[k + 2])
    star_patch(d, q + vec(-0.09, 0.64, 0.17), 0.09, GOLD, "filz", look_to((-1, 0.2, 0.3)), 0.3)
    return d.done()


def mobile():
    """Butterflies and rings turn above the coffee table."""
    top = vec(-11.14, 5.0, 0.35)
    d = Ding("Reigen", top)
    thread = lambda a, b: d.put(tube(np.array([a, b], F32), 0.0045, 5), mat("filz"), srgb("ffe9c9"))
    a = np.linspace(0, 2 * np.pi, 49)
    for r, y, tint in [(0.72, 3.92, HONEY), (0.40, 4.12, HONEY)]:
        d.put(tube(np.stack([top[0] + r * np.cos(a), np.full(49, y), top[2] + r * np.sin(a)], 1).astype(F32), 0.020, 8), mat("holz"), tint)
        for k in range(3):
            g = k * 2.09 + r
            thread(vec(top[0] + r * np.cos(g), y, top[2] + r * np.sin(g)), top)
    for k in range(14):
        r = 0.72 if k < 9 else 0.40
        g = k * 2 * np.pi / 9 if k < 9 else k * 2 * np.pi / 5
        y0 = 3.92 if k < 9 else 4.12
        y = 3.40 - 0.16 * np.sin(k * 2.2) + (0.10 if k >= 9 else 0)
        q = vec(top[0] + r * np.cos(g), y, top[2] + r * np.sin(g))
        thread(q, vec(q[0], y0, q[2]))
        tint = PAINTS[k % 6]
        if k % 3 == 1:
            h = np.linspace(0, 2 * np.pi, 25)
            face = turned(0, g, 0)
            d.put(tube(((np.stack([0.095 * np.cos(h), 0.095 * np.sin(h), 0 * h], 1) @ face) + q - vec(0, 0.095, 0)).astype(F32), 0.017, 8), mat("lack"), tint)
            pompom(d, q - vec(0, 0.095, 0), 0.032, PAINTS[(k + 3) % 6], "filz")
        elif k % 3 == 2:
            star_patch(d, q - vec(0, 0.06, 0), 0.085, tint, "filz", turned(0, g, 0), 0.3)
            star_patch(d, q - vec(0, 0.06, 0), 0.085, tint, "filz", turned(0, g + np.pi, 0), 0.3)
        else:
            butterfly(d, q - vec(0, 0.02, 0), 0.17, tint, PAINTS[(k + 2) % 6], g)
    return d.done()


def butterfly(d, at, s, tint, second, yaw, lift=0.45):
    """Two pairs of felt wings that open upwards"""
    for side in SIDES:
        frame = turned(0, yaw, 0)
        # Right along the wing, up along the body, front to the sky
        tilt = np.array([(side * np.cos(lift), np.sin(lift), 0), (0, 0, -1), (0, 0, 0)], F32)
        tilt[2] = np.cross(tilt[0], tilt[1])
        turn = tilt @ frame
        for g, far, rx, ry, tone in [(0.60, 0.56, 0.55, 0.36, tint), (-0.75, 0.42, 0.40, 0.28, second)]:
            out = ellipse(far, 0, rx, ry, 22) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])
            for flip in SIDES:
                face = turn * np.array([1, 1, flip], F32)[:, None]
                patch(d, at, out * s, 0.05 * s, tone, "filz", face)
                inn = (ellipse(far * 1.05, 0, rx * 0.45, ry * 0.45, 16) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])) * s
                patch(d, vec(*at) + face[2] * 0.045 * s, inn, 0.03 * s, MILK, "filz", face)
    body = turned(0, yaw, 0)
    d.put(moved(egg_mesh((0, 0, 0), (0.07 * s, 0.07 * s, 0.42 * s), 10, 8), at, body), mat("plüsch"), srgb("6b3f7a"))


def all_pieces():
    rug()
    sofa()
    coffee_table()
    television()
    playmat()
    desk()
    bookcase()
    corner_things()
    mobile()
