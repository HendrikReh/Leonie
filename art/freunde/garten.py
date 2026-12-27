# Professor Luna, the rabbits, the frog and the Lumies. build.py runs this file.
NIGHT, DUSK, GLOWEYE = srgb("332a52"), srgb("5c4a86"), srgb("7ff0c8")


def mirror(p):
    q = p * vec(1, 1, 1)
    q[:, 0] = np.abs(q[:, 0])
    return q


def luna():
    def head(p):
        q = mirror(p)
        d = egg(p, (0, 0.795, 0.185), (0.345, 0.300, 0.300))
        d = join(d, egg(q, (0.075, 0.700, 0.440), (0.095, 0.072, 0.070)), 0.035)
        return join(d, egg(q, (0.235, 0.735, 0.300), (0.120, 0.105, 0.110)), 0.05)

    def f(p):
        q = mirror(p)
        d = egg(p, (0, 0.330, -0.02), (0.262, 0.330, 0.285))
        d = join(d, egg(p, (0, 0.500, 0.110), (0.200, 0.190, 0.185)), 0.06)
        d = join(d, egg(q, (0.170, 0.165, -0.06), (0.160, 0.185, 0.225)), 0.05)
        d = join(d, head(p), 0.045)
        d = join(d, chain(q, [(0.105, 0.420, 0.190), (0.100, 0.200, 0.255), (0.100, 0.052, 0.285)], [0.080, 0.066, 0.062], 0.03), 0.03)
        d = join(d, egg(q, (0.102, 0.045, 0.325), (0.076, 0.050, 0.085)), 0.02)
        return join(d, egg(q, (0.225, 0.045, 0.150), (0.075, 0.048, 0.120)), 0.03)

    star = lambda p: np.hypot(p[:, 0], p[:, 1] - 0.975)

    def color(p, n=None):
        c = np.repeat(NIGHT[None], len(p), 0)
        c = blend(c, DUSK, 0.65 * step(0.30, 0.55, drift(p, 9, 3.0) * 0.5 + 0.5) * step(0.05, -0.2, p[:, 2]))
        chest = step(0.20, 0.09, np.hypot(p[:, 0], (p[:, 1] - 0.43) / 1.35)) * step(0.16, 0.24, p[:, 2])
        muzzle = step(0.150, 0.095, np.hypot(p[:, 0], (p[:, 1] - 0.690) * 1.35)) * step(0.34, 0.40, p[:, 2])
        paws = step(0.115, 0.080, p[:, 1]) * step(0.14, 0.20, p[:, 2])
        return blend(c, srgb("e9ddf7"), np.maximum.reduce([chest, muzzle, paws * 0.95]))

    d, _ = plush("Luna", f, (vec(-0.46, -0.03, -0.40), vec(0.46, 1.16, 0.56)), color, 3000, 0.050, 0.020, 0.014, 11000, 0.012, seed=31, flow=lambda p, n: np.stack([0.9 * p[:, 0], -0.8 + 0 * p[:, 0], -0.55 * np.sign(p[:, 1] - 0.55)], 1))
    # A crescent on the forehead and half-moon spectacles make a professor.
    moon = lambda p: cut(np.hypot(np.hypot(p[:, 0], p[:, 1] - 0.965), 0) - 0.056, np.hypot(p[:, 0] - 0.030, p[:, 1] - 0.985) - 0.052, 0.004)
    badge = lambda p: np.maximum(moon(p), np.abs(f(p) - 0.010) - 0.007) + 0 * p[:, 0]
    d.sculpt(lambda p: np.maximum(badge(p), 0.2 - p[:, 2]), (vec(-0.09, 0.88, 0.2), vec(0.09, 1.06, 0.52)), 0.005, 700, mats["glatt"], GOLD)
    for s in SIDES:
        a = np.linspace(0, 2 * np.pi, 44)
        c = press(f, [(s * 0.140, 0.800, 0)], 0.040)[0]
        ring_ = np.stack([c[0] + 0.105 * np.cos(a), c[1] + 0.094 * np.sin(a) - 0.004, c[2] + 0.010 - 0.35 * s * 0.105 * np.cos(a) * s * s * np.sign(s) * 0.6], 1)
        d.put(tube(ring_.astype(F32), 0.0075, 7), mats["knopf"], GOLD * 0.9)
        for k in (-1, 0, 1):
            line = spline([(s * 0.140, 0.700 + k * 0.016, 0.470), (s * 0.270, 0.705 + k * 0.045, 0.475), (s * 0.400, 0.690 + k * 0.085, 0.420)], 14)
            d.put(tube(line, np.linspace(0.0040, 0.0012, 14), 5), mats["glatt"], srgb("d9cfee"))
    d.put(tube(spline([(-0.040, 0.806, 0.535), (0, 0.820, 0.545), (0.040, 0.806, 0.535)], 12), 0.0075, 7), mats["knopf"], GOLD * 0.9)
    bead(d, f, 0, 0.735, 0.030, mats["filz"], srgb("ff9fbe"), 0.6, tall=0.72)
    mouth(d, f, 0.672, 0.055, 0.020, NIGHT * 0.7, 0.0042, 0.050)
    # Bow tie with a golden heart
    for s in SIDES:
        wing = lambda p, s=s: egg(p, (s * 0.092, 0.548, 0.335), (0.085, 0.056, 0.030), turned(0, 0, s * 0.18))
        d.sculpt(wing, (vec(s * 0.09 - 0.12, 0.45, 0.26), vec(s * 0.09 + 0.12, 0.65, 0.42)), 0.008, 700, mats["strick"], BERRY, size=0.10)
    gem = lambda p: heart_field(p, (0, 0.548, 0.362), 0.095, 0.024)
    d.sculpt(gem, (vec(-0.08, 0.47, 0.31), vec(0.08, 0.62, 0.42)), 0.005, 700, mats["knopf"], GOLD)
    d.done()
    eyes = Ding("Luna.Augen", (0, 0.800, 0.42))
    for s in SIDES:
        eye(eyes, f, s * 0.140, 0.800, 0.074, mats, iris=GLOWEYE * 0.8, tall=1.06)
    eyes.done()
    for s, side in ((-1, "L"), (1, "R")):
        at = (s * 0.215, 1.010, 0.150)
        shell = lambda p, s=s: rod(p, (s * 0.205, 1.000, 0.150), (s * 0.285, 1.240, 0.150), 0.115, 0.022)
        ear = lambda p, s=s: cut(np.maximum(shell(p), np.abs(p[:, 2] - 0.150) - 0.052), rod(p, (s * 0.212, 1.000, 0.225), (s * 0.276, 1.180, 0.205), 0.075, 0.012), 0.016)
        tint = lambda p, s=s: blend(np.repeat(NIGHT[None], len(p), 0), srgb("f7a8c8"), step(0.186, 0.176, p[:, 2]) * 0 + step(0.012, 0.0, rod(p, (s * 0.212, 1.000, 0.225), (s * 0.276, 1.180, 0.205), 0.080, 0.014)))
        d, _ = plush(f"Luna.Ohr.{side}", ear, (vec(s * 0.24 - 0.17, 0.88, 0.02), vec(s * 0.24 + 0.17, 1.30, 0.30)), tint, 260, 0.040, 0.016, 0.012, 1400, 0.009, seed=33, flow=lambda p, n: np.stack([0 * p[:, 0], 1 + 0 * p[:, 0], 0 * p[:, 0]], 1), at=at)
        d.done()
    line = spline([(0.10, 0.130, -0.22), (0.30, 0.140, -0.32), (0.46, 0.330, -0.33), (0.45, 0.560, -0.28), (0.36, 0.740, -0.26), (0.40, 0.900, -0.27)], 22)
    tail = lambda p: chain(p, line, np.interp(np.linspace(0, 1, 22), [0, 0.5, 0.85, 1], [0.060, 0.072, 0.080, 0.050]), 0.01)
    tip = lambda p: blend(np.repeat(NIGHT[None], len(p), 0), srgb("e9ddf7"), step(0.76, 0.84, p[:, 1]))
    d, _ = plush("Luna.Schweif", tail, (vec(-0.02, 0.02, -0.45), vec(0.60, 1.02, -0.12)), tip, 620, 0.070, 0.034, 0.017, 2200, 0.012, seed=35, flow=lambda p, n: np.gradient(line, axis=0)[np.argmin(((p[:, None] - line[None]) ** 2).sum(-1), 1)], at=(0.10, 0.130, -0.22))
    d.done()


