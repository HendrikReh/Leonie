"""Dining table, kitchen, hall, pantry and entrance."""

from bausteine import *
from wohnen import UP, ball_toy, bear, butterfly, lantern, lying, picture_book, teapot, yarn

PLAN, _ = plan()
WX, EX, HALL, COOK = PLAN["WEST"], PLAN["EAST"], PLAN["HALL"], PLAN["KITCHEN"]
CREAM_, BRASS, COPPER, STEEL = srgb("fff3df"), srgb("e6b45c"), srgb("e08a5c"), srgb("c9d3d8")
RAINBOW = [srgb(c) for c in ("f0628f", "ff9560", "ffc84f", "63c79f", "62b2e6", "a98ad8")]


def runner(d, x0, z0, x1, z1, field, seed=0):
    """A woven carpet with diamonds, stripes and a fringe"""
    w, l = x1 - x0, z1 - z0
    lengthwise = w > l
    long, short = (w, l) if lengthwise else (l, w)
    n, m = max(30, int(long / 0.034)), max(12, int(short / 0.030))
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(-1, 1, m), indexing="ij")
    a, b = u.ravel() * long / 2, v.ravel() * short / 2
    c = np.repeat(np.asarray(field, F32)[None], len(a), 0) * (1 + 0.04 * np.sin(a * 90) * np.sin(b * 90))[:, None]
    lay = lambda tone, k: blend(c, tone, np.clip(k, 0, 1))
    e = short / 2 - np.abs(b)
    c = lay(srgb("fff0d6"), step(0.03, 0.05, e) * step(0.115, 0.095, e))
    c = lay(srgb("ffc658"), step(0.135, 0.145, e) * step(0.172, 0.162, e))
    pitch = 0.62
    k = np.floor(a / pitch + 0.5)
    q = np.abs(a - k * pitch) / 0.27 + np.abs(b) / (short / 2 - 0.20)
    tones = [srgb("f58aa0"), srgb("ffd36b"), srgb("8fd0c4")]
    for size, tone in [(1.0, srgb("fff0d6")), (0.80, None), (0.38, srgb("fff0d6")), (0.20, srgb("e2506e"))]:
        inside = step(size + 0.05, size - 0.05, q)
        for j in range(3):
            c = lay(tones[j] if tone is None else tone, inside * (k % 3 == j))
    y = 0.012 + 0.012 * step(0, 0.03, np.minimum(e, long / 2 - np.abs(a)))
    mx, mz = (x0 + x1) / 2, (z0 + z1) / 2
    p = np.stack([mx + a, y, mz + b] if lengthwise else [mx + b, y, mz + a], -1).reshape(n, m, 3)
    cloth(d, "flor", p, c, (0, 1, 0), 0)
    for s in SIDES:
        for i in range(int(short / 0.055)):
            o = -short / 2 + (i + 0.5) * 0.055
            A = vec(s * (long / 2 - 0.005), 0.014, o)
            B = vec(s * (long / 2 + 0.075), 0.008, o + 0.012 * np.sin(i * 2.7))
            if not lengthwise:
                A, B = A[[2, 1, 0]], B[[2, 1, 0]]
            d.put(tube(np.array([A, B]) + vec(mx, 0, mz), np.array([0.009, 0.014]), 5), mat("flor"), srgb("fff0d6"))


# --- dining ------------------------------------------------------------------------

TX, TZ, TW, TL, TH = -12.2, 5.64, 3.50, 1.48, 0.93


def plate(d, at, tint, r=0.17):
    lathe(d, at, [(0.001, 0), (r * 0.55, 0), (r * 0.66, 0.010), (r, 0.024), (r * 0.97, 0.030), (r * 0.62, 0.016), (0.001, 0.012)], srgb("fff8ec"), "glasur", 30)
    a = np.linspace(0, 2 * np.pi, 41)
    d.put(tube((vec(*at) + np.stack([r * 0.985 * np.cos(a), 0 * a + 0.028, r * 0.985 * np.sin(a)], 1)).astype(F32), 0.0065, 6), mat("glasur"), tint)


def cake(d, at, big=1.0):
    """A cake with strawberries on a glass stand"""
    at = vec(*at)
    lathe(d, at, [(0.001, 0), (0.10 * big, 0), (0.09 * big, 0.012), (0.022 * big, 0.030), (0.020 * big, 0.085), (0.05 * big, 0.10), (0.21 * big, 0.105), (0.215 * big, 0.120), (0.001, 0.120)], srgb("8fd0c4"), "glasur", 34)
    y = 0.120
    for r, h, tone in [(0.165, 0.055, "f0c58d"), (0.168, 0.022, "fff6e8"), (0.165, 0.050, "f0c58d")]:
        lathe(d, at + vec(0, y, 0), [(0.001, 0), (r * big, 0), (r * big, h * big), (0.001, h * big)], srgb(tone), "filz", 34)
        y += h * big
    top = at + vec(0, y, 0)
    wave = lambda a: 0.05 * np.cos(9 * a) + 0.03 * np.sin(5 * a)
    lathe(d, top, [(0.160 * big, -0.050 * big), (0.176 * big, -0.040 * big), (0.178 * big, 0.0), (0.165 * big, 0.018 * big), (0.001, 0.022 * big)], srgb("ffb4c8"), "glasur", 60, wave=wave)
    for k in range(9):
        a = k * 2 * np.pi / 8
        q = top + (vec(0.118 * np.cos(a), 0.022, 0.118 * np.sin(a)) * big if k < 8 else vec(0, 0.022, 0))
        d.put(egg_mesh(q + vec(0, 0.020, 0) * big, vec(0.028, 0.036, 0.028) * big, 12, 8), mat("lack"), srgb("e8283f"))
        d.put(moved(egg_mesh((0, 0, 0), (0.024 * big, 0.005, 0.024 * big), 8, 5), q + vec(0, 0.050, 0) * big), mat("filz"), LEAF[1])


def fruit_bowl(d, at, r, tint, count=10):
    at = vec(*at)
    lathe(d, at, [(0.001, 0), (r * 0.42, 0), (r * 0.45, 0.015), (r * 0.80, r * 0.24), (r, r * 0.42), (r * 0.95, r * 0.43), (r * 0.74, r * 0.27), (r * 0.40, 0.035), (0.001, 0.03)], tint, "glasur", 38, wave=lambda a: 0.018 * np.cos(12 * a))
    for k in range(count):
        a, layer = k * 2.4, k // 6
        far = r * (0.56 - 0.26 * layer) * (0.55 + 0.45 * ((k * 0.618) % 1) ** 0.5)
        q = at + vec(far * np.cos(a), r * (0.36 + 0.26 * layer), far * np.sin(a))
        s = r * 0.235
        kind = k % 4
        if kind == 0:
            apple(d, q, s, srgb("e32c3c"))
        elif kind == 1:
            d.put(egg_mesh(q, (s, s * 0.96, s), 18, 12), mat("filz"), srgb("ff9c38"))
            pompom(d, q + vec(0, s * 0.95, 0), s * 0.12, LEAF[0], "filz")
        elif kind == 2:
            apple(d, q, s, srgb("a6cf4b"))
        else:
            d.put(moved(egg_mesh((0, 0, 0), (s * 0.85, s * 1.15, s * 0.85), 18, 12), q, turned(0.9, a, 0)), mat("lack"), srgb("ffd84f"))
    a = np.linspace(-1.05, 1.05, 12)
    for k in range(3):
        g = 0.4 + 0.22 * k
        line = np.stack([np.sin(a) * 0.125, 0.13 - np.cos(a) * 0.075, 0 * a], 1) * (r / 0.28)
        d.put(tube((line @ turned(0, g, 0) + at + vec(0, r * 0.72, 0) + vec(0.03 * k, 0, 0.05)).astype(F32), np.interp(np.abs(a), [0, 0.8, 1.05], [0.026, 0.022, 0.007]) * (r / 0.28), 8), mat("filz"), srgb("ffdc5a"))


