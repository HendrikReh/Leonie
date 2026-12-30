"""Shell of the flat: floors, papered walls, doors, the glass front, the lid over
the closed bedrooms and the house as it looks from the garden."""

from bausteine import *

PLAN, WALLS = plan()
FRONT, WX, EX, HALL, COOK = (PLAN[k] for k in ("FRONT", "WEST", "EAST", "HALL", "KITCHEN"))
BACK, BATH, BATH_END, PORCH = (PLAN[k] for k in ("BACK", "BATH", "BATH_END", "PORCH"))
SIDE, CLOSET, CLOSET_EAST, CLOSET_SOUTH = (PLAN[k] for k in ("SIDE", "CLOSET", "CLOSET_EAST", "CLOSET_SOUTH"))
TILED = 7.5  # also the end of the hall, where the parents' room begins
STUB, TOP = 0.17, 3.9


def room(x, z):
    """The room whose colours a wall shows at this point"""
    if z < FRONT or x < WX - 0.05:
        return "garten"
    if x > EX:
        if BATH < x < BATH_END and HALL < z < TILED:
            return "bad"
        if x > BATH or not HALL < z < BACK:
            return "neben"
        return "flur" if z < TILED else "eltern"
    if z > COOK:
        if SIDE < x < CLOSET_EAST and CLOSET < z < CLOSET_SOUTH:
            return "wc"
        return "eingang" if x < SIDE else ("kammer" if -12 < x and z < CLOSET else "neben")
    return "küche" if z > TILED else "wohnen"


# Paper, panels, panel height and small print
STYLE = {
    "wohnen": (srgb("fff6e6"), srgb("b7d3b6"), 1.12, "zweig"),
    "küche": (srgb("fdf3dd"), srgb("cfe9df"), 1.62, "fliesen"),
    "flur": (srgb("e2f2fb"), srgb("9cc4e6"), 1.12, "falter"),
    "eingang": (srgb("ffeccb"), srgb("e7b98c"), 1.12, "falter"),
    "kammer": (srgb("ffe6d3"), srgb("e9b7a2"), 0.0, "punkte"),
    "eltern": (srgb("4767b4"), srgb("c9d3f1"), 1.12, "sterne"),
    "bad": (srgb("e3f5f6"), srgb("a5d9e2"), 1.50, "blasen"),
    "wc": (srgb("fff1ee"), srgb("f7bcc9"), 1.24, "herzen"),
    "neben": (srgb("e9d9c8"), srgb("e9d9c8"), 0.0, None),
    "garten": (srgb("ffeed8"), srgb("ffeed8"), 0.0, None),
}


BOARDS = [srgb(c) for c in ("e0a873", "ebba86", "d99f69", "e5b07b", "f0c594")]


def planks(d, rng, x0, z0, x1, z1, tones=BOARDS):
    rows = int(np.ceil((z1 - z0) / 0.235))
    pitch = (z1 - z0) / rows
    for i in range(rows):
        x = x0
        z = z0 + (i + 0.5) * pitch
        while x < x1 - 0.01:
            long = min(rng.uniform(1.3, 2.9), x1 - x)
            if x1 - x - long < 0.5:
                long = x1 - x
            h, w, e = long / 2 - 0.002, pitch / 2 - 0.002, 0.007
            v = np.array([(-h, -0.011, -w), (h, -0.011, -w), (h, -0.011, w), (-h, -0.011, w), (-h + e, 0, -w + e), (h - e, 0, -w + e), (h - e, 0, w - e), (-h + e, 0, w - e)], F32)
            t = np.array([(4, 6, 5), (4, 7, 6), (0, 5, 1), (0, 4, 5), (1, 6, 2), (1, 5, 6), (2, 7, 3), (2, 6, 7), (3, 4, 0), (3, 7, 4)])
            n = np.array([(-0.5, 0.7, -0.5), (0.5, 0.7, -0.5), (0.5, 0.7, 0.5), (-0.5, 0.7, 0.5)] + [(0, 1, 0)] * 4, F32)
            c = tones[rng.integers(0, 5)] * rng.uniform(0.94, 1.05)
            own = np.repeat(c[None], 8, 0)
            own[:4] *= 0.55
            d.put((v + vec(x + long / 2, 0.004, z), t, unit(n)), mat("holz"), own)
            x += long


def floors():
    d = Ding("Boden")
    rng = np.random.default_rng(8)
    planks(d, rng, WX, FRONT, EX, TILED)
    planks(d, rng, EX, HALL, BATH, TILED)
    planks(d, rng, WX, COOK, SIDE, PORCH)
    planks(d, rng, -12.0, COOK, EX, CLOSET)
    # Cement tiles with a flower that four neighbours complete
    k = 16
    pitch = 0.525
    nx, nz = int(round((EX - WX) / pitch)), int(round((COOK - TILED) / pitch))
    px, pz = (EX - WX) / nx, (COOK - TILED) / nz
    for i in range(nx):
        for j in range(nz):
            a = np.concatenate([[-1, -0.985], np.linspace(-0.95, 0.95, k - 3), [0.985, 1]])
            u, v = np.meshgrid(a, a, indexing="ij")
            edge = np.maximum(np.abs(u), np.abs(v))
            c = np.repeat(srgb("fff2df")[None] * rng.uniform(0.965, 1.02), u.size, 0)
            cu, cv = 1 - np.abs(u.ravel()), 1 - np.abs(v.ravel())
            far = np.hypot(cu, cv)
            corner = np.arctan2(cv, cu)
            petal = 0.52 + 0.17 * np.cos(4 * corner)
            c = blend(c, srgb("8fcbb8"), step(petal + 0.05, petal - 0.05, far))
            c = blend(c, srgb("ffd98a"), step(0.25, 0.17, far))
            mid = np.hypot(u.ravel(), v.ravel())
            spin = np.arctan2(v.ravel(), u.ravel())
            c = blend(c, srgb("f2a48f"), step(0.05, -0.05, mid - 0.24 - 0.09 * np.cos(4 * spin)))
            c = blend(c, srgb("b99f8a"), step(0.965, 0.99, edge.ravel()))
            y = 0.004 - 0.008 * step(0.94, 1.0, edge)
            p = np.stack([WX + (i + 0.5 + u / 2) * px, y, TILED + (j + 0.5 + v / 2) * pz], -1)
            cloth(d, "matte", p, c, (0, 1, 0), 0)
    brick(d, ((WX + EX) / 2, 0.004, TILED), (EX - WX, 0.014, 0.05), srgb("e2b05c"), "lack", 0.005)
    # Solid ground between the pantry and the entrance
    brick(d, (-12.25, STUB / 2, 14.10), (0.40, STUB - 0.01, 3.10), MILK, "anstrich", 0.02)
    return d.done()


def lines(lo, hi, taken=()):
    """Split a span at the openings"""
    out = [(lo, hi)]
    for a, b in taken:
        out = [q for p in out for q in ((p[0], min(p[1], a)), (max(p[0], b), p[1])) if q[1] - q[0] > 0.02]
    return out