luna()


def rabbit():
    fur, light = srgb("fff3e6"), WHITE

    def f(p):
        q = mirror(p)
        d = egg(p, (0, 0.255, -0.02), (0.240, 0.250, 0.250))
        d = join(d, egg(p, (0, 0.480, 0.110), (0.218, 0.200, 0.205)), 0.055)
        d = join(d, egg(q, (0.080, 0.425, 0.285), (0.080, 0.064, 0.058)), 0.03)
        d = join(d, egg(q, (0.160, 0.070, 0.090), (0.088, 0.068, 0.170)), 0.035)
        d = join(d, chain(q, [(0.105, 0.300, 0.165), (0.075, 0.205, 0.240)], [0.052, 0.052], 0.02), 0.02)
        return join(d, ball(p, (0, 0.200, -0.275), 0.075), 0.02)

    def color(p, n=None):
        c = np.repeat(fur[None], len(p), 0)
        return blend(c, srgb("e9bfa0"), 0.55 * step(0.0, -0.18, p[:, 2]) * step(0.1, 0.3, p[:, 1]))

    d, _ = plush("Hase", f, (vec(-0.32, -0.03, -0.40), vec(0.32, 0.74, 0.40)), color, 2100, 0.040, 0.018, 0.012, 7500, 0.010, seed=41)
    bead(d, f, 0, 0.455, 0.022, mats["filz"], srgb("f28ba5"), 0.6, tall=0.75)
    mouth(d, f, 0.408, 0.036, 0.014, COCOA, 0.0034, 0.030)
    for s in SIDES:
        tooth = press(f, [(s * 0.010, 0.392, 0)], 0.002)[0]
        d.put(egg_mesh(tooth, (0.009, 0.014, 0.004), 10, 6), mats["glatt"], light)
        for k in (-1, 0, 1):
            thread(d, f, [(s * 0.070, 0.425 + k * 0.012, 0), (s * 0.160, 0.430 + k * 0.032, 0)], 0.0022, mats["glatt"], srgb("d9b8a4"), 0.008, 12)
    cheeks(d, f, 0.128, 0.425, 0.030, srgb("ffc3c9"))
    d.done()
    eyes = Ding("Hase.Augen", (0, 0.520, 0.28))
    for s in SIDES:
        eye(eyes, f, s * 0.094, 0.520, 0.034, mats, tall=1.2)
    eyes.done()
    for s, side in ((-1, "L"), (1, "R")):
        bone = [(s * 0.082, 0.640, 0.085), (s * 0.130, 0.820, 0.070), (s * 0.165, 1.000, 0.095)]
        lobe = lambda p, s=s: egg(p, (s * 0.128, 0.840, 0.080), (0.072, 0.225, 0.040), turned(0.06, 0, -s * 0.22))
        hollow = lambda p, s=s: egg(p, (s * 0.128, 0.835, 0.122), (0.044, 0.175, 0.026), turned(0.06, 0, -s * 0.22))
        ear = lambda p, s=s: cut(lobe(p), hollow(p), 0.012)
        tint = lambda p, s=s: blend(np.repeat(fur[None], len(p), 0), srgb("ffb3bf"), step(0.012, -0.002, hollow(p)))
        d, _ = plush(f"Hase.Ohr.{side}", ear, (vec(s * 0.13 - 0.16, 0.58, -0.02), vec(s * 0.13 + 0.16, 1.10, 0.18)), tint, 300, 0.036, 0.012, 0.011, 1500, 0.009, seed=43, flow=lambda p, n: np.stack([0 * p[:, 0], 1 + 0 * p[:, 0], 0 * p[:, 0]], 1), bare=lambda p, s=s: step(0.010, -0.004, hollow(p)), at=bone[0])
        d.done()