def apple(d, at, s, tint):
    at = vec(*at)
    g = np.linspace(0.02, np.pi - 0.02, 14)
    prof = [(s * np.sin(k) * (1 + 0.10 * np.cos(k)), s * (0.92 * np.cos(np.pi - k) - 0.18 * np.exp(-((np.pi - k) ** 2) / 0.10))) for k in g]
    c = np.stack([blend(tint[None], srgb("ffd96b"), np.array([0.45 * (1 - np.sin(k)) ** 2]))[0] for k in g])
    lathe(d, at, prof, c, "lack", 20)
    d.put(tube(np.array([at + vec(0, s * 0.68, 0), at + vec(s * 0.12, s * 1.16, 0)], F32), s * 0.07, 6), mat("holz"), srgb("7a4a32"))
    d.put(moved(egg_mesh((s * 0.32, 0, 0), (s * 0.32, s * 0.05, s * 0.16), 8, 5), at + vec(s * 0.10, s * 1.05, 0), turned(0, 0.8, 0.5)), mat("filz"), LEAF[1])


def dining():
    d = Ding("Esstisch")
    brick(d, (TX, TH - 0.032, TZ), (TW, 0.064, TL), srgb("fff4e4"), "anstrich", 0.030, fine=True)
    brick(d, (TX, TH - 0.115, TZ), (TW - 0.34, 0.11, TL - 0.30), srgb("fbe7cf"), "anstrich", 0.02)
    for sx in SIDES:
        for sz in SIDES:
            q = (TX + sx * (TW / 2 - 0.22), 0, TZ + sz * (TL / 2 - 0.20))
            lathe(d, q, [(0.001, 0), (0.034, 0), (0.042, 0.03), (0.036, 0.08), (0.060, 0.24), (0.068, 0.40), (0.048, 0.52), (0.066, 0.58), (0.052, 0.64), (0.070, 0.70), (0.072, 0.84)], HONEY, "holz", 20)
    # Linen runner that falls over both ends
    n, m = 74, 20
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(-1, 1, m), indexing="ij")
    reach = TW / 2 + 0.012
    s_ = u * (reach + 0.26)
    over = np.maximum(np.abs(s_) - reach, 0)
    x = np.sign(s_) * (np.minimum(np.abs(s_), reach) + 0.02 * step(0, 0.05, over))
    y = TH + 0.006 - over - 0.010 * step(0.0, 0.03, over)
    z = v * 0.27 + 0.014 * np.sin(v * 9) * step(0, 0.2, over)
    q = np.stack([s_.ravel(), v.ravel() * 0.27], 1)
    c = np.repeat(srgb("f7b6a4")[None], len(q), 0)
    e = 0.27 - np.abs(q[:, 1])
    c = blend(c, srgb("fff3df"), step(0.025, 0.035, e) * step(0.065, 0.055, e))
    k = np.floor(q[:, 0] / 0.30 + 0.5)
    g = np.hypot(q[:, 0] - k * 0.30, q[:, 1])
    a = np.arctan2(q[:, 1], q[:, 0] - k * 0.30)
    c = blend(c, srgb("fff3df"), step(0.02, -0.02, g - 0.085 - 0.035 * np.cos(6 * a)))
    c = blend(c, srgb("ffc658"), step(0.045, 0.025, g))
    cloth(d, "leinen", np.stack([TX + x, y, TZ + z], -1), c, np.stack([np.sign(s_) * (over > 0) * 2.0, 1 + 0 * s_, 0 * s_], -1), 0.004)
    # Five places, cake, flowers and juice
    yt = TH + 0.002
    for i, (dx, dz) in enumerate([(-0.98, -0.50), (0.02, -0.50), (1.02, -0.50), (-0.75, 0.50), (0.75, 0.50)]):
        q = vec(TX + dx, yt, TZ + dz)
        tint = RAINBOW[i]
        g = np.linspace(0, 2 * np.pi, 48, endpoint=False)
        patch(d, q, np.stack([np.cos(g), np.sin(g)], 1) * (0.232 + 0.010 * np.cos(16 * g))[:, None], 0.007, blend(tint[None], srgb("fff3df"), np.array([0.45]))[0], "strick", UP)
        plate(d, q + vec(0, 0.007, 0), tint)
        lathe(d, q + vec(0.255, 0, -0.11 * np.sign(dz)), [(0.001, 0), (0.030, 0), (0.036, 0.09), (0.032, 0.09), (0.028, 0.012)], tint, "glasur", 18)
        for s, long in ((-1, 0.15), (1, 0.15)):
            w = q + vec(s * 0.215, 0.006, 0.0)
            d.put(tube(np.array([w + vec(0, 0, -0.08), w + vec(0, 0.002, 0.03)], F32), np.array([0.006, 0.005]), 6), mat("lack"), BRASS)
            d.put(egg_mesh(w + vec(0, 0.003, 0.055), (0.016, 0.004, 0.028), 10, 6), mat("lack"), BRASS)
        heart_patch(d, q + vec(0, 0.022, 0), 0.10, [ROSE, srgb("ffc658"), TEAL][i % 3], "leinen", lying(0.4 * i), 0.16)
    cake(d, (TX - 0.06, yt, TZ + 0.03))
    vase = vec(TX + 1.22, yt, TZ + 0.04)
    lathe(d, vase, [(0.001, 0), (0.055, 0), (0.090, 0.05), (0.085, 0.11), (0.045, 0.17), (0.040, 0.20), (0.055, 0.225), (0.050, 0.225), (0.034, 0.19)], srgb("7cc0ee"), "glasur", 28)
    rng = np.random.default_rng(14)
    bunch(d, vase + vec(0, 0.19, 0), 17, rng, 0.27, 0.062, spread=0.17)
    jug = vec(TX - 1.18, yt, TZ + 0.02)
    lathe(d, jug, [(0.001, 0), (0.070, 0), (0.082, 0.03), (0.078, 0.12), (0.055, 0.18), (0.062, 0.21), (0.056, 0.21), (0.050, 0.17), (0.001, 0.165)], srgb("fff1dc"), "glasur", 26)
    a = np.linspace(-1.2, 1.2, 10)
    d.put(tube((jug + np.stack([-0.062 - 0.055 * np.cos(a), 0.115 + 0.055 * np.sin(a), 0 * a], 1)).astype(F32), 0.010, 7), mat("glasur"), srgb("ffc658"))
    heart_patch(d, jug + vec(0, 0.085, 0.076), 0.07, ROSE, "glasur", SOUTH, 0.15)
    d.done()
    d = Ding("Sitzbank")
    bx, bz = -12.2, 4.24
    brick(d, (bx, 0.40, bz), (2.94, 0.06, 0.50), HONEY, "holz", 0.028, fine=True)
    for s in SIDES:
        f = lambda p: cut(box(p, (bx + s * 1.18, 0.20, bz), (0.035, 0.20, 0.22), 0.02), np.maximum(np.hypot(p[:, 1] - 0.0, p[:, 2] - bz) - 0.12, -9), 0.02)
        d.sculpt(f, (vec(bx + s * 1.18 - 0.07, -0.02, bz - 0.26), vec(bx + s * 1.18 + 0.07, 0.42, bz + 0.26)), 0.022, 900, mat("holz"), HONEY, strength=0.4)
    brick(d, (bx, 0.22, bz), (2.36, 0.06, 0.05), HONEY * 0.95, "holz", 0.016)
    for k in range(3):
        c = vec(bx + (k - 1) * 0.955, 0.475, bz)
        tone = [srgb("f58aa0"), srgb("8fd0c4"), srgb("ffd36b")][k]
        f = lambda p: box(p, c, (0.455, 0.048, 0.235), 0.045) - 0.012 * np.exp(-((p[:, 0] - c[0]) ** 2 + (p[:, 2] - c[2]) ** 2) / 0.05)
        d.sculpt(f, (c - vec(0.5, 0.08, 0.28), c + vec(0.5, 0.09, 0.28)), 0.022, 1500, mat("leinen"), tone, reach=0.04)
        for j in range(5):
            [star_patch, heart_patch][j % 2](d, c + vec(-0.32 + 0.16 * j, 0.056, 0.10 * (-1) ** j), [0.035, 0.065][j % 2], MILK, "filz", UP, 0.12)
    d.done()
    d = Ding("Stühle")
    for k, x in enumerate((-12.95, -11.45)):
        chair(d, x, 6.72, [srgb("f58aa0"), srgb("7cc7bd")][k])
    return d.done()