def side(d, axis, at, lo, hi, out, seed):
    """Dress one side of a wall. It runs along `axis` (0 or 2) from lo to hi and
    looks to `out` (-1 or 1) on the other axis."""
    rng = np.random.default_rng(seed)

    def place(u, y, o):
        u, y, o = np.broadcast_arrays(np.asarray(u, F32), y, o)
        across = at + out * o
        return np.stack([u, y, across] if axis == 0 else [across, y, u], -1).astype(F32)

    n = vec(0, 0, out) if axis == 0 else vec(out, 0, 0)

    def bar(u0, u1, y0, y1, thick, color, name="anstrich", r=0.012):
        size = (u1 - u0, y1 - y0, thick)
        if axis == 2:
            size = (thick, y1 - y0, u1 - u0)
        brick(d, place((u0 + u1) / 2, (y0 + y1) / 2, thick / 2 - 0.004), size, color, name, r)

    # Zones of different rooms along the wall
    marks = [lo]
    # Only the parents' side of the wall to the pantry changes at the back.
    across = (FRONT, HALL, TILED, COOK, BACK) if out > 0 else (FRONT, HALL, TILED, COOK)
    if abs(at - SIDE) < 0.1:
        across = (COOK, CLOSET)
    for cutting in across if axis == 2 else (EX, CLOSET_EAST, SIDE, -12.0):
        if lo + 0.02 < cutting < hi - 0.02:
            marks.append(cutting)
    marks = sorted(marks) + [hi]
    for a, b in zip(marks, marks[1:]):
        mid = place((a + b) / 2, 1, 0.12)
        style = room(mid[0], mid[2])
        paper, panel, high, print_ = STYLE[style]
        v, u = grid(9, max(2, int((b - a) / 0.6)))
        y = STUB + (TOP - STUB) * v
        shade_ = 0.86 + 0.14 * step(STUB, 0.9, y) * step(TOP + 0.4, TOP - 0.5, y)
        cloth(d, "putz", place(a + (b - a) * u, y, 0.0), paper[None, None] * shade_[..., None], n, 0)
        if high:
            if print_ in ("fliesen", "blasen", "herzen"):
                # Hand-made tiles in two rows of tone, bigger in both small rooms
                wide = 0.155 if print_ == "fliesen" else 0.265
                nu, nv = max(1, int(round((b - a) / wide))), int(round((high - STUB) / wide))
                su, sv = (b - a) / nu, (high - STUB) / nv
                for i in range(nu):
                    for j in range(nv):
                        c = panel * rng.uniform(0.90, 1.07)
                        if (i + j) % 6 == 0 and (i - j) % 4 == 0:
                            c = srgb({"blasen": "ffc6d0", "herzen": "fff0d2"}.get(print_, "ffd9a0"))
                        brick(d, place(a + (i + 0.5) * su, STUB + (j + 0.5) * sv, 0.010), (su - 0.008, sv - 0.008, 0.02) if axis == 0 else (0.02, sv - 0.008, su - 0.008), c, "glasur", 0.006)
                bar(a, b, high, high + 0.045, 0.05, srgb("ffd9a0"), "glasur")
            else:
                bar(a, b, STUB - 0.02, high, 0.024, panel, r=0.004)
                m = max(1, int(round((b - a) / 0.36)))
                for i in range(m + 1):
                    q = a + (b - a) * i / m
                    bar(max(a, q - 0.022), min(b, q + 0.022), STUB, high - 0.02, 0.046, panel * 1.08, r=0.014)
                bar(a, b, high, high + 0.075, 0.095, MILK, r=0.03)
                bar(a, b, high - 0.11, high - 0.075, 0.05, panel * 1.10, r=0.012)
        bar(a, b, TOP - 0.10, TOP + 0.012, 0.075, MILK, r=0.03)
        bar(a, b, TOP - 0.17, TOP - 0.125, 0.045, MILK, r=0.016)
        # Print on the paper, small and pale
        spots, kinds = [], []
        base = high + 0.30 if high else 0.6
        rows = int((TOP - 0.25 - base) / 0.42) + 1
        for i in range(int((b - a) / 0.42)):
            for j in range(rows):
                q = a + 0.21 + i * 0.42
                w = base + j * 0.42 + (0.21 if i % 2 else 0)
                if w < TOP - 0.28 and q < b - 0.1:
                    spots.append((q, w))
                    kinds.append((i * 5 + j * 3) % 4)
        for (q, w), kind in zip(spots, kinds):
            if print_ is None:
                break
            lean = 0.5 * np.sin(q * 5.1 + w * 3.7)
            pieces = []
            if print_ in ("falter", "zweig", "fliesen") and (print_ == "falter" or kind == 0):
                tone = [paper * 0.58 + srgb("ffa9b8") * 0.42, paper * 0.58 + srgb("ffc978") * 0.42][int(q * 7) % 2]
                for s in SIDES:
                    for size, angle in [(0.085, 0.85), (0.060, 2.2)]:
                        g = s * angle + lean
                        c_ = (q + np.sin(g) * size * 0.62, w + np.cos(g) * size * 0.62)
                        t = np.linspace(0, 2 * np.pi, 12, endpoint=False)
                        e, f = np.cos(t) * size * 0.60, np.sin(t) * size * 0.36
                        pieces.append((c_[0] + e * np.sin(g) + f * np.cos(g), c_[1] + e * np.cos(g) - f * np.sin(g), tone * 0.96))
            elif print_ == "sterne":
                # Two slim diamonds make a star that seems to twinkle.
                s = [0.052, 0.024, 0.034, 0.018][kind]
                tone = paper * 0.35 + srgb("ffe9a6") * 0.65
                q, w = q + 0.10 * np.sin(w * 9.1 + q * 3.0), w + 0.09 * np.sin(q * 7.7)
                for a, b in ((s, s * 0.24), (s * 0.24, s)):
                    pieces.append((q + np.array([a, 0, -a, 0]), w + np.array([0, b, 0, -b]), tone))
            elif print_ == "blasen":
                # Rings with a glint rise along the paper.
                s = [0.050, 0.030, 0.062, 0.022][kind]
                q, w = q + 0.10 * np.sin(w * 8.3 + q * 2.0), w + 0.08 * np.sin(q * 6.9)
                t = np.linspace(0, 2 * np.pi, 18, endpoint=False)
                pieces.append((q + s * np.cos(t), w + s * np.sin(t), paper * 0.45 + srgb("8fd3e0") * 0.55))
                pieces.append((q + s * 0.74 * np.cos(t), w + s * 0.74 * np.sin(t), paper))
                t = np.linspace(0, 2 * np.pi, 8, endpoint=False)
                pieces.append((q - s * 0.30 + s * 0.20 * np.cos(t), w + s * 0.32 + s * 0.14 * np.sin(t), srgb("ffffff")))
            elif print_ == "herzen":
                h_ = heart_line(0, 0, [0.085, 0.055, 0.070, 0.045][kind], 18)
                tone = paper * 0.50 + [srgb("ff9db3"), srgb("ffc978"), srgb("ff9db3"), srgb("8fd3c4")][kind] * 0.50
                pieces.append((q + h_[:, 0] * np.cos(lean) + h_[:, 1] * np.sin(lean), w - h_[:, 0] * np.sin(lean) + h_[:, 1] * np.cos(lean), tone))
            elif print_ in ("zweig", "fliesen"):
                tone = paper * 0.55 + srgb("8fc79a") * 0.45
                for k in range(5):
                    s = -1 if k % 2 else 1
                    h_ = -0.075 + 0.036 * k
                    g = lean + s * 0.9
                    c_ = (q + h_ * np.sin(lean) + 0.024 * np.sin(g), w + h_ * np.cos(lean) + 0.024 * np.cos(g))
                    t = np.linspace(0, 2 * np.pi, 8, endpoint=False)
                    e, f = np.cos(t) * 0.026, np.sin(t) * 0.0105
                    pieces.append((c_[0] + e * np.sin(g) + f * np.cos(g), c_[1] + e * np.cos(g) - f * np.sin(g), tone))
            else:
                t = np.linspace(0, 2 * np.pi, 10, endpoint=False)
                pieces.append((q + 0.024 * np.cos(t), w + 0.024 * np.sin(t), paper * 0.60 + srgb("ff9f80") * 0.40))
            for pu, pw, tone in pieces:
                k = len(pu)
                # What comes later lies on top.
                p = place(pu, pw, 0.004 + 0.0012 * (len(pieces) if print_ != "blasen" else [x is pu for x, *_ in pieces].index(True)))
                i = np.arange(1, k - 1)
                t = np.stack([0 * i, i, i + 1], 1)
                if (np.cross(p[1] - p[0], p[2] - p[0]) * n).sum() < 0:
                    t = t[:, ::-1]
                d.put((p, t, np.repeat(n[None], k, 0)), mat("putz"), tone)


def wall(i):
    x, z, w, l = WALLS[i]
    axis = 0 if w > l else 2
    d = Ding(f"Wand.{i}")
    half = 0.08
    if axis == 0:
        lo, hi, at = x - w / 2, x + w / 2, z
    else:
        lo, hi, at = z - l / 2, z + l / 2, x
    for out in SIDES:
        side(d, axis, at + out * half, lo, hi, out, i * 2 + (out > 0))
    # Caps at both ends and on top, seen from above
    long = hi - lo
    mid = (lo + hi) / 2
    top = (long + 0.03, 0.05, 0.26) if axis == 0 else (0.26, 0.05, long + 0.03)
    at_ = (mid, TOP + 0.022, at) if axis == 0 else (at, TOP + 0.022, mid)
    brick(d, at_, top, MILK * 0.97, "anstrich", 0.022)
    for q, s in ((lo, -1), (hi, 1)):
        size = (0.02, TOP - STUB, 0.16) if axis == 0 else (0.16, TOP - STUB, 0.02)
        brick(d, (q, (TOP + STUB) / 2, at) if axis == 0 else (at, (TOP + STUB) / 2, q), size, srgb("fff0df"), "putz", 0.006)
    decorate(d, i)
    d.done()
    # The skirting stays when the wall in front of Leonie disappears.
    d = Ding(f"Sockel.{i}")
    size = (long + 0.04, STUB, 0.24) if axis == 0 else (0.24, STUB, long + 0.04)
    brick(d, (mid, STUB / 2, at) if axis == 0 else (at, STUB / 2, mid), size, MILK, "anstrich", 0.03, fine=True)
    size = (long + 0.05, 0.035, 0.27) if axis == 0 else (0.27, 0.035, long + 0.05)
    brick(d, (mid, 0.018, at) if axis == 0 else (at, 0.018, mid), size, srgb("ecd9c2"), "anstrich", 0.012)
    return d.done()