rabbit()


def hats():
    for name, cloth, band in [("Hut.Pink", PINK, GOLD), ("Hut.Lila", srgb("7d5fe0"), srgb("ffd977"))]:
        d = Ding(name)

        def brim(p):
            r = np.hypot(p[:, 0] / 1.18, p[:, 2])
            wave = 0.020 * np.sin(np.arctan2(p[:, 2], p[:, 0]) * 3 + 0.6) + 0.030 * step(0.20, 0.36, r)
            return np.hypot(np.maximum(r - 0.325, 0), np.abs(p[:, 1] - wave)) - 0.017

        crown = lambda p: np.maximum(join(egg(p, (0, 0.070, 0), (0.248, 0.255, 0.255)), egg(p, (0.02, 0.260, 0), (0.200, 0.085, 0.205)), 0.05), -p[:, 1])
        hat = lambda p: join(brim(p), crown(p), 0.022)
        d.sculpt(hat, (vec(-0.47, -0.06, -0.42), vec(0.47, 0.40, 0.42)), 0.011, 5200, mats["filz"], cloth, size=0.16)
        a = np.linspace(0, 2 * np.pi, 72)
        wide = [vec(0.258 * np.cos(t), 0.075, 0.262 * np.sin(t)) for t in a]
        d.put(tube(np.array(wide, F32), 0.030, 8, flat=0.35) if False else tube(np.array(wide, F32), 0.022, 8), mats["strick"], band, size=0.08)
        gem = lambda p: heart_field(p, (-0.075, 0.085, 0.268), 0.150, 0.030, turned(0, 0, 0.12))
        d.sculpt(gem, (vec(-0.2, -0.03, 0.2), vec(0.05, 0.2, 0.34)), 0.006, 900, mats["filz"], WHITE)
        feather = spline([(0.205, 0.090, 0.175), (0.275, 0.230, 0.150), (0.285, 0.390, 0.060), (0.200, 0.510, -0.020)], 16)
        side = unit(np.cross(np.gradient(feather, axis=0), vec(0.4, 0.2, 1)))
        width = 0.062 * np.sin(np.linspace(0.25, np.pi * 0.97, 16)) ** 0.7
        grid = feather[:, None] + side[:, None] * np.linspace(-1, 1, 5)[None, :, None] * width[:, None, None]
        grid = grid + np.cross(side, unit(np.gradient(feather, axis=0)))[:, None] * (0.018 * np.abs(np.linspace(-1, 1, 5)))[None, :, None]
        v, t, n = sheet(grid.astype(F32))
        d.put(merge([(v, t, n), (v - n * 0.003, t[:, ::-1], -n)]), mats["filz"], srgb("9fe6d2") if name == "Hut.Pink" else srgb("ffb1cb"))
        d.put(tube(feather, np.linspace(0.006, 0.002, 16), 5), mats["glatt"], WHITE)
        d.done()