def chair(d, x, z, tint):
    """The back looks to the kitchen."""
    y = 0.49
    f = lambda p: box(p, (x, y, z), (0.255, 0.028, 0.25), 0.026)
    d.sculpt(f, (vec(x - 0.3, y - 0.05, z - 0.3), vec(x + 0.3, y + 0.05, z + 0.3)), 0.02, 900, mat("holz"), HONEY, strength=0.3)
    c = vec(x, y + 0.055, z - 0.01)
    f = lambda p: box(p, c, (0.225, 0.038, 0.22), 0.036)
    d.sculpt(f, (c - 0.27, c + 0.27), 0.022, 900, mat("leinen"), tint, reach=0.03)
    for sx in SIDES:
        for sz in SIDES:
            d.put(tube(np.array([(x + sx * 0.20, y, z + sz * 0.19), (x + sx * 0.225, 0, z + sz * 0.225)], F32), np.array([0.027, 0.019]), 10), mat("holz"), HONEY)
        d.put(tube(spline([(x + sx * 0.215, y, z + 0.215), (x + sx * 0.215, 0.80, z + 0.25), (x + sx * 0.20, 1.02, z + 0.29)], 10), 0.022, 9), mat("holz"), HONEY)
    q = vec(x, 0.93, z + 0.275)
    lean = turned(0.12, 0, 0)
    g = np.arange(64) * 2 * np.pi / 64
    wide = np.stack([np.sign(np.cos(g)) * np.abs(np.cos(g)) ** 0.5 * 0.235, np.sign(np.sin(g)) * np.abs(np.sin(g)) ** 0.7 * 0.115 + 0.03 * np.cos(2 * g) * (np.sin(g) > 0)], 1)
    for s in SIDES:
        face = np.diag(vec(1, 1, s)) @ lean
        patch(d, q, wide, 0.018, tint, "anstrich", face)
        heart_patch(d, q + vec(0, 0.0, 0.016 * s) @ lean, 0.13, MILK, "filz", face, 0.12)
    for k in range(3):
        d.put(tube(np.array([(x + (k - 1) * 0.11, y + 0.02, z + 0.222), (x + (k - 1) * 0.11, 0.84, z + 0.262)], F32), 0.012, 7), mat("holz"), HONEY)


def lamps():
    """Lamps like upside-down flowers, one petal for every colour"""
    for i, x in enumerate((-12.95, -11.45)):
        top = vec(x, 5.0, TZ)
        d = Ding(f"Lampe.{i}", top)
        d.put(tube(np.array([top, (x, 3.33, TZ)], F32), 0.009, 7), mat("filz"), srgb("fff0d6"))
        lathe(d, (x, 3.27, TZ), [(0.050, 0), (0.055, 0.02), (0.030, 0.07), (0.012, 0.10), (0.001, 0.11)], HONEY, "holz", 20)
        for ring, (count, r, drop) in enumerate([(6, 0.40, 0.30), (6, 0.31, 0.235)]):
            for k in range(count):
                a = (k + 0.5 * ring) * 2 * np.pi / count
                w = np.linspace(0, 1, 12)
                h = np.linspace(-1, 1, 9)
                W, H = np.meshgrid(w, h, indexing="ij")
                wide = np.sin(np.pi * np.clip(W, 0.04, 0.93) ** 0.80) ** 0.75 * r * 0.52
                far = r * (0.10 + 0.95 * np.sin(W * np.pi * 0.52))
                y = 3.30 - drop * (W**1.55) - 0.05 * H**2 * W + 0.02 * ring
                q = np.stack([far, y, H * wide], -1).reshape(-1, 3) @ turned(0, a, 0) + vec(x, 0, TZ)
                tone = RAINBOW[(k + i * 3) % 6] if ring == 0 else blend(RAINBOW[(k + 2) % 6][None], srgb("fff3df"), np.array([0.5]))[0]
                c = blend(np.repeat(tone[None], W.size, 0) * 0.96, srgb("fff3d8"), 0.55 * step(0.45, 0.0, W.ravel()))
                out = np.array([np.cos(a), 0.8, -np.sin(a)])
                cloth(d, "papier", q.reshape(12, 9, 3), c, out, 0.007)
        d.put(egg_mesh((x, 3.13, TZ), (0.088, 0.105, 0.088), 20, 13), mat("licht"), srgb("ffe9b8"))
        d.done()


# --- kitchen --------------------------------------------------------------------------

BACK = EX - 0.09
FRONT_X = -8.61


def front(d, z, w, y, h, tint, handle=1, heart=True, x=FRONT_X, out=-1):
    """A shaker front that looks along x. `handle` tells the side of the knob."""
    n = look_to((out, 0, 0))
    at = vec(x, y, z)
    brick(d, at, (0.030, h - 0.016, w - 0.016), tint * 0.93, "anstrich", 0.010)
    for s in SIDES:
        brick(d, at + vec(out * 0.016, 0, s * (w / 2 - 0.055)), (0.022, h - 0.016, 0.092), tint, "anstrich", 0.009)
        brick(d, at + vec(out * 0.016, s * (h / 2 - 0.055), 0), (0.022, 0.092, w - 0.18), tint, "anstrich", 0.009)
    if heart and h > 0.35:
        heart_patch(d, at + vec(out * 0.013, 0.02, 0), min(0.17, w * 0.36), blend(tint[None], srgb("e9808f"), np.array([0.75]))[0], "anstrich", n, 0.12)
    if handle:
        q = at + vec(out * 0.030, (h / 2 - 0.13) * (1 if y < 1.2 else -1), handle * (w / 2 - 0.055))
        pompom(d, q + vec(out * 0.018, 0, 0), 0.023, BRASS, "lack")
        d.put(tube(np.array([q, q + vec(out * 0.016, 0, 0)], F32), 0.010, 7), mat("lack"), BRASS)


def pan(d, at, r, long, tint=COPPER):
    """Hangs flat against the wall and looks to -x"""
    at = vec(*at)
    n = np.array([(0, 0, 1), (-1, 0, 0), (0, -1, 0)], F32)
    lathe(d, at, [(0.001, 0.0), (r, 0.0), (r * 1.10, 0.055), (r * 1.03, 0.055), (r * 0.94, 0.012), (0.001, 0.012)], tint, "lack", 30, n)
    d.put(tube(np.array([at + vec(-0.035, r, 0), at + vec(-0.030, r + long, 0)], F32), np.array([0.012, 0.016]), 8), mat("holz"), WALNUT)


def jar(d, at, r, h, content, lid=ROSE):
    at = vec(*at)
    lathe(d, at, [(0.001, 0.004), (r * 0.92, 0.004), (r * 0.94, h * 0.72), (0.001, h * 0.74)], content, "filz", 18)
    lathe(d, at, [(0.001, 0), (r, 0), (r * 1.02, h * 0.10), (r * 1.02, h * 0.78), (r * 0.80, h * 0.86), (r * 0.80, h * 0.90)], srgb("ffffff"), "glas", 20)
    lathe(d, at + vec(0, h * 0.86, 0), [(0.001, 0), (r * 0.94, 0), (r * 1.0, h * 0.05), (r * 0.90, h * 0.13), (0.001, h * 0.15)], lid, "filz", 20, wave=lambda a: 0.03 * np.cos(12 * a))