def skyline(put, w, h, seed, sky, sun):
    rng = np.random.default_rng(seed)
    put([(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)], sky, 0)
    for k, f in enumerate((0.72, 0.52)):
        put(ellipse(0.18 * w, 0.06 * h, h * 0.42 * f, h * 0.42 * f, 28), blend(sky[None], sun, np.array([0.45 + 0.5 * k]))[0], 1 + k)
    for cx, cy, s in [(-0.26 * w, 0.30 * h, 0.09), (0.34 * w, 0.36 * h, 0.07)]:
        for dx, dy, r in [(0, 0, 1), (-0.9, -0.2, 0.7), (0.9, -0.2, 0.75)]:
            put(ellipse(cx + dx * s, cy + dy * s, r * s, r * s * 0.8, 14), srgb("fffaf0"), 3)
    for row, (tone, base, high) in enumerate([(srgb("a996cf"), 0.10, 0.46), (srgb("6e74b8"), 0.0, 0.40), (srgb("45508f"), 0.0, 0.26)]):
        x = -w / 2
        while x < w / 2 - 0.02:
            b = min(rng.uniform(0.09, 0.17) * w, w / 2 - x)
            t = h * high * rng.uniform(0.5, 1.0)
            y0 = -h / 2
            roof = rng.integers(0, 3)
            outline = [(x, y0), (x + b, y0), (x + b, y0 + t)]
            outline += [[(x, y0 + t)], [(x + b / 2, y0 + t + b * 0.55), (x, y0 + t)], [(x + b * 0.66, y0 + t + b * 0.25), (x + b * 0.34, y0 + t + b * 0.25), (x, y0 + t)]][roof]
            put(outline, tone * rng.uniform(0.92, 1.08), 3 + row * 1.6)
            for i in range(int(b / 0.05)):
                for j in range(int(t / 0.07)):
                    if rng.random() < 0.5:
                        cx, cy = x + 0.032 + i * 0.05, y0 + 0.045 + j * 0.07
                        if cx < x + b - 0.02 and cy < y0 + t - 0.02:
                            put([(cx - 0.010, cy - 0.015), (cx + 0.010, cy - 0.015), (cx + 0.010, cy + 0.015), (cx - 0.010, cy + 0.015)], srgb("ffe39a"), 3.4 + row * 1.6)
            x += b
    put(heart_line(-0.05 * w, 0.18 * h, 0.12), srgb("f0647f"), 9)


def drawing(put, w, h, kind):
    if kind == 0:
        put(ellipse(0, 0.02, 0.10, 0.12), srgb("8a63b8"), 1)
        for s in SIDES:
            put(ellipse(s * 0.045, 0.165, 0.022, 0.06), srgb("8a63b8"), 1)
        put(heart_line(0, 0.0, 0.10), srgb("f58ab0"), 2)
    elif kind == 1:
        for k, c in enumerate(("e34e79", "ff9560", "ffc553", "63c7b9", "7c8fe0")):
            put(np.concatenate([ellipse(0, -0.06, 0.155 - 0.022 * k, 0.155 - 0.022 * k, 18, 0, np.pi), ellipse(0, -0.06, 0.133 - 0.022 * k, 0.133 - 0.022 * k, 18, np.pi, 0)]), srgb(c), 1 + 0.5 * k)
    elif kind == 2:
        put(star_line(0, 0, 0.14), srgb("ffc553"), 1)
        for s in SIDES:
            put(ellipse(s * 0.035, 0.01, 0.011, 0.016, 10), INK, 2)
    elif kind == 3:
        put(ellipse(0, -0.02, 0.10, 0.075), srgb("a9825f"), 1)
        for k in range(9):
            a = 0.4 + k * 0.29
            put([(0.095 * np.cos(a - 0.12), -0.02 + 0.07 * np.sin(a - 0.12)), (0.095 * np.cos(a + 0.12), -0.02 + 0.07 * np.sin(a + 0.12)), (0.14 * np.cos(a), -0.02 + 0.115 * np.sin(a))], srgb("7d5a44"), 1.5)
        put(ellipse(0.075, -0.045, 0.045, 0.038), srgb("ffdcae"), 2)
        put(ellipse(0.118, -0.045, 0.012, 0.012, 10), INK, 3)
    else:
        for s in SIDES:
            put(ellipse(s * 0.065, 0.045, 0.062, 0.068), srgb("66b0e4"), 1)
            put(ellipse(s * 0.050, -0.058, 0.045, 0.050), srgb("f0a4c8"), 1.5)
        put(ellipse(0, 0, 0.012, 0.10, 12), INK, 2.5)


def decorate(d, i):
    rng = np.random.default_rng(i + 60)
    if i == 1:
        # Two paper-cut towns above the sofa, a drawing between them
        for k, z in enumerate((-0.17, 1.41)):
            sky, sun = [(srgb("ffd3b0"), srgb("ff9d78")), (srgb("a9d8f2"), srgb("ffe08a"))][k]
            picture(d, (EX - 0.105, 2.46, z), (1.18, 0.84), "holz", lambda put: skyline(put, 1.18, 0.84, 4 + k, sky, sun), WEST, 0.055, HONEY)
        for k, (z, y, s) in enumerate([(2.42, 2.72, 0.9), (2.55, 2.18, 0.8), (-1.18, 2.72, 0.85)]):
            picture(d, (EX - 0.10, y, z), (0.34 * s, 0.40 * s), "lack", lambda put: drawing(put, 0.34, 0.4, k), WEST, 0.028, [CORAL, TEAL, SUN][k])
        # Pinboard above the desk
        picture(d, (EX - 0.10, 2.12, -2.86), (1.20, 0.78), "holz", lambda put: None, WEST, 0.045, srgb("fff3e2"))
        brick(d, (EX - 0.115, 2.12, -2.86), (0.02, 0.78, 1.20), srgb("e0ad78"), "filz", 0.004)
        for k, (z, y, a) in enumerate([(-3.24, 2.24, 0.08), (-2.90, 2.10, -0.07), (-2.50, 2.27, 0.05), (-2.56, 1.92, -0.10), (-3.20, 1.90, -0.04)]):
            turn = turned(0, 0, a) @ WEST
            brick(d, (EX - 0.130, y, z), (0.21, 0.24, 0.008), [MILK, srgb("ffe3ea"), srgb("e3f3ff"), srgb("fff0c4"), MILK][k], "papier", 0.002, turn)
            at = vec(EX - 0.133, y, z)

            def put(points, color, level=1, name="papier"):
                p = np.asarray(points, F32) * 0.62
                k_ = len(p)
                v = np.concatenate([np.concatenate([p, p.mean(0)[None]]), np.full((k_ + 1, 1), 0.002 + 0.002 * level)], 1)
                j = np.arange(k_)
                t = np.stack([np.full(k_, k_), j, (j + 1) % k_], 1)
                if (p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1]).sum() < 0:
                    t = t[:, ::-1]
                d.put(moved((v.astype(F32), t, np.tile(vec(0, 0, 1), (k_ + 1, 1))), at, turn), mat(name), color)

            drawing(put, 0.2, 0.24, k)
            pompom(d, at + vec(-0.012, 0.10, 0), 0.014, [ROSE, TEAL, GOLD, LILAC, CORAL][k], "lack")
        clock(d, (EX - 0.10, 2.74, 3.62))
    if i == 0:
        # Shelf with small treasures above the television
        z0 = 0.0
        brick(d, (WX + 0.24, 2.66, z0), (0.30, 0.045, 2.5), HONEY, "holz", 0.014)
        for s in (-0.95, 0.95):
            brick(d, (WX + 0.17, 2.56, z0 + s), (0.17, 0.16, 0.035), HONEY * 0.9, "holz", 0.014)
        pot(d, (WX + 0.25, 2.683, -0.98), 0.095, 0.16, srgb("f58f9e"), band=MILK)
        trailing(d, (WX + 0.25, 2.84, -0.98), 9, rng, 0.62, 0.14)
        books(d, (WX + 0.24, 2.683, -0.66), (0, 0, 0.62), 0, rng, 0.27, 0.17)
        lathe(d, (WX + 0.25, 2.683, 0.22), [(0.001, 0), (0.06, 0), (0.085, 0.06), (0.05, 0.15), (0.034, 0.20), (0.044, 0.23), (0.036, 0.23), (0.028, 0.18)], srgb("7ec8c0"), "glasur")
        bunch(d, (WX + 0.25, 2.87, 0.22), 7, rng, 0.17, 0.042)
        for k in range(4):
            r = 0.20 - 0.042 * k
            a = np.linspace(0, np.pi, 15)
            d.put(tube(np.stack([np.full(15, WX + 0.25), 2.70 + r * np.sin(a), 0.72 + r * np.cos(a)], 1).astype(F32), 0.020, 8), mat("holz"), [ROSE, SUN, srgb("6cc6a8"), srgb("6fb0e6")][k])
        heart_patch(d, (WX + 0.27, 2.80, 1.13), 0.17, ROSE, "filz", EAST, 0.3)
        # Drawings between television and shelf wall
        for k, (z, y, s) in enumerate([(2.24, 2.55, 1.0), (-2.35, 2.45, 1.1), (-2.38, 1.82, 0.9)]):
            picture(d, (WX + 0.10, y, z), (0.36 * s, 0.42 * s), "lack", lambda put: drawing(put, 0.36, 0.42, k + 1), EAST, 0.030, [SKY, CORAL, SUN][k])
        # Hooks with aprons and a height chart in the kitchen
        brick(d, (WX + 0.105, 1.30, 11.5), (0.03, 2.0, 0.26), srgb("ffe2a8"), "holz", 0.012)
        for k in range(17):
            brick(d, (WX + 0.123, 0.44 + k * 0.11, 11.5 + (0.075 if k % 5 else 0.045)), (0.006, 0.012, 0.09 if k % 5 else 0.15), srgb("b8735a"), "lack", 0.002)
        for k, y in enumerate((0.86, 1.02, 1.14)):
            heart_patch(d, (WX + 0.125, y, 11.44), 0.07, [ROSE, TEAL, GOLD][k], "filz", EAST, 0.2)
    if i in (3, 4):
        # Garland of paper butterflies along the hall
        for k in range(5 if i == 3 else 1):
            x = -7.0 + 0.92 * k if i == 3 else -0.15
            picture(d, (x, 2.34 + 0.10 * np.sin(k * 2.0), HALL + 0.10), (0.36, 0.42), "lack", lambda put: drawing(put, 0.36, 0.42, (k + 4) % 5), SOUTH, 0.030, PAINTS[(k * 2) % 7])