hats()


def frog():
    green, light, deep = srgb("7cc142"), srgb("e6f2a4"), srgb("4d9a3c")

    def f(p):
        q = mirror(p)
        d = egg(p, (0, 0.200, 0), (0.325, 0.215, 0.272))
        d = join(d, egg(p, (0, 0.235, 0.110), (0.300, 0.150, 0.190)), 0.05)
        d = join(d, ball(q, (0.158, 0.390, 0.075), 0.106), 0.035)
        d = join(d, egg(q, (0.290, 0.110, -0.060), (0.110, 0.120, 0.185), turned(0.1, 0.4, 0)), 0.03)
        for x, z in ((0.255, 0.300), (0.325, 0.262), (0.185, 0.310)):
            d = join(d, join(rod(q, (0.262, 0.045, 0.165), (x, 0.026, z), 0.026, 0.020), ball(q, (x, 0.028, z), 0.028), 0.008), 0.012)
        return d

    def color(p, n=None):
        c = np.repeat(green[None], len(p), 0)
        spots = step(0.42, 0.72, drift(p * vec(1, 1, 1), 16, 1.3) * 0.5 + 0.5) * step(0.05, 0.0, p[:, 2])
        c = blend(c, deep, 0.8 * spots)
        return blend(c, light, step(0.215, 0.165, p[:, 1]) * step(0.04, 0.14, p[:, 2]) * step(0.24, 0.20, np.abs(p[:, 0])))

    d = Ding("Frosch")
    d.sculpt(f, (vec(-0.48, -0.03, -0.34), vec(0.48, 0.55, 0.38)), 0.010, 9000, mats["filz"], lambda v, n: color(v), size=0.16)
    a = np.linspace(-1, 1, 40)
    thread(d, f, np.stack([0.225 * a, 0.222 + 0.042 * np.abs(a) ** 2.4, 0 * a], 1), 0.0062, mats["glatt"], srgb("2f5a2c"), n=60)
    for s in SIDES:
        bead(d, f, s * 0.045, 0.300, 0.007, mats["glatt"], srgb("2f5a2c"), 0.5)
    cheeks(d, f, 0.232, 0.232, 0.030, srgb("ffb09a"))
    seam(d, f, [(0, 0.40, 0), (0, 0.325, 0)], mats["glatt"], deep, 0.003, 0.014, 0.010)
    d.done()
    eyes = Ding("Frosch.Augen", (0, 0.400, 0.16))
    for s in SIDES:
        eye(eyes, f, s * 0.160, 0.402, 0.066, mats, iris=srgb("e8a21c"), tall=1.0)
    eyes.done()