def kitchen_wall():
    d = Ding("Kuechenzeile")
    rng = np.random.default_rng(44)
    z0, z1 = 7.58, 12.40
    y0, work = 0.10, 0.95
    base0, base1 = 8.52, 11.42
    mid = (FRONT_X + BACK) / 2
    brick(d, (mid + 0.05, 0.05, (z0 + z1) / 2), (BACK - FRONT_X - 0.14, 0.10, z1 - z0), srgb("d9bfa2"), "holz", 0.01)
    # Lower cupboards
    brick(d, (mid + 0.02, (y0 + work - 0.05) / 2, (base0 + base1) / 2), (BACK - FRONT_X - 0.03, work - 0.05 - y0, base1 - base0), CREAM_ * 0.96, "anstrich", 0.012)
    tones = [srgb("bfe0cf"), CREAM_, srgb("bfe0cf"), CREAM_, srgb("bfe0cf")]
    wide = (base1 - base0) / 5
    for k in range(5):
        z = base0 + (k + 0.5) * wide
        if k in (0, 4):
            for j in range(3):
                front(d, z, wide, y0 + 0.13 + 0.268 * j, 0.262, tones[k], 0, False)
                pompom(d, (FRONT_X - 0.045, y0 + 0.13 + 0.268 * j, z), 0.024, BRASS, "lack")
        else:
            front(d, z, wide, (y0 + work - 0.05) / 2, work - 0.06 - y0, tones[k], 1 if k % 2 else -1)
    # Worktop with a sink. It lies so far in front that Leonie reaches it.
    brick(d, (mid - 0.02, work - 0.025, (base0 + base1) / 2), (BACK - FRONT_X + 0.05, 0.055, base1 - base0), HONEY, "quer", 0.018, fine=True)
    sx, sz = -8.29, 10.0
    f = lambda p: cut(box(p, (sx - 0.02, work - 0.05, sz), (0.32, 0.14, 0.40), 0.06), box(p, (sx, work + 0.03, sz), (0.25, 0.17, 0.33), 0.06), 0.02)
    d.sculpt(f, (vec(sx - 0.40, work - 0.22, sz - 0.46), vec(sx + 0.36, work + 0.14, sz + 0.46)), 0.022, 4200, mat("glasur"), srgb("fffaf0"), reach=0.08)
    v, u = grid(12, 16)
    cloth(d, "wasser", np.stack([sx + (u - 0.5) * 0.46, np.full(u.shape, work + 0.030), sz + (v - 0.5) * 0.62], -1), srgb("bfe9f7"), (0, 1, 0), 0)
    for k in range(26):
        a, far = k * 2.4, 0.22 * np.sqrt(k / 26)
        pompom(d, (sx + 0.03 + far * np.cos(a) * 0.9, work + 0.040 + 0.012 * rng.random(), sz - 0.12 + far * np.sin(a)), rng.uniform(0.022, 0.045), srgb("fdfdff"), "wolke")
    # The water falls from the same point as JETS[2] in src/wash.rs.
    tap, out = vec(sx + 0.31, work, sz), vec(-8.47, 1.095, sz)
    d.put(tube(spline([tap, tap + vec(0, 0.24, 0), tap + vec(-0.08, 0.37, 0), out + vec(0.20, 0.23, 0), out + vec(0.05, 0.15, 0), out], 30), 0.018, 10), mat("lack"), BRASS)
    for s in SIDES:
        lathe(d, tap + vec(0, 0, s * 0.11), [(0.001, 0), (0.024, 0), (0.018, 0.04), (0.030, 0.055), (0.030, 0.07), (0.001, 0.075)], [srgb("66b0e4"), ROSE][s > 0], "lack", 16)
    duck = vec(sx + 0.05, work + 0.055, sz + 0.22)
    d.put(egg_mesh(duck, (0.055, 0.040, 0.045), 14, 9), mat("lack"), srgb("ffd84f"))
    d.put(egg_mesh(duck + vec(-0.035, 0.055, 0), (0.034, 0.034, 0.032), 14, 9), mat("lack"), srgb("ffd84f"))
    d.put(egg_mesh(duck + vec(-0.070, 0.050, 0), (0.016, 0.007, 0.014), 9, 6), mat("lack"), srgb("ff8a3c"))
    for s in SIDES:
        pompom(d, duck + vec(-0.055, 0.066, s * 0.018), 0.0055, INK, "lack")
    # Dishes dry beside the sink, jars and bread stand along the wall.
    for k in range(4):
        q = vec(sx + 0.02, work + 0.115, sz + 0.52 + 0.045 * k)
        turn = np.array([(1, 0, 0), (0, 0.17, 0.985), (0, -0.985, 0.17)], F32)
        lathe(d, q, [(0.001, 0), (0.07, 0), (0.115, 0.016), (0.110, 0.020), (0.001, 0.010)], [srgb("ff9fb4"), srgb("fff8ec"), srgb("8fd0c4"), srgb("ffd36b")][k], "glasur", 24, turn)
    brick(d, (sx + 0.02, work + 0.010, sz + 0.60), (0.30, 0.02, 0.28), HONEY, "holz", 0.008)
    for k, (z, r, h, tone, lid) in enumerate([(8.66, 0.070, 0.24, "f0d6a0", ROSE), (8.83, 0.060, 0.19, "c98b5a", TEAL), (8.98, 0.052, 0.15, "ffc27a", GOLD), (11.28, 0.060, 0.20, "f7e6c8", TEAL)]):
        jar(d, (BACK - 0.16, work, z), r, h, srgb(tone), lid)
    pot(d, (BACK - 0.17, work, 9.30), 0.075, 0.12, CORAL, band=MILK)
    bushel(d, (BACK - 0.17, work + 0.18, 9.30), (0.13, 0.10, 0.13), 90, rng, 0.07)
    toaster = vec(-8.10, work + 0.10, 11.02)
    brick(d, toaster, (0.20, 0.19, 0.30), srgb("f58aa0"), "lack", 0.05, fine=True)
    for s in SIDES:
        brick(d, toaster + vec(s * 0.045, 0.12, 0), (0.028, 0.10, 0.17), srgb("e9b374"), "filz", 0.012)
    heart_patch(d, toaster + vec(-0.10, 0, 0), 0.08, MILK, "lack", WEST, 0.12)
    # Open shelf and rail between the tall cupboards
    for z, long in [((base0 + base1) / 2, base1 - base0 - 0.02)]:
        brick(d, (BACK - 0.14, 1.93, z), (0.30, 0.045, long), HONEY, "quer", 0.014)
        d.put(tube(np.linspace((BACK - 0.05, 1.73, z - long / 2 + 0.05), (BACK - 0.05, 1.73, z + long / 2 - 0.05), 8).astype(F32), 0.013, 9), mat("lack"), BRASS)
    for z, r, long in [(9.02, 0.105, 0.17), (9.34, 0.085, 0.16), (10.62, 0.095, 0.17), (10.92, 0.075, 0.15)]:
        pan(d, (BACK - 0.05, 1.70 - long - r, z), r, long)
    for k in range(5):
        z = 9.62 + 0.17 * k
        d.put(tube(np.array([(BACK - 0.06, 1.72, z), (BACK - 0.06, 1.46, z)], F32), 0.008, 6), mat("holz"), [HONEY, WALNUT][k % 2])
        d.put(egg_mesh((BACK - 0.06, 1.42, z), (0.012, 0.050, 0.030), 12, 7), mat("holz"), [HONEY, WALNUT][k % 2])
    # Upper cupboards, two of them open with dishes
    top0, top1 = 1.955, 2.80
    for k in range(5):
        z = base0 + (k + 0.5) * wide
        if k in (1, 3):
            brick(d, (BACK - 0.02, (top0 + top1) / 2, z), (0.03, top1 - top0, wide), srgb("bfe0cf"), "anstrich", 0.004)
            brick(d, (BACK - 0.17, 2.37, z), (0.32, 0.03, wide), HONEY, "quer", 0.010)
            for j in range(3):
                q = z + (j - 1) * 0.18
                for h in range(3):
                    lathe(d, (BACK - 0.17, 1.957 + 0.016 * h, q), [(0.001, 0), (0.05, 0), (0.080, 0.018), (0.076, 0.022), (0.001, 0.010)], RAINBOW[(j + h + k) % 6], "glasur", 18)
                cup(d, (BACK - 0.17, 2.388, q), RAINBOW[(j * 2 + k) % 6], 1.0, handle=-1.57)
                lathe(d, (BACK - 0.17, 2.55, q), [(0.001, 0), (0.001, 0.001)], MILK, "glasur", 6)
        else:
            brick(d, (BACK - 0.17, (top0 + top1) / 2, z), (0.33, top1 - top0, wide), CREAM_ * 0.96, "anstrich", 0.010)
            front(d, z, wide, (top0 + top1) / 2, top1 - top0 - 0.01, [srgb("bfe0cf"), CREAM_][k % 4 == 2], 1 if k < 3 else -1, x=BACK - 0.35)
    brick(d, (BACK - 0.19, 2.825, (base0 + base1) / 2), (0.40, 0.05, base1 - base0), CREAM_, "anstrich", 0.02)
    # Oven column
    z, w = 8.05, 0.94
    brick(d, (mid + 0.02, 1.48, z), (BACK - FRONT_X - 0.03, 2.76, w), CREAM_ * 0.96, "anstrich", 0.02, fine=True)
    front(d, z, w, 0.42, 0.62, srgb("bfe0cf"), 1)
    front(d, z, w, 2.44, 0.78, srgb("bfe0cf"), 1)
    oven = vec(FRONT_X - 0.005, 1.36, z)
    brick(d, oven, (0.075, 1.12, w - 0.05), srgb("f58aa0"), "lack", 0.035, fine=True)
    v, u = grid(14, 18)
    glow = blend(np.repeat(srgb("b5532a")[None], u.size, 0), srgb("ffc56b"), step(0.75, 0.0, np.hypot((u.ravel() - 0.5) * 1.3, (v.ravel() - 0.35) * 1.5)))
    cloth(d, "himmel", np.stack([np.full(u.shape, oven[0] - 0.040), oven[1] - 0.17 + (v - 0.5) * 0.46, z + (u - 0.5) * 0.62], -1), glow, (-1, 0, 0), 0)
    f = lambda p: cut(box(p, oven + vec(-0.045, -0.17, 0), (0.016, 0.30, 0.39), 0.015), box(p, oven + vec(-0.045, -0.17, 0), (0.05, 0.22, 0.30), 0.06), 0.01)
    d.sculpt(f, (oven + vec(-0.08, -0.50, -0.42), oven + vec(-0.01, 0.16, 0.42)), 0.014, 1500, mat("lack"), srgb("fff1dc"), strength=0.3, reach=0.02)
    film = lambda pts, tone, depth: patch(d, oven + vec(-0.0405 - depth, -0.17, 0), np.asarray(pts, F32), 0.001, tone, "himmel", WEST)
    film([(-0.15, -0.16), (0.15, -0.16), (0.14, -0.01), (-0.14, -0.01)], srgb("d97f3e"), 0.001)
    for k in range(6):
        film(ellipse(-0.125 + 0.05 * k, 0.005 + 0.012 * (k % 2), 0.040, 0.046, 16), srgb("ffb65e"), 0.0015)
    film([(-0.24, -0.18), (0.24, -0.18), (0.24, -0.165), (-0.24, -0.165)], srgb("7a3a22"), 0.002)
    d.put(tube(np.linspace(oven + vec(-0.095, 0.155, -0.33), oven + vec(-0.095, 0.155, 0.33), 6).astype(F32), 0.016, 9), mat("lack"), BRASS)
    for s in SIDES:
        d.put(tube(np.array([oven + vec(-0.05, 0.155, s * 0.30), oven + vec(-0.095, 0.155, s * 0.30)], F32), 0.011, 7), mat("lack"), BRASS)
    for k in range(4):
        q = oven + vec(-0.040, 0.36, (k - 1.5) * 0.20)
        lathe(d, q, [(0.001, 0), (0.045, 0), (0.040, 0.030), (0.001, 0.034)], [srgb("fff1dc"), SUN, srgb("fff1dc"), TEAL][k], "lack", 20, np.array([(0, 0, 1), (-1, 0, 0), (0, -1, 0)], F32))
        brick(d, q + vec(-0.036, 0.018, 0), (0.006, 0.030, 0.008), INK, "lack", 0.002)
    # Fridge with rounded shoulders, letters and drawings
    z = 11.90
    c = vec(mid + 0.0, 1.16, z)
    f = lambda p: box(p, c, (0.455, 1.10, 0.445), 0.12)
    d.sculpt(f, (c - vec(0.5, 1.15, 0.5), c + vec(0.5, 1.15, 0.5)), 0.045, 3600, mat("lack"), srgb("8fd8cf"), reach=0.05, strength=0.25)
    x = c[0] - 0.455
    d.put(tube(np.linspace((x - 0.001, 1.58, z - 0.435), (x - 0.001, 1.58, z + 0.435), 6).astype(F32), 0.010, 6), mat("lack"), srgb("5fa9a4"))
    for y, h in [(1.80, 0.26), (1.22, 0.44)]:
        d.put(tube(np.array([(x - 0.055, y - h / 2, z - 0.33), (x - 0.055, y + h / 2, z - 0.33)], F32), 0.017, 9), mat("lack"), BRASS)
        for s in SIDES:
            d.put(tube(np.array([(x - 0.055, y + s * h / 2 * 0.86, z - 0.33), (x + 0.02, y + s * h / 2 * 0.86, z - 0.33)], F32), 0.011, 7), mat("lack"), BRASS)
    from raum import drawing

    for k, (y, q, a) in enumerate([(1.28, 0.10, 0.06), (0.90, 0.16, -0.08), (0.92, -0.16, 0.05), (1.88, 0.14, -0.05)]):
        turn = turned(0, 0, a) @ WEST
        at = vec(x - 0.004, y, z + q)
        brick(d, at, (0.24, 0.29, 0.006), MILK, "papier", 0.002, turn)

        def put(points, color, level=1, name="papier"):
            p = np.asarray(points, F32) * 0.72
            n = len(p)
            v = np.concatenate([np.concatenate([p, p.mean(0)[None]]), np.full((n + 1, 1), 0.003 + 0.0015 * level)], 1)
            j = np.arange(n)
            t = np.stack([np.full(n, n), j, (j + 1) % n], 1)
            if (p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1]).sum() < 0:
                t = t[:, ::-1]
            d.put(moved((v.astype(F32), t, np.tile(vec(0, 0, 1), (n + 1, 1))), at, turn), mat(name), color)

        drawing(put, 0.24, 0.29, (k + 1) % 5)
        [heart_patch, star_patch][k % 2](d, at + vec(0, 0.135, 0.004) @ turn, [0.045, 0.026][k % 2], RAINBOW[k], "lack", turn, 0.3)
    for k in range(7):
        pompom(d, (x - 0.006, 0.42 + 0.05 * np.sin(k * 2.0), z - 0.30 + 0.10 * k), 0.022, RAINBOW[k % 6], "lack")
    woven(d, (mid - 0.05, 2.262, z), 0.24, 0.22, srgb("d9a566"), rows=6, posts=20)
    for k in range(7):
        a = k * 2.4
        pompom(d, (mid - 0.05 + 0.12 * np.cos(a), 2.50, z + 0.12 * np.sin(a)), 0.062, [srgb("ffe2b5"), srgb("e9b374")][k % 2], "filz")
    return d.done()