def clock(d, at):
    """A cuckoo clock. Pendulum and bird are nodes of their own."""
    at = vec(*at)
    f = lambda p: both(np.maximum(np.abs(p[:, 0] - at[0] + 0.02) - 0.10, np.maximum(np.abs(p[:, 2] - at[2]) * 0.80 + (p[:, 1] - at[1]) * 0.85 - 0.33, np.abs(p[:, 2] - at[2]) - 0.235)) , at[1] - 0.26 - p[:, 1], 0.02)
    d.sculpt(f, (at - vec(0.18, 0.32, 0.34), at + vec(0.12, 0.45, 0.34)), 0.018, 1500, mat("holz"), srgb("b5744a"), strength=0.4)
    for s in SIDES:
        for k in range(6):
            q = at + vec(-0.05, 0.40 - k * 0.058, s * (0.055 + k * 0.060))
            d.put(moved(egg_mesh((0, 0, 0), (0.125, 0.022, 0.052), 12, 7), q, turned(s * 0.75, 0, 0)), mat("holz"), [ROSE, srgb("f58aa2")][k % 2])
    lathe(d, at + vec(-0.12, 0, 0), [(0.001, 0), (0.135, 0), (0.135, 0.016), (0.12, 0.022), (0.001, 0.022)], srgb("fff6e2"), "glasur", 30, look_to((0, 0, 1), (-1, 0, 0)) @ np.eye(3, dtype=F32) if False else np.array([(0, 0, 1), (-1, 0, 0), (0, -1, 0)], F32))
    for k in range(12):
        a = k * np.pi / 6
        pompom(d, at + vec(-0.146, 0.105 * np.cos(a), 0.105 * np.sin(a)), 0.0085, INK if k % 3 else ROSE, "lack")
    for a, long in ((0.95, 0.060), (-0.6, 0.088)):
        d.put(tube(np.array([at + vec(-0.152, 0, 0), at + vec(-0.152, long * np.cos(a), long * np.sin(a))], F32), 0.006, 6), mat("lack"), INK)
    for s in SIDES:
        for k in range(3):
            d.put(egg_mesh(at + vec(-0.115, -0.20 + 0.02 * k, s * (0.10 + 0.05 * k)), (0.012, 0.030, 0.024), 9, 6), mat("holz"), LEAF[k])


def pendulum():
    at = vec(EX - 0.10, 2.74, 3.62)
    d = Ding("Pendel", at + vec(-0.05, -0.22, 0))
    d.put(tube(np.array([at + vec(-0.05, -0.22, 0), at + vec(-0.05, -0.62, 0)], F32), 0.007, 6), mat("lack"), srgb("d99a48"))
    heart_patch(d, at + vec(-0.055, -0.66, 0), 0.14, GOLD, "lack", WEST, 0.22)
    d.done()
    d = Ding("Kuckuck", at + vec(-0.02, 0.20, 0))
    c = at + vec(-0.02, 0.20, 0)
    d.put(egg_mesh(c, (0.060, 0.044, 0.040), 16, 10), mat("filz"), srgb("66b0e4"))
    d.put(egg_mesh(c + vec(-0.045, 0.038, 0), (0.036, 0.034, 0.034), 14, 9), mat("filz"), srgb("7cc0ee"))
    d.put(egg_mesh(c + vec(-0.085, 0.034, 0), (0.020, 0.009, 0.011), 9, 6), mat("lack"), srgb("ffb23f"))
    for s in SIDES:
        pompom(d, c + vec(-0.066, 0.050, s * 0.022), 0.0065, INK, "lack")
        d.put(egg_mesh(c + vec(0.010, 0.004, s * 0.040), (0.040, 0.024, 0.010), 10, 6), mat("filz"), srgb("4a90cf"))
    d.done()


# --- doors -------------------------------------------------------------------------

LEAVES = [srgb(c) for c in ("f0889c", "7fc4ba", "f3b562", "7fb2dd")]


def leaf_(d, at, turn, tint, heart, seed):
    """A panelled door, 1.97 by 2.9 metres, `at` its hinge at the floor"""
    at = vec(*at)
    put = lambda p, size, c, name="anstrich", r=0.014: brick(d, at + vec(*p) @ turn, size, c, name, r, turn)
    put((1.0, 1.45, 0), (1.96, 2.9, 0.075), MILK)
    for s in SIDES:
        for x in (0.52, 1.48):
            for y, h in ((0.60, 0.86), (2.05, 1.46)):
                put((x, y, s * 0.036), (0.78, h, 0.016), tint * 0.92, r=0.007)
                put((x, y, s * 0.043), (0.64, h - 0.14, 0.024), tint * 1.05, r=0.011)
        for k, (x, y) in enumerate([(0.52, 2.28), (1.48, 2.28), (0.52, 1.72), (1.48, 1.72)]):
            a = 0.07 * np.sin(k * 2.1 + seed)
            card = turned(0, 0, a) @ (turn if s > 0 else np.diag(vec(-1, 1, -1)) @ turn)
            mid = at + vec(x, y, s * 0.060) @ turn
            brick(d, mid, (0.40, 0.47, 0.008), srgb("fffaf0"), "papier", 0.002, card)

            def paper(points, color, level=1, name="papier"):
                p = np.asarray(points, F32) * 1.12
                n = len(p)
                v = np.concatenate([np.concatenate([p, p.mean(0)[None]]), np.full((n + 1, 1), 0.004 + 0.002 * level)], 1)
                j = np.arange(n)
                t = np.stack([np.full(n, n), j, (j + 1) % n], 1)
                if (p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1]).sum() < 0:
                    t = t[:, ::-1]
                d.put(moved((v.astype(F32), t, np.tile(vec(0, 0, 1), (n + 1, 1))), mid, card), mat(name), color)

            if heart:
                drawing(paper, 0.4, 0.47, (k + seed + (0 if s > 0 else 2)) % 5)
            else:
                paper(heart_line(0, 0, 0.24), PAINTS[(k + seed) % 5], 1)
            for dx in SIDES:
                brick(d, mid + vec(dx * 0.15, 0.225, 0.006) @ card, (0.09, 0.03, 0.003), [SUN, srgb("8fd3c4")][k % 2], "papier", 0.001, turned(0, 0, dx * 0.5) @ card)
        # Handle of turned wood
        lathe(d, at + vec(1.80, 1.12, s * 0.040) @ turn, [(0.001, 0), (0.038, 0), (0.036, 0.014), (0.016, 0.022), (0.014, 0.045), (0.034, 0.060), (0.040, 0.078), (0.030, 0.096), (0.001, 0.100)], GOLD, "lack", 18, np.array([(1, 0, 0), (0, 0, s), (0, -s, 0)], F32) @ turn)