frog()


def lumie(name, main, pale, face="fff7ec"):
    """Round body with a glowing face, little feet and one arm on each side."""

    def f(p):
        q = mirror(p)
        d = egg(p, (0, 0, 0), (0.318, 0.312, 0.262)) - 0.004 * drift(p, 9, 2.0)
        return join(d, egg(q, (0.118, -0.292, 0.060), (0.082, 0.062, 0.098)), 0.022)

    def mask(p):
        return step(0.02, -0.02, np.hypot(p[:, 0] / 1.12, (p[:, 1] + 0.020)) - 0.205) * step(0.05, 0.12, p[:, 2])

    def color(p, n=None):
        c = blend(np.repeat(main[None], len(p), 0), pale, 0.45 * step(0.0, 0.30, p[:, 1]))
        return blend(c, srgb(face), mask(p))

    d, _ = plush(name, f, (vec(-0.38, -0.40, -0.32), vec(0.38, 0.38, 0.34)), color, 1700, 0.044, 0.024, 0.013, 6000, 0.010, bare=lambda p: 0.9 * mask(p), seed=len(name), flow=lambda p, n: np.stack([0.8 * p[:, 0], 0.2 - p[:, 1], 0 * p[:, 0]], 1))
    cheeks(d, f, 0.165, -0.062, 0.034, srgb("ffb0be"))
    grin = lambda p: heart_field(p, (0, -0.092, 0.268), 0.090, 0.018, turned(0.08))
    d.sculpt(grin, (vec(-0.07, -0.17, 0.2), vec(0.07, -0.03, 0.32)), 0.005, 500, mats["filz"], srgb("b2345e"))
    eyes = Ding(f"{name}.Augen", (0, 0.032, 0.25))
    for s in SIDES:
        eye(eyes, f, s * 0.104, 0.034, 0.041, mats, tall=1.42)
    eyes.done()
    return d, f


def leaf_card(line, width, facing, bend=0.25, across=7):
    """A cupped leaf or wing with two sides"""
    line = np.asarray(line, F32)
    go = unit(np.gradient(line, axis=0))
    side = unit(np.cross(go, np.broadcast_to(vec(*facing), line.shape)))
    out = np.cross(side, go)
    u = np.linspace(-1, 1, across, dtype=F32)
    grid = line[:, None] + side[:, None] * u[None, :, None] * width[:, None, None] + out[:, None] * (np.abs(u) ** 1.6)[None, :, None] * (width * bend)[:, None, None]
    v, t, n = sheet(grid.astype(F32))
    return merge([(v, t, n), (v - n * 0.004, t[:, ::-1], -n)])