PX, PZ = -11.31, 10.05


def peninsula():
    d = Ding("Kochinsel")
    rng = np.random.default_rng(45)
    w, l, h = 1.48, 4.78, 0.97
    brick(d, (PX, 0.05, PZ), (w - 0.16, 0.10, l - 0.12), srgb("d9bfa2"), "holz", 0.01)
    brick(d, (PX, 0.49, PZ), (w - 0.05, 0.82, l - 0.04), CREAM_ * 0.95, "anstrich", 0.015)
    brick(d, (PX, h - 0.032, PZ), (w + 0.09, 0.064, l + 0.08), HONEY, "quer", 0.028, fine=True)
    # Doors to the cook, open shelves with baskets to the table side
    n = 6
    wide = l / n
    for k in range(n):
        z = PZ - l / 2 + (k + 0.5) * wide
        tint = [srgb("bfe0cf"), CREAM_, srgb("ffd9c8")][k % 3]
        front(d, z, wide, 0.50, 0.78, tint, 1 if k % 2 else -1, x=PX + w / 2 - 0.02, out=1)
        if k % 2 == 0:
            front(d, z, wide, 0.50, 0.78, tint, 1, x=PX - w / 2 + 0.02, out=-1)
        else:
            brick(d, (PX - w / 2 + 0.03, 0.50, z), (0.02, 0.76, wide - 0.05), srgb("c79a72"), "holz", 0.004)
            brick(d, (PX - w / 2 - 0.02, 0.50, z), (0.12, 0.030, wide - 0.05), HONEY, "quer", 0.01)
            brick(d, (PX - w / 2 - 0.02, 0.115, z), (0.12, 0.030, wide - 0.05), HONEY, "quer", 0.01)
            for s in SIDES:
                brick(d, (PX - w / 2 - 0.02, 0.50, z + s * (wide / 2 - 0.035)), (0.12, 0.78, 0.04), CREAM_, "anstrich", 0.01)
            for y in (0.13, 0.515):
                for j in range(5):
                    q = (PX - w / 2 - 0.01, y + 0.075, z + (j - 2) * 0.125)
                    [lambda: d.put(egg_mesh(q, (0.05, 0.062, 0.055), 14, 9), mat("filz"), [srgb("ff9c38"), srgb("e35d43"), srgb("a6cf4b")][(j + k) % 3]), lambda: lathe(d, vec(*q) - vec(0, 0.075, 0), [(0.001, 0), (0.045, 0), (0.048, 0.10), (0.022, 0.14), (0.022, 0.19), (0.001, 0.19)], RAINBOW[(j + k) % 6], "glasur", 14)][int(y > 0.4)]()
    # Children's drawings on both ends
    from raum import drawing

    for s in SIDES:
        turn = SOUTH if s > 0 else NORTH
        for k in range(3):
            at = vec(PX + (k - 1) * 0.45, 0.50 + 0.03 * (-1) ** k, PZ + s * (l / 2 - 0.018))
            tilt = turned(0, 0, 0.07 * (k - 1)) @ turn
            brick(d, at, (0.36, 0.44, 0.008), MILK, "papier", 0.002, tilt)

            def put(points, color, level=1, name="papier"):
                p = np.asarray(points, F32) * 1.05
                m = len(p)
                v = np.concatenate([np.concatenate([p, p.mean(0)[None]]), np.full((m + 1, 1), 0.004 + 0.002 * level)], 1)
                j = np.arange(m)
                t = np.stack([np.full(m, m), j, (j + 1) % m], 1)
                if (p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1]).sum() < 0:
                    t = t[:, ::-1]
                d.put(moved((v.astype(F32), t, np.tile(vec(0, 0, 1), (m + 1, 1))), at, tilt), mat(name), color)

            drawing(put, 0.36, 0.44, (k * 2 + (s > 0)) % 5)
            for dx in SIDES:
                brick(d, at + vec(dx * 0.13, 0.215, 0.005) @ tilt, (0.09, 0.028, 0.003), RAINBOW[(k + (dx > 0)) % 6], "papier", 0.001, turned(0, 0, dx * 0.5) @ tilt)
    # Hob with four rings
    hx, hz = PX, 10.87
    brick(d, (hx, h + 0.004, hz), (1.12, 0.022, 1.20), srgb("54445c"), "lack", 0.010, fine=True)
    a = np.linspace(0, 2 * np.pi, 41)
    for sx in SIDES:
        for sz in SIDES:
            q = vec(hx + sx * 0.29, h + 0.018, hz + sz * 0.30)
            for r in (0.19, 0.12):
                hot = sx < 0 and sz < 0 or sx > 0 and sz > 0
                d.put(tube((q + np.stack([r * np.cos(a), 0 * a, r * np.sin(a)], 1)).astype(F32), 0.007, 5), mat("himmel" if hot else "lack"), srgb("ff8a4a") if hot else srgb("8a7690"))
    # Soup pot (its lid is a node of its own) and a pan with pancakes
    q = vec(hx - 0.29, h + 0.024, hz - 0.30)
    lathe(d, q, [(0.001, 0), (0.175, 0), (0.190, 0.02), (0.192, 0.20), (0.202, 0.205), (0.202, 0.215), (0.180, 0.215), (0.178, 0.17), (0.001, 0.165)], srgb("e2475c"), "lack", 38)
    for s in SIDES:
        b = np.linspace(-1.3, 1.3, 11)
        d.put(tube((q + np.stack([0.045 * np.sin(b) * 1.4, 0.165 + 0 * b, s * (0.185 + 0.055 * np.cos(b))], 1)).astype(F32), 0.013, 8), mat("lack"), BRASS)
    for k in range(10):
        g = k * np.pi / 5
        heart_patch(d, q + vec(0.189 * np.sin(g), 0.095, 0.189 * np.cos(g)), 0.055, MILK, "lack", look_to((np.sin(g), 0, np.cos(g))), 0.12)
    p_ = vec(hx + 0.29, h + 0.024, hz + 0.30)
    lathe(d, p_, [(0.001, 0), (0.165, 0), (0.200, 0.045), (0.192, 0.047), (0.158, 0.010), (0.001, 0.010)], COPPER, "lack", 34)
    d.put(tube(np.array([p_ + vec(0.14, 0.040, 0.13), p_ + vec(0.33, 0.075, 0.28)], F32), np.array([0.014, 0.020]), 9), mat("holz"), WALNUT)
    lathe(d, p_ + vec(0, 0.010, 0), [(0.001, 0), (0.12, 0), (0.135, 0.010), (0.12, 0.020), (0.001, 0.022)], srgb("e8ad5e"), "filz", 28, wave=lambda b: 0.03 * np.cos(4 * b))
    e = Ding("Topfdeckel", q + vec(0, 0.215, 0))
    lathe(e, q + vec(0, 0.215, 0), [(0.198, 0), (0.200, 0.010), (0.150, 0.040), (0.060, 0.060), (0.001, 0.064)], srgb("e2475c"), "lack", 38)
    pompom(e, q + vec(0, 0.30, 0), 0.028, BRASS, "lack")
    e.done()
    # Chopping board with vegetables
    b = vec(PX + 0.18, h, 9.42)
    turn = turned(0, 0.18, 0)
    brick(d, b + vec(0, 0.014, 0), (0.62, 0.028, 0.42), WALNUT * 1.15, "holz", 0.012, turn, fine=True)
    for k in range(3):
        o = vec(-0.20 + 0.08 * k, 0.055, -0.05 + 0.03 * k) @ turn
        line = np.array([b + o, b + o + vec(0.03, 0, 0.17) @ turn], F32)
        d.put(tube(np.linspace(*line, 6).astype(F32), np.array([0.030, 0.031, 0.027, 0.021, 0.014, 0.004]), 10), mat("filz"), srgb("ff8b3a"))
        for j in range(4):
            g = j * 1.6
            d.put(tube(np.array([line[0], line[0] + vec(0.025 * np.cos(g), 0.018 * np.sin(g), -0.085) @ turn], F32), 0.006, 5), mat("filz"), LEAF[1])
    for k in range(7):
        o = vec(0.06 + 0.035 * k, 0.040, 0.10 + 0.012 * np.sin(k * 2.0)) @ turn
        lathe(d, b + o - vec(0, 0.010, 0), [(0.001, 0), (0.028, 0), (0.028, 0.012), (0.001, 0.012)], srgb("ffa04f"), "filz", 14, turned(0.3, 0, 0.5))
    for k in range(3):
        apple(d, b + vec(0.10 + 0.10 * k, 0.074, -0.10) @ turn, 0.050, srgb("e8283f"))
    for k in range(3):
        d.put(moved(egg_mesh((0, 0, 0), (0.036, 0.110, 0.036), 14, 9), b + vec(-0.42, 0.036, -0.02 + 0.085 * k), turned(1.50, 0.25 * k, 0)), mat("filz"), srgb("5fae55"))
    # Bread, flour, a bowl of dough
    r_ = vec(PX - 0.42, h, 9.30)
    f = lambda p: box(p, r_ + vec(0, 0.085, 0), (0.10, 0.075, 0.20), 0.072) + 0.012 * np.cos((p[:, 2] - r_[2] + 0.5 * (p[:, 0] - r_[0])) * 52) * step(r_[1] + 0.08, r_[1] + 0.13, p[:, 1])
    d.sculpt(f, (r_ - vec(0.16, 0.01, 0.26), r_ + vec(0.16, 0.20, 0.26)), 0.016, 2200, mat("filz"), lambda v, n: blend(np.repeat(srgb("c97e3f")[None], len(v), 0), srgb("ffdca0"), step(0.0, -0.8, np.cos((v[:, 2] - r_[2] + 0.5 * (v[:, 0] - r_[0])) * 52)) * step(0.06, 0.12, v[:, 1] - r_[1])), reach=0.04)
    fruit_bowl(d, (PX - 0.08, h, 8.42), 0.33, srgb("5b8fd0"))
    m = vec(PX + 0.40, h, 11.93)
    lathe(d, m, [(0.001, 0), (0.08, 0), (0.10, 0.02), (0.165, 0.12), (0.175, 0.135), (0.166, 0.138), (0.14, 0.09), (0.001, 0.080)], srgb("ffd36b"), "glasur", 32)
    lathe(d, m + vec(0, 0.080, 0), [(0.140, 0), (0.10, 0.035), (0.03, 0.050), (0.001, 0.050)], srgb("ffefcf"), "filz", 26, wave=lambda b: 0.05 * np.sin(3 * b))
    d.put(tube(np.array([m + vec(0.02, 0.10, 0.0), m + vec(-0.16, 0.34, 0.08)], F32), np.array([0.018, 0.013]), 8), mat("holz"), HONEY)
    cook = vec(PX - 0.34, h, 11.98)
    picture_book(d, cook, -0.25)
    return d.done()