def frame_(d, x, z, wide=2.0, axis=0, lintel=True):
    turn = np.eye(3, dtype=F32) if axis == 0 else turned(0, np.pi / 2, 0)
    at = vec(x, 0, z)
    for s in SIDES:
        brick(d, at + vec(s * (wide / 2 + 0.045), 1.50, 0) @ turn, (0.13, 3.0, 0.27), MILK, "anstrich", 0.03, turn, fine=True)
        for f in SIDES:
            heart_patch(d, at + vec(s * (wide / 2 + 0.045), 2.99, f * 0.135) @ turn, 0.13, ROSE, "filz", (np.eye(3, dtype=F32) if f > 0 else np.diag(vec(-1, 1, -1))) @ turn, 0.2)
    brick(d, at + vec(0, 3.01, 0) @ turn, (wide + 0.30, 0.13, 0.29), MILK, "anstrich", 0.035, turn, fine=True)
    if lintel:
        for f in SIDES:
            tone = STYLE[room(*(at + vec(0, 0, f * 0.3) @ turn)[[0, 2]])][0]
            brick(d, at + vec(0, 3.48, f * 0.078) @ turn, (wide + 0.02, 0.86, 0.012), tone, "putz", 0.003, turn)
        brick(d, at + vec(0, TOP + 0.022, 0) @ turn, (wide + 0.02, 0.05, 0.26), MILK * 0.97, "anstrich", 0.022, turn)
        brick(d, at + vec(0, TOP - 0.05, 0) @ turn, (wide + 0.02, 0.11, 0.24), MILK, "anstrich", 0.03, turn)


def mat_(d, x, z, wide, tint, axis=0):
    """A doormat marks the way through, even when the door is cut away."""
    turn = np.eye(3, dtype=F32) if axis == 0 else turned(0, np.pi / 2, 0)
    v, u = grid(12, 26)
    p = np.stack([(u - 0.5) * wide, 0.012 + 0.010 * step(0.0, 0.10, np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v))), (v - 0.5) * 0.62], -1)
    q = p.reshape(-1, 3)
    c = np.repeat(np.asarray(tint, F32)[None], len(q), 0)
    edge = np.minimum(wide / 2 - np.abs(q[:, 0]), 0.31 - np.abs(q[:, 2]))
    c = blend(c, srgb("fff0d6"), step(0.045, 0.055, edge) * step(0.095, 0.085, edge))
    cloth(d, "flor", (q @ turn + vec(x, 0, z)).reshape(*p.shape), c, (0, 1, 0), 0)
    heart_patch(d, vec(x, 0.020, z), 0.26, srgb("fff0d6"), "filz", np.array([(1, 0, 0), (0, 0, -1), (0, 1, 0)], F32) @ turn, 0.04)


def doors():
    for name, x, z, swing in [("Bedroom", -1.9, HALL, 0), ("Pantry", -9.4, COOK, 1), ("Entry", -14.25, COOK, 2), ("Parents", -1.9, TILED, 3)]:
        d = Ding(f"Rahmen.{name}")
        frame_(d, x, z)
        d.done()
        d = Ding(f"Tuer.{name}", (x - 1, 0, z))
        leaf_(d, (x - 1, 0, z), np.eye(3, dtype=F32), LEAVES[swing], True, swing)
        d.done()
    # These two sit in walls that run away from the camera. Their panels are built
    # wide open, pointing to the right of the hinge.
    for name, x, z, tint, look in [("Bath", BATH, 6.0, "7cc8d6", 4), ("Guest", SIDE, 16.95, "f2a3b5", 6)]:
        d = Ding(f"Rahmen.{name}")
        frame_(d, x, z, axis=2)
        d.done()
        d = Ding(f"Tuer.{name}", (x, 0, z + 1))
        leaf_(d, (x, 0, z + 1), np.eye(3, dtype=F32), srgb(tint), name == "Bath", look)
        d.done()
    # The front door stays closed.
    x, z, turn = -14.25, PORCH - 0.10, turned(0, np.pi, 0)
    d = Ding("Zu")
    frame_(d, x, z, 2.0, 0, False)
    leaf_(d, vec(x, 0, z) + vec(-1, 0, 0) @ turn, turn, srgb("d99a5f"), False, 7)
    d.done()
    d = Ding("Matten")
    mat_(d, -1.9, HALL + 0.62, 1.35, srgb("d9566f"))
    mat_(d, -9.4, COOK - 0.60, 1.35, srgb("4f9fa3"))
    mat_(d, -14.25, COOK - 0.60, 1.35, srgb("d98a4a"))
    mat_(d, -14.55, FRONT + 0.66, 1.6, srgb("6a9f5b"))
    mat_(d, -14.25, PORCH - 0.75, 1.35, srgb("a05a78"))
    mat_(d, BATH - 0.60, 6.0, 1.35, srgb("4fa9bb"), 2)
    mat_(d, SIDE - 0.60, 16.95, 1.35, srgb("e0708c"), 2)
    mat_(d, -1.9, TILED - 0.60, 1.35, srgb("3f5fae"))
    d.done()


# --- glass front ---------------------------------------------------------------------


def glass():
    for n in range(3):
        x, z = -14.6 + 2.8 * n, FRONT + (0.11 if n == 0 else 0)
        d = Ding(f"Glas.{n}", (x, 0, z))
        for s in SIDES:
            brick(d, (x + s * 1.36, 1.93, z), (0.085, 3.84, 0.09), MILK, "anstrich", 0.022, fine=True)
        for y in (0.055, 3.80):
            brick(d, (x, y, z), (2.8, 0.11, 0.10), MILK, "anstrich", 0.022, fine=True)
        brick(d, (x, 0.74, z), (2.66, 0.055, 0.07), MILK, "anstrich", 0.018)
        brick(d, (x, 2.96, z), (2.66, 0.045, 0.06), MILK, "anstrich", 0.016)
        for s in SIDES:
            brick(d, (x + s * 0.45, 3.38, z), (0.04, 0.80, 0.05), MILK, "anstrich", 0.014)
        brick(d, (x, 1.93, z), (2.66, 3.66, 0.012), srgb("ffffff"), "glas", 0.002)
        for k, (a, b, s, c) in enumerate([(-0.95, 1.05, 0.15, "ffc553"), (0.75, 1.32, 0.11, "f58ab0"), (1.02, 0.98, 0.15, "8fd3c4"), (-0.55, 1.42, 0.10, "a9d8f2")]):
            star_patch(d, (x + a, b, z + 0.010), s * 0.6, srgb(c), "papier", None, 0.03, 0.3 * k)
        if n == 0:
            for f in SIDES:
                brick(d, (x - 1.23, 1.18, z + f * 0.085), (0.055, 0.46, 0.045), HONEY, "holz", 0.02, fine=True)
                for y in (1.02, 1.34):
                    brick(d, (x - 1.23, y, z + f * 0.055), (0.03, 0.03, 0.05), HONEY, "holz", 0.008)
            # The butterfly of the story sits on the pane that opens.
            for f in SIDES:
                for s in SIDES:
                    for size, a, tone in [(0.30, 0.85, "f58ab0"), (0.21, 2.2, "ffc978")]:
                        g = s * a
                        c_ = vec(np.sin(g) * size * 0.60, np.cos(g) * size * 0.60, 0)
                        t = np.linspace(0, 2 * np.pi, 22, endpoint=False)
                        e, h = np.cos(t) * size * 0.60, np.sin(t) * size * 0.40
                        out = np.stack([c_[0] + e * np.sin(g) + h * np.cos(g), c_[1] + e * np.cos(g) - h * np.sin(g)], 1)
                        for q, col in ((1.0, srgb(tone)), (0.58, srgb("fff0cf"))):
                            mid = out.mean(0)
                            patch(d, (x - 0.35, 1.72, z + f * (0.008 + 0.006 * (q < 1))), mid + (out - mid) * q, 0.008, col, "papier", None if f > 0 else np.diag(vec(-1, 1, -1)))
                d.put(egg_mesh((x - 0.35, 1.72, z + f * 0.02), (0.020, 0.16, 0.014), 12, 9), mat("filz"), srgb("6b3f7a"))
        d.done()
    d = Ding("Laufschiene")
    brick(d, (-11.8, 0.012, FRONT + 0.06), (8.4, 0.03, 0.30), srgb("e8d6bd"), "anstrich", 0.01)
    d.done()