def wings(name, main, pale, shape):
    for s, side in ((-1, "L"), (1, "R")):
        at = vec(s * 0.285, 0.020, -0.02)
        d = Ding(f"{name}.Flügel.{side}", at)
        for tilt, reach, wide in shape:
            u = np.linspace(0, 1, 14, dtype=F32)
            line = at + np.stack([s * reach * u, reach * (tilt * u - 0.25 * u**2), 0.05 * np.sin(u * 3)], 1)
            blade = leaf_card(line, wide * np.sin(np.clip(u * 0.94 + 0.05, 0, 1) * np.pi) ** 0.62, (0, 0, 1), 0.30)
            k = np.linalg.norm(blade[0] - at, axis=1) / reach
            d.put(blade, mats["filz"], blend(np.repeat(main[None], len(k), 0), pale, step(0.2, 0.95, k)))
            d.put(tube(line, np.linspace(0.009, 0.003, 14), 6), mats["glatt"], pale)
        d.done()


def fips():
    gold, pale, rose = srgb("ffb52e"), srgb("ffe89a"), srgb("ff7fa8")
    d, f = lumie("Fips", gold, pale)
    # A blossom as a cap, its stem curls upwards
    for ring_, (count, reach, high, lift, tint) in enumerate([(7, 0.300, 0.215, -0.55, rose), (6, 0.225, 0.265, 0.05, srgb("ffa6c2"))]):
        for i in range(count):
            a = 2 * np.pi * (i + 0.5 * ring_) / count
            u = np.linspace(0, 1, 12, dtype=F32)
            out = vec(np.cos(a), 0, np.sin(a) * 0.86)
            line = vec(0, high, 0) + out * (0.045 + reach * np.sin(u * 1.5))[:, None] + vec(0, 1, 0) * (lift * reach * u**1.6 + 0.045 * np.sin(u * 3))[:, None]
            petal = leaf_card(line, 0.098 * np.sin(np.clip(0.10 + u * 0.86, 0, 1) * np.pi) ** 0.55, (0, 1, 0), 0.32)
            k = np.linalg.norm(petal[0] - vec(0, high, 0), axis=1) / reach
            d.put(petal, mats["filz"], blend(np.repeat((tint * 0.80)[None], len(k), 0), np.minimum(tint * 1.25, 1), step(0.2, 1.0, k)))
    knob = lambda p: egg(p, (0, 0.300, 0), (0.105, 0.062, 0.105))
    shape = d.sculpt(knob, (vec(-0.14, 0.2, -0.14), vec(0.14, 0.40, 0.14)), 0.009, 700, mats["fleece"], gold)
    coat(d, knob, shape, mats["flor"], srgb("ffd34d"), 160, 0.034, 0.022, 0.011, seed=3)
    d.put(tube(spline([(0, 0.34, 0), (0.02, 0.42, 0), (0.075, 0.475, 0.01), (0.125, 0.455, 0.02), (0.115, 0.415, 0.025)], 18), np.linspace(0.016, 0.009, 18), 7), mats["filz"], srgb("6fc15a"))
    line = spline([(0.028, 0.425, 0), (0.10, 0.50, 0.02), (0.20, 0.515, 0.03)], 12)
    d.put(leaf_card(line, 0.045 * np.sin(np.linspace(0.12, np.pi, 12)) ** 0.7, (0, 0.3, 1), 0.3), mats["filz"], srgb("8fd36a"))
    d.done()
    wings("Fips", gold, pale, [(0.75, 0.235, 0.070), (0.05, 0.185, 0.055)])