def herbs():
    """A ladder of herbs by the window side of the kitchen"""
    rng = np.random.default_rng(46)
    d = Ding("Kraeuter")
    x, z = WX + 0.34, 10.66
    for s in SIDES:
        d.put(tube(np.array([(x + 0.20, 0, z + s * 0.36), (x - 0.18, 1.52, z + s * 0.33)], F32), 0.022, 9), mat("holz"), HONEY)
    for k, (y, wide) in enumerate([(0.28, 0.40), (0.76, 0.30), (1.24, 0.22)]):
        q = x + 0.14 - y * 0.20
        brick(d, (q - 0.02, y, z), (wide, 0.03, 0.78), HONEY, "quer", 0.012)
        for j in range(3):
            p = vec(q - 0.02, y + 0.015, z + (j - 1) * 0.245)
            tint = [CORAL, srgb("fff1dc"), TEAL, SUN][(j + k) % 4]
            pot(d, p, 0.080, 0.13, tint, band=[MILK, ROSE][(j + k) % 4 == 1])
            bushel(d, p + vec(0, 0.20, 0), (0.12, 0.10, 0.12), 70, rng, [0.05, 0.075, 0.06][(j * 2 + k) % 3])
            if (j + k) % 2 == 0:
                bunch(d, p + vec(0, 0.13, 0), 6, rng, 0.18, 0.035, spread=0.08)
    d.done()
    d = Ding("Kuechenlaeufer")
    runner(d, -10.20, 8.35, -9.05, 11.55, srgb("4f9fa3"))
    return d.done()