def curtains():
    """Long curtains frame the garden. A wooden rod with rings carries them."""
    y0, z = 3.74, FRONT + 0.30
    d = Ding("Vorhangstange")
    d.put(tube(np.linspace((WX + 0.12, y0, z), (EX - 0.12, y0, z), 20).astype(F32), 0.034, 14), mat("holz"), HONEY)
    for x in (WX + 0.12, EX - 0.12):
        d.put(egg_mesh((x, y0, z), (0.06, 0.075, 0.075), 18, 11), mat("holz"), HONEY)
    d.done()
    for name, wall_, free, s in [("Vorhang.L", WX + 0.16, WX + 0.78, 1), ("Vorhang.R", EX - 0.16, EX - 1.35, -1)]:
        d = Ding(name)
        v, u = grid(46, 61)
        y = y0 - 0.03 - 3.64 * v
        pull = step(0.0, 0.66, v) * step(1.10, 0.70, v)
        inner = free + (wall_ - free) * (0.52 * pull)
        x = wall_ + (inner - wall_) * u
        fold = folds(u, v, 6 if s > 0 else 9, 2.0 + s, 0.9)
        points = np.stack([x, y, z + 0.060 * fold * (0.5 + 0.5 * step(0, 0.08, v)) + 0.02], -1)
        loose = np.clip(np.abs(np.sin(v * np.pi / 0.68)) * (v < 0.68) * 0.45 + step(0.68, 1.0, v) * 0.95, 0, 1) * (0.35 + 0.65 * u)
        c = np.repeat(srgb("fff3dc")[None], u.size, 0)
        w = v.ravel()
        c = blend(c, srgb("f2a78f"), step(0.905, 0.915, w))
        c = blend(c, srgb("fff3dc"), step(0.945, 0.955, w))
        c = blend(c, srgb("8fc7b4"), step(0.965, 0.975, w))
        # Embroidered sprigs on the cloth
        sprig = np.hypot((u.ravel() * 7) % 1 - 0.5, ((w * 11 + np.floor(u.ravel() * 7) * 0.5) % 1 - 0.5) * 1.0)
        c = blend(c, srgb("f3b7a0"), 0.75 * step(0.20, 0.12, sprig) * (w < 0.88))
        cloth(d, "gardine", points, shaded(c.reshape(*u.shape, 3), fold, 0.78), (0, 0, 1), 0.006, loose)
        k = 31
        d.put(tube(np.stack([np.linspace(wall_, inner[k, 0], 14), np.full(14, y[k, 0]), z + 0.02 + 0.11 * np.sin(np.linspace(0, np.pi, 14))], 1).astype(F32), 0.032, 9, flat=0.4), mat("filz"), srgb("e2566f"))
        heart_patch(d, ((wall_ + inner[k, 0]) / 2, y[k, 0], z + 0.14), 0.15, GOLD)
        for i in range(9):
            q = wall_ + (free - wall_) * (i + 0.5) / 9
            a = np.linspace(0, 2 * np.pi, 13)
            d.put(tube(np.stack([np.full(13, q), y0 + 0.052 * np.sin(a), z + 0.052 * np.cos(a)], 1).astype(F32), 0.008, 6), mat("lack"), GOLD)
        d.done()


def hanging_plants():
    rng = np.random.default_rng(41)
    d = Ding("Ampeln")
    for x, y, tint in [(-12.45, 2.95, CORAL), (-10.05, 3.12, TEAL), (-9.15, 2.72, SUN)]:
        at = vec(x, y, FRONT + 0.52)
        pot(d, at - vec(0, 0.17, 0), 0.115, 0.18, tint, band=MILK)
        for k in range(3):
            a = k * 2.09
            d.put(tube(np.array([at + vec(0.12 * np.cos(a), 0, 0.12 * np.sin(a)), vec(x, 3.76, FRONT + 0.34)], F32), 0.004, 5), mat("filz"), srgb("fff0d6"))
        bushel(d, at + vec(0, 0.03, 0), (0.17, 0.10, 0.17), 80, rng, 0.085)
        trailing(d, at + vec(0, 0.02, 0), 11, rng, 0.75, 0.15)
    return d.done()


# --- closed bedroom ----------------------------------------------------------------------


def lid():
    """A felt cover over the bedroom, seen from the living room"""
    d = Ding("Deckel")
    x0, x1, z0, z1 = EX + 0.06, 7.7, FRONT - 0.02, HALL - 0.06
    c = srgb("d9b7a6")
    v, u = grid(30, 48)
    x, z = x0 + (x1 - x0) * u, z0 + (z1 - z0) * v
    edge = np.minimum(np.minimum(x - x0, x1 - x), np.minimum(z - z0, z1 - z))
    y = TOP - 0.02 + 0.05 * step(0.0, 0.35, edge)
    cloth(d, "filz", np.stack([x, y, z], -1), c, (0, 1, 0), 0)
    path = np.array([(x0 + 0.2, TOP + 0.02, z0 + 0.2), (x1 - 0.2, TOP + 0.02, z0 + 0.2), (x1 - 0.2, TOP + 0.02, z1 - 0.2), (x0 + 0.2, TOP + 0.02, z1 - 0.2), (x0 + 0.2, TOP + 0.02, z0 + 0.2)], F32)
    line = np.concatenate([np.linspace(a, b, 60) for a, b in zip(path, path[1:])])
    d.put(stitches(line.astype(F32), 0.13, 0.09, 0.012), mat("filz"), srgb("fff0e2"))
    up = np.array([(1, 0, 0), (0, 0, -1), (0, 1, 0)], F32)
    for x, z, s, k in [(-5.9, 2.9, 0.9, 0), (-3.4, 0.4, 1.3, 1), (-5.6, -2.2, 0.8, 2), (-1.0, 2.6, 0.8, 2), (1.6, -1.4, 1.1, 0)]:
        [heart_patch, star_patch, heart_patch][k](d, (x, TOP + 0.03, z), s if k != 1 else s * 0.5, [srgb("e79a97"), srgb("f0c987"), srgb("a9c9bd")][k], "filz", up, 0.03)
    for a, b, size in [((x0 + x1) / 2, z1, (x1 - x0, TOP - 0.02, 0.02)), ((x0 + x1) / 2, z0, (x1 - x0, TOP - 0.02, 0.02))]:
        brick(d, (a, TOP / 2, b), size, srgb("ecd9c8"), "putz", 0.004)
    return d.done()


def plate():
    """Boards of the empty bedroom, for a camera that looks through it"""
    d = Ding("Grundplatte")
    v, u = grid(2, 2)
    n = 34
    for i in range(n):
        z0, z1 = (FRONT + (HALL - FRONT) * k / n for k in (i, i + 1))
        p = np.stack([EX + 0.05 + 15.2 * u, np.full(u.shape, 0.004), z0 + 0.004 + (z1 - z0 - 0.008) * v], -1)
        cloth(d, "holz", p, srgb("e6b988") * (0.94 + 0.05 * (i * 7 % 3)), (0, 1, 0), 0)
    # Leonie's night-sky rug, so that the opened house still shows her room
    wide, long = 3.35, 1.85
    v, u = grid(70, 120)
    x, z = (u * 2 - 1) * wide, (v * 2 - 1) * long
    c = blend(np.repeat(srgb("2f4f93")[None], x.size, 0), srgb("4f7cc4"), 0.5 + 0.5 * np.sin(x * 1.1 + z * 2.3).ravel())
    edge = np.minimum(wide - np.abs(x), long - np.abs(z)).ravel()
    c = blend(c, srgb("f3d58a"), step(0.09, 0.10, edge) * step(0.16, 0.15, edge))
    cloth(d, "flor", np.stack([x, np.full(x.shape, 0.03), z + 1.25], -1), c, (0, 1, 0), 0)
    up = np.array([(1, 0, 0), (0, 0, -1), (0, 1, 0)], F32)
    for a, b, s in [(-2.6, 0.3, 0.17), (-1.7, 2.2, 0.13), (-0.9, 0.6, 0.12), (1.9, 0.2, 0.15), (2.7, 1.9, 0.18), (0.4, 2.5, 0.12)]:
        star_patch(d, (a, 0.045, b), s, GOLD, "filz", up, 0.03)
    for side in (-1, 1):
        for b, s, tint in [(0.98, 0.42, "b79ae0"), (1.52, 0.32, "9fc4f0")]:
            turn = up @ turned(0, side * 1.1, 0)
            heart_patch(d, (0.6 + side * s * 0.62, 0.045, b), s * 1.5, srgb(tint), "filz", turn, 0.03)
    return d.done()


# --- the house from the garden ---------------------------------------------------------------


def shingles(d, x0, x1, y0, z0, rise, run, rows, rng):
    """Rows of felt-soft tiles that climb away from the garden"""
    shape = egg_mesh((0, 0, 0), (1, 1, 1), 9, 5)
    slope_ = np.arctan2(rise, run)
    lean = turned(-slope_, 0, 0)
    pitch = np.hypot(rise, run) / rows
    places, tints = [], []
    n = int((x1 - x0) / 0.40)
    for row in range(rows):
        f = (row + 0.35) * pitch
        for i in range(n + 1):
            x = x0 + (i + 0.5 * (row % 2)) * (x1 - x0) / n
            if x > x1 + 0.05:
                continue
            places.append((x, y0 + f * np.sin(slope_), z0 + f * np.cos(slope_)))
            tints.append([srgb("c93f63"), srgb("e25a7c"), srgb("d24a6d"), srgb("f07792")][rng.integers(0, 4)] * rng.uniform(0.9, 1.1))
    m = len(places)
    strew(d, shape, mat("holz"), np.array(tints), np.array(places, F32), np.repeat(lean[None], m, 0), np.tile(vec(0.225, 0.060, pitch * 0.80)[None], (m, 1)), 0.55 + 0.5 * step(-0.6, 0.6, shape[0][:, 1]))
    # Closed underneath
    p = np.array([[(x0, y0 - 0.03, z0), (x1, y0 - 0.03, z0)], [(x0, y0 + rise - 0.03, z0 + run), (x1, y0 + rise - 0.03, z0 + run)]], F32)
    cloth(d, "holz", p, srgb("a83a58"), (0, 1, -1), 0.05)