def blubbi():
    aqua, pale, deep = srgb("35c6ea"), srgb("b5f4ff"), srgb("2b86d6")
    d, f = lumie("Blubbi", aqua, pale)
    # Fin on the crown, scales along the back and three pearls of air
    for i, (z, h, w) in enumerate([(0.10, 0.17, 0.060), (0.0, 0.225, 0.075), (-0.105, 0.17, 0.060)]):
        u = np.linspace(0, 1, 12, dtype=F32)
        line = vec(0, 0.285, z) + np.stack([0.03 * np.sin(u * 3), h * u, -0.13 * u**1.4], 1)
        blade = leaf_card(line, w * np.sin(np.clip(0.18 + u * 0.80, 0, 1) * np.pi) ** 0.6, (1, 0, 0), 0.2)
        k = (blade[0][:, 1] - 0.285) / h
        d.put(blade, mats["filz"], blend(np.repeat(deep[None], len(k), 0), pale, step(0.1, 1.0, k)))
    for x, y, z, r in [(-0.180, 0.385, 0.08, 0.046), (-0.115, 0.470, 0.05, 0.030), (-0.205, 0.500, 0.06, 0.020)]:
        d.put(egg_mesh((x, y, z), (r, r, r), 18, 12), mats["knopf"], srgb("dffaff"))
    d.done()
    wings("Blubbi", deep, pale, [(0.70, 0.260, 0.085), (0.0, 0.200, 0.065), (-0.55, 0.150, 0.045)])
    d = Ding("Blubbi.Schweif", (0, -0.06, -0.24))
    for a in (0.55, 0.0, -0.55):
        u = np.linspace(0, 1, 14, dtype=F32)
        line = vec(0, -0.06, -0.24) + np.stack([0.24 * np.sin(a) * u, 0.10 * u + 0.20 * np.cos(a) * u * 0.5, -0.27 * u], 1)
        blade = leaf_card(line, 0.075 * np.sin(np.clip(0.06 + u * 0.88, 0, 1) * np.pi) ** 0.6, (1, 0.2, 0), 0.25)
        k = np.linalg.norm(blade[0] - vec(0, -0.06, -0.24), axis=1) / 0.33
        d.put(blade, mats["filz"], blend(np.repeat(deep[None], len(k), 0), pale, step(0.1, 0.95, k)))
    d.done()


def knoepfchen():
    lilac, pale = srgb("a585f2"), srgb("e3d4ff")
    d, f = lumie("Knöpfchen", lilac, pale)
    # A big button as a hat, sewn on with golden thread
    tilt = turned(0.42, 0, 0.0)
    c = vec(0, 0.268, 0.165)

    def button(p):
        q = (p - c) @ tilt.T
        r = np.hypot(q[:, 0], q[:, 1])
        plate = np.hypot(np.maximum(r - 0.150, 0), np.maximum(np.abs(q[:, 2]) - 0.008, 0)) - 0.016
        rim = np.hypot(r - 0.145, q[:, 2] - 0.014) - 0.020
        d = join(plate, rim, 0.01)
        for x in SIDES:
            for y in SIDES:
                d = np.maximum(d, 0.019 - np.hypot(q[:, 0] - x * 0.045, q[:, 1] - y * 0.045))
        return d

    d.sculpt(button, (c - 0.24, c + 0.24), 0.007, 4200, mats["knopf"], srgb("ff4f8b"))
    for y in SIDES:
        a, b = (vec(-0.045, y * 0.045, 0.030) @ tilt + c, vec(0.045, y * 0.045, 0.030) @ tilt + c)
        d.put(tube(np.stack([a, (a + b) / 2 + vec(0, 0.004, 0.006), b]).astype(F32), 0.012, 7), mats["strick"], GOLD, size=0.05)
    d.done()
    for s, side in ((-1, "L"), (1, "R")):
        at = (s * 0.150, 0.235, -0.03)
        ear = lambda p, s=s: egg(p, (s * 0.205, 0.365, -0.03), (0.082, 0.165, 0.048), turned(0, 0, -s * 0.40))
        hollow = lambda p, s=s: egg(p, (s * 0.205, 0.365, 0.020), (0.046, 0.115, 0.03), turned(0, 0, -s * 0.40))
        tint = lambda p, s=s: blend(np.repeat(lilac[None], len(p), 0), srgb("ffc1dd"), step(0.01, 0.0, hollow(p)))
        e, _ = plush(f"Knöpfchen.Ohr.{side}", lambda p, s=s: cut(ear(p), hollow(p), 0.01), (vec(s * 0.2 - 0.17, 0.17, -0.12), vec(s * 0.2 + 0.17, 0.56, 0.08)), tint, 240, 0.036, 0.016, 0.011, 1300, 0.009, seed=51, flow=lambda p, n: np.stack([0 * p[:, 0], 1 + 0 * p[:, 0], 0 * p[:, 0]], 1), bare=lambda p: step(0.01, -0.002, hollow(p)), at=at)
        e.done()
    wings("Knöpfchen", lilac, pale, [(0.55, 0.190, 0.060)])


fips()
blubbi()
knoepfchen()