# --- hall, pantry, entrance --------------------------------------------------------------


def corridors():
    d = Ding("Flurlaeufer")
    runner(d, -7.15, 5.36, -0.42, 6.62, srgb("c94862"))
    runner(d, -14.86, 13.05, -13.50, 16.70, srgb("4a7fa8"))
    d.done()
    # Bows and ribbons above the door of Leonie's room
    d = Ding("Baender")
    x0, z = -1.9, HALL + 0.17
    n = 26
    a = np.linspace(0, 1, n)
    line = np.stack([x0 - 1.15 + 2.3 * a, 3.06 - 0.30 * np.sin(np.pi * a) ** 1.0 * 0.9, np.full(n, z)], 1).astype(F32)
    d.put(tube(line, 0.006, 6), mat("filz"), MILK)
    for k in range(9):
        q = line[int((k + 0.5) / 9 * n)]
        tone = RAINBOW[k % 6]
        tri = [(-0.095, 0.0), (0.095, 0.0), (0.0, -0.20)]
        patch(d, q, np.array(tri, F32), 0.006, tone, "filz", SOUTH)
        [heart_patch, star_patch][k % 2](d, q + vec(0, -0.065, 0.006), [0.07, 0.034][k % 2], MILK, "filz", SOUTH, 0.12)
    d.done()
    # Felt butterflies fly along the wall towards the living room.
    d = Ding("Flurfalter")
    for k in range(6):
        x = -3.35 - 0.72 * k
        y = 1.66 + 0.16 * np.sin(k * 1.7)
        s = 0.21 - 0.015 * (k % 3)
        for side in SIDES:
            for g, far, rx, ry, tone in [(0.70, 0.60, 0.58, 0.40, PAINTS[k % 6]), (-0.75, 0.45, 0.42, 0.30, PAINTS[(k + 2) % 6])]:
                out = ellipse(far, 0, rx, ry, 22) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])
                lift = 0.5
                turn = np.array([(side * np.cos(lift), 0, np.sin(lift)), (0, 1, 0), (0, 0, 0)], F32)
                turn[2] = np.cross(turn[0], turn[1]) * side
                patch(d, (x, y, HALL + 0.12), out * s, 0.05 * s, tone, "filz", turn)
                inn = ellipse(far * 1.05, 0, rx * 0.45, ry * 0.45, 16) @ np.array([(np.cos(g), np.sin(g)), (-np.sin(g), np.cos(g))])
                patch(d, vec(x, y, HALL + 0.12) + turn[2] * 0.045 * s, inn * s, 0.03 * s, MILK, "filz", turn)
        d.put(egg_mesh((x, y, HALL + 0.125), (0.012, 0.075, 0.014), 10, 8), mat("plüsch"), srgb("6b3f7a"))
    d.done()
    # Small shelf with shoes and a lantern beside the bedroom
    rng = np.random.default_rng(47)
    d = Ding("Flurregal")
    x, z = -0.18, HALL + 0.27
    for y in (0.10, 0.40, 0.72):
        brick(d, (x, y, z), (1.10, 0.035, 0.34), HONEY, "holz", 0.012)
    for s in SIDES:
        brick(d, (x + s * 0.53, 0.38, z), (0.045, 0.74, 0.34), CREAM_, "anstrich", 0.014)
    for k in range(6):
        for s in SIDES:
            p = vec(x - 0.40 + 0.16 * k + s * 0.032, 0.118 + 0.30 * (k % 2), z + 0.02)
            tint = RAINBOW[k]
            f = lambda q: join(egg(q, p + vec(0, 0.030, 0.035), (0.030, 0.032, 0.070)), egg(q, p + vec(0, 0.055, -0.035), (0.028, 0.058, 0.035)), 0.02)
            d.sculpt(f, (p - vec(0.05, 0.01, 0.09), p + vec(0.05, 0.13, 0.12)), 0.012, 420, mat("filz"), tint, strength=0.3)
    lantern(d, (x + 0.34, 0.738, z))
    pot(d, (x - 0.30, 0.738, z), 0.085, 0.13, srgb("66b0e4"), band=MILK)
    bushel(d, (x - 0.30, 0.94, z), (0.15, 0.12, 0.13), 90, rng, 0.08)
    d.done()