def climbing_rose(d, stem, rng, count, reach=0.24):
    flower = flower_shape(5, 0.45, 0.46, 3, layers=2)
    leaf = leaf_shape(0.30, 0.25, 0.30, 2)
    line = spline(stem, 40)
    d.put(tube(line, np.linspace(0.035, 0.012, 40), 7), mat("rinde"), srgb("7d5a3c"))
    m = count * 4
    f = rng.random(m) ** 0.8
    base = line[(f * 39).astype(int)]
    out = np.stack([rng.normal(0, reach, m), rng.normal(0, reach, m), -np.abs(rng.normal(0.05, 0.06, m))], 1)
    p = base + out
    go = unit(out * vec(1, 1, 0.5) + rng.normal(0, 0.4, (m, 3)) + vec(0, -0.1, -0.35))
    strew(d, leaf[0], mat("blatt"), np.array([LEAF[i] for i in rng.integers(0, 4, m)]) * rng.uniform(0.8, 1.2, (m, 1)), p.astype(F32), axes(go, rng.uniform(0, 6, m)), rng.uniform(0.11, 0.19, m), leaf[1], loose=0.12, tip=leaf[2])
    f = 0.12 + 0.88 * rng.random(count)
    p = line[(f * 39).astype(int)] + np.stack([rng.normal(0, reach * 0.8, count), rng.normal(0, reach * 0.8, count), -np.abs(rng.normal(0.10, 0.04, count))], 1)
    way = unit(np.stack([rng.normal(0, 0.5, count), rng.normal(0.1, 0.5, count), -np.ones(count)], 1))
    strew(d, flower[0], mat("blüte"), np.array([PINK, srgb("ffa9c6"), srgb("ffd9e2")])[rng.integers(0, 3, count)], p.astype(F32), axes(way, rng.uniform(0, 6, count)), rng.uniform(0.08, 0.13, count), flower[1], flower[2], loose=0.08)


def lit_window(d, x, y, w, h, z, seed, door=False):
    """Warm light behind a window that looks to the garden"""
    v, u = grid(12, 14)
    c = blend(np.repeat(srgb("ffcf8f")[None], u.size, 0), srgb("fff0c0"), step(0.9, 0.0, np.hypot((u.ravel() - 0.5) * 1.6, v.ravel() - 0.45)))
    cloth(d, "himmel", np.stack([x + (u - 0.5) * w, y + (v - 0.5) * h, np.full(u.shape, z + 0.03)], -1), c * 0.92, (0, 0, -1), 0)
    for s in SIDES:
        # Curtains on both sides of the light
        v, u = grid(18, 13)
        wide = w * (0.30 - 0.10 * np.sin(np.clip(v * 1.4, 0, 1) * np.pi))
        fold = folds(u, v, 3, seed + s)
        p = np.stack([x + s * (w / 2 - wide * u), y + h / 2 - h * v, z - 0.005 + 0.02 * fold], -1)
        cloth(d, "leinen", p, shaded(np.broadcast_to(srgb("ffd9de"), (*u.shape, 3)), fold, 0.7), (0, 0, -1), 0)
    for s in SIDES:
        brick(d, (x + s * (w / 2 + 0.04), y, z - 0.05), (0.11, h + 0.18, 0.13), MILK, "anstrich", 0.025)
        brick(d, (x, y + s * (h / 2 + 0.04), z - 0.05), (w + 0.2, 0.11, 0.13), MILK, "anstrich", 0.025)
    brick(d, (x, y, z - 0.04), (0.055, h, 0.06), MILK, "anstrich", 0.015)
    brick(d, (x, y + h * 0.12, z - 0.04), (w, 0.05, 0.06), MILK, "anstrich", 0.015)