def pantry():
    rng = np.random.default_rng(48)
    d = Ding("Vorratsregal")
    x, z, l = -8.03, 14.24, 2.60
    for i in range(4):
        brick(d, (x, 1.30, z + (i - 1.5) * l / 3), (0.66, 2.56, 0.05), CREAM_, "anstrich", 0.014)
    rows = [0.10, 0.62, 1.10, 1.58, 2.06, 2.54]
    for y in rows:
        brick(d, (x, y, z), (0.68, 0.045, l), HONEY, "quer", 0.014)
    foods = [srgb(c) for c in ("f0d6a0", "c98b5a", "e35d43", "a6cf4b", "ffc27a", "b06a9c", "ffd84f")]
    for r in range(5):
        for i in range(3):
            c = z + (i - 1) * l / 3
            kind = (r * 2 + i) % 4
            y = rows[r] + 0.023
            if r == 0:
                woven(d, (x - 0.06, y, c), 0.25, 0.26, srgb("d9a566"), rows=7, posts=18)
                for k in range(8):
                    a = k * 2.4
                    q = vec(x - 0.06 + 0.13 * np.cos(a) * (k > 0), y + 0.27, c + 0.13 * np.sin(a) * (k > 0))
                    [lambda: apple(d, q, 0.075, srgb("e32c3c")), lambda: pompom(d, q, 0.075, srgb("e9b374"), "filz"), lambda: yarn(d, q, 0.08, PAINTS[k % 7])][i]()
            elif kind == 0:
                for k in range(4):
                    jar(d, (x - 0.14, y, c - 0.28 + 0.185 * k), 0.075, 0.26, foods[(k + r + i) % 7], RAINBOW[(k + r) % 6])
            elif kind == 1:
                for k in range(3):
                    h = [0.32, 0.26, 0.30][k]
                    brick(d, (x - 0.12, y + h / 2, c - 0.24 + 0.24 * k), (0.24, h, 0.20), PAINTS[(k + r) % 7], "papier", 0.010)
                    [heart_patch, star_patch][k % 2](d, (x - 0.243, y + h / 2, c - 0.24 + 0.24 * k), [0.11, 0.055][k % 2], MILK, "papier", WEST, 0.05)
            elif kind == 2:
                for k in range(5):
                    lathe(d, (x - 0.16, y, c - 0.30 + 0.15 * k), [(0.001, 0), (0.045, 0), (0.050, 0.03), (0.050, 0.17), (0.020, 0.23), (0.020, 0.30), (0.026, 0.31), (0.001, 0.32)], foods[(k * 2 + r) % 7], "glasur", 16)
            else:
                for k in range(3):
                    lathe(d, (x - 0.12, y, c - 0.24 + 0.24 * k), [(0.001, 0), (0.095, 0), (0.095, 0.17), (0.001, 0.17)], PAINTS[(k * 2 + r + i) % 7], "lack", 22)
                    lathe(d, (x - 0.12, y + 0.17, c - 0.24 + 0.24 * k), [(0.100, 0), (0.100, 0.03), (0.001, 0.035)], MILK, "lack", 22)
    for k, (q, s) in enumerate([(13.35, 0.34), (13.86, 0.28)]):
        brick(d, (x, 2.56 + s / 2, q), (0.42, s, 0.42), PAINTS[k * 2 + 1], "papier", 0.012)
        brick(d, (x, 2.56 + s, q), (0.445, 0.06, 0.445), PAINTS[k * 2 + 1] * 1.08, "papier", 0.012)
        heart_patch(d, (x, 2.60 + s, q), 0.20, MILK, "papier", UP, 0.05)
    woven(d, (x, 2.565, 14.75), 0.24, 0.22, srgb("d9a566"), rows=6, posts=18)
    for k in range(6):
        a = k * 2.4
        yarn(d, vec(x + 0.12 * np.cos(a) * (k > 0), 2.80, 14.75 + 0.12 * np.sin(a) * (k > 0)), 0.085, PAINTS[k])
    d.done()
    d = Ding("Kisten")
    bx, bz = -11.35, 14.94
    for i in range(3):
        y = 0.29 + 0.58 * i
        w = 0.82 - 0.07 * i
        tint = [srgb("d9a066"), srgb("7cc7bd"), srgb("ffcf6b")][i]
        turn = turned(0, 0.07 * (i - 1), 0)
        brick(d, (bx, y, bz), (w, 0.55, w), tint, "holz", 0.02, turn, fine=True)
        for s in SIDES:
            for e in SIDES:
                brick(d, vec(bx, y, bz) + vec(s * (w / 2 - 0.03), 0, e * (w / 2 - 0.03)) @ turn, (0.075, 0.57, 0.075), tint * 1.15, "holz", 0.012, turn)
        for face in (SOUTH, EAST, NORTH, WEST):
            q = vec(bx, y, bz) + face[2] @ turn * (w / 2 + 0.002)
            [heart_patch, star_patch, heart_patch][i](d, q, [0.28, 0.15, 0.24][i], [ROSE, MILK, TEAL][i], "filz", face @ turn, 0.06)
    bear(d, (bx, 1.90, bz), 0.21, srgb("cbb8e8"))
    d.done()


def entrance():
    rng = np.random.default_rng(49)
    d = Ding("Garderobe")
    x, z, l, h = -15.62, 15.92, 1.80, 1.05
    brick(d, (x, 0.56, z), (0.56, 0.86, l - 0.05), HONEY, "holz", 0.025, fine=True)
    brick(d, (x + 0.01, h - 0.03, z), (0.64, 0.06, l), HONEY * 1.05, "quer", 0.025, fine=True)
    for k in range(3):
        q = z + (k - 1) * 0.585
        tone = [srgb("f6a9b2"), srgb("a9d5c4"), srgb("ffd9a0")][k]
        front(d, q, 0.57, 0.56, 0.78, tone, 1, x=x + 0.285, out=1)
    for sx in SIDES:
        for sz in SIDES:
            lathe(d, (x + sx * 0.2, 0, z + sz * 0.78), [(0.001, 0), (0.03, 0), (0.045, 0.14)], HONEY, "holz", 14)
    fruit_bowl(d, (x, h, z - 0.05), 0.19, srgb("ffb3c2"), 7)
    lantern(d, (x - 0.02, h, z + 0.60))
    pot(d, (x - 0.02, h, z - 0.62), 0.10, 0.16, TEAL, band=MILK)
    bushel(d, (x - 0.02, h + 0.24, z - 0.62), (0.17, 0.13, 0.17), 110, rng, 0.09)
    # Pegs with coats, scarves and a small rucksack
    wall_ = WX + 0.09
    brick(d, (wall_ + 0.015, 1.98, z), (0.04, 0.15, 1.75), CREAM_, "anstrich", 0.014)
    for k in range(5):
        q = vec(wall_ + 0.04, 1.97, z - 0.66 + 0.33 * k)
        d.put(tube(np.array([q, q + vec(0.09, 0.02, 0)], F32), 0.014, 8), mat("holz"), HONEY)
        pompom(d, q + vec(0.10, 0.022, 0), 0.024, RAINBOW[k], "lack")
    d.done()
    d = Ding("Jacken")
    for k, (tone, long) in enumerate([("e2475c", 0.62), ("ffc84f", 0.50), ("62b2e6", 0.56), ("63c79f", 0.44)]):
        q = vec(wall_ + 0.10, 1.93, z - 0.66 + 0.33 * (k + (k > 1)))
        c = q - vec(0, long / 2 + 0.02, 0)

        def field(p):
            f = np.clip((q[1] - p[:, 1]) / long, 0, 1)
            wide = 0.085 + 0.075 * f**0.6 + 0.010 * np.sin(p[:, 2] * 70) * f
            e = np.hypot((p[:, 0] - c[0]) / (0.045 + 0.030 * f), (p[:, 2] - c[2]) / wide)
            return np.maximum((e - 1) * 0.05, np.abs(p[:, 1] - c[1]) - long / 2)

        d.sculpt(field, (c - vec(0.12, long / 2 + 0.03, 0.20), c + vec(0.12, long / 2 + 0.03, 0.20)), 0.020, 1500, mat("filz"), srgb(tone), reach=0.05)
        for s in SIDES:
            d.put(tube(spline([c + vec(0.0, long / 2 - 0.05, s * 0.08), c + vec(0.03, long / 2 - 0.20, s * 0.165), c + vec(0.03, long / 2 - 0.40, s * 0.175)], 9), np.linspace(0.042, 0.036, 9), 9), mat("filz"), srgb(tone) * 0.94)
        for j in range(3):
            pompom(d, c + vec(0.064 + 0.010 * j, long * (0.22 - 0.22 * j), 0), 0.013, MILK, "lack")
    return d.done()


def stool():
    """For small feet in front of the sink, a little higher than the one in the bathroom"""
    d = Ding("Kuechentritt")
    x, z, h = -8.80, 10.0, 0.30
    brick(d, (x, h - 0.02, z), (0.33, 0.04, 0.49), HONEY * 1.05, "quer", 0.016, fine=True)
    for s in SIDES:
        brick(d, (x, (h - 0.04) / 2, z + s * 0.205), (0.28, h - 0.04, 0.04), srgb("bfe0cf"), "anstrich", 0.012)
    brick(d, (x + 0.02, 0.16, z), (0.03, 0.13, 0.38), srgb("9fd0b8"), "anstrich", 0.010)
    # Two little footprints show where to stand.
    for s in SIDES:
        patch(d, (x + 0.02, h + 0.001, z + s * 0.075), ellipse(0.0, 0, 0.075, 0.036, 20), 0.008, CORAL, "filz", UP)
        for k in range(4):
            patch(d, (x + 0.112 - 0.006 * abs(k - 1.5), h + 0.001, z + s * 0.075 + (k - 1.5) * 0.020), ellipse(0, 0, 0.012, 0.009, 10), 0.008, CORAL, "filz", UP)
    d.done()


def all_pieces():
    dining()
    lamps()
    kitchen_wall()
    stool()
    peninsula()
    herbs()
    corridors()
    pantry()
    entrance()