def facade():
    d = Ding("Fassade")
    rng = np.random.default_rng(17)
    z = FRONT - 0.20
    plaster = srgb("ffeed6")
    HIGH = 5.05

    def plane(x0, x1, y0, y1):
        v, u = grid(max(2, int((y1 - y0) / 0.4) + 1), max(2, int((x1 - x0) / 0.5) + 1))
        y = y0 + (y1 - y0) * v
        q = np.stack([(x0 + (x1 - x0) * u), y, np.full(u.shape, z)], -1)
        c = plaster[None] * (0.80 + 0.20 * step(0.0, 0.8, y.ravel()))[:, None] * (0.97 + 0.03 * drift(q.reshape(-1, 3), 1.3, 2.0))[:, None]
        cloth(d, "putz", q, c, (0, 0, -1), 0)

    # The bedroom front with the heart door
    for x0, x1, y0, y1 in [(EX - 0.12, -1.36, 0, HIGH), (2.06, 7.75, 0, HIGH), (-1.36, 2.06, 4.55, HIGH)]:
        plane(x0, x1, y0, y1)
    brick(d, (EX - 0.10, HIGH / 2, z + 0.10), (0.16, HIGH, 0.36), plaster, "putz", 0.05)
    lit_window(d, 0.35, 2.30, 3.36, 4.45, z + 0.02, 3)
    for s in SIDES:
        brick(d, (0.35 + s * 0.85, 0.62, z - 0.03), (1.56, 1.10, 0.07), srgb("f58aa0"), "anstrich", 0.02)
        brick(d, (0.35 + s * 0.85, 0.62, z - 0.055), (1.24, 0.80, 0.06), srgb("ffb3c1"), "anstrich", 0.02)
        heart_patch(d, (0.35 + s * 0.85, 0.62, z - 0.09), 0.40, ROSE, "filz", NORTH, 0.2)
    heart_patch(d, (0.35, 1.74, z - 0.10), 0.36, PINK, "lack", NORTH, 0.25)
    for x in (-4.5, 4.9):
        lit_window(d, x, 2.45, 1.5, 1.7, z - 0.02, x)
        for s in SIDES:
            for k in range(4):
                brick(d, (x + s * (1.02 + 0.115 * k), 2.45, z - 0.05), (0.105, 1.85, 0.05), TEAL * (1 + 0.06 * (k % 2)), "holz", 0.014)
            heart_patch(d, (x + s * 1.19, 2.62, z - 0.085), 0.26, MILK, "filz", NORTH, 0.12)
        brick(d, (x, 1.40, z - 0.20), (1.75, 0.26, 0.30), HONEY, "holz", 0.03)
        bushel(d, (x, 1.60, z - 0.22), (0.95, 0.20, 0.17), 260, rng, 0.13)
        shape = flower_shape(5, 0.35, 0.42, 2)
        m = 34
        p = np.stack([x + rng.uniform(-0.85, 0.85, m), rng.uniform(1.60, 1.86, m), z - 0.24 - rng.uniform(0, 0.16, m)], 1)
        strew(d, shape[0], mat("blüte"), np.array([PINK, srgb("fff4e4"), srgb("ffc553"), srgb("b99cf5")])[rng.integers(0, 4, m)], p.astype(F32), axes(unit(np.stack([rng.normal(0, 0.4, m), 0.6 + 0 * p[:, 0], -np.ones(m)], 1)), rng.uniform(0, 6, m)), rng.uniform(0.055, 0.085, m), shape[1], shape[2], loose=0.2)
    # Around the glass front of the living room
    for x in (WX - 0.02, EX - 0.02):
        brick(d, (x, 1.97, z + 0.06), (0.26, 3.94, 0.30), MILK, "anstrich", 0.05, fine=True)
    brick(d, ((WX + EX) / 2, 4.02, z + 0.06), (EX - WX + 0.3, 0.30, 0.34), MILK, "anstrich", 0.05, fine=True)
    brick(d, ((WX + 7.7) / 2, 0.05, z + 0.02), (7.7 - WX, 0.10, 0.20), srgb("d8c3ab"), "fels", 0.03)
    for i in range(9):
        a = np.linspace(0, np.pi, 9)
        cx = WX + 0.47 + i * 0.93
        brick(d, (cx, 4.02, z - 0.13), (0.84, 0.16, 0.05), [srgb("f58aa0"), MILK][i % 2], "anstrich", 0.02)
    # Roofs, eaves, dormer and chimney
    shingles(d, WX - 0.35, EX - 0.05, 4.05, FRONT - 0.72, 3.3, 5.6, 14, rng)
    shingles(d, EX - 0.35, 8.1, HIGH, FRONT - 0.72, 3.5, 5.6, 15, rng)
    for x0, x1, y in [(WX - 0.4, EX - 0.36, 4.02), (EX - 0.42, 8.15, HIGH - 0.03)]:
        d.put(tube(np.linspace((x0, y, FRONT - 0.80), (x1, y, FRONT - 0.80), 12).astype(F32), 0.085, 12), mat("anstrich"), MILK)
    brick(d, (EX - 0.36, 6.3, -2.4), (0.09, 0.30, 6.6), MILK, "anstrich", 0.03, turned(-np.arctan2(3.5, 5.6), 0, 0))
    brick(d, (WX - 0.36, 5.2, -2.4), (0.09, 0.30, 6.5), MILK, "anstrich", 0.03, turned(-np.arctan2(3.3, 5.6), 0, 0))
    # Back slopes and gables close the house for a camera beside it.
    for x0, x1, low, ridge, back in [(WX - 0.35, EX - 0.05, 4.05, 7.35, 17.6), (EX - 0.35, 8.1, HIGH, HIGH + 3.5, 7.9)]:
        p = np.array([[(x0, ridge, FRONT + 4.86), (x1, ridge, FRONT + 4.86)], [(x0, low, back), (x1, low, back)]], F32)
        cloth(d, "holz", p, srgb("c93f63"), (0, 1, 0), 0.06)
        d.put(tube(np.linspace((x0, ridge + 0.02, FRONT + 4.88), (x1, ridge + 0.02, FRONT + 4.88), 16).astype(F32), 0.12, 10), mat("holz"), srgb("a83a58"))

    def gable(x, low, ridge, back, out):
        tri_ = np.array([(x, low - 0.2, FRONT - 0.2), (x, low + 0.2, FRONT - 0.2), (x, ridge - 0.05, FRONT + 4.86), (x, low, back - 0.2), (x, low - 0.2, back - 0.2)], F32)
        faces = np.array([(0, 1, 2), (0, 2, 3), (0, 3, 4)])
        d.put((tri_, faces if out > 0 else faces[:, ::-1], np.repeat(vec(out, 0, 0)[None], 5, 0)), mat("putz"), plaster * 0.95)

    gable(WX - 0.12, 4.05, 7.35, 17.6, -1)
    gable(7.72, HIGH, HIGH + 3.5, 7.9, 1)
    v, u = grid(3, 2)
    cloth(d, "putz", np.stack([np.full(u.shape, 7.72), HIGH * v, FRONT - 0.2 + 12.2 * u], -1), plaster * 0.95, (1, 0, 0), 0)
    # Side of the taller part above the living room
    tri = np.array([(EX - 0.30, 3.9, FRONT - 0.2), (EX - 0.30, HIGH, FRONT - 0.2), (EX - 0.30, 8.4, 1.0), (EX - 0.30, 3.9, 1.0)], F32)
    d.put((tri, np.array([(0, 1, 2), (0, 2, 3)]), np.repeat(vec(-1, 0, 0)[None], 4, 0)), mat("putz"), plaster * 0.95)
    cx, cy, cz = 0.35, 6.75, FRONT + 0.72
    brick(d, (cx, cy, cz + 0.5), (1.75, 1.50, 1.4), plaster, "putz", 0.05)
    lit_window(d, cx, cy + 0.02, 1.05, 0.98, cz - 0.23, 8)
    for s in SIDES:
        lean = turned(0, 0, -s * 0.70)
        shape = egg_mesh((0, 0, 0), (1, 1, 1), 9, 5)
        spots = [(cx + s * (0.12 + 0.24 * r) * np.cos(0.70) * 1.15, cy + 1.42 - (0.12 + 0.24 * r) * np.sin(0.70) * 1.15, cz - 0.42 + 0.30 * c + 0.15 * (r % 2)) for r in range(6) for c in range(7)]
        strew(d, shape, mat("holz"), np.array([srgb(["c93f63", "e25a7c", "f07792"][i % 3]) for i in range(len(spots))]), np.array(spots, F32), np.repeat(lean[None], len(spots), 0), np.tile(vec(0.19, 0.05, 0.19)[None], (len(spots), 1)), 0.55 + 0.5 * step(-0.6, 0.6, shape[0][:, 1]))
    tri = np.array([(cx - 0.95, cy + 0.72, cz - 0.21), (cx + 0.95, cy + 0.72, cz - 0.21), (cx, cy + 1.42, cz - 0.21)], F32)
    d.put((tri, np.array([(0, 2, 1)]), np.repeat(vec(0, 0, -1)[None], 3, 0)), mat("putz"), plaster)
    heart_patch(d, (cx, cy + 0.98, cz - 0.23), 0.26, ROSE, "filz", NORTH, 0.2)
    for k in range(9):
        brick(d, (-4.4, 6.9 + 0.22 * k, -1.9), (0.74 + 0.05 * (k % 2), 0.20, 0.74 + 0.05 * (k % 2)), [srgb("e8a48f"), srgb("f2bda3"), srgb("dc9080")][k % 3], "fels", 0.04)
    brick(d, (-4.4, 8.92, -1.9), (0.95, 0.12, 0.95), MILK, "fels", 0.04)
    # Lanterns beside both doors
    for x, y in [(-1.75, 2.75), (2.45, 2.75), (WX - 0.02, 2.75), (EX - 0.02, 2.75)]:
        q = vec(x, y, z - 0.24)
        d.put(tube(spline([(x, y + 0.42, z - 0.05), (x, y + 0.46, z - 0.16), (x, y + 0.30, z - 0.24)], 9), 0.014, 7), mat("lack"), INK)
        lathe(d, q, [(0.001, -0.18), (0.075, -0.17), (0.095, -0.06), (0.098, 0.08), (0.070, 0.17)], srgb("ffe0a0"), "zauber", 14)
        lathe(d, q + vec(0, 0.17, 0), [(0.125, 0), (0.09, 0.05), (0.02, 0.12), (0.001, 0.13)], srgb("c93f63"), "lack", 14)
    climbing_rose(d, [(-1.72, 0, z - 0.06), (-1.70, 2.2, z - 0.06), (-1.55, 4.3, z - 0.06), (0.3, 4.85, z - 0.07), (1.6, 4.7, z - 0.06)], rng, 46)
    climbing_rose(d, [(2.42, 0, z - 0.06), (2.40, 2.0, z - 0.06), (2.30, 4.1, z - 0.06), (1.5, 4.8, z - 0.07)], rng, 26)
    climbing_rose(d, [(EX - 0.02, 0, z - 0.12), (EX + 0.05, 2.2, z - 0.12), (EX - 0.25, 4.0, z - 0.14), (EX - 2.2, 4.12, z - 0.16)], rng, 34)
    # Flowers at the foot of the wall
    m = 150
    x = rng.uniform(EX + 0.2, 7.6, m)
    x = x[(np.abs(x - 0.35) > 2.1)]
    m = len(x)
    p = np.stack([x, rng.uniform(0.16, 0.50, m), z - rng.uniform(0.05, 0.22, m)], 1).astype(F32)
    for q in p:
        d.put(tube(np.array([q * vec(1, 0, 1), q], F32), 0.006, 4), mat("blatt"), LEAF[1])
    shape = flower_shape(5, 0.35, 0.42, 2, bead=(6, 4))
    strew(d, shape[0], mat("blüte"), np.array([PINK, srgb("fff4e4"), srgb("ffc553"), srgb("b99cf5"), srgb("ff8f6b")])[rng.integers(0, 5, m)], p, axes(unit(np.stack([rng.normal(0, 0.4, m), 0 * x + 0.9, -0.6 + 0 * x], 1)), rng.uniform(0, 6, m)), rng.uniform(0.05, 0.09, m), shape[1], shape[2], loose=0.4)
    leaf = leaf_shape(0.24, 0.25, 0.3, 2)
    a = rng.uniform(0, 6.28, m * 3)
    q = np.repeat(p, 3, 0) * vec(1, 0, 1)
    strew(d, leaf[0], mat("blatt"), np.array([LEAF[i] for i in rng.integers(0, 4, m * 3)]), q, axes(np.stack([np.cos(a) * 0.6, 1 + 0 * a, np.sin(a) * 0.6], 1), a), rng.uniform(0.16, 0.36, m * 3), leaf[1], loose=0.1, tip=leaf[2])
    return d.done()


def all_pieces():
    floors()
    for i in range(len(WALLS)):
        wall(i)
    doors()
    pendulum()
    glass()
    curtains()
    hanging_plants()
    plate()
    TRAIT[0] = " außen"
    lid()
    facade()
    TRAIT[0] = ""
